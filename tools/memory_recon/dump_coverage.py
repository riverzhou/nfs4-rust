#!/usr/bin/env python3
"""Byte-level coverage ledger for a full process dump.

This does not claim that every byte has game semantics. It proves where every
byte in the concatenated dump came from (module image, mapped view, private
allocation, exact NFS4MEMJ block) and makes the semantic UNKNOWN remainder
explicit. The output is deterministic JSON and carries enough invariants to
detect a stale/truncated dump or a mismatched journal snapshot.

Usage:
  python tools/memory_recon/dump_coverage.py build/rdc/pairfinal.full.bin \
      --journal-snapshot build/recon/journals/pairfinal.mfs \
      --out build/recon/extracted/pairfinal_phase1/coverage.json
"""
from __future__ import annotations

import argparse
import json
import mmap
import struct
from collections import Counter
from pathlib import Path

MEM_PRIVATE = 0x20000
MEM_MAPPED = 0x40000
MEM_IMAGE = 0x1000000


def load_json(path: Path):
    with path.open(encoding="utf-8") as f:
        return json.load(f)


def find_modules_sidecar(dump: Path) -> Path:
    candidates = [
        dump.with_suffix(".modules.json"),
        Path(str(dump) + ".modules.json"),
        dump.with_suffix("").with_suffix(".modules.json"),
    ]
    for p in candidates:
        if p.is_file():
            return p
    raise SystemExit(f"missing modules sidecar; tried: {', '.join(map(str, candidates))}")


def locate_ranges(dump: Path) -> Path:
    candidates = [Path(str(dump) + ".ranges.json"), dump.with_suffix(".ranges.json")]
    for p in candidates:
        if p.is_file():
            return p
    raise SystemExit(f"missing ranges sidecar; tried: {', '.join(map(str, candidates))}")


def merge_intervals(intervals: list[tuple[int, int]]) -> list[tuple[int, int]]:
    if not intervals:
        return []
    out: list[list[int]] = []
    for lo, hi in sorted(intervals):
        if lo >= hi:
            continue
        if out and lo <= out[-1][1]:
            out[-1][1] = max(out[-1][1], hi)
        else:
            out.append([lo, hi])
    return [(lo, hi) for lo, hi in out]


def intersect_len(a: int, b: int, intervals: list[tuple[int, int]]) -> int:
    total = 0
    for lo, hi in intervals:
        total += max(0, min(b, hi) - max(a, lo))
    return total


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("dump", type=Path)
    ap.add_argument("--out", type=Path)
    ap.add_argument(
        "--journal-snapshot",
        type=Path,
        help="optional standalone NFS4MEMJ snapshot to verify and bound the embedded block",
    )
    ap.add_argument(
        "--threads-json",
        type=Path,
        help="optional dump_threads.py output; its TEB stack intervals become a byte class",
    )
    args = ap.parse_args()

    dump = args.dump
    ranges = load_json(locate_ranges(dump))
    modules_all = load_json(find_modules_sidecar(dump))
    # The collector dumps the 32-bit WOW64 address space (limit 0x100000000).
    # 64-bit system modules listed by ToolHelp32 are outside that address space.
    modules_raw = [m for m in modules_all if int(m["base"]) < (1 << 32)]
    # Deduplicate repeated module entries, keeping the widest observed size for
    # each (base,name).
    by_key: dict[tuple[int, str], dict] = {}
    for m in modules_raw:
        key = (int(m["base"]), str(m["name"]))
        if key not in by_key or int(m["size"]) > int(by_key[key]["size"]):
            by_key[key] = m
    modules = sorted(by_key.values(), key=lambda m: (int(m["base"]), str(m["name"])))

    file_bytes = dump.stat().st_size
    range_bytes = sum(int(r["end"]) - int(r["start"]) for r in ranges)
    if range_bytes != file_bytes:
        raise SystemExit(
            f"range byte sum {range_bytes} != file size {file_bytes}; refusing stale sidecar"
        )

    # Check file offsets form an exact partition of the flat dump.
    ordered = sorted(ranges, key=lambda r: int(r["offset"]))
    expect = 0
    for r in ordered:
        if int(r["offset"]) != expect:
            raise SystemExit(f"non-contiguous file offsets near {r}: expected {expect}")
        expect += int(r["end"]) - int(r["start"])
    if expect != file_bytes:
        raise SystemExit(f"range offsets end at {expect}, file has {file_bytes} bytes")

    module_intervals = merge_intervals(
        [(int(m["base"]), int(m["base"]) + int(m["size"])) for m in modules]
    )

    journal_offset = None
    journal_len = None
    journal_sha_matches = None

    # Find the embedded journal via its documented location from overview if
    # present; otherwise scan magic in the memory-mapped dump. We only trust a
    # block that begins with NFS4MEMJ v1 and is followed by a sane event count.
    overview_candidates = [dump.parent / (dump.stem + ".overview.json")]
    # The canonical overview lives next to extract output, not next to dump.
    # Prefer an explicit standalone snapshot for exact bytes and length.
    with dump.open("rb") as f, mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ) as mm:
        if mm[:8] == b"NFS4MEMJ":
            journal_offset = 0
            journal_len = file_bytes
        else:
            # Find NFS4MEMJ v1. Note: many hits can exist in heaps; select the
            # one whose frame and event count decode plausibly and that matches
            # the standalone snapshot when supplied.
            wanted = None
            if args.journal_snapshot:
                wanted_b = args.journal_snapshot.read_bytes()
                wanted = bytes(wanted_b)
                journal_len = len(wanted)
                start = 0
                while True:
                    pos = mm.find(b"NFS4MEMJ", start)
                    if pos < 0:
                        break
                    if bytes(mm[pos : pos + len(wanted)]) == wanted:
                        journal_offset = pos
                        journal_sha_matches = True
                        break
                    start = pos + 1
                if journal_offset is None:
                    raise SystemExit(
                        "--journal-snapshot bytes were not found verbatim in the dump; "
                        "refusing to bind its length to a different block"
                    )
            else:
                start = 0
                while True:
                    pos = mm.find(b"NFS4MEMJ", start)
                    if pos < 0:
                        break
                    if pos + 32 <= len(mm) and struct.unpack_from("<I", mm, pos + 8)[0] == 1:
                        frame = struct.unpack_from("<Q", mm, pos + 24)[0]
                        if frame > 0:
                            journal_offset = pos
                            journal_sha_matches = None
                            # Length cannot be known without decoding the v1
                            # event stream. Leave it None; caller should pass
                            # --journal-snapshot for an exact split.
                            break
                    start = pos + 1

        journal_interval = []
        if journal_offset is not None and journal_len is not None:
            if journal_offset + journal_len > file_bytes:
                raise SystemExit("journal block extends beyond dump")
            journal_interval = [(journal_offset, journal_offset + journal_len)]

        stack_intervals: list[tuple[int, int]] = []
        threads_summary = None
        if args.threads_json:
            threads = load_json(args.threads_json)
            stack_intervals = merge_intervals(
                [
                    (int(t["stack_limit"], 16), int(t["stack_base"], 16))
                    for t in threads.get("tebs", [])
                ]
            )
            threads_summary = {
                "path": args.threads_json.as_posix(),
                "teb_count": threads.get("teb_count"),
                "stack_intervals_merged": len(stack_intervals),
                "stack_bytes_unique": sum(hi - lo for lo, hi in stack_intervals),
            }

        classes = Counter()
        by_kind = Counter()
        by_protect = Counter()
        semantic_bytes = Counter()
        region_rows = []
        module_overlap_bytes = 0
        journal_bytes = 0
        thread_stack_bytes = 0

        for r in sorted(ranges, key=lambda r: int(r["start"])):
            start, end, offset = int(r["start"]), int(r["end"]), int(r["offset"])
            size = end - start
            kind = int(r.get("kind", 0))
            protect = str(r.get("protect", "?"))
            jlen = intersect_len(offset, offset + size, journal_interval)
            mlen = intersect_len(start, end, module_intervals)
            # Journal lives in a private heap; keep the classes disjoint.
            mlen_ex = max(0, mlen - jlen)
            remaining = size - jlen - mlen_ex
            stack = 0
            if kind == MEM_MAPPED:
                mapped = remaining
                private = 0
                other = 0
            elif kind == MEM_PRIVATE:
                mapped = 0
                stack = intersect_len(start, end, stack_intervals)
                stack = min(stack, remaining)
                private = remaining - stack
                other = 0
            elif kind == MEM_IMAGE:
                # A module range that isn't covered by the ToolHelp32 snapshot
                # is still an image mapping, but we cannot name it.
                mapped = 0
                private = 0
                other = remaining
            else:
                mapped = 0
                private = 0
                other = remaining
            journal_bytes += jlen
            module_overlap_bytes += mlen_ex
            thread_stack_bytes += stack
            mapped_bytes = mapped
            private_bytes = private
            image_residual_bytes = other if kind == MEM_IMAGE else 0
            unknown_other_bytes = other if kind not in (MEM_IMAGE,) else 0
            semantic_bytes["unclassified_private"] += private
            semantic_bytes["thread_stack"] += stack
            semantic_bytes["unclassified_mapped"] += mapped
            semantic_bytes["unclassified_other"] += unknown_other_bytes
            semantic_bytes["unnamed_image_mapping"] += image_residual_bytes
            classes["journal_exact"] += jlen
            classes["module_image"] += mlen_ex
            classes["thread_stack"] += stack
            classes["mapped_remaining"] += mapped
            classes["private_remaining"] += private
            classes["other_remaining"] += other
            by_kind[hex(kind)] += size
            by_protect[protect] += size
            # Determine module names touched by this range (compact label).
            touched = []
            for m in modules:
                mb, me = int(m["base"]), int(m["base"]) + int(m["size"])
                if max(start, mb) < min(end, me):
                    touched.append(str(m["name"]))
            region_rows.append(
                {
                    "va_start": f"0x{start:08X}",
                    "va_end": f"0x{end:08X}",
                    "file_offset": offset,
                    "bytes": size,
                    "kind": hex(kind),
                    "protect": protect,
                    "module_names": sorted(set(touched)),
                    "journal_bytes": jlen,
                    "module_bytes": mlen_ex,
                    "thread_stack_bytes": stack,
                    "unclassified_bytes": remaining - stack,
                }
            )

    assert sum(classes.values()) == file_bytes
    unknown_bytes = (
        classes["private_remaining"] + classes["mapped_remaining"] + classes["other_remaining"]
    )
    assert journal_bytes == (journal_len or 0)
    if args.journal_snapshot is not None and len(args.journal_snapshot.read_bytes()) != journal_len:
        raise SystemExit("journal snapshot size changed while reading")

    dump_meta_paths = [dump.parent / (dump.stem + ".meta.json")]
    dump_meta = None
    for p in dump_meta_paths:
        if p.is_file():
            dump_meta = load_json(p)
            break

    report = {
        "schema": 1,
        "tool": "tools/memory_recon/dump_coverage.py",
        "kind_names": {
            hex(MEM_PRIVATE): "MEM_PRIVATE",
            hex(MEM_MAPPED): "MEM_MAPPED",
            hex(MEM_IMAGE): "MEM_IMAGE",
        },
        "dump": {
            "path": dump.as_posix(),
            "bytes": file_bytes,
            "ranges": len(ranges),
            "modules_in_32bit_space": len(modules),
            "modules_raw": len(modules_all),
            "meta": dump_meta,
        },
        "journal": {
            "offset_file": journal_offset,
            "offset_va": None
            if journal_offset is None
            else next(
                (
                    int(r["start"]) + journal_offset - int(r["offset"])
                    for r in ranges
                    if int(r["offset"]) <= journal_offset < int(r["offset"]) + int(r["end"]) - int(r["start"])
                ),
                None,
            ),
            "bytes": journal_len,
            "sha256_matches_standalone_snapshot": journal_sha_matches,
            "note": "offset_va is a runtime VA; never hardcode it across runs",
        },
        "bytes_by_class": {
            "journal_exact": classes["journal_exact"],
            "module_image": classes["module_image"],
            "thread_stack": classes["thread_stack"],
            "private_remaining": classes["private_remaining"],
            "mapped_remaining": classes["mapped_remaining"],
            "other_remaining": classes["other_remaining"],
        },
        "bytes_by_kind": dict(sorted(by_kind.items(), key=lambda kv: int(kv[0], 16))),
        "bytes_by_protect": dict(sorted(by_protect.items())),
        "semantic_coverage": {
            "nfs4memj_structured": classes["journal_exact"],
            "module_image_named": classes["module_image"],
            "unclassified_remaining": unknown_bytes,
        },
        "invariants": {
            "range_bytes_equal_file_bytes": True,
            "file_offsets_contiguous": True,
            "class_bytes_equal_file_bytes": True,
            "journal_bytes_equal_snapshot_bytes": bool(
                args.journal_snapshot is None or journal_bytes == journal_len
            ),
            "module_overlap_bytes": module_overlap_bytes,
            "thread_stack_bytes": thread_stack_bytes,
        },
        "threads": threads_summary,
        "regions": region_rows,
    }
    text = json.dumps(report, indent=2, ensure_ascii=False) + "\n"
    if args.out:
        args.out.parent.mkdir(parents=True, exist_ok=True)
        args.out.write_text(text, encoding="utf-8", newline="\n")
        print(f"dump_coverage: wrote {args.out}")
    else:
        print(text, end="")
    print(
        "dump_coverage: "
        f"bytes={file_bytes} ranges={len(ranges)} "
        f"journal={classes['journal_exact']} module={classes['module_image']} "
        f"thread_stack={classes['thread_stack']} "
        f"private_rest={classes['private_remaining']} mapped_rest={classes['mapped_remaining']} "
        f"other_rest={classes['other_remaining']}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
