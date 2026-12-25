#!/usr/bin/env python3
"""Round 676 stage 1 — ACTIVE-RACE capture with the FIXED W throttle binding.

ONE controlled launch of a fresh copy of the retail game (E:/NFS4 is copied to
target/tmp/retail676s1cap and never written), entered through the untouched
historical keyboard path (menu_ready_launcher + auto_race.py), with a late
Frida attach at tick>=1.  The driver reads, at fixed sim ticks relative to
dword_853B64 (start tick), the 8 Racer layouts (0xAD4 B each), the two
CameraPose slots (400 B), 8 RacerInfo (112 B), 8 AgentBlock (104 B) and the 4
FogRegion (36 B) — every remaining stage-1 gap byte, in the same 24,848-byte
format as round 674.

Round 675 proved the old W press only decoded as gear7: the active 15-entry
binding table had no keyboard throttle.  This driver therefore patches the
temp copy's SAVEDATA/config.dat BEFORE launch (Round675 method A,
live_key_capture.patch_config_dat_bindings) so slot2(throttle)=W and
slot0/1/3=A/D/S.  At attach it reads the live 15-dword active table; only if
that is not the patched table does it fall back to method B
(rebind_drive_keys_keyboard, WriteProcessMemory).  It then focuses the game
window (focus_foreground verifies GetForegroundWindow==hwnd) and holds W via
the existing live_key_capture.send_scan SendInput path.

Schedule (ticks relative to start_tick): -1, +32, +64, +128, +192, +320, +640
plus extras +768/+896/+1024/+1152/+1280 (12 timepoints, same as round 674).
After +256 the driver weaves with held D/A pulses (W stays down) to make an
off-road / wall-hit sample likely.  Event-triggered snapshots: as soon as
wheel_impact_mask/ticks, road_query_fallback_code, a one-tick collision field
(collision_event_code/collision_strength/collision_other_racer_ptr) or the
vehicle_reset_flag is nonzero, a "hit" snapshot is taken immediately and
again at +1/+16/+64 ticks.  Each snapshot records tick before/after (torn).

Usage:  python s1_capture676.py selfcheck | prepare | run | finalize | all
"""
from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
import os
import re
import shutil
import struct
import subprocess
import sys
import time
import traceback
from pathlib import Path

import psutil

ROOT = Path(r"D:/GitHub/nfs4")
SRC = Path(r"E:/NFS4")
DST = ROOT / "target/tmp/retail676s1cap"
OUT = ROOT / "build/recon/round676/s1_capture"
TOOLS = Path(__file__).resolve().parent
HOOK_JS = TOOLS / "s1_capture676_hook.js"
QUANT = ROOT / "build/recon/round676/s1_capture676_quant_before.json"
LEDGER = ROOT / "build/recon/round676/s1_capture676_gap_ledger_before.json"

# active driver bindings (Round 675) and live input/telemetry addresses
ACTIVE_BINDINGS_VA = 0x81AAC0
INPUT_STATE_VA = 0x81AC38          # 4 B: steer, throttle, brake, flags nibble
SCAN_ARRAY_VA = 0x5C3AD0          # byte[scan]; W = scan 0x11
GEAR_LATCH_VA = 0x81A898
GEAR_CONSUMED_VA = 0x81A894
INPUT_CACHE_VA = 0x8554B0

TICK = 0x853B5C
START_TICK = 0x853B64
LIMIT_TICK = 0x853B60
RACER_COUNT = 0x661A64
RACER_TABLE = 0x661AC8
CAMERA_SLOTS = 0x661950
CAMERA_OVERRIDE = 0x661958
CAMERA_TARGETS = 0x661D08
RACER_INFO = 0x7C4D64
AGENT_BLOCK = 0x5CB588
FOG_COUNT = 0x7C85F4
FOG_REGION = 0x7C85F8

RACER_LEN = 2772
CAM_LEN = 400
INFO_LEN = 112
AGENT_LEN = 104
FOG_LEN = 36
RAW_LEN = 8 * RACER_LEN + 2 * CAM_LEN + 8 * INFO_LEN + 8 * AGENT_LEN + 4 * FOG_LEN

OFF_RACERS = 0
OFF_CAMERA = 8 * RACER_LEN
OFF_INFO = OFF_CAMERA + 2 * CAM_LEN
OFF_AGENT = OFF_INFO + 8 * INFO_LEN
OFF_FOG = OFF_AGENT + 8 * AGENT_LEN

VULKANA_RETAIL_SHA = "9c5afe8fb4edc7001d6b3721ab1217d0cbbcd178d5cd0e2980f339f94f72be9f"

# (relative tick, tag); nominal campaign timepoints first, then the extras.
SCHEDULE = [
    (-1, "prestart_m1"),
    (32, "start_p032"),
    (64, "start_p064"),
    (128, "start_p128"),
    (192, "start_p192"),
    (320, "start_p320"),
    (640, "start_p640"),
    (768, "extra_p768"),
    (896, "extra_p896"),
    (1024, "extra_p1024"),
    (1152, "extra_p1152"),
    (1280, "extra_p1280"),
]
EVENT_DELAY = 16
STOP_REL = 1400
MAX_POLL_S = 150.0
HOLD_VK = 0x57  # W; sent via existing live_key_capture.send_scan
STEER_RIGHT_VK = 0x44  # D
STEER_LEFT_VK = 0x41   # A
# (start-relative tick, vk, hold ticks): alternating held pulses after the
# straight-line acceleration phase.  W stays down the whole time.
STEER_PULSES = [
    (256, STEER_RIGHT_VK, 64),
    (384, STEER_LEFT_VK, 64),
    (512, STEER_RIGHT_VK, 64),
    (640, STEER_LEFT_VK, 64),
    (768, STEER_RIGHT_VK, 64),
    (896, STEER_LEFT_VK, 64),
    (1024, STEER_RIGHT_VK, 64),
    (1152, STEER_LEFT_VK, 64),
    (1280, STEER_RIGHT_VK, 64),
]
EVENT_KINDS = ("collision_fields", "wheel_impact", "offroad", "vehicle_reset")
EVENT_POST_OFFSETS = (1, 16, 64)


def sha(p: Path) -> str:
    h = hashlib.sha256()
    with open(p, "rb") as f:
        for b in iter(lambda: f.read(1 << 20), b""):
            h.update(b)
    return h.hexdigest()


def manifest(root: Path) -> dict:
    files = []
    total = 0
    for p in sorted(root.rglob("*")):
        if p.is_file():
            st = p.stat()
            files.append({"path": str(p.relative_to(root)).replace("\\", "/"),
                          "size": st.st_size, "sha256": sha(p)})
            total += st.st_size
    h = hashlib.sha256()
    for f in files:
        h.update((f["path"] + "|" + str(f["size"]) + "|" + f["sha256"] + "\n").encode())
    return {"files": len(files), "bytes": total, "tree_sha256": h.hexdigest(), "manifest": files}


def nfs4_leftovers():
    out = []
    for q in psutil.process_iter(["pid", "name", "exe"]):
        try:
            if (q.info.get("name") or "").lower() == "nfs4.exe":
                out.append({"pid": q.info["pid"], "name": q.info.get("name"), "exe": q.info.get("exe")})
        except Exception:
            pass
    return out


def load_ledger():
    with open(LEDGER, encoding="utf-8") as f:
        led = json.load(f)
    gaps = {}
    for L in led["layouts"]:
        gaps[L["layout"]] = [(g["start"], g["end"]) for g in L["gaps"]]
    return gaps


def ensure_ledger() -> None:
    """Regenerate the current (Round675, 25-gap) ledger from docs/memory_symbols.yaml.

    quantify_unknown_gaps.py is the single source of truth for the gap list.
    Its JSON is converted to the ledger shape the round674 scripts expect.
    """
    QUANT.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run(
        [sys.executable, str(TOOLS / "quantify_unknown_gaps.py"), "--json", str(QUANT)],
        cwd=str(ROOT), check=True, stdout=subprocess.DEVNULL,
    )
    q = json.loads(QUANT.read_text(encoding="utf-8"))
    layouts = []
    for L in q["layouts"]:
        gaps = []
        for g in L["gaps"]:
            gid = "%s:0x%03X..0x%03X" % (L["layout"], g["start"], g["end"])
            gaps.append({"id": gid, "layout": L["layout"], "start": g["start"],
                         "end": g["end"], "bytes": g["bytes"]})
        layouts.append({"layout": L["layout"], "stride": L["stride"],
                        "fields": L["fields"], "gap_count": len(gaps),
                        "gaps": gaps})
    led = {
        "schema": "nfs4-layout-gap-ledger-v1",
        "round": 676,
        "phase": "stage1-capture676-before",
        "yaml_sha256": sha(ROOT / "docs/memory_symbols.yaml"),
        "quant_json_sha256": sha(QUANT),
        "layouts": layouts,
    }
    LEDGER.write_text(json.dumps(led, indent=1), encoding="utf-8")
    print("ledger gaps:", {L["layout"]: len(L["gaps"]) for L in layouts},
          "bytes:", sum(g["bytes"] for L in layouts for g in L["gaps"]), flush=True)


def _load_lkc():
    spec = importlib.util.spec_from_file_location(
        "live_key_capture", str(TOOLS / "live_key_capture.py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def topo_config_patch_info() -> dict:
    """Re-read the patched copy's raw19 block and confirm it is still the W-throttle table."""
    import struct as _st
    p = DST / "SAVEDATA/config.dat"
    if not p.exists():
        return {"ok": False, "error": "missing copy config.dat"}
    raw = p.read_bytes()
    blk = _st.unpack_from("<19I", raw, 0xB20)
    return {"ok": blk[2] == 0x57001104 and blk[0] == 0x44002004 and blk[1] == 0x41001E04
            and blk[3] == 0x53001F04,
            "raw19_hex": [f"0x{x:08X}" for x in blk],
            "config_sha256": hashlib.sha256(raw).hexdigest()}


def prepare() -> int:
    OUT.mkdir(parents=True, exist_ok=True)
    ensure_ledger()
    ref = nfs4_leftovers()
    if ref:
        print("refusing: leftover nfs4.exe processes", ref, flush=True)
        return 2
    before = manifest(SRC)
    (OUT / "source_manifest_before.json").write_text(json.dumps(before), encoding="utf-8")
    print("source", before["files"], before["bytes"], before["tree_sha256"], flush=True)
    if DST.exists():
        print("refusing: destination exists", DST, flush=True)
        return 3
    rc = subprocess.run([
        "robocopy", str(SRC), str(DST), "/E", "/COPY:DAT", "/DCOPY:T", "/XJ",
        "/R:1", "/W:1", "/NFL", "/NDL", "/NJH", "/NJS", "/NP",
    ], stdout=subprocess.DEVNULL).returncode
    print("robocopy rc", rc, flush=True)
    if rc not in (0, 1):
        return 4
    after_copy = manifest(DST)
    same = [(f["path"], f["size"], f["sha256"]) for f in before["manifest"]] == [
        (f["path"], f["size"], f["sha256"]) for f in after_copy["manifest"]]
    print("copy files", after_copy["files"], "bytes", after_copy["bytes"], "match", same, flush=True)
    if not same:
        return 5

    ini = DST / "nfs4.ini"
    before_ini = ini.read_bytes()
    new_ini = re.sub(rb"NoMovies\s*=\s*\d+", b"NoMovies=1", before_ini)
    assert new_ini != before_ini, "NoMovies entry not found"
    ini.write_bytes(new_ini)

    vk = DST / "drivers/vulkan/vulkana.dll"
    bak = DST / "drivers/vulkan/vulkana.dll.retail.bak"
    before_sha = sha(vk)
    bak_sha = sha(bak)
    assert bak_sha == VULKANA_RETAIL_SHA, bak_sha
    shutil.copyfile(bak, vk)
    after_sha = sha(vk)

    # Round 675 fix A: W-throttle in the TEMP COPY's config.dat (never E:\NFS4).
    lkc_mod = _load_lkc()
    cfg_p = DST / "SAVEDATA/config.dat"
    cfg_before_sha = sha(cfg_p)
    cfg_patch = lkc_mod.patch_config_dat_bindings(cfg_p)
    cfg_after_sha = sha(cfg_p) if cfg_p.exists() else None
    if cfg_p.exists():
        cfg_patch["config_sha256_after"] = cfg_after_sha
        cfg_patch["copy_config_check"] = topo_config_patch_info()

    src_after = manifest(SRC)
    record = {
        "source": str(SRC), "copy": str(DST),
        "source_before": {k: before[k] for k in ("files", "bytes", "tree_sha256")},
        "source_after": {k: src_after[k] for k in ("files", "bytes", "tree_sha256")},
        "source_unchanged": before["tree_sha256"] == src_after["tree_sha256"],
        "copy_matches_source_before_ini_edit": same,
        "nfs4_ini_before_sha256": hashlib.sha256(before_ini).hexdigest(),
        "nfs4_ini_after_sha256": hashlib.sha256(new_ini).hexdigest(),
        "nfs4_ini_edit": "copy-only NoMovies -> 1",
        "vulkana_before_sha256": before_sha,
        "vulkana_retail_bak_sha256": bak_sha,
        "vulkana_after_sha256": after_sha,
        "vulkana_edit": "copy-only: vulkana.dll <- vulkana.dll.retail.bak (retail THRASH driver)",
        "config_bindings_patch": cfg_patch,
        "config_bindings_before_sha256": cfg_before_sha,
        "config_bindings_edit": "copy-only SAVEDATA/config.dat raw19@0xB20: A/D throttle W brake S (Round675 method A)",
        "nfs4_exe_sha256": sha(DST / "nfs4.exe"),
        "source_manifest_final": {k: src_after[k] for k in ("files", "bytes", "tree_sha256")},
    }
    (OUT / "prepare_copy.json").write_text(json.dumps(record, indent=2), encoding="utf-8")
    if not cfg_patch.get("ok"):
        print("refusing: config.dat binding patch failed", json.dumps(cfg_patch)[:500], flush=True)
        return 7
    return 0 if record["source_unchanged"] else 6


def _load_mrl():
    spec = importlib.util.spec_from_file_location(
        "menu_ready_launcher", str(ROOT / "tools/memory_recon/menu_ready_launcher.py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def _u32(b, off=0):
    return int.from_bytes(b[off:off + 4], "little")


def _u16(b, off=0):
    return int.from_bytes(b[off:off + 2], "little")


def _f32b(b, off=0):
    return struct.unpack_from("<f", b, off)[0]


def _f32x3(b, off=0):
    return [round(x, 6) for x in struct.unpack_from("<3f", b, off)]


def live_probe(h, mrl):
    """One read-only per-tick sample: input pipeline + racer0 throttle/speed.

    All addresses are the ones established in Round 675: 0x81AC38 byte1 is the
    decoded throttle (255 when the keyboard binding fires), 0x5C3AD0[0x11] is
    the W scan byte, racer0+0x550 throttle_amount and +0x824 speed_mps.
    """
    out = {}
    b = mrl.read_memory(h, INPUT_STATE_VA, 4)
    if b is not None:
        out["in_steer"] = b[0]
        out["in_throttle"] = b[1]
        out["in_brake"] = b[2]
        out["in_flags"] = b[3]
    b = mrl.read_memory(h, SCAN_ARRAY_VA + 0x11, 1)
    if b is not None:
        out["scan_w"] = b[0]
    v = mrl.read_u32(h, GEAR_LATCH_VA)
    if v is not None:
        out["gear_latch"] = v
    v = mrl.read_u32(h, GEAR_CONSUMED_VA)
    if v is not None:
        out["gear_consumed"] = v
    v = mrl.read_u32(h, INPUT_CACHE_VA)
    if v is not None:
        out["input_cache"] = v

    tab = mrl.read_memory(h, RACER_TABLE, 4)
    if not tab:
        return out
    pv = _u32(tab)
    if not pv:
        return out
    b = mrl.read_memory(h, pv + 0x44C, 8)
    if b is not None:
        out["throttle_request"] = b[0]
        out["brake_request"] = b[1]
        out["requested_gear"] = b[2]
        out["throttle_input"] = b[4]
        out["brake_input"] = b[5]
        out["previous_gear"] = b[6]
        out["current_gear"] = b[7]
    b = mrl.read_memory(h, pv + 0x43C, 4)
    if b is not None:
        out["local_velocity_forward"] = round(_f32b(b), 6)
    b = mrl.read_memory(h, pv + 0x550, 4)
    if b is not None:
        out["throttle_amount"] = round(_f32b(b), 6)
    b = mrl.read_memory(h, pv + 0x824, 4)
    if b is not None:
        out["speed_mps"] = round(_f32b(b), 6)
    b = mrl.read_memory(h, pv + 0x144, 4)
    if b is not None:
        out["road_query_fallback_code"] = _u32(b)
    b = mrl.read_memory(h, pv + 0xA00, 0x14)
    if b is not None:
        out["wheel_impact_mask"] = _u32(b, 0x0C)
        out["wheel_impact_ticks"] = _u32(b, 0x10)
    b = mrl.read_memory(h, pv + 0x1A4, 0x30)
    if b is not None:
        out["vehicle_reset_flag"] = _u16(b, 0)
        out["collision_other_racer_ptr"] = _u32(b, 4)
        sb = _u32(b, 8)
        out["collision_strength"] = round(_f32b(b, 8), 6)
        out["collision_strength_bits"] = "0x%08X" % sb
        out["collision_event_code"] = _u32(b, 0x24)
        out["timer_1CC"] = _u32(b, 0x28)
        out["timer_1D0"] = _u32(b, 0x2C)
    b = mrl.read_memory(h, pv + 0xF8, 4)
    if b is not None:
        out["road_node"] = _u32(b)
    return out


def detect_events(h, mrl, tk, events, record_event):
    """One read-only event scan over all 8 racers at sim tick ``tk``.

    Kinds (each recorded only on its first occurrence by record_event):
      wheel_impact   : 0xA0C wheel mask or 0xA10 impact ticks != 0
      offroad        : 0x144 road_query_fallback_code != 0
      collision_fields: one-tick 0x1AC/0x1C8 or 0x1A8 != 0
      vehicle_reset  : 0x1A4 u16 reset flag != 0
    """
    tab = mrl.read_memory(h, RACER_TABLE, 32)
    if not tab:
        return
    for i in range(8):
        pv = _u32(tab, i * 4)
        if not pv:
            continue
        w = mrl.read_memory(h, pv + 0xA00, 0x14)
        if w is not None:
            mask = _u32(w, 0x0C)
            ticks = _u32(w, 0x10)
            if (mask or ticks) and events["wheel_impact"] is None:
                record_event("wheel_impact", {
                    "tick": tk, "racer": i, "mask": mask, "impact_ticks": ticks})
        fb = mrl.read_memory(h, pv + 0x144, 4)
        if fb is not None:
            code = _u32(fb)
            if code and events["offroad"] is None:
                record_event("offroad", {
                    "tick": tk, "racer": i, "fallback_code": code})
        c = mrl.read_memory(h, pv + 0x1A4, 0x30)
        if c is not None:
            reset = _u16(c, 0)
            other = _u32(c, 4)
            strength = _u32(c, 8)
            event_code = _u32(c, 0x24)
            if (event_code or strength or other) and events["collision_fields"] is None:
                record_event("collision_fields", {
                    "tick": tk, "racer": i,
                    "collision_event_code": event_code,
                    "collision_strength": round(_f32b(c, 8), 6),
                    "collision_strength_bits": "0x%08X" % strength,
                    "collision_other_racer_ptr": "0x%08X" % other,
                    "collision_impulse": _f32x3(c, 0x0C),
                    "collision_point": _f32x3(c, 0x18),
                    "timer_1CC": _u32(c, 0x28), "timer_1D0": _u32(c, 0x2C),
                    "reset_flag": reset})
            if reset and events["vehicle_reset"] is None:
                record_event("vehicle_reset", {
                    "tick": tk, "racer": i, "reset_flag": reset,
                    "timer_1CC": _u32(c, 0x28), "timer_1D0": _u32(c, 0x2C)})


def gap_slices(ledger_gaps):
    """[(layout, start, end, instance_count, base offset in RAW_LEN)]."""
    out = []
    for layout, ranges in ledger_gaps.items():
        if layout == "Racer":
            base, step, n = OFF_RACERS, RACER_LEN, 8
        elif layout == "CameraPose":
            base, step, n = OFF_CAMERA, CAM_LEN, 2
        elif layout == "RacerInfo":
            base, step, n = OFF_INFO, INFO_LEN, 8
        elif layout == "AgentBlock":
            base, step, n = OFF_AGENT, AGENT_LEN, 8
        elif layout == "FogRegion":
            base, step, n = OFF_FOG, FOG_LEN, 4
            continue
        for s, e in ranges:
            out.append((layout, s, e, n, base, step))
    return out


class Driver:
    def __init__(self, pid, h, mrl, gaps):
        self.pid = pid
        self.h = h
        self.mrl = mrl
        self.gaps = gaps
        self.snapshots = []
        self.tick_samples = []
        self.errors = []
        self.start_tick = None
        self.limit_tick = None

    def snapshot(self, tag, target_tick):
        h = self.h
        tb = self.mrl.read_u32(h, TICK)
        cnt = self.mrl.read_u32(h, RACER_COUNT)
        if cnt is None:
            cnt = 0
        cnt = max(0, min(8, cnt))
        tab = self.mrl.read_memory(h, RACER_TABLE, 32)
        ptrs = [(_u32(tab, i * 4) if tab else 0) for i in range(8)]
        buf = bytearray(RAW_LEN)
        got = {"racers": [], "cameras": []}
        for i in range(8):
            pv = ptrs[i]
            if pv:
                b = self.mrl.read_memory(h, pv, RACER_LEN)
                if b is not None:
                    buf[OFF_RACERS + i * RACER_LEN:OFF_RACERS + (i + 1) * RACER_LEN] = b
                    got["racers"].append(i)
        cam_ptrs = [0, 0]
        cam_kinds = [None, None]
        for slot in range(2):
            ov = self.mrl.read_u32(h, CAMERA_OVERRIDE + 4 * slot)
            bs = self.mrl.read_u32(h, CAMERA_SLOTS + 4 * slot)
            pv = ov or bs or 0
            cam_ptrs[slot] = pv
            if pv:
                b = self.mrl.read_memory(h, pv, CAM_LEN)
                if b is not None:
                    buf[OFF_CAMERA + slot * CAM_LEN:OFF_CAMERA + (slot + 1) * CAM_LEN] = b
                    cam_kinds[slot] = _u32(b, 0)
                    got["cameras"].append(slot)
        info = self.mrl.read_memory(h, RACER_INFO, 8 * INFO_LEN)
        if info is not None:
            buf[OFF_INFO:OFF_INFO + 8 * INFO_LEN] = info
        agent = self.mrl.read_memory(h, AGENT_BLOCK, 8 * AGENT_LEN)
        if agent is not None:
            buf[OFF_AGENT:OFF_AGENT + 8 * AGENT_LEN] = agent
        fog = self.mrl.read_memory(h, FOG_REGION, 4 * FOG_LEN)
        if fog is not None:
            buf[OFF_FOG:OFF_FOG + 4 * FOG_LEN] = fog
        fog_count = self.mrl.read_u32(h, FOG_COUNT)
        targets = self.mrl.read_memory(h, CAMERA_TARGETS, 8)
        ta = self.mrl.read_u32(h, TICK)
        st = self.mrl.read_u32(h, START_TICK)
        lt = self.mrl.read_u32(h, LIMIT_TICK)

        raw = bytes(buf)
        fn = OUT / ("snap_%s.bin" % tag)
        fn.write_bytes(raw)
        gap_hex = {}
        for (layout, s, e, n, base, step) in self.gaps:
            arr = []
            for i in range(n):
                off = base + i * step + s
                arr.append(raw[off:off + (e - s)].hex())
            key = "%s:0x%03X..0x%03X" % (layout, s, e)
            gap_hex[key] = arr
        rec = {
            "tag": tag, "target_tick": target_tick,
            "tick_before": tb, "tick_after": ta,
            "torn": (tb != ta),
            "start_tick": st, "limit_tick": lt,
            "racer_count": cnt,
            "racer_ptrs": ptrs,
            "racer_slots_read": got["racers"],
            "camera_ptrs": cam_ptrs, "camera_kinds": cam_kinds,
            "camera_slots_read": got["cameras"],
            "camera_targets": [(_u32(targets, i * 4) if targets else None) for i in range(2)],
            "fog_count": fog_count,
            "bin": fn.name, "bin_bytes": len(raw), "bin_sha256": hashlib.sha256(raw).hexdigest(),
            "offsets": {"racers": OFF_RACERS, "camera": OFF_CAMERA, "info": OFF_INFO,
                        "agent": OFF_AGENT, "fog": OFF_FOG},
            "gap_hex": gap_hex,
        }
        (OUT / ("snap_%s.json" % tag)).write_text(json.dumps(rec, indent=1), encoding="utf-8")
        self.snapshots.append(rec)
        print("SNAP", tag, "target", target_tick, "tick", tb, "->", ta, "torn", tb != ta,
              "kinds", cam_kinds, flush=True)
        return rec


def run_capture() -> int:
    global mrl, lkc, ar, frida
    OUT.mkdir(parents=True, exist_ok=True)
    ref = nfs4_leftovers()
    if ref:
        print("refusing: nfs4.exe already running", ref, flush=True)
        return 3
    exe = DST / "nfs4.exe"
    if not exe.exists():
        print("missing exe", exe, flush=True)
        return 2
    if sha(DST / "drivers/vulkan/vulkana.dll") != VULKANA_RETAIL_SHA:
        print("refusing: copy does not carry the retail vulkana driver", flush=True)
        return 4
    prep_path = OUT / "prepare_copy.json"
    if not prep_path.exists():
        print("refusing: prepare_copy.json missing (run prepare first)", flush=True)
        return 6
    prep = json.loads(prep_path.read_text(encoding="utf-8"))
    cfgchk = topo_config_patch_info()
    if not (prep.get("config_bindings_patch", {}).get("ok") and cfgchk.get("ok")):
        print("refusing: copy config.dat is not the Round675 W-throttle table",
              json.dumps(cfgchk)[:500], flush=True)
        return 7

    def _load(name, path):
        spec = importlib.util.spec_from_file_location(name, str(path))
        mod = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(mod)
        return mod

    mrl = _load("menu_ready_launcher", TOOLS / "menu_ready_launcher.py")
    ar = _load("auto_race", TOOLS / "auto_race.py")
    lkc = _load("live_key_capture", TOOLS / "live_key_capture.py")
    import frida as _frida
    frida = _frida
    if not LEDGER.exists():
        ensure_ledger()
    gaps = gap_slices(load_ledger())

    env = os.environ.copy()
    for k in ("NFS4_AUTORACE", "NFS4_MEMORY_SNAPSHOT", "ENABLE_VULKAN_RENDERDOC_CAPTURE",
              "VK_LAYER_PATH", "NFS4_THRASH_LOG"):
        env.pop(k, None)
    launch_log = open(OUT / "retail_launch.log", "wb")
    auto_log = open(OUT / "auto_race_stdout.log", "wb")

    tlaunch = time.time()
    p = subprocess.Popen([str(exe)], cwd=str(DST), env=env,
                         stdout=launch_log, stderr=subprocess.STDOUT)
    pid = p.pid
    print("PID", pid, "LAUNCH", time.strftime("%H:%M:%S"), flush=True)
    h = None
    sess = agent = arp = None
    drv = None
    sent_throttle = False
    steer_state = {"idx": 0, "down_vk": None, "up_at": None}
    live_series = []
    drv_meta = {"pid": pid, "launch_utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime(tlaunch)),
                "t0": tlaunch, "attach_tick": None, "errors": [], "state": {},
                "config_bindings_precheck": cfgchk}
    try:
        time.sleep(0.3)
        h = mrl.open_process(pid)
        if not h:
            raise RuntimeError("OpenProcess failed")
        gate = mrl.wait_for_main_menu(pid, timeout_s=120.0, stable_s=0.25, poll_s=0.04,
                                      log_path=OUT / "main_menu_wait.jsonl")
        if gate is None:
            raise RuntimeError("main menu ready predicate not observed")
        drv_meta["gate"] = gate
        (OUT / "menu_ready_gate.json").write_text(json.dumps(gate, indent=1), encoding="utf-8")
        print("MENU_READY wait_s", gate.get("wait_s"), flush=True)
        t0 = time.time()
        drv_meta["t0_after_gate"] = t0
        arp = mrl.start_auto_race(pid, OUT / "unused.trigger", stdout=auto_log,
                                  menu_settle=0.3, race_load=30.0, snapshot_timeout=0.2)
        print("AUTO_RACE_STARTED", arp.pid, flush=True)

        attach_tick = None
        while time.time() - t0 < 90:
            tk = mrl.read_u32(h, TICK)
            if tk is not None and tk >= 1:
                attach_tick = tk
                break
            time.sleep(0.02)
        if attach_tick is None:
            raise RuntimeError("race did not start ticking (auto_race rc=%s)" % arp.poll())
        drv_meta["attach_tick"] = attach_tick
        print("LATE_ATTACH tick", attach_tick, "t", round(time.time() - t0, 3), flush=True)

        drv = Driver(pid, h, mrl, gaps)
        start_tick = mrl.read_u32(h, START_TICK)
        drv.start_tick = start_tick
        drv.limit_tick = mrl.read_u32(h, LIMIT_TICK)
        drv_meta["start_tick_at_attach"] = start_tick
        print("START_TICK", start_tick, "LIMIT", drv.limit_tick, flush=True)

        # Round675 method A verification: the live table must be the patched one.
        expected_active = [int(x, 16) for x in prep["config_bindings_patch"]["new_active15"]]
        act0 = lkc.read_active_bindings(pid)
        drv_meta["active_bindings_at_attach"] = act0
        got_active = [int(x, 16) for x in act0["raw"]] if act0 else None
        drv_meta["active_bindings_match_patched"] = (got_active == expected_active)
        print("ACTIVE_BINDINGS match", got_active == expected_active,
              "slot2", (act0 or {}).get("raw", [None] * 15)[2], flush=True)
        if got_active != expected_active:
            # Round675 method B fallback (only when method A did not take).
            fb = lkc.rebind_drive_keys_keyboard(pid)
            drv_meta["binding_fallback_write"] = fb
            act1 = lkc.read_active_bindings(pid)
            drv_meta["active_bindings_after_fallback"] = act1
            got_active = [int(x, 16) for x in act1["raw"]] if act1 else None
            print("BINDING_FALLBACK", json.dumps(fb)[:500], flush=True)
        # After method B the untouched slots 4..14 still carry the old table, so
        # "drive keys correct" (slots 0..3 == expected) is the right criterion.
        drv_meta["active_bindings_drive_ok"] = bool(
            got_active and got_active[:4] == expected_active[:4]
            and got_active[2] == 0x57001104)
        drv_meta["active_bindings_final_ok"] = drv_meta["active_bindings_drive_ok"]

        sess = frida.attach(pid)
        agent = sess.create_script(HOOK_JS.read_text(encoding="utf-8"))

        def onmsg(m, d):
            print("MSG", json.dumps(m)[:300], flush=True)

        agent.on("message", onmsg)
        agent.load()
        setup_res = agent.exports_sync.setup()
        install_res = agent.exports_sync.install()
        drv_meta["setup"] = setup_res
        drv_meta["install"] = install_res
        print("HOOK_INSTALL", json.dumps(install_res)[:900], flush=True)

        pending = [(rel, tag) for rel, tag in SCHEDULE]
        pending_ptr = 0
        events = {k: None for k in EVENT_KINDS}
        event_counts = {k: 0 for k in EVENT_KINDS}
        event_hit_rows = {k: [] for k in EVENT_KINDS}
        event_pending = []
        last_tick = None
        stop_tick = None
        next_detect_tick = None
        throttle_attempts = 0
        t_loop = time.time()

        def record_event(kind, rec):
            events[kind] = rec
            event_counts[kind] += 1
            if len(event_hit_rows[kind]) < 40:
                event_hit_rows[kind].append(dict(rec))
            event_pending.append((rec["tick"], "event_%s_hit" % kind))
            for d in EVENT_POST_OFFSETS:
                event_pending.append((rec["tick"] + d, "event_%s_p%d" % (kind, d)))
            print("EVENT", kind, json.dumps(rec)[:400], flush=True)

        while time.time() - t_loop < MAX_POLL_S:
            tk = mrl.read_u32(h, TICK)
            if tk is None:
                time.sleep(0.004)
                continue
            if tk != last_tick:
                last_tick = tk
                drv.tick_samples.append({"wall": round(time.time() - t0, 4), "tick": tk})
                if drv.start_tick in (None, 0):
                    drv.start_tick = mrl.read_u32(h, START_TICK)
                if drv.start_tick and stop_tick is None:
                    stop_tick = drv.start_tick + STOP_REL

                try:
                    sample = live_probe(h, mrl)
                except Exception as e:
                    sample = None
                    if len(drv_meta["errors"]) < 100:
                        drv_meta["errors"].append({"live_probe": str(e)})
                if sample:
                    sample["tick"] = tk
                    sample["wall"] = round(time.time() - t0, 4)
                    live_series.append(sample)

                if (not sent_throttle and drv.start_tick and tk >= drv.start_tick + 2):
                    throttle_attempts += 1
                    try:
                        hwnd = ar.game_window(pid)
                        fg = bool(hwnd) and lkc.focus_foreground(hwnd)
                        drv_meta.setdefault("focus_checks", []).append(
                            {"tick": tk, "hwnd": hwnd, "foreground": bool(fg),
                             "attempt": throttle_attempts})
                        if fg:
                            lkc.send_scan(HOLD_VK, False)
                            sent_throttle = True
                            drv_meta["throttle_down"] = {
                                "tick": tk, "vk": HOLD_VK, "hwnd": hwnd,
                                "helper": "live_key_capture.send_scan",
                                "focus_foreground": True, "attempt": throttle_attempts}
                            print("THROTTLE_DOWN tick", tk, "hwnd", hwnd,
                                  "attempt", throttle_attempts, flush=True)
                        elif throttle_attempts <= 3:
                            print("THROTTLE_FOCUS_FAIL tick", tk, "hwnd", hwnd, flush=True)
                    except Exception as e:
                        drv_meta["errors"].append({"throttle": str(e)})

                # Held steering pulses (W stays down); each pulse re-verifies focus.
                if sent_throttle and drv.start_tick and tk >= drv.start_tick:
                    base = drv.start_tick
                    if steer_state["down_vk"] is None and steer_state["idx"] < len(STEER_PULSES):
                        rel, vk, hold = STEER_PULSES[steer_state["idx"]]
                        if tk >= base + rel:
                            try:
                                hwnd = ar.game_window(pid)
                                fg = bool(hwnd) and lkc.focus_foreground(hwnd)
                                if fg:
                                    lkc.send_scan(vk, False)
                                    steer_state["down_vk"] = vk
                                    steer_state["up_at"] = tk + hold
                                    drv_meta.setdefault("steer_events", []).append(
                                        {"action": "down", "tick": tk, "vk": vk,
                                         "rel": rel, "focus_foreground": True})
                                else:
                                    drv_meta["errors"].append(
                                        {"steer_focus_fail_tick": tk, "vk": vk})
                            except Exception as e:
                                drv_meta["errors"].append({"steer_down": str(e)})
                    elif steer_state["down_vk"] is not None and tk >= steer_state["up_at"]:
                        try:
                            lkc.send_scan(steer_state["down_vk"], True)
                            drv_meta.setdefault("steer_events", []).append(
                                {"action": "up", "tick": tk, "vk": steer_state["down_vk"]})
                        except Exception as e:
                            drv_meta["errors"].append({"steer_up": str(e)})
                        steer_state["down_vk"] = None
                        steer_state["up_at"] = None
                        steer_state["idx"] += 1

                if drv.start_tick and tk >= drv.start_tick and tk != next_detect_tick:
                    next_detect_tick = tk
                    try:
                        detect_events(h, mrl, tk, events, record_event)
                    except Exception as e:
                        if len(drv_meta["errors"]) < 100:
                            drv_meta["errors"].append({"event_detect": str(e)})
                        traceback.print_exc()

            if drv.start_tick:
                while pending_ptr < len(pending) and tk >= drv.start_tick + pending[pending_ptr][0]:
                    rel, tag = pending[pending_ptr]
                    pending_ptr += 1
                    try:
                        drv.snapshot(tag, drv.start_tick + rel)
                    except Exception as e:
                        drv_meta["errors"].append({"snapshot": tag, "error": str(e)})
                        traceback.print_exc()
                for ev in list(event_pending):
                    if tk >= ev[0]:
                        event_pending.remove(ev)
                        try:
                            drv.snapshot(ev[1], ev[0])
                        except Exception as e:
                            drv_meta["errors"].append({"snapshot": ev[1], "error": str(e)})
                            traceback.print_exc()

            if stop_tick is not None and tk >= stop_tick:
                break
            time.sleep(0.003)

        (OUT / "live_series.json").write_text(json.dumps(live_series), encoding="utf-8")
        drv_meta["events"] = events
        drv_meta["event_counts"] = event_counts
        drv_meta["event_hit_rows"] = event_hit_rows
        drv_meta["event_schedules_still_pending"] = [list(x) for x in event_pending]
        drv_meta["loop_done_tick"] = last_tick
        drv_meta["nominal_completed"] = {
            tag: any(s["tag"] == tag for s in drv.snapshots) for _, tag in SCHEDULE[:7]}
        drv_meta["event_snapshot_completed"] = {
            k: any(s["tag"] == "event_%s_hit" % k for s in drv.snapshots) for k in EVENT_KINDS}
        print("LOOP_DONE tick", last_tick, "snaps", len(drv.snapshots), flush=True)
        time.sleep(0.5)
        try:
            stats = agent.exports_sync.stats()
            (OUT / "hook_stats.json").write_text(json.dumps(stats), encoding="utf-8")
            drv_meta["hook_counts"] = stats.get("counts")
            print("HOOK_STATS counts", stats.get("counts"), flush=True)
        except Exception as e:
            drv_meta["errors"].append({"stats": str(e)})
    except Exception as e:
        drv_meta["errors"].append({"fatal": str(e)})
        traceback.print_exc()
    finally:
        try:
            if agent is not None:
                drv_meta["stats_final"] = agent.exports_sync.stats()
        except Exception:
            pass
        try:
            if sess is not None:
                sess.detach()
        except Exception:
            pass
        try:
            if steer_state.get("down_vk") is not None:
                lkc.send_scan(steer_state["down_vk"], True)
                drv_meta.setdefault("steer_events", []).append(
                    {"action": "up_cleanup", "wall": round(time.time() - tlaunch, 3),
                     "vk": steer_state["down_vk"]})
                steer_state["down_vk"] = None
                steer_state["up_at"] = None
        except Exception as e:
            drv_meta["errors"].append({"steer_up_cleanup": str(e)})
        try:
            if sent_throttle:
                lkc.send_scan(HOLD_VK, True)
                drv_meta["throttle_up"] = {"wall": round(time.time() - tlaunch, 3)}
        except Exception as e:
            drv_meta["errors"].append({"throttle_up": str(e)})
        try:
            if arp is not None and arp.poll() is None:
                arp.kill()
        except Exception:
            pass
        try:
            if h:
                mrl.close_process(h)
        except Exception:
            pass
        try:
            q = psutil.Process(pid)
            q.terminate()
            try:
                q.wait(timeout=5)
            except Exception:
                q.kill()
        except Exception:
            pass
        try:
            if p.poll() is None:
                p.terminate()
        except Exception:
            pass
        try:
            launch_log.close()
        except Exception:
            pass
        try:
            auto_log.close()
        except Exception:
            pass
        drv_meta["end_wall"] = time.time()
        drv_meta["snapshots"] = [
            {k: s[k] for k in ("tag", "target_tick", "tick_before", "tick_after", "torn",
                               "racer_count", "racer_slots_read", "camera_kinds",
                               "camera_ptrs", "bin", "bin_sha256", "fog_count")}
            for s in (drv.snapshots if drv else [])]
        drv_meta["tick_sample_count"] = len(drv.tick_samples) if drv else 0
        if drv:
            (OUT / "tick_samples.json").write_text(json.dumps(drv.tick_samples), encoding="utf-8")
        (OUT / "capture_meta.json").write_text(json.dumps(drv_meta, indent=1), encoding="utf-8")
        print("cleanup done", flush=True)

    try:
        src_after = manifest(SRC)
        prep = json.loads((OUT / "prepare_copy.json").read_text(encoding="utf-8"))
        ok = src_after["tree_sha256"] == prep["source_before"]["tree_sha256"]
        drv_meta["source_unchanged_after_run"] = ok
        drv_meta["source_tree_after_run"] = src_after["tree_sha256"]
        (OUT / "capture_meta.json").write_text(json.dumps(drv_meta, indent=1), encoding="utf-8")
        print("SOURCE_UNCHANGED", ok, flush=True)
    except Exception:
        traceback.print_exc()
    return 0 if drv and drv.snapshots else 5


def finalize() -> int:
    """After a successful run: delete the temp copy and verify the source tree."""
    meta_p = OUT / "capture_meta.json"
    meta = json.loads(meta_p.read_text(encoding="utf-8"))
    prep = json.loads((OUT / "prepare_copy.json").read_text(encoding="utf-8"))
    leftover = nfs4_leftovers()
    src = manifest(SRC)
    meta["cleanup"] = {
        "leftover_pids": leftover,
        "temp_copy_path": str(DST),
        "source_tree_after": src["tree_sha256"],
        "source_hash_unchanged": src["tree_sha256"] == prep["source_before"]["tree_sha256"],
    }
    if DST.exists() and not leftover:
        shutil.rmtree(DST)
        meta["cleanup"]["temp_copy_deleted"] = not DST.exists()
    else:
        meta["cleanup"]["temp_copy_deleted"] = False
    meta_p.write_text(json.dumps(meta, indent=1), encoding="utf-8")
    print("FINALIZE", json.dumps(meta["cleanup"], indent=1), flush=True)
    return 0 if meta["cleanup"]["source_hash_unchanged"] else 6



def selfcheck() -> int:
    """Preflight dry-run of the snapshot path: no game, no launch.

    Validates the 25-gap Round675 ledger (ids, byte sums, 6-tuples), then exercises
    Driver.snapshot end-to-end against a synthetic 24,848-byte process image
    served by a fake ReadProcessMemory, writing into a throw-away OUT dir.
    Also calls live_probe on a synthetic input state.  No game, no launch.
    """
    import tempfile

    global OUT
    OUT.mkdir(parents=True, exist_ok=True)
    ensure_ledger()
    ranges = load_ledger()
    gaps = gap_slices(ranges)
    sums = {}
    for layout, s, e, n, base, step in gaps:
        sums[layout] = sums.get(layout, 0) + (e - s)
    expect = {"Racer": 159, "CameraPose": 12, "RacerInfo": 8, "AgentBlock": 8}
    assert len(gaps) == 25, len(gaps)
    assert sums == expect, sums
    assert all(len(x) == 6 for x in gaps)
    print("SELFCHECK gap table:", len(gaps), "gaps", sums, flush=True)

    raw = bytes(((i * 131 + 7) & 0xFF) for i in range(RAW_LEN))

    def reg(addr, data):
        return (addr, bytes(data))

    racer_ptrs = [0x100000 + i * 0x2000 for i in range(8)]
    regions = [
        reg(TICK, struct.pack("<I", 700)),
        reg(START_TICK, struct.pack("<I", 512)),
        reg(LIMIT_TICK, struct.pack("<I", 0)),
        reg(RACER_COUNT, struct.pack("<I", 8)),
        reg(RACER_TABLE, b"".join(struct.pack("<I", p) for p in racer_ptrs)),
        reg(CAMERA_SLOTS, struct.pack("<II", 0x200000, 0x201000)),
        reg(CAMERA_OVERRIDE, struct.pack("<II", 0, 0)),
        reg(CAMERA_TARGETS, struct.pack("<II", racer_ptrs[0], 0)),
        reg(RACER_INFO, raw[OFF_INFO:OFF_INFO + 8 * INFO_LEN]),
        reg(AGENT_BLOCK, raw[OFF_AGENT:OFF_AGENT + 8 * AGENT_LEN]),
        reg(FOG_COUNT, struct.pack("<I", 4)),
        reg(FOG_REGION, raw[OFF_FOG:OFF_FOG + 4 * FOG_LEN]),
    ]
    for i, p in enumerate(racer_ptrs):
        regions.append(reg(p, raw[OFF_RACERS + i * RACER_LEN:
                                  OFF_RACERS + (i + 1) * RACER_LEN]))
    for slot, p in enumerate((0x200000, 0x201000)):
        regions.append(reg(p, raw[OFF_CAMERA + slot * CAM_LEN:
                                  OFF_CAMERA + (slot + 1) * CAM_LEN]))
    regions.extend([
        reg(INPUT_STATE_VA, b"\x07\xff\x03\x00"),
        reg(SCAN_ARRAY_VA + 0x11, b"\x01"),
        reg(GEAR_LATCH_VA, struct.pack("<I", 7)),
        reg(GEAR_CONSUMED_VA, struct.pack("<I", 0)),
        reg(INPUT_CACHE_VA, struct.pack("<I", 0x00FF0000)),
    ])

    class FakeM:
        def read_memory(self, hh, addr, n):
            for a, b in regions:
                if a <= addr and addr + n <= a + len(b):
                    return b[addr - a:addr - a + n]
            return None

        def read_u32(self, hh, addr):
            b = self.read_memory(hh, addr, 4)
            return _u32(b) if b is not None else None

    real_out = OUT
    tmp = ROOT / "build/recon/round676/s1_capture/_selftest"
    if tmp.exists():
        shutil.rmtree(tmp)
    tmp.mkdir(parents=True)
    try:
        OUT = tmp
        drv = Driver(0, 0x1234, FakeM(), gaps)
        drv.start_tick = 512
        rec = drv.snapshot("selftest", 700)
        assert rec["tick_before"] == 700 and rec["tick_after"] == 700 and not rec["torn"]
        assert rec["racer_count"] == 8 and rec["racer_slots_read"] == list(range(8))
        assert rec["camera_kinds"] == [int.from_bytes(raw[OFF_CAMERA:OFF_CAMERA + 4], "little"),
                                       int.from_bytes(raw[OFF_CAMERA + CAM_LEN:OFF_CAMERA + CAM_LEN + 4], "little")]
        assert rec["fog_count"] == 4
        binp = tmp / rec["bin"]
        assert binp.stat().st_size == RAW_LEN
        got = binp.read_bytes()
        assert got == raw and hashlib.sha256(got).hexdigest() == rec["bin_sha256"]
        assert len(rec["gap_hex"]) == 25
        # spot check one known gap slice against the synthetic image
        k = "Racer:0x1CC..0x1D4"
        assert rec["gap_hex"][k][0] == raw[OFF_RACERS + 0x1CC:OFF_RACERS + 0x1D4].hex()
        k = "CameraPose:0x160..0x164"
        assert rec["gap_hex"][k][0] == raw[OFF_CAMERA + 0x160:OFF_CAMERA + 0x164].hex()
        k = "AgentBlock:0x060..0x064"
        assert rec["gap_hex"][k][7] == raw[OFF_AGENT + 7 * AGENT_LEN + 0x60:
                                            OFF_AGENT + 7 * AGENT_LEN + 0x64].hex()
        probe = live_probe(0, FakeM())
        assert probe.get("in_throttle") == 255 and probe.get("scan_w") == 1, probe
        assert probe.get("gear_latch") == 7, probe
        (tmp / "selftest.json").write_text(json.dumps(
            {"ok": True, "gaps": len(gaps), "gap_bytes": sums, "raw_len": RAW_LEN,
             "racer_slots": rec["racer_slots_read"], "camera_kinds": rec["camera_kinds"],
             "bin_sha256": rec["bin_sha256"],
             "live_probe_in_throttle": probe.get("in_throttle"),
             "live_probe_scan_w": probe.get("scan_w")}, indent=1), encoding="utf-8")
        # keep a copy of the selftest receipt next to the real artifacts
        (real_out / "selftest.json").write_text(
            (tmp / "selftest.json").read_text(encoding="utf-8"), encoding="utf-8")
        print("SELFCHECK PASS: gap table + Driver.snapshot on synthetic 24848B image", flush=True)
        return 0
    except Exception:
        traceback.print_exc()
        print("SELFCHECK FAIL", flush=True)
        return 8
    finally:
        OUT = real_out
        shutil.rmtree(tmp, ignore_errors=True)

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("stage", choices=["prepare", "run", "all", "finalize", "selfcheck"])
    a = ap.parse_args()
    rc = 0
    if a.stage == "selfcheck":
        return selfcheck()
    if a.stage in ("prepare", "all"):
        rc = prepare()
    if rc == 0 and a.stage in ("run", "all"):
        rc = run_capture()
    if rc == 0 and a.stage in ("finalize", "all"):
        rc = finalize()
    return rc


if __name__ == "__main__":
    raise SystemExit(main())
