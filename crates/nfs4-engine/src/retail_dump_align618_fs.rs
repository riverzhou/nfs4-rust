//! Round 618 Batch FS -- dump-numeric alignment of 14 functions (75-76 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! The dump globals/tables quoted in the tests were read through the same kit.
//! No image or perceptual metric is used.

#![allow(dead_code)]

/// Dump order used by every `R618FS_*` per-dump observation.
pub const R618FS_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R618FS_NAMES: [&str; 14] = [
    "sub_554440",
    "sub_589F15",
    "sub_58A50E",
    "sub_58B21D",
    "sub_58CB42",
    "sub_431CF0",
    "sub_46F1F0",
    "sub_488390",
    "sub_4BCD50",
    "sub_504B90",
    "sub_518430",
    "sub_51B460",
    "sub_534590",
    "sub_54505A",
];

pub const R618FS_EAS: [u32; 14] = [
    0x0055_4440,
    0x0058_9F15,
    0x0058_A50E,
    0x0058_B21D,
    0x0058_CB42,
    0x0043_1CF0,
    0x0046_F1F0,
    0x0048_8390,
    0x004B_CD50,
    0x0050_4B90,
    0x0051_8430,
    0x0051_B460,
    0x0053_4590,
    0x0054_505A,
];

pub const R618FS_SIZES: [u16; 14] = [75, 75, 75, 75, 75, 76, 76, 76, 76, 76, 76, 76, 76, 76];

pub const R618FS_CODE_SHA256: [&str; 14] = [
    "9fbb948f192acb8e769bd02b5aa403ba5b9f3053569b840d2629d1a6f6d320c4",
    "bf14c8c1845021ad8e1f5c68a9f02b3fe4f9e84f341bc7caa5bc2a4f9c9abb3c",
    "6fd4ec8057510c6aa9e63aa6ffedc2bbeced652eaf57212a31eeeb8df8d9ee1d",
    "7e3c16ad976ed66ec39e866b1c05ba1ad9c358eefc56572c387810d1fc4a0785",
    "648d90f62beee599f3603f0377fa0fd8bef32ae9c9c0b57d69440916246c59bd",
    "4200c5abb1e18bf9287c55743429fc0bfc17279164cb83dedfa71f5839adf16e",
    "048acfb4f84d037148c950fec3c66ca117d669d2c446da1973d018e15a74b83f",
    "727aee6203c1a75c6f987f1051febc28210f0cdd476aa35b0dc2f8aceb1749c2",
    "70fb89095cfe525cb4f283a4850b98e38dbdba3903b4417ca4c6a74fa117853f",
    "8771d2506bed1b14ed6a8280dbfd6b8bdf798be82ae44053898000b2d66cfcf9",
    "b53b3914921b25b22a18430f8601b528a6e7a4cfe7a14a28ebcb75a173768831",
    "cbcfa03fa34dfa10a0400593a7e830f0f3d03ffd8e84e3237d27a754df2f64ca",
    "a31de571fb915b1bb17ee91d8c733a12e84ecfd9232552c2b261ed6196ca6bf8",
    "b71e72cef7c5458e0d6b50753b36bd6774045dac8e5bc420072f3505a71bfdab",
];

pub const R618FS_CODE_FNV64: [u64; 14] = [
    0x224F_09ED_A560_07FB,
    0x2FC0_94CB_2376_A3CA,
    0xC01F_790B_4411_0F49,
    0xB9B2_CF7C_233D_AEBF,
    0x7DA3_A29E_AE35_0434,
    0xC214_BF8E_0629_45E4,
    0x96D2_AB25_0CA1_16DE,
    0xD75B_C032_AA59_D2D2,
    0xE9A5_653B_6DE9_594F,
    0xC1D8_1349_34AD_5FF8,
    0x97A7_E4F2_65F7_7416,
    0x3973_86A0_4F32_0771,
    0x40CA_FAA5_E42B_46D6,
    0xAE9E_2D69_E916_4F32,
];

/// Dumped body per EA (7/7 identical).
pub const R618FS_CODE: [&[u8]; 14] = [
    &[
        0x53, 0x51, 0x52, 0x8B, 0x0D, 0x10, 0x95, 0x9E, 0x00, 0xBA, 0x20, 0x3C, 0x55, 0x00, 0x83,
        0xC1, 0x38, 0x89, 0xC3, 0x89, 0xC8, 0xE8, 0x46, 0x9F, 0x01, 0x00, 0x89, 0xC1, 0x85, 0xC0,
        0x75, 0x04, 0x5A, 0x59, 0x5B, 0xC3, 0xA1, 0x10, 0x95, 0x9E, 0x00, 0x89, 0xCA, 0x83, 0xC0,
        0x1C, 0xE8, 0xBD, 0x9A, 0x01, 0x00, 0x83, 0x79, 0x20, 0x00, 0x74, 0x09, 0xB8, 0x01, 0x00,
        0x00, 0x00, 0x5A, 0x59, 0x5B, 0xC3, 0xB8, 0xFF, 0xFF, 0xFF, 0xFF, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x83, 0x3D, 0x64, 0xAB, 0x5C, 0x00, 0x00, 0x75, 0x1F, 0x68, 0x64, 0xAB, 0x5C, 0x00, 0x68,
        0xB8, 0x97, 0x5C, 0x00, 0xE8, 0xCB, 0xFD, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x0C, 0xC7, 0x05,
        0x64, 0xAB, 0x5C, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xEB, 0x20, 0x83, 0x3D, 0x64, 0xAB, 0x5C,
        0x00, 0xFF, 0xB8, 0x49, 0x00, 0x00, 0x80, 0x74, 0x12, 0xFF, 0x74, 0x24, 0x0C, 0xFF, 0x74,
        0x24, 0x0C, 0xFF, 0x74, 0x24, 0x0C, 0xFF, 0x15, 0x64, 0xAB, 0x5C, 0x00, 0xC2, 0x0C, 0x00,
    ],
    &[
        0x83, 0x3D, 0xB4, 0xAB, 0x5C, 0x00, 0x00, 0x75, 0x1F, 0x68, 0xB4, 0xAB, 0x5C, 0x00, 0x68,
        0x30, 0x99, 0x5C, 0x00, 0xE8, 0xD2, 0xF7, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x0C, 0xC7, 0x05,
        0xB4, 0xAB, 0x5C, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xEB, 0x20, 0x83, 0x3D, 0xB4, 0xAB, 0x5C,
        0x00, 0xFF, 0xB8, 0x49, 0x00, 0x00, 0x80, 0x74, 0x12, 0xFF, 0x74, 0x24, 0x0C, 0xFF, 0x74,
        0x24, 0x0C, 0xFF, 0x74, 0x24, 0x0C, 0xFF, 0x15, 0xB4, 0xAB, 0x5C, 0x00, 0xC2, 0x0C, 0x00,
    ],
    &[
        0x83, 0x3D, 0x5C, 0xAC, 0x5C, 0x00, 0x00, 0x75, 0x1F, 0x68, 0x5C, 0xAC, 0x5C, 0x00, 0x68,
        0x6C, 0x9C, 0x5C, 0x00, 0xE8, 0xC3, 0xEA, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x0C, 0xC7, 0x05,
        0x5C, 0xAC, 0x5C, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xEB, 0x20, 0x83, 0x3D, 0x5C, 0xAC, 0x5C,
        0x00, 0xFF, 0xB8, 0x49, 0x00, 0x00, 0x80, 0x74, 0x12, 0xFF, 0x74, 0x24, 0x0C, 0xFF, 0x74,
        0x24, 0x0C, 0xFF, 0x74, 0x24, 0x0C, 0xFF, 0x15, 0x5C, 0xAC, 0x5C, 0x00, 0xC2, 0x0C, 0x00,
    ],
    &[
        0x83, 0x3D, 0xA8, 0xAD, 0x5C, 0x00, 0x00, 0x75, 0x1F, 0x68, 0xA8, 0xAD, 0x5C, 0x00, 0x68,
        0x9C, 0xA2, 0x5C, 0x00, 0xE8, 0x9E, 0xD1, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x0C, 0xC7, 0x05,
        0xA8, 0xAD, 0x5C, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xEB, 0x20, 0x83, 0x3D, 0xA8, 0xAD, 0x5C,
        0x00, 0xFF, 0xB8, 0x49, 0x00, 0x00, 0x80, 0x74, 0x12, 0xFF, 0x74, 0x24, 0x0C, 0xFF, 0x74,
        0x24, 0x0C, 0xFF, 0x74, 0x24, 0x0C, 0xFF, 0x15, 0xA8, 0xAD, 0x5C, 0x00, 0xC2, 0x0C, 0x00,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x74, 0x39,
        0x8B, 0x45, 0xFC, 0x83, 0x78, 0x04, 0x00, 0x74, 0x28, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x04,
        0xE8, 0xCD, 0xFD, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0xC7, 0x40, 0x04, 0x00, 0x00, 0x00, 0x00,
        0x8B, 0x45, 0xFC, 0xC7, 0x00, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xC7, 0x40, 0x08,
        0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xE8, 0xF8, 0x3D, 0x11, 0x00, 0x89, 0xEC, 0x5D,
        0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x0F, 0xBF, 0x45, 0xFC, 0x85,
        0xC0, 0x7D, 0x07, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0x0F, 0xBF, 0x55, 0xFC, 0x89,
        0xD0, 0xC1, 0xE0, 0x04, 0x01, 0xD0, 0x83, 0x3C, 0xC5, 0xD0, 0x84, 0x68, 0x00, 0x00, 0x75,
        0x07, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0x0F, 0xBF, 0x55, 0xFC, 0x89, 0xD0, 0xC1,
        0xE0, 0x04, 0x01, 0xD0, 0x8B, 0x04, 0xC5, 0xCC, 0x84, 0x68, 0x00, 0x89, 0xEC, 0x5D, 0x5A,
        0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x31, 0xD2, 0x89,
        0x55, 0xF8, 0xEB, 0x06, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x8B, 0x45, 0xF0, 0xE8, 0x9F,
        0xF8, 0xFF, 0xFF, 0x3B, 0x45, 0xF8, 0x7E, 0x1D, 0x8B, 0x55, 0xF8, 0x8B, 0x45, 0xF0, 0xE8,
        0xCF, 0x00, 0x00, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x3B, 0x45, 0xF4, 0x75, 0xD7,
        0x8B, 0x45, 0xF8, 0x89, 0xEC, 0x5D, 0xC3, 0xB8, 0xFF, 0xFF, 0xFF, 0xFF, 0x89, 0xEC, 0x5D,
        0xC3,
    ],
    &[
        0x53, 0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x8B,
        0x45, 0xF4, 0x8B, 0x80, 0x9C, 0x00, 0x00, 0x00, 0xC1, 0xF8, 0x10, 0x50, 0x8B, 0x45, 0xF4,
        0x8B, 0x80, 0xA2, 0x00, 0x00, 0x00, 0xC1, 0xF8, 0x10, 0xC1, 0xE0, 0x03, 0x03, 0x45, 0xF4,
        0x8B, 0x48, 0x68, 0x51, 0x8B, 0x58, 0x64, 0x53, 0xE8, 0x66, 0xFF, 0xFF, 0xFF, 0x8B, 0x45,
        0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x59, 0x5B,
        0xC3,
    ],
    &[
        0x80, 0x3E, 0x00, 0x74, 0x46, 0xBF, 0xEC, 0x87, 0x82, 0x00, 0x89, 0xFA, 0x31, 0xC0, 0xB9,
        0x34, 0x00, 0x00, 0x00, 0x49, 0x74, 0x18, 0xAC, 0x3C, 0x2F, 0x75, 0x02, 0xB0, 0x5C, 0x3C,
        0x40, 0x75, 0x02, 0x30, 0xC0, 0xAA, 0x3C, 0x5C, 0x75, 0x02, 0x89, 0xFA, 0x84, 0xC0, 0x75,
        0xE5, 0x4F, 0x80, 0x7E, 0xFF, 0x40, 0x75, 0x16, 0x80, 0x3E, 0x30, 0x72, 0x11, 0x80, 0x3E,
        0x39, 0x77, 0x0C, 0x89, 0xF0, 0xE8, 0x4A, 0x5E, 0x04, 0x00, 0xA3, 0xA0, 0x87, 0x82, 0x00,
        0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x31, 0xD2, 0x89,
        0x55, 0xFC, 0x83, 0x3D, 0x90, 0x36, 0x85, 0x00, 0x00, 0x74, 0x2B, 0x8B, 0x45, 0xF8, 0x8B,
        0x58, 0x44, 0x53, 0xFF, 0x15, 0xEC, 0x5F, 0x82, 0x00, 0x83, 0xC4, 0x04, 0x89, 0x45, 0xFC,
        0x83, 0x7D, 0xFC, 0x00, 0x8B, 0x45, 0xF8, 0x83, 0x78, 0x54, 0x00, 0x74, 0x0B, 0x8B, 0x45,
        0xFC, 0x31, 0xD2, 0x8B, 0x4D, 0xF8, 0xFF, 0x51, 0x54, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B,
        0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8,
        0x89, 0x5D, 0xFC, 0x66, 0x83, 0x3D, 0xD4, 0x64, 0x82, 0x00, 0x00, 0x75, 0x29, 0x8B, 0x75,
        0xF8, 0xB9, 0x14, 0x00, 0x00, 0x00, 0xBF, 0xF8, 0x3A, 0x85, 0x00, 0xBB, 0x01, 0x00, 0x00,
        0x00, 0x57, 0x89, 0xC8, 0xC1, 0xE9, 0x02, 0xF2, 0xA5, 0x8A, 0xC8, 0x80, 0xE1, 0x03, 0xF2,
        0xA4, 0x5F, 0x66, 0x89, 0x1D, 0xD4, 0x64, 0x82, 0x00, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x59,
        0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x6A, 0x02, 0xFF, 0x15, 0xDC, 0x7F, 0x9E,
        0x00, 0xE8, 0x3B, 0xFF, 0xFF, 0xFF, 0xFF, 0x15, 0xF0, 0x7F, 0x9E, 0x00, 0xFF, 0x15, 0xE0,
        0x7F, 0x9E, 0x00, 0xE8, 0x2A, 0xFF, 0xFF, 0xFF, 0xFF, 0x15, 0xF0, 0x7F, 0x9E, 0x00, 0xFF,
        0x15, 0xE0, 0x7F, 0x9E, 0x00, 0xA1, 0x60, 0x3D, 0x7C, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x55,
        0xFC, 0x52, 0x6A, 0x2E, 0xFF, 0x15, 0x0C, 0x80, 0x9E, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x59,
        0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x04, 0x00, 0x00, 0x00, 0xA1,
        0xBC, 0x38, 0x5C, 0x00, 0x83, 0x38, 0x00, 0x74, 0x20, 0x83, 0x05, 0xBC, 0x38, 0x5C, 0x00,
        0x0C, 0xB8, 0x0B, 0x69, 0x9E, 0x00, 0x3B, 0x05, 0xBC, 0x38, 0x5C, 0x00, 0x73, 0x0A, 0xC7,
        0x05, 0xBC, 0x38, 0x5C, 0x00, 0x8C, 0x19, 0x8C, 0x00, 0xEB, 0xD6, 0xA1, 0xBC, 0x38, 0x5C,
        0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B,
        0xC3,
    ],
];

/// Direct `call rel32` sites: (offset from entry, target).
pub const R618FS_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[(0x15, 0x0056_E3A0), (0x2E, 0x0056_DF30)],
    &[(0x13, 0x0058_9CF8)],
    &[(0x13, 0x0058_9CF8)],
    &[(0x13, 0x0058_9CF8)],
    &[(0x13, 0x0058_9CF8)],
    &[(0x1E, 0x0043_1AE0), (0x43, 0x0054_5B30)],
    &[],
    &[(0x1C, 0x0048_7C50), (0x2C, 0x0048_8490)],
    &[(0x35, 0x004B_CCF0)],
    &[(0x41, 0x0054_AA20)],
    &[],
    &[],
    &[(0x10, 0x0053_44E0), (0x21, 0x0053_44E0)],
    &[],
];

pub fn r618fs_fnv64(data: &[u8]) -> u64 {
    let mut h = 0xCBF2_9CE4_8422_2325u64;
    for &b in data {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

/// Decode the `call rel32` target at `off` in a dumped body.
pub fn r618fs_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let end = off.checked_add(5)?;
    if code.get(off..end)?.first() != Some(&0xE8) {
        return None;
    }
    let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
    Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
}

// ===========================================================================
// 0x00554440 -- 75 B: free-node lookup + intrusive list insert, result by flag.
// ===========================================================================

pub const R618FS_554440_GLOBAL_PAIRFINAL: u32 = 0x052E_E0B0; // dword_9E9510, pairfinal
pub const R618FS_554440_FREE_LIST_OFF: u32 = 0x38;
pub const R618FS_554440_INSERT_LIST_OFF: u32 = 0x1C;
pub const R618FS_554440_CALLBACK: u32 = 0x0055_3C20;
pub const R618FS_554440_NODE_FLAG_OFF: u32 = 0x20;
/// `[dword_9E9510 + 0x38]` and `[dword_9E9510 + 0x1C]` in all seven dumps.
pub const R618FS_554440_FREE_LIST_7OF7: u32 = 0;
pub const R618FS_554440_INSERT_LIST_7OF7: u32 = 0x28;

/// `sub_554440` @ 0x00554440 (`eax` unused; `ecx`/`edx` are caller-scratch).
///
/// `node = 56E3A0([9E9510]+0x38, 0x553C20)`; if node==0 return 0.
/// `56DF30([9E9510]+0x1C, node)`; return 1 when `[node+0x20] != 0`, else -1.
pub fn r618fs_554440(
    global: u32,
    mut find_node: impl FnMut(u32, u32) -> u32,
    mut insert_node: impl FnMut(u32, u32),
    mut node_flag: impl FnMut(u32) -> u32,
) -> i32 {
    let node = find_node(
        global.wrapping_add(R618FS_554440_FREE_LIST_OFF),
        R618FS_554440_CALLBACK,
    );
    if node == 0 {
        return 0;
    }
    insert_node(global.wrapping_add(R618FS_554440_INSERT_LIST_OFF), node);
    if node_flag(node) != 0 {
        1
    } else {
        -1
    }
}

// ===========================================================================
// TAPI line thunks: 0x00589F15, 0x0058A50E, 0x0058B21D, 0x0058CB42 (75 B).
// ===========================================================================

pub const R618FS_TAPI_MODULE_HANDLE: u32 = 0x005C_AB44; // 0 in 7/7 dumps
pub const R618FS_TAPI_MODULE_HANDLE_7OF7: u32 = 0;
pub const R618FS_TAPI_DLL_VA: u32 = 0x005C_9740;
pub const R618FS_TAPI_DLL: &[u8] = b"TAPI32.DLL";
pub const R618FS_LINE_ERROR: u32 = 0x8000_0049; // 0x80000049

pub const R618FS_589F15_SLOT: u32 = 0x005C_AB64;
pub const R618FS_589F15_NAME_VA: u32 = 0x005C_97B8;
pub const R618FS_589F15_NAME: &[u8] = b"lineAnswer";
pub const R618FS_58A50E_SLOT: u32 = 0x005C_ABB4;
pub const R618FS_58A50E_NAME_VA: u32 = 0x005C_9930;
pub const R618FS_58A50E_NAME: &[u8] = b"lineDrop";
pub const R618FS_58B21D_SLOT: u32 = 0x005C_AC5C;
pub const R618FS_58B21D_NAME_VA: u32 = 0x005C_9C6C;
pub const R618FS_58B21D_NAME: &[u8] = b"lineGetDevConfig";
pub const R618FS_58CB42_SLOT: u32 = 0x005C_ADA8;
pub const R618FS_58CB42_NAME_VA: u32 = 0x005C_A29C;
pub const R618FS_58CB42_NAME: &[u8] = b"lineSetStatusMessages";
/// All four cached function-pointer slots read 0 in all seven dumps.
pub const R618FS_LINE_SLOT_7OF7: u32 = 0;

/// Shared body of the four 75-byte TAPI thunks.
///
/// If `*slot == 0`, `resolve(slot)` calls `589CF8(name_va, slot)` (a
/// LoadLibraryA/GetProcAddress wrapper returning 0 on success).  A non-zero
/// resolve result is stored back as -1 and returned.  If the slot is -1 return
/// `0x80000049`; otherwise call the cached function pointer with three args.
pub fn r618fs_line_wrapper(
    slot: &mut u32,
    args: [u32; 3],
    mut resolve: impl FnMut(&mut u32) -> u32,
    mut invoke: impl FnMut(u32, [u32; 3]) -> u32,
) -> u32 {
    if *slot == 0 {
        let result = resolve(slot);
        if result != 0 {
            *slot = u32::MAX;
            return result;
        }
    }
    if *slot == u32::MAX {
        return R618FS_LINE_ERROR;
    }
    invoke(*slot, args)
}

// ===========================================================================
// 0x00431CF0 -- 76 B: release an optional sub-object, clear 3 fields, tail call.
// ===========================================================================

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R618fs431cf0 {
    pub f0: u32, // +0x00
    pub f4: u32, // +0x04
    pub f8: u32, // +0x08
}

/// `sub_431CF0` @ 0x00431CF0 (`eax = p`).
///
/// Null `p` returns 0.  If `p+4 != 0`: call 431AE0(p+4), then zero p+4, p+0,
/// p+8.  Finally return 545B30(p) in all non-null cases.
pub fn r618fs_431cf0(
    p: Option<&mut R618fs431cf0>,
    mut release_431ae0: impl FnMut(u32),
    mut after_545b30: impl FnMut(&mut R618fs431cf0) -> i32,
) -> i32 {
    let Some(p) = p else {
        return 0;
    };
    if p.f4 != 0 {
        release_431ae0(p.f4);
        p.f4 = 0;
        p.f0 = 0;
        p.f8 = 0;
    }
    after_545b30(p)
}

// ===========================================================================
// 0x0046F1F0 -- 76 B: int16-indexed lookup in a 136-byte-stride table.
// ===========================================================================

pub const R618FS_46F1F0_TABLE: u32 = 0x0068_84CC;
pub const R618FS_46F1F0_STRIDE: u32 = 136; // 17 * 8
pub const R618FS_46F1F0_GATE_OFF: u32 = 4;
pub const R618FS_46F1F0_PAIRFINAL_MAPPED_ROWS: usize = 21;

/// Rows read from the gstatecheck dump: (index, row VA, value at +0, gate at +4).
pub const R618FS_46F1F0_GSTATE_ROWS: [(i16, u32, u32, u32); 4] = [
    (65, 0x0068_A754, 0x0296_3458, 0x0296_2A60),
    (131, 0x0068_CA64, 0x0071_689A, 0x0000_00E1),
    (54, 0x0068_A17C, 0xFFFF_FFFF, 0xFFFF_FFFF),
    (133, 0x0068_CB74, 0x0000_0000, 0x0044_2690),
];

/// `sub_46F1F0` @ 0x0046F1F0 (`ax = index`).
///
/// Negative index returns 0.  `base = 0x6884CC + 136*index`; if `[base+4] == 0`
/// return 0, else return `[base]`.  No upper-bound check exists in the body.
pub fn r618fs_46f1f0(index: i16, mut read_u32: impl FnMut(u32) -> u32) -> u32 {
    if index < 0 {
        return 0;
    }
    let base = R618FS_46F1F0_TABLE.wrapping_add((index as u32).wrapping_mul(R618FS_46F1F0_STRIDE));
    if read_u32(base + R618FS_46F1F0_GATE_OFF) == 0 {
        0
    } else {
        read_u32(base)
    }
}

// ===========================================================================
// 0x00488390 -- 76 B: linear search over 487C50 count / 488490 item accessors.
// ===========================================================================

/// `sub_488390` @ 0x00488390 (`eax = a1`, `edx = a2`).
///
/// `i = 0`; while `487C50(a1) > i`: if `488490(a1, i) == a2` return i; ++i.
/// Return -1 when exhausted.  The count accessor is re-evaluated each iteration.
pub fn r618fs_488390(
    a1: u32,
    a2: u32,
    mut count_487c50: impl FnMut(u32) -> i32,
    mut item_488490: impl FnMut(u32, i32) -> u32,
) -> i32 {
    let mut i = 0i32;
    loop {
        if count_487c50(a1) <= i {
            return -1;
        }
        if item_488490(a1, i) == a2 {
            return i;
        }
        i += 1;
    }
}

// ===========================================================================
// 0x004BCD50 -- 76 B: unpack two 16.16 fields, call 4BCCF0, return a2.
// ===========================================================================

/// `sub_4BCD50` @ 0x004BCD50 (`eax = a1`, `edx = a2`).
///
/// `v4 = (i32 at a1+0x9c) >> 16`;
/// `v2 = a1 + 8 * ((i32 at a1+0xa2) >> 16)` (the +0xa2 dword is unaligned);
/// `4BCCF0(u32 at v2+0x64, u32 at v2+0x68, v4)`; return the original a2.
pub fn r618fs_4bcd50(
    a1: u32,
    a2: u32,
    mut read_u32: impl FnMut(u32) -> u32,
    mut draw_4bccf0: impl FnMut(u32, u32, i32),
) -> u32 {
    let v4 = (read_u32(a1.wrapping_add(0x9C)) as i32) >> 16;
    let index = (read_u32(a1.wrapping_add(0xA2)) as i32) >> 16;
    let v2 = a1.wrapping_add((index as u32).wrapping_mul(8));
    let arg2 = read_u32(v2.wrapping_add(0x68));
    let arg1 = read_u32(v2.wrapping_add(0x64));
    draw_4bccf0(arg1, arg2, v4);
    a2
}

// ===========================================================================
// 0x00504B90 -- 76 B: path normalisation into 0x8287EC and "@digits" atoi.
// ===========================================================================

pub const R618FS_504B90_DST: u32 = 0x0082_87EC;
pub const R618FS_504B90_ATOI_GLOBAL: u32 = 0x0082_87A0;
pub const R618FS_504B90_ATOI: u32 = 0x0054_AA20;
/// Loop budget 52 with a decrement-before-test: at most 51 bytes are written.
pub const R618FS_504B90_MAX_WRITES: usize = 51;
/// Dump state before any call: 0x8287EC holds "vulkan\0", 0x8287A0 == 0.
pub const R618FS_504B90_DST_BASELINE: &[u8] = b"vulkan";
pub const R618FS_504B90_GLOBAL_BASELINE: u32 = 0;

/// `sub_504B90` @ 0x00504B90 (`esi = src`, NUL-terminated).
///
/// Empty source returns untouched.  Otherwise copy up to 51 bytes to `dst`,
/// mapping '/' -> '\\' and '@' -> NUL; stop after writing NUL or when the
/// 52->0 counter expires.  If the last source byte consumed was '@' and the
/// next source byte is an ASCII digit, store `atoi(src_at_digit)` in 0x8287A0.
/// Returns the source index passed to `atoi` when it ran.
pub fn r618fs_504b90(
    src: &[u8],
    dst: &mut [u8; R618FS_504B90_MAX_WRITES],
    g_8287a0: &mut u32,
    mut atoi_54aa20: impl FnMut(&[u8]) -> u32,
) -> Option<usize> {
    if src.first().copied().unwrap_or(0) == 0 {
        return None;
    }
    let mut si = 0usize;
    let mut di = 0usize;
    let mut ecx = 52u32;
    loop {
        ecx -= 1;
        if ecx == 0 {
            break;
        }
        let mut al = src.get(si).copied().unwrap_or(0);
        si += 1;
        if al == b'/' {
            al = b'\\';
        }
        if al == b'@' {
            al = 0;
        }
        dst[di] = al;
        di += 1;
        if al == 0 {
            break;
        }
    }
    let last = src.get(si.wrapping_sub(1)).copied().unwrap_or(0);
    let next = src.get(si).copied().unwrap_or(0);
    if last == b'@' && next.is_ascii_digit() {
        *g_8287a0 = atoi_54aa20(&src[si..]);
        Some(si)
    } else {
        None
    }
}

// ===========================================================================
// 0x00518430 -- 76 B: optional 825FEC hook and optional +0x54 callback.
// ===========================================================================

pub const R618FS_518430_GATE: u32 = 0x0085_3690; // 0 in 7/7 dumps
pub const R618FS_518430_GATE_7OF7: u32 = 0;
pub const R618FS_518430_IAT: u32 = 0x0082_5FEC; // 0 in 7/7 dumps
pub const R618FS_518430_IAT_7OF7: u32 = 0;
pub const R618FS_518430_F44: u32 = 0x44;
pub const R618FS_518430_F54: u32 = 0x54;

/// `sub_518430` @ 0x00518430 (`eax = p`).
///
/// If gate 0x853690 == 0 return p untouched.  Else `result = [0x825FEC]([p+0x44])`;
/// if `[p+0x54] != 0` return `[p+0x54](p, 0)` with `eax = result`, else result.
pub fn r618fs_518430(
    p: u32,
    f44: u32,
    f54: u32,
    g_853690: u32,
    mut call_825fec: impl FnMut(u32) -> u32,
    mut call_slot54: impl FnMut(u32, u32, u32) -> u32,
) -> u32 {
    if g_853690 == 0 {
        return p;
    }
    let result = call_825fec(f44);
    if f54 == 0 {
        return result;
    }
    call_slot54(p, 0, result)
}

// ===========================================================================
// 0x0051B460 -- 76 B: one-shot 20-byte copy gated by word_8264D4.
// ===========================================================================

pub const R618FS_51B460_FLAG: u32 = 0x0082_64D4; // 0 in 7/7 dumps
pub const R618FS_51B460_DST: u32 = 0x0085_3AF8;
pub const R618FS_51B460_COPY_LEN: usize = 0x14;
pub const R618FS_51B460_FLAG_7OF7: u16 = 0;
pub const R618FS_51B460_DST_7OF7: [u8; R618FS_51B460_COPY_LEN] = [0u8; 0x14];

/// `sub_51B460` @ 0x0051B460 (`eax = a1` unused, `edx = src`).
///
/// If `word_8264D4 == 0`: copy 20 bytes from src to 0x853AF8, set word to 1.
pub fn r618fs_51b460(
    flag: &mut u16,
    dst: &mut [u8; R618FS_51B460_COPY_LEN],
    src: &[u8; R618FS_51B460_COPY_LEN],
) -> bool {
    if *flag == 0 {
        dst.copy_from_slice(src);
        *flag = 1;
        true
    } else {
        false
    }
}

// ===========================================================================
// 0x00534590 -- 76 B: Thrash window/flush/pageflip/setstate call sequence.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R618fs534590Call {
    ThrashWindow(u32),
    Sub5344E0,
    ThrashFlushWindow,
    ThrashPageFlip,
    ThrashSetState(u32, u32),
}

pub const R618FS_534590_WINDOW_ARG: u32 = 2;
pub const R618FS_534590_SETSTATE_ID: u32 = 0x2E; // 46
/// dword_7C3D60 in all seven dumps (0.9828767f32 bit pattern).
pub const R618FS_534590_7C3D60_7OF7: u32 = 0x3F7B_9DCF;
pub const R618FS_534590_7C3D60_BITS: u32 = 0x3F7B_9DCF;

/// `sub_534590` @ 0x00534590.
///
/// window(2); 5344E0; flushwindow; pageflip; 5344E0; flushwindow; pageflip;
/// return setstate(46, dword_7C3D60).  Only the final call's eax is returned.
pub fn r618fs_534590(
    mut call: impl FnMut(R618fs534590Call) -> u32,
    mut read_7c3d60: impl FnMut() -> u32,
) -> u32 {
    call(R618fs534590Call::ThrashWindow(R618FS_534590_WINDOW_ARG));
    call(R618fs534590Call::Sub5344E0);
    call(R618fs534590Call::ThrashFlushWindow);
    call(R618fs534590Call::ThrashPageFlip);
    call(R618fs534590Call::Sub5344E0);
    call(R618fs534590Call::ThrashFlushWindow);
    call(R618fs534590Call::ThrashPageFlip);
    let state = read_7c3d60();
    call(R618fs534590Call::ThrashSetState(
        R618FS_534590_SETSTATE_ID,
        state,
    ))
}

// ===========================================================================
// 0x0054505A -- 76 B: scan the 100000-slot 12-byte pool for a zero first dword.
// ===========================================================================

pub const R618FS_54505A_BASE: u32 = 0x008C_198C;
pub const R618FS_54505A_LAST_SCAN: u32 = 0x009E_690B;
pub const R618FS_54505A_STRIDE: u32 = 12;
pub const R618FS_54505A_SLOTS: u32 = 100_000;
pub const R618FS_54505A_PTR_7OF7: u32 = 0x008C_198C;

/// `sub_54505A` @ 0x0054505A.
///
/// Loop: p = *off_5C38BC; if `[p] == 0` return p; off = p + 12; if off > 0x9E690B
/// reset off to 0x8C198C.  A completely full pool would spin forever natively;
/// the model returns None after `budget` non-matching slots.
pub fn r618fs_54505a(
    ptr: &mut u32,
    mut first_dword: impl FnMut(u32) -> u32,
    budget: usize,
) -> Option<u32> {
    for _ in 0..budget {
        let p = *ptr;
        if first_dword(p) == 0 {
            return Some(p);
        }
        *ptr = p.wrapping_add(R618FS_54505A_STRIDE);
        if *ptr > R618FS_54505A_LAST_SCAN {
            *ptr = R618FS_54505A_BASE;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    #![allow(non_snake_case)]

    use super::*;

    #[test]
    fn r618fs_dump_code_table_matches_dump_shapes() {
        assert_eq!(R618FS_DUMPS.len(), 7);
        assert_eq!(R618FS_NAMES.len(), 14);
        assert_eq!(R618FS_EAS.len(), 14);
        assert_eq!(R618FS_SIZES.len(), 14);
        assert_eq!(R618FS_CODE.len(), 14);
        assert_eq!(R618FS_CODE_SHA256.len(), 14);
        assert_eq!(R618FS_CODE_FNV64.len(), 14);
        assert_eq!(R618FS_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R618FS_CODE[i].len(),
                R618FS_SIZES[i] as usize,
                "EA {:#x}",
                R618FS_EAS[i]
            );
            assert_eq!(
                r618fs_fnv64(R618FS_CODE[i]),
                R618FS_CODE_FNV64[i],
                "EA {:#x}",
                R618FS_EAS[i]
            );
            assert_eq!(R618FS_CODE_SHA256[i].len(), 64);
            for &(off, target) in R618FS_DIRECT_CALLS[i] {
                assert_eq!(
                    r618fs_call_target(R618FS_CODE[i], R618FS_EAS[i], off as usize),
                    Some(target),
                    "EA {:#x} call at +{}",
                    R618FS_EAS[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 14);
        assert_eq!(R618FS_EAS[0], 0x0055_4440);
        assert_eq!(R618FS_EAS[5], 0x0043_1CF0);
        assert_eq!(R618FS_EAS[13], 0x0054_505A);
        assert_eq!(R618FS_SIZES[0], 75);
        assert_eq!(R618FS_SIZES[13], 76);
        assert_eq!(R618FS_SIZES.iter().filter(|&&s| s == 75).count(), 5);
    }

    #[test]
    fn test_sub_554440() {
        assert_eq!(R618FS_554440_FREE_LIST_7OF7, 0);
        assert_eq!(R618FS_554440_INSERT_LIST_7OF7, 0x28);
        let g = R618FS_554440_GLOBAL_PAIRFINAL;
        let mut inserted: Vec<(u32, u32)> = Vec::new();
        let r = r618fs_554440(
            g,
            |list, cb| {
                assert_eq!(list, g + 0x38);
                assert_eq!(cb, R618FS_554440_CALLBACK);
                0
            },
            |list, node| inserted.push((list, node)),
            |_| panic!("node flag must not be read when no node was found"),
        );
        assert_eq!(r, 0);
        assert!(inserted.is_empty());

        for (flag, expected) in [(1u32, 1i32), (0, -1)] {
            let mut inserted: Vec<(u32, u32)> = Vec::new();
            let r = r618fs_554440(
                g,
                |_, _| 0x1234_5678,
                |list, node| inserted.push((list, node)),
                |node| {
                    assert_eq!(node, 0x1234_5678);
                    flag
                },
            );
            assert_eq!(r, expected);
            assert_eq!(inserted, vec![(g + 0x1c, 0x1234_5678)]);
        }
    }

    fn check_line_wrapper(slot: &mut u32, name: &[u8]) {
        assert_eq!(*slot, R618FS_LINE_SLOT_7OF7);
        assert!(name.iter().all(|&b| b != 0));
        let mut resolved = false;
        let mut got_args = None;
        let r = r618fs_line_wrapper(
            slot,
            [0x11, 0x22, 0x33],
            |s| {
                assert_eq!(*s, 0);
                resolved = true;
                *s = 0x7000_1234;
                0
            },
            |f, a| {
                assert_eq!(f, 0x7000_1234);
                got_args = Some(a);
                0xABCD
            },
        );
        assert!(resolved);
        assert_eq!(got_args, Some([0x11, 0x22, 0x33]));
        assert_eq!(r, 0xABCD);

        let r = r618fs_line_wrapper(
            slot,
            [1, 2, 3],
            |_| panic!("cached slot must not resolve again"),
            |f, a| {
                assert_eq!(f, 0x7000_1234);
                assert_eq!(a, [1, 2, 3]);
                7
            },
        );
        assert_eq!(r, 7);

        let mut failed = 0u32;
        let r = r618fs_line_wrapper(
            &mut failed,
            [0; 3],
            |s| {
                *s = 0;
                R618FS_LINE_ERROR
            },
            |_, _| panic!("resolve failure must not call the slot"),
        );
        assert_eq!(r, R618FS_LINE_ERROR);
        assert_eq!(failed, u32::MAX);

        let mut dead = u32::MAX;
        let r = r618fs_line_wrapper(
            &mut dead,
            [0; 3],
            |_| panic!("-1 slot must not resolve again"),
            |_, _| panic!("-1 slot must not be called"),
        );
        assert_eq!(r, R618FS_LINE_ERROR);
        assert_eq!(dead, u32::MAX);
    }

    #[test]
    fn test_sub_589F15() {
        assert_eq!(R618FS_589F15_NAME, b"lineAnswer");
        assert_eq!(R618FS_589F15_NAME_VA, 0x005C_97B8);
        assert_eq!(R618FS_TAPI_MODULE_HANDLE_7OF7, 0);
        assert_eq!(R618FS_TAPI_DLL, b"TAPI32.DLL");
        let mut slot = R618FS_LINE_SLOT_7OF7;
        check_line_wrapper(&mut slot, R618FS_589F15_NAME);
    }

    #[test]
    fn test_sub_58A50E() {
        assert_eq!(R618FS_58A50E_NAME, b"lineDrop");
        assert_eq!(R618FS_58A50E_NAME_VA, 0x005C_9930);
        let mut slot = R618FS_LINE_SLOT_7OF7;
        check_line_wrapper(&mut slot, R618FS_58A50E_NAME);
    }

    #[test]
    fn test_sub_58B21D() {
        assert_eq!(R618FS_58B21D_NAME, b"lineGetDevConfig");
        assert_eq!(R618FS_58B21D_NAME_VA, 0x005C_9C6C);
        let mut slot = R618FS_LINE_SLOT_7OF7;
        check_line_wrapper(&mut slot, R618FS_58B21D_NAME);
    }

    #[test]
    fn test_sub_58CB42() {
        assert_eq!(R618FS_58CB42_NAME, b"lineSetStatusMessages");
        assert_eq!(R618FS_58CB42_NAME_VA, 0x005C_A29C);
        let mut slot = R618FS_LINE_SLOT_7OF7;
        check_line_wrapper(&mut slot, R618FS_58CB42_NAME);
    }

    #[test]
    fn test_sub_431CF0() {
        assert_eq!(r618fs_431cf0(None, |_| panic!(), |_| panic!()), 0);

        let mut obj = R618fs431cf0 {
            f0: 0x11,
            f4: 0x22,
            f8: 0x33,
        };
        let mut released = None;
        let r = r618fs_431cf0(
            Some(&mut obj),
            |v| released = Some(v),
            |o| {
                assert_eq!((o.f0, o.f4, o.f8), (0, 0, 0));
                0x55
            },
        );
        assert_eq!(released, Some(0x22));
        assert_eq!(r, 0x55);
        assert_eq!(obj, R618fs431cf0::default());

        let mut obj = R618fs431cf0 {
            f0: 0x11,
            f4: 0,
            f8: 0x33,
        };
        let r = r618fs_431cf0(
            Some(&mut obj),
            |_| panic!("null sub-object must not be released"),
            |o| {
                assert_eq!((o.f0, o.f4, o.f8), (0x11, 0, 0x33));
                0
            },
        );
        assert_eq!(r, 0);
        assert_eq!(obj.f0, 0x11);
        assert_eq!(obj.f8, 0x33);
    }

    #[test]
    fn test_sub_46F1F0() {
        assert_eq!(r618fs_46f1f0(-1, |_| panic!()), 0);

        for idx in 0..R618FS_46F1F0_PAIRFINAL_MAPPED_ROWS {
            let addr = R618FS_46F1F0_TABLE + (idx as u32) * R618FS_46F1F0_STRIDE;
            let mut reads = 0;
            let r = r618fs_46f1f0(idx as i16, |va| {
                reads += 1;
                assert_eq!(va, addr + 4);
                0
            });
            assert_eq!(r, 0);
            assert_eq!(reads, 1);
        }

        for &(idx, addr, value, gate) in &R618FS_46F1F0_GSTATE_ROWS {
            let mut seen = Vec::new();
            let r = r618fs_46f1f0(idx, |va| {
                seen.push(va);
                if va == addr + 4 {
                    gate
                } else if va == addr {
                    value
                } else {
                    panic!("unexpected read {va:#x}");
                }
            });
            assert_eq!(r, value, "idx {idx}");
            assert_eq!(seen, vec![addr + 4, addr], "idx {idx}");
        }
    }

    #[test]
    fn test_sub_488390() {
        let a1 = 0x2000_0000u32;
        let a2 = 0xABCD_1234u32;
        let mut counts = 0;
        let mut items = Vec::new();
        let r = r618fs_488390(
            a1,
            a2,
            |x| {
                assert_eq!(x, a1);
                counts += 1;
                5
            },
            |x, i| {
                assert_eq!(x, a1);
                items.push(i);
                if i == 3 {
                    a2
                } else {
                    0
                }
            },
        );
        assert_eq!(r, 3);
        assert_eq!(counts, 4);
        assert_eq!(items, vec![0, 1, 2, 3]);

        let mut counts = 0;
        let mut items = Vec::new();
        let r = r618fs_488390(
            a1,
            a2,
            |_| {
                counts += 1;
                2
            },
            |_, i| {
                items.push(i);
                0
            },
        );
        assert_eq!(r, -1);
        assert_eq!(counts, 3);
        assert_eq!(items, vec![0, 1]);

        let mut counts = 0;
        let r = r618fs_488390(
            a1,
            a2,
            |_| {
                counts += 1;
                0
            },
            |_, _| panic!("empty list must not be indexed"),
        );
        assert_eq!(r, -1);
        assert_eq!(counts, 1);
    }

    #[test]
    fn test_sub_4BCD50() {
        let a1 = 0x1000_0000u32;
        let a2 = 0xDEAD_BEEFu32;
        let mut reads = Vec::new();
        let mut draw = None;
        let r = r618fs_4bcd50(
            a1,
            a2,
            |va| {
                reads.push(va);
                match va {
                    0x1000_009C => 0x8001_0000, // >> 16 = -32767
                    0x1000_00A2 => 0xFFFE_0000, // >> 16 = -2
                    0x1000_0058 => 0xCAFE_BABE,
                    0x1000_0054 => 0x1234_5678,
                    _ => panic!("unexpected read {va:#x}"),
                }
            },
            |x, y, z| draw = Some((x, y, z)),
        );
        assert_eq!(r, a2);
        assert_eq!(draw, Some((0x1234_5678, 0xCAFE_BABE, -32767)));
        assert_eq!(
            reads,
            vec![0x1000_009C, 0x1000_00A2, 0x1000_0058, 0x1000_0054]
        );
    }

    fn r618fs_test_atoi(s: &[u8]) -> u32 {
        let mut v = 0u32;
        for &b in s {
            if b.is_ascii_digit() {
                v = v * 10 + (b - b'0') as u32;
            } else {
                break;
            }
        }
        v
    }

    #[test]
    fn test_sub_504B90() {
        assert_eq!(R618FS_504B90_DST_BASELINE, b"vulkan");
        assert_eq!(R618FS_504B90_GLOBAL_BASELINE, 0);

        let mut dst = [0u8; R618FS_504B90_MAX_WRITES];
        dst[..6].copy_from_slice(b"vulkan");
        let mut g = R618FS_504B90_GLOBAL_BASELINE;
        let mut calls = 0;
        assert_eq!(
            r618fs_504b90(&[0], &mut dst, &mut g, |_| {
                calls += 1;
                0
            }),
            None
        );
        assert_eq!(calls, 0);
        assert_eq!(&dst[..6], b"vulkan");
        assert_eq!(g, 0);

        let src = b"C:/Program Files/nfs4@42\0";
        let mut dst = [0u8; R618FS_504B90_MAX_WRITES];
        let mut g = 0;
        let mut arg: Option<Vec<u8>> = None;
        let r = r618fs_504b90(src, &mut dst, &mut g, |s| {
            arg = Some(s.to_vec());
            r618fs_test_atoi(s)
        });
        assert_eq!(r, Some(22));
        assert_eq!(&dst[..22], b"C:\\Program Files\\nfs4\0");
        assert_eq!(arg.as_deref(), Some(&b"42\0"[..]));
        assert_eq!(g, 42);

        let mut dst = [0u8; R618FS_504B90_MAX_WRITES];
        let mut g = 0x1234;
        let r = r618fs_504b90(b"foo/bar\0", &mut dst, &mut g, |_| {
            panic!("no @digits suffix")
        });
        assert_eq!(r, None);
        assert_eq!(g, 0x1234);
        assert_eq!(&dst[..8], b"foo\\bar\0");

        let mut dst = [0u8; R618FS_504B90_MAX_WRITES];
        let mut g = 0x1234;
        let r = r618fs_504b90(b"abc@x\0", &mut dst, &mut g, |_| {
            panic!("@ followed by a non-digit")
        });
        assert_eq!(r, None);
        assert_eq!(g, 0x1234);
        assert_eq!(&dst[..4], b"abc\0");

        // '@' is the 51st written byte: the cap break still sees src[50]=='@'
        // and src[51]=='7', so atoi runs on the digit suffix.
        let mut src = [b'x'; 53];
        src[50] = b'@';
        src[51] = b'7';
        src[52] = 0;
        let mut dst = [0u8; R618FS_504B90_MAX_WRITES];
        let mut g = 0;
        let mut arg: Option<Vec<u8>> = None;
        let r = r618fs_504b90(&src, &mut dst, &mut g, |s| {
            arg = Some(s.to_vec());
            7
        });
        assert_eq!(r, Some(51));
        assert_eq!(&dst[..50], &[b'x'; 50]);
        assert_eq!(dst[50], 0);
        assert_eq!(arg.as_deref(), Some(&b"7\0"[..]));
        assert_eq!(g, 7);

        let mut src = [b'a'; 61];
        src[60] = 0;
        let mut dst = [0u8; R618FS_504B90_MAX_WRITES];
        let mut g = 0;
        let r = r618fs_504b90(&src, &mut dst, &mut g, |_| {
            panic!("truncated source has no @digits suffix")
        });
        assert_eq!(r, None);
        assert_eq!(g, 0);
        assert_eq!(dst, [b'a'; R618FS_504B90_MAX_WRITES]);
    }

    #[test]
    fn test_sub_518430() {
        assert_eq!(R618FS_518430_GATE_7OF7, 0);
        assert_eq!(R618FS_518430_IAT_7OF7, 0);
        let p = 0x2000_0000u32;
        let r = r618fs_518430(
            p,
            0x1111,
            0x2222,
            0,
            |_| panic!("gate 0 must skip 825FEC"),
            |_, _, _| panic!("gate 0 must skip the +0x54 callback"),
        );
        assert_eq!(r, p);

        let r = r618fs_518430(
            p,
            0x1111,
            0,
            1,
            |arg| {
                assert_eq!(arg, 0x1111);
                0xCAFE
            },
            |_, _, _| panic!("f54 == 0 must skip the callback"),
        );
        assert_eq!(r, 0xCAFE);

        let mut cb = None;
        let r = r618fs_518430(
            p,
            0x1111,
            0x2222,
            1,
            |arg| {
                assert_eq!(arg, 0x1111);
                0
            },
            |a, b, c| {
                cb = Some((a, b, c));
                0x77
            },
        );
        assert_eq!(r, 0x77);
        assert_eq!(cb, Some((p, 0, 0)));

        let r = r618fs_518430(
            p,
            0x1111,
            0x2222,
            1,
            |_| 0x1234,
            |a, b, c| {
                cb = Some((a, b, c));
                0x88
            },
        );
        assert_eq!(r, 0x88);
        assert_eq!(cb, Some((p, 0, 0x1234)));
    }

    #[test]
    fn test_sub_51B460() {
        assert_eq!(R618FS_51B460_FLAG_7OF7, 0);
        assert_eq!(R618FS_51B460_DST_7OF7, [0u8; 20]);
        assert_eq!(R618FS_51B460_COPY_LEN, 20);
        let mut flag = R618FS_51B460_FLAG_7OF7;
        let mut dst = R618FS_51B460_DST_7OF7;
        let mut src = [0u8; 20];
        for (i, b) in src.iter_mut().enumerate() {
            *b = (i as u8) + 1;
        }
        assert!(r618fs_51b460(&mut flag, &mut dst, &src));
        assert_eq!(flag, 1);
        assert_eq!(dst, src);

        let src2 = [0xAAu8; 20];
        assert!(!r618fs_51b460(&mut flag, &mut dst, &src2));
        assert_eq!(flag, 1);
        assert_eq!(dst, src);

        let mut flag2 = 2u16;
        assert!(!r618fs_51b460(&mut flag2, &mut dst, &src2));
        assert_eq!(flag2, 2);
        assert_eq!(dst, src);
    }

    #[test]
    fn test_sub_534590() {
        assert_eq!(R618FS_534590_7C3D60_7OF7, R618FS_534590_7C3D60_BITS);
        assert_eq!(R618FS_534590_SETSTATE_ID, 46);
        let mut calls = Vec::new();
        let mut reads = 0;
        let r = r618fs_534590(
            |c| {
                calls.push(c);
                0x100 + calls.len() as u32
            },
            || {
                reads += 1;
                R618FS_534590_7C3D60_7OF7
            },
        );
        assert_eq!(reads, 1);
        assert_eq!(r, 0x108);
        assert_eq!(
            calls,
            vec![
                R618fs534590Call::ThrashWindow(2),
                R618fs534590Call::Sub5344E0,
                R618fs534590Call::ThrashFlushWindow,
                R618fs534590Call::ThrashPageFlip,
                R618fs534590Call::Sub5344E0,
                R618fs534590Call::ThrashFlushWindow,
                R618fs534590Call::ThrashPageFlip,
                R618fs534590Call::ThrashSetState(0x2E, R618FS_534590_7C3D60_7OF7),
            ]
        );
    }

    #[test]
    fn test_sub_54505A() {
        assert_eq!(R618FS_54505A_BASE, 0x008C_198C);
        assert_eq!(R618FS_54505A_SLOTS, 100_000);
        assert_eq!(
            R618FS_54505A_BASE + R618FS_54505A_STRIDE * R618FS_54505A_SLOTS,
            0x009E_690C
        );
        assert_eq!(R618FS_54505A_LAST_SCAN, 0x009E_690B);
        assert_eq!(R618FS_54505A_PTR_7OF7, R618FS_54505A_BASE);

        let mut ptr = R618FS_54505A_PTR_7OF7;
        let mut reads = 0;
        let r = r618fs_54505a(
            &mut ptr,
            |va| {
                assert_eq!(va, R618FS_54505A_BASE);
                reads += 1;
                0
            },
            100_000,
        );
        assert_eq!(r, Some(R618FS_54505A_BASE));
        assert_eq!(reads, 1);
        assert_eq!(ptr, R618FS_54505A_BASE);

        let target = R618FS_54505A_BASE + 5 * R618FS_54505A_STRIDE;
        let mut ptr = R618FS_54505A_BASE;
        let r = r618fs_54505a(
            &mut ptr,
            |va| {
                if va == target {
                    0
                } else {
                    assert!(va < target);
                    1
                }
            },
            100_000,
        );
        assert_eq!(r, Some(target));
        assert_eq!(ptr, target);

        let last = R618FS_54505A_BASE + (R618FS_54505A_SLOTS - 1) * R618FS_54505A_STRIDE;
        assert_eq!(last, 0x009E_6900);
        let mut ptr = last;
        let mut checks = 0;
        let r = r618fs_54505a(
            &mut ptr,
            |va| {
                checks += 1;
                if va == last {
                    1
                } else {
                    assert_eq!(va, R618FS_54505A_BASE);
                    0
                }
            },
            100_000,
        );
        assert_eq!(r, Some(R618FS_54505A_BASE));
        assert_eq!(checks, 2);
        assert_eq!(ptr, R618FS_54505A_BASE);

        let mut ptr = R618FS_54505A_BASE;
        let r = r618fs_54505a(&mut ptr, |_| 1, R618FS_54505A_SLOTS as usize);
        assert_eq!(r, None);
        assert_eq!(ptr, R618FS_54505A_BASE);
    }
}
