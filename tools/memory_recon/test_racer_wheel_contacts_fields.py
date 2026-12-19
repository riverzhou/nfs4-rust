#!/usr/bin/env python3
"""Round 339 regression tests for Racer wheel contact positions and road query word flags."""
from __future__ import annotations

import json
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
GOLDEN = ROOT / "docs/data/pairfinal_state.json"
YAML = ROOT / "docs/memory_symbols.yaml"

WHEELS = {
    "wheel_contact_position_0": (0x16C, [-78.47293853759766, 7.382443428039551, 64.50885009765625]),
    "wheel_contact_position_1": (0x178, [-79.64551544189453, 7.382444381713867, 62.888641357421875]),
    "wheel_contact_position_2": (0x184, [-82.06517791748047, 7.946236610412598, 67.10862731933594]),
    "wheel_contact_position_3": (0x190, [-83.23775482177734, 7.946237564086914, 65.48841857910156]),
}
FLAGS = {
    "road_node_changed_flag": 0x140,
    "road_polygon_changed_flag": 0x142,
}


class RacerWheelContactTests(unittest.TestCase):
    def test_yaml_declares_wheel_contacts_and_flags(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        fields = {f["name"]: f for f in syms["layouts"]["Racer"]["fields"]}
        for name, (off, _want) in WHEELS.items():
            f = fields[name]
            self.assertEqual((f["offset"], f["type"], f["confidence"]), (off, "f32x3", "inferred"))
            self.assertIn("sub_4F4D90", f["evidence"])
            if name == "wheel_contact_position_0":
                self.assertIn("sub_4F63D0", f["evidence"])
        for name, off in FLAGS.items():
            f = fields[name]
            self.assertEqual((f["offset"], f["type"], f["confidence"]), (off, "u16", "verified"))
            self.assertIn("sub_439FE0", f["evidence"])

    def test_golden_wheel_values_and_word_flags(self):
        racers = json.loads(GOLDEN.read_text(encoding="utf-8"))["instances"]["racers"]
        self.assertEqual(len(racers), 8)
        r0 = racers[0]
        for name, (_off, want) in WHEELS.items():
            for got, exp in zip(r0[name], want):
                self.assertAlmostEqual(got, exp, places=6, msg=name)
        for r in racers:
            for name in WHEELS:
                self.assertEqual(len(r[name]), 3)
            self.assertEqual(len({tuple(r[name]) for name in WHEELS}), 4)
            for name in FLAGS:
                self.assertEqual(r[name], 0)


if __name__ == "__main__":
    unittest.main()
