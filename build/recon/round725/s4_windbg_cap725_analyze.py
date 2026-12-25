#!/usr/bin/env python3
"""R725 numeric analysis for one tick run (A=451 or B=640)."""
import hashlib
import json
import struct
import sys
from pathlib import Path

TICK = int(sys.argv[1]) if len(sys.argv) > 1 else 451
OUT = Path(r"D:/GitHub/nfs4/build/recon/round725")
RUN = OUT / ("run%d" % TICK)
WIN = RUN / "windbg" / "win"
AN = RUN / "analysis"
rdc_path = AN / ("r725_t%d_rdc_vb_full.bin" % TICK)
rdc = rdc_path.read_bytes()
sha = lambda b: hashlib.sha256(b).hexdigest()


def f32bits(x):
    return struct.unpack("<f", struct.pack("<I", x))[0]


def u32(b, o):
    return struct.unpack_from("<I", b, o)[0]


def lattice(b, S):
    uv = [struct.unpack_from("<2f", b, (93 + i) * 40 + 32) for i in range(312)]
    n = sum(abs(u - round(u)) < 1e-6 and abs(v - S - round(v - S)) < 1e-6 for u, v in uv)
    return n, uv


hits = [p.name for p in sorted(WIN.glob("wf_*_primary.bin"))
        if p.stat().st_size == len(rdc) and sha(p.read_bytes()) == sha(rdc)]
print("rdc vb", len(rdc), sha(rdc))
print("byte-exact primary hits", hits)
sp = "bpt%d" % TICK
gl = (WIN / ("%s_globals_853A80.bin" % sp)).read_bytes()
cp = (WIN / ("%s_cloud_params_7C8580.bin" % sp)).read_bytes()
tick = u32(gl, 0xDC)
start = u32(gl, 0xE4)
started = u32(gl, 0xD8)
sv = u32(cp, 0x28)
S = f32bits(sv)
n, uv = lattice(rdc, S)
print("state tick", tick, "start", start, "started", started, "scroll_v", hex(sv), "lattice", n)
vmin = min(struct.unpack_from("<I", rdc, (93 + i) * 40 + 36)[0] for i in range(312))
print("min v bits", hex(vmin), "equal scroll?", vmin == sv)

camkind = None
cpath = WIN / ("%s_camera_raw_190.bin" % sp)
if cpath.exists() and cpath.stat().st_size == 0x190:
    cb = cpath.read_bytes()
    camkind = u32(cb, 0)
    campos = struct.unpack_from("<3f", cb, 20)
    rp = WIN / ("%s_racer0_raw_ad4.bin" % sp)
    racerpos = struct.unpack_from("<3f", rp.read_bytes(), 8) if rp.exists() else None
    print("camera kind", camkind, "pos", campos, "racer0", racerpos,
          "dist", (sum((a - b) ** 2 for a, b in zip(campos, racerpos)) ** 0.5) if racerpos else None)

# draw range (R725 tick451's cloud draw has 306 indices instead of 312;
# tick640 has 312).  Derive it from the saved slice if present.
draw_n = 312
slpath = AN / ("r725_t%d_rdc_vb_drawslice.bin" % TICK)
if slpath.exists():
    draw_n = slpath.stat().st_size // 40
elif (AN / ("r725_t%d_rdc_p208_vb_action.bin" % TICK)).exists():
    draw_n = (AN / ("r725_t%d_rdc_p208_vb_action.bin" % TICK)).stat().st_size // 40
# colour match against this run's cloud grid uvcolor
uvb = None
gpath = WIN / ("%s_cloud_grid_uvcolor_7C9354.bin" % sp)
if gpath.exists():
    uvb = gpath.read_bytes()
col = 0
ncell = 0
cells = set()
if uvb is not None and len(uvb) == 2028:
    for i, (u, v) in enumerate(uv[:draw_n]):
        if abs(u - round(u)) < 1e-6 and abs(v - S - round(v - S)) < 1e-6:
            ncell += 1
            k = round(u) * 13 + round(v - S)
            cells.add(k)
            if 0 <= k < 169 and u32(uvb, k * 12 + 8) == u32(rdc, (93 + i) * 40 + 16):
                col += 1

vmin_draw = min(struct.unpack_from("<I", rdc, (93 + i) * 40 + 36)[0] for i in range(draw_n)) if draw_n else None
print("min v bits within draw range", hex(vmin_draw) if vmin_draw is not None else None,
      "equal scroll?", vmin_draw == sv)

# lattice with a few other states, if any exist
res = []
for p in sorted(WIN.glob("bpt*_globals_853A80.bin")):
    pref = p.name[:-len("_globals_853A80.bin")]
    g = p.read_bytes()
    t = u32(g, 0xDC)
    c = (WIN / (pref + "_cloud_params_7C8580.bin")).read_bytes()
    res.append((lattice(rdc, f32bits(u32(c, 0x28)))[0], pref, t))

resout = {
    "tick": TICK,
    "rdc_vb": str(rdc_path), "rdc_vb_bytes": len(rdc), "rdc_vb_sha256": sha(rdc),
    "byte_exact_primary": hits,
    "state_tick_file": tick, "state_start_tick": start, "state_started_flag": started,
    "state_scroll_v_bits": "0x%08x" % sv, "state_scroll_v_f32": S,
    "min_v_bits": "0x%08x" % vmin, "min_v_equals_scroll": vmin == sv,
    "min_v_bits_within_draw": ("0x%08x" % vmin_draw) if vmin_draw is not None else None,
    "min_v_equals_scroll_within_draw": vmin_draw == sv,
    "lattice_with_state_scroll": n, "draw_num_indices": draw_n,
    "color_match": [col, ncell], "color_cells": len(cells),
    "camera_kind": camkind,
    "other_states": res,
    "ok_same_frame": bool(hits) and n >= 0.75 * draw_n and col == ncell,
}
(AN / ("r725_analysis_tick%d.json" % TICK)).write_text(json.dumps(resout, indent=1), encoding="utf-8")
print(json.dumps(resout, indent=1))
