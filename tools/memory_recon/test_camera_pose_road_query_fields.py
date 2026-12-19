#!/usr/bin/env python3
"""Round 359 regression tests for CameraPose road-query mirror fields (0x7C..0xC8)."""
from __future__ import annotations

import json
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
GOLDEN = ROOT / "docs/data/pairfinal_state.json"
GSTATE = ROOT / "docs/data/gstate_frame1435_state.json"
YAML = ROOT / "docs/memory_symbols.yaml"

SPEC = [
    ("road_query_block_index", 0x7C, "i32"),
    ("road_query_point", 0x80, "f32x3"),
    ("road_hit_vertex_0_ptr", 0x8C, "ptr32"),
    ("road_hit_vertex_1_ptr", 0x90, "ptr32"),
    ("road_hit_vertex_2_ptr", 0x94, "ptr32"),
    ("road_hit_vertex_3_ptr", 0x98, "ptr32"),
    ("road_hit_normal", 0x9C, "f32x3"),
    ("road_hit_forward", 0xA8, "f32x3"),
    ("road_block_ptr", 0xB4, "ptr32"),
    ("road_polygon_indices_ptr", 0xB8, "ptr32"),
    ("road_polygon_ptr", 0xBC, "ptr32"),
    ("road_node_changed_flag", 0xC0, "u16"),
    ("road_polygon_changed_flag", 0xC2, "u16"),
    ("road_query_fallback_code", 0xC4, "i32"),
]


class CameraPoseRoadQueryTests(unittest.TestCase):
    def test_yaml_declares_camera_pose_road_query_mirror(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        fields = {f["name"]: f for f in syms["layouts"]["CameraPose"]["fields"]}
        for name, off, typ in SPEC:
            f = fields[name]
            self.assertEqual((f["offset"], f["type"], f["confidence"]), (off, typ, "verified"), name)
            self.assertIn("sub_43AEA0", f["evidence"])
            self.assertIn("sub_439FE0", f["evidence"])

    def test_golden_camera_mirror_equals_racer_main_context(self):
        for path in (GOLDEN, GSTATE):
            state = json.loads(path.read_text(encoding="utf-8"))
            cam = state["instances"]["camera_pose"][0]
            racer = state["instances"]["racers"][0]
            for name, _, _ in SPEC:
                self.assertEqual(cam[name], racer[name], (path.name, name))
            self.assertEqual(cam["road_query_block_index"], 133)
            self.assertEqual(cam["road_query_point"], [-80.8839340209961, 8.173211097717285, 65.01934814453125])
            self.assertEqual(cam["road_hit_normal"], [0.1021728515625, 0.991973876953125, -0.073944091796875])
            self.assertEqual(cam["road_query_fallback_code"], 0)
            self.assertIn("0x7C", "0x7C")


if __name__ == "__main__":
    unittest.main()
