//! Round 617 Batch FG -- dump-numeric alignment of 14 T1 functions (157-165 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! Dump globals/tables quoted in the tests were read through the same kit.
//! No image or perceptual metric is used.

#![allow(dead_code)]

/// Dump order used by every `R617FG_*` per-dump array.
pub const R617FG_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R617FG_NAMES: [&str; 14] = [
    "sub_5829F0",
    "sub_49D850",
    "sub_491060",
    "sub_4F1500",
    "sub_4878F0",
    "sub_4EEBA0",
    "sub_4406C0",
    "sub_56A9E0",
    "sub_4F1E40",
    "sub_4F2CA0",
    "sub_463D00",
    "sub_4754E0",
    "sub_49F400",
    "sub_515A70",
];

pub const R617FG_EAS: [u32; 14] = [
    0x005829F0, 0x0049D850, 0x00491060, 0x004F1500, 0x004878F0, 0x004EEBA0, 0x004406C0, 0x0056A9E0,
    0x004F1E40, 0x004F2CA0, 0x00463D00, 0x004754E0, 0x0049F400, 0x00515A70,
];

pub const R617FG_SIZES: [u16; 14] = [
    157, 158, 159, 159, 160, 162, 163, 163, 164, 164, 165, 165, 165, 165,
];

pub const R617FG_CODE_SHA256: [&str; 14] = [
    "a5d1e22df4d706973bbcb23c3f9301428887172b1c9f1f2ab7d0dcdf36776e6b",
    "62ad50261250c64cb3e6e233d5d35fd2bb290f9cbe8a7ea8a08b1493e6d1d090",
    "687e940227d805c1b5d9e38f2583783452deb20a62813dfc0bbf8ce8755429dd",
    "f6222492fa8c4b2316c12e6d513566fd14a9752650824bb3c183c5cbd652deec",
    "55a78d67cfd51f9f7f93a8edcea313ae1d6996080d2612deb4bc50943906f4aa",
    "38e91bb683050a2af7d5d6be5af21de0cf6958e40b639a77e05baf7a8eeb45d6",
    "c64d3a26a2a3d9000fc113efa0615fd19c87acea18a29cae366a2e74dc2ab4b3",
    "1adc3daade8b50bdd20031f71ecea09c8405553d70ae9696c15cd004b43c3fc9",
    "e9c68120b2982c8ca263840fae2c8ac054ba2f6fe25b8fe3f269123304a5d708",
    "81079fb62a53e381d9b961a8af565c2236c8c09d98f72de19a24a0d3b195c2d4",
    "900dcdf30322d413c51458fe2b07e316dc6b7d58063b993c62c4d192eac9ec0f",
    "b93404139e1dd5daf2ef8fea981c0f0f3282af2fa6c2b8d8e2fd299f8727ed53",
    "66743416a68b87ccbda9b4c6d15463a23170594f63019900018e256b81a1abf8",
    "13652c3f026774da7c53ba5f57973f00d8c4124d0b5db4ceb6b266057423d312",
];

pub const R617FG_CODE_FNV64: [u64; 14] = [
    0x6B60774A9D254A19,
    0x4A841FA804FF76F7,
    0x78E9D51CDB30FF93,
    0x91E20848C4EC851B,
    0xD0AF7BEACBBF801B,
    0x8FB0EFA84B3F45ED,
    0x785AE74E30A0773D,
    0x30F3B20AAB8D6668,
    0x7A94077CA10490D4,
    0x74D9F67E6E3875A2,
    0x24AEC6D11749DD40,
    0x0A198458BCD7ADBB,
    0xAB4C7EC3A226B622,
    0x46E170B38CDFEB69,
];

pub const R617FG_CODE: [&[u8]; 14] = [
    &[
        0x55, 0x8B, 0xEC, 0x60, 0x55, 0xBB, 0xFF, 0xFF, 0x00, 0x00, 0x0F, 0x6E, 0xE3, 0x8B, 0x4D,
        0x08, 0x8B, 0x75, 0x0C, 0x8B, 0x7D, 0x10, 0x8B, 0x45, 0x1C, 0x8B, 0x55, 0x20, 0x8B, 0x5D,
        0x18, 0x8B, 0x1B, 0x8B, 0x6D, 0x14, 0x8B, 0x6D, 0x00, 0x0F, 0x6E, 0xD3, 0x0F, 0x6E, 0xDB,
        0x0F, 0x72, 0xD2, 0x10, 0x0F, 0xEB, 0xD3, 0x0F, 0xEF, 0xD4, 0x0F, 0x7F, 0xD5, 0x0F, 0x73,
        0xF2, 0x20, 0x0F, 0xEB, 0xD5, 0x4A, 0x0F, 0x6E, 0xEA, 0x42, 0x0F, 0x6E, 0xF2, 0x0F, 0x72,
        0xD5, 0x10, 0x0F, 0xEB, 0xEE, 0x0F, 0xEF, 0xEC, 0x0F, 0x7F, 0xEC, 0x0F, 0x73, 0xF5, 0x20,
        0x0F, 0xEB, 0xEC, 0x0F, 0x6E, 0x0C, 0x6E, 0x0F, 0x7F, 0xD3, 0x0F, 0x71, 0xD3, 0x01, 0x0F,
        0x60, 0x4C, 0x6E, 0x02, 0x0F, 0x60, 0xC1, 0x0F, 0xF5, 0xC3, 0x0F, 0x72, 0xE0, 0x17, 0x0F,
        0xFD, 0xD5, 0x0F, 0x6B, 0xC1, 0x0F, 0x63, 0xC1, 0x03, 0xDA, 0x0F, 0x7E, 0x07, 0x13, 0xE8,
        0x83, 0xC7, 0x02, 0x49, 0x7F, 0xD0, 0x8B, 0xCD, 0x5D, 0x8B, 0x55, 0x18, 0x89, 0x1A, 0x8B,
        0x55, 0x14, 0x89, 0x0A, 0x61, 0xC9, 0xC3,
    ],
    &[
        0x51, 0x52, 0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x31, 0xD2, 0x89, 0x55, 0xF8, 0xA1,
        0x98, 0x39, 0x5C, 0x00, 0x89, 0x45, 0xFC, 0xC7, 0x05, 0x98, 0x39, 0x5C, 0x00, 0x10, 0x00,
        0x00, 0x00, 0x89, 0x55, 0xF8, 0xEB, 0x06, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x83, 0x7D,
        0xF8, 0x02, 0x7D, 0x5E, 0x8B, 0x45, 0xF8, 0xC1, 0xE0, 0x04, 0x83, 0xB8, 0x90, 0x84, 0x5B,
        0x00, 0x00, 0x74, 0x1F, 0x8B, 0x45, 0xF8, 0xC1, 0xE0, 0x04, 0x8B, 0x80, 0x90, 0x84, 0x5B,
        0x00, 0xE8, 0x3F, 0x4C, 0x0B, 0x00, 0x8B, 0x45, 0xF8, 0xC1, 0xE0, 0x04, 0x31, 0xC9, 0x89,
        0x88, 0x90, 0x84, 0x5B, 0x00, 0x8B, 0x45, 0xF8, 0xC1, 0xE0, 0x04, 0x83, 0xB8, 0x88, 0x84,
        0x5B, 0x00, 0x00, 0x74, 0xB7, 0x8B, 0x45, 0xF8, 0xC1, 0xE0, 0x04, 0x8B, 0x80, 0x88, 0x84,
        0x5B, 0x00, 0xE8, 0x61, 0x82, 0x0A, 0x00, 0x8B, 0x45, 0xF8, 0xC1, 0xE0, 0x04, 0x31, 0xF6,
        0x89, 0xB0, 0x88, 0x84, 0x5B, 0x00, 0xEB, 0x96, 0x8B, 0x45, 0xFC, 0xA3, 0x98, 0x39, 0x5C,
        0x00, 0x89, 0xEC, 0x5D, 0x5E, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xA1, 0x9C, 0x93, 0x72,
        0x00, 0x8B, 0x40, 0x16, 0xC1, 0xF8, 0x10, 0x89, 0x45, 0xFC, 0xEB, 0x06, 0x8B, 0x45, 0xFC,
        0xFF, 0x45, 0xFC, 0x8B, 0x55, 0xFC, 0x8D, 0x04, 0xD5, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0,
        0xC1, 0xE0, 0x02, 0x29, 0xD0, 0x83, 0x3C, 0xC5, 0x34, 0xDB, 0x68, 0x00, 0x00, 0x74, 0x5B,
        0x8B, 0x55, 0xFC, 0x8D, 0x04, 0xD5, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1, 0xE0, 0x02,
        0x29, 0xD0, 0xC1, 0xE0, 0x03, 0x05, 0x34, 0xDB, 0x68, 0x00, 0x3B, 0x45, 0xF8, 0x74, 0x02,
        0xEB, 0xBF, 0x8B, 0x15, 0x9C, 0x93, 0x72, 0x00, 0x8B, 0x42, 0x18, 0xC1, 0xF8, 0x10, 0xE8,
        0x33, 0xF4, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x0D, 0xA1, 0x9C, 0x93, 0x72, 0x00, 0x66, 0x8B,
        0x50, 0x1A, 0x66, 0x89, 0x50, 0x1C, 0xA1, 0x9C, 0x93, 0x72, 0x00, 0x8B, 0x55, 0xFC, 0x66,
        0x8B, 0x58, 0x18, 0x29, 0xDA, 0x66, 0x89, 0x50, 0x1A, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xEB,
        0x02, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xEC, 0x89, 0x55, 0xF0, 0x89, 0x5D,
        0xF4, 0x31, 0xD2, 0x89, 0x55, 0xF8, 0xEB, 0x3E, 0x8B, 0x45, 0xEC, 0x8A, 0x00, 0x88, 0x45,
        0xFC, 0x8B, 0x45, 0xEC, 0x8A, 0x50, 0x01, 0x8B, 0x45, 0xEC, 0x88, 0x10, 0x8B, 0x45, 0xEC,
        0x8A, 0x50, 0x02, 0x8B, 0x45, 0xEC, 0x88, 0x50, 0x01, 0x8B, 0x45, 0xEC, 0x8A, 0x50, 0x03,
        0x8B, 0x45, 0xEC, 0x88, 0x50, 0x02, 0x8A, 0x45, 0xFC, 0x8B, 0x55, 0xEC, 0x88, 0x42, 0x03,
        0x83, 0x45, 0xEC, 0x04, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x3B, 0x45,
        0xF0, 0x7D, 0x3D, 0x8B, 0x75, 0xF4, 0x85, 0xF6, 0x75, 0xB3, 0x8B, 0x45, 0xEC, 0x8A, 0x00,
        0x88, 0x45, 0xFC, 0x8B, 0x45, 0xEC, 0x8A, 0x50, 0x03, 0x8B, 0x45, 0xEC, 0x88, 0x10, 0x8B,
        0x45, 0xEC, 0x8A, 0x50, 0x02, 0x8B, 0x45, 0xEC, 0x88, 0x50, 0x03, 0x8B, 0x45, 0xEC, 0x8A,
        0x50, 0x01, 0x8B, 0x45, 0xEC, 0x88, 0x50, 0x02, 0x8A, 0x45, 0xFC, 0x8B, 0x55, 0xEC, 0x88,
        0x42, 0x01, 0xEB, 0xB1, 0x89, 0xEC, 0x5D, 0x5E, 0xC3,
    ],
    &[
        0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x31, 0xD2, 0xE8, 0x0E,
        0xFF, 0xFF, 0xFF, 0x89, 0x55, 0xFC, 0xEB, 0x06, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x8B,
        0x45, 0xFC, 0x3B, 0x05, 0x24, 0x75, 0x72, 0x00, 0x7D, 0x56, 0x8B, 0x55, 0xFC, 0x89, 0xD0,
        0xC1, 0xE0, 0x04, 0x01, 0xD0, 0xC1, 0xE0, 0x02, 0x01, 0xD0, 0x8B, 0x04, 0x85, 0x28, 0x75,
        0x72, 0x00, 0x3B, 0x45, 0xF8, 0x75, 0xD4, 0x8B, 0x45, 0xFC, 0xA3, 0x20, 0x3D, 0x7C, 0x00,
        0x8B, 0x55, 0xFC, 0x89, 0xD0, 0xC1, 0xE0, 0x04, 0x01, 0xD0, 0xC1, 0xE0, 0x02, 0x01, 0xD0,
        0x8B, 0x04, 0x85, 0x2C, 0x75, 0x72, 0x00, 0xA3, 0x24, 0x3D, 0x7C, 0x00, 0x8B, 0x55, 0xFC,
        0x89, 0xD0, 0xC1, 0xE0, 0x04, 0x01, 0xD0, 0xC1, 0xE0, 0x02, 0x01, 0xD0, 0x8B, 0x04, 0x85,
        0x34, 0x75, 0x72, 0x00, 0xEB, 0x17, 0xA1, 0x2C, 0x75, 0x72, 0x00, 0x31, 0xFF, 0xA3, 0x24,
        0x3D, 0x7C, 0x00, 0xA1, 0x34, 0x75, 0x72, 0x00, 0x89, 0x3D, 0x20, 0x3D, 0x7C, 0x00, 0xA3,
        0x28, 0x3D, 0x7C, 0x00, 0x89, 0xEC, 0x5D, 0x5F, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B, 0x45, 0xF8,
        0x3B, 0x45, 0xFC, 0x7E, 0x07, 0x8B, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3, 0x81, 0x7D, 0xF8,
        0x00, 0x01, 0x00, 0x00, 0x7C, 0x09, 0xB8, 0x00, 0x01, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
        0x81, 0x7D, 0xF8, 0x80, 0x00, 0x00, 0x00, 0x7C, 0x09, 0xB8, 0x80, 0x00, 0x00, 0x00, 0x89,
        0xEC, 0x5D, 0xC3, 0x83, 0x7D, 0xF8, 0x40, 0x7C, 0x09, 0xB8, 0x40, 0x00, 0x00, 0x00, 0x89,
        0xEC, 0x5D, 0xC3, 0x83, 0x7D, 0xF8, 0x20, 0x7C, 0x09, 0xB8, 0x20, 0x00, 0x00, 0x00, 0x89,
        0xEC, 0x5D, 0xC3, 0x83, 0x7D, 0xF8, 0x10, 0x7C, 0x09, 0xB8, 0x10, 0x00, 0x00, 0x00, 0x89,
        0xEC, 0x5D, 0xC3, 0x83, 0x7D, 0xF8, 0x08, 0x7C, 0x09, 0xB8, 0x08, 0x00, 0x00, 0x00, 0x89,
        0xEC, 0x5D, 0xC3, 0x83, 0x7D, 0xF8, 0x04, 0x7C, 0x09, 0xB8, 0x04, 0x00, 0x00, 0x00, 0x89,
        0xEC, 0x5D, 0xC3, 0x83, 0x7D, 0xF8, 0x02, 0x7C, 0x09, 0xB8, 0x02, 0x00, 0x00, 0x00, 0x89,
        0xEC, 0x5D, 0xC3, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC,
        0x89, 0x45, 0xF8, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x04, 0x8D, 0x50, 0x34, 0x8B, 0x45, 0xF8,
        0x8D, 0x5D, 0xEC, 0x05, 0xEC, 0x00, 0x00, 0x00, 0xD9, 0x00, 0xD8, 0x0A, 0xD9, 0x00, 0xD8,
        0x4A, 0x04, 0xD9, 0x00, 0xD8, 0x4A, 0x08, 0xD9, 0xCA, 0xD9, 0x40, 0x04, 0xD8, 0x4A, 0x0C,
        0xD9, 0x40, 0x04, 0xD8, 0x4A, 0x10, 0xD9, 0x40, 0x04, 0xD8, 0x4A, 0x14, 0xD9, 0xCA, 0xDE,
        0xC3, 0xDE, 0xC3, 0xDE, 0xC3, 0xD9, 0x40, 0x08, 0xD8, 0x4A, 0x18, 0xD9, 0x40, 0x08, 0xD8,
        0x4A, 0x1C, 0xD9, 0x40, 0x08, 0xD8, 0x4A, 0x20, 0xD9, 0xCA, 0xDE, 0xC3, 0xDE, 0xC3, 0xDE,
        0xC3, 0xD9, 0x1B, 0xD9, 0x5B, 0x04, 0xD9, 0x5B, 0x08, 0x8B, 0x4D, 0xFC, 0x83, 0xC1, 0x14,
        0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x04, 0x8D, 0x5D, 0xEC, 0x83, 0xC0, 0x08, 0xD9, 0x00, 0xD8,
        0x03, 0xD9, 0x40, 0x04, 0xD8, 0x43, 0x04, 0xD9, 0x40, 0x08, 0xD8, 0x43, 0x08, 0xD9, 0x59,
        0x08, 0xD9, 0x59, 0x04, 0xD9, 0x19, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x56, 0x57, 0x55, 0x83, 0xEC, 0x04, 0x89, 0xC7, 0x89, 0xD5, 0x89, 0x1C, 0x24, 0x8B, 0x5C,
        0x24, 0x14, 0x85, 0xC0, 0x7C, 0x2C, 0x3D, 0x60, 0x09, 0x00, 0x00, 0x7F, 0x25, 0x85, 0xD2,
        0x7C, 0x21, 0x81, 0xFA, 0x40, 0x06, 0x00, 0x00, 0x7F, 0x19, 0x83, 0xFB, 0xFF, 0x75, 0x18,
        0xBE, 0xA8, 0x44, 0x5C, 0x00, 0x85, 0xF6, 0x75, 0x48, 0x89, 0xF0, 0x83, 0xC4, 0x04, 0x5D,
        0x5F, 0x5E, 0xC2, 0x0C, 0x00, 0x31, 0xF6, 0xEB, 0xF1, 0x83, 0xFB, 0xFE, 0x75, 0x14, 0xBE,
        0xE0, 0x44, 0x5C, 0x00, 0x85, 0xF6, 0x75, 0x2B, 0x89, 0xF0, 0x83, 0xC4, 0x04, 0x5D, 0x5F,
        0x5E, 0xC2, 0x0C, 0x00, 0xBA, 0x38, 0x00, 0x00, 0x00, 0xB8, 0x7C, 0xAA, 0x5A, 0x00, 0xE8,
        0x43, 0xAF, 0xFD, 0xFF, 0x89, 0xC6, 0x85, 0xF6, 0x75, 0x0B, 0x89, 0xF0, 0x83, 0xC4, 0x04,
        0x5D, 0x5F, 0x5E, 0xC2, 0x0C, 0x00, 0x8B, 0x54, 0x24, 0x1C, 0x52, 0x8B, 0x5C, 0x24, 0x1C,
        0x53, 0x89, 0xF0, 0x89, 0xFA, 0x51, 0x89, 0xEB, 0x8B, 0x4C, 0x24, 0x0C, 0xE8, 0xC8, 0xFE,
        0xFF, 0xFF, 0x89, 0xF0, 0x83, 0xC4, 0x04, 0x5D, 0x5F, 0x5E, 0xC2, 0x0C, 0x00,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xFC, 0x8D,
        0x7D, 0xF0, 0xBE, 0xF0, 0x44, 0x82, 0x00, 0xA5, 0xA5, 0x66, 0xA5, 0x8B, 0x15, 0x00, 0x3E,
        0x82, 0x00, 0x83, 0xFA, 0x02, 0x74, 0x71, 0x85, 0xD2, 0x74, 0x0A, 0xB8, 0x48, 0x3D, 0x82,
        0x00, 0xE8, 0xAD, 0x52, 0x06, 0x00, 0x31, 0xDB, 0x89, 0x1D, 0x00, 0x3E, 0x82, 0x00, 0x8B,
        0x45, 0xFC, 0x50, 0x8D, 0x45, 0xF0, 0x50, 0x68, 0x06, 0x04, 0x00, 0x00, 0xB8, 0x02, 0x00,
        0x00, 0x00, 0xE8, 0x9E, 0x09, 0x00, 0x00, 0x89, 0xC2, 0xC1, 0xE0, 0x02, 0x29, 0xD0, 0xC1,
        0xE0, 0x02, 0x29, 0xD0, 0xC1, 0xE0, 0x02, 0x05, 0x08, 0x3E, 0x82, 0x00, 0xBB, 0x3C, 0xD0,
        0x5B, 0x00, 0x8D, 0x48, 0x18, 0x31, 0xD2, 0xB8, 0x48, 0x3D, 0x82, 0x00, 0xE8, 0x16, 0x51,
        0x06, 0x00, 0x85, 0xC0, 0x75, 0x0E, 0xB8, 0xF9, 0x02, 0x00, 0x00, 0xE8, 0x28, 0x01, 0xF9,
        0xFF, 0x31, 0xC0, 0xEB, 0x0F, 0xC7, 0x05, 0x00, 0x3E, 0x82, 0x00, 0x02, 0x00, 0x00, 0x00,
        0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x83, 0x3D, 0x1C, 0x65,
        0x82, 0x00, 0x02, 0x0F, 0x84, 0x86, 0x00, 0x00, 0x00, 0x83, 0x3D, 0x18, 0x65, 0x82, 0x00,
        0x03, 0x0F, 0x85, 0x79, 0x00, 0x00, 0x00, 0xA1, 0x00, 0x3E, 0x82, 0x00, 0xE8, 0x61, 0xFB,
        0xFF, 0xFF, 0x89, 0xC2, 0xC1, 0xE0, 0x02, 0x29, 0xD0, 0xC1, 0xE0, 0x02, 0x29, 0xD0, 0x8B,
        0x1C, 0x85, 0x1C, 0x3E, 0x82, 0x00, 0x85, 0xDB, 0x75, 0x58, 0x89, 0x5D, 0xFC, 0xEB, 0x06,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x07, 0x7D, 0x47, 0x8B, 0x55, 0xFC,
        0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xBB, 0x48, 0x44, 0x82, 0x00, 0xC1,
        0xE0, 0x02, 0x01, 0xC3, 0x8B, 0x55, 0xF8, 0xB8, 0x48, 0x3D, 0x82, 0x00, 0xE8, 0x86, 0x45,
        0x06, 0x00, 0x85, 0xC0, 0x74, 0xCD, 0x8B, 0x55, 0xFC, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00,
        0x00, 0x01, 0xD0, 0xC1, 0xE0, 0x02, 0xBA, 0x14, 0x00, 0x00, 0x00, 0x05, 0x48, 0x44, 0x82,
        0x00, 0xE8, 0x50, 0x4F, 0x05, 0x00, 0xEB, 0xAD, 0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0xE8, 0x40, 0x29, 0x0C,
        0x00, 0x85, 0xC0, 0x0F, 0x84, 0x84, 0x00, 0x00, 0x00, 0x83, 0x3D, 0x0C, 0x21, 0x68, 0x00,
        0x00, 0x0F, 0x84, 0x77, 0x00, 0x00, 0x00, 0x8D, 0x7D, 0xF0, 0xBE, 0x0C, 0x21, 0x68, 0x00,
        0xA5, 0xA5, 0xA5, 0x31, 0xC9, 0x89, 0x4D, 0xFC, 0xEB, 0x06, 0x8B, 0x45, 0xFC, 0xFF, 0x45,
        0xFC, 0x83, 0x7D, 0xFC, 0x09, 0x73, 0x2E, 0x8B, 0x55, 0xFC, 0x42, 0x8D, 0x34, 0x95, 0x00,
        0x00, 0x00, 0x00, 0x29, 0xD6, 0xC1, 0xE6, 0x02, 0x8B, 0x55, 0xFC, 0x8D, 0x04, 0x95, 0x00,
        0x00, 0x00, 0x00, 0x29, 0xD0, 0x8D, 0xB6, 0x0C, 0x21, 0x68, 0x00, 0x8D, 0x3C, 0x85, 0x0C,
        0x21, 0x68, 0x00, 0xA5, 0xA5, 0xA5, 0xEB, 0xC6, 0x8B, 0x55, 0xFC, 0x8D, 0x04, 0x95, 0x00,
        0x00, 0x00, 0x00, 0x29, 0xD0, 0xBB, 0x0C, 0x00, 0x00, 0x00, 0xC1, 0xE0, 0x02, 0x31, 0xD2,
        0x05, 0x0C, 0x21, 0x68, 0x00, 0xE8, 0x7F, 0x2E, 0x0E, 0x00, 0x8B, 0x55, 0xF8, 0x8B, 0x45,
        0xF4, 0xE8, 0x04, 0x28, 0x0C, 0x00, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0xC7,
        0x45, 0xFC, 0x02, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF0, 0xBA, 0x25, 0x45, 0x59, 0x00, 0xE8,
        0x16, 0x0C, 0x0D, 0x00, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x75, 0x07, 0xB8, 0x01,
        0x00, 0x00, 0x00, 0xEB, 0x6D, 0x8B, 0x4D, 0xF8, 0xBB, 0x01, 0x00, 0x00, 0x00, 0xBA, 0x04,
        0x00, 0x00, 0x00, 0x8D, 0x45, 0xFC, 0xE8, 0xF9, 0x7C, 0x0D, 0x00, 0x8B, 0x4D, 0xF8, 0x8B,
        0x45, 0xF4, 0xBB, 0x01, 0x00, 0x00, 0x00, 0xBA, 0x04, 0x00, 0x00, 0x00, 0x05, 0x28, 0x03,
        0x00, 0x00, 0xE8, 0xDF, 0x7C, 0x0D, 0x00, 0x8B, 0x4D, 0xF8, 0x8B, 0x45, 0xF4, 0xBB, 0x01,
        0x00, 0x00, 0x00, 0xBA, 0x08, 0x00, 0x00, 0x00, 0x05, 0x70, 0x03, 0x00, 0x00, 0xE8, 0xC5,
        0x7C, 0x0D, 0x00, 0x8B, 0x4D, 0xF8, 0x8B, 0x45, 0xF4, 0xBB, 0x01, 0x00, 0x00, 0x00, 0xBA,
        0x04, 0x00, 0x00, 0x00, 0x05, 0x24, 0x03, 0x00, 0x00, 0xE8, 0xAB, 0x7C, 0x0D, 0x00, 0x8B,
        0x45, 0xF8, 0xE8, 0x53, 0x0D, 0x0D, 0x00, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xEC, 0x89, 0x55, 0xF0,
        0x89, 0x5D, 0xF4, 0x8B, 0x7D, 0xEC, 0x29, 0xC9, 0x49, 0x31, 0xC0, 0xF2, 0xAE, 0xF7, 0xD1,
        0x49, 0x89, 0x4D, 0xFC, 0x8B, 0x45, 0xF4, 0xE8, 0x86, 0x00, 0x00, 0x00, 0x8B, 0x55, 0xF4,
        0x8B, 0x45, 0xEC, 0xE8, 0x0B, 0xFE, 0xFF, 0xFF, 0x98, 0x3B, 0x45, 0xF0, 0x7C, 0x63, 0x8B,
        0x55, 0xF4, 0xB8, 0xA5, 0x79, 0x59, 0x00, 0xE8, 0xF8, 0xFD, 0xFF, 0xFF, 0x98, 0x89, 0x45,
        0xF8, 0x83, 0x7D, 0xFC, 0x00, 0x74, 0x22, 0x8B, 0x55, 0xF4, 0x8B, 0x45, 0xEC, 0xE8, 0xE3,
        0xFD, 0xFF, 0xFF, 0x98, 0x03, 0x45, 0xF8, 0x3B, 0x45, 0xF0, 0x7E, 0x0E, 0xFF, 0x4D, 0xFC,
        0x8B, 0x45, 0xEC, 0x03, 0x45, 0xFC, 0xC6, 0x00, 0x00, 0xEB, 0xD8, 0x8B, 0x7D, 0xEC, 0xBE,
        0xAA, 0x79, 0x59, 0x00, 0x57, 0x2B, 0xC9, 0x49, 0xB0, 0x00, 0xF2, 0xAE, 0x4F, 0x8A, 0x06,
        0x88, 0x07, 0x3C, 0x00, 0x74, 0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02, 0x88, 0x47, 0x01,
        0x83, 0xC7, 0x02, 0x3C, 0x00, 0x75, 0xE8, 0x5F, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0xC7,
        0x45, 0xF8, 0x07, 0x00, 0x00, 0x00, 0x83, 0x7D, 0xF4, 0x00, 0x74, 0x07, 0xB8, 0x02, 0x00,
        0x00, 0x00, 0xEB, 0x05, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0x45, 0xFC, 0xB8, 0x1C, 0x00,
        0x00, 0x00, 0xE8, 0xDC, 0xA5, 0x01, 0x00, 0xA3, 0xDC, 0x26, 0x85, 0x00, 0xB8, 0x82, 0x00,
        0x00, 0x00, 0xE8, 0xCD, 0xA5, 0x01, 0x00, 0xA3, 0xE0, 0x26, 0x85, 0x00, 0xB8, 0x2E, 0x03,
        0x00, 0x00, 0xE8, 0xBE, 0xA5, 0x01, 0x00, 0xA3, 0xE4, 0x26, 0x85, 0x00, 0xB8, 0xFD, 0x02,
        0x00, 0x00, 0xE8, 0xAF, 0xA5, 0x01, 0x00, 0x6A, 0xFF, 0xA3, 0xE8, 0x26, 0x85, 0x00, 0x68,
        0xC0, 0x5C, 0x51, 0x00, 0x8B, 0x5D, 0xF8, 0x6A, 0x02, 0x83, 0xFB, 0x08, 0x7E, 0x07, 0xB8,
        0x08, 0x00, 0x00, 0x00, 0xEB, 0x03, 0x8B, 0x45, 0xF8, 0x50, 0x8B, 0x45, 0xF0, 0x50, 0x6A,
        0x00, 0x8B, 0x45, 0xFC, 0xB9, 0xE4, 0x26, 0x85, 0x00, 0xBB, 0x02, 0x00, 0x00, 0x00, 0xBA,
        0xDC, 0x26, 0x85, 0x00, 0xE8, 0xE1, 0xC5, 0xF6, 0xFF, 0x89, 0xEC, 0x5D, 0x59, 0x5B, 0xC3,
    ],
];

pub const R617FG_DIRECT_CALLS: [&[(u16, u32)]; 14] = [
    &[],
    &[(76, 0x005524E0), (122, 0x00545B30)],
    &[(104, 0x00490500)],
    &[],
    &[(13, 0x00487810)],
    &[],
    &[],
    &[(104, 0x00545990), (147, 0x0056A940)],
    &[
        (46, 0x00557120),
        (77, 0x004F2830),
        (117, 0x00556FD0),
        (131, 0x00481FF0),
    ],
    &[(42, 0x004F2830), (117, 0x005572A0), (151, 0x00547C8C)],
    &[(11, 0x00526650), (140, 0x00546C10), (151, 0x005265A0)],
    &[
        (29, 0x00546118),
        (66, 0x0054D220),
        (92, 0x0054D220),
        (118, 0x0054D220),
        (144, 0x0054D220),
        (152, 0x005462D0),
    ],
    &[
        (37, 0x0049F4B0),
        (48, 0x0049F240),
        (67, 0x0049F240),
        (88, 0x0049F240),
    ],
    &[
        (47, 0x00530080),
        (62, 0x00530080),
        (77, 0x00530080),
        (92, 0x00530080),
        (154, 0x004820F0),
    ],
];

// ---- dump observations (read via kit.load() at generation time) ----
pub const R617FG_49D850_STATE: [u32; 7] = [0; 7];
pub const R617FG_49D850_HANDLES_A: [[u32; 2]; 7] = [
    [0x00000000, 0x00000000],
    [0x00000000, 0x00000000],
    [0x00000000, 0x00000000],
    [0x00000000, 0x00000000],
    [0x00000000, 0x00000000],
    [0x0686E4B8, 0x0686BBB0],
    [0x00000000, 0x00000000],
];
pub const R617FG_49D850_HANDLES_B: [[u32; 2]; 7] = [
    [0x00000000, 0x00000000],
    [0x00000000, 0x00000000],
    [0x00000000, 0x00000000],
    [0x00000000, 0x00000000],
    [0x00000000, 0x00000000],
    [0x0686E5A8, 0x0686BCA0],
    [0x00000000, 0x00000000],
];
pub const R617FG_49D850_FONT_A: &[u8] = b"arial10b.ffn\0";
pub const R617FG_49D850_FONT_B: &[u8] = b"galext18.ffn\0";
pub const R617FG_49D850_FONT_PTR: [u32; 2] = [0x00597A8F, 0x00597A9C];
pub const R617FG_491060_PTR: [u32; 7] = [
    0x0068C870, 0x0068C870, 0x0068C870, 0x0068C870, 0x0068C870, 0x0068C8D0, 0x0068C870,
];
pub const R617FG_491060_START: [u16; 7] = [0, 0, 0, 0, 0, 41, 0];
pub const R617FG_491060_F26: [u16; 7] = [100, 100, 100, 100, 100, 100, 100];
pub const R617FG_491060_F28: [u16; 7] = [100, 100, 100, 100, 100, 100, 100];
pub const R617FG_491060_ROWS_PAIRFINAL: [u32; 14] = [4, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 0];
pub const R617FG_491060_ROWS_DIALOG: [u32; 27] = [
    3, 6, 22, 6, 22, 6, 22, 6, 22, 6, 4, 6, 4, 6, 6, 6, 6, 5, 4, 4, 36, 6, 22, 5, 40, 40, 0,
];
pub const R617FG_4F1500_BYTES: [u8; 16] = [
    0x2E, 0x2E, 0x2E, 0x2E, 0x00, 0x2E, 0x2E, 0x2E, 0x00, 0x25, 0x64, 0x2F, 0x25, 0x64, 0x2F, 0x25,
];
pub const R617FG_4878F0_COUNT: [i32; 7] = [20, 20, 20, 20, 20, 20, 20];
pub const R617FG_4878F0_KEYS: [i32; 20] = [
    1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
];
pub const R617FG_4878F0_WIDTHS: [i32; 20] = [
    640, 800, 1024, 1280, 1280, 1280, 1366, 1600, 1600, 1920, 1920, 1920, 2560, 2560, 2560, 3440,
    3456, 3840, 5120, 7680,
];
pub const R617FG_4878F0_HEIGHTS: [i32; 20] = [
    480, 600, 768, 720, 960, 1024, 768, 900, 1200, 1080, 1200, 1440, 1080, 1440, 1600, 1440, 2160,
    2160, 2880, 4320,
];
pub const R617FG_4878F0_BPP: [i32; 20] = [
    32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32,
];
pub const R617FG_4878F0_SELECTED: [i32; 7] = [17, 17, 17, 17, 17, 17, 17];
pub const R617FG_4878F0_SEL_SECONDARY: [i32; 7] = [3840, 3840, 3840, 3840, 3840, 3840, 3840];
pub const R617FG_4878F0_SEL_TERTIARY: [i32; 7] = [32, 32, 32, 32, 32, 32, 32];
pub const R617FG_4EEBA0_5BCFC8: [u32; 7] = [131072, 131072, 131072, 131072, 131072, 131072, 131072];
pub const R617FG_4406C0_660DF0: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R617FG_4406C0_660E30: [u32; 7] = [
    0x0065C2F0, 0x0065C2F0, 0x0065C2F0, 0x0065C2F0, 0x0065C2F0, 0x00000000, 0x0065C2F0,
];
pub const R617FG_4406C0_660EC8: [u32; 7] = [
    0x0065FE50, 0x0065FE50, 0x0065FE50, 0x0065FE50, 0x0065FE50, 0x00000000, 0x0065FE50,
];
pub const R617FG_4406C0_OBJ_65C2F0: [u32; 8] = [
    0x00000008, 0x00661D98, 0x00661D98, 0x00000000, 0x00000000, 0xC2A1C493, 0x4104D4AA, 0x428209E8,
];
pub const R617FG_56A9E0_OBJ_A: [u32; 14] = [
    0x57494E44, 0x00000280, 0x000001E0, 0x00000000, 0x00000000, 0x00000280, 0x000001E0, 0x00017810,
    0x0E3C6020, 0x00000000, 0x00000500, 0x052E00A8, 0x052E0830, 0x00000000,
];
pub const R617FG_56A9E0_OBJ_B: [u32; 14] = [
    0x57494E44, 0x00000280, 0x000001E0, 0x00000000, 0x00000000, 0x00000280, 0x000001E0, 0x00027810,
    0x0E3C6020, 0x00000000, 0x00000500, 0x052E00A8, 0x052E0830, 0x00000000,
];
pub const R617FG_56A9E0_5C3930: [u32; 7] = [16, 16, 16, 16, 16, 16, 16];
pub const R617FG_56A9E0_VIDWIND: &[u8] = b"VIDWIND\0rowtbl\0\0packed\0\0%dto%d\0\0";
pub const R617FG_4F1E40_STATE: [u32; 7] = [0; 7];
pub const R617FG_4F1E40_SAVED: [u8; 10] = [0; 10];
pub const R617FG_4F1E40_LOOKUP_COUNT: [u32; 7] = [0; 7];
pub const R617FG_4F1E40_ROW0_LOOKUP: [u32; 7] = [0; 7];
pub const R617FG_4F1E40_ROW0_FLAGS: [u32; 7] = [0; 7];
pub const R617FG_4F2CA0_82651C: [u32; 7] = [0; 7];
pub const R617FG_4F2CA0_826518: [u32; 7] = [0; 7];
pub const R617FG_4F2CA0_823E00: [u32; 7] = [0; 7];
pub const R617FG_4F2CA0_ENTRY0: [u8; 20] = [0; 20];
pub const R617FG_463D00_68210C: [i32; 30] = [0; 30];
pub const R617FG_463D00_87F334: [u32; 7] = [0; 7];
pub const R617FG_463D00_5CF0B0: [u32; 7] = [
    0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0xFFFFFFFF, 0x00000002,
];
pub const R617FG_463D00_9EF370: [u8; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R617FG_4754E0_MODE: &[u8] = b"wb\0";
pub const R617FG_4754E0_OFFSET_328: u32 = 0x328;
pub const R617FG_4754E0_OFFSET_370: u32 = 0x370;
pub const R617FG_4754E0_OFFSET_324: u32 = 0x324;
pub const R617FG_4754E0_VERSION: u32 = 2;
pub const R617FG_49F400_CHECK_SUFFIX: &[u8] = b"....";
pub const R617FG_49F400_APPEND_SUFFIX: &[u8] = b"...";
pub const R617FG_49F400_72B5BC: [u32; 7] = [0, 0, 0, 0, 0, 1, 0];
pub const R617FG_49F400_729284: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
pub const R617FG_49F400_853A98: [u32; 7] = [3840, 3840, 3840, 3840, 3840, 640, 3840];
pub const R617FG_49F400_59799D_BITS: u32 = 0x44200000;
pub const R617FG_49F400_5C3998: [u32; 7] = [0; 7];
pub const R617FG_515A70_RESOURCE_IDS: [i32; 4] = [0x1C, 0x82, 0x32E, 0x2FD];
pub const R617FG_515A70_GLOBALS: [u32; 4] = [0; 4];
pub const R617FG_515A70_CALLBACK_HEAD: [u8; 8] = [0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC];

// ===========================================================================
// Shared helpers
// ===========================================================================

/// Decode the `call rel32` target at `off` in a dumped body.
pub fn r617fg_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let end = off.checked_add(5)?;
    if code.get(off..end)?.first() != Some(&0xE8) {
        return None;
    }
    let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
    Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
}

fn r617fg_mmx_word(value: u64, lane: u32) -> u16 {
    ((value >> (16 * lane)) & 0xFFFF) as u16
}

fn r617fg_mmx_dword(value: u64, lane: u32) -> u32 {
    ((value >> (32 * lane)) & 0xFFFF_FFFF) as u32
}

/// `PUNPCKLBW`: interleave the low four bytes of both operands into words.
fn r617fg_mmx_unpack_low_bytes(a: u64, b: u64) -> u64 {
    let mut out = 0u64;
    for lane in 0..4 {
        let low = (a >> (8 * lane)) & 0xFF;
        let high = (b >> (8 * lane)) & 0xFF;
        out |= (low | (high << 8)) << (16 * lane);
    }
    out
}

/// `PMADDWD`: two signed 16x16 pair products per dword lane, wrapped to 32 bits.
fn r617fg_mmx_madd_words(a: u64, b: u64) -> u64 {
    let mut out = 0u64;
    for lane in 0..2 {
        let a0 = i32::from(r617fg_mmx_word(a, 2 * lane) as i16);
        let a1 = i32::from(r617fg_mmx_word(a, 2 * lane + 1) as i16);
        let b0 = i32::from(r617fg_mmx_word(b, 2 * lane) as i16);
        let b1 = i32::from(r617fg_mmx_word(b, 2 * lane + 1) as i16);
        let sum = a0.wrapping_mul(b0).wrapping_add(a1.wrapping_mul(b1));
        out |= u64::from(sum as u32) << (32 * lane);
    }
    out
}

/// `PSRLWI`: logical shift right of each 16-bit lane.
fn r617fg_mmx_shift_words_right(a: u64, count: u32) -> u64 {
    let mut out = 0u64;
    for lane in 0..4 {
        let word = u32::from(r617fg_mmx_word(a, lane)) >> count;
        out |= u64::from(word) << (16 * lane);
    }
    out
}

/// `PSRADI`: arithmetic shift right of each 32-bit lane.
fn r617fg_mmx_shift_dwords_right(a: u64, count: u32) -> u64 {
    let mut out = 0u64;
    for lane in 0..2 {
        let value = r617fg_mmx_dword(a, lane) as i32 >> count;
        out |= u64::from(value as u32) << (32 * lane);
    }
    out
}

/// `PADDW`: wrapping addition of four 16-bit lanes.
fn r617fg_mmx_add_words(a: u64, b: u64) -> u64 {
    let mut out = 0u64;
    for lane in 0..4 {
        let sum = r617fg_mmx_word(a, lane).wrapping_add(r617fg_mmx_word(b, lane));
        out |= u64::from(sum) << (16 * lane);
    }
    out
}

fn r617fg_sat_i16(value: i32) -> u16 {
    value.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16 as u16
}

fn r617fg_sat_i8(value: i16) -> u8 {
    value.clamp(i16::from(i8::MIN), i16::from(i8::MAX)) as i8 as u8
}

/// `PACKSSDW`: saturate four signed dwords into four signed words.
fn r617fg_mmx_pack_dwords_to_words(a: u64, b: u64) -> u64 {
    let lanes = [
        r617fg_mmx_dword(a, 0) as i32,
        r617fg_mmx_dword(a, 1) as i32,
        r617fg_mmx_dword(b, 0) as i32,
        r617fg_mmx_dword(b, 1) as i32,
    ];
    let mut out = 0u64;
    for (lane, value) in lanes.into_iter().enumerate() {
        out |= u64::from(r617fg_sat_i16(value)) << (16 * lane);
    }
    out
}

/// `PACKSSWB`: saturate eight signed words into eight signed bytes.
fn r617fg_mmx_pack_words_to_bytes(a: u64, b: u64) -> u64 {
    let mut out = 0u64;
    for lane in 0..4 {
        out |= u64::from(r617fg_sat_i8(r617fg_mmx_word(a, lane) as i16)) << (8 * lane);
        out |= u64::from(r617fg_sat_i8(r617fg_mmx_word(b, lane) as i16)) << (8 * (4 + lane));
    }
    out
}

/// `pxor(por(psrldi(x, 16), x), 0xFFFF)` replicated to both halves of the
/// 64-bit weight register. Only the low 16 bits are complemented.
fn r617fg_mmx_weight_lanes(value: u32) -> u64 {
    let combined = (value | (value >> 16)) ^ 0xFFFF;
    let low = u64::from(combined);
    low | (low << 32)
}

/// The per-pass weight increment: the shifted term uses `a8 - 1`, the direct
/// term uses `a8`.
fn r617fg_mmx_weight_increment(a8: u32) -> u64 {
    let combined = ((a8.wrapping_sub(1) >> 16) | a8) ^ 0xFFFF;
    let low = u64::from(combined);
    low | (low << 32)
}

fn r617fg_read_u32_le(bytes: &[u8], offset: usize) -> u32 {
    let mut raw = [0u8; 4];
    let available = bytes.len().saturating_sub(offset).min(4);
    if let Some(source) = bytes.get(offset..offset.saturating_add(available)) {
        raw[..available].copy_from_slice(source);
    }
    u32::from_le_bytes(raw)
}

fn r617fg_store_dword_le(dst: &mut [u8], offset: usize, value: u32) {
    for (i, byte) in value.to_le_bytes().into_iter().enumerate() {
        if let Some(slot) = dst.get_mut(offset.saturating_add(i)) {
            *slot = byte;
        }
    }
}

// ===========================================================================
// 0x005829F0 -- 157 B: 8-bit stereo fixed-point MMX resampler kernel.
// ===========================================================================

/// `sub_5829F0` @ 0x005829F0.
///
/// `a1` is the hidden `mm0` input (the low four bytes are consumed by the
/// first `PUNPCKLBW`). `a3` is the base offset into `src`; the 64-bit
/// accumulator (`hi = *a5`, `lo = *a6`) selects the source dword at
/// `a3 + 2 * hi`, and each pass advances it by `(a7 << 32) | a8`. Each pass
/// stores a dword at `dst[2 * pass..]` (overlapping the next store by two
/// bytes). The loop is a do/while: `a2 <= 1` still runs once.
pub fn r617fg_5829f0(
    mut a1: u64,
    a2: i32,
    a3: usize,
    dst: &mut [u8],
    a5: &mut u32,
    a6: &mut u32,
    a7: u32,
    a8: u32,
    src: &[u8],
) {
    let mut weights = r617fg_mmx_weight_lanes(*a6);
    let increment = r617fg_mmx_weight_increment(a8);
    let mut accumulator = (u64::from(*a5) << 32) | u64::from(*a6);
    let passes = a2.max(1) as usize;
    for pass in 0..passes {
        let hi = (accumulator >> 32) as usize;
        let base = a3 + 2 * hi;
        let low_dword = r617fg_read_u32_le(src, base);
        let high_dword = r617fg_read_u32_le(src, base + 2);
        let unpacked = r617fg_mmx_unpack_low_bytes(u64::from(low_dword), u64::from(high_dword));
        let products = r617fg_mmx_madd_words(
            r617fg_mmx_unpack_low_bytes(a1, unpacked),
            r617fg_mmx_shift_words_right(weights, 1),
        );
        let rounded = r617fg_mmx_shift_dwords_right(products, 23);
        weights = r617fg_mmx_add_words(weights, increment);
        a1 = r617fg_mmx_pack_words_to_bytes(
            r617fg_mmx_pack_dwords_to_words(rounded, unpacked),
            unpacked,
        );
        r617fg_store_dword_le(dst, pass.saturating_mul(2), a1 as u32);
        accumulator = accumulator.wrapping_add((u64::from(a7) << 32) | u64::from(a8));
    }
    *a6 = accumulator as u32;
    *a5 = (accumulator >> 32) as u32;
}

// ===========================================================================
// 0x0049D850 -- 158 B: paired slot cleanup with the 16-ms state guard.
// ===========================================================================

/// `sub_49D850` @ 0x0049D850.
///
/// Saves `dword_5C3998`, forces it to 16 for the duration, clears each of the
/// two pairs `dword_5B8490[4*i]` / `dword_5B8488[4*i]` (calling the matching
/// release helper with the handle) and restores the saved value, returning it.
pub fn r617fg_49d850(
    handles_a: &mut [u32; 2],
    handles_b: &mut [u32; 2],
    state: &mut u32,
    mut release_a: impl FnMut(u32, u32),
    mut release_b: impl FnMut(u32, u32),
) -> u32 {
    let saved = *state;
    *state = 16;
    for i in 0..2 {
        if handles_a[i] != 0 {
            let handle = handles_a[i];
            release_a(handle, *state);
            handles_a[i] = 0;
        }
        if handles_b[i] != 0 {
            let handle = handles_b[i];
            release_b(handle, *state);
            handles_b[i] = 0;
        }
    }
    *state = saved;
    saved
}

// ===========================================================================
// 0x00491060 -- 159 B: scans a 280-byte-stride table and moves a remembered row.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R617fg491060Global {
    /// Signed high word of the dword at `dword_72939C + 0x16` (word at +0x18).
    pub start: i16,
    /// `word_72939C + 0x1A`.
    pub field26: u16,
    /// `word_72939C + 0x1C`.
    pub field28: u16,
}

/// `sub_491060` @ 0x00491060.
///
/// Starts at `g.start`, stops with `false` at the first row whose first dword
/// is zero, and when `target_index` is reached (`&dword_68DB34[70*i] == a1`)
/// copies `field26` to `field28` when `allow` (the `sub_490500` result) is
/// true and writes `i - word[+0x18]` (low 16 bits) to `field26`.
pub fn r617fg_491060(
    g: &mut R617fg491060Global,
    target_index: i32,
    row_first: impl Fn(i32) -> u32,
    allow: bool,
) -> bool {
    let mut i = g.start as i32;
    loop {
        if row_first(i) == 0 {
            return false;
        }
        if i == target_index {
            break;
        }
        i += 1;
    }
    if allow {
        g.field28 = g.field26;
    }
    let base = u32::from(g.start as u16) as i32;
    g.field26 = (i - base) as u16;
    true
}

// ===========================================================================
// 0x004F1500 -- 159 B: in-place 4-byte group rotation.
// ===========================================================================

/// `sub_4F1500` @ 0x004F1500.
///
/// For each full 4-byte group below `a2`: when `a3 != 0` rotate left
/// (`[b1,b2,b3,b0]`), otherwise rotate right (`[b3,b0,b1,b2]`). Returns the
/// number of groups visited (`a2` when the buffer is large enough, 0 for
/// `a2 <= 0`).
pub fn r617fg_4f1500(buf: &mut [u8], a2: i32, a3: u32) -> i32 {
    let mut i = 0i32;
    while i < a2 {
        let off = (i as usize).saturating_mul(4);
        let Some(group) = buf.get_mut(off..off.saturating_add(4)) else {
            break;
        };
        let b = [group[0], group[1], group[2], group[3]];
        if a3 != 0 {
            group[0] = b[1];
            group[1] = b[2];
            group[2] = b[3];
            group[3] = b[0];
        } else {
            group[0] = b[3];
            group[1] = b[0];
            group[2] = b[1];
            group[3] = b[2];
        }
        i += 1;
    }
    i
}

// ===========================================================================
// 0x004878F0 -- 160 B: select a display-mode row by key.
// ===========================================================================

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R617fg4878f0State {
    /// `dword_727524`.
    pub count: i32,
    /// `dword_727528[69 * i]` (key column).
    pub keys: Vec<i32>,
    /// `dword_72752C[69 * i]` (width column).
    pub secondary: Vec<i32>,
    /// `dword_727534[69 * i]` (bpp column).
    pub tertiary: Vec<i32>,
    /// `dword_7C3D20`.
    pub selected: i32,
    /// `dword_7C3D24`.
    pub sel_secondary: i32,
    /// `dword_7C3D28`.
    pub sel_tertiary: i32,
}

/// `sub_4878F0` @ 0x004878F0.
///
/// Calls `sub_487810(a2)` through `refresh` (which refills the table and
/// returns the loop start in edx), searches `keys[i] == a1` for
/// `start <= i < count`, then loads columns 1/2 into `7C3D24`/`7C3D28` and
/// sets `7C3D20 = i`. A miss falls back to row 0.
pub fn r617fg_4878f0(
    a1: i32,
    st: &mut R617fg4878f0State,
    mut refresh: impl FnMut(&mut R617fg4878f0State) -> i32,
) -> i32 {
    let start = refresh(st);
    let mut i = start;
    while i < st.count {
        let idx = i as usize;
        if st.keys.get(idx).copied().unwrap_or(0) == a1 {
            st.selected = i;
            st.sel_secondary = st.secondary.get(idx).copied().unwrap_or(0);
            let result = st.tertiary.get(idx).copied().unwrap_or(0);
            st.sel_tertiary = result;
            return result;
        }
        i += 1;
    }
    st.sel_secondary = st.secondary.first().copied().unwrap_or(0);
    let result = st.tertiary.first().copied().unwrap_or(0);
    st.selected = 0;
    st.sel_tertiary = result;
    result
}

// ===========================================================================
// 0x004EEBA0 -- 162 B: clamp to a power of two.
// ===========================================================================

/// `sub_4EEBA0` @ 0x004EEBA0.
///
/// If `a1 > a2` return `a2`; otherwise return the largest power of two <= a1
/// (capped at 256, floored at 1).
pub fn r617fg_4eeba0(a1: i32, a2: i32) -> i32 {
    if a1 > a2 {
        return a2;
    }
    if a1 >= 256 {
        return 256;
    }
    if a1 >= 128 {
        return 128;
    }
    if a1 >= 64 {
        return 64;
    }
    if a1 >= 32 {
        return 32;
    }
    if a1 >= 16 {
        return 16;
    }
    if a1 >= 8 {
        return 8;
    }
    if a1 >= 4 {
        return 4;
    }
    if a1 >= 2 {
        return 2;
    }
    1
}

// ===========================================================================
// 0x004406C0 -- 163 B: rotate a local offset by a 3x3 matrix and add position.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R617fg4406c0State {
    /// `self + 0xEC` (three floats).
    pub v: [f32; 3],
    /// `*(self + 4) + 0x34` (nine floats, stored as columns).
    pub m: [f32; 9],
    /// `*(self + 4) + 8` (three floats).
    pub pos: [f32; 3],
    /// `self + 0x14` (three floats, overwritten).
    pub out: [f32; 3],
}

/// `sub_4406C0` @ 0x004406C0.
///
/// `out[0] = pos[0] + v[0]*m[0] + v[1]*m[3] + v[2]*m[6]` and likewise for
/// lanes 1/2 (`m[1],m[4],m[7]` and `m[2],m[5],m[8]`). Returns `pos`.
pub fn r617fg_4406c0(st: &mut R617fg4406c0State) -> [f32; 3] {
    let v = st.v;
    let m = st.m;
    let p = st.pos;
    let r = [
        p[0] + (v[0] * m[0] + v[1] * m[3] + v[2] * m[6]),
        p[1] + (v[0] * m[1] + v[1] * m[4] + v[2] * m[7]),
        p[2] + (v[0] * m[2] + v[1] * m[5] + v[2] * m[8]),
    ];
    st.out = r;
    p
}

// ===========================================================================
// 0x0056A9E0 -- 163 B: bounds check, pool select, allocate and initialize.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R617fg56a9e0Args {
    pub a1: i32,
    pub a2: i32,
    pub a3: i32,
    pub a4: i32,
    pub a6: i32,
    pub a7: i32,
}

/// `sub_56A9E0` @ 0x0056A9E0.
///
/// Rejects `a1` outside `0..=0x960` or `a2` outside `0..=0x640`. `a5 == -1`
/// returns the static object at `0x5C44A8`, `a5 == -2` the one at `0x5C44E0`,
/// otherwise `sub_545990("VIDWIND", 56, a5)` is called. In all cases
/// `sub_56A940(obj, a1, a4, a2, a3, a6, a7)` is invoked and `obj` returned.
pub fn r617fg_56a9e0(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    a7: i32,
    mut allocate: impl FnMut(u32, i32, i32) -> Option<u32>,
    mut init: impl FnMut(u32, R617fg56a9e0Args),
) -> Option<u32> {
    if a1 < 0 || a1 > 0x960 || a2 < 0 || a2 > 0x640 {
        return None;
    }
    let object = if a5 == -1 {
        0x005C_44A8
    } else if a5 == -2 {
        0x005C_44E0
    } else {
        allocate(0x005A_AA7C, 56, a5)?
    };
    init(
        object,
        R617fg56a9e0Args {
            a1,
            a2,
            a3,
            a4,
            a6,
            a7,
        },
    );
    Some(object)
}

// ===========================================================================
// 0x004F1E40 -- 164 B: lazy connect / reconnect state machine.
// ===========================================================================

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R617fg4f1e40State {
    /// `dword_823E00` (0 = idle, 2 = connected).
    pub state: i32,
    /// `unk_8244F0` (10 bytes copied to the stack before the call).
    pub saved: [u8; 10],
    /// `dword_823DFC` (row count for `sub_4F2830`).
    pub lookup_count: i32,
    /// `dword_823E18[11 * i]` (row keys).
    pub lookup_keys: Vec<i32>,
}

/// `sub_4F2830` @ 0x004F2830, the small linear lookup used by `4F1E40`.
pub fn r617fg_4f2830(st: &R617fg4f1e40State, a1: i32) -> i32 {
    for i in 0..st.lookup_count {
        if st.lookup_keys.get(i as usize).copied().unwrap_or(0) == a1 {
            return i;
        }
    }
    -1
}

/// `sub_4F1E40` @ 0x004F1E40.
///
/// If `state == 2` return 1. If `state != 0` tear the backend at `0x823D48`
/// down. Reset to 0, look up mode 2, compute `row = 0x823E08 + 44 * index`
/// and call `sub_556FD0(0x823D48, 0, row + 0x18, 0x5BD03C, 0x406, saved, a1)`.
/// Success sets state 2 and returns 1; failure calls `sub_481FF0(0x2F9)` and
/// returns 0.
pub fn r617fg_4f1e40(
    a1: i32,
    st: &mut R617fg4f1e40State,
    mut teardown: impl FnMut(u32),
    mut lookup: impl FnMut(&R617fg4f1e40State, i32) -> i32,
    mut attempt: impl FnMut(&[u8; 10], i32, i32) -> bool,
    mut fatal: impl FnMut(i32),
) -> i32 {
    if st.state == 2 {
        return 1;
    }
    if st.state != 0 {
        teardown(0x0082_3D48);
    }
    st.state = 0;
    let index = lookup(st, 2);
    let row = 0x0082_3E08u32.wrapping_add(44u32.wrapping_mul(index as u32));
    let field = row.wrapping_add(0x18) as i32;
    let saved = st.saved;
    if !attempt(&saved, a1, field) {
        fatal(0x2F9);
        return 0;
    }
    st.state = 2;
    1
}

// ===========================================================================
// 0x004F2CA0 -- 164 B: per-row poll and destroy loop.
// ===========================================================================

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R617fg4f2ca0State {
    /// `dword_82651C`.
    pub mode_82651c: i32,
    /// `dword_826518`.
    pub mode_826518: i32,
    /// `dword_823E00`.
    pub state_823e00: i32,
    /// Seven 20-byte rows at `0x824448`.
    pub entries: [[u8; 20]; 7],
}

/// `sub_4F2CA0` @ 0x004F2CA0.
///
/// Gated by `mode_82651c != 2 && mode_826518 == 3`. Looks up
/// `dword_823E00`, computes `result = 11 * index` and checks
/// `dword_823E1C[result]`. When zero, loops `i in 0..7`: calls
/// `sub_5572A0(0x823D48, a1, &entry)`; on non-zero result calls
/// `sub_547C8C(&entry, 20)`; sets `result = i` each pass (so a full loop
/// returns 6). Returns `a1` when the gate fails.
pub fn r617fg_4f2ca0(
    a1: i32,
    st: &mut R617fg4f2ca0State,
    mut lookup: impl FnMut(&R617fg4f2ca0State, i32) -> i32,
    mut row_flag: impl FnMut(i32) -> u32,
    mut probe: impl FnMut(i32, i32, &[u8; 20]) -> bool,
    mut destroy: impl FnMut(&mut [u8; 20], u32),
) -> i32 {
    let mut result = a1;
    if st.mode_82651c != 2 && st.mode_826518 == 3 {
        let index = lookup(st, st.state_823e00);
        result = index.wrapping_mul(11);
        if row_flag(index) == 0 {
            for i in 0..7 {
                let hit = probe(0x0082_3D48, a1, &st.entries[i]);
                if hit {
                    destroy(&mut st.entries[i], 20);
                }
                result = i as i32;
            }
        }
    }
    result
}

// ===========================================================================
// 0x00463D00 -- 165 B: shift the 10x3 event table and finalize the old row.
// ===========================================================================

/// `sub_463D00` @ 0x00463D00.
///
/// Calls `sub_526650()` (passed in as `probe_result`). If it is zero or
/// `rows[0][0] == 0`, returns it unchanged. Otherwise shifts rows 1..9 down
/// one row (rows 0..8 = old rows 1..9), clears row 9, and returns
/// `sub_5265A0(old_row0[1], old_row0[2])`.
pub fn r617fg_463d00(
    probe_result: i32,
    rows: &mut [[i32; 3]; 10],
    mut finalize: impl FnMut(i32, i32) -> i32,
) -> i32 {
    if probe_result == 0 {
        return 0;
    }
    if rows[0][0] == 0 {
        return probe_result;
    }
    let old = rows[0];
    for i in 0..9 {
        rows[i] = rows[i + 1];
    }
    rows[9] = [0; 3];
    finalize(old[1], old[2])
}

// ===========================================================================
// 0x004754E0 -- 165 B: write the 20-byte save header.
// ===========================================================================

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R617fg4754e0Record {
    /// `*(u32 *)(record + 0x324)`.
    pub at_324: u32,
    /// `*(u32 *)(record + 0x328)`.
    pub at_328: u32,
    /// `*(u64 *)(record + 0x370)`.
    pub at_370: u64,
}

/// `sub_4754E0` @ 0x004754E0.
///
/// Opens the path with mode `"wb"` (dump `0x594525`); returns 1 on failure.
/// Writes 4-byte `2`, 4-byte `record.at_328`, 8-byte `record.at_370`, and
/// 4-byte `record.at_324`, then closes and returns 0.
pub fn r617fg_4754e0(
    filename: &str,
    rec: &R617fg4754e0Record,
    mut open: impl FnMut(&str, &str) -> Option<u32>,
    mut write: impl FnMut(u32, &[u8]),
    mut close: impl FnMut(u32),
) -> i32 {
    let Some(handle) = open(filename, "wb") else {
        return 1;
    };
    write(handle, &2u32.to_le_bytes());
    write(handle, &rec.at_328.to_le_bytes());
    write(handle, &rec.at_370.to_le_bytes());
    write(handle, &rec.at_324.to_le_bytes());
    close(handle);
    0
}

// ===========================================================================
// 0x0049F400 -- 165 B: width-limited string truncation with "...".
// ===========================================================================

/// `sub_49F4B0` @ 0x0049F4B0: remember the text scale, mapping 18 and 36 to 0.
pub fn r617fg_49f4b0(a1: u32) -> u32 {
    if a1 == 18 || a1 == 36 {
        0
    } else {
        a1
    }
}

/// `sub_49F400` @ 0x0049F400.
///
/// Measures `buf` with `measure` (the `sub_49F240` width probe), stores
/// `sub_49F4B0(len)` in `scale_72b5bc`, and when the measured width is at
/// least `a2` truncates bytes until `measure("....") + measure(buf) <= a2`
/// (or the buffer is empty), then appends the dump suffix `"..."`. Returns
/// the low byte of the original measurement (0 after appending the suffix).
pub fn r617fg_49f400(
    buf: &mut Vec<u8>,
    a2: i32,
    scale_72b5bc: &mut u32,
    mut measure: impl FnMut(&[u8]) -> i32,
) -> u8 {
    let v12 = buf.len();
    *scale_72b5bc = r617fg_49f4b0(v12 as u32);
    let v3 = (measure(buf) as i16) as i32;
    if v3 >= a2 {
        let v11 = (measure(b"....") as i16) as i32;
        while !buf.is_empty() && v11 + (measure(buf) as i16 as i32) > a2 {
            buf.pop();
        }
        buf.extend_from_slice(b"...");
        return 0;
    }
    v3 as u8
}

// ===========================================================================
// 0x00515A70 -- 165 B: four resource ids and a fixed 10-argument dispatch.
// ===========================================================================

/// `sub_515A70` @ 0x00515A70.
///
/// `mode = a2 != 0 ? 2 : 1`; resolves ids `0x1c, 0x82, 0x32e, 0x2fd` through
/// `sub_530080` into `0x8526DC..0x8526E8`, then calls
/// `sub_4820F0(mode, 0x8526DC, 0x8526E4, 2, 0, a1, 7, 2, 0x515CC0, -1)`.
pub fn r617fg_515a70(
    a1: i32,
    a2: i32,
    ids: &mut [u32; 4],
    mut lookup: impl FnMut(i32) -> u32,
    mut dispatch: impl FnMut(i32, &[u32; 4], i32) -> i32,
) -> i32 {
    let mode = if a2 != 0 { 2 } else { 1 };
    ids[0] = lookup(0x1c);
    ids[1] = lookup(0x82);
    ids[2] = lookup(0x32e);
    ids[3] = lookup(0x2fd);
    dispatch(mode, ids, a1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r617fg_fnv64(data: &[u8]) -> u64 {
        let mut h = 0xCBF2_9CE4_8422_2325u64;
        for &b in data {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    fn r617fg_approx3(a: [f32; 3], b: [f32; 3], eps: f32) {
        for i in 0..3 {
            assert!((a[i] - b[i]).abs() <= eps, "lane {i}: {a:?} vs {b:?}");
        }
    }

    #[test]
    fn r617fg_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(R617FG_NAMES.len(), 14);
        assert_eq!(R617FG_EAS.len(), 14);
        assert_eq!(R617FG_SIZES.len(), 14);
        assert_eq!(R617FG_CODE_SHA256.len(), 14);
        assert_eq!(R617FG_CODE_FNV64.len(), 14);
        assert_eq!(R617FG_CODE.len(), 14);
        assert_eq!(R617FG_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R617FG_CODE[i].len(),
                R617FG_SIZES[i] as usize,
                "{}",
                R617FG_NAMES[i]
            );
            assert_eq!(
                r617fg_fnv64(R617FG_CODE[i]),
                R617FG_CODE_FNV64[i],
                "{}",
                R617FG_NAMES[i]
            );
            assert_eq!(R617FG_CODE_SHA256[i].len(), 64);
            for &(off, target) in R617FG_DIRECT_CALLS[i] {
                assert_eq!(
                    r617fg_call_target(R617FG_CODE[i], R617FG_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R617FG_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 31);
        assert_eq!(R617FG_EAS[0], 0x0058_29F0);
        assert_eq!(R617FG_EAS[13], 0x0051_5A70);
        assert_eq!(
            R617FG_SIZES,
            [157, 158, 159, 159, 160, 162, 163, 163, 164, 164, 165, 165, 165, 165]
        );
        // Immediates pinned in the dumped bodies.
        assert_eq!(&R617FG_CODE[0][0x64..0x68], &[0x0F, 0x71, 0xD3, 0x01]);
        assert_eq!(&R617FG_CODE[0][0x73..0x77], &[0x0F, 0x72, 0xE0, 0x17]);
        assert_eq!(
            &R617FG_CODE[1][0x16..0x20],
            &[0xC7, 0x05, 0x98, 0x39, 0x5C, 0x00, 0x10, 0x00, 0x00, 0x00]
        );
        assert_eq!(&R617FG_CODE[2][0x13..0x16], &[0xC1, 0xF8, 0x10]);
        assert_eq!(&R617FG_CODE[3][0x60..0x62], &[0x85, 0xF6]);
        assert_eq!(
            &R617FG_CODE[4][0x20..0x26],
            &[0x3B, 0x05, 0x24, 0x75, 0x72, 0x00]
        );
        assert_eq!(
            &R617FG_CODE[5][0x1B..0x22],
            &[0x81, 0x7D, 0xF8, 0x00, 0x01, 0x00, 0x00]
        );
        assert_eq!(&R617FG_CODE[5][0x3F..0x43], &[0x83, 0x7D, 0xF8, 0x40]);
        assert_eq!(&R617FG_CODE[6][0x18..0x1B], &[0x8D, 0x50, 0x34]);
        assert_eq!(&R617FG_CODE[6][0x21..0x26], &[0x05, 0xEC, 0x00, 0x00, 0x00]);
        assert_eq!(&R617FG_CODE[6][0x75..0x78], &[0x83, 0xC1, 0x14]);
        assert_eq!(&R617FG_CODE[7][0x15..0x1A], &[0x3D, 0x60, 0x09, 0x00, 0x00]);
        assert_eq!(
            &R617FG_CODE[7][0x20..0x26],
            &[0x81, 0xFA, 0x40, 0x06, 0x00, 0x00]
        );
        assert_eq!(&R617FG_CODE[7][0x5E..0x63], &[0xBA, 0x38, 0x00, 0x00, 0x00]);
        assert_eq!(&R617FG_CODE[7][0x63..0x68], &[0xB8, 0x7C, 0xAA, 0x5A, 0x00]);
        assert_eq!(&R617FG_CODE[8][0x43..0x48], &[0x68, 0x06, 0x04, 0x00, 0x00]);
        assert_eq!(&R617FG_CODE[8][0x66..0x6B], &[0xBB, 0x3C, 0xD0, 0x5B, 0x00]);
        assert_eq!(&R617FG_CODE[8][0x7E..0x83], &[0xB8, 0xF9, 0x02, 0x00, 0x00]);
        assert_eq!(
            &R617FG_CODE[8][0x8C..0x96],
            &[0xC7, 0x05, 0x00, 0x3E, 0x82, 0x00, 0x02, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R617FG_CODE[9][0x0B..0x12],
            &[0x83, 0x3D, 0x1C, 0x65, 0x82, 0x00, 0x02]
        );
        assert_eq!(
            &R617FG_CODE[9][0x18..0x1F],
            &[0x83, 0x3D, 0x18, 0x65, 0x82, 0x00, 0x03]
        );
        assert_eq!(&R617FG_CODE[9][0x63..0x68], &[0xBB, 0x48, 0x44, 0x82, 0x00]);
        assert_eq!(&R617FG_CODE[9][0x8D..0x92], &[0xBA, 0x14, 0x00, 0x00, 0x00]);
        assert_eq!(&R617FG_CODE[10][0x3D..0x41], &[0x83, 0x7D, 0xFC, 0x09]);
        assert_eq!(
            &R617FG_CODE[10][0x7D..0x82],
            &[0xBB, 0x0C, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R617FG_CODE[11][0x0E..0x15],
            &[0xC7, 0x45, 0xFC, 0x02, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R617FG_CODE[11][0x18..0x1D],
            &[0xBA, 0x25, 0x45, 0x59, 0x00]
        );
        assert_eq!(
            &R617FG_CODE[11][0x57..0x5C],
            &[0x05, 0x28, 0x03, 0x00, 0x00]
        );
        assert_eq!(
            &R617FG_CODE[11][0x71..0x76],
            &[0x05, 0x70, 0x03, 0x00, 0x00]
        );
        assert_eq!(
            &R617FG_CODE[11][0x8B..0x90],
            &[0x05, 0x24, 0x03, 0x00, 0x00]
        );
        assert_eq!(
            &R617FG_CODE[12][0x3E..0x43],
            &[0xB8, 0xA5, 0x79, 0x59, 0x00]
        );
        assert_eq!(
            &R617FG_CODE[12][0x77..0x7C],
            &[0xBE, 0xAA, 0x79, 0x59, 0x00]
        );
        assert_eq!(
            &R617FG_CODE[13][0x2A..0x2F],
            &[0xB8, 0x1C, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R617FG_CODE[13][0x39..0x3E],
            &[0xB8, 0x82, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R617FG_CODE[13][0x48..0x4D],
            &[0xB8, 0x2E, 0x03, 0x00, 0x00]
        );
        assert_eq!(
            &R617FG_CODE[13][0x57..0x5C],
            &[0xB8, 0xFD, 0x02, 0x00, 0x00]
        );
        assert_eq!(
            &R617FG_CODE[13][0x68..0x6D],
            &[0x68, 0xC0, 0x5C, 0x51, 0x00]
        );
    }

    #[test]
    fn r617fg_5829f0_matches_dump_mmx_lanes() {
        let src = R617FG_56A9E0_VIDWIND;
        assert_eq!(src.len(), 32);
        assert_eq!(src[..7], *b"VIDWIND");
        let mut dst = [0u8; 16];
        let (mut hi, mut lo) = (2u32, 0x0000_8000u32);
        r617fg_5829f0(0, 3, 0, &mut dst, &mut hi, &mut lo, 1, 0x0001_0000, src);
        assert_eq!(&dst[..8], &[36, 38, 34, 0, 57, 55, 127, 127]);
        assert_eq!((lo, hi), (0x0003_8000, 5));

        let mut dst = [0u8; 16];
        let (mut hi, mut lo) = (0u32, 0u32);
        r617fg_5829f0(
            0x0102_0304_0506_0708,
            2,
            4,
            &mut dst,
            &mut hi,
            &mut lo,
            0,
            1,
            src,
        );
        assert_eq!(&dst[..6], &[73, 78, 73, 78, 127, 127]);
        assert_eq!((lo, hi), (2, 0));

        // a2 == 0 still runs once (do/while).
        let mut dst = [0u8; 8];
        let (mut hi, mut lo) = (0u32, 0u32);
        r617fg_5829f0(0, 0, 0, &mut dst, &mut hi, &mut lo, 0, 1, src);
        assert_eq!(&dst[..4], &[85, 72, 127, 127]);
        assert_eq!((lo, hi), (1, 0));

        let mut dst = [0u8; 16];
        let (mut hi, mut lo) = (0u32, 0x0000_FFFFu32);
        r617fg_5829f0(
            0x80FF_7F01_7E02_FF03,
            2,
            0,
            &mut dst,
            &mut hi,
            &mut lo,
            0,
            0x0000_8000,
            src,
        );
        assert_eq!(&dst[..6], &[0, 0, 42, 36, 127, 127]);
        assert_eq!((lo, hi), (0x0001_FFFF, 0));
        assert_eq!(r617fg_mmx_weight_lanes(0x0001_0000), 0x0001_FFFE_0001_FFFE);
        assert_eq!(r617fg_mmx_weight_increment(1), 0x0000_FFFE_0000_FFFE);
    }

    #[test]
    fn r617fg_49d850_dump_slots_and_restores_state() {
        assert_eq!(R617FG_49D850_STATE, [0u32; 7]);
        assert_eq!(R617FG_49D850_FONT_A, b"arial10b.ffn\0");
        assert_eq!(R617FG_49D850_FONT_B, b"galext18.ffn\0");
        assert_eq!(R617FG_49D850_FONT_PTR, [0x0059_7A8F, 0x0059_7A9C]);
        assert_eq!(R617FG_49D850_HANDLES_A[5], [0x0686_E4B8, 0x0686_BBB0]);
        assert_eq!(R617FG_49D850_HANDLES_B[5], [0x0686_E5A8, 0x0686_BCA0]);

        for i in 0..7 {
            let mut ha = R617FG_49D850_HANDLES_A[i];
            let mut hb = R617FG_49D850_HANDLES_B[i];
            let mut state = R617FG_49D850_STATE[i];
            let events = std::cell::RefCell::new(Vec::new());
            let saved = r617fg_49d850(
                &mut ha,
                &mut hb,
                &mut state,
                |h, s| events.borrow_mut().push((h, s)),
                |h, s| events.borrow_mut().push((h, s)),
            );
            assert_eq!(saved, 0);
            assert_eq!(state, 0);
            assert_eq!(ha, [0, 0]);
            assert_eq!(hb, [0, 0]);
            if i == 5 {
                assert_eq!(
                    *events.borrow(),
                    vec![
                        (0x0686_E4B8, 16),
                        (0x0686_E5A8, 16),
                        (0x0686_BBB0, 16),
                        (0x0686_BCA0, 16),
                    ]
                );
            } else {
                assert!(events.borrow().is_empty());
            }
        }

        let mut ha = [0xAA, 0];
        let mut hb = [0, 0xBB];
        let mut state = 7u32;
        let events = std::cell::RefCell::new(Vec::new());
        let saved = r617fg_49d850(
            &mut ha,
            &mut hb,
            &mut state,
            |h, s| events.borrow_mut().push((h, s)),
            |h, s| events.borrow_mut().push((h, s)),
        );
        assert_eq!(saved, 7);
        assert_eq!(state, 7);
        assert_eq!(*events.borrow(), vec![(0xAA, 16), (0xBB, 16)]);
        assert_eq!(ha, [0, 0]);
        assert_eq!(hb, [0, 0]);
    }

    #[test]
    fn r617fg_491060_scans_dump_rows_and_updates_state() {
        assert_eq!(R617FG_491060_PTR[0], 0x0068_C870);
        assert_eq!(R617FG_491060_PTR[5], 0x0068_C8D0);
        assert_eq!(R617FG_491060_START, [0, 0, 0, 0, 0, 41, 0]);
        assert_eq!(R617FG_491060_F26, [100u16; 7]);
        assert_eq!(R617FG_491060_F28, [100u16; 7]);
        assert_eq!(R617FG_491060_ROWS_PAIRFINAL[0], 4);
        assert_eq!(R617FG_491060_ROWS_PAIRFINAL[13], 0);
        assert_eq!(R617FG_491060_ROWS_DIALOG[0], 3);
        assert_eq!(R617FG_491060_ROWS_DIALOG[26], 0);

        let rows = R617FG_491060_ROWS_PAIRFINAL;
        let mut g = R617fg491060Global {
            start: 0,
            field26: 100,
            field28: 100,
        };
        assert!(r617fg_491060(
            &mut g,
            0,
            |i| rows.get(i as usize).copied().unwrap_or(0),
            false
        ));
        assert_eq!((g.field26, g.field28), (0, 100));

        g.field26 = 100;
        g.field28 = 5;
        assert!(r617fg_491060(
            &mut g,
            5,
            |i| rows.get(i as usize).copied().unwrap_or(0),
            true
        ));
        assert_eq!((g.field26, g.field28), (5, 100));

        // Rows 0..12 are non-zero, row 13 is the zero sentinel.
        assert!(!r617fg_491060(
            &mut g,
            13,
            |i| rows.get(i as usize).copied().unwrap_or(0),
            false
        ));
        assert!(!r617fg_491060(
            &mut g,
            14,
            |i| rows.get(i as usize).copied().unwrap_or(0),
            false
        ));

        let rows_d = R617FG_491060_ROWS_DIALOG;
        let dialog_row = |i: i32| -> u32 {
            if i >= 41 {
                rows_d.get((i - 41) as usize).copied().unwrap_or(0)
            } else {
                0
            }
        };
        let mut gd = R617fg491060Global {
            start: 41,
            field26: 100,
            field28: 100,
        };
        assert!(r617fg_491060(&mut gd, 41, dialog_row, false));
        assert_eq!((gd.field26, gd.field28), (0, 100));
        let mut gd = R617fg491060Global {
            start: 41,
            field26: 100,
            field28: 100,
        };
        assert!(r617fg_491060(&mut gd, 66, dialog_row, false));
        assert_eq!(gd.field26, 25);
        let mut gd = R617fg491060Global {
            start: 41,
            field26: 100,
            field28: 100,
        };
        assert!(!r617fg_491060(&mut gd, 67, dialog_row, false));
    }

    #[test]
    fn r617fg_4f1500_rotates_dump_byte_groups() {
        assert_eq!(R617FG_4F1500_BYTES.len(), 16);
        let mut b = R617FG_4F1500_BYTES;
        assert_eq!(r617fg_4f1500(&mut b, 4, 1), 4);
        assert_eq!(
            b,
            [46, 46, 46, 46, 46, 46, 46, 0, 37, 100, 47, 0, 100, 47, 37, 37]
        );

        let mut b = R617FG_4F1500_BYTES;
        assert_eq!(r617fg_4f1500(&mut b, 4, 0), 4);
        assert_eq!(
            b,
            [46, 46, 46, 46, 46, 0, 46, 46, 47, 0, 37, 100, 37, 37, 100, 47]
        );

        let mut b = R617FG_4F1500_BYTES;
        assert_eq!(r617fg_4f1500(&mut b, 0, 1), 0);
        assert_eq!(b, R617FG_4F1500_BYTES);
        let mut b = [1u8, 2, 3, 4, 5];
        assert_eq!(r617fg_4f1500(&mut b, 3, 1), 1);
        assert_eq!(b, [2, 3, 4, 1, 5]);
    }

    #[test]
    fn r617fg_4878f0_selects_dump_layout_rows_and_falls_back() {
        assert_eq!(R617FG_4878F0_COUNT, [20; 7]);
        assert_eq!(R617FG_4878F0_KEYS[0], 1);
        assert_eq!(R617FG_4878F0_KEYS[19], 20);
        assert_eq!(R617FG_4878F0_WIDTHS[17], 3840);
        assert_eq!(R617FG_4878F0_HEIGHTS[17], 2160);
        assert_eq!(R617FG_4878F0_BPP[17], 32);
        assert_eq!(R617FG_4878F0_SELECTED, [17; 7]);
        assert_eq!(R617FG_4878F0_SEL_SECONDARY, [3840; 7]);
        assert_eq!(R617FG_4878F0_SEL_TERTIARY, [32; 7]);

        let mut st = R617fg4878f0State {
            count: 0,
            keys: Vec::new(),
            secondary: Vec::new(),
            tertiary: Vec::new(),
            selected: 17,
            sel_secondary: 3840,
            sel_tertiary: 32,
        };
        let mut refresh = |st: &mut R617fg4878f0State| -> i32 {
            st.count = R617FG_4878F0_COUNT[0];
            st.keys = R617FG_4878F0_KEYS.to_vec();
            st.secondary = R617FG_4878F0_WIDTHS.to_vec();
            st.tertiary = R617FG_4878F0_BPP.to_vec();
            0
        };
        assert_eq!(r617fg_4878f0(18, &mut st, &mut refresh), 32);
        assert_eq!(
            (st.selected, st.sel_secondary, st.sel_tertiary),
            (17, 3840, 32)
        );
        assert_eq!(r617fg_4878f0(99, &mut st, &mut refresh), 32);
        assert_eq!(
            (st.selected, st.sel_secondary, st.sel_tertiary),
            (0, 640, 32)
        );
        assert_eq!(r617fg_4878f0(1, &mut st, &mut refresh), 32);
        assert_eq!((st.selected, st.sel_secondary), (0, 640));

        let mut refresh5 = |st: &mut R617fg4878f0State| -> i32 {
            st.count = R617FG_4878F0_COUNT[0];
            st.keys = R617FG_4878F0_KEYS.to_vec();
            st.secondary = R617FG_4878F0_WIDTHS.to_vec();
            st.tertiary = R617FG_4878F0_BPP.to_vec();
            5
        };
        st.selected = 9;
        assert_eq!(r617fg_4878f0(3, &mut st, &mut refresh5), 32);
        assert_eq!((st.selected, st.sel_secondary), (0, 640));
    }

    #[test]
    fn r617fg_4eeba0_clamps_to_dump_budget() {
        assert_eq!(R617FG_4EEBA0_5BCFC8, [131072; 7]);
        let cases = [
            (0, 131072, 1),
            (-5, 131072, 1),
            (1, 131072, 1),
            (2, 131072, 2),
            (3, 131072, 2),
            (4, 131072, 4),
            (7, 131072, 4),
            (8, 131072, 8),
            (15, 131072, 8),
            (16, 131072, 16),
            (31, 131072, 16),
            (32, 131072, 32),
            (63, 131072, 32),
            (64, 131072, 64),
            (127, 131072, 64),
            (128, 131072, 128),
            (255, 131072, 128),
            (256, 131072, 256),
            (257, 131072, 256),
            (3840, 131072, 256),
            (131072, 131072, 256),
            (131073, 131072, 131072),
            (999999, 131072, 131072),
            (8, 3, 3),
            (256, 128, 128),
        ];
        for (a1, a2, want) in cases {
            assert_eq!(r617fg_4eeba0(a1, a2), want, "a1={a1} a2={a2}");
        }
    }

    #[test]
    fn r617fg_4406c0_rotates_vector_and_adds_position() {
        assert_eq!(R617FG_4406C0_660DF0, [0u32; 7]);
        assert_eq!(R617FG_4406C0_660E30[0], 0x0065_C2F0);
        assert_eq!(R617FG_4406C0_660EC8[0], 0x0065_FE50);
        assert_eq!(R617FG_4406C0_OBJ_65C2F0[0], 8);
        assert_eq!(R617FG_4406C0_OBJ_65C2F0[1], 0x0066_1D98);

        let mut st = R617fg4406c0State {
            v: [640.0, 480.0, -2.5],
            m: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
            pos: [0.0, 0.0, 0.0],
            out: [0.0; 3],
        };
        let ret = r617fg_4406c0(&mut st);
        assert_eq!(ret, [0.0, 0.0, 0.0]);
        assert_eq!(st.out, [640.0, 480.0, -2.5]);

        let mut st = R617fg4406c0State {
            v: [0.5, -1.25, 2.0],
            m: [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0],
            pos: [10.0, 20.0, 30.0],
            out: [0.0; 3],
        };
        let ret = r617fg_4406c0(&mut st);
        assert_eq!(ret, [10.0, 20.0, 30.0]);
        r617fg_approx3(st.out, [19.5, 30.75, 42.0], 1e-5);

        // Non-exact f32 inputs: explicit tolerance bound 1e-4.
        let v = [1.0f32 / 3.0, 1.0 / 7.0, 1.0 / 9.0];
        let m = [0.1f32, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9];
        let p = [1.0f32, 2.0, 3.0];
        let mut st = R617fg4406c0State {
            v,
            m,
            pos: p,
            out: [0.0; 3],
        };
        let ret = r617fg_4406c0(&mut st);
        let expect = [
            p[0] as f64
                + (v[0] as f64 * m[0] as f64
                    + v[1] as f64 * m[3] as f64
                    + v[2] as f64 * m[6] as f64),
            p[1] as f64
                + (v[0] as f64 * m[1] as f64
                    + v[1] as f64 * m[4] as f64
                    + v[2] as f64 * m[7] as f64),
            p[2] as f64
                + (v[0] as f64 * m[2] as f64
                    + v[1] as f64 * m[5] as f64
                    + v[2] as f64 * m[8] as f64),
        ];
        for i in 0..3 {
            assert!((st.out[i] as f64 - expect[i]).abs() <= 1e-4, "lane {i}");
        }
        assert_eq!(ret, p);
    }

    #[test]
    fn r617fg_56a9e0_bounds_pools_and_dump_objects() {
        assert_eq!(R617FG_56A9E0_OBJ_A[0], 0x5749_4E44);
        assert_eq!(R617FG_56A9E0_OBJ_A[0].to_le_bytes(), *b"DNIW");
        assert_eq!(R617FG_56A9E0_OBJ_A[1], 640);
        assert_eq!(R617FG_56A9E0_OBJ_A[2], 480);
        assert_eq!(R617FG_56A9E0_OBJ_A[10], 1280);
        assert_eq!(R617FG_56A9E0_OBJ_B[0], 0x5749_4E44);
        assert_eq!(R617FG_56A9E0_OBJ_B[1], 640);
        assert_eq!(R617FG_56A9E0_OBJ_B[2], 480);
        assert_eq!(R617FG_56A9E0_OBJ_B[10], 1280);
        assert_eq!(R617FG_56A9E0_5C3930, [16; 7]);
        assert_eq!(R617FG_56A9E0_VIDWIND[..7], *b"VIDWIND");

        let mut inits: Vec<(u32, R617fg56a9e0Args)> = Vec::new();
        let ret = r617fg_56a9e0(
            640,
            480,
            32,
            0,
            -1,
            0,
            0,
            |_, _, _| panic!("pool -1 must not allocate"),
            |obj, args| inits.push((obj, args)),
        );
        assert_eq!(ret, Some(0x005C_44A8));
        assert_eq!(inits.len(), 1);
        assert_eq!(inits[0].0, 0x005C_44A8);
        assert_eq!(
            inits[0].1,
            R617fg56a9e0Args {
                a1: 640,
                a2: 480,
                a3: 32,
                a4: 0,
                a6: 0,
                a7: 0,
            }
        );

        let mut inits = Vec::new();
        let ret = r617fg_56a9e0(
            0x960,
            0x640,
            32,
            5,
            -2,
            6,
            7,
            |_, _, _| panic!("pool -2 must not allocate"),
            |obj, args| inits.push((obj, args)),
        );
        assert_eq!(ret, Some(0x005C_44E0));
        assert_eq!(inits.len(), 1);
        assert_eq!(inits[0].0, 0x005C_44E0);
        assert_eq!(
            inits[0].1,
            R617fg56a9e0Args {
                a1: 0x960,
                a2: 0x640,
                a3: 32,
                a4: 5,
                a6: 6,
                a7: 7,
            }
        );

        for &(a1, a2, ok) in &[
            (0x961, 640, false),
            (640, 0x641, false),
            (-1, 480, false),
            (640, -1, false),
            (0, 0, true),
        ] {
            let mut init_called = false;
            let ret = r617fg_56a9e0(
                a1,
                a2,
                32,
                0,
                7,
                0,
                0,
                |name, size, pool| {
                    assert_eq!((name, size, pool), (0x005A_AA7C, 56, 7));
                    Some(0x1234)
                },
                |_, _| init_called = true,
            );
            assert_eq!(ret.is_some(), ok, "a1={a1} a2={a2}");
            assert_eq!(init_called, ok);
        }

        let ret = r617fg_56a9e0(
            640,
            480,
            32,
            0,
            7,
            0,
            0,
            |_, _, _| None,
            |_, _| panic!("init must not run without an object"),
        );
        assert_eq!(ret, None);
    }

    #[test]
    fn r617fg_4f1e40_dump_state_and_connect_paths() {
        assert_eq!(R617FG_4F1E40_STATE, [0u32; 7]);
        assert_eq!(R617FG_4F1E40_SAVED, [0u8; 10]);
        assert_eq!(R617FG_4F1E40_LOOKUP_COUNT, [0u32; 7]);
        assert_eq!(R617FG_4F1E40_ROW0_LOOKUP, [0u32; 7]);
        assert_eq!(R617FG_4F1E40_ROW0_FLAGS, [0u32; 7]);

        let mut st = R617fg4f1e40State {
            state: 0,
            saved: R617FG_4F1E40_SAVED,
            lookup_count: 0,
            lookup_keys: Vec::new(),
        };
        let mut teardown = 0u32;
        let mut fatal = 0i32;
        let mut attempt_args = None;
        let ret = r617fg_4f1e40(
            0x55,
            &mut st,
            |a| teardown = a,
            |s, a| r617fg_4f2830(s, a),
            |saved, a1, field| {
                attempt_args = Some((*saved, a1, field));
                true
            },
            |code| fatal = code,
        );
        assert_eq!(ret, 1);
        assert_eq!(st.state, 2);
        assert_eq!(teardown, 0);
        assert_eq!(fatal, 0);
        assert_eq!(attempt_args, Some((R617FG_4F1E40_SAVED, 0x55, 0x0082_3DF4)));

        // state == 2 short-circuits without any callback.
        let ret = r617fg_4f1e40(
            0x55,
            &mut st,
            |_| panic!("teardown"),
            |_, _| panic!("lookup"),
            |_, _, _| panic!("attempt"),
            |_| panic!("fatal"),
        );
        assert_eq!(ret, 1);

        // state == 1 tears down 0x823D48 before resetting to 0.
        st.state = 1;
        let mut torn = Vec::new();
        let ret = r617fg_4f1e40(
            0x55,
            &mut st,
            |a| torn.push(a),
            |s, a| r617fg_4f2830(s, a),
            |_, _, _| true,
            |_| panic!("fatal"),
        );
        assert_eq!(ret, 1);
        assert_eq!(torn, vec![0x0082_3D48]);
        assert_eq!(st.state, 2);

        // Failure path: fatal(0x2F9), state stays 0, returns 0.
        st.state = 0;
        let mut fatal = Vec::new();
        let ret = r617fg_4f1e40(
            0x55,
            &mut st,
            |_| panic!("teardown"),
            |s, a| r617fg_4f2830(s, a),
            |_, _, _| false,
            |code| fatal.push(code),
        );
        assert_eq!(ret, 0);
        assert_eq!(fatal, vec![0x2F9]);
        assert_eq!(st.state, 0);

        // A hit in 823E18 returns row 0 and field 0x823E20.
        st.lookup_count = 1;
        st.lookup_keys = vec![2];
        let mut field_seen = 0i32;
        let ret = r617fg_4f1e40(
            0x55,
            &mut st,
            |_| panic!("teardown"),
            |s, a| r617fg_4f2830(s, a),
            |_, _, field| {
                field_seen = field;
                true
            },
            |_| panic!("fatal"),
        );
        assert_eq!(ret, 1);
        assert_eq!(field_seen, 0x0082_3E20);
    }

    #[test]
    fn r617fg_4f2ca0_dump_gate_and_poll_loop() {
        assert_eq!(R617FG_4F2CA0_82651C, [0u32; 7]);
        assert_eq!(R617FG_4F2CA0_826518, [0u32; 7]);
        assert_eq!(R617FG_4F2CA0_823E00, [0u32; 7]);
        assert_eq!(R617FG_4F2CA0_ENTRY0, [0u8; 20]);

        let mut st = R617fg4f2ca0State {
            mode_82651c: R617FG_4F2CA0_82651C[0] as i32,
            mode_826518: R617FG_4F2CA0_826518[0] as i32,
            state_823e00: 0,
            entries: [[0u8; 20]; 7],
        };
        let ret = r617fg_4f2ca0(
            0x1234,
            &mut st,
            |_, _| panic!("lookup"),
            |_| panic!("row_flag"),
            |_, _, _| panic!("probe"),
            |_, _| panic!("destroy"),
        );
        assert_eq!(ret, 0x1234);

        let mut st = R617fg4f2ca0State {
            mode_82651c: 0,
            mode_826518: 3,
            state_823e00: 0,
            entries: [[0u8; 20]; 7],
        };
        for i in 0..7 {
            st.entries[i][0] = i as u8;
        }
        let mut lookups = Vec::new();
        let mut probes = Vec::new();
        let mut destroys = Vec::new();
        let ret = r617fg_4f2ca0(
            0x77,
            &mut st,
            |s, a| {
                lookups.push((s.state_823e00, a));
                0
            },
            |idx| {
                assert_eq!(idx, 0);
                0
            },
            |ctx, a1, entry| {
                probes.push((ctx, a1, entry[0]));
                entry[0] == 1 || entry[0] == 5
            },
            |entry, n| destroys.push((entry[0], n)),
        );
        assert_eq!(ret, 6);
        assert_eq!(lookups, vec![(0, 0)]);
        assert_eq!(probes.len(), 7);
        for i in 0..7 {
            assert_eq!(probes[i], (0x0082_3D48, 0x77, i as u8));
        }
        assert_eq!(destroys, vec![(1u8, 20), (5u8, 20)]);

        // Non-zero row flag: no probe, returns 11 * index.
        let ret = r617fg_4f2ca0(
            0x77,
            &mut st,
            |_, _| 2,
            |_| 1,
            |_, _, _| panic!("probe"),
            |_, _| panic!("destroy"),
        );
        assert_eq!(ret, 22);

        // mode_82651c == 2 disables the body even when mode_826518 == 3.
        st.mode_82651c = 2;
        let ret = r617fg_4f2ca0(
            0x77,
            &mut st,
            |_, _| panic!("lookup"),
            |_| panic!("row_flag"),
            |_, _, _| panic!("probe"),
            |_, _| panic!("destroy"),
        );
        assert_eq!(ret, 0x77);
    }

    #[test]
    fn r617fg_463d00_dump_table_shift_and_finalize() {
        assert_eq!(R617FG_463D00_68210C, [0i32; 30]);
        assert_eq!(R617FG_463D00_87F334, [0u32; 7]);
        assert_eq!(R617FG_463D00_5CF0B0, [2, 2, 2, 2, 2, 0xFFFF_FFFF, 2]);
        assert_eq!(R617FG_463D00_9EF370, [1u8; 7]);

        let mut rows = [[0i32; 3]; 10];
        assert_eq!(
            r617fg_463d00(1, &mut rows, |_, _| panic!("must not finalize")),
            1
        );
        assert_eq!(rows, [[0i32; 3]; 10]);
        assert_eq!(
            r617fg_463d00(0, &mut rows, |_, _| panic!("must not finalize")),
            0
        );

        let mut rows = [[0i32; 3]; 10];
        for i in 0..10 {
            rows[i] = [
                (10 * i + 10) as i32,
                (10 * i + 11) as i32,
                (10 * i + 12) as i32,
            ];
        }
        let mut fin = None;
        let ret = r617fg_463d00(0x33, &mut rows, |a, b| {
            fin = Some((a, b));
            0x99
        });
        assert_eq!(ret, 0x99);
        assert_eq!(fin, Some((11, 12)));
        assert_eq!(rows[0], [20, 21, 22]);
        assert_eq!(rows[8], [100, 101, 102]);
        assert_eq!(rows[9], [0, 0, 0]);
    }

    #[test]
    fn r617fg_4754e0_writes_dump_header_fields() {
        assert_eq!(R617FG_4754E0_MODE, b"wb\0");
        assert_eq!(R617FG_4754E0_OFFSET_328, 0x328);
        assert_eq!(R617FG_4754E0_OFFSET_370, 0x370);
        assert_eq!(R617FG_4754E0_OFFSET_324, 0x324);
        assert_eq!(R617FG_4754E0_VERSION, 2);

        let rec = R617fg4754e0Record {
            at_324: 32,
            at_328: 3840,
            at_370: 0x1122_3344_5566_7788,
        };
        let mut opened = Vec::new();
        let mut writes = Vec::new();
        let mut closed = Vec::new();
        let ret = r617fg_4754e0(
            "test.sav",
            &rec,
            |name, mode| {
                opened.push((name.to_string(), mode.to_string()));
                Some(0x55)
            },
            |h, data| writes.push((h, data.to_vec())),
            |h| closed.push(h),
        );
        assert_eq!(ret, 0);
        assert_eq!(opened, vec![("test.sav".to_string(), "wb".to_string())]);
        assert_eq!(writes.len(), 4);
        assert_eq!(writes[0], (0x55, 2u32.to_le_bytes().to_vec()));
        assert_eq!(writes[1], (0x55, 3840u32.to_le_bytes().to_vec()));
        assert_eq!(
            writes[2],
            (0x55, 0x1122_3344_5566_7788u64.to_le_bytes().to_vec())
        );
        assert_eq!(writes[3], (0x55, 32u32.to_le_bytes().to_vec()));
        assert_eq!(closed, vec![0x55]);

        let ret = r617fg_4754e0(
            "test.sav",
            &rec,
            |_, _| None,
            |_, _| panic!("write"),
            |_| panic!("close"),
        );
        assert_eq!(ret, 1);
    }

    #[test]
    fn r617fg_49f400_truncates_dump_suffixes_and_scale() {
        assert_eq!(R617FG_49F400_CHECK_SUFFIX, b"....");
        assert_eq!(R617FG_49F400_APPEND_SUFFIX, b"...");
        assert_eq!(R617FG_49F400_72B5BC, [0, 0, 0, 0, 0, 1, 0]);
        assert_eq!(R617FG_49F400_729284, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R617FG_49F400_853A98[0], 3840);
        assert_eq!(R617FG_49F400_853A98[5], 640);
        assert_eq!(f32::from_bits(R617FG_49F400_59799D_BITS), 640.0);
        assert_eq!(R617FG_49F400_5C3998, [0u32; 7]);
        assert_eq!(r617fg_49f4b0(18), 0);
        assert_eq!(r617fg_49f4b0(36), 0);
        assert_eq!(r617fg_49f4b0(17), 17);

        let measure = |s: &[u8]| s.len() as i32;
        let mut buf = b"....".to_vec();
        let mut scale = 0u32;
        assert_eq!(r617fg_49f400(&mut buf, 4, &mut scale, measure), 0);
        assert_eq!(buf, b"...");
        assert_eq!(scale, 4);

        let mut buf = b"ABCDEFGHIJ".to_vec();
        let mut scale = 0u32;
        assert_eq!(r617fg_49f400(&mut buf, 10, &mut scale, measure), 0);
        assert_eq!(buf, b"ABCDEF...");
        assert_eq!(scale, 10);

        let mut buf = b"ABC".to_vec();
        let mut scale = 0u32;
        assert_eq!(r617fg_49f400(&mut buf, 10, &mut scale, measure), 3);
        assert_eq!(buf, b"ABC");
        assert_eq!(scale, 3);

        let mut buf = vec![b'x'; 18];
        let mut scale = 0u32;
        let _ = r617fg_49f400(&mut buf, 40, &mut scale, measure);
        assert_eq!(scale, 0);
        let mut buf = vec![b'x'; 36];
        let mut scale = 0u32;
        let _ = r617fg_49f400(&mut buf, 60, &mut scale, measure);
        assert_eq!(scale, 0);
    }

    #[test]
    fn r617fg_515a70_resolves_dump_ids_and_dispatches() {
        assert_eq!(R617FG_515A70_RESOURCE_IDS, [0x1C, 0x82, 0x32E, 0x2FD]);
        assert_eq!(R617FG_515A70_GLOBALS, [0u32; 4]);
        assert_eq!(
            R617FG_515A70_CALLBACK_HEAD,
            [0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC]
        );

        for &(a2, want_mode) in &[(0i32, 1i32), (1, 2), (7, 2)] {
            let mut ids = R617FG_515A70_GLOBALS;
            let mut seen = Vec::new();
            let mut dispatched = None;
            let ret = r617fg_515a70(
                0x99,
                a2,
                &mut ids,
                |id| {
                    seen.push(id);
                    match id {
                        0x1c => 0x1111,
                        0x82 => 0x2222,
                        0x32e => 0x3333,
                        0x2fd => 0x4444,
                        _ => panic!("unexpected id {id}"),
                    }
                },
                |mode, ids, a1| {
                    dispatched = Some((mode, ids.to_vec(), a1));
                    0xABCD
                },
            );
            assert_eq!(ret, 0xABCD);
            assert_eq!(seen, vec![0x1c, 0x82, 0x32e, 0x2fd]);
            assert_eq!(ids, [0x1111, 0x2222, 0x3333, 0x4444]);
            assert_eq!(dispatched, Some((want_mode, ids.to_vec(), 0x99)));
        }
    }
}
