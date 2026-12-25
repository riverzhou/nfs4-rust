#!/usr/bin/env python3
"""Round 675 (s1-mine674) regression tests: Racer progress / collision / handling
timers and node trackers named from the Round674 12-snapshot active-race capture
plus existing Hex-Rays decompilation (16 fields / 78 B)."""
from __future__ import annotations

import json
import struct
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
PAIR = ROOT / "docs/data/pairfinal_state.json"
GSTATE = ROOT / "docs/data/gstate_frame1435_state.json"
YAML = ROOT / "docs/memory_symbols.yaml"

FIELDS = [
    ("last_progress_road_node", 0xF0, "u32", "inferred"),
    ("race_progress", 0xF4, "u32", "inferred"),
    ("vehicle_reset_flag", 0x1A4, "u16", "inferred"),
    ("collision_other_racer_ptr", 0x1A8, "ptr32", "inferred"),
    ("collision_strength", 0x1AC, "f32", "inferred"),
    ("collision_impulse_vec3", 0x1B0, "f32x3", "inferred"),
    ("collision_point", 0x1BC, "f32x3", "inferred"),
    ("collision_event_code", 0x1C8, "u32", "inferred"),
    ("glow_b_mode_change_tick", 0x5D0, "u32", "inferred"),
    ("glow_b_mode_reserved_0_3", 0x5D4, "u32", "verified"),
    ("gear_ratio_hold_timer", 0x5D8, "u32", "inferred"),
    ("ai_special_state_activation_count", 0x5E4, "u32", "inferred"),
    ("tire_slip_deadline_tick", 0x5E8, "u32", "inferred"),
    ("ai_nearby_racer_road_node", 0x5EC, "u32", "inferred"),
    ("progress_watch_tick", 0x6B4, "u32", "inferred"),
    ("progress_watch_node", 0x6B8, "u32", "inferred"),
]
SIZES = {
    "u8": 1, "i8": 1, "u16": 2, "i16": 2, "u32": 4, "i32": 4, "f32": 4,
    "ptr32": 4, "f32x2": 8, "f32x3": 12, "f32x4": 16, "f32x7": 28, "f32x9": 36,
    "u8x4": 4, "u8x32": 32, "ascii12": 12, "ascii16": 16, "ptr32x8": 32,
}
EVIDENCE_TOKENS = {
    "last_progress_road_node": ("sub_44DEF0", "sub_460CA0", "0xF0"),
    "race_progress": ("sub_44E0D0", "sub_40B240", "0xF4"),
    "vehicle_reset_flag": ("sub_448680", "sub_419780", "0x1A4"),
    "collision_other_racer_ptr": ("sub_45B4C0", "sub_40A9A0", "0x1A8"),
    "collision_strength": ("sub_45D8C0", "sub_45B4C0", "0x1AC"),
    "collision_impulse_vec3": ("sub_45B4C0", "sub_45D8C0", "0x1B0"),
    "collision_point": ("sub_45D8C0", "sub_44C430", "0x1BC"),
    "collision_event_code": ("sub_45D8C0", "sub_45B4C0", "0x1C8"),
    "glow_b_mode_change_tick": ("sub_41BB30", "sub_41BBC0", "0x5D0"),
    "glow_b_mode_reserved_0_3": ("0x5D4", "disasm", "zero"),
    "gear_ratio_hold_timer": ("sub_40D2E0", "0x5D8", "0x1107"),
    "ai_special_state_activation_count": ("sub_40D1E0", "sub_40D260", "0x5E4"),
    "tire_slip_deadline_tick": ("sub_40A9A0", "sub_40FB90", "0x5E8"),
    "ai_nearby_racer_road_node": ("sub_412150", "sub_41B7E0", "0x5EC"),
    "progress_watch_tick": ("sub_4122A0", "sub_4175F0", "0x6B4"),
    "progress_watch_node": ("sub_4122A0", "sub_4175F0", "0x6B8"),
}
EXPECTED = {
 "gstatecheck2": {
  "ai_nearby_racer_road_node": [
   0,
   0,
   0,
   0,
   0,
   0,
   0,
   0
  ],
  "ai_special_state_activation_count": [
   0,
   0,
   0,
   0,
   0,
   0,
   0,
   0
  ],
  "collision_event_code": [
   0,
   0,
   0,
   0,
   0,
   0,
   0,
   0
  ],
  "collision_impulse_vec3": [
   [
    0.0,
    0.0,
    0.0
   ],
   [
    0.0,
    0.0,
    0.0
   ],
   [
    0.0,
    0.0,
    0.0
   ],
   [
    0.0,
    0.0,
    0.0
   ],
   [
    0.0,
    0.0,
    0.0
   ],
   [
    0.0,
    0.0,
    0.0
   ],
   [
    0.0,
    0.0,
    0.0
   ],
   [
    0.0,
    0.0,
    0.0
   ]
  ],
  "collision_other_racer_ptr": [
   0,
   0,
   0,
   0,
   0,
   0,
   0,
   0
  ],
  "collision_point": [
   [
    0.0,
    0.0,
    0.0
   ],
   [
    0.0,
    0.0,
    0.0
   ],
   [
    0.0,
    0.0,
    0.0
   ],
   [
    0.0,
    0.0,
    0.0
   ],
   [
    0.0,
    0.0,
    0.0
   ],
   [
    0.0,
    0.0,
    0.0
   ],
   [
    0.0,
    0.0,
    0.0
   ],
   [
    0.0,
    0.0,
    0.0
   ]
  ],
  "collision_strength": [
   0.0,
   0.0,
   0.0,
   0.0,
   0.0,
   0.0,
   0.0,
   0.0
  ],
  "gear_ratio_hold_timer": [
   0,
   0,
   0,
   0,
   0,
   0,
   0,
   0
  ],
  "glow_b_mode_change_tick": [
   0,
   0,
   0,
   0,
   0,
   0,
   0,
   0
  ],
  "glow_b_mode_reserved_0_3": [
   0,
   0,
   0,
   0,
   0,
   0,
   0,
   0
  ],
  "last_progress_road_node": [
   1065,
   1068,
   1071,
   1074,
   1077,
   1080,
   1083,
   1086
  ],
  "progress_watch_node": [
   0,
   0,
   0,
   0,
   0,
   0,
   0,
   0
  ],
  "progress_watch_tick": [
   0,
   0,
   0,
   0,
   0,
   0,
   0,
   0
  ],
  "race_progress": [
   0,
   0,
   0,
   0,
   0,
   0,
   0,
   0
  ],
  "tire_slip_deadline_tick": [
   0,
   0,
   0,
   0,
   0,
   0,
   0,
   0
  ],
  "vehicle_reset_flag": [
   0,
   0,
   0,
   0,
   0,
   0,
   0,
   0
  ]
 },
 "pairfinal": {
  "ai_nearby_racer_road_node": [
   0,
   0,
   0,
   0,
   0,
   0,
   0,
   0
  ],
  "ai_special_state_activation_count": [
   0,
   0,
   0,
   0,
   0,
   0,
   0,
   0
  ],
  "collision_event_code": [
   0,
   0,
   0,
   0,
   0,
   0,
   0,
   0
  ],
  "collision_impulse_vec3": [
   [
    0.0,
    0.0,
    0.0
   ],
   [
    0.0,
    0.0,
    0.0
   ],
   [
    0.0,
    0.0,
    0.0
   ],
   [
    0.0,
    0.0,
    0.0
   ],
   [
    0.0,
    0.0,
    0.0
   ],
   [
    0.0,
    0.0,
    0.0
   ],
   [
    0.0,
    0.0,
    0.0
   ],
   [
    0.0,
    0.0,
    0.0
   ]
  ],
  "collision_other_racer_ptr": [
   0,
   0,
   0,
   0,
   0,
   0,
   0,
   0
  ],
  "collision_point": [
   [
    0.0,
    0.0,
    0.0
   ],
   [
    0.0,
    0.0,
    0.0
   ],
   [
    0.0,
    0.0,
    0.0
   ],
   [
    0.0,
    0.0,
    0.0
   ],
   [
    0.0,
    0.0,
    0.0
   ],
   [
    0.0,
    0.0,
    0.0
   ],
   [
    0.0,
    0.0,
    0.0
   ],
   [
    0.0,
    0.0,
    0.0
   ]
  ],
  "collision_strength": [
   0.0,
   0.0,
   0.0,
   0.0,
   0.0,
   0.0,
   0.0,
   0.0
  ],
  "gear_ratio_hold_timer": [
   0,
   0,
   0,
   0,
   0,
   0,
   0,
   0
  ],
  "glow_b_mode_change_tick": [
   0,
   0,
   0,
   0,
   0,
   0,
   0,
   0
  ],
  "glow_b_mode_reserved_0_3": [
   0,
   0,
   0,
   0,
   0,
   0,
   0,
   0
  ],
  "last_progress_road_node": [
   1065,
   1068,
   1071,
   1074,
   1077,
   1080,
   1083,
   1086
  ],
  "progress_watch_node": [
   0,
   0,
   0,
   0,
   0,
   0,
   0,
   0
  ],
  "progress_watch_tick": [
   0,
   0,
   0,
   0,
   0,
   0,
   0,
   0
  ],
  "race_progress": [
   0,
   0,
   0,
   0,
   0,
   0,
   0,
   0
  ],
  "tire_slip_deadline_tick": [
   0,
   0,
   0,
   0,
   0,
   0,
   0,
   0
  ],
  "vehicle_reset_flag": [
   0,
   0,
   0,
   0,
   0,
   0,
   0,
   0
  ]
 }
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


def pack_value(field_type, value):
    if field_type == "f32":
        return struct.pack("<f", float(value))
    if field_type == "f32x3":
        return struct.pack("<3f", *[float(x) for x in value])
    return int(value)


class RacerRound675FieldsTests(unittest.TestCase):
    def test_yaml_declares_16_fields(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        fields = syms["layouts"]["Racer"]["fields"]
        by_name = {f["name"]: f for f in fields}
        self.assertEqual(len(fields), len(by_name))
        for name, off, typ, conf in FIELDS:
            self.assertIn(name, by_name)
            f = by_name[name]
            self.assertEqual(int(str(f["offset"]), 0), off, name)
            self.assertEqual(f["type"], typ, name)
            self.assertEqual(f["confidence"], conf, name)
            self.assertEqual(f["phase"], "race", name)
            for token in EVIDENCE_TOKENS[name]:
                self.assertIn(token, f["evidence"], (name, token))

    def test_goldens_match_raw_expected_values(self):
        for path, dump in ((PAIR, "pairfinal"), (GSTATE, "gstatecheck2")):
            racers = json.loads(path.read_text(encoding="utf-8"))["instances"]["racers"]
            self.assertEqual(len(racers), 8)
            exp = EXPECTED[dump]
            for i, racer in enumerate(racers):
                for name, _off, typ, _conf in FIELDS:
                    self.assertIn(name, racer, (path.name, i, name))
                    got = pack_value(typ, racer[name])
                    self.assertEqual(got, pack_value(typ, exp[name][i]),
                                     (path.name, i, name))

    def test_gap_shape_and_counts_after_675(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        layout = syms["layouts"]["Racer"]
        covered, gaps = coverage(layout)
        self.assertEqual(len(layout["fields"]), 514)
        self.assertEqual(covered, 2649)
        self.assertEqual(int(layout["stride"]) - covered, 123)
        self.assertEqual(len(gaps), 14)
        self.assertEqual(max(b - a for a, b in gaps), 40)
        self.assertNotIn((0xF0, 0xF8), gaps)
        for g in ((0x28, 0x34), (0x1A7, 0x1A8), (0x1FC, 0x208),
                  (0x5E0, 0x5E4), (0x5F0, 0x5F4), (0x6BC, 0x6E4)):
            self.assertIn(g, gaps)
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
