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
  python tools/memory_recon/live_key_capture.py --selfcheck

Round 675: the SendInput scan-code path itself was never broken (inputlive2
shows `0x5C3AD0[0x11] == 1` for W).  W is simply not bound to throttle in the
active 15-entry binding table: it is keyboard scan 0x11 -> slot 12 -> gear 7.
Throttle is slot 2, a pad axis/button in both known configs.  Use
`rebind_drive_keys_keyboard(pid)` after attaching and before the start to make
slots 0..3 keyboard bindings (W/S/A/D by default); then hold W with
`send_scan(0x57, False)` exactly as before.
"""
from __future__ import annotations

import argparse
import ctypes as C
import json
import os
import struct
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


# ---------------------------------------------------------------------------
# Round 675 — active driver binding table helpers (why W did not accelerate)
# ---------------------------------------------------------------------------
# `sub_4DF090` decodes the 15-entry active table at 0x81AAC0:
#   0/1 -> steering ((v1-v0)>>1), 2 -> throttle, 3 -> brake,
#   4/5 -> flags bit 0x10/0x20, 6..14 -> selected gear 1..9.
# In every dump/config seen so far slots 0..3 are joystick/pad bindings:
#   inputlive2 (build/game_test config.dat): slot2 = 0x017F0001 (axis 1)
#   fresh copy from E:\NFS4 (config.dat 0xB20): slot2 = 0x00000002 (button 0)
# The only keyboard bindings (kind 4) are gears: W (scan 0x11) is slot 12 =
# gear 7, never throttle.  Sending W therefore sets 0x81AC38's flags nibble to
# 7 (inputlive2: 0x5C3AD0[0x11]=1, 0x81AC38=0x07000000, 0x81A898[0]=7) and
# throttle stays 0.  It is not a SendInput/focus problem.
#
# Fix: after attaching and before the start, overwrite slots 0..3 with
# keyboard bindings (W throttle etc.) in the *active* table, then hold the
# key with send_scan() exactly as before.  The table is only rebuilt by
# sub_4DE9B0 (config load / controls menu), so a one-time write after attach
# survives the race.
ACTIVE_BINDINGS_VA = 0x81AAC0  # player 0, 15 dwords; player 1 at 0x81AAFC
ACTIVE_BINDINGS_SLOTS = 15
SLOT_STEER_LEFT = 0
SLOT_STEER_RIGHT = 1
SLOT_THROTTLE = 2
SLOT_BRAKE = 3
BINDING_KIND_KEYBOARD = 4

# Active tables read from full dumps (inputlive2) and derived from the two
# config.dat binding blocks through the fixed sub_4DE9B0 single-player order
# `[1,0,2,3,4,8,15,10,5,6,12,11,16,17,18]` (Round 675 evidence).
INPUTLIVE2_ACTIVE = (
    0x007F0001, 0x0080FF01, 0x017F0001, 0x0180FF01,
    0x00000002, 0x00000402, 0x4E003104, 0x00000502,
    0x00000202, 0x00000302, 0x00000702, 0x00000602,
    0x57001104, 0x4A002404, 0x4B002504,
)
NFS4_SAVEDATA_ACTIVE = (
    0x007F0001, 0x0080FF01, 0x00000002, 0x00000102,
    0x00000502, 0x00000402, 0x4E003104, 0x00000202,
    0x41001E04, 0x5A002C04, 0x00000302, 0x53001F04,
    0x57001104, 0x4A002404, 0x4B002504,
)
KNOWN_ACTIVE_TABLES = {
    "inputlive2_game_test": INPUTLIVE2_ACTIVE,
    "nfs4_savedata_fresh_copy": NFS4_SAVEDATA_ACTIVE,
}
# Raw 19-entry table lives in config.dat at 0xB20 (== runtime 0x7C4724,
# i.e. the 6,308-byte config block at 0x7C3C04 + 0xB20).  sub_4DE9B0 copies
# it into the active 15-entry table with this fixed single-player order:
ACTIVE_FROM_RAW = (1, 0, 2, 3, 4, 8, 15, 10, 5, 6, 12, 11, 16, 17, 18)
CONFIG_BINDING_OFFSET = 0xB20
CONFIG_BINDING_DWORDS = 19
INPUTLIVE2_CONFIG_RAW = (
    0x0080FF01, 0x007F0001, 0x017F0001, 0x0180FF01, 0x00000002,
    0x00000202, 0x00000302, 0x00000102, 0x00000402, 0x42003004,
    0x00000502, 0x00000602, 0x00000702, 0x2C003304, 0x2E003404,
    0x4E003104, 0x57001104, 0x4A002404, 0x4B002504,
)
NFS4_SAVEDATA_CONFIG_RAW = (
    0x0080FF01, 0x007F0001, 0x00000002, 0x00000102, 0x00000502,
    0x41001E04, 0x5A002C04, 0x43002E04, 0x00000402, 0x42003004,
    0x00000202, 0x53001F04, 0x00000302, 0x2C003304, 0x2E003404,
    0x4E003104, 0x57001104, 0x4A002404, 0x4B002504,
)
KNOWN_CONFIG_RAW = {
    "inputlive2_game_test": INPUTLIVE2_CONFIG_RAW,
    "nfs4_savedata_fresh_copy": NFS4_SAVEDATA_CONFIG_RAW,
}
PROCESS_VM_OPERATION = 0x0008
PROCESS_VM_WRITE = 0x0020
PROCESS_VM_READ = 0x0010

_k32 = C.WinDLL("kernel32", use_last_error=True)
_k32.OpenProcess.argtypes = [wintypes.DWORD, wintypes.BOOL, wintypes.DWORD]
_k32.OpenProcess.restype = C.c_void_p
_k32.CloseHandle.argtypes = [C.c_void_p]
_k32.CloseHandle.restype = wintypes.BOOL
_k32.ReadProcessMemory.argtypes = [
    C.c_void_p, C.c_void_p, C.c_void_p, C.c_size_t, C.POINTER(C.c_size_t)
]
_k32.ReadProcessMemory.restype = wintypes.BOOL
_k32.WriteProcessMemory.argtypes = [
    C.c_void_p, C.c_void_p, C.c_void_p, C.c_size_t, C.POINTER(C.c_size_t)
]
_k32.WriteProcessMemory.restype = wintypes.BOOL
ar.user32.GetForegroundWindow.restype = wintypes.HWND


def keyboard_binding(vk: int) -> int:
    """Encode a keyboard binding the way the retail active table stores it.

    raw = (vk << 24) | ((MapVirtualKeyW(vk, 0) & 0x7F) << 8) | 4.
    Verified against dump values: W 0x57001104, N 0x4E003104,
    J 0x4A002404, K 0x4B002504, A 0x41001E04, S 0x53001F04.
    """
    vk &= 0xFF
    scan = int(ar.user32.MapVirtualKeyW(vk, 0)) & 0x7F
    if not scan:
        raise ValueError(f"no scancode for VK {vk:#x}")
    return (vk << 24) | (scan << 8) | BINDING_KIND_KEYBOARD


def _rebound_table(
    old,
    *,
    throttle_vk: int = 0x57,  # W
    brake_vk: int = 0x53,     # S
    left_vk: int = 0x41,      # A
    right_vk: int = 0x44,     # D
):
    """Pure table transform (no process I/O) used by the rebind and selfcheck."""
    new = list(old)
    drive = {
        SLOT_STEER_LEFT: left_vk,
        SLOT_STEER_RIGHT: right_vk,
        SLOT_THROTTLE: throttle_vk,
        SLOT_BRAKE: brake_vk,
    }
    raws = {slot: keyboard_binding(vk) for slot, vk in drive.items()}
    drive_scans = {(raw >> 8) & 0xFF for raw in raws.values()}
    for slot, raw in raws.items():
        new[slot] = raw
    cleared = []
    for slot in range(4, ACTIVE_BINDINGS_SLOTS):
        raw = old[slot]
        # Do not leave the same keyboard scan bound to a gear slot too: holding
        # W would otherwise also set the gear-7 flag (one-shot) on every press.
        if (raw & 0xFF) == BINDING_KIND_KEYBOARD and ((raw >> 8) & 0xFF) in drive_scans:
            new[slot] = 0
            cleared.append(slot)
    return new, cleared


def active_from_raw19(raw19):
    """Single-player active 15-entry table as built by sub_4DE9B0."""
    return [raw19[i] for i in ACTIVE_FROM_RAW]


def _rebound_raw19(
    old_raw,
    *,
    throttle_vk: int = 0x57,
    brake_vk: int = 0x53,
    left_vk: int = 0x41,
    right_vk: int = 0x44,
):
    """Pure config.dat raw19 transform used by the offline patch."""
    raw = list(old_raw)
    drive = {
        0: right_vk,   # raw[0] -> active[1] steer right
        1: left_vk,    # raw[1] -> active[0] steer left
        2: throttle_vk,
        3: brake_vk,
    }
    for i, vk in drive.items():
        raw[i] = keyboard_binding(vk)
    scans = {(keyboard_binding(vk) >> 8) & 0xFF for vk in drive.values()}
    cleared = []
    for i in range(4, CONFIG_BINDING_DWORDS):
        r = old_raw[i]
        if (r & 0xFF) == BINDING_KIND_KEYBOARD and ((r >> 8) & 0xFF) in scans:
            raw[i] = 0
            cleared.append(i)
    return raw, cleared


def patch_config_dat_bindings(
    path,
    *,
    backup: bool = True,
    throttle_vk: int = 0x57,
    brake_vk: int = 0x53,
    left_vk: int = 0x41,
    right_vk: int = 0x44,
) -> dict:
    """Offline fix: make W throttle in a *copy's* SAVEDATA/config.dat.

    The game copies the 6,308-byte file to 0x7C3C04 at load; the primary raw
    19-entry binding table sits at file offset 0xB20 (runtime 0x7C4724) and
    sub_4DE9B0 turns it into the active table.  Rewriting raw[0..3] (and
    clearing colliding keyboard gear entries) makes W/S/A/D the drive keys
    before launch, so no game-memory write is needed during the capture.

    NEVER point this at E:\\NFS4; only at the temporary copy.
    """
    p = Path(path)
    out: dict = {"ok": False, "path": str(p), "offset": f"0x{CONFIG_BINDING_OFFSET:X}"}
    data = bytearray(p.read_bytes())
    if len(data) < CONFIG_BINDING_OFFSET + CONFIG_BINDING_DWORDS * 4:
        out["error"] = f"file too small: {len(data)}"
        return out
    old = list(struct.unpack_from("<19I", data, CONFIG_BINDING_OFFSET))
    out["old_raw19"] = [f"0x{x:08X}" for x in old]
    known = next((n for n, t in KNOWN_CONFIG_RAW.items() if tuple(old) == t), None)
    out["known_config"] = known
    if known is None and old[16] != 0x57001104:
        out["error"] = (
            "unexpected config.dat binding block (unknown table, raw[16] is not W gear7); "
            "refusing to write"
        )
        return out
    try:
        new, cleared = _rebound_raw19(
            old,
            throttle_vk=throttle_vk,
            brake_vk=brake_vk,
            left_vk=left_vk,
            right_vk=right_vk,
        )
    except ValueError as e:
        out["error"] = str(e)
        return out
    if backup:
        bak = p.with_name(p.name + ".round675.bak")
        if not bak.exists():
            bak.write_bytes(bytes(data))
        out["backup"] = str(bak)
    struct.pack_into("<19I", data, CONFIG_BINDING_OFFSET, *new)
    p.write_bytes(bytes(data))
    verify = list(struct.unpack_from("<19I", p.read_bytes(), CONFIG_BINDING_OFFSET))
    active = active_from_raw19(verify)
    out.update(
        {
            "new_raw19": [f"0x{x:08X}" for x in new],
            "new_active15": [f"0x{x:08X}" for x in active],
            "cleared_raw_slots": cleared,
            "new_throttle_raw": f"0x{active[SLOT_THROTTLE]:08X}",
            "new_throttle_expected": f"0x{keyboard_binding(throttle_vk):08X}",
        }
    )
    out["ok"] = verify == new and active[SLOT_THROTTLE] == keyboard_binding(throttle_vk)
    return out


def rebind_drive_keys_keyboard(
    pid: int,
    *,
    player: int = 0,
    throttle_vk: int = 0x57,
    brake_vk: int = 0x53,
    left_vk: int = 0x41,
    right_vk: int = 0x44,
) -> dict:
    """Make slots 0..3 of the live active binding table keyboard bindings.

    Defaults are W=throttle, S=brake, A=steer left, D=steer right.  Writes the
    game's own active table (`0x81AAC0` for player 0) once with
    WriteProcessMemory and verifies by reading it back.  Call after attach and
    before the start tick, then hold the keys with `send_scan()` as usual.

    Returns an evidence dict (``ok``, old/new/readback hex, cleared gear slots).
    The write is refused unless the old table is one of the two known configs
    or at least still has W on gear-7 slot 12.
    """
    base = ACTIVE_BINDINGS_VA + int(player) * ACTIVE_BINDINGS_SLOTS * 4
    out: dict = {
        "ok": False,
        "player": int(player),
        "base": f"0x{base:08X}",
        "layout": {
            "steer_left_vk": f"0x{left_vk:02X}",
            "steer_right_vk": f"0x{right_vk:02X}",
            "throttle_vk": f"0x{throttle_vk:02X}",
            "brake_vk": f"0x{brake_vk:02X}",
        },
    }
    h = _k32.OpenProcess(
        PROCESS_VM_READ | PROCESS_VM_WRITE | PROCESS_VM_OPERATION, False, int(pid)
    )
    if not h:
        out["error"] = f"OpenProcess(RW) failed: {C.get_last_error()}"
        return out
    try:
        buf = C.create_string_buffer(ACTIVE_BINDINGS_SLOTS * 4)
        got = C.c_size_t(0)
        ok = _k32.ReadProcessMemory(
            C.c_void_p(h), C.c_void_p(base), buf, len(buf), C.byref(got)
        )
        if not ok or got.value != len(buf):
            out["error"] = f"ReadProcessMemory failed: {C.get_last_error()}"
            return out
        old = list(struct.unpack("<15I", buf.raw))
        out["old"] = [f"0x{x:08X}" for x in old]
        known = next((n for n, t in KNOWN_ACTIVE_TABLES.items() if tuple(old) == t), None)
        out["known_table"] = known
        if known is None and old[12] != 0x57001104:
            out["error"] = (
                "unexpected active table (not a known config and slot12 is not W gear7); "
                "refusing to write"
            )
            return out
        try:
            new, cleared = _rebound_table(
                old,
                throttle_vk=throttle_vk,
                brake_vk=brake_vk,
                left_vk=left_vk,
                right_vk=right_vk,
            )
        except ValueError as e:
            out["error"] = str(e)
            return out
        payload = struct.pack("<15I", *new)
        wrote = C.c_size_t(0)
        ok = _k32.WriteProcessMemory(
            C.c_void_p(h), C.c_void_p(base), payload, len(payload), C.byref(wrote)
        )
        if not ok or wrote.value != len(payload):
            out["error"] = f"WriteProcessMemory failed: {C.get_last_error()}"
            return out
        back = C.create_string_buffer(len(payload))
        got = C.c_size_t(0)
        ok = _k32.ReadProcessMemory(
            C.c_void_p(h), C.c_void_p(base), back, len(payload), C.byref(got)
        )
        readback = list(struct.unpack("<15I", back.raw)) if ok and got.value == len(payload) else []
        out.update(
            {
                "new": [f"0x{x:08X}" for x in new],
                "readback": [f"0x{x:08X}" for x in readback],
                "cleared_slots": cleared,
                "old_throttle_raw": f"0x{old[SLOT_THROTTLE]:08X}",
                "new_throttle_raw": f"0x{new[SLOT_THROTTLE]:08X}",
                "readback_matches": readback == new,
            }
        )
        out["ok"] = readback == new
        return out
    finally:
        _k32.CloseHandle(C.c_void_p(h))


def read_active_bindings(pid: int, *, player: int = 0) -> dict | None:
    """Read-only snapshot of the live 15-entry active binding table (hex)."""
    base = ACTIVE_BINDINGS_VA + int(player) * ACTIVE_BINDINGS_SLOTS * 4
    h = _k32.OpenProcess(PROCESS_VM_READ, False, int(pid))
    if not h:
        return None
    try:
        buf = C.create_string_buffer(ACTIVE_BINDINGS_SLOTS * 4)
        got = C.c_size_t(0)
        ok = _k32.ReadProcessMemory(
            C.c_void_p(h), C.c_void_p(base), buf, len(buf), C.byref(got)
        )
        if not ok or got.value != len(buf):
            return None
        return {
            "base": f"0x{base:08X}",
            "raw": [f"0x{x:08X}" for x in struct.unpack("<15I", buf.raw)],
        }
    finally:
        _k32.CloseHandle(C.c_void_p(h))


def focus_foreground(hwnd: int, *, settle: float = 0.06, tries: int = 5) -> bool:
    """Focus the game window and confirm GetForegroundWindow() == hwnd.

    auto_race.focus_window() ignores SetForegroundWindow's result; the keyboard
    scan array is filled from WM_KEYDOWN of the *active* window, so verify it.
    """
    for _ in range(max(1, tries)):
        ar.focus_window(hwnd)
        time.sleep(settle)
        if int(ar.user32.GetForegroundWindow() or 0) == int(hwnd):
            return True
    return False


def selfcheck_bindings() -> int:
    """Offline check of the binding encoder/transform against dump values."""
    expected = {
        0x57: 0x57001104,
        0x4E: 0x4E003104,
        0x4A: 0x4A002404,
        0x4B: 0x4B002504,
        0x41: 0x41001E04,
        0x53: 0x53001F04,
        0x44: 0x44002004,
    }
    bad = []
    for vk, want in expected.items():
        got = keyboard_binding(vk)
        if got != want:
            bad.append(f"vk {vk:#x}: got {got:#010x} want {want:#010x}")
    for name, old in KNOWN_ACTIVE_TABLES.items():
        if old[12] != 0x57001104:
            bad.append(f"{name}: slot12 is not W gear7")
        new, cleared = _rebound_table(old)
        if new[2] != 0x57001104:
            bad.append(f"{name}: throttle slot not rebound to W")
        if (new[0], new[1], new[3]) != (0x41001E04, 0x44002004, 0x53001F04):
            bad.append(f"{name}: steer/brake slots wrong: {new[:4]}")
        for slot in cleared:
            if new[slot] != 0:
                bad.append(f"{name}: collision slot {slot} not cleared")
        # W must not remain on a gear slot after the transform.
        leftover = [
            i for i in range(4, 15)
            if (new[i] & 0xFF) == BINDING_KIND_KEYBOARD and ((new[i] >> 8) & 0xFF) == 0x11
        ]
        if leftover:
            bad.append(f"{name}: W still on slots {leftover}")
    for name, raw in KNOWN_CONFIG_RAW.items():
        act = active_from_raw19(raw)
        if tuple(act) not in KNOWN_ACTIVE_TABLES.values():
            bad.append(f"{name}: raw19 -> active15 mismatch")
        new_raw, cleared = _rebound_raw19(raw)
        new_act = active_from_raw19(new_raw)
        if new_act[2] != 0x57001104 or new_act[0] != 0x41001E04 or new_act[1] != 0x44002004:
            bad.append(f"{name}: raw19 rebind active slots wrong: {new_act[:4]}")
        for i in cleared:
            if new_raw[i] != 0:
                bad.append(f"{name}: raw slot {i} collision not cleared")
    print(json.dumps({"selfcheck": "PASS" if not bad else "FAIL", "bad": bad}))
    return 0 if not bad else 1


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--selfcheck", action="store_true",
                    help="verify the keyboard binding encoder/transform offline and exit")
    ap.add_argument("--name", default="inputlive2")
    ap.add_argument("--vk", type=lambda s: int(s, 0), default=0x57)
    ap.add_argument("--hold", type=float, default=2.0)
    ap.add_argument("--menu-settle", type=float, default=5.0)
    ap.add_argument("--race-load", type=float, default=15.0)
    ap.add_argument("--game-dir", type=Path, default=ROOT / "build" / "game_test")
    a = ap.parse_args()
    if a.selfcheck:
        return selfcheck_bindings()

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
