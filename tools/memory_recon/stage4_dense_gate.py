#!/usr/bin/env python3
"""Stage-4 dense numeric gate (memory-derived RVX/journal numbers only, no images).

Reads the JSON produced by tools/memory_recon/rvx_dense_audit.py (by default
build/recon/dense_audit_results.json) and asserts the 240x136 grid
`interior_scene` view (3840x2160, interior y=[120,2040), scene draws 100..6988):

  --mode target      Stage-4 exit target (unchanged; currently FAIL on Round-314 data):
                       counts.both >= 25401, engine_only == 0, journal_only == 0,
                       neither <= 3399, coverage_agreement >= 1.0,
                       pair_bad == 0, z mean <= 0.001, z max <= 0.010,
                       rhw mean <= 0.001, rhw max <= 0.0125
  --mode regression  Round-314 safety anti-regression baseline (currently PASS):
                       counts.both >= 25400, engine_only == 0, journal_only <= 1,
                       neither <= 3399, coverage_agreement >= 0.99996,
                       pair_bad <= 3, z mean <= 0.0004, z max <= 0.0110,
                       rhw mean <= 0.0005, rhw max <= 0.0140

Every threshold check prints actual / threshold / gap. Integrity checks (grid
shape, counts sum, stat counts, agreement recomputation, 4K dump header) also
gate the result. Validation (24x14) and the other sample sets are cross-checked
and reported but do NOT affect the exit code; the audit's embedded
`validation.expected` block is stale Round-309 metadata and is called out as
such in the report-only section.

Exit codes: 0 = PASS, 1 = numeric gate FAIL, 2 = usage/input/schema error.
No image, screenshot, reference picture, MAE or SSIM is opened or scored.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import math
import re
import sys
from datetime import datetime, timezone
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
DEFAULT_JSON = ROOT / "build" / "recon" / "dense_audit_results.json"

TOOL = "tools/memory_recon/stage4_dense_gate.py"
SAMPLE_SET = "grid_240x136"
VIEW = "interior_scene"
EXPECTED_SCHEMA = 1
EXPECTED_WIDTH = 3840
EXPECTED_HEIGHT = 2160
EXPECTED_POINTS = 240 * 136
EXPECTED_INTERIOR_POINTS = 240 * 120
EXPECTED_BAND_TOP = 120
EXPECTED_BAND_BOTTOM = 2040
EXPECTED_INTERIOR_DEFINITION = "[120,2040)"


class GateInputError(Exception):
    """Missing/invalid input JSON or audit provenance (exit code 2)."""


def _check(metric: str, label: str, op: str, threshold, kind: str) -> dict:
    return {
        "metric": metric,
        "name": label,
        "op": op,
        "threshold": threshold,
        "kind": kind,
    }


THRESHOLD_SPECS = {
    "target": [
        _check("both", "counts.both", ">=", 25401, "int"),
        _check("engine_only", "counts.engine_only", "==", 0, "int"),
        _check("journal_only", "counts.journal_only", "==", 0, "int"),
        _check("neither", "counts.neither", "<=", 3399, "int"),
        _check("agreement", "coverage_agreement", ">=", 1.0, "float"),
        _check("pair_bad", "pair_bad (top_pair.mismatch)", "==", 0, "int"),
        _check("z_mean", "z mean (both_z_abs_diff.mean)", "<=", 0.001, "float"),
        _check("z_max", "z max (both_z_abs_diff.max)", "<=", 0.010, "float"),
        _check("rhw_mean", "rhw mean (both_rhw_abs_diff.mean)", "<=", 0.001, "float"),
        _check("rhw_max", "rhw max (both_rhw_abs_diff.max)", "<=", 0.0125, "float"),
    ],
    "regression": [
        # Round-314 safety boundary: allow the small coverage boundary shift
        # (one journal-only point, agreement .9999652778, pair_bad 3) while the
        # old z/rhw thresholds remain deliberately loose regression guards.
        _check("both", "counts.both", ">=", 25400, "int"),
        _check("engine_only", "counts.engine_only", "==", 0, "int"),
        _check("journal_only", "counts.journal_only", "<=", 1, "int"),
        _check("neither", "counts.neither", "<=", 3399, "int"),
        _check("agreement", "coverage_agreement", ">=", 0.99996, "float"),
        _check("pair_bad", "pair_bad (top_pair.mismatch)", "<=", 3, "int"),
        _check("z_mean", "z mean (both_z_abs_diff.mean)", "<=", 0.0004, "float"),
        _check("z_max", "z max (both_z_abs_diff.max)", "<=", 0.0110, "float"),
        _check("rhw_mean", "rhw mean (both_rhw_abs_diff.mean)", "<=", 0.0005, "float"),
        _check("rhw_max", "rhw max (both_rhw_abs_diff.max)", "<=", 0.0140, "float"),
    ],
}


# ---------------------------------------------------------------------------
# JSON field extraction (missing / wrong-typed required fields -> exit 2)
# ---------------------------------------------------------------------------
def _need(obj: dict, key: str, ctx: str):
    if not isinstance(obj, dict):
        raise GateInputError(f"{ctx} must be a JSON object")
    if key not in obj:
        raise GateInputError(f"missing required field: {ctx}.{key}")
    return obj[key]


def _need_dict(obj: dict, key: str, ctx: str) -> dict:
    value = _need(obj, key, ctx)
    if not isinstance(value, dict):
        raise GateInputError(f"{ctx}.{key} must be a JSON object")
    return value


def _need_int(obj: dict, key: str, ctx: str) -> int:
    return int(_need_number(obj, key, ctx, is_int=True))


def _need_number(
    obj: dict, key: str, ctx: str, *, is_int: bool = False, allow_null: bool = False
):
    value = _need(obj, key, ctx)
    if value is None:
        if allow_null:
            return None
        raise GateInputError(f"{ctx}.{key} must be a number, got null")
    if isinstance(value, bool) or not isinstance(value, (int, float)):
        raise GateInputError(
            f"{ctx}.{key} must be a number, got {type(value).__name__}"
        )
    if isinstance(value, float) and not math.isfinite(value):
        raise GateInputError(f"{ctx}.{key} must be finite, got {value!r}")
    if is_int:
        if isinstance(value, float) and not value.is_integer():
            raise GateInputError(f"{ctx}.{key} must be an integer, got {value!r}")
        return int(value)
    return float(value)


def read_input(path: Path) -> dict:
    try:
        text = path.read_text(encoding="utf-8")
    except OSError as exc:
        raise GateInputError(f"cannot read input JSON {path}: {exc}") from exc
    try:
        data = json.loads(text)
    except (json.JSONDecodeError, ValueError) as exc:
        raise GateInputError(f"input JSON is not valid JSON ({path}): {exc}") from exc
    if not isinstance(data, dict):
        raise GateInputError("input JSON root is not an object")
    return data


# ---------------------------------------------------------------------------
# Optional report-only views
# ---------------------------------------------------------------------------
def _num(value):
    if isinstance(value, bool) or not isinstance(value, (int, float)):
        return None
    if isinstance(value, float) and not math.isfinite(value):
        return None
    return value


def _summarize_set_view(name: str, view: dict, gated: bool) -> dict:
    """Cross-check one sample set's interior_scene view; never raises."""
    try:
        counts = view.get("counts")
        if not isinstance(counts, dict):
            raise GateInputError("counts missing/not an object")
        both = int(counts["both"])
        engine_only = int(counts["engine_only"])
        journal_only = int(counts["journal_only"])
        neither = int(counts["neither"])
        points = int(view["points"])
        total = both + engine_only + journal_only + neither
        agreement = _num(view.get("coverage_agreement"))
        computed = (both + neither) / total if total else None
        z = view.get("both_z_abs_diff")
        r = view.get("both_rhw_abs_diff")
        tp = view.get("top_pair")
        z = z if isinstance(z, dict) else {}
        r = r if isinstance(r, dict) else {}
        tp = tp if isinstance(tp, dict) else {}
        consistency = {
            "counts_sum": total,
            "points": points,
            "counts_sum_ok": total == points,
            "agreement": agreement,
            "agreement_recomputed": computed,
            "agreement_ok": agreement is not None
            and computed is not None
            and abs(float(agreement) - computed) <= 1e-9,
            "z_count_ok": _num(z.get("count")) == both,
            "rhw_count_ok": _num(r.get("count")) == both,
            "pair_both_ok": _num(tp.get("both")) == both,
            "pair_sum_ok": _num(tp.get("correct")) is not None
            and _num(tp.get("mismatch")) is not None
            and _num(tp.get("correct")) + _num(tp.get("mismatch")) == both,
        }
        consistency_ok = all(
            bool(consistency[k])
            for k in (
                "counts_sum_ok",
                "agreement_ok",
                "z_count_ok",
                "rhw_count_ok",
                "pair_both_ok",
                "pair_sum_ok",
            )
        )
        return {
            "name": name,
            "gated": bool(gated),
            "present": True,
            "points": points,
            "counts": {
                "both": both,
                "engine_only": engine_only,
                "journal_only": journal_only,
                "neither": neither,
            },
            "coverage_agreement": agreement,
            "pair_bad": _num(tp.get("mismatch")),
            "z_mean": _num(z.get("mean")),
            "z_max": _num(z.get("max")),
            "rhw_mean": _num(r.get("mean")),
            "rhw_max": _num(r.get("max")),
            "consistency": consistency,
            "consistency_ok": consistency_ok,
        }
    except (KeyError, TypeError, ValueError, GateInputError) as exc:
        return {
            "name": name,
            "gated": bool(gated),
            "present": True,
            "error": f"cannot summarize: {exc}",
        }


def summarize_sample_sets(data: dict) -> list:
    sets = data.get("sample_sets")
    if not isinstance(sets, dict):
        return []
    order = [
        "grid_240x136",
        "grid_120x68",
        "jitter_120x68",
        "random_full_20000",
        "random_interior_20000",
    ]
    names = [n for n in order if n in sets] + sorted(n for n in sets if n not in order)
    out = []
    for name in names:
        s = sets[name]
        if not isinstance(s, dict) or not isinstance(s.get("interior_scene"), dict):
            out.append({"name": name, "gated": name == SAMPLE_SET, "present": False})
            continue
        out.append(_summarize_set_view(name, s["interior_scene"], name == SAMPLE_SET))
    return out


def summarize_validation(data: dict) -> dict:
    val = data.get("validation")
    if not isinstance(val, dict):
        return {"present": False}
    try:
        counts = val["counts"]
        if not isinstance(counts, dict):
            raise GateInputError("validation.counts missing/not an object")
        both = int(counts["both"])
        engine_only = int(counts["engine_only"])
        journal_only = int(counts["journal_only"])
        neither = int(counts["neither"])
        total = both + engine_only + journal_only + neither
        z = val.get("z")
        r = val.get("rhw")
        tp = val.get("top_pair")
        z = z if isinstance(z, dict) else {}
        r = r if isinstance(r, dict) else {}
        tp = tp if isinstance(tp, dict) else {}
        agreement = (both + neither) / total if total else None
        consistency = {
            "counts_sum": total,
            "agreement": agreement,
            "z_count_ok": _num(z.get("count")) == both,
            "rhw_count_ok": _num(r.get("count")) == both,
            "pair_both_ok": _num(tp.get("both")) == both,
            "pair_sum_ok": _num(tp.get("correct")) is not None
            and _num(tp.get("mismatch")) is not None
            and _num(tp.get("correct")) + _num(tp.get("mismatch")) == both,
        }
        consistency_ok = all(
            bool(consistency[k])
            for k in ("z_count_ok", "rhw_count_ok", "pair_both_ok", "pair_sum_ok")
        )
        return {
            "present": True,
            "counts": {
                "both": both,
                "engine_only": engine_only,
                "journal_only": journal_only,
                "neither": neither,
            },
            "points": total,
            "coverage_agreement": agreement,
            "pair_bad": _num(tp.get("mismatch")),
            "z_mean": _num(z.get("mean")),
            "z_max": _num(z.get("max")),
            "rhw_mean": _num(r.get("mean")),
            "rhw_max": _num(r.get("max")),
            "stored_pass": val.get("pass"),
            "embedded_expected": val.get("expected"),
            "consistency": consistency,
            "consistency_ok": consistency_ok,
            "note": (
                "validation is report-only; its stored pass flag compares against "
                "the audit's embedded baseline (Round-309 metadata), not the dense exit gate"
            ),
        }
    except (KeyError, TypeError, ValueError, GateInputError) as exc:
        return {"present": True, "error": f"cannot summarize: {exc}"}


# ---------------------------------------------------------------------------
# Gate evaluation
# ---------------------------------------------------------------------------
def _add_integrity(checks: list, name: str, ok: bool, detail: str) -> None:
    checks.append({"name": name, "ok": bool(ok), "detail": detail})


def evaluate(data: dict, mode: str) -> dict:
    """Evaluate the dense exit gate against a parsed rvx_dense_audit JSON object."""
    if mode not in THRESHOLD_SPECS:
        raise GateInputError(f"unknown mode {mode!r}; expected one of {sorted(THRESHOLD_SPECS)}")

    schema = _need_int(data, "schema", "root")
    if schema != EXPECTED_SCHEMA:
        raise GateInputError(
            f"unsupported dense audit schema {schema!r}; expected {EXPECTED_SCHEMA}"
        )

    geo = _need_dict(data, "geometry_scale", "root")
    clipped = _need_dict(geo, "engine_clipped", "geometry_scale")
    header = _need(clipped, "header", "geometry_scale.engine_clipped")
    if not isinstance(header, str):
        raise GateInputError("geometry_scale.engine_clipped.header must be a string")

    sets = _need_dict(data, "sample_sets", "root")
    s240 = _need_dict(sets, SAMPLE_SET, "sample_sets")
    set_ctx = f"sample_sets.{SAMPLE_SET}"
    points = _need_int(s240, "points", set_ctx)
    interior_points = _need_int(s240, "interior_points", set_ctx)
    band_top = _need_int(s240, "band_top", set_ctx)
    band_bottom = _need_int(s240, "band_bottom", set_ctx)
    interior_definition = _need(s240, "interior_definition", set_ctx)

    view = _need_dict(s240, VIEW, set_ctx)
    vctx = f"{set_ctx}.{VIEW}"
    view_points = _need_int(view, "points", vctx)
    counts = _need_dict(view, "counts", vctx)
    cctx = f"{vctx}.counts"
    both = _need_int(counts, "both", cctx)
    engine_only = _need_int(counts, "engine_only", cctx)
    journal_only = _need_int(counts, "journal_only", cctx)
    neither = _need_int(counts, "neither", cctx)
    agreement = _need_number(view, "coverage_agreement", vctx)

    zd = _need_dict(view, "both_z_abs_diff", vctx)
    zctx = f"{vctx}.both_z_abs_diff"
    z_count = _need_int(zd, "count", zctx)
    z_mean = _need_number(zd, "mean", zctx, allow_null=True)
    z_max = _need_number(zd, "max", zctx, allow_null=True)

    rd = _need_dict(view, "both_rhw_abs_diff", vctx)
    rctx = f"{vctx}.both_rhw_abs_diff"
    rhw_count = _need_int(rd, "count", rctx)
    rhw_mean = _need_number(rd, "mean", rctx, allow_null=True)
    rhw_max = _need_number(rd, "max", rctx, allow_null=True)

    tp = _need_dict(view, "top_pair", vctx)
    tctx = f"{vctx}.top_pair"
    tp_both = _need_int(tp, "both", tctx)
    tp_correct = _need_int(tp, "correct", tctx)
    pair_bad = _need_int(tp, "mismatch", tctx)

    observed = {
        "both": both,
        "engine_only": engine_only,
        "journal_only": journal_only,
        "neither": neither,
        "agreement": agreement,
        "pair_bad": pair_bad,
        "z_mean": z_mean,
        "z_max": z_max,
        "rhw_mean": rhw_mean,
        "rhw_max": rhw_max,
    }

    # --- exit-gate threshold checks ---------------------------------------
    checks = []
    for spec in THRESHOLD_SPECS[mode]:
        actual = observed[spec["metric"]]
        threshold = spec["threshold"]
        op = spec["op"]
        if actual is None:
            ok = False
            gap = None
        else:
            if op == ">=":
                ok = actual >= threshold
            elif op == "<=":
                ok = actual <= threshold
            else:
                ok = actual == threshold
            gap = actual - threshold
        checks.append(
            {
                "metric": spec["metric"],
                "name": spec["name"],
                "op": op,
                "kind": spec["kind"],
                "actual": actual,
                "threshold": threshold,
                "gap": gap,
                "ok": bool(ok),
            }
        )

    # --- integrity checks for a meaningful 240x136 interior measurement ----
    integrity = []
    _add_integrity(
        integrity,
        "grid shape is 240x136 (32640 points, 28800 interior points)",
        points == EXPECTED_POINTS and interior_points == EXPECTED_INTERIOR_POINTS,
        f"points={points} (expected {EXPECTED_POINTS}), "
        f"interior_points={interior_points} (expected {EXPECTED_INTERIOR_POINTS})",
    )
    _add_integrity(
        integrity,
        "interior band is [120,2040)",
        band_top == EXPECTED_BAND_TOP
        and band_bottom == EXPECTED_BAND_BOTTOM
        and interior_definition == EXPECTED_INTERIOR_DEFINITION,
        f"band_top={band_top}, band_bottom={band_bottom}, "
        f"interior_definition={interior_definition!r}",
    )
    _add_integrity(
        integrity,
        "view points == interior_points",
        view_points == interior_points,
        f"view.points={view_points}, interior_points={interior_points}",
    )
    count_sum = both + engine_only + journal_only + neither
    _add_integrity(
        integrity,
        "counts sum == interior_points",
        count_sum == interior_points,
        f"both+engine_only+journal_only+neither={count_sum}, interior_points={interior_points}",
    )
    expected_agreement = (both + neither) / count_sum if count_sum else None
    _add_integrity(
        integrity,
        "coverage_agreement == (both+neither)/points",
        expected_agreement is not None
        and abs(agreement - expected_agreement) <= 1e-9,
        f"stored={agreement!r}, recomputed={expected_agreement!r}",
    )
    _add_integrity(
        integrity,
        "z |diff| count == both",
        z_count == both,
        f"z.count={z_count}, both={both}",
    )
    _add_integrity(
        integrity,
        "rhw |diff| count == both",
        rhw_count == both,
        f"rhw.count={rhw_count}, both={both}",
    )
    _add_integrity(
        integrity,
        "top_pair.both == counts.both",
        tp_both == both,
        f"top_pair.both={tp_both}, counts.both={both}",
    )
    _add_integrity(
        integrity,
        "top_pair.correct + top_pair.mismatch == both",
        tp_correct + pair_bad == both,
        f"{tp_correct}+{pair_bad}={tp_correct + pair_bad}, both={both}",
    )
    _add_integrity(
        integrity,
        "z mean <= z max",
        z_mean is not None and z_max is not None and z_mean <= z_max,
        f"z_mean={z_mean!r}, z_max={z_max!r}",
    )
    _add_integrity(
        integrity,
        "rhw mean <= rhw max",
        rhw_mean is not None and rhw_max is not None and rhw_mean <= rhw_max,
        f"rhw_mean={rhw_mean!r}, rhw_max={rhw_max!r}",
    )
    width_ok = bool(re.search(r"(?:^|\s)lw=3840(?:\s|$)", header))
    height_ok = bool(re.search(r"(?:^|\s)lh=2160(?:\s|$)", header))
    _add_integrity(
        integrity,
        "engine clipped dump header is 4K (lw=3840 lh=2160)",
        width_ok and height_ok,
        f"header={header!r}",
    )

    failures = []
    for c in checks:
        if c["ok"]:
            continue
        failures.append(_failure_line(c))
    for ic in integrity:
        if not ic["ok"]:
            failures.append(f"integrity: {ic['name']} ({ic['detail']})")

    gate_ok = all(c["ok"] for c in checks)
    integrity_ok = all(ic["ok"] for ic in integrity)
    ok = gate_ok and integrity_ok
    report_only = {
        "note": "report-only cross-checks; they do not change this gate's exit code",
        "validation": summarize_validation(data),
        "sample_sets": summarize_sample_sets(data),
    }
    return {
        "tool": TOOL,
        "schema": 1,
        "mode": mode,
        "ok": bool(ok),
        "exit_code": 0 if ok else 1,
        "sample_set": SAMPLE_SET,
        "view": VIEW,
        "points": points,
        "interior_points": interior_points,
        "band": [band_top, band_bottom],
        "observed": observed,
        "checks_passed": sum(1 for c in checks if c["ok"]),
        "checks_total": len(checks),
        "integrity_passed": sum(1 for ic in integrity if ic["ok"]),
        "integrity_total": len(integrity),
        "integrity_ok": bool(integrity_ok),
        "checks": checks,
        "integrity_checks": integrity,
        "failures": failures,
        "report_only": report_only,
        "note": "numeric RVX/journal grid reconciliation only; no image/reference pixels read",
    }


# ---------------------------------------------------------------------------
# Formatting
# ---------------------------------------------------------------------------
def _fmt_value(value, kind: str) -> str:
    if value is None:
        return "None"
    if kind == "int":
        return str(int(value))
    return f"{float(value):.10f}"


def _gap_phrase(gap, kind: str, ok: bool) -> str:
    if gap is None:
        return "gap=n/a"
    if kind == "int":
        signed = f"{gap:+d}"
        magnitude = str(abs(gap))
    else:
        signed = f"{gap:+.10f}"
        magnitude = f"{abs(gap):.6f}"
    if ok:
        return f"gap={signed} (margin {magnitude})"
    direction = "over" if gap > 0 else "short"
    return f"gap={signed} ({direction} by {magnitude})"


def _failure_line(c: dict) -> str:
    kind = c["kind"]
    actual = _fmt_value(c["actual"], kind)
    threshold = _fmt_value(c["threshold"], kind)
    phrase = _gap_phrase(c["gap"], kind, False)
    return (
        f"{c['name']}: actual={actual}, expected {c['op']} {threshold}, {phrase}"
    )


def _fmt_float(value, digits: int = 10) -> str:
    return "None" if value is None else f"{float(value):.{digits}f}"


def print_report(report: dict) -> None:
    status = "PASS" if report["ok"] else "FAIL"
    mode = report["mode"]
    print(
        f"stage4 dense numeric gate: {status} (mode={mode}; "
        f"{report['checks_passed']}/{report['checks_total']} threshold checks, "
        f"{report['integrity_passed']}/{report['integrity_total']} integrity checks)"
    )

    prov = report.get("provenance")
    if isinstance(prov, dict):
        print(
            f"input: {prov.get('json_path')} sha256={prov.get('json_sha256')} "
            f"bytes={prov.get('json_bytes')} mtime_utc={prov.get('json_mtime_utc')}"
        )
        ai = prov.get("audit_inputs")
        if isinstance(ai, dict):
            parts = []
            for key in ("rvx", "world"):
                entry = ai.get(key)
                if isinstance(entry, dict):
                    parts.append(
                        f"{key}={_display_recorded_path(entry.get('path'))} "
                        f"sha256={entry.get('recorded_sha256')} "
                        f"[current file {entry.get('current_status')}]"
                    )
            if parts:
                print("audit inputs: " + "; ".join(parts))
            if ai.get("journal_dir"):
                print(f"audit journal_dir: {_display_recorded_path(ai.get('journal_dir'))}")
            if ai.get("note"):
                print(f"audit note: {ai.get('note')}")

    print(
        f"sample_set={report['sample_set']} view={report['view']} "
        f"points={report['interior_points']} band={report['band']}"
    )
    o = report["observed"]
    print(
        f"observed: both={o['both']} engine_only={o['engine_only']} "
        f"journal_only={o['journal_only']} neither={o['neither']} "
        f"coverage_agreement={_fmt_float(o['agreement'])} pair_bad={o['pair_bad']} "
        f"z_mean={_fmt_float(o['z_mean'])} z_max={_fmt_float(o['z_max'])} "
        f"rhw_mean={_fmt_float(o['rhw_mean'])} rhw_max={_fmt_float(o['rhw_max'])}"
    )
    print(f"exit-gate threshold checks (mode={mode}):")
    for c in report["checks"]:
        c_status = "PASS" if c["ok"] else "FAIL"
        kind = c["kind"]
        print(
            f"  [{c_status}] {c['name']} {c['op']} {_fmt_value(c['threshold'], kind)} | "
            f"actual={_fmt_value(c['actual'], kind)} | "
            f"threshold={_fmt_value(c['threshold'], kind)} | "
            f"{_gap_phrase(c['gap'], kind, c['ok'])}"
        )
    print("integrity checks:")
    for ic in report["integrity_checks"]:
        ic_status = "ok" if ic["ok"] else "FAIL"
        print(f"  [{ic_status}] {ic['name']}: {ic['detail']}")
    if report["failures"]:
        print(f"FAILURES ({len(report['failures'])}):")
        for line in report["failures"]:
            print(f"  - {line}")

    print("report-only cross-checks (not part of exit code):")
    ro = report.get("report_only") or {}
    val = ro.get("validation") or {}
    if not val.get("present"):
        print("  validation (24x14 interior): not present")
    elif "error" in val:
        print(f"  validation (24x14 interior): cannot summarize ({val['error']})")
    else:
        vc = val["counts"]
        print(
            f"  validation (24x14 interior): both={vc['both']} "
            f"engine_only={vc['engine_only']} journal_only={vc['journal_only']} "
            f"neither={vc['neither']} agreement={_fmt_float(val.get('coverage_agreement'))} "
            f"pair_bad={val.get('pair_bad')} "
            f"z={_fmt_float(val.get('z_mean'))}/{_fmt_float(val.get('z_max'))} "
            f"rhw={_fmt_float(val.get('rhw_mean'))}/{_fmt_float(val.get('rhw_max'))} "
            f"consistency={'ok' if val.get('consistency_ok') else 'FAIL'}"
        )
        if val.get("stored_pass") is True:
            print("    validation.pass=true (embedded expected baseline matched)")
        else:
            try:
                expected = json.dumps(
                    val.get("embedded_expected"), ensure_ascii=False, sort_keys=True
                )
            except (TypeError, ValueError):
                expected = repr(val.get("embedded_expected"))
            print(
                f"    NOTE: validation.pass={json.dumps(val.get('stored_pass'))}; "
                f"embedded expected={expected} -> stale audit metadata "
                "(Round-309 baseline), not a dense exit threshold"
            )
    for s in ro.get("sample_sets") or []:
        label = "GATED" if s.get("gated") else "report-only"
        if not s.get("present"):
            print(f"  sample_set {s['name']} interior_scene [{label}]: not present")
        elif "error" in s:
            print(
                f"  sample_set {s['name']} interior_scene [{label}]: "
                f"cannot summarize ({s['error']})"
            )
        else:
            sc = s["counts"]
            print(
                f"  sample_set {s['name']} interior_scene [{label}]: "
                f"both={sc['both']} engine_only={sc['engine_only']} "
                f"journal_only={sc['journal_only']} neither={sc['neither']} "
                f"agreement={_fmt_float(s.get('coverage_agreement'))} "
                f"pair_bad={s.get('pair_bad')} "
                f"z={_fmt_float(s.get('z_mean'))}/{_fmt_float(s.get('z_max'))} "
                f"rhw={_fmt_float(s.get('rhw_mean'))}/{_fmt_float(s.get('rhw_max'))} "
                f"consistency={'ok' if s.get('consistency_ok') else 'FAIL'}"
            )
    print(f"stage4 dense numeric gate: {status} (mode={mode})")


# ---------------------------------------------------------------------------
# Provenance
# ---------------------------------------------------------------------------
def _sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1 << 20), b""):
            digest.update(chunk)
    return digest.hexdigest()


def _display_path(path: Path) -> str:
    try:
        return path.resolve().relative_to(ROOT).as_posix()
    except (OSError, ValueError):
        return path.as_posix()


def _display_recorded_path(value) -> str:
    if not isinstance(value, str):
        return str(value)
    try:
        return Path(value).resolve().relative_to(ROOT).as_posix()
    except (OSError, ValueError):
        return value


def _iso_mtime_utc(path: Path):
    try:
        return datetime.fromtimestamp(path.stat().st_mtime, tz=timezone.utc).strftime(
            "%Y-%m-%dT%H:%M:%SZ"
        )
    except OSError:
        return None


def build_provenance(path: Path, data: dict) -> dict:
    prov = {
        "json_path": _display_path(path),
        "json_sha256": _sha256_file(path),
        "json_bytes": path.stat().st_size,
        "json_mtime_utc": _iso_mtime_utc(path),
    }
    raw_inputs = data.get("inputs")
    if isinstance(raw_inputs, dict):
        audit_inputs = {}
        for key in ("rvx", "world"):
            value = raw_inputs.get(key)
            recorded = raw_inputs.get(key + "_sha256")
            entry = {
                "path": value if isinstance(value, str) else None,
                "recorded_sha256": recorded if isinstance(recorded, str) else None,
                "actual_sha256": None,
                "current_status": "unavailable",
            }
            if isinstance(value, str):
                candidate = Path(value)
                try:
                    if candidate.is_file():
                        actual = _sha256_file(candidate)
                        entry["actual_sha256"] = actual
                        entry["current_status"] = (
                            "match"
                            if isinstance(recorded, str)
                            and actual.lower() == recorded.lower()
                            else "mismatch"
                        )
                except OSError:
                    entry["current_status"] = "unavailable"
            audit_inputs[key] = entry
        for key in ("journal_dir", "note"):
            if key in raw_inputs:
                audit_inputs[key] = raw_inputs[key]
        prov["audit_inputs"] = audit_inputs
    return prov


def verify_provenance_inputs(provenance: dict) -> list:
    problems = []
    audit_inputs = provenance.get("audit_inputs")
    if not isinstance(audit_inputs, dict):
        return ["audit JSON has no `inputs` provenance block"]
    for key in ("rvx", "world"):
        entry = audit_inputs.get(key)
        if not isinstance(entry, dict):
            problems.append(f"missing recorded input provenance for {key}")
            continue
        status = entry.get("current_status")
        if status != "match":
            problems.append(
                f"{key} {entry.get('path')!r}: current file status is {status!r}, "
                f"recorded sha256={entry.get('recorded_sha256')!r}"
            )
    journal_dir = audit_inputs.get("journal_dir")
    if isinstance(journal_dir, str) and not Path(journal_dir).is_dir():
        problems.append(f"journal_dir not present: {journal_dir!r}")
    return problems


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument(
        "--json",
        dest="json_path",
        type=Path,
        default=DEFAULT_JSON,
        help=(
            "dense audit JSON (default: build/recon/dense_audit_results.json)"
        ),
    )
    parser.add_argument(
        "--mode",
        choices=tuple(THRESHOLD_SPECS),
        default="target",
        help=(
            "target = Stage-4 exit thresholds; regression = Round-314 safety "
            "baseline (default: target)"
        ),
    )
    parser.add_argument(
        "--out",
        type=Path,
        default=None,
        help="optional path to write the machine-readable gate report JSON",
    )
    parser.add_argument(
        "--verify-inputs",
        action="store_true",
        help=(
            "exit 2 unless the rvx/world files recorded by the audit JSON still match "
            "their recorded sha256 (guards against a stale JSON)"
        ),
    )
    args = parser.parse_args(argv)

    try:
        data = read_input(args.json_path)
        report = evaluate(data, args.mode)
        report["provenance"] = build_provenance(args.json_path, data)
        if args.verify_inputs:
            problems = verify_provenance_inputs(report["provenance"])
            if problems:
                raise GateInputError(
                    "input provenance check failed: " + "; ".join(problems)
                )
    except GateInputError as exc:
        print(f"ERROR stage4 dense numeric gate: {exc}", file=sys.stderr)
        return 2
    except OSError as exc:
        print(f"ERROR stage4 dense numeric gate: {exc}", file=sys.stderr)
        return 2

    print_report(report)
    if args.out is not None:
        try:
            args.out.parent.mkdir(parents=True, exist_ok=True)
            args.out.write_text(
                json.dumps(report, indent=2, ensure_ascii=False) + "\n",
                encoding="utf-8",
                newline="\n",
            )
        except OSError as exc:
            print(
                f"ERROR stage4 dense numeric gate: cannot write {args.out}: {exc}",
                file=sys.stderr,
            )
            return 2
    return 0 if report["ok"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
