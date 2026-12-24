#!/usr/bin/env python3
"""State-feedback auto-race navigator (Round 664) — STATUS: NOT VERIFIED.

Round 664: attempts 2-4 all returned rc=1 with three
"PHASE1: dialog not seen after Enter; state all zero".  Root cause: the game
was still on its engine-rendered attract/demo screen (~15 FPS) when the
sequence was sent; the interactive menu only appeared ~50 s after launch,
not when the window appeared.  The historical open-loop timing worked on
2026-12-21 (tick 7 at pid+22 s) but not any more.  Do NOT use this driver
unattended until a VERIFIED main-menu-ready predicate replaces the plain
window check.  Kept as the starting point for that fix, not as a working
auto-race.  See build/recon/round664/s4_cloudcap_REPORT.md.

State-feedback auto-race navigator (Round 664).

Why this exists
---------------
``auto_race.py`` sends one open-loop key sequence on fixed delays and never
looks at the game state.  It is known-flaky: Round 600 saw 4/6 attempts land
on the wrong menu (Load Replay / Connect Players), and Round 664 lost another
attempt (the race only started after the user navigated by hand).  A failed
attempt was also silent: the helper's stdout was piped and never drained, so
nobody could tell which key was lost.

This module keeps the historically-proven VK key route (``keybd_event``, the
same 18-key menu sequence) but makes every phase check the game state that
the successful baseline run shows:

    main menu --Down, Left x4, Enter--> "Select race type:" dialog
        (0x726C20 != 0, title string at 0x726C24 -> 0x726C20 slot)
    dialog --(Single Race must be highlighted: 0x5B7614 == label index)--> Enter
        -> setup page
    setup page --Down x10, Enter--> loading 0x729284 != 0 -> race tick 0x853B5C > 0

All reads are ReadProcessMemory on the already-running game (read-only).  It
never writes game memory.  Keys go through user32.keybd_event exactly like
auto_race.py; before every key the foreground window is checked and, if it
is not the game, focus_window() is called again.

Every step is logged (stdout + optional --log file) and a machine-readable
summary is written at exit, so the next failure says which phase/key failed.
On a phase failure the driver retries (Escape back to the menu, then the
prefix again) instead of assuming success.

CLI is a drop-in superset of auto_race.py's (--pid, --trigger, --wait-window,
--menu-settle, --race-load, --snapshot-timeout); --trigger is only written
after a race tick was actually observed.
"""
from __future__ import annotations

import argparse
import ctypes
import ctypes.wintypes as W
import json
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import auto_race as ar  # noqa: E402  (send_key / focus_window / game_window)

k32 = ctypes.WinDLL("kernel32", use_last_error=True)
k32.OpenProcess.argtypes = [ctypes.c_uint, ctypes.c_int, ctypes.c_uint]
k32.OpenProcess.restype = ctypes.c_void_p
k32.ReadProcessMemory.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_void_p,
                                  ctypes.c_size_t, ctypes.POINTER(ctypes.c_size_t)]
k32.ReadProcessMemory.restype = ctypes.c_int
k32.CloseHandle.argtypes = [ctypes.c_void_p]
user32 = ctypes.WinDLL("user32", use_last_error=True)
user32.GetForegroundWindow.restype = W.HWND

VK_DOWN, VK_UP, VK_LEFT, VK_RETURN, VK_ESCAPE = 0x28, 0x26, 0x25, 0x0D, 0x1B

# State addresses (all verified in docs/FUNCTION_ALIGNMENT.md / R601 baseline).
A_TICK = 0x853B5C
A_LOADING = 0x729284
A_RACE_TYPE = 0x7C4BF4
A_RACE_KIND = 0x661A7C
A_MENU_READY = 0x8ADA84
A_STARTED = 0x8ADBF4
A_DLG_OPEN = 0x726C20
A_DLG_TITLE_PTR = 0x726C24
A_DLG_SEL = 0x5B7614
A_DLG_N = 0x726CF0
A_DLG_LABELS = 0x726CF4

STATE_ADDRS = {
    "tick": A_TICK, "loading": A_LOADING, "race_type": A_RACE_TYPE,
    "race_kind": A_RACE_KIND, "menu_ready": A_MENU_READY, "started": A_STARTED,
    "dlg_open": A_DLG_OPEN, "dlg_title_ptr": A_DLG_TITLE_PTR, "dlg_sel": A_DLG_SEL,
    "dlg_n": A_DLG_N, "dlg_labels": A_DLG_LABELS,
}


class Log:
    def __init__(self, path: Path | None):
        self.path = path
        self.f = None
        self.t0 = time.time()
        if path:
            path.parent.mkdir(parents=True, exist_ok=True)
            self.f = open(path, "a", encoding="utf-8")

    def __call__(self, msg: str) -> None:
        line = f"[{time.time() - self.t0:7.3f}] {msg}"
        print(line, flush=True)
        if self.f:
            self.f.write(line + "\n")
            self.f.flush()

    def close(self):
        if self.f:
            self.f.close()


def read32(h, addr):
    b = ctypes.create_string_buffer(4)
    got = ctypes.c_size_t(0)
    if not k32.ReadProcessMemory(h, ctypes.c_void_p(addr), b, 4, ctypes.byref(got)) or got.value != 4:
        return None
    return int.from_bytes(b.raw, "little")


def readmem(h, addr, n):
    b = ctypes.create_string_buffer(n)
    got = ctypes.c_size_t(0)
    if not k32.ReadProcessMemory(h, ctypes.c_void_p(addr), b, n, ctypes.byref(got)) or got.value != n:
        return None
    return b.raw


def read_state(h) -> dict:
    st = {k: read32(h, a) for k, a in STATE_ADDRS.items() if k not in ("dlg_title_ptr", "dlg_n", "dlg_labels")}
    st["title"] = None
    st["labels"] = []
    tp = read32(h, A_DLG_TITLE_PTR)
    if tp:
        b = readmem(h, tp, 96)
        if b:
            st["title"] = b.split(b"\0", 1)[0].decode("latin-1", "replace")
    n = st.get("dlg_n") or 0
    lp = read32(h, A_DLG_LABELS) or read32(h, 0x72B6A8)
    if lp and 0 < n < 40:
        for i in range(n):
            p = read32(h, lp + 4 * i)
            if p:
                b = readmem(h, p, 64)
                st["labels"].append(b.split(b"\0", 1)[0].decode("latin-1", "replace") if b else None)
            else:
                st["labels"].append(None)
    return st


def short(st: dict) -> str:
    return (f"tick={st.get('tick')} loading={st.get('loading')} race_type={st.get('race_type')} "
            f"race_kind={st.get('race_kind')} menu_ready={st.get('menu_ready')} started={st.get('started')} "
            f"dlg_open={st.get('dlg_open')} title={st.get('title')!r} sel={st.get('dlg_sel')} labels={st.get('labels')}")


class Driver:
    def __init__(self, pid, hwnd, h, log: Log, summary_path: Path | None):
        self.pid, self.hwnd, self.h, self.log = pid, hwnd, h, log
        self.summary_path = summary_path
        self.summary = {"pid": pid, "keys": [], "phases": [], "retries": 0, "ok": False}

    def save(self):
        if self.summary_path:
            try:
                self.summary_path.write_text(json.dumps(self.summary, indent=1), encoding="utf-8")
            except Exception:
                pass

    def state(self) -> dict:
        return read_state(self.h)

    def ensure_foreground(self) -> bool:
        fg = user32.GetForegroundWindow()
        if fg == self.hwnd:
            return True
        self.log(f"foreground != game (fg={fg:#x}, game={self.hwnd:#x}); refocusing")
        ar.focus_window(self.hwnd)
        time.sleep(0.12)
        ok = user32.GetForegroundWindow() == self.hwnd
        self.log(f"refocus -> foreground_is_game={ok}")
        self.summary["refocus"] = self.summary.get("refocus", 0) + 1
        return ok

    def key(self, vk: int, hold: float = 0.05, tag: str = "") -> None:
        fg = self.ensure_foreground()
        ar.send_key(vk, hold)
        self.summary["keys"].append({"t": round(time.time() - self.log.t0, 3), "vk": hex(vk),
                                     "tag": tag, "fg_ok": fg})
        self.log(f"key vk={vk:#04x} hold={hold*1000:.0f}ms tag={tag} fg_ok={fg}")

    def wait_for(self, pred, timeout: float, poll: float = 0.02):
        end = time.time() + timeout
        while time.time() < end:
            st = self.state()
            if pred(st):
                return st
            time.sleep(poll)
        return None

    def race_started(self, timeout: float) -> bool:
        end = time.time() + timeout
        last = None
        while time.time() < end:
            st = self.state()
            if st.get("tick") and st["tick"] > 0:
                self.log(f"RACE TICK DETECTED tick={st['tick']} {short(st)}")
                return True
            if st.get("tick") != last:
                last = st.get("tick")
            time.sleep(0.02)
        return False

    # ---- phases ---------------------------------------------------------
    def phase_open_dialog(self) -> bool:
        """Main menu -> 'Select race type:' dialog (historical prefix)."""
        self.log("PHASE1 start: menu -> Select race type dialog")
        self.summary["phases"].append("open_dialog")
        # NOTE (Round 664): do NOT wait for 8ADA84 here.  In the successful
        # R601 baseline trace 8ADA84 was 0 at helper start and only became 1
        # *after* the dialog was confirmed (Enter2); waiting for it before
        # sending the wake/prefix keys deadlocks.  Send the historical prefix
        # at its verified relative timings and check the dialog state instead.
        if (self.state().get("tick") or 0) > 0:
            return True
        t0 = time.time()
        self.key(VK_DOWN, tag="p1_down")
        for i in range(4):
            target = t0 + (0.44, 0.62, 0.80, 1.37)[i]
            time.sleep(max(0.0, target - time.time()))
            self.key(VK_LEFT, tag=f"p1_left{i}")
        time.sleep(max(0.0, t0 + 2.48 - time.time()))
        self.key(VK_RETURN, tag="p1_enter1")
        st = self.wait_for(lambda s: s.get("dlg_open") not in (None, 0)
                           and (s.get("title") or "").startswith("Select race type"), 2.2)
        if st is None:
            self.log("PHASE1: dialog not seen after Enter; state=" + short(self.state()))
            return False
        self.log("PHASE1 OK dialog visible: " + short(st))
        return True

    def phase_pick_single_race(self) -> bool:
        """Dialog: make sure the highlighted label is Single Race, then Enter."""
        self.log("PHASE2 start: pick Single Race")
        self.summary["phases"].append("pick_single_race")
        st = self.state()
        labels = st.get("labels") or []
        sel = st.get("dlg_sel")
        if "Single Race" in labels:
            target = labels.index("Single Race")
        else:
            target = 0
            self.log(f"PHASE2: labels missing Single Race ({labels!r}); assuming index 0")
        ownv = 0
        while sel != target and ownv < 12:
            self.key(VK_DOWN if (sel is None or sel < target) else VK_UP, tag="p2_move")
            time.sleep(0.12)
            st = self.state()
            sel = st.get("dlg_sel")
            ownv += 1
        # If sel is the huge "no selection" value (0xFFFFFFFF), try Down once more.
        if sel == 0xFFFFFFFF:
            self.key(VK_DOWN, tag="p2_move_from_none")
            time.sleep(0.12)
            st = self.state()
            sel = st.get("dlg_sel")
        if sel != target:
            self.log(f"PHASE2: could not select Single Race: sel={sel} target={target} labels={labels!r}")
            return False
        self.log(f"PHASE2 selection ok: sel={sel} label={labels[sel] if sel is not None and sel < len(labels) else None}")
        self.key(VK_RETURN, tag="p2_enter2")
        # baseline: the dialog closes and menu input is consumed for ~0.6 s.
        time.sleep(1.2)
        return True

    def phase_start_race(self) -> bool:
        """Setup page -> RACE: historical Down x10 + Enter, then wait for race."""
        self.log("PHASE3 start: setup page -> RACE")
        self.summary["phases"].append("start_race")
        # after the dialog confirm the baseline shows 8ADA84 1 (input ready).
        st = self.wait_for(lambda s: s.get("menu_ready") not in (None, 0), 3.0)
        if st is None:
            self.log("PHASE3: 8ADA84 (menu input ready) never became nonzero; state=" + short(self.state()))
            return False
        time.sleep(0.8)
        for i in range(10):
            self.key(VK_DOWN, tag=f"p3_down{i}")
            time.sleep(0.16)
        time.sleep(0.2)
        self.key(VK_RETURN, tag="p3_enter3")
        if self.race_started(32.0):
            self.summary["ok"] = True
            return True
        st = self.state()
        self.log("PHASE3: race tick not observed after Down x10 + Enter; state=" + short(st))
        return False


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--pid", type=int, required=True)
    ap.add_argument("--trigger", type=Path, required=True)
    ap.add_argument("--log", type=Path, default=None)
    ap.add_argument("--summary", type=Path, default=None)
    ap.add_argument("--wait-window", type=float, default=20.0)
    ap.add_argument("--menu-settle", type=float, default=0.3)
    ap.add_argument("--race-load", type=float, default=30.0,
                    help="unused wait after success (accepted for CLI compatibility)")
    ap.add_argument("--snapshot-timeout", type=float, default=0.2)
    ap.add_argument("--focus-sleep", type=float, default=0.6)
    ap.add_argument("--max-retries", type=int, default=3)
    args = ap.parse_args()

    log = Log(args.log)
    try:
        deadline = time.time() + args.wait_window
        hwnd = None
        while time.time() < deadline:
            hwnd = ar.game_window(args.pid)
            if hwnd:
                break
            time.sleep(0.1)
        if not hwnd:
            log(f"game window for pid {args.pid} not found in {args.wait_window}s")
            return 2
        log(f"game window hwnd={hwnd:#x} pid={args.pid}")
        time.sleep(args.menu_settle)
        ok_fg = False
        for _ in range(5):
            ar.focus_window(hwnd)
            time.sleep(0.12)
            ok_fg = user32.GetForegroundWindow() == hwnd
            if ok_fg:
                break
        log(f"focus window -> foreground_is_game={ok_fg}")
        time.sleep(args.focus_sleep)

        h = k32.OpenProcess(0x0410, 0, args.pid)
        if not h:
            log("OpenProcess failed")
            return 3
        d = Driver(args.pid, hwnd, h, log, args.summary)
        d.summary["foreground_after_focus"] = ok_fg
        d.summary["start_state"] = read_state(h)
        log("state at start: " + short(d.summary["start_state"]))

        try:
            for attempt in range(1, args.max_retries + 1):
                d.summary["retries"] = attempt - 1
                log(f"===== attempt {attempt} =====")
                if d.race_started(0.05):
                    d.summary["ok"] = True
                    break
                if not d.phase_open_dialog():
                    # back out of whatever screen we reached and retry the prefix
                    d.key(VK_ESCAPE, tag="p1_escape")
                    time.sleep(0.8)
                    continue
                if not d.phase_pick_single_race():
                    d.key(VK_ESCAPE, tag="p2_escape")
                    time.sleep(0.8)
                    continue
                if d.phase_start_race():
                    break
                # phase 3 failed: go back with Escape and retry the whole prefix
                d.key(VK_ESCAPE, tag="p3_escape")
                time.sleep(0.8)
            d.summary["ok"] = d.summary["ok"] or d.race_started(1.0)
            d.summary["end_state"] = read_state(h)
            log("END state: " + short(d.summary["end_state"]))
        finally:
            d.save()
            k32.CloseHandle(h)
        if not d.summary["ok"]:
            log("FAILED: no race tick was reached by the state-feedback navigator")
            return 1
        args.trigger.parent.mkdir(parents=True, exist_ok=True)
        args.trigger.write_text("go\n")
        log(f"OK: race tick reached; trigger written {args.trigger}")
        return 0
    finally:
        log.close()


if __name__ == "__main__":
    sys.exit(main())
