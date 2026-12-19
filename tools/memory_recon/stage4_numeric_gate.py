#!/usr/bin/env python3
"""Stage-4 RVX numeric regression gate (memory-derived numbers only, no images).

Reads the JSON reports produced by rvx_compare.py and rvx_rhw_compare.py and
asserts the Round-309 journal-frame-camera / retail-depth baseline on the 24x14 grid
over the interior band y=[120,2040) (scene draws 100..6988):

  rvx_compare.py (topmost screen-linear z):
    engine_only == 0, both >= 252, journal_only <= 0
    coverage_agreement >= 1.000000
    interior z |diff| mean <= 0.0011, max <= 0.0100
  rvx_rhw_compare.py (screen-linear rhw of the same top hits):
    both >= 252, matched == both (no skipped top hits)
    rhw |diff| mean <= 0.00140, max <= 0.0125
    retail-mapped z = 0.8*rhw mean <= 0.0011, max <= 0.0100
  cross-check: rvx_compare interior z equals the 0.8*rhw-mapped z.

Round-309 measured baseline (engine 4K dump, NFS4_RETAIL_DEPTH=1, gstate camera):
  both=252 journal_only=0 engine_only=0 neither=36 agreement=1.000000
  z mean=0.001067 max=0.009587
  rhw mean=0.001334 max=0.011984 (matched=252)

The residual is one 1-px boundary/camera-pose point (400,385.71) plus 18
top-texture variant pairs still being aligned; tighten again when closed.
No image is opened, decoded or scored here.
"""
from __future__ import annotations

import argparse
import json
from pathlib import Path

EXPECTED_WIDTH = 3840
EXPECTED_HEIGHT = 2160

THRESHOLDS = {
    "interior_engine_only_max": 0,
    "interior_both_min": 252,
    "interior_journal_only_max": 0,
    "interior_agreement_min": 1.0,
    "interior_z_mean_max": 0.0011,
    "interior_z_max_max": 0.0100,
    "rhw_both_min": 252,
    "rhw_mean_max": 0.00140,
    "rhw_max_max": 0.0125,
    "z_retail_mean_max": 0.0011,
    "z_retail_max_max": 0.0100,
    "z_consistency_tol": 5e-6,
}


def _dict(value) -> dict:
    return value if isinstance(value, dict) else {}


def _int(value) -> int | None:
    if isinstance(value, bool):
        return None
    if isinstance(value, int):
        return value
    return None


def _float(value) -> float | None:
    if isinstance(value, bool):
        return None
    if isinstance(value, (int, float)):
        return float(value)
    return None


def evaluate(rvx: dict, rhw: dict) -> dict:
    """Evaluate all numeric assertions and return the gate report."""
    checks: list[dict] = []
    failures: list[str] = []

    def check(name: str, actual, ok: bool, threshold: str) -> None:
        ok = bool(ok)
        checks.append(
            {"name": name, "actual": actual, "ok": ok, "threshold": threshold}
        )
        if not ok:
            if isinstance(actual, float):
                shown = f"{actual:.6f}"
            else:
                shown = repr(actual)
            failures.append(f"{name}: got {shown}, expected {threshold}")

    journal = _dict(rvx.get("journal"))
    grid = _dict(rvx.get("grid"))
    interior = _dict(rvx.get("scene_interior_excluding_bands"))
    counts = _dict(interior.get("counts"))
    z = _dict(interior.get("both_z_abs_diff"))
    scene_only = _dict(rvx.get("scene_only"))
    scene_counts = _dict(scene_only.get("counts"))

    w = _int(journal.get("width"))
    h = _int(journal.get("height"))
    cols = _int(grid.get("cols"))
    rows = _int(grid.get("rows"))
    grid_points = _int(grid.get("points"))
    points = _int(interior.get("points"))
    both = _int(counts.get("both")) or 0
    engine_only = _int(counts.get("engine_only")) or 0
    journal_only = _int(counts.get("journal_only")) or 0
    neither = _int(counts.get("neither")) or 0
    agreement = _float(interior.get("coverage_agreement"))
    zcount = _int(z.get("count"))
    zmean = _float(z.get("mean"))
    zmax = _float(z.get("max"))
    scene_engine_only = _int(scene_counts.get("engine_only")) or 0

    rhw_both = _int(rhw.get("both"))
    rhw_matched = _int(rhw.get("matched"))
    rd = _dict(rhw.get("rhw_abs_diff"))
    zret = _dict(rhw.get("z_retail_mapped_abs_diff"))
    rcount = _int(rd.get("count"))
    rmean = _float(rd.get("mean"))
    rmax = _float(rd.get("max"))
    zrcount = _int(zret.get("count"))
    zrmean = _float(zret.get("mean"))
    zrmax = _float(zret.get("max"))
    unmatched = rhw.get("unmatched")

    # --- 4K journal / grid sanity -----------------------------------------
    check(
        "journal width/height == 3840x2160",
        f"{w}x{h}",
        w == EXPECTED_WIDTH and h == EXPECTED_HEIGHT,
        f"== {EXPECTED_WIDTH}x{EXPECTED_HEIGHT}",
    )
    check(
        "grid is the 24x14 baseline grid",
        f"{cols}x{rows}",
        cols == 24 and rows == 14 and grid_points == 336,
        "24x14 (336 points)",
    )
    check(
        "interior counts sum to interior points",
        {"points": points, "sum": both + engine_only + journal_only + neither},
        points is not None
        and both + engine_only + journal_only + neither == points,
        "both+engine_only+journal_only+neither == points",
    )

    # --- rvx_compare.py numeric assertions --------------------------------
    check(
        f"interior engine_only == {THRESHOLDS['interior_engine_only_max']}",
        engine_only,
        engine_only <= THRESHOLDS["interior_engine_only_max"],
        f"<= {THRESHOLDS['interior_engine_only_max']}",
    )
    check(
        "scene-only full-grid engine_only == 0",
        scene_engine_only,
        scene_engine_only == 0,
        "== 0",
    )
    check(
        f"interior both >= {THRESHOLDS['interior_both_min']}",
        both,
        both >= THRESHOLDS["interior_both_min"],
        f">= {THRESHOLDS['interior_both_min']}",
    )
    check(
        f"interior journal_only <= {THRESHOLDS['interior_journal_only_max']}",
        journal_only,
        journal_only <= THRESHOLDS["interior_journal_only_max"],
        f"<= {THRESHOLDS['interior_journal_only_max']}",
    )
    check(
        f"interior coverage_agreement >= {THRESHOLDS['interior_agreement_min']}",
        agreement,
        agreement is not None and agreement >= THRESHOLDS["interior_agreement_min"],
        f">= {THRESHOLDS['interior_agreement_min']}",
    )
    check(
        "interior top-z count == both",
        zcount,
        zcount == both,
        "== both",
    )
    check(
        f"interior z mean <= {THRESHOLDS['interior_z_mean_max']}",
        zmean,
        zmean is not None and zmean <= THRESHOLDS["interior_z_mean_max"],
        f"<= {THRESHOLDS['interior_z_mean_max']}",
    )
    check(
        f"interior z max <= {THRESHOLDS['interior_z_max_max']}",
        zmax,
        zmax is not None and zmax <= THRESHOLDS["interior_z_max_max"],
        f"<= {THRESHOLDS['interior_z_max_max']}",
    )

    # --- rvx_rhw_compare.py numeric assertions ----------------------------
    check(
        "rhw both == interior both",
        rhw_both,
        rhw_both == both,
        "== interior both",
    )
    check(
        "rhw matched == rhw both (every top hit matched)",
        rhw_matched,
        rhw_matched is not None and rhw_both is not None and rhw_matched == rhw_both,
        "matched == both",
    )
    check(
        f"rhw both >= {THRESHOLDS['rhw_both_min']}",
        rhw_both,
        rhw_both is not None and rhw_both >= THRESHOLDS["rhw_both_min"],
        f">= {THRESHOLDS['rhw_both_min']}",
    )
    check(
        "rhw |diff| count == matched",
        rcount,
        rcount == rhw_matched,
        "== matched",
    )
    check(
        f"rhw mean <= {THRESHOLDS['rhw_mean_max']}",
        rmean,
        rmean is not None and rmean <= THRESHOLDS["rhw_mean_max"],
        f"<= {THRESHOLDS['rhw_mean_max']}",
    )
    check(
        f"rhw max <= {THRESHOLDS['rhw_max_max']}",
        rmax,
        rmax is not None and rmax <= THRESHOLDS["rhw_max_max"],
        f"<= {THRESHOLDS['rhw_max_max']}",
    )
    check(
        f"retail-mapped z mean <= {THRESHOLDS['z_retail_mean_max']}",
        zrmean,
        zrmean is not None and zrmean <= THRESHOLDS["z_retail_mean_max"],
        f"<= {THRESHOLDS['z_retail_mean_max']}",
    )
    check(
        f"retail-mapped z max <= {THRESHOLDS['z_retail_max_max']}",
        zrmax,
        zrmax is not None and zrmax <= THRESHOLDS["z_retail_max_max"],
        f"<= {THRESHOLDS['z_retail_max_max']}",
    )
    check(
        "retail-mapped z count == rhw matched",
        zrcount,
        zrcount == rhw_matched,
        "== matched",
    )
    check(
        "rhw unmatched list is empty",
        len(unmatched) if isinstance(unmatched, list) else None,
        isinstance(unmatched, list) and len(unmatched) == 0,
        "== 0 unmatched entries",
    )
    check(
        "rvx_compare z == 0.8*rhw-mapped z (mean/max)",
        {
            "mean_delta": (
                round(abs(zmean - zrmean), 9)
                if zmean is not None and zrmean is not None
                else None
            ),
            "max_delta": (
                round(abs(zmax - zrmax), 9)
                if zmax is not None and zrmax is not None
                else None
            ),
        },
        zmean is not None
        and zrmean is not None
        and zmax is not None
        and zrmax is not None
        and abs(zmean - zrmean) <= THRESHOLDS["z_consistency_tol"]
        and abs(zmax - zrmax) <= THRESHOLDS["z_consistency_tol"],
        f"<= {THRESHOLDS['z_consistency_tol']}",
    )

    observed = {
        "journal": {"width": w, "height": h},
        "grid": {"cols": cols, "rows": rows, "points": grid_points},
        "interior": {
            "band": [interior.get("band_top"), interior.get("band_bottom")],
            "points": points,
            "counts": {
                "both": both,
                "engine_only": engine_only,
                "journal_only": journal_only,
                "neither": neither,
            },
            "coverage_agreement": agreement,
            "both_z_abs_diff": {
                "count": zcount,
                "mean": zmean,
                "max": zmax,
            },
        },
        "rhw": {
            "both": rhw_both,
            "matched": rhw_matched,
            "rhw_abs_diff": {
                "count": rcount,
                "mean": rmean,
                "max": rmax,
            },
            "z_retail_mapped_abs_diff": {
                "count": zrcount,
                "mean": zrmean,
                "max": zrmax,
            },
        },
        "scene_only_engine_only": scene_engine_only,
    }
    return {
        "tool": "tools/memory_recon/stage4_numeric_gate.py",
        "ok": not failures,
        "checks_passed": sum(1 for c in checks if c["ok"]),
        "checks_total": len(checks),
        "failures": failures,
        "thresholds": THRESHOLDS,
        "observed": observed,
        "checks": checks,
        "note": "numeric RVX/journal grid reconciliation only; no image/reference pixels read",
    }


def _fmt(value, spec: str = ".6f") -> str:
    return "None" if value is None else format(value, spec)


def print_summary(report: dict) -> None:
    o = report["observed"]
    interior = o["interior"]
    counts = interior["counts"]
    z = interior["both_z_abs_diff"]
    r = o["rhw"]["rhw_abs_diff"]
    zr = o["rhw"]["z_retail_mapped_abs_diff"]
    th = report["thresholds"]
    j = o["journal"]
    g = o["grid"]
    status = "PASS" if report["ok"] else "FAIL"
    print(
        f"stage4 numeric gate: {status} "
        f"({report['checks_passed']}/{report['checks_total']} checks passed)"
    )
    print(
        f"  journal={j['width']}x{j['height']} grid={g['cols']}x{g['rows']} "
        f"interior_points={interior['points']} band={interior['band']}"
    )
    print(
        f"  interior counts: both={counts['both']} engine_only={counts['engine_only']} "
        f"journal_only={counts['journal_only']} neither={counts['neither']}"
    )
    print(
        f"  coverage_agreement={_fmt(interior['coverage_agreement'])} "
        f"(threshold >= {th['interior_agreement_min']})"
    )
    print(
        f"  interior z |diff|: count={z['count']} mean={_fmt(z['mean'])} "
        f"(<= {th['interior_z_mean_max']}) max={_fmt(z['max'])} "
        f"(<= {th['interior_z_max_max']})"
    )
    print(
        f"  rhw |diff|: both={o['rhw']['both']} matched={o['rhw']['matched']} "
        f"count={r['count']} mean={_fmt(r['mean'])} (<= {th['rhw_mean_max']}) "
        f"max={_fmt(r['max'])} (<= {th['rhw_max_max']})"
    )
    print(
        f"  retail-mapped z=0.8*rhw |diff|: count={zr['count']} "
        f"mean={_fmt(zr['mean'])} (<= {th['z_retail_mean_max']}) "
        f"max={_fmt(zr['max'])} (<= {th['z_retail_max_max']})"
    )
    if report["failures"]:
        print("  failed checks:")
        for line in report["failures"]:
            print(f"    - {line}")


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--rvx-compare", type=Path, required=True)
    ap.add_argument("--rhw-compare", type=Path, required=True)
    ap.add_argument("--out", type=Path)
    a = ap.parse_args()

    try:
        rvx = json.loads(a.rvx_compare.read_text(encoding="utf-8"))
        rhw = json.loads(a.rhw_compare.read_text(encoding="utf-8"))
        if not isinstance(rvx, dict) or not isinstance(rhw, dict):
            raise ValueError("report root is not a JSON object")
    except (OSError, ValueError, json.JSONDecodeError) as exc:
        print(f"stage4 numeric gate: FAIL (cannot read numeric reports: {exc})")
        return 1

    report = evaluate(rvx, rhw)
    report["inputs"] = {
        "rvx_compare": a.rvx_compare.as_posix(),
        "rhw_compare": a.rhw_compare.as_posix(),
    }
    if a.out:
        a.out.parent.mkdir(parents=True, exist_ok=True)
        a.out.write_text(
            json.dumps(report, indent=2, ensure_ascii=False) + "\n",
            encoding="utf-8",
            newline="\n",
        )
    print_summary(report)
    return 0 if report["ok"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
