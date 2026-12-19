#!/usr/bin/env python3
"""Round 360 regression tests for CameraPose target_position_delta (0x20..0x2C)."""
from __future__ import annotations

import json
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
GOLDEN = ROOT / "docs/data/pairfinal_state.json"
GSTATE = ROOT / "docs/data/gstate_frame1435_state.json"
YAML = ROOT / "docs/memory_symbols.yaml"


class CameraPoseTargetDeltaTests(unittest.TestCase):
    def test_yaml_declares_target_position_delta(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        fields = {f["name"]: f for f in syms["layouts"]["CameraPose"]["fields"]}
        f = fields["target_position_delta"]
        self.assertEqual((f["offset"], f["type"], f["confidence"]), (0x20, "f32x3", "inferred"))
        self.assertIn("sub_43F2C0", f["evidence"])
        self.assertIn("sub_440550", f["evidence"])
        self.assertIn("sub_43F630", f["evidence"])

    def test_golden_value_kind2(self):
        for path in (GOLDEN, GSTATE):
            cam = json.loads(path.read_text(encoding="utf-8"))["instances"]["camera_pose"][0]
            self.assertEqual(cam["target_position_delta"], [0.0, 0.0, -3.0], path.name)


if __name__ == "__main__":
    unittest.main()
