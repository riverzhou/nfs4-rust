#!/usr/bin/env python3
"""Round 348 regression test for Racer heading_q10 (0x208)."""
from __future__ import annotations

import json
import math
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
GOLDEN = ROOT / "docs/data/pairfinal_state.json"
YAML = ROOT / "docs/memory_symbols.yaml"


class RacerHeadingQ10Tests(unittest.TestCase):
    def test_yaml_declares_heading(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        f = next(f for f in syms["layouts"]["Racer"]["fields"] if f["name"] == "heading_q10")
        self.assertEqual((f["offset"], f["type"], f["confidence"]), (0x208, "i32", "verified"))
        self.assertIn("sub_44E150", f["evidence"])
        self.assertIn("sub_547250", f["evidence"])
        self.assertIn("sub_401CD0", f["evidence"])

    def test_golden_values_and_atan2_relation(self):
        racers = json.loads(GOLDEN.read_text(encoding="utf-8"))["instances"]["racers"]
        self.assertEqual(len(racers), 8)
        self.assertEqual(racers[0]["heading_q10"], 358)
        self.assertEqual(racers[1]["heading_q10"], 336)
        for r in racers:
            fx, fz = r["handling_frame_forward"][0], r["handling_frame_forward"][2]
            pred = int(math.atan2(fx, fz) / (2 * math.pi) * 1024)
            # heading is written before the final frame update of the tick.
            self.assertLessEqual(abs(r["heading_q10"] - pred), 4)


if __name__ == "__main__":
    unittest.main()
