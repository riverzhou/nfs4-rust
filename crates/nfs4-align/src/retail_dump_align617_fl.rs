//! Round 617 Batch FL -- dump-numeric alignment of 14 functions (65-252 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! The dump globals/tables quoted in the tests were read through the same kit.
//! No image or perceptual metric is used.

#![allow(dead_code)]

/// Dump order used by every `R617FL_*` per-dump array.
pub const R617FL_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R617FL_NAMES: [&str; 14] = [
    "sub_582C40",
    "sub_40A560",
    "sub_48DF60",
    "sub_5076B0",
    "sub_4C6380",
    "sub_46EF20",
    "sub_4A4B50",
    "sub_402970",
    "sub_4C6F40",
    "sub_40FE70",
    "sub_4A3FC0",
    "sub_506FB0",
    "sub_419780",
    "sub_4319C0",
];

pub const R617FL_EAS: [u32; 14] = [
    0x00582C40, 0x0040A560, 0x0048DF60, 0x005076B0, 0x004C6380, 0x0046EF20, 0x004A4B50, 0x00402970,
    0x004C6F40, 0x0040FE70, 0x004A3FC0, 0x00506FB0, 0x00419780, 0x004319C0,
];

pub const R617FL_SIZES: [u16; 14] = [
    239, 241, 241, 241, 243, 245, 245, 247, 247, 248, 248, 251, 252, 65,
];

pub const R617FL_CODE_SHA256: [&str; 14] = [
    "c6039ecca655c81818f52828236b8a531d93c383432b5c466f166a8c792ca51b",
    "b964214f57cc520167f93a4c5c37907beacb43c9e7277a323c3ec6f02c14625d",
    "66a6d9e32a0e6b5bfe2d05b3403bb68de7a1a0828bdfb3b3c6957ae385d72356",
    "8ff6d15dfb06e137a1a5be2cc5c2c598f8ad9e53733c43ba2783ce323ead90c5",
    "d9b9ada5e162926e57501cde336f457021f10772ee56c079ea85155054dd138d",
    "46c399388eeaa2faad7d23ca53387317c349a541499d7a5d1a635f77e0db19da",
    "68e9766be66598135e05dcf19f43e311b0e3c5a2603f82bb89b5cfeb0e48fed0",
    "fd36d3d48da8677362aa1c522425f042297da28c5a39a0ca86e8a99d8e5aff8b",
    "75053d40e7e1ae227c946391569821231ca23ea4060442e4a6e402c0ab48863d",
    "ac96cd52d679c1dd64070a5236c2bd32c7b886391c01533c24fdc9ddd3ef2c54",
    "47c181f8282b0a668d84ce8ccfabd18a444e8f11d0524aa5d225fadcd1076f6d",
    "e80f83806409c3f3a821eca668c786d25750952157d805633d3c043171f99c7c",
    "751850af0eb94ea49db28a215c0104807406d1dac92523d6a49191638fc490af",
    "f797af9b1e6e6053c6fdcc15e888f8cffc7968fc3bd577a6ad177372b8637e0a",
];

pub const R617FL_CODE_FNV64: [u64; 14] = [
    0x6C9C657F27BF059F,
    0xDF46F33C2E093929,
    0x53C2FBC79BB25868,
    0xED9F35D5A2DABB0B,
    0x7D3C94D8B5CBBCB7,
    0x328539A34ABDD129,
    0x63A2D5A299B37970,
    0xD9D2356ADFD86558,
    0x3D116772445503D8,
    0x1AD3A1EED56CD3E4,
    0xE66E758808032F6B,
    0x3DE9FCF026BBEFF0,
    0x64C6C23C4109492A,
    0x4B315CCD75FEE596,
];

pub const R617FL_CODE: [&[u8]; 14] = [
    &[
        0x55, 0x8B, 0xEC, 0x60, 0x55, 0x8B, 0x4D, 0x08, 0x8B, 0x75, 0x0C, 0x8B, 0x7D, 0x10, 0x8B,
        0x45, 0x1C, 0x8B, 0x55, 0x20, 0x8B, 0x5D, 0x18, 0x8B, 0x1B, 0x89, 0x1D, 0x18, 0x8F, 0x5C,
        0x00, 0x8B, 0x6D, 0x14, 0x8B, 0x6D, 0x00, 0x83, 0xF9, 0x01, 0x7E, 0x7A, 0x83, 0xE9, 0x01,
        0xDB, 0x05, 0x1A, 0x8F, 0x5C, 0x00, 0xD9, 0x04, 0xAE, 0xD9, 0x44, 0xAE, 0x04, 0x83, 0xC7,
        0x08, 0x03, 0xDA, 0x13, 0xE8, 0x89, 0x1D, 0x18, 0x8F, 0x5C, 0x00, 0xDB, 0x05, 0x1A, 0x8F,
        0x5C, 0x00, 0xD9, 0x04, 0xAE, 0xD9, 0x44, 0xAE, 0x04, 0xD9, 0xCD, 0xD8, 0x0D, 0x14, 0x8F,
        0x5C, 0x00, 0xD9, 0x05, 0x10, 0x8F, 0x5C, 0x00, 0xD9, 0xCB, 0xD8, 0x0D, 0x14, 0x8F, 0x5C,
        0x00, 0xD9, 0xC9, 0xDC, 0xEB, 0xD9, 0x05, 0x10, 0x8F, 0x5C, 0x00, 0xD9, 0xCA, 0xDC, 0xEA,
        0xD9, 0xCC, 0xDE, 0xCE, 0x03, 0xDA, 0xDE, 0xCC, 0xDE, 0xC9, 0xD9, 0xC9, 0xDE, 0xCC, 0xD9,
        0xCA, 0xDE, 0xC1, 0xD9, 0xC9, 0xDE, 0xC2, 0x13, 0xE8, 0x89, 0x1D, 0x18, 0x8F, 0x5C, 0x00,
        0xD9, 0x5F, 0xF8, 0xD9, 0x5F, 0xFC, 0x83, 0xE9, 0x02, 0x7F, 0x8C, 0x83, 0xC1, 0x01, 0x83,
        0xF9, 0x00, 0x7E, 0x36, 0xDB, 0x05, 0x1A, 0x8F, 0x5C, 0x00, 0xD9, 0x05, 0x10, 0x8F, 0x5C,
        0x00, 0xD9, 0xC9, 0xD8, 0x0D, 0x14, 0x8F, 0x5C, 0x00, 0xDC, 0xE9, 0xD8, 0x4C, 0xAE, 0x04,
        0xD9, 0xC9, 0xD8, 0x0C, 0xAE, 0xDE, 0xC1, 0x03, 0xDA, 0x13, 0xE8, 0x83, 0xC7, 0x04, 0x89,
        0x1D, 0x18, 0x8F, 0x5C, 0x00, 0xD9, 0x5F, 0xFC, 0x83, 0xE9, 0x01, 0x7F, 0xC5, 0x8B, 0xCD,
        0x5D, 0x8B, 0x55, 0x18, 0x89, 0x1A, 0x8B, 0x55, 0x14, 0x89, 0x0A, 0x61, 0xC9, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x83, 0x3D, 0x14,
        0x4D, 0x7C, 0x00, 0x00, 0x0F, 0x85, 0xD4, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0x83, 0xB8,
        0x90, 0x06, 0x00, 0x00, 0x00, 0x0F, 0x8F, 0xC4, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xF6,
        0x80, 0xF8, 0x01, 0x00, 0x00, 0x04, 0x0F, 0x84, 0xB4, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8,
        0xF6, 0x80, 0xF8, 0x01, 0x00, 0x00, 0x08, 0x0F, 0x84, 0xA4, 0x00, 0x00, 0x00, 0x8B, 0x45,
        0xFC, 0xF6, 0x80, 0xF8, 0x01, 0x00, 0x00, 0x20, 0x0F, 0x85, 0x94, 0x00, 0x00, 0x00, 0x8B,
        0x45, 0xF8, 0xBA, 0x64, 0x00, 0x00, 0x00, 0xE8, 0x5A, 0x37, 0x01, 0x00, 0x85, 0xC0, 0x0F,
        0x85, 0x7F, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0xC7, 0x80, 0x90, 0x06, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0x8B, 0x80, 0xB0, 0x05, 0x00, 0x00, 0x3B, 0x45, 0xFC,
        0x74, 0x19, 0x8B, 0x45, 0xFC, 0x8B, 0x55, 0xF8, 0x89, 0x82, 0xB0, 0x05, 0x00, 0x00, 0x8B,
        0x45, 0xF8, 0xC7, 0x80, 0x94, 0x06, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8,
        0xFF, 0x80, 0x94, 0x06, 0x00, 0x00, 0x8B, 0x55, 0xF8, 0x8B, 0x92, 0xE8, 0x01, 0x00, 0x00,
        0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0xC1, 0xE0, 0x03, 0x8B, 0x55, 0xF8,
        0x8B, 0x92, 0x94, 0x06, 0x00, 0x00, 0x3B, 0x90, 0x94, 0xC5, 0x5C, 0x00, 0x7E, 0x1C, 0x8B,
        0x90, 0x98, 0xC5, 0x5C, 0x00, 0x8B, 0x45, 0xF8, 0x89, 0x90, 0x90, 0x06, 0x00, 0x00, 0x8B,
        0x45, 0xF8, 0xC7, 0x80, 0x94, 0x06, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D,
        0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x8B, 0x45, 0xF8,
        0xBA, 0x70, 0x6C, 0x59, 0x00, 0xE8, 0x07, 0x0F, 0xFF, 0xFF, 0x89, 0x45, 0xFC, 0x83, 0x7D,
        0xFC, 0x00, 0x74, 0x07, 0x8B, 0x45, 0xFC, 0x80, 0x60, 0x08, 0x7F, 0x83, 0x7D, 0xF4, 0x02,
        0x74, 0x26, 0x8B, 0x45, 0xF8, 0xBA, 0x7D, 0x6C, 0x59, 0x00, 0xE8, 0xE4, 0x0E, 0xFF, 0xFF,
        0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x74, 0x10, 0xB8, 0xD5, 0x04, 0x00, 0x00, 0xE8,
        0xD1, 0x20, 0x0A, 0x00, 0x8B, 0x55, 0xFC, 0x89, 0x42, 0x58, 0x8B, 0x45, 0xF8, 0xBA, 0x87,
        0x6C, 0x59, 0x00, 0xE8, 0xBE, 0x0E, 0xFF, 0xFF, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00,
        0x74, 0x07, 0x8B, 0x45, 0xFC, 0x80, 0x60, 0x08, 0x7F, 0x8B, 0x45, 0xF8, 0xBA, 0x94, 0x6C,
        0x59, 0x00, 0xE8, 0xA1, 0x0E, 0xFF, 0xFF, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x74,
        0x07, 0x8B, 0x45, 0xFC, 0x80, 0x60, 0x08, 0x7E, 0x8B, 0x45, 0xF8, 0xBA, 0xA7, 0x6C, 0x59,
        0x00, 0xE8, 0x84, 0x0E, 0xFF, 0xFF, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x74, 0x0E,
        0x8B, 0x45, 0xFC, 0x80, 0x48, 0x08, 0x80, 0x8B, 0x45, 0xFC, 0x80, 0x60, 0x08, 0xFE, 0x8B,
        0x45, 0xF8, 0xBA, 0xBA, 0x6C, 0x59, 0x00, 0xE8, 0x60, 0x0E, 0xFF, 0xFF, 0x89, 0x45, 0xFC,
        0x83, 0x7D, 0xFC, 0x00, 0x74, 0x07, 0x8B, 0x45, 0xFC, 0x80, 0x60, 0x08, 0xFE, 0x8B, 0x45,
        0xF8, 0xBA, 0xCA, 0x6C, 0x59, 0x00, 0xE8, 0x43, 0x0E, 0xFF, 0xFF, 0x89, 0x45, 0xFC, 0x83,
        0x7D, 0xFC, 0x00, 0x74, 0x07, 0x8B, 0x45, 0xFC, 0x80, 0x60, 0x08, 0xFE, 0x89, 0xEC, 0x5D,
        0xC3,
    ],
    &[
        0x53, 0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0xC8, 0x00, 0x00, 0x00, 0x81, 0xED,
        0x82, 0x00, 0x00, 0x00, 0x89, 0x45, 0x6E, 0x89, 0x55, 0x72, 0x83, 0x7D, 0x72, 0x0A, 0x7E,
        0x05, 0x8B, 0x45, 0x72, 0xEB, 0x05, 0xB8, 0x0A, 0x00, 0x00, 0x00, 0x89, 0x45, 0x7E, 0xDB,
        0x45, 0x7E, 0xD9, 0x5D, 0x7A, 0x8B, 0x45, 0x6E, 0x8D, 0x55, 0x26, 0xE8, 0xF3, 0xF8, 0x03,
        0x00, 0x8B, 0x55, 0x6E, 0x8D, 0x5D, 0x26, 0x8D, 0x45, 0x26, 0xB9, 0x09, 0x00, 0x00, 0x00,
        0x8D, 0x7D, 0x02, 0xBE, 0x3C, 0x3A, 0x5C, 0x00, 0xE8, 0xD8, 0x42, 0x04, 0x00, 0xF3, 0xA5,
        0x8D, 0x5D, 0xBA, 0x8D, 0x55, 0x02, 0x8D, 0x45, 0x26, 0xB9, 0x09, 0x00, 0x00, 0x00, 0x8D,
        0x7D, 0xDE, 0xBE, 0x3C, 0x3A, 0x5C, 0x00, 0xE8, 0x6B, 0xFD, 0xFF, 0xFF, 0xF3, 0xA5, 0xB9,
        0x09, 0x00, 0x00, 0x00, 0x8D, 0x7D, 0x4A, 0xBE, 0x3C, 0x3A, 0x5C, 0x00, 0xF3, 0xA5, 0xC7,
        0x45, 0x76, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x03, 0xFF, 0x45, 0x76, 0x8B, 0x45, 0x76, 0x89,
        0x45, 0x7E, 0xDB, 0x45, 0x7E, 0xD8, 0x5D, 0x7A, 0xDF, 0xE0, 0x9E, 0x73, 0x34, 0x8D, 0x5D,
        0xDE, 0x8D, 0x55, 0xBA, 0x8D, 0x45, 0xDE, 0xE8, 0x7F, 0x42, 0x04, 0x00, 0x8D, 0x45, 0x26,
        0x50, 0x8B, 0x45, 0x76, 0xFF, 0x34, 0x85, 0x28, 0xEC, 0x5B, 0x00, 0x8D, 0x5D, 0x4A, 0x8D,
        0x45, 0xDE, 0x8D, 0x55, 0x26, 0xE8, 0x93, 0xFE, 0xFF, 0xFF, 0x8D, 0x45, 0x4A, 0xE8, 0xCB,
        0xFD, 0xFF, 0xFF, 0xEB, 0xB8, 0x8B, 0x5D, 0x6E, 0x8B, 0x45, 0x6E, 0x8D, 0x55, 0x4A, 0xE8,
        0x4B, 0x42, 0x04, 0x00, 0x8D, 0xA5, 0x82, 0x00, 0x00, 0x00, 0x5D, 0x5F, 0x5E, 0x59, 0x5B,
        0xC3,
    ],
    &[
        0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x28, 0x89, 0xF2, 0x89, 0x45, 0xFC, 0x8B, 0x75,
        0xFC, 0x8B, 0x36, 0xC1, 0xFE, 0x10, 0x8D, 0x04, 0xB5, 0x00, 0x00, 0x00, 0x00, 0x01, 0xF0,
        0xC1, 0xE0, 0x02, 0x01, 0xC6, 0xA1, 0xA4, 0xF1, 0x64, 0x00, 0xC1, 0xE6, 0x02, 0xD9, 0x04,
        0x06, 0xD8, 0x0D, 0xF5, 0x8D, 0x59, 0x00, 0x83, 0xEC, 0x04, 0xDB, 0x1C, 0x24, 0x58, 0x89,
        0x45, 0xD8, 0x8B, 0x75, 0xFC, 0x8B, 0x36, 0xC1, 0xFE, 0x10, 0x8D, 0x04, 0xB5, 0x00, 0x00,
        0x00, 0x00, 0x01, 0xF0, 0xC1, 0xE0, 0x02, 0x01, 0xF0, 0x8B, 0x35, 0xA4, 0xF1, 0x64, 0x00,
        0xD9, 0x44, 0x86, 0x04, 0xD8, 0x0D, 0xF5, 0x8D, 0x59, 0x00, 0x83, 0xEC, 0x04, 0xDB, 0x1C,
        0x24, 0x58, 0x89, 0x45, 0xDC, 0x8B, 0x45, 0xFC, 0x8B, 0x30, 0xC1, 0xFE, 0x10, 0x8D, 0x04,
        0xB5, 0x00, 0x00, 0x00, 0x00, 0x01, 0xF0, 0xC1, 0xE0, 0x02, 0x01, 0xF0, 0x8B, 0x35, 0xA4,
        0xF1, 0x64, 0x00, 0xD9, 0x44, 0x86, 0x08, 0xD8, 0x0D, 0xF5, 0x8D, 0x59, 0x00, 0x83, 0xEC,
        0x04, 0xDB, 0x1C, 0x24, 0x58, 0x89, 0x45, 0xE0, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x02, 0xC1,
        0xF8, 0x10, 0xC1, 0xE0, 0x08, 0x8B, 0x75, 0xD8, 0x01, 0xC6, 0x89, 0x75, 0xE4, 0x8B, 0x45,
        0xFC, 0x8B, 0x40, 0x04, 0xC1, 0xF8, 0x10, 0xC1, 0xE0, 0x08, 0x8B, 0x75, 0xDC, 0x01, 0xC6,
        0x89, 0x75, 0xE8, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x06, 0xC1, 0xF8, 0x10, 0xC1, 0xE0, 0x08,
        0x8B, 0x75, 0xE0, 0x01, 0xC6, 0x89, 0x75, 0xEC, 0x8D, 0x7D, 0xF0, 0x8D, 0x75, 0xE4, 0xA5,
        0xA5, 0xA5, 0x8D, 0x75, 0xF0, 0x89, 0xD7, 0xA5, 0xA5, 0xA5, 0x89, 0xD0, 0x89, 0xEC, 0x5D,
        0x5F, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55,
        0xF4, 0xE8, 0x8B, 0x09, 0x0E, 0x00, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x75, 0x07,
        0x31, 0xC0, 0xE9, 0xC8, 0x00, 0x00, 0x00, 0x83, 0x7D, 0xF0, 0x10, 0x7D, 0x3D, 0x8B, 0x45,
        0xF0, 0x83, 0x3C, 0x85, 0x48, 0x94, 0x68, 0x00, 0x00, 0x0F, 0x84, 0xAC, 0x00, 0x00, 0x00,
        0x8B, 0x45, 0xF0, 0x8B, 0x1C, 0x85, 0x48, 0x94, 0x68, 0x00, 0x8B, 0x33, 0x8B, 0x45, 0xF4,
        0x50, 0xE8, 0x4F, 0x09, 0x0E, 0x00, 0x50, 0x53, 0xFF, 0x56, 0x34, 0x85, 0xC0, 0x0F, 0x84,
        0x8A, 0x00, 0x00, 0x00, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x59, 0x5B, 0xC3, 0x83,
        0x7D, 0xF0, 0x10, 0x75, 0x1D, 0x31, 0xFF, 0x89, 0x7D, 0xFC, 0xEB, 0x03, 0xFF, 0x45, 0xFC,
        0x83, 0x7D, 0xFC, 0x10, 0x7D, 0x6A, 0x8B, 0x55, 0xF4, 0x8B, 0x45, 0xFC, 0xE8, 0x77, 0xFF,
        0xFF, 0xFF, 0xEB, 0xEA, 0x83, 0x7D, 0xF0, 0x11, 0x75, 0x29, 0xA1, 0x40, 0x94, 0x68, 0x00,
        0x8B, 0x18, 0x8B, 0x45, 0xF4, 0x50, 0xE8, 0xFF, 0x08, 0x0E, 0x00, 0x50, 0x8B, 0x35, 0x40,
        0x94, 0x68, 0x00, 0x56, 0xFF, 0x53, 0x34, 0x85, 0xC0, 0x74, 0x38, 0x31, 0xC0, 0x89, 0xEC,
        0x5D, 0x5F, 0x5E, 0x59, 0x5B, 0xC3, 0x83, 0x7D, 0xF0, 0x12, 0x75, 0x28, 0xA1, 0x44, 0x94,
        0x68, 0x00, 0x8B, 0x18, 0x8B, 0x45, 0xF4, 0x50, 0xE8, 0xD0, 0x08, 0x0E, 0x00, 0x50, 0xA1,
        0x44, 0x94, 0x68, 0x00, 0x50, 0xFF, 0x53, 0x34, 0x85, 0xC0, 0x74, 0x0A, 0x31, 0xC0, 0x89,
        0xEC, 0x5D, 0x5F, 0x5E, 0x59, 0x5B, 0xC3, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D,
        0x5F, 0x5E, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0x3D, 0xE4, 0x4B, 0x7C, 0x00, 0x00, 0x0F, 0x85, 0xDF,
        0x00, 0x00, 0x00, 0xE8, 0x39, 0xF4, 0x07, 0x00, 0xE8, 0x64, 0x32, 0xFF, 0xFF, 0xBA, 0x08,
        0x00, 0x00, 0x00, 0xB8, 0x0C, 0x14, 0x74, 0x00, 0xE8, 0x11, 0x31, 0x0A, 0x00, 0x83, 0x3D,
        0xF4, 0x4B, 0x7C, 0x00, 0x03, 0x75, 0x05, 0xE8, 0x47, 0xF5, 0xFF, 0xFF, 0xBA, 0x04, 0x14,
        0x74, 0x00, 0xB8, 0x84, 0xB9, 0x72, 0x00, 0xE8, 0xB8, 0xFC, 0xFF, 0xFF, 0xBA, 0x08, 0x14,
        0x74, 0x00, 0xB8, 0xC4, 0x66, 0x73, 0x00, 0x31, 0xDB, 0xE8, 0x57, 0xFD, 0xFF, 0xFF, 0x31,
        0xD2, 0x31, 0xC0, 0xE8, 0x4E, 0x0B, 0x00, 0x00, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x31, 0xDB,
        0x31, 0xD2, 0xE8, 0x40, 0x0B, 0x00, 0x00, 0xE8, 0xEB, 0xFD, 0xFF, 0xFF, 0x8B, 0x1D, 0xF4,
        0x4B, 0x7C, 0x00, 0x83, 0xFB, 0x01, 0x75, 0x09, 0x31, 0xC0, 0xE8, 0x49, 0xF2, 0xFF, 0xFF,
        0xEB, 0x16, 0x83, 0xFB, 0x02, 0x75, 0x07, 0xE8, 0xDD, 0xF3, 0xFF, 0xFF, 0xEB, 0x0A, 0x83,
        0xFB, 0x04, 0x75, 0x05, 0xE8, 0x21, 0xEC, 0xFF, 0xFF, 0xE8, 0x4C, 0xF9, 0xFF, 0xFF, 0xA3,
        0x10, 0x14, 0x74, 0x00, 0xE8, 0x32, 0x5F, 0xFF, 0xFF, 0xE8, 0x7D, 0x77, 0x08, 0x00, 0x85,
        0xC0, 0x75, 0x27, 0x83, 0x3D, 0xF4, 0x4B, 0x7C, 0x00, 0x03, 0x74, 0x05, 0xE8, 0x1B, 0x77,
        0xFF, 0xFF, 0x31, 0xC0, 0xE8, 0x24, 0x32, 0xFF, 0xFF, 0x8B, 0x15, 0xEC, 0x4B, 0x7C, 0x00,
        0x83, 0xFA, 0x01, 0x75, 0x07, 0x89, 0xD0, 0xE8, 0x12, 0x32, 0xFF, 0xFF, 0xE8, 0x5D, 0x58,
        0xFF, 0xFF, 0xE8, 0x48, 0x77, 0x08, 0x00, 0x85, 0xC0, 0x75, 0x05, 0xE8, 0xEF, 0xE7, 0xFF,
        0xFF, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xEC, 0x89, 0x55, 0xF0, 0x8B, 0x45, 0xF0,
        0x8B, 0x80, 0xB4, 0x05, 0x00, 0x00, 0x89, 0x45, 0xF4, 0xC7, 0x45, 0xF8, 0x01, 0x00, 0x00,
        0x00, 0x8B, 0x45, 0xF0, 0x83, 0xB8, 0xAC, 0x02, 0x00, 0x00, 0x04, 0x75, 0x06, 0x31, 0xC0,
        0x89, 0xEC, 0x5D, 0xC3, 0x8B, 0x45, 0xF4, 0x83, 0x78, 0x64, 0x00, 0x74, 0x06, 0x31, 0xC0,
        0x89, 0xEC, 0x5D, 0xC3, 0x8B, 0x45, 0xF0, 0xE8, 0x78, 0xEB, 0xFF, 0xFF, 0x85, 0xC0, 0x75,
        0x04, 0x89, 0xEC, 0x5D, 0xC3, 0x83, 0x7D, 0xEC, 0x00, 0x74, 0x28, 0x8B, 0x45, 0xEC, 0x83,
        0xB8, 0x74, 0x07, 0x00, 0x00, 0x00, 0x74, 0x1C, 0x8B, 0x45, 0xEC, 0x8B, 0x80, 0x74, 0x07,
        0x00, 0x00, 0x8B, 0x50, 0x0C, 0x85, 0xD2, 0x74, 0x0C, 0x8B, 0x42, 0x10, 0x3B, 0x45, 0xF0,
        0x75, 0x04, 0x83, 0x45, 0xF8, 0x64, 0x8B, 0x45, 0xF4, 0x83, 0x78, 0x24, 0x00, 0x74, 0x04,
        0x83, 0x45, 0xF8, 0x64, 0x8B, 0x45, 0xF0, 0xF6, 0x80, 0xF8, 0x01, 0x00, 0x00, 0x04, 0x74,
        0x04, 0x83, 0x45, 0xF8, 0x0A, 0x8B, 0x45, 0xF0, 0xF6, 0x80, 0xA9, 0x05, 0x00, 0x00, 0x01,
        0x74, 0x07, 0x81, 0x45, 0xF8, 0xC8, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF4, 0x83, 0x78, 0x3C,
        0x08, 0x7D, 0x39, 0x8B, 0x55, 0xF4, 0x8B, 0x52, 0x28, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00,
        0x00, 0x29, 0xD0, 0x01, 0x45, 0xF8, 0x8B, 0x45, 0xF4, 0x8B, 0x40, 0x14, 0xC1, 0xE0, 0x02,
        0x01, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0xDB, 0x45, 0xFC, 0x8B, 0x45, 0xF4,
        0xD9, 0xC0, 0xD8, 0x40, 0x2C, 0xDD, 0xD9, 0xE8, 0xCB, 0x41, 0x14, 0x00, 0xDB, 0x5D, 0xF8,
        0x8B, 0x45, 0xF8, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF4,
        0x81, 0x38, 0xA4, 0x18, 0x00, 0x00, 0x74, 0x07, 0x31, 0xC0, 0xE9, 0xD2, 0x00, 0x00, 0x00,
        0x31, 0xC9, 0x89, 0x4D, 0xF8, 0xEB, 0x31, 0x8B, 0x45, 0xF8, 0xC1, 0xE0, 0x04, 0x89, 0xC2,
        0xC1, 0xE0, 0x03, 0x29, 0xD0, 0x89, 0xC2, 0x8B, 0x45, 0xF4, 0x05, 0x60, 0x11, 0x00, 0x00,
        0xBB, 0x04, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xBA, 0xFF, 0x00, 0x00, 0x00, 0x83, 0xC0, 0x10,
        0xE8, 0x80, 0xFC, 0x07, 0x00, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x8B,
        0x55, 0xF4, 0x3B, 0x82, 0x40, 0x11, 0x00, 0x00, 0x0F, 0x8D, 0x83, 0x00, 0x00, 0x00, 0x8B,
        0x45, 0xF8, 0xC1, 0xE0, 0x04, 0x89, 0xC2, 0xC1, 0xE0, 0x03, 0x29, 0xD0, 0x03, 0x45, 0xF4,
        0x83, 0xB8, 0x74, 0x11, 0x00, 0x00, 0x00, 0x7C, 0xA4, 0x8B, 0x45, 0xF8, 0xC1, 0xE0, 0x04,
        0x89, 0xC2, 0xC1, 0xE0, 0x03, 0x29, 0xD0, 0x03, 0x45, 0xF4, 0x83, 0xB8, 0x74, 0x11, 0x00,
        0x00, 0x31, 0x7E, 0x02, 0xEB, 0x89, 0x8B, 0x45, 0xF8, 0xC1, 0xE0, 0x04, 0x89, 0xC2, 0xC1,
        0xE0, 0x03, 0x29, 0xD0, 0x03, 0x45, 0xF4, 0x8B, 0x80, 0x74, 0x11, 0x00, 0x00, 0xE8, 0x29,
        0xB9, 0xFA, 0xFF, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x75, 0x09, 0x31, 0xC0, 0x89,
        0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3, 0x8B, 0x45, 0xF8, 0xC1, 0xE0, 0x04, 0x89, 0xC2, 0xC1,
        0xE0, 0x03, 0x29, 0xD0, 0x8B, 0x55, 0xF4, 0x01, 0xC2, 0x8B, 0x45, 0xFC, 0x8B, 0x00, 0x89,
        0x82, 0x70, 0x11, 0x00, 0x00, 0xE9, 0x65, 0xFF, 0xFF, 0xFF, 0xB8, 0x01, 0x00, 0x00, 0x00,
        0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xF6, 0x80,
        0xA9, 0x05, 0x00, 0x00, 0x80, 0x74, 0x31, 0x8B, 0x45, 0xFC, 0xF6, 0x80, 0xAA, 0x05, 0x00,
        0x00, 0x01, 0x74, 0x07, 0xBA, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x02, 0x31, 0xD2, 0x8B, 0x45,
        0xFC, 0x8B, 0x80, 0xF8, 0x00, 0x00, 0x00, 0xE8, 0xE7, 0xC6, 0x00, 0x00, 0x8B, 0x45, 0xFC,
        0xD9, 0x98, 0x08, 0x08, 0x00, 0x00, 0xE9, 0x98, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xD9,
        0x80, 0x28, 0x08, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xD8, 0x98, 0x08, 0x08, 0x00, 0x00, 0xDF,
        0xE0, 0x9E, 0x0F, 0x84, 0x8F, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xD9, 0x80, 0x28, 0x08,
        0x00, 0x00, 0x8B, 0x45, 0xFC, 0xD8, 0x98, 0x08, 0x08, 0x00, 0x00, 0xDF, 0xE0, 0x9E, 0x73,
        0x3D, 0x8B, 0x45, 0xFC, 0xD9, 0x80, 0x28, 0x08, 0x00, 0x00, 0xD8, 0x45, 0x0C, 0xD9, 0x98,
        0x28, 0x08, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xD9, 0x80, 0x28, 0x08, 0x00, 0x00, 0x8B, 0x45,
        0xFC, 0xD8, 0x98, 0x08, 0x08, 0x00, 0x00, 0xDF, 0xE0, 0x9E, 0x76, 0x4F, 0x8B, 0x45, 0xFC,
        0xD9, 0x80, 0x08, 0x08, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xD9, 0x98, 0x28, 0x08, 0x00, 0x00,
        0xEB, 0x3B, 0x8B, 0x45, 0xFC, 0xD9, 0x80, 0x28, 0x08, 0x00, 0x00, 0xD8, 0x65, 0x0C, 0xD9,
        0x98, 0x28, 0x08, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xD9, 0x80, 0x28, 0x08, 0x00, 0x00, 0x8B,
        0x45, 0xFC, 0xD8, 0x98, 0x08, 0x08, 0x00, 0x00, 0xDF, 0xE0, 0x9E, 0x73, 0x12, 0x8B, 0x45,
        0xFC, 0xD9, 0x80, 0x08, 0x08, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xD9, 0x98, 0x28, 0x08, 0x00,
        0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC2, 0x04, 0x00,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0xBB, 0x01, 0x00, 0x00, 0x00, 0x31,
        0xC0, 0x89, 0xDA, 0xB9, 0x02, 0x00, 0x00, 0x00, 0xE8, 0x24, 0x17, 0x00, 0x00, 0xBB, 0x20,
        0x00, 0x00, 0x00, 0x31, 0xD2, 0x31, 0xC0, 0xE8, 0x66, 0x18, 0x00, 0x00, 0x89, 0x45, 0xF4,
        0x83, 0x7D, 0xF4, 0x00, 0x74, 0x2C, 0x83, 0x3D, 0x04, 0x14, 0x74, 0x00, 0x01, 0x7E, 0x23,
        0x8B, 0x45, 0xF4, 0x8B, 0x80, 0x18, 0x02, 0x00, 0x00, 0x8B, 0x40, 0x68, 0x31, 0xD2, 0x66,
        0x89, 0x14, 0x45, 0x1A, 0x4C, 0x7C, 0x00, 0x8B, 0x45, 0xF4, 0xC7, 0x80, 0xAC, 0x02, 0x00,
        0x00, 0x02, 0x00, 0x00, 0x00, 0xBA, 0x20, 0x00, 0x00, 0x00, 0xB8, 0xFA, 0x4B, 0x7C, 0x00,
        0xBB, 0x01, 0x00, 0x00, 0x00, 0xE8, 0x59, 0x3C, 0x0A, 0x00, 0x89, 0xDA, 0x31, 0xC0, 0xE8,
        0xC4, 0x16, 0x00, 0x00, 0x31, 0xDB, 0x89, 0x5D, 0xF8, 0x31, 0xDB, 0x89, 0x5D, 0xFC, 0xEB,
        0x06, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x08, 0x7F, 0x56, 0x8B, 0x55,
        0xF8, 0x31, 0xC9, 0x31, 0xDB, 0x31, 0xC0, 0xE8, 0xEE, 0x17, 0x00, 0x00, 0x89, 0x45, 0xF4,
        0x83, 0x7D, 0xF4, 0x00, 0x74, 0xDD, 0x8B, 0x45, 0xF4, 0xF6, 0x80, 0xF8, 0x01, 0x00, 0x00,
        0x08, 0x74, 0x17, 0x8B, 0x45, 0xF4, 0x8B, 0x80, 0x18, 0x02, 0x00, 0x00, 0x8B, 0x40, 0x68,
        0x66, 0x83, 0x3C, 0x45, 0x1A, 0x4C, 0x7C, 0x00, 0x00, 0x74, 0xBA, 0x8B, 0x55, 0xFC, 0xFF,
        0x45, 0xFC, 0x8B, 0x45, 0xF4, 0x8B, 0x80, 0x18, 0x02, 0x00, 0x00, 0x8B, 0x40, 0x68, 0x66,
        0x89, 0x14, 0x45, 0xFA, 0x4B, 0x7C, 0x00, 0xEB, 0x9E, 0x66, 0xFF, 0x05, 0xF8, 0x4B, 0x7C,
        0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x30, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xFC, 0x8B, 0x45,
        0xF0, 0xD9, 0x00, 0x8B, 0x45, 0xFC, 0xD8, 0x20, 0xD9, 0x5D, 0xD0, 0x8B, 0x45, 0xF0, 0xD9,
        0x40, 0x04, 0x8B, 0x45, 0xFC, 0xD8, 0x60, 0x04, 0xD9, 0x5D, 0xD4, 0x8B, 0x45, 0xF0, 0xD9,
        0x40, 0x08, 0x8B, 0x45, 0xFC, 0xD8, 0x60, 0x08, 0xD9, 0x5D, 0xD8, 0x8B, 0x45, 0xF0, 0xD9,
        0x40, 0x0C, 0x8B, 0x45, 0xFC, 0xD8, 0x60, 0x0C, 0xD9, 0x5D, 0xDC, 0x8B, 0x45, 0xF0, 0xD9,
        0x00, 0x8B, 0x45, 0xFC, 0xD8, 0x00, 0xD9, 0x5D, 0xE0, 0x8B, 0x45, 0xF0, 0xD9, 0x40, 0x04,
        0x8B, 0x45, 0xFC, 0xD8, 0x40, 0x04, 0xD9, 0x5D, 0xE4, 0x8B, 0x45, 0xF0, 0xD9, 0x40, 0x08,
        0x8B, 0x45, 0xFC, 0xD8, 0x40, 0x08, 0xD9, 0x5D, 0xE8, 0x8B, 0x45, 0xF0, 0xD9, 0x40, 0x0C,
        0x8B, 0x45, 0xFC, 0xD8, 0x40, 0x0C, 0xD9, 0x5D, 0xEC, 0xD9, 0x45, 0xD4, 0xD8, 0xC8, 0xD9,
        0x45, 0xD0, 0xD8, 0xC8, 0xDE, 0xC1, 0xD9, 0x45, 0xD8, 0xD8, 0xC8, 0xDE, 0xC1, 0xD9, 0x45,
        0xDC, 0xD8, 0xC8, 0xDE, 0xC1, 0xD9, 0x5D, 0xF8, 0xD9, 0x45, 0xE4, 0xD8, 0xC8, 0xD9, 0x45,
        0xE0, 0xD8, 0xC8, 0xDE, 0xC1, 0xD9, 0x45, 0xE8, 0xD8, 0xC8, 0xDE, 0xC1, 0xD9, 0x45, 0xEC,
        0xD8, 0xC8, 0xDE, 0xC1, 0xD9, 0x5D, 0xF4, 0xD9, 0x45, 0xF8, 0xD8, 0x5D, 0xF4, 0xDF, 0xE0,
        0x9E, 0x76, 0x30, 0x8B, 0x45, 0xFC, 0x8A, 0x50, 0x03, 0x80, 0xF2, 0x80, 0x88, 0x50, 0x03,
        0x8B, 0x45, 0xFC, 0x8A, 0x70, 0x07, 0x80, 0xF6, 0x80, 0x88, 0x70, 0x07, 0x8B, 0x45, 0xFC,
        0x8A, 0x58, 0x0B, 0x80, 0xF3, 0x80, 0x88, 0x58, 0x0B, 0x8B, 0x45, 0xFC, 0x8A, 0x78, 0x0F,
        0x80, 0xF7, 0x80, 0x88, 0x78, 0x0F, 0x89, 0xEC, 0x5D, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x20, 0x89, 0x45, 0xF8, 0x8D,
        0x7D, 0xEC, 0xBE, 0x28, 0xCF, 0x5C, 0x00, 0xA5, 0xA5, 0xA5, 0x8B, 0x45, 0xF8, 0xF6, 0x80,
        0xA9, 0x05, 0x00, 0x00, 0x02, 0x74, 0x07, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x02, 0x31,
        0xC0, 0x8B, 0x15, 0xF0, 0x4C, 0x7C, 0x00, 0x31, 0xC2, 0x89, 0x55, 0xFC, 0x8B, 0x45, 0xF8,
        0x8B, 0x80, 0x08, 0x08, 0x00, 0x00, 0x89, 0x45, 0xEC, 0xC7, 0x45, 0xF0, 0x00, 0x00, 0x80,
        0x3F, 0x8B, 0x4D, 0xFC, 0x8B, 0x45, 0xF8, 0x8B, 0x90, 0xF8, 0x00, 0x00, 0x00, 0x8B, 0x45,
        0xF8, 0x8D, 0x5D, 0xEC, 0x8D, 0x7D, 0xE0, 0xE8, 0xAA, 0xAD, 0x0D, 0x00, 0x8B, 0x45, 0xF8,
        0x8D, 0x70, 0x4C, 0xA5, 0xA5, 0xA5, 0x8B, 0x45, 0xF8, 0xD9, 0x80, 0x24, 0x08, 0x00, 0x00,
        0x8D, 0x5D, 0xE0, 0x8D, 0x45, 0xE0, 0xD9, 0x00, 0xD8, 0xC9, 0xD9, 0x40, 0x04, 0xD8, 0xCA,
        0xD9, 0x40, 0x08, 0xD8, 0xCB, 0xD9, 0x5B, 0x08, 0xD9, 0x5B, 0x04, 0xD9, 0x1B, 0xDD, 0xC0,
        0x8B, 0x45, 0xF8, 0x8D, 0x75, 0xE0, 0x8D, 0x78, 0x14, 0xA5, 0xA5, 0xA5, 0x8B, 0x45, 0xF8,
        0xC7, 0x40, 0x58, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0xC7, 0x40, 0x5C, 0x00, 0x00,
        0x00, 0x00, 0x8B, 0x45, 0xF8, 0xC7, 0x40, 0x60, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8,
        0x66, 0xC7, 0x80, 0xA4, 0x01, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0xC7, 0x80, 0x10,
        0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0xC7, 0x80, 0x14, 0x05, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0xC7, 0x80, 0xD8, 0x05, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x31, 0xD2, 0x89,
        0x55, 0xFC, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x83, 0x78, 0x28, 0x00,
        0x74, 0x1A, 0x8B, 0x55, 0xFC, 0x8B, 0x52, 0x28, 0x8B, 0x45, 0xF4, 0xE8, 0x92, 0x5B, 0x11,
        0x00, 0x85, 0xC0, 0x74, 0x08, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x28, 0xEB, 0xDA, 0x8B, 0x45,
        0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
];

pub const R617FL_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[],
    &[(97, 0x0041DD20)],
    &[
        (20, 0x0047EE80),
        (55, 0x0047EE80),
        (74, 0x00530080),
        (93, 0x0047EE80),
        (122, 0x0047EE80),
        (151, 0x0047EE80),
        (187, 0x0047EE80),
        (216, 0x0047EE80),
    ],
    &[
        (56, 0x00546FE0),
        (83, 0x0054B9E0),
        (112, 0x00507490),
        (172, 0x0054B9E0),
        (200, 0x00507610),
        (208, 0x00507550),
        (224, 0x0054B9E0),
    ],
    &[],
    &[
        (16, 0x0054F8C0),
        (76, 0x0054F8C0),
        (132, 0x0046EF20),
        (156, 0x0054F8C0),
        (203, 0x0054F8C0),
    ],
    &[
        (18, 0x00523FA0),
        (23, 0x00497DD0),
        (38, 0x00547C8C),
        (52, 0x004A40D0),
        (67, 0x004A4850),
        (84, 0x004A4900),
        (93, 0x004A5700),
        (107, 0x004A5700),
        (112, 0x004A49B0),
        (130, 0x004A3E20),
        (142, 0x004A3FC0),
        (154, 0x004A3810),
        (159, 0x004A4540),
        (169, 0x0049AB30),
        (174, 0x0052C380),
        (192, 0x0049C330),
        (199, 0x00497E40),
        (217, 0x00497E40),
        (222, 0x0049A490),
        (227, 0x0052C380),
        (236, 0x004A3430),
    ],
    &[(67, 0x00401530), (232, 0x00546C28)],
    &[(75, 0x00546C10), (178, 0x00472920)],
    &[(52, 0x0041C590)],
    &[
        (23, 0x004A5700),
        (37, 0x004A5850),
        (110, 0x00547C8C),
        (119, 0x004A5700),
        (157, 0x004A5850),
    ],
    &[],
    &[(97, 0x004F4590)],
    &[(41, 0x00547580)],
];

// ===========================================================================
// Shared helpers
// ===========================================================================

pub fn r617fl_fnv64(data: &[u8]) -> u64 {
    let mut h = 0xCBF2_9CE4_8422_2325u64;
    for &b in data {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

/// Decode the `call rel32` target at `off` in a dumped body.
pub fn r617fl_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let end = off.checked_add(5)?;
    if code.get(off..end)?.first() != Some(&0xE8) {
        return None;
    }
    let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
    Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
}

/// x87 `fistp dword [mem]` under the default round-to-nearest-even control word:
/// in-range values round to nearest-even, NaN/out-of-range give `i32::MIN`.
pub fn r617fl_fistp_i32_f64(x: f64) -> i32 {
    let r = x.round_ties_even();
    if !r.is_finite() || r >= 2_147_483_648.0 || r < -2_147_483_648.0 {
        i32::MIN
    } else {
        r as i32
    }
}

pub type R617flMat3 = [f32; 9];

/// `sub_546FE0`: 3x3 transpose copy (out[i][j] = in[j][i]).
pub fn r617fl_mat_transpose(m: R617flMat3) -> R617flMat3 {
    let mut o = [0.0f32; 9];
    for r in 0..3 {
        for c in 0..3 {
            o[r * 3 + c] = m[c * 3 + r];
        }
    }
    o
}

/// `sub_54B9E0`: 3x3 row-major multiply, same term order as the dumped body.
pub fn r617fl_mat_mul(a: R617flMat3, b: R617flMat3) -> R617flMat3 {
    let mut o = [0.0f32; 9];
    for r in 0..3 {
        for c in 0..3 {
            o[r * 3 + c] = a[r * 3 + 1] * b[3 + c] + a[r * 3] * b[c] + a[r * 3 + 2] * b[6 + c];
        }
    }
    o
}

// ===========================================================================
// 0x00582C40 -- 239 B: fixed-point linear resampling over an f32 table.
// ===========================================================================

pub const R617FL_582C40_SCALE_BITS: u32 = 0x377F_FC9C; // flt_5C8F14, 7/7 dumps
pub const R617FL_582C40_ONE_BITS: u32 = 0x3F80_0000; // flt_5C8F10, 7/7 dumps

fn r617fl_582c40_sample(read: &mut impl FnMut(u32) -> f32, idx: u32, lo: u32) -> f32 {
    let scale = f32::from_bits(R617FL_582C40_SCALE_BITS) as f64;
    let one = f32::from_bits(R617FL_582C40_ONE_BITS) as f64;
    // `fild dword [0x5c8f1a]`: the high 16 bits of lo; the following word at
    // 0x5c8f1c is never written and stays 0 in all dumps.
    let frac = (lo >> 16) as i32 as f64;
    let w = frac * scale;
    let a = read(idx) as f64;
    let b = read(idx.wrapping_add(1)) as f64;
    (b * w + a * (one - w)) as f32
}

fn r617fl_582c40_emit(
    read: &mut impl FnMut(u32) -> f32,
    out: &mut [f32],
    n: &mut usize,
    hi: u32,
    lo: u32,
) {
    let v = r617fl_582c40_sample(read, hi, lo);
    if let Some(slot) = out.get_mut(*n) {
        *slot = v;
    }
    *n += 1;
}

fn r617fl_582c40_advance(hi: &mut u32, lo: &mut u32, step_hi: u32, step_lo: u32) {
    let (nl, carry) = lo.overflowing_add(step_lo);
    *lo = nl;
    *hi = hi.wrapping_add(step_hi).wrapping_add(carry as u32);
}

/// `sub_582C40` @ 0x00582C40 (cdecl, 7 args).
///
/// 64-bit phase `(hi:lo)`; `hi` is the table index, bits 16..31 of `lo` are the
/// signed 16-bit fraction.  Weight = frac * flt_5C8F14 and the result is
/// `f[hi+1]*w + f[hi]*(1-w)`.  Main loop emits two samples per iteration
/// (advancing the phase after each), then the tail emits the remaining ones.
/// Writes the final phase back to `*hi` / `*lo`; returns the samples written.
pub fn r617fl_582c40(
    count: i32,
    mut read: impl FnMut(u32) -> f32,
    out: &mut [f32],
    hi: &mut u32,
    lo: &mut u32,
    step_hi: u32,
    step_lo: u32,
) -> usize {
    let mut h = *hi;
    let mut l = *lo;
    let mut n = 0usize;
    if count > 1 {
        let mut ecx = count - 1;
        loop {
            r617fl_582c40_emit(&mut read, out, &mut n, h, l);
            r617fl_582c40_advance(&mut h, &mut l, step_hi, step_lo);
            r617fl_582c40_emit(&mut read, out, &mut n, h, l);
            r617fl_582c40_advance(&mut h, &mut l, step_hi, step_lo);
            ecx -= 2;
            if ecx <= 0 {
                break;
            }
        }
        ecx += 1;
        while ecx > 0 {
            r617fl_582c40_emit(&mut read, out, &mut n, h, l);
            r617fl_582c40_advance(&mut h, &mut l, step_hi, step_lo);
            ecx -= 1;
        }
    } else {
        let mut ecx = count;
        while ecx > 0 {
            r617fl_582c40_emit(&mut read, out, &mut n, h, l);
            r617fl_582c40_advance(&mut h, &mut l, step_hi, step_lo);
            ecx -= 1;
        }
    }
    *hi = h;
    *lo = l;
    n
}

// ===========================================================================
// 0x0040A560 -- 241 B: spaced-repetition threshold/reward state machine.
// ===========================================================================

pub const R617FL_40A560_7C4D14: [u32; 7] = [0; 7];
/// `dword_5CC594[6*index]` (stride 24) from pairfinal; the eight records are
/// a per-dump permutation of the same threshold/reward pairs.
pub const R617FL_40A560_THRESHOLD: [i32; 8] = [0, 60, 15, 60, 10, 10, 100, 60];
pub const R617FL_40A560_REWARD: [i32; 8] = [0, 96, 128, 96, 192, 192, 96, 96];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R617fl40a560State {
    pub f690: i32,    // +0x690
    pub f5b0: u32,    // +0x5b0: last partner pointer
    pub f694: i32,    // +0x694: streak
    pub f1e8: u32,    // +0x1e8: index into the 24-byte table
    pub flags1f8: u8, // +0x1f8
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R617fl40a560Other {
    pub id: u32,
    pub flags1f8: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R617fl40a560Ret {
    V3,
    A2,
    Check(i32),
}

/// `sub_40A560` @ 0x0040A560 (`eax=v3, edx=a2, ecx=a3`).
pub fn r617fl_40a560(
    v3: &mut R617fl40a560State,
    a2: &R617fl40a560Other,
    g_7c4d14: u32,
    mut check_41dd20: impl FnMut(&mut R617fl40a560State, &R617fl40a560Other) -> i32,
) -> R617fl40a560Ret {
    if g_7c4d14 != 0 {
        return R617fl40a560Ret::V3;
    }
    if v3.f690 > 0 {
        return R617fl40a560Ret::V3;
    }
    if (a2.flags1f8 & 4) == 0 {
        return R617fl40a560Ret::A2;
    }
    if (v3.flags1f8 & 8) == 0 {
        return R617fl40a560Ret::V3;
    }
    if (a2.flags1f8 & 0x20) != 0 {
        return R617fl40a560Ret::A2;
    }
    let r = check_41dd20(v3, a2);
    if r != 0 {
        return R617fl40a560Ret::Check(r);
    }
    v3.f690 = 0;
    if v3.f5b0 != a2.id {
        v3.f5b0 = a2.id;
        v3.f694 = 0;
    }
    v3.f694 += 1;
    let idx = v3.f1e8 as usize;
    if idx < 8 && v3.f694 > R617FL_40A560_THRESHOLD[idx] {
        v3.f690 = R617FL_40A560_REWARD[idx];
        v3.f694 = 0;
    }
    R617fl40a560Ret::V3
}

// ===========================================================================
// 0x0048DF60 -- 241 B: menu button flag/title fixup.
// ===========================================================================

pub const R617FL_48DF60_PRESET: &[u8] = b"presetButton";
pub const R617FL_48DF60_MENUTITLE: &[u8] = b"menuTitle";
pub const R617FL_48DF60_MIRROR: &[u8] = b"mirrorButton";
pub const R617FL_48DF60_OPPONENT: &[u8] = b"opponentListButton";
pub const R617FL_48DF60_COPRADAR: &[u8] = b"copRadarListButton";
pub const R617FL_48DF60_SPLITTIME: &[u8] = b"splittimeButton";
pub const R617FL_48DF60_DAMAGE: &[u8] = b"damageListButton";
pub const R617FL_48DF60_NAMES: [&[u8]; 7] = [
    R617FL_48DF60_PRESET,
    R617FL_48DF60_MENUTITLE,
    R617FL_48DF60_MIRROR,
    R617FL_48DF60_OPPONENT,
    R617FL_48DF60_COPRADAR,
    R617FL_48DF60_SPLITTIME,
    R617FL_48DF60_DAMAGE,
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R617fl48df60Button {
    pub name: &'static [u8],
    pub flags: u8,  // +8
    pub title: i32, // +0x58
}

/// `sub_48DF60` @ 0x0048DF60 (`eax=a1, edx=menu`).
pub fn r617fl_48df60(
    a1: i32,
    menu: &mut [R617fl48df60Button],
    mut make_title: impl FnMut() -> i32,
) -> Option<usize> {
    let find = |menu: &[R617fl48df60Button], name: &[u8]| -> Option<usize> {
        menu.iter().position(|b| b.name == name)
    };
    if let Some(i) = find(menu, R617FL_48DF60_PRESET) {
        menu[i].flags &= 0x7F;
    }
    if a1 != 2 {
        if let Some(i) = find(menu, R617FL_48DF60_MENUTITLE) {
            menu[i].title = make_title();
        }
    }
    if let Some(i) = find(menu, R617FL_48DF60_MIRROR) {
        menu[i].flags &= 0x7F;
    }
    if let Some(i) = find(menu, R617FL_48DF60_OPPONENT) {
        menu[i].flags &= 0x7E;
    }
    if let Some(i) = find(menu, R617FL_48DF60_COPRADAR) {
        menu[i].flags |= 0x80;
        menu[i].flags &= 0xFE;
    }
    if let Some(i) = find(menu, R617FL_48DF60_SPLITTIME) {
        menu[i].flags &= 0xFE;
    }
    let result = find(menu, R617FL_48DF60_DAMAGE);
    if let Some(i) = result {
        menu[i].flags &= 0xFE;
    }
    result
}

// ===========================================================================
// 0x005076B0 -- 241 B: matrix geometric series accumulation.
// ===========================================================================

pub const R617FL_5076B0_IDENTITY_BITS: [u32; 9] =
    [0x3F80_0000, 0, 0, 0, 0x3F80_0000, 0, 0, 0, 0x3F80_0000];
pub const R617FL_5076B0_WEIGHT_BITS: [u32; 10] = [
    0x3F80_0000,
    0xBF00_0000,
    0x3EC0_0000,
    0xBEA0_0000,
    0x3E8C_0000,
    0xBE7C_0000,
    0x3E67_0000,
    0xBE56_8000,
    0x3E49_1800,
    0xBE3D_EC00,
];

/// `sub_5076B0` @ 0x005076B0 (`eax=a1, edx=a2, ecx=a3`).
///
/// v12 = transpose(a3) * a1; v9 = v12 - identity; v10 = identity; v13 = identity.
/// For i in 1..n (n = max(a2,10)): v10 = v10*v9; v12 = v10*weights[i];
/// v13 += v12.  Finally a1 = a1 * v13.
pub fn r617fl_5076b0(
    a1: &mut R617flMat3,
    a2: i32,
    a3: &R617flMat3,
    identity: &R617flMat3,
    weights: &[f32],
) -> i32 {
    let n = if a2 <= 10 { 10 } else { a2 };
    let mut v12 = r617fl_mat_transpose(*a3);
    v12 = r617fl_mat_mul(v12, *a1);
    let mut v9 = [0.0f32; 9];
    for i in 0..9 {
        v9[i] = v12[i] - identity[i];
    }
    let mut v10 = *identity;
    let mut v13 = *identity;
    let mut i: i32 = 1;
    while (i as f32) < (n as f32) {
        v10 = r617fl_mat_mul(v10, v9);
        // sub_507610 writes v10 * weights[i] into v12; sub_507550 then adds
        // that product into v13, so v13 accumulates the geometric series.
        let mut scaled = [0.0f32; 9];
        for k in 0..9 {
            scaled[k] = v10[k] * weights[i as usize];
        }
        for k in 0..9 {
            v13[k] += scaled[k];
        }
        i += 1;
    }
    *a1 = r617fl_mat_mul(*a1, v13);
    n
}

// ===========================================================================
// 0x004C6380 -- 243 B: transform a packed 16.16 fixed-point vector using a
// 84-byte car record scaled by flt_598DF5 = 65536.0.
// ===========================================================================

pub const R617FL_4C6380_SCALE_BITS: u32 = 0x4780_0000; // 65536.0f, 7/7 dumps
pub const R617FL_4C6380_REC0_BITS: [u32; 3] = [0xBF66_E200, 0xBD4B_D000, 0x3FF3_C880];

/// `sub_4C6380` @ 0x004C6380 (`eax=a1, esi=a2`).
///
/// `a1` is five 16-bit words: word 1 is the record index (`*a1 >> 16`), words
/// 2..4 are the signed high words of the packed fixed-point coordinates.  Each
/// output is `(word << 8) + fistp(record_component * 65536.0)`.
pub fn r617fl_4c6380(a1: &[u16; 5], rec: [f32; 3], scale: f32) -> [i32; 3] {
    let mut out = [0i32; 3];
    for k in 0..3 {
        let base = (a1[2 + k] as i16 as i32) << 8;
        let add = r617fl_fistp_i32_f64(rec[k] as f64 * scale as f64);
        out[k] = base.wrapping_add(add);
    }
    out
}

// ===========================================================================
// 0x0046EF20 -- 245 B: virtual "set event/state" dispatch by index.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R617fl46ef20Globals {
    pub g_689440: u32,
    pub g_689444: u32,
    pub table_689448: [u32; 16],
}

/// `sub_46EF20` @ 0x0046EF20 (`eax=a1, edx=a2`).
///
/// First `sub_54F8C0()` must be non-zero.  a1<16: if table[a1] != 0 call its
/// vtable+0x34(entry, sub_54F8C0(a2)) and fail on non-zero.  a1==16 recurses
/// over 0..16.  a1==17/18 use g_689440 / g_689444.  Returns 1 on success.
pub fn r617fl_46ef20(
    a1: i32,
    a2: i32,
    g: &R617fl46ef20Globals,
    f_54f8c0: &mut dyn FnMut(Option<i32>) -> i32,
    vt_34: &mut dyn FnMut(u32, i32) -> i32,
) -> i32 {
    if f_54f8c0(None) == 0 {
        return 0;
    }
    if a1 < 16 {
        let obj = g.table_689448[a1 as usize];
        if obj != 0 {
            let v5 = f_54f8c0(Some(a2));
            if vt_34(obj, v5) != 0 {
                return 0;
            }
        }
        return 1;
    }
    match a1 {
        16 => {
            for i in 0..16 {
                r617fl_46ef20(i, a2, g, f_54f8c0, vt_34);
            }
        }
        17 => {
            let v7 = f_54f8c0(Some(a2));
            if vt_34(g.g_689440, v7) != 0 {
                return 0;
            }
        }
        18 => {
            let v9 = f_54f8c0(Some(a2));
            if vt_34(g.g_689444, v9) != 0 {
                return 0;
            }
        }
        _ => {}
    }
    1
}

// ===========================================================================
// 0x004A4B50 -- 245 B: one-shot game subsystem initialisation.
// ===========================================================================

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R617fl4a4b50Call {
    pub target: u32,
    pub eax: u32,
    pub edx: u32,
    pub ecx: u32,
    pub ebx: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R617fl4a4b50State {
    pub g_7c4be4: u32,
    pub g_7c4bf4: u32,
    pub g_7c4bec: u32,
    pub g_741410: u32,
}

/// `sub_4A4B50` @ 0x004A4B50.  `call` records each callee invocation and returns
/// its eax value (only 0x4A4540 and 0x52C380 are consumed here).
pub fn r617fl_4a4b50(st: &mut R617fl4a4b50State, mut call: impl FnMut(R617fl4a4b50Call) -> u32) {
    if st.g_7c4be4 != 0 {
        return;
    }
    call(R617fl4a4b50Call {
        target: 0x0052_3FA0,
        ..Default::default()
    });
    call(R617fl4a4b50Call {
        target: 0x0049_7DD0,
        ..Default::default()
    });
    call(R617fl4a4b50Call {
        target: 0x0054_7C8C,
        eax: 0x0074_140C,
        edx: 8,
        ..Default::default()
    });
    if st.g_7c4bf4 == 3 {
        call(R617fl4a4b50Call {
            target: 0x004A_40D0,
            ..Default::default()
        });
    }
    call(R617fl4a4b50Call {
        target: 0x004A_4850,
        eax: 0x0072_B984,
        edx: 0x0074_1404,
        ..Default::default()
    });
    call(R617fl4a4b50Call {
        target: 0x004A_4900,
        eax: 0x0073_66C4,
        edx: 0x0074_1408,
        ..Default::default()
    });
    call(R617fl4a4b50Call {
        target: 0x004A_5700,
        edx: 1,
        ebx: 1,
        ..Default::default()
    });
    call(R617fl4a4b50Call {
        target: 0x004A_5700,
        edx: 1,
        ebx: 1,
        ..Default::default()
    });
    call(R617fl4a4b50Call {
        target: 0x004A_49B0,
        ..Default::default()
    });
    match st.g_7c4bf4 {
        1 => {
            call(R617fl4a4b50Call {
                target: 0x004A_3E20,
                ..Default::default()
            });
        }
        2 => {
            call(R617fl4a4b50Call {
                target: 0x004A_3FC0,
                ..Default::default()
            });
        }
        4 => {
            call(R617fl4a4b50Call {
                target: 0x004A_3810,
                ..Default::default()
            });
        }
        _ => {}
    }
    st.g_741410 = call(R617fl4a4b50Call {
        target: 0x004A_4540,
        ..Default::default()
    });
    call(R617fl4a4b50Call {
        target: 0x0049_AB30,
        ..Default::default()
    });
    if call(R617fl4a4b50Call {
        target: 0x0052_C380,
        ..Default::default()
    }) == 0
    {
        if st.g_7c4bf4 != 3 {
            call(R617fl4a4b50Call {
                target: 0x0049_C330,
                ..Default::default()
            });
        }
        call(R617fl4a4b50Call {
            target: 0x0049_7E40,
            ..Default::default()
        });
        if st.g_7c4bec == 1 {
            call(R617fl4a4b50Call {
                target: 0x0049_7E40,
                eax: 1,
                ..Default::default()
            });
        }
    }
    call(R617fl4a4b50Call {
        target: 0x0049_A490,
        ..Default::default()
    });
    if call(R617fl4a4b50Call {
        target: 0x0052_C380,
        ..Default::default()
    }) == 0
    {
        call(R617fl4a4b50Call {
            target: 0x004A_3430,
            ..Default::default()
        });
    }
}

// ===========================================================================
// 0x00402970 -- 247 B: scoring / priority value for a racer.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R617fl402970A2 {
    pub id: u32,
    pub f2ac: u32, // +0x2ac
    pub f1f8: u8,  // +0x1f8
    pub f5a9: u8,  // +0x1449
    pub f5b4: u32, // +0x1460 -> v8
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R617fl402970A1 {
    pub f774: u32, // +0x774
    pub p_c: u32,  // [f774+0xc]
    pub q_10: u32, // [[f774+0xc]+0x10]
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R617fl402970V8 {
    pub f64: i32, // +0x64
    pub f24: i32, // +0x24
    pub f3c: i32, // +0x3c
    pub f14: i32, // +0x14
    pub f28: i32, // +0x28
    pub f2c: f32, // +0x2c
}

/// `sub_402970` @ 0x00402970 (`eax=a1, edx=a2`).
pub fn r617fl_402970(
    a1: Option<&R617fl402970A1>,
    a2: &R617fl402970A2,
    v8: &R617fl402970V8,
    mut check_401530: impl FnMut(&R617fl402970A2, &R617fl402970V8) -> i32,
) -> i32 {
    let mut v9: i32 = 1;
    if a2.f2ac == 4 {
        return 0;
    }
    if v8.f64 != 0 {
        return 0;
    }
    if check_401530(a2, v8) == 0 {
        return 0;
    }
    if let Some(a1) = a1 {
        if a1.f774 != 0 && a1.p_c != 0 && a1.q_10 == a2.id {
            v9 = 101;
        }
    }
    if v8.f24 != 0 {
        v9 += 100;
    }
    if (a2.f1f8 & 4) != 0 {
        v9 += 10;
    }
    if (a2.f5a9 & 1) != 0 {
        v9 += 200;
    }
    if v8.f3c < 8 {
        let sum = v9 + 4 * v8.f14 + 3 * v8.f28;
        return (sum as f64 + v8.f2c as f64).round_ties_even() as i32;
    }
    v9
}

// ===========================================================================
// 0x004C6F40 -- 247 B: validate a replay header and resolve its tag records.
// ===========================================================================

pub const R617FL_4C6F40_MAGIC: u32 = 0x18A4; // 6308
pub const R617FL_4C6F40_TAGS_PAIRFINAL: [i32; 8] = [10, 7, 6, 10, 15, 0, 10, 6];
pub const R617FL_4C6F40_VALUES_PAIRFINAL: [u32; 8] = [16, 1, 31, 16, 14, 6, 16, 31];
/// Resolver result observed in all seven dumps: tag -> stored value.
pub const R617FL_4C6F40_RESOLVE: [(i32, u32); 5] = [(0, 6), (6, 31), (7, 1), (10, 16), (15, 14)];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R617fl4c6f40Record {
    pub value: u32, // +0x1170
    pub tag: i32,   // +0x1174
}

/// `sub_4C6F40` @ 0x004C6F40 (`eax=a1`).  Record stride is 112 bytes; the
/// caller's count lives at +0x1140 and is modelled by the slice length.
pub fn r617fl_4c6f40(
    magic: u32,
    records: &mut [R617fl4c6f40Record],
    mut resolve: impl FnMut(u32) -> Option<i32>,
) -> i32 {
    if magic != R617FL_4C6F40_MAGIC {
        return 0;
    }
    for r in records.iter_mut() {
        if r.tag < 0 || r.tag > 0x31 {
            r.value = 0xFFFF_FFFF;
        } else {
            match resolve(r.tag as u32) {
                Some(v) => r.value = v as u32,
                None => return 0,
            }
        }
    }
    1
}

// ===========================================================================
// 0x0040FE70 -- 248 B: move a float toward a target with clamping.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R617fl40fe70State {
    pub byte_5a9: u8,
    pub byte_5aa: u8,
    pub f808: f32, // target
    pub f828: f32, // current
    pub f_f8: u32, // +0xf8
}

/// `sub_40FE70` @ 0x0040FE70 (`eax=a1, ecx=a2, float a3` on stack).
pub fn r617fl_40fe70(
    st: &mut R617fl40fe70State,
    mut compute_41c590: impl FnMut(u32, bool) -> f32,
    a3: f32,
) {
    if (st.byte_5a9 as i8) < 0 {
        st.f808 = compute_41c590(st.f_f8, (st.byte_5aa & 1) != 0);
        st.f828 = st.f808;
        return;
    }
    if st.f828 == st.f808 {
        return;
    }
    if st.f828 >= st.f808 {
        st.f828 -= a3;
        if st.f828 >= st.f808 {
            return;
        }
    } else {
        st.f828 += a3;
        if st.f828 > st.f808 {
            st.f828 = st.f808;
        }
        return;
    }
    st.f828 = st.f808;
}

// ===========================================================================
// 0x004A3FC0 -- 248 B: rebuild the 0x7C4BF8 slot table.
// ===========================================================================

pub const R617FL_4A3FC0_741404: [u32; 7] = [0; 7];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R617fl4a3fc0Obj {
    pub idx: usize,     // [[obj+0x218]+0x68]
    pub flags_1f8: u8,  // +0x1f8
    pub state_2ac: u32, // +0x2ac
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R617fl4a3fc0State {
    pub word_7c4bf8: u16,
    pub map_7c4bfa: [u16; 16],
    pub words_7c4c1a: [u16; 16],
    pub g_741404: i32,
}

/// `sub_4A3FC0` @ 0x004A3FC0.  `lookup(eax,edx,ecx,ebx)` stands in for
/// `sub_4A5850`; `memset_547c8c(dst, size)` for the 32-byte clear.
pub fn r617fl_4a3fc0(
    st: &mut R617fl4a3fc0State,
    objs: &mut [R617fl4a3fc0Obj],
    mut lookup: impl FnMut(u32, u32, u32, u32) -> Option<usize>,
    mut call_4a5700: impl FnMut(u32, u32, u32),
    mut memset_547c8c: impl FnMut(u32, u32),
) -> i32 {
    call_4a5700(0, 1, 1);
    if let Some(i) = lookup(0, 0, 0, 0x20) {
        if st.g_741404 > 1 {
            let idx = objs[i].idx;
            st.words_7c4c1a[idx] = 0;
            objs[i].state_2ac = 2;
        }
    }
    memset_547c8c(0x007C_4BFA, 0x20);
    st.map_7c4bfa = [0u16; 16];
    call_4a5700(0, 1, 1);
    let mut v8: u16 = 0;
    let mut i: i32 = 0;
    while i <= 8 {
        if let Some(idx) = lookup(0, i as u32, 0, 0) {
            let o = objs[idx];
            if (o.flags_1f8 & 8) == 0 || st.words_7c4c1a[o.idx] != 0 {
                st.map_7c4bfa[o.idx] = v8;
                v8 = v8.wrapping_add(1);
            }
        }
        i += 1;
    }
    st.word_7c4bf8 = st.word_7c4bf8.wrapping_add(1);
    8
}

// ===========================================================================
// 0x00506FB0 -- 251 B: flip the sign of a homogeneous vec4 when |a1-a2|^2 >
// |a1+a2|^2 (i.e. the two vectors point to opposite hemispheres).
// ===========================================================================

/// `sub_506FB0` @ 0x00506FB0 (`eax=a1, edx=a2`).
pub fn r617fl_506fb0(a1: [f32; 4], a2: &mut [f32; 4]) {
    let mut d = [0.0f32; 4];
    let mut s = [0.0f32; 4];
    for i in 0..4 {
        d[i] = a1[i] - a2[i];
        s[i] = a1[i] + a2[i];
    }
    let v11 = d[1] * d[1] + d[0] * d[0] + d[2] * d[2] + d[3] * d[3];
    let v10 = s[1] * s[1] + s[0] * s[0] + s[2] * s[2] + s[3] * s[3];
    if v11 > v10 {
        for x in a2.iter_mut() {
            *x = f32::from_bits(x.to_bits() ^ 0x8000_0000);
        }
    }
}

// ===========================================================================
// 0x00419780 -- 252 B: apply per-racer model scaling and clear transient state.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R617fl419780State {
    pub byte_5a9: u8,
    pub f_f8: u32,
    pub f_808: f32,
    pub f_4c: [f32; 3],
    pub f_824: f32,
    pub f_14: [f32; 3],
    pub f_58: u32,
    pub f_5c: u32,
    pub f_60: u32,
    pub f_1a4: u16,
    pub f_510: u32,
    pub f_514: u32,
    pub f_5d8: u32,
}

/// `sub_419780` @ 0x00419780 (`eax=a1`).
pub fn r617fl_419780(
    st: &mut R617fl419780State,
    g_7c4cf0: u32,
    c5ccf28: [f32; 3],
    mut f_4f4590: impl FnMut(&mut R617fl419780State, u32, i32, [f32; 3]),
) {
    let bit = ((st.byte_5a9 & 2) != 0) as i32;
    let flag = bit ^ (g_7c4cf0 as i32);
    let local = [st.f_808, f32::from_bits(0x3F80_0000), c5ccf28[2]];
    f_4f4590(st, st.f_f8, flag, local);
    let v1 = st.f_824;
    for k in 0..3 {
        st.f_14[k] = st.f_4c[k] * v1;
    }
    st.f_58 = 0;
    st.f_5c = 0;
    st.f_60 = 0;
    st.f_1a4 = 0;
    st.f_510 = 0;
    st.f_514 = 0;
    st.f_5d8 = 0;
}

// ===========================================================================
// 0x004319C0 -- 65 B: find the predecessor of the first node whose successor's
// name matches `a1`, or the tail node when there is no match.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R617fl4319c0Node {
    pub name: &'static [u8], // bytes at node+0 (next node is compared as a string)
    pub next: Option<usize>, // +0x28
}

/// `sub_4319C0` @ 0x004319C0 (`eax=a1, edx=a2`).  The successor pointer is
/// also passed to `stricmp_`, so the successor node starts with its name.
pub fn r617fl_4319c0(name: &[u8], nodes: &[R617fl4319c0Node], head: usize) -> usize {
    let mut cur = head;
    loop {
        match nodes[cur].next {
            None => return cur,
            Some(next) => {
                if name.eq_ignore_ascii_case(nodes[next].name) {
                    return cur;
                }
                cur = next;
            }
        }
    }
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    fn r617fl_bits_f32(bits: u32) -> f32 {
        f32::from_bits(bits)
    }

    #[test]
    fn r617fl_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(R617FL_NAMES.len(), 14);
        assert_eq!(R617FL_EAS.len(), 14);
        assert_eq!(R617FL_SIZES.len(), 14);
        assert_eq!(R617FL_CODE_SHA256.len(), 14);
        assert_eq!(R617FL_CODE_FNV64.len(), 14);
        assert_eq!(R617FL_CODE.len(), 14);
        assert_eq!(R617FL_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R617FL_CODE[i].len(),
                R617FL_SIZES[i] as usize,
                "{}",
                R617FL_NAMES[i]
            );
            assert_eq!(
                r617fl_fnv64(R617FL_CODE[i]),
                R617FL_CODE_FNV64[i],
                "{}",
                R617FL_NAMES[i]
            );
            assert_eq!(R617FL_CODE_SHA256[i].len(), 64);
            for &(off, target) in R617FL_DIRECT_CALLS[i] {
                assert_eq!(
                    r617fl_call_target(R617FL_CODE[i], R617FL_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R617FL_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 54);
        assert_eq!(R617FL_EAS[0], 0x0058_2C40);
        assert_eq!(R617FL_SIZES[0], 239);
        assert_eq!(R617FL_EAS[13], 0x0043_19C0);
        assert_eq!(R617FL_SIZES[13], 65);
        assert_eq!(R617FL_SIZES.iter().sum::<u16>(), 3253);
        // immediates pinned in the dumped bodies
        assert_eq!(&R617FL_CODE[0][0x2D..0x31], &[0xDB, 0x05, 0x1A, 0x8F]); // fild [5C8F1A]
        assert_eq!(&R617FL_CODE[1][0x5C..0x60], &[0xBA, 0x64, 0x00, 0x00]); // mov edx,100
        assert_eq!(&R617FL_CODE[2][0x0F..0x13], &[0xBA, 0x70, 0x6C, 0x59]); // presetButton
        assert_eq!(&R617FL_CODE[3][0x46..0x4B], &[0xB9, 0x09, 0x00, 0x00, 0x00]); // mov ecx,9
        assert_eq!(&R617FL_CODE[4][0x23..0x27], &[0xA1, 0xA4, 0xF1, 0x64]); // dword_64F1A4
        assert_eq!(&R617FL_CODE[5][0x91..0x96], &[0xA1, 0x40, 0x94, 0x68, 0x00]); // dword_689440
        assert_eq!(&R617FL_CODE[6][0x05..0x0A], &[0x83, 0x3D, 0xE4, 0x4B, 0x7C]); // dword_7C4BE4
        assert_eq!(
            &R617FL_CODE[7][0x22..0x28],
            &[0x83, 0xB8, 0xAC, 0x02, 0x00, 0x00]
        ); // +0x2ac
        assert_eq!(&R617FL_CODE[8][0x0F..0x14], &[0x81, 0x38, 0xA4, 0x18, 0x00]); // cmp 0x18A4
        assert_eq!(&R617FL_CODE[9][0x0D..0x11], &[0xF6, 0x80, 0xA9, 0x05]); // +0x5a9
        assert_eq!(
            &R617FL_CODE[10][0xE0..0xE8],
            &[0x66, 0x89, 0x14, 0x45, 0xFA, 0x4B, 0x7C, 0x00]
        ); // map[0x7C4BFA]
        assert_eq!(
            &R617FL_CODE[11][0xBE..0xC3],
            &[0xD8, 0x5D, 0xF4, 0xDF, 0xE0]
        ); // fcomp [ebp-0xc]
        assert_eq!(
            &R617FL_CODE[12][0xC3..0xC8],
            &[0x66, 0xC7, 0x80, 0xA4, 0x01]
        ); // +0x1a4
        assert_eq!(&R617FL_CODE[13][0x1A..0x1E], &[0x83, 0x78, 0x28, 0x00]); // cmp [eax+0x28],0
    }

    #[test]
    fn r617fl_582c40_interpolates_fixed_point_phase_and_carries() {
        assert_eq!(R617FL_582C40_SCALE_BITS, 0x377F_FC9C);
        assert_eq!(R617FL_582C40_ONE_BITS, 0x3F80_0000);
        // frac = 0x8000 -> w = 0.49997413; table (0,100) -> 49.9974136
        let mut out = [0.0f32; 4];
        let mut hi = 0u32;
        let mut lo = 0x8000_0000u32;
        let n = r617fl_582c40(
            1,
            |i| [0.0, 100.0, 0.0][i as usize],
            &mut out,
            &mut hi,
            &mut lo,
            0,
            0,
        );
        assert_eq!(n, 1);
        assert!((out[0] - 49.9974136).abs() < 1e-4, "{}", out[0]);
        assert_eq!(out[0].to_bits(), 0x4247_FD5A);
        assert_eq!((hi, lo), (0, 0x8000_0000));
        // count=4 with step 0.5 in 16.16: 50,100,50,0 and hi carries.
        let mut out = [0.0f32; 4];
        let mut hi = 0u32;
        let mut lo = 0x8000_0000u32;
        let n = r617fl_582c40(
            4,
            |i| [0.0, 100.0, 0.0, 0.0][i as usize],
            &mut out,
            &mut hi,
            &mut lo,
            0,
            0x8000_0000,
        );
        assert_eq!(n, 4);
        assert!((out[0] - 49.9974136).abs() < 1e-4);
        assert!((out[1] - 100.0).abs() < 1e-5, "{}", out[1]);
        assert!((out[2] - 50.002586).abs() < 1e-3, "{}", out[2]);
        assert!((out[3] - 0.0).abs() < 1e-5, "{}", out[3]);
        assert_eq!((hi, lo), (2, 0x8000_0000));
        // count=0 writes nothing and keeps the phase.
        let mut out = [7.0f32; 1];
        let mut hi = 3u32;
        let mut lo = 0x1234_5678u32;
        assert_eq!(
            r617fl_582c40(0, |_| 1.0, &mut out, &mut hi, &mut lo, 1, 2),
            0
        );
        assert_eq!((hi, lo), (3, 0x1234_5678));
        assert_eq!(out[0], 7.0);
        // count=3 takes the two-sample loop plus one tail sample.
        let mut out = [0.0f32; 3];
        let mut hi = 0u32;
        let mut lo = 0u32;
        assert_eq!(
            r617fl_582c40(
                3,
                |i| i as f32 * 10.0,
                &mut out,
                &mut hi,
                &mut lo,
                0,
                0x8000_0000
            ),
            3
        );
        assert_eq!(out[0], 0.0);
        assert!((out[1] - 4.9997413).abs() < 1e-4, "{}", out[1]);
        assert_eq!(out[2], 10.0);
    }

    #[test]
    fn r617fl_40a560_dump_flags_and_threshold_table() {
        assert_eq!(R617FL_40A560_7C4D14, [0u32; 7]);
        assert_eq!(R617FL_40A560_THRESHOLD[1], 60);
        assert_eq!(R617FL_40A560_REWARD[1], 96);
        // pairfinal racer slot 0: f690=0, flags=5 (bit 8 clear) -> early V3.
        let mut st = R617fl40a560State {
            f690: 0,
            f5b0: 0,
            f694: 0,
            f1e8: 0,
            flags1f8: 5,
        };
        let other = R617fl40a560Other {
            id: 0x1122,
            flags1f8: 5,
        };
        let ret = r617fl_40a560(&mut st, &other, R617FL_40A560_7C4D14[0], |_, _| {
            panic!("check")
        });
        assert_eq!(ret, R617fl40a560Ret::V3);
        assert_eq!(st.f694, 0);
        // passes the guards: streak 60 -> 61 > threshold 60 -> reward 96, reset.
        let mut st = R617fl40a560State {
            f690: 0,
            f5b0: 0x1122,
            f694: 60,
            f1e8: 1,
            flags1f8: 8,
        };
        let other = R617fl40a560Other {
            id: 0x1122,
            flags1f8: 4,
        };
        let ret = r617fl_40a560(&mut st, &other, 0, |_, _| 0);
        assert_eq!(ret, R617fl40a560Ret::V3);
        assert_eq!(st.f690, 96);
        assert_eq!(st.f694, 0);
        // new partner resets the streak before the increment.
        let mut st = R617fl40a560State {
            f690: 0,
            f5b0: 0x9999,
            f694: 60,
            f1e8: 1,
            flags1f8: 8,
        };
        let ret = r617fl_40a560(&mut st, &other, 0, |_, _| 0);
        assert_eq!(ret, R617fl40a560Ret::V3);
        assert_eq!((st.f5b0, st.f694, st.f690), (0x1122, 1, 0));
        // failed 41DD20 check returns its value untouched.
        let mut st = R617fl40a560State {
            f690: 0,
            f5b0: 0,
            f694: 0,
            f1e8: 0,
            flags1f8: 8,
        };
        assert_eq!(
            r617fl_40a560(&mut st, &other, 0, |_, _| 7),
            R617fl40a560Ret::Check(7)
        );
        // a2 with 0x20 set returns a2; global gate returns V3.
        let other20 = R617fl40a560Other {
            id: 1,
            flags1f8: 0x24,
        };
        assert_eq!(
            r617fl_40a560(&mut st, &other20, 0, |_, _| panic!()),
            R617fl40a560Ret::A2
        );
        assert_eq!(
            r617fl_40a560(&mut st, &other, 1, |_, _| panic!()),
            R617fl40a560Ret::V3
        );
    }

    #[test]
    fn r617fl_48df60_dump_menu_names_and_flag_edits() {
        assert_eq!(R617FL_48DF60_NAMES[0], b"presetButton");
        assert_eq!(R617FL_48DF60_NAMES[6], b"damageListButton");
        let mut menu: Vec<R617fl48df60Button> = R617FL_48DF60_NAMES
            .iter()
            .map(|n| R617fl48df60Button {
                name: *n,
                flags: 0xFF,
                title: 0,
            })
            .collect();
        let mut made = 0;
        let ret = r617fl_48df60(0, &mut menu, || {
            made += 1;
            0x4D5
        });
        assert_eq!(made, 1);
        assert_eq!(ret, Some(6));
        assert_eq!(menu[0].flags, 0x7F); // preset
        assert_eq!(menu[1].title, 0x4D5); // menuTitle
        assert_eq!(menu[1].flags, 0xFF);
        assert_eq!(menu[2].flags, 0x7F); // mirror
        assert_eq!(menu[3].flags, 0x7E); // opponent: clear bits 7 and 0
        assert_eq!(menu[4].flags, 0xFE); // copradar: set bit 7, clear bit 0
        assert_eq!(menu[5].flags, 0xFE); // splittime
        assert_eq!(menu[6].flags, 0xFE); // damage
                                         // a1 == 2 skips menuTitle
        let mut menu2 = menu.clone();
        let ret = r617fl_48df60(2, &mut menu2, || panic!("title"));
        assert_eq!(ret, Some(6));
        assert_eq!(menu2[1].title, 0x4D5);
        // empty menu -> None
        assert_eq!(r617fl_48df60(0, &mut [], || panic!()), None);
    }

    #[test]
    fn r617fl_5076b0_dump_identity_and_weight_series() {
        let identity: R617flMat3 =
            std::array::from_fn(|i| r617fl_bits_f32(R617FL_5076B0_IDENTITY_BITS[i]));
        let weights: Vec<f32> = R617FL_5076B0_WEIGHT_BITS
            .iter()
            .map(|&b| r617fl_bits_f32(b))
            .collect();
        assert_eq!(identity, [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
        assert_eq!(weights[1], -0.5);
        assert_eq!(weights[9], -0.1854705810546875);
        // a1 = I, a3 = I -> v12 = I, v9 = 0, v13 = I -> result I.
        let mut a1 = identity;
        assert_eq!(
            r617fl_5076b0(&mut a1, 10, &identity, &identity, &weights),
            10
        );
        assert_eq!(a1, identity);
        // a1 = 2I, a3 = I -> diag(2 * (2 + sum(weights[1..=9])))
        let mut a1 = [0.0f32; 9];
        for i in 0..3 {
            a1[i * 3 + i] = 2.0;
        }
        r617fl_5076b0(&mut a1, 10, &identity, &identity, &weights);
        let expect = 2.0f32 * (1.0f32 + weights[1..10].iter().sum::<f32>());
        assert!((a1[0] - expect).abs() < 1e-5, "{} vs {}", a1[0], expect);
        assert_eq!(a1[0].to_bits(), 0x3F9D_EB00);
        assert_eq!(a1[4], a1[0]);
        assert_eq!(a1[8], a1[0]);
        assert_eq!(a1[1], 0.0);
        // transpose copy (sub_546FE0)
        let m: R617flMat3 = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0];
        assert_eq!(
            r617fl_mat_transpose(m),
            [1.0, 4.0, 7.0, 2.0, 5.0, 8.0, 3.0, 6.0, 9.0]
        );
        assert_eq!(r617fl_mat_mul(identity, m), m);
        // a2=3 still clamps n to 10, so the same result as a2=10.
        let mut b = a1;
        let mut c = a1;
        r617fl_5076b0(&mut b, 3, &identity, &identity, &weights);
        r617fl_5076b0(&mut c, 10, &identity, &identity, &weights);
        assert_eq!(b, c);
    }

    #[test]
    fn r617fl_4c6380_dump_record_and_fixed_point_shift() {
        assert_eq!(R617FL_4C6380_SCALE_BITS, 0x4780_0000);
        let scale = r617fl_bits_f32(R617FL_4C6380_SCALE_BITS);
        assert_eq!(scale, 65536.0);
        let rec = [
            r617fl_bits_f32(R617FL_4C6380_REC0_BITS[0]),
            r617fl_bits_f32(R617FL_4C6380_REC0_BITS[1]),
            r617fl_bits_f32(R617FL_4C6380_REC0_BITS[2]),
        ];
        assert_eq!(rec[0], -0.901885986328125);
        assert_eq!(rec[1], -0.0497589111328125);
        assert_eq!(rec[2], 1.9045562744140625);
        let scaled = [
            r617fl_fistp_i32_f64(rec[0] as f64 * scale as f64),
            r617fl_fistp_i32_f64(rec[1] as f64 * scale as f64),
            r617fl_fistp_i32_f64(rec[2] as f64 * scale as f64),
        ];
        assert_eq!(scaled, [-59106, -3261, 124817]);
        // index word = 0, coordinates = words 2..4.
        let a1: [u16; 5] = [0, 0, 0x8000, 0x4000, 0xC000];
        let out = r617fl_4c6380(&a1, rec, scale);
        assert_eq!(
            out,
            [
                -59106 + (-32768 << 8),
                -3261 + (16384 << 8),
                124817 + (-16384 << 8)
            ]
        );
        assert_eq!(out, [-8_447_714, 4_191_043, -4_069_487]);
        // zero vector -> pure rounded record values.
        let zero = r617fl_4c6380(&[0, 0, 0, 0, 0], rec, scale);
        assert_eq!(zero, [-59106, -3261, 124817]);
        // round-to-nearest-even of the x87 fistp: 2.5 -> 2, 3.5 -> 4.
        assert_eq!(r617fl_fistp_i32_f64(2.5), 2);
        assert_eq!(r617fl_fistp_i32_f64(3.5), 4);
        assert_eq!(r617fl_fistp_i32_f64(1e30), i32::MIN);
    }

    #[test]
    fn r617fl_46ef20_dump_object_table_dispatch() {
        let g = R617fl46ef20Globals {
            g_689440: 0x0DD8_A6BC,
            g_689444: 0,
            table_689448: [0x0DB9_7664, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        };
        let seen = std::cell::RefCell::new(Vec::new());
        let mut f = |arg: Option<i32>| {
            seen.borrow_mut().push(arg);
            match arg {
                None => 7,
                Some(a) => a + 1,
            }
        };
        let mut vt = |obj: u32, arg: i32| {
            assert_eq!(obj, 0x0DB9_7664);
            assert_eq!(arg, 43);
            0
        };
        assert_eq!(r617fl_46ef20(0, 42, &g, &mut f, &mut vt), 1);
        assert_eq!(*seen.borrow(), [None, Some(42)]);
        // table entry missing -> only the initial probe.
        seen.borrow_mut().clear();
        assert_eq!(r617fl_46ef20(1, 42, &g, &mut f, &mut |_, _| panic!()), 1);
        assert_eq!(*seen.borrow(), [None]);
        // vtable failure -> 0
        let mut f2 = |_: Option<i32>| 7;
        assert_eq!(r617fl_46ef20(0, 42, &g, &mut f2, &mut |_, _| 5), 0);
        // first 54F8C0() == 0 -> immediate 0
        assert_eq!(
            r617fl_46ef20(0, 42, &g, &mut |_| 0, &mut |_, _| panic!()),
            0
        );
        // a1 == 17 uses g_689440, a1 == 18 uses g_689444.
        let mut got = Vec::new();
        let mut f3 = |_: Option<i32>| 9;
        assert_eq!(
            r617fl_46ef20(17, 3, &g, &mut f3, &mut |obj, _| {
                got.push(obj);
                0
            }),
            1
        );
        assert_eq!(got, [0x0DD8_A6BC]);
        let g18 = R617fl46ef20Globals {
            g_689444: 0x1234,
            ..g
        };
        let mut got = Vec::new();
        assert_eq!(
            r617fl_46ef20(18, 3, &g18, &mut f3, &mut |obj, _| {
                got.push(obj);
                0
            }),
            1
        );
        assert_eq!(got, [0x1234]);
        // a1 == 16 recurses over all 16 slots: one table hit -> one vtable call.
        let mut hits = 0;
        assert_eq!(
            r617fl_46ef20(16, 5, &g, &mut |_| 1, &mut |obj, _| {
                hits += 1;
                assert_eq!(obj, 0x0DB9_7664);
                0
            }),
            1
        );
        assert_eq!(hits, 1);
        assert_eq!(
            r617fl_46ef20(19, 5, &g, &mut |_| 1, &mut |_, _| panic!()),
            1
        );
    }

    #[test]
    fn r617fl_4a4b50_dump_zero_globals_and_mode_dispatch() {
        // 7/7 dumps: g_7c4be4=0, g_7c4bf4=0, g_7c4bec=0, g_741410=0.
        let mut st = R617fl4a4b50State {
            g_7c4be4: 0,
            g_7c4bf4: 0,
            g_7c4bec: 0,
            g_741410: 0,
        };
        let mut calls = Vec::new();
        r617fl_4a4b50(&mut st, |c| {
            calls.push(c);
            match c.target {
                0x004A_4540 => 0xCAFE,
                _ => 0,
            }
        });
        let targets: Vec<u32> = calls.iter().map(|c| c.target).collect();
        assert_eq!(
            targets,
            vec![
                0x0052_3FA0,
                0x0049_7DD0,
                0x0054_7C8C,
                0x004A_4850,
                0x004A_4900,
                0x004A_5700,
                0x004A_5700,
                0x004A_49B0,
                0x004A_4540,
                0x0049_AB30,
                0x0052_C380,
                0x0049_C330,
                0x0049_7E40,
                0x0049_A490,
                0x0052_C380,
                0x004A_3430
            ]
        );
        assert_eq!(st.g_741410, 0xCAFE);
        assert_eq!((calls[2].eax, calls[2].edx), (0x0074_140C, 8));
        assert_eq!((calls[3].eax, calls[3].edx), (0x0072_B984, 0x0074_1404));
        assert_eq!((calls[4].eax, calls[4].edx), (0x0073_66C4, 0x0074_1408));
        assert_eq!((calls[5].eax, calls[5].edx, calls[5].ebx), (0, 1, 1));
        assert_eq!((calls[6].eax, calls[6].edx, calls[6].ebx), (0, 1, 1));
        assert_eq!(calls[12].eax, 0);
        // guard set -> no calls
        let mut st2 = R617fl4a4b50State { g_7c4be4: 1, ..st };
        let mut n = 0;
        r617fl_4a4b50(&mut st2, |_| {
            n += 1;
            0
        });
        assert_eq!(n, 0);
        // mode 1/2/4 select 4A3E20 / 4A3FC0 / 4A3810.
        for (mode, extra) in [(1u32, 0x004A_3E20u32), (2, 0x004A_3FC0), (4, 0x004A_3810)] {
            let mut st = R617fl4a4b50State {
                g_7c4be4: 0,
                g_7c4bf4: mode,
                g_7c4bec: 0,
                g_741410: 0,
            };
            let mut t = Vec::new();
            r617fl_4a4b50(&mut st, |c| {
                t.push(c.target);
                0
            });
            assert!(t.contains(&extra), "mode {mode}");
            assert!(!t.contains(&0x004A_3E20) || extra == 0x004A_3E20);
        }
        // mode 3: 4A40D0 after 547C8C, no 49C330, and g_7c4bec=1 adds 497E40(1).
        let mut st = R617fl4a4b50State {
            g_7c4be4: 0,
            g_7c4bf4: 3,
            g_7c4bec: 1,
            g_741410: 0,
        };
        let mut calls = Vec::new();
        r617fl_4a4b50(&mut st, |c| {
            calls.push(c);
            0
        });
        let pos = calls.iter().position(|c| c.target == 0x004A_40D0).unwrap();
        assert_eq!(calls[pos - 1].target, 0x0054_7C8C);
        assert!(!calls.iter().any(|c| c.target == 0x0049_C330));
        let e: Vec<u32> = calls
            .iter()
            .filter(|c| c.target == 0x0049_7E40)
            .map(|c| c.eax)
            .collect();
        assert_eq!(e, [0, 1]);
        // 52C380 != 0 skips the 49C330/497E40 block and the final 4A3430.
        let mut st = R617fl4a4b50State {
            g_7c4be4: 0,
            g_7c4bf4: 0,
            g_7c4bec: 0,
            g_741410: 0,
        };
        let mut t = Vec::new();
        r617fl_4a4b50(&mut st, |c| {
            t.push(c.target);
            if c.target == 0x0052_C380 {
                1
            } else {
                0
            }
        });
        assert!(!t.contains(&0x0049_C330));
        assert!(!t.contains(&0x004A_3430));
        assert!(t.contains(&0x0049_A490));
    }

    #[test]
    fn r617fl_402970_dump_racer_zero_and_weighted_score() {
        let v8 = R617fl402970V8 {
            f64: 0,
            f24: 0,
            f3c: 0,
            f14: 0,
            f28: 0,
            f2c: 0.0,
        };
        let a2 = R617fl402970A2 {
            id: 0x0066_1D98,
            f2ac: 0,
            f1f8: 5,
            f5a9: 0,
            f5b4: 0x005C_B588,
        };
        let mut called = 0;
        let ret = r617fl_402970(None, &a2, &v8, |_, _| {
            called += 1;
            0
        });
        assert_eq!(ret, 0);
        assert_eq!(called, 1);
        // positive path: v9 = 1 + 100 + 10 + 200 = 311; 4*2 + 3*3 = 17; 328 + 0.5.
        let v8 = R617fl402970V8 {
            f64: 0,
            f24: 1,
            f3c: 7,
            f14: 2,
            f28: 3,
            f2c: 0.5,
        };
        let a2 = R617fl402970A2 {
            id: 0x22,
            f2ac: 0,
            f1f8: 4,
            f5a9: 1,
            f5b4: 0x5C_B588,
        };
        assert_eq!(r617fl_402970(None, &a2, &v8, |_, _| 1), 328); // ties-to-even
        let v8b = R617fl402970V8 { f2c: 1.5, ..v8 };
        assert_eq!(r617fl_402970(None, &a2, &v8b, |_, _| 1), 330);
        // +101 from the a1->[+0x774]->[+0xc]->[+0x10] chain.
        let a1 = R617fl402970A1 {
            f774: 0x1000,
            p_c: 0x2000,
            q_10: 0x22,
        };
        let v8 = R617fl402970V8 {
            f64: 0,
            f24: 0,
            f3c: 8,
            f14: 0,
            f28: 0,
            f2c: 0.0,
        };
        assert_eq!(r617fl_402970(Some(&a1), &a2, &v8, |_, _| 1), 101 + 10 + 200);
        // state 4 -> 0 without calling 401530; v8+0x64 != 0 -> 0.
        let a2s4 = R617fl402970A2 { f2ac: 4, ..a2 };
        assert_eq!(r617fl_402970(None, &a2s4, &v8, |_, _| panic!()), 0);
        let v8bad = R617fl402970V8 { f64: 1, ..v8 };
        assert_eq!(r617fl_402970(None, &a2, &v8bad, |_, _| panic!()), 0);
    }

    #[test]
    fn r617fl_4c6f40_dump_tags_resolve_to_dumped_values() {
        assert_eq!(R617FL_4C6F40_MAGIC, 0x18A4);
        let mut records: Vec<R617fl4c6f40Record> = R617FL_4C6F40_TAGS_PAIRFINAL
            .iter()
            .map(|&t| R617fl4c6f40Record { value: 0, tag: t })
            .collect();
        let resolve = |tag: u32| -> Option<i32> {
            R617FL_4C6F40_RESOLVE
                .iter()
                .find(|&&(t, _)| t as u32 == tag)
                .map(|&(_, v)| v as i32)
        };
        assert_eq!(r617fl_4c6f40(R617FL_4C6F40_MAGIC, &mut records, resolve), 1);
        let got: Vec<u32> = records.iter().map(|r| r.value).collect();
        assert_eq!(got, R617FL_4C6F40_VALUES_PAIRFINAL);
        // wrong magic -> 0 and no writes
        let mut bad = [R617fl4c6f40Record { value: 7, tag: 10 }];
        assert_eq!(r617fl_4c6f40(6307, &mut bad, resolve), 0);
        assert_eq!(bad[0].value, 7);
        // tag < 0 or > 0x31 -> memset 0xFF
        let mut edge = [
            R617fl4c6f40Record { value: 0, tag: -1 },
            R617fl4c6f40Record {
                value: 0,
                tag: 0x32,
            },
            R617fl4c6f40Record {
                value: 0,
                tag: 0x31,
            },
        ];
        assert_eq!(
            r617fl_4c6f40(R617FL_4C6F40_MAGIC, &mut edge, |_| Some(9)),
            1
        );
        assert_eq!(edge[0].value, 0xFFFF_FFFF);
        assert_eq!(edge[1].value, 0xFFFF_FFFF);
        assert_eq!(edge[2].value, 9);
        // resolver miss -> 0 immediately
        let mut miss = [R617fl4c6f40Record { value: 5, tag: 10 }];
        assert_eq!(r617fl_4c6f40(R617FL_4C6F40_MAGIC, &mut miss, |_| None), 0);
        assert_eq!(miss[0].value, 5);
        // count=0 -> 1
        assert_eq!(r617fl_4c6f40(R617FL_4C6F40_MAGIC, &mut [], resolve), 1);
    }

    #[test]
    fn r617fl_40fe70_dump_racer_ramps_and_snap_branch() {
        // pairfinal racer0: target == current == 0 -> no-op.
        let mut st = R617fl40fe70State {
            byte_5a9: 0,
            byte_5aa: 1,
            f808: 0.0,
            f828: 0.0,
            f_f8: 0x429,
        };
        r617fl_40fe70(&mut st, |_, _| panic!("no compute"), 0.2);
        assert_eq!((st.f808, st.f828), (0.0, 0.0));
        // inputlive racer1: target=2.0, current=1.2, a3=0.2 -> 1.4
        let mut st = R617fl40fe70State {
            byte_5a9: 0,
            byte_5aa: 1,
            f808: r617fl_bits_f32(0x4000_0000),
            f828: r617fl_bits_f32(0x3F99_999B),
            f_f8: 0x432,
        };
        r617fl_40fe70(&mut st, |_, _| panic!("no compute"), 0.2);
        assert_eq!(st.f828.to_bits(), 0x3FB3_3335);
        assert!((st.f828 - 1.400_000_2).abs() < 1e-6);
        // clamp at target
        for _ in 0..10 {
            r617fl_40fe70(&mut st, |_, _| panic!("no compute"), 0.2);
        }
        assert_eq!(st.f828, st.f808);
        // decreasing path: 3.0 -> 2.8 then clamp to 1.0
        let mut st = R617fl40fe70State {
            byte_5a9: 0,
            byte_5aa: 1,
            f808: 1.0,
            f828: 3.0,
            f_f8: 0,
        };
        r617fl_40fe70(&mut st, |_, _| panic!("no compute"), 0.2);
        assert!((st.f828 - 2.8).abs() < 1e-5, "{}", st.f828);
        for _ in 0..20 {
            r617fl_40fe70(&mut st, |_, _| panic!("no compute"), 0.2);
        }
        assert_eq!(st.f828, 1.0);
        // negative sign bit: recompute target and snap current to it.
        let mut st = R617fl40fe70State {
            byte_5a9: 0x80,
            byte_5aa: 1,
            f808: 0.0,
            f828: 9.0,
            f_f8: 0x432,
        };
        let mut args = None;
        r617fl_40fe70(
            &mut st,
            |idx, b| {
                args = Some((idx, b));
                3.5
            },
            0.2,
        );
        assert_eq!(args, Some((0x432, true)));
        assert_eq!((st.f808, st.f828), (3.5, 3.5));
        // byte 0x5aa bit0 == 0 passes false
        let mut st2 = R617fl40fe70State { byte_5aa: 0, ..st };
        r617fl_40fe70(
            &mut st2,
            |_, b| {
                assert!(!b);
                1.25
            },
            0.2,
        );
        assert_eq!(st2.f808, 1.25);
    }

    #[test]
    fn r617fl_4a3fc0_dump_zero_table_and_slot_assignment() {
        assert_eq!(R617FL_4A3FC0_741404, [0u32; 7]);
        let mut st = R617fl4a3fc0State {
            word_7c4bf8: 0,
            map_7c4bfa: [7u16; 16],
            words_7c4c1a: [7u16; 16],
            g_741404: 0,
        };
        let mut calls = Vec::new();
        let mut lookups = Vec::new();
        let ret = r617fl_4a3fc0(
            &mut st,
            &mut [],
            |a, b, c, d| {
                lookups.push((a, b, c, d));
                None
            },
            |a, b, c| calls.push((a, b, c)),
            |dst, size| assert_eq!((dst, size), (0x007C_4BFA, 0x20)),
        );
        assert_eq!(ret, 8);
        assert_eq!(calls, [(0, 1, 1), (0, 1, 1)]);
        assert_eq!(lookups[0], (0, 0, 0, 0x20));
        assert_eq!(lookups.len(), 10);
        assert_eq!(
            &lookups[1..],
            &[
                (0, 0, 0, 0),
                (0, 1, 0, 0),
                (0, 2, 0, 0),
                (0, 3, 0, 0),
                (0, 4, 0, 0),
                (0, 5, 0, 0),
                (0, 6, 0, 0),
                (0, 7, 0, 0),
                (0, 8, 0, 0)
            ]
        );
        assert_eq!(st.word_7c4bf8, 1);
        assert_eq!(st.map_7c4bfa, [0u16; 16]);
        // synthetic: g_741404=2, first lookup returns obj0 (idx 3) and clears slot 3.
        let mut objs = vec![
            R617fl4a3fc0Obj {
                idx: 3,
                flags_1f8: 0,
                state_2ac: 0,
            },
            R617fl4a3fc0Obj {
                idx: 4,
                flags_1f8: 8,
                state_2ac: 0,
            },
            R617fl4a3fc0Obj {
                idx: 5,
                flags_1f8: 8,
                state_2ac: 0,
            },
        ];
        let mut st = R617fl4a3fc0State {
            word_7c4bf8: 5,
            map_7c4bfa: [0; 16],
            words_7c4c1a: [1; 16],
            g_741404: 2,
        };
        let ret = r617fl_4a3fc0(
            &mut st,
            &mut objs,
            |a, b, c, d| {
                if d == 0x20 {
                    Some(0)
                } else if b == 1 {
                    Some(1)
                } else if b == 2 {
                    Some(2)
                } else {
                    None
                }
            },
            |_, _, _| {},
            |_, _| {},
        );
        assert_eq!(ret, 8);
        assert_eq!(objs[0].state_2ac, 2);
        assert_eq!(st.words_7c4c1a[3], 0);
        assert_eq!(st.map_7c4bfa[3], 0);
        assert_eq!(st.map_7c4bfa[4], 0); // flags&8 set, slot 4 stays non-zero -> assigned 0
        assert_eq!(st.map_7c4bfa[5], 1); // next eligible slot gets the next index
        assert_eq!(st.word_7c4bf8, 6);
    }

    #[test]
    fn r617fl_506fb0_dump_vec4_hemisphere_flip() {
        // 5C8F10 region as a vec4 vs identity row: no flip.
        let a1 = [1.0, r617fl_bits_f32(0x377F_FC9C), 0.0, 0.0];
        let mut a2 = [1.0, 0.0, 0.0, 0.0];
        r617fl_506fb0(a1, &mut a2);
        assert_eq!(a2, [1.0, 0.0, 0.0, 0.0]);
        // opposite hemispheres: -2 flips to +2
        let mut a2 = [-2.0, 0.0, 0.0, 0.0];
        r617fl_506fb0([1.0, 0.0, 0.0, 0.0], &mut a2);
        assert_eq!(a2, [2.0, 0.0, 0.0, 0.0]);
        assert_eq!(a2[0].to_bits(), 0x4000_0000);
        // exact equality does not flip
        let mut a2 = [0.0, 0.0, 0.0, 0.0];
        r617fl_506fb0([1.0, 0.0, 0.0, 0.0], &mut a2);
        assert_eq!(a2, [0.0; 4]);
        // all four sign bits flip when the condition holds.
        let mut a2 = [-1.0, -2.0, -3.0, -4.0];
        r617fl_506fb0([5.0, 5.0, 5.0, 5.0], &mut a2);
        assert_eq!(a2, [1.0, 2.0, 3.0, 4.0]);
    }

    #[test]
    fn r617fl_419780_dump_racer_scale_and_state_clear() {
        let st0 = R617fl419780State {
            byte_5a9: 0,
            f_f8: 0x429,
            f_808: 0.0,
            f_4c: [
                r617fl_bits_f32(0x3F4D_B800),
                r617fl_bits_f32(0xBE01_3000),
                r617fl_bits_f32(0xBF14_E200),
            ],
            f_824: r617fl_bits_f32(0x3E21_DAFE),
            f_14: [0.0; 3],
            f_58: 1,
            f_5c: 2,
            f_60: 3,
            f_1a4: 4,
            f_510: 5,
            f_514: 6,
            f_5d8: 7,
        };
        let mut st = st0;
        let mut seen = None;
        r617fl_419780(&mut st, 0, [0.0, 0.0, 0.0], |s, idx, flag, local| {
            seen = Some((idx, flag, local));
            // stand-in for sub_4F4590: leave the vector untouched.
            let _ = s;
        });
        let (idx, flag, local) = seen.unwrap();
        assert_eq!(idx, 0x429);
        assert_eq!(flag, 0);
        assert_eq!(local, [0.0, 1.0, 0.0]);
        let exp = [
            r617fl_bits_f32(0x3E02_10B3),
            r617fl_bits_f32(0xBCA3_5B66),
            r617fl_bits_f32(0xBDBC_42FC),
        ];
        for k in 0..3 {
            assert_eq!(st.f_14[k].to_bits(), exp[k].to_bits(), "k={k}");
        }
        assert_eq!((st.f_58, st.f_5c, st.f_60), (0, 0, 0));
        assert_eq!(st.f_1a4, 0);
        assert_eq!((st.f_510, st.f_514, st.f_5d8), (0, 0, 0));
        // bit 1 of byte 0x5a9 XOR g_7c4cf0 selects the flag.
        let mut st = st0;
        st.byte_5a9 = 2;
        let mut got = None;
        r617fl_419780(&mut st, 0, [0.0, 0.0, 0.0], |_, _, f, _| got = Some(f));
        assert_eq!(got, Some(1));
        let mut st = st0;
        st.byte_5a9 = 2;
        let mut got = None;
        r617fl_419780(&mut st, 1, [0.0, 0.0, 0.0], |_, _, f, _| got = Some(f));
        assert_eq!(got, Some(0));
    }

    #[test]
    fn r617fl_4319c0_dump_menu_strings_find_predecessor() {
        // Names are the 7/7 dump strings at 0x596C70..0x596CCA.
        let nodes = [
            R617fl4319c0Node {
                name: R617FL_48DF60_PRESET,
                next: Some(1),
            },
            R617fl4319c0Node {
                name: R617FL_48DF60_MIRROR,
                next: Some(2),
            },
            R617fl4319c0Node {
                name: R617FL_48DF60_DAMAGE,
                next: None,
            },
        ];
        assert_eq!(r617fl_4319c0(b"DAMAGELISTBUTTON", &nodes, 0), 1);
        assert_eq!(r617fl_4319c0(b"mirrorButton", &nodes, 0), 0);
        assert_eq!(r617fl_4319c0(b"noSuchButton", &nodes, 0), 2);
        // the head's own name is never compared (only the successor's)
        assert_eq!(r617fl_4319c0(b"presetButton", &nodes, 0), 2);
        // single node: its successor is null -> returns it immediately.
        let one = [R617fl4319c0Node {
            name: b"x",
            next: None,
        }];
        assert_eq!(r617fl_4319c0(b"x", &one, 0), 0);
        // chain of three with a match on the last successor
        let nodes4 = [
            R617fl4319c0Node {
                name: b"a",
                next: Some(1),
            },
            R617fl4319c0Node {
                name: b"b",
                next: Some(2),
            },
            R617fl4319c0Node {
                name: b"c",
                next: Some(3),
            },
            R617fl4319c0Node {
                name: b"d",
                next: None,
            },
        ];
        assert_eq!(r617fl_4319c0(b"D", &nodes4, 0), 2);
    }
}
