#!/usr/bin/env python3
"""Grid geometry comparison: retail NFS4JSTR triangles vs engine clipped RVX.

This is a stage-4 *numeric* reconciliation aid, not an image metric. It samples
an evenly spaced grid over the 3840x2160 viewport and compares:
  1. whether any triangle covers each sample point;
  2. the closest-depth triangle (journal z / engine clipped RVX z);
  3. the texture/name attached to that triangle in each source.

Inputs are stage-1 journal stream + NFS4_RVX_DUMP/NFS4_CLIPPED_RVX_DUMP TSV.
No image is read.
"""
from __future__ import annotations

import argparse
import json
import math
from collections import Counter
from pathlib import Path

import journal_cover as jc


def tri_bbox(vs: list[tuple[float, ...]]) -> tuple[float, float, float, float]:
    xs = [v[0] for v in vs]
    ys = [v[1] for v in vs]
    return min(xs), max(xs), min(ys), max(ys)


def build_journal_tris(journal_dir: Path):
    w, h, draws, meta = jc.load_journal(journal_dir)
    tris = []
    for m in meta:
        vs, idx, _ = draws[m["draw"]]
        for k in range(0, len(idx), 3):
            inds = idx[k : k + 3]
            if max(inds) >= len(vs):
                continue
            vv = [vs[i] for i in inds]
            bbox = tri_bbox(vv)
            # Skip degenerate/empty bboxes early; bary() also checks den.
            if bbox[0] > bbox[1] or bbox[2] > bbox[3]:
                continue
            tris.append((bbox, (0, 1, 2), vv, m["draw"], m["texture"]))
    return w, h, tris


def build_engine_tris(path: Path):
    _, raw = jc.load_rvx(str(path))
    tris = []
    for i, t in enumerate(raw):
        vv = [(p[0], p[1], p[2], 1.0) for p in t["tri"]]
        bbox = tri_bbox(vv)
        tris.append((bbox, (0, 1, 2), vv, i + 2, t["name"] or t["texture"]))
    return tris


def sample(tris, x: float, y: float):
    hits = []
    for bbox, idx, vv, tag, tex in tris:
        if not (bbox[0] <= x <= bbox[1] and bbox[2] <= y <= bbox[3]):
            continue
        r = jc.bary(vv, idx, x, y)
        if r is not None:
            hits.append((r[3], tag, tex))
    return hits


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument(
        "--journal-dir",
        type=Path,
        default=Path("build/recon/extracted/pairfinal_phase1/journal"),
    )
    ap.add_argument(
        "--rvx", type=Path, default=Path("build/recon/rvx_clipped_round13.tsv")
    )
    ap.add_argument("--cols", type=int, default=24)
    ap.add_argument("--rows", type=int, default=14)
    ap.add_argument("--out", type=Path)
    a = ap.parse_args()

    jw, jh, jtris = build_journal_tris(a.journal_dir)
    etris = build_engine_tris(a.rvx)
    total = a.cols * a.rows
    counts = Counter()
    j_top = Counter()
    e_top = Counter()
    zdiffs = []
    samples = []
    for row in range(a.rows):
        y = (row + 0.5) * jh / a.rows
        for col in range(a.cols):
            x = (col + 0.5) * jw / a.cols
            jhits = sample(jtris, x, y)
            ehits = sample(etris, x, y)
            has_j, has_e = bool(jhits), bool(ehits)
            if has_j and has_e:
                counts["both"] += 1
                jz, jtag, jtex = min(jhits, key=lambda t: t[0])
                ez, etag, etex = min(ehits, key=lambda t: t[0])
                j_top[str(jtex)] += 1
                e_top[str(etag)] += 1
                zdiffs.append(abs(jz - ez))
                samples.append(
                    {
                        "x": round(x, 2), "y": round(y, 2),
                        "journal_draw": jtag, "journal_texture": jtex,
                        "journal_top_z": round(jz, 6),
                        "engine_line": etag, "engine_texture": etex,
                        "engine_top_z": round(ez, 6),
                    }
                )
            elif has_j:
                counts["journal_only"] += 1
            elif has_e:
                counts["engine_only"] += 1
            else:
                counts["neither"] += 1

    report = {
        "schema": 1,
        "tool": "tools/memory_recon/rvx_compare.py",
        "note": "geometry coverage/topmost-z grid, no image pixels",
        "grid": {"cols": a.cols, "rows": a.rows, "points": total},
        "journal": {"width": jw, "height": jh, "triangles": len(jtris)},
        "engine": {"rvx": a.rvx.as_posix(), "triangles": len(etris)},
        "counts": dict(counts),
        "coverage_agreement": round((counts["both"] + counts["neither"]) / total, 6),
        "both_z_abs_diff": {
            "count": len(zdiffs),
            "mean": round(sum(zdiffs) / len(zdiffs), 6) if zdiffs else None,
            "max": round(max(zdiffs), 6) if zdiffs else None,
        },
        "top_journal_textures": j_top.most_common(20),
        "top_engine_textures": e_top.most_common(20),
        "both_samples": samples[:20],
    }
    text = json.dumps(report, indent=2, ensure_ascii=False) + "\n"
    if a.out:
        a.out.parent.mkdir(parents=True, exist_ok=True)
        a.out.write_text(text, encoding="utf-8", newline="\n")
        print(f"rvx_compare: wrote {a.out}")
    else:
        print(text, end="")
    print(
        f"rvx_compare: points={total} both={counts['both']} journal_only={counts['journal_only']} "
        f"engine_only={counts['engine_only']} neither={counts['neither']} "
        f"coverage_agreement={report['coverage_agreement']}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
