#!/usr/bin/env python3
"""Round 349 regression test for Racer ai_power_factor (0x81C)."""
from __future__ import annotations

import json
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
GOLDEN = ROOT / "docs/data/pairfinal_state.json"
YAML = ROOT / "docs/memory_symbols.yaml"
WANT = [
    1.0,
    0.9239999651908875,
    0.8008000254631042,
    0.9239999651908875,
    0.8359999656677246,
    0.9239999651908875,
    0.8109199404716492,
    0.8008000254631042,
]


class RacerAiPowerFactorTests(unittest.TestCase):
    def test_yaml_declares_ai_power_factor(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        f = next(f for f in syms["layouts"]["Racer"]["fields"] if f["name"] == "ai_power_factor")
        self.assertEqual((f["offset"], f["type"], f["confidence"]), (0x81C, "f32", "inferred"))
        self.assertIn("sub_411230", f["evidence"])
        self.assertIn("sub_4107B0", f["evidence"])
        self.assertIn("sub_41D1F0", f["evidence"])

    def test_golden_values(self):
        racers = json.loads(GOLDEN.read_text(encoding="utf-8"))["instances"]["racers"]
        self.assertEqual(len(racers), 8)
        for r, w in zip(racers, WANT):
            self.assertAlmostEqual(r["ai_power_factor"], w, places=7)


if __name__ == "__main__":
    unittest.main()
