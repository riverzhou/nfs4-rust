#!/usr/bin/env bash
# Regenerate the playable-demo walkthrough screenshots in docs/images/demo/.
#
# Usage: scripts/demo_walkthrough.sh [/path/to/NFS4] [binary]
#   NFS4_BIN may also point at the nfs4 executable to use.
#
# Every run is an automated demo run (--frames/--screenshot), so the demo
# advances on a fixed 1/60 s step per presented frame and the frame-indexed
# script is reproducible on any machine.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
GAME="${1:-E:/NFS4}"
if [[ -n "${2:-}" ]]; then
    BIN="$2"
elif [[ -n "${NFS4_BIN:-}" ]]; then
    BIN="$NFS4_BIN"
elif [[ -x "$ROOT/target/debug/nfs4.exe" ]]; then
    BIN="$ROOT/target/debug/nfs4.exe"
else
    BIN="$ROOT/target/debug/nfs4"
fi
OUT="$ROOT/docs/images/demo"
LOG="$ROOT/build/tmp/demoshots"

if [[ ! -x "$BIN" ]]; then
    echo "nfs4 binary not found: $BIN (build with: cargo build -p nfs4)" >&2
    exit 2
fi
mkdir -p "$OUT" "$LOG"
# Config discovery and asset-relative paths are documented from the repo root.
cd "$ROOT"

# A step is "name|script|frames". Frames are presented-frame counts at 1/60 s.
NAV="70:enter,80:enter,90:enter,100:enter"
SETUP="70:enter,80:enter,90:enter"
RACE="$NAV,110:right,120:enter,130:down,140:enter,150:right,160:enter,170:down,180:down,190:right,200:down,210:enter"

shot() {
    local name="$1" script="$2" frames="$3"
    # shellcheck disable=SC2086
    "$BIN" --game "$GAME" --demo --demo-script "$script" --frames "$frames" \
        --screenshot "$OUT/$name.png" >"$LOG/$name.log" 2>&1
    echo "demo walkthrough: $name.png ($frames frames)"
}

shot 01_title "" 120
shot 02_main "70:enter" 90
shot 03_race_type "70:enter,80:enter" 100
shot 04_setup "$SETUP" 110
shot 05_car_select "$NAV" 130
shot 06_track_select "$NAV,120:enter,130:down,140:enter" 160
shot 07_countdown "$RACE" 560
shot 08_racing "$RACE,680:+w" 840
shot 09_paused "$RACE,680:+w,800:esc" 850
shot 10_results "$RACE,680:+w,950:finish" 1000

# The run doubles as a flow smoke check: the menu chain, GO and the results
# transition all have to appear in the logs (the screenshots alone would not
# catch a silent wrong-screen state).
assert_log() {
    local name="$1" needle="$2"
    if ! grep -qF -- "$needle" "$LOG/$name.log"; then
        echo "demo walkthrough: missing '$needle' in $name.log" >&2
        exit 1
    fi
}
assert_log 01_title "frontend: screen title"
assert_log 03_race_type "frontend: main -> race_type"
assert_log 04_setup "frontend: race_type -> setup"
assert_log 05_car_select "frontend: setup -> car_select"
assert_log 06_track_select "frontend: setup -> track_select"
assert_log 07_countdown "frontend: race MCF1 / GERMANY laps 2 difficulty Hard"
assert_log 08_racing "race start"
assert_log 09_paused "frontend: racing -> paused"
assert_log 10_results "frontend: race finished -> results"
assert_log 10_results 'demo: script `finish` ends the race (diagnostic)'

echo "demo walkthrough: wrote $(ls "$OUT"/*.png | wc -l) PNGs under docs/images/demo/"
