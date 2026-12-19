#!/usr/bin/env python3
"""Compare journal/engine top-hit rhw directly (stage-4 depth-neutral metric).

Inputs:
  * journal directory (NFS4JSTR stream + events)
  * clipped RVX TSV dumped with NFS4_CLIPPED_RVX_RHW=1 (3 trailing rhw floats;
    an optional leading source-index column is tolerated)

Both sources are sampled on a grid over the 3840x2160 viewport. NDC z is
screen-space linear in the rasterizer, so the top journal triangle must be
matched by its *screen-linear* z (the same value rvx_compare.sample now
returns after the round-58 interpolation fix), and rhw is interpolated with
the same screen barycentric weights. journal_cover.bary()'s perspective-
correct z (r[3]) must NOT be compared against the screen-linear top z.

The engine uses a Vulkan near=0.1/far=8000 depth mapping while journal z obeys
z = 1 - 0.8*rhw (fit over 22,356 scene vertices). Raw z comparisons therefore
mix geometry and depth-scale differences. This tool compares 1/w (rhw), which
is independent of the near/far affine remap, and also reports the retail-mapped
z difference = 0.8 * |rhw difference|.

No image is read.
"""
from __future__ import annotations

import argparse
import json
from collections import defaultdict
from pathlib import Path

import journal_cover as jc
import rvx_compare as rc


def screen_linear_rhw(rhw3, r) -> float:
    """Interpolate three vertex rhw values with screen-space barycentric weights."""
    return r[0] * rhw3[0] + r[1] * rhw3[1] + r[2] * rhw3[2]


def journal_top_rhw(draws, draw: int, x: float, y: float, jz: float, z_tol: float):
    """Return rhw of the draw triangle whose screen-linear z is the top z."""
    vs, idx, _ = draws[draw]
    for k in range(0, len(idx), 3):
        tri = idx[k : k + 3]
        if max(tri) >= len(vs):
            continue
        r = jc.bary(vs, tri, x, y)
        if r is None:
            continue
        zlin = r[0] * vs[tri[0]][2] + r[1] * vs[tri[1]][2] + r[2] * vs[tri[2]][2]
        if abs(zlin - jz) < z_tol:
            return screen_linear_rhw(
                (vs[tri[0]][3], vs[tri[1]][3], vs[tri[2]][3]), r
            )
    return None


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
    unmatched: list[dict[str, float | int | str]] = []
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
            both += 1
            # rvx_compare.sample returns (screen-linear z, tag, texture).
            jz, jd, _ = min(jh, key=lambda t: t[0])
            _, eline, ename = min(eh, key=lambda t: t[0])
            jrhw = journal_top_rhw(draws, jd, x, y, jz, z_tol=2e-6)
            if jrhw is None:
                unmatched.append(
                    {
                        "x": round(x, 2),
                        "y": round(y, 2),
                        "reason": "journal_top_z_not_found",
                        "journal_draw": jd,
                        "journal_top_z": round(jz, 6),
                    }
                )
                continue
            dep = next(t for t in et if t[3] == eline)
            r = jc.bary(dep[2], (0, 1, 2), x, y)
            if r is None:
                unmatched.append(
                    {
                        "x": round(x, 2),
                        "y": round(y, 2),
                        "reason": "engine_bary_missing",
                        "engine_line": eline,
                    }
                )
                continue
            erhw = screen_linear_rhw(rhw[eline], r)
            d = abs(jrhw - erhw)
            diffs.append(d)
            zret_diffs.append(0.8 * d)
            by_name[ename].append(d)

    def group(name_map):
        return [
            {
                "name": n,
                "count": len(v),
                "mean_abs_diff": round(sum(v) / len(v), 6),
                "max_abs_diff": round(max(v), 6),
            }
            for n, v in sorted(name_map.items(), key=lambda kv: (-len(kv[1]), kv[0]))
        ]

    report = {
        "tool": "tools/memory_recon/rvx_rhw_compare.py",
        "rvx": a.rvx.as_posix(),
        "band": [a.band_top, a.band_bottom],
        "both": both,
        "matched": len(diffs),
        "rhw_abs_diff": {
            "count": len(diffs),
            "mean": round(sum(diffs) / len(diffs), 6) if diffs else None,
            "max": round(max(diffs), 6) if diffs else None,
        },
        "z_retail_mapped_abs_diff": {
            "count": len(zret_diffs),
            "mean": round(sum(zret_diffs) / len(zret_diffs), 6) if zret_diffs else None,
            "max": round(max(zret_diffs), 6) if zret_diffs else None,
        },
        "by_engine_texture": group(by_name),
        "unmatched": unmatched[:20],
    }
    text = json.dumps(report, indent=2, ensure_ascii=False) + "\n"
    if a.out:
        a.out.parent.mkdir(parents=True, exist_ok=True)
        a.out.write_text(text, encoding="utf-8", newline="\n")
        print(f"rvx_rhw_compare: wrote {a.out}")
    else:
        print(text, end="")
    print(
        f"rvx_rhw_compare: both={both} matched={len(diffs)} "
        f"rhw mean={report['rhw_abs_diff']['mean']} max={report['rhw_abs_diff']['max']} "
        f"zret mean={report['z_retail_mapped_abs_diff']['mean']} "
        f"max={report['z_retail_mapped_abs_diff']['max']}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
