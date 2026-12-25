//! Invocation of the stock engine binary (`nfs4`) on the canonical
//! gold-standard configuration, with the canonical R717/R725 environment
//! recipe from `docs/GOLD_STANDARD_TICK451_TICK640.md` §2.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;

use anyhow::{bail, Context, Result};
use serde::Serialize;
use serde_json::Value;

use crate::sha256::sha256_hex;

/// The six non-derivable NFS4_* flags of the canonical R717 env snapshot
/// (`build/recon/round717/r717_final_cloud_env.json`) that the R726 4K runs
/// kept after removing the obsolete cloud/primary-K keys.
pub const CANONICAL_ENV: &[(&str, &str)] = &[
    ("NFS4_CAPTURED_BMW5_OH18", "1"),
    ("NFS4_CAPTURED_F64_PROJ", "1"),
    ("NFS4_CAPTURED_PIVOT_BY_MODEL", "1"),
    ("NFS4_CAPTURED_PIVOT_MODE", "solved3"),
    (
        "NFS4_CAPTURED_RIVAL_EXTRA_PARTS",
        ":OC,:OH,:OD;:OC,:OH,:OD,:ODL;:OC;:OC;:OC;:ORB;",
    ),
    ("NFS4_CAPTURED_RIVAL_MAIN_Z", "1"),
];

/// Keys the R725/R726 recipe removes before the run (they would otherwise
/// select a different cloud path or override the captured paint K factors).
pub const OBSOLETE_ENV: &[&str] = &[
    "NFS4_CAPTURED_CLOUD_TICK451",
    "NFS4_CAPTURED_PRIMARY_K",
    "NFS4_CAPTURED_CLOUD_GRID_RUN8",
    "NFS4_CAPTURED_CLOUD_RUN8_V_BITS",
];

/// Output/debug keys that must never be seeded from an env snapshot.
const OUTPUT_ONLY_ENV: &[&str] = &[
    "NFS4_ACTUAL_DRAW_TRACE",
    "NFS4_ACTUAL_DRAW_TRACE_FRAME",
    "NFS4_SCENE_BATCH_TRACE",
];

#[derive(Debug, Clone)]
pub struct RenderOptions {
    pub repo_root: PathBuf,
    pub engine_bin: PathBuf,
    pub config: PathBuf,
    pub width: u32,
    pub height: u32,
    pub frames: u32,
    pub msaa: u32,
    pub out_png: PathBuf,
    pub overlay_json: PathBuf,
    pub cloud_grid: PathBuf,
    pub v_bits: u32,
    pub state_json: PathBuf,
    pub log_path: PathBuf,
    pub trace_dir: Option<PathBuf>,
    pub env_base: Option<PathBuf>,
    /// R728/R729 same-run replay selector: `NFS4_R725_MIRROR_TICK=451|640`
    /// picks the R725 HUD-mirror snapshot, the R728 own-car replay and the
    /// R729 tick640 rival replay.  Derive it from the state tick; leave None
    /// for states outside the two gold ticks.
    pub mirror_tick: Option<u32>,
    /// Round736: absolute standard `gold_state/tickNNN` directory handed to
    /// the engine as `NFS4_GOLD_STATE_DIR`.  The engine then loads
    /// `geometry/*.json` + `textures/*.fsh` itself instead of its baked R725
    /// geometry/textures.  None for the transitional legacy-overlay mode.
    pub gold_state_dir: Option<PathBuf>,
}

#[derive(Debug, Clone)]
pub struct RenderPlan {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub cwd: PathBuf,
    /// Full environment the child gets (inherited non-NFS4_* env + NFS4_*).
    pub env: BTreeMap<String, String>,
    /// Only the NFS4_* subset, for logging/reporting.
    pub nfs4_env: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RenderOutcome {
    pub program: String,
    pub binary_sha256: Option<String>,
    pub args: Vec<String>,
    pub cwd: String,
    pub nfs4_env: BTreeMap<String, String>,
    pub log_path: String,
    pub exit_code: Option<i32>,
    pub duration_ms: u64,
    pub screenshot: String,
    pub screenshot_sha256: Option<String>,
    pub screenshot_bytes: Option<u64>,
}

/// Walk up from `start` looking for the repository root (workspace Cargo.toml
/// + the canonical state config).  Returns `None` if not found.
pub fn find_repo_root(start: &Path) -> Option<PathBuf> {
    let start = if start.is_file() {
        start.parent()?
    } else {
        start
    };
    for p in start.ancestors() {
        if p.join("configs/state_bridge_grid.yaml").is_file() && p.join("Cargo.toml").is_file() {
            return Some(p.to_path_buf());
        }
    }
    None
}

pub fn resolve_engine_bin(repo_root: &Path, explicit: Option<&Path>) -> Result<PathBuf> {
    if let Some(p) = explicit {
        if p.is_file() {
            return Ok(p.to_path_buf());
        }
        bail!("--nfs4-bin {} does not exist", p.display());
    }
    if let Ok(p) = std::env::var("NFS4_STATE_RENDER_BIN") {
        let p = PathBuf::from(p);
        if p.is_file() {
            return Ok(p);
        }
        bail!("NFS4_STATE_RENDER_BIN={} does not exist", p.display());
    }
    let mut candidates = Vec::new();
    for sub in ["debug", "release"] {
        candidates.push(repo_root.join("target").join(sub).join("nfs4.exe"));
        candidates.push(repo_root.join("target").join(sub).join("nfs4"));
    }
    for c in &candidates {
        if c.is_file() {
            return Ok(c.clone());
        }
    }
    bail!(
        "no nfs4 engine binary found (looked for {}); build with `cargo build -p nfs4` or pass --nfs4-bin",
        candidates
            .iter()
            .map(|p| p.display().to_string())
            .collect::<Vec<_>>()
            .join(", ")
    )
}

/// Resolve the gold PNG for a tick: first the committed
/// `docs/gold_standard/manifest.json` (`frames[].tick` → `file`), then the
/// historical R725 path under `build/recon/round725/`.
pub fn resolve_gold_png(repo_root: &Path, tick: u64) -> Result<PathBuf> {
    let manifest = repo_root.join("docs/gold_standard/manifest.json");
    let mut available: Vec<u64> = Vec::new();
    if let Ok(bytes) = std::fs::read(&manifest) {
        if let Ok(v) = serde_json::from_slice::<Value>(&bytes) {
            if let Some(frames) = v["frames"].as_array() {
                for f in frames {
                    if let Some(t) = f["tick"].as_u64() {
                        available.push(t);
                    }
                    if f["tick"].as_u64() == Some(tick) {
                        if let Some(file) = f["file"].as_str() {
                            let p = repo_root.join(file);
                            if p.is_file() {
                                return Ok(p);
                            }
                        }
                    }
                }
            }
        }
    }
    let p = repo_root.join(format!("build/recon/round725/r725_tick{tick}_4k.png"));
    if p.is_file() {
        return Ok(p);
    }
    available.sort_unstable();
    available.dedup();
    let available_text = if available.is_empty() {
        "none (no readable docs/gold_standard/manifest.json frames)".to_string()
    } else {
        available
            .iter()
            .map(|t| format!("tick{t}"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    bail!(
        "no gold-standard PNG for tick {tick} (checked the manifest entry in {} and the legacy path {}).\n  \
         available gold-standard ticks: {available_text}\n  \
         pass --gold <PNG> to compare against a custom reference",
        manifest.display(),
        p.display()
    )
}

fn env_base_keys(path: &Path) -> Result<BTreeMap<String, String>> {
    let bytes = std::fs::read(path).with_context(|| format!("read env base {}", path.display()))?;
    let v: Value = serde_json::from_slice(&bytes)
        .with_context(|| format!("parse env base {} as JSON", path.display()))?;
    let obj = v
        .as_object()
        .with_context(|| format!("env base {} is not a JSON object", path.display()))?;
    let mut out = BTreeMap::new();
    for (k, val) in obj {
        if !k.starts_with("NFS4_") {
            continue;
        }
        let s = match val {
            Value::String(s) => s.clone(),
            Value::Number(n) => n.to_string(),
            Value::Bool(b) => {
                if *b {
                    "1".to_string()
                } else {
                    "0".to_string()
                }
            }
            _ => continue,
        };
        out.insert(k.clone(), s);
    }
    Ok(out)
}

pub fn plan_render(opts: &RenderOptions) -> Result<RenderPlan> {
    // The binary existence check lives in `resolve_engine_bin` / the caller
    // (not here) so `--dry-run` can still print the plan before a build.
    if !opts.overlay_json.is_file() {
        bail!("overlay {} does not exist", opts.overlay_json.display());
    }
    if !opts.cloud_grid.is_file() {
        bail!("cloud grid {} does not exist", opts.cloud_grid.display());
    }

    // Inherited environment minus every NFS4_* key: stale capture/debug
    // switches from the parent shell must not leak into the canonical run.
    let mut env: BTreeMap<String, String> = std::env::vars()
        .filter(|(k, _)| !k.starts_with("NFS4_"))
        .collect();
    let mut nfs4: BTreeMap<String, String> = BTreeMap::new();
    for (k, v) in CANONICAL_ENV {
        nfs4.insert((*k).to_string(), (*v).to_string());
    }
    if let Some(base) = &opts.env_base {
        for (k, v) in env_base_keys(base)? {
            if OBSOLETE_ENV.contains(&k.as_str()) || OUTPUT_ONLY_ENV.contains(&k.as_str()) {
                continue;
            }
            // App-derived values are computed by the app itself from the
            // overlay; a snapshot of them must not override the new state.
            if k.starts_with("NFS4_CAPTURED_RIVAL_MODELS")
                || k.starts_with("NFS4_CAPTURED_RIVAL_PAINT_HSV")
                || k.starts_with("NFS4_CAPTURED_RIVAL_PALETTE_IDX")
                || k.starts_with("NFS4_CAPTURED_RIVAL_ROSTER_NAMES")
                || k.starts_with("NFS4_CAPTURED_OWN_PAINT_HSV")
            {
                continue;
            }
            nfs4.insert(k, v);
        }
    }
    for k in OBSOLETE_ENV {
        nfs4.remove(*k);
    }
    // Round736: never inherit a stale state directory from an env snapshot;
    // only the state directory of this run may select the standard-state
    // loader.  (`NFS4_GOLD_STATE=0` from an env base still forces the baked
    // fallback for A/B runs.)
    nfs4.remove("NFS4_GOLD_STATE_DIR");
    for (k, v) in CANONICAL_ENV {
        nfs4.insert((*k).to_string(), (*v).to_string());
    }
    nfs4.insert(
        "NFS4_CAPTURED_STATE_OVERLAY".into(),
        opts.overlay_json.display().to_string(),
    );
    nfs4.insert(
        "NFS4_CAPTURED_CLOUD_GRID_FILE".into(),
        opts.cloud_grid.display().to_string(),
    );
    nfs4.insert(
        "NFS4_CAPTURED_CLOUD_V_BITS".into(),
        format!("{:08x}", opts.v_bits),
    );
    nfs4.insert("NFS4_MSAA".into(), opts.msaa.to_string());
    if let Some(dir) = &opts.gold_state_dir {
        nfs4.insert("NFS4_GOLD_STATE_DIR".into(), dir.display().to_string());
    }
    if let Some(t) = opts.mirror_tick {
        // Round 727/728/729: the same-run mirror snapshot and the own-car /
        // tick640 rival replays are selected by this env.  The R725 gold
        // recipe doc predates those rounds, so the R730/R731 4K runs added
        // it on top of the R717 env base (see r730_A_env.json).
        nfs4.insert("NFS4_R725_MIRROR_TICK".into(), t.to_string());
    }

    if let Some(dir) = &opts.trace_dir {
        std::fs::create_dir_all(dir)
            .with_context(|| format!("create trace dir {}", dir.display()))?;
        nfs4.insert(
            "NFS4_ACTUAL_DRAW_TRACE".into(),
            dir.join("actual_draw_trace.bin").display().to_string(),
        );
        nfs4.insert("NFS4_ACTUAL_DRAW_TRACE_FRAME".into(), "1".into());
        nfs4.insert(
            "NFS4_SCENE_BATCH_TRACE".into(),
            dir.join("scene_batches.jsonl").display().to_string(),
        );
    }

    env.extend(nfs4.iter().map(|(k, v)| (k.clone(), v.clone())));

    let args = vec![
        "--config".to_string(),
        opts.config.display().to_string(),
        "--width".to_string(),
        opts.width.to_string(),
        "--height".to_string(),
        opts.height.to_string(),
        "--frames".to_string(),
        opts.frames.to_string(),
        "--screenshot".to_string(),
        opts.out_png.display().to_string(),
        "--state-json".to_string(),
        opts.state_json.display().to_string(),
    ];

    Ok(RenderPlan {
        program: opts.engine_bin.clone(),
        args,
        cwd: opts.repo_root.clone(),
        env,
        nfs4_env: nfs4,
    })
}

fn file_sha_opt(p: &Path) -> Option<String> {
    std::fs::read(p).ok().map(|b| sha256_hex(&b))
}

/// Run the engine plan, capturing its output in `opts.log_path`.
pub fn run_plan(opts: &RenderOptions, plan: &RenderPlan) -> Result<RenderOutcome> {
    if let Some(parent) = opts.log_path.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("create log dir {}", parent.display()))?;
    }
    let out_parent = opts.out_png.parent().filter(|p| !p.as_os_str().is_empty());
    if let Some(parent) = out_parent {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("create output dir {}", parent.display()))?;
    }
    // Never let a stale screenshot from a previous run masquerade as output.
    if opts.out_png.exists() {
        std::fs::remove_file(&opts.out_png)
            .with_context(|| format!("remove stale {}", opts.out_png.display()))?;
    }

    let mut log = File::create(&opts.log_path)
        .with_context(|| format!("create engine log {}", opts.log_path.display()))?;
    let cmdline = format!(
        "{} {}",
        plan.program.display(),
        plan.args
            .iter()
            .map(|a| if a.contains(' ') {
                format!("\"{a}\"")
            } else {
                a.clone()
            })
            .collect::<Vec<_>>()
            .join(" ")
    );
    writeln!(log, "# nfs4-state-render engine run")?;
    writeln!(log, "# cwd: {}", plan.cwd.display())?;
    writeln!(log, "# command: {cmdline}")?;
    writeln!(
        log,
        "# binary sha256: {}",
        file_sha_opt(&plan.program).unwrap_or_else(|| "?".into())
    )?;
    writeln!(
        log,
        "# overlay sha256: {}",
        file_sha_opt(&opts.overlay_json).unwrap_or_else(|| "?".into())
    )?;
    writeln!(
        log,
        "# grid sha256: {}",
        file_sha_opt(&opts.cloud_grid).unwrap_or_else(|| "?".into())
    )?;
    for (k, v) in &plan.nfs4_env {
        writeln!(log, "# env {k}={v}")?;
    }
    writeln!(log, "# --- engine output ---")?;
    log.flush().ok();

    let mut cmd = Command::new(&plan.program);
    cmd.args(&plan.args)
        .current_dir(&plan.cwd)
        .env_clear()
        .envs(&plan.env)
        .stdin(Stdio::null());
    let stdout = log.try_clone().context("clone engine log handle")?;
    cmd.stdout(Stdio::from(stdout)).stderr(Stdio::from(log));

    let started = Instant::now();
    let status = cmd
        .status()
        .with_context(|| format!("spawn engine {}", plan.program.display()))?;
    let duration_ms = started.elapsed().as_millis() as u64;

    let mut log = std::fs::OpenOptions::new()
        .append(true)
        .open(&opts.log_path)?;
    writeln!(
        log,
        "# --- engine exit: {:?} after {duration_ms} ms ---",
        status.code()
    )?;
    if !status.success() {
        bail!(
            "engine exited with {:?}; see {}",
            status.code(),
            opts.log_path.display()
        );
    }
    if !opts.out_png.is_file() {
        bail!(
            "engine returned success but did not write {} (see {})",
            opts.out_png.display(),
            opts.log_path.display()
        );
    }
    let meta = std::fs::metadata(&opts.out_png)?;
    let outcome = RenderOutcome {
        program: plan.program.display().to_string(),
        binary_sha256: file_sha_opt(&plan.program),
        args: plan.args.clone(),
        cwd: plan.cwd.display().to_string(),
        nfs4_env: plan.nfs4_env.clone(),
        log_path: opts.log_path.display().to_string(),
        exit_code: status.code(),
        duration_ms,
        screenshot: opts.out_png.display().to_string(),
        screenshot_sha256: file_sha_opt(&opts.out_png),
        screenshot_bytes: Some(meta.len()),
    };
    Ok(outcome)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_env_recipe_has_no_obsolete_key() {
        for (k, _) in CANONICAL_ENV {
            assert!(!OBSOLETE_ENV.contains(k), "{k} both canonical and obsolete");
        }
        assert!(OBSOLETE_ENV.contains(&"NFS4_CAPTURED_PRIMARY_K"));
        assert!(OBSOLETE_ENV.contains(&"NFS4_CAPTURED_CLOUD_TICK451"));
        assert_eq!(CANONICAL_ENV.len(), 6);
    }

    #[test]
    fn env_base_reader_keeps_only_nfs4_keys() {
        let dir =
            std::env::temp_dir().join(format!("nfs4_staterender_env_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("env.json");
        std::fs::write(
            &p,
            r#"{"PATH":"x","NFS4_MSAA":"8","NFS4_CAPTURED_BMW5_OH18":"1","OTHER":2}"#,
        )
        .unwrap();
        let m = env_base_keys(&p).unwrap();
        assert_eq!(m.len(), 2);
        assert_eq!(m.get("NFS4_MSAA").map(String::as_str), Some("8"));
        assert!(!m.contains_key("PATH"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
