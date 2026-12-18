#!/usr/bin/env python3
"""Export NFS4MEMJ frame-1455 sky draws 0..99 as a compact text plan.

The sky layer in the retail frame is drawn before the first scene texture
(draw 100). It uses only textures None/205/197..204 and a handful of SetState
differences, all recorded in journal/drawlist.json. This tool writes:

    NFS4SKYPLAN1 <ndraw> <ntex>
    tex <slot> <width> <height> <png-relative-to-journal_dir>
    ... per texture
    draw <index> <texture-slots or -1> <nv> <ni> <fog_mode> <density> <address> <preset>
    <x> <y> <z> <rhw> <rgba> <u> <v>   (nv lines, rgba decimal)
    <indices ...>
    ... per draw

Engine reads it only when NFS4_JOURNAL_SKY_PLAN points at the file; this is a
stage-3 memory-aligned verification path (no game data in the repo).
"""
import argparse
import json
import struct
from pathlib import Path


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("journal_dir", type=Path)
    ap.add_argument("--count", type=int, default=100)
    ap.add_argument("--out", type=Path)
    a = ap.parse_args()
    d = a.journal_dir
    D = json.loads((d / "drawlist.json").read_text(encoding="utf-8"))
    mf = {t["slot"]: t for t in json.loads((d / "manifest.json").read_text(encoding="utf-8"))["textures"]["files"]}

    b = (d / "stream.bin").read_bytes()
    ver, frame, w, h, nd = struct.unpack_from("<IQIII", b, 8)
    off = 32
    rows = []
    for _ in range(nd):
        nv, ni = struct.unpack_from("<II", b, off)
        off += 8
        tint = struct.unpack_from("<4f", b, off)
        off += 16
        vs = [struct.unpack_from("<8f", b, off + 32 * i) for i in range(nv)]
        off += 32 * nv
        idx = struct.unpack_from("<%dI" % ni, b, off) if ni else ()
        off += 4 * ni
        rows.append((vs, idx, tint))
    assert off == len(b)

    draws = D["draws"][: a.count]
    slots = sorted({r["texture"] for r in draws if r["texture"] is not None})
    out = [f"NFS4SKYPLAN1 {len(draws)} {len(slots)}"]
    for s in slots:
        t = mf[s]
        out.append(f"tex {s} {t['width']} {t['height']} {t['png']}")
    for r in draws:
        di = r["draw"]
        vs, idx, tint = rows[di]
        st = D["states"][r["state_id"]]
        fog = int(st.get("21", 0)) != 0
        dens = int(st.get("14", 255))
        addr = int(st.get("13", 0))
        preset = int(st.get("104", 0))
        out.append(
            "draw %d %s %d %d %d %d %d %d"
            % (di, -1 if r["texture"] is None else r["texture"], len(vs), len(idx),
               1 if fog else 0, dens, addr, preset)
        )
        for v in vs:
            # x y z rhw color(decimal) u v
            col = struct.unpack("<I", struct.pack("<f", v[4]))[0]
            spec = struct.unpack("<I", struct.pack("<f", v[5]))[0]
            out.append("%.9g %.9g %.9g %.9g %d %d %.9g %.9g" % (v[0], v[1], v[2], v[3], col, spec, v[6], v[7]))
        out.append(" ".join(str(i) for i in idx))
    out_path = a.out or (d / "sky_plan.txt")
    out_path.write_text("\n".join(out) + "\n", encoding="utf-8")
    print(f"sky plan: {len(draws)} draws, {len(slots)} textures -> {out_path}")


if __name__ == "__main__":
    main()
