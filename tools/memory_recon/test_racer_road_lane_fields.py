#!/usr/bin/env python3
"""Round 347 regression tests for Racer road lane indices at 0x5C4/0x5C8/0x5CC."""
from __future__ import annotations

import json
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
GOLDEN = ROOT / "docs/data/pairfinal_state.json"
YAML = ROOT / "docs/memory_symbols.yaml"
NAMES = ["road_lane_index", "road_lane_index_left_extent", "road_lane_index_right_extent"]
OFFSETS = [0x5C4, 0x5C8, 0x5CC]
WANT = [6, 7, 6, 7, 6, 7, 6, 7]


class RacerRoadLaneTests(unittest.TestCase):
    def test_yaml_declares_lane_fields(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        fields = {f["name"]: f for f in syms["layouts"]["Racer"]["fields"]}
        for name, off in zip(NAMES, OFFSETS):
            f = fields[name]
            self.assertEqual((f["offset"], f["type"], f["confidence"]), (off, "i32", "inferred"))
            self.assertIn("sub_41D0D0", f["evidence"])
            self.assertIn("sub_41CCE0", f["evidence"])

    def test_golden_lane_values(self):
        racers = json.loads(GOLDEN.read_text(encoding="utf-8"))["instances"]["racers"]
        self.assertEqual(len(racers), 8)
        for i, r in enumerate(racers):
            for name in NAMES:
                self.assertEqual(r[name], WANT[i], (i, name))


if __name__ == "__main__":
    unittest.main()
