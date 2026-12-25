#!/usr/bin/env python3
"""Round 732: RDC-baked R725 geometry -> gold-state geometry JSON + aux bundle.

This is the *geometry* side of the gold-state filesystem.  It exports the
three draw clusters that cannot be reconstructed from the frozen CPU state
dumps (own car / rivals / HUD mirror) and records the RDC provenance that the
numeric payload alone cannot express:

    draw_events[i]     RDC action event id of draw i
    vb_record_base     absolute 40-byte record index (ResourceId::106) of
                       vertices[0]; the absolute VB offset of draw i is
                       vb_record_base + draws[i].first_vertex

The converter only transports numbers.  It renders nothing and consults no
pixel metric.  Every vertex / draw / index word emitted here is checked
against the already-baked `crates/nfs4-engine/src/retail_*_r725_data.rs`
arrays and against the raw R725 RDC ring dumps before the output is written.

Inputs (under --inputs-root, normally the main checkout that also has the
gitignored build/recon artifacts):

    crates/nfs4-engine/src/retail_owncar_r725_data.rs
    crates/nfs4-engine/src/retail_rival_r725_data.rs
    crates/nfs4-engine/src/retail_hud_mirror_r725_data.rs
    crates/nfs4-engine/src/retail_hud_mirror_data.rs
    build/recon/round725/r725_t{tick}_rdc_vb_full.bin
    build/recon/round727/analysis/r727_{tick}_rdc_draws.json
    build/recon/round727/rdc/r725_t{tick}_mirror_draws.json
    build/recon/round727/rdc/r725_t{tick}_mirror_vb.bin
    the RDC-readback texture PNGs (round727/727/728/729 analysis dirs)

Outputs:
    <out-dir>/{owncar,rivals,mirror}.json   nfs4-gold-state.geometry@1
    <bundle-out>                             tickNNN_aux_bundle.json
"""
from __future__ import annotations

import argparse
import hashlib
import json
import re
import struct
from pathlib import Path

VERTEX_FORMAT = (
    "[px,py,z,rhw,color,specular,u,v] as raw u32 (px/py in 3840x2160 pixel space; "
    "z,rhw,u,v are f32 bits)"
)
GEOMETRY_SCHEMA = "nfs4-gold-state.geometry@1"
BUNDLE_SCHEMA = "nfs4-gold-state.aux-bundle@1"

GPO_CLASS = {327: (1, 0), 447: (0, 0), 328: (1, 1), 448: (0, 1)}

# Action-event window of the own-car draw list (the generator's EVENTS list).
# It is not consecutive: the car cluster is submitted between other passes.
OWN_CAR_WINDOW = {"451": (1072, 1112), "640": (1068, 1106)}
RIVAL_WINDOW = {"451": (956, 1069), "640": (956, 1065)}

RDC = {
    "451": {
        "rdc": "build/recon/round725/run451/capture/same_run.rdc",
        "rdc_sha256": "ae7d47f89502edf658204fc13c72a44ace383ba62820b372680c4d451ed62f87",
        "present_event": 1277,
        "vb_resource": "ResourceId::106",
        "vb_record_bytes": 40,
        "vb_full_sha256": "23a067b7293a2f2f88ecfdef034c4caace18603d48fe9d02fb6d65e06eb1fa76",
        "gold_png": "build/recon/round725/r725_tick451_4k.png",
        "gold_png_sha256": "039475fe6a9e3e669ad8d38c715e02d31957b5ae574c2931296767820f17d38f",
    },
    "640": {
        "rdc": "build/recon/round725/run640/capture/same_run.rdc",
        "rdc_sha256": "a21a268c1a86f262a815eb0593fa522371aab6231ff90ca687e34d11d2429a74",
        "present_event": 1262,
        "vb_resource": "ResourceId::106",
        "vb_record_bytes": 40,
        "vb_full_sha256": "fb0f07e9067c401d1aa286fd3326f957f2ded1ac591bb490996a776a84187896",
        "gold_png": "build/recon/round725/r725_tick640_4k.png",
        "gold_png_sha256": "1c20f778ea1524dc0848047719b0c94545835f23d4e096105b028fe106643e76",
    },
}

ROSTER = {
    "451": ["River", "Bully", "Bogey", "Gotcha", "Wild 1", "Sleepy", "Ace", "Scream"],
    "640": ["River", "Ace", "Gotcha", "Wild 1", "Scream", "Bogey", "Bully", "Sleepy"],
}

CAMERA_PTR_CONFIDENCE = {
    "451": "inferred (R725 report §5: &unk_65A9F0 + 800*kind + 400*slot; "
    "actual pointer not written to disk)",
    "640": "inferred (R725 report §5: &unk_65A9F0 + 800*kind + 400*slot = 0x65B350 "
    "for kind=3 slot=0; R727 tick640 overlay ptr_note: actual pointer not written to disk)",
}


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def sha256(path: Path) -> str:
    return sha256_bytes(path.read_bytes())


def parse_rust_u32_arrays(text: str, name: str) -> list[list[int]]:
    """Parse `pub static NAME: [[u32; K]; M] = [ ... ];` (decimal or 0x)."""
    m = re.search(r"pub static %s\s*:[^=]*=\s*\[" % re.escape(name), text)
    if not m:
        raise SystemExit(f"missing array {name}")
    start = m.end() - 1
    depth = 0
    end = None
    for i in range(start, len(text)):
        if text[i] == "[":
            depth += 1
        elif text[i] == "]":
            depth -= 1
            if depth == 0:
                end = i
                break
    assert end is not None, name
    rows = []
    for line in text[start + 1:end].splitlines():
        line = line.strip().rstrip(",")
        if not line.startswith("["):
            continue
        rows.append([int(x.strip(), 0) for x in line.strip("[]").split(",") if x.strip()])
    return rows


def parse_rust_u32_flat(text: str, name: str) -> list[int]:
    m = re.search(r"pub static %s\s*:[^=]*=\s*\[" % re.escape(name), text)
    if not m:
        raise SystemExit(f"missing array {name}")
    start = m.end() - 1
    end = text.index("];", start)
    return [int(x.strip(), 0) for x in text[start + 1:end].split(",") if x.strip()]


def parse_rust_str_array(text: str, name: str) -> list[str]:
    m = re.search(r"pub static %s\s*:[^=]*=\s*\[" % re.escape(name), text)
    if not m:
        raise SystemExit(f"missing array {name}")
    start = m.end()
    end = text.index("];", start)
    return re.findall(r'"([^"]+)"', text[start:end])


def parse_const(text: str, name: str) -> int:
    m = re.search(r"pub const %s\s*:\s*\w+\s*=\s*([0-9]+)" % re.escape(name), text)
    if not m:
        raise SystemExit(f"missing const {name}")
    return int(m.group(1))


def png_size(path: Path) -> tuple[int, int]:
    data = path.read_bytes()
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise SystemExit(f"not a PNG: {path}")
    return struct.unpack(">II", data[16:24])


def f32_bits(value: float) -> int:
    return struct.unpack("<I", struct.pack("<f", value))[0]


def vertex_bits(vb: bytes, record: int) -> list[int]:
    """THRASH 40-byte ring record -> geometry vertex row (R725 baking math).

    px/py use the same float64 expression the R728/R729 generators used
    before rounding once to f32 (this is what the baked Rust arrays hold;
    per-step f32 evaluation would differ on ~20% of the rows).  color/spec
    and the u/v f32 words are copied bit-for-bit from the ring record; the
    interpolator's u*rhw/v*rhw words at +24/+28 are not part of the row.
    """
    off = record * 40
    x, y, z, rhw = struct.unpack_from("<4f", vb, off)
    color, spec, _urhw, _vrhw, u, v = struct.unpack_from("<2I4f", vb, off + 16)
    px = (x * 0.5 + 0.5) * 3840.0
    py = (0.5 + y * 0.5) * 2160.0
    return [f32_bits(px), f32_bits(py), f32_bits(z), f32_bits(rhw), color, spec,
            f32_bits(u), f32_bits(v)]


def mirror_vertex_bits(vb: bytes, record: int) -> list[int]:
    """HUD mirror slice: 951 records, px=(x+1)*1920, py=(y+1)*1080."""
    off = record * 40
    w = struct.unpack_from("<10I", vb, off)
    x, y = struct.unpack_from("<ff", vb, off)
    return [f32_bits((x + 1.0) * 1920.0), f32_bits((y + 1.0) * 1080.0),
            w[2], w[3], w[4], w[5], w[8], w[9]]


def pixel_texture_id(draw: dict) -> int | None:
    ro = [r for r in draw["ro"] if r[0] == "ShaderStage.Pixel"]
    if not ro:
        return None
    return int(ro[0][1].split("::")[1])


def draw_flags(draw: dict) -> int:
    gpo = int(draw["gpo"].split("::")[1])
    depth_write, additive = GPO_CLASS[gpo]
    return (depth_write & 1) | ((additive & 1) << 1)


def check_vb_dump(root: Path, tick: str) -> bytes:
    p = root / f"build/recon/round725/r725_t{tick}_rdc_vb_full.bin"
    data = p.read_bytes()
    want = RDC[tick]["vb_full_sha256"]
    got = sha256_bytes(data)
    assert got == want, (tick, "vb_full sha mismatch", got, want)
    return data


def check_rdc_hashes(root: Path, tick: str) -> None:
    r = RDC[tick]
    for key_path, key_sha in (("rdc", "rdc_sha256"), ("gold_png", "gold_png_sha256")):
        p = root / r[key_path]
        assert p.exists(), p
        assert sha256(p) == r[key_sha], (tick, key_path, "sha mismatch")


class Export:
    def __init__(self, root: Path, tick: str):
        self.root = root
        self.tick = tick
        self.src = root / "crates/nfs4-engine/src"
        self.r727 = root / "build/recon/round727"
        self.r728 = root / "build/recon/round728"
        self.r729 = root / "build/recon/round729"
        self.vb = check_vb_dump(root, tick)
        self.raw_draws = json.loads(
            (self.r727 / f"analysis/r727_{tick}_rdc_draws.json").read_text(encoding="utf-8")
        )["draws"]
        self.mirror_draws = json.loads(
            (self.r727 / f"rdc/r725_t{tick}_mirror_draws.json").read_text(encoding="utf-8")
        )
        self.mirror_vb = (self.r727 / f"rdc/r725_t{tick}_mirror_vb.bin").read_bytes()
        self.clusters: dict[str, dict] = {}
        self.counts: dict[str, str] = {}

    # ------------------------------------------------------------ own car
    def build_owncar(self) -> dict:
        tick = self.tick
        text = (self.src / "retail_owncar_r725_data.rs").read_text(encoding="utf-8")
        draws = parse_rust_u32_arrays(text, f"DRAWS_{tick}")
        verts = parse_rust_u32_arrays(text, f"VERTS_{tick}")
        ids = parse_rust_u32_flat(text, f"TEX_IDS_{tick}")
        files = parse_rust_str_array(text, f"TEX_FILES_{tick}")
        expected_draws = 16 if tick == "451" else 15
        assert len(draws) == parse_const(text, f"DRAW_COUNT_{tick}") == expected_draws
        assert len(verts) == parse_const(text, f"VERT_COUNT_{tick}")
        assert sum(d[2] for d in draws) == len(verts) == parse_const(text, f"VERT_COUNT_{tick}")
        assert len(ids) == len(files)

        lo, hi = OWN_CAR_WINDOW[tick]
        evs = [d for d in self.raw_draws if lo <= d["event"] <= hi]
        assert len(evs) == len(draws), (tick, "owncar draw/event count", len(evs), len(draws))
        base = evs[0]["vertexOffset"]
        cur = base
        for row, d in zip(draws, evs):
            assert d["vbs"][0][0] == "ResourceId::106" and d["vbs"][0][1] == 40, d["event"]
            assert d["vertexOffset"] == cur, (d["event"], d["vertexOffset"], cur)
            assert d["numIndices"] == row[2], (d["event"], d["numIndices"], row[2])
            assert d["numVertices"] in (None, d["numIndices"]), d["event"]
            assert draw_flags(d) == row[3], (d["event"], "flags", draw_flags(d), row[3])
            if row[0] == 0:
                assert pixel_texture_id(d) is None, d["event"]
            else:
                assert 1 <= row[0] <= len(ids), row
                assert pixel_texture_id(d) == ids[row[0] - 1], (
                    d["event"], "texture", pixel_texture_id(d), row[0])
            cur += d["numIndices"]
        assert cur - base == len(verts)
        for j in range(len(verts)):
            assert vertex_bits(self.vb, base + j) == verts[j], (tick, "owncar vertex", j)
        events = [d["event"] for d in evs]
        assert len(events) == len(draws)
        cluster = {
            "source_rs": "crates/nfs4-engine/src/retail_owncar_r725_data.rs",
            "events": list(range(events[0], events[-1] + 1)),
            "draw_events": events,
            "vb_record_base": base,
            "draw_fields": ["texture_index", "first_vertex", "vertex_count", "flags"],
            "flag_bits": {"bit0": "depth_write", "bit1": "additive_blend"},
            "draws": draws,
            "vertices": verts,
            "texture_ids": ids,
            "texture_files": files,
        }
        self.clusters["owncar"] = cluster
        self.counts["owncar"] = f"{len(draws)} draws / {len(verts)} vertices / base record {base}"
        return cluster

    # ------------------------------------------------------------- rivals
    def build_rivals(self) -> dict:
        tick = self.tick
        lo, hi = RIVAL_WINDOW[tick]
        evs = [d for d in self.raw_draws if lo <= d["event"] <= hi]
        assert evs and evs[0]["event"] == lo and evs[-1]["event"] == hi
        base = evs[0]["vertexOffset"]
        cur = base
        total = sum(d["numIndices"] for d in evs)
        assert len(self.vb) >= (cur + total) * 40
        if tick == "640":
            text = (self.src / "retail_rival_r725_data.rs").read_text(encoding="utf-8")
            draws = parse_rust_u32_arrays(text, "RIVAL_DRAWS_640")
            verts = parse_rust_u32_arrays(text, "RIVAL_VERTS_640")
            ids = parse_rust_u32_flat(text, "RIVAL_TEX_IDS_640")
            files = parse_rust_str_array(text, "RIVAL_TEX_FILES_640")
            assert len(draws) == parse_const(text, "RIVAL_DRAW_COUNT_640")
            assert len(verts) == parse_const(text, "RIVAL_VERT_COUNT_640") == total
            rows = []
            for d in evs:
                assert d["vbs"][0][0] == "ResourceId::106" and d["vbs"][0][1] == 40, d["event"]
                assert d["vertexOffset"] == cur, (d["event"], d["vertexOffset"], cur)
                assert d["numIndices"] == (d["numVertices"] or d["numIndices"]), d["event"]
                tex = pixel_texture_id(d)
                assert tex in ids, (d["event"], tex)
                rows.append([1 + ids.index(tex), d["vertexOffset"] - base, d["numIndices"],
                             draw_flags(d)])
                cur += d["numIndices"]
            assert rows == draws, (tick, "rivals draw rows differ from RIVAL_DRAWS_640")
            for j in range(total):
                assert vertex_bits(self.vb, base + j) == verts[j], (tick, "rivals vertex", j)
        else:
            # There is no RIVAL_*_451 Rust array: the R725 tick451 rival
            # cluster is recovered from the RDC ring and the draw JSON only.
            ids = []
            rows = []
            cur = base
            for d in evs:
                assert d["vbs"][0][0] == "ResourceId::106" and d["vbs"][0][1] == 40, d["event"]
                assert d["vertexOffset"] == cur, (d["event"], d["vertexOffset"], cur)
                assert d["numIndices"] == (d["numVertices"] or d["numIndices"]), d["event"]
                tex = pixel_texture_id(d)
                if tex not in ids:
                    ids.append(tex)
                rows.append([1 + ids.index(tex), d["vertexOffset"] - base, d["numIndices"],
                             draw_flags(d)])
                cur += d["numIndices"]
            assert cur - base == total == 16800 and len(rows) == 33
            verts = [vertex_bits(self.vb, base + j) for j in range(total)]
            files = [f"r727_451_tex{i}.png" for i in ids]
        events = [d["event"] for d in evs]
        cluster = {
            "source_rs": ("crates/nfs4-engine/src/retail_rival_r725_data.rs" if tick == "640"
                          else "RDC r727_451_rdc_draws.json + r728_451_vb106_full.bin "
                               "(same extraction as R729 gen for tick640)"),
            "events": list(range(events[0], events[-1] + 1)),
            "draw_events": events,
            "vb_record_base": base,
            "draw_fields": ["texture_index", "first_vertex", "vertex_count", "flags"],
            "flag_bits": {"bit0": "depth_write", "bit1": "additive_blend"},
            "draws": rows,
            "vertices": verts,
            "texture_ids": ids,
            "texture_files": files,
        }
        self.clusters["rivals"] = cluster
        self.counts["rivals"] = f"{len(rows)} draws / {len(verts)} vertices / base record {base}"
        return cluster

    # ------------------------------------------------------------- mirror
    def build_mirror(self) -> dict:
        tick = self.tick
        text = (self.src / "retail_hud_mirror_r725_data.rs").read_text(encoding="utf-8")
        draws = parse_rust_u32_arrays(text, f"DRAWS_{tick}")
        verts = parse_rust_u32_arrays(text, f"VERTS_{tick}")
        idx = parse_rust_u32_flat(text, f"INDICES_{tick}")
        assert len(draws) == parse_const(text, f"DRAW_COUNT_{tick}") == 43
        assert len(verts) == parse_const(text, f"VERT_COUNT_{tick}") == 951
        assert len(idx) == parse_const(text, f"INDEX_COUNT_{tick}") == 951
        texture_files = parse_rust_str_array(
            (self.src / "retail_hud_mirror_data.rs").read_text(encoding="utf-8"),
            "TEXTURE_FILES",
        )
        assert len(texture_files) == 33
        md = self.mirror_draws
        assert len(md) == len(draws) == 43
        assert len(self.mirror_vb) == 951 * 40
        base = md[0]["vtx"]
        for j in range(951):
            assert mirror_vertex_bits(self.mirror_vb, j) == verts[j], (tick, "mirror vertex", j)
        cursor = 0
        expected_indices: list[int] = []
        for row, d in zip(draws, md):
            # mirror_draws.vb_off is a byte offset (record * 40); the DRAWS
            # columns first_vertex/first_index are record indices.
            assert row[1] == row[2] == cursor, (tick, d["event"], row, cursor)
            assert d["vb_off"] == cursor * 40, (tick, d["event"], d["vb_off"], cursor)
            assert d["vtx"] == base + cursor, (tick, d["event"], d["vtx"], base + cursor)
            assert d["n"] == row[3] == row[4], (tick, d["event"], d["n"], row)
            cursor += d["n"]
            expected_indices.extend(range(row[4]))
        assert cursor == 951 and expected_indices == idx, (tick, "mirror indices")
        events = [d["event"] for d in md]
        assert events[0] == (1149 if tick == "451" else 1143)
        slot_to_rid: dict[int, int] = {}
        for row, d in zip(draws, md):
            ti = row[0]
            if ti == 0:
                continue
            rid = int(d["texs"][0].split("::")[1])
            if ti in slot_to_rid:
                assert slot_to_rid[ti] == rid, (ti, slot_to_rid[ti], rid)
            slot_to_rid[ti] = rid
        tex_refs = [
            {"index": ti, "resource_id": rid, "fsh": f"../textures/tex{rid}.fsh",
             "slot_png": texture_files[ti - 1]}
            for ti, rid in sorted(slot_to_rid.items())
        ]
        cluster = {
            "source_rs": "crates/nfs4-engine/src/retail_hud_mirror_r725_data.rs",
            "events": list(range(events[0], events[-1] + 1)),
            "draw_events": events,
            "vb_record_base": base,
            "draw_fields": ["texture_index", "first_vertex", "first_index", "vertex_count",
                            "index_count", "state_flags", "fog_divisor"],
            "state_flags": {"bit0": "depth_test", "bit1": "depth_write", "bit2": "fog",
                            "bit3": "blend_additive", "bit4": "texture_repeat"},
            "draws": draws,
            "vertices": verts,
            "indices": idx,
            "texture_files": texture_files,
            "texture_indices": sorted(slot_to_rid),
            "texture_refs": tex_refs,
        }
        self.clusters["mirror"] = cluster
        self.counts["mirror"] = f"{len(draws)} draws / {len(verts)} vertices / base record {base}"
        return cluster

    # ------------------------------------------------------------ textures
    def texture_candidates(self, tick: str, rid: int, used_by: set[str]) -> list[Path]:
        out: list[Path] = []
        if used_by & {"owncar", "rivals"}:
            out.append(self.r728 / f"analysis/r728_{tick}_tex{rid}.png")
            if tick == "451":
                out.append(self.r727 / f"analysis/r727_451_tex{rid}.png")
            else:
                out.append(self.r729 / f"analysis/r729_640_tex{rid}.png")
        if "mirror" in used_by:
            out += sorted((self.r727 / f"rdc/mirror_tex_{tick}").glob(f"rid_{rid}_*.png"))
        return out

    def build_textures(self) -> list[dict]:
        own = self.clusters["owncar"]["texture_ids"]
        riv = self.clusters["rivals"]["texture_ids"]
        refs = self.clusters["mirror"]["texture_refs"]
        used: dict[int, set[str]] = {}
        for i in own:
            used.setdefault(int(i), set()).add("owncar")
        for i in riv:
            used.setdefault(int(i), set()).add("rivals")
        for ref in refs:
            used.setdefault(int(ref["resource_id"]), set()).add("mirror")
        entries = []
        for rid in sorted(used):
            cands = self.texture_candidates(self.tick, rid, used[rid])
            src = next((p for p in cands if p.exists()), None)
            if src is None:
                raise SystemExit(f"tick {self.tick}: no source PNG for texture rid {rid} "
                                 f"(used by {sorted(used[rid])}); candidates {cands}")
            w, h = png_size(src)
            entries.append({
                "resource_id": rid,
                "source_png": str(src.relative_to(self.root)).replace("\\", "/"),
                "source_png_sha256": sha256(src),
                "width": w,
                "height": h,
                "used_by": sorted(used[rid]),
            })
        self.used = used
        return entries

    # ------------------------------------------------------------- bundle
    def build_bundle(self) -> dict:
        self.build_owncar()
        self.build_rivals()
        self.build_mirror()
        own_base = self.clusters["owncar"]["vb_record_base"]
        riv = self.clusters["rivals"]
        assert own_base == riv["vb_record_base"] + len(riv["vertices"]), (
            "owncar does not start right after rivals in the ring",
            own_base, riv["vb_record_base"], len(riv["vertices"]))
        textures = self.build_textures()
        return {
            "schema": BUNDLE_SCHEMA,
            "tick": int(self.tick),
            "roster": ROSTER[self.tick],
            "roster_source": (
                "R727 corrected per-run roster "
                f"(build/recon/round727/r727_overlay_tick{self.tick}.json "
                "hud_opponents name by grid_slot)"
            ),
            "camera_ptr": "0x65b350",
            "camera_ptr_confidence": CAMERA_PTR_CONFIDENCE[self.tick],
            "hud": {"canvas_width": 2880, "map_mode": 1},
            "rdc": RDC[self.tick],
            "clusters": self.clusters,
            "textures": textures,
        }

    # ----------------------------------------------------------- geometry
    def geometry(self, name: str, bundle_rel: str, bundle_bytes: bytes) -> dict:
        cl = self.clusters[name]
        g = {
            "schema": GEOMETRY_SCHEMA,
            "tick": int(self.tick),
            "cluster": name,
            "vertex_format": VERTEX_FORMAT,
            "vertex_count": len(cl["vertices"]),
            "draw_count": len(cl["draws"]),
            "draw_fields": cl["draw_fields"],
            "draws": cl["draws"],
            "vertices": cl["vertices"],
            "rdc": RDC[self.tick],
            "sources": [{
                "file": Path(bundle_rel).name,
                "path": bundle_rel,
                "bytes": len(bundle_bytes),
                "sha256": sha256_bytes(bundle_bytes),
                "note": "RDC-baked geometry + per-run roster/HUD constants (see prep script)",
            }],
        }
        if name != "mirror":
            g["texture_ids"] = cl["texture_ids"]
            g["texture_png"] = cl["texture_files"]
            g["texture_refs"] = [
                {"index": i + 1, "resource_id": rid,
                 "fsh": f"../textures/tex{rid}.fsh"}
                for i, rid in enumerate(cl["texture_ids"])
            ]
        else:
            g["indices"] = cl["indices"]
            g["index_count"] = len(cl["indices"])
            g["texture_files"] = cl["texture_files"]
            g["texture_indices"] = cl["texture_indices"]
            g["texture_refs"] = cl["texture_refs"]
        g["events"] = cl["events"]
        g["draw_events"] = cl["draw_events"]
        g["vb_record_base"] = cl["vb_record_base"]
        return g


def write_json(path: Path, value: dict) -> bytes:
    text = json.dumps(value, indent=2, ensure_ascii=False, sort_keys=True) + "\n"
    data = text.encode("utf-8")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data)
    return data


def compare_geometry(out_dir: Path, expected: dict[str, dict],
                     strict_sources: bool = False) -> None:
    """Compare against geometry files produced elsewhere (e.g. state-import)."""
    optional = ("draw_events", "vb_record_base")
    for name, exp in expected.items():
        path = out_dir / f"{name}.json"
        got = json.loads(path.read_text(encoding="utf-8"))
        for key, val in exp.items():
            if key == "sources" and not strict_sources:
                continue
            if key in optional and key not in got:
                continue
            assert got.get(key) == val, f"{path}: field {key} differs"
        for key in got:
            assert key in exp, f"{path}: unexpected field {key}"
    note = " (including sources)" if strict_sources else " (core fields; sources ignored)"
    print(f"compare: {len(expected)} geometry files match in {out_dir}{note}")


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--inputs-root", default="D:/GitHub/nfs4")
    ap.add_argument("--tick", choices=["451", "640"], required=True)
    ap.add_argument("--out-dir", help="write geometry/{owncar,rivals,mirror}.json here")
    ap.add_argument("--bundle-out", help="write the tickNNN aux bundle here")
    ap.add_argument("--bundle-rel",
                    help="bundle path as it will appear in geometry sources[] "
                         "(default: relative form of --bundle-out)")
    ap.add_argument("--compare-geometry", help="compare against geometry JSON dir")
    ap.add_argument("--compare-strict-sources", action="store_true",
                    help="also require sources[] (bundle sha/bytes) to be identical")
    args = ap.parse_args()
    root = Path(args.inputs_root)
    if not (args.out_dir or args.bundle_out or args.compare_geometry):
        ap.error("nothing to do: pass --out-dir and/or --bundle-out/--compare-geometry")

    check_rdc_hashes(root, args.tick)
    ex = Export(root, args.tick)
    bundle = ex.build_bundle()
    bundle_bytes = json.dumps(bundle, separators=(",", ":")).encode("utf-8")
    if args.bundle_out:
        p = Path(args.bundle_out)
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_bytes(bundle_bytes)
        print(f"wrote {p} ({len(bundle_bytes)} bytes, sha256 {sha256_bytes(bundle_bytes)})")
        bundle_rel = args.bundle_rel or str(p).replace("\\", "/")
    else:
        bundle_rel = args.bundle_rel or (
            f"build/recon/round732/tick{args.tick}_aux_bundle.json")
    expected = {name: ex.geometry(name, bundle_rel, bundle_bytes) for name in ex.clusters}
    if args.out_dir:
        out_dir = Path(args.out_dir)
        for name, g in expected.items():
            data = write_json(out_dir / f"{name}.json", g)
            print(f"wrote {out_dir / (name + '.json')} ({len(data)} bytes)")
    if args.compare_geometry:
        compare_geometry(Path(args.compare_geometry), expected, args.compare_strict_sources)

    print(f"tick {args.tick}:")
    for name in ("owncar", "rivals", "mirror"):
        print(f"  {name}: {ex.counts[name]}")
    print(f"  textures: {len(bundle['textures'])} unique resource ids")
    print("  checks: ring dump sha256, RDC + gold png sha256, raw draw rows, raw vertex bits, "
          "index stream, texture refs, ring contiguity: all OK")


if __name__ == "__main__":
    main()
