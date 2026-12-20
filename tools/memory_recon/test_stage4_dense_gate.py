#!/usr/bin/env python3
"""Unit / self-checks for stage4_dense_gate.py (numeric JSON only; no images).

Run from the repository root:
  python tools/memory_recon/test_stage4_dense_gate.py -v
  python -m unittest discover -s tools/memory_recon -p "test_stage4_dense_gate.py" -v

The real-data tests use build/recon/dense_audit_results.json when present and
are skipped otherwise. They assert the Round-316 measured result: target PASS
(10/10 threshold checks, 12/12 integrity checks) and regression PASS. No
reference image / screenshot / MAE / SSIM is touched.
"""
from __future__ import annotations

import contextlib
import copy
import io
import json
import math
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
if str(HERE) not in sys.path:
    sys.path.insert(0, str(HERE))

import stage4_dense_gate as gate  # noqa: E402

GATE = HERE / "stage4_dense_gate.py"
WRAPPER = ROOT / "scripts" / "check_stage4_dense.sh"
REAL_JSON = ROOT / "build" / "recon" / "dense_audit_results.json"

HEADER_4K = "# NFS4RVXD1 lw=3840 lh=2160 verts=1 batches=1"


def _find_bash():
    """Prefer the Git-for-Windows MSYS bash over a WSL bash shim on Windows."""
    override = os.environ.get("STAGE4_TEST_BASH")
    if override:
        return override
    if os.name == "nt":
        for env_key in ("ProgramFiles", "ProgramFiles(x86)"):
            base = os.environ.get(env_key)
            if not base:
                continue
            candidate = Path(base) / "Git" / "usr" / "bin" / "bash.exe"
            if candidate.is_file():
                return str(candidate)
    return shutil.which("bash")


BASH = _find_bash()


def make_report(
    *,
    both: int = 25401,
    engine_only: int = 0,
    journal_only: int = 0,
    neither: int = 3399,
    agreement=None,
    pair_bad: int = 0,
    z_mean=0.0003,
    z_max=0.009,
    rhw_mean=0.0004,
    rhw_max=0.011,
    grid_points: int = 32640,
    interior_points: int = 28800,
    include_inputs: bool = True,
):
    """Build a minimal schema-1 dense audit JSON fixture."""
    view_points = interior_points
    if agreement is None:
        agreement = (both + neither) / view_points if view_points else 0.0
    view = {
        "label": "grid_240x136:interior_scene",
        "points": view_points,
        "counts": {
            "both": both,
            "engine_only": engine_only,
            "journal_only": journal_only,
            "neither": neither,
        },
        "coverage_agreement": agreement,
        "both_z_abs_diff": {"count": both, "mean": z_mean, "max": z_max},
        "both_rhw_abs_diff": {"count": both, "mean": rhw_mean, "max": rhw_max},
        "top_pair": {
            "both": both,
            "correct": both - pair_bad,
            "mismatch": pair_bad,
            "correct_fraction": (both - pair_bad) / both if both else 0.0,
        },
    }
    data = {
        "schema": 1,
        "tool": "unit-test-fixture",
        "geometry_scale": {"engine_clipped": {"header": HEADER_4K}},
        "sample_sets": {
            "grid_240x136": {
                "points": grid_points,
                "interior_points": interior_points,
                "band_top": 120,
                "band_bottom": 2040,
                "interior_definition": "[120,2040)",
                "interior_scene": view,
            }
        },
    }
    if include_inputs:
        data["inputs"] = {
            "rvx": "unit-test-nonexistent-rvx.tsv",
            "rvx_sha256": "0" * 64,
            "world": "unit-test-nonexistent-world.tsv",
            "world_sha256": "1" * 64,
            "journal_dir": "unit-test-nonexistent-journal",
            "note": "unit test fixture",
        }
    return data


def target_boundary(**overrides):
    params = dict(
        both=25401,
        engine_only=0,
        journal_only=0,
        neither=3399,
        pair_bad=0,
        z_mean=0.001,
        z_max=0.010,
        rhw_mean=0.001,
        rhw_max=0.0125,
    )
    params.update(overrides)
    return make_report(**params)


def round316_report():
    """The real Round-316 measured numbers as a standalone fixture."""
    return make_report(
        both=25401,
        engine_only=0,
        journal_only=0,
        neither=3399,
        pair_bad=0,
        z_mean=9.043426659342086e-07,
        z_max=9.044109272027256e-05,
        rhw_mean=1.0511690752903095e-06,
        rhw_max=0.00011283380397701659,
    )


def failed_names(report):
    return [c["name"] for c in report["checks"] if not c["ok"]]


def run_gate_main(args):
    stdout = io.StringIO()
    stderr = io.StringIO()
    with contextlib.redirect_stdout(stdout), contextlib.redirect_stderr(stderr):
        rc = gate.main(args)
    return rc, stdout.getvalue(), stderr.getvalue()


class TargetModeTests(unittest.TestCase):
    def test_target_boundary_passes(self):
        report = gate.evaluate(target_boundary(), "target")
        self.assertTrue(report["ok"])
        self.assertEqual(report["exit_code"], 0)
        self.assertEqual(failed_names(report), [])
        self.assertTrue(report["integrity_ok"])
        self.assertEqual(report["checks_passed"], report["checks_total"])

    def test_target_just_over_each_threshold_fails(self):
        cases = [
            ("z_mean", 0.0010001, "z mean (both_z_abs_diff.mean)"),
            ("z_max", 0.0100001, "z max (both_z_abs_diff.max)"),
            ("rhw_mean", 0.0010001, "rhw mean (both_rhw_abs_diff.mean)"),
            ("rhw_max", 0.0125001, "rhw max (both_rhw_abs_diff.max)"),
            ("pair_bad", 1, "pair_bad (top_pair.mismatch)"),
        ]
        for param, value, expected_name in cases:
            with self.subTest(param=param, value=value):
                report = gate.evaluate(target_boundary(**{param: value}), "target")
                self.assertFalse(report["ok"])
                self.assertTrue(report["integrity_ok"])
                self.assertEqual(failed_names(report), [expected_name])
                failing = [c for c in report["checks"] if not c["ok"]][0]
                self.assertGreater(failing["gap"], 0)

    def test_target_count_gates(self):
        report = gate.evaluate(target_boundary(both=25400, neither=3400), "target")
        self.assertFalse(report["ok"])
        self.assertEqual(
            failed_names(report),
            ["counts.both", "counts.neither"],
        )
        self.assertTrue(report["integrity_ok"])

        report = gate.evaluate(
            target_boundary(both=25400, engine_only=1, neither=3399), "target"
        )
        self.assertFalse(report["ok"])
        self.assertEqual(
            failed_names(report),
            ["counts.both", "counts.engine_only", "coverage_agreement"],
        )
        self.assertTrue(report["integrity_ok"])

        report = gate.evaluate(
            target_boundary(both=25400, journal_only=1, neither=3399), "target"
        )
        self.assertFalse(report["ok"])
        self.assertEqual(
            failed_names(report),
            ["counts.both", "counts.journal_only", "coverage_agreement"],
        )
        self.assertTrue(report["integrity_ok"])

    def test_target_integrity_failure_fails(self):
        report = gate.evaluate(target_boundary(agreement=0.9999), "target")
        self.assertFalse(report["ok"])
        self.assertFalse(report["integrity_ok"])
        self.assertEqual(failed_names(report), ["coverage_agreement"])
        self.assertTrue(
            any(f.startswith("integrity: coverage_agreement") for f in report["failures"])
        )

        report = gate.evaluate(target_boundary(grid_points=30000), "target")
        self.assertFalse(report["ok"])
        self.assertFalse(report["integrity_ok"])
        self.assertTrue(
            any("grid shape is 240x136" in f for f in report["failures"])
        )

    def test_target_round316_report_passes_all_checks(self):
        report = gate.evaluate(round316_report(), "target")
        self.assertTrue(report["ok"])
        self.assertEqual(report["exit_code"], 0)
        self.assertTrue(report["integrity_ok"])
        self.assertEqual(report["integrity_passed"], report["integrity_total"])
        self.assertEqual(report["integrity_passed"], 12)
        self.assertEqual(report["checks_passed"], 10)
        self.assertEqual(report["checks_total"], 10)
        self.assertEqual(failed_names(report), [])
        self.assertEqual(report["failures"], [])
        by_metric = {c["metric"]: c for c in report["checks"]}
        self.assertEqual(by_metric["pair_bad"]["gap"], 0)
        self.assertTrue(by_metric["both"]["ok"])
        self.assertEqual(by_metric["both"]["gap"], 0)
        self.assertTrue(by_metric["journal_only"]["ok"])
        self.assertEqual(by_metric["journal_only"]["gap"], 0)
        self.assertTrue(by_metric["agreement"]["ok"])
        self.assertAlmostEqual(by_metric["agreement"]["gap"], 0.0, places=15)
        for metric in ("z_mean", "z_max", "rhw_mean", "rhw_max"):
            self.assertTrue(by_metric[metric]["ok"], metric)
            self.assertLess(by_metric[metric]["gap"], 0)


class RegressionModeTests(unittest.TestCase):
    def test_round316_baseline_passes_regression(self):
        report = gate.evaluate(round316_report(), "regression")
        self.assertTrue(report["ok"])
        self.assertEqual(report["exit_code"], 0)
        self.assertEqual(failed_names(report), [])
        self.assertEqual(report["checks_passed"], 10)
        self.assertTrue(report["integrity_ok"])
        by_metric = {c["metric"]: c for c in report["checks"]}
        self.assertEqual(by_metric["pair_bad"]["actual"], 0)
        self.assertEqual(by_metric["pair_bad"]["gap"], 0)
        self.assertEqual(by_metric["both"]["gap"], 0)
        self.assertEqual(by_metric["journal_only"]["gap"], 0)
        self.assertAlmostEqual(by_metric["agreement"]["gap"], 0.0, places=15)
        for metric in ("z_mean", "z_max", "rhw_mean", "rhw_max"):
            self.assertTrue(by_metric[metric]["ok"], metric)
            self.assertLess(by_metric[metric]["gap"], 0)

    def test_regression_boundary_passes(self):
        report = gate.evaluate(
            make_report(
                both=25401,
                journal_only=0,
                neither=3399,
                pair_bad=0,
                z_mean=0.000001,
                z_max=0.0001,
                rhw_mean=0.0000012,
                rhw_max=0.00012,
            ),
            "regression",
        )
        self.assertTrue(report["ok"], report["failures"])

    def test_regression_just_over_each_threshold_fails(self):
        boundary = dict(
            both=25401,
            journal_only=0,
            neither=3399,
            pair_bad=0,
            z_mean=0.000001,
            z_max=0.0001,
            rhw_mean=0.0000012,
            rhw_max=0.00012,
        )
        cases = [
            ("pair_bad", 1, "pair_bad (top_pair.mismatch)"),
            ("z_mean", 0.0000010001, "z mean (both_z_abs_diff.mean)"),
            ("z_max", 0.0001001, "z max (both_z_abs_diff.max)"),
            ("rhw_mean", 0.0000012001, "rhw mean (both_rhw_abs_diff.mean)"),
            ("rhw_max", 0.0001201, "rhw max (both_rhw_abs_diff.max)"),
        ]
        for param, value, expected_name in cases:
            with self.subTest(param=param, value=value):
                params = copy.deepcopy(boundary)
                params[param] = value
                report = gate.evaluate(make_report(**params), "regression")
                self.assertFalse(report["ok"])
                self.assertTrue(report["integrity_ok"])
                self.assertEqual(failed_names(report), [expected_name])
                failing = [c for c in report["checks"] if not c["ok"]][0]
                self.assertGreater(failing["gap"], 0)

    def test_regression_count_regression_fails(self):
        report = gate.evaluate(
            make_report(
                both=25400,
                neither=3400,
                pair_bad=0,
                z_mean=9.043426659342086e-07,
                z_max=9.044109272027256e-05,
                rhw_mean=1.0511690752903095e-06,
                rhw_max=0.00011283380397701659,
            ),
            "regression",
        )
        self.assertFalse(report["ok"])
        self.assertEqual(failed_names(report), ["counts.both", "counts.neither"])
        self.assertTrue(report["integrity_ok"])

        # One journal-only point drops valid coverage agreement below 1.0.
        report = gate.evaluate(
            make_report(
                both=25401,
                journal_only=1,
                neither=3398,
                pair_bad=0,
                z_mean=9.043426659342086e-07,
                z_max=9.044109272027256e-05,
                rhw_mean=1.0511690752903095e-06,
                rhw_max=0.00011283380397701659,
            ),
            "regression",
        )
        self.assertFalse(report["ok"])
        self.assertTrue(report["integrity_ok"])
        self.assertEqual(
            failed_names(report),
            ["counts.journal_only", "coverage_agreement"],
        )


class MissingFieldTests(unittest.TestCase):
    def assertMissing(self, data, fragment):
        with self.assertRaises(gate.GateInputError) as cm:
            gate.evaluate(data, "target")
        self.assertIn(fragment, str(cm.exception))

    def test_missing_required_fields_raise_input_error(self):
        cases = [
            (
                lambda d: d["sample_sets"]["grid_240x136"]["interior_scene"].pop("counts"),
                "counts",
            ),
            (
                lambda d: d["sample_sets"]["grid_240x136"]["interior_scene"]["counts"].pop(
                    "engine_only"
                ),
                "engine_only",
            ),
            (
                lambda d: d["sample_sets"]["grid_240x136"]["interior_scene"][
                    "both_z_abs_diff"
                ].pop("max"),
                "both_z_abs_diff.max",
            ),
            (
                lambda d: d["sample_sets"]["grid_240x136"]["interior_scene"][
                    "both_rhw_abs_diff"
                ].pop("mean"),
                "both_rhw_abs_diff.mean",
            ),
            (
                lambda d: d["sample_sets"]["grid_240x136"]["interior_scene"][
                    "top_pair"
                ].pop("mismatch"),
                "top_pair.mismatch",
            ),
            (
                lambda d: d["sample_sets"]["grid_240x136"].pop("interior_scene"),
                "interior_scene",
            ),
            (
                lambda d: d["sample_sets"].pop("grid_240x136"),
                "grid_240x136",
            ),
            (lambda d: d.pop("geometry_scale"), "geometry_scale"),
            (lambda d: d.pop("schema"), "schema"),
        ]
        for mutate, fragment in cases:
            with self.subTest(fragment=fragment):
                data = target_boundary()
                mutate(data)
                self.assertMissing(data, fragment)

    def test_wrong_types_and_unsupported_schema_raise(self):
        data = target_boundary()
        data["sample_sets"]["grid_240x136"]["interior_scene"]["counts"]["both"] = "25401"
        with self.assertRaises(gate.GateInputError):
            gate.evaluate(data, "target")

        data = target_boundary()
        data["schema"] = 2
        with self.assertRaises(gate.GateInputError) as cm:
            gate.evaluate(data, "target")
        self.assertIn("unsupported dense audit schema", str(cm.exception))

        data = target_boundary()
        data["sample_sets"]["grid_240x136"]["interior_scene"]["both_z_abs_diff"][
            "max"
        ] = math.nan
        with self.assertRaises(gate.GateInputError):
            gate.evaluate(data, "target")

        data = target_boundary()
        data["sample_sets"]["grid_240x136"]["interior_scene"]["points"] = 28800.5
        with self.assertRaises(gate.GateInputError):
            gate.evaluate(data, "target")

    def test_missing_null_stat_does_not_crash(self):
        data = target_boundary()
        view = data["sample_sets"]["grid_240x136"]["interior_scene"]
        view["both_z_abs_diff"]["mean"] = None
        view["both_z_abs_diff"]["max"] = None
        report = gate.evaluate(data, "target")
        self.assertFalse(report["ok"])
        failed = [c["metric"] for c in report["checks"] if not c["ok"]]
        self.assertIn("z_mean", failed)
        self.assertIn("z_max", failed)
        self.assertTrue(all(c["gap"] is None for c in report["checks"] if c["metric"] in ("z_mean", "z_max")))

    def test_optional_report_only_sections_are_tolerant(self):
        data = target_boundary()
        data["validation"] = {"counts": {"both": 1}}  # incomplete optional block
        data["sample_sets"]["grid_120x68"] = {"interior_scene": {}}
        report = gate.evaluate(data, "target")
        self.assertTrue(report["ok"])
        self.assertTrue(report["integrity_ok"])
        val = report["report_only"]["validation"]
        self.assertTrue(val["present"])
        self.assertIn("error", val)
        self.assertEqual(len(report["report_only"]["sample_sets"]), 2)

    def test_report_only_does_not_change_exit_code(self):
        # target boundary passes even with a bad optional validation block.
        data = target_boundary()
        data["validation"] = {
            "counts": {"both": 0, "engine_only": 1, "journal_only": 0, "neither": 0},
            "z": {"count": 0, "mean": None, "max": None},
            "rhw": {"count": 0, "mean": None, "max": None},
            "top_pair": {"both": 0, "correct": 0, "mismatch": 0},
            "pass": False,
            "expected": {"stale": True},
        }
        report = gate.evaluate(data, "target")
        self.assertTrue(report["ok"])


class CliTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.dir = Path(self.tmp.name)

    def tearDown(self):
        self.tmp.cleanup()

    def write(self, name: str, data) -> Path:
        path = self.dir / name
        if isinstance(data, str):
            path.write_text(data, encoding="utf-8")
        else:
            path.write_text(json.dumps(data), encoding="utf-8")
        return path

    def test_exit_codes_for_fixture_files(self):
        passing_path = self.write("round316.json", round316_report())
        out_path = self.dir / "out_target.json"
        rc, stdout, stderr = run_gate_main(
            ["--json", str(passing_path), "--mode", "target", "--out", str(out_path)]
        )
        self.assertEqual(rc, 0, stderr)
        self.assertIn("PASS", stdout)
        self.assertNotIn("FAIL", stdout)
        self.assertTrue(out_path.is_file())
        report = json.loads(out_path.read_text(encoding="utf-8"))
        self.assertTrue(report["ok"])
        self.assertEqual(report["exit_code"], 0)
        self.assertEqual(report["mode"], "target")
        self.assertEqual(
            report["provenance"]["json_sha256"], gate._sha256_file(passing_path)
        )

        out_path2 = self.dir / "out_regression.json"
        rc, stdout, stderr = run_gate_main(
            ["--json", str(passing_path), "--mode", "regression", "--out", str(out_path2)]
        )
        self.assertEqual(rc, 0)
        self.assertIn("PASS", stdout)
        self.assertNotIn("FAIL", stdout)
        report = json.loads(out_path2.read_text(encoding="utf-8"))
        self.assertTrue(report["ok"])
        self.assertEqual(
            report["provenance"]["json_sha256"], gate._sha256_file(passing_path)
        )

        boundary_path = self.write("target_boundary.json", target_boundary())
        rc, stdout, stderr = run_gate_main(
            ["--json", str(boundary_path), "--mode", "target"]
        )
        self.assertEqual(rc, 0, stderr)
        self.assertIn("PASS", stdout)

        # Target-failure exit code/output remains covered by a boundary fixture.
        failing_path = self.write("target_pair_bad1.json", target_boundary(pair_bad=1))
        out_path3 = self.dir / "out_target_fail.json"
        rc, stdout, stderr = run_gate_main(
            ["--json", str(failing_path), "--mode", "target", "--out", str(out_path3)]
        )
        self.assertEqual(rc, 1)
        self.assertIn("FAIL", stdout)
        self.assertIn(
            "[FAIL] pair_bad (top_pair.mismatch) == 0 | actual=1 | threshold=0 | "
            "gap=+1 (over by 1)",
            stdout,
        )
        self.assertEqual(stdout.count("[FAIL]"), 1)
        report = json.loads(out_path3.read_text(encoding="utf-8"))
        self.assertFalse(report["ok"])
        self.assertEqual(report["exit_code"], 1)

    def test_missing_and_malformed_json_exit_2(self):
        rc, stdout, stderr = run_gate_main(
            ["--json", str(self.dir / "does_not_exist.json")]
        )
        self.assertEqual(rc, 2)
        self.assertIn("ERROR stage4 dense numeric gate", stderr)
        self.assertIn("cannot read input JSON", stderr)

        bad = self.write("bad.json", "{not valid json")
        rc, stdout, stderr = run_gate_main(["--json", str(bad)])
        self.assertEqual(rc, 2)
        self.assertIn("not valid JSON", stderr)

        arr = self.write("array.json", "[]")
        rc, stdout, stderr = run_gate_main(["--json", str(arr)])
        self.assertEqual(rc, 2)
        self.assertIn("root is not an object", stderr)

    def test_missing_field_file_exit_2(self):
        data = target_boundary()
        del data["sample_sets"]["grid_240x136"]["interior_scene"]["both_rhw_abs_diff"]
        path = self.write("missing_field.json", data)
        rc, stdout, stderr = run_gate_main(["--json", str(path)])
        self.assertEqual(rc, 2)
        self.assertIn("ERROR stage4 dense numeric gate", stderr)
        self.assertIn("both_rhw_abs_diff", stderr)
        self.assertNotIn("FAIL", stdout)

    def test_verify_inputs_rejects_nonexistent_recorded_files(self):
        path = self.write("round316.json", round316_report())
        rc, stdout, stderr = run_gate_main(
            ["--json", str(path), "--mode", "regression", "--verify-inputs"]
        )
        self.assertEqual(rc, 2)
        self.assertIn("provenance check failed", stderr)


@unittest.skipIf(BASH is None, "bash is not available")
@unittest.skipUnless(WRAPPER.is_file(), "wrapper script missing")
class WrapperTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.dir = Path(self.tmp.name)

    def tearDown(self):
        self.tmp.cleanup()

    def run_wrapper(self, *args):
        # MSYS bash on Windows eats backslashes in argv paths; forward slashes
        # work for both MSYS bash and native python. Use a path relative to the
        # repository cwd so bash never has to interpret a drive-letter script path.
        normalized = [str(a).replace("\\", "/") for a in args]
        return subprocess.run(
            [BASH, "scripts/check_stage4_dense.sh", *normalized],
            cwd=str(ROOT),
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            timeout=120,
        )

    def test_wrapper_target_passes_regression_passes(self):
        path = self.dir / "round316.json"
        path.write_text(json.dumps(round316_report()), encoding="utf-8")
        out_dir = self.dir / "out_target"
        proc = self.run_wrapper(
            "--json", str(path), "--mode", "target", "--out-dir", str(out_dir)
        )
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
        self.assertIn("PASS", proc.stdout)
        self.assertNotIn("FAIL", proc.stdout)
        self.assertTrue((out_dir / "stage4_dense_gate_target.log").is_file())
        gate_json = out_dir / "stage4_dense_gate_target.json"
        self.assertTrue(gate_json.is_file())
        self.assertTrue(json.loads(gate_json.read_text(encoding="utf-8"))["ok"])

        out_dir2 = self.dir / "out_regression"
        proc = self.run_wrapper(
            "--json", str(path), "--mode", "regression", "--out-dir", str(out_dir2)
        )
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
        self.assertIn("PASS", proc.stdout)
        gate_json2 = out_dir2 / "stage4_dense_gate_regression.json"
        self.assertTrue(gate_json2.is_file())
        self.assertTrue(json.loads(gate_json2.read_text(encoding="utf-8"))["ok"])

        fail_path = self.dir / "target_fail.json"
        fail_path.write_text(
            json.dumps(target_boundary(pair_bad=1)), encoding="utf-8"
        )
        out_dir3 = self.dir / "out_target_fail"
        proc = self.run_wrapper(
            "--json", str(fail_path), "--mode", "target", "--out-dir", str(out_dir3)
        )
        self.assertEqual(proc.returncode, 1, proc.stdout + proc.stderr)
        self.assertIn("FAIL", proc.stdout)
        self.assertIn(
            "[FAIL] pair_bad (top_pair.mismatch) == 0 | actual=1 | threshold=0 | "
            "gap=+1 (over by 1)",
            proc.stdout,
        )
        self.assertEqual(proc.stdout.count("[FAIL]"), 1)
        self.assertFalse(
            json.loads(
                (out_dir3 / "stage4_dense_gate_target.json").read_text(encoding="utf-8")
            )["ok"]
        )

    def test_wrapper_missing_json_skip_and_require(self):
        out_dir = self.dir / "out_skip"
        missing = self.dir / "nope.json"
        proc = self.run_wrapper(
            "--json", str(missing), "--mode", "target", "--out-dir", str(out_dir)
        )
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
        self.assertIn("SKIP", proc.stdout)
        self.assertNotIn("PASS", proc.stdout)

        proc = self.run_wrapper(
            "--json", str(missing), "--mode", "target", "--out-dir", str(out_dir),
            "--require",
        )
        self.assertEqual(proc.returncode, 2, proc.stdout + proc.stderr)
        self.assertIn("missing dense audit JSON", proc.stderr)

    def test_wrapper_usage_errors(self):
        proc = self.run_wrapper("--mode", "bogus")
        self.assertEqual(proc.returncode, 2)
        self.assertIn("invalid --mode", proc.stderr)
        proc = self.run_wrapper("--not-a-flag")
        self.assertEqual(proc.returncode, 2)
        self.assertIn("unknown argument", proc.stderr)

    def test_wrapper_malformed_json_exit_2(self):
        bad = self.dir / "bad.json"
        bad.write_text("{broken", encoding="utf-8")
        out_dir = self.dir / "out_bad"
        proc = self.run_wrapper(
            "--json", str(bad), "--mode", "target", "--out-dir", str(out_dir)
        )
        self.assertEqual(proc.returncode, 2, proc.stdout + proc.stderr)
        self.assertTrue((out_dir / "stage4_dense_gate_target.log").is_file())


@unittest.skipUnless(REAL_JSON.is_file(), "build/recon/dense_audit_results.json not present")
class RealDataTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.data = json.loads(REAL_JSON.read_text(encoding="utf-8"))

    def test_real_round316_target_passes_all_checks(self):
        report = gate.evaluate(self.data, "target")
        self.assertTrue(report["ok"], report["failures"])
        self.assertEqual(report["exit_code"], 0)
        self.assertTrue(report["integrity_ok"])
        self.assertEqual(report["integrity_passed"], report["integrity_total"])
        self.assertEqual(report["integrity_passed"], 12)
        self.assertEqual(report["checks_passed"], 10)
        self.assertEqual(report["checks_total"], 10)
        self.assertEqual(failed_names(report), [])
        self.assertEqual(report["failures"], [])
        o = report["observed"]
        self.assertEqual(o["both"], 25401)
        self.assertEqual(o["engine_only"], 0)
        self.assertEqual(o["journal_only"], 0)
        self.assertEqual(o["neither"], 3399)
        self.assertEqual(o["pair_bad"], 0)
        self.assertAlmostEqual(o["agreement"], 1.0, places=15)
        # Round 372: RIVAL_MEASURED_MODELS refit against the exact CameraPose
        # basis; the rival-only ~0.048 px bias disappears from dense depth.
        self.assertAlmostEqual(o["z_mean"], 7.875004210223398e-07, places=17)
        self.assertAlmostEqual(o["z_max"], 1.6074592016801503e-05, places=17)
        self.assertAlmostEqual(o["rhw_mean"], 9.175442762059586e-07, places=17)
        self.assertAlmostEqual(o["rhw_max"], 1.9955241684589328e-05, places=17)
        by_metric = {c["metric"]: c for c in report["checks"]}
        self.assertEqual(by_metric["pair_bad"]["gap"], 0)
        self.assertTrue(by_metric["both"]["ok"])
        self.assertEqual(by_metric["both"]["gap"], 0)
        self.assertTrue(by_metric["journal_only"]["ok"])
        self.assertEqual(by_metric["journal_only"]["gap"], 0)
        self.assertTrue(by_metric["agreement"]["ok"])
        self.assertAlmostEqual(by_metric["agreement"]["gap"], 0.0, places=15)
        for metric in ("z_mean", "z_max", "rhw_mean", "rhw_max"):
            self.assertTrue(by_metric[metric]["ok"], metric)
            self.assertLess(by_metric[metric]["gap"], 0)

    def test_real_round316_regression_passes(self):
        report = gate.evaluate(self.data, "regression")
        self.assertTrue(report["ok"], report["failures"])
        self.assertEqual(report["exit_code"], 0)
        self.assertEqual(report["checks_passed"], 10)
        self.assertEqual(report["checks_total"], 10)
        self.assertTrue(report["integrity_ok"])
        self.assertEqual(failed_names(report), [])
        self.assertEqual(report["failures"], [])
        by_metric = {c["metric"]: c for c in report["checks"]}
        self.assertEqual(by_metric["pair_bad"]["actual"], 0)
        self.assertEqual(by_metric["pair_bad"]["gap"], 0)
        self.assertEqual(by_metric["both"]["gap"], 0)
        self.assertEqual(by_metric["journal_only"]["gap"], 0)
        self.assertAlmostEqual(by_metric["agreement"]["gap"], 0.0, places=15)
        self.assertTrue(by_metric["z_mean"]["ok"])
        self.assertTrue(by_metric["z_max"]["ok"])
        self.assertTrue(by_metric["rhw_mean"]["ok"])
        self.assertTrue(by_metric["rhw_max"]["ok"])
        self.assertAlmostEqual(
            -by_metric["z_mean"]["gap"], 0.000001 - 7.875004210223398e-07, places=17
        )
        self.assertAlmostEqual(
            -by_metric["z_max"]["gap"], 0.0001 - 1.6074592016801503e-05, places=17
        )
        self.assertAlmostEqual(
            -by_metric["rhw_mean"]["gap"], 0.0000012 - 9.175442762059586e-07, places=17
        )
        self.assertAlmostEqual(
            -by_metric["rhw_max"]["gap"], 0.00012 - 1.9955241684589328e-05, places=17
        )

    def test_real_report_only_blocks_are_consistent(self):
        report = gate.evaluate(self.data, "target")
        ro = report["report_only"]
        val = ro["validation"]
        self.assertTrue(val["present"])
        self.assertTrue(val["consistency_ok"])
        self.assertEqual(val["counts"], {"both": 252, "engine_only": 0, "journal_only": 0, "neither": 36})
        self.assertFalse(val["stored_pass"])
        self.assertEqual(val["embedded_expected"]["pair_bad"], 6)
        self.assertEqual(val["pair_bad"], 0)
        by_name = {s["name"]: s for s in ro["sample_sets"]}
        self.assertEqual(
            list(by_name),
            [
                "grid_240x136",
                "grid_120x68",
                "jitter_120x68",
                "random_full_20000",
                "random_interior_20000",
            ],
        )
        for s in by_name.values():
            self.assertTrue(s["present"])
            self.assertTrue(s["consistency_ok"], s)
        self.assertTrue(by_name["grid_240x136"]["gated"])
        self.assertFalse(by_name["grid_120x68"]["gated"])
        self.assertFalse(by_name["random_interior_20000"]["gated"])
        self.assertEqual(by_name["grid_120x68"]["counts"]["both"], 6371)
        self.assertEqual(by_name["grid_120x68"]["pair_bad"], 0)
        self.assertEqual(by_name["random_interior_20000"]["counts"]["both"], 17622)
        # Round 371 removed the STBK/STR1 sign-pair mismatch; Round 372 refit
        # the rival models to the exact camera so all report-only sets agree.
        self.assertEqual(by_name["random_interior_20000"]["pair_bad"], 0)
        self.assertEqual(by_name["random_full_20000"]["pair_bad"], 0)

    def test_real_json_cli_exit_codes_and_output(self):
        tmp = tempfile.TemporaryDirectory()
        try:
            out_path = Path(tmp.name) / "gate_target.json"
            rc, stdout, stderr = run_gate_main(
                ["--json", str(REAL_JSON), "--mode", "target", "--out", str(out_path)]
            )
            self.assertEqual(rc, 0)
            self.assertIn("PASS", stdout)
            self.assertNotIn("FAIL", stdout)
            report = json.loads(out_path.read_text(encoding="utf-8"))
            self.assertTrue(report["ok"])
            self.assertEqual(report["exit_code"], 0)
            self.assertEqual(len(report["provenance"]["json_sha256"]), 64)

            rc, stdout, stderr = run_gate_main(
                ["--json", str(REAL_JSON), "--mode", "regression"]
            )
            self.assertEqual(rc, 0)
            self.assertIn("PASS", stdout)
            self.assertNotIn("FAIL", stdout)
        finally:
            tmp.cleanup()


if __name__ == "__main__":
    unittest.main(verbosity=2)
