//! `nfs4-state-render`: read a standard `gold_state/tickNNN` directory (numeric
//! JSON), feed the stock engine, save its 4K screenshot and compare it
//! pixel-by-pixel with the gold-standard frame.
//!
//! Quick start: `nfs4-state-render tick451` — a tick number, a `tickNNN`
//! directory name or an explicit state directory path all work.  The original
//! `--state-dir DIR --out PNG` form and the transitional R725
//! `--legacy-overlay`/`--legacy-grid` inputs remain available.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use clap::Parser;
use serde_json::{json, Value};

use nfs4_staterender::image;
use nfs4_staterender::legacy;
use nfs4_staterender::render::{self, RenderOptions};
use nfs4_staterender::resolve;
use nfs4_staterender::sha256::sha256_hex;
use nfs4_staterender::statefs::{ManifestCheck, StateFs};

const ABOUT: &str = "Render a standard gold_state/tickNNN directory with the stock nfs4 engine, \
save its 4K screenshot and compare it pixel-by-pixel with the same-tick gold-standard PNG.";

const EXAMPLES: &str = "\
QUICK START
  nfs4-state-render tick451        # reads gold_state/tick451, writes build/state-render/tick451.png,
                                   # compares with docs/gold_standard/tick451_countdown.png
  nfs4-state-render 640            # plain tick numbers work too
  nfs4-state-render gold_state/tick640
  nfs4-state-render path/to/tick451

  # No GPU / engine run: load + validate the state, write the lossless engine inputs, print the plan
  nfs4-state-render tick451 --dry-run

  # Compare an existing engine PNG with the same-tick gold PNG (no render)
  nfs4-state-render tick451 --compare-only
  nfs4-state-render --compare-only --out build/foo.png --tick 640

  # Original explicit form (any --out path; --gold overrides the automatic reference)
  nfs4-state-render --state-dir gold_state/tick451 --out build/recon/my/tick451.png

  # Transitional R725 inputs (no TARGET)
  nfs4-state-render --legacy-overlay overlay.json --legacy-grid grid.bin --out legacy.png

WHAT TARGET ACCEPTS
  A tick number (451), a tick directory name (tick451), a state directory path
  (gold_state/tick451) or any existing gold_state directory.  For ticks the tool looks in
  <repo-root>/gold_state/tickNNN first, then gold_state/tickNNN under the cwd and its
  ancestors (so the shorthand also works from a nested worktree).

DEFAULTS / SIDE FILES
  Output PNG: build/state-render/tick<TICK>.png  (legacy-tick<TICK>.png for R725 inputs)
  Next to it: <stem>.compare.json report, <stem>.state.json, <stem>.run.log, <stem>.legacy/.
  Gold reference: same-tick entry of docs/gold_standard/manifest.json.
  Exit codes: 0 = all RGBA bytes equal (or --allow-diff), 4 = pixels differ, 2 = error.
";

/// Render a standard gold_state directory with the stock nfs4 engine and
/// compare the 4K screenshot byte-exactly (RGBA8) against the gold-standard PNG.
#[derive(Debug, Parser)]
#[command(
    name = "nfs4-state-render",
    version,
    about = ABOUT,
    long_about = None,
    after_help = EXAMPLES,
    arg_required_else_help = true
)]
struct Cli {
    /// Tick (`451` / `tick451`) or state directory (`gold_state/tick451`, any path).
    #[arg(value_name = "TICK|DIR")]
    target: Option<String>,

    /// Standard gold_state directory (equivalent to positional TARGET; kept for scripts).
    #[arg(long, value_name = "DIR", conflicts_with = "target")]
    state_dir: Option<PathBuf>,

    /// Transitional R725-style overlay JSON (mutually exclusive with --state-dir).
    #[arg(long, value_name = "JSON")]
    legacy_overlay: Option<PathBuf>,

    /// Transitional R725-style 4056-byte cloud grid (required with --legacy-overlay).
    #[arg(long, value_name = "BIN")]
    legacy_grid: Option<PathBuf>,

    /// Engine screenshot output PNG (also the PNG compared). Default:
    /// <repo-root>/build/state-render/tick<TICK>.png.
    #[arg(long, value_name = "PNG")]
    out: Option<PathBuf>,

    /// Engine/gold width in pixels (gold-standard frames: 3840).
    #[arg(long, default_value_t = 3840)]
    width: u32,

    /// Engine/gold height in pixels (gold-standard frames: 2160).
    #[arg(long, default_value_t = 2160)]
    height: u32,

    /// Gold PNG to compare against. Default: the same-tick entry of
    /// docs/gold_standard/manifest.json (then build/recon/round725/r725_tick<T>_4k.png).
    #[arg(long, value_name = "PNG")]
    gold: Option<PathBuf>,

    /// Override the tick used for gold/default-output selection (state data
    /// itself is not modified/relabelled in the report).
    #[arg(long)]
    tick: Option<u64>,

    /// Repository root (default: detected from cwd, then from the state path).
    #[arg(long)]
    repo_root: Option<PathBuf>,

    /// Stock nfs4 engine binary (default: target/{debug,release}/nfs4[.exe],
    /// or $NFS4_STATE_RENDER_BIN).
    #[arg(long)]
    nfs4_bin: Option<PathBuf>,

    /// Engine YAML config (default configs/state_bridge_grid.yaml).
    #[arg(long)]
    config: Option<PathBuf>,

    /// Frames rendered by the engine (gold-standard recipe: 2).
    #[arg(long, default_value_t = 2)]
    frames: u32,

    /// MSAA sample count for NFS4_MSAA (gold-standard recipe: 8).
    #[arg(long, default_value_t = 8)]
    msaa: u32,

    /// Optional JSON env snapshot (e.g. round717/r717_final_cloud_env.json)
    /// whose NFS4_* keys seed the canonical environment.
    #[arg(long)]
    env_base: Option<PathBuf>,

    /// Compare report JSON (default: <out with .compare.json>).
    #[arg(long)]
    compare_json: Option<PathBuf>,

    /// Engine --state-json path (default: <out with .state.json>).
    #[arg(long)]
    engine_state: Option<PathBuf>,

    /// Engine stdout/stderr log (default: <out with .run.log>).
    #[arg(long)]
    log: Option<PathBuf>,

    /// Directory for the synthesized legacy overlay.json + cloud_grid.bin
    /// (default: <out stem>.legacy/ next to the output PNG).
    #[arg(long)]
    emit_dir: Option<PathBuf>,

    /// Write the synthesized inputs and print the engine command/env; do not run.
    #[arg(long)]
    dry_run: bool,

    /// Skip state loading/rendering and compare the existing --out PNG with the
    /// gold PNG (needs --gold or --tick if no state source is given).
    #[arg(long)]
    compare_only: bool,

    /// Exit 0 even when the pixels differ (report-only; the report still says
    /// exact_equal=false).
    #[arg(long)]
    allow_diff: bool,

    /// Do not SHA-256-verify the manifest-listed gold_state files.
    #[arg(long)]
    no_verify_manifest: bool,

    /// Override NFS4_CAPTURED_CLOUD_V_BITS (hex u32, e.g. 3f2d2f48).
    #[arg(long, value_name = "HEX")]
    v_bits: Option<String>,

    /// Debug only: write engine draw/batch traces to this directory.
    #[arg(long)]
    trace_dir: Option<PathBuf>,
}

#[derive(Debug)]
struct Prepared {
    mode: &'static str,
    data_tick: u64,
    start_tick: u64,
    overlay: Value,
    grid: Vec<u8>,
    v_bits: u32,
    validation: Value,
    state_dir: Option<PathBuf>,
    origin_overlay: Option<PathBuf>,
    origin_grid: Option<PathBuf>,
}

fn absolutize(p: &Path) -> PathBuf {
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        std::env::current_dir()
            .map(|c| c.join(p))
            .unwrap_or_else(|_| p.to_path_buf())
    }
}

fn file_sha(path: &Path) -> Result<String> {
    let bytes = fs::read(path).with_context(|| format!("read {}", path.display()))?;
    Ok(sha256_hex(&bytes))
}

fn prepare_state(sd: &Path, verify_manifest: bool) -> Result<Prepared> {
    let regen = resolve::tick_from_dir_name(sd)
        .map(|t| format!("nfs4-state-dump convert {t}"))
        .unwrap_or_else(|| "nfs4-state-dump convert <tick>".to_string());
    let s = StateFs::load(sd).with_context(|| {
        format!(
            "load gold_state {} (a missing field or wrong JSON type? regenerate with `{regen}`)",
            sd.display()
        )
    })?;
    let problems = s.check_structure();
    if !problems.is_empty() {
        bail!(
            "gold_state structure check failed ({} problem(s) in {}):\n  - {}\n  \
             regenerate the tree with `{regen}`",
            problems.len(),
            sd.display(),
            problems.join("\n  - ")
        );
    }
    let manifest = if verify_manifest {
        let m = s.check_manifest();
        if !m.problems.is_empty() {
            bail!(
                "gold_state manifest verification failed ({} problem(s) in {}):\n  - {}\n  \
                 the files were edited after import: regenerate with `{regen}` \
                 (or pass --no-verify-manifest to inspect them anyway)",
                m.problems.len(),
                sd.display(),
                m.problems.join("\n  - ")
            );
        }
        m
    } else {
        ManifestCheck {
            checked: false,
            listed_files: s.manifest.files.len(),
            verified_files: 0,
            total_bytes: 0,
            problems: Vec::new(),
        }
    };
    let overlay = legacy::overlay_from_state(&s)?;
    let grid = s.cloud_grid_bytes()?;
    let validation = json!({
        "structure_problems": [],
        "manifest": manifest,
        "tick": s.frame.tick,
        "start_tick": s.frame.start_tick,
        "started": s.frame.started,
        "countdown_s": s.frame.countdown_s,
        "race_time_s": s.frame.race_time_s,
        "racers": s.racers.racers.len(),
        "cloud_cells": s.cloud.cells.len(),
        "hud_opponents": s.hud.opponents.len(),
        "consumed_files": [
            "manifest.json", "frame.json", "camera.json", "racers.json", "cloud.json", "hud.json",
            "geometry/owncar.json", "geometry/rivals.json", "geometry/mirror.json", "textures/*.fsh"
        ],
        "not_yet_consumed_by_engine": [
            "globals.json", "view.json", "rng.json", "weather.json"
        ],
    });
    Ok(Prepared {
        mode: "gold_state",
        data_tick: s.frame.tick,
        start_tick: s.frame.start_tick,
        overlay,
        grid,
        v_bits: s.cloud.scroll.v_bits,
        validation,
        state_dir: Some(sd.to_path_buf()),
        origin_overlay: None,
        origin_grid: None,
    })
}

fn prepare_legacy(overlay_path: &Path, grid_path: &Path) -> Result<Prepared> {
    let lo = legacy::load_legacy_overlay(overlay_path)?;
    let grid = fs::read(grid_path)
        .with_context(|| format!("read legacy cloud grid {}", grid_path.display()))?;
    if grid.len() < 4056 {
        bail!(
            "legacy cloud grid {} is {} bytes (need at least 4056 = 169 cells)",
            grid_path.display(),
            grid.len()
        );
    }
    let racers = lo.overlay["tick451_racers"]
        .as_array()
        .with_context(|| "legacy overlay has no tick451_racers array")?;
    if racers.len() != 8 {
        bail!(
            "legacy overlay {} has {} racers (the engine needs exactly 8)",
            overlay_path.display(),
            racers.len()
        );
    }
    for (i, r) in racers.iter().enumerate() {
        let raw_len = r["raw_ad4"].as_str().map(str::len).unwrap_or(0);
        if raw_len < 0xAD4 * 2 {
            bail!(
                "legacy overlay racer {i}: raw_ad4 has {raw_len} hex chars (need >= {})",
                0xAD4 * 2
            );
        }
        if r["pos"].as_array().map(|a| a.len()) != Some(3) {
            bail!("legacy overlay racer {i}: pos must be a 3-array");
        }
    }
    if lo.overlay["tick451_camera"].as_object().is_none() {
        eprintln!(
            "warning: legacy overlay {} has no tick451_camera object; the config camera will be used",
            overlay_path.display()
        );
    }
    let v_bits = lo.v_bits.with_context(|| {
        format!(
            "legacy overlay {} has no provenance.scroll_v_bits; pass --v-bits <hex>",
            overlay_path.display()
        )
    })?;
    let validation = json!({
        "structure_problems": [],
        "manifest": null,
        "tick": lo.tick,
        "start_tick": lo.start_tick,
        "legacy_overlay_sha256": lo.overlay_sha256,
        "legacy_grid_bytes": grid.len(),
        "racers": racers.len(),
    });
    Ok(Prepared {
        mode: "legacy_overlay",
        data_tick: lo.tick,
        start_tick: lo.start_tick,
        overlay: lo.overlay,
        grid,
        v_bits,
        validation,
        state_dir: None,
        origin_overlay: Some(overlay_path.to_path_buf()),
        origin_grid: Some(grid_path.to_path_buf()),
    })
}

fn write_report(path: &Path, report: &Value) -> Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .with_context(|| format!("create report dir {}", parent.display()))?;
        }
    }
    let mut bytes = serde_json::to_vec_pretty(report)?;
    bytes.push(b'\n');
    fs::write(path, bytes).with_context(|| format!("write report {}", path.display()))
}

#[allow(clippy::too_many_arguments)]
fn make_report(
    prepared: Option<&Prepared>,
    cli: &Cli,
    out: &Path,
    gold: &Path,
    compare: &image::PixelDiff,
    render_outcome: Option<&Value>,
    overlay_path: Option<&Path>,
    overlay_sha: Option<&str>,
    grid_path: Option<&Path>,
    grid_sha: Option<&str>,
    compare_json: &Path,
) -> Result<Value> {
    let gold_bytes = fs::metadata(gold).map(|m| m.len()).unwrap_or(0);
    let engine_bytes = fs::metadata(out).map(|m| m.len()).unwrap_or(0);
    let mode = prepared.map(|p| p.mode).unwrap_or("compare_only");
    let data_tick = prepared.map(|p| p.data_tick);
    let start_tick = prepared.map(|p| p.start_tick);
    let validation = prepared
        .map(|p| p.validation.clone())
        .unwrap_or(Value::Null);
    Ok(json!({
        "schema": "nfs4-state-render.report@1",
        "tool": {
            "name": "nfs4-state-render",
            "version": env!("CARGO_PKG_VERSION"),
        },
        "mode": mode,
        "state_dir": prepared.and_then(|p| p.state_dir.as_ref()).map(|p| p.display().to_string()),
        "data_tick": data_tick,
        "start_tick": start_tick,
        "gold_tick_override": cli.tick,
        "requested_size": [cli.width, cli.height],
        "gold": {
            "path": gold.display().to_string(),
            "bytes": gold_bytes,
            "sha256": file_sha(gold)?,
        },
        "engine_png": {
            "path": out.display().to_string(),
            "bytes": engine_bytes,
            "sha256": file_sha(out)?,
        },
        "inputs": {
            "overlay_path": overlay_path.map(|p| p.display().to_string()),
            "overlay_sha256": overlay_sha,
            "cloud_grid_path": grid_path.map(|p| p.display().to_string()),
            "cloud_grid_sha256": grid_sha,
            "v_bits": prepared.map(|p| format!("0x{:08x}", p.v_bits)),
            "legacy_origin_overlay": prepared.and_then(|p| p.origin_overlay.as_ref()).map(|p| p.display().to_string()),
            "legacy_origin_grid": prepared.and_then(|p| p.origin_grid.as_ref()).map(|p| p.display().to_string()),
        },
        "validation": validation,
        "render": render_outcome,
        "compare": compare,
        "compare_json": compare_json.display().to_string(),
        "acceptance": {
            "criterion": "all RGBA8 bytes of all pixels equal (changed_pixels == 0)",
            "passed": compare.exact_equal,
            "report_only": cli.allow_diff,
        },
    }))
}

fn run() -> Result<i32> {
    let cli = Cli::parse();

    if cli.compare_only && cli.dry_run {
        bail!("--compare-only and --dry-run are mutually exclusive");
    }
    if cli.width == 0 || cli.height == 0 {
        bail!("--width and --height must be non-zero");
    }
    if cli.state_dir.is_some() && cli.target.is_some() {
        bail!("pass the state directory only once: either positional TARGET or --state-dir <DIR>");
    }

    let cwd = std::env::current_dir().context("get current directory")?;
    let abs = |p: &Path| -> PathBuf {
        if p.is_absolute() {
            p.to_path_buf()
        } else {
            cwd.join(p)
        }
    };
    let legacy_overlay = cli.legacy_overlay.as_ref().map(|p| abs(p));
    let legacy_grid = cli.legacy_grid.as_ref().map(|p| abs(p));
    if (cli.target.is_some() || cli.state_dir.is_some()) && legacy_overlay.is_some() {
        bail!(
            "TARGET/--state-dir select the standard gold_state input and cannot be combined with \
             --legacy-overlay; drop TARGET/--state-dir for transitional R725 inputs"
        );
    }

    let explicit_root = cli.repo_root.as_ref().map(|r| abs(r));
    let mut state_dir: Option<PathBuf> = cli.state_dir.as_ref().map(|p| abs(p));
    if state_dir.is_none() {
        if let Some(spec) = cli.target.as_deref() {
            let root_hint = explicit_root
                .clone()
                .or_else(|| render::find_repo_root(&cwd))
                .or_else(|| render::find_repo_root(Path::new(spec)));
            state_dir = Some(resolve::resolve_state_target(
                spec,
                root_hint.as_deref(),
                &cwd,
            )?);
        }
    }
    let repo_root = explicit_root.or_else(|| {
        render::find_repo_root(&cwd)
            .or_else(|| state_dir.as_deref().and_then(render::find_repo_root))
            .or_else(|| legacy_overlay.as_deref().and_then(render::find_repo_root))
    });

    match (&state_dir, &legacy_overlay) {
        (Some(_), Some(_)) => bail!("pass exactly one of TARGET/--state-dir or --legacy-overlay"),
        (None, None) if !cli.compare_only => {
            bail!(
                "no state input given.\n  \
                 quick start:  nfs4-state-render tick451\n  \
                 explicit:     nfs4-state-render --state-dir gold_state/tick451\n  \
                 compare only: nfs4-state-render --compare-only --out <engine.png> --tick 451\n  \
                 run `nfs4-state-render --help` for all examples and options"
            )
        }
        _ => {}
    }
    if legacy_overlay.is_some() != legacy_grid.is_some() {
        bail!("--legacy-overlay and --legacy-grid must be used together");
    }
    if state_dir.is_some() && legacy_grid.is_some() {
        bail!("--legacy-grid is only valid with --legacy-overlay");
    }

    // ---- load state ------------------------------------------------------
    let mut prepared: Option<Prepared> = None;
    if let Some(sd) = &state_dir {
        resolve::check_state_dir(sd)?;
        prepared = Some(prepare_state(sd, !cli.no_verify_manifest)?);
    } else if let Some(lo) = &legacy_overlay {
        if !lo.is_file() {
            bail!(
                "--legacy-overlay {} does not exist (the transitional inputs are optional: \
                 use `nfs4-state-render tickNNN` for the standard path)",
                lo.display()
            );
        }
        let grid = legacy_grid
            .as_deref()
            .expect("legacy grid is paired with legacy overlay");
        if !grid.is_file() {
            bail!("--legacy-grid {} does not exist", grid.display());
        }
        prepared = Some(prepare_legacy(lo, grid)?);
    }
    if let (Some(h), Some(p)) = (&cli.v_bits, prepared.as_mut()) {
        p.v_bits =
            legacy::parse_hex_u32(h).with_context(|| format!("--v-bits {h:?} is not a hex u32"))?;
    }

    // ---- output PNG (default: <repo-root>/build/state-render/tick<T>.png) --
    let out = match &cli.out {
        Some(p) => abs(p),
        None => {
            let tick = prepared
                .as_ref()
                .map(|p| p.data_tick)
                .or(cli.tick)
                .context(
                    "--out <PNG> is required here: no tick is available to build the default name \
                     (pass a TARGET tick or --tick <N>)",
                )?;
            let root = repo_root.as_ref().context(
                "cannot choose a default --out without a repository root; pass --out <PNG> or --repo-root <DIR>",
            )?;
            if prepared.as_ref().map(|p| p.mode) == Some("legacy_overlay") {
                resolve::default_legacy_out_png(root, tick)
            } else {
                resolve::default_out_png(root, tick)
            }
        }
    };

    // ---- gold PNG --------------------------------------------------------
    let gold = match &cli.gold {
        Some(g) => abs(g),
        None => {
            let tick = cli
                .tick
                .or_else(|| prepared.as_ref().map(|p| p.data_tick))
                .context(
                    "cannot select a gold PNG: pass --gold <PNG>, --tick <N>, or a TARGET state directory",
                )?;
            let root = repo_root.as_ref().context(
                "cannot auto-select the gold PNG without a repository root; pass --gold <PNG>",
            )?;
            render::resolve_gold_png(root, tick)?
        }
    };
    if !gold.is_file() {
        bail!(
            "gold PNG {} does not exist; pass an existing --gold <PNG>, or omit --gold to use \
             docs/gold_standard/manifest.json",
            gold.display()
        );
    }

    let compare_json = cli
        .compare_json
        .as_ref()
        .map(|p| abs(p))
        .unwrap_or_else(|| out.with_extension("compare.json"));

    // ---- compare-only ----------------------------------------------------
    if cli.compare_only {
        if !out.is_file() {
            bail!(
                "--compare-only: engine PNG {} does not exist.\n  \
                 render it first with `nfs4-state-render <TARGET>` (default output: \
                 build/state-render/tick<TICK>.png), or pass --out <existing PNG>",
                out.display()
            );
        }
        let eng = image::decode_png(&out)?;
        let gold_img = image::decode_png(&gold)?;
        let diff = image::compare_pixels(&eng, &gold_img)?;
        let report = make_report(
            prepared.as_ref(),
            &cli,
            &out,
            &gold,
            &diff,
            None,
            None,
            None,
            None,
            None,
            &compare_json,
        )?;
        write_report(&compare_json, &report)?;
        println!(
            "compare-only: {} vs {} -> exact_equal={} changed_pixels={} max_channel_diff={} mae_rgb={:.9}",
            out.display(),
            gold.display(),
            diff.exact_equal,
            diff.changed_pixels,
            diff.max_channel_diff,
            diff.mae_rgb
        );
        println!("report: {}", compare_json.display());
        return Ok(if diff.exact_equal || cli.allow_diff {
            0
        } else {
            4
        });
    }

    let prepared = prepared.expect("prepared state");
    let repo_root = repo_root.context(
        "cannot locate the repository root (looked for configs/state_bridge_grid.yaml + Cargo.toml \
         from the cwd / state path); run from the repo root or pass --repo-root <DIR>",
    )?;

    // ---- emit lossless legacy inputs ------------------------------------
    let emit_dir = cli
        .emit_dir
        .as_ref()
        .map(|p| absolutize(p))
        .unwrap_or_else(|| {
            let stem = out
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "state-render".into());
            out.parent()
                .unwrap_or_else(|| Path::new("."))
                .join(format!("{stem}.legacy"))
        });
    fs::create_dir_all(&emit_dir)
        .with_context(|| format!("create emit dir {}", emit_dir.display()))?;
    let overlay_path = emit_dir.join("overlay.json");
    let grid_path = emit_dir.join("cloud_grid.bin");
    let mut overlay_bytes = serde_json::to_vec_pretty(&prepared.overlay)?;
    overlay_bytes.push(b'\n');
    fs::write(&overlay_path, &overlay_bytes)
        .with_context(|| format!("write {}", overlay_path.display()))?;
    fs::write(&grid_path, &prepared.grid)
        .with_context(|| format!("write {}", grid_path.display()))?;
    let overlay_sha = sha256_hex(&overlay_bytes);
    let grid_sha = sha256_hex(&prepared.grid);

    let state_json = cli
        .engine_state
        .as_ref()
        .map(|p| absolutize(p))
        .unwrap_or_else(|| out.with_extension("state.json"));
    let log_path = cli
        .log
        .as_ref()
        .map(|p| absolutize(p))
        .unwrap_or_else(|| out.with_extension("run.log"));
    let config = cli
        .config
        .as_ref()
        .map(|p| absolutize(p))
        .unwrap_or_else(|| PathBuf::from("configs/state_bridge_grid.yaml"));

    let engine_bin = match &cli.nfs4_bin {
        Some(b) => render::resolve_engine_bin(&repo_root, Some(&absolutize(b)))?,
        None => match render::resolve_engine_bin(&repo_root, None) {
            Ok(b) => b,
            Err(e) if cli.dry_run => {
                eprintln!("note: {e:#}");
                repo_root.join(if cfg!(windows) {
                    "target/debug/nfs4.exe"
                } else {
                    "target/debug/nfs4"
                })
            }
            Err(e) => return Err(e),
        },
    };

    let opts = RenderOptions {
        repo_root: repo_root.clone(),
        engine_bin,
        config,
        width: cli.width,
        height: cli.height,
        frames: cli.frames,
        msaa: cli.msaa,
        out_png: out.clone(),
        overlay_json: overlay_path.clone(),
        cloud_grid: grid_path.clone(),
        v_bits: prepared.v_bits,
        state_json: state_json.clone(),
        log_path: log_path.clone(),
        trace_dir: cli.trace_dir.as_ref().map(|p| absolutize(p)),
        env_base: cli.env_base.as_ref().map(|p| absolutize(p)),
        mirror_tick: match prepared.data_tick {
            451 => Some(451),
            640 => Some(640),
            other => {
                eprintln!(
                    "note: tick {other} is not one of the two R725 gold ticks; \
                     NFS4_R725_MIRROR_TICK stays unset (journal mirror + computed car paths)"
                );
                None
            }
        },
        gold_state_dir: prepared.state_dir.clone(),
    };
    let plan = render::plan_render(&opts)?;

    if cli.dry_run {
        println!(
            "state: mode={} tick={} start_tick={}",
            prepared.mode, prepared.data_tick, prepared.start_tick
        );
        println!(
            "emitted overlay: {} (sha256 {overlay_sha})",
            overlay_path.display()
        );
        println!(
            "emitted grid:    {} (sha256 {grid_sha})",
            grid_path.display()
        );
        println!("output PNG:      {}", out.display());
        println!("gold:            {}", gold.display());
        println!("engine cwd:      {}", plan.cwd.display());
        println!("engine program:  {}", plan.program.display());
        println!("engine args:     {}", plan.args.join(" "));
        println!("engine NFS4_* env:");
        for (k, v) in &plan.nfs4_env {
            println!("  {k}={v}");
        }
        return Ok(0);
    }

    // ---- render ----------------------------------------------------------
    let outcome = render::run_plan(&opts, &plan)?;
    let outcome_json = serde_json::to_value(&outcome)?;

    // ---- compare ---------------------------------------------------------
    let eng = image::decode_png(&out)?;
    let gold_img = image::decode_png(&gold)?;
    let diff = image::compare_pixels(&eng, &gold_img)?;
    let report = make_report(
        Some(&prepared),
        &cli,
        &out,
        &gold,
        &diff,
        Some(&outcome_json),
        Some(&overlay_path),
        Some(&overlay_sha),
        Some(&grid_path),
        Some(&grid_sha),
        &compare_json,
    )?;
    write_report(&compare_json, &report)?;

    println!(
        "rendered {}x{} tick {} in {} ms -> {}",
        diff.engine_size[0],
        diff.engine_size[1],
        prepared.data_tick,
        outcome.duration_ms,
        out.display()
    );
    println!(
        "compare vs {}: exact_equal={} changed_pixels={} ({:.6}%) max_channel_diff={} mae_rgb={:.9} pixels_gt_16={}",
        gold.display(),
        diff.exact_equal,
        diff.changed_pixels,
        diff.changed_fraction * 100.0,
        diff.max_channel_diff,
        diff.mae_rgb,
        diff.pixels_gt_16
    );
    println!("report: {}", compare_json.display());
    println!("engine log: {}", log_path.display());
    Ok(if diff.exact_equal || cli.allow_diff {
        0
    } else {
        4
    })
}

fn main() {
    match run() {
        Ok(code) => std::process::exit(code),
        Err(e) => {
            eprintln!("nfs4-state-render: error: {e:#}");
            std::process::exit(2);
        }
    }
}
