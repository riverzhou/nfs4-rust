#!/usr/bin/env python3
"""Round 354 regression tests for Racer handling-frame local linear/angular velocity."""
from __future__ import annotations

import json
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
GOLDEN = ROOT / "docs/data/pairfinal_state.json"
YAML = ROOT / "docs/memory_symbols.yaml"
NAMES = [
    "local_velocity_right",
    "local_velocity_up",
    "local_velocity_forward",
    "local_angular_velocity_right",
    "local_angular_velocity_up",
    "local_angular_velocity_forward",
]
WANT = [
    0.4187500476837158,
    0.0006622970104217529,
    5.730618476867676,
    2.5333457642773283e-07,
    -0.05956196039915085,
    0.006936023943126202,
]


class RacerLocalVelocityTests(unittest.TestCase):
    def test_yaml_declares_local_velocity_fields(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        fields = {f["name"]: f for f in syms["layouts"]["Racer"]["fields"]}
        for name, off in zip(NAMES, [0x434, 0x438, 0x43C, 0x440, 0x444, 0x448]):
            f = fields[name]
            self.assertEqual((f["offset"], f["type"], f["confidence"]), (off, "f32", "verified"))
            self.assertIn("sub_40E340", f["evidence"])

    def test_golden_values_racer1(self):
        racers = json.loads(GOLDEN.read_text(encoding="utf-8"))["instances"]["racers"]
        self.assertEqual(len(racers), 8)
        r = racers[1]
        for name, w in zip(NAMES, WANT):
            self.assertAlmostEqual(r[name], w, places=8)
        self.assertEqual(racers[0]["local_velocity_right"], 0.0)


if __name__ == "__main__":
    unittest.main()
