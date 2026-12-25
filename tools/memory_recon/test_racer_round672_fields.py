#!/usr/bin/env python3
"""Round 672 regression tests: the 132-byte Racer AI-profile snapshot gap
0x774..0x7F8 (12 inferred fields)."""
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
    "ai_radio_record_ptr": (0x774, "ptr32"),
    "ai_profile_deadline_tick": (0x778, "u32"),
    "ai_profile_progress_node": (0x77C, "u16"),
    "ai_profile_flags": (0x77E, "u16"),
    "ai_profile_position": (0x780, "f32x3"),
    "ai_profile_orientation": (0x78C, "f32x9"),
    "ai_profile_velocity": (0x7B0, "f32x3"),
    "ai_profile_angular_velocity": (0x7BC, "f32x3"),
    "ai_profile_applied_tick": (0x7C8, "u32"),
    "ai_profile_age_ticks": (0x7CC, "i32"),
    "ai_profile_aux_block": (0x7D0, "f32x9"),
    "ai_profile_speed_target": (0x7F4, "f32"),
}
ZERO_LEN = {
    "ai_radio_record_ptr": 0, "ai_profile_deadline_tick": 0,
    "ai_profile_progress_node": 0, "ai_profile_flags": 0,
    "ai_profile_position": 3, "ai_profile_orientation": 9,
    "ai_profile_velocity": 3, "ai_profile_angular_velocity": 3,
    "ai_profile_applied_tick": 0, "ai_profile_age_ticks": 0,
    "ai_profile_aux_block": 9, "ai_profile_speed_target": 0,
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


class RacerRound672FieldsTests(unittest.TestCase):
    def test_yaml_declares_12_ai_profile_fields_exactly_once(self):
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
        self.assertEqual(span, [(0x774, 4), (0x778, 4), (0x77C, 2), (0x77E, 2),
                                (0x780, 12), (0x78C, 36), (0x7B0, 12), (0x7BC, 12),
                                (0x7C8, 4), (0x7CC, 4), (0x7D0, 36), (0x7F4, 4)])
        self.assertEqual(span[-1][0] + span[-1][1], 0x7F8)

    def test_golden_values(self):
        pair = json.loads(PAIR.read_text(encoding="utf-8"))["instances"]["racers"]
        gstate = json.loads(GSTATE.read_text(encoding="utf-8"))["instances"]["racers"]
        self.assertEqual(len(pair), 8)
        self.assertEqual(len(gstate), 8)
        for racers in (pair, gstate):
            for r in racers:
                for name, n in ZERO_LEN.items():
                    self.assertIn(name, r)
                    self.assertEqual(r[name], [0] * n if n else 0, name)

    def test_gap_shape_and_counts_after_round672(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        layout = syms["layouts"]["Racer"]
        covered, gaps = coverage(layout)
        self.assertEqual(len(layout["fields"]), 552)
        self.assertEqual(covered, 2772)
        self.assertEqual(int(layout["stride"]) - covered, 0)
        self.assertNotIn((0x774, 0x7F8), gaps)
        self.assertEqual(len(gaps), 0)
        self.assertEqual(max((b - a for a, b in gaps), default=0), 0)
        self.assertNotIn((0x23C, 0x2A4), gaps)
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
