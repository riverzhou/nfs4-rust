#!/usr/bin/env python3
"""Round 361 regression tests for CameraPose road_side_probe_offset (0xD4) and target_delta_refresh_timer (0xE8)."""
from __future__ import annotations

import json
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
GOLDEN = ROOT / "docs/data/pairfinal_state.json"
GSTATE = ROOT / "docs/data/gstate_frame1435_state.json"
YAML = ROOT / "docs/memory_symbols.yaml"


class CameraPoseProbeTimerTests(unittest.TestCase):
    def test_yaml_declares_probe_and_timer(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        fields = {f["name"]: f for f in syms["layouts"]["CameraPose"]["fields"]}
        probe = fields["road_side_probe_offset"]
        timer = fields["target_delta_refresh_timer"]
        wrong = fields["target_wrong_way_flag"]
        self.assertEqual((probe["offset"], probe["type"], probe["confidence"]), (0xD4, "f32", "inferred"))
        self.assertEqual((timer["offset"], timer["type"], timer["confidence"]), (0xE8, "u32", "inferred"))
        self.assertIn("sub_43B700", probe["evidence"])
        self.assertIn("sub_43B820", probe["evidence"])
        self.assertIn("sub_43F2C0", timer["evidence"])
        self.assertIn("sub_440550", timer["evidence"])
        self.assertEqual((wrong["offset"], wrong["type"], wrong["confidence"]), (0xD8, "u32", "inferred"))
        self.assertIn("sub_427710", wrong["evidence"])

    def test_golden_values(self):
        for path in (GOLDEN, GSTATE):
            cam = json.loads(path.read_text(encoding="utf-8"))["instances"]["camera_pose"][0]
            self.assertEqual(cam["road_side_probe_offset"], 1.5, path.name)
            self.assertEqual(cam["target_delta_refresh_timer"], 0, path.name)
            self.assertEqual(cam["target_wrong_way_flag"], 0, path.name)


if __name__ == "__main__":
    unittest.main()
