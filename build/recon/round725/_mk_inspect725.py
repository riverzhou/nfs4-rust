# -*- coding: utf-8 -*-
"""Generate per-tick qrenderdoc inspect scripts + analyze script for R725."""
import sys
from pathlib import Path

tick = int(sys.argv[1]) if len(sys.argv) > 1 else 451
base = Path("build/recon/round724/s4_windbg_cap724_rdc_inspect.py").read_text(encoding="utf-8")

s = base
s = s.replace('OUT = r"D:\\GitHub\\nfs4\\build\\recon\\round724"',
              'OUT = r"D:\\GitHub\\nfs4\\build\\recon\\round725\\run%d\\analysis"' % tick)
s = s.replace('CAP = r"D:\\GitHub\\nfs4\\build\\recon\\round724\\capture\\same_run.rdc"',
              'CAP = r"D:\\GitHub\\nfs4\\build\\recon\\round725\\run%d\\capture\\same_run.rdc"' % tick)
s = s.replace('LOG = os.path.join(OUT, "r724_rdc_inspect.log")',
              'LOG = os.path.join(OUT, "r725_t%d_rdc_inspect.log")' % tick)
s = s.replace('os.path.join(OUT, f"r724_rdc_p208_vb_{label}.bin")',
              'os.path.join(OUT, f"r725_t%d_rdc_p208_vb_{label}.bin")' % tick)
s = s.replace('os.path.join(OUT, "r724_rdc_vb_full.bin")',
              'os.path.join(OUT, "r725_t%d_rdc_vb_full.bin")' % tick)
s = s.replace('os.path.join(OUT, "r724_rdc_present_%s.png" % str(t.resourceId).replace("::", "_"))',
              'os.path.join(OUT, "r725_t%d_present_%%s.png" %% str(t.resourceId).replace("::", "_"))' % tick)
out = Path("build/recon/round725/s4_windbg_cap725_rdc_inspect_t%d.py" % tick)
out.write_text(s, encoding="utf-8")
print("written", out)

analyze = '''#!/usr/bin/env python3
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
    "lattice_with_state_scroll": n, "camera_kind": camkind,
    "other_states": res,
    "ok_same_frame": bool(hits) and n >= 250,
}
(AN / ("r725_analysis_tick%d.json" % TICK)).write_text(json.dumps(resout, indent=1), encoding="utf-8")
print(json.dumps(resout, indent=1))
'''
Path("build/recon/round725/s4_windbg_cap725_analyze.py").write_text(analyze, encoding="utf-8")
print("written analyze")
