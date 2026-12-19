#!/usr/bin/env bash
# Stage-4 present comparison wrapper (REPORT-ONLY; never a tuning loop).
#
# Order:
#   1) bash scripts/check_stage4_dense.sh --mode target  -> must print PASS
#      (exit 0 from a SKIP is NOT treated as PASS).
#   2) If not PASS: refuse before building/running/reading any image, exit 3,
#      unless --diagnostic-only is given (then numbers are recorded but marked
#      diagnostic-only and never eligible as stage-4 exit evidence).
#   3) Build (optional) and run the independent ENGINE countdown scene:
#        target/debug/nfs4 --config configs/state_bridge_grid.yaml \
#          --width 3840 --height 2160 --frames 2 --screenshot ENGINE_PNG
#      All stray NFS4_* debug env vars are unset first.  Only
#      NFS4_RETAIL_DEPTH=1 is exported: it is the engine-side depth mapping the
#      numeric target gate was generated with (check_stage4_rvx.sh line 137),
#      not a journal overlay/plan switch.  On macOS an existing
#      NFS4_VULKAN_LIB (Vulkan loader path only) is preserved like
#      check_stage4_rvx.sh does.
#   4) python tools/memory_recon/stage4_present_compare.py ENGINE_PNG VULKAN_PNG
#      (the tool itself re-checks the numeric target gate first).
#
# Defaults:
#   OUT_DIR=build/recon/agent_round315
#   VULKAN_PNG=build/recon/journals/pairfinal.rdc_4k.png   (true RenderDoc
#                present image, frame1455, PresentedImage 15521, event 30308;
#                NOT pairfinal.replay.png / gstatecheck*.mfs.live.png)
#   ENGINE_PNG=$OUT_DIR/present_engine_4k.png
#   JSON=$OUT_DIR/present_compare.json, logs in $OUT_DIR
#
# Usage:
#   bash scripts/check_stage4_present.sh [--out-dir DIR] [--engine-png PATH]
#        [--vulkan-png PATH] [--no-build] [--reuse-engine]
#        [--diagnostic-only] [--gate-only]
#
#   --out-dir DIR       reports/screenshot/logs directory (default build/recon/agent_round315)
#   --engine-png PATH   engine screenshot output/input (default $OUT_DIR/present_engine_4k.png)
#   --vulkan-png PATH   true Vulkan present oracle (default build/recon/journals/pairfinal.rdc_4k.png)
#   --no-build          do not run `cargo build -p nfs4`; use the existing target/debug binary
#   --reuse-engine      reuse an existing ENGINE_PNG instead of launching the engine
#   --diagnostic-only   if the target gate is not PASS, still record a non-gating comparison
#   --gate-only         only run the numeric target gate precheck; never build/run/read images
#   -h, --help          show this help
#
# Environment:
#   PYTHON (default python), STAGE4_PRESENT_BASH (optional bash for the Python gate call),
#   STAGE4_GAME_DIR is not needed (the YAML `game:` is used as written).
#
# Exit codes:
#   0  comparison completed (eligible only if JSON stage4_report_eligible=true)
#   1  build/engine/wrapper failure
#   2  usage error or missing Vulkan present oracle
#   3  refused: numeric target gate is not PASS (and --diagnostic-only not given)
#   other: exit code propagated from tools/memory_recon/stage4_present_compare.py
#          (2 input error, 4 dimension mismatch, 5 unsafe Vulkan input class)
#
# NOTE: every number produced here is final report / regression evidence only.
# Do not use it to pick parameters, shaders or defaults; memory data wins.
set -euo pipefail
cd "$(dirname "$0")/.."

usage() {
  awk 'NR > 1 && /^#/ { sub(/^# ?/, ""); print; next } NR > 1 { exit }' "$0"
}

OUT_DIR="build/recon/agent_round315"
ENGINE_PNG=""
VULKAN_PNG="build/recon/journals/pairfinal.rdc_4k.png"
DIAG=0
NO_BUILD=0
REUSE_ENGINE=0
GATE_ONLY=0
PY="${PYTHON:-python}"
CONFIG="configs/state_bridge_grid.yaml"
GAME_FROM_YAML=""

while [ "$#" -gt 0 ]; do
  case "$1" in
    --out-dir)
      [ "$#" -ge 2 ] || { echo "--out-dir needs a path" >&2; exit 2; }
      OUT_DIR="$2"; shift 2 ;;
    --out-dir=*) OUT_DIR="${1#--out-dir=}"; shift ;;
    --engine-png)
      [ "$#" -ge 2 ] || { echo "--engine-png needs a path" >&2; exit 2; }
      ENGINE_PNG="$2"; shift 2 ;;
    --engine-png=*) ENGINE_PNG="${1#--engine-png=}"; shift ;;
    --vulkan-png)
      [ "$#" -ge 2 ] || { echo "--vulkan-png needs a path" >&2; exit 2; }
      VULKAN_PNG="$2"; shift 2 ;;
    --vulkan-png=*) VULKAN_PNG="${1#--vulkan-png=}"; shift ;;
    --diagnostic-only) DIAG=1; shift ;;
    --no-build) NO_BUILD=1; shift ;;
    --reuse-engine) REUSE_ENGINE=1; shift ;;
    --gate-only) GATE_ONLY=1; shift ;;
    -h|--help) usage; exit 0 ;;
    *) echo "unknown argument: $1" >&2; usage >&2; exit 2 ;;
  esac
done

[ -n "$ENGINE_PNG" ] || ENGINE_PNG="$OUT_DIR/present_engine_4k.png"
GATE_PRE_LOG="$OUT_DIR/present_gate_target_precheck.log"
ENGINE_LOG="$OUT_DIR/present_engine.log"
CMP_JSON="$OUT_DIR/present_compare.json"
CMP_LOG="$OUT_DIR/present_compare.log"
BUILD_LOG="$OUT_DIR/present_build.log"

mkdir -p "$OUT_DIR"
mkdir -p "$(dirname "$ENGINE_PNG")"

# ---- 1) numeric data target gate precheck (no image is touched) ----
set +e
bash scripts/check_stage4_dense.sh --mode target >"$GATE_PRE_LOG" 2>&1
gate_rc=$?
set -e
gate_pass=0
if [ "$gate_rc" -eq 0 ] && grep -q "stage4 dense numeric gate: PASS" "$GATE_PRE_LOG"; then
  gate_pass=1
fi
echo "stage4 present: numeric target gate precheck=$([ "$gate_pass" = 1 ] && echo PASS || echo NOT_PASS) (rc=$gate_rc, log=$GATE_PRE_LOG)"

if [ "$GATE_ONLY" = 1 ]; then
  if [ "$gate_pass" = 1 ]; then
    echo "stage4 present: --gate-only: target gate PASS (nothing else run)"
    exit 0
  fi
  echo "stage4 present: --gate-only: target gate is not PASS" >&2
  tail -n 8 "$GATE_PRE_LOG" >&2 || true
  exit 3
fi

if [ "$gate_pass" != 1 ] && [ "$DIAG" != 1 ]; then
  echo "REFUSED stage4 present compare: numeric target gate is not PASS; no engine run and no image read." >&2
  echo "Finish the memory-data gate first, or pass --diagnostic-only for a clearly non-gating record." >&2
  tail -n 8 "$GATE_PRE_LOG" >&2 || true
  exit 3
fi

# ---- 2) present oracle must exist; replay/live PNGs are not accepted ----
if [ ! -f "$VULKAN_PNG" ]; then
  echo "FAIL stage4 present compare: missing Vulkan present oracle: $VULKAN_PNG" >&2
  echo "Expected the RenderDoc present PNG saved from pairfinal.rdc (frame1455, PresentedImage 15521)." >&2
  echo "pairfinal.replay.png (memory_replay product) and gstatecheck*.mfs.live.png are NOT present oracles." >&2
  exit 2
fi

# ---- 3) independent engine screenshot (only if not reusing an existing one) ----
if [ "$REUSE_ENGINE" = 1 ]; then
  if [ ! -s "$ENGINE_PNG" ]; then
    echo "FAIL stage4 present compare: --reuse-engine but engine PNG is missing/empty: $ENGINE_PNG" >&2
    exit 2
  fi
  echo "stage4 present: reusing existing engine screenshot: $ENGINE_PNG"
else
  if [ "$NO_BUILD" != 1 ] && command -v cargo >/dev/null 2>&1; then
    if ! cargo build -p nfs4 >"$BUILD_LOG" 2>&1; then
      echo "FAIL stage4 present compare: cargo build -p nfs4 failed (log: $BUILD_LOG)" >&2
      tail -n 30 "$BUILD_LOG" >&2 || true
      exit 1
    fi
  fi
  BIN="target/debug/nfs4"
  [ -x "$BIN.exe" ] && BIN="$BIN.exe"
  if [ ! -x "$BIN" ]; then
    echo "FAIL stage4 present compare: engine binary not available: $BIN" >&2
    exit 1
  fi

  # Read the game path from the YAML only for an early, explicit error message.
  GAME_FROM_YAML=$(sed -nE 's/^[[:space:]]*game:[[:space:]]*"?([^"#]+)"?[[:space:]]*$/\1/p' "$CONFIG" | head -n 1)
  if [ -n "$GAME_FROM_YAML" ] && [ ! -d "$GAME_FROM_YAML" ]; then
    echo "FAIL stage4 present compare: game data directory from $CONFIG not present: $GAME_FROM_YAML" >&2
    exit 1
  fi

  # Clear ALL NFS4_* debug switches so stray journal overlay/plan/mask env vars
  # from earlier shells cannot leak into the engine run.  Preserve only the
  # macOS Vulkan-loader path override, matching check_stage4_rvx.sh.
  SAVED_VULKAN_LIB="${NFS4_VULKAN_LIB:-}"
  for v in $(compgen -v NFS4_ || true); do unset "$v"; done
  export NFS4_RETAIL_DEPTH=1
  if [ -n "$SAVED_VULKAN_LIB" ]; then export NFS4_VULKAN_LIB="$SAVED_VULKAN_LIB"; fi

  {
    echo "# stage4 present engine screenshot (independent engine; no journal overlay/plan env)"
    echo "# utc=$(date -u +%Y-%m-%dT%H:%M:%SZ)"
    echo "# config=$CONFIG width=3840 height=2160 frames=2"
    echo "# cleared all NFS4_* environment variables; explicitly exported NFS4_RETAIL_DEPTH=1"
    if [ -n "$SAVED_VULKAN_LIB" ]; then
      echo "# preserved NFS4_VULKAN_LIB (macOS Vulkan loader override; unused on Windows)"
    fi
    echo "# command: $BIN --config $CONFIG --width 3840 --height 2160 --frames 2 --screenshot $ENGINE_PNG"
  } >"$ENGINE_LOG"
  set +e
  "$BIN" --config "$CONFIG" --width 3840 --height 2160 --frames 2 --screenshot "$ENGINE_PNG" >>"$ENGINE_LOG" 2>&1
  engine_rc=$?
  set -e
  if [ "$engine_rc" -ne 0 ]; then
    echo "FAIL stage4 present compare: engine exited $engine_rc (log: $ENGINE_LOG)" >&2
    tail -n 20 "$ENGINE_LOG" >&2 || true
    exit 1
  fi
  if [ ! -s "$ENGINE_PNG" ]; then
    echo "FAIL stage4 present compare: engine produced no screenshot at $ENGINE_PNG (log: $ENGINE_LOG)" >&2
    exit 1
  fi
fi

# ---- 4) numeric comparison tool (it re-checks the target gate itself) ----
CMP_ARGS=(tools/memory_recon/stage4_present_compare.py "$ENGINE_PNG" "$VULKAN_PNG" --json "$CMP_JSON")
if [ "$DIAG" = 1 ]; then
  CMP_ARGS+=(--diagnostic-only)
fi
set +e
"$PY" "${CMP_ARGS[@]}" 2>&1 | tee "$CMP_LOG"
cmp_rc=${PIPESTATUS[0]}
set -e
if [ "$cmp_rc" -ne 0 ]; then
  echo "FAIL stage4 present compare tool: exit $cmp_rc (log: $CMP_LOG)" >&2
  exit "$cmp_rc"
fi
echo "stage4 present compare complete: engine=$ENGINE_PNG vulkan=$VULKAN_PNG json=$CMP_JSON log=$CMP_LOG"
echo "Reminder: these pixel numbers are final report/regression evidence only; never tune parameters from them."
