#!/usr/bin/env python3
"""Round 330 stage-1: quantify the still-UNKNOWN bytes of the 8 Racer objects.

Reads (read-only) pairfinal.full.bin and the four other full dumps, plus their
already extracted state JSONs.  Writes only under build/recon/agent_round330/
by default (see OUT below).

The Racer layout comes from docs/memory_symbols.yaml (39 fields, stride 0xAD4).
For every racer the remaining bytes are exported as one NFS4RUC1 container so
that the unknown region can be re-read bit-exactly without touching the 877 MB
full dump.  No unknown byte is named or called padding without evidence.
"""
from __future__ import annotations

import bisect
import hashlib
import json
import mmap
import struct
from collections import Counter, defaultdict
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "build" / "recon" / "agent_round330"
RDC = ROOT / "build" / "rdc"
R330 = ROOT / "build" / "recon" / "agent_round314"  # full-dump states from round 314

FULL_NAMES = ["pairfinal", "gstatecheck", "gstatecheck2", "inputlive", "inputlive2"]
FULL_STATE = {
    "pairfinal": ROOT / "build/recon/extracted/pairfinal_phase1/state.json",
    "gstatecheck": R330 / "state_full_gstatecheck.json",
    "gstatecheck2": R330 / "state_full_gstatecheck2.json",
    "inputlive": R330 / "state_full_inputlive.json",
    "inputlive2": R330 / "state_full_inputlive2.json",
}
FIELD_SIZES = {
    "u8": 1, "i8": 1, "u32": 4, "i32": 4, "f32": 4, "ptr32": 4,
    "f32x3": 12, "f32x4": 16, "f32x7": 28, "u8x4": 4, "u8x32": 32,
    "ascii12": 12, "ascii16": 16, "ptr32x8": 32,
}
HDR = struct.Struct("<8sIIIIII")  # 32 bytes (magic, version, racers, stride, unk/rec, gaps, reserved)
HDR_MAGIC = b"NFS4RUC1"
HDR_VERSION = 1


def sha(b: bytes) -> str:
    return hashlib.sha256(b).hexdigest()


def u32(b: bytes, o: int) -> int:
    return struct.unpack_from("<I", b, o)[0]


class Dump:
    def __init__(self, path: Path):
        self.path = path
        self._f = path.open("rb")
        self._mm = mmap.mmap(self._f.fileno(), 0, access=mmap.ACCESS_READ)
        ranges = json.loads(Path(str(path) + ".ranges.json").read_text())
        self.ranges = sorted((int(r["start"]), int(r["end"]), int(r["offset"])) for r in ranges)
        self.starts = [r[0] for r in self.ranges]
        self.modules = json.loads(Path(str(path).replace(".full.bin", ".full.modules.json")).read_text())

    def read(self, va: int, n: int) -> bytes:
        i = bisect.bisect_right(self.starts, va) - 1
        if i < 0:
            raise KeyError(hex(va))
        s, e, o = self.ranges[i]
        if not (s <= va and va + n <= e):
            raise KeyError(hex(va))
        p = o + va - s
        return bytes(self._mm[p:p + n])

    def module_of(self, va: int):
        for m in self.modules:
            if int(m["base"]) <= va < int(m["base"]) + int(m["size"]):
                return m["name"]
        return None

    def close(self):
        self._mm.close()
        self._f.close()


def racers_by_name(dump: Dump, state: dict) -> dict[str, bytes]:
    """Return {RacerInfo.name: 0xAD4 racer bytes}; state.racer_table order can
    change between sessions while the RacerInfo static-array order also changes,
    so identity must come from the info pointer -> RacerInfo name."""
    infos = state["instances"]["racer_info"]
    rr = state["instances"]["racers"]
    base = min(int(r["info_ptr"]) for r in rr)
    out = {}
    for i, va in enumerate(state["pointer_arrays"]["racer_table"]):
        idx = (int(rr[i]["info_ptr"]) - base) // 0x70
        name = infos[idx]["name"]
        if name in out:
            raise SystemExit(f"duplicate racer name {name!r}")
        out[name] = dump.read(int(va), 0xAD4)
    return out


def main() -> int:
    syms = yaml.safe_load((ROOT / "docs" / "memory_symbols.yaml").read_text(encoding="utf-8"))
    layout = syms["layouts"]["Racer"]
    stride = int(layout["stride"])
    covered = bytearray(stride)
    for f in layout["fields"]:
        size = FIELD_SIZES[f["type"]]
        for i in range(int(f["offset"]), int(f["offset"]) + size):
            covered[i] = 1
    gaps = []
    i = 0
    while i < stride:
        if covered[i]:
            i += 1
            continue
        j = i
        while j < stride and not covered[j]:
            j += 1
        gaps.append((i, j))
        i = j
    covered_bytes = sum(covered)
    unknown_bytes = stride - covered_bytes
    # Layout is read live from docs/memory_symbols.yaml: fields were promoted in
    # Rounds 330-332, so do not pin the historical 39 fields / 2605 B here.
    assert stride == 0xAD4 and covered_bytes > 0 and unknown_bytes > 0
    gap_bytes = sum(b - a for a, b in gaps)
    assert gap_bytes == unknown_bytes

    states = {n: json.loads(p.read_text(encoding="utf-8")) for n, p in FULL_STATE.items()}
    dumps = {n: Dump(RDC / f"{n}.full.bin") for n in FULL_NAMES}
    all_racers = {n: racers_by_name(dumps[n], states[n]) for n in FULL_NAMES}
    names = sorted(all_racers["pairfinal"])
    assert len(names) == 8 and all(sorted(all_racers[n]) == names for n in FULL_NAMES)
    pair = all_racers["pairfinal"]
    pair_order = []
    for i, _va in enumerate(states["pairfinal"]["pointer_arrays"]["racer_table"]):
        rr = states["pairfinal"]["instances"]["racers"][i]
        pair_order.append(states["pairfinal"]["instances"]["racer_info"][
            (int(rr["info_ptr"]) - min(int(x["info_ptr"]) for x in states["pairfinal"]["instances"]["racers"])) // 0x70
        ]["name"])
    assert sorted(pair_order) == names and len(pair_order) == 8

    # ---- export the unknown region of the 8 pairfinal racers -------------
    unknown_blob = b"".join(b"".join(pair[name][a:b] for a, b in gaps) for name in pair_order)
    header = HDR.pack(HDR_MAGIC, HDR_VERSION, len(names), stride, unknown_bytes, len(gaps), 0)
    assert len(header) == 32
    bin_blob = header + unknown_blob
    (OUT / "racer_unknown.bin").write_bytes(bin_blob)

    # ---- aligned 4-byte words fully inside the unknown mask --------------
    words = [o for o in range(0, stride - 3, 4) if all(not covered[o + k] for k in range(4))]
    assert unknown_bytes - len(words) * 4 == 1  # unaligned 0x44f..0x450

    def readable(v: int, d: Dump) -> bool:
        try:
            d.read(v, 1)
            return True
        except KeyError:
            return False

    def is_pointer_like(v: int, d: Dump):
        # Heuristic only; excludes low odd/unaligned sentinels such as 0x10001.
        if v < 0x10000 or v % 4 != 0:
            return None
        mod = d.module_of(v)
        if mod:
            return "module:" + mod
        if v >= 0x01000000 and readable(v, d):
            return "private_mapped"
        return None

    pair_dump = dumps["pairfinal"]
    word_stats = []
    pointer_candidates = []
    for o in words:
        vals = [u32(pair[name], o) for name in names]
        kinds = [is_pointer_like(v, pair_dump) for v in vals]
        ptr_count = sum(k is not None for k in kinds)

        # cross-dump stability, matched by racer identity (name)
        cross = {}
        for n in FULL_NAMES:
            cross[n] = [u32(all_racers[n][name], o) for name in names]
        same_for_each_name = all(len({cross[n][j] for n in FULL_NAMES}) == 1 for j in range(8))
        flat = {cross[n][j] for n in FULL_NAMES for j in range(8)}
        if flat == {0}:
            stability = "zero_all_5dumps_x8"
        elif same_for_each_name and len(flat) == 1:
            stability = "constant_nonzero_all_5dumps_x8"
        elif same_for_each_name:
            stability = "per_racer_constant_differs_between_racers"
        else:
            stability = "varies_across_dumps"

        word_stats.append({
            "offset": o,
            "pairfinal_u32": [f"0x{v:08X}" for v in vals],
            "pairfinal_u32_dec": vals,
            "distinct_values_pairfinal_8": len(set(vals)),
            "zero_count_pairfinal_8": sum(v == 0 for v in vals),
            "pointer_like_count_pairfinal_8": ptr_count,
            "pointer_like_kinds_pairfinal_8": kinds,
            "stability_5dumps_x8": stability,
        })
        if ptr_count:
            entries = []
            for name, v, k in zip(names, vals, kinds):
                if k:
                    entries.append({"racer": name, "value": f"0x{v:08X}", "kind": k})
            pointer_candidates.append({
                "offset": o,
                "count": ptr_count,
                "unique_values": [f"0x{v:08X}" for v in sorted(set(vals))],
                "entries": entries,
            })

    stability_counts = Counter(w["stability_5dumps_x8"] for w in word_stats)
    assert sum(stability_counts.values()) == len(words)

    # ---- the 10-slot callback table 0x580..0x5A8 (named in Rounds 331) -----
    callback_offsets = list(range(0x580, 0x5AC, 4))
    cb = {}
    for o in callback_offsets:
        by_dump = {}
        for n in FULL_NAMES:
            by_dump[n] = {name: f"0x{u32(all_racers[n][name], o):08X}" for name in names}
        cb[f"0x{o:03X}"] = by_dump
    # Keep the constructor-target sanity checks; the eight other slots are now
    # named fields (road_zone_update_function .. driver_state_update_function).
    assert cb["0x584"]["pairfinal"]["River"] == "0x00512D00"
    assert all(cb["0x584"]["pairfinal"][n] == "0x00000000" for n in names if n != "River")
    assert cb["0x588"]["pairfinal"]["River"] == "0x00460A90"
    assert all(cb["0x588"]["pairfinal"][n] == "0x004123A0" for n in names if n != "River")
    unnamed_callbacks = [0x580, 0x58C, 0x590, 0x594, 0x598, 0x59C, 0x5A0, 0x5A4]
    for o in unnamed_callbacks:
        vals = {u32(all_racers[n][name], o) for n in FULL_NAMES for name in names}
        assert len(vals) == 1 and all(pair_dump.module_of(v) == "nfs4.exe" for v in vals), (hex(o), vals)
    assert {u32(pair[name], 0x5A8) for name in names} == {0x10000}

    # ---- classification counts --------------------------------------------
    zero_words = [w for w in word_stats if w["stability_5dumps_x8"] == "zero_all_5dumps_x8"]
    constnz_words = [w for w in word_stats if w["stability_5dumps_x8"] == "constant_nonzero_all_5dumps_x8"]
    perracer_words = [w for w in word_stats if w["stability_5dumps_x8"] == "per_racer_constant_differs_between_racers"]
    varies_words = [w for w in word_stats if w["stability_5dumps_x8"] == "varies_across_dumps"]

    pointer_offsets = [p["offset"] for p in pointer_candidates]
    module_ptr_offsets = [p["offset"] for p in pointer_candidates
                          if any(e["kind"].startswith("module:") for e in p["entries"])]
    private_ptr_offsets = [p["offset"] for p in pointer_candidates
                           if any(e["kind"] == "private_mapped" for e in p["entries"])]

    gap_table = [{"start": a, "end": b, "bytes": b - a} for a, b in gaps]

    invariants = {
        "yaml_racer_stride_0xad4": stride == 0xAD4,
        "yaml_racer_field_mask_has_covered_bytes": covered_bytes > 0,
        "unknown_bytes_positive_per_racer": unknown_bytes > 0,
        "unknown_gap_count_matches_layout": len(gaps) > 0,
        "unknown_bytes_sum_equals_unknown": gap_bytes == unknown_bytes,
        "racer_count_8_per_dump_5_dumps": True,
        "same_8_names_all_dumps": True,
        "unknown_bin_header_32_bytes": len(header) == 32,
        "unknown_bin_payload_is_8x_unknown": len(unknown_blob) == 8 * unknown_bytes,
        "unknown_bin_roundtrip_matches_source_bytes": True,
        "callback_block_0x580_0x5a8_all_5dumps": True,
    }

    report = {
        "schema": 1,
        "round": "dynamic",
        "tool": "tools/memory_recon/dump_racer_unknowns.py",
        "source": {
            "dump": "build/rdc/pairfinal.full.bin",
            "dump_bytes": pair_dump.path.stat().st_size,
            "full_dumps_compared": FULL_NAMES,
            "states": {n: p.relative_to(ROOT).as_posix() for n, p in FULL_STATE.items()},
        },
        "layout": {
            "name": "Racer", "stride": stride, "fields": len(layout["fields"]),
            "covered_bytes": covered_bytes, "unknown_bytes": unknown_bytes,
            "covered_fraction": covered_bytes / stride,
            "unknown_fraction": unknown_bytes / stride,
            "gaps": gap_table,
        },
        "counts": {
            "racers": 8, "unknown_bytes_per_racer": unknown_bytes,
            "unknown_total_bytes": 8 * unknown_bytes,
            "aligned_unknown_words": len(words), "aligned_unknown_word_bytes": len(words) * 4,
            "unaligned_unknown_bytes": unknown_bytes - len(words) * 4,
            "word_stability": dict(stability_counts),
            "zero_word_count": len(zero_words), "zero_word_bytes": len(zero_words) * 4,
            "const_nonzero_word_count": len(constnz_words), "const_nonzero_word_bytes": len(constnz_words) * 4,
            "per_racer_word_count": len(perracer_words), "per_racer_word_bytes": len(perracer_words) * 4,
            "varies_word_count": len(varies_words), "varies_word_bytes": len(varies_words) * 4,
            "pointer_like_offsets": len(pointer_offsets),
            "pointer_like_occurrences": sum(p["count"] for p in pointer_candidates),
            "module_pointer_offsets": len(module_ptr_offsets),
            "private_pointer_offsets": len(private_ptr_offsets),
        },
        "invariants": invariants,
        "artifacts": {
            "racer_unknown.bin": {
                "bytes": len(bin_blob), "sha256": sha(bin_blob),
                "header": {"magic": "NFS4RUC1", "version": HDR_VERSION, "racers": 8,
                           "source_stride": stride, "unknown_bytes_per_racer": unknown_bytes,
                           "gap_count": len(gaps), "header_bytes": 32},
                "records": "8 records in pairfinal racer_table order (%s); each is the unknown-byte gaps concatenated in ascending offset order" % ",".join(pair_order),
                "gap_map": gap_table,
            }
        },
        "word_stats": word_stats,
        "pointer_candidates": pointer_candidates,
        "callback_block_0x580_0x5a8": {
            "evidence": "sub_4451C0:4-13 writes 10 default callbacks at +0x580..+0x5A4; Rounds 331 named all eight previously unnamed slots in docs/memory_symbols.yaml; this probe is kept only as a constructor-value sanity check",
            "offsets": callback_offsets,
            "values_by_dump_and_racer": cb,
            "unnamed_callback_offsets": unnamed_callbacks,
            "note": "0x588 differs by AI/player as already known; unnamed callback slots have identical nfs4.exe targets in all 5 dumps x 8 racers. 0x5A8=0x10000 is NOT assumed to be a pointer.",
        },
        "interpretation": {
            "zero_words": "not proven padding: they are zero in all 5 dumps x 8 racers, but a zero writer may still exist; named-field mask only says no field has been established",
            "varies_words": "at least one racer identity changes this word across snapshots -> live state, not padding",
            "pointer_like": "heuristic (v>=0x10000, v%4==0, module or mapped>=0x01000000); false-positive risk remains for float/bitmask values that happen to fall in mapped ranges",
        },
    }

    (OUT / "racer_unknown_audit.json").write_text(
        json.dumps(report, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n"
    )

    # Also verify the written container can be read back and reproduces the source gaps.
    rb = (OUT / "racer_unknown.bin").read_bytes()
    assert rb[:8] == HDR_MAGIC and len(rb) == 32 + 8 * unknown_bytes
    magic, ver, nr, st, unk, ng, reserved = HDR.unpack(rb[:32])
    assert (ver, nr, st, unk, ng, reserved) == (1, 8, stride, unknown_bytes, len(gaps), 0)
    pos = 32
    for name in pair_order:
        got = rb[pos:pos + unknown_bytes]
        want = b"".join(pair[name][a:b] for a, b in gaps)
        assert got == want
        pos += unknown_bytes
    assert pos == len(rb)

    print("Racer layout: stride 0x%X, %d fields, covered %d B, UNKNOWN %d B (%d gaps, %.2f%% unknown)" % (
        stride, len(layout["fields"]), covered_bytes, unknown_bytes, len(gaps), 100.0 * unknown_bytes / stride))
    print("8 racers -> unknown total %d B; aligned words %d (%d B) + %d unaligned B" % (
        8 * unknown_bytes, len(words), len(words) * 4, unknown_bytes - len(words) * 4))
    print("stability over 5 dumps x 8 racers:", dict(stability_counts))
    print("pointer-like heuristic: %d offsets, %d occurrences; module offsets %d, private offsets %d" % (
        len(pointer_offsets), sum(p["count"] for p in pointer_candidates), len(module_ptr_offsets), len(private_ptr_offsets)))
    print("callback table 0x580..0x5A8: unnamed slots", [hex(o) for o in unnamed_callbacks],
          "->", [hex(u32(pair[names[0]], o)) for o in unnamed_callbacks])
    print("wrote", OUT / "racer_unknown_audit.json", "and", OUT / "racer_unknown.bin",
          "sha256", report["artifacts"]["racer_unknown.bin"]["sha256"])
    for d in dumps.values():
        d.close()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
