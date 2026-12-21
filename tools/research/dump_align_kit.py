#!/usr/bin/env python3
"""Canonical sparse-dump alignment toolkit for NFS4 function alignment rounds.

Round 609+: import this module instead of copying dumpread.py / emu.py boilerplate
into every batch directory.

    import sys
    from pathlib import Path
    sys.path.insert(0, str(Path(__file__).resolve().parents[4] / "tools" / "research"))
    import dump_align_kit as kit

    d = kit.load()["pairfinal"]                 # Dump object (ranges-mapped, read-only)
    assert d.u32(0x00729284) == 1
    pin = kit.code_pin(0x004B8DE0, 465)          # {"same": bool, "sha256": [...], "fnv64": [...]}
    rows = [kit.row("sub_4B8DE0", "0x004B8DE0", "semantics ...",
                    "crates/.../retail_dump_align609_by.rs::fn; tests::...",
                    "verified: 7/7 dump ... 0x00729284=1 ...", "verified")]
    kit.write_ledger(out_dir, rows)              # validates + writes ledger_rows.json

Policy reminders enforced by kit.validate_rows():
  * a `verified` row's evidence must contain a memory-dump source token
    (dump|gstate|pairfinal|journal|golden|state.json|oracle|inputlive|snapshot|内存),
    at least one digit, and none of MAE / SSIM / 参考图 / 截图 / drift / pixel.
  * `partial` rows may say less but still should cite the dump value that was seen.
"""
from __future__ import annotations

import hashlib
import json
import mmap
import re
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RDC = ROOT / "build" / "rdc"
DUMPS = {
    "pairfinal": RDC / "pairfinal.full.bin",
    "gstatecheck": RDC / "gstatecheck.full.bin",
    "gstatecheck2": RDC / "gstatecheck2.full.bin",
    "inputlive": RDC / "inputlive.full.bin",
    "inputlive2": RDC / "inputlive2.full.bin",
    "dialog": ROOT / "build/recon/agent_round594/capture_A/attempt6/dialog_snapshot.full.bin",
    "pause": ROOT / "build/recon/agent_595/capture_C/pause_snapshot.full.bin",
}
# The pause path above is wrong on purpose-safe fallback: fix to the real location.
DUMPS["pause"] = ROOT / "build/recon/agent_round595/capture_C/pause_snapshot.full.bin"
NAMES = list(DUMPS)

DUMP_RE = re.compile(r"dump|gstate|pairfinal|journal|golden|state\.json|oracle|inputlive|snapshot|内存", re.I)
BANNED = ("MAE", "SSIM", "参考图", "截图", "drift", "pixel")
ROW_KEYS = ("name", "ea", "semantic", "rust_impl", "evidence", "status")
STATUSES = ("verified", "partial", "analysis_only")


def sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def fnv64(data: bytes) -> int:
    h = 0xCBF29CE484222325
    for b in data:
        h ^= b
        h = (h * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
    return h


class Dump:
    """Read-only view of one sparse full-process dump.

    Addresses are virtual addresses; the sidecar `*.full.bin.ranges.json`
    maps them to file offsets.  Never index the sparse file by VA directly.
    """

    def __init__(self, name: str, path: Path | None = None):
        self.name = name
        self.path = Path(path) if path else DUMPS[name]
        self.f = open(self.path, "rb")
        self.mm = mmap.mmap(self.f.fileno(), 0, access=mmap.ACCESS_READ)
        self.ranges = json.loads(Path(str(self.path) + ".ranges.json").read_text())

    # -- mapping ---------------------------------------------------------
    def off(self, va: int, n: int = 1) -> int:
        for r in self.ranges:
            if r["start"] <= va and va + n <= r["end"]:
                return r["offset"] + (va - r["start"])
        raise KeyError("%#x+%d unmapped in %s" % (va, n, self.name))

    def mapped(self, va: int, n: int = 1) -> bool:
        try:
            self.off(va, n)
            return True
        except KeyError:
            return False

    def read(self, va: int, n: int) -> bytes:
        out = bytearray()
        cur, left = va, n
        while left:
            r = None
            for x in self.ranges:
                if x["start"] <= cur < x["end"]:
                    r = x
                    break
            if r is None:
                raise KeyError("%#x+%d unmapped in %s" % (cur, left, self.name))
            take = min(left, r["end"] - cur)
            o = r["offset"] + (cur - r["start"])
            out += self.mm[o:o + take]
            cur += take
            left -= take
        return bytes(out)

    # -- scalar helpers ----------------------------------------------------
    def u8(self, va): return self.read(va, 1)[0]
    def u16(self, va): return struct.unpack("<H", self.read(va, 2))[0]
    def i16(self, va): return struct.unpack("<h", self.read(va, 2))[0]
    def u32(self, va): return struct.unpack("<I", self.read(va, 4))[0]
    def i32(self, va): return struct.unpack("<i", self.read(va, 4))[0]
    def f32(self, va): return struct.unpack("<f", self.read(va, 4))[0]
    def f64(self, va): return struct.unpack("<d", self.read(va, 8))[0]
    def dwords(self, va, n): return list(struct.unpack("<%dI" % n, self.read(va, 4 * n)))
    def i32s(self, va, n): return list(struct.unpack("<%di" % n, self.read(va, 4 * n)))
    def cstr(self, va, limit=128): return self.read(va, limit).split(b"\0", 1)[0]
    def close(self): self.mm.close(); self.f.close()


_CACHE: dict[str, Dump] = {}


def load() -> dict[str, Dump]:
    """Load all seven dumps (cached)."""
    for n in NAMES:
        if n not in _CACHE:
            _CACHE[n] = Dump(n)
    return _CACHE


def code_pin(ea: int, size: int) -> dict:
    """Hash the `size` bytes at `ea` in each dump.

    Returns {"same": bool, "sha256": [...7], "fnv64": [...7], "names": [...]}.
    """
    ds = load()
    shas, fnvs = [], []
    for n in NAMES:
        b = ds[n].read(ea, size)
        shas.append(sha256(b))
        fnvs.append(fnv64(b))
    return {"same": len(set(shas)) == 1, "sha256": shas, "fnv64": fnvs, "names": NAMES}


def row(name, ea, semantic, rust_impl, evidence, status="verified"):
    """Build one ledger row dict (schema checked by validate_rows)."""
    if isinstance(ea, int):
        ea = "0x%08X" % ea
    return {"name": name, "ea": ea, "semantic": semantic,
            "rust_impl": rust_impl, "evidence": evidence, "status": status}


def validate_rows(rows):
    """Return a list of problem strings (empty = ok)."""
    probs = []
    for i, r in enumerate(rows):
        if tuple(r.keys()) != ROW_KEYS:
            probs.append(f"row {i}: keys {list(r.keys())} != {list(ROW_KEYS)}")
            continue
        if r["status"] not in STATUSES:
            probs.append(f"row {i}: bad status {r['status']}")
        ev = r["evidence"]
        if r["status"] == "verified":
            if not DUMP_RE.search(ev):
                probs.append(f"row {i} ({r['name']}): verified evidence lacks dump token")
            if not re.search(r"\d", ev):
                probs.append(f"row {i} ({r['name']}): verified evidence lacks digits")
        for bad in BANNED:
            if bad.lower() in ev.lower():
                probs.append(f"row {i} ({r['name']}): banned token {bad!r} in evidence")
    return probs


def write_ledger(out_dir, rows, fname="ledger_rows.json"):
    """Validate + write ledger rows as UTF-8 JSON under `out_dir`."""
    probs = validate_rows(rows)
    if probs:
        raise ValueError("ledger rows invalid:\n" + "\n".join(probs))
    out = Path(out_dir) / fname
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(rows, ensure_ascii=False, indent=1), encoding="utf-8")
    return out


def main():
    # tiny self-check
    ds = load()
    p = ds["pairfinal"]
    print("dumps:", ", ".join(f"{n}={len(ds[n].ranges)}r" for n in NAMES))
    print("pairfinal 0x729284 =", p.u32(0x00729284))
    print("pin 0x4B8DE0:", code_pin(0x4B8DE0, 465)["same"])
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
