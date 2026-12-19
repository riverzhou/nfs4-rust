#!/usr/bin/env python3
"""Round317 full-frame numeric audit (journal all draws vs engine all draws).

Only numeric / memory-derived inputs are read:
  * journal NFS4JSTR stream.bin + events.json + drawlist.json
  * journal texture-shadow slot table (variants_slots.json: dims/FNV/names)
  * legacy scene-only NFS4RVXD1 clipped TSV (Round308/316 gate)
  * new env-gated NFS4_FULL_RVX_DUMP TSV written at the THRASH draw boundary
No PNG / screenshot / MAE / SSIM / reference image is read.

Journal classes follow the memory draw ranges exactly:
  sky       draw 0..99
  scene     draw 100..6988
  hud_tail  draw 6989..7403
The engine full dump tags actual draw calls with the corresponding groups
(sky / scene / hud_tail) via ThrashDriver::set_fullframe_group.
"""
from __future__ import annotations

import argparse
import csv
import hashlib
import json
import re
import sys
import time
from collections import Counter, defaultdict
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(ROOT / "tools" / "memory_recon"))
import rvx_dense_audit as da  # noqa: E402

W, H = 3840, 2160
BAND_TOP, BAND_BOTTOM = 120, 2040
INF = float("inf")
CLASSES = ("sky", "scene", "hud_tail")
CLASS_RANGES = {"sky": (0, 100), "scene": (100, 6989), "hud_tail": (6989, 7404)}


def log(msg: str) -> None:
    print(f"[fullframe_audit] {msg}", flush=True)


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def stats(a) -> dict:
    a = np.asarray(a, dtype=np.float64)
    if len(a) == 0:
        return {"count": 0, "mean": None, "max": None, "p50": None, "p95": None, "p99": None}
    return {
        "count": int(len(a)),
        "mean": float(a.mean()),
        "max": float(a.max()),
        "p50": float(np.quantile(a, 0.5)),
        "p95": float(np.quantile(a, 0.95)),
        "p99": float(np.quantile(a, 0.99)),
    }


def load_slots(path: Path):
    raw = json.loads(path.read_text(encoding="utf-8"))
    info = {}
    fnv_to_slots = defaultdict(list)
    for k, v in raw.items():
        s = int(k)
        names = list(v.get("names") or [])
        prim = names[0] if names else (f"MARK{s}" if s in (1, 7, 11) else f"slot{s}")
        info[s] = {
            "slot": s, "prim": prim, "names": names,
            "fsh_indices": list(v.get("fsh_indices") or []),
            "w": v.get("w"), "h": v.get("h"), "fnv": v.get("fnv"),
            "exact": bool(v.get("exact")),
        }
        if v.get("fnv"):
            fnv_to_slots[str(v["fnv"])].append(s)
    return info, fnv_to_slots


def load_textures(path: Path):
    meta = {}
    if not path.exists():
        return meta
    for ln in path.read_text(encoding="utf-8").splitlines():
        if not ln or ln.startswith("#"):
            continue
        p = ln.split("\t")
        if len(p) >= 4:
            meta[int(p[0])] = {
                "w": int(p[1]), "h": int(p[2]),
                "fnv": None if p[3] == "-" else p[3],
            }
    return meta


def engine_tex_label(tex: int, tex_meta: dict, fnv_to_slots: dict, slots: dict) -> str:
    if tex == -1 or tex == 4294967295:
        return "white/none"
    m = tex_meta.get(int(tex))
    if m and m.get("fnv") and m["fnv"] in fnv_to_slots:
        ss = fnv_to_slots[m["fnv"]]
        named = [slots[s]["prim"] for s in ss if slots[s].get("names")]
        nm = named[0] if named else slots[ss[0]]["prim"]
        return f"{nm}(slot{ss[0]})"
    if m:
        f = (m.get("fnv") or "?")[:8]
        return f"tex#{tex}_{m['w']}x{m['h']}_{f}"
    return f"tex#{tex}"


def load_fullframe(path: Path):
    lines = path.read_text(encoding="utf-8").splitlines()
    header = lines[0] if lines else ""
    m = re.search(r"#\s*NFS4FULLRVX1\s+lw=(\d+)\s+lh=(\d+).*frame=(\d+)", header)
    if not m:
        raise SystemExit(f"bad NFS4FULLRVX1 header: {header}")
    lw, lh, frame = int(m.group(1)), int(m.group(2)), int(m.group(3))
    groups, draws, texs, states, tints, viewports = [], [], [], [], [], []
    xy, z, rhw = [], [], []
    for ln_no, ln in enumerate(lines, 1):
        if not ln or ln.startswith("#"):
            continue
        p = ln.split("\t")
        if len(p) != 43:
            raise SystemExit(f"bad full-frame column count line {ln_no}: {len(p)} != 43")
        groups.append(p[0])
        draws.append(int(p[1]))
        texs.append(int(p[2]))
        states.append(tuple(int(x) for x in p[3:11]))
        tints.append(tuple(float(x) for x in p[11:15]))
        viewports.append(tuple(int(x) for x in p[15:19]))
        vv = []
        for k in range(3):
            b = 19 + 8 * k
            vv.append((float(p[b]), float(p[b + 1]), float(p[b + 2]), float(p[b + 3]),
                       float(p[b + 4]), float(p[b + 5]), int(p[b + 6]), int(p[b + 7])))
        xy.append(((vv[0][0], vv[0][1]), (vv[1][0], vv[1][1]), (vv[2][0], vv[2][1])))
        z.append((vv[0][2], vv[1][2], vv[2][2]))
        rhw.append((vv[0][3], vv[1][3], vv[2][3]))
    T = len(groups)
    return {
        "header": header, "lw": lw, "lh": lh, "frame": frame, "T": T,
        "group": np.asarray(groups, dtype=object),
        "draw": np.asarray(draws, dtype=np.int32),
        "tex": np.asarray(texs, dtype=np.int64),
        "state": np.asarray(states, dtype=np.int64).reshape(T, 8),
        "tint": np.asarray(tints, dtype=np.float64).reshape(T, 4),
        "viewport": np.asarray(viewports, dtype=np.int64).reshape(T, 4),
        "xy": np.asarray(xy, dtype=np.float64).reshape(T, 3, 2),
        "z": np.asarray(z, dtype=np.float64).reshape(T, 3),
        "rhw": np.asarray(rhw, dtype=np.float64).reshape(T, 3),
    }


def clip_fullframe_to_viewport(EF):
    """Apply the per-draw viewport offset/scissor and clip triangles to it.

    The THRASH trace stores logical-canvas vertices plus the logical rect that
    was active for the draw.  The live mirror changes that rect mid-frame, so
    raw coordinates alone would falsely attribute mirror-local triangles to the
    main viewport.  GPU clip-space w<=0 triangles are dropped here (counted).
    """
    T = EF["T"]
    vp = EF["viewport"]
    raw_xy = EF["xy"].copy()
    raw_xy[:, :, 0] += vp[:, 0:1]
    raw_xy[:, :, 1] += vp[:, 1:2]
    rect = vp.copy()
    rect[:, 2] += rect[:, 0]  # xmax
    rect[:, 3] += rect[:, 1]  # ymax
    out = {k: [] for k in ("group", "draw", "tex", "state", "tint", "xy", "z", "rhw", "src")}
    dropped_w = 0
    clipped = 0
    raw = EF
    eps = 1e-9

    def interp(a, b, t):
        return (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t,
                a[2] + (b[2] - a[2]) * t, a[3] + (b[3] - a[3]) * t)

    for ti in range(T):
        x0, y0 = raw_xy[ti, 0]
        x1, y1 = raw_xy[ti, 1]
        x2, y2 = raw_xy[ti, 2]
        r0, r1, r2 = raw["rhw"][ti]
        xmin, ymin, xmax, ymax = rect[ti]
        inside_all = (x0 >= xmin and x0 <= xmax and x1 >= xmin and x1 <= xmax
                      and x2 >= xmin and x2 <= xmax and y0 >= ymin and y0 <= ymax
                      and y1 >= ymin and y1 <= ymax and y2 >= ymin and y2 <= ymax)
        pieces = []
        if inside_all and r0 > eps and r1 > eps and r2 > eps:
            pieces.append((raw_xy[ti], raw["z"][ti], raw["rhw"][ti]))
        else:
            if r0 <= eps or r1 <= eps or r2 <= eps:
                dropped_w += 1
                continue
            poly = [
                (x0, y0, raw["z"][ti, 0], r0),
                (x1, y1, raw["z"][ti, 1], r1),
                (x2, y2, raw["z"][ti, 2], r2),
            ]
            for axis, lim, ge in ((0, xmin, True), (0, xmax, False),
                                  (1, ymin, True), (1, ymax, False)):
                if not poly:
                    break
                new = []
                prev = poly[-1]
                prev_in = prev[axis] >= lim - eps if ge else prev[axis] <= lim + eps
                for cur in poly:
                    cur_in = cur[axis] >= lim - eps if ge else cur[axis] <= lim + eps
                    if cur_in:
                        if not prev_in:
                            den = cur[axis] - prev[axis]
                            if abs(den) > 1e-15:
                                new.append(interp(prev, cur, (lim - prev[axis]) / den))
                        new.append(cur)
                    elif prev_in:
                        den = cur[axis] - prev[axis]
                        if abs(den) > 1e-15:
                            new.append(interp(prev, cur, (lim - prev[axis]) / den))
                    prev, prev_in = cur, cur_in
                poly = new
            if len(poly) < 3:
                continue
            clipped += 1
            base = poly[0]
            for k in range(1, len(poly) - 1):
                a, b = poly[k], poly[k + 1]
                pieces.append((
                    np.asarray([[base[0], base[1]], [a[0], a[1]], [b[0], b[1]]], dtype=np.float64),
                    np.asarray([base[2], a[2], b[2]], dtype=np.float64),
                    np.asarray([base[3], a[3], b[3]], dtype=np.float64),
                ))
        for pxy, pz, prhw in pieces:
            out["xy"].append(pxy)
            out["z"].append(pz)
            out["rhw"].append(prhw)
            out["group"].append(raw["group"][ti])
            out["draw"].append(int(raw["draw"][ti]))
            out["tex"].append(int(raw["tex"][ti]))
            out["state"].append(raw["state"][ti])
            out["tint"].append(raw["tint"][ti])
            out["src"].append(ti)
    n = len(out["src"])
    z = np.asarray(out["z"], dtype=np.float64).reshape(n, 3) if n else np.zeros((0, 3))
    # thrash.wgsl: clamp(in.pos.z, 0, 1) before depth-bias expansion.
    z = np.clip(z, 0.0, 1.0)
    return {
        "T": n,
        "group": np.asarray(out["group"], dtype=object),
        "draw": np.asarray(out["draw"], dtype=np.int32),
        "tex": np.asarray(out["tex"], dtype=np.int64),
        "state": np.asarray(out["state"], dtype=np.int64).reshape(n, 8),
        "tint": np.asarray(out["tint"], dtype=np.float64).reshape(n, 4),
        "xy": np.asarray(out["xy"], dtype=np.float64).reshape(n, 3, 2),
        "z": z,
        "rhw": np.asarray(out["rhw"], dtype=np.float64).reshape(n, 3),
        "src": np.asarray(out["src"], dtype=np.int32),
        "dropped_negative_rhw_raw_tris": int(dropped_w),
        "clipped_raw_tris": int(clipped),
    }


def top_labels(res, labels):
    ti = res["top_i"][:, 0]
    out = np.full(len(ti), "-", dtype=object)
    ok = ti >= 0
    if ok.any():
        out[ok] = np.asarray(labels, dtype=object)[ti[ok]]
    return out


def band_counts(mask, y):
    return {
        "top_lt120": int((mask & (y < BAND_TOP)).sum()),
        "interior_120_2040": int((mask & (y >= BAND_TOP) & (y < BAND_BOTTOM)).sum()),
        "bottom_ge2040": int((mask & (y >= BAND_BOTTOM)).sum()),
    }


def compare_source(res_j, res_e, j_labels, e_labels, x, y):
    hj = res_j["top_z"][:, 0] < INF
    he = res_e["top_z"][:, 0] < INF
    both = hj & he
    jonly = hj & ~he
    eonly = ~hj & he
    neither = ~hj & ~he
    n = len(x)
    z = np.abs(res_j["top_z"][both, 0] - res_e["top_z"][both, 0])
    r = np.abs(res_j["top_rhw"][both, 0] - res_e["top_rhw"][both, 0])
    jl = top_labels(res_j, j_labels)
    el = top_labels(res_e, e_labels)
    out = {
        "points": int(n),
        "counts": {"both": int(both.sum()), "engine_only": int(eonly.sum()),
                   "journal_only": int(jonly.sum()), "neither": int(neither.sum())},
        "coverage_agreement": float((both.sum() + neither.sum()) / n) if n else None,
        "both_z_abs_diff": stats(z), "both_rhw_abs_diff": stats(r),
        "both_zret_0p8rhw_abs_diff": stats(r * 0.8),
        "top_journal_materials": dict(Counter(jl[both].tolist()).most_common(20)),
        "top_engine_materials": dict(Counter(el[both].tolist()).most_common(20)),
        "top_pairs": [
            {"engine": e, "journal": j, "n": int(c)}
            for (e, j), c in Counter(zip(el[both].tolist(), jl[both].tolist())).most_common(30)
        ],
        "journal_only_by_material": dict(Counter(jl[jonly].tolist()).most_common(30)),
        "engine_only_by_material": dict(Counter(el[eonly].tolist()).most_common(30)),
        "journal_only_by_region": band_counts(jonly, y),
        "engine_only_by_region": band_counts(eonly, y),
        "bands": {},
    }
    for name, mask in [("top_lt120", y < BAND_TOP),
                       ("interior_120_2040", (y >= BAND_TOP) & (y < BAND_BOTTOM)),
                       ("bottom_ge2040", y >= BAND_BOTTOM)]:
        out["bands"][name] = {
            "points": int(mask.sum()), "both": int((both & mask).sum()),
            "engine_only": int((eonly & mask).sum()),
            "journal_only": int((jonly & mask).sum()), "neither": int((neither & mask).sum()),
        }
    bidx = np.nonzero(both)[0]
    if len(bidx):
        order = np.argsort(-z)[:20]
        out["worst_both_z"] = [
            {"x": float(x[bidx[k]]), "y": float(y[bidx[k]]),
             "journal_material": str(jl[bidx[k]]), "engine_material": str(el[bidx[k]]),
             "journal_z": float(res_j["top_z"][bidx[k], 0]),
             "engine_z": float(res_e["top_z"][bidx[k], 0]),
             "z_abs_diff": float(z[k])}
            for k in order
        ]
    jidx = np.nonzero(jonly)[0]
    if len(jidx):
        order = np.argsort(-res_j["top_z"][jidx, 0])[:30]
        out["journal_only_samples"] = [
            {"x": float(x[jidx[k]]), "y": float(y[jidx[k]]),
             "journal_material": str(jl[jidx[k]]),
             "journal_z": float(res_j["top_z"][jidx[k], 0])} for k in order
        ]
    return out


def rows_missing(missing, x, y, cols, rows):
    M = missing.reshape(rows, cols)
    X = x.reshape(rows, cols)
    Y = y.reshape(rows, cols)
    out = []
    for rr in range(rows):
        c = int(M[rr].sum())
        if c:
            out.append({"row": rr, "y": float(Y[rr, 0]), "missing": c,
                        "x_min": float(X[rr][M[rr]].min()), "x_max": float(X[rr][M[rr]].max())})
    return out


def runs_of_rows(row_info):
    runs = []
    for r in row_info:
        if runs and r["row"] == runs[-1]["row_end"] + 1:
            runs[-1]["row_end"] = r["row"]
            runs[-1]["y_end"] = r["y"]
            runs[-1]["points"] += r["missing"]
        else:
            runs.append({"row_start": r["row"], "row_end": r["row"],
                         "y_start": r["y"], "y_end": r["y"], "points": r["missing"]})
    return runs


def journal_inventory(drawlist, J, slots, sampler, x, y, jall_res):
    draws = drawlist["draws"]
    states = drawlist["states"]
    out = {"classes": {}, "slots": {}}
    all_keys = sorted({int(k) for st in states.values() for k in st})
    for cls in CLASSES:
        a, b = CLASS_RANGES[cls]
        ds = draws[a:b]
        m = (J["draw"] >= a) & (J["draw"] < b)
        tex_tr = Counter()
        tex_draw = Counter()
        for d in ds:
            s = d.get("texture")
            nm = "white/none" if s is None else slots[int(s)]["prim"]
            tex_tr[(nm, s)] += d["indices"] // 3
            tex_draw[(nm, s)] += 1
        key_values = {}
        state_ids = Counter(d["state_id"] for d in ds)
        for k in all_keys:
            vals = Counter(str(states[d["state_id"]].get(str(k))) for d in ds)
            key_values[str(k)] = [[v, int(c)] for v, c in vals.most_common(12)]
        state_tables = [
            {"state_id": sid, "draws": int(n), "state": states[sid]}
            for sid, n in state_ids.most_common(12)
        ]
        nz = [d for d in ds if d["vertices"] > 0]
        out["classes"][cls] = {
            "draw_range": [a, b - 1], "draws": len(ds),
            "draws_with_geometry": int(sum(1 for d in ds if d["indices"] > 0)),
            "vertices": int(sum(d["vertices"] for d in ds)),
            "indices": int(sum(d["indices"] for d in ds)),
            "triangles": int(sum(d["indices"] // 3 for d in ds)),
            "texture_slots_used": int(len({d["texture"] for d in ds})),
            "state_tables_used": int(len(state_ids)),
            "state_tables_top": state_tables,
            "state_key_values": key_values,
            "vertex_bbox_xy": ([min(d["bbox"][0] for d in nz), min(d["bbox"][1] for d in nz),
                                max(d["bbox"][2] for d in nz), max(d["bbox"][3] for d in nz)]
                               if nz else None),
            "vertex_z_range": [float(J["z"][m].min()), float(J["z"][m].max())] if m.any() else None,
            "vertex_rhw_range": [float(J["rhw"][m].min()), float(J["rhw"][m].max())] if m.any() else None,
            "top_by_triangles": [
                {"material": nm, "slot": s, "triangles": int(c)}
                for (nm, s), c in tex_tr.most_common(30)
            ],
            "top_by_draws": [
                {"material": nm, "slot": s, "draws": int(c)}
                for (nm, s), c in tex_draw.most_common(30)
            ],
        }
    full_top_i = jall_res["top_i"][:, 0]
    full_top_slot = np.full(len(full_top_i), -1, dtype=np.int32)
    hit = full_top_i >= 0
    full_top_slot[hit] = J["slot"][full_top_i[hit]]
    top_slot_counts = Counter(full_top_slot[hit].tolist())
    all_slots = sorted(set(int(s) for s in J["slot"] if s >= 0))
    for s in all_slots:
        m = J["slot"] == s
        if not m.any():
            continue
        res = sampler.raster(J["xy"][m], J["z"][m], J["rhw"][m])
        cover = res["hits"] > 0
        ds_class = {c: 0 for c in CLASSES}
        tri_class = {c: 0 for c in CLASSES}
        for d in draws:
            if d.get("texture") == s:
                c = "sky" if d["draw"] < 100 else ("scene" if d["draw"] < 6989 else "hud_tail")
                ds_class[c] += 1
                tri_class[c] += d["indices"] // 3
        dsm = [d for d in draws if d.get("texture") == s and d["vertices"] > 0]
        bbox = None
        if dsm:
            bbox = [min(d["bbox"][0] for d in dsm), min(d["bbox"][1] for d in dsm),
                    max(d["bbox"][2] for d in dsm), max(d["bbox"][3] for d in dsm)]
        info = slots.get(s, {"prim": f"slot{s}", "names": [], "w": None, "h": None,
                             "fnv": None, "exact": False, "fsh_indices": []})
        out["slots"][str(s)] = {
            "slot": s, "prim": info["prim"], "names": info["names"],
            "content_exact": info["exact"], "fsh_indices": info["fsh_indices"],
            "w": info["w"], "h": info["h"], "fnv": info["fnv"],
            "draws": int(sum(ds_class.values())), "triangles": int(sum(tri_class.values())),
            "vertices": int(sum(d["vertices"] for d in draws if d.get("texture") == s)),
            "draws_by_class": ds_class, "triangles_by_class": tri_class,
            "coverage_any_points": int(cover.sum()),
            "coverage_top_points": int(top_slot_counts.get(s, 0)),
            "coverage_any_by_region": band_counts(cover, y),
            "vertex_bbox_xy": bbox,
            "z_range": [float(J["z"][m].min()), float(J["z"][m].max())],
            "rhw_range": [float(J["rhw"][m].min()), float(J["rhw"][m].max())],
            "state_ids_top": [[sid, int(c)] for sid, c in Counter(
                d["state_id"] for d in draws if d.get("texture") == s).most_common(6)],
        }
    return out


def slot_csv_rows(slots_out):
    rows = []
    for s in slots_out.values():
        rows.append({
            "slot": s["slot"], "prim": s["prim"], "names": "|".join(s["names"]),
            "content_exact": s["content_exact"], "fsh_indices": "|".join(map(str, s["fsh_indices"])),
            "w": s["w"], "h": s["h"], "fnv": s["fnv"], "draws": s["draws"],
            "triangles": s["triangles"], "vertices": s["vertices"],
            "draws_sky": s["draws_by_class"]["sky"], "draws_scene": s["draws_by_class"]["scene"],
            "draws_hud_tail": s["draws_by_class"]["hud_tail"],
            "tris_sky": s["triangles_by_class"]["sky"], "tris_scene": s["triangles_by_class"]["scene"],
            "tris_hud_tail": s["triangles_by_class"]["hud_tail"],
            "coverage_any_points": s["coverage_any_points"],
            "coverage_top_points": s["coverage_top_points"],
            "z_min": s["z_range"][0], "z_max": s["z_range"][1],
            "rhw_min": s["rhw_range"][0], "rhw_max": s["rhw_range"][1],
            "state_ids_top": "|".join(f"{sid}:{c}" for sid, c in s["state_ids_top"]),
        })
    return rows


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--journal-dir", type=Path,
                    default=ROOT / "build/recon/extracted/pairfinal_phase1/journal")
    ap.add_argument("--drawlist", type=Path,
                    default=ROOT / "build/recon/extracted/pairfinal_phase1/journal/drawlist.json")
    ap.add_argument("--slots", type=Path,
                    default=ROOT / "build/recon/agent_round309/variants_slots.json")
    ap.add_argument("--legacy-rvx", type=Path,
                    default=ROOT / "build/recon/agent_round308/rvx_stage4_clipped_rhw.tsv")
    ap.add_argument("--full-rvx", type=Path,
                    default=ROOT / "build/recon/agent_round317/full_run/fullframe_rvx.tsv")
    ap.add_argument("--full-textures", type=Path, default=None)
    ap.add_argument("--out-json", type=Path,
                    default=ROOT / "build/recon/agent_round317/fullframe_audit.json")
    ap.add_argument("--out-slots-csv", type=Path,
                    default=ROOT / "build/recon/agent_round317/journal_slots.csv")
    ap.add_argument("--cols", type=int, default=240)
    ap.add_argument("--rows", type=int, default=136)
    a = ap.parse_args()

    t0 = time.time()
    slots, fnv_to_slots = load_slots(a.slots)
    for s, info in slots.items():
        da.SLOTS_PRIM[s] = info["prim"]
        da.SLOTS_ACCEPT[s] = tuple(info["names"]) if info["names"] else (info["prim"],)
    drawlist = json.loads(a.drawlist.read_text(encoding="utf-8"))
    J = da.load_journal(a.journal_dir)
    log(f"journal loaded: {J['T']} triangles / {len(J['meta'])} draws")
    x, y = da.grid_points(a.cols, a.rows)
    sampler = da.PointSampler(x, y)
    jall_res = sampler.raster(J["xy"], J["z"], J["rhw"])
    j_labels = ["white/none" if int(s) < 0 else da.prim_for_slot(int(s)) for s in J["slot"]]
    class_mask = {
        c: (J["draw"] >= CLASS_RANGES[c][0]) & (J["draw"] < CLASS_RANGES[c][1])
        for c in CLASSES
    }
    class_res = {}
    for c in CLASSES:
        m = class_mask[c]
        class_res[c] = sampler.raster(J["xy"][m], J["z"][m], J["rhw"][m])
    log("journal rasters done")

    inv = journal_inventory(drawlist, J, slots, sampler, x, y, jall_res)
    for c in CLASSES:
        hit_m = class_res[c]["hits"] > 0
        inv["classes"][c]["coverage_any_points"] = int(hit_m.sum())
        inv["classes"][c]["coverage_any_fraction"] = float(hit_m.mean())
        inv["classes"][c]["coverage_any_by_region"] = band_counts(hit_m, y)
    which = np.argmin(np.stack([class_res[c]["top_z"][:, 0] for c in CLASSES]), axis=0)
    top_i = jall_res["top_i"][:, 0]
    top_hit = top_i >= 0
    journal_full = {
        "grid": {"cols": a.cols, "rows": a.rows, "points": len(x), "width": W, "height": H},
        "draws_total": len(drawlist["draws"]),
        "triangles_total": int(J["T"]),
        "coverage_any_points": int((jall_res["hits"] > 0).sum()),
        "coverage_top_class_points": {c: int((which == i).sum()) for i, c in enumerate(CLASSES)},
        "top_materials": dict(Counter(np.asarray(j_labels, dtype=object)[top_i[top_hit]].tolist()).most_common(30)),
        "classes": inv["classes"],
        "slots": inv["slots"],
    }

    E_legacy = da.load_engine(a.legacy_rvx)
    legacy_res = sampler.raster(E_legacy["xy"], E_legacy["z"], E_legacy["rhw"])
    e_leg_labels = [da.engine_material_name(E_legacy["name"][i], E_legacy["texture"][i])
                    for i in range(E_legacy["T"])]
    log(f"legacy engine loaded: {E_legacy['T']} tris, {len(set(E_legacy['batch'].tolist()))} active batches")
    legacy_full_all = compare_source(jall_res, legacy_res, j_labels, e_leg_labels, x, y)
    legacy_full_all["dump_rows"] = int(E_legacy["T"])
    legacy_full_all["dump_batches"] = int(len(set(E_legacy["batch"].tolist())))
    legacy_missing = (legacy_res["top_z"][:, 0] >= INF) & (jall_res["top_z"][:, 0] < INF)
    legacy_full_all["missing_points"] = int(legacy_missing.sum())
    legacy_full_all["missing_by_journal_top_class"] = {
        c: int(((which == i) & legacy_missing).sum()) for i, c in enumerate(CLASSES)
    }
    legacy_full_all["missing_by_region"] = band_counts(legacy_missing, y)
    legacy_full_all["missing_top_materials"] = dict(Counter(
        top_labels(jall_res, j_labels)[legacy_missing].tolist()).most_common(30))
    legacy_full_all["missing_rows"] = rows_missing(legacy_missing, x, y, a.cols, a.rows)
    legacy_full_all["missing_row_runs"] = runs_of_rows(legacy_full_all["missing_rows"])
    class_gap = {}
    for c in CLASSES:
        cm = class_res[c]["hits"] > 0
        class_gap[c] = {
            "journal_class_coverage_points": int(cm.sum()),
            "covered_by_legacy_dump": int((cm & ~legacy_missing).sum()),
            "missing_from_legacy_dump": int((cm & legacy_missing).sum()),
            "missing_by_region": band_counts(cm & legacy_missing, y),
        }
    legacy_full_all["journal_class_gap"] = class_gap
    log(f"legacy full_all counts={legacy_full_all['counts']} "
        f"z={legacy_full_all['both_z_abs_diff']['mean']:.6f}/"
        f"{legacy_full_all['both_z_abs_diff']['max']:.6f} missing_rows={len(legacy_full_all['missing_rows'])}")

    full_report = {"available": False}
    full_path = a.full_rvx
    if full_path.exists():
        EF = load_fullframe(full_path)
        tex_path = a.full_textures or Path(str(full_path) + ".textures.tsv")
        tex_meta = load_textures(tex_path)
        e_labels_raw = [engine_tex_label(int(t), tex_meta, fnv_to_slots, slots) for t in EF["tex"]]
        EC = clip_fullframe_to_viewport(EF)
        e_labels = np.asarray(e_labels_raw, dtype=object)[EC["src"]]
        eall_res = sampler.raster(EC["xy"], EC["z"], EC["rhw"])
        e_group_masks = {g: EC["group"] == g for g in CLASSES}
        e_group_res = {}
        for g in CLASSES:
            m = e_group_masks[g]
            e_group_res[g] = sampler.raster(EC["xy"][m], EC["z"][m], EC["rhw"][m]) if m.any() else None
        log(f"engine full loaded: {EF['T']} tris, {len(set(EF['draw'].tolist()))} draws, "
            f"clipped={EC['T']} dropped_neg_rhw={EC['dropped_negative_rhw_raw_tris']}, "
            f"groups={ {g: int(e_group_masks[g].sum()) for g in CLASSES} }")
        full_counts = {}
        for g in CLASSES:
            raw_m = EF["group"] == g
            m = e_group_masks[g]
            dr = EC["draw"][m]
            tx = EC["tex"][m]
            st = EC["state"][m]
            lab = e_labels[m]
            unique_draws = sorted(set(int(v) for v in dr.tolist()))
            draw_sig = {}
            for i in range(len(dr)):
                draw_sig.setdefault(int(dr[i]), (int(tx[i]), tuple(int(v) for v in st[i])))
            sig_states = [v[1] for v in draw_sig.values()]
            state_field_names = ["depth_test", "depth_write", "alpha_blend", "blend_mode",
                                 "cull", "fog", "alpha_test", "zfunc"]
            full_counts[g] = {
                "raw_triangles": int(raw_m.sum()), "clipped_triangles": int(m.sum()),
                "draws": len(unique_draws),
                "unique_textures": int(len(set(int(v) for v in tx.tolist()))),
                "top_textures": dict(Counter(lab.tolist()).most_common(20)),
                "top_texture_handles": dict(Counter(str(int(v)) for v in tx.tolist()).most_common(20)),
                "state_signatures": dict(Counter(str(sig) for sig in draw_sig.values()).most_common(12)),
                "state_field_values": {
                    state_field_names[i]: dict(Counter(str(s[i]) for s in sig_states).most_common())
                    for i in range(8)
                },
                "raw_vertex_xy_bbox": ([float(EF["xy"][raw_m][:, :, 0].min()), float(EF["xy"][raw_m][:, :, 1].min()),
                                        float(EF["xy"][raw_m][:, :, 0].max()), float(EF["xy"][raw_m][:, :, 1].max())]
                                       if raw_m.any() else None),
                "visible_vertex_xy_bbox": ([float(EC["xy"][m][:, :, 0].min()), float(EC["xy"][m][:, :, 1].min()),
                                            float(EC["xy"][m][:, :, 0].max()), float(EC["xy"][m][:, :, 1].max())]
                                           if m.any() else None),
                "raw_z_range": ([float(EF["z"][raw_m].min()), float(EF["z"][raw_m].max())] if raw_m.any() else None),
                "visible_z_range_clamped": ([float(EC["z"][m].min()), float(EC["z"][m].max())] if m.any() else None),
                "raw_rhw_range": ([float(EF["rhw"][raw_m].min()), float(EF["rhw"][raw_m].max())] if raw_m.any() else None),
                "visible_rhw_range": ([float(EC["rhw"][m].min()), float(EC["rhw"][m].max())] if m.any() else None),
                "coverage_any_points": int((e_group_res[g]["hits"] > 0).sum()) if e_group_res[g] is not None else 0,
                "coverage_any_by_region": (band_counts(e_group_res[g]["hits"] > 0, y)
                                           if e_group_res[g] is not None else None),
            }
        full_report = {
            "available": True,
            "path": str(full_path), "sha256": sha256_file(full_path),
            "textures_path": str(tex_path),
            "textures_sha256": sha256_file(tex_path) if tex_path.exists() else None,
            "header": EF["header"], "lw": EF["lw"], "lh": EF["lh"], "frame": EF["frame"],
            "raw_triangles": int(EF["T"]), "clipped_triangles_in_view": int(EC["T"]),
            "clipped_raw_triangles": int(EC["clipped_raw_tris"]),
            "dropped_negative_rhw_raw_tris": int(EC["dropped_negative_rhw_raw_tris"]),
            "draws": int(len(set(EF["draw"].tolist()))),
            "groups": full_counts,
            "all": compare_source(jall_res, eall_res, j_labels, e_labels, x, y),
            "by_class_journal_vs_engine_group": {
                c: compare_source(class_res[c], e_group_res[c],
                                  np.asarray(j_labels, dtype=object)[class_mask[c]],
                                  e_labels[e_group_masks[c]], x, y)
                for c in CLASSES if e_group_res[c] is not None
            },
        }
        full_report["all"]["dump_rows"] = int(EF["T"])
        full_report["all"]["clipped_rows"] = int(EC["T"])
        full_report["legacy_vs_actual_scene_dump"] = compare_source(
            legacy_res, e_group_res["scene"], e_leg_labels, e_labels[e_group_masks["scene"]], x, y)
        log(f"full all counts={full_report['all']['counts']} "
            f"agreement={full_report['all']['coverage_agreement']:.6f} "
            f"z={full_report['all']['both_z_abs_diff']['mean']:.6f}/"
            f"{full_report['all']['both_z_abs_diff']['max']:.6f}")

    report = {
        "schema": 1,
        "tool": "tools/memory_recon/rvx_fullframe_audit.py",
        "note": "pure numeric journal/RVX audit; no image/MAE/SSIM/screenshot read",
        "inputs": {
            "journal_dir": str(a.journal_dir), "drawlist": str(a.drawlist), "slots": str(a.slots),
            "legacy_rvx": str(a.legacy_rvx), "legacy_rvx_sha256": sha256_file(a.legacy_rvx),
            "full_rvx": str(a.full_rvx),
            "journal_stream_sha256": sha256_file(a.journal_dir / "stream.bin"),
            "journal_events_sha256": sha256_file(a.journal_dir / "events.json"),
        },
        "journal_full": journal_full,
        "legacy_scene_only_dump": legacy_full_all,
        "engine_full_dump": full_report,
    }
    a.out_json.parent.mkdir(parents=True, exist_ok=True)
    a.out_json.write_text(json.dumps(report, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    a.out_slots_csv.parent.mkdir(parents=True, exist_ok=True)
    rows = slot_csv_rows(inv["slots"])
    with a.out_slots_csv.open("w", encoding="utf-8", newline="") as f:
        w = csv.DictWriter(f, fieldnames=list(rows[0].keys()))
        w.writeheader()
        w.writerows(rows)
    log(f"wrote {a.out_json} and {a.out_slots_csv}; total {time.time()-t0:.1f}s")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
