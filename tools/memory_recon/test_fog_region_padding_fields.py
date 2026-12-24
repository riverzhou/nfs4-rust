#!/usr/bin/env python3
"""Round 665 regression tests: FogRegion bytes 3/7/11 are alignment padding.

The proof is static (see docs/memory_symbols.yaml FogRegion and
build/recon/round665/s1_fogpad_REPORT.md): the only code that addresses the
table is sub_4C70A0 (writer) and sub_4CA350 (reader); RGB bytes are read and
written as single bytes and density/node fields are dwords at 0xC..0x20.
No xref targets offset 3, 7 or 11.  These tests pin the YAML/golden side.
"""
from __future__ import annotations

import json
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
GOLDEN = ROOT / "docs/data/pairfinal_state.json"
GSTATE = ROOT / "docs/data/gstate_frame1435_state.json"
YAML = ROOT / "docs/memory_symbols.yaml"

PAD = {
    "start_rgb_pad": (3, "0x7C85FB"),
    "center_rgb_pad": (7, "0x7C85FF"),
    "end_rgb_pad": (11, "0x7C8603"),
}
SIZES = {"u8": 1, "u32": 4}


class FogRegionPaddingRound665Tests(unittest.TestCase):
    def test_yaml_marks_three_padding_bytes(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        layout = syms["layouts"]["FogRegion"]
        self.assertEqual(layout["stride"], 36)
        fields = {f["name"]: f for f in layout["fields"]}
        for name, (offset, va) in PAD.items():
            field = fields[name]
            self.assertEqual(int(str(field["offset"]), 0), offset, name)
            self.assertEqual(field["type"], "u8", name)
            self.assertEqual(field["confidence"], "verified", name)
            self.assertIn("PADDING (static proof", field["evidence"], name)
            self.assertIn(va, field["evidence"], name)
            self.assertIn("sub_4C70A0", field["evidence"], name)
            self.assertIn("sub_4CA350", field["evidence"], name)

        covered = bytearray(36)
        for field in layout["fields"]:
            size = SIZES[field["type"]]
            for pos in range(field["offset"], field["offset"] + size):
                covered[pos] = 1
        self.assertEqual(bytes(covered), b"\x01" * 36)
        self.assertEqual(len(layout["fields"]), 18)

    def test_golden_has_zero_padding(self):
        for path in (GOLDEN, GSTATE):
            data = json.loads(path.read_text(encoding="utf-8"))
            regions = data["instances"]["fog_regions"]
            self.assertEqual(len(regions), 4, path.name)
            for region in regions:
                for name in PAD:
                    self.assertIn(name, region, f"{path.name}:{name}")
                    self.assertEqual(region[name], 0, f"{path.name}:{name}")
                # neighbouring semantic values remain unchanged
                self.assertIn("start_r", region)
                self.assertIn("end_r", region)
            self.assertEqual(regions[0]["start_node"], 850, path.name)
            self.assertEqual(regions[1]["center_node"], 1066, path.name)
            self.assertEqual(regions[2]["center_density"], 80, path.name)

    def test_quantifier_sees_no_fog_gaps(self):
        import sys

        sys.path.insert(0, str(ROOT / "tools/memory_recon"))
        import quantify_unknown_gaps as q

        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        row = q.quantify_layout("FogRegion", syms["layouts"]["FogRegion"])
        self.assertEqual(row["fields"], 18)
        self.assertEqual(row["covered_bytes"], 36)
        self.assertEqual(row["unknown_bytes"], 0)
        self.assertEqual(row["gaps"], [])


if __name__ == "__main__":
    unittest.main()
