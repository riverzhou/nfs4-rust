#!/usr/bin/env python3
"""Round 673 regression tests: the 104-byte Racer lap/acceleration-record gap
0x23C..0x2A4 (20 inferred fields)."""
from __future__ import annotations

import json
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
PAIR = ROOT / "docs/data/pairfinal_state.json"
GSTATE = ROOT / "docs/data/gstate_frame1435_state.json"
YAML = ROOT / "docs/memory_symbols.yaml"

SIZES = {
    "u8": 1, "i8": 1, "u16": 2, "i16": 2, "u32": 4, "i32": 4, "f32": 4,
    "ptr32": 4, "f32x2": 8, "f32x3": 12, "f32x4": 16, "f32x7": 28, "f32x9": 36,
    "u8x4": 4, "u8x32": 32, "ascii12": 12, "ascii16": 16, "ptr32x8": 32,
}

NEW_FIELDS = {
    "lap_times_1": (0x23C, "u32"),
    "lap_times_2": (0x240, "u32"),
    "lap_times_3": (0x244, "u32"),
    "lap_times_4": (0x248, "u32"),
    "lap_times_5": (0x24C, "u32"),
    "lap_times_6": (0x250, "u32"),
    "lap_times_7": (0x254, "u32"),
    "accel_timer_start_tick": (0x258, "u32"),
    "accel_time_speed_26_79_ticks": (0x25C, "u32"),
    "accel_time_speed_27_74_ticks": (0x260, "u32"),
    "accel_time_speed_44_64_ticks": (0x264, "u32"),
    "accel_time_speed_44_38_ticks": (0x268, "u32"),
    "accel_time_distance_402_3_ticks": (0x26C, "u32"),
    "accel_time_distance_400_ticks": (0x270, "u32"),
    "accel_time_distance_1609_3_ticks": (0x274, "u32"),
    "accel_time_distance_1000_ticks": (0x278, "u32"),
    "lap_speed_record_0_3": (0x27C, "f32x4"),
    "lap_speed_record_4_7": (0x28C, "f32x4"),
    "best_lap_speed_record": (0x29C, "f32"),
    "trip_distance": (0x2A0, "f32"),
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


class RacerRound673FieldsTests(unittest.TestCase):
    def test_yaml_declares_20_lap_record_fields_exactly_once(self):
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
            ev = f["evidence"]
            for token in ("sub_", "40/40", "0x"):
                self.assertIn(token, ev, name)
        span = sorted((int(str(by_name[n]["offset"]), 0), SIZES[by_name[n]["type"]])
                      for n in NEW_FIELDS)
        self.assertEqual([(o, s) for o, s in span if o < 0x258],
                         [(0x23C + 4 * i, 4) for i in range(7)])
        self.assertEqual(span, [(0x23C + 4 * i, 4) for i in range(7)]
                         + [(0x258, 4)]
                         + [(0x25C + 4 * i, 4) for i in range(8)]
                         + [(0x27C, 16), (0x28C, 16), (0x29C, 4), (0x2A0, 4)])
        self.assertEqual(span[-1][0] + span[-1][1], 0x2A4)

    def test_golden_values(self):
        pair = json.loads(PAIR.read_text(encoding="utf-8"))["instances"]["racers"]
        gstate = json.loads(GSTATE.read_text(encoding="utf-8"))["instances"]["racers"]
        self.assertEqual(len(pair), 8)
        self.assertEqual(len(gstate), 8)
        for racers in (pair, gstate):
            for r in racers:
                for i in range(1, 8):
                    self.assertEqual(r[f"lap_times_{i}"], 0)
                for name in NEW_FIELDS:
                    if name.startswith(("accel_time_",)):
                        self.assertEqual(r[name], 0, name)
                    if name == "trip_distance":
                        self.assertEqual(r[name], 0.0, name)
                    if name == "lap_speed_record_4_7":
                        self.assertEqual(r[name], [0.0, 0.0, 0.0, 0.0])
        self.assertEqual(pair[0]["accel_timer_start_tick"], 558)
        self.assertEqual(gstate[0]["accel_timer_start_tick"], 450)
        for i, r in enumerate(pair):
            self.assertEqual(r["accel_timer_start_tick"], 558 if i == 0 else 0)
            rec = r["lap_speed_record_0_3"]
            self.assertEqual(len(rec), 4)
            self.assertEqual(r["best_lap_speed_record"], rec[0])
            if i:
                self.assertEqual(rec[0], r["local_velocity_forward"])
            self.assertEqual(rec[1:], [0.0, 0.0, 0.0])
        for r in gstate:
            self.assertEqual(r["lap_speed_record_0_3"], [0.0, 0.0, 0.0, 0.0])
            self.assertEqual(r["best_lap_speed_record"], 0.0)

    def test_gap_shape_and_counts_after_round673(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        layout = syms["layouts"]["Racer"]
        covered, gaps = coverage(layout)
        self.assertEqual(len(layout["fields"]), 552)
        self.assertEqual(covered, 2772)
        self.assertEqual(int(layout["stride"]) - covered, 0)
        self.assertNotIn((0x23C, 0x2A4), gaps)
        self.assertEqual(len(gaps), 0)
        self.assertEqual(max((b - a for a, b in gaps), default=0), 0)
        self.assertNotIn((0x67C, 0x6B0), gaps)
        self.assertNotIn((0x76C, 0x770), gaps)
        total_fields = total_covered = total_unknown = total_gaps = 0
        for lay in syms["layouts"].values():
            cov, gs = coverage(lay)
            total_fields += len(lay["fields"])
            total_covered += cov
            total_unknown += int(lay["stride"]) - cov
            total_gaps += len(gs)
        self.assertEqual(total_fields, 698)
        self.assertEqual(total_covered, 3508)
        self.assertEqual(total_unknown, 0)
        self.assertEqual(total_gaps, 0)
        self.assertEqual(total_covered + total_unknown,
                         sum(int(lay["stride"]) for lay in syms["layouts"].values()))


if __name__ == "__main__":
    unittest.main()
