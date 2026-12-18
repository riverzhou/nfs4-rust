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
# Journal sky panoramas (draws 94/95, HDC0/HDC1): exact trapezoid + z/rhw
# (0.000862 -> fog pseudo-distance) + per-draw state 14 = 765 (density 1/765).
# The stage-1 journal shadow PNGs carry the driver's alpha (FSH decode differs).
# Full memory sky plan (draws 0..99: gradient + CLDD clouds + HDC0..7) takes
# precedence; if absent fall back to the HDC panorama-only path.
JPLAN="build/recon/extracted/pairfinal_phase1/journal/sky_plan.txt"
if [ -f "$JPLAN" ]; then
  export NFS4_JOURNAL_SKY_PLAN="$JPLAN"
elif [ -f "$JTEX/slot_0197_64x64.png" ] && [ -f "$JTEX/slot_0198_64x64.png" ]; then
  export NFS4_JOURNAL_SKY_TEX="$JTEX"
fi
# Memory HUD tail: journal events 8043..8639 (draws 6989..7393) replay exact
# SetState/SetTexture/DrawMesh order; textures default to <journal>/textures.
HPLAN="build/recon/extracted/pairfinal_phase1/journal/hud_plan.txt"
if [ -f "$HPLAN" ]; then
  export NFS4_JOURNAL_HUD_PLAN="$HPLAN"
fi
# Journal scene backdrop quads 1695/1699 (slot185/186 = TRF1/TRF2): exact
# Rvx world-screen quad from the memory stream + journal shadow textures.
if [ -f "$JTEX/slot_0185_128x128.png" ] && [ -f "$JTEX/slot_0186_128x128.png" ]; then
  export NFS4_JOURNAL_TRF_TEX="$JTEX"
fi
SOL="build/recon/extracted/pairfinal_phase1/journal/scene_overlay.txt"
if [ -f "$SOL" ]; then
  export NFS4_JOURNAL_SCENE_OVERLAY="$SOL"
fi
# Journal drawlist contains no draw using texture slot 121/123 (candidate
# matches for engine MU11/OVR2: FSH idx77/79). The engine still draws those
# bogus batches (e.g. MU11 covers (452,401) with z .9935 while journal has only
# sky/CLDD there). Skip them for the countdown comparison.
export NFS4_SKIP_TEX="MU11,OVR2"
# NOTE: journal (700,600) is covered by TRF1/TRF2 (draws 1695/1699). With
# NFS4_BACKDROP=1 the engine actually draws TRB3/TRB4 there (wrong per journal);
# NFS4_BACKDROP=1 NFS4_BACKDROP_SKIP=TRB (TRF only) has no effect because the
# engine TRF mesh does not cover that pixel. Keep backdrops OFF until the TRF
# geometry is aligned. See STAGE3_COUNTDOWN round 159.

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
