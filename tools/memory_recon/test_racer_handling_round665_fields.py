#!/usr/bin/env python3
"""Round 624 regression tests for remaining Racer handling fields (0x46C..0x518)."""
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

NEW = {
    "gear_rpm_ratio_7": (0x494, "f32"),
    "gear_speed_per_rpm_7": (0x4B4, "f32"),
    "gear_torque_scale_7": (0x4D4, "f32"),
    "blend_surface_grip_flag": (0x4DC, "u32"),
    "wheelspin": (0x4E4, "i32"),
    "engine_braking_state": (0x4E8, "i32"),
    "slip_counter": (0x4EC, "i32"),
    "slip_ratio": (0x500, "f32"),
    "load_transfer": (0x50C, "f32"),
    "front_slip": (0x510, "f32"),
    "rear_slip": (0x514, "f32"),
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


class RacerHandlingRound665Tests(unittest.TestCase):
    def test_yaml_declares_remaining_handling_fields(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        fields = {f["name"]: f for f in syms["layouts"]["Racer"]["fields"]}
        for name, (offset, typ) in NEW.items():
            field = fields[name]
            self.assertEqual(int(str(field["offset"]), 0), offset, name)
            self.assertEqual(field["type"], typ, name)
            self.assertEqual(field["confidence"], "inferred", name)
        self.assertIn("sub_4FCAD0", fields["gear_rpm_ratio_7"]["evidence"])
        self.assertIn("sub_4FF6B0", fields["blend_surface_grip_flag"]["evidence"])
        self.assertIn("sub_4FFA20", fields["wheelspin"]["evidence"])
        self.assertIn("sub_5008C0", fields["slip_counter"]["evidence"])
        self.assertIn("sub_5017B0", fields["slip_ratio"]["evidence"])
        self.assertIn("sub_501860", fields["load_transfer"]["evidence"])
        self.assertIn("sub_5008C0", fields["front_slip"]["evidence"])
        self.assertIn("sub_5008C0", fields["rear_slip"]["evidence"])

    def test_golden_values(self):
        for path in (GOLDEN, GSTATE):
            racers = json.loads(path.read_text(encoding="utf-8"))["instances"]["racers"]
            self.assertEqual(len(racers), 8, path.name)
            for r in racers:
                for name in NEW:
                    self.assertIn(name, r, f"{path.name}:{name}")
                for name in ("blend_surface_grip_flag", "wheelspin", "engine_braking_state",
                             "slip_counter", "slip_ratio", "front_slip", "rear_slip"):
                    self.assertEqual(r[name], 0, f"{path.name}:{name}")
        pair = json.loads(GOLDEN.read_text(encoding="utf-8"))["instances"]["racers"]
        g = json.loads(GSTATE.read_text(encoding="utf-8"))["instances"]["racers"]
        self.assertEqual(pair[0]["gear_rpm_ratio_7"], 0.0)
        self.assertEqual(pair[1]["gear_rpm_ratio_7"], 0.010342118330299854)
        self.assertEqual(pair[1]["gear_speed_per_rpm_7"], 0.010864268988370895)
        self.assertEqual(pair[1]["gear_torque_scale_7"], 0.007840856909751892)
        self.assertEqual(pair[0]["load_transfer"], -0.12373171746730804)
        self.assertEqual(g[0]["load_transfer"], -0.12376264482736588)
        for r in g:
            # gstatecheck2 has racer0/1 gear_count 7, racer2..7 gear_count 8.
            if r["gear_speed_per_rpm_7"] == 0.0:
                self.assertEqual(r["gear_rpm_ratio_7"], 0.0)
                self.assertEqual(r["gear_torque_scale_7"], 0.0)

    def test_gap_shape_and_counts_after_round665(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        layout = syms["layouts"]["Racer"]
        covered, gaps = coverage(layout)
        self.assertEqual(len(layout["fields"]), 453)
        self.assertEqual(covered, 2432)
        self.assertEqual((0x4F0, 0x4F4), gaps[15])
        self.assertEqual((0x4F8, 0x500), gaps[16])
        self.assertEqual((0x504, 0x50C), gaps[17])
        for gap in gaps:
            self.assertNotIn(gap[0], (0x494, 0x4B4, 0x4D4, 0x4DC, 0x4E4, 0x4E8, 0x4EC, 0x500, 0x50C, 0x510, 0x514))
        total_covered = 0
        total_fields = 0
        total_gaps = 0
        for name, lay in syms["layouts"].items():
            cov, gs = coverage(lay)
            total_covered += cov
            total_fields += len(lay["fields"])
            total_gaps += len(gs)
        self.assertEqual(total_fields, 592)
        self.assertEqual(total_covered, 3140)
        self.assertEqual(total_gaps, 32)


if __name__ == "__main__":
    unittest.main()
