//! Round 621 Batch GR -- dump-numeric alignment of 14 T1 functions (131-133 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! The dump globals/tables/strings quoted in the tests were read through the same kit.

#![allow(dead_code)]

pub const R621GR_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R621GR_NAMES: [&str; 14] = [
    "sub_4722D0",
    "sub_507F70",
    "sub_517CE0",
    "sub_421AF0",
    "sub_4502A0",
    "sub_517AA0",
    "sub_519240",
    "sub_522910",
    "sub_523290",
    "sub_5492B8",
    "sub_55B1E0",
    "sub_4081D0",
    "sub_523450",
    "sub_525BE0",
];

pub const R621GR_EAS: [u32; 14] = [
    0x004722D0, 0x00507F70, 0x00517CE0, 0x00421AF0, 0x004502A0, 0x00517AA0, 0x00519240, 0x00522910,
    0x00523290, 0x005492B8, 0x0055B1E0, 0x004081D0, 0x00523450, 0x00525BE0,
];

pub const R621GR_SIZES: [u16; 14] = [
    131, 131, 131, 132, 132, 132, 132, 132, 132, 132, 132, 133, 133, 133,
];

pub const R621GR_CODE_SHA256: [&str; 14] = [
    "e3aa528194e294ef27566f19e53879a3fe3a484fd433857197426c79e4667d2a",
    "8b6d392d291908f12095719835ce74e1d90592a091abc1fe7968c155c994cfdb",
    "3f933947a29ce060084ba054502762e9cf45b71d4c2a4080e70c5371c5ca0a3f",
    "6dc4475130d5c344d181c1371dd1f2adf71336ddbe9bd8dac043e64954177e6e",
    "70021af37d84e69beaffb6b7dc78dcd2d9ec34ceeb19a9d1eb23483ae9446c66",
    "dd76968d7d27536fc677e662b7e615d8216ad53d74c7c283bbf7390bf75b1bb3",
    "8e5f94bed7404a4e07a320ea985b1c87df7e53a697afc9c6449f0ca9ba41e245",
    "12e8e447f3a6bec12d04af03dc5420334c21dcb27c25a1768bd020ea3d40ebba",
    "f01d66d92f8611ee61cebf74035361bd359b89abb5d62d248251bba4da9d8c07",
    "9bbaa5cc7e187fd0c467cf5011daa1edffe307f952fe58061db954824925d286",
    "92922056f53e940c41b2da2bcdaf11013cf8fdeb26b559764e18283127cda570",
    "00c4d73e4032a07d366b7f6e9e846de60611753670acce578f9045303aaeb395",
    "59a09371db74254b458cae90a31b402ec508ee1c47c25995d1e3d0bfc25fb391",
    "00452711044a70fb87935a01fb0f513cfa4f1271ab4aea52e82a8c4a433c77b0",
];

pub const R621GR_CODE_FNV64: [u64; 14] = [
    0xE0A2A0F513F8064E,
    0x67AA6950D33B2BAB,
    0xD9140F7812D02EC6,
    0xA4DA3826C3A93696,
    0x617ABF84AB0C86C6,
    0xB47AA81B05D67D29,
    0xCE3DEAB8AD0C0A99,
    0x4F6F3CF940AF6460,
    0x3FC02B60D3C29152,
    0xC5A481C480271E55,
    0xA56A9AACA3969A7E,
    0x1F5102C4997B0EA1,
    0x384B0A200E2635EB,
    0xA5143846B5EFE671,
];

pub const R621GR_CODE: [&[u8]; 14] = [
    &[
        0x51, 0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x20, 0x89, 0xF2, 0xA1, 0x24, 0xA2, 0x68,
        0x00, 0x89, 0x45, 0xFC, 0x31, 0xC9, 0x89, 0x4D, 0xF0, 0x89, 0x4D, 0xF4, 0x83, 0x7D, 0xFC,
        0x00, 0x74, 0x4A, 0x8B, 0x45, 0xFC, 0x8B, 0x00, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xFC, 0x81,
        0xB8, 0x80, 0x03, 0x00, 0x00, 0xFF, 0x00, 0x00, 0x00, 0x75, 0x2B, 0x8B, 0x45, 0xFC, 0xE8,
        0xA0, 0xFD, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0x8D, 0x7D, 0xE8, 0x8D, 0x75, 0xF0, 0xA5, 0xA5,
        0x50, 0x8B, 0x45, 0xEC, 0x50, 0x8B, 0x4D, 0xE8, 0x51, 0x8D, 0x75, 0xF0, 0xE8, 0xE4, 0xFD,
        0xFF, 0xFF, 0xA1, 0x24, 0xA2, 0x68, 0x00, 0xEB, 0x03, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0xEB, 0xB0, 0x8D, 0x7D, 0xE0, 0x8D, 0x75, 0xF0, 0xA5, 0xA5, 0x8D, 0x75, 0xE0, 0x89, 0xD7,
        0xA5, 0xA5, 0x89, 0xD0, 0x89, 0xEC, 0x5D, 0x5F, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x88, 0x45, 0xFC, 0x80, 0x7D, 0xFC, 0x2D, 0x0F, 0x84,
        0x69, 0x00, 0x00, 0x00, 0x31, 0xC0, 0x8A, 0x45, 0xFC, 0x83, 0xF8, 0x30, 0x7C, 0x0A, 0x31,
        0xC0, 0x8A, 0x45, 0xFC, 0x83, 0xF8, 0x39, 0x7E, 0x55, 0x31, 0xC0, 0x8A, 0x45, 0xFC, 0x83,
        0xF8, 0x41, 0x7C, 0x0A, 0x31, 0xC0, 0x8A, 0x45, 0xFC, 0x83, 0xF8, 0x5A, 0x7E, 0x41, 0x31,
        0xC0, 0x8A, 0x45, 0xFC, 0x83, 0xF8, 0x61, 0x7C, 0x0A, 0x31, 0xC0, 0x8A, 0x45, 0xFC, 0x83,
        0xF8, 0x7A, 0x7E, 0x24, 0x31, 0xC0, 0x8A, 0x45, 0xFC, 0x3D, 0xC0, 0x00, 0x00, 0x00, 0x7C,
        0x0C, 0x31, 0xC0, 0x8A, 0x45, 0xFC, 0x3D, 0xDF, 0x00, 0x00, 0x00, 0x7E, 0x15, 0x31, 0xC0,
        0x8A, 0x45, 0xFC, 0x3D, 0xE0, 0x00, 0x00, 0x00, 0x7C, 0x09, 0x8A, 0x45, 0xFC, 0x2C, 0x20,
        0x89, 0xEC, 0x5D, 0xC3, 0x8A, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x31, 0xD2,
        0x89, 0x55, 0xFC, 0x52, 0x8B, 0x45, 0xF8, 0x52, 0x8B, 0x48, 0x04, 0x51, 0xFF, 0x15, 0xB0,
        0x5E, 0x82, 0x00, 0x83, 0xC4, 0x0C, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x75, 0x3A,
        0x8B, 0x45, 0xF8, 0x8B, 0x40, 0x04, 0xA3, 0xE8, 0x35, 0x85, 0x00, 0x8B, 0x75, 0xF8, 0xBF,
        0x3C, 0x36, 0x85, 0x00, 0x83, 0xC6, 0x08, 0x57, 0x8A, 0x06, 0x88, 0x07, 0x3C, 0x00, 0x74,
        0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02, 0x88, 0x47, 0x01, 0x83, 0xC7, 0x02, 0x3C, 0x00,
        0x75, 0xE8, 0x5F, 0xC7, 0x05, 0x84, 0x36, 0x85, 0x00, 0x01, 0x00, 0x00, 0x00, 0x8B, 0x45,
        0xF8, 0x83, 0x78, 0x54, 0x00, 0x74, 0x0B, 0x8B, 0x45, 0xFC, 0x31, 0xD2, 0x8B, 0x75, 0xF8,
        0xFF, 0x56, 0x54, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x83, 0x3D, 0xFC, 0x4C, 0x7C, 0x00,
        0x00, 0x74, 0x6B, 0xE8, 0xD1, 0x59, 0x12, 0x00, 0x25, 0xFF, 0x7F, 0x00, 0x00, 0x89, 0x45,
        0xFC, 0x8B, 0x0D, 0x20, 0xED, 0x5C, 0x00, 0x83, 0xF9, 0x07, 0x7E, 0x16, 0x8B, 0x45, 0xFC,
        0x05, 0x00, 0x40, 0x00, 0x00, 0x89, 0x45, 0xF8, 0x8D, 0x59, 0xF6, 0x89, 0x1D, 0x20, 0xED,
        0x5C, 0x00, 0xEB, 0x1E, 0x8B, 0x45, 0xFC, 0x2D, 0x00, 0x40, 0x00, 0x00, 0x89, 0x45, 0xF8,
        0x83, 0x7D, 0xF8, 0x00, 0x7E, 0x05, 0x8B, 0x45, 0xF8, 0xEB, 0x05, 0x8B, 0x45, 0xF8, 0xF7,
        0xD8, 0x89, 0x45, 0xF8, 0x6B, 0x0D, 0x00, 0x3D, 0x7C, 0x00, 0x69, 0xC1, 0xF9, 0x07, 0x6A,
        0x40, 0x8B, 0x5D, 0xF8, 0x8B, 0x15, 0x20, 0xED, 0x5C, 0x00, 0xA1, 0xC8, 0xF0, 0x5C, 0x00,
        0xE8, 0x83, 0xC6, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xEC, 0x89, 0x55, 0xF0, 0x8B, 0x45,
        0xEC, 0x8B, 0x04, 0x85, 0x34, 0x07, 0x5B, 0x00, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xEC, 0x8B,
        0x04, 0x85, 0x6C, 0x07, 0x5B, 0x00, 0x83, 0x38, 0x00, 0x74, 0x0E, 0x8B, 0x45, 0xEC, 0x8B,
        0x04, 0x85, 0x6C, 0x07, 0x5B, 0x00, 0x8B, 0x00, 0xEB, 0x08, 0x8B, 0x45, 0xEC, 0xE8, 0x41,
        0xFF, 0xFF, 0xFF, 0x89, 0x45, 0xF4, 0x83, 0x7D, 0xF4, 0x00, 0x75, 0x07, 0x31, 0xC0, 0x89,
        0xEC, 0x5D, 0x5B, 0xC3, 0x8B, 0x45, 0xF4, 0xBB, 0x02, 0x00, 0x00, 0x00, 0x31, 0xD2, 0xE8,
        0x9A, 0x7B, 0x0F, 0x00, 0x8B, 0x45, 0xF4, 0xE8, 0x4A, 0xCD, 0x0F, 0x00, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0x8B, 0x55, 0xFC, 0xC1, 0xFA, 0x1F, 0xF7, 0x7D, 0xF8, 0x8B, 0x55, 0xF0,
        0x89, 0x02, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0xF0, 0x03, 0x00, 0x00, 0x89, 0x45, 0xFC,
        0x31, 0xD2, 0x89, 0x55, 0xF8, 0xBB, 0xE8, 0x03, 0x00, 0x00, 0x8D, 0x85, 0x10, 0xFC, 0xFF,
        0xFF, 0xE8, 0x4C, 0xF1, 0x02, 0x00, 0x6A, 0x00, 0x6A, 0x00, 0x8D, 0x85, 0x10, 0xFC, 0xFF,
        0xFF, 0x50, 0x8B, 0x45, 0xFC, 0x68, 0xD5, 0xE9, 0x59, 0x00, 0x83, 0xC0, 0x24, 0x50, 0x8B,
        0x45, 0xFC, 0x83, 0xC0, 0x04, 0x50, 0xFF, 0x15, 0x94, 0x5E, 0x82, 0x00, 0x83, 0xC4, 0x18,
        0x89, 0x45, 0xF8, 0x8B, 0x45, 0xFC, 0x83, 0x78, 0x54, 0x00, 0x74, 0x0B, 0x8B, 0x45, 0xF8,
        0x31, 0xD2, 0x8B, 0x4D, 0xFC, 0xFF, 0x51, 0x54, 0x83, 0x7D, 0xF8, 0x00, 0x75, 0x15, 0x8B,
        0x85, 0x10, 0xFC, 0xFF, 0xFF, 0xA3, 0xE4, 0x35, 0x85, 0x00, 0xC7, 0x05, 0x80, 0x36, 0x85,
        0x00, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xEC, 0x89, 0x55, 0xF0, 0x8B, 0x55,
        0xF0, 0xB8, 0xC5, 0xEA, 0x59, 0x00, 0xC1, 0xE2, 0x04, 0x31, 0xDB, 0x83, 0xC2, 0x18, 0xE8,
        0x2E, 0xC7, 0x02, 0x00, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF0, 0x8B, 0x55, 0xF8, 0x89, 0x02,
        0x8B, 0x45, 0xF8, 0xC7, 0x40, 0x04, 0x00, 0x00, 0x00, 0x00, 0x31, 0xD2, 0x89, 0x55, 0xF4,
        0xEB, 0x06, 0x8B, 0x45, 0xF4, 0xFF, 0x45, 0xF4, 0x8B, 0x45, 0xF4, 0x8B, 0x55, 0xF8, 0x3B,
        0x02, 0x7D, 0x22, 0x8B, 0x45, 0xF4, 0xC1, 0xE0, 0x04, 0x03, 0x45, 0xF8, 0xC7, 0x40, 0x08,
        0xFE, 0x7F, 0x00, 0x00, 0x8B, 0x45, 0xF4, 0xC1, 0xE0, 0x04, 0x03, 0x45, 0xF8, 0xC7, 0x40,
        0x0C, 0x00, 0x00, 0x00, 0x00, 0xEB, 0xCE, 0x8B, 0x45, 0xEC, 0x89, 0x45, 0xFC, 0x8B, 0x45,
        0xFC, 0xFF, 0x45, 0xFC, 0x8B, 0x45, 0xF8, 0x89, 0xEC, 0x5D, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x31, 0xD2, 0x89, 0x55, 0xFC, 0xEB,
        0x06, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x0A, 0x7D, 0x0E, 0x8B, 0x45,
        0xFC, 0x31, 0xF6, 0x89, 0x34, 0x85, 0x60, 0xFA, 0x86, 0x00, 0xEB, 0xE6, 0xBA, 0x58, 0x25,
        0x00, 0x00, 0x31, 0xFF, 0xB8, 0x08, 0xD5, 0x86, 0x00, 0x89, 0x3D, 0x88, 0xFA, 0x86, 0x00,
        0xE8, 0x3B, 0x53, 0x02, 0x00, 0x83, 0x3D, 0xF4, 0x4B, 0x7C, 0x00, 0x03, 0x75, 0x2E, 0xA1,
        0xE4, 0x4C, 0x7C, 0x00, 0x83, 0xF8, 0x0A, 0x72, 0x15, 0x76, 0x05, 0x83, 0xF8, 0x0E, 0x75,
        0x0E, 0xBA, 0x06, 0x00, 0x00, 0x00, 0x31, 0xC0, 0xE8, 0x09, 0xFE, 0xFF, 0xFF, 0xEB, 0x0F,
        0xBA, 0x06, 0x00, 0x00, 0x00, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xE8, 0xF8, 0xFD, 0xFF, 0xFF,
        0xE8, 0x43, 0xFB, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x18, 0x89, 0xF2, 0x8D, 0x7D, 0xF0, 0xBE,
        0x58, 0x90, 0x82, 0x00, 0xA5, 0xA5, 0x8B, 0x0D, 0xC8, 0x87, 0x82, 0x00, 0x85, 0xC9, 0x75,
        0x4D, 0x89, 0x4D, 0xFC, 0xC7, 0x45, 0xF8, 0xAC, 0x7F, 0x87, 0x00, 0xEB, 0x28, 0x8B, 0x45,
        0xF8, 0x83, 0x38, 0x00, 0x74, 0x13, 0x8B, 0x45, 0xF8, 0x8B, 0x30, 0x8B, 0x45, 0xF4, 0x89,
        0x30, 0x8B, 0x45, 0xF8, 0x8B, 0x40, 0x04, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xFC, 0xFF, 0x45,
        0xFC, 0x8B, 0x45, 0xF8, 0x83, 0x6D, 0xF8, 0x08, 0x81, 0x7D, 0xFC, 0xA0, 0x0F, 0x00, 0x00,
        0x7D, 0x10, 0x83, 0x7D, 0xF0, 0x00, 0x75, 0xC9, 0x8D, 0x7D, 0xF0, 0x8B, 0x75, 0xF8, 0xA5,
        0xA5, 0xEB, 0xDA, 0x8D, 0x7D, 0xE8, 0x8D, 0x75, 0xF0, 0xA5, 0xA5, 0x8D, 0x75, 0xE8, 0x89,
        0xD7, 0xA5, 0xA5, 0x89, 0xD0, 0x89, 0xEC, 0x5D, 0x5F, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x51, 0xA3, 0x6C, 0x6D, 0x9E, 0x00, 0xC7, 0x05, 0xC4, 0x39, 0x5C, 0x00, 0xAC, 0x8D, 0x54,
        0x00, 0xE8, 0x5F, 0xFB, 0xFF, 0xFF, 0x85, 0xC0, 0x7C, 0x10, 0x83, 0x3D, 0x7C, 0x39, 0x5C,
        0x00, 0x00, 0x75, 0x0E, 0xB8, 0xF0, 0xFF, 0xFF, 0xFF, 0x59, 0xC3, 0xB8, 0xFF, 0xFF, 0xFF,
        0xFF, 0x59, 0xC3, 0xE8, 0xD3, 0x65, 0x00, 0x00, 0x85, 0xC0, 0x74, 0xE9, 0x53, 0x68, 0x18,
        0x91, 0x54, 0x00, 0x68, 0x00, 0x82, 0x00, 0x00, 0xE8, 0x2F, 0x48, 0x00, 0x00, 0x30, 0xE4,
        0x88, 0x25, 0x63, 0x6D, 0x9E, 0x00, 0xB8, 0x00, 0x82, 0x00, 0x00, 0x31, 0xC9, 0x31, 0xDB,
        0x31, 0xD2, 0xE8, 0x07, 0x49, 0x00, 0x00, 0x80, 0x3D, 0x63, 0x6D, 0x9E, 0x00, 0x00, 0x75,
        0x12, 0x31, 0xD2, 0x89, 0xD0, 0xE8, 0x65, 0xD4, 0xFF, 0xFF, 0x3A, 0x15, 0x63, 0x6D, 0x9E,
        0x00, 0x74, 0xF1, 0x90, 0xA1, 0x68, 0x6D, 0x9E, 0x00, 0x5B, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0xFF, 0x15, 0x1C, 0x80, 0x9E, 0x00, 0x89, 0xC1, 0x31,
        0xD2, 0x31, 0xF6, 0x31, 0xFF, 0x8B, 0x9A, 0xC8, 0x59, 0x5C, 0x00, 0x3B, 0x59, 0x2C, 0x7F,
        0x4B, 0x8D, 0x04, 0x9D, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x59, 0x30, 0x01, 0xD8, 0x8B, 0x28,
        0x39, 0xEF, 0x74, 0x39, 0x89, 0xE8, 0xE8, 0x58, 0xFF, 0xFF, 0xFF, 0x85, 0xC0, 0x75, 0x2E,
        0x3B, 0xBA, 0xCC, 0x59, 0x5C, 0x00, 0x74, 0x09, 0xE8, 0x57, 0xFF, 0xFF, 0xFF, 0x85, 0xC0,
        0x74, 0x1D, 0x8B, 0xB2, 0xC8, 0x59, 0x5C, 0x00, 0xB8, 0x9C, 0xA7, 0x5A, 0x00, 0xE8, 0x03,
        0x06, 0x00, 0x00, 0x85, 0xC0, 0x75, 0x13, 0x89, 0xF0, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B,
        0xC3, 0x83, 0xC2, 0x08, 0x83, 0xFA, 0x28, 0x7C, 0xA2, 0xEB, 0xDF, 0xE8, 0xC7, 0xF7, 0xFE,
        0xFF, 0x89, 0xC6, 0x89, 0xF0, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x31, 0xD2, 0x89,
        0x55, 0xF4, 0x89, 0x55, 0xF8, 0x8B, 0x45, 0xF8, 0x8B, 0x04, 0x85, 0xD4, 0x1D, 0x68, 0x00,
        0x89, 0x45, 0xFC, 0x83, 0x3D, 0xD8, 0x1D, 0x68, 0x00, 0x00, 0x7E, 0x21, 0x8B, 0x45, 0xFC,
        0x83, 0xB8, 0x98, 0x02, 0x00, 0x00, 0x00, 0x74, 0x15, 0x8B, 0x45, 0xFC, 0x8B, 0x80, 0x98,
        0x02, 0x00, 0x00, 0x80, 0x38, 0x05, 0x74, 0x07, 0xC7, 0x45, 0xF4, 0x01, 0x00, 0x00, 0x00,
        0x83, 0x7D, 0xF4, 0x00, 0x74, 0x2D, 0x8B, 0x45, 0xFC, 0x83, 0xB8, 0x30, 0x03, 0x00, 0x00,
        0x00, 0x74, 0x0B, 0x8B, 0x45, 0xF0, 0x8B, 0x40, 0x10, 0xE8, 0x98, 0xD1, 0x00, 0x00, 0x6A,
        0x00, 0x8B, 0x5D, 0xF0, 0x6A, 0x64, 0x8B, 0x45, 0xF8, 0xBA, 0x05, 0x00, 0x00, 0x00, 0x31,
        0xC9, 0xE8, 0x52, 0xF8, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x18, 0x89, 0xF2, 0x8D, 0x7D, 0xE8, 0xBE,
        0x58, 0x90, 0x82, 0x00, 0xA5, 0xA5, 0x83, 0x3D, 0xC8, 0x87, 0x82, 0x00, 0x00, 0x74, 0x4F,
        0x31, 0xDB, 0x89, 0x5D, 0xFC, 0xC7, 0x45, 0xF8, 0xAC, 0xB1, 0x87, 0x00, 0xEB, 0x20, 0x8B,
        0x45, 0xF8, 0x8B, 0x30, 0x8B, 0x45, 0xEC, 0x89, 0x30, 0x8B, 0x45, 0xF8, 0x8B, 0x40, 0x04,
        0x89, 0x45, 0xEC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x8B, 0x45, 0xF8, 0x83, 0x6D, 0xF8,
        0x08, 0x81, 0x7D, 0xFC, 0x40, 0x06, 0x00, 0x00, 0x7D, 0x18, 0x8B, 0x45, 0xF8, 0x83, 0x38,
        0x00, 0x74, 0xE2, 0x83, 0x7D, 0xE8, 0x00, 0x75, 0xC9, 0x8B, 0x45, 0xF8, 0x8B, 0x00, 0x89,
        0x45, 0xE8, 0xEB, 0xC9, 0x8D, 0x7D, 0xF0, 0x8D, 0x75, 0xE8, 0xA5, 0xA5, 0x8D, 0x75, 0xF0,
        0x89, 0xD7, 0xA5, 0xA5, 0x89, 0xD0, 0x89, 0xEC, 0x5D, 0x5F, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B,
        0x45, 0xF8, 0x8B, 0x14, 0x85, 0x6C, 0xEE, 0x87, 0x00, 0x85, 0xD2, 0x75, 0x63, 0x8B, 0x4D,
        0xFC, 0x83, 0xF9, 0x01, 0x75, 0x36, 0xBB, 0x64, 0x00, 0x00, 0x00, 0xE8, 0xCA, 0x18, 0x02,
        0x00, 0xF7, 0xF3, 0x83, 0xFA, 0x46, 0x76, 0x14, 0x8B, 0x55, 0xF8, 0xE8, 0xBB, 0x18, 0x02,
        0x00, 0x21, 0xC8, 0xBB, 0x04, 0x00, 0x00, 0x00, 0x83, 0xC0, 0x0A, 0xEB, 0x0A, 0x8B, 0x55,
        0xF8, 0xBB, 0x04, 0x00, 0x00, 0x00, 0x89, 0xC8, 0xE8, 0x28, 0xFF, 0xFF, 0xFF, 0xEB, 0x25,
        0xBB, 0x04, 0x00, 0x00, 0x00, 0x8B, 0x55, 0xF8, 0x83, 0x7D, 0xFC, 0x08, 0x75, 0x0D, 0xE8,
        0x8B, 0x18, 0x02, 0x00, 0x83, 0xE0, 0x01, 0x83, 0xC0, 0x07, 0xEB, 0x04, 0x8B, 0x45, 0xFC,
        0x48, 0x40, 0xE8, 0x01, 0xFF, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x59, 0x5B, 0xC3,
    ],
];

pub const R621GR_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[(0x3B, 0x004720B0), (0x57, 0x00472110)],
    &[],
    &[],
    &[(0x12, 0x005474D8), (0x78, 0x0042E1F0)],
    &[(0x3A, 0x00450220), (0x59, 0x00547E98), (0x61, 0x0054D050)],
    &[(0x1F, 0x00546C10)],
    &[(0x1D, 0x00545990)],
    &[
        (0x3C, 0x00547C8C),
        (0x62, 0x00522780),
        (0x73, 0x00522780),
        (0x78, 0x005224D0),
    ],
    &[],
    &[
        (0x10, 0x00548E2C),
        (0x30, 0x0054F8C0),
        (0x44, 0x0054DB30),
        (0x5C, 0x0054DC20),
        (0x6E, 0x00546790),
    ],
    &[
        (0x33, 0x0055B170),
        (0x44, 0x0055B180),
        (0x58, 0x0055B840),
        (0x74, 0x0054AA20),
    ],
    &[(0x63, 0x004153D0), (0x79, 0x00407AA0)],
    &[],
    &[
        (0x29, 0x005474D8),
        (0x38, 0x005474D8),
        (0x53, 0x00525B60),
        (0x68, 0x005474D8),
        (0x7A, 0x00525B60),
    ],
];

// ---- sub_4722D0: walk list 0x68A224; status[+0x380]==255 -> unlink + name-sorted insert ----
pub const R621GR_4722D0_HEAD_VA: u32 = 0x0068_A224;
pub const R621GR_4722D0_HEAD: [u32; 7] = [
    0x052E_F880,
    0x0295_F880,
    0x02A0_F880,
    0x0297_F880,
    0x0295_F880,
    0x0295_F880,
    0x028D_F880,
];
pub const R621GR_4722D0_NODES: [u32; 7] = [23; 7];
pub const R621GR_4722D0_LAST_NODE: [u32; 7] = [
    0x052F_48B0,
    0x0296_48B0,
    0x02A1_48B0,
    0x0298_48B0,
    0x0296_48B0,
    0x0296_48B0,
    0x028E_48B0,
];
pub const R621GR_4722D0_LAST_INDEX: [u8; 7] = [22; 7];
pub const R621GR_4722D0_STATUS_OFF: u32 = 0x380;
pub const R621GR_4722D0_EXTRACT_MARK: u32 = 255;
pub const R621GR_4722D0_NAME_OFF: u32 = 16;
pub const R621GR_4722D0_STATUSES: [u8; 23] = [
    1, 3, 2, 1, 2, 2, 1, 1, 2, 0, 1, 0, 0, 3, 2, 1, 1, 2, 2, 1, 0, 1, 255,
];
pub const R621GR_4722D0_FIRST_NAME: &str = "BMW M5";
pub const R621GR_4722D0_LAST_NAME: &str = "Knockout";

// ---- sub_507F70: byte upper-folder (ASCII a-z and 0xE0..0xFF -> -0x20) ----
pub const R621GR_507F70_MINUS: u8 = 0x2D;
pub const R621GR_507F70_DIGIT_LO: u8 = 0x30;
pub const R621GR_507F70_DIGIT_HI: u8 = 0x39;
pub const R621GR_507F70_UPPER_LO: u8 = 0x41;
pub const R621GR_507F70_UPPER_HI: u8 = 0x5A;
pub const R621GR_507F70_LOWER_LO: u8 = 0x61;
pub const R621GR_507F70_LOWER_HI: u8 = 0x7A;
pub const R621GR_507F70_LATIN1_LO: u8 = 0xC0;
pub const R621GR_507F70_LATIN1_HI: u8 = 0xDF;
pub const R621GR_507F70_EXT_LO: u8 = 0xE0;
pub const R621GR_507F70_FOLD: u8 = 0x20;

// ---- sub_517CE0: gate 0x825EB0(key,0,0); on 0 install handle/name/flag; callback +0x54 ----
pub const R621GR_517CE0_GATE_VA: u32 = 0x0082_5EB0;
pub const R621GR_517CE0_GATE: [u32; 7] = [0; 7];
pub const R621GR_517CE0_HANDLE_VA: u32 = 0x0085_35E8;
pub const R621GR_517CE0_HANDLE: [u32; 7] = [0; 7];
pub const R621GR_517CE0_NAME_VA: u32 = 0x0085_363C;
pub const R621GR_517CE0_NAME_LEN: [u32; 7] = [0; 7];
pub const R621GR_517CE0_FLAG_VA: u32 = 0x0085_3684;
pub const R621GR_517CE0_FLAG: [u32; 7] = [0; 7];
pub const R621GR_517CE0_KEY_OFF: u32 = 4;
pub const R621GR_517CE0_NAME_OFF: u32 = 8;
pub const R621GR_517CE0_CALLBACK_OFF: u32 = 0x54;

// ---- sub_421AF0: if 0x7C4CFC: rnd=5474D8()&0x7FFF; counter>7 ? +0x4000 & -10 : abs(-0x4000); call 42E1F0 ----
pub const R621GR_421AF0_GATE_VA: u32 = 0x007C_4CFC;
pub const R621GR_421AF0_GATE: [u32; 7] = [0; 7];
pub const R621GR_421AF0_COUNTER_VA: u32 = 0x005C_ED20;
pub const R621GR_421AF0_COUNTER: [u32; 7] = [0; 7];
pub const R621GR_421AF0_SCALE_VA: u32 = 0x007C_3D00;
pub const R621GR_421AF0_SCALE: [u32; 7] = [100, 100, 100, 100, 100, 97, 97];
pub const R621GR_421AF0_HANDLE_VA: u32 = 0x005C_F0C8;
pub const R621GR_421AF0_HANDLE: [u32; 7] = [6, 6, 6, 6, 6, 0xFFFF_FFFF, 6];
pub const R621GR_421AF0_SCALED: [u32; 7] = [82, 82, 82, 82, 82, 79, 79];
pub const R621GR_421AF0_RAND_MASK: u32 = 0x7FFF;
pub const R621GR_421AF0_RAND_BIAS: i32 = 0x4000;
pub const R621GR_421AF0_COUNTER_CUT: u32 = 7;
pub const R621GR_421AF0_COUNTER_SUB: u32 = 10;
pub const R621GR_421AF0_MULT: u32 = 0x69;
pub const R621GR_421AF0_SHIFT: u32 = 7;
pub const R621GR_421AF0_PUSH: u32 = 0x40;

// ---- sub_4502A0: size = 0x5B0734[idx]; FILE* = *0x5B076C[idx] or 450220; seek end; *a2 = ftell/size ----
pub const R621GR_4502A0_SIZES_VA: u32 = 0x005B_0734;
pub const R621GR_4502A0_SIZES: [u32; 7] = [40, 168, 12, 8880, 172, 108, 336];
pub const R621GR_4502A0_PTRS_VA: u32 = 0x005B_076C;
pub const R621GR_4502A0_PTRS: [u32; 7] = [
    0x0067_9650,
    0x0067_9654,
    0x0067_965C,
    0x0067_9660,
    0x0067_9658,
    0x0067_9664,
    0x0067_9668,
];
pub const R621GR_4502A0_CACHE: [u32; 7] = [
    0x005C_45BE,
    0x005C_45D8,
    0x005C_45F2,
    0x005C_460C,
    0x005C_4626,
    0x005C_45A4,
    0x005C_458A,
];
pub const R621GR_4502A0_SEEK_END: u32 = 2;

// ---- sub_517AA0: memset(a2,0,1000); gate(0x825E94)(a1+4,a1+0x24,"NFS High Stakes",scratch,0,0) ----
pub const R621GR_517AA0_GATE_VA: u32 = 0x0082_5E94;
pub const R621GR_517AA0_GATE: [u32; 7] = [0; 7];
pub const R621GR_517AA0_HANDLE_VA: u32 = 0x0085_35E4;
pub const R621GR_517AA0_HANDLE: [u32; 7] = [0; 7];
pub const R621GR_517AA0_FLAG_VA: u32 = 0x0085_3680;
pub const R621GR_517AA0_FLAG: [u32; 7] = [0; 7];
pub const R621GR_517AA0_TAG_VA: u32 = 0x0059_E9D5;
pub const R621GR_517AA0_TAG: &str = "NFS High Stakes";
pub const R621GR_517AA0_TAG_LEN: usize = 15;
pub const R621GR_517AA0_SCRATCH_BYTES: u32 = 0x3E8;
pub const R621GR_517AA0_ARG_A_OFF: u32 = 4;
pub const R621GR_517AA0_ARG_B_OFF: u32 = 0x24;
pub const R621GR_517AA0_CALLBACK_OFF: u32 = 0x54;

// ---- sub_519240: alloc 16*count+24 (tag 0x59EAC5); count,0; slots (0x7FFE,0) ----
pub const R621GR_519240_TAG_VA: u32 = 0x0059_EAC5;
pub const R621GR_519240_TAG_LEN: [u32; 7] = [0; 7];
pub const R621GR_519240_HEADER: u32 = 24;
pub const R621GR_519240_SLOT: u32 = 16;
pub const R621GR_519240_READY: u32 = 0x7FFE;
pub const R621GR_519240_COUNT_OFF: u32 = 0;
pub const R621GR_519240_FLAG_OFF: u32 = 4;
pub const R621GR_519240_READY_OFF: u32 = 8;
pub const R621GR_519240_NEXT_OFF: u32 = 12;

// ---- sub_522910: clear 10 dwords + 0x86FA88, memset(0x86D508,0,0x2558); mode==3 -> 522780(0/1,6) ----
pub const R621GR_522910_TABLE_VA: u32 = 0x0086_FA60;
pub const R621GR_522910_TABLE: [u32; 10] = [0; 10];
pub const R621GR_522910_EXTRA_VA: u32 = 0x0086_FA88;
pub const R621GR_522910_EXTRA: [u32; 7] = [0; 7];
pub const R621GR_522910_BUF_VA: u32 = 0x0086_D508;
pub const R621GR_522910_BUF_BYTES: u32 = 0x2558;
pub const R621GR_522910_BUF_NONZERO: [u32; 7] = [0; 7];
pub const R621GR_522910_MODE_VA: u32 = 0x007C_4BF4;
pub const R621GR_522910_MODE: [u32; 7] = [0; 7];
pub const R621GR_522910_VALUE_VA: u32 = 0x007C_4CE4;
pub const R621GR_522910_VALUE: [u32; 7] = [0; 7];
pub const R621GR_522910_MODE_REQ: u32 = 3;
pub const R621GR_522910_VALUE_A: u32 = 10;
pub const R621GR_522910_VALUE_B: u32 = 14;
pub const R621GR_522910_PAIR_ARG: u32 = 6;

// ---- sub_523290: if 0x8287C8==0 walk 4000 qwords from 0x877FAC down; else return 0x829058 ----
pub const R621GR_523290_GLOBAL_VA: u32 = 0x0082_9058;
pub const R621GR_523290_GLOBAL: [u64; 7] = [0; 7];
pub const R621GR_523290_ENABLED_VA: u32 = 0x0082_87C8;
pub const R621GR_523290_ENABLED: [u32; 7] = [1; 7];
pub const R621GR_523290_TABLE_VA: u32 = 0x0087_7FAC;
pub const R621GR_523290_COUNT: u32 = 4000;
pub const R621GR_523290_TABLE_NONZERO: [u32; 7] = [0; 7];

// ---- sub_523450: if 0x8287C8!=0 walk 1600 qwords from 0x87B1AC down; else return 0x829058 ----
pub const R621GR_523450_GLOBAL_VA: u32 = 0x0082_9058;
pub const R621GR_523450_GLOBAL: [u64; 7] = [0; 7];
pub const R621GR_523450_ENABLED_VA: u32 = 0x0082_87C8;
pub const R621GR_523450_ENABLED: [u32; 7] = [1; 7];
pub const R621GR_523450_TABLE_VA: u32 = 0x0087_B1AC;
pub const R621GR_523450_COUNT: u32 = 1600;
pub const R621GR_523450_FIRST_LO: [u32; 7] = [
    0x053B_9B00,
    0x02A2_9B00,
    0x02AC_5920,
    0x02A4_9B00,
    0x02A2_9B00,
    0,
    0,
];
pub const R621GR_523450_LAST_HI: [u32; 7] = [
    0x053D_7420,
    0x02A4_70A0,
    0x02AC_59E0,
    0x02A6_7320,
    0x02A4_7320,
    0,
    0,
];
pub const R621GR_523450_INDICES: [&[u16]; 7] = [
    &[0, 276, 852, 904],
    &[0, 275, 852, 903],
    &[1026, 1070],
    &[0, 278, 855, 906],
    &[0, 278, 855, 906],
    &[],
    &[],
];
pub const R621GR_523450_RESULTS: [u64; 7] = [
    0x053D_7420_053B_9B00,
    0x02A4_70A0_02A2_9B00,
    0x02AC_59E0_02AC_5920,
    0x02A6_7320_02A4_9B00,
    0x02A4_7320_02A2_9B00,
    0,
    0,
];

// ---- sub_5492B8: store a1->0x9E6D6C, hook 0x548DAC; 548E2C<0 -> -1; 0x5C397C==0/54F8C0==0 -> -16 ----
pub const R621GR_5492B8_SET_A_VA: u32 = 0x009E_6D6C;
pub const R621GR_5492B8_SET_A: [u32; 7] = [2056; 7];
pub const R621GR_5492B8_HOOK_VA: u32 = 0x005C_39C4;
pub const R621GR_5492B8_HOOK: [u32; 7] = [0x0054_8DAC; 7];
pub const R621GR_5492B8_GATE_VA: u32 = 0x005C_397C;
pub const R621GR_5492B8_GATE: [u32; 7] = [128; 7];
pub const R621GR_5492B8_BYTE_VA: u32 = 0x009E_6D63;
pub const R621GR_5492B8_BYTE: [u8; 7] = [1; 7];
pub const R621GR_5492B8_RET_VA: u32 = 0x009E_6D68;
pub const R621GR_5492B8_RET: [u32; 7] = [0; 7];
pub const R621GR_5492B8_ACQUIRE_BYTES: u32 = 0x8200;
pub const R621GR_5492B8_ACQUIRE_CB: u32 = 0x0054_9118;
pub const R621GR_5492B8_ERR_INIT: i32 = -1;
pub const R621GR_5492B8_ERR_GATE: i32 = -16;

// ---- sub_55B1E0: ctx=[0x9E801C](); 5 candidates (limit ctx+0x2C, ptr ctx+0x30+4*c), mask gate; getenv "VRAMFONTTYPE" ----
pub const R621GR_55B1E0_GETTER_VA: u32 = 0x009E_801C;
pub const R621GR_55B1E0_GETTER: [u32; 7] = [
    0x7129_1130,
    0x734E_1890,
    0x734E_1890,
    0x734E_1890,
    0x734E_1890,
    0x7320_0EA0,
    0x7320_0EA0,
];
pub const R621GR_55B1E0_GETTER_PROLOGUE: [u8; 8] = [0x55, 0x89, 0xE5, 0x53, 0x57, 0x56, 0x83, 0xEC];
pub const R621GR_55B1E0_CAND_VA: u32 = 0x005C_59C8;
pub const R621GR_55B1E0_CAND: [u32; 5] = [8, 7, 1, 2, 6];
pub const R621GR_55B1E0_MASK_VA: u32 = 0x005C_59CC;
pub const R621GR_55B1E0_MASK: [u32; 5] = [0, 0, 1, 1, 0];
pub const R621GR_55B1E0_LIMIT_OFF: u32 = 0x2C;
pub const R621GR_55B1E0_TABLE_OFF: u32 = 0x30;
pub const R621GR_55B1E0_REJECT_BIT: u32 = 4;
pub const R621GR_55B1E0_MASK_FIELD_VA: u32 = 0x005C_59F0;
pub const R621GR_55B1E0_MASK_FIELD: [u32; 7] = [4; 7];
pub const R621GR_55B1E0_ENV_VA: u32 = 0x005A_A79C;
pub const R621GR_55B1E0_ENV: &str = "VRAMFONTTYPE";
pub const R621GR_55B1E0_LOOP_LIMIT: u32 = 0x28;

// ---- sub_4081D0: entity=0x681DD4[0]; count 0x681DD8; field +0x298; dispatch if first byte !=5; +0x330 pre-call ----
pub const R621GR_4081D0_ARRAY_VA: u32 = 0x0068_1DD4;
pub const R621GR_4081D0_ARRAY0: [u32; 7] = [0; 7];
pub const R621GR_4081D0_COUNT_VA: u32 = 0x0068_1DD8;
pub const R621GR_4081D0_COUNT: [u32; 7] = [0; 7];
pub const R621GR_4081D0_FIELD_RESULT: u32 = 0x298;
pub const R621GR_4081D0_FIELD_PRE: u32 = 0x330;
pub const R621GR_4081D0_PARAM_FIELD: u32 = 0x10;
pub const R621GR_4081D0_DISPATCH_BYTE: u8 = 5;
pub const R621GR_4081D0_STACK_LIMIT: u32 = 100;

// ---- sub_525BE0: table 0x87EE6C[low]; high==1 -> rand%100<=70 ? 1 : 10+(bit&1); high==8 -> 8+(bit&1); else high ----
pub const R621GR_525BE0_TABLE_VA: u32 = 0x0087_EE6C;
pub const R621GR_525BE0_TABLE: [u32; 64] = [0; 64];
pub const R621GR_525BE0_DIVISOR: u32 = 100;
pub const R621GR_525BE0_THRESHOLD: u32 = 0x46;
pub const R621GR_525BE0_LOW_SLOT: u32 = 1;
pub const R621GR_525BE0_ALT_BASE: u32 = 10;
pub const R621GR_525BE0_HIGH_SPECIAL: u32 = 8;
pub const R621GR_525BE0_SPECIAL_BIAS: u32 = 7;
pub const R621GR_525BE0_CHANNEL: u32 = 4;

#[cfg(test)]
mod tests {
    use super::*;

    fn r621gr_fnv64(data: &[u8]) -> u64 {
        let mut h: u64 = 0xCBF2_9CE4_8422_2325;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    fn r621gr_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
        let end = off.checked_add(5)?;
        if code.get(off..end)?.first() != Some(&0xE8) {
            return None;
        }
        let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
        Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
    }

    fn r621gr_find(code: &[u8], pat: &[u8]) -> usize {
        code.windows(pat.len())
            .position(|w| w == pat)
            .unwrap_or_else(|| panic!("pattern {:02X?} not found", pat))
    }

    #[test]
    fn r621gr_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(R621GR_NAMES.len(), 14);
        assert_eq!(R621GR_EAS.len(), 14);
        assert_eq!(R621GR_SIZES.len(), 14);
        assert_eq!(R621GR_CODE_SHA256.len(), 14);
        assert_eq!(R621GR_CODE_FNV64.len(), 14);
        assert_eq!(R621GR_CODE.len(), 14);
        assert_eq!(R621GR_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R621GR_CODE[i].len(),
                R621GR_SIZES[i] as usize,
                "{}",
                R621GR_NAMES[i]
            );
            assert_eq!(
                r621gr_fnv64(R621GR_CODE[i]),
                R621GR_CODE_FNV64[i],
                "{}",
                R621GR_NAMES[i]
            );
            assert_eq!(R621GR_CODE_SHA256[i].len(), 64);
            for &(off, target) in R621GR_DIRECT_CALLS[i] {
                assert_eq!(
                    r621gr_call_target(R621GR_CODE[i], R621GR_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R621GR_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 29);
        assert_eq!(R621GR_EAS[0], 0x0047_22D0);
        assert_eq!(R621GR_SIZES[0], 131);
        assert_eq!(R621GR_EAS[13], 0x0052_5BE0);
        assert_eq!(R621GR_SIZES[13], 133);
        assert_eq!(R621GR_SIZES.iter().map(|&s| s as u32).sum::<u32>(), 1848);
        assert_eq!(R621GR_SIZES.iter().filter(|&&s| s == 131).count(), 3);
        assert_eq!(R621GR_SIZES.iter().filter(|&&s| s == 132).count(), 8);
        assert_eq!(R621GR_SIZES.iter().filter(|&&s| s == 133).count(), 3);
        assert_eq!(
            R621GR_CODE_SHA256[0],
            "e3aa528194e294ef27566f19e53879a3fe3a484fd433857197426c79e4667d2a"
        );
        assert_eq!(R621GR_CODE_FNV64[0], 0xE0A2A0F513F8064E);
        assert_eq!(
            R621GR_CODE_SHA256[13],
            "00452711044a70fb87935a01fb0f513cfa4f1271ab4aea52e82a8c4a433c77b0"
        );
        assert_eq!(R621GR_CODE_FNV64[13], 0xA5143846B5EFE671);
    }

    #[test]
    fn r621gr_4722d0_extracts_status_255_and_sorts_into_new_list() {
        assert_eq!(R621GR_4722D0_HEAD_VA, 0x0068_A224);
        assert_eq!(
            R621GR_4722D0_HEAD,
            [
                0x052E_F880,
                0x0295_F880,
                0x02A0_F880,
                0x0297_F880,
                0x0295_F880,
                0x0295_F880,
                0x028D_F880
            ]
        );
        assert_eq!(R621GR_4722D0_NODES, [23u32; 7]);
        assert_eq!(
            R621GR_4722D0_LAST_NODE,
            [
                0x052F_48B0,
                0x0296_48B0,
                0x02A1_48B0,
                0x0298_48B0,
                0x0296_48B0,
                0x0296_48B0,
                0x028E_48B0
            ]
        );
        assert_eq!(R621GR_4722D0_LAST_INDEX, [22u8; 7]);
        assert_eq!(R621GR_4722D0_STATUS_OFF, 0x380);
        assert_eq!(R621GR_4722D0_EXTRACT_MARK, 255);
        assert_eq!(R621GR_4722D0_NAME_OFF, 16);
        assert_eq!(R621GR_4722D0_STATUSES.len(), 23);
        assert_eq!(R621GR_4722D0_STATUSES[0], 1);
        assert_eq!(R621GR_4722D0_STATUSES[22], 255);
        assert_eq!(
            R621GR_4722D0_STATUSES.iter().filter(|&&s| s == 255).count(),
            1
        );
        assert_eq!(
            R621GR_4722D0_STATUSES.iter().filter(|&&s| s != 255).count(),
            22
        );
        assert_eq!(R621GR_4722D0_FIRST_NAME, "BMW M5");
        assert_eq!(R621GR_4722D0_LAST_NAME, "Knockout");

        fn extract(list: Vec<(&'static str, u32)>) -> (Vec<&'static str>, Vec<&'static str>) {
            let mut kept = Vec::new();
            let mut extracted: Vec<&'static str> = Vec::new();
            for (name, status) in list {
                if status == 255 {
                    let pos = extracted
                        .iter()
                        .position(|&n| n > name)
                        .unwrap_or(extracted.len());
                    extracted.insert(pos, name);
                } else {
                    kept.push(name);
                }
            }
            (kept, extracted)
        }
        let (kept, extracted) = extract(vec![
            ("delta", 1),
            ("alpha", 255),
            ("charlie", 2),
            ("echo", 255),
            ("bravo", 1),
        ]);
        assert_eq!(kept, vec!["delta", "charlie", "bravo"]);
        assert_eq!(extracted, vec!["alpha", "echo"]);

        assert_eq!(
            r621gr_find(
                R621GR_CODE[0],
                &[0x81, 0xB8, 0x80, 0x03, 0x00, 0x00, 0xFF, 0x00, 0x00, 0x00]
            ),
            0x2C
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[0], &[0xA1, 0x24, 0xA2, 0x68, 0x00]),
            0x0B
        );
    }

    #[test]
    fn r621gr_507f70_upper_folds_ascii_lower_and_0xe0_0xff() {
        assert_eq!(R621GR_507F70_MINUS, 0x2D);
        assert_eq!(
            (R621GR_507F70_DIGIT_LO, R621GR_507F70_DIGIT_HI),
            (0x30, 0x39)
        );
        assert_eq!(
            (R621GR_507F70_UPPER_LO, R621GR_507F70_UPPER_HI),
            (0x41, 0x5A)
        );
        assert_eq!(
            (R621GR_507F70_LOWER_LO, R621GR_507F70_LOWER_HI),
            (0x61, 0x7A)
        );
        assert_eq!(
            (R621GR_507F70_LATIN1_LO, R621GR_507F70_LATIN1_HI),
            (0xC0, 0xDF)
        );
        assert_eq!(R621GR_507F70_EXT_LO, 0xE0);
        assert_eq!(R621GR_507F70_FOLD, 0x20);

        fn fold(c: u8) -> u8 {
            if c == 0x2D
                || (0x30..=0x39).contains(&c)
                || (0x41..=0x5A).contains(&c)
                || (0xC0..=0xDF).contains(&c)
            {
                c
            } else if (0x61..=0x7A).contains(&c) || c >= 0xE0 {
                c.wrapping_sub(0x20)
            } else {
                c
            }
        }
        assert_eq!(fold(b'-'), b'-');
        assert_eq!(fold(b'0'), b'0');
        assert_eq!(fold(b'9'), b'9');
        assert_eq!(fold(b'A'), b'A');
        assert_eq!(fold(b'Z'), b'Z');
        assert_eq!(fold(b'a'), b'A');
        assert_eq!(fold(b'z'), b'Z');
        assert_eq!(fold(0xC0), 0xC0);
        assert_eq!(fold(0xDF), 0xDF);
        assert_eq!(fold(0xE0), 0xC0);
        assert_eq!(fold(0xFF), 0xDF);
        assert_eq!(fold(b'['), b'[');
        assert_eq!(fold(b'`'), b'`');
        assert_eq!(fold(0xBF), 0xBF);
        for c in 0u8..=255 {
            let expected = if c == 0x2D
                || (0x30..=0x39).contains(&c)
                || (0x41..=0x5A).contains(&c)
                || (0xC0..=0xDF).contains(&c)
            {
                c
            } else if (0x61..=0x7A).contains(&c) || c >= 0xE0 {
                c - 0x20
            } else {
                c
            };
            assert_eq!(fold(c), expected, "byte {c:#04X}");
        }

        assert_eq!(r621gr_find(R621GR_CODE[1], &[0x80, 0x7D, 0xFC, 0x2D]), 0x09);
        assert_eq!(r621gr_find(R621GR_CODE[1], &[0x83, 0xF8, 0x30]), 0x18);
        assert_eq!(r621gr_find(R621GR_CODE[1], &[0x83, 0xF8, 0x39]), 0x22);
        assert_eq!(r621gr_find(R621GR_CODE[1], &[0x83, 0xF8, 0x41]), 0x2C);
        assert_eq!(r621gr_find(R621GR_CODE[1], &[0x83, 0xF8, 0x5A]), 0x36);
        assert_eq!(r621gr_find(R621GR_CODE[1], &[0x83, 0xF8, 0x61]), 0x40);
        assert_eq!(r621gr_find(R621GR_CODE[1], &[0x83, 0xF8, 0x7A]), 0x4A);
        assert_eq!(
            r621gr_find(R621GR_CODE[1], &[0x3D, 0xC0, 0x00, 0x00, 0x00]),
            0x54
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[1], &[0x3D, 0xDF, 0x00, 0x00, 0x00]),
            0x60
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[1], &[0x3D, 0xE0, 0x00, 0x00, 0x00]),
            0x6C
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[1], &[0x8A, 0x45, 0xFC, 0x2C, 0x20]),
            0x73
        );
    }

    #[test]
    fn r621gr_517ce0_gate_installs_name_and_calls_optional_callback() {
        assert_eq!(R621GR_517CE0_GATE_VA, 0x0082_5EB0);
        assert_eq!(R621GR_517CE0_GATE, [0u32; 7]);
        assert_eq!(R621GR_517CE0_HANDLE_VA, 0x0085_35E8);
        assert_eq!(R621GR_517CE0_HANDLE, [0u32; 7]);
        assert_eq!(R621GR_517CE0_NAME_VA, 0x0085_363C);
        assert_eq!(R621GR_517CE0_NAME_LEN, [0u32; 7]);
        assert_eq!(R621GR_517CE0_FLAG_VA, 0x0085_3684);
        assert_eq!(R621GR_517CE0_FLAG, [0u32; 7]);
        assert_eq!(R621GR_517CE0_KEY_OFF, 4);
        assert_eq!(R621GR_517CE0_NAME_OFF, 8);
        assert_eq!(R621GR_517CE0_CALLBACK_OFF, 0x54);

        let src = b"Camera\0tail";
        let mut dst = [0xAAu8; 16];
        let n = src.iter().position(|&b| b == 0).unwrap() + 1;
        dst[..n].copy_from_slice(&src[..n]);
        assert_eq!(n, 7);
        assert_eq!(&dst[..7], b"Camera\0");
        assert_eq!(dst[7], 0xAA);
        let odd = b"Cam\0XY";
        let n_odd = odd.iter().position(|&b| b == 0).unwrap() + 1;
        assert_eq!(n_odd, 4);

        fn run(
            gate_ret: i32,
            key: u32,
            name: &str,
            cb: Option<i32>,
            obj: u32,
            handle: &mut u32,
            flag: &mut u32,
            stored: &mut String,
        ) -> i32 {
            let mut result = obj as i32;
            if gate_ret == 0 {
                *handle = key;
                *stored = name.to_string();
                *flag = 1;
            }
            if let Some(v) = cb {
                result = v;
            }
            result
        }
        let (mut handle, mut flag, mut stored) = (0u32, 0u32, String::new());
        let ret = run(
            0,
            0x77,
            "Camera",
            Some(0x66),
            0x20,
            &mut handle,
            &mut flag,
            &mut stored,
        );
        assert_eq!((handle, flag, stored.as_str()), (0x77, 1, "Camera"));
        assert_eq!(ret, 0x66);
        let (mut handle, mut flag, mut stored) = (0u32, 0u32, String::new());
        let ret = run(
            9,
            0x77,
            "Camera",
            Some(0x66),
            0x20,
            &mut handle,
            &mut flag,
            &mut stored,
        );
        assert_eq!((handle, flag, stored.as_str()), (0, 0, ""));
        assert_eq!(ret, 0x66);
        let (mut handle, mut flag, mut stored) = (0u32, 0u32, String::new());
        let ret = run(
            9,
            0x77,
            "Camera",
            None,
            0x20,
            &mut handle,
            &mut flag,
            &mut stored,
        );
        assert_eq!((handle, flag, stored.as_str()), (0, 0, ""));
        assert_eq!(ret, 0x20);

        assert_eq!(
            r621gr_find(R621GR_CODE[2], &[0xFF, 0x15, 0xB0, 0x5E, 0x82, 0x00]),
            0x1B
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[2], &[0xA3, 0xE8, 0x35, 0x85, 0x00]),
            0x33
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[2], &[0xBF, 0x3C, 0x36, 0x85, 0x00]),
            0x3B
        );
        assert_eq!(
            r621gr_find(
                R621GR_CODE[2],
                &[0xC7, 0x05, 0x84, 0x36, 0x85, 0x00, 0x01, 0x00, 0x00, 0x00]
            ),
            0x5D
        );
        assert_eq!(r621gr_find(R621GR_CODE[2], &[0xFF, 0x56, 0x54]), 0x78);
    }

    #[test]
    fn r621gr_421af0_gate_counter_random_mask_and_dispatch() {
        assert_eq!(R621GR_421AF0_GATE_VA, 0x007C_4CFC);
        assert_eq!(R621GR_421AF0_GATE, [0u32; 7]);
        assert_eq!(R621GR_421AF0_COUNTER_VA, 0x005C_ED20);
        assert_eq!(R621GR_421AF0_COUNTER, [0u32; 7]);
        assert_eq!(R621GR_421AF0_SCALE_VA, 0x007C_3D00);
        assert_eq!(R621GR_421AF0_SCALE, [100, 100, 100, 100, 100, 97, 97]);
        assert_eq!(R621GR_421AF0_HANDLE_VA, 0x005C_F0C8);
        assert_eq!(R621GR_421AF0_HANDLE, [6, 6, 6, 6, 6, 0xFFFF_FFFF, 6]);
        for i in 0..7 {
            let scaled =
                R621GR_421AF0_SCALE[i].wrapping_mul(R621GR_421AF0_MULT) >> R621GR_421AF0_SHIFT;
            assert_eq!(scaled, R621GR_421AF0_SCALED[i]);
        }
        assert_eq!(R621GR_421AF0_RAND_MASK, 0x7FFF);
        assert_eq!(R621GR_421AF0_RAND_BIAS, 0x4000);
        assert_eq!(R621GR_421AF0_COUNTER_CUT, 7);
        assert_eq!(R621GR_421AF0_COUNTER_SUB, 10);
        assert_eq!(R621GR_421AF0_PUSH, 0x40);

        fn step(gate: bool, counter: i32, rnd: i32, scale: u32) -> Option<(i32, i32, u32)> {
            if !gate {
                return None;
            }
            let v = rnd & 0x7FFF;
            let (val, new_counter) = if counter > 7 {
                (v + 0x4000, counter - 10)
            } else {
                ((v - 0x4000).abs(), counter)
            };
            let scaled = scale.wrapping_mul(0x69) >> 7;
            Some((val, new_counter, scaled))
        }
        assert_eq!(step(false, 9, 0x1234, 100), None);
        assert_eq!(step(true, 9, 0x1234, 100), Some((0x1234 + 0x4000, -1, 82)));
        assert_eq!(step(true, 7, 0x1234, 100), Some((0x4000 - 0x1234, 7, 82)));
        assert_eq!(step(true, 0, 0x7FFF, 97), Some((0x3FFF, 0, 79)));
        assert_eq!(step(true, 0, 0x0000, 97), Some((0x4000, 0, 79)));
        assert_eq!(step(true, 8, 0x0000, 100), Some((0x4000, -2, 82)));

        assert_eq!(
            r621gr_find(R621GR_CODE[3], &[0x83, 0x3D, 0xFC, 0x4C, 0x7C, 0x00, 0x00]),
            0x09
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[3], &[0xE8, 0xD1, 0x59, 0x12, 0x00]),
            0x12
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[3], &[0x25, 0xFF, 0x7F, 0x00, 0x00]),
            0x17
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[3], &[0x8B, 0x0D, 0x20, 0xED, 0x5C, 0x00]),
            0x1F
        );
        assert_eq!(r621gr_find(R621GR_CODE[3], &[0x83, 0xF9, 0x07]), 0x25);
        assert_eq!(
            r621gr_find(R621GR_CODE[3], &[0x05, 0x00, 0x40, 0x00, 0x00]),
            0x2D
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[3], &[0x2D, 0x00, 0x40, 0x00, 0x00]),
            0x43
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[3], &[0x6B, 0x0D, 0x00, 0x3D, 0x7C, 0x00, 0x69]),
            0x5E
        );
        assert_eq!(r621gr_find(R621GR_CODE[3], &[0xC1, 0xF9, 0x07]), 0x65);
        assert_eq!(r621gr_find(R621GR_CODE[3], &[0x6A, 0x40]), 0x68);
        assert_eq!(
            r621gr_find(R621GR_CODE[3], &[0xA1, 0xC8, 0xF0, 0x5C, 0x00]),
            0x73
        );
    }

    #[test]
    fn r621gr_4502a0_entry_sizes_seek_end_and_ftell_division() {
        assert_eq!(R621GR_4502A0_SIZES_VA, 0x005B_0734);
        assert_eq!(R621GR_4502A0_SIZES, [40, 168, 12, 8880, 172, 108, 336]);
        assert_eq!(R621GR_4502A0_PTRS_VA, 0x005B_076C);
        assert_eq!(
            R621GR_4502A0_PTRS,
            [
                0x0067_9650,
                0x0067_9654,
                0x0067_965C,
                0x0067_9660,
                0x0067_9658,
                0x0067_9664,
                0x0067_9668
            ]
        );
        assert_eq!(
            R621GR_4502A0_CACHE,
            [
                0x005C_45BE,
                0x005C_45D8,
                0x005C_45F2,
                0x005C_460C,
                0x005C_4626,
                0x005C_45A4,
                0x005C_458A
            ]
        );
        assert!(R621GR_4502A0_CACHE.iter().all(|&v| v != 0));
        assert_eq!(R621GR_4502A0_SEEK_END, 2);

        fn count(idx: usize, ftell: i32, resolved_nonzero: bool) -> Option<i32> {
            if !resolved_nonzero {
                return None;
            }
            Some(ftell / R621GR_4502A0_SIZES[idx] as i32)
        }
        for idx in 0..7 {
            let size = R621GR_4502A0_SIZES[idx] as i32;
            let ftell = size * (idx as i32 + 2);
            assert_eq!(count(idx, ftell, true), Some(idx as i32 + 2));
            assert_eq!(count(idx, ftell, false), None);
        }
        assert_eq!(count(0, 1000, true), Some(25));

        assert_eq!(
            r621gr_find(R621GR_CODE[4], &[0x8B, 0x04, 0x85, 0x34, 0x07, 0x5B, 0x00]),
            0x10
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[4], &[0x8B, 0x04, 0x85, 0x6C, 0x07, 0x5B, 0x00]),
            0x1D
        );
        assert_eq!(r621gr_find(R621GR_CODE[4], &[0x83, 0x38, 0x00]), 0x24);
        assert_eq!(
            r621gr_find(R621GR_CODE[4], &[0xE8, 0x41, 0xFF, 0xFF, 0xFF]),
            0x3A
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[4], &[0xBB, 0x02, 0x00, 0x00, 0x00]),
            0x52
        );
        assert_eq!(r621gr_find(R621GR_CODE[4], &[0x31, 0xD2]), 0x57);
        assert_eq!(
            r621gr_find(R621GR_CODE[4], &[0xE8, 0x9A, 0x7B, 0x0F, 0x00]),
            0x59
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[4], &[0xE8, 0x4A, 0xCD, 0x0F, 0x00]),
            0x61
        );
        assert_eq!(r621gr_find(R621GR_CODE[4], &[0xF7, 0x7D, 0xF8]), 0x72);
        assert_eq!(
            r621gr_find(R621GR_CODE[4], &[0xB8, 0x01, 0x00, 0x00, 0x00]),
            0x7A
        );
    }

    #[test]
    fn r621gr_517aa0_memset_gate_and_handle_flag_on_zero_result() {
        assert_eq!(R621GR_517AA0_GATE_VA, 0x0082_5E94);
        assert_eq!(R621GR_517AA0_GATE, [0u32; 7]);
        assert_eq!(R621GR_517AA0_HANDLE_VA, 0x0085_35E4);
        assert_eq!(R621GR_517AA0_HANDLE, [0u32; 7]);
        assert_eq!(R621GR_517AA0_FLAG_VA, 0x0085_3680);
        assert_eq!(R621GR_517AA0_FLAG, [0u32; 7]);
        assert_eq!(R621GR_517AA0_TAG_VA, 0x0059_E9D5);
        assert_eq!(R621GR_517AA0_TAG, "NFS High Stakes");
        assert_eq!(R621GR_517AA0_TAG.len(), R621GR_517AA0_TAG_LEN);
        assert_eq!(R621GR_517AA0_SCRATCH_BYTES, 1000);
        assert_eq!(R621GR_517AA0_ARG_A_OFF, 4);
        assert_eq!(R621GR_517AA0_ARG_B_OFF, 0x24);
        assert_eq!(R621GR_517AA0_CALLBACK_OFF, 0x54);

        let mut scratch = vec![0xAAu8; 1000];
        scratch.fill(0);
        assert_eq!(scratch.iter().filter(|&&b| b != 0).count(), 0);

        fn run(
            gate_ret: i32,
            scratch0: u32,
            cb: Option<i32>,
            obj: u32,
            handle: &mut u32,
            flag: &mut u32,
            log: &mut Vec<&'static str>,
        ) -> u32 {
            log.push("memset");
            log.push("gate");
            let mut result = obj;
            if let Some(v) = cb {
                log.push("cb");
                result = v as u32;
            }
            if gate_ret == 0 {
                *handle = scratch0;
                *flag = 1;
                return scratch0;
            }
            result
        }
        let (mut handle, mut flag, mut log) = (0u32, 0u32, Vec::new());
        let ret = run(0, 0x77, Some(0x66), 0x20, &mut handle, &mut flag, &mut log);
        assert_eq!((handle, flag), (0x77, 1));
        assert_eq!(ret, 0x77);
        assert_eq!(log, vec!["memset", "gate", "cb"]);
        let (mut handle, mut flag, mut log) = (0u32, 0u32, Vec::new());
        let ret = run(9, 0x77, Some(0x66), 0x20, &mut handle, &mut flag, &mut log);
        assert_eq!((handle, flag), (0, 0));
        assert_eq!(ret, 0x66);
        let (mut handle, mut flag, mut log) = (0u32, 0u32, Vec::new());
        let ret = run(9, 0x77, None, 0x20, &mut handle, &mut flag, &mut log);
        assert_eq!((handle, flag), (0, 0));
        assert_eq!(ret, 0x20);

        assert_eq!(
            r621gr_find(R621GR_CODE[5], &[0xBB, 0xE8, 0x03, 0x00, 0x00]),
            0x14
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[5], &[0xE8, 0x4C, 0xF1, 0x02, 0x00]),
            0x1F
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[5], &[0x68, 0xD5, 0xE9, 0x59, 0x00]),
            0x32
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[5], &[0xFF, 0x15, 0x94, 0x5E, 0x82, 0x00]),
            0x42
        );
        assert_eq!(r621gr_find(R621GR_CODE[5], &[0xFF, 0x51, 0x54]), 0x5F);
        assert_eq!(
            r621gr_find(R621GR_CODE[5], &[0xA3, 0xE4, 0x35, 0x85, 0x00]),
            0x6E
        );
        assert_eq!(
            r621gr_find(
                R621GR_CODE[5],
                &[0xC7, 0x05, 0x80, 0x36, 0x85, 0x00, 0x01, 0x00, 0x00, 0x00]
            ),
            0x73
        );
    }

    #[test]
    fn r621gr_519240_allocates_header_and_ready_slots() {
        assert_eq!(R621GR_519240_TAG_VA, 0x0059_EAC5);
        assert_eq!(R621GR_519240_TAG_LEN, [0u32; 7]);
        assert_eq!(R621GR_519240_HEADER, 24);
        assert_eq!(R621GR_519240_SLOT, 16);
        assert_eq!(R621GR_519240_READY, 32766);
        assert_eq!(R621GR_519240_COUNT_OFF, 0);
        assert_eq!(R621GR_519240_FLAG_OFF, 4);
        assert_eq!(R621GR_519240_READY_OFF, 8);
        assert_eq!(R621GR_519240_NEXT_OFF, 12);

        fn init(count: u32) -> Vec<u32> {
            let bytes = 16 * count + 24;
            let mut out = vec![0u32; (bytes / 4) as usize];
            out[0] = count;
            out[1] = 0;
            for i in 0..count as usize {
                out[2 + 4 * i] = 0x7FFE;
                out[3 + 4 * i] = 0;
            }
            out
        }
        assert_eq!(init(0).len() * 4, 24);
        let three = init(3);
        assert_eq!(three.len() * 4, 72);
        assert_eq!((three[0], three[1]), (3, 0));
        for i in 0..3 {
            assert_eq!(three[2 + 4 * i], 0x7FFE);
            assert_eq!(three[3 + 4 * i], 0);
        }
        assert_eq!(init(7).len() * 4, 136);
        assert_eq!(24 + 16 * 7, 136);

        assert_eq!(
            r621gr_find(R621GR_CODE[6], &[0xB8, 0xC5, 0xEA, 0x59, 0x00]),
            0x10
        );
        assert_eq!(r621gr_find(R621GR_CODE[6], &[0xC1, 0xE2, 0x04]), 0x15);
        assert_eq!(r621gr_find(R621GR_CODE[6], &[0x83, 0xC2, 0x18]), 0x1A);
        assert_eq!(
            r621gr_find(R621GR_CODE[6], &[0xE8, 0x2E, 0xC7, 0x02, 0x00]),
            0x1D
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[6], &[0xC7, 0x40, 0x08, 0xFE, 0x7F, 0x00, 0x00]),
            0x57
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[6], &[0xC7, 0x40, 0x0C, 0x00, 0x00, 0x00, 0x00]),
            0x67
        );
    }

    #[test]
    fn r621gr_522910_zeroes_state_and_chooses_mode3_value_branch() {
        assert_eq!(R621GR_522910_TABLE_VA, 0x0086_FA60);
        assert_eq!(R621GR_522910_TABLE, [0u32; 10]);
        assert_eq!(R621GR_522910_EXTRA_VA, 0x0086_FA88);
        assert_eq!(R621GR_522910_EXTRA, [0u32; 7]);
        assert_eq!(R621GR_522910_BUF_VA, 0x0086_D508);
        assert_eq!(R621GR_522910_BUF_BYTES, 9560);
        assert_eq!(R621GR_522910_BUF_NONZERO, [0u32; 7]);
        assert_eq!(R621GR_522910_MODE_VA, 0x007C_4BF4);
        assert_eq!(R621GR_522910_MODE, [0u32; 7]);
        assert_eq!(R621GR_522910_VALUE_VA, 0x007C_4CE4);
        assert_eq!(R621GR_522910_VALUE, [0u32; 7]);
        assert_eq!(R621GR_522910_MODE_REQ, 3);
        assert_eq!((R621GR_522910_VALUE_A, R621GR_522910_VALUE_B), (10, 14));
        assert_eq!(R621GR_522910_PAIR_ARG, 6);

        fn run(mode: u32, value: u32, log: &mut Vec<&'static str>) -> bool {
            log.push("clear10");
            log.push("extra0");
            log.push("memset9560");
            let mut called = false;
            if mode == 3 {
                let arg = if value == 10 || value == 14 { 0 } else { 1 };
                log.push(if arg == 0 {
                    "522780(0,6)"
                } else {
                    "522780(1,6)"
                });
                called = true;
            }
            log.push("5224d0");
            called
        }
        let mut log = Vec::new();
        assert!(!run(0, 0, &mut log));
        assert_eq!(log, vec!["clear10", "extra0", "memset9560", "5224d0"]);
        for &(value, expect_zero) in &[
            (10u32, true),
            (14, true),
            (9, false),
            (11, false),
            (13, false),
            (15, false),
            (u32::MAX, false),
        ] {
            let mut log = Vec::new();
            assert!(run(3, value, &mut log));
            assert_eq!(
                log.contains(if expect_zero {
                    &"522780(0,6)"
                } else {
                    &"522780(1,6)"
                }),
                true
            );
        }

        assert_eq!(r621gr_find(R621GR_CODE[7], &[0x83, 0x7D, 0xFC, 0x0A]), 0x16);
        assert_eq!(
            r621gr_find(R621GR_CODE[7], &[0xBA, 0x58, 0x25, 0x00, 0x00]),
            0x2A
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[7], &[0xB8, 0x08, 0xD5, 0x86, 0x00]),
            0x31
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[7], &[0xE8, 0x3B, 0x53, 0x02, 0x00]),
            0x3C
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[7], &[0x83, 0x3D, 0xF4, 0x4B, 0x7C, 0x00, 0x03]),
            0x41
        );
        assert_eq!(r621gr_find(R621GR_CODE[7], &[0x83, 0xF8, 0x0A]), 0x4F);
        assert_eq!(r621gr_find(R621GR_CODE[7], &[0x83, 0xF8, 0x0E]), 0x56);
        assert_eq!(
            r621gr_find(R621GR_CODE[7], &[0xE8, 0x09, 0xFE, 0xFF, 0xFF]),
            0x62
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[7], &[0xE8, 0xF8, 0xFD, 0xFF, 0xFF]),
            0x73
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[7], &[0xE8, 0x43, 0xFB, 0xFF, 0xFF]),
            0x78
        );
    }

    #[test]
    fn r621gr_523290_enabled_skips_4000_entry_walk_and_returns_global() {
        assert_eq!(R621GR_523290_GLOBAL_VA, 0x0082_9058);
        assert_eq!(R621GR_523290_GLOBAL, [0u64; 7]);
        assert_eq!(R621GR_523290_ENABLED_VA, 0x0082_87C8);
        assert_eq!(R621GR_523290_ENABLED, [1u32; 7]);
        assert_eq!(R621GR_523290_TABLE_VA, 0x0087_7FAC);
        assert_eq!(R621GR_523290_COUNT, 4000);
        assert_eq!(R621GR_523290_TABLE_NONZERO, [0u32; 7]);

        fn walk(pairs: &[(u32, u32)], limit: usize) -> u64 {
            let mut lo = 0u32;
            let mut hi = 0u32;
            for &(a, b) in pairs.iter().take(limit) {
                if a != 0 {
                    if lo == 0 {
                        lo = a;
                    }
                    hi = b;
                }
            }
            ((hi as u64) << 32) | lo as u64
        }
        let mut pairs = vec![(0u32, 0u32); 4001];
        pairs[1599] = (0x11, 0x12);
        pairs[1600] = (0x21, 0x22);
        pairs[3999] = (0x31, 0x32);
        pairs[4000] = (0x41, 0x42);
        assert_eq!(walk(&pairs, 4000), 0x0000_0032_0000_0011);
        for i in 0..7 {
            let ret = if R621GR_523290_ENABLED[i] != 0 {
                R621GR_523290_GLOBAL[i]
            } else {
                walk(&pairs, 4000)
            };
            assert_eq!(ret, 0);
        }

        assert_eq!(
            r621gr_find(R621GR_CODE[8], &[0xBE, 0x58, 0x90, 0x82, 0x00]),
            0x0E
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[8], &[0x8B, 0x0D, 0xC8, 0x87, 0x82, 0x00]),
            0x15
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[8], &[0xC7, 0x45, 0xF8, 0xAC, 0x7F, 0x87, 0x00]),
            0x22
        );
        assert_eq!(r621gr_find(R621GR_CODE[8], &[0x83, 0x6D, 0xF8, 0x08]), 0x4F);
        assert_eq!(
            r621gr_find(R621GR_CODE[8], &[0x81, 0x7D, 0xFC, 0xA0, 0x0F, 0x00, 0x00]),
            0x53
        );
    }

    #[test]
    fn r621gr_523450_walks_1600_entries_and_chains_nonzero_pairs() {
        assert_eq!(R621GR_523450_GLOBAL_VA, 0x0082_9058);
        assert_eq!(R621GR_523450_GLOBAL, [0u64; 7]);
        assert_eq!(R621GR_523450_ENABLED_VA, 0x0082_87C8);
        assert_eq!(R621GR_523450_ENABLED, [1u32; 7]);
        assert_eq!(R621GR_523450_TABLE_VA, 0x0087_B1AC);
        assert_eq!(R621GR_523450_COUNT, 1600);
        assert_eq!(R621GR_523450_INDICES[0], &[0, 276, 852, 904]);
        assert_eq!(R621GR_523450_INDICES[1], &[0, 275, 852, 903]);
        assert_eq!(R621GR_523450_INDICES[2], &[1026, 1070]);
        assert_eq!(R621GR_523450_INDICES[5], &[] as &[u16]);
        assert_eq!(R621GR_523450_INDICES[6], &[] as &[u16]);
        assert_eq!(
            R621GR_523450_RESULTS,
            [
                0x053D_7420_053B_9B00,
                0x02A4_70A0_02A2_9B00,
                0x02AC_59E0_02AC_5920,
                0x02A6_7320_02A4_9B00,
                0x02A4_7320_02A2_9B00,
                0,
                0
            ]
        );
        for i in 0..7 {
            let nonempty = !R621GR_523450_INDICES[i].is_empty();
            assert_eq!(R621GR_523450_RESULTS[i] != 0, nonempty);
            if nonempty {
                assert_eq!(R621GR_523450_RESULTS[i] as u32, R621GR_523450_FIRST_LO[i]);
                assert_eq!(
                    (R621GR_523450_RESULTS[i] >> 32) as u32,
                    R621GR_523450_LAST_HI[i]
                );
            }
        }

        fn walk(pairs: &[(u32, u32)], limit: usize) -> u64 {
            let mut lo = 0u32;
            let mut hi = 0u32;
            for &(a, b) in pairs.iter().take(limit) {
                if a != 0 {
                    if lo == 0 {
                        lo = a;
                    }
                    hi = b;
                }
            }
            ((hi as u64) << 32) | lo as u64
        }
        let mut pairs = vec![(0u32, 0u32); 1601];
        pairs[0] = (0x11, 0x12);
        pairs[1599] = (0x31, 0x32);
        pairs[1600] = (0x41, 0x42);
        assert_eq!(walk(&pairs, 1600), 0x0000_0032_0000_0011);
        assert_eq!(walk(&pairs[..1600], 1600), 0x0000_0032_0000_0011);

        assert_eq!(
            r621gr_find(R621GR_CODE[12], &[0xBE, 0x58, 0x90, 0x82, 0x00]),
            0x0E
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[12], &[0x83, 0x3D, 0xC8, 0x87, 0x82, 0x00, 0x00]),
            0x15
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[12], &[0xC7, 0x45, 0xF8, 0xAC, 0xB1, 0x87, 0x00]),
            0x23
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[12], &[0x83, 0x6D, 0xF8, 0x08]),
            0x48
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[12], &[0x81, 0x7D, 0xFC, 0x40, 0x06, 0x00, 0x00]),
            0x4C
        );
    }

    #[test]
    fn r621gr_5492b8_error_priority_and_acquire_pump_loop() {
        assert_eq!(R621GR_5492B8_SET_A_VA, 0x009E_6D6C);
        assert_eq!(R621GR_5492B8_SET_A, [2056u32; 7]);
        assert_eq!(R621GR_5492B8_HOOK_VA, 0x005C_39C4);
        assert_eq!(R621GR_5492B8_HOOK, [0x0054_8DAC; 7]);
        assert_eq!(R621GR_5492B8_GATE_VA, 0x005C_397C);
        assert_eq!(R621GR_5492B8_GATE, [128u32; 7]);
        assert_eq!(R621GR_5492B8_BYTE_VA, 0x009E_6D63);
        assert_eq!(R621GR_5492B8_BYTE, [1u8; 7]);
        assert_eq!(R621GR_5492B8_RET_VA, 0x009E_6D68);
        assert_eq!(R621GR_5492B8_RET, [0u32; 7]);
        assert_eq!(R621GR_5492B8_ACQUIRE_BYTES, 33280);
        assert_eq!(R621GR_5492B8_ACQUIRE_CB, 0x0054_9118);
        assert_eq!(R621GR_5492B8_ERR_INIT, -1);
        assert_eq!(R621GR_5492B8_ERR_GATE, -16);

        fn run(
            init_ret: i32,
            gate: u32,
            check_ret: u32,
            final_ret: u32,
            steps: &[u8],
        ) -> (i32, Vec<&'static str>, u8) {
            let mut log = vec!["set_a", "hook"];
            if init_ret < 0 {
                return (-1, log, 1);
            }
            if gate == 0 {
                return (-16, log, 1);
            }
            if check_ret == 0 {
                return (-16, log, 1);
            }
            log.extend(["acquire8200", "byte0", "post8200"]);
            let mut b = 0u8;
            for &step in steps {
                log.push("pump546790");
                b = step;
                if b != 0 {
                    break;
                }
            }
            (final_ret as i32, log, b)
        }
        let (r, log, b) = run(-1, 0, 0, 0x7777, &[]);
        assert_eq!((r, log, b), (-1, vec!["set_a", "hook"], 1));
        let (r, log, _) = run(0, 0, 0, 0x7777, &[]);
        assert_eq!((r, log), (-16, vec!["set_a", "hook"]));
        let (r, log, _) = run(0, 128, 0, 0x7777, &[]);
        assert_eq!((r, log), (-16, vec!["set_a", "hook"]));
        let (r, log, b) = run(0, 128, 1, 0x7777, &[0, 0, 1]);
        assert_eq!((r, b), (0x7777, 1));
        assert_eq!(
            log,
            vec![
                "set_a",
                "hook",
                "acquire8200",
                "byte0",
                "post8200",
                "pump546790",
                "pump546790",
                "pump546790"
            ]
        );

        assert_eq!(
            r621gr_find(R621GR_CODE[9], &[0xA3, 0x6C, 0x6D, 0x9E, 0x00]),
            0x01
        );
        assert_eq!(
            r621gr_find(
                R621GR_CODE[9],
                &[0xC7, 0x05, 0xC4, 0x39, 0x5C, 0x00, 0xAC, 0x8D, 0x54, 0x00]
            ),
            0x06
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[9], &[0x83, 0x3D, 0x7C, 0x39, 0x5C, 0x00, 0x00]),
            0x19
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[9], &[0xB8, 0xF0, 0xFF, 0xFF, 0xFF]),
            0x22
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[9], &[0xB8, 0xFF, 0xFF, 0xFF, 0xFF]),
            0x29
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[9], &[0x68, 0x18, 0x91, 0x54, 0x00]),
            0x3A
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[9], &[0x68, 0x00, 0x82, 0x00, 0x00]),
            0x3F
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[9], &[0x88, 0x25, 0x63, 0x6D, 0x9E, 0x00]),
            0x4B
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[9], &[0xB8, 0x00, 0x82, 0x00, 0x00]),
            0x51
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[9], &[0x80, 0x3D, 0x63, 0x6D, 0x9E, 0x00, 0x00]),
            0x61
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[9], &[0xE8, 0x65, 0xD4, 0xFF, 0xFF]),
            0x6E
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[9], &[0xA1, 0x68, 0x6D, 0x9E, 0x00]),
            0x7C
        );
    }

    #[test]
    fn r621gr_55b1e0_candidates_mask_gate_and_env_override() {
        assert_eq!(R621GR_55B1E0_GETTER_VA, 0x009E_801C);
        assert_eq!(
            R621GR_55B1E0_GETTER,
            [
                0x7129_1130,
                0x734E_1890,
                0x734E_1890,
                0x734E_1890,
                0x734E_1890,
                0x7320_0EA0,
                0x7320_0EA0
            ]
        );
        assert_eq!(
            R621GR_55B1E0_GETTER_PROLOGUE,
            [0x55, 0x89, 0xE5, 0x53, 0x57, 0x56, 0x83, 0xEC]
        );
        assert_eq!(R621GR_55B1E0_CAND_VA, 0x005C_59C8);
        assert_eq!(R621GR_55B1E0_CAND, [8, 7, 1, 2, 6]);
        assert_eq!(R621GR_55B1E0_MASK_VA, 0x005C_59CC);
        assert_eq!(R621GR_55B1E0_MASK, [0, 0, 1, 1, 0]);
        assert_eq!(R621GR_55B1E0_LIMIT_OFF, 0x2C);
        assert_eq!(R621GR_55B1E0_TABLE_OFF, 0x30);
        assert_eq!(R621GR_55B1E0_REJECT_BIT, 4);
        assert_eq!(R621GR_55B1E0_MASK_FIELD_VA, 0x005C_59F0);
        assert_eq!(R621GR_55B1E0_MASK_FIELD, [4u32; 7]);
        assert_eq!(R621GR_55B1E0_ENV_VA, 0x005A_A79C);
        assert_eq!(R621GR_55B1E0_ENV, "VRAMFONTTYPE");
        assert_eq!(R621GR_55B1E0_ENV.len(), 12);
        assert_eq!(R621GR_55B1E0_LOOP_LIMIT, 0x28);

        fn pick(limit: u32, table: &[u32], gate_ok: bool, env: Option<&str>) -> i32 {
            let mut chosen = 0u32;
            for i in 0..5 {
                let c = R621GR_55B1E0_CAND[i];
                if c <= limit {
                    let ptr = table.get(c as usize).copied().unwrap_or(0);
                    if ptr != 0
                        && (ptr & R621GR_55B1E0_REJECT_BIT) == 0
                        && (R621GR_55B1E0_MASK[i] == 0 || gate_ok)
                    {
                        chosen = c;
                        break;
                    }
                }
            }
            match env {
                Some(s) => s.trim().parse::<i32>().unwrap_or(0),
                None => chosen as i32,
            }
        }
        let mut table = vec![0u32; 16];
        table[8] = 0x10;
        table[7] = 0x14;
        table[1] = 0x20;
        table[2] = 0x24;
        table[6] = 0x30;
        assert_eq!(pick(100, &table, true, None), 8);
        assert_eq!(pick(7, &table, true, None), 1);
        assert_eq!(pick(100, &table, false, None), 8);
        assert_eq!(pick(7, &table, false, None), 6);
        assert_eq!(pick(5, &table, false, None), 0);
        assert_eq!(pick(100, &table, true, Some("12")), 12);
        assert_eq!(pick(100, &table, true, Some("-3")), -3);

        assert_eq!(
            r621gr_find(R621GR_CODE[10], &[0xFF, 0x15, 0x1C, 0x80, 0x9E, 0x00]),
            0x06
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[10], &[0x8B, 0x9A, 0xC8, 0x59, 0x5C, 0x00]),
            0x14
        );
        assert_eq!(r621gr_find(R621GR_CODE[10], &[0x3B, 0x59, 0x2C]), 0x1A);
        assert_eq!(r621gr_find(R621GR_CODE[10], &[0x8B, 0x59, 0x30]), 0x26);
        assert_eq!(
            r621gr_find(R621GR_CODE[10], &[0xE8, 0x58, 0xFF, 0xFF, 0xFF]),
            0x33
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[10], &[0x3B, 0xBA, 0xCC, 0x59, 0x5C, 0x00]),
            0x3C
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[10], &[0xE8, 0x57, 0xFF, 0xFF, 0xFF]),
            0x44
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[10], &[0xB8, 0x9C, 0xA7, 0x5A, 0x00]),
            0x53
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[10], &[0xE8, 0x03, 0x06, 0x00, 0x00]),
            0x58
        );
        assert_eq!(r621gr_find(R621GR_CODE[10], &[0x83, 0xFA, 0x28]), 0x6D);
        assert_eq!(
            r621gr_find(R621GR_CODE[10], &[0xE8, 0xC7, 0xF7, 0xFE, 0xFF]),
            0x74
        );
    }

    #[test]
    fn r621gr_4081d0_entity_gate_dispatch_byte_and_pre_call() {
        assert_eq!(R621GR_4081D0_ARRAY_VA, 0x0068_1DD4);
        assert_eq!(R621GR_4081D0_ARRAY0, [0u32; 7]);
        assert_eq!(R621GR_4081D0_COUNT_VA, 0x0068_1DD8);
        assert_eq!(R621GR_4081D0_COUNT, [0u32; 7]);
        assert_eq!(R621GR_4081D0_FIELD_RESULT, 0x298);
        assert_eq!(R621GR_4081D0_FIELD_PRE, 0x330);
        assert_eq!(R621GR_4081D0_PARAM_FIELD, 0x10);
        assert_eq!(R621GR_4081D0_DISPATCH_BYTE, 5);
        assert_eq!(R621GR_4081D0_STACK_LIMIT, 100);

        #[derive(Debug, PartialEq)]
        enum Outcome {
            Entity(u32),
            Dispatch {
                pre: Option<u32>,
                eax: u32,
                edx: u32,
                ecx: u32,
                ebx: u32,
                stack0: u32,
                stack1: u32,
            },
        }
        fn run(
            count: i32,
            array0: u32,
            field298: u32,
            field330: u32,
            param10: u32,
            first_byte: u8,
        ) -> Outcome {
            let result = array0;
            let mut dispatch = false;
            let mut new_result = result;
            if count > 0 && result != 0 && field298 != 0 {
                new_result = field298;
                dispatch = first_byte != 5;
            }
            if dispatch {
                Outcome::Dispatch {
                    pre: if field330 != 0 { Some(param10) } else { None },
                    eax: 0,
                    edx: 5,
                    ecx: 0,
                    ebx: 0x100,
                    stack0: 0,
                    stack1: 100,
                }
            } else {
                Outcome::Entity(new_result)
            }
        }
        assert_eq!(run(0, 0, 0x200, 0, 0, 4), Outcome::Entity(0));
        assert_eq!(run(1, 0x100, 0, 0, 0, 4), Outcome::Entity(0x100));
        assert_eq!(run(1, 0x100, 0x200, 0, 0, 5), Outcome::Entity(0x200));
        assert_eq!(
            run(1, 0x100, 0x200, 0, 0x300, 4),
            Outcome::Dispatch {
                pre: None,
                eax: 0,
                edx: 5,
                ecx: 0,
                ebx: 0x100,
                stack0: 0,
                stack1: 100
            }
        );
        assert_eq!(
            run(1, 0x100, 0x200, 1, 0x300, 4),
            Outcome::Dispatch {
                pre: Some(0x300),
                eax: 0,
                edx: 5,
                ecx: 0,
                ebx: 0x100,
                stack0: 0,
                stack1: 100
            }
        );

        assert_eq!(
            r621gr_find(R621GR_CODE[11], &[0x8B, 0x04, 0x85, 0xD4, 0x1D, 0x68, 0x00]),
            0x17
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[11], &[0x83, 0x3D, 0xD8, 0x1D, 0x68, 0x00, 0x00]),
            0x21
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[11], &[0x83, 0xB8, 0x98, 0x02, 0x00, 0x00, 0x00]),
            0x2D
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[11], &[0x8B, 0x80, 0x98, 0x02, 0x00, 0x00]),
            0x39
        );
        assert_eq!(r621gr_find(R621GR_CODE[11], &[0x80, 0x38, 0x05]), 0x3F);
        assert_eq!(
            r621gr_find(R621GR_CODE[11], &[0x83, 0xB8, 0x30, 0x03, 0x00, 0x00, 0x00]),
            0x54
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[11], &[0xE8, 0x98, 0xD1, 0x00, 0x00]),
            0x63
        );
        assert_eq!(r621gr_find(R621GR_CODE[11], &[0x6A, 0x00]), 0x68);
        assert_eq!(r621gr_find(R621GR_CODE[11], &[0x6A, 0x64]), 0x6D);
        assert_eq!(
            r621gr_find(R621GR_CODE[11], &[0xBA, 0x05, 0x00, 0x00, 0x00]),
            0x72
        );
        assert_eq!(
            r621gr_find(R621GR_CODE[11], &[0xE8, 0x52, 0xF8, 0xFF, 0xFF]),
            0x79
        );
    }

    #[test]
    fn r621gr_525be0_occupied_slot_and_high_channel_selection() {
        assert_eq!(R621GR_525BE0_TABLE_VA, 0x0087_EE6C);
        assert_eq!(R621GR_525BE0_TABLE, [0u32; 64]);
        assert_eq!(R621GR_525BE0_DIVISOR, 100);
        assert_eq!(R621GR_525BE0_THRESHOLD, 70);
        assert_eq!(R621GR_525BE0_LOW_SLOT, 1);
        assert_eq!(R621GR_525BE0_ALT_BASE, 10);
        assert_eq!(R621GR_525BE0_HIGH_SPECIAL, 8);
        assert_eq!(R621GR_525BE0_SPECIAL_BIAS, 7);
        assert_eq!(R621GR_525BE0_CHANNEL, 4);

        fn choose(low: u32, high: u32, occupied: bool, r100: u32, rbit: u32) -> u32 {
            if occupied {
                return low;
            }
            if high == 1 {
                if r100 % R621GR_525BE0_DIVISOR <= R621GR_525BE0_THRESHOLD {
                    1
                } else {
                    (rbit & 1) + R621GR_525BE0_ALT_BASE
                }
            } else if high == R621GR_525BE0_HIGH_SPECIAL {
                (rbit & 1) + R621GR_525BE0_SPECIAL_BIAS + 1
            } else {
                high
            }
        }
        assert_eq!(choose(3, 1, true, 0, 0), 3);
        assert_eq!(choose(3, 1, false, 0, 0), 1);
        assert_eq!(choose(3, 1, false, 70, 0), 1);
        assert_eq!(choose(3, 1, false, 71, 0), 10);
        assert_eq!(choose(3, 1, false, 71, 1), 11);
        assert_eq!(choose(3, 8, false, 0, 0), 8);
        assert_eq!(choose(3, 8, false, 0, 1), 9);
        for high in [2u32, 3, 4, 5, 6, 7, 9, 12] {
            assert_eq!(choose(3, high, false, 0, 0), high);
        }

        assert_eq!(
            r621gr_find(R621GR_CODE[13], &[0x8B, 0x14, 0x85, 0x6C, 0xEE, 0x87, 0x00]),
            0x11
        );
        assert_eq!(r621gr_find(R621GR_CODE[13], &[0x83, 0xF9, 0x01]), 0x1F);
        assert_eq!(
            r621gr_find(R621GR_CODE[13], &[0xBB, 0x64, 0x00, 0x00, 0x00]),
            0x24
        );
        assert_eq!(r621gr_find(R621GR_CODE[13], &[0x83, 0xFA, 0x46]), 0x30);
        assert_eq!(r621gr_find(R621GR_CODE[13], &[0x83, 0xC0, 0x0A]), 0x44);
        assert_eq!(
            r621gr_find(R621GR_CODE[13], &[0x83, 0x7D, 0xFC, 0x08]),
            0x62
        );
        assert_eq!(r621gr_find(R621GR_CODE[13], &[0x83, 0xE0, 0x01]), 0x6D);
        assert_eq!(r621gr_find(R621GR_CODE[13], &[0x83, 0xC0, 0x07]), 0x70);
    }
}
