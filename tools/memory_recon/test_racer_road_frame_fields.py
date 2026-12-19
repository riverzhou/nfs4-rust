#!/usr/bin/env python3
"""Round 333 regression tests for the Racer road-frame cache fields."""
from __future__ import annotations

import json
import math
import struct
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
GOLDEN = ROOT / "docs/data/pairfinal_state.json"
YAML = ROOT / "docs/memory_symbols.yaml"
VROAD = ROOT / "build/recon/extracted/pairfinal_phase1/vroad/vroad.bin"

EXPECTED = {
    "road_frame_right": (0xA4, [-0.5862345099449158, 3.725290298461914e-07, -0.8100292682647705]),
    "road_frame_normal": (0xB0, [0.1021728515625, 0.991973876953125, -0.073944091796875]),
    "road_frame_forward": (0xBC, [0.8035888671875, -0.12615966796875, -0.581573486328125]),
    "road_frame_origin": (0xC8, [-80.54527282714844, 7.385642051696777, 61.689449310302734]),
}
HEADINGS = [358, 359, 359, 359, 361, 362, 364, 363]


class RacerRoadFrameTests(unittest.TestCase):
    def test_yaml_declares_road_frame_fields(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        fields = {f["name"]: f for f in syms["layouts"]["Racer"]["fields"]}
        for name, (off, _sample) in EXPECTED.items():
            f = fields[name]
            self.assertEqual(f["offset"], off)
            self.assertEqual(f["type"], "f32x3")
            self.assertEqual(f["confidence"], "verified")
            self.assertIn("sub_4F4590", f["evidence"])
            self.assertIn("sub_4F4130", f["evidence"])
        h = fields["road_heading_q10"]
        self.assertEqual(h["offset"], 0xD4)
        self.assertEqual(h["type"], "i32")
        self.assertEqual(h["confidence"], "verified")
        self.assertIn("sub_4F3C90", h["evidence"])

    def test_golden_road_frame_values_and_headings(self):
        state = json.loads(GOLDEN.read_text(encoding="utf-8"))
        racers = state["instances"]["racers"]
        self.assertEqual(len(racers), 8)
        r0 = racers[0]
        for name, (_off, want) in EXPECTED.items():
            for got, exp in zip(r0[name], want):
                self.assertAlmostEqual(got, exp, places=6, msg=name)
        for r in racers:
            for name in EXPECTED:
                self.assertEqual(len(r[name]), 3)
        self.assertEqual([r["road_heading_q10"] for r in racers], HEADINGS)

    @unittest.skipUnless(VROAD.is_file(), "vroad.bin artifact not present")
    def test_heading_q10_matches_vroad_atan2_scaled_1024(self):
        state = json.loads(GOLDEN.read_text(encoding="utf-8"))
        raw = VROAD.read_bytes()
        self.assertEqual(len(raw), 1087 * 84)
        for r in state["instances"]["racers"]:
            node = r["road_node"]
            nxt = (node + 1) % 1087
            cur = struct.unpack_from("<3f", raw, node * 84)
            nxt_ref = struct.unpack_from("<3f", raw, nxt * 84)
            dx = nxt_ref[0] - cur[0]
            dz = nxt_ref[2] - cur[2]
            want = round(math.atan2(dx, dz) / (2 * math.pi) * 1024)
            self.assertEqual(r["road_heading_q10"], want, (node, dx, dz))


if __name__ == "__main__":
    unittest.main()
