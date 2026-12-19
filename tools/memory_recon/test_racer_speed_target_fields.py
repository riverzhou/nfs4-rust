#!/usr/bin/env python3
"""Round 350 regression test for Racer speed_target (0x804)."""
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
    73.4276123046875,
    62.692161560058594,
    75.66533660888672,
    59.26311111450195,
    67.30921936035156,
    66.40533447265625,
    62.692161560058594,
]


class RacerSpeedTargetTests(unittest.TestCase):
    def test_yaml_declares_speed_target(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        f = next(f for f in syms["layouts"]["Racer"]["fields"] if f["name"] == "speed_target")
        self.assertEqual((f["offset"], f["type"], f["confidence"]), (0x804, "f32", "inferred"))
        self.assertIn("sub_411230", f["evidence"])
        self.assertIn("sub_401670", f["evidence"])
        self.assertIn("sub_403430", f["evidence"])

    def test_golden_values(self):
        racers = json.loads(GOLDEN.read_text(encoding="utf-8"))["instances"]["racers"]
        self.assertEqual(len(racers), 8)
        for r, w in zip(racers, WANT):
            self.assertAlmostEqual(r["speed_target"], w, places=5)


if __name__ == "__main__":
    unittest.main()
