#!/usr/bin/env python3
"""Round 666: capture the *caller* of the road-marking THRASH draws.

The retail marking vertices come from a generator that could not be located
statically (see build/recon/round665/s4_markgen_REPORT.md).  This tool hooks
the vuklana.dll THRASH export entry points with Frida, tracks the game's
SELECT_TEXTURE ("state1") value per thread, and records the x86 return
address (MSVC ``_ReturnAddress()``, i.e. ``[esp]`` at the export entry)
whenever a polygon draw is issued with state1 == 4098 (slot1 edge) or 4104
(slot7 centre); 4108 (slot11 shadow) and 4289 (ZR01) can be added.

This module only *prepares* the hook.  It is usable in two ways:

* ``--pid <pid>``     attach to an already-running retail nfs4.exe (never
                      sends keys and never kills the process);
* ``--launch``        start a clean game copy, wait for the main menu with
                      ``menu_ready_launcher.wait_for_main_menu`` and then run
                      the historical keyboard script ``auto_race.py`` unchanged
                      (the only permitted way to enter the race).

Round 666 did not launch the game; only the offline path (``--dry-run``,
syntax checks, analyzer self-test) was executed.

Examples (next round)::

    python tools/memory_recon/capture_markcaller.py --launch \
        --game target/tmp/retail665clean \
        --out build/recon/round667/markcaller \
        --states 4098,4104,4108,4289 --tick-start 440 --tick-end 460

    python tools/memory_recon/capture_markcaller.py --pid 1234 \
        --out build/recon/round667/markcaller_pid

    python tools/memory_recon/analyze_markcaller.py \
        build/recon/round667/markcaller/markcaller_raw.json --write-md \
        build/recon/round667/markcaller/markcaller_callers.md
"""

from __future__ import annotations

import argparse
import importlib.util
import json
import os
import shutil
import subprocess
import sys
import time
import traceback
from pathlib import Path

HERE = Path(__file__).resolve().parent


def _find_root() -> Path:
    """Locate the checkout root from tools/memory_recon or a build/recon copy."""
    for cand in [HERE] + list(HERE.parents):
        if (cand / "tools/memory_recon/menu_ready_launcher.py").exists() and (cand / "crates").is_dir():
            return cand
    return HERE.parents[1]


ROOT = _find_root()
PROBE_JS = HERE / "markcaller_probe.js"
if not PROBE_JS.exists():
    PROBE_JS = ROOT / "tools/memory_recon/markcaller_probe.js"
TICK_ADDR = 0x853B5C
START_TICK_ADDR = 0x853B64

# state1 = SELECT_TEXTURE handle (journal key 1) at the draw call.
# 0x1000 | (slot + 1): slot1=4098, slot7=4104, slot11=4108, ZR01=4289.
DEFAULT_STATES = [4098, 4104, 4108, 4289]

# Export names that capture_markcaller.py documents in the report.  The JS
# resolves them by name at runtime, so both the current Rust driver and the
# retail 632 KB backup work even though their RVAs differ.
EXPORT_NAMES = [
    "_THRASH_setstate@8",
    "_THRASH_settexture@4",
    "_THRASH_drawquad@16",
    "_THRASH_drawquadmesh@12",
    "_THRASH_drawtri@12",
    "_THRASH_drawtrifan@8",
    "_THRASH_drawtrifan@12",
    "_THRASH_drawtrimesh@12",
    "_THRASH_drawtristrip@8",
]

# Round 668: fixed nfs4.exe RVAs hooked *in addition* to the vulkana exports.
# The expected byte prefixes are the function prologues checked again by the
# JS probe before installing each Interceptor (cheap protection against a
# different nfs4.exe build).
NFS4_HOOK_SPECS = [
    {"label": "46C970", "rva": 0x6C970, "bytes": "525589e5",
     "what": "sub_46C970(a1@eax, listHead@[esp+4], count@[esp+8]) -> sub_46C900"},
    {"label": "510C90", "rva": 0x110C90, "bytes": "5156575589e5",
     "what": "sub_510C90(a1@eax, pair@edx) -> *pair=listHead, pair[1]=count"},
    {"label": "510CD0", "rva": 0x110CD0, "bytes": "535156575589e5",
     "what": "sub_510CD0(a1@eax, pair@edx, float@[esp+4])"},
    {"label": "4CA690", "rva": 0xCA690, "bytes": "5256575589e5",
     "what": "sub_4CA690(a1@eax): 510C00/510C90/510B00 helper (4 call sites in 4CD4A0)"},
    {"label": "510B60", "rva": 0x110B60, "bytes": "5351565589e5",
     "what": "sub_510B60(out@eax, size@edx) bump allocator"},
]


def _import_menu_ready_launcher():
    candidates = [HERE / "menu_ready_launcher.py",
                  ROOT / "tools/memory_recon/menu_ready_launcher.py"]
    path = next((p for p in candidates if p.exists()), None)
    if path is None:
        raise FileNotFoundError("menu_ready_launcher.py not found next to the capture tool or under tools/memory_recon")
    spec = importlib.util.spec_from_file_location("menu_ready_launcher", str(path))
    mod = importlib.util.module_from_spec(spec)
    assert spec.loader is not None
    spec.loader.exec_module(mod)
    return mod


def sha256_file(path: Path) -> str | None:
    try:
        h = __import__("hashlib").sha256()
        with open(path, "rb") as f:
            for chunk in iter(lambda: f.read(1 << 20), b""):
                h.update(chunk)
        return h.hexdigest()
    except OSError:
        return None


def parse_states(text: str) -> list[int]:
    out = []
    for part in text.replace(";", ",").replace(" ", ",").split(","):
        part = part.strip()
        if not part:
            continue
        out.append(int(part, 0))
    if not out:
        raise argparse.ArgumentTypeError("empty --states")
    return out


def default_game() -> Path:
    p = ROOT / "target/tmp/retail665clean"
    return p


def list_game_processes() -> list[dict]:
    try:
        import psutil
    except Exception:
        return []
    out = []
    for p in psutil.process_iter(["pid", "name", "exe"]):
        try:
            info = p.info
            if (info.get("name") or "").lower() == "nfs4.exe":
                out.append({"pid": info["pid"], "name": info["name"],
                            "exe": info.get("exe") or ""})
        except Exception:
            continue
    return out


def export_table(dll_path: Path) -> dict[str, int]:
    """Export name -> RVA.  Read-only; used by --dry-run and metadata."""
    import pefile

    pe = pefile.PE(str(dll_path))
    out = {}
    for sym in pe.DIRECTORY_ENTRY_EXPORT.symbols:
        name = (sym.name or b"").decode("ascii", "ignore")
        if name:
            out[name] = sym.address
    return out


def build_plan(args) -> dict:
    game = Path(args.game).resolve() if args.game else None
    exe = game / "nfs4.exe" if game else None
    vulk = game / "drivers/vulkan/vulkana.dll" if game else None
    plan: dict = {
        "tool": "capture_markcaller.py",
        "js": str(PROBE_JS),
        "js_sha256": sha256_file(PROBE_JS),
        "states": args.states,
        "tick_window": [args.tick_start, args.tick_end],
        "game": str(game) if game else None,
        "exe": str(exe) if exe else None,
        "exe_exists": bool(exe and exe.exists()),
        "nfs4_sha256": sha256_file(exe) if exe and exe.exists() else None,
        "vulkana": str(vulk) if vulk else None,
        "vulkana_sha256": sha256_file(vulk) if vulk and vulk.exists() else None,
        "exports": {},
        "missing_exports": [],
        "running_nfs4": list_game_processes(),
        "nfs4_hooks": [],
    }
    if vulk and vulk.exists():
        try:
            tab = export_table(vulk)
        except Exception as e:  # noqa: BLE001
            plan["export_error"] = str(e)
            tab = {}
        plan["exports"] = {n: {"rva": f"0x{tab[n]:x}", "va": f"0x{0x10000000 + tab[n]:x}"}
                           for n in EXPORT_NAMES if n in tab}
        plan["missing_exports"] = [n for n in EXPORT_NAMES if n not in tab]
    if exe and exe.exists():
        try:
            import pefile

            pe = pefile.PE(str(exe))
            for spec in NFS4_HOOK_SPECS:
                data = pe.get_data(spec["rva"], len(spec["bytes"]) // 2)
                plan["nfs4_hooks"].append({
                    "label": spec["label"], "rva": f"0x{spec['rva']:x}",
                    "va": f"0x{0x400000 + spec['rva']:x}",
                    "expected_bytes": spec["bytes"],
                    "file_bytes": data.hex(),
                    "matches": data.hex() == spec["bytes"],
                    "what": spec["what"],
                })
        except Exception as e:  # noqa: BLE001
            plan["nfs4_hooks_error"] = str(e)
    return plan


class ProbeSession:
    """Frida session wrapper.  Keeps the last stats available on errors."""

    def __init__(self, pid: int, out_dir: Path):
        self.pid = pid
        self.out_dir = out_dir
        self.session = None
        self.script = None
        self.messages: list[dict] = []
        self.last_stats: dict | None = None
        self.info: dict | None = None

    def _on_message(self, message, data):
        # data is only present for binary sends; this probe sends none.
        try:
            self.messages.append(message)
        except Exception:
            pass
        mtype = message.get("type") if isinstance(message, dict) else None
        if mtype == "error":
            print("FRIDA_SCRIPT_ERROR", json.dumps(message)[:1500], flush=True)
        elif mtype == "send":
            payload = message.get("payload") or {}
            if isinstance(payload, dict) and payload.get("type") == "markcaller_hooks":
                print("FRIDA_HOOKS", json.dumps(payload.get("payload", {}))[:1500], flush=True)

    def attach(self):
        import frida

        js = PROBE_JS.read_text(encoding="utf-8")
        self.session = frida.attach(self.pid)
        self.script = self.session.create_script(js)
        self.script.on("message", self._on_message)
        self.script.load()
        return self.script

    def configure(self, opts: dict):
        return self.script.exports_sync.configure(opts)

    def setup(self):
        self.info = self.script.exports_sync.setup()
        return self.info

    def stats(self):
        try:
            self.last_stats = self.script.exports_sync.stats()
        except Exception:
            pass
        return self.last_stats

    def tick(self):
        try:
            return self.script.exports_sync.tick()
        except Exception:
            return None

    def close(self):
        try:
            if self.session is not None:
                self.session.detach()
        except Exception:
            pass
        self.session = None
        self.script = None


def write_json(path: Path, obj) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    # vars(args) contains pathlib.Path values (--game/--out); str() keeps the
    # run metadata serializable instead of crashing at the very end of a run.
    path.write_text(json.dumps(obj, indent=1, ensure_ascii=False, default=str),
                    encoding="utf-8")


def summarize_stats(stats: dict) -> str:
    """Short human-readable summary printed after a live run."""
    lines = []
    lines.append("totalDrawCalls=%s totalHits=%s errors=%s" % (
        stats.get("totalDrawCalls"), stats.get("totalHits"), stats.get("errorCount")))
    hist = stats.get("stateHist") or {}
    top = sorted(hist.items(), key=lambda kv: -kv[1])[:16]
    lines.append("stateHist top: " + ", ".join("%s=%s" % kv for kv in top))
    nfs4base = None
    try:
        nfs4base = int((stats.get("modules") or {}).get("nfs4", {}).get("base", "0"), 16)
    except Exception:
        pass
    rows = []
    for key, n in (stats.get("counts") or {}).items():
        try:
            kind, ret_s, s1 = key.split("|")
            ret = int(ret_s, 16)
        except Exception:
            continue
        rva = ret - nfs4base if nfs4base else None
        rows.append((n, s1, kind, ret_s, rva))
    rows.sort(reverse=True)
    for n, s1, kind, ret_s, rva in rows[:40]:
        lines.append("HIT n=%d state1=%s kind=%s ret=%s rva=%s" % (
            n, s1, kind, ret_s, ("0x%x" % rva) if rva is not None else "?"))
    if not rows:
        lines.append("NO_TARGET_HITS: state1 never matched the requested targets at a hooked draw")
    # Round 668: flush-origin and allocator attribution summary.
    flush = stats.get("flush") or {}
    origins = flush.get("origins") or {}
    if origins:
        lines.append("FLUSH entries=%s origins=%d samples=%d maxDepth=%s stackErrors=%s" % (
            flush.get("entries"), len(origins), len(flush.get("originSamples") or []),
            flush.get("maxDepth"), flush.get("stackErrors")))
        for k, v in sorted(origins.items(), key=lambda kv: -kv[1])[:16]:
            lines.append("  ORIGIN n=%s %s" % (v, k))
    hit_chain = flush.get("hitByChainState") or {}
    if hit_chain:
        lines.append("HIT_BY_CHAIN_STATE groups=%d" % len(hit_chain))
        for k, v in sorted(hit_chain.items(), key=lambda kv: -kv[1])[:20]:
            lines.append("  CHAIN n=%s %s" % (v, k))
    alloc = stats.get("alloc") or {}
    if alloc.get("calls"):
        lines.append("ALLOC calls=%s ok=%s ptrCount=%s nodeLookups=%s nodeMiss=%s nodeStale=%s nodeReadErrors=%s" % (
            alloc.get("calls"), alloc.get("ok"), alloc.get("ptrCount"), alloc.get("nodeLookups"),
            alloc.get("nodeMiss"), alloc.get("nodeStale"), alloc.get("nodeReadErrors")))
        for k, v in sorted((alloc.get("byCaller") or {}).items(), key=lambda kv: -kv[1])[:16]:
            lines.append("  ALLOC_CALLER n=%s rva=%s" % (v, k))
        for k, v in sorted((alloc.get("nodeHits") or {}).items(), key=lambda kv: -kv[1])[:20]:
            lines.append("  NODE_ALLOC n=%s rva|state1|kind=%s" % (v, k))
    return "\n".join(lines)


def _wait_for_tick_ge(handle, target: int, timeout_s: float, mrl, label: str):
    t0 = time.time()
    last = None
    while time.time() - t0 < timeout_s:
        tick = mrl.read_u32(handle, TICK_ADDR)
        if tick != last and tick is not None:
            last = tick
            print("TICK", label, tick, "t=%.3f" % (time.time() - t0), flush=True)
        if tick is not None and tick >= target:
            return tick
        time.sleep(0.05)
    return None


def _wait_window(handle, session: ProbeSession, window_max: int, timeout_s: float, mrl) -> bool:
    """Wait until sim_tick >= window_max; returns False on timeout."""
    t0 = time.time()
    last = None
    while time.time() - t0 < timeout_s:
        tick = mrl.read_u32(handle, TICK_ADDR)
        if tick != last and tick is not None:
            last = tick
        if tick is not None and tick >= window_max:
            return True
        time.sleep(0.05)
    return False


def _choose_window(tick: int | None, tick_start: int, tick_end: int) -> tuple[int, int]:
    """If we attach late, capture the next window of the same length."""
    span = max(1, tick_end - tick_start)
    if tick is None or tick < 1:
        return tick_start, tick_end
    if tick > tick_end:
        return tick, tick + span
    if tick >= tick_start:
        return tick, tick_end
    return tick_start, tick_end


def _liveness_check(session: ProbeSession, wait_s: float) -> tuple[bool, dict | None]:
    time.sleep(wait_s)
    st = session.stats()
    if st is None:
        return False, None
    ok = (st.get("totalDrawCalls") or 0) > 0
    print("LIVENESS totalDrawCalls=%s totalHits=%s errors=%s ok=%s" % (
        st.get("totalDrawCalls"), st.get("totalHits"), st.get("errorCount"), ok), flush=True)
    return ok, st


def run_attach(args) -> int:
    """Attach to an existing nfs4.exe; never sends keys and never kills it."""
    import psutil

    try:
        proc = psutil.Process(args.pid)
        pname = (proc.name() or "").lower()
        exe_path = proc.exe()
    except Exception as e:  # noqa: BLE001
        print("cannot open pid %s: %s" % (args.pid, e), flush=True)
        return 2
    if pname != "nfs4.exe":
        print("pid %s is %r, not nfs4.exe; refusing" % (args.pid, pname), flush=True)
        return 2

    out_dir = Path(args.out).resolve()
    out_dir.mkdir(parents=True, exist_ok=True)
    meta: dict = {
        "mode": "attach_pid", "pid": args.pid, "exe": exe_path,
        "started_utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
        "states": args.states, "args": vars(args),
        "vulkana_sha256": sha256_file(Path(exe_path).parent / "drivers/vulkan/vulkana.dll"),
        "nfs4_sha256": sha256_file(Path(exe_path)),
    }
    print("ATTACH pid=%s exe=%s" % (args.pid, exe_path), flush=True)
    print("meta", json.dumps(meta), flush=True)

    mrl = _import_menu_ready_launcher()
    handle = mrl.open_process(args.pid)
    if not handle:
        print("OpenProcess failed for pid", args.pid, flush=True)
        return 2
    session = ProbeSession(args.pid, out_dir)
    rc = 2
    t_start = time.time()
    try:
        tick0 = mrl.read_u32(handle, TICK_ADDR)
        win_min, win_max = _choose_window(tick0, args.tick_start, args.tick_end)
        session.attach()
        session.configure({
            "targets": args.states, "perKeyLimit": args.per_key_limit,
            "windowPerKeyLimit": args.window_per_key_limit, "stride": args.stride,
            "sampleLimit": args.sample_limit, "windowMin": win_min, "windowMax": win_max,
        })
        info = session.setup()
        print("SETUP", json.dumps(info), flush=True)
        plan = build_plan(args) | {
            "mode": "attach", "pid": args.pid, "window": [win_min, win_max]}
        plan.update({
            "exe": exe_path,
            "exe_exists": Path(exe_path).exists(),
            "nfs4_sha256": meta.get("nfs4_sha256"),
            "vulkana": str(Path(exe_path).parent / "drivers/vulkan/vulkana.dll"),
            "vulkana_sha256": meta.get("vulkana_sha256"),
        })
        write_json(out_dir / "markcaller_plan.json", plan)
        if not info or not info.get("ok"):
            print("setup failed: no hook installed", flush=True)
            return 1
        # If the game is not in a race yet, wait for tick >= 1 (and keep the
        # original window).  Do not send keys here.
        if tick0 is None or tick0 < 1:
            if _wait_for_tick_ge(handle, 1, args.timeout, mrl, "pidmode") is None:
                print("timed out waiting for race tick >= 1", flush=True)
                return 1
        ok, st = _liveness_check(session, args.liveness_wait)
        if not ok:
            print("liveness failed: no hooked draw seen; stats will still be written", flush=True)
        if not _wait_window(handle, session, win_max, max(args.timeout, 1.0), mrl):
            print("timed out waiting for tick >= %s" % win_max, flush=True)
        stats = session.stats() or {}
        write_json(out_dir / "markcaller_raw.json", stats)
        write_json(out_dir / "markcaller_hooks.json", info)
        meta["finished_utc"] = time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())
        meta["window"] = [win_min, win_max]
        meta["elapsed_s"] = round(time.time() - t_start, 3)
        meta["tick_end_observed"] = session.tick()
        write_json(out_dir / "markcaller_run.json", meta)
        write_json(out_dir / "frida_messages.json", session.messages)
        print(summarize_stats(stats), flush=True)
        rc = 0 if (stats.get("totalHits") or 0) > 0 else 1
    except Exception as e:  # noqa: BLE001
        traceback.print_exc()
        meta["error"] = repr(e)
        try:
            write_json(out_dir / "markcaller_error.json", meta)
        except Exception:
            pass
    finally:
        if session.last_stats is not None:
            try:
                write_json(out_dir / "markcaller_raw.json", session.last_stats)
            except Exception:
                pass
        try:
            write_json(out_dir / "frida_messages.json", session.messages)
        except Exception:
            pass
        session.close()
        mrl.close_process(handle)
    return rc


def run_launch(args) -> int:
    """Launch a clean copy, wait menu-ready, run old auto_race.py, hook late."""
    out_dir = Path(args.out).resolve()
    out_dir.mkdir(parents=True, exist_ok=True)
    game = Path(args.game).resolve()
    exe = game / "nfs4.exe"
    plan = build_plan(args)
    plan["mode"] = "launch"
    write_json(out_dir / "markcaller_plan.json", plan)

    if args.dry_run:
        print("DRY_RUN_PLAN", json.dumps(plan, indent=1), flush=True)
        print("DRY_RUN: no process launched, no key sent; exports resolved by name at runtime", flush=True)
        return 0

    existing = list_game_processes()
    if existing:
        print("REFUSING --launch: an nfs4.exe is already running (shared machine):", existing, flush=True)
        return 3
    if not exe.exists():
        print("missing game exe:", exe, flush=True)
        return 2

    import psutil
    mrl = _import_menu_ready_launcher()
    wait_for_main_menu = mrl.wait_for_main_menu
    start_auto_race = mrl.start_auto_race
    read_u32 = mrl.read_u32
    open_process = mrl.open_process
    close_process = mrl.close_process

    env = os.environ.copy()
    env.pop("NFS4_AUTORACE", None)
    env.pop("NFS4_MEMORY_SNAPSHOT", None)
    # Avoid any RenderDoc environment inherited from a previous capture.
    env.pop("ENABLE_VULKAN_RENDERDOC_CAPTURE", None)
    launch_log = open(out_dir / "retail_launch.log", "wb")
    auto_log = None
    p = None
    pid = None
    handle = None
    ar = None
    session = ProbeSession(-1, out_dir)
    t_start = time.time()
    meta: dict = {
        "mode": "launch", "game": str(game), "exe": str(exe),
        "started_utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
        "states": args.states, "args": vars(args),
        "vulkana_sha256": plan.get("vulkana_sha256"),
        "nfs4_sha256": plan.get("nfs4_sha256"),
    }
    rc = 2
    try:
        print("LAUNCH", str(exe), "cwd", str(game), flush=True)
        p = subprocess.Popen([str(exe)], cwd=str(game), env=env,
                             stdout=launch_log, stderr=subprocess.STDOUT)
        pid = p.pid
        session.pid = pid
        meta["pid"] = pid
        print("PID", pid, flush=True)

        # Wait for the process to finish initialising before touching memory.
        deadline = time.time() + 20
        while time.time() < deadline:
            try:
                if psutil.Process(pid).is_running():
                    break
            except Exception:
                pass
            time.sleep(0.05)
        handle = open_process(pid)
        if not handle:
            raise RuntimeError("OpenProcess failed for launched pid %d" % pid)

        gate_state = wait_for_main_menu(pid, timeout_s=args.menu_timeout, stable_s=0.25,
                                       poll_s=0.04, log_path=out_dir / "main_menu_wait.jsonl")
        if gate_state is None:
            raise RuntimeError("main menu ready predicate not observed before timeout")
        meta["menu_ready_state"] = gate_state
        print("MENU_READY", json.dumps(gate_state, sort_keys=True), flush=True)

        auto_log = open(out_dir / "auto_race_stdout.log", "wb")
        ar = start_auto_race(pid, out_dir / "unused.trigger", stdout=auto_log,
                             menu_settle=0.3, race_load=30.0, snapshot_timeout=0.2)
        meta["auto_race"] = {
            "helper": str(HERE / "auto_race.py"),
            "helper_sha256": sha256_file(HERE / "auto_race.py"),
            "pid": ar.pid,
            "argv": ["auto_race.py", "--pid", str(pid), "--trigger", str(out_dir / "unused.trigger"),
                     "--menu-settle", "0.3", "--race-load", "30", "--snapshot-timeout", "0.2"],
        }
        print("AUTO_RACE_STARTED", ar.pid, flush=True)

        # Historical flow: attach late, after the race starts ticking.
        t_auto = time.time()
        attach_tick = None
        while time.time() - t_auto < args.timeout:
            tick = read_u32(handle, TICK_ADDR)
            if tick is not None and tick >= 1:
                attach_tick = tick
                break
            time.sleep(0.02)
        if attach_tick is None:
            raise RuntimeError("race did not start ticking within %.1fs (auto_race rc=%s)" % (
                args.timeout, ar.poll()))
        meta["attach_tick"] = attach_tick
        print("LATE_ATTACH tick", attach_tick, "t_auto=%.2f" % (time.time() - t_auto), flush=True)

        tick_now = read_u32(handle, TICK_ADDR)
        win_min, win_max = _choose_window(tick_now, args.tick_start, args.tick_end)
        if tick_now is not None and tick_now >= args.tick_start and tick_now <= args.tick_end:
            win_min, win_max = max(args.tick_start, tick_now), args.tick_end
        meta["window"] = [win_min, win_max]
        print("WINDOW", win_min, win_max, "tick_now", tick_now, flush=True)

        session.attach()
        session.configure({
            "targets": args.states, "perKeyLimit": args.per_key_limit,
            "windowPerKeyLimit": args.window_per_key_limit, "stride": args.stride,
            "sampleLimit": args.sample_limit, "windowMin": win_min, "windowMax": win_max,
        })
        info = session.setup()
        meta["hook_info"] = info
        print("SETUP", json.dumps(info), flush=True)
        if not info or not info.get("ok"):
            raise RuntimeError("Frida setup installed no hooks")

        ok, st = _liveness_check(session, args.liveness_wait)
        if not ok:
            raise RuntimeError("liveness failed: no hooked draw call observed after attach")

        if not _wait_window(handle, session, win_max, max(args.timeout, 1.0), mrl):
            print("WARNING: timed out waiting for tick >= %s" % win_max, flush=True)
        time.sleep(0.05)
        stats = session.stats() or {}
        write_json(out_dir / "markcaller_raw.json", stats)
        write_json(out_dir / "markcaller_hooks.json", info)
        write_json(out_dir / "frida_messages.json", session.messages)
        meta["finished_utc"] = time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())
        meta["elapsed_s"] = round(time.time() - t_start, 3)
        meta["tick_end_observed"] = read_u32(handle, TICK_ADDR)
        write_json(out_dir / "markcaller_run.json", meta)
        print(summarize_stats(stats), flush=True)
        rc = 0 if (stats.get("totalHits") or 0) > 0 else 1
    except Exception as e:  # noqa: BLE001
        traceback.print_exc()
        meta["error"] = repr(e)
        try:
            write_json(out_dir / "markcaller_error.json", meta)
        except Exception:
            pass
    finally:
        # Save whatever the probe accumulated even if a later step failed.
        try:
            if session.script is not None:
                st = session.stats()
                if st is not None:
                    write_json(out_dir / "markcaller_raw.json", st)
            write_json(out_dir / "frida_messages.json", session.messages)
        except Exception:
            pass
        session.close()
        # Kill only the retail process spawned by this run and its auto_race
        # helper; never touch any other nfs4.exe.
        try:
            if ar is not None and ar.poll() is None:
                ar.kill()
        except Exception:
            pass
        try:
            if handle:
                close_process(handle)
        except Exception:
            pass
        try:
            if pid is not None:
                q = psutil.Process(pid)
                q.terminate()
                try:
                    q.wait(timeout=5)
                except Exception:
                    q.kill()
        except Exception:
            pass
        try:
            if p is not None:
                p.wait(timeout=3)
        except Exception:
            pass
        for f in (launch_log, auto_log):
            try:
                if f is not None:
                    f.close()
            except Exception:
                pass
        try:
            meta["finished_utc"] = meta.get("finished_utc") or time.strftime(
                "%Y-%m-%dT%H:%M:%SZ", time.gmtime())
            write_json(out_dir / "markcaller_run.json", meta)
        except Exception:
            pass
    return rc


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    g = ap.add_mutually_exclusive_group(required=True)
    g.add_argument("--pid", type=int, help="attach to an existing nfs4.exe (no keys, no kill)")
    g.add_argument("--launch", action="store_true",
                   help="launch a clean copy and auto-enter the race via menu_ready_launcher + auto_race.py")
    ap.add_argument("--game", type=Path, default=default_game(),
                    help="clean game copy for --launch (default: target/tmp/retail665clean)")
    ap.add_argument("--out", type=Path, default=ROOT / "build/recon/round666/markcaller_run",
                    help="output directory")
    ap.add_argument("--states", type=parse_states, default=list(DEFAULT_STATES),
                    help="state1 values to record (default 4098,4104,4108,4289)")
    ap.add_argument("--tick-start", type=int, default=440)
    ap.add_argument("--tick-end", type=int, default=460)
    ap.add_argument("--timeout", type=float, default=180.0)
    ap.add_argument("--menu-timeout", type=float, default=120.0)
    ap.add_argument("--liveness-wait", type=float, default=1.5)
    ap.add_argument("--per-key-limit", type=int, default=2)
    ap.add_argument("--window-per-key-limit", type=int, default=2)
    ap.add_argument("--stride", type=int, default=1024)
    ap.add_argument("--sample-limit", type=int, default=1000)
    ap.add_argument("--dry-run", action="store_true",
                    help="with --launch: resolve exports and print the plan; never starts the game")
    args = ap.parse_args()

    if args.dry_run and not args.launch:
        ap.error("--dry-run is only meaningful with --launch")
    if not PROBE_JS.exists():
        print("missing JS probe:", PROBE_JS, flush=True)
        return 2
    if args.launch:
        return run_launch(args)
    return run_attach(args)


if __name__ == "__main__":
    raise SystemExit(main())
