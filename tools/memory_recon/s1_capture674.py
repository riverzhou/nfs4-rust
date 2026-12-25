#!/usr/bin/env python3
"""Round 674 stage 1 — C664-A ACTIVE-RACE 9-timepoint snapshot capture.

ONE controlled launch of a fresh copy of the retail game (E:/NFS4 is copied to
target/tmp/retail674s1cap and never written), entered through the untouched
historical keyboard path (menu_ready_launcher + auto_race.py), with a late
Frida attach at tick>=1.  The driver then reads, at fixed sim ticks relative
to dword_853B64 (start tick), the 8 Racer layouts (0xAD4 B each), the two
CameraPose slots (400 B), 8 RacerInfo (112 B), 8 AgentBlock (104 B) and the 4
FogRegion (36 B) — i.e. every remaining stage-1 gap byte, plus the full racer
layout for the diff/numeric analysis.

Schedule (ticks relative to start_tick): -1, +32, +64, +128, +192, +320, +640
then collision+16 and off-road+16 (event triggers: wheel_impact_mask/
wheel_impact_ticks != 0, road_query_fallback_code != 0).  Extra snapshots at
+768/+896/+1024/+1152/+1280 keep a denser time series for the numerical
analysis.  Each snapshot records tick before/after (torn flag).

The only input beyond auto_race.py is a held throttle key (VK 0x57) sent with
the *existing* send_scan helper of tools/memory_recon/live_key_capture.py
(same SendInput path, no new keyboard script).  It is started at start+2 and
released in the cleanup; if it never lands the AI racers still move.

Usage:  python s1_capture674.py prepare | run | all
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
DST = ROOT / "target/tmp/retail674s1cap"
OUT = ROOT / "build/recon/round674/s1_capture"
TOOLS = Path(__file__).resolve().parent
HOOK_JS = TOOLS / "s1_capture674_hook.js"
LEDGER = ROOT / "build/recon/round673/s1_gap673_gap_ledger_after_round673.json"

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


def prepare() -> int:
    OUT.mkdir(parents=True, exist_ok=True)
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
        "nfs4_exe_sha256": sha(DST / "nfs4.exe"),
        "source_manifest_final": {k: src_after[k] for k in ("files", "bytes", "tree_sha256")},
    }
    (OUT / "prepare_copy.json").write_text(json.dumps(record, indent=2), encoding="utf-8")
    return 0 if record["source_unchanged"] else 6


def _load_mrl():
    spec = importlib.util.spec_from_file_location(
        "menu_ready_launcher", str(ROOT / "tools/memory_recon/menu_ready_launcher.py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def _u32(b, off=0):
    return int.from_bytes(b[off:off + 4], "little")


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

    def _load(name, path):
        spec = importlib.util.spec_from_file_location(name, str(path))
        mod = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(mod)
        return mod

    mrl = _load("menu_ready_launcher", ROOT / "tools/memory_recon/menu_ready_launcher.py")
    ar = _load("auto_race", ROOT / "tools/memory_recon/auto_race.py")
    lkc = _load("live_key_capture", ROOT / "tools/memory_recon/live_key_capture.py")
    import frida as _frida
    frida = _frida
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
    drv_meta = {"pid": pid, "launch_utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime(tlaunch)),
                "t0": tlaunch, "attach_tick": None, "errors": [], "state": {}}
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
        events = {"collision": None, "offroad": None}
        event_pending = []
        last_tick = None
        stop_tick = None
        next_detect_tick = None
        t_loop = time.time()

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

                if (not sent_throttle and drv.start_tick and tk >= drv.start_tick + 2):
                    try:
                        hwnd = ar.game_window(pid)
                        if hwnd:
                            ar.focus_window(hwnd)
                        time.sleep(0.05)
                        lkc.send_scan(HOLD_VK, False)
                        sent_throttle = True
                        drv_meta["throttle_down"] = {
                            "tick": tk, "vk": HOLD_VK,
                            "helper": "live_key_capture.send_scan", "hwnd": hwnd}
                        print("THROTTLE_DOWN tick", tk, "hwnd", hwnd, flush=True)
                    except Exception as e:
                        drv_meta["errors"].append({"throttle": str(e)})

                if drv.start_tick and tk >= drv.start_tick and tk != next_detect_tick:
                    next_detect_tick = tk
                    tab = mrl.read_memory(h, RACER_TABLE, 32)
                    if tab:
                        collide = None
                        offroad = None
                        for i in range(8):
                            pv = _u32(tab, i * 4)
                            if not pv:
                                continue
                            w = mrl.read_memory(h, pv + 0xA00, 0x14)
                            if w is not None:
                                mask = _u32(w, 0x0C)
                                ticks = _u32(w, 0x10)
                                if (mask or ticks) and collide is None:
                                    collide = {"tick": tk, "racer": i, "mask": mask,
                                               "impact_ticks": ticks}
                            fb = mrl.read_memory(h, pv + 0x144, 4)
                            if fb is not None:
                                code = _u32(fb)
                                if code and offroad is None:
                                    offroad = {"tick": tk, "racer": i, "fallback_code": code}
                        if collide is not None and events["collision"] is None:
                            events["collision"] = collide
                            event_pending.append((collide["tick"] + EVENT_DELAY,
                                                  "event_collision_p16"))
                            print("EVENT collision", collide, flush=True)
                        if offroad is not None and events["offroad"] is None:
                            events["offroad"] = offroad
                            event_pending.append((offroad["tick"] + EVENT_DELAY,
                                                  "event_offroad_p16"))
                            print("EVENT offroad", offroad, flush=True)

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

        drv_meta["events"] = events
        drv_meta["event_schedules_still_pending"] = [list(x) for x in event_pending]
        drv_meta["loop_done_tick"] = last_tick
        drv_meta["nominal_completed"] = {
            tag: any(s["tag"] == tag for s in drv.snapshots) for _, tag in SCHEDULE[:7]}
        drv_meta["event_snapshot_completed"] = {
            "collision": any(s["tag"] == "event_collision_p16" for s in drv.snapshots),
            "offroad": any(s["tag"] == "event_offroad_p16" for s in drv.snapshots)}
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

    Validates the 32-gap table (ids, byte sums, 6-tuples), then exercises
    Driver.snapshot end-to-end against a synthetic 24,848-byte process image
    served by a fake ReadProcessMemory, writing into a throw-away OUT dir.
    Catches exactly the round-674 first-launch bug (ledger dict passed instead
    of gap_slices list) before any real launch.
    """
    import tempfile

    global OUT
    ranges = load_ledger()
    gaps = gap_slices(ranges)
    sums = {}
    for layout, s, e, n, base, step in gaps:
        sums[layout] = sums.get(layout, 0) + (e - s)
    expect = {"Racer": 340, "CameraPose": 12, "RacerInfo": 8, "AgentBlock": 8}
    assert len(gaps) == 32, len(gaps)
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
    tmp = ROOT / "build/recon/round674/s1_capture/_selftest"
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
        assert len(rec["gap_hex"]) == 32
        # spot check one known gap slice against the synthetic image
        k = "Racer:0x1A4..0x1D4"
        assert rec["gap_hex"][k][0] == raw[OFF_RACERS + 0x1A4:OFF_RACERS + 0x1D4].hex()
        k = "CameraPose:0x160..0x164"
        assert rec["gap_hex"][k][0] == raw[OFF_CAMERA + 0x160:OFF_CAMERA + 0x164].hex()
        k = "AgentBlock:0x060..0x064"
        assert rec["gap_hex"][k][7] == raw[OFF_AGENT + 7 * AGENT_LEN + 0x60:
                                            OFF_AGENT + 7 * AGENT_LEN + 0x64].hex()
        (tmp / "selftest.json").write_text(json.dumps(
            {"ok": True, "gaps": len(gaps), "gap_bytes": sums, "raw_len": RAW_LEN,
             "racer_slots": rec["racer_slots_read"], "camera_kinds": rec["camera_kinds"],
             "bin_sha256": rec["bin_sha256"]}, indent=1), encoding="utf-8")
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
