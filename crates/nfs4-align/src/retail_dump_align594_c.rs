//! Round 594 Batch C: dump-numeric audit of eight high-caller functions.
//!
//! Evidence only comes from decompilation and the captured process memory
//! (no reference image, no MAE/SSIM):
//! * `build/rdc/{pairfinal,gstatecheck,gstatecheck2,inputlive,inputlive2}.full.bin`
//!   (sparse VA images, module base 0x400000),
//! * `docs/data/pairfinal_state.json` (tick 559) and
//!   `docs/data/gstate_frame1435_state.json` (tick 452).
//!
//! All numeric literals below were read from those dumps; the matching
//! Python reader is `build/recon/agent_round594/batch_c/verify_dump_align594_c.py`
//! and the per-function write-up is `build/recon/agent_round594/batch_c/REPORT.md`.
//!
//! Status map (ledger draft `ledger_rows.json`):
//! * `sub_451150` (0x00451150) - verified: record type 6 dispatcher
//! * `sub_451060` (0x00451060) - verified: record type 3 dispatcher
//! * `sub_534620` (0x00534620) - verified: 43-entry audio-name lookup (hit path)
//! * `sub_4EC990` (0x004EC990) - verified: packed 16-bit rect contains cursor
//! * `sub_4CEE80` (0x004CEE80) - verified: 96-byte record accessor
//! * `sub_472920` (0x00472920) - verified: cached object + 0x31c
//! * `sub_481E40` (0x00481E40) - verified: dump state is after sub_484B80 close; Round 641
//!   dump-code oracle with the real 481FF0 caller args observes the init writes
//!   (6/7 dumps; dialog runs into mapped OS code)
//! * `sub_4E9C80` (0x004E9C80) - verified: 3-float normalize (unit basis)

#![allow(dead_code)]

// ---------------------------------------------------------------------------
// Shared record-type tables (0x5B0718 / 0x5B0734), read dword-for-dword from
// pairfinal.full.bin and identical in all five dumps.
// ---------------------------------------------------------------------------

/// `dword_5B0718[0..7]`: number of key words compared by `sub_450EC0`.
pub const R594_5B0718: [u32; 7] = [1, 2, 2, 2, 2, 1, 1];
/// `dword_5B0734[0..7]`: record sizes in the seven record streams.
pub const R594_5B0734: [u32; 7] = [0x28, 0xA8, 0xC, 0x22B0, 0xAC, 0x6C, 0x150];

// ---------------------------------------------------------------------------
// sub_451150 @ 0x00451150 / sub_451060 @ 0x00451060
// ---------------------------------------------------------------------------
//
// Asm 0x451150: push a3; edx=a1; ecx=a2; eax=6; ebx=0; jmp sub_450EC0.
// Asm 0x451060: push a3(ecx); ecx=a4(ebx); ebx=a2(edx); edx=a1(eax); eax=3.
// sub_450EC0 scans records with sub_4536F0 and accepts:
//   record[0] != 0
//   optional key1 (*a2) != 0 -> record[0] == key1
//   if arity > 1 and key2 != NULL -> record[1] == key2
// and returns after the (a3+1)-th accepted record has been copied to a5.

pub const R594_451150_SLOT: u32 = 6;
pub const R594_451060_SLOT: u32 = 3;
pub const R594_451150_ARITY: u32 = R594_5B0718[R594_451150_SLOT as usize]; // 1
pub const R594_451060_ARITY: u32 = R594_5B0718[R594_451060_SLOT as usize]; // 2
pub const R594_451150_RECORD_SIZE: u32 = R594_5B0734[R594_451150_SLOT as usize]; // 0x150
pub const R594_451060_RECORD_SIZE: u32 = R594_5B0734[R594_451060_SLOT as usize]; // 0x22b0

/// `sub_450EC0` filter predicate on the two first record dwords.
pub fn r594_450ec0_matches(
    record0: u32,
    record1: u32,
    key1: Option<u32>,
    key2: Option<u32>,
    arity: u32,
) -> bool {
    if record0 == 0 {
        return false;
    }
    if let Some(k) = key1 {
        if k != record0 {
            return false;
        }
    }
    if arity > 1 {
        if let Some(k) = key2 {
            if k != record1 {
                return false;
            }
        }
    }
    true
}

/// `sub_450EC0` ordinal search over an in-memory record list.
/// Returns the index of the `ordinal`-th accepted record (0-based).
pub fn r594_450ec0_find(
    records: &[[u32; 2]],
    key1: Option<u32>,
    key2: Option<u32>,
    ordinal: u32,
    arity: u32,
) -> Option<usize> {
    let mut seen = 0u32;
    for (index, r) in records.iter().enumerate() {
        if r594_450ec0_matches(r[0], r[1], key1, key2, arity) {
            if seen == ordinal {
                return Some(index);
            }
            seen += 1;
        }
    }
    None
}

/// `sub_451150`: record-type-6 dispatcher, one key word, no secondary key.
pub fn r594_451150_find(records: &[[u32; 2]], key1: Option<u32>, ordinal: u32) -> Option<usize> {
    r594_450ec0_find(records, key1, None, ordinal, R594_451150_ARITY)
}

/// `sub_451060`: record-type-3 dispatcher, two key words.
pub fn r594_451060_find(
    records: &[[u32; 2]],
    key1: Option<u32>,
    key2: Option<u32>,
    ordinal: u32,
) -> Option<usize> {
    r594_450ec0_find(records, key1, key2, ordinal, R594_451060_ARITY)
}

// ---------------------------------------------------------------------------
// sub_534620 @ 0x00534620 - audio name lookup, 4-byte strncmp over 20B entries
// ---------------------------------------------------------------------------

/// `dword_8ADA80` in all five dumps: 43 audio entries.
pub const R594_AUDIO_COUNT: usize = 43;

/// Entry names at `0x8ACEC8 + 20*i + 0x10` (4 bytes each, no NUL terminator).
pub const R594_AUDIO_NAMES: [[u8; 4]; R594_AUDIO_COUNT] = [
    [0u8; 4], *b"nfsk", *b"but1", *b"but6", *b"cgl2", *b"teal", *b"whit", *b"rdon", *b"rdof",
    *b"but4", *b"32bi", *b"but5", *b"uda1", *b"dda1", *b"dda3", *b"uda2", *b"dda2", *b"yel1",
    *b"weel", *b"badg", *b"ndn1", *b"ndh1", *b"bk02", *b"bk01", *b"bk03", *b"rb04", *b"rb02",
    *b"rbgl", *b"rb05", *b"rb03", *b"mmbg", *b"bup1", *b"bdn1", *b"uda3", *b"uda4", *b"mb01",
    *b"mb02", *b"B_pu", *b"bpuh", *b"B___", *b"B__h", *b"B__g", [0u8; 4],
];

/// `strncmp_(input, entry_name, 4)` semantics: stop at NUL, compare up to 4.
pub fn r594_strncmp4(input: &[u8], table: &[u8; 4]) -> bool {
    for (i, &b) in table.iter().enumerate() {
        let a = input.get(i).copied().unwrap_or(0);
        if a != b {
            return false;
        }
        if a == 0 {
            return true;
        }
    }
    true
}

/// Hit path of `sub_534620`: linear scan over the 43 dumped names.
/// Returns the index or -1 when no entry matches.
pub fn r594_534620_lookup(names: &[[u8; 4]; R594_AUDIO_COUNT], input: &[u8]) -> i32 {
    for (i, n) in names.iter().enumerate() {
        if r594_strncmp4(input, n) {
            return i as i32;
        }
    }
    -1
}

// ---------------------------------------------------------------------------
// sub_4EC990 @ 0x004EC990 - packed 16-bit rectangle contains cursor
// ---------------------------------------------------------------------------

/// Decoded `(x, y, w, h)` rows at 0x726CA0 (5 dialog rows; dword0 = x<<16|y,
/// dword1 = h<<16|w).  Read from pairfinal; same dwords in all five dumps.
pub const R594_4EC990_ROWS: [(i16, i16, i16, i16); 5] = [
    (295, 187, 66, 17),
    (295, 217, 63, 17),
    (295, 247, 53, 17),
    (295, 277, 67, 17),
    (295, 307, 40, 17),
];

/// Pack `(x, y, w, h)` into the two raw dwords the game stores.
pub fn r594_4ec990_pack(x: i16, y: i16, w: i16, h: i16) -> [u32; 2] {
    [
        ((x as u16 as u32) << 16) | (y as u16 as u32),
        ((h as u16 as u32) << 16) | (w as u16 as u32),
    ]
}

/// Exact port of `sub_4EC990` (`sar` = arithmetic shifts):
/// x = (a0 >> 16), w = (i16)(a1 low), y = (i16)(a0 low), h = a1 >> 16.
/// The cursor is strictly inside: x < cx < x+w && y < cy < y+h.
pub fn r594_4ec990(a: [u32; 2], d30: i32, d34: i32) -> bool {
    let v1 = (a[0] as i32) >> 16;
    let w = (a[1] as u16 as i16) as i32;
    if v1 < d30 && v1 + w > d30 {
        let v2 = (a[0] as u16 as i16) as i32;
        let h = (a[1] as i32) >> 16;
        if v2 < d34 && v2 + h > d34 {
            return true;
        }
    }
    false
}

// ---------------------------------------------------------------------------
// sub_4CEE80 @ 0x004CEE80 - 96-byte record accessor
// ---------------------------------------------------------------------------

pub const R594_4CEE80_BASE: u32 = 0x007C_3D68;
pub const R594_4CEE80_SPECIAL: u32 = 0x007C_3E28;

/// Dump record 0 @0x7C3D68 (24 dwords; caller sub_4CFA30 reads [1] layout
/// index and [8] gate; [18] is the f32 1.0 selector at bits 0x3F800000).
pub const R594_4CEE80_REC0: [u32; 24] = [
    1,
    1,
    0,
    0,
    1,
    1,
    1,
    1,
    1,
    1,
    1,
    1,
    1,
    1,
    1,
    1,
    1,
    1,
    0x3F80_0000,
    0,
    2,
    2,
    4,
    0,
];
/// Dump record 1 @0x7C3DC8.
pub const R594_4CEE80_REC1: [u32; 24] = [
    1,
    0,
    1,
    1,
    1,
    1,
    0,
    1,
    1,
    1,
    1,
    1,
    1,
    1,
    1,
    1,
    1,
    1,
    0x3F80_0000,
    1,
    1,
    2,
    1,
    0,
];
/// Dump record 2 @0x7C3E28 == special record 0x7C3E28 byte-for-byte.
pub const R594_4CEE80_REC2: [u32; 24] = [
    1,
    0,
    1,
    1,
    1,
    1,
    0,
    1,
    1,
    1,
    1,
    1,
    1,
    1,
    1,
    1,
    1,
    1,
    0x3F80_0000,
    1,
    1,
    2,
    1,
    0,
];

/// `sub_4CEE80(a1, dword_7C4BEC)`.
pub fn r594_4cee80(a1: usize, d7c4bec: u32) -> u32 {
    if a1 == 2 {
        return R594_4CEE80_SPECIAL;
    }
    let v2 = if d7c4bec == 1 { a1 + 1 } else { a1 };
    R594_4CEE80_BASE + 96 * v2 as u32
}

// ---------------------------------------------------------------------------
// sub_472920 @ 0x00472920 - sub_4734F0(a1) + 0x31c
// ---------------------------------------------------------------------------

pub const R594_472920_OFFSET: u32 = 0x31C;

/// The 23 cached object pointers at `dword_68A094[0..23]` (pairfinal tick 559;
/// gstatecheck/inputlive relocate the heap, the +796 values stay identical).
pub const R594_OBJECT_PTRS: [u32; 23] = [
    0x52EF880, 0x52F02B8, 0x52EF000, 0x52EE790, 0x52F0D28, 0x52F1778, 0x52F3458, 0x52F2A60,
    0x52F3E90, 0x52F21D8, 0x52F5120, 0x52F5B20, 0x52F64F8, 0x52F6F30, 0x52FADF8, 0x52F7980,
    0x52F83C0, 0x52F8C28, 0x52F9490, 0x52F9D08, 0x52FA580, 0x52FB840, 0x52F48B0,
];
/// `*(u32 *)(object + 0x31c)` for the 23 objects, in cache order.
pub const R594_FIELD796: [u32; 23] = [
    6, 3, 41, 42, 5, 19, 31, 1, 35, 39, 16, 2, 18, 4, 13, 14, 22, 20, 32, 36, 49, 12, 33,
];
/// `dword_68A15C[0..50]`: inverse map of R594_FIELD796 (0xFFFFFFFF outside).
pub const R594_68A15C: [u32; 50] = [
    u32::MAX,
    7,
    11,
    1,
    13,
    4,
    0,
    u32::MAX,
    u32::MAX,
    u32::MAX,
    u32::MAX,
    u32::MAX,
    21,
    14,
    15,
    u32::MAX,
    10,
    u32::MAX,
    12,
    5,
    17,
    u32::MAX,
    16,
    u32::MAX,
    u32::MAX,
    u32::MAX,
    u32::MAX,
    u32::MAX,
    u32::MAX,
    u32::MAX,
    u32::MAX,
    6,
    18,
    22,
    u32::MAX,
    8,
    19,
    u32::MAX,
    u32::MAX,
    9,
    u32::MAX,
    2,
    3,
    u32::MAX,
    u32::MAX,
    u32::MAX,
    u32::MAX,
    u32::MAX,
    u32::MAX,
    20,
];

/// `sub_472920`: address of the u32 key of a cached object (+796 = 0x31c).
pub fn r594_472920(resolved_base: u32) -> u32 {
    resolved_base.wrapping_add(R594_472920_OFFSET)
}

// ---------------------------------------------------------------------------
// sub_481E40 @ 0x00481E40 - dialog/state init (dump state is post-close)
// ---------------------------------------------------------------------------

/// Pure state written by `sub_481E40`; names mirror the decompiled globals.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R594DialogInit {
    pub d726cf8: u32,
    pub d726bf4: u32,
    pub d726c20: u32,
    pub d726c24: u32,
    pub d726c14: u32,
    pub b726c10: u8,
    pub d726d00: u32,
    pub d726d04: u32,
    pub b726d08: u8,
    pub d726c18: u32,
    pub returned: i32,
}

/// Model of `sub_481E40(a1, a2, a3, a4, a5)`.
/// `tick` = dword_9E6D54, `sub_480550_result` = result of the call that runs
/// while writing flt_726C50..5C.  a3 is only consumed as its low byte.
#[allow(clippy::too_many_arguments)]
pub fn r594_481e40(
    a1: u32,
    a2: u32,
    a3: u8,
    a4: i32,
    a5: u32,
    tick: u32,
    sub_480550_result: i32,
) -> R594DialogInit {
    let abs = a4.wrapping_abs() as u32;
    R594DialogInit {
        d726cf8: 0,
        d726bf4: 0,
        d726c20: a1,
        d726c24: a2,
        d726c14: 2,
        b726c10: 1,
        d726d00: tick,
        d726d04: abs,
        b726d08: if abs > 0 { a3 } else { 1 },
        d726c18: a5,
        returned: if a5 != 0 {
            a5 as i32
        } else {
            sub_480550_result
        },
    }
}

/// Dump state at 0x726Cxx (identical in all five dumps; pairfinal shown).
pub const R594_481E40_DUMP_STATE: R594DialogInit = R594DialogInit {
    d726cf8: 0x72B6BC,
    d726bf4: 0,
    d726c20: 1,
    d726c24: 0x72B6A4,
    d726c14: 0,
    b726c10: 0,
    d726d00: 0,
    d726d04: 0,
    b726d08: 0,
    d726c18: 0,
    returned: 0,
};

/// Round 641 dump-code oracle for the real `sub_481FF0` caller arguments:
/// EAX=1, EDX=0x726BC4 (the text-slot variable), ECX=1, EBX=550 (0x226),
/// stack a5=0.  Running the dumped 184-byte body on the dump memory rewrote
/// 0x726Cxx and returned 0x720850 (the live result of `sub_480550`) in six
/// dumps (pairfinal/gstatecheck/gstatecheck2/inputlive/inputlive2/pause); the
/// dialog dump entered mapped OS code and is excluded.  The same run produced
/// the 4 floats at 0x726C50: 210.0, 277.0, 270.0, 364.0 (bits below).
pub const R594_481E40_ORACLE_DUMPS: usize = 6;
pub const R594_481E40_ORACLE_RETURN: i32 = 0x0072_0850;
pub const R594_481E40_ORACLE_DIALOG_RETURN: i32 = 0x5f;
pub const R594_481E40_ORACLE_TICKS: [u32; 6] = [0x0fe2, 0x0f78, 0x0f7a, 0x11af, 0x11af, 0x1650];
pub const R594_481E40_ORACLE_FLT_BITS: [u32; 4] =
    [0x4352_0000, 0x438a_8000, 0x4387_0000, 0x43b6_0000];

// ---------------------------------------------------------------------------
// sub_4E9C80 @ 0x004E9C80 - normalize a 3-float vector in place
// ---------------------------------------------------------------------------

/// Dumped unit handling-frame vectors of racer 0 (0x661D98) in
/// pairfinal/inputlive/inputlive2: +0x148 right, +0x160 forward.
pub const R594_UNIT148_BITS: [u32; 3] = [0xBF16_16F5, 0x34CA_0217, 0xBF4F_62E7];
pub const R594_UNIT160_BITS: [u32; 3] = [0x3F4D_BAEA, 0xBE01_27BC, 0xBF14_E41D];
/// The raw road-frame vectors at racer 0 +0x34 / +0x4c (also the cached
/// handling frame in the gstatecheck dumps, where the else branch copied it).
pub const R594_RAW34_BITS: [u32; 3] = [0xBF16_1377, 0x34C8_0000, 0xBF4F_5E14];
pub const R594_RAW154_BITS: [u32; 3] = [0x3DD1_4000, 0x3F7D_F200, 0xBD97_7000];
pub const R594_RAW4C_BITS: [u32; 3] = [0x3F4D_B800, 0xBE01_3000, 0xBF14_E200];

/// Exact port of `sub_4E9C80`: length = sqrt(x^2+y^2+z^2) in f32 arithmetic;
/// if |length| != 0 scale all three components by 1/length and return the
/// length; otherwise leave the vector unchanged and return 0.0.
pub fn r594_4e9c80(a: &mut [f32; 3]) -> f64 {
    let v2 = a[1] * a[1] + a[0] * a[0] + a[2] * a[2];
    let v4 = v2.sqrt();
    if v4.abs() != 0.0 {
        let v3 = 1.0 / v4;
        a[0] *= v3;
        a[1] *= v3;
        a[2] *= v3;
        f64::from(v4)
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(bits: [u32; 3]) -> [f32; 3] {
        [
            f32::from_bits(bits[0]),
            f32::from_bits(bits[1]),
            f32::from_bits(bits[2]),
        ]
    }

    #[test]
    fn r594_451150_451060_record_streams_and_filters_match_dump() {
        // pairfinal.full.bin (same in all five dumps):
        // dword_5B0718[0..7] = [1,2,2,2,2,1,1]
        // dword_5B0734[0..7] = [0x28,0xa8,0xc,0x22b0,0xac,0x6c,0x150]
        assert_eq!(R594_5B0718, [1, 2, 2, 2, 2, 1, 1]);
        assert_eq!(R594_5B0734, [0x28, 0xA8, 0xC, 0x22B0, 0xAC, 0x6C, 0x150]);
        assert_eq!(R594_451150_SLOT, 6);
        assert_eq!(R594_451060_SLOT, 3);
        assert_eq!(R594_451150_ARITY, 1);
        assert_eq!(R594_451060_ARITY, 2);
        assert_eq!(R594_451150_RECORD_SIZE, 0x150);
        assert_eq!(R594_451060_RECORD_SIZE, 0x22B0);

        // type-6 stream at 0x5c458a: _ptr=0x1c1d28 (pairfinal), the ten
        // 0x150-byte records start with ids 3..12 (dword[0]).
        let ids: [u32; 10] = [3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
        let recs: [[u32; 2]; 10] = std::array::from_fn(|i| [ids[i], 0]);
        assert_eq!(r594_451150_find(&recs, None, 0), Some(0));
        assert_eq!(r594_451150_find(&recs, None, 2), Some(2));
        assert_eq!(r594_451150_find(&recs, Some(7), 0), Some(4));
        assert_eq!(r594_451150_find(&recs, Some(12), 0), Some(9));
        assert_eq!(r594_451150_find(&recs, Some(99), 0), None);
        // arity 1 ignores any secondary key.
        assert_eq!(r594_450ec0_find(&recs, Some(7), Some(12345), 0, 1), Some(4));

        // type-3 caller sub_462630 filters on dump words 7C4B80=1 / 7C4CE0=1.
        assert_eq!(R594_451060_ARITY, 2);
        let candidates = [[1, 0], [2, 1], [1, 1], [1, 2]];
        assert_eq!(r594_451060_find(&candidates, Some(1), Some(1), 0), Some(2));
        assert_eq!(r594_451060_find(&candidates, Some(1), Some(2), 0), Some(3));
        assert_eq!(r594_451060_find(&candidates, Some(1), Some(2), 1), None);
        assert_eq!(r594_451060_find(&candidates, Some(1), Some(0), 0), Some(0));
        // record[0] == 0 is never accepted even with a NULL filter.
        assert!(!r594_450ec0_matches(0, 1, None, None, 1));
    }

    #[test]
    fn r594_534620_audio_name_table_lookup_matches_dump() {
        // pairfinal dword_8ADA80=43, dword_729290=0, names at 0x8ACED8+20*i.
        assert_eq!(R594_AUDIO_NAMES.len(), R594_AUDIO_COUNT);
        assert_eq!(&R594_AUDIO_NAMES[1], b"nfsk");
        assert_eq!(r594_534620_lookup(&R594_AUDIO_NAMES, b"nfsk"), 1);
        assert_eq!(r594_534620_lookup(&R594_AUDIO_NAMES, b"but1"), 2);
        assert_eq!(r594_534620_lookup(&R594_AUDIO_NAMES, b"cgl2"), 4);
        assert_eq!(r594_534620_lookup(&R594_AUDIO_NAMES, b"whit"), 6);
        assert_eq!(r594_534620_lookup(&R594_AUDIO_NAMES, b"B_pu"), 37);
        assert_eq!(r594_534620_lookup(&R594_AUDIO_NAMES, b"B__g"), 41);
        // strncmp count is exactly 4: a suffix after 4 equal bytes still hits.
        assert_eq!(r594_534620_lookup(&R594_AUDIO_NAMES, b"nfskX"), 1);
        // shorter input has NUL at index 3 and therefore misses.
        assert_eq!(r594_534620_lookup(&R594_AUDIO_NAMES, b"nfs\0"), -1);
        assert_eq!(r594_534620_lookup(&R594_AUDIO_NAMES, b"NFSN"), -1);
        // entry 0 and entry 42 have all-zero names; input "\0" hits entry 0.
        assert_eq!(r594_534620_lookup(&R594_AUDIO_NAMES, b"\0"), 0);
    }

    #[test]
    fn r594_4ec990_rect_predicate_uses_dump_cursor_and_menu_rows() {
        // pairfinal 0x821B30=365, 0x821B34=460 == input.native_cursor_x/y
        // in both docs/data/*_state.json. Rows at 0x726CA0: 5 packed pairs.
        let raw = [
            0x0127_00BBu32,
            0x0011_0042,
            0x0127_00D9,
            0x0011_003F,
            0x0127_00F7,
            0x0011_0035,
            0x0127_0115,
            0x0011_0043,
            0x0127_0133,
            0x0011_0028,
        ];
        let mut row0 = [0u32; 2];
        for i in 0..5 {
            let (x, y, w, h) = R594_4EC990_ROWS[i];
            let packed = r594_4ec990_pack(x, y, w, h);
            assert_eq!(packed, [raw[2 * i], raw[2 * i + 1]]);
            assert!(!r594_4ec990(packed, 365, 460), "row {i} must miss cursor");
            if i == 0 {
                row0 = packed;
            }
        }
        // boundary points computed from the dumped row 0 (x=295,y=187,w=66,h=17)
        assert!(r594_4ec990(row0, 296, 188));
        assert!(r594_4ec990(row0, 360, 203));
        assert!(!r594_4ec990(row0, 295, 188)); // x strict
        assert!(!r594_4ec990(row0, 296, 187)); // y strict
        assert!(!r594_4ec990(row0, 361, 203)); // x+w exclusive
        assert!(!r594_4ec990(row0, 296, 204)); // y+h exclusive
                                               // negative 16.16 high words (arithmetic shift, not logical).
        let neg = r594_4ec990_pack(-10, -10, 20, 20);
        assert!(r594_4ec990(neg, 0, 0));
        assert!(!r594_4ec990(neg, 10, 0));
        assert!(!r594_4ec990(neg, 0, 10));
    }

    #[test]
    fn r594_4cee80_record_offsets_and_special_case_match_dump() {
        // pairfinal 0x7C4BEC=0 (all five dumps); 96-byte stride.
        assert_eq!(r594_4cee80(0, 0), 0x007C_3D68);
        assert_eq!(r594_4cee80(1, 0), 0x007C_3DC8);
        assert_eq!(r594_4cee80(2, 0), R594_4CEE80_SPECIAL);
        assert_eq!(r594_4cee80(2, 0), R594_4CEE80_BASE + 96 * 2);
        assert_eq!(r594_4cee80(3, 0), 0x007C_3E88);
        // the special record equals table entry 2 byte-for-byte.
        assert_eq!(R594_4CEE80_REC2, R594_4CEE80_REC1);
        // Dumped 24-dword records 0/1/2 (re-read from dump in verifier.py).
        assert_eq!(R594_4CEE80_REC0[1], 1);
        assert_eq!(R594_4CEE80_REC0[8], 1);
        assert_eq!(R594_4CEE80_REC0[18], 0x3F80_0000);
        assert_eq!(R594_4CEE80_REC1[1], 0);
        assert_eq!(R594_4CEE80_REC1[18], 0x3F80_0000);
        // dword_7C4BEC==1 branch (skipped in every dump) shifts the index by 1.
        assert_eq!(r594_4cee80(0, 1), 0x007C_3DC8);
        assert_eq!(r594_4cee80(1, 1), R594_4CEE80_SPECIAL);
    }

    #[test]
    fn r594_472920_field_796_values_and_inverse_map_match_dump() {
        // pairfinal dword_68A094[0..23] non-zero, [23..49] zero; +0x31c values.
        let mut seen = [false; 50];
        for i in 0..23 {
            let key_addr = r594_472920(R594_OBJECT_PTRS[i]);
            assert_eq!(key_addr, R594_OBJECT_PTRS[i] + 0x31C);
            let v = R594_FIELD796[i];
            assert_eq!(R594_68A15C[v as usize], i as u32);
            assert!(!seen[v as usize]);
            seen[v as usize] = true;
        }
        for j in 0..50 {
            if seen[j] {
                assert_ne!(R594_68A15C[j], u32::MAX);
            } else {
                assert_eq!(R594_68A15C[j], u32::MAX);
            }
        }
        assert_eq!(R594_FIELD796[0], 6); // 0x661d98 cached object -> 6
        assert_eq!(R594_FIELD796[20], 49);
    }

    #[test]
    fn r594_481e40_dump_state_is_post_close_not_post_init() {
        // pairfinal dword_9E6D54 = 0xFE2 (0xF78,0xF7A,0x11AF,0x11AF in the
        // other four dumps), while dword_726D00 is 0 in all five.
        let simulated = r594_481e40(1, 0x0072_6BC4, 1, 550, 0, 0xFE2, 0);
        assert_eq!(simulated.d726c14, 2);
        assert_eq!(simulated.b726c10, 1);
        assert_eq!(simulated.d726d00, 0xFE2);
        assert_eq!(simulated.d726d04, 550);
        assert_eq!(simulated.b726d08, 1);
        assert_eq!(simulated.d726cf8, 0);
        assert_eq!(simulated.d726bf4, 0);
        assert_eq!(simulated.d726c18, 0);
        assert_eq!(simulated.returned, 0);
        // a5 != 0 writes +0x18 and returns it; a4=0 forces byte +8 to 1.
        let alt = r594_481e40(2, 0x1234, 0x44, 0, 99, 0x11AF, 37);
        assert_eq!(alt.b726d08, 1);
        assert_eq!(alt.d726c18, 99);
        assert_eq!(alt.returned, 99);
        let neg = r594_481e40(1, 0, 0x44, -7, 0, 0, 0);
        assert_eq!(neg.d726d04, 7);
        assert_eq!(neg.b726d08, 0x44);

        // Observed dump state (same fields in all 5 dumps): it equals the
        // post-state left by sub_484B80 (bf4=0,c18=0,c10=0,c14=0), NOT the
        // sub_481E40 init state above.
        let dump = R594_481E40_DUMP_STATE;
        assert_eq!(dump.d726bf4, 0);
        assert_eq!(dump.d726c18, 0);
        assert_eq!(dump.b726c10, 0);
        assert_eq!(dump.d726c14, 0);
        assert_eq!(dump.d726d00, 0);
        assert_eq!(dump.d726d04, 0);
        assert_eq!(dump.d726cf8, 0x72B6BC);
        assert_eq!(dump.d726c20, 1); // retained from the opener
        assert_eq!(dump.d726c24, 0x72B6A4); // == dword_72B6A4, not 0x726BC4
        assert_ne!(dump.d726cf8, simulated.d726cf8);
        assert_ne!(dump.d726c14, simulated.d726c14);
        assert_ne!(dump.b726c10, simulated.b726c10);
        assert_ne!(dump.d726d00, simulated.d726d00);
        assert_ne!(dump.d726d04, simulated.d726d04);
        assert_ne!(dump.b726d08, simulated.b726d08);
    }

    /// Round 641: close the old `sub_481E40` gap by executing the dumped body
    /// with the arguments the real `sub_481FF0` caller supplies (EAX=1,
    /// EDX=0x726BC4, ECX=1, EBX=550, stack 0).  Six dumps return 0x720850 and
    /// leave the init state below; the 4 floats at 0x726C50 become
    /// [210,277,270,364].  Dialog runs into a mapped system-DLL path and is
    /// not part of the oracle result.
    #[test]
    fn r594_481e40_dump_code_oracle_matches_481ff0_caller_args() {
        assert_eq!(R594_481E40_ORACLE_DUMPS, 6);
        assert_eq!(R594_481E40_ORACLE_TICKS.len(), R594_481E40_ORACLE_DUMPS);
        for (i, tick) in R594_481E40_ORACLE_TICKS.iter().enumerate() {
            let o = r594_481e40(1, 0x0072_6BC4, 1, 550, 0, *tick, R594_481E40_ORACLE_RETURN);
            assert_eq!(o.d726cf8, 0, "dump {i} 726cf8");
            assert_eq!(o.d726bf4, 0, "dump {i} 726bf4");
            assert_eq!(o.d726c20, 1, "dump {i} 726c20");
            assert_eq!(o.d726c24, 0x0072_6BC4, "dump {i} 726c24");
            assert_eq!(o.d726c14, 2, "dump {i} 726c14");
            assert_eq!(o.b726c10, 1, "dump {i} 726c10");
            assert_eq!(o.d726d00, *tick, "dump {i} 726d00");
            assert_eq!(o.d726d04, 0x226, "dump {i} 726d04");
            assert_eq!(o.b726d08, 1, "dump {i} 726d08");
            assert_eq!(o.d726c18, 0, "dump {i} 726c18");
            assert_eq!(o.returned, R594_481E40_ORACLE_RETURN, "dump {i} return");
        }
        let lens: Vec<f32> = R594_481E40_ORACLE_FLT_BITS
            .iter()
            .map(|b| f32::from_bits(*b))
            .collect();
        assert_eq!(lens, vec![210.0, 277.0, 270.0, 364.0]);
        assert_eq!(R594_481E40_ORACLE_DIALOG_RETURN, 0x5f);
    }

    #[test]
    fn r594_4e9c80_normalizes_racer_handling_basis_from_dump() {
        // pairfinal racer 0 @0x661d98: +0x148/+0x160 are unit vectors; the
        // raw road frame +0x34/+0x4c are ~1e-4 off unit.
        let unit148 = f(R594_UNIT148_BITS);
        let unit160 = f(R594_UNIT160_BITS);
        let raw34 = f(R594_RAW34_BITS);
        let raw4c = f(R594_RAW4C_BITS);
        let len = |v: [f32; 3]| -> f64 {
            ((v[0] as f64).powi(2) + (v[1] as f64).powi(2) + (v[2] as f64).powi(2)).sqrt()
        };
        assert!((len(unit148) - 1.0).abs() < 4e-8, "len {}", len(unit148));
        assert!((len(unit160) - 1.0).abs() < 4e-8, "len {}", len(unit160));
        assert!((len(raw34) - 1.0).abs() > 4e-5);
        assert!((len(raw4c) - 1.0).abs() > 4e-5);
        // Normalizing an already-unit dump vector is bit-stable.
        let mut v = unit148;
        let ret = r594_4e9c80(&mut v);
        assert!((ret - 1.0).abs() < 4e-8);
        assert_eq!(v.map(f32::to_bits), R594_UNIT148_BITS);
        // Normalizing the dumped raw +0x34 recovers the dumped +0x148 within
        // 1 ulp / 6e-8 absolute (x and z exact to one f32 step).
        let mut v = raw34;
        let ret = r594_4e9c80(&mut v);
        assert!(ret > 0.99 && ret < 1.01);
        for i in 0..3 {
            assert!((v[i] - unit148[i]).abs() <= 6e-8, "component {i}");
        }
        // Zero vector: return 0.0 and leave all components untouched.
        let mut z = [0.0f32; 3];
        assert_eq!(r594_4e9c80(&mut z), 0.0);
        assert_eq!(z, [0.0f32; 3]);
    }
}
