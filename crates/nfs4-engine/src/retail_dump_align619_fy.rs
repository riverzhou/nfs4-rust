//! Round 619 Batch FY -- dump-numeric alignment of 14 functions (87-88 B).
//!
//! Every code byte, direct `call rel32` target and immediate quoted below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! Global/table values quoted in the tests were read through the same kit.
//! No image or perceptual metric is involved.

#![allow(dead_code)]

/// Dump order used by every `R619FY_*` per-dump array.
pub const R619FY_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R619FY_NAMES: [&str; 14] = [
    "sub_494F10",
    "sub_4B2230",
    "sub_55A520",
    "sub_579DA0",
    "sub_410B10",
    "sub_418D60",
    "sub_4A76A0",
    "sub_4CA2F0",
    "sub_5452C1",
    "sub_54B950",
    "sub_54C190",
    "sub_55E890",
    "sub_568500",
    "sub_580440",
];

pub const R619FY_EAS: [u32; 14] = [
    0x0049_4F10,
    0x004B_2230,
    0x0055_A520,
    0x0057_9DA0,
    0x0041_0B10,
    0x0041_8D60,
    0x004A_76A0,
    0x004C_A2F0,
    0x0054_52C1,
    0x0054_B950,
    0x0054_C190,
    0x0055_E890,
    0x0056_8500,
    0x0058_0440,
];

pub const R619FY_SIZES: [u16; 14] = [87, 87, 87, 87, 88, 88, 88, 88, 88, 88, 88, 88, 88, 88];

pub const R619FY_CODE_SHA256: [&str; 14] = [
    "995be177b23a72b1837e8ed38bf5800653680e123fe435e6db0806694cb1cd90",
    "ee76474ed8d29c7f533046602c00c5e194af9d86d0d181cd412d9ac0fcba94e2",
    "cf57ed5e55b73e114b466840c99b94d0848fa93e04a807b7039dc2afceb5830e",
    "aa19369a330dcc724916cd5ac3d93eb75957790e70ef8bf0b503e0897fbb263f",
    "cbe54e4e0640e1f651d84b43979eed50ebd13fdf58e73b1be71b26b10dab55f4",
    "e0d01faac7990cf170cd2203cf1ad1995e02decac272e32f211d98a6ff4b9762",
    "82ee45412efd14b7d0dc804dec8023590080f6ae01af92a88e3eab07a514369c",
    "e2ef3b3994ae1158d11fc022fc874a16347bc69519302968978d23a5fe963662",
    "a2aa1b361729e63765b9f85b8b95ce6d7b6ebbb42daf9bd25bd815d4b2b70b47",
    "fd76d2e79bde7ace8290d55c3e612c7438ec41125f3bb18c529808dbb1f1808c",
    "38c4e57919b32fcd38b48a4a2df51eec1a9bd0a5f0e6878b5cc49bc1ea1f2a99",
    "6425a783eb543fcf3b2ffe395f78eb2c0599557d7c51b7c956dbe3663f7b09e8",
    "fb8a03246cf577615604654c32c9fd92839761a4d7899c87466f2df71d7464b4",
    "0866b5e976b839d26d35a2671a16e28668a94ee0fa947781e91996d436290659",
];

pub const R619FY_CODE_FNV64: [u64; 14] = [
    0xE2EC_13D6_99DD_6D26,
    0x7D74_90A9_34E9_3666,
    0x9567_8356_DAE4_C915,
    0x8D85_27C9_28E5_E1E7,
    0xA7BB_88EA_5FFA_F547,
    0xF50B_1E6E_C7DD_6525,
    0xA0A5_429E_2C47_BC3B,
    0x8106_D3D3_BCD7_BFE6,
    0xFC4C_820E_A62F_B44A,
    0xF72D_661C_2CB8_F3FB,
    0x4205_B532_0B71_2E06,
    0x4169_1DF2_29DF_4350,
    0x1B80_54C6_D187_F4F1,
    0x4F96_6776_A53B_F31A,
];

pub const R619FY_CODE: [&[u8]; 14] = [
    &[
        0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xE8, 0x3E,
        0xF9, 0xFF, 0xFF, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x74, 0x34, 0x8B, 0x45, 0xF8,
        0x83, 0x38, 0x00, 0x74, 0x2C, 0xA1, 0x54, 0x6D, 0x9E, 0x00, 0xA8, 0x03, 0x75, 0x23, 0xB9,
        0x11, 0x00, 0x00, 0x00, 0x8B, 0x7D, 0xFC, 0x8B, 0x75, 0xF8, 0xF3, 0xA5, 0xA1, 0x54, 0x6D,
        0x9E, 0x00, 0x8B, 0x55, 0xFC, 0x89, 0x42, 0x40, 0x8B, 0x45, 0xFC, 0x8B, 0x10, 0x8B, 0x45,
        0xFC, 0x89, 0x50, 0x3C, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x0C, 0x01, 0x00, 0x00, 0xE8, 0x11, 0x7E, 0xFF, 0xFF,
        0x85, 0xC0, 0x74, 0x3F, 0x8B, 0x15, 0x00, 0x1A, 0x74, 0x00, 0xA1, 0x30, 0xB8, 0x72, 0x00,
        0x39, 0xD0, 0x74, 0x30, 0xA3, 0x2C, 0xB8, 0x72, 0x00, 0xA3, 0x00, 0x1A, 0x74, 0x00, 0xE8,
        0xBF, 0x04, 0xFC, 0xFF, 0x89, 0x45, 0xF8, 0x8D, 0x95, 0xF4, 0xFE, 0xFF, 0xFF, 0xA1, 0x2C,
        0xB8, 0x72, 0x00, 0xE8, 0xDC, 0xF6, 0xFE, 0xFF, 0x89, 0x45, 0xFC, 0x8D, 0x85, 0xF4, 0xFE,
        0xFF, 0xFF, 0xE8, 0x1E, 0xF8, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x8A, 0x10, 0xFE, 0xC2, 0x81, 0xE2, 0xFF, 0x00, 0x00, 0x00, 0xF6, 0x82,
        0x80, 0x41, 0x5C, 0x00, 0x02, 0x74, 0x03, 0x40, 0xEB, 0xEA, 0x8A, 0x08, 0x80, 0xF9, 0x2B,
        0x74, 0x05, 0x80, 0xF9, 0x2D, 0x75, 0x01, 0x40, 0x31, 0xD2, 0x8A, 0x18, 0xFE, 0xC3, 0x81,
        0xE3, 0xFF, 0x00, 0x00, 0x00, 0xF6, 0x83, 0x80, 0x41, 0x5C, 0x00, 0x20, 0x74, 0x0F, 0x6B,
        0xD2, 0x0A, 0x31, 0xDB, 0x8A, 0x18, 0x01, 0xDA, 0x40, 0x83, 0xEA, 0x30, 0xEB, 0xDE, 0x80,
        0xF9, 0x2D, 0x75, 0x02, 0xF7, 0xDA, 0x89, 0xD0, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0x83, 0xEC, 0x08, 0x89, 0xC1, 0x89, 0xD7, 0x89, 0xDE, 0x8D, 0x5C, 0x24,
        0x04, 0x89, 0xE2, 0xC1, 0xF8, 0x06, 0x83, 0xE1, 0x3F, 0xE8, 0x33, 0xFF, 0xFF, 0xFF, 0x69,
        0xC1, 0x7E, 0x48, 0x06, 0x00, 0x8B, 0x4C, 0x24, 0x04, 0xC1, 0xF8, 0x09, 0xC1, 0xF9, 0x02,
        0x0F, 0xAF, 0xC8, 0x8B, 0x14, 0x24, 0xC1, 0xF9, 0x15, 0x01, 0xCA, 0x89, 0x17, 0x8B, 0x14,
        0x24, 0x89, 0xC1, 0xC1, 0xFA, 0x02, 0x0F, 0xAF, 0xCA, 0x8B, 0x44, 0x24, 0x04, 0xC1, 0xF9,
        0x15, 0x29, 0xC8, 0x89, 0x06, 0x83, 0xC4, 0x08, 0x5F, 0x5E, 0x59, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B,
        0x15, 0xF0, 0x4C, 0x7C, 0x00, 0xC7, 0x80, 0x04, 0x08, 0x00, 0x00, 0x49, 0xEE, 0xA0, 0x41,
        0x85, 0xD2, 0x74, 0x12, 0x8B, 0x45, 0xFC, 0x8A, 0x90, 0x07, 0x08, 0x00, 0x00, 0x80, 0xF2,
        0x80, 0x88, 0x90, 0x07, 0x08, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xF6, 0x80, 0xA9, 0x05, 0x00,
        0x00, 0x02, 0x74, 0x12, 0x8B, 0x45, 0xFC, 0x8A, 0x98, 0x07, 0x08, 0x00, 0x00, 0x80, 0xF3,
        0x80, 0x88, 0x98, 0x07, 0x08, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x31, 0xD2, 0x89, 0x55, 0xFC, 0x89, 0x55, 0xF8,
        0xEB, 0x0C, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x8B,
        0x45, 0xF8, 0x3B, 0x05, 0x78, 0x1A, 0x66, 0x00, 0x7D, 0x28, 0x8B, 0x45, 0xF8, 0x8B, 0x04,
        0x85, 0x08, 0x1C, 0x66, 0x00, 0xF6, 0x80, 0xA8, 0x05, 0x00, 0x00, 0x04, 0x75, 0xDC, 0x8B,
        0x45, 0xF8, 0x8B, 0x04, 0x85, 0x08, 0x1C, 0x66, 0x00, 0x83, 0xB8, 0x84, 0x06, 0x00, 0x00,
        0x04, 0x74, 0xC3, 0xEB, 0xC7, 0x8B, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF4, 0x8B,
        0x50, 0x68, 0xC1, 0xE2, 0x04, 0x8B, 0x45, 0xF4, 0x8B, 0x40, 0x24, 0xC1, 0xF8, 0x10, 0x01,
        0xD0, 0x83, 0xC0, 0x10, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xF4, 0x8B, 0x50, 0x28, 0xC1, 0xFA,
        0x10, 0x89, 0xD0, 0xC1, 0xFA, 0x1F, 0x2B, 0xC2, 0xD1, 0xF8, 0x8B, 0x55, 0xF4, 0x8B, 0x52,
        0x26, 0xC1, 0xFA, 0x10, 0x01, 0xC2, 0x89, 0x55, 0xF8, 0x8B, 0x5D, 0xFC, 0x8B, 0x55, 0xF8,
        0x31, 0xC0, 0xE8, 0x1E, 0x50, 0x04, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0xB9, 0xB8, 0x54,
        0x7C, 0x00, 0xBB, 0xC0, 0x54, 0x7C, 0x00, 0xBA, 0xB4, 0x54, 0x7C, 0x00, 0xB8, 0xBC, 0x54,
        0x7C, 0x00, 0xE8, 0x6B, 0xFD, 0x04, 0x00, 0xA1, 0xBC, 0x54, 0x7C, 0x00, 0x8B, 0x15, 0xC0,
        0x54, 0x7C, 0x00, 0x8B, 0x0D, 0xB8, 0x54, 0x7C, 0x00, 0x01, 0xC2, 0x03, 0x0D, 0xB4, 0x54,
        0x7C, 0x00, 0x89, 0x15, 0xC0, 0x54, 0x7C, 0x00, 0x89, 0x0D, 0xB8, 0x54, 0x7C, 0x00, 0x8B,
        0x45, 0xFC, 0x83, 0x45, 0xFC, 0x68, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x0C, 0x00, 0x00, 0x00, 0xC7,
        0x45, 0xF8, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0x50, 0xB8, 0x1D, 0x9E, 0x5A, 0x00,
        0x50, 0xB8, 0x14, 0x6A, 0x9E, 0x00, 0x50, 0xE8, 0x95, 0x0B, 0x00, 0x00, 0x83, 0xC4, 0x0C,
        0xBA, 0x26, 0x9E, 0x5A, 0x00, 0xB8, 0x14, 0x6A, 0x9E, 0x00, 0xE8, 0x1B, 0x0E, 0x00, 0x00,
        0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x75, 0x02, 0xEB, 0x08, 0x8B, 0x45, 0xF8, 0xFF,
        0x45, 0xF8, 0xEB, 0xC6, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x89, 0xC3, 0x31, 0xC0, 0x31, 0xD2, 0x8B, 0x0D, 0x72, 0xF3, 0x9E, 0x00,
        0xC1, 0xF9, 0x18, 0x39, 0xC8, 0x0F, 0x8D, 0x0B, 0xFF, 0xFF, 0xFF, 0x3B, 0x9A, 0x88, 0xF3,
        0x9E, 0x00, 0x74, 0x06, 0x83, 0xC2, 0x04, 0x40, 0xEB, 0xE1, 0xFE, 0x0D, 0x75, 0xF3, 0x9E,
        0x00, 0x8D, 0x14, 0x85, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x0D, 0x72, 0xF3, 0x9E, 0x00, 0xC1,
        0xF9, 0x18, 0x39, 0xC8, 0x0F, 0x8D, 0xDF, 0xFE, 0xFF, 0xFF, 0x83, 0xC2, 0x04, 0x8B, 0x8A,
        0x88, 0xF3, 0x9E, 0x00, 0x40, 0x89, 0x8A, 0x84, 0xF3, 0x9E, 0x00, 0xEB, 0xDD,
    ],
    &[
        0x51, 0x52, 0x89, 0xC1, 0xE8, 0x07, 0xFC, 0xFF, 0xFF, 0x31, 0xD2, 0x83, 0xF8, 0x01, 0x72,
        0x07, 0x76, 0x0A, 0x83, 0xF8, 0x02, 0x74, 0x23, 0x89, 0xD0, 0x5A, 0x59, 0xC3, 0x8D, 0x41,
        0x04, 0xB9, 0x02, 0x00, 0x00, 0x00, 0x8B, 0x00, 0x0F, 0xC8, 0xF7, 0xD9, 0x8D, 0x0C, 0xCD,
        0x20, 0x00, 0x00, 0x00, 0xD3, 0xE8, 0x89, 0xC2, 0x89, 0xD0, 0x5A, 0x59, 0xC3, 0x8D, 0x41,
        0x08, 0xB9, 0x04, 0x00, 0x00, 0x00, 0x8B, 0x00, 0x0F, 0xC8, 0xF7, 0xD9, 0x8D, 0x0C, 0xCD,
        0x20, 0x00, 0x00, 0x00, 0xD3, 0xE8, 0x89, 0xC2, 0x89, 0xD0, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x51, 0x68, 0x78, 0xEB, 0x9E, 0x00, 0x89, 0x15, 0x5C, 0xEB, 0x9E, 0x00, 0x31, 0xD2, 0x52,
        0x68, 0x50, 0xE4, 0x55, 0x00, 0x89, 0x15, 0x6C, 0xEB, 0x9E, 0x00, 0x50, 0x89, 0x15, 0x7C,
        0xEB, 0x9E, 0x00, 0x89, 0x15, 0x74, 0xEB, 0x9E, 0x00, 0x68, 0x54, 0xEB, 0x9E, 0x00, 0x89,
        0x15, 0x60, 0xEB, 0x9E, 0x00, 0x89, 0x15, 0x80, 0xEB, 0x9E, 0x00, 0xE8, 0xD1, 0xD1, 0x02,
        0x00, 0x85, 0xC0, 0x75, 0x10, 0x83, 0x3D, 0x78, 0xEB, 0x9E, 0x00, 0x00, 0x75, 0x05, 0xB8,
        0x07, 0x00, 0x00, 0x00, 0x59, 0xC3, 0xB8, 0x0A, 0x00, 0x00, 0x00, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x89, 0xC3, 0x8B, 0x15, 0x44, 0x03, 0x9F, 0x00, 0x52, 0x8B, 0x0D, 0x40,
        0x03, 0x9F, 0x00, 0x51, 0x50, 0xFF, 0x15, 0x94, 0x6D, 0x9E, 0x00, 0x85, 0xDB, 0x75, 0x04,
        0x5A, 0x59, 0x5B, 0xC3, 0x57, 0x56, 0xBB, 0x88, 0xB4, 0x54, 0x00, 0x31, 0xC0, 0xBE, 0xAC,
        0xB4, 0x54, 0x00, 0x66, 0xA1, 0x70, 0x6D, 0x9E, 0x00, 0xBF, 0xF4, 0xB4, 0x54, 0x00, 0xE8,
        0x0C, 0x45, 0x01, 0x00, 0x89, 0x1D, 0x58, 0x03, 0x9F, 0x00, 0x89, 0x35, 0x5C, 0x03, 0x9F,
        0x00, 0x89, 0x3D, 0x60, 0x03, 0x9F, 0x00, 0x5E, 0x5F, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x8B, 0x15, 0xC0, 0x61, 0x5C, 0x00, 0x83, 0xC2, 0x03, 0x80, 0xE2,
        0xFC, 0xE8, 0xDB, 0xC9, 0xFE, 0xFF, 0x39, 0xC2, 0x73, 0x16, 0x52, 0xE8, 0x21, 0xCA, 0xFE,
        0xFF, 0xA1, 0xC0, 0x61, 0x5C, 0x00, 0x83, 0xC0, 0x03, 0x24, 0xFC, 0x29, 0xC4, 0x89, 0xE0,
        0xEB, 0x02, 0x31, 0xC0, 0x8B, 0x15, 0xC0, 0x61, 0x5C, 0x00, 0x01, 0xD0, 0xA3, 0xC4, 0x61,
        0x5C, 0x00, 0xE8, 0x0D, 0x6A, 0x00, 0x00, 0x8B, 0x15, 0x44, 0xE3, 0xA1, 0x00, 0xA1, 0x40,
        0xE3, 0xA1, 0x00, 0xE8, 0x4D, 0x79, 0xF7, 0xFF, 0xE8, 0x1C, 0x67, 0xFC, 0xFF,
    ],
];

/// Direct `call rel32` sites as (offset in body, target VA).
pub const R619FY_DIRECT_CALLS: [&[(u16, u32)]; 14] = [
    &[(0xD, 0x00494860)],
    &[
        (0xA, 0x004AA050),
        (0x2C, 0x00472720),
        (0x3F, 0x004A1950),
        (0x4D, 0x004B1AA0),
    ],
    &[],
    &[(0x18, 0x00579CF0)],
    &[],
    &[],
    &[(0x4D, 0x004EC710)],
    &[(0x20, 0x0051A080)],
    &[(0x25, 0x00545E80), (0x37, 0x00546118)],
    &[],
    &[(0x4, 0x0054BDA0)],
    &[(0x38, 0x0058BA9E)],
    &[(0x3B, 0x0057CA4C)],
    &[
        (0x10, 0x0056CE30),
        (0x1A, 0x0056CE80),
        (0x3E, 0x00586E90),
        (0x4E, 0x004F7DE0),
        (0x53, 0x00546BB4),
    ],
];

// ===========================================================================
// Shared helpers
// ===========================================================================

pub fn r619fy_fnv64(data: &[u8]) -> u64 {
    let mut h = 0xCBF2_9CE4_8422_2325u64;
    for &b in data {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

/// Decode the `call rel32` target at `off` in a dumped body.
pub fn r619fy_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let end = off.checked_add(5)?;
    if code.get(off..end)?.first() != Some(&0xE8) {
        return None;
    }
    let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
    Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
}

// ===========================================================================
// 0x00494F10 -- 87 B: copy a 17-dword descriptor into a pool record.
// ===========================================================================

pub const R619FY_494F10_POOL_BASE: u32 = 0x0072_945C;
pub const R619FY_494F10_POOL_RECORDS: usize = 32;
pub const R619FY_494F10_POOL_RECORD_WORDS: usize = 17; // stride 0x44 bytes
pub const R619FY_494F10_RECORD_COPY_DWORDS: usize = 0x11; // rep movsd count

/// Dump values of `dword_9E6D54` in dump order; low two bits decide the branch.
pub const R619FY_494F10_DUMP_FLAGS_9E6D54: [u32; 7] = [
    0x0000_0FE2,
    0x0000_0F78,
    0x0000_0F7A,
    0x0000_11AF,
    0x0000_11AF,
    0x0000_0918,
    0x0000_1650,
];

/// First dword of all 32 records at 0x72945C (stride 0x44) in each dump:
/// all zero in 7/7 dumps, so `sub_494860` picks record 0.
pub const R619FY_494F10_DUMP_POOL_FIRST_WORD: [[u32; 32]; 7] = [[0u32; 32]; 7];

/// `sub_494860` @ 0x00494860: first record with a zero first dword, else None.
pub fn r619fy_494860_first_empty(pool: &[[u32; 17]; 32]) -> Option<usize> {
    pool.iter().position(|rec| rec[0] == 0)
}

/// `sub_494F10` @ 0x00494F10 (`eax = a1`), returns a pointer-sized value:
/// 0 when the allocator is exhausted, `a1` when `a1[0] == 0`, `flags_9e6d54`
/// when `flags & 3 != 0`, else `record_ptr` after copying 17 dwords and
/// storing `record[16] = flags`, `record[15] = record[0]`.
pub fn r619fy_494f10(
    a1: &[u32; 17],
    record: &mut [u32; 17],
    record_available: bool,
    a1_ptr: u32,
    record_ptr: u32,
    flags_9e6d54: u32,
) -> u32 {
    if !record_available {
        return 0;
    }
    if a1[0] == 0 {
        return a1_ptr;
    }
    if flags_9e6d54 & 3 != 0 {
        return flags_9e6d54;
    }
    record.copy_from_slice(a1);
    record[16] = flags_9e6d54;
    record[15] = record[0];
    record_ptr
}

// ===========================================================================
// 0x004B2230 -- 87 B: change-gated update of the 72B830 selection.
// ===========================================================================

/// Dump values of `[dword_72B82C, dword_72B830, dword_741A00]` in dump order:
/// all zero in 7/7 dumps, so the `72B830 != 741A00` branch is not taken.
pub const R619FY_4B2230_DUMP_STATE: [[u32; 3]; 7] = [[0u32; 3]; 7];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R619fy4b2230State {
    pub previous_72b82c: u32,
    pub current_72b830: u32,
    pub last_741a00: u32,
}

/// `sub_4B2230` @ 0x004B2230.
///
/// `probe_4aa050() == 0` -> returns 0.  Otherwise returns `current` unchanged
/// unless `current != last`; in that case it latches `previous = last =
/// current`, calls `select_472720(current)`, formats a 260-byte buffer with
/// `format_4a1950(previous, &buf)` and returns `finish_4b1aa0(&buf)`.
pub fn r619fy_4b2230(
    mut probe_4aa050: impl FnMut() -> i32,
    state: &mut R619fy4b2230State,
    mut select_472720: impl FnMut(u32) -> i32,
    mut format_4a1950: impl FnMut(u32, &mut [u8; 260]) -> i32,
    mut finish_4b1aa0: impl FnMut(&[u8; 260]) -> i32,
) -> i32 {
    if probe_4aa050() == 0 {
        return 0;
    }
    let result = state.current_72b830 as i32;
    if state.current_72b830 == state.last_741a00 {
        return result;
    }
    state.previous_72b82c = state.current_72b830;
    state.last_741a00 = state.current_72b830;
    let _v2 = select_472720(state.current_72b830);
    let mut buf = [0u8; 260];
    let _v3 = format_4a1950(state.previous_72b82c, &mut buf);
    finish_4b1aa0(&buf)
}

// ===========================================================================
// 0x0055A520 -- 87 B: ctype-driven decimal parser (port strings).
// ===========================================================================

pub const R619FY_55A520_ISTABLE_ADDR: u32 = 0x005C_4180;

/// 256 bytes of `IsTable[0..256]` at 0x5C4180, identical in 7/7 dumps
/// (byte 256 is also 0 in the dump; `(u8)(c+1)` only indexes 0..=255).
pub const R619FY_55A520_ISTABLE: [u8; 256] = [
    0x00, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x03, 0x03, 0x03, 0x03, 0x03, 0x01,
    0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01,
    0x01, 0x0A, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C,
    0x0C, 0x38, 0x38, 0x38, 0x38, 0x38, 0x38, 0x38, 0x38, 0x38, 0x38, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C,
    0x0C, 0x0C, 0x58, 0x58, 0x58, 0x58, 0x58, 0x58, 0x48, 0x48, 0x48, 0x48, 0x48, 0x48, 0x48, 0x48,
    0x48, 0x48, 0x48, 0x48, 0x48, 0x48, 0x48, 0x48, 0x48, 0x48, 0x48, 0x48, 0x0C, 0x0C, 0x0C, 0x0C,
    0x0C, 0x0C, 0x98, 0x98, 0x98, 0x98, 0x98, 0x98, 0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0x88,
    0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0x0C, 0x0C, 0x0C, 0x0C,
    0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
];

pub const R619FY_55A520_ISTABLE_FNV64: u64 = 0x5604_25DC_EE3E_6B50;

/// `sub_55A520` @ 0x0055A520 (`eax = a1`, NUL- or slice-terminated).
///
/// Skips leading chars with `(IsTable[c+1] & 2) != 0` (dump table: space, TAB,
/// LF, VT, FF, CR), consumes one '+' or '-', accumulates digits where
/// `(IsTable[c+1] & 0x20) != 0`, then negates when the sign was '-'.
pub fn r619fy_55a520(s: &[u8]) -> i32 {
    let at = |i: usize| s.get(i).copied().unwrap_or(0);
    let class = |c: u8| R619FY_55A520_ISTABLE[(c.wrapping_add(1)) as usize];
    let mut i = 0usize;
    while class(at(i)) & 2 != 0 {
        i += 1;
    }
    let sign = at(i);
    if sign == b'+' || sign == b'-' {
        i += 1;
    }
    let mut v2: i32 = 0;
    while class(at(i)) & 0x20 != 0 {
        let d = at(i) as i32;
        v2 = v2.wrapping_mul(10).wrapping_add(d).wrapping_sub(48);
        i += 1;
    }
    if sign == b'-' {
        v2.wrapping_neg()
    } else {
        v2
    }
}

// ===========================================================================
// 0x00579DA0 -- 87 B: quadrant lookup + fine-angle rotation.
// ===========================================================================

pub const R619FY_579DA0_IMUL: i32 = 0x0006_487E; // 411774

/// `(argument to sub_579CF0, v7, v8)` sampled from the 257-dword sine table at
/// 0x5C6884, identical in 7/7 dumps.  The rows are the quadrant signs chosen
/// by `sub_579CF0` (eax = ((a1 >> 6) & 0xff), quadrant = (a1 >> 14) & 3).
pub const R619FY_579DA0_LOOKUP: [(i32, i32, i32); 13] = [
    (0, 0, 65536),
    (1, 402, 65534),
    (2, 804, 65531),
    (4, 1608, 65516),
    (16, 6423, 65220),
    (32, 12785, 64276),
    (64, 25079, 60547),
    (128, 46340, 46340),
    (192, 60547, 25079),
    (255, 65534, 402),
    (256, 65536, 0),
    (512, 0, -65536),
    (768, -65536, 0),
];

/// `sub_579DA0` @ 0x00579DA0 (`eax = a1`, `edx = a2`, `ebx = a3`).
///
/// Calls `lookup(a1 >> 6)` (sub_579CF0) for `(v7, v8)`, derives
/// `v5 = (0x6487e * (a1 & 0x3f)) >> 9`, writes
/// `*a2 = v7 + ((v8 >> 2) * v5 >> 21)` and
/// `*a3 = v8 - ((v7 >> 2) * v5 >> 21)`; returns the `*a3` value.
pub fn r619fy_579da0(a1: i32, mut lookup: impl FnMut(i32) -> (i32, i32)) -> (i32, i32) {
    let (v7, v8) = lookup(a1 >> 6);
    let v5 = R619FY_579DA0_IMUL.wrapping_mul(a1 & 0x3f) >> 9;
    let a2 = v7.wrapping_add((v8 >> 2).wrapping_mul(v5) >> 21);
    let a3 = v8.wrapping_sub((v7 >> 2).wrapping_mul(v5) >> 21);
    (a2, a3)
}

// ===========================================================================
// 0x00410B10 -- 88 B: write float bits 0x41A0EE49 and conditionally flip sign.
// ===========================================================================

pub const R619FY_410B10_DWORD_804: u32 = 1_101_065_801; // 0x41A0EE49
pub const R619FY_410B10_OFFSET_804: usize = 2052;
pub const R619FY_410B10_OFFSET_807: usize = 2055;
pub const R619FY_410B10_OFFSET_5A9: usize = 1449;

/// Dump values of `dword_7C4CF0` in dump order: zero in 7/7 dumps, so the
/// first sign-flip branch is inactive in every captured state.
pub const R619FY_410B10_DUMP_7C4CF0: [u32; 7] = [0; 7];

/// `sub_410B10` @ 0x00410B10 (`eax = result`), returns the same pointer.
pub fn r619fy_410b10<'a>(obj: &'a mut [u8], flag_7c4cf0: u32) -> &'a mut [u8] {
    assert!(obj.len() > R619FY_410B10_OFFSET_807);
    obj[R619FY_410B10_OFFSET_804..R619FY_410B10_OFFSET_804 + 4]
        .copy_from_slice(&R619FY_410B10_DWORD_804.to_le_bytes());
    if flag_7c4cf0 != 0 {
        obj[R619FY_410B10_OFFSET_807] ^= 0x80;
    }
    if obj[R619FY_410B10_OFFSET_5A9] & 2 != 0 {
        obj[R619FY_410B10_OFFSET_807] ^= 0x80;
    }
    obj
}

// ===========================================================================
// 0x00418D60 -- 88 B: count player objects with flag clear and state == 4.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R619fy418d60Object {
    pub byte_5a8: u8,
    pub dword_684: u32,
}

/// Dump values of `dword_661A78` (object count) in dump order: zero in 7/7
/// dumps, and the first entry of 0x661C08 is also zero in 7/7 dumps.
pub const R619FY_418D60_DUMP_COUNT: [u32; 7] = [0; 7];
pub const R619FY_418D60_DUMP_PTR0: [u32; 7] = [0; 7];

/// `sub_418D60` @ 0x00418D60: iterate i < count, count object[i] when its
/// byte at +0x5a8 has bit 2 clear and its dword at +0x684 equals 4.
pub fn r619fy_418d60(count: i32, objects: &[R619fy418d60Object]) -> i32 {
    if count <= 0 {
        return 0;
    }
    assert!(objects.len() >= count as usize);
    let mut v2 = 0i32;
    for i in 0..count as usize {
        let o = &objects[i];
        if o.byte_5a8 & 4 == 0 && o.dword_684 == 4 {
            v2 += 1;
        }
    }
    v2
}

// ===========================================================================
// 0x004A76A0 -- 88 B: derive (y, x) from 16.16 fields and dispatch 4EC710.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R619fy4a76a0Fields {
    pub dword_24: i32,
    pub dword_26: i32,
    pub dword_28: i32,
    pub dword_68: i32,
}

/// `sub_4A76A0` @ 0x004A76A0 (`eax = fields`, `ecx = a2`).
///
/// x = (fields[0x24] >> 16) + (fields[0x68] << 4) + 0x10
/// half = ((fields[0x28] >> 16) - (fields[0x28] >> 31)) >> 1
/// y = (fields[0x26] >> 16) + half
/// returns `sub_4EC710(eax=0, edx=y, ebx=x)`.
pub fn r619fy_4a76a0(
    fields: &R619fy4a76a0Fields,
    mut dispatch_4ec710: impl FnMut(i32, i32) -> i32,
) -> i32 {
    let shl = fields.dword_68.wrapping_shl(4);
    let x = (fields.dword_24 >> 16).wrapping_add(shl).wrapping_add(0x10);
    let y0 = fields.dword_28 >> 16;
    let half = y0.wrapping_sub(y0 >> 31) >> 1;
    let y = (fields.dword_26 >> 16).wrapping_add(half);
    dispatch_4ec710(y, x)
}

// ===========================================================================
// 0x004CA2F0 -- 88 B: reload four 7C54xx words from 853A00 and accumulate.
// ===========================================================================

/// Dump values of `dword_853A00..0C` in dump order (source of sub_51A080).
pub const R619FY_4CA2F0_DUMP_SRC_853A00: [[u32; 4]; 7] = [
    [0x0000_0000, 0x0000_0078, 0x0000_0F00, 0x0000_0780],
    [0x0000_0000, 0x0000_0078, 0x0000_0F00, 0x0000_0780],
    [0x0000_0000, 0x0000_0000, 0x0000_0F00, 0x0000_0870],
    [0x0000_0000, 0x0000_0078, 0x0000_0F00, 0x0000_0780],
    [0x0000_0000, 0x0000_0078, 0x0000_0F00, 0x0000_0780],
    [0x0000_0000, 0x0000_0000, 0x0000_0280, 0x0000_01E0],
    [0x0000_0000, 0x0000_0000, 0x0000_0F00, 0x0000_0870],
];

/// Dump values of `dword_7C54B4, 7C54B8, 7C54BC, 7C54C0` in dump order.
pub const R619FY_4CA2F0_DUMP_STATE_7C54B4: [[u32; 4]; 7] = [
    [0x0000_0078, 0x0000_07F8, 0x0000_0000, 0x0000_0F00],
    [0x0000_0078, 0x0000_07F8, 0x0000_0000, 0x0000_0F00],
    [0x0000_000E, 0x0000_0137, 0x0000_0564, 0x0000_08C5],
    [0x0000_0078, 0x0000_07F8, 0x0000_0000, 0x0000_0F00],
    [0x0000_0078, 0x0000_07F8, 0x0000_0000, 0x0000_0F00],
    [0x0000_0000, 0x0000_0000, 0x0000_0000, 0x0000_0000],
    [0x0000_0078, 0x0000_07F8, 0x0000_0000, 0x0000_0F00],
];

/// `sub_4CA2F0` @ 0x004CA2F0 (`eax = a1`), returns `a1`.
///
/// `sub_51A080` copies 853A00 -> 7C54BC, 853A04 -> 7C54B4, 853A08 -> 7C54C0,
/// 853A0C -> 7C54B8.  Then `7C54C0 += 7C54BC` and `7C54B8 += 7C54B4`.
/// (The trailing `add [ebp-4], 0x68` is dead w.r.t. the returned eax.)
pub fn r619fy_4ca2f0(src_853a00: &[u32; 4], state_7c54b4: &mut [u32; 4], a1: u32) -> u32 {
    state_7c54b4[2] = src_853a00[0];
    state_7c54b4[0] = src_853a00[1];
    state_7c54b4[3] = src_853a00[2];
    state_7c54b4[1] = src_853a00[3];
    state_7c54b4[3] = state_7c54b4[3].wrapping_add(state_7c54b4[2]);
    state_7c54b4[1] = state_7c54b4[1].wrapping_add(state_7c54b4[0]);
    a1
}

// ===========================================================================
// 0x005452C1 -- 88 B: probe "%04X.prf" profile names until fopen fails.
// ===========================================================================

pub const R619FY_5452C1_FMT: &[u8] = b"%04X.prf";
pub const R619FY_5452C1_MODE: &[u8] = b"rt";
pub const R619FY_5452C1_FMT_ADDR: u32 = 0x005A_9E1D;
pub const R619FY_5452C1_MODE_ADDR: u32 = 0x005A_9E26;
pub const R619FY_5452C1_BUF_ADDR: u32 = 0x009E_6A14;

/// First 16 bytes at 0x9E6A14 in dump order: zero in 7/7 dumps.
pub const R619FY_5452C1_DUMP_BUF16: [[u8; 16]; 7] = [[0u8; 16]; 7];

/// `sub_5452C1` @ 0x005452C1.
///
/// For i = 0, 1, ...: sprintf_(&9E6A14, "%04X.prf", i), then
/// fopen_(&9E6A14, "rt"); stop at the first NULL and return 0.  Every opened
/// handle is leaked (the original loop never closes one).
pub fn r619fy_5452c1(buf: &mut Vec<u8>, mut fopen: impl FnMut(&[u8]) -> bool) -> u32 {
    let mut i: u32 = 0;
    loop {
        buf.clear();
        buf.extend_from_slice(format!("{:04X}.prf", i).as_bytes());
        buf.push(0);
        if !fopen(buf) {
            return 0;
        }
        i = i.wrapping_add(1);
    }
}

// ===========================================================================
// 0x0054B950 -- 88 B: remove an entry from the 9EF388 list, shifting left.
// ===========================================================================

/// Dump values of `dword_9EF372` whose top byte (also `byte_9EF375`) is the
/// active count: 0x01000020 (count 1) in six dumps, 0x00010020 (count 0) in
/// the `dialog` dump (index 5).
pub const R619FY_54B950_DUMP_WORD_9EF372: [u32; 7] = [
    0x0100_0020,
    0x0100_0020,
    0x0100_0020,
    0x0100_0020,
    0x0100_0020,
    0x0001_0020,
    0x0100_0020,
];

/// Dump values of `dword_9EF388[0..11]` in dump order.
pub const R619FY_54B950_DUMP_ENTRIES_9EF388: [[u32; 11]; 7] = [
    [
        0x0042_F350,
        0,
        0,
        0,
        0,
        0,
        0x0054_A8AC,
        0,
        0,
        0x0054_9CB0,
        0,
    ],
    [
        0x0042_F350,
        0,
        0,
        0,
        0,
        0,
        0x0054_A8AC,
        0,
        0,
        0x0054_9CB0,
        0,
    ],
    [
        0x0042_F350,
        0,
        0,
        0,
        0,
        0,
        0x0054_A8AC,
        0,
        0,
        0x0054_9CB0,
        0,
    ],
    [
        0x0042_F350,
        0,
        0,
        0,
        0,
        0,
        0x0054_A8AC,
        0,
        0,
        0x0054_9CB0,
        0,
    ],
    [
        0x0042_F350,
        0,
        0,
        0,
        0,
        0,
        0x0054_A8AC,
        0,
        0,
        0x0054_9CB0,
        0,
    ],
    [0, 0, 0, 0, 0, 0, 0x0054_A8AC, 0, 0, 0x0054_9CB0, 0],
    [
        0x0042_F350,
        0,
        0,
        0,
        0,
        0,
        0x0054_A8AC,
        0,
        0,
        0x0054_9CB0,
        0,
    ],
];

/// Shared tail reached by both `jge` exits.  It lies just past the 88-byte
/// ledger window: `pop edx; pop ecx; pop ebx; ret` (void return).
pub const R619FY_54B950_TAIL: u32 = 0x0054_B875;

/// `sub_54B950` @ 0x0054B950 (`eax = a1`, void).
///
/// count is the sign-extended top byte of dword_9EF372 (also byte_9EF375).
/// Finds the first i < count with `entries[i] == a1`; on a match decrements
/// the count byte and shifts `entries[i] = entries[i+1]` up to the new count.
/// No match (or count <= 0) leaves the state unchanged.
pub fn r619fy_54b950(a1: u32, count: &mut u8, entries: &mut [u32]) {
    let mut i: i32 = 0;
    loop {
        let n = (*count as i8) as i32;
        if i >= n {
            return;
        }
        assert!((i as usize) < entries.len());
        if entries[i as usize] == a1 {
            *count = count.wrapping_sub(1);
            let new_n = (*count as i8) as i32;
            let mut j = i;
            while j < new_n {
                assert!(((j + 1) as usize) < entries.len());
                entries[j as usize] = entries[(j + 1) as usize];
                j += 1;
            }
            return;
        }
        i += 1;
    }
}

// ===========================================================================
// 0x0054C190 -- 88 B: parse a big-endian field selected by a magic kind.
// ===========================================================================

pub const R619FY_54C190_MAGIC_C0FB: u32 = 0x0000_C0FB;
pub const R619FY_54C190_MAGIC_BIGF: u32 = 0x4249_4746; // "BIGF"

/// `sub_54BDA0` @ 0x0054BDA0: kind 1 when the first big-endian word is
/// 0xC0FB, kind 2 when the first big-endian dword is "BIGF", else 0.
pub fn r619fy_54bda0_kind(header: &[u8]) -> u8 {
    assert!(header.len() >= 4);
    let word = u32::from_le_bytes([header[0], header[1], header[2], header[3]]).swap_bytes();
    if word >> 16 == R619FY_54C190_MAGIC_C0FB {
        1
    } else if word == R619FY_54C190_MAGIC_BIGF {
        2
    } else {
        0
    }
}

/// `sub_54C190` @ 0x0054C190 (`eax = a1`), returns u32:
/// kind 1 -> big-endian u16 at +4; kind 2 -> big-endian u32 at +8; else 0.
pub fn r619fy_54c190(header: &[u8]) -> u32 {
    match r619fy_54bda0_kind(header) {
        1 => {
            assert!(header.len() >= 6);
            u16::from_be_bytes([header[4], header[5]]) as u32
        }
        2 => {
            assert!(header.len() >= 12);
            u32::from_be_bytes([header[8], header[9], header[10], header[11]])
        }
        _ => 0,
    }
}

// ===========================================================================
// 0x0055E890 -- 88 B: initialise the 9EEB54 MCI/audio5 context and call it.
// ===========================================================================

pub const R619FY_55E890_CTX_ADDR: u32 = 0x009E_EB54;
pub const R619FY_55E890_CALLBACK: u32 = 0x0055_E450;
pub const R619FY_55E890_OUT_ADDR: u32 = 0x009E_EB78;

/// Dump values of `dword_9EEB54..9EEB80` (12 words) in dump order: all zero
/// in 7/7 dumps (this initialiser had not run in any captured state).
pub const R619FY_55E890_DUMP_STATE: [[u32; 12]; 7] = [[0u32; 12]; 7];

/// `sub_55E890` @ 0x0055E890 (`eax = a1`, `edx = a2`), five stdcall args.
///
/// Stores `a2` at 9EEB5C and zeros at 9EEB6C, 9EEB7C, 9EEB74, 9EEB60, 9EEB80.
/// Calls `sub_58BA9E(9EEB54, a1, 0x55E450, 0, &9EEB78)`; returns 10 on a
/// non-zero result, 7 when result == 0 and *9EEB78 == 0, otherwise result.
pub fn r619fy_55e890(
    state: &mut [u32; 12],
    a1: u32,
    a2: u32,
    mut call_58ba9e: impl FnMut([u32; 5], &mut u32) -> u32,
) -> u32 {
    state[2] = a2;
    state[3] = 0;
    state[6] = 0;
    state[8] = 0;
    state[10] = 0;
    state[11] = 0;
    let args = [
        R619FY_55E890_CTX_ADDR,
        a1,
        R619FY_55E890_CALLBACK,
        0,
        R619FY_55E890_OUT_ADDR,
    ];
    let result = call_58ba9e(args, &mut state[9]);
    if result != 0 {
        10
    } else if state[9] == 0 {
        7
    } else {
        result
    }
}

// ===========================================================================
// 0x00568500 -- 88 B: call the installed backend then register 3 handlers.
// ===========================================================================

/// Dump values of the indirect callee pointer `[0x9E6D94]` in dump order.
pub const R619FY_568500_DUMP_PTR_9E6D94: [u32; 7] = [
    0x1BEF_1D98,
    0x1BE2_1D98,
    0x1BE2_1D98,
    0x1BE3_1D98,
    0x1BE1_1D98,
    0x1C0B_1D98,
    0x1926_1D98,
];

/// Dump values of `dword_9F0340` and `dword_9F0344`: -1 in 7/7 dumps.
pub const R619FY_568500_DUMP_9F0340: [u32; 7] = [0xFFFF_FFFF; 7];
pub const R619FY_568500_DUMP_9F0344: [u32; 7] = [0xFFFF_FFFF; 7];

/// Dump values of `word_9E6D70` (bytes 22 56 00 00): 0x5622 in 7/7 dumps.
pub const R619FY_568500_WORD_9E6D70: u16 = 0x5622;

/// Dump values of `dword_9F0358..9F0360` in dump order: the three handler
/// pointers in six dumps, zero in the `dialog` dump (index 5).
pub const R619FY_568500_DUMP_9F0358: [[u32; 3]; 7] = [
    [0x0054_B488, 0x0054_B4AC, 0x0054_B4F4],
    [0x0054_B488, 0x0054_B4AC, 0x0054_B4F4],
    [0x0054_B488, 0x0054_B4AC, 0x0054_B4F4],
    [0x0054_B488, 0x0054_B4AC, 0x0054_B4F4],
    [0x0054_B488, 0x0054_B4AC, 0x0054_B4F4],
    [0x0000_0000, 0x0000_0000, 0x0000_0000],
    [0x0054_B488, 0x0054_B4AC, 0x0054_B4F4],
];

pub const R619FY_568500_HANDLERS: [u32; 3] = [0x0054_B488, 0x0054_B4AC, 0x0054_B4F4];

/// `sub_568500` @ 0x00568500 (`eax = a1`).
///
/// result = [0x9E6D94](a1, dword_9F0340, dword_9F0344) (indirect call).
/// If a1 != 0: result = sub_57CA4C(word_9E6D70 = 0x5622), then
/// `9F0358..60 = {54B488, 54B4AC, 54B4F4}`; returns that second result.
pub fn r619fy_568500(
    a1: u32,
    mut first_9e6d94: impl FnMut(u32, u32, u32) -> i32,
    mut init_57ca4c: impl FnMut(u32) -> i32,
    out_9f0358: &mut [u32; 3],
) -> i32 {
    let result = first_9e6d94(
        a1,
        R619FY_568500_DUMP_9F0340[0],
        R619FY_568500_DUMP_9F0344[0],
    );
    if a1 != 0 {
        let init = init_57ca4c(R619FY_568500_WORD_9E6D70 as u32);
        *out_9f0358 = R619FY_568500_HANDLERS;
        return init;
    }
    result
}

// ===========================================================================
// 0x00580440 -- 88 B (tail after 0x580498 is outside the ledger window):
// align dword_5C61C0, alloca/probe if below stackavail, set 5C61C4, run main.
// ===========================================================================

pub const R619FY_580440_DUMP_5C61C0: [u32; 7] = [0; 7];
pub const R619FY_580440_DUMP_5C61C4: [u32; 7] = [0x0019_FE5C; 7];
pub const R619FY_580440_DUMP_A1E340: [u32; 7] = [1; 7];
pub const R619FY_580440_DUMP_A1E344: [u32; 7] = [
    0x001C_00CC,
    0x001E_00CC,
    0x001E_00CC,
    0x001F_00CC,
    0x001E_00CC,
    0x001F_00E4,
    0x001E_00E4,
];
pub const R619FY_580440_DUMP_5C5F4C: [u32; 7] = [0x0056_0AFC; 7];
pub const R619FY_580440_MAIN: u32 = 0x004F_7DE0;
pub const R619FY_580440_EXIT: u32 = 0x0054_6BB4;

/// Bytes at 0x580498..0x58049D, just past the 88-byte pinned window:
/// `mov esp, ebp; pop ebp; pop edx; ret`.
pub const R619FY_580440_TAIL_BYTES: [u8; 5] = [0x89, 0xEC, 0x5D, 0x5A, 0xC3];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R619fy580440Outcome {
    pub allocated: bool,
    pub probe_arg: Option<u32>,
    pub buffer_start: u32,
    pub word_5c61c4: u32,
    pub main_argc: u32,
    pub main_argv: u32,
    pub ran_main: bool,
    pub called_exit: bool,
}

/// `sub_580440` @ 0x00580440.
///
/// aligned = (dword_5C61C0 + 3) & !3.  If aligned < stackavail (unsigned),
/// calls sub_56CE80(aligned), subtracts aligned from esp and uses the new esp
/// as buffer_start; otherwise buffer_start = 0.  Then
/// `dword_5C61C4 = buffer_start + dword_5C61C0`, nullsub_10(),
/// `main_(dword_A1E340, dword_A1E344)` and `sub_546BB4()` (never returns).
pub fn r619fy_580440(
    size_5c61c0: u32,
    stackavail: u32,
    esp: u32,
    main_argc: u32,
    main_argv: u32,
    mut probe_56ce80: impl FnMut(u32),
    mut run_main: impl FnMut(u32, u32),
    mut call_exit: impl FnMut(),
) -> R619fy580440Outcome {
    let aligned = size_5c61c0.wrapping_add(3) & !3u32;
    let (allocated, buffer_start) = if aligned < stackavail {
        probe_56ce80(aligned);
        (true, esp.wrapping_sub(aligned))
    } else {
        (false, 0)
    };
    let word_5c61c4 = buffer_start.wrapping_add(size_5c61c0);
    run_main(main_argc, main_argv);
    call_exit();
    R619fy580440Outcome {
        allocated,
        probe_arg: allocated.then_some(aligned),
        buffer_start,
        word_5c61c4,
        main_argc,
        main_argv,
        ran_main: true,
        called_exit: true,
    }
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn r619fy_anchor(code: &[u8], off: usize, pat: &[u8]) {
        assert_eq!(&code[off..off + pat.len()], pat, "anchor at {:#x}", off);
    }

    #[test]
    fn r619fy_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(R619FY_NAMES.len(), 14);
        assert_eq!(R619FY_EAS.len(), 14);
        assert_eq!(R619FY_SIZES.len(), 14);
        assert_eq!(R619FY_CODE_SHA256.len(), 14);
        assert_eq!(R619FY_CODE_FNV64.len(), 14);
        assert_eq!(R619FY_CODE.len(), 14);
        assert_eq!(R619FY_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R619FY_CODE[i].len(),
                R619FY_SIZES[i] as usize,
                "{}",
                R619FY_NAMES[i]
            );
            assert_eq!(
                r619fy_fnv64(R619FY_CODE[i]),
                R619FY_CODE_FNV64[i],
                "{}",
                R619FY_NAMES[i]
            );
            assert_eq!(R619FY_CODE_SHA256[i].len(), 64);
            for &(off, target) in R619FY_DIRECT_CALLS[i] {
                assert_eq!(
                    r619fy_call_target(R619FY_CODE[i], R619FY_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R619FY_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 18);
        assert_eq!(R619FY_SIZES.iter().sum::<u16>(), 1228);
        assert_eq!(R619FY_EAS[0], 0x0049_4F10);
        assert_eq!(R619FY_SIZES[0], 87);
        assert_eq!(R619FY_EAS[13], 0x0058_0440);
        assert_eq!(R619FY_SIZES[13], 88);
        assert_eq!(R619FY_580440_TAIL_BYTES, [0x89, 0xEC, 0x5D, 0x5A, 0xC3]);
        assert_eq!(R619FY_EAS[13] + R619FY_SIZES[13] as u32, 0x0058_0498);
    }

    #[test]
    fn r619fy_494f10_dump_pool_flags_copy_edges() {
        r619fy_anchor(R619FY_CODE[0], 0x0D, &[0xE8, 0x3E, 0xF9, 0xFF, 0xFF]);
        r619fy_anchor(R619FY_CODE[0], 0x23, &[0xA1, 0x54, 0x6D, 0x9E, 0x00]);
        r619fy_anchor(R619FY_CODE[0], 0x28, &[0xA8, 0x03]);
        r619fy_anchor(R619FY_CODE[0], 0x2C, &[0xB9, 0x11, 0x00, 0x00, 0x00]);
        r619fy_anchor(R619FY_CODE[0], 0x41, &[0x89, 0x42, 0x40]);
        r619fy_anchor(R619FY_CODE[0], 0x4C, &[0x89, 0x50, 0x3C]);
        assert_eq!(
            R619FY_494F10_DUMP_FLAGS_9E6D54,
            [0xFE2, 0xF78, 0xF7A, 0x11AF, 0x11AF, 0x918, 0x1650]
        );
        assert_eq!(
            R619FY_494F10_DUMP_FLAGS_9E6D54.map(|x| x & 3),
            [2, 0, 2, 3, 3, 0, 0]
        );
        for row in &R619FY_494F10_DUMP_POOL_FIRST_WORD {
            assert!(row.iter().all(|&w| w == 0));
        }
        let pool = [[0u32; 17]; 32];
        assert_eq!(r619fy_494860_first_empty(&pool), Some(0));
        let mut nonempty = pool;
        nonempty[0][0] = 1;
        nonempty[1][0] = 2;
        assert_eq!(r619fy_494860_first_empty(&nonempty), Some(2));
        assert_eq!(r619fy_494860_first_empty(&[[1u32; 17]; 32]), None);

        let mut a1 = [0u32; 17];
        a1[0] = 0x1122_3344;
        for (i, w) in a1.iter_mut().enumerate().skip(1) {
            *w = 0x100 + i as u32;
        }
        let untouched = [0xA5A5_A5A5u32; 17];
        for (i, &flags) in R619FY_494F10_DUMP_FLAGS_9E6D54.iter().enumerate() {
            let mut rec = untouched;
            let ret = r619fy_494f10(&a1, &mut rec, true, 0x2000_0000, 0x1000_0000, flags);
            if flags & 3 == 0 {
                let mut want = a1;
                want[16] = flags;
                want[15] = a1[0];
                assert_eq!(ret, 0x1000_0000, "dump {i}");
                assert_eq!(rec, want, "dump {i}");
            } else {
                assert_eq!(ret, flags, "dump {i}");
                assert_eq!(rec, untouched, "dump {i}");
            }
        }
        let mut rec = untouched;
        let mut zero = a1;
        zero[0] = 0;
        assert_eq!(
            r619fy_494f10(&zero, &mut rec, true, 0x2000_0000, 0x1000_0000, 0),
            0x2000_0000
        );
        assert_eq!(rec, untouched);
        assert_eq!(
            r619fy_494f10(&a1, &mut rec, false, 0x2000_0000, 0x1000_0000, 0),
            0
        );
        assert_eq!(rec, untouched);
    }

    #[test]
    fn r619fy_4b2230_dump_zero_state_and_change_latch() {
        r619fy_anchor(R619FY_CODE[1], 0x13, &[0x8B, 0x15, 0x00, 0x1A, 0x74, 0x00]);
        r619fy_anchor(R619FY_CODE[1], 0x19, &[0xA1, 0x30, 0xB8, 0x72, 0x00]);
        r619fy_anchor(R619FY_CODE[1], 0x22, &[0xA3, 0x2C, 0xB8, 0x72, 0x00]);
        r619fy_anchor(R619FY_CODE[1], 0x27, &[0xA3, 0x00, 0x1A, 0x74, 0x00]);
        r619fy_anchor(R619FY_CODE[1], 0x34, &[0x8D, 0x95, 0xF4, 0xFE, 0xFF, 0xFF]);
        r619fy_anchor(R619FY_CODE[1], 0x3A, &[0xA1, 0x2C, 0xB8, 0x72, 0x00]);
        r619fy_anchor(R619FY_CODE[1], 0x47, &[0x8D, 0x85, 0xF4, 0xFE, 0xFF, 0xFF]);
        assert_eq!(R619FY_4B2230_DUMP_STATE, [[0u32; 3]; 7]);
        for &[previous, current, last] in &R619FY_4B2230_DUMP_STATE {
            let mut st = R619fy4b2230State {
                previous_72b82c: previous,
                current_72b830: current,
                last_741a00: last,
            };
            let hit = RefCell::new(0u32);
            let ret = r619fy_4b2230(
                || 5,
                &mut st,
                |_| {
                    *hit.borrow_mut() += 1;
                    1
                },
                |_, _| {
                    *hit.borrow_mut() += 1;
                    2
                },
                |_| {
                    *hit.borrow_mut() += 1;
                    3
                },
            );
            assert_eq!(ret, 0);
            assert_eq!(*hit.borrow(), 0);
            assert_eq!(
                st,
                R619fy4b2230State {
                    previous_72b82c: previous,
                    current_72b830: current,
                    last_741a00: last,
                }
            );
        }
        let mut st = R619fy4b2230State {
            previous_72b82c: 7,
            current_72b830: 0x1234,
            last_741a00: 0,
        };
        let log = RefCell::new(Vec::<&'static str>::new());
        let ret = r619fy_4b2230(
            || 5,
            &mut st,
            |v| {
                log.borrow_mut().push("select");
                assert_eq!(v, 0x1234);
                9
            },
            |v, buf| {
                log.borrow_mut().push("format");
                assert_eq!(v, 0x1234);
                assert_eq!(buf.len(), 260);
                buf[0] = 0x7B;
                buf[259] = 0xCC;
                2
            },
            |buf| {
                log.borrow_mut().push("finish");
                assert_eq!(buf[0], 0x7B);
                assert_eq!(buf[259], 0xCC);
                -3
            },
        );
        assert_eq!(ret, -3);
        assert_eq!(*log.borrow(), vec!["select", "format", "finish"]);
        assert_eq!(st.previous_72b82c, 0x1234);
        assert_eq!(st.last_741a00, 0x1234);
        assert_eq!(st.current_72b830, 0x1234);
        // now current == last: returns current and calls nobody.
        let hits = RefCell::new(0u32);
        let ret2 = r619fy_4b2230(
            || 1,
            &mut st,
            |_| {
                *hits.borrow_mut() += 1;
                0
            },
            |_, _| {
                *hits.borrow_mut() += 1;
                0
            },
            |_| {
                *hits.borrow_mut() += 1;
                0
            },
        );
        assert_eq!(ret2, 0x1234);
        assert_eq!(*hits.borrow(), 0);
        let mut st0 = R619fy4b2230State {
            previous_72b82c: 0,
            current_72b830: 0x1234,
            last_741a00: 0,
        };
        assert_eq!(
            r619fy_4b2230(|| 0, &mut st0, |_| panic!(), |_, _| panic!(), |_| panic!()),
            0
        );
        assert_eq!(st0.current_72b830, 0x1234);
        assert_eq!(st0.last_741a00, 0);
    }

    #[test]
    fn r619fy_55a520_dump_istable_and_atoi_edges() {
        r619fy_anchor(R619FY_CODE[2], 0x03, &[0x8A, 0x10]);
        r619fy_anchor(R619FY_CODE[2], 0x07, &[0x81, 0xE2, 0xFF, 0x00, 0x00, 0x00]);
        r619fy_anchor(
            R619FY_CODE[2],
            0x0D,
            &[0xF6, 0x82, 0x80, 0x41, 0x5C, 0x00, 0x02],
        );
        r619fy_anchor(R619FY_CODE[2], 0x1B, &[0x80, 0xF9, 0x2B]);
        r619fy_anchor(
            R619FY_CODE[2],
            0x32,
            &[0xF6, 0x83, 0x80, 0x41, 0x5C, 0x00, 0x20],
        );
        r619fy_anchor(R619FY_CODE[2], 0x3B, &[0x6B, 0xD2, 0x0A]);
        r619fy_anchor(R619FY_CODE[2], 0x4A, &[0x80, 0xF9, 0x2D]);
        r619fy_anchor(R619FY_CODE[2], 0x4F, &[0xF7, 0xDA]);
        assert_eq!(R619FY_55A520_ISTABLE.len(), 256);
        assert_eq!(
            r619fy_fnv64(&R619FY_55A520_ISTABLE),
            R619FY_55A520_ISTABLE_FNV64
        );
        assert_eq!(R619FY_55A520_ISTABLE[0], 0x00);
        assert_eq!(R619FY_55A520_ISTABLE[0x21], 0x0A); // ' ' = 0x20 -> index 0x21
        assert_eq!(R619FY_55A520_ISTABLE[0x30 + 1], 0x38); // '0'
        assert_eq!(R619FY_55A520_ISTABLE[0x30 + 1] & 0x20, 0x20);
        assert_eq!(R619FY_55A520_ISTABLE[0x39 + 1], 0x38); // '9'
        assert_eq!(R619FY_55A520_ISTABLE[0x39 + 1] & 0x20, 0x20);
        assert_eq!(R619FY_55A520_ISTABLE[0x41 + 1] & 0x20, 0); // 'A' not a digit here
        assert_eq!(r619fy_55a520(b"0"), 0);
        assert_eq!(r619fy_55a520(b"80"), 80);
        assert_eq!(r619fy_55a520(b"23000"), 23000);
        assert_eq!(r619fy_55a520(b"  42\t"), 42);
        assert_eq!(r619fy_55a520(b"\n\r\x0b\x0c +42"), 42);
        assert_eq!(r619fy_55a520(b"-42"), -42);
        assert_eq!(r619fy_55a520(b"  -007"), -7);
        assert_eq!(r619fy_55a520(b"abc"), 0);
        assert_eq!(r619fy_55a520(b"+"), 0);
        assert_eq!(r619fy_55a520(b"-"), 0);
        assert_eq!(r619fy_55a520(b"12x"), 12);
        assert_eq!(r619fy_55a520(b"2147483647"), i32::MAX);
        assert_eq!(r619fy_55a520(b"2147483648"), i32::MIN);
        assert_eq!(r619fy_55a520(b"-2147483648"), i32::MIN);
        assert_eq!(r619fy_55a520(&[]), 0);
    }

    #[test]
    fn r619fy_579da0_dump_sine_lookup_rotation_edges() {
        r619fy_anchor(R619FY_CODE[3], 0x12, &[0xC1, 0xF8, 0x06]);
        r619fy_anchor(R619FY_CODE[3], 0x15, &[0x83, 0xE1, 0x3F]);
        r619fy_anchor(R619FY_CODE[3], 0x1D, &[0x69, 0xC1, 0x7E, 0x48, 0x06, 0x00]);
        r619fy_anchor(R619FY_CODE[3], 0x27, &[0xC1, 0xF8, 0x09]);
        r619fy_anchor(R619FY_CODE[3], 0x33, &[0xC1, 0xF9, 0x15]);
        r619fy_anchor(R619FY_CODE[3], 0x49, &[0xC1, 0xF9, 0x15]);
        assert_eq!(R619FY_579DA0_IMUL, 411774);
        assert_eq!(R619FY_579DA0_LOOKUP.len(), 13);
        let lookup = |arg: i32| -> (i32, i32) {
            let (_, v7, v8) = *R619FY_579DA0_LOOKUP
                .iter()
                .find(|&&(a, _, _)| a == arg)
                .unwrap_or_else(|| panic!("no dump lookup for {arg}"));
            (v7, v8)
        };
        assert_eq!(lookup(0), (0, 65536));
        assert_eq!(lookup(1), (402, 65534));
        assert_eq!(lookup(64), (25079, 60547));
        assert_eq!(lookup(128), (46340, 46340));
        assert_eq!(lookup(256), (65536, 0));
        assert_eq!(lookup(512), (0, -65536));
        assert_eq!(lookup(768), (-65536, 0));
        let cases: [(i32, i32, i32); 15] = [
            (0x0000, 0, 65536),
            (0x0001, 6, 65536),
            (0x003F, 395, 65536),
            (0x0040, 402, 65534),
            (0x0041, 408, 65534),
            (0x007F, 797, 65532),
            (0x0080, 804, 65531),
            (0x0400, 6423, 65220),
            (0x1000, 25079, 60547),
            (0x2000, 46340, 46340),
            (0x3000, 60547, 25079),
            (0x4000, 65536, 0),
            (0x8000, 0, -65536),
            (0xC000, -65536, 0),
            (0x3FFF, 65536, 7),
        ];
        for (a1, want_a2, want_a3) in cases {
            let got = r619fy_579da0(a1, lookup);
            assert_eq!(got, (want_a2, want_a3), "a1={a1:#x}");
            assert_eq!(got.1, want_a3);
        }
        assert_eq!((0x6487E_i32.wrapping_mul(0x3F)) >> 9, 50667);
        assert_eq!((0x6487E_i32.wrapping_mul(0x04)) >> 9, 3216);
    }

    #[test]
    fn r619fy_410b10_dump_flag_zero_and_sign_flip_edges() {
        r619fy_anchor(R619FY_CODE[4], 0x0E, &[0x8B, 0x15, 0xF0, 0x4C, 0x7C, 0x00]);
        r619fy_anchor(
            R619FY_CODE[4],
            0x14,
            &[0xC7, 0x80, 0x04, 0x08, 0x00, 0x00, 0x49, 0xEE, 0xA0, 0x41],
        );
        r619fy_anchor(R619FY_CODE[4], 0x25, &[0x8A, 0x90, 0x07, 0x08, 0x00, 0x00]);
        r619fy_anchor(R619FY_CODE[4], 0x2B, &[0x80, 0xF2, 0x80]);
        r619fy_anchor(
            R619FY_CODE[4],
            0x37,
            &[0xF6, 0x80, 0xA9, 0x05, 0x00, 0x00, 0x02],
        );
        assert_eq!(R619FY_410B10_DWORD_804, 0x41A0_EE49);
        assert_eq!(R619FY_410B10_DWORD_804, 1_101_065_801);
        assert_eq!(R619FY_410B10_DUMP_7C4CF0, [0u32; 7]);
        for &flag in &R619FY_410B10_DUMP_7C4CF0 {
            for bit in [0u8, 2] {
                let mut obj = vec![0x5Au8; 2056];
                obj[R619FY_410B10_OFFSET_5A9] = bit;
                let mut want = obj.clone();
                want[0x804..0x808].copy_from_slice(&[0x49, 0xEE, 0xA0, 0x41]);
                if bit & 2 != 0 {
                    want[0x807] ^= 0x80;
                }
                let base = obj.as_ptr();
                let ret = r619fy_410b10(&mut obj, flag);
                assert_eq!(ret.as_ptr(), base);
                assert_eq!(obj, want);
                assert_eq!(obj[0x807], if bit & 2 != 0 { 0xC1 } else { 0x41 });
            }
        }
        for (flag, bit, want_byte) in [(1u32, 0u8, 0xC1u8), (1, 2, 0x41), (0, 0, 0x41)] {
            let mut obj = vec![0x5Au8; 2056];
            obj[R619FY_410B10_OFFSET_5A9] = bit;
            r619fy_410b10(&mut obj, flag);
            assert_eq!(&obj[0x804..0x808], &[0x49, 0xEE, 0xA0, want_byte]);
        }
    }

    #[test]
    fn r619fy_418d60_dump_zero_count_and_predicate_edges() {
        r619fy_anchor(R619FY_CODE[5], 0x20, &[0x3B, 0x05, 0x78, 0x1A, 0x66, 0x00]);
        r619fy_anchor(
            R619FY_CODE[5],
            0x2B,
            &[0x8B, 0x04, 0x85, 0x08, 0x1C, 0x66, 0x00],
        );
        r619fy_anchor(
            R619FY_CODE[5],
            0x32,
            &[0xF6, 0x80, 0xA8, 0x05, 0x00, 0x00, 0x04],
        );
        r619fy_anchor(
            R619FY_CODE[5],
            0x45,
            &[0x83, 0xB8, 0x84, 0x06, 0x00, 0x00, 0x04],
        );
        assert_eq!(R619FY_418D60_DUMP_COUNT, [0u32; 7]);
        assert_eq!(R619FY_418D60_DUMP_PTR0, [0u32; 7]);
        let good = R619fy418d60Object {
            byte_5a8: 0,
            dword_684: 4,
        };
        for &c in &R619FY_418D60_DUMP_COUNT {
            assert_eq!(r619fy_418d60(c as i32, &[good]), 0);
        }
        let objs = [
            R619fy418d60Object {
                byte_5a8: 0x00,
                dword_684: 4,
            }, // yes
            R619fy418d60Object {
                byte_5a8: 0x04,
                dword_684: 4,
            }, // bit 2 set
            R619fy418d60Object {
                byte_5a8: 0x00,
                dword_684: 5,
            }, // wrong state
            R619fy418d60Object {
                byte_5a8: 0xFB,
                dword_684: 4,
            }, // bit 2 clear
            R619fy418d60Object {
                byte_5a8: 0xFF,
                dword_684: 4,
            }, // bit 2 set
            R619fy418d60Object {
                byte_5a8: 0x04,
                dword_684: 4,
            }, // bit 2 set
            R619fy418d60Object {
                byte_5a8: 0x00,
                dword_684: 0x84,
            }, // wrong state
        ];
        assert_eq!(r619fy_418d60(objs.len() as i32, &objs), 2);
        assert_eq!(r619fy_418d60(1, &objs), 1);
        assert_eq!(r619fy_418d60(2, &objs), 1);
        assert_eq!(r619fy_418d60(3, &objs), 1);
        assert_eq!(r619fy_418d60(0, &objs), 0);
        assert_eq!(r619fy_418d60(-1, &objs), 0);
    }

    #[test]
    fn r619fy_4a76a0_fields_and_rounded_half_edges() {
        r619fy_anchor(R619FY_CODE[6], 0x0E, &[0x8B, 0x50, 0x68]);
        r619fy_anchor(R619FY_CODE[6], 0x11, &[0xC1, 0xE2, 0x04]);
        r619fy_anchor(R619FY_CODE[6], 0x17, &[0x8B, 0x40, 0x24]);
        r619fy_anchor(R619FY_CODE[6], 0x1A, &[0xC1, 0xF8, 0x10]);
        r619fy_anchor(R619FY_CODE[6], 0x1F, &[0x83, 0xC0, 0x10]);
        r619fy_anchor(R619FY_CODE[6], 0x28, &[0x8B, 0x50, 0x28]);
        r619fy_anchor(R619FY_CODE[6], 0x3A, &[0x8B, 0x52, 0x26]);
        r619fy_anchor(R619FY_CODE[6], 0x4D, &[0xE8, 0x1E, 0x50, 0x04, 0x00]);
        let run = |f: R619fy4a76a0Fields| {
            let got = RefCell::new(None);
            let ret = r619fy_4a76a0(&f, |y, x| {
                *got.borrow_mut() = Some((y, x));
                0xBEEF
            });
            assert_eq!(ret, 0xBEEF);
            let out = got.borrow().expect("dispatched");
            out
        };
        assert_eq!(
            run(R619fy4a76a0Fields {
                dword_24: 0x1234_0000,
                dword_26: 0x0005_0000,
                dword_28: 0x0007_0000,
                dword_68: 2,
            }),
            (8, 4708)
        );
        assert_eq!(
            run(R619fy4a76a0Fields {
                dword_24: 0x8000_0000u32 as i32,
                dword_26: 0xFFFE_0000u32 as i32,
                dword_28: 0xFFFD_0000u32 as i32,
                dword_68: 1,
            }),
            (-3, -32736)
        );
        assert_eq!(
            run(R619fy4a76a0Fields {
                dword_24: 0,
                dword_26: 0,
                dword_28: 5 << 16,
                dword_68: 0,
            }),
            (2, 16)
        );
        assert_eq!(
            run(R619fy4a76a0Fields {
                dword_24: 0,
                dword_26: 0,
                dword_28: (-1) << 16,
                dword_68: 0,
            }),
            (0, 16)
        );
    }

    #[test]
    fn r619fy_4ca2f0_dump_state_reload_accumulate() {
        r619fy_anchor(R619FY_CODE[7], 0x0C, &[0xB9, 0xB8, 0x54, 0x7C, 0x00]);
        r619fy_anchor(R619FY_CODE[7], 0x11, &[0xBB, 0xC0, 0x54, 0x7C, 0x00]);
        r619fy_anchor(R619FY_CODE[7], 0x16, &[0xBA, 0xB4, 0x54, 0x7C, 0x00]);
        r619fy_anchor(R619FY_CODE[7], 0x1B, &[0xB8, 0xBC, 0x54, 0x7C, 0x00]);
        r619fy_anchor(R619FY_CODE[7], 0x2A, &[0x8B, 0x15, 0xC0, 0x54, 0x7C, 0x00]);
        r619fy_anchor(R619FY_CODE[7], 0x38, &[0x03, 0x0D, 0xB4, 0x54, 0x7C, 0x00]);
        r619fy_anchor(R619FY_CODE[7], 0x4D, &[0x83, 0x45, 0xFC, 0x68]);
        for i in 0..7 {
            let src = R619FY_4CA2F0_DUMP_SRC_853A00[i];
            let mut state = R619FY_4CA2F0_DUMP_STATE_7C54B4[i];
            let ret = r619fy_4ca2f0(&src, &mut state, 0x1234_5678);
            assert_eq!(ret, 0x1234_5678);
            let want = [
                src[1],
                src[3].wrapping_add(src[1]),
                src[0],
                src[2].wrapping_add(src[0]),
            ];
            assert_eq!(state, want, "dump {i}");
        }
        assert_eq!(R619FY_4CA2F0_DUMP_STATE_7C54B4[0], [0x78, 0x7F8, 0, 0xF00]);
        let mut st = R619FY_4CA2F0_DUMP_STATE_7C54B4[2];
        r619fy_4ca2f0(&R619FY_4CA2F0_DUMP_SRC_853A00[2], &mut st, 0);
        assert_eq!(st, [0, 0x870, 0, 0xF00]);
        let mut st = R619FY_4CA2F0_DUMP_STATE_7C54B4[5];
        r619fy_4ca2f0(&R619FY_4CA2F0_DUMP_SRC_853A00[5], &mut st, 0);
        assert_eq!(st, [0, 0x1E0, 0, 0x280]);
        // pairfinal is already at the post-call state: applying it again is a fixed point.
        let mut st = R619FY_4CA2F0_DUMP_STATE_7C54B4[0];
        r619fy_4ca2f0(&R619FY_4CA2F0_DUMP_SRC_853A00[0], &mut st, 0);
        assert_eq!(st, R619FY_4CA2F0_DUMP_STATE_7C54B4[0]);
        let mut wrap = [u32::MAX, u32::MAX, u32::MAX, u32::MAX];
        r619fy_4ca2f0(&[u32::MAX, 2, u32::MAX, 1], &mut wrap, 0);
        assert_eq!(wrap, [2, 3, u32::MAX, u32::MAX.wrapping_add(u32::MAX)]);
    }

    #[test]
    fn r619fy_5452c1_dump_strings_and_open_probe_loop() {
        r619fy_anchor(R619FY_CODE[8], 0x19, &[0xB8, 0x1D, 0x9E, 0x5A, 0x00]);
        r619fy_anchor(R619FY_CODE[8], 0x1F, &[0xB8, 0x14, 0x6A, 0x9E, 0x00]);
        r619fy_anchor(R619FY_CODE[8], 0x25, &[0xE8, 0x95, 0x0B, 0x00, 0x00]);
        r619fy_anchor(R619FY_CODE[8], 0x2D, &[0xBA, 0x26, 0x9E, 0x5A, 0x00]);
        r619fy_anchor(R619FY_CODE[8], 0x37, &[0xE8, 0x1B, 0x0E, 0x00, 0x00]);
        assert_eq!(R619FY_5452C1_FMT, b"%04X.prf");
        assert_eq!(R619FY_5452C1_MODE, b"rt");
        assert_eq!(R619FY_5452C1_FMT_ADDR, 0x005A_9E1D);
        assert_eq!(R619FY_5452C1_MODE_ADDR, 0x005A_9E26);
        for row in &R619FY_5452C1_DUMP_BUF16 {
            assert_eq!(row, &[0u8; 16]);
        }
        let seen = RefCell::new(Vec::<Vec<u8>>::new());
        let mut buf = Vec::new();
        let ret = r619fy_5452c1(&mut buf, |name| {
            seen.borrow_mut().push(name.to_vec());
            seen.borrow().len() <= 10
        });
        assert_eq!(ret, 0);
        let seen = seen.into_inner();
        assert_eq!(seen.len(), 11);
        assert_eq!(seen[0], b"0000.prf\0");
        assert_eq!(seen[1], b"0001.prf\0");
        assert_eq!(seen[10], b"000A.prf\0");
        assert_eq!(buf, b"000A.prf\0");
        let mut names = Vec::new();
        let mut buf = Vec::new();
        let ret = r619fy_5452c1(&mut buf, |name| {
            names.push(name.to_vec());
            names.len() < 3
        });
        assert_eq!(ret, 0);
        assert_eq!(
            names,
            vec![
                b"0000.prf\0".to_vec(),
                b"0001.prf\0".to_vec(),
                b"0002.prf\0".to_vec()
            ]
        );
        assert_eq!(buf, b"0002.prf\0");
        // open always succeeds would loop forever; stop after 0x10000 to check width.
        let seen2 = RefCell::new(Vec::<String>::new());
        let mut buf = Vec::new();
        let ret = r619fy_5452c1(&mut buf, |name| {
            let s = String::from_utf8(name[..name.len() - 1].to_vec()).unwrap();
            seen2.borrow_mut().push(s);
            seen2.borrow().len() <= 0x10000
        });
        assert_eq!(ret, 0);
        let s2 = seen2.into_inner();
        assert_eq!(s2.len(), 0x10001);
        assert_eq!(s2[0x10000], "10000.prf");
    }

    #[test]
    fn r619fy_54b950_dump_count_and_remove_shift() {
        r619fy_anchor(R619FY_CODE[9], 0x09, &[0x8B, 0x0D, 0x72, 0xF3, 0x9E, 0x00]);
        r619fy_anchor(R619FY_CODE[9], 0x0F, &[0xC1, 0xF9, 0x18]);
        r619fy_anchor(R619FY_CODE[9], 0x1A, &[0x3B, 0x9A, 0x88, 0xF3, 0x9E, 0x00]);
        r619fy_anchor(R619FY_CODE[9], 0x28, &[0xFE, 0x0D, 0x75, 0xF3, 0x9E, 0x00]);
        r619fy_anchor(R619FY_CODE[9], 0x49, &[0x8B, 0x8A, 0x88, 0xF3, 0x9E, 0x00]);
        r619fy_anchor(R619FY_CODE[9], 0x50, &[0x89, 0x8A, 0x84, 0xF3, 0x9E, 0x00]);
        assert_eq!(R619FY_54B950_TAIL, 0x0054_B875);
        r619fy_anchor(R619FY_CODE[9], 0x14, &[0x0F, 0x8D, 0x0B, 0xFF, 0xFF, 0xFF]);
        r619fy_anchor(R619FY_CODE[9], 0x40, &[0x0F, 0x8D, 0xDF, 0xFE, 0xFF, 0xFF]);
        for i in 0..7 {
            let word = R619FY_54B950_DUMP_WORD_9EF372[i];
            let count = (word >> 24) as u8;
            assert_eq!(count, if i == 5 { 0 } else { 1 });
            let original = R619FY_54B950_DUMP_ENTRIES_9EF388[i];
            let mut c = count;
            let mut e = original;
            // A non-first entry (and entries beyond count) must not match.
            r619fy_54b950(0x0054_A8AC, &mut c, &mut e);
            assert_eq!(c, count, "dump {i}");
            assert_eq!(e, original, "dump {i}");
            if count == 1 {
                let mut c = count;
                let mut e = original;
                r619fy_54b950(0x0042_F350, &mut c, &mut e);
                assert_eq!(c, 0);
                assert_eq!(e, original);
            }
            if count == 0 {
                let mut c = count;
                let mut e = original;
                r619fy_54b950(0, &mut c, &mut e);
                assert_eq!(c, 0);
                assert_eq!(e, original);
            }
        }
        let mut c = 3u8;
        let mut e = [0x10, 0x20, 0x30, 0x40];
        r619fy_54b950(0x20, &mut c, &mut e);
        assert_eq!(c, 2);
        assert_eq!(e, [0x10, 0x30, 0x30, 0x40]);
        let mut c = 3u8;
        let mut e = [0x10, 0x20, 0x30, 0x40];
        r619fy_54b950(0x10, &mut c, &mut e);
        assert_eq!(c, 2);
        assert_eq!(e, [0x20, 0x30, 0x30, 0x40]);
        let mut c = 3u8;
        let mut e = [0x10, 0x20, 0x30, 0x40];
        r619fy_54b950(0x30, &mut c, &mut e);
        assert_eq!(c, 2);
        assert_eq!(e, [0x10, 0x20, 0x30, 0x40]);
        let mut c = 0xFFu8; // sign-extended count -1 -> loop skipped
        let mut e = [0x10, 0x20];
        r619fy_54b950(0x10, &mut c, &mut e);
        assert_eq!(c, 0xFF);
        assert_eq!(e, [0x10, 0x20]);
    }

    #[test]
    fn r619fy_54c190_dump_magic_kind_and_field_select() {
        r619fy_anchor(R619FY_CODE[10], 0x04, &[0xE8, 0x07, 0xFC, 0xFF, 0xFF]);
        r619fy_anchor(R619FY_CODE[10], 0x0B, &[0x83, 0xF8, 0x01]);
        r619fy_anchor(R619FY_CODE[10], 0x12, &[0x83, 0xF8, 0x02]);
        r619fy_anchor(R619FY_CODE[10], 0x26, &[0x0F, 0xC8]);
        r619fy_anchor(R619FY_CODE[10], 0x28, &[0xF7, 0xD9]);
        r619fy_anchor(R619FY_CODE[10], 0x31, &[0xD3, 0xE8]);
        assert_eq!(R619FY_54C190_MAGIC_C0FB, 0x0000_C0FB);
        assert_eq!(R619FY_54C190_MAGIC_BIGF, 0x4249_4746);
        let c0fb = [
            0xC0u8, 0xFB, 0xAA, 0xBB, 0x12, 0x34, 0x56, 0x78, 0x9A, 0xBC, 0xDE, 0xF0,
        ];
        assert_eq!(r619fy_54bda0_kind(&c0fb), 1);
        assert_eq!(r619fy_54c190(&c0fb), 0x1234);
        // It is still kind 1 when the word is 0xC0FB at byte 0.
        let bigf = [
            0x42u8, 0x49, 0x47, 0x46, 0x00, 0x00, 0x00, 0x00, 0xDE, 0xAD, 0xBE, 0xEF,
        ];
        assert_eq!(r619fy_54bda0_kind(&bigf), 2);
        assert_eq!(r619fy_54c190(&bigf), 0xDEAD_BEEF);
        assert_eq!(r619fy_54c190(&[0u8; 12]), 0);
        let other = [
            0x42u8, 0x49, 0x47, 0x46, 0xFF, 0xFF, 0, 0, 0x01, 0x02, 0x03, 0x04,
        ];
        assert_eq!(r619fy_54c190(&other), 0x0102_0304);
        let not_kind = [0xC0u8, 0x00, 0, 0, 0x12, 0x34, 0, 0, 0, 0, 0, 0];
        assert_eq!(r619fy_54bda0_kind(&not_kind), 0);
        assert_eq!(r619fy_54c190(&not_kind), 0);
        assert_eq!(r619fy_54bda0_kind(&[0x00u8; 4]), 0);
    }

    #[test]
    fn r619fy_55e890_dump_zero_globals_and_three_return_paths() {
        r619fy_anchor(R619FY_CODE[11], 0x01, &[0x68, 0x78, 0xEB, 0x9E, 0x00]);
        r619fy_anchor(R619FY_CODE[11], 0x06, &[0x89, 0x15, 0x5C, 0xEB, 0x9E, 0x00]);
        r619fy_anchor(R619FY_CODE[11], 0x0F, &[0x68, 0x50, 0xE4, 0x55, 0x00]);
        r619fy_anchor(R619FY_CODE[11], 0x14, &[0x89, 0x15, 0x6C, 0xEB, 0x9E, 0x00]);
        r619fy_anchor(R619FY_CODE[11], 0x38, &[0xE8, 0xD1, 0xD1, 0x02, 0x00]);
        r619fy_anchor(
            R619FY_CODE[11],
            0x41,
            &[0x83, 0x3D, 0x78, 0xEB, 0x9E, 0x00, 0x00],
        );
        r619fy_anchor(R619FY_CODE[11], 0x4A, &[0xB8, 0x07, 0x00, 0x00, 0x00]);
        r619fy_anchor(R619FY_CODE[11], 0x51, &[0xB8, 0x0A, 0x00, 0x00, 0x00]);
        assert_eq!(R619FY_55E890_DUMP_STATE, [[0u32; 12]; 7]);
        assert_eq!(R619FY_55E890_CTX_ADDR, 0x009E_EB54);
        assert_eq!(R619FY_55E890_CALLBACK, 0x0055_E450);
        assert_eq!(R619FY_55E890_OUT_ADDR, 0x009E_EB78);
        let mut state = [0xAAu32; 12];
        let mut args_seen = Vec::new();
        let ret = r619fy_55e890(&mut state, 0x1234, 0x5678, |args, out| {
            args_seen.push(args);
            *out = 1;
            0
        });
        assert_eq!(ret, 0);
        assert_eq!(
            args_seen,
            vec![[0x009E_EB54, 0x1234, 0x0055_E450, 0, 0x009E_EB78]]
        );
        assert_eq!(
            state,
            [0xAA, 0xAA, 0x5678, 0, 0xAA, 0xAA, 0, 0xAA, 0, 1, 0, 0]
        );
        let mut state = [0u32; 12];
        assert_eq!(r619fy_55e890(&mut state, 1, 2, |_, _| 5), 10);
        let mut state = [0xAAu32; 12];
        let ret = r619fy_55e890(&mut state, 1, 2, |_, _| 0);
        assert_eq!(ret, 0); // 9EEB78 kept 0xAA => non-zero out
        assert_eq!(state[9], 0xAA);
        let mut state = [0u32; 12];
        let ret = r619fy_55e890(&mut state, 1, 2, |_, _| 0);
        assert_eq!(ret, 7);
        assert_eq!(state[9], 0);
        let mut state = [0x11u32; 12];
        let ret = r619fy_55e890(&mut state, 0x9E, 0x77, |args, _| {
            assert_eq!(args[0], 0x009E_EB54);
            assert_eq!(args[1], 0x9E);
            assert_eq!(args[2], 0x0055_E450);
            assert_eq!(args[3], 0);
            assert_eq!(args[4], 0x009E_EB78);
            0
        });
        assert_eq!(ret, 0);
        assert_eq!(state[2], 0x77);
        assert_eq!(state[3], 0);
        assert_eq!(state[6], 0);
        assert_eq!(state[8], 0);
        assert_eq!(state[10], 0);
        assert_eq!(state[11], 0);
        assert_eq!(state[0], 0x11);
        assert_eq!(state[1], 0x11);
        assert_eq!(state[4], 0x11);
        assert_eq!(state[5], 0x11);
        assert_eq!(state[7], 0x11);
    }

    #[test]
    fn r619fy_568500_dump_pointers_and_handler_registration() {
        r619fy_anchor(R619FY_CODE[12], 0x05, &[0x8B, 0x15, 0x44, 0x03, 0x9F, 0x00]);
        r619fy_anchor(R619FY_CODE[12], 0x0C, &[0x8B, 0x0D, 0x40, 0x03, 0x9F, 0x00]);
        r619fy_anchor(R619FY_CODE[12], 0x14, &[0xFF, 0x15, 0x94, 0x6D, 0x9E, 0x00]);
        r619fy_anchor(R619FY_CODE[12], 0x30, &[0x66, 0xA1, 0x70, 0x6D, 0x9E, 0x00]);
        r619fy_anchor(R619FY_CODE[12], 0x3B, &[0xE8, 0x0C, 0x45, 0x01, 0x00]);
        r619fy_anchor(R619FY_CODE[12], 0x40, &[0x89, 0x1D, 0x58, 0x03, 0x9F, 0x00]);
        assert_eq!(
            R619FY_568500_DUMP_PTR_9E6D94,
            [
                0x1BEF_1D98,
                0x1BE2_1D98,
                0x1BE2_1D98,
                0x1BE3_1D98,
                0x1BE1_1D98,
                0x1C0B_1D98,
                0x1926_1D98
            ]
        );
        assert_eq!(R619FY_568500_DUMP_9F0340, [0xFFFF_FFFF; 7]);
        assert_eq!(R619FY_568500_DUMP_9F0344, [0xFFFF_FFFF; 7]);
        assert_eq!(R619FY_568500_WORD_9E6D70, 0x5622);
        assert_eq!(
            R619FY_568500_HANDLERS,
            [0x0054_B488, 0x0054_B4AC, 0x0054_B4F4]
        );
        let mut seen_first = Vec::new();
        let mut seen_init = Vec::new();
        let mut out = [0xAAu32; 3];
        let ret = r619fy_568500(
            7,
            |a1, a, b| {
                seen_first.push((a1, a, b));
                1
            },
            |arg| {
                seen_init.push(arg);
                5
            },
            &mut out,
        );
        assert_eq!(ret, 5);
        assert_eq!(seen_first, vec![(7, 0xFFFF_FFFF, 0xFFFF_FFFF)]);
        assert_eq!(seen_init, vec![0x5622]);
        assert_eq!(out, R619FY_568500_HANDLERS);
        for i in 0..7 {
            let mut out = R619FY_568500_DUMP_9F0358[i];
            let ret = r619fy_568500(
                1,
                |_, _, _| 0,
                |arg| {
                    assert_eq!(arg, 0x5622);
                    0
                },
                &mut out,
            );
            assert_eq!(ret, 0);
            assert_eq!(out, R619FY_568500_HANDLERS, "dump {i}");
            assert_eq!(
                R619FY_568500_DUMP_9F0358[i] == R619FY_568500_HANDLERS,
                i != 5
            );
        }
        let mut out = [9u32; 3];
        let called = RefCell::new(false);
        let ret = r619fy_568500(
            0,
            |_, _, _| 77,
            |_| {
                *called.borrow_mut() = true;
                0
            },
            &mut out,
        );
        assert_eq!(ret, 77);
        assert!(!*called.borrow());
        assert_eq!(out, [9u32; 3]);
    }

    #[test]
    fn r619fy_580440_dump_globals_alloc_probe_and_main_exit() {
        r619fy_anchor(R619FY_CODE[13], 0x04, &[0x8B, 0x15, 0xC0, 0x61, 0x5C, 0x00]);
        r619fy_anchor(R619FY_CODE[13], 0x0A, &[0x83, 0xC2, 0x03]);
        r619fy_anchor(R619FY_CODE[13], 0x0D, &[0x80, 0xE2, 0xFC]);
        r619fy_anchor(R619FY_CODE[13], 0x10, &[0xE8, 0xDB, 0xC9, 0xFE, 0xFF]);
        r619fy_anchor(R619FY_CODE[13], 0x15, &[0x39, 0xC2]);
        r619fy_anchor(R619FY_CODE[13], 0x17, &[0x73, 0x16]);
        r619fy_anchor(R619FY_CODE[13], 0x1A, &[0xE8, 0x21, 0xCA, 0xFE, 0xFF]);
        r619fy_anchor(R619FY_CODE[13], 0x1F, &[0xA1, 0xC0, 0x61, 0x5C, 0x00]);
        r619fy_anchor(R619FY_CODE[13], 0x29, &[0x29, 0xC4]);
        r619fy_anchor(R619FY_CODE[13], 0x2B, &[0x89, 0xE0]);
        r619fy_anchor(R619FY_CODE[13], 0x39, &[0xA3, 0xC4, 0x61, 0x5C, 0x00]);
        r619fy_anchor(R619FY_CODE[13], 0x43, &[0x8B, 0x15, 0x44, 0xE3, 0xA1, 0x00]);
        r619fy_anchor(R619FY_CODE[13], 0x49, &[0xA1, 0x40, 0xE3, 0xA1, 0x00]);
        r619fy_anchor(R619FY_CODE[13], 0x4E, &[0xE8, 0x4D, 0x79, 0xF7, 0xFF]);
        r619fy_anchor(R619FY_CODE[13], 0x53, &[0xE8, 0x1C, 0x67, 0xFC, 0xFF]);
        assert_eq!(R619FY_580440_DUMP_5C61C0, [0u32; 7]);
        assert_eq!(R619FY_580440_DUMP_5C61C4, [0x0019_FE5C; 7]);
        assert_eq!(R619FY_580440_DUMP_A1E340, [1u32; 7]);
        assert_eq!(
            R619FY_580440_DUMP_A1E344,
            [0x1C00CC, 0x1E00CC, 0x1E00CC, 0x1F00CC, 0x1E00CC, 0x1F00E4, 0x1E00E4]
        );
        assert_eq!(R619FY_580440_DUMP_5C5F4C, [0x0056_0AFC; 7]);
        // Dump scenario: size 0, stackavail 1 => aligned 0 takes the alloca branch
        // (0 < 1), esp is unchanged => the stored word equals the dumped 0x19FE5C.
        for i in 0..7 {
            let log = RefCell::new(Vec::<&'static str>::new());
            let out = r619fy_580440(
                R619FY_580440_DUMP_5C61C0[i],
                1,
                R619FY_580440_DUMP_5C61C4[i],
                R619FY_580440_DUMP_A1E340[i],
                R619FY_580440_DUMP_A1E344[i],
                |n| {
                    log.borrow_mut().push("probe");
                    assert_eq!(n, 0);
                },
                |argc, argv| {
                    log.borrow_mut().push("main");
                    assert_eq!(argc, 1);
                    assert_eq!(argv, R619FY_580440_DUMP_A1E344[i]);
                },
                || log.borrow_mut().push("exit"),
            );
            assert_eq!(out.allocated, true);
            assert_eq!(out.probe_arg, Some(0));
            assert_eq!(out.word_5c61c4, R619FY_580440_DUMP_5C61C4[i]);
            assert_eq!(*log.borrow(), vec!["probe", "main", "exit"]);
        }
        let log = RefCell::new(Vec::<&'static str>::new());
        let out = r619fy_580440(
            5,
            0x100,
            0x2000,
            1,
            0x3000,
            |n| {
                assert_eq!(n, 8);
                log.borrow_mut().push("probe");
            },
            |argc, argv| {
                assert_eq!((argc, argv), (1, 0x3000));
                log.borrow_mut().push("main");
            },
            || log.borrow_mut().push("exit"),
        );
        assert_eq!(out.allocated, true);
        assert_eq!(out.probe_arg, Some(8));
        assert_eq!(out.buffer_start, 0x1FF8);
        assert_eq!(out.word_5c61c4, 0x1FFD);
        assert_eq!(out.main_argc, 1);
        assert_eq!(out.main_argv, 0x3000);
        assert_eq!(*log.borrow(), vec!["probe", "main", "exit"]);
        // aligned == stackavail: unsigned `jae` skips the alloca/probe branch.
        let out = r619fy_580440(
            5,
            8,
            0x2000,
            1,
            0x3000,
            |_| panic!("must not probe"),
            |_, _| {},
            || {},
        );
        assert_eq!(out.allocated, false);
        assert_eq!(out.probe_arg, None);
        assert_eq!(out.buffer_start, 0);
        assert_eq!(out.word_5c61c4, 5);
        assert!(out.ran_main && out.called_exit);
        // aligned == stackavail - 1: allocates.
        let out = r619fy_580440(5, 9, 0x2000, 1, 0x3000, |_| {}, |_, _| {}, || {});
        assert_eq!(out.allocated, true);
        assert_eq!(out.word_5c61c4, 0x1FFD);
        // align-up edges: 253 -> 0x100, 254 -> 0x100, 0xFFFFFFFD -> 0.
        assert_eq!(
            r619fy_580440(
                253,
                0x101,
                0x1000,
                0,
                0,
                |n| assert_eq!(n, 0x100),
                |_, _| {},
                || {}
            )
            .allocated,
            true
        );
        assert_eq!(
            r619fy_580440(
                254,
                0x101,
                0x1000,
                0,
                0,
                |n| assert_eq!(n, 0x100),
                |_, _| {},
                || {}
            )
            .word_5c61c4,
            0x1000 - 0x100 + 254
        );
        let out = r619fy_580440(
            0xFFFF_FFFD,
            1,
            0x1000,
            0,
            0,
            |n| assert_eq!(n, 0),
            |_, _| {},
            || {},
        );
        assert_eq!(out.allocated, true);
        assert_eq!(out.word_5c61c4, 0x1000u32.wrapping_add(0xFFFF_FFFD));
        let out = r619fy_580440(0xFFFF_FFFD, 0, 0x1000, 0, 0, |_| panic!(), |_, _| {}, || {});
        assert_eq!(out.allocated, false);
        assert_eq!(out.word_5c61c4, 0xFFFF_FFFD);
        assert_eq!(R619FY_580440_MAIN, 0x004F_7DE0);
        assert_eq!(R619FY_580440_EXIT, 0x0054_6BB4);
    }
}
