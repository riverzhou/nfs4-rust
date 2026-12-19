#!/usr/bin/env bash
# Stage-4 RVX sparse numeric regression gate (memory-derived numbers only; no
# reference image and no image metric is read or tuned).  This checks the
# 24x14 grid (288 interior points); it is NOT the stage-4 exit gate -- the
# 240x136 dense audit in build/recon/agent_round310 exposed hidden mismatches
# on the same dump.  Passing here only guards against regression of the sparse
# numbers.
#
# When the gitignored forensic inputs are present, this script really runs the
# debug engine on the memory-camera countdown config at 4K
# (configs/state_bridge_grid.yaml) with NFS4_RETAIL_DEPTH=1 and writes:
#   * NFS4_RVX_DUMP          -> rvx_stage4_world.tsv
#   * NFS4_CLIPPED_RVX_DUMP  -> rvx_stage4_clipped_rhw.tsv
#     (NFS4_CLIPPED_RVX_RHW=1, NFS4_CLIPPED_RVX_SOURCE=1)
# It then reconciles the clipped TSV against the NFS4JSTR memory journal with
# the numeric grid tools:
#   * tools/memory_recon/rvx_compare.py       (coverage + screen-linear top z)
#   * tools/memory_recon/rvx_rhw_compare.py   (screen-linear rhw of the top hit)
#   * tools/memory_recon/stage4_numeric_gate.py (asserts the sparse baseline)
#
# If the gitignored journal artifacts (or the game data needed to generate the
# dump) are absent, prints SKIP and exits 0.
#
# Usage:
#   scripts/check_stage4_rvx.sh [--rvx TSV] [--reuse-dump]
#                               [--out-dir DIR] [--journal-dir DIR] [--no-build]
#
#   --rvx TSV       reuse an existing clipped RHW+SOURCE TSV (skip engine run)
#   --reuse-dump    reuse DIR/rvx_stage4_clipped_rhw.tsv if it already exists
#   --out-dir DIR   reports/logs directory (default build/recon/agent_round308)
#   --no-build      do not run `cargo build -p nfs4`; use existing binary
#
# Environment:
#   STAGE4_OUT_DIR, STAGE4_JOURNAL_DIR, STAGE4_RVX, STAGE4_GAME_DIR,
#   STAGE4_BIN, STAGE4_NO_BUILD=1, PYTHON (default: python)
#
# Outputs (all gitignored, default build/recon/agent_round308/):
#   rvx_stage4_world.tsv, rvx_stage4_clipped_rhw.tsv, stage4_engine.log,
#   rvx_compare_stage4.json, rvx_rhw_compare_stage4.json,
#   stage4_numeric_gate.json, stage4_numeric_gate.log
set -euo pipefail
cd "$(dirname "$0")/.."

usage() {
  awk 'NR > 1 && /^#/ { sub(/^# ?/, ""); print; next } NR > 1 { exit }' "$0"
}

OUT_DIR="${STAGE4_OUT_DIR:-build/recon/agent_round308}"
JOURNAL_DIR="${STAGE4_JOURNAL_DIR:-build/recon/extracted/pairfinal_phase1/journal}"
RVX="${STAGE4_RVX:-}"
REUSE_DUMP=0
NO_BUILD="${STAGE4_NO_BUILD:-0}"
PY="${PYTHON:-python}"
CONFIG="configs/state_bridge_grid.yaml"

while [ "$#" -gt 0 ]; do
  case "$1" in
    --rvx)
      [ "$#" -ge 2 ] || { echo "--rvx needs a path" >&2; exit 2; }
      RVX="$2"
      shift 2
      ;;
    --rvx=*) RVX="${1#--rvx=}"; shift ;;
    --reuse-dump) REUSE_DUMP=1; shift ;;
    --out-dir)
      [ "$#" -ge 2 ] || { echo "--out-dir needs a path" >&2; exit 2; }
      OUT_DIR="$2"
      shift 2
      ;;
    --out-dir=*) OUT_DIR="${1#--out-dir=}"; shift ;;
    --journal-dir)
      [ "$#" -ge 2 ] || { echo "--journal-dir needs a path" >&2; exit 2; }
      JOURNAL_DIR="$2"
      shift 2
      ;;
    --journal-dir=*) JOURNAL_DIR="${1#--journal-dir=}"; shift ;;
    --no-build) NO_BUILD=1; shift ;;
    -h|--help) usage; exit 0 ;;
    *) echo "unknown argument: $1" >&2; usage >&2; exit 2 ;;
  esac
done

# 1) Gitignored memory-journal artifacts (stage-1 extraction of the pairfinal
#    full-process dump). Without them this gate cannot run anywhere.
if [ ! -f "$JOURNAL_DIR/stream.bin" ] || [ ! -f "$JOURNAL_DIR/events.json" ]; then
  echo "SKIP stage4 rvx numeric gate: missing gitignored memory journal at $JOURNAL_DIR (stream.bin/events.json)"
  exit 0
fi

TSV="$OUT_DIR/rvx_stage4_clipped_rhw.tsv"
WORLD="$OUT_DIR/rvx_stage4_world.tsv"
ENGINE_LOG="$OUT_DIR/stage4_engine.log"

if [ -n "$RVX" ]; then
  if [ ! -f "$RVX" ]; then
    echo "SKIP stage4 rvx numeric gate: RVX TSV not found: $RVX"
    exit 0
  fi
  TSV="$RVX"
  echo "stage4: reusing existing RVX TSV: $TSV"
elif [ "$REUSE_DUMP" = "1" ] && [ -s "$TSV" ]; then
  echo "stage4: reusing existing engine dump: $TSV"
else
  # 2) The engine reads the retail game data configured in the YAML `game:`.
  #    Override with STAGE4_GAME_DIR for another machine.
  if [ -n "${STAGE4_GAME_DIR:-}" ]; then
    GAME_DIR="$STAGE4_GAME_DIR"
  else
    GAME_DIR=$(sed -nE 's/^[[:space:]]*game:[[:space:]]*"?([^"#]+)"?[[:space:]]*$/\1/p' "$CONFIG" | head -n 1)
  fi
  if [ -z "$GAME_DIR" ] || [ ! -d "$GAME_DIR" ]; then
    echo "SKIP stage4 rvx numeric gate: game data directory not present ($GAME_DIR)"
    exit 0
  fi

  mkdir -p "$OUT_DIR"

  if [ "$NO_BUILD" != "1" ] && command -v cargo >/dev/null 2>&1; then
    if ! cargo build -p nfs4 >"$OUT_DIR/stage4_build.log" 2>&1; then
      echo "FAIL stage4 rvx numeric gate: cargo build -p nfs4 failed (log: $OUT_DIR/stage4_build.log)" >&2
      tail -n 30 "$OUT_DIR/stage4_build.log" >&2 || true
      exit 1
    fi
  fi
  BIN="${STAGE4_BIN:-target/debug/nfs4}"
  [ -x "$BIN.exe" ] && BIN="$BIN.exe"
  if [ ! -x "$BIN" ]; then
    echo "SKIP stage4 rvx numeric gate: engine binary not available ($BIN)"
    exit 0
  fi

  # Start from a clean NFS4_* environment so stray debug switches from earlier
  # experiments cannot change the dumped geometry. Keep macOS' Vulkan loader
  # override if it was explicitly set.
  SAVED_VULKAN_LIB="${NFS4_VULKAN_LIB:-}"
  for v in $(compgen -v NFS4_ || true); do unset "$v"; done
  export NFS4_RETAIL_DEPTH=1
  export NFS4_RVX_DUMP="$WORLD"
  export NFS4_CLIPPED_RVX_DUMP="$TSV"
  export NFS4_CLIPPED_RVX_RHW=1
  export NFS4_CLIPPED_RVX_SOURCE=1
  if [ -n "$SAVED_VULKAN_LIB" ]; then export NFS4_VULKAN_LIB="$SAVED_VULKAN_LIB"; fi

  echo "stage4: running engine 4K dump (config=$CONFIG, NFS4_RETAIL_DEPTH=1, RVX/CLIPPED dump, RHW/SOURCE)"
  set +e
  "$BIN" --config "$CONFIG" --width 3840 --height 2160 --frames 2 >"$ENGINE_LOG" 2>&1
  engine_rc=$?
  set -e
  if [ "$engine_rc" -ne 0 ]; then
    echo "FAIL stage4 rvx numeric gate: engine exited $engine_rc (log: $ENGINE_LOG)" >&2
    tail -n 20 "$ENGINE_LOG" >&2 || true
    exit 1
  fi
  if [ ! -s "$TSV" ] || [ ! -s "$WORLD" ]; then
    echo "FAIL stage4 rvx numeric gate: engine did not write both RVX dumps (log: $ENGINE_LOG)" >&2
    exit 1
  fi
fi

mkdir -p "$OUT_DIR"

# 3) 4K sanity: the numeric grid is defined on the 3840x2160 viewport both
#    sources were clipped/dumped for.
header="$(head -n 1 "$TSV")"
case "$header" in
  "# NFS4RVXD1 lw=3840 lh=2160 "*) ;;
  *)
    echo "FAIL stage4 rvx numeric gate: clipped RVX TSV is not a 4K dump: $header" >&2
    exit 1
    ;;
esac
if [ "$(wc -l < "$TSV")" -lt 1000 ]; then
  echo "FAIL stage4 rvx numeric gate: clipped RVX TSV looks truncated ($TSV)" >&2
  exit 1
fi

RC_JSON="$OUT_DIR/rvx_compare_stage4.json"
RHW_JSON="$OUT_DIR/rvx_rhw_compare_stage4.json"
GATE_JSON="$OUT_DIR/stage4_numeric_gate.json"
RC_LOG="$OUT_DIR/rvx_compare_stage4.log"
RHW_LOG="$OUT_DIR/rvx_rhw_compare_stage4.log"
GATE_LOG="$OUT_DIR/stage4_numeric_gate.log"

# 4) Numeric geometry comparisons: both read only the journal stream and the
#    clipped RVX TSV (no pixels, no reference images).
if ! "$PY" tools/memory_recon/rvx_compare.py \
  --journal-dir "$JOURNAL_DIR" --rvx "$TSV" --out "$RC_JSON" >"$RC_LOG" 2>&1; then
  echo "FAIL stage4 rvx numeric gate: rvx_compare.py failed (log: $RC_LOG)" >&2
  cat "$RC_LOG" >&2 || true
  exit 1
fi
if ! "$PY" tools/memory_recon/rvx_rhw_compare.py \
  --journal-dir "$JOURNAL_DIR" --rvx "$TSV" --out "$RHW_JSON" >"$RHW_LOG" 2>&1; then
  echo "FAIL stage4 rvx numeric gate: rvx_rhw_compare.py failed (log: $RHW_LOG)" >&2
  cat "$RHW_LOG" >&2 || true
  exit 1
fi

# 5) Assert the Round-309 numeric baseline and print the summary.
set +e
"$PY" tools/memory_recon/stage4_numeric_gate.py \
  --rvx-compare "$RC_JSON" --rhw-compare "$RHW_JSON" --out "$GATE_JSON" 2>&1 \
  | tee "$GATE_LOG"
gate_rc=${PIPESTATUS[0]}
set -e
if [ "$gate_rc" -ne 0 ]; then
  echo "FAIL stage4 rvx numeric gate: numeric assertions failed (reports in $OUT_DIR)" >&2
  exit "$gate_rc"
fi
echo "stage4 rvx numeric gate: PASS (reports/logs in $OUT_DIR)"
