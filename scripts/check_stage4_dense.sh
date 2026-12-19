#!/usr/bin/env bash
# Stage-4 DENSE numeric gate wrapper (240x136 grid, interior_scene view).
# Reads only memory-derived numeric JSON (no reference image, screenshot, MAE
# or SSIM). The gate itself is tools/memory_recon/stage4_dense_gate.py.
#
#   --mode target      Scene-only legacy-batch numeric target (Round-316 PASS, pair_bad 0);
#                      NOT a full-frame/sky/HUD/actual-draw-set gate -- see Round317
#                      NFS4_FULL_RVX_DUMP audit: sky/HUD and 206 TRB legacy-only gaps remain.
#   --mode regression  Round-316 tightened scene-only anti-regression baseline (PASS)
#
# If the dense audit JSON is missing, or when --run is given, this wrapper runs
# `python tools/memory_recon/rvx_dense_audit.py` with its normal default inputs
# and default output path (build/recon/dense_audit_results.json; or --json PATH
# forwarded as --out-json). It never edits the engine or relocates default
# paths. Logs and the machine-readable gate report go to build/recon/agent_round313/.
#
# Usage:
#   scripts/check_stage4_dense.sh [--mode target|regression] [--json PATH]
#                                 [--run] [--out-dir DIR] [--require]
#                                 [--verify-inputs]
#
#   --json PATH       dense audit JSON (default build/recon/dense_audit_results.json).
#                     With --run, the fresh audit is written to this path.
#   --mode MODE       target (default) or regression.
#   --run             re-run rvx_dense_audit.py before gating, even if JSON exists.
#   --out-dir DIR     directory for logs/reports (default build/recon/agent_round313).
#   --require         missing JSON is an error (exit 2) instead of SKIP (exit 0).
#   --verify-inputs   require recorded rvx/world sha256 to match current files (exit 2 if not).
#
# Environment:
#   STAGE4_DENSE_OUT_DIR, STAGE4_DENSE_JSON, STAGE4_DENSE_MODE, PYTHON (default: python)
#
# Exit codes:
#   0  PASS, or SKIP because the generated audit JSON is missing and --require was not given
#   1  numeric gate FAIL (target or regression thresholds/integrity), or audit run failed
#   2  usage error / missing required input / malformed JSON / provenance mismatch
#
# Outputs (gitignored, default build/recon/agent_round313/):
#   stage4_dense_gate_<mode>.log, stage4_dense_gate_<mode>.json,
#   stage4_dense_audit.log (only with --run)
set -euo pipefail
cd "$(dirname "$0")/.."

usage() {
  awk 'NR > 1 && /^#/ { sub(/^# ?/, ""); print; next } NR > 1 { exit }' "$0"
}

OUT_DIR="${STAGE4_DENSE_OUT_DIR:-build/recon/agent_round313}"
JSON_PATH="${STAGE4_DENSE_JSON:-build/recon/dense_audit_results.json}"
MODE="${STAGE4_DENSE_MODE:-target}"
PY="${PYTHON:-python}"
RUN=0
REQUIRE=0
VERIFY=0

while [ "$#" -gt 0 ]; do
  case "$1" in
    --json)
      [ "$#" -ge 2 ] || { echo "--json needs a path" >&2; exit 2; }
      JSON_PATH="$2"
      shift 2
      ;;
    --json=*) JSON_PATH="${1#--json=}"; shift ;;
    --mode)
      [ "$#" -ge 2 ] || { echo "--mode needs target|regression" >&2; exit 2; }
      MODE="$2"
      shift 2
      ;;
    --mode=*) MODE="${1#--mode=}"; shift ;;
    --run) RUN=1; shift ;;
    --out-dir)
      [ "$#" -ge 2 ] || { echo "--out-dir needs a path" >&2; exit 2; }
      OUT_DIR="$2"
      shift 2
      ;;
    --out-dir=*) OUT_DIR="${1#--out-dir=}"; shift ;;
    --require|--require-json) REQUIRE=1; shift ;;
    --verify-inputs) VERIFY=1; shift ;;
    -h|--help) usage; exit 0 ;;
    *) echo "unknown argument: $1" >&2; usage >&2; exit 2 ;;
  esac
done

case "$MODE" in
  target|regression) ;;
  *)
    echo "invalid --mode: $MODE (expected target|regression)" >&2
    exit 2
    ;;
esac

mkdir -p "$OUT_DIR"

AUDIT_LOG="$OUT_DIR/stage4_dense_audit.log"
GATE_LOG="$OUT_DIR/stage4_dense_gate_${MODE}.log"
GATE_JSON="$OUT_DIR/stage4_dense_gate_${MODE}.json"

if [ "$RUN" = "1" ]; then
  echo "stage4 dense: running python tools/memory_recon/rvx_dense_audit.py (default inputs; out-json=$JSON_PATH)"
  set +e
  "$PY" tools/memory_recon/rvx_dense_audit.py --out-json "$JSON_PATH" >"$AUDIT_LOG" 2>&1
  audit_rc=$?
  set -e
  if [ "$audit_rc" -ne 0 ]; then
    echo "FAIL stage4 dense numeric gate: dense audit exited $audit_rc (log: $AUDIT_LOG)" >&2
    tail -n 30 "$AUDIT_LOG" >&2 || true
    exit 1
  fi
  if [ ! -s "$JSON_PATH" ]; then
    echo "FAIL stage4 dense numeric gate: dense audit produced no JSON at $JSON_PATH (log: $AUDIT_LOG)" >&2
    exit 1
  fi
fi

if [ ! -f "$JSON_PATH" ]; then
  if [ "$REQUIRE" = "1" ]; then
    echo "FAIL stage4 dense numeric gate: missing dense audit JSON: $JSON_PATH (run with --run to regenerate it via python tools/memory_recon/rvx_dense_audit.py)" >&2
    exit 2
  fi
  echo "SKIP stage4 dense numeric gate: dense audit JSON not found: $JSON_PATH (use --run to regenerate via rvx_dense_audit.py, --json PATH, or generate it with: python tools/memory_recon/rvx_dense_audit.py)"
  exit 0
fi

git_head="unknown"
if command -v git >/dev/null 2>&1; then
  git_head="$(git rev-parse HEAD 2>/dev/null || echo unknown)"
fi
echo "stage4 dense: mode=$MODE json=$JSON_PATH git_head=$git_head"

gate_args=(--json "$JSON_PATH" --mode "$MODE" --out "$GATE_JSON")
if [ "$VERIFY" = "1" ]; then
  gate_args+=(--verify-inputs)
fi

set +e
"$PY" tools/memory_recon/stage4_dense_gate.py "${gate_args[@]}" 2>&1 | tee "$GATE_LOG"
gate_rc=${PIPESTATUS[0]}
set -e

if [ "$gate_rc" -eq 0 ]; then
  echo "stage4 dense numeric gate: PASS (mode=$MODE; report=$GATE_JSON log=$GATE_LOG)"
  exit 0
fi
if [ "$gate_rc" -eq 1 ]; then
  echo "FAIL stage4 dense numeric gate: mode=$MODE numeric assertions failed (report=$GATE_JSON log=$GATE_LOG)" >&2
  exit 1
fi
echo "ERROR stage4 dense numeric gate: input/schema error (gate exit $gate_rc; log=$GATE_LOG)" >&2
exit "$gate_rc"
