//! Round 622 Batch GS -- dump-numeric alignment of 14 T1 functions (134-137 B).
//!
//! Evidence: every code byte and direct `call rel32` target below comes from the
//! seven sparse read-only dumps (`pairfinal`, `gstatecheck`, `gstatecheck2`,
//! `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! The dump globals/tables/strings quoted in the tests were read through the same kit.

#![allow(dead_code)]

pub const R622GS_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R622GS_NAMES: [&str; 14] = [
    "sub_41D8D0",
    "sub_556F40",
    "sub_415CD0",
    "sub_47E430",
    "sub_51BB50",
    "sub_41E4E0",
    "sub_4323F0",
    "sub_432560",
    "sub_488850",
    "sub_530120",
    "sub_566850",
    "sub_566C50",
    "sub_42EA40",
    "sub_44FEE0",
];

pub const R622GS_EAS: [u32; 14] = [
    0x0041D8D0, 0x00556F40, 0x00415CD0, 0x0047E430, 0x0051BB50, 0x0041E4E0, 0x004323F0, 0x00432560,
    0x00488850, 0x00530120, 0x00566850, 0x00566C50, 0x0042EA40, 0x0044FEE0,
];

pub const R622GS_SIZES: [u16; 14] = [
    134, 134, 135, 135, 135, 136, 136, 136, 136, 136, 136, 136, 137, 137,
];

pub const R622GS_CODE_SHA256: [&str; 14] = [
    "b2a083f756c9db1d3f9335590cb6cf5e0c4230a33e9c2e1320a02148fa880322",
    "e34d86f3bec8d3b6036b3315136a748820875679b2837aab0b6e958bb59662d4",
    "e1e336504b144a5dd2fee3a13225320d81b2c97f1e43ca8649836144b3b1be66",
    "5c9e96e786ea453f280ce45678349fe6077616856d9e8ee0aace6d3044cd8bb4",
    "e1282da7ed2a2bd056a19f187e4c7243b6a317ad671bc276f5dbfc9aceb313c0",
    "c0c6f9c5e221d95a470bcb8c179ee397c4db8a86f14df769660a09ab2b09d026",
    "11ef46c0d932bbe86365de23c0797513050ef7d566a2a0b33bb1dedc2c62b11f",
    "c6469b541fd0707388c137444f8240f0780406abf6f597facd9bd56f7affcc4c",
    "da842c196fcbb9373debf1bd4271e79d8f8da1ec3302f2d0efe92b15646f6509",
    "86a8cc61ad55c46822bc1f063f9e87120b3f8e181f4341809dbf9cd26201f1b0",
    "d42e525ab846bc1bf8cc25518406b9fccbe2c5b8992475eeef7a0e9f31ab0de5",
    "05323148576735f24078f1a00443f789a08f22c444ef88b9b663409382bfffd1",
    "80c50c798415e5848e6a28e6c7dc2a55944378d32549e358de823d0f8922a216",
    "65411821d89f61b76caae72c0adeee757754488998bd5eccdf1a4c93d003a48f",
];

pub const R622GS_CODE_FNV64: [u64; 14] = [
    0x55937150A6356650,
    0x9FB7D2F037579006,
    0x89732FC517E7DBF8,
    0xD70F58A49C6880BE,
    0x9D93D650F72984C1,
    0x8E4608367D5C56D1,
    0xCF1A49191C0E1E1A,
    0x8BE609DE5DC9ED0D,
    0x7E768359C8C8677C,
    0xAC30BF36F0DE5A72,
    0x3E5E7D9CDAB0E8B5,
    0x0078171100DC7D74,
    0x01616F6EBDD10833,
    0x4849F6BC6BDDCAAF,
];

pub const R622GS_CODE: [&[u8]; 14] = [
    &[
        0x53, 0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x8B,
        0x55, 0xF8, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1, 0xE0, 0x02, 0x01,
        0xD0, 0x8B, 0x15, 0xA4, 0xF1, 0x64, 0x00, 0xC1, 0xE0, 0x02, 0x8D, 0x1C, 0x02, 0x8B, 0x4D,
        0xF4, 0x8D, 0x04, 0x8D, 0x00, 0x00, 0x00, 0x00, 0x01, 0xC8, 0xC1, 0xE0, 0x02, 0x01, 0xC8,
        0xD9, 0x43, 0x18, 0xD8, 0x4C, 0x82, 0x18, 0x8B, 0x4D, 0xF8, 0x8D, 0x04, 0x8D, 0x00, 0x00,
        0x00, 0x00, 0x01, 0xC8, 0xC1, 0xE0, 0x02, 0x01, 0xC8, 0xC1, 0xE0, 0x02, 0x8D, 0x1C, 0x02,
        0x8B, 0x4D, 0xF4, 0x8D, 0x04, 0x8D, 0x00, 0x00, 0x00, 0x00, 0x01, 0xC8, 0xC1, 0xE0, 0x02,
        0x01, 0xC8, 0xD9, 0x43, 0x20, 0xD8, 0x4C, 0x82, 0x20, 0xDE, 0xC1, 0xD9, 0x5D, 0xF0, 0x8B,
        0x45, 0xF0, 0x89, 0x45, 0xFC, 0xD9, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x56, 0x57, 0x55, 0x83, 0xEC, 0x10, 0x89, 0x44, 0x24, 0x08, 0x89, 0x14, 0x24, 0x89, 0x5C,
        0x24, 0x04, 0x89, 0xCF, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x31, 0xD2, 0x8B, 0x0D, 0x84, 0x57,
        0x5C, 0x00, 0x89, 0x54, 0x24, 0x0C, 0x85, 0xC9, 0x7E, 0x43, 0x31, 0xF6, 0x85, 0xC0, 0x74,
        0x3D, 0x8B, 0x96, 0xFC, 0xC2, 0x9E, 0x00, 0x8B, 0x4A, 0x04, 0x85, 0xC9, 0x75, 0x37, 0x83,
        0xFF, 0x20, 0x77, 0x15, 0x8B, 0x86, 0x1C, 0xC3, 0x9E, 0x00, 0x83, 0xC0, 0x04, 0xBB, 0xFA,
        0x00, 0x00, 0x00, 0x8B, 0x50, 0xFC, 0xFF, 0x54, 0x24, 0x08, 0x8B, 0x5C, 0x24, 0x0C, 0x8B,
        0x2D, 0x84, 0x57, 0x5C, 0x00, 0x43, 0x83, 0xC6, 0x04, 0x89, 0x5C, 0x24, 0x0C, 0x39, 0xEB,
        0x7C, 0xBF, 0x83, 0xC4, 0x10, 0x5D, 0x5F, 0x5E, 0xC3, 0x8B, 0x5C, 0x24, 0x04, 0x8B, 0x44,
        0x24, 0x08, 0x89, 0xD5, 0x89, 0xF9, 0x8B, 0x14, 0x24, 0xFF, 0x55, 0x04, 0xEB, 0xCF,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0xA1, 0x24, 0xCE,
        0x5C, 0x00, 0x85, 0xC0, 0x76, 0x60, 0x83, 0xF8, 0x01, 0x74, 0x64, 0x83, 0x3D, 0x74, 0xEE,
        0x87, 0x00, 0x0E, 0x7D, 0x3F, 0x8B, 0x55, 0xF4, 0x8B, 0x45, 0xF8, 0xE8, 0x22, 0xD7, 0xFF,
        0xFF, 0x31, 0xC0, 0xE8, 0xDB, 0xD5, 0xFF, 0xFF, 0x85, 0xC0, 0x75, 0x0E, 0xBB, 0x0E, 0x00,
        0x00, 0x00, 0x31, 0xC9, 0x31, 0xD2, 0xE8, 0x39, 0xD8, 0xFF, 0xFF, 0x8B, 0x55, 0xF4, 0xB8,
        0x50, 0x00, 0x00, 0x00, 0xE8, 0xFC, 0xD6, 0xFF, 0xFF, 0x31, 0xDB, 0xBA, 0x02, 0x00, 0x00,
        0x00, 0x31, 0xC0, 0xE8, 0xFE, 0xD5, 0xFF, 0xFF, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xFC, 0x8B,
        0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3, 0xC7, 0x45, 0xF8,
        0x4F, 0x00, 0x00, 0x00, 0xEB, 0x9C, 0xC7, 0x45, 0xF8, 0x4E, 0x00, 0x00, 0x00, 0xEB, 0x93,
    ],
    &[
        0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0xB8, 0x48, 0x00, 0x00, 0x00, 0xE8, 0x0F, 0xEA,
        0x0C, 0x00, 0x85, 0xC0, 0x74, 0x44, 0x8B, 0x15, 0xCC, 0x3C, 0x7C, 0x00, 0x85, 0xD2, 0x7E,
        0x0B, 0x8D, 0x4A, 0xFF, 0x89, 0x0D, 0xCC, 0x3C, 0x7C, 0x00, 0xEB, 0x52, 0x8B, 0x15, 0xCC,
        0x3C, 0x7C, 0x00, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0x83, 0x3C, 0x85,
        0xDC, 0x38, 0x5B, 0x00, 0x00, 0x74, 0x0B, 0x8D, 0x72, 0x01, 0x89, 0x35, 0xCC, 0x3C, 0x7C,
        0x00, 0xEB, 0xDC, 0x8D, 0x7A, 0xFF, 0x89, 0x3D, 0xCC, 0x3C, 0x7C, 0x00, 0xEB, 0x23, 0xA1,
        0xCC, 0x3C, 0x7C, 0x00, 0x40, 0x89, 0xC2, 0xA3, 0xCC, 0x3C, 0x7C, 0x00, 0xC1, 0xE0, 0x02,
        0x29, 0xD0, 0x8B, 0x14, 0x85, 0xDC, 0x38, 0x5B, 0x00, 0x85, 0xD2, 0x75, 0x06, 0x89, 0x15,
        0xCC, 0x3C, 0x7C, 0x00, 0xA1, 0xCC, 0x3C, 0x7C, 0x00, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x55, 0x89, 0xE5, 0x83, 0x3D, 0x14, 0x3B, 0x85, 0x00, 0x00, 0x74, 0x0D, 0x31,
        0xC9, 0xE8, 0x1B, 0x2E, 0xFC, 0xFF, 0x89, 0x0D, 0x14, 0x3B, 0x85, 0x00, 0xE8, 0xF0, 0xAA,
        0xFA, 0xFF, 0xE8, 0x9B, 0x46, 0xFA, 0xFF, 0xE8, 0x26, 0x56, 0x00, 0x00, 0xE8, 0x61, 0x35,
        0xF3, 0xFF, 0xE8, 0x9C, 0xD0, 0xFE, 0xFF, 0xE8, 0x57, 0x69, 0x00, 0x00, 0xE8, 0x82, 0x48,
        0xF1, 0xFF, 0xE8, 0x9D, 0x51, 0xF4, 0xFF, 0xE8, 0xB8, 0x19, 0xF0, 0xFF, 0xE8, 0xF3, 0x91,
        0xFC, 0xFF, 0xE8, 0x2E, 0xAF, 0x00, 0x00, 0xA1, 0x94, 0x3B, 0x85, 0x00, 0xE8, 0x24, 0xD7,
        0xFF, 0xFF, 0x31, 0xDB, 0xA1, 0x90, 0x3B, 0x85, 0x00, 0x89, 0x1D, 0x94, 0x3B, 0x85, 0x00,
        0xE8, 0x12, 0xD7, 0xFF, 0xFF, 0x89, 0x1D, 0x90, 0x3B, 0x85, 0x00, 0xE8, 0x67, 0x5B, 0xFF,
        0xFF, 0xE8, 0x72, 0xFF, 0xFF, 0xFF, 0xE8, 0xFD, 0xD8, 0xF4, 0xFF, 0x5D, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x30, 0x89, 0x45, 0xF4, 0x89, 0x55,
        0xF8, 0x8B, 0x55, 0xF8, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1, 0xE0,
        0x02, 0x01, 0xD0, 0x8B, 0x1D, 0xA4, 0xF1, 0x64, 0x00, 0xC1, 0xE0, 0x02, 0x8D, 0x7D, 0xD0,
        0x8D, 0x34, 0x03, 0xA5, 0xA5, 0xA5, 0x8B, 0x55, 0xF8, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00,
        0x00, 0x01, 0xD0, 0xC1, 0xE0, 0x02, 0x01, 0xD0, 0x8D, 0x7D, 0xDC, 0x8D, 0x74, 0x83, 0x24,
        0xA5, 0xA5, 0xA5, 0x8B, 0x55, 0xF4, 0x8D, 0x4D, 0xE8, 0x8D, 0x5D, 0xD0, 0xB8, 0x01, 0x00,
        0x00, 0x00, 0xE8, 0x8F, 0x89, 0x12, 0x00, 0x8D, 0x55, 0xE8, 0x8D, 0x45, 0xDC, 0xE8, 0x74,
        0x8B, 0x12, 0x00, 0xD9, 0x5D, 0xFC, 0xD9, 0x45, 0xFC, 0x83, 0xEC, 0x04, 0xD9, 0x1C, 0x24,
        0x8B, 0x45, 0xF8, 0xE8, 0x80, 0xE7, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x59, 0x5B,
        0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0xB8, 0x94, 0xF1, 0x64, 0x00, 0x31, 0xD2, 0xE8,
        0x9D, 0xFF, 0xFF, 0xFF, 0x89, 0x55, 0xF8, 0xEB, 0x06, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8,
        0x8B, 0x45, 0xF8, 0x3B, 0x05, 0x9C, 0x5B, 0x65, 0x00, 0x7F, 0x5A, 0x8B, 0x55, 0xF8, 0x8D,
        0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0xC1, 0xE0, 0x03, 0x89, 0xC2, 0xC1, 0xE0,
        0x06, 0x29, 0xD0, 0xBA, 0xB4, 0x05, 0x5E, 0x00, 0x01, 0xC2, 0x89, 0x55, 0xFC, 0x8B, 0x45,
        0xFC, 0x05, 0x64, 0x05, 0x00, 0x00, 0xE8, 0x5A, 0xFF, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0x05,
        0x6C, 0x05, 0x00, 0x00, 0xE8, 0x4D, 0xFF, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0x05, 0x74, 0x05,
        0x00, 0x00, 0xE8, 0x40, 0xFF, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0x8B, 0x50, 0x74, 0x8B, 0x45,
        0xFC, 0x8B, 0x40, 0x58, 0xE8, 0xBF, 0xFD, 0xFF, 0xFF, 0xEB, 0x95, 0x89, 0xEC, 0x5D, 0x5A,
        0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0xB8, 0x94, 0xF1, 0x64, 0x00, 0x31, 0xD2, 0xE8,
        0x9D, 0xFF, 0xFF, 0xFF, 0x89, 0x55, 0xF8, 0xEB, 0x06, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8,
        0x8B, 0x45, 0xF8, 0x3B, 0x05, 0x9C, 0x5B, 0x65, 0x00, 0x7F, 0x5A, 0x8B, 0x55, 0xF8, 0x8D,
        0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0xC1, 0xE0, 0x03, 0x89, 0xC2, 0xC1, 0xE0,
        0x06, 0x29, 0xD0, 0xBA, 0xB4, 0x05, 0x5E, 0x00, 0x01, 0xC2, 0x89, 0x55, 0xFC, 0x8B, 0x45,
        0xFC, 0x05, 0x64, 0x05, 0x00, 0x00, 0xE8, 0x5A, 0xFF, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0x05,
        0x6C, 0x05, 0x00, 0x00, 0xE8, 0x4D, 0xFF, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0x05, 0x74, 0x05,
        0x00, 0x00, 0xE8, 0x40, 0xFF, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0x8B, 0x50, 0x74, 0x8B, 0x45,
        0xFC, 0x8B, 0x40, 0x58, 0xE8, 0x9F, 0xFE, 0xFF, 0xFF, 0xEB, 0x95, 0x89, 0xEC, 0x5D, 0x5A,
        0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0xBB, 0x10, 0x00, 0x00,
        0x00, 0xBA, 0x1C, 0x00, 0x00, 0x00, 0xB8, 0x44, 0x66, 0x59, 0x00, 0xE8, 0x21, 0xD1, 0x0B,
        0x00, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x75, 0x04, 0x31, 0xC0, 0xEB, 0x56, 0x8B,
        0x45, 0xF8, 0xBB, 0x1C, 0x00, 0x00, 0x00, 0x31, 0xD2, 0xE8, 0x85, 0xE3, 0x0B, 0x00, 0x8B,
        0x45, 0xF4, 0xE8, 0x4D, 0xFF, 0xFF, 0xFF, 0x8B, 0x45, 0xF4, 0x8B, 0x80, 0xD8, 0x00, 0x00,
        0x00, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x75, 0x0E, 0x8B, 0x45, 0xF8, 0x8B, 0x55,
        0xF4, 0x89, 0x82, 0xD8, 0x00, 0x00, 0x00, 0xEB, 0x1A, 0x8B, 0x45, 0xFC, 0x83, 0x38, 0x00,
        0x74, 0x0A, 0x8B, 0x45, 0xFC, 0x8B, 0x00, 0x89, 0x45, 0xFC, 0xEB, 0xEE, 0x8B, 0x45, 0xF8,
        0x8B, 0x55, 0xFC, 0x89, 0x02, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x5B,
        0xC3,
    ],
    &[
        0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x1C, 0x89, 0x45, 0xE4, 0x89, 0x55, 0xE8, 0x89, 0x5D,
        0xEC, 0x31, 0xD2, 0x89, 0x55, 0xF0, 0x89, 0x55, 0xF4, 0xEB, 0x06, 0x8B, 0x45, 0xF4, 0xFF,
        0x45, 0xF4, 0x8B, 0x45, 0xF4, 0x3B, 0x45, 0xE8, 0x7D, 0x4F, 0x31, 0xFF, 0x89, 0x7D, 0xF8,
        0xEB, 0x14, 0xC7, 0x45, 0xF0, 0x01, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8,
        0x8B, 0x45, 0xE4, 0x83, 0x45, 0xE4, 0x02, 0x8B, 0x45, 0xF8, 0x3B, 0x45, 0xEC, 0x7D, 0xCF,
        0x8B, 0x45, 0xE4, 0x66, 0x8B, 0x00, 0x30, 0xC0, 0x80, 0xE4, 0xF0, 0x25, 0xFF, 0xFF, 0x00,
        0x00, 0x89, 0x45, 0xFC, 0x81, 0x7D, 0xFC, 0x00, 0xF0, 0x00, 0x00, 0x74, 0xCF, 0x83, 0x7D,
        0xFC, 0x00, 0x74, 0xC2, 0xB8, 0x02, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5F, 0xC3, 0x8B,
        0x45, 0xF0, 0x85, 0xC0, 0x74, 0x05, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5F,
        0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0x89, 0xC7, 0x89, 0xD6, 0x89, 0xDA, 0xC1, 0xE0, 0x02, 0x29, 0xF8, 0x8B,
        0x0C, 0x85, 0x38, 0x00, 0x9F, 0x00, 0x8A, 0x61, 0x04, 0x31, 0xDB, 0x80, 0xFC, 0x04, 0x75,
        0x02, 0x89, 0xCB, 0x89, 0xF8, 0xE8, 0x58, 0xD3, 0xFF, 0xFF, 0x85, 0xC0, 0x75, 0x3F, 0x85,
        0xF6, 0x7C, 0x3B, 0x66, 0x8B, 0x41, 0x06, 0x39, 0xC6, 0x7D, 0x33, 0x8D, 0x04, 0xB5, 0x00,
        0x00, 0x00, 0x00, 0x80, 0x79, 0x04, 0x04, 0x75, 0x2F, 0x8B, 0x44, 0x03, 0x14, 0x85, 0xC0,
        0x74, 0x1E, 0xE8, 0x7E, 0xDC, 0xFF, 0xFF, 0x8A, 0x51, 0x04, 0xC1, 0xE6, 0x02, 0x80, 0xFA,
        0x04, 0x75, 0x1D, 0xC7, 0x44, 0x1E, 0x14, 0x00, 0x00, 0x00, 0x00, 0x31, 0xC0, 0x5F, 0x5E,
        0x59, 0xC3, 0xB8, 0xF8, 0xFF, 0xFF, 0xFF, 0x5F, 0x5E, 0x59, 0xC3, 0x8B, 0x44, 0x01, 0x0C,
        0xEB, 0xCF, 0xC7, 0x44, 0x31, 0x0C, 0x00, 0x00, 0x00, 0x00, 0x31, 0xC0, 0x5F, 0x5E, 0x59,
        0xC3,
    ],
    &[
        0x51, 0x52, 0x56, 0x81, 0xEC, 0x0C, 0x01, 0x00, 0x00, 0x89, 0xC1, 0xB2, 0x7C, 0x89, 0xC6,
        0x8A, 0x06, 0x3A, 0xC2, 0x74, 0x12, 0x3C, 0x00, 0x74, 0x0C, 0x46, 0x8A, 0x06, 0x3A, 0xC2,
        0x74, 0x07, 0x46, 0x3C, 0x00, 0x75, 0xEA, 0x2B, 0xF6, 0x89, 0xB4, 0x24, 0x08, 0x01, 0x00,
        0x00, 0x85, 0xF6, 0x75, 0x4A, 0x85, 0xC9, 0x75, 0x05, 0xB9, 0x64, 0xAA, 0x5A, 0x00, 0x8D,
        0x84, 0x24, 0x08, 0x01, 0x00, 0x00, 0x50, 0x8D, 0x44, 0x24, 0x04, 0x50, 0x68, 0x05, 0x01,
        0x00, 0x00, 0x51, 0x2E, 0xFF, 0x15, 0x6C, 0xF5, 0x58, 0x00, 0x89, 0xC6, 0x89, 0xE0, 0x50,
        0x2E, 0xFF, 0x15, 0x5C, 0xF7, 0x58, 0x00, 0x83, 0xFE, 0x01, 0x7E, 0x16, 0x80, 0x7C, 0x24,
        0x01, 0x3A, 0x75, 0x0F, 0x31, 0xC0, 0x8A, 0x04, 0x24, 0x81, 0xC4, 0x0C, 0x01, 0x00, 0x00,
        0x5E, 0x5A, 0x59, 0xC3, 0x31, 0xC0, 0x81, 0xC4, 0x0C, 0x01, 0x00, 0x00, 0x5E, 0x5A, 0x59,
        0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC,
        0xC7, 0x04, 0x85, 0x60, 0xF3, 0x5C, 0x00, 0x01, 0x00, 0x00, 0x00, 0x83, 0x7D, 0xFC, 0x04,
        0x75, 0x1C, 0x6A, 0x40, 0xBA, 0x09, 0x00, 0x00, 0x00, 0xA1, 0xD4, 0xF0, 0x5C, 0x00, 0x31,
        0xC9, 0x31, 0xDB, 0xE8, 0x7B, 0xF7, 0xFF, 0xFF, 0xA3, 0x74, 0xF2, 0x5C, 0x00, 0xEB, 0x46,
        0x83, 0x7D, 0xFC, 0x05, 0x75, 0x21, 0x6A, 0x40, 0xBA, 0x09, 0x00, 0x00, 0x00, 0xA1, 0xD4,
        0xF0, 0x5C, 0x00, 0x31, 0xC9, 0x31, 0xDB, 0xE8, 0x59, 0xF7, 0xFF, 0xFF, 0xA3, 0x7C, 0xF2,
        0x5C, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3, 0x6A, 0x40, 0xBA, 0x09, 0x00, 0x00,
        0x00, 0xA1, 0xD4, 0xF0, 0x5C, 0x00, 0x31, 0xC9, 0x31, 0xDB, 0xE8, 0x38, 0xF7, 0xFF, 0xFF,
        0x8B, 0x55, 0xFC, 0x89, 0x04, 0xD5, 0xCC, 0xF2, 0x5C, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x59,
        0x5B, 0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4,
        0x89, 0x5D, 0xF8, 0x83, 0x7D, 0xF0, 0x01, 0x75, 0x68, 0x8B, 0x0D, 0x80, 0x4B, 0x7C, 0x00,
        0x3B, 0x0D, 0x74, 0xBE, 0x67, 0x00, 0x74, 0x07, 0xE8, 0xC5, 0x01, 0x00, 0x00, 0xEB, 0x53,
        0x31, 0xDB, 0x89, 0x5D, 0xFC, 0xEB, 0x06, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x83, 0x7D,
        0xFC, 0x3C, 0x7D, 0x40, 0x69, 0x45, 0xFC, 0xAC, 0x00, 0x00, 0x00, 0x8B, 0x80, 0x70, 0xBE,
        0x67, 0x00, 0x3B, 0x45, 0xF4, 0x75, 0xE2, 0x69, 0x45, 0xFC, 0xAC, 0x00, 0x00, 0x00, 0x05,
        0x70, 0xBE, 0x67, 0x00, 0x8D, 0x70, 0x04, 0x8B, 0x7D, 0xF8, 0xB9, 0xA8, 0x00, 0x00, 0x00,
        0x57, 0x89, 0xC8, 0xC1, 0xE9, 0x02, 0xF2, 0xA5, 0x8A, 0xC8, 0x80, 0xE1, 0x03, 0xF2, 0xA4,
        0x5F, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x02, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5F, 0x5E,
        0x59, 0xC3,
    ],
];

// ---------------------------------------------------------------------------
// Dump observations, all read through tools/research/dump_align_kit.py.
// Dump order everywhere: pairfinal, gstatecheck, gstatecheck2, inputlive,
// inputlive2, dialog, pause.
// ---------------------------------------------------------------------------

/// dword_64F1A4 (ASLR-relocated record table); the dialog snapshot has 0.
pub const R622GS_64F1A4: [u32; 7] = [
    0x05C3_702C,
    0x032A_702C,
    0x0335_702C,
    0x032C_702C,
    0x032A_702C,
    0,
    0x0322_702C,
];
/// rec[0..3] `+0x18` and `+0x20` float bits (identical in the six nonzero tables).
pub const R622GS_64F1A4_REC_X: [u32; 4] = [0x3F4A_0000, 0x3F4A_0000, 0x3F4A_0000, 0x3F4C_0000];
pub const R622GS_64F1A4_REC_Z: [u32; 4] = [0xBF18_0000, 0xBF18_0000, 0xBF18_0000, 0xBF16_0000];

/// sub_556F40: dword_5C5784 and the first six dword_9EC2FC / dword_9EC31C slots.
pub const R622GS_556F40_COUNT: [u32; 7] = [0; 7];
pub const R622GS_556F40_TABLE: [u32; 6] = [0; 6];

/// sub_415CD0: mode selector and state (both zero in all seven dumps).
pub const R622GS_415CD0_MODE: [u32; 7] = [0; 7];
pub const R622GS_415CD0_STATE: [i32; 7] = [0; 7];

/// sub_47E430: current index, `byte_5C3AD0[0x48]` (the 54CE50(0x48) gate) and
/// the 12-byte-stride table at 0x5B38DC: 62 non-null leading dwords then 0.
pub const R622GS_47E430_INDEX: [i32; 7] = [0; 7];
pub const R622GS_47E430_GATE_BYTE: [u8; 7] = [0; 7];
pub const R622GS_47E430_TABLE_HEAD: [u32; 4] = [0x0059_4B06, 0x0059_4B1B, 0x0059_4B40, 0x0059_4B57];
pub const R622GS_47E430_TABLE_LAST: u32 = 0x0059_4F6A;
pub const R622GS_47E430_TABLE_RUN: usize = 62;

/// sub_51BB50: gate and the two handles it clears.
pub const R622GS_51BB50_GATE: [u32; 7] = [0; 7];
pub const R622GS_51BB50_HANDLE_A: [u32; 7] = [
    0x05C3_0878,
    0x032A_0878,
    0x0335_0878,
    0x032C_0878,
    0x032A_0878,
    0,
    0x0322_0878,
];
pub const R622GS_51BB50_HANDLE_B: [u32; 7] = [
    0x05C3_3A80,
    0x032A_3A80,
    0x0335_3A80,
    0x032C_3A80,
    0x032A_3A80,
    0,
    0x0322_3A80,
];

/// sub_41E4E0: record 0/1 fields copied at `+0x24..+0x30` (three f32 each) and
/// the `+56` / `+60` lookup scales; 41CCE0's float constants and 5CCF50[18].
pub const R622GS_41E4E0_B_BITS: [[u32; 3]; 2] =
    [[0xBF1A_0000, 0, 0xBF48_0000], [0xBF18_0000, 0, 0xBF4A_0000]];
pub const R622GS_41E4E0_REC0_PLUS56: u32 = 0x4090_0000; // 4.5
pub const R622GS_41E4E0_REC1_PLUS56: u32 = 0x4080_0000; // 4.0
pub const R622GS_FLT_591FA0: u32 = 0x3F00_0000; // 0.5
pub const R622GS_FLT_591FA4: u32 = 0x4080_0000; // 4.0
pub const R622GS_5CCF50_16: u32 = 0x3E80_0000; // 0.25
pub const R622GS_5CCF50_18: u32 = 0x3E63_8E39; // 0.2222222238779068

/// sub_4323F0 / sub_432560: record count, 64F194 block header and record-table
/// aggregates (six snapshots have 135 records, dialog has 0 / all zero).
pub const R622GS_COLOR_RECORDS: [u32; 7] = [135, 135, 135, 135, 135, 0, 135];
pub const R622GS_COLOR_64F194_COUNT: [u32; 7] = [8, 8, 8, 8, 8, 0, 8];
pub const R622GS_COLOR_64F194_PTR: [u32; 7] = [
    0x05DA_E735,
    0x0341_E735,
    0x034C_E735,
    0x0343_E735,
    0x0341_E735,
    0,
    0x0339_E735,
];
pub const R622GS_COLOR_REC0_MAIN_COUNT: u32 = 0x18F; // 399
pub const R622GS_COLOR_REC0_MAIN_PTR: [u32; 7] = [
    0x05C8_0ACC,
    0x032F_0ACC,
    0x033A_0ACC,
    0x0331_0ACC,
    0x032F_0ACC,
    0,
    0x0327_0ACC,
];
pub const R622GS_COLOR_MAIN_COUNT_SUM: u32 = 36100;
pub const R622GS_COLOR_MAIN_NONZERO_PTRS: u32 = 136;
/// sums of the per-record `+0x564`, `+0x56c`, `+0x574` block headers.
pub const R622GS_COLOR_SUB_COUNT_SUM: [u32; 3] = [88, 0, 206];
/// first pixel of record 0's `+0x74` buffer and the 5BA2F0/F4/F8 palette triple.
pub const R622GS_COLOR_REC0_PIXEL: u32 = 0xFF41_4683;
pub const R622GS_COLOR_PALETTE: [[u32; 3]; 7] = [[100, 100, 100]; 7];
/// 432230 palette-scaled outputs for the dump pixel under three synthetic triples.
pub const R622GS_COLOR_SCALED: [[u32; 4]; 3] = [
    [50, 150, 75, 0xFF20_A262],
    [0, 100, 200, 0xFF00_46FF],
    [200, 50, 100, 0xFFFF_2383],
];
/// 432480 averages r,g,b (0x41,0x46,0x83) -> 0x58 and forces alpha 0xFF.
pub const R622GS_COLOR_GRAY: u32 = 0xFF58_5858;

/// sub_488850: allocation tag (empty C string at 0x596644), node size 28,
/// allocator bucket selector 0x10 and the head field at object +0xD8.
pub const R622GS_488850_TAG_PTR: u32 = 0x0059_6644;
pub const R622GS_488850_TAG_BYTE0: [u8; 7] = [0; 7];
pub const R622GS_488850_NODE_BYTES: u32 = 0x1C;
pub const R622GS_488850_BUCKET: u32 = 0x10;
pub const R622GS_488850_HEAD_OFFSET: u32 = 0xD8;

/// sub_530120: attribute mask and accept / reject / skip outcomes.
pub const R622GS_530120_MASK: u16 = 0xF000;
pub const R622GS_530120_SKIP: u16 = 0xF000;
pub const R622GS_530120_FREE: u16 = 0x0000;

/// sub_566850: 9F0038 entries (12-byte descriptor: ptr at +0, byte at +8),
/// object type byte +4, u16 count +6, field pointer +0x14 (type 4) / +0xC.
pub const R622GS_566850_DESC_PTR: [u32; 8] = [
    0x0634_EA28,
    0x063E_EEB0,
    0x0640_0028,
    0x0652_9258,
    0x0653_0738,
    0x0658_2B98,
    0x0661_7FF0,
    0x0662_9998,
];
pub const R622GS_566850_TYPE: [u8; 8] = [4, 4, 4, 2, 2, 4, 2, 2];
pub const R622GS_566850_COUNT: [u16; 8] = [84, 4, 128, 4, 58, 70, 8, 75];
pub const R622GS_566850_FLAG8: [u8; 8] = [0; 8];
pub const R622GS_566850_DIALOG_PTR0: u32 = 0x0687_14C8;
pub const R622GS_566850_DIALOG_COUNT0: u16 = 38;
/// first nonzero fields of entry 0 (type 4) and entry 3 (type 2) and entry 0 tail.
pub const R622GS_566850_E0_F2: u32 = 0x0634_EB8C;
pub const R622GS_566850_E0_F3: u32 = 0x0634_EBB8;
pub const R622GS_566850_E0_F83: u32 = 0x0634_EE18;
pub const R622GS_566850_E3_F0: u32 = 0x0652_9274;

/// sub_566C50: empty-name default "." at 0x5AAA64 and the two IAT slots.
pub const R622GS_566C50_DEFAULT_PTR: u32 = 0x005A_AA64;
pub const R622GS_566C50_DEFAULT_U32: u32 = 0x0000_002E; // ".\0\0\0"
pub const R622GS_566C50_BUF_CAP: u32 = 0x105;
pub const R622GS_566C50_IAT_FULLPATH: [u32; 7] = [
    0x761A_3630,
    0x761A_3630,
    0x761A_3630,
    0x761A_3630,
    0x761A_3630,
    0x7673_3630,
    0x7673_3630,
];
pub const R622GS_566C50_IAT_UPPER: [u32; 7] = [
    0x7641_CD70,
    0x7641_CD70,
    0x7641_CD70,
    0x7641_CD70,
    0x7641_CD70,
    0x7765_CD70,
    0x7765_CD70,
];

/// sub_42EA40: flag array (8 dwords, all zero), bank handle -1, result slots.
pub const R622GS_42EA40_FLAGS: [u32; 8] = [0; 8];
pub const R622GS_42EA40_BANK: [u32; 7] = [0xFFFF_FFFF; 7];
pub const R622GS_42EA40_SLOTS: [u32; 7] = [
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0,
    0xFFFF_FFFF,
];
pub const R622GS_42EA40_5AEBF4: [u32; 7] = [1; 7];
pub const R622GS_42EA40_5CF0BC: [u32; 7] = [5, 5, 5, 5, 5, 0xFFFF_FFFF, 5];
pub const R622GS_42EA40_5CF090: [u32; 7] = [43, 41, 41, 42, 41, 16, 40];

/// sub_44FEE0: cache tag pair, 60 record ids (all -1) and record 0's 168-byte
/// payload after its id (first dword 1, remaining 41 dwords -1).
pub const R622GS_44FEE0_TAGS: [u32; 7] = [1; 7];
pub const R622GS_44FEE0_IDS: [u32; 60] = [0xFFFF_FFFF; 60];
pub const R622GS_44FEE0_PAYLOAD_HEAD: u32 = 1;
pub const R622GS_44FEE0_RECORDS: u32 = 60;
pub const R622GS_44FEE0_STRIDE: u32 = 0xAC;
pub const R622GS_44FEE0_COPY: u32 = 0xA8;

mod tests {
    use super::*;

    fn fnv64(data: &[u8]) -> u64 {
        let mut h: u64 = 0xCBF2_9CE4_8422_2325;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    fn find(code: &[u8], pat: &[u8]) -> Option<usize> {
        code.windows(pat.len()).position(|w| w == pat)
    }

    fn call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
        if code.get(off).copied()? != 0xE8 {
            return None;
        }
        let rel = i32::from_le_bytes([
            *code.get(off + 1)?,
            *code.get(off + 2)?,
            *code.get(off + 3)?,
            *code.get(off + 4)?,
        ]);
        Some(
            (ea + off as u32 + 5)
                .wrapping_add(rel as u32)
                .wrapping_add(0),
        )
    }

    #[test]
    fn r622gs_code_table_matches_7_of_7_shapes() {
        assert_eq!(R622GS_NAMES.len(), 14);
        assert_eq!(R622GS_EAS.len(), 14);
        assert_eq!(R622GS_SIZES.len(), 14);
        assert_eq!(R622GS_CODE.len(), 14);
        assert_eq!(R622GS_DUMPS.len(), 7);
        assert_eq!(
            R622GS_SIZES.iter().map(|&s| s as u32).sum::<u32>(),
            134 * 2 + 135 * 3 + 136 * 7 + 137 * 2
        );
        assert_eq!(R622GS_CODE.iter().map(|c| c.len()).sum::<usize>(), 1899);
        for i in 0..14 {
            assert_eq!(
                R622GS_CODE[i].len(),
                R622GS_SIZES[i] as usize,
                "{}",
                R622GS_NAMES[i]
            );
            assert_eq!(
                fnv64(R622GS_CODE[i]),
                R622GS_CODE_FNV64[i],
                "{}",
                R622GS_NAMES[i]
            );
            assert_eq!(R622GS_CODE_SHA256[i].len(), 64);
        }

        // All 45 direct call rel32 sites decoded from the dumped bytes.
        let expect: [&[(usize, u32)]; 14] = [
            &[],
            &[],
            &[
                (0x29, 0x0041_3420),
                (0x30, 0x0041_32E0),
                (0x42, 0x0041_3550),
                (0x4F, 0x0041_3420),
                (0x5D, 0x0041_3330),
            ],
            &[(0x0C, 0x0054_CE50)],
            &[
                (0x10, 0x004D_E980),
                (0x1B, 0x004C_6660),
                (0x20, 0x004C_0210),
                (0x25, 0x0052_11A0),
                (0x2A, 0x0044_F0E0),
                (0x2F, 0x0050_8C20),
                (0x34, 0x0052_24E0),
                (0x39, 0x0043_0410),
                (0x3E, 0x0046_0D30),
                (0x43, 0x0041_D550),
                (0x48, 0x004E_4D90),
                (0x4D, 0x0052_6AD0),
                (0x57, 0x0051_92D0),
                (0x69, 0x0051_92D0),
                (0x74, 0x0051_1730),
                (0x79, 0x0051_BB40),
                (0x7E, 0x0046_94D0),
            ],
            &[
                (0x5C, 0x0054_6ED0),
                (0x67, 0x0054_70C0),
                (0x7B, 0x0041_CCE0),
            ],
            &[
                (0x0E, 0x0043_23A0),
                (0x51, 0x0043_23A0),
                (0x5E, 0x0043_23A0),
                (0x6B, 0x0043_23A0),
                (0x7C, 0x0043_2230),
            ],
            &[
                (0x0E, 0x0043_2510),
                (0x51, 0x0043_2510),
                (0x5E, 0x0043_2510),
                (0x6B, 0x0043_2510),
                (0x7C, 0x0043_2480),
            ],
            &[
                (0x1A, 0x0054_5990),
                (0x36, 0x0054_6C10),
                (0x3E, 0x0048_87E0),
            ],
            &[],
            &[(0x23, 0x0056_3BD0), (0x4D, 0x0056_4520)],
            &[],
            &[
                (0x30, 0x0042_E1F0),
                (0x52, 0x0042_E1F0),
                (0x73, 0x0042_E1F0),
            ],
            &[(0x26, 0x0045_00D0)],
        ];
        let mut total = 0usize;
        for i in 0..14 {
            total += expect[i].len();
            for &(off, target) in expect[i] {
                assert_eq!(
                    call_target(R622GS_CODE[i], R622GS_EAS[i], off),
                    Some(target),
                    "{} +{:#x}",
                    R622GS_NAMES[i],
                    off
                );
            }
        }
        assert_eq!(total, 45);
    }

    #[test]
    fn r622gs_41d8d0_dot_product_of_fields_24_and_32() {
        assert_eq!(R622GS_64F1A4[5], 0);
        for (i, &ptr) in R622GS_64F1A4.iter().enumerate() {
            assert_eq!(ptr == 0, i == 5, "dump {i}");
        }
        assert_eq!(f32::from_bits(R622GS_64F1A4_REC_X[0]), 0.7890625);
        assert_eq!(f32::from_bits(R622GS_64F1A4_REC_Z[0]), -0.59375);
        assert_eq!(f32::from_bits(R622GS_64F1A4_REC_X[3]), 0.796875);
        assert_eq!(f32::from_bits(R622GS_64F1A4_REC_Z[3]), -0.5859375);
        assert_eq!(&R622GS_64F1A4_REC_X[..3], &[0x3F4A_0000; 3]);
        assert_eq!(&R622GS_64F1A4_REC_Z[..3], &[0xBF18_0000; 3]);

        // 84-byte stride: 4*a + a -> <<2 -> +a -> <<2 = 84*a (dumped code).
        let stride = |a: u32| -> u32 { (((a * 4 + a) << 2) + a) << 2 };
        assert_eq!(stride(1), 84);
        let code = R622GS_CODE[0];
        assert_eq!(
            find(code, &[0x8B, 0x15, 0xA4, 0xF1, 0x64, 0x00]),
            Some(0x1F)
        );
        assert_eq!(find(code, &[0xD9, 0x43, 0x18]), Some(0x3C));
        assert_eq!(find(code, &[0xD8, 0x4C, 0x82, 0x18]), Some(0x3F));
        assert_eq!(find(code, &[0xD9, 0x43, 0x20]), Some(0x6B));
        assert_eq!(find(code, &[0xD8, 0x4C, 0x82, 0x20]), Some(0x6E));
        assert_eq!(find(code, &[0xDE, 0xC1]), Some(0x72));
        assert_eq!(find(code, &[0xD9, 0x5D, 0xF0]), Some(0x74));
        assert_eq!(find(code, &[0xD9, 0x45, 0xFC]), Some(0x7D));

        let dot = |a: [f32; 2], b: [f32; 2]| -> f32 { a[0] * b[0] + a[1] * b[1] };
        let r0 = [
            f32::from_bits(R622GS_64F1A4_REC_X[0]),
            f32::from_bits(R622GS_64F1A4_REC_Z[0]),
        ];
        let r3 = [
            f32::from_bits(R622GS_64F1A4_REC_X[3]),
            f32::from_bits(R622GS_64F1A4_REC_Z[3]),
        ];
        // x87 fstp dword (single rounding at the store) vs SSE-rounded f32: <=1e-6.
        assert!((dot(r0, r0) - 0.975_158_7).abs() < 1e-6);
        assert!((dot(r0, r3) - 0.976_684_6).abs() < 1e-6);
        assert!((dot(r3, r3) - 0.978_332_5).abs() < 1e-6);
    }

    #[derive(Clone, Copy)]
    struct Ent556 {
        cb_result: Option<i32>,
        table_ptr: u32,
    }

    fn run556f40(a3: u32, a2: i32, a1_result: i32, entries: &[Ent556]) -> (i32, Vec<String>) {
        let mut result = 1i32;
        let mut log = Vec::new();
        let mut v8 = 0usize;
        while v8 < entries.len() {
            if result == 0 {
                break;
            }
            let e = entries[v8];
            if let Some(r) = e.cb_result {
                // +4 callback: ecx=a3, edx=a2.
                log.push(format!("cb(ecx={a3},edx={a2})"));
                result = r;
            } else if a3 <= 0x20 {
                // a1 with edx=dword_9EC31C[i], ebx=0xFA.
                log.push(format!("a1(edx={:#x},ebx=250)", e.table_ptr));
                result = a1_result;
            }
            v8 += 1;
        }
        (result, log)
    }

    #[test]
    fn r622gs_556f40_dispatch_list_gate_count_and_callback_args() {
        assert_eq!(R622GS_556F40_COUNT, [0u32; 7]);
        assert_eq!(R622GS_556F40_TABLE, [0u32; 6]);
        let code = R622GS_CODE[1];
        assert_eq!(
            find(code, &[0x8B, 0x0D, 0x84, 0x57, 0x5C, 0x00]),
            Some(0x1A)
        );
        assert_eq!(
            find(code, &[0x8B, 0x96, 0xFC, 0xC2, 0x9E, 0x00]),
            Some(0x2E)
        );
        assert_eq!(find(code, &[0x83, 0xFF, 0x20]), Some(0x3B));
        assert_eq!(find(code, &[0xBB, 0xFA, 0x00, 0x00, 0x00]), Some(0x49));
        assert_eq!(find(code, &[0x8B, 0x50, 0xFC]), Some(0x4E));
        assert_eq!(find(code, &[0xFF, 0x54, 0x24, 0x08]), Some(0x51));
        assert_eq!(find(code, &[0xFF, 0x55, 0x04]), Some(0x81));

        // Dump state: count 0 -> returns 1 without touching either callback.
        let (r, log) = run556f40(0, 0, 0, &[]);
        assert_eq!((r, log.len()), (1, 0));

        let entries = [
            Ent556 {
                cb_result: Some(7),
                table_ptr: 0xAA,
            },
            Ent556 {
                cb_result: None,
                table_ptr: 0xBB,
            },
            Ent556 {
                cb_result: None,
                table_ptr: 0xCC,
            },
        ];
        assert_eq!(
            run556f40(0x20, -5, 1, &entries),
            (
                1,
                vec![
                    "cb(ecx=32,edx=-5)".to_string(),
                    "a1(edx=0xbb,ebx=250)".to_string(),
                    "a1(edx=0xcc,ebx=250)".to_string()
                ]
            )
        );
        // a3=0x21 skips the a1 fallback but still calls the +4 callback.
        let e2 = [
            Ent556 {
                cb_result: None,
                table_ptr: 0xBB,
            },
            Ent556 {
                cb_result: Some(5),
                table_ptr: 0,
            },
        ];
        assert_eq!(
            run556f40(0x21, 3, 1, &e2),
            (5, vec!["cb(ecx=33,edx=3)".to_string()])
        );
        // result==0 breaks before the next entry is inspected.
        let e3 = [
            Ent556 {
                cb_result: Some(0),
                table_ptr: 0,
            },
            Ent556 {
                cb_result: Some(9),
                table_ptr: 0,
            },
        ];
        let (r, log) = run556f40(0x20, 0, 1, &e3);
        assert_eq!((r, log.len()), (0, 1));
    }

    fn run415cd0(a1: u32, mode: u32, state: i32, probe_ret: i32) -> (u32, Vec<String>) {
        let v4: u32 = match mode {
            0 => 79,
            1 => 78,
            _ => unreachable!("code has no store for mode > 1"),
        };
        let mut log = Vec::new();
        if state < 14 {
            log.push(format!("413420({v4})"));
            log.push("4132E0(0)".to_string());
            if probe_ret == 0 {
                log.push("413550(0,0,0,14)".to_string());
            }
            log.push("413420(80)".to_string());
            log.push("413330(0,2,ecx-carry,0)".to_string());
        }
        (a1, log)
    }

    #[test]
    fn r622gs_415cd0_mode_selects_79_78_then_sequence_when_state_below_14() {
        assert_eq!(R622GS_415CD0_MODE, [0u32; 7]);
        assert_eq!(R622GS_415CD0_STATE, [0i32; 7]);
        let code = R622GS_CODE[2];
        assert_eq!(find(code, &[0xA1, 0x24, 0xCE, 0x5C, 0x00]), Some(0x0C));
        assert_eq!(
            find(code, &[0xC7, 0x45, 0xF8, 0x4F, 0x00, 0x00, 0x00]),
            Some(0x75)
        );
        assert_eq!(
            find(code, &[0xC7, 0x45, 0xF8, 0x4E, 0x00, 0x00, 0x00]),
            Some(0x7E)
        );
        assert_eq!(
            find(code, &[0x83, 0x3D, 0x74, 0xEE, 0x87, 0x00, 0x0E]),
            Some(0x1A)
        );
        assert_eq!(find(code, &[0xBB, 0x0E, 0x00, 0x00, 0x00]), Some(0x39));
        assert_eq!(find(code, &[0xB8, 0x50, 0x00, 0x00, 0x00]), Some(0x4A));

        // Snapshot: mode 0 -> 79, state 0 < 14, probe returns 0 -> full sequence.
        let (r, log) = run415cd0(0x1234_5678, 0, 0, 0);
        assert_eq!(r, 0x1234_5678);
        assert_eq!(
            log,
            vec![
                "413420(79)",
                "4132E0(0)",
                "413550(0,0,0,14)",
                "413420(80)",
                "413330(0,2,ecx-carry,0)"
            ]
        );
        let (_, log) = run415cd0(1, 1, 13, 1);
        assert_eq!(log[0], "413420(78)");
        assert_eq!(log.len(), 4);
        let (r, log) = run415cd0(7, 0, 14, 0);
        assert_eq!((r, log.len()), (7, 0));
        let (_, log) = run415cd0(7, 0, -1, 0);
        assert_eq!(log.len(), 5);
    }

    fn run47e430(mut index: i32, found: bool, table: &[u32]) -> i32 {
        if found {
            if index <= 0 {
                while table[index as usize] != 0 {
                    index += 1;
                }
                index -= 1;
            } else {
                index -= 1;
            }
        } else {
            index += 1;
            if table[index as usize] == 0 {
                index = 0;
            }
        }
        index
    }

    #[test]
    fn r622gs_47e430_zero_gate_selects_next_table_entry() {
        assert_eq!(R622GS_47E430_INDEX, [0i32; 7]);
        assert_eq!(R622GS_47E430_GATE_BYTE, [0u8; 7]);
        assert_eq!(R622GS_47E430_TABLE_HEAD[0], 0x0059_4B06);
        assert_eq!(R622GS_47E430_TABLE_HEAD[1], 0x0059_4B1B);
        assert_eq!(
            find(R622GS_CODE[3], &[0xB8, 0x48, 0x00, 0x00, 0x00]),
            Some(0x07)
        );
        assert_eq!(
            find(R622GS_CODE[3], &[0x8D, 0x04, 0x95, 0, 0, 0, 0]),
            Some(0x30)
        );
        assert_eq!(
            find(
                R622GS_CODE[3],
                &[0x83, 0x3C, 0x85, 0xDC, 0x38, 0x5B, 0x00, 0x00]
            ),
            Some(0x39)
        );

        // Dump: 62 non-null leading stride-12 entries, then dword 0 at index 62.
        let mut table = vec![1u32; 63];
        table[0] = R622GS_47E430_TABLE_HEAD[0];
        table[1] = R622GS_47E430_TABLE_HEAD[1];
        table[2] = R622GS_47E430_TABLE_HEAD[2];
        table[3] = R622GS_47E430_TABLE_HEAD[3];
        table[61] = R622GS_47E430_TABLE_LAST;
        table[62] = 0;
        assert_eq!(R622GS_47E430_TABLE_RUN, 62);
        assert_eq!(table.iter().take(62).filter(|&&x| x != 0).count(), 62);

        // Snapshot: 54CE50(0x48)=byte_5C3AD0[0x48]=0 -> else branch, index 1,
        // table[3*1] = 0x594B1B != 0 -> return 1.
        let gate = |t: &[u8], i: usize| t[i] != 0;
        assert!(!gate(&R622GS_47E430_GATE_BYTE, 0));
        assert_eq!(run47e430(0, false, &table), 1);
        assert_eq!(table[1], 0x0059_4B1B);
        assert_eq!(run47e430(0, true, &table), 61);
        assert_eq!(run47e430(3, true, &table), 2);
        assert_eq!(run47e430(61, false, &table), 0);
    }

    fn run51bb50(gate: u32, handles: &mut (u32, u32)) -> Vec<String> {
        let mut log = Vec::new();
        if gate != 0 {
            log.push("4DE980".to_string());
        }
        for c in [
            "4C6660", "4C0210", "5211A0", "44F0E0", "508C20", "5224E0", "430410", "460D30",
            "41D550", "4E4D90", "526AD0",
        ] {
            log.push(c.to_string());
        }
        log.push(format!("5192D0({:#x})", handles.0));
        handles.0 = 0;
        log.push(format!("5192D0({:#x})", handles.1));
        handles.1 = 0;
        log.push("511730".to_string());
        log.push("51BB40".to_string());
        log.push("4694D0".to_string());
        log
    }

    #[test]
    fn r622gs_51bb50_cleanup_sequence_clears_both_handles() {
        assert_eq!(R622GS_51BB50_GATE, [0u32; 7]);
        for i in 0..7 {
            if i == 5 {
                assert_eq!(R622GS_51BB50_HANDLE_A[i], 0);
                assert_eq!(R622GS_51BB50_HANDLE_B[i], 0);
            } else {
                assert_eq!(
                    R622GS_51BB50_HANDLE_B[i] - R622GS_51BB50_HANDLE_A[i],
                    0x3208
                );
            }
        }
        let code = R622GS_CODE[4];
        assert_eq!(
            find(code, &[0x83, 0x3D, 0x14, 0x3B, 0x85, 0x00, 0x00]),
            Some(0x05)
        );
        assert_eq!(find(code, &[0x31, 0xC9]), Some(0x0E));
        assert_eq!(find(code, &[0xA1, 0x94, 0x3B, 0x85, 0x00]), Some(0x52));
        assert_eq!(find(code, &[0xA1, 0x90, 0x3B, 0x85, 0x00]), Some(0x5E));
        assert_eq!(
            find(code, &[0x89, 0x1D, 0x94, 0x3B, 0x85, 0x00]),
            Some(0x63)
        );
        assert_eq!(
            find(code, &[0x89, 0x1D, 0x90, 0x3B, 0x85, 0x00]),
            Some(0x6E)
        );

        let mut h = (R622GS_51BB50_HANDLE_A[0], R622GS_51BB50_HANDLE_B[0]);
        let log = run51bb50(0, &mut h);
        assert_eq!(h, (0, 0));
        assert_eq!(log.len(), 16);
        assert_eq!(log[10], "526AD0");
        assert_eq!(log[11], format!("5192D0({:#x})", R622GS_51BB50_HANDLE_A[0]));
        assert_eq!(log[13], "511730");
        assert_eq!(log[15], "4694D0");

        let mut h = (R622GS_51BB50_HANDLE_A[0], R622GS_51BB50_HANDLE_B[0]);
        let log = run51bb50(0x55, &mut h);
        assert_eq!(log.len(), 17);
        assert_eq!(log[0], "4DE980");
        assert_eq!(h, (0, 0));
    }

    fn dot3(a: [f32; 3], b: [f32; 3]) -> f32 {
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
    }

    /// 41CCE0 with the dumped record-0 constants (+56/+60 = 4.5, table[18]).
    fn r622gs_41cce0(value: f32, v4: f32, table: f32) -> i32 {
        let (base, d) = if value >= 0.0 {
            (7i32, value as f64 - (v4 as f64) * 0.5f64)
        } else {
            (6i32, (v4 as f64) * 0.5f64 + value as f64)
        };
        let v8 = d as f32;
        let v5 = v8 * table;
        let v7 = (v5 as i32) + base;
        v7.clamp(0, 13)
    }

    #[test]
    fn r622gs_41e4e0_translate_dot_and_range_lookup() {
        assert_eq!(f32::from_bits(R622GS_FLT_591FA0), 0.5);
        assert_eq!(f32::from_bits(R622GS_FLT_591FA4), 4.0);
        assert_eq!(f32::from_bits(R622GS_41E4E0_REC0_PLUS56), 4.5);
        assert_eq!(f32::from_bits(R622GS_41E4E0_REC1_PLUS56), 4.0);
        assert_eq!(f32::from_bits(R622GS_5CCF50_16), 0.25);
        assert_eq!(f32::from_bits(R622GS_5CCF50_18), 0.222_222_22);
        let code = R622GS_CODE[5];
        assert_eq!(
            find(code, &[0x8B, 0x1D, 0xA4, 0xF1, 0x64, 0x00]),
            Some(0x21)
        );
        assert_eq!(find(code, &[0x8D, 0x7D, 0xD0]), Some(0x2A));
        assert_eq!(find(code, &[0x8D, 0x74, 0x83, 0x24]), Some(0x47));
        assert_eq!(find(code, &[0xB8, 0x01, 0x00, 0x00, 0x00]), Some(0x57));
        assert_eq!(find(code, &[0x8B, 0x45, 0xF8]), Some(0x78));

        let a = [
            f32::from_bits(0xBF66_E200),
            f32::from_bits(0xBD4B_D000),
            f32::from_bits(0x3FF3_C880),
        ];
        let b = [
            f32::from_bits(R622GS_41E4E0_B_BITS[0][0]),
            f32::from_bits(R622GS_41E4E0_B_BITS[0][1]),
            f32::from_bits(R622GS_41E4E0_B_BITS[0][2]),
        ];
        assert_eq!(b, [-0.6015625, 0.0, -0.78125]);
        assert_eq!(
            [
                f32::from_bits(R622GS_41E4E0_B_BITS[1][0]),
                f32::from_bits(R622GS_41E4E0_B_BITS[1][1]),
                f32::from_bits(R622GS_41E4E0_B_BITS[1][2]),
            ],
            [-0.59375, 0.0, -0.7890625]
        );

        // 546ED0(count=1) computes a1 - rec[a2][0..3]; 5470C0 dots it with B.
        let zero = [a[0] - a[0], a[1] - a[1], a[2] - a[2]];
        let v0 = dot3(b, zero);
        assert!(v0.abs() < 1e-7);
        let table18 = f32::from_bits(R622GS_5CCF50_18);
        assert_eq!(r622gs_41cce0(v0, 4.5, table18), 7);

        let bb = dot3(b, b);
        assert!((bb - 0.972_229).abs() < 1e-5);
        let s = 10.0 / bb;
        let a1 = [a[0] + s * b[0], a[1] + s * b[1], a[2] + s * b[2]];
        let v10 = dot3(b, [a1[0] - a[0], a1[1] - a[1], a1[2] - a[2]]);
        assert!((v10 - 10.0).abs() < 1e-4);
        assert_eq!(r622gs_41cce0(v10, 4.5, table18), 8);

        assert_eq!(r622gs_41cce0(-3.0, 4.5, table18), 6);
        assert_eq!(r622gs_41cce0(30.0, 4.5, table18), 13);
        assert_eq!(r622gs_41cce0(100.0, 4.5, table18), 13);
        assert_eq!(r622gs_41cce0(-35.0, 4.5, table18), 0);
        assert_eq!(
            r622gs_41cce0(10.0, 4.0, f32::from_bits(R622GS_5CCF50_16)),
            9
        );
    }

    fn walk_color(count: u32) -> (usize, usize) {
        let mut a = 1usize; // 4323A0 / 432510 on 64F194
        let mut c = 0usize;
        for _ in 0..=count {
            a += 3; // v3+0x564, v3+0x56c, v3+0x574
            c += 1; // 432230 / 432480 on v3[22], v3[29]
        }
        (a, c)
    }

    fn scale_channel(c: u8, p: u32) -> u8 {
        if p == 100 {
            c
        } else if p <= 100 {
            (p * c as u32 / 100) as u8
        } else {
            (c as u32 + (255 - c as u32) * (p - 100) / 100) as u8
        }
    }

    fn pass_432230(pixel: u32, pal: [u32; 3]) -> u32 {
        let a = pixel & 0xFF00_0000;
        let r = scale_channel(((pixel >> 16) & 0xFF) as u8, pal[0]);
        let g = scale_channel(((pixel >> 8) & 0xFF) as u8, pal[1]);
        let b = scale_channel((pixel & 0xFF) as u8, pal[2]);
        a | ((r as u32) << 16) | ((g as u32) << 8) | b as u32
    }

    fn pass_432480(pixel: u32) -> u32 {
        let r = (pixel >> 16) & 0xFF;
        let g = (pixel >> 8) & 0xFF;
        let b = pixel & 0xFF;
        let v = (r + g + b) / 3;
        0xFF00_0000 | (v << 16) | (v << 8) | v
    }

    #[test]
    fn r622gs_4323f0_flushes_136_records_and_palette_pass() {
        assert_eq!(R622GS_COLOR_RECORDS, [135, 135, 135, 135, 135, 0, 135]);
        assert_eq!(R622GS_COLOR_64F194_COUNT[5], 0);
        for i in 0..7 {
            assert_eq!(R622GS_COLOR_64F194_PTR[i] == 0, i == 5);
            assert_eq!(R622GS_COLOR_REC0_MAIN_PTR[i] == 0, i == 5);
        }
        assert_eq!(R622GS_COLOR_REC0_MAIN_COUNT, 399);
        assert_eq!(R622GS_COLOR_MAIN_COUNT_SUM, 36100);
        assert_eq!(R622GS_COLOR_MAIN_NONZERO_PTRS, 136);
        assert_eq!(R622GS_COLOR_SUB_COUNT_SUM, [88, 0, 206]);
        assert_eq!(R622GS_COLOR_REC0_PIXEL, 0xFF41_4683);
        assert_eq!(R622GS_COLOR_PALETTE, [[100u32; 3]; 7]);

        let (a, c) = walk_color(135);
        assert_eq!((a, c), (409, 136));
        assert_eq!(walk_color(0), (4, 1));

        let code = R622GS_CODE[6];
        assert_eq!(find(code, &[0xB8, 0x94, 0xF1, 0x64, 0x00]), Some(0x07));
        assert_eq!(
            find(code, &[0x3B, 0x05, 0x9C, 0x5B, 0x65, 0x00]),
            Some(0x21)
        );
        assert_eq!(find(code, &[0x05, 0x64, 0x05, 0x00, 0x00]), Some(0x4C));
        assert_eq!(find(code, &[0x05, 0x6C, 0x05, 0x00, 0x00]), Some(0x59));
        assert_eq!(find(code, &[0x05, 0x74, 0x05, 0x00, 0x00]), Some(0x66));
        assert_eq!(
            find(
                code,
                &[0x8B, 0x50, 0x74, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x58]
            ),
            Some(0x73)
        );

        assert_eq!(
            pass_432230(R622GS_COLOR_REC0_PIXEL, [100, 100, 100]),
            0xFF41_4683
        );
        for row in R622GS_COLOR_SCALED {
            let pal = [row[0], row[1], row[2]];
            assert_eq!(pass_432230(R622GS_COLOR_REC0_PIXEL, pal), row[3], "{pal:?}");
        }
        assert_eq!(pass_432230(0xFF00_0000, [50, 150, 75]), 0xFF00_7F00);
    }

    #[test]
    fn r622gs_432560_walks_136_records_and_grayscale_pass() {
        assert_eq!(R622GS_COLOR_RECORDS[0], 135);
        let (a, c) = walk_color(R622GS_COLOR_RECORDS[0]);
        assert_eq!((a, c), (409, 136));
        let code = R622GS_CODE[7];
        assert_eq!(find(code, &[0xB8, 0x94, 0xF1, 0x64, 0x00]), Some(0x07));
        assert_eq!(find(code, &[0xE8, 0x9F, 0xFE, 0xFF, 0xFF]), Some(0x7C));
        assert_eq!(call_target(code, R622GS_EAS[7], 0x51), Some(0x0043_2510));
        assert_eq!(call_target(code, R622GS_EAS[7], 0x7C), Some(0x0043_2480));
        assert_eq!(pass_432480(R622GS_COLOR_REC0_PIXEL), R622GS_COLOR_GRAY);
        assert_eq!(pass_432480(0xFF41_4683), 0xFF58_5858);
        assert_eq!(pass_432480(0x0010_2030), 0xFF20_2020);
        assert_eq!(pass_432480(0x0000_0000), 0xFF00_0000);
    }

    fn run488850(alloc_ok: bool, head: &mut Option<usize>, nodes: &mut Vec<Option<usize>>) -> i32 {
        let new = if alloc_ok {
            let i = nodes.len();
            nodes.push(None);
            Some(i)
        } else {
            None
        };
        let Some(new) = new else {
            return 0;
        };
        match *head {
            None => *head = Some(new),
            Some(mut cur) => {
                while let Some(next) = nodes[cur] {
                    cur = next;
                }
                nodes[cur] = Some(new);
            }
        }
        1
    }

    #[test]
    fn r622gs_488850_allocates_28_byte_node_and_appends_to_d8_chain() {
        assert_eq!(R622GS_488850_TAG_BYTE0, [0u8; 7]);
        assert_eq!(R622GS_488850_NODE_BYTES, 28);
        assert_eq!(R622GS_488850_BUCKET, 16);
        assert_eq!(R622GS_488850_HEAD_OFFSET, 216);
        let code = R622GS_CODE[8];
        assert_eq!(find(code, &[0xBB, 0x10, 0x00, 0x00, 0x00]), Some(0x0B));
        assert_eq!(find(code, &[0xBA, 0x1C, 0x00, 0x00, 0x00]), Some(0x10));
        assert_eq!(find(code, &[0xB8, 0x44, 0x66, 0x59, 0x00]), Some(0x15));
        assert_eq!(find(code, &[0xBB, 0x1C, 0x00, 0x00, 0x00]), Some(0x2F));
        assert_eq!(
            find(code, &[0x8B, 0x80, 0xD8, 0x00, 0x00, 0x00]),
            Some(0x46)
        );
        assert_eq!(
            find(code, &[0x89, 0x82, 0xD8, 0x00, 0x00, 0x00]),
            Some(0x5B)
        );
        assert_eq!(find(code, &[0x83, 0x38, 0x00]), Some(0x66));
        assert_eq!(find(code, &[0x8B, 0x00]), Some(0x6E));

        let mut head = None;
        let mut nodes = Vec::new();
        assert_eq!(run488850(false, &mut head, &mut nodes), 0);
        assert_eq!(head, None);
        assert_eq!(run488850(true, &mut head, &mut nodes), 1);
        assert_eq!(head, Some(0));
        assert_eq!(nodes, vec![None]);

        let mut head = Some(0);
        let mut nodes = vec![Some(1), Some(2), None];
        assert_eq!(run488850(true, &mut head, &mut nodes), 1);
        assert_eq!(head, Some(0));
        assert_eq!(nodes, vec![Some(1), Some(2), Some(3), None]);
        let mut cur = head.unwrap();
        let mut depth = 1;
        while let Some(n) = nodes[cur] {
            cur = n;
            depth += 1;
        }
        assert_eq!((cur, depth), (3, 4));
    }

    fn classify530120(words: &[u16], rows: usize, cols: usize) -> i32 {
        let mut seen_zero = false;
        let mut idx = 0usize;
        for _ in 0..rows {
            for _ in 0..cols {
                let class = words[idx] & 0xF000;
                idx += 1;
                if class == 0xF000 {
                    continue;
                }
                if class != 0 {
                    return 2;
                }
                seen_zero = true;
            }
        }
        if seen_zero {
            1
        } else {
            0
        }
    }

    #[test]
    fn r622gs_530120_classifies_f000_and_zero_attribute_nibbles() {
        assert_eq!(R622GS_530120_MASK, 0xF000);
        assert_eq!(R622GS_530120_SKIP, 0xF000);
        assert_eq!(R622GS_530120_FREE, 0x0000);
        let code = R622GS_CODE[9];
        assert_eq!(find(code, &[0x30, 0xC0]), Some(0x51));
        assert_eq!(find(code, &[0x80, 0xE4, 0xF0]), Some(0x53));
        assert_eq!(find(code, &[0x25, 0xFF, 0xFF, 0x00, 0x00]), Some(0x56));
        assert_eq!(
            find(code, &[0x81, 0x7D, 0xFC, 0x00, 0xF0, 0x00, 0x00]),
            Some(0x5E)
        );
        assert_eq!(find(code, &[0x83, 0x7D, 0xFC, 0x00]), Some(0x67));
        assert_eq!(find(code, &[0xB8, 0x02, 0x00, 0x00, 0x00]), Some(0x6D));
        assert_eq!(
            find(code, &[0x81, 0x7D, 0xFC, 0x00, 0xF0, 0x00, 0x00]),
            Some(0x5E)
        );

        let w = |x: u16| x & R622GS_530120_MASK;
        assert_eq!(w(0xF123), 0xF000);
        assert_eq!(w(0x0FFF), 0);
        assert_eq!(w(0xE000), 0xE000);
        assert_eq!(classify530120(&[0xF000; 6], 2, 3), 0);
        assert_eq!(classify530120(&[0xF000, 0x0000, 0xF000, 0xF000], 2, 2), 1);
        assert_eq!(classify530120(&[0x0000, 0x1000, 0xF000], 1, 3), 2);
        assert_eq!(classify530120(&[0x1000, 0x0000], 1, 2), 2);
        assert_eq!(classify530120(&[0x4000], 1, 1), 2);
        assert_eq!(classify530120(&[0xE000], 1, 1), 2);
        assert_eq!(classify530120(&[], 0, 3), 0);
        assert_eq!(classify530120(&[], 2, 0), 0);
    }

    #[derive(Clone)]
    struct Cord566 {
        ptr: u32,
        typ: u8,
        count: u16,
        flag8: u8,
        /// fields at obj+0x14 when typ==4 else obj+0x0c
        fields: Vec<u32>,
    }

    fn run566850(a1: i32, a2: i32, entries: &mut [Cord566], calls: &mut Vec<u32>) -> i32 {
        if !(0..0x40).contains(&a1) {
            return -8;
        }
        if a1 as usize >= entries.len() {
            return -8;
        }
        let e = &mut entries[a1 as usize];
        if e.ptr == 0 {
            return -8;
        }
        if e.flag8 != 0 {
            return -18;
        }
        if a2 < 0 || a2 as u32 >= e.count as u32 {
            return -8;
        }
        let v7 = e.fields[a2 as usize];
        if v7 == 0 {
            return -8;
        }
        calls.push(v7);
        e.fields[a2 as usize] = 0;
        0
    }

    #[test]
    fn r622gs_566850_releases_indexed_entry_field_and_clears() {
        assert_eq!(R622GS_566850_DESC_PTR[0], 0x0634_EA28);
        assert_eq!(R622GS_566850_TYPE, [4, 4, 4, 2, 2, 4, 2, 2]);
        assert_eq!(R622GS_566850_COUNT, [84, 4, 128, 4, 58, 70, 8, 75]);
        assert_eq!(R622GS_566850_FLAG8, [0u8; 8]);
        assert_eq!(R622GS_566850_DIALOG_PTR0, 0x0687_14C8);
        assert_eq!(R622GS_566850_DIALOG_COUNT0, 38);
        let code = R622GS_CODE[10];
        assert_eq!(
            find(code, &[0x8B, 0x0C, 0x85, 0x38, 0x00, 0x9F, 0x00]),
            Some(0x0E)
        );
        assert_eq!(find(code, &[0x80, 0xFC, 0x04]), Some(0x1A));
        assert_eq!(find(code, &[0x66, 0x8B, 0x41, 0x06]), Some(0x30));
        assert_eq!(find(code, &[0x80, 0x79, 0x04, 0x04]), Some(0x3F));
        assert_eq!(find(code, &[0x8B, 0x44, 0x03, 0x14]), Some(0x45));
        assert_eq!(find(code, &[0x8B, 0x44, 0x01, 0x0C]), Some(0x74));
        assert_eq!(find(code, &[0xB8, 0xF8, 0xFF, 0xFF, 0xFF]), Some(0x6B));
        assert_eq!(
            find(code, &[0xC7, 0x44, 0x1E, 0x14, 0, 0, 0, 0]),
            Some(0x5D)
        );
        assert_eq!(
            find(code, &[0xC7, 0x44, 0x31, 0x0C, 0, 0, 0, 0]),
            Some(0x7A)
        );

        let mk = |ptr: u32, typ: u8, count: u16, fields: Vec<u32>| Cord566 {
            ptr,
            typ,
            count,
            flag8: 0,
            fields,
        };
        let mut e0 = vec![0u32; 84];
        e0[2] = R622GS_566850_E0_F2;
        e0[3] = R622GS_566850_E0_F3;
        e0[83] = R622GS_566850_E0_F83;
        let mut entries = vec![
            mk(R622GS_566850_DESC_PTR[0], 4, 84, e0),
            mk(
                R622GS_566850_DESC_PTR[1],
                4,
                4,
                vec![0x63EE_ED4, 0, 0, 0x63EE_F08],
            ),
            mk(0, 0, 0, vec![]),
            mk(
                R622GS_566850_DESC_PTR[3],
                2,
                4,
                vec![R622GS_566850_E3_F0, 0x6529_9290, 0x6529_92AC, 0x6529_92C8],
            ),
        ];
        let mut calls = Vec::new();
        assert_eq!(run566850(0, 2, &mut entries, &mut calls), 0);
        assert_eq!(calls, vec![R622GS_566850_E0_F2]);
        assert_eq!(entries[0].fields[2], 0);
        assert_eq!(run566850(0, 2, &mut entries, &mut calls), -8);
        assert_eq!(run566850(0, 83, &mut entries, &mut calls), 0);
        assert_eq!(calls.last(), Some(&R622GS_566850_E0_F83));
        assert_eq!(run566850(0, 84, &mut entries, &mut calls), -8);
        assert_eq!(run566850(0, -1, &mut entries, &mut calls), -8);
        assert_eq!(run566850(0, 0, &mut entries, &mut calls), -8);
        assert_eq!(run566850(8, 0, &mut entries, &mut calls), -8);
        assert_eq!(run566850(0x40, 0, &mut entries, &mut calls), -8);
        assert_eq!(run566850(3, 0, &mut entries, &mut calls), 0);
        assert_eq!(calls.last(), Some(&R622GS_566850_E3_F0));
        assert_eq!(run566850(3, 4, &mut entries, &mut calls), -8);
        entries[1].flag8 = 1;
        assert_eq!(run566850(1, 0, &mut entries, &mut calls), -18);
        entries[1].flag8 = 0;
        entries[1].ptr = 0;
        assert_eq!(run566850(1, 0, &mut entries, &mut calls), -8);
    }

    fn scan_pipe(s: &[u8]) -> Option<usize> {
        // Byte-pair unrolled `while *v3 != '|'` loop -> first '|' before NUL.
        s.iter().take_while(|&&b| b != 0).position(|&b| b == b'|')
    }

    fn resolve_drive(a1: Option<&str>, api: &mut dyn FnMut(&str) -> (usize, String)) -> u8 {
        let path = a1.unwrap_or(".");
        if scan_pipe(path.as_bytes()).is_some() {
            return 0;
        }
        let (len, buf) = api(path);
        let up = buf.to_ascii_uppercase();
        let b = up.as_bytes();
        if len <= 1 || b.get(1) != Some(&b':') {
            0
        } else {
            b[0]
        }
    }

    #[test]
    fn r622gs_566c50_pipe_scan_default_path_and_drive_letter() {
        assert_eq!(R622GS_566C50_DEFAULT_U32, 0x2E);
        assert_eq!(R622GS_566C50_BUF_CAP, 0x105);
        assert_eq!(R622GS_566C50_IAT_FULLPATH[..5], [0x761A_3630; 5]);
        assert_eq!(R622GS_566C50_IAT_FULLPATH[5..], [0x7673_3630; 2]);
        assert_eq!(R622GS_566C50_IAT_UPPER[..5], [0x7641_CD70; 5]);
        assert_eq!(R622GS_566C50_IAT_UPPER[5..], [0x7765_CD70; 2]);
        let code = R622GS_CODE[11];
        assert_eq!(find(code, &[0xB2, 0x7C]), Some(0x0B));
        assert_eq!(find(code, &[0x3A, 0xC2]), Some(0x11));
        assert_eq!(find(code, &[0x3C, 0x00]), Some(0x15));
        assert_eq!(find(code, &[0xB9, 0x64, 0xAA, 0x5A, 0x00]), Some(0x36));
        assert_eq!(find(code, &[0x68, 0x05, 0x01, 0x00, 0x00]), Some(0x48));
        assert_eq!(
            find(code, &[0x2E, 0xFF, 0x15, 0x6C, 0xF5, 0x58, 0x00]),
            Some(0x4E)
        );
        assert_eq!(
            find(code, &[0x2E, 0xFF, 0x15, 0x5C, 0xF7, 0x58, 0x00]),
            Some(0x5A)
        );
        assert_eq!(find(code, &[0x80, 0x7C, 0x24, 0x01, 0x3A]), Some(0x66));
        assert_eq!(find(code, &[0x8A, 0x04, 0x24]), Some(0x6F));
        assert_eq!(find(code, &[0x83, 0xFE, 0x01]), Some(0x61));

        assert_eq!(scan_pipe(b"abc|def"), Some(3));
        assert_eq!(scan_pipe(b"|"), Some(0));
        assert_eq!(scan_pipe(b"abc\0|def"), None);
        assert_eq!(scan_pipe(b"abc"), None);

        let mut seen = Vec::new();
        {
            let mut api = |p: &str| {
                seen.push(p.to_string());
                (7usize, p.to_ascii_lowercase())
            };
            assert_eq!(resolve_drive(Some("C:\\FOO"), &mut api), b'C');
            assert_eq!(resolve_drive(Some("z:/bar"), &mut api), b'Z');
            assert_eq!(resolve_drive(Some("x|y"), &mut api), 0);
            assert_eq!(resolve_drive(None, &mut api), 0); // "." has no drive colon
        }
        assert_eq!(seen.len(), 3);
        assert_eq!(seen.last().map(String::as_str), Some("."));
        let mut short = |_: &str| (1usize, "C".to_string());
        assert_eq!(resolve_drive(Some("C"), &mut short), 0);
        let mut nocolon = |_: &str| (6usize, "C\\foo".to_string());
        assert_eq!(resolve_drive(Some("C\\foo"), &mut nocolon), 0);
    }

    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Slot42 {
        FixedA,
        FixedB,
        Indexed(u32),
    }

    fn slot_of(a1: u32) -> Slot42 {
        match a1 {
            4 => Slot42::FixedA,
            5 => Slot42::FixedB,
            _ => Slot42::Indexed(2 * a1),
        }
    }

    fn bank_result(enabled: u32, bank: u32) -> i32 {
        if enabled == 0 {
            -1
        } else if bank == 0xFFFF_FFFF {
            0
        } else {
            0x100 // any sub_54B2D0 result; not reachable with the dumped bank=-1
        }
    }

    #[test]
    fn r622gs_42ea40_marks_request_and_writes_slot_by_index() {
        assert_eq!(R622GS_42EA40_FLAGS, [0u32; 8]);
        assert_eq!(R622GS_42EA40_BANK, [0xFFFF_FFFF; 7]);
        assert_eq!(
            R622GS_42EA40_SLOTS,
            [
                0xFFFF_FFFF,
                0xFFFF_FFFF,
                0xFFFF_FFFF,
                0xFFFF_FFFF,
                0xFFFF_FFFF,
                0,
                0xFFFF_FFFF
            ]
        );
        assert_eq!(R622GS_42EA40_5AEBF4, [1u32; 7]);
        assert_eq!(R622GS_42EA40_5CF0BC, [5, 5, 5, 5, 5, 0xFFFF_FFFF, 5]);
        let code = R622GS_CODE[12];
        assert_eq!(
            find(
                code,
                &[0xC7, 0x04, 0x85, 0x60, 0xF3, 0x5C, 0x00, 1, 0, 0, 0]
            ),
            Some(0x0F)
        );
        assert_eq!(find(code, &[0x83, 0x7D, 0xFC, 0x04]), Some(0x1A));
        assert_eq!(find(code, &[0x83, 0x7D, 0xFC, 0x05]), Some(0x3C));
        assert_eq!(find(code, &[0x6A, 0x40]), Some(0x20));
        assert_eq!(find(code, &[0xBA, 0x09, 0x00, 0x00, 0x00]), Some(0x22));
        assert_eq!(find(code, &[0xA1, 0xD4, 0xF0, 0x5C, 0x00]), Some(0x27));
        assert_eq!(find(code, &[0xA3, 0x74, 0xF2, 0x5C, 0x00]), Some(0x35));
        assert_eq!(find(code, &[0xA3, 0x7C, 0xF2, 0x5C, 0x00]), Some(0x57));
        assert_eq!(
            find(code, &[0x89, 0x04, 0xD5, 0xCC, 0xF2, 0x5C, 0x00]),
            Some(0x7B)
        );

        assert_eq!(slot_of(4), Slot42::FixedA);
        assert_eq!(slot_of(5), Slot42::FixedB);
        assert_eq!(slot_of(0), Slot42::Indexed(0));
        assert_eq!(slot_of(1), Slot42::Indexed(2));
        assert_eq!(slot_of(3), Slot42::Indexed(6));

        assert_eq!(bank_result(1, 0xFFFF_FFFF), 0);
        assert_eq!(bank_result(0, 0xFFFF_FFFF), -1);
        // Applying a1=4 under dump state sets flag[4] and writes 0 to FixedA only.
        let mut flags = R622GS_42EA40_FLAGS;
        flags[4] = 1;
        assert_eq!(flags, [0, 0, 0, 0, 1, 0, 0, 0]);
        let written = bank_result(R622GS_42EA40_5AEBF4[0], R622GS_42EA40_BANK[0]);
        assert_eq!(written, 0); // dialog already shows these three slots as 0.
    }

    fn run44fee0(
        a1: i32,
        a2: u32,
        ids: &[u32],
        tags_equal: bool,
        payload: u32,
        mismatch: &mut u32,
    ) -> Option<[u32; 42]> {
        if a1 != 1 {
            return None;
        }
        if !tags_equal {
            *mismatch += 1;
            return None;
        }
        for (i, &id) in ids.iter().enumerate().take(60) {
            if id == a2 {
                let mut out = [0xFFFF_FFFFu32; 42];
                let _ = i;
                out[0] = payload; // record 0 payload head, 0xA8 bytes copied from +4
                return Some(out);
            }
        }
        None
    }

    #[test]
    fn r622gs_44fee0_tag_match_scans_60_ids_and_copies_168_bytes() {
        assert_eq!(R622GS_44FEE0_TAGS, [1u32; 7]);
        assert_eq!(R622GS_44FEE0_IDS, [0xFFFF_FFFFu32; 60]);
        assert_eq!(R622GS_44FEE0_RECORDS, 60);
        assert_eq!(R622GS_44FEE0_STRIDE, 172);
        assert_eq!(R622GS_44FEE0_COPY, 168);
        let code = R622GS_CODE[13];
        assert_eq!(find(code, &[0x83, 0x7D, 0xF0, 0x01]), Some(0x12));
        assert_eq!(
            find(code, &[0x8B, 0x0D, 0x80, 0x4B, 0x7C, 0x00]),
            Some(0x18)
        );
        assert_eq!(
            find(code, &[0x3B, 0x0D, 0x74, 0xBE, 0x67, 0x00]),
            Some(0x1E)
        );
        assert_eq!(find(code, &[0x83, 0x7D, 0xFC, 0x3C]), Some(0x3A));
        assert_eq!(
            find(code, &[0x69, 0x45, 0xFC, 0xAC, 0x00, 0x00, 0x00]),
            Some(0x40)
        );
        assert_eq!(find(code, &[0xB9, 0xA8, 0x00, 0x00, 0x00]), Some(0x64));
        assert_eq!(find(code, &[0xF2, 0xA5]), Some(0x6F));
        assert_eq!(call_target(code, R622GS_EAS[13], 0x26), Some(0x0045_00D0));

        let mut mismatch = 0u32;
        assert_eq!(
            run44fee0(
                1,
                0xFFFF_FFFF,
                &R622GS_44FEE0_IDS,
                true,
                R622GS_44FEE0_PAYLOAD_HEAD,
                &mut mismatch
            ),
            Some({
                let mut out = [0xFFFF_FFFFu32; 42];
                out[0] = 1;
                out
            })
        );
        assert_eq!(mismatch, 0);
        assert_eq!(
            run44fee0(1, 2, &R622GS_44FEE0_IDS, true, 1, &mut mismatch),
            None
        );
        assert_eq!(
            run44fee0(2, 0xFFFF_FFFF, &R622GS_44FEE0_IDS, true, 1, &mut mismatch),
            None
        );
        assert_eq!(
            run44fee0(1, 0xFFFF_FFFF, &R622GS_44FEE0_IDS, false, 1, &mut mismatch),
            None
        );
        assert_eq!(mismatch, 1);
    }
}
