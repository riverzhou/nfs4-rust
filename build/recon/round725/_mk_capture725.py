# -*- coding: utf-8 -*-
"""Generate s4_windbg_cap725_capture.py from the R724 capture script (text transforms)."""
from pathlib import Path

s = Path("build/recon/round724/s4_windbg_cap724_capture.py").read_text(encoding="utf-8")

s = s.replace(
    '"""Round 724: ONE controlled retail launch + cdbX64 breakpoint exact-frame capture.',
    '"""Round 725: ONE controlled retail launch (60 fps FIFO copy) + cdbX64 exact-frame capture.\n\n'
    "Changes vs R724:\n"
    "  * fresh copy target/tmp/retail725windbg has vulkan.ini UncappedFPS=0 (60 fps), AA=8.\n"
    "  * TARGET tick is a CLI argument (451 for A, 640 for B; one launch each).\n"
    "  * menu gate: strict launcher predicate also required dialog_726C20==0 and title is None.\n"
    "    With the CURRENT E NFS4 SAVEDATA that is never true (dialog_726C20==1 from the\n"
    "    first menu sample) -> relaxed main-menu predicate (everything except dialog/title).\n"
    "  * no per-tick state window anymore: only flush window wf_<n>_primary.bin is written.\n"
    "    Tick state = one conditional bp hit at 0x51BD7A with dwo(0x853B5C)==0nTARGET.\n",
)

old_hdr = 'OUT = ROOT / "build/recon/round724"\nGAME = ROOT / "target/tmp/retail724windbg"\nEXE = GAME / "nfs4.exe"\nRD = ROOT / "build/tools/RenderDoc_1.47_64"\nRDCMD = RD / "renderdoccmd.exe"\nCAP = OUT / "capture"\nWB = OUT / "windbg"\nWIN = WB / "win"\nSYMDIR = WB / "empty_syms"\n'
new_hdr = '''OUT = ROOT / "build/recon/round725"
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
'''
assert old_hdr in s
s = s.replace(old_hdr, new_hdr)

old_consts = "ARM_TICK = 380\nTARGET_TICK = 451\nWIN_TICK_LO = 452\nWIN_TICK_HI = 620\nN_FLUSH = 260\n"
assert old_consts in s
s = s.replace(old_consts, "N_FLUSH = 420\n")

old_log = 'LOG = open(OUT / "capture_controller.log", "w", encoding="utf-8", buffering=1)'
assert old_log in s
s = s.replace(old_log, 'LOG = open(RUN_DIR / "capture_controller.log", "w", encoding="utf-8", buffering=1)')

old_gen = '''    (WB / "tick451_state.cdb").write_text(state_cdb_text("bpt451", "STATE", "BPT451"), encoding="ascii")
    # state window (ticks 452..WIN_TICK_HI)
    dispatch = []
    for t in range(WIN_TICK_LO, WIN_TICK_HI + 1):
        (WB / ("state_%d.cdb" % t)).write_text(state_cdb_text("s%d" % t, "W"), encoding="ascii")
        dispatch.append('.if (dwo(0x853b5c) == 0n%d) { $$>a<state_%d.cdb; gc }' % (t, t))
    dispatch.append("gc")
    (WB / "window_state_dispatch.cdb").write_text("\\n".join(dispatch) + "\\n", encoding="ascii")
'''
new_gen = '''    (WB / "tick_state.cdb").write_text(
        state_cdb_text("bpt%d" % TARGET_TICK, "STATE", "BPT%d" % TARGET_TICK), encoding="ascii")
'''
assert old_gen in s
s = s.replace(old_gen, new_gen)

old_gate = '''        gate = mrl.wait_for_main_menu(pid, timeout_s=120.0, stable_s=0.25, poll_s=0.04,
                                      log_path=CAP / "main_menu_wait.jsonl")
        if gate is None:
            raise SystemExit("main menu ready predicate not observed")
        log("MENU_READY after %.2fs tick=%s" % (time.time() - tp, gate.get("tick_853B5C")))
        (CAP / "menu_ready_gate.json").write_text(json.dumps({
            "predicate": "menu_ready_launcher.main_menu_ready", "state": gate}, indent=1), encoding="utf-8")
'''
new_gate = '''        gate = wait_for_menu_relaxed(pid, CAP / "main_menu_wait.jsonl", timeout_s=200.0,
                                     stable_s=0.25, poll_s=0.03)
        if gate is None:
            raise SystemExit("relaxed main menu predicate not observed")
        log("MENU_READY(relaxed) after %.2fs tick=%s dialog=%s slot=%s" % (
            time.time() - tp, gate.get("tick_853B5C"), gate.get("dialog_726C20"), gate.get("slot_8ADC00")))
        (CAP / "menu_ready_gate.json").write_text(json.dumps({
            "predicate": "relaxed: loading==0 & tick==0 & menu!=0 & input_map==0 & slot 0..9 & anim>0 & anim9>0 & canvas==8 (NO dialog/title)",
            "strict_predicate": "menu_ready_launcher.main_menu_ready",
            "state": gate}, indent=1), encoding="utf-8")
'''
assert old_gate in s
s = s.replace(old_gate, new_gate)

anchor = "# ---------------------------------------------------------------- main\n"
func = '''# ---------------------------------------------------------------- relaxed menu gate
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
            f.write(json.dumps(st) + "\\n")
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


'''
assert anchor in s
s = s.replace(anchor, func + anchor)

old_cmd = '''        cmd = ('bp 0x51bd7a ".if (dwo(0x853b5c) == 0n%d) { $$>a<tick451_state.cdb; .echo BPT451_STOPPED } '
               '.else { gc }"' % TARGET_TICK)'''
new_cmd = '''        cmd = ('bp 0x51bd7a ".if (dwo(0x853b5c) == 0n%d) { $$>a<tick_state.cdb; .echo BPT%d_STOPPED } '
               '.else { gc }"' % (TARGET_TICK, TARGET_TICK))'''
assert old_cmd in s
s = s.replace(old_cmd, new_cmd)

s = s.replace('assert (WB / "tick451_state.cdb").exists(), "tick451_state.cdb missing before arm"',
              'assert (WB / "tick_state.cdb").exists(), "tick_state.cdb missing before arm"')
old_loggen = 'log("generated cdb files: tick451_state.cdb + window dispatch (%d states, %d flushes)" %\n            (WIN_TICK_HI - WIN_TICK_LO + 1, N_FLUSH))'
assert old_loggen in s
s = s.replace(old_loggen, 'log("generated cdb files: tick_state.cdb + flush dispatch (%d flushes)" % N_FLUSH)')

s = s.replace('ev, text = cdb.wait_marker_or_prompt(b"===BPT451_STATE_DONE===", max(1.0, deadline - time.time()))',
              'ev, text = cdb.wait_marker_or_prompt(("===BPT%d_STATE_DONE===" % TARGET_TICK).encode(), max(1.0, deadline - time.time()))')
s = s.replace('log("BPT451 STATE SAVED; text tail=%r" % decode(text[-260:]))',
              'log("BPT%d STATE SAVED; text tail=%r" % (TARGET_TICK, decode(text[-260:])))')
s = s.replace('log("prompt while waiting for 451 (tick=%s); tail=%r" % (tr, decode(text[-300:])))',
              'log("prompt while waiting for %d (tick=%s); tail=%r" % (TARGET_TICK, tr, decode(text[-300:])))')
s = s.replace('log("tick==451 at prompt: running tick451_state.cdb manually at prompt")\n                cdb.send("$$>a<tick451_state.cdb")\n                ev2, text2 = cdb.wait_marker_or_prompt(b"===BPT451_STATE_DONE===", 20)',
              'log("tick==%d at prompt: running tick_state.cdb manually at prompt" % TARGET_TICK)\n                cdb.send("$$>a<tick_state.cdb")\n                ev2, text2 = cdb.wait_marker_or_prompt(("===BPT%d_STATE_DONE===" % TARGET_TICK).encode(), 20)')
s = s.replace('log("tick advanced past 451 before state dump (tick=%s)" % tr)',
              'log("tick advanced past %d before state dump (tick=%s)" % (TARGET_TICK, tr))')
s = s.replace('raise RuntimeError("did not capture tick451 state")',
              'raise RuntimeError("did not capture tick%d state" % TARGET_TICK)')

old_verify = '''        gpath = WIN / "bpt451_globals_853A80.bin"
        ppath = WIN / "bpt451_cloud_params_7C8580.bin"
        gb = gpath.read_bytes() if gpath.exists() else b""
        pb = ppath.read_bytes() if ppath.exists() else b""
        tick_file = struct.unpack_from("<I", gb, 0xDC)[0] if len(gb) == 0x100 else None
        scroll_v = struct.unpack_from("<I", pb, 0x28)[0] if len(pb) == 0x60 else None
        log("bpt451: tick_file=%s scroll_v_bits=%s (expect tick=%d 0x3F2D2F48)" %
            (tick_file, hex(scroll_v) if scroll_v is not None else None, TARGET_TICK))
        state_ok = (tick_file == TARGET_TICK and scroll_v == 0x3F2D2F48)
'''
new_verify = '''        sp = "bpt%d" % TARGET_TICK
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
'''
assert old_verify in s
s = s.replace(old_verify, new_verify)

old_bp = '''        r = cdb.cmd("bc *")
        log("bc * ->", decode(r).strip()[-120:])
        r = cdb.cmd('bp 0x51bd7a "$$>a<window_state_dispatch.cdb"')
        log("window state bp:", decode(r).strip()[-200:])
        r = cdb.cmd('bp 0x%X "$$>a<window_flush_dispatch.cdb"' % (vk_base + VULKANA_FLUSH_RVA))'''
new_bp = '''        r = cdb.cmd("bc *")
        log("bc * ->", decode(r).strip()[-120:])
        r = cdb.cmd('bp 0x%X "$$>a<window_flush_dispatch.cdb"' % (vk_base + VULKANA_FLUSH_RVA))'''
assert old_bp in s
s = s.replace(old_bp, new_bp)

out = Path("build/recon/round725/s4_windbg_cap725_capture.py")
out.write_text(s, encoding="utf-8")
print("written", len(s), "chars ->", out)
