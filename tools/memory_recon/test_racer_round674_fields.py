#!/usr/bin/env python3
"""Round 674 regression tests: Racer AI driving/engagement state block
0x67C..0x6B0 (52 B) and the glow_b/glow_a zero slots 0x668 / 0x674 / 0x76C
(16 fields, 64 B)."""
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
    "glow_b_zero_word_0": (0x668, "u32", "inferred"),
    "glow_b_zero_word_1": (0x674, "u32", "inferred"),
    "ai_reposition_target_racer_ptr": (0x67C, "ptr32", "inferred"),
    "ai_pending_command_queue_head": (0x680, "ptr32", "inferred"),
    "ai_alt_driving_state": (0x684, "u32", "inferred"),
    "ai_driving_state": (0x688, "u32", "inferred"),
    "ai_driving_state_return": (0x68C, "u32", "inferred"),
    "ai_chase_timer": (0x690, "u32", "inferred"),
    "ai_chase_counter": (0x694, "u32", "inferred"),
    "ai_pack_proximity_level": (0x698, "u32", "inferred"),
    "ai_awareness_flags": (0x69C, "u32", "inferred"),
    "ai_engagement_deadline_tick": (0x6A0, "u32", "inferred"),
    "ai_state_reserved_tail_0_3": (0x6A4, "u8x4", "verified"),
    "ai_state_reserved_tail_4_7": (0x6A8, "u8x4", "verified"),
    "ai_state_reserved_tail_8_11": (0x6AC, "u8x4", "verified"),
    "glow_a_zero_word_0": (0x76C, "u32", "inferred"),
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


class RacerRound674FieldsTests(unittest.TestCase):
    def test_yaml_declares_16_ai_and_glow_fields_exactly_once(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        fields = syms["layouts"]["Racer"]["fields"]
        by_name = {f["name"]: f for f in fields}
        self.assertEqual(len(fields), len(by_name))
        for name, (offset, typ, conf) in NEW_FIELDS.items():
            f = by_name[name]
            self.assertEqual(int(str(f["offset"]), 0), offset, name)
            self.assertEqual(f["type"], typ, name)
            self.assertEqual(f["confidence"], conf, name)
            self.assertEqual(f["phase"], "race", name)
            ev = f["evidence"]
            tokens = ("sub_", "40/40", "0x") if conf == "inferred" else ("40/40", "0x")
            for token in tokens:
                self.assertIn(token, ev, name)
        # the 52-byte gap is fully tiled: 10 dwords + 3 u8x4 reserved words
        span = sorted((int(str(by_name[n]["offset"]), 0), SIZES[by_name[n]["type"]])
                      for n in NEW_FIELDS if 0x67C <= int(str(by_name[n]["offset"]), 0) < 0x6B0)
        self.assertEqual(span, [(0x67C + 4 * i, 4) for i in range(10)]
                         + [(0x6A4, 4), (0x6A8, 4), (0x6AC, 4)])
        self.assertEqual(span[-1][0] + span[-1][1], 0x6B0)

    def test_golden_values(self):
        pair = json.loads(PAIR.read_text(encoding="utf-8"))["instances"]["racers"]
        gstate = json.loads(GSTATE.read_text(encoding="utf-8"))["instances"]["racers"]
        self.assertEqual(len(pair), 8)
        self.assertEqual(len(gstate), 8)
        for racers in (pair, gstate):
            for r in racers:
                for name, (off, typ, conf) in NEW_FIELDS.items():
                    self.assertIn(name, r)
                    if typ == "u8x4":
                        self.assertEqual(r[name], [0, 0, 0, 0], name)
                    elif name == "ai_driving_state":
                        self.assertEqual(r[name], 1, name)
                    else:
                        self.assertEqual(r[name], 0, name)

    def test_gap_shape_and_counts_after_round674(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        layout = syms["layouts"]["Racer"]
        covered, gaps = coverage(layout)
        self.assertEqual(len(layout["fields"]), 552)
        self.assertEqual(covered, 2772)
        self.assertEqual(int(layout["stride"]) - covered, 0)
        self.assertEqual(len(gaps), 0)
        self.assertEqual(max((b - a for a, b in gaps), default=0), 0)
        for gone in ((0x668, 0x66C), (0x674, 0x678), (0x67C, 0x6B0), (0x76C, 0x770)):
            self.assertNotIn(gone, gaps)
        self.assertNotIn((0x6BC, 0x6E4), gaps)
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
