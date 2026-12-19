#!/usr/bin/env python3
"""Round 341 regression tests for Racer per-wheel force/grip scale arrays (0x518..0x538)."""
from __future__ import annotations

import json
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
GOLDEN = ROOT / "docs/data/pairfinal_state.json"
YAML = ROOT / "docs/memory_symbols.yaml"

FORCE = [0x518, 0x51C, 0x520, 0x524]
GRIP = [0x528, 0x52C, 0x530, 0x534]


class RacerWheelScaleTests(unittest.TestCase):
    def test_yaml_declares_inferred_scale_arrays(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        fields = {f["name"]: f for f in syms["layouts"]["Racer"]["fields"]}
        for i, off in enumerate(FORCE):
            f = fields[f"wheel_force_scale_{i}"]
            self.assertEqual((f["offset"], f["type"], f["confidence"]), (off, "f32", "inferred"))
            self.assertIn("sub_4FF6B0", f["evidence"])
            self.assertIn("sub_501860", f["evidence"])
        for i, off in enumerate(GRIP):
            f = fields[f"wheel_grip_scale_{i}"]
            self.assertEqual((f["offset"], f["type"], f["confidence"]), (off, "f32", "inferred"))
            self.assertIn("sub_4FF6B0", f["evidence"])
            self.assertIn("sub_501860", f["evidence"])

    def test_golden_values_player_only_nonzero_and_equal_per_wheel(self):
        racers = json.loads(GOLDEN.read_text(encoding="utf-8"))["instances"]["racers"]
        self.assertEqual(len(racers), 8)
        r0 = racers[0]
        for i in range(4):
            self.assertAlmostEqual(r0[f"wheel_force_scale_{i}"], 1.0022499561309814, places=9)
            self.assertAlmostEqual(r0[f"wheel_grip_scale_{i}"], 1.2399673461914062, places=9)
        for r in racers[1:]:
            for i in range(4):
                self.assertEqual(r[f"wheel_force_scale_{i}"], 0.0)
                self.assertEqual(r[f"wheel_grip_scale_{i}"], 0.0)


if __name__ == "__main__":
    unittest.main()
