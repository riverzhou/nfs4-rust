//! `nfs4-state-dump` — the two halves of the standard-state pipeline:
//!
//! * `capture` — retail process → raw fixed-address memory dump blocks
//!   (`bpt<tick>_*.bin`) via the R725 cdb `.writemem` recipe;
//! * `convert` — raw dump blocks (+ grid + RDC aux bundle) →
//!   `gold_state/tickNNN/` (structured JSON + textures index).
//!
//! See `docs/STATE_FILESYSTEM.md`; `nfs4-state-render` consumes the result.

#[path = "../state_capture.rs"]
mod state_capture;
#[path = "../state_import.rs"]
mod state_import;

use clap::{Parser, Subcommand};

const ABOUT: &str = "Standard-state capture (retail memory -> raw dump blocks) and convert \
(raw dump blocks -> gold_state/tickNNN structured files).";

const EXAMPLES: &str = "\
QUICK START
  nfs4-state-dump capture 451
      # write build/recon/round725/run451/windbg/win/bpt451_state.cdb (20 .writemem blocks);
      # with --pid <PID> it attaches cdb and arms the 0x51BD7A tick451 breakpoint.
      # RenderDoc same-frame capture (F12 / API) is the documented companion step.
  nfs4-state-dump convert 451
      # auto-discover the R725 dumps + grid + tick451_aux_bundle.json and write
      # gold_state/tick451 (one-command convert; --dry-run prints the plan only).
  nfs4-state-render tick451
      # render gold_state/tick451 -> build/state-render/tick451.png and auto-compare
      # against docs/gold_standard/tick451_countdown.png (exit 0 only on 0 diff).

  `nfs4-state-dump capture --help` and `nfs4-state-dump convert --help` list every
  override and the full field/format notes.
";

#[derive(Parser)]
#[command(
    name = "nfs4-state-dump",
    version,
    about = ABOUT,
    long_about = None,
    after_help = EXAMPLES,
    arg_required_else_help = true
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Capture raw fixed-address memory dump blocks from the retail process (cdb script + attach).
    Capture(state_capture::CaptureArgs),
    /// Convert raw R725 dump blocks (+ grid + RDC aux bundle) into gold_state/tickNNN.
    Convert(state_import::ConvertArgs),
}

fn run() -> anyhow::Result<()> {
    match Cli::parse().cmd {
        Cmd::Capture(args) => state_capture::cli(args),
        Cmd::Convert(args) => state_import::cli(args),
    }
}

fn main() {
    env_logger::init();
    if let Err(e) = run() {
        eprintln!("nfs4-state-dump: error: {e:#}");
        std::process::exit(2);
    }
}
