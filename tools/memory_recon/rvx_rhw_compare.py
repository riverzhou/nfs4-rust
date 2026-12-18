#!/usr/bin/env python3
"""Compare journal/engine top-hit rhw directly (stage-4 depth-neutral metric).

Inputs:
  * journal directory (NFS4JSTR stream + events)
  * clipped RVX TSV dumped with NFS4_CLIPPED_RVX_RHW=1 (3 trailing rhw floats;
    an optional leading source-index column is tolerated)

The engine uses a Vulkan near=0.1/far=8000 depth mapping while journal z obeys
z = 1 - 0.8*rhw (fit over 22,356 scene vertices). Raw z comparisons therefore
mix geometry and depth-scale differences. This tool compares 1/w (rhw), which
is independent of the near/far affine remap, and also reports the retail-mapped
z difference = 0.8 * |rhw difference|.
"""
from __future__ import annotations

import argparse
import json
from collections import defaultdict
from pathlib import Path

import journal_cover as jc
import rvx_compare as rc


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument(
        "--journal-dir",
        type=Path,
        default=Path("build/recon/extracted/pairfinal_phase1/journal"),
    )
    ap.add_argument("--rvx", type=Path, required=True)
    ap.add_argument("--band-top", type=int, default=120)
    ap.add_argument("--band-bottom", type=int, default=2040)
    ap.add_argument("--cols", type=int, default=24)
    ap.add_argument("--rows", type=int, default=14)
    ap.add_argument("--out", type=Path)
    a = ap.parse_args()

    w, h, draws, meta = jc.load_journal(a.journal_dir)
    _, _, jt = rc.build_journal_tris(a.journal_dir)
    et = rc.build_engine_tris(a.rvx)
    rhw: dict[int, list[float]] = {}
    for i, line in enumerate(a.rvx.read_text(encoding="utf-8").splitlines()):
        if not line or line.startswith("#"):
            continue
        p = line.split("\t")
        extra = len(p) - 25  # 7 header + 18 vertex fields
        if extra == 3:
            vals = p[25:28]
        elif extra >= 4:
            vals = p[-3:]  # optional source index before rhw
        else:
            raise SystemExit(f"line {i + 1}: expected trailing rhw columns, got {extra}")
        rhw[i + 1] = list(map(float, vals))

    scene = [t for t in jt if 100 <= t[3] < 6989]
    diffs: list[float] = []
    zret_diffs: list[float] = []
    by_name: dict[str, list[float]] = defaultdict(list)
    both = 0
    for row in range(a.rows):
        y = (row + 0.5) * h / a.rows
        if not (a.band_top <= y < a.band_bottom):
            continue
        for col in range(a.cols):
            x = (col + 0.5) * w / a.cols
            jh = rc.sample(scene, x, y)
            eh = rc.sample(et, x, y)
            if not (jh and eh):
                continue
            jz, jd, _ = min(jh, key=lambda t: t[0])
            _, eline, ename = min(eh, key=lambda t: t[0])
            vs, idx, _ = draws[jd]
            jrhw = None
            for k in range(0, len(idx), 3):
                tri = idx[k : k + 3]
                r = jc.bary(vs, tri, x, y)
                if r and abs(r[3] - jz) < 1e-6:
                    jrhw = sum(r[t] * vs[tri[t]][3] for t in range(3))
                    break
            if jrhw is None:
                continue
            dep = next(t for t in et if t[3] == eline)
            r = jc.bary(dep[2], (0, 1, 2), x, y)
            if r is None:
                continue
            erhw = sum(r[t] * rhw[eline][t] for t in range(3))
            d = abs(jrhw - erhw)
            diffs.append(d)
            zret_diffs.append(0.8 * d)
            by_name[ename].append(d)
            both += 1

    def group(name_map):
        return [
            {
                "name": n,
                "count": len(v),
                "mean_abs_diff": round(sum(v) / len(v), 6),
                "max_abs_diff": round(max(v), 6),
            }
            for n, v in sorted(name_map.items(), key=lambda kv: -len(kv[1]))
        ]

    report = {
        "tool": "tools/memory_recon/rvx_rhw_compare.py",
        "rvx": a.rvx.as_posix(),
        "band": [a.band_top, a.band_bottom],
        "both": both,
        "rhw_abs_diff": {
            "mean": round(sum(diffs) / len(diffs), 6) if diffs else None,
            "max": round(max(diffs), 6) if diffs else None,
        },
        "z_retail_mapped_abs_diff": {
            "mean": round(sum(zret_diffs) / len(zret_diffs), 6) if zret_diffs else None,
            "max": round(max(zret_diffs), 6) if zret_diffs else None,
        },
        "by_engine_texture": group(by_name),
    }
    text = json.dumps(report, indent=2, ensure_ascii=False) + "\n"
    if a.out:
        a.out.parent.mkdir(parents=True, exist_ok=True)
        a.out.write_text(text, encoding="utf-8", newline="\n")
        print(f"rvx_rhw_compare: wrote {a.out}")
    else:
        print(text, end="")
    print(
        f"rvx_rhw_compare: both={both} rhw mean={report['rhw_abs_diff']['mean']} "
        f"max={report['rhw_abs_diff']['max']} zret mean={report['z_retail_mapped_abs_diff']['mean']} "
        f"max={report['z_retail_mapped_abs_diff']['max']}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
