#!/usr/bin/env python3
"""Round 366 regression tests for CameraPose orientation cache (0x128..0x13C) and animation-init flag (0x148)."""
from __future__ import annotations

import json
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
GOLDEN = ROOT / "docs/data/pairfinal_state.json"
GSTATE = ROOT / "docs/data/gstate_frame1435_state.json"
YAML = ROOT / "docs/memory_symbols.yaml"

SPEC = {
    "cached_orientation_quat": (0x128, "f32x4"),
    "cached_orientation_valid": (0x138, "u32"),
    "cached_orientation_blend": (0x13C, "f32"),
    "camera_animation_initialized": (0x148, "u32"),
}


class CameraPoseOrientationCacheTests(unittest.TestCase):
    def test_yaml_declares_cache_fields(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        fields = {f["name"]: f for f in syms["layouts"]["CameraPose"]["fields"]}
        for name, (off, typ) in SPEC.items():
            f = fields[name]
            self.assertEqual((f["offset"], f["type"], f["confidence"]), (off, typ, "inferred"), name)
            self.assertIn("sub_43F790", f["evidence"]) if name != "camera_animation_initialized" else self.assertIn("sub_440030", f["evidence"])
        self.assertIn("sub_506E50", fields["cached_orientation_quat"]["evidence"])
        self.assertIn("sub_41E9F0", fields["camera_animation_initialized"]["evidence"])

    def test_golden_values(self):
        for path in (GOLDEN, GSTATE):
            cam = json.loads(path.read_text(encoding="utf-8"))["instances"]["camera_pose"][0]
            self.assertEqual(cam["cached_orientation_quat"], [0.0, 0.0, 0.0, 0.0], path.name)
            self.assertEqual(cam["cached_orientation_valid"], 0, path.name)
            self.assertEqual(cam["cached_orientation_blend"], 0.0, path.name)
            self.assertEqual(cam["camera_animation_initialized"], 0, path.name)


if __name__ == "__main__":
    unittest.main()
