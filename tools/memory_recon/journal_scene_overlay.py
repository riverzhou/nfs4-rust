#!/usr/bin/env python3
"""Export selected journal scene draws (texture slots) as an NFS4SKYPLAN1 plan.

Only draws <6989 (3D scene, before HUD) whose state matches the common opaque
scene state (depth 1 / zwrite 1 / blend 2 / fog 1 density255 / preset 0 /
address 0 / gamma 0x3f7b9dcf / cull 0) are written, so the engine can replay
them as overlays with draw_journal_trf's state. Format is intentionally the
same as sky_plan.txt (parse via the sky-plan parser).

    python tools/memory_recon/journal_scene_overlay.py <journal_dir> \
        [--slots 158,180,...] [--out FILE]
"""
import argparse
import json
import struct
from pathlib import Path

WANT = {"2": 0, "4": 1, "10": 2, "13": 0, "14": 255, "21": 1,
        "104": 0, "106": 1, "7": 1, "46": 1065065935}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("journal_dir", type=Path)
    ap.add_argument("--slots", default=None,
                    help="comma-separated texture slots; omit for ALL common-state scene draws")
    ap.add_argument("--out", type=Path)
    a = ap.parse_args()
    d = a.journal_dir
    slots = None if not a.slots else {int(x) for x in a.slots.split(",") if x.strip()}
    D = json.loads((d / "drawlist.json").read_text(encoding="utf-8"))
    mf = {t["slot"]: t for t in json.loads((d / "manifest.json").read_text(encoding="utf-8"))["textures"]["files"]}
    b = (d / "stream.bin").read_bytes()
    ver, frame, w, h, nd = struct.unpack_from("<IQIII", b, 8)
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

    sel = []
    for r in D["draws"][:6989]:
        if (slots is None or r["texture"] in slots) and r["indices"] > 0:
            st = D["states"][r["state_id"]]
            if all(st.get(k) == v for k, v in WANT.items()):
                sel.append(r)
    tex = sorted({r["texture"] for r in sel})
    out = [f"NFS4SKYPLAN1 {len(sel)} {len(tex)}"]
    for s in tex:
        t = mf[s]
        out.append(f"tex {s} {t['width']} {t['height']} {t['png']}")
    for r in sel:
        vs, idx = rows[r["draw"]]
        st = D["states"][r["state_id"]]
        out.append("draw %d %d %d %d %d %d %d %d" % (
            r["draw"], r["texture"], len(vs), len(idx),
            1 if st.get("21") else 0, int(st.get("14", 255)),
            int(st.get("13", 0)), int(st.get("104", 0))))
        for v in vs:
            col = struct.unpack("<I", struct.pack("<f", v[4]))[0]
            spec = struct.unpack("<I", struct.pack("<f", v[5]))[0]
            out.append("%.9g %.9g %.9g %.9g %d %d %.9g %.9g" % (v[0], v[1], v[2], v[3], col, spec, v[6], v[7]))
        out.append(" ".join(str(i) for i in idx))
    p = a.out or (d / "scene_overlay.txt")
    p.write_text("\n".join(out) + "\n", encoding="utf-8")
    print(f"scene overlay: {len(sel)} draws, {len(tex)} textures -> {p}")


if __name__ == "__main__":
    main()
