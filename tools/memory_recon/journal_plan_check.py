#!/usr/bin/env python3
"""Round-trip invariant check for journal sky_plan.txt / scene_overlay.txt.

For every exported draw: vertex count, index count, every f32 vertex field
(x,y,z,rhw,u,v) after parsing the text plan must be bit-identical to the
float32 in stream.bin, the u32 colour must match, and all indices must match.
Also checks that sky_plan covers draws 0..99 and scene_overlay covers exactly
the <6989 common-state draw set from drawlist.json.
"""
import argparse
import json
import struct
from pathlib import Path

WANT = {"2": 0, "4": 1, "10": 2, "13": 0, "14": 255, "21": 1,
        "104": 0, "106": 1, "7": 1, "46": 1065065935}


def f32_from_text(s):
    return struct.unpack("<f", struct.pack("<f", float(s)))[0]


def load_stream(path):
    b = path.read_bytes()
    ver, frame, w, h, nd = struct.unpack_from("<IQIII", b, 8)
    assert b[:8] == b"NFS4JSTR" and nd == 7404 and w == 3840 and h == 2160
    off = 32
    rows = []
    for _ in range(nd):
        nv, ni = struct.unpack_from("<II", b, off); off += 8
        off += 16
        vs = [struct.unpack_from("<8f", b, off + 32 * i) for i in range(nv)]
        off += 32 * nv
        idx = struct.unpack_from("<%dI" % ni, b, off) if ni else ()
        off += 4 * ni
        rows.append((vs, idx))
    assert off == len(b)
    return rows


def check_plan(path, stream, dl):
    lines = path.read_text(encoding="utf-8").splitlines()
    hp = lines[0].split()
    assert hp[0] == "NFS4SKYPLAN1" and len(hp) == 3, lines[0]
    ndraw, ntex = int(hp[1]), int(hp[2])
    pos = 1
    tex = set()
    for _ in range(ntex):
        q = lines[pos].split(); pos += 1
        assert q[0] == "tex" and len(q) == 5
        slot = int(q[1]); w, h = int(q[2]), int(q[3])
        assert (path.parent / q[4]).exists(), q[4]
        assert slot not in tex
        tex.add(slot)
    draws = []
    for _ in range(ndraw):
        q = lines[pos].split(); pos += 1
        assert q[0] == "draw" and len(q) == 9, q
        di = int(q[1]); slot = int(q[2]); nv, ni = int(q[3]), int(q[4])
        fog, density, addr, preset = map(int, q[5:9])
        assert slot < 0 or slot in tex
        assert fog in (0, 1) and addr in (0, 1) and preset in (0, 1)
        rec = dl["draws"][di]
        st = dl["states"][rec["state_id"]]
        assert slot == (-1 if rec["texture"] is None else rec["texture"]), (di, "texture slot")
        assert fog == int(bool(st.get("21", 0))), (di, "fog")
        assert density == int(st.get("14", 255)), (di, "density")
        assert addr == int(st.get("13", 0)), (di, "address")
        assert preset == int(st.get("104", 0)), (di, "preset")
        svs, sidx = stream[di]
        assert (nv, ni) == (len(svs), len(sidx)), (di, nv, ni)
        for k in range(nv):
            q = lines[pos].split(); pos += 1
            assert len(q) == 8, (di, k, q)
            x, y, z, rhw = (f32_from_text(v) for v in q[:4])
            col = int(q[4]); spec = int(q[5]); u, v = f32_from_text(q[6]), f32_from_text(q[7])
            sx, sy, sz, srhw, scol, _, su, sv = svs[k]
            assert spec == struct.unpack("<I", struct.pack("<f", svs[k][5]))[0], (di, k, "specular")
            assert struct.pack("<f", x) == struct.pack("<f", sx), (di, k, "x")
            assert struct.pack("<f", y) == struct.pack("<f", sy), (di, k, "y")
            assert struct.pack("<f", z) == struct.pack("<f", sz), (di, k, "z")
            assert struct.pack("<f", rhw) == struct.pack("<f", srhw), (di, k, "rhw")
            assert struct.pack("<f", u) == struct.pack("<f", su), (di, k, "u")
            assert struct.pack("<f", v) == struct.pack("<f", sv), (di, k, "v")
            assert col == struct.unpack("<I", struct.pack("<f", scol))[0], (di, k, "color")
        idx = tuple(int(x) for x in lines[pos].split()); pos += 1
        assert idx == tuple(sidx), (di, "indices")
        draws.append((di, slot))
    assert pos == len(lines), (pos, len(lines))
    return draws



def check_hud_plan(path, stream):
    lines = path.read_text(encoding="utf-8").splitlines()
    hp = lines[0].split()
    assert hp[0] == "NFS4EVENTPLAN1" and len(hp) == 2, lines[0]
    nops = int(hp[1]); pos = 1; di = 6989; ndraw = 0
    got_state = []; got_tex = []
    for _ in range(nops):
        q = lines[pos].split(); pos += 1
        if q[0] == "s":
            assert len(q) == 4
            got_state.append(tuple(int(x) for x in q[1:4]))
            continue
        if q[0] == "t":
            assert len(q) == 2
            got_tex.append(int(q[1]))
            continue
        assert q[0] == "d" and len(q) == 3, q
        nv, ni = int(q[1]), int(q[2])
        svs, sidx = stream[di]
        assert (nv, ni) == (len(svs), len(sidx)), (di, nv, ni)
        for k in range(nv):
            v = lines[pos].split(); pos += 1
            assert len(v) == 8
            x, y, z, rhw = (f32_from_text(t) for t in v[:4])
            col = int(v[4]); spec = int(v[5]); u, vv = f32_from_text(v[6]), f32_from_text(v[7])
            sx, sy, sz, srhw, scol, _, su, sv = svs[k]
            assert spec == struct.unpack("<I", struct.pack("<f", svs[k][5]))[0], (di, k, "specular")
            assert struct.pack("<f", x) == struct.pack("<f", sx), (di, k, "x")
            assert struct.pack("<f", y) == struct.pack("<f", sy), (di, k, "y")
            assert struct.pack("<f", z) == struct.pack("<f", sz), (di, k, "z")
            assert struct.pack("<f", rhw) == struct.pack("<f", srhw), (di, k, "rhw")
            assert struct.pack("<f", u) == struct.pack("<f", su), (di, k, "u")
            assert struct.pack("<f", vv) == struct.pack("<f", sv), (di, k, "v")
            assert col == struct.unpack("<I", struct.pack("<f", scol))[0], (di, k, "color")
        idx = tuple(int(x) for x in lines[pos].split()); pos += 1
        assert idx == tuple(sidx), (di, "indices")
        di += 1; ndraw += 1
    assert pos == len(lines) and ndraw == 405 and di == 7394, (pos, len(lines), ndraw, di)
    ev = json.loads((path.parent / "events.json").read_text(encoding="utf-8"))[8043:8640]
    want_state = [(e["key"], e.get("state_kind", 0), e["bits"]) for e in ev if e["kind"] == "SetState"]
    want_tex = [-1 if e.get("texture") is None else e["texture"] for e in ev if e["kind"] == "SetTexture"]
    assert got_state == want_state, "HUD SetState op sequence != events.json"
    assert got_tex == want_tex, "HUD SetTexture op sequence != events.json"
    return ndraw, len(got_state), len(got_tex)

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("journal_dir", type=Path)
    a = ap.parse_args()
    d = a.journal_dir
    stream = load_stream(d / "stream.bin")
    dl = json.loads((d / "drawlist.json").read_text(encoding="utf-8"))
    sky = check_plan(d / "sky_plan.txt", stream, dl)
    assert [di for di, _ in sky] == list(range(100)), "sky plan must be draws 0..99 in order"
    sc = check_plan(d / "scene_overlay.txt", stream, dl)
    want = [r["draw"] for r in dl["draws"][:6989]
            if r["texture"] is not None and r["indices"] > 0 and
            all(dl["states"][r["state_id"]].get(k) == v for k, v in WANT.items())]
    assert [di for di, _ in sc] == want, "scene_overlay draw set != common-state set"
    hud, hs, ht = check_hud_plan(d / "hud_plan.txt", stream)
    print(f"plan check: sky draws={len(sky)} scene_overlay draws={len(sc)} hud draws={hud} "
          f"({hs} SetState + {ht} SetTexture ops == events.json) "
          "all vertex f32/color/specular/index values bit-exact; slot/state flags match drawlist")


if __name__ == "__main__":
    main()
