#!/usr/bin/env python3
"""Round 677 regression tests: Racer gaps 0x1A7 (padding), 0x1FC..0x208
(lap_count / lap_wrap_balance / road_surface_grip) and 0x228 (reserved word)
plus the Round676 collision event-code family evidence.

5 fields / 17 B.  No cargo, no new capture."""
from __future__ import annotations

import json
import struct
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
PAIR = ROOT / "docs/data/pairfinal_state.json"
GSTATE = ROOT / "docs/data/gstate_frame1435_state.json"
YAML = ROOT / "docs/memory_symbols.yaml"

SIZES = {
    "u8": 1, "i8": 1, "u16": 2, "i16": 2, "u32": 4, "i32": 4, "f32": 4,
    "ptr32": 4, "f32x2": 8, "f32x3": 12, "f32x4": 16, "f32x7": 28, "f32x9": 36,
    "u8x4": 4, "u8x32": 32, "ascii12": 12, "ascii16": 16, "ptr32x8": 32,
}

NEW_FIELDS = {
    "airborne_flag_reserved_0x1A7": (0x1A7, "u8", "verified"),
    "lap_count": (0x1FC, "u32", "inferred"),
    "lap_wrap_balance": (0x200, "u32", "inferred"),
    "road_surface_grip": (0x204, "f32", "inferred"),
    "prev_road_node_reserved_0x228": (0x228, "u32", "verified"),
}


def coverage(layout):
    stride = int(layout["stride"])
    covered = bytearray(stride)
    for field in layout["fields"]:
        start = int(str(field["offset"]), 0)
        for pos in range(start, min(start + SIZES[field["type"]], stride)):
            covered[pos] = 1
    gaps = []
    pos = 0
    while pos < stride:
        if covered[pos]:
            pos += 1
            continue
        end = pos
        while end < stride and not covered[end]:
            end += 1
        gaps.append((pos, end))
        pos = end
    return sum(covered), gaps


class RacerRound677FieldsTests(unittest.TestCase):
    def test_yaml_declares_5_fields_once_at_expected_offsets(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        fields = syms["layouts"]["Racer"]["fields"]
        by_name = {f["name"]: f for f in fields}
        self.assertEqual(len(fields), len(by_name))
        self.assertEqual(len(NEW_FIELDS), 5)
        for name, (offset, typ, conf) in NEW_FIELDS.items():
            f = by_name[name]
            self.assertEqual(int(str(f["offset"]), 0), offset, name)
            self.assertEqual(f["type"], typ, name)
            self.assertEqual(f["confidence"], conf, name)
            self.assertEqual(f["phase"], "race", name)
            ev = f["evidence"]
            self.assertIn(f"{offset:#x}", ev.lower(), name)
            if conf == "inferred":
                self.assertIn("sub_", ev, name)
            else:
                self.assertIn("40", ev, name)
        span = sorted((int(str(by_name[n]["offset"]), 0), SIZES[by_name[n]["type"]])
                      for n in NEW_FIELDS)
        self.assertEqual(span, [(0x1A7, 1), (0x1FC, 4), (0x200, 4), (0x204, 4),
                                (0x228, 4)])
        self.assertEqual(span[0][0] + span[0][1], 0x1A8)
        self.assertEqual(span[3][0] + span[3][1], 0x208)
        self.assertEqual(span[4][0] + span[4][1], 0x22C)

    def test_golden_values(self):
        pair = json.loads(PAIR.read_text(encoding="utf-8"))["instances"]["racers"]
        gstate = json.loads(GSTATE.read_text(encoding="utf-8"))["instances"]["racers"]
        self.assertEqual(len(pair), 8)
        self.assertEqual(len(gstate), 8)
        for racers in (pair, gstate):
            for r in racers:
                self.assertEqual(r["airborne_flag_reserved_0x1A7"], 0)
                self.assertEqual(r["lap_count"], 0)
                self.assertEqual(r["lap_wrap_balance"], 1)
                self.assertEqual(r["road_surface_grip"], 1.0)
                self.assertEqual(r["prev_road_node_reserved_0x228"], 0)

    def test_gap_shape_and_counts_after_round677(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        layout = syms["layouts"]["Racer"]
        covered, gaps = coverage(layout)
        self.assertEqual(len(layout["fields"]), 519)
        self.assertEqual(covered, 2666)
        self.assertEqual(int(layout["stride"]) - covered, 106)
        self.assertEqual(len(gaps), 11)
        self.assertEqual(max(b - a for a, b in gaps), 40)
        self.assertEqual(gaps, [
            (0x07, 0x08), (0x28, 0x34), (0x2B4, 0x2BC), (0x2C0, 0x2D0),
            (0x44F, 0x450), (0x4F0, 0x4F4), (0x4F8, 0x500), (0x504, 0x50C),
            (0x5E0, 0x5E4), (0x5F0, 0x5F4), (0x6BC, 0x6E4),
        ])
        for gone in ((0x1A7, 0x1A8), (0x1FC, 0x208), (0x228, 0x22C)):
            self.assertNotIn(gone, gaps)
        total_fields = total_covered = total_unknown = total_gaps = 0
        for lay in syms["layouts"].values():
            cov, gs = coverage(lay)
            total_fields += len(lay["fields"])
            total_covered += cov
            total_unknown += int(lay["stride"]) - cov
            total_gaps += len(gs)
        self.assertEqual(total_fields, 658)
        self.assertEqual(total_covered, 3374)
        self.assertEqual(total_unknown, 134)
        self.assertEqual(total_gaps, 18)
        self.assertEqual(total_covered + total_unknown,
                         sum(int(lay["stride"]) for lay in syms["layouts"].values()))

    def test_surface_grip_table_from_retail_image(self):
        """The table bytes live in the read-only install; skip when absent."""
        exe = Path(r"E:\NFS4\nfs4.exe")
        if not exe.exists():
            self.skipTest("retail image not mounted")
        data = exe.read_bytes()
        # VA 0x5C0820 maps to file offset from the PE section table; read it
        # via pefile when present, otherwise do the minimal section walk.
        try:
            import pefile
            pe = pefile.PE(data=data, fast_load=True)
            va = 0x5C0820
            raw = pe.get_data(va - pe.OPTIONAL_HEADER.ImageBase, 32)
        except ImportError:
            self.skipTest("pefile not installed")
        vals = [round(struct.unpack_from("<f", raw, i * 4)[0], 5) for i in range(8)]
        self.assertEqual(vals, [1.0, 1.0, 0.75, 0.8, 0.98, 0.8, 0.75, 0.95])

    def test_collision_event_code_evidence_records_round677_families(self):
        syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        by_name = {f["name"]: f for f in syms["layouts"]["Racer"]["fields"]}
        ev = by_name["collision_event_code"]["evidence"]
        for needle in ("0x40004", "0x50005", "0x40000", "EFFF0000",
                       "sub_45CF20", "sub_45B4C0", "sub_44DDD0", "other mutual",
                       "400 of 1095"):
            self.assertIn(needle, ev)
        for name in ("collision_strength", "collision_other_racer_ptr"):
            self.assertIn("Round676", by_name[name]["evidence"])


if __name__ == "__main__":
    unittest.main()
