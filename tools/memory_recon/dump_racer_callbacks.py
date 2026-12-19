#!/usr/bin/env python3
"""Dump the two runtime task schedulers holding Racer callbacks (round 331).

The Racer object has a 10-slot function-pointer table at 0x580..0x5A8.  At race
setup `sub_445560` registers the per-racer callbacks (arg = racer pointer) into
two sorted task lists (`dword_853B94`, `dword_853B90`); `sub_445C30` removes
them.  `sub_5194F0` invokes each entry as  callback(entry.arg)  (the arg is put
in EAX; see IDA disassembly), and `sub_51BBE0` calls:

  * list 0x853B94 only when (sim_tick & 1) == 0  (every 2nd tick)
  * list 0x853B90 on every tick

This tool reads the two lists from a full dump + state JSON and emits the
observed {priority, callback, arg} entries, the callback-field values of the 8
racers, and the derived (offset -> scheduler/priority) map.  It does not rely
on hard-coded scheduler contents for the output; verification against expected
targets is done by the caller / test.

Usage:
  python tools/memory_recon/dump_racer_callbacks.py build/rdc/pairfinal.full.bin \
      --state build/recon/extracted/pairfinal_phase1/state.json \
      --out build/recon/agent_round331/callbacks_pairfinal.json
"""
from __future__ import annotations

import argparse
import bisect
import hashlib
import json
import mmap
import struct
from pathlib import Path

IDA_BASE = 0x400000
SCHED_A = 0x853B94
SCHED_B = 0x853B90
CALLBACK_OFFSETS = [0x580, 0x584, 0x588, 0x58C, 0x590, 0x594, 0x598, 0x59C, 0x5A0, 0x5A4]
RACER_STRIDE = 0xAD4


def sha(b: bytes) -> str:
    return hashlib.sha256(b).hexdigest()


def file_sha256(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


class Dump:
    def __init__(self, path: Path):
        self.path = path
        self._f = path.open("rb")
        self._mm = mmap.mmap(self._f.fileno(), 0, access=mmap.ACCESS_READ)
        ranges = json.loads(Path(str(path) + ".ranges.json").read_text())
        self.ranges = sorted((int(r["start"]), int(r["end"]), int(r["offset"])) for r in ranges)
        self.starts = [r[0] for r in self.ranges]

    def read(self, va: int, n: int) -> bytes:
        i = bisect.bisect_right(self.starts, va) - 1
        if i < 0:
            raise KeyError(hex(va))
        s, e, o = self.ranges[i]
        if not (s <= va and va + n <= e):
            raise KeyError(hex(va))
        p = o + va - s
        return bytes(self._mm[p:p + n])

    def close(self):
        self._mm.close()
        self._f.close()


def parse_scheduler(dump: Dump, va: int) -> dict:
    ptr = struct.unpack("<I", dump.read(va, 4))[0]
    if ptr == 0:
        return {"va": f"0x{va:08X}", "list_ptr": None, "capacity": 0, "count": 0, "entries": []}
    capacity, count = struct.unpack("<II", dump.read(ptr, 8))
    entries = []
    for i in range(count):
        priority, callback, arg = struct.unpack("<III", dump.read(ptr + 8 + 16 * i, 12))
        entries.append({
            "index": i, "priority": priority,
            "callback": f"0x{callback:08X}", "callback_u32": callback,
            "arg": f"0x{arg:08X}", "arg_u32": arg,
        })
    return {
        "va": f"0x{va:08X}", "list_ptr": f"0x{ptr:08X}",
        "capacity": capacity, "count": count, "entries": entries,
    }


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("dump", type=Path)
    ap.add_argument("--state", type=Path, required=True)
    ap.add_argument("--out", type=Path, required=True)
    args = ap.parse_args()

    state = json.loads(args.state.read_text(encoding="utf-8"))
    module_base = int(state["module_base"])
    rel = lambda va: module_base + (va - IDA_BASE)
    dump = Dump(args.dump)
    racer_vas = [int(v) for v in state["pointer_arrays"]["racer_table"]]
    if len(racer_vas) != 8:
        raise SystemExit(f"expected 8 racers, got {len(racer_vas)}")
    racers = []
    for i, va in enumerate(racer_vas):
        raw = dump.read(va, RACER_STRIDE)
        vals = {f"0x{o:03X}": struct.unpack_from("<I", raw, o)[0] for o in CALLBACK_OFFSETS}
        racers.append({"index": i, "va": f"0x{va:08X}", "va_u32": va,
                       "callbacks": {k: f"0x{v:08X}" for k, v in vals.items()},
                       "callbacks_u32": vals,
                       "extra_0x5A8": f"0x{struct.unpack_from('<I', raw, 0x5A8)[0]:08X}",
                       "extra_0x5A8_u32": struct.unpack_from("<I", raw, 0x5A8)[0]})

    sched_a = parse_scheduler(dump, rel(SCHED_A))
    sched_b = parse_scheduler(dump, rel(SCHED_B))
    # Derive offset -> (scheduler, priority, registrations) by looking up each
    # Racer field value as a callback target with arg == that racer VA.
    mapping = {}
    for off in CALLBACK_OFFSETS:
        key = f"0x{off:03X}"
        per = []
        for r in racers:
            target = r["callbacks_u32"][key]
            where = []
            for sname, s in (("A_even_ticks", sched_a), ("B_every_tick", sched_b)):
                for e in s["entries"]:
                    if e["callback_u32"] == target and e["arg_u32"] == r["va_u32"]:
                        where.append({"scheduler": sname, "priority": e["priority"], "entry_index": e["index"]})
            per.append({"racer_index": r["index"], "racer_va": r["va"], "target": f"0x{target:08X}",
                        "registrations": where})
        mapping[key] = per

    out = {
        "schema": 1,
        "tool": "tools/memory_recon/dump_racer_callbacks.py",
        "input": {
            "dump": args.dump.as_posix(), "dump_bytes": args.dump.stat().st_size,
            "dump_sha256": file_sha256(args.dump),
            "state": args.state.as_posix(), "module_base": f"0x{module_base:08X}",
        },
        "scheduler_globals": {
            "A": {"va": f"0x{SCHED_A:08X}", "runs": "only when (dword_853B5C & 1) == 0; even sim ticks"},
            "B": {"va": f"0x{SCHED_B:08X}", "runs": "every tick"},
            "source": "sub_51BBE0; sub_5194F0 invokes callback with entry.arg in EAX; sub_519300 inserts sorted by priority; sub_5193E0 removes by (callback,arg)",
        },
        "racers": racers,
        "schedulers": {"A_even_ticks": sched_a, "B_every_tick": sched_b},
        "derived_callback_mapping": mapping,
    }
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(json.dumps(out, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")
    print(f"dump_racer_callbacks: A count={sched_a['count']} B count={sched_b['count']} -> {args.out}")
    dump.close()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
