#!/usr/bin/env python3
"""Regression test for the main-menu ready predicate of menu_ready_launcher.

The optional golden check uses the Round 601 baseline state samples (a
gitignored build/recon artifact): the predicate must be false in the loading
sample and true for the samples that preceded the successful first key.
"""

from __future__ import annotations

import json
import unittest
from pathlib import Path

from menu_ready_launcher import main_menu_ready

ROOT = Path(__file__).resolve().parents[2]
REL_GOLDEN = ("build/recon/agent_round601/capture_E2/attempt1_baseline/"
              "state_samples.jsonl")
GOLDEN = next(
    (base / REL_GOLDEN for base in [ROOT, *ROOT.parents]
     if (base / REL_GOLDEN).exists()),
    ROOT / REL_GOLDEN,
)


def ready_state() -> dict:
    return {
        "loading_729284": 0,
        "tick_853B5C": 0,
        "menu_8ADA84": 1,
        "input_map_8ADBF4": 0,
        "slot_8ADC00": 2,
        "anim_8ADBFC": 558,
        "anim_9E6D54": 560,
        "dialog_726C20": 0,
        "title": None,
        "canvas_8287C0": 8,
    }


class MenuReadyPredicate(unittest.TestCase):
    def test_ready_sample(self) -> None:
        self.assertTrue(main_menu_ready(ready_state()))

    def test_each_negative_signal_blocks(self) -> None:
        for key, value in {
            "loading_729284": 1,
            "tick_853B5C": 7,
            "menu_8ADA84": 0,
            "input_map_8ADBF4": 1,
            "slot_8ADC00": 10,
            "anim_8ADBFC": 0,
            "anim_9E6D54": 0,
            "dialog_726C20": 1,
            "title": "Select race type:",
            "canvas_8287C0": 0,
        }.items():
            state = ready_state()
            state[key] = value
            with self.subTest(key=key):
                self.assertFalse(main_menu_ready(state))

    def test_missing_reads_do_not_pass(self) -> None:
        self.assertFalse(main_menu_ready({}))

    def test_round601_baseline_golden(self) -> None:
        if not GOLDEN.exists():
            self.skipTest("Round 601 baseline state samples not present")
        rows = [json.loads(line) for line in GOLDEN.read_text().splitlines() if line]

        def state(row: dict) -> dict:
            gates = row["state"]["gates"]
            dialog = row["state"]["dialog"]
            return {
                "loading_729284": gates["dword_729284"],
                "tick_853B5C": gates["dword_853B5C"],
                "menu_8ADA84": gates["dword_8ADA84"],
                "input_map_8ADBF4": gates["dword_8ADBF4"],
                "slot_8ADC00": gates["dword_8ADC00"],
                "anim_8ADBFC": gates["dword_8ADBFC"],
                "anim_9E6D54": gates["dword_9E6D54"],
                "dialog_726C20": dialog["d726C20"],
                "title": dialog["title"],
                "canvas_8287C0": gates["dword_8287C0"],
            }

        self.assertFalse(main_menu_ready(state(rows[8])))  # 07:52:01.772, 8ADA84=0
        before_first_key = [r for r in rows if r["utc"] < "2026-12-21T07:52:03.301Z"]
        self.assertTrue(all(main_menu_ready(state(r)) for r in before_first_key[9:]))
        self.assertGreaterEqual(len(before_first_key) - 9, 32)


if __name__ == "__main__":
    unittest.main()
