#!/usr/bin/env python3
"""Export secondary static game objects found from the semantic state JSON.

Stage-1 coverage is not only the NFS4MEMJ journal. The 8 Racer records point
to two static secondary arrays inside nfs4.exe's data section:

  racer+0x218 -> RacerInfo[8],  stride 0x70, at 0x7C4D64
  racer+0x5B4 -> AgentBlock[8], stride 0x68, at 0x5CB588

This tool follows those pointers from the *already verified* `state.json`,
verifies the contiguous layout, exports bit-exact BIN slices plus a JSON view
of raw words, and records SHA-256. It deliberately keeps unknown offsets
unnamed: only the NUL-terminated ASCII name in RacerInfo (+0x00) and the
observed racer back-reference in AgentBlock (+0x10) are called out.

Output has ASCII game names and raw bytes, so it belongs under the gitignored
build/ directory, never in docs/ or a commit.

Usage:
  python tools/memory_recon/dump_objects.py build/rdc/pairfinal.full.bin \
      --state build/recon/extracted/pairfinal_phase1/state.json \
      --out-dir build/recon/extracted/pairfinal_phase1/objects
"""
from __future__ import annotations

import argparse
import hashlib
import json
import mmap
import struct
import subprocess
import sys
from pathlib import Path

RACER_SIZE = 0xAD4
RACER_INFO_SIZE = 0x70
AGENT_SIZE = 0x68


def sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def sidecar_for(dump: Path, suffix: str) -> Path:
    for p in (Path(str(dump) + suffix), dump.with_suffix(suffix)):
        if p.is_file():
            return p
    raise SystemExit(f"missing {suffix} sidecar for {dump}")


class DumpReader:
    def __init__(self, dump: Path):
        self._file = dump.open("rb")
        self._mm = mmap.mmap(self._file.fileno(), 0, access=mmap.ACCESS_READ)
        ranges = json.loads(sidecar_for(dump, ".ranges.json").read_text(encoding="utf-8"))
        self._ranges = sorted((int(r["start"]), int(r["end"]), int(r["offset"])) for r in ranges)

    def read_va(self, va: int, size: int) -> bytes:
        for start, end, offset in self._ranges:
            if start <= va and va + size <= end:
                pos = offset + (va - start)
                return self._mm[pos : pos + size]
        raise SystemExit(f"unmapped range 0x{va:08X}+0x{size:X}")

    def close(self) -> None:
        self._mm.close()
        self._file.close()


def decode_name(raw: bytes) -> str:
    z = raw.find(b"\0")
    if z < 0:
        raise SystemExit("RacerInfo name is not NUL-terminated inside 16 bytes")
    b = raw[:z]
    if not b or any(x < 0x20 or x > 0x7E for x in b):
        raise SystemExit(f"RacerInfo name is not printable ASCII: {b!r}")
    return b.decode("ascii")


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("dump", type=Path)
    ap.add_argument("--state", type=Path, required=True)
    ap.add_argument("--out-dir", type=Path, required=True)
    ap.add_argument(
        "--refs-dir",
        type=Path,
        default=None,
        help="output dir for the cross-object reference graph (default: sibling object_refs/)",
    )
    args = ap.parse_args()

    state = json.loads(args.state.read_text(encoding="utf-8"))
    racers = state["instances"]["racers"]
    table = state["pointer_arrays"]["racer_table"]
    if len(racers) != 8 or len(table) != 8:
        raise SystemExit(f"expected 8 racers, got state={len(racers)} table={len(table)}")

    reader = DumpReader(args.dump)
    out = args.out_dir
    (out / "bin").mkdir(parents=True, exist_ok=True)

    racer_bin = bytearray()
    info_bin = bytearray()
    agent_bin = bytearray()
    records = []

    for i, (racer, racer_va) in enumerate(zip(racers, table)):
        if racer_va is None:
            raise SystemExit(f"racer_table[{i}] is null")
        racer_raw = reader.read_va(racer_va, RACER_SIZE)
        info_va = int(racer["info_ptr"])
        agent_va = int(racer["agent_ptr"])
        if info_va != int(racers[0]["info_ptr"]) + i * RACER_INFO_SIZE:
            raise SystemExit(f"racer[{i}] info_ptr layout is not contiguous 0x70 stride")
        if agent_va != int(racers[0]["agent_ptr"]) + i * AGENT_SIZE:
            raise SystemExit(f"racer[{i}] agent_ptr layout is not contiguous 0x68 stride")
        info_raw = reader.read_va(info_va, RACER_INFO_SIZE)
        agent_raw = reader.read_va(agent_va, AGENT_SIZE)
        name = decode_name(info_raw[:16])
        info_words = struct.unpack("<28I", info_raw)
        agent_words = struct.unpack("<26I", agent_raw)

        racer_bin += racer_raw
        info_bin += info_raw
        agent_bin += agent_raw
        records.append(
            {
                "index": i,
                "racer_va": f"0x{racer_va:08X}",
                "racer_bytes": RACER_SIZE,
                "racer_sha256": sha256(racer_raw),
                "racer_info_va": f"0x{info_va:08X}",
                "name_ascii": name,
                "racer_info_words_u32": list(info_words),
                "agent_block_va": f"0x{agent_va:08X}",
                "agent_block_words_u32": list(agent_words),
                "agent_plus_0x10_equals_racer": int(agent_words[4]) == int(racer_va),
                "agent_plus_0x64_equals_racer": int(agent_words[25]) == int(racer_va),
            }
        )

    reader.close()
    if not all(r["agent_plus_0x10_equals_racer"] for r in records):
        raise SystemExit("agent block +0x10 is not the racer back-reference for all 8")
    # All eight current blocks have +0x64 == 0; record it rather than invent a name.
    if not all(not r["agent_plus_0x64_equals_racer"] and r["agent_block_words_u32"][25] == 0 for r in records):
        raise SystemExit("agent block +0x64 changed; investigate before relying on old UNKNOWN note")

    artifacts = []
    for filename, blob in (
        ("racers.bin", bytes(racer_bin)),
        ("racer_info.bin", bytes(info_bin)),
        ("agent_blocks.bin", bytes(agent_bin)),
    ):
        p = out / "bin" / filename
        p.write_bytes(blob)
        artifacts.append(
            {"path": f"bin/{filename}", "bytes": len(blob), "sha256": sha256(blob)}
        )

    report = {
        "schema": 1,
        "format": "NFS4OBJ1",
        "tool": "tools/memory_recon/dump_objects.py",
        "input": {
            "dump": args.dump.as_posix(),
            "bytes": args.dump.stat().st_size,
            "state": args.state.as_posix(),
        },
        "counts": {
            "racers": len(records),
            "racer_info_records": len(records),
            "agent_blocks": len(records),
            "racer_bytes_each": RACER_SIZE,
            "racer_info_bytes_each": RACER_INFO_SIZE,
            "agent_block_bytes_each": AGENT_SIZE,
        },
        "invariants": {
            "info_ptrs_contiguous_0x70": True,
            "agent_ptrs_contiguous_0x68": True,
            "info_names_printable_nul_terminated": True,
            "agent_plus_0x10_equals_racer_all_8": True,
            "agent_plus_0x64_zero_all_8": True,
        },
        "confidence": {
            "racer_info.name_ascii": "verified: NUL-terminated ASCII at +0x00, copied to HUD display buffer by decompiled strncpy_ calls",
            "other_raw_words": "raw only; offsets captured bit-exact but semantics UNKNOWN/partial",
            "agent_block.plus_0x10": "observed pointer equals owning racer in all 8 records; semantic label pending (raw field kept)",
            "agent_block.plus_0x64": "all 8 are 0; sub_402210 tests agent+0x64 against the racer pointer, so do not name it as a back-reference",
        },
        "artifacts": artifacts,
        "records": records,
    }
    text = json.dumps(report, indent=2, ensure_ascii=False) + "\n"
    report_path = out / "objects.json"
    report_path.write_text(text, encoding="utf-8", newline="\n")

    # Cross-object reference graph + raw BIN bundles for the UNKNOWN gaps.
    # Kept in a separate tool so it can also be run on its own; dump_objects
    # invokes it here because scripts/extract_memory_dump.sh only calls
    # dump_objects.py and walks the whole output tree into its manifest.
    refs_dir = args.refs_dir if args.refs_dir is not None else out.parent / "object_refs"
    refs_tool = Path(__file__).resolve().with_name("dump_object_refs.py")
    subprocess.run(
        [
            sys.executable,
            str(refs_tool),
            str(args.dump),
            "--state",
            str(args.state),
            "--out-dir",
            str(refs_dir),
        ],
        check=True,
    )

    print(
        "dump_objects: "
        f"8 racers, 8 RacerInfo (0x70 stride, names={','.join(r['name_ascii'] for r in records)}), "
        f"8 AgentBlocks (0x68 stride); {len(artifacts)} raw BIN files -> {out}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
