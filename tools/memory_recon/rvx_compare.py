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
from collections import Counter, defaultdict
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
            # Depth (z_ndc) is screen-space linear in the rasterizer; both
            # journal vertices (z = 1-0.8*rhw) and engine vertices follow that.
            # Do not perspective-correct z with vertex rhw as if it were a
            # texture/color attribute: use the barycentric weights on z.
            z_linear = r[0] * vv[idx[0]][2] + r[1] * vv[idx[1]][2] + r[2] * vv[idx[2]][2]
            hits.append((z_linear, tag, tex))
    return hits


def draw_class(draw: int) -> str:
    if draw < 100:
        return "sky"
    if draw < 6989:
        return "scene"
    return "hud"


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
    ap.add_argument("--band-top", type=int, default=120)
    ap.add_argument("--band-bottom", type=int, default=2040)
    ap.add_argument(
        "--probe",
        action="append",
        default=[],
        help="extra x,y viewport probe; records all journal scene and engine hits sorted by z",
    )
    ap.add_argument("--out", type=Path)
    a = ap.parse_args()

    jw, jh, jtris = build_journal_tris(a.journal_dir)
    etris = build_engine_tris(a.rvx)
    total = a.cols * a.rows
    counts = Counter()
    j_top = Counter()
    e_top = Counter()
    scene_counts = Counter()
    scene_top = Counter()
    scene_engine_top = Counter()
    scene_engine_only_top = Counter()
    interior_counts = Counter()
    interior_zdiffs = []
    interior_total = 0
    row_zdiffs = defaultdict(list)
    row_counts = [Counter() for _ in range(a.rows)]
    interior_both_samples = []
    interior_pairs = Counter()
    interior_engine_only_top = Counter()
    interior_journal_only_top = Counter()
    interior_engine_only_samples = []
    interior_journal_only_samples = []
    zdiffs = []
    scene_zdiffs = []
    samples = []
    scene_tris = [t for t in jtris if 100 <= t[3] < 6989]
    engine_only_samples = []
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
                jz, jtag, jtex = min(jhits, key=lambda t: t[0])
                counts["journal_only_" + draw_class(jtag)] += 1
            elif has_e:
                counts["engine_only"] += 1
            else:
                counts["neither"] += 1
            shits = sample(scene_tris, x, y)
            s_has_j, s_has_e = bool(shits), bool(ehits)
            if s_has_j and s_has_e:
                scene_counts["both"] += 1
                sjz, _, sjtex = min(shits, key=lambda t: t[0])
                sez, _, setex = min(ehits, key=lambda t: t[0])
                scene_top[str(sjtex)] += 1
                scene_engine_top[str(setex)] += 1
                scene_zdiffs.append(abs(sjz - sez))
            elif s_has_j:
                scene_counts["journal_only"] += 1
            elif s_has_e:
                scene_counts["engine_only"] += 1
                ez, etag, etex = min(ehits, key=lambda t: t[0])
                scene_engine_only_top[str(etex)] += 1
                if len(engine_only_samples) < 80:
                    engine_only_samples.append(
                        {
                            "x": round(x, 2),
                            "y": round(y, 2),
                            "engine_line": etag,
                            "engine_name": etex,
                            "engine_top_z": round(ez, 6),
                        }
                    )
            else:
                scene_counts["neither"] += 1
            if a.band_top <= y < a.band_bottom:
                interior_total += 1
                if s_has_j and s_has_e:
                    interior_counts["both"] += 1
                    sjz, sjdraw, sjtex = min(shits, key=lambda t: t[0])
                    sez, seline, setex = min(ehits, key=lambda t: t[0])
                    diff = abs(sjz - sez)
                    interior_zdiffs.append(diff)
                    row_zdiffs[row].append(diff)
                    row_counts[row]["both"] += 1
                    interior_both_samples.append(
                        {
                            "x": round(x, 2), "y": round(y, 2),
                            "journal_draw": sjdraw, "journal_texture": sjtex,
                            "journal_top_z": round(sjz, 6),
                            "engine_line": seline, "engine_texture": setex,
                            "engine_top_z": round(sez, 6),
                            "z_abs_diff": round(diff, 6),
                        }
                    )
                    interior_pairs[(str(setex), str(sjtex))] += 1
                elif s_has_j:
                    interior_counts["journal_only"] += 1
                    row_counts[row]["journal_only"] += 1
                    jz, jdraw, jtex = min(shits, key=lambda t: t[0])
                    interior_journal_only_top[str(jtex)] += 1
                    interior_journal_only_samples.append(
                        {
                            "x": round(x, 2), "y": round(y, 2),
                            "journal_draw": jdraw, "journal_texture": jtex,
                            "journal_top_z": round(jz, 6),
                        }
                    )
                elif s_has_e:
                    interior_counts["engine_only"] += 1
                    row_counts[row]["engine_only"] += 1
                    ez, eline, ename = min(ehits, key=lambda t: t[0])
                    interior_engine_only_top[str(ename)] += 1
                    interior_engine_only_samples.append(
                        {
                            "x": round(x, 2), "y": round(y, 2),
                            "engine_line": eline, "engine_name": ename,
                            "engine_top_z": round(ez, 6),
                        }
                    )
                else:
                    interior_counts["neither"] += 1
                    row_counts[row]["neither"] += 1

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
        "scene_only": {
            "journal_draw_range": "100..6988",
            "journal_triangles": len(scene_tris),
            "counts": dict(scene_counts),
            "coverage_agreement": round(
                (scene_counts["both"] + scene_counts["neither"]) / total, 6
            ),
            "both_z_abs_diff": {
                "count": len(scene_zdiffs),
                "mean": round(sum(scene_zdiffs) / len(scene_zdiffs), 6)
                if scene_zdiffs
                else None,
                "max": round(max(scene_zdiffs), 6) if scene_zdiffs else None,
            },
            "top_journal_textures": scene_top.most_common(20),
            "top_engine_textures_in_both": scene_engine_top.most_common(20),
            "engine_only_by_texture": scene_engine_only_top.most_common(30),
            "engine_only_samples": engine_only_samples,
        },
        "scene_interior_excluding_bands": {
            "band_top": a.band_top,
            "band_bottom": a.band_bottom,
            "points": interior_total,
            "counts": dict(interior_counts),
            "coverage_agreement": round(
                (interior_counts["both"] + interior_counts["neither"]) / interior_total, 6
            ),
            "both_z_abs_diff": {
                "count": len(interior_zdiffs),
                "mean": round(sum(interior_zdiffs) / len(interior_zdiffs), 6)
                if interior_zdiffs
                else None,
                "max": round(max(interior_zdiffs), 6) if interior_zdiffs else None,
            },
            "by_row": [
                {
                    "row": row,
                    "y": round((row + 0.5) * jh / a.rows, 2),
                    "counts": dict(row_counts[row]),
                    "both_z_abs_diff": {
                        "count": len(row_zdiffs[row]),
                        "mean": round(sum(row_zdiffs[row]) / len(row_zdiffs[row]), 6)
                        if row_zdiffs[row]
                        else None,
                        "max": round(max(row_zdiffs[row]), 6)
                        if row_zdiffs[row]
                        else None,
                    },
                }
                for row in range(a.rows)
            ],
            "worst_both_z": sorted(
                interior_both_samples, key=lambda s: s["z_abs_diff"], reverse=True
            )[:24],
            "engine_only_by_texture": interior_engine_only_top.most_common(30),
            "journal_only_by_texture": interior_journal_only_top.most_common(30),
            "engine_only_samples": interior_engine_only_samples,
            "journal_only_samples": interior_journal_only_samples,
            "engine_journal_pairs": [
                {"engine": e, "journal": j, "count": n}
                for (e, j), n in interior_pairs.most_common(80)
            ],
        },
    }
    interior_by_engine: dict[str, list[float]] = defaultdict(list)
    interior_by_journal: dict[str, list[float]] = defaultdict(list)
    for s in interior_both_samples:
        interior_by_engine[s["engine_texture"]].append(s["z_abs_diff"])
        interior_by_journal[str(s["journal_texture"])].append(s["z_abs_diff"])

    def z_group(groups):
        return [
            {
                "name": name,
                "count": len(diffs),
                "mean_abs_diff": round(sum(diffs) / len(diffs), 6),
                "max_abs_diff": round(max(diffs), 6),
            }
            for name, diffs in sorted(
                groups.items(), key=lambda kv: (-len(kv[1]), kv[0])
            )
        ]

    report["scene_interior_excluding_bands"]["by_engine_texture"] = z_group(
        interior_by_engine
    )[:24]
    report["scene_interior_excluding_bands"]["by_journal_texture"] = z_group(
        interior_by_journal
    )[:24]
    line_to_batch = {}
    for i, ln in enumerate(a.rvx.read_text(encoding="utf-8").splitlines()):
        if not ln or ln.startswith("#"):
            continue
        line_to_batch[i + 1] = ln.split("\t", 1)[0]
    top_engine_batches = Counter(
        line_to_batch.get(s["engine_line"], "?") for s in interior_both_samples
    )
    report["scene_interior_excluding_bands"]["engine_top_batches_in_both"] = (
        top_engine_batches.most_common(24)
    )
    report["scene_interior_excluding_bands"]["engine_only_by_batch"] = Counter(
        line_to_batch.get(s["engine_line"], "?") for s in interior_engine_only_samples
    ).most_common(24)
    wel4_batch_groups: dict[str, list[float]] = defaultdict(list)
    for s in interior_both_samples:
        if s["engine_texture"] == "WEL4":
            wel4_batch_groups[line_to_batch.get(s["engine_line"], "?")].append(
                s["z_abs_diff"]
            )
    report["scene_interior_excluding_bands"]["wel4_batches"] = [
        {
            "batch": b,
            "count": len(ds),
            "mean_abs_diff": round(sum(ds) / len(ds), 6),
            "max_abs_diff": round(max(ds), 6),
        }
        for b, ds in sorted(wel4_batch_groups.items(), key=lambda kv: -len(kv[1]))
    ]
    report["probes"] = []
    for spec in a.probe:
        xs, ys = spec.split(",", 1)
        x, y = float(xs), float(ys)
        jh = sorted(sample(scene_tris, x, y))
        eh = sorted(sample(etris, x, y))
        report["probes"].append(
            {
                "x": x,
                "y": y,
                "journal_scene_hits": [
                    {"z": round(z, 6), "draw": draw, "texture": tex}
                    for z, draw, tex in jh
                ],
                "engine_hits": [
                    {"z": round(z, 6), "line": line, "texture": tex}
                    for z, line, tex in eh
                ],
            }
        )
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
    if scene_engine_only_top:
        print(
            "rvx_compare scene-only engine-only batches: "
            + ", ".join(f"{name}={n}" for name, n in scene_engine_only_top.most_common(10))
        )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
