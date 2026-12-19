#!/usr/bin/env python3
"""Round 351 regression test for Racer lane_speed_base (0x808)."""
from __future__ import annotations

import json
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
GOLDEN = ROOT / "docs/data/pairfinal_state.json"
YAML = ROOT / "docs/memory_symbols.yaml"
WANT = [0.0, -2.0, -2.0, -2.0, -2.0, -2.0, -2.0, -2.25]


class RacerLaneSpeedBaseTests(unittest.TestCase):
    def test_yaml_declares_lane_speed_base(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        f = next(f for f in syms["layouts"]["Racer"]["fields"] if f["name"] == "lane_speed_base")
        self.assertEqual((f["offset"], f["type"], f["confidence"]), (0x808, "f32", "inferred"))
        self.assertIn("sub_403430", f["evidence"])
        self.assertIn("sub_401670", f["evidence"])

    def test_golden_values(self):
        racers = json.loads(GOLDEN.read_text(encoding="utf-8"))["instances"]["racers"]
        self.assertEqual(len(racers), 8)
        for r, w in zip(racers, WANT):
            self.assertEqual(r["lane_speed_base"], w)


if __name__ == "__main__":
    unittest.main()
