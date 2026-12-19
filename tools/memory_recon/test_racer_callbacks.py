#!/usr/bin/env python3
"""Round 331 regression tests for the Racer 0x580..0x5A4 callback table.

Runs the read-only dump parser against pairfinal and pins:
  * the runtime registration (callback target, scheduler, priority, arg=racer)
  * the 8 new YAML fields (name / ptr32 / offset) and golden values
  * the boundary that 0x584/0x588 are not in the scheduler lists and
    0x5A8 is not part of the 10-slot function-pointer table.
"""
from __future__ import annotations

import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
DUMP = ROOT / "build/rdc/pairfinal.full.bin"
STATE = ROOT / "build/recon/extracted/pairfinal_phase1/state.json"
TOOL = ROOT / "tools/memory_recon/dump_racer_callbacks.py"
GOLDEN = ROOT / "docs/data/pairfinal_state.json"

EXPECTED = {
    "0x580": ("0x004F4310", "A_even_ticks", 6, "road_zone_update_function", "inferred"),
    "0x58C": ("0x0052B400", "B_every_tick", 25, "progress_update_function", "verified"),
    "0x590": ("0x00502370", "A_even_ticks", 30, "physics_state_update_function", "inferred"),
    "0x594": ("0x004F64E0", "A_even_ticks", 30, "velocity_update_function", "inferred"),
    "0x598": ("0x004F6850", "B_every_tick", 30, "position_integration_function", "verified"),
    "0x59C": ("0x004F7020", "B_every_tick", 30, "orientation_update_function", "inferred"),
    "0x5A0": ("0x0045E2B0", "A_even_ticks", 40, "collision_update_function", "inferred"),
    "0x5A4": ("0x0044DDD0", "A_even_ticks", 50, "driver_state_update_function", "inferred"),
}


@unittest.skipUnless(DUMP.is_file() and STATE.is_file(), "pairfinal dump/state artifacts not present")
class RacerCallbackTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.TemporaryDirectory()
        out = Path(cls.tmp.name) / "callbacks.json"
        subprocess.run(
            [sys.executable, str(TOOL), str(DUMP), "--state", str(STATE), "--out", str(out)],
            check=True, stdout=subprocess.DEVNULL,
        )
        cls.data = json.loads(out.read_text())

    @classmethod
    def tearDownClass(cls):
        cls.tmp.cleanup()

    def test_pairfinal_callback_schedule_matches_dump(self):
        d = self.data
        self.assertEqual(d["schedulers"]["A_even_ticks"]["count"], 56)
        self.assertEqual(d["schedulers"]["B_every_tick"]["count"], 36)
        self.assertEqual(d["schedulers"]["A_even_ticks"]["capacity"], 798)
        self.assertEqual(d["schedulers"]["B_every_tick"]["capacity"], 177)
        self.assertEqual(len(d["racers"]), 8)
        for key, (target, sched, prio, _name, _conf) in EXPECTED.items():
            per = d["derived_callback_mapping"][key]
            self.assertEqual(len(per), 8, key)
            for r in per:
                self.assertEqual(r["target"], target, key)
                self.assertEqual(len(r["registrations"]), 1, key)
                reg = r["registrations"][0]
                self.assertEqual(reg["scheduler"], sched, key)
                self.assertEqual(reg["priority"], prio, key)
                self.assertEqual(r["racer_va"], d["racers"][r["racer_index"]]["va"])
        for key in ("0x584", "0x588"):
            for r in d["derived_callback_mapping"][key]:
                self.assertEqual(r["registrations"], [], key)
        for r in d["racers"]:
            self.assertEqual(r["extra_0x5A8"], "0x00010000")

    def test_yaml_and_golden_carry_the_eight_fields(self):
        syms = yaml.safe_load((ROOT / "docs/memory_symbols.yaml").read_text(encoding="utf-8"))
        fields = {f["name"]: f for f in syms["layouts"]["Racer"]["fields"]}
        for key, (_target, _sched, _prio, name, conf) in EXPECTED.items():
            off = int(key, 16)
            f = next(f for f in fields.values() if f["offset"] == off)
            self.assertEqual(f["name"], name)
            self.assertEqual(f["type"], "ptr32")
            self.assertEqual(f["confidence"], conf)
            self.assertIn("sub_4451C0", f["evidence"])
            self.assertIn("sub_445560", f["evidence"])
        golden = json.loads(GOLDEN.read_text(encoding="utf-8"))
        racers = golden["instances"]["racers"]
        self.assertEqual(len(racers), 8)
        for r in racers:
            for key, (target, _sched, _prio, name, _conf) in EXPECTED.items():
                self.assertEqual(r[name], int(target, 16), (key, name))
        self.assertEqual(racers[0]["input_update_function"], 0x00512D00)
        self.assertEqual(racers[0]["driving_update_function"], 0x00460A90)
        self.assertEqual(racers[1]["driving_update_function"], 0x004123A0)


if __name__ == "__main__":
    unittest.main()
