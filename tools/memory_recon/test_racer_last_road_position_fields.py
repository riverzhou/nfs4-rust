#!/usr/bin/env python3
"""Round 335 regression tests for the Racer last_road_position snapshot."""
from __future__ import annotations

import json
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
GOLDEN = ROOT / "docs/data/pairfinal_state.json"
GSTATE = ROOT / "docs/data/gstate_frame1435_state.json"
YAML = ROOT / "docs/memory_symbols.yaml"
PAIRFINAL_R0 = [-80.79106903076172, 8.288383483886719, 64.95211791992188]


class RacerLastRoadPositionTests(unittest.TestCase):
    def test_yaml_declares_last_road_position(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        f = next(f for f in syms["layouts"]["Racer"]["fields"] if f["name"] == "last_road_position")
        self.assertEqual(f["offset"], 0xE4)
        self.assertEqual(f["type"], "f32x3")
        self.assertEqual(f["confidence"], "verified")
        self.assertIn("sub_4F3BF0", f["evidence"])
        self.assertIn("sub_4F3E40", f["evidence"])

    def test_pairfinal_snapshot_values_and_moving_lag(self):
        racers = json.loads(GOLDEN.read_text(encoding="utf-8"))["instances"]["racers"]
        self.assertEqual(len(racers), 8)
        r0 = racers[0]
        for got, want in zip(r0["last_road_position"], PAIRFINAL_R0):
            self.assertAlmostEqual(got, want, places=9)
        for r in racers:
            self.assertEqual(len(r["last_road_position"]), 3)
            # pairfinal cars are moving: snapshot differs slightly from live position
            self.assertGreater(abs(r["last_road_position"][0] - r["position"][0]), 1e-6)

    def test_gstate_static_snapshot_equals_position(self):
        racers = json.loads(GSTATE.read_text(encoding="utf-8"))["instances"]["racers"]
        self.assertEqual(len(racers), 8)
        for r in racers:
            for a, b in zip(r["last_road_position"], r["position"]):
                self.assertAlmostEqual(a, b, places=9)


if __name__ == "__main__":
    unittest.main()
