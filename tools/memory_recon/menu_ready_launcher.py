#!/usr/bin/env python3
"""Wait for the retail main menu, then run the historical ``auto_race.py``.

``tools/memory_recon/auto_race.py`` is the only keyboard-navigation script:
it is open-loop and was recorded from a fresh launch whose main menu is
already interactive.  Starting it while the game is still playing the
intro FMV / attract demo sends the whole sequence into the void (Round 664,
attempts 1/3/4).  This module only *waits* until the main menu is really
ready and then starts that same, unmodified script.  It sends no keys and
does not duplicate or alter ``auto_race.SEQUENCE``.

Main-menu ready predicate
-------------------------
All values are read-only dwords from the retail process (4.50, image base
0x400000).  The conjunction below was true for the 32 consecutive
``state_samples.jsonl`` rows from 07:52:02.305 up to the first key
(07:52:03.301) of the successful Round 601 baseline run (101 rows until the
race-type dialog opened), and false while the game was still in its intro /
attract state (Round 664: every sampled state was 0) or loading:

* ``0x729284 == 0``  front end (not race loading)
* ``0x853B5C == 0``  race tick has not started
* ``0x8ADA84 != 0``  menu entries exist (set by sub_492E50 when the menu is built)
* ``0x8ADBF4 == 0``  input map = main menu (dialog/setup pages use map 1)
* ``0x8ADC00`` in 0..9: the highlighted main-menu item is cycling
* ``0x8ADBFC > 0`` and ``0x9E6D54 > 0``: menu animation counters running
* ``0x726C20 == 0``  no "Select race type:" dialog is open
* ``0x8287C0 == 8``  display/canvas state seen in every successful menu sample

Round 601 baseline timeline (``build/recon/agent_round601/capture_E2/
attempt1_baseline``): launch 07:51:57.435; 8ADA84 0 at 07:52:01.772, 1 at
07:52:02.305 (8ADC00=2, 8ADBFC=558, 9E6D54=560); helper started 07:52:02.304;
first key 07:52:03.301; race tick 7 at 07:52:20.274 (launch+22.84 s).
Round 505's old flow reached tick 7 at t0+17.875 s with the same
launch+4.5 s helper start.  Round 664 used a copy with ``NoMovies=0``
(versus ``NoMovies=1`` here) and reached tick 7 only at launch+~52 s
(attempt 1) / ~61 s (attempt 4); its screenshots at 06:48:04 show the
attract demo and its v2 state log shows all zero.

CLI usage::

    python tools/memory_recon/menu_ready_launcher.py --pid 1234 \
        --trigger build/recon/journal/race.trigger \
        --menu-settle 0.3 --race-load 30 --snapshot-timeout 0.2
"""

from __future__ import annotations

import argparse
import ctypes as C
import json
import os
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
AUTO_RACE = HERE / "auto_race.py"

# Read-only dwords that make up the main-menu ready predicate.
ADDRS = {
    "loading_729284": 0x729284,
    "tick_853B5C": 0x853B5C,
    "menu_8ADA84": 0x8ADA84,
    "input_map_8ADBF4": 0x8ADBF4,
    "slot_8ADC00": 0x8ADC00,
    "anim_8ADBFC": 0x8ADBFC,
    "anim_9E6D54": 0x9E6D54,
    "dialog_726C20": 0x726C20,
    "canvas_8287C0": 0x8287C0,
}
DIALOG_TITLE_PTR = 0x726C24
PROCESS_VM_READ = 0x0010
PROCESS_QUERY_INFORMATION = 0x0400

if os.name == "nt":
    _k32 = C.WinDLL("kernel32", use_last_error=True)
    _k32.OpenProcess.argtypes = [C.c_uint, C.c_int, C.c_uint]
    _k32.OpenProcess.restype = C.c_void_p
    _k32.ReadProcessMemory.argtypes = [
        C.c_void_p, C.c_void_p, C.c_void_p, C.c_size_t,
        C.POINTER(C.c_size_t),
    ]
    _k32.ReadProcessMemory.restype = C.c_int
    _k32.CloseHandle.argtypes = [C.c_void_p]
    _k32.CloseHandle.restype = C.c_int


def open_process(pid: int) -> int | None:
    """Return a process handle with VM_READ, or None."""
    if os.name != "nt":
        raise OSError("menu_ready_launcher requires Windows")
    h = _k32.OpenProcess(PROCESS_VM_READ | PROCESS_QUERY_INFORMATION, 0, int(pid))
    return int(h) if h else None


def close_process(handle: int) -> None:
    if handle and os.name == "nt":
        _k32.CloseHandle(C.c_void_p(handle))


def read_memory(handle: int, address: int, size: int) -> bytes | None:
    buf = C.create_string_buffer(size)
    got = C.c_size_t(0)
    ok = _k32.ReadProcessMemory(
        C.c_void_p(handle), C.c_void_p(address), buf, size, C.byref(got)
    )
    if not ok or got.value != size:
        return None
    return buf.raw


def read_u32(handle: int, address: int) -> int | None:
    b = read_memory(handle, address, 4)
    return int.from_bytes(b, "little") if b is not None else None


def read_state(handle: int) -> dict:
    """Read the predicate inputs (never writes).  Missing reads become None."""
    state: dict = {}
    for name, addr in ADDRS.items():
        state[name] = read_u32(handle, addr)
    state["title"] = None
    title_ptr = read_u32(handle, DIALOG_TITLE_PTR)
    if state.get("dialog_726C20") not in (0, None) and title_ptr:
        raw = read_memory(handle, title_ptr, 96)
        if raw:
            state["title"] = raw.split(b"\0", 1)[0].decode("cp1252", "replace")
    state["utc"] = time.strftime("%Y-%m-%dT%H:%M:%S", time.gmtime()) + ".%03dZ" % (
        int(time.time() * 1000) % 1000
    )
    return state


def main_menu_ready(state: dict) -> bool:
    """The main-menu ready predicate (pure function over :func:`read_state`)."""
    if not state:
        return False
    return (
        state.get("loading_729284") == 0
        and state.get("tick_853B5C") == 0
        and state.get("menu_8ADA84") not in (None, 0)
        and state.get("input_map_8ADBF4") == 0
        and state.get("slot_8ADC00") is not None
        and 0 <= state["slot_8ADC00"] <= 9
        and (state.get("anim_8ADBFC") or 0) > 0
        and (state.get("anim_9E6D54") or 0) > 0
        and state.get("dialog_726C20") == 0
        and state.get("title") is None
        and state.get("canvas_8287C0") == 8
    )


def wait_for_main_menu(
    pid: int,
    timeout_s: float = 120.0,
    stable_s: float = 0.25,
    poll_s: float = 0.04,
    log_path: str | os.PathLike | None = None,
) -> dict | None:
    """Block until the predicate holds continuously for ``stable_s``.

    Returns the first ready state (with an extra ``wait_s`` key) or None on
    timeout.  Every sample is appended as one JSON object to ``log_path``.
    """
    t_start = time.time()
    handle = open_process(pid)
    if not handle:
        raise OSError(f"OpenProcess failed for pid {pid}")
    log = open(log_path, "w", encoding="utf-8") if log_path else None
    ready_since = None
    try:
        while time.time() - t_start < timeout_s:
            state = read_state(handle)
            state["t"] = round(time.time() - t_start, 4)
            ok = main_menu_ready(state)
            if log is not None:
                log.write(json.dumps(state) + "\n")
                log.flush()
            now = time.time()
            if ok:
                if ready_since is None:
                    ready_since = now
                if now - ready_since >= stable_s:
                    state["wait_s"] = round(now - t_start, 4)
                    return state
            else:
                ready_since = None
            time.sleep(poll_s)
        return None
    finally:
        if log is not None:
            log.close()
        close_process(handle)


def auto_race_command(
    pid: int,
    trigger: str | os.PathLike,
    menu_settle: float = 0.3,
    race_load: float = 30.0,
    snapshot_timeout: float = 0.2,
) -> list[str]:
    """The historical Round 505 / Round 601 invocation, unchanged."""
    return [
        sys.executable, str(AUTO_RACE),
        "--pid", str(pid),
        "--trigger", str(trigger),
        "--menu-settle", str(menu_settle),
        "--race-load", str(race_load),
        "--snapshot-timeout", str(snapshot_timeout),
    ]


def start_auto_race(
    pid: int,
    trigger: str | os.PathLike,
    stdout=None,
    menu_settle: float = 0.3,
    race_load: float = 30.0,
    snapshot_timeout: float = 0.2,
) -> subprocess.Popen:
    """Spawn the unmodified historical keyboard script after the menu gate."""
    return subprocess.Popen(
        auto_race_command(pid, trigger, menu_settle, race_load, snapshot_timeout),
        stdout=stdout if stdout is not None else subprocess.DEVNULL,
        stderr=subprocess.STDOUT,
        text=True,
    )


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--pid", type=int, required=True)
    ap.add_argument("--trigger", type=Path, required=True)
    ap.add_argument("--timeout", type=float, default=120.0)
    ap.add_argument("--stable", type=float, default=0.25)
    ap.add_argument("--log", type=Path, default=None,
                    help="optional JSONL of read-only state samples while waiting")
    ap.add_argument("--menu-settle", type=float, default=0.3)
    ap.add_argument("--race-load", type=float, default=30.0)
    ap.add_argument("--snapshot-timeout", type=float, default=0.2)
    args = ap.parse_args()

    state = wait_for_main_menu(args.pid, args.timeout, args.stable,
                               log_path=args.log)
    if state is None:
        print("main menu not ready before timeout", flush=True)
        return 2
    print("MENU_READY " + json.dumps(state, sort_keys=True), flush=True)
    rc = subprocess.call(auto_race_command(
        args.pid, args.trigger, args.menu_settle, args.race_load,
        args.snapshot_timeout,
    ))
    return rc


if __name__ == "__main__":
    raise SystemExit(main())
