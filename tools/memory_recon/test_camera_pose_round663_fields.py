#!/usr/bin/env python3
"""Round 663 regression tests for CameraPose blend/lens constants (0xFC..0x104, 0x158..0x160)."""
from __future__ import annotations

import json
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
GOLDEN = ROOT / "docs/data/pairfinal_state.json"
GSTATE = ROOT / "docs/data/gstate_frame1435_state.json"
YAML = ROOT / "docs/memory_symbols.yaml"


class CameraPoseRound663DecodeConstantsTests(unittest.TestCase):
    def test_yaml_declares_fields(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        fields = {f["name"]: f for f in syms["layouts"]["CameraPose"]["fields"]}
        expected = {
            "target_position_delta_blend_factor": (0xFC, "f32"),
            "orbit_offset_attenuation_gain": (0x100, "f32"),
            "lens_distance_bias": (0x158, "f32"),
            "lens_distance_gain": (0x15C, "f32"),
        }
        for name, (offset, typ) in expected.items():
            field = fields[name]
            self.assertEqual((field["offset"], field["type"], field["confidence"]), (offset, typ, "inferred"))
        self.assertIn("sub_43EE70", fields["target_position_delta_blend_factor"]["evidence"])
        self.assertIn("sub_43E7D0", fields["target_position_delta_blend_factor"]["evidence"])
        self.assertIn("sub_43E310", fields["orbit_offset_attenuation_gain"]["evidence"])
        self.assertIn("sub_440840", fields["lens_distance_bias"]["evidence"])
        self.assertIn("sub_440840", fields["lens_distance_gain"]["evidence"])

    def test_golden_values(self):
        for path in (GOLDEN, GSTATE):
            cam = json.loads(path.read_text(encoding="utf-8"))["instances"]["camera_pose"][0]
            self.assertEqual(cam["kind"], 2, path.name)
            for name in (
                "target_position_delta_blend_factor",
                "orbit_offset_attenuation_gain",
                "lens_distance_bias",
                "lens_distance_gain",
            ):
                self.assertEqual(cam[name], 0.0, f"{path.name}:{name}")

    def test_racer_lane_speed_smoothed(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        fields = {f["name"]: f for f in syms["layouts"]["Racer"]["fields"]}
        field = fields["lane_speed_smoothed"]
        self.assertEqual((field["offset"], field["type"], field["confidence"]), (0x828, "f32", "inferred"))
        for key in ("sub_40FE70", "sub_40FB90", "sub_40FD90", "sub_40D080", "sub_419530"):
            self.assertIn(key, field["evidence"])
        pair = json.loads(GOLDEN.read_text(encoding="utf-8"))["instances"]["racers"]
        self.assertEqual([r["lane_speed_smoothed"] for r in pair], [0.0, -2.0, -2.0, -2.0, -2.0, -2.0, -2.0, -2.25])
        g = json.loads(GSTATE.read_text(encoding="utf-8"))["instances"]["racers"]
        self.assertEqual([r["lane_speed_smoothed"] for r in g], [0.0] * 8)

    def test_camera_pose_gap_shape_after_close(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        layout = syms["layouts"]["CameraPose"]
        sizes = {
            "u8": 1, "i8": 1, "u16": 2, "i16": 2, "u32": 4, "i32": 4, "f32": 4,
            "ptr32": 4, "f32x2": 8, "f32x3": 12, "f32x4": 16, "f32x7": 28,
            "u8x4": 4, "u8x32": 32, "ascii12": 12, "ascii16": 16, "ptr32x8": 32,
        }
        stride = int(layout["stride"])
        covered = bytearray(stride)
        for field in layout["fields"]:
            start = int(str(field["offset"]), 0)
            for pos in range(start, min(start + sizes[field["type"]], stride)):
                covered[pos] = 1
        gaps = []
        pos = 0
        while pos < stride:
            if covered[pos]:
                pos += 1
                continue
            end = pos
            while end < stride and not covered[end]:
                end += 1
            gaps.append((pos, end))
            pos = end
        self.assertEqual(len(layout["fields"]), 65)
        self.assertEqual(sum(covered), 388)
        self.assertEqual(gaps, [(0x10, 0x14), (0xDC, 0xE0), (0x160, 0x164)])


if __name__ == "__main__":
    unittest.main()
