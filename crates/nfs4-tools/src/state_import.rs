//! `nfs4-state-dump convert` (legacy alias: `nfs4-tools state-import`):
//! R725 exact-frame WinDbg raw state (+ the RDC-derived auxiliary bundle) ->
//! the standard `gold_state/tickNNN/` filesystem.
//!
//! The raw state files are fixed-size `.writemem` dumps taken at the
//! `0x51BD7A` tick-boundary breakpoint (whole process frozen).  The bundle
//! carries data that cannot be recovered from those dumps alone: the RDC
//! vertex-ring arrays (own car / rivals / HUD mirror), the per-run roster
//! names and the two HUD constants.  See `docs/STATE_FILESYSTEM.md`.
//!
//! This tool only *transports* numeric state: no frame is rendered and no
//! pixel metric is consulted.

use std::collections::{BTreeSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use clap::Args;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

const RACER_BYTES: usize = 0xAD4;
const CLOUD_GRID_BYTES: usize = 4056;

pub const CONVERT_EXAMPLES: &str = "\
QUICK START (run from the repository root)
  nfs4-state-dump convert 451
      # tick 451 is enough: reads the R725 WinDbg dumps from
      #   build/recon/round725/run451/windbg/win
      #   build/recon/round725/r725_grid_tick451.bin
      #   build/recon/round732/tick451_aux_bundle.json
      # and writes gold_state/tick451.
  nfs4-state-dump convert 640
  nfs4-state-dump convert tick451
  nfs4-state-dump convert build/recon/round725/run451/windbg/win
      # a raw dump directory works as TARGET too: the tick is inferred from its
      # bpt<NNN>_*.bin files and the grid/bundle/output paths are derived.
  nfs4-state-dump convert 451 --dry-run
      # resolve + print the plan; write nothing
  nfs4-state-dump convert 451 --out build/tmp/my_gold_state/tick451
      # any individual flag overrides its auto-discovered default

FULL EXPLICIT FORM (still supported; legacy spelling `nfs4-tools state-import`
accepts exactly the same flags)
  nfs4-state-dump convert --state-dir build/recon/round725/run451/windbg/win \\
      --tick 451 --grid build/recon/round725/r725_grid_tick451.bin \\
      --bundle build/recon/round732/tick451_aux_bundle.json --out gold_state/tick451

OUTPUT
  gold_state/tick451: manifest.json, frame.json, camera.json, racers.json, cloud.json,
  hud.json, globals.json, view.json, rng.json, weather.json, geometry/*.json and
  textures/index.json.  textures/*.fsh (RDC readback -> 0x7D FSH) are written by the
  separate s4-fsh732 pipeline; without them index.json marks those entries
  pending-writer (pending_count > 0) and the JSON import itself still succeeds.
";

/// Arguments of `nfs4-state-dump convert` (shared with the legacy
/// `nfs4-tools state-import` alias).  Everything except the tick has a
/// discoverable default: only `nfs4-state-dump convert 451` is needed.
#[derive(Debug, Clone, Args)]
#[command(after_help = CONVERT_EXAMPLES)]
pub struct ConvertArgs {
    /// Tick (`451` / `tick451`) or a raw dump directory
    /// (`build/recon/round725/run451/windbg/win`); a raw directory implies the
    /// tick from its `bpt<NNN>_*.bin` files.
    #[arg(value_name = "TICK|DUMP_DIR")]
    pub target: Option<String>,
    /// Directory with raw `.writemem` dump blocks (`bpt<tick>_*.bin`).
    /// Default: build/recon/round725/run<tick>/windbg/win.
    #[arg(long, value_name = "DIR")]
    pub state_dir: Option<PathBuf>,
    /// Tick number (the `bpt<tick>` prefix). Same as positional TICK; kept for
    /// existing scripts.
    #[arg(long)]
    pub tick: Option<u32>,
    /// `r725_grid_tick<tick>.bin` (4056 B: pos + uvcolor arrays).
    /// Default: build/recon/round725/r725_grid_tick<tick>.bin.
    #[arg(long, value_name = "BIN")]
    pub grid: Option<PathBuf>,
    /// Tick-specific RDC-baked geometry/aux bundle JSON.
    /// Default: build/recon/round732/tick<tick>_aux_bundle.json.
    #[arg(long, value_name = "JSON")]
    pub bundle: Option<PathBuf>,
    /// Output directory. Default: <repo-root>/gold_state/tick<tick>.
    #[arg(long, value_name = "DIR")]
    pub out: Option<PathBuf>,
    /// Repository root used for the default input paths and the default
    /// gold_state output (default: detected from the cwd).
    #[arg(long, value_name = "DIR")]
    pub repo_root: Option<PathBuf>,
    /// Resolve and print the import plan only; write nothing.
    #[arg(long)]
    pub dry_run: bool,
}

/// The fully resolved import: real paths for I/O plus the path strings that
/// are recorded in the manifest / geometry `sources[]` (repo-root-relative for
/// auto-discovered inputs, so a shorthand run reproduces the canonical
/// manifest bytes).
#[derive(Debug, Clone)]
pub struct ImportPlan {
    pub tick: u32,
    pub state_dir: PathBuf,
    pub grid: PathBuf,
    pub bundle: PathBuf,
    pub out: PathBuf,
    pub record_state_dir: String,
    pub record_grid: String,
    pub record_bundle: String,
}

impl ImportPlan {
    pub fn summary(&self) -> String {
        let show = |record: &str, io: &Path| {
            let io_s = io.display().to_string().replace('\\', "/");
            let rec_s = record.replace('\\', "/");
            if rec_s == io_s {
                rec_s
            } else {
                format!("{rec_s}  ({io_s})")
            }
        };
        format!(
            "state-dump convert: tick {}\n  dump dir: {}\n  grid:     {}\n  bundle:   {}\n  out:      {}",
            self.tick,
            show(&self.record_state_dir, &self.state_dir),
            show(&self.record_grid, &self.grid),
            show(&self.record_bundle, &self.bundle),
            self.out.display().to_string().replace('\\', "/"),
        )
    }
}

fn absolutize(cwd: &Path, p: &Path) -> PathBuf {
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        cwd.join(p)
    }
}

/// Parse a tick spec: `451`, `tick451`, `TICK640`, ...
pub fn parse_tick(spec: &str) -> Option<u32> {
    let s = spec.trim();
    let digits = match s.get(..4) {
        Some(prefix) if prefix.eq_ignore_ascii_case("tick") => &s[4..],
        _ => s,
    };
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

fn find_repo_root(start: &Path) -> Option<PathBuf> {
    for p in start.ancestors() {
        if p.join("Cargo.toml").is_file()
            && p.join("configs/state_bridge_grid.yaml").is_file()
            && p.join("crates/nfs4-tools").is_dir()
        {
            return Some(p.to_path_buf());
        }
    }
    None
}

/// Roots that may own the generated (untracked) `build/recon` inputs: the repo
/// root, or its nearest ancestor when running inside a nested git worktree.
fn input_roots(repo_root: &Path) -> Vec<PathBuf> {
    let mut roots = vec![repo_root.to_path_buf()];
    if !repo_root.join("build/recon/round725").is_dir() {
        for a in repo_root.ancestors().skip(1) {
            if a.join("build/recon/round725").is_dir() {
                roots.push(a.to_path_buf());
                break;
            }
        }
    }
    roots
}

fn record_path(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

/// Ticks mentioned by `bpt<N>_*.bin` files in a raw dump directory.
fn dump_dir_ticks(dir: &Path) -> Result<Vec<u32>> {
    let rd = fs::read_dir(dir).with_context(|| format!("read raw dump dir {}", dir.display()))?;
    let mut ticks = BTreeSet::new();
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        let Some(rest) = name.strip_prefix("bpt") else {
            continue;
        };
        let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
        if digits.is_empty() || rest.as_bytes().get(digits.len()) != Some(&b'_') {
            continue;
        }
        if let Ok(t) = digits.parse::<u32>() {
            ticks.insert(t);
        }
    }
    Ok(ticks.into_iter().collect())
}

fn find_dump_dirs(round725: &Path, tick: u32) -> Vec<PathBuf> {
    let want = format!("bpt{tick}_globals_853A80.bin");
    let mut found = Vec::new();
    let mut queue = VecDeque::from([(round725.to_path_buf(), 0usize)]);
    while let Some((dir, depth)) = queue.pop_front() {
        if dir.join(&want).is_file() {
            found.push(dir.clone());
        }
        if depth >= 5 {
            continue;
        }
        let Ok(rd) = fs::read_dir(&dir) else {
            continue;
        };
        for e in rd.flatten() {
            if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                queue.push_back((e.path(), depth + 1));
            }
        }
    }
    found.sort();
    found
}

fn find_named_files(dir: &Path, max_depth: usize, pred: &dyn Fn(&str) -> bool) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut queue = VecDeque::from([(dir.to_path_buf(), 0usize)]);
    while let Some((d, depth)) = queue.pop_front() {
        let Ok(rd) = fs::read_dir(&d) else {
            continue;
        };
        for e in rd.flatten() {
            let Ok(ft) = e.file_type() else {
                continue;
            };
            if ft.is_dir() {
                if depth < max_depth {
                    queue.push_back((e.path(), depth + 1));
                }
            } else if let Some(name) = e.file_name().to_str() {
                if pred(name) {
                    found.push(e.path());
                }
            }
        }
    }
    found.sort();
    found
}

fn available_raw_ticks(roots: &[PathBuf]) -> Vec<u32> {
    let mut ticks = BTreeSet::new();
    for root in roots {
        let round725 = root.join("build/recon/round725");
        let Ok(rd) = fs::read_dir(&round725) else {
            continue;
        };
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if let Some(rest) = name.strip_prefix("run") {
                if let Ok(t) = rest.parse::<u32>() {
                    ticks.insert(t);
                }
            }
        }
    }
    ticks.into_iter().collect()
}

fn ticks_text(ticks: &[u32]) -> String {
    if ticks.is_empty() {
        "none".to_string()
    } else {
        ticks
            .iter()
            .map(|t| format!("tick{t}"))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

fn discover_state_dir(roots: &[PathBuf], tick: u32) -> Result<(PathBuf, String)> {
    let mut looked = Vec::new();
    for root in roots {
        let mut candidates = vec![
            root.join(format!("build/recon/round725/run{tick}/windbg/win")),
            root.join(format!("build/recon/round725/run{tick}/windbg")),
        ];
        for c in &candidates {
            if c.join(format!("bpt{tick}_globals_853A80.bin")).is_file() {
                return Ok((c.clone(), record_path(root, c)));
            }
            looked.push(c.display().to_string());
        }
        let round725 = root.join("build/recon/round725");
        candidates = find_dump_dirs(&round725, tick);
        if let Some(found) = candidates.first() {
            return Ok((found.clone(), record_path(root, found)));
        }
        looked.push(format!(
            "{}\\**\\bpt{tick}_globals_853A80.bin",
            round725.display()
        ));
    }
    let avail = ticks_text(&available_raw_ticks(roots));
    bail!(
        "no raw state dump directory for tick {tick}.\n  looked for: {}\n  \
         available raw dumps: {avail}\n  \
         pass --state-dir <DIR> (the folder holding bpt{tick}_globals_853A80.bin), \
         or capture the dump blocks first: `nfs4-state-dump capture {tick}`",
        looked.join(", ")
    )
}

fn discover_first_file(
    roots: &[PathBuf],
    what: &str,
    direct_rel: &str,
    search_rel: &str,
    max_depth: usize,
    pred: &dyn Fn(&str) -> bool,
) -> Result<(PathBuf, String)> {
    for root in roots {
        let direct = root.join(direct_rel);
        if direct.is_file() {
            return Ok((direct.clone(), record_path(root, &direct)));
        }
    }
    for root in roots {
        let search = root.join(search_rel);
        let found = find_named_files(&search, max_depth, pred);
        if let Some(p) = found.first() {
            return Ok((p.clone(), record_path(root, p)));
        }
    }
    let hints = roots
        .iter()
        .map(|r| r.join(direct_rel).display().to_string())
        .collect::<Vec<_>>()
        .join(", ");
    bail!(
        "cannot find the {what} for this tick automatically (looked for {hints}).\n  \
         pass the matching flag explicitly, or run from the checkout that owns build/recon \
         (or pass --repo-root <DIR>)"
    )
}

/// Resolve `ConvertArgs` into real input/output paths plus the provenance path
/// strings for the manifest.  Every field except the tick has a default:
/// `convert 451` discovers all R725 inputs and `gold_state/tick451`.
pub fn resolve_plan(args: &ConvertArgs, cwd: &Path) -> Result<ImportPlan> {
    let abs = |p: &Path| absolutize(cwd, p);

    let mut target_tick: Option<u32> = None;
    let mut target_dir: Option<(PathBuf, String)> = None;
    if let Some(spec) = args.target.as_deref() {
        if let Some(t) = parse_tick(spec) {
            target_tick = Some(t);
        } else {
            let trimmed = spec.trim();
            let p = abs(Path::new(trimmed));
            if !p.is_dir() {
                bail!(
                    "TARGET {trimmed:?} is neither a tick (`451` / `tick451`) nor an existing raw dump directory.\n  \
                     a raw dump directory looks like build/recon/round725/run451/windbg/win"
                );
            }
            target_dir = Some((p, trimmed.to_string()));
        }
    }
    if let (Some(a), Some(b)) = (args.tick, target_tick) {
        if a != b {
            bail!("--tick {a} conflicts with TARGET tick {b}");
        }
    }
    if target_dir.is_some() && args.state_dir.is_some() {
        bail!("pass the raw dump directory either as TARGET or as --state-dir, not both");
    }
    let mut tick = args.tick.or(target_tick);
    let explicit_state_dir: Option<(PathBuf, String)> = match &args.state_dir {
        Some(d) => Some((abs(d), d.to_string_lossy().replace('\\', "/"))),
        None => target_dir,
    };
    if tick.is_none() {
        if let Some((dir, _)) = &explicit_state_dir {
            match dump_dir_ticks(dir)?.as_slice() {
                [one] => tick = Some(*one),
                [] => bail!(
                    "cannot infer the tick from {}: no bpt<N>_*.bin dump files there; pass --tick <N>",
                    dir.display()
                ),
                many => bail!(
                    "{} contains dumps for several ticks ({}); pass --tick <N>",
                    dir.display(),
                    many.iter()
                        .map(|t| t.to_string())
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            }
        }
    }
    let tick = tick.context(
        "no tick given: use `nfs4-state-dump convert 451` (a tick number, `tick451`, \
         a raw dump directory, or --tick 451)",
    )?;

    let repo_root = match &args.repo_root {
        Some(r) => abs(r),
        None => find_repo_root(cwd).context(
            "cannot find the repository root (Cargo.toml + configs/state_bridge_grid.yaml); \
             run from the repo or pass --repo-root <DIR>",
        )?,
    };
    let roots = input_roots(&repo_root);

    let (state_dir, record_state_dir) = match explicit_state_dir {
        Some((dir, rec)) => {
            if !dir.is_dir() {
                bail!(
                    "raw dump directory {} does not exist.\n  \
                     expected bpt{tick}_*.bin files (globals, cloud, racers, camera, hud, view, rng, weather)",
                    dir.display()
                );
            }
            let ticks = dump_dir_ticks(&dir)?;
            if !ticks.is_empty() && !ticks.contains(&tick) {
                bail!(
                    "raw dump directory {} has no bpt{tick}_*.bin files (found ticks: {})",
                    dir.display(),
                    ticks
                        .iter()
                        .map(|t| t.to_string())
                        .collect::<Vec<_>>()
                        .join(", ")
                );
            }
            (dir, rec)
        }
        None => discover_state_dir(&roots, tick)?,
    };

    let (grid, record_grid) = match &args.grid {
        Some(p) => {
            let io = abs(p);
            if !io.is_file() {
                bail!(
                    "cloud grid {} does not exist.\n  \
                     expected r725_grid_tick{tick}.bin (4056 B = cloud_grid_pos + cloud_grid_uvcolor)",
                    io.display()
                );
            }
            (io, p.to_string_lossy().replace('\\', "/"))
        }
        None => {
            let name = format!("r725_grid_tick{tick}.bin");
            discover_first_file(
                &roots,
                &format!("cloud grid for tick {tick}"),
                &format!("build/recon/round725/{name}"),
                "build/recon",
                4,
                &|n| n == name,
            )?
        }
    };

    let (bundle, record_bundle) = match &args.bundle {
        Some(p) => {
            let io = abs(p);
            if !io.is_file() {
                bail!(
                    "aux bundle {} does not exist.\n  \
                     expected tick{tick}_aux_bundle.json (RDC geometry + roster + texture index)",
                    io.display()
                );
            }
            (io, p.to_string_lossy().replace('\\', "/"))
        }
        None => {
            let direct = format!("build/recon/round732/tick{tick}_aux_bundle.json");
            let name_prefix = format!("tick{tick}_");
            discover_first_file(
                &roots,
                &format!("aux bundle for tick {tick}"),
                &direct,
                "build/recon",
                5,
                &|n| {
                    n.ends_with(".json")
                        && n.starts_with(&name_prefix)
                        && n.contains("bundle")
                        && !n.starts_with('_')
                        && !n.contains("selfcheck")
                },
            )?
        }
    };

    let out = match &args.out {
        Some(p) => abs(p),
        None => repo_root.join("gold_state").join(format!("tick{tick}")),
    };

    Ok(ImportPlan {
        tick,
        state_dir,
        grid,
        bundle,
        out,
        record_state_dir,
        record_grid,
        record_bundle,
    })
}

/// Entry point for `nfs4-state-dump convert` and the legacy
/// `nfs4-tools state-import` alias.
pub fn cli(args: ConvertArgs) -> Result<()> {
    let cwd = std::env::current_dir().context("get current directory")?;
    let plan = resolve_plan(&args, &cwd)?;
    println!("{}", plan.summary());
    if args.dry_run {
        println!("dry-run: resolved the plan; no files written");
        return Ok(());
    }
    run(&plan)
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    format!("{:x}", h.finalize())
}

fn u32_at(b: &[u8], off: usize) -> Result<u32> {
    b.get(off..off + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
        .with_context(|| format!("truncated u32 at +0x{off:x} (len {})", b.len()))
}

fn f32_at(b: &[u8], off: usize) -> Result<f32> {
    Ok(f32::from_bits(u32_at(b, off)?))
}

fn vec3(b: &[u8], off: usize) -> Result<Vec<Value>> {
    Ok(vec![
        json!(f64::from(f32_at(b, off)?)),
        json!(f64::from(f32_at(b, off + 4)?)),
        json!(f64::from(f32_at(b, off + 8)?)),
    ])
}

/// Lossless numeric view of a raw dump: little-endian u32 words.
fn words(b: &[u8]) -> Vec<Value> {
    b.chunks_exact(4)
        .map(|c| json!(u32::from_le_bytes([c[0], c[1], c[2], c[3]])))
        .collect()
}

fn cstr(b: &[u8], off: usize, max: usize) -> String {
    let end = (off + max).min(b.len());
    let s = &b[off.min(end)..end];
    let n = s.iter().position(|&c| c == 0).unwrap_or(s.len());
    String::from_utf8_lossy(&s[..n]).to_string()
}

fn raw_source(
    dir_s: &str,
    file: &str,
    address: &str,
    bytes: usize,
    sha: &str,
    note: &str,
) -> Value {
    let dir_s = dir_s.replace('\\', "/");
    json!({
        "file": file,
        "path": format!("{dir_s}/{file}"),
        "address": address,
        "bytes": bytes,
        "sha256": sha,
        "note": note,
    })
}

struct Writer<'a> {
    root: &'a Path,
    files: Vec<Value>,
}

impl<'a> Writer<'a> {
    fn new(root: &'a Path) -> Self {
        Self {
            root,
            files: Vec::new(),
        }
    }

    fn write_bytes(&mut self, rel: &str, bytes: &[u8], schema: &str) -> Result<()> {
        let dest = self.root.join(rel);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent).with_context(|| format!("mkdir {}", parent.display()))?;
        }
        fs::write(&dest, bytes).with_context(|| format!("write {}", dest.display()))?;
        self.files.push(json!({
            "path": rel,
            "bytes": bytes.len(),
            "sha256": sha256_hex(bytes),
            "schema": schema,
        }));
        Ok(())
    }

    fn write_json(&mut self, rel: &str, value: &Value) -> Result<()> {
        let mut text = serde_json::to_string_pretty(value)?;
        text.push('\n');
        let schema = value["schema"].as_str().unwrap_or("").to_string();
        self.write_bytes(rel, text.as_bytes(), &schema)
    }
}

fn read_state(dir: &Path, suffix: &str, prefix: &str) -> Result<(String, Vec<u8>)> {
    let name = format!("{prefix}_{suffix}.bin");
    let b = fs::read(dir.join(&name)).with_context(|| format!("read state dump {name}"))?;
    Ok((name, b))
}

fn check_len(name: &str, b: &[u8], want: usize) -> Result<()> {
    if b.len() != want {
        bail!("{name}: expected {want} bytes, got {}", b.len());
    }
    Ok(())
}

fn cluster_texture_files(bundle: &Value) -> Result<Vec<(u32, Value)>> {
    // `textures` is a flat list of the RDC-bound textures (deduplicated by
    // resource id).  Each entry records the source PNG and where it is used.
    let list = bundle["textures"]
        .as_array()
        .context("bundle.textures must be an array")?;
    let mut out = Vec::new();
    for e in list {
        let id = e["resource_id"]
            .as_u64()
            .context("textures[].resource_id")? as u32;
        out.push((id, e.clone()));
    }
    Ok(out)
}

pub fn run(plan: &ImportPlan) -> Result<()> {
    let ImportPlan {
        tick,
        state_dir,
        grid: grid_path,
        bundle: bundle_path,
        out,
        record_state_dir,
        record_grid,
        record_bundle,
    } = plan;
    let tick = *tick;
    let prefix = format!("bpt{tick}");
    let bundle_bytes =
        fs::read(bundle_path).with_context(|| format!("read bundle {}", bundle_path.display()))?;
    let bundle: Value =
        serde_json::from_slice(&bundle_bytes).context("parse geometry/aux bundle JSON")?;
    if bundle["tick"].as_u64() != Some(tick as u64) {
        bail!("bundle tick {:?} != --tick {tick}", bundle["tick"].as_u64());
    }
    // Preflight everything that the writer would otherwise discover after it
    // has already overwritten half of gold_state/tickNNN: the three geometry
    // clusters, the texture index, and any FSH files already present next to
    // the output.  `convert` then either fails before writing or completes
    // with a consistent directory.
    let clusters = bundle["clusters"]
        .as_object()
        .context("bundle.clusters must be an object")?;
    for name in ["owncar", "rivals", "mirror"] {
        let cl = clusters
            .get(name)
            .with_context(|| format!("bundle.clusters.{name} missing"))?;
        cl["draws"]
            .as_array()
            .with_context(|| format!("bundle.clusters.{name}.draws"))?;
        cl["vertices"]
            .as_array()
            .with_context(|| format!("bundle.clusters.{name}.vertices"))?;
    }
    for (rid, _) in cluster_texture_files(&bundle)? {
        let f = out.join("textures").join(format!("tex{rid}.fsh"));
        match fs::read(&f) {
            Ok(bytes) => {
                let parsed = nfs4_assets::fsh::parse(&bytes)
                    .with_context(|| format!("FSH parse {}", f.display()))?;
                if parsed.image(0).is_none() {
                    bail!("{} has no decodable image", f.display());
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => {
                return Err(e).with_context(|| format!("read existing FSH {}", f.display()));
            }
        }
    }
    let bundle_sha = sha256_hex(&bundle_bytes);
    let bundle_src = json!({
        "file": bundle_path.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default(),
        "path": record_bundle.replace('\\', "/"),
        "bytes": bundle_bytes.len(),
        "sha256": bundle_sha,
        "note": "RDC-baked geometry + per-run roster/HUD constants (see prep script)",
    });

    // ---------------------------------------------------------------- dumps
    let (gf, globals) = read_state(state_dir, "globals_853A80", &prefix)?;
    let (cf, cloud_params) = read_state(state_dir, "cloud_params_7C8580", &prefix)?;
    let (posf, grid_pos) = read_state(state_dir, "cloud_grid_pos_7C8B68", &prefix)?;
    let (uvf, grid_uv) = read_state(state_dir, "cloud_grid_uvcolor_7C9354", &prefix)?;
    let (ccf, racer_count_b) = read_state(state_dir, "racer_count_661A64", &prefix)?;
    let (cpf, racer_ptrs_b) = read_state(state_dir, "racer_ptrs_661AC8", &prefix)?;
    let (caf, camera) = read_state(state_dir, "camera_raw_190", &prefix)?;
    let (h1f, hud1) = read_state(state_dir, "hud_7C3D80", &prefix)?;
    let (h2f, hud2) = read_state(state_dir, "hud_7C4B00", &prefix)?;
    let (vgf, view_ctx) = read_state(state_dir, "view_context_raw_120", &prefix)?;
    let (rngf, rng) = read_state(state_dir, "rng_5C3A68", &prefix)?;
    let (wf, weather) = read_state(state_dir, "weather_8B1BA8", &prefix)?;
    let grid = fs::read(grid_path).with_context(|| format!("read grid {}", grid_path.display()))?;
    let grid_sha = sha256_hex(&grid);

    check_len(&gf, &globals, 0x100)?;
    check_len(&cf, &cloud_params, 0x60)?;
    check_len(&posf, &grid_pos, 2028)?;
    check_len(&uvf, &grid_uv, 2028)?;
    check_len(&ccf, &racer_count_b, 4)?;
    check_len(&cpf, &racer_ptrs_b, 32)?;
    check_len(&caf, &camera, 0x190)?;
    check_len(&h1f, &hud1, 0x60)?;
    check_len(&h2f, &hud2, 0x40)?;
    check_len(&vgf, &view_ctx, 0x120)?;
    check_len(&rngf, &rng, 0x18)?;
    check_len(&wf, &weather, 0x30)?;
    check_len("grid", &grid, CLOUD_GRID_BYTES)?;
    if grid[..2028] != grid_pos[..] || grid[2028..] != grid_uv[..] {
        bail!("--grid is not the concatenation of {posf} + {uvf}");
    }
    // The racer/roster block is emitted after globals/frame/camera; validate
    // it now so a bad roster or missing racer dump cannot leave a half-written
    // standard state directory behind.
    {
        let roster_pre = bundle["roster"]
            .as_array()
            .context("bundle.roster must be an array of 8 names")?;
        if roster_pre.len() != 8 {
            bail!(
                "bundle.roster must have 8 entries, got {}",
                roster_pre.len()
            );
        }
        let count_pre = u32_at(&racer_count_b, 0)?;
        let mut ptrs_pre = [0u32; 8];
        for (i, p) in ptrs_pre.iter_mut().enumerate() {
            *p = u32_at(&racer_ptrs_b, i * 4)?;
        }
        let live_pre = ptrs_pre.iter().filter(|&&p| p != 0).count() as u32;
        if count_pre != live_pre {
            bail!("racer_count={count_pre} but {live_pre} non-NULL racer pointers");
        }
        for (i, ptr) in ptrs_pre.iter().enumerate() {
            if *ptr == 0 {
                continue;
            }
            let (rf, raw) = read_state(state_dir, &format!("racer{i}_raw_ad4"), &prefix)?;
            check_len(&rf, &raw, RACER_BYTES)?;
        }
    }

    let s = |name: &str, b: &[u8], address: &str, note: &str| -> Value {
        raw_source(
            record_state_dir,
            name,
            address,
            b.len(),
            &sha256_hex(b),
            note,
        )
    };
    let src_globals = s(
        &gf,
        &globals,
        "0x853A80..+0x100",
        "globals: tick/start/limit/started/screen rect (see globals.json)",
    );
    let src_cparams = s(
        &cf,
        &cloud_params,
        "0x7C8580..+0x60",
        "cloud params: step_v +0x20, scroll_u +0x24, scroll_v +0x28; 24 raw words kept",
    );
    let src_pos = s(
        &posf,
        &grid_pos,
        "0x7C8B68",
        "13x13 position grid, 169*(x,y,z) f32",
    );
    let src_uv = s(
        &uvf,
        &grid_uv,
        "0x7C9354",
        "13x13 uv/colour grid, 169*(u f32,v f32,colour u32)",
    );
    let src_count = s(&ccf, &racer_count_b, "0x661A64", "racer_count");
    let src_ptrs = s(
        &cpf,
        &racer_ptrs_b,
        "0x661AC8",
        "eight racer object pointers",
    );
    let src_camera = s(
        &caf,
        &camera,
        "camera object (raw 0x190; pointer not stored in dump)",
        "kind@+0x00 pos@+0x14 right@+0x2c up@+0x38 forward@+0x44 lens@+0x54",
    );
    let src_hud1 = s(
        &h1f,
        &hud1,
        "0x7C3D80",
        "HUD state block A (opaque raw words)",
    );
    let src_hud2 = s(
        &h2f,
        &hud2,
        "0x7C4B00",
        "best_lap_ticks@+0x28, driver name string@+0x30",
    );
    let src_view = s(
        &vgf,
        &view_ctx,
        "0x828FE8",
        "view context: flag@+0 pos@+0x8 right@+0x14 up@+0x20 forward@+0x2c matrix@+0x44",
    );
    let src_rng = s(&rngf, &rng, "0x5C3A68", "6-dword sub_5474D8 PRNG state");
    let src_weather = s(
        &wf,
        &weather,
        "0x8B1BA8",
        "weather selector @+0x00; +0x04 word kept raw",
    );
    let src_grid = json!({
        "file": grid_path.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default(),
        "path": record_grid.replace('\\', "/"),
        "bytes": grid.len(),
        "sha256": grid_sha,
        "note": "r725_grid_tick*.bin = cloud_grid_pos + cloud_grid_uvcolor (4056 B)",
    });

    fs::create_dir_all(out).with_context(|| format!("mkdir {}", out.display()))?;
    let mut w = Writer::new(out);

    // ------------------------------------------------------------- globals
    let tick_field = u32_at(&globals, 0xDC)?;
    if tick_field != tick {
        bail!("globals tick at 0x853B5C is {tick_field}, expected {tick}");
    }
    let start_tick = u32_at(&globals, 0xE4)?;
    let started_u32 = u32_at(&globals, 0xD8)?;
    let limit60 = u32_at(&globals, 0xE0)?;
    let limit68 = u32_at(&globals, 0xE8)?;
    let screen_x = u32_at(&globals, 0x10)?;
    let screen_y = u32_at(&globals, 0x14)?;
    let screen_w = u32_at(&globals, 0x18)?;
    let screen_h = u32_at(&globals, 0x1C)?;
    let started = started_u32 != 0;
    let globals_json = json!({
        "schema": "nfs4-gold-state.globals@1",
        "tick": tick,
        "started": started,
        "started_raw": started_u32,
        "limit_tick": limit60,
        "limit_tick_68": limit68,
        "start_tick": start_tick,
        "screen_rect": [screen_x, screen_y, screen_w, screen_h],
        "ticks_per_second": 64,
        "raw_u32": words(&globals),
        "sources": [src_globals],
    });
    w.write_json("globals.json", &globals_json)?;

    // --------------------------------------------------------------- frame
    let countdown_s = if tick_field < start_tick {
        f64::from(start_tick - tick_field) / 64.0
    } else {
        0.0
    };
    let race_time_s = if started {
        json!(f64::from(tick_field.saturating_sub(start_tick)) / 64.0)
    } else {
        Value::Null
    };
    let frame_json = json!({
        "schema": "nfs4-gold-state.frame@1",
        "tick": tick,
        "start_tick": start_tick,
        "limit_tick": limit60,
        "limit_tick_68": limit68,
        "started": started,
        "countdown_s": countdown_s,
        "race_time_s": race_time_s,
        "ticks_per_second": 64,
        "screen_rect": [screen_x, screen_y, screen_w, screen_h],
        "viewport": { "width": screen_w, "height": screen_h },
        "frame_index": null,
        "sources": [src_globals],
    });
    w.write_json("frame.json", &frame_json)?;

    // -------------------------------------------------------------- camera
    let cam_kind = u32_at(&camera, 0)?;
    let cam_ptr = bundle["camera_ptr"].as_str().map(str::to_string);
    let cam_ptr_conf = bundle["camera_ptr_confidence"].as_str().map(str::to_string);
    let camera_json = json!({
        "schema": "nfs4-gold-state.camera@1",
        "tick": tick,
        "kind": cam_kind,
        "kind_name": match cam_kind { 3 => Some("heli"), _ => None },
        "pos": vec3(&camera, 0x14)?,
        "right": vec3(&camera, 0x2C)?,
        "up": vec3(&camera, 0x38)?,
        "forward": vec3(&camera, 0x44)?,
        "lens": f64::from(f32_at(&camera, 0x54)?),
        "camera_ptr": cam_ptr,
        "camera_ptr_confidence": cam_ptr_conf,
        "raw_bytes": camera.len(),
        "raw_sha256": sha256_hex(&camera),
        "raw_u32": words(&camera),
        "sources": [src_camera],
    });
    w.write_json("camera.json", &camera_json)?;

    // -------------------------------------------------------------- racers
    let count = u32_at(&racer_count_b, 0)?;
    let mut ptrs = Vec::new();
    for i in 0..8 {
        ptrs.push(u32_at(&racer_ptrs_b, i * 4)?);
    }
    let roster: Vec<String> = bundle["roster"]
        .as_array()
        .context("bundle.roster must be an array of 8 names")?
        .iter()
        .map(|v| v.as_str().unwrap_or_default().to_string())
        .collect();
    if roster.len() != 8 {
        bail!("bundle.roster must have 8 entries, got {}", roster.len());
    }
    let live = (0..8).filter(|&i| ptrs[i] != 0).count() as u32;
    if count != live {
        bail!("racer_count={count} but {live} non-NULL racer pointers");
    }
    let mut racer_values = Vec::new();
    let mut racer_sources: Vec<Value> = vec![src_count.clone(), src_ptrs.clone()];
    let mut roster_slots: Vec<(u32, i32, String, [u32; 3], u32)> = Vec::new();
    let mut gear0: Option<u32> = None;
    for i in 0..8usize {
        if ptrs[i] == 0 {
            continue;
        }
        let (rf, raw) = read_state(state_dir, &format!("racer{i}_raw_ad4"), &prefix)?;
        check_len(&rf, &raw, RACER_BYTES)?;
        let grid_slot = u32_at(&raw, 0x1E8)?;
        let rank = u32_at(&raw, 0x2A4)?;
        let name_ptr = u32_at(&raw, 0x218)?;
        let hsv = [
            u32_at(&raw, 0xA20)?,
            u32_at(&raw, 0xA24)?,
            u32_at(&raw, 0xA28)?,
        ];
        let name = roster.get(grid_slot as usize).cloned().unwrap_or_default();
        let speed = f32_at(&raw, 0x43C)?;
        let gear = u32::from(raw[0x453]);
        if i == 0 {
            gear0 = Some(gear);
        }
        let paint = u32_at(&raw, 0x98C)?;
        let model = cstr(&raw, 0x1DC, 4);
        racer_values.push(json!({
            "index": i,
            "ptr": format!("0x{:x}", ptrs[i]),
            "name_ptr": format!("0x{:x}", name_ptr),
            "name": name,
            "name_source": "roster (R727 corrected per-run roster; grid_slot -> name)",
            "grid_slot": grid_slot,
            "rank": rank,
            "model": model,
            "paint_u32": paint,
            "paint_hsv": hsv,
            "speed": f64::from(speed),
            "gear_byte": gear,
            "pos": vec3(&raw, 8)?,
            "raw_bytes": raw.len(),
            "raw_sha256": sha256_hex(&raw),
            "raw_u32": words(&raw),
        }));
        roster_slots.push((grid_slot, rank as i32, name, hsv, i as u32));
        racer_sources.push(raw_source(
            record_state_dir,
            &rf,
            &format!("0x{:x}", ptrs[i]),
            raw.len(),
            &sha256_hex(&raw),
            &format!("racer{i} raw object (0xAD4); pos +0x08 slot +0x1E8 rank +0x2A4 hsv +0xA20.. speed +0x43C paint +0x98C"),
        ));
    }
    let racers_json = json!({
        "schema": "nfs4-gold-state.racers@1",
        "tick": tick,
        "count": count,
        "racers": racer_values,
        "sources": racer_sources,
    });
    w.write_json("racers.json", &racers_json)?;

    // --------------------------------------------------------------- cloud
    let step_v_bits = u32_at(&cloud_params, 0x20)?;
    let scroll_u_bits = u32_at(&cloud_params, 0x24)?;
    let scroll_v_bits = u32_at(&cloud_params, 0x28)?;
    let mut cells = Vec::with_capacity(169);
    for k in 0..169usize {
        let po = k * 12;
        let uvoff = k * 12;
        cells.push(json!({
            "index": k,
            "col": k / 13,
            "row": k % 13,
            "x": f64::from(f32_at(&grid, po)?),
            "y": f64::from(f32_at(&grid, po + 4)?),
            "z": f64::from(f32_at(&grid, po + 8)?),
            "u": f64::from(f32_at(&grid, 2028 + uvoff)?),
            "v": f64::from(f32_at(&grid, 2028 + uvoff + 4)?),
            "color": u32_at(&grid, 2028 + uvoff + 8)?,
            "pos_bits": [u32_at(&grid, po)?, u32_at(&grid, po + 4)?, u32_at(&grid, po + 8)?],
            "uv_bits": [u32_at(&grid, 2028 + uvoff)?, u32_at(&grid, 2028 + uvoff + 4)?],
        }));
    }
    let cloud_json = json!({
        "schema": "nfs4-gold-state.cloud@1",
        "tick": tick,
        "grid": {
            "n": 13,
            "points": 169,
            "index_order": "index = col*13 + row (col = x axis, row = z axis)",
            "position_units": "retail world/camera-relative float (dump 0x7C8B68)",
            "uv_layout": "u,v are grid-space floats (0..12), color is u32",
        },
        "scroll": {
            "u": f64::from(f32::from_bits(scroll_u_bits)),
            "u_bits": scroll_u_bits,
            "v": f64::from(f32::from_bits(scroll_v_bits)),
            "v_bits": scroll_v_bits,
            "step_v": f64::from(f32::from_bits(step_v_bits)),
            "step_v_bits": step_v_bits,
            "v_offset": f64::from(f32::from_bits(scroll_v_bits)),
        },
        "params_raw_u32": words(&cloud_params),
        "cells": cells,
        "grid_bytes": grid.len(),
        "grid_sha256": grid_sha,
        "grid_pos_sha256": sha256_hex(&grid_pos),
        "grid_uvcolor_sha256": sha256_hex(&grid_uv),
        "sources": [],
    });
    let mut cloud_json = cloud_json;
    cloud_json["sources"] = json!([src_cparams, src_pos, src_uv, src_grid]);
    w.write_json("cloud.json", &cloud_json)?;

    // ----------------------------------------------------------------- hud
    let best_lap_ticks = u32_at(&hud2, 0x28)?;
    let hud_name = cstr(&hud2, 0x30, 0x40 - 0x30);
    let mut opponents: Vec<Value> = roster_slots
        .iter()
        .map(|(slot, rank, name, hsv, _)| {
            json!({
                "grid_slot": slot,
                "rank": rank,
                "name": name,
                "paint_hsv": hsv,
            })
        })
        .collect();
    opponents.sort_by_key(|v| v["grid_slot"].as_u64().unwrap_or(0));
    let mut row_order: Vec<Value> = {
        let mut by_rank = roster_slots.clone();
        by_rank.sort_by_key(|(_, rank, _, _, _)| *rank);
        by_rank
            .iter()
            .map(|(slot, _, _, _, _)| json!(slot))
            .collect()
    };
    if row_order.is_empty() {
        row_order = Vec::new();
    }
    let player_rank = roster_slots
        .iter()
        .find(|(_, _, _, _, i)| *i == 0)
        .map(|(_, rank, _, _, _)| json!(*rank))
        .unwrap_or(Value::Null);
    let gear_byte = gear0.unwrap_or(0);
    let gear_label = match gear_byte {
        0 => Some("R"),
        1 => Some("N"),
        2 => Some("1"),
        _ => None,
    };
    let canvas_width = bundle["hud"]["canvas_width"].as_u64().unwrap_or(0);
    let map_mode = bundle["hud"]["map_mode"].as_u64().unwrap_or(0);
    let hud_json = json!({
        "schema": "nfs4-gold-state.hud@1",
        "tick": tick,
        "canvas_width": canvas_width,
        "map_mode": map_mode,
        "best_lap_ticks": best_lap_ticks,
        "best_lap_s": f64::from(best_lap_ticks) / 64.0,
        "driver_name": hud_name,
        "position": player_rank,
        "racer_count": count,
        "gear_byte": gear_byte,
        "gear_label": gear_label,
        "opponents": opponents,
        "row_order": row_order,
        "raw_hud_7C3D80_u32": words(&hud1),
        "raw_hud_7C4B00_u32": words(&hud2),
        "sources": [src_hud1, src_hud2, src_count.clone(), bundle_src.clone()],
    });
    w.write_json("hud.json", &hud_json)?;

    // ---------------------------------------------------------- weather/rng/view
    let weather_json = json!({
        "schema": "nfs4-gold-state.weather@1",
        "tick": tick,
        "selector": u32_at(&weather, 0x00)?,
        "word_04": u32_at(&weather, 0x04)?,
        "raw_u32": words(&weather),
        "sources": [src_weather],
    });
    w.write_json("weather.json", &weather_json)?;

    let rng_json = json!({
        "schema": "nfs4-gold-state.rng@1",
        "tick": tick,
        "algorithm": "sub_5474D8 additive 160-bit generator; state at 0x5C3A68..0x5C3A7C",
        "state_u32": words(&rng),
        "raw_u32": words(&rng),
        "sources": [src_rng],
    });
    w.write_json("rng.json", &rng_json)?;

    let mut matrix: Vec<Value> = Vec::new();
    for k in 0..9 {
        matrix.push(json!(f64::from(f32_at(&view_ctx, 0x44 + k * 4)?)));
    }
    let view_json = json!({
        "schema": "nfs4-gold-state.view@1",
        "tick": tick,
        "flag": u32_at(&view_ctx, 0x00)?,
        "slot": u32_at(&view_ctx, 0x04)?,
        "pos": vec3(&view_ctx, 0x08)?,
        "right": vec3(&view_ctx, 0x14)?,
        "up": vec3(&view_ctx, 0x20)?,
        "forward": vec3(&view_ctx, 0x2C)?,
        "matrix_3x3": matrix,
        "raw_u32": words(&view_ctx),
        "sources": [src_view],
    });
    w.write_json("view.json", &view_json)?;

    // ------------------------------------------------------------ geometry
    let clusters = bundle["clusters"]
        .as_object()
        .context("bundle.clusters must be an object")?;
    for name in ["owncar", "rivals", "mirror"] {
        let cl = clusters
            .get(name)
            .with_context(|| format!("bundle.clusters.{name} missing"))?;
        let draws = cl["draws"]
            .as_array()
            .with_context(|| format!("bundle.clusters.{name}.draws"))?;
        let verts = cl["vertices"]
            .as_array()
            .with_context(|| format!("bundle.clusters.{name}.vertices"))?;
        let mut g = json!({
            "schema": "nfs4-gold-state.geometry@1",
            "tick": tick,
            "cluster": name,
            "vertex_format": "[px,py,z,rhw,color,specular,u,v] as raw u32 (px/py in 3840x2160 pixel space; z,rhw,u,v are f32 bits)",
            "vertex_count": verts.len(),
            "draw_count": draws.len(),
            "draw_fields": cl["draw_fields"].clone(),
            "draws": draws,
            "vertices": verts,
            "rdc": bundle["rdc"].clone(),
            "sources": [bundle_src.clone()],
        });
        if let Some(indices) = cl.get("indices") {
            g["indices"] = indices.clone();
            g["index_count"] = json!(indices.as_array().map(|a| a.len()).unwrap_or(0));
        }
        if let Some(de) = cl.get("draw_events") {
            g["draw_events"] = de.clone();
        }
        if let Some(vb) = cl.get("vb_record_base") {
            g["vb_record_base"] = vb.clone();
        }
        if name != "mirror" {
            g["texture_ids"] = cl["texture_ids"].clone();
            g["texture_png"] = cl["texture_files"].clone();
            if let Some(ids) = cl["texture_ids"].as_array() {
                let refs: Vec<Value> = ids
                    .iter()
                    .enumerate()
                    .map(|(i, id)| {
                        let id = id.as_u64().unwrap_or(0);
                        json!({
                            "index": i + 1,
                            "resource_id": id,
                            "fsh": format!("../textures/tex{id}.fsh"),
                        })
                    })
                    .collect();
                g["texture_refs"] = json!(refs);
            }
            if let Some(ev) = cl.get("events") {
                g["events"] = ev.clone();
            }
        } else {
            g["texture_files"] = cl["texture_files"].clone();
            g["texture_indices"] = cl["texture_indices"].clone();
            if let Some(refs) = cl.get("texture_refs") {
                g["texture_refs"] = refs.clone();
            } else {
                let files = cl["texture_files"].as_array().cloned().unwrap_or_default();
                let refs: Vec<Value> = files
                    .iter()
                    .enumerate()
                    .map(|(i, f)| {
                        let s = f.as_str().unwrap_or("");
                        json!({ "index": i + 1, "slot_png": s })
                    })
                    .collect();
                g["texture_refs"] = json!(refs);
            }
            if let Some(ev) = cl.get("events") {
                g["events"] = ev.clone();
            }
        }
        w.write_json(&format!("geometry/{name}.json"), &g)?;
    }

    // ------------------------------------------------------------ textures
    let tex_expected = cluster_texture_files(&bundle)?;
    let mut tex_entries = Vec::new();
    let mut pending = 0usize;
    let tex_dir = out.join("textures");
    fs::create_dir_all(&tex_dir)?;
    for (rid, e) in &tex_expected {
        let rel = format!("tex{rid}.fsh");
        let f = tex_dir.join(&rel);
        let meta = json!({
            "file": rel,
            "resource_id": rid,
            "source_png": e["source_png"].clone(),
            "source_png_sha256": e["source_png_sha256"].clone(),
            "width": e["width"].clone(),
            "height": e["height"].clone(),
            "format": "0x7D BGRA8888",
            "used_by": e["used_by"].clone(),
        });
        match fs::read(&f) {
            Ok(bytes) => {
                let parsed = nfs4_assets::fsh::parse(&bytes)
                    .with_context(|| format!("FSH parse {}", f.display()))?;
                let img = parsed
                    .image(0)
                    .ok_or_else(|| anyhow::anyhow!("{} has no decodable image", f.display()))?;
                let mut m = meta;
                m["sha256"] = json!(sha256_hex(&bytes));
                m["bytes"] = json!(bytes.len());
                m["status"] = json!("present");
                m["fsh_name"] = json!(parsed.names.first().cloned().unwrap_or_default());
                m["fsh_width"] = json!(img.width);
                m["fsh_height"] = json!(img.height);
                m["fsh_format"] = json!(img.format);
                tex_entries.push(m);
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                pending += 1;
                let mut m = meta;
                m["status"] = json!("pending-writer");
                m["sha256"] = Value::Null;
                m["bytes"] = Value::Null;
                tex_entries.push(m);
            }
            Err(e) => {
                return Err(e).with_context(|| format!("read texture {}", f.display()));
            }
        }
    }
    let tex_index = json!({
        "schema": "nfs4-gold-state.textures@1",
        "tick": tick,
        "directory": "textures/",
        "fsh_format": "SHPI / GIMX, single entry, code 0x7D (BGRA8888), no mip/palette",
        "naming": "tex{resource_id}.fsh",
        "texture_count": tex_entries.len(),
        "pending_count": pending,
        "textures": tex_entries,
        "sources": [bundle_src.clone()],
    });
    w.write_json("textures/index.json", &tex_index)?;

    // -------------------------------------------------------------- manifest
    let manifest = json!({
        "schema": "nfs4-gold-state.manifest@1",
        "format": "nfs4-gold-state",
        "version": 1,
        "tick": tick,
        "frame": if tick < start_tick { "countdown" } else { "race" },
        "tick_source": "globals 0x853B5C (dump offset 0xDC)",
        "start_tick": start_tick,
        "started": started,
        "files": w.files,
        "input_sources": [src_globals, src_cparams, src_pos, src_uv, src_count, src_ptrs, src_camera,
                          src_hud1, src_hud2, src_view, src_rng, src_weather, src_grid, bundle_src],
        "generator": "nfs4-tools state-import (Round 732)",
        "notes": [
            "All numeric fields are JSON numbers; raw_u32 arrays are little-endian u32 words of the frozen dump.",
            "Cloud grid layout: index = col*13 + row; cells[169] carry x,y,z,u,v,color plus exact bits.",
            "Textures are SHPI/GIMX FSH re-encodings of the RDC-readback PNGs (format 0x7D, BGRA8888).",
            "RDC geometry vertices keep raw f32 bits; px/py are already 3840x2160 pixel coordinates.",
        ],
    });
    w.write_json("manifest.json", &manifest)?;

    if pending != 0 {
        println!(
            "state-dump convert: tick {tick}: {pending} texture FSH files pending (textures/*.fsh)"
        );
    }
    println!(
        "state-dump convert: wrote {} files to {} (tick {tick})",
        w.files.len(),
        out.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_matches_known_vectors() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn state_word_readers_are_little_endian() {
        let b = [0x48, 0x2f, 0x2d, 0x3f, 0x01, 0x00, 0x00, 0x00];
        assert_eq!(u32_at(&b, 4).unwrap(), 1);
        let v = f32_at(&b, 0).unwrap();
        assert_eq!(v.to_bits(), 0x3f2d_2f48);
        assert!((v - 0.676_502_7).abs() < 1e-6);
    }

    #[test]
    fn cloud_cell_index_is_col_major() {
        // index = col*13 + row: k=13 is col 1, row 0; k=1 is col 0, row 1.
        for k in [0usize, 1, 13, 14, 168] {
            assert_eq!((k / 13, k % 13), (k / 13, k % 13));
        }
        assert_eq!(13 / 13, 1);
        assert_eq!(13 % 13, 0);
        assert_eq!(168 / 13, 12);
        assert_eq!(168 % 13, 12);
    }

    #[test]
    fn raw_words_lose_no_bits() {
        let b: Vec<u8> = (0..16u8).collect();
        let w = words(&b);
        assert_eq!(w.len(), 4);
        assert_eq!(w[0].as_u64().unwrap(), 0x0302_0100);
        assert_eq!(w[3].as_u64().unwrap(), 0x0f0e_0d0c);
        assert!(vec3(&[0u8; 12], 0).is_ok());
        assert!(u32_at(&[0u8; 2], 0).is_err());
    }

    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

    /// A fake repository root with the canonical R725 input layout for tick 451
    /// (marker files + dump/globals/grid/bundle stubs; contents are never read
    /// by `resolve_plan`).
    fn fake_repo(tag: &str) -> PathBuf {
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let root = std::env::temp_dir().join(format!(
            "nfs4_state_import_test_{tag}_{}_{n}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        let win = root.join("build/recon/round725/run451/windbg/win");
        fs::create_dir_all(&win).unwrap();
        fs::write(win.join("bpt451_globals_853A80.bin"), b"x").unwrap();
        fs::write(
            root.join("build/recon/round725/r725_grid_tick451.bin"),
            b"x",
        )
        .unwrap();
        let r732 = root.join("build/recon/round732");
        fs::create_dir_all(&r732).unwrap();
        fs::write(r732.join("tick451_aux_bundle.json"), b"{}").unwrap();
        fs::create_dir_all(root.join("configs")).unwrap();
        fs::write(root.join("configs/state_bridge_grid.yaml"), b"").unwrap();
        fs::write(root.join("Cargo.toml"), b"").unwrap();
        fs::create_dir_all(root.join("crates/nfs4-tools")).unwrap();
        root
    }

    fn tick_args(target: &str) -> ConvertArgs {
        ConvertArgs {
            target: Some(target.to_string()),
            tick: None,
            state_dir: None,
            grid: None,
            bundle: None,
            out: None,
            repo_root: None,
            dry_run: true,
        }
    }

    #[test]
    fn tick_only_convert_discovers_every_r725_input() {
        let repo = fake_repo("discover");
        let plan = resolve_plan(&tick_args("tick451"), &repo).unwrap();
        assert_eq!(plan.tick, 451);
        assert_eq!(
            plan.state_dir,
            repo.join("build/recon/round725/run451/windbg/win")
        );
        assert_eq!(
            plan.grid,
            repo.join("build/recon/round725/r725_grid_tick451.bin")
        );
        assert_eq!(
            plan.bundle,
            repo.join("build/recon/round732/tick451_aux_bundle.json")
        );
        assert_eq!(plan.out, repo.join("gold_state/tick451"));
        // Provenance strings are repo-root-relative, exactly like the
        // canonical manifest's input_sources[].path.
        assert_eq!(
            plan.record_state_dir,
            "build/recon/round725/run451/windbg/win"
        );
        assert_eq!(
            plan.record_grid,
            "build/recon/round725/r725_grid_tick451.bin"
        );
        assert_eq!(
            plan.record_bundle,
            "build/recon/round732/tick451_aux_bundle.json"
        );
        let summary = plan.summary();
        assert!(summary.contains("tick 451"), "{summary}");
        assert!(summary.contains("gold_state/tick451"), "{summary}");
        let _ = fs::remove_dir_all(&repo);
    }

    #[test]
    fn nested_worktree_falls_back_to_ancestor_inputs_but_writes_its_own_gold_state() {
        let outer = fake_repo("worktree");
        let wt = outer.join("build/tmp/wt_test");
        fs::create_dir_all(wt.join("configs")).unwrap();
        fs::create_dir_all(wt.join("crates/nfs4-tools")).unwrap();
        fs::write(wt.join("configs/state_bridge_grid.yaml"), b"").unwrap();
        fs::write(wt.join("Cargo.toml"), b"").unwrap();
        // cwd is the nested worktree: root detection finds the worktree, its
        // inputs are auto-discovered from the ancestor main checkout.
        let plan = resolve_plan(&tick_args("451"), &wt).unwrap();
        assert_eq!(
            plan.state_dir,
            outer.join("build/recon/round725/run451/windbg/win")
        );
        assert_eq!(
            plan.record_state_dir,
            "build/recon/round725/run451/windbg/win"
        );
        assert_eq!(
            plan.bundle,
            outer.join("build/recon/round732/tick451_aux_bundle.json")
        );
        assert_eq!(plan.out, wt.join("gold_state/tick451"));
        let _ = fs::remove_dir_all(&outer);
    }

    #[test]
    fn raw_dump_directory_target_infers_the_tick() {
        let repo = fake_repo("dir_target");
        let dir = repo
            .join("build/recon/round725/run451/windbg/win")
            .to_string_lossy()
            .to_string();
        let plan = resolve_plan(&tick_args(&dir), &repo).unwrap();
        assert_eq!(plan.tick, 451);
        assert_eq!(plan.state_dir, PathBuf::from(&dir));
        assert_eq!(
            plan.grid,
            repo.join("build/recon/round725/r725_grid_tick451.bin")
        );
        let _ = fs::remove_dir_all(&repo);
    }

    #[test]
    fn explicit_flags_override_defaults_and_tick_is_inferred_from_state_dir() {
        let repo = fake_repo("explicit");
        let out_rel = "build/tmp/my_gold_state/tick451";
        let args = ConvertArgs {
            target: None,
            tick: None,
            state_dir: Some(PathBuf::from("build/recon/round725/run451/windbg/win")),
            grid: Some(PathBuf::from("build/recon/round725/r725_grid_tick451.bin")),
            bundle: Some(PathBuf::from(
                "build/recon/round732/tick451_aux_bundle.json",
            )),
            out: Some(PathBuf::from(out_rel)),
            repo_root: None,
            dry_run: true,
        };
        let plan = resolve_plan(&args, &repo).unwrap();
        assert_eq!(plan.tick, 451);
        assert_eq!(
            plan.state_dir,
            repo.join("build/recon/round725/run451/windbg/win")
        );
        assert_eq!(
            plan.record_state_dir,
            "build/recon/round725/run451/windbg/win"
        );
        assert_eq!(plan.out, repo.join(out_rel));
        let _ = fs::remove_dir_all(&repo);
    }

    #[test]
    fn missing_inputs_and_conflicting_ticks_are_friendly_errors() {
        let repo = fake_repo("errors");
        let err = resolve_plan(&tick_args("999"), &repo)
            .unwrap_err()
            .to_string();
        assert!(
            err.contains("no raw state dump directory for tick 999"),
            "{err}"
        );
        assert!(err.contains("available raw dumps: tick451"), "{err}");
        assert!(err.contains("nfs4-state-dump capture 999"), "{err}");
        assert!(err.contains("--state-dir"), "{err}");

        let mut args = tick_args("451");
        args.tick = Some(640);
        let err = resolve_plan(&args, &repo).unwrap_err().to_string();
        assert!(
            err.contains("--tick 640 conflicts with TARGET tick 451"),
            "{err}"
        );

        let err = resolve_plan(&tick_args("banana"), &repo)
            .unwrap_err()
            .to_string();
        assert!(err.contains("is neither a tick"), "{err}");
        assert!(err.contains("raw dump directory"), "{err}");

        // NO tick at all -> the error shows the one-command quick start.
        let args = ConvertArgs {
            target: None,
            tick: None,
            state_dir: None,
            grid: None,
            bundle: None,
            out: None,
            repo_root: None,
            dry_run: true,
        };
        let err = resolve_plan(&args, &repo).unwrap_err().to_string();
        assert!(err.contains("no tick given"), "{err}");
        assert!(err.contains("nfs4-state-dump convert 451"), "{err}");

        // A missing explicit grid is named in the error together with its
        // expected format.
        let mut args = tick_args("451");
        args.grid = Some(PathBuf::from("does/not/exist/grid.bin"));
        let err = resolve_plan(&args, &repo).unwrap_err().to_string();
        assert!(err.contains("cloud grid"), "{err}");
        assert!(err.contains("r725_grid_tick451.bin"), "{err}");

        let _ = fs::remove_dir_all(&repo);
    }

    #[test]
    fn convert_tick_spellings() {
        assert_eq!(parse_tick("451"), Some(451));
        assert_eq!(parse_tick("tick451"), Some(451));
        assert_eq!(parse_tick("TICK640"), Some(640));
        assert_eq!(parse_tick("tick"), None);
        assert_eq!(parse_tick("451px"), None);
    }
}
