"""Round 680 regression tests: dump_object_refs gaps come from the YAML layouts.

The script used to hardcode the pre-R663 CameraPose 188 B / RacerInfo
(0x24,0x30) intervals, so a fresh extract still wrote "unknown_raw_extents"
for bytes that already have named fields.  These tests pin the YAML-derived
behaviour (and the type-size table) without needing the game dump.
"""
from __future__ import annotations

import importlib.util
import sys
import unittest
from pathlib import Path

import yaml

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
YAML = ROOT / "docs" / "memory_symbols.yaml"


def load_module(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    assert spec and spec.loader
    mod = importlib.util.module_from_spec(spec)
    sys.modules[name] = mod
    spec.loader.exec_module(mod)
    return mod


dor = load_module("dump_object_refs_r680", HERE / "dump_object_refs.py")
quant = load_module("quantify_unknown_gaps_r680", HERE / "quantify_unknown_gaps.py")


class ObjectRefsLayoutGapTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.syms = yaml.safe_load(YAML.read_text(encoding="utf-8"))
        cls.layouts = cls.syms["layouts"]

    def test_type_table_matches_quantifier(self):
        self.assertEqual(dor.FIELD_TYPE_SIZES, quant.SIZES)

    def test_gaps_are_uncovered_field_spans(self):
        layout = {
            "stride": 16,
            "fields": [
                {"name": "a", "offset": 0, "type": "u32"},
                {"name": "b", "offset": 4, "type": "u8"},
                {"name": "c", "offset": 8, "type": "u16"},
            ],
        }
        self.assertEqual(dor.layout_gaps(layout), [(5, 8), (10, 16)])

    def test_bad_type_or_out_of_stride_fails_loudly(self):
        bad_type = {"stride": 8, "fields": [{"name": "a", "offset": 0, "type": "u24"}]}
        with self.assertRaises(ValueError):
            dor.layout_gaps(bad_type)
        bad_end = {"stride": 8, "fields": [{"name": "a", "offset": 6, "type": "u32"}]}
        with self.assertRaises(ValueError):
            dor.layout_gaps(bad_end)

    def test_camera_pose_has_no_gaps(self):
        layout = self.layouts["CameraPose"]
        self.assertEqual(layout["stride"], 400)
        self.assertEqual(len(layout["fields"]), 68)
        self.assertEqual(dor.layout_gaps(layout), [])

    def test_racer_info_has_no_gaps(self):
        layout = self.layouts["RacerInfo"]
        self.assertEqual(layout["stride"], 112)
        self.assertEqual(len(layout["fields"]), 25)
        self.assertEqual(dor.layout_gaps(layout), [])

    def test_ai_tuning_span_is_the_neutral_0x40_0x58_range(self):
        layout = self.layouts["RacerInfo"]
        self.assertEqual(dor.layout_field_span(layout, "ai_tuning_"), (0x40, 0x58))
        self.assertEqual(dor.RACER_INFO_UNNAMED_TUNING, (0x40, 0x58))

    def test_every_layout_is_gap_free_and_totals_match_closeout(self):
        gaps = {name: dor.layout_gaps(layout) for name, layout in self.layouts.items()}
        self.assertEqual({k: v for k, v in gaps.items() if v}, {})
        self.assertEqual(sum(len(layout["fields"]) for layout in self.layouts.values()), 698)

    def test_no_legacy_gap_constants_survive(self):
        self.assertFalse(hasattr(dor, "CAMERA_POSE_UNKNOWN_GAPS"))
        self.assertFalse(hasattr(dor, "RACER_INFO_UNKNOWN_GAPS"))
        self.assertEqual(dor.DEFAULT_SYMBOLS.resolve(), YAML.resolve())


if __name__ == "__main__":
    unittest.main()
