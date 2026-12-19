#!/usr/bin/env python3
"""Stage-4 present comparison: independent engine frame vs same-frame Vulkan present.

This is the *last* stage-4 report, never a parameter search.

Order of operations
-------------------
1. Run ``bash scripts/check_stage4_dense.sh --mode target`` first.  The dense
   target gate reads memory-derived numeric JSON only (RVX/journal), no image.
2. If that gate is not PASS (FAIL, SKIP/exit 0 without a PASS line, or ERROR),
   refuse with exit code 3 *before opening either PNG*.  ``--diagnostic-only``
   explicitly overrides the refusal and records a clearly non-gating report.
3. Only then read the two PNGs.  ``ENGINE_PNG`` is the independent engine
   screenshot (``nfs4 --config configs/state_bridge_grid.yaml ... --screenshot``);
   ``VULKAN_PNG`` is the true retail Vulkan present saved from RenderDoc
   (``build/recon/journals/pairfinal.rdc_4k.png``).  A memory_replay product
   (``*.replay.png`` / ``*memory_oracle*``) or an in-process driver live PNG
   (``*.mfs.live.png``) is refused by filename class unless explicitly allowed.
4. Report metadata, RGB/RGBA MAE, max channel difference, exact/changed pixel
   counts, error histogram, threshold counts, per-channel errors, PSNR_rgb,
   bounding box / row-column extents and tile statistics as JSON (``--json``).

Policy
------
* These numbers are report-only final verification; never use them to choose
  parameters, shaders, defaults or algorithms.  Memory data wins on conflict.
* The tool never edits the engine, the config or either input image.  It only
  writes the optional JSON report (and creates its parent directory).
* ``stage4_report_eligible`` is true only when the target gate was PASS at this
  invocation, ``--diagnostic-only`` was not used, both images decoded, and the
  PNG size is the stage-4 3840x2160.

Exit codes
----------
0  comparison completed (only eligible when ``stage4_report_eligible`` is true)
1  ``--self-test`` failure
2  usage / missing input / unreadable PNG
3  refused: target dense gate is not PASS (and not --diagnostic-only)
4  image dimension mismatch (comparison cannot be done)
5  refused: Vulkan input filename class looks like replay/driver-live/engine,
   not a RenderDoc present capture (override only with
   --allow-non-present-vulkan-input)

Example
-------
    python tools/memory_recon/stage4_present_compare.py \
        build/recon/agent_round315/present_engine_4k.png \
        build/recon/journals/pairfinal.rdc_4k.png \
        --json build/recon/agent_round315/present_compare.json

Self-test (synthetic PNGs only, no real/reference image is opened):
    python tools/memory_recon/stage4_present_compare.py --self-test
"""
from __future__ import annotations

import argparse
import hashlib
import json
import math
import os
import shutil
import subprocess
import sys
import tempfile
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
DEFAULT_GATE_SCRIPT = ROOT / "scripts" / "check_stage4_dense.sh"
EXPECTED_SIZE = (3840, 2160)
SCHEMA = 1
TOOL = "tools/memory_recon/stage4_present_compare.py"

# Filename classes.  These are heuristics to stop the classic confusion between
# a real RenderDoc present PNG and a memory_replay / driver-live / engine PNG;
# they do not replace the provenance files documented in the prep report.
VULKAN_CLASS_PRESENT = "renderdoc_present_png"
VULKAN_CLASS_REPLAY = "memory_replay_product"
VULKAN_CLASS_DRIVER_LIVE = "in_process_driver_live_png"
VULKAN_CLASS_ENGINE = "engine_like_png"
VULKAN_CLASS_UNKNOWN = "unknown"
UNSAFE_VULKAN_CLASSES = {
    VULKAN_CLASS_REPLAY,
    VULKAN_CLASS_DRIVER_LIVE,
    VULKAN_CLASS_ENGINE,
}

POLICY = {
    "purpose": "stage-4 final report / regression evidence only",
    "tuning_allowed": False,
    "rule": (
        "Memory data and the data-level target gate have precedence; never use "
        "these pixel numbers to choose parameters, shaders or defaults."
    ),
    "order": "dense target gate PASS first, same-frame Vulkan present compare last",
}


def now_utc() -> str:
    return datetime.now(timezone.utc).isoformat()


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def find_bash() -> str:
    override = os.environ.get("STAGE4_PRESENT_BASH") or os.environ.get("STAGE4_TEST_BASH")
    if override:
        return override
    if os.name == "nt":
        for env_key in ("ProgramFiles", "ProgramFiles(x86)"):
            base = os.environ.get(env_key)
            if not base:
                continue
            for rel in ("Git/bin/bash.exe", "Git/usr/bin/bash.exe"):
                candidate = Path(base) / rel
                if candidate.is_file():
                    return str(candidate)
    found = shutil.which("bash")
    if found:
        return found
    raise RuntimeError("bash not found; set STAGE4_PRESENT_BASH")


def run_target_gate(gate_script: Path, bash: str) -> dict[str, Any]:
    """Run the numeric dense target gate and classify PASS/FAIL/SKIP/ERROR.

    check_stage4_dense.sh exits 0 on SKIP (missing audit JSON), so exit code 0
    alone is NOT treated as PASS: the PASS line printed by the wrapper is
    required as well.
    """
    script = gate_script if gate_script.is_absolute() else (ROOT / gate_script)
    script = script.resolve()
    cmd = [bash, script.as_posix(), "--mode", "target"]
    try:
        p = subprocess.run(
            cmd,
            cwd=str(ROOT),
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            encoding="utf-8",
            errors="replace",
            timeout=300,
        )
        rc = p.returncode
        out = p.stdout or ""
        err = p.stderr or ""
    except Exception as exc:  # noqa: BLE001 - recorded in the report
        rc = None
        out = ""
        err = f"{type(exc).__name__}: {exc}"
    text = out + "\n" + err
    if rc == 0 and "stage4 dense numeric gate: PASS" in text:
        status = "PASS"
    elif rc == 0 and "SKIP stage4 dense numeric gate" in text:
        status = "SKIP"
    elif rc == 1 or "stage4 dense numeric gate: FAIL" in text:
        status = "FAIL"
    else:
        status = "ERROR"
    return {
        "script": script.as_posix(),
        "mode": "target",
        "command": cmd,
        "returncode": rc,
        "status": status,
        "passed": status == "PASS",
        "stdout": out[-12000:],
        "stderr": err[-4000:],
        "stdout_sha256": hashlib.sha256(out.encode("utf-8", "replace")).hexdigest(),
        "checked_utc": now_utc(),
        "note": (
            "Numeric dense gate (RVX/journal) only; no image is read by the gate. "
            "Exit 0 with SKIP is not PASS."
        ),
    }


def classify_vulkan_input(path: Path) -> str:
    name = path.name.lower()
    if ".rdc_4k.png" in name or name == "retail_4k.png":
        return VULKAN_CLASS_PRESENT
    if (
        ".replay." in name
        or name.endswith(".replay.png")
        or "memory_oracle" in name
        or "_replay" in name
    ):
        return VULKAN_CLASS_REPLAY
    if ".mfs.live." in name or (name.endswith(".live.png") and ".mfs" in name):
        return VULKAN_CLASS_DRIVER_LIVE
    if "stage3_" in name or "engine" in name or "stage4_engine" in name:
        return VULKAN_CLASS_ENGINE
    return VULKAN_CLASS_UNKNOWN


def file_meta(path: Path) -> dict[str, Any]:
    st = path.stat()
    return {
        "path": str(path),
        "resolved": str(path.resolve()),
        "bytes": int(st.st_size),
        "sha256": sha256_file(path),
        "mtime_utc": datetime.fromtimestamp(st.st_mtime, timezone.utc).isoformat(),
    }


def load_rgba_png(path: Path) -> tuple[dict[str, Any], np.ndarray]:
    """Return (metadata, uint8 HxWx4 RGBA array).  Reads pixels only here."""
    meta = file_meta(path)
    with Image.open(path) as im:
        meta.update(
            {
                "format": im.format,
                "mode": im.mode,
                "width": int(im.size[0]),
                "height": int(im.size[1]),
                "n_frames": int(getattr(im, "n_frames", 1)),
                "info_keys": sorted(str(k) for k in im.info.keys()),
            }
        )
        if im.format != "PNG":
            raise ValueError(f"{path}: expected PNG, got {im.format!r}")
        arr = np.asarray(im.convert("RGBA"), dtype=np.uint8).copy()
    meta["rgba_sha256"] = hashlib.sha256(arr.tobytes()).hexdigest()
    return meta, arr


def _diff_histogram(counts_0_255: np.ndarray) -> dict[str, int]:
    c = counts_0_255
    return {
        "0": int(c[0]),
        "1": int(c[1]),
        "2-3": int(c[2:4].sum()),
        "4-7": int(c[4:8].sum()),
        "8-15": int(c[8:16].sum()),
        "16-31": int(c[16:32].sum()),
        "32-63": int(c[32:64].sum()),
        "64-127": int(c[64:128].sum()),
        "128-255": int(c[128:256].sum()),
    }


def _tile_stats(
    drgb: np.ndarray, pixmax_rgb: np.ndarray, tile_size: int, max_tiles: int = 12
) -> dict[str, Any]:
    h, w = pixmax_rgb.shape
    abs_sum = drgb.sum(axis=2, dtype=np.int32)
    tiles: list[dict[str, Any]] = []
    grid_cols = (w + tile_size - 1) // tile_size
    grid_rows = (h + tile_size - 1) // tile_size
    for ty in range(grid_rows):
        y0 = ty * tile_size
        y1 = min(y0 + tile_size, h)
        for tx in range(grid_cols):
            x0 = tx * tile_size
            x1 = min(x0 + tile_size, w)
            px = pixmax_rgb[y0:y1, x0:x1]
            npx = int(px.size)
            tiles.append(
                {
                    "col": tx,
                    "row": ty,
                    "x": x0,
                    "y": y0,
                    "w": int(x1 - x0),
                    "h": int(y1 - y0),
                    "pixels": npx,
                    "mean_abs_rgb_8bit": float(abs_sum[y0:y1, x0:x1].mean() / 3.0),
                    "max_abs_rgb": int(px.max()),
                    "different_pixels_rgb": int((px > 0).sum()),
                }
            )
    worst = sorted(
        tiles,
        key=lambda t: (-t["mean_abs_rgb_8bit"], -t["max_abs_rgb"], -t["different_pixels_rgb"]),
    )[:max_tiles]
    return {
        "tile_size": int(tile_size),
        "grid_cols": int(grid_cols),
        "grid_rows": int(grid_rows),
        "tiles": int(len(tiles)),
        "tiles_with_any_rgb_diff": int(sum(1 for t in tiles if t["different_pixels_rgb"] > 0)),
        "worst_by_mean_abs_rgb": worst,
    }


def compare_rgba(a: np.ndarray, b: np.ndarray, tile_size: int) -> dict[str, Any]:
    """Numeric RGB/RGBA diff report (no SSIM; no thresholds/gates on pixels)."""
    if a.shape != b.shape:
        raise ValueError(f"shape mismatch: {a.shape} vs {b.shape}")
    h, w = int(a.shape[0]), int(a.shape[1])
    n = h * w
    a16 = a.astype(np.int16)
    b16 = b.astype(np.int16)
    d = np.abs(a16 - b16)  # uint8 -> int16 before subtraction: no wraparound
    drgb = d[..., :3]
    pixmax_rgb = drgb.max(axis=2)
    pixmax_rgba = d.max(axis=2)
    any_rgb = pixmax_rgb > 0
    any_rgba = pixmax_rgba > 0
    cnt_rgb = np.bincount(pixmax_rgb.ravel(), minlength=256).astype(np.int64)
    cnt_rgba = np.bincount(pixmax_rgba.ravel(), minlength=256).astype(np.int64)

    diff_rgb = int(any_rgb.sum())
    diff_rgba = int(any_rgba.sum())
    alpha_only = int((~any_rgb & any_rgba).sum())
    rows_any = np.flatnonzero(any_rgb.any(axis=1))
    cols_any = np.flatnonzero(any_rgb.any(axis=0))
    bbox = (
        [int(cols_any[0]), int(rows_any[0]), int(cols_any[-1]), int(rows_any[-1])]
        if diff_rgb
        else None
    )
    sq_rgb = int(np.sum(drgb.astype(np.int32) ** 2, dtype=np.int64))
    mse_rgb = float(sq_rgb / (n * 3))
    psnr = float(10.0 * math.log10((255.0 * 255.0) / mse_rgb)) if mse_rgb > 0 else None
    pct = np.percentile(pixmax_rgb, [50.0, 90.0, 99.0, 99.9, 100.0]) if n else []

    per_channel = [float(x) for x in d.mean(axis=(0, 1))]
    return {
        "units": "8-bit channel values (0..255); RGB metrics exclude alpha",
        "width": w,
        "height": h,
        "pixels": n,
        "mae_rgb_8bit": float(drgb.mean()),
        "mae_rgba_8bit": float(d.mean()),
        "mae_per_channel_rgba": {
            "R": per_channel[0],
            "G": per_channel[1],
            "B": per_channel[2],
            "A": per_channel[3],
        },
        "max_abs_rgb": int(pixmax_rgb.max()),
        "max_abs_rgba": int(pixmax_rgba.max()),
        "different_pixels_rgb": diff_rgb,
        "different_percent_rgb": float(100.0 * diff_rgb / n),
        "different_pixels_rgba": diff_rgba,
        "different_percent_rgba": float(100.0 * diff_rgba / n),
        "alpha_only_diff_pixels": alpha_only,
        "rgb_exact": bool(diff_rgb == 0),
        "rgba_exact": bool(diff_rgba == 0),
        "mse_rgb_8bit": mse_rgb,
        "psnr_rgb_db": psnr,
        "max_channel_diff_rgb_percentiles": {
            "p50": float(pct[0]),
            "p90": float(pct[1]),
            "p99": float(pct[2]),
            "p99.9": float(pct[3]),
            "max": float(pct[4]),
        },
        "pixel_max_channel_diff_histogram_rgb": _diff_histogram(cnt_rgb),
        "pixel_max_channel_diff_histogram_rgba": _diff_histogram(cnt_rgba),
        "rgb_pixels_with_max_channel_diff_gt": {
            "0": int(cnt_rgb[1:].sum()),
            "1": int(cnt_rgb[2:].sum()),
            "3": int(cnt_rgb[4:].sum()),
            "7": int(cnt_rgb[8:].sum()),
            "15": int(cnt_rgb[16:].sum()),
            "31": int(cnt_rgb[32:].sum()),
            "63": int(cnt_rgb[64:].sum()),
            "127": int(cnt_rgb[128:].sum()),
        },
        "rgb_diff_bbox_xyxy_inclusive": bbox,
        "rows_with_rgb_diff": int(rows_any.size),
        "cols_with_rgb_diff": int(cols_any.size),
        "tile_stats": _tile_stats(drgb, pixmax_rgb, tile_size),
    }


def write_json(path: Path | None, obj: dict[str, Any]) -> None:
    if path is None:
        return
    path = path if path.is_absolute() else (Path.cwd() / path)
    path.parent.mkdir(parents=True, exist_ok=True)
    tmp = path.with_name(path.name + ".tmp")
    tmp.write_text(
        json.dumps(obj, indent=1, ensure_ascii=False, allow_nan=False) + "\n",
        encoding="utf-8",
    )
    tmp.replace(path)


def base_report(diagnostic_only: bool) -> dict[str, Any]:
    return {
        "schema": SCHEMA,
        "tool": TOOL,
        "created_utc": now_utc(),
        "diagnostic_only": bool(diagnostic_only),
        "stage4_report_eligible": False,
        "policy": POLICY,
    }


def print_gate_line(gate: dict[str, Any]) -> None:
    print(
        "data target gate (before any image): "
        f"{gate['status']} rc={gate['returncode']} ({gate['script']} --mode target)"
    )


def summary_lines(report: dict[str, Any]) -> list[str]:
    lines: list[str] = []
    prefix = "DIAGNOSTIC ONLY (not stage-4 exit evidence): " if report["diagnostic_only"] else ""
    lines.append(f"{prefix}status={report.get('status')} stage4_report_eligible={report['stage4_report_eligible']}")
    gate = report.get("gate")
    if gate:
        lines.append(f"gate: {gate['status']} rc={gate['returncode']}")
    for key in ("engine_png", "vulkan_png"):
        m = report.get(key)
        if isinstance(m, dict):
            lines.append(
                f"{key}: {m.get('width')}x{m.get('height')} bytes={m.get('bytes')} "
                f"sha256={m.get('sha256')} class={m.get('class', '-')}"
            )
    cmp_ = report.get("comparison")
    if cmp_:
        lines.append(
            "RGB: mae_8bit={:.9f} max_abs={} diff_pixels={} ({:.6f}%) rgb_exact={} psnr_db={}".format(
                cmp_["mae_rgb_8bit"],
                cmp_["max_abs_rgb"],
                cmp_["different_pixels_rgb"],
                cmp_["different_percent_rgb"],
                cmp_["rgb_exact"],
                "None" if cmp_["psnr_rgb_db"] is None else f"{cmp_['psnr_rgb_db']:.6f}",
            )
        )
        lines.append(
            "RGBA: mae_8bit={:.9f} max_abs={} diff_pixels={} ({:.6f}%) rgba_exact={} alpha_only_diff_pixels={}".format(
                cmp_["mae_rgba_8bit"],
                cmp_["max_abs_rgba"],
                cmp_["different_pixels_rgba"],
                cmp_["different_percent_rgba"],
                cmp_["rgba_exact"],
                cmp_["alpha_only_diff_pixels"],
            )
        )
        lines.append(
            f"RGB diff bbox(x0,y0,x1,y1)={cmp_['rgb_diff_bbox_xyxy_inclusive']} "
            f"rows={cmp_['rows_with_rgb_diff']} cols={cmp_['cols_with_rgb_diff']} "
            f"tiles_with_diff={cmp_['tile_stats']['tiles_with_any_rgb_diff']}/{cmp_['tile_stats']['tiles']}"
        )
    for note in report.get("notes", []):
        lines.append(f"note: {note}")
    return lines


def _input_error_report(args: argparse.Namespace, gate: dict[str, Any], message: str) -> dict[str, Any]:
    report = base_report(args.diagnostic_only)
    report.update({"status": "error", "stage4_report_eligible": False, "gate": gate, "error": message})
    return report


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(
        description=__doc__.split("\n\n")[0],
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog="\n".join(__doc__.split("\n")),
    )
    ap.add_argument("engine_png", nargs="?", type=Path, help="independent engine --screenshot PNG (3840x2160)")
    ap.add_argument("vulkan_png", nargs="?", type=Path, help="true Vulkan present PNG (pairfinal.rdc_4k.png)")
    ap.add_argument("--json", type=Path, help="write the numeric report JSON here")
    ap.add_argument(
        "--diagnostic-only",
        action="store_true",
        help="when the target gate is not PASS, still record numbers but mark them non-gating",
    )
    ap.add_argument(
        "--gate-script",
        type=Path,
        default=DEFAULT_GATE_SCRIPT,
        help="numeric dense gate script (default: scripts/check_stage4_dense.sh)",
    )
    ap.add_argument("--bash", default=None, help="bash executable (default: auto-detect / $STAGE4_PRESENT_BASH)")
    ap.add_argument("--tile-size", type=int, default=240, help="tile edge in pixels for tile statistics (default 240)")
    ap.add_argument(
        "--allow-non-present-vulkan-input",
        action="store_true",
        help="allow a Vulkan input whose filename class is not a RenderDoc present PNG (diagnostic only)",
    )
    ap.add_argument("--self-test", action="store_true", help="run synthetic-PNG self-tests and exit")
    args = ap.parse_args(argv)

    if args.self_test:
        return self_test()
    if args.engine_png is None or args.vulkan_png is None:
        ap.error("engine_png and vulkan_png are required (or use --self-test)")
    if args.tile_size <= 0:
        ap.error("--tile-size must be > 0")

    # ---- 1) numeric target gate FIRST; no image is touched before this ----
    try:
        bash = args.bash or find_bash()
        gate = run_target_gate(args.gate_script, bash)
    except Exception as exc:  # noqa: BLE001
        gate = {
            "script": str(args.gate_script),
            "mode": "target",
            "command": None,
            "returncode": None,
            "status": "ERROR",
            "passed": False,
            "stdout": "",
            "stderr": f"{type(exc).__name__}: {exc}",
            "note": "could not invoke the dense target gate",
        }
    print_gate_line(gate)

    if not gate["passed"] and not args.diagnostic_only:
        report = base_report(False)
        report.update(
            {
                "status": "refused_gate_not_pass",
                "stage4_report_eligible": False,
                "gate": gate,
                "error": (
                    "Refused before opening any PNG: scripts/check_stage4_dense.sh "
                    "--mode target is not PASS. Finish the memory-data gate first, or "
                    "pass --diagnostic-only for a clearly non-gating record."
                ),
            }
        )
        write_json(args.json, report)
        for line in summary_lines(report):
            print(line)
        print("REFUSED: data-level target gate is not PASS; no pixel comparison performed.")
        return 3

    engine_path = args.engine_png
    vulkan_path = args.vulkan_png
    for label, p in (("engine_png", engine_path), ("vulkan_png", vulkan_path)):
        if not p.is_file():
            report = _input_error_report(args, gate, f"{label} not found: {p}")
            write_json(args.json, report)
            print(f"ERROR: {report['error']}", file=sys.stderr)
            return 2
    if engine_path.resolve() == vulkan_path.resolve():
        report = _input_error_report(args, gate, "engine_png and vulkan_png are the same file")
        write_json(args.json, report)
        print(f"ERROR: {report['error']}", file=sys.stderr)
        return 2

    # ---- 2) refuse obvious non-present Vulkan inputs by filename class ----
    vulkan_class = classify_vulkan_input(vulkan_path)
    unsafe = vulkan_class in UNSAFE_VULKAN_CLASSES
    if unsafe and not args.allow_non_present_vulkan_input:
        report = base_report(args.diagnostic_only)
        report.update(
            {
                "status": "refused_unsafe_vulkan_input",
                "stage4_report_eligible": False,
                "gate": gate,
                "engine_png": str(engine_path),
                "vulkan_png": str(vulkan_path),
                "vulkan_input_class": vulkan_class,
                "error": (
                    f"Vulkan input filename class is {vulkan_class!r}, not a RenderDoc "
                    "present PNG (expected *.rdc_4k.png). A memory_replay / driver-live "
                    "/ engine screenshot is not a present oracle. Refused before opening."
                ),
            }
        )
        write_json(args.json, report)
        for line in summary_lines(report):
            print(line)
        print(f"REFUSED: {vulkan_class} is not a present capture (no pixel comparison performed).")
        return 5

    # ---- 3) read both PNGs only after gate/class checks ----
    notes: list[str] = []
    try:
        engine_meta, engine_arr = load_rgba_png(engine_path)
        vulkan_meta, vulkan_arr = load_rgba_png(vulkan_path)
    except Exception as exc:  # noqa: BLE001
        report = _input_error_report(args, gate, f"PNG read failed: {type(exc).__name__}: {exc}")
        write_json(args.json, report)
        print(f"ERROR: {report['error']}", file=sys.stderr)
        return 2

    engine_meta["class"] = "engine_screenshot_input"
    vulkan_meta["class"] = vulkan_class
    vulkan_meta["class_is_filename_heuristic"] = True
    if vulkan_class == VULKAN_CLASS_UNKNOWN:
        notes.append(
            "vulkan_png filename class is unknown; provenance is not proven by this tool "
            "(expected RenderDoc-present PNG such as pairfinal.rdc_4k.png)."
        )
    if unsafe:
        notes.append(
            f"Vulkan input class {vulkan_class!r} was allowed ONLY by explicit "
            "--allow-non-present-vulkan-input; it is NOT a present oracle."
        )

    if engine_arr.shape != vulkan_arr.shape:
        report = base_report(args.diagnostic_only)
        report.update(
            {
                "status": "error_dimension_mismatch",
                "stage4_report_eligible": False,
                "gate": gate,
                "engine_png": engine_meta,
                "vulkan_png": vulkan_meta,
                "error": f"dimensions differ: engine {engine_meta['width']}x{engine_meta['height']} "
                f"vs vulkan {vulkan_meta['width']}x{vulkan_meta['height']}",
            }
        )
        write_json(args.json, report)
        for line in summary_lines(report):
            print(line)
        print(f"ERROR: {report['error']}", file=sys.stderr)
        return 4

    size_from_meta = (engine_meta["width"], engine_meta["height"])
    is_4k = size_from_meta == EXPECTED_SIZE
    if not is_4k:
        notes.append(
            f"image size {size_from_meta[0]}x{size_from_meta[1]} is not the stage-4 "
            f"{EXPECTED_SIZE[0]}x{EXPECTED_SIZE[1]}; not eligible as final evidence."
        )

    cmp_ = compare_rgba(engine_arr, vulkan_arr, args.tile_size)
    eligible = bool(gate["passed"] and not args.diagnostic_only and is_4k and not unsafe)
    if not gate["passed"]:
        notes.append(
            "target dense gate was NOT PASS at this invocation: diagnostic numbers only; "
            "not stage-4 exit evidence."
        )
    if args.diagnostic_only:
        notes.append("--diagnostic-only was given: this report can never be stage-4 exit evidence.")
    if unsafe and args.allow_non_present_vulkan_input:
        eligible = False
    if not eligible and not notes:
        notes.append("report is not eligible as final stage-4 evidence (see policy/fields).")

    report = base_report(args.diagnostic_only)
    report.update(
        {
            "status": "compared",
            "stage4_report_eligible": eligible,
            "gate": gate,
            "engine_png": engine_meta,
            "vulkan_png": vulkan_meta,
            "same_dimensions": True,
            "image_size": list(size_from_meta),
            "expected_image_size": list(EXPECTED_SIZE),
            "is_3840x2160": bool(is_4k),
            "comparison": cmp_,
            "notes": notes,
        }
    )
    write_json(args.json, report)
    for line in summary_lines(report):
        print(line)
    if args.json:
        print(f"report: {args.json}")
    return 0


# ---------------------------------------------------------------------------
# Self-test: synthetic PNGs only.  Never opens the real capture or any reference.
# ---------------------------------------------------------------------------
def _self_test_main(tool: Path) -> int:
    failures: list[str] = []
    total = 0

    def check(name: str, ok: bool, detail: str = "") -> None:
        nonlocal total
        total += 1
        print(f"{'PASS' if ok else 'FAIL'} selftest: {name}{(' | ' + detail) if detail else ''}")
        if not ok:
            failures.append(name)

    with tempfile.TemporaryDirectory(prefix="stage4_present_selftest_") as td:
        tmp = Path(td)
        pass_gate = tmp / "gate_pass.sh"
        pass_gate.write_text(
            "#!/usr/bin/env bash\n"
            "echo 'stage4 dense numeric gate: PASS (mode=target; report=fake log=fake)'\n"
            "exit 0\n",
            encoding="utf-8",
            newline="\n",
        )
        fail_gate = tmp / "gate_fail.sh"
        fail_gate.write_text(
            "#!/usr/bin/env bash\n"
            "echo 'stage4 dense numeric gate: FAIL (mode=target; 3/10 threshold checks)'\n"
            "echo 'FAIL stage4 dense numeric gate: mode=target numeric assertions failed' >&2\n"
            "exit 1\n",
            encoding="utf-8",
            newline="\n",
        )
        skip_gate = tmp / "gate_skip.sh"
        skip_gate.write_text(
            "#!/usr/bin/env bash\n"
            "echo 'SKIP stage4 dense numeric gate: dense audit JSON not found: fake'\n"
            "exit 0\n",
            encoding="utf-8",
            newline="\n",
        )

        # 20x20 synthetic RGBA (alpha=255 base). Differences:
        #   (0,0): RGB +1,+2,+3       -> pixel max channel diff 3
        #   (1,1): R +10              -> pixel max channel diff 10
        #   (2,2): alpha -1 only      -> RGB unchanged
        a = np.zeros((20, 20, 4), dtype=np.uint8)
        a[..., 3] = 255
        b = a.copy()
        b[0, 0, 0:3] = [1, 2, 3]
        b[1, 1, 0] = 10
        b[2, 2, 3] = 254
        pa, pb = tmp / "engine_20.png", tmp / "vulkan.rdc_4k_20.png"
        Image.fromarray(a, "RGBA").save(pa)
        Image.fromarray(b, "RGBA").save(pb)
        # Name must end with .rdc_4k.png for the present class.
        pb_present = tmp / "synthetic.rdc_4k.png"
        Image.fromarray(b, "RGBA").save(pb_present)

        def run(*extra: str) -> tuple[int, str, str]:
            cmd = [sys.executable, str(tool), *extra]
            p = subprocess.run(cmd, cwd=str(ROOT), capture_output=True, text=True)
            return p.returncode, p.stdout, p.stderr

        def read_json(p: Path) -> dict[str, Any]:
            return json.loads(p.read_text(encoding="utf-8"))

        # (1) gate PASS + 20x20 detailed known-answer comparison
        out = tmp / "report_pass_20.json"
        rc, so, se = run(
            str(pa), str(pb_present), "--gate-script", pass_gate.as_posix(),
            "--json", str(out), "--tile-size", "10",
        )
        check("gate PASS synthetic 20x20: exit 0", rc == 0, f"rc={rc} stderr={se[-200:]}")
        if out.exists():
            r = read_json(out)
            c = r.get("comparison", {})
            check("gate PASS recorded", r.get("gate", {}).get("status") == "PASS" and r.get("gate", {}).get("passed") is True)
            check("not 4K -> not stage4 report eligible", r.get("stage4_report_eligible") is False and r.get("is_3840x2160") is False)
            check("mae_rgb known value 16/1200", abs(c.get("mae_rgb_8bit", -1) - 16.0 / 1200.0) < 1e-12, str(c.get("mae_rgb_8bit")))
            check("mae_rgba known value 17/1600", abs(c.get("mae_rgba_8bit", -1) - 17.0 / 1600.0) < 1e-12, str(c.get("mae_rgba_8bit")))
            check("max_abs rgb=10 rgba=10", c.get("max_abs_rgb") == 10 and c.get("max_abs_rgba") == 10)
            check("diff pixels rgb=2 rgba=3 alpha_only=1", c.get("different_pixels_rgb") == 2 and c.get("different_pixels_rgba") == 3 and c.get("alpha_only_diff_pixels") == 1)
            check("exact flags false/false", c.get("rgb_exact") is False and c.get("rgba_exact") is False)
            pc = c.get("mae_per_channel_rgba", {})
            check("per-channel mae R=.0275 G=.005 B=.0075 A=.0025",
                  abs(pc.get("R", -1) - 0.0275) < 1e-12 and abs(pc.get("G", -1) - 0.005) < 1e-12
                  and abs(pc.get("B", -1) - 0.0075) < 1e-12 and abs(pc.get("A", -1) - 0.0025) < 1e-12, str(pc))
            th = c.get("rgb_pixels_with_max_channel_diff_gt", {})
            check("threshold counts gt0=2 gt3=1 gt7=1 gt15=0",
                  th.get("0") == 2 and th.get("3") == 1 and th.get("7") == 1 and th.get("15") == 0, str(th))
            hist = c.get("pixel_max_channel_diff_histogram_rgb", {})
            check("RGB histogram bins", hist.get("0") == 398 and hist.get("2-3") == 1 and hist.get("8-15") == 1, str(hist))
            check("rgb bbox [0,0,1,1]", c.get("rgb_diff_bbox_xyxy_inclusive") == [0, 0, 1, 1], str(c.get("rgb_diff_bbox_xyxy_inclusive")))
            ts = c.get("tile_stats", {})
            # The two changed RGB pixels are both in tile (col 0,row 0): one of
            # the 2x2 tiles has a diff.
            check("tile stats 2x2 tiles, 1 with diff", ts.get("grid_cols") == 2 and ts.get("grid_rows") == 2 and ts.get("tiles_with_any_rgb_diff") == 1, str(ts.get("tiles_with_any_rgb_diff")))
            check("psnr_rgb present and finite", isinstance(c.get("psnr_rgb_db"), float) and c["psnr_rgb_db"] > 0, str(c.get("psnr_rgb_db")))
        else:
            check("report_pass_20.json written", False)

        # (2) identical synthetic 4K pair: zero metrics and eligible with gate PASS
        big_a = np.zeros((2160, 3840, 4), dtype=np.uint8)
        big_a[..., 3] = 255
        big_a[..., 0] = 7
        big_a[..., 1] = 11
        big_a[..., 2] = 13
        pa4, pb4 = tmp / "engine_4k.png", tmp / "synthetic4k.rdc_4k.png"
        im4 = Image.fromarray(big_a, "RGBA")
        im4.save(pa4)
        im4.save(pb4)
        del im4, big_a
        out4 = tmp / "report_pass_4k.json"
        rc, so, se = run(str(pa4), str(pb4), "--gate-script", pass_gate.as_posix(), "--json", str(out4))
        check("gate PASS identical synthetic 3840x2160: exit 0", rc == 0, f"rc={rc} stderr={se[-200:]}")
        if out4.exists():
            r4 = read_json(out4)
            c4 = r4.get("comparison", {})
            check("4K identical eligibility true", r4.get("stage4_report_eligible") is True and r4.get("is_3840x2160") is True)
            check("4K identical metrics all zero",
                  c4.get("mae_rgb_8bit") == 0.0 and c4.get("mae_rgba_8bit") == 0.0
                  and c4.get("max_abs_rgb") == 0 and c4.get("max_abs_rgba") == 0
                  and c4.get("different_pixels_rgb") == 0 and c4.get("different_pixels_rgba") == 0
                  and c4.get("rgb_exact") is True and c4.get("rgba_exact") is True
                  and c4.get("psnr_rgb_db") is None,
                  f"rgb_exact={c4.get('rgb_exact')} mae={c4.get('mae_rgb_8bit')}")
            check("4K identical bbox None/tiles 0", c4.get("rgb_diff_bbox_xyxy_inclusive") is None and c4.get("tile_stats", {}).get("tiles_with_any_rgb_diff") == 0)
        else:
            check("report_pass_4k.json written", False)

        # (3) gate FAIL without diagnostic: refuse before touching the image
        out_fail = tmp / "report_fail_refused.json"
        rc, so, se = run(str(pa), str(pb_present), "--gate-script", fail_gate.as_posix(), "--json", str(out_fail))
        check("gate FAIL refuses (exit 3), no pixel compare", rc == 3 and "REFUSED" in so and "RGB: mae" not in so, f"rc={rc} out={so[-200:]}")
        if out_fail.exists():
            rf = read_json(out_fail)
            check("refusal JSON has no comparison", rf.get("status") == "refused_gate_not_pass" and "comparison" not in rf and rf.get("stage4_report_eligible") is False)
        # gate SKIP exits 0 from the script but is NOT PASS: must also refuse
        out_skip = tmp / "report_skip_refused.json"
        rc, so, se = run(str(pa), str(pb_present), "--gate-script", skip_gate.as_posix(), "--json", str(out_skip))
        check("gate SKIP (rc0) is refused as not PASS", rc == 3 and "SKIP" in so, f"rc={rc} out={so[-200:]}")
        # (4) gate FAIL + --diagnostic-only: compare but never eligible
        out_diag = tmp / "report_fail_diag.json"
        rc, so, se = run(str(pa), str(pb_present), "--gate-script", fail_gate.as_posix(), "--diagnostic-only", "--json", str(out_diag))
        check("gate FAIL + --diagnostic-only completes as diagnostic", rc == 0 and "DIAGNOSTIC ONLY" in so, f"rc={rc}")
        if out_diag.exists():
            rd = read_json(out_diag)
            check("diagnostic report is never eligible", rd.get("status") == "compared" and rd.get("diagnostic_only") is True and rd.get("stage4_report_eligible") is False and rd.get("gate", {}).get("status") == "FAIL")
        # (5) replay-named Vulkan input is refused even with gate PASS
        replay_like = tmp / "pairfinal.replay.png"
        Image.fromarray(b, "RGBA").save(replay_like)
        out_replay = tmp / "report_replay_refused.json"
        rc, so, se = run(str(pa), str(replay_like), "--gate-script", pass_gate.as_posix(), "--json", str(out_replay))
        check("replay-named Vulkan input refused (exit 5)", rc == 5 and "REFUSED" in so and "RGB: mae" not in so, f"rc={rc} out={so[-200:]}")
        # (6) dimension mismatch -> exit 4
        small = tmp / "small.png"
        Image.fromarray(np.zeros((21, 20, 4), dtype=np.uint8), "RGBA").save(small)
        out_dim = tmp / "report_dim_mismatch.json"
        rc, so, se = run(str(pa), str(small), "--gate-script", pass_gate.as_posix(), "--json", str(out_dim))
        check("dimension mismatch -> exit 4", rc == 4, f"rc={rc}")
        if out_dim.exists():
            check("dimension mismatch JSON status", read_json(out_dim).get("status") == "error_dimension_mismatch")
        # (7) a real --help must work (no image / gate touched)
        rc, so, se = run("--help")
        check("--help exit 0", rc == 0 and "--diagnostic-only" in so, f"rc={rc}")

    print(f"selftest summary: {total - len(failures)}/{total} checks passed, failures={failures}")
    return 0 if not failures else 1


def self_test() -> int:
    return _self_test_main(Path(__file__).resolve())


if __name__ == "__main__":
    raise SystemExit(main())
