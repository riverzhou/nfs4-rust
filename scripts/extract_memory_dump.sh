#!/usr/bin/env bash
# 阶段 1 一条命令：完整进程 dump -> JSON + BIN/PNG，带 sha256 校验清单。
#
#   bash scripts/extract_memory_dump.sh build/rdc/pairfinal.full.bin \
#        build/recon/extracted/pairfinal_phase1
#
# 只读输入 dump；输出目录（默认 build/...，gitignored）全部可重建：
#   overview.json        地址空间 ranges / modules / 内嵌 NFS4MEMJ / NFS4GST1
#   state.json           语义状态：44 scalars + 8 Racer + CameraPose（numbers only）
#   journal/             NFS4MEMJ -> manifest/events/baseline/stream.bin/220 纹理 PNG
#   extract_manifest.json 每个产物的 sha256、字节数、关键计数 + 输入 dump 摘要
set -euo pipefail
cd "$(dirname "$0")/.."

DUMP="${1:-build/rdc/pairfinal.full.bin}"
OUT="${2:-build/recon/extracted/pairfinal_phase1}"
DUMP_BASE="$(basename "$DUMP" .full.bin)"
JOURNAL_SNAPSHOT="${3:-build/recon/journals/${DUMP_BASE}.mfs}"
if [ ! -f "$DUMP" ]; then
  echo "missing dump: $DUMP" >&2
  exit 2
fi
mkdir -p "$OUT/journal"

cargo run -q -p nfs4-tools --bin dump_overview -- "$DUMP" --out "$OUT/overview.json"
cargo run -q -p nfs4-tools --bin dump_state -- "$DUMP" --out "$OUT/state.json"
python tools/memory_recon/dump_vroad.py "$DUMP" --state "$OUT/state.json" \
  --out-dir "$OUT/vroad" >/dev/null
python tools/memory_recon/dump_vroad_tail.py "$DUMP" --vroad-dir "$OUT/vroad" \
  --out-dir "$OUT/vroad_tail" --state "$OUT/state.json" >/dev/null
cargo run -q -p nfs4-tools --bin journal_extract -- "$DUMP" --out-dir "$OUT/journal"
python tools/memory_recon/journal_drawlist.py "$OUT/journal" >/dev/null
python tools/memory_recon/journal_sky_plan.py "$OUT/journal" >/dev/null
python tools/memory_recon/journal_event_plan.py "$OUT/journal" >/dev/null
python tools/memory_recon/journal_scene_overlay.py "$OUT/journal" >/dev/null
python tools/memory_recon/journal_plan_check.py "$OUT/journal"
python tools/memory_recon/dump_objects.py "$DUMP" --state "$OUT/state.json" \
  --out-dir "$OUT/objects" >/dev/null
python tools/memory_recon/dump_rng.py "$DUMP" --out "$OUT/rng.json" \
  --bin "$OUT/rng_state.bin" >/dev/null
python tools/memory_recon/dump_input.py "$DUMP" --out "$OUT/input.json" \
  --bin-dir "$OUT/input_bins" >/dev/null
python tools/memory_recon/dump_threads.py "$DUMP" --out "$OUT/threads.json" \
  --bin "$OUT/threads.bin" >/dev/null
if [ -f "$JOURNAL_SNAPSHOT" ]; then
  python tools/memory_recon/dump_coverage.py "$DUMP" \
    --journal-snapshot "$JOURNAL_SNAPSHOT" --threads-json "$OUT/threads.json" \
    --out "$OUT/coverage.json" >/dev/null
else
  python tools/memory_recon/dump_coverage.py "$DUMP" --threads-json "$OUT/threads.json" \
    --out "$OUT/coverage.json" >/dev/null
fi

python - "$DUMP" "$OUT" <<'PY'
import hashlib, json, os, sys

dump, out = sys.argv[1], sys.argv[2]

def sha(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()

def load(rel):
    with open(os.path.join(out, rel), encoding="utf-8") as f:
        return json.load(f)

overview = load("overview.json")
state = load("state.json")
journal = load(os.path.join("journal", "manifest.json"))
drawlist = load(os.path.join("journal", "drawlist.json"))
coverage = load("coverage.json")
objects = load(os.path.join("objects", "objects.json"))
rng = load("rng.json")
inputs = load("input.json")
threads = load("threads.json")
vroad = load("vroad/vroad.json")
vroad_tail = load("vroad_tail/invariants.json")

files = []
for root, _, names in os.walk(out):
    for name in names:
        p = os.path.join(root, name)
        rel = os.path.relpath(p, out).replace(os.sep, "/")
        if rel == "extract_manifest.json":
            continue
        files.append({"path": rel, "bytes": os.path.getsize(p), "sha256": sha(p)})
files.sort(key=lambda x: x["path"])

# 关键不变量（防止静默解析到别的帧/空产物）；不对数字做“调参”。
assert journal["frame"] == 1455, journal["frame"]
assert journal["draws"]["count"] == 7404, journal["draws"]
assert journal["draws"]["vertices"] == 25404, journal["draws"]
assert len(journal["textures"]["files"]) == 220, len(journal["textures"]["files"])
used_texture_slots = {t for t in drawlist["textures_used"] if t is not None}
shadow_texture_slots = {f["slot"] for f in journal["textures"]["files"]}
assert used_texture_slots <= shadow_texture_slots, sorted(used_texture_slots - shadow_texture_slots)
assert len(state["scalars"]) == 44, len(state["scalars"])
assert len(state["arrays"]["sky.palette"]) == 17
assert state["arrays"]["sky.palette"][0] == "0x00A0A0C8"
assert len(state["arrays"]["sky.ring"]) == 16
assert len(state["arrays"]["sky.band_scale"]) == 16
assert drawlist["draws_total"] == journal["draws"]["count"] == 7404
assert len(state["instances"]["racer_info"]) == 8
assert [r["name"] for r in state["instances"]["racer_info"]] == [
    "River", "Ace", "Bogey", "Scream", "Bully", "Gotcha", "Sleepy", "Wild 1"
]
assert state["instances"]["camera_pose"][0]["blend_to_kind"][17] == 1
assert state["arrays"]["camera_override_slots"] == [0, 0]
assert len(state["instances"]["fog_regions"]) == 4
assert state["instances"]["fog_regions"][1]["center_node"] == 1066
assert coverage["dump"]["bytes"] == overview["bytes"]
assert coverage["dump"]["ranges"] == overview["ranges"]
assert all(coverage["invariants"][k] for k in (
    "range_bytes_equal_file_bytes",
    "file_offsets_contiguous",
    "class_bytes_equal_file_bytes",
    "journal_bytes_equal_snapshot_bytes",
))
assert sum(coverage["bytes_by_class"].values()) == overview["bytes"]
assert objects["counts"]["racers"] == 8
assert all(objects["invariants"].values()), objects["invariants"]
assert rng["state_hex"] == "0x2ED834F2"
assert rng["next_state_hex"] == "0x375C7743"
assert rng["next_rand"] == 14172
assert rng["single_thread_crt"] and rng["owning_teb"]["tid"] == rng["ptd_tid"]
assert inputs["direct_input"]["pad_device_count"] == 1
assert inputs["direct_input"]["mouse_device_ptr"] != inputs["direct_input"]["pad_device_ptr"]
assert len(inputs["bindings"]["raw_hex"]) == 19
assert len(inputs["bindings"]["active_hex"]) == 15
assert inputs["decoded_input"]["player0_raw_hex"] == "00000000"
assert inputs["decoded_input"]["cache_player_offsets_zero_based"] == [0] * 8
assert inputs["decoded_input"]["keyboard_scan_nonzero_bytes"] == 0
assert inputs["racer0_input_fields"]["input_update_function"] == 0x512D00
assert inputs["racer0_input_fields"]["driving_update_function"] == 0x460A90
assert inputs["menu_and_ring"]["menu_bindings_count"] == 32
assert inputs["menu_and_ring"]["ring_cursor_before_increment"] == 0x123
assert inputs["menu_and_ring"]["ring_index_written"] == 4
assert inputs["menu_and_ring"]["throttle_lookup_identity"] is True
assert inputs["menu_and_ring"]["decoded_state_81A894_hex"] == "00000000"
assert threads["teb_count"] == 41
assert threads["stack_bytes_in_dump"] == 2691072
assert threads["threads_bin_bytes"] == 41 * 4096
assert len(vroad["records"]) == 1087
assert vroad["invariant_summary"]["failed"] == 0, vroad["invariant_summary"]
assert vroad["hashes"]["vroad_bin_sha256"] == (
    "ce916c26ab03a284549e817ed9d960c2d850bf0d3ce0c7e2525ebf00a1204212"
)
assert vroad_tail["passed"] == 27 and vroad_tail["failed"] == 0, vroad_tail

manifest = {
    "schema": 1,
    "tool": "scripts/extract_memory_dump.sh",
    "input": {
        "path": dump.replace(os.sep, "/"),
        "bytes": os.path.getsize(dump),
        "sha256": sha(dump),
    },
    "counts": {
        "dump_bytes": overview.get("bytes"),
        "ranges": overview["ranges"],
        "modules": overview["modules"],
        "scalars": len(state["scalars"]),
        "arrays": len(state["arrays"]),
        "sky_palette": len(state["arrays"]["sky.palette"]),
        "racers": len(state["instances"]["racers"]),
        "journal_events": journal["events_total"],
        "draw_state_tables": drawlist["state_tables"],
        "draws": journal["draws"]["count"],
        "vertices": journal["draws"]["vertices"],
        "indices": journal["draws"]["indices"],
        "textures": len(journal["textures"]["files"]),
        "texture_slots_used": len(used_texture_slots),
        "stream_bytes": journal["stream_bin"]["bytes"],
        "coverage_bytes_by_class": coverage["bytes_by_class"],
        "secondary_objects": objects["counts"],
        "dump_time_rng_state_hex": rng["state_hex"],
        "input_pad_devices": inputs["direct_input"]["pad_device_count"],
        "input_bindings_raw": len(inputs["bindings"]["raw_hex"]),
        "input_drive0_hex": inputs["decoded_input"]["player0_raw_hex"],
        "input_menu_bindings": inputs["menu_and_ring"]["menu_bindings_count"],
        "threads_teb_count": threads["teb_count"],
        "thread_stack_bytes": threads["stack_bytes_in_dump"],
        "vroad_records": len(vroad["records"]),
        "vroad_invariants_passed": vroad["invariant_summary"]["passed"],
        "vroad_tail_invariants_passed": vroad_tail["passed"],
    },
    "artifacts": files,
    "total_artifact_bytes": sum(f["bytes"] for f in files),
}
with open(os.path.join(out, "extract_manifest.json"), "w", encoding="utf-8", newline="\n") as f:
    json.dump(manifest, f, indent=2, ensure_ascii=False)
    f.write("\n")
print(json.dumps(manifest["counts"], indent=2))
print(f"artifacts: {len(files)} files, {manifest['total_artifact_bytes']} bytes")
PY
