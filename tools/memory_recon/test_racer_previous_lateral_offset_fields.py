#!/usr/bin/env python3
"""Round 355 regression test for Racer previous_lateral_offset (0x1A0)."""
from __future__ import annotations

import json
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
GOLDEN = ROOT / "docs/data/pairfinal_state.json"
YAML = ROOT / "docs/memory_symbols.yaml"
WANT = [
    -2.393887996673584,
    1.5193339586257935,
    -2.4610025882720947,
    1.4735757112503052,
    -2.540210485458374,
    1.5402088165283203,
    -2.627983570098877,
    1.7736012935638428,
]


class RacerPreviousLateralOffsetTests(unittest.TestCase):
    def test_yaml_declares_previous_lateral_offset(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        f = next(f for f in syms["layouts"]["Racer"]["fields"] if f["name"] == "previous_lateral_offset")
        self.assertEqual((f["offset"], f["type"], f["confidence"]), (0x1A0, "f32", "inferred"))
        self.assertIn("sub_4F63D0", f["evidence"])
        self.assertIn("sub_448680", f["evidence"])

    def test_golden_values_and_sign_relation(self):
        racers = json.loads(GOLDEN.read_text(encoding="utf-8"))["instances"]["racers"]
        self.assertEqual(len(racers), 8)
        for r, w in zip(racers, WANT):
            self.assertAlmostEqual(r["previous_lateral_offset"], w, places=6)
            self.assertEqual(r["previous_lateral_offset"] < 0, r["lateral_offset"] < 0)


if __name__ == "__main__":
    unittest.main()
