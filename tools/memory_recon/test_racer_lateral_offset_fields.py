#!/usr/bin/env python3
"""Round 342 regression test for Racer lateral_offset (0x818)."""
from __future__ import annotations

import json
import struct
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
GOLDEN = ROOT / "docs/data/pairfinal_state.json"
YAML = ROOT / "docs/memory_symbols.yaml"
VROAD = ROOT / "build/recon/extracted/pairfinal_phase1/vroad/vroad.bin"


class RacerLateralOffsetTests(unittest.TestCase):
    def test_yaml_declares_lateral_offset(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        f = next(f for f in syms["layouts"]["Racer"]["fields"] if f["name"] == "lateral_offset")
        self.assertEqual((f["offset"], f["type"], f["confidence"]), (0x818, "f32", "verified"))
        self.assertIn("sub_44E150", f["evidence"])
        self.assertIn("sub_4F67D0", f["evidence"])

    def test_golden_values_and_alternating_signs(self):
        racers = json.loads(GOLDEN.read_text(encoding="utf-8"))["instances"]["racers"]
        self.assertEqual(len(racers), 8)
        self.assertAlmostEqual(racers[0]["lateral_offset"], -2.498734712600708, places=9)
        self.assertAlmostEqual(racers[1]["lateral_offset"], 2.4314799308776855, places=9)
        for i, r in enumerate(racers):
            self.assertEqual(r["lateral_offset"] < 0, i % 2 == 0)

    @unittest.skipUnless(VROAD.is_file(), "vroad.bin not present")
    def test_matches_dot_position_ref_with_road_frame_right_approximately(self):
        racers = json.loads(GOLDEN.read_text(encoding="utf-8"))["instances"]["racers"]
        vroad = VROAD.read_bytes()
        for r in racers:
            ref = struct.unpack_from("<3f", vroad, r["road_node"] * 84)
            right = r["road_frame_right"]
            pos = r["position"]
            dot = sum((pos[k] - ref[k]) * right[k] for k in range(3))
            # snapshot was written before the last position update; small lag allowed
            self.assertLess(abs(r["lateral_offset"] - dot), 0.02)


if __name__ == "__main__":
    unittest.main()
