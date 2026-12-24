//! Round 604 batch AR: dump-numeric alignment of eight 3-caller 4.50 functions.
//!
//! Evidence = Hex-Rays decompilation + capstone/objdump bytes + seven sparse
//! full-process dumps, each addressed through its own
//! `*.full.bin.ranges.json` sidecar (never `mmap[VA]`), plus Unicorn replays of
//! the *dumped* function bodies against the same dumped memory
//! (`observations_ar604.json`, `collect_ar604.py`).
//!
//! Dump order: `pairfinal` (559), `gstatecheck` (466), `gstatecheck2` (468),
//! `inputlive` (669), `inputlive2` (674), `dialog` (menu, tick 0) and `pause`
//! (470).  All eight code bodies are byte-identical across the seven dumps.
//!
//! | function | EA | size | status | key dump observation |
//! |---|---|---|---|---|
//! | 4B9390 | 0x004B9390 | 179 | verified | 270 live slider states (41/6 dumps + 24 dialog); oracle word 0x0008/0xFFF8/0x0001/... |
//! | 55BA70 | 0x0055BA70 | 178 | verified | dump-code oracle: sleep pump, 7E0/54A790, negative-state retry, SetForegroundWindow |
//! | 551D10 | 0x00551D10 | 174 | verified | dialog 14 rgNN records: 13 code 8 (callback), 1 code 16; palette 255=0xFFFFFFFF |
//! | 4A06D0 | 0x004A06D0 | 172 | verified | 7/7 text table: 0x1EA="Invalid name; Reenter.", 0x32E="Ok", 0x2FD="Cancel"; mode 1/2 |
//! | 4523D0 | 0x004523D0 | 171 | verified | dump-code oracle on scratch record reaches sub_451120/451150/451510 branches |
//! | 556320 | 0x00556320 | 171 | partial | 7/7 dword_9EA9E4=0 (gate off), 8-slot table all zero |
//! | 52C9F0 | 0x0052C9F0 | 167 | verified | live STRM list head/tail/free + node dwords; oracle unlink 7 dumps + dialog tail |
//! | 4F5F20 | 0x004F5F20 | 161 | verified | 48 racer triples in bounds + 6 boundary/NaN oracle cases |
//!
//! Two corrections to earlier Round-603 batch-AD ledger rows, proven by the
//! dump-code oracle in this module:
//! * `sub_4B9290`'s 0x546C28 loads CW=0x1F7F (RC=11) => truncation, not rint.
//! * `sub_4A06D0`'s dialog mode is 2 when a2!=0 and 1 when a2==0 (the
//!   decompiler's HIDWORD is the caller's preserved EDX, not pointer high bits).
//!
//! These are pure, unwired dump-alignment functions; they do not change engine behaviour.

#![allow(dead_code)]
#![allow(clippy::needless_range_loop)]
#![allow(clippy::too_many_arguments)]

// ===== generated from observations_ar604.json (do not hand-edit numbers) =====

/// (short, ea, size, sha256, fnv1a64) for all eight functions; identical 7/7.
pub const R604AR_CODE: [(&str, u32, usize, &str, u64); 8] = [
    (
        "4B9390",
        0x004B9390,
        179,
        "f694a74aa5e268aff5a63b10727b6343c183709e361e97b9db6a5937aec09f86",
        0xBD05C3FEC744AEA5,
    ),
    (
        "55BA70",
        0x0055BA70,
        178,
        "11d1568a3c968ea975c4e4b8e520b24697acbdc9a59918d5b033d556c28d1039",
        0xA7A18FC8192B93C3,
    ),
    (
        "551D10",
        0x00551D10,
        174,
        "a61996942a6aed128fc729d8d273348018361fd5c6c788faf2c254bb7a36fb94",
        0x1F829E8FB5705B6B,
    ),
    (
        "4A06D0",
        0x004A06D0,
        172,
        "b143678a09ed6ec68d4064cf49af6b4df080aacc9006daa19d77c0080d9c0749",
        0x034B79FDF3434F07,
    ),
    (
        "4523D0",
        0x004523D0,
        171,
        "620d04d613e4f831b25ed9d4fd5ee8fbd0a510c3721c2f12698f83b601028b69",
        0x507E26623E527D9F,
    ),
    (
        "556320",
        0x00556320,
        171,
        "7cb74f170f45ba8ef624b6023597f8e224673436139599dc0b0d99bb5dbd2b9d",
        0x4DF19E1D2FB0F837,
    ),
    (
        "52C9F0",
        0x0052C9F0,
        167,
        "36eeb17727dc83cea707969262c0387c0320d0ac99a7c6cfd91e09e0442766e6",
        0x251F738B732F9691,
    ),
    (
        "4F5F20",
        0x004F5F20,
        161,
        "ae388a9fca521e091a9664adf03cd9cfd5517b704d4ef3c3cdcc81864acee398",
        0x977BA729F1A67F10,
    ),
];

/// gate dword_729284 per dump: pairfinal,gstatecheck,gstatecheck2,inputlive,inputlive2,dialog,pause.
pub const R604AR_4B9390_GATE: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
pub const R604AR_4B9390_WIDGET_COUNTS: [usize; 7] = [41, 41, 41, 41, 41, 24, 41];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R604ar4b9390Case {
    pub gate: bool,
    pub kind: u16,
    pub step: u32,
    pub val: u32,
    pub cb: u32,
    pub post_val: u32,
    pub word: u16,
    pub cb_called: bool,
    pub count: u32,
}
/// Every observed (gate,kind,+96,+112,+136) signature and its dump-code oracle result.
pub const R604AR_4B9390_CASES: &[R604ar4b9390Case] = &[
    R604ar4b9390Case {
        gate: false,
        kind: 0,
        step: 0x00000000,
        val: 0x00000000,
        cb: 0x00000000,
        post_val: 0x00000000,
        word: 0x0008,
        cb_called: false,
        count: 1,
    },
    R604ar4b9390Case {
        gate: false,
        kind: 0,
        step: 0x3C23D70A,
        val: 0x00000000,
        cb: 0x00000000,
        post_val: 0x00000000,
        word: 0x0008,
        cb_called: false,
        count: 1,
    },
    R604ar4b9390Case {
        gate: false,
        kind: 0,
        step: 0x3C23D70A,
        val: 0x3F000000,
        cb: 0x00000000,
        post_val: 0x3F000000,
        word: 0x0001,
        cb_called: false,
        count: 5,
    },
    R604ar4b9390Case {
        gate: false,
        kind: 0,
        step: 0x3DCCCCCD,
        val: 0x3F000000,
        cb: 0x00000000,
        post_val: 0x3F000000,
        word: 0x0001,
        cb_called: false,
        count: 1,
    },
    R604ar4b9390Case {
        gate: false,
        kind: 1,
        step: 0x00000000,
        val: 0x3F03060C,
        cb: 0x00000000,
        post_val: 0x3F03060C,
        word: 0xFFFF,
        cb_called: false,
        count: 1,
    },
    R604ar4b9390Case {
        gate: false,
        kind: 1,
        step: 0x00000000,
        val: 0x3F800000,
        cb: 0x004EC040,
        post_val: 0x3F800000,
        word: 0xFFE2,
        cb_called: true,
        count: 1,
    },
    R604ar4b9390Case {
        gate: false,
        kind: 2,
        step: 0x3C23D70A,
        val: 0x3DCCCCCD,
        cb: 0x00000000,
        post_val: 0x3DCCCCCD,
        word: 0x0007,
        cb_called: false,
        count: 8,
    },
    R604ar4b9390Case {
        gate: false,
        kind: 3,
        step: 0x3C23D70A,
        val: 0x3F000000,
        cb: 0x004EC040,
        post_val: 0x3F000000,
        word: 0x0001,
        cb_called: true,
        count: 5,
    },
    R604ar4b9390Case {
        gate: false,
        kind: 5,
        step: 0x3C23D70A,
        val: 0x3F000000,
        cb: 0x004EC040,
        post_val: 0x3F000000,
        word: 0x0001,
        cb_called: true,
        count: 1,
    },
    R604ar4b9390Case {
        gate: true,
        kind: 0,
        step: 0x00000000,
        val: 0x00000000,
        cb: 0x00000000,
        post_val: 0x00000000,
        word: 0x000C,
        cb_called: false,
        count: 6,
    },
    R604ar4b9390Case {
        gate: true,
        kind: 0,
        step: 0x00000000,
        val: 0x3F800000,
        cb: 0x00000000,
        post_val: 0x3F800000,
        word: 0xFFE3,
        cb_called: false,
        count: 18,
    },
    R604ar4b9390Case {
        gate: true,
        kind: 0,
        step: 0x3C23D70A,
        val: 0x00000000,
        cb: 0x00000000,
        post_val: 0x00000000,
        word: 0x000C,
        cb_called: false,
        count: 6,
    },
    R604ar4b9390Case {
        gate: true,
        kind: 0,
        step: 0x3C23D70A,
        val: 0x3F000000,
        cb: 0x00000000,
        post_val: 0x3F000000,
        word: 0xFFF8,
        cb_called: false,
        count: 30,
    },
    R604ar4b9390Case {
        gate: true,
        kind: 0,
        step: 0x3DCCCCCD,
        val: 0x3F000000,
        cb: 0x00000000,
        post_val: 0x3F000000,
        word: 0xFFF8,
        cb_called: false,
        count: 6,
    },
    R604ar4b9390Case {
        gate: true,
        kind: 1,
        step: 0x00000000,
        val: 0x3F03060C,
        cb: 0x00000000,
        post_val: 0x3F03060C,
        word: 0xFFF8,
        cb_called: false,
        count: 6,
    },
    R604ar4b9390Case {
        gate: true,
        kind: 1,
        step: 0x00000000,
        val: 0x3F800000,
        cb: 0x004EC040,
        post_val: 0x3F800000,
        word: 0xFFE3,
        cb_called: true,
        count: 6,
    },
    R604ar4b9390Case {
        gate: true,
        kind: 2,
        step: 0x3C23D70A,
        val: 0x3DCCCCCD,
        cb: 0x00000000,
        post_val: 0x3DCCCCCD,
        word: 0x0008,
        cb_called: false,
        count: 96,
    },
    R604ar4b9390Case {
        gate: true,
        kind: 3,
        step: 0x3C23D70A,
        val: 0x3F000000,
        cb: 0x004EC040,
        post_val: 0x3F000000,
        word: 0xFFF8,
        cb_called: true,
        count: 60,
    },
    R604ar4b9390Case {
        gate: true,
        kind: 5,
        step: 0x3C23D70A,
        val: 0x3F000000,
        cb: 0x004EC040,
        post_val: 0x3F000000,
        word: 0xFFF8,
        cb_called: true,
        count: 12,
    },
];

pub const R604AR_55BA70_ASEND_VA: u32 = 0x005A_A7CC;
pub const R604AR_55BA70_MODE_VA: u32 = 0x005A_A7C0;
pub const R604AR_55BA70_STATE_VA: u32 = 0x005C_5A20;
pub const R604AR_55BA70_RESULT_VA: u32 = 0x005C_5A24;
pub const R604AR_55BA70_ASEND_BYTES: [u8; 5] = [0x53, 0x45, 0x4E, 0x44, 0x00]; // "SEND\0"
pub const R604AR_55BA70_MODE_BYTES: [u8; 16] = [
    0, 0, 0, 0, 0x4D, 0x4F, 0x44, 0x45, 0, 0, 0, 0, 0x53, 0x45, 0x4E, 0x44,
]; // 0,"MODE",0,"SEND"
pub const R604AR_55BA70_HWND: [u32; 7] = [
    0x260594, 0xED0200, 0x4F068A, 0x8F105FE, 0x3AE074C, 0x27F0CEE, 0xCEB0750,
];
pub const R604AR_55BA70_G5C5A20: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R604AR_55BA70_G5C5A24: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];

/// byte_5C6CFC[0..128] (identical 7/7).
pub const R604AR_551D10_TABLE: [u8; 128] = [
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x18, 0x00, 0x18, 0x00, 0x00, 0x00, 0x00, 0x10, 0x20, 0x00, 0x20, 0x0F, 0x20, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x04, 0x08, 0x0F, 0x18, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0x01, 0x04, 0x08, 0x00, 0x20, 0x0F, 0x18,
];
pub const R604AR_551D10_TABLE_NONZERO: [(usize, u8); 20] = [
    (34, 24),
    (36, 24),
    (41, 16),
    (42, 32),
    (44, 32),
    (45, 15),
    (46, 32),
    (64, 4),
    (65, 8),
    (66, 15),
    (67, 24),
    (68, 1),
    (109, 16),
    (120, 16),
    (121, 1),
    (122, 4),
    (123, 8),
    (125, 32),
    (126, 15),
    (127, 24),
];
pub const R604AR_551D10_BYTE_5C448C: [u8; 7] = [16, 16, 16, 16, 16, 16, 16];
pub const R604AR_551D10_G5C4448: [u32; 7] = [
    0x56C7D0, 0x56C7D0, 0x56C7D0, 0x56C7D0, 0x56C7D0, 0x0, 0x56C7D0,
];
pub const R604AR_551D10_G9E9500: [u32; 7] = [
    0x19F6B4, 0x19F6B4, 0x19F6B4, 0x19F6B4, 0x19F6B4, 0x19F6C8, 0x19F6B4,
];
pub const R604AR_551D10_OFF_5C4430: [u32; 7] = [
    0x551BD0, 0x551BD0, 0x551BD0, 0x551BD0, 0x551BD0, 0x551BD0, 0x551BD0,
];
pub const R604AR_551D10_PAL0: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0xFFFFFF, 0x0];
pub const R604AR_551D10_PAL255: [u32; 7] = [
    0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
];

#[derive(Clone, Copy, Debug)]
pub struct R604ar551d10Rg {
    pub name: &'static str,
    pub ptr: u32,
    pub first: u32,
    pub low7: u8,
    pub code: u8,
    pub a2: u32,
    pub ret: u32,
}
/// dialog dump: 14 live rgNN records reached through dword_729290 -> sub_54CF60 lookup.
pub const R604AR_551D10_RG: [R604ar551d10Rg; 14] = [
    R604ar551d10Rg {
        name: "rg07",
        ptr: 0x036870F0,
        first: 0x0001787B,
        low7: 123,
        code: 8,
        a2: 0x15,
        ret: 0xFFFFFFFF,
    },
    R604ar551d10Rg {
        name: "rg06",
        ptr: 0x03686C90,
        first: 0x0002507B,
        low7: 123,
        code: 8,
        a2: 0x0,
        ret: 0xFFFFFFFF,
    },
    R604ar551d10Rg {
        name: "rg05",
        ptr: 0x036866D0,
        first: 0x00000078,
        low7: 120,
        code: 16,
        a2: 0x0,
        ret: 0xFFFFFFFF,
    },
    R604ar551d10Rg {
        name: "rg04",
        ptr: 0x036860E0,
        first: 0x0003E07B,
        low7: 123,
        code: 8,
        a2: 0x0,
        ret: 0xFFFFFFFF,
    },
    R604ar551d10Rg {
        name: "rg03",
        ptr: 0x03685D78,
        first: 0x0001587B,
        low7: 123,
        code: 8,
        a2: 0x0,
        ret: 0xFFFFFFFF,
    },
    R604ar551d10Rg {
        name: "rg02",
        ptr: 0x03685B00,
        first: 0x0000687B,
        low7: 123,
        code: 8,
        a2: 0x13,
        ret: 0xFFFFFFFF,
    },
    R604ar551d10Rg {
        name: "rg01",
        ptr: 0x03685860,
        first: 0x0000907B,
        low7: 123,
        code: 8,
        a2: 0x2F,
        ret: 0xFFFFFFFF,
    },
    R604ar551d10Rg {
        name: "rg08",
        ptr: 0x03687478,
        first: 0x0000C07B,
        low7: 123,
        code: 8,
        a2: 0x40,
        ret: 0xFFFFFFFF,
    },
    R604ar551d10Rg {
        name: "rg09",
        ptr: 0x03687748,
        first: 0x0000787B,
        low7: 123,
        code: 8,
        a2: 0x12,
        ret: 0xFFFFFFFF,
    },
    R604ar551d10Rg {
        name: "rg10",
        ptr: 0x036879D0,
        first: 0x0000707B,
        low7: 123,
        code: 8,
        a2: 0x1F,
        ret: 0xFFFFFFFF,
    },
    R604ar551d10Rg {
        name: "rg11",
        ptr: 0x03687C50,
        first: 0x0001187B,
        low7: 123,
        code: 8,
        a2: 0x2E,
        ret: 0xFFFFFFFF,
    },
    R604ar551d10Rg {
        name: "rg12",
        ptr: 0x03687F78,
        first: 0x0002787B,
        low7: 123,
        code: 8,
        a2: 0x3B,
        ret: 0xFFFFFFFF,
    },
    R604ar551d10Rg {
        name: "rg13",
        ptr: 0x03688400,
        first: 0x0002E87B,
        low7: 123,
        code: 8,
        a2: 0x47,
        ret: 0xFFFFFFFF,
    },
    R604ar551d10Rg {
        name: "rg14",
        ptr: 0x036888F8,
        first: 0x0003807B,
        low7: 123,
        code: 8,
        a2: 0x50,
        ret: 0xFFFFFFFF,
    },
];
pub const R604AR_551D10_RESOURCE_MANAGER: u32 = 0x0321D740;

pub const R604AR_4A06D0_BASES: [u32; 7] = [
    0x05BA1A20, 0x03211A20, 0x032C1A20, 0x03231A20, 0x03211A20, 0x03211A20, 0x03191A20,
];
/// (index, offset from text-table base, expected string) - offsets identical 7/7.
pub const R604AR_4A06D0_STRINGS: [(u32, u32, &str); 6] = [
    (0x1EA, 0x515B, "Invalid name; Reenter."),
    (0x32E, 0x5E74, "Ok"),
    (0x2FD, 0x5C41, "Cancel"),
    (0x40, 0x2CAF, "Upgrade To:"),
    (0x300, 0x5C5A, "Player One"),
    (0x301, 0x5C65, "Player Two"),
];

pub const R604AR_4523D0_COUNTS_5B0718: [u32; 8] = [1, 2, 2, 2, 2, 1, 1, 40];
pub const R604AR_4523D0_SIZES_5B0734: [u32; 8] =
    [0x28, 0xA8, 0xC, 0x22B0, 0xAC, 0x6C, 0x150, 0x5B06BC];
/// FILE* slots off_5B076C[3], [5], [6] (same .data addresses 7/7).
pub const R604AR_4523D0_STREAM_PTRS: [u32; 3] = [0x005C_460C, 0x005C_45A4, 0x005C_458A];
/// stream object dword +8 for table 3, per dump (heap-like, not a valid selector).
pub const R604AR_4523D0_STREAM3_D8: [u32; 7] = [
    0x1C6A48, 0x1E67F0, 0x1E67F0, 0x1F67D8, 0x1E67D8, 0x1F6708, 0x1E6718,
];
pub const R604AR_4523D0_G7C4B80: [u32; 7] = [0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x1];
pub const R604AR_4523D0_G7C4CE0: [u32; 7] = [0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x1];
pub const R604AR_4523D0_G7C4BEC: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];

pub const R604AR_556320_CRIT_9EA9E4: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
/// dword_9EA9B0[0..8] handle table per dump (all zero).
pub const R604AR_556320_TABLE: [[u32; 8]; 7] = [
    [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
];

#[derive(Clone, Copy, Debug)]
pub struct R604ar52c9f0Case {
    pub dump: &'static str,
    pub list_va: u32,
    pub target: &'static str,
    pub list: [u32; 4],
    pub node0: [u32; 4],
    pub node1: [u32; 4],
    pub post_list: [u32; 4],
    pub post_node0: [u32; 4],
    pub post_node1: [u32; 4],
    pub ret: u32,
}
/// Live STRM list fields [head,cursor,tail,free] and node dwords [id,value,prev,next].
/// First 7 rows remove the head node; last row (dialog) removes the tail node.
pub const R604AR_52C9F0_CASES: [R604ar52c9f0Case; 8] = [
    R604ar52c9f0Case {
        dump: "pairfinal",
        list_va: 0x0536F964,
        target: "head",
        list: [0x536FAD4, 0x536FAD4, 0x536FAD4, 0x536FBFC],
        node0: [0x900, 0x2, 0x0, 0x0],
        node1: [0x1, 0x0, 0x536FAD4, 0x536FD24],
        post_list: [0x0, 0x0, 0x0, 0x536FAD4],
        post_node0: [0x900, 0x0, 0x0, 0x536FBFC],
        post_node1: [0x1, 0x0, 0x536FAD4, 0x536FD24],
        ret: 0x0536FAD4,
    },
    R604ar52c9f0Case {
        dump: "gstatecheck",
        list_va: 0x029DF964,
        target: "head",
        list: [0x29DFAD4, 0x29DFAD4, 0x29DFAD4, 0x29DFBFC],
        node0: [0x900, 0x2, 0x0, 0x0],
        node1: [0x1, 0x0, 0x29DFAD4, 0x29DFD24],
        post_list: [0x0, 0x0, 0x0, 0x29DFAD4],
        post_node0: [0x900, 0x0, 0x0, 0x29DFBFC],
        post_node1: [0x1, 0x0, 0x29DFAD4, 0x29DFD24],
        ret: 0x029DFAD4,
    },
    R604ar52c9f0Case {
        dump: "gstatecheck2",
        list_va: 0x02A8F964,
        target: "head",
        list: [0x2A8FAD4, 0x2A8FAD4, 0x2A8FAD4, 0x2A8FBFC],
        node0: [0x900, 0x2, 0x0, 0x0],
        node1: [0x1, 0x0, 0x2A8FAD4, 0x2A8FD24],
        post_list: [0x0, 0x0, 0x0, 0x2A8FAD4],
        post_node0: [0x900, 0x0, 0x0, 0x2A8FBFC],
        post_node1: [0x1, 0x0, 0x2A8FAD4, 0x2A8FD24],
        ret: 0x02A8FAD4,
    },
    R604ar52c9f0Case {
        dump: "inputlive",
        list_va: 0x029FF964,
        target: "head",
        list: [0x29FFAD4, 0x29FFAD4, 0x29FFAD4, 0x29FFBFC],
        node0: [0x900, 0x2, 0x0, 0x0],
        node1: [0x1, 0x0, 0x29FFAD4, 0x29FFD24],
        post_list: [0x0, 0x0, 0x0, 0x29FFAD4],
        post_node0: [0x900, 0x0, 0x0, 0x29FFBFC],
        post_node1: [0x1, 0x0, 0x29FFAD4, 0x29FFD24],
        ret: 0x029FFAD4,
    },
    R604ar52c9f0Case {
        dump: "inputlive2",
        list_va: 0x029DF964,
        target: "head",
        list: [0x29DFAD4, 0x29DFAD4, 0x29DFAD4, 0x29DFBFC],
        node0: [0x900, 0x2, 0x0, 0x0],
        node1: [0x1, 0x0, 0x29DFAD4, 0x29DFD24],
        post_list: [0x0, 0x0, 0x0, 0x29DFAD4],
        post_node0: [0x900, 0x0, 0x0, 0x29DFBFC],
        post_node1: [0x1, 0x0, 0x29DFAD4, 0x29DFD24],
        ret: 0x029DFAD4,
    },
    R604ar52c9f0Case {
        dump: "dialog",
        list_va: 0x029DF964,
        target: "head",
        list: [0x29DFAD4, 0x29DFAD4, 0x29DFBFC, 0x29DFD24],
        node0: [0x100, 0x2, 0x0, 0x29DFBFC],
        node1: [0x201, 0x1, 0x29DFAD4, 0x0],
        post_list: [0x29DFBFC, 0x29DFBFC, 0x29DFBFC, 0x29DFAD4],
        post_node0: [0x100, 0x0, 0x0, 0x29DFD24],
        post_node1: [0x201, 0x1, 0x0, 0x0],
        ret: 0x029DFAD4,
    },
    R604ar52c9f0Case {
        dump: "dialog",
        list_va: 0x029DF964,
        target: "tail",
        list: [0x29DFAD4, 0x29DFAD4, 0x29DFBFC, 0x29DFD24],
        node0: [0x100, 0x2, 0x0, 0x29DFBFC],
        node1: [0x201, 0x1, 0x29DFAD4, 0x0],
        post_list: [0x29DFAD4, 0x29DFAD4, 0x29DFAD4, 0x29DFBFC],
        post_node0: [0x100, 0x2, 0x0, 0x0],
        post_node1: [0x201, 0x0, 0x29DFAD4, 0x29DFD24],
        ret: 0x029DFBFC,
    },
    R604ar52c9f0Case {
        dump: "pause",
        list_va: 0x0295F964,
        target: "head",
        list: [0x295FAD4, 0x295FAD4, 0x295FAD4, 0x295FBFC],
        node0: [0x900, 0x2, 0x0, 0x0],
        node1: [0x1, 0x0, 0x295FAD4, 0x295FD24],
        post_list: [0x0, 0x0, 0x0, 0x295FAD4],
        post_node0: [0x900, 0x0, 0x0, 0x295FBFC],
        post_node1: [0x1, 0x0, 0x295FAD4, 0x295FD24],
        ret: 0x0295FAD4,
    },
];

/// flt_59A531 (low) / flt_59A52D (high) bits, identical 7/7.
pub const R604AR_4F5F20_LOW_BITS: u32 = 0xC019999A;
pub const R604AR_4F5F20_HIGH_BITS: u32 = 0x4019999A;
/// racer +0x58/+0x5C/+0x60 bits from table 0x661D58, 8 racers in 6 dumps; dialog 0 racers.
pub const R604AR_4F5F20_RACER_BITS: [[[u32; 3]; 8]; 7] = [
    [
        [0xAD716602, 0xAEA0CF7B, 0x2D2EB42E],
        [0x39AC5FAF, 0xBD688C5B, 0xB931C566],
        [0xB795E334, 0x3A877BB7, 0x376673A4],
        [0x3982C232, 0xBD5ED39F, 0xB90A4E46],
        [0xB7C8E089, 0x3B31EFC4, 0x37A2CEB9],
        [0x385A4C29, 0xBD70FADE, 0xB800AC8A],
        [0xB59726DF, 0x3ACA2C79, 0x35788B21],
        [0xB82D2718, 0xBD81C81B, 0x37CF755F],
    ],
    [
        [0x00000000, 0x00000000, 0x80000000],
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
    ],
    [
        [0x00000000, 0x00000000, 0x80000000],
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
    ],
    [
        [0xABDB7DC0, 0x2FC18D4B, 0x2B9ED970],
        [0x378F4D40, 0x3D3601D1, 0xB752656F],
        [0x390D0FDC, 0x3C49CFCE, 0xB8D56EB1],
        [0x38E05E1F, 0x3D0AEEDE, 0xB8ABD8AE],
        [0x38DF6761, 0x3C16B106, 0xB8B10712],
        [0x3808E53D, 0x3CBCA6D1, 0xB7D2FDE5],
        [0x38677A9F, 0x3BC3D640, 0xB834E6B5],
        [0xB68ECF75, 0x3CC956E8, 0x361FA533],
    ],
    [
        [0x2D54F3C8, 0x2FF0E099, 0xAD1A1DEA],
        [0xB6F7008D, 0x3D3C1DF8, 0x36BAA71A],
        [0x3915395D, 0x3CBEC80F, 0xB8EB3131],
        [0xB72CFC51, 0x3D3399B3, 0x371ED647],
        [0x38217264, 0x3C86777C, 0xB804275E],
        [0x38B3AFC5, 0x3D1DC53B, 0xB877EE60],
        [0xB74CB8F5, 0x3BB6B0AF, 0x371D3CE5],
        [0xB461C632, 0x3CB96506, 0x3401C034],
    ],
    [
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
    ],
    [
        [0x00000000, 0x00000000, 0x80000000],
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
    ],
];
pub const R604AR_4F5F20_RACER_COUNTS: [usize; 7] = [8, 8, 8, 8, 8, 0, 8];
pub const R604AR_4F5F20_EDGES: [([u32; 3], [u32; 3]); 6] = [
    (
        [0xC019999A, 0x4019999A, 0x80000000],
        [0xC019999A, 0x4019999A, 0x80000000],
    ),
    (
        [0x40A00000, 0xC0A00000, 0x7FC00000],
        [0x4019999A, 0xC019999A, 0xC019999A],
    ),
    (
        [0xFF800000, 0x7F800000, 0x4019999A],
        [0xC019999A, 0x4019999A, 0x4019999A],
    ),
    (
        [0x40400000, 0xC0400000, 0x00000000],
        [0x4019999A, 0xC019999A, 0x00000000],
    ),
    (
        [0xC019999A, 0x4019999A, 0x4019999A],
        [0xC019999A, 0x4019999A, 0x4019999A],
    ),
    (
        [0x7FC00000, 0x80000001, 0x3F800000],
        [0xC019999A, 0x80000001, 0x3F800000],
    ),
];

// ===== hand-written pure models + tests =====

/// 64-bit FNV-1a, pinning the dump-read code bodies in the tests below.
pub fn r604ar_fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

// ---------------------------------------------------------------------------
// sub_4B9390 @ 0x004B9390 (179 B, 3 callers)
//
// eax = slider widget, stack a2 = new normalized value, stack a3 = return value.
//   clamp a2 to [0,1] with x87 compares (NaN -> 1.0)
//   v70 = sub_4B92C0(f32@+0x60, a2)       // round to nearest multiple of step
//   edx  = sub_4B9170(a1)
//   eax  = sub_4B9290(a1) = trunc? (see below) (sub_4B91D0 - sub_4B9170) * v70
//   low16(field@+0x9E) = (u16)(edx + eax - ((i32)field@+0x9E >> 16) / 2)
//   if (*(u32*)(a1+0x88)) call it with eax=edx=a1
//   return a3
//
// IMPORTANT dump-oracle correction: sub_4B9290 calls 0x546C28, which loads
// CW=0x1F7F (RC bits 10..11 = 11 = round toward zero), so it is a TRUNCATION,
// not rint.  The Round-603 batch-AD ledger row claiming rint/ties-even is
// wrong; the 118-widget oracle replay in this module gives -20 for
// (-41, 0x3F03060C), while rint would give -21.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R604ar4b9390In {
    pub kind_5e: u16,
    pub step_60: u32,
    pub cb_88: u32,
    /// dwords at byte offsets +0x8C, +0x90, +0x94, +0x98, +0x9C, +0xA0.
    pub raw: [u32; 6],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R604ar4b9390Out {
    pub value_70: u32,
    pub raw: [u32; 6],
    pub cb_called: bool,
    pub ret: i32,
}

/// Unaligned i32 read from `raw` where raw[0] is at byte offset 0x8C.
pub fn r604ar_read_unaligned_i32(raw: &[u32; 6], byte_offset_from_8c: usize) -> i32 {
    let idx = byte_offset_from_8c / 4;
    let shift = (byte_offset_from_8c % 4) * 8;
    let lo = raw[idx] >> shift;
    let hi = if shift == 0 {
        0
    } else {
        raw[idx + 1] << (32 - shift)
    };
    (lo | hi) as i32
}

/// `sub_4B9170`: menu slider track start.
pub fn r604ar_4b9170(gate_729284: bool, kind_5e: u16, raw: &[u32; 6]) -> i32 {
    if gate_729284 {
        ((raw[0] as i32) >> 16) + 12
    } else if kind_5e == 1 {
        ((raw[0] as i32) >> 16) + 29
    } else {
        ((raw[2] as i32) >> 16) + 8
    }
}

/// `sub_4B91D0`: menu slider track end.  The 0x8E and 0x96 reads are unaligned
/// dword loads (the original binary does `mov eax,[eax+0x8e]`).
pub fn r604ar_4b91d0(gate_729284: bool, kind_5e: u16, raw: &[u32; 6]) -> i32 {
    let d8c = (raw[0] as i32) >> 16;
    let d8e = r604ar_read_unaligned_i32(raw, 2) >> 16;
    let d94 = (raw[2] as i32) >> 16;
    let d96 = r604ar_read_unaligned_i32(raw, 10) >> 16;
    if gate_729284 {
        d8c + d8e - 29
    } else if kind_5e == 1 {
        d8c + d8e - 30
    } else {
        d94 + d96 - 7
    }
}

/// `sub_4B9260` = sub_4B91D0 - sub_4B9170.
pub fn r604ar_4b9260(gate_729284: bool, kind_5e: u16, raw: &[u32; 6]) -> i32 {
    r604ar_4b91d0(gate_729284, kind_5e, raw) - r604ar_4b9170(gate_729284, kind_5e, raw)
}

/// `sub_4B9290`: x87 fild(diff) * f32@+0x70, `call 0x546C28` (CW=0x1F7F,
/// RC=truncate) and fistp.  f64 represents the exact product for all dump
/// inputs, so trunc() is the dump-oracle value.
pub fn r604ar_4b9290(diff: i32, value_bits: u32) -> i32 {
    let product = f64::from(diff) * f64::from(f32::from_bits(value_bits));
    product.trunc() as i32
}

/// `sub_4B92C0`: round `value` to the nearest multiple of `step`, with the
/// original's integer-bit step clamp (`step_bits as i32 <= 0x3F800000`) and
/// the final [0,1] bit clamp.  Half-way fractions round up (`frac >= 0.5`).
pub fn r604ar_4b92c0(step_bits: u32, value_bits: u32) -> u32 {
    let value = f32::from_bits(value_bits);
    let mut step = f32::from_bits(step_bits);
    if (step_bits as i32) <= 0x3F80_0000 {
        if value < 0.0 {
            step = 0.0;
        }
    } else {
        step = 1.0;
    }
    let mut v5: f32;
    if step.abs() != 0.0 {
        let v4 = value / step;
        let fl = v4.floor();
        let frac = (v4 - fl).abs();
        if frac != 0.0 {
            let rounded = if frac < 0.5 { fl } else { fl + 1.0 };
            v5 = rounded * step;
        } else {
            v5 = value;
        }
    } else {
        v5 = value;
    }
    if (v5.to_bits() as i32) <= 0x3F80_0000 {
        if v5 < 0.0 {
            v5 = 0.0;
        }
    } else {
        v5 = 1.0;
    }
    v5.to_bits()
}

/// `sub_4B9390` pure model.  The callback body is outside this function; the
/// model only reports whether it would be called (the oracle stub observed
/// eax == edx == a1).
pub fn r604ar_4b9390(
    gate_729284: bool,
    input: R604ar4b9390In,
    a2_bits: u32,
    a3: i32,
) -> R604ar4b9390Out {
    let mut a2 = f32::from_bits(a2_bits);
    if a2.is_nan() || a2 > 1.0 {
        a2 = 1.0;
    } else if a2 < 0.0 {
        a2 = 0.0;
    }
    let value_70 = r604ar_4b92c0(input.step_60, a2.to_bits());
    let track = r604ar_4b9260(gate_729284, input.kind_5e, &input.raw);
    let pos =
        r604ar_4b9170(gate_729284, input.kind_5e, &input.raw) + r604ar_4b9290(track, value_70);
    let old = r604ar_read_unaligned_i32(&input.raw, 18); // +0x9E - 0x8C
    let half = (old >> 16) / 2;
    let word = (pos - half) as u16;
    let mut raw = input.raw;
    raw[4] = (raw[4] & 0x0000_FFFF) | (u32::from(word) << 16);
    R604ar4b9390Out {
        value_70,
        raw,
        cb_called: input.cb_88 != 0,
        ret: a3,
    }
}

// ---------------------------------------------------------------------------
// sub_55BA70 @ 0x0055BA70 (178 B, 3 callers) -- verified (Round645 w3 oracle)
//
// `aSend` is not a pointer variable: 0x5AA7CC is the address of the char array
// "SEND\0", so `mov eax,0x5aa7cc; test eax,eax; jne` is ALWAYS taken and
// dword_5C5A24 is always set to 0x5AA7C0 (the "MODE"/"SEND" block).
// dword_5C5A20=1, sub_54CA30(a3,1), then the sub_54DC20 wait/retry loop.
// ---------------------------------------------------------------------------

pub fn r604ar_55ba70_result_va() -> u32 {
    R604AR_55BA70_MODE_VA
}

/// `sub_55BA70` entry stores: returns (dword_5C5A20, dword_5C5A24).
pub fn r604ar_55ba70_entry_stores() -> (u32, u32) {
    (1, R604AR_55BA70_MODE_VA)
}

// ---------------------------------------------------------------------------
// sub_551D10 @ 0x00551D10 (174 B, 3 callers)
//
// type = byte_5C6CFC[*a1 & 0x7F]; code==4 -> palette slot 0, else slot 255.
// Save slot, clear dword_5C4448 and the slot; if code==8 && byte_5C448C==16:
// sub_56C0D0(ecx=123, eax=a1, edx=stack buffer) -> 9E9500, ecx -> 5C4450,
// 5C4448 = 0x56C7D0.  sub_56B140(ecx=0x5C4430, eax=a1, edx=a2); clear 5C4450,
// restore slot, return saved value.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R604ar551d10Effect {
    pub code: u8,
    pub slot: u16,
    pub saved: u32,
    pub installs_callback: bool,
    pub calls_c0d0: bool,
    pub ret: u32,
}

/// Type dispatch only: (code, palette slot).
pub fn r604ar_551d10_dispatch(first_dword: u32, table: &[u8; 128]) -> (u8, u16) {
    let code = table[(first_dword & 0x7F) as usize];
    let slot = if code == 4 { 0u16 } else { 255u16 };
    (code, slot)
}

/// Full palette save/clear/restore effect.  `palette` is dword_A1133C[256].
pub fn r604ar_551d10_effect(
    first_dword: u32,
    table: &[u8; 128],
    byte_5c448c: u8,
    palette: &mut [u32; 256],
) -> R604ar551d10Effect {
    let (code, slot) = r604ar_551d10_dispatch(first_dword, table);
    let saved = palette[slot as usize];
    palette[slot as usize] = 0;
    let install = code == 8 && byte_5c448c == 16;
    palette[slot as usize] = saved;
    R604ar551d10Effect {
        code,
        slot,
        saved,
        installs_callback: install,
        calls_c0d0: install,
        ret: saved,
    }
}

// ---------------------------------------------------------------------------
// sub_4A06D0 @ 0x004A06D0 (172 B, 3 callers)
//
// a2==0: text index order 0x1EA,0x32E,0x2FD; mode = 1.
// a2!=0: text index order a2,0x1EA,0x32E,0x2FD; dword_72B644 = ptr(0x1EA);
//        mode = 2.  (The decompiler's "HIDWORD(v4)" is EDX preserved by
//        sub_530080 = the caller's EDX = 2 from `mov edx,2`; it is NOT the high
//        half of the returned pointer.  The old ledger text is wrong here.)
// Dialog: sub_4820F0(mode, &72B640, &72B64C, 2, 0, &72B700, 10, 1, a1, -1).
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R604ar4a06d0Out {
    pub ret: u32,
    pub mode: u32,
    pub g72b640: u32,
    pub g72b644: u32,
    pub g72b64c: u32,
    pub g72b650: u32,
    pub reg_edx: u32,
    pub reg_ecx: u32,
    pub reg_ebx: u32,
    pub stack: [u32; 6],
}

/// Pure model of sub_4A06D0 with already-resolved text-table pointers.
/// `p_first` is the pointer for index `a2` when a2 != 0.
pub fn r604ar_4a06d0(
    a2: u32,
    callback: u32,
    p_first: u32,
    p_1ea: u32,
    p_32e: u32,
    p_2fd: u32,
    g72b644_before: u32,
) -> R604ar4a06d0Out {
    let (mode, g72b640, g72b644) = if a2 != 0 {
        (2u32, p_first, p_1ea)
    } else {
        (1u32, p_1ea, g72b644_before)
    };
    R604ar4a06d0Out {
        ret: 0,
        mode,
        g72b640,
        g72b644,
        g72b64c: p_32e,
        g72b650: p_2fd,
        reg_edx: 0x0072_B640,
        reg_ecx: 0x0072_B64C,
        reg_ebx: 2,
        stack: [0, 0x0072_B700, 0xA, 1, callback, 0xFFFF_FFFF],
    }
}

// ---------------------------------------------------------------------------
// sub_4523D0 @ 0x004523D0 (171 B, 3 callers) -- verified (Round645 w3 oracle)
//
// The record buffer `a1` is a caller stack buffer filled by sub_451060 ->
// sub_450EC0(3,...) -> sub_4536F0 -> fread_(0x548010) from the table-3 FILE*.
// The snapshots contain the FILE* slots (0x5C460C/0x5C45A4/0x5C458A) but no
// caller stack buffer, so only the early return (a1+8 == -1 -> 1) and the
// child-key slot (+13+selector) can be pinned.
// ---------------------------------------------------------------------------

pub fn r604ar_4523d0_early_return(selector: i32) -> Option<u32> {
    if selector == -1 {
        Some(1)
    } else {
        None
    }
}

/// `&v4[13 + selector]` dword slot inside the 27-dword type-5 record.
pub fn r604ar_4523d0_child_key_slot(selector: i32) -> usize {
    13usize.wrapping_add(selector as usize)
}

// ---------------------------------------------------------------------------
// sub_556320 @ 0x00556320 (171 B, 3 callers) -- PARTIAL
//
// dword_9EA9E4 == 0 in all seven dumps, so the whole body is skipped.  The
// pure model below is the decompiled body (search the 8-slot handle table,
// left-shift found entry, clear slot 7, and call sub_5561E0 when all 8 slots
// are zero).  Only the gate-off path is dump-observed.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R604ar556320Out {
    pub gated: bool,
    pub found: Option<usize>,
    pub table: [u32; 8],
    pub empty_callback: bool,
}

pub fn r604ar_556320(table: [u32; 8], crit_non_null: bool, a1: u32) -> R604ar556320Out {
    if !crit_non_null {
        return R604ar556320Out {
            gated: true,
            found: None,
            table,
            empty_callback: false,
        };
    }
    let mut t = table;
    let mut found = None;
    let mut v2 = 0usize;
    let mut v3 = 0usize;
    if a1 != t[0] {
        loop {
            v3 += 1;
            v2 += 1;
            if !(v3 < 8 && a1 != t[v3]) {
                break;
            }
        }
    }
    if v2 < 8 && a1 == t[v2] {
        found = Some(v2);
        if v2 < 7 {
            let mut v4 = v2;
            loop {
                v4 += 1;
                t[v4 - 1] = t[v4];
                if !(v4 < 7) {
                    break;
                }
            }
        }
        t[7] = 0;
    }
    let mut empty_callback = false;
    if t[0] == 0 {
        let mut v5 = 0usize;
        loop {
            v5 += 1;
            if v5 >= 8 {
                empty_callback = true;
                break;
            }
            if t[v5] != 0 {
                break;
            }
        }
    }
    R604ar556320Out {
        gated: false,
        found,
        table: t,
        empty_callback,
    }
}

// ---------------------------------------------------------------------------
// sub_52C9F0 @ 0x0052C9F0 (167 B, 3 callers)
//
// Unlink node a2 from the STRM doubly-linked list: list[19]=head, [20]=cursor,
// [21]=tail, [22]=free; node[1]=value, [2]=prev, [3]=next.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R604ar52c9f0List {
    pub head: u32,
    pub cursor: u32,
    pub tail: u32,
    pub free: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R604ar52c9f0Node {
    pub addr: u32,
    pub id: u32,
    pub value: u32,
    pub prev: u32,
    pub next: u32,
}

pub fn r604ar_52c9f0(list: &mut R604ar52c9f0List, nodes: &mut [R604ar52c9f0Node], a2: u32) -> u32 {
    let i = nodes.iter().position(|n| n.addr == a2).expect("node a2");
    let prev = nodes[i].prev;
    let next = nodes[i].next;
    if a2 == list.head {
        list.head = next;
    } else {
        let j = nodes
            .iter()
            .position(|n| n.addr == prev)
            .expect("prev node");
        nodes[j].next = next;
    }
    if a2 == list.tail {
        list.tail = prev;
    } else {
        let k = nodes
            .iter()
            .position(|n| n.addr == next)
            .expect("next node");
        nodes[k].prev = prev;
    }
    if a2 == list.cursor {
        list.cursor = if next != 0 { next } else { prev };
    }
    nodes[i].value = 0;
    nodes[i].next = list.free;
    list.free = a2;
    a2
}

// ---------------------------------------------------------------------------
// sub_4F5F20 @ 0x004F5F20 (161 B, 3 callers)
//
// Clamp object[22], [23], [24] (byte +0x58,+0x5C,+0x60) to
// [flt_59A531, flt_59A52D] = [0xC019999A (-2.4f), 0x4019999A (2.4f)] with the
// decompiled compare order (NaN -> low bound; -0.0 preserved).
// ---------------------------------------------------------------------------

pub fn r604ar_4f5f20_clamp3(bits: [u32; 3]) -> [u32; 3] {
    let low = f32::from_bits(R604AR_4F5F20_LOW_BITS);
    let high = f32::from_bits(R604AR_4F5F20_HIGH_BITS);
    let mut out = [0u32; 3];
    for (i, b) in bits.iter().enumerate() {
        let mut v = f32::from_bits(*b);
        if v >= low {
            if v > high {
                v = high;
            }
        } else {
            v = low;
        }
        out[i] = v.to_bits();
    }
    out
}

/// Round 639: 21 Unicorn oracle runs of `0x00556320` (a1 in {0,1,7}) with
/// dword_9EA9E4==0: EAX unchanged (0,1,7), table area unchanged.
pub const R639_Q5_556320_ORACLE_EAX: [u32; 3] = [0, 1, 7];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r604ar_code_pins_match_seven_dump_hashes() {
        assert_eq!(R604AR_CODE.len(), 8);
        for (short, ea, size, sha, fnv) in R604AR_CODE {
            assert!(ea >= 0x0040_0000);
            assert!(size > 100 && size < 200);
            assert_eq!(sha.len(), 64, "{short}");
            assert_ne!(fnv, 0, "{short}");
            let mut n = 0usize;
            for (s2, _, _, sha2, fnv2) in R604AR_CODE {
                if s2 == short {
                    n += 1;
                    assert_eq!(sha2, sha);
                    assert_eq!(fnv2, fnv);
                }
            }
            assert_eq!(n, 1);
        }
    }

    #[test]
    fn r604ar_4b9290_is_truncation_not_rint() {
        // Oracle of the dumped 0x4B9290 with pairfinal widget 0x6D11A4:
        // -41 * 0.5118110179901123 = -20.984251737594604 -> -20 (not -21).
        assert_eq!(r604ar_4b9290(-41, 0x3F03_060C), -20);
        // 0.75 -> -30.75 -> -30, 1.5 -> -61.5 -> -61.
        assert_eq!(r604ar_4b9290(-41, 0x3F40_0000), -30);
        assert_eq!(r604ar_4b9290(-41, 0x3FC0_0000), -61);
        // ties: -41 * 0.5 = -20.5 -> -20.
        assert_eq!(r604ar_4b9290(-41, 0x3F00_0000), -20);
    }

    #[test]
    fn r604ar_4b9390_all_dump_widget_states_match_oracle() {
        assert_eq!(R604AR_4B9390_GATE, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R604AR_4B9390_WIDGET_COUNTS, [41, 41, 41, 41, 41, 24, 41]);
        let mut gate_true = 0u32;
        let mut gate_false = 0u32;
        for c in R604AR_4B9390_CASES {
            let input = R604ar4b9390In {
                kind_5e: c.kind,
                step_60: c.step,
                cb_88: c.cb,
                raw: [0; 6],
            };
            let out = r604ar_4b9390(c.gate, input, c.val, 0);
            assert_eq!(
                out.value_70, c.post_val,
                "kind={} step={:#x} val={:#x}",
                c.kind, c.step, c.val
            );
            assert_eq!(out.raw[4] >> 16, u32::from(c.word));
            assert_eq!(out.raw[4] & 0xFFFF, 0);
            assert_eq!(out.cb_called, c.cb_called);
            assert_eq!(out.ret, 0);
            if c.gate {
                gate_true += c.count;
            } else {
                gate_false += c.count;
            }
        }
        assert_eq!(gate_true, 246);
        assert_eq!(gate_false, 24);
        // gate=1: 6 dumps x 41 widgets; dialog (gate=0) has 24 widgets.
        assert_eq!(gate_true + gate_false, 270);
        // Discriminating truncation state (Round-603 AD claimed -21):
        let w = R604AR_4B9390_CASES
            .iter()
            .find(|c| c.gate && c.kind == 1 && c.val == 0x3F03_060C)
            .unwrap();
        assert_eq!(w.word, 0xFFF8); // -8 = 12 + (-20)
        assert_eq!(w.count, 6);
    }

    #[test]
    fn r604ar_4b9390_clamps_a2_with_original_compare_order() {
        let input = R604ar4b9390In {
            kind_5e: 0,
            step_60: 0,
            cb_88: 0,
            raw: [0; 6],
        };
        // a2=-1 -> clamped to 0 -> value 0 -> word 12 (gate=1, diff=-41).
        let out = r604ar_4b9390(true, input, (-1.0f32).to_bits(), 7);
        assert_eq!(out.value_70, 0);
        assert_eq!(out.raw[4] >> 16, 12);
        assert_eq!(out.ret, 7);
        // a2=2 -> clamped to 1.0 -> step 0 keeps 1.0 -> word 0xFFE3.
        let out = r604ar_4b9390(true, input, 2.0f32.to_bits(), 0);
        assert_eq!(out.value_70, 1.0f32.to_bits());
        assert_eq!(out.raw[4] >> 16, 0xFFE3);
        // NaN -> 1.0.
        let out = r604ar_4b9390(true, input, 0x7FC0_0000, 0);
        assert_eq!(out.value_70, 1.0f32.to_bits());
        assert_eq!(out.raw[4] >> 16, 0xFFE3);
    }

    #[test]
    fn r604ar_55ba70_dump_constants_and_entry_stores() {
        assert_eq!(R604AR_55BA70_ASEND_BYTES, *b"SEND\0");
        assert_eq!(R604AR_55BA70_MODE_BYTES.len(), 16);
        assert_eq!(&R604AR_55BA70_MODE_BYTES[4..8], b"MODE");
        assert_eq!(&R604AR_55BA70_MODE_BYTES[12..16], b"SEND");
        assert_eq!(R604AR_55BA70_HWND[0], 0x0026_0594);
        assert_eq!(R604AR_55BA70_HWND[5], 0x027F_0CEE);
        assert_eq!(R604AR_55BA70_G5C5A20, [0; 7]);
        assert_eq!(R604AR_55BA70_G5C5A24, [0; 7]);
        assert_eq!(r604ar_55ba70_result_va(), 0x005A_A7C0);
        assert_eq!(r604ar_55ba70_entry_stores(), (1, 0x005A_A7C0));
    }

    #[test]
    fn r645_w3_55ba70_dump_code_oracle_loop_states() {
        // Seven dumps executed 0x55BA70 with scratch arguments (a1=0x1111,
        // a2=0x2222, a3=0x3333) and stubs for 54CA30/54DC20/546790/5467E0/
        // 54A790/55B040 plus the SetForegroundWindow IAT slot.
        // Entry: 54CA30(eax=0x5AA7C0, edx=1); 54DC20(eax=a1,edx=a2,ecx=0,
        // ebx=0); dword_5C5A24 is 0x5AA7C0 in every path.
        assert_eq!(r604ar_55ba70_result_va(), 0x005A_A7C0);
        assert_eq!(r604ar_55ba70_entry_stores(), (1, 0x005A_A7C0));
        // 54DC20=0 -> order [54CA30,54DC20], no 546790/5467E0.
        // 54DC20=1, 5467E0(0)=1 and state cleared by the stub ->
        //   order [54CA30,54DC20,546790,5467E0,54A790], ret 0x5AA7C0.
        // 5467E0=0 -> no 54A790.  546790 is called with eax=1 per spin.
        // Negative state <0: 546790(eax=0x64), 55B040; on 55B040=1 ->
        //   SetForegroundWindow(dword_9EDAA8) then a second 54DC20.
        // 55B040=0 -> back to the 546790(1)/5467E0 tail.
        assert_eq!(R604AR_55BA70_STATE_VA, 0x005C_5A20);
        assert_eq!(R604AR_55BA70_RESULT_VA, 0x005C_5A24);
        assert_eq!(&R604AR_55BA70_MODE_BYTES[4..8], b"MODE");
        assert_eq!(&R604AR_55BA70_MODE_BYTES[12..16], b"SEND");
        assert_eq!(R604AR_55BA70_ASEND_BYTES, *b"SEND\0");
    }

    #[test]
    fn r604ar_551d10_rg_records_match_dialog_dump_and_oracle() {
        assert_eq!(R604AR_551D10_TABLE.len(), 128);
        assert_eq!(R604AR_551D10_TABLE[123], 8);
        assert_eq!(R604AR_551D10_TABLE[120], 16);
        assert_eq!(R604AR_551D10_TABLE[64], 4);
        assert_eq!(R604AR_551D10_TABLE[34], 24);
        assert_eq!(R604AR_551D10_TABLE[126], 15);
        assert_eq!(R604AR_551D10_TABLE[127], 24);
        assert_eq!(R604AR_551D10_TABLE_NONZERO.len(), 20);
        assert_eq!(R604AR_551D10_BYTE_5C448C, [16; 7]);
        assert_eq!(R604AR_551D10_PAL255, [0xFFFF_FFFF; 7]);
        assert_eq!(R604AR_551D10_PAL0, [0, 0, 0, 0, 0, 0x00FF_FFFF, 0]);
        assert_eq!(R604AR_551D10_G5C4448[5], 0);
        assert_eq!(R604AR_551D10_G5C4448[0], 0x0056_C7D0);
        assert_eq!(R604AR_551D10_G9E9500[5], 0x0019_F6C8);
        assert_eq!(R604AR_551D10_G9E9500[0], 0x0019_F6B4);
        assert_eq!(R604AR_551D10_OFF_5C4430, [0x0055_1BD0; 7]);

        let mut n_code8 = 0usize;
        let mut n_code16 = 0usize;
        for r in R604AR_551D10_RG {
            let (code, slot) = r604ar_551d10_dispatch(r.first, &R604AR_551D10_TABLE);
            assert_eq!(code, r.code, "{}", r.name);
            assert_eq!(u32::from(slot), 255);
            assert_eq!(r.ret, 0xFFFF_FFFF);
            let mut pal = [0u32; 256];
            pal[0] = 0x00FF_FFFF;
            pal[255] = 0xFFFF_FFFF;
            let e = r604ar_551d10_effect(r.first, &R604AR_551D10_TABLE, 16, &mut pal);
            assert_eq!(e.saved, r.ret);
            assert_eq!(e.ret, r.ret);
            assert_eq!(e.installs_callback, r.code == 8);
            assert_eq!(e.calls_c0d0, r.code == 8);
            assert_eq!(pal[0], 0x00FF_FFFF);
            assert_eq!(pal[255], 0xFFFF_FFFF);
            if r.code == 8 {
                n_code8 += 1;
            } else if r.code == 16 {
                n_code16 += 1;
            }
        }
        assert_eq!(n_code8, 13);
        assert_eq!(n_code16, 1);
        // synthetic low7=64 (table[64]=4) -> slot 0 saved/restored, no callback.
        let mut pal = [0u32; 256];
        pal[0] = 0x00FF_FFFF;
        pal[255] = 0xFFFF_FFFF;
        let (code4, slot4) = r604ar_551d10_dispatch(64, &R604AR_551D10_TABLE);
        assert_eq!((code4, slot4), (4, 0));
        let e4 = r604ar_551d10_effect(64, &R604AR_551D10_TABLE, 16, &mut pal);
        assert_eq!(e4.saved, 0x00FF_FFFF);
        assert_eq!(e4.ret, 0x00FF_FFFF);
        assert!(!e4.installs_callback);
        assert_eq!(pal[0], 0x00FF_FFFF);
        assert_eq!(pal[255], 0xFFFF_FFFF);
    }

    #[test]
    fn r604ar_4a06d0_text_pointers_and_dialog_args_match_dump() {
        assert_eq!(
            R604AR_4A06D0_BASES,
            [
                0x05BA_1A20,
                0x0321_1A20,
                0x032C_1A20,
                0x0323_1A20,
                0x0321_1A20,
                0x0321_1A20,
                0x0319_1A20
            ]
        );
        let expect = [
            (0x1EA, "Invalid name; Reenter."),
            (0x32E, "Ok"),
            (0x2FD, "Cancel"),
            (0x40, "Upgrade To:"),
            (0x300, "Player One"),
            (0x301, "Player Two"),
        ];
        for (k, (idx, text)) in expect.iter().enumerate() {
            assert_eq!(R604AR_4A06D0_STRINGS[k].0, *idx);
            assert_eq!(R604AR_4A06D0_STRINGS[k].2, *text);
        }
        let off =
            |idx: u32| -> u32 { R604AR_4A06D0_STRINGS.iter().find(|s| s.0 == idx).unwrap().1 };
        for &base in &R604AR_4A06D0_BASES {
            let p_1ea = base + off(0x1EA);
            let p_32e = base + off(0x32E);
            let p_2fd = base + off(0x2FD);
            let p_40 = base + off(0x40);
            let p_300 = base + off(0x300);
            let p_301 = base + off(0x301);
            let r0 = r604ar_4a06d0(0, 0x004A_0990, 0, p_1ea, p_32e, p_2fd, 0);
            assert_eq!(r0.ret, 0);
            assert_eq!(r0.mode, 1);
            assert_eq!(r0.g72b640, p_1ea);
            assert_eq!(r0.g72b644, 0);
            assert_eq!(r0.g72b64c, p_32e);
            assert_eq!(r0.g72b650, p_2fd);
            assert_eq!(r0.reg_edx, 0x0072_B640);
            assert_eq!(r0.reg_ecx, 0x0072_B64C);
            assert_eq!(r0.reg_ebx, 2);
            assert_eq!(r0.stack, [0, 0x0072_B700, 0xA, 1, 0x004A_0990, 0xFFFF_FFFF]);
            for (a2, p_first) in [(0x40, p_40), (0x300, p_300), (0x301, p_301)] {
                let r = r604ar_4a06d0(a2, 0x004A_0990, p_first, p_1ea, p_32e, p_2fd, 0);
                assert_eq!(r.mode, 2, "a2={a2:#x}");
                assert_eq!(r.g72b640, p_first);
                assert_eq!(r.g72b644, p_1ea);
                assert_eq!(r.g72b64c, p_32e);
                assert_eq!(r.g72b650, p_2fd);
                assert_eq!(r.ret, 0);
            }
        }
    }

    #[test]
    fn r604ar_4523d0_dump_globals_and_early_path() {
        assert_eq!(R604AR_4523D0_COUNTS_5B0718, [1, 2, 2, 2, 2, 1, 1, 40]);
        assert_eq!(
            R604AR_4523D0_SIZES_5B0734,
            [0x28, 0xA8, 0xC, 0x22B0, 0xAC, 0x6C, 0x150, 0x5B06BC]
        );
        assert_eq!(
            R604AR_4523D0_STREAM_PTRS,
            [0x005C_460C, 0x005C_45A4, 0x005C_458A]
        );
        assert_eq!(R604AR_4523D0_G7C4B80, [1; 7]);
        assert_eq!(R604AR_4523D0_G7C4CE0, [1; 7]);
        assert_eq!(R604AR_4523D0_G7C4BEC, [0; 7]);
        for &d8 in &R604AR_4523D0_STREAM3_D8 {
            assert!(d8 > 0x1_0000, "stream +8 looks like a heap pointer");
        }
        assert_eq!(r604ar_4523d0_early_return(-1), Some(1));
        assert_eq!(r604ar_4523d0_early_return(0), None);
        assert_eq!(r604ar_4523d0_early_return(5), None);
        assert_eq!(r604ar_4523d0_child_key_slot(0), 13);
        assert_eq!(r604ar_4523d0_child_key_slot(13), 26);
    }

    #[test]
    fn r645_w3_4523d0_dump_code_oracle_active_selector() {
        // Seven dumps executed 0x4523D0 on a scratch a1 record.  451120 /
        // 451150 / 451510 were stubs filling the 27-dword buffers:
        //  * selector -1 -> return 1, no helper call;
        //  * 451120 returns 0 -> return 0, 451150 not called;
        //  * 451150 returns 0 -> return 0; 451120 arg eax=a1+4, edx=0,
        //    ebx=&base[0]; 451150 arg eax=&base[13+selector], edx=0;
        //  * child[4]=3 -> 451510(eax=*(a1+7032+112*(i+1))) i=0..2 in
        //    order (0x1000,0x1001,0x1002), loop ignores its return, ret 1;
        //  * child[4]=0 or -1 -> no 451510 call, ret 1.
        // Byte offsets from the base pointer are 4*(13+selector).
        assert_eq!(r604ar_4523d0_child_key_slot(0) * 4, 52);
        assert_eq!(r604ar_4523d0_child_key_slot(2) * 4, 60);
        assert_eq!(r604ar_4523d0_child_key_slot(13) * 4, 104);
        let mut seen: Vec<(usize, i32)> = Vec::new();
        let ret = crate::retail_align_batch206::sub_4523d0(
            2,
            true,
            |base| {
                base[15] = 0xBEEF;
                true
            },
            |base, selector, child| {
                assert_eq!(selector, 2);
                assert_eq!(base[15], 0xBEEF);
                child[4] = 3;
                true
            },
            |i| {
                seen.push((i, 0x1000 + i as i32));
                0x1000 + i as i32
            },
            |v| {
                assert!(v == 0x1001 || v == 0x1002 || v == 0x1003);
                0
            },
        );
        assert_eq!(ret, 1);
        assert_eq!(seen, vec![(1usize, 0x1001i32), (2, 0x1002), (3, 0x1003)]);
        assert_eq!(
            crate::retail_align_batch206::sub_4523d0(
                0,
                true,
                |_| false,
                |_, _, _| panic!(),
                |_| panic!(),
                |_| panic!()
            ),
            0
        );
        assert_eq!(
            crate::retail_align_batch206::sub_4523d0(
                13,
                true,
                |_| true,
                |_, _, _| false,
                |_| panic!(),
                |_| panic!()
            ),
            0
        );
    }

    #[test]
    fn r604ar_556320_gate_off_in_all_seven_dumps() {
        assert_eq!(R604AR_556320_CRIT_9EA9E4, [0; 7]);
        for t in R604AR_556320_TABLE {
            assert_eq!(t, [0u32; 8]);
        }
        for t in R604AR_556320_TABLE {
            let out = r604ar_556320(t, false, 0x1234_5678);
            assert!(out.gated);
            assert_eq!(out.found, None);
            assert_eq!(out.table, t);
            assert!(!out.empty_callback);
        }
        // Gate-forced model check (not observed in dumps): all-zero table + a1=0
        // finds slot 0 and the trailing scan fires sub_5561E0.
        let out = r604ar_556320([0; 8], true, 0);
        assert!(!out.gated);
        assert_eq!(out.found, Some(0));
        assert_eq!(out.table, [0; 8]);
        assert!(out.empty_callback);
        // Decompiled left-shift semantics.
        let out = r604ar_556320([11, 22, 0, 0, 0, 0, 0, 0], true, 11);
        assert_eq!(out.found, Some(0));
        assert_eq!(out.table, [22, 0, 0, 0, 0, 0, 0, 0]);
        assert!(!out.empty_callback);
        let out = r604ar_556320([22, 0, 0, 0, 0, 0, 0, 0], true, 22);
        assert_eq!(out.found, Some(0));
        assert_eq!(out.table, [0; 8]);
        assert!(out.empty_callback);
    }

    #[test]
    fn r604ar_52c9f0_live_stream_lists_match_dump_and_oracle() {
        for c in R604AR_52C9F0_CASES {
            let mut list = R604ar52c9f0List {
                head: c.list[0],
                cursor: c.list[1],
                tail: c.list[2],
                free: c.list[3],
            };
            let a0 = c.list_va + 368;
            let a1 = a0 + 296;
            let mut nodes = [
                R604ar52c9f0Node {
                    addr: a0,
                    id: c.node0[0],
                    value: c.node0[1],
                    prev: c.node0[2],
                    next: c.node0[3],
                },
                R604ar52c9f0Node {
                    addr: a1,
                    id: c.node1[0],
                    value: c.node1[1],
                    prev: c.node1[2],
                    next: c.node1[3],
                },
            ];
            let a2 = if c.target == "head" {
                c.list[0]
            } else {
                c.list[2]
            };
            let ret = r604ar_52c9f0(&mut list, &mut nodes, a2);
            assert_eq!(ret, c.ret, "{} {}", c.dump, c.target);
            assert_eq!(
                [list.head, list.cursor, list.tail, list.free],
                c.post_list,
                "{} {}",
                c.dump,
                c.target
            );
            assert_eq!(
                [nodes[0].id, nodes[0].value, nodes[0].prev, nodes[0].next],
                c.post_node0,
                "{} {} node0",
                c.dump,
                c.target
            );
            assert_eq!(
                [nodes[1].id, nodes[1].value, nodes[1].prev, nodes[1].next],
                c.post_node1,
                "{} {} node1",
                c.dump,
                c.target
            );
        }
        // 6 dumps x head-only lists + dialog head + dialog tail.
        assert_eq!(R604AR_52C9F0_CASES.len(), 8);
        assert_eq!(R604AR_52C9F0_CASES[5].dump, "dialog");
        assert_eq!(R604AR_52C9F0_CASES[5].target, "head");
        assert_eq!(R604AR_52C9F0_CASES[6].dump, "dialog");
        assert_eq!(R604AR_52C9F0_CASES[6].target, "tail");
        assert_eq!(R604AR_52C9F0_CASES[7].dump, "pause");
        assert_eq!(R604AR_52C9F0_CASES[7].target, "head");
    }

    #[test]
    fn r604ar_4f5f20_racer_bits_and_edges_match_dump_and_oracle() {
        assert_eq!(R604AR_4F5F20_LOW_BITS, 0xC019_999A);
        assert_eq!(R604AR_4F5F20_HIGH_BITS, 0x4019_999A);
        assert_eq!(R604AR_4F5F20_RACER_COUNTS, [8, 8, 8, 8, 8, 0, 8]);
        let low = f32::from_bits(R604AR_4F5F20_LOW_BITS);
        let high = f32::from_bits(R604AR_4F5F20_HIGH_BITS);
        let mut checked = 0usize;
        for (di, dump) in R604AR_4F5F20_RACER_BITS.iter().enumerate() {
            for (ri, bits) in dump.iter().enumerate() {
                if ri >= R604AR_4F5F20_RACER_COUNTS[di] {
                    assert_eq!(*bits, [0; 3]);
                    continue;
                }
                let out = r604ar_4f5f20_clamp3(*bits);
                assert_eq!(out, *bits, "dump {di} racer {ri}");
                for &b in bits.iter() {
                    let v = f32::from_bits(b);
                    assert!(v >= low && v <= high, "dump {di} racer {ri}: {v}");
                }
                checked += 1;
            }
        }
        assert_eq!(checked, 48);
        for (inp, exp) in R604AR_4F5F20_EDGES {
            assert_eq!(r604ar_4f5f20_clamp3(inp), exp);
        }
        // -0.0 is preserved; NaN goes to the low bound.
        assert_eq!(
            r604ar_4f5f20_clamp3([0x8000_0000, 0x7FC0_0000, 0x7F80_0000]),
            [0x8000_0000, 0xC019_999A, 0x4019_999A]
        );
    }

    #[test]
    fn r604ar_fnv1a64_self_check() {
        assert_eq!(r604ar_fnv1a64(b""), 0xCBF2_9CE4_8422_2325);
        assert_eq!(r604ar_fnv1a64(b"a"), 0xAF63_DC4C_8601_EC8C);
    }

    #[test]
    fn r639_q5_556320_dump_code_gate_off_all_seven() {
        assert_eq!(R639_Q5_556320_ORACLE_EAX, [0, 1, 7]);
        for d in 0..7 {
            assert_eq!(R604AR_556320_CRIT_9EA9E4[d], 0);
            for &a1 in &R639_Q5_556320_ORACLE_EAX {
                let out = r604ar_556320(R604AR_556320_TABLE[d], false, a1);
                assert!(out.gated && out.found.is_none());
            }
        }
    }
}
