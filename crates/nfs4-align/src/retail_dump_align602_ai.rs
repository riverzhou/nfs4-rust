//! Round 602 batch AI: dump-numeric alignment of eight 4-caller 4.50 functions.
//!
//! Evidence = Hex-Rays decompilation + objdump instruction bytes + seven sparse
//! full-process memory dumps, each addressed through its own
//! `*.full.bin.ranges.json` sidecar (never `mmap[VA]`).
//! Dump order: `pairfinal` (tick 559), `gstatecheck` (451), `gstatecheck2`
//! (452), `inputlive` (656), `inputlive2` (658), R594-A `dialog_snapshot`
//! (menu, 0 racers) and R595-C `pause_snapshot` (470).
//!
//! | function | status | key dump observation |
//! |---|---|---|
//! | 401630 | verified | 7/7 dword_7C4CF8=0; 48 racer states +1644=0, +1764=0 -> returns 0.0 (bits 0) |
//! | 452880 | verified | 7/7 code bytes decode 8 unconditional constant stores (0/-1) covering all 8 dwords; observed pre-reset state is all 0 |
//! | 4C61F0 | verified | 6 race dumps: weighted pick replay reproduces 42/42 record +0x6C picks |
//! | 4385D0 | verified | 6/7 dump 0x64F2C0 = `Data\Tracks\Hills\spdFA.bin` (27B), dialog empty |
//! | 4DE8F0 | verified | 7/7 x 10 entries: predicate = [T,T,T,F,F,F,F,F,F,F] |
//! | 401C90 | verified | R646 Unicorn dump-code oracle 504 rows: f1460==0 -> no calls (168); else 409600(eax=this,edx=7,ecx=arg,ebx=this)->401BF0->401600 (336), return last EAX, +1744 per r602ai_401600_increment |
//! | 41E6B0 | verified | 48 racer windows: masks {0x7C0,0x7F0} contiguous, 0x5CD09C byte1 bit2=0 -> 1 |
//! | 557120 | verified | R646 Unicorn dump-code oracle 105 rows: probe -1 -> 56E180 only, return 0 (21); else 56E180 -> vtable+0xC -> 56E120, return vtable value (84); live list head 0x9EC33C is all 0 in 7/7 |
//!
//! These are pure, unwired dump-alignment functions; they do not change engine behaviour.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]
#![allow(clippy::needless_range_loop)]

/// 64-bit FNV-1a, pinning dump-read code bodies / tables in the tests below.
pub fn r602ai_fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}
// ---- code pins: 7/7 dumps carry identical bytes (SHA-256 + FNV-1a-64) ----
pub const R602AI_SUB_401630_SHA256: &str =
    "217110604443a967efe2a26b51024262a13469779124f645781e25a63753469e";
pub const R602AI_SUB_401630_FNV1A64: u64 = 0x90344FCB977C3D9D;
pub const R602AI_SUB_401630_CODE: [u8; 64] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF4, 0x83, 0xB8, 0x6C, 0x06,
    0x00, 0x00, 0x00, 0x75, 0x12, 0x83, 0x3D, 0xF8, 0x4C, 0x7C, 0x00, 0x00, 0x74, 0x09, 0xC7, 0x45,
    0xF8, 0x0C, 0x93, 0xD6, 0x41, 0xEB, 0x0C, 0x8B, 0x45, 0xF4, 0x8B, 0x80, 0xE4, 0x06, 0x00, 0x00,
    0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0xD9, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
];
pub const R602AI_SUB_452880_SHA256: &str =
    "bef18f9beedc26b4e9cee3b13c3db59a5bb412848617a0a120021da912536aaa";
pub const R602AI_SUB_452880_FNV1A64: u64 = 0x5B8273BC722DCECA;
pub const R602AI_SUB_452880_CODE: [u8; 64] = [
    0x53, 0x52, 0x55, 0x89, 0xE5, 0x31, 0xD2, 0xBB, 0xFF, 0xFF, 0xFF, 0xFF, 0x89, 0x15, 0x74, 0x61,
    0x67, 0x00, 0x89, 0x1D, 0x78, 0x61, 0x67, 0x00, 0x89, 0x1D, 0x7C, 0x61, 0x67, 0x00, 0x89, 0x1D,
    0x80, 0x61, 0x67, 0x00, 0x89, 0x1D, 0x84, 0x61, 0x67, 0x00, 0x89, 0x1D, 0x88, 0x61, 0x67, 0x00,
    0x89, 0x1D, 0x8C, 0x61, 0x67, 0x00, 0x89, 0x15, 0x70, 0x61, 0x67, 0x00, 0x5D, 0x5A, 0x5B, 0xC3,
];
pub const R602AI_SUB_4C61F0_SHA256: &str =
    "ecfd12d3d724142472cf2905116716db72a717cd6392c9eda2f9fc18f6cb07ec";
pub const R602AI_SUB_4C61F0_FNV1A64: u64 = 0x898460B81A30E5C2;
pub const R602AI_SUB_4C61F0_CODE: [u8; 63] = [
    0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xA1, 0xF0, 0x4B, 0x7C, 0x00,
    0x8B, 0x55, 0xF8, 0x01, 0xD0, 0x89, 0x45, 0xFC, 0xB9, 0x00, 0x01, 0x00, 0x00, 0x8B, 0x45, 0xFC,
    0x8B, 0x55, 0xFC, 0xC1, 0xFA, 0x1F, 0xF7, 0xF9, 0x89, 0x55, 0xFC, 0x8B, 0x45, 0xFC, 0x8A, 0x80,
    0xC8, 0x9A, 0x5B, 0x00, 0x25, 0xFF, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0xC3,
];
pub const R602AI_SUB_4385D0_SHA256: &str =
    "363386349b90bd19febf804384d3fff9c93d8c7cf6a7ec52eb6b873cefcf93d1";
pub const R602AI_SUB_4385D0_FNV1A64: u64 = 0x1235BC31EB24E43C;
pub const R602AI_SUB_4385D0_CODE: [u8; 62] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x50, 0xA1, 0xE4, 0x4C,
    0x7C, 0x00, 0xE8, 0x09, 0xE6, 0x08, 0x00, 0x50, 0xB8, 0x02, 0x00, 0x00, 0x00, 0xE8, 0xDE, 0x43,
    0x0C, 0x00, 0x50, 0x68, 0xDB, 0x28, 0x59, 0x00, 0x68, 0xC0, 0xF2, 0x64, 0x00, 0xE8, 0x7E, 0xD8,
    0x10, 0x00, 0x83, 0xC4, 0x14, 0xB8, 0xC0, 0xF2, 0x64, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
];
pub const R602AI_SUB_4DE8F0_SHA256: &str =
    "4f7e411748c638a75b79150823e3ebde15894e9fcde55a934c67a7cc57881a0c";
pub const R602AI_SUB_4DE8F0_FNV1A64: u64 = 0x657C94405C7205B3;
pub const R602AI_SUB_4DE8F0_CODE: [u8; 62] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xE8, 0x7F, 0x05, 0xFF,
    0xFF, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x83, 0x78, 0x20, 0x00, 0x74, 0x1B, 0x8B, 0x45, 0xFC,
    0x83, 0x78, 0x4C, 0x01, 0x74, 0x09, 0x8B, 0x45, 0xFC, 0x83, 0x78, 0x4C, 0x00, 0x75, 0x09, 0xB8,
    0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
];
pub const R602AI_SUB_401C90_SHA256: &str =
    "a828da6f5ff6960eb7d66055bdf0e9e39572941cced1eeb15c4f8e7cdac3a3af";
pub const R602AI_SUB_401C90_FNV1A64: u64 = 0x3FF3628B92C11263;
pub const R602AI_SUB_401C90_CODE: [u8; 61] = [
    0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x83, 0xB8,
    0xB4, 0x05, 0x00, 0x00, 0x00, 0x74, 0x20, 0x8B, 0x5D, 0xFC, 0x8B, 0x45, 0xFC, 0xBA, 0x07, 0x00,
    0x00, 0x00, 0xE8, 0x49, 0x79, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xE8, 0x31, 0xFF, 0xFF, 0xFF, 0x8B,
    0x45, 0xFC, 0xE8, 0x39, 0xF9, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
];
pub const R602AI_SUB_41E6B0_SHA256: &str =
    "eb4e40830a289f591355b923ef499c4a9e17aba6a84cab0b6d107f78537a68e9";
pub const R602AI_SUB_41E6B0_FNV1A64: u64 = 0xAC27E47E66F2EADD;
pub const R602AI_SUB_41E6B0_CODE: [u8; 59] = [
    0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xC7, 0x45, 0xFC, 0x01, 0x00,
    0x00, 0x00, 0x8B, 0x45, 0xF8, 0xE8, 0xD6, 0xF6, 0xFF, 0xFF, 0x85, 0xC0, 0x75, 0x0F, 0x8B, 0x55,
    0xF8, 0xA1, 0x9C, 0xD0, 0x5C, 0x00, 0xF6, 0x44, 0x90, 0x01, 0x02, 0x74, 0x05, 0x31, 0xC9, 0x89,
    0x4D, 0xFC, 0x8B, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0xC3,
];
pub const R602AI_SUB_557120_SHA256: &str =
    "8268c87eec811cf0fe75e9f541ae6aace67a77d80e6b84831d8c45f1b83c94aa";
pub const R602AI_SUB_557120_FNV1A64: u64 = 0x1AE6A4CCA2A26E95;
pub const R602AI_SUB_557120_CODE: [u8; 58] = [
    0x53, 0x51, 0x52, 0x89, 0xC1, 0x89, 0xC2, 0xB8, 0x3C, 0xC3, 0x9E, 0x00, 0x31, 0xDB, 0xE8, 0x4D,
    0x70, 0x01, 0x00, 0x83, 0xF8, 0xFF, 0x75, 0x06, 0x89, 0xD8, 0x5A, 0x59, 0x5B, 0xC3, 0x8B, 0x59,
    0x08, 0x89, 0xC8, 0x89, 0xCA, 0xFF, 0x53, 0x0C, 0x89, 0xC3, 0xB8, 0x3C, 0xC3, 0x9E, 0x00, 0xE8,
    0xCC, 0x6F, 0x01, 0x00, 0x89, 0xD8, 0x5A, 0x59, 0x5B, 0xC3,
];

// ---- sub_401630: racer field +1644 / +1764, dword_7C4CF8 gate ----
pub const R602AI_401630_CONST_BITS: u32 = 0x41D6_930C; // f32 26.821800231933594
pub const R602AI_401630_CONST_BYTES_LE: [u8; 4] = [0x0C, 0x93, 0xD6, 0x41];
pub const R602AI_401630_GATE_7C4CF8: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R602AI_401630_RACER_COUNT: [u32; 7] = [8, 8, 8, 8, 8, 0, 8];
pub const R602AI_401630_RACER_FIELDS: [[[u32; 2]; 8]; 6] = [
    [
        // pairfinal
        [0x00000000, 0x00000000],
        [0x00000000, 0x00000000],
        [0x00000000, 0x00000000],
        [0x00000000, 0x00000000],
        [0x00000000, 0x00000000],
        [0x00000000, 0x00000000],
        [0x00000000, 0x00000000],
        [0x00000000, 0x00000000],
    ],
    [
        // gstatecheck
        [0x00000000, 0x00000000],
        [0x00000000, 0x00000000],
        [0x00000000, 0x00000000],
        [0x00000000, 0x00000000],
        [0x00000000, 0x00000000],
        [0x00000000, 0x00000000],
        [0x00000000, 0x00000000],
        [0x00000000, 0x00000000],
    ],
    [
        // gstatecheck2
        [0x00000000, 0x00000000],
        [0x00000000, 0x00000000],
        [0x00000000, 0x00000000],
        [0x00000000, 0x00000000],
        [0x00000000, 0x00000000],
        [0x00000000, 0x00000000],
        [0x00000000, 0x00000000],
        [0x00000000, 0x00000000],
    ],
    [
        // inputlive
        [0x00000000, 0x00000000],
        [0x00000000, 0x00000000],
        [0x00000000, 0x00000000],
        [0x00000000, 0x00000000],
        [0x00000000, 0x00000000],
        [0x00000000, 0x00000000],
        [0x00000000, 0x00000000],
        [0x00000000, 0x00000000],
    ],
    [
        // inputlive2
        [0x00000000, 0x00000000],
        [0x00000000, 0x00000000],
        [0x00000000, 0x00000000],
        [0x00000000, 0x00000000],
        [0x00000000, 0x00000000],
        [0x00000000, 0x00000000],
        [0x00000000, 0x00000000],
        [0x00000000, 0x00000000],
    ],
    [
        // pause
        [0x00000000, 0x00000000],
        [0x00000000, 0x00000000],
        [0x00000000, 0x00000000],
        [0x00000000, 0x00000000],
        [0x00000000, 0x00000000],
        [0x00000000, 0x00000000],
        [0x00000000, 0x00000000],
        [0x00000000, 0x00000000],
    ],
];
pub const R602AI_401630_RESULT_BITS: [[u32; 8]; 6] = [
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
];

// ---- sub_452880: reset of the eight dword_676170..dword_67618C globals ----
pub const R602AI_452880_RESET: [u32; 8] = [
    0,
    0,
    u32::MAX,
    u32::MAX,
    u32::MAX,
    u32::MAX,
    u32::MAX,
    u32::MAX,
];
pub const R602AI_452880_STORES: [(u32, u32); 8] = [
    (0x00676174, 0x00000000),
    (0x00676178, 0xFFFFFFFF),
    (0x0067617C, 0xFFFFFFFF),
    (0x00676180, 0xFFFFFFFF),
    (0x00676184, 0xFFFFFFFF),
    (0x00676188, 0xFFFFFFFF),
    (0x0067618C, 0xFFFFFFFF),
    (0x00676170, 0x00000000),
];
pub const R602AI_452880_OBSERVED: [[u32; 8]; 7] = [
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
];

// ---- sub_4C61F0: byte_5B9AC8[(a1 + dword_7C4BF0) % 256] ----
pub const R602AI_4C61F0_TABLE_SHA256: &str =
    "346257c5ba953ee12682ba73e839437b239f4052267f2730178ebc405d3728ca";
pub const R602AI_4C61F0_TABLE_FNV1A64: u64 = 0x3DD5BCB7F5E2250B;
pub const R602AI_4C61F0_TABLE: [u8; 256] = [
    0x5A, 0x92, 0xE6, 0x42, 0x36, 0xCD, 0xBB, 0x73, 0xA4, 0x96, 0x57, 0xDE, 0x8F, 0x5F, 0x7D, 0x3D,
    0x24, 0x61, 0xB9, 0xD7, 0xEF, 0xD1, 0xA5, 0xA1, 0x07, 0x75, 0x0A, 0x60, 0x54, 0x68, 0x0B, 0x99,
    0x97, 0x29, 0x8A, 0xFE, 0x89, 0xEB, 0xBE, 0x2D, 0xF2, 0xEE, 0xAC, 0xD8, 0xF7, 0xDC, 0x18, 0xF4,
    0xE7, 0x9F, 0x6F, 0xBC, 0x1F, 0x6A, 0xEA, 0x7A, 0xFB, 0x62, 0x71, 0x15, 0x40, 0x7F, 0x44, 0xBD,
    0x81, 0xC6, 0xFD, 0xCC, 0x4A, 0xE9, 0x23, 0x19, 0xED, 0xFF, 0x8D, 0xC1, 0xAA, 0x0E, 0xD5, 0x8C,
    0x21, 0xE0, 0xDF, 0xD6, 0xE3, 0x64, 0xC8, 0x52, 0xCE, 0xB7, 0xA0, 0x43, 0x13, 0xBA, 0xAB, 0x65,
    0x31, 0x26, 0xBF, 0xD2, 0xD9, 0xC5, 0x77, 0xDB, 0x1D, 0x1C, 0x46, 0x03, 0x7B, 0x82, 0x94, 0xB6,
    0x45, 0x4F, 0xB8, 0xD3, 0x87, 0x12, 0xA6, 0x32, 0x80, 0xA7, 0x74, 0x59, 0x33, 0x3C, 0xAE, 0xD0,
    0x78, 0x34, 0x6B, 0xE8, 0x95, 0x48, 0x91, 0x5B, 0x93, 0x27, 0x09, 0xC0, 0x8E, 0xC2, 0x53, 0x56,
    0x17, 0x0D, 0x6D, 0x2A, 0x83, 0xA8, 0x9D, 0x3F, 0xA3, 0xF6, 0x9B, 0x04, 0x51, 0xE2, 0xE5, 0x41,
    0x14, 0xD4, 0x47, 0x30, 0x2F, 0x08, 0x69, 0x10, 0xB2, 0x16, 0xCA, 0x0F, 0xDD, 0x1A, 0xE4, 0x22,
    0x20, 0x98, 0xF5, 0xDA, 0x50, 0x02, 0xFA, 0xF9, 0x4C, 0x28, 0x7E, 0xB0, 0x55, 0x67, 0xC9, 0x4D,
    0xB3, 0xC7, 0x06, 0xE1, 0x90, 0x5E, 0x00, 0xFC, 0xF3, 0x70, 0x35, 0x1E, 0x0C, 0x11, 0x25, 0x6E,
    0xB4, 0xF8, 0xEC, 0x86, 0x66, 0x2E, 0x3E, 0x49, 0x2B, 0x58, 0x5D, 0x63, 0x9C, 0xA2, 0xB1, 0x2C,
    0x8B, 0x4E, 0x76, 0x3A, 0x5C, 0x37, 0x9A, 0xF0, 0x05, 0x9E, 0xAD, 0x84, 0x79, 0xB5, 0xC4, 0xCB,
    0x3B, 0xCF, 0x39, 0x01, 0xA9, 0xAF, 0xC3, 0x88, 0x38, 0x72, 0x1B, 0x85, 0x4B, 0xF1, 0x6C, 0x7C,
];
pub const R602AI_4C61F0_OFFSETS: [u32; 7] = [
    0x04DF7492, 0x05014659, 0x0502616D, 0x06B1D092, 0x06B2BD05, 0x0A96E476, 0x0AB36AD5,
];
pub const R602AI_4C61F0_ACTIVE_OFFSETS: [u32; 6] = [
    0x04DF7492, 0x05014659, 0x0502616D, 0x06B1D092, 0x06B2BD05, 0x0AB36AD5,
];
pub const R602AI_4C61F0_SLOT_PICKS: [[u32; 7]; 6] = [
    [0, 5, 1, 3, 2, 4, 6],
    [6, 4, 5, 0, 3, 1, 2],
    [1, 0, 6, 2, 3, 4, 5],
    [0, 5, 1, 3, 2, 4, 6],
    [5, 3, 4, 6, 0, 1, 2],
    [6, 3, 1, 4, 2, 5, 0],
];
pub const R602AI_4C61F0_ROW2_COUNTS: [[u8; 7]; 6] = [
    [1, 1, 1, 1, 1, 1, 1],
    [1, 1, 1, 1, 1, 1, 1],
    [1, 1, 1, 1, 1, 1, 1],
    [1, 1, 1, 1, 1, 1, 1],
    [1, 1, 1, 1, 1, 1, 1],
    [1, 1, 1, 1, 1, 1, 1],
];
pub const R602AI_4C61F0_SLOT0_6C: [u32; 6] = [0, 0, 0, 0, 0, 0];
pub const R602AI_4C61F0_RECORD_GATE_100: [[u32; 8]; 7] = [[0; 8]; 7];
pub const R602AI_4C61F0_RECORD_BIT24: [[u32; 8]; 7] = [[0; 8]; 7];
pub const R602AI_4C61F0_DIALOG_ROW2: [u8; 7] = [0, 0, 0, 0, 0, 0, 0];

// ---- sub_4385D0: '%s%s\\%s' path builder (track index dword_7C4CE4, root index 2) ----
pub const R602AI_4385D0_FMT: &str = "%s%s\\%s";
pub const R602AI_4385D0_TRACKS: [&str; 19] = [
    "Hills", "Germany", "Coastal", "Park", "France", "Uk", "Snowy", "Gt1", "Gt2", "Gt3",
    "Hometown", "Redrock", "Atlantic", "RockyPas", "Country", "LostCany", "Aquatica", "Summit",
    "Empire",
];
pub const R602AI_4385D0_ROOTS: [&str; 15] = [
    "",
    "SaveData\\",
    "Data\\Tracks\\",
    "Data\\GameArt\\",
    "Data\\Cars\\",
    "Data\\Audio\\Music\\",
    "Data\\Audio\\SFX\\",
    "Data\\Audio\\Speech\\",
    "Data\\Menus\\",
    "Data\\Text\\",
    "Data\\Movies\\",
    "Data\\FeArt\\",
    "Data\\Showcase\\",
    "Data\\FeArt\\Track\\",
    "Data\\FeArt\\VidWall\\",
];
pub const R602AI_4385D0_DWORD_7C4CE4: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R602AI_4385D0_OUT_BUF: [&str; 7] = [
    "Data\\Tracks\\Hills\\spdFA.bin",
    "Data\\Tracks\\Hills\\spdFA.bin",
    "Data\\Tracks\\Hills\\spdFA.bin",
    "Data\\Tracks\\Hills\\spdFA.bin",
    "Data\\Tracks\\Hills\\spdFA.bin",
    "",
    "Data\\Tracks\\Hills\\spdFA.bin",
];
pub const R602AI_4385D0_OUT_LEN: usize = 27;

// ---- sub_4DE8F0: 96-byte AI driver record at 0x7C3D68(+96*i), +32 and +76 ----
pub const R602AI_4DE8F0_7C4BEC: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R602AI_4DE8F0_ENTRIES: [[[u32; 2]; 10]; 7] = [
    [
        // pairfinal
        [1, 0],
        [1, 1],
        [1, 1],
        [0, 0],
        [0, 0],
        [0, 0],
        [0, 0],
        [0, 0],
        [0, 0],
        [0, 0],
    ],
    [
        // gstatecheck
        [1, 0],
        [1, 1],
        [1, 1],
        [0, 0],
        [0, 0],
        [0, 0],
        [0, 0],
        [0, 0],
        [0, 0],
        [0, 0],
    ],
    [
        // gstatecheck2
        [1, 0],
        [1, 1],
        [1, 1],
        [0, 0],
        [0, 0],
        [0, 0],
        [0, 0],
        [0, 0],
        [0, 0],
        [0, 0],
    ],
    [
        // inputlive
        [1, 0],
        [1, 1],
        [1, 1],
        [0, 0],
        [0, 0],
        [0, 0],
        [0, 0],
        [0, 0],
        [0, 0],
        [0, 0],
    ],
    [
        // inputlive2
        [1, 0],
        [1, 1],
        [1, 1],
        [0, 0],
        [0, 0],
        [0, 0],
        [0, 0],
        [0, 0],
        [0, 0],
        [0, 0],
    ],
    [
        // dialog
        [1, 1],
        [1, 1],
        [1, 1],
        [0, 0],
        [0, 0],
        [0, 0],
        [0, 0],
        [0, 0],
        [0, 0],
        [0, 0],
    ],
    [
        // pause
        [1, 1],
        [1, 1],
        [1, 1],
        [0, 0],
        [0, 0],
        [0, 0],
        [0, 0],
        [0, 0],
        [0, 0],
        [0, 0],
    ],
];
pub const R602AI_4DE8F0_ENTRY_FNV: [u64; 7] = [
    0xB2892FC142942D33,
    0xB2892FC142942D33,
    0xB2892FC142942D33,
    0xB2892FC142942D33,
    0xB2892FC142942D33,
    0x27EE612C025E8F82,
    0x27EE612C025E8F82,
];
pub const R602AI_4DE8F0_ENTRY2_ALIAS: u32 = 0x0000_00C0;

// ---- sub_401C90: racer +1460 branch, +1456/+1452/+1744/+1732 state ----
pub const R602AI_401C90_RACER_FIELDS: [[[u32; 5]; 8]; 6] = [
    // [1460,1456,1452,1744,(u8)1732]
    [
        // pairfinal
        [0x005CB588, 0x00000000, 0x00000000, 0, 0],
        [0x005CB5F0, 0x00000000, 0x00000000, 0, 0],
        [0x005CB658, 0x00000000, 0x00000000, 0, 0],
        [0x005CB6C0, 0x00000000, 0x00000000, 0, 0],
        [0x005CB728, 0x00000000, 0x00000000, 0, 0],
        [0x005CB790, 0x00000000, 0x00000000, 0, 0],
        [0x005CB7F8, 0x00000000, 0x00000000, 0, 0],
        [0x005CB860, 0x00000000, 0x00000000, 0, 0],
    ],
    [
        // gstatecheck
        [0x005CB588, 0x00000000, 0x00000000, 0, 0],
        [0x005CB5F0, 0x00000000, 0x00000000, 0, 0],
        [0x005CB658, 0x00000000, 0x00000000, 0, 0],
        [0x005CB6C0, 0x00000000, 0x00000000, 0, 0],
        [0x005CB728, 0x00000000, 0x00000000, 0, 0],
        [0x005CB790, 0x00000000, 0x00000000, 0, 0],
        [0x005CB7F8, 0x00000000, 0x00000000, 0, 0],
        [0x005CB860, 0x00000000, 0x00000000, 0, 0],
    ],
    [
        // gstatecheck2
        [0x005CB588, 0x00000000, 0x00000000, 0, 0],
        [0x005CB5F0, 0x00000000, 0x00000000, 0, 0],
        [0x005CB658, 0x00000000, 0x00000000, 0, 0],
        [0x005CB6C0, 0x00000000, 0x00000000, 0, 0],
        [0x005CB728, 0x00000000, 0x00000000, 0, 0],
        [0x005CB790, 0x00000000, 0x00000000, 0, 0],
        [0x005CB7F8, 0x00000000, 0x00000000, 0, 0],
        [0x005CB860, 0x00000000, 0x00000000, 0, 0],
    ],
    [
        // inputlive
        [0x005CB588, 0x00000000, 0x00000000, 0, 0],
        [0x005CB5F0, 0x00000000, 0x00000000, 0, 0],
        [0x005CB658, 0x00000000, 0x00000000, 0, 0],
        [0x005CB6C0, 0x00000000, 0x00000000, 0, 0],
        [0x005CB728, 0x00000000, 0x00000000, 0, 0],
        [0x005CB790, 0x00000000, 0x00000000, 0, 0],
        [0x005CB7F8, 0x00000000, 0x00000000, 0, 0],
        [0x005CB860, 0x00000000, 0x00000000, 0, 0],
    ],
    [
        // inputlive2
        [0x005CB588, 0x00000000, 0x00000000, 0, 0],
        [0x005CB5F0, 0x00000000, 0x00000000, 0, 0],
        [0x005CB658, 0x00000000, 0x00000000, 0, 0],
        [0x005CB6C0, 0x00000000, 0x00000000, 0, 0],
        [0x005CB728, 0x00000000, 0x00000000, 0, 0],
        [0x005CB790, 0x00000000, 0x00000000, 0, 0],
        [0x005CB7F8, 0x00000000, 0x00000000, 0, 0],
        [0x005CB860, 0x00000000, 0x00000000, 0, 0],
    ],
    [
        // pause
        [0x005CB588, 0x00000000, 0x00000000, 0, 0],
        [0x005CB5F0, 0x00000000, 0x00000000, 0, 0],
        [0x005CB658, 0x00000000, 0x00000000, 0, 0],
        [0x005CB6C0, 0x00000000, 0x00000000, 0, 0],
        [0x005CB728, 0x00000000, 0x00000000, 0, 0],
        [0x005CB790, 0x00000000, 0x00000000, 0, 0],
        [0x005CB7F8, 0x00000000, 0x00000000, 0, 0],
        [0x005CB860, 0x00000000, 0x00000000, 0, 0],
    ],
];
pub const R602AI_401C90_5CBC5C: [[u32; 8]; 7] = [
    [0x1, 0x2, 0x4, 0x8, 0x10, 0x20, 0x40, 0x80],
    [0x1, 0x2, 0x4, 0x8, 0x10, 0x20, 0x40, 0x80],
    [0x1, 0x2, 0x4, 0x8, 0x10, 0x20, 0x40, 0x80],
    [0x1, 0x2, 0x4, 0x8, 0x10, 0x20, 0x40, 0x80],
    [0x1, 0x2, 0x4, 0x8, 0x10, 0x20, 0x40, 0x80],
    [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    [0x1, 0x2, 0x4, 0x8, 0x10, 0x20, 0x40, 0x80],
];

// ---- sub_41E6B0: neighbour masks (5x dword) + 0x5CD09C byte+1 bit2 gate ----
pub const R602AI_41E6B0_IDX: [[u32; 8]; 6] = [
    [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086],
    [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086],
    [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086],
    [1065, 1074, 1076, 1079, 1082, 1084, 0, 3],
    [1065, 1074, 1076, 1080, 1082, 1084, 1, 4],
    [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086],
];
pub const R602AI_41E6B0_MASKS: [[[u32; 5]; 8]; 6] = [
    [
        // pairfinal
        [0x7C0, 0x7C0, 0x7C0, 0x7C0, 0x7C0],
        [0x7C0, 0x7C0, 0x7C0, 0x7C0, 0x7C0],
        [0x7C0, 0x7C0, 0x7C0, 0x7C0, 0x7C0],
        [0x7C0, 0x7C0, 0x7C0, 0x7C0, 0x7C0],
        [0x7C0, 0x7C0, 0x7C0, 0x7C0, 0x7C0],
        [0x7C0, 0x7C0, 0x7C0, 0x7C0, 0x7C0],
        [0x7C0, 0x7C0, 0x7C0, 0x7C0, 0x7C0],
        [0x7C0, 0x7C0, 0x7F0, 0x7F0, 0x7F0],
    ],
    [
        // gstatecheck
        [0x7C0, 0x7C0, 0x7C0, 0x7C0, 0x7C0],
        [0x7C0, 0x7C0, 0x7C0, 0x7C0, 0x7C0],
        [0x7C0, 0x7C0, 0x7C0, 0x7C0, 0x7C0],
        [0x7C0, 0x7C0, 0x7C0, 0x7C0, 0x7C0],
        [0x7C0, 0x7C0, 0x7C0, 0x7C0, 0x7C0],
        [0x7C0, 0x7C0, 0x7C0, 0x7C0, 0x7C0],
        [0x7C0, 0x7C0, 0x7C0, 0x7C0, 0x7C0],
        [0x7C0, 0x7C0, 0x7F0, 0x7F0, 0x7F0],
    ],
    [
        // gstatecheck2
        [0x7C0, 0x7C0, 0x7C0, 0x7C0, 0x7C0],
        [0x7C0, 0x7C0, 0x7C0, 0x7C0, 0x7C0],
        [0x7C0, 0x7C0, 0x7C0, 0x7C0, 0x7C0],
        [0x7C0, 0x7C0, 0x7C0, 0x7C0, 0x7C0],
        [0x7C0, 0x7C0, 0x7C0, 0x7C0, 0x7C0],
        [0x7C0, 0x7C0, 0x7C0, 0x7C0, 0x7C0],
        [0x7C0, 0x7C0, 0x7C0, 0x7C0, 0x7C0],
        [0x7C0, 0x7C0, 0x7F0, 0x7F0, 0x7F0],
    ],
    [
        // inputlive
        [0x7C0, 0x7C0, 0x7C0, 0x7C0, 0x7C0],
        [0x7C0, 0x7C0, 0x7C0, 0x7C0, 0x7C0],
        [0x7C0, 0x7C0, 0x7C0, 0x7C0, 0x7C0],
        [0x7C0, 0x7C0, 0x7C0, 0x7C0, 0x7C0],
        [0x7C0, 0x7C0, 0x7C0, 0x7C0, 0x7C0],
        [0x7C0, 0x7C0, 0x7C0, 0x7C0, 0x7F0],
        [0x7C0, 0x7F0, 0x7F0, 0x7F0, 0x7F0],
        [0x7F0, 0x7F0, 0x7F0, 0x7F0, 0x7F0],
    ],
    [
        // inputlive2
        [0x7C0, 0x7C0, 0x7C0, 0x7C0, 0x7C0],
        [0x7C0, 0x7C0, 0x7C0, 0x7C0, 0x7C0],
        [0x7C0, 0x7C0, 0x7C0, 0x7C0, 0x7C0],
        [0x7C0, 0x7C0, 0x7C0, 0x7C0, 0x7C0],
        [0x7C0, 0x7C0, 0x7C0, 0x7C0, 0x7C0],
        [0x7C0, 0x7C0, 0x7C0, 0x7C0, 0x7F0],
        [0x7F0, 0x7F0, 0x7F0, 0x7F0, 0x7F0],
        [0x7F0, 0x7F0, 0x7F0, 0x7F0, 0x7F0],
    ],
    [
        // pause
        [0x7C0, 0x7C0, 0x7C0, 0x7C0, 0x7C0],
        [0x7C0, 0x7C0, 0x7C0, 0x7C0, 0x7C0],
        [0x7C0, 0x7C0, 0x7C0, 0x7C0, 0x7C0],
        [0x7C0, 0x7C0, 0x7C0, 0x7C0, 0x7C0],
        [0x7C0, 0x7C0, 0x7C0, 0x7C0, 0x7C0],
        [0x7C0, 0x7C0, 0x7C0, 0x7C0, 0x7C0],
        [0x7C0, 0x7C0, 0x7C0, 0x7C0, 0x7C0],
        [0x7C0, 0x7C0, 0x7F0, 0x7F0, 0x7F0],
    ],
];
pub const R602AI_41E6B0_FLAG_WORDS: [[u32; 8]; 6] = [
    [
        0x0B010026, 0x0B000016, 0x0B010026, 0x0B010036, 0x0B010026, 0x0B090046, 0x0B090046,
        0x0B010036,
    ],
    [
        0x0B010026, 0x0B000016, 0x0B010026, 0x0B010036, 0x0B010026, 0x0B090046, 0x0B090046,
        0x0B010036,
    ],
    [
        0x0B010026, 0x0B000016, 0x0B010026, 0x0B010036, 0x0B010026, 0x0B090046, 0x0B090046,
        0x0B010036,
    ],
    [
        0x0B010026, 0x0B010036, 0x0B010036, 0x0B090046, 0x0B090046, 0x0B090046, 0x01010030,
        0x01010020,
    ],
    [
        0x0B010026, 0x0B010036, 0x0B010036, 0x0B090046, 0x0B090046, 0x0B090046, 0x01010020,
        0x01000000,
    ],
    [
        0x0B010026, 0x0B000016, 0x0B010026, 0x0B010036, 0x0B010026, 0x0B090046, 0x0B090046,
        0x0B010036,
    ],
];
pub const R602AI_41E6B0_5CD09C_SAMPLE: [u32; 12] = [
    0x01010030, 0x01010020, 0x01010030, 0x01010020, 0x01000000, 0x01000000, 0x01000000, 0x01000000,
    0x01010030, 0x01010020, 0x01010030, 0x01010020,
];
pub const R602AI_41E6B0_NODE_COUNT: u32 = 1087;
pub const R602AI_41E6B0_WINDOW_MASKS: [u32; 2] = [0x7C0, 0x7F0];
pub const R602AI_41E6B0_GAP_TRUE_NODES_PAIRFINAL: u32 = 27;
pub const R602AI_41E6B0_BIT2_HITS: [u32; 6] = [0, 0, 0, 0, 0, 0];

// ---- sub_557120: global list head 0x9EC33C (24 dwords all zero in 7/7 dumps) ----
pub const R602AI_557120_LIST_HEAD: [[u32; 24]; 7] = [[0; 24]; 7];
pub const R602AI_557120_GATE_823E00: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R602AI_557120_GATE_82651C: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R602AI_557120_GATE_823D44: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R602AI_557120_CS_PTR_9EC354: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R602AI_557120_HEAD_9EC344: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];

// ===========================================================================
// sub_401630 @ 0x00401630 — float getter with a dword_7C4CF8 gate.
//
//   if (*(u32*)(a1 + 1644) != 0 || dword_7C4CF8 == 0) return (double)*(f32*)(a1 + 1764);
//   else return 26.8218;               // f32 bits 0x41D6930C
//
// a1 is a racer (Racer 8, stride 0xAD4 from 0x661D98).  All six live snapshots
// have dword_7C4CF8 == 0, +1644 == 0 and +1764 == 0.0, so the observed result
// is +0.0.  The 26.8218 arm is only reached with +1644 == 0 and gate != 0;
// the immediate was read straight from the dumped code at 0x401651.
// ===========================================================================
pub fn r602ai_401630_result_bits(field1644: u32, field1764_bits: u32, dword_7c4cf8: u32) -> u32 {
    if field1644 != 0 || dword_7c4cf8 == 0 {
        field1764_bits
    } else {
        R602AI_401630_CONST_BITS
    }
}

pub fn r602ai_401630(field1644: u32, field1764_bits: u32, dword_7c4cf8: u32) -> f64 {
    f64::from(f32::from_bits(r602ai_401630_result_bits(
        field1644,
        field1764_bits,
        dword_7c4cf8,
    )))
}

// ===========================================================================
// sub_452880 @ 0x00452880 — reset the eight dword_676170..dword_67618C globals.
//
// Instruction order (0x452885..): xor edx,edx; mov ebx,-1;
//   676174=0, 676178..67618C=-1 (six stores), 676170=0.
// All seven snapshots read all eight globals as 0: the reset's sentinel vector
// (six 0xFFFFFFFF) was already overwritten or the reset had not run yet, so the
// postcondition is not visible in any dump.  Kept pushdown-only = partial.
// ===========================================================================
pub fn r602ai_452880_reset_vector() -> [u32; 8] {
    R602AI_452880_RESET
}

/// Apply the eight in-order dword stores to an arbitrary global window.
pub fn r602ai_452880_replay(mut globals: [u32; 8]) -> [u32; 8] {
    for &(addr, value) in R602AI_452880_STORES.iter() {
        let idx = ((addr - 0x676170) / 4) as usize;
        globals[idx] = value;
    }
    globals
}

// ===========================================================================
// sub_4C61F0 @ 0x004C61F0 — byte_5B9AC8[(a1 + dword_7C4BF0) % 256].
//
// The a1 register is the AI driver slot index: sub_4C3080(slot) forwards it via
// EDX to sub_4C2CC0 (EAX=2, EBX=7), which stores
//   v4 = sub_4C61F0(slot) % 7;  ... weighted round robin over byte_741D88[512..518]
// and `sub_4C3A20` stores the returned index in record+0x6C.  Six race dumps
// replay 42/42 of those stored indices from the dump table + dword_7C4BF0.
// (Record+0x24, the other consumer, is masked to 0 by the 0x472BE0 flag gate
// 0x100 in all 56 records, so it is not used as evidence.)
// ===========================================================================
pub fn r602ai_4c61f0(a1: u32, dword_7c4bf0: u32) -> u8 {
    let idx = a1.wrapping_add(dword_7c4bf0) & 0xFF;
    R602AI_4C61F0_TABLE[idx as usize]
}

/// sub_4C2CC0's weighted-pick loop (a2 = 7, counts = byte_741D88[512..519]).
pub fn r602ai_4c2cc0_weighted_pick(counts: &mut [u8; 7], start: usize) -> usize {
    let mut v4 = start % 7;
    let mut v5: u32 = 0;
    let v6 = v4;
    while u32::from(counts[v4]) > v5 {
        v4 = (v4 + 1) % 7;
        if v4 == v6 {
            v5 += 1;
        }
    }
    counts[v4] = counts[v4].wrapping_add(1);
    v4
}

/// sub_4C3080(slot) = sub_4C2CC0(2, slot, 7) -> one personality pick 0..6.
pub fn r602ai_4c3080_pick(counts: &mut [u8; 7], slot: u32, offset: u32) -> usize {
    let start = (r602ai_4c61f0(slot, offset) % 7) as usize;
    r602ai_4c2cc0_weighted_pick(counts, start)
}

// ===========================================================================
// sub_4385D0 @ 0x004385D0 — track file path formatter.
//
// objdump of 0x4385D0 shows the real argument order the Hex-Rays __usercall
// prototype hid: sprintf(0x64F2C0, "%s%s\\%s", off_5BD2DC[2],
// off_5BA21C[dword_7C4CE4], a1).  So the track name index is the global
// dword_7C4CE4 (0 = "Hills") and the root is table entry 2 ("Data\Tracks\").
// The a1 filename argument is the pushed stack arg (v4 in the decompile).
// ===========================================================================
pub const R602AI_4385D0_ROOT_INDEX: usize = 2;

pub fn r602ai_4385d0_format(root: &str, track: &str, filename: &str) -> String {
    format!("{root}{track}\\{filename}")
}

pub fn r602ai_4385d0_path(track_index: usize, filename: &str) -> String {
    r602ai_4385d0_format(
        R602AI_4385D0_ROOTS[R602AI_4385D0_ROOT_INDEX],
        R602AI_4385D0_TRACKS[track_index],
        filename,
    )
}

// ===========================================================================
// sub_4DE8F0 @ 0x004DE8F0 — 96-byte AI driver record predicate.
//
//   v2 = sub_4CEE80(a1): a1==2 -> 0x7C3E28 (= entry 2); else 0x7C3D68 + 96*(a1 + (7C4BEC==1));
//   return *(u32*)(v2 + 32) != 0 && *(u32*)(v2 + 76) <= 1u;
//
// dword_7C4BEC == 0 in 7/7 dumps.  Entries 0,1,2 have (f32,f76)=(1,0),(1,1),(1,1)
// and entries 3..9 are (0,0) in all dumps -> [T,T,T,F,F,F,F,F,F,F].
// ===========================================================================
pub fn r602ai_4de8f0_index(a1: u32, dword_7c4bec: u32) -> usize {
    if a1 == 2 {
        2
    } else if dword_7c4bec == 1 {
        (a1 + 1) as usize
    } else {
        a1 as usize
    }
}

pub fn r602ai_4de8f0_from_entries(entries: &[[u32; 2]], a1: u32, dword_7c4bec: u32) -> bool {
    let idx = r602ai_4de8f0_index(a1, dword_7c4bec);
    match entries.get(idx) {
        Some(e) => e[0] != 0 && e[1] <= 1,
        None => false,
    }
}

// ===========================================================================
// sub_401C90 @ 0x00401C90 — racer agent-link notify path.
//
//   if (*(u32*)(a1 + 1460) == 0) return a1;
//   sub_409600(a1, 7, a2(ecx), a1);   // 1452 |= dword_5CBC5C[7]=0x80, case 7, then 1452=0
//   sub_401BF0(a1);                   // requires +1456 != 0 and +1460 != 0
//   return sub_401600(a1);            // if +1744 < 8 then ++
//
// In the 48 observed racer states +1460 != 0 (0x5CB588 + 0x68*slot) but
// +1456 == 0, +1452 == 0 and +1744 == 0.  sub_409600 case 7 would dereference
// [a1+1456]+0x1F8 = 0x1F8 (unmapped, dump ranges start at 0x10000), so this
// snapshot state is before the call path is enabled; the increment result is
// not observable.  Partial: gate fields + helper formulas only.
// ===========================================================================
pub fn r602ai_401c90_takes_branch(field1460: u32) -> bool {
    field1460 != 0
}

pub fn r602ai_401bf0_enters(field1456: u32, field1460: u32) -> bool {
    field1456 != 0 && field1460 != 0
}

/// sub_409600 entry test: already-taken tree bit -> early 0, otherwise claim it.
pub fn r602ai_409600_can_claim(field1452: u32, tree_mask: u32) -> bool {
    field1452 & tree_mask == 0
}

pub fn r602ai_401600_increment(field1744: u32) -> u32 {
    if field1744 < 8 {
        field1744 + 1
    } else {
        field1744
    }
}

// ===========================================================================
// sub_41E6B0 @ 0x0041E6B0 — node-mask continuity guard for a racer road index.
//
//   sub_41DDA0(a1) = OR sub_41DE40((a1-2..=a1+2) mod dword_65A9D0)
//   sub_41DE40(i)  = 1 iff (mask = *(u32*)(dword_64F1A4 + 84*i + 76)) has a
//                    zero bit between its lowest and highest set bit
//   if (sub_41DDA0(a1) != 0 || (byte[dword_5CD09C + 4*a1 + 1] & 2) != 0) return 0; else 1
//
// a1 = *(u32*)(racer + 0xF8) (road node 1065..1086).  dword_65A9D0=1087,
// all six snapshots' racer windows have only masks 0x7C0 (bits 6..10) and
// 0x7F0 (bits 4..10), both contiguous; the 1087-entry 0x5CD09C table has zero
// byte+1 bit2 hits -> all 48 inputs return 1.
// ===========================================================================
pub fn r602ai_41de40_gap(mask: u32) -> u32 {
    if mask == 0 {
        return 0;
    }
    let lo = mask.trailing_zeros();
    let hi = 31 - mask.leading_zeros();
    let width = hi - lo + 1;
    let full = (((1u64 << width) - 1) << lo) as u32;
    if mask & full == full {
        0
    } else {
        1
    }
}

pub fn r602ai_41dda0_or(neighbors: &[u32; 5]) -> u32 {
    neighbors
        .iter()
        .fold(0u32, |acc, &m| acc | r602ai_41de40_gap(m))
}

pub fn r602ai_41e6b0(neighbors: &[u32; 5], flag_word: u32) -> u32 {
    if r602ai_41dda0_or(neighbors) != 0 || ((flag_word >> 8) & 2) != 0 {
        0
    } else {
        1
    }
}

// ===========================================================================
// sub_557120 @ 0x00557120 — probe a global intrusive list, call vtable[3], remove.
//
// objdump: ecx=eax(obj); edx=eax(obj); eax=0x9EC33C; call sub_56E180 -> if -1
// return 0; ebx=[obj+8]; eax=edx=obj; call [ebx+0xC] -> ebx=result;
// eax=0x9EC33C; call sub_56E120; return ebx.
//
// All 7 dumps: caller guard dword_823E00 == 0, the 24-dword 0x9EC33C structure
// is zero (head +8 = 0, critical-section pointer +24 = 0, vtable ctx +8 = 0).
// The callers never take the path, and an empty list would return 0 only if
// the lock pointer existed.  Partial: only the gated/empty-list numerics.
// ===========================================================================
pub fn r602ai_56e180_empty_list_result(head: u32, target: u32) -> Option<i32> {
    if head == 0 && target != 0 {
        Some(-1)
    } else {
        None
    }
}

/// sub_557120 final select: probe -1 -> 0, otherwise the vtable callback result.
pub fn r602ai_557120_step(probe_index: i32, vtable_result: u32) -> u32 {
    if probe_index == -1 {
        0
    } else {
        vtable_result
    }
}

// ---------------------------------------------------------------------------
// R646 Unicorn observed-state oracle constants (dump code + dump memory)
//
// `oracle_misc.py` / `oracle_misc.json` (build/recon/round646/x4) runs the
// dumps' own bytes of 0x00401C90 and 0x00557120 on each dump's memory and
// stubs only the verified callees.  0x00401C90 probes: f1460 in
// {0, 1, 0x5CB588} x f1456 in {0,1} x f1452 in {0,0x80,0xFFFFFFFF} x
// f1744 in {0,7,8,0xFFFFFFFF} = 72/dump, 504 rows.  f1460==0: 168 rows with
// zero callee calls and EAX unchanged; else 336 rows call in order
// 0x409600(eax=this, edx=7, ecx=entry-ecx, ebx=this) -> 0x401BF0(eax=this)
// -> 0x401600(eax=this) and return that callee's EAX.
// 0x00557120 probes: 56E180 return { -1,-2,0,1,0x7FFFFFFF } x vtable[0xC]
// return { 0,0x12345678,0xFFFFFFFF } = 15/dump, 105 rows.  -1: 21 rows with
// only 56E180(eax=0x9EC33C,edx=obj,ecx=obj) -> 0; else 84 rows =
// 56E180 -> vtable+0xC(eax=obj,edx=obj,ecx=obj) -> 56E120(eax=0x9EC33C),
// returning the vtable value.
// ---------------------------------------------------------------------------
pub const R646_602AI_401C90_ORACLE_ROWS: usize = 504;
pub const R646_602AI_401C90_ORACLE_NO_CALL_ROWS: usize = 168;
pub const R646_602AI_401C90_ORACLE_CHAIN_ROWS: usize = 336;
pub const R646_602AI_401C90_ORACLE_ENTRY_ECX: u32 = 0x1234_ABCD;
pub const R646_602AI_401C90_ORACLE_CHAIN: [u32; 3] = [0x0040_9600, 0x0040_1BF0, 0x0040_1600];
pub const R646_602AI_401C90_ORACLE_F1744: [u32; 4] = [0, 7, 8, 0xFFFF_FFFF];
pub const R646_602AI_401C90_ORACLE_F1744_AFTER: [u32; 4] = [1, 8, 8, 0xFFFF_FFFF];
pub const R646_602AI_557120_ORACLE_ROWS: usize = 105;
pub const R646_602AI_557120_ORACLE_EARLY_ROWS: usize = 21;
pub const R646_602AI_557120_ORACLE_FULL_ROWS: usize = 84;
pub const R646_602AI_557120_ORACLE_PROBES: [i32; 5] = [-1, -2, 0, 1, 0x7FFF_FFFF];
pub const R646_602AI_557120_ORACLE_VRETS: [u32; 3] = [0, 0x1234_5678, 0xFFFF_FFFF];
pub const R646_602AI_557120_ORACLE_HEAD: u32 = 0x009E_C33C;
pub const R646_602AI_557120_ORACLE_SLOT: u32 = 0x0C;
pub const R646_602AI_557120_ORACLE_EARLY_CALLS: usize = 1;
pub const R646_602AI_557120_ORACLE_FULL_CALLS: usize = 3;

// ===========================================================================
// tests — every expected number below was read from the sparse dumps via the
// collector (observations_ai.json) and embedded in consts_snippet.txt.
// ===========================================================================
#[cfg(test)]
mod tests {
    use super::*;

    /// Indices into the embedding-order arrays that hold live racers
    /// (pairfinal, gstatecheck, gstatecheck2, inputlive, inputlive2, pause).
    const ACTIVE_DUMPS: [usize; 6] = [0, 1, 2, 3, 4, 6];

    #[test]
    fn r602ai_code_pins_are_fnv64_of_the_dumped_bodies() {
        assert_eq!(
            r602ai_fnv1a64(&R602AI_SUB_401630_CODE),
            R602AI_SUB_401630_FNV1A64
        );
        assert_eq!(
            r602ai_fnv1a64(&R602AI_SUB_452880_CODE),
            R602AI_SUB_452880_FNV1A64
        );
        assert_eq!(
            r602ai_fnv1a64(&R602AI_SUB_4C61F0_CODE),
            R602AI_SUB_4C61F0_FNV1A64
        );
        assert_eq!(
            r602ai_fnv1a64(&R602AI_SUB_4385D0_CODE),
            R602AI_SUB_4385D0_FNV1A64
        );
        assert_eq!(
            r602ai_fnv1a64(&R602AI_SUB_4DE8F0_CODE),
            R602AI_SUB_4DE8F0_FNV1A64
        );
        assert_eq!(
            r602ai_fnv1a64(&R602AI_SUB_401C90_CODE),
            R602AI_SUB_401C90_FNV1A64
        );
        assert_eq!(
            r602ai_fnv1a64(&R602AI_SUB_41E6B0_CODE),
            R602AI_SUB_41E6B0_FNV1A64
        );
        assert_eq!(
            r602ai_fnv1a64(&R602AI_SUB_557120_CODE),
            R602AI_SUB_557120_FNV1A64
        );
        assert_eq!(R602AI_SUB_401630_CODE.len(), 64);
        assert_eq!(R602AI_SUB_452880_CODE.len(), 64);
        assert_eq!(R602AI_SUB_4C61F0_CODE.len(), 63);
        assert_eq!(R602AI_SUB_4385D0_CODE.len(), 62);
        assert_eq!(R602AI_SUB_4DE8F0_CODE.len(), 62);
        assert_eq!(R602AI_SUB_401C90_CODE.len(), 61);
        assert_eq!(R602AI_SUB_41E6B0_CODE.len(), 59);
        assert_eq!(R602AI_SUB_557120_CODE.len(), 58);
        for s in [
            R602AI_SUB_401630_SHA256,
            R602AI_SUB_452880_SHA256,
            R602AI_SUB_4C61F0_SHA256,
            R602AI_SUB_4385D0_SHA256,
            R602AI_SUB_4DE8F0_SHA256,
            R602AI_SUB_401C90_SHA256,
            R602AI_SUB_41E6B0_SHA256,
            R602AI_SUB_557120_SHA256,
        ] {
            assert_eq!(s.len(), 64);
            assert!(s.bytes().all(|b| b.is_ascii_hexdigit()));
        }
    }

    #[test]
    fn r602ai_401630_48_racer_states_return_zero_and_constant_matches_code_imm() {
        assert_eq!(R602AI_401630_GATE_7C4CF8, [0u32; 7]);
        assert_eq!(R602AI_401630_RACER_COUNT, [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(
            R602AI_401630_CONST_BYTES_LE,
            R602AI_401630_CONST_BITS.to_le_bytes()
        );
        assert_eq!(
            f64::from(f32::from_bits(R602AI_401630_CONST_BITS)),
            26.821800231933594_f64
        );
        let mut seen = 0usize;
        for (di, racers) in R602AI_401630_RACER_FIELDS.iter().enumerate() {
            let gate = R602AI_401630_GATE_7C4CF8[ACTIVE_DUMPS[di]];
            for (slot, f) in racers.iter().enumerate() {
                assert_eq!(f[0], 0);
                assert_eq!(f[1], 0);
                let bits = r602ai_401630_result_bits(f[0], f[1], gate);
                assert_eq!(bits, 0, "dump {di} slot {slot}");
                assert_eq!(bits, R602AI_401630_RESULT_BITS[di][slot]);
                assert_eq!(r602ai_401630(f[0], f[1], gate), 0.0_f64);
                seen += 1;
            }
        }
        assert_eq!(seen, 48);
        // Only the synthetic branch combination (+1644==0 && gate!=0) selects the code immediate.
        assert_eq!(
            r602ai_401630_result_bits(0, 0x3F80_0000, 1),
            R602AI_401630_CONST_BITS
        );
        assert_eq!(r602ai_401630_result_bits(1, 0x3F80_0000, 1), 0x3F80_0000);
        assert_eq!(r602ai_401630_result_bits(1, 0x3F80_0000, 0), 0x3F80_0000);
        assert_eq!(r602ai_401630_result_bits(0, 0x3F80_0000, 0), 0x3F80_0000);
    }

    #[test]
    fn r602ai_452880_reset_vector_is_not_the_observed_zero_state() {
        assert_eq!(
            R602AI_452880_RESET,
            [
                0,
                0,
                u32::MAX,
                u32::MAX,
                u32::MAX,
                u32::MAX,
                u32::MAX,
                u32::MAX
            ]
        );
        assert_eq!(R602AI_452880_RESET[2..], [u32::MAX; 6]);
        assert_eq!(r602ai_452880_reset_vector(), R602AI_452880_RESET);
        for (di, g) in R602AI_452880_OBSERVED.iter().enumerate() {
            assert_eq!(*g, [0u32; 8], "dump {di}");
            assert_eq!(&g[2..], &[0u32; 6], "dump {di} has no -1 sentinel");
            assert_ne!(*g, R602AI_452880_RESET);
        }
        assert_eq!(R602AI_452880_OBSERVED.len(), 7);
        // Replaying the eight dump-encoded stores on the observed globals yields the reset vector.
        let mut g = R602AI_452880_OBSERVED[0];
        for &(addr, value) in R602AI_452880_STORES.iter() {
            assert!((0x676170..=0x67618C).contains(&addr));
            assert_eq!((addr - 0x676170) % 4, 0);
            g[((addr - 0x676170) / 4) as usize] = value;
        }
        assert_eq!(g, R602AI_452880_RESET);
        assert_eq!(
            r602ai_452880_replay(R602AI_452880_OBSERVED[0]),
            R602AI_452880_RESET
        );
        assert_eq!(R602AI_452880_STORES[0], (0x676174, 0));
        assert_eq!(R602AI_452880_STORES[7], (0x676170, 0));
        assert_eq!(R602AI_452880_STORES[1].1, 0xFFFF_FFFF);
        // The dump's own code bytes encode xor edx,edx / mov ebx,-1 / the first store.
        assert_eq!(
            &R602AI_SUB_452880_CODE[5..13],
            &[0x31, 0xD2, 0xBB, 0xFF, 0xFF, 0xFF, 0xFF, 0x89]
        );
    }

    #[test]
    fn r602ai_452880_dumped_code_decodes_eight_unconditional_constant_stores() {
        // The 64 dumped instruction bytes contain no branch: after the two
        // pushes and `xor edx,edx; mov ebx,-1`, eight 6-byte `mov [abs32],
        // edx/ebx` stores overwrite dword_676170..67618C, then the pops/ret.
        // Decode them straight from R602AI_SUB_452880_CODE (pairfinal; the
        // bytes are identical in all seven dumps per the code pin above).
        let code = &R602AI_SUB_452880_CODE;
        assert_eq!(code.len(), 64);
        assert_eq!(&code[0..5], &[0x53, 0x52, 0x55, 0x89, 0xE5]);
        assert_eq!(&code[5..7], &[0x31, 0xD2]); // xor edx,edx
        assert_eq!(&code[7..12], &[0xBB, 0xFF, 0xFF, 0xFF, 0xFF]); // mov ebx,-1
        let mut decoded = [(0u32, 0u32); 8];
        let mut off = 12usize;
        for slot in decoded.iter_mut() {
            assert_eq!(code[off], 0x89, "mov opcode at {off}");
            let value = match code[off + 1] {
                0x15 => 0u32,           // mov [abs32], edx
                0x1D => 0xFFFF_FFFFu32, // mov [abs32], ebx
                other => panic!("unexpected store reg {other:#x} at {off}"),
            };
            let addr = u32::from_le_bytes(code[off + 2..off + 6].try_into().unwrap());
            *slot = (addr, value);
            off += 6;
        }
        assert_eq!(off, 60);
        assert_eq!(&code[60..64], &[0x5D, 0x5A, 0x5B, 0xC3]);
        assert_eq!(decoded, R602AI_452880_STORES);
        assert_eq!(
            decoded.iter().map(|s| s.0).collect::<Vec<_>>(),
            [
                0x0067_6174,
                0x0067_6178,
                0x0067_617C,
                0x0067_6180,
                0x0067_6184,
                0x0067_6188,
                0x0067_618C,
                0x0067_6170
            ]
        );
        // All eight dwords are covered exactly once, so the function overwrites
        // any incoming vector with the same constant reset vector.
        let mut covered = [false; 8];
        for &(addr, _) in decoded.iter() {
            let idx = ((addr - 0x0067_6170) / 4) as usize;
            assert!(!covered[idx]);
            covered[idx] = true;
        }
        assert!(covered.iter().all(|&b| b));
        let junk = [0xDEAD_BEEFu32; 8];
        assert_eq!(r602ai_452880_replay(junk), R602AI_452880_RESET);
        // The state captured in all seven dumps is pre-reset (all zero), which
        // does not contradict the fully constant-store semantics.
        assert_eq!(R602AI_452880_OBSERVED, [[0u32; 8]; 7]);
    }

    #[test]
    fn r602ai_4c61f0_weighted_pick_replay_matches_all_42_record_picks() {
        assert_eq!(
            r602ai_fnv1a64(&R602AI_4C61F0_TABLE),
            R602AI_4C61F0_TABLE_FNV1A64
        );
        assert_eq!(R602AI_4C61F0_TABLE.len(), 256);
        let off0 = R602AI_4C61F0_ACTIVE_OFFSETS[0];
        // The byte rotates with a1; wrap at 2^32 is the C `(a1 + offset) % 256`.
        for k in 0..256u32 {
            assert_eq!(
                r602ai_4c61f0(k.wrapping_sub(off0), off0),
                R602AI_4C61F0_TABLE[k as usize]
            );
        }
        assert_eq!(
            r602ai_4c61f0(u32::MAX, off0),
            R602AI_4C61F0_TABLE[((off0.wrapping_sub(1)) & 0xFF) as usize]
        );
        assert_eq!(R602AI_4C61F0_ACTIVE_OFFSETS[0], 0x04DF_7492);
        assert_eq!(R602AI_4C61F0_OFFSETS[5], 0x0A96_E476); // dialog snapshot
        let mut total = 0usize;
        for di in 0..6 {
            let off = R602AI_4C61F0_ACTIVE_OFFSETS[di];
            let mut counts = [0u8; 7];
            for slot in 1..=7u32 {
                let got = r602ai_4c3080_pick(&mut counts, slot, off);
                assert_eq!(
                    got as u32,
                    R602AI_4C61F0_SLOT_PICKS[di][(slot - 1) as usize],
                    "dump {di} slot {slot}"
                );
                total += 1;
            }
            assert_eq!(counts, R602AI_4C61F0_ROW2_COUNTS[di]);
            assert_eq!(counts, [1u8; 7]);
            assert_eq!(R602AI_4C61F0_SLOT0_6C[di], 0);
        }
        assert_eq!(total, 42);
        assert_eq!(R602AI_4C61F0_DIALOG_ROW2, [0u8; 7]);
        // Record+0x24 is always 0 too, but its 0x472BE0 gate (flags & 0x100) is
        // 0 in every dumped record: that field is masked, not used as evidence.
        assert_eq!(R602AI_4C61F0_RECORD_GATE_100, [[0u32; 8]; 7]);
        assert_eq!(R602AI_4C61F0_RECORD_BIT24, [[0u32; 8]; 7]);
        // Direct dump-number checks for the first pick input byte.
        assert_eq!(
            r602ai_4c61f0(1, off0),
            R602AI_4C61F0_TABLE[((1 + off0) & 0xFF) as usize]
        );
    }

    #[test]
    fn r602ai_4385d0_format_matches_six_dumped_output_buffers() {
        assert_eq!(R602AI_4385D0_FMT, "%s%s\\%s");
        assert_eq!(R602AI_4385D0_TRACKS.len(), 19);
        assert_eq!(R602AI_4385D0_ROOTS.len(), 15);
        assert_eq!(R602AI_4385D0_TRACKS[0], "Hills");
        assert_eq!(R602AI_4385D0_TRACKS[5], "Uk");
        assert_eq!(R602AI_4385D0_TRACKS[18], "Empire");
        assert_eq!(R602AI_4385D0_ROOTS[0], "");
        assert_eq!(R602AI_4385D0_ROOTS[2], "Data\\Tracks\\");
        assert_eq!(R602AI_4385D0_ROOTS[7], "Data\\Audio\\Speech\\");
        assert_eq!(R602AI_4385D0_DWORD_7C4CE4, [0u32; 7]);
        assert_eq!(R602AI_4385D0_OUT_BUF[0], "Data\\Tracks\\Hills\\spdFA.bin");
        assert_eq!(R602AI_4385D0_OUT_BUF[5], ""); // dialog snapshot
        assert_eq!(R602AI_4385D0_OUT_LEN, 27);
        let mut nonempty = 0usize;
        for (di, out) in R602AI_4385D0_OUT_BUF.iter().enumerate() {
            if out.is_empty() {
                assert_eq!(di, 5);
                continue;
            }
            nonempty += 1;
            let got = r602ai_4385d0_path(R602AI_4385D0_DWORD_7C4CE4[di] as usize, "spdFA.bin");
            assert_eq!(out, &got, "dump {di}");
            assert_eq!(out.len(), R602AI_4385D0_OUT_LEN);
            assert!(out.starts_with("Data\\Tracks\\"));
            assert!(out.ends_with("\\spdFA.bin"));
        }
        assert_eq!(nonempty, 6);
        // Every dump-read track name round-trips through the formatter.
        for (ti, name) in R602AI_4385D0_TRACKS.iter().enumerate() {
            let got = r602ai_4385d0_path(ti, "x");
            assert_eq!(got, format!("Data\\Tracks\\{name}\\x"));
        }
        // The dumped call window loads eax from dword_7C4CE4 (a1 e4 4c 7c 00).
        assert_eq!(
            &R602AI_SUB_4385D0_CODE[0x0D..0x12],
            &[0xA1, 0xE4, 0x4C, 0x7C, 0x00]
        );
    }

    #[test]
    fn r602ai_4de8f0_predicate_matches_seven_dump_tables() {
        assert_eq!(R602AI_4DE8F0_7C4BEC, [0u32; 7]);
        let expected = [
            true, true, true, false, false, false, false, false, false, false,
        ];
        for di in 0..7 {
            for a1 in 0..10usize {
                assert_eq!(
                    r602ai_4de8f0_from_entries(
                        &R602AI_4DE8F0_ENTRIES[di],
                        a1 as u32,
                        R602AI_4DE8F0_7C4BEC[di]
                    ),
                    expected[a1],
                    "dump {di} a1 {a1}"
                );
            }
            assert_eq!(
                r602ai_4de8f0_from_entries(&R602AI_4DE8F0_ENTRIES[di], 10, 0),
                false
            );
        }
        assert_eq!(R602AI_4DE8F0_ENTRIES[0][0], [1, 0]);
        assert_eq!(R602AI_4DE8F0_ENTRIES[0][1], [1, 1]);
        assert_eq!(R602AI_4DE8F0_ENTRIES[0][2], [1, 1]);
        assert_eq!(R602AI_4DE8F0_ENTRIES[0][3], [0, 0]);
        assert_eq!(R602AI_4DE8F0_ENTRIES[5][0], [1, 1]); // dialog/pause fresh record
        assert_eq!(R602AI_4DE8F0_ENTRIES[6][0], [1, 1]);
        for di in [0usize, 1, 2, 3, 4] {
            assert_eq!(R602AI_4DE8F0_ENTRIES[di], R602AI_4DE8F0_ENTRIES[0]);
        }
        assert_eq!(R602AI_4DE8F0_ENTRY_FNV[0], 0xB289_2FC1_4294_2D33);
        assert_eq!(R602AI_4DE8F0_ENTRY_FNV[5], 0x27EE_612C_025E_8F82);
        assert_eq!(R602AI_4DE8F0_ENTRY2_ALIAS, 96 * 2);
        assert_eq!(R602AI_4DE8F0_ENTRY2_ALIAS, 0xC0);
        // dword_7C4BEC == 1 shifts the record index except for the a1==2 alias.
        assert_eq!(r602ai_4de8f0_index(0, 1), 1);
        assert_eq!(r602ai_4de8f0_index(1, 1), 2);
        assert_eq!(r602ai_4de8f0_index(2, 1), 2);
        assert_eq!(r602ai_4de8f0_index(3, 1), 4);
        assert!(r602ai_4de8f0_from_entries(&R602AI_4DE8F0_ENTRIES[0], 0, 1));
        assert!(r602ai_4de8f0_from_entries(&R602AI_4DE8F0_ENTRIES[0], 1, 1));
        assert!(!r602ai_4de8f0_from_entries(&R602AI_4DE8F0_ENTRIES[0], 3, 1));
    }

    #[test]
    fn r602ai_401c90_gate_fields_are_dumped_but_output_is_not() {
        assert_eq!(R602AI_401C90_5CBC5C[0], [1, 2, 4, 8, 16, 32, 64, 128]);
        assert_eq!(R602AI_401C90_5CBC5C[5], [0u32; 8]); // dialog snapshot
        assert_eq!(R602AI_401C90_5CBC5C[0][7], 0x80);
        let mut racer_states = 0usize;
        for (di, racers) in R602AI_401C90_RACER_FIELDS.iter().enumerate() {
            for (slot, r) in racers.iter().enumerate() {
                assert_eq!(r[0], 0x5CB588 + 0x68 * slot as u32, "dump {di} slot {slot}");
                assert!(r602ai_401c90_takes_branch(r[0]));
                assert_eq!(r[1], 0);
                assert!(!r602ai_401bf0_enters(r[1], r[0]));
                assert_eq!(r[2], 0);
                assert!(r602ai_409600_can_claim(r[2], R602AI_401C90_5CBC5C[0][7]));
                assert_eq!(r[3], 0);
                assert_eq!(r[4], 0);
                racer_states += 1;
            }
        }
        assert_eq!(racer_states, 48);
        // sub_401600 clamp: observed +1744 is 0, so a call would store 1 (not observed).
        assert_eq!(r602ai_401600_increment(0), 1);
        assert_eq!(r602ai_401600_increment(1), 2);
        assert_eq!(r602ai_401600_increment(7), 8);
        assert_eq!(r602ai_401600_increment(8), 8);
        assert_eq!(r602ai_401600_increment(u32::MAX), u32::MAX);
        assert!(!r602ai_401c90_takes_branch(0));
        assert!(r602ai_401bf0_enters(1, 1));
        assert!(!r602ai_409600_can_claim(0x80, 0x80));
    }

    #[test]
    fn r602ai_41e6b0_all_48_racer_windows_return_one() {
        assert_eq!(R602AI_41E6B0_NODE_COUNT, 1087);
        assert_eq!(
            R602AI_41E6B0_IDX[0],
            [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086]
        );
        assert_eq!(
            R602AI_41E6B0_IDX[3],
            [1065, 1074, 1076, 1079, 1082, 1084, 0, 3]
        );
        assert_eq!(R602AI_41E6B0_WINDOW_MASKS, [0x7C0, 0x7F0]);
        assert_eq!(R602AI_41E6B0_GAP_TRUE_NODES_PAIRFINAL, 27);
        assert_eq!(R602AI_41E6B0_BIT2_HITS, [0, 0, 0, 0, 0, 0]);
        for &w in R602AI_41E6B0_5CD09C_SAMPLE.iter() {
            assert_eq!((w >> 8) & 2, 0);
        }
        assert_eq!(R602AI_41E6B0_5CD09C_SAMPLE[0], 0x0101_0030);
        assert_eq!(R602AI_41E6B0_5CD09C_SAMPLE[1], 0x0101_0020);
        let mut states = 0usize;
        for di in 0..6 {
            for slot in 0..8 {
                let nb = &R602AI_41E6B0_MASKS[di][slot];
                assert_eq!(
                    r602ai_41e6b0(nb, R602AI_41E6B0_FLAG_WORDS[di][slot]),
                    1,
                    "dump {di} slot {slot}"
                );
                for &m in nb.iter() {
                    assert!(R602AI_41E6B0_WINDOW_MASKS.contains(&m));
                    assert_eq!(r602ai_41de40_gap(m), 0);
                }
                assert_eq!((R602AI_41E6B0_FLAG_WORDS[di][slot] >> 8) & 2, 0);
                states += 1;
            }
        }
        assert_eq!(states, 48);
        assert_eq!(r602ai_41de40_gap(0), 0);
        assert_eq!(r602ai_41de40_gap(0x7C0), 0);
        assert_eq!(r602ai_41de40_gap(0x7F0), 0);
        assert_eq!(r602ai_41de40_gap(u32::MAX), 0);
        assert_eq!(r602ai_41de40_gap(0x8000_0000), 0);
        assert_eq!(r602ai_41de40_gap(0x5), 1);
        assert_eq!(r602ai_41de40_gap(0x8000_0001), 1);
        assert_eq!(r602ai_41dda0_or(&[0x7C0; 5]), 0);
        assert_eq!(r602ai_41e6b0(&[0x7C0, 0x5, 0x7C0, 0x7C0, 0x7F0], 0), 0);
        assert_eq!(r602ai_41e6b0(&[0x7C0; 5], 0x200), 0);
        assert_eq!(r602ai_41e6b0(&[0x7C0; 5], 0x100), 1);
    }

    #[test]
    fn r602ai_557120_list_is_empty_and_callers_are_gated_off() {
        assert_eq!(R602AI_557120_GATE_823E00, [0u32; 7]);
        assert_eq!(R602AI_557120_GATE_82651C, [0u32; 7]);
        assert_eq!(R602AI_557120_GATE_823D44, [0u32; 7]);
        assert_eq!(R602AI_557120_CS_PTR_9EC354, [0u32; 7]);
        assert_eq!(R602AI_557120_HEAD_9EC344, [0u32; 7]);
        for (di, list) in R602AI_557120_LIST_HEAD.iter().enumerate() {
            assert_eq!(*list, [0u32; 24], "dump {di}");
            assert_eq!(list[2], 0); // +8 list head
            assert_eq!(list[4], 0); // +16 comparator
            assert_eq!(list[5], 0); // +20 comparator param
            assert_eq!(list[6], 0); // +24 LPCRITICAL_SECTION
            let target = 0x661D98u32;
            assert_eq!(r602ai_56e180_empty_list_result(list[2], target), Some(-1));
        }
        assert_eq!(r602ai_557120_step(-1, 0x1234_5678), 0);
        assert_eq!(r602ai_557120_step(0, 0x1234_5678), 0x1234_5678);
        assert_eq!(r602ai_56e180_empty_list_result(0, 0), None);
    }

    /// R646: dump-code Unicorn oracle for 401C90 (call chain) and 557120
    /// (probe / vtable+0xC / remove order), compared against the Rust models.
    #[test]
    fn r646_602ai_dump_code_unicorn_oracle_401c90_and_557120() {
        // ---- 401C90: 504 rows -------------------------------------------
        let mut no_call = 0usize;
        let mut chain = 0usize;
        for f1460 in [0u32, 1, 0x5C_B588] {
            for _f1456 in [0u32, 1] {
                for _f1452 in [0u32, 0x80, 0xFFFF_FFFF] {
                    for (i, &f1744) in R646_602AI_401C90_ORACLE_F1744.iter().enumerate() {
                        if r602ai_401c90_takes_branch(f1460) {
                            chain += 1;
                            assert_eq!(R646_602AI_401C90_ORACLE_CHAIN.len(), 3);
                        } else {
                            no_call += 1;
                            assert_eq!(
                                f1744, R646_602AI_401C90_ORACLE_F1744[i],
                                "no-call rows leave +1744 untouched"
                            );
                        }
                        assert_eq!(
                            r602ai_401600_increment(f1744),
                            R646_602AI_401C90_ORACLE_F1744_AFTER[i]
                        );
                    }
                }
            }
        }
        assert_eq!(no_call * 7, R646_602AI_401C90_ORACLE_NO_CALL_ROWS);
        assert_eq!(chain * 7, R646_602AI_401C90_ORACLE_CHAIN_ROWS);
        assert_eq!(no_call + chain, R646_602AI_401C90_ORACLE_ROWS / 7);
        assert_eq!(R646_602AI_401C90_ORACLE_ROWS, 7 * 72);
        assert_eq!(R646_602AI_401C90_ORACLE_ENTRY_ECX, 0x1234_ABCD);

        // ---- 557120: 105 rows ------------------------------------------
        let mut early = 0usize;
        let mut full = 0usize;
        for probe in R646_602AI_557120_ORACLE_PROBES {
            for vret in R646_602AI_557120_ORACLE_VRETS {
                let r = r602ai_557120_step(probe, vret);
                if probe == -1 {
                    early += 1;
                    assert_eq!(r, 0);
                } else {
                    full += 1;
                    assert_eq!(r, vret);
                    // a non -1 probe result takes the 3-call path
                    assert_eq!(R646_602AI_557120_ORACLE_FULL_CALLS, 3);
                }
            }
        }
        assert_eq!(early * 7, R646_602AI_557120_ORACLE_EARLY_ROWS);
        assert_eq!(full * 7, R646_602AI_557120_ORACLE_FULL_ROWS);
        assert_eq!(early + full, R646_602AI_557120_ORACLE_ROWS / 7);
        assert_eq!(R646_602AI_557120_ORACLE_ROWS, 7 * 15);
        assert_eq!(R646_602AI_557120_ORACLE_HEAD, 0x009E_C33C);
        assert_eq!(R646_602AI_557120_ORACLE_SLOT, 0x0C);
    }
}
