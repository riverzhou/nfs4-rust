//! Round 621 Batch GL -- dump-numeric alignment of 14 functions (114-117 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! The dump globals/tables quoted in the tests were read through the same kit.
//! `sub_4EC610` additionally has an initialized 1024-entry table visible at
//! 0x0081156C in 6/7 dumps (all zero in the `dialog` capture).

#![allow(dead_code)]

pub const R621GL_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R621GL_NAMES: [&str; 14] = [
    "sub_4F1EF0",
    "sub_4F2320",
    "sub_570A40",
    "sub_4040A0",
    "sub_508590",
    "sub_529F50",
    "sub_415B30",
    "sub_4608C0",
    "sub_4EC610",
    "sub_4F7C50",
    "sub_417570",
    "sub_4B7CF0",
    "sub_4F2C20",
    "sub_56BD50",
];

pub const R621GL_EAS: [u32; 14] = [
    0x004F1EF0, 0x004F2320, 0x00570A40, 0x004040A0, 0x00508590, 0x00529F50, 0x00415B30, 0x004608C0,
    0x004EC610, 0x004F7C50, 0x00417570, 0x004B7CF0, 0x004F2C20, 0x0056BD50,
];

pub const R621GL_SIZES: [u16; 14] = [
    114, 114, 114, 115, 115, 115, 116, 116, 116, 116, 117, 117, 117, 117,
];

pub const R621GL_CODE_SHA256: [&str; 14] = [
    "28634911d0094be83891b0e6eb301a13e56bc1601b8bda1dcf671ff922ac4405",
    "57b5197d125b5c2be6956acf37e62a9ff9eadddaeda82f4b2e1394b43044cd12",
    "52e52d0eaf2bac033c572f773919b6c9702d59d599d2e8bc7e11e5fe3d155219",
    "89370979843413fef714350e925ba06f4158f4b63cfc80cc4a7bb57a11cb8f55",
    "ad422ffb76c5af48905ae0bdf93dbd2f1ada952efe941840bd11e503e9ae1e45",
    "15ba1b53932f262208733dfe03e8e8800e0690d6dfe811db35ae86937068ab0a",
    "415d141bf6440388c438a7d4611bdb9768e2421749ecaf95566989f17d9a6d18",
    "80be8c34cb3f76b12c49fd8c7ee14b9337641eb7573ecaf78678db35608e29d4",
    "73af6ee075167f0c9fee2647aeb5bcfaf2f024242e8310717590a95d8acbed82",
    "95fc34f7456371c2cb1f10c608029c9682310402625770f1c3261347ec51212d",
    "7e3281a7e2ee5ce4048025393e26f2ca95be395ec125e1aaa1365fbc02c6133c",
    "da5c97e6873b0d49aeef3efba2813cb15e60f21655c0146adf19946470b30d31",
    "c5443a77c76bdbea06b47197ef86ea28ed56d9b0417a87b657cc66e8dbf0be87",
    "22c5e4d8b94482db475ceb9c42a03d6bd3c1c1c5580fa54b26e868454f52952e",
];

pub const R621GL_CODE_FNV64: [u64; 14] = [
    0x4D38_8C75_674F_2F4F,
    0xB17A_5F94_9117_943E,
    0x9AB4_55CC_DE54_E0FF,
    0xF554_B8A8_5AC9_4878,
    0x04EB_443B_CA77_6455,
    0x7C48_5B7E_7346_2669,
    0xD47A_4A43_C6A0_4D84,
    0xC39B_B454_7DEC_FA38,
    0x477F_4AE5_4450_C436,
    0xDC2A_9CEA_60CF_1984,
    0xBDCB_B608_6A7F_5321,
    0x8944_F682_4235_3B4E,
    0x5FC9_8603_9C8D_5477,
    0xF232_E857_EA1C_07A9,
];

pub const R621GL_CODE: [&[u8]; 14] = [
    &[
        0x53, 0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55,
        0xFC, 0x83, 0x3D, 0x00, 0x3E, 0x82, 0x00, 0x02, 0x75, 0x4F, 0x83, 0x7D, 0xF8, 0x00, 0x74,
        0x49, 0x8B, 0x55, 0xF8, 0xB9, 0x6C, 0x3D, 0x82, 0x00, 0xBB, 0x06, 0x04, 0x00, 0x00, 0xB8,
        0x48, 0x3D, 0x82, 0x00, 0xE8, 0x8A, 0x53, 0x06, 0x00, 0x85, 0xC0, 0x74, 0x24, 0x8B, 0x7D,
        0xFC, 0xB9, 0x14, 0x00, 0x00, 0x00, 0xBE, 0x6C, 0x3D, 0x82, 0x00, 0x57, 0x89, 0xC8, 0xC1,
        0xE9, 0x02, 0xF2, 0xA5, 0x8A, 0xC8, 0x80, 0xE1, 0x03, 0xF2, 0xA4, 0x5F, 0xB8, 0x01, 0x00,
        0x00, 0x00, 0xEB, 0x0C, 0xB8, 0xF9, 0x02, 0x00, 0x00, 0xE8, 0x98, 0x00, 0xF9, 0xFF, 0x31,
        0xC0, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x57, 0x55, 0x89, 0xE5, 0x66, 0x83, 0x3D, 0x0C, 0x65, 0x82, 0x00, 0x00, 0x0F, 0x84,
        0x5B, 0x00, 0x00, 0x00, 0x66, 0x83, 0x3D, 0x0E, 0x65, 0x82, 0x00, 0x00, 0x75, 0x51, 0x83,
        0x3D, 0xD4, 0x44, 0x82, 0x00, 0x00, 0x74, 0x48, 0x83, 0x3D, 0x18, 0x65, 0x82, 0x00, 0x03,
        0x75, 0x3F, 0x83, 0x3D, 0x1C, 0x65, 0x82, 0x00, 0x02, 0x74, 0x2E, 0xA1, 0x00, 0x3E, 0x82,
        0x00, 0xE8, 0xCE, 0x04, 0x00, 0x00, 0x89, 0xC2, 0xC1, 0xE0, 0x02, 0x29, 0xD0, 0xC1, 0xE0,
        0x02, 0x29, 0xD0, 0x83, 0x3C, 0x85, 0x1C, 0x3E, 0x82, 0x00, 0x00, 0x74, 0x0E, 0xB8, 0x48,
        0x3D, 0x82, 0x00, 0x31, 0xD2, 0xE8, 0x2C, 0x4E, 0x06, 0x00, 0x85, 0xC0, 0x31, 0xFF, 0x89,
        0x3D, 0xD4, 0x44, 0x82, 0x00, 0x5D, 0x5F, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x56, 0x89, 0xC3, 0x89, 0xD6, 0x31, 0xC0, 0x8B, 0x93, 0x84, 0x00, 0x00, 0x00,
        0x4A, 0x39, 0xD0, 0x73, 0x56, 0xBA, 0x01, 0x00, 0x00, 0x00, 0x88, 0xC1, 0xD3, 0xE2, 0x8B,
        0x4B, 0x50, 0x85, 0xCA, 0x74, 0x03, 0x40, 0xEB, 0xE2, 0x57, 0x89, 0xCF, 0x09, 0xD7, 0x8D,
        0x14, 0x85, 0x00, 0x00, 0x00, 0x00, 0x29, 0xC2, 0xC1, 0xE2, 0x03, 0x01, 0xC2, 0xC1, 0xE2,
        0x02, 0x89, 0x7B, 0x50, 0x01, 0xD3, 0xB9, 0x17, 0x00, 0x00, 0x00, 0x8D, 0xBB, 0x88, 0x00,
        0x00, 0x00, 0x8B, 0x15, 0x74, 0x57, 0x5C, 0x00, 0xF3, 0xA5, 0x89, 0x93, 0xE4, 0x00, 0x00,
        0x00, 0x89, 0x83, 0xE8, 0x00, 0x00, 0x00, 0x89, 0xC2, 0x5F, 0x89, 0xD0, 0x5E, 0x59, 0x5B,
        0xC3, 0x31, 0xD2, 0x89, 0xD0, 0x5E, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x8B, 0x45, 0xF0, 0x8B, 0x80,
        0x74, 0x07, 0x00, 0x00, 0x8B, 0x40, 0x0C, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x74,
        0x4D, 0x8B, 0x45, 0xFC, 0x83, 0x78, 0x10, 0x00, 0x74, 0x44, 0x68, 0x90, 0x01, 0x00, 0x00,
        0x8B, 0x45, 0xFC, 0x6A, 0x00, 0x8B, 0x40, 0x10, 0x68, 0x00, 0x00, 0x20, 0x41, 0xE8, 0x31,
        0x89, 0x01, 0x00, 0x89, 0x45, 0xF4, 0x8B, 0x55, 0xF4, 0x8B, 0x45, 0xF0, 0x8B, 0x80, 0xF8,
        0x00, 0x00, 0x00, 0xE8, 0xCD, 0x88, 0x01, 0x00, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00,
        0x7E, 0x10, 0x83, 0x7D, 0xF8, 0x68, 0x7D, 0x0A, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC,
        0x5D, 0x5A, 0xC3, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0xC7, 0x45, 0xF8, 0xFF,
        0x80, 0x80, 0xFF, 0xC7, 0x45, 0xFC, 0x80, 0x80, 0xFF, 0xFF, 0x8B, 0x45, 0xF4, 0x8B, 0x80,
        0x18, 0x02, 0x00, 0x00, 0x8B, 0x58, 0x14, 0x85, 0xDB, 0x7C, 0x1D, 0x83, 0xFB, 0x31, 0x7F,
        0x18, 0x8B, 0x45, 0xF4, 0x8B, 0x80, 0x18, 0x02, 0x00, 0x00, 0x8B, 0x40, 0x10, 0x83, 0xF8,
        0x0C, 0x72, 0x07, 0x76, 0x23, 0x83, 0xF8, 0x16, 0x74, 0x1E, 0x8B, 0x45, 0xF8, 0x8B, 0x55,
        0xF4, 0x89, 0x82, 0x6C, 0x0A, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0x8B, 0x55, 0xF4, 0x89, 0x82,
        0x70, 0x0A, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3, 0xC7, 0x45, 0xFC, 0xFF, 0x80,
        0x80, 0xFF, 0x8B, 0x45, 0xFC, 0x89, 0x45, 0xF8, 0xEB, 0xD3,
    ],
    &[
        0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x1C, 0x89, 0xF2, 0x89, 0x45, 0xFC, 0x83, 0x3D,
        0x44, 0x3D, 0x7C, 0x00, 0x01, 0x7C, 0x0A, 0x8D, 0x7D, 0xE4, 0xBE, 0x58, 0x90, 0x82, 0x00,
        0xEB, 0x42, 0xE8, 0x8B, 0x6B, 0xFE, 0xFF, 0x8B, 0x45, 0xFC, 0x83, 0x38, 0x00, 0x74, 0x1F,
        0x8D, 0x75, 0xF4, 0x8D, 0x7D, 0xE4, 0xE8, 0x78, 0x6C, 0xFE, 0xFF, 0x8D, 0x75, 0xF4, 0xA5,
        0xA5, 0x8D, 0x75, 0xE4, 0x89, 0xD7, 0xA5, 0xA5, 0x89, 0xD0, 0x89, 0xEC, 0x5D, 0x5F, 0x5A,
        0xC3, 0x8B, 0x45, 0xFC, 0xE8, 0x9C, 0xED, 0xFF, 0xFF, 0x8D, 0x75, 0xEC, 0x8D, 0x7D, 0xE4,
        0xE8, 0x51, 0x6C, 0xFE, 0xFF, 0x8D, 0x75, 0xEC, 0xA5, 0xA5, 0x8D, 0x75, 0xE4, 0x89, 0xD7,
        0xA5, 0xA5, 0x89, 0xD0, 0x89, 0xEC, 0x5D, 0x5F, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xA1, 0x74, 0xEE,
        0x87, 0x00, 0x83, 0xC0, 0x03, 0x83, 0xF8, 0x0E, 0x7D, 0x54, 0x8B, 0x45, 0xF8, 0xE8, 0x2F,
        0xE3, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x0A, 0x8B, 0x45, 0xF8, 0x31, 0xD2, 0xE8, 0x41, 0xE2,
        0xFF, 0xFF, 0x8B, 0x4D, 0xF8, 0xBB, 0x3E, 0x00, 0x00, 0x00, 0xBA, 0x01, 0x00, 0x00, 0x00,
        0x31, 0xC0, 0xE8, 0xDD, 0xD9, 0xFF, 0xFF, 0x8B, 0x45, 0xF8, 0xE8, 0xE5, 0x74, 0x00, 0x00,
        0x89, 0x45, 0xFC, 0x8B, 0x5D, 0xF8, 0x8D, 0x55, 0xFC, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xE8,
        0x02, 0xE4, 0xFF, 0xFF, 0x8B, 0x5D, 0xF8, 0xBA, 0x01, 0x00, 0x00, 0x00, 0x31, 0xC0, 0xE8,
        0x93, 0xD7, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x83, 0x38,
        0x28, 0x74, 0x58, 0x8B, 0x45, 0xFC, 0xBA, 0xB6, 0x3A, 0x59, 0x00, 0x8B, 0x40, 0x18, 0xE8,
        0x9E, 0xE4, 0x01, 0x00, 0x85, 0xC0, 0x75, 0x44, 0x8B, 0x45, 0xFC, 0xBA, 0xBC, 0x3A, 0x59,
        0x00, 0x8B, 0x40, 0x18, 0xE8, 0x8A, 0xE4, 0x01, 0x00, 0x85, 0xC0, 0x75, 0x30, 0x8B, 0x45,
        0xFC, 0xBA, 0xC5, 0x3A, 0x59, 0x00, 0x8B, 0x40, 0x18, 0xE8, 0x76, 0xE4, 0x01, 0x00, 0x85,
        0xC0, 0x75, 0x1C, 0x83, 0x3D, 0x1C, 0x65, 0x82, 0x00, 0x02, 0x75, 0x18, 0xE8, 0x64, 0x4F,
        0x0B, 0x00, 0x85, 0xC0, 0x74, 0x0A, 0xB8, 0x28, 0x32, 0x85, 0x00, 0xE8, 0x66, 0x4F, 0x0B,
        0x00, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xC7, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x31, 0xD2, 0x89, 0x55, 0xFC, 0xEB, 0x06, 0x8B, 0x45, 0xFC, 0xFF,
        0x45, 0xFC, 0x81, 0x7D, 0xFC, 0x00, 0x04, 0x00, 0x00, 0x7D, 0x46, 0x8B, 0x45, 0xFC, 0xC1,
        0xE0, 0x02, 0x8B, 0x55, 0xF8, 0x01, 0xC2, 0x8B, 0x45, 0xFC, 0x89, 0x82, 0x04, 0x80, 0x00,
        0x00, 0x8B, 0x45, 0xFC, 0xC1, 0xE0, 0x05, 0x03, 0x45, 0xF8, 0xC7, 0x40, 0x0C, 0x80, 0x00,
        0x80, 0x37, 0x8B, 0x45, 0xFC, 0xC1, 0xE0, 0x05, 0x03, 0x45, 0xF8, 0xC7, 0x40, 0x10, 0x00,
        0xFF, 0x7F, 0x3F, 0x8B, 0x45, 0xFC, 0xC1, 0xE0, 0x05, 0x03, 0x45, 0xF8, 0xC7, 0x40, 0x18,
        0x00, 0x00, 0x00, 0x00, 0xEB, 0xAB, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x52, 0x56, 0x55, 0x89, 0xE5, 0x83, 0x3D, 0x6C, 0x5D, 0x82, 0x00, 0x00, 0x74, 0x60,
        0xBE, 0x01, 0x00, 0x00, 0x00, 0xB9, 0xF0, 0xC6, 0x4E, 0x00, 0x31, 0xD2, 0xA1, 0x10, 0x3C,
        0x7C, 0x00, 0x66, 0x89, 0x15, 0xC4, 0x9F, 0x68, 0x00, 0x66, 0x89, 0x15, 0xA8, 0x2E, 0x5B,
        0x00, 0x66, 0x89, 0x15, 0x2E, 0xA0, 0x68, 0x00, 0x66, 0x89, 0x35, 0x90, 0x30, 0x5B, 0x00,
        0x66, 0x89, 0x15, 0x92, 0x30, 0x5B, 0x00, 0x66, 0x89, 0x15, 0x94, 0x30, 0x5B, 0x00, 0x66,
        0x89, 0x15, 0x96, 0x30, 0x5B, 0x00, 0x66, 0x89, 0x35, 0x98, 0x30, 0x5B, 0x00, 0x66, 0x89,
        0x35, 0x9A, 0x30, 0x5B, 0x00, 0xE8, 0xCC, 0x81, 0x03, 0x00, 0x89, 0x0D, 0x10, 0x3A, 0x5C,
        0x00, 0xE8, 0x81, 0xA7, 0xFC, 0xFF, 0x5D, 0x5E, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xD9, 0xEE, 0xD8,
        0x98, 0xF4, 0x07, 0x00, 0x00, 0xDF, 0xE0, 0x9E, 0x73, 0x0E, 0x8B, 0x45, 0xF8, 0x8B, 0x80,
        0xF4, 0x07, 0x00, 0x00, 0x89, 0x45, 0xFC, 0xEB, 0x0E, 0x8B, 0x45, 0xF8, 0xD9, 0x80, 0xF4,
        0x07, 0x00, 0x00, 0xD9, 0xE0, 0xD9, 0x5D, 0xFC, 0xD9, 0x45, 0xFC, 0xD8, 0x1D, 0x18, 0x1E,
        0x59, 0x00, 0xDF, 0xE0, 0x9E, 0x73, 0x17, 0x8B, 0x45, 0xF8, 0x8B, 0x80, 0xFA, 0x07, 0x00,
        0x00, 0xC1, 0xF8, 0x10, 0x85, 0xC0, 0x7F, 0x02, 0xF7, 0xD8, 0x83, 0xF8, 0x02, 0x7C, 0x0C,
        0x8B, 0x45, 0xF8, 0x83, 0xB8, 0xAC, 0x02, 0x00, 0x00, 0x03, 0x75, 0x09, 0xB8, 0x01, 0x00,
        0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xA1, 0x54, 0x6D, 0x9E, 0x00,
        0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x55, 0xF8, 0x3B, 0x82, 0xDC, 0x00, 0x00, 0x00,
        0x74, 0x35, 0x8B, 0x45, 0xF8, 0x8B, 0x80, 0xD4, 0x00, 0x00, 0x00, 0x83, 0xC0, 0x10, 0x85,
        0xC0, 0x7D, 0x04, 0x31, 0xC0, 0xEB, 0x0C, 0x3D, 0xFF, 0x00, 0x00, 0x00, 0x7E, 0x05, 0xB8,
        0xFF, 0x00, 0x00, 0x00, 0x8B, 0x55, 0xF8, 0x89, 0x82, 0xD4, 0x00, 0x00, 0x00, 0x8B, 0x45,
        0xFC, 0x8B, 0x55, 0xF8, 0x89, 0x82, 0xDC, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0x81, 0xB8,
        0xD4, 0x00, 0x00, 0x00, 0xFF, 0x00, 0x00, 0x00, 0x75, 0x0A, 0xB8, 0x01, 0x00, 0x00, 0x00,
        0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x1C, 0x89, 0x45, 0xFC, 0x89, 0x55, 0xF8,
        0xBA, 0x14, 0x00, 0x00, 0x00, 0x8D, 0x45, 0xE4, 0xB9, 0x04, 0x00, 0x00, 0x00, 0x8D, 0x75,
        0xF8, 0x8D, 0x7D, 0xE4, 0xE8, 0x45, 0x50, 0x05, 0x00, 0x57, 0x89, 0xC8, 0xC1, 0xE9, 0x02,
        0xF2, 0xA5, 0x8A, 0xC8, 0x80, 0xE1, 0x03, 0xF2, 0xA4, 0x5F, 0x83, 0x3D, 0xD4, 0x44, 0x82,
        0x00, 0x00, 0x74, 0x2C, 0x8B, 0x15, 0x66, 0x65, 0x82, 0x00, 0xB8, 0x44, 0x44, 0x82, 0x00,
        0xC1, 0xFA, 0x10, 0xE8, 0xBD, 0x28, 0xFF, 0xFF, 0x01, 0xD0, 0x83, 0xF8, 0x08, 0x7D, 0x12,
        0x8B, 0x45, 0xFC, 0x8D, 0x55, 0xE4, 0xE8, 0x8B, 0x02, 0x00, 0x00, 0xB8, 0x01, 0x00, 0x00,
        0x00, 0xEB, 0x02, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x59, 0xC3,
    ],
    &[
        0x51, 0x83, 0xEC, 0x0C, 0x89, 0xD1, 0x89, 0x5C, 0x24, 0x08, 0x8B, 0x54, 0x24, 0x08, 0x31,
        0xDB, 0x85, 0xD2, 0x7E, 0x5C, 0x57, 0x56, 0x0F, 0xB6, 0x78, 0x03, 0x66, 0x8B, 0x10, 0x81,
        0xE2, 0xFF, 0xFF, 0x00, 0x00, 0x89, 0xD6, 0xC1, 0xFE, 0x0B, 0x83, 0xE6, 0x1F, 0x89, 0x74,
        0x24, 0x08, 0x89, 0xD6, 0xC1, 0xFE, 0x05, 0x83, 0xE6, 0x3F, 0x83, 0xE2, 0x1F, 0x89, 0x74,
        0x24, 0x0C, 0x8D, 0x34, 0xD5, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x54, 0x24, 0x08, 0xC1, 0xE7,
        0x18, 0xC1, 0xE2, 0x13, 0x09, 0xFA, 0x8B, 0x7C, 0x24, 0x0C, 0x83, 0xC0, 0x04, 0xC1, 0xE7,
        0x0A, 0x83, 0xC1, 0x04, 0x09, 0xFA, 0x43, 0x09, 0xF2, 0x8B, 0x74, 0x24, 0x10, 0x89, 0x51,
        0xFC, 0x39, 0xF3, 0x7C, 0xA8, 0x5E, 0x5F, 0x83, 0xC4, 0x0C, 0x59, 0xC3,
    ],
];

pub const R621GL_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[(0x31, 0x005572B0), (0x63, 0x00481FF0)],
    &[(0x3D, 0x004F2830), (0x5F, 0x005571B0)],
    &[],
    &[(0x3A, 0x0041CA10), (0x4E, 0x0041C9C0)],
    &[],
    &[
        (0x20, 0x00510B00),
        (0x33, 0x00510C00),
        (0x4F, 0x00528D40),
        (0x5A, 0x00510C00),
    ],
    &[
        (0x1C, 0x00413E80),
        (0x2A, 0x00413DA0),
        (0x3E, 0x00413550),
        (0x46, 0x0041D060),
        (0x59, 0x00413F90),
        (0x68, 0x00413330),
    ],
    &[
        (0x1D, 0x0047ED80),
        (0x31, 0x0047ED80),
        (0x45, 0x0047ED80),
        (0x57, 0x00515880),
        (0x65, 0x00515890),
    ],
    &[],
    &[(0x5F, 0x0052FE80), (0x6A, 0x004C2440)],
    &[],
    &[],
    &[(0x22, 0x00547C8C), (0x4E, 0x004E5530), (0x60, 0x004F2F10)],
    &[],
];

// ---- sub_4F1EF0: gate 0x823E00==2, probe via 0x5572B0, copy 20B, fail code 0x2F9 ----
pub const R621GL_4F1EF0_GATE_VA: u32 = 0x0082_3E00;
pub const R621GL_4F1EF0_GATE_DUMP: [u32; 7] = [0; 7];
pub const R621GL_4F1EF0_CTX_VA: u32 = 0x0082_3D48;
pub const R621GL_4F1EF0_CTX_DUMP: [u32; 7] = [0; 7];
pub const R621GL_4F1EF0_OUT_VA: u32 = 0x0082_3D6C;
pub const R621GL_4F1EF0_OUT_DUMP: [u8; 20] = [0; 20];
pub const R621GL_4F1EF0_COPY_LEN: u32 = 0x14;
pub const R621GL_4F1EF0_FAIL_CODE: u32 = 0x2F9;
pub const R621GL_4F1EF0_GATE_ACTIVE: u32 = 2;

// ---- sub_4F2320: four-word gate, mode 3, 11-dword key/flag table, clear 0x8244D4 ----
pub const R621GL_4F2320_WORD_A_VA: u32 = 0x0082_650C;
pub const R621GL_4F2320_WORD_A: [u16; 7] = [1; 7];
pub const R621GL_4F2320_WORD_B_VA: u32 = 0x0082_650E;
pub const R621GL_4F2320_WORD_B: [u16; 7] = [0; 7];
pub const R621GL_4F2320_GATE_VA: u32 = 0x0082_44D4;
pub const R621GL_4F2320_GATE_DUMP: [u32; 7] = [0; 7];
pub const R621GL_4F2320_MODE_VA: u32 = 0x0082_6518;
pub const R621GL_4F2320_MODE_DUMP: [u32; 7] = [0; 7];
pub const R621GL_4F2320_CHAT_VA: u32 = 0x0082_651C;
pub const R621GL_4F2320_CHAT_DUMP: [u32; 7] = [0; 7];
pub const R621GL_4F2320_COUNT_VA: u32 = 0x0082_3DFC;
pub const R621GL_4F2320_COUNT_DUMP: [u32; 7] = [0; 7];
pub const R621GL_4F2320_KEY_VA: u32 = 0x0082_3E00;
pub const R621GL_4F2320_KEY_DUMP: [u32; 7] = [0; 7];
pub const R621GL_4F2320_TABLE_KEY_VA: u32 = 0x0082_3E18;
pub const R621GL_4F2320_TABLE_KEY_DUMP: [u32; 7] = [0; 7];
pub const R621GL_4F2320_TABLE_FLAG_VA: u32 = 0x0082_3E1C;
pub const R621GL_4F2320_TABLE_FLAG_DUMP: [u32; 7] = [0; 7];
pub const R621GL_4F2320_STRIDE_DWORDS: u32 = 11;
pub const R621GL_4F2320_MODE_ACTIVE: u32 = 3;
pub const R621GL_4F2320_CHAT_SUPPRESS: u32 = 2;
pub const R621GL_4F2320_CTX_VA: u32 = 0x0082_3D48;

// ---- sub_570A40: free-bit scan in 0x50 mask, 100B slot, 92B payload, stamp 0x5C5774 ----
pub const R621GL_570A40_COUNT_OFF: u32 = 0x84;
pub const R621GL_570A40_MASK_OFF: u32 = 0x50;
pub const R621GL_570A40_SLOT_STRIDE: u32 = 100;
pub const R621GL_570A40_PAYLOAD_OFF: u32 = 0x88;
pub const R621GL_570A40_PAYLOAD_LEN: u32 = 0x5C;
pub const R621GL_570A40_PAYLOAD_DWORDS: u32 = 0x17;
pub const R621GL_570A40_STAMP_OFF: u32 = 0xE4;
pub const R621GL_570A40_INDEX_OFF: u32 = 0xE8;
pub const R621GL_570A40_STAMP_VA: u32 = 0x005C_5774;
pub const R621GL_570A40_STAMP_DUMP: [u32; 7] = [0x1C2; 7];

// ---- sub_4040A0: object+0x774->+0xC->+0x10 gate, 10.0f/0/400 probe, 0<delta<104 ----
pub const R621GL_4040A0_SCALE_BITS: u32 = 0x4120_0000;
pub const R621GL_4040A0_MIN: i32 = 0;
pub const R621GL_4040A0_MAX: i32 = 400;
pub const R621GL_4040A0_WIN_LO: i32 = 0;
pub const R621GL_4040A0_WIN_HI: i32 = 104;
pub const R621GL_4040A0_OWNER_OFF: u32 = 0x774;
pub const R621GL_4040A0_HANDLE_OFF: u32 = 0x0C;
pub const R621GL_4040A0_BLOCK_OFF: u32 = 0x10;
pub const R621GL_4040A0_POS_OFF: u32 = 0xF8;

// ---- sub_508590: color pair 0xFF8080FF / 0xFFFF8080 selected by count<=0x31 and code 12/22 ----
pub const R621GL_508590_LINK_OFF: u32 = 0x218;
pub const R621GL_508590_COUNT_OFF: u32 = 0x14;
pub const R621GL_508590_CODE_OFF: u32 = 0x10;
pub const R621GL_508590_FIRST_OFF: u32 = 0xA6C;
pub const R621GL_508590_SECOND_OFF: u32 = 0xA70;
pub const R621GL_508590_MAGENTA: u32 = 0xFF80_80FF;
pub const R621GL_508590_DEFAULT: u32 = 0xFFFF_8080;
pub const R621GL_508590_COUNT_MAX: u32 = 0x31;
pub const R621GL_508590_CODE_A: u32 = 12;
pub const R621GL_508590_CODE_B: u32 = 22;

// ---- sub_529F50: cache gate 0x7C3D44, qword 0x829058, stamp pair 0x828FE0/0x828FE4 ----
pub const R621GL_529F50_CACHE_VA: u32 = 0x007C_3D44;
pub const R621GL_529F50_CACHE_DUMP: [u32; 7] = [0; 7];
pub const R621GL_529F50_CACHED_VA: u32 = 0x0082_9058;
pub const R621GL_529F50_CACHED_DUMP: [[u32; 2]; 7] = [[0, 0]; 7];
pub const R621GL_529F50_STAMP_LO_VA: u32 = 0x0082_8FE0;
pub const R621GL_529F50_STAMP_HI_VA: u32 = 0x0082_8FE4;
pub const R621GL_529F50_STAMP_DUMP: [[u32; 2]; 7] = [
    [0x053A_48A0, 0x053A_48A0],
    [0x02A1_48A0, 0x02A1_48A0],
    [0, 0],
    [0x02A3_48A0, 0x02A3_48A0],
    [0x02A1_48A0, 0x02A1_48A0],
    [0, 0],
    [0, 0],
];

// ---- sub_415B30: level 0x87EE74 + 3 < 14 gate, 62 (0x3E) argument, six send calls ----
pub const R621GL_415B30_LEVEL_VA: u32 = 0x0087_EE74;
pub const R621GL_415B30_LEVEL_DUMP: [u32; 7] = [0; 7];
pub const R621GL_415B30_LEVEL_BIAS: u32 = 3;
pub const R621GL_415B30_LEVEL_LIMIT: u32 = 14;
pub const R621GL_415B30_DESC_CODE: u32 = 0x3E;

// ---- sub_4608C0: type 40 and 3 token names bypass; mode 2 -> 0x515880/0x515890 ----
pub const R621GL_4608C0_SKIP_TYPE: u32 = 0x28;
pub const R621GL_4608C0_NAME_OFF: u32 = 0x18;
pub const R621GL_4608C0_STR_CHAT_VA: u32 = 0x0059_3AB6;
pub const R621GL_4608C0_STR_WHISPER_VA: u32 = 0x0059_3ABC;
pub const R621GL_4608C0_STR_BUDDY_VA: u32 = 0x0059_3AC5;
pub const R621GL_4608C0_STRINGS: [&[u8]; 3] = [b"bChat\0", b"bWhisper\0", b"bAddRemoveBuddy\0"];
pub const R621GL_4608C0_MODE_VA: u32 = 0x0082_651C;
pub const R621GL_4608C0_MODE_DUMP: [u32; 7] = [0; 7];
pub const R621GL_4608C0_MODE_ACTIVE: u32 = 2;
pub const R621GL_4608C0_BUDDY_VA: u32 = 0x0085_3228;
pub const R621GL_4608C0_BUDDY_DUMP: [u32; 7] = [0; 7];

// ---- sub_4EC610: 1024-entry table observed initialized at 0x81156C in 6/7 dumps ----
pub const R621GL_4EC610_BASE_VA: u32 = 0x0081_156C;
pub const R621GL_4EC610_COUNT: usize = 0x400;
pub const R621GL_4EC610_INDEX_OFF: u32 = 0x8004;
pub const R621GL_4EC610_STRIDE: u32 = 0x20;
pub const R621GL_4EC610_FIELD_A_OFF: u32 = 0x0C;
pub const R621GL_4EC610_FIELD_A: u32 = 0x3780_0080;
pub const R621GL_4EC610_FIELD_B_OFF: u32 = 0x10;
pub const R621GL_4EC610_FIELD_B: u32 = 0x3F7F_FF00;
pub const R621GL_4EC610_FIELD_C_OFF: u32 = 0x18;
pub const R621GL_4EC610_FIELD_C: u32 = 0;
pub const R621GL_4EC610_ENTRY0_DUMP: [u32; 8] = [
    0x0,
    0x42BC_7F99,
    0x433D_43F3,
    0x3780_0080,
    0x3F7F_FF00,
    0xFFFF_FFFF,
    0x0,
    0x0,
];
pub const R621GL_4EC610_ENTRY1_DUMP: [u32; 8] = [
    0x0,
    0x42BD_15D9,
    0x4335_89C0,
    0x3780_0080,
    0x3F7F_FF00,
    0xFFFF_FFFF,
    0x0,
    0x0,
];
pub const R621GL_4EC610_DUMP_OK_COUNT: u8 = 6;

// ---- sub_4F7C50: gate 0x825D6C, 9 word writes, 0x4EC6F0 callback, 0x4C2440 call ----
pub const R621GL_4F7C50_GATE_VA: u32 = 0x0082_5D6C;
pub const R621GL_4F7C50_GATE_DUMP: [u32; 7] = [0; 7];
pub const R621GL_4F7C50_ARG_VA: u32 = 0x007C_3C10;
pub const R621GL_4F7C50_ARG_DUMP: [u32; 7] = [0; 7];
pub const R621GL_4F7C50_CB_VA: u32 = 0x004E_C6F0;
pub const R621GL_4F7C50_CB_FIRST_BYTE: u8 = 0x55;
pub const R621GL_4F7C50_OFF_CB_VA: u32 = 0x005C_3A10;
pub const R621GL_4F7C50_OFF_CB_DUMP: [u32; 7] = [0x004E_C6F0; 7];
pub const R621GL_4F7C50_WORD_VAS: [u32; 9] = [
    0x0068_9FC4,
    0x005B_2EA8,
    0x0068_A02E,
    0x005B_3090,
    0x005B_3092,
    0x005B_3094,
    0x005B_3096,
    0x005B_3098,
    0x005B_309A,
];
pub const R621GL_4F7C50_WORD_DUMP: [u16; 9] = [
    0x0971, 0x0000, 0x0970, 0x0101, 0x0101, 0x0101, 0x0101, 0x0101, 0x0101,
];
pub const R621GL_4F7C50_WORD_SET: [u16; 9] = [0, 0, 0, 1, 0, 0, 0, 1, 1];

// ---- sub_417570: f32 0x591E18 = 0x3EE4E11E, abs(angle)<thr, |delta>>16|<2, state==3 ----
pub const R621GL_417570_THRESH_VA: u32 = 0x0059_1E18;
pub const R621GL_417570_THRESH_BITS: u32 = 0x3EE4_E11E;
pub const R621GL_417570_THRESH: f32 = f32::from_bits(0x3EE4_E11E);
pub const R621GL_417570_ANGLE_OFF: u32 = 0x7F4;
pub const R621GL_417570_DELTA_OFF: u32 = 0x7FA;
pub const R621GL_417570_STATE_OFF: u32 = 0x2AC;
pub const R621GL_417570_STATE_MATCH: i32 = 3;
pub const R621GL_417570_DELTA_MAX: i32 = 2;

// ---- sub_4B7CF0: dword 0x9E6D54 now, +0xD4 fade +16 clamp 0..255 keyed by +0xDC stamp ----
pub const R621GL_4B7CF0_NOW_VA: u32 = 0x009E_6D54;
pub const R621GL_4B7CF0_NOW_DUMP: [u32; 7] = [0xFE2, 0xF78, 0xF7A, 0x11AF, 0x11AF, 0x918, 0x1650];
pub const R621GL_4B7CF0_VALUE_OFF: u32 = 0xD4;
pub const R621GL_4B7CF0_STAMP_OFF: u32 = 0xDC;
pub const R621GL_4B7CF0_STEP: i32 = 16;
pub const R621GL_4B7CF0_MAX: i32 = 255;

// ---- sub_4F2C20: gate 0x8244D4, clock 0x826566>>16 + list 0x824444 < 8, 20B arg block ----
pub const R621GL_4F2C20_GATE_VA: u32 = 0x0082_44D4;
pub const R621GL_4F2C20_GATE_DUMP: [u32; 7] = [0; 7];
pub const R621GL_4F2C20_CLOCK_VA: u32 = 0x0082_6566;
pub const R621GL_4F2C20_CLOCK_DUMP: [i32; 7] = [0x1_0000; 7];
pub const R621GL_4F2C20_CLOCK_SHIFT: u32 = 16;
pub const R621GL_4F2C20_CLOCK_HI_DUMP: i32 = 1;
pub const R621GL_4F2C20_LIST_VA: u32 = 0x0082_4444;
pub const R621GL_4F2C20_LIST_DUMP: [u32; 7] = [0; 7];
pub const R621GL_4F2C20_LIMIT: i32 = 8;
pub const R621GL_4F2C20_BUF_LEN: u32 = 0x14;
pub const R621GL_4F2C20_BUF_DWORDS: u32 = 5;

// ---- sub_56BD50: 16-bit 5:6:5 + byte3 alpha -> left-aligned 32-bit channels ----
pub const R621GL_56BD50_MASK_5: u32 = 0x1F;
pub const R621GL_56BD50_MASK_6: u32 = 0x3F;
pub const R621GL_56BD50_SHIFT_R: u32 = 3;
pub const R621GL_56BD50_SHIFT_G: u32 = 10;
pub const R621GL_56BD50_SHIFT_B: u32 = 19;
pub const R621GL_56BD50_SHIFT_A: u32 = 24;
pub const R621GL_56BD50_IN_STRIDE: u32 = 4;
pub const R621GL_56BD50_OUT_STRIDE: u32 = 4;

mod tests {
    use super::*;

    fn r621gl_fnv64(data: &[u8]) -> u64 {
        let mut h: u64 = 0xCBF2_9CE4_8422_2325;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    fn r621gl_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
        let end = off.checked_add(5)?;
        if code.get(off..end)?.first() != Some(&0xE8) {
            return None;
        }
        let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
        Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
    }

    #[test]
    fn r621gl_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(R621GL_NAMES.len(), 14);
        assert_eq!(R621GL_EAS.len(), 14);
        assert_eq!(R621GL_SIZES.len(), 14);
        assert_eq!(R621GL_CODE_SHA256.len(), 14);
        assert_eq!(R621GL_CODE_FNV64.len(), 14);
        assert_eq!(R621GL_CODE.len(), 14);
        assert_eq!(R621GL_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R621GL_CODE[i].len(),
                R621GL_SIZES[i] as usize,
                "{}",
                R621GL_NAMES[i]
            );
            assert_eq!(
                r621gl_fnv64(R621GL_CODE[i]),
                R621GL_CODE_FNV64[i],
                "{}",
                R621GL_NAMES[i]
            );
            assert_eq!(R621GL_CODE_SHA256[i].len(), 64);
            for &(off, target) in R621GL_DIRECT_CALLS[i] {
                assert_eq!(
                    r621gl_call_target(R621GL_CODE[i], R621GL_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R621GL_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 26);
        assert_eq!(R621GL_EAS[0], 0x004F_1EF0);
        assert_eq!(R621GL_SIZES[0], 114);
        assert_eq!(R621GL_EAS[2], 0x0057_0A40);
        assert_eq!(R621GL_SIZES[2], 114);
        assert_eq!(R621GL_EAS[3], 0x0040_40A0);
        assert_eq!(R621GL_SIZES[5], 115);
        assert_eq!(R621GL_EAS[6], 0x0041_5B30);
        assert_eq!(R621GL_SIZES[9], 116);
        assert_eq!(R621GL_EAS[10], 0x0041_7570);
        assert_eq!(R621GL_SIZES[13], 117);
        assert_eq!(R621GL_SIZES.iter().map(|&s| s as u32).sum::<u32>(), 1619);
        assert_eq!(R621GL_SIZES.iter().filter(|&&s| s == 114).count(), 3);
        assert_eq!(R621GL_SIZES.iter().filter(|&&s| s == 115).count(), 3);
        assert_eq!(R621GL_SIZES.iter().filter(|&&s| s == 116).count(), 4);
        assert_eq!(R621GL_SIZES.iter().filter(|&&s| s == 117).count(), 4);
        assert_eq!(
            R621GL_CODE_SHA256[0],
            "28634911d0094be83891b0e6eb301a13e56bc1601b8bda1dcf671ff922ac4405"
        );
        assert_eq!(R621GL_CODE_FNV64[0], 0x4D38_8C75_674F_2F4F);
        assert_eq!(
            R621GL_CODE_SHA256[13],
            "22c5e4d8b94482db475ceb9c42a03d6bd3c1c1c5580fa54b26e868454f52952e"
        );
        assert_eq!(R621GL_CODE_FNV64[13], 0xF232_E857_EA1C_07A9);
    }

    #[test]
    fn r621gl_4f1ef0_gate_probe_and_20byte_copy() {
        assert_eq!(R621GL_4F1EF0_GATE_VA, 0x0082_3E00);
        assert_eq!(R621GL_4F1EF0_GATE_DUMP, [0u32; 7]);
        assert_eq!(R621GL_4F1EF0_OUT_VA, 0x0082_3D6C);
        assert_eq!(R621GL_4F1EF0_OUT_DUMP, [0u8; 20]);
        assert_eq!(R621GL_4F1EF0_CTX_VA, 0x0082_3D48);
        assert_eq!(R621GL_4F1EF0_CTX_DUMP, [0u32; 7]);
        assert_eq!(R621GL_4F1EF0_COPY_LEN, 20);
        assert_eq!(R621GL_4F1EF0_FAIL_CODE, 0x2F9);
        assert_eq!(R621GL_4F1EF0_FAIL_CODE, 761);
        assert_eq!(R621GL_4F1EF0_GATE_ACTIVE, 2);
        assert_eq!(
            &R621GL_CODE[0][0x10..0x17],
            &[0x83, 0x3D, 0x00, 0x3E, 0x82, 0x00, 0x02]
        );
        assert_eq!(&R621GL_CODE[0][0x3D..0x42], &[0xB9, 0x14, 0x00, 0x00, 0x00]);
        assert_eq!(&R621GL_CODE[0][0x5E..0x63], &[0xB8, 0xF9, 0x02, 0x00, 0x00]);

        let run = |gate: u32, a1: u32, probe_ok: bool, src: [u8; 20]| -> (u32, [u8; 20]) {
            let mut out = [0u8; 20];
            if gate == R621GL_4F1EF0_GATE_ACTIVE && a1 != 0 && probe_ok {
                out = src;
                return (1, out);
            }
            (0, out)
        };
        let src = [0x11u8; 20];
        assert_eq!(
            run(R621GL_4F1EF0_GATE_DUMP[0], 1, true, src),
            (0, [0u8; 20])
        );
        assert_eq!(run(2, 0, true, src), (0, [0u8; 20]));
        assert_eq!(run(2, 1, false, src), (0, [0u8; 20]));
        assert_eq!(run(2, 1, true, src), (1, src));
        assert_eq!(run(2, 0x8000_0000, true, src), (1, src));
    }

    #[test]
    fn r621gl_4f2320_gate_chain_and_11_dword_table_lookup() {
        assert_eq!(R621GL_4F2320_WORD_A_VA, 0x0082_650C);
        assert_eq!(R621GL_4F2320_WORD_A, [1u16; 7]);
        assert_eq!(R621GL_4F2320_WORD_B_VA, 0x0082_650E);
        assert_eq!(R621GL_4F2320_WORD_B, [0u16; 7]);
        assert_eq!(R621GL_4F2320_GATE_DUMP, [0u32; 7]);
        assert_eq!(R621GL_4F2320_MODE_DUMP, [0u32; 7]);
        assert_eq!(R621GL_4F2320_CHAT_DUMP, [0u32; 7]);
        assert_eq!(R621GL_4F2320_COUNT_DUMP, [0u32; 7]);
        assert_eq!(R621GL_4F2320_KEY_DUMP, [0u32; 7]);
        assert_eq!(R621GL_4F2320_TABLE_KEY_DUMP, [0u32; 7]);
        assert_eq!(R621GL_4F2320_TABLE_FLAG_DUMP, [0u32; 7]);
        assert_eq!(R621GL_4F2320_STRIDE_DWORDS, 11);
        assert_eq!(R621GL_4F2320_MODE_ACTIVE, 3);
        assert_eq!(R621GL_4F2320_CHAT_SUPPRESS, 2);
        assert_eq!(R621GL_4F2320_CTX_VA, 0x0082_3D48);
        assert_eq!(
            &R621GL_CODE[1][0x26..0x2D],
            &[0x83, 0x3D, 0x18, 0x65, 0x82, 0x00, 0x03]
        );
        assert_eq!(
            &R621GL_CODE[1][0x2F..0x36],
            &[0x83, 0x3D, 0x1C, 0x65, 0x82, 0x00, 0x02]
        );
        assert_eq!(
            &R621GL_CODE[1][0x4E..0x56],
            &[0x83, 0x3C, 0x85, 0x1C, 0x3E, 0x82, 0x00, 0x00]
        );
        assert_eq!(
            &R621GL_CODE[1][0x68..0x6E],
            &[0x89, 0x3D, 0xD4, 0x44, 0x82, 0x00]
        );

        let run = |w50c: u16,
                   w50e: u16,
                   gate: u32,
                   mode: u32,
                   chat: u32,
                   count: u32,
                   key: u32,
                   table: &[(u32, u32)]|
         -> (bool, u32) {
            let mut gate = gate;
            let mut called = false;
            if w50c != 0 && w50e == 0 && gate != 0 && mode == 3 {
                if chat != 2 {
                    let mut idx = -1i32;
                    for i in 0..count as i32 {
                        if table[i as usize].0 == key {
                            idx = i;
                            break;
                        }
                    }
                    if idx >= 0 && table[idx as usize].1 != 0 {
                        called = true;
                    }
                }
                gate = 0;
            }
            (called, gate)
        };
        assert_eq!(run(1, 0, 0, 0, 0, 0, 0, &[]), (false, 0));
        assert_eq!(run(1, 0, 5, 3, 0, 1, 0, &[(0, 1)]), (true, 0));
        assert_eq!(run(1, 0, 5, 3, 2, 1, 0, &[(0, 1)]), (false, 0));
        assert_eq!(run(1, 0, 5, 3, 0, 1, 0, &[(0, 0)]), (false, 0));
        assert_eq!(run(1, 0, 5, 3, 0, 1, 0, &[(1, 1)]), (false, 0));
        assert_eq!(run(1, 0, 5, 3, 0, 0, 0, &[(0, 1)]), (false, 0));
        assert_eq!(run(0, 0, 5, 3, 0, 1, 0, &[(0, 1)]), (false, 5));
        assert_eq!(run(1, 1, 5, 3, 0, 1, 0, &[(0, 1)]), (false, 5));
        assert_eq!(run(1, 0, 5, 2, 0, 1, 0, &[(0, 1)]), (false, 5));
    }

    #[test]
    fn r621gl_570a40_finds_free_bit_and_stamps_100byte_slot() {
        assert_eq!(R621GL_570A40_COUNT_OFF, 0x84);
        assert_eq!(R621GL_570A40_MASK_OFF, 0x50);
        assert_eq!(R621GL_570A40_SLOT_STRIDE, 100);
        assert_eq!(R621GL_570A40_PAYLOAD_OFF, 0x88);
        assert_eq!(R621GL_570A40_PAYLOAD_LEN, 0x5C);
        assert_eq!(R621GL_570A40_PAYLOAD_LEN, 92);
        assert_eq!(R621GL_570A40_PAYLOAD_DWORDS, 0x17);
        assert_eq!(R621GL_570A40_PAYLOAD_DWORDS * 4, R621GL_570A40_PAYLOAD_LEN);
        assert_eq!(
            R621GL_570A40_STAMP_OFF,
            R621GL_570A40_PAYLOAD_OFF + R621GL_570A40_PAYLOAD_LEN
        );
        assert_eq!(R621GL_570A40_INDEX_OFF, R621GL_570A40_STAMP_OFF + 4);
        assert_eq!(R621GL_570A40_STAMP_VA, 0x005C_5774);
        assert_eq!(R621GL_570A40_STAMP_DUMP, [0x1C2; 7]);
        assert_eq!(R621GL_570A40_STAMP_DUMP[0], 450);
        assert_eq!(&R621GL_CODE[2][0x42..0x47], &[0xB9, 0x17, 0x00, 0x00, 0x00]);
        assert_eq!(
            &R621GL_CODE[2][0x4D..0x53],
            &[0x8B, 0x15, 0x74, 0x57, 0x5C, 0x00]
        );

        let run = |count: u32, mask0: u32, stamp: u32| -> (u32, u32, u32, u32) {
            let mut mask = mask0;
            let mut i = 0u32;
            while i < count.saturating_sub(1) {
                let bit = 1u32 << i;
                if mask & bit == 0 {
                    mask |= bit;
                    return (i, mask, stamp, i);
                }
                i += 1;
            }
            (0, mask, 0, 0)
        };
        assert_eq!(run(4, 0b0101, 0x1C2), (1, 0b0111, 0x1C2, 1));
        assert_eq!(run(4, 0b0000, 0x1C2), (0, 0b0001, 0x1C2, 0));
        assert_eq!(run(4, 0b1111, 0x1C2), (0, 0b1111, 0, 0));
        assert_eq!(run(1, 0, 0x1C2), (0, 0, 0, 0));
        assert_eq!(run(33, u32::MAX, 0x1C2), (0, u32::MAX, 0, 0));
        assert_eq!(run(33, (1u32 << 31) - 1, 0x1C2), (31, u32::MAX, 0x1C2, 31));
    }

    #[test]
    fn r621gl_4040a0_windowed_distance_probe() {
        assert_eq!(R621GL_4040A0_SCALE_BITS, 0x4120_0000);
        assert_eq!(f32::from_bits(R621GL_4040A0_SCALE_BITS), 10.0f32);
        assert_eq!(R621GL_4040A0_MIN, 0);
        assert_eq!(R621GL_4040A0_MAX, 400);
        assert_eq!(R621GL_4040A0_WIN_LO, 0);
        assert_eq!(R621GL_4040A0_WIN_HI, 104);
        assert_eq!(R621GL_4040A0_OWNER_OFF, 0x774);
        assert_eq!(R621GL_4040A0_HANDLE_OFF, 0x0C);
        assert_eq!(R621GL_4040A0_BLOCK_OFF, 0x10);
        assert_eq!(R621GL_4040A0_POS_OFF, 0xF8);
        assert_eq!(
            &R621GL_CODE[3][0x0D..0x13],
            &[0x8B, 0x80, 0x74, 0x07, 0x00, 0x00]
        );
        assert_eq!(&R621GL_CODE[3][0x28..0x2D], &[0x68, 0x90, 0x01, 0x00, 0x00]);
        assert_eq!(&R621GL_CODE[3][0x35..0x3A], &[0x68, 0x00, 0x00, 0x20, 0x41]);
        assert_eq!(&R621GL_CODE[3][0x5C..0x60], &[0x83, 0x7D, 0xF8, 0x68]);

        let run = |v5: Option<u32>, delta: i32| -> bool {
            match v5 {
                Some(field10) if field10 != 0 => delta > 0 && delta < 104,
                _ => false,
            }
        };
        assert_eq!(run(None, 50), false);
        assert_eq!(run(Some(0), 50), false);
        assert_eq!(run(Some(1), 0), false);
        assert_eq!(run(Some(1), 1), true);
        assert_eq!(run(Some(1), 103), true);
        assert_eq!(run(Some(1), 104), false);
        assert_eq!(run(Some(1), -1), false);
    }

    #[test]
    fn r621gl_508590_color_pair_by_count_and_code() {
        assert_eq!(R621GL_508590_LINK_OFF, 0x218);
        assert_eq!(R621GL_508590_COUNT_OFF, 0x14);
        assert_eq!(R621GL_508590_CODE_OFF, 0x10);
        assert_eq!(R621GL_508590_FIRST_OFF, 0xA6C);
        assert_eq!(R621GL_508590_SECOND_OFF, 0xA70);
        assert_eq!(R621GL_508590_MAGENTA, 0xFF80_80FF);
        assert_eq!(R621GL_508590_DEFAULT, 0xFFFF_8080);
        assert_eq!(R621GL_508590_MAGENTA as i32, -8_355_585);
        assert_eq!(R621GL_508590_DEFAULT as i32, -32_640);
        assert_eq!(R621GL_508590_COUNT_MAX, 0x31);
        assert_eq!(R621GL_508590_CODE_A, 12);
        assert_eq!(R621GL_508590_CODE_B, 22);
        assert_eq!(
            &R621GL_CODE[4][0x0B..0x12],
            &[0xC7, 0x45, 0xF8, 0xFF, 0x80, 0x80, 0xFF]
        );
        assert_eq!(
            &R621GL_CODE[4][0x12..0x19],
            &[0xC7, 0x45, 0xFC, 0x80, 0x80, 0xFF, 0xFF]
        );
        assert_eq!(&R621GL_CODE[4][0x29..0x2C], &[0x83, 0xFB, 0x31]);
        assert_eq!(&R621GL_CODE[4][0x3A..0x3D], &[0x83, 0xF8, 0x0C]);
        assert_eq!(&R621GL_CODE[4][0x41..0x44], &[0x83, 0xF8, 0x16]);

        let run = |count: u32, code: u32| -> (u32, u32, u32) {
            let first = R621GL_508590_MAGENTA;
            let mut second = R621GL_508590_DEFAULT;
            if count <= R621GL_508590_COUNT_MAX && (code == 12 || code == 22) {
                second = R621GL_508590_MAGENTA;
            }
            (first, second, second)
        };
        assert_eq!(run(0, 0), (0xFF80_80FF, 0xFFFF_8080, 0xFFFF_8080));
        assert_eq!(run(0x31, 12), (0xFF80_80FF, 0xFF80_80FF, 0xFF80_80FF));
        assert_eq!(run(0x31, 22).1, 0xFF80_80FF);
        assert_eq!(run(0x32, 12).1, 0xFFFF_8080);
        assert_eq!(run(0x31, 11).1, 0xFFFF_8080);
        assert_eq!(run(0x31, 13).1, 0xFFFF_8080);
        assert_eq!(run(0x31, 21).1, 0xFFFF_8080);
        assert_eq!(run(0x31, 23).1, 0xFFFF_8080);
        assert_eq!(run(u32::MAX, 22).1, 0xFFFF_8080);
    }

    #[test]
    fn r621gl_529f50_cache_gate_and_stamp_pair() {
        assert_eq!(R621GL_529F50_CACHE_VA, 0x007C_3D44);
        assert_eq!(R621GL_529F50_CACHE_DUMP, [0u32; 7]);
        assert_eq!(R621GL_529F50_CACHED_VA, 0x0082_9058);
        assert_eq!(R621GL_529F50_CACHED_DUMP, [[0u32, 0u32]; 7]);
        assert_eq!(R621GL_529F50_STAMP_LO_VA, 0x0082_8FE0);
        assert_eq!(R621GL_529F50_STAMP_HI_VA, 0x0082_8FE4);
        assert_eq!(R621GL_529F50_STAMP_DUMP[0], [0x053A_48A0, 0x053A_48A0]);
        assert_eq!(R621GL_529F50_STAMP_DUMP[3], [0x02A3_48A0, 0x02A3_48A0]);
        assert_eq!(R621GL_529F50_STAMP_DUMP[5], [0, 0]);
        assert_eq!(R621GL_529F50_STAMP_DUMP[6], [0, 0]);
        assert_eq!(
            R621GL_529F50_STAMP_DUMP
                .iter()
                .filter(|p| p[0] == p[1])
                .count(),
            7
        );
        assert_eq!(
            R621GL_529F50_STAMP_DUMP
                .iter()
                .filter(|p| p[0] != 0)
                .count(),
            4
        );
        assert_eq!(
            &R621GL_CODE[5][0x0D..0x16],
            &[0x83, 0x3D, 0x44, 0x3D, 0x7C, 0x00, 0x01, 0x7C, 0x0A]
        );
        assert_eq!(&R621GL_CODE[5][0x19..0x1E], &[0xBE, 0x58, 0x90, 0x82, 0x00]);

        let run = |cache: u32,
                   a1_nonzero: bool,
                   stamp: [u32; 2],
                   cached: [u32; 2]|
         -> (bool, bool, [u32; 2]) {
            if cache >= 1 {
                (false, false, cached)
            } else if a1_nonzero {
                (true, false, stamp)
            } else {
                (true, true, stamp)
            }
        };
        let stamp = [0x1234u32, 0x5678u32];
        let cached = [0xAAAAu32, 0xBBBBu32];
        assert_eq!(run(1, false, stamp, cached), (false, false, cached));
        assert_eq!(run(0, true, stamp, cached), (true, false, stamp));
        assert_eq!(run(0, false, stamp, cached), (true, true, stamp));
        assert_eq!(
            run(R621GL_529F50_CACHE_DUMP[0], true, stamp, cached).2,
            stamp
        );
        assert_eq!(
            run(
                R621GL_529F50_CACHE_DUMP[0],
                true,
                R621GL_529F50_CACHED_DUMP[0],
                cached
            )
            .2,
            [0, 0]
        );
        assert_eq!(
            run(0, false, R621GL_529F50_STAMP_DUMP[0], cached).2,
            [0x053A_48A0, 0x053A_48A0]
        );
    }

    #[test]
    fn r621gl_415b30_level_gate_and_send_sequence() {
        assert_eq!(R621GL_415B30_LEVEL_VA, 0x0087_EE74);
        assert_eq!(R621GL_415B30_LEVEL_DUMP, [0u32; 7]);
        assert_eq!(R621GL_415B30_LEVEL_BIAS, 3);
        assert_eq!(R621GL_415B30_LEVEL_LIMIT, 14);
        assert_eq!(R621GL_415B30_DESC_CODE, 62);
        assert_eq!(&R621GL_CODE[6][0x14..0x17], &[0x83, 0xF8, 0x0E]);
        assert_eq!(&R621GL_CODE[6][0x32..0x37], &[0xBB, 0x3E, 0x00, 0x00, 0x00]);
        assert_eq!(
            R621GL_DIRECT_CALLS[6],
            &[
                (0x1C, 0x0041_3E80),
                (0x2A, 0x0041_3DA0),
                (0x3E, 0x0041_3550),
                (0x46, 0x0041_D060),
                (0x59, 0x0041_3F90),
                (0x68, 0x0041_3330),
            ]
        );
        let gate =
            |level: u32| level.wrapping_add(R621GL_415B30_LEVEL_BIAS) < R621GL_415B30_LEVEL_LIMIT;
        assert_eq!(gate(R621GL_415B30_LEVEL_DUMP[0]), true);
        assert_eq!(gate(0), true);
        assert_eq!(gate(10), true);
        assert_eq!(gate(11), false);
        assert_eq!(gate(14), false);
        assert_eq!(R621GL_415B30_LEVEL_DUMP[0].wrapping_add(3), 3);
    }

    #[test]
    fn r621gl_4608c0_token_filter_and_buddy_mode() {
        assert_eq!(R621GL_4608C0_SKIP_TYPE, 40);
        assert_eq!(R621GL_4608C0_NAME_OFF, 0x18);
        assert_eq!(R621GL_4608C0_STR_CHAT_VA, 0x0059_3AB6);
        assert_eq!(R621GL_4608C0_STR_WHISPER_VA, 0x0059_3ABC);
        assert_eq!(R621GL_4608C0_STR_BUDDY_VA, 0x0059_3AC5);
        assert_eq!(
            R621GL_4608C0_STRINGS,
            [
                &b"bChat\0"[..],
                &b"bWhisper\0"[..],
                &b"bAddRemoveBuddy\0"[..]
            ]
        );
        assert_eq!(R621GL_4608C0_MODE_VA, 0x0082_651C);
        assert_eq!(R621GL_4608C0_MODE_DUMP, [0u32; 7]);
        assert_eq!(R621GL_4608C0_MODE_ACTIVE, 2);
        assert_eq!(R621GL_4608C0_BUDDY_VA, 0x0085_3228);
        assert_eq!(R621GL_4608C0_BUDDY_DUMP, [0u32; 7]);
        assert_eq!(&R621GL_CODE[7][0x0D..0x10], &[0x83, 0x38, 0x28]);
        assert_eq!(&R621GL_CODE[7][0x15..0x1A], &[0xBA, 0xB6, 0x3A, 0x59, 0x00]);
        assert_eq!(&R621GL_CODE[7][0x29..0x2E], &[0xBA, 0xBC, 0x3A, 0x59, 0x00]);
        assert_eq!(&R621GL_CODE[7][0x3D..0x42], &[0xBA, 0xC5, 0x3A, 0x59, 0x00]);
        assert_eq!(
            &R621GL_CODE[7][0x4E..0x55],
            &[0x83, 0x3D, 0x1C, 0x65, 0x82, 0x00, 0x02]
        );

        let names = ["bChat", "bWhisper", "bAddRemoveBuddy"];
        let run = |typ: u32, name: &str, mode: u32, buddy_avail: bool| -> (u32, bool) {
            let token = names.contains(&name);
            if typ != R621GL_4608C0_SKIP_TYPE && !token {
                if mode != R621GL_4608C0_MODE_ACTIVE {
                    return (0, false);
                }
                return (1, buddy_avail);
            }
            (1, false)
        };
        assert_eq!(run(40, "bChat", 0, false), (1, false));
        assert_eq!(run(0, "bChat", 0, false), (1, false));
        assert_eq!(run(0, "bWhisper", 0, false), (1, false));
        assert_eq!(run(0, "bAddRemoveBuddy", 0, false), (1, false));
        assert_eq!(run(0, "someone", 0, false), (0, false));
        assert_eq!(run(0, "someone", 2, true), (1, true));
        assert_eq!(run(0, "someone", 2, false), (1, false));
        assert_eq!(run(40, "someone", 2, true), (1, false));
    }

    #[test]
    fn r621gl_4ec610_initializes_1024_entry_table_observed_in_dump() {
        assert_eq!(R621GL_4EC610_BASE_VA, 0x0081_156C);
        assert_eq!(R621GL_4EC610_COUNT, 1024);
        assert_eq!(R621GL_4EC610_INDEX_OFF, 0x8004);
        assert_eq!(R621GL_4EC610_STRIDE, 32);
        assert_eq!(R621GL_4EC610_FIELD_A_OFF, 0x0C);
        assert_eq!(R621GL_4EC610_FIELD_A, 0x3780_0080);
        assert_eq!(R621GL_4EC610_FIELD_B_OFF, 0x10);
        assert_eq!(R621GL_4EC610_FIELD_B, 0x3F7F_FF00);
        assert_eq!(R621GL_4EC610_FIELD_C_OFF, 0x18);
        assert_eq!(R621GL_4EC610_FIELD_C, 0);
        assert_eq!(R621GL_4EC610_DUMP_OK_COUNT, 6);
        assert_eq!(R621GL_4EC610_ENTRY0_DUMP[3], R621GL_4EC610_FIELD_A);
        assert_eq!(R621GL_4EC610_ENTRY0_DUMP[4], R621GL_4EC610_FIELD_B);
        assert_eq!(R621GL_4EC610_ENTRY0_DUMP[6], 0);
        assert_eq!(R621GL_4EC610_ENTRY1_DUMP[3], R621GL_4EC610_FIELD_A);
        assert_eq!(R621GL_4EC610_ENTRY1_DUMP[4], R621GL_4EC610_FIELD_B);
        assert_eq!(R621GL_4EC610_ENTRY0_DUMP[5], 0xFFFF_FFFF);
        assert_eq!(R621GL_4EC610_ENTRY0_DUMP[1], 0x42BC_7F99);
        assert_eq!(R621GL_4EC610_ENTRY1_DUMP[1], 0x42BD_15D9);
        let fa = f32::from_bits(R621GL_4EC610_FIELD_A);
        let fb = f32::from_bits(R621GL_4EC610_FIELD_B);
        assert!((fa - 1.525_902_2e-5f32).abs() < 1e-10);
        assert!((fb - 0.999_984_74f32).abs() < 1e-7);
        assert_eq!(
            &R621GL_CODE[8][0x20..0x26],
            &[0x81, 0x7D, 0xFC, 0x00, 0x04, 0x00]
        );
        assert_eq!(
            &R621GL_CODE[8][0x37..0x3D],
            &[0x89, 0x82, 0x04, 0x80, 0x00, 0x00]
        );
        assert_eq!(
            &R621GL_CODE[8][0x46..0x4D],
            &[0xC7, 0x40, 0x0C, 0x80, 0x00, 0x80, 0x37]
        );
        assert_eq!(
            &R621GL_CODE[8][0x56..0x5D],
            &[0xC7, 0x40, 0x10, 0x00, 0xFF, 0x7F, 0x3F]
        );

        let mut buf =
            vec![0xAAAA_AAAAu32; R621GL_4EC610_INDEX_OFF as usize / 4 + R621GL_4EC610_COUNT + 8];
        let init = |buf: &mut Vec<u32>| {
            buf[0] = 0;
            for i in 0..R621GL_4EC610_COUNT {
                buf[R621GL_4EC610_INDEX_OFF as usize / 4 + i] = i as u32;
                buf[8 * i + 3] = R621GL_4EC610_FIELD_A;
                buf[8 * i + 4] = R621GL_4EC610_FIELD_B;
                buf[8 * i + 6] = R621GL_4EC610_FIELD_C;
            }
        };
        init(&mut buf);
        assert_eq!(buf[0], 0);
        assert_eq!(buf[1], 0xAAAA_AAAA);
        assert_eq!(buf[5], 0xAAAA_AAAA);
        assert_eq!(buf[7], 0xAAAA_AAAA);
        assert_eq!(buf[0x8004 / 4 + 1023], 1023);
        assert_eq!(buf[0x8004 / 4 + 1022], 1022);
        assert_eq!(buf[8 * 1023 + 3], 0x3780_0080);
        assert_eq!(buf[8 * 1023 + 4], 0x3F7F_FF00);
        assert_eq!(buf[8 * 1023 + 6], 0);
        let mut first = buf[0..8].to_vec();
        first[1] = R621GL_4EC610_ENTRY0_DUMP[1];
        first[2] = R621GL_4EC610_ENTRY0_DUMP[2];
        first[5] = R621GL_4EC610_ENTRY0_DUMP[5];
        assert_eq!(&first[..7], &R621GL_4EC610_ENTRY0_DUMP[..7]);
        assert_eq!(buf[7], 0xAAAA_AAAA);
        let mut second = buf[8..16].to_vec();
        second[0] = R621GL_4EC610_ENTRY1_DUMP[0];
        second[1] = R621GL_4EC610_ENTRY1_DUMP[1];
        second[2] = R621GL_4EC610_ENTRY1_DUMP[2];
        second[5] = R621GL_4EC610_ENTRY1_DUMP[5];
        assert_eq!(&second[..7], &R621GL_4EC610_ENTRY1_DUMP[..7]);
        assert_eq!(buf[15], 0xAAAA_AAAA);
    }

    #[test]
    fn r621gl_4f7c50_reset_words_and_install_callback() {
        assert_eq!(R621GL_4F7C50_GATE_VA, 0x0082_5D6C);
        assert_eq!(R621GL_4F7C50_GATE_DUMP, [0u32; 7]);
        assert_eq!(R621GL_4F7C50_ARG_VA, 0x007C_3C10);
        assert_eq!(R621GL_4F7C50_ARG_DUMP, [0u32; 7]);
        assert_eq!(R621GL_4F7C50_CB_VA, 0x004E_C6F0);
        assert_eq!(R621GL_4F7C50_CB_FIRST_BYTE, 0x55);
        assert_eq!(R621GL_4F7C50_OFF_CB_VA, 0x005C_3A10);
        assert_eq!(R621GL_4F7C50_OFF_CB_DUMP, [0x004E_C6F0; 7]);
        assert_eq!(R621GL_4F7C50_WORD_VAS.len(), 9);
        assert_eq!(R621GL_4F7C50_WORD_DUMP.len(), 9);
        assert_eq!(R621GL_4F7C50_WORD_DUMP[0], 0x0971);
        assert_eq!(R621GL_4F7C50_WORD_DUMP[2], 0x0970);
        assert!(R621GL_4F7C50_WORD_DUMP[3..].iter().all(|&w| w == 0x0101));
        assert_eq!(R621GL_4F7C50_WORD_SET, [0, 0, 0, 1, 0, 0, 0, 1, 1]);
        assert_eq!(
            &R621GL_CODE[9][0x06..0x0D],
            &[0x83, 0x3D, 0x6C, 0x5D, 0x82, 0x00, 0x00]
        );
        assert_eq!(&R621GL_CODE[9][0x14..0x19], &[0xB9, 0xF0, 0xC6, 0x4E, 0x00]);
        assert_eq!(
            &R621GL_CODE[9][0x64..0x6A],
            &[0x89, 0x0D, 0x10, 0x3A, 0x5C, 0x00]
        );

        let run = |gate: u32, words: &mut [u16; 9], off_cb: &mut u32| -> bool {
            if gate == 0 {
                return false;
            }
            *words = R621GL_4F7C50_WORD_SET;
            *off_cb = R621GL_4F7C50_CB_VA;
            true
        };
        let mut words = R621GL_4F7C50_WORD_DUMP;
        let mut cb = R621GL_4F7C50_OFF_CB_DUMP[0];
        assert_eq!(run(R621GL_4F7C50_GATE_DUMP[0], &mut words, &mut cb), false);
        assert_eq!(words, R621GL_4F7C50_WORD_DUMP);
        assert_eq!(cb, 0x004E_C6F0);
        assert_eq!(run(1, &mut words, &mut cb), true);
        assert_eq!(words, R621GL_4F7C50_WORD_SET);
        assert_eq!(cb, R621GL_4F7C50_CB_VA);
        assert_eq!(cb, 0x004E_C6F0);
    }

    #[test]
    fn r621gl_417570_angle_threshold_and_state_fallback() {
        assert_eq!(R621GL_417570_THRESH_VA, 0x0059_1E18);
        assert_eq!(R621GL_417570_THRESH_BITS, 0x3EE4_E11E);
        assert_eq!(R621GL_417570_THRESH.to_bits(), 0x3EE4_E11E);
        assert!((R621GL_417570_THRESH - 0.447_030_007_839_202_9f32).abs() < 1e-7);
        assert_eq!(R621GL_417570_ANGLE_OFF, 0x7F4);
        assert_eq!(R621GL_417570_DELTA_OFF, 0x7FA);
        assert_eq!(R621GL_417570_STATE_OFF, 0x2AC);
        assert_eq!(R621GL_417570_STATE_MATCH, 3);
        assert_eq!(R621GL_417570_DELTA_MAX, 2);
        assert_eq!(
            &R621GL_CODE[10][0x1C..0x22],
            &[0x8B, 0x80, 0xF4, 0x07, 0x00, 0x00]
        );
        assert_eq!(
            &R621GL_CODE[10][0x46..0x4C],
            &[0x8B, 0x80, 0xFA, 0x07, 0x00, 0x00]
        );
        assert_eq!(&R621GL_CODE[10][0x4C..0x4F], &[0xC1, 0xF8, 0x10]);
        assert_eq!(
            &R621GL_CODE[10][0x5D..0x64],
            &[0x83, 0xB8, 0xAC, 0x02, 0x00, 0x00, 0x03]
        );

        let run = |angle: f32, delta_word: i32, state: i32| -> bool {
            if angle.abs() < R621GL_417570_THRESH {
                let v = delta_word >> 16;
                let v = if v <= 0 { -v } else { v };
                if v < R621GL_417570_DELTA_MAX {
                    return true;
                }
            }
            state == R621GL_417570_STATE_MATCH
        };
        assert_eq!(run(0.0, 0x0001_0000, 0), true);
        assert_eq!(run(-0.2, 0x0001_0000, 0), true);
        assert_eq!(run(0.2, -0x1_0000, 0), true);
        assert_eq!(run(0.446, 0x0001_0000, 0), true);
        assert_eq!(run(0.447_030_01, 0x0001_0000, 0), false);
        assert_eq!(run(0.5, 0x0001_0000, 3), true);
        assert_eq!(run(0.5, 0x0001_0000, 2), false);
        assert_eq!(run(-0.2, 0x0002_0000, 0), false);
        assert_eq!(run(-0.2, 0x0002_0000, 3), true);
        assert_eq!(run(0.5, 0x0002_0000, 3), true);
        assert_eq!(run(0.5, 0x0002_0000, 0), false);
        assert_eq!(run(f32::NAN, 0x0001_0000, 0), false);
    }

    #[test]
    fn r621gl_4b7cf0_stamp_step_and_clamp_to_255() {
        assert_eq!(R621GL_4B7CF0_NOW_VA, 0x009E_6D54);
        assert_eq!(
            R621GL_4B7CF0_NOW_DUMP,
            [4066, 3960, 3962, 4527, 4527, 2328, 5712]
        );
        assert_eq!(R621GL_4B7CF0_VALUE_OFF, 0xD4);
        assert_eq!(R621GL_4B7CF0_STAMP_OFF, 0xDC);
        assert_eq!(R621GL_4B7CF0_STEP, 16);
        assert_eq!(R621GL_4B7CF0_MAX, 255);
        assert_eq!(
            &R621GL_CODE[11][0x0A..0x0F],
            &[0xA1, 0x54, 0x6D, 0x9E, 0x00]
        );
        assert_eq!(&R621GL_CODE[11][0x29..0x2C], &[0x83, 0xC0, 0x10]);
        assert_eq!(
            &R621GL_CODE[11][0x34..0x39],
            &[0x3D, 0xFF, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R621GL_CODE[11][0x58..0x62],
            &[0x81, 0xB8, 0xD4, 0x00, 0x00, 0x00, 0xFF, 0x00, 0x00, 0x00]
        );

        let run = |val: i32, stamp: i32, now: u32| -> (i32, i32) {
            let mut v = val;
            let mut s = stamp;
            if now as i32 != s {
                v = (v + 16).clamp(0, 255);
                s = now as i32;
            }
            (v, s)
        };
        for &now in R621GL_4B7CF0_NOW_DUMP.iter() {
            assert_eq!(run(0, 0, now), (16, now as i32));
            assert_eq!(run(100, now as i32, now), (100, now as i32));
            assert_eq!(run(240, 0, now), (255, now as i32));
        }
        assert_eq!(run(250, 0, 0xFE2), (255, 4066));
        assert_eq!(run(255, 0, 0xFE2), (255, 4066));
        assert_eq!(run(-16, 0, 0xFE2), (0, 4066));
        assert_eq!(run(-100, 0, 0xFE2), (0, 4066));
        assert_eq!(run(-100, 0xFE2, 0xFE2), (-100, 4066));
        assert_eq!(run(240, 0xFE2, 0xFE2), (240, 4066));
    }

    #[test]
    fn r621gl_4f2c20_gate_clock_hi_and_8_byte_budget() {
        assert_eq!(R621GL_4F2C20_GATE_VA, 0x0082_44D4);
        assert_eq!(R621GL_4F2C20_GATE_DUMP, [0u32; 7]);
        assert_eq!(R621GL_4F2C20_CLOCK_VA, 0x0082_6566);
        assert_eq!(R621GL_4F2C20_CLOCK_DUMP, [0x1_0000; 7]);
        assert_eq!(R621GL_4F2C20_CLOCK_SHIFT, 16);
        assert_eq!(R621GL_4F2C20_CLOCK_HI_DUMP, 1);
        assert_eq!(R621GL_4F2C20_CLOCK_DUMP[0] >> 16, 1);
        assert_eq!(R621GL_4F2C20_LIST_VA, 0x0082_4444);
        assert_eq!(R621GL_4F2C20_LIST_DUMP, [0u32; 7]);
        assert_eq!(R621GL_4F2C20_LIMIT, 8);
        assert_eq!(R621GL_4F2C20_BUF_LEN, 20);
        assert_eq!(R621GL_4F2C20_BUF_DWORDS, 5);
        assert_eq!(
            &R621GL_CODE[12][0x0F..0x14],
            &[0xBA, 0x14, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R621GL_CODE[12][0x37..0x3D],
            &[0x83, 0x3D, 0xD4, 0x44, 0x82, 0x00]
        );
        assert_eq!(
            &R621GL_CODE[12][0x40..0x46],
            &[0x8B, 0x15, 0x66, 0x65, 0x82, 0x00]
        );
        assert_eq!(&R621GL_CODE[12][0x4B..0x4E], &[0xC1, 0xFA, 0x10]);
        assert_eq!(&R621GL_CODE[12][0x55..0x58], &[0x83, 0xF8, 0x08]);

        let run = |gate: u32, hi: i32, list: i32| -> bool {
            gate != 0 && hi + list < R621GL_4F2C20_LIMIT
        };
        assert_eq!(run(R621GL_4F2C20_GATE_DUMP[0], 1, 0), false);
        assert_eq!(run(1, 1, 0), true);
        assert_eq!(run(1, 7, 0), true);
        assert_eq!(run(1, 7, 1), false);
        assert_eq!(run(1, 1, 6), true);
        assert_eq!(run(1, 1, 7), false);
        assert_eq!(run(1, 8, 0), false);
        assert_eq!(run(1, 0, 7), true);
        let block = |a1: u32, a2: u32| -> [u32; 5] { [a2, 0, 0, 0, 0] };
        assert_eq!(block(0x1111_2222, 0x3333_4444), [0x3333_4444, 0, 0, 0, 0]);
    }

    #[test]
    fn r621gl_56bd50_unpacks_565_alpha_words() {
        assert_eq!(R621GL_56BD50_MASK_5, 0x1F);
        assert_eq!(R621GL_56BD50_MASK_6, 0x3F);
        assert_eq!(R621GL_56BD50_SHIFT_R, 3);
        assert_eq!(R621GL_56BD50_SHIFT_G, 10);
        assert_eq!(R621GL_56BD50_SHIFT_B, 19);
        assert_eq!(R621GL_56BD50_SHIFT_A, 24);
        assert_eq!(R621GL_56BD50_IN_STRIDE, 4);
        assert_eq!(R621GL_56BD50_OUT_STRIDE, 4);
        assert_eq!(
            &R621GL_CODE[13][0x1D..0x23],
            &[0x81, 0xE2, 0xFF, 0xFF, 0x00, 0x00]
        );
        assert_eq!(&R621GL_CODE[13][0x25..0x28], &[0xC1, 0xFE, 0x0B]);
        assert_eq!(&R621GL_CODE[13][0x28..0x2B], &[0x83, 0xE6, 0x1F]);
        assert_eq!(&R621GL_CODE[13][0x34..0x37], &[0x83, 0xE6, 0x3F]);
        assert_eq!(&R621GL_CODE[13][0x37..0x3A], &[0x83, 0xE2, 0x1F]);
        assert_eq!(&R621GL_CODE[13][0x49..0x4C], &[0xC1, 0xE7, 0x18]);
        assert_eq!(&R621GL_CODE[13][0x4C..0x4F], &[0xC1, 0xE2, 0x13]);
        assert_eq!(&R621GL_CODE[13][0x58..0x5B], &[0xC1, 0xE7, 0x0A]);

        let unpack = |w: u16, alpha: u8| -> u32 {
            let w = w as u32;
            let r = (w & 0x1F) << 3;
            let g = ((w >> 5) & 0x3F) << 10;
            let b = ((w >> 11) & 0x1F) << 19;
            r | g | b | ((alpha as u32) << 24)
        };
        assert_eq!(unpack(0xFFFF, 0xFF), 0xFFF8_FCF8);
        assert_eq!(unpack(0x0000, 0x00), 0);
        assert_eq!(unpack(0x0000, 0xFF), 0xFF00_0000);
        assert_eq!(unpack(0x7FFF, 0x01), 0x0178_FCF8);
        assert_eq!(unpack(0x0821, 0x80), 0x8008_0408);
        assert_eq!(unpack(0x0001, 0x00), 0x0000_0008);
        assert_eq!(unpack(0x0020, 0x00), 0x0000_0400);
        assert_eq!(unpack(0x0800, 0x00), 0x0008_0000);
        let records: [[u8; 4]; 2] = [[0x21, 0x08, 0x00, 0x80], [0xFF, 0xFF, 0x00, 0xFF]];
        let out: Vec<u32> = records
            .iter()
            .map(|r| unpack(u16::from_le_bytes([r[0], r[1]]), r[3]))
            .collect();
        assert_eq!(out, vec![0x8008_0408, 0xFFF8_FCF8]);
    }
}
