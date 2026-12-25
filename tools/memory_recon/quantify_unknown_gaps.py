#!/usr/bin/env python3
"""Quantify uncovered bytes for every layout in docs/memory_symbols.yaml.

Usage:
    python tools/memory_recon/quantify_unknown_gaps.py [--json OUT]

Reads only docs/memory_symbols.yaml and (for SHA) already generated artifacts under
build/recon; it does not mutate the YAML or any golden.
"""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
SIZES = {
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


def sha256_file(path: Path) -> str | None:
    if not path.is_file():
        return None
    h = hashlib.sha256()
    with path.open("rb") as f:
        for block in iter(lambda: f.read(1024 * 1024), b""):
            h.update(block)
    return h.hexdigest()


def quantify_layout(name: str, layout: dict) -> dict:
    stride = int(layout["stride"])
    cov = bytearray(stride)
    unknown_types: list[str] = []
    for f in layout["fields"]:
        size = SIZES.get(f["type"])
        if size is None:
            unknown_types.append(f["type"])
            continue
        for i in range(f["offset"], min(f["offset"] + size, stride)):
            cov[i] = 1
    gaps = []
    i = 0
    while i < stride:
        if cov[i]:
            i += 1
            continue
        j = i
        while j < stride and not cov[j]:
            j += 1
        gaps.append({"start": i, "end": j, "bytes": j - i})
        i = j
    return {
        "layout": name,
        "stride": stride,
        "fields": len(layout["fields"]),
        "covered_bytes": sum(cov),
        "unknown_bytes": stride - sum(cov),
        "covered_pct": round(100.0 * sum(cov) / stride, 2),
        "gaps": gaps,
        "unknown_types": sorted(set(unknown_types)),
    }


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--json", help="optional output JSON path")
    args = ap.parse_args()
    syms = yaml.safe_load((ROOT / "docs/memory_symbols.yaml").read_text(encoding="utf-8"))
    out_layouts = [quantify_layout(n, l) for n, l in syms["layouts"].items()]
    artifacts = {
        "racer_remaining_bin": {
            "path": "build/recon/agent_round356/racer_remaining_unknown.bin",
            "bytes": (ROOT / "build/recon/agent_round356/racer_remaining_unknown.bin").stat().st_size
            if (ROOT / "build/recon/agent_round356/racer_remaining_unknown.bin").is_file()
            else None,
            "sha256": sha256_file(ROOT / "build/recon/agent_round356/racer_remaining_unknown.bin"),
        },
        "camera_pose_coverage_json": {
            "path": "build/recon/agent_round368/camera_pose_coverage.json",
            "sha256": sha256_file(ROOT / "build/recon/agent_round368/camera_pose_coverage.json"),
        },
        "pairfinal_state_json": {
            "path": "docs/data/pairfinal_state.json",
            "sha256": sha256_file(ROOT / "docs/data/pairfinal_state.json"),
        },
        "gstate_frame1435_state_json": {
            "path": "docs/data/gstate_frame1435_state.json",
            "sha256": sha256_file(ROOT / "docs/data/gstate_frame1435_state.json"),
        },
    }
    result = {"schema": "nfs4-unknown-gaps-v1", "layouts": out_layouts, "artifacts": artifacts}
    if args.json:
        Path(args.json).write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")
    for row in out_layouts:
        print(
            f"{row['layout']}: fields {row['fields']} covered {row['covered_bytes']}/{row['stride']} "
            f"({row['covered_pct']:.2f}%) unknown {row['unknown_bytes']} gaps {len(row['gaps'])}"
        )
        if row["gaps"]:
            print("  " + ", ".join(f"0x{g['start']:X}..0x{g['end']:X}({g['bytes']})" for g in row["gaps"]))
        if row["unknown_types"]:
            print("  unknown field types:", row["unknown_types"])
    print(json.dumps(artifacts, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
