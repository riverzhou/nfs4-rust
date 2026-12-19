#!/usr/bin/env python3
"""Round 343 regression tests for Racer tire_curve_param_0..3 (0x538..0x544)."""
from __future__ import annotations

import json
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
GOLDEN = ROOT / "docs/data/pairfinal_state.json"
YAML = ROOT / "docs/memory_symbols.yaml"

WANT = [0.05000000074505806, 0.3125, 0.4166666269302368, 8.0]
OFFSETS = [0x538, 0x53C, 0x540, 0x544]


class RacerTireCurveTests(unittest.TestCase):
    def test_yaml_declares_inferred_fields(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        fields = {f["name"]: f for f in syms["layouts"]["Racer"]["fields"]}
        for i, off in enumerate(OFFSETS):
            f = fields[f"tire_curve_param_{i}"]
            self.assertEqual((f["offset"], f["type"], f["confidence"]), (off, "f32", "inferred"))
            self.assertIn("sub_4FCAD0", f["evidence"])
            self.assertIn("5008C0", f["evidence"])
            self.assertIn("500AD0", f["evidence"])

    def test_golden_values_all_racers(self):
        racers = json.loads(GOLDEN.read_text(encoding="utf-8"))["instances"]["racers"]
        self.assertEqual(len(racers), 8)
        for r in racers:
            for i, w in enumerate(WANT):
                self.assertAlmostEqual(r[f"tire_curve_param_{i}"], w, places=8)


if __name__ == "__main__":
    unittest.main()
