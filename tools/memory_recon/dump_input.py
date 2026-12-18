#!/usr/bin/env python3
"""Extract the race input chain discovered in pairfinal (stage-1 correction).

Key corrections against the old MEMORY_MAP:
  * 0x689440 is the DirectInput *mouse* device (DIMOUSESTATE; format 16 B),
    while the only enumerated joystick-class device is at 0x689448[0]
    (DIJOYSTATE, 80 B state, 132 B runtime block at 0x682B84).
  * control.qfs is an FSH UI sprite atlas, not the driving key map.
  * keyboard driving state is Win32 scan-key bytes at 0x5C3AD0[128].
  * sub_4DF090 writes the decoded per-player 4-byte input at 0x81AC38;
    sub_5211F0/sub_521520 ring it through 0x8554D0 / 0x8554B0;
    racer0+0x44C/0x44D/0x44E and +0x460/... hold the applied request values.

Output JSON + bit-exact BIN slices go under gitignored build/. Addresses are
4.50 IDA VAs; global reads are relocated by the nfs4.exe module base.

Usage:
  python tools/memory_recon/dump_input.py build/rdc/pairfinal.full.bin \
      --out build/recon/extracted/pairfinal_phase1/input.json \
      --bin-dir build/recon/extracted/pairfinal_phase1/input_bins
"""
from __future__ import annotations

import argparse
import hashlib
import json
import mmap
import struct
from pathlib import Path


def find_sidecar(dump: Path, suffix: str) -> Path:
    for p in (Path(str(dump) + suffix), dump.with_suffix(suffix)):
        if p.is_file():
            return p
    raise SystemExit(f"missing {suffix} sidecar for {dump}")


class Reader:
    def __init__(self, dump: Path):
        self._f = dump.open("rb")
        self._mm = mmap.mmap(self._f.fileno(), 0, access=mmap.ACCESS_READ)
        self.ranges = sorted(
            (int(r["start"]), int(r["end"]), int(r["offset"]))
            for r in json.loads(find_sidecar(dump, ".ranges.json").read_text())
        )

    def read(self, va: int, n: int) -> bytes:
        for start, end, off in self.ranges:
            if start <= va and va + n <= end:
                p = off + (va - start)
                return self._mm[p : p + n]
        raise SystemExit(f"unmapped read 0x{va:08X}+0x{n:X}")

    def u32(self, va: int) -> int:
        return struct.unpack("<I", self.read(va, 4))[0]

    def u8(self, va: int) -> int:
        return self.read(va, 1)[0]

    def i8(self, va: int) -> int:
        return struct.unpack("<b", self.read(va, 1))[0]

    def i32(self, va: int) -> int:
        return struct.unpack("<i", self.read(va, 4))[0]

    def f32(self, va: int) -> float:
        return struct.unpack("<f", self.read(va, 4))[0]

    def close(self) -> None:
        self._mm.close()
        self._f.close()


def sha(b: bytes) -> str:
    return hashlib.sha256(b).hexdigest()


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("dump", type=Path)
    ap.add_argument("--out", type=Path, required=True)
    ap.add_argument("--bin-dir", type=Path, default=None)
    args = ap.parse_args()

    modules = json.loads(find_sidecar(args.dump, ".modules.json").read_text())
    bases = [int(m["base"]) for m in modules if m["name"].lower() == "nfs4.exe"]
    if not bases:
        raise SystemExit("nfs4.exe not in modules sidecar")
    base = min(bases)
    r = Reader(args.dump)

    def rel(ida: int) -> int:
        return base + (ida - 0x400000)

    # Raw BIN slices retained for byte-exact re-checks.
    driver_inputs = r.read(0x81AC38, 8)  # player 0 + player 1, 4 B each
    input_cache = r.read(rel(0x8554B0), 32)  # 8 players x 4 B
    keyboard = r.read(rel(0x5C3AD0), 128)
    edges = r.read(rel(0x81AC40), 128)
    bindings_raw = r.read(rel(0x7C4724), 19 * 4)
    bindings_active = r.read(rel(0x81AAC0), 15 * 4)
    menu_bindings = r.read(rel(0x81AB38), 32 * 4)
    menu_ring = r.read(rel(0x81A8A0), 32 * 4)
    throttle_lookup = r.read(rel(0x81A9C0), 256)
    decoded_state = r.read(rel(0x81A894), 4)
    ring_cursor = r.u32(rel(0x81A9B8))
    stick_bits = r.u32(rel(0x682B80))
    pad_state = r.read(0x682B84, 132)
    pad_desc = r.read(0x7C3E88, 136)
    di_format = r.read(0x589CE0, 24)

    def decode_drive(blob: bytes) -> dict:
        steer_s8, throttle, brake, flags = struct.unpack("<bBBB", blob)
        return {
            "steer_s8": steer_s8,
            "throttle_u8": throttle,
            "brake_u8": brake,
            "flags_u8": flags,
            "gear_select_low4": flags & 0xF,
            "handbrake_bit4": bool(flags & 0x10),
            "bit5": bool(flags & 0x20),
        }

    mouse_ptr = r.u32(rel(0x689440))
    root_ptr = r.u32(rel(0x68943C))
    pad_ptr = r.u32(rel(0x689448))
    pad_count = r.u32(rel(0x689DAC))
    pad_count2 = r.u32(rel(0x7C471C))
    if pad_count != 1 or pad_count2 != 1:
        raise SystemExit(f"expected one enumerated pad device, got {pad_count}/{pad_count2}")
    if mouse_ptr == pad_ptr or pad_ptr == 0 or mouse_ptr == 0:
        raise SystemExit("DirectInput mouse/pad device pointers are not distinct")
    pad_vtable = r.u32(pad_ptr)
    mouse_vtable = r.u32(mouse_ptr)

    desc_words = struct.unpack("<34I", pad_desc)
    name_bytes = pad_desc[4:68].split(b"\0", 1)[0]
    try:
        pad_name = name_bytes.decode("ascii")
    except UnicodeDecodeError:
        pad_name = ""
    di_fields = struct.unpack("<6I", di_format)
    if di_fields != (24, 16, 1, 80, 44, 0x589A20):
        raise SystemExit(f"unexpected DIDEVIOCONFIG/DataFormat header: {di_fields}")
    if pad_state[:24] != struct.pack("<6I", *([32767] * 6)):
        raise SystemExit("walked joystick axes are not six centred 32767 values")
    if len(bindings_raw) != 76 or len(bindings_active) != 60:
        raise SystemExit("binding-table size mismatch")
    raw_bindings = list(struct.unpack("<19I", bindings_raw))
    active_bindings = list(struct.unpack("<15I", bindings_active))
    expected_raw = [
        0x80FF01, 0x7F0001, 0x17F0001, 0x180FF01, 0x2, 0x202, 0x302, 0x102,
        0x402, 0x42003004, 0x502, 0x602, 0x702, 0x2C003304, 0x2E003404,
        0x4E003104, 0x57001104, 0x4A002404, 0x4B002504,
    ]
    if raw_bindings != expected_raw:
        raise SystemExit("binding table differs from the decoded 4.50 pairfinal table")
    if active_bindings != [
        0x7F0001, 0x80FF01, 0x17F0001, 0x180FF01, 0x2, 0x402,
        0x4E003104, 0x502, 0x202, 0x302, 0x702, 0x602, 0x57001104,
        0x4A002404, 0x4B002504,
    ]:
        raise SystemExit("active reordered binding table mismatch")
    if len(menu_bindings) != 128 or len(menu_ring) != 128 or len(throttle_lookup) != 256:
        raise SystemExit("menu ring/throttle lookup size mismatch")

    # Racer0's per-racer input fields (layout evidence: sub_460A90/sub_4FEB60/sub_500F20).
    racer0 = int(r.u32(0x661AC8))
    fields = {
        "racer0_va": racer0,
        "player_index_i32": r.i32(racer0 + 0x1EC),
        "input_update_function": r.u32(racer0 + 0x584),
        "driving_update_function": r.u32(racer0 + 0x588),
        "throttle_request_u8": r.u8(racer0 + 0x44C),
        "brake_request_u8": r.u8(racer0 + 0x44D),
        "requested_gear_u8": r.u8(racer0 + 0x44E),
        "throttle_input_u8": r.u8(racer0 + 0x450),
        "brake_input_u8": r.u8(racer0 + 0x451),
        "previous_gear_u8": r.u8(racer0 + 0x452),
        "current_gear_u8": r.u8(racer0 + 0x453),
        "requested_steering_s32": r.i32(racer0 + 0x460),
        "smoothed_steering_s32": r.i32(racer0 + 0x464),
        "steering_accumulator_u32": r.u32(racer0 + 0x468),
        "steering_magnitude_f32": r.f32(racer0 + 0x548),
        "brake_amount_f32": r.f32(racer0 + 0x54C),
        "throttle_amount_f32": r.f32(racer0 + 0x550),
    }
    if fields["input_update_function"] != 0x512D00 or fields["driving_update_function"] != 0x460A90:
        raise SystemExit("racer0 player/AI update function pointers differ from expected")
    if fields["player_index_i32"] != 0:
        raise SystemExit("racer0 is not player-controlled in this snapshot")
    if abs(fields["steering_magnitude_f32"] - 1.0 / 128.0) > 1e-7:
        raise SystemExit("steering_magnitude is not the expected (|steer+1|/128)=1/128")

    artifacts = []

    def put(name: str, blob: bytes) -> None:
        p = out_bin / name
        p.write_bytes(blob)
        artifacts.append({"path": name, "bytes": len(blob), "sha256": sha(blob)})

    out_bin = args.bin_dir if args.bin_dir is not None else args.out.parent / "input_bins"
    out_bin.mkdir(parents=True, exist_ok=True)
    put("driver_inputs.bin", driver_inputs)
    put("input_cache.bin", input_cache)
    put("keyboard_scan.bin", keyboard)
    put("keyboard_edges.bin", edges)
    put("bindings_raw.bin", bindings_raw)
    put("bindings_active.bin", bindings_active)
    put("menu_bindings.bin", menu_bindings)
    put("menu_ring.bin", menu_ring)
    put("throttle_lookup.bin", throttle_lookup)
    put("pad_state.bin", pad_state)
    put("pad_descriptor.bin", pad_desc)
    put("dinput_dataformat.bin", di_format)

    report = {
        "schema": 1,
        "format": "NFS4INPUT1",
        "tool": "tools/memory_recon/dump_input.py",
        "scope": "pairfinal dump-time snapshot; zero inputs are a static grid sample, non-zero transitions not yet sampled",
        "module_base": f"0x{base:08X}",
        "direct_input": {
            "root_idirectinput_va": f"0x{rel(0x68943C):08X}",
            "root_idirectinput_ptr": f"0x{root_ptr:08X}",
            "mouse_device_ptr": f"0x{mouse_ptr:08X}",
            "mouse_device_vtable": f"0x{mouse_vtable:08X}",
            "pad_device_count": pad_count,
            "pad_device_ptr": f"0x{pad_ptr:08X}",
            "pad_device_vtable": f"0x{pad_vtable:08X}",
            "pad_device_name": pad_name,
            "pad_axes": list(struct.unpack("<8i", pad_state[0x50:0x70])),
            "pad_descriptor_flags": desc_words[0],
            "pad_button_bitmap": desc_words[14],
            "pad_pov_bitmap": desc_words[15],
            "pad_axis_bitmap": desc_words[16],
            "pad_descriptor_unknown_0x44": desc_words[17],
            "runtime_masks": {
                "buttons": f"0x{r.u32(rel(0x689564)):08X}",
                "pov": f"0x{r.u32(rel(0x689568)):08X}",
                "axes": f"0x{r.u32(rel(0x68956C)):08X}",
            },
            "dinput_dataformat_tuple": list(di_fields),
            "dinput_dataformat_note": "24,16,1,80,44,0x589A20 -> DIJOYSTATE (not a 256-byte keyboard format)",
            "device_state_block_bytes": 132,
            "codec": "GetDeviceState(dev,80,buf); buf+80 holds six copied axes; buf+28 button mask; buf+29..32 POV indices",
        },
        "decoded_input": {
            "player0_va": f"0x{rel(0x81AC38):08X}",
            "player0_raw_hex": driver_inputs[:4].hex(),
            "player0": decode_drive(driver_inputs[:4]),
            "player1": decode_drive(driver_inputs[4:8]),
            "cache_va": f"0x{rel(0x8554B0):08X}",
            "cache_player_offsets_zero_based": list(struct.unpack("<8I", input_cache)),
            "keyboard_scan_nonzero_bytes": sum(1 for b in keyboard if b),
            "keyboard_edges_nonzero_bytes": sum(1 for b in edges if b),
        },
        "bindings": {
            "raw_va": f"0x{rel(0x7C4724):08X}",
            "raw_count": len(raw_bindings),
            "raw_hex": [f"0x{x:08X}" for x in raw_bindings],
            "active_va": f"0x{rel(0x81AAC0):08X}",
            "active_count": len(active_bindings),
            "active_hex": [f"0x{x:08X}" for x in active_bindings],
            "encoding": "low8 kind (1 axis, 2 button, 3 POV, 4 keyboard, 5 menu); bit16-23/bit8-15 axis thresholds; bits24-27 axis; bits28-31 device",
            "evaluator_table_va": "0x5B2B78",
            "evaluators": {"1": "sub_466B00 axis", "2": "sub_466A70 button", "3": "sub_466AB0 POV", "4": "sub_466C00 keyboard scan"},
        },
        "menu_and_ring": {
            "menu_bindings_va": f"0x{rel(0x81AB38):08X}",
            "menu_bindings_count": 32,
            "menu_bindings_hex": [f"0x{x:08X}" for x in struct.unpack("<32I", menu_bindings)],
            "ring_va": f"0x{rel(0x81A8A0):08X}",
            "ring_count": 32,
            "ring_hex": [f"0x{x:08X}" for x in struct.unpack("<32I", menu_ring)],
            "ring_cursor_va": f"0x{rel(0x81A9B8):08X}",
            "ring_cursor_before_increment": ring_cursor,
            "ring_index_written": ((ring_cursor & 0xFF) + 1) & 0x1F,
            "stick_bits_va": f"0x{rel(0x682B80):08X}",
            "stick_bits": f"0x{stick_bits:08X}",
            "throttle_lookup_va": f"0x{rel(0x81A9C0):08X}",
            "throttle_lookup_identity": throttle_lookup == bytes(range(256)),
            "decoded_state_81A894_hex": decoded_state.hex(),
        },
        "racer0_input_fields": fields,
        "artifacts": artifacts,
        "corrections": {
            "0x689440": "DirectInput mouse device (mouse vtable, device data 16 B), not the driving keyboard",
            "0x689448[0]": "enumerated joystick/pad device used by sub_46DDA0 (DIJOYSTATE)",
            "control.qfs": "FSH sprite atlas (SHPI, 27 entries); not a driving key map",
            "0x68C3F8": "control-menu axis cache in sub_479E60; not race input",
            "0x68C32C..0x68C440": "control-menu UI globals; pairfinal all 0; no race reader",
        },
    }
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(json.dumps(report, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")
    r.close()
    print(
        "dump_input: pad_count=1 pad_name=%r mouse=%#x pad=%#x drive0=%s cache0=%#x "
        "keyboard_nonzero=%d bindings=%d/%d"
        % (
            pad_name,
            mouse_ptr,
            pad_ptr,
            report["decoded_input"]["player0_raw_hex"],
            report["decoded_input"]["cache_player_offsets_zero_based"][0],
            report["decoded_input"]["keyboard_scan_nonzero_bytes"],
            len(raw_bindings),
            len(active_bindings),
        )
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
