#!/usr/bin/env python3
"""Round 725: build the captured-state overlay + cloud grid from a cdb .writemem state.

State inputs = files written by the tick-boundary breakpoint (cdb `state_cdb_text`):
  <dir>/<prefix>_globals_853A80.bin, <prefix>_cloud_params_7C8580.bin,
  <prefix>_cloud_grid_pos_7C8B68.bin, <prefix>_cloud_grid_uvcolor_7C9354.bin,
  <prefix>_racer_count_661A64.bin, <prefix>_racer_ptrs_661AC8.bin,
  <prefix>_racer{0..7}_raw_ad4.bin, <prefix>_camera_raw_190.bin (camera object)
(no JSON hook state: these are raw memory dumps at a frozen tick boundary)

usage: s4_windbg_cap724_overlay.py <state_dir> <prefix> <out_tag> [<out_dir>]
  -> <out_dir>/r724_overlay_<out_tag>.json, r724_grid_<out_tag>.bin
"""
from __future__ import annotations

import hashlib
import json
import struct
import sys
from pathlib import Path

ROOT = Path(r"D:/GitHub/nfs4")
OUT = ROOT / "build/recon/round725"
R723 = ROOT / "build/recon/round723/r723_overlay_tick452.json"
R723_ROSTER = ["River", "Sleepy", "Bully", "Wild 1", "Scream", "Bogey", "Ace", "Gotcha"]


def u32(b, o):
    return struct.unpack_from("<I", b, o)[0]


def i32(b, o):
    return struct.unpack_from("<i", b, o)[0]


def f32(b, o):
    return struct.unpack_from("<f", b, o)[0]


def build(state_dir: Path, prefix: str, tag: str, out_dir: Path):
    S = lambda suffix: (state_dir / (prefix + suffix)).read_bytes()
    gl = S("_globals_853A80.bin")
    cp = S("_cloud_params_7C8580.bin")
    pos = S("_cloud_grid_pos_7C8B68.bin")
    uv = S("_cloud_grid_uvcolor_7C9354.bin")
    assert len(gl) == 0x100 and len(cp) == 0x60 and len(pos) == 2028 and len(uv) == 2028
    tick = u32(gl, 0xDC)
    start = u32(gl, 0xE4)
    limit = u32(gl, 0xE0)
    scroll_v = u32(cp, 0x28)
    scroll_u = u32(cp, 0x24)
    step_v = u32(cp, 0x20)
    count = u32(S("_racer_count_661A64.bin"), 0)
    ptrs = struct.unpack("<8I", S("_racer_ptrs_661AC8.bin"))
    racers = []
    for i in range(8):
        p = ptrs[i]
        if not p:
            continue
        raw = (state_dir / ("%s_racer%d_raw_ad4.bin" % (prefix, i))).read_bytes()
        assert len(raw) == 0xAD4
        nptr = u32(raw, 0x218)
        idx = (nptr - 0x7C4D64) // 0x70 if nptr >= 0x7C4D64 else -1
        name = R723_ROSTER[idx] if 0 <= idx < 8 else None
        entry = {
            "i": i,
            "ptr": "0x%x" % p,
            "pos": [f32(raw, 8), f32(raw, 12), f32(raw, 16)],
            "raw_ad4": raw.hex(),
            "_slot": i32(raw, 0x1E8),
            "_rank": i32(raw, 0x2A4),
            "_name": name,
            "_name_ptr": "0x%x" % nptr,
            "_hsv": [u32(raw, 0xA20), u32(raw, 0xA24), u32(raw, 0xA28)],
            "_model": raw[0x1DC:0x1E0].decode("ascii", "replace"),
        }
        racers.append(entry)

    cam = S("_camera_raw_190.bin")
    assert len(cam) == 0x190
    camera = {
        # the pointer itself was used by the .cdb script but not written to disk in
        # R724; in run8/R723 the camera object is the same 0x65b030 object.
        "ptr": "0x65b030",
        "kind": u32(cam, 0),
        "pos": [f32(cam, 0x14), f32(cam, 0x18), f32(cam, 0x1C)],
        "right": [f32(cam, 0x2C), f32(cam, 0x30), f32(cam, 0x34)],
        "up": [f32(cam, 0x38), f32(cam, 0x3C), f32(cam, 0x40)],
        "forward": [f32(cam, 0x44), f32(cam, 0x48), f32(cam, 0x4C)],
        "lens": f32(cam, 0x54),
        "raw_190_sha256": hashlib.sha256(cam).hexdigest(),
    }

    hud = sorted(
        [{"grid_slot": r["_slot"], "rank": r["_rank"], "name": r["_name"], "paint_hsv": r["_hsv"]} for r in racers],
        key=lambda e: e["grid_slot"],
    )
    assert all(e["name"] for e in hud) and [e["grid_slot"] for e in hud] == list(range(8))

    out = json.loads(R723.read_text(encoding="utf-8"))   # schema + carried knobs
    out["captured_tick"] = tick
    out["start_tick"] = start
    out["limit_tick"] = limit
    out["racer_count"] = count
    out["tick451_racers"] = [{"i": r["i"], "ptr": r["ptr"], "pos": r["pos"], "raw_ad4": r["raw_ad4"]}
                             for r in racers]
    out["tick451_camera"] = camera
    out["hud_opponents"] = hud
    out["v6d_models"] = [r["_model"] for r in racers]
    out["hud_map_mode"] = 1
    out["hud_best_lap_ticks"] = 6006
    out["source_run"] = (
        "round725 cdb breakpoint exact frame (state_dir=%s prefix=%s): tick=%d "
        "scroll_v=0x%08x start=%d limit=%d; state = .writemem at 0x51BD7A (post-incl) while "
        "cdb held the whole process frozen; grid = same-run 0x7C8B68/0x7C9354." %
        (state_dir.name, prefix, tick, scroll_v, start, limit))
    out["provenance"] = {
        "run": "round725_windbg",
        "state_dir": str(state_dir),
        "state_prefix": prefix,
        "captured_tick": tick,
        "start_tick": start,
        "limit_tick": limit,
        "scroll_v_bits": "0x%08x" % scroll_v,
        "scroll_u_bits": "0x%08x" % scroll_u,
        "cloud_step_v_bits": "0x%08x" % step_v,
        "camera_ptr": camera["ptr"],
        "racers_source": "cdb .writemem at 0x51BD7A (tick boundary; racer raw_ad4/pos)",
        "camera_source": "cdb .writemem (camera object raw 0x190)",
        "cloud_source": "cdb .writemem (grid 0x7C8B68/0x7C9354, scroll 0x7C85A8)",
        "cloud_grid_file_sha256": hashlib.sha256(pos + uv).hexdigest(),
    }
    out["_round725_note"] = (
        "Round725 cdb exact-frame state at tick %d (0x51BD7A post-incl breakpoint, whole process "
        "frozen; .writemem state). overlay schema = R723/R722 v6d_captured_state_overlay_round507. "
        "hud_opponents names from roster index (racer raw +0x218 -> 0x7C4D64+0x70*i), rank +0x2A4, "
        "grid_slot +0x1E8, paint_hsv +0xA20..; verified against the 4K frame's POSITION list." % tick)

    G = out_dir / ("r725_grid_%s.bin" % tag)
    G.write_bytes(pos + uv)
    O = out_dir / ("r725_overlay_%s.json" % tag)
    O.write_text(json.dumps(out, indent=1), encoding="utf-8")
    print("overlay", O, "sha", hashlib.sha256(O.read_bytes()).hexdigest())
    print("grid", G, "sha", hashlib.sha256(G.read_bytes()).hexdigest())
    print("tick", tick, "start", start, "limit", limit, "scroll_v", hex(scroll_v), "step_v", hex(step_v))
    print("hud", json.dumps(hud))
    print("camera", json.dumps({k: camera[k] for k in ("pos", "right", "up", "forward", "lens")}))
    print("models", out["v6d_models"])
    return O


if __name__ == "__main__":
    sd = Path(sys.argv[1]); prefix = sys.argv[2]; tag = sys.argv[3]
    od = Path(sys.argv[4]) if len(sys.argv) > 4 else OUT
    build(sd, prefix, tag, od)
