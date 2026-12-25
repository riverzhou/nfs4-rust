#!/usr/bin/env python3
"""Round 674 (s1-localacc) regression tests: Racer handling-frame local
acceleration 0x428..0x434 (3 x f32, inferred)."""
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

NAMES = [
    "local_acceleration_right",
    "local_acceleration_up",
    "local_acceleration_forward",
]
OFFSETS = [0x428, 0x42C, 0x430]
PAIR_TRIPLES = [
    [2.6009274733951315e-07, 0.0, -2.2367265373191003e-08],
    [-1.0860414505004883, 0.0, 9.063111305236816],
    [0.040550392121076584, 0.0, 7.980014801025391],
    [-0.8835095167160034, 0.0, 7.57534122467041],
    [0.11828870326280594, 0.0, 9.683767318725586],
    [-0.646669328212738, 0.0, 7.3304972648620605],
    [0.05481968820095062, 0.0, 7.547067165374756],
    [-0.21145235002040863, 0.0, 7.681387424468994],
]
GSTATE_TRIPLES = [[0.0, 0.0, 0.0] for _ in range(8)]
SIZES = {
    "u8": 1, "i8": 1, "u16": 2, "i16": 2, "u32": 4, "i32": 4, "f32": 4,
    "ptr32": 4, "f32x2": 8, "f32x3": 12, "f32x4": 16, "f32x7": 28, "f32x9": 36,
    "u8x4": 4, "u8x32": 32, "ascii12": 12, "ascii16": 16, "ptr32x8": 32,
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


class RacerRound674LocalAccelerationTests(unittest.TestCase):
    def test_yaml_declares_three_local_acceleration_fields(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        fields = syms["layouts"]["Racer"]["fields"]
        by_name = {f["name"]: f for f in fields}
        self.assertEqual(len(fields), len(by_name))
        for name, off in zip(NAMES, OFFSETS):
            f = by_name[name]
            self.assertEqual(int(str(f["offset"]), 0), off, name)
            self.assertEqual(f["type"], "f32", name)
            self.assertEqual(f["confidence"], "inferred", name)
            self.assertEqual(f["phase"], "race", name)
            ev = f["evidence"]
            for token in ("sub_40E0A0", "sub_501860", "0x2d0", "32/96", "0x428"):
                self.assertIn(token, ev, name)
        # the 12 bytes exactly precede local_velocity_right (0x434)
        self.assertEqual(4 * len(NAMES), 12)
        self.assertEqual(by_name["local_velocity_right"]["offset"], 0x434)

    def test_golden_values_bitwise(self):
        for path, triples in ((PAIR, PAIR_TRIPLES), (GSTATE, GSTATE_TRIPLES)):
            racers = json.loads(path.read_text(encoding="utf-8"))["instances"]["racers"]
            self.assertEqual(len(racers), 8)
            for racer, triple in zip(racers, triples):
                for name, want in zip(NAMES, triple):
                    self.assertIn(name, racer, name)
                    self.assertEqual(
                        struct.pack("<f", racer[name]),
                        struct.pack("<f", want),
                        f"{path.name} {name}",
                    )

    def test_gap_shape_and_counts_after_localacc(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        layout = syms["layouts"]["Racer"]
        covered, gaps = coverage(layout)
        self.assertEqual(len(layout["fields"]), 552)
        self.assertEqual(covered, 2772)
        self.assertEqual(int(layout["stride"]) - covered, 0)
        self.assertEqual(len(gaps), 0)
        self.assertEqual(max((b - a for a, b in gaps), default=0), 0)
        self.assertNotIn((0x428, 0x434), gaps)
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
