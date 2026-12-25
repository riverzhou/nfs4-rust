#!/usr/bin/env python3
"""Round 677 regression tests: Racer 0x28..0x34 (3), Racer 0x6BC..0x6E4 (12),
CameraPose 0x10/0xDC/0x160 (3), RacerInfo 0x24/0x30 (2), AgentBlock 0x24/0x60 (2)
- 22 fields. Also checks the 0x1C join_count_mode1 label fix."""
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

NEW = {
    "Racer": {
        "surface_grip_factor": (0x28, "f32", "inferred"),
        "velocity_damping_factor": (0x2C, "f32", "inferred"),
        "surface_type_index": (0x30, "i32", "inferred"),
        "ai_driver_state": (0x6BC, "u32", "inferred"),
        "ai_driver_prev_state": (0x6C0, "u32", "inferred"),
        "ai_driver_flags_0x6c4": (0x6C4, "u8", "inferred"),
        "ai_driver_flags_0x6c5": (0x6C5, "u8", "inferred"),
        "ai_driver_state_reserved_0x6c6": (0x6C6, "u16", "verified"),
        "ai_slot_index": (0x6C8, "u32", "inferred"),
        "ai_driver_state_reserved_0x6cc": (0x6CC, "u32", "verified"),
        "ai_action_index": (0x6D0, "i32", "inferred"),
        "ai_action_cooldown_tick": (0x6D4, "u32", "inferred"),
        "ai_driver_state_reserved_0x6d8": (0x6D8, "u32", "verified"),
        "ai_radio_message_cooldown_tick": (0x6DC, "u32", "inferred"),
        "ai_state11_deadline_tick": (0x6E0, "u32", "inferred"),
    },
    "CameraPose": {
        "reserved_zero_u32_0x10": (0x10, "u32", "verified"),
        "reserved_zero_u32_0xdc": (0xDC, "u32", "verified"),
        "kind10_tuning_0x160": (0x160, "f32", "inferred"),
    },
    "RacerInfo": {
        "driver_profile_flag_0x24": (0x24, "u32", "inferred"),
        "driver_profile_word_0x30": (0x30, "u32", "inferred"),
    },
    "AgentBlock": {
        "join_count_mode3": (0x24, "u32", "inferred"),
        "unused_reset_word_0x60": (0x60, "u32", "verified"),
    },
}

ZERO_KEYS = {
    "Racer": ["surface_type_index", "ai_driver_state", "ai_driver_prev_state",
              "ai_driver_flags_0x6c4", "ai_driver_flags_0x6c5",
              "ai_driver_state_reserved_0x6c6", "ai_slot_index",
              "ai_driver_state_reserved_0x6cc", "ai_action_index",
              "ai_action_cooldown_tick", "ai_driver_state_reserved_0x6d8",
              "ai_radio_message_cooldown_tick", "ai_state11_deadline_tick"],
    "CameraPose": ["reserved_zero_u32_0x10", "reserved_zero_u32_0xdc",
                   "kind10_tuning_0x160"],
    "RacerInfo": ["driver_profile_flag_0x24", "driver_profile_word_0x30"],
    "AgentBlock": ["join_count_mode3", "unused_reset_word_0x60"],
}
ARRAY = {"Racer": "racers", "CameraPose": "camera_pose",
         "RacerInfo": "racer_info", "AgentBlock": "racer_agents"}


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


class Round677FieldsTests(unittest.TestCase):
    def test_yaml_declares_all_22_fields(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        total = 0
        for layout_name, fields in NEW.items():
            layout = syms["layouts"][layout_name]
            by_name = {f["name"]: f for f in layout["fields"]}
            self.assertEqual(len(layout["fields"]), len(by_name))
            for name, (offset, typ, conf) in fields.items():
                total += 1
                f = by_name[name]
                self.assertEqual(int(str(f["offset"]), 0), offset, name)
                self.assertEqual(f["type"], typ, name)
                self.assertEqual(f["confidence"], conf, name)
                self.assertEqual(f["phase"], "race", name)
                ev = f["evidence"]
                self.assertIn(f"{offset:#x}", ev.lower(), name)
                if conf == "inferred":
                    self.assertIn("sub_", ev, name)
        self.assertEqual(total, 22)
        # the 0x1C label was off by one: mode 1, not mode 0
        agents = {f["name"]: f for f in syms["layouts"]["AgentBlock"]["fields"]}
        self.assertIn("join_count_mode1", agents)
        self.assertNotIn("join_count_mode0", agents)
        self.assertEqual(int(str(agents["join_count_mode1"]["offset"]), 0), 0x1C)

    def test_golden_values_from_the_two_dumps(self):
        for path in (PAIR, GSTATE):
            d = json.loads(path.read_text(encoding="utf-8"))
            inst = d["instances"]
            for layout_name, array_name in ARRAY.items():
                objs = inst[array_name]
                self.assertGreaterEqual(len(objs), 1, (path.name, array_name))
                for obj in objs:
                    for key in ZERO_KEYS[layout_name]:
                        self.assertEqual(obj[key], 0, (path.name, array_name, key))
            for r in inst["racers"]:
                self.assertEqual(r["surface_grip_factor"], 0.8700000047683716)
                self.assertEqual(r["velocity_damping_factor"], 0.9800000190734863)
            # default values of the three removed gap words are still there
            self.assertIn("join_count_mode1", inst["racer_agents"][0])
            for key in ("ai_driver_state", "ai_driver_state_reserved_0x6c6",
                        "kind10_tuning_0x160", "unused_reset_word_0x60"):
                self.assertTrue(any(key in o for o in inst["racers"] + inst["camera_pose"]
                                    + inst["racer_agents"] + inst["racer_info"]), key)

    def test_gap_shape_and_counts_after_round677(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        layout = syms["layouts"]["Racer"]
        covered, gaps = coverage(layout)
        self.assertEqual(len(layout["fields"]), 534)
        self.assertEqual(covered, 2718)
        self.assertEqual(int(layout["stride"]) - covered, 54)
        self.assertEqual(len(gaps), 9)
        self.assertEqual(max(b - a for a, b in gaps), 16)
        self.assertEqual(gaps, [
            (0x07, 0x08), (0x2B4, 0x2BC), (0x2C0, 0x2D0),
            (0x44F, 0x450), (0x4F0, 0x4F4), (0x4F8, 0x500),
            (0x504, 0x50C), (0x5E0, 0x5E4), (0x5F0, 0x5F4),
        ])
        for gone in ((0x28, 0x34), (0x6BC, 0x6E4)):
            self.assertNotIn(gone, gaps)
        for name in ("CameraPose", "RacerInfo", "AgentBlock", "FogRegion", "VRoad"):
            cov, gs = coverage(syms["layouts"][name])
            self.assertEqual(cov, int(syms["layouts"][name]["stride"]), name)
            self.assertEqual(gs, [], name)
        total_fields = total_covered = total_unknown = total_gaps = 0
        for lay in syms["layouts"].values():
            cov, gs = coverage(lay)
            total_fields += len(lay["fields"])
            total_covered += cov
            total_unknown += int(lay["stride"]) - cov
            total_gaps += len(gs)
        self.assertEqual(total_fields, 680)
        self.assertEqual(total_covered, 3454)
        self.assertEqual(total_unknown, 54)
        self.assertEqual(total_gaps, 9)
        self.assertEqual(total_covered + total_unknown,
                         sum(int(lay["stride"]) for lay in syms["layouts"].values()))


if __name__ == "__main__":
    unittest.main()
