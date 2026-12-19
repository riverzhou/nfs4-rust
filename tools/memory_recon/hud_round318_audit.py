#!/usr/bin/env python3
"""Round318 HUD-tail numerical audit (journal hud_tail vs engine actual HUD draws).

Pure numeric inputs only:
  * journal NFS4JSTR stream (via rvx_dense_audit.load_journal)
  * journal drawlist.json (draw ranges, state ids, texture slots)
  * journal shadow slot table (variants_slots.json: dims/FNV/content names)
  * NFS4_FULL_RVX_DUMP TSV + `.textures.tsv` (actual THRASH draw boundary)
No PNG / screenshot / MAE / SSIM / reference image is read.

Journal hud_tail = draws 6989..7403 and is decomposed by data evidence:
  hud_main     6989..7209  pre-mirror HUD panels/font/icons
  hud_mirror   7210..7393  live mirror re-render (viewport-local)
    mirror_sky     7210..7251   sky layers inside the mirror
    mirror_scene   7252..7387   scene batches inside the mirror
    mirror_tail    7388..7391   tail-light glow quads inside the mirror
    mirror_bezel   7392..7393   HUD atlas bezel over the mirror
  hud_start    7394..7403  SetHudFitArea overlay start-light panel
    start_base     7394 (None)
    start_atlas    7395..7402 (slot219, 4 lamps x white/tint)
    start_glow     7403 (slot21, blend preset 104=1)

Engine hud_tail rows are split by the recorded viewport `vx_ox/oy/w/h`:
  engine_main   viewport == (0,0,lw,lh)
  engine_mirror viewport != main (live mirror's own logical rect)

The full-frame audit adds the viewport offset and clips to the viewport.  This
tool additionally reports what happens WITHOUT that offset (mirror-local
geometry would land in the top-left main HUD area), so the viewport handling
can be checked numerically instead of assumed.
"""
from __future__ import annotations

import argparse
import csv
import json
import sys
import time
from collections import Counter, defaultdict
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(ROOT / "tools" / "memory_recon"))
import rvx_dense_audit as da  # noqa: E402
import rvx_fullframe_audit as fa  # noqa: E402

W, H = 3840, 2160
INF = float("inf")

# journal draw ranges [start, end) in hud_tail (6989..7403)
JOURNAL_CLASSES = {
    "hud_main": (6989, 7210),
    "hud_mirror": (7210, 7394),
    "hud_mirror_render": (7210, 7392),
    "hud_bezel": (7392, 7394),
    "hud_start": (7394, 7404),
    "mirror_sky": (7210, 7252),
    "mirror_scene": (7252, 7388),
    "mirror_tail": (7388, 7392),
    "mirror_bezel": (7392, 7394),
    "start_base": (7394, 7395),
    "start_atlas": (7395, 7403),
    "start_glow": (7403, 7404),
}

SLOT_ALIAS = {
    0: "HUD_FONT(slot0)",
    219: "HUD_ATLAS(slot219)",
    21: "GLOW(slot21)",
    16: "GLOW16(slot16)",
    217: "HUD217(slot217)",
}


def log(msg: str) -> None:
    print(f"[hud_round318] {msg}", flush=True)


def jlabel(slot: int, slots: dict) -> str:
    if slot < 0:
        return "white/none"
    if slot in SLOT_ALIAS:
        return SLOT_ALIAS[slot]
    info = slots.get(slot)
    return info["prim"] if info else f"slot{slot}"


def elabel(tex: int, tex_meta: dict, fnv_to_slots: dict, slots: dict) -> str:
    # Font annotate: FFN 640 atlas FNV is a known retail font atlas.
    if tex in tex_meta and tex_meta[tex].get("fnv") == "4776ae5c8183e78e":
        return "FONT640(264x279)"
    # Round318 HUD98-derived start-light atlas (base 4444 quantised): its
    # start-light UV region is RGBA-exact to slot219, the whole-image FNV
    # differs because the per-car overlays / alpha map are not composed.
    if tex in tex_meta and tex_meta[tex].get("fnv") == "86b793a86d300895":
        return "HUD98_4444_BASE(256x256)"
    m = tex_meta.get(tex)
    if m and m.get("fnv") in fnv_to_slots:
        for s in fnv_to_slots[m["fnv"]]:
            if s in SLOT_ALIAS:
                return SLOT_ALIAS[s]
    return fa.engine_tex_label(tex, tex_meta, fnv_to_slots, slots)


def ranges_for(tag: str, a: int, b: int, drawlist: dict, J: dict, slots: dict):
    """Return journal sub-mask + counts for one pre-defined range tag."""
    m = (J["draw"] >= a) & (J["draw"] < b)
    ds = drawlist["draws"][a:b]
    n_draws = len(ds)
    n_draws_geo = sum(1 for d in ds if d["indices"] > 0)
    return {
        "tag": tag, "draw_range": [a, b - 1],
        "draws": n_draws, "draws_with_geometry": n_draws_geo,
        "vertices": int(sum(d["vertices"] for d in ds)),
        "triangles": int(m.sum()),
        "drawlist_triangles": int(sum(d["indices"] // 3 for d in ds)),
    }


def raster_slice(sampler, J, mask):
    if not mask.any():
        return None
    return sampler.raster(J["_screen_xy"][mask], J["z"][mask], J["rhw"][mask])


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--journal-dir", type=Path,
                    default=ROOT / "build/recon/extracted/pairfinal_phase1/journal")
    ap.add_argument("--drawlist", type=Path,
                    default=ROOT / "build/recon/extracted/pairfinal_phase1/journal/drawlist.json")
    ap.add_argument("--slots", type=Path,
                    default=ROOT / "build/recon/agent_round309/variants_slots.json")
    ap.add_argument("--full-rvx", type=Path,
                    default=ROOT / "build/recon/agent_round317/full_run/fullframe_rvx.tsv")
    ap.add_argument("--full-textures", type=Path, default=None)
    ap.add_argument("--out-json", type=Path,
                    default=ROOT / "build/recon/agent_round318/hud_round318_audit.json")
    ap.add_argument("--out-csv-dir", type=Path,
                    default=ROOT / "build/recon/agent_round318")
    ap.add_argument("--cols", type=int, default=240)
    ap.add_argument("--rows", type=int, default=136)
    a = ap.parse_args()

    t0 = time.time()
    slots, fnv_to_slots = fa.load_slots(a.slots)
    for s, info in slots.items():
        da.SLOTS_PRIM[s] = info["prim"]
        da.SLOTS_ACCEPT[s] = tuple(info["names"]) if info["names"] else (info["prim"],)
    drawlist = json.loads(a.drawlist.read_text(encoding="utf-8"))
    J = da.load_journal(a.journal_dir)
    # Draws 7394..7403 happen after `SetHudFitArea {x:480,y:0,w:2880,h:2160}`
    # + BeginOverlayHud: their stream vertices are local to that 2880x2160
    # overlay layer and the renderer applies the +480 viewport offset.  The
    # Round317 audit compared the raw local x against engine framebuffer
    # coordinates; shift them so start lights are compared in screen space.
    j_screen_xy = J["xy"].copy()
    j_overlay = (J["draw"] >= 7394) & (J["draw"] < 7404)
    j_screen_xy[j_overlay, :, 0] += 480.0
    J["_screen_xy"] = j_screen_xy
    x, y = da.grid_points(a.cols, a.rows)
    sampler = da.PointSampler(x, y)
    j_labels_all = np.asarray(
        [jlabel(int(s), slots) for s in J["slot"]], dtype=object)

    # ---- journal classes -------------------------------------------------
    journal = {}
    class_mask = {}
    class_res = {}
    for tag, (lo, hi) in JOURNAL_CLASSES.items():
        m = (J["draw"] >= lo) & (J["draw"] < hi)
        class_mask[tag] = m
        r = raster_slice(sampler, J, m)
        class_res[tag] = r
        info = ranges_for(tag, lo, hi, drawlist, J, slots)
        info["coverage_any_points"] = int((r["hits"] > 0).sum()) if r is not None else 0
        info["coverage_top_points"] = int((r["top_z"][:, 0] < INF).sum()) if r is not None else 0
        if r is not None:
            ti = r["top_i"][:, 0]
            ok = ti >= 0
            info["triangle_materials"] = dict(Counter(
                j_labels_all[m].tolist()).most_common(20))
            info["top_materials"] = dict(Counter(
                j_labels_all[m][ti[ok]].tolist()).most_common(20))
        else:
            info["top_materials"] = {}
        journal[tag] = info

    # journal slot histograms for each top class
    for tag in ("hud_main", "hud_mirror", "hud_start"):
        lo, hi = JOURNAL_CLASSES[tag]
        ds = drawlist["draws"][lo:hi]
        c = Counter()
        for d in ds:
            s = d["texture"]
            c[jlabel(-1 if s is None else int(s), slots)] += 1
        journal[tag]["draws_by_material"] = dict(c.most_common())
        tc = Counter()
        for d in ds:
            s = d["texture"]
            tc[jlabel(-1 if s is None else int(s), slots)] += d["indices"] // 3
        journal[tag]["triangles_by_material"] = dict(tc.most_common())
        journal[tag]["state_ids"] = dict(Counter(d["state_id"] for d in ds).most_common())
        # state field distributions from drawlist snapshots
        kv = {}
        st = drawlist["states"]
        for key in ("4", "13", "14", "21", "104", "106"):
            cnt = Counter(st[d["state_id"]].get(key) for d in ds)
            kv[key] = dict(Counter(str(k) for k in cnt).most_common())
            kv[key] = {str(k): int(v) for k, v in
                       Counter(str(st[d["state_id"]].get(key)) for d in ds).items()}
        journal[tag]["state_key_values"] = kv
        bb = [d["bbox"] for d in ds if d["vertices"] > 0]
        journal[tag]["vertex_bbox_xy"] = [
            min(b[0] for b in bb), min(b[1] for b in bb),
            max(b[2] for b in bb), max(b[3] for b in bb)] if bb else None

    # triangle-level material per top class (exact texture slot split)
    jmat = defaultdict(dict)
    for tag in ("hud_main", "hud_mirror", "hud_start"):
        lo, hi = JOURNAL_CLASSES[tag]
        m = class_mask[tag]
        for lab in sorted(set(j_labels_all[m].tolist())):
            mm = m & (j_labels_all == lab)
            r = sampler.raster(j_screen_xy[mm], J["z"][mm], J["rhw"][mm])
            jmat[tag][lab] = {
                "triangles": int(mm.sum()),
                "coverage_any_points": int((r["hits"] > 0).sum()),
                "coverage_top_points": int((r["top_z"][:, 0] < INF).sum()),
            }
    for tag in jmat:
        for lab, v in jmat[tag].items():
            journal[tag]["triangles_by_material"] = journal[tag].get("triangles_by_material", {})
            # merge triangle counts (already present) with coverage
            journal[tag].setdefault("material_coverage", {})[lab] = v

    # ---- engine full dump ------------------------------------------------
    EF = fa.load_fullframe(a.full_rvx)
    tex_path = a.full_textures or Path(str(a.full_rvx) + ".textures.tsv")
    tex_meta = fa.load_textures(tex_path)
    e_labels_raw = np.asarray(
        [elabel(int(t), tex_meta, fnv_to_slots, slots) for t in EF["tex"]], dtype=object)
    EC = fa.clip_fullframe_to_viewport(EF)
    e_labels = e_labels_raw[EC["src"]]
    evp = EF["viewport"][EC["src"]]
    rvp = EF["viewport"]
    main_vp = (0, 0, EF["lw"], EF["lh"])
    raw_main = np.all(rvp == np.asarray(main_vp), axis=1)
    raw_hud = EF["group"] == "hud_tail"
    raw_main &= raw_hud
    raw_mirror = raw_hud & ~raw_main
    ec_main = np.all(evp == np.asarray(main_vp), axis=1)
    ec_hud = EC["group"] == "hud_tail"
    ec_main &= ec_hud
    ec_mirror = ec_hud & ~ec_main
    ec_all_hud = ec_hud

    eall = sampler.raster(EC["xy"], EC["z"], EC["rhw"])
    e_main_res = sampler.raster(EC["xy"][ec_main], EC["z"][ec_main], EC["rhw"][ec_main])
    e_mirror_res = sampler.raster(EC["xy"][ec_mirror], EC["z"][ec_mirror], EC["rhw"][ec_mirror])

    engine = {
        "header": EF["header"], "raw_triangles": int(EF["T"]),
        "raw_draws": int(len(set(EF["draw"].tolist()))),
        "clipped_triangles_in_view": int(EC["T"]),
        "clipped_raw_triangles": int(EC["clipped_raw_tris"]),
        "dropped_negative_rhw_raw_tris": int(EC["dropped_negative_rhw_raw_tris"]),
        "main_viewport": list(main_vp),
        "raw": {}, "clipped": {},
    }

    def raw_stats(mask):
        dr = EF["draw"][mask]
        tx = e_labels_raw[mask]
        txh = EF["tex"][mask]
        st = EF["state"][mask]
        vp = EF["viewport"][mask]
        dd = {}
        for i in range(len(dr)):
            dd.setdefault(int(dr[i]), (int(txh[i]), tuple(int(v) for v in st[i])))
        return {
            "triangles": int(mask.sum()),
            "draws": len(dd),
            "unique_textures": int(len(set(tx.tolist()))),
            "top_materials": dict(Counter(tx.tolist()).most_common(20)),
            "state_signatures": dict(Counter(str(v) for v in dd.values()).most_common(12)),
            "z_range": [float(EF["z"][mask].min()), float(EF["z"][mask].max())] if mask.any() else None,
            "rhw_range": [float(EF["rhw"][mask].min()), float(EF["rhw"][mask].max())] if mask.any() else None,
            "xy_bbox": ([float(EF["xy"][mask][:, :, 0].min()), float(EF["xy"][mask][:, :, 1].min()),
                         float(EF["xy"][mask][:, :, 0].max()), float(EF["xy"][mask][:, :, 1].max())]
                        if mask.any() else None),
        }

    def clipped_stats(mask):
        dr = EC["draw"][mask]
        tx = e_labels[mask]
        txh = EC["tex"][mask]
        st = EC["state"][mask]
        dd = {}
        for i in range(len(dr)):
            dd.setdefault(int(dr[i]), (int(txh[i]), tuple(int(v) for v in st[i])))
        r = sampler.raster(EC["xy"][mask], EC["z"][mask], EC["rhw"][mask]) if mask.any() else None
        return {
            "triangles": int(mask.sum()),
            "draws": len(dd),
            "draw_range": [int(min(dd)), int(max(dd))] if dd else None,
            "unique_textures": int(len(set(tx.tolist()))),
            "top_materials": dict(Counter(tx.tolist()).most_common(20)),
            "state_signatures": dict(Counter(str(v) for v in dd.values()).most_common(12)),
            "z_range_clamped": [float(EC["z"][mask].min()), float(EC["z"][mask].max())] if mask.any() else None,
            "rhw_range": [float(EC["rhw"][mask].min()), float(EC["rhw"][mask].max())] if mask.any() else None,
            "xy_bbox": ([float(EC["xy"][mask][:, :, 0].min()), float(EC["xy"][mask][:, :, 1].min()),
                         float(EC["xy"][mask][:, :, 0].max()), float(EC["xy"][mask][:, :, 1].max())]
                        if mask.any() else None),
            "coverage_any_points": int((r["hits"] > 0).sum()) if r is not None else 0,
        }

    for name, mask in (("all", raw_hud),
                       ("main", raw_main), ("mirror", raw_mirror)):
        engine["raw"][name] = raw_stats(mask)
    for name, mask in (("all", ec_all_hud),
                       ("main", ec_main), ("mirror", ec_mirror)):
        engine["clipped"][name] = clipped_stats(mask)
    engine["raw"]["viewports"] = {str(k): int(v) for k, v in
                                  Counter(map(tuple, EF["viewport"].tolist())).items()}
    engine["raw"]["mirror_draws"] = sorted(set(int(v) for v in EF["draw"][~raw_main].tolist()))[:6] + \
        ["..."] + sorted(set(int(v) for v in EF["draw"][~raw_main].tolist()))[-6:]
    engine["raw"]["mirror_draw_range"] = [int(EF["draw"][~raw_main].min()),
                                          int(EF["draw"][~raw_main].max())]
    engine["raw"]["main_before_mirror_draws"] = int(len(set(
        int(v) for v in EF["draw"][raw_main & (EF["draw"] < int(EF["draw"][~raw_main].min()))].tolist())))
    engine["raw"]["main_after_mirror_draws"] = int(len(set(
        int(v) for v in EF["draw"][raw_main & (EF["draw"] > int(EF["draw"][~raw_main].max()))].tolist())))

    # ---- comparisons -----------------------------------------------------
    def cmp(jmask, emask, tag):
        jr = raster_slice(sampler, J, jmask)
        er = sampler.raster(EC["xy"][emask], EC["z"][emask], EC["rhw"][emask])
        jl = j_labels_all[jmask]
        out = fa.compare_source(jr, er, jl, e_labels[emask], x, y)
        out["tag"] = tag
        return out

    comp = {
        "journal_hud_full_vs_engine_hud_full": cmp(
            class_mask["hud_main"] | class_mask["hud_mirror"] | class_mask["hud_start"],
            ec_all_hud, "full"),
        "journal_main_vs_engine_main": cmp(
            class_mask["hud_main"], ec_main, "main"),
        "journal_mirror_vs_engine_mirror": cmp(
            class_mask["hud_mirror"], ec_mirror, "mirror"),
        "journal_start_vs_engine_main": cmp(
            class_mask["hud_start"], ec_main, "start_vs_main"),
        "journal_main_plus_start_vs_engine_main": cmp(
            class_mask["hud_main"] | class_mask["hud_start"], ec_main, "main+start"),
        # Round318 grouping: the bezel draws 7392/7393 happen after the mirror
        # viewport is restored, so they belong to the engine main viewport.
        "journal_mirror_render_vs_engine_mirror": cmp(
            class_mask["hud_mirror_render"], ec_mirror, "mirror_render"),
        "journal_main_bezel_start_vs_engine_main": cmp(
            class_mask["hud_main"] | class_mask["hud_bezel"] | class_mask["hud_start"],
            ec_main, "main+bezel+start"),
    }
    # sub-class comparisons (journal subrange vs engine main/mirror)
    for tag in ("mirror_sky", "mirror_scene", "mirror_tail", "mirror_bezel"):
        comp[f"journal_{tag}_vs_engine_mirror"] = cmp(
            class_mask[tag], ec_mirror, tag)
    for tag in ("start_base", "start_atlas", "start_glow"):
        comp[f"journal_{tag}_vs_engine_main"] = cmp(
            class_mask[tag], ec_main, tag)
    # Round318: depth-test partition.  Journal hud_main is key4=0 for all 221
    # draws while the engine main HUD is mostly key4=1; journal mirror sky is
    # depth off (z~0.19983 pseudo-depth) and mirror scene is depth on.  The
    # top-z comparison mixes depth-off layers, so also compare like-for-like.
    j_depth = np.asarray([
        int(drawlist["states"][drawlist["draws"][int(d)]["state_id"]].get("4", 0))
        for d in J["draw"]
    ])
    e_depth = EC["state"][:, 0]
    comp["journal_mirror_scene_tail_vs_engine_mirror_depth_on"] = cmp(
        class_mask["mirror_scene"] | class_mask["mirror_tail"],
        ec_mirror & (e_depth == 1), "mirror_depth_on")
    comp["journal_mirror_sky_vs_engine_mirror_depth_off"] = cmp(
        class_mask["mirror_sky"], ec_mirror & (e_depth == 0), "mirror_depth_off")
    comp["journal_main_vs_engine_main_depth_off"] = cmp(
        class_mask["hud_main"], ec_main & (e_depth == 0), "main_depth_off")
    comp["journal_main_bezel_start_vs_engine_main_depth_off"] = cmp(
        class_mask["hud_main"] | class_mask["hud_bezel"] | class_mask["hud_start"],
        ec_main & (e_depth == 0), "main_bezel_start_depth_off")
    comp["journal_main_bezel_start_vs_engine_main_depth_on"] = cmp(
        class_mask["hud_main"] | class_mask["hud_bezel"] | class_mask["hud_start"],
        ec_main & (e_depth == 1), "main_bezel_start_depth_on")
    comp["journal_main_state_depth_mix"] = {
        "journal_hud_main_depth_test_0_tris": int((j_depth[class_mask["hud_main"]] == 0).sum()),
        "journal_hud_main_depth_test_1_tris": int((j_depth[class_mask["hud_main"]] == 1).sum()),
        "engine_main_depth_test_0_clipped_tris": int((ec_main & (e_depth == 0)).sum()),
        "engine_main_depth_test_1_clipped_tris": int((ec_main & (e_depth == 1)).sum()),
        "journal_mirror_scene_depth_test_1_tris": int(
            (j_depth[class_mask["mirror_scene"] | class_mask["mirror_tail"]] == 1).sum()),
        "journal_mirror_sky_depth_test_0_tris": int(
            (j_depth[class_mask["mirror_sky"]] == 0).sum()),
        "engine_mirror_depth_test_0_clipped_tris": int((ec_mirror & (e_depth == 0)).sum()),
        "engine_mirror_depth_test_1_clipped_tris": int((ec_mirror & (e_depth == 1)).sum()),
    }
    # journal material groups inside hud_main vs engine main
    comp["journal_main_material_vs_engine_main"] = {}
    for lab in sorted(set(j_labels_all[class_mask["hud_main"]].tolist())):
        jm = class_mask["hud_main"] & (j_labels_all == lab)
        comp["journal_main_material_vs_engine_main"][lab] = cmp(jm, ec_main, lab)

    # ---- viewport-handling checks ---------------------------------------
    # (a) clipped mirror rows stay inside the recorded mirror viewport.
    mir_xy = EC["xy"][ec_mirror]
    vp_mir = np.unique(evp[ec_mirror], axis=0)
    vp_ok = True
    if len(vp_mir) == 1:
        vx, vy, vw, vh = [int(v) for v in vp_mir[0]]
        if len(mir_xy):
            vp_ok = bool(mir_xy[:, :, 0].min() >= vx - 1e-6 and mir_xy[:, :, 0].max() <= vx + vw + 1e-6
                         and mir_xy[:, :, 1].min() >= vy - 1e-6 and mir_xy[:, :, 1].max() <= vy + vh + 1e-6)
    # (b) WITHOUT the viewport offset: mirror-local rows would be treated as
    # main-screen geometry in the top-left [0..940]x[0..308] area.
    raw_mirror_mask = raw_mirror
    raw_local = EF["xy"][raw_mirror_mask].copy()
    raw_res_no_offset = sampler.raster(raw_local, EF["z"][raw_mirror_mask], EF["rhw"][raw_mirror_mask])
    hits_no_offset = raw_res_no_offset["hits"] > 0
    # (c) with offset + clip: engine mirror coverage inside journal mirror bbox
    jm_mirror = class_mask["hud_mirror"]
    jm_cover = (class_res["hud_mirror"]["hits"] > 0)
    em_cover = (e_mirror_res["hits"] > 0)
    overlap = int((jm_cover & em_cover).sum())
    viewport_check = {
        "mirror_raw_rows": int(raw_mirror_mask.sum()),
        "mirror_raw_draws": int(len(set(EF["draw"][raw_mirror_mask].tolist()))),
        "mirror_raw_local_xy_bbox": [float(EF["xy"][raw_mirror_mask][:, :, 0].min()),
                                     float(EF["xy"][raw_mirror_mask][:, :, 1].min()),
                                     float(EF["xy"][raw_mirror_mask][:, :, 0].max()),
                                     float(EF["xy"][raw_mirror_mask][:, :, 1].max())],
        "mirror_recorded_viewport": [int(v) for v in vp_mir[0]] if len(vp_mir) == 1 else
        [list(map(int, r)) for r in vp_mir],
        "unique_mirror_viewports": int(len(vp_mir)),
        "clipped_mirror_rows": int(ec_mirror.sum()),
        "clipped_mirror_xy_bbox": ([float(mir_xy[:, :, 0].min()), float(mir_xy[:, :, 1].min()),
                                    float(mir_xy[:, :, 0].max()), float(mir_xy[:, :, 1].max())]
                                   if len(mir_xy) else None),
        "clipped_mirror_inside_viewport": bool(vp_ok),
        "no_offset_mirror_rows_hitting_main_hud_grid_points": int(hits_no_offset.sum()),
        "no_offset_mirror_top_materials": dict(Counter(
            e_labels_raw[raw_mirror_mask][
                raw_res_no_offset["top_i"][hits_no_offset, 0]].tolist()).most_common(10))
        if hits_no_offset.any() else {},
        "with_offset_clipped_mirror_coverage_points": int(em_cover.sum()),
        "journal_mirror_coverage_points": int(jm_cover.sum()),
        "mirror_coverage_both": int(overlap),
        "mirror_coverage_journal_only": int((jm_cover & ~em_cover).sum()),
        "mirror_coverage_engine_only": int((~jm_cover & em_cover).sum()),
        "with_offset_mirror_xy_bbox": [float(EC["xy"][ec_mirror][:, :, 0].min()),
                                       float(EC["xy"][ec_mirror][:, :, 1].min()),
                                       float(EC["xy"][ec_mirror][:, :, 0].max()),
                                       float(EC["xy"][ec_mirror][:, :, 1].max())],
    }

    # (d) engine main vs engine mirror isolation: main-viewport rows must not
    # cover the mirror rectangle and vice versa (after clipping).
    main_cover = (e_main_res["hits"] > 0)

    report = {
        "schema": 1,
        "tool": "tools/memory_recon/hud_round318_audit.py",
        "note": "pure numeric journal/RVX audit; no image/MAE/SSIM/screenshot read",
        "inputs": {
            "journal_dir": str(a.journal_dir),
            "full_rvx": str(a.full_rvx),
            "full_rvx_sha256": fa.sha256_file(a.full_rvx),
            "textures_sha256": fa.sha256_file(tex_path) if tex_path.exists() else None,
            "journal_stream_sha256": fa.sha256_file(a.journal_dir / "stream.bin"),
            "drawlist_sha256": fa.sha256_file(a.drawlist),
        },
        "grid": {"cols": a.cols, "rows": a.rows, "points": len(x)},
        "journal_overlay_hud_fit_offset_x": 480.0,
        "journal_overlay_hud_fit_draws": [
            int(J["draw"][j_overlay].min()), int(J["draw"][j_overlay].max())],
        "journal_hud_start_raw_vertex_bbox": [
            float(J["xy"][j_overlay][:, :, 0].min()), float(J["xy"][j_overlay][:, :, 1].min()),
            float(J["xy"][j_overlay][:, :, 0].max()), float(J["xy"][j_overlay][:, :, 1].max())],
        "journal_hud_start_screen_vertex_bbox": [
            float(j_screen_xy[j_overlay][:, :, 0].min()), float(j_screen_xy[j_overlay][:, :, 1].min()),
            float(j_screen_xy[j_overlay][:, :, 0].max()), float(j_screen_xy[j_overlay][:, :, 1].max())],
        "journal_classes": journal,
        "journal_material_coverage": jmat,
        "engine": engine,
        "comparisons": comp,
        "viewport_check": viewport_check,
    }
    a.out_json.parent.mkdir(parents=True, exist_ok=True)
    a.out_json.write_text(json.dumps(report, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")

    # ---- CSV artifacts ---------------------------------------------------
    a.out_csv_dir.mkdir(parents=True, exist_ok=True)
    with (a.out_csv_dir / "hud_round318_journal_draws.csv").open("w", encoding="utf-8", newline="") as f:
        w = csv.writer(f)
        w.writerow(["draw", "texture_slot", "material", "state_id", "vertices", "triangles",
                    "bbox_x0", "bbox_y0", "bbox_x1", "bbox_y1", "z_min", "z_max", "rhw_min", "rhw_max",
                    "class", "subclass"])
        for d in drawlist["draws"][6989:7404]:
            di = d["draw"]
            cls = "hud_main" if di < 7210 else ("hud_mirror" if di < 7394 else "hud_start")
            sub = ""
            for tag, (lo, hi) in JOURNAL_CLASSES.items():
                if lo <= di < hi and tag not in ("hud_main", "hud_mirror", "hud_start"):
                    sub = tag
            s = d["texture"]
            w.writerow([di, -1 if s is None else s, jlabel(-1 if s is None else int(s), slots),
                        d["state_id"], d["vertices"], d["indices"] // 3,
                        *[f"{v:.3f}" for v in d["bbox"]],
                        f"{d['z'][0]:.6f}", f"{d['z'][1]:.6f}",
                        f"{d['rhw'][0]:.6f}", f"{d['rhw'][1]:.6f}", cls, sub])

    # engine draw-level summary (clipped rows -> per-draw tuples)
    with (a.out_csv_dir / "hud_round318_engine_hud_draws.csv").open("w", encoding="utf-8", newline="") as f:
        w = csv.writer(f)
        w.writerow(["draw", "viewport", "material", "raw_tris", "clipped_tris",
                    "z_min", "z_max", "rhw_min", "rhw_max",
                    "bbox_x0", "bbox_y0", "bbox_x1", "bbox_y1", "state_depth_test",
                    "state_zwrite", "state_blend", "state_fog", "state_alpha_test"])
        g = defaultdict(lambda: {"raw": 0, "clip": 0, "src": []})
        for i in range(EF["T"]):
            if EF["group"][i] != "hud_tail":
                continue
            g[int(EF["draw"][i])]["raw"] += 1
            g[int(EF["draw"][i])]["src"].append(i)
        by_draw_clip = defaultdict(list)
        for j in range(EC["T"]):
            if EC["group"][j] == "hud_tail":
                by_draw_clip[int(EC["draw"][j])].append(j)
        for di in sorted(g):
            si = g[di]["src"]
            cl = by_draw_clip.get(di, [])
            vp = tuple(int(v) for v in EF["viewport"][si[0]])
            xy = EC["xy"][cl] if cl else EF["xy"][si]
            z = (EC["z"][cl] if cl else EF["z"][si])
            rhw = (EC["rhw"][cl] if cl else EF["rhw"][si])
            st = EF["state"][si[0]]
            tx = int(EF["tex"][si[0]])
            w.writerow([di, f"{vp[0]},{vp[1]},{vp[2]},{vp[3]}", elabel(tx, tex_meta, fnv_to_slots, slots),
                        len(si), len(cl),
                        f"{z[:,0].min():.6f}", f"{z[:,0].max():.6f}",
                        f"{rhw[:,0].min():.6f}", f"{rhw[:,0].max():.6f}",
                        f"{xy[:,:,0].min():.3f}", f"{xy[:,:,1].min():.3f}",
                        f"{xy[:,:,0].max():.3f}", f"{xy[:,:,1].max():.3f}",
                        int(st[0]), int(st[1]), int(st[2]), int(st[5]), int(st[6])])

    log(f"journal hud_main={journal['hud_main']['draws']} draws/{journal['hud_main']['triangles']} tris "
        f"mirror={journal['hud_mirror']['draws']}/{journal['hud_mirror']['triangles']} "
        f"start={journal['hud_start']['draws']}/{journal['hud_start']['triangles']}")
    log(f"engine raw hud_tail={engine['raw']['all']['triangles']} tris/{engine['raw']['all']['draws']} draws; "
        f"main={engine['raw']['main']['triangles']}/{engine['raw']['main']['draws']} "
        f"mirror={engine['raw']['mirror']['triangles']}/{engine['raw']['mirror']['draws']}")
    for k, v in comp.items():
        if isinstance(v, dict) and "counts" in v and ("both" in v or "coverage_agreement" in v):
            zm = v["both_z_abs_diff"]["mean"]
            zx = v["both_z_abs_diff"]["max"]
            log(f"{k}: {v['counts']} agree={v['coverage_agreement']:.6f} "
                f"z={zm if zm is None else round(zm,6)}/{zx if zx is None else round(zx,6)}")
    log(f"viewport_check: {viewport_check['clipped_mirror_inside_viewport']}, "
        f"no-offset mirror hits={viewport_check['no_offset_mirror_rows_hitting_main_hud_grid_points']}")
    log(f"wrote {a.out_json} ({time.time() - t0:.1f}s)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
