#!/usr/bin/env python3
"""Fold a stage-1 NFS4MEMJ extraction into a per-draw memory timeline.

Reads <journal_dir>/{stream.bin,events.json,baseline.json} and writes
`drawlist.json`: one row per DrawMesh with texture slot, tint, vertex/index
counts, screen bbox, z range and a state-table id for the full SetState
snapshot at that point. State snapshots are deduplicated into `states`.

This is phase-1 memory parsing (not rendering): it lets draw-level alignment
say *which* draw/state is wrong instead of comparing whole screenshots.

    python tools/memory_recon/journal_drawlist.py <journal_dir> [--out FILE]
"""
import argparse
import hashlib
import json
import struct
from pathlib import Path


def load_stream(d):
    b = (d / "stream.bin").read_bytes()
    assert b[:8] == b"NFS4JSTR"
    ver, frame, w, h, ndraw = struct.unpack_from("<IQIII", b, 8)
    off = 32
    rows = []
    for _ in range(ndraw):
        nv, ni = struct.unpack_from("<II", b, off)
        off += 8
        tint = struct.unpack_from("<4f", b, off)
        off += 16
        vs = [struct.unpack_from("<8f", b, off + 32 * i) for i in range(nv)]
        off += 32 * nv
        idx = struct.unpack_from("<%dI" % ni, b, off) if ni else ()
        off += 4 * ni
        xs = [v[0] for v in vs]
        ys = [v[1] for v in vs]
        zs = [v[2] for v in vs]
        rows.append({
            "vertices": nv, "indices": ni, "tint": [round(t, 6) for t in tint],
            "bbox": [round(min(xs), 1), round(min(ys), 1), round(max(xs), 1), round(max(ys), 1)] if nv else None,
            "z": [round(min(zs), 6), round(max(zs), 6)] if nv else None,
            "rhw": [round(min(v[3] for v in vs), 6), round(max(v[3] for v in vs), 6)] if nv else None,
        })
    assert off == len(b), (off, len(b))
    return w, h, frame, rows


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("journal_dir", type=Path)
    ap.add_argument("--out", type=Path)
    a = ap.parse_args()
    d = a.journal_dir
    w, h, frame, rows = load_stream(d)

    baseline = json.loads((d / "baseline.json").read_text(encoding="utf-8"))
    # baseline states string values -> plain ints where possible
    state = {}
    for s in baseline.get("states", []):
        v = s["bits"]
        state[s["key"]] = int(v, 0) if isinstance(v, str) else v
    ev = json.loads((d / "events.json").read_text(encoding="utf-8"))
    states = {}
    state_ids = {}

    def state_id():
        key = json.dumps(state, sort_keys=True)
        if key not in state_ids:
            sid = str(len(states))
            state_ids[key] = sid
            states[sid] = dict(sorted(state.items()))
        return state_ids[key]

    draws = []
    tex = None
    di = 0
    for i, e in enumerate(ev):
        k = e["kind"]
        if k == "SetState":
            state[e["key"]] = e.get("bits")
        elif k == "SetTexture":
            tex = e.get("texture")
        elif k == "DrawMesh":
            r = rows[di]
            r.update({"draw": di, "event": i, "texture": tex, "state_id": state_id()})
            draws.append(r)
            di += 1
    assert di == len(rows)

    by_tex = {}
    for r in draws:
        by_tex[str(r["texture"])] = by_tex.get(str(r["texture"]), 0) + 1
    sizes = {}
    for r in draws:
        sizes[str(r["vertices"]) + "/" + str(r["indices"])] = sizes.get(str(r["vertices"]) + "/" + str(r["indices"]), 0) + 1
    out = {
        "format": "NFS4JDRW1",
        "frame": frame, "width": w, "height": h,
        "draws_total": len(draws),
        "state_tables": len(states),
        "textures_used": [int(x) if x != "None" else None for x in by_tex],
        "draws_by_texture": by_tex,
        "sizes_by_draw": sizes,
        "draws": draws,
        "states": states,
    }
    out_path = a.out or (d / "drawlist.json")
    out_path.write_text(json.dumps(out, separators=(",", ":")) + "\n", encoding="utf-8")
    print(f"drawlist: {len(draws)} draws, {len(states)} state tables, {len(by_tex)} textures -> {out_path}")
    # top textures in draw count order, compact
    top = sorted(((int(k), v) for k, v in by_tex.items() if k != "None"), key=lambda kv: -kv[1])[:12]
    print("top textures:", top)


if __name__ == "__main__":
    main()
