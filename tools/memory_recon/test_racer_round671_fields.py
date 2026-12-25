#!/usr/bin/env python3
"""Round 671 regression tests: the reserved 44-byte tail (Racer+0xA98..0xAC4)
of the 80-byte Racer+0xA74..0xAC4 effect-state snapshot block."""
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
    "part_effect_state_reserved_0_31": (0xA98, "u8x32", "verified", 32),
    "part_effect_state_reserved_32_35": (0xAB8, "u8x4", "verified", 4),
    "part_effect_state_reserved_36_39": (0xABC, "u8x4", "verified", 4),
    "part_effect_state_reserved_40_43": (0xAC0, "u8x4", "verified", 4),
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


class RacerRound671FieldsTests(unittest.TestCase):
    def test_yaml_declares_4_reserved_fields_exactly_once(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        fields = syms["layouts"]["Racer"]["fields"]
        by_name = {f["name"]: f for f in fields}
        self.assertEqual(len(fields), len(by_name))
        for name, (offset, typ, conf, _) in NEW_FIELDS.items():
            f = by_name[name]
            self.assertEqual(int(str(f["offset"]), 0), offset, name)
            self.assertEqual(f["type"], typ, name)
            self.assertEqual(f["confidence"], conf, name)
            self.assertEqual(f["phase"], "race", name)
            ev = f["evidence"]
            for token in ("RESERVED", "round671", "0x50", "0xA74", "0xAC4",
                          "sub_444880", "0x4448a4"):
                self.assertIn(token, ev, name)
        # the four fields tile 0xA98..0xAC4 without holes or overlap
        span = sorted((int(str(by_name[n]["offset"]), 0), SIZES[by_name[n]["type"]])
                      for n in NEW_FIELDS)
        self.assertEqual(span, [(0xA98, 32), (0xAB8, 4), (0xABC, 4), (0xAC0, 4)])
        self.assertEqual(span[-1][0] + span[-1][1], 0xAC4)

    def test_golden_values(self):
        pair = json.loads(PAIR.read_text(encoding="utf-8"))["instances"]["racers"]
        gstate = json.loads(GSTATE.read_text(encoding="utf-8"))["instances"]["racers"]
        self.assertEqual(len(pair), 8)
        self.assertEqual(len(gstate), 8)
        for racers in (pair, gstate):
            for r in racers:
                for name, (_, _, _, length) in NEW_FIELDS.items():
                    self.assertIn(name, r)
                    self.assertEqual(r[name], [0] * length, name)

    def test_gap_shape_and_counts_after_round671(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        layout = syms["layouts"]["Racer"]
        covered, gaps = coverage(layout)
        self.assertEqual(len(layout["fields"]), 469)
        self.assertEqual(covered, 2496)
        self.assertEqual(int(layout["stride"]) - covered, 276)
        self.assertNotIn((0xA98, 0xAC4), gaps)
        self.assertNotIn((0xA74, 0xAC4), gaps)
        # the two adjacent named arrays and the new reserved tail cover 0xA74..0xAC4
        self.assertNotIn((0x76C, 0x770), gaps)
        self.assertNotIn((0x774, 0x7F8), gaps)
        self.assertEqual(len(gaps), 21)
        total_fields = total_covered = total_unknown = total_gaps = 0
        for lay in syms["layouts"].values():
            cov, gs = coverage(lay)
            total_fields += len(lay["fields"])
            total_covered += cov
            total_unknown += int(lay["stride"]) - cov
            total_gaps += len(gs)
        self.assertEqual(total_fields, 608)
        self.assertEqual(total_covered, 3204)
        self.assertEqual(total_unknown, 304)
        self.assertEqual(total_gaps, 28)
        self.assertEqual(total_covered + total_unknown,
                         sum(int(lay["stride"]) for lay in syms["layouts"].values()))


if __name__ == "__main__":
    unittest.main()
