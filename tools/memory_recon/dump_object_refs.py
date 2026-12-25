#!/usr/bin/env python3
"""Export the cross-object reference graph of the pairfinal phase-1 state.

Inputs are the semantic `state.json` plus the raw full dump / ranges.  Every
edge is re-read from the dump bytes before it is emitted; nothing is inferred
from a variable name alone:

  racer_table[i] / racer_by_slot[i] -> Racer
  Racer+0x218 info_ptr             -> RacerInfo[i]   (8/8)
  Racer+0x5B4 agent_ptr            -> AgentBlock[i]  (8/8)
  AgentBlock+0x10 owner_racer      -> Racer[i]       (8/8 reverse edge)
  camera_slots[0]                  -> CameraPose     (kind 2, slot 0)
  camera_targets[0]                -> Racer[0]
  CameraPose+0x04/+0x08            -> Racer[0]
  Racer+0xF8 road_node             -> logical road node index (8/8)
  CameraPose+0x78 road_node        -> the same road node as Racer[0]

It also writes bit-exact raw BIN bundles for the uncovered byte intervals
(layout gaps) and neutral-named fields of the layouts in `docs/memory_symbols.yaml`:

  raw/camera_pose.bin                            400 B  (one 0x190 object)
  raw/camera_pose_tail_0x100_0x190.bin           144 B
  raw/camera_pose_unknown_gaps.bin                 0 B  (gaps from the YAML layout; none since R678)
  raw/racer_info.bin                             896 B  (8 x 0x70)
  raw/racer_info_unknown_gaps.bin                  0 B  (gaps from the YAML layout; none since R678)
  raw/racer_info_unnamed_tuning_0x40_0x58.bin    192 B  (8 x 6 neutral-named f32 raw bits)

Gap intervals are computed from the named fields of the YAML layouts on every
run (Round 680).  Do not hardcode "unknown" offsets here again: a field added
to `docs/memory_symbols.yaml` must disappear from the gap bundles without a
second code edit.  The gap BINs are still emitted (zero bytes when there are
no gaps) so the artifact set stays stable.

`object_refs.bin` is a compact NFS4REF1 table: 24-byte header
(magic, version=1, count=8, record_size=32, reserved=0) followed by eight
32-byte records `(racer_va, info_va, agent_va, camera_pose_va, target0_va,
target1_va, racer_road_node, camera_road_node)`.

Output stays under the gitignored build/ directory because it contains raw
game memory (including the ASCII racer names).  Usage:

  python tools/memory_recon/dump_object_refs.py build/rdc/pairfinal.full.bin \
      --state build/recon/extracted/pairfinal_phase1/state.json \
      --out-dir build/recon/extracted/pairfinal_phase1/object_refs
"""
from __future__ import annotations

import argparse
import hashlib
import json
import mmap
import struct
from pathlib import Path

import yaml

IDA_IMAGE_BASE = 0x400000
RACER_STRIDE = 0xAD4
RACER_INFO_SIZE = 0x70
AGENT_SIZE = 0x68
CAMERA_POSE_SIZE = 0x190

# IDA-space VAs of the pointer tables we describe.  The runtime addresses are
# derived with state.module_base, exactly like state.json's relocated VAs.
RACER_TABLE_VA = 0x661AC8
RACER_BY_SLOT_VA = 0x661A88
CAMERA_SLOTS_VA = 0x661950
CAMERA_OVERRIDE_SLOTS_VA = 0x661958
CAMERA_TARGETS_VA = 0x661D08
CAMERA_TABLE_BASE_VA = 0x65A9F0
CAMERA_KIND_STRIDE = 0x320
CAMERA_SLOT_STRIDE = 0x190

# Gap intervals are NOT stored here: they are derived from the named fields of
# docs/memory_symbols.yaml (see layout_gaps()).  The old hardcoded CameraPose
# 188 B / RacerInfo (0x24,0x30) intervals predate Rounds 663-678 and would make
# object_refs.json contradict the 698-field / 0-gap ledger again.

# Field type widths used by docs/memory_symbols.yaml layouts.  Kept in sync
# with quantify_unknown_gaps.SIZES (asserted by the Round 680 test).
FIELD_TYPE_SIZES = {
    "u8": 1,
    "i8": 1,
    "u16": 2,
    "i16": 2,
    "u32": 4,
    "i32": 4,
    "f32": 4,
    "ptr32": 4,
    "f32x2": 8,
    "f32x3": 12,
    "f32x4": 16,
    "f32x7": 28,
    "f32x9": 36,
    "u8x4": 4,
    "u8x32": 32,
    "ascii12": 12,
    "ascii16": 16,
    "ptr32x8": 32,
}

DEFAULT_SYMBOLS = Path(__file__).resolve().parents[2] / "docs" / "memory_symbols.yaml"

# 6 f32 parameters kept under neutral ai_tuning_* names in the YAML.  These
# are named fields, not unknowns (checked against the YAML in main()).
RACER_INFO_UNNAMED_TUNING = (0x40, 0x58)


def layout_gaps(layout: dict) -> list[tuple[int, int]]:
    """Return the uncovered byte intervals of a YAML layout, ascending.

    A byte is covered iff at least one named field's [offset, offset+size)
    span includes it.  The layout stride and every field type are checked so
    a stale type table or an out-of-stride field fails loudly instead of
    silently producing a wrong gap list.
    """
    stride = int(layout["stride"])
    covered = bytearray(stride)
    for f in layout["fields"]:
        ftype = f["type"]
        size = FIELD_TYPE_SIZES.get(ftype)
        if size is None:
            raise ValueError(f"{layout.get('name', '?')}: unknown field type {ftype!r} ({f['name']})")
        start = int(f["offset"])
        end = start + size
        if start < 0 or end > stride:
            raise ValueError(f"{layout.get('name', '?')}.{f['name']} 0x{start:X}+0x{size:X} outside stride 0x{stride:X}")
        covered[start:end] = b"\x01" * size
    gaps: list[tuple[int, int]] = []
    i = 0
    while i < stride:
        if covered[i]:
            i += 1
            continue
        j = i
        while j < stride and not covered[j]:
            j += 1
        gaps.append((i, j))
        i = j
    return gaps


def layout_field_span(layout: dict, name_prefix: str) -> tuple[int, int] | None:
    """Contiguous byte span of the fields whose name starts with name_prefix."""
    spans = sorted(
        (int(f["offset"]), int(f["offset"]) + FIELD_TYPE_SIZES[f["type"]])
        for f in layout["fields"]
        if f["name"].startswith(name_prefix)
    )
    if not spans:
        return None
    for (_, end), (start, _) in zip(spans, spans[1:]):
        if start != end:
            raise ValueError(f"{name_prefix} fields are not contiguous: {spans}")
    return spans[0][0], spans[-1][1]

REF_BIN_HEADER = struct.Struct("<8sIIII")
REF_BIN_RECORD = struct.Struct("<8I")
REF_BIN_MAGIC = b"NFS4REF1"
REF_BIN_VERSION = 1
REF_BIN_RECORD_SIZE = REF_BIN_RECORD.size


def sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def file_sha256(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def sidecar_for(dump: Path, suffix: str) -> Path:
    for p in (Path(str(dump) + suffix), dump.with_suffix(suffix)):
        if p.is_file():
            return p
    raise SystemExit(f"missing {suffix} sidecar for {dump}")


class DumpReader:
    def __init__(self, dump: Path):
        self._file = dump.open("rb")
        self._mm = mmap.mmap(self._file.fileno(), 0, access=mmap.ACCESS_READ)
        ranges = json.loads(sidecar_for(dump, ".ranges.json").read_text(encoding="utf-8"))
        self._ranges = sorted((int(r["start"]), int(r["end"]), int(r["offset"])) for r in ranges)

    def read_va(self, va: int, size: int) -> bytes:
        for start, end, offset in self._ranges:
            if start <= va and va + size <= end:
                pos = offset + (va - start)
                return bytes(self._mm[pos : pos + size])
        raise SystemExit(f"unmapped range 0x{va:08X}+0x{size:X}")

    def close(self) -> None:
        self._mm.close()
        self._file.close()


def u32(raw: bytes, offset: int = 0) -> int:
    return struct.unpack_from("<I", raw, offset)[0]


def i32(raw: bytes, offset: int = 0) -> int:
    return struct.unpack_from("<i", raw, offset)[0]


def decode_name(raw: bytes) -> str:
    z = raw.find(b"\0")
    if z < 0:
        raise SystemExit("RacerInfo name is not NUL-terminated inside 16 bytes")
    b = raw[:z]
    if not b or any(x < 0x20 or x > 0x7E for x in b):
        raise SystemExit(f"RacerInfo name is not printable ASCII: {b!r}")
    return b.decode("ascii")


def gap_bundle(raw: bytes, gaps) -> bytes:
    """Concatenate the raw bytes of the listed gaps, in layout order."""
    return b"".join(raw[start:end] for start, end in gaps)


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("dump", type=Path)
    ap.add_argument("--state", type=Path, required=True)
    ap.add_argument("--out-dir", type=Path, required=True)
    ap.add_argument(
        "--symbols", type=Path, default=DEFAULT_SYMBOLS,
        help="layout YAML (default: docs/memory_symbols.yaml); gap intervals are computed from it",
    )
    args = ap.parse_args()

    symbols = yaml.safe_load(args.symbols.read_text(encoding="utf-8"))
    layouts = symbols["layouts"]
    for layout_name, stride in (("CameraPose", CAMERA_POSE_SIZE), ("RacerInfo", RACER_INFO_SIZE)):
        if int(layouts[layout_name]["stride"]) != stride:
            raise SystemExit(
                f"docs/memory_symbols.yaml {layout_name} stride {layouts[layout_name]['stride']} "
                f"!= tool stride {stride}"
            )
    camera_pose_gaps = tuple(layout_gaps(layouts["CameraPose"]))
    racer_info_gaps = tuple(layout_gaps(layouts["RacerInfo"]))
    camera_pose_covered = CAMERA_POSE_SIZE - sum(e - s for s, e in camera_pose_gaps)
    racer_info_gap_bytes = sum(e - s for s, e in racer_info_gaps)
    if layout_field_span(layouts["RacerInfo"], "ai_tuning_") != RACER_INFO_UNNAMED_TUNING:
        raise SystemExit("RacerInfo ai_tuning_* fields are no longer the neutral 0x40..0x58 span")

    state = json.loads(args.state.read_text(encoding="utf-8"))
    module_base = int(state["module_base"])

    def rel(ida_va: int) -> int:
        return module_base + (ida_va - IDA_IMAGE_BASE)

    racers = state["instances"]["racers"]
    infos = state["instances"]["racer_info"]
    agents = state["instances"]["racer_agents"]
    poses = state["instances"]["camera_pose"]
    table = state["pointer_arrays"]["racer_table"]
    by_slot = state["pointer_arrays"]["racer_by_slot"]
    camera_slots = state["pointer_arrays"]["camera_slots"]
    camera_targets = state["pointer_arrays"]["camera_targets"]
    override_slots = state["arrays"]["camera_override_slots"]

    if len(racers) != 8 or len(infos) != 8 or len(agents) != 8:
        raise SystemExit(
            f"expected 8 records, got racers={len(racers)} info={len(infos)} agents={len(agents)}"
        )
    if len(table) != 8 or len(by_slot) != 8 or table != by_slot:
        raise SystemExit("racer_table and racer_by_slot must be identical 8-entry tables")
    if any(p is None for p in table):
        raise SystemExit("racer_table has a null slot")
    if len(poses) != 1 or poses[0] is None:
        raise SystemExit("expected one non-null camera_pose singleton")
    pose = poses[0]
    pose_va = camera_slots[0]
    if pose_va is None or len(camera_slots) != 2:
        raise SystemExit("camera_slots must be [pose, null]")
    if len(override_slots) != 2 or any(v != 0 for v in override_slots):
        raise SystemExit("camera_override_slots changed from [0, 0]")
    target0_va = table[0]
    if camera_targets[0] != target0_va or camera_targets[1] is not None:
        raise SystemExit(f"camera_targets changed: {camera_targets}")
    if pose["target0"] != target0_va or pose["target1"] != target0_va:
        raise SystemExit("camera pose target0/target1 are not racer0")
    if pose["kind"] != 2 or pose["slot"] != 0:
        raise SystemExit(f"unexpected active camera kind/slot {pose['kind']}/{pose['slot']}")
    expected_pose_va = rel(CAMERA_TABLE_BASE_VA + CAMERA_KIND_STRIDE * pose["kind"] + CAMERA_SLOT_STRIDE * pose["slot"])
    if pose_va != expected_pose_va:
        raise SystemExit(
            f"camera pose VA 0x{pose_va:08X} != table formula 0x{expected_pose_va:08X}"
        )

    node_count = int(state["scalars"]["track.node_count"])
    reader = DumpReader(args.dump)
    out = args.out_dir
    (out / "raw").mkdir(parents=True, exist_ok=True)

    racer_info_raws = []
    agent_raws = []
    racer_raws = []
    records = []
    edges = []
    nodes = []

    def add_edge(kind, source, source_va, field, field_offset, target, target_va, **extra):
        edge = {
            "kind": kind,
            "from": source,
            "from_va": source_va,
            "field": field,
            "field_offset": field_offset,
            "to": target,
            "to_va": target_va,
        }
        edge.update(extra)
        edges.append(edge)

    for i, racer_va in enumerate(table):
        racer = racers[i]
        info_va = int(racer["info_ptr"])
        agent_va = int(racer["agent_ptr"])
        expected_info_va = rel(0x7C4D64) + i * RACER_INFO_SIZE
        expected_agent_va = rel(0x5CB588) + i * AGENT_SIZE
        if info_va != expected_info_va:
            raise SystemExit(f"racer[{i}].info_ptr 0x{info_va:08X} != static RacerInfo 0x{expected_info_va:08X}")
        if agent_va != expected_agent_va:
            raise SystemExit(f"racer[{i}].agent_ptr 0x{agent_va:08X} != static AgentBlock 0x{expected_agent_va:08X}")

        racer_raw = reader.read_va(racer_va, RACER_STRIDE)
        info_raw = reader.read_va(info_va, RACER_INFO_SIZE)
        agent_raw = reader.read_va(agent_va, AGENT_SIZE)
        racer_info_raws.append(info_raw)
        agent_raws.append(agent_raw)
        racer_raws.append(racer_raw)

        # Re-read every linked field from bytes, not from the JSON value.
        raw_road_node = u32(racer_raw, 0xF8)
        raw_prev_node = u32(racer_raw, 0x224)
        raw_grid_slot = u32(racer_raw, 0x1E8)
        raw_info_ptr = u32(racer_raw, 0x218)
        raw_agent_ptr = u32(racer_raw, 0x5B4)
        if raw_info_ptr != info_va or raw_agent_ptr != agent_va:
            raise SystemExit(f"racer[{i}] raw info/agent pointers disagree with state.json")
        if raw_road_node != racer["road_node"] or raw_prev_node != racer["prev_road_node"]:
            raise SystemExit(f"racer[{i}] raw road nodes disagree with state.json")
        if raw_grid_slot != racer["grid_slot"] or raw_grid_slot != i:
            raise SystemExit(f"racer[{i}] raw grid_slot {raw_grid_slot} is not {i}")
        if raw_road_node != 1065 + 3 * i or raw_prev_node != raw_road_node:
            raise SystemExit(f"racer[{i}] road node pair changed from the pairfinal grid pattern")
        if raw_road_node >= node_count or raw_prev_node >= node_count:
            raise SystemExit(f"racer[{i}] road node outside track.node_count {node_count}")

        name_raw = decode_name(info_raw[:16])
        raw_roster = u32(info_raw, 0x1C)
        raw_tuning = struct.unpack_from("<7f", info_raw, 0x3C)
        if name_raw != infos[i]["name"]:
            raise SystemExit(f"racer_info[{i}] name drift: {name_raw!r} vs {infos[i]['name']!r}")
        if raw_roster != int(infos[i]["roster_flags"]):
            raise SystemExit(f"racer_info[{i}] roster_flags drift: {raw_roster} vs {infos[i]['roster_flags']}")
        if struct.unpack_from("<I", info_raw, 0x20)[0] != int(infos[i]["driver_control_flag"]):
            raise SystemExit(f"racer_info[{i}] driver_control_flag drift")
        if u32(agent_raw, 0x10) != racer_va:
            raise SystemExit(f"agent[{i}]+0x10 owner is not racer[{i}]")
        if u32(agent_raw, 0x10) != int(agents[i]["owner_racer"]):
            raise SystemExit(f"agent[{i}].owner_racer disagrees with state.json")
        if u32(agent_raw, 0x64) != int(agents[i]["selected_follower"]):
            raise SystemExit(f"agent[{i}].selected_follower disagrees with state.json")
        if u32(agent_raw, 0x38) != int(agents[i]["eligible_tick"]):
            raise SystemExit(f"agent[{i}].eligible_tick disagrees with state.json")

        # RacerInfo 0x24/0x30 are named in the YAML (driver_profile_flag_0x24 /
        # driver_profile_word_0x30, inferred); both are 0 in pairfinal.  Keep the
        # data assertion so a non-zero value becomes visible.
        if u32(info_raw, 0x24) != 0 or u32(info_raw, 0x30) != 0:
            raise SystemExit(f"racer_info[{i}] driver_profile 0x24/0x30 changed from 0 in pairfinal")

        name = infos[i]["name"]
        nodes.append(
            {
                "id": f"racer[{i}]",
                "kind": "Racer",
                "va": racer_va,
                "grid_slot": raw_grid_slot,
                "road_node": raw_road_node,
                "prev_road_node": raw_prev_node,
                "info_ptr": raw_info_ptr,
                "agent_ptr": raw_agent_ptr,
                "rank": racer["rank"],
                "roster_flags": raw_roster,
            }
        )
        nodes.append(
            {
                "id": f"racer_info[{i}]",
                "kind": "RacerInfo",
                "va": info_va,
                "name": name_raw,
                "roster_flags": raw_roster,
                "ai_torque_scale": raw_tuning[0],
                "driver_profile_flag_0x24": u32(info_raw, 0x24),
                "driver_profile_word_0x30": u32(info_raw, 0x30),
                "unnamed_tuning_0x40_0x54": list(raw_tuning[1:]),
            }
        )
        nodes.append(
            {
                "id": f"agent_block[{i}]",
                "kind": "AgentBlock",
                "va": agent_va,
                "owner_racer": u32(agent_raw, 0x10),
                "eligible_tick": u32(agent_raw, 0x38),
                "follower_count": u32(agent_raw, 0x3C),
                "selected_follower": u32(agent_raw, 0x64),
            }
        )

        add_edge(
            "pointer_table.racer_table", "global.racer_table", rel(RACER_TABLE_VA) + 4 * i,
            f"table[{i}]", 0, f"racer[{i}]", racer_va, value=racer_va,
        )
        add_edge(
            "pointer_table.racer_by_slot", "global.racer_by_slot", rel(RACER_BY_SLOT_VA) + 4 * i,
            f"by_slot[{i}]", 0, f"racer[{i}]", racer_va, value=racer_va,
        )
        add_edge(
            "racer.info_ptr", f"racer[{i}]", racer_va, "info_ptr", 0x218,
            f"racer_info[{i}]", info_va, value=info_va,
        )
        add_edge(
            "racer.agent_ptr", f"racer[{i}]", racer_va, "agent_ptr", 0x5B4,
            f"agent_block[{i}]", agent_va, value=agent_va,
        )
        add_edge(
            "agent_block.owner_racer", f"agent_block[{i}]", agent_va, "owner_racer", 0x10,
            f"racer[{i}]", racer_va, value=racer_va,
        )
        add_edge(
            "racer.road_node", f"racer[{i}]", racer_va, "road_node", 0xF8,
            f"road_node[{raw_road_node}]", None, value=raw_road_node,
            target_kind="logical_road_node_index",
        )
        add_edge(
            "racer.prev_road_node", f"racer[{i}]", racer_va, "prev_road_node", 0x224,
            f"road_node[{raw_prev_node}]", None, value=raw_prev_node,
            target_kind="logical_road_node_index",
        )
        records.append(
            {
                "index": i,
                "name": name_raw,
                "racer_va": racer_va,
                "racer_info_va": info_va,
                "agent_block_va": agent_va,
                "camera_pose_va": pose_va,
                "camera_target0_va": target0_va,
                "camera_target1_va": target0_va,
                "racer_road_node": raw_road_node,
                "camera_road_node": int(pose["road_node"]),
                "racer_sha256": sha256(racer_raw),
                "racer_info_sha256": sha256(info_raw),
                "agent_block_sha256": sha256(agent_raw),
            }
        )

    # Logical road-node nodes (distinct values referenced by the eight racers).
    for road_node in sorted({int(r["road_node"]) for r in racers} | {int(pose["road_node"])}):
        nodes.append({"id": f"road_node[{road_node}]", "kind": "logical_road_node_index", "va": None, "value": road_node})

    if int(pose["road_node"]) != int(racers[0]["road_node"]):
        raise SystemExit("camera road_node != racer0 road_node")
    if int(pose["road_node_override"]) != -1:
        raise SystemExit("camera road_node_override changed from -1")

    pose_raw = reader.read_va(pose_va, CAMERA_POSE_SIZE)
    if u32(pose_raw, 0x00) != pose["kind"] or u32(pose_raw, 0x0C) != pose["slot"]:
        raise SystemExit("camera pose raw kind/slot disagreement")
    if u32(pose_raw, 0x04) != target0_va or u32(pose_raw, 0x08) != target0_va:
        raise SystemExit("camera pose raw target0/target1 disagreement")
    if u32(pose_raw, 0x78) != int(pose["road_node"]):
        raise SystemExit("camera pose raw road_node disagreement")
    if i32(pose_raw, 0xC8) != int(pose["road_node_override"]):
        raise SystemExit("camera pose raw road_node_override disagreement")
    if u32(pose_raw, 0x170) != int(pose["blend_target_kind"]):
        raise SystemExit("camera pose raw blend_target_kind disagreement")

    nodes.append(
        {
            "id": "camera_pose[0]",
            "kind": "CameraPose",
            "va": pose_va,
            "camera_kind": pose["kind"],
            "slot": pose["slot"],
            "target0": u32(pose_raw, 0x04),
            "target1": u32(pose_raw, 0x08),
            "road_node": u32(pose_raw, 0x78),
            "road_node_override": i32(pose_raw, 0xC8),
            "blend_target_kind": u32(pose_raw, 0x170),
        }
    )

    add_edge(
        "pointer_table.camera_slots", "global.camera_slots", rel(CAMERA_SLOTS_VA),
        "slots[0]", 0, "camera_pose[0]", pose_va, value=pose_va,
    )
    add_edge(
        "pointer_table.camera_targets", "global.camera_targets", rel(CAMERA_TARGETS_VA),
        "targets[0]", 0, "racer[0]", target0_va, value=target0_va,
    )
    add_edge(
        "camera_pose.target0", "camera_pose[0]", pose_va, "target0", 0x04,
        "racer[0]", int(pose["target0"]), value=int(pose["target0"]),
    )
    add_edge(
        "camera_pose.target1", "camera_pose[0]", pose_va, "target1", 0x08,
        "racer[0]", int(pose["target1"]), value=int(pose["target1"]),
    )
    add_edge(
        "camera_pose.road_node", "camera_pose[0]", pose_va, "road_node", 0x78,
        f"road_node[{int(pose['road_node'])}]", None, value=int(pose["road_node"]),
        target_kind="logical_road_node_index",
    )

    reader.close()

    # ---- raw BIN bundles for the intentionally unnamed intervals ----------
    artifacts = []

    def add_artifact(relpath: str, blob: bytes, description: str, **extra):
        p = out / relpath
        p.write_bytes(blob)
        art = {
            "path": relpath,
            "bytes": len(blob),
            "sha256": sha256(blob),
            "description": description,
        }
        art.update(extra)
        artifacts.append(art)

    add_artifact(
        "raw/camera_pose.bin", pose_raw,
        f"full raw CameraPose object 0x{CAMERA_POSE_SIZE:X} B at 0x{pose_va:08X}",
        layout="CameraPose", records=1, record_bytes=CAMERA_POSE_SIZE, record_stride=CAMERA_POSE_SIZE,
    )
    add_artifact(
        "raw/camera_pose_tail_0x100_0x190.bin", pose_raw[0x100:0x190],
        "raw CameraPose tail 0x100..0x190 (includes the named 0x100-era fields and block 0x164..0x190)",
        layout="CameraPose", records=1, record_bytes=0x90, offset_in_record=0x100,
    )

    cam_gap_parts = []
    cam_gap_manifest = []
    for start, end in camera_pose_gaps:
        part = pose_raw[start:end]
        cam_gap_parts.append(part)
        cam_gap_manifest.append(
            {
                "name": f"camera_pose_unknown_0x{start:03X}_0x{end:03X}",
                "offset": start,
                "end": end,
                "bytes": len(part),
                "sha256": sha256(part),
                "values_u32_hex": [f"0x{u32(pose_raw, o):08X}" for o in range(start, end, 4)]
                if (end - start) % 4 == 0
                else [],
                "has_named_field": False,
            }
        )
    cam_gap_blob = b"".join(cam_gap_parts)
    add_artifact(
        "raw/camera_pose_unknown_gaps.bin", cam_gap_blob,
        "concatenation of the unnamed CameraPose byte intervals, ascending offset order",
        layout="CameraPose",
        extents=[[s, e] for s, e in camera_pose_gaps],
        logical_layout_order=True,
        gaps_from="docs/memory_symbols.yaml layouts.CameraPose.fields",
    )
    if len(cam_gap_blob) != sum(e - s for s, e in camera_pose_gaps):
        raise SystemExit(f"camera unknown gaps bundle is {len(cam_gap_blob)} B, gap list disagrees")

    info_all = b"".join(racer_info_raws)
    add_artifact(
        "raw/racer_info.bin", info_all,
        f"full raw RacerInfo array, 8 x 0x{RACER_INFO_SIZE:X} B (matches objects/bin/racer_info.bin)",
        layout="RacerInfo", records=8, record_bytes=RACER_INFO_SIZE, record_stride=RACER_INFO_SIZE,
    )
    if len(info_all) != 8 * RACER_INFO_SIZE:
        raise SystemExit("racer_info full raw length drift")
    objects_info = out.parent / "objects" / "bin" / "racer_info.bin"
    objects_match = None
    if objects_info.is_file():
        objects_bytes = objects_info.read_bytes()
        objects_match = objects_bytes == info_all
        if not objects_match:
            raise SystemExit("raw RacerInfo bytes disagree with objects/bin/racer_info.bin")

    info_unknown_parts = []
    info_unknown_manifest = []
    for i, raw in enumerate(racer_info_raws):
        for start, end in racer_info_gaps:
            part = raw[start:end]
            info_unknown_parts.append(part)
            info_unknown_manifest.append(
                {
                    "record": i,
                    "offset": start,
                    "end": end,
                    "bytes": len(part),
                    "sha256": sha256(part),
                    # all zero in pairfinal; print as u32 so a future dump
                    # that uses these fields is immediately visible.
                    "value_u32": u32(raw, start),
                }
            )
    info_unknown_blob = b"".join(info_unknown_parts)
    add_artifact(
        "raw/racer_info_unknown_gaps.bin", info_unknown_blob,
        f"8 records x {racer_info_gap_bytes} B = {8 * racer_info_gap_bytes} B; "
        "layout gaps from docs/memory_symbols.yaml (none since R678)",
        layout="RacerInfo", records=8, record_bytes=racer_info_gap_bytes,
        record_stride=racer_info_gap_bytes,
        extents=[[s, e] for s, e in racer_info_gaps],
        gaps_from="docs/memory_symbols.yaml layouts.RacerInfo.fields",
    )
    if len(info_unknown_blob) != 8 * racer_info_gap_bytes:
        raise SystemExit("racer_info unknown bundle length drift")

    tuning_blob = b"".join(raw[slice(*RACER_INFO_UNNAMED_TUNING)] for raw in racer_info_raws)
    add_artifact(
        "raw/racer_info_unnamed_tuning_0x40_0x58.bin", tuning_blob,
        "8 records x 6 raw f32 at 0x40..0x58 (ai_tuning_* names are neutral placeholders, semantics UNKNOWN)",
        layout="RacerInfo", records=8, record_bytes=0x18, record_stride=0x18,
    )
    if len(tuning_blob) != 8 * 0x18:
        raise SystemExit("racer_info tuning bundle length drift")

    # ---- NFS4REF1 packed reference table ----------------------------------
    header = REF_BIN_HEADER.pack(
        REF_BIN_MAGIC, REF_BIN_VERSION, len(records), REF_BIN_RECORD_SIZE, 0
    )
    payload = b"".join(
        REF_BIN_RECORD.pack(
            r["racer_va"],
            r["racer_info_va"],
            r["agent_block_va"],
            r["camera_pose_va"],
            r["camera_target0_va"],
            r["camera_target1_va"],
            r["racer_road_node"],
            r["camera_road_node"],
        )
        for r in records
    )
    refs_bin = header + payload
    if len(refs_bin) != REF_BIN_HEADER.size + 8 * REF_BIN_RECORD_SIZE:
        raise SystemExit("object_refs.bin length drift")
    add_artifact(
        "object_refs.bin", refs_bin,
        "NFS4REF1: 24-byte header (magic, version=1, count=8, record_size=32, reserved=0) + 8 x 32-byte records (racer, info, agent, camera, target0, target1, racer_road_node, camera_road_node)",
        format="NFS4REF1",
        header_bytes=REF_BIN_HEADER.size,
        record_bytes=REF_BIN_RECORD_SIZE,
        records=8,
    )

    invariants = {
        "racer_table_equals_racer_by_slot_all_8": True,
        "racer_to_racer_info_all_8": True,
        "racer_to_agent_block_all_8": True,
        "agent_owner_racer_backref_all_8": True,
        "camera_slot0_pose_va_is_table_formula_kind2_slot0": True,
        "camera_pose_target0_and_target1_are_racer0": True,
        "camera_targets0_is_racer0": True,
        "camera_override_slots_all_null": True,
        "camera_pose_road_node_equals_racer0_road_node_1065": True,
        "racer_road_nodes_are_1065_plus_3i_below_node_count_1087": True,
        "camera_pose_raw_fields_match_state_json": True,
        "raw_bins_written_and_sha256_recorded": True,
        "racer_info_raw_matches_objects_bin": objects_match if objects_match is not None else True,
    }
    if not all(invariants.values()):
        raise SystemExit(f"invariant failure: {invariants}")

    counts = {
        "nodes": len(nodes),
        "edges": len(edges),
        "racers": len(records),
        "racer_to_racer_info": sum(1 for e in edges if e["kind"] == "racer.info_ptr"),
        "racer_to_agent_block": sum(1 for e in edges if e["kind"] == "racer.agent_ptr"),
        "agent_owner_racer_backrefs": sum(1 for e in edges if e["kind"] == "agent_block.owner_racer"),
        "camera_pose_target_edges": sum(1 for e in edges if e["kind"].startswith("camera_pose.target")),
        "road_node_edges": sum(1 for e in edges if "road_node" in e["kind"]),
    }
    if counts["racer_to_racer_info"] != 8 or counts["racer_to_agent_block"] != 8:
        raise SystemExit(f"cross-object refs are not all 8: {counts}")

    report = {
        "schema": 1,
        "format": "NFS4REFS1",
        "tool": "tools/memory_recon/dump_object_refs.py",
        "input": {
            "dump": args.dump.as_posix(),
            "dump_bytes": args.dump.stat().st_size,
            "dump_sha256": file_sha256(args.dump),
            "state": args.state.as_posix(),
            "module_base": f"0x{module_base:08X}",
        },
        "counts": counts,
        "invariants": invariants,
        "camera": {
            "slot": 0,
            "camera_kind": pose["kind"],
            "camera_pose_va": f"0x{pose_va:08X}",
            "expected_va_from_table_formula": f"0x{expected_pose_va:08X}",
            "target0_va": f"0x{target0_va:08X}",
            "target1_va": f"0x{target0_va:08X}",
            "road_node": int(pose["road_node"]),
            "road_node_override": int(pose["road_node_override"]),
            "blend_target_kind": int(pose["blend_target_kind"]),
            "pitch_mode": int(pose["pitch_mode"]),
            "orbit_offset_local": pose["orbit_offset_local"],
        },
        "road_node_chain": {
            "track_node_count": node_count,
            "racer_roads": [int(r["road_node"]) for r in racers],
            "racer_prev_roads": [int(r["prev_road_node"]) for r in racers],
            "camera_road": int(pose["road_node"]),
            "camera_override": int(pose["road_node_override"]),
            "note": "road_node/prev_road_node are logical node indices; no node array address is asserted here",
        },
        "unknown_raw_extents": {
            "CameraPose": {
                "stride": CAMERA_POSE_SIZE,
                "fields": len(layouts["CameraPose"]["fields"]),
                "covered_named_bytes": camera_pose_covered,
                "unknown_bytes": len(cam_gap_blob),
                "gaps": cam_gap_manifest,
                "gaps_from": "docs/memory_symbols.yaml layouts.CameraPose.fields",
            },
            "RacerInfo": {
                "stride": RACER_INFO_SIZE,
                "fields": len(layouts["RacerInfo"]["fields"]),
                "covered_named_bytes": RACER_INFO_SIZE - racer_info_gap_bytes,
                "unknown_gaps": [
                    {"offset": s, "end": e, "bytes": e - s, "all_zero_in_pairfinal": True}
                    for s, e in racer_info_gaps
                ],
                "unknown_bytes_per_record": racer_info_gap_bytes,
                "unknown_per_record_sha256": [
                    sha256(b"".join(raw[s:e] for s, e in racer_info_gaps))
                    for raw in racer_info_raws
                ],
                "gaps_from": "docs/memory_symbols.yaml layouts.RacerInfo.fields",
                "unnamed_tuning": {
                    "offset": RACER_INFO_UNNAMED_TUNING[0],
                    "end": RACER_INFO_UNNAMED_TUNING[1],
                    "bytes": RACER_INFO_UNNAMED_TUNING[1] - RACER_INFO_UNNAMED_TUNING[0],
                    "note": "neutral ai_tuning_0x40..0x54 names only; semantic parameter names remain UNKNOWN",
                },
                "per_record": info_unknown_manifest,
            },
        },
        "artifacts": artifacts,
        "nodes": nodes,
        "edges": edges,
        "records": records,
    }
    report_path = out / "object_refs.json"
    report_path.write_text(json.dumps(report, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")

    print(
        "dump_object_refs: "
        f"{counts['racer_to_racer_info']}/8 racer.info_ptr->RacerInfo, "
        f"{counts['racer_to_agent_block']}/8 racer.agent_ptr->AgentBlock, "
        f"{counts['agent_owner_racer_backrefs']}/8 agent.owner->racer; "
        f"camera slot0 kind={pose['kind']} -> racer0; road_node={pose['road_node']}; "
        f"{len(artifacts)} BIN artifacts; edge count={counts['edges']} -> {out}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
