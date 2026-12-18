#!/usr/bin/env python3
"""Capture a second NFS4MEMJ/NFS4GST1/full-dump while holding a real key.

This reuses auto_race.py to enter HILLS, then injects one scan-code key with
SendInput, waits, triggers the driver snapshot while the key is held, and
captures the full process memory. It is used to get non-zero input samples
(the original pairfinal snapshot is a static start grid with all inputs 0).
No image is used.

Usage:
  python tools/memory_recon/live_key_capture.py --name inputlive2 --vk 0x57 \
      --menu-settle 5.0 --race-load 15.0 --hold 2.0
"""
from __future__ import annotations

import argparse
import ctypes as C
import os
import subprocess
import sys
import time
from ctypes import wintypes
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TOOLS = Path(__file__).resolve().parent
sys.path.insert(0, str(TOOLS))
import auto_race as ar  # noqa: E402


class _KeyInput(C.Structure):
    _fields_ = [
        ("wVk", wintypes.WORD),
        ("wScan", wintypes.WORD),
        ("dwFlags", wintypes.DWORD),
        ("time", wintypes.DWORD),
        ("dwExtraInfo", C.c_size_t),
    ]


class _MouseInput(C.Structure):
    _fields_ = [
        ("dx", wintypes.LONG),
        ("dy", wintypes.LONG),
        ("mouseData", wintypes.DWORD),
        ("dwFlags", wintypes.DWORD),
        ("time", wintypes.DWORD),
        ("dwExtraInfo", C.c_size_t),
    ]


class _HardwareInput(C.Structure):
    _fields_ = [
        ("uMsg", wintypes.DWORD),
        ("wParamL", wintypes.WORD),
        ("wParamH", wintypes.WORD),
    ]


class _InputUnion(C.Union):
    _fields_ = [("ki", _KeyInput), ("mi", _MouseInput), ("hi", _HardwareInput)]


class _Input(C.Structure):
    _fields_ = [("type", wintypes.DWORD), ("u", _InputUnion)]


ar.user32.SendInput.argtypes = [wintypes.UINT, C.POINTER(_Input), C.c_int]
ar.user32.MapVirtualKeyW.argtypes = [wintypes.UINT, wintypes.UINT]
ar.user32.MapVirtualKeyW.restype = wintypes.UINT


def send_scan(vk: int, up: bool) -> None:
    scan = ar.user32.MapVirtualKeyW(vk, 0)
    flags = 0x0008 | (0x0002 if up else 0)  # SCANCODE [+ KEYUP]
    inp = _Input(type=1)
    inp.u.ki = _KeyInput(0, scan, flags, 0, 0)
    ar.user32.SendInput(1, C.byref(inp), C.sizeof(_Input))


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--name", default="inputlive2")
    ap.add_argument("--vk", type=lambda s: int(s, 0), default=0x57)
    ap.add_argument("--hold", type=float, default=2.0)
    ap.add_argument("--menu-settle", type=float, default=5.0)
    ap.add_argument("--race-load", type=float, default=15.0)
    ap.add_argument("--game-dir", type=Path, default=ROOT / "build" / "game_test")
    a = ap.parse_args()

    outdir = ROOT / "build" / "recon" / "journals"
    outdir.mkdir(parents=True, exist_ok=True)
    rdc = ROOT / "build" / "rdc"
    mfs = outdir / f"{a.name}.mfs"
    dump_prefix = rdc / f"{a.name}.full"
    for pat in list(outdir.glob(f"{a.name}.*")) + list(rdc.glob(f"{a.name}.full*")):
        if pat.is_file():
            pat.unlink()

    game = a.game_dir.resolve()
    env = os.environ.copy()
    env["NFS4_MEMORY_SNAPSHOT"] = str(mfs)
    env["NFS4_THRASH_LOG"] = str(outdir / f"{a.name}_driver.log")
    env.pop("NFS4_AUTORACE", None)
    proc = subprocess.Popen(
        [str(game / "nfs4.exe")],
        cwd=str(game),
        env=env,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    print("pid", proc.pid, flush=True)
    done = Path(str(mfs) + ".done")
    try:
        subprocess.run(
            [
                sys.executable,
                str(TOOLS / "auto_race.py"),
                "--pid",
                str(proc.pid),
                "--trigger",
                str(mfs) + ".trigger",
                "--menu-settle",
                str(a.menu_settle),
                "--race-load",
                str(a.race_load),
            ],
            cwd=ROOT,
            check=True,
        )
        old_done = done.read_text() if done.exists() else ""
        print("first done", old_done.strip(), flush=True)
        hwnd = ar.game_window(proc.pid)
        if hwnd:
            ar.focus_window(hwnd)
        time.sleep(1.0)
        send_scan(a.vk, False)
        print(
            f"key vk={a.vk:#x} scan={ar.user32.MapVirtualKeyW(a.vk, 0):#x} down",
            flush=True,
        )
        time.sleep(a.hold)
        mfs.with_name(mfs.name + ".trigger").write_text("go2\n")
        end = time.time() + 15.0
        changed = False
        while time.time() < end:
            if done.exists() and done.read_text() != old_done:
                changed = True
                break
            time.sleep(0.1)
        print("second done", done.read_text().strip() if done.exists() else None, flush=True)
        if not changed:
            raise SystemExit("second snapshot not confirmed")
        subprocess.run(
            [
                sys.executable,
                str(TOOLS / "full_dump.py"),
                str(proc.pid),
                "--out",
                str(dump_prefix),
            ],
            cwd=ROOT,
            check=True,
        )
        send_scan(a.vk, True)
        print("key up; dump complete", flush=True)
    finally:
        try:
            send_scan(a.vk, True)
        except Exception:
            pass
        if proc.poll() is None:
            proc.terminate()
            try:
                proc.wait(timeout=3)
            except subprocess.TimeoutExpired:
                proc.kill()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
