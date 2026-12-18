#!/usr/bin/env python3
"""Extract the CRT rand_ state actually used by this pairfinal dump.

Correction to the old MEMORY_MAP claim: this process never initialised the
CRT's multi-thread TLS path (`dwTlsIndex` at 0x5C5F48 == 0xFFFFFFFF and
off_5C5F4C points at the single-thread getter 0x560AFC). That getter returns
the pointer stored at 0x9EED3C (`_tiddata`/ptd); rand_ updates ptd+0xC with
  1103515245 * state + 12345  (mod 2^32)
and returns (state >> 16) & 0x7FFF.

The JSON carries the full pointer chain and validates the getter machine code,
the TLS index, and the owning TEB32 on the main stack. It is **dump-time** RNG
state, not proven to be frame-1455-exact because the full dump is later than
the NFS4MEMJ snapshot (see MEMORY_MAP.md).

Usage:
  python tools/memory_recon/dump_rng.py build/rdc/pairfinal.full.bin \
      --out build/recon/extracted/pairfinal_phase1/rng.json
"""
from __future__ import annotations

import argparse
import hashlib
import json
import mmap
import struct
from pathlib import Path

IDA_GETTER_PTR = 0x5C5F4C
IDA_TLS_INDEX = 0x5C5F48
IDA_GETTER_EXPECTED = 0x560AFC
IDA_PTD_GLOBAL = 0x9EED3C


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

    modules = json.loads(find_sidecar(args.dump, ".modules.json").read_text())
    bases = [int(m["base"]) for m in modules if m["name"].lower() == "nfs4.exe"]
    if not bases:
        raise SystemExit("nfs4.exe not in modules sidecar")
    base = min(bases)
    meta = json.loads(find_sidecar(args.dump, ".meta.json").read_text())
    pid = int(meta["pid"])
    r = Reader(args.dump)

    def rel(ida_va: int) -> int:
        return base + (ida_va - 0x400000)

    tls_index = r.u32(rel(IDA_TLS_INDEX))
    if tls_index != 0xFFFFFFFF:
        raise SystemExit(
            f"dwTlsIndex={tls_index:#x}: multi-thread CRT path; not the pairfinal single-thread layout"
        )
    getter = r.u32(rel(IDA_GETTER_PTR))
    expected_getter = rel(IDA_GETTER_EXPECTED)
    if getter != expected_getter:
        raise SystemExit(f"getter {getter:#x} != expected single-thread getter {expected_getter:#x}")
    code = r.read(getter, 9)
    expected_ptd_global = rel(IDA_PTD_GLOBAL)
    if code[0] != 0xA1 or struct.unpack_from("<I", code, 1)[0] != expected_ptd_global:
        raise SystemExit(f"getter code is not `mov eax, [ptd_global]`: {code.hex()}")
    if code[5:9] != bytes.fromhex("8d4000c3"):
        raise SystemExit(f"getter tail is not lea eax,[eax]; ret: {code[5:9].hex()}")

    ptd = r.u32(expected_ptd_global)
    state_va = ptd + 0xC
    state = r.u32(state_va)
    ptd_tid = r.u16(ptd + 0xDA)

    # Find TEB32 pages from their own remembered bytes: Self==VA, PID==dump pid.
    tebs = []
    for start, end, off in r.ranges:
        va = (start + 0xFFF) & ~0xFFF
        while va + 0x30 <= end:
            p = off + (va - start)
            if struct.unpack_from("<I", r._mm, p + 0x18)[0] == va and struct.unpack_from(
                "<I", r._mm, p + 0x20
            )[0] == pid:
                tebs.append(
                    {
                        "va": va,
                        "tid": struct.unpack_from("<H", r._mm, p + 0x24)[0],
                        "stack_base": struct.unpack_from("<I", r._mm, p + 0x04)[0],
                        "stack_limit": struct.unpack_from("<I", r._mm, p + 0x08)[0],
                        "peb": struct.unpack_from("<I", r._mm, p + 0x30)[0],
                    }
                )
            va += 0x1000

    owners = [
        t
        for t in tebs
        if t["tid"] == ptd_tid and t["stack_limit"] <= ptd + 0xC < t["stack_base"]
    ]
    if len(owners) != 1:
        raise SystemExit(
            f"expected one TEB owning ptd 0x{ptd:08X} (tid {ptd_tid}), found {len(owners)}"
        )
    owner = owners[0]

    next_state = (1103515245 * state + 12345) & 0xFFFFFFFF
    next_rand = (next_state >> 16) & 0x7FFF
    bin_bytes = struct.pack("<I", state)

    report = {
        "schema": 1,
        "format": "NFS4RNG1",
        "tool": "tools/memory_recon/dump_rng.py",
        "scope": "dump-time state; NOT proven frame-1455-exact (full dump is later than NFS4MEMJ)",
        "module_base": f"0x{base:08X}",
        "pid": pid,
        "single_thread_crt": True,
        "getter_ptr_va": f"0x{rel(IDA_GETTER_PTR):08X}",
        "tls_index_va": f"0x{rel(IDA_TLS_INDEX):08X}",
        "tls_index": f"0x{tls_index:08X}",
        "getter_va": f"0x{getter:08X}",
        "getter_code_hex": code.hex(),
        "ptd_global_va": f"0x{expected_ptd_global:08X}",
        "ptd_va": f"0x{ptd:08X}",
        "state_va": f"0x{state_va:08X}",
        "state": state,
        "state_hex": f"0x{state:08X}",
        "next_state": next_state,
        "next_state_hex": f"0x{next_state:08X}",
        "next_rand": next_rand,
        "ptd_tid": ptd_tid,
        "teb32_count": len(tebs),
        "owning_teb": {
            "va": f"0x{owner['va']:08X}",
            "tid": owner["tid"],
            "stack_base": f"0x{owner['stack_base']:08X}",
            "stack_limit": f"0x{owner['stack_limit']:08X}",
            "peb": f"0x{owner['peb']:08X}",
        },
        "algorithm": "v = (1103515245 * state + 12345) & 0xFFFFFFFF; rand_ = (v >> 16) & 0x7FFF",
        "state_bin_sha256": hashlib.sha256(bin_bytes).hexdigest(),
    }
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(json.dumps(report, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")
    if args.bin is not None:
        bin_path = args.bin
    else:
        bin_path = args.out.with_name(args.out.stem + "_state.bin")
    bin_path.write_bytes(bin_bytes)
    r.close()
    print(
        f"dump_rng: state=0x{state:08X} @ 0x{state_va:08X} "
        f"next_state=0x{next_state:08X} next_rand=0x{next_rand:04X}; "
        f"single-thread getter=0x{getter:08X}, TEB32={owner['va']:#x}, tid={ptd_tid}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
