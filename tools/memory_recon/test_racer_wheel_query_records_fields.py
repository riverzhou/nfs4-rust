#!/usr/bin/env python3
"""Round 353 regression tests for the four Racer wheel QueryRoad records (0x2E8..0x428)."""
from __future__ import annotations

import json
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
GOLDEN = ROOT / "docs/data/pairfinal_state.json"
YAML = ROOT / "docs/memory_symbols.yaml"
BASE0 = 0x2E8
STRIDE = 0x50
SPEC = [
    ("road_node", 0x00, "u32"),
    ("block_index", 0x04, "i32"),
    ("point", 0x08, "f32x3"),
    ("vertex_0_ptr", 0x14, "ptr32"),
    ("vertex_1_ptr", 0x18, "ptr32"),
    ("vertex_2_ptr", 0x1C, "ptr32"),
    ("vertex_3_ptr", 0x20, "ptr32"),
    ("normal", 0x24, "f32x3"),
    ("forward", 0x30, "f32x3"),
    ("block_ptr", 0x3C, "ptr32"),
    ("polygon_indices_ptr", 0x40, "ptr32"),
    ("polygon_ptr", 0x44, "ptr32"),
    ("node_changed_flag", 0x48, "u16"),
    ("polygon_changed_flag", 0x4A, "u16"),
    ("fallback_code", 0x4C, "i32"),
]


class RacerWheelQueryRecordTests(unittest.TestCase):
    def test_yaml_declares_four_query_record_layouts(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        fields = {f["name"]: f for f in syms["layouts"]["Racer"]["fields"]}
        for i in range(4):
            base = BASE0 + i * STRIDE
            for key, off, typ in SPEC:
                f = fields[f"wheel_query_{i}_{key}"]
                self.assertEqual((f["offset"], f["type"], f["confidence"]), (base + off, typ, "inferred"))
                self.assertIn("sub_4E2960", f["evidence"])
                self.assertIn("sub_50A3B0", f["evidence"])

    def test_golden_record_matches_main_query_context(self):
        r = json.loads(GOLDEN.read_text(encoding="utf-8"))["instances"]["racers"][0]
        for i in range(4):
            self.assertEqual(r[f"wheel_query_{i}_road_node"], r["road_node"])
            self.assertEqual(r[f"wheel_query_{i}_block_index"], r["road_query_block_index"])
            self.assertEqual(r[f"wheel_query_{i}_normal"], r["road_hit_normal"])
            self.assertEqual(r[f"wheel_query_{i}_forward"], r["road_hit_forward"])
            self.assertEqual(r[f"wheel_query_{i}_block_ptr"], r["road_block_ptr"])
            self.assertEqual(r[f"wheel_query_{i}_polygon_indices_ptr"], r["road_polygon_indices_ptr"])
            self.assertEqual(r[f"wheel_query_{i}_polygon_ptr"], r["road_polygon_ptr"])
            self.assertEqual(r[f"wheel_query_{i}_node_changed_flag"], 0)
            self.assertEqual(r[f"wheel_query_{i}_polygon_changed_flag"], 1)
            self.assertEqual(r[f"wheel_query_{i}_fallback_code"], 0)
        self.assertEqual(r["wheel_query_0_point"], [-79.60482788085938, 7.537024974822998, 65.01933288574219])
        self.assertEqual(r["wheel_query_1_point"], [-80.48417663574219, 7.537025451660156, 63.804290771484375])


if __name__ == "__main__":
    unittest.main()
