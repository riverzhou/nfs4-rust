#!/usr/bin/env python3
"""Round 337 regression tests for Racer local road normal + orientation timer/accumulator."""
from __future__ import annotations

import json
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
GOLDEN = ROOT / "docs/data/pairfinal_state.json"
YAML = ROOT / "docs/memory_symbols.yaml"
NORMAL0 = [-3.725290298461914e-09, 0.9999191761016846, -3.819912672042847e-05]


class RacerLocalRoadNormalTests(unittest.TestCase):
    def test_yaml_declares_fields(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        fields = {f["name"]: f for f in syms["layouts"]["Racer"]["fields"]}
        n = fields["local_road_normal"]
        self.assertEqual((n["offset"], n["type"], n["confidence"]), (0x7C, "f32x3", "verified"))
        self.assertIn("sub_4F3640", n["evidence"])
        self.assertIn("sub_5470C0", n["evidence"])
        t = fields["orientation_renorm_timer"]
        self.assertEqual((t["offset"], t["type"], t["confidence"]), (0x88, "u8", "verified"))
        self.assertIn("sub_4F6EF0", t["evidence"])
        a = fields["orientation_accumulator"]
        self.assertEqual((a["offset"], a["type"], a["confidence"]), (0x8C, "f32", "verified"))
        self.assertIn("sub_4F6DD0", a["evidence"])

    def test_golden_values_and_dot_product_invariant(self):
        racers = json.loads(GOLDEN.read_text(encoding="utf-8"))["instances"]["racers"]
        self.assertEqual(len(racers), 8)
        for got, want in zip(racers[0]["local_road_normal"], NORMAL0):
            self.assertAlmostEqual(got, want, places=9)
        for r in racers:
            rows = [r["right"], r["up"], r["forward"]]
            normal = r["road_frame_normal"]
            dots = [sum(rows[i][k] * normal[k] for k in range(3)) for i in range(3)]
            for got, want in zip(r["local_road_normal"], dots):
                self.assertAlmostEqual(got, want, places=5)
        self.assertEqual(racers[0]["orientation_renorm_timer"], 0)
        self.assertEqual(racers[0]["orientation_accumulator"], 0.0)
        self.assertEqual(racers[1]["orientation_renorm_timer"], 213)
        self.assertAlmostEqual(racers[1]["orientation_accumulator"], 0.02589079737663269, places=9)
        self.assertEqual(racers[7]["orientation_renorm_timer"], 215)
        self.assertAlmostEqual(racers[7]["orientation_accumulator"], 0.019858742132782936, places=9)


if __name__ == "__main__":
    unittest.main()
