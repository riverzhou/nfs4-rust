#!/usr/bin/env python3
"""Round 667 regression tests: Racer wheel slip + surface/impact/partner state."""
from __future__ import annotations

import json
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
    "wheel_slip_0": (0x9BC, "f32"),
    "wheel_slip_1": (0x9C0, "f32"),
    "wheel_slip_2": (0x9C4, "f32"),
    "wheel_slip_3": (0x9C8, "f32"),
    "wheel_surface_variant": (0xA00, "u8x4"),
    "front_skid_sound_active": (0xA04, "u8"),
    "rear_skid_sound_active": (0xA05, "u8"),
    "body_scrape_sound_active": (0xA06, "u8"),
    "wrong_way_counter": (0xA08, "u32"),
    "wheel_impact_mask": (0xA0C, "u32"),
    "wheel_impact_ticks": (0xA10, "u32"),
    "partner_racer_ptr": (0xA14, "ptr32"),
}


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


class RacerSurfaceFieldsRound667Tests(unittest.TestCase):
    def test_yaml_declares_wheel_slip_surface_impact_partner_fields(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        fields = {f["name"]: f for f in syms["layouts"]["Racer"]["fields"]}
        for name, (offset, typ) in NEW_FIELDS.items():
            f = fields[name]
            self.assertEqual(int(str(f["offset"]), 0), offset)
            self.assertEqual(f["type"], typ)
            self.assertEqual(f["confidence"], "inferred")
            self.assertEqual(f["phase"], "race")
        self.assertIn("sub_44B9F0", fields["wheel_slip_0"]["evidence"])
        self.assertIn("0x44bcd3", fields["wheel_slip_0"]["evidence"])
        self.assertIn("sub_44B0F0", fields["wheel_slip_3"]["evidence"])
        self.assertIn("byte_5BFE1C", fields["wheel_surface_variant"]["evidence"])
        self.assertIn("sub_44AEA0", fields["wheel_surface_variant"]["evidence"])
        self.assertIn("sub_44B0F0", fields["front_skid_sound_active"]["evidence"])
        self.assertIn("sub_44B0F0", fields["rear_skid_sound_active"]["evidence"])
        self.assertIn("sub_44C430", fields["body_scrape_sound_active"]["evidence"])
        self.assertIn("sub_427710", fields["wrong_way_counter"]["evidence"])
        self.assertIn("sub_43F2C0", fields["wrong_way_counter"]["evidence"])
        self.assertIn("sub_4496D0", fields["wheel_impact_mask"]["evidence"])
        self.assertIn("sub_527010", fields["wheel_impact_mask"]["evidence"])
        self.assertIn("sub_44BB90", fields["wheel_impact_ticks"]["evidence"])
        self.assertIn("sub_402000", fields["partner_racer_ptr"]["evidence"])
        self.assertIn("sub_43EBC0", fields["partner_racer_ptr"]["evidence"])

    def test_golden_new_keys_are_zero_for_all_eight_racers(self):
        for path in (GOLDEN, GSTATE):
            racers = json.loads(path.read_text(encoding="utf-8"))["instances"]["racers"]
            self.assertEqual(len(racers), 8)
            for r in racers:
                for name, (_, typ) in NEW_FIELDS.items():
                    self.assertIn(name, r)
                    expected = [0, 0, 0, 0] if typ == "u8x4" else (
                        0.0 if name.startswith("wheel_slip_") else 0
                    )
                    self.assertEqual(r[name], expected)

    def test_gap_shape_and_counts_after_round667(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        layout = syms["layouts"]["Racer"]
        covered, gaps = coverage(layout)
        self.assertEqual(len(layout["fields"]), 472)
        self.assertEqual(covered, 2508)
        self.assertNotIn((0x900, 0x9BC), gaps)
        self.assertNotIn((0xA07, 0xA08), gaps)
        self.assertNotIn((0x900, 0x9CC), gaps)
        self.assertNotIn((0xA00, 0xA18), gaps)
        self.assertEqual(len(gaps), 20)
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
