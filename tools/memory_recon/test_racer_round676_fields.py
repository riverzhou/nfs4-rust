#!/usr/bin/env python3
"""Round 676 regression tests: Racer gaps 0x000..0x008 (index + 3 flags),
0x0E0..0x0E4 (weather), 0x1A6..0x1A8 (airborne), 0x1CC..0x1D4 (reset lockout
timer/total), 0x1F0..0x1F4 (camera slot), 0x20C..0x214 (AI heading/throttle)
and 0x5DC..0x5E4 (AI reposition retry timer) — 12 fields / 36 B."""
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
    "racer_index": (0x00, "u32", "verified"),
    "racer_active_flag": (0x04, "u8", "inferred"),
    "flat_road_contact_flag": (0x05, "u8", "inferred"),
    "dynamics_enabled_flag": (0x06, "u8", "inferred"),
    "weather_type": (0xE0, "u32", "inferred"),
    "airborne_flag": (0x1A6, "u8", "inferred"),
    "reset_lockout_timer": (0x1CC, "u32", "inferred"),
    "reset_lockout_duration": (0x1D0, "u32", "inferred"),
    "camera_slot_index": (0x1F0, "u32", "inferred"),
    "ai_heading_error_q10": (0x20C, "i32", "inferred"),
    "ai_throttle_brake_command": (0x210, "i32", "inferred"),
    "ai_reposition_retry_timer": (0x5DC, "u32", "inferred"),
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


class RacerRound676FieldsTests(unittest.TestCase):
    def test_yaml_declares_12_fields_once_at_expected_offsets(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        fields = syms["layouts"]["Racer"]["fields"]
        by_name = {f["name"]: f for f in fields}
        self.assertEqual(len(fields), len(by_name))
        self.assertEqual(len(NEW_FIELDS), 12)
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
            else:
                self.assertIn("40", ev, name)
        span = sorted((int(str(by_name[n]["offset"]), 0), SIZES[by_name[n]["type"]])
                      for n in NEW_FIELDS)
        self.assertEqual(span, [
            (0x00, 4), (0x04, 1), (0x05, 1), (0x06, 1), (0xE0, 4), (0x1A6, 1),
            (0x1CC, 4), (0x1D0, 4), (0x1F0, 4), (0x20C, 4), (0x210, 4), (0x5DC, 4),
        ])
        self.assertEqual(span[3][0] + span[3][1], 0x07)
        self.assertEqual(span[4][0] + span[4][1], 0xE4)
        self.assertEqual(span[5][0] + span[5][1], 0x1A7)
        self.assertEqual(span[7][0] + span[7][1], 0x1D4)
        self.assertEqual(span[8][0] + span[8][1], 0x1F4)
        self.assertEqual(span[10][0] + span[10][1], 0x214)
        self.assertEqual(span[11][0] + span[11][1], 0x5E0)

    def test_golden_values(self):
        pair = json.loads(PAIR.read_text(encoding="utf-8"))["instances"]["racers"]
        gstate = json.loads(GSTATE.read_text(encoding="utf-8"))["instances"]["racers"]
        self.assertEqual(len(pair), 8)
        self.assertEqual(len(gstate), 8)
        for racers in (pair, gstate):
            for i, r in enumerate(racers):
                self.assertEqual(r["racer_index"], i)
                self.assertEqual(r["racer_active_flag"], 1)
                self.assertEqual(r["flat_road_contact_flag"], 0)
                self.assertEqual(r["dynamics_enabled_flag"], 1)
                self.assertEqual(r["weather_type"], 0)
                self.assertEqual(r["airborne_flag"], 0)
                self.assertEqual(r["reset_lockout_timer"], 0)
                self.assertEqual(r["reset_lockout_duration"], 0)
                self.assertEqual(r["camera_slot_index"], 0)
                self.assertEqual(r["ai_heading_error_q10"], 0)
                self.assertEqual(r["ai_throttle_brake_command"], 256)
                self.assertEqual(r["ai_reposition_retry_timer"], 0)

    def test_gap_shape_and_counts_after_round676(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        layout = syms["layouts"]["Racer"]
        covered, gaps = coverage(layout)
        self.assertEqual(len(layout["fields"]), 514)
        self.assertEqual(covered, 2649)
        self.assertEqual(int(layout["stride"]) - covered, 123)
        self.assertEqual(len(gaps), 14)
        self.assertEqual(max(b - a for a, b in gaps), 40)
        self.assertEqual(gaps, [
            (0x07, 0x08), (0x28, 0x34), (0x1A7, 0x1A8), (0x1FC, 0x208),
            (0x228, 0x22C), (0x2B4, 0x2BC), (0x2C0, 0x2D0), (0x44F, 0x450),
            (0x4F0, 0x4F4), (0x4F8, 0x500), (0x504, 0x50C), (0x5E0, 0x5E4),
            (0x5F0, 0x5F4), (0x6BC, 0x6E4),
        ])
        for gone in ((0x00, 0x08), (0xE0, 0xE4), (0x1A6, 0x1A8),
                     (0x1CC, 0x1D4), (0x1F0, 0x1F4), (0x20C, 0x214),
                     (0x5DC, 0x5E4)):
            self.assertNotIn(gone, gaps)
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
