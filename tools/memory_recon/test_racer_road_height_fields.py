#!/usr/bin/env python3
"""Round 340 regression tests for Racer road_height, road_clearance and planar_speed."""
from __future__ import annotations

import json
import math
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
GOLDEN = ROOT / "docs/data/pairfinal_state.json"
YAML = ROOT / "docs/memory_symbols.yaml"


class RacerRoadHeightClearanceTests(unittest.TestCase):
    def test_yaml_declares_fields(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        fields = {f["name"]: f for f in syms["layouts"]["Racer"]["fields"]}
        self.assertEqual((fields["road_height"]["offset"], fields["road_height"]["type"]), (0xD8, "f32"))
        self.assertEqual((fields["road_clearance"]["offset"], fields["road_clearance"]["type"]), (0xDC, "f32"))
        self.assertEqual((fields["planar_speed"]["offset"], fields["planar_speed"]["type"]), (0x19C, "f32"))
        for name in ("road_height", "road_clearance", "planar_speed"):
            self.assertEqual(fields[name]["confidence"], "verified")
            self.assertIn("sub_4F64E0", fields[name]["evidence"])

    def test_golden_values_and_planar_speed_formula(self):
        racers = json.loads(GOLDEN.read_text(encoding="utf-8"))["instances"]["racers"]
        self.assertEqual(len(racers), 8)
        self.assertAlmostEqual(racers[0]["road_height"], 7.664313793182373, places=9)
        self.assertEqual(racers[0]["road_clearance"], 0.0)
        self.assertAlmostEqual(racers[7]["road_clearance"], 0.0003203153610229492, places=12)
        self.assertAlmostEqual(racers[0]["planar_speed"], 0.1568068116903305, places=9)
        self.assertAlmostEqual(racers[1]["planar_speed"], 5.673623561859131, places=6)
        for r in racers:
            want = math.sqrt(r["velocity"][0] ** 2 + r["velocity"][2] ** 2)
            # planar_speed is computed before the last velocity update in this snapshot.
            self.assertLessEqual(abs(r["planar_speed"] - want), max(want, 0.01) * 0.15)
            self.assertGreaterEqual(r["road_clearance"], 0.0)
        # pairfinal road height values follow the descending grid (7.66..-0.0313)
        self.assertGreater(racers[0]["road_height"], racers[7]["road_height"])


if __name__ == "__main__":
    unittest.main()
