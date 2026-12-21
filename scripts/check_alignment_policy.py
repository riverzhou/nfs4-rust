#!/usr/bin/env python3
"""Guard the user's memory-first five-stage policy.

This is intentionally a static policy check, not a proof of correctness:
- the canonical roadmap must contain all five stages and the stage-3 ban;
- every verified ledger table row must cite a memory-dump source token
  (dump|gstate|pairfinal|journal|golden|state.json|oracle|inputlive|snapshot|内存)
  and a numeric assertion; synthetic tests/disassembly alone are NOT verified
  (Round592 reclassified those rows to analysis_only);
- no verified row may use image MAE/SSIM/reference-image tuning as evidence;
- function_inventory.json status must agree with the Markdown table parser.
"""
from __future__ import annotations

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ROADMAP = ROOT / "docs" / "PHASE_GOALS.md"
LEDGER = ROOT / "docs" / "FUNCTION_ALIGNMENT.md"
INVENTORY = ROOT / "docs" / "data" / "function_inventory.json"

IMAGE_TUNING = ("MAE", "SSIM", "参考图", "截图", "drift", "pixel")
# Round592: a verified row must cite a memory-dump source.  Synthetic tests or
# disassembly-only rows are tagged analysis_only in the ledger.
DUMP_RE = re.compile(r"dump|gstate|pairfinal|journal|golden|state\.json|oracle|inputlive|snapshot|内存", re.I)


def main() -> int:
    roadmap = ROADMAP.read_text(encoding="utf-8")
    errors: list[str] = []

    for n in range(1, 6):
        if f"## 阶段 {n}" not in roadmap:
            errors.append(f"roadmap missing section ## 阶段 {n}")
    for phrase in ("禁止用参考图调参", "只读内存 dump", "最最后核对参考图"):
        if phrase not in roadmap:
            errors.append(f"roadmap missing policy phrase: {phrase}")

    ledger = LEDGER.read_text(encoding="utf-8")
    rows = []
    for line in ledger.splitlines():
        stripped = line.strip()
        if not (stripped.startswith("|") and stripped.endswith("|")):
            continue
        cells = [c.strip() for c in stripped.strip("|").split("|")]
        if len(cells) < 5 or "verified" not in cells[-1].lower():
            continue
        # Match any backticked identifier in the name cell, including the
        # game's _plib_* helpers (not only sub_/nullsub_ names).
        names = re.findall(r"`([^`]+)`", cells[0])
        if not names:
            continue
        rows.append((names, cells))
        evidence = " ".join(cells[2:-1])
        if not re.search(r"\d", evidence):
            errors.append(f"verified row without numeric dump/state evidence: {cells[0]}")
        if not DUMP_RE.search(evidence):
            errors.append(f"verified row without memory-dump reference (use analysis_only): {cells[0]}")
        for bad in IMAGE_TUNING:
            if bad.lower() in evidence.lower():
                errors.append(f"verified row cites image metric/reference token {bad!r}: {cells[0]}")

    inv = json.loads(INVENTORY.read_text(encoding="utf-8"))
    funcs = inv["functions"]
    by_name = {f["name"]: f for f in funcs}
    ledger_names = {n for names, _ in rows for n in names}
    inv_names = {f["name"] for f in funcs if f["status"] == "verified"}
    if ledger_names != inv_names:
        errors.append(
            "ledger verified names != inventory verified status: "
            f"ledger_only={sorted(ledger_names - inv_names)[:10]} "
            f"inventory_only={sorted(inv_names - ledger_names)[:10]}"
        )
    for n in sorted(ledger_names):
        f = by_name.get(n)
        if f is None:
            errors.append(f"ledger verified name not in inventory: {n}")
        elif f["is_lib"] or f["is_thunk"]:
            errors.append(f"verified row points at lib/thunk function: {n}")

    status = inv.get("summary", {}).get("status", {})
    if status.get("verified") != len(ledger_names):
        errors.append(f"summary verified {status.get('verified')} != ledger {len(ledger_names)}")

    if errors:
        for e in errors:
            print(f"policy error: {e}", file=sys.stderr)
        return 1
    print(
        "alignment policy OK: five stages present, "
        f"{len(ledger_names)} verified functions use memory/test evidence, "
        f"status={status}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
