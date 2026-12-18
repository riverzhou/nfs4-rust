#!/usr/bin/env python3
"""Audit one engine RVX batch by texture name (un-clipped NFS4RVXD1 TSV).

For the stage-4 WEL4 depth diagnosis this reports triangle counts, screen and
world bounding boxes, and z ranges without reading any image. Input is the
NFS4_RVX_DUMP TSV produced by the engine, where each vertex has
x,y,z,world_x,world_y,world_z.
"""
from __future__ import annotations

import argparse
import json
from pathlib import Path


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("rvx", type=Path)
    ap.add_argument("--name", action="append", default=["WEL4"])
    ap.add_argument("--batch", type=int, action="append", default=[])
    ap.add_argument("--out", type=Path)
    a = ap.parse_args()
    wanted = set(a.name)
    batch_filter = set(a.batch)

    groups = {n: {"triangles": 0, "batches": set(), "texture_ids": set()} for n in wanted}
    bounds = {n: {"sx": [], "sy": [], "sz": [], "wx": [], "wy": [], "wz": []} for n in wanted}
    batch_groups: dict[tuple[str, int], dict] = {}
    batch_bounds: dict[tuple[str, int], dict] = {}
    for line in a.rvx.read_text(encoding="utf-8").splitlines():
        if not line or line.startswith("#"):
            continue
        p = line.split("\t")
        name = p[2]
        if name not in wanted:
            continue
        if batch_filter and int(p[0]) not in batch_filter:
            continue
        g = groups[name]
        g["triangles"] += 1
        g["batches"].add(int(p[0]))
        g["texture_ids"].add(p[1])
        bk = (name, int(p[0]))
        bg = batch_groups.setdefault(bk, {"triangles": 0})
        bb = batch_bounds.setdefault(
            bk, {"sx": [], "sy": [], "sz": [], "wx": [], "wy": [], "wz": []}
        )
        bg["triangles"] += 1
        # Fixed 18 float columns; an optional trailing original-triangle
        # source index may follow when NFS4_CLIPPED_RVX_SOURCE is set.
        vals = list(map(float, p[7:25]))
        # 18 floats = three vertices of x,y,z,world_x,world_y,world_z.
        for k in range(3):
            v = vals[6 * k : 6 * k + 6]
            bounds[name]["sx"].append(v[0])
            bounds[name]["sy"].append(v[1])
            bounds[name]["sz"].append(v[2])
            bounds[name]["wx"].append(v[3])
            bounds[name]["wy"].append(v[4])
            bounds[name]["wz"].append(v[5])
            bb["sx"].append(v[0])
            bb["sy"].append(v[1])
            bb["sz"].append(v[2])
            bb["wx"].append(v[3])
            bb["wy"].append(v[4])
            bb["wz"].append(v[5])

    report = {"tool": "tools/memory_recon/rvx_batch_audit.py", "input": a.rvx.as_posix(), "names": {}}
    for name in sorted(wanted):
        g = groups[name]
        b = bounds[name]
        report["names"][name] = {
            "triangles": g["triangles"],
            "batches": sorted(g["batches"]),
            "texture_ids": sorted(g["texture_ids"]),
            "screen_x": [min(b["sx"]), max(b["sx"])] if g["triangles"] else None,
            "screen_y": [min(b["sy"]), max(b["sy"])] if g["triangles"] else None,
            "screen_z": [round(min(b["sz"]), 6), round(max(b["sz"]), 6)] if g["triangles"] else None,
            "world_x": [min(b["wx"]), max(b["wx"])] if g["triangles"] else None,
            "world_y": [min(b["wy"]), max(b["wy"])] if g["triangles"] else None,
            "world_z": [min(b["wz"]), max(b["wz"])] if g["triangles"] else None,
            "per_batch": [
                {
                    "batch": batch,
                    "triangles": batch_groups[(n, batch)]["triangles"],
                    "screen_z": [
                        round(min(batch_bounds[(n, batch)]["sz"]), 6),
                        round(max(batch_bounds[(n, batch)]["sz"]), 6),
                    ],
                    "world_y": [
                        min(batch_bounds[(n, batch)]["wy"]),
                        max(batch_bounds[(n, batch)]["wy"]),
                    ],
                }
                for n in [name]
                for batch in sorted(g["batches"])
            ],
        }
    text = json.dumps(report, indent=2) + "\n"
    if a.out:
        a.out.parent.mkdir(parents=True, exist_ok=True)
        a.out.write_text(text, encoding="utf-8", newline="\n")
    else:
        print(text, end="")
    for name, r in report["names"].items():
        print(
            f"{name}: tris={r['triangles']} screen_z={r['screen_z']} "
            f"world_y={r['world_y']} batches={r['batches']}"
        )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
