#!/usr/bin/env python3
"""Round 664 regression tests for Racer handling-spec derived fields (0x46C..0x518)."""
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
    "ptr32": 4, "f32x2": 8, "f32x3": 12, "f32x4": 16, "f32x7": 28,
    "u8x4": 4, "u8x32": 32, "ascii12": 12, "ascii16": 16, "ptr32x8": 32,
}

NEW = {
    "input_action7_flag": (0x46C, "u8"),
    "input_action8_flag": (0x46D, "u8"),
    "input_action9_flag": (0x46E, "u8"),
    "race_finished_flag": (0x46F, "u8"),
    "handling_inhibit_timer": (0x470, "u32"),
    "handling_spec_ptr": (0x474, "ptr32"),
    "speed_cubed_torque_scale": (0x4D8, "f32"),
    "engine_rpm": (0x4E0, "i32"),
    "local_planar_speed_signed": (0x4F4, "f32"),
}
for _i in range(7):
    NEW[f"gear_rpm_ratio_{_i}"] = (0x478 + 4 * _i, "f32")
    NEW[f"gear_speed_per_rpm_{_i}"] = (0x498 + 4 * _i, "f32")
    NEW[f"gear_torque_scale_{_i}"] = (0x4B8 + 4 * _i, "f32")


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


class RacerHandlingRound664Tests(unittest.TestCase):
    def test_yaml_declares_handling_fields(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        fields = {f["name"]: f for f in syms["layouts"]["Racer"]["fields"]}
        for name, (offset, typ) in NEW.items():
            field = fields[name]
            self.assertEqual(int(str(field["offset"]), 0), offset, name)
            self.assertEqual(field["type"], typ, name)
        for name in ("handling_spec_ptr", "engine_rpm"):
            self.assertEqual(fields[name]["confidence"], "verified", name)
        self.assertEqual(fields["local_planar_speed_signed"]["confidence"], "inferred")
        for name in ("gear_rpm_ratio_0", "gear_speed_per_rpm_0", "gear_torque_scale_0"):
            self.assertIn("sub_4FCAD0", fields[name]["evidence"])
        self.assertIn("sub_4FCAD0", fields["speed_cubed_torque_scale"]["evidence"])
        self.assertIn("sub_52B400", fields["race_finished_flag"]["evidence"])
        self.assertIn("sub_44DDD0", fields["handling_inhibit_timer"]["evidence"])

    def test_golden_values(self):
        for path in (GOLDEN, GSTATE):
            racers = json.loads(path.read_text(encoding="utf-8"))["instances"]["racers"]
            self.assertEqual(len(racers), 8, path.name)
            for r in racers:
                for name in NEW:
                    self.assertIn(name, r, f"{path.name}:{name}")
            self.assertEqual(
                [r["handling_spec_ptr"] for r in racers],
                [6736600 + 0x464 * i for i in range(8)],
                path.name,
            )
            expected_rpm = ([1030, 1674, 1443, 1136, 1604, 1372, 1104, 1299]
                            if path == GOLDEN else [1030, 0, 0, 0, 0, 0, 0, 0])
            self.assertEqual([r["engine_rpm"] for r in racers], expected_rpm, path.name)
            self.assertEqual(racers[0]["gear_rpm_ratio_1"], 0.013698630034923553, path.name)
            self.assertEqual(racers[0]["gear_speed_per_rpm_1"], 0.009999999776482582, path.name)
            self.assertEqual(racers[0]["speed_cubed_torque_scale"], 1.2085495654901024e-05, path.name)
        pair = json.loads(GOLDEN.read_text(encoding="utf-8"))["instances"]["racers"]
        self.assertEqual([r["local_planar_speed_signed"] for r in pair],
                         [0.19672784209251404] + [0.0] * 7)
        g = json.loads(GSTATE.read_text(encoding="utf-8"))["instances"]["racers"]
        self.assertEqual([r["local_planar_speed_signed"] for r in g], [0.0] * 8)

    def test_gap_shape_and_counts_after_round664(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        layout = syms["layouts"]["Racer"]
        covered, gaps = coverage(layout)
        self.assertEqual(len(layout["fields"]), 276)
        self.assertEqual(covered, 1472)
        self.assertEqual((0x494, 0x498), gaps[17])
        self.assertEqual((0x4B4, 0x4B8), gaps[18])
        self.assertEqual((0x4D4, 0x4D8), gaps[19])
        self.assertEqual((0x4DC, 0x4E0), gaps[20])
        self.assertEqual((0x4E4, 0x4F4), gaps[21])
        self.assertEqual((0x4F8, 0x518), gaps[22])
        total_covered = 0
        total_fields = 0
        total_gaps = 0
        for name, lay in syms["layouts"].items():
            cov, gs = coverage(lay)
            total_covered += cov
            total_fields += len(lay["fields"])
            total_gaps += len(gs)
        self.assertEqual(total_fields, 412)
        self.assertEqual(total_covered, 2177)
        self.assertEqual(total_gaps, 48)


if __name__ == "__main__":
    unittest.main()
