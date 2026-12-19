#!/usr/bin/env python3
"""Round 309: decode/verify the 28 unknown tail bytes of the HILLS VRoad records.

Every VRoad record is 84 B; round 308 proved bytes 0..56 are the four vec3
basis rows plus the two wall distances and that the runtime table at
dword_64F1A4 is byte-identical to HILLS TR.FRD.  This tool analyses the
remaining 28 B (+56..+83) using ONLY code/decompiled formulas and numeric
data from the dump / bundled data files:

  +56 f32   left_lane_width     sub_41CCE0 (lateral offset -> lane index),
                               sub_41AD10 (lane centre), sub_418740/418FE0
  +60 f32   right_lane_width    same, right side
  +64 i16   mirror_node_a       sub_43B500 (camera copy field == 2): if >= 0
                               early-out; -1 = none
  +66 i16   mirror_node_b       sub_43B500 (camera copy field == 8)
  +68 u32   left_lane_count     lane index range [6-L, 7+R] (boundary checks),
                               [7-L, 6+R] (target-lane clamp), centre
                               (L-0.5)*width in sub_418740
  +72 u32   right_lane_count    same, right side
  +76 u32   lane_mask           16-bit mask; lane i -> bit 14-i
                               (sub_41CC80/sub_41CC00), holes -> sub_41DE40,
                               non-contiguous -> sub_43E2A0
  +80 u8    left_roof_zone      sub_4399D0: dot(right, point-ref)<=0 side,
                               ==2 predicate; selects HEIGHTS.SIM height
                               cap in sub_43B390 / 0.5 factor in sub_417260
  +81 u8    right_roof_zone     other side of sub_4399D0
  +82 u8    surface_id_a        sub_42E5A0: lane<=7 (or max(a,b)) -> +82
  +83 u8    surface_id_b        sub_42E5A0: lane>7 -> +83; fed to sub_42E680

Cross-checks (all read-only):
  * all 29 shipped TR*.FRD files: i16 links are involutions / mirror pairs;
    widths/lane-count/mask distributions; 32090 records total.
  * loaded SPD buffer at dword_5CD090 (HILLS: dword_7C4CF0 == 0 -> spdFA.bin):
    544 B + 1087 B + 4348 B == 5979 B == spdFA.bin, byte exact; the SPD
    target-lane nibble sub_41C550(node) is set in the VRoad lane_mask for
    1087/1087 HILLS nodes (and lies in the [6-L, 7+R] range for 1087/1087).
  * loaded HEIGHTS.SIM f32[1087] table re-checked through dword_65A9CC.
  * round-308 vroad invariants.json still 20/20 pass.

Outputs (gitignored build/):
  tail.json          field evidence + HILLS stats + cross-track survey + checks
  invariants.json    {"schema","checks":[{name,ok,detail}],"passed","failed"}
  sha256.json        hashes of the produced artifacts
  SHA256SUMS         sha256sum-style lines

Usage:
  python tools/memory_recon/dump_vroad_tail.py build/rdc/pairfinal.full.bin \
      --vroad-dir build/recon/extracted/pairfinal_phase1/vroad \
      --out-dir build/recon/extracted/pairfinal_phase1/vroad_tail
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

VROAD_PTR_VA = 0x64F1A4
FRD_BASE_VA = 0x64F1B0
NODE_COUNT_VA = 0x65A9D0
HEIGHT_PTR_VA = 0x65A9CC
SPD_BASE_VA = 0x5CD090
SPD_MID_VA = 0x5CD094
SPD_FLOAT_VA = 0x5CD098
SPD_DISABLED_VA = 0x5CCF3C
TRACK_ID_VA = 0x7C4CE4
SPD_SELECT_VA = 0x7C4CF0

STRIDE = 84
IDA_IMAGE_BASE = 0x400000
MAGIC = b"\x58\x00\xef\xbe"


def sha256_bytes(b: bytes) -> str:
    return hashlib.sha256(b).hexdigest()


def sha256_file(p: Path) -> str:
    h = hashlib.sha256()
    with p.open("rb") as f:
        for c in iter(lambda: f.read(1 << 20), b""):
            h.update(c)
    return h.hexdigest()


def sidecar_for(dump: Path, suffix: str) -> Path:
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
            for r in json.loads(sidecar_for(dump, ".ranges.json").read_text())
        )

    def read(self, va: int, n: int) -> bytes:
        for s, e, o in self.ranges:
            if s <= va and va + n <= e:
                return self._mm[o + (va - s) : o + (va - s) + n]
        raise SystemExit(f"unmapped VA 0x{va:08X}+0x{n:X}")

    def u32(self, va: int) -> int:
        return struct.unpack("<I", self.read(va, 4))[0]

    def close(self) -> None:
        self._mm.close()
        self._f.close()


def hist(values, limit: int | None = None):
    c = Counter(values)
    items = c.most_common(limit) if limit else c.most_common()
    return [[k, n] for k, n in items]


def runs(values):
    out = []
    s = 0
    for i in range(1, len(values) + 1):
        if i == len(values) or values[i] != values[s]:
            out.append([s, i - 1, values[s]])
            s = i
    return out


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("dump", type=Path, nargs="?", default=Path("build/rdc/pairfinal.full.bin"))
    ap.add_argument("--vroad-dir", type=Path, default=Path("build/recon/extracted/pairfinal_phase1/vroad"))
    ap.add_argument("--out-dir", type=Path, default=Path("build/recon/extracted/pairfinal_phase1/vroad_tail"))
    ap.add_argument("--state", type=Path, default=Path("build/recon/extracted/pairfinal_phase1/state.json"))
    ap.add_argument("--tracks-dir", type=Path, default=Path("E:/NFS4/DATA/TRACKS"))
    args = ap.parse_args()

    checks = []

    def check(name, ok, detail):
        checks.append({"name": name, "ok": bool(ok), "detail": detail})
        return bool(ok)

    # ---- round-308 artefacts + dump re-read -----------------------------
    vj = json.loads((args.vroad_dir / "vroad.json").read_text())
    raw_file = (args.vroad_dir / "vroad.bin").read_bytes()
    vi = json.loads((args.vroad_dir / "invariants.json").read_text())
    n = int(vj["layout"]["count"])
    check("round308.invariants_20_of_20_pass", vi.get("passed") == len(vi.get("checks", [])) == 20 and vi.get("failed") == 0, f"passed={vi.get('passed')} total={len(vi.get('checks', []))} failed={vi.get('failed')}")
    check("round308.vroad_bin_sha_matches_json", sha256_bytes(raw_file) == vj["hashes"]["vroad_bin_sha256"], sha256_bytes(raw_file))
    check("round308.vroad_bin_len_matches", len(raw_file) == STRIDE * n == 84 * 1087, f"len={len(raw_file)} n={n}")

    reader = Reader(args.dump)
    state = json.loads(args.state.read_text())
    mb = int(state.get("module_base", IDA_IMAGE_BASE))

    def reloc(va):
        return mb + (va - IDA_IMAGE_BASE)

    ptr = reader.u32(reloc(VROAD_PTR_VA))
    cnt = reader.u32(reloc(NODE_COUNT_VA))
    base = reader.u32(reloc(FRD_BASE_VA))
    raw = reader.read(ptr, STRIDE * cnt)
    check("dump.reread_vroad_equals_round308_bin", raw == raw_file and ptr == int(vj["evidence"]["globals"]["vroad_ptr"]["value"], 16), f"ptr=0x{ptr:08X} count={cnt}")
    check("dump.count_equals_state_track_node_count_1087", cnt == 1087 == int(state["scalars"]["track.node_count"]) == n, f"{cnt}/{state['scalars']['track.node_count']}")
    check("dump.ptr_equals_base_plus_36", ptr == base + 36, f"0x{ptr:08X} - 0x{base:08X} = {ptr - base}")

    # ---- HILLS tail decode ---------------------------------------------
    f56 = [struct.unpack_from("<f", raw, i * STRIDE + 56)[0] for i in range(n)]
    f60 = [struct.unpack_from("<f", raw, i * STRIDE + 60)[0] for i in range(n)]
    i64 = [struct.unpack_from("<h", raw, i * STRIDE + 64)[0] for i in range(n)]
    i66 = [struct.unpack_from("<h", raw, i * STRIDE + 66)[0] for i in range(n)]
    lc = [struct.unpack_from("<I", raw, i * STRIDE + 68)[0] for i in range(n)]
    rc = [struct.unpack_from("<I", raw, i * STRIDE + 72)[0] for i in range(n)]
    mask = [struct.unpack_from("<I", raw, i * STRIDE + 76)[0] for i in range(n)]
    b80 = list(raw[80::STRIDE])
    b81 = list(raw[81::STRIDE])
    b82 = list(raw[82::STRIDE])
    b83 = list(raw[83::STRIDE])

    widths_finite = all(math.isfinite(v) for v in f56 + f60)
    check("hills.lane_widths_finite_nonnegative", widths_finite and min(f56 + f60) >= 0.0, f"f56 min/max={min(f56)}/{max(f56)} f60 min/max={min(f60)}/{max(f60)}")
    check("hills.i16_64_all_minus1", all(v == -1 for v in i64), f"distinct={sorted(set(i64))}")
    check("hills.i16_66_all_minus1", all(v == -1 for v in i66), f"distinct={sorted(set(i66))}")
    check("hills.lane_counts_are_1_or_2", set(lc) <= {1, 2} and set(rc) <= {1, 2}, f"left={dict(Counter(lc))} right={dict(Counter(rc))}")
    check("hills.lane_mask_fits_16_bits", all(m <= 0xFFFF for m in mask), f"max=0x{max(mask):X} distinct={len(set(mask))}")
    check("hills.zone_bytes_in_0_to_5", all(0 <= v <= 5 for v in b80 + b81 + b82 + b83), "80/81/82/83")

    # lane bit semantics: lane index i -> bit 14-i
    def lane_bits(m):
        return sorted(14 - b for b in range(16) if (m >> b) & 1)

    lanes = [lane_bits(m) for m in mask]
    lane_target_ok = sum(1 for i in range(n) if lanes[i] and all(0 <= x <= 13 for x in lanes[i]))
    check("hills.lane_mask_bits_decode_to_lanes_0_to_13", lane_target_ok == n and all(0 <= x <= 13 for ls in lanes for x in ls), f"{lane_target_ok}/{n}; bits used={sorted({b for m in mask for b in range(16) if (m >> b) & 1})}")
    # mask vs count-derived lane ranges
    A = [set(range(6 - lc[i], 8 + rc[i])) for i in range(n)]        # [6-L, 7+R]
    B = [set(range(7 - lc[i], 7 + rc[i])) for i in range(n)]        # [7-L, 6+R]
    eqA = sum(1 for i in range(n) if set(lanes[i]) == A[i])
    supersetB = sum(1 for i in range(n) if set(lanes[i]) >= B[i])
    check("hills.lane_mask_relation_to_counts", eqA == 441 and supersetB == n, f"mask==[6-L,7+R]: {eqA}; mask>=[7-L,6+R]: {supersetB}/{n}")
    holes = sum(1 for ls in lanes if ls and (ls[-1] - ls[0] + 1) != len(ls))
    check("hills.lane_mask_has_27_hole_nodes", holes == 27, f"holes={holes} (sub_41DE40 predicate true; used by sub_402FB0)")

    # ---- SPD (spdFA.bin) loaded buffer cross-check ----------------------
    spd_sel = reader.u32(reloc(SPD_SELECT_VA))
    spd_base = reader.u32(reloc(SPD_BASE_VA))
    spd_mid = reader.u32(reloc(SPD_MID_VA))
    spd_flt = reader.u32(reloc(SPD_FLOAT_VA))
    spd_off = reader.u32(reloc(SPD_DISABLED_VA))
    track_id = reader.u32(reloc(TRACK_ID_VA))
    spd_bytes = reader.read(spd_base, 5 * n + (n + 1) // 2)
    spd_cmp = {
        "track_id_7C4CE4": track_id,
        "select_7C4CF0": spd_sel,
        "disabled_5CCF3C": spd_off,
        "base_5CD090": f"0x{spd_base:X}", "mid_5CD094": f"0x{spd_mid:X}", "float_5CD098": f"0x{spd_flt:X}",
        "mid_minus_base": spd_mid - spd_base,
        "float_minus_base": spd_flt - spd_base,
        "bytes": len(spd_bytes),
        "sha256": sha256_bytes(spd_bytes),
    }
    check("spd.size_5979_equals_544_plus_1087_plus_4348", len(spd_bytes) == 5979 == 5 * n + (n + 1) // 2 and spd_mid - spd_base == (n + 1) // 2 == 544 and spd_flt - spd_base == 1631, f"size={len(spd_bytes)} mid={spd_mid - spd_base} flt={spd_flt - spd_base}")
    check("spd.select_is_0_so_spdFA_is_loaded", spd_sel == 0 and track_id == 0, f"7C4CF0={spd_sel} 7C4CE4={track_id} -> sub_41C4C0 chooses spdFA.bin")
    spd_file = args.tracks_dir / "HILLS" / "SPDFA.BIN"
    spd_df = args.tracks_dir / "HILLS" / "SPDRA.BIN"
    spd_file_ok = False
    if spd_file.is_file():
        disk = spd_file.read_bytes()
        spd_file_ok = disk == spd_bytes
        spd_cmp.update({"file": spd_file.as_posix(), "file_bytes": len(disk), "file_sha256": sha256_bytes(disk), "equals_loaded_buffer": disk == spd_bytes, "spdra_sha256": sha256_file(spd_df) if spd_df.is_file() else None, "spdra_equals_loaded_buffer": (spd_df.read_bytes() == spd_bytes) if spd_df.is_file() else None})
        check("spd.loaded_buffer_byte_equals_SPDFA_BIN", disk == spd_bytes, f"SPDFA sha={sha256_bytes(disk)} loaded sha={sha256_bytes(spd_bytes)}")
    spd_mid_bytes = spd_bytes[544:544 + n]
    spd_nib = [v >> 4 for v in spd_mid_bytes]
    spd_floats = list(struct.unpack("<%df" % n, spd_bytes[1631:1631 + 4 * n]))
    nib_in_mask = sum(1 for i in range(n) if 0 <= spd_nib[i] <= 14 and (mask[i] >> (14 - spd_nib[i])) & 1)
    nib_in_A = sum(1 for i in range(n) if spd_nib[i] in A[i])
    nib_zero = sum(1 for v in spd_nib if v == 0)
    check("spd.target_lane_nibble_set_in_vroad_lane_mask_all_1087", nib_in_mask == n, f"{nib_in_mask}/{n}; nonzero nibbles={n - nib_zero}; hist={dict(Counter(spd_nib))}")
    check("spd.target_lane_nibble_inside_6L_7R_range_all_1087", nib_in_A == n, f"{nib_in_A}/{n} in [6-L, 7+R]; in [7-L,6+R]: {sum(1 for i in range(n) if spd_nib[i] in B[i])}")
    spd_cmp.update({"mid_bytes": n, "nibble_hist": [[k, v] for k, v in Counter(spd_nib).most_common()], "target_lane_in_lane_mask": nib_in_mask, "target_lane_in_bound_6L_7R": nib_in_A, "target_lane_in_bound_7L_6R": sum(1 for i in range(n) if spd_nib[i] in B[i]), "float_min": min(spd_floats), "float_max": max(spd_floats)})

    # ---- HEIGHTS.SIM still loaded (secondary per-node table) -----------
    hp = reader.u32(reloc(HEIGHT_PTR_VA))
    hraw = reader.read(hp, 4 * n)
    hfl = struct.unpack("<%df" % n, hraw)
    heights = {"pointer": f"0x{hp:X}", "bytes": len(hraw), "sha256": sha256_bytes(hraw), "value_min": min(hfl), "value_max": max(hfl), "distinct": len(set(hfl))}
    hf = args.tracks_dir / "HILLS" / "HEIGHTS.SIM"
    if hf.is_file():
        heights["heights_sim_equal"] = hf.read_bytes() == hraw
        check("heights_sim_equals_per_node_f32_table", heights["heights_sim_equal"], sha256_bytes(hraw))

    # ---- cross-track survey of all TR*.FRD -----------------------------
    survey_rows = []
    all64 = Counter()
    all66 = Counter()
    all56 = Counter()
    all60 = Counter()
    all68 = Counter()
    all72 = Counter()
    all76 = Counter()
    all80 = Counter()
    all81 = Counter()
    all82 = Counter()
    all83 = Counter()
    total = 0
    mirror_ok = True
    header_ok = True
    for p in sorted(args.tracks_dir.glob("*/TR*.FRD")):
        d = p.read_bytes()
        if len(d) < 36 or d[:4] != MAGIC:
            header_ok = False
            continue
        nb1, nv = struct.unpack_from("<II", d, 28)
        if (nv + 7) // 8 != nb1 + 1 or len(d) < 36 + 84 * nv:
            header_ok = False
            continue
        total += nv
        recs = [d[36 + i * STRIDE : 36 + (i + 1) * STRIDE] for i in range(nv)]
        v64 = [struct.unpack_from("<h", r, 64)[0] for r in recs]
        v66 = [struct.unpack_from("<h", r, 66)[0] for r in recs]
        mok = all(0 <= x < nv and v64[x] == i for i, x in enumerate(v64) if x >= 0) and all(0 <= x < nv and v66[x] == i for i, x in enumerate(v66) if x >= 0)
        mirror_ok = mirror_ok and mok
        survey_rows.append({
            "file": p.relative_to(args.tracks_dir).as_posix(), "bytes": len(d), "nblocks": nb1 + 1, "num_vroad": nv,
            "sha256": sha256_bytes(d),
            "i16_64_nonneg": sum(1 for x in v64 if x >= 0), "i16_66_nonneg": sum(1 for x in v66 if x >= 0),
            "mirror_involution_ok": mok,
        })
        for r in recs:
            all64[struct.unpack_from("<h", r, 64)[0]] += 1
            all66[struct.unpack_from("<h", r, 66)[0]] += 1
            all56[round(struct.unpack_from("<f", r, 56)[0], 3)] += 1
            all60[round(struct.unpack_from("<f", r, 60)[0], 3)] += 1
            all68[struct.unpack_from("<I", r, 68)[0]] += 1
            all72[struct.unpack_from("<I", r, 72)[0]] += 1
            all76[struct.unpack_from("<I", r, 76)[0]] += 1
            all80[r[80]] += 1
            all81[r[81]] += 1
            all82[r[82]] += 1
            all83[r[83]] += 1

    check("survey.found_29_frd_files_with_valid_headers", header_ok and len(survey_rows) == 29, f"files={len(survey_rows)} total_records={total}")
    check("survey.total_records_32090", total == 32090, f"total={total}")
    check("survey.i16_links_are_mirror_involutions_all_files", mirror_ok, f"all nonneg link values satisfy 0<=v<n and v[v[i]]==i: {mirror_ok}")
    nonneg64 = total - all64.get(-1, 0)
    nonneg66 = total - all66.get(-1, 0)
    check("survey.nonneg_link_counts_82_114", nonneg64 == 82 and nonneg66 == 114, f"+64 nonneg={nonneg64}; +66 nonneg={nonneg66}; others than -1: {sorted(k for k in all64 if k != -1)}")
    check("survey.lane_counts_in_0_to_4", set(all68) <= {0, 1, 2, 3, 4} and set(all72) <= {0, 1, 2, 3, 4}, f"68={dict(sorted(all68.items()))} 72={dict(sorted(all72.items()))}")
    nonpos_masks = [m for m in all76 if m >= 0x80000000]
    check("survey.lane_mask_high16_is_sign_extension_of_i16", all((m & 0xFFFF0000) in (0, 0xFFFF0000) for m in all76), f"masks with bit15 set={sum(v for m, v in all76.items() if m & 0x8000)}; with high bits set={sum(v for m, v in all76.items() if m >= 0x80000000)}; sample={[hex(m) for m in nonpos_masks[:6]]}")

    survey = {
        "tracks_dir": args.tracks_dir.as_posix(),
        "files": len(survey_rows),
        "total_records": total,
        "rows": survey_rows,
        "fields_all_tracks": {
            "+56 f32": {"distinct": len(all56), "hist": [[k, v] for k, v in all56.most_common()]},
            "+60 f32": {"distinct": len(all60), "hist": [[k, v] for k, v in all60.most_common()]},
            "+64 i16": {"distinct": len(all64), "min": min(all64), "max": max(all64), "minus1": all64.get(-1, 0), "nonneg": nonneg64, "top": [[k, v] for k, v in all64.most_common(8)]},
            "+66 i16": {"distinct": len(all66), "min": min(all66), "max": max(all66), "minus1": all66.get(-1, 0), "nonneg": nonneg66, "top": [[k, v] for k, v in all66.most_common(8)]},
            "+68 u32": {"distinct": len(all68), "hist": [[k, v] for k, v in sorted(all68.items())]},
            "+72 u32": {"distinct": len(all72), "hist": [[k, v] for k, v in sorted(all72.items())]},
            "+76 u32": {"distinct": len(all76), "min": min(all76), "max": max(all76), "top": [[hex(k), v] for k, v in all76.most_common(12)]},
            "+80 u8": {"distinct": len(all80), "hist": [[k, v] for k, v in sorted(all80.items())]},
            "+81 u8": {"distinct": len(all81), "hist": [[k, v] for k, v in sorted(all81.items())]},
            "+82 u8": {"distinct": len(all82), "hist": [[k, v] for k, v in sorted(all82.items())]},
            "+83 u8": {"distinct": len(all83), "hist": [[k, v] for k, v in sorted(all83.items())]},
        },
    }

    # ---- evidence table ------------------------------------------------
    fields = [
        {"offset": 56, "type": "f32", "name": "left_lane_width", "confidence": "verified",
         "readers": "sub_41CCE0 (a2<0: width=+56; v7=(int)((a2+0.5*w)*(4/(int)(4*w)))+6), sub_41AD10, sub_418740, sub_418FE0, sub_41A290, sub_403430, sub_40B340",
         "formula": "left lane centre for lane index k<=6 = (k-6.5)*left_width; outer lane boundary = +48 - left_lane_count*left_width; 418740 writes +2056 = (left_lane_count-0.5)*left_width (xl=0.5, dbl_5914A0)",
         "hills_values": hist(f56)},
        {"offset": 60, "type": "f32", "name": "right_lane_width", "confidence": "verified",
         "readers": "sub_41CCE0 (a2>=0: width=+60; v7=(int)((a2-0.5*w)*(4/(int)(4*w)))+7), sub_41AD10, sub_418740, sub_418FE0, sub_41A290, sub_403430, sub_40B340",
         "formula": "right lane centre for lane index k>=7 = (k-6.5)*right_width; outer boundary = +52 - right_lane_count*right_width",
         "hills_values": hist(f60)},
        {"offset": 64, "type": "i16", "name": "mirror_node_a", "confidence": "inferred",
         "readers": "sub_43B500: if camera copy field +0xC4 (mirrored racer+0x144) ==2 -> i16(record+64); if >=0 early-return from camera adjust",
         "formula": "-1 = none; otherwise node index j with mirror[j]==i (verified involution across all 29 FRDs; mirrored pairs are symmetric intervals, nonneg values all < numVRoad)",
         "hills_values": hist(i64), "all_tracks_nonneg": nonneg64},
        {"offset": 66, "type": "i16", "name": "mirror_node_b", "confidence": "inferred",
         "readers": "sub_43B500: if camera copy field +0xC4 ==8 -> i16(record+66); if >=0 early-return",
         "formula": "-1 = none; mirror pair for camera mode 8 (same involution property)",
         "hills_values": hist(i66), "all_tracks_nonneg": nonneg66},
        {"offset": 68, "type": "u32", "name": "left_lane_count", "confidence": "verified",
         "readers": "sub_403C50/sub_418F60/sub_41A290/sub_4041E0/sub_41B400/sub_411B30/sub_418FE0/sub_418740/sub_41AD10/sub_403430",
         "formula": "lane-index bounds: [6-68, 7+72] boundary checks; [7-68, 6+72] target-lane clamp (sub_411B30); lane centre (68-0.5)*+56 (sub_418740); boundary +48-68*+56 (sub_41A290/sub_418FE0); values 1..2 HILLS (0..4 all tracks); count is lanes LEFT of centre",
         "hills_values": hist(lc)},
        {"offset": 72, "type": "u32", "name": "right_lane_count", "confidence": "verified",
         "readers": "same functions as +68 (right side)",
         "formula": "right lanes of centre: bound [.., 7+72], target clamp [.., 6+72]; centre (72-0.5)*+60; boundary +52-72*+60",
         "hills_values": hist(rc)},
        {"offset": 76, "type": "u32", "name": "lane_mask", "confidence": "verified",
         "readers": "sub_41CC00(node,lane)/sub_41CC80(lane) build 1<<(14-lane); sub_41DE40 returns 1 if set bits have a hole; sub_43E2A0(unsigned short) returns 1 for non-contiguous low16; sub_419D10 tests bits of racer lane-1/lane/lane+1; sub_43FB50/4408D0/440B50 test low16 non-contiguity",
         "formula": "bit 14-i = lane index i allowed at this node (i=0..13); 16-bit mask sign-extended in some other tracks; HILLS uses bits 1..13, 27 nodes have holes; all 1087 masks>=[7-L,6+R]; 441 equal [6-L,7+R]",
         "hills_values": {"distinct": len(set(mask)), "top": [[hex(k), v] for k, v in Counter(mask).most_common(10)], "bits_used": sorted({b for m in mask for b in range(16) if (m >> b) & 1}), "hole_nodes": holes, "mask_equals_6L_7R": eqA, "mask_superset_7L_6R": supersetB}},
        {"offset": 80, "type": "u8", "name": "left_roof_zone", "confidence": "inferred",
         "readers": "sub_4399D0: point left of centre (dot(right, point-ref_pt)<=0) -> byte+80==2; sub_439AB0 wraps it; sub_43B390 uses result to pick height cap = HEIGHTS.SIM[node] instead of 25/125; sub_417260/448E60 scale value by 0.5 (flt_591E14/flt_59312D); sub_41BD90: bit2 of per-node 4-byte state if byte80==2||byte81==2",
         "formula": "only value 2 is tested true; 39 nodes in HILLS; name 'roof zone' provisional (low-overhead/height-capped side)",
         "hills_values": hist(b80), "hills_runs": runs(b80)},
        {"offset": 81, "type": "u8", "name": "right_roof_zone", "confidence": "inferred",
         "readers": "sub_4399D0: point right of centre (dot(right, point-ref_pt)>0) -> byte+81==2",
         "formula": "only value 2 is tested true; 41 nodes in HILLS",
         "hills_values": hist(b81), "hills_runs": runs(b81)},
        {"offset": 82, "type": "u8", "name": "surface_id_a", "confidence": "inferred",
         "readers": "sub_42E5A0: lane<=7 -> +82; lane>7 -> +83; special track/node cases and otherwise max(+82,+83); sub_42D2E0 passes result to sub_42E680 which looks up per-track byte table off_5AECB8[track_id] (HILLS track 0 -> 0x5AEC98 = [13,15,20,30,40,55,70,0]) and toggles dword_9E7F94 (1 if <3 else 0)",
         "formula": "per-node, per-side surface/zone id; HILLS values 0,1,2,4; +82 == +83 on all 1087 HILLS nodes; 80==2 <-> 82==4 in 38/39 HILLS nodes (2710/3264 across all tracks)",
         "hills_values": hist(b82), "hills_runs": runs(b82)},
        {"offset": 83, "type": "u8", "name": "surface_id_b", "confidence": "inferred",
         "readers": "sub_42E5A0: lane>7 -> +83 (special cases: >5 for tracks 12/16)",
         "formula": "same as +82, right-of-lane-7 picking; HILLS +82==+83 for all nodes",
         "hills_values": hist(b83), "hills_runs": runs(b83)},
    ]

    doc = {
        "schema": "NFS4VROADTAIL1",
        "tool": "tools/memory_recon/dump_vroad_tail.py",
        "inputs": {"dump": args.dump.as_posix(), "dump_sha256": sha256_file(args.dump),
                   "vroad_json_sha256": sha256_file(args.vroad_dir / "vroad.json"),
                   "vroad_bin_sha256": sha256_bytes(raw_file), "state_sha256": sha256_file(args.state)},
        "hills": {
            "count": n, "stride": STRIDE, "records_bytes": len(raw), "array_va": f"0x{ptr:08X}",
            "i16_64_all_minus1": all(v == -1 for v in i64), "i16_66_all_minus1": all(v == -1 for v in i66),
            "lane_masks": {"distinct": len(set(mask)), "bits_used": sorted({b for m in mask for b in range(16) if (m >> b) & 1}), "hole_nodes": holes},
        },
        "fields": fields,
        "spd_cross_check": spd_cmp,
        "heights_cross_check": heights,
        "cross_track_survey": survey,
        "invariants": checks,
        "invariant_summary": {"total": len(checks), "passed": sum(1 for c in checks if c["ok"]), "failed": sum(1 for c in checks if not c["ok"])},
    }

    out = args.out_dir
    out.mkdir(parents=True, exist_ok=True)
    (out / "tail.json").write_text(json.dumps(doc, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")
    inv = {"schema": "NFS4VROADTAIL1.invariants", "checks": checks, "total": len(checks),
           "passed": sum(1 for c in checks if c["ok"]), "failed": sum(1 for c in checks if not c["ok"])}
    (out / "invariants.json").write_text(json.dumps(inv, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")
    hashes = {name: {"bytes": (out / name).stat().st_size, "sha256": sha256_file(out / name)} for name in ("tail.json", "invariants.json")}
    (out / "sha256.json").write_text(json.dumps({"algorithm": "sha256", "files": hashes}, indent=2) + "\n", encoding="utf-8", newline="\n")
    (out / "SHA256SUMS").write_text("".join(f"{hashes[k]['sha256']}  {k}\n" for k in ("tail.json", "invariants.json")), encoding="utf-8", newline="\n")

    print(f"dump_vroad_tail: HILLS n={n} +56={hist(f56)[:4]} +60={hist(f60)[:4]}")
    print(f"  +64 all -1={all(v == -1 for v in i64)} +66 all -1={all(v == -1 for v in i66)}; +68={dict(Counter(lc))} +72={dict(Counter(rc))}")
    print(f"  lane_mask distinct={len(set(mask))} holes={holes} mask==[6-L,7+R]:{eqA} mask>=[7-L,6+R]:{supersetB}/{n}")
    print(f"  +80={dict(sorted(Counter(b80).items()))} +81={dict(sorted(Counter(b81).items()))} +82={dict(sorted(Counter(b82).items()))} +83={dict(sorted(Counter(b83).items()))}")
    print(f"  SPD loaded buffer == spdFA.bin: {spd_cmp.get('equals_loaded_buffer')} sha={spd_cmp['sha256'][:16]}.. ; target lane in mask {nib_in_mask}/{n}, in [6-L,7+R] {nib_in_A}/{n}")
    print(f"  cross-track: {len(survey_rows)} files, {total} records; i16 nonneg +64={nonneg64} +66={nonneg66}; mirror_ok={mirror_ok}")
    print(f"  invariants: {inv['passed']}/{inv['total']} PASS")
    for c in checks:
        if not c["ok"]:
            print(f"  FAIL {c['name']}: {c['detail']}")
    print(f"  artifacts -> {out.as_posix()}")
    return 0 if inv["failed"] == 0 else 1


if __name__ == "__main__":
    raise SystemExit(main())
