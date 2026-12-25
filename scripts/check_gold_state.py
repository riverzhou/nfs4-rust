#!/usr/bin/env python3
"""Validate a standard gold_state/tickNNN directory (R732).

Checks (stdlib only):
  * manifest.files: every file exists, bytes and sha256 match;
  * texture index: every FSH exists, sha256/bytes match, FSH is a single
    SHPI/GIMX 0x7D (BGRA8888) entry with the advertised width/height;
  * structural invariants (cloud 169 cells, racers 8, geometry vertex counts,
    draw/vertex references, texture refs resolving to files).
If Pillow is available the FSH pixels are compared with the source PNG
(RGBA -> on-disk B,G,R,A).  If jsonschema + referencing are available the
files are also validated against docs/schema/*.schema.json.

usage: python scripts/check_gold_state.py [gold_state/tick451]
"""
from __future__ import annotations

import argparse
import hashlib
import json
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def sha256_bytes(b: bytes) -> str:
    return hashlib.sha256(b).hexdigest()


class Checker:
    def __init__(self) -> None:
        self.errors: list[str] = []
        self.checks = 0

    def ok(self, cond: bool, msg: str) -> bool:
        self.checks += 1
        if not cond:
            self.errors.append(msg)
        return cond

    def eq(self, got, want, msg: str) -> bool:
        return self.ok(got == want, f"{msg}: got {got!r}, want {want!r}")


def check_fsh(c: Checker, data: bytes, path: str, width: int | None = None,
              height: int | None = None) -> tuple[int, int, bytes] | None:
    if not c.ok(len(data) >= 16 + 8 + 16 and data[:4] == b"SHPI", f"{path}: not SHPI"):
        return None
    size, count = struct.unpack_from("<II", data, 4)
    c.ok(data[12:16] == b"GIMX", f"{path}: missing GIMX")
    c.eq(size, len(data), f"{path}: fileSize")
    c.eq(count, 1, f"{path}: numEntries")
    off = struct.unpack_from("<I", data, 20)[0]
    if not c.ok(off + 16 <= len(data), f"{path}: dir offset {off} out of range"):
        return None
    code, w, h = struct.unpack_from("<Ihh", data, off)
    fmt = code & 0xFF
    c.eq(fmt, 0x7D, f"{path}: pixel format")
    c.eq(code >> 8, 0, f"{path}: attachment delta")
    c.ok(w > 0 and h > 0 and w <= 4096 and h <= 4096, f"{path}: dims {w}x{h}")
    pix = data[off + 16: off + 16 + w * h * 4]
    c.eq(len(pix), w * h * 4, f"{path}: pixel data length")
    if width is not None:
        c.eq(w, width, f"{path}: width")
        c.eq(h, height, f"{path}: height")
    return w, h, pix


def check_pixels(c: Checker, data: bytes, width: int, height: int, png_path: Path,
                 path: str) -> None:
    try:
        from PIL import Image
    except Exception:
        return
    if not png_path.exists():
        # build/ inputs are gitignored; only compare when the local source exists.
        return
    im = Image.open(png_path).convert("RGBA")
    c.eq(im.size, (width, height), f"{path}: PNG dims")
    raw = im.tobytes()
    want = bytearray(len(raw))
    for i in range(0, len(raw), 4):
        want[i] = raw[i + 2]
        want[i + 1] = raw[i + 1]
        want[i + 2] = raw[i]
        want[i + 3] = raw[i + 3]
    c.ok(bytes(want) == data, f"{path}: FSH BGRA pixels != PNG RGBA source")


def check_schema(c: Checker, tick_dir: Path, docs_dir: Path) -> None:
    try:
        from jsonschema import Draft202012Validator
        from referencing import Registry, Resource
        from referencing.jsonschema import DRAFT202012
    except Exception:
        return
    schema_path = docs_dir / "schema" / "gold-state.schema.json"
    if not schema_path.exists():
        return
    schema = json.loads(schema_path.read_text(encoding="utf-8"))
    reg = Registry().with_resource(
        schema["$id"], Resource.from_contents(schema, default_specification=DRAFT202012))
    mapping = {
        "manifest.json": "manifest", "globals.json": "globals", "frame.json": "frame",
        "camera.json": "camera", "racers.json": "racers", "cloud.json": "cloud",
        "hud.json": "hud", "weather.json": "weather", "rng.json": "rng", "view.json": "view",
        "geometry/owncar.json": "geometry", "geometry/rivals.json": "geometry",
        "geometry/mirror.json": "geometry", "textures/index.json": "textures",
    }
    for rel, name in mapping.items():
        p = tick_dir / rel
        if not p.exists():
            continue
        wrapper = json.loads((docs_dir / "schema" / f"{name}.schema.json").read_text(encoding="utf-8"))
        v = Draft202012Validator(wrapper, registry=reg)
        errs = sorted(v.iter_errors(json.loads(p.read_text(encoding="utf-8"))), key=lambda e: list(e.path))
        c.ok(not errs, "{}: {} schema errors, first: {}".format(
            rel, len(errs), errs[0].message if errs else ""))


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("dir", nargs="?", default=str(ROOT / "gold_state" / "tick451"))
    ap.add_argument("--no-schema", action="store_true")
    args = ap.parse_args()
    tick_dir = Path(args.dir)
    c = Checker()
    manifest = json.loads((tick_dir / "manifest.json").read_text(encoding="utf-8"))
    tick = manifest["tick"]

    # manifest file list
    listed = set()
    for f in manifest["files"]:
        p = tick_dir / f["path"]
        listed.add(f["path"])
        if not c.ok(p.exists(), f"manifest: missing {f['path']}"):
            continue
        data = p.read_bytes()
        c.eq(len(data), f["bytes"], f"{f['path']}: bytes")
        c.eq(sha256_bytes(data), f["sha256"], f"{f['path']}: sha256")
    for rel in ["globals.json", "frame.json", "camera.json", "racers.json", "cloud.json",
                "hud.json", "weather.json", "rng.json", "view.json", "geometry/owncar.json",
                "geometry/rivals.json", "geometry/mirror.json", "textures/index.json"]:
        c.ok(rel in listed, f"manifest: {rel} not listed")

    frame = json.loads((tick_dir / "frame.json").read_text(encoding="utf-8"))
    c.eq(frame["tick"], tick, "frame tick")
    if tick < frame["start_tick"]:
        c.eq(frame["countdown_s"], (frame["start_tick"] - tick) / 64.0, "countdown_s")
        c.ok(frame["race_time_s"] is None, "race_time_s must be null before start")
    racers = json.loads((tick_dir / "racers.json").read_text(encoding="utf-8"))
    c.eq(racers["count"], len(racers["racers"]), "racers count")
    for r in racers["racers"]:
        c.eq(len(r["raw_u32"]), 693, f"racer{r['index']} raw_u32 length")
        c.eq(r["raw_bytes"], 0xAD4, f"racer{r['index']} raw_bytes")
    cloud = json.loads((tick_dir / "cloud.json").read_text(encoding="utf-8"))
    c.eq(len(cloud["cells"]), 169, "cloud cells")
    for k in range(169):
        cell = cloud["cells"][k]
        c.eq((cell["col"], cell["row"]), (k // 13, k % 13), f"cloud cell {k} col/row")
    c.eq(cloud["grid_bytes"], 4056, "cloud grid_bytes")
    c.eq(len(cloud["params_raw_u32"]), 24, "cloud params raw length")
    hud = json.loads((tick_dir / "hud.json").read_text(encoding="utf-8"))
    c.eq(len(hud["opponents"]), 8, "hud opponents")
    c.eq(sorted(o["grid_slot"] for o in hud["opponents"]), list(range(8)), "hud opponent slots")

    # geometry
    for name in ["owncar", "rivals", "mirror"]:
        g = json.loads((tick_dir / "geometry" / f"{name}.json").read_text(encoding="utf-8"))
        c.eq(g["tick"], tick, f"{name} tick")
        c.eq(g["draw_count"], len(g["draws"]), f"{name} draw_count")
        c.eq(g["vertex_count"], len(g["vertices"]), f"{name} vertex_count")
        nv_col = 3 if name == "mirror" else 2
        total = sum(d[nv_col] for d in g["draws"])
        c.eq(total, len(g["vertices"]), f"{name} sum(draw vertex_count)")
        c.ok(all(len(v) == 8 and all(isinstance(x, int) and 0 <= x <= 0xFFFFFFFF for x in v)
                 for v in g["vertices"]), f"{name} vertices are [u32;8]")
        if name == "mirror":
            c.eq(len(g.get("indices", [])), g.get("index_count", -1), f"{name} indices length")
            c.eq(sum(d[4] for d in g["draws"]), len(g["indices"]), f"{name} sum(draw index_count)")
            # indices are per-draw local vertex numbers (restart at 0), concatenated
            expected_indices = [i for d in g["draws"] for i in range(d[4])]
            c.eq(g["indices"], expected_indices, f"{name} indices are per-draw 0..ni-1")
            first = 0
            for k, d in enumerate(g["draws"]):
                c.eq(d[2], first, f"{name} draw{k} first_index")
                first += d[4]
        else:
            c.eq(len(g["texture_ids"]), len(g["texture_refs"]), f"{name} texture refs")
        for ref in g.get("texture_refs", []):
            fp = (tick_dir / "geometry" / ref["fsh"]).resolve()
            c.ok(fp.exists(), f"{name} texture ref missing: {ref['fsh']}")

    # textures
    ti = json.loads((tick_dir / "textures" / "index.json").read_text(encoding="utf-8"))
    c.eq(ti["texture_count"], len(ti["textures"]), "textures count")
    pend = sum(1 for t in ti["textures"] if t["status"] != "present")
    c.eq(ti["pending_count"], pend, "textures pending_count")
    for t in ti["textures"]:
        p = tick_dir / "textures" / t["file"]
        if not c.ok(p.exists(), f"texture missing: {t['file']}"):
            continue
        data = p.read_bytes()
        if t["status"] == "present":
            c.eq(len(data), t["bytes"], f"{t['file']}: bytes")
            c.eq(sha256_bytes(data), t["sha256"], f"{t['file']}: sha256")
        r = check_fsh(c, data, t["file"], t["width"], t["height"])
        if r is not None:
            w, h, pix = r
            src = ROOT / t["source_png"]
            if not src.exists():
                # running the worktree's checker from the main checkout cwd
                src = Path.cwd() / t["source_png"]
            check_pixels(c, pix, w, h, src, t["file"])

    if not args.no_schema:
        check_schema(c, tick_dir, ROOT / "docs")

    if c.errors:
        print(f"FAIL: {len(c.errors)} error(s) / {c.checks} checks in {tick_dir}")
        for e in c.errors[:40]:
            print("  -", e)
        return 1
    print(f"OK: {c.checks} checks passed for {tick_dir} (tick {tick}, "
          f"{ti['texture_count']} textures, {ti['pending_count']} pending)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
