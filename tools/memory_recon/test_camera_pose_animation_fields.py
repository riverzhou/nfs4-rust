#!/usr/bin/env python3
"""Round 363 regression tests for CameraPose camera_animation_id (0x14C) / camera_animation_handle (0x150)."""
from __future__ import annotations

import json
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
GOLDEN = ROOT / "docs/data/pairfinal_state.json"
GSTATE = ROOT / "docs/data/gstate_frame1435_state.json"
YAML = ROOT / "docs/memory_symbols.yaml"


class CameraPoseAnimationFieldsTests(unittest.TestCase):
    def test_yaml_declares_animation_fields(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        fields = {f["name"]: f for f in syms["layouts"]["CameraPose"]["fields"]}
        anim_id = fields["camera_animation_id"]
        handle = fields["camera_animation_handle"]
        self.assertEqual((anim_id["offset"], anim_id["type"], anim_id["confidence"]), (0x14C, "i32", "inferred"))
        self.assertEqual((handle["offset"], handle["type"], handle["confidence"]), (0x150, "i32", "inferred"))
        for key in ("sub_43C5D0", "sub_440300", "sub_41F170"):
            self.assertIn(key, anim_id["evidence"])
        for key in ("sub_440300", "sub_41F220", "sub_41F360", "sub_41EB40", "sub_43A990"):
            self.assertIn(key, handle["evidence"])
        latch = fields["kind17_transition_flag"]
        self.assertEqual((latch["offset"], latch["type"], latch["confidence"]), (0x154, "u32", "inferred"))
        self.assertIn("sub_441A00", latch["evidence"])
        self.assertIn("sub_43BF60", latch["evidence"])

    def test_golden_values(self):
        for path in (GOLDEN, GSTATE):
            cam = json.loads(path.read_text(encoding="utf-8"))["instances"]["camera_pose"][0]
            self.assertEqual(cam["camera_animation_id"], 0, path.name)
            self.assertEqual(cam["camera_animation_handle"], 0, path.name)
            self.assertEqual(cam["kind17_transition_flag"], 0, path.name)


if __name__ == "__main__":
    unittest.main()
