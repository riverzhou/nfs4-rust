#!/usr/bin/env python3
"""Round 345 regression test for Racer support_radius (0x214)."""
from __future__ import annotations

import json
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
GOLDEN = ROOT / "docs/data/pairfinal_state.json"
YAML = ROOT / "docs/memory_symbols.yaml"
WANT = [
    0.9998183846473694,
    1.3071153163909912,
    1.0578722953796387,
    1.3145978450775146,
    1.0304927825927734,
    1.1821985244750977,
    1.0516291856765747,
    1.263030767440796,
]


class RacerSupportRadiusTests(unittest.TestCase):
    def test_yaml_declares_support_radius(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        f = next(f for f in syms["layouts"]["Racer"]["fields"] if f["name"] == "support_radius")
        self.assertEqual((f["offset"], f["type"], f["confidence"]), (0x214, "f32", "inferred"))
        self.assertIn("sub_44E150", f["evidence"])
        self.assertIn("sub_44DFD0", f["evidence"])

    def test_golden_values(self):
        racers = json.loads(GOLDEN.read_text(encoding="utf-8"))["instances"]["racers"]
        self.assertEqual(len(racers), 8)
        for r, w in zip(racers, WANT):
            self.assertAlmostEqual(r["support_radius"], w, places=7)


if __name__ == "__main__":
    unittest.main()
