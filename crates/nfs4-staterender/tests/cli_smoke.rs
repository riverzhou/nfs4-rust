//! End-to-end (no GPU / no engine run) smoke tests for the
//! `nfs4-state-render` command line:
//!
//! * `-h` / `--help` show the shorthand examples and every input mode;
//! * `--compare-only` compares two small PNGs without loading a state tree;
//! * the tick-only shorthand resolves `gold_state/tickNNN`, picks
//!   `build/state-render/tickNNN.png` as the default output, auto-selects the
//!   same-tick gold PNG and compares it (exit 0 on equal pixels, 4 on diff);
//! * `tick451 --dry-run` loads the real `gold_state/tick451` (tracked JSON),
//!   emits the lossless engine inputs and prints the engine plan;
//! * error paths (unknown tick, incomplete state directory, missing engine PNG)
//!   are friendly and exit 2.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::Value;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_nfs4-state-render")
}

/// Workspace/repo root (the crate lives at crates/nfs4-staterender).
fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

fn run(args: &[&str], cwd: &Path) -> Output {
    Command::new(bin())
        .args(args)
        .current_dir(cwd)
        .output()
        .expect("spawn nfs4-state-render")
}

fn text(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

fn run_text(args: &[&str], cwd: &Path) -> (Option<i32>, String) {
    let out = run(args, cwd);
    (out.status.code(), text(&out))
}

struct Tmp(PathBuf);

static NEXT: AtomicUsize = AtomicUsize::new(0);

impl Tmp {
    fn new(tag: &str) -> Self {
        let n = NEXT.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!(
            "nfs4_staterender_cli_smoke_{tag}_{}_{n}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Tmp(dir)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn write_png(path: &Path, rgba: [u8; 4], w: u32, h: u32) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    let file = fs::File::create(path).unwrap();
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut wr = enc.write_header().unwrap();
    let mut data = Vec::with_capacity((w * h * 4) as usize);
    for _ in 0..w * h {
        data.extend_from_slice(&rgba);
    }
    wr.write_image_data(&data).unwrap();
}

fn copy_file(from: &Path, to: &Path) {
    fs::create_dir_all(to.parent().unwrap()).unwrap();
    fs::copy(from, to).unwrap();
}

#[test]
fn help_shows_quickstart_examples_and_every_input_mode() {
    let root = repo_root();
    for flag in ["-h", "--help"] {
        let out = run(&[flag], &root);
        assert!(out.status.success(), "{flag}: {}", text(&out));
        let t = text(&out);
        for needle in [
            "QUICK START",
            "nfs4-state-render tick451",
            "nfs4-state-render 640",
            "WHAT TARGET ACCEPTS",
            "--state-dir <DIR>",
            "--compare-only",
            "--dry-run",
            "--legacy-overlay <JSON>",
            "build/state-render/tick<TICK>.png",
        ] {
            assert!(
                t.contains(needle),
                "{flag} help is missing {needle:?}:\n{t}"
            );
        }
    }

    // Bare invocation prints help (clap `arg_required_else_help`), not a
    // one-line "missing --state-dir" error.
    let (code, t) = run_text(&[], &root);
    assert_eq!(code, Some(2), "{t}");
    assert!(t.contains("Usage:"), "{t}");
    assert!(t.contains("nfs4-state-render tick451"), "{t}");
}

#[test]
fn compare_only_small_pngs_report_exit_codes() {
    let tmp = Tmp::new("cmp");
    let gold = tmp.path().join("gold.png");
    let engine = tmp.path().join("engine.png");
    write_png(&gold, [10, 20, 30, 255], 4, 3);
    write_png(&engine, [10, 20, 30, 255], 4, 3);

    let args = [
        "--compare-only",
        "--out",
        engine.to_str().unwrap(),
        "--gold",
        gold.to_str().unwrap(),
    ];
    // cwd is outside the repo on purpose: with --out + --gold no repo is needed.
    let (code, t) = run_text(&args, tmp.path());
    assert_eq!(code, Some(0), "{t}");
    assert!(t.contains("exact_equal=true changed_pixels=0"), "{t}");
    assert!(t.contains("report:"), "{t}");

    let report_path = tmp.path().join("engine.compare.json");
    let report: Value = serde_json::from_slice(&fs::read(&report_path).unwrap()).unwrap();
    assert_eq!(report["schema"], "nfs4-state-render.report@1");
    assert_eq!(report["mode"], "compare_only");
    assert_eq!(report["acceptance"]["passed"], true);
    assert_eq!(report["compare"]["changed_pixels"], 0);
    assert_eq!(report["compare"]["engine_size"], serde_json::json!([4, 3]));
    assert_eq!(report["gold"]["path"], gold.to_str().unwrap());
    assert_eq!(report["engine_png"]["sha256"], report["gold"]["sha256"]);

    // One changed pixel -> exit 4 and a failed report.
    write_png(&engine, [10, 20, 31, 255], 4, 3);
    let (code, t) = run_text(&args, tmp.path());
    assert_eq!(code, Some(4), "{t}");
    assert!(t.contains("exact_equal=false changed_pixels=12"), "{t}");
    let report: Value = serde_json::from_slice(&fs::read(&report_path).unwrap()).unwrap();
    assert_eq!(report["acceptance"]["passed"], false);
    assert_eq!(report["acceptance"]["report_only"], false);
    assert_eq!(report["compare"]["changed_pixels"], 12);

    // --allow-diff keeps the same report but exits 0 (report-only mode).
    let mut with_allow = args.to_vec();
    with_allow.push("--allow-diff");
    let (code, t) = run_text(&with_allow, tmp.path());
    assert_eq!(code, Some(0), "{t}");
    let report: Value = serde_json::from_slice(&fs::read(&report_path).unwrap()).unwrap();
    assert_eq!(report["acceptance"]["passed"], false);
    assert_eq!(report["acceptance"]["report_only"], true);
}

#[test]
fn missing_compare_only_png_points_at_the_render_command() {
    let tmp = Tmp::new("missing_png");
    let root = repo_root();
    let (code, t) = run_text(
        &[
            "--compare-only",
            "--out",
            tmp.path().join("nope.png").to_str().unwrap(),
            "--tick",
            "451",
            "--repo-root",
            root.to_str().unwrap(),
        ],
        tmp.path(),
    );
    assert_eq!(code, Some(2), "{t}");
    assert!(t.contains("--compare-only: engine PNG"), "{t}");
    assert!(t.contains("does not exist"), "{t}");
    assert!(t.contains("nfs4-state-render <TARGET>"), "{t}");
}

#[test]
fn unknown_tick_lists_available_ticks_and_exits_2() {
    let tmp = Tmp::new("unknown_tick");
    let root = repo_root();
    let (code, t) = run_text(
        &["999", "--dry-run", "--repo-root", root.to_str().unwrap()],
        tmp.path(),
    );
    assert_eq!(code, Some(2), "{t}");
    assert!(t.contains("no state directory for tick 999"), "{t}");
    assert!(t.contains("available gold_state ticks:"), "{t}");
    assert!(t.contains("tick451"), "{t}");
    assert!(t.contains("nfs4-state-dump convert 999"), "{t}");
    assert!(t.contains("--state-dir"), "{t}");
}

#[test]
fn incomplete_state_dir_lists_all_missing_files_and_exits_2() {
    let tmp = Tmp::new("incomplete");
    let fake_repo = tmp.path().join("repo");
    let state = fake_repo.join("gold_state").join("tick451");
    fs::create_dir_all(&state).unwrap();
    fs::write(state.join("manifest.json"), b"{}").unwrap();

    let (code, t) = run_text(
        &[
            "tick451",
            "--dry-run",
            "--repo-root",
            fake_repo.to_str().unwrap(),
        ],
        &fake_repo,
    );
    assert_eq!(code, Some(2), "{t}");
    assert!(t.contains("is not a complete gold_state directory"), "{t}");
    for missing in [
        "frame.json",
        "camera.json",
        "racers.json",
        "cloud.json",
        "hud.json",
    ] {
        assert!(t.contains(missing), "error should list {missing}:\n{t}");
    }
    assert!(t.contains("nfs4-state-dump convert 451"), "{t}");
}

#[test]
fn tick_only_compare_only_uses_default_out_name_and_same_tick_gold() {
    // A synthetic repo root: the six state JSON files + a tiny gold-standard
    // manifest/PNG.  Then run from an unrelated cwd with only `tick451`.
    let tmp = Tmp::new("defaults");
    let fake_repo = tmp.path().join("repo");
    let state = fake_repo.join("gold_state").join("tick451");
    fs::create_dir_all(&state).unwrap();
    for name in [
        "manifest.json",
        "frame.json",
        "camera.json",
        "racers.json",
        "cloud.json",
        "hud.json",
    ] {
        copy_file(
            &repo_root().join("gold_state").join("tick451").join(name),
            &state.join(name),
        );
    }
    let gold = fake_repo.join("docs/gold_standard/tiny.png");
    write_png(&gold, [1, 2, 3, 255], 2, 2);
    fs::write(
        fake_repo.join("docs/gold_standard/manifest.json"),
        r#"{"frames":[{"tick":451,"file":"docs/gold_standard/tiny.png"}]}"#,
    )
    .unwrap();

    // Pre-create the default output: <repo-root>/build/state-render/tick451.png.
    let default_out = fake_repo.join("build/state-render/tick451.png");
    copy_file(&gold, &default_out);

    let cwd = tmp.path().join("elsewhere");
    fs::create_dir_all(&cwd).unwrap();
    let (code, t) = run_text(
        &[
            "tick451",
            "--compare-only",
            "--repo-root",
            fake_repo.to_str().unwrap(),
            "--no-verify-manifest",
        ],
        &cwd,
    );
    assert_eq!(code, Some(0), "{t}");
    assert!(t.contains("tick451.png"), "{t}");
    assert!(t.contains("tiny.png"), "{t}");
    assert!(t.contains("changed_pixels=0"), "{t}");

    let report = fake_repo.join("build/state-render/tick451.compare.json");
    let v: Value = serde_json::from_slice(&fs::read(&report).unwrap()).unwrap();
    assert_eq!(v["mode"], "gold_state");
    assert_eq!(v["data_tick"], 451);
    assert_eq!(
        PathBuf::from(v["engine_png"]["path"].as_str().unwrap()),
        default_out
    );
    assert_eq!(PathBuf::from(v["gold"]["path"].as_str().unwrap()), gold);
    assert_eq!(v["acceptance"]["passed"], true);

    // A differing default-out PNG exits 4, still through the tick-only form.
    write_png(&default_out, [9, 9, 9, 255], 2, 2);
    let (code, t) = run_text(
        &[
            "451",
            "--compare-only",
            "--repo-root",
            fake_repo.to_str().unwrap(),
            "--no-verify-manifest",
        ],
        &cwd,
    );
    assert_eq!(code, Some(4), "{t}");
    assert!(t.contains("exact_equal=false"), "{t}");
}

#[test]
fn tick451_tick_only_dry_run_uses_real_state_and_default_output() {
    let root = repo_root();
    let default_png = root.join("build/state-render/tick451.png");
    // A previous real render may already be present; dry-run must leave it
    // byte-for-byte untouched (or absent if it did not exist before).
    let before = fs::read(&default_png).ok();
    let (code, t) = run_text(&["tick451", "--dry-run"], &root);
    assert_eq!(code, Some(0), "{t}");
    assert!(
        t.contains("state: mode=gold_state tick=451 start_tick=512"),
        "{t}"
    );
    assert!(t.contains("tick451_countdown.png"), "{t}");
    assert!(t.contains("engine args:"), "{t}");
    assert!(t.contains("--config configs/state_bridge_grid.yaml"), "{t}");
    assert!(t.contains("--width 3840 --height 2160 --frames 2"), "{t}");
    assert!(t.contains("NFS4_R725_MIRROR_TICK=451"), "{t}");
    // Round736: the standard state directory is handed to the engine so it
    // reads geometry/*.json + textures/*.fsh itself (no baked R725 data).
    assert!(
        t.lines()
            .any(|l| l.contains("NFS4_GOLD_STATE_DIR=") && l.contains("tick451")),
        "{t}"
    );
    // Default out = <repo-root>/build/state-render/tick451.png; dry-run writes
    // the lossless engine inputs next to it but never runs the engine.
    assert!(t.contains("output PNG:"), "{t}");
    assert!(t.contains("tick451.png"), "{t}");
    let emitted = root.join("build/state-render/tick451.legacy");
    assert!(emitted.join("overlay.json").is_file());
    assert!(emitted.join("cloud_grid.bin").is_file());
    assert_eq!(
        fs::read(&default_png).ok(),
        before,
        "dry-run must not create or modify the screenshot"
    );
}

#[test]
fn explicit_state_dir_out_still_works_and_conflicts_are_rejected() {
    let root = repo_root();
    let tmp = Tmp::new("explicit");
    let out = tmp.path().join("explicit.png");

    let (code, t) = run_text(
        &[
            "--state-dir",
            "gold_state/tick640",
            "--out",
            out.to_str().unwrap(),
            "--dry-run",
        ],
        &root,
    );
    assert_eq!(code, Some(0), "{t}");
    assert!(
        t.contains("state: mode=gold_state tick=640 start_tick=512"),
        "{t}"
    );
    assert!(t.contains("tick640_gostart+2s.png"), "{t}");
    assert!(t.contains("NFS4_R725_MIRROR_TICK=640"), "{t}");

    // positional TARGET and --state-dir are mutually exclusive.
    let (code, t) = run_text(
        &[
            "tick451",
            "--state-dir",
            "gold_state/tick451",
            "--dry-run",
            "--out",
            out.to_str().unwrap(),
        ],
        &root,
    );
    assert_eq!(code, Some(2), "{t}");
    assert!(t.contains("--state-dir"), "{t}");
}
