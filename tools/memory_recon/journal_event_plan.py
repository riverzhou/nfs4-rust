#!/usr/bin/env python3
"""Export a journal event/geometry range as an NFS4EVENTPLAN1 text plan.

Used for the HUD tail of NFS4MEMJ frame 1455 (events 8043..8639 = draws
6989..7393, before SetHudFitArea/BeginOverlayHud). Ops recorded in order:
  s <key> <kind> <bits>        SetState
  t <slot|-1>                  SetTexture
  d <nv> <ni>                  DrawMesh followed by nv vertex lines + idx line
Geometry is the journal's full Rvx (x y z rhw color u v) from stream.bin.
"""
import argparse
import json
import struct
from pathlib import Path


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("journal_dir", type=Path)
    ap.add_argument("--start", type=int, default=8043)
    ap.add_argument("--end", type=int, default=8640)
    ap.add_argument("--out", type=Path)
    a = ap.parse_args()
    d = a.journal_dir
    E = json.loads((d / "events.json").read_text(encoding="utf-8"))
    b = (d / "stream.bin").read_bytes()
    ver, frame, w, h, nd = struct.unpack_from("<IQIII", b, 8)
    off = 32
    rows = []
    for _ in range(nd):
        nv, ni = struct.unpack_from("<II", b, off)
        off += 8
        off += 16
        vs = [struct.unpack_from("<8f", b, off + 32 * i) for i in range(nv)]
        off += 32 * nv
        idx = struct.unpack_from("<%dI" % ni, b, off) if ni else ()
        off += 4 * ni
        rows.append((vs, idx))
    assert off == len(b)
    draw = 0
    ops = []
    nops = 0
    for e in E[: a.start]:
        if e["kind"] == "DrawMesh":
            draw += 1
    for e in E[a.start:a.end]:
        k = e["kind"]
        if k == "SetState":
            ops.append("s %d %d %d" % (e["key"], e.get("state_kind", 0), e["bits"]))
            nops += 1
        elif k == "SetTexture":
            t = e.get("texture")
            ops.append("t %d" % (-1 if t is None else t))
            nops += 1
        elif k == "DrawMesh":
            vs, idx = rows[draw]
            assert len(vs) == e["vertices"] and len(idx) == e["indices"], (draw, e)
            ops.append("d %d %d" % (len(vs), len(idx)))
            nops += 1
            for v in vs:
                col = struct.unpack("<I", struct.pack("<f", v[4]))[0]
                spec = struct.unpack("<I", struct.pack("<f", v[5]))[0]
                ops.append("%.9g %.9g %.9g %.9g %d %d %.9g %.9g" % (v[0], v[1], v[2], v[3], col, spec, v[6], v[7]))
            ops.append(" ".join(str(i) for i in idx))
            draw += 1
        elif k == "SetClearColor":
            pass  # no ClearWindow in this range; no effect on draws
    out = a.out or (d / "hud_plan.txt")
    out.write_text("NFS4EVENTPLAN1 %d\n" % nops + "\n".join(ops) + "\n", encoding="utf-8")
    print(f"hud plan: {nops} ops, {len(ops)} lines -> {out}")


if __name__ == "__main__":
    main()
