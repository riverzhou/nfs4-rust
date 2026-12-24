#!/usr/bin/env python3
"""Round 638 partial group 4: verify sub_4E9A50 / sub_4F3DD0 from dump numbers.

`sub_4F3DD0(racer)` (called from `sub_4F64E0`) either returns -32000.0 when
road_frame_normal.y bits <= 0x3DCCCCCD, or evaluates
`sub_4E9A50(racer+0xA4, racer+0xC8, racer+0x08)` and `sub_4F64E0` stores the
f32 result at racer+0xD8 (`road_height`).

The snapshot is taken in the middle of a tick: racer+0x08 (position) has
already been advanced, while the value of racer+0x08 at the moment of the
road query is still available as `last_road_position` (racer+0xE4, copied by
sub_4F3BF0).  Evaluating the retail rounding sequence on that dump value is
bit-exact for all eight racers in the three gameplay snapshots.

Usage:
    python tools/research/round638_p4_road_height.py \
        --root D:/GitHub/nfs4 --write-json docs/data/round638_p4_road_height_state.json

`--root` is only needed when this script runs from a git worktree that does
not carry the gitignored build/rdc dumps.  Dump values are read exclusively
through tools/research/dump_align_kit.py.
"""
from __future__ import annotations

import argparse
import json
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "research"))
import dump_align_kit as kit  # noqa: E402

RACER_TABLE = 0x661D98
RACER_STRIDE = 0xAD4
OFF_POSITION = 0x08
OFF_ROAD_FRAME_RIGHT = 0xA4
OFF_ROAD_FRAME_NORMAL = 0xB0
OFF_ROAD_FRAME_FORWARD = 0xBC
OFF_ROAD_FRAME_ORIGIN = 0xC8
OFF_ROAD_HEIGHT = 0xD8
OFF_LAST_ROAD_POSITION = 0xE4
THRESHOLD_BITS = 0x3DCCCCCD  # 0.1f32
FAR_SENTINEL_BITS = 0xC6FA0000  # -32000.0f32
GAMEPLAY_DUMPS = ("pairfinal", "inputlive", "inputlive2")
OTHER_DUMPS = ("gstatecheck", "gstatecheck2", "dialog", "pause")
SPECIAL_DUMPS = {
    "dialog": "build/recon/agent_round594/capture_A/attempt6/dialog_snapshot.full.bin",
    "pause": "build/recon/agent_round595/capture_C/pause_snapshot.full.bin",
}


def f32(x: float) -> float:
    return struct.unpack("<f", struct.pack("<f", x))[0]


def bits(x: float) -> int:
    return struct.unpack("<I", struct.pack("<f", x))[0]


def from_bits(x: int) -> float:
    return struct.unpack("<f", struct.pack("<I", x))[0]


def road_height(pos, origin, right, forward) -> float:
    """Retail x87 store sequence: f32 d, f32 dot results, f32 combine."""
    d = [f32(pos[i] - origin[i]) for i in range(3)]
    v9 = f32(d[0] * right[0] + d[1] * right[1] + d[2] * right[2])
    v11 = f32(d[0] * forward[0] + d[1] * forward[1] + d[2] * forward[2])
    planar = f32(v9 * right[1] + v11 * forward[1])
    return f32(planar + origin[1])


def read_vec3(dump: "kit.Dump", va: int):
    return list(struct.unpack("<3f", dump.read(va, 12)))


def racer_snapshot(dump: "kit.Dump", index: int) -> dict:
    base = RACER_TABLE + index * RACER_STRIDE
    return {
        "racer": index,
        "position": read_vec3(dump, base + OFF_POSITION),
        "last_road_position": read_vec3(dump, base + OFF_LAST_ROAD_POSITION),
        "road_frame_right": read_vec3(dump, base + OFF_ROAD_FRAME_RIGHT),
        "road_frame_forward": read_vec3(dump, base + OFF_ROAD_FRAME_FORWARD),
        "road_frame_origin": read_vec3(dump, base + OFF_ROAD_FRAME_ORIGIN),
        "road_frame_normal_y_bits": dump.u32(base + OFF_ROAD_FRAME_NORMAL + 4),
        "road_height_bits": dump.u32(base + OFF_ROAD_HEIGHT),
    }


def walk(dump: "kit.Dump", pos_key: str):
    out = []
    for i in range(8):
        r = racer_snapshot(dump, i)
        want = from_bits(r["road_height_bits"])
        got = road_height(
            r[pos_key], r["road_frame_origin"], r["road_frame_right"], r["road_frame_forward"]
        )
        out.append((i, want, got, bits(got) == r["road_height_bits"]))
    return out


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", default=str(ROOT))
    ap.add_argument("--write-json", default="")
    args = ap.parse_args()

    root = Path(args.root)
    rdc = root / "build" / "rdc"
    checks = 0
    summary = {"gameplay": {}, "other": {}, "threshold_branch": {}}
    reduced = {"schema": "round638_p4_road_height_state", "dumps": {}}

    for name in GAMEPLAY_DUMPS + OTHER_DUMPS:
        path = root / SPECIAL_DUMPS[name] if name in SPECIAL_DUMPS else rdc / f"{name}.full.bin"
        d = kit.Dump(name, path)
        rows = []
        for i in range(8):
            rows.append(racer_snapshot(d, i))
        exact_last = walk(d, "last_road_position")
        exact_pos = walk(d, "position")
        n_last = sum(1 for *_, ok in exact_last if ok)
        n_pos = sum(1 for *_, ok in exact_pos if ok)
        residual_pos = max(abs(g - w) for _, w, g, _ in exact_pos)
        low_normals = sum(
            1 for r in rows if struct.unpack("<i", struct.pack("<I", r["road_frame_normal_y_bits"]))[0] <= THRESHOLD_BITS
        )
        rh_bits = [r["road_height_bits"] for r in rows]
        entry = {
            "exact_with_last_road_position": n_last,
            "exact_with_position": n_pos,
            "max_position_residual": residual_pos,
            "normals_le_threshold": low_normals,
            "road_height_is_far_sentinel": rh_bits.count(FAR_SENTINEL_BITS),
            "road_height_all_zero": all(b == 0 for b in rh_bits),
        }
        summary["gameplay" if name in GAMEPLAY_DUMPS else "other"][name] = entry
        if name in GAMEPLAY_DUMPS:
            checks += 1
            assert n_last == 8, (name, "last_road_position exact", n_last)
            assert n_pos < 8, (name, "position must show mid-tick lag")
            assert low_normals == 0, (name, "threshold branch not observed")
            assert rh_bits.count(FAR_SENTINEL_BITS) == 0
            reduced["dumps"][name] = [
                {
                    "racer": r["racer"],
                    "last_road_position_bits": [bits(x) for x in r["last_road_position"]],
                    "road_frame_right_bits": [bits(x) for x in r["road_frame_right"]],
                    "road_frame_forward_bits": [bits(x) for x in r["road_frame_forward"]],
                    "road_frame_origin_bits": [bits(x) for x in r["road_frame_origin"]],
                    "road_frame_normal_y_bits": r["road_frame_normal_y_bits"],
                    "road_height_bits": r["road_height_bits"],
                }
                for r in rows
            ]
            checks += 8
        elif name == "dialog":
            # Racer table is all-zero here (normal.y bits 0 <= threshold but
            # road_height is 0, not -32000.0): a reset frame, not evidence
            # for either arithmetic branch.
            assert entry["road_height_all_zero"] and entry["road_height_is_far_sentinel"] == 0
        else:
            assert n_last == 0, (name, "gstate family is a stale/static frame")
        d.close()

    summary["checks"] = checks
    print(json.dumps(summary, indent=1))
    print(f"OK: {checks} checks; 24/24 gameplay racer road_height slots bit-exact")
    if args.write_json:
        out = Path(args.write_json)
        out.write_text(json.dumps(reduced, indent=1) + "\n", encoding="utf-8")
        print("wrote", out)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
