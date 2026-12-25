#!/usr/bin/env python3
"""Round 725: ONE controlled retail launch (60 fps FIFO copy) + cdbX64 exact-frame capture.

Changes vs R724:
  * fresh copy target/tmp/retail725windbg has vulkan.ini UncappedFPS=0 (60 fps), AA=8.
  * TARGET tick is a CLI argument (451 for A, 640 for B; one launch each).
  * menu gate: strict launcher predicate also required dialog_726C20==0 and title is None.
    With the CURRENT E NFS4 SAVEDATA that is never true (dialog_726C20==1 from the
    first menu sample) -> relaxed main-menu predicate (everything except dialog/title).
  * no per-tick state window anymore: only flush window wf_<n>_primary.bin is written.
    Tick state = one conditional bp hit at 0x51BD7A with dwo(0x853B5C)==0nTARGET.


Design = R723 plan (build/recon/round723/s4_windbg_plan_REPORT.md) plus the
R723 Sec 4.3 "window fallback":

  * fresh copy target/tmp/retail724windbg: NoMovies=1, retail vulkana.dll,
    vulkan.ini AntiAliasing=8 untouched.
  * renderdoccmd capture -d <copy> <copy>/nfs4.exe  (Vulkan layer)
  * main-menu gate (menu_ready_launcher) -> OLD tools/memory_recon/auto_race.py
  * cdbX64 attaches at the main menu (tick==0), continues, then when the sim
    tick reaches ARM_TICK we DebugBreakProcess, install ONE conditional
    breakpoint at 0x51BD7A and let it fire only when dwo(0x853B5C)==451.
    The whole process is frozen there -> tick451 state written by .writemem.
  * F12 keydown is held; the breakpoint at 0x51BD7A is replaced by an
    auto-continuing state-window dispatcher (ticks 452..WIN_TICK_HI) and the
    breakpoint at _THRASH_flushwindow@0 is replaced by an auto-continuing
    flush-window dispatcher (each flush writes wf_<n>_primary.bin, 1,223,160 B).
    This is the R723 Sec 4.3 fallback: after a debugger stop the sim catch-up
    loop may run tick 452..T before drawing frame T, and RenderDoc's F12
    hotkey / StartCapture has ~1-frame latency (R723 measured +23 ms).  Saving
    every tick state + every flush primary in a window lets the offline
    RDC-VB-byte-equality search find the actual same-frame pair.
  * release F12 when the RenderDoc app log says "Starting capture"; wait for
    the new .rdc; copy it; detach/quit cdb; clean up only our pid.

All state/.writemem are done while the debuggee is stopped at a breakpoint, so
there is no torn read.  Offline (s4_windbg_cap724_analyze.py) we require:
  RDC full VB == some wf_<n>_primary.bin byte-for-byte
  and that buffer's 312 cloud records satisfy exact-lattice with the scroll of
  the tick state saved at the tick boundary that produced it (prefer 451).
"""
from __future__ import annotations

import ctypes
import ctypes.wintypes as wt
import hashlib
import importlib.util
import json
import os
import re
import shutil
import struct
import subprocess
import sys
import threading
import time
import traceback
from pathlib import Path

ROOT = Path(r"D:/GitHub/nfs4")
OUT = ROOT / "build/recon/round725"
GAME = ROOT / "target/tmp/retail725windbg"
EXE = GAME / "nfs4.exe"
RD = ROOT / "build/tools/RenderDoc_1.47_64"
RDCMD = RD / "renderdoccmd.exe"

# ---- CLI: --tick N [--arm N]
TARGET_TICK = 451
ARM_TICK = None
for _i, _a in enumerate(sys.argv[1:]):
    if _a == "--tick":
        TARGET_TICK = int(sys.argv[_i + 2])
    elif _a == "--arm":
        ARM_TICK = int(sys.argv[_i + 2])
if ARM_TICK is None:
    ARM_TICK = TARGET_TICK - 4
RUN_DIR = OUT / ("run%d" % TARGET_TICK)
CAP = RUN_DIR / "capture"
WB = RUN_DIR / "windbg"
WIN = WB / "win"
SYMDIR = WB / "empty_syms"
CDB = r"C:/Users/River/AppData/Local/Microsoft/WindowsApps/cdbX64.exe"
TMP = Path(os.environ.get("TEMP", r"C:\Windows\Temp")) / "RenderDoc"

N_FLUSH = 420
VULKANA_FLUSH_RVA = 0x1EE00
VULKANA_PRIMARY_GLOBAL = 0x1095AF8
PRIMARY_LEN = 0x12A9F8  # 1,223,160 B

PROMPT_RE = re.compile(rb"\d+:\d+(?::[A-Za-z0-9]+)?> ")

k32 = ctypes.WinDLL("kernel32", use_last_error=True)
k32.OpenProcess.restype = ctypes.c_void_p
k32.OpenProcess.argtypes = [ctypes.c_uint, ctypes.c_int, ctypes.c_uint]
k32.ReadProcessMemory.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_void_p,
                                  ctypes.c_size_t, ctypes.POINTER(ctypes.c_size_t)]
k32.CloseHandle.argtypes = [ctypes.c_void_p]
k32.DebugBreakProcess.argtypes = [ctypes.c_void_p]
user32 = ctypes.WinDLL("user32", use_last_error=True)
user32.keybd_event.argtypes = [ctypes.c_ubyte, ctypes.c_ubyte, ctypes.c_uint, ctypes.c_size_t]

T0 = time.time()
LOG = None


def _log_handle():
    global LOG
    if LOG is None:
        LOG = open(RUN_DIR / "capture_controller.log", "w", encoding="utf-8", buffering=1)
    return LOG


def log(*a):
    s = "%.3f " % (time.time() - T0) + " ".join(str(x) for x in a)
    print(s, flush=True)
    _log_handle().write(s + "\n")


def sha_bytes(b: bytes) -> str:
    return hashlib.sha256(b).hexdigest()


def sha_file(p: Path) -> str:
    return hashlib.sha256(Path(p).read_bytes()).hexdigest()


def read_mem(h, addr: int, n: int):
    b = ctypes.create_string_buffer(n)
    got = ctypes.c_size_t(0)
    ok = k32.ReadProcessMemory(ctypes.c_void_p(h), ctypes.c_void_p(addr), b, n, ctypes.byref(got))
    if not ok or got.value != n:
        return None
    return b.raw


def read_u32(h, addr: int):
    b = read_mem(h, addr, 4)
    return int.from_bytes(b, "little") if b else None


def read_f32_bits(h, addr: int):
    b = read_mem(h, addr, 4)
    return int.from_bytes(b, "little") if b else None


def tick_of(h):
    return read_u32(h, 0x853B5C)


class MODULEENTRY32W(ctypes.Structure):
    _fields_ = [("dwSize", wt.DWORD), ("th32ModuleID", wt.DWORD), ("th32ProcessID", wt.DWORD),
                ("GlblcntUsage", wt.DWORD), ("ProccntUsage", wt.DWORD),
                ("modBaseAddr", ctypes.c_void_p), ("modBaseSize", wt.DWORD),
                ("hModule", ctypes.c_void_p), ("szModule", wt.WCHAR * 256),
                ("szExePath", wt.WCHAR * 260)]


def module_base(pid: int, dllname: str):
    k32.CreateToolhelp32Snapshot.restype = ctypes.c_void_p
    k32.CreateToolhelp32Snapshot.argtypes = [wt.DWORD, wt.DWORD]
    k32.Module32FirstW.argtypes = [ctypes.c_void_p, ctypes.POINTER(MODULEENTRY32W)]
    k32.Module32NextW.argtypes = [ctypes.c_void_p, ctypes.POINTER(MODULEENTRY32W)]
    snap = k32.CreateToolhelp32Snapshot(0x18, pid)
    if snap in (None, ctypes.c_void_p(-1).value):
        raise OSError("CreateToolhelp32Snapshot failed")
    try:
        me = MODULEENTRY32W()
        me.dwSize = ctypes.sizeof(MODULEENTRY32W)
        ok = k32.Module32FirstW(snap, ctypes.byref(me))
        while ok:
            if me.szModule.lower() == dllname.lower():
                return int(me.modBaseAddr or 0), int(me.modBaseSize)
            ok = k32.Module32NextW(snap, ctypes.byref(me))
        return None
    finally:
        k32.CloseHandle(snap)


# ---------------------------------------------------------------- cdb files
def state_cdb_text(prefix: str, mark: str = "START", marker: str | None = None) -> str:
    w = lambda name: str(WIN / name)
    mtag = marker or prefix.upper()
    L = [".echo ===%s_%s_START===" % (mtag, mark)]
    L.append('.printf "%s tick=%%u start=%%u lim60=%%u lim68=%%u\\n", dwo(0x853b5c), dwo(0x853b64), dwo(0x853b60), dwo(0x853b68)' % prefix)
    def wm(suffix, addr, n):
        L.append(".writemem %s %s %s" % (w("%s_%s.bin" % (prefix, suffix)), addr, n))
    wm("globals_853A80", "0x853A80", "L0x100")
    wm("cloud_params_7C8580", "0x7C8580", "L0x60")
    wm("cloud_grid_pos_7C8B68", "0x7C8B68", "L0x7EC")
    wm("cloud_grid_uvcolor_7C9354", "0x7C9354", "L0x7EC")
    wm("rng_5C3A68", "0x5C3A68", "L0x18")
    wm("weather_8B1BA8", "0x8B1BA8", "L0x30")
    wm("hud_7C3D80", "0x7C3D80", "L0x60")
    wm("hud_7C4B00", "0x7C4B00", "L0x40")
    wm("racer_count_661A64", "0x661A64", "L0x4")
    wm("racer_ptrs_661AC8", "0x661AC8", "L0x20")
    for i in range(8):
        L.append("r @$t0 = dwo(0x661AC8 + 0x%X)" % (i * 4))
        L.append(".if (@$t0 != 0) { .writemem %s @$t0 L0xAD4 } .else { .echo %s_racer%d_NULL }"
                 % (w("%s_racer%d_raw_ad4.bin" % (prefix, i)), prefix, i))
    L.append("r @$t1 = dwo(0x661958)")
    L.append(".if (@$t1 == 0) { r @$t1 = dwo(0x661950) }")
    L.append(".if (@$t1 != 0) { .writemem %s @$t1 L0x190 } .else { .echo %s_CAMERA_NULL }"
             % (w("%s_camera_raw_190.bin" % prefix), prefix))
    wm("view_context_raw_120", "0x828FE8", "L0x120")
    L.append(".echo ===%s_%s_DONE===" % (mtag, mark))
    return "\n".join(L) + "\n"


def flush_cdb_text(idx: int, primary_ptr_va: int) -> str:
    w = lambda name: str(WIN / name)
    p = "wf_%03d" % idx
    L = [".echo ===%s_START===" % p]
    L.append(".writemem %s 0x853A80 L0x100" % w(p + "_globals_853A80.bin"))
    L.append(".writemem %s 0x7C8580 L0x60" % w(p + "_cloud_params_7C8580.bin"))
    L.append("r @$t2 = dwo(0x%X)" % primary_ptr_va)
    L.append(".if (@$t2 != 0) { .writemem %s @$t2 L0x12A9F8 } .else { .echo %s_PRIMARY_NULL }"
             % (w(p + "_primary.bin"), p))
    L.append(".echo ===%s_DONE===" % p)
    return "\n".join(L) + "\n"


def generate_cdb_files(vk_base: int):
    WIN.mkdir(parents=True, exist_ok=True)
    SYMDIR.mkdir(parents=True, exist_ok=True)
    (WB / "tick_state.cdb").write_text(
        state_cdb_text("bpt%d" % TARGET_TICK, "STATE", "BPT%d" % TARGET_TICK), encoding="ascii")
    # flush window (persistent counter @$t10)
    fdisp = ["r @$t10 = @$t10 + 1"]
    for k in range(1, N_FLUSH + 1):
        (WB / ("wf_%03d.cdb" % k)).write_text(flush_cdb_text(k, vk_base + VULKANA_PRIMARY_GLOBAL), encoding="ascii")
        fdisp.append('.if (@$t10 == 0n%d) { $$>a<wf_%03d.cdb; gc }' % (k, k))
    fdisp.append("gc")
    (WB / "window_flush_dispatch.cdb").write_text("\n".join(fdisp) + "\n", encoding="ascii")


# ---------------------------------------------------------------- cdb driver
class Cdb:
    def __init__(self, pid: int, logo: Path, transcript: Path):
        if logo.exists():
            logo.unlink()
        self.logo = logo
        self.transcript_path = transcript
        self.tr = open(transcript, "wb", buffering=0)
        self.proc = subprocess.Popen(
            [CDB, "-p", str(pid), "-y", str(SYMDIR), "-logo", str(logo)],
            cwd=str(WB), stdin=subprocess.PIPE, stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT, bufsize=0)
        self.cond = threading.Condition()
        self.buf = bytearray()
        self.scan = 0
        self.eof = False
        threading.Thread(target=self._reader, daemon=True).start()

    def _reader(self):
        try:
            while True:
                chunk = self.proc.stdout.read(4096)
                if not chunk:
                    break
                with self.cond:
                    self.buf.extend(chunk)
                    self.cond.notify_all()
                try:
                    self.tr.write(chunk)
                except Exception:
                    pass
        finally:
            with self.cond:
                self.eof = True
                self.cond.notify_all()
            try:
                self.tr.close()
            except Exception:
                pass

    def send(self, s: str):
        self.proc.stdin.write((s + "\n").encode("ascii", "replace"))
        self.proc.stdin.flush()

    def prompt_nowait(self):
        with self.cond:
            m = PROMPT_RE.search(self.buf, self.scan)
            if not m:
                return None
            text = bytes(self.buf[self.scan:m.start()])
            self.scan = m.end()
            return text

    def wait_prompt(self, timeout: float) -> bytes:
        end = time.time() + timeout
        with self.cond:
            while True:
                m = PROMPT_RE.search(self.buf, self.scan)
                if m:
                    text = bytes(self.buf[self.scan:m.start()])
                    self.scan = m.end()
                    return text
                if self.eof:
                    raise RuntimeError("cdb stdout reached EOF while waiting for prompt")
                rem = end - time.time()
                if rem <= 0:
                    raise TimeoutError("cdb prompt timeout; tail=" + repr(bytes(self.buf[-400:])))
                self.cond.wait(min(rem, 0.2))

    def cmd(self, s: str, timeout: float = 20.0) -> bytes:
        self.send(s)
        return self.wait_prompt(timeout)

    def wait_marker_or_prompt(self, marker: bytes, timeout: float):
        """Return ('marker', text) when marker + following prompt arrived, else ('prompt', text)."""
        end = time.time() + timeout
        with self.cond:
            while True:
                idx = self.buf.find(marker, self.scan)
                if idx >= 0:
                    m = PROMPT_RE.search(self.buf, idx + len(marker))
                    if m:
                        text = bytes(self.buf[self.scan:m.start()])
                        self.scan = m.end()
                        return "marker", text
                m = PROMPT_RE.search(self.buf, self.scan)
                if m:
                    text = bytes(self.buf[self.scan:m.start()])
                    self.scan = m.end()
                    return "prompt", text
                if self.eof:
                    raise RuntimeError("cdb EOF waiting for marker %r" % marker)
                rem = end - time.time()
                if rem <= 0:
                    raise TimeoutError("timeout waiting for %r; tail=%r" % (marker, bytes(self.buf[-300:])))
                self.cond.wait(min(rem, 0.2))


def decode(b: bytes) -> str:
    return b.decode("utf-8", "replace")


# ---------------------------------------------------------------- relaxed menu gate
def relaxed_menu_ok(st: dict) -> bool:
    if not st:
        return False
    return (
        st.get("loading_729284") == 0
        and st.get("tick_853B5C") == 0
        and st.get("menu_8ADA84") not in (None, 0)
        and st.get("input_map_8ADBF4") == 0
        and st.get("slot_8ADC00") is not None
        and 0 <= st["slot_8ADC00"] <= 9
        and (st.get("anim_8ADBFC") or 0) > 0
        and (st.get("anim_9E6D54") or 0) > 0
        and st.get("canvas_8287C0") == 8
    )


def wait_for_menu_relaxed(pid: int, log_path: Path, timeout_s=200.0, stable_s=0.25, poll_s=0.03):
    """Main menu predicate = the strict R601 one MINUS dialog/title.

    With the current E NFS4 SAVEDATA dialog_726C20 stays 1 for the whole main menu,
    so the strict conjunction can never hold.  All other conditions still required.
    """
    import importlib.util as _ilu
    spec = _ilu.spec_from_file_location("menu_ready_launcher_g725",
                                        str(ROOT / "tools/memory_recon/menu_ready_launcher.py"))
    m = _ilu.module_from_spec(spec)
    spec.loader.exec_module(m)
    handle = m.open_process(pid)
    if not handle:
        raise OSError("OpenProcess(VM_READ) failed for pid %d" % pid)
    f = open(log_path, "w", encoding="utf-8")
    t0 = time.time()
    ready_since = None
    strict_seen = False
    last_report = 0.0
    last_dialog = None
    try:
        while time.time() - t0 < timeout_s:
            st = m.read_state(handle)
            st["t"] = round(time.time() - t0, 4)
            st["relaxed_ok"] = relaxed_menu_ok(st)
            try:
                st["strict_ok"] = m.main_menu_ready(st)
            except Exception:
                st["strict_ok"] = False
            if st["strict_ok"]:
                strict_seen = True
            f.write(json.dumps(st) + "\n")
            f.flush()
            now = time.time()
            if st["relaxed_ok"]:
                if ready_since is None:
                    ready_since = now
                if now - ready_since >= stable_s:
                    st["wait_s"] = round(now - t0, 4)
                    st["strict_seen"] = strict_seen
                    return st
            else:
                ready_since = None
            if st.get("dialog_726C20") != last_dialog or now - last_report > 5.0:
                last_report = now
                last_dialog = st.get("dialog_726C20")
                log("menu-wait t=%.1f tick=%s load=%s menu=%s imap=%s slot=%s anim=%s anim9=%s dlg=%s canvas=%s ok=%s strict=%s" % (
                    now - t0, st.get("tick_853B5C"), st.get("loading_729284"), st.get("menu_8ADA84"),
                    st.get("input_map_8ADBF4"), st.get("slot_8ADC00"), st.get("anim_8ADBFC"),
                    st.get("anim_9E6D54"), st.get("dialog_726C20"), st.get("canvas_8287C0"),
                    st.get("relaxed_ok"), st.get("strict_ok")))
            time.sleep(poll_s)
        return None
    finally:
        f.close()
        m.close_process(handle)


# ---------------------------------------------------------------- main
def resume_until_running(cdb: Cdb, h, timeout=2.0, settle=0.25):
    """After an attach-break, 'g' may stop again once (cdb initial break).  Send g until it runs."""
    cdb.send("g")
    end = time.time() + timeout
    time.sleep(0.02)
    while time.time() < end:
        p = cdb.prompt_nowait()
        if p is not None:
            log("resume: prompt arrived again (len %d) -> g again; tail=%r" % (len(p), decode(p[-200:])))
            cdb.send("g")
            end = time.time() + timeout
            time.sleep(0.02)
            continue
        time.sleep(0.01)
    time.sleep(settle)
    p = cdb.prompt_nowait()
    if p is not None:
        log("resume: prompt after settle -> g again; tail=%r" % decode(p[-200:]))
        cdb.send("g")
        time.sleep(0.05)
        p = cdb.prompt_nowait()
        if p is not None:
            raise RuntimeError("cdb keeps stopping: " + decode(p[-300:]))


def main() -> int:
    import psutil

    for sub in (CAP, WB):
        if sub == WB and sub.exists():
            pass
    CAP.mkdir(parents=True, exist_ok=True)
    # fresh capture dirs
    if CAP.exists():
        shutil.rmtree(CAP)
    CAP.mkdir(parents=True, exist_ok=True)
    if WB.exists():
        shutil.rmtree(WB)
    WB.mkdir(parents=True, exist_ok=True)
    WIN.mkdir(parents=True, exist_ok=True)
    SYMDIR.mkdir(parents=True, exist_ok=True)

    # ---------------- preflight: no concurrent target / qrenderdoc
    procs = subprocess.run(["tasklist", "/FO", "CSV", "/NH"], capture_output=True, text=True).stdout
    leftover = [l for l in procs.splitlines()
                if any(x in l.lower() for x in ("nfs4.exe", "renderdoccmd", "qrenderdoc"))]
    if leftover:
        raise SystemExit("refusing: leftover processes: " + repr(leftover))
    log("preflight OK; no nfs4/renderdoc/qrenderdoc")

    # ---------------- launch under RenderDoc
    before_rdc = {p.name for p in TMP.glob("*.rdc")} if TMP.exists() else set()
    before_logs = {p.name for p in TMP.glob("RenderDoc_app_*.log")} if TMP.exists() else set()
    env = os.environ.copy()
    env["ENABLE_VULKAN_RENDERDOC_CAPTURE"] = "1"
    env["VK_LAYER_PATH"] = str(RD) + ";" + str(RD / "x86")
    env["NFS4_THRASH_LOG"] = str(CAP / "same_run_driver.log")
    for k in list(env):
        if k.startswith("NFS4_") and k != "NFS4_THRASH_LOG":
            env.pop(k, None)
    launch_log = open(CAP / "retail_launch.log", "wb")
    log("launching renderdoccmd capture -d", GAME)
    p = subprocess.Popen([str(RDCMD), "capture", "-d", str(GAME), str(EXE)], cwd=str(ROOT), env=env,
                         stdout=launch_log, stderr=subprocess.STDOUT)
    pid = None
    h = None
    hp = None
    cdb = None
    ar = None
    f12_down = False
    auto_log = None

    try:
        tlaunch = time.time()
        while time.time() - tlaunch < 30:
            for q in psutil.process_iter(["pid", "name", "exe"]):
                if (q.info["name"] or "").lower() == "nfs4.exe" and q.info.get("exe") and \
                        str(q.info["exe"]).lower().startswith(str(GAME).lower()):
                    pid = q.info["pid"]
                    break
            if pid:
                break
            time.sleep(0.05)
        if not pid:
            raise SystemExit("no nfs4.exe from fresh copy")
        log("pid", pid)
        h = k32.OpenProcess(0x0410, False, pid)
        hp = k32.OpenProcess(0x1F0FFF, False, pid)
        if not h or not hp:
            raise OSError("OpenProcess failed %d" % ctypes.get_last_error())
        tp = time.time()

        mspec = importlib.util.spec_from_file_location("menu_ready_launcher",
                                                       str(ROOT / "tools/memory_recon/menu_ready_launcher.py"))
        mrl = importlib.util.module_from_spec(mspec)
        mspec.loader.exec_module(mrl)

        gate = wait_for_menu_relaxed(pid, CAP / "main_menu_wait.jsonl", timeout_s=200.0,
                                     stable_s=0.25, poll_s=0.03)
        if gate is None:
            raise SystemExit("relaxed main menu predicate not observed")
        log("MENU_READY(relaxed) after %.2fs tick=%s dialog=%s slot=%s" % (
            time.time() - tp, gate.get("tick_853B5C"), gate.get("dialog_726C20"), gate.get("slot_8ADC00")))
        (CAP / "menu_ready_gate.json").write_text(json.dumps({
            "predicate": "relaxed: loading==0 & tick==0 & menu!=0 & input_map==0 & slot 0..9 & anim>0 & anim9>0 & canvas==8 (NO dialog/title)",
            "strict_predicate": "menu_ready_launcher.main_menu_ready",
            "state": gate}, indent=1), encoding="utf-8")

        # ---------------- cdb attach at the main menu (tick==0)
        cdb = Cdb(pid, WB / "cdb.log", CAP / "cdb_stdout.bin")
        attach_text = cdb.wait_prompt(30.0)
        log("cdb attached; initial prompt len", len(attach_text))
        (CAP / "cdb_attach.txt").write_bytes(attach_text)
        resume_until_running(cdb, h)
        if tick_of(h) != 0:
            log("WARNING tick after attach != 0:", tick_of(h))

        # ---------------- old auto_race (unmodified helper)
        auto_log = open(CAP / "auto_race_stdout.log", "wb")
        ar = mrl.start_auto_race(pid, CAP / "unused.trigger", stdout=auto_log)
        log("auto_race started pid", ar.pid)

        # ---------------- wait for the tick to approach the target
        t0 = time.time()
        last_tick = None
        last_log = 0
        armed = False
        while time.time() - t0 < 150:
            tick = tick_of(h)
            if tick != last_tick:
                last_tick = tick
                if tick is not None and (tick <= 3 or tick >= ARM_TICK - 5):
                    log("tick", tick)
            # unexpected debugger stop (first-chance exception etc.) -> continue
            ptext = cdb.prompt_nowait()
            if ptext is not None:
                log("unexpected prompt before bp (len %d) tick=%s; tail=%r" % (len(ptext), tick, decode(ptext[-300:])))
                cdb.send("g")
                continue
            if tick is not None and tick >= ARM_TICK:
                break
            if tick is not None and tick > TARGET_TICK:
                raise RuntimeError("tick ran past target before arming: %s" % tick)
            time.sleep(0.004)
        else:
            raise TimeoutError("tick never reached ARM_TICK")

        # ---------------- DebugBreakProcess (only safe: cdb attached, process running, tick moving)
        if cdb.proc.poll() is not None:
            raise RuntimeError("cdb exited before arm")
        tick_before = tick_of(h)
        if not k32.DebugBreakProcess(ctypes.c_void_p(hp)):
            raise OSError("DebugBreakProcess failed: %d" % ctypes.get_last_error())
        br = cdb.wait_prompt(15.0)
        tick_at_break = tick_of(h)
        log("DebugBreak at tick_before=%s tick_at_break=%s tail=%r" %
            (tick_before, tick_at_break, decode(br[-200:])))
        (CAP / "arm.json").write_text(json.dumps({
            "arm_tick": ARM_TICK, "tick_before_debugbreak": tick_before,
            "tick_at_break": tick_at_break, "target_tick": TARGET_TICK,
            "t1_wall_ms": round(time.time() * 1000)}, indent=1), encoding="utf-8")

        if tick_at_break is None or tick_at_break > TARGET_TICK:
            raise RuntimeError("missed tick %d (at break %s); not installing the bp" % (TARGET_TICK, tick_at_break))

        # R724 fix: generate ALL cdb files (incl. tick451_state.cdb) BEFORE arming the bp.
        # The first R724 attempt failed because tick451_state.cdb was only generated after
        # the tick451 stop had already been hit ("Command file execution failed ... file not found").
        vk = module_base(pid, "vulkana.dll")
        if not vk:
            raise RuntimeError("vulkana.dll not found in module list")
        vk_base, vk_size = vk
        log("vulkana base 0x%X size 0x%X" % (vk_base, vk_size))
        generate_cdb_files(vk_base)
        assert (WB / "tick_state.cdb").exists(), "tick_state.cdb missing before arm"
        log("generated cdb files: tick_state.cdb + flush dispatch (%d flushes)" % N_FLUSH)

        # ---------------- conditional breakpoint at post-incl site
        cmd = ('bp 0x51bd7a ".if (dwo(0x853b5c) == 0n%d) { $$>a<tick_state.cdb; .echo BPT%d_STOPPED } '
               '.else { gc }"' % (TARGET_TICK, TARGET_TICK))
        resp = cdb.cmd(cmd)
        log("bp set:", decode(resp[-300:]).strip())
        cdb.send("g")

        # ---------------- wait for the tick451 state dump
        got_state = False
        deadline = time.time() + 90
        while time.time() < deadline:
            ev, text = cdb.wait_marker_or_prompt(("===BPT%d_STATE_DONE===" % TARGET_TICK).encode(), max(1.0, deadline - time.time()))
            if ev == "marker":
                log("BPT%d STATE SAVED; text tail=%r" % (TARGET_TICK, decode(text[-260:])))
                got_state = True
                break
            tr = tick_of(h)
            log("prompt while waiting for %d (tick=%s); tail=%r" % (TARGET_TICK, tr, decode(text[-300:])))
            if tr == TARGET_TICK:
                # condition matched but the command-list include may have errored; run the state script manually
                log("tick==%d at prompt: running tick_state.cdb manually at prompt" % TARGET_TICK)
                cdb.send("$$>a<tick_state.cdb")
                ev2, text2 = cdb.wait_marker_or_prompt(("===BPT%d_STATE_DONE===" % TARGET_TICK).encode(), 20)
                if ev2 == "marker":
                    got_state = True
                    break
                log("manual state script failed:", decode(text2[-300:]))
                break
            elif tr is not None and tr < TARGET_TICK:
                cdb.send("g")
                continue
            else:
                log("tick advanced past %d before state dump (tick=%s)" % (TARGET_TICK, tr))
                break
        if not got_state:
            raise RuntimeError("did not capture tick%d state" % TARGET_TICK)

        # verify tick/scroll from the files just written
        sp = "bpt%d" % TARGET_TICK
        gpath = WIN / ("%s_globals_853A80.bin" % sp)
        ppath = WIN / ("%s_cloud_params_7C8580.bin" % sp)
        gb = gpath.read_bytes() if gpath.exists() else b""
        pb = ppath.read_bytes() if ppath.exists() else b""
        tick_file = struct.unpack_from("<I", gb, 0xDC)[0] if len(gb) == 0x100 else None
        start_tick = struct.unpack_from("<I", gb, 0xE4)[0] if len(gb) == 0x100 else None
        started_flag = struct.unpack_from("<I", gb, 0xD8)[0] if len(gb) == 0x100 else None
        scroll_v = struct.unpack_from("<I", pb, 0x28)[0] if len(pb) == 0x60 else None
        cam_kind = None
        cpath = WIN / ("%s_camera_raw_190.bin" % sp)
        if cpath.exists() and cpath.stat().st_size == 0x190:
            cam_kind = struct.unpack_from("<I", cpath.read_bytes(), 0)[0]
        log("state: tick_file=%s start=%s started=%s scroll_v_bits=%s camera_kind=%s (target tick=%d)" %
            (tick_file, start_tick, started_flag, hex(scroll_v) if scroll_v is not None else None,
             cam_kind, TARGET_TICK))
        state_ok = (tick_file == TARGET_TICK)
        if not state_ok:
            raise RuntimeError("state tick mismatch: file %s != target %d" % (tick_file, TARGET_TICK))

        # ---------------- swap bp 451 -> auto-continuing window + flush window
        bl = cdb.cmd("bl")
        log("bl after tick451:\n" + decode(bl))
        # we only ever set the one tick451 bp in this session -> clear all, then add the windows
        r = cdb.cmd("bc *")
        log("bc * ->", decode(r).strip()[-120:])
        r = cdb.cmd('bp 0x%X "$$>a<window_flush_dispatch.cdb"' % (vk_base + VULKANA_FLUSH_RVA))
        log("window flush bp:", decode(r).strip()[-200:])
        r = cdb.cmd("r @$t10 = 0")
        log("flush counter init:", decode(r).strip()[-100:])
        r = cdb.cmd("bl")
        log("bl before go:\n" + decode(r))

        # ---------------- F12 down, go
        user32.keybd_event(0x7B, 0, 0, 0)
        f12_down = True
        f12_sent_ms = round(time.time() * 1000)
        cdb.send("g")
        log("F12 down + g at", f12_sent_ms)

        # ---------------- wait for RenderDoc to start & write the rdc
        applog = None
        for q in TMP.glob("RenderDoc_app_*.log"):
            try:
                if q.name not in before_logs and q.stat().st_mtime >= tlaunch - 2:
                    applog = q
            except Exception:
                pass
        log("applog", applog)
        start_detect_ms = None
        new_rdc = None
        tcap = time.time()
        mon = open(CAP / "monitor_ticks.jsonl", "w", encoding="utf-8")
        lastmon = 0
        prompts = 0
        while time.time() - tcap < 120:
            tick = tick_of(h)
            now = time.time()
            if now - lastmon >= 0.05:
                lastmon = now
                mon.write(json.dumps({"t_ms": round(now * 1000), "tick": tick, "f12_down": f12_down}) + "\n")
            if applog and start_detect_ms is None:
                try:
                    if "Starting capture" in applog.read_text(errors="ignore"):
                        start_detect_ms = round(time.time() * 1000)
                        log("RenderDoc log: Starting capture at +%d ms after F12" % (start_detect_ms - f12_sent_ms))
                        if f12_down:
                            user32.keybd_event(0x7B, 0, 2, 0)
                            f12_down = False
                            log("F12 up")
                except Exception:
                    pass
            ptext = cdb.prompt_nowait()
            if ptext is not None:
                prompts += 1
                log("unexpected prompt during window running (#%d): %r" % (prompts, decode(ptext[-200:])))
                if cdb.proc.poll() is None and prompts < 20:
                    cdb.send("g")
            ns = [q for q in TMP.glob("*.rdc") if q.name not in before_rdc]
            if ns:
                cand = max(ns, key=lambda x: x.stat().st_mtime)
                try:
                    s1 = cand.stat().st_size
                    time.sleep(0.5)
                    if cand.exists() and cand.stat().st_size == s1 and s1 > 0:
                        new_rdc = cand
                        break
                except Exception:
                    pass
            time.sleep(0.05)
        mon.close()
        if f12_down:
            user32.keybd_event(0x7B, 0, 2, 0)
            f12_down = False
            log("F12 up (end of monitor)")
        log("new rdc:", new_rdc, "start_detect_ms:", start_detect_ms)
        events = {"f12_sent_wall_ms": f12_sent_ms,
                  "start_capture_detect_wall_ms": start_detect_ms,
                  "rdc_detect_wall_ms": round(time.time() * 1000),
                  "rdc": str(new_rdc) if new_rdc else None,
                  "applog": str(applog) if applog else None}
        (CAP / "capture_events.json").write_text(json.dumps(events, indent=2), encoding="utf-8")
        if applog and applog.exists():
            shutil.copy2(applog, CAP / "RenderDoc_app.log")
        if new_rdc:
            dst = CAP / "same_run.rdc"
            shutil.copy2(new_rdc, dst)
            log("copied rdc ->", dst, dst.stat().st_size, sha_file(dst))
        else:
            log("NO NEW RDC")
        return 0 if new_rdc else 1
    finally:
        if f12_down:
            try:
                user32.keybd_event(0x7B, 0, 2, 0)
            except Exception:
                pass
        # detach / quit cdb as gracefully as possible
        try:
            if cdb is not None and cdb.proc.poll() is None:
                try:
                    if k32.DebugBreakProcess(ctypes.c_void_p(hp)):
                        cdb.wait_prompt(8.0)
                    cdb.send("bc *")
                    cdb.wait_prompt(3.0)
                    cdb.send("qd")
                except Exception as e:
                    log("cdb detach:", repr(e))
                try:
                    cdb.proc.wait(timeout=5)
                except Exception:
                    try:
                        cdb.proc.kill()
                    except Exception:
                        pass
                log("cdb rc", cdb.proc.poll())
        except Exception:
            traceback.print_exc()
        try:
            if ar is not None and ar.poll() is None:
                ar.kill()
        except Exception:
            pass
        try:
            if auto_log is not None:
                auto_log.close()
        except Exception:
            pass
        try:
            if pid:
                q = psutil.Process(pid)
                q.terminate()
        except Exception:
            pass
        try:
            if p.poll() is None:
                p.terminate()
        except Exception:
            pass
        for handle in (h, hp):
            try:
                if handle:
                    k32.CloseHandle(handle)
            except Exception:
                pass
        try:
            p.wait(timeout=3)
        except Exception:
            pass
        try:
            launch_log.close()
        except Exception:
            pass
        log("cleanup done")


if __name__ == "__main__":
    try:
        rc = main()
    except Exception:
        traceback.print_exc()
        log("FAILED:", traceback.format_exc()[-800:])
        rc = 1
    log("EXIT", rc)
    _log_handle().close()
    os._exit(rc)
