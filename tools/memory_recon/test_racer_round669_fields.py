#!/usr/bin/env python3
"""Round 669 regression tests: Racer tail wheel extents, glow colours, part
latch flags, spinout smoke offset, AI target/special state and leader pointer."""
from __future__ import annotations

import json
import math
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
    "wheel_extent_0": (0xA2C, "f32x3"),
    "wheel_extent_1": (0xA38, "f32x3"),
    "wheel_extent_2": (0xA44, "f32x3"),
    "wheel_extent_3": (0xA50, "f32x3"),
    "glow_a_source_color": (0xA6C, "u32"),
    "glow_a_source_color_secondary": (0xA70, "u32"),
    "part_effect_flag_0_3": (0xA74, "u8x4"),
    "part_effect_flag_4_7": (0xA78, "u8x4"),
    "part_effect_flag_8_11": (0xA7C, "u8x4"),
    "part_effect_flag_12_15": (0xA80, "u8x4"),
    "spinout_smoke_offset": (0xAC4, "f32x3"),
    "part_visibility_mode": (0xAD0, "u32"),
    "ai_target_delta": (0x80C, "f32x3"),
    "ai_special_state_deadline_tick": (0x830, "u32"),
    "ai_special_state_active": (0x834, "u32"),
    "ai_stuck_counter": (0x838, "u32"),
    "ai_leader_racer_ptr": (0x5B0, "ptr32"),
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


class RacerRound669FieldsTests(unittest.TestCase):
    def test_yaml_declares_17_fields_exactly_once(self):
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
        for token in ("sub_508D70", "sub_4ECAC0", "sub_4497D0", ":HLFW", ":HLRW"):
            self.assertIn(token, ev["wheel_extent_0"])
        for token in ("sub_508D70", "sub_4ECAC0", "':HRFW'", "':MRFW'"):
            self.assertIn(token, ev["wheel_extent_1"])
        for token in ("sub_508D70", "sub_4ECAC0", "':HRRW'", "':MLRW'"):
            self.assertIn(token, ev["wheel_extent_2"])
        for token in ("sub_508D70", "sub_4ECAC0", "':HLRW'", "':MRRW'"):
            self.assertIn(token, ev["wheel_extent_3"])
        for token in ("sub_508590", "0xFF8080FF", "sub_44E380"):
            self.assertIn(token, ev["glow_a_source_color"])
        for token in ("sub_44A510", "sub_528200", "sub_44E620", "sub_50A3B0"):
            self.assertIn(token, ev["part_effect_flag_0_3"])
        for token in ("sub_44D7E0", "sub_5084D0", "0.85", "-0.25", "-0.85"):
            self.assertIn(token, ev["spinout_smoke_offset"])
        for token in ("sub_508D70", "sub_50DD60", "sub_472C30", "sub_472BE0"):
            self.assertIn(token, ev["part_visibility_mode"])
        for token in ("sub_40DFA0", "sub_41B8B0", "sub_41B0A0", "0x5B0"):
            self.assertIn(token, ev["ai_target_delta"])
        for token in ("sub_40CF60", "sub_40D080", "0x830"):
            self.assertIn(token, ev["ai_special_state_deadline_tick"])
            self.assertIn(token, ev["ai_special_state_active"])
        for token in ("sub_41B8B0", "0x43C", "sub_448FC0"):
            self.assertIn(token, ev["ai_stuck_counter"])
        for token in ("sub_401940", "sub_402050", "sub_41B0A0", "sub_401B90"):
            self.assertIn(token, ev["ai_leader_racer_ptr"])

    def test_golden_values(self):
        pair = json.loads(PAIR.read_text(encoding="utf-8"))["instances"]["racers"]
        gstate = json.loads(GSTATE.read_text(encoding="utf-8"))["instances"]["racers"]
        self.assertEqual(len(pair), 8)
        self.assertEqual(len(gstate), 8)
        for racers in (pair, gstate):
            for r in racers:
                for name in NEW_FIELDS:
                    self.assertIn(name, r)
        # per-wheel extents of pairfinal racer 0 (FCE 'HLFW'/'HRFW'/'HRRW'/'HLRW')
        self.assertAlmostEqual(pair[0]["wheel_extent_0"][0], 0.15710610151290894, places=7)
        self.assertAlmostEqual(pair[0]["wheel_extent_0"][2], 0.3552442193031311, places=7)
        self.assertAlmostEqual(pair[0]["wheel_extent_2"][1], 0.37523046135902405, places=7)
        for r in pair:
            for i in range(4):
                ext = r[f"wheel_extent_{i}"]
                self.assertEqual(len(ext), 3)
                self.assertTrue(all(v > 0 for v in ext))
        # spinout smoke offsets: x=y=0, z is a length product
        self.assertAlmostEqual(pair[0]["spinout_smoke_offset"][2], -0.5587499737739563, places=7)
        self.assertAlmostEqual(pair[2]["spinout_smoke_offset"][2], 1.9329508543014526, places=7)
        for r in pair:
            self.assertEqual(r["spinout_smoke_offset"][0], 0.0)
            self.assertEqual(r["spinout_smoke_offset"][1], 0.0)
        # AI target delta: player racer0 zero, AI racers nonzero; snapshot dumps zero
        self.assertEqual(pair[0]["ai_target_delta"], [0.0, 0.0, 0.0])
        self.assertAlmostEqual(pair[1]["ai_target_delta"][0], 15.857288360595703, places=4)
        for r in gstate:
            self.assertEqual(r["ai_target_delta"], [0.0, 0.0, 0.0])
        # part visibility mode values
        self.assertEqual([r["part_visibility_mode"] for r in pair], [0, 2, 0, 0, 0, 0, 0, 0])
        self.assertEqual([r["part_visibility_mode"] for r in gstate], [0, 0, 2, 0, 0, 0, 0, 0])
        # zero-initialised fields
        for r in pair + gstate:
            for name in ("glow_a_source_color", "glow_a_source_color_secondary",
                         "ai_special_state_deadline_tick", "ai_special_state_active",
                         "ai_stuck_counter", "ai_leader_racer_ptr"):
                self.assertEqual(r[name], 0)
            for name in ("part_effect_flag_0_3", "part_effect_flag_4_7",
                         "part_effect_flag_8_11", "part_effect_flag_12_15"):
                self.assertEqual(r[name], [0, 0, 0, 0])

    def test_gap_shape_and_counts_after_round669(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        layout = syms["layouts"]["Racer"]
        covered, gaps = coverage(layout)
        self.assertEqual(len(layout["fields"]), 502)
        self.assertEqual(covered, 2613)
        self.assertEqual(int(layout["stride"]) - covered, 159)
        self.assertNotIn((0x80C, 0x818), gaps)
        self.assertNotIn((0xA2C, 0xA5C), gaps)
        self.assertNotIn((0xAC4, 0xAD4), gaps)
        self.assertNotIn((0x82C, 0x83C), gaps)
        self.assertNotIn((0x5A8, 0x5B0), gaps)
        self.assertNotIn((0x2A8, 0x2AC), gaps)
        self.assertNotIn((0x7FC, 0x800), gaps)
        self.assertNotIn((0x82C, 0x830), gaps)
        self.assertNotIn((0xA98, 0xAC4), gaps)
        self.assertNotIn((0xA84, 0xAC4), gaps)
        self.assertNotIn((0xA07, 0xA08), gaps)
        self.assertEqual(len(gaps), 18)
        total_fields = total_covered = total_unknown = total_gaps = 0
        for lay in syms["layouts"].values():
            cov, gs = coverage(lay)
            total_fields += len(lay["fields"])
            total_covered += cov
            total_unknown += int(lay["stride"]) - cov
            total_gaps += len(gs)
        self.assertEqual(total_fields, 641)
        self.assertEqual(total_covered, 3321)
        self.assertEqual(total_unknown, 187)
        self.assertEqual(total_gaps, 25)


if __name__ == "__main__":
    unittest.main()
