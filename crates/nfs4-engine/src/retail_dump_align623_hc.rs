//! Round 623 Batch HC -- dump-numeric alignment of 14 functions (170-173 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! Dump globals quoted in the tests were read through the same kit; branches
//! that are dormant in all seven captures (guards zero, empty lists) are
//! modeled from the pinned instruction bytes with synthetic inputs.

#![allow(dead_code)]

pub const R623HC_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R623HC_NAMES: [&str; 14] = [
    "sub_418DC0",
    "sub_48E670",
    "sub_4B30D0",
    "sub_41D9E0",
    "sub_453430",
    "sub_4A05B0",
    "sub_4C6780",
    "sub_511270",
    "sub_5587B0",
    "sub_40B750",
    "sub_502900",
    "sub_518A60",
    "sub_42EAF0",
    "sub_46EA10",
];

pub const R623HC_EAS: [u32; 14] = [
    0x00418DC0, 0x0048E670, 0x004B30D0, 0x0041D9E0, 0x00453430, 0x004A05B0, 0x004C6780, 0x00511270,
    0x005587B0, 0x0040B750, 0x00502900, 0x00518A60, 0x0042EAF0, 0x0046EA10,
];

pub const R623HC_SIZES: [u16; 14] = [
    170, 170, 170, 171, 171, 171, 171, 171, 171, 172, 172, 172, 173, 173,
];

pub const R623HC_CODE_SHA256: [&str; 14] = [
    "cffb0be905d31676b237a77bc7cbb7ab30368fb36d49851b27dafbb25bd98fea",
    "b8829336d4ce7d5006433791e17d80ad6c45a05ac29d941ea49e0c167f2daa2b",
    "52ed2a6e5f4e2cebc898ba176d781702bc14f1bee847eafdb9dcb988a6c8b6e2",
    "3a59dc5d29fbc41ac5e2a8f2c30fd7d462751891e2fc102847ee61ff693fd693",
    "d851c68dce7e1f58b75fa1f88040b434432836332ac71ed2b685ceee4a58f4dd",
    "e06adf42640440612e1b7bce7f9a4024dd09903801ab2073663e1f7ebafe7fbb",
    "1fb1fcd62f3eb2406afd8d0b294f63104d96df9d940502941926ac9be64e484c",
    "a4ae4c9ebf28ee560444643296482b26223a87276c1217cf4ddb7045dc0cd682",
    "4a9eadc085748e690352719e44034d6a9ccb9caa80556bcc36864c86fa18d88c",
    "979dfa94096044133a3d2a0b539145832688e314e812d74b4b488777fe371de4",
    "7368bde091b9308d94d41106112d8bea8d7782d7bcd2d4ad76548a94c37886a9",
    "2aaa4e692dd5c4420c334cf490e0ac9df8f9d8a0b53ef0c8c68d033a2b91038c",
    "00e5d59578d2706763040d1223b88856438cbe3937686a97c4950b30b608eb6d",
    "abb32619aa46dfcd62c654cbbdc7ca7c0fa2b61799fcf349867bc54762c606c3",
];

pub const R623HC_CODE_FNV64: [u64; 14] = [
    0x4D07_C0FC_513E_23E0,
    0xF5A8_FC7A_E593_7141,
    0xF753_E8D2_4DF0_3900,
    0x3ED5_E0F1_75EA_9B0F,
    0x0604_FDB0_8C0B_ACE3,
    0x2C7F_BB24_22EA_36D4,
    0x48D5_BF2E_710E_6B39,
    0x0BF3_984B_2292_509D,
    0x291E_E91A_0C70_EBAB,
    0x61F3_189B_2DFD_4405,
    0x1935_BC01_A65D_E622,
    0x2265_1521_63FB_3638,
    0xBEA4_F150_6CA3_48FF,
    0x06B3_5DBC_1579_5BD6,
];

pub const R623HC_CODE: [&[u8]; 14] = [
    &[
        0x51, 0x52, 0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x31, 0xD2, 0x89,
        0x55, 0xF8, 0x8B, 0x0D, 0xD4, 0x4C, 0x7C, 0x00, 0x85, 0xC9, 0x74, 0x0C, 0x83, 0xF9, 0x02,
        0x74, 0x07, 0x31, 0xC0, 0xE9, 0x7C, 0x00, 0x00, 0x00, 0x31, 0xF6, 0x89, 0x75, 0xFC, 0xEB,
        0x06, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x04, 0x7D, 0x3A, 0x8B, 0x45,
        0xFC, 0xC1, 0xE0, 0x02, 0x03, 0x45, 0xF4, 0x81, 0xB8, 0x68, 0x05, 0x00, 0x00, 0xCD, 0xCC,
        0xCC, 0x3E, 0x7E, 0x07, 0xC7, 0x45, 0xF8, 0x01, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xC1,
        0xE0, 0x02, 0x03, 0x45, 0xF4, 0x81, 0xB8, 0x58, 0x05, 0x00, 0x00, 0xCD, 0xCC, 0xCC, 0x3E,
        0x7E, 0xC3, 0xC7, 0x45, 0xF8, 0x01, 0x00, 0x00, 0x00, 0xEB, 0xBA, 0x8B, 0x45, 0xF4, 0x81,
        0xB8, 0x7C, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x3F, 0x7E, 0x07, 0xC7, 0x45, 0xF8, 0x01,
        0x00, 0x00, 0x00, 0x8B, 0x45, 0xF4, 0x81, 0xB8, 0x78, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x3F, 0x7E, 0x07, 0xC7, 0x45, 0xF8, 0x01, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0x89, 0xEC,
        0x5D, 0x5E, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8,
        0x31, 0xD2, 0x89, 0x55, 0xFC, 0xEB, 0x06, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x8B, 0x55,
        0xFC, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0x83, 0x3C, 0x85, 0xB4, 0x64,
        0x5B, 0x00, 0x00, 0x74, 0x18, 0x8B, 0x55, 0xFC, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00,
        0x29, 0xD0, 0x8B, 0x04, 0x85, 0xB4, 0x64, 0x5B, 0x00, 0x3B, 0x45, 0xF8, 0x75, 0xCC, 0x8B,
        0x55, 0xFC, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0x83, 0x3C, 0x85, 0xB4,
        0x64, 0x5B, 0x00, 0x00, 0x74, 0x43, 0x8B, 0x55, 0xFC, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00,
        0x00, 0x29, 0xD0, 0x8B, 0x34, 0x85, 0xBC, 0x64, 0x5B, 0x00, 0x8B, 0x55, 0xF4, 0x8D, 0x04,
        0xD5, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1, 0xE0, 0x02, 0x29, 0xD0, 0xBF, 0x34, 0xDB,
        0x68, 0x00, 0xC1, 0xE0, 0x03, 0xB9, 0x18, 0x01, 0x00, 0x00, 0x01, 0xC7, 0x57, 0x89, 0xC8,
        0xC1, 0xE9, 0x02, 0xF2, 0xA5, 0x8A, 0xC8, 0x80, 0xE1, 0x03, 0xF2, 0xA4, 0x5F, 0x89, 0xEC,
        0x5D, 0x5F, 0x5E, 0x59, 0xC3,
    ],
    &[
        0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x24, 0x89, 0x45, 0xDC, 0x89, 0x55, 0xE0, 0x89, 0x5D,
        0xE4, 0x89, 0x4D, 0xE8, 0x31, 0xD2, 0x89, 0x55, 0xF0, 0x8B, 0x45, 0xDC, 0x89, 0x45, 0xF4,
        0x8B, 0x45, 0xF4, 0x8B, 0x40, 0x24, 0xC1, 0xF8, 0x10, 0x29, 0x45, 0xE8, 0x8B, 0x1D, 0x58,
        0x1A, 0x74, 0x00, 0x83, 0xC3, 0x05, 0x8B, 0x45, 0xE8, 0x8B, 0x55, 0xE8, 0xC1, 0xFA, 0x1F,
        0xF7, 0xFB, 0x8B, 0x55, 0xF4, 0x8B, 0x52, 0x5C, 0xC1, 0xFA, 0x10, 0x01, 0xD0, 0x98, 0x89,
        0x45, 0xEC, 0x8B, 0x45, 0xF4, 0x8B, 0x40, 0x66, 0xC1, 0xF8, 0x10, 0x3B, 0x45, 0xEC, 0x7E,
        0x2D, 0x8B, 0x45, 0xEC, 0x8B, 0x55, 0xF4, 0x66, 0x89, 0x42, 0x5C, 0x8B, 0x45, 0xF4, 0x83,
        0x78, 0x60, 0x00, 0x74, 0x1A, 0x8B, 0x5D, 0xF4, 0x8B, 0x5B, 0x5A, 0xC1, 0xFB, 0x10, 0x8B,
        0x55, 0xE0, 0x8B, 0x45, 0xDC, 0x31, 0xC9, 0x8B, 0x75, 0xF4, 0xFF, 0x56, 0x60, 0x89, 0x45,
        0xF0, 0x8B, 0x45, 0x0C, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x8B, 0x45,
        0xE4, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x8B, 0x45, 0xF0, 0x89, 0xEC,
        0x5D, 0x5E, 0xC2, 0x04, 0x00,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x83, 0x3D, 0xE4, 0x4C, 0x7C, 0x00,
        0x0F, 0x75, 0x27, 0x8B, 0x45, 0xFC, 0x81, 0xB8, 0xF8, 0x00, 0x00, 0x00, 0x4C, 0x04, 0x00,
        0x00, 0x7C, 0x18, 0x8B, 0x45, 0xFC, 0x81, 0xB8, 0xF8, 0x00, 0x00, 0x00, 0xCD, 0x05, 0x00,
        0x00, 0x7F, 0x09, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3, 0x83, 0x3D, 0xE4,
        0x4C, 0x7C, 0x00, 0x0C, 0x75, 0x3C, 0x8B, 0x45, 0xFC, 0x81, 0xB8, 0xF8, 0x00, 0x00, 0x00,
        0x20, 0x03, 0x00, 0x00, 0x7C, 0x0F, 0x8B, 0x45, 0xFC, 0x81, 0xB8, 0xF8, 0x00, 0x00, 0x00,
        0x89, 0x03, 0x00, 0x00, 0x7E, 0xD0, 0x8B, 0x45, 0xFC, 0x81, 0xB8, 0xF8, 0x00, 0x00, 0x00,
        0xDB, 0x00, 0x00, 0x00, 0x7C, 0x0F, 0x8B, 0x45, 0xFC, 0x81, 0xB8, 0xF8, 0x00, 0x00, 0x00,
        0x52, 0x01, 0x00, 0x00, 0x7E, 0xB2, 0x83, 0x3D, 0xE4, 0x4C, 0x7C, 0x00, 0x10, 0x75, 0x1E,
        0x8B, 0x45, 0xFC, 0x81, 0xB8, 0xF8, 0x00, 0x00, 0x00, 0x18, 0x01, 0x00, 0x00, 0x7C, 0x0F,
        0x8B, 0x45, 0xFC, 0x81, 0xB8, 0xF8, 0x00, 0x00, 0x00, 0x7C, 0x01, 0x00, 0x00, 0x7E, 0x8B,
        0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x81, 0xEC, 0x48, 0x01, 0x00, 0x00, 0x89, 0x45, 0xE4, 0x89, 0x55, 0xF8,
        0x89, 0x5D, 0xE8, 0x89, 0x4D, 0xEC, 0x8B, 0x45, 0xE8, 0xC7, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x8B, 0x45, 0xF8, 0x8D, 0x95, 0xB8, 0xFE, 0xFF, 0xFF, 0xC7, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x31, 0xC0, 0xE8, 0xBC, 0xCC, 0xFF, 0xFF, 0xBA, 0x5C, 0x00, 0x00, 0x00, 0x8D, 0x85, 0xB8,
        0xFE, 0xFF, 0xFF, 0xE8, 0xAC, 0x50, 0x0F, 0x00, 0x40, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xE4,
        0x50, 0x68, 0x48, 0x35, 0x59, 0x00, 0x8B, 0x45, 0xFC, 0x50, 0xE8, 0xF6, 0x29, 0x0F, 0x00,
        0x83, 0xC4, 0x0C, 0xBA, 0x4F, 0x35, 0x59, 0x00, 0x8D, 0x85, 0xB8, 0xFE, 0xFF, 0xFF, 0xE8,
        0x7B, 0x2C, 0x0F, 0x00, 0x89, 0x45, 0xF4, 0x83, 0x7D, 0xF4, 0x00, 0x74, 0x2D, 0x8B, 0x45,
        0x08, 0x8B, 0x4D, 0xEC, 0x8B, 0x5D, 0xE8, 0x8B, 0x55, 0xF8, 0x50, 0x8B, 0x45, 0xF4, 0xE8,
        0x55, 0xFE, 0xFF, 0xFF, 0x89, 0x45, 0xF0, 0x8B, 0x45, 0xF4, 0xE8, 0x0A, 0x2E, 0x0F, 0x00,
        0x83, 0x7D, 0xF0, 0x00, 0x74, 0x07, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x02, 0x31, 0xC0,
        0x89, 0xEC, 0x5D, 0xC2, 0x04, 0x00,
    ],
    &[
        0x53, 0x51, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x1C, 0x02, 0x00, 0x00, 0x89, 0x45, 0xE4, 0x89,
        0x55, 0xF0, 0x8B, 0x45, 0xF0, 0xBA, 0x89, 0x7A, 0x59, 0x00, 0xE8, 0x4A, 0x5B, 0x0A, 0x00,
        0x89, 0x45, 0xE8, 0x8B, 0x45, 0xE4, 0xBA, 0x8C, 0x7A, 0x59, 0x00, 0xE8, 0x3A, 0x5B, 0x0A,
        0x00, 0x89, 0x45, 0xEC, 0x83, 0x7D, 0xE8, 0x00, 0x74, 0x06, 0x83, 0x7D, 0xEC, 0x00, 0x75,
        0x07, 0xB8, 0xFF, 0xFF, 0xFF, 0xFF, 0xEB, 0x61, 0x31, 0xDB, 0x89, 0x5D, 0xFC, 0x8B, 0x4D,
        0xE8, 0xBB, 0x00, 0x02, 0x00, 0x00, 0xBA, 0x01, 0x00, 0x00, 0x00, 0x8D, 0x85, 0xE4, 0xFD,
        0xFF, 0xFF, 0xE8, 0xFF, 0x79, 0x0A, 0x00, 0x89, 0x45, 0xF4, 0x83, 0x7D, 0xF4, 0x00, 0x74,
        0x28, 0x8B, 0x4D, 0xEC, 0x8B, 0x5D, 0xF4, 0xBA, 0x01, 0x00, 0x00, 0x00, 0x8D, 0x85, 0xE4,
        0xFD, 0xFF, 0xFF, 0xE8, 0xF0, 0xCB, 0x0A, 0x00, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF4, 0x3B,
        0x45, 0xF8, 0x74, 0xBE, 0xC7, 0x45, 0xFC, 0x01, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xE8, 0xE8,
        0x86, 0x5C, 0x0A, 0x00, 0x8B, 0x45, 0xEC, 0xE8, 0x7E, 0x5C, 0x0A, 0x00, 0x8B, 0x45, 0xFC,
        0x89, 0xEC, 0x5D, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x20, 0x0F, 0x00, 0x00, 0x89, 0x45,
        0xFC, 0xB9, 0xC7, 0x03, 0x00, 0x00, 0x8D, 0xBD, 0xE0, 0xF0, 0xFF, 0xFF, 0xBE, 0x10, 0x3C,
        0x7C, 0x00, 0xF3, 0xA5, 0x8B, 0x45, 0xFC, 0xE8, 0x36, 0x16, 0x08, 0x00, 0x85, 0xC0, 0x74,
        0x0F, 0x8B, 0x45, 0xFC, 0xE8, 0x2A, 0xEB, 0x08, 0x00, 0x3D, 0x28, 0x0D, 0x04, 0x00, 0x76,
        0x04, 0x31, 0xC0, 0xEB, 0x62, 0xBA, 0x28, 0x0D, 0x04, 0x00, 0xB8, 0xD8, 0x2E, 0x78, 0x00,
        0xE8, 0xBC, 0x14, 0x08, 0x00, 0x8B, 0x45, 0xFC, 0xBA, 0xD8, 0x2E, 0x78, 0x00, 0xE8, 0x23,
        0xEB, 0x08, 0x00, 0xB8, 0xD8, 0x2E, 0x78, 0x00, 0xE8, 0x49, 0x06, 0x00, 0x00, 0x85, 0xC0,
        0x75, 0x08, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0xC3, 0xB9, 0x29, 0x06, 0x00, 0x00,
        0xBF, 0x04, 0x3C, 0x7C, 0x00, 0xBE, 0xD8, 0x2E, 0x78, 0x00, 0xF3, 0xA5, 0xB9, 0xC7, 0x03,
        0x00, 0x00, 0x8D, 0xB5, 0xE0, 0xF0, 0xFF, 0xFF, 0xBF, 0x10, 0x3C, 0x7C, 0x00, 0xF3, 0xA5,
        0xBA, 0x01, 0x00, 0x00, 0x00, 0x89, 0x15, 0x00, 0x3C, 0x7C, 0x00, 0x89, 0xD0, 0x89, 0xEC,
        0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0xB8, 0x90, 0x3A, 0x85, 0x00,
        0x8D, 0x5D, 0xF0, 0x8D, 0x55, 0xEC, 0xE8, 0xD6, 0x90, 0x00, 0x00, 0x31, 0xC9, 0x8D, 0x45,
        0xF4, 0xE8, 0x9C, 0xC4, 0xF5, 0xFF, 0x8B, 0x55, 0xEC, 0x8B, 0x0D, 0x64, 0x90, 0x82, 0x00,
        0x29, 0xCA, 0x8B, 0x45, 0xEC, 0x29, 0xC8, 0x85, 0xD2, 0x7F, 0x02, 0xF7, 0xD8, 0x89, 0x45,
        0xF8, 0x8B, 0x55, 0xF0, 0x8B, 0x35, 0x68, 0x90, 0x82, 0x00, 0x29, 0xF2, 0x8B, 0x45, 0xF0,
        0x29, 0xF0, 0x85, 0xD2, 0x7F, 0x02, 0xF7, 0xD8, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xF8, 0x01,
        0x7F, 0x10, 0x83, 0x7D, 0xFC, 0x01, 0x7F, 0x0A, 0xA1, 0x6C, 0x90, 0x82, 0x00, 0x3B, 0x45,
        0xF4, 0x74, 0x07, 0xE8, 0x5F, 0xFF, 0xFF, 0xFF, 0xEB, 0x1B, 0x83, 0x3D, 0x60, 0x90, 0x82,
        0x00, 0x00, 0x74, 0x12, 0xA1, 0x54, 0x6D, 0x9E, 0x00, 0x3B, 0x05, 0x60, 0x90, 0x82, 0x00,
        0x7C, 0x05, 0xE8, 0x12, 0xFF, 0xFF, 0xFF, 0x83, 0x3D, 0x60, 0x90, 0x82, 0x00, 0x00, 0x74,
        0x0C, 0x31, 0xC0, 0xA3, 0xF4, 0xDB, 0x8A, 0x00, 0xE8, 0xBD, 0xBC, 0xF5, 0xFF, 0x89, 0xEC,
        0x5D, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x56, 0x57, 0x55, 0x89, 0xC1, 0x89, 0xD6, 0x8B, 0x5A, 0x14, 0x66, 0x8B, 0x53,
        0x06, 0x31, 0xFF, 0x66, 0x85, 0xD2, 0x77, 0x12, 0x83, 0x78, 0x44, 0x00, 0x0F, 0x85, 0x7C,
        0x00, 0x00, 0x00, 0x89, 0xF8, 0x5D, 0x5F, 0x5E, 0x59, 0x5B, 0xC3, 0x8B, 0x0D, 0x24, 0x3A,
        0x5C, 0x00, 0x51, 0xFF, 0x15, 0xF0, 0xF4, 0x58, 0x00, 0x31, 0xC0, 0x57, 0x66, 0x8B, 0x43,
        0x06, 0x50, 0x8B, 0x6B, 0x08, 0x55, 0x8B, 0x46, 0x4C, 0x50, 0xE8, 0x59, 0x60, 0x03, 0x00,
        0x89, 0xC1, 0x83, 0xF8, 0xFF, 0x75, 0x33, 0xE8, 0x53, 0x60, 0x03, 0x00, 0x3D, 0x47, 0x27,
        0x00, 0x00, 0x74, 0x12, 0x3D, 0x33, 0x27, 0x00, 0x00, 0x74, 0x0B, 0xBF, 0x01, 0x00, 0x00,
        0x00, 0x66, 0xC7, 0x43, 0x06, 0x00, 0x00, 0x8B, 0x0D, 0x24, 0x3A, 0x5C, 0x00, 0x51, 0xFF,
        0x15, 0xD0, 0xF5, 0x58, 0x00, 0x89, 0xF8, 0x5D, 0x5F, 0x5E, 0x59, 0x5B, 0xC3, 0x85, 0xC0,
        0x7E, 0xE7, 0x66, 0x8B, 0x73, 0x06, 0x8B, 0x53, 0x08, 0x29, 0xC6, 0x01, 0xC2, 0x66, 0x89,
        0x73, 0x06, 0x89, 0x53, 0x08, 0xEB, 0xD3, 0x8B, 0x40, 0x3C, 0xFF, 0x51, 0x44, 0x89, 0xF8,
        0x5D, 0x5F, 0x5E, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x31, 0xD2,
        0x89, 0x55, 0xF8, 0xEB, 0x23, 0x8B, 0x5D, 0xFC, 0x8B, 0x45, 0xFC, 0xBA, 0x15, 0x00, 0x00,
        0x00, 0xE8, 0x8C, 0xDE, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0xC7, 0x80, 0xB0, 0x05, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x3B, 0x05,
        0x7C, 0x1A, 0x66, 0x00, 0x7D, 0x25, 0x8B, 0x45, 0xF8, 0x8B, 0x04, 0x85, 0x48, 0x1C, 0x66,
        0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x3B, 0x45, 0xF0, 0x74, 0xDA, 0x8B, 0x45, 0xFC,
        0x8B, 0x80, 0xB0, 0x05, 0x00, 0x00, 0x3B, 0x45, 0xF0, 0x74, 0xAF, 0xEB, 0xCA, 0x8B, 0x5D,
        0xF0, 0x8B, 0x45, 0xF0, 0xBA, 0x1D, 0x00, 0x00, 0x00, 0xE8, 0x39, 0xDE, 0xFF, 0xFF, 0x8B,
        0x45, 0xF4, 0x83, 0xB8, 0xEC, 0x06, 0x00, 0x00, 0x00, 0x74, 0x19, 0x8B, 0x45, 0xF4, 0xF6,
        0x80, 0xC4, 0x06, 0x00, 0x00, 0x10, 0x75, 0x0D, 0x8B, 0x45, 0xF4, 0xC7, 0x80, 0xEC, 0x06,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x55, 0xF4, 0x8B, 0x45, 0xF0, 0xE8, 0xF9, 0x05,
        0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x80, 0xB8, 0x55,
        0x04, 0x00, 0x00, 0x00, 0x0F, 0x84, 0x8F, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xD9, 0x80,
        0x3C, 0x04, 0x00, 0x00, 0xD9, 0xE1, 0xD9, 0xE8, 0xDE, 0xD9, 0xDF, 0xE0, 0x9E, 0x73, 0x42,
        0x8B, 0x45, 0xFC, 0x83, 0xB8, 0xE0, 0x00, 0x00, 0x00, 0x01, 0x74, 0x0C, 0x8B, 0x45, 0xFC,
        0x83, 0xB8, 0xE0, 0x00, 0x00, 0x00, 0x02, 0x75, 0x11, 0x8B, 0x45, 0xFC, 0xD9, 0x80, 0x3C,
        0x04, 0x00, 0x00, 0xD8, 0x0D, 0xEC, 0xBD, 0x59, 0x00, 0xEB, 0x0F, 0x8B, 0x45, 0xFC, 0xD9,
        0x80, 0x3C, 0x04, 0x00, 0x00, 0xD8, 0x0D, 0xF0, 0xBD, 0x59, 0x00, 0xD9, 0x98, 0x3C, 0x04,
        0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3, 0x8B, 0x45, 0xFC, 0xD9, 0x80, 0x3C, 0x04, 0x00, 0x00,
        0xD9, 0xE1, 0xD9, 0xE8, 0xDE, 0xD9, 0xDF, 0xE0, 0x9E, 0x76, 0x25, 0x8B, 0x45, 0xFC, 0x80,
        0xB8, 0x53, 0x04, 0x00, 0x00, 0x01, 0x74, 0x04, 0x89, 0xEC, 0x5D, 0xC3, 0x8B, 0x45, 0xFC,
        0xD9, 0x80, 0x3C, 0x04, 0x00, 0x00, 0xD8, 0x0D, 0xF4, 0xBD, 0x59, 0x00, 0xD9, 0x98, 0x3C,
        0x04, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x18, 0x89, 0x45, 0xF4, 0x31, 0xD2,
        0x89, 0x55, 0xFC, 0x83, 0x3D, 0xDC, 0x35, 0x85, 0x00, 0x00, 0x0F, 0x84, 0x85, 0x00, 0x00,
        0x00, 0x83, 0x3D, 0xC8, 0x28, 0x85, 0x00, 0x00, 0x75, 0x11, 0xBE, 0x01, 0x00, 0x00, 0x00,
        0xFF, 0x15, 0x4C, 0x5F, 0x82, 0x00, 0x89, 0x35, 0xC8, 0x28, 0x85, 0x00, 0xBB, 0x0C, 0x00,
        0x00, 0x00, 0x8D, 0x45, 0xE8, 0x31, 0xD2, 0xE8, 0x68, 0xE1, 0x02, 0x00, 0x8D, 0x45, 0xE8,
        0x50, 0x6A, 0x05, 0x68, 0x0F, 0xEA, 0x59, 0x00, 0xFF, 0x15, 0x58, 0x5F, 0x82, 0x00, 0x83,
        0xC4, 0x0C, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x7D, 0x12, 0x31, 0xD2, 0x66, 0x89,
        0x15, 0xE4, 0x2E, 0x85, 0x00, 0xC7, 0x45, 0xFC, 0xFF, 0xFF, 0xFF, 0xFF, 0xEB, 0x18, 0x8B,
        0x45, 0xF8, 0x66, 0xA3, 0xE4, 0x2E, 0x85, 0x00, 0x83, 0x7D, 0xF8, 0x00, 0x75, 0x09, 0x66,
        0xC7, 0x05, 0xE4, 0x2E, 0x85, 0x00, 0x01, 0x00, 0x8B, 0x45, 0xF4, 0x83, 0x78, 0x54, 0x00,
        0x74, 0x0C, 0x8B, 0x45, 0xFC, 0x8D, 0x55, 0xF8, 0x8B, 0x4D, 0xF4, 0xFF, 0x51, 0x54, 0x89,
        0xEC, 0x5D, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8,
        0xC7, 0x04, 0x85, 0x60, 0xF3, 0x5C, 0x00, 0x01, 0x00, 0x00, 0x00, 0xA1, 0xE4, 0x4C, 0x7C,
        0x00, 0x83, 0xF8, 0x05, 0x77, 0x20, 0xFF, 0x24, 0x85, 0xCC, 0xEA, 0x42, 0x00, 0xC7, 0x45,
        0xFC, 0x02, 0x00, 0x00, 0x00, 0xEB, 0x10, 0xC7, 0x45, 0xFC, 0x04, 0x00, 0x00, 0x00, 0xEB,
        0x07, 0xC7, 0x45, 0xFC, 0x03, 0x00, 0x00, 0x00, 0x83, 0x7D, 0xF8, 0x04, 0x75, 0x1A, 0x6A,
        0x40, 0x8B, 0x55, 0xFC, 0xA1, 0xD4, 0xF0, 0x5C, 0x00, 0x31, 0xC9, 0x31, 0xDB, 0xE8, 0xA3,
        0xF6, 0xFF, 0xFF, 0xA3, 0x74, 0xF2, 0x5C, 0x00, 0xEB, 0x42, 0x83, 0x7D, 0xF8, 0x05, 0x75,
        0x1F, 0x6A, 0x40, 0x8B, 0x55, 0xFC, 0xA1, 0xD4, 0xF0, 0x5C, 0x00, 0x31, 0xC9, 0x31, 0xDB,
        0xE8, 0x83, 0xF6, 0xFF, 0xFF, 0xA3, 0x7C, 0xF2, 0x5C, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x59,
        0x5B, 0xC3, 0x6A, 0x40, 0x8B, 0x55, 0xFC, 0xA1, 0xD4, 0xF0, 0x5C, 0x00, 0x31, 0xC9, 0x31,
        0xDB, 0xE8, 0x64, 0xF6, 0xFF, 0xFF, 0x8B, 0x55, 0xF8, 0x89, 0x04, 0xD5, 0xCC, 0xF2, 0x5C,
        0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x83, 0x7D, 0xF4,
        0x10, 0x74, 0x06, 0x83, 0x7D, 0xF4, 0x13, 0x75, 0x23, 0x31, 0xDB, 0x89, 0x5D, 0xFC, 0xEB,
        0x03, 0xFF, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x3B, 0x05, 0xAC, 0x9D, 0x68, 0x00, 0x0F, 0x8D,
        0x75, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xE8, 0xC7, 0xFF, 0xFF, 0xFF, 0xEB, 0xE4, 0x83,
        0x7D, 0xF4, 0x10, 0x0F, 0x8D, 0x61, 0x00, 0x00, 0x00, 0x83, 0x7D, 0xF4, 0x00, 0x7C, 0x5B,
        0x8B, 0x45, 0xF4, 0x83, 0x3C, 0x85, 0x48, 0x94, 0x68, 0x00, 0x00, 0x74, 0x4E, 0x8B, 0x55,
        0xF4, 0x89, 0xD0, 0xC1, 0xE0, 0x04, 0x01, 0xD0, 0xF6, 0x04, 0xC5, 0x2C, 0x95, 0x68, 0x00,
        0x08, 0x74, 0x3A, 0x8B, 0x45, 0xF4, 0x6A, 0x02, 0x8B, 0x04, 0x85, 0x48, 0x94, 0x68, 0x00,
        0x50, 0x8B, 0x10, 0x31, 0xDB, 0xFF, 0x52, 0x58, 0x89, 0x5D, 0xF8, 0xEB, 0x06, 0x8B, 0x45,
        0xF8, 0xFF, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x1E, 0x7D, 0x15, 0x8B, 0x55, 0xF8, 0x89, 0xD0,
        0xC1, 0xE0, 0x04, 0x01, 0xD0, 0x31, 0xD2, 0x89, 0x14, 0xC5, 0xCC, 0x84, 0x68, 0x00, 0xEB,
        0xDF, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
];

pub const R623HC_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[],
    &[],
    &[],
    &[],
    &[
        (0x2F, 0x00450120),
        (0x3F, 0x00548520),
        (0x55, 0x00545E80),
        (0x68, 0x00546118),
        (0x86, 0x00453310),
        (0x91, 0x005462D0),
    ],
    &[
        (0x19, 0x00546118),
        (0x29, 0x00546118),
        (0x5C, 0x00548010),
        (0x7B, 0x0054D220),
        (0x95, 0x005462D0),
        (0x9D, 0x005462D0),
    ],
    &[
        (0x25, 0x00547DE0),
        (0x31, 0x005552E0),
        (0x4B, 0x00547C8C),
        (0x58, 0x00555300),
        (0x62, 0x004C6E30),
    ],
    &[
        (0x15, 0x0051A360),
        (0x1F, 0x0046D730),
        (0x6C, 0x00511240),
        (0x89, 0x00511210),
        (0x9E, 0x0046CFD0),
    ],
    &[(0x46, 0x0058E854), (0x52, 0x0058E85A)],
    &[(0x1F, 0x00409600), (0x72, 0x00409600), (0xA2, 0x0040BDF0)],
    &[],
    &[(0x43, 0x00546C10)],
    &[(0x58, 0x0042E1F0), (0x78, 0x0042E1F0), (0x97, 0x0042E1F0)],
    &[(0x34, 0x0046EA10)],
];

// ---- sub_418DC0: gate 0x7C4CD4 in {0,2}; 4 lanes at +0x558/+0x568 >0.4; +0x57c/+0x578 >0.5 ----
pub const R623HC_418DC0_GATE_VA: u32 = 0x007C_4CD4;
pub const R623HC_418DC0_GATE_DUMP: [u32; 7] = [0; 7];
pub const R623HC_418DC0_LOOP: u32 = 4;
pub const R623HC_418DC0_OFF_LO: u32 = 0x558;
pub const R623HC_418DC0_OFF_HI: u32 = 0x568;
pub const R623HC_418DC0_OFF_B0: u32 = 0x578;
pub const R623HC_418DC0_OFF_B1: u32 = 0x57C;
pub const R623HC_418DC0_TH_A: u32 = 0x3ECC_CCCD;
pub const R623HC_418DC0_TH_B: u32 = 0x3F00_0000;

// ---- sub_48E670: 39-entry 12-byte key table at 0x5B64B4; copy 0x118 B from +8 ptr ----
pub const R623HC_48E670_TABLE_VA: u32 = 0x005B_64B4;
pub const R623HC_48E670_STRIDE: u32 = 12;
pub const R623HC_48E670_PTR_OFF: u32 = 8;
pub const R623HC_48E670_BLOCK_LEN: u32 = 0x118;
pub const R623HC_48E670_DST_VA: u32 = 0x0068_DB34;
pub const R623HC_48E670_DST_STRIDE: u32 = 0x118;
pub const R623HC_48E670_MATCH_RET: i32 = 280;
pub const R623HC_48E670_END_VA: u32 = 0x005B_6688;
pub const R623HC_48E670_KEYS: [u32; 39] = [
    3, 4, 5, 6, 22, 30, 31, 26, 7, 12, 13, 38, 8, 9, 11, 14, 15, 16, 17, 18, 19, 20, 23, 24, 25,
    27, 28, 39, 29, 32, 33, 34, 35, 36, 40, 10, 41, 2, 42,
];
pub const R623HC_48E670_ENTRY0_PTR: u32 = 0x005B_5010;
pub const R623HC_48E670_ENTRY1_PTR: u32 = 0x005B_506C;
pub const R623HC_48E670_ENTRY0_HEAD: [u32; 4] = [3, 0, 0xC1, 0];
pub const R623HC_48E670_ENTRY1_HEAD: [u32; 4] = [4, 0, 72, 0];
pub const R623HC_48E670_DST_HEAD: [u32; 4] = [4, 0, 72, 0];
pub const R623HC_48E670_ENTRY1_SHA256: &str =
    "cee9f361837f5fe6ad7ffad4c860894745c575041d0bee21b6be4c668a39df4b";
pub const R623HC_48E670_DST_SHA256: &str =
    "2594e7027570d73bde33506258264e27ac7709880abd46b585463f86495c7e9c";

// ---- sub_4B30D0: fixed-point timer ramp; divisor = dword_741A58 + 5 ----
pub const R623HC_4B30D0_DIV_VA: u32 = 0x0074_1A58;
pub const R623HC_4B30D0_DIV_DUMP: [u32; 7] = [0; 7];
pub const R623HC_4B30D0_DIV_ADD: i32 = 5;
pub const R623HC_4B30D0_OFF_F36: u32 = 0x24;
pub const R623HC_4B30D0_OFF_CUR: u32 = 0x5C;
pub const R623HC_4B30D0_OFF_CB: u32 = 0x60;
pub const R623HC_4B30D0_OFF_LIMIT: u32 = 0x66;
pub const R623HC_4B30D0_CALLBACK_ECX: u32 = 0;

// ---- sub_41D9E0: state 0x7C4CE4 in {15,12,16} gates inclusive ranges of [a1+0xF8] ----
pub const R623HC_41D9E0_STATE_VA: u32 = 0x007C_4CE4;
pub const R623HC_41D9E0_STATE_DUMP: [u32; 7] = [0; 7];
pub const R623HC_41D9E0_VALUE_OFF: u32 = 0xF8;
pub const R623HC_41D9E0_RANGES: [(u32, u32, u32); 4] = [
    (15, 1100, 1485),
    (12, 800, 905),
    (12, 219, 338),
    (16, 280, 380),
];

// ---- sub_453430: zero outs; temp path + "%d.tmp"; fopen rb; helper 453310 ----
pub const R623HC_453430_FRAME: u32 = 0x148;
pub const R623HC_453430_BUF_LEN: u32 = 300;
pub const R623HC_453430_BACKSLASH: u8 = 0x5C;
pub const R623HC_453430_FMT_VA: u32 = 0x0059_3548;
pub const R623HC_453430_FMT: &[u8] = b"%d.tmp\0";
pub const R623HC_453430_MODE_VA: u32 = 0x0059_354F;
pub const R623HC_453430_MODE: &[u8] = b"rb\0";

// ---- sub_4A05B0: copy file rb -> wb in 0x200-B chunks; -1 open fail, 1 short write ----
pub const R623HC_4A05B0_RB_VA: u32 = 0x0059_7A89;
pub const R623HC_4A05B0_RB: &[u8] = b"rb\0";
pub const R623HC_4A05B0_WB_VA: u32 = 0x0059_7A8C;
pub const R623HC_4A05B0_WB: &[u8] = b"wb\0";
pub const R623HC_4A05B0_CHUNK: u32 = 0x200;
pub const R623HC_4A05B0_FRAME: u32 = 0x21C;
pub const R623HC_4A05B0_OPEN_FAIL: i32 = -1;
pub const R623HC_4A05B0_SHORT_WRITE: i32 = 1;
pub const R623HC_4A05B0_OK: i32 = 0;

// ---- sub_4C6780: backup 3868 B; size gate 0x40D28; on parse success copy 6308 B + flag ----
pub const R623HC_4C6780_BACKUP_VA: u32 = 0x007C_3C10;
pub const R623HC_4C6780_BACKUP_BYTES: u32 = 3868;
pub const R623HC_4C6780_TEMP_VA: u32 = 0x0078_2ED8;
pub const R623HC_4C6780_TEMP_BYTES: u32 = 0x40D28;
pub const R623HC_4C6780_COPY_DST_VA: u32 = 0x007C_3C04;
pub const R623HC_4C6780_COPY_BYTES: u32 = 6308;
pub const R623HC_4C6780_FLAG_VA: u32 = 0x007C_3C00;
pub const R623HC_4C6780_FLAG_DUMP: [u32; 7] = [0; 7];
pub const R623HC_4C6780_HEAD_DUMP: [u32; 7] = [0x18A4; 7];
pub const R623HC_4C6780_BACKUP_SHA256_A: &str =
    "b9411de987c38383d480743acb0049f3cb3b4d67c4c3a43175489259f2cf57bb";
pub const R623HC_4C6780_BACKUP_SHA256_B: &str =
    "4d9817665bae400c8c5c95dfcd8002705707bda5b621e394f5b3b76db95b58f6";
pub const R623HC_4C6780_TEMP_SHA256: &str =
    "5822cc7f8549ee4a5789983d05ed42a94b82b008d6600df963c41bf404d2c7ba";
pub const R623HC_4C6780_COPY_SHA256_PAIRFINAL: &str =
    "c891841ab6a9cd53d818cf2502348f15738804e4345f53c7edc8f06d0ee9c45d";
pub const R623HC_4C6780_COPY_SHA256_DIALOG: &str =
    "03e153baf2dbc264a63141b6b82cb41a2e80c3c206e86e5026577bf4b5ff1f23";

// ---- sub_511270: |x-829064|<=1, |y-829068|<=1, z==82906C; timer 829060 gates 511210/46CFD0 ----
pub const R623HC_511270_OBJ_VA: u32 = 0x0085_3A90;
pub const R623HC_511270_OBJ_DUMP: [u32; 7] = [0; 7];
pub const R623HC_511270_TOL: i32 = 1;
pub const R623HC_511270_X_VA: u32 = 0x0082_9064;
pub const R623HC_511270_X_DUMP: [u32; 7] = [0x16D, 0x16D, 0x16D, 0x16D, 0x16D, 0, 0x153];
pub const R623HC_511270_Y_VA: u32 = 0x0082_9068;
pub const R623HC_511270_Y_DUMP: [u32; 7] = [0x1CC, 0x1CC, 0x1CC, 0x1CC, 0x1CC, 0, 0x1D0];
pub const R623HC_511270_Z_VA: u32 = 0x0082_906C;
pub const R623HC_511270_Z_DUMP: [u32; 7] = [0; 7];
pub const R623HC_511270_TIMER_VA: u32 = 0x0082_9060;
pub const R623HC_511270_TIMER_DUMP: [u32; 7] = [0; 7];
pub const R623HC_511270_NOW_VA: u32 = 0x009E_6D54;
pub const R623HC_511270_NOW_DUMP: [u32; 7] = [0xFE2, 0xF78, 0xF7A, 0x11AF, 0x11AF, 0x918, 0x1650];
pub const R623HC_511270_FLAG_VA: u32 = 0x008A_DBF4;
pub const R623HC_511270_FLAG_DUMP: [u32; 7] = [1, 1, 1, 1, 1, 0, 0];

// ---- sub_5587B0: critical-section send of pending packet; WSAEWOULDBLOCK/ENOBUFS ignore ----
pub const R623HC_5587B0_PKT_OFF: u32 = 0x14;
pub const R623HC_5587B0_LEN_OFF: u32 = 6;
pub const R623HC_5587B0_BUF_OFF: u32 = 8;
pub const R623HC_5587B0_FD_OFF: u32 = 0x4C;
pub const R623HC_5587B0_CTX_OFF: u32 = 0x3C;
pub const R623HC_5587B0_CB_OFF: u32 = 0x44;
pub const R623HC_5587B0_CS_VA: u32 = 0x005C_3A24;
pub const R623HC_5587B0_CS_LOW16: u32 = 0x0FE0;
pub const R623HC_5587B0_CS_DUMP: [u32; 7] = [
    0x00B4_0FE0,
    0x001F_0FE0,
    0x001F_0FE0,
    0x028F_0FE0,
    0x001F_0FE0,
    0x00A8_0FE0,
    0x001F_0FE0,
];
pub const R623HC_5587B0_ENTER_CS_VA: u32 = 0x0058_F4F0;
pub const R623HC_5587B0_LEAVE_CS_VA: u32 = 0x0058_F5D0;
pub const R623HC_5587B0_SEND_VA: u32 = 0x0058_E854;
pub const R623HC_5587B0_LASTERR_VA: u32 = 0x0058_E85A;
pub const R623HC_5587B0_ENOBUFS: i32 = 10055;
pub const R623HC_5587B0_WOULDBLOCK: i32 = 10035;

// ---- sub_40B750: detach 0x661C48[i]+0x5B0 == a1 via 409600(v,21); then 409600(a1,29) ----
pub const R623HC_40B750_COUNT_VA: u32 = 0x0066_1A7C;
pub const R623HC_40B750_COUNT_DUMP: [u32; 7] = [0; 7];
pub const R623HC_40B750_LIST_VA: u32 = 0x0066_1C48;
pub const R623HC_40B750_LIST_DUMP: [u32; 7] = [0; 7];
pub const R623HC_40B750_LINK_OFF: u32 = 0x5B0;
pub const R623HC_40B750_EVT_DETACH: u32 = 0x15;
pub const R623HC_40B750_EVT_FREE: u32 = 0x1D;
pub const R623HC_40B750_A2_LINK_OFF: u32 = 0x6EC;
pub const R623HC_40B750_A2_FLAGS_OFF: u32 = 0x6C4;
pub const R623HC_40B750_A2_FLAGS_MASK: u32 = 0x10;

// ---- sub_502900: |x|<=1 halves if mode==1 and |x|<1; |x|>1 scales by type factor ----
pub const R623HC_502900_GUARD_OFF: u32 = 0x455;
pub const R623HC_502900_VALUE_OFF: u32 = 0x43C;
pub const R623HC_502900_MODE_OFF: u32 = 0x453;
pub const R623HC_502900_TYPE_OFF: u32 = 0xE0;
pub const R623HC_502900_FACTOR_A_VA: u32 = 0x0059_BDEC;
pub const R623HC_502900_FACTOR_A_BITS: u32 = 0x3F7F_9DB2;
pub const R623HC_502900_FACTOR_B_VA: u32 = 0x0059_BDF0;
pub const R623HC_502900_FACTOR_B_BITS: u32 = 0x3F7F_DF3B;
pub const R623HC_502900_HALF_VA: u32 = 0x0059_BDF4;
pub const R623HC_502900_HALF_BITS: u32 = 0x3F00_0000;

// ---- sub_518A60: guard 0x8535DC; lazy init 0x825F4C; resolve host(0x59EA0F,5,12B) ----
pub const R623HC_518A60_GUARD_VA: u32 = 0x0085_35DC;
pub const R623HC_518A60_GUARD_DUMP: [u32; 7] = [0; 7];
pub const R623HC_518A60_INITED_VA: u32 = 0x0085_28C8;
pub const R623HC_518A60_INITED_DUMP: [u32; 7] = [0; 7];
pub const R623HC_518A60_INIT_FN_VA: u32 = 0x0082_5F4C;
pub const R623HC_518A60_INIT_FN_DUMP: [u32; 7] = [0; 7];
pub const R623HC_518A60_RESOLVER_FN_VA: u32 = 0x0082_5F58;
pub const R623HC_518A60_RESOLVER_FN_DUMP: [u32; 7] = [0; 7];
pub const R623HC_518A60_HOST_VA: u32 = 0x0059_EA0F;
pub const R623HC_518A60_HOST: &[u8] = b"www.earacing.com\0";
pub const R623HC_518A60_HOST_ARG: u32 = 5;
pub const R623HC_518A60_BUF_LEN: usize = 12;
pub const R623HC_518A60_WORD_VA: u32 = 0x0085_2EE4;
pub const R623HC_518A60_WORD_DUMP: [u32; 7] = [0; 7];
pub const R623HC_518A60_CB_OFF: u32 = 0x54;
pub const R623HC_518A60_FAIL: i32 = -1;

// ---- sub_42EAF0: mark 0x5CF360[a1]=1; state 0/5 ->2, 1->4, 4->3; create 42E1F0 ----
pub const R623HC_42EAF0_FLAG_VA: u32 = 0x005C_F360;
pub const R623HC_42EAF0_FLAG_DUMP: [u32; 7] = [0; 7];
pub const R623HC_42EAF0_STATE_VA: u32 = 0x007C_4CE4;
pub const R623HC_42EAF0_STATE_DUMP: [u32; 7] = [0; 7];
pub const R623HC_42EAF0_JUMP_VA: u32 = 0x0042_EACC;
pub const R623HC_42EAF0_JUMP: [u32; 6] = [
    0x0042_EB1B,
    0x0042_EB24,
    0x0042_EB34,
    0x0042_EB34,
    0x0042_EB2D,
    0x0042_EB1B,
];
pub const R623HC_42EAF0_STATE_TYPE: [(u32, u32); 4] = [(0, 2), (5, 2), (1, 4), (4, 3)];
pub const R623HC_42EAF0_ARG_VA: u32 = 0x005C_F0D4;
pub const R623HC_42EAF0_ARG_DUMP: [u32; 7] = [0xFFFF_FFFF; 7];
pub const R623HC_42EAF0_SLOT4_VA: u32 = 0x005C_F274;
pub const R623HC_42EAF0_SLOT5_VA: u32 = 0x005C_F27C;
pub const R623HC_42EAF0_ARRAY_VA: u32 = 0x005C_F2CC;
pub const R623HC_42EAF0_RET_DUMP: [u32; 7] = [
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0,
    0xFFFF_FFFF,
];
pub const R623HC_42EAF0_CREATE_ARG: u32 = 64;

// ---- sub_46EA10: 16/19 recurse over 0x689DAC; object slot 0x689448; flag bit 8; 30 clears ----
pub const R623HC_46EA10_SENTINEL_A: u32 = 16;
pub const R623HC_46EA10_SENTINEL_B: u32 = 19;
pub const R623HC_46EA10_COUNT_VA: u32 = 0x0068_9DAC;
pub const R623HC_46EA10_COUNT_DUMP: [u32; 7] = [1; 7];
pub const R623HC_46EA10_OBJ_TABLE_VA: u32 = 0x0068_9448;
pub const R623HC_46EA10_OBJ0_PTR_DUMP: [u32; 7] = [
    0x0DB9_7664,
    0x181A_2F1C,
    0x1819_29AC,
    0x1819_DC8C,
    0x1818_5D44,
    0x06FE_DBE4,
    0x17FB_5514,
];
pub const R623HC_46EA10_FLAG_TABLE_VA: u32 = 0x0068_952C;
pub const R623HC_46EA10_FLAG0_DUMP: [u32; 7] = [1; 7];
pub const R623HC_46EA10_FLAG_BIT: u32 = 8;
pub const R623HC_46EA10_FLAG_STRIDE: u32 = 136;
pub const R623HC_46EA10_CLEAR_BASE_VA: u32 = 0x0068_84CC;
pub const R623HC_46EA10_CLEAR_COUNT: u32 = 30;
pub const R623HC_46EA10_CLEAR_STRIDE: u32 = 136;
pub const R623HC_46EA10_VTABLE_SLOT: u32 = 0x58;
pub const R623HC_46EA10_VTABLE_ARG: u32 = 2;

mod tests {
    use super::*;

    fn r623hc_fnv64(data: &[u8]) -> u64 {
        let mut h: u64 = 0xCBF2_9CE4_8422_2325;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    fn r623hc_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
        let end = off.checked_add(5)?;
        if code.get(off..end)?.first() != Some(&0xE8) {
            return None;
        }
        let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
        Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
    }

    #[test]
    fn r623hc_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(
            R623HC_DUMPS,
            [
                "pairfinal",
                "gstatecheck",
                "gstatecheck2",
                "inputlive",
                "inputlive2",
                "dialog",
                "pause"
            ]
        );
        assert_eq!(
            R623HC_NAMES,
            [
                "sub_418DC0",
                "sub_48E670",
                "sub_4B30D0",
                "sub_41D9E0",
                "sub_453430",
                "sub_4A05B0",
                "sub_4C6780",
                "sub_511270",
                "sub_5587B0",
                "sub_40B750",
                "sub_502900",
                "sub_518A60",
                "sub_42EAF0",
                "sub_46EA10"
            ]
        );
        assert_eq!(R623HC_EAS.len(), 14);
        assert_eq!(R623HC_SIZES.len(), 14);
        assert_eq!(R623HC_CODE_SHA256.len(), 14);
        assert_eq!(R623HC_CODE_FNV64.len(), 14);
        assert_eq!(R623HC_CODE.len(), 14);
        assert_eq!(R623HC_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R623HC_CODE[i].len(),
                R623HC_SIZES[i] as usize,
                "{}",
                R623HC_NAMES[i]
            );
            assert_eq!(
                r623hc_fnv64(R623HC_CODE[i]),
                R623HC_CODE_FNV64[i],
                "{}",
                R623HC_NAMES[i]
            );
            assert_eq!(R623HC_CODE_SHA256[i].len(), 64);
            for &(off, target) in R623HC_DIRECT_CALLS[i] {
                assert_eq!(
                    r623hc_call_target(R623HC_CODE[i], R623HC_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R623HC_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 32);
        assert_eq!(R623HC_EAS[0], 0x0041_8DC0);
        assert_eq!(R623HC_EAS[13], 0x0046_EA10);
        assert_eq!(
            R623HC_SIZES,
            [170, 170, 170, 171, 171, 171, 171, 171, 171, 172, 172, 172, 173, 173]
        );
        assert_eq!(R623HC_SIZES.iter().map(|&s| s as u32).sum::<u32>(), 2398);
        assert_eq!(R623HC_SIZES.iter().filter(|&&s| s == 170).count(), 3);
        assert_eq!(R623HC_SIZES.iter().filter(|&&s| s == 171).count(), 6);
        assert_eq!(R623HC_SIZES.iter().filter(|&&s| s == 172).count(), 3);
        assert_eq!(R623HC_SIZES.iter().filter(|&&s| s == 173).count(), 2);
        assert_eq!(
            R623HC_CODE_SHA256[0],
            "cffb0be905d31676b237a77bc7cbb7ab30368fb36d49851b27dafbb25bd98fea"
        );
        assert_eq!(R623HC_CODE_FNV64[0], 0x4D07_C0FC_513E_23E0);
        assert_eq!(
            R623HC_CODE_SHA256[13],
            "abb32619aa46dfcd62c654cbbdc7ca7c0fa2b61799fcf349867bc54762c606c3"
        );
        assert_eq!(R623HC_CODE_FNV64[13], 0x06B3_5DBC_1579_5BD6);
        assert_eq!(R623HC_DIRECT_CALLS[4].len(), 6);
        assert_eq!(R623HC_DIRECT_CALLS[5].len(), 6);
        assert_eq!(R623HC_DIRECT_CALLS[13][0], (0x34, 0x0046_EA10));
    }

    #[test]
    fn r623hc_418dc0_gate_and_threshold_sweep() {
        assert_eq!(R623HC_418DC0_GATE_VA, 0x007C_4CD4);
        assert_eq!(R623HC_418DC0_GATE_DUMP, [0u32; 7]);
        assert_eq!(R623HC_418DC0_LOOP, 4);
        assert_eq!(R623HC_418DC0_OFF_LO, 0x558);
        assert_eq!(R623HC_418DC0_OFF_HI, 0x568);
        assert_eq!(R623HC_418DC0_OFF_B0, 0x578);
        assert_eq!(R623HC_418DC0_OFF_B1, 0x57C);
        assert_eq!(R623HC_418DC0_TH_A, 0x3ECC_CCCD);
        assert_eq!(R623HC_418DC0_TH_B, 0x3F00_0000);
        assert_eq!(f32::from_bits(R623HC_418DC0_TH_A), 0.4f32);
        assert_eq!(f32::from_bits(R623HC_418DC0_TH_B), 0.5f32);
        assert_eq!(
            &R623HC_CODE[0][0x43..0x4d],
            &[0x81, 0xB8, 0x68, 0x05, 0x00, 0x00, 0xCD, 0xCC, 0xCC, 0x3E]
        );
        assert_eq!(
            &R623HC_CODE[0][0x77..0x82],
            &[0x81, 0xB8, 0x7C, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x3F, 0x7E]
        );
        assert_eq!(
            &R623HC_CODE[0][0x8d..0x98],
            &[0x81, 0xB8, 0x78, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x3F, 0x7E]
        );
        let run = |gate: u32, lo: [u32; 4], hi: [u32; 4], b0: u32, b1: u32| -> u32 {
            if gate != 0 && gate != 2 {
                return 0;
            }
            let mut v = 0u32;
            for i in 0..4 {
                if hi[i] as i32 > R623HC_418DC0_TH_A as i32 {
                    v = 1;
                }
                if lo[i] as i32 > R623HC_418DC0_TH_A as i32 {
                    v = 1;
                }
            }
            if b1 as i32 > R623HC_418DC0_TH_B as i32 {
                v = 1;
            }
            if b0 as i32 > R623HC_418DC0_TH_B as i32 {
                return 1;
            }
            v
        };
        let z = [0u32; 4];
        assert_eq!(run(0, z, z, 0, 0), 0);
        assert_eq!(run(2, z, z, 0, 0), 0);
        for gate in [1u32, 3, 4, u32::MAX] {
            assert_eq!(
                run(gate, [0x7FFF_FFFF; 4], [0x7FFF_FFFF; 4], u32::MAX, u32::MAX),
                0
            );
        }
        for i in 0..4 {
            let mut lo = z;
            lo[i] = R623HC_418DC0_TH_A;
            assert_eq!(run(0, lo, z, 0, 0), 0, "lo {} exact", i);
            lo[i] += 1;
            assert_eq!(run(0, lo, z, 0, 0), 1, "lo {} above", i);
            let mut hi = z;
            hi[i] = R623HC_418DC0_TH_A;
            assert_eq!(run(0, z, hi, 0, 0), 0, "hi {} exact", i);
            hi[i] += 1;
            assert_eq!(run(0, z, hi, 0, 0), 1, "hi {} above", i);
        }
        assert_eq!(run(0, z, z, 0, R623HC_418DC0_TH_B), 0);
        assert_eq!(run(0, z, z, 0, R623HC_418DC0_TH_B + 1), 1);
        assert_eq!(run(0, z, z, R623HC_418DC0_TH_B, 0), 0);
        assert_eq!(run(0, z, z, R623HC_418DC0_TH_B + 1, 0), 1);
    }

    fn r623hc_48e670_lookup(keys: &[u32], a2: u32) -> (usize, bool) {
        let mut i = 0usize;
        while i < keys.len() && keys[i] != 0 && keys[i] != a2 {
            i += 1;
        }
        let hit = i < keys.len() && keys[i] != 0;
        (i, hit)
    }

    #[test]
    fn r623hc_48e670_key_table_lookup_and_block_copy() {
        assert_eq!(R623HC_48E670_TABLE_VA, 0x005B_64B4);
        assert_eq!(R623HC_48E670_STRIDE, 12);
        assert_eq!(R623HC_48E670_PTR_OFF, 8);
        assert_eq!(R623HC_48E670_BLOCK_LEN, 0x118);
        assert_eq!(R623HC_48E670_DST_VA, 0x0068_DB34);
        assert_eq!(R623HC_48E670_DST_STRIDE, 0x118);
        assert_eq!(R623HC_48E670_MATCH_RET, 280);
        assert_eq!(R623HC_48E670_KEYS.len(), 39);
        assert_eq!(
            R623HC_48E670_END_VA,
            R623HC_48E670_TABLE_VA + R623HC_48E670_STRIDE * 39
        );
        assert_eq!(R623HC_48E670_KEYS[0], 3);
        assert_eq!(R623HC_48E670_KEYS[1], 4);
        assert_eq!(R623HC_48E670_KEYS[37], 2);
        assert_eq!(R623HC_48E670_KEYS[38], 42);
        assert_eq!(R623HC_48E670_ENTRY0_PTR, 0x005B_5010);
        assert_eq!(R623HC_48E670_ENTRY1_PTR, 0x005B_506C);
        assert_eq!(R623HC_48E670_ENTRY0_HEAD, [3, 0, 0xC1, 0]);
        assert_eq!(R623HC_48E670_ENTRY1_HEAD, [4, 0, 72, 0]);
        assert_eq!(R623HC_48E670_DST_HEAD, [4, 0, 72, 0]);
        assert_eq!(
            R623HC_48E670_ENTRY1_SHA256,
            "cee9f361837f5fe6ad7ffad4c860894745c575041d0bee21b6be4c668a39df4b"
        );
        assert_eq!(
            R623HC_48E670_DST_SHA256,
            "2594e7027570d73bde33506258264e27ac7709880abd46b585463f86495c7e9c"
        );
        assert_eq!(
            &R623HC_CODE[1][0x28..0x30],
            &[0x83, 0x3C, 0x85, 0xB4, 0x64, 0x5B, 0x00, 0x00]
        );
        assert_eq!(&R623HC_CODE[1][0x84..0x89], &[0xBF, 0x34, 0xDB, 0x68, 0x00]);
        assert_eq!(&R623HC_CODE[1][0x8c..0x91], &[0xB9, 0x18, 0x01, 0x00, 0x00]);
        assert_eq!(
            &R623HC_CODE[1][0x6c..0x73],
            &[0x8B, 0x34, 0x85, 0xBC, 0x64, 0x5B, 0x00]
        );

        let ret = |i: usize, hit: bool| -> i32 {
            if hit {
                R623HC_48E670_MATCH_RET
            } else {
                3 * i as i32
            }
        };
        for (i, &k) in R623HC_48E670_KEYS.iter().enumerate() {
            let (j, hit) = r623hc_48e670_lookup(&R623HC_48E670_KEYS, k);
            assert!(hit, "key {:#x}", k);
            assert_eq!(j, i, "key {:#x}", k);
            assert_eq!(ret(j, hit), 280);
        }
        assert_eq!(r623hc_48e670_lookup(&R623HC_48E670_KEYS, 0), (39, false));
        assert_eq!(r623hc_48e670_lookup(&R623HC_48E670_KEYS, 99), (39, false));
        assert_eq!(ret(39, false), 117);
        assert_eq!(ret(0, false), 0);
        assert_eq!(r623hc_48e670_lookup(&[7, 9, 0], 9), (1, true));
        assert_eq!(r623hc_48e670_lookup(&[0], 9), (0, false));
        assert_eq!(r623hc_48e670_lookup(&[7, 9], 9), (1, true));
        assert_eq!(r623hc_48e670_lookup(&[7, 9], 10), (2, false));
    }

    #[test]
    fn r623hc_4b30d0_fixed_point_timer_ramp_and_callback() {
        assert_eq!(R623HC_4B30D0_DIV_VA, 0x0074_1A58);
        assert_eq!(R623HC_4B30D0_DIV_DUMP, [0u32; 7]);
        assert_eq!(R623HC_4B30D0_DIV_ADD, 5);
        assert_eq!(R623HC_4B30D0_OFF_F36, 0x24);
        assert_eq!(R623HC_4B30D0_OFF_CUR, 0x5C);
        assert_eq!(R623HC_4B30D0_OFF_CB, 0x60);
        assert_eq!(R623HC_4B30D0_OFF_LIMIT, 0x66);
        assert_eq!(R623HC_4B30D0_CALLBACK_ECX, 0);
        assert_eq!(
            &R623HC_CODE[2][0x2a..0x30],
            &[0x8B, 0x1D, 0x58, 0x1A, 0x74, 0x00]
        );
        assert_eq!(&R623HC_CODE[2][0x3c..0x3e], &[0xF7, 0xFB]);
        assert_eq!(&R623HC_CODE[2][0x41..0x44], &[0x8B, 0x52, 0x5C]);
        assert_eq!(&R623HC_CODE[2][0x61..0x65], &[0x66, 0x89, 0x42, 0x5C]);
        assert_eq!(&R623HC_CODE[2][0x82..0x85], &[0xFF, 0x56, 0x60]);

        let run =
            |cur: u32, f36: i32, a3: i32, limit: i32, cb: Option<i32>| -> (i32, u32, bool, bool) {
                let q = (a3 - (f36 >> 16)) / R623HC_4B30D0_DIV_ADD;
                let v5 = (((cur as i32) >> 16).wrapping_add(q)) as i16 as i32;
                if (limit >> 16) > v5 {
                    let cur2 = (cur & 0xFFFF_0000) | ((v5 as u32) & 0xFFFF);
                    match cb {
                        Some(r) => (r, cur2, true, true),
                        None => (0, cur2, true, false),
                    }
                } else {
                    (0, cur, false, false)
                }
            };
        assert_eq!(run(0, 0, 0, 0x0006_0000, None), (0, 0, true, false));
        assert_eq!(
            run(0x1234_0000, 0, 0, 0x1235_0000, Some(77)),
            (77, 0x1234_1234, true, true)
        );
        assert_eq!(
            run(0x0005_0000, 0, 0, 0x0005_0000, Some(77)),
            (0, 0x0005_0000, false, false)
        );
        assert_eq!(
            run(0x0005_0000, 10 << 16, 45, 0x000D_0000, Some(9)),
            (9, 0x0005_000C, true, true)
        );
        assert_eq!(
            run(0x0005_0000, 10 << 16, 8, 0x0006_0000, None),
            (0, 0x0005_0005, true, false)
        );
        assert_eq!(
            run(0x0005_0000, 10 << 16, 0, 0x0004_0000, None),
            (0, 0x0005_0003, true, false)
        );
        assert_eq!(
            run(0x8000_0000, 0, 0, 0, None),
            (0, 0x8000_8000, true, false)
        );
    }

    #[test]
    fn r623hc_41d9e0_state_gated_inclusive_ranges() {
        assert_eq!(R623HC_41D9E0_STATE_VA, 0x007C_4CE4);
        assert_eq!(R623HC_41D9E0_STATE_DUMP, [0u32; 7]);
        assert_eq!(R623HC_41D9E0_VALUE_OFF, 0xF8);
        assert_eq!(
            R623HC_41D9E0_RANGES,
            [
                (15, 1100, 1485),
                (12, 800, 905),
                (12, 219, 338),
                (16, 280, 380)
            ]
        );
        assert_eq!(
            &R623HC_CODE[3][0x9..0x10],
            &[0x83, 0x3D, 0xE4, 0x4C, 0x7C, 0x00, 0x0F]
        );
        assert_eq!(
            &R623HC_CODE[3][0x15..0x1f],
            &[0x81, 0xB8, 0xF8, 0x00, 0x00, 0x00, 0x4C, 0x04, 0x00, 0x00]
        );
        assert_eq!(
            &R623HC_CODE[3][0x24..0x2e],
            &[0x81, 0xB8, 0xF8, 0x00, 0x00, 0x00, 0xCD, 0x05, 0x00, 0x00]
        );
        assert_eq!(
            &R623HC_CODE[3][0x39..0x40],
            &[0x83, 0x3D, 0xE4, 0x4C, 0x7C, 0x00, 0x0C]
        );
        assert_eq!(
            &R623HC_CODE[3][0x7e..0x85],
            &[0x83, 0x3D, 0xE4, 0x4C, 0x7C, 0x00, 0x10]
        );
        let hit = |state: u32, v: i32| -> bool {
            if state == 15 {
                (1100..=1485).contains(&v)
            } else if state == 12 {
                (800..=905).contains(&v) || (219..=338).contains(&v)
            } else if state == 16 {
                (280..=380).contains(&v)
            } else {
                false
            }
        };
        for &(state, lo, hi) in R623HC_41D9E0_RANGES.iter() {
            let (lo, hi) = (lo as i32, hi as i32);
            assert!(hit(state, lo), "{} {}", state, lo);
            assert!(hit(state, hi), "{} {}", state, hi);
            assert!(!hit(state, lo - 1), "{} {}", state, lo - 1);
            assert!(!hit(state, hi + 1), "{} {}", state, hi + 1);
        }
        for state in 0..=20u32 {
            for v in [
                0i32, 218, 219, 279, 280, 338, 339, 380, 381, 799, 800, 905, 906, 1099, 1100, 1485,
                1486,
            ] {
                if !matches!(state, 12 | 15 | 16) {
                    assert!(!hit(state, v), "{} {}", state, v);
                }
            }
        }
        assert!(!hit(0, 1100));
        assert!(!hit(0, 800));
        assert!(!hit(0, 280));
        assert!(!hit(0, 219));
        assert!(hit(15, 1100) && hit(15, 1485) && !hit(15, 1099) && !hit(15, 1486));
        assert!(hit(12, 219) && hit(12, 338) && hit(12, 800) && hit(12, 905));
        assert!(!hit(12, 218) && !hit(12, 339) && !hit(12, 799) && !hit(12, 906));
        assert!(hit(16, 280) && hit(16, 380) && !hit(16, 279) && !hit(16, 381));
        assert!(!hit(16, 1100));
    }

    #[test]
    fn r623hc_453430_temp_path_probe_and_parser_result() {
        assert_eq!(R623HC_453430_FRAME, 0x148);
        assert_eq!(R623HC_453430_BUF_LEN, 300);
        assert_eq!(R623HC_453430_BACKSLASH, 0x5C);
        assert_eq!(R623HC_453430_FMT_VA, 0x0059_3548);
        assert_eq!(R623HC_453430_FMT, &b"%d.tmp\0"[..]);
        assert_eq!(R623HC_453430_MODE_VA, 0x0059_354F);
        assert_eq!(R623HC_453430_MODE, &b"rb\0"[..]);
        assert_eq!(
            R623HC_453430_FMT_VA + R623HC_453430_FMT.len() as u32,
            R623HC_453430_MODE_VA
        );
        assert_eq!(&R623HC_CODE[4][0x34..0x39], &[0xBA, 0x5C, 0x00, 0x00, 0x00]);
        assert_eq!(&R623HC_CODE[4][0x4c..0x51], &[0x68, 0x48, 0x35, 0x59, 0x00]);
        assert_eq!(&R623HC_CODE[4][0x5d..0x62], &[0xBA, 0x4F, 0x35, 0x59, 0x00]);
        assert_eq!(&R623HC_CODE[4][0x55..0x5a], &[0xE8, 0xF6, 0x29, 0x0F, 0x00]);
        assert_eq!(&R623HC_CODE[4][0x86..0x8b], &[0xE8, 0x55, 0xFE, 0xFF, 0xFF]);
        assert_eq!(&R623HC_CODE[4][0x91..0x96], &[0xE8, 0x0A, 0x2E, 0x0F, 0x00]);

        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        struct Out {
            a2: u32,
            a4: u32,
        }
        let run = |id: i32,
                   base: &str,
                   open_ok: bool,
                   parse_ok: bool,
                   parse_out: (u32, u32)|
         -> (bool, Out, String, Vec<&'static str>) {
            let mut out = Out { a2: 0, a4: 0 };
            let mut log = vec!["zero_out"];
            let cut = base.rfind('\\').expect("base path has a separator") + 1;
            let path = format!("{}{}.tmp", &base[..cut], id);
            log.push("450120");
            log.push("strrchr");
            log.push("sprintf");
            log.push("fopen");
            if !open_ok {
                log.push("return_false");
                return (false, out, path, log);
            }
            log.push("453310");
            if parse_ok {
                out.a2 = parse_out.0;
                out.a4 = parse_out.1;
            }
            log.push("fclose");
            if parse_ok {
                log.push("return_true");
                (true, out, path, log)
            } else {
                log.push("return_false");
                (false, out, path, log)
            }
        };
        let (ok, out, path, log) = run(3, "C:\\Temp\\foo", true, true, (0x11, 0x22));
        assert!(ok);
        assert_eq!(out, Out { a2: 0x11, a4: 0x22 });
        assert_eq!(path, "C:\\Temp\\3.tmp");
        assert_eq!(
            log,
            vec![
                "zero_out",
                "450120",
                "strrchr",
                "sprintf",
                "fopen",
                "453310",
                "fclose",
                "return_true"
            ]
        );
        let (ok, out, path, log) = run(7, "C:\\Temp\\foo", false, true, (1, 2));
        assert!(!ok);
        assert_eq!(out, Out { a2: 0, a4: 0 });
        assert_eq!(path, "C:\\Temp\\7.tmp");
        assert_eq!(
            log,
            vec![
                "zero_out",
                "450120",
                "strrchr",
                "sprintf",
                "fopen",
                "return_false"
            ]
        );
        let (ok, out, path, log) = run(9, "C:\\Temp\\foo", true, false, (1, 2));
        assert!(!ok);
        assert_eq!(out, Out { a2: 0, a4: 0 });
        assert_eq!(path, "C:\\Temp\\9.tmp");
        assert_eq!(
            log,
            vec![
                "zero_out",
                "450120",
                "strrchr",
                "sprintf",
                "fopen",
                "453310",
                "fclose",
                "return_false"
            ]
        );
        let (ok, _, path, _) = run(-12, "C:\\a\\b\\c.dll", true, false, (0, 0));
        assert!(!ok);
        assert_eq!(path, "C:\\a\\b\\-12.tmp");
    }

    #[test]
    fn r623hc_4a05b0_file_copy_512_byte_chunks() {
        assert_eq!(R623HC_4A05B0_RB_VA, 0x0059_7A89);
        assert_eq!(R623HC_4A05B0_RB, &b"rb\0"[..]);
        assert_eq!(R623HC_4A05B0_WB_VA, 0x0059_7A8C);
        assert_eq!(R623HC_4A05B0_WB, &b"wb\0"[..]);
        assert_eq!(R623HC_4A05B0_CHUNK, 0x200);
        assert_eq!(R623HC_4A05B0_FRAME, 0x21C);
        assert_eq!(R623HC_4A05B0_OPEN_FAIL, -1);
        assert_eq!(R623HC_4A05B0_SHORT_WRITE, 1);
        assert_eq!(R623HC_4A05B0_OK, 0);
        assert_eq!(R623HC_4A05B0_RB_VA + 3, R623HC_4A05B0_WB_VA);
        assert_eq!(&R623HC_CODE[5][0x14..0x19], &[0xBA, 0x89, 0x7A, 0x59, 0x00]);
        assert_eq!(&R623HC_CODE[5][0x24..0x29], &[0xBA, 0x8C, 0x7A, 0x59, 0x00]);
        assert_eq!(&R623HC_CODE[5][0x3d..0x42], &[0xB8, 0xFF, 0xFF, 0xFF, 0xFF]);
        assert_eq!(&R623HC_CODE[5][0x4c..0x51], &[0xBB, 0x00, 0x02, 0x00, 0x00]);
        assert_eq!(&R623HC_CODE[5][0x5c..0x61], &[0xE8, 0xFF, 0x79, 0x0A, 0x00]);
        assert_eq!(&R623HC_CODE[5][0x7b..0x80], &[0xE8, 0xF0, 0xCB, 0x0A, 0x00]);

        let copy = |src: &[u8],
                    dst_cap: usize,
                    open_ok: bool,
                    write_cap: usize|
         -> (i32, Vec<u8>, usize) {
            if !open_ok {
                return (-1, Vec::new(), 0);
            }
            let mut dst = Vec::new();
            let mut reads = 0usize;
            let mut pos = 0usize;
            loop {
                let end = (pos + 512).min(src.len());
                let n = end - pos;
                if n == 0 {
                    break;
                }
                reads += 1;
                let w = n.min(write_cap).min(dst_cap - dst.len());
                dst.extend_from_slice(&src[pos..pos + w]);
                if w != n {
                    return (1, dst, reads);
                }
                pos = end;
            }
            (0, dst, reads)
        };
        let data: Vec<u8> = (0..1200u32).map(|i| (i % 251) as u8).collect();
        assert_eq!(copy(&data, 1200, false, 512), (-1, Vec::new(), 0));
        assert_eq!(copy(&data[..0], 0, true, 512), (0, Vec::new(), 0));
        let (r, d, reads) = copy(&data, 1200, true, usize::MAX);
        assert_eq!(r, 0);
        assert_eq!(d, data);
        assert_eq!(reads, 3);
        for &n in &[0usize, 1, 511, 512, 513, 1024, 1200] {
            let (r, d, reads) = copy(&data[..n], n, true, usize::MAX);
            assert_eq!(r, 0, "{}", n);
            assert_eq!(d, &data[..n], "{}", n);
            assert_eq!(reads, (n + 511) / 512, "{}", n);
        }
        let (r, d, reads) = copy(&data[..512], 512, true, 511);
        assert_eq!(r, 1);
        assert_eq!(d.len(), 511);
        assert_eq!(reads, 1);
        let (r, d, reads) = copy(&data[..600], 600, true, 512);
        assert_eq!(r, 0);
        assert_eq!(d, &data[..600]);
        assert_eq!(reads, 2);
    }

    #[test]
    fn r623hc_4c6780_backup_size_gate_copy_and_flag() {
        assert_eq!(R623HC_4C6780_BACKUP_VA, 0x007C_3C10);
        assert_eq!(R623HC_4C6780_BACKUP_BYTES, 3868);
        assert_eq!(R623HC_4C6780_TEMP_VA, 0x0078_2ED8);
        assert_eq!(R623HC_4C6780_TEMP_BYTES, 0x40D28);
        assert_eq!(R623HC_4C6780_COPY_DST_VA, 0x007C_3C04);
        assert_eq!(R623HC_4C6780_COPY_BYTES, 6308);
        assert_eq!(R623HC_4C6780_FLAG_VA, 0x007C_3C00);
        assert_eq!(R623HC_4C6780_FLAG_DUMP, [0u32; 7]);
        assert_eq!(R623HC_4C6780_HEAD_DUMP, [0x18A4u32; 7]);
        assert_eq!(
            R623HC_4C6780_BACKUP_SHA256_A,
            "b9411de987c38383d480743acb0049f3cb3b4d67c4c3a43175489259f2cf57bb"
        );
        assert_eq!(
            R623HC_4C6780_BACKUP_SHA256_B,
            "4d9817665bae400c8c5c95dfcd8002705707bda5b621e394f5b3b76db95b58f6"
        );
        assert_eq!(
            R623HC_4C6780_TEMP_SHA256,
            "5822cc7f8549ee4a5789983d05ed42a94b82b008d6600df963c41bf404d2c7ba"
        );
        assert_eq!(
            R623HC_4C6780_COPY_SHA256_PAIRFINAL,
            "c891841ab6a9cd53d818cf2502348f15738804e4345f53c7edc8f06d0ee9c45d"
        );
        assert_eq!(
            R623HC_4C6780_COPY_SHA256_DIALOG,
            "03e153baf2dbc264a63141b6b82cb41a2e80c3c206e86e5026577bf4b5ff1f23"
        );
        assert_eq!(&R623HC_CODE[6][0x10..0x15], &[0xB9, 0xC7, 0x03, 0x00, 0x00]);
        assert_eq!(
            &R623HC_CODE[6][0x1b..0x21],
            &[0xBE, 0x10, 0x3C, 0x7C, 0x00, 0xF3]
        );
        assert_eq!(&R623HC_CODE[6][0x36..0x3b], &[0x3D, 0x28, 0x0D, 0x04, 0x00]);
        assert_eq!(&R623HC_CODE[6][0x41..0x46], &[0xBA, 0x28, 0x0D, 0x04, 0x00]);
        assert_eq!(&R623HC_CODE[6][0x46..0x4b], &[0xB8, 0xD8, 0x2E, 0x78, 0x00]);
        assert_eq!(&R623HC_CODE[6][0x73..0x78], &[0xB9, 0x29, 0x06, 0x00, 0x00]);
        assert_eq!(&R623HC_CODE[6][0x78..0x7d], &[0xBF, 0x04, 0x3C, 0x7C, 0x00]);
        assert_eq!(
            &R623HC_CODE[6][0x9b..0xa1],
            &[0x89, 0x15, 0x00, 0x3C, 0x7C, 0x00]
        );

        let run = |backup: &mut Vec<u8>,
                   dest: &mut Vec<u8>,
                   temp: &mut Vec<u8>,
                   flag: &mut u32,
                   comp_ok: bool,
                   size: u32,
                   parse_ok: bool|
         -> u32 {
            let snapshot = backup.clone();
            if !comp_ok {
                return 0;
            }
            if size > R623HC_4C6780_TEMP_BYTES {
                return 0;
            }
            temp.clear();
            temp.resize(R623HC_4C6780_TEMP_BYTES as usize, 0);
            temp[..4].copy_from_slice(&[1, 2, 3, 4]);
            backup[0] = 0xEE;
            if !parse_ok {
                return 0;
            }
            dest.copy_from_slice(&temp[..R623HC_4C6780_COPY_BYTES as usize]);
            *backup = snapshot;
            *flag = 1;
            1
        };
        let backup: Vec<u8> = (0..3868).map(|i| (i % 251) as u8).collect();
        let mut b = backup.clone();
        let mut d = vec![0xAAu8; 6308];
        let mut t = vec![0x55u8; 265512];
        let mut flag = 0u32;
        assert_eq!(
            run(
                &mut b,
                &mut d,
                &mut t,
                &mut flag,
                true,
                R623HC_4C6780_TEMP_BYTES,
                true
            ),
            1
        );
        assert_eq!(b, backup);
        assert_eq!(flag, 1);
        assert_eq!(&d[..4], &[1, 2, 3, 4]);
        assert!(d[4..].iter().all(|&x| x == 0));
        assert_eq!(d, t[..6308].to_vec());
        assert_eq!(t.len(), 0x40D28);

        let mut b = backup.clone();
        let mut d = vec![0xAAu8; 6308];
        let mut t = vec![0x55u8; 265512];
        let mut flag = 0u32;
        assert_eq!(
            run(&mut b, &mut d, &mut t, &mut flag, false, 0x40D28, true),
            0
        );
        assert_eq!(flag, 0);
        assert_eq!(d, vec![0xAAu8; 6308]);
        assert_eq!(t, vec![0x55u8; 265512]);
        assert_eq!(b, backup);

        let mut b = backup.clone();
        let mut d = vec![0xAAu8; 6308];
        let mut t = vec![0x55u8; 265512];
        let mut flag = 0u32;
        assert_eq!(
            run(
                &mut b,
                &mut d,
                &mut t,
                &mut flag,
                true,
                R623HC_4C6780_TEMP_BYTES + 1,
                true
            ),
            0
        );
        assert_eq!(flag, 0);
        assert_eq!(d, vec![0xAAu8; 6308]);
        assert_eq!(t, vec![0x55u8; 265512]);
        assert_eq!(b, backup);

        let mut b = backup.clone();
        let mut d = vec![0xAAu8; 6308];
        let mut t = vec![0x55u8; 265512];
        let mut flag = 0u32;
        assert_eq!(
            run(&mut b, &mut d, &mut t, &mut flag, true, 0x40D28, false),
            0
        );
        assert_eq!(flag, 0);
        assert_eq!(d, vec![0xAAu8; 6308]);
        assert_eq!(t.len(), 0x40D28);
        assert_eq!(&t[..4], &[1, 2, 3, 4]);
        assert!(t[4..].iter().all(|&x| x == 0));
    }

    #[test]
    fn r623hc_511270_delta_gate_timer_and_clear_flag() {
        assert_eq!(R623HC_511270_OBJ_VA, 0x0085_3A90);
        assert_eq!(R623HC_511270_OBJ_DUMP, [0u32; 7]);
        assert_eq!(R623HC_511270_TOL, 1);
        assert_eq!(R623HC_511270_X_VA, 0x0082_9064);
        assert_eq!(
            R623HC_511270_X_DUMP,
            [0x16D, 0x16D, 0x16D, 0x16D, 0x16D, 0, 0x153]
        );
        assert_eq!(R623HC_511270_Y_VA, 0x0082_9068);
        assert_eq!(
            R623HC_511270_Y_DUMP,
            [0x1CC, 0x1CC, 0x1CC, 0x1CC, 0x1CC, 0, 0x1D0]
        );
        assert_eq!(R623HC_511270_Z_VA, 0x0082_906C);
        assert_eq!(R623HC_511270_Z_DUMP, [0u32; 7]);
        assert_eq!(R623HC_511270_TIMER_VA, 0x0082_9060);
        assert_eq!(R623HC_511270_TIMER_DUMP, [0u32; 7]);
        assert_eq!(R623HC_511270_NOW_VA, 0x009E_6D54);
        assert_eq!(
            R623HC_511270_NOW_DUMP,
            [0xFE2, 0xF78, 0xF7A, 0x11AF, 0x11AF, 0x918, 0x1650]
        );
        assert_eq!(R623HC_511270_FLAG_VA, 0x008A_DBF4);
        assert_eq!(R623HC_511270_FLAG_DUMP, [1, 1, 1, 1, 1, 0, 0]);
        assert_eq!(&R623HC_CODE[7][0xa..0xf], &[0xB8, 0x90, 0x3A, 0x85, 0x00]);
        assert_eq!(
            &R623HC_CODE[7][0x27..0x2d],
            &[0x8B, 0x0D, 0x64, 0x90, 0x82, 0x00]
        );
        assert_eq!(
            &R623HC_CODE[7][0x40..0x46],
            &[0x8B, 0x35, 0x68, 0x90, 0x82, 0x00]
        );
        assert_eq!(&R623HC_CODE[7][0x62..0x67], &[0xA1, 0x6C, 0x90, 0x82, 0x00]);
        assert_eq!(&R623HC_CODE[7][0x7c..0x81], &[0xA1, 0x54, 0x6D, 0x9E, 0x00]);
        assert_eq!(
            &R623HC_CODE[7][0x8e..0x95],
            &[0x83, 0x3D, 0x60, 0x90, 0x82, 0x00, 0x00]
        );
        assert_eq!(&R623HC_CODE[7][0x99..0x9e], &[0xA3, 0xF4, 0xDB, 0x8A, 0x00]);
        assert_eq!(&R623HC_CODE[7][0x9e..0xa3], &[0xE8, 0xBD, 0xBC, 0xF5, 0xFF]);

        let run = |x: i32,
                   y: i32,
                   z: i32,
                   gx: i32,
                   gy: i32,
                   gz: i32,
                   timer: i32,
                   now: i32|
         -> (Vec<&'static str>, bool) {
            let mut calls = vec!["51a360", "46d730"];
            let dx = (x as i64 - gx as i64).abs();
            let dy = (y as i64 - gy as i64).abs();
            let inside = dx <= 1 && dy <= 1 && gz == z;
            if !inside {
                calls.push("511240");
            } else if timer != 0 && now >= timer {
                calls.push("511210");
            }
            let mut cleared = false;
            if timer != 0 {
                calls.push("46cfd0");
                cleared = true;
            }
            (calls, cleared)
        };
        for i in 0..7 {
            let gx = R623HC_511270_X_DUMP[i] as i32;
            let gy = R623HC_511270_Y_DUMP[i] as i32;
            let gz = R623HC_511270_Z_DUMP[i] as i32;
            let timer = R623HC_511270_TIMER_DUMP[i] as i32;
            assert_eq!(
                run(gx, gy, gz, gx, gy, gz, timer, 0),
                (vec!["51a360", "46d730"], false)
            );
            assert_eq!(
                run(gx + 1, gy - 1, gz, gx, gy, gz, timer, 0).0,
                vec!["51a360", "46d730"]
            );
            assert_eq!(
                run(gx - 1, gy + 1, gz, gx, gy, gz, timer, 0).0,
                vec!["51a360", "46d730"]
            );
            assert_eq!(
                run(gx + 2, gy, gz, gx, gy, gz, timer, 0).0,
                vec!["51a360", "46d730", "511240"]
            );
            assert_eq!(
                run(gx, gy, gz + 1, gx, gy, gz, timer, 0).0,
                vec!["51a360", "46d730", "511240"]
            );
            assert!(R623HC_511270_NOW_DUMP[i] > 0);
        }
        assert_eq!(
            run(5, 5, 5, 5, 5, 5, 100, 99),
            (vec!["51a360", "46d730", "46cfd0"], true)
        );
        assert_eq!(
            run(5, 5, 5, 5, 5, 5, 100, 100),
            (vec!["51a360", "46d730", "511210", "46cfd0"], true)
        );
        assert_eq!(
            run(5, 5, 5, 5, 5, 5, 100, 101),
            (vec!["51a360", "46d730", "511210", "46cfd0"], true)
        );
        assert_eq!(
            run(7, 5, 5, 5, 5, 5, 100, 100),
            (vec!["51a360", "46d730", "511240", "46cfd0"], true)
        );
        assert_eq!(
            run(7, 5, 5, 5, 5, 5, 0, 100),
            (vec!["51a360", "46d730", "511240"], false)
        );
    }

    #[test]
    fn r623hc_5587b0_send_pending_packet_and_error_classes() {
        assert_eq!(R623HC_5587B0_PKT_OFF, 0x14);
        assert_eq!(R623HC_5587B0_LEN_OFF, 6);
        assert_eq!(R623HC_5587B0_BUF_OFF, 8);
        assert_eq!(R623HC_5587B0_FD_OFF, 0x4C);
        assert_eq!(R623HC_5587B0_CTX_OFF, 0x3C);
        assert_eq!(R623HC_5587B0_CB_OFF, 0x44);
        assert_eq!(R623HC_5587B0_CS_VA, 0x005C_3A24);
        assert_eq!(R623HC_5587B0_CS_LOW16, 0x0FE0);
        assert_eq!(
            R623HC_5587B0_CS_DUMP,
            [
                0x00B4_0FE0,
                0x001F_0FE0,
                0x001F_0FE0,
                0x028F_0FE0,
                0x001F_0FE0,
                0x00A8_0FE0,
                0x001F_0FE0
            ]
        );
        assert!(R623HC_5587B0_CS_DUMP
            .iter()
            .all(|&p| p != 0 && (p & 0xFFFF) == R623HC_5587B0_CS_LOW16));
        assert_eq!(R623HC_5587B0_ENTER_CS_VA, 0x0058_F4F0);
        assert_eq!(R623HC_5587B0_LEAVE_CS_VA, 0x0058_F5D0);
        assert_eq!(R623HC_5587B0_SEND_VA, 0x0058_E854);
        assert_eq!(R623HC_5587B0_LASTERR_VA, 0x0058_E85A);
        assert_eq!(R623HC_5587B0_WOULDBLOCK, 0x2733);
        assert_eq!(R623HC_5587B0_ENOBUFS, 0x2747);
        assert_eq!(R623HC_5587B0_WOULDBLOCK, 10035);
        assert_eq!(R623HC_5587B0_ENOBUFS, 10055);
        assert_eq!(
            &R623HC_CODE[8][0x29..0x2f],
            &[0x8B, 0x0D, 0x24, 0x3A, 0x5C, 0x00]
        );
        assert_eq!(
            &R623HC_CODE[8][0x30..0x36],
            &[0xFF, 0x15, 0xF0, 0xF4, 0x58, 0x00]
        );
        assert_eq!(&R623HC_CODE[8][0x46..0x4b], &[0xE8, 0x59, 0x60, 0x03, 0x00]);
        assert_eq!(&R623HC_CODE[8][0x52..0x57], &[0xE8, 0x53, 0x60, 0x03, 0x00]);
        assert_eq!(&R623HC_CODE[8][0x57..0x5c], &[0x3D, 0x47, 0x27, 0x00, 0x00]);
        assert_eq!(&R623HC_CODE[8][0x5e..0x63], &[0x3D, 0x33, 0x27, 0x00, 0x00]);
        assert_eq!(
            &R623HC_CODE[8][0x70..0x76],
            &[0x8B, 0x0D, 0x24, 0x3A, 0x5C, 0x00]
        );
        assert_eq!(
            &R623HC_CODE[8][0x77..0x7d],
            &[0xFF, 0x15, 0xD0, 0xF5, 0x58, 0x00]
        );
        assert_eq!(&R623HC_CODE[8][0x9d..0xa0], &[0x8B, 0x40, 0x3C]);
        assert_eq!(&R623HC_CODE[8][0xa0..0xa3], &[0xFF, 0x51, 0x44]);

        let run = |pending: u16,
                   off: usize,
                   send: i64,
                   err: i32,
                   has_cb: bool|
         -> (u8, u16, usize, bool) {
            if pending == 0 {
                return (0, pending, off, has_cb);
            }
            let mut ret = 0u8;
            let mut pending = pending;
            let mut off = off;
            if send == -1 {
                if err != R623HC_5587B0_ENOBUFS && err != R623HC_5587B0_WOULDBLOCK {
                    ret = 1;
                    pending = 0;
                }
            } else if send > 0 {
                pending -= send as u16;
                off += send as usize;
            }
            (ret, pending, off, false)
        };
        assert_eq!(run(100, 10, -1, 10035, false), (0, 100, 10, false));
        assert_eq!(run(100, 10, -1, 10055, false), (0, 100, 10, false));
        assert_eq!(run(100, 10, -1, 10054, false), (1, 0, 10, false));
        assert_eq!(run(100, 10, 40, 0, false), (0, 60, 50, false));
        assert_eq!(run(100, 10, 100, 0, false), (0, 0, 110, false));
        assert_eq!(run(100, 10, 0, 0, false), (0, 100, 10, false));
        assert_eq!(run(0, 10, -1, 10054, true), (0, 0, 10, true));
        assert_eq!(run(0, 10, 5, 0, false), (0, 0, 10, false));
    }

    #[test]
    fn r623hc_40b750_detach_back_links_then_free_event() {
        assert_eq!(R623HC_40B750_COUNT_VA, 0x0066_1A7C);
        assert_eq!(R623HC_40B750_COUNT_DUMP, [0u32; 7]);
        assert_eq!(R623HC_40B750_LIST_VA, 0x0066_1C48);
        assert_eq!(R623HC_40B750_LIST_DUMP, [0u32; 7]);
        assert_eq!(R623HC_40B750_LINK_OFF, 0x5B0);
        assert_eq!(R623HC_40B750_EVT_DETACH, 0x15);
        assert_eq!(R623HC_40B750_EVT_FREE, 0x1D);
        assert_eq!(R623HC_40B750_A2_LINK_OFF, 0x6EC);
        assert_eq!(R623HC_40B750_A2_FLAGS_OFF, 0x6C4);
        assert_eq!(R623HC_40B750_A2_FLAGS_MASK, 0x10);
        assert_eq!(&R623HC_CODE[9][0x1a..0x1f], &[0xBA, 0x15, 0x00, 0x00, 0x00]);
        assert_eq!(&R623HC_CODE[9][0x1f..0x24], &[0xE8, 0x8C, 0xDE, 0xFF, 0xFF]);
        assert_eq!(
            &R623HC_CODE[9][0x27..0x31],
            &[0xC7, 0x80, 0xB0, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]
        );
        assert_eq!(&R623HC_CODE[9][0x6d..0x72], &[0xBA, 0x1D, 0x00, 0x00, 0x00]);
        assert_eq!(&R623HC_CODE[9][0x72..0x77], &[0xE8, 0x39, 0xDE, 0xFF, 0xFF]);
        assert_eq!(
            &R623HC_CODE[9][0x7a..0x81],
            &[0x83, 0xB8, 0xEC, 0x06, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R623HC_CODE[9][0x86..0x8e],
            &[0xF6, 0x80, 0xC4, 0x06, 0x00, 0x00, 0x10, 0x75]
        );
        assert_eq!(
            &R623HC_CODE[9][0x92..0x9c],
            &[0xC7, 0x80, 0xEC, 0x06, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]
        );
        assert_eq!(&R623HC_CODE[9][0xa2..0xa7], &[0xE8, 0xF9, 0x05, 0x00, 0x00]);

        let run = |nodes: &mut Vec<(u32, u32)>,
                   count: usize,
                   a1: u32,
                   link: &mut u32,
                   flags: u32|
         -> Vec<(u32, u32)> {
            let mut log = Vec::new();
            for i in 0..count {
                let (id, l) = nodes[i];
                if id != a1 && l == a1 {
                    log.push((id, R623HC_40B750_EVT_DETACH));
                    nodes[i].1 = 0;
                }
            }
            log.push((a1, R623HC_40B750_EVT_FREE));
            if *link != 0 && (flags & R623HC_40B750_A2_FLAGS_MASK) == 0 {
                *link = 0;
            }
            log
        };
        let mut nodes = Vec::new();
        let mut link = 0x1234u32;
        let log = run(&mut nodes, 0, 0x1000, &mut link, 0);
        assert_eq!(log, vec![(0x1000, 29)]);
        assert_eq!(link, 0);
        let mut link = 0x1234u32;
        let log = run(&mut nodes, 0, 0x1000, &mut link, 0x10);
        assert_eq!(log, vec![(0x1000, 29)]);
        assert_eq!(link, 0x1234);
        let mut link = 0u32;
        let log = run(&mut nodes, 0, 0x1000, &mut link, 0);
        assert_eq!(log, vec![(0x1000, 29)]);
        assert_eq!(link, 0);

        let mut nodes = vec![
            (10, 0),
            (11, 0x1000),
            (0x1000, 0x1000),
            (12, 0x1000),
            (13, 99),
        ];
        let count = nodes.len();
        let mut link = 7u32;
        let log = run(&mut nodes, count, 0x1000, &mut link, 0);
        assert_eq!(log, vec![(11, 21), (12, 21), (0x1000, 29)]);
        assert_eq!(nodes[1].1, 0);
        assert_eq!(nodes[2].1, 0x1000);
        assert_eq!(nodes[3].1, 0);
        assert_eq!(nodes[0].1, 0);
        assert_eq!(nodes[4].1, 99);
        assert_eq!(link, 0);
    }

    #[test]
    fn r623hc_502900_abs_threshold_and_mode_factors() {
        assert_eq!(R623HC_502900_GUARD_OFF, 0x455);
        assert_eq!(R623HC_502900_VALUE_OFF, 0x43C);
        assert_eq!(R623HC_502900_MODE_OFF, 0x453);
        assert_eq!(R623HC_502900_TYPE_OFF, 0xE0);
        assert_eq!(R623HC_502900_FACTOR_A_VA, 0x0059_BDEC);
        assert_eq!(R623HC_502900_FACTOR_A_BITS, 0x3F7F_9DB2);
        assert_eq!(R623HC_502900_FACTOR_B_VA, 0x0059_BDF0);
        assert_eq!(R623HC_502900_FACTOR_B_BITS, 0x3F7F_DF3B);
        assert_eq!(R623HC_502900_HALF_VA, 0x0059_BDF4);
        assert_eq!(R623HC_502900_HALF_BITS, 0x3F00_0000);
        let fa = f32::from_bits(R623HC_502900_FACTOR_A_BITS);
        let fb = f32::from_bits(R623HC_502900_FACTOR_B_BITS);
        let half = f32::from_bits(R623HC_502900_HALF_BITS);
        assert!((fa - 0.9985f32).abs() < 1e-7);
        assert!((fb - 0.9995f32).abs() < 1e-7);
        assert_eq!(half, 0.5f32);
        assert_eq!(
            &R623HC_CODE[10][0xc..0x13],
            &[0x80, 0xB8, 0x55, 0x04, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R623HC_CODE[10][0x1c..0x22],
            &[0xD9, 0x80, 0x3C, 0x04, 0x00, 0x00]
        );
        assert_eq!(
            &R623HC_CODE[10][0x30..0x37],
            &[0x83, 0xB8, 0xE0, 0x00, 0x00, 0x00, 0x01]
        );
        assert_eq!(
            &R623HC_CODE[10][0x3c..0x43],
            &[0x83, 0xB8, 0xE0, 0x00, 0x00, 0x00, 0x02]
        );
        assert_eq!(
            &R623HC_CODE[10][0x4e..0x54],
            &[0xD8, 0x0D, 0xEC, 0xBD, 0x59, 0x00]
        );
        assert_eq!(
            &R623HC_CODE[10][0x5f..0x65],
            &[0xD8, 0x0D, 0xF0, 0xBD, 0x59, 0x00]
        );
        assert_eq!(
            &R623HC_CODE[10][0x65..0x6b],
            &[0xD9, 0x98, 0x3C, 0x04, 0x00, 0x00]
        );
        assert_eq!(
            &R623HC_CODE[10][0x86..0x8d],
            &[0x80, 0xB8, 0x53, 0x04, 0x00, 0x00, 0x01]
        );
        assert_eq!(
            &R623HC_CODE[10][0x9c..0xa2],
            &[0xD8, 0x0D, 0xF4, 0xBD, 0x59, 0x00]
        );
        assert_eq!(
            &R623HC_CODE[10][0xa2..0xa8],
            &[0xD9, 0x98, 0x3C, 0x04, 0x00, 0x00]
        );

        let run = |guard: u8, x: f32, mode: u8, typ: u32| -> f32 {
            if guard == 0 {
                return x;
            }
            let a = x.abs();
            if a <= 1.0 {
                if a < 1.0 && mode == 1 {
                    x * half
                } else {
                    x
                }
            } else if typ == 1 || typ == 2 {
                x * fa
            } else {
                x * fb
            }
        };
        assert_eq!(run(0, 2.0, 1, 1), 2.0);
        assert_eq!(run(1, 2.0, 0, 1), 2.0 * fa);
        assert_eq!(run(1, 2.0, 0, 2), 2.0 * fa);
        assert_eq!(run(1, 2.0, 0, 0), 2.0 * fb);
        assert_eq!(run(1, 2.0, 0, 3), 2.0 * fb);
        assert_eq!(run(1, -2.0, 0, 1), -2.0 * fa);
        assert_eq!(run(1, 1.0, 1, 1), 1.0);
        assert_eq!(run(1, -1.0, 1, 1), -1.0);
        assert_eq!(run(1, 0.5, 1, 0), 0.25);
        assert_eq!(run(1, -0.5, 1, 3), -0.25);
        assert_eq!(run(1, 0.5, 0, 1), 0.5);
        assert_eq!(run(1, 0.5, 2, 1), 0.5);
        assert_eq!(run(1, 0.0, 1, 1), 0.0);
        assert_eq!(run(1, 0.999, 1, 1), 0.999 * half);
        assert_eq!(run(1, 1.001, 1, 1), 1.001 * fa);
        assert_eq!(run(1, 0.25, 1, 2), 0.125);
    }

    #[test]
    fn r623hc_518a60_guard_lazy_init_resolver_and_word() {
        assert_eq!(R623HC_518A60_GUARD_VA, 0x0085_35DC);
        assert_eq!(R623HC_518A60_GUARD_DUMP, [0u32; 7]);
        assert_eq!(R623HC_518A60_INITED_VA, 0x0085_28C8);
        assert_eq!(R623HC_518A60_INITED_DUMP, [0u32; 7]);
        assert_eq!(R623HC_518A60_INIT_FN_VA, 0x0082_5F4C);
        assert_eq!(R623HC_518A60_INIT_FN_DUMP, [0u32; 7]);
        assert_eq!(R623HC_518A60_RESOLVER_FN_VA, 0x0082_5F58);
        assert_eq!(R623HC_518A60_RESOLVER_FN_DUMP, [0u32; 7]);
        assert_eq!(R623HC_518A60_HOST_VA, 0x0059_EA0F);
        assert_eq!(R623HC_518A60_HOST, &b"www.earacing.com\0"[..]);
        assert_eq!(R623HC_518A60_HOST.len(), 17);
        assert_eq!(R623HC_518A60_HOST_ARG, 5);
        assert_eq!(R623HC_518A60_BUF_LEN, 12);
        assert_eq!(R623HC_518A60_WORD_VA, 0x0085_2EE4);
        assert_eq!(R623HC_518A60_WORD_DUMP, [0u32; 7]);
        assert_eq!(R623HC_518A60_CB_OFF, 0x54);
        assert_eq!(R623HC_518A60_FAIL, -1);
        assert_eq!(
            &R623HC_CODE[11][0x12..0x19],
            &[0x83, 0x3D, 0xDC, 0x35, 0x85, 0x00, 0x00]
        );
        assert_eq!(
            &R623HC_CODE[11][0x1f..0x26],
            &[0x83, 0x3D, 0xC8, 0x28, 0x85, 0x00, 0x00]
        );
        assert_eq!(
            &R623HC_CODE[11][0x2d..0x33],
            &[0xFF, 0x15, 0x4C, 0x5F, 0x82, 0x00]
        );
        assert_eq!(
            &R623HC_CODE[11][0x43..0x48],
            &[0xE8, 0x68, 0xE1, 0x02, 0x00]
        );
        assert_eq!(
            &R623HC_CODE[11][0x4e..0x53],
            &[0x68, 0x0F, 0xEA, 0x59, 0x00]
        );
        assert_eq!(
            &R623HC_CODE[11][0x53..0x59],
            &[0xFF, 0x15, 0x58, 0x5F, 0x82, 0x00]
        );
        assert_eq!(
            &R623HC_CODE[11][0x67..0x6e],
            &[0x66, 0x89, 0x15, 0xE4, 0x2E, 0x85, 0x00]
        );
        assert_eq!(
            &R623HC_CODE[11][0x86..0x8e],
            &[0x66, 0xC7, 0x05, 0xE4, 0x2E, 0x85, 0x00, 0x01]
        );
        assert_eq!(&R623HC_CODE[11][0x92..0x96], &[0x83, 0x78, 0x54, 0x00]);
        assert_eq!(&R623HC_CODE[11][0xa1..0xa4], &[0xFF, 0x51, 0x54]);

        let run = |guard: bool,
                   inited0: bool,
                   word0: u16,
                   resolver_ret: i32,
                   has_cb: bool,
                   cb_ret: i32|
         -> (Vec<&'static str>, bool, u16, i32, Option<(i32, i32)>, i32) {
            let a1 = 0x1234i32;
            let mut calls = Vec::new();
            if !guard {
                return (calls, inited0, word0, 0, None, a1);
            }
            let mut inited = inited0;
            if !inited {
                calls.push("825f4c");
                inited = true;
            }
            calls.push("memset12");
            calls.push("825f58");
            let v4 = resolver_ret;
            let mut word = word0;
            let mut v5 = 0i32;
            if v4 >= 0 {
                word = v4 as u16;
                if v4 == 0 {
                    word = 1;
                }
            } else {
                word = 0;
                v5 = -1;
            }
            let mut ret = a1;
            let mut cb_args = None;
            if has_cb {
                calls.push("cb54");
                ret = cb_ret;
                cb_args = Some((v5, v4));
            }
            (calls, inited, word, v5, cb_args, ret)
        };
        let (calls, inited, word, v5, cb, ret) = run(false, false, 7, 3, true, 99);
        assert!(calls.is_empty());
        assert!(!inited);
        assert_eq!(word, 7);
        assert_eq!(v5, 0);
        assert_eq!(cb, None);
        assert_eq!(ret, 0x1234);
        let (calls, inited, word, v5, cb, ret) = run(true, false, 7, 0, false, 0);
        assert_eq!(calls, vec!["825f4c", "memset12", "825f58"]);
        assert!(inited);
        assert_eq!(word, 1);
        assert_eq!(v5, 0);
        assert_eq!(cb, None);
        assert_eq!(ret, 0x1234);
        let (calls, _, word, v5, cb, ret) = run(true, true, 7, 5, true, 77);
        assert_eq!(calls, vec!["memset12", "825f58", "cb54"]);
        assert_eq!(word, 5);
        assert_eq!(v5, 0);
        assert_eq!(cb, Some((0, 5)));
        assert_eq!(ret, 77);
        let (calls, _, word, v5, cb, ret) = run(true, true, 7, -3, true, 77);
        assert_eq!(calls, vec!["memset12", "825f58", "cb54"]);
        assert_eq!(word, 0);
        assert_eq!(v5, -1);
        assert_eq!(cb, Some((-1, -3)));
        assert_eq!(ret, 77);
        let (_, _, word, v5, cb, ret) = run(true, true, 7, 3, false, 0);
        assert_eq!(word, 3);
        assert_eq!(v5, 0);
        assert_eq!(cb, None);
        assert_eq!(ret, 0x1234);
        let (_, _, word, v5, _, _) = run(true, true, 77, -1, false, 0);
        assert_eq!(word, 0);
        assert_eq!(v5, -1);
    }

    #[test]
    fn r623hc_42eaf0_state_type_table_and_result_slots() {
        assert_eq!(R623HC_42EAF0_FLAG_VA, 0x005C_F360);
        assert_eq!(R623HC_42EAF0_FLAG_DUMP, [0u32; 7]);
        assert_eq!(R623HC_42EAF0_STATE_VA, 0x007C_4CE4);
        assert_eq!(R623HC_42EAF0_STATE_DUMP, [0u32; 7]);
        assert_eq!(R623HC_42EAF0_JUMP_VA, 0x0042_EACC);
        assert_eq!(
            R623HC_42EAF0_JUMP,
            [
                0x0042_EB1B,
                0x0042_EB24,
                0x0042_EB34,
                0x0042_EB34,
                0x0042_EB2D,
                0x0042_EB1B
            ]
        );
        assert_eq!(R623HC_42EAF0_STATE_TYPE, [(0, 2), (5, 2), (1, 4), (4, 3)]);
        assert_eq!(R623HC_42EAF0_ARG_VA, 0x005C_F0D4);
        assert_eq!(R623HC_42EAF0_ARG_DUMP, [0xFFFF_FFFFu32; 7]);
        assert_eq!(R623HC_42EAF0_SLOT4_VA, 0x005C_F274);
        assert_eq!(R623HC_42EAF0_SLOT5_VA, 0x005C_F27C);
        assert_eq!(R623HC_42EAF0_ARRAY_VA, 0x005C_F2CC);
        assert_eq!(
            R623HC_42EAF0_RET_DUMP,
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
        assert_eq!(R623HC_42EAF0_CREATE_ARG, 64);
        assert_eq!(
            &R623HC_CODE[12][0xf..0x1a],
            &[0xC7, 0x04, 0x85, 0x60, 0xF3, 0x5C, 0x00, 0x01, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R623HC_CODE[12][0x1a..0x20],
            &[0xA1, 0xE4, 0x4C, 0x7C, 0x00, 0x83]
        );
        assert_eq!(
            &R623HC_CODE[12][0x24..0x2b],
            &[0xFF, 0x24, 0x85, 0xCC, 0xEA, 0x42, 0x00]
        );
        assert_eq!(&R623HC_CODE[12][0x4a..0x4c], &[0x6A, 0x40]);
        assert_eq!(
            &R623HC_CODE[12][0x4f..0x55],
            &[0xA1, 0xD4, 0xF0, 0x5C, 0x00, 0x31]
        );
        assert_eq!(
            &R623HC_CODE[12][0x58..0x5d],
            &[0xE8, 0xA3, 0xF6, 0xFF, 0xFF]
        );
        assert_eq!(
            &R623HC_CODE[12][0x5d..0x63],
            &[0xA3, 0x74, 0xF2, 0x5C, 0x00, 0xEB]
        );
        assert_eq!(
            &R623HC_CODE[12][0x7d..0x83],
            &[0xA3, 0x7C, 0xF2, 0x5C, 0x00, 0x89]
        );
        assert_eq!(
            &R623HC_CODE[12][0x97..0x9c],
            &[0xE8, 0x64, 0xF6, 0xFF, 0xFF]
        );
        assert_eq!(
            &R623HC_CODE[12][0x9f..0xa6],
            &[0x89, 0x04, 0xD5, 0xCC, 0xF2, 0x5C, 0x00]
        );

        let state_type = |state: u32| -> u32 {
            match state {
                0 | 5 => 2,
                1 => 4,
                4 => 3,
                _ => panic!("state {} is rejected by the only caller sub_42EC20", state),
            }
        };
        for &(state, value) in R623HC_42EAF0_STATE_TYPE.iter() {
            assert_eq!(state_type(state), value);
        }
        assert_eq!(state_type(0), 2);
        let slot_of = |idx: usize| -> u32 {
            match idx {
                4 => R623HC_42EAF0_SLOT4_VA,
                5 => R623HC_42EAF0_SLOT5_VA,
                _ => R623HC_42EAF0_ARRAY_VA + 8 * idx as u32,
            }
        };
        assert_eq!(slot_of(4), 0x005C_F274);
        assert_eq!(slot_of(5), 0x005C_F27C);
        for idx in 0..8usize {
            if idx != 4 && idx != 5 {
                assert_eq!(slot_of(idx), 0x005C_F2CC + 8 * idx as u32);
            }
        }
        assert_ne!(slot_of(0), slot_of(1));
        assert_ne!(slot_of(4), slot_of(5));
        assert_eq!(R623HC_42EAF0_SLOT4_VA, 0x005C_F2CC - 0x58);
        assert_eq!(R623HC_42EAF0_SLOT5_VA, 0x005C_F2CC - 0x50);
        let create = |state: u32, created: i32| -> (i32, u32, u32, u32, u32) {
            (created, R623HC_42EAF0_ARG_DUMP[0], state_type(state), 0, 64)
        };
        for &(state, value) in R623HC_42EAF0_STATE_TYPE.iter() {
            assert_eq!(create(state, 0x55), (0x55, 0xFFFF_FFFF, value, 0, 64));
        }
    }

    fn r623hc_46ea10_run(
        arg: u32,
        count: u32,
        objs: &[bool],
        flags: &[u32],
        log: &mut Vec<u32>,
        cleared: &mut u32,
    ) -> u32 {
        if arg == R623HC_46EA10_SENTINEL_A || arg == R623HC_46EA10_SENTINEL_B {
            let mut i = 0u32;
            while i < count {
                r623hc_46ea10_run(i, count, objs, flags, log, cleared);
                i += 1;
            }
            return i;
        }
        if arg < 16 {
            let a = arg as usize;
            if a < objs.len() && a < flags.len() && objs[a] {
                if (flags[a] & R623HC_46EA10_FLAG_BIT) != 0 {
                    log.push(arg);
                    *cleared += R623HC_46EA10_CLEAR_COUNT;
                    return 0x7777;
                }
            }
        }
        arg
    }

    #[test]
    fn r623hc_46ea10_recursion_flag_gate_and_30_clears() {
        assert_eq!(R623HC_46EA10_SENTINEL_A, 16);
        assert_eq!(R623HC_46EA10_SENTINEL_B, 19);
        assert_eq!(R623HC_46EA10_COUNT_VA, 0x0068_9DAC);
        assert_eq!(R623HC_46EA10_COUNT_DUMP, [1u32; 7]);
        assert_eq!(R623HC_46EA10_OBJ_TABLE_VA, 0x0068_9448);
        assert_eq!(
            R623HC_46EA10_OBJ0_PTR_DUMP,
            [
                0x0DB9_7664,
                0x181A_2F1C,
                0x1819_29AC,
                0x1819_DC8C,
                0x1818_5D44,
                0x06FE_DBE4,
                0x17FB_5514
            ]
        );
        assert!(R623HC_46EA10_OBJ0_PTR_DUMP.iter().all(|&p| p != 0));
        assert_eq!(R623HC_46EA10_FLAG_TABLE_VA, 0x0068_952C);
        assert_eq!(R623HC_46EA10_FLAG0_DUMP, [1u32; 7]);
        assert_eq!(R623HC_46EA10_FLAG_BIT, 8);
        assert_eq!(R623HC_46EA10_FLAG_STRIDE, 136);
        assert_eq!(R623HC_46EA10_CLEAR_BASE_VA, 0x0068_84CC);
        assert_eq!(R623HC_46EA10_CLEAR_COUNT, 30);
        assert_eq!(R623HC_46EA10_CLEAR_STRIDE, 136);
        assert_eq!(R623HC_46EA10_VTABLE_SLOT, 0x58);
        assert_eq!(R623HC_46EA10_VTABLE_ARG, 2);
        assert_eq!(R623HC_46EA10_FLAG_STRIDE, 136);
        assert_eq!(R623HC_46EA10_FLAG_STRIDE, 34 * 4);
        assert_eq!(&R623HC_CODE[13][0xc..0x10], &[0x83, 0x7D, 0xF4, 0x10]);
        assert_eq!(&R623HC_CODE[13][0x12..0x16], &[0x83, 0x7D, 0xF4, 0x13]);
        assert_eq!(
            &R623HC_CODE[13][0x25..0x2b],
            &[0x3B, 0x05, 0xAC, 0x9D, 0x68, 0x00]
        );
        assert_eq!(
            &R623HC_CODE[13][0x34..0x39],
            &[0xE8, 0xC7, 0xFF, 0xFF, 0xFF]
        );
        assert_eq!(
            &R623HC_CODE[13][0x4e..0x56],
            &[0x83, 0x3C, 0x85, 0x48, 0x94, 0x68, 0x00, 0x00]
        );
        assert_eq!(
            &R623HC_CODE[13][0x62..0x6a],
            &[0xF6, 0x04, 0xC5, 0x2C, 0x95, 0x68, 0x00, 0x08]
        );
        assert_eq!(&R623HC_CODE[13][0x7d..0x80], &[0xFF, 0x52, 0x58]);
        assert_eq!(&R623HC_CODE[13][0x8b..0x8f], &[0x83, 0x7D, 0xF8, 0x1E]);
        assert_eq!(
            &R623HC_CODE[13][0x9d..0xa4],
            &[0x89, 0x14, 0xC5, 0xCC, 0x84, 0x68, 0x00]
        );

        let mut objs = [false; 16];
        let mut flags = [0u32; 16];
        objs[0] = true;
        for i in 0..7 {
            flags[0] = R623HC_46EA10_FLAG0_DUMP[i];
            assert_eq!(R623HC_46EA10_COUNT_DUMP[i], 1);
            assert!((flags[0] & R623HC_46EA10_FLAG_BIT) == 0);
            let count = R623HC_46EA10_COUNT_DUMP[i];
            let mut log = Vec::new();
            let mut cleared = 0u32;
            assert_eq!(
                r623hc_46ea10_run(0, count, &objs, &flags, &mut log, &mut cleared),
                0
            );
            assert!(log.is_empty());
            assert_eq!(cleared, 0);
            let mut log = Vec::new();
            let mut cleared = 0u32;
            assert_eq!(
                r623hc_46ea10_run(16, count, &objs, &flags, &mut log, &mut cleared),
                1
            );
            assert!(log.is_empty());
            assert_eq!(cleared, 0);
            let mut log = Vec::new();
            let mut cleared = 0u32;
            assert_eq!(
                r623hc_46ea10_run(19, count, &objs, &flags, &mut log, &mut cleared),
                1
            );
            assert!(log.is_empty());
            assert_eq!(cleared, 0);
            let mut log = Vec::new();
            let mut cleared = 0u32;
            assert_eq!(
                r623hc_46ea10_run(7, count, &objs, &flags, &mut log, &mut cleared),
                7
            );
            assert!(log.is_empty());
            assert_eq!(cleared, 0);
            let mut log = Vec::new();
            let mut cleared = 0u32;
            assert_eq!(
                r623hc_46ea10_run(0xFFFF_FFFF, count, &objs, &flags, &mut log, &mut cleared),
                0xFFFF_FFFF
            );
            assert!(log.is_empty());
        }

        let objs2 = [false, true];
        let flags2 = [0u32, 8u32];
        let mut log = Vec::new();
        let mut cleared = 0u32;
        assert_eq!(
            r623hc_46ea10_run(16, 2, &objs2, &flags2, &mut log, &mut cleared),
            2
        );
        assert_eq!(log, vec![1]);
        assert_eq!(cleared, 30);
        let mut log = Vec::new();
        let mut cleared = 0u32;
        assert_eq!(
            r623hc_46ea10_run(1, 2, &objs2, &flags2, &mut log, &mut cleared),
            0x7777
        );
        assert_eq!(log, vec![1]);
        assert_eq!(cleared, 30);
        let flags_no_bit = [0u32, 2u32];
        let mut log = Vec::new();
        let mut cleared = 0u32;
        assert_eq!(
            r623hc_46ea10_run(1, 2, &objs2, &flags_no_bit, &mut log, &mut cleared),
            1
        );
        assert!(log.is_empty());
        assert_eq!(cleared, 0);
        let objs_none = [false, false];
        let mut log = Vec::new();
        let mut cleared = 0u32;
        assert_eq!(
            r623hc_46ea10_run(1, 2, &objs_none, &flags2, &mut log, &mut cleared),
            1
        );
        assert!(log.is_empty());
        let mut log = Vec::new();
        let mut cleared = 0u32;
        assert_eq!(
            r623hc_46ea10_run(20, 2, &objs2, &flags2, &mut log, &mut cleared),
            20
        );
        assert!(log.is_empty());
        let mut log = Vec::new();
        let mut cleared = 0u32;
        assert_eq!(
            r623hc_46ea10_run(16, 0, &objs2, &flags2, &mut log, &mut cleared),
            0
        );
        assert!(log.is_empty());
    }
}
