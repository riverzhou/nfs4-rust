#!/usr/bin/env python3
"""Round310 high-density numeric audit (journal NFS4JSTR vs engine clipped RVX).

Pure numeric / memory-derived inputs only:
  * build/recon/extracted/pairfinal_phase1/journal/{stream.bin,events.json}
  * build/recon/agent_round308/rvx_stage4_clipped_rhw.tsv (current engine gate dump)
  * build/recon/agent_round308/rvx_stage4_world.tsv
  * build/recon/agent_round309/variants_slots.json (journal slot -> FSH content names)
  * build/recon/agent_round309/variants_draw_matches.json (optional source identity)
No image / MAE / SSIM / screenshot is read.
"""
from __future__ import annotations

import argparse
import csv
import hashlib
import json
import math
import sys
import time
from collections import Counter, defaultdict
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]  # tools/memory_recon -> repository root
sys.path.insert(0, str(ROOT / "tools" / "memory_recon"))
import journal_cover as jc  # noqa: E402

W, H = 3840, 2160
BAND_TOP, BAND_BOTTOM = 120, 2040
INF = float("inf")


def log(msg: str) -> None:
    print(f"[dense_audit] {msg}", flush=True)


# ---------------------------------------------------------------------------
# Loading
# ---------------------------------------------------------------------------
def load_journal(journal_dir: Path):
    w, h, draws, meta = jc.load_journal(journal_dir)
    rows = []
    for m in meta:
        d = int(m["draw"])
        vs, idx, _tint = draws[d]
        slot = -1 if m["texture"] is None else int(m["texture"])
        nv = len(vs)
        for k in range(0, len(idx) - 2, 3):
            ia, ib, ic = idx[k], idx[k + 1], idx[k + 2]
            if ia >= nv or ib >= nv or ic >= nv:
                continue
            a, b, c = vs[ia], vs[ib], vs[ic]
            rows.append(
                (
                    a[0], a[1], a[2], a[3],
                    b[0], b[1], b[2], b[3],
                    c[0], c[1], c[2], c[3],
                    d, k // 3, slot,
                )
            )
    arr = np.asarray(rows, dtype=np.float64)
    t = len(arr)
    xyz = arr[:, 0:12].reshape(t, 3, 4)
    return {
        "w": w,
        "h": h,
        "xy": xyz[:, :, 0:2].copy(),
        "z": xyz[:, :, 2].copy(),
        "rhw": xyz[:, :, 3].copy(),
        "draw": arr[:, 12].astype(np.int32),
        "tri": arr[:, 13].astype(np.int32),
        "slot": arr[:, 14].astype(np.int32),
        "draws": draws,
        "meta": meta,
        "T": t,
    }


def load_engine(path: Path):
    lines = path.read_text(encoding="utf-8").splitlines()
    header = lines[0] if lines and lines[0].startswith("#") else ""
    rows = []
    textures, names = [], []
    tlines = []
    for ln_no, ln in enumerate(lines):
        if not ln or ln.startswith("#"):
            continue
        p = ln.split("\t")
        vals = []
        for k in range(3):
            vals.extend((float(p[7 + 6 * k]), float(p[8 + 6 * k]), float(p[9 + 6 * k])))
        rhw = (float(p[26]), float(p[27]), float(p[28]))
        rows.append(
            (
                *vals, *rhw,
                int(p[0]), int(p[3]), int(p[4]), int(p[5]), int(p[6]),
                int(p[25]), ln_no + 1,
            )
        )
        textures.append(p[1])
        names.append(p[2])
        tlines.append(ln)
    arr = np.asarray(rows, dtype=np.float64)
    t = len(arr)
    xyz = arr[:, 0:9].reshape(t, 3, 3)
    rhw = arr[:, 9:12]
    return {
        "header": header,
        "xy": xyz[:, :, 0:2].copy(),
        "z": xyz[:, :, 2].copy(),
        "rhw": np.asarray(rhw, dtype=np.float64).reshape(t, 3),
        "batch": arr[:, 12].astype(np.int32),
        "lod": arr[:, 13].astype(np.int32),
        "alpha_test": arr[:, 14].astype(np.int8),
        "overlay": arr[:, 15].astype(np.int8),
        "decal": arr[:, 16].astype(np.int8),
        "src": arr[:, 17].astype(np.int32),
        "line": arr[:, 18].astype(np.int32),
        "texture": textures,
        "name": names,
        "T": t,
    }


def load_world(path: Path):
    """World TSV: one row per source triangle, grouped by batch in order."""
    header = ""
    by_batch = defaultdict(list)
    for ln_no, ln in enumerate(path.read_text(encoding="utf-8").splitlines()):
        if not ln or ln.startswith("#"):
            if ln.startswith("#"):
                header = ln
            continue
        p = ln.split("\t")
        bi = int(p[0])
        wv = []
        for k in range(3):
            wv.extend((float(p[10 + 6 * k]), float(p[11 + 6 * k]), float(p[12 + 6 * k])))
        by_batch[bi].append(wv)
    for k in by_batch:
        by_batch[k] = np.asarray(by_batch[k], dtype=np.float64).reshape(-1, 3, 3)
    return header, by_batch


def load_slots(path: Path):
    raw = json.loads(path.read_text(encoding="utf-8"))
    names = {}
    accept = {}
    for k, v in raw.items():
        s = int(k)
        ns = list(v.get("names") or [])
        names[s] = ns
        if ns:
            accept[s] = tuple(ns)
        elif s in (1, 7, 11):
            accept[s] = (f"MARK{s}",)
        else:
            accept[s] = (f"slot{s}",)
    return names, accept


def engine_material_name(raw_name: str, texture: str) -> str:
    if raw_name:
        return raw_name
    if texture.startswith("slot"):
        return "MARK" + texture[4:]
    return texture


# ---------------------------------------------------------------------------
# Rasterizer: top-3 layers + hit count + per-material coverage mask
# ---------------------------------------------------------------------------
class PointSampler:
    def __init__(self, px, py, width=W, height=H, cell=48.0):
        self.px = np.asarray(px, dtype=np.float64)
        self.py = np.asarray(py, dtype=np.float64)
        self.n = len(self.px)
        self.cell = cell
        self.nx = int(math.ceil(width / cell))
        self.ny = int(math.ceil(height / cell))
        bx = np.clip((self.px / cell).astype(np.int32), 0, self.nx - 1)
        by = np.clip((self.py / cell).astype(np.int32), 0, self.ny - 1)
        bid = by * self.nx + bx
        self.order = np.argsort(bid, kind="stable")
        counts = np.bincount(bid, minlength=self.nx * self.ny) if self.n else np.zeros(self.nx * self.ny)
        self.starts = np.concatenate(([0], np.cumsum(counts))).astype(np.int64)

    def raster(self, xy, z, rhw, mats=None, progress=None):
        """xy (T,3,2), z (T,3), rhw (T,3)."""
        n = self.n
        t = len(z)
        top_z = np.full((n, 3), INF, dtype=np.float64)
        top_i = np.full((n, 3), -1, dtype=np.int32)
        top_rhw = np.full((n, 3), INF, dtype=np.float64)
        top_xyz = np.zeros((n, 3, 3), dtype=np.float64)
        hits = np.zeros(n, dtype=np.int32)
        mat_masks = {} if mats is not None else None
        px, py = self.px, self.py
        nx, cell, starts, order = self.nx, self.cell, self.starts, self.order
        all_idx = np.arange(n, dtype=np.int64)
        for ti in range(t):
            v = xy[ti]
            x0, y0 = v[0]
            x1, y1 = v[1]
            x2, y2 = v[2]
            xmin = min(x0, x1, x2)
            xmax = max(x0, x1, x2)
            ymin = min(y0, y1, y2)
            ymax = max(y0, y1, y2)
            if xmax < 0 or xmin > W or ymax < 0 or ymin > H:
                continue
            c0 = max(0, min(nx - 1, int(math.floor(xmin / cell))))
            c1 = max(0, min(nx - 1, int(math.floor(xmax / cell))))
            r0 = max(0, min(self.ny - 1, int(math.floor(ymin / cell))))
            r1 = max(0, min(self.ny - 1, int(math.floor(ymax / cell))))
            if (c1 - c0 + 1) * (r1 - r0 + 1) > 160:
                cand = np.nonzero(
                    (px >= xmin) & (px <= xmax) & (py >= ymin) & (py <= ymax)
                )[0]
            else:
                parts = []
                for rr in range(r0, r1 + 1):
                    base = rr * nx
                    for cc in range(c0, c1 + 1):
                        b = base + cc
                        s, e = starts[b], starts[b + 1]
                        if e > s:
                            parts.append(order[s:e])
                if not parts:
                    continue
                cand = parts[0] if len(parts) == 1 else np.concatenate(parts)
                if len(cand) > 1:
                    cpx, cpy = px[cand], py[cand]
                    keep = (cpx >= xmin) & (cpx <= xmax) & (cpy >= ymin) & (cpy <= ymax)
                    if not keep.all():
                        cand = cand[keep]
                if len(cand) == 0:
                    continue
            cpx = px[cand]
            cpy = py[cand]
            den = (y1 - y2) * (x0 - x2) + (x2 - x1) * (y0 - y2)
            if abs(den) < 1e-9:
                continue
            w0 = ((y1 - y2) * (cpx - x2) + (x2 - x1) * (cpy - y2)) / den
            w1 = ((y2 - y0) * (cpx - x2) + (x0 - x2) * (cpy - y2)) / den
            w2 = 1.0 - w0 - w1
            inside = (w0 >= 0.0) & (w1 >= 0.0) & (w2 >= 0.0)
            if not inside.any():
                continue
            pts = cand[inside].astype(np.int64)
            i0, i1, i2 = w0[inside], w1[inside], w2[inside]
            zz = i0 * z[ti, 0] + i1 * z[ti, 1] + i2 * z[ti, 2]
            rr = i0 * rhw[ti, 0] + i1 * rhw[ti, 1] + i2 * rhw[ti, 2]
            hits[pts] += 1
            if mats is not None:
                key = mats[ti]
                arr = mat_masks.get(key)
                if arr is None:
                    arr = np.zeros(n, dtype=bool)
                    mat_masks[key] = arr
                arr[pts] = True
            m1 = zz < top_z[pts, 0]
            if m1.any():
                q = pts[m1]
                top_z[q, 2] = top_z[q, 1]
                top_i[q, 2] = top_i[q, 1]
                top_rhw[q, 2] = top_rhw[q, 1]
                top_z[q, 1] = top_z[q, 0]
                top_i[q, 1] = top_i[q, 0]
                top_rhw[q, 1] = top_rhw[q, 0]
                top_z[q, 0] = zz[m1]
                top_i[q, 0] = ti
                top_rhw[q, 0] = rr[m1]
                top_xyz[q, 0, 0] = x0 + i1[m1] * (x1 - x0) + i2[m1] * (x2 - x0)
                top_xyz[q, 0, 1] = y0 + i1[m1] * (y1 - y0) + i2[m1] * (y2 - y0)
                top_xyz[q, 0, 2] = zz[m1]
            rem = ~m1
            m2 = rem & (zz < top_z[pts, 1])
            if m2.any():
                q = pts[m2]
                top_z[q, 2] = top_z[q, 1]
                top_i[q, 2] = top_i[q, 1]
                top_rhw[q, 2] = top_rhw[q, 1]
                top_z[q, 1] = zz[m2]
                top_i[q, 1] = ti
                top_rhw[q, 1] = rr[m2]
            rem = rem & ~m2
            m3 = rem & (zz < top_z[pts, 2])
            if m3.any():
                q = pts[m3]
                top_z[q, 2] = zz[m3]
                top_i[q, 2] = ti
                top_rhw[q, 2] = rr[m3]
            if progress is not None and (ti + 1) % progress == 0:
                log(f"  raster {ti + 1}/{t}")
        return {
            "top_z": top_z,
            "top_i": top_i,
            "top_rhw": top_rhw,
            "top_xyz": top_xyz,
            "hits": hits,
            "mat_masks": mat_masks if mats is not None else {},
        }


def raster_source(sampler, src, mats=None, label=""):
    t0 = time.time()
    res = sampler.raster(src["xy"], src["z"], src["rhw"], mats=mats, progress=4000)
    res["src_xy"] = src["xy"]
    res["src_z"] = src["z"]
    log(f"rasterized {label}: {src['T']} tris over {sampler.n} points in {time.time() - t0:.2f}s")
    return res


# ---------------------------------------------------------------------------
# Grid generation
# ---------------------------------------------------------------------------
def grid_points(cols, rows):
    xs = (np.arange(cols, dtype=np.float64) + 0.5) * (W / cols)
    ys = (np.arange(rows, dtype=np.float64) + 0.5) * (H / rows)
    x, y = np.meshgrid(xs, ys)
    return x.reshape(-1), y.reshape(-1)


def make_sample_sets():
    sets = {}
    # master 240x136 grid; 120x68 is its even-row/even-col subgrid
    mx, my = grid_points(240, 136)
    sets["grid_240x136"] = (mx, my)
    X = mx.reshape(136, 240)
    Y = my.reshape(136, 240)
    sets["grid_120x68"] = (X[::2, ::2].reshape(-1), Y[::2, ::2].reshape(-1))
    # deterministic jittered 120x68: one point per cell
    rng = np.random.default_rng(0x310C0FFE)
    cw, ch = W / 120.0, H / 68.0
    jx = (np.arange(120)[None, :] + rng.random((68, 120))) * cw
    jy = (np.arange(68)[:, None] + rng.random((68, 120))) * ch
    sets["jitter_120x68"] = (jx.reshape(-1), jy.reshape(-1))
    # plain uniform deterministic random points (full screen and interior)
    rng = np.random.default_rng(0x310D3E5E)
    n = 20000
    sets["random_full_20000"] = (rng.random(n) * W, rng.random(n) * H)
    rng = np.random.default_rng(0x3101A7E1)
    sets["random_interior_20000"] = (
        rng.random(n) * W,
        BAND_TOP + rng.random(n) * (BAND_BOTTOM - BAND_TOP),
    )
    return sets


# ---------------------------------------------------------------------------
# stats helpers
# ---------------------------------------------------------------------------
def stat_block(vals):
    if len(vals) == 0:
        return {"count": 0, "mean": None, "max": None, "p50": None, "p90": None, "p95": None, "p99": None}
    a = np.asarray(vals, dtype=np.float64)
    return {
        "count": int(len(a)),
        "mean": float(a.mean()),
        "max": float(a.max()),
        "p50": float(np.quantile(a, 0.50)),
        "p90": float(np.quantile(a, 0.90)),
        "p95": float(np.quantile(a, 0.95)),
        "p99": float(np.quantile(a, 0.99)),
    }


def threshold_counts(vals, thresholds):
    a = np.asarray(vals, dtype=np.float64)
    return {str(th): int((a > th).sum()) for th in thresholds}


def softmax_counts(counts):
    return {str(k): int(v) for k, v in sorted(counts.items())}


def bbox_of_mask(mask, x, y):
    if not mask.any():
        return None
    return [float(x[mask].min()), float(y[mask].min()), float(x[mask].max()), float(y[mask].max())]


def three_by_three_tile(x, y):
    # 3 columns (x) x 3 rows (y) over the full 3840x2160 viewport
    c = np.clip((x / W * 3).astype(int), 0, 2)
    r = np.clip((y / H * 3).astype(int), 0, 2)
    return r * 3 + c


def four_three_tile(x, y):
    c = np.clip((x / W * 4).astype(int), 0, 3)
    r = np.clip((y / H * 3).astype(int), 0, 2)
    return r * 4 + c


def vec_point_in_tri(px, py, tri):
    """px,py (N,), tri (N,3,2) -> bool (N,) inclusive with tiny epsilon."""
    x0, y0 = tri[:, 0, 0], tri[:, 0, 1]
    x1, y1 = tri[:, 1, 0], tri[:, 1, 1]
    x2, y2 = tri[:, 2, 0], tri[:, 2, 1]
    den = (y1 - y2) * (x0 - x2) + (x2 - x1) * (y0 - y2)
    safe = np.where(np.abs(den) < 1e-12, 1.0, den)
    w0 = ((y1 - y2) * (px - x2) + (x2 - x1) * (py - y2)) / safe
    w1 = ((y2 - y0) * (px - x2) + (x0 - x2) * (py - y2)) / safe
    w2 = 1.0 - w0 - w1
    eps = 1e-7
    return (np.abs(den) >= 1e-12) & (w0 >= -eps) & (w1 >= -eps) & (w2 >= -eps)


def tri_identity(jtri, etri):
    """jtri/etri (N,3,3) xyz. Return vmax, e_in_j, j_in_e, vclass int."""
    dxy = jtri[:, :, None, :2] - etri[:, None, :, :2]  # N,3,3,2
    d = np.sqrt((dxy ** 2).sum(axis=-1))  # N,3,3
    vmax = np.maximum(d.min(axis=2).max(axis=1), d.min(axis=1).max(axis=1))
    # containment: all 3 vertices of E inside J and vice versa
    e_in_j = np.ones(len(jtri), dtype=bool)
    j_in_e = np.ones(len(jtri), dtype=bool)
    for k in range(3):
        e_in_j &= vec_point_in_tri(etri[:, k, 0], etri[:, k, 1], jtri[:, :, :2])
        j_in_e &= vec_point_in_tri(jtri[:, k, 0], jtri[:, k, 1], etri[:, :, :2])
    cls = np.zeros(len(jtri), dtype=np.int8)  # 0 different, 1 containment, 2 near, 3 exact
    cls[vmax < 2.0] = 2
    cls[e_in_j | j_in_e] = np.maximum(cls[e_in_j | j_in_e], 1)
    cls[vmax < 0.05] = 3
    return vmax, e_in_j, j_in_e, cls


def polygon_area(poly):
    if len(poly) < 3:
        return 0.0
    s = 0.0
    for i in range(len(poly)):
        x0, y0 = poly[i]
        x1, y1 = poly[(i + 1) % len(poly)]
        s += x0 * y1 - x1 * y0
    return abs(s) * 0.5


def clip_convex(subject, clipper):
    def inside(p, a, b):
        return (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]) >= -1e-12

    def intersect(p, q, a, b):
        x1, y1 = p
        x2, y2 = q
        x3, y3 = a
        x4, y4 = b
        den = (x1 - x2) * (y3 - y4) - (y1 - y2) * (x3 - x4)
        if abs(den) < 1e-15:
            return q
        t = ((x1 - x3) * (y3 - y4) - (y1 - y3) * (x3 - x4)) / den
        return (x1 + t * (x2 - x1), y1 + t * (y2 - y1))

    def ccw(poly):
        if len(poly) < 3:
            return poly
        s = sum(
            poly[i][0] * poly[(i + 1) % len(poly)][1]
            - poly[(i + 1) % len(poly)][0] * poly[i][1]
            for i in range(len(poly))
        )
        return list(reversed(poly)) if s < 0 else poly

    subject = ccw(subject)
    clipper = ccw(clipper)
    out = subject
    for i in range(len(clipper)):
        a = clipper[i]
        b = clipper[(i + 1) % len(clipper)]
        inp = out
        out = []
        if not inp:
            break
        s = inp[-1]
        for e in inp:
            if inside(e, a, b):
                if not inside(s, a, b):
                    out.append(intersect(s, e, a, b))
                out.append(e)
            elif inside(s, a, b):
                out.append(intersect(s, e, a, b))
            s = e
    return out


def overlap_ratio(jtri, etri):
    jp = [(float(p[0]), float(p[1])) for p in jtri]
    ep = [(float(p[0]), float(p[1])) for p in etri]
    inter = polygon_area(clip_convex(jp, ep))
    return inter / max(polygon_area(jp), polygon_area(ep), 1e-12)


# ---------------------------------------------------------------------------
# Core analysis for one sample subset
# ---------------------------------------------------------------------------
def analyze_view(
    label,
    px,
    py,
    mask,
    js,
    es,
    jmeta,
    emeta,
    slots_names,
    slots_accept,
    include_records=False,
    include_materials=False,
):
    """Compare journal scene (js) vs engine (es) on mask.

    js/es: raster result (top_z, top_i, top_rhw, top_xyz, hits, mat_masks)
    jmeta: dict with draw/tri/slot arrays + primary names mapping
    emeta: dict with arrays/stuff
    """
    x = px[mask]
    y = py[mask]
    n = int(mask.sum())
    out = {"label": label, "points": n}
    if n == 0:
        return out, None
    jz = js["top_z"][mask]
    ez = es["top_z"][mask]
    jrhw = js["top_rhw"][mask]
    erh = es["top_rhw"][mask]
    has_j = jz[:, 0] < INF
    has_e = ez[:, 0] < INF
    both = has_j & has_e
    eonly = ~has_j & has_e
    jonly = has_j & ~has_e
    neither = ~has_j & ~has_e
    cnt = {"both": int(both.sum()), "engine_only": int(eonly.sum()), "journal_only": int(jonly.sum()), "neither": int(neither.sum())}
    out["counts"] = cnt
    out["coverage_agreement"] = float((cnt["both"] + cnt["neither"]) / n)
    # hit / overdraw stats
    out["hits"] = {
        "journal_scene": hits_stats(js["hits"][mask]),
        "engine": hits_stats(es["hits"][mask]),
    }
    # Coverage disagreements (only the non-both side has a top triangle).
    jti_m = js["top_i"][mask]
    eti_m = es["top_i"][mask]
    hj = js["hits"][mask]
    he = es["hits"][mask]
    jo_idx = np.nonzero(jonly)[0]
    eo_idx = np.nonzero(eonly)[0]
    j_only_by_mat = Counter()
    j_only_samples = []
    for pos in jo_idx:
        ti = int(jti_m[pos, 0])
        slot = int(jmeta["slot"][ti])
        nm = prim_for_slot(slot)
        j_only_by_mat[nm] += 1
        j_only_samples.append({
            "x": float(x[pos]), "y": float(y[pos]),
            "journal_draw": int(jmeta["draw"][ti]), "journal_tri": int(jmeta["tri"][ti]),
            "journal_slot": slot, "journal_name": nm,
            "journal_z": float(jz[pos, 0]), "journal_rhw": float(jrhw[pos, 0]),
            "journal_hits": int(hj[pos]), "engine_hits": int(he[pos]),
        })
    e_only_by_mat = Counter()
    e_only_samples = []
    for pos in eo_idx:
        ti = int(eti_m[pos, 0])
        nm = str(emeta["material_arr"][ti])
        e_only_by_mat[nm] += 1
        e_only_samples.append({
            "x": float(x[pos]), "y": float(y[pos]),
            "engine_line": int(emeta["line"][ti]), "engine_batch": int(emeta["batch"][ti]),
            "engine_src": int(emeta["src"][ti]), "engine_name": nm,
            "engine_z": float(ez[pos, 0]), "engine_rhw": float(erh[pos, 0]),
            "engine_hits": int(he[pos]), "journal_hits": int(hj[pos]),
        })
    out["journal_only_detail"] = {
        "by_material": [{"name": k, "points": int(v)} for k, v in j_only_by_mat.most_common()],
        "samples": sorted(j_only_samples, key=lambda r: (-r["journal_z"], r["y"], r["x"])),
    }
    out["engine_only_detail"] = {
        "by_material": [{"name": k, "points": int(v)} for k, v in e_only_by_mat.most_common()],
        "samples": sorted(e_only_samples, key=lambda r: (r["y"], r["x"])),
    }
    if not both.any():
        return out, None
    both_locs = np.nonzero(both)[0]
    bx, by = x[both], y[both]
    bjz, bez = jz[both], ez[both]
    bjrhw, berh = jrhw[both], erh[both]
    bz = np.abs(bjz[:, 0] - bez[:, 0])
    br = np.abs(bjrhw[:, 0] - berh[:, 0])
    out["both_z_abs_diff"] = stat_block(bz)
    out["both_z_abs_diff"]["thresholds"] = threshold_counts(bz, [1e-4, 5e-4, 1e-3, 2e-3, 5e-3, 1e-2, 2e-2, 5e-2, 0.1])
    out["both_rhw_abs_diff"] = stat_block(br)
    out["both_rhw_abs_diff"]["thresholds"] = threshold_counts(br, [1e-4, 5e-4, 1e-3, 2e-3, 5e-3, 1e-2, 2e-2, 5e-2, 0.1])
    out["both_zret_0p8rhw_abs_diff"] = stat_block(br * 0.8)

    # indices into global arrays
    bj_idx = np.nonzero(mask)[0][both]
    ji0 = js["top_i"][bj_idx, 0]
    ei0 = es["top_i"][bj_idx, 0]
    # metadata gather
    jdraw = jmeta["draw"][ji0]
    jtno = jmeta["tri"][ji0]
    jslot = jmeta["slot"][ji0]
    e_batch = emeta["batch"][ei0]
    e_line = emeta["line"][ei0]
    e_src = emeta["src"][ei0]
    e_mat = emeta["material_arr"][ei0]
    j_prim = np.empty(len(ji0), dtype=object)
    jacc = np.empty(len(ji0), dtype=object)
    for i, s in enumerate(jslot):
        si = int(s)
        j_prim[i] = prim_for_slot(si)
        jacc[i] = accept_for_slot(si)
    e_mat_arr = np.asarray(list(e_mat), dtype=object)

    # name pair correctness
    pair_ok = np.array([e in a for e, a in zip(e_mat_arr, jacc)], dtype=bool)

    # triangle vertex identity (screen)
    jtri = np.concatenate([js["src_xy"][ji0], js["src_z"][ji0][:, :, None]], axis=2)  # N,3,3
    etri = np.concatenate([es["src_xy"][ei0], es["src_z"][ei0][:, :, None]], axis=2)
    vmax, e_in_j, j_in_e, vclass = tri_identity(jtri, etri)

    out["top_pair"] = {
        "both": int(both.sum()),
        "correct": int(pair_ok.sum()),
        "mismatch": int((~pair_ok).sum()),
        "correct_fraction": float(pair_ok.mean()),
    }
    out["triangle_identity"] = {
        "exact_vmax_lt_0p05": int((vclass == 3).sum()),
        "near_vmax_lt_2_not_exact": int(((vclass == 2) & (vmax >= 0.05)).sum()),
        "containment_only": int((vclass == 1).sum()),
        "different": int((vclass == 0).sum()),
        "vmax_lt_0p05_among_pair_ok": int(((vclass == 3) & pair_ok).sum()),
        "vmax_lt_0p05_among_pair_bad": int(((vclass == 3) & ~pair_ok).sum()),
        "vmax_stats": stat_block(vmax),
        "vmax_thresholds": threshold_counts(vmax, [0.01, 0.05, 0.25, 1.0, 2.0, 10.0, 50.0]),
    }

    # top-3 layer name matching
    # primary canonical names for all top layers
    def j_layer_prim(layer):
        t = js["top_i"][bj_idx, layer]
        ok = t >= 0
        out_arr = np.full(len(t), None, dtype=object)
        if ok.any():
            ss = jmeta["slot"][t[ok]]
            out_arr[ok] = np.array([prim_for_slot(int(s)) for s in ss], dtype=object)
        return out_arr

    def e_layer_prim(layer):
        t = es["top_i"][bj_idx, layer]
        ok = t >= 0
        out_arr = np.full(len(t), None, dtype=object)
        if ok.any():
            out_arr[ok] = np.asarray([emeta["material_arr"][i] for i in t[ok]], dtype=object)
        return out_arr

    jp3 = [j_layer_prim(k) for k in range(3)]
    ep3 = [e_layer_prim(k) for k in range(3)]
    j1_in_e3 = np.zeros(len(bj_idx), dtype=bool)
    e1_in_j3 = np.zeros(len(bj_idx), dtype=bool)
    for k in range(3):
        valid = ep3[k] != None  # noqa: E711
        # use accepted names for journal top1 against engine layers
        eq = np.zeros(len(bj_idx), dtype=bool)
        for ii in np.nonzero(valid)[0]:
            eq[ii] = ep3[k][ii] in jacc[ii]
        j1_in_e3 |= eq
        validj = jp3[k] != None  # noqa: E711
        for ii in np.nonzero(validj)[0]:
            if jp3[k][ii] == e_mat_arr[ii]:
                e1_in_j3[ii] = True
    # count shared names ignoring multiplicity
    shared = np.zeros(len(bj_idx), dtype=np.int32)
    for i in range(len(bj_idx)):
        jset = set()
        for k in range(3):
            if jp3[k][i] is not None:
                jset.add(jp3[k][i])
        eset = set()
        for k in range(3):
            if ep3[k][i] is not None:
                eset.add(ep3[k][i])
        shared[i] = len(jset & eset)
    out["stack_top3"] = {
        "journal_top1_in_engine_top3": int(j1_in_e3.sum()),
        "engine_top1_in_journal_top3": int(e1_in_j3.sum()),
        "both_directions": int((j1_in_e3 & e1_in_j3).sum()),
        "journal_top1_in_engine_top3_fraction": float(j1_in_e3.mean()),
        "engine_top1_in_journal_top3_fraction": float(e1_in_j3.mean()),
        "shared_name_count_distribution": softmax_counts(Counter(shared.tolist())),
        "any_shared_name": int((shared > 0).sum()),
    }

    # material coverage sets (all depths) from mat masks
    mat_out = None
    if include_materials and js.get("mat_masks") is not None and es.get("mat_masks") is not None:
        mat_out = material_stack_analysis(
            js["mat_masks"], es["mat_masks"], mask, both, bj_idx, vclass, pair_ok, e_mat_arr, j_prim
        )
        mat_out["summary"].update(mat_out["hidden"])
        ma = mat_out["arrays"]
        onlyj_ma = ma["onlyj"]
        onlye_ma = ma["onlye"]
        # extra material coverage fields among top pair-matched points
        mat_out["summary"]["pair_ok_points"] = int(pair_ok.sum())
        mat_out["summary"]["pair_ok_any_only_journal"] = int((pair_ok & (onlyj_ma[both_locs] > 0)).sum())
        mat_out["summary"]["pair_ok_any_only_engine"] = int((pair_ok & (onlye_ma[both_locs] > 0)).sum())
        mat_out["summary"]["pair_ok_sets_equal"] = int((pair_ok & (onlyj_ma[both_locs] == 0) & (onlye_ma[both_locs] == 0)).sum())
        # explicit hidden-difference examples: top pair OK and clipped triangle identical,
        # yet the set of covering materials at deeper layers differs.
        hidden_examples = []
        ok_exact_loc = np.nonzero(pair_ok & (vclass == 3))[0]
        keys_ma = ma["keys"]
        J_ma, E_ma = ma["J"], ma["E"]
        for loc in ok_exact_loc:
            pos = both_locs[loc]
            oj_names = [str(keys_ma[i]) for i in np.nonzero(J_ma[:, pos] & ~E_ma[:, pos])[0]]
            oe_names = [str(keys_ma[i]) for i in np.nonzero(E_ma[:, pos] & ~J_ma[:, pos])[0]]
            hidden_examples.append({
                "x": float(bx[loc]), "y": float(by[loc]),
                "journal_draw": int(jdraw[loc]), "journal_slot": int(jslot[loc]),
                "journal_names": list(jacc[loc])[:4], "journal_z": float(bjz[loc, 0]),
                "engine_line": int(e_line[loc]), "engine_batch": int(e_batch[loc]),
                "engine_name": str(e_mat_arr[loc]), "engine_z": float(bez[loc, 0]),
                "only_journal_materials": oj_names, "only_engine_materials": oe_names,
            })
        hidden_examples.sort(key=lambda r: (-(len(r["only_journal_materials"]) + len(r["only_engine_materials"])), r["y"], r["x"]))
        if hidden_examples:
            mat_out["summary"]["hidden_examples_top"] = hidden_examples[:40]
        mat_out["summary"]["hidden_examples_total"] = len(hidden_examples)
        out["material_stack"] = mat_out["summary"]

    # worst z / rhw / mismatch lists
    bidx = np.nonzero(both)[0]  # local index 0..both-1
    order_z = np.argsort(-bz)
    worst_z = []
    for loc in order_z[:25]:
        gi = bj_idx[loc]
        worst_z.append(record_point(gi, bj_idx, loc, bx, by, bjz, bez, bjrhw, berh, jdraw, jtno, jslot, e_line, e_batch, e_src, e_mat_arr, vmax, vclass, pair_ok, jacc))
    out["worst_z"] = worst_z
    order_r = np.argsort(-br)
    worst_r = []
    for loc in order_r[:15]:
        gi = bj_idx[loc]
        worst_r.append(record_point(gi, bj_idx, loc, bx, by, bjz, bez, bjrhw, berh, jdraw, jtno, jslot, e_line, e_batch, e_src, e_mat_arr, vmax, vclass, pair_ok, jacc))
    out["worst_rhw"] = worst_r

    # pair aggregates by materials
    by_e = defaultdict(lambda: {"n": 0, "bad": 0, "z": [], "rhw": [], "exact": 0, "badvmax": []})
    by_j = defaultdict(lambda: {"n": 0, "bad": 0, "z": [], "rhw": [], "exact": 0})
    by_pair = defaultdict(lambda: {"n": 0, "z": [], "rhw": [], "exact": 0})
    for loc in range(len(bj_idx)):
        em = e_mat_arr[loc]
        jm = j_prim[loc]
        ok = bool(pair_ok[loc])
        d = by_e[em]
        d["n"] += 1
        d["bad"] += int(not ok)
        d["z"].append(float(bz[loc]))
        d["rhw"].append(float(br[loc]))
        d["exact"] += int(vclass[loc] == 3)
        if not ok:
            d["badvmax"].append(float(vmax[loc]))
        d = by_j[jm]
        d["n"] += 1
        d["bad"] += int(not ok)
        d["z"].append(float(bz[loc]))
        d["rhw"].append(float(br[loc]))
        d["exact"] += int(vclass[loc] == 3)
        p = by_pair[(em, jm)]
        p["n"] += 1
        p["z"].append(float(bz[loc]))
        p["rhw"].append(float(br[loc]))
        p["exact"] += int(vclass[loc] == 3)
    out["by_engine_material"] = aggregate_groups(by_e)
    out["by_journal_material"] = aggregate_groups(by_j)
    out["top_pairs"] = aggregate_pairs(by_pair)

    # mismatch classification (vectorized basics + loop)
    if (~pair_ok).any():
        bad_locs = np.nonzero(~pair_ok)[0]
        cls_counts = Counter()
        for loc in bad_locs:
            c = "marking_" if (jslot[loc] in (1, 7, 11) or e_mat_arr[loc].startswith("MARK")) else ""
            a = j1_in_e3[loc]
            b = e1_in_j3[loc]
            if a and b:
                c += "swap_or_reorder_top3"
            elif a:
                c += "journal_top_in_engine_lower"
            elif b:
                c += "engine_top_in_journal_lower"
            else:
                c += "disjoint_top3"
            if vclass[loc] == 3:
                c += "_same_clipped_tri"
            elif vclass[loc] == 2:
                c += "_near_tri"
            elif vclass[loc] == 1:
                c += "_contained_tri"
            else:
                c += "_different_tri"
            cls_counts[c] += 1
        out["mismatch_classes"] = dict(sorted(cls_counts.items(), key=lambda kv: -kv[1]))

    if include_records:
        # full mismatch records for CSV
        bad_locs = np.nonzero(~pair_ok)[0]
        records = []
        for loc in bad_locs:
            gi = bj_idx[loc]
            rec = record_point(gi, bj_idx, loc, bx, by, bjz, bez, bjrhw, berh, jdraw, jtno, jslot, e_line, e_batch, e_src, e_mat_arr, vmax, vclass, pair_ok, jacc)
            rec["x"] = float(bx[loc])
            rec["y"] = float(by[loc])
            rec["journal_primary"] = str(j_prim[loc])
            rec["z_abs_diff"] = float(bz[loc])
            rec["rhw_abs_diff"] = float(br[loc])
            rec["vmax"] = float(vmax[loc])
            rec["vclass"] = int(vclass[loc])
            rec["j1_in_e3"] = bool(j1_in_e3[loc])
            rec["e1_in_j3"] = bool(e1_in_j3[loc])
            rec["overlap_ratio"] = float(overlap_ratio(jtri[loc], etri[loc]))
            records.append(rec)
        records.sort(key=lambda r: -r["z_abs_diff"])
        out["mismatch_records"] = records

    return out, {
        "both": both,
        "has_j": has_j,
        "has_e": has_e,
        "jz": jz,
        "ez": ez,
        "jrhw": jrhw,
        "erh": erh,
        "jdraw": jdraw,
        "jtno": jtno,
        "jslot": jslot,
        "e_batch": e_batch,
        "e_line": e_line,
        "e_src": e_src,
        "e_mat": e_mat_arr,
        "j_prim": j_prim,
        "pair_ok": pair_ok,
        "vmax": vmax,
        "vclass": vclass,
        "j1_in_e3": j1_in_e3,
        "e1_in_j3": e1_in_j3,
        "jtri": jtri,
        "etri": etri,
        "bj_idx": bj_idx,
        "ji0": ji0,
        "ei0": ei0,
        "mat_arrays": (mat_out["arrays"] if mat_out else None),
        "x": x,
        "y": y,
    }


# global lookup tables filled in main
SLOTS_PRIM = {}
SLOTS_ACCEPT = {}


def prim_for_slot(s):
    si = int(s)
    return SLOTS_PRIM.get(si, f"slot{si}")


def accept_for_slot(s):
    si = int(s)
    return SLOTS_ACCEPT.get(si, (f"slot{si}",))


def hits_stats(hits):
    a = np.asarray(hits)
    if len(a) == 0:
        return {}
    return {
        "mean": float(a.mean()),
        "max": int(a.max()),
        "p50": float(np.quantile(a, 0.5)),
        "p90": float(np.quantile(a, 0.9)),
        "p99": float(np.quantile(a, 0.99)),
        "frac_ge2": float((a >= 2).mean()),
        "frac_ge5": float((a >= 5).mean()),
        "frac_ge10": float((a >= 10).mean()),
    }


def aggregate_groups(groups):
    out = []
    for name, d in sorted(groups.items(), key=lambda kv: -kv[1]["n"]):
        z = np.asarray(d["z"], dtype=np.float64)
        r = np.asarray(d["rhw"], dtype=np.float64)
        item = {
            "name": str(name),
            "n": int(d["n"]),
            "pair_bad": int(d["bad"]),
            "pair_bad_frac": float(d["bad"] / d["n"]) if d["n"] else 0.0,
            "z_mean": float(z.mean()) if len(z) else None,
            "z_max": float(z.max()) if len(z) else None,
            "rhw_mean": float(r.mean()) if len(r) else None,
            "rhw_max": float(r.max()) if len(r) else None,
            "exact_clipped_tri": int(d["exact"]),
            "exact_frac": float(d["exact"] / d["n"]) if d["n"] else 0.0,
        }
        if d.get("badvmax"):
            item["badvmax_mean"] = float(np.mean(d["badvmax"]))
            item["badvmax_max"] = float(np.max(d["badvmax"]))
        out.append(item)
    return out


def aggregate_pairs(pairs):
    out = []
    for (em, jm), d in sorted(pairs.items(), key=lambda kv: -kv[1]["n"]):
        z = np.asarray(d["z"], dtype=np.float64)
        r = np.asarray(d["rhw"], dtype=np.float64)
        out.append(
            {
                "engine": str(em),
                "journal": str(jm),
                "n": int(d["n"]),
                "z_mean": float(z.mean()),
                "z_max": float(z.max()),
                "rhw_mean": float(r.mean()),
                "rhw_max": float(r.max()),
                "exact": int(d["exact"]),
            }
        )
    return out


def record_point(gi, bj_idx, loc, x, y, jz, ez, jrhw, erh, jdraw, jtno, jslot, e_line, e_batch, e_src, e_mat, vmax, vclass, pair_ok, jacc):
    return {
        "x": float(x[loc]),
        "y": float(y[loc]),
        "journal_draw": int(jdraw[loc]),
        "journal_tri": int(jtno[loc]),
        "journal_slot": int(jslot[loc]),
        "journal_names": list(jacc[loc])[:4],
        "journal_z": float(jz[loc, 0]),
        "journal_rhw": float(jrhw[loc, 0]),
        "engine_line": int(e_line[loc]),
        "engine_batch": int(e_batch[loc]),
        "engine_src": int(e_src[loc]),
        "engine_name": str(e_mat[loc]),
        "engine_z": float(ez[loc, 0]),
        "engine_rhw": float(erh[loc, 0]),
        "z_abs_diff": float(abs(jz[loc, 0] - ez[loc, 0])),
        "rhw_abs_diff": float(abs(jrhw[loc, 0] - erh[loc, 0])),
        "vmax": float(vmax[loc]),
        "vclass": int(vclass[loc]),
        "pair_ok": bool(pair_ok[loc]),
    }


def material_stack_analysis(jm, em, mask, both, bj_idx, vclass, pair_ok, e_mat_arr, j_prim):
    # keys union; all material masks are full-length bool arrays
    keys = sorted(set(jm) | set(em))
    N = int(mask.sum())
    if not keys:
        return None
    J = np.zeros((len(keys), N), dtype=bool)
    E = np.zeros((len(keys), N), dtype=bool)
    for ki, k in enumerate(keys):
        a = jm.get(k)
        if a is not None:
            J[ki] = a[mask]
        a = em.get(k)
        if a is not None:
            E[ki] = a[mask]
    common = (J & E).sum(axis=0)
    onlyj = (J & ~E).sum(axis=0)
    onlye = (E & ~J).sum(axis=0)
    hasj = J.any(axis=0)
    hase = E.any(axis=0)
    summary = {
        "materials_journal": int(len(jm)),
        "materials_engine": int(len(em)),
        "common_materials": int(len(set(jm) & set(em))),
        "mean_journal_materials_per_point": float(J.sum(axis=0).mean()),
        "mean_engine_materials_per_point": float(E.sum(axis=0).mean()),
        "mean_common_materials_per_point": float(common.mean()),
        "mean_only_journal_per_point": float(onlyj.mean()),
        "mean_only_engine_per_point": float(onlye.mean()),
        "frac_any_only_journal": float((onlyj > 0).mean()),
        "frac_any_only_engine": float((onlye > 0).mean()),
        "frac_sets_equal": float(((onlyj == 0) & (onlye == 0)).mean()),
        "top_only_journal_materials": [],
        "top_only_engine_materials": [],
    }
    # Same material-set stats restricted to points covered by both sources
    bj_all = J[:, both]
    be_all = E[:, both]
    summary["both_mean_journal_materials_per_point"] = float(bj_all.sum(axis=0).mean()) if both.any() else 0.0
    summary["both_mean_engine_materials_per_point"] = float(be_all.sum(axis=0).mean()) if both.any() else 0.0
    summary["both_mean_common_materials_per_point"] = float((J & E).sum(axis=0)[both].mean()) if both.any() else 0.0
    summary["both_mean_only_journal_per_point"] = float(onlyj[both].mean()) if both.any() else 0.0
    summary["both_mean_only_engine_per_point"] = float(onlye[both].mean()) if both.any() else 0.0
    summary["both_frac_any_only_journal"] = float((onlyj[both] > 0).mean()) if both.any() else 0.0
    summary["both_frac_any_only_engine"] = float((onlye[both] > 0).mean()) if both.any() else 0.0
    summary["both_frac_sets_equal"] = float(((onlyj[both] == 0) & (onlye[both] == 0)).mean()) if both.any() else 0.0
    oj = (J & ~E).sum(axis=1)
    oe = (E & ~J).sum(axis=1)
    for ki in np.argsort(-oj)[:15]:
        if oj[ki] > 0:
            summary["top_only_journal_materials"].append({"name": str(keys[ki]), "points": int(oj[ki])})
    for ki in np.argsort(-oe)[:15]:
        if oe[ki] > 0:
            summary["top_only_engine_materials"].append({"name": str(keys[ki]), "points": int(oe[ki])})
    # hidden differences among top1-matched, same-clipped-triangle both points
    ok_exact_b = pair_ok & (vclass == 3)  # indexed over the `both` subset
    onlyj_b = onlyj[both]
    onlye_b = onlye[both]
    h = {
        "both_ok_exact_points": int(ok_exact_b.sum()),
        "of_those_any_only_journal": int((ok_exact_b & (onlyj_b > 0)).sum()),
        "of_those_any_only_engine": int((ok_exact_b & (onlye_b > 0)).sum()),
        "of_those_sets_equal": int((ok_exact_b & (onlyj_b == 0) & (onlye_b == 0)).sum()),
        "of_those_mean_only_journal": float(onlyj_b[ok_exact_b].mean()) if ok_exact_b.any() else 0.0,
        "of_those_mean_only_engine": float(onlye_b[ok_exact_b].mean()) if ok_exact_b.any() else 0.0,
        "both_any_only_journal": int((onlyj_b > 0).sum()),
        "both_any_only_engine": int((onlye_b > 0).sum()),
    }
    # give per-point arrays for later detail
    mat_arrays = {
        "keys": keys,
        "onlyj": onlyj,
        "onlye": onlye,
        "common": common,
        "J": J,
        "E": E,
        "ok_exact_b": ok_exact_b,
    }
    return {"summary": summary, "hidden": h, "arrays": mat_arrays}


def group_table(labels, ctx, hits_j, hits_e, bounds=None):
    """Lightweight per-region stats from an analyze_view context (subset-aligned)."""
    out = []
    bad_full = np.zeros(len(ctx["both"]), dtype=bool)
    exact_full = np.zeros(len(ctx["both"]), dtype=bool)
    bad_full[ctx["both"]] = ~ctx["pair_ok"]
    exact_full[ctx["both"]] = ctx["vclass"] == 3
    for lab in sorted(set(labels.tolist())):
        m = labels == lab
        n = int(m.sum())
        both = ctx["both"] & m
        eonly = (~ctx["has_j"] & ctx["has_e"]) & m
        jonly = (ctx["has_j"] & ~ctx["has_e"]) & m
        neither = (~ctx["has_j"] & ~ctx["has_e"]) & m
        z = np.abs(ctx["jz"][both, 0] - ctx["ez"][both, 0])
        r = np.abs(ctx["jrhw"][both, 0] - ctx["erh"][both, 0])
        item = {
            "label": int(lab),
            "points": n,
            "counts": {"both": int(both.sum()), "engine_only": int(eonly.sum()),
                       "journal_only": int(jonly.sum()), "neither": int(neither.sum())},
            "agreement": float((int(both.sum()) + int(neither.sum())) / n) if n else None,
            "z_mean": float(z.mean()) if len(z) else None,
            "z_max": float(z.max()) if len(z) else None,
            "rhw_mean": float(r.mean()) if len(r) else None,
            "rhw_max": float(r.max()) if len(r) else None,
            "pair_bad": int((both & bad_full).sum()),
            "exact_tri": int((both & exact_full).sum()),
            "mean_hits_j": float(hits_j[m].mean()) if n else None,
            "mean_hits_e": float(hits_e[m].mean()) if n else None,
        }
        if bounds is not None:
            item["bounds"] = list(bounds[lab])
        out.append(item)
    return out


def write_csv(path: Path, rows, fields):
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("w", encoding="utf-8", newline="") as f:
        w = csv.DictWriter(f, fieldnames=fields, extrasaction="ignore")
        w.writeheader()
        for r in rows:
            rr = dict(r)
            for k, v in list(rr.items()):
                if isinstance(v, (list, tuple)):
                    rr[k] = "|".join(str(x) for x in v)
            w.writerow(rr)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--journal-dir", type=Path, default=ROOT / "build/recon/extracted/pairfinal_phase1/journal")
    ap.add_argument("--rvx", type=Path, default=ROOT / "build/recon/agent_round308/rvx_stage4_clipped_rhw.tsv")
    ap.add_argument("--world", type=Path, default=ROOT / "build/recon/agent_round308/rvx_stage4_world.tsv")
    ap.add_argument("--slots", type=Path, default=ROOT / "build/recon/agent_round309/variants_slots.json")
    ap.add_argument("--out-json", type=Path, default=ROOT / "build/recon/dense_audit_results.json")
    ap.add_argument("--out-mismatch-csv", type=Path, default=ROOT / "build/recon/dense_audit_mismatches.csv")
    ap.add_argument("--out-worst-csv", type=Path, default=ROOT / "build/recon/dense_audit_worst_both.csv")
    ap.add_argument("--only-validation", action="store_true")
    a = ap.parse_args()

    slots_names, slots_accept = load_slots(a.slots)
    SLOTS_PRIM.clear()
    SLOTS_ACCEPT.clear()
    for s, ns in slots_names.items():
        if ns:
            SLOTS_PRIM[s] = ns[0]
        elif s in (1, 7, 11):
            SLOTS_PRIM[s] = f"MARK{s}"
        else:
            SLOTS_PRIM[s] = f"slot{s}"
        SLOTS_ACCEPT[s] = slots_accept.get(s, (f"slot{s}",))

    t0 = time.time()
    log(f"loading journal {a.journal_dir}")
    J = load_journal(a.journal_dir)
    log(f"loading engine {a.rvx}")
    E = load_engine(a.rvx)
    log(f"loading world {a.world}")
    world_header, world_by_batch = load_world(a.world)
    log(f"loaded in {time.time() - t0:.1f}s: journal tris={J['T']} engine tris={E['T']}")

    # journal scene subset mask
    jsc = (J["draw"] >= 100) & (J["draw"] < 6989)
    jsc_xy = J["xy"][jsc]
    jsc_z = J["z"][jsc]
    jsc_rhw = J["rhw"][jsc]
    jdraw_s = J["draw"][jsc]
    jtri_s = J["tri"][jsc]
    jslot_s = J["slot"][jsc]
    jmat_s = [prim_for_slot(int(s)) for s in jslot_s]
    J_scene = {"xy": jsc_xy, "z": jsc_z, "rhw": jsc_rhw, "T": int(jsc.sum()), "draw": jdraw_s, "tri": jtri_s, "slot": jslot_s}

    e_mat = [engine_material_name(E["name"][i], E["texture"][i]) for i in range(E["T"])]
    emeta = {
        "batch": E["batch"], "line": E["line"], "src": E["src"], "material": e_mat,
        "material_arr": np.asarray(e_mat, dtype=object),
        "lod": E["lod"], "texture": E["texture"], "name": E["name"],
    }
    jmeta = {"draw": jdraw_s, "tri": jtri_s, "slot": jslot_s}
    jmeta_full = {"draw": J["draw"], "tri": J["tri"], "slot": J["slot"]}

    # ---------------- validation on 24x14 grid ----------------
    vx, vy = grid_points(24, 14)
    vsamp = PointSampler(vx, vy)
    vjs = raster_source(vsamp, J_scene, mats=jmat_s, label="validation journal scene")
    ves = raster_source(vsamp, E, mats=e_mat, label="validation engine")
    vmask = (vy >= BAND_TOP) & (vy < BAND_BOTTOM)
    vout, _ = analyze_view("validation_24x14_interior", vx, vy, vmask, vjs, ves, jmeta, emeta, slots_names, slots_accept)
    log(f"validation 24x14 interior counts={vout['counts']} z={vout['both_z_abs_diff']['mean']:.6f}/{vout['both_z_abs_diff']['max']:.6f} pair={vout['top_pair']}")
    val = {"counts": vout["counts"], "z": {k: vout["both_z_abs_diff"][k] for k in ("count", "mean", "max")},
           "rhw": {k: vout["both_rhw_abs_diff"][k] for k in ("count", "mean", "max")},
           "top_pair": vout["top_pair"],
           "expected": {"counts": {"both": 252, "engine_only": 0, "journal_only": 0, "neither": 36},
                        "z_mean": 0.000942, "z_max": 0.007888,
                        "rhw_mean": 0.001177, "rhw_max": 0.009861, "pair_bad": 6}}
    val["pass"] = bool(
        vout["counts"] == {"both": 252, "engine_only": 0, "journal_only": 0, "neither": 36}
        and abs(vout["both_z_abs_diff"]["mean"] - 0.000942) < 5e-6
        and abs(vout["both_z_abs_diff"]["max"] - 0.007888) < 5e-6
        and abs(vout["both_rhw_abs_diff"]["mean"] - 0.001177) < 5e-7
        and abs(vout["both_rhw_abs_diff"]["max"] - 0.009861) < 5e-6
        and vout["top_pair"]["mismatch"] == 6
    )
    log(f"validation pass={val['pass']}")

    # ---------------- geometric scale ----------------
    geo = {
        "journal_all_draws": {"draws": len(J["meta"]), "scene_draws": int(len(set(jdraw_s.tolist()))),
                              "vertices_all": int(sum(len(d[0]) for d in J["draws"])),
                              "indices_all": int(sum(len(d[1]) for d in J["draws"])),
                              "triangles_all": int(sum(len(d[1]) // 3 for d in J["draws"]))},
        "journal_scene_draws_100_6988": {"draws": int(len(set(jdraw_s.tolist()))),
                                         "vertices": int(sum(len(J["draws"][d][0]) for d in range(100, 6989))),
                                         "indices": int(sum(len(J["draws"][d][1]) for d in range(100, 6989))),
                                         "triangles": int(len(jdraw_s)),
                                         "slots": int(len(set(jslot_s.tolist())))},
        "engine_world_preclip": {"header": world_header, "data_rows": int(sum(len(v) for v in world_by_batch.values())),
                                 "batches": len(world_by_batch), "source_tris": int(sum(len(v) for v in world_by_batch.values()))},
        "engine_clipped": {"header": E["header"], "data_rows": int(E["T"]), "active_batches": int(len(set(E["batch"].tolist()))),
                           "total_batches": len(world_by_batch), "index_vertex_refs": int(E["T"] * 3)},
    }
    val["geometry_scale"] = geo
    if a.only_validation:
        print(json.dumps(val, indent=2))
        return 0

    # ---------------- sample sets ----------------
    sets = make_sample_sets()
    results = {"schema": 1, "tool": "build/recon/agent_round310/dense_audit.py", "validation": val,
               "geometry_scale": geo,
               "inputs": {"rvx": str(a.rvx), "rvx_sha256": sha256_file(a.rvx),
                          "world": str(a.world), "world_sha256": sha256_file(a.world),
                          "journal_dir": str(a.journal_dir),
                          "note": "no image / MAE / SSIM / screenshot is read"},
               "sample_sets": {}}
    mismatch_all = []
    worst_all = []
    band_bounds = [(0, 120), (120, 2040), (2040, 2160)]
    t43_bounds = []
    for rr in range(3):
        for cc in range(4):
            t43_bounds.append((int(cc * W / 4), int((cc + 1) * W / 4), int(rr * H / 3), int((rr + 1) * H / 3)))
    t33_bounds = []
    for rr in range(3):
        for cc in range(3):
            t33_bounds.append((int(cc * W / 3), int((cc + 1) * W / 3), int(rr * H / 3), int((rr + 1) * H / 3)))

    for name, (sx, sy) in sets.items():
        t1 = time.time()
        log(f"=== sample set {name}: {len(sx)} points")
        samp = PointSampler(sx, sy)
        js_all = raster_source(samp, J, mats=None, label=f"{name} journal all-draws")
        js = raster_source(samp, J_scene, mats=jmat_s, label=f"{name} journal scene")
        es = raster_source(samp, E, mats=e_mat, label=f"{name} engine")
        mask_int = (sy >= BAND_TOP) & (sy < BAND_BOTTOM)
        mask_all = np.ones(len(sx), dtype=bool)
        set_res = {"points": int(len(sx)), "interior_points": int(mask_int.sum()),
                   "interior_definition": "[120,2040)", "band_top": BAND_TOP, "band_bottom": BAND_BOTTOM}
        # full-screen, all journal draws (sky 0..99 + scene 100..6988 + HUD 6989..7403)
        out_fall, _ = analyze_view(f"{name}:full_all_journal", sx, sy, mask_all, js_all, es, jmeta_full, emeta, slots_names, slots_accept)
        set_res["full_all_journal"] = out_fall
        # full-screen, scene-only journal draws 100..6988
        out_fs, ctx_fs = analyze_view(f"{name}:full_scene", sx, sy, mask_all, js, es, jmeta, emeta, slots_names, slots_accept, include_records=True, include_materials=True)
        set_res["full_scene"] = out_fs
        # interior scene-only
        out_is, ctx_is = analyze_view(f"{name}:interior_scene", sx, sy, mask_int, js, es, jmeta, emeta, slots_names, slots_accept, include_records=True, include_materials=True)
        set_res["interior_scene"] = out_is
        # interior all-journal (for reference)
        out_iall, _ = analyze_view(f"{name}:interior_all_journal", sx, sy, mask_int, js_all, es, jmeta_full, emeta, slots_names, slots_accept)
        set_res["interior_all_journal"] = out_iall
        # region breakdowns from full-screen context
        yl = ctx_fs["y"]
        bl = np.where(yl < BAND_TOP, 0, np.where(yl < BAND_BOTTOM, 1, 2))
        set_res["bands_scene"] = group_table(bl, ctx_fs, js["hits"][mask_all], es["hits"][mask_all], band_bounds)
        set_res["tiles_4x3_scene"] = group_table(four_three_tile(ctx_fs["x"], ctx_fs["y"]), ctx_fs, js["hits"][mask_all], es["hits"][mask_all], t43_bounds)
        set_res["tiles_3x3_scene"] = group_table(three_by_three_tile(ctx_fs["x"], ctx_fs["y"]), ctx_fs, js["hits"][mask_all], es["hits"][mask_all], t33_bounds)
        # add per-material / pair summary to interior as well done in analyze_view

        # per-point table for the two regular grids (both-covering points only)
        if name in ("grid_240x136", "grid_120x68"):
            bm = ctx_fs["both"]
            bx = ctx_fs["x"][bm]
            by = ctx_fs["y"][bm]
            bjz = ctx_fs["jz"][bm]
            bez = ctx_fs["ez"][bm]
            bjr = ctx_fs["jrhw"][bm]
            ber = ctx_fs["erh"][bm]
            prows = []
            for loc in range(len(bx)):
                prows.append({
                    "x": float(bx[loc]), "y": float(by[loc]),
                    "journal_draw": int(ctx_fs["jdraw"][loc]),
                    "journal_tri": int(ctx_fs["jtno"][loc]),
                    "journal_slot": int(ctx_fs["jslot"][loc]),
                    "journal_primary": str(ctx_fs["j_prim"][loc]),
                    "journal_z": float(bjz[loc, 0]), "journal_rhw": float(bjr[loc, 0]),
                    "engine_line": int(ctx_fs["e_line"][loc]),
                    "engine_batch": int(ctx_fs["e_batch"][loc]),
                    "engine_src": int(ctx_fs["e_src"][loc]),
                    "engine_name": str(ctx_fs["e_mat"][loc]),
                    "engine_z": float(bez[loc, 0]), "engine_rhw": float(ber[loc, 0]),
                    "z_abs_diff": float(abs(bjz[loc, 0] - bez[loc, 0])),
                    "rhw_abs_diff": float(abs(bjr[loc, 0] - ber[loc, 0])),
                    "vmax": float(ctx_fs["vmax"][loc]),
                    "vclass": int(ctx_fs["vclass"][loc]),
                    "pair_ok": bool(ctx_fs["pair_ok"][loc]),
                    "j1_in_e3": bool(ctx_fs["j1_in_e3"][loc]),
                    "e1_in_j3": bool(ctx_fs["e1_in_j3"][loc]),
                })
            write_csv(
                ROOT / "build" / "recon" / f"dense_audit_points_{name}.csv", prows,
                ["x", "y", "journal_draw", "journal_tri", "journal_slot", "journal_primary",
                 "journal_z", "journal_rhw", "engine_line", "engine_batch", "engine_src",
                 "engine_name", "engine_z", "engine_rhw", "z_abs_diff", "rhw_abs_diff",
                 "vmax", "vclass", "pair_ok", "j1_in_e3", "e1_in_j3"],
            )

        # CSV rows: mismatches (full scene + interior scene) with duplicate set-level view tag
        for rec in out_fs.get("mismatch_records", []):
            rr = dict(rec)
            rr["sample_set"] = name
            rr["view"] = "full_scene"
            rr["interior"] = bool(BAND_TOP <= rec["y"] < BAND_BOTTOM)
            mismatch_all.append(rr)
        for rec in out_fs.get("worst_z", []):
            rr = dict(rec)
            rr["sample_set"] = name
            rr["view"] = "full_scene"
            rr["interior"] = bool(BAND_TOP <= rec["y"] < BAND_BOTTOM)
            worst_all.append(rr)
        for rec in out_is.get("worst_z", []):
            rr = dict(rec)
            rr["sample_set"] = name
            rr["view"] = "interior_scene"
            rr["interior"] = True
            worst_all.append(rr)

        log(f"done {name} in {time.time() - t1:.1f}s: full_scene counts={out_fs['counts']} "
            f"z={out_fs['both_z_abs_diff']['mean']:.6f}/{out_fs['both_z_abs_diff']['max']:.6f} "
            f"pair_bad={out_fs['top_pair']['mismatch']} | interior counts={out_is['counts']} "
            f"z={out_is['both_z_abs_diff']['mean']:.6f}/{out_is['both_z_abs_diff']['max']:.6f} "
            f"rhw={out_is['both_rhw_abs_diff']['mean']:.6f}/{out_is['both_rhw_abs_diff']['max']:.6f} "
            f"pair_bad={out_is['top_pair']['mismatch']}")
        results["sample_sets"][name] = set_res
        # write intermediate results so partial runs are never lost
        a.out_json.parent.mkdir(parents=True, exist_ok=True)
        a.out_json.write_text(json.dumps(results, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")

    # write CSVs
    mismatch_fields = [
        "sample_set", "view", "interior", "x", "y",
        "journal_draw", "journal_tri", "journal_slot", "journal_names", "journal_primary",
        "journal_z", "journal_rhw", "engine_line", "engine_batch", "engine_src", "engine_name",
        "engine_z", "engine_rhw", "z_abs_diff", "rhw_abs_diff", "vmax", "vclass",
        "j1_in_e3", "e1_in_j3", "overlap_ratio",
    ]
    write_csv(a.out_mismatch_csv, mismatch_all, mismatch_fields)
    worst_fields = [
        "sample_set", "view", "interior", "x", "y",
        "journal_draw", "journal_tri", "journal_slot", "journal_names",
        "journal_z", "journal_rhw", "engine_line", "engine_batch", "engine_src", "engine_name",
        "engine_z", "engine_rhw", "z_abs_diff", "rhw_abs_diff", "vmax", "vclass", "pair_ok",
    ]
    write_csv(a.out_worst_csv, worst_all, worst_fields)
    log(f"wrote {a.out_json}, {a.out_mismatch_csv} ({len(mismatch_all)} rows), {a.out_worst_csv} ({len(worst_all)} rows)")
    log(f"total time {time.time() - t0:.1f}s")
    return 0


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


if __name__ == "__main__":
    raise SystemExit(main())
