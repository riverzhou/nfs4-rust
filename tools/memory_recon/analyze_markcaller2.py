#!/usr/bin/env python3
"""Analyze the Round 668 flush-origin / bump-allocator fields in markcaller_raw.json.

Round 667 showed every target draw (state1 4098/4104/4108/4289) is emitted by
the generic kind-0 descriptor runner sub_46AFA0.  Round 668 extends the probe
with per-thread flush-origin frames (sub_46C970 / 510C90 / 510CD0 / 4CA690
entry return address + list head) and a hook on the bump allocator
sub_510B60(out@eax, size@edx), whose return address identifies the producer
that allocated the current descriptor node ([ebp-0x18] inside sub_46AFA0).

This analyzer turns the raw fields into Markdown tables:
  * hits by origin chain + state1 + draw kind (annotated with the caller func)
  * hits by descriptor list head
  * allocator calls by return address (which producer called sub_510B60)
  * target-draw descriptor nodes matched back to their allocation call site

Offline usage::

    python tools/memory_recon/analyze_markcaller2.py \
        build/recon/round668/markcaller/markcaller_raw.json \
        --write-md build/recon/round668/markcaller/origins.md \
        --write-json build/recon/round668/markcaller/origins.json

    python tools/memory_recon/analyze_markcaller2.py --selftest
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
if str(HERE) not in sys.path:
    sys.path.insert(0, str(HERE))

import analyze_markcaller as am  # noqa: E402

# Call-site return RVAs (nfs4.exe VA - 0x400000) for the hooked wrappers.
# Generated from IDA 9.4 xrefs / instruction sizes (round668 offline step).
CALLSITE_NOTES = {
    0x110CB4: "sub_510C90+0x24: call sub_46C970",
    0x110D13: "sub_510CD0+0x43: call sub_46C970",
    0x110D7B: "sub_510D30+0x4b: call sub_46C970",
    0xD1AF7: "sub_4D1950+0x1a7: call sub_46C970 (HUD?)",
    0xEFEEB: "sub_4EFEA0+0x4b: call sub_46C970",
    0x1111FB: "sub_511120+0xdb: call sub_46C970",
    0xCA6B7: "sub_4CA690+0x27: call sub_510C90",
    0x110EB6: "sub_510E30 after sub_4CD4A0 -> 510C90 (4CD4A0 group)",
    0x110F75: "sub_510E30 after sub_435080+510C50 -> 510C90 (static track)",
    0x110FBF: "sub_510E30 after sub_521E80+510C50 -> 510C90 (dynamic blocks)",
    0x110FEF: "sub_510E30 after sub_50FC70+510C50 -> 510C90 (racers)",
    0x11101A: "sub_510E30 after sub_529F00+523450 -> 510C90 (particles)",
    0x111040: "sub_510E30 after sub_5448E0 -> 510C90 (weather)",
    0x111066: "sub_510E30 after sub_544A40 -> 510C90 (weather)",
    0x11108C: "sub_510E30 after sub_529F50 -> 510C90",
    0x1222EB: "sub_521E80+0x46b: call sub_510C90 (nested flush)",
    0x35BC5: "sub_435A30+0x195: call sub_510CD0 (437770 track flush)",
    0x127003: "sub_526DC0+0x243: call sub_510CD0",
    0xCD519: "sub_4CD4A0+0x79: call sub_4CA690 after sub_4CD190 (branch 1)",
    0xCD569: "sub_4CD4A0+0xc9: call sub_4CA690 after sub_4CD190 (branch 2)",
    0xCD5A3: "sub_4CD4A0+0x103: call sub_4CA690 after sub_4CB3E0",
    0xCD5D7: "sub_4CD4A0+0x137: call sub_4CA690 after sub_4CB610(+4CB810)",
    0xCA659: "sub_4CA640+0x19: sub_510B60(16) kind-5 helper",
    0xCA6E8: "sub_4CA6D0+0x18: sub_510B60(16) kind-5 helper",
    0xCAC00: "sub_4CAB80+0x180: sub_510B60(192) quad block",
    0xCB5C2: "sub_4CB3E0+0x1e2: sub_510B60(192) quad block",
    0xCB7D6: "sub_4CB610+0x1c6: sub_510B60(192) quad block",
    0xCBBEA: "sub_4CB810+0x3da: sub_510B60(192) ring quad block",
    0xCCB98: "sub_4CBCF0+0xea8: sub_510B60(192) quad block",
    0xCCEDD: "sub_4CCCF0+0x1ed: sub_510B60(192) quad block",
    0xCD1C1: "sub_4CD190+0x31: sub_510B60(192) quad block",
    0xE715A: "sub_4E6F80+0x1da: sub_510B60(192) quad block",
    0x126EC8: "sub_526DC0+0x108: sub_510B60(192) quad block",
    0x1291C7: "sub_528D40+0x387: sub_510B60(192) quad block",
    0x14379E: "sub_543640+0x15e: sub_510B60(192) quad block",
}


def _image_base(stats: dict) -> int:
    try:
        return int(stats["modules"]["nfs4"]["base"], 16)
    except Exception:
        return 0


def _resolve(rva: int | None, starts, funcs, base: int) -> str:
    if rva is None:
        return "UNKNOWN"
    fn = am.resolve_rva(rva, starts, funcs, base)
    if not fn:
        return "nfs4.exe+0x%x" % rva
    txt = "%s+0x%x (0x%x)" % (fn["name"], fn["offset"], fn["ea"])
    note = CALLSITE_NOTES.get(rva)
    if note:
        txt += " [" + note + "]"
    return txt


def _split_chain(chain: str) -> list[str]:
    return [p.strip() for p in chain.split(" <- ") if p.strip()]


def build_report2(stats: dict, starts, funcs) -> tuple[str, dict]:
    base = _image_base(stats)
    flush = stats.get("flush") or {}
    alloc = stats.get("alloc") or {}

    # --- chain+state hits -------------------------------------------------
    chain_rows = []
    for key, count in (flush.get("hitByChainState") or {}).items():
        try:
            chain, s1_s, kind = key.rsplit("|", 2)
            s1 = int(s1_s)
        except Exception:
            continue
        frames = []
        for fr in _split_chain(chain):
            try:
                fn, rvs = fr.rsplit("@", 1)
                rva = int(rvs, 16)
            except Exception:
                frames.append({"raw": fr})
                continue
            frames.append({"frame": fr, "fn": fn, "rva": rva,
                           "resolved": _resolve(rva, starts, funcs, base)})
        chain_rows.append({"chain": chain, "state1": s1, "kind": kind,
                           "hits": int(count), "frames": frames})
    chain_rows.sort(key=lambda r: (-r["hits"], r["state1"], r["kind"], r["chain"]))

    # --- list heads -------------------------------------------------------
    list_rows = []
    for key, count in (flush.get("hitByListHead") or {}).items():
        try:
            head, s1_s, kind = key.rsplit("|", 2)
            s1 = int(s1_s)
        except Exception:
            continue
        list_rows.append({"listHead": head, "state1": s1, "kind": kind,
                          "hits": int(count)})
    list_rows.sort(key=lambda r: (-r["hits"], r["state1"], r["kind"]))

    # --- allocator callers ------------------------------------------------
    alloc_rows = []
    for rva_s, count in (alloc.get("byCaller") or {}).items():
        try:
            rva = int(rva_s, 16) if rva_s != "null" else None
        except Exception:
            rva = None
        alloc_rows.append({"rva": ("0x%x" % rva) if rva is not None else rva_s,
                           "calls": int(count), "resolved": _resolve(rva, starts, funcs, base)})
    alloc_rows.sort(key=lambda r: -r["calls"])

    alloc_size_rows = []
    for key, count in (alloc.get("byCallerSize") or {}).items():
        rva_s, _, size_s = key.partition("|")
        try:
            rva = int(rva_s, 16) if rva_s != "null" else None
            size = int(size_s)
        except Exception:
            continue
        alloc_size_rows.append({"rva": rva_s, "size": size, "calls": int(count),
                                "resolved": _resolve(rva, starts, funcs, base)})
    alloc_size_rows.sort(key=lambda r: -r["calls"])

    # --- target descriptor node -> allocation caller ---------------------
    node_rows = []
    for key, count in (alloc.get("nodeHits") or {}).items():
        try:
            rva_s, s1_s, kind = key.rsplit("|", 2)
            rva = int(rva_s, 16) if rva_s != "null" else None
            s1 = int(s1_s)
        except Exception:
            continue
        node_rows.append({"rva": rva_s, "state1": s1, "kind": kind,
                          "hits": int(count), "resolved": _resolve(rva, starts, funcs, base)})
    node_rows.sort(key=lambda r: (-r["hits"], r["state1"], r["kind"], r["rva"]))

    # --- origin samples: first list nodes + backtrace --------------------
    origin_samples = []
    for s in flush.get("originSamples") or []:
        nodes = s.get("listNodes") or []
        summary_nodes = []
        for n in nodes[:10]:
            summary_nodes.append({"addr": n.get("addr"), "kind": n.get("kind"),
                                  "flags": n.get("flags"), "texRec": n.get("texRec"),
                                  "texHandle": n.get("texHandle")})
        try:
            s_rva = int(s["retRvaHex"], 16) if s.get("retRvaHex") else None
        except Exception:
            s_rva = None
        origin_samples.append({
            "seq": s.get("seq"), "tick": s.get("tick"), "fn": s.get("fn"),
            "ret": s.get("ret"), "retRvaHex": s.get("retRvaHex"),
            "resolved": _resolve(s_rva, starts, funcs, base),
            "listHead": s.get("listHeadHex"), "viewPtr": s.get("viewPtr"),
            "chain": s.get("chain"), "nodes": summary_nodes,
            "bt": am._bt_chain(s.get("backtrace"), starts, funcs, base, limit=8),
        })

    out = {
        "module_base": hex(base),
        "total_hits": stats.get("totalHits"),
        "targets": stats.get("targets"),
        "window": [stats.get("windowMin"), stats.get("windowMax")],
        "flush": {
            "entries": flush.get("entries"), "origins": flush.get("origins"),
            "samples": len(flush.get("originSamples") or []),
            "maxDepth": flush.get("maxDepth"), "stackErrors": flush.get("stackErrors"),
            "hooksInstalled": flush.get("hooksInstalled"),
        },
        "chain_rows": chain_rows,
        "list_rows": list_rows[:200],
        "list_heads_total": len(list_rows),
        "alloc": {
            "calls": alloc.get("calls"), "ok": alloc.get("ok"),
            "failures": alloc.get("failures"), "ptrCount": alloc.get("ptrCount"),
            "nodeLookups": alloc.get("nodeLookups"), "nodeMiss": alloc.get("nodeMiss"),
            "nodeStale": alloc.get("nodeStale"),
            "nodeReadErrors": alloc.get("nodeReadErrors"),
        },
        "alloc_rows": alloc_rows,
        "alloc_size_rows": alloc_size_rows,
        "node_rows": node_rows,
        "origin_samples": origin_samples,
    }

    md = []
    md.append("# Round 668 markcaller2 — flush origin / allocator attribution\n")
    md.append("- total_hits: %s, targets: %s, window: %s, nfs4 base: %s" % (
        out["total_hits"], out["targets"], out["window"], out["module_base"]))
    md.append("- flush entries: %s, origins: %s, samples: %s, maxDepth: %s, stackErrors: %s, hooksInstalled: %s" % (
        out["flush"]["entries"], len(out["flush"]["origins"] or {}), out["flush"]["samples"],
        out["flush"]["maxDepth"], out["flush"]["stackErrors"], out["flush"]["hooksInstalled"]))
    md.append("- alloc calls: %s, ok: %s, ptrCount: %s, nodeLookups: %s, nodeMiss: %s, nodeStale: %s, nodeReadErrors: %s\n" % (
        out["alloc"]["calls"], out["alloc"]["ok"], out["alloc"]["ptrCount"],
        out["alloc"]["nodeLookups"], out["alloc"]["nodeMiss"], out["alloc"]["nodeStale"],
        out["alloc"]["nodeReadErrors"]))

    md.append("## 1. target hits by active flush chain (innermost -> outermost)\n")
    md.append("| hits | state1 | kind | chain (entered fn@return callsite) |")
    md.append("|---:|---:|---|---|")
    for r in chain_rows[:60]:
        frames = " <- ".join(
            (f.get("resolved") or f.get("raw") or "") for f in r["frames"])
        md.append("| %d | %d | %s | %s |" % (r["hits"], r["state1"], r["kind"],
                                               frames.replace("|", "/")))
    md.append("")

    md.append("## 2. target hits by descriptor list head\n")
    md.append("| hits | state1 | kind | listHead |")
    md.append("|---:|---:|---|---|")
    for r in list_rows[:30]:
        md.append("| %d | %d | %s | %s |" % (r["hits"], r["state1"], r["kind"], r["listHead"]))
    md.append("\n(list_heads_total=%d)\n" % out["list_heads_total"])

    md.append("## 3. sub_510B60 bump allocations by caller return address\n")
    md.append("| allocations | caller RVA | resolved (callee function + offset) |")
    md.append("|---:|---|---|")
    for r in alloc_rows:
        md.append("| %d | %s | %s |" % (r["calls"], r["rva"], r["resolved"]))
    md.append("")
    md.append("### callers by allocation size\n")
    md.append("| allocations | caller RVA | size | resolved |")
    md.append("|---:|---|---:|---|")
    for r in alloc_size_rows[:40]:
        md.append("| %d | %s | %d | %s |" % (r["calls"], r["rva"], r["size"], r["resolved"]))
    md.append("")

    md.append("## 4. target descriptor nodes matched to their allocation call site\n")
    md.append("| hits | state1 | kind | alloc caller RVA | resolved (producer alloc site) |")
    md.append("|---:|---:|---|---|---|")
    for r in node_rows:
        md.append("| %d | %d | %s | %s | %s |" % (r["hits"], r["state1"], r["kind"],
                                                   r["rva"], r["resolved"]))
    if not node_rows:
        md.append("| 0 | - | - | - | (no node match; see alloc counters) |")
    md.append("")

    md.append("## 5. origin samples (first occurrences): list nodes + backtrace\n")
    md.append("| seq | tick | fn@ret | resolved callsite | listHead | first nodes (addr kind flags texHandle) | backtrace |")
    md.append("|---:|---:|---|---|---|---|---|")
    for s in origin_samples:
        nodes = "; ".join("%s k=%s f=%s t=%s" % (n.get("addr"), n.get("kind"),
                                                  n.get("flags"), n.get("texHandle"))
                          for n in s["nodes"][:6])
        md.append("| %s | %s | %s@%s | %s | %s | %s | %s |" % (
            s.get("seq"), s.get("tick"), s.get("fn"), s.get("retRvaHex"),
            (s.get("resolved") or "").replace("|", "/"), s.get("listHead"),
            nodes.replace("|", "/"), (s.get("bt") or "").replace("|", "/")))
    md.append("")
    return "\n".join(md), out


def selftest() -> int:
    stats = {
        "modules": {"nfs4": {"name": "nfs4.exe", "base": "0x400000", "size": 0x200000}},
        "targets": [4098, 4104], "windowMin": 440, "windowMax": 460,
        "totalHits": 5,
        "flush": {
            "entries": 3, "hooksInstalled": 5, "maxDepth": 3, "stackErrors": 0,
            "origins": {"46C970@0x110cb4": 2, "510C90@0xca6b7": 1},
            "hitByChainState": {"46C970@0x110cb4 <- 510C90@0xca6b7 <- 4CA690@0xcd519|4098|drawquad": 5},
            "hitByListHead": {"0x1234|4098|drawquad": 5},
            "originSamples": [],
        },
        "alloc": {"calls": 3, "ok": 2, "failures": 1, "ptrCount": 2,
                   "byCaller": {"0xcac00": 1, "0xcbbea": 1},
                   "byCallerSize": {"0xcac00|192": 1, "0xcbbea|192": 1},
                   "nodeHits": {"0xcbbea|4098|drawquad": 5},
                   "nodeMiss": 0, "nodeStale": 0, "nodeReadErrors": 0, "nodeLookups": 5},
    }
    fj = am._find_functions_json()
    starts, funcs = am.load_functions(fj)
    md, out = build_report2(stats, starts, funcs)
    assert out["chain_rows"][0]["hits"] == 5
    assert len(out["node_rows"]) == 1
    assert out["node_rows"][0]["resolved"].startswith("sub_")
    if funcs:
        assert "sub_4CB810" in out["node_rows"][0]["resolved"], out["node_rows"]
        assert "sub_4CA690" in md, md
        print("selftest: flush chain + allocator node attribution resolve OK")
    else:
        print("selftest: parsing OK (functions.json missing; name resolution skipped)")
    print(md[:2000])
    return 0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("raw", nargs="?", type=Path, help="markcaller_raw.json (round668)")
    ap.add_argument("--functions-json", type=Path, default=None)
    ap.add_argument("--write-md", type=Path, default=None)
    ap.add_argument("--write-json", type=Path, default=None)
    ap.add_argument("--selftest", action="store_true")
    args = ap.parse_args()
    if args.selftest:
        return selftest()
    if not args.raw:
        ap.error("raw JSON required (or --selftest)")
    stats = json.loads(args.raw.read_text(encoding="utf-8"))
    fj = args.functions_json or am._find_functions_json()
    starts, funcs = am.load_functions(fj)
    md, out = build_report2(stats, starts, funcs)
    if args.write_md:
        args.write_md.parent.mkdir(parents=True, exist_ok=True)
        args.write_md.write_text(md, encoding="utf-8")
    if args.write_json:
        args.write_json.parent.mkdir(parents=True, exist_ok=True)
        args.write_json.write_text(json.dumps(out, indent=1, ensure_ascii=False), encoding="utf-8")
    print(md)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
