#!/usr/bin/env python3
"""Round592: downgrade ledger 'verified' rows whose evidence cites no memory dump.

User policy (2026-12-21): every verified function must be validated with memory
dump data, not only synthetic unit tests or disassembly.  The Round591 audit
found 4873 of the then-5618 'verified' ledger rows mention no dump source.

Rule: a ledger table row keeps its final status only if its evidence cells
(cells[2:-1]) match DUMP_RE = dump|gstate|pairfinal|journal|golden|state.json|
oracle|inputlive|snapshot|内存 (case-insensitive).  Rows whose final status
contains 'verified' but whose evidence has no dump reference are rewritten to
'analysis_only（无 dump 引用；仅合成测试/反汇编）'.  Evidence text is untouched.

Cross-check: the set of downgraded names must equal the Round591 audit's
suspicious_rows (build/recon/agent_round591/s2_inventory_audit/audit.json),
and no other table row changes.
"""
from __future__ import annotations
import json, re, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
LEDGER = ROOT / "docs" / "FUNCTION_ALIGNMENT.md"
AUDIT = ROOT / "build/recon/agent_round591/s2_inventory_audit/audit.json"
DUMP_RE = re.compile(r"dump|gstate|pairfinal|journal|golden|state\.json|oracle|inputlive|snapshot|内存", re.I)
NEW_STATUS = "analysis_only（无 dump 引用；仅合成测试/反汇编）"


def split_row(line: str):
    st = line.strip()
    if not (st.startswith("|") and st.endswith("|")):
        return None
    cells = [c.strip() for c in st.strip("|").split("|")]
    if len(cells) < 5 or not re.findall(r"`([^`]+)`", cells[0]):
        return None
    return cells


def main() -> int:
    text = LEDGER.read_text(encoding="utf-8")
    lines = text.splitlines(keepends=True)
    downgraded = []
    for i, raw in enumerate(lines):
        cells = split_row(raw)
        if not cells or "verified" not in cells[-1].lower():
            continue
        ev = " ".join(cells[2:-1])
        if DUMP_RE.search(ev):
            continue
        names = re.findall(r"`([^`]+)`", cells[0])
        downgraded.append(names[0])
        # rebuild the row preserving everything except the final status cell
        st = raw.rstrip("\n")
        cr = "\r" if st.endswith("\r") else ""
        st = st.rstrip("\r")
        core = st.strip()
        parts = core.strip("|").split("|")
        # leading/trailing whitespace of the original row is irrelevant for markdown
        parts[-1] = " " + NEW_STATUS + " "
        lines[i] = "|" + "|".join(parts) + "|" + cr + "\n"
    audit = json.loads(AUDIT.read_text(encoding="utf-8"))
    expected = {r["name"] for r in audit["suspicious_rows"]}
    got = set(downgraded)
    print(f"downgraded rows={len(downgraded)} unique={len(got)} audit_suspicious={len(expected)}")
    if got != expected:
        print("MISMATCH only_ledger", sorted(got - expected)[:10], "only_audit", sorted(expected - got)[:10], file=sys.stderr)
        return 1
    LEDGER.write_text("".join(lines), encoding="utf-8", newline="")
    print("wrote", LEDGER)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
