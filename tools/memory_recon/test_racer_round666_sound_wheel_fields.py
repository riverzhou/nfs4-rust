#!/usr/bin/env python3
"""Round 666 regression tests: Racer sound-event queue + wheel particle latch."""
from __future__ import annotations

import json
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
GOLDEN = ROOT / "docs/data/pairfinal_state.json"
GSTATE = ROOT / "docs/data/gstate_frame1435_state.json"
YAML = ROOT / "docs/memory_symbols.yaml"

SIZES = {
    "u8": 1, "i8": 1, "u16": 2, "i16": 2, "u32": 4, "i32": 4, "f32": 4,
    "ptr32": 4, "f32x2": 8, "f32x3": 12, "f32x4": 16, "f32x7": 28, "f32x9": 36,
    "u8x4": 4, "u8x32": 32, "ascii12": 12, "ascii16": 16, "ptr32x8": 32,
}
REC_KEYS = ["action", "id", "group", "variant", "volume_q16", "aux"]

WHEEL_POINT_2 = [-82.26984405517578, 7.817258834838867, 65.09663391113281]
WHEEL_POINT_3 = [-81.39049530029297, 7.817258358001709, 66.31167602539062]
STALE_RECORD = {"action": 5, "id": 10, "group": 6, "variant": 0, "volume_q16": 0, "aux": 0}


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


class RacerSoundWheelRound666Tests(unittest.TestCase):
    def test_yaml_declares_sound_queue_and_wheel_latch(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        fields = {f["name"]: f for f in syms["layouts"]["Racer"]["fields"]}
        self.assertEqual(int(str(fields["sound_event_count"]["offset"]), 0), 0x83C)
        self.assertEqual(fields["sound_event_count"]["type"], "u32")
        self.assertEqual(int(str(fields["wheel_particle_state"]["offset"]), 0), 0x9CC)
        self.assertEqual(fields["wheel_particle_state"]["type"], "u8x4")
        for i in range(4):
            f = fields[f"wheel_particle_point_{i}"]
            self.assertEqual(int(str(f["offset"]), 0), 0x9D0 + 12 * i)
            self.assertEqual(f["type"], "f32x3")
            self.assertEqual(f["confidence"], "inferred")
            self.assertIn("sub_539A70", f["evidence"])
            self.assertIn("wheel_query_", f["evidence"])
        self.assertIn("sub_448540", fields["sound_event_count"]["evidence"])
        self.assertIn("sub_427810", fields["sound_event_count"]["evidence"])
        for i in range(8):
            for j, key in enumerate(REC_KEYS):
                f = fields[f"sound_event_{i}_{key}"]
                self.assertEqual(int(str(f["offset"]), 0), 0x840 + 24 * i + 4 * j)
                self.assertEqual(f["type"], "u32" if key == "action" else "i32")
                self.assertEqual(f["confidence"], "inferred")
        self.assertIn("sub_448540", fields["sound_event_0_action"]["evidence"])
        self.assertIn("sub_42CB70", fields["sound_event_0_id"]["evidence"])
        self.assertIn("sub_42CA90", fields["sound_event_0_group"]["evidence"])
        self.assertIn("sub_42C5E0", fields["sound_event_0_volume_q16"]["evidence"])
        self.assertIn("racer+0x390", fields["wheel_particle_point_2"]["evidence"])
        self.assertIn("racer+0x9E8+12*wheel", fields["wheel_particle_point_2"]["evidence"])
        self.assertIn("racer+0x3E0", fields["wheel_particle_point_3"]["evidence"])
        self.assertIn("racer+0x9F4+12*wheel", fields["wheel_particle_point_3"]["evidence"])

    def test_golden_preserves_stale_event_record_and_latched_points(self):
        pair = json.loads(GOLDEN.read_text(encoding="utf-8"))["instances"]["racers"]
        g = json.loads(GSTATE.read_text(encoding="utf-8"))["instances"]["racers"]
        self.assertEqual(len(pair), 8)
        self.assertEqual(len(g), 8)
        for r in pair + g:
            self.assertEqual(r["sound_event_count"], 0)
            self.assertEqual(r["wheel_particle_state"], [0, 0, 0, 0])
        for key, value in STALE_RECORD.items():
            self.assertEqual(pair[0][f"sound_event_0_{key}"], value)
        # count is 0 while the cleared-slot payload survives; all other slots are 0.
        for r in pair[1:]:
            for i in range(8):
                for key in REC_KEYS:
                    self.assertEqual(r[f"sound_event_{i}_{key}"], 0)
        for i in range(8):
            for key in REC_KEYS:
                if i == 0:
                    self.assertEqual(g[0][f"sound_event_0_{key}"], 0)
                self.assertEqual(pair[1].get(f"sound_event_{i}_{key}"), 0)
        self.assertEqual(pair[0]["wheel_particle_point_2"], WHEEL_POINT_2)
        self.assertEqual(pair[0]["wheel_particle_point_3"], WHEEL_POINT_3)
        self.assertEqual(pair[0]["wheel_particle_point_0"], [0.0, 0.0, 0.0])
        self.assertEqual(pair[0]["wheel_particle_point_1"], [0.0, 0.0, 0.0])
        for r in pair[1:] + g:
            for i in range(4):
                self.assertEqual(r[f"wheel_particle_point_{i}"], [0.0, 0.0, 0.0])

    def test_gap_shape_and_counts_after_round666(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        layout = syms["layouts"]["Racer"]
        covered, gaps = coverage(layout)
        self.assertEqual(len(layout["fields"]), 519)
        self.assertEqual(covered, 2666)
        self.assertNotIn((0x82C, 0x830), gaps)
        self.assertNotIn((0x900, 0x9BC), gaps)
        self.assertNotIn((0xA07, 0xA08), gaps)
        self.assertNotIn((0xA98, 0xAC4), gaps)
        self.assertEqual(len(gaps), 11)
        for gap in gaps:
            self.assertFalse(gap[0] <= 0x83C < gap[1])
            self.assertFalse(gap[0] <= 0x9D0 < gap[1])
            self.assertFalse(gap[0] <= 0x9CC < gap[1])
        total_covered = 0
        total_fields = 0
        total_gaps = 0
        total_unknown = 0
        for lay in syms["layouts"].values():
            cov, gs = coverage(lay)
            total_covered += cov
            total_fields += len(lay["fields"])
            total_gaps += len(gs)
            total_unknown += int(lay["stride"]) - cov
        self.assertEqual(total_fields, 658)
        self.assertEqual(total_covered, 3374)
        self.assertEqual(total_unknown, 134)
        self.assertEqual(total_gaps, 18)


if __name__ == "__main__":
    unittest.main()
