#!/usr/bin/env python3
"""Round 334 regression tests for the Racer handling-frame fields (0x148..0x16C)."""
from __future__ import annotations

import json
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
GOLDEN = ROOT / "docs/data/pairfinal_state.json"
YAML = ROOT / "docs/memory_symbols.yaml"

EXPECTED = {
    "handling_frame_right": (0x148, [-0.586287796497345, 3.762695257591986e-07, -0.8101028800010681]),
    "handling_frame_up": (0x154, [0.1021728515625, 0.991973876953125, -0.073944091796875]),
    "handling_frame_forward": (0x160, [0.8036333322525024, -0.12612813711166382, -0.5816057324409485]),
}


class RacerHandlingFrameTests(unittest.TestCase):
    def test_yaml_declares_handling_frame_fields(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        fields = {f["name"]: f for f in syms["layouts"]["Racer"]["fields"]}
        for name, (off, _want) in EXPECTED.items():
            f = fields[name]
            self.assertEqual(f["offset"], off)
            self.assertEqual(f["type"], "f32x3")
            self.assertEqual(f["confidence"], "verified")
            self.assertIn("sub_4F4C00", f["evidence"])
            self.assertIn("sub_501860", f["evidence"])

    def test_golden_handling_frame_values(self):
        state = json.loads(GOLDEN.read_text(encoding="utf-8"))
        racers = state["instances"]["racers"]
        self.assertEqual(len(racers), 8)
        r0 = racers[0]
        for name, (_off, want) in EXPECTED.items():
            for got, exp in zip(r0[name], want):
                self.assertAlmostEqual(got, exp, places=9, msg=name)
        for r in racers:
            for name in EXPECTED:
                self.assertEqual(len(r[name]), 3)
                self.assertTrue(all(isinstance(v, float) for v in r[name]))


if __name__ == "__main__":
    unittest.main()
