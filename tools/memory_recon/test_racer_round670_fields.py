#!/usr/bin/env python3
"""Round 670 regression tests: Racer state/event flags, AI target node offset,
respawn counter, mirror part latches and three alignment-padding slots."""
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
    "respawn_counter": (0x2A8, "u32", "inferred"),
    "ai_group_candidate_racer_ptr": (0x6E8, "ptr32", "inferred"),
    "racer_state_flags": (0x5A8, "u32", "inferred"),
    "racer_event_flags": (0x5AC, "u32", "inferred"),
    "ai_target_node_offset": (0x7FC, "i16", "inferred"),
    "ai_target_node_offset_align_pad": (0x7FE, "u16", "verified"),
    "ai_special_state_align_pad": (0x82C, "u8x4", "verified"),
    "wrong_way_align_pad": (0xA07, "u8", "verified"),
    "mirror_part_effect_flag_0_3": (0xA84, "u8x4", "inferred"),
    "mirror_part_effect_flag_4_7": (0xA88, "u8x4", "inferred"),
    "mirror_part_effect_flag_8_11": (0xA8C, "u8x4", "inferred"),
    "mirror_part_effect_flag_12_15": (0xA90, "u8x4", "inferred"),
    "mirror_part_effect_flag_16_19": (0xA94, "u8x4", "inferred"),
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


class RacerRound670FieldsTests(unittest.TestCase):
    def test_yaml_declares_12_fields_exactly_once(self):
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
        ev = {n: by_name[n]["evidence"] for n in NEW_FIELDS}
        for token in ("sub_448E60", "0x2A8", "sub_405790"):
            self.assertIn(token, ev["respawn_counter"])
        for token in ("sub_40BBD0", "sub_40C2B0", "0x6E8", "0x5B0"):
            self.assertIn(token, ev["ai_group_candidate_racer_ptr"])
        for token in ("0x5A8", "0x5A9", "0x5AA", "sub_403220", "sub_403430"):
            self.assertIn(token, ev["racer_state_flags"])
        for token in ("sub_409600", "dword_5CBC5C", "0x5AC"):
            self.assertIn(token, ev["racer_event_flags"])
        for token in ("sub_5241C0", "sub_417260", "sub_4168E0", "0x7FC"):
            self.assertIn(token, ev["ai_target_node_offset"])
        for token in ("PADDING", "0x7FE", "0x800"):
            self.assertIn(token, ev["ai_target_node_offset_align_pad"])
        for token in ("PADDING", "0x82C", "0x830"):
            self.assertIn(token, ev["ai_special_state_align_pad"])
        for token in ("PADDING", "0xA07", "0xA08"):
            self.assertIn(token, ev["wrong_way_align_pad"])
        for name in ("mirror_part_effect_flag_0_3", "mirror_part_effect_flag_4_7",
                     "mirror_part_effect_flag_8_11", "mirror_part_effect_flag_12_15",
                     "mirror_part_effect_flag_16_19"):
            self.assertIn("0xA84", ev[name], name)
        for token in ("sub_44A510", ":OLM", ":ORM", "0x11C"):
            self.assertIn(token, ev["mirror_part_effect_flag_0_3"])
        self.assertIn("0xA97", ev["mirror_part_effect_flag_16_19"])

    def test_golden_values(self):
        pair = json.loads(PAIR.read_text(encoding="utf-8"))["instances"]["racers"]
        gstate = json.loads(GSTATE.read_text(encoding="utf-8"))["instances"]["racers"]
        self.assertEqual(len(pair), 8)
        self.assertEqual(len(gstate), 8)
        for racers in (pair, gstate):
            for r in racers:
                for name in NEW_FIELDS:
                    self.assertIn(name, r)
        for r in pair + gstate:
            self.assertEqual(r["racer_state_flags"], 0x10000)
            self.assertEqual(r["respawn_counter"], 0)
            self.assertEqual(r["racer_event_flags"], 0)
            self.assertEqual(r["ai_group_candidate_racer_ptr"], 0)
            self.assertEqual(r["ai_target_node_offset"], 0)
            self.assertEqual(r["ai_target_node_offset_align_pad"], 0)
            self.assertEqual(r["ai_special_state_align_pad"], [0, 0, 0, 0])
            self.assertEqual(r["wrong_way_align_pad"], 0)
            for name in ("mirror_part_effect_flag_0_3", "mirror_part_effect_flag_4_7",
                         "mirror_part_effect_flag_8_11", "mirror_part_effect_flag_12_15",
                         "mirror_part_effect_flag_16_19"):
                self.assertEqual(r[name], [0, 0, 0, 0], name)

    def test_gap_shape_and_counts_after_round670(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        layout = syms["layouts"]["Racer"]
        covered, gaps = coverage(layout)
        self.assertEqual(len(layout["fields"]), 421)
        self.assertEqual(covered, 2196)
        self.assertEqual(int(layout["stride"]) - covered, 576)
        self.assertNotIn((0x2A8, 0x2AC), gaps)
        self.assertNotIn((0x5A8, 0x5B0), gaps)
        self.assertNotIn((0x6E8, 0x6EC), gaps)
        self.assertNotIn((0x7FC, 0x800), gaps)
        self.assertNotIn((0x82C, 0x830), gaps)
        self.assertNotIn((0xA07, 0xA08), gaps)
        self.assertNotIn((0xA98, 0xAC4), gaps)
        self.assertNotIn((0xA84, 0xAC4), gaps)
        self.assertEqual(len(gaps), 27)
        total_fields = total_covered = total_unknown = total_gaps = 0
        for lay in syms["layouts"].values():
            cov, gs = coverage(lay)
            total_fields += len(lay["fields"])
            total_covered += cov
            total_unknown += int(lay["stride"]) - cov
            total_gaps += len(gs)
        self.assertEqual(total_fields, 560)
        self.assertEqual(total_covered, 2904)
        self.assertEqual(total_unknown, 604)
        self.assertEqual(total_gaps, 34)


if __name__ == "__main__":
    unittest.main()
