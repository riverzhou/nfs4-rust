#!/usr/bin/env python3
"""Round 336 regression tests for Racer rigid-body fields (mass/inertia/extents)."""
from __future__ import annotations

import json
import math
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
GOLDEN = ROOT / "docs/data/pairfinal_state.json"
YAML = ROOT / "docs/memory_symbols.yaml"

EXPECTED_FLOATS = {
    "mass": (0x20, 1625.0),
    "inverse_mass": (0x24, 0.0006153846043162048),
    "inertia_xx": (0x64, 2920.115234375),
    "inertia_yy": (0x68, 3247.411865234375),
    "inertia_zz": (0x6C, 756.0360107421875),
    "inverse_inertia_xx": (0x70, 0.00034245222923345864),
    "inverse_inertia_yy": (0x74, 0.00030793753103353083),
    "inverse_inertia_zz": (0x78, 0.001322688302025199),
    "body_extent_x": (0x90, 0.9999999403953552),
    "body_extent_y": (0x94, 0.6290941834449768),
    "body_extent_z": (0x98, 2.234999895095825),
    "bounding_radius": (0x9C, 2.5280394554138184),
}


class RacerRigidBodyTests(unittest.TestCase):
    def test_yaml_declares_rigid_body_fields(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        fields = {f["name"]: f for f in syms["layouts"]["Racer"]["fields"]}
        for name, (off, _want) in EXPECTED_FLOATS.items():
            f = fields[name]
            self.assertEqual(f["offset"], off)
            self.assertEqual(f["type"], "f32")
            self.assertEqual(f["confidence"], "verified")
            self.assertIn("sub_4F4A20", f["evidence"])
        f = fields["body_shape_type"]
        self.assertEqual(f["offset"], 0xA0)
        self.assertEqual(f["type"], "u32")
        self.assertEqual(f["confidence"], "verified")
        self.assertIn("sub_4F4A20", f["evidence"])
        self.assertIn("sub_45DC20", f["evidence"])

    def test_golden_values_and_rigid_body_invariants(self):
        racers = json.loads(GOLDEN.read_text(encoding="utf-8"))["instances"]["racers"]
        self.assertEqual(len(racers), 8)
        r0 = racers[0]
        for name, (_off, want) in EXPECTED_FLOATS.items():
            self.assertAlmostEqual(r0[name], want, places=6, msg=name)
        for r in racers:
            self.assertEqual(r["body_shape_type"], 1)
            self.assertAlmostEqual(r["mass"] * r["inverse_mass"], 1.0, places=5)
            for axis in ("xx", "yy", "zz"):
                self.assertAlmostEqual(
                    r[f"inertia_{axis}"] * r[f"inverse_inertia_{axis}"], 1.0, places=5
                )
            radius = math.sqrt(
                r["body_extent_x"] ** 2 + r["body_extent_y"] ** 2 + r["body_extent_z"] ** 2
            )
            self.assertAlmostEqual(r["bounding_radius"], radius, places=5)
        # Different car types have different mass/inertia values across the 8 racers.
        self.assertGreater(len({r["mass"] for r in racers}), 1)
        self.assertGreater(len({r["inertia_xx"] for r in racers}), 1)


if __name__ == "__main__":
    unittest.main()
