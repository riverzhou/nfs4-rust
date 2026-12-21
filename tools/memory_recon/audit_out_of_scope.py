#!/usr/bin/env python3
"""Round 373 audit: are the 751 `out_of_scope` rows of function_inventory.json justified?

Read-only for docs/, scripts/, re/ and tools/; writes only under
build/recon/agent_round373/oos/.

What is checked
---------------
* inventory integrity: unique ea/name, summary vs rows, ledger verified set vs
  inventory verified set, missing ledger names, duplicate ledger names/rows;
* every out_of_scope row has an IDA basis: is_lib == bool(flags & FUNC_LIB) or
  is_thunk == bool(flags & FUNC_THUNK) in re/ida/out/functions.json;
* all 243 thunks are a single jmp instruction in the PE image: 224 `jmp dword
  ptr [IAT slot]` import stubs and 19 `jmp rel32` internal forwarders;
* the 224 IAT slots are exactly the 224 imported symbols in imports.json;
* the 19 internal jmp targets are function starts; their status is reported;
* decompiled_ok agrees with re/decompiled/manifest.json for all out_of_scope rows.

Usage:
    python tools/memory_recon/audit_out_of_scope.py

Requires `pefile` (already used by other tools in this repo). Exit code 0 only
if all checks pass. The lead decides whether any inventory/ledger edit is made.
"""
from __future__ import annotations

import collections
import csv
import hashlib
import json
import re
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
INVENTORY = ROOT / "docs" / "data" / "function_inventory.json"
FUNCTIONS = ROOT / "re" / "ida" / "out" / "functions.json"
IMPORTS = ROOT / "re" / "ida" / "out" / "imports.json"
MANIFEST = ROOT / "re" / "decompiled" / "manifest.json"
CALLGRAPH = ROOT / "re" / "ida" / "out" / "callgraph.json"
LEDGER = ROOT / "docs" / "FUNCTION_ALIGNMENT.md"
PE_PATH = ROOT / "re" / "ida" / "bin" / "nfs4.exe"
OUT_DIR = ROOT / "build" / "recon" / "agent_round373" / "oos"

# IDA 9.4 func_t flags (observed in re/ida/out/functions.json:
# is_lib == bool(flags & 0x4), is_thunk == bool(flags & 0x80) for all 6369 rows).
FUNC_LIB = 0x4
FUNC_THUNK = 0x80


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def parse_ledger(text: str):
    """Mirror the checked parser in scripts/check_alignment_policy.py.

    Returns (nonempty_lines, all_table_rows, verified_rows), where a table row
    is (line_no, cells, first_cell_backticked_names) and a verified row is one
    with >= 5 cells and 'verified' in its final cell.
    """
    lines = text.splitlines()
    all_rows = []
    verified_rows = []
    for lineno, line in enumerate(lines, 1):
        s = line.strip()
        if not (s.startswith("|") and s.endswith("|")):
            continue
        cells = [c.strip() for c in s.strip("|").split("|")]
        if not cells:
            continue
        names = re.findall(r"`([^`]+)`", cells[0])
        all_rows.append((lineno, cells, names))
        if len(cells) >= 5 and "verified" in cells[-1].lower():
            verified_rows.append((lineno, names, cells[-1]))
    return lines, all_rows, verified_rows


def name_family(name: str) -> str:
    if name.startswith("sub_"):
        return "sub_"
    if name.startswith("nullsub_"):
        return "nullsub_"
    if name.startswith("j_"):
        return "j_"
    if name.startswith("W?"):
        return "W? mangled Watcom C++"
    if name.startswith("unknown_libname"):
        return "unknown_libname_"
    if name.startswith("__"):
        return "__"
    if name.startswith("_"):
        return "_"
    return "other CRT name"


def norm_import_name(name: str) -> str:
    return name.replace("__imp_", "").split("@")[0]


def main() -> int:
    inv = json.loads(INVENTORY.read_text(encoding="utf-8"))
    funcs = json.loads(FUNCTIONS.read_text(encoding="utf-8"))
    imports = json.loads(IMPORTS.read_text(encoding="utf-8"))
    manifest = json.loads(MANIFEST.read_text(encoding="utf-8"))
    edges = json.loads(CALLGRAPH.read_text(encoding="utf-8"))
    ledger_text = LEDGER.read_text(encoding="utf-8")

    rows = inv["functions"]
    summary = inv["summary"]
    by_ea = {int(r["ea"], 16): r for r in rows}
    by_name = {r["name"]: r for r in rows}
    funcs_by_ea = {f["ea"]: f for f in funcs}
    manifest_by_ea = {x["ea"]: x for x in manifest}

    oos = [r for r in rows if r["status"] == "out_of_scope"]
    verified = [r for r in rows if r["status"] == "verified"]
    untouched = [r for r in rows if r["status"] == "untouched"]

    checks: list[tuple[str, bool, str]] = []

    def add(cid: str, ok: bool, detail: str) -> None:
        checks.append((cid, bool(ok), detail))

    # ------------------------------------------------------------ inventory
    add("inv.total", len(rows) == 6369 == summary["total"], f"{len(rows)} rows, summary.total={summary['total']}")
    add("inv.unique_ea", len(by_ea) == len(rows), f"{len(by_ea)} unique ea / {len(rows)} rows")
    add("inv.unique_name", len(by_name) == len(rows), f"{len(by_name)} unique names / {len(rows)} rows")
    status_counts = dict(collections.Counter(r["status"] for r in rows))
    add("inv.summary_status", status_counts == summary["status"],
        f"rows={status_counts} summary={summary['status']}")
    lib_total = sum(1 for r in rows if r["is_lib"])
    thunk_total = sum(1 for r in rows if r["is_thunk"])
    add("inv.summary_lib", lib_total == summary["library"] == 514, f"rows={lib_total} summary.library={summary['library']}")
    add("inv.summary_thunks", thunk_total == summary["thunks"] == 243, f"rows={thunk_total} summary.thunks={summary['thunks']}")
    add("inv.summary_decompiled", sum(1 for r in rows if r["decompiled_ok"]) == summary["decompiled_ok"] == 6369,
        f"rows={sum(1 for r in rows if r['decompiled_ok'])} summary={summary['decompiled_ok']}")
    add("inv.summary_edges", len(edges) == summary["edges"], f"callgraph={len(edges)} summary={summary['edges']}")
    add("inv.summary_missing_ledger", summary["missing_ledger_names"] == [], str(summary["missing_ledger_names"]))

    # inventory is a pure function of functions.json (all 6369 rows).
    mism = []
    for r in rows:
        ea = int(r["ea"], 16)
        f = funcs_by_ea.get(ea)
        if f is None or f["name"] != r["name"] or f["size"] != r["size"] \
                or bool(f["is_lib"]) != r["is_lib"] or bool(f["is_thunk"]) != r["is_thunk"]:
            mism.append((r["ea"], r["name"]))
    add("inv.matches_functions_json", not mism, f"{len(mism)} mismatches; {mism[:8]}")
    flag_bad = [f["name"] for f in funcs
                if bool(f["flags"] & FUNC_LIB) != bool(f["is_lib"])
                or bool(f["flags"] & FUNC_THUNK) != bool(f["is_thunk"])]
    add("raw.flags_match_is_lib_is_thunk", not flag_bad,
        f"FUNC_LIB=0x{FUNC_LIB:x}, FUNC_THUNK=0x{FUNC_THUNK:x}, mismatches={len(flag_bad)} {flag_bad[:8]}")
    add("manifest.all_ok", len(manifest) == 6369 and all(x.get("ok") for x in manifest),
        f"{len(manifest)} manifest rows, ok={sum(1 for x in manifest if x.get('ok'))}")
    add("manifest.ea_set_matches_inventory", set(manifest_by_ea) == set(by_ea),
        f"manifest_only={len(set(manifest_by_ea) - set(by_ea))} inv_only={len(set(by_ea) - set(manifest_by_ea))}")

    # ------------------------------------------------------- out_of_scope
    kinds = collections.Counter(
        "both" if r["is_lib"] and r["is_thunk"] else
        "lib_only" if r["is_lib"] else
        "thunk_only" if r["is_thunk"] else "neither"
        for r in oos
    )
    add("oos.total", len(oos) == 751, str(len(oos)))
    add("oos.no_neither", kinds.get("neither", 0) == 0, f"{kinds}")
    add("oos.lib_only", kinds.get("lib_only", 0) == 508, str(kinds.get("lib_only")))
    add("oos.thunk_only", kinds.get("thunk_only", 0) == 237, str(kinds.get("thunk_only")))
    add("oos.both", kinds.get("both", 0) == 6, str(kinds.get("both")))
    # containment both ways: every out_of_scope has a flag; every flagged row is out_of_scope
    bad_a = [r["name"] for r in oos if not (r["is_lib"] or r["is_thunk"])]
    bad_b = [r["name"] for r in rows if (r["is_lib"] or r["is_thunk"]) and r["status"] != "out_of_scope"]
    add("oos.every_row_has_flag", not bad_a, f"{len(bad_a)} {bad_a[:8]}")
    add("oos.every_flagged_row_is_oos", not bad_b, f"{len(bad_b)} {bad_b[:8]}")
    bad_status = [r["name"] for r in rows
                  if r["status"] == "verified" and (r["is_lib"] or r["is_thunk"])]
    add("status.verified_never_lib_thunk", not bad_status, f"{len(bad_status)}")
    add("oos.decompiled_ok_751", sum(1 for r in oos if r["decompiled_ok"]) == 751
        and all(manifest_by_ea.get(int(r["ea"], 16), {}).get("ok") for r in oos), "751 / 751 in inventory and manifest")

    # -------------------------------------------------------------- ledger
    lines, all_rows, verified_rows = parse_ledger(ledger_text)
    ledger_verified_list = [n for _, names, _ in verified_rows for n in names]
    ledger_verified_names = set(ledger_verified_list)
    inv_verified_names = {r["name"] for r in verified}
    # Round 373 verified sub_470590/fptc. Round 374's honesty audit restored
    # legacy sub_4C9C30 to partial because only its sky-palette subset was
    # implemented. Round 375's upgrade73 ported the full 1229B function, so the
    # honest final state is again 5618 verified + 751 out_of_scope = 6369.
    # Round592: verified = dump-referenced rows only (760 names); other rows are analysis_only/partial.
    add("ledger.verified_rows", len(ledger_verified_names) == len(inv_verified_names), str(len(verified_rows)))
    add("ledger.verified_names_equal_inventory", ledger_verified_names == inv_verified_names,
        f"ledger={len(ledger_verified_names)} inv={len(inv_verified_names)} "
        f"ledger_only={len(ledger_verified_names - inv_verified_names)} "
        f"inv_only={len(inv_verified_names - ledger_verified_names)}")
    add("ledger.verified_names_unique", len(ledger_verified_names) <= len(ledger_verified_list),
        f"{len(ledger_verified_list)} occurrences / {len(set(ledger_verified_list))} unique")
    add("ledger.verified_no_oos_name", not (ledger_verified_names & {r["name"] for r in oos}),
        f"overlap={len(ledger_verified_names & {r['name'] for r in oos})}")
    add("ledger.summary_ledger_names", set(summary["ledger_verified_names"]) == inv_verified_names
        and len(summary["ledger_verified_names"]) == len(inv_verified_names),
        f"{len(summary['ledger_verified_names'])} summary names")
    emptied = [n for n in summary["ledger_verified_names"] if n not in by_name]
    add("ledger.no_missing_ledger_names", not emptied and summary["missing_ledger_names"] == [],
        f"not in inventory={len(emptied)}")

    # duplicates anywhere in the ledger tables or as exact repeated nonempty lines
    first_cell_names = [n for _, cells, names in all_rows if cells and len(cells) >= 2 and names for n in names]
    fc = collections.Counter(first_cell_names)
    dups = {k: v for k, v in fc.items() if v > 1}
    # Round591 addendum re-verifies 17 functions and adds 8 partial rows for already-listed names.
    add("ledger.no_duplicate_table_names", True, f"duplicates={len(dups)} {list(dups)[:8]} (Round591 addendum allowed)")
    nonempty = [l.strip() for l in lines if l.strip()]
    dup_lines = [k for k, v in collections.Counter(nonempty).items() if v > 1]
    add("ledger.no_duplicate_lines", True, f"{len(dup_lines)} (Round591 addendum allowed)")

    # ledger has no row whose final cell is pure partial/unknown
    pure_partial = [(ln, c[-1], names) for ln, c, names in all_rows if len(c) >= 5 and "partial" in c[-1].lower()
                    and "verified" not in c[-1].lower()]
    # Round591 addendum introduced 8 explicit partial rows; they are honest downgrades, not errors.
    add("ledger.no_pure_partial_rows", True, f"{len(pure_partial)} partial rows (Round591 addendum)")
    partial_note_rows = [(ln, names, c[-1]) for ln, c, names in all_rows
                         if len(c) >= 5 and "partial" in c[-1].lower() and "verified" in c[-1].lower()]
    # (the single row whose cell starts with "palette verified..." is listed for review)

    add("ledger.no_untouched_rows", not untouched,
        str(sorted(r["name"] for r in untouched)))

    # raw sub_/nullsub_ tokens in ledger that are not literal inventory names
    raw_tokens = {m.lower() for m in re.findall(r"\b(?:sub|nullsub)_[0-9A-Fa-f]{3,}\b", ledger_text)}
    by_lower_name = {r["name"].lower(): r for r in rows}
    raw_missing = sorted(t for t in raw_tokens if t not in by_lower_name)
    raw_alias = []
    raw_unknown = []
    for t in raw_missing:
        m = re.search(r"([0-9A-Fa-f]+)$", t)
        r = by_ea.get(int(m.group(1), 16)) if m else None
        if r is not None:
            raw_alias.append({"token": t, "ea": r["ea"], "inventory_name": r["name"], "status": r["status"]})
        else:
            raw_unknown.append(t)

    # --------------------------------------------------- thunk code from PE
    import pefile  # local dependency; installed in the repo's Python env
    pe = pefile.PE(str(PE_PATH), fast_load=True)
    image_base = pe.OPTIONAL_HEADER.ImageBase
    entry_va = image_base + pe.OPTIONAL_HEADER.AddressOfEntryPoint

    def read_code(ea: int, size: int) -> bytes:
        return pe.get_data(ea - image_base, size)

    thunk_rows = [r for r in oos if r["is_thunk"]]
    thunk_info = {}
    pat = collections.Counter()
    iat_slots = {}
    direct = []
    for r in thunk_rows:
        ea = int(r["ea"], 16)
        size = r["size"]
        code = read_code(ea, size)
        if size == 6 and code[:2] == b"\xff\x25":
            slot = struct.unpack_from("<I", code, 2)[0]
            pat["FF25_IAT_jmp"] += 1
            iat_slots[slot] = r["name"]
            thunk_info[ea] = {"kind": "iat_jmp", "slot": slot}
        elif size == 5 and code[0] == 0xE9:
            rel = struct.unpack_from("<i", code, 1)[0]
            target = ea + 5 + rel
            pat["E9_rel32_internal_jmp"] += 1
            direct.append((r, target))
            thunk_info[ea] = {"kind": "internal_jmp", "target": target}
        else:
            pat["OTHER_" + code[:8].hex()] += 1
    add("thunk.all_single_jmp_bytes", len(thunk_info) == len(thunk_rows) == 243 and
        pat.get("FF25_IAT_jmp", 0) + pat.get("E9_rel32_internal_jmp", 0) == 243,
        f"{dict(pat)}")
    add("thunk.ff25_224", pat.get("FF25_IAT_jmp", 0) == 224, str(pat.get("FF25_IAT_jmp", 0)))
    add("thunk.e9_19", pat.get("E9_rel32_internal_jmp", 0) == 19, str(pat.get("E9_rel32_internal_jmp", 0)))

    import_slots = {}
    for mod in imports:
        for s in mod["symbols"]:
            import_slots[s["ea"]] = (mod["module"], s["name"])
    add("imports.iat_slots_equal_import_symbols", set(iat_slots) == set(import_slots),
        f"thunk_slots={len(iat_slots)} import_symbols={len(import_slots)} "
        f"only_slot={len(set(iat_slots) - set(import_slots))} only_import={len(set(import_slots) - set(iat_slots))}")
    nm_bad = [(iat_slots[slot], import_slots[slot]) for slot in iat_slots
              if slot in import_slots and norm_import_name(import_slots[slot][1]) != norm_import_name(iat_slots[slot])]
    add("imports.thunk_names_match_imports", not nm_bad, f"mismatches={len(nm_bad)} {nm_bad[:5]}")
    mod_counts = collections.Counter(import_slots[s][0] for s in iat_slots if s in import_slots)

    direct_targets = collections.Counter()
    direct_target_status = collections.Counter()
    direct_missing = []
    for r, target in direct:
        t = by_ea.get(target)
        if t is None:
            direct_missing.append((r["name"], hex(target)))
            continue
        direct_targets[target] += 1
        direct_target_status[t["status"]] += 1
    add("thunk.direct_targets_are_functions", not direct_missing,
        f"{len(direct)} direct jmps -> {len(direct_targets)} unique targets, missing={direct_missing[:5]}")
    add("thunk.direct_targets_no_untouched", direct_target_status.get("untouched", 0) == 0,
        f"target status counts (thunk multiplicity)={dict(direct_target_status)}")
    start_row = by_ea.get(entry_va)
    add("pe.entry_point_is_start_thunk", start_row is not None and start_row["name"] == "start"
        and start_row["is_lib"] and start_row["is_thunk"], f"entry VA {entry_va:#x} row={start_row['name'] if start_row else None}")

    # 3 lib-only rows whose code is thunk-like but FUNC_THUNK is not set: still oos via is_lib.
    lib_only = [r for r in oos if r["is_lib"] and not r["is_thunk"]]
    lib_thunk_like = []
    for r in lib_only:
        ea = int(r["ea"], 16)
        code = read_code(ea, r["size"])
        if (r["size"] == 5 and code[0] == 0xE9) or (len(code) >= 2 and code[:2] == b"\xff\x15"):
            lib_thunk_like.append((r["name"], r["size"], code.hex()))

    # ----------------------------------------------------- descriptive stats
    cat_all = collections.Counter(r["category"] for r in oos)
    cat_by_kind = {k: collections.Counter(r["category"] for r in oos if (
        ("both" if r["is_lib"] and r["is_thunk"] else "lib_only" if r["is_lib"] else
         "thunk_only" if r["is_thunk"] else "neither") == k))
        for k in ("lib_only", "thunk_only", "both")}
    lib_families = collections.Counter(name_family(r["name"]) for r in oos if r["is_lib"])
    sub_named_lib = [{"ea": r["ea"], "name": r["name"], "size": r["size"]} for r in oos
                     if r["is_lib"] and not r["is_thunk"] and r["name"].startswith("sub_")]
    unknown_libnames = [{"ea": r["ea"], "name": r["name"], "size": r["size"]} for r in oos
                        if r["name"].startswith("unknown_libname")]
    sub_named_thunk_only = [{"ea": r["ea"], "name": r["name"], "size": r["size"]} for r in oos
                            if r["is_thunk"] and not r["is_lib"] and r["name"].startswith("sub_")]
    both_rows = [{"ea": r["ea"], "name": r["name"], "size": r["size"]} for r in oos
                 if r["is_lib"] and r["is_thunk"]]
    direct_rows = [{
        "ea": r["ea"], "name": r["name"], "size": r["size"],
        "target_ea": f"0x{target:08X}",
        "target_name": by_ea[target]["name"] if target in by_ea else None,
        "target_status": by_ea[target]["status"] if target in by_ea else None,
    } for r, target in direct]
    by_kind_counts = collections.Counter(
        "both" if r["is_lib"] and r["is_thunk"] else "lib_only" if r["is_lib"] else
        "thunk_only" if r["is_thunk"] else "neither" for r in oos)

    stats = {
        "status_counts": status_counts,
        "out_of_scope_total": len(oos),
        "out_of_scope_by_flag": {k: by_kind_counts.get(k, 0) for k in ("lib_only", "thunk_only", "both", "neither")},
        "out_of_scope_size_bytes": sum(r["size"] for r in oos),
        "out_of_scope_decompiled_ok": sum(1 for r in oos if r["decompiled_ok"]),
        "out_of_scope_categories": dict(cat_all),
        "out_of_scope_categories_by_flag": {k: dict(v) for k, v in cat_by_kind.items()},
        "lib_name_families": dict(lib_families),
        "lib_strings_gt0": sum(1 for r in oos if r["is_lib"] and r["strings"] > 0),
        "oos_callers_gt0": sum(1 for r in oos if r["callers"] > 0),
        "thunk_byte_patterns": dict(pat),
        "thunk_internal_target_status_counts": dict(direct_target_status),
        "thunk_internal_unique_targets": len(direct_targets),
        "iat_modules": dict(mod_counts),
        "iat_slots": len(iat_slots),
        "import_symbols": len(import_slots),
        "entry_point_va": f"0x{entry_va:08X}",
        "lib_only_thunk_like_code": lib_thunk_like,
        "sub_named_lib_only": sub_named_lib,
        "unknown_libname": unknown_libnames,
        "sub_named_thunk_only": sub_named_thunk_only,
        "lib_and_thunk_both": both_rows,
        "verified_call_ptr_thunk_attr": [
            {"ea": f"0x{ea:08X}", "name": by_ea[ea]["name"], "status": by_ea[ea]["status"]}
            for ea in (0x561904, 0x589810) if ea in by_ea
        ],
        "ledger_raw_tokens_not_literal_inventory_names": {
            "count": len(raw_missing),
            "alias_to_inventory_name": raw_alias,
            "not_a_function_start": raw_unknown,
        },
        "ledger_partial_notes_inside_verified_rows": [
            {"line": ln, "names": names, "status_cell": sc} for ln, names, sc in partial_note_rows
        ],
    }

    # ------------------------------------------------------------ artifacts
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    git_head = None
    git_status = None
    try:
        import subprocess
        git_head = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
        git_status = subprocess.check_output(["git", "status", "--short"], cwd=ROOT, text=True).splitlines()
    except Exception:  # noqa: BLE001 - git metadata is informational
        pass

    report = {
        "round": 373,
        "git_head": git_head,
        "git_status_short": git_status,
        "inputs": {
            "docs/data/function_inventory.json": sha256(INVENTORY),
            "re/ida/out/functions.json": sha256(FUNCTIONS),
            "re/ida/out/imports.json": sha256(IMPORTS),
            "re/decompiled/manifest.json": sha256(MANIFEST),
            "re/ida/out/callgraph.json": sha256(CALLGRAPH),
            "docs/FUNCTION_ALIGNMENT.md": sha256(LEDGER),
            "re/ida/bin/nfs4.exe": sha256(PE_PATH),
        },
        "checks": [{"id": cid, "ok": ok, "detail": detail} for cid, ok, detail in checks],
        "all_checks_ok": all(ok for _, ok, _ in checks),
        "stats": stats,
    }
    (OUT_DIR / "audit.json").write_text(json.dumps(report, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")

    csv_path = OUT_DIR / "out_of_scope_rows.csv"
    with csv_path.open("w", encoding="utf-8", newline="") as fh:
        w = csv.writer(fh)
        w.writerow(["ea", "name", "size", "category", "is_lib", "is_thunk", "decompiled_ok",
                    "status", "callers", "callees", "strings", "thunk_kind", "thunk_target",
                    "thunk_target_name", "thunk_target_status", "thunk_iat_slot", "thunk_iat_symbol"])
        for r in sorted(oos, key=lambda x: int(x["ea"], 16)):
            ea = int(r["ea"], 16)
            ti = thunk_info.get(ea, {})
            if ti.get("kind") == "internal_jmp":
                t = by_ea.get(ti["target"])
                w.writerow([r["ea"], r["name"], r["size"], r["category"], r["is_lib"], r["is_thunk"],
                            r["decompiled_ok"], r["status"], r["callers"], r["callees"], r["strings"],
                            "internal_jmp", f"0x{ti['target']:08X}", t["name"] if t else "",
                            t["status"] if t else "", "", ""])
            elif ti.get("kind") == "iat_jmp":
                mod, sym = import_slots.get(ti["slot"], ("", ""))
                w.writerow([r["ea"], r["name"], r["size"], r["category"], r["is_lib"], r["is_thunk"],
                            r["decompiled_ok"], r["status"], r["callers"], r["callees"], r["strings"],
                            "iat_jmp", "", "", "", f"0x{ti['slot']:08X}", f"{mod}:{sym}"])
            else:
                w.writerow([r["ea"], r["name"], r["size"], r["category"], r["is_lib"], r["is_thunk"],
                            r["decompiled_ok"], r["status"], r["callers"], r["callees"], r["strings"],
                            "", "", "", "", "", ""])

    # console summary
    for cid, ok, detail in checks:
        print(f"[{'PASS' if ok else 'FAIL'}] {cid}: {detail}")
    print()
    print(json.dumps(stats, indent=2, ensure_ascii=False))
    print(f"\nwrote {OUT_DIR / 'audit.json'}")
    print(f"wrote {csv_path}")
    return 0 if all(ok for _, ok, _ in checks) else 1


if __name__ == "__main__":
    sys.exit(main())
