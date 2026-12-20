#!/usr/bin/env python3
"""Round 367 regression tests for CameraPose lens_distance_scale (0x124) and road_lane_side_flag (0x144)."""
from __future__ import annotations

import json
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
GOLDEN = ROOT / "docs/data/pairfinal_state.json"
GSTATE = ROOT / "docs/data/gstate_frame1435_state.json"
YAML = ROOT / "docs/memory_symbols.yaml"


class CameraPoseLensLaneTests(unittest.TestCase):
    def test_yaml_declares_fields(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        fields = {f["name"]: f for f in syms["layouts"]["CameraPose"]["fields"]}
        lens = fields["lens_distance_scale"]
        lane = fields["road_lane_side_flag"]
        hold = fields["position_change_hold_flag"]
        self.assertEqual((lens["offset"], lens["type"], lens["confidence"]), (0x124, "f32", "inferred"))
        self.assertEqual((lane["offset"], lane["type"], lane["confidence"]), (0x144, "u32", "inferred"))
        for key in ("sub_43CBA0", "sub_43FB50", "sub_43ECA0"):
            self.assertIn(key, lens["evidence"])
        for key in ("sub_43FB50", "sub_43F860", "right lane width", "left lane width"):
            self.assertIn(key, lane["evidence"])
        self.assertEqual((hold["offset"], hold["type"], hold["confidence"]), (0x140, "u32", "inferred"))
        self.assertIn("dword_661960", hold["evidence"])

    def test_golden_values(self):
        for path in (GOLDEN, GSTATE):
            cam = json.loads(path.read_text(encoding="utf-8"))["instances"]["camera_pose"][0]
            self.assertEqual(cam["lens_distance_scale"], 0.0, path.name)
            self.assertEqual(cam["road_lane_side_flag"], 0, path.name)
            self.assertEqual(cam["lens"], 0.0, path.name)
            self.assertEqual(cam["position_change_hold_flag"], 0, path.name)


if __name__ == "__main__":
    unittest.main()
