//! Round 618 Batch FM -- dump-numeric alignment of 14 functions (65-67 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below
//! comes from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! 13/14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! `sub_511320` is identical in 6/7 dumps; the `pause` dump has an 8-byte
//! `E9 rel32 + nop` hook at the entry and the remaining 59 bytes are equal.
//! The dump globals/tables quoted in the tests were read through the same kit.
//! No image or perceptual metric is used.

#![allow(dead_code)]

/// Dump order used by every `R618FM_*` per-dump observation.
pub const R618FM_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R618FM_NAMES: [&str; 14] = [
    "sub_494860",
    "sub_4E8CE0",
    "sub_55C850",
    "sub_56DAF0",
    "sub_57C43C",
    "sub_47DBD0",
    "sub_4C6C30",
    "sub_522620",
    "sub_4323A0",
    "sub_432510",
    "sub_443DD0",
    "sub_500E60",
    "sub_511320",
    "sub_54B360",
];

pub const R618FM_EAS: [u32; 14] = [
    0x00494860, 0x004E8CE0, 0x0055C850, 0x0056DAF0, 0x0057C43C, 0x0047DBD0, 0x004C6C30, 0x00522620,
    0x004323A0, 0x00432510, 0x00443DD0, 0x00500E60, 0x00511320, 0x0054B360,
];

pub const R618FM_SIZES: [u16; 14] = [65, 65, 65, 65, 65, 66, 66, 66, 67, 67, 67, 67, 67, 67];

pub const R618FM_CODE_SHA256: [&str; 14] = [
    "704c794b8972250e3658b67c30d93babfa6ab9801baa1974b0cdef46f9bb56c6",
    "43f81a8a31665691a43c05436209649043300673a3515313983b9117558c2fe5",
    "cc4cd1228ae1bee3b576be6a36f5bc7ef549caebdbc7cba67d7fe3c86cebe013",
    "716b15494ee4db896740c7d46a92d4b866722a97fbf465bffc6a753f54fb63dc",
    "74ceaf6f7f3c867e322841fb53687afacefb346e9f3354134eb835fec6202d10",
    "d42f4240c48c6f2f8ea562e4a21a9ab28d0de038ce6a8a6798f4aa00694b8554",
    "de04211c0ceca396149545cc683d7d94c0cd4a27739e0dd63f773090f4eb200b",
    "b0338756f4d544289f52dd567da623618b2ce8a206f96fd41c295c722fc2f681",
    "ad425d5a22a49ad47e831edabae2f9a22730794b677247ef006fd1c1c7f84041",
    "d6e5b5980210d99b5374c0bf930fe3cb5f14726cd319162ae8db70b9ea9fc7e3",
    "df0c0674d9451948bed0a0cb8c631ccb49c55ef50960a4a89fa96c0161cc4c04",
    "02ec9f2bfdb8e8de28d9b48a7a3884fa21e8b0d466ef53fa813d0dbbf58777e8",
    "0c53288d155dfe64f81cf6c685ae82b0a69d4f24cb0c8addb2468ae86538718e",
    "d75e9ec7e84356243e1fb085b2ce123af200ddc767e344d3ed1f55e634c43af8",
];

pub const R618FM_CODE_FNV64: [u64; 14] = [
    0x809A769EF896C7B1,
    0x7578BE1417159F9E,
    0x84C9449E2E633E3A,
    0xB6F00F1F76C703EF,
    0x05DC82971C55BE22,
    0x51C1F3061DEAFDC0,
    0x806C56C0830EB93B,
    0x0B7E26C160EE21B7,
    0xBB2559E5636E8FF0,
    0x36794D1ABB9F0297,
    0x65574E92689B75BC,
    0x825B5E422BC72D99,
    0x6DB2F1FF1EDDA884,
    0x70DD4DEFA48068B8,
];

pub const R618FM_CODE: [&[u8]; 14] = [
    &[
        0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0xC7, 0x45, 0xFC, 0x5C, 0x94, 0x72, 0x00, 0x31,
        0xC9, 0x89, 0x4D, 0xF8, 0xEB, 0x0D, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x8B, 0x45, 0xFC,
        0x83, 0x45, 0xFC, 0x44, 0x83, 0x7D, 0xF8, 0x20, 0x7D, 0x12, 0x8B, 0x45, 0xFC, 0x83, 0x38,
        0x00, 0x74, 0x02, 0xEB, 0xE3, 0x8B, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x59, 0xC3, 0x31, 0xC0,
        0x89, 0xEC, 0x5D, 0x59, 0xC3,
    ],
    &[
        0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xA3, 0x28,
        0x15, 0x82, 0x00, 0x85, 0xC0, 0x7C, 0x07, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x02, 0x31,
        0xC0, 0xA3, 0x2C, 0x15, 0x82, 0x00, 0xE8, 0x47, 0xD4, 0x06, 0x00, 0x31, 0xC9, 0xA3, 0x30,
        0x15, 0x82, 0x00, 0x89, 0x0D, 0x34, 0x15, 0x82, 0x00, 0x89, 0x0D, 0x38, 0x15, 0x82, 0x00,
        0x89, 0xEC, 0x5D, 0x59, 0xC3,
    ],
    &[
        0x51, 0x56, 0x89, 0xD6, 0x89, 0xDA, 0xB9, 0x3C, 0x13, 0xA1, 0x00, 0xC1, 0xE0, 0x02, 0x01,
        0xC1, 0x31, 0xC0, 0x85, 0xF6, 0x7E, 0x1A, 0x83, 0xC2, 0x04, 0x8B, 0x19, 0x83, 0xC1, 0x04,
        0x40, 0x89, 0x5A, 0xFC, 0x39, 0xF0, 0x7C, 0xF0, 0x8D, 0x80, 0x00, 0x00, 0x00, 0x00, 0x8D,
        0x54, 0x22, 0x00, 0x5E, 0x59, 0x8D, 0x80, 0x00, 0x00, 0x00, 0x00, 0x8D, 0x92, 0x00, 0x00,
        0x00, 0x00, 0x8B, 0xC0, 0xC3,
    ],
    &[
        0xA8, 0x80, 0x75, 0x32, 0xA8, 0x40, 0x74, 0x03, 0x88, 0x53, 0x01, 0xA8, 0x20, 0x74, 0x03,
        0x88, 0x53, 0x02, 0xA8, 0x10, 0x74, 0x03, 0x88, 0x53, 0x03, 0xA8, 0x08, 0x74, 0x03, 0x88,
        0x53, 0x04, 0xA8, 0x04, 0x74, 0x03, 0x88, 0x53, 0x05, 0xA8, 0x02, 0x74, 0x03, 0x88, 0x53,
        0x06, 0xA8, 0x01, 0x75, 0x08, 0x8D, 0x43, 0x08, 0xC3, 0x88, 0x13, 0xEB, 0xCA, 0x88, 0x53,
        0x07, 0x8D, 0x43, 0x08, 0xC3,
    ],
    &[
        0x53, 0x56, 0x57, 0x55, 0xBD, 0x40, 0x00, 0x00, 0x00, 0x31, 0xDB, 0x89, 0xD8, 0x89, 0xEF,
        0x88, 0xD9, 0x31, 0xD2, 0xC1, 0xE0, 0x06, 0x89, 0xD6, 0xC1, 0xFE, 0x10, 0xD3, 0xFE, 0x83,
        0xC0, 0x04, 0xC1, 0xE6, 0x08, 0x81, 0xC2, 0x00, 0x00, 0x00, 0x10, 0x89, 0xB0, 0xAC, 0x2B,
        0xA1, 0x00, 0x39, 0xF8, 0x75, 0xE3, 0x43, 0x83, 0xC5, 0x40, 0x83, 0xFB, 0x0D, 0x7C, 0xCF,
        0x5D, 0x5F, 0x5E, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x44, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF0, 0x89, 0x5D, 0xFC,
        0x89, 0x4D, 0xF8, 0x8B, 0x45, 0xF4, 0x50, 0x68, 0x26, 0x4A, 0x59, 0x00, 0x8D, 0x45, 0xBC,
        0x50, 0xE8, 0x8C, 0x82, 0x0C, 0x00, 0x83, 0xC4, 0x0C, 0x8B, 0x45, 0x08, 0x8B, 0x4D, 0xF8,
        0x8B, 0x5D, 0xFC, 0x50, 0x8B, 0x55, 0xF0, 0x8D, 0x45, 0xBC, 0xE8, 0x74, 0xFF, 0xFF, 0xFF,
        0x89, 0xEC, 0x5D, 0xC2, 0x04, 0x00,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0xE8, 0x07, 0x07, 0x03, 0x00, 0xE8, 0x02, 0x07, 0x03, 0x00, 0x66,
        0x85, 0xC0, 0x75, 0x2C, 0xE8, 0x08, 0x83, 0x01, 0x00, 0xE8, 0xF3, 0x06, 0x03, 0x00, 0x66,
        0x85, 0xC0, 0x75, 0x1D, 0x8B, 0x15, 0xEC, 0x4B, 0x7C, 0x00, 0x85, 0xD2, 0x74, 0x13, 0x83,
        0xFA, 0x01, 0x74, 0x0E, 0x83, 0x3D, 0xE4, 0x4B, 0x7C, 0x00, 0x00, 0x75, 0x05, 0xE8, 0x41,
        0x6B, 0x05, 0x00, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x89, 0x5D,
        0xFC, 0x8B, 0x45, 0xF4, 0x8B, 0x0D, 0xF0, 0x4C, 0x7C, 0x00, 0xC6, 0x40, 0x04, 0x01, 0x8B,
        0x5D, 0xFC, 0x8B, 0x55, 0xF8, 0x8B, 0x45, 0xF4, 0xE8, 0x45, 0x1F, 0xFD, 0xFF, 0x8B, 0x45,
        0xF4, 0x8B, 0x90, 0xF8, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF4, 0x89, 0x90, 0xF0, 0x00, 0x00,
        0x00, 0x89, 0xEC, 0x5D, 0x59, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF4, 0x8B, 0x00,
        0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF4, 0x8B, 0x40, 0x04, 0x89, 0x45, 0xFC, 0xFF, 0x4D, 0xF8,
        0x83, 0x7D, 0xF8, 0xFF, 0x74, 0x1A, 0x8B, 0x45, 0xFC, 0x8B, 0x50, 0x28, 0x8B, 0x45, 0xFC,
        0x8B, 0x40, 0x20, 0xE8, 0x5B, 0xFE, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0x83, 0x45, 0xFC, 0x34,
        0xEB, 0xDD, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF4, 0x8B, 0x00,
        0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF4, 0x8B, 0x40, 0x04, 0x89, 0x45, 0xFC, 0xFF, 0x4D, 0xF8,
        0x83, 0x7D, 0xF8, 0xFF, 0x74, 0x1A, 0x8B, 0x45, 0xFC, 0x8B, 0x50, 0x28, 0x8B, 0x45, 0xFC,
        0x8B, 0x40, 0x20, 0xE8, 0x3B, 0xFF, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0x83, 0x45, 0xFC, 0x34,
        0xEB, 0xDD, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF4, 0xBA, 0x71,
        0x2F, 0x59, 0x00, 0xE8, 0x99, 0xB0, 0x03, 0x00, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF4, 0xBA,
        0x7A, 0x2F, 0x59, 0x00, 0xE8, 0x89, 0xB0, 0x03, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xF8,
        0xC7, 0x40, 0x48, 0x40, 0x3B, 0x44, 0x00, 0x8B, 0x45, 0xFC, 0xC7, 0x40, 0x48, 0x10, 0x3C,
        0x44, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x50, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0xD9, 0x45, 0x0C, 0xDC, 0x05, 0xD0, 0xBC, 0x59,
        0x00, 0xDC, 0x0D, 0xD8, 0xBC, 0x59, 0x00, 0xD9, 0xE8, 0xD9, 0xEA, 0xD8, 0xCA, 0xDD, 0xD2,
        0xD9, 0xF8, 0xD9, 0xF0, 0xDE, 0xC1, 0xD9, 0xFD, 0xDD, 0xD9, 0xD9, 0xE8, 0xDE, 0xC1, 0xDC,
        0x3D, 0xE0, 0xBC, 0x59, 0x00, 0xD9, 0xE8, 0xDE, 0xE1, 0xD9, 0x5D, 0xFC, 0xD9, 0x45, 0xFC,
        0x89, 0xEC, 0x5D, 0x58, 0xC2, 0x04, 0x00,
    ],
    &[
        0x55, 0x89, 0xE5, 0xB8, 0x90, 0x3A, 0x85, 0x00, 0xE8, 0x33, 0x90, 0x00, 0x00, 0xE8, 0x5E,
        0x80, 0xF5, 0xFF, 0xE8, 0x79, 0xF6, 0xFB, 0xFF, 0x83, 0x3D, 0xE4, 0x4B, 0x7C, 0x00, 0x02,
        0x75, 0x1C, 0x83, 0x3D, 0x60, 0x90, 0x82, 0x00, 0x00, 0x74, 0x05, 0xE8, 0x32, 0xA3, 0xFC,
        0xFF, 0x83, 0x3D, 0x74, 0x3B, 0x85, 0x00, 0x00, 0x74, 0x05, 0xE8, 0x44, 0xDB, 0x00, 0x00,
        0xE8, 0x0F, 0xFF, 0xFF, 0xFF, 0x5D, 0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0x83, 0xEC, 0x04, 0x89, 0xC7, 0x89, 0xD6, 0xFF, 0x15, 0x1C, 0x04, 0x9F,
        0x00, 0x8D, 0x0C, 0xBD, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD9, 0x39, 0xCB, 0x73, 0x1F, 0x8B,
        0x16, 0x0F, 0xBF, 0x06, 0xC1, 0xFA, 0x10, 0x01, 0xD0, 0x83, 0xC6, 0x04, 0x89, 0x04, 0x24,
        0x83, 0xC3, 0x04, 0xDB, 0x04, 0x24, 0xD9, 0x5B, 0xFC, 0x39, 0xCB, 0x72, 0xE3, 0x8B, 0xC0,
        0x83, 0xC4, 0x04, 0x5F, 0x5E, 0x59, 0xC3,
    ],
];

pub const R618FM_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[],
    &[(36, 0x0055_6150)],
    &[],
    &[],
    &[],
    &[(31, 0x0054_5E80), (55, 0x0047_DB80)],
    &[
        (4, 0x004F_7340),
        (9, 0x004F_7340),
        (19, 0x004D_EF50),
        (24, 0x004F_7340),
        (58, 0x0051_D7B0),
    ],
    &[(38, 0x004F_4590)],
    &[(48, 0x0043_2230)],
    &[(48, 0x0043_2480)],
    &[(18, 0x0047_EE80), (34, 0x0047_EE80)],
    &[],
    &[
        (8, 0x0051_A360),
        (13, 0x0046_9390),
        (18, 0x004D_09B0),
        (41, 0x004D_B680),
        (55, 0x0051_EEA0),
        (60, 0x0051_1270),
    ],
    &[],
];

pub fn r618fm_fnv64(data: &[u8]) -> u64 {
    let mut h = 0xCBF2_9CE4_8422_2325u64;
    for &b in data {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

/// Decode the `call rel32` target at `off` in a dumped body.
pub fn r618fm_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let end = off.checked_add(5)?;
    if code.get(off..end)?.first() != Some(&0xE8) {
        return None;
    }
    let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
    Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
}

// ===========================================================================
// 0x00494860 -- 65 B: first free slot in a 32 x 68-byte table.
// ===========================================================================

pub const R618FM_494860_TABLE: u32 = 0x0072_945C;
pub const R618FM_494860_COUNT: usize = 32;
pub const R618FM_494860_STRIDE: usize = 0x44;
/// First dword of all 32 entries in pairfinal (and all other dumps): zero.
pub const R618FM_494860_FIRST_WORD_PAIRFINAL: [u32; 32] = [0; 32];

/// `sub_494860` @ 0x00494860: returns the first entry whose first dword is 0,
/// or None after 32 entries.  Entry stride is 68 bytes (`add [ebp-4], 0x44`).
pub fn r618fm_494860(first_words: &[u32; R618FM_494860_COUNT]) -> Option<usize> {
    first_words.iter().position(|&w| w == 0)
}

// ===========================================================================
// 0x004E8CE0 -- 65 B: record a signed id / validity flag / tick count.
// ===========================================================================

/// pairfinal 0x821528..0x82153B in all 7 dumps: five zero dwords.
pub const R618FM_4E8CE0_GLOBALS_PAIRFINAL: [u32; 5] = [0; 5];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R618fm4e8ce0State {
    pub g_821528: u32, // a1
    pub g_82152c: u32, // (a1 >= 0) as u32
    pub g_821530: u32, // sub_556150() -> GetTickCount()
    pub g_821534: u32, // cleared
    pub g_821538: u32, // cleared
}

/// `sub_4E8CE0` @ 0x004E8CE0 (`eax=a1`).  The callee at 0x556150 is the
/// no-argument `GetTickCount()` wrapper (decompiled 0x556150).
pub fn r618fm_4e8ce0(
    a1: i32,
    st: &mut R618fm4e8ce0State,
    mut get_tick_count: impl FnMut() -> u32,
) -> u32 {
    st.g_821528 = a1 as u32;
    st.g_82152c = u32::from(a1 >= 0);
    let r = get_tick_count();
    st.g_821530 = r;
    st.g_821534 = 0;
    st.g_821538 = 0;
    r
}

// ===========================================================================
// 0x0055C850 -- 65 B: copy `count` dwords from palette table 0xA1133C.
// ===========================================================================

pub const R618FM_55C850_TABLE: u32 = 0x00A1_133C;
pub const R618FM_55C850_TABLE_DWORDS: usize = 256;
/// pairfinal (and 5 other dumps) first 16 dwords at 0xA1133C.
pub const R618FM_55C850_DUMP_FIRST16_PAIRFINAL: [u32; 16] = [
    0x0000_0000,
    0x1F00_0000,
    0x3F00_0000,
    0x5F00_0000,
    0x7F00_0000,
    0x9F00_0000,
    0xBF00_0000,
    0xDF00_0000,
    0xFF00_0000,
    0xFF24_2424,
    0xFF48_4848,
    0xFF6D_6D6D,
    0xFF91_9191,
    0xFFB6_B6B6,
    0xFFDA_DADA,
    0xFFFF_FFFF,
];
/// dialog dump has a different first 16 entries (palette edited by the dialog).
pub const R618FM_55C850_DUMP_FIRST16_DIALOG: [u32; 16] = [
    0x00FF_FFFF,
    0x11FF_FFFF,
    0x22FF_FFFF,
    0x33FF_FFFF,
    0x44FF_FFFF,
    0x55FF_FFFF,
    0x66FF_FFFF,
    0x77FF_FFFF,
    0x88FF_FFFF,
    0x99FF_FFFF,
    0xAAFF_FFFF,
    0xBBFF_FFFF,
    0xCCFF_FFFF,
    0xDDFF_FFFF,
    0xEEFF_FFFF,
    0xFFFF_FFFF,
];

/// `sub_55C850` @ 0x0055C850 (`eax=index, edx=count, ebx=dst`).  Copies
/// `table[index..index+count]` to `dst`; returns 0 for count <= 0 else count.
pub fn r618fm_55c850(table: &[u32], index: usize, count: i32, dst: &mut [u32]) -> i32 {
    if count <= 0 {
        return 0;
    }
    let n = count as usize;
    for i in 0..n {
        dst[i] = table[index + i];
    }
    count
}

// ===========================================================================
// 0x0056DAF0 -- 65 B: expand an 8-bit mask into eight bytes.
// ===========================================================================

/// `sub_56DAF0` @ 0x0056DAF0 (`al=mask, dl=value, ebx=dst`).  Bit 7 -> dst[0],
/// bit 6 -> dst[1], ... bit 0 -> dst[7]; returns dst+8 (modelled as 8).
pub fn r618fm_56daf0(mask: u8, value: u8, dst: &mut [u8; 8]) -> usize {
    for i in 0..8 {
        if mask & (0x80u8 >> i) != 0 {
            dst[i] = value;
        }
    }
    8
}

// ===========================================================================
// 0x0057C43C -- 65 B: fill the 13 x 16 dword signed-shift ramp at 0xA12BB0.
// ===========================================================================

pub const R618FM_57C43C_TABLE: u32 = 0x00A1_2BAC;
pub const R618FM_57C43C_DWORDS: usize = 13 * 16;
/// pairfinal row 0 (entries 0..16 at 0xA12BB0): signed arithmetic shift at j>=8.
pub const R618FM_57C43C_ROW0_PAIRFINAL: [u32; 16] = [
    0x0000_0000,
    0x0010_0000,
    0x0020_0000,
    0x0030_0000,
    0x0040_0000,
    0x0050_0000,
    0x0060_0000,
    0x0070_0000,
    0xFF80_0000,
    0xFF90_0000,
    0xFFA0_0000,
    0xFFB0_0000,
    0xFFC0_0000,
    0xFFD0_0000,
    0xFFE0_0000,
    0xFFF0_0000,
];

/// `sub_57C43C` @ 0x0057C43C.  For i in 0..13 and j in 0..16:
/// `v2 = j * 0x10000000 (i32); v4 = ((v2 >> 16) >> i) << 8`.
/// Writes 208 dwords at 0xA12BB0 and returns eax = 13*64 = 832.
pub fn r618fm_57c43c(out: &mut [u32; R618FM_57C43C_DWORDS]) -> u32 {
    for i in 0..13u32 {
        for j in 0..16u32 {
            let v2 = (j << 28) as i32;
            let v4 = ((v2 >> 16) >> i).wrapping_shl(8);
            out[(i * 16 + j) as usize] = v4 as u32;
        }
    }
    13 * 64
}

// ===========================================================================
// 0x0047DBD0 -- 66 B: format an int with "%d" then draw it via 0x47DB80.
// ===========================================================================

pub const R618FM_47DBD0_FORMAT: &[u8] = b"%d";
pub const R618FM_47DBD0_FORMAT_VA: u32 = 0x0059_4A26;

/// `sub_47DBD0` @ 0x0047DBD0 (`eax=a1 int, edx=a2, ecx=a3, ebx=a4, [esp+4]=a5`).
/// sprintf("%d") into the 52-byte stack buffer, then tail-call 0x47DB80 with
/// (text, a2, a3, a4, a5).  Returns whatever the draw helper returns.
pub fn r618fm_47dbd0(
    a1: i32,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    mut draw_47db80: impl FnMut(&str, u32, u32, u32, u32) -> i32,
) -> i32 {
    let text = a1.to_string();
    draw_47db80(&text, a2, a3, a4, a5)
}

// ===========================================================================
// 0x004C6C30 -- 66 B: gated frame hook calling 0x51D7B0.
// ===========================================================================

/// pairfinal 0x7C4BEC=0, 0x7C4BE4=0 (both zero in all 7 dumps).
pub const R618FM_4C6C30_GLOBALS_PAIRFINAL: [u32; 2] = [0, 0];

/// `sub_4C6C30` @ 0x004C6C30.  Calls 0x4F7340 twice; when its low 16 bits are
/// zero calls 0x4DEF50 and 0x4F7340 again.  Only if that low word is also
/// zero, 0x7C4BEC is neither 0 nor 1 and 0x7C4BE4 == 0, calls 0x51D7B0 and
/// returns its value.  Otherwise returns the last 0x4F7340 result.
pub fn r618fm_4c6c30(
    mut f_4f7340: impl FnMut() -> i32,
    mut f_4def50: impl FnMut(),
    g_7c4bec: u32,
    g_7c4be4: u32,
    mut f_51d7b0: impl FnMut() -> i32,
) -> i32 {
    f_4f7340();
    let mut result = f_4f7340();
    if (result as u16) == 0 {
        f_4def50();
        result = f_4f7340();
        if (result as u16) == 0 && g_7c4bec != 0 && g_7c4bec != 1 && g_7c4be4 == 0 {
            return f_51d7b0();
        }
    }
    result
}

// ===========================================================================
// 0x00522620 -- 66 B: initialise an object via 0x4F4590 then copy f8 -> f0.
// ===========================================================================

pub const R618FM_522620_G_7C4CF0_PAIRFINAL: u32 = 0;
pub const R618FM_522620_FLAG4: u8 = 1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R618fm522620Obj {
    pub flag4: u8, // +0x04
    pub f_f0: u32, // +0xF0
    pub f_f8: u32, // +0xF8
}

/// `sub_522620` @ 0x00522620 (`eax=obj, edx=a2, ebx=a3`).  Sets byte +4 to 1,
/// calls 0x4F4590(obj, a2, dword_7C4CF0, a3), then copies +0xF8 to +0xF0.
pub fn r618fm_522620(
    obj: &mut R618fm522620Obj,
    a2: u32,
    g_7c4cf0: u32,
    a3: u32,
    mut call_4f4590: impl FnMut(&mut R618fm522620Obj, u32, u32, u32),
) {
    obj.flag4 = R618FM_522620_FLAG4;
    call_4f4590(obj, a2, g_7c4cf0, a3);
    obj.f_f0 = obj.f_f8;
}

// ===========================================================================
// 0x004323A0 / 0x00432510 -- 67 B: walk a count/pointer record array (52 B).
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R618fm4323Record {
    pub f20: u32, // +0x20 -> eax argument
    pub f28: u32, // +0x28 -> edx argument
}

pub const R618FM_4323A0_CALLEE: u32 = 0x0043_2230;
pub const R618FM_432510_CALLEE: u32 = 0x0043_2480;
/// pairfinal &dword_64F194: count=8, base=0x05DAE735 (dialog dump has count=0).
pub const R618FM_4323A0_DUMP_COUNT_PAIRFINAL: u32 = 8;
pub const R618FM_4323A0_DUMP_BASE_PAIRFINAL: u32 = 0x05DA_E735;
pub const R618FM_4323A0_DUMP_F20_PAIRFINAL: [u32; 8] =
    [0x1A, 0x6D, 0x27, 0x0C, 0x0C, 0x0C, 0x0C, 0x1A];
pub const R618FM_4323A0_DUMP_F28_PAIRFINAL: [u32; 8] = [
    0x05DA_EA0D,
    0x05DA_F088,
    0x05DA_F6C1,
    0x05DA_F925,
    0x05DA_FA33,
    0x05DA_FB41,
    0x05DA_FC4F,
    0x05DA_FE05,
];

fn r618fm_walk_4323(
    count: u32,
    base: u32,
    records: &[R618fm4323Record],
    mut call: impl FnMut(u32, u32),
) -> u32 {
    let mut left = count;
    let mut ptr = base;
    let mut result = base;
    let mut idx = 0usize;
    loop {
        left = left.wrapping_sub(1);
        if left == u32::MAX {
            break;
        }
        let r = records[idx];
        call(r.f20, r.f28);
        result = ptr;
        ptr = ptr.wrapping_add(0x34);
        idx += 1;
    }
    result
}

/// `sub_4323A0` @ 0x004323A0 (`eax=a1`): calls 0x432230(rec+0x20, rec+0x28)
/// for count records starting at a1[1], stride 52; returns the last pointer.
pub fn r618fm_4323a0(
    count: u32,
    base: u32,
    records: &[R618fm4323Record],
    call: impl FnMut(u32, u32),
) -> u32 {
    r618fm_walk_4323(count, base, records, call)
}

/// `sub_432510` @ 0x00432510: same walk, calls 0x432480 instead.
pub fn r618fm_432510(
    count: u32,
    base: u32,
    records: &[R618fm4323Record],
    call: impl FnMut(u32, u32),
) -> u32 {
    r618fm_walk_4323(count, base, records, call)
}

// ===========================================================================
// 0x00443DD0 -- 67 B: install CEB_DONE / CEB_CANCEL callbacks (+0x48).
// ===========================================================================

pub const R618FM_443DD0_DONE: &[u8] = b"CEB_DONE\0";
pub const R618FM_443DD0_CANCEL: &[u8] = b"CEB_CANCEL\0";
pub const R618FM_443DD0_DONE_VA: u32 = 0x0059_2F71;
pub const R618FM_443DD0_CANCEL_VA: u32 = 0x0059_2F7A;
pub const R618FM_443DD0_CB_DONE: u32 = 0x0044_3B40;
pub const R618FM_443DD0_CB_CANCEL: u32 = 0x0044_3C10;
pub const R618FM_443B40_HEAD: [u8; 6] = [0x55, 0x89, 0xE5, 0x83, 0xEC, 0x18];
pub const R618FM_443C10_HEAD: [u8; 6] = [0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC];

/// `sub_443DD0` @ 0x00443DD0 (`eax=this`): find "CEB_DONE" and "CEB_CANCEL"
/// via 0x47EE80(this, name), store 0x443B40 / 0x443C10 at +0x48, return the
/// cancel node.  `find` models 0x47EE80.
pub fn r618fm_443dd0(
    this: u32,
    mut find: impl FnMut(u32, &[u8]) -> usize,
    mut set_cb: impl FnMut(usize, u32),
) -> usize {
    let done = find(this, R618FM_443DD0_DONE);
    let cancel = find(this, R618FM_443DD0_CANCEL);
    set_cb(done, R618FM_443DD0_CB_DONE);
    set_cb(cancel, R618FM_443DD0_CB_CANCEL);
    cancel
}

// ===========================================================================
// 0x00500E60 -- 67 B: x87 logistic-shaped curve 1 - 0.8 / (2^w + 1).
// ===========================================================================

pub const R618FM_500E60_OFFSET_BITS: u64 = 0xBFE0_0000_0000_0000; // -0.5
pub const R618FM_500E60_SCALE_BITS: u64 = 0xC029_21F9_F01B_866E; // -12.56636
pub const R618FM_500E60_NUM_BITS: u64 = 0x3FE9_9999_9999_999A; // 0.8
pub const R618FM_500E60_CALLER_MUL_BITS: u32 = 0x3F40_0000; // flt_59BCE8 = 0.75

/// `sub_500E60` @ 0x00500E60 (stdcall, f32 on stack).
/// `w = log2(e) * ((x - 0.5) * -12.56636)`, result `f32(1 - 0.8 / (2^w + 1))`.
pub fn r618fm_500e60(x: f32) -> f32 {
    let offset = f64::from_bits(R618FM_500E60_OFFSET_BITS);
    let scale = f64::from_bits(R618FM_500E60_SCALE_BITS);
    let num = f64::from_bits(R618FM_500E60_NUM_BITS);
    let w = std::f64::consts::LOG2_E * ((x as f64 + offset) * scale);
    (1.0 - num / (2f64.powf(w) + 1.0)) as f32
}

// ===========================================================================
// 0x00511320 -- 67 B: per-frame update chain with 7C4BE4==2 gates.
// ===========================================================================

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R618fm511320Globals {
    pub g_7c4be4: u32,
    pub g_829060: u32,
    pub g_853b74: u32,
}

/// pairfinal 0x7C4BE4=0, 0x829060=0, 0x853B74=0 (all zero in 7/7 dumps).
pub const R618FM_511320_DUMP_GLOBALS_PAIRFINAL: [u32; 3] = [0, 0, 0];
pub const R618FM_511320_ARG_853A90: u32 = 0x0085_3A90;
/// First 8 bytes at 0x853A90 in pairfinal are zero.
pub const R618FM_511320_ARG_HEAD_PAIRFINAL: [u8; 8] = [0; 8];
/// `pause` dump entry hook: E9 rel32 (rel=0x0BD202DF) + 0F 1F 00.
pub const R618FM_511320_PAUSE_HOOK: [u8; 8] = [0xE9, 0xDF, 0x02, 0xD2, 0x0B, 0x0F, 0x1F, 0x00];

/// `sub_511320` @ 0x00511320.  `eax=0x853A90; call 0x51A360`, then 0x469390,
/// 0x4D09B0; if dword_7C4BE4==2 and dword_829060!=0 call 0x4DB680; if ==2 and
/// dword_853B74!=0 call 0x51EEA0; finally return 0x511270().
pub fn r618fm_511320(
    g: &R618fm511320Globals,
    mut call_51a360: impl FnMut(u32),
    mut call_469390: impl FnMut(),
    mut call_4d09b0: impl FnMut(),
    mut call_4db680: impl FnMut(),
    mut call_51eea0: impl FnMut(),
    mut call_511270: impl FnMut() -> i32,
) -> i32 {
    call_51a360(R618FM_511320_ARG_853A90);
    call_469390();
    call_4d09b0();
    if g.g_7c4be4 == 2 {
        if g.g_829060 != 0 {
            call_4db680();
        }
        if g.g_853b74 != 0 {
            call_51eea0();
        }
    }
    call_511270()
}

// ===========================================================================
// 0x0054B360 -- 67 B: unpack dwords of two signed i16 into f32 sums.
// ===========================================================================

/// pairfinal 0x9F041C = 0x0057B280 (7/7 dumps); the target is `emms; ret`.
pub const R618FM_54B360_MMX_PTR: u32 = 0x0057_B280;
pub const R618FM_54B360_MMX_CODE: [u8; 3] = [0x0F, 0x77, 0xC3];

/// `sub_54B360` @ 0x0054B360 (`eax=count, edx=src, ebx=dst`).  Calls
/// `[0x9F041C]` (observed `emms; ret`, leaving eax=count), then for each
/// dword writes `(float)((i16)low + (i16)high)` to dst[i].  Returns the last
/// sum (or the callback's eax when count <= 0).
pub fn r618fm_54b360(
    count: i32,
    src: &[[i16; 2]],
    dst: &mut [f32],
    mut mmx_callback: impl FnMut(i32) -> i32,
) -> i32 {
    let mut result = mmx_callback(count);
    if count > 0 {
        for i in 0..count as usize {
            result = src[i][0] as i32 + src[i][1] as i32;
            dst[i] = result as f32;
        }
    }
    result
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r618fm_dump_code_table_matches_dumps() {
        assert_eq!(R618FM_NAMES.len(), 14);
        assert_eq!(R618FM_EAS.len(), 14);
        assert_eq!(R618FM_SIZES.len(), 14);
        assert_eq!(R618FM_CODE_SHA256.len(), 14);
        assert_eq!(R618FM_CODE_FNV64.len(), 14);
        assert_eq!(R618FM_CODE.len(), 14);
        assert_eq!(R618FM_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R618FM_CODE[i].len(),
                R618FM_SIZES[i] as usize,
                "{}",
                R618FM_NAMES[i]
            );
            assert_eq!(
                r618fm_fnv64(R618FM_CODE[i]),
                R618FM_CODE_FNV64[i],
                "{}",
                R618FM_NAMES[i]
            );
            assert_eq!(R618FM_CODE_SHA256[i].len(), 64);
            for &(off, target) in R618FM_DIRECT_CALLS[i] {
                assert_eq!(
                    r618fm_call_target(R618FM_CODE[i], R618FM_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R618FM_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 19);
        assert_eq!(R618FM_SIZES.iter().sum::<u16>(), 925);
        assert_eq!(R618FM_EAS[0], 0x0049_4860);
        assert_eq!(R618FM_EAS[13], 0x0054_B360);
        assert_eq!(
            R618FM_CODE_SHA256[12],
            "0c53288d155dfe64f81cf6c685ae82b0a69d4f24cb0c8addb2468ae86538718e"
        );
        // 0x511320 is the one body not identical in 7/7 dumps: `pause` has a
        // trampoline at the entry, its tail from offset 8 is the same.
        assert_eq!(
            &R618FM_CODE[12][..8],
            &[0x55, 0x89, 0xE5, 0xB8, 0x90, 0x3A, 0x85, 0x00]
        );
        assert_eq!(R618FM_511320_PAUSE_HOOK[0], 0xE9);
        assert_ne!(&R618FM_CODE[12][..8], &R618FM_511320_PAUSE_HOOK);

        // dump immediates / globals embedded in the bodies
        assert_eq!(&R618FM_CODE[0][10..14], &[0x5C, 0x94, 0x72, 0x00]); // table 0x72945C
        assert_eq!(&R618FM_CODE[0][30..34], &[0x83, 0x45, 0xFC, 0x44]); // stride 0x44
        assert_eq!(&R618FM_CODE[0][34..38], &[0x83, 0x7D, 0xF8, 0x20]); // count 32
        assert_eq!(&R618FM_CODE[1][13..18], &[0xA3, 0x28, 0x15, 0x82, 0x00]); // 0x821528
        assert_eq!(&R618FM_CODE[1][31..36], &[0xA3, 0x2C, 0x15, 0x82, 0x00]); // 0x82152C
        assert_eq!(&R618FM_CODE[1][43..48], &[0xA3, 0x30, 0x15, 0x82, 0x00]); // 0x821530
        assert_eq!(&R618FM_CODE[2][6..11], &[0xB9, 0x3C, 0x13, 0xA1, 0x00]); // 0xA1133C
        assert_eq!(&R618FM_CODE[3][0..4], &[0xA8, 0x80, 0x75, 0x32]); // test al,80h
        assert_eq!(
            &R618FM_CODE[4][35..41],
            &[0x81, 0xC2, 0x00, 0x00, 0x00, 0x10]
        ); // 0x10000000
        assert_eq!(
            &R618FM_CODE[4][41..47],
            &[0x89, 0xB0, 0xAC, 0x2B, 0xA1, 0x00]
        ); // 0xA12BAC
        assert_eq!(&R618FM_CODE[5][22..27], &[0x68, 0x26, 0x4A, 0x59, 0x00]); // "%d"
        assert_eq!(
            &R618FM_CODE[6][34..40],
            &[0x8B, 0x15, 0xEC, 0x4B, 0x7C, 0x00]
        ); // 0x7C4BEC
        assert_eq!(
            &R618FM_CODE[6][49..55],
            &[0x83, 0x3D, 0xE4, 0x4B, 0x7C, 0x00]
        ); // 0x7C4BE4
        assert_eq!(
            &R618FM_CODE[7][19..25],
            &[0x8B, 0x0D, 0xF0, 0x4C, 0x7C, 0x00]
        ); // 0x7C4CF0
        assert_eq!(
            &R618FM_CODE[7][46..52],
            &[0x8B, 0x90, 0xF8, 0x00, 0x00, 0x00]
        ); // +0xF8
        assert_eq!(
            &R618FM_CODE[7][55..61],
            &[0x89, 0x90, 0xF0, 0x00, 0x00, 0x00]
        ); // +0xF0
        assert_eq!(&R618FM_CODE[8][56..60], &[0x83, 0x45, 0xFC, 0x34]); // stride 0x34
        assert_eq!(
            &R618FM_CODE[10][45..52],
            &[0xC7, 0x40, 0x48, 0x40, 0x3B, 0x44, 0x00]
        ); // +0x48
        assert_eq!(
            &R618FM_CODE[10][55..62],
            &[0xC7, 0x40, 0x48, 0x10, 0x3C, 0x44, 0x00]
        ); // +0x48
        assert_eq!(
            &R618FM_CODE[11][10..16],
            &[0xDC, 0x05, 0xD0, 0xBC, 0x59, 0x00]
        ); // 0x59BCD0
        assert_eq!(
            &R618FM_CODE[11][16..22],
            &[0xDC, 0x0D, 0xD8, 0xBC, 0x59, 0x00]
        ); // 0x59BCD8
        assert_eq!(
            &R618FM_CODE[11][44..50],
            &[0xDC, 0x3D, 0xE0, 0xBC, 0x59, 0x00]
        ); // 0x59BCE0
        assert_eq!(&R618FM_CODE[12][3..8], &[0xB8, 0x90, 0x3A, 0x85, 0x00]); // 0x853A90
        assert_eq!(
            &R618FM_CODE[12][23..30],
            &[0x83, 0x3D, 0xE4, 0x4B, 0x7C, 0x00, 0x02]
        ); // ==2
        assert_eq!(
            &R618FM_CODE[13][10..16],
            &[0xFF, 0x15, 0x1C, 0x04, 0x9F, 0x00]
        ); // [0x9F041C]
        assert_eq!(
            &R618FM_CODE[13][48..54],
            &[0xDB, 0x04, 0x24, 0xD9, 0x5B, 0xFC]
        );
    }

    #[test]
    fn r618fm_494860_first_zero_slot() {
        assert_eq!(R618FM_494860_TABLE, 0x0072_945C);
        assert_eq!(R618FM_494860_COUNT, 32);
        assert_eq!(R618FM_494860_STRIDE, 0x44);
        assert_eq!(R618FM_494860_FIRST_WORD_PAIRFINAL, [0u32; 32]);
        assert_eq!(r618fm_494860(&R618FM_494860_FIRST_WORD_PAIRFINAL), Some(0));
        let mut t = [1u32; 32];
        assert_eq!(r618fm_494860(&t), None);
        t[17] = 0;
        assert_eq!(r618fm_494860(&t), Some(17));
        t[3] = 0;
        assert_eq!(r618fm_494860(&t), Some(3));
    }

    #[test]
    fn r618fm_4e8ce0_records_tick_and_flag() {
        assert_eq!(R618FM_4E8CE0_GLOBALS_PAIRFINAL, [0u32; 5]);
        let mut st = R618fm4e8ce0State::default();
        let r = r618fm_4e8ce0(-7, &mut st, || 0x1234_5678);
        assert_eq!(r, 0x1234_5678);
        assert_eq!(st.g_821528, (-7i32) as u32);
        assert_eq!(st.g_82152c, 0);
        assert_eq!(st.g_821530, 0x1234_5678);
        assert_eq!(st.g_821534, 0);
        assert_eq!(st.g_821538, 0);
        st.g_821534 = 99;
        st.g_821538 = 98;
        let r = r618fm_4e8ce0(0, &mut st, || 42);
        assert_eq!(r, 42);
        assert_eq!(st.g_821528, 0);
        assert_eq!(st.g_82152c, 1);
        assert_eq!(st.g_821530, 42);
        assert_eq!(st.g_821534, 0);
        assert_eq!(st.g_821538, 0);
        let r = r618fm_4e8ce0(i32::MAX, &mut st, || 0xFFFF_FFFF);
        assert_eq!(r, 0xFFFF_FFFF);
        assert_eq!(st.g_82152c, 1);
    }

    #[test]
    fn r618fm_55c850_copies_palette_dwords() {
        assert_eq!(R618FM_55C850_TABLE, 0x00A1_133C);
        assert_eq!(R618FM_55C850_TABLE_DWORDS, 256);
        let table = R618FM_55C850_DUMP_FIRST16_PAIRFINAL;
        let mut dst = [0xDEAD_BEEFu32; 16];
        let n = r618fm_55c850(&table, 8, 8, &mut dst);
        assert_eq!(n, 8);
        assert_eq!(&dst[..8], &table[8..16]);
        assert_eq!(dst[8], 0xDEAD_BEEF);
        let n = r618fm_55c850(&table, 0, 16, &mut dst);
        assert_eq!(n, 16);
        assert_eq!(dst, table);
        let before = dst;
        assert_eq!(r618fm_55c850(&table, 0, 0, &mut dst), 0);
        assert_eq!(r618fm_55c850(&table, 0, -1, &mut dst), 0);
        assert_eq!(dst, before);
        assert_ne!(
            R618FM_55C850_DUMP_FIRST16_PAIRFINAL,
            R618FM_55C850_DUMP_FIRST16_DIALOG
        );
        assert_eq!(R618FM_55C850_DUMP_FIRST16_DIALOG[0], 0x00FF_FFFF);
    }

    #[test]
    fn r618fm_56daf0_expands_mask_bits() {
        for mask in 0..=255u8 {
            let mut dst = [0xEEu8; 8];
            assert_eq!(r618fm_56daf0(mask, 0x5A, &mut dst), 8);
            for i in 0..8 {
                let expect = if mask & (0x80u8 >> i) != 0 {
                    0x5A
                } else {
                    0xEE
                };
                assert_eq!(dst[i], expect, "mask {mask:#04x} byte {i}");
            }
        }
        let mut dst = [0u8; 8];
        r618fm_56daf0(0, 0xFF, &mut dst);
        assert_eq!(dst, [0u8; 8]);
        r618fm_56daf0(0xFF, 0x11, &mut dst);
        assert_eq!(dst, [0x11u8; 8]);
    }

    #[test]
    fn r618fm_57c43c_fills_ramp_table() {
        assert_eq!(R618FM_57C43C_TABLE, 0x00A1_2BAC);
        let mut out = [0xDEAD_BEEFu32; R618FM_57C43C_DWORDS];
        let ret = r618fm_57c43c(&mut out);
        assert_eq!(ret, 832);
        assert_eq!(&out[..16], &R618FM_57C43C_ROW0_PAIRFINAL);
        assert_eq!(out[1], 0x0010_0000);
        assert_eq!(out[8], 0xFF80_0000);
        assert_eq!(out[17], 0x0008_0000);
        assert_eq!(out[12 * 16 + 1], 0x100);
        assert_eq!(out[12 * 16 + 15], 0xFFFF_FF00);
        for i in 0..13u32 {
            for j in 0..16u32 {
                let v2 = (j << 28) as i32;
                let expect = ((v2 >> 16) >> i).wrapping_shl(8) as u32;
                assert_eq!(out[(i * 16 + j) as usize], expect, "i={i} j={j}");
            }
        }
    }

    #[test]
    fn r618fm_47dbd0_formats_decimal_for_draw() {
        assert_eq!(R618FM_47DBD0_FORMAT, b"%d");
        assert_eq!(R618FM_47DBD0_FORMAT_VA, 0x0059_4A26);
        let mut seen = Vec::new();
        let ret = r618fm_47dbd0(-2_147_483_648, 10, 20, 30, 40, |s, x, y, c, z| {
            seen.push((s.to_string(), x, y, c, z));
            77
        });
        assert_eq!(ret, 77);
        assert_eq!(seen, vec![("-2147483648".to_string(), 10, 20, 30, 40)]);
        let mut texts = Vec::new();
        for v in [0i32, 1, -1, 12345, i32::MAX] {
            r618fm_47dbd0(v, 0, 0, 0, 0, |s, _, _, _, _| {
                texts.push(s.to_string());
                0
            });
        }
        assert_eq!(texts, ["0", "1", "-1", "12345", "2147483647"]);
    }

    #[test]
    fn r618fm_4c6c30_gated_final_call() {
        assert_eq!(R618FM_4C6C30_GLOBALS_PAIRFINAL, [0, 0]);
        let ev = std::cell::RefCell::new(Vec::new());
        let ret = r618fm_4c6c30(
            || {
                ev.borrow_mut().push("7340");
                0x10001
            },
            || ev.borrow_mut().push("def50"),
            0,
            0,
            || {
                ev.borrow_mut().push("51d7b0");
                9
            },
        );
        assert_eq!(ret, 0x10001);
        assert_eq!(*ev.borrow(), ["7340", "7340"]);

        let mut seq = [1i32, 0, 5].into_iter();
        let ev2 = std::cell::RefCell::new(Vec::new());
        let ret = r618fm_4c6c30(
            || seq.next().unwrap(),
            || ev2.borrow_mut().push("def50"),
            2,
            0,
            || {
                ev2.borrow_mut().push("51d7b0");
                9
            },
        );
        assert_eq!(ret, 5);
        assert_eq!(*ev2.borrow(), ["def50"]);

        let mut seq = [1i32, 0, 0].into_iter();
        let ev3 = std::cell::RefCell::new(Vec::new());
        let ret = r618fm_4c6c30(
            || seq.next().unwrap(),
            || ev3.borrow_mut().push("def50"),
            2,
            0,
            || {
                ev3.borrow_mut().push("51d7b0");
                0x77
            },
        );
        assert_eq!(ret, 0x77);
        assert_eq!(*ev3.borrow(), ["def50", "51d7b0"]);

        for (bec, be4) in [(0u32, 0u32), (1, 0), (2, 1), (3, 0xFFFF_FFFF)] {
            let mut seq = [1i32, 0, 0].into_iter();
            let mut hit = false;
            let ret = r618fm_4c6c30(
                || seq.next().unwrap(),
                || {},
                bec,
                be4,
                || {
                    hit = true;
                    9
                },
            );
            assert!(!hit, "bec={bec} be4={be4}");
            assert_eq!(ret, 0);
        }
        let mut seq = [1i32, 0, 0].into_iter();
        let mut hit = false;
        let ret = r618fm_4c6c30(
            || seq.next().unwrap(),
            || {},
            0xFFFF_FFFF,
            0,
            || {
                hit = true;
                9
            },
        );
        assert!(hit);
        assert_eq!(ret, 9);
    }

    #[test]
    fn r618fm_522620_initializes_and_copies_f8_to_f0() {
        assert_eq!(R618FM_522620_G_7C4CF0_PAIRFINAL, 0);
        let mut obj = R618fm522620Obj::default();
        let mut seen = Vec::new();
        r618fm_522620(&mut obj, 11, 22, 33, |o, a2, g, a3| {
            assert_eq!(o.flag4, 1);
            assert_eq!((a2, g, a3), (11, 22, 33));
            seen.push((a2, g, a3));
            o.f_f8 = 0xABCD;
        });
        assert_eq!(seen, vec![(11, 22, 33)]);
        assert_eq!(obj.flag4, 1);
        assert_eq!(obj.f_f0, 0xABCD);
        assert_eq!(obj.f_f8, 0xABCD);
        obj.f_f0 = 7;
        obj.f_f8 = 8;
        r618fm_522620(&mut obj, 0, 0, 0, |o, _, _, _| {
            o.f_f8 = 9;
        });
        assert_eq!(obj.f_f0, 9);
    }

    #[test]
    fn r618fm_4323a0_walks_52_byte_records() {
        assert_eq!(R618FM_4323A0_CALLEE, 0x0043_2230);
        assert_eq!(R618FM_4323A0_DUMP_COUNT_PAIRFINAL, 8);
        assert_eq!(R618FM_4323A0_DUMP_BASE_PAIRFINAL, 0x05DA_E735);
        let recs: Vec<R618fm4323Record> = (0..8)
            .map(|i| R618fm4323Record {
                f20: R618FM_4323A0_DUMP_F20_PAIRFINAL[i],
                f28: R618FM_4323A0_DUMP_F28_PAIRFINAL[i],
            })
            .collect();
        let mut seen = Vec::new();
        let ret = r618fm_4323a0(8, R618FM_4323A0_DUMP_BASE_PAIRFINAL, &recs, |a, b| {
            seen.push((a, b))
        });
        assert_eq!(ret, 0x05DA_E735 + 7 * 0x34);
        assert_eq!(seen.len(), 8);
        assert_eq!(seen[0], (0x1A, 0x05DA_EA0D));
        assert_eq!(seen[7], (0x1A, 0x05DA_FE05));
        let mut none = Vec::new();
        let ret = r618fm_4323a0(0, 0x1234, &recs, |a, b| none.push((a, b)));
        assert_eq!(ret, 0x1234);
        assert!(none.is_empty());
    }

    #[test]
    fn r618fm_432510_walks_52_byte_records() {
        assert_eq!(R618FM_432510_CALLEE, 0x0043_2480);
        let recs: Vec<R618fm4323Record> = (0..8)
            .map(|i| R618fm4323Record {
                f20: R618FM_4323A0_DUMP_F20_PAIRFINAL[i],
                f28: R618FM_4323A0_DUMP_F28_PAIRFINAL[i],
            })
            .collect();
        let mut seen = Vec::new();
        let ret = r618fm_432510(8, 0x05DA_E735, &recs, |a, b| seen.push((a, b)));
        assert_eq!(ret, 0x05DA_E8A1);
        assert_eq!(seen.len(), 8);
        assert_eq!(seen[1], (0x6D, 0x05DA_F088));
        assert_eq!(seen[4], (0x0C, 0x05DA_FA33));
        let mut none = Vec::new();
        let ret = r618fm_432510(0, 0xFFFF_FF00, &recs, |a, b| none.push((a, b)));
        assert_eq!(ret, 0xFFFF_FF00);
        assert!(none.is_empty());
    }

    #[test]
    fn r618fm_443dd0_installs_done_cancel_handlers() {
        assert_eq!(R618FM_443DD0_DONE, b"CEB_DONE\0");
        assert_eq!(R618FM_443DD0_CANCEL, b"CEB_CANCEL\0");
        assert_eq!(R618FM_443DD0_DONE_VA, 0x0059_2F71);
        assert_eq!(R618FM_443DD0_CANCEL_VA, 0x0059_2F7A);
        assert_eq!(R618FM_443B40_HEAD, [0x55, 0x89, 0xE5, 0x83, 0xEC, 0x18]);
        assert_eq!(R618FM_443C10_HEAD, [0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC]);
        let names: [&[u8]; 3] = [b"OTHER", b"CEB_DONE\0", b"CEB_CANCEL\0"];
        let mut order = Vec::new();
        let ret = r618fm_443dd0(
            0x99,
            |this, name| {
                assert_eq!(this, 0x99);
                names.iter().position(|n| *n == name).unwrap()
            },
            |idx, val| order.push((idx, val)),
        );
        assert_eq!(ret, 2);
        assert_eq!(order, vec![(1, 0x0044_3B40), (2, 0x0044_3C10)]);
        assert_eq!(R618FM_443DD0_CB_DONE, 0x0044_3B40);
        assert_eq!(R618FM_443DD0_CB_CANCEL, 0x0044_3C10);
    }

    #[test]
    fn r618fm_500e60_sigmoid_matches_dump_constants() {
        assert_eq!(R618FM_500E60_OFFSET_BITS, 0xBFE0_0000_0000_0000);
        assert_eq!(R618FM_500E60_SCALE_BITS, 0xC029_21F9_F01B_866E);
        assert_eq!(R618FM_500E60_NUM_BITS, 0x3FE9_9999_9999_999A);
        assert_eq!(R618FM_500E60_CALLER_MUL_BITS, 0x3F40_0000);
        assert_eq!(f64::from_bits(R618FM_500E60_OFFSET_BITS), -0.5);
        assert_eq!(f32::from_bits(R618FM_500E60_CALLER_MUL_BITS), 0.75);
        assert_eq!(r618fm_500e60(0.5).to_bits(), 0x3F19_999A);
        for (x, expect) in [
            (0.0f32, 0.998_508_8f32),
            (0.125, 0.992_877_3),
            (0.25, 0.966_860_8),
            (0.75, 0.233_139_2),
            (1.0, 0.201_491_2),
        ] {
            let y = r618fm_500e60(x);
            assert!((y - expect).abs() < 2e-6, "x={x} y={y} expect={expect}");
        }
        assert!(r618fm_500e60(-0.5) > 0.999_99);
    }

    #[test]
    fn r618fm_511320_update_order_and_globals() {
        assert_eq!(R618FM_511320_DUMP_GLOBALS_PAIRFINAL, [0, 0, 0]);
        assert_eq!(R618FM_511320_ARG_853A90, 0x0085_3A90);
        assert_eq!(R618FM_511320_ARG_HEAD_PAIRFINAL, [0u8; 8]);
        let run = |g: R618fm511320Globals| -> (i32, Vec<&'static str>) {
            let ev = std::cell::RefCell::new(Vec::new());
            let r = r618fm_511320(
                &g,
                |a| {
                    assert_eq!(a, 0x0085_3A90);
                    ev.borrow_mut().push("51a360");
                },
                || ev.borrow_mut().push("469390"),
                || ev.borrow_mut().push("4d09b0"),
                || ev.borrow_mut().push("4db680"),
                || ev.borrow_mut().push("51eea0"),
                || {
                    ev.borrow_mut().push("511270");
                    0x55
                },
            );
            (r, ev.into_inner())
        };
        let (r, ev) = run(R618fm511320Globals {
            g_7c4be4: 0,
            g_829060: 1,
            g_853b74: 1,
        });
        assert_eq!(r, 0x55);
        assert_eq!(ev, ["51a360", "469390", "4d09b0", "511270"]);
        let (_, ev) = run(R618fm511320Globals {
            g_7c4be4: 2,
            g_829060: 1,
            g_853b74: 1,
        });
        assert_eq!(
            ev,
            ["51a360", "469390", "4d09b0", "4db680", "51eea0", "511270"]
        );
        let (_, ev) = run(R618fm511320Globals {
            g_7c4be4: 2,
            g_829060: 0,
            g_853b74: 1,
        });
        assert_eq!(ev, ["51a360", "469390", "4d09b0", "51eea0", "511270"]);
        let (_, ev) = run(R618fm511320Globals {
            g_7c4be4: 2,
            g_829060: 1,
            g_853b74: 0,
        });
        assert_eq!(ev, ["51a360", "469390", "4d09b0", "4db680", "511270"]);
        let (_, ev) = run(R618fm511320Globals {
            g_7c4be4: 1,
            g_829060: 1,
            g_853b74: 1,
        });
        assert_eq!(ev, ["51a360", "469390", "4d09b0", "511270"]);
    }

    #[test]
    fn r618fm_54b360_unpacks_i16_pair_sums() {
        assert_eq!(R618FM_54B360_MMX_PTR, 0x0057_B280);
        assert_eq!(R618FM_54B360_MMX_CODE, [0x0F, 0x77, 0xC3]);
        let src = [[2i16, 1i16], [-3, 4], [i16::MIN, 0]];
        let mut dst = [0f32; 3];
        let ret = r618fm_54b360(3, &src, &mut dst, |n| {
            assert_eq!(n, 3);
            0x1234
        });
        assert_eq!(ret, -32768);
        assert_eq!(dst, [3.0, 1.0, -32768.0]);
        let mut dst2 = [7.0f32; 2];
        let ret = r618fm_54b360(0, &src, &mut dst2, |n| {
            assert_eq!(n, 0);
            0x77
        });
        assert_eq!(ret, 0x77);
        assert_eq!(dst2, [7.0, 7.0]);
        let src2 = [[i16::MAX, i16::MAX]];
        let mut dst3 = [0f32; 1];
        let ret = r618fm_54b360(1, &src2, &mut dst3, |_| 0);
        assert_eq!(ret, 65534);
        assert_eq!(dst3, [65534.0]);
        let ret = r618fm_54b360(-5, &src2, &mut dst3, |n| n);
        assert_eq!(ret, -5);
    }
}
