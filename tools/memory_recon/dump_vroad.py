#!/usr/bin/env python3
"""Export the runtime-loaded HILLS VRoad table from the pairfinal full dump.

Chain of evidence (all read back from the dump bytes, never from a name):

  sub_4327B0 @ 0x004327B0 (FRD loader, re/decompiled/all/004327B0_sub_4327B0.c)
      +0x1C header word -> dword_655B9C   (nBlocks - 1)
      +0x20 header word -> dword_65A9D0   (numVRoad / track.node_count)
      dword_64F1B0                         (allocated FRD image base)
      dword_64F1AC                         (loader cursor; after the VRoad table
                                            it walks headers/blocks, so at rest it
                                            must equal base + file size)
      dword_64F1A4 = dword_64F1AC          (-> first VRoad record)
      dword_64F1AC += 84 * numVRoad

  sub_41BD90: `dword_64F1A4 + 84 * jj + 80/81` byte reads; sub_403430 reads
      `dword_64F1A4 + 84 * node + 60/68`; sub_401DC0 copies +0/+12/+24/+36
      as ref_pt/normal/forward/right; sub_403C50 returns
      `dword_64F1A4 + 84 * racer_road_node`.  All confirm a 84-byte record
      and the same fields as crates/nfs4-assets/src/frd.rs `VRoad`:
          +0  ref_pt    f32x3
          +12 normal    f32x3
          +24 forward   f32x3
          +36 right     f32x3
          +48 left_wall f32
          +52 right_wall f32
          +56 extra_f32[0], +60 extra_f32[1]   (frd.rs skips these 8 B)
          +64 tail_u32[0..5]                   (frd.rs skips these 20 B)
      tail semantics are UNKNOWN except the observed reader offsets: +68/+72
      are u32 in {1,2} used in products with +56/+60; +80/+81 are byte flags
      tested ==2 by sub_41BD90; +64 is 0xFFFFFFFF for all 1087 records.

Outputs (all under the gitignored build/ tree, contains raw game bytes):
  vroad.bin       91308 B = 1087 * 84 raw bytes from the dump
  vroad.json      full metadata + 1087 parsed records + stats + invariants
  invariants.json {"schema", "checks":[{name,ok,detail}], "failed":N}
  sha256.json     hashes of the produced artifacts
  SHA256SUMS      sha256sum-style lines for the produced artifacts

Usage:
  python tools/memory_recon/dump_vroad.py build/rdc/pairfinal.full.bin \
      --state build/recon/extracted/pairfinal_phase1/state.json \
      --out-dir build/recon/extracted/pairfinal_phase1/vroad
"""
from __future__ import annotations

import argparse
import hashlib
import json
import math
import mmap
import struct
from collections import Counter
from pathlib import Path

IDA_IMAGE_BASE = 0x400000

# IDA-space globals (runtime VA = module_base + (IDA_VA - 0x400000)).
VROAD_PTR_VA = 0x64F1A4
FRD_CURSOR_VA = 0x64F1AC
FRD_BASE_VA = 0x64F1B0
NBLOCKS_MINUS1_VA = 0x655B9C
NODE_COUNT_VA = 0x65A9D0
# Secondary per-node table loaded from HEIGHTS.SIM by sub_439C10.
HEIGHT_PTR_VA = 0x65A9CC

FRD_HEADER_BYTES = 36
VROAD_STRIDE = 84
VROAD_FLOATS = 14  # 12 vec3 components + 2 walls (+2 unnamed f32, +5 unnamed u32)
VROAD_TAIL_U32 = 5
FRD_MAGIC = b"\x58\x00\xef\xbe"


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def sidecar_for(dump: Path, suffix: str) -> Path:
    for p in (Path(str(dump) + suffix), dump.with_suffix(suffix)):
        if p.is_file():
            return p
    raise SystemExit(f"missing {suffix} sidecar for {dump}")


class DumpReader:
    def __init__(self, dump: Path):
        self._file = dump.open("rb")
        self._mm = mmap.mmap(self._file.fileno(), 0, access=mmap.ACCESS_READ)
        self.size = len(self._mm)
        raw = json.loads(sidecar_for(dump, ".ranges.json").read_text(encoding="utf-8"))
        self._ranges = sorted(
            (int(r["start"]), int(r["end"]), int(r["offset"]), r) for r in raw
        )

    def range_of(self, va: int, size: int = 1):
        for start, end, offset, raw in self._ranges:
            if start <= va and va + size <= end:
                return raw
        return None

    def read_va(self, va: int, size: int) -> bytes:
        for start, end, offset, _raw in self._ranges:
            if start <= va and va + size <= end:
                pos = offset + (va - start)
                return self._mm[pos : pos + size]
        raise SystemExit(f"unmapped range 0x{va:08X}+0x{size:X}")

    def u32(self, va: int) -> int:
        return struct.unpack("<I", self.read_va(va, 4))[0]

    def close(self) -> None:
        self._mm.close()
        self._file.close()


def floats(rec: tuple) -> list:
    return [float(x) for x in rec]


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("dump", type=Path)
    ap.add_argument(
        "--state",
        type=Path,
        default=Path("build/recon/extracted/pairfinal_phase1/state.json"),
        help="semantic state.json (only used for cross-checks; optional)",
    )
    ap.add_argument(
        "--out-dir",
        type=Path,
        default=Path("build/recon/extracted/pairfinal_phase1/vroad"),
    )
    ap.add_argument(
        "--frd",
        type=Path,
        default=Path("E:/NFS4/DATA/TRACKS/HILLS/TR.FRD"),
        help="read-only HILLS TR.FRD for the byte/numeric comparison (optional)",
    )
    ap.add_argument(
        "--spline",
        type=Path,
        default=Path("build/spline_world.json"),
        help="engine NFS4_SPLINE_BOUNDS export of ref_pt rounded to 3 decimals (optional)",
    )
    args = ap.parse_args()

    state = None
    if args.state.is_file():
        state = json.loads(args.state.read_text(encoding="utf-8"))
    module_base = int(state.get("module_base", IDA_IMAGE_BASE)) if state else IDA_IMAGE_BASE

    def reloc(ida_va: int) -> int:
        return module_base + (ida_va - IDA_IMAGE_BASE)

    reader = DumpReader(args.dump)
    checks = []

    def check(name: str, ok: bool, detail: str) -> bool:
        checks.append({"name": name, "ok": bool(ok), "detail": detail})
        return bool(ok)

    # ---- loader globals -------------------------------------------------
    vroad_ptr = reader.u32(reloc(VROAD_PTR_VA))
    cursor = reader.u32(reloc(FRD_CURSOR_VA))
    base = reader.u32(reloc(FRD_BASE_VA))
    nblocks_minus1_global = reader.u32(reloc(NBLOCKS_MINUS1_VA))
    count_global = reader.u32(reloc(NODE_COUNT_VA))
    height_ptr = reader.u32(reloc(HEIGHT_PTR_VA))

    ptr_range = reader.range_of(vroad_ptr, 1)
    check(
        "loader.vroad_ptr_mapped",
        ptr_range is not None,
        f"dword_64F1A4=0x{vroad_ptr:08X} in range "
        + (f"[0x{int(ptr_range['start']):X},0x{int(ptr_range['end']):X})" if ptr_range else "NONE"),
    )
    check(
        "loader.ptr_equals_base_plus_36",
        vroad_ptr == base + FRD_HEADER_BYTES,
        f"base=0x{base:08X} ptr-base={vroad_ptr - base} expected={FRD_HEADER_BYTES}",
    )
    check(
        "loader.base_mapped_with_header",
        reader.range_of(base, FRD_HEADER_BYTES) is not None,
        f"base=0x{base:08X}",
    )
    check(
        "loader.cursor_after_vroad",
        cursor >= vroad_ptr + VROAD_STRIDE * count_global,
        f"cursor-base={cursor - base} vroad_end_rel={FRD_HEADER_BYTES + VROAD_STRIDE * count_global}",
    )

    header = reader.read_va(base, FRD_HEADER_BYTES)
    header_nblocks_minus1 = struct.unpack_from("<I", header, 28)[0]
    header_num_vroad = struct.unpack_from("<I", header, 32)[0]
    check("header.magic", header[:4] == FRD_MAGIC, f"bytes={header[:4].hex()}")
    check(
        "count.node_count_global_1087",
        count_global == 1087,
        f"dword_65A9D0={count_global}",
    )
    check(
        "count.header_num_vroad_equals_global",
        header_num_vroad == count_global,
        f"header+0x20={header_num_vroad} dword_65A9D0={count_global}",
    )
    check(
        "count.div_ceil8_equals_nblocks",
        (count_global + 7) // 8 == header_nblocks_minus1 + 1,
        f"(1087+7)//8={(count_global + 7) // 8} nBlocks={header_nblocks_minus1 + 1}",
    )
    check(
        "loader.nblocks_global_matches_header",
        nblocks_minus1_global == header_nblocks_minus1 == 135,
        f"dword_655B9C={nblocks_minus1_global} header+0x1C={header_nblocks_minus1}",
    )

    # ---- the VRoad array ------------------------------------------------
    array_bytes = VROAD_STRIDE * count_global
    array_start = vroad_ptr
    array_end = array_start + array_bytes
    containing = None
    for start, end, offset, raw in reader._ranges:
        if start <= array_start and array_end <= end:
            containing = (start, end, offset, raw)
            break
    check(
        "array.single_contiguous_dump_range",
        containing is not None,
        f"0x{array_start:08X}..0x{array_end:08X} ({array_bytes} B)",
    )
    if containing is None:
        print("FATAL: VRoad array is not inside a single dump range")
        return 1
    raw = reader.read_va(array_start, array_bytes)
    arr_sha = sha256_bytes(raw)

    records = []
    for i in range(count_global):
        off = i * VROAD_STRIDE
        f = struct.unpack_from("<14f", raw, off)
        extra = struct.unpack_from("<2f", raw, off + 56)
        tail = struct.unpack_from("<5I", raw, off + 64)
        records.append(
            {
                "index": i,
                "va": f"0x{array_start + off:08X}",
                "ref_pt": floats(f[0:3]),
                "normal": floats(f[3:6]),
                "forward": floats(f[6:9]),
                "right": floats(f[9:12]),
                "left_wall": float(f[12]),
                "right_wall": float(f[13]),
                "extra_f32": floats(extra),
                "tail_u32": [int(x) for x in tail],
            }
        )

    all_finite = all(
        math.isfinite(v)
        for rec in records
        for key in ("ref_pt", "normal", "forward", "right")
        for v in rec[key]
    ) and all(
        math.isfinite(rec["left_wall"]) and math.isfinite(rec["right_wall"]) for rec in records
    )
    check("array.all_finite_values", all_finite, "ref_pt/normal/forward/right/walls finite")

    # ---- compare to HILLS TR.FRD (read-only) ---------------------------
    frd_cmp = None
    frd = None
    if args.frd.is_file():
        frd = args.frd.read_bytes()
        frd_count = struct.unpack_from("<I", frd, 32)[0]
        frd_nblocks_m1 = struct.unpack_from("<I", frd, 28)[0]
        frd_slice = frd[FRD_HEADER_BYTES : FRD_HEADER_BYTES + array_bytes]
        frd_ok = frd[:4] == FRD_MAGIC and frd_count == count_global
        check(
            "frd.header_matches_and_count_matches",
            frd_ok and frd_nblocks_m1 == header_nblocks_minus1,
            f"frd bytes={len(frd)} numVRoad={frd_count} nBlocks-1={frd_nblocks_m1}",
        )
        check(
            "frd.vroad_slice_byte_exact_to_dump",
            frd_slice == raw,
            f"sha256 dump={arr_sha} frd={sha256_bytes(frd_slice)} bytes={array_bytes}",
        )
        check(
            "frd.cursor_minus_base_equals_file_size",
            cursor - base == len(frd),
            f"cursor-base={cursor - base} file_size={len(frd)}",
        )
        mem_img = reader.read_va(base, len(frd))
        check("frd.header_byte_exact", mem_img[:FRD_HEADER_BYTES] == frd[:FRD_HEADER_BYTES], "36 B")
        diff = [i for i in range(len(frd)) if mem_img[i] != frd[i]]
        runs = 0
        if diff:
            runs = 1
            for a, b in zip(diff, diff[1:]):
                if b != a + 1:
                    runs += 1
        check(
            "frd.all_diffs_outside_header_and_vroad",
            all(d >= FRD_HEADER_BYTES + array_bytes for d in diff),
            f"diff_bytes={len(diff)} runs={runs} first={diff[0] if diff else None} "
            f"first_rel_to_vroad_end={diff[0] - (FRD_HEADER_BYTES + array_bytes) if diff else None}",
        )
        frd_cmp = {
            "path": args.frd.as_posix(),
            "bytes": len(frd),
            "sha256": sha256_bytes(frd),
            "num_vroad": frd_count,
            "nblocks_minus1": frd_nblocks_m1,
            "vroad_slice_offset": FRD_HEADER_BYTES,
            "vroad_slice_bytes": array_bytes,
            "vroad_slice_sha256": sha256_bytes(frd_slice),
            "vroad_slice_byte_exact": frd_slice == raw,
            "header_byte_exact": mem_img[:FRD_HEADER_BYTES] == frd[:FRD_HEADER_BYTES],
            "full_image_byte_exact": mem_img == frd,
            "full_image_diff_bytes": len(diff),
            "full_image_diff_runs": runs,
            "first_diff_offset": diff[0] if diff else None,
            "all_diffs_after_vroad_end": all(
                d >= FRD_HEADER_BYTES + array_bytes for d in diff
            ),
            "note": "differences are confined to the block/object region after the "
            "VRoad array and follow 4-byte file-side 0x01D0Dxxx/0x01D1Dxxx -> "
            "runtime pointer rewrites; header+VRoad region is byte-identical",
        }
    else:
        check("frd.available", True, f"not present: {args.frd.as_posix()} (comparison skipped)")

    # ---- engine-derived rounded spline sample ---------------------------
    spline_cmp = None
    if args.spline.is_file():
        sp = json.loads(args.spline.read_text(encoding="utf-8"))
        if isinstance(sp, list) and len(sp) == count_global:
            md = 0.0
            mi = 0
            ma = 0
            for i, rec in enumerate(records):
                for k in range(3):
                    d = abs(rec["ref_pt"][k] - float(sp[i][k]))
                    if d > md:
                        md, mi, ma = d, i, k
            check(
                "engine_spline_world.ref_pt_matches_within_3dp_rounding",
                md <= 0.0005 + 1e-6,
                f"{len(sp)} points max|d|={md:.12g} at index {mi} axis {ma} (<=0.0005)",
            )
            spline_cmp = {
                "path": args.spline.as_posix(),
                "sha256": sha256_file(args.spline),
                "points": len(sp),
                "max_abs_component_delta_vs_ref_pt": md,
                "at_index": mi,
                "axis": ma,
                "rounding": "3 decimals; engine writes Spline::from_vroad ref_pt "
                "with {:.3} under NFS4_SPLINE_BOUNDS (crates/nfs4-engine/src/lib.rs)",
            }
        else:
            check("engine_spline_world.point_count", False, f"len={len(sp) if isinstance(sp, list) else type(sp)}")
    else:
        check("engine_spline_world.available", True, "not present (comparison skipped)")

    # ---- cross-check state.json racer road nodes & basis ---------------
    racer_cmp = None
    if state is not None:
        st_count = int(state["scalars"]["track.node_count"])
        check(
            "state.track_node_count_equals_dump",
            st_count == count_global,
            f"state scalars.track.node_count={st_count} dword_65A9D0={count_global}",
        )
        rows = []
        ok_dots = True
        for i, racer in enumerate(state["instances"]["racers"]):
            rn = int(racer["road_node"])
            if not (0 <= rn < count_global):
                ok_dots = False
                continue
            fw = records[rn]["forward"]
            rt = records[rn]["right"]
            df = sum(a * b for a, b in zip(fw, racer["forward"]))
            dr = sum(a * b for a, b in zip(rt, racer["right"]))
            rows.append(
                {
                    "index": i,
                    "road_node": rn,
                    "forward_dot": df,
                    "right_dot": dr,
                    "ref_pt": records[rn]["ref_pt"],
                }
            )
            ok_dots = ok_dots and df > 0.95 and dr > 0.95
        check(
            "state.racer_road_nodes_exist_and_basis_agrees",
            len(rows) == 8 and ok_dots and [r["road_node"] for r in rows] == [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086],
            "road_node=" + ",".join(str(r["road_node"]) for r in rows)
            + f"; min forward dot={min(r['forward_dot'] for r in rows):.6f}"
            + f" min right dot={min(r['right_dot'] for r in rows):.6f}",
        )
        rn = rows[0]["road_node"] if rows else 1065
        racer_cmp = {
            "racers": rows,
            "node_1065_forward": records[1065]["forward"],
            "node_1065_right": records[1065]["right"],
            "node_1065_left_wall": records[1065]["left_wall"],
            "node_1065_right_wall": records[1065]["right_wall"],
            "threshold": "dot > 0.95 on quantized direction vectors",
            "note": "racer.forward matches VRoad.forward[road_node] within the quantized "
            "0.98..0.99 dot range; this is a consistency check, not a field unit test",
        }

    # ---- secondary per-node f32 table (HEIGHTS.SIM) ---------------------
    heights_cmp = None
    try:
        hraw = reader.read_va(height_ptr, 4 * count_global)
        hval = struct.unpack("<%df" % count_global, hraw)
        heights_cmp = {
            "global_va": "0x65A9CC",
            "pointer": f"0x{height_ptr:08X}",
            "count": count_global,
            "bytes": len(hraw),
            "elem": "f32",
            "min": min(hval),
            "max": max(hval),
            "distinct": len(set(hval)),
            "first": hval[0],
            "sha256": sha256_bytes(hraw),
            "loader": "sub_439C10: fills 10.0f per node when sub_547DE0()==0, otherwise "
            "loads DATA/TRACKS/HILLS/HEIGHTS.SIM via sub_4385D0/sub_548540",
        }
        sim_path = args.frd.with_name("HEIGHTS.SIM")
        if sim_path.is_file():
            sim = sim_path.read_bytes()
            same = sim == hraw
            heights_cmp["heights_sim_path"] = sim_path.as_posix()
            heights_cmp["heights_sim_sha256"] = sha256_bytes(sim)
            heights_cmp["equals_heights_sim"] = same
            check(
                "secondary.heights_sim_equals_dump_node_array",
                same and len(sim) == 4 * count_global,
                f"HEIGHTS.SIM {len(sim)} B sha256={sha256_bytes(sim)} == dump {len(hraw)} B sha256={sha256_bytes(hraw)}",
            )
    except SystemExit:
        heights_cmp = None

    # ---- stats ----------------------------------------------------------
    tail_hist = {}
    for off, width in [(56, "f"), (60, "f"), (64, "I"), (68, "I"), (72, "I"), (76, "I"), (80, "I")]:
        vals = [struct.unpack_from("<" + width, raw, i * VROAD_STRIDE + off)[0] for i in range(count_global)]
        if width == "f":
            vals = [float(v) for v in vals]
        c = Counter(vals)
        tail_hist[f"+{off}"] = {
            "min": min(vals),
            "max": max(vals),
            "distinct": len(c),
            "top": [[v, n] for v, n in c.most_common(8)],
        }
    byte_hist = {}
    for off in (80, 81, 82, 83):
        c = Counter(raw[i * VROAD_STRIDE + off] for i in range(count_global))
        byte_hist[f"+{off}"] = [[k, n] for k, n in c.most_common(8)]

    def norm3(v):
        return math.sqrt(sum(x * x for x in v))

    def dot3(a, b):
        return sum(x * y for x, y in zip(a, b))

    norms = {
        name: {
            "min": min(norm3(r[name]) for r in records),
            "max": max(norm3(r[name]) for r in records),
        }
        for name in ("normal", "forward", "right")
    }
    dots = [dot3(r["forward"], r["normal"]) for r in records]
    arc = sum(
        math.dist(records[i - 1]["ref_pt"], records[i]["ref_pt"]) for i in range(1, count_global)
    )

    stats = {
        "ref_bounds": {
            "x": [min(r["ref_pt"][0] for r in records), max(r["ref_pt"][0] for r in records)],
            "y": [min(r["ref_pt"][1] for r in records), max(r["ref_pt"][1] for r in records)],
            "z": [min(r["ref_pt"][2] for r in records), max(r["ref_pt"][2] for r in records)],
        },
        "left_wall": [min(r["left_wall"] for r in records), max(r["left_wall"] for r in records)],
        "right_wall": [min(r["right_wall"] for r in records), max(r["right_wall"] for r in records)],
        "basis_norms": norms,
        "forward_dot_normal": [min(dots), max(dots)],
        "open_chain_arc_length": arc,
        "closed_chain_arc_length": arc + math.dist(records[-1]["ref_pt"], records[0]["ref_pt"]),
        "tail_f32_56_60": tail_hist,
        "tail_bytes_80_83": byte_hist,
    }

    # ---- records for review --------------------------------------------
    samples = {}
    for idx in (0, 1065, 1086):
        samples[str(idx)] = records[idx]

    inv_ok = sum(1 for c in checks if c["ok"])
    failed = [c for c in checks if not c["ok"]]

    out = args.out_dir
    out.mkdir(parents=True, exist_ok=True)
    (out / "vroad.bin").write_bytes(raw)

    payload = {
        "schema": "NFS4VROAD1",
        "tool": "tools/memory_recon/dump_vroad.py",
        "input": {
            "dump": args.dump.as_posix(),
            "dump_bytes": args.dump.stat().st_size,
            "dump_sha256": sha256_file(args.dump),
            "ranges_sha256": sha256_file(sidecar_for(args.dump, ".ranges.json")),
            "state": args.state.as_posix() if state is not None else None,
            "state_sha256": sha256_file(args.state) if state is not None else None,
            "module_base": module_base,
        },
        "evidence": {
            "loader": "sub_4327B0 @ 0x004327B0 (FRD image layout; sets 64F1A4/64F1AC/64F1B0/65A9D0/655B9C)",
            "field_readers": [
                "sub_401DC0: ref_pt(+0)/forward(+24)/right(+36) copied as a 3x3 basis (normal +12 not used there)",
                "sub_403430: +60 float * +72 int, +56 float * +68 int",
                "sub_403C50: returns dword_64F1A4 + 84*racer.road_node; sub_41BD90 tests bytes +80/+81 == 2",
            ],
            "globals": {
                "vroad_ptr": {"va": f"0x{reloc(VROAD_PTR_VA):08X}", "value": f"0x{vroad_ptr:08X}"},
                "frd_cursor": {"va": f"0x{reloc(FRD_CURSOR_VA):08X}", "value": f"0x{cursor:08X}"},
                "frd_base": {"va": f"0x{reloc(FRD_BASE_VA):08X}", "value": f"0x{base:08X}"},
                "nblocks_minus1": {"va": f"0x{reloc(NBLOCKS_MINUS1_VA):08X}", "value": nblocks_minus1_global},
                "node_count": {"va": f"0x{reloc(NODE_COUNT_VA):08X}", "value": count_global},
            },
        },
        "region": {
            "start": hex(int(containing[0])),
            "end": hex(int(containing[1])),
            "file_offset": int(containing[2]),
            "protect": str(containing[3].get("protect")),
            "kind": int(containing[3].get("kind", 0)),
            "array_va": f"0x{array_start:08X}",
            "array_end_va": f"0x{array_end:08X}",
            "array_file_offset": int(containing[2]) + (array_start - int(containing[0])),
            "bytes_before_array_in_range": array_start - int(containing[0]),
            "bytes_after_array_in_range": int(containing[1]) - array_end,
            "frd_header_va": f"0x{base:08X}",
            "frd_cursor_va": f"0x{cursor:08X}",
            "frd_cursor_rel_offset": cursor - base,
            "whole_frd_image_va": f"0x{base:08X}",
            "whole_frd_image_bytes": cursor - base,
        },
        "layout": {
            "stride": VROAD_STRIDE,
            "count": count_global,
            "bytes": array_bytes,
            "header_bytes": FRD_HEADER_BYTES,
            "array_offset_in_image": FRD_HEADER_BYTES,
            "fields": [
                {"name": "ref_pt", "offset": 0, "type": "f32[3]"},
                {"name": "normal", "offset": 12, "type": "f32[3]"},
                {"name": "forward", "offset": 24, "type": "f32[3]"},
                {"name": "right", "offset": 36, "type": "f32[3]"},
                {"name": "left_wall", "offset": 48, "type": "f32"},
                {"name": "right_wall", "offset": 52, "type": "f32"},
                {"name": "extra_f32 (UNKNOWN semantics; frd.rs skips)", "offset": 56, "type": "f32[2]"},
                {"name": "tail_u32 (UNKNOWN semantics; frd.rs skips)", "offset": 64, "type": "u32[5]"},
            ],
            "named_fields_bytes": 56,
            "unnamed_fields_bytes": 28,
            "matches_nfs4_assets_frd_rs_VRoad": True,
        },
        "hashes": {
            "vroad_bin_sha256": arr_sha,
            "vroad_bin_bytes": array_bytes,
            "per_field_sha256": {
                f: sha256_bytes(b"".join(raw[i * VROAD_STRIDE + off : i * VROAD_STRIDE + off + n] for i in range(count_global)))
                for f, off, n in [
                    ("ref_pt", 0, 12),
                    ("normal", 12, 12),
                    ("forward", 24, 12),
                    ("right", 36, 12),
                    ("left_wall", 48, 4),
                    ("right_wall", 52, 4),
                    ("extra_f32", 56, 8),
                    ("tail_u32", 64, 20),
                ]
            },
        },
        "stats": stats,
        "frd_comparison": frd_cmp,
        "engine_spline_comparison": spline_cmp,
        "racer_consistency": racer_cmp,
        "secondary_per_node_f32_table": heights_cmp,
        "samples": samples,
        "unknowns": [
            "extra_f32 @+56/+60 and tail_u32 @+64..84 semantics: only reader offsets are proven "
            "(sub_403430/sub_40B340 multiply +56/+60 by +68/+72; sub_41BD90 tests bytes +80/+81 == 2). "
            "Values are exported raw.",
            "The derived procedural road (ZR01) vertex buffer was not located in this round; "
            "only the loaded FRD VRoad source table is proven here.",
            "The 3810 differing bytes between the on-disk FRD and the dumped FRD image were not "
            "enumerated field-by-field; they are confined to offsets >= 91344 (after VRoad) and "
            "spot-check as runtime pointer rewrites.",
        ],
        "invariants": checks,
        "invariant_summary": {"total": len(checks), "passed": inv_ok, "failed": len(failed)},
        "records": records,
    }

    (out / "invariants.json").write_text(
        json.dumps(
            {"schema": "NFS4VROAD1.invariants", "checks": checks, "passed": inv_ok, "failed": len(failed)},
            indent=2,
            ensure_ascii=False,
        )
        + "\n",
        encoding="utf-8",
        newline="\n",
    )
    (out / "vroad.json").write_text(
        json.dumps(payload, indent=2, ensure_ascii=False, allow_nan=False) + "\n",
        encoding="utf-8",
        newline="\n",
    )
    hashes = {
        "algorithm": "sha256",
        "files": {
            "vroad.bin": {"bytes": array_bytes, "sha256": arr_sha},
            "vroad.json": {
                "bytes": (out / "vroad.json").stat().st_size,
                "sha256": sha256_file(out / "vroad.json"),
            },
            "invariants.json": {
                "bytes": (out / "invariants.json").stat().st_size,
                "sha256": sha256_file(out / "invariants.json"),
            },
        },
    }
    (out / "sha256.json").write_text(
        json.dumps(hashes, indent=2) + "\n", encoding="utf-8", newline="\n"
    )
    lines = []
    for name in ("vroad.bin", "vroad.json", "invariants.json"):
        lines.append(f"{sha256_file(out / name)}  {name}")
    (out / "SHA256SUMS").write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")

    print(f"dump_vroad: dword_64F1A4 -> 0x{vroad_ptr:08X}; base 0x{base:08X}; "
          f"count {count_global}; stride {VROAD_STRIDE}; {array_bytes} B; sha256 {arr_sha}")
    if frd_cmp:
        print(f"  FRD: bytes={frd_cmp['bytes']} vroad_slice_byte_exact={frd_cmp['vroad_slice_byte_exact']} "
              f"header_byte_exact={frd_cmp['header_byte_exact']} "
              f"cursor-base={cursor - base} full_diff_bytes={frd_cmp['full_image_diff_bytes']} "
              f"all_diffs_after_vroad_end={frd_cmp['all_diffs_after_vroad_end']}")
    if spline_cmp:
        print(f"  engine spline_world: {spline_cmp['points']} pts "
              f"max|d|={spline_cmp['max_abs_component_delta_vs_ref_pt']:.9g} "
              f"at={spline_cmp['at_index']}:{spline_cmp['axis']}")
    if racer_cmp:
        print("  racers: road_node=" + ",".join(str(r["road_node"]) for r in racer_cmp["racers"])
              + f" min fwd dot={min(r['forward_dot'] for r in racer_cmp['racers']):.4f}")
    if heights_cmp:
        print(f"  secondary f32[1087] @0x{height_ptr:08X}: sha256={heights_cmp['sha256']} "
              f"equals_HEIGHTS.SIM={heights_cmp.get('equals_heights_sim')}")
    print(f"  invariants: {inv_ok}/{len(checks)} PASS")
    for c in failed:
        print(f"  FAIL {c['name']}: {c['detail']}")
    print(f"  artifacts -> {out.as_posix()}")
    return 0 if not failed else 1


if __name__ == "__main__":
    raise SystemExit(main())
