#!/usr/bin/env python3
"""Round 332 regression tests for Racer velocity/angular/acceleration vectors."""
from __future__ import annotations

import json
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
GOLDEN = ROOT / "docs/data/pairfinal_state.json"
YAML = ROOT / "docs/memory_symbols.yaml"

EXPECTED = {
    "velocity": (0x14, [0.12647703289985657, -0.019856296479701996, -0.09153398871421814]),
    "angular_velocity": (0x58, [-1.372191422988056e-11, -7.312813549154029e-11, 9.930762809307048e-12]),
    "acceleration": (0x2D0, [-1.7046428979483608e-07, 2.821239464267933e-09, -1.9769295533933473e-07]),
    "angular_acceleration": (0x2DC, [-4.5197362519289186e-10, -4.388112984088366e-09, 3.2710037456418206e-10]),
}
EVIDENCE_MARKERS = {
    "velocity": "sub_4F6850",
    "angular_velocity": "sub_4F6EF0",
    "acceleration": "sub_4F68B0",
    "angular_acceleration": "sub_40E0A0",
}


class RacerMotionFieldTests(unittest.TestCase):
    def test_yaml_declares_four_f32x3_fields(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        fields = {f["name"]: f for f in syms["layouts"]["Racer"]["fields"]}
        for name, (off, _sample) in EXPECTED.items():
            f = fields[name]
            self.assertEqual(f["offset"], off)
            self.assertEqual(f["type"], "f32x3")
            self.assertEqual(f["confidence"], "verified")
            self.assertIn(EVIDENCE_MARKERS[name], f["evidence"])

    def test_golden_vectors_match_dump_values(self):
        state = json.loads(GOLDEN.read_text(encoding="utf-8"))
        racers = state["instances"]["racers"]
        self.assertEqual(len(racers), 8)
        for r in racers:
            for name in EXPECTED:
                self.assertIsInstance(r[name], list)
                self.assertEqual(len(r[name]), 3, name)
        r0 = racers[0]
        for name, (_off, want) in EXPECTED.items():
            for got, exp in zip(r0[name], want):
                self.assertAlmostEqual(got, exp, places=12, msg=name)
        # there are real nonzero motion vectors in this snapshot (not all zero-init)
        self.assertTrue(any(any(abs(v) > 1e-6 for v in r["velocity"]) for r in racers))
        self.assertTrue(any(any(abs(v) > 1e-6 for v in r["acceleration"]) for r in racers))


if __name__ == "__main__":
    unittest.main()
