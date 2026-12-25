#!/usr/bin/env python3
"""Round 668 regression tests: Racer 0x900..0x9BC visibility/shake/phase state."""
from __future__ import annotations

import json
import math
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
GOLDEN = ROOT / "docs/data/pairfinal_state.json"
GSTATE = ROOT / "docs/data/gstate_frame1435_state.json"
YAML = ROOT / "docs/memory_symbols.yaml"

SIZES = {
    "u8": 1, "i8": 1, "u16": 2, "i16": 2, "u32": 4, "i32": 4, "f32": 4,
    "ptr32": 4, "f32x2": 8, "f32x3": 12, "f32x4": 16, "f32x7": 28, "f32x9": 36,
    "u8x4": 4, "u8x32": 32, "ascii12": 12, "ascii16": 16, "ptr32x8": 32,
}

NEW_FIELDS = {
    "respawn_timer": (0x900, "u32"),
    "detail_lod_state": (0x904, "i32"),
    "visibility_score": (0x908, "f32"),
    "near_camera_road_block": (0x90C, "u32"),
    "roof_zone_active": (0x910, "u32"),
    "detail_frame_counter": (0x914, "u32"),
    "detail_frame_tick": (0x918, "u32"),
    "shake_impulse_a": (0x91C, "f32"),
    "shake_duration_a": (0x920, "u32"),
    "shake_impulse_b": (0x924, "f32"),
    "shake_duration_b": (0x928, "u32"),
    "spinout_counter": (0x92C, "u32"),
    "partner_render_flag_0": (0x930, "u32"),
    "partner_render_flag_1": (0x934, "u32"),
    "partner_render_phase": (0x938, "u32"),
    "partner_render_basis": (0x93C, "f32x9"),
    "partner_render_anchor": (0x960, "f32x3"),
    "body_pose_angle": (0x96C, "f32"),
    "body_pose_target": (0x970, "f32"),
    "shake_angle_a": (0x974, "f32"),
    "shake_angle_b": (0x978, "f32"),
    "shake_rate_a": (0x97C, "f32"),
    "shake_rate_b": (0x980, "f32"),
    "shake_amplitude": (0x984, "f32"),
    "slip_angle": (0x988, "f32"),
    "wheel_contact_color_argb": (0x98C, "u32"),
    "model_roll_phase": (0x990, "f32"),
    "wheel_phase_a": (0x994, "f32"),
    "wheel_phase_b": (0x998, "f32"),
    "shake_offset_a": (0x99C, "f32"),
    "shake_offset_b": (0x9A0, "f32"),
    "wheel_contact_height": (0x9A4, "f32x4"),
    "fx_phase": (0x9B4, "u32"),
    "fx_phase_tick": (0x9B8, "u32"),
}

ALWAYS_ZERO = [
    "respawn_timer", "roof_zone_active", "detail_frame_counter", "detail_frame_tick",
    "shake_impulse_a", "shake_duration_a", "shake_impulse_b", "shake_duration_b",
    "spinout_counter", "partner_render_flag_0", "partner_render_flag_1",
    "partner_render_phase", "partner_render_basis", "partner_render_anchor",
    "body_pose_angle", "body_pose_target", "shake_angle_a", "shake_angle_b",
    "shake_rate_a", "shake_rate_b", "shake_amplitude",
]


def coverage(layout):
    stride = int(layout["stride"])
    covered = bytearray(stride)
    for field in layout["fields"]:
        start = int(str(field["offset"]), 0)
        for pos in range(start, min(start + SIZES[field["type"]], stride)):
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
    return sum(covered), gaps


class RacerVisibilityShakeFieldsRound668Tests(unittest.TestCase):
    def test_yaml_declares_34_fields_exactly_once(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        fields = syms["layouts"]["Racer"]["fields"]
        by_name = {f["name"]: f for f in fields}
        self.assertEqual(len(fields), len(by_name))
        for name, (offset, typ) in NEW_FIELDS.items():
            f = by_name[name]
            self.assertEqual(int(str(f["offset"]), 0), offset, name)
            self.assertEqual(f["type"], typ, name)
            self.assertEqual(f["confidence"], "inferred", name)
            self.assertEqual(f["phase"], "race", name)
        ev = {n: by_name[n]["evidence"] for n in NEW_FIELDS}
        for token in ("sub_449160", "sub_448E60", "dword_676120"):
            self.assertIn(token, ev["respawn_timer"])
        for token in ("sub_50F5F0", "sub_50ED00", "off_5BED14"):
            self.assertIn(token, ev["detail_lod_state"])
        for token in ("sub_44DBF0", "sub_43AC40", "sub_44B500"):
            self.assertIn(token, ev["near_camera_road_block"])
        for token in ("sub_439AB0", "sub_4399D0", "sub_50D6F0"):
            self.assertIn(token, ev["roof_zone_active"])
        for token in ("sub_4494B0", "sub_4495E0", "sub_44BD80"):
            self.assertIn(token, ev["shake_impulse_a"])
        for token in ("sub_44C430", "sub_44D7E0", "sub_427710"):
            self.assertIn(token, ev["spinout_counter"])
        for token in ("sub_401DC0", "sub_401FD0", "sub_40AE70"):
            self.assertIn(token, ev["partner_render_flag_0"])
        for token in ("sub_401DC0", "0x5C3A3C", "sub_4F13E0"):
            self.assertIn(token, ev["partner_render_basis"])
        for token in ("sub_44BD80", "sub_441250", "sub_54C7D0"):
            self.assertIn(token, ev["shake_angle_a"])
        for token in ("sub_44C430", "sub_547250", "sub_50DD60"):
            self.assertIn(token, ev["slip_angle"])
        for token in ("sub_50DC00", "sub_50D6F0", "sub_507900"):
            self.assertIn(token, ev["wheel_contact_color_argb"])
        for token in ("sub_449960", "0x449add", "sub_50BA00"):
            self.assertIn(token, ev["wheel_contact_height"])
        for token in ("sub_50A3B0", "0x7FF"):
            self.assertIn(token, ev["fx_phase"])

    def test_golden_values_are_numeric_and_consistent(self):
        for path in (GOLDEN, GSTATE):
            racers = json.loads(path.read_text(encoding="utf-8"))["instances"]["racers"]
            self.assertEqual(len(racers), 8)
            for r in racers:
                self.assertIn(r["detail_lod_state"], (-1, 0))
                self.assertGreaterEqual(r["visibility_score"], 0.0)
                self.assertLessEqual(r["visibility_score"], 117.21)
                self.assertEqual(r["visibility_score"] == 0.0,
                                 r["detail_lod_state"] == -1)
                self.assertEqual(r["near_camera_road_block"], 1)
                self.assertGreaterEqual(r["slip_angle"], -0.2)
                self.assertLessEqual(r["slip_angle"], 0.2)
                self.assertGreater(r["wheel_contact_color_argb"], 0)
                self.assertEqual(r["wheel_contact_color_argb"] >> 24, 0xFF)
                self.assertEqual(len(r["wheel_contact_height"]), 4)
                for h in r["wheel_contact_height"]:
                    self.assertTrue(math.isfinite(h))
                    self.assertGreaterEqual(h, -0.1)
                    self.assertLessEqual(h, 0.01)
                self.assertGreater(r["fx_phase"], 0)
                self.assertLess(r["fx_phase"], 0x800)
                self.assertGreater(r["fx_phase_tick"], 0)
                self.assertGreaterEqual(r["wheel_phase_a"], 0.0)
                self.assertLess(r["wheel_phase_a"], 1.0)
                self.assertEqual(r["wheel_phase_a"], r["wheel_phase_b"])
                self.assertEqual(r["shake_offset_a"], 0.0)
                self.assertEqual(r["shake_offset_b"], 0.0)
                for name in ALWAYS_ZERO:
                    self.assertEqual(r[name], 0.0 if NEW_FIELDS[name][1] == "f32"
                                     else ([0.0] * 9 if NEW_FIELDS[name][1] == "f32x9"
                                           else ([0.0] * 3 if NEW_FIELDS[name][1] == "f32x3"
                                                 else 0)), name)

    def test_golden_exact_snapshot_values(self):
        pair = json.loads(GOLDEN.read_text(encoding="utf-8"))["instances"]["racers"]
        gstate = json.loads(GSTATE.read_text(encoding="utf-8"))["instances"]["racers"]
        # pairfinal racer0: hidden LOD, zero score; ARGB from 4 wheel surface samples
        self.assertEqual(pair[0]["detail_lod_state"], -1)
        self.assertEqual(pair[0]["visibility_score"], 0.0)
        self.assertEqual(pair[0]["wheel_contact_color_argb"], 0xFF6F75B0)
        self.assertEqual(pair[0]["fx_phase"], 300)
        self.assertEqual(pair[0]["fx_phase_tick"], 300)
        # pairfinal racer1: visible LOD and the same phase cached for two ticks
        self.assertEqual(pair[1]["detail_lod_state"], 0)
        self.assertAlmostEqual(pair[1]["visibility_score"], 14.4707, places=3)
        self.assertEqual(pair[1]["fx_phase"], 679)
        self.assertEqual(pair[1]["fx_phase_tick"], 558)
        self.assertAlmostEqual(pair[1]["slip_angle"], -0.059999994933605194, places=6)
        self.assertEqual(pair[1]["wheel_phase_a"], pair[1]["wheel_phase_b"])
        # gstate frame1435: all 8 racers hidden (state -1) and zero score
        self.assertEqual([r["detail_lod_state"] for r in gstate], [-1] * 8)
        self.assertEqual([r["visibility_score"] for r in gstate], [0.0] * 8)
        self.assertEqual([r["fx_phase"] for r in gstate], [300] + [451] * 7)
        # the high bit of +0x91F/+0x927 is not set in these snapshots: no impulse
        self.assertTrue(all(r["shake_impulse_a"] == 0.0 and r["shake_impulse_b"] == 0.0
                            for r in pair + gstate))

    def test_gap_shape_and_counts_after_round668(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        layout = syms["layouts"]["Racer"]
        covered, gaps = coverage(layout)
        self.assertEqual(len(layout["fields"]), 472)
        self.assertEqual(covered, 2508)
        self.assertNotIn((0x900, 0x9BC), gaps)
        self.assertNotIn((0xA07, 0xA08), gaps)
        self.assertEqual(len(gaps), 20)
        for gap in gaps:
            self.assertFalse(gap[0] <= 0x9BC < gap[1] and gap[0] != 0xA07)
        total_covered = 0
        total_fields = 0
        total_gaps = 0
        total_unknown = 0
        for lay in syms["layouts"].values():
            cov, gs = coverage(lay)
            total_covered += cov
            total_fields += len(lay["fields"])
            total_gaps += len(gs)
            total_unknown += int(lay["stride"]) - cov
        self.assertEqual(total_fields, 611)
        self.assertEqual(total_covered, 3216)
        self.assertEqual(total_unknown, 292)
        self.assertEqual(total_gaps, 27)


if __name__ == "__main__":
    unittest.main()
