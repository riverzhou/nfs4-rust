#!/usr/bin/env python3
"""Analyze a markcaller_raw.json produced by capture_markcaller.py.

Groups sampled marking draws by (state1, return address, draw kind), maps the
nfs4.exe RVA to the containing function using re/ida/out/functions.json, and
prints (or writes) a Markdown table with the recorded call stack.  Useful for
turning the dynamic return address into "decompile this function next".

Offline usage::

    python tools/memory_recon/analyze_markcaller.py \
        build/recon/round667/markcaller/markcaller_raw.json \
        --write-md build/recon/round667/markcaller/markcaller_callers.md

    python tools/memory_recon/analyze_markcaller.py --selftest
"""

from __future__ import annotations

import argparse
import bisect
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent


def _find_root() -> Path:
    for cand in [HERE] + list(HERE.parents):
        if (cand / "tools/memory_recon").is_dir() and (cand / "crates").is_dir():
            return cand
    return HERE.parents[1]


ROOT = _find_root()

# Functions whose call sites are thin pass-throughs, recovered during round666
# from decompiled code; only used to add a "look one frame up" hint.
WRAPPER_HINTS = {
    0x455C30: "thin drawquadmesh pass-through, called from 0x4EC520 (callgraph)",
    0x4549C0: "thin drawtrimesh wrapper (fog/z patch); 0 direct callers in callgraph",
    0x4D2960: "drawquadmesh helper, called from HUD-ish functions (0x4CFA30 etc.)",
}


def _find_functions_json() -> Path | None:
    cands = [
        ROOT / "re/ida/out/functions.json",
        Path.cwd() / "re/ida/out/functions.json",
    ]
    for p in cands:
        if p.exists():
            return p
    return None


def load_functions(path: Path | None) -> tuple[list[int], list[tuple[int, int, str]]]:
    funcs: list[tuple[int, int, str]] = []
    if path is None or not Path(path).exists():
        return [], funcs
    data = json.loads(Path(path).read_text(encoding="utf-8"))
    for it in data:
        ea = int(it.get("ea", 0))
        end = int(it.get("end", ea + it.get("size", 0)))
        name = str(it.get("name", ""))
        if ea:
            funcs.append((ea, end, name))
    funcs.sort()
    starts = [f[0] for f in funcs]
    return starts, funcs


def resolve_rva(rva: int, starts: list[int], funcs: list[tuple[int, int, str]],
                image_base: int = 0) -> dict | None:
    """Resolve an RVA using functions.json, whose `ea`/`end` are virtual addresses.

    The JS probe records ``ret - module base``; functions.json uses e.g.
    ``sub_46AFA0 @ 0x46afa0`` (image base 0x400000 already included), so add
    the module base before the lookup.
    """
    va = rva + image_base
    i = bisect.bisect_right(starts, va) - 1
    if i < 0:
        return None
    ea, end, name = funcs[i]
    if not (ea <= va < end):
        return None
    return {"ea": ea, "end": end, "name": name, "offset": va - ea}


def module_base_rva(ret: int, stats: dict) -> tuple[int | None, int | None]:
    """Return (module_base, rva) for an absolute return address."""
    try:
        base = int(stats["modules"]["nfs4"]["base"], 16)
        size = int(stats["modules"]["nfs4"]["size"])
    except Exception:
        return None, None
    if base <= ret < base + size:
        return base, ret - base
    if ret < 0x1000000:  # already an RVA (defensive)
        return 0, ret
    return base, ret - base


def group_samples(stats: dict) -> dict:
    """Group samples by (state1, retRva, kind).  Total hits come from counts."""
    groups: dict[str, dict] = {}
    nfs4base = None
    try:
        nfs4base = int(stats["modules"]["nfs4"]["base"], 16)
    except Exception:
        pass
    for key, total in (stats.get("counts") or {}).items():
        try:
            kind, ret_s, s1_s = key.split("|")
            s1 = int(s1_s)
            ret = int(ret_s, 16)
        except Exception:
            continue
        rva = ret - nfs4base if nfs4base is not None else None
        gk = "%s|%s|%s" % (kind, s1, ("0x%x" % rva) if rva is not None else ret_s)
        g = groups.setdefault(gk, {"kind": kind, "state1": s1, "ret": ret_s,
                                    "rva": rva, "total_hits": 0, "samples": []})
        g["total_hits"] += int(total)
    for sample in stats.get("samples") or []:
        try:
            kind = sample["kind"]
            s1 = int(sample["state1"])
            rva = sample.get("retRvaNum")
            if rva is None and nfs4base is not None and sample.get("ret"):
                rva = int(sample["ret"], 16) - nfs4base
            gk = "%s|%s|%s" % (kind, s1, ("0x%x" % rva) if rva is not None else sample.get("ret"))
        except Exception:
            continue
        g = groups.get(gk)
        if g is None:
            g = groups.setdefault(gk, {"kind": kind, "state1": s1,
                                        "ret": sample.get("ret"), "rva": rva,
                                        "total_hits": 0, "samples": []})
        g["samples"].append(sample)
    for g in groups.values():
        g["samples"].sort(key=lambda s: (s.get("tick") if s.get("tick") is not None else 1 << 30,
                                         s.get("timeMs", 0)))
    return groups


def _bt_chain(bt: dict | None, starts, funcs, image_base: int = 0,
              limit: int = 6) -> str:
    if not bt:
        return ""
    frames = bt.get("accurate") or []
    if len(frames) < 2:
        frames = bt.get("fuzzy") or frames
    parts = []
    for fr in frames[:limit * 2]:
        mod = (fr.get("module") or "").lower()
        rva = fr.get("rva")
        if rva is None:
            continue
        if mod == "nfs4.exe":
            fn = resolve_rva(rva, starts, funcs, image_base)
            if fn:
                parts.append("%s+0x%x" % (fn["name"], fn["offset"]))
            else:
                parts.append("nfs4.exe+0x%x" % rva)
        else:
            parts.append("%s+0x%x" % (fr.get("module"), rva))
        if len(parts) >= limit:
            break
    return " <- ".join(parts)


def build_report(stats: dict, starts, funcs) -> tuple[str, dict]:
    groups = group_samples(stats)
    try:
        image_base = int(stats["modules"]["nfs4"]["base"], 16)
    except Exception:
        image_base = 0
    rows = []
    for gk, g in groups.items():
        rva = g.get("rva")
        fn = resolve_rva(rva, starts, funcs, image_base) if rva is not None else None
        samples = g["samples"]
        first = samples[0] if samples else None
        chain = _bt_chain(first.get("backtrace") if first else None, starts, funcs,
                          image_base)
        hint = WRAPPER_HINTS.get(fn["ea"]) if fn else None
        geometry = (first or {}).get("geometry") or {}
        rows.append({
            "group": gk, "state1": g["state1"], "kind": g["kind"],
            "total_hits": g["total_hits"], "n_samples": len(samples),
            "ret": g["ret"], "rva": ("0x%x" % rva) if rva is not None else None,
            "function": fn,
            "first_sample_tick": (first or {}).get("tick"),
            "first_sample_argc": (first or {}).get("argc"),
            "first_sample_args": (first or {}).get("args"),
            "first_sample_count": geometry.get("count"),
            "first_sample_n_vertices": len(geometry.get("vertices") or []),
            "first_sample_vertex0": (geometry.get("vertices") or [None])[0],
            "backtrace_chain": chain,
            "wrapper_hint": hint,
        })
    rows.sort(key=lambda r: (-r["total_hits"], -r["n_samples"], r["state1"], r["kind"]))
    out = {
        "total_draw_calls": stats.get("totalDrawCalls"),
        "total_hits": stats.get("totalHits"),
        "errors": stats.get("errorCount"),
        "state_hist": stats.get("stateHist"),
        "targets": stats.get("targets"),
        "window": [stats.get("windowMin"), stats.get("windowMax")],
        "module_nfs4": (stats.get("modules") or {}).get("nfs4"),
        "rows": rows,
        "raw_samples_available": len(stats.get("samples") or []),
    }
    md = []
    md.append("# markcaller caller groups\n")
    md.append("- total_draw_calls: %s, total_hits: %s, errors: %s" % (
        out["total_draw_calls"], out["total_hits"], out["errors"]))
    md.append("- targets: %s, window: %s" % (out["targets"], out["window"]))
    md.append("- nfs4 module: %s\n" % out["module_nfs4"])
    md.append("| hits | state1 | kind | ret | RVA | function (ea..end) | first sample tick | h args / count / nverts | backtrace (nfs4 frames) |")
    md.append("|---:|---:|---|---|---|---|---:|---|---|")
    for r in rows:
        fn = r["function"]
        fntxt = ("%s (0x%x..0x%x, +0x%x)" % (fn["name"], fn["ea"], fn["end"], fn["offset"])) if fn else "UNKNOWN (not in functions.json)"
        chain = r["backtrace_chain"]
        if r.get("wrapper_hint"):
            chain = (chain + " | HINT: " + r["wrapper_hint"]) if chain else ("HINT: " + r["wrapper_hint"])
        v0 = r["first_sample_vertex0"]
        vtxt = ""
        if isinstance(v0, dict):
            vtxt = " (v0 x=%.2f y=%.2f z=%.4g rhw=%.4g)" % (
                v0.get("x", 0.0), v0.get("y", 0.0), v0.get("z", 0.0), v0.get("rhw", 0.0))
        md.append("| %d | %d | %s | %s | %s | %s | %s | argc=%s count=%s nverts=%s%s | %s |" % (
            r["total_hits"], r["state1"], r["kind"], r["ret"], r["rva"], fntxt,
            r["first_sample_tick"], r["first_sample_argc"], r["first_sample_count"],
            r["first_sample_n_vertices"], vtxt, chain.replace("|", "/")))
    md.append("")
    return "\n".join(md), out


def selftest() -> int:
    stats = {
        "modules": {"nfs4": {"name": "nfs4.exe", "base": "0x400000", "size": 0x200000}},
        "targets": [4098, 4104], "windowMin": 440, "windowMax": 460,
        "totalDrawCalls": 1234, "totalHits": 12, "errorCount": 0,
        "stateHist": {"4098": 3, "4104": 9},
        "counts": {"drawquadmesh|0x4d2960|4098": 8, "drawtrimesh|0x4549c0|4104": 4},
        "samples": [
            {"kind": "drawquadmesh", "state1": 4098, "ret": "0x4d2960", "retRvaNum": 0xd2960,
             "tick": 451, "argc": 3, "args": [1, 0x1000, 0x2000],
             "geometry": {"count": 1, "vertices": [{"x": 1.0, "y": 2.0, "z": 0.5, "rhw": 0.01}]},
             "backtrace": {"accurate": [
                 {"module": "nfs4.exe", "rva": 0xd2960},
                 {"module": "nfs4.exe", "rva": 0xcfa30}]}},
            {"kind": "drawtrimesh", "state1": 4104, "ret": "0x4549c0", "retRvaNum": 0x549c0,
             "tick": 451, "argc": 3, "args": [2, 0x1000, 0x2000],
             "geometry": {"count": 2, "vertices": []},
             "backtrace": {"accurate": [{"module": "nfs4.exe", "rva": 0x549c0}]}},
        ],
    }
    fj = _find_functions_json()
    starts, funcs = load_functions(fj)
    md, out = build_report(stats, starts, funcs)
    assert len(out["rows"]) == 2, out["rows"]
    by_state = {r["state1"]: r for r in out["rows"]}
    assert by_state[4098]["total_hits"] == 8
    assert by_state[4104]["total_hits"] == 4
    assert by_state[4098]["rva"] == "0xd2960"
    if funcs:
        assert by_state[4098]["function"]["name"] == "sub_4D2960", by_state[4098]["function"]
        assert "sub_4CFA30" in by_state[4098]["backtrace_chain"], by_state[4098]["backtrace_chain"]
        # Regression for the Round 667 run: the probe records real RVAs, while
        # functions.json stores VAs.  ret 0x46b319 -> RVA 0x6b319 -> sub_46AFA0.
        fn = resolve_rva(0x6b319, starts, funcs, 0x400000)
        assert fn and fn["name"] == "sub_46AFA0", fn
        print("selftest: grouped + resolved functions.json OK")
    else:
        print("selftest: grouped OK (functions.json not found; function-name lookup skipped)")
    print(md)
    return 0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("raw", nargs="?", type=Path, help="markcaller_raw.json")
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
    fj = args.functions_json or _find_functions_json()
    starts, funcs = load_functions(fj)
    md, out = build_report(stats, starts, funcs)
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
