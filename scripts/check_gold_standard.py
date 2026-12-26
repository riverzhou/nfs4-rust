#!/usr/bin/env python3
"""Verify the committed gold-standard frames against docs/gold_standard/manifest.json.

For every frame in the manifest this checks:
  * the PNG exists with the recorded byte size and SHA-256;
  * the PNG signature and every chunk CRC are intact, IHDR comes first and
    IEND is the last chunk with no trailing bytes;
  * IHDR width, height, bit depth, colour type and interlace match the manifest.

It also checks that docs/gold_standard/ contains exactly the manifest's PNGs
(no stray/renamed frames) and no RenderDoc captures in this directory. The RDC
captures themselves are committed (user-authorized 2026-12-26) under
build/recon/round725/run{451,640}/capture/same_run.rdc and are recorded by
size/sha256 in the manifest.

Run from anywhere; paths resolve from this script's repository:
    python scripts/check_gold_standard.py
"""

from __future__ import annotations

import hashlib
import json
import struct
import sys
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
MANIFEST = ROOT / "docs" / "gold_standard" / "manifest.json"
PNG_SIGNATURE = b"\x89PNG\r\n\x1a\n"
# PNG IHDR colour type 6 = RGBA, interlace 0 = none.
EXPECTED_BIT_DEPTH = 8
EXPECTED_COLOUR_TYPE = 6
EXPECTED_INTERLACE = 0


def png_chunks(data: bytes):
    """Yield (type, payload) after validating signature, lengths and CRCs."""
    if data[:8] != PNG_SIGNATURE:
        raise ValueError("bad PNG signature")
    index = 8
    saw_iend = False
    while index < len(data):
        if index + 8 > len(data):
            raise ValueError("truncated chunk header")
        length = struct.unpack(">I", data[index : index + 4])[0]
        kind = data[index + 4 : index + 8]
        end = index + 12 + length
        if end > len(data):
            raise ValueError(f"truncated {kind!r} chunk")
        payload = data[index + 8 : index + 8 + length]
        crc = struct.unpack(">I", data[index + 8 + length : end])[0]
        if crc != zlib.crc32(kind + payload) & 0xFFFFFFFF:
            raise ValueError(f"CRC mismatch in {kind!r} chunk")
        yield kind, payload
        index = end
        if kind == b"IEND":
            saw_iend = True
            break
    if not saw_iend:
        raise ValueError("missing IEND chunk")
    if index != len(data):
        raise ValueError("trailing bytes after IEND")


def main() -> int:
    manifest = json.loads(MANIFEST.read_text(encoding="utf-8"))
    frames = manifest["frames"]
    errors: list[str] = []
    seen_files: set[str] = set()
    total_bytes = 0

    for frame in frames:
        rel = frame["file"]
        if rel in seen_files:
            errors.append(f"{rel}: listed twice in manifest")
        seen_files.add(rel)
        path = ROOT / rel
        if not path.is_file():
            errors.append(f"{rel}: missing (expected {frame['bytes']} B)")
            continue
        data = path.read_bytes()
        total_bytes += len(data)

        if len(data) != frame["bytes"]:
            errors.append(f"{rel}: {len(data)} B != manifest {frame['bytes']} B")
        digest = hashlib.sha256(data).hexdigest()
        if digest != frame["sha256"]:
            errors.append(f"{rel}: sha256 {digest} != manifest {frame['sha256']}")

        try:
            chunks = list(png_chunks(data))
        except ValueError as exc:
            errors.append(f"{rel}: {exc}")
            continue
        if chunks[0][0] != b"IHDR" or len(chunks[0][1]) != 13:
            errors.append(f"{rel}: first chunk is not a 13-byte IHDR")
            continue
        width, height, bit_depth, colour_type, compression, filtering, interlace = (
            struct.unpack(">IIBBBBB", chunks[0][1])
        )
        if (width, height) != (frame["width"], frame["height"]):
            errors.append(
                f"{rel}: IHDR {width}x{height} != manifest "
                f"{frame['width']}x{frame['height']}"
            )
        if bit_depth != EXPECTED_BIT_DEPTH or colour_type != EXPECTED_COLOUR_TYPE:
            errors.append(
                f"{rel}: IHDR bit_depth/colour_type {bit_depth}/{colour_type} "
                f"!= {EXPECTED_BIT_DEPTH}/{EXPECTED_COLOUR_TYPE} (8-bit RGBA)"
            )
        if interlace != EXPECTED_INTERLACE:
            errors.append(f"{rel}: IHDR interlace {interlace} != 0 (non-interlaced)")
        if compression != 0 or filtering != 0:
            errors.append(f"{rel}: unexpected PNG compression/filter method")
        if chunks[-1][0] != b"IEND":
            errors.append(f"{rel}: IEND is not the final chunk")

    if total_bytes != manifest["storage"]["total_png_bytes"]:
        errors.append(
            f"sum of PNG bytes {total_bytes} != manifest storage.total_png_bytes "
            f"{manifest['storage']['total_png_bytes']}"
        )

    gold_dir = ROOT / "docs" / "gold_standard"
    on_disk = {p.name for p in gold_dir.glob("*.png")}
    expected = {Path(rel).name for rel in seen_files}
    for extra in sorted(on_disk - expected):
        errors.append(f"docs/gold_standard/{extra}: PNG not listed in manifest")
    for missing in sorted(expected - on_disk):
        errors.append(f"docs/gold_standard/{missing}: manifest PNG missing on disk")
    for rdc in sorted(gold_dir.glob("*.rdc")):
        errors.append(
            f"docs/gold_standard/{rdc.name}: RDC captures belong under "
            "build/recon/round725/ (committed 2026-12-26), not docs/gold_standard/"
        )

    if errors:
        print(f"gold standard check FAILED ({len(errors)} error(s)):")
        for error in errors:
            print("  " + error)
        return 1

    print(
        f"gold standard OK: {len(frames)} frames, {total_bytes:,} B, "
        "sha256 + PNG CRC + IHDR match manifest; no RDC in docs/gold_standard (RDC under build/recon/round725/)"
    )
    for frame in frames:
        print(
            f"  {frame['file']}: {frame['width']}x{frame['height']} "
            f"tick={frame['tick']} {frame['bytes']:,} B {frame['sha256']}"
        )
    return 0


if __name__ == "__main__":
    sys.exit(main())
