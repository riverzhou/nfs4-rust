//! `nfs4-state-dump capture`: emit the canonical cdb `.writemem` script for
//! one R725 frozen-tick and (optionally) attach cdb to the running retail
//! process at the `0x51BD7A` tick-boundary breakpoint.
//!
//! Scope (honest): this command covers the raw-memory half of the R725
//! capture recipe — the same 20 fixed-address blocks that
//! `nfs4-state-dump convert` reads back.  The same-frame RenderDoc capture
//! (F12 / RenderDoc API → `same_run.rdc` → vertex ring + textures → aux
//! bundle) is a separate, documented step; the fully automated R725
//! orchestrator lives in `build/recon/round725/s4_windbg_cap725_capture.py`.
//! See `docs/STATE_FILESYSTEM.md` "capture".

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{bail, Context, Result};
use clap::Parser;

use crate::state_import::parse_tick;

pub const CAPTURE_EXAMPLES: &str = "\
WHAT IT DOES
  Writes <out>/bpt<TICK>_state.cdb with the 20 canonical .writemem blocks of the R725
  recipe (globals/cloud/racers/camera/hud/view/rng/weather), then either:
    * without --pid : prints the cdb attach command and exits (script only);
    * with    --pid : arms the 0x51BD7A breakpoint (condition dwo(0x853B5C)==TICK)
                      and attaches cdb to that PID. After the script runs you get a cdb
                      prompt: `bp` is still set; type `q` to leave (it detaches).
  The memory blocks are written while the process is frozen at the breakpoint, so
  there is no torn read. Default out = build/recon/round725/run<TICK>/windbg/win.

EXAMPLES
  nfs4-state-dump capture 451
  nfs4-state-dump capture tick640 --out build/recon/round725/run640/windbg/win
  nfs4-state-dump capture 451 --pid 12345 --cdb C:/path/cdbX64.exe
  nfs4-state-dump capture 451 --pid 12345 --dry-run     # print the cdb command only

SAME-FRAME RENDERDOC HALF (F12 / API; not automated here)
  Launch the 60 fps copy under RenderDoc and trigger a capture at the same breakpoint:
    renderdoccmd capture --capture-file build/recon/round725/run451/capture/same_run.rdc <copy>\\nfs4.exe
    (or press F12 / call the RenderDoc API trigger while the breakpoint script is running)
  Save the .rdc; its single Present event is the 4K frame paired with these raw blocks.
  The R725 automation (menu gate via tools/memory_recon/auto_race.py, cdb attach, F12,
  RDC copy) is build/recon/round725/s4_windbg_cap725_capture.py; capture here only
  regenerates the cdb script / runs cdb.  The RenderDoc replay + aux bundle step is
  what turns the RDC into geometry/*.json + tick<TICK>_aux_bundle.json.

NEXT
  nfs4-state-dump convert <TICK>      # raw blocks (+ grid + bundle) -> gold_state/tick<TICK>
  nfs4-state-render tick<TICK>        # 4K render + auto compare with the gold PNG
";

#[derive(Debug, Clone, Parser)]
#[command(after_help = CAPTURE_EXAMPLES)]
pub struct CaptureArgs {
    /// Tick to freeze at (`451` or `tick451`).
    #[arg(value_name = "TICK")]
    pub tick: String,
    /// Directory for the raw `bpt<tick>_*.bin` blocks and the generated cdb script.
    /// Default: <repo-root>/build/recon/round725/run<tick>/windbg/win.
    #[arg(long, value_name = "DIR")]
    pub out: Option<PathBuf>,
    /// Attach cdb to this running game PID and arm the tick-boundary breakpoint.
    #[arg(long, value_name = "PID")]
    pub pid: Option<u32>,
    /// cdb.exe (default: $NFS4_CDB, cdbX64.exe/cdb.exe on PATH, or the Windows
    /// Kits debugging-tools default).
    #[arg(long, value_name = "EXE")]
    pub cdb: Option<PathBuf>,
    /// Write the generated script and print the cdb command; never start cdb.
    #[arg(long)]
    pub dry_run: bool,
    /// Repository root (default: detected from the cwd).
    #[arg(long, value_name = "DIR")]
    pub repo_root: Option<PathBuf>,
}

fn absolutize(cwd: &Path, p: &Path) -> PathBuf {
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        cwd.join(p)
    }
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

fn cdb_path_text(path: &Path) -> String {
    // CDB is a Windows debugger and its script expects Windows separators.
    // Normalize so a script generated on Linux/macOS (and the unit test) has
    // the same canonical paths as one generated on Windows.
    let s = path.display().to_string().replace('/', "\\");
    if s.contains(' ') {
        format!("\"{s}\"")
    } else {
        s
    }
}

/// The canonical 20-block `.writemem` script (same addresses/lengths as the
/// R725 `tick_state.cdb`, parameterized by tick and output directory).
pub fn cdb_script(tick: u32, out_dir: &Path) -> String {
    let prefix = format!("bpt{tick}");
    let file = |suffix: &str| cdb_path_text(&out_dir.join(format!("{prefix}_{suffix}.bin")));
    let mut s = String::new();
    s.push_str(&format!(".echo ===BPT{tick}_STATE_START===\n"));
    s.push_str(&format!(
        ".printf \"bpt{tick} tick=%u start=%u lim60=%u lim68=%u\\n\", dwo(0x853b5c), dwo(0x853b64), dwo(0x853b60), dwo(0x853b68)\n"
    ));
    // (suffix, address, length) — the fixed global blocks.
    for (suffix, addr, len) in [
        ("globals_853A80", "0x853A80", "0x100"),
        ("cloud_params_7C8580", "0x7C8580", "0x60"),
        ("cloud_grid_pos_7C8B68", "0x7C8B68", "0x7EC"),
        ("cloud_grid_uvcolor_7C9354", "0x7C9354", "0x7EC"),
        ("rng_5C3A68", "0x5C3A68", "0x18"),
        ("weather_8B1BA8", "0x8B1BA8", "0x30"),
        ("hud_7C3D80", "0x7C3D80", "0x60"),
        ("hud_7C4B00", "0x7C4B00", "0x40"),
        ("racer_count_661A64", "0x661A64", "0x4"),
        ("racer_ptrs_661AC8", "0x661AC8", "0x20"),
    ] {
        s.push_str(&format!(".writemem {} {addr} L{len}\n", file(suffix)));
    }
    // Racer objects are pointer-indirect: poi(0x661AC8 + 4*i).
    for i in 0..8 {
        s.push_str(&format!("r @$t0 = dwo(0x661AC8 + 0x{:X})\n", i * 4));
        s.push_str(&format!(
            ".if (@$t0 != 0) {{ .writemem {} @$t0 L0xAD4 }} .else {{ .echo {prefix}_racer{i}_NULL }}\n",
            file(&format!("racer{i}_raw_ad4"))
        ));
    }
    // Camera object: dword_661958[0], falling back to dword_661950[0].
    s.push_str("r @$t1 = dwo(0x661958)\n");
    s.push_str(".if (@$t1 == 0) { r @$t1 = dwo(0x661950) }\n");
    s.push_str(&format!(
        ".if (@$t1 != 0) {{ .writemem {} @$t1 L0x190 }} .else {{ .echo {prefix}_CAMERA_NULL }}\n",
        file("camera_raw_190")
    ));
    s.push_str(&format!(
        ".writemem {} 0x828FE8 L0x120\n",
        file("view_context_raw_120")
    ));
    s.push_str(&format!(".echo ===BPT{tick}_STATE_DONE===\n"));
    s
}

/// The cdb command line that attaches to `pid`, arms the tick-boundary
/// breakpoint and runs the generated script when the condition matches.
pub fn cdb_attach_args(pid: u32, tick: u32, script: &Path) -> Vec<String> {
    // The script path is interpolated inside the breakpoint's CommandString
    // (already double-quoted), so its own quotes must be backslash-escaped.
    let script_text = cdb_path_text(script).replace('"', "\\\"");
    let cond = format!(
        "bp 0x51bd7a \".if (dwo(0x853b5c) == 0n{tick}) {{ $$>a<{script_text}; .echo BPT{tick}_STOPPED }} .else {{ gc }}\"; g"
    );
    vec!["-p".to_string(), pid.to_string(), "-c".to_string(), cond]
}

/// The breakpoint command part of `cdb_attach_args` (printed for humans).
pub fn breakpoint_command(tick: u32, script: &Path) -> String {
    cdb_attach_args(0, tick, script)
        .pop()
        .expect("cdb_attach_args has a condition")
}

fn resolve_cdb(explicit: Option<&Path>) -> Result<PathBuf> {
    if let Some(p) = explicit {
        if p.is_file() {
            return Ok(p.to_path_buf());
        }
        bail!("--cdb {} does not exist", p.display());
    }
    if let Ok(v) = std::env::var("NFS4_CDB") {
        let p = PathBuf::from(v);
        if p.is_file() {
            return Ok(p);
        }
        bail!("NFS4_CDB={} does not exist", p.display());
    }
    // Windows Kits debugging-tools defaults.
    for candidate in [
        r"C:\Program Files (x86)\Windows Kits\10\Debuggers\x64\cdb.exe",
        r"C:\Program Files\Windows Kits\10\Debuggers\x64\cdb.exe",
    ] {
        let p = PathBuf::from(candidate);
        if p.is_file() {
            return Ok(p);
        }
    }
    // Fall back to PATH lookup (`Command` will search PATH); cdbX64.exe is the
    // name used by the R725 capture script, cdb.exe is the SDK default.
    Ok(PathBuf::from("cdbX64.exe"))
}

pub fn cli(args: CaptureArgs) -> Result<()> {
    let tick = parse_tick(&args.tick).with_context(|| {
        format!(
            "invalid TICK {:?}: pass a tick number like `451` or `tick451`",
            args.tick
        )
    })?;
    if args.pid == Some(0) {
        bail!("--pid 0 is not a valid process id");
    }
    let cwd = std::env::current_dir().context("get current directory")?;
    let repo_root = match &args.repo_root {
        Some(r) => absolutize(&cwd, r),
        None => find_repo_root(&cwd).context(
            "cannot find the repository root (Cargo.toml + configs/state_bridge_grid.yaml); \
             run from the repo or pass --repo-root <DIR>",
        )?,
    };
    let out = match &args.out {
        Some(p) => absolutize(&cwd, p),
        None => repo_root.join(format!("build/recon/round725/run{tick}/windbg/win")),
    };
    let script_path = out.join(format!("bpt{tick}_state.cdb"));
    {
        let text = script_path.to_string_lossy();
        if text.contains(';') || text.contains('\n') || text.contains('\r') {
            bail!(
                "cdb script path {:?} contains a ';' or newline; cdb script lines cannot quote these — choose another --out",
                script_path
            );
        }
    }
    fs::create_dir_all(&out).with_context(|| format!("create raw dump dir {}", out.display()))?;
    let script = cdb_script(tick, &out);
    fs::write(&script_path, &script)
        .with_context(|| format!("write cdb script {}", script_path.display()))?;
    let n_writes = script.matches(".writemem").count();

    if out.join(format!("bpt{tick}_globals_853A80.bin")).is_file() {
        println!(
            "note: {} already holds bpt{tick} dumps; the script overwrites them when it runs",
            out.display()
        );
    }
    println!("state-dump capture: tick {tick}");
    println!(
        "  raw dump dir: {}",
        out.display().to_string().replace('\\', "/")
    );
    println!(
        "  cdb script:   {} ({n_writes} .writemem blocks)",
        script_path.display().to_string().replace('\\', "/")
    );

    match args.pid {
        Some(pid) if !args.dry_run => {
            let cdb = resolve_cdb(args.cdb.as_deref())?;
            let cd_args = cdb_attach_args(pid, tick, &script_path);
            println!("  attaching:    {} -p {pid} -c", cdb.display());
            println!("    {}", breakpoint_command(tick, &script_path));
            println!(
                "  waiting for dwo(0x853B5C)=={tick} at 0x51BD7A; when BPT{tick}_STOPPED appears, \
                 type `q` at the cdb prompt to detach"
            );
            let status = Command::new(&cdb)
                .args(&cd_args)
                .status()
                .with_context(|| {
                    format!(
                        "start {} (install the Windows SDK Debugging Tools or pass --cdb <cdb.exe>)",
                        cdb.display()
                    )
                })?;
            if !status.success() {
                bail!("cdb exited with {status}");
            }
            let globals = out.join(format!("bpt{tick}_globals_853A80.bin"));
            if !globals.is_file() {
                bail!(
                    "cdb exited without writing {}: the 0x51BD7A condition dwo(0x853B5C)=={tick} \
                     did not fire (wrong PID / the tick had already passed?)",
                    globals.display()
                );
            }
            println!("  captured:     {}", globals.display());
        }
        Some(pid) => {
            let cdb = args
                .cdb
                .clone()
                .or_else(|| std::env::var_os("NFS4_CDB").map(PathBuf::from))
                .unwrap_or_else(|| PathBuf::from("cdbX64.exe"));
            println!("  dry-run cdb:  {} -p {pid} -c", cdb.display());
            println!("    {}", breakpoint_command(tick, &script_path));
            println!("dry-run: cdb not started; no memory blocks written");
        }
        None => {
            println!("  attach:       cdb -p <PID> -c");
            println!("    {}", breakpoint_command(tick, &script_path));
            println!("    (or just: nfs4-state-dump capture {tick} --pid <PID>)");
            println!("  no --pid given: script only, nothing captured yet");
        }
    }

    println!(
        "next: RenderDoc same-frame capture (F12 / API) -> tick{tick} aux bundle, \
         then `nfs4-state-dump convert {tick}`"
    );
    println!("      `nfs4-state-dump capture --help` documents the RenderDoc half");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn script_has_the_twenty_canonical_blocks_and_tick_names() {
        let out = Path::new(r"C:\tmp\bpt_out");
        let script = cdb_script(640, out);
        assert_eq!(script.matches(".writemem").count(), 20, "{script}");
        for suffix in [
            "globals_853A80",
            "cloud_params_7C8580",
            "cloud_grid_pos_7C8B68",
            "cloud_grid_uvcolor_7C9354",
            "rng_5C3A68",
            "weather_8B1BA8",
            "hud_7C3D80",
            "hud_7C4B00",
            "racer_count_661A64",
            "racer_ptrs_661AC8",
            "camera_raw_190",
            "view_context_raw_120",
        ] {
            let want = format!("bpt640_{suffix}.bin");
            assert!(script.contains(&want), "missing {want}:\n{script}");
        }
        for i in 0..8 {
            assert!(script.contains(&format!("bpt640_racer{i}_raw_ad4.bin")));
            assert!(script.contains(&format!("dwo(0x661AC8 + 0x{:X})", i * 4)));
        }
        assert!(script.contains(".echo ===BPT640_STATE_START==="));
        assert!(script.contains(".echo ===BPT640_STATE_DONE==="));
        // All output paths are rooted in --out.
        assert!(script.contains(r"C:\tmp\bpt_out\bpt640_globals_853A80.bin"));
    }

    #[test]
    fn attach_condition_matches_the_round725_recipe() {
        let script = Path::new(r"C:\tmp\bpt_out\bpt451_state.cdb");
        let args = cdb_attach_args(1234, 451, script);
        assert_eq!(args[0], "-p");
        assert_eq!(args[1], "1234");
        assert_eq!(args[2], "-c");
        let cond = &args[3];
        assert!(
            cond.starts_with("bp 0x51bd7a \".if (dwo(0x853b5c) == 0n451)"),
            "{cond}"
        );
        assert!(
            cond.contains(r"$$>a<C:\tmp\bpt_out\bpt451_state.cdb"),
            "{cond}"
        );
        assert!(cond.ends_with(".else { gc }\"; g"), "{cond}");
    }

    #[test]
    fn tick_specs_capture_accept_number_and_tick_prefix() {
        assert_eq!(parse_tick("451"), Some(451));
        assert_eq!(parse_tick("tick640"), Some(640));
        assert_eq!(parse_tick("banana"), None);
    }
}
