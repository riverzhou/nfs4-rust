//! Round 622 Batch GT -- dump-numeric alignment of 14 T1 functions (137-140 B).
//!
//! Every code byte, direct `call rel32` target and immediate below comes from the
//! seven sparse read-only dumps (`pairfinal`, `gstatecheck`, `gstatecheck2`,
//! `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! The dump globals/tables/strings quoted in the tests were read through the same kit.

#![allow(dead_code)]

pub const R622GT_DUMPS: [&str; 7] = crate::common::DUMPS;

pub const R622GT_NAMES: [&str; 14] = [
    "sub_472F40",
    "sub_48E570",
    "sub_4C2FF0",
    "sub_512110",
    "sub_49E8F0",
    "sub_519740",
    "sub_55EF20",
    "sub_488960",
    "sub_406F40",
    "sub_41F0E0",
    "sub_4B2C50",
    "sub_52D9A0",
    "sub_53D9C0",
    "sub_549CD8",
];
pub const R622GT_EAS: [u32; 14] = [
    0x00472F40, 0x0048E570, 0x004C2FF0, 0x00512110, 0x0049E8F0, 0x00519740, 0x0055EF20, 0x00488960,
    0x00406F40, 0x0041F0E0, 0x004B2C50, 0x0052D9A0, 0x0053D9C0, 0x00549CD8,
];
pub const R622GT_SIZES: [u16; 14] = [
    137, 137, 137, 137, 138, 138, 138, 139, 140, 140, 140, 140, 140, 140,
];

pub const R622GT_CODE_SHA256: [&str; 14] = [
    "adec169928d83c1763f35bd6cc6ab64befb9d126f769360ede07b2954a32e766",
    "6e52fb2c91251f45e3dc210d09fff5424613ab4ace3425695f5e08ff6c326f89",
    "2a3ce131d88b3f903f3464c82907f0d4155d70c6d8569023292fa9465d3392cf",
    "a5c85d7d5d1a44834226dfb7b1d021ccc02f331a82211afe0129fb090879a78f",
    "652b463f6b5794fa29a24a68b66a8472eaec3efff60574f0ceba9d8676bc7e3e",
    "ea0b07d16788db9fbe178cbeb6f5bfd0499fdaddaa9544ed6fd9aef2d04461f3",
    "9ff6f2d13111cd5304dc27169d87b520625d514b4db0f852dfd3804b0140a71b",
    "56fe9dcc4360c7c84affb4d51d5c05450c9ea08a3ef410e09e2465bd20ffc769",
    "a6fe439e23bb0ddce3e9a75c87621540131d4cf918b251522d1603fc29eb4f77",
    "7138eff96c6e862d2ca23bd18caa4be0909e416a9bc8094b69121a9ea86c8111",
    "594f45861e3baef092a6c6cb9327c4b373f9293f9dd7adc3afdf51e928b8f850",
    "089dff1420a8bd612193ec49455b74e3856f2d94a2532c6a8a95f6ec07e5604c",
    "2cbd467ae14e874a32fe514f9683afb9d72b87becff49748751f109f3b5600ee",
    "b932359782c1cc9f8671432b4739205e2d25f21db7f2f3357abd2c2c70314baf",
];
pub const R622GT_CODE_FNV64: [u64; 14] = [
    0x47D4EF3AE69C96D9,
    0x46A2F5729AF4A0C7,
    0x5FC9D28CF99D1F0C,
    0x7F835BFC3D52BB6F,
    0x4852F94B53D564BC,
    0xCC531B34E8686413,
    0xE450FCCD3AA4F7DA,
    0xC37EF8D7DC17592D,
    0x6A7BF17B8449A9DE,
    0xF1506A7420B86FBC,
    0x199C5D0EDCAC9A64,
    0xF7D0D56E65616B12,
    0x6DCFF6126D67FC76,
    0x0ED54F7206AC747A,
];

pub const R622GT_CODE: [&[u8]; 14] = [
    &[
        0x53, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x8B, 0x45,
        0xF0, 0xE8, 0xCB, 0xF9, 0xFF, 0xFF, 0x89, 0x45, 0xF8, 0x31, 0xD2, 0x89, 0x55, 0xFC, 0x8B,
        0x45, 0xF4, 0x83, 0xF8, 0x12, 0x77, 0x15, 0xFF, 0x24, 0x85, 0xF0, 0x2E, 0x47, 0x00, 0xC7,
        0x45, 0xFC, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x05, 0x31, 0xDB, 0x89, 0x5D, 0xFC, 0x8B, 0x45,
        0xF8, 0x8B, 0x00, 0x83, 0xF8, 0x15, 0x72, 0x2A, 0x76, 0x14, 0x83, 0xF8, 0x20, 0x72, 0x1C,
        0x76, 0x0D, 0x83, 0xF8, 0x24, 0xEB, 0x2D, 0x8B, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5B, 0xC3,
        0x83, 0x7D, 0xFC, 0x00, 0x74, 0x1F, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5B, 0xC3, 0x83, 0xF8,
        0x16, 0x74, 0xE6, 0xEB, 0x11, 0x83, 0xF8, 0x0C, 0x72, 0x07, 0x76, 0xDD, 0x83, 0xF8, 0x14,
        0xEB, 0x03, 0x83, 0xF8, 0x0B, 0x74, 0xDB, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D,
        0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x31,
        0xD2, 0x89, 0x55, 0xFC, 0x8B, 0x7D, 0xF8, 0x29, 0xC9, 0x49, 0x31, 0xC0, 0xF2, 0xAE, 0xF7,
        0xD1, 0x49, 0xA1, 0xB8, 0x66, 0x72, 0x00, 0x01, 0xC8, 0x40, 0x3D, 0x00, 0x00, 0x01, 0x00,
        0x73, 0x4E, 0xB8, 0xB8, 0x66, 0x71, 0x00, 0x8B, 0x0D, 0xB8, 0x66, 0x72, 0x00, 0x01, 0xC8,
        0x89, 0x45, 0xFC, 0x8B, 0x75, 0xF8, 0x8B, 0x7D, 0xFC, 0x57, 0x8A, 0x06, 0x88, 0x07, 0x3C,
        0x00, 0x74, 0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02, 0x88, 0x47, 0x01, 0x83, 0xC7, 0x02,
        0x3C, 0x00, 0x75, 0xE8, 0x5F, 0x8B, 0x7D, 0xF8, 0x29, 0xC9, 0x49, 0x31, 0xC0, 0xF2, 0xAE,
        0xF7, 0xD1, 0x49, 0x8B, 0x1D, 0xB8, 0x66, 0x72, 0x00, 0x8D, 0x41, 0x01, 0x01, 0xC3, 0x89,
        0x1D, 0xB8, 0x66, 0x72, 0x00, 0x8B, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59,
        0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x31, 0xD2, 0x89,
        0x55, 0xF8, 0x8B, 0x0D, 0x04, 0x4D, 0x7C, 0x00, 0x83, 0xF9, 0x05, 0x7D, 0x5D, 0x8B, 0x1C,
        0x8D, 0xA8, 0xA9, 0x68, 0x00, 0x8B, 0x55, 0xF4, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xE8, 0xA0,
        0xFC, 0xFF, 0xFF, 0x89, 0x45, 0xFC, 0x8B, 0x0D, 0x04, 0x4D, 0x7C, 0x00, 0x8B, 0x45, 0xFC,
        0x8B, 0x55, 0xFC, 0xC1, 0xFA, 0x1F, 0x8B, 0x1C, 0x8D, 0xA8, 0xA9, 0x68, 0x00, 0xF7, 0xFB,
        0x89, 0xD0, 0x89, 0xCA, 0xE8, 0x4C, 0x17, 0xFB, 0xFF, 0x89, 0x45, 0xF8, 0x8B, 0x0D, 0x04,
        0x4D, 0x7C, 0x00, 0x8B, 0x45, 0xFC, 0x8B, 0x55, 0xFC, 0xC1, 0xFA, 0x1F, 0xF7, 0x3C, 0x8D,
        0xA8, 0xA9, 0x68, 0x00, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xE8, 0xE9, 0xFC, 0xFF, 0xFF, 0xEB,
        0x06, 0x8D, 0x41, 0xFB, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0xEC, 0x5D, 0x5A, 0x59,
        0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x31, 0xD2, 0x89, 0x55, 0xF0, 0xA1,
        0xC8, 0x90, 0x82, 0x00, 0x89, 0x45, 0xFC, 0x8D, 0x5D, 0xF8, 0x8D, 0x55, 0xF4, 0x8D, 0x45,
        0xEC, 0x31, 0xC9, 0xE8, 0xFA, 0xB5, 0xF5, 0xFF, 0x8B, 0x5D, 0xF8, 0x8B, 0x55, 0xF4, 0x8D,
        0x45, 0xFC, 0xE8, 0xEC, 0x93, 0xFC, 0xFF, 0x85, 0xC0, 0x74, 0x3F, 0x83, 0x7D, 0xEC, 0x00,
        0x75, 0x39, 0x83, 0x7D, 0xEC, 0x00, 0x75, 0x1A, 0x83, 0x3D, 0x70, 0x90, 0x82, 0x00, 0x00,
        0x74, 0x11, 0xA1, 0xC8, 0x90, 0x82, 0x00, 0x3B, 0x45, 0xFC, 0x75, 0x07, 0xB8, 0x01, 0x00,
        0x00, 0x00, 0xEB, 0x02, 0x31, 0xC0, 0x89, 0x45, 0xF0, 0x8B, 0x45, 0xFC, 0xE8, 0x25, 0x00,
        0x00, 0x00, 0x85, 0xC0, 0x74, 0x08, 0x8B, 0x45, 0xFC, 0xA3, 0xC8, 0x90, 0x82, 0x00, 0x8B,
        0x45, 0xEC, 0xA3, 0x70, 0x90, 0x82, 0x00, 0x8B, 0x45, 0xF0, 0x89, 0xEC, 0x5D, 0x5A, 0x59,
        0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x31, 0xD2, 0x89, 0x55, 0xFC,
        0x8B, 0x45, 0xF8, 0x3D, 0x00, 0x48, 0x00, 0x00, 0x0F, 0x82, 0x59, 0x00, 0x00, 0x00, 0x76,
        0x24, 0x3D, 0x00, 0x4D, 0x00, 0x00, 0x72, 0x41, 0x76, 0x36, 0x3D, 0x00, 0x50, 0x00, 0x00,
        0x74, 0x1D, 0xEB, 0x51, 0xC7, 0x45, 0xFC, 0x1C, 0x00, 0x00, 0x00, 0xEB, 0x48, 0xC7, 0x45,
        0xFC, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x3F, 0xC7, 0x45, 0xFC, 0x48, 0x00, 0x00, 0x00, 0xEB,
        0x36, 0xC7, 0x45, 0xFC, 0x50, 0x00, 0x00, 0x00, 0xEB, 0x2D, 0xC7, 0x45, 0xFC, 0x4B, 0x00,
        0x00, 0x00, 0xEB, 0x24, 0xC7, 0x45, 0xFC, 0x4D, 0x00, 0x00, 0x00, 0xEB, 0x1B, 0x3D, 0x00,
        0x4B, 0x00, 0x00, 0x74, 0xE7, 0x8B, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0x83, 0xF8,
        0x0D, 0x72, 0x07, 0x76, 0xB4, 0x83, 0xF8, 0x1B, 0x74, 0xB8, 0x8B, 0x45, 0xFC, 0x89, 0xEC,
        0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xEC, 0x89, 0x55, 0xF0, 0x89, 0x5D, 0xF4,
        0x89, 0x4D, 0xF8, 0xFF, 0x15, 0x1C, 0x80, 0x9E, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xF0,
        0xC7, 0x00, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF4, 0xC7, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x8B, 0x45, 0xEC, 0x8B, 0x55, 0xFC, 0x3B, 0x42, 0x3C, 0x7F, 0x3A, 0x8B, 0x55, 0xEC, 0x8D,
        0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0x8B, 0x55, 0xFC, 0x8B, 0x52, 0x40, 0x8B,
        0x14, 0xC2, 0x8B, 0x45, 0xF8, 0x89, 0x10, 0x8B, 0x55, 0xEC, 0x8D, 0x04, 0x95, 0x00, 0x00,
        0x00, 0x00, 0x01, 0xC2, 0xC1, 0xE2, 0x03, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x40, 0x8B, 0x54,
        0x02, 0x04, 0x8B, 0x45, 0x08, 0x89, 0x10, 0xEB, 0x12, 0x8B, 0x45, 0xF8, 0xC7, 0x00, 0x80,
        0x02, 0x00, 0x00, 0x8B, 0x45, 0x08, 0xC7, 0x00, 0xE0, 0x01, 0x00, 0x00, 0x89, 0xEC, 0x5D,
        0xC2, 0x04, 0x00,
    ],
    &[
        0x53, 0x51, 0x52, 0xBA, 0x18, 0x00, 0x00, 0x00, 0xB8, 0x88, 0xA9, 0x5A, 0x00, 0x8B, 0x1D,
        0x98, 0x39, 0x5C, 0x00, 0xE8, 0x58, 0x6A, 0xFE, 0xFF, 0x89, 0xC3, 0xC7, 0x00, 0x18, 0x00,
        0x00, 0x00, 0x68, 0x54, 0xA9, 0x5A, 0x00, 0x53, 0x6A, 0x04, 0x8B, 0x15, 0x74, 0xEB, 0x9E,
        0x00, 0x52, 0x6A, 0x00, 0x6A, 0x00, 0xE8, 0xD6, 0xC4, 0x02, 0x00, 0x85, 0xC0, 0x75, 0x26,
        0x8B, 0x4B, 0x04, 0x3B, 0x0B, 0x76, 0x2F, 0x89, 0xD8, 0xE8, 0xC6, 0x6B, 0xFE, 0xFF, 0x89,
        0xCA, 0xB8, 0x88, 0xA9, 0x5A, 0x00, 0x8B, 0x1D, 0x98, 0x39, 0x5C, 0x00, 0xE8, 0x14, 0x6A,
        0xFE, 0xFF, 0x89, 0xC3, 0x89, 0x08, 0xEB, 0xBE, 0x89, 0xD8, 0xE8, 0xA7, 0x6B, 0xFE, 0xFF,
        0xB8, 0xFF, 0xFF, 0xFF, 0xFF, 0x5A, 0x59, 0x5B, 0xC3, 0x8B, 0x43, 0x14, 0x8B, 0x04, 0x03,
        0xA3, 0x7C, 0xEB, 0x9E, 0x00, 0x89, 0xD8, 0xE8, 0x8C, 0x6B, 0xFE, 0xFF, 0x31, 0xC0, 0x5A,
        0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0xBB,
        0x10, 0x00, 0x00, 0x00, 0xBA, 0x0C, 0x00, 0x00, 0x00, 0xB8, 0x46, 0x66, 0x59, 0x00, 0xE8,
        0x0E, 0xD0, 0x0B, 0x00, 0x8B, 0x55, 0xF8, 0x89, 0x02, 0x8B, 0x45, 0xF8, 0x83, 0x38, 0x00,
        0x74, 0x42, 0x8B, 0x45, 0xF8, 0xBB, 0x0C, 0x00, 0x00, 0x00, 0x8B, 0x00, 0x31, 0xD2, 0x31,
        0xC9, 0xE8, 0x6E, 0xE2, 0x0B, 0x00, 0x89, 0x4D, 0xFC, 0xEB, 0x06, 0x8B, 0x45, 0xFC, 0xFF,
        0x45, 0xFC, 0x8B, 0x45, 0xF4, 0xE8, 0xBB, 0xF2, 0xFF, 0xFF, 0x3B, 0x45, 0xFC, 0x7E, 0x10,
        0x8B, 0x45, 0xF8, 0x8B, 0x00, 0xE8, 0x1C, 0xFF, 0xFF, 0xFF, 0x85, 0xC0, 0x75, 0xDF, 0xEB,
        0x07, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x14, 0x8B, 0x45, 0xF8, 0x83, 0x38, 0x00, 0x74,
        0x0A, 0x8B, 0x45, 0xF8, 0x8B, 0x00, 0xE8, 0x4D, 0xF3, 0xFF, 0xFF, 0x31, 0xC0, 0x89, 0xEC,
        0x5D, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x90,
        0x9C, 0x02, 0x00, 0x00, 0x85, 0xD2, 0x74, 0x67, 0x8B, 0x45, 0xFC, 0xF6, 0x80, 0xF0, 0x01,
        0x00, 0x00, 0x04, 0x74, 0x1D, 0x8B, 0x45, 0xFC, 0x8B, 0x80, 0x9C, 0x02, 0x00, 0x00, 0xD9,
        0x80, 0x24, 0x08, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xD9, 0x98, 0xA0, 0x02, 0x00, 0x00, 0x89,
        0xEC, 0x5D, 0x5A, 0xC3, 0x83, 0x3D, 0x40, 0xBC, 0x5C, 0x00, 0x05, 0x7F, 0x23, 0x8B, 0x45,
        0xFC, 0x8B, 0x80, 0x9C, 0x02, 0x00, 0x00, 0xD9, 0x80, 0x24, 0x08, 0x00, 0x00, 0xDC, 0x05,
        0xBF, 0x11, 0x59, 0x00, 0x8B, 0x45, 0xFC, 0xD9, 0x98, 0xA0, 0x02, 0x00, 0x00, 0x89, 0xEC,
        0x5D, 0x5A, 0xC3, 0x8B, 0x45, 0xFC, 0xC7, 0x80, 0xA0, 0x02, 0x00, 0x00, 0x00, 0x00, 0x80,
        0x3F, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0x8B, 0x45, 0xFC, 0x89, 0x90, 0xA0, 0x02, 0x00, 0x00,
        0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x28, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xE0, 0x89,
        0x5D, 0xE4, 0x89, 0x4D, 0xE8, 0x8B, 0x45, 0xF4, 0x83, 0xC0, 0x08, 0x89, 0x45, 0xEC, 0x8B,
        0x45, 0xF4, 0x66, 0x8B, 0x40, 0x04, 0x25, 0xFF, 0xFF, 0x00, 0x00, 0x48, 0x89, 0x45, 0xF0,
        0x8B, 0x55, 0xF0, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1, 0xE0, 0x02,
        0x03, 0x45, 0xEC, 0x8D, 0x7D, 0xD8, 0x8D, 0x70, 0x0C, 0xA5, 0xA5, 0x8B, 0x55, 0xF0, 0x8D,
        0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1, 0xE0, 0x02, 0x8B, 0x75, 0xEC, 0x01,
        0xC6, 0x8B, 0x7D, 0xE8, 0xA5, 0xA5, 0xA5, 0x8B, 0x55, 0x10, 0x8D, 0x45, 0xD8, 0xE8, 0xD4,
        0x75, 0x0E, 0x00, 0x8B, 0x45, 0xE4, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8,
        0x8B, 0x45, 0xE0, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D,
        0x5F, 0x5E, 0xC2, 0x04, 0x00,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x89, 0x5D, 0xF8,
        0x8B, 0x45, 0xF0, 0xF6, 0x40, 0x0B, 0x80, 0x75, 0x70, 0x8B, 0x45, 0xF0, 0x66, 0xFF, 0x40,
        0x5C, 0x8B, 0x45, 0xF0, 0x8B, 0x50, 0x66, 0xC1, 0xFA, 0x10, 0x8B, 0x45, 0xF0, 0x8B, 0x40,
        0x5A, 0x4A, 0xC1, 0xF8, 0x10, 0x39, 0xD0, 0x7E, 0x0F, 0x8B, 0x45, 0xF0, 0x66, 0x8B, 0x40,
        0x68, 0x48, 0x8B, 0x55, 0xF0, 0x66, 0x89, 0x42, 0x5C, 0x8B, 0x45, 0xF0, 0x8B, 0x50, 0x5C,
        0xC1, 0xFA, 0x10, 0x8B, 0x45, 0xF0, 0x8B, 0x40, 0x58, 0xC1, 0xF8, 0x10, 0x01, 0xC2, 0x8B,
        0x45, 0xF0, 0x8B, 0x40, 0x5A, 0x4A, 0xC1, 0xF8, 0x10, 0x39, 0xD0, 0x7E, 0x07, 0x8B, 0x45,
        0xF0, 0x66, 0xFF, 0x40, 0x5E, 0x83, 0x7D, 0xF8, 0x00, 0x75, 0x08, 0x8B, 0x45, 0xF0, 0xE8,
        0xF4, 0xFE, 0xFF, 0xFF, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45,
        0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x20, 0x89, 0x45, 0xE0, 0x89, 0x55, 0xE4, 0x8B, 0x45,
        0xE0, 0x8D, 0x5D, 0xEC, 0x8D, 0x55, 0xE8, 0xE8, 0x45, 0xED, 0xFF, 0xFF, 0x85, 0xC0, 0x74,
        0x12, 0x68, 0xCD, 0xF3, 0x59, 0x00, 0xE8, 0x17, 0x37, 0xED, 0xFF, 0x83, 0xC4, 0x04, 0x89,
        0xEC, 0x5D, 0x5B, 0xC3, 0x8B, 0x45, 0xE8, 0x8B, 0x40, 0x34, 0x89, 0x45, 0xF0, 0x8B, 0x45,
        0xE4, 0x8B, 0x55, 0xE8, 0x89, 0x42, 0x34, 0x8B, 0x45, 0xE8, 0x8B, 0x40, 0x3C, 0x89, 0x45,
        0xF4, 0x8B, 0x45, 0xF4, 0x3B, 0x45, 0xF0, 0x7D, 0x07, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xEB,
        0x02, 0x31, 0xC0, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF4, 0x3B, 0x45, 0xE4, 0x7D, 0x07, 0xB8,
        0x01, 0x00, 0x00, 0x00, 0xEB, 0x02, 0x31, 0xC0, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xF8, 0x3B,
        0x45, 0xFC, 0x74, 0x0B, 0x8B, 0x55, 0xFC, 0x8B, 0x45, 0xE0, 0xE8, 0x09, 0x00, 0x00, 0x00,
        0x89, 0xEC, 0x5D, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x1C, 0x89, 0x45, 0xE4, 0x89, 0x55, 0xE8,
        0x89, 0x5D, 0xEC, 0x31, 0xD2, 0x89, 0x55, 0xF0, 0x89, 0x55, 0xF4, 0xC7, 0x45, 0xF8, 0x68,
        0x00, 0x8B, 0x00, 0x83, 0x7D, 0xE4, 0x01, 0x75, 0x07, 0xC7, 0x45, 0xF8, 0x70, 0x07, 0x8B,
        0x00, 0x83, 0x7D, 0xEC, 0x24, 0x72, 0x51, 0x8B, 0x45, 0xF4, 0x3B, 0x45, 0xEC, 0x7D, 0x49,
        0x83, 0x7D, 0xF0, 0x32, 0x7D, 0x43, 0x8B, 0x45, 0xE8, 0x8B, 0x5D, 0xF4, 0x01, 0xD8, 0x89,
        0x45, 0xFC, 0x8B, 0x75, 0xFC, 0x8B, 0x55, 0xF0, 0x8D, 0x04, 0xD5, 0x00, 0x00, 0x00, 0x00,
        0x01, 0xD0, 0xC1, 0xE0, 0x02, 0x8B, 0x7D, 0xF8, 0xB9, 0x24, 0x00, 0x00, 0x00, 0x01, 0xC7,
        0x57, 0x89, 0xC8, 0xC1, 0xE9, 0x02, 0xF2, 0xA5, 0x8A, 0xC8, 0x80, 0xE1, 0x03, 0xF2, 0xA4,
        0x5F, 0x8B, 0x45, 0xF0, 0xFF, 0x45, 0xF0, 0x83, 0x45, 0xF4, 0x24, 0xEB, 0xAF, 0x89, 0xEC,
        0x5D, 0x5F, 0x5E, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x83, 0xEC, 0x08, 0x89, 0x04, 0x24, 0x25, 0xFF, 0x00,
        0x00, 0x00, 0x31, 0xD2, 0x31, 0xED, 0x31, 0xDB, 0x89, 0x54, 0x24, 0x04, 0x8B, 0x04, 0x85,
        0xC4, 0x6F, 0x9E, 0x00, 0x0F, 0xBE, 0x70, 0x16, 0x39, 0xF2, 0x7D, 0x3A, 0x8B, 0x30, 0x01,
        0xEE, 0x8B, 0x7E, 0x04, 0x3B, 0x3C, 0x24, 0x75, 0x06, 0x83, 0xC5, 0x2C, 0x42, 0xEB, 0xE6,
        0x0F, 0xBE, 0x78, 0x17, 0x39, 0xD7, 0x75, 0x07, 0x8A, 0x4C, 0x24, 0x04, 0x88, 0x48, 0x17,
        0x8B, 0x38, 0xB9, 0x0B, 0x00, 0x00, 0x00, 0x01, 0xDF, 0xF3, 0xA5, 0x8B, 0x74, 0x24, 0x04,
        0x46, 0x83, 0xC3, 0x2C, 0x89, 0x74, 0x24, 0x04, 0xEB, 0xD2, 0x8A, 0x50, 0x16, 0xFE, 0x48,
        0x16, 0x8A, 0x50, 0x17, 0x3A, 0x50, 0x16, 0x7F, 0x0A, 0x83, 0xC4, 0x08, 0x5D, 0x5F, 0x5E,
        0x5A, 0x59, 0x5B, 0xC3, 0x8A, 0x50, 0x17, 0xFE, 0x48, 0x17, 0x83, 0xC4, 0x08, 0x5D, 0x5F,
        0x5E, 0x5A, 0x59, 0x5B, 0xC3,
    ],
];

pub const R622GT_DIRECT_CALLS: [&[(u16, u32)]; 14] = [
    &[(0x10, 0x00472920)],
    &[],
    &[(0x2B, 0x004C2CC0), (0x4F, 0x00474790), (0x72, 0x004C2D50)],
    &[(0x21, 0x0046D730), (0x2F, 0x004DB530), (0x66, 0x005121A0)],
    &[],
    &[],
    &[
        (0x13, 0x00545990),
        (0x33, 0x0058B42E),
        (0x45, 0x00545B30),
        (0x57, 0x00545990),
        (0x64, 0x00545B30),
        (0x7F, 0x00545B30),
    ],
    &[
        (0x1D, 0x00545990),
        (0x3D, 0x00546C10),
        (0x50, 0x00487C70),
        (0x5F, 0x004888E0),
        (0x7E, 0x00487D30),
    ],
    &[],
    &[(0x67, 0x00506720)],
    &[(0x77, 0x004B2BC0)],
    &[(0x16, 0x0052C700), (0x24, 0x004010E0), (0x82, 0x0052DA30)],
    &[],
    &[],
];

// ---- sub_472F40: mode switch -> v7, then status (*sub_472920(a1)) filter ----
pub const R622GT_472F40_JUMP_TABLE_VA: u32 = 0x0047_2EF0;
pub const R622GT_472F40_JUMP_TABLE: [u32; 19] = [
    0x00472F6C, 0x00472F6C, 0x00472F75, 0x00472F75, 0x00472F6C, 0x00472F6C, 0x00472F75, 0x00472FA0,
    0x00472FA0, 0x00472FA0, 0x00472F75, 0x00472F75, 0x00472F75, 0x00472F75, 0x00472F75, 0x00472F75,
    0x00472F75, 0x00472F75, 0x00472F75,
];
pub const R622GT_472F40_CALLER_CTX_VA: u32 = 0x007C_4CE4;
pub const R622GT_472F40_CALLER_CTX: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R622GT_472F40_RACER_COUNT_VA: u32 = 0x0068_A090;
pub const R622GT_472F40_RACER_COUNT: u32 = 23;
pub const R622GT_472F40_LOADED_BASE_VA: u32 = 0x005B_31D4;
pub const R622GT_472F40_LOADED_BASE: u32 = 1;
pub const R622GT_472F40_RACER_TABLE_VA: u32 = 0x0068_A094;
pub const R622GT_472F40_STATUS_OFF: u32 = 796;
pub const R622GT_472F40_STATUSES: [u32; 22] = [
    0x00000006, 0x00000003, 0x00000029, 0x0000002A, 0x00000005, 0x00000013, 0x0000001F, 0x00000001,
    0x00000023, 0x00000027, 0x00000010, 0x00000002, 0x00000012, 0x00000004, 0x0000000D, 0x0000000E,
    0x00000016, 0x00000014, 0x00000020, 0x00000024, 0x00000031, 0x0000000C,
];

// ---- sub_48E570: intern string into 0x7166B8, counter dword_7266B8, cap 0x10000 ----
pub const R622GT_48E570_BASE_VA: u32 = 0x0071_66B8;
pub const R622GT_48E570_COUNTER_VA: u32 = 0x0072_66B8;
pub const R622GT_48E570_LIMIT: u32 = 0x0001_0000;
pub const R622GT_48E570_COUNTERS: [u32; 7] = [
    0x00000B40, 0x00000B40, 0x00000B40, 0x00000B40, 0x00000B40, 0x0000522C, 0x00000B40,
];
pub const R622GT_48E570_HEAD: [u8; 32] = [
    0x70, 0x73, 0x74, 0x69, 0x74, 0x6C, 0x65, 0x00, 0x6B, 0x45, 0x6E, 0x75, 0x6D, 0x38, 0x32, 0x32,
    0x00, 0x50, 0x53, 0x45, 0x5F, 0x43, 0x4F, 0x4E, 0x54, 0x49, 0x4E, 0x55, 0x45, 0x20, 0x65, 0x73,
];
pub const R622GT_48E570_AT_2880: [u8; 24] = [
    0x74, 0x72, 0x6F, 0x6C, 0x31, 0x00, 0x74, 0x61, 0x62, 0x00, 0x6B, 0x45, 0x6E, 0x75, 0x6D, 0x31,
    0x31, 0x36, 0x39, 0x00, 0x63, 0x61, 0x6D, 0x65,
];
pub const R622GT_48E570_AT_21036: [u8; 8] = [0; 8];

// ---- sub_4C2FF0: round-robin pick + table lookup, index>=5 returns index-5 ----
pub const R622GT_4C2FF0_INDEX_VA: u32 = 0x007C_4D04;
pub const R622GT_4C2FF0_INDEX: [u32; 7] = [
    0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002,
];
pub const R622GT_4C2FF0_DIVISORS_VA: u32 = 0x0068_A9A8;
pub const R622GT_4C2FF0_DIVISORS: [u32; 8] = [
    0x0000000D, 0x00000002, 0x00000005, 0x00000004, 0x00000002, 0x00000000, 0x00000000, 0x00000000,
];
pub const R622GT_4C2FF0_LOOKUP_VA: u32 = 0x0068_A5C0;
pub const R622GT_4C2FF0_LOOKUP_PTRS: [u32; 5] =
    [0x052EF880, 0x052F3458, 0x052F2A60, 0x052F5120, 0x052F7980];
pub const R622GT_4C2FF0_LOOKUP_STATUSES: [u32; 5] =
    [0x00000006, 0x0000001F, 0x00000001, 0x00000010, 0x0000000E];
pub const R622GT_4C2FF0_STATUS_MAP_VA: u32 = 0x0068_A15C;
pub const R622GT_4C2FF0_STATUS_MAP: [i32; 50] = [
    -1, 7, 11, 1, 13, 4, 0, -1, -1, -1, -1, -1, 21, 14, 15, -1, 10, -1, 12, 5, 17, -1, 16, -1, -1,
    -1, -1, -1, -1, -1, -1, 6, 18, 22, -1, 8, 19, -1, -1, 9, -1, 2, 3, -1, -1, -1, -1, -1, -1, 20,
];
pub const R622GT_4C2FF0_LOOKUP_RETURNS: [i32; 5] = [0, 6, 7, 10, 15];
pub const R622GT_4C2FF0_HIST_VA: u32 = 0x0074_1D88;
pub const R622GT_4C2FF0_HIST: [[u8; 5]; 7] = [
    [2, 4, 2, 4, 2],
    [2, 4, 2, 2, 4],
    [4, 4, 2, 2, 2],
    [2, 4, 2, 4, 2],
    [2, 2, 4, 4, 2],
    [0, 0, 0, 0, 0],
    [2, 4, 2, 2, 4],
];

// ---- sub_512110: gate 46D730/4DB530 + previous-state check + 5121A0 commit ----
pub const R622GT_512110_CUR_VA: u32 = 0x0082_90C8;
pub const R622GT_512110_CUR: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R622GT_512110_PREV_VA: u32 = 0x0082_9070;
pub const R622GT_512110_PREV: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R622GT_512110_WINDOW_VA: u32 = 0x0082_90A8;
pub const R622GT_512110_WINDOW: [[u32; 11]; 7] = [[0; 11]; 7];

// ---- sub_49E8F0: u32 -> small id table (13->28, 27->1, 0x4800/4B00/4D00/5000) ----
pub const R622GT_49E8F0_TABLE: [(u32, i32); 6] = [
    (0x0000_000D, 28),
    (0x0000_001B, 1),
    (0x0000_4800, 72),
    (0x0000_4B00, 75),
    (0x0000_4D00, 77),
    (0x0000_5000, 80),
];

// ---- sub_519740: [0x9E801C]() context, mode table count at +0x3C / ptr at +0x40 ----
pub const R622GT_519740_GETTER_VA: u32 = 0x009E_801C;
pub const R622GT_519740_GETTER: [u32; 7] = [
    0x71291130, 0x734E1890, 0x734E1890, 0x734E1890, 0x734E1890, 0x73200EA0, 0x73200EA0,
];
pub const R622GT_519740_GETTER_PROLOGUE: [u8; 8] = [0x55, 0x89, 0xE5, 0x53, 0x57, 0x56, 0x83, 0xEC];
pub const R622GT_519740_CONTEXT_VA: u32 = 0x0470_9500;
pub const R622GT_519740_COUNT: u32 = 44;
pub const R622GT_519740_TABLE_VA: u32 = 0x00BF_2AF8;
pub const R622GT_519740_MODES: [[u32; 4]; 5] = [
    [0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x00000280, 0x000001E0, 0x00000020, 0x00000006],
    [0x00000F00, 0x00000870, 0x00000020, 0x00000006],
    [0x00000280, 0x000001E0, 0x00000010, 0x00000004],
    [0x00001400, 0x000005A0, 0x00000010, 0x00000004],
];
pub const R622GT_519740_MODE_INDEX_VA: u32 = 0x005B_EF98;
pub const R622GT_519740_MODE_INDEX: [u32; 7] = [
    0x00000012, 0x00000012, 0x00000012, 0x00000012, 0x00000012, 0x00000015, 0x00000012,
];

// ---- sub_55EF20: TAPI lineGetID variable-size request loop; handle -> 0x9EEB7C ----
pub const R622GT_55EF20_ALLOC_NAME_VA: u32 = 0x005A_A988;
pub const R622GT_55EF20_ALLOC_NAME: &str = "tapiVarString";
pub const R622GT_55EF20_LINE_DEV_VA: u32 = 0x005A_A954;
pub const R622GT_55EF20_LINE_DEV: &str = "comm/datamodem";
pub const R622GT_55EF20_HEAP_VA: u32 = 0x005C_3998;
pub const R622GT_55EF20_LINE_VA: u32 = 0x009E_EB74;
pub const R622GT_55EF20_HANDLE_VA: u32 = 0x009E_EB7C;
pub const R622GT_55EF20_LINE_GATE_VA: u32 = 0x005C_AC78;
pub const R622GT_55EF20_GLOBALS: [[u32; 4]; 7] = [[0; 4]; 7];
pub const R622GT_55EF20_HEADER_SIZE: u32 = 24;
pub const R622GT_55EF20_REQUEST_SIZE: u32 = 4;
pub const R622GT_55EF20_HANDLE_OFFSET_AT: u32 = 0x14;

// ---- sub_488960: allocate 12-byte header + count(+136) linked nodes of 12 bytes ----
pub const R622GT_488960_COUNT_OFF: u32 = 136;
pub const R622GT_488960_NODE_SIZE: u32 = 12;
pub const R622GT_488960_ALLOC_TAG_VA: u32 = 0x0059_6646;
pub const R622GT_488960_ALLOC_FN: u32 = 0x0054_5990;
pub const R622GT_488960_ZERO_FN: u32 = 0x0054_6C10;
pub const R622GT_488960_COUNT_FN: u32 = 0x0048_7C70;
pub const R622GT_488960_APPEND_FN: u32 = 0x0048_88E0;
pub const R622GT_488960_FREE_FN: u32 = 0x0048_7D30;

// ---- sub_406F40: speed/camera field at +0x2A0 from ptr+0x824, flags +0x1F0, global 5 ----
pub const R622GT_406F40_PTR_OFF: u32 = 0x029C;
pub const R622GT_406F40_FLAGS_OFF: u32 = 0x01F0;
pub const R622GT_406F40_OUT_OFF: u32 = 0x02A0;
pub const R622GT_406F40_SRC_OFF: u32 = 0x0824;
pub const R622GT_406F40_GLOBAL_VA: u32 = 0x005C_BC40;
pub const R622GT_406F40_GLOBAL: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R622GT_406F40_DELTA_VA: u32 = 0x0059_11BF;
pub const R622GT_406F40_DELTA_BITS: u64 = 0x4034_0000_0000_0000;
pub const R622GT_406F40_ONE_BITS: u32 = 0x3F80_0000;

// ---- sub_41F0E0: u16 count-1 selects 20-byte slot; copy 3 dwords; call 506720 on last pair ----
pub const R622GT_41F0E0_TABLE_VA: u32 = 0x005C_D0A0;
pub const R622GT_41F0E0_PTRS: [u32; 7] = [
    0x05C35B20, 0x05C35F38, 0x05C36288, 0x05C36318, 0x05C36488, 0x05C368A0, 0x05C36CB8,
];
pub const R622GT_41F0E0_COUNTS: [u16; 7] = [0x0033, 0x0029, 0x0006, 0x0011, 0x0033, 0x0033, 0x0029];
pub const R622GT_41F0E0_LAST_SLOTS: [[u32; 5]; 7] = [
    [0x000065DA, 0x0000316A, 0x0003B1E6, 0x2E500264, 0xFD7C2C08],
    [0x000007FA, 0x000072F8, 0x00040B91, 0xD1A90055, 0x0011D3DD],
    [0x00000000, 0x00000000, 0x00000000, 0x000028E4, 0x313A0000],
    [0x00000000, 0x0000011A, 0xFFFFFE82, 0x0000D3BD, 0xD1C70000],
    [0xFFFFFC5D, 0x00007B1A, 0xFFFD6276, 0xFDF9D280, 0x2CE9FDF3],
    [0x0000004D, 0x00006B5A, 0x000437CC, 0xD30C0076, 0xFF8BD275],
    [0x000011D3, 0x000072F8, 0xFFFB2552, 0x0011D3DD, 0x2E57FFAB],
];
pub const R622GT_41F0E0_COUNT_OFF: u32 = 4;
pub const R622GT_41F0E0_SLOTS_OFF: u32 = 8;
pub const R622GT_41F0E0_SLOT_SIZE: u32 = 20;
pub const R622GT_41F0E0_PAIR_OFF: u32 = 12;

// ---- sub_4B2C50: 2D slot cursor advance; flags byte +0x0B bit7; words +0x5A/5C/5E/68 ----
pub const R622GT_4B2C50_FLAG_BYTE: u32 = 0x0B;
pub const R622GT_4B2C50_FLAG_MASK: u8 = 0x80;
pub const R622GT_4B2C50_COL_OFF: u32 = 0x5C;
pub const R622GT_4B2C50_ROW_OFF: u32 = 0x5E;
pub const R622GT_4B2C50_BASE_WORD_OFF: u32 = 0x5A;
pub const R622GT_4B2C50_MAXCOL_WORD_OFF: u32 = 0x68;
pub const R622GT_4B2C50_CALLER_A_VA: u32 = 0x0082_1B30;
pub const R622GT_4B2C50_CALLER_A: [u32; 7] = [
    0x0000016D, 0x0000016D, 0x0000016D, 0x0000016D, 0x0000016D, 0x00000167, 0x00000038,
];
pub const R622GT_4B2C50_CALLER_B_VA: u32 = 0x0082_1B34;
pub const R622GT_4B2C50_CALLER_B: [u32; 7] = [
    0x000001CC, 0x000001CC, 0x000001CC, 0x000001CC, 0x000001CC, 0x000000CA, 0x00000067,
];

// ---- sub_52D9A0: STRM handle check; greedy +0x34, threshold +0x3C; notify on crossing ----
pub const R622GT_52D9A0_MAGIC: u32 = 0x4D52_5453;
pub const R622GT_52D9A0_ERR_STR_VA: u32 = 0x0059_F3CD;
pub const R622GT_52D9A0_ERR_STR: &str = "STREAM_setgreedylevel - invalid stream handle\n";
pub const R622GT_52D9A0_RECORD_TABLE_VA: u32 = 0x009E_6FC4;
pub const R622GT_52D9A0_RECORDS: [u32; 7] = [
    0x0536E760, 0x029DE760, 0x02A8E760, 0x029FE760, 0x029DE760, 0x029DE760, 0x0295E760,
];
pub const R622GT_52D9A0_HANDLES: [u32; 7] = [
    0x05371328, 0x029E1328, 0x02A91328, 0x02A01328, 0x029E1328, 0x029E1328, 0x02961328,
];
pub const R622GT_52D9A0_OBJECTS: [u32; 7] = [
    0x0536F964, 0x029DF964, 0x02A8F964, 0x029FF964, 0x029DF964, 0x029DF964, 0x0295F964,
];
pub const R622GT_52D9A0_THRESHOLDS: [u32; 7] = [
    0x0002F24C, 0x0002F24C, 0x0002F24C, 0x0002F898, 0x0002F898, 0x0002E5F4, 0x0002EC20,
];
pub const R622GT_52D9A0_GREEDY: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

// ---- sub_53D9C0: copy 36-byte records into 0x8B0068/0x8B0770, max 50, return next offset ----
pub const R622GT_53D9C0_BUF0_VA: u32 = 0x008B_0068;
pub const R622GT_53D9C0_BUF1_VA: u32 = 0x008B_0770;
pub const R622GT_53D9C0_ENTRY_SIZE: u32 = 36;
pub const R622GT_53D9C0_MAX_ENTRIES: u32 = 50;
pub const R622GT_53D9C0_ENTRY0: [u32; 9] = [
    0x00000001, 0x00000006, 0x3F800000, 0x00000000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000,
    0x3F800000,
];
pub const R622GT_53D9C0_ENTRY1: [u32; 9] = [
    0x00000001, 0x00000003, 0x3F800000, 0x00000000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000,
    0x3F800000,
];
pub const R622GT_53D9C0_ENTRY2: [u32; 9] = [
    0x00000001, 0x00000029, 0x3F800000, 0x00000000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000,
    0x3F800000,
];
pub const R622GT_53D9C0_IDS: [u32; 23] = [
    0x00000006, 0x00000003, 0x00000029, 0x0000002A, 0x00000005, 0x00000013, 0x0000001F, 0x00000001,
    0x00000023, 0x00000027, 0x00000010, 0x00000002, 0x00000012, 0x00000004, 0x0000000D, 0x0000000E,
    0x00000016, 0x00000014, 0x00000020, 0x00000024, 0x00000031, 0x0000000C, 0x00000021,
];

// ---- sub_549CD8: compact 44-byte stream records, remove entries whose id (+4) == a1 ----
pub const R622GT_549CD8_TABLE_VA: u32 = 0x009E_6FC4;
pub const R622GT_549CD8_ENTRY_SIZE: u32 = 44;
pub const R622GT_549CD8_ID_OFF: u32 = 4;
pub const R622GT_549CD8_COUNT_OFF: u32 = 0x16;
pub const R622GT_549CD8_CUR_OFF: u32 = 0x17;
pub const R622GT_549CD8_RECORDS: [u32; 7] = [
    0x0536E760, 0x029DE760, 0x02A8E760, 0x029FE760, 0x029DE760, 0x029DE760, 0x0295E760,
];
pub const R622GT_549CD8_BASES: [u32; 7] = [
    0x0536E7B0, 0x029DE7B0, 0x02A8E7B0, 0x029FE7B0, 0x029DE7B0, 0x029DE7B0, 0x0295E7B0,
];
pub const R622GT_549CD8_COUNTS: [u8; 7] = [0x01, 0x01, 0x01, 0x01, 0x01, 0x02, 0x01];
pub const R622GT_549CD8_CURS: [u8; 7] = [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
pub const R622GT_549CD8_PAIRFINAL_ENTRY0: [u32; 11] = [
    0x00000900, 0x00000100, 0x00000000, 0x000000FF, 0x00005B84, 0x00030A90, 0x002B1AD2, 0x0002B370,
    0x00000100, 0x00000782, 0x00000000,
];
pub const R622GT_549CD8_DIALOG_ENTRY0: [u32; 11] = [
    0x00000100, 0x00000100, 0x00000000, 0x00000166, 0x00005B84, 0x000563A0, 0x0038D64C, 0x0002A9E0,
    0x00000167, 0x000009E6, 0x00000000,
];
pub const R622GT_549CD8_DIALOG_ENTRY1: [u32; 11] = [
    0x00000201, 0x00000200, 0xFFFFFFFF, 0xFFFFFFFF, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000,
];

#[cfg(test)]
mod tests {
    use super::*;

    fn r622gt_fnv64(data: &[u8]) -> u64 {
        let mut h: u64 = 0xCBF2_9CE4_8422_2325;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    fn r622gt_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
        let end = off.checked_add(5)?;
        if code.get(off..end)?.first() != Some(&0xE8) {
            return None;
        }
        let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
        Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
    }

    fn r622gt_find(code: &[u8], pat: &[u8]) -> usize {
        code.windows(pat.len())
            .position(|w| w == pat)
            .unwrap_or_else(|| panic!("pattern {:02X?} not found", pat))
    }

    #[test]
    fn r622gt_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(R622GT_DUMPS.len(), 7);
        assert_eq!(R622GT_NAMES.len(), 14);
        assert_eq!(R622GT_EAS.len(), 14);
        assert_eq!(R622GT_SIZES.len(), 14);
        assert_eq!(R622GT_CODE_SHA256.len(), 14);
        assert_eq!(R622GT_CODE_FNV64.len(), 14);
        assert_eq!(R622GT_CODE.len(), 14);
        assert_eq!(R622GT_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R622GT_CODE[i].len(),
                R622GT_SIZES[i] as usize,
                "{}",
                R622GT_NAMES[i]
            );
            assert_eq!(
                r622gt_fnv64(R622GT_CODE[i]),
                R622GT_CODE_FNV64[i],
                "{}",
                R622GT_NAMES[i]
            );
            assert_eq!(R622GT_CODE_SHA256[i].len(), 64);
            for &(off, target) in R622GT_DIRECT_CALLS[i] {
                assert_eq!(
                    r622gt_call_target(R622GT_CODE[i], R622GT_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R622GT_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 23);
        assert_eq!(R622GT_EAS[0], 0x0047_2F40);
        assert_eq!(R622GT_EAS[13], 0x0054_9CD8);
        assert_eq!(R622GT_SIZES[0], 137);
        assert_eq!(R622GT_SIZES[7], 139);
        assert_eq!(R622GT_SIZES[8], 140);
        assert_eq!(R622GT_SIZES.iter().map(|&s| s as u32).sum::<u32>(), 1941);
        assert_eq!(R622GT_SIZES.iter().filter(|&&s| s == 137).count(), 4);
        assert_eq!(R622GT_SIZES.iter().filter(|&&s| s == 138).count(), 3);
        assert_eq!(R622GT_SIZES.iter().filter(|&&s| s == 139).count(), 1);
        assert_eq!(R622GT_SIZES.iter().filter(|&&s| s == 140).count(), 6);
        assert_eq!(
            R622GT_CODE_SHA256[0],
            "adec169928d83c1763f35bd6cc6ab64befb9d126f769360ede07b2954a32e766"
        );
        assert_eq!(R622GT_CODE_FNV64[0], 0x47D4_EF3A_E69C_96D9);
        assert_eq!(
            R622GT_CODE_SHA256[13],
            "b932359782c1cc9f8671432b4739205e2d25f21db7f2f3357abd2c2c70314baf"
        );
        assert_eq!(R622GT_CODE_FNV64[13], 0x0ED5_4F72_06AC_747A);
    }

    #[test]
    fn r622gt_472f40_jump_table_mode_and_status_filter() {
        assert_eq!(R622GT_472F40_JUMP_TABLE_VA, 0x0047_2EF0);
        assert_eq!(R622GT_472F40_JUMP_TABLE.len(), 19);
        assert_eq!(
            R622GT_472F40_JUMP_TABLE
                .iter()
                .filter(|&&x| x == 0x0047_2F6C)
                .count(),
            4
        );
        assert_eq!(
            R622GT_472F40_JUMP_TABLE
                .iter()
                .filter(|&&x| x == 0x0047_2F75)
                .count(),
            12
        );
        assert_eq!(
            R622GT_472F40_JUMP_TABLE
                .iter()
                .filter(|&&x| x == 0x0047_2FA0)
                .count(),
            3
        );
        for &i in &[0usize, 1, 4, 5] {
            assert_eq!(R622GT_472F40_JUMP_TABLE[i], 0x0047_2F6C);
        }
        for &i in &[2usize, 3, 6, 10, 11, 12, 13, 14, 15, 16, 17, 18] {
            assert_eq!(R622GT_472F40_JUMP_TABLE[i], 0x0047_2F75);
        }
        for &i in &[7usize, 8, 9] {
            assert_eq!(R622GT_472F40_JUMP_TABLE[i], 0x0047_2FA0);
        }
        assert_eq!(R622GT_472F40_CALLER_CTX, [0u32; 7]);
        assert_eq!(R622GT_472F40_RACER_COUNT, 23);
        assert_eq!(R622GT_472F40_LOADED_BASE, 1);
        assert_eq!(R622GT_472F40_RACER_COUNT - R622GT_472F40_LOADED_BASE, 22);
        assert_eq!(R622GT_472F40_STATUS_OFF, 796);
        assert_eq!(R622GT_472F40_STATUSES.len(), 22);
        assert_eq!(R622GT_472F40_STATUSES[0], 6);
        assert_eq!(R622GT_472F40_STATUSES[16], 22);
        assert_eq!(R622GT_472F40_STATUSES[17], 20);
        assert_eq!(R622GT_472F40_STATUSES[18], 32);
        assert_eq!(R622GT_472F40_STATUSES[21], 12);
        assert_eq!(
            R622GT_472F40_STATUSES.iter().filter(|&&s| s == 20).count(),
            1
        );
        assert_eq!(
            R622GT_472F40_STATUSES.iter().filter(|&&s| s == 32).count(),
            1
        );

        fn keep(status: u32, mode: u32) -> bool {
            if (7..=9).contains(&mode) {
                return false;
            }
            let v7 = matches!(mode, 0 | 1 | 4 | 5);
            match status {
                11 | 20 | 21 | 32 => !v7,
                12 | 22 => v7,
                _ => true,
            }
        }
        for &s in R622GT_472F40_STATUSES.iter() {
            let expected = !matches!(s, 20 | 32);
            assert_eq!(keep(s, 0), expected, "status {s}");
        }
        assert_eq!(
            R622GT_472F40_STATUSES
                .iter()
                .filter(|&&s| !keep(s, 0))
                .count(),
            2
        );
        assert!(keep(22, 0));
        assert!(keep(12, 0));
        assert!(!keep(11, 0));
        assert!(!keep(21, 0));
        for s in 0u32..=64 {
            let v7 = true;
            let expected = match s {
                11 | 20 | 21 | 32 => !v7,
                12 | 22 => v7,
                _ => true,
            };
            assert_eq!(keep(s, 0), expected, "status {s} mode 0");
            let expected0 = match s {
                11 | 20 | 21 | 32 => true,
                12 | 22 => false,
                _ => true,
            };
            assert_eq!(keep(s, 2), expected0, "status {s} mode 2");
        }
        for m in 7u32..=9 {
            for s in 0u32..=64 {
                assert!(!keep(s, m), "status {s} mode {m}");
            }
        }
        assert_eq!(r622gt_find(R622GT_CODE[0], &[0x83, 0xF8, 0x12]), 0x20);
        assert_eq!(
            r622gt_find(R622GT_CODE[0], &[0xFF, 0x24, 0x85, 0xF0, 0x2E, 0x47, 0x00]),
            0x25
        );
        assert_eq!(r622gt_find(R622GT_CODE[0], &[0x83, 0xF8, 0x15]), 0x3F);
        assert_eq!(r622gt_find(R622GT_CODE[0], &[0x83, 0xF8, 0x0C]), 0x6E);
        assert_eq!(r622gt_find(R622GT_CODE[0], &[0x83, 0xF8, 0x14]), 0x75);
        assert_eq!(r622gt_find(R622GT_CODE[0], &[0x83, 0xF8, 0x0B]), 0x7A);
    }

    #[test]
    fn r622gt_48e570_intern_counter_and_0x10000_boundary() {
        assert_eq!(R622GT_48E570_BASE_VA, 0x0071_66B8);
        assert_eq!(R622GT_48E570_COUNTER_VA, 0x0072_66B8);
        assert_eq!(R622GT_48E570_LIMIT, 0x0001_0000);
        assert_eq!(
            R622GT_48E570_COUNTERS,
            [2880, 2880, 2880, 2880, 2880, 21036, 2880]
        );
        assert_eq!(&R622GT_48E570_HEAD[..17], b"pstitle\0kEnum822\0");
        assert_eq!(&R622GT_48E570_HEAD[17..32], b"PSE_CONTINUE es");
        assert_eq!(&R622GT_48E570_AT_2880[..6], b"trol1\0");
        assert_eq!(&R622GT_48E570_AT_2880[6..10], b"tab\0");
        assert_eq!(&R622GT_48E570_AT_2880[10..20], b"kEnum1169\0");
        assert_eq!(&R622GT_48E570_AT_2880[20..24], b"came");
        assert_eq!(R622GT_48E570_AT_21036, [0u8; 8]);

        fn intern(counter: u32, strlen: usize) -> Option<u32> {
            let total = counter as u64 + strlen as u64 + 1;
            if total < R622GT_48E570_LIMIT as u64 {
                Some(total as u32)
            } else {
                None
            }
        }
        assert_eq!(intern(2880, 5), Some(2886));
        assert_eq!(intern(2880, 62654), Some(65535));
        assert_eq!(intern(2880, 62655), None);
        assert_eq!(intern(21036, 44498), Some(65535));
        assert_eq!(intern(21036, 44499), None);
        assert_eq!(intern(65534, 0), Some(65535));
        assert_eq!(intern(65535, 0), None);
        assert_eq!(intern(0, 0), Some(1));
        assert_eq!(intern(0, 65534), Some(65535));
        assert_eq!(intern(0, 65535), None);
        assert_eq!(
            r622gt_find(R622GT_CODE[1], &[0xA1, 0xB8, 0x66, 0x72, 0x00]),
            0x20
        );
        assert_eq!(
            r622gt_find(R622GT_CODE[1], &[0x3D, 0x00, 0x00, 0x01, 0x00]),
            0x28
        );
        assert_eq!(
            r622gt_find(R622GT_CODE[1], &[0xB8, 0xB8, 0x66, 0x71, 0x00]),
            0x2F
        );
    }

    #[test]
    fn r622gt_4c2ff0_round_robin_divisor_lookup_and_overflow() {
        assert_eq!(R622GT_4C2FF0_INDEX, [2u32; 7]);
        assert_eq!(R622GT_4C2FF0_DIVISORS, [13, 2, 5, 4, 2, 0, 0, 0]);
        assert_eq!(R622GT_4C2FF0_LOOKUP_STATUSES, [6, 31, 1, 16, 14]);
        assert_eq!(R622GT_4C2FF0_LOOKUP_RETURNS, [0, 6, 7, 10, 15]);
        assert_eq!(R622GT_4C2FF0_STATUS_MAP.len(), 50);
        assert_eq!(R622GT_4C2FF0_STATUS_MAP[0], -1);
        assert_eq!(R622GT_4C2FF0_STATUS_MAP[6], 0);
        assert_eq!(R622GT_4C2FF0_STATUS_MAP[31], 6);
        assert_eq!(R622GT_4C2FF0_STATUS_MAP[1], 7);
        assert_eq!(R622GT_4C2FF0_STATUS_MAP[16], 10);
        assert_eq!(R622GT_4C2FF0_STATUS_MAP[14], 15);
        for k in 0..5 {
            let st = R622GT_4C2FF0_LOOKUP_STATUSES[k] as usize;
            assert_eq!(
                R622GT_4C2FF0_STATUS_MAP[st],
                R622GT_4C2FF0_LOOKUP_RETURNS[k]
            );
        }
        assert_eq!(
            R622GT_4C2FF0_HIST
                .iter()
                .map(|r| r.iter().map(|&x| x as u32).sum::<u32>())
                .collect::<Vec<_>>(),
            vec![14, 14, 14, 14, 14, 0, 14]
        );
        assert_eq!(R622GT_4C2FF0_HIST[0], [2, 4, 2, 4, 2]);
        assert_eq!(R622GT_4C2FF0_HIST[5], [0; 5]);

        fn finish(index: u32, pick: u32, divisors: &[u32; 8], returns: &[i32; 5]) -> i32 {
            if index >= 5 {
                return index as i32 - 5;
            }
            let d = divisors[index as usize];
            returns[(pick % d) as usize]
        }
        for pick in 0..5u32 {
            assert_eq!(
                finish(
                    2,
                    pick,
                    &R622GT_4C2FF0_DIVISORS,
                    &R622GT_4C2FF0_LOOKUP_RETURNS
                ),
                R622GT_4C2FF0_LOOKUP_RETURNS[pick as usize]
            );
        }
        assert_eq!(
            finish(0, 0, &R622GT_4C2FF0_DIVISORS, &R622GT_4C2FF0_LOOKUP_RETURNS),
            0
        );
        assert_eq!(
            finish(0, 1, &R622GT_4C2FF0_DIVISORS, &R622GT_4C2FF0_LOOKUP_RETURNS),
            6
        );
        assert_eq!(
            finish(1, 1, &R622GT_4C2FF0_DIVISORS, &R622GT_4C2FF0_LOOKUP_RETURNS),
            6
        );
        assert_eq!(
            finish(1, 2, &R622GT_4C2FF0_DIVISORS, &R622GT_4C2FF0_LOOKUP_RETURNS),
            0
        );
        assert_eq!(
            finish(4, 1, &R622GT_4C2FF0_DIVISORS, &R622GT_4C2FF0_LOOKUP_RETURNS),
            6
        );
        assert_eq!(
            finish(5, 0, &R622GT_4C2FF0_DIVISORS, &R622GT_4C2FF0_LOOKUP_RETURNS),
            0
        );
        assert_eq!(
            finish(7, 0, &R622GT_4C2FF0_DIVISORS, &R622GT_4C2FF0_LOOKUP_RETURNS),
            2
        );
        assert_eq!(
            finish(
                12,
                0,
                &R622GT_4C2FF0_DIVISORS,
                &R622GT_4C2FF0_LOOKUP_RETURNS
            ),
            7
        );
        assert_eq!(r622gt_find(R622GT_CODE[2], &[0x83, 0xF9, 0x05]), 0x17);
        assert_eq!(r622gt_find(R622GT_CODE[2], &[0xF7, 0xFB]), 0x49);
        assert_eq!(
            r622gt_find(R622GT_CODE[2], &[0xF7, 0x3C, 0x8D, 0xA8, 0xA9, 0x68, 0x00]),
            0x66
        );
        assert_eq!(r622gt_find(R622GT_CODE[2], &[0x8D, 0x41, 0xFB]), 0x79);
    }

    #[test]
    fn r622gt_512110_gate_prev_state_and_commit() {
        assert_eq!(R622GT_512110_CUR_VA, 0x0082_90C8);
        assert_eq!(R622GT_512110_PREV_VA, 0x0082_9070);
        assert_eq!(R622GT_512110_CUR, [0u32; 7]);
        assert_eq!(R622GT_512110_PREV, [0u32; 7]);
        assert_eq!(R622GT_512110_WINDOW, [[0u32; 11]; 7]);

        fn step(
            cur: &mut u32,
            prev: &mut u32,
            gate: i32,
            v2: i32,
            candidate: u32,
            apply: bool,
        ) -> bool {
            let mut v3 = false;
            if gate != 0 && v2 == 0 {
                let v0 = *prev != 0 && *cur == candidate;
                v3 = v0;
                if apply {
                    *cur = candidate;
                }
            }
            *prev = v2 as u32;
            v3
        }
        let mut cur = 0u32;
        let mut prev = 0u32;
        assert!(!step(&mut cur, &mut prev, 1, 0, 5, true));
        assert_eq!(cur, 5);
        assert_eq!(prev, 0);
        cur = 7;
        prev = 1;
        assert!(step(&mut cur, &mut prev, 1, 0, 7, false));
        assert_eq!(cur, 7);
        assert_eq!(prev, 0);
        cur = 7;
        prev = 1;
        assert!(step(&mut cur, &mut prev, 1, 0, 7, true));
        assert_eq!(cur, 7);
        cur = 7;
        prev = 1;
        assert!(!step(&mut cur, &mut prev, 1, 0, 8, true));
        assert_eq!(cur, 8);
        assert_eq!(prev, 0);
        cur = 7;
        prev = 0;
        assert!(!step(&mut cur, &mut prev, 1, 0, 7, true));
        assert_eq!(cur, 7);
        cur = 7;
        prev = 1;
        assert!(!step(&mut cur, &mut prev, 0, 0, 9, true));
        assert_eq!(cur, 7);
        assert_eq!(prev, 0);
        cur = 7;
        prev = 1;
        assert!(!step(&mut cur, &mut prev, 1, 3, 9, true));
        assert_eq!(cur, 7);
        assert_eq!(prev, 3);
        cur = 0;
        prev = 0;
        assert!(!step(&mut cur, &mut prev, 1, 0, 0, true));
        assert_eq!(cur, 0);
        assert_eq!(prev, 0);
        assert_eq!(
            r622gt_find(R622GT_CODE[3], &[0xA1, 0xC8, 0x90, 0x82, 0x00]),
            0x0E
        );
        assert_eq!(
            r622gt_find(R622GT_CODE[3], &[0x83, 0x3D, 0x70, 0x90, 0x82, 0x00, 0x00]),
            0x44
        );
        assert_eq!(
            r622gt_find(R622GT_CODE[3], &[0xA3, 0x70, 0x90, 0x82, 0x00]),
            0x7A
        );
    }

    #[test]
    fn r622gt_49e8f0_constant_id_map_edges() {
        assert_eq!(
            R622GT_49E8F0_TABLE,
            [
                (13, 28),
                (27, 1),
                (0x4800, 72),
                (0x4B00, 75),
                (0x4D00, 77),
                (0x5000, 80)
            ]
        );
        fn map(x: u32) -> i32 {
            match x {
                0x0000_000D => 28,
                0x0000_001B => 1,
                0x0000_4800 => 72,
                0x0000_4B00 => 75,
                0x0000_4D00 => 77,
                0x0000_5000 => 80,
                _ => 0,
            }
        }
        for &(x, y) in R622GT_49E8F0_TABLE.iter() {
            assert_eq!(map(x), y);
        }
        let edges = [
            (0u32, 0i32),
            (12, 0),
            (13, 28),
            (14, 0),
            (26, 0),
            (27, 1),
            (28, 0),
            (0x47FF, 0),
            (0x4800, 72),
            (0x4801, 0),
            (0x4AFF, 0),
            (0x4B00, 75),
            (0x4B01, 0),
            (0x4CFF, 0),
            (0x4D00, 77),
            (0x4D01, 0),
            (0x4FFF, 0),
            (0x5000, 80),
            (0x5001, 0),
            (0xFFFF_FFFF, 0),
        ];
        for &(x, y) in &edges {
            assert_eq!(map(x), y, "input {x:#x}");
        }
        assert_eq!((0u32..=0x6000).filter(|&x| map(x) != 0).count(), 6);
        assert_eq!(
            r622gt_find(R622GT_CODE[4], &[0x3D, 0x00, 0x48, 0x00, 0x00]),
            0x12
        );
        assert_eq!(
            r622gt_find(R622GT_CODE[4], &[0x3D, 0x00, 0x4D, 0x00, 0x00]),
            0x1F
        );
        assert_eq!(
            r622gt_find(R622GT_CODE[4], &[0x3D, 0x00, 0x50, 0x00, 0x00]),
            0x28
        );
        assert_eq!(
            r622gt_find(R622GT_CODE[4], &[0x3D, 0x00, 0x4B, 0x00, 0x00]),
            0x67
        );
        assert_eq!(r622gt_find(R622GT_CODE[4], &[0x83, 0xF8, 0x0D]), 0x76);
        assert_eq!(r622gt_find(R622GT_CODE[4], &[0x83, 0xF8, 0x1B]), 0x7D);
    }

    #[test]
    fn r622gt_519740_mode_table_and_640x480_fallback() {
        assert_eq!(R622GT_519740_GETTER_VA, 0x009E_801C);
        assert_eq!(
            R622GT_519740_GETTER,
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
            R622GT_519740_GETTER_PROLOGUE,
            [0x55, 0x89, 0xE5, 0x53, 0x57, 0x56, 0x83, 0xEC]
        );
        assert_eq!(R622GT_519740_CONTEXT_VA, 0x0470_9500);
        assert_eq!(R622GT_519740_COUNT, 44);
        assert_eq!(R622GT_519740_TABLE_VA, 0x00BF_2AF8);
        assert_eq!(
            R622GT_519740_MODES,
            [
                [0, 0, 0, 0],
                [640, 480, 32, 6],
                [3840, 2160, 32, 6],
                [640, 480, 16, 4],
                [5120, 1440, 16, 4],
            ]
        );
        assert_eq!(R622GT_519740_MODE_INDEX, [18, 18, 18, 18, 18, 21, 18]);
        assert_eq!(
            R622GT_519740_MODE_INDEX
                .iter()
                .filter(|&&x| x == 18)
                .count(),
            6
        );

        fn lookup(a1: u32, count: u32) -> (u32, u32) {
            if a1 > count {
                return (640, 480);
            }
            let m = match a1 {
                0 => R622GT_519740_MODES[0],
                1 => R622GT_519740_MODES[1],
                18 => R622GT_519740_MODES[2],
                21 => R622GT_519740_MODES[3],
                44 => R622GT_519740_MODES[4],
                _ => [0; 4],
            };
            (m[0], m[1])
        }
        assert_eq!(lookup(0, 44), (0, 0));
        assert_eq!(lookup(1, 44), (640, 480));
        assert_eq!(lookup(18, 44), (3840, 2160));
        assert_eq!(lookup(21, 44), (640, 480));
        assert_eq!(lookup(44, 44), (5120, 1440));
        assert_eq!(lookup(45, 44), (640, 480));
        assert_eq!(lookup(u32::MAX, 44), (640, 480));
        assert_eq!(
            r622gt_find(R622GT_CODE[5], &[0xFF, 0x15, 0x1C, 0x80, 0x9E, 0x00]),
            0x12
        );
        assert_eq!(r622gt_find(R622GT_CODE[5], &[0x3B, 0x42, 0x3C]), 0x33);
        assert_eq!(r622gt_find(R622GT_CODE[5], &[0x8B, 0x52, 0x40]), 0x47);
        assert_eq!(
            r622gt_find(R622GT_CODE[5], &[0xC7, 0x00, 0x80, 0x02, 0x00, 0x00]),
            0x75
        );
        assert_eq!(r622gt_find(R622GT_CODE[5], &[0xC2, 0x04, 0x00]), 0x87);
    }

    #[test]
    fn r622gt_55ef20_tapi_request_retry_and_handle_offset() {
        assert_eq!(R622GT_55EF20_ALLOC_NAME_VA, 0x005A_A988);
        assert_eq!(R622GT_55EF20_ALLOC_NAME, "tapiVarString");
        assert_eq!(R622GT_55EF20_ALLOC_NAME.len(), 13);
        assert_eq!(R622GT_55EF20_LINE_DEV_VA, 0x005A_A954);
        assert_eq!(R622GT_55EF20_LINE_DEV, "comm/datamodem");
        assert_eq!(R622GT_55EF20_LINE_DEV.len(), 14);
        assert_eq!(R622GT_55EF20_GLOBALS, [[0u32; 4]; 7]);
        assert_eq!(R622GT_55EF20_HEADER_SIZE, 24);
        assert_eq!(R622GT_55EF20_REQUEST_SIZE, 4);
        assert_eq!(R622GT_55EF20_HANDLE_OFFSET_AT, 0x14);

        fn run_tapi(req: &mut dyn FnMut(&mut Vec<u32>) -> i32) -> Result<u32, i32> {
            let mut size = R622GT_55EF20_HEADER_SIZE;
            loop {
                let mut buf = vec![0u32; (size / 4) as usize];
                buf[0] = size;
                let rc = req(&mut buf);
                if rc != 0 {
                    return Err(-1);
                }
                if buf[1] <= buf[0] {
                    let off = buf[5] as usize;
                    return Ok(buf[off / 4]);
                }
                size = buf[1];
            }
        }
        let mut calls = 0;
        let r = run_tapi(&mut |buf| {
            calls += 1;
            assert_eq!(buf[0], 24);
            buf[1] = 24;
            buf[2] = 0xDEAD_BEEF;
            buf[5] = 8;
            0
        });
        assert_eq!(r, Ok(0xDEAD_BEEF));
        assert_eq!(calls, 1);
        let mut sizes = Vec::new();
        let r = run_tapi(&mut |buf| {
            sizes.push(buf[0]);
            if buf[0] == 24 {
                buf[1] = 40;
            } else {
                buf[1] = 40;
                buf[2] = 0x1234_5678;
                buf[5] = 8;
            }
            0
        });
        assert_eq!(r, Ok(0x1234_5678));
        assert_eq!(sizes, vec![24, 40]);
        assert_eq!(run_tapi(&mut |_| -1), Err(-1));
        let mut first = true;
        let r = run_tapi(&mut |buf| {
            if first {
                first = false;
                buf[1] = 40;
                0
            } else {
                -1
            }
        });
        assert_eq!(r, Err(-1));
        assert_eq!(
            r622gt_find(R622GT_CODE[6], &[0xBA, 0x18, 0x00, 0x00, 0x00]),
            0x03
        );
        assert_eq!(
            r622gt_find(R622GT_CODE[6], &[0xB8, 0x88, 0xA9, 0x5A, 0x00]),
            0x08
        );
        assert_eq!(
            r622gt_find(R622GT_CODE[6], &[0x68, 0x54, 0xA9, 0x5A, 0x00]),
            0x20
        );
        assert_eq!(r622gt_find(R622GT_CODE[6], &[0x8B, 0x43, 0x14]), 0x72);
        assert_eq!(r622gt_find(R622GT_CODE[6], &[0x8B, 0x04, 0x03]), 0x75);
        assert_eq!(
            r622gt_find(R622GT_CODE[6], &[0xA3, 0x7C, 0xEB, 0x9E, 0x00]),
            0x78
        );
    }

    #[test]
    fn r622gt_488960_allocates_count_nodes_and_frees_on_failure() {
        assert_eq!(R622GT_488960_COUNT_OFF, 136);
        assert_eq!(R622GT_488960_NODE_SIZE, 12);
        assert_eq!(R622GT_488960_ALLOC_TAG_VA, 0x0059_6646);
        assert_eq!(R622GT_488960_ALLOC_FN, 0x0054_5990);
        assert_eq!(R622GT_488960_ZERO_FN, 0x0054_6C10);
        assert_eq!(R622GT_488960_COUNT_FN, 0x0048_7C70);
        assert_eq!(R622GT_488960_APPEND_FN, 0x0048_88E0);
        assert_eq!(R622GT_488960_FREE_FN, 0x0048_7D30);

        fn build_nodes(
            count: usize,
            fail_alloc: bool,
            fail_append: Option<usize>,
        ) -> Option<Vec<usize>> {
            if fail_alloc {
                return None;
            }
            let mut nodes = Vec::new();
            for i in 0..count {
                if fail_append == Some(i) {
                    nodes.clear();
                    return None;
                }
                nodes.push(i);
            }
            Some(nodes)
        }
        assert_eq!(build_nodes(0, false, None), Some(vec![]));
        assert_eq!(build_nodes(4, false, None), Some(vec![0, 1, 2, 3]));
        assert_eq!(build_nodes(4, true, None), None);
        assert_eq!(build_nodes(4, false, Some(0)), None);
        assert_eq!(build_nodes(4, false, Some(2)), None);
        assert_eq!(build_nodes(4, false, Some(3)), None);
        let mut container = [0u8; 140];
        container[136..140].copy_from_slice(&7u32.to_le_bytes());
        assert_eq!(
            u32::from_le_bytes(container[136..140].try_into().unwrap()),
            7
        );
        assert_eq!(
            r622gt_find(R622GT_CODE[7], &[0xBB, 0x10, 0x00, 0x00, 0x00]),
            0x0E
        );
        assert_eq!(
            r622gt_find(R622GT_CODE[7], &[0xBA, 0x0C, 0x00, 0x00, 0x00]),
            0x13
        );
        assert_eq!(r622gt_find(R622GT_CODE[7], &[0x83, 0x38, 0x00]), 0x2A);
    }

    #[test]
    fn r622gt_406f40_flag_source_global_threshold_and_f64_delta() {
        assert_eq!(R622GT_406F40_PTR_OFF, 0x029C);
        assert_eq!(R622GT_406F40_FLAGS_OFF, 0x01F0);
        assert_eq!(R622GT_406F40_OUT_OFF, 0x02A0);
        assert_eq!(R622GT_406F40_SRC_OFF, 0x0824);
        assert_eq!(R622GT_406F40_GLOBAL_VA, 0x005C_BC40);
        assert_eq!(R622GT_406F40_GLOBAL, [0u32; 7]);
        assert_eq!(R622GT_406F40_DELTA_VA, 0x0059_11BF);
        assert_eq!(f64::from_bits(R622GT_406F40_DELTA_BITS), 20.0);
        assert_eq!(
            f64::from_bits(R622GT_406F40_DELTA_BITS).to_bits(),
            0x4034_0000_0000_0000
        );
        assert_eq!(f32::from_bits(R622GT_406F40_ONE_BITS), 1.0);
        assert_eq!(R622GT_406F40_ONE_BITS, 0x3F80_0000);

        fn compute(ptr_present: bool, flags: u8, src: f32, global: u32) -> f32 {
            if !ptr_present {
                0.0
            } else if flags & 4 != 0 {
                src
            } else if global > 5 {
                1.0
            } else {
                ((src as f64) + f64::from_bits(R622GT_406F40_DELTA_BITS)) as f32
            }
        }
        assert_eq!(compute(false, 0, 1.0, 0).to_bits(), 0);
        assert_eq!(compute(true, 4, -3.25, 99).to_bits(), (-3.25f32).to_bits());
        assert_eq!(compute(true, 4, 2.5, 0).to_bits(), 2.5f32.to_bits());
        assert_eq!(compute(true, 0, 0.0, 6).to_bits(), 1.0f32.to_bits());
        assert_eq!(compute(true, 0, 0.0, 5).to_bits(), 20.0f32.to_bits());
        assert_eq!(compute(true, 0, 1.5, 0).to_bits(), 21.5f32.to_bits());
        let x = 0.1f32;
        let y = compute(true, 0, x, 0);
        let expected = ((x as f64) + 20.0) as f32;
        assert_eq!(y.to_bits(), expected.to_bits());
        assert!((y - expected).abs() < 1e-6);
        assert_eq!(
            r622gt_find(R622GT_CODE[8], &[0x83, 0x3D, 0x40, 0xBC, 0x5C, 0x00, 0x05]),
            0x40
        );
        assert_eq!(
            r622gt_find(R622GT_CODE[8], &[0xDC, 0x05, 0xBF, 0x11, 0x59, 0x00]),
            0x58
        );
        assert_eq!(
            r622gt_find(
                R622GT_CODE[8],
                &[0xC7, 0x80, 0xA0, 0x02, 0x00, 0x00, 0x00, 0x00, 0x80, 0x3F]
            ),
            0x6F
        );
    }

    fn r622gt_41f0e0_transform(pair: [u32; 2]) -> [i32; 9] {
        fn lo(v: u32) -> i32 {
            (v as u16 as i16) as i32
        }
        fn hi(v: u32) -> i32 {
            ((v >> 16) as u16 as i16) as i32
        }
        let w0 = lo(pair[0]);
        let w1 = hi(pair[0]);
        let w2 = lo(pair[1]);
        let c = (pair[1] as i32) >> 16;
        let v3 = w0.wrapping_mul(2);
        let v4 = w1.wrapping_mul(2);
        let v5 = w2.wrapping_mul(2);
        let v6 = c.wrapping_mul(v3);
        let v7 = c.wrapping_mul(v4);
        let v8 = c.wrapping_mul(v5);
        let v9 = w0.wrapping_mul(v3);
        let v10 = w0.wrapping_mul(v4);
        let v11 = w0.wrapping_mul(v5);
        let v12 = w1.wrapping_mul(v4);
        let v13 = w1.wrapping_mul(v5);
        let v14 = w2.wrapping_mul(v5);
        [
            (0x1000_0000i32.wrapping_sub(v12).wrapping_sub(v14)) >> 12,
            (v8.wrapping_add(v10)) >> 12,
            (v11.wrapping_sub(v7)) >> 12,
            (v10.wrapping_sub(v8)) >> 12,
            (0x1000_0000i32.wrapping_sub(v9).wrapping_sub(v14)) >> 12,
            (v6.wrapping_add(v13)) >> 12,
            (v7.wrapping_add(v11)) >> 12,
            (v13.wrapping_sub(v6)) >> 12,
            (0x1000_0000i32.wrapping_sub(v9).wrapping_sub(v12)) >> 12,
        ]
    }

    #[test]
    fn r622gt_41f0e0_last_slot_copy_and_506720_matrix() {
        assert_eq!(R622GT_41F0E0_TABLE_VA, 0x005C_D0A0);
        assert_eq!(R622GT_41F0E0_PTRS[0], 0x5C35_B20);
        assert_eq!(R622GT_41F0E0_PTRS[6], 0x5C36_CB8);
        assert_eq!(R622GT_41F0E0_COUNTS, [51, 41, 6, 17, 51, 51, 41]);
        assert_eq!(R622GT_41F0E0_COUNT_OFF, 4);
        assert_eq!(R622GT_41F0E0_SLOTS_OFF, 8);
        assert_eq!(R622GT_41F0E0_SLOT_SIZE, 20);
        assert_eq!(R622GT_41F0E0_PAIR_OFF, 12);
        assert_eq!(
            R622GT_41F0E0_LAST_SLOTS[0],
            [0x65DA, 0x316A, 0x3B1E6, 0x2E50_0264, 0xFD7C_2C08]
        );
        assert_eq!(R622GT_41F0E0_LAST_SLOTS[2], [0, 0, 0, 0x28E4, 0x313A_0000]);
        assert_eq!(
            R622GT_41F0E0_LAST_SLOTS[6],
            [0x11D3, 0x72F8, 0xFFFB_2552, 0x0011_D3DD, 0x2E57_FFAB]
        );

        const EXPECTED: [[i32; 9]; 7] = [
            [-65140, -2, 7096, 7087, 3313, 65061, -360, 65446, -3283],
            [-65518, -587, -371, -399, 3194, 65449, -568, 65448, -3184],
            [65536, 0, 0, 0, 12030, 64412, 0, -64413, 12030],
            [65536, 0, 0, 0, 2844, 65468, 0, -65469, 2844],
            [65269, 4, 5899, 5899, -847, -65257, 72, 65522, -844],
            [-65503, 3, -1330, -1330, -844, 65506, -15, 65520, 864],
            [65532, -587, 370, 398, 3194, -65450, 567, 65448, 3198],
        ];
        for i in 0..7 {
            let pair = [
                R622GT_41F0E0_LAST_SLOTS[i][3],
                R622GT_41F0E0_LAST_SLOTS[i][4],
            ];
            assert_eq!(r622gt_41f0e0_transform(pair), EXPECTED[i], "slot {i}");
        }
        fn copy_last_slot(count: u16, a2: u32, out: &mut [u32; 3]) -> u32 {
            let idx = (count - 1) as usize;
            out.copy_from_slice(&R622GT_41F0E0_LAST_SLOTS[idx][..3]);
            a2
        }
        let mut out = [0u32; 3];
        assert_eq!(copy_last_slot(3, 0xCAFE_BABE, &mut out), 0xCAFE_BABE);
        assert_eq!(out, [0, 0, 0]);
        let mut out0 = [0u32; 3];
        assert_eq!(copy_last_slot(1, 7, &mut out0), 7);
        assert_eq!(out0, [0x65DA, 0x316A, 0x3B1E6]);
        assert_eq!(r622gt_find(R622GT_CODE[9], &[0x66, 0x8B, 0x40, 0x04]), 0x20);
        assert_eq!(r622gt_find(R622GT_CODE[9], &[0x83, 0xC0, 0x08]), 0x17);
        assert_eq!(r622gt_find(R622GT_CODE[9], &[0x48]), 0x29);
    }

    #[test]
    fn r622gt_4b2c50_cursor_wrap_row_advance_and_flag_guard() {
        assert_eq!(R622GT_4B2C50_FLAG_BYTE, 0x0B);
        assert_eq!(R622GT_4B2C50_FLAG_MASK, 0x80);
        assert_eq!(R622GT_4B2C50_COL_OFF, 0x5C);
        assert_eq!(R622GT_4B2C50_ROW_OFF, 0x5E);
        assert_eq!(R622GT_4B2C50_BASE_WORD_OFF, 0x5A);
        assert_eq!(R622GT_4B2C50_MAXCOL_WORD_OFF, 0x68);
        assert_eq!(
            R622GT_4B2C50_CALLER_A,
            [0x16D, 0x16D, 0x16D, 0x16D, 0x16D, 0x167, 0x38]
        );
        assert_eq!(
            R622GT_4B2C50_CALLER_B,
            [0x1CC, 0x1CC, 0x1CC, 0x1CC, 0x1CC, 0xCA, 0x67]
        );

        fn getw(mem: &[u8; 0x70], off: usize) -> i16 {
            i16::from_le_bytes([mem[off], mem[off + 1]])
        }
        fn setw(mem: &mut [u8; 0x70], off: usize, v: i16) {
            mem[off..off + 2].copy_from_slice(&v.to_le_bytes());
        }
        fn step(a1: u32, mem: &mut [u8; 0x70], a2: u32, a3: u32, called: &mut bool) -> u32 {
            if mem[0x0B] & 0x80 != 0 {
                return a1;
            }
            let mut col = getw(mem, 0x5C).wrapping_add(1);
            setw(mem, 0x5C, col);
            if col > getw(mem, 0x68).wrapping_sub(1) {
                col = getw(mem, 0x68).wrapping_sub(1);
                setw(mem, 0x5C, col);
            }
            if col
                > getw(mem, 0x5A)
                    .wrapping_add(getw(mem, 0x5E))
                    .wrapping_sub(1)
            {
                let r = getw(mem, 0x5E).wrapping_add(1);
                setw(mem, 0x5E, r);
            }
            if a3 == 0 {
                *called = true;
            }
            a2
        }
        let mut mem = [0u8; 0x70];
        setw(&mut mem, 0x5C, 1);
        setw(&mut mem, 0x68, 5);
        setw(&mut mem, 0x5A, 0);
        setw(&mut mem, 0x5E, 0);
        let mut called = false;
        assert_eq!(
            step(0x1111_1111, &mut mem, 0x2222_2222, 1, &mut called),
            0x2222_2222
        );
        assert!(!called);
        assert_eq!(getw(&mem, 0x5C), 2);
        assert_eq!(getw(&mem, 0x5E), 1);

        let mut mem2 = [0u8; 0x70];
        setw(&mut mem2, 0x5C, 4);
        setw(&mut mem2, 0x68, 5);
        setw(&mut mem2, 0x5A, 0);
        setw(&mut mem2, 0x5E, 0);
        let mut called2 = false;
        step(1, &mut mem2, 2, 0, &mut called2);
        assert!(called2);
        assert_eq!(getw(&mem2, 0x5C), 4);
        assert_eq!(getw(&mem2, 0x5E), 1);

        let mut mem3 = [0u8; 0x70];
        setw(&mut mem3, 0x5C, 2);
        setw(&mut mem3, 0x68, 5);
        setw(&mut mem3, 0x5A, 3);
        setw(&mut mem3, 0x5E, 2);
        let mut called3 = false;
        step(1, &mut mem3, 2, 1, &mut called3);
        assert_eq!(getw(&mem3, 0x5C), 3);
        assert_eq!(getw(&mem3, 0x5E), 2);

        let mut mem4 = [0u8; 0x70];
        setw(&mut mem4, 0x5C, 2);
        setw(&mut mem4, 0x68, 5);
        setw(&mut mem4, 0x5A, 1);
        setw(&mut mem4, 0x5E, 2);
        let mut called4 = false;
        step(1, &mut mem4, 2, 1, &mut called4);
        assert_eq!(getw(&mem4, 0x5C), 3);
        assert_eq!(getw(&mem4, 0x5E), 3);

        let mut mem5 = [0u8; 0x70];
        mem5[0x0B] = 0x80;
        setw(&mut mem5, 0x5C, 2);
        setw(&mut mem5, 0x68, 5);
        let mut called5 = false;
        assert_eq!(
            step(0x1111_1111, &mut mem5, 0x2222_2222, 0, &mut called5),
            0x1111_1111
        );
        assert!(!called5);
        assert_eq!(getw(&mem5, 0x5C), 2);
        assert_eq!(
            r622gt_find(R622GT_CODE[10], &[0xF6, 0x40, 0x0B, 0x80]),
            0x12
        );
        assert_eq!(
            r622gt_find(R622GT_CODE[10], &[0x66, 0xFF, 0x40, 0x5C]),
            0x1B
        );
        assert_eq!(
            r622gt_find(R622GT_CODE[10], &[0x66, 0xFF, 0x40, 0x5E]),
            0x6A
        );
    }

    #[test]
    fn r622gt_52d9a0_strm_handle_greedy_threshold_crossing() {
        assert_eq!(R622GT_52D9A0_MAGIC, 0x4D52_5453);
        assert_eq!(&R622GT_52D9A0_MAGIC.to_le_bytes(), b"STRM");
        assert_eq!(R622GT_52D9A0_ERR_STR_VA, 0x0059_F3CD);
        assert_eq!(
            R622GT_52D9A0_ERR_STR,
            "STREAM_setgreedylevel - invalid stream handle\n"
        );
        assert_eq!(R622GT_52D9A0_RECORDS[0], 0x0536_E760);
        assert_eq!(R622GT_52D9A0_HANDLES[0], 0x0537_1328);
        assert_eq!(R622GT_52D9A0_OBJECTS[0], 0x0536_F964);
        assert_eq!(R622GT_52D9A0_OBJECTS[3], 0x029F_F964);
        assert_eq!(
            R622GT_52D9A0_THRESHOLDS,
            [0x2F24C, 0x2F24C, 0x2F24C, 0x2F898, 0x2F898, 0x2E5F4, 0x2EC20]
        );
        assert_eq!(R622GT_52D9A0_GREEDY, [0u32; 7]);

        fn step(obj: &mut [u32; 16], a2: u32, gate_ok: bool, notify: &mut bool) -> bool {
            if !gate_ok {
                return false;
            }
            let old = obj[0x34 / 4];
            obj[0x34 / 4] = a2;
            let cur = obj[0x3C / 4];
            let before = cur < old;
            let after = cur < a2;
            if before != after {
                *notify = true;
            }
            true
        }
        let mut obj = [0u32; 16];
        obj[0x3C / 4] = 0x2F24C;
        let mut notify = false;
        assert!(step(&mut obj, 0, true, &mut notify));
        assert!(!notify);
        assert_eq!(obj[0x34 / 4], 0);
        notify = false;
        assert!(step(&mut obj, 0x2F24C, true, &mut notify));
        assert!(!notify);
        notify = false;
        assert!(step(&mut obj, 0x2F24D, true, &mut notify));
        assert!(notify);
        assert_eq!(obj[0x34 / 4], 0x2F24D);
        notify = false;
        assert!(step(&mut obj, 0, true, &mut notify));
        assert!(notify);
        notify = false;
        assert!(step(&mut obj, 0x30000, true, &mut notify));
        assert!(notify);
        notify = false;
        assert!(step(&mut obj, 0x40000, true, &mut notify));
        assert!(!notify);
        notify = false;
        assert!(step(&mut obj, 0x20000, true, &mut notify));
        assert!(notify);
        let before = obj;
        notify = false;
        assert!(!step(&mut obj, 0x1234, false, &mut notify));
        assert!(!notify);
        assert_eq!(obj, before);
        assert_eq!(
            r622gt_find(R622GT_CODE[11], &[0x68, 0xCD, 0xF3, 0x59, 0x00]),
            0x1F
        );
        assert_eq!(r622gt_find(R622GT_CODE[11], &[0x8B, 0x40, 0x34]), 0x34);
        assert_eq!(r622gt_find(R622GT_CODE[11], &[0x89, 0x42, 0x34]), 0x40);
        assert_eq!(r622gt_find(R622GT_CODE[11], &[0x8B, 0x40, 0x3C]), 0x46);
    }

    #[test]
    fn r622gt_53d9c0_copies_36_byte_records_into_two_static_buffers() {
        assert_eq!(R622GT_53D9C0_BUF0_VA, 0x008B_0068);
        assert_eq!(R622GT_53D9C0_BUF1_VA, 0x008B_0770);
        assert_eq!(R622GT_53D9C0_ENTRY_SIZE, 36);
        assert_eq!(R622GT_53D9C0_MAX_ENTRIES, 50);
        assert_eq!(
            R622GT_53D9C0_ENTRY0,
            [
                1,
                6,
                0x3F80_0000,
                0,
                0x3F80_0000,
                0x3F80_0000,
                0x3F80_0000,
                0x3F80_0000,
                0x3F80_0000
            ]
        );
        assert_eq!(R622GT_53D9C0_ENTRY1[..2], [1, 3]);
        assert_eq!(R622GT_53D9C0_ENTRY2[..2], [1, 41]);
        assert_eq!(R622GT_53D9C0_IDS.len(), 23);
        assert_eq!(&R622GT_53D9C0_IDS[..22], &R622GT_472F40_STATUSES[..]);
        assert_eq!(R622GT_53D9C0_IDS[22], 33);

        fn copy_records(selector: i32, src_len: usize, size: u32) -> (usize, u32) {
            if size < 36 {
                return (0, selector as u32);
            }
            let mut v3 = 0usize;
            let mut v4 = 0u32;
            loop {
                let result = v4;
                if v4 >= size || v3 >= 50 {
                    return (v3, result);
                }
                assert!(v3 < src_len);
                v3 += 1;
                v4 += 36;
            }
        }
        assert_eq!(copy_records(0, 0, 0), (0, 0));
        assert_eq!(copy_records(1, 0, 35), (0, 1));
        assert_eq!(copy_records(0, 1, 36), (1, 36));
        assert_eq!(copy_records(1, 2, 72), (2, 72));
        assert_eq!(copy_records(0, 3, 100), (3, 108));
        assert_eq!(copy_records(1, 50, 1800), (50, 1800));
        assert_eq!(copy_records(0, 50, 1801), (50, 1800));
        assert_eq!(copy_records(1, 50, 1836), (50, 1800));
        assert_eq!(
            r622gt_find(R622GT_CODE[12], &[0xC7, 0x45, 0xF8, 0x68, 0x00, 0x8B, 0x00]),
            0x1A
        );
        assert_eq!(
            r622gt_find(R622GT_CODE[12], &[0xC7, 0x45, 0xF8, 0x70, 0x07, 0x8B, 0x00]),
            0x27
        );
        assert_eq!(
            r622gt_find(R622GT_CODE[12], &[0x83, 0x7D, 0xEC, 0x24]),
            0x2E
        );
        assert_eq!(
            r622gt_find(R622GT_CODE[12], &[0x83, 0x7D, 0xF0, 0x32]),
            0x3C
        );
    }

    #[test]
    fn r622gt_549cd8_compacts_stream_records_and_repairs_cursor() {
        assert_eq!(R622GT_549CD8_TABLE_VA, 0x009E_6FC4);
        assert_eq!(R622GT_549CD8_ENTRY_SIZE, 44);
        assert_eq!(R622GT_549CD8_ID_OFF, 4);
        assert_eq!(R622GT_549CD8_COUNT_OFF, 0x16);
        assert_eq!(R622GT_549CD8_CUR_OFF, 0x17);
        assert_eq!(R622GT_549CD8_RECORDS[0], 0x0536_E760);
        assert_eq!(R622GT_549CD8_BASES[0], 0x0536_E7B0);
        assert_eq!(R622GT_549CD8_COUNTS, [1, 1, 1, 1, 1, 2, 1]);
        assert_eq!(R622GT_549CD8_CURS, [0u8; 7]);
        assert_eq!(R622GT_549CD8_PAIRFINAL_ENTRY0[1], 0x100);
        assert_eq!(R622GT_549CD8_DIALOG_ENTRY0[1], 0x100);
        assert_eq!(R622GT_549CD8_DIALOG_ENTRY1[1], 0x200);

        fn compact(entries: &mut Vec<[u32; 11]>, count: &mut u8, cur: &mut u8, a1: u32) {
            let mut v2 = 0usize;
            let mut v3 = 0usize;
            let mut kept: u8 = 0;
            let n = *count as i8;
            let mut i: i8 = 0;
            while i < n {
                let e = entries[v2 / 44];
                if e[1] != a1 {
                    if *cur as i8 == i {
                        *cur = kept;
                    }
                    entries[v3 / 44] = e;
                    v3 += 44;
                    kept += 1;
                }
                v2 += 44;
                i += 1;
            }
            *count = (*count).wrapping_sub(1);
            if (*cur as i8) > (*count as i8) {
                *cur = (*cur).wrapping_sub(1);
            }
        }
        let mut entries = vec![R622GT_549CD8_PAIRFINAL_ENTRY0];
        let mut count = 1u8;
        let mut cur = 0u8;
        compact(&mut entries, &mut count, &mut cur, 0x100);
        assert_eq!(count, 0);
        assert_eq!(cur, 0);
        assert_eq!(entries[0], R622GT_549CD8_PAIRFINAL_ENTRY0);

        let mut entries = vec![R622GT_549CD8_DIALOG_ENTRY0, R622GT_549CD8_DIALOG_ENTRY1];
        let mut count = 2u8;
        let mut cur = 0u8;
        compact(&mut entries, &mut count, &mut cur, 0x100);
        assert_eq!(count, 1);
        assert_eq!(cur, 0);
        assert_eq!(entries[0], R622GT_549CD8_DIALOG_ENTRY1);

        let mut entries = vec![R622GT_549CD8_DIALOG_ENTRY0, R622GT_549CD8_DIALOG_ENTRY1];
        let mut count = 2u8;
        let mut cur = 0u8;
        compact(&mut entries, &mut count, &mut cur, 0x200);
        assert_eq!(count, 1);
        assert_eq!(cur, 0);
        assert_eq!(entries[0], R622GT_549CD8_DIALOG_ENTRY0);

        let mk = |id: u32| {
            let mut e = [0u32; 11];
            e[1] = id;
            e
        };
        let mut entries = vec![mk(1), mk(2), mk(3)];
        let mut count = 3u8;
        let mut cur = 2u8;
        compact(&mut entries, &mut count, &mut cur, 2);
        assert_eq!(count, 2);
        assert_eq!(cur, 1);
        assert_eq!(entries[0][1], 1);
        assert_eq!(entries[1][1], 3);

        let mut entries = vec![mk(7), mk(7), mk(7)];
        let mut count = 3u8;
        let mut cur = 2u8;
        compact(&mut entries, &mut count, &mut cur, 7);
        assert_eq!(count, 2);
        assert_eq!(cur, 2);
        assert_eq!(
            r622gt_find(R622GT_CODE[13], &[0x25, 0xFF, 0x00, 0x00, 0x00]),
            0x0C
        );
        assert_eq!(
            r622gt_find(R622GT_CODE[13], &[0x0F, 0xBE, 0x70, 0x16]),
            0x22
        );
        assert_eq!(r622gt_find(R622GT_CODE[13], &[0x8B, 0x7E, 0x04]), 0x2E);
        assert_eq!(r622gt_find(R622GT_CODE[13], &[0x3B, 0x3C, 0x24]), 0x31);
        assert_eq!(r622gt_find(R622GT_CODE[13], &[0xFE, 0x48, 0x16]), 0x67);
        assert_eq!(r622gt_find(R622GT_CODE[13], &[0xFE, 0x48, 0x17]), 0x7F);
    }
}
