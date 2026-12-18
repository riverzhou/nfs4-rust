#!/usr/bin/env bash
# Stage 3 baseline: engine-rendered countdown frame (4K) vs the Vulkan frame
# captured at the memory-dump frame (pairfinal.rdc present, 4K PNG).
#
# Gate remains scripts/check_memory_replay.sh (memory replay, 0-diff).
# This script only reports the *engine path* gap; it is not yet a gate.
set -euo pipefail
cd "$(dirname "$0")/.."

OUT="${1:-build/tmp/stage3_countdown_engine_4k.png}"
GOLD="build/recon/journals/pairfinal.rdc_4k.png"
BIN="target/debug/nfs4"
[ -x "$BIN.exe" ] && BIN="$BIN.exe"
if [ ! -x "$BIN" ]; then
  cargo build -p nfs4 >/dev/null
  [ -x "$BIN.exe" ] && BIN="$BIN.exe"
fi

# Memory-derived start-light HUD textures from the stage-1 journal extraction
# (gitignored; never copied into the repo). The lamp quads/UVs/HUD-fit offset
# are hard-coded from NFS4MEMJ draws 7394..7403 in the engine.
JTEX="build/recon/extracted/pairfinal_phase1/journal/textures"
if [ -f "$JTEX/slot_0219_256x256.png" ]; then
  export NFS4_START_LIGHT_ATLAS="$JTEX/slot_0219_256x256.png"
fi
if [ -f "$JTEX/slot_0021_32x32.png" ]; then
  export NFS4_START_LIGHT_GLOW="$JTEX/slot_0021_32x32.png"
fi
# NOTE: the journal sky panoramas (draws 94/95, HDC0/HDC1) are implemented
# behind NFS4_JOURNAL_SKY / NFS4_JOURNAL_SKY_TEX but left OFF: with the
# engine's current sky pass state they render darker than the retail frame
# (memory data says the draws exist; the remaining difference is THRASH
# state/blend semantics, not geometry). See STAGE3_COUNTDOWN round 149.

"$BIN" --config configs/state_bridge_grid.yaml --width 3840 --height 2160 --frames 2 \
  --screenshot "$OUT" >/dev/null 2>&1

if [ ! -f "$GOLD" ]; then
  echo "SKIP stage-3 gold: missing $GOLD (gitignored forensic artifact)"
  exit 0
fi

python - "$OUT" "$GOLD" <<'PY'
import sys
import numpy as np
from PIL import Image
a = np.asarray(Image.open(sys.argv[1]).convert("RGB")).astype(float)
b = np.asarray(Image.open(sys.argv[2]).convert("RGB")).astype(float)
if a.shape != b.shape:
    print(f"FAIL size mismatch {a.shape} vs {b.shape}")
    raise SystemExit(1)
mae = float(np.abs(a - b).mean())
print(f"stage3 engine countdown vs pairfinal dump-frame Vulkan present: MAE={mae:.3f} (baseline, not a pass gate)")
PY
echo "memory oracle gate (must stay 0-diff): scripts/check_memory_replay.sh"
