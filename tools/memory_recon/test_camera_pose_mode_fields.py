#!/usr/bin/env python3
"""Round 365 regression tests for CameraPose road_clamp_mode (0xCC) and camera_collision_enabled (0xD0)."""
from __future__ import annotations

import json
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
GOLDEN = ROOT / "docs/data/pairfinal_state.json"
GSTATE = ROOT / "docs/data/gstate_frame1435_state.json"
YAML = ROOT / "docs/memory_symbols.yaml"


class CameraPoseModeFieldsTests(unittest.TestCase):
    def test_yaml_declares_mode_flags(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        fields = {f["name"]: f for f in syms["layouts"]["CameraPose"]["fields"]}
        clamp = fields["road_clamp_mode"]
        collide = fields["camera_collision_enabled"]
        self.assertEqual((clamp["offset"], clamp["type"], clamp["confidence"]), (0xCC, "u32", "inferred"))
        self.assertEqual((collide["offset"], collide["type"], collide["confidence"]), (0xD0, "u32", "inferred"))
        for key in ("sub_43BE50", "sub_43CBA0", "sub_43B700", "sub_43B820", "sub_43B940"):
            self.assertIn(key, clamp["evidence"])
        for key in ("sub_43BE50", "sub_43CBA0", "sub_43B0E0", "sub_43AEE0"):
            self.assertIn(key, collide["evidence"])

    def test_golden_values(self):
        for path in (GOLDEN, GSTATE):
            cam = json.loads(path.read_text(encoding="utf-8"))["instances"]["camera_pose"][0]
            self.assertEqual(cam["road_clamp_mode"], 2, path.name)
            self.assertEqual(cam["camera_collision_enabled"], 0, path.name)


if __name__ == "__main__":
    unittest.main()
