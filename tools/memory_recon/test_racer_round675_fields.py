#!/usr/bin/env python3
"""Round 675 regression tests: Racer gap 0x89..0x8C (3 align-pad bytes),
0x454..0x460 (gear-shift/input flags + shift progress) and 0x5B8..0x5C4
(two AI 0/1/2 slot states + reserved word) — 14 fields / 27 B."""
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
    "orientation_renorm_align_pad_0": (0x89, "u8", "verified"),
    "orientation_renorm_align_pad_1": (0x8A, "u8", "verified"),
    "orientation_renorm_align_pad_2": (0x8B, "u8", "verified"),
    "downshift_flag": (0x454, "u8", "inferred"),
    "input_bit4_flag": (0x455, "u8", "inferred"),
    "input_bit5_flag": (0x456, "u8", "inferred"),
    "gear_shift_align_pad": (0x457, "u8", "verified"),
    "gear_shift_delay_timer": (0x458, "u16", "inferred"),
    "input_action6_flag": (0x45A, "u8", "inferred"),
    "input_action1_flag": (0x45B, "u8", "inferred"),
    "shift_progress": (0x45C, "i32", "inferred"),
    "ai_update_timeslice_state": (0x5B8, "u32", "inferred"),
    "ai_reposition_target_state": (0x5BC, "u32", "inferred"),
    "ai_slot_state_reserved_word": (0x5C0, "u32", "verified"),
}
NONZERO_AI = {
    "ai_update_timeslice_state": 1,
    "ai_reposition_target_state": 2,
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


class RacerRound675FieldsTests(unittest.TestCase):
    def test_yaml_declares_14_fields_once_at_expected_offsets(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        fields = syms["layouts"]["Racer"]["fields"]
        by_name = {f["name"]: f for f in fields}
        self.assertEqual(len(fields), len(by_name))
        self.assertEqual(len(NEW_FIELDS), 14)
        for name, (offset, typ, conf) in NEW_FIELDS.items():
            f = by_name[name]
            self.assertEqual(int(str(f["offset"]), 0), offset, name)
            self.assertEqual(f["type"], typ, name)
            self.assertEqual(f["confidence"], conf, name)
            self.assertEqual(f["phase"], "race", name)
            ev = f["evidence"]
            self.assertIn(f"{offset:#x}", ev.lower(), name)
            if conf == "inferred":
                self.assertIn("sub_", ev, name)
            elif "align_pad" in name:
                self.assertIn("PADDING", ev, name)
            else:
                self.assertIn("40/40", ev, name)
        # the three gaps are fully tiled with no overlap and exact boundaries
        span = sorted((int(str(by_name[n]["offset"]), 0), SIZES[by_name[n]["type"]])
                      for n in NEW_FIELDS)
        self.assertEqual(span, [
            (0x89, 1), (0x8A, 1), (0x8B, 1),
            (0x454, 1), (0x455, 1), (0x456, 1), (0x457, 1), (0x458, 2),
            (0x45A, 1), (0x45B, 1), (0x45C, 4),
            (0x5B8, 4), (0x5BC, 4), (0x5C0, 4),
        ])
        self.assertEqual(span[2][0] + span[2][1], 0x8C)
        self.assertEqual(span[10][0] + span[10][1], 0x460)
        self.assertEqual(span[13][0] + span[13][1], 0x5C4)

    def test_golden_values(self):
        pair = json.loads(PAIR.read_text(encoding="utf-8"))["instances"]["racers"]
        gstate = json.loads(GSTATE.read_text(encoding="utf-8"))["instances"]["racers"]
        self.assertEqual(len(pair), 8)
        self.assertEqual(len(gstate), 8)
        for racers in (pair, gstate):
            for i, r in enumerate(racers):
                for name in NEW_FIELDS:
                    self.assertIn(name, r)
                    expected = NONZERO_AI.get(name, 0) if i else 0
                    self.assertEqual(r[name], expected, (i, name))

    def test_gap_shape_and_counts_after_round675(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        layout = syms["layouts"]["Racer"]
        covered, gaps = coverage(layout)
        self.assertEqual(len(layout["fields"]), 514)
        self.assertEqual(covered, 2649)
        self.assertEqual(int(layout["stride"]) - covered, 123)
        self.assertEqual(len(gaps), 14)
        self.assertEqual(max(b - a for a, b in gaps), 40)
        for gone in ((0x89, 0x8C), (0x454, 0x460), (0x5B8, 0x5C4)):
            self.assertNotIn(gone, gaps)
        for still in ((0x28, 0x34), (0x1A7, 0x1A8), (0x1FC, 0x208),
                      (0x5E0, 0x5E4), (0x5F0, 0x5F4), (0x6BC, 0x6E4)):
            self.assertIn(still, gaps)
        total_fields = total_covered = total_unknown = total_gaps = 0
        for lay in syms["layouts"].values():
            cov, gs = coverage(lay)
            total_fields += len(lay["fields"])
            total_covered += cov
            total_unknown += int(lay["stride"]) - cov
            total_gaps += len(gs)
        self.assertEqual(total_fields, 653)
        self.assertEqual(total_covered, 3357)
        self.assertEqual(total_unknown, 151)
        self.assertEqual(total_gaps, 21)
        self.assertEqual(total_covered + total_unknown,
                         sum(int(lay["stride"]) for lay in syms["layouts"].values()))


if __name__ == "__main__":
    unittest.main()
