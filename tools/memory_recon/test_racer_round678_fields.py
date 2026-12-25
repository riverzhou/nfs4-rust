"""Round 678 regression tests: close the last 9 Racer gaps (18 fields / 54 B).

Static field names, the two goldens and the coverage totals.
"""
from __future__ import annotations

import json
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
YAML = ROOT / "docs/memory_symbols.yaml"
PAIR = ROOT / "docs/data/pairfinal_state.json"
GSTATE = ROOT / "docs/data/gstate_frame1435_state.json"

SIZES = {
    "u8": 1, "i8": 1, "u16": 2, "i16": 2, "u32": 4, "i32": 4, "f32": 4, "ptr32": 4,
    "f32x2": 8, "f32x3": 12, "f32x4": 16, "f32x7": 28, "f32x9": 36,
    "u8x4": 4, "u8x32": 32, "ascii12": 12, "ascii16": 16, "ptr32x8": 32,
}

# name -> (offset, type, confidence)
NEW = {
    "road_recovery_gate_flag": (0x7, "u8", "inferred"),
    "lap_marker_counter": (0x2B4, "u32", "inferred"),
    "lap_max_speed_excess_accumulator": (0x2B8, "i32", "inferred"),
    "reserved_zero_word_0x2c0": (0x2C0, "u32", "verified"),
    "reserved_zero_word_0x2c4": (0x2C4, "u32", "verified"),
    "reserved_zero_word_0x2c8": (0x2C8, "u32", "verified"),
    "throttle_cut_state_word": (0x2CC, "u32", "inferred"),
    "reverse_gear_flag": (0x44F, "u8", "inferred"),
    "unused_reset_word_0x4f0": (0x4F0, "u32", "verified"),
    "unused_reset_word_0x4f8": (0x4F8, "u32", "verified"),
    "unused_reset_word_0x4fc": (0x4FC, "u32", "verified"),
    "unused_reset_byte_0x504": (0x504, "u8", "verified"),
    "unused_reset_pad_byte_0_0x505": (0x505, "u8", "verified"),
    "unused_reset_pad_byte_1_0x506": (0x506, "u8", "verified"),
    "unused_reset_pad_byte_2_0x507": (0x507, "u8", "verified"),
    "unused_reset_word_0x508": (0x508, "u32", "verified"),
    "lane_speed_random_addend": (0x5E0, "f32", "inferred"),
    "reserved_zero_word_0x5f0": (0x5F0, "u32", "verified"),
}


def coverage(layout):
    stride = int(layout["stride"])
    cov = bytearray(stride)
    for f in layout["fields"]:
        off = int(str(f["offset"]), 0)
        for p in range(off, min(off + SIZES[f["type"]], stride)):
            cov[p] = 1
    gaps = []
    pos = 0
    while pos < stride:
        if cov[pos]:
            pos += 1
            continue
        end = pos
        while end < stride and not cov[end]:
            end += 1
        gaps.append((pos, end))
        pos = end
    return sum(cov), gaps


class RacerRound678Fields(unittest.TestCase):
    def test_yaml_declares_all_18_fields(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        layout = syms["layouts"]["Racer"]
        by_name = {f["name"]: f for f in layout["fields"]}
        self.assertEqual(len(layout["fields"]), len(by_name))
        for name, (offset, typ, conf) in NEW.items():
            f = by_name[name]
            self.assertEqual(int(str(f["offset"]), 0), offset, name)
            self.assertEqual(f["type"], typ, name)
            self.assertEqual(f["confidence"], conf, name)
            self.assertEqual(f["phase"], "race", name)
            ev = f["evidence"]
            self.assertIn("racer+0x", ev.lower(), name)
            self.assertIn("48/48", ev, name)
        self.assertEqual(len(NEW), 18)

    def test_gap_shape_and_counts_after_round678(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        layout = syms["layouts"]["Racer"]
        covered, gaps = coverage(layout)
        self.assertEqual(len(layout["fields"]), 552)
        self.assertEqual(covered, 2772)
        self.assertEqual(int(layout["stride"]) - covered, 0)
        self.assertEqual(gaps, [])
        self.assertEqual(max((b - a for a, b in gaps), default=0), 0)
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

    def test_golden_values_from_the_two_dumps(self):
        for path in (PAIR, GSTATE):
            d = json.loads(path.read_text(encoding="utf-8"))
            racers = d["instances"]["racers"]
            self.assertEqual(len(racers), 8)
            for r in racers:
                for name, (offset, typ, conf) in NEW.items():
                    self.assertIn(name, r, (path.name, name))
                    self.assertEqual(r[name], 0.0 if typ == "f32" else 0,
                                     (path.name, name))


if __name__ == "__main__":
    unittest.main()
