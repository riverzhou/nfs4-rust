//! Round 603 batch AE: dump-numeric alignment of eight 4-caller 4.50 functions.
//!
//! Evidence = Hex-Rays decompilation + capstone decoding of the bytes actually
//! present in seven sparse full-process memory dumps, each addressed through
//! its own `*.full.bin.ranges.json` sidecar (never `mmap[VA]`).
//! Dump order (fixed): `pairfinal` (tick 559), `gstatecheck` (451),
//! `gstatecheck2` (452), `inputlive` (656), `inputlive2` (658),
//! R594-A `dialog_snapshot` and R595-C `pause_snapshot` (470).
//!
//! | function | status | key dump observation |
//! |---|---|---|
//! | 451030 | verified | class-0 table: arity 1, record size 40; FILE* = 0x5C45BE; 40-byte dump record [0]=1, "River", +0x14=0x46C35000 |
//! | 487810 | verified | dword_727524=20, 20 u16 markers 2394..=2413; ring 20 slots reproduces the first 20 32-bit modes of the 44-entry dump display table |
//! | 551040 | partial | 7/7 default object 0x9ED650 has +0x43C=0, +0x440=0, [271..277]=0; no live non-null handle in any dump |
//! | 475E20 | verified | 50-entry inverse table 0x68A15C is a 23-element permutation; all 23 +0x39C fields match lookup |
//! | 47FC70 | verified | signed compare immediates 0x20 and 0xFF in the dumped 36-byte body; live kind selector dword_5B7618=1 |
//! | 568FF0 | verified | two 56-byte blocks at 0x5C4470/0x5C44A8 (14 dwords each) are present in all 7 dumps; copy equals the 112-byte dump image |
//! | 5669F0 | verified | 7/7 dump path byte_825710, IAT 0x58F5B4, five caller keys/defaults; env vars absent; dword_825D54=1, dword_828798=0 |
//! | 4728B0 | verified | 23 dumped car records: returned pointer = object + 0x3AC for every mapped slot |
//!
//! These are pure, unwired dump-alignment functions; they do not change engine behaviour.

#![allow(dead_code)]
#![allow(clippy::needless_range_loop)]
#![allow(clippy::too_many_arguments)]

include!("retail_dump_align603_ae_consts.rs");

/// 64-bit FNV-1a, pinning the dumped code bodies and tables used by the tests.
pub fn r603ae_fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

/// Decode an x86 `call rel32` at `code[call_off]` (opcode 0xE8 + 4-byte rel32).
fn r603ae_rel32_call_target(code: &[u8], call_off: usize, va: u32) -> u32 {
    let rel = i32::from_le_bytes([
        code[call_off + 1],
        code[call_off + 2],
        code[call_off + 3],
        code[call_off + 4],
    ]);
    va.wrapping_add(call_off as u32)
        .wrapping_add(5)
        .wrapping_add(rel as u32)
}

// ===========================================================================
// sub_451030 @ 0x00451030: sub_450EC0(EAX=0, EDX=a1, ECX=a2, EBX=0, stack=a3)
// ===========================================================================

/// Argument map of the 40-byte wrapper.  The asm pushes the original EBX as
/// the stack argument, sets ECX from original EDX, EDX from original EAX,
/// zeroes EBX+EAX and calls 0x450EC0.
pub fn r603ae_451030_forward(a1: u32, a2: u32, a3: u32) -> (u32, u32, u32, u32, u32) {
    (0, a1, a2, 0, a3)
}

/// Class-0 branch of sub_450EC0.
///
/// `stream` holds the non-zero-first-word records that sub_4536F0 would read
/// starting at its first iteration (v10 = 1; file offset = 1 * 40).  For class
/// 0, arity is dword_5B0718[0] = 1, sub_44FF70 is a no-op and the loop accepts
/// record[0] != 0 and, when `key` is Some, record[0] == key.  The `ordinal`-th
/// match (0-based) is returned.
pub fn r603ae_451030_find(
    key: Option<u32>,
    ordinal: u32,
    stream: &[[u32; 10]],
) -> Option<[u32; 10]> {
    let mut matched: u32 = 0;
    for rec in stream {
        if rec[0] == 0 {
            continue;
        }
        if let Some(k) = key {
            if rec[0] != k {
                continue;
            }
        }
        if matched == ordinal {
            return Some(*rec);
        }
        matched += 1;
    }
    None
}

// ===========================================================================
// sub_487810 @ 0x00487810: clear count + 42-byte marker table, call
// sub_51A390(callback=0x487720); the callback rebuilds the 20-slot display ring.
// ===========================================================================

/// Filter in sub_51A390 (0x51A390..0x51A519) as actually encoded:
/// * field20 (+0x14) >= dword_7C3D54 + 2
/// * code (+0x08) == 15, 16, or (32 and (dword_8287C0 & 1) == 0)
/// * flags (+0x10) bit0 set and bit1 clear
/// * 2 * width * height <= dword_5BEFA4 / (dword_7C3D54 + 2)
///
/// Hex-Rays prints an additional `3 * v5 == 4 * v6` conjunct, but the dumped
/// bytes at 0x51A499..0x51A4AF only compute 3*w and 4*h, then execute an
/// unconditional `jmp 0x51A3BA`; the next `cmp` at 0x51A3BA overwrites the
/// flags.  The dumped ring therefore contains 1280x720 (3*1280 = 3840 !=
/// 4*720 = 2880) at slot 3.  We follow the bytes, not the misleading conjunct.
pub fn r603ae_487810_accept(
    mode: &[u32; 8],
    guard_bit: u32,
    threshold: u32,
    capacity: u32,
) -> bool {
    let width = mode[0];
    let height = mode[1];
    let code = mode[2];
    let flags = mode[4];
    let field20 = mode[5];

    if field20 < threshold.wrapping_add(2) {
        return false;
    }
    let code_ok = code == 15 || code == 16 || (code == 32 && (guard_bit & 1) == 0);
    if !code_ok {
        return false;
    }
    if (flags & 1) == 0 || (flags & 2) != 0 {
        return false;
    }
    let denom = u64::from(threshold) + 2;
    let limit = u64::from(capacity) / denom;
    let need = 2u64 * u64::from(width) * u64::from(height);
    need <= limit
}

/// Result of replaying sub_487810's clear + sub_51A390 scan + 0x487720 callback.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R603ae487810Ring {
    /// Final value of dword_727524 (callback stops appending once it reaches 20).
    pub appended: u32,
    /// EAX returned by sub_51A390: loop index after the last table entry = count + 1.
    pub scan_return: u32,
    /// First five dwords of each 276-byte slot (`[i, w, h, code, zflag]`).
    pub slots: [[u32; 6]; 20],
    /// 21 u16 marker words at 0x7274F8; 20 callbacks write 2394..=2413, tail is 0.
    pub markers: [u16; 22],
}

pub fn r603ae_487810_rebuild(
    modes: &[[u32; 8]],
    guard_bit: u32,
    threshold: u32,
    capacity: u32,
) -> R603ae487810Ring {
    let mut out = R603ae487810Ring {
        appended: 0,
        // count field is the last valid index (44); loop i=1..=44 returns i=45.
        scan_return: modes.len() as u32,
        slots: [[0u32; 6]; 20],
        markers: [0u16; 22],
    };
    for idx in 1..modes.len() {
        let mode = &modes[idx];
        if !r603ae_487810_accept(mode, guard_bit, threshold, capacity) {
            continue;
        }
        if out.appended < 20 {
            let flag = u32::from(mode[6] >= threshold.wrapping_add(2));
            out.slots[out.appended as usize] = [idx as u32, mode[0], mode[1], mode[2], flag, 0];
            out.markers[out.appended as usize] = (0x95A_u16).wrapping_add(out.appended as u16);
            out.appended += 1;
        }
    }
    out
}

/// String written by the 0x487720 callback at slot+0x14 via sub_545E80:
/// `"%d x %d x %d"` plus `" (z)"` when the callback's fifth argument is non-zero.
pub fn r603ae_487720_text(width: u32, height: u32, code: u32, flag: u32) -> String {
    let mut s = format!("{} x {} x {}", width, height, code);
    if flag != 0 {
        s.push_str(" (z)");
    }
    s
}

// ===========================================================================
// sub_551040 @ 0x00551040: default audio object + optional 550C30 + vtable+8
// ===========================================================================

/// `if (a1 == nullptr) a1 = &dword_9ED650;`
pub fn r603ae_551040_resolve(a1: u32) -> u32 {
    if a1 == 0 {
        R603AE_AUDIO_ADDR
    } else {
        a1
    }
}

/// `if (a2 == a1[271]) sub_550C30(a1);` — a1[271] is the dword at +0x43C.
pub fn r603ae_551040_should_release(a2: u32, field_43c: u32) -> bool {
    a2 == field_43c
}

/// Control flow of sub_551040: resolve a1, optionally call sub_550C30(a1),
/// then call the __stdcall virtual slot `[*(u32*)a2 + 8](a2)` and return it.
pub fn r603ae_551040_run<R, D>(a1: u32, a2: u32, field_43c: u32, on_release: R, on_vcall: D) -> u32
where
    R: FnOnce(u32),
    D: FnOnce(u32) -> u32,
{
    let resolved = r603ae_551040_resolve(a1);
    if r603ae_551040_should_release(a2, field_43c) {
        on_release(resolved);
    }
    on_vcall(a2)
}

// ===========================================================================
// sub_475E20 @ 0x00475E20: sub_473450(a1) -> sub_475DF0(v4, a2)
// ===========================================================================

/// `*a1` -> dword_68A15C[*a1] when 0 <= *a1 <= 49, else -1.
pub fn r603ae_473450(index_field: i32, inv: &[i32; 50]) -> i32 {
    if !(0..=49).contains(&index_field) {
        -1
    } else {
        inv[index_field as usize]
    }
}

/// sub_475DF0: dword at `sub_4734F0(index) + 4*a2 + 924`.  The 23 present
/// objects' four dwords at +924..=+936 are the dumped `R603AE_FIELDS924` rows.
pub fn r603ae_475df0_slot(index: i32, slot: u32, fields: &[[u32; 4]; 23]) -> Option<u32> {
    if index < 0 {
        return None;
    }
    fields
        .get(index as usize)
        .and_then(|row| row.get(slot as usize).copied())
}

/// Full wrapper: index_field -> dword_68A15C -> object index -> +924+4*slot.
pub fn r603ae_475e20_lookup(
    index_field: i32,
    slot: u32,
    inv: &[i32; 50],
    fields: &[[u32; 4]; 23],
) -> Option<u32> {
    let index = r603ae_473450(index_field, inv);
    r603ae_475df0_slot(index, slot, fields)
}

// ===========================================================================
// sub_47FC70 @ 0x0047FC70: signed 32-bit range predicate 32..=255
// ===========================================================================

/// `cmp [ebp-4], 0x20; jl` and `cmp [ebp-4], 0xFF; jg` — both signed.
pub fn r603ae_47fc70(ch: i32) -> bool {
    (32..=255).contains(&ch)
}

// ===========================================================================
// sub_568FF0 @ 0x00568FF0: two 56-byte rep-movsd copies to EAX / EAX+0x38
// ===========================================================================

/// `qmemcpy(dst, &dword_5C4470, 56); qmemcpy(dst + 56, &unk_5C44A8, 56); return dst;`
pub fn r603ae_568ff0_copy(first: &[u32; 14], second: &[u32; 14]) -> [u32; 28] {
    let mut out = [0u32; 28];
    out[..14].copy_from_slice(first);
    out[14..].copy_from_slice(second);
    out
}

// ===========================================================================
// sub_5669F0 @ 0x005669F0: env-name guess -> atoi or live EDX -> INI int
// ===========================================================================

fn r603ae_is_c_space(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | 0x0B | 0x0C | b'\r')
}

/// The `atoi_` @ 0x0054AA20 loop: skip C whitespace, optional sign, decimal
/// digits with 32-bit wrapping; no digits yields 0.
pub fn r603ae_atoi(s: &str) -> i32 {
    let b = s.as_bytes();
    let mut i = 0usize;
    while i < b.len() && r603ae_is_c_space(b[i]) {
        i += 1;
    }
    let mut negative = false;
    if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
        negative = b[i] == b'-';
        i += 1;
    }
    let mut v: i32 = 0;
    while i < b.len() && b[i].is_ascii_digit() {
        v = v.wrapping_mul(10).wrapping_add(i32::from(b[i] - b'0'));
        i += 1;
    }
    if negative {
        v.wrapping_neg()
    } else {
        v
    }
}

/// sub_566A34 builds `EBP + "_" + EBX` (section is EBP, key is EBX) in a
/// 256-byte buffer, uppercases it via sub_566AC0/toupper_ and calls getenv_.
pub fn r603ae_566a34_env_name(section: &str, key: &str) -> String {
    format!("{}_{}", section, key).to_ascii_uppercase()
}

/// Effective return value of sub_5669F0.  `env` is the getenv result (value
/// after '='), `ini` is the parsed GetPrivateProfileIntA result when the key
/// exists (None = absent, so the Win32 API returns the default).
pub fn r603ae_5669f0_result(
    section: &str,
    key: &str,
    default_edx: i32,
    env: Option<&str>,
    ini: Option<i32>,
) -> i32 {
    let _env_name = r603ae_566a34_env_name(section, key);
    let default = match env {
        Some(s) => r603ae_atoi(s),
        None => default_edx,
    };
    ini.unwrap_or(default)
}

// ===========================================================================
// sub_4728B0 @ 0x004728B0: sub_4734F0(a1) + 940
// ===========================================================================

/// Range check + cached object table lookup of sub_4734F0.  The lazy
/// sub_471EE0/sub_471F20 path for zero entries is not modelled; every mapped
/// car (23 of 50 dword_68A094 slots) is non-zero in all seven dumps.
pub fn r603ae_4734f0(index: i32, ptrs: &[u32; 50]) -> u32 {
    if !(0..=49).contains(&index) {
        0
    } else {
        ptrs[index as usize]
    }
}

/// `return sub_4734F0(a1) + 940;` (the 32-bit wrap matches the asm `add eax,0x3AC`).
pub fn r603ae_4728b0(index: i32, ptrs: &[u32; 50]) -> u32 {
    r603ae_4734f0(index, ptrs).wrapping_add(0x3AC)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r603ae_code_bodies_pin_all_seven_dump_bytes() {
        assert_eq!(R603AE_451030_SIZE, 40);
        assert_eq!(R603AE_487810_SIZE, 40);
        assert_eq!(R603AE_551040_SIZE, 39);
        assert_eq!(R603AE_475E20_SIZE, 38);
        assert_eq!(R603AE_47FC70_SIZE, 36);
        assert_eq!(R603AE_568FF0_SIZE, 36);
        assert_eq!(R603AE_5669F0_SIZE, 35);
        assert_eq!(R603AE_4728B0_SIZE, 32);

        assert_eq!(r603ae_fnv1a64(&R603AE_451030_CODE), R603AE_451030_FNV1A64);
        assert_eq!(r603ae_fnv1a64(&R603AE_487810_CODE), R603AE_487810_FNV1A64);
        assert_eq!(r603ae_fnv1a64(&R603AE_551040_CODE), R603AE_551040_FNV1A64);
        assert_eq!(r603ae_fnv1a64(&R603AE_475E20_CODE), R603AE_475E20_FNV1A64);
        assert_eq!(r603ae_fnv1a64(&R603AE_47FC70_CODE), R603AE_47FC70_FNV1A64);
        assert_eq!(r603ae_fnv1a64(&R603AE_568FF0_CODE), R603AE_568FF0_FNV1A64);
        assert_eq!(r603ae_fnv1a64(&R603AE_5669F0_CODE), R603AE_5669F0_FNV1A64);
        assert_eq!(r603ae_fnv1a64(&R603AE_4728B0_CODE), R603AE_4728B0_FNV1A64);

        // Every dump body ends in the normal cdecl epilogue.
        assert_eq!(R603AE_451030_CODE[0], 0x51);
        assert_eq!(R603AE_451030_CODE[39], 0xC3);
        assert_eq!(R603AE_487810_CODE[39], 0xC3);
        assert_eq!(R603AE_551040_CODE[38], 0xC3);
        assert_eq!(R603AE_475E20_CODE[37], 0xC3);
        assert_eq!(R603AE_47FC70_CODE[35], 0xC3);
        assert_eq!(R603AE_568FF0_CODE[35], 0xC3);
        assert_eq!(R603AE_5669F0_CODE[34], 0xC3);
        assert_eq!(R603AE_4728B0_CODE[31], 0xC3);
    }

    #[test]
    fn r603ae_451030_wrapper_and_group0_dumped_stream() {
        assert_eq!(
            r603ae_451030_forward(0x1111, 0x2222, 0x3333),
            (0, 0x1111, 0x2222, 0, 0x3333)
        );
        assert_eq!(
            r603ae_rel32_call_target(&R603AE_451030_CODE, 30, 0x0045_1030),
            0x0045_0EC0
        );
        // push eax (original EBX); xor ebx,ebx; xor eax,eax before the call.
        assert_eq!(R603AE_451030_CODE[22], 0x50);
        assert_eq!(&R603AE_451030_CODE[26..30], &[0x31, 0xDB, 0x31, 0xC0]);

        assert_eq!(R603AE_5B0718[0], 1);
        assert_eq!(R603AE_5B0734[0], 40);
        assert_eq!(R603AE_5B076C[0], 0x0067_9650);
        assert_eq!(R603AE_7C4B80, R603AE_67BE74);
        assert_eq!(R603AE_7C4B80, 1);
        assert_eq!(R603AE_GROUP0_FILE_PTR, 0x005C_45BE);
        for d in 0..7 {
            assert_eq!(R603AE_GROUP0_FILE_CNTS[d], 0);
            assert_eq!(R603AE_GROUP0_FILE_FLAGS[d], 75);
            assert_eq!(R603AE_GROUP0_FILE_DELTAS[d], 112);
            assert_eq!(
                R603AE_GROUP0_FILE_PTRS[d],
                R603AE_GROUP0_FILE_BASES[d] + 112
            );
        }

        // The 80 bytes at the dumped FILE*'s _ptr are one non-empty 40-byte
        // record ("River") followed by a zero record.  Build the u32 record
        // view from the dumped byte image.
        let mut stream = [[0u32; 10]; 2];
        for r in 0..2 {
            for j in 0..10 {
                let at = (r * 10 + j) * 4;
                stream[r][j] = u32::from_le_bytes([
                    R603AE_GROUP0_RECORD_BYTES[at],
                    R603AE_GROUP0_RECORD_BYTES[at + 1],
                    R603AE_GROUP0_RECORD_BYTES[at + 2],
                    R603AE_GROUP0_RECORD_BYTES[at + 3],
                ]);
            }
        }
        assert_eq!(stream[0], R603AE_GROUP0_RECORD0);
        assert_eq!(stream[0][0], 1);
        assert_eq!(stream[0][1], 0x6576_6952); // "Rive"
        assert_eq!(stream[0][2], 0x0000_0072); // "r"
        assert_eq!(stream[0][5], 0x46C3_5000); // 25000.0 f32 bits
        assert!(stream[1].iter().all(|&x| x == 0));

        assert_eq!(r603ae_451030_find(Some(1), 0, &stream), Some(stream[0]));
        assert_eq!(r603ae_451030_find(Some(1), 1, &stream), None);
        assert_eq!(r603ae_451030_find(None, 0, &stream), Some(stream[0]));
        assert_eq!(r603ae_451030_find(None, 1, &stream), None);
        assert_eq!(r603ae_451030_find(Some(2), 0, &stream), None);
        // A zero first word never matches, even with a wildcard key.
        assert_eq!(r603ae_451030_find(Some(0), 0, &stream), None);
    }

    #[test]
    fn r603ae_487810_dump_ring_rebuilds_from_display_modes() {
        for d in 0..7 {
            assert_eq!(R603AE_SCAN_GUARD[d] & 1, 0);
            assert_eq!(R603AE_SCAN_THRESHOLD[d], 1);
            assert_eq!(R603AE_SCAN_CAPACITY[d], 0x2000_0000);
        }
        assert_eq!(R603AE_ABOUT_SIG, 0x4433_4438);
        assert_eq!(R603AE_ABOUT_SIZE, 208);
        assert_eq!(R603AE_ABOUT_VER, 115);
        assert_eq!(R603AE_ABOUT_CAPS, 289);
        assert_eq!(R603AE_DISPLAY_COUNT, 44);
        // 45 rows: dummy row 0 plus the 44 real rows i=1..=44 the scan walks.
        assert_eq!(R603AE_DISPLAY_MODES.len(), 45);
        assert_eq!(R603AE_RING_COUNT, 20);

        // sub_487810's own code: store 0 -> dword_727524, memset(0x7274F8, 0, 42),
        // callback EAX=0x487720, call 0x547C8C then call 0x51A390.
        assert_eq!(&R603AE_487810_CODE[7..11], &[0xF8, 0x74, 0x72, 0x00]);
        assert_eq!(&R603AE_487810_CODE[13..17], &[0x24, 0x75, 0x72, 0x00]);
        assert_eq!(R603AE_487810_CODE[18], 0x2A);
        assert_eq!(
            r603ae_rel32_call_target(&R603AE_487810_CODE, 22, 0x0048_7810),
            0x0054_7C8C
        );
        assert_eq!(
            r603ae_rel32_call_target(&R603AE_487810_CODE, 32, 0x0048_7810),
            0x0051_A390
        );
        assert_eq!(&R603AE_487810_CODE[28..32], &[0x20, 0x77, 0x48, 0x00]);

        let ring = r603ae_487810_rebuild(
            &R603AE_DISPLAY_MODES,
            R603AE_SCAN_GUARD[0] & 1,
            R603AE_SCAN_THRESHOLD[0],
            R603AE_SCAN_CAPACITY[0],
        );
        assert_eq!(ring.appended, 20);
        assert_eq!(ring.scan_return, 45);
        for i in 0..20 {
            for j in 0..5 {
                assert_eq!(ring.slots[i][j], R603AE_RING_SLOTS[i][j]);
            }
            assert_eq!(
                r603ae_487720_text(
                    ring.slots[i][1],
                    ring.slots[i][2],
                    ring.slots[i][3],
                    ring.slots[i][4]
                ),
                R603AE_RING_STRINGS[i]
            );
        }
        assert_eq!(ring.markers, R603AE_RING_MARKERS);
        assert_eq!(ring.markers[0], 2394);
        assert_eq!(ring.markers[19], 2413);
        assert_eq!(ring.markers[20], 0);
        assert_eq!(ring.markers[21], 0);

        let accepted = R603AE_DISPLAY_MODES
            .iter()
            .skip(1)
            .filter(|m| r603ae_487810_accept(m, 0, 1, 0x2000_0000))
            .count();
        assert_eq!(accepted, 44);
        // 16-bit entries pass too, but the callback is already at its 20-slot cap.
        assert!(r603ae_487810_accept(
            &R603AE_DISPLAY_MODES[21],
            0,
            1,
            0x2000_0000
        ));
        // guard bit 1 rejects the 32-bit entries (observed guard is 0).
        assert!(!r603ae_487810_accept(
            &R603AE_DISPLAY_MODES[1],
            1,
            1,
            0x2000_0000
        ));
        // 1280x720 (mode index 4) is not 4:3, yet is slot 3 of the dumped ring:
        // the 3*w == 4*h compare in the Hex-Rays listing is dead in the bytes.
        assert_ne!(
            3 * R603AE_DISPLAY_MODES[4][0],
            4 * R603AE_DISPLAY_MODES[4][1]
        );
        assert_eq!(&ring.slots[3][..5], &[4, 1280, 720, 32, 1]);
    }

    #[test]
    fn r603ae_551040_default_audio_object_fields_and_dispatch() {
        assert_eq!(R603AE_AUDIO_ADDR, 0x009E_D650);
        assert_eq!(R603AE_AUDIO_DEFAULT_HEAD, [0, 0, 0, 0, 0, 640, 480, 0]);
        assert_eq!(R603AE_AUDIO_F43C, 0);
        assert_eq!(R603AE_AUDIO_F440, 0);
        assert_eq!(R603AE_AUDIO_B444, 0);
        assert_eq!(R603AE_AUDIO_F460, 256);
        assert_eq!(R603AE_AUDIO_F448_454, [[0u32; 4]; 7]);
        assert_eq!(R603AE_AUDIO_F428_454, [[0u32; 12]; 7]);
        assert_eq!(R603AE_AUDIO_F6D0_6D4, [[0u32; 2]; 7]);
        for d in 0..7 {
            assert_ne!(R603AE_AUDIO_F458[d], 0);
        }
        assert_eq!(R603AE_AUDIO_F458[0], 2_491_796);

        // Dump body constants: cmp edx,[eax+0x43c], default 0x9ed650, vtable call +8.
        let c = &R603AE_551040_CODE;
        assert!(c
            .windows(6)
            .any(|w| w == [0x3B, 0x90, 0x3C, 0x04, 0x00, 0x00]));
        assert!(c.windows(5).any(|w| w == [0xB8, 0x50, 0xD6, 0x9E, 0x00]));
        assert!(c.windows(3).any(|w| w == [0xFF, 0x50, 0x08]));
        assert_eq!(r603ae_rel32_call_target(c, 26, 0x0055_1040), 0x0055_0C30);

        // With the dumped default object field +0x43C = 0, a non-zero object
        // handle takes the direct vtable+8 path (no sub_550C30).
        let a2 = R603AE_AUDIO_F458[0];
        let mut released: Option<u32> = None;
        let mut vcall_arg: Option<u32> = None;
        let ret = r603ae_551040_run(
            0,
            a2,
            R603AE_AUDIO_F43C,
            |a| released = Some(a),
            |a| {
                vcall_arg = Some(a);
                71
            },
        );
        assert_eq!(released, None);
        assert_eq!(vcall_arg, Some(a2));
        assert_eq!(ret, 71);

        // a2 == field(+0x43C) == 0 releases the default object first, then still
        // dispatches the virtual slot with a2.
        let mut released: Option<u32> = None;
        let ret = r603ae_551040_run(
            0,
            0,
            R603AE_AUDIO_F43C,
            |a| released = Some(a),
            |a| {
                vcall_arg = Some(a);
                72
            },
        );
        assert_eq!(released, Some(0x009E_D650));
        assert_eq!(vcall_arg, Some(0));
        assert_eq!(ret, 72);

        // Non-default a1 is kept as-is by the null check.
        let mut released: Option<u32> = None;
        let ret = r603ae_551040_run(
            0x1234,
            0x4321,
            0x4321,
            |a| released = Some(a),
            |a| {
                vcall_arg = Some(a);
                73
            },
        );
        assert_eq!(released, Some(0x1234));
        assert_eq!(vcall_arg, Some(0x4321));
        assert_eq!(ret, 73);
    }

    #[test]
    fn r603ae_475e20_maps_dumped_car_index_to_price_field() {
        assert_eq!(R603AE_68A15C[0], -1);
        assert_eq!(R603AE_68A15C[1], 7);
        assert_eq!(R603AE_68A15C[12], 21);
        assert_eq!(R603AE_68A15C[33], 22);
        assert_eq!(R603AE_68A15C[49], 20);

        let mut seen = [false; 23];
        let mut negatives = 0usize;
        for &v in R603AE_68A15C.iter() {
            if v < 0 {
                negatives += 1;
            } else {
                let u = v as usize;
                assert!(u < 23);
                assert!(!seen[u]);
                seen[u] = true;
            }
        }
        assert_eq!(negatives, 27);
        assert!(seen.iter().all(|&b| b));
        assert_eq!(r603ae_473450(-1, &R603AE_68A15C), -1);
        assert_eq!(r603ae_473450(50, &R603AE_68A15C), -1);
        assert_eq!(r603ae_473450(i32::MIN, &R603AE_68A15C), -1);
        assert_eq!(r603ae_473450(i32::MAX, &R603AE_68A15C), -1);

        for d in 0..7 {
            assert_eq!(
                R603AE_OBJECT_PTRS[d][0],
                [
                    0x052E_F880,
                    0x0295_F880,
                    0x02A0_F880,
                    0x0297_F880,
                    0x0295_F880,
                    0x0295_F880,
                    0x028D_F880
                ][d]
            );
            assert!(R603AE_OBJECT_PTRS[d][..23].iter().all(|&p| p != 0));
            assert!(R603AE_OBJECT_PTRS[d][23..].iter().all(|&p| p == 0));
        }

        // Every one of the 50 index fields either maps to an observed +924
        // dword or takes the -1 -> invalid branch (no live call in the dumps).
        for i in 0..50 {
            let mapped = R603AE_68A15C[i];
            for slot in 0..4u32 {
                let got = r603ae_475e20_lookup(i as i32, slot, &R603AE_68A15C, &R603AE_FIELDS924);
                if mapped >= 0 {
                    assert_eq!(got, Some(R603AE_FIELDS924[mapped as usize][slot as usize]));
                } else {
                    assert_eq!(got, None);
                }
            }
        }
        // Concrete dump values: index fields 1/39/33 -> objects 7/9/22.
        assert_eq!(
            r603ae_475e20_lookup(1, 0, &R603AE_68A15C, &R603AE_FIELDS924),
            Some(225_000)
        );
        assert_eq!(
            r603ae_475e20_lookup(39, 0, &R603AE_68A15C, &R603AE_FIELDS924),
            Some(800_000)
        );
        assert_eq!(
            r603ae_475e20_lookup(33, 0, &R603AE_68A15C, &R603AE_FIELDS924),
            Some(50_000)
        );
        assert_eq!(
            r603ae_475e20_lookup(0, 0, &R603AE_68A15C, &R603AE_FIELDS924),
            None
        );
        assert_eq!(
            r603ae_475e20_lookup(50, 0, &R603AE_68A15C, &R603AE_FIELDS924),
            None
        );
        assert_eq!(R603AE_FIELDS924[0], [120_000, 24_000, 30_000, 48_000]);

        assert_eq!(
            r603ae_rel32_call_target(&R603AE_475E20_CODE, 15, 0x0047_5E20),
            0x0047_3450
        );
        assert_eq!(
            r603ae_rel32_call_target(&R603AE_475E20_CODE, 29, 0x0047_5E20),
            0x0047_5DF0
        );
    }

    #[test]
    fn r603ae_47fc70_bounds_match_dumped_code_immediates_and_kind() {
        for ch in -300..=300 {
            assert_eq!(r603ae_47fc70(ch), (32..=255).contains(&ch));
        }
        for ch in [i32::MIN, -1, 31, 32, 255, 256, i32::MAX] {
            assert_eq!(r603ae_47fc70(ch), (32..=255).contains(&ch));
        }
        assert!(r603ae_47fc70(32));
        assert!(r603ae_47fc70(255));
        assert!(!r603ae_47fc70(31));
        assert!(!r603ae_47fc70(256));

        // Dumped bytes: 83 7d fc 20 / 7c 0f (jl), then
        // 81 7d fc ff 00 00 00 / 7f 06 (jg).
        let c = &R603AE_47FC70_CODE;
        assert_eq!(&c[9..13], &[0x83, 0x7D, 0xFC, 0x20]);
        assert_eq!(&c[13..15], &[0x7C, 0x0F]);
        assert_eq!(&c[15..22], &[0x81, 0x7D, 0xFC, 0xFF, 0x00, 0x00, 0x00]);
        assert_eq!(&c[22..24], &[0x7F, 0x06]);
        assert_eq!(u32::from_le_bytes([c[18], c[19], c[20], c[21]]), 0xFF);

        // Live kind dispatch state in all seven dumps: 47FFE0(kind=1) -> 47FCA0
        // -> 47FC70; the caller's 726D10 > 726D0C gate is closed.
        assert_eq!(R603AE_47FFE0_KIND_STATE, [1, 0, 0, 5]);
    }

    #[test]
    fn r603ae_568ff0_copies_the_two_dumped_56b_blocks() {
        for d in 0..7 {
            let block = R603AE_5C4470_BLOCKS[d];
            let first: [u32; 14] = block[0..14].try_into().unwrap();
            let second: [u32; 14] = block[14..28].try_into().unwrap();
            let out = r603ae_568ff0_copy(&first, &second);
            assert_eq!(out, block);

            assert_eq!(first[7], 96_272);
            assert_eq!(first[13], 0);
            assert_ne!(first[12], 0);
            assert_eq!(second[0], 0x5749_4E44);
            assert_eq!(second[1], 640);
            assert_eq!(second[2], 480);
            assert_eq!(second[5], 640);
            assert_eq!(second[6], 480);
            assert_eq!(second[7], 96_272);
            assert_eq!(second[10], 1280);
            assert_eq!(second[13], 0);
            assert_ne!(second[8], 0);
            assert_ne!(second[11], 0);
            assert_ne!(second[12], 0);
            // The 0x5C44E0 block shares the 0x57494E44 head and differs at +0x1C.
            assert_eq!(R603AE_5C44E0_BLOCKS[d][0], 0x5749_4E44);
            assert_eq!(R603AE_5C44E0_BLOCKS[d][7], 161_808);
        }

        let c = &R603AE_568FF0_CODE;
        assert_eq!(u32::from_le_bytes([c[4], c[5], c[6], c[7]]), 14);
        assert_eq!(u32::from_le_bytes([c[9], c[10], c[11], c[12]]), 0x005C_4470);
        assert_eq!(u32::from_le_bytes([c[18], c[19], c[20], c[21]]), 14);
        assert_eq!(
            u32::from_le_bytes([c[23], c[24], c[25], c[26]]),
            0x005C_44A8
        );
        assert_eq!(&c[27..30], &[0x8D, 0x78, 0x38]);
    }

    #[test]
    fn r603ae_5669f0_ini_defaults_match_dumped_env_and_globals() {
        let env_names = [
            "NFS4_NOERRORREPORTING",
            "NFS4_VARIANT",
            "NFS4_OWNHEAPLIMITMB",
            "NFS4_SINGLEPROCAFFINITY",
            "NFS4_NOMOVIES",
        ];
        for i in 0..5 {
            assert_eq!(
                r603ae_566a34_env_name(R603AE_INI_SECTION, R603AE_INI_KEYS[i]),
                env_names[i]
            );
        }
        assert_eq!(R603AE_INI_DEFAULTS, [0, 0, 64, 0, 0]);
        for d in 0..7 {
            for i in 0..5 {
                assert!(!R603AE_INI_ENV_PRESENT[d][i]);
            }
            assert_eq!(R603AE_INI_GLOBALS[d], [0, 1, 1, 1]);
            assert_ne!(R603AE_INI_IAT[d], 0);
        }
        assert_eq!(R603AE_INI_IAT[0], 0x7619_B750);
        assert_eq!(R603AE_INI_IAT[5], 0x7672_B750);
        assert_eq!(
            R603AE_INI_PATHS[0],
            "D:\\GitHub\\nfs4\\build\\game_test\\nfs4.ini"
        );
        assert!(R603AE_INI_PATHS[5].ends_with("retail594_A\\nfs4.ini"));
        assert!(R603AE_INI_PATHS[6].ends_with("retail595_C\\nfs4.ini"));
        assert!(R603AE_INI_PATHS.iter().all(|p| p.ends_with("nfs4.ini")));

        // Dumped outcomes of the two single-value globals written by callers:
        // dword_825D54 = NoMovies result = 1 (sub_5047F8 sole writer);
        // dword_828798 = Variant result = 0 (sub_5047A0 sole writer).
        assert_eq!(
            r603ae_5669f0_result("NFS4", "NoMovies", 0, None, Some(1)),
            1
        );
        assert_eq!(R603AE_INI_GLOBALS[0][1], 1);
        assert_eq!(r603ae_5669f0_result("NFS4", "Variant", 0, None, Some(0)), 0);
        assert_eq!(R603AE_INI_GLOBALS[0][0], 0);

        // Default / env-atoi / INI override branches.
        assert_eq!(
            r603ae_5669f0_result("NFS4", "OwnHeapLimitMb", 64, None, None),
            64
        );
        assert_eq!(
            r603ae_5669f0_result("NFS4", "NoMovies", 7, Some("  -42xyz"), None),
            -42
        );
        assert_eq!(
            r603ae_5669f0_result("NFS4", "NoMovies", 7, Some("42"), Some(9)),
            9
        );
        assert_eq!(
            r603ae_5669f0_result("NFS4", "NoMovies", 7, Some("abc"), None),
            0
        );
        assert_eq!(r603ae_atoi(" +17tail"), 17);
        assert_eq!(r603ae_atoi(""), 0);

        let c = &R603AE_5669F0_CODE;
        assert_eq!(r603ae_rel32_call_target(c, 2, 0x0056_69F0), 0x0056_6A34);
        assert_eq!(r603ae_rel32_call_target(c, 11, 0x0056_69F0), 0x0054_AA20);
        assert_eq!(
            u32::from_le_bytes([c[19], c[20], c[21], c[22]]),
            0x0082_5710
        );
        assert_eq!(
            u32::from_le_bytes([c[28], c[29], c[30], c[31]]),
            0x0058_F5B4
        );
    }

    #[test]
    fn r603ae_4728b0_returns_dumped_car_record_plus_940() {
        for d in 0..7 {
            let ptrs = &R603AE_OBJECT_PTRS[d];
            assert!(ptrs[..23].iter().all(|&p| p != 0));
            assert!(ptrs[23..].iter().all(|&p| p == 0));
            for i in 0..23 {
                let got = r603ae_4728b0(i as i32, ptrs);
                assert_eq!(got, ptrs[i].wrapping_add(0x3AC));
                assert_eq!(got, ptrs[i] + 940);
            }
            assert_eq!(r603ae_4728b0(-1, ptrs), 940);
            assert_eq!(r603ae_4728b0(50, ptrs), 940);
            assert_eq!(r603ae_4734f0(-1, ptrs), 0);
            assert_eq!(r603ae_4734f0(50, ptrs), 0);
        }
        assert_eq!(R603AE_OBJECT_PTRS[0][0], 0x052E_F880);
        assert_eq!(R603AE_OBJECT_PTRS[0][22], 0x052F_48B0);

        // The three dwords at +940 are exact f32 bit patterns in the dump.
        assert_eq!(R603AE_FIELDS940[0][0], 0x3F66_6666);
        assert_eq!(R603AE_FIELDS940[5][0], 0x3F80_0000);
        let f0 = f32::from_bits(R603AE_FIELDS940[0][0]);
        let f1 = f32::from_bits(R603AE_FIELDS940[0][1]);
        let f2 = f32::from_bits(R603AE_FIELDS940[0][2]);
        assert!((f0 - 0.9_f32).abs() < 1.0e-6);
        assert!((f1 - 0.707_723_26_f32).abs() < 1.0e-6);
        assert!((f2 - 2.39_f32).abs() < 1.0e-6);
        assert_eq!(f32::from_bits(R603AE_FIELDS940[5][0]), 1.0_f32);
        let f22 = f32::from_bits(R603AE_FIELDS940[22][0]);
        assert!((f22 - 1.432_819_7_f32).abs() < 1.0e-6);

        let c = &R603AE_4728B0_CODE;
        assert_eq!(r603ae_rel32_call_target(c, 12, 0x0047_28B0), 0x0047_34F0);
        assert_eq!(c[23], 0x05);
        assert_eq!(u32::from_le_bytes([c[24], c[25], c[26], c[27]]), 0x3AC);
    }

    #[test]
    fn r644_u0_551040_dump_code_oracle_branches() {
        // Round644 observed-state oracle: Unicorn ran 0x00551040 from all 7
        // dumps with scratch a2=0x10012000 ([a2]=vtable 0x10012100, slot+8 ->
        // recorder 0x10012200 returning 0x1234ABCD via stdcall pop4); a1 was
        // 0 or 0x10013000 and field +0x43C was 0 or a2.  All seven agreed:
        // the release call 0x00550C30 fires iff a2 == a1[271]; it receives
        // EAX = resolved a1 (0x9ED650 for a1=0, else a1).  The vtable+8 slot
        // is always called with eax=0x10012100 edx=a2 ecx=0 stack0=a2 and its
        // return is the function's return.
        let a2 = 0x1001_2000u32;
        let cases: [(u32, u32, Option<u32>); 4] = [
            (0, 0, None),
            (0, a2, Some(0x009E_D650)),
            (0x1001_3000, 0, None),
            (0x1001_3000, a2, Some(0x1001_3000)),
        ];
        for (a1, field, want_release) in cases {
            let mut released = None;
            let mut vcall_arg = None;
            let ret = r603ae_551040_run(
                a1,
                a2,
                field,
                |a| released = Some(a),
                |a| {
                    vcall_arg = Some(a);
                    0x1234_ABCD
                },
            );
            assert_eq!(released, want_release);
            assert_eq!(vcall_arg, Some(a2));
            assert_eq!(ret, 0x1234_ABCD);
        }
    }
}
