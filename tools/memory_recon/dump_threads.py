#!/usr/bin/env python3
"""Extract the 32-bit TEB pages and thread-stack intervals found in a full dump.

`full_dump.py` does not call thread APIs, but the TEB32 pages are still present
in the dumped address space. A page is accepted as a TEB only when its own
`Self` field (+0x18) equals its VA and its `ClientId.UniqueProcess` (+0x20)
equals the dump PID. For pairfinal this finds 41 self-consistent TEB32 pages;
two are the main/CRT thread involved in dump_rng.py and all have a mapped
0x1000 page. Output `threads.json` + `threads.bin` (raw TEB pages, in VA order)
gives stage-1 coverage a byte-bounded thread-stack class.

Usage:
  python tools/memory_recon/dump_threads.py build/rdc/pairfinal.full.bin \
      --out build/recon/extracted/pairfinal_phase1/threads.json \
      --bin build/recon/extracted/pairfinal_phase1/threads.bin
"""
from __future__ import annotations

import argparse
import hashlib
import json
import mmap
import struct
from pathlib import Path


def find_sidecar(dump: Path, suffix: str) -> Path:
    for p in (Path(str(dump) + suffix), dump.with_suffix(suffix)):
        if p.is_file():
            return p
    raise SystemExit(f"missing {suffix} sidecar for {dump}")


class Reader:
    def __init__(self, dump: Path):
        self._f = dump.open("rb")
        self._mm = mmap.mmap(self._f.fileno(), 0, access=mmap.ACCESS_READ)
        self.ranges = sorted(
            (int(r["start"]), int(r["end"]), int(r["offset"]))
            for r in json.loads(find_sidecar(dump, ".ranges.json").read_text())
        )

    def read(self, va: int, n: int) -> bytes:
        for start, end, off in self.ranges:
            if start <= va and va + n <= end:
                p = off + (va - start)
                return self._mm[p : p + n]
        raise SystemExit(f"unmapped read 0x{va:08X}+0x{n:X}")

    def u32(self, va: int) -> int:
        return struct.unpack("<I", self.read(va, 4))[0]

    def u16(self, va: int) -> int:
        return struct.unpack("<H", self.read(va, 2))[0]

    def close(self) -> None:
        self._mm.close()
        self._f.close()


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("dump", type=Path)
    ap.add_argument("--out", type=Path, required=True)
    ap.add_argument("--bin", type=Path, default=None)
    args = ap.parse_args()

    meta = json.loads(find_sidecar(args.dump, ".meta.json").read_text())
    pid = int(meta["pid"])
    r = Reader(args.dump)
    candidates = []
    for start, end, off in r.ranges:
        va = (start + 0xFFF) & ~0xFFF
        while va + 0x30 <= end:
            p = off + va - start
            if (
                struct.unpack_from("<I", r._mm, p + 0x18)[0] == va
                and struct.unpack_from("<I", r._mm, p + 0x20)[0] == pid
            ):
                candidates.append(va)
            va += 0x1000

    tebs = []
    page_blob = bytearray()
    for va in sorted(candidates):
        page = r.read(va, 0x1000)  # all pairfinal TEB pages are fully mapped
        stack_limit = struct.unpack_from("<I", page, 0x08)[0]
        stack_base = struct.unpack_from("<I", page, 0x04)[0]
        tid = struct.unpack_from("<H", page, 0x24)[0]
        peb = struct.unpack_from("<I", page, 0x30)[0]
        tls_pointer = struct.unpack_from("<I", page, 0x2C)[0]
        slots = struct.unpack_from("<64I", page, 0xE10)
        if stack_base < stack_limit:
            raise SystemExit(f"invalid TEB stack 0x{va:08X}: base < limit")
        page_blob.extend(page)
        tebs.append(
            {
                "teb_va": f"0x{va:08X}",
                "thread_id": tid,
                "stack_base": f"0x{stack_base:08X}",
                "stack_limit": f"0x{stack_limit:08X}",
                "stack_bytes": stack_base - stack_limit,
                "peb_va": f"0x{peb:08X}",
                "tls_pointer": f"0x{tls_pointer:08X}",
                "tls_slots_nonzero": [
                    {"index": i, "value": f"0x{v:08X}"}
                    for i, v in enumerate(slots)
                    if v != 0
                ],
                "page_sha256": hashlib.sha256(page).hexdigest(),
            }
        )
    if not tebs:
        raise SystemExit("no TEB32 Self/PID-consistent pages found")

    # Stack intervals are disjoint in pairfinal; still merge defensively.
    intervals = sorted(
        (int(t["stack_limit"], 16), int(t["stack_base"], 16)) for t in tebs
    )
    merged: list[list[int]] = []
    for lo, hi in intervals:
        if merged and lo <= merged[-1][1]:
            merged[-1][1] = max(merged[-1][1], hi)
        else:
            merged.append([lo, hi])
    # Bytes of the thread-stack intervals that are present in the dump ranges.
    stack_in_dump = 0
    for lo, hi in merged:
        for start, end, _off in r.ranges:
            x = max(0, min(hi, end) - max(lo, start))
            stack_in_dump += x

    bin_path = args.bin if args.bin is not None else args.out.with_name(args.out.stem + ".bin")
    bin_path.write_bytes(page_blob)
    report = {
        "schema": 1,
        "format": "NFS4THR1",
        "tool": "tools/memory_recon/dump_threads.py",
        "scope": "TEB32 pages detected by Self@+0x18 == VA and PID@+0x20 == dump PID; no thread API was called",
        "pid": pid,
        "teb_count": len(tebs),
        "teb_page_bytes": 0x1000,
        "stack_intervals_merged": len(merged),
        "stack_bytes_unique": sum(hi - lo for lo, hi in merged),
        "stack_bytes_in_dump": stack_in_dump,
        "threads_bin_bytes": len(page_blob),
        "threads_bin_sha256": hashlib.sha256(page_blob).hexdigest(),
        "tebs": tebs,
    }
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(json.dumps(report, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")
    r.close()
    print(
        f"dump_threads: {len(tebs)} TEB32 pages, unique stacks={len(merged)}, "
        f"stack_bytes_in_dump={stack_in_dump}, pages_bin={len(page_blob)}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
