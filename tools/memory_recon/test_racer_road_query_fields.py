#!/usr/bin/env python3
"""Round 338 regression tests for Racer QueryRoad result cache fields at 0xFC..0x144."""
from __future__ import annotations

import json
import math
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
GOLDEN = ROOT / "docs/data/pairfinal_state.json"
YAML = ROOT / "docs/memory_symbols.yaml"

F32 = {
    "road_query_point": (0x100, [-80.8839340209961, 8.173211097717285, 65.01934814453125]),
    "road_hit_normal": (0x11C, [0.1021728515625, 0.991973876953125, -0.073944091796875]),
    "road_hit_forward": (0x128, [0.8035888671875, -0.12615966796875, -0.581573486328125]),
}
PTRS = {
    "road_hit_vertex_0_ptr": (0x10C, 0x05DA7A85),
    "road_hit_vertex_1_ptr": (0x110, 0x05DA7ACD),
    "road_hit_vertex_2_ptr": (0x114, 0x05DA7B2D),
    "road_hit_vertex_3_ptr": (0x118, 0x05DA7B39),
    "road_block_ptr": (0x134, 0x0061173C),
    "road_polygon_indices_ptr": (0x138, 0x05DA9118),
    "road_polygon_ptr": (0x13C, 0x05DA8885),
}


class RacerRoadQueryTests(unittest.TestCase):
    def test_yaml_declares_query_cache_fields(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        fields = {f["name"]: f for f in syms["layouts"]["Racer"]["fields"]}
        for name, (off, _want) in F32.items():
            f = fields[name]
            self.assertEqual((f["offset"], f["type"], f["confidence"]), (off, "f32x3", "verified"))
            self.assertIn("sub_439FE0", f["evidence"])
        for name, (off, want) in PTRS.items():
            f = fields[name]
            self.assertEqual((f["offset"], f["type"], f["confidence"]), (off, "ptr32", "verified"))
            self.assertIn("sub_439FE0", f["evidence"])
        self.assertEqual(fields["road_query_block_index"]["offset"], 0xFC)
        self.assertEqual(fields["road_query_block_index"]["type"], "i32")
        self.assertEqual(fields["road_query_fallback_code"]["offset"], 0x144)
        self.assertEqual(fields["road_query_fallback_code"]["type"], "i32")

    def test_golden_query_values_and_pointer_layout(self):
        racers = json.loads(GOLDEN.read_text(encoding="utf-8"))["instances"]["racers"]
        self.assertEqual(len(racers), 8)
        r0 = racers[0]
        self.assertEqual(r0["road_query_block_index"], 133)
        self.assertEqual(r0["road_query_fallback_code"], 0)
        for name, (_off, want) in F32.items():
            for got, exp in zip(r0[name], want):
                self.assertAlmostEqual(got, exp, places=6, msg=name)
        for name, (_off, want) in PTRS.items():
            self.assertEqual(r0[name], want, name)
        for r in racers:
            block = r["road_query_block_index"]
            self.assertEqual(r["road_block_ptr"], 0x005E05B4 + 4 * 378 * block)
            self.assertEqual(r["road_query_fallback_code"], 0)
            for name in ("road_hit_normal", "road_hit_forward"):
                vec = r[name]
                self.assertEqual(len(vec), 3)
                self.assertAlmostEqual(math.sqrt(sum(v * v for v in vec)), 1.0, places=2)
            for i in range(4):
                self.assertGreater(r[f"road_hit_vertex_{i}_ptr"], 0x01000000)


if __name__ == "__main__":
    unittest.main()
