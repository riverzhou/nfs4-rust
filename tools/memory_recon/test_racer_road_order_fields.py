#!/usr/bin/env python3
"""Round 356 regression test for Racer road_order_index (0x1F4)."""
from __future__ import annotations

import json
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
GOLDEN = ROOT / "docs/data/pairfinal_state.json"
YAML = ROOT / "docs/memory_symbols.yaml"


class RacerRoadOrderTests(unittest.TestCase):
    def test_yaml_declares_road_order_index(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        f = next(f for f in syms["layouts"]["Racer"]["fields"] if f["name"] == "road_order_index")
        self.assertEqual((f["offset"], f["type"], f["confidence"]), (0x1F4, "u32", "verified"))
        self.assertIn("sub_44EE00", f["evidence"])
        self.assertIn("sub_41DD20", f["evidence"])

    def test_golden_order_matches_road_node_sort(self):
        racers = json.loads(GOLDEN.read_text(encoding="utf-8"))["instances"]["racers"]
        self.assertEqual(len(racers), 8)
        sorted_idx = sorted(range(8), key=lambda i: racers[i]["road_node"])
        for order, i in enumerate(sorted_idx):
            self.assertEqual(racers[i]["road_order_index"], order)
        self.assertEqual([r["road_node"] for r in racers], [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086])


if __name__ == "__main__":
    unittest.main()
