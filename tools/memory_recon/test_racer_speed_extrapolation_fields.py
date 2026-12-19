#!/usr/bin/env python3
"""Round 352 regression test for Racer speed_extrapolation_factor (0x6B0)."""
from __future__ import annotations

import json
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
GOLDEN = ROOT / "docs/data/pairfinal_state.json"
YAML = ROOT / "docs/memory_symbols.yaml"
WANT = [
    0.0,
    1.064206838607788,
    1.002817153930664,
    1.1901781558990479,
    0.6180004477500916,
    0.7197750210762024,
    1.1901781558990479,
    1.002817153930664,
]


class RacerSpeedExtrapolationFactorTests(unittest.TestCase):
    def test_yaml_declares_factor(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        f = next(f for f in syms["layouts"]["Racer"]["fields"] if f["name"] == "speed_extrapolation_factor")
        self.assertEqual((f["offset"], f["type"], f["confidence"]), (0x6B0, "f32", "inferred"))
        self.assertIn("sub_4123A0", f["evidence"])
        self.assertIn("sub_411230", f["evidence"])

    def test_golden_values(self):
        racers = json.loads(GOLDEN.read_text(encoding="utf-8"))["instances"]["racers"]
        self.assertEqual(len(racers), 8)
        for r, w in zip(racers, WANT):
            self.assertAlmostEqual(r["speed_extrapolation_factor"], w, places=6)


if __name__ == "__main__":
    unittest.main()
