#!/usr/bin/env python3
"""Round 732: build the tick451 auxiliary bundle for `nfs4-tools state-import`.

The WinDbg `.writemem` dumps carry the frozen CPU state (globals, camera,
racers, cloud grid, HUD blocks, view, rng, weather) but not the GPU vertex
ring.  This script extracts the tick451 RDC ring clusters that are already
baked into `crates/nfs4-engine/src/retail_*_r725_data.rs` / the R725 RDC draw
logs, plus the per-run roster names and the flat texture list.

Inputs (relative to --inputs-root, normally the main checkout that also has
the gitignored build/recon artifacts):
  crates/nfs4-engine/src/retail_owncar_r725_data.rs
  crates/nfs4-engine/src/retail_hud_mirror_r725_data.rs
  crates/nfs4-engine/src/retail_hud_mirror_data.rs     (TEXTURE_FILES)
  build/recon/round727/analysis/r727_451_rdc_draws.json
  build/recon/round728/analysis/r728_451_vb106_full.bin
  build/recon/round727/rdc/r725_t451_mirror_draws.json
  build/recon/round727/analysis/r727_451_tex*.png
  build/recon/round728/analysis/r728_451_tex*.png
  build/recon/round727/rdc/mirror_tex_451/rid_*_*.png

Output: one JSON bundle consumed by
  nfs4-tools state-import --state-dir ... --tick 451 --grid ... --bundle ... --out ...
"""
from __future__ import annotations

import argparse
import hashlib
import json
import re
import struct
from pathlib import Path

TICK = 451
GPO_CLASS = {327: (1, 0), 447: (0, 0), 328: (1, 1), 448: (0, 1)}
ROSTER_451 = ["River", "Bully", "Bogey", "Gotcha", "Wild 1", "Sleepy", "Ace", "Scream"]


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def parse_rust_u32_arrays(text: str, name: str) -> list[list[int]]:
    """Parse `pub static NAME: [[u32; N]; M] = [ ... ];` rows (decimal or 0x)."""
    m = re.search(r"pub static %s\s*:[^=]*=\s*\[" % re.escape(name), text)
    if not m:
        raise SystemExit(f"missing array {name}")
    start = m.end() - 1
    depth = 0
    end = None
    for i in range(start, len(text)):
        c = text[i]
        if c == "[":
            depth += 1
        elif c == "]":
            depth -= 1
            if depth == 0:
                end = i
                break
    assert end is not None, name
    body = text[start + 1:end]
    rows = []
    for line in body.splitlines():
        line = line.strip().rstrip(",")
        if not line.startswith("["):
            continue
        vals = [int(x.strip(), 0) for x in line.strip("[]").split(",") if x.strip()]
        rows.append(vals)
    return rows


def parse_rust_u32_flat(text: str, name: str) -> list[int]:
    m = re.search(r"pub static %s\s*:[^=]*=\s*\[" % re.escape(name), text)
    if not m:
        raise SystemExit(f"missing array {name}")
    start = m.end() - 1
    end = text.index("];", start)
    body = text[start + 1:end]
    return [int(x.strip(), 0) for x in body.split(",") if x.strip()]


def parse_const(text: str, name: str) -> int:
    m = re.search(r"pub const %s\s*:\s*\w+\s*=\s*([0-9]+)" % re.escape(name), text)
    if not m:
        raise SystemExit(f"missing const {name}")
    return int(m.group(1))


def parse_texture_files(text: str) -> list[str]:
    m = re.search(r"pub static TEXTURE_FILES\s*:[^=]*=\s*\[", text)
    if not m:
        raise SystemExit("missing TEXTURE_FILES")
    start = m.end()
    end = text.index("];", start)
    return re.findall(r'"([^"]+)"', text[start:end])


def png_size(path: Path) -> tuple[int, int]:
    data = path.read_bytes()
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise SystemExit(f"not a PNG: {path}")
    w, h = struct.unpack(">II", data[16:24])
    return w, h


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--inputs-root", default="D:/GitHub/nfs4")
    ap.add_argument("--out", required=True)
    args = ap.parse_args()
    root = Path(args.inputs_root)
    src_rs = root / "crates/nfs4-engine/src"
    r727 = root / "build/recon/round727"
    r728 = root / "build/recon/round728"

    # ---------------------------------------------------------------- owncar
    own_rs = (src_rs / "retail_owncar_r725_data.rs").read_text(encoding="utf-8")
    own_draws = parse_rust_u32_arrays(own_rs, "DRAWS_451")
    own_verts = parse_rust_u32_arrays(own_rs, "VERTS_451")
    own_ids = parse_rust_u32_flat(own_rs, "TEX_IDS_451")
    assert len(own_draws) == parse_const(own_rs, "DRAW_COUNT_451") == 16
    assert len(own_verts) == parse_const(own_rs, "VERT_COUNT_451") == 2553
    assert sum(d[2] for d in own_draws) == len(own_verts)
    own = {
        "source_rs": "crates/nfs4-engine/src/retail_owncar_r725_data.rs",
        "events": list(range(1072, 1113)),
        "draw_fields": ["texture_index", "first_vertex", "vertex_count", "flags"],
        "flag_bits": {"bit0": "depth_write", "bit1": "additive_blend"},
        "draws": own_draws,
        "vertices": own_verts,
        "texture_ids": own_ids,
        "texture_files": [f"r728_451_tex{i}.png" for i in own_ids],
    }

    # ---------------------------------------------------------------- rivals
    draws = json.loads((r727 / "analysis/r727_451_rdc_draws.json").read_text(encoding="utf-8"))["draws"]
    own_draw_events = [d["event"] for d in draws if 1072 <= d["event"] <= 1112
                       and d["vbs"][0][0] == "ResourceId::106"]
    assert len(own_draw_events) == len(own_draws) == 16, own_draw_events
    own["draw_events"] = own_draw_events
    own["vb_record_base"] = 27216
    evs = [d for d in draws if 956 <= d["event"] <= 1069]
    vb = (r728 / "analysis/r728_451_vb106_full.bin").read_bytes()
    assert evs and evs[0]["vertexOffset"] == 10416 and evs[-1]["event"] == 1069
    base = evs[0]["vertexOffset"]
    cur = base
    rtex_order: list[int] = []
    rrows = []
    for d in evs:
        assert d["vbs"][0][0] == "ResourceId::106" and d["vbs"][0][1] == 40, d["event"]
        assert d["vertexOffset"] == cur, (d["event"], d["vertexOffset"], cur)
        assert d["numIndices"] == (d["numVertices"] or d["numIndices"]), d["event"]
        cur += d["numIndices"]
        gpo = int(d["gpo"].split("::")[1])
        dw, add = GPO_CLASS[gpo]
        tex = int([r[1] for r in d["ro"] if r[0] == "ShaderStage.Pixel"][0].split("::")[1])
        if tex not in rtex_order:
            rtex_order.append(tex)
        rrows.append([1 + rtex_order.index(tex), d["vertexOffset"] - base, d["numIndices"],
                      (dw & 1) | ((add & 1) << 1)])
    total = cur - base
    assert total == 16800 and len([e for e in evs]) == 33, (total, len(evs))
    assert len(vb) >= cur * 40
    rverts = []
    for j in range(total):
        off = (base + j) * 40
        x, y, z, rhw = struct.unpack_from("<4f", vb, off)
        color, spec, _urhw, _vrhw, u, v = struct.unpack_from("<2I4f", vb, off + 16)
        px = (x * 0.5 + 0.5) * 3840.0
        py = (0.5 + y * 0.5) * 2160.0
        bits = [struct.unpack("<I", struct.pack("<f", t))[0] for t in (px, py, z, rhw)]
        rverts.append(bits + [color, spec,
                              struct.unpack("<I", struct.pack("<f", u))[0],
                              struct.unpack("<I", struct.pack("<f", v))[0]])
    # texture index order of first appearance (4365, 7503, 7498, 7421, ...)
    rivals = {
        "source_rs": "RDC r727_451_rdc_draws.json + r728_451_vb106_full.bin (same extraction as R729 gen for tick640)",
        "events": list(range(956, 1070)),
        "draw_fields": ["texture_index", "first_vertex", "vertex_count", "flags"],
        "flag_bits": {"bit0": "depth_write", "bit1": "additive_blend"},
        "draws": rrows,
        "draw_events": [d["event"] for d in evs],
        "vb_record_base": base,
        "vertices": rverts,
        "texture_ids": rtex_order,
        "texture_files": [f"r727_451_tex{i}.png" for i in rtex_order],
    }
    assert rtex_order[:3] == [4365, 7503, 7498], rtex_order

    # ---------------------------------------------------------------- mirror
    mir_rs = (src_rs / "retail_hud_mirror_r725_data.rs").read_text(encoding="utf-8")
    mir_draws = parse_rust_u32_arrays(mir_rs, "DRAWS_451")
    mir_verts = parse_rust_u32_arrays(mir_rs, "VERTS_451")
    mir_idx = parse_rust_u32_flat(mir_rs, "INDICES_451")
    assert len(mir_draws) == parse_const(mir_rs, "DRAW_COUNT_451") == 43
    assert len(mir_verts) == parse_const(mir_rs, "VERT_COUNT_451") == 951
    assert len(mir_idx) == parse_const(mir_rs, "INDEX_COUNT_451") == 951
    texture_files = parse_texture_files((src_rs / "retail_hud_mirror_data.rs").read_text(encoding="utf-8"))
    assert len(texture_files) == 33
    mirror_rdc = json.loads((r727 / "rdc/r725_t451_mirror_draws.json").read_text(encoding="utf-8"))
    assert len(mirror_rdc) == 43
    assert mirror_rdc[0]["vtx"] == 32325, mirror_rdc[0]["vtx"]
    slot_to_rid: dict[int, int] = {}
    for row, d in zip(mir_draws, mirror_rdc):
        ti = row[0]
        if ti == 0:
            continue
        rid = int(d["texs"][0].split("::")[1])
        if ti in slot_to_rid:
            assert slot_to_rid[ti] == rid, (ti, slot_to_rid[ti], rid)
        slot_to_rid[ti] = rid
    tex_refs = [{"index": ti, "resource_id": rid, "fsh": f"../textures/tex{rid}.fsh", "slot_png": texture_files[ti - 1]}
                for ti, rid in sorted(slot_to_rid.items())]
    mirror = {
        "source_rs": "crates/nfs4-engine/src/retail_hud_mirror_r725_data.rs",
        "events": list(range(1149, 1247)),
        "draw_fields": ["texture_index", "first_vertex", "first_index", "vertex_count", "index_count", "state_flags", "fog_divisor"],
        "state_flags": {"bit0": "depth_test", "bit1": "depth_write", "bit2": "fog", "bit3": "blend_additive", "bit4": "texture_repeat"},
        "draws": mir_draws,
        "draw_events": [d["event"] for d in mirror_rdc],
        "vb_record_base": mirror_rdc[0]["vtx"],
        "vertices": mir_verts,
        "indices": mir_idx,
        "texture_files": texture_files,
        "texture_indices": sorted(slot_to_rid),
        "texture_refs": tex_refs,
    }

    # ------------------------------------------------------------- textures
    used: dict[int, set[str]] = {}
    for i in own_ids:
        used.setdefault(int(i), set()).add("owncar")
    for i in rtex_order:
        used.setdefault(int(i), set()).add("rivals")
    for ti, rid in slot_to_rid.items():
        used.setdefault(int(rid), set()).add("mirror")

    tex_entries = []
    for rid in sorted(used):
        cands = []
        if any(u in ("owncar", "rivals") for u in used[rid]):
            cands += [r728 / f"analysis/r728_451_tex{rid}.png", r727 / f"analysis/r727_451_tex{rid}.png"]
        if "mirror" in used[rid] and rid in [int(x) for x in slot_to_rid.values()]:
            cands += sorted((r727 / "rdc/mirror_tex_451").glob(f"rid_{rid}_*.png"))
        src = next((p for p in cands if p.exists()), None)
        if src is None:
            raise SystemExit(f"no source PNG for texture rid {rid}")
        w, h = png_size(src)
        tex_entries.append({
            "resource_id": rid,
            "source_png": str(src.relative_to(root)).replace("\\", "/"),
            "source_png_sha256": sha256(src),
            "width": w,
            "height": h,
            "used_by": sorted(used[rid]),
        })

    rdc = {
        "rdc": "build/recon/round725/run451/capture/same_run.rdc",
        "rdc_sha256": "ae7d47f89502edf658204fc13c72a44ace383ba62820b372680c4d451ed62f87",
        "present_event": 1277,
        "vb_resource": "ResourceId::106",
        "vb_record_bytes": 40,
        "vb_full_sha256": "23a067b7293a2f2f88ecfdef034c4caace18603d48fe9d02fb6d65e06eb1fa76",
        "gold_png": "build/recon/round725/r725_tick451_4k.png",
        "gold_png_sha256": "039475fe6a9e3e669ad8d38c715e02d31957b5ae574c2931296767820f17d38f",
    }
    bundle = {
        "schema": "nfs4-gold-state.aux-bundle@1",
        "tick": TICK,
        "roster": ROSTER_451,
        "roster_source": "R727 corrected per-run roster (build/recon/round727/r727_overlay_tick451.json hud_opponents name by grid_slot)",
        "camera_ptr": "0x65b350",
        "camera_ptr_confidence": "inferred (R725 report §5: &unk_65A9F0 + 800*kind + 400*slot; actual pointer not written to disk)",
        "hud": {"canvas_width": 2880, "map_mode": 1},
        "rdc": rdc,
        "clusters": {"owncar": own, "rivals": rivals, "mirror": mirror},
        "textures": tex_entries,
    }
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(bundle, separators=(",", ":")), encoding="utf-8")
    print(f"wrote {out} ({out.stat().st_size} bytes): owncar {len(own_draws)}d/{len(own_verts)}v, "
          f"rivals {len(rrows)}d/{len(rverts)}v, mirror {len(mir_draws)}d/{len(mir_verts)}v, "
          f"textures {len(tex_entries)}")


if __name__ == "__main__":
    main()
