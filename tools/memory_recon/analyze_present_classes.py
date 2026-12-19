#!/usr/bin/env python3
"""Report-only class/region-wise diagnosis of the stage-4 final present diff.

This reads:
  * engine PNG from the Round-316 stage-4 final run
    (default build/recon/agent_round316/present_final/present_engine_4k.png),
  * the RenderDoc-present oracle build/recon/journals/pairfinal.rdc_4k.png,
  * the memory journal draw stream/drawlist
    (default build/recon/extracted/pairfinal_phase1/journal),
  * the Round-316 present_compare.json provenance (default next to the PNG).

It rasterizes the NFS4JSTR post-clip triangles in draw order and assigns each
pixel the class of its top journal draw, using the journal state key 4
(depth test on/off; screen-linear z for depth-on draws).  Class ranges are the
stage-4 convention:

    sky   draw 0..99        scene draw 100..6988        hud draw 6989..7403

It then aggregates the RGB differences by class, fixed rectangle, 240-pixel
row/column band, 3x3 macro block and 16x9 tile, and finally checks alpha,
luma, per-channel bias and whether a single global affine/tone mapping could
explain the diff.

POLICY: report-only diagnostic.  DO NOT use these numbers to tune parameters,
shaders, defaults, gamma or blends.  Memory data and the data-level dense
target gate have precedence.  This script never writes the engine/config or
either input PNG; it only reads them and writes JSON/CSV under --out-dir.
"""
from __future__ import annotations

import argparse
import csv
import hashlib
import json
import math
import sys
import time
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
if str(HERE) not in sys.path:
    sys.path.insert(0, str(HERE))
import journal_cover as jc  # noqa: E402

DEFAULT_ENGINE = "build/recon/agent_round316/present_final/present_engine_4k.png"
DEFAULT_ORACLE = "build/recon/journals/pairfinal.rdc_4k.png"
DEFAULT_JOURNAL = "build/recon/extracted/pairfinal_phase1/journal"
DEFAULT_PRESENT_JSON = "build/recon/agent_round316/present_final/present_compare.json"
DEFAULT_OUT = "build/recon/agent_round317"

W, H = 3840, 2160
LUMA = np.array([0.2126, 0.7152, 0.0722], dtype=np.float64)  # Rec.709 luma
CLASS_NAMES = ("sky", "scene", "hud")
CLASS_RANGES = {"sky": [0, 99], "scene": [100, 6988], "hud": [6989, 7403]}


def now_utc() -> str:
    return datetime.now(timezone.utc).isoformat()


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def file_meta(path: Path) -> dict[str, Any]:
    st = path.stat()
    return {
        "path": str(path),
        "resolved": str(path.resolve()),
        "bytes": int(st.st_size),
        "sha256": sha256_file(path),
        "mtime_utc": datetime.fromtimestamp(st.st_mtime, timezone.utc).isoformat(),
    }


def load_rgba_u8(path: Path) -> np.ndarray:
    with Image.open(path) as im:
        if im.format != "PNG":
            raise SystemExit(f"{path}: expected PNG, got {im.format!r}")
        return np.asarray(im.convert("RGBA"), dtype=np.uint8).copy()


def _f(x: Any) -> float:
    return float(x)


def _stats(
    e: np.ndarray,
    o: np.ndarray,
    d: np.ndarray,
    le: np.ndarray,
    lo: np.ndarray,
    total_abs: float,
) -> dict[str, Any]:
    """Stats for flattened RGB arrays e/o (n,3), diff d (n,3), luma le/lo (n,)."""
    n = int(e.shape[0])
    if n == 0:
        return {"pixels": 0}
    ad = np.abs(d)
    abs_sum = ad.sum(axis=0, dtype=np.int64).astype(np.int64)
    signed_sum = d.sum(axis=0, dtype=np.int64).astype(np.int64)
    e_sum = e.sum(axis=0, dtype=np.int64).astype(np.int64)
    o_sum = o.sum(axis=0, dtype=np.int64).astype(np.int64)
    sq = int(np.sum(d.astype(np.int32) ** 2, dtype=np.int64))
    pixmax = ad.max(axis=1)
    diff_pixels = int((pixmax > 0).sum())
    ld = le - lo
    pct = np.percentile(ld, [10.0, 50.0, 90.0])
    return {
        "pixels": n,
        "pixel_pct_frame": _f(100.0 * n / (W * H)),
        "pixel_pct": _f(100.0 * n / (W * H)),
        "error_share_pct": _f(100.0 * float(abs_sum.sum()) / total_abs) if total_abs else 0.0,
        "engine_mean_rgb": [float(x) for x in (e_sum / n)],
        "oracle_mean_rgb": [float(x) for x in (o_sum / n)],
        "signed_bias_rgb": [float(x) for x in (signed_sum / n)],
        "mae_rgb": float(abs_sum.sum() / (3 * n)),
        "mae_per_channel_rgb": [float(x) for x in (abs_sum / n)],
        "rmse_rgb": float(math.sqrt(sq / (3 * n))),
        "max_abs_rgb": int(pixmax.max()),
        "different_pixels_rgb": diff_pixels,
        "different_percent_rgb": float(100.0 * diff_pixels / n),
        "positive_fraction_rgb": [float(x) for x in ((d > 0).sum(axis=0) / n)],
        "luma_engine_mean": float(le.mean()),
        "luma_oracle_mean": float(lo.mean()),
        "luma_signed_bias": float(ld.mean()),
        "luma_abs_diff_mean": float(np.abs(ld).mean()),
        "luma_diff_p10": float(pct[0]),
        "luma_diff_p50": float(pct[1]),
        "luma_diff_p90": float(pct[2]),
    }


def _mask_stats(mask: np.ndarray, E: np.ndarray, O: np.ndarray,
                D: np.ndarray, LE: np.ndarray, LO: np.ndarray,
                total_abs: float) -> dict[str, Any]:
    return _stats(E[mask], O[mask], D[mask], LE[mask], LO[mask], total_abs)


def _slice_stats(sl: Any, E: np.ndarray, O: np.ndarray,
                 D: np.ndarray, LE: np.ndarray, LO: np.ndarray,
                 total_abs: float) -> dict[str, Any]:
    return _stats(
        E[sl].reshape(-1, 3), O[sl].reshape(-1, 3), D[sl].reshape(-1, 3),
        LE[sl].reshape(-1), LO[sl].reshape(-1), total_abs,
    )


def class_of_draw(di: int) -> int:
    return 0 if di < 100 else (2 if di >= 6989 else 1)


def rasterize_journal(journal_dir: Path, skip_from_draw: int | None = None) -> tuple[np.ndarray, dict[str, Any], dict[str, Any]]:
    """Depth-aware last-covering journal draw per pixel (draw id or -1)."""
    w, h, draws, _meta = jc.load_journal(journal_dir)
    dl = json.loads((journal_dir / "drawlist.json").read_text(encoding="utf-8"))
    if (w, h) != (W, H):
        raise SystemExit(f"journal is {w}x{h}, expected {W}x{H}")
    if dl.get("frame") != 1455 or dl.get("draws_total") != 7404 or len(draws) != 7404:
        raise SystemExit("journal is not the expected pairfinal frame1455 / 7404 draws")
    states = dl["states"]
    state_of = [states[d["state_id"]] for d in dl["draws"]]
    top = np.full((h, w), -1, dtype=np.int32)
    zbuf = np.ones((h, w), dtype=np.float32)
    tris_used = 0
    depth_draws = 0
    depth_off_draws = 0
    for di, (vs, idx, _tint) in enumerate(draws):
        if skip_from_draw is not None and di >= skip_from_draw:
            continue
        if len(idx) == 0:
            continue
        depth_on = int(state_of[di].get("4", 0)) == 1
        if depth_on:
            depth_draws += 1
        else:
            depth_off_draws += 1
        for k in range(0, len(idx) - 2, 3):
            tri = idx[k:k + 3]
            if max(tri) >= len(vs):
                continue
            a, b, c = vs[tri[0]], vs[tri[1]], vs[tri[2]]
            x0, y0, z0 = a[0], a[1], a[2]
            x1, y1, z1 = b[0], b[1], b[2]
            x2, y2, z2 = c[0], c[1], c[2]
            den = (y1 - y2) * (x0 - x2) + (x2 - x1) * (y0 - y2)
            if abs(den) < 1e-12:
                continue
            ix0 = max(0, int(math.ceil(min(x0, x1, x2) - 0.5)))
            ix1 = min(w - 1, int(math.floor(max(x0, x1, x2) - 0.5)))
            iy0 = max(0, int(math.ceil(min(y0, y1, y2) - 0.5)))
            iy1 = min(h - 1, int(math.floor(max(y0, y1, y2) - 0.5)))
            if ix0 > ix1 or iy0 > iy1:
                continue
            xs = (np.arange(ix0, ix1 + 1, dtype=np.float32) + 0.5)[None, :]
            ys = (np.arange(iy0, iy1 + 1, dtype=np.float32) + 0.5)[:, None]
            inv = np.float32(1.0 / den)
            w0 = ((y1 - y2) * (xs - x2) + (x2 - x1) * (ys - y2)) * inv
            w1 = ((y2 - y0) * (xs - x2) + (x0 - x2) * (ys - y2)) * inv
            w2 = 1.0 - w0 - w1
            mask = (w0 >= 0) & (w1 >= 0) & (w2 >= 0)
            if not mask.any():
                continue
            sub = top[iy0:iy1 + 1, ix0:ix1 + 1]
            if depth_on:
                zsub = zbuf[iy0:iy1 + 1, ix0:ix1 + 1]
                z = w0 * z0 + w1 * z1 + w2 * z2
                m2 = mask & (z < zsub)
                if m2.any():
                    sub[m2] = di
                    zsub[m2] = z[m2]
            else:
                sub[mask] = di
            tris_used += 1
    return top, dl, {
        "journal_frame": int(dl["frame"]),
        "journal_draws": int(dl["draws_total"]),
        "tris_used": int(tris_used),
        "depth_on_draws": int(depth_draws),
        "depth_off_draws": int(depth_off_draws),
        "pixels_uncovered": int((top < 0).sum()),
    }


def _csv_write(path: Path, rows: list[dict[str, Any]], fields: list[str]) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("w", encoding="utf-8", newline="") as fh:
        w = csv.DictWriter(fh, fieldnames=fields, extrasaction="ignore")
        w.writeheader()
        for r in rows:
            w.writerow(r)


def _fit(x: np.ndarray, y: np.ndarray, stride: int = 7) -> dict[str, Any]:
    x = np.asarray(x, dtype=np.float64).ravel()
    y = np.asarray(y, dtype=np.float64).ravel()
    if x.size > 200000:
        x = x[::stride]
        y = y[::stride]
    a, b = np.polyfit(x, y, 1)
    pred = a * x + b
    resid = np.abs(y - pred)
    ss_tot = float(((y - y.mean()) ** 2).sum())
    r2 = float(1.0 - ((y - pred) ** 2).sum() / ss_tot) if ss_tot > 0 else None
    return {
        "slope": float(a),
        "intercept": float(b),
        "r2": r2,
        "residual_mae": float(resid.mean()),
        "original_mae": float(np.abs(y - x).mean()),
        "samples_used": int(x.size),
        "sample_stride": int(stride),
    }


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--engine-png", type=Path, default=ROOT / DEFAULT_ENGINE)
    ap.add_argument("--oracle-png", type=Path, default=ROOT / DEFAULT_ORACLE)
    ap.add_argument("--journal-dir", type=Path, default=ROOT / DEFAULT_JOURNAL)
    ap.add_argument("--present-json", type=Path, default=ROOT / DEFAULT_PRESENT_JSON)
    ap.add_argument("--out-dir", type=Path, default=ROOT / DEFAULT_OUT)
    ap.add_argument("--no-csv", action="store_true")
    ap.add_argument(
        "--history", action="append", default=[], metavar="LABEL=PATH",
        help="append older present_class_stats.json snapshots for a before/after class table",
    )
    args = ap.parse_args(argv)

    t0 = time.time()
    args.out_dir.mkdir(parents=True, exist_ok=True)
    if not args.engine_png.is_file() or not args.oracle_png.is_file():
        raise SystemExit("engine/oracle PNG missing")
    if not (args.journal_dir / "stream.bin").is_file():
        raise SystemExit(f"journal stream missing under {args.journal_dir}")

    E_u8 = load_rgba_u8(args.engine_png)
    O_u8 = load_rgba_u8(args.oracle_png)
    if E_u8.shape != (H, W, 4) or O_u8.shape != (H, W, 4):
        raise SystemExit(f"unexpected image shapes: engine {E_u8.shape} oracle {O_u8.shape}")
    E = E_u8.astype(np.int16)
    O = O_u8.astype(np.int16)
    D = E[..., :3] - O[..., :3]  # int16, safe abs below
    absD = np.abs(D).astype(np.int16)
    total_abs = float(absD.sum(dtype=np.int64))
    LE = (E_u8[..., :3].astype(np.float64) @ LUMA).astype(np.float32)
    LO = (O_u8[..., :3].astype(np.float64) @ LUMA).astype(np.float32)
    alpha_diff = np.abs(E[..., 3] - O[..., 3])

    present_meta: dict[str, Any] | None = None
    if args.present_json.is_file():
        pj = json.loads(args.present_json.read_text(encoding="utf-8"))
        present_meta = {
            "path": str(args.present_json),
            "sha256": sha256_file(args.present_json),
            "status": pj.get("status"),
            "stage4_report_eligible": pj.get("stage4_report_eligible"),
            "diagnostic_only": pj.get("diagnostic_only"),
            "is_3840x2160": pj.get("is_3840x2160"),
            "gate": {k: pj.get("gate", {}).get(k) for k in ("status", "passed", "returncode", "script", "checked_utc")},
            "engine_png_sha256": pj.get("engine_png", {}).get("sha256"),
            "vulkan_png_sha256": pj.get("vulkan_png", {}).get("sha256"),
            "comparison_key_values": {k: pj.get("comparison", {}).get(k) for k in (
                "mae_rgb_8bit", "mae_rgba_8bit", "max_abs_rgb", "max_abs_rgba",
                "different_pixels_rgb", "different_percent_rgb", "mse_rgb_8bit",
                "psnr_rgb_db", "alpha_only_diff_pixels", "rgb_exact", "rgba_exact",
            )},
        }

    top, drawlist, raster_meta = rasterize_journal(args.journal_dir)
    # same rasterizer with HUD draws (>=6989) omitted: what journal scene/sky
    # is underneath translucent HUD-main panels?  Used only for the extra
    # "HUD main transparent panel under-scene" attribution below.
    top_underlay, _, _ = rasterize_journal(args.journal_dir, skip_from_draw=6989)
    cls = np.where(top < 100, 0, np.where(top < 6989, 1, 2)).astype(np.int8)
    if raster_meta["pixels_uncovered"]:
        cls = np.where(top < 0, -1, cls).astype(np.int8)

    # ---- global / class / region stats ----
    global_stats = _stats(
        E_u8[..., :3].reshape(-1, 3), O_u8[..., :3].reshape(-1, 3),
        D.reshape(-1, 3), LE.reshape(-1), LO.reshape(-1), total_abs,
    )
    global_stats["alpha_diff_max"] = int(alpha_diff.max())
    global_stats["alpha_diff_pixels"] = int((alpha_diff > 0).sum())
    global_stats["alpha_engine_unique"] = [int(v) for v in np.unique(E_u8[..., 3])]
    global_stats["alpha_oracle_unique"] = [int(v) for v in np.unique(O_u8[..., 3])]

    class_stats: list[dict[str, Any]] = []
    class_masks = {"sky": cls == 0, "scene": cls == 1, "hud": cls == 2}
    for name in CLASS_NAMES:
        m = class_masks[name]
        s = _mask_stats(m, E[..., :3], O[..., :3], D, LE, LO, total_abs)
        s.update({"class": name, "draw_range": CLASS_RANGES[name]})
        class_stats.append(s)
    if raster_meta["pixels_uncovered"]:
        m = cls == -1
        s = _mask_stats(m, E[..., :3], O[..., :3], D, LE, LO, total_abs)
        s.update({"class": "uncovered", "draw_range": None})
        class_stats.append(s)

    regions_spec = [
        ("full", 0, 0, W, H),
        ("top_strip_y0_120", 0, 0, W, 120),
        ("interior_y120_2040", 0, 120, W, 2040),
        ("bottom_strip_y2040_2160", 0, 2040, W, 2160),
        ("center_4x3_x480_3360", 480, 0, 3360, H),
        ("left_bar_x0_480", 0, 0, 480, H),
        ("right_bar_x3360_3840", 3360, 0, W, H),
    ]
    def sl_of(x0: int, y0: int, x1: int, y1: int) -> Any:
        return np.s_[y0:y1, x0:x1]

    def class_shares(sl: Any) -> dict[str, float]:
        cc = cls[sl]
        return {
            "class_sky_pct": float(100.0 * (cc == 0).mean()),
            "class_scene_pct": float(100.0 * (cc == 1).mean()),
            "class_hud_pct": float(100.0 * (cc == 2).mean()),
        }

    regions: list[dict[str, Any]] = []
    for name, x0, y0, x1, y1 in regions_spec:
        sl = sl_of(x0, y0, x1, y1)
        s = _slice_stats(sl, E[..., :3], O[..., :3], D, LE, LO, total_abs)
        s.update(class_shares(sl))
        s.update({"name": name, "x0": x0, "y0": y0, "x1": x1, "y1": y1})
        regions.append(s)

    bands = []
    for r in range(9):
        y0, y1 = r * 240, (r + 1) * 240
        sl = sl_of(0, y0, W, y1)
        s = _slice_stats(sl, E[..., :3], O[..., :3], D, LE, LO, total_abs)
        s.update(class_shares(sl))
        s.update({"row": r, "y0": y0, "y1": y1})
        bands.append(s)
    cols = []
    for c in range(16):
        x0, x1 = c * 240, (c + 1) * 240
        sl = sl_of(x0, 0, x1, H)
        s = _slice_stats(sl, E[..., :3], O[..., :3], D, LE, LO, total_abs)
        s.update(class_shares(sl))
        s.update({"col": c, "x0": x0, "x1": x1})
        cols.append(s)

    macro = []
    for r in range(3):
        for c in range(3):
            x0, y0 = c * 1280, r * 720
            sl = sl_of(x0, y0, x0 + 1280, y0 + 720)
            s = _slice_stats(sl, E[..., :3], O[..., :3], D, LE, LO, total_abs)
            s.update(class_shares(sl))
            s.update({"macro_row": r, "macro_col": c, "x0": x0, "y0": y0, "x1": x0 + 1280, "y1": y0 + 720})
            macro.append(s)

    # class x fixed-region breakdown
    class_region = []
    for name, x0, y0, x1, y1 in regions_spec:
        base = np.zeros((H, W), dtype=bool)
        base[y0:y1, x0:x1] = True
        for cn in CLASS_NAMES:
            m = base & class_masks[cn]
            s = _mask_stats(m, E[..., :3], O[..., :3], D, LE, LO, total_abs)
            if s["pixels"] == 0:
                continue
            s.update({"region": name, "class": cn, "x0": x0, "y0": y0, "x1": x1, "y1": y1})
            class_region.append(s)

    # one concrete local fact worth keeping machine-readable: the top 120 rows
    # are entirely top-covered by sky draw 0 in the journal, but oracle is black.
    top_sky_mask = cls[:120, :] == 0
    top_sky_vals = O_u8[:120, :, :3][top_sky_mask]
    top_sky_engine = E_u8[:120, :, :3][top_sky_mask]
    special_checks = {
        "top_strip_sky": {
            "pixels": int(top_sky_mask.sum()),
            "unique_top_draws": [int(x) for x in np.unique(top[:120, :][top_sky_mask])],
            "oracle_unique_rgb": [[int(v) for v in row] for row in np.unique(top_sky_vals, axis=0)],
            "oracle_unique_rgb_count": int(len(np.unique(top_sky_vals, axis=0))),
            "engine_mean_rgb": [float(x) for x in top_sky_engine.mean(axis=0)],
            "engine_min_rgb": [int(x) for x in top_sky_engine.min(axis=0)],
            "engine_max_rgb": [int(x) for x in top_sky_engine.max(axis=0)],
        }
    }

    # 240x240 tiles
    tile_size = 240
    tiles: list[dict[str, Any]] = []
    pixerr = absD.sum(axis=2, dtype=np.int64)
    for r in range(9):
        for c in range(16):
            x0, y0 = c * tile_size, r * tile_size
            sl = sl_of(x0, y0, x0 + tile_size, y0 + tile_size)
            s = _slice_stats(sl, E[..., :3], O[..., :3], D, LE, LO, total_abs)
            cc = cls[sl]
            s.update({
                "row": r, "col": c, "x": x0, "y": y0, "w": tile_size, "h": tile_size,
                "class_sky_pct": float(100.0 * (cc == 0).mean()),
                "class_scene_pct": float(100.0 * (cc == 1).mean()),
                "class_hud_pct": float(100.0 * (cc == 2).mean()),
                "luma_engine_mean": float(LE[sl].mean()),
                "luma_oracle_mean": float(LO[sl].mean()),
            })
            tiles.append(s)
    tiles_by_mae = sorted(tiles, key=lambda t: -t["mae_rgb"])
    tiles_by_err = sorted(tiles, key=lambda t: -t["error_share_pct"])
    tile_err = np.array([t["error_share_pct"] for t in tiles_by_err])
    tile_concentration = {
        "tiles": len(tiles),
        "tiles_with_any_rgb_diff": int(sum(1 for t in tiles if t["different_pixels_rgb"] > 0)),
        "top1_error_share_pct": float(tile_err[:1].sum()),
        "top5_error_share_pct": float(tile_err[:5].sum()),
        "top10_error_share_pct": float(tile_err[:10].sum()),
        "top14_error_share_pct": float(tile_err[:14].sum()),
        "top20_error_share_pct": float(tile_err[:20].sum()),
        "top36_error_share_pct": float(tile_err[:36].sum()),
        "top72_error_share_pct": float(tile_err[:72].sum()),
    }

    # ---- scene texture-slot aggregation by top journal draw ----
    tex_arr = np.array([(-1 if d["texture"] is None else int(d["texture"])) for d in drawlist["draws"]], dtype=np.int32)
    scene_tex_top = np.full((H, W), -2, dtype=np.int32)
    scene_tex_top[cls == 1] = tex_arr[np.clip(top[cls == 1], 0, len(tex_arr) - 1)]
    tex_rows: list[dict[str, Any]] = []
    for t in np.unique(scene_tex_top):
        if t == -2:
            continue
        m = scene_tex_top == t
        s = _mask_stats(m, E[..., :3], O[..., :3], D, LE, LO, total_abs)
        s["texture_slot"] = None if int(t) < 0 else int(t)
        tex_rows.append(s)
    tex_rows.sort(key=lambda x: -x["error_share_pct"])
    top10_tex_err = float(sum(x["error_share_pct"] for x in tex_rows[:10]))

    # ---- top journal draws by error share ----
    valid_top = top >= 0
    top_weight = np.bincount(top[valid_top].ravel(), weights=pixerr[valid_top].ravel().astype(np.float64), minlength=7404)
    top_count = np.bincount(top[valid_top].ravel(), minlength=7404)
    draw_rows = []
    for di in np.flatnonzero(top_count):
        di_int = int(di)
        n = int(top_count[di])
        r = drawlist["draws"][di_int]
        draw_rows.append({
            "draw": di_int,
            "class": CLASS_NAMES[class_of_draw(di_int)],
            "texture_slot": r["texture"],
            "pixels": n,
            "pixel_pct_frame": float(100.0 * n / (W * H)),
            "error_share_pct": float(100.0 * float(top_weight[di]) / total_abs),
            "mae_rgb": float(top_weight[di] / (3.0 * n)),
            "bbox": r.get("bbox"),
            "state_id": r.get("state_id"),
        })
    draw_rows.sort(key=lambda x: -x["error_share_pct"])
    draw_top20: list[dict[str, Any]] = []
    for dr in draw_rows[:20]:
        di = dr["draw"]
        s = _mask_stats(top == di, E[..., :3], O[..., :3], D, LE, LO, total_abs)
        s.update({"draw": di, "class": dr["class"], "texture_slot": dr["texture_slot"],
                  "bbox": dr["bbox"], "state_id": dr["state_id"]})
        draw_top20.append(s)

    # ---- explicit subgroups (sky parts, HUD parts, mirror viewport, rival car slots) ----
    # These labels are journal-structure definitions (draw ranges / top texture
    # slots), not visual heuristics.  Round319/320 focus: where is the residual
    # 60% diff / MAE 7.53: mirror, rival, sky panorama/cloud, HUD, material?
    depth_on_draw = np.array([
        int(drawlist["states"][d["state_id"]].get("4", 0)) == 1
        for d in drawlist["draws"]
    ], dtype=bool)
    depth_top = depth_on_draw[np.clip(top, 0, len(depth_on_draw) - 1)]
    rival_mask = (cls == 1) & (scene_tex_top >= 209) & (scene_tex_top <= 216)
    mirror_mask = (top >= 7210) & (top <= 7391)
    subgroups: list[dict[str, Any]] = []

    def add_subgroup(name: str, mask: np.ndarray, extra: dict[str, Any] | None = None,
                     draw_pred: Any = None) -> dict[str, Any]:
        s = _mask_stats(mask, E[..., :3], O[..., :3], D, LE, LO, total_abs)
        s["name"] = name
        if extra:
            s.update(extra)
        if s["pixels"] > 0:
            selected = draw_rows if draw_pred is None else [dr for dr in draw_rows if draw_pred(dr)]
            s["top_draws"] = [
                {k: dr[k] for k in ("draw", "class", "texture_slot", "pixels",
                                    "pixel_pct_frame", "error_share_pct", "mae_rgb", "bbox")}
                for dr in selected[:8]
            ]
        subgroups.append(s)
        return s

    for name, lo, hi in [
        ("sky_draw0_backdrop", 0, 0),
        ("sky_upper_untextured_1_15", 1, 15),
        ("sky_slot205_cloud_16_73", 16, 73),
        ("sky_lower_untextured_74_89", 74, 89),
        ("sky_panorama_90_99", 90, 99),
        ("hud_main_6989_7209", 6989, 7209),
        ("hud_mirror_7210_7391", 7210, 7391),
        ("hud_bezel_7392_7393", 7392, 7393),
        ("hud_start_7394_7403", 7394, 7403),
    ]:
        add_subgroup(name, (top >= lo) & (top <= hi),
                     {"draw_lo": lo, "draw_hi": hi},
                     lambda dr, lo=lo, hi=hi: lo <= dr["draw"] <= hi)

    mirror_rect_mask = np.zeros((H, W), dtype=bool)
    mirror_rect_mask[14:311, 1380:2245] = True
    add_subgroup("mirror_viewport_rect_1380_14_865_297", mirror_rect_mask,
                 {"x0": 1380, "y0": 14, "x1": 2245, "y1": 311,
                  "note": "journal mirror draws 7210..7391 union bbox is (1380,14)-(2245,311); identical mask here"},
                 lambda dr: 7210 <= dr["draw"] <= 7391)
    add_subgroup("hud_mirror_depth_on", mirror_mask & depth_top,
                 {"draw_lo": 7210, "draw_hi": 7391, "journal_state4": 1},
                 lambda dr: 7210 <= dr["draw"] <= 7391 and bool(depth_on_draw[dr["draw"]]))
    add_subgroup("hud_mirror_depth_off", mirror_mask & ~depth_top,
                 {"draw_lo": 7210, "draw_hi": 7391, "journal_state4": 0},
                 lambda dr: 7210 <= dr["draw"] <= 7391 and not bool(depth_on_draw[dr["draw"]]))
    top_strip_mask = np.zeros((H, W), dtype=bool)
    top_strip_mask[:120, :] = True
    add_subgroup("mirror_top_strip_y0_120", mirror_mask & top_strip_mask,
                 {"draw_lo": 7210, "draw_hi": 7391, "y0": 0, "y1": 120},
                 lambda dr: 7210 <= dr["draw"] <= 7391)
    add_subgroup("mirror_below_y120", mirror_mask & ~top_strip_mask,
                 {"draw_lo": 7210, "draw_hi": 7391, "y0": 120, "y1": 311},
                 lambda dr: 7210 <= dr["draw"] <= 7391)
    add_subgroup("scene_rival_tex_209_216", rival_mask,
                 {"texture_slots": [209, 210, 211, 212, 213, 214, 215, 216]},
                 lambda dr: dr["class"] == "scene" and dr["texture_slot"] in range(209, 217))
    add_subgroup("scene_nonrival", (cls == 1) & ~rival_mask,
                 {"note": "scene class minus rival textures 209..216"},
                 lambda dr: dr["class"] == "scene" and dr["texture_slot"] not in range(209, 217))
    add_subgroup("scene_nonrival_excl_tex125",
                 (cls == 1) & ~rival_mask & (scene_tex_top != 125),
                 {"note": "scene class minus rival textures 209..216 and minus tex125"},
                 lambda dr: dr["class"] == "scene" and dr["texture_slot"] not in range(209, 217)
                 and dr["texture_slot"] != 125)
    add_subgroup("scene_trb_179_182", (cls == 1) & (scene_tex_top >= 179) & (scene_tex_top <= 182),
                 {"texture_slots": [179, 180, 181, 182]},
                 lambda dr: dr["class"] == "scene" and dr["texture_slot"] in range(179, 183))
    static_uv_slots = (122, 158, 110, 167, 114, 111, 131, 132)
    add_subgroup("scene_static_uv_named_8slots",
                 (cls == 1) & np.isin(scene_tex_top, static_uv_slots),
                 {"texture_slots": list(static_uv_slots),
                  "content_names": ["OVR1", "SHDD", "GRB1", "SN5A", "INF2", "GRC1", "RN01", "RN03"]},
                 lambda dr: dr["class"] == "scene" and dr["texture_slot"] in static_uv_slots)
    add_subgroup("scene_tex125", (cls == 1) & (scene_tex_top == 125),
                 {"texture_slot": 125}, lambda dr: dr["texture_slot"] == 125)

    # ---- HUD main translucent panel: what is underneath? ----
    hud_main_mask = (top >= 6989) & (top <= 7209)
    under_cls = np.where(top_underlay < 100, 0, np.where(top_underlay < 6989, 1, -1))

    def _pixel_err_share(mask: np.ndarray) -> float:
        return float(100.0 * float(absD[mask].sum(dtype=np.int64)) / total_abs)

    hud_underlay: dict[str, Any] = {
        "note": "top_underlay = same journal rasterizer with HUD draws >=6989 omitted; shows what sky/scene sits under translucent HUD-main panels",
        "hud_main_pixels": int(hud_main_mask.sum()),
        "hud_main_error_share_pct": _pixel_err_share(hud_main_mask),
        "underlay_classes": {},
        "top_underlay_draws": [],
        "top_hud_main_draws": [],
    }
    for k, name in ((0, "sky"), (1, "scene"), (-1, "none")):
        m = hud_main_mask & (under_cls == k)
        hud_underlay["underlay_classes"][name] = {
            "pixels": int(m.sum()),
            "error_share_pct": _pixel_err_share(m),
        }
    if hud_main_mask.any():
        uids = top_underlay[hud_main_mask]
        upe = pixerr[hud_main_mask]
        w = np.bincount(uids, weights=upe.astype(np.float64), minlength=7404)
        c = np.bincount(uids, minlength=7404)
        for i in np.argsort(w)[::-1][:15]:
            i = int(i)
            if w[i] <= 0:
                continue
            hud_underlay["top_underlay_draws"].append({
                "draw": i,
                "texture_slot": None if tex_arr[i] < 0 else int(tex_arr[i]),
                "pixels": int(c[i]),
                "error_share_pct": float(100.0 * w[i] / total_abs),
            })
        for di in [dr["draw"] for dr in draw_rows if 6989 <= dr["draw"] <= 7209][:5]:
            mm = hud_main_mask & (top == di)
            entry: dict[str, Any] = {
                "draw": int(di),
                "pixels": int(mm.sum()),
                "error_share_pct": _pixel_err_share(mm),
                "underlay_class_px_err_pct": [],
            }
            for k, name in ((0, "sky"), (1, "scene"), (-1, "none")):
                sub = mm & (under_cls == k)
                entry["underlay_class_px_err_pct"].append([name, int(sub.sum()), _pixel_err_share(sub)])
            uu = top_underlay[mm]
            uupe = pixerr[mm]
            if uu.size:
                ww = np.bincount(uu, weights=uupe.astype(np.float64), minlength=7404)
                cc = np.bincount(uu, minlength=7404)
                entry["top_underlay_draws"] = [
                    {
                        "draw": int(i),
                        "texture_slot": None if tex_arr[i] < 0 else int(tex_arr[i]),
                        "pixels": int(cc[i]),
                        "error_share_pct": float(100.0 * ww[i] / total_abs),
                    }
                    for i in np.argsort(ww)[::-1][:6] if ww[i] > 0
                ]
            hud_underlay["top_hud_main_draws"].append(entry)

    # ---- alpha / luma / gamma-linear numerical checks ----
    luma_bins = []
    edges = [0, 16, 32, 48, 64, 80, 96, 112, 128, 144, 160, 192, 224, 256]
    for lo_v, hi_v in zip(edges[:-1], edges[1:]):
        m = (LO >= lo_v) & (LO < hi_v)
        s = _mask_stats(m, E[..., :3], O[..., :3], D, LE, LO, total_abs)
        if s["pixels"] == 0:
            continue
        s.update({"oracle_luma_lo": int(lo_v), "oracle_luma_hi": int(hi_v)})
        luma_bins.append(s)

    affine_global = []
    for c, cn in enumerate("RGB"):
        fit = _fit(O_u8[..., c], E_u8[..., c])
        fit.update({"channel": cn, "scope": "all_pixels"})
        affine_global.append(fit)
    affine_luma = _fit(LO, LE)
    affine_luma.update({"scope": "all_pixels", "metric": "rec709_luma"})
    affine_class: list[dict[str, Any]] = []
    for cn in CLASS_NAMES:
        m = class_masks[cn]
        for c, ch in enumerate("RGB"):
            fit = _fit(O_u8[..., c][m], E_u8[..., c][m])
            fit.update({"channel": ch, "scope": f"class:{cn}"})
            affine_class.append(fit)
        fit = _fit(LO[m], LE[m])
        fit.update({"channel": "luma", "scope": f"class:{cn}"})
        affine_class.append(fit)

    # ---- assemble/write ----
    report: dict[str, Any] = {
        "schema": 1,
        "tool": "tools/memory_recon/analyze_present_classes.py",
        "created_utc": now_utc(),
        "policy": {
            "report_only": True,
            "tuning_allowed": False,
            "note": "Present-class diagnostic for locating data-level next work; never select parameters/shaders/gamma from these numbers.",
        },
        "inputs": {
            "engine_png": file_meta(args.engine_png),
            "oracle_png": file_meta(args.oracle_png),
            "journal_dir": str(args.journal_dir),
            "present_compare_json": present_meta,
        },
        "method": {
            "class_rule": {"sky": "journal draw 0..99", "scene": "journal draw 100..6988", "hud": "journal draw 6989..7403"},
            "classifier": "NFS4JSTR post-clip Rvx rasterization at pixel centres; draw order; journal state key 4==1 uses screen-linear z against a z-buffer, depth-off draws overwrite in order; no alpha-test/transparency emulation",
            "limitation": "class = top covering journal draw class, not a proof of final retail pixel visibility (alpha test/blend/scissor not emulated); use for regional attribution only",
            "raster": raster_meta,
            "luma": "Rec.709 Y' = 0.2126 R + 0.7152 G + 0.0722 B on 8-bit encoded RGB; no linearization",
            "alpha": "RGBA PNG alpha channel; compared directly",
        },
        "global": global_stats,
        "classes": class_stats,
        "special_checks": special_checks,
        "regions": regions,
        "class_by_region": class_region,
        "bands_y240": bands,
        "cols_x240": cols,
        "macro_3x3": macro,
        "tile_stats": {
            "tile_size": tile_size, "grid_cols": 16, "grid_rows": 9,
            "concentration": tile_concentration,
            "worst_by_mae": tiles_by_mae[:20],
            "best_by_mae": sorted(tiles, key=lambda t: t["mae_rgb"])[:10],
            "all": tiles,
        },
        "scene_textures": {
            "top10_error_share_pct": top10_tex_err,
            "texture_slot_None_pixels": next((r["pixels"] for r in tex_rows if r["texture_slot"] is None), 0),
            "rows": tex_rows,
        },
        "top_draws": {
            "top20_by_error_share": draw_top20,
            "top10_error_share_pct": float(sum(x["error_share_pct"] for x in draw_rows[:10])),
        },
        "subgroups": subgroups,
        "hud_main_underlay": hud_underlay,
        "luma_bins": luma_bins,
        "affine_fits": {
            "global_rgb": affine_global,
            "global_luma": affine_luma,
            "by_class": affine_class,
            "note": "E ~= slope*O + intercept over 8-bit encoded values; a low R2 / small residual improvement rejects a single global affine/tone mapping as the explanation. Diagnostic only; never use slope/intercept to tune.",
        },
        "alpha": {
            "engine_unique": [int(v) for v in np.unique(E_u8[..., 3])],
            "oracle_unique": [int(v) for v in np.unique(O_u8[..., 3])],
            "max_abs_alpha_diff": int(alpha_diff.max()),
            "pixels_alpha_diff": int((alpha_diff > 0).sum()),
        },
    }

    history: list[dict[str, Any]] = []
    for spec in args.history:
        if "=" not in spec:
            raise SystemExit(f"--history expects LABEL=PATH, got {spec!r}")
        label, hp_s = spec.split("=", 1)
        hp = Path(hp_s)
        if not hp.is_file():
            raise SystemExit(f"--history file missing: {hp}")
        hd = json.loads(hp.read_text(encoding="utf-8"))
        h_classes: dict[str, Any] = {}
        for cs in hd.get("classes", []):
            h_classes[cs.get("class", "?")] = {
                k: cs.get(k) for k in (
                    "pixels", "pixel_pct", "error_share_pct", "mae_rgb",
                    "signed_bias_rgb", "luma_signed_bias", "luma_abs_diff_mean",
                    "different_percent_rgb", "engine_mean_rgb", "oracle_mean_rgb",
                )
            }
        history.append({
            "label": label,
            "path": str(hp),
            "sha256": sha256_file(hp),
            "created_utc": hd.get("created_utc"),
            "engine_png_sha256": hd.get("inputs", {}).get("engine_png", {}).get("sha256"),
            "global": {k: hd.get("global", {}).get(k) for k in (
                "mae_rgb", "different_percent_rgb", "signed_bias_rgb",
                "luma_signed_bias", "luma_abs_diff_mean", "max_abs_rgb",
            )},
            "classes": h_classes,
            "top_textures": [
                {k: t.get(k) for k in ("texture_slot", "pixels", "error_share_pct", "mae_rgb")}
                for t in hd.get("scene_textures", {}).get("rows", [])[:10]
            ],
            "top_draws": [
                {k: t.get(k) for k in ("draw", "class", "texture_slot", "pixels", "error_share_pct")}
                for t in hd.get("top_draws", {}).get("top20_by_error_share", [])[:10]
            ],
            "worst_tiles": [
                {k: t.get(k) for k in ("row", "col", "mae_rgb", "error_share_pct", "class_sky_pct", "class_scene_pct", "class_hud_pct")}
                for t in hd.get("tile_stats", {}).get("worst_by_mae", [])[:5]
            ],
        })
    report["history_comparison"] = history

    out_json = args.out_dir / "present_class_stats.json"
    out_json.write_text(json.dumps(report, indent=1, ensure_ascii=False, allow_nan=False) + "\n", encoding="utf-8")

    if not args.no_csv:
        _csv_write(args.out_dir / "present_class_tiles.csv", tiles, [
            "row", "col", "x", "y", "pixels", "class_sky_pct", "class_scene_pct", "class_hud_pct",
            "mae_rgb", "signed_bias_rgb", "luma_signed_bias", "luma_abs_diff_mean",
            "luma_engine_mean", "luma_oracle_mean", "error_share_pct", "different_percent_rgb",
            "engine_mean_rgb", "oracle_mean_rgb",
        ])
        _csv_write(args.out_dir / "present_class_bands_y240.csv", bands, [
            "row", "y0", "y1", "pixels", "class_sky_pct", "class_scene_pct", "class_hud_pct",
            "mae_rgb", "signed_bias_rgb", "luma_signed_bias", "luma_abs_diff_mean",
            "error_share_pct", "different_percent_rgb", "engine_mean_rgb", "oracle_mean_rgb",
        ])
        _csv_write(args.out_dir / "present_class_class_region.csv", class_region, [
            "region", "class", "x0", "y0", "x1", "y1", "pixels", "pixel_pct_frame", "error_share_pct",
            "mae_rgb", "signed_bias_rgb", "luma_signed_bias", "luma_abs_diff_mean",
            "different_percent_rgb", "engine_mean_rgb", "oracle_mean_rgb",
        ])
        _csv_write(args.out_dir / "present_class_scene_textures.csv", tex_rows, [
            "texture_slot", "pixels", "pixel_pct_frame", "error_share_pct", "mae_rgb",
            "signed_bias_rgb", "luma_signed_bias", "luma_abs_diff_mean", "different_percent_rgb",
            "engine_mean_rgb", "oracle_mean_rgb", "mae_per_channel_rgb",
        ])
        _csv_write(args.out_dir / "present_class_top_draws.csv", draw_rows, [
            "draw", "class", "texture_slot", "pixels", "pixel_pct_frame", "error_share_pct",
            "mae_rgb", "bbox", "state_id",
        ])
        _csv_write(args.out_dir / "present_class_subgroups.csv", subgroups, [
            "name", "pixels", "pixel_pct_frame", "error_share_pct", "mae_rgb",
            "signed_bias_rgb", "luma_signed_bias", "luma_abs_diff_mean",
            "different_percent_rgb", "engine_mean_rgb", "oracle_mean_rgb",
        ])
        if history:
            hist_rows = []
            for h in history:
                for cn in CLASS_NAMES:
                    cs = h["classes"].get(cn)
                    if not cs:
                        continue
                    hist_rows.append({
                        "label": h["label"], "class": cn,
                        **{k: cs.get(k) for k in (
                            "pixels", "pixel_pct", "error_share_pct", "mae_rgb",
                            "signed_bias_rgb", "luma_signed_bias",
                            "luma_abs_diff_mean", "different_percent_rgb",
                        )},
                        "global_mae_rgb": h["global"].get("mae_rgb"),
                        "global_different_percent_rgb": h["global"].get("different_percent_rgb"),
                    })
            _csv_write(args.out_dir / "present_class_history_classes.csv", hist_rows, [
                "label", "class", "pixels", "pixel_pct", "error_share_pct", "mae_rgb",
                "signed_bias_rgb", "luma_signed_bias", "luma_abs_diff_mean",
                "different_percent_rgb", "global_mae_rgb", "global_different_percent_rgb",
            ])

    # concise console summary
    print(f"present class diagnostic: {W}x{H}")
    print(f"engine: {args.engine_png} sha256={report['inputs']['engine_png']['sha256']}")
    print(f"oracle: {args.oracle_png} sha256={report['inputs']['oracle_png']['sha256']}")
    if present_meta:
        print(f"present_compare: gate={present_meta['gate'].get('status')} eligible={present_meta['stage4_report_eligible']}")
    print(f"global: MAE={global_stats['mae_rgb']:.6f} signed={np.round(global_stats['signed_bias_rgb'],3).tolist()} "
          f"luma_signed={global_stats['luma_signed_bias']:.3f} alpha_diff_max={global_stats['alpha_diff_max']}")
    for s in class_stats:
        print(f"class {s['class']:9s}: pixels={s['pixels']:7d} ({s['pixel_pct']:.2f}%) err_share={s['error_share_pct']:.2f}% "
              f"MAE={s['mae_rgb']:.3f} signed={np.round(s['signed_bias_rgb'],2).tolist()} luma_signed={s['luma_signed_bias']:+.2f}")
    for s in tex_rows[:10]:
        print(f"scene tex {str(s['texture_slot']):>4s}: px={s['pixels']:7d} ({s['pixel_pct_frame']:.2f}%) err_share={s['error_share_pct']:.2f}% "
              f"MAE={s['mae_rgb']:.2f} signed={np.round(s['signed_bias_rgb'],1).tolist()}")
    print(f"top10 texture error share: {top10_tex_err:.2f}%")
    for nm in (
        "sky_slot205_cloud_16_73", "sky_panorama_90_99",
        "hud_main_6989_7209", "hud_mirror_7210_7391", "hud_bezel_7392_7393",
        "hud_start_7394_7403", "hud_mirror_depth_on", "hud_mirror_depth_off",
        "scene_rival_tex_209_216", "scene_nonrival", "scene_tex125",
    ):
        s = next((x for x in subgroups if x["name"] == nm), None)
        if s is None:
            continue
        if s["pixels"] == 0:
            print(f"subgroup {nm}: pixels=0")
        else:
            print(f"subgroup {nm}: px={s['pixels']} ({s['pixel_pct_frame']:.2f}%) err_share={s['error_share_pct']:.2f}% "
                  f"MAE={s['mae_rgb']:.2f} signed={np.round(s['signed_bias_rgb'],1).tolist()}")
    print(f"report: {out_json}  ({time.time()-t0:.1f}s)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
