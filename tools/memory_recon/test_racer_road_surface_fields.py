#!/usr/bin/env python3
"""Round 344 regression tests for Racer road_surface_raw / road_surface_code."""
from __future__ import annotations

import json
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
GOLDEN = ROOT / "docs/data/pairfinal_state.json"
YAML = ROOT / "docs/memory_symbols.yaml"


class RacerRoadSurfaceTests(unittest.TestCase):
    def test_yaml_declares_surface_fields(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        fields = {f["name"]: f for f in syms["layouts"]["Racer"]["fields"]}
        raw = fields["road_surface_raw"]
        code = fields["road_surface_code"]
        self.assertEqual((raw["offset"], raw["type"], raw["confidence"]), (0x1D4, "u32", "verified"))
        self.assertEqual((code["offset"], code["type"], code["confidence"]), (0x1D8, "u32", "verified"))
        self.assertIn("sub_4F4310", raw["evidence"])
        self.assertIn("sub_4F4310", code["evidence"])
        self.assertIn("sub_4FF6B0", code["evidence"])

    def test_golden_surface_values_and_mask_relation(self):
        racers = json.loads(GOLDEN.read_text(encoding="utf-8"))["instances"]["racers"]
        self.assertEqual(len(racers), 8)
        for r in racers:
            self.assertEqual(r["road_surface_raw"], 1)
            self.assertEqual(r["road_surface_code"], 1)
            self.assertEqual(r["road_surface_code"], r["road_surface_raw"] & 0x1F)


if __name__ == "__main__":
    unittest.main()
