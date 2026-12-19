#!/usr/bin/env python3
"""Round 346 regression test for Racer driving_direction_flag (0x554)."""
from __future__ import annotations

import json
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
GOLDEN = ROOT / "docs/data/pairfinal_state.json"
YAML = ROOT / "docs/memory_symbols.yaml"


class RacerDrivingDirectionTests(unittest.TestCase):
    def test_yaml_declares_driving_direction_flag(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        f = next(f for f in syms["layouts"]["Racer"]["fields"] if f["name"] == "driving_direction_flag")
        self.assertEqual((f["offset"], f["type"], f["confidence"]), (0x554, "u32", "inferred"))
        self.assertIn("sub_44E150", f["evidence"])
        self.assertIn("sub_5470C0", f["evidence"])
        self.assertIn("sub_401810", f["evidence"])

    def test_golden_flags_zero(self):
        racers = json.loads(GOLDEN.read_text(encoding="utf-8"))["instances"]["racers"]
        self.assertEqual(len(racers), 8)
        for r in racers:
            self.assertEqual(r["driving_direction_flag"], 0)


if __name__ == "__main__":
    unittest.main()
