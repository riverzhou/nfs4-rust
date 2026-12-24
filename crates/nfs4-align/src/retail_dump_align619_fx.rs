//! Round 619 Batch FX -- dump-numeric alignment of 14 functions (85-87 B).
//!
//! Every code byte, direct `call rel32` target and immediate quoted below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! Global/table values quoted in the tests were read through the same kit.
//! No image or perceptual metric is involved.

#![allow(dead_code)]

/// Dump order used by every `R619FX_*` per-dump array.
pub const R619FX_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R619FX_NAMES: [&str; 14] = [
    "sub_492630",
    "sub_4FC9D8",
    "sub_500860",
    "sub_514810",
    "sub_5180A0",
    "sub_566998",
    "sub_41CC80",
    "sub_4534F0",
    "sub_490FD0",
    "sub_4EC690",
    "sub_51DA00",
    "sub_557650",
    "sub_417D60",
    "sub_433890",
];

pub const R619FX_EAS: [u32; 14] = [
    0x00492630, 0x004FC9D8, 0x00500860, 0x00514810, 0x005180A0, 0x00566998, 0x0041CC80, 0x004534F0,
    0x00490FD0, 0x004EC690, 0x0051DA00, 0x00557650, 0x00417D60, 0x00433890,
];

pub const R619FX_SIZES: [u16; 14] = [85, 85, 85, 85, 85, 85, 86, 86, 86, 86, 86, 86, 87, 87];

pub const R619FX_CODE_SHA256: [&str; 14] = [
    "c2f7fb0f4f93bb99ce3450baa639ce9a8b9e31063224d10cf11265be33285def",
    "5d9a099b743ca80614e17ff119fcf51c66de50a69bfffe93d1eae5e46fbb71a1",
    "b864a0515c0aa22c52fa3e116e063a2b8fefde599afc8de828351bfc32825e5d",
    "ba9decf3e4b8df44c6e57c302834a91368a18af70f6b3bc83e26ee886bfe2206",
    "ed3a2b8c06ae9ed6dd2805b4f7e7f5017aa127c23b8e27eec3e61af897177ae7",
    "dc3f59357c3481942d985b7ff8f3e25e36f0ae47956b77f00c61bd7ff0b16b8c",
    "25c4a85389ea3869584426a878879562a337ec74d0697de0850bcf94909f9f57",
    "3804b89f2f29c9f88bca0d1f313076394ebb9a4145630e8f2554ee87f495bb48",
    "007b020cbdce9bb7e243bf48bb3b2f4b02d8307f5f3677fb2538c1494ff5b459",
    "34a202874a3e69a05acb13e93dc67c7390a109a02a6d049fa44ac9be84330a86",
    "a7d1d17058cdcb9bb4e9b8f0de058d574952c3737f792eea03ff30b984d9d8f6",
    "5266a67c4039fd241c56f4342cebe5e27958fe3784ef87752c4219549fcd3795",
    "11457b57f71faf3b1a56fed9c9bc80380dbfda147950a422700dceb1c48d4aba",
    "01f3e019b2e93cf728bfe98080a3edbe18dc3da39d96cc6186e8c85ddc2f8bd0",
];

pub const R619FX_CODE_FNV64: [u64; 14] = [
    0x75702F81B4CDF08F,
    0x576592D85B8FA654,
    0x070489D4C214136A,
    0xD37EBCB865A47E5E,
    0xF2108AF103E248A0,
    0x8858176F51854A8A,
    0x7AA5EA57D0472EDC,
    0x2EE2B6CA4455B4AD,
    0xBF3CF9C9FB56E64D,
    0x6167656E44D53FB9,
    0x75F4C864032B0245,
    0x1DB2E4DDB364FB87,
    0x3483568F73438746,
    0x7F9231279A98229F,
];

pub const R619FX_CODE: [&[u8]; 14] = [
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x31, 0xD2, 0x89, 0x55, 0xFC,
        0x8B, 0x45, 0xFC, 0xC1, 0xE0, 0x02, 0x03, 0x45, 0xF4, 0x83, 0x38, 0x00, 0x74, 0x2E, 0x8B,
        0x45, 0xFC, 0xC1, 0xE0, 0x02, 0x03, 0x45, 0xF4, 0x8B, 0x00, 0xE8, 0x33, 0xFE, 0xFF, 0xFF,
        0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x74, 0x0D, 0x8B, 0x55, 0xFC, 0x8B, 0x45, 0xF8,
        0x89, 0x04, 0x95, 0xA0, 0x93, 0x72, 0x00, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0xEB, 0xC4,
        0xE8, 0xE0, 0xFE, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x83, 0xEC, 0x10, 0x89, 0xE7, 0xB9, 0x10, 0x00, 0x00,
        0x00, 0xBD, 0x10, 0xA7, 0x59, 0x00, 0xBB, 0x18, 0xA7, 0x59, 0x00, 0xBA, 0x5C, 0xD3, 0x5B,
        0x00, 0xE8, 0x18, 0xA0, 0x06, 0x00, 0xE8, 0xAB, 0xA0, 0x06, 0x00, 0x31, 0xF6, 0x8B, 0x04,
        0xB5, 0x60, 0xD1, 0x5B, 0x00, 0x89, 0xFA, 0xE8, 0x5F, 0xDF, 0x04, 0x00, 0x85, 0xC0, 0x74,
        0x08, 0x46, 0x83, 0xFE, 0x06, 0x7C, 0xE8, 0x31, 0xF6, 0x89, 0x35, 0xB8, 0x87, 0x82, 0x00,
        0x83, 0xC4, 0x10, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x31, 0xD2, 0x89, 0x55,
        0xF8, 0x83, 0x3D, 0xEC, 0x4B, 0x7C, 0x00, 0x01, 0x7F, 0x10, 0x8B, 0x1D, 0xF4, 0x4B, 0x7C,
        0x00, 0x83, 0xFB, 0x01, 0x74, 0x05, 0x83, 0xFB, 0x02, 0x75, 0x09, 0x8B, 0x45, 0xF4, 0xC7,
        0x00, 0x00, 0x00, 0x80, 0x3F, 0x8B, 0x45, 0xF4, 0xD9, 0x00, 0xD8, 0x0D, 0x94, 0xBC, 0x59,
        0x00, 0xD8, 0x2D, 0x98, 0xBC, 0x59, 0x00, 0xD9, 0x5D, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45,
        0xFC, 0xD9, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45,
        0xFC, 0x80, 0x38, 0x20, 0x74, 0x17, 0x8B, 0x7D, 0xFC, 0x29, 0xC9, 0x49, 0x31, 0xC0, 0xF2,
        0xAE, 0xF7, 0xD1, 0x49, 0x8B, 0x45, 0xFC, 0x80, 0x7C, 0x01, 0xFF, 0x20, 0x75, 0x1C, 0x6A,
        0x00, 0xBB, 0x80, 0x01, 0x00, 0x00, 0xBA, 0x04, 0xEF, 0x5B, 0x00, 0xB8, 0x01, 0x00, 0x00,
        0x00, 0x31, 0xC9, 0xE8, 0xEC, 0xD5, 0xF6, 0xFF, 0x31, 0xC0, 0xEB, 0x05, 0xB8, 0x01, 0x00,
        0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5F, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x52, 0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x31, 0xD2, 0x89,
        0x55, 0xFC, 0x83, 0x3D, 0x8C, 0x36, 0x85, 0x00, 0x00, 0x74, 0x34, 0xFF, 0x15, 0xA0, 0x5F,
        0x82, 0x00, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x75, 0x09, 0xFF, 0x15, 0x4C, 0x60,
        0x82, 0x00, 0x89, 0x45, 0xFC, 0x31, 0xF6, 0x89, 0x35, 0x8C, 0x36, 0x85, 0x00, 0x8B, 0x45,
        0xF8, 0x83, 0x78, 0x54, 0x00, 0x74, 0x0B, 0x8B, 0x45, 0xFC, 0x31, 0xD2, 0x8B, 0x4D, 0xF8,
        0xFF, 0x51, 0x54, 0x89, 0xEC, 0x5D, 0x5E, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x60, 0xBF, 0x10, 0x57, 0x82, 0x00, 0x68, 0x04, 0x01, 0x00, 0x00, 0x57, 0x6A, 0x00, 0xFF,
        0x15, 0x80, 0xF5, 0x58, 0x00, 0x89, 0xFE, 0x01, 0xC7, 0x39, 0xF7, 0x76, 0x2D, 0x80, 0x7F,
        0xFF, 0x2E, 0x74, 0x09, 0x80, 0x7F, 0xFF, 0x5C, 0x74, 0x21, 0x4F, 0xEB, 0xED, 0xC7, 0x07,
        0x69, 0x6E, 0x69, 0x00, 0x89, 0xF0, 0xE8, 0x88, 0xFF, 0xFF, 0xFF, 0x85, 0xC0, 0x75, 0x17,
        0x39, 0xF7, 0x76, 0x09, 0x80, 0x7F, 0xFF, 0x5C, 0x74, 0x03, 0x4F, 0xEB, 0xF3, 0xBE, 0x04,
        0xA7, 0x59, 0x00, 0xE8, 0x91, 0x00, 0x00, 0x00, 0x61, 0xC3,
    ],
    &[
        0x51, 0x52, 0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0xB8, 0x07, 0x00,
        0x00, 0x00, 0x8B, 0x55, 0xF4, 0x29, 0xD0, 0x89, 0x45, 0xFC, 0xB8, 0x08, 0x00, 0x00, 0x00,
        0x8B, 0x4D, 0xFC, 0x29, 0xC8, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x7D, 0x05, 0x31,
        0xF6, 0x89, 0x75, 0xF8, 0x83, 0x7D, 0xF8, 0x10, 0x7C, 0x07, 0xC7, 0x45, 0xF8, 0x0F, 0x00,
        0x00, 0x00, 0xB8, 0x0F, 0x00, 0x00, 0x00, 0x2B, 0x45, 0xF8, 0x88, 0xC1, 0xB8, 0x01, 0x00,
        0x00, 0x00, 0xD3, 0xE0, 0x89, 0xEC, 0x5D, 0x5E, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xE8, 0x2E,
        0xE7, 0xFF, 0xFF, 0xD9, 0x5D, 0xF4, 0xD9, 0x45, 0xF4, 0xDC, 0x1D, 0x53, 0x35, 0x59, 0x00,
        0xDF, 0xE0, 0x9E, 0x73, 0x07, 0x31, 0xD2, 0x89, 0x55, 0xFC, 0xEB, 0x24, 0xD9, 0x45, 0xF4,
        0xDC, 0x1D, 0x5B, 0x35, 0x59, 0x00, 0xDF, 0xE0, 0x9E, 0x73, 0x0F, 0xC7, 0x45, 0xFC, 0x01,
        0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0xC7, 0x45, 0xFC, 0x02,
        0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x8B, 0x0D, 0x9C, 0x93, 0x72, 0x00, 0x66, 0x83, 0x79,
        0x1A, 0x64, 0x75, 0x07, 0x31, 0xC0, 0x5D, 0x5A, 0x59, 0x5B, 0xC3, 0x8B, 0x51, 0x16, 0xC1,
        0xFA, 0x10, 0x8D, 0x04, 0xD5, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1, 0xE0, 0x02, 0xBB,
        0x34, 0xDB, 0x68, 0x00, 0x29, 0xD0, 0x8B, 0x51, 0x18, 0xC1, 0xE0, 0x03, 0xC1, 0xFA, 0x10,
        0x01, 0xC3, 0x8D, 0x04, 0xD5, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1, 0xE0, 0x02, 0x29,
        0xD0, 0xC1, 0xE0, 0x03, 0x01, 0xD8, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x83,
        0x38, 0x00, 0x74, 0x3D, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x31, 0xD2, 0xE8, 0xC1, 0xCA, 0xF7,
        0xFF, 0x8B, 0x45, 0xFC, 0x05, 0x04, 0x80, 0x00, 0x00, 0x50, 0x8B, 0x45, 0xFC, 0x83, 0xC0,
        0x04, 0x50, 0x8B, 0x45, 0xFC, 0x8B, 0x00, 0x8B, 0x55, 0xFC, 0x8B, 0x12, 0xC1, 0xFA, 0x1F,
        0x2B, 0xC2, 0xD1, 0xF8, 0x50, 0xFF, 0x15, 0xAC, 0x7F, 0x9E, 0x00, 0x8B, 0x45, 0xFC, 0xC7,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4,
        0x89, 0x5D, 0xF8, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xFC, 0x8B, 0x4D, 0xF8, 0x49, 0x8B, 0x75,
        0xFC, 0xA1, 0x6C, 0x54, 0x85, 0x00, 0x8B, 0x3D, 0x68, 0x54, 0x85, 0x00, 0x46, 0x01, 0xC7,
        0x57, 0x89, 0xC8, 0xC1, 0xE9, 0x02, 0xF2, 0xA5, 0x8A, 0xC8, 0x80, 0xE1, 0x03, 0xF2, 0xA4,
        0x5F, 0x8B, 0x45, 0xF8, 0x8B, 0x15, 0x68, 0x54, 0x85, 0x00, 0x48, 0x01, 0xC2, 0x89, 0x15,
        0x68, 0x54, 0x85, 0x00, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x56, 0x57, 0x55, 0x89, 0xC7, 0x89, 0xD5, 0x8B, 0x15, 0xA0, 0x57, 0x5C, 0x00,
        0x31, 0xF6, 0x85, 0xD2, 0x7E, 0x1A, 0x31, 0xC9, 0x8B, 0x81, 0x94, 0xC3, 0x9E, 0x00, 0x39,
        0xC7, 0x74, 0x19, 0x8B, 0x1D, 0xA0, 0x57, 0x5C, 0x00, 0x46, 0x83, 0xC1, 0x20, 0x39, 0xDE,
        0x7C, 0xE8, 0xB8, 0xFF, 0xFF, 0xFF, 0xFF, 0x5D, 0x5F, 0x5E, 0x59, 0x5B, 0xC3, 0x8B, 0x99,
        0x90, 0xC3, 0x9E, 0x00, 0x89, 0xEA, 0x83, 0xC3, 0x38, 0xE8, 0x06, 0xFC, 0xFF, 0xFF, 0x85,
        0xC0, 0x74, 0xD3, 0x89, 0xF0, 0x5D, 0x5F, 0x5E, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xE8, 0x5E,
        0x32, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0x83, 0xB8, 0xAC, 0x02, 0x00, 0x00, 0x03, 0x75, 0x1A,
        0x8B, 0x45, 0xFC, 0xE8, 0x7A, 0xF3, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0xC7, 0x80, 0x00, 0x08,
        0x00, 0x00, 0x06, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0x8B, 0x45, 0xFC, 0xBA,
        0x06, 0x00, 0x00, 0x00, 0xE8, 0x1B, 0x12, 0x03, 0x00, 0x8B, 0x45, 0xFC, 0xC7, 0x80, 0x00,
        0x08, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x83, 0x38,
        0x01, 0x75, 0x04, 0x31, 0xC0, 0xEB, 0x3A, 0x8B, 0x15, 0x94, 0x5B, 0x65, 0x00, 0xD9, 0x42,
        0x40, 0xD8, 0xC8, 0xD8, 0x5D, 0x0C, 0xDF, 0xE0, 0x9E, 0x73, 0x09, 0x31, 0xC0, 0x89, 0xEC,
        0x5D, 0x5A, 0xC2, 0x04, 0x00, 0xD9, 0x42, 0x3C, 0xD8, 0xC8, 0xD8, 0x5D, 0x0C, 0xDF, 0xE0,
        0x9E, 0x73, 0x0C, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC2, 0x04, 0x00,
        0xB8, 0x02, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC2, 0x04, 0x00,
    ],
];

pub const R619FX_DIRECT_CALLS: [&[(u16, u32)]; 14] = [
    &[(0x28, 0x00492490), (0x4b, 0x00492560)],
    &[(0x1f, 0x00566A14), (0x24, 0x00566AAC), (0x34, 0x0054A970)],
    &[],
    &[(0x3f, 0x00481E40)],
    &[],
    &[(0x33, 0x00566958), (0x4e, 0x00566A7C)],
    &[],
    &[(0xd, 0x00451C30)],
    &[],
    &[(0x1a, 0x00469170)],
    &[],
    &[(0x45, 0x005572A0)],
    &[(0xd, 0x0041AFD0), (0x21, 0x00417100), (0x40, 0x00448FC0)],
    &[],
];

// ===========================================================================
// Shared helpers
// ===========================================================================

pub fn r619fx_fnv64(data: &[u8]) -> u64 {
    let mut h = 0xCBF2_9CE4_8422_2325u64;
    for &b in data {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

/// Decode the `call rel32` target at `off` in a dumped body.
pub fn r619fx_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let end = off.checked_add(5)?;
    if code.get(off..end)?.first() != Some(&0xE8) {
        return None;
    }
    let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
    Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
}

fn r619fx_cstr(buf: &[u8]) -> &[u8] {
    let n = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    &buf[..n]
}

// ===========================================================================
// 0x00492630 -- 85 B: resolve a menu name into the first slots of 0x7293A0.
// ===========================================================================

/// `dword_7293A0[0..20]` per dump: all zero except `dialog[0] = 0x68C870`.
pub const R619FX_492630_DUMP_SLOTS: [[u32; 20]; 7] = [
    [0; 20],
    [0; 20],
    [0; 20],
    [0; 20],
    [0; 20],
    [
        0x0068_C870,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ],
    [0; 20],
];

/// `dword_68DB30` (menu record count) per dump: 9 in six dumps, 47 in `dialog`.
pub const R619FX_492630_DUMP_MENU_COUNT: [u32; 7] = [9, 9, 9, 9, 9, 47, 9];

/// `sub_492630` @ 0x00492630 (`eax=a1`, `ecx=a2`).
///
/// Walks the NULL-terminated array of name pointers `a1`; for every non-NULL
/// slot `i`, calls `sub_492490(a2)` (`lookup(menu)`), and on a non-NULL result
/// stores it into `dword_7293A0[i]`.  Finally tail-calls `sub_492560()`
/// (modelled by `finish`, which in the retail code rotates the 20 slots and
/// updates `dword_72939C`).
pub fn r619fx_492630(
    names: &[&[u8]],
    menu: &[u8],
    mut lookup: impl FnMut(&[u8]) -> Option<u32>,
    slots: &mut [u32; 20],
    finish: impl FnOnce(&mut [u32; 20]) -> i32,
) -> i32 {
    let mut i = 0usize;
    while i < names.len() && !names[i].is_empty() {
        if let Some(found) = lookup(menu) {
            slots[i] = found;
        }
        i += 1;
    }
    finish(slots)
}

// ===========================================================================
// 0x004FC9D8 -- 85 B: INI "Language" name -> 0..5 index (default english=0).
// ===========================================================================

/// `dword_5BD160[0..6]` strings (pointers 0x5BD35C, +8, +0x10, ...).
pub const R619FX_4FC9D8_LANGS: [&[u8]; 6] = [
    b"english", b"german", b"french", b"spanish", b"italian", b"swedish",
];
pub const R619FX_4FC9D8_DUMP_LANG_PTRS: [u32; 6] = [
    0x005B_D35C,
    0x005B_D364,
    0x005B_D36C,
    0x005B_D374,
    0x005B_D37C,
    0x005B_D384,
];
pub const R619FX_4FC9D8_INI_SECTION: &[u8] = b"Language\0";
pub const R619FX_4FC9D8_INI_KEY: &[u8] = b"NFS4\0";
pub const R619FX_4FC9D8_INI_DEFAULT: &[u8] = b"english\0";
/// `dword_8287B8` per dump: 0 (english) in 7/7 dumps.
pub const R619FX_4FC9D8_DUMP_RESULT: [u32; 7] = [0; 7];

/// `sub_4FC9D8` @ 0x004FC9D8.
///
/// `sub_566A14(16, "NFS4", "Language", buf, "english")` reads the INI value,
/// `sub_566AAC` lowercases it, then the 6-entry `strcmp_` loop finds the first
/// exact match.  `strcmp_` (0x54A970) is case-sensitive, so the lowercasing
/// step is part of the contract.  No match stores 0 (`english`).
pub fn r619fx_4fc9d8(mut read_ini: impl FnMut(&mut [u8; 16])) -> u32 {
    let mut buf = [0u8; 16];
    read_ini(&mut buf);
    for b in buf.iter_mut() {
        *b = b.to_ascii_lowercase();
    }
    let len = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    for (i, lang) in R619FX_4FC9D8_LANGS.iter().enumerate() {
        if &buf[..len] == *lang {
            return i as u32;
        }
    }
    0
}

// ===========================================================================
// 0x00500860 -- 85 B: f32(x) = 12.0 - x * 4.0, with mode override x = 1.0.
// ===========================================================================

/// `dword_7C4BEC` per dump: 0 in 7/7.
pub const R619FX_500860_DUMP_7C4BEC: [u32; 7] = [0; 7];
/// `dword_7C4BF4` per dump: 0 in 7/7.
pub const R619FX_500860_DUMP_7C4BF4: [u32; 7] = [0; 7];
/// `flt_59BC94` = 4.0f32 (0x40800000) in 7/7 dumps.
pub const R619FX_500860_SCALE_BITS: u32 = 0x4080_0000;
/// `flt_59BC98` = 12.0f32 (0x41400000) in 7/7 dumps.
pub const R619FX_500860_BIAS_BITS: u32 = 0x4140_0000;
/// 1.0f32 written to `*a1` on the override path.
pub const R619FX_500860_OVERRIDE_BITS: u32 = 0x3F80_0000;

/// `sub_500860` @ 0x00500860 (`eax=a1: *mut f32`, returns f32 in st0).
///
/// If `7C4BEC > 1 || 7C4BF4 == 1 || 7C4BF4 == 2`, writes `1.0` to `*a1`.
/// Always returns `12.0 - *a1 * 4.0` (x87 f32 rounding).  All dumps are in the
/// non-override state (`7C4BEC = 7C4BF4 = 0`).
pub fn r619fx_500860(x: &mut f32, mode_a: i32, mode_b: i32) -> f32 {
    if mode_a > 1 || mode_b == 1 || mode_b == 2 {
        *x = f32::from_bits(R619FX_500860_OVERRIDE_BITS);
    }
    let bias = f32::from_bits(R619FX_500860_BIAS_BITS);
    let scale = f32::from_bits(R619FX_500860_SCALE_BITS);
    bias - *x * scale
}

// ===========================================================================
// 0x00514810 -- 85 B: reject names with leading/trailing space.
// ===========================================================================

/// `off_5BEF04`: message pointer 0x59E662 ("Leading and trailing spaces are
/// not allowed") followed by handler pointers 0x518B40, 0x517AA0, ...
pub const R619FX_514810_ARG: u32 = 0x005B_EF04;
pub const R619FX_514810_LEN: i32 = 384;
pub const R619FX_514810_DUMP_ARG_WORDS: [u32; 8] = [
    0x0059_E662,
    0x0051_8B40,
    0x0051_7AA0,
    0x0051_7B30,
    0x0051_7BA0,
    0x0051_7C50,
    0x0051_7CE0,
    0x0051_7D70,
];
pub const R619FX_514810_DUMP_MSG: &[u8] = b"Leading and trailing spaces are not allowed";

/// `sub_514810` @ 0x00514810 (`eax=a1: *const char`).
///
/// Returns 1 when the string has neither a leading nor a trailing space (valid
/// name).  Otherwise it shows the message box via
/// `sub_481E40(1, 0x5BEF04, NULL, 384, 0)` and returns 0.
pub fn r619fx_514810(s: &[u8], mut dialog: impl FnMut(i32, u32, u32, i32, i32) -> i32) -> i32 {
    let first = *s.first().unwrap_or(&0);
    let last = *s.last().unwrap_or(&0);
    if first != b' ' && last != b' ' {
        return 1;
    }
    dialog(1, R619FX_514810_ARG, 0, R619FX_514810_LEN, 0);
    0
}

// ===========================================================================
// 0x005180A0 -- 85 B: one-shot release of global 0x85368C.
// ===========================================================================

pub const R619FX_5180A0_DUMP_85368C: [u32; 7] = [0; 7];
pub const R619FX_5180A0_DUMP_825FA0: [u32; 7] = [0; 7];
pub const R619FX_5180A0_DUMP_82604C: [u32; 7] = [0; 7];

/// `sub_5180A0` @ 0x005180A0 (`eax=a1`).
///
/// If `dword_85368C == 0` returns `a1` unchanged.  Otherwise it calls
/// `dword_825FA0()`; when that returns 0 it calls `dword_82604C()`; clears
/// `dword_85368C = 0`; and if `*(u32*)(a1 + 0x54) != 0` tail-calls that
/// callback fastcall `(a1, 0)` and returns its result, else returns `a1`.
/// In all seven dumps the global and both pointers are 0 (idle state).
pub fn r619fx_5180a0(
    a1: u32,
    armed: &mut u32,
    mut query: impl FnMut() -> u32,
    mut recover: impl FnMut() -> u32,
    callback: u32,
    mut invoke: impl FnMut(u32, u32, u32) -> u32,
) -> u32 {
    let mut result = a1;
    if *armed != 0 {
        if query() == 0 {
            recover();
        }
        *armed = 0;
        result = a1;
        if callback != 0 {
            result = invoke(callback, a1, 0);
        }
    }
    result
}

// ===========================================================================
// 0x00566998 -- 85 B: turn the module path into an .ini path / nfs4.ini.
// ===========================================================================

/// Immediate `0x00696E69` written after the dot: bytes `69 6E 69 00` = "ini\0".
pub const R619FX_566998_INI_IMM: u32 = 0x0069_6E69;
/// `byte_59A704` = "nfs4.ini\0" in 7/7 dumps (fallback basename).
pub const R619FX_566998_FALLBACK: &[u8] = b"nfs4.ini\0";
/// Import slot `[0x58F580]` (GetModuleFileNameA) per dump.
pub const R619FX_566998_DUMP_IMPORT_PTR: [u32; 7] = [
    0x761A_10D0,
    0x761A_10D0,
    0x761A_10D0,
    0x761A_10D0,
    0x761A_10D0,
    0x7673_10D0,
    0x7673_10D0,
];
/// `byte_825710` module path after the call, per dump.
pub const R619FX_566998_DUMP_PATHS: [&[u8]; 7] = [
    b"D:\\GitHub\\nfs4\\build\\game_test\\nfs4.ini",
    b"D:\\GitHub\\nfs4\\build\\game_test\\nfs4.ini",
    b"D:\\GitHub\\nfs4\\build\\game_test\\nfs4.ini",
    b"D:\\GitHub\\nfs4\\build\\game_test\\nfs4.ini",
    b"D:\\GitHub\\nfs4\\build\\game_test\\nfs4.ini",
    b"D:\\GitHub\\nfs4\\target\\tmp\\retail594_A\\nfs4.ini",
    b"D:\\GitHub\\nfs4\\target\\tmp\\retail595_C\\nfs4.ini",
];

/// `sub_566998` @ 0x00566998.
///
/// Calls `GetModuleFileNameA(0, buf, 0x104)`; scans backwards for a dot before
/// the first backslash.  On a dot it writes the immediate "ini\0" at the dot+1
/// position and calls `sub_566958(buf)` (file exists and is not a directory):
/// if that succeeds the function returns `true`.  Otherwise it rewinds to the
/// start of the basename (after the last `\`) and copies "nfs4.ini\0" there
/// via `sub_566A7C`, returning `false`.  No dot also copies the fallback.
pub fn r619fx_566998(buf: &mut [u8], len: usize, mut exists: impl FnMut(&[u8]) -> bool) -> bool {
    let mut i = len;
    loop {
        if i == 0 {
            break;
        }
        let c = buf[i - 1];
        if c == b'.' {
            buf[i..i + 4].copy_from_slice(&R619FX_566998_INI_IMM.to_le_bytes());
            if exists(r619fx_cstr(buf)) {
                return true;
            }
            while i > 0 && buf[i - 1] != b'\\' {
                i -= 1;
            }
            break;
        }
        if c == b'\\' {
            break;
        }
        i -= 1;
    }
    buf[i..i + R619FX_566998_FALLBACK.len()].copy_from_slice(R619FX_566998_FALLBACK);
    false
}

// ===========================================================================
// 0x0041CC80 -- 86 B: clamp (a1 + 1) into 0..=15 and return 1 << (15 - v).
// ===========================================================================

/// Selected `(a1, result)` pairs, including both clamp edges.
pub const R619FX_41CC80_TABLE: [(i32, i32); 8] = [
    (-5, 32768),
    (-1, 32768),
    (0, 16384),
    (7, 128),
    (13, 2),
    (14, 1),
    (15, 1),
    (100, 1),
];

/// `sub_41CC80` @ 0x0041CC80 (`eax=a1`).
///
/// `v2 = 8 - (7 - a1)` (= a1+1); `if v2 < 0 { v2 = 0 }`; `if v2 >= 16 { v2 = 15 }`;
/// returns `1 << (15 - v2)`.  It is a 15-bit priority/level mask with clamping
/// at both ends.
pub fn r619fx_41cc80(a1: i32) -> i32 {
    let mut v2 = 8i32.wrapping_sub(7i32.wrapping_sub(a1));
    if v2 < 0 {
        v2 = 0;
    }
    if v2 >= 16 {
        v2 = 15;
    }
    1i32.wrapping_shl((15 - v2) as u32)
}

// ===========================================================================
// 0x004534F0 -- 86 B: classify a float into 0/1/2 by f64 thresholds .33/.67.
// ===========================================================================

/// `dbl_593553` = 0.33, bits 0x3FD51EB851EB851F in 7/7 dumps.
pub const R619FX_4534F0_DUMP_T0_BITS: u64 = 0x3FD5_1EB8_51EB_851F;
/// `dbl_59355B` = 0.67, bits 0x3FE570A3D70A3D71 in 7/7 dumps.
pub const R619FX_4534F0_DUMP_T1_BITS: u64 = 0x3FE5_70A3_D70A_3D71;

/// `sub_4534F0` @ 0x004534F0 (`eax=a1`, result of `sub_451C30(a1)` in st0).
///
/// `fcomp qword [0x593553]` / `jae`: returns 0 when `x < 0.33`, else 1 when
/// `x < 0.67`, else 2.  The f32 result is promoted to the f64 thresholds.
pub fn r619fx_4534f0(v: f32) -> i32 {
    let x = v as f64;
    if x < f64::from_bits(R619FX_4534F0_DUMP_T0_BITS) {
        0
    } else if x < f64::from_bits(R619FX_4534F0_DUMP_T1_BITS) {
        1
    } else {
        2
    }
}

// ===========================================================================
// 0x00490FD0 -- 86 B: 70-dword grid cell for the current menu state, or NULL.
// ===========================================================================

pub const R619FX_490FD0_TABLE_BASE: u32 = 0x0068_DB34;
pub const R619FX_490FD0_STRIDE_DWORDS: u32 = 70;
/// `dword_72939C` (current menu record) per dump: 0x68C870 except dialog 0x68C8D0.
pub const R619FX_490FD0_DUMP_72939C: [u32; 7] = [
    0x0068_C870,
    0x0068_C870,
    0x0068_C870,
    0x0068_C870,
    0x0068_C870,
    0x0068_C8D0,
    0x0068_C870,
];
/// `(*(u32*)(ptr+0x16), *(u32*)(ptr+0x18), *(u16*)(ptr+0x1a))` per dump.
pub const R619FX_490FD0_DUMP_FIELDS: [(u32, u32, u16); 7] = [
    (0x0000_0059, 0x0064_0000, 100),
    (0x0000_0059, 0x0064_0000, 100),
    (0x0000_0059, 0x0064_0000, 100),
    (0x0000_0059, 0x0064_0000, 100),
    (0x0000_0059, 0x0064_0000, 100),
    (0x0029_0071, 0x0064_0029, 100),
    (0x0000_0059, 0x0064_0000, 100),
];

/// `sub_490FD0` @ 0x00490FD0.
///
/// If the menu record word at +0x1a equals 100 returns NULL.  Otherwise the
/// index is `70 * (*(i32*)(ptr+0x16) >> 16) + 70 * (*(i32*)(ptr+0x18) >> 16)`
/// (arithmetic shifts), and the result is `&dword_68DB34[index]`.  In all seven
/// dumps the word is 100, so every observed call returns NULL.
pub fn r619fx_490fd0(row_word: u16, field_16: u32, field_18: u32) -> Option<u32> {
    if row_word == 100 {
        return None;
    }
    let a = (field_16 as i32) >> 16;
    let b = (field_18 as i32) >> 16;
    let index = 70i32.wrapping_mul(a).wrapping_add(70i32.wrapping_mul(b));
    Some(R619FX_490FD0_TABLE_BASE.wrapping_add((index as u32).wrapping_mul(4)))
}

// ===========================================================================
// 0x004EC690 -- 86 B: submit a block via dword_9E7FAC and clear the count.
// ===========================================================================

/// `dword_9E7FAC` (submission routine) per dump: nonzero, varies by process.
pub const R619FX_4EC690_DUMP_9E7FAC: [u32; 7] = [
    0x7122_1200,
    0x7347_1200,
    0x7347_1200,
    0x7347_1200,
    0x7347_1200,
    0x7319_1200,
    0x7319_1200,
];

/// `sub_4EC690` @ 0x004EC690 (`eax=v1: *mut u32`, block of 0x8004 bytes).
///
/// If `v1[0] != 0`: `sub_469170(1, 0)`, then cdecl
/// `dword_9E7FAC(trunc(v1[0]/2), v1+1, v1+8193)`, then `v1[0] = 0`.
/// Returns true when the submission path ran.  The original returns `v1`.
pub fn r619fx_4ec690(
    v: &mut [u32],
    mut prepare: impl FnMut(u32, u32),
    mut submit: impl FnMut(i32, &mut [u32], &mut [u32]),
) -> bool {
    if v.is_empty() || v[0] == 0 {
        return false;
    }
    assert!(v.len() >= 8194);
    prepare(1, 0);
    let half = (v[0] as i32) / 2;
    let (left, right) = v[1..].split_at_mut(8192);
    submit(half, left, right);
    v[0] = 0;
    true
}

// ===========================================================================
// 0x0051DA00 -- 86 B: append (a3-1) bytes of a2+1 at 0x85546C + 0x855468.
// ===========================================================================

pub const R619FX_51DA00_DUMP_BASE: [u32; 7] = [0; 7];
pub const R619FX_51DA00_DUMP_CURSOR: [u32; 7] = [0; 7];

/// `sub_51DA00` @ 0x0051DA00 (`eax=a1`, `edx=a2`, `ebx=a3`).
///
/// Copies `a3 - 1` bytes from `a2 + 1` to `*(0x85546C) + *(0x855468)`,
/// advances `dword_855468` by `a3 - 1`, and returns `a3 - 1`.
pub fn r619fx_51da00(base: &mut [u8], cursor: &mut u32, src: &[u8], count: u32) -> i32 {
    let n = count.wrapping_sub(1);
    let n_usize = n as usize;
    let start = *cursor as usize;
    assert!(src.len() >= 1 + n_usize);
    assert!(start + n_usize <= base.len());
    base[start..start + n_usize].copy_from_slice(&src[1..1 + n_usize]);
    *cursor = cursor.wrapping_add(n);
    n as i32
}

// ===========================================================================
// 0x00557650 -- 86 B: find a1 in the 0x20-stride 0x9EC390 table.
// ===========================================================================

/// `dword_5C57A0` (entry count) per dump: 0 in 7/7.
pub const R619FX_557650_DUMP_COUNT: [u32; 7] = [0; 7];
/// First table entry `dword_9EC390[0..8]`: all zero in 7/7 dumps.
pub const R619FX_557650_DUMP_FIRST_ENTRY: [u32; 8] = [0; 8];

/// `sub_557650` @ 0x00557650 (`eax=a1`, `edx=a2`).
///
/// If `dword_5C57A0 <= 0` returns -1.  For each entry `i` (byte offset
/// `0x20*i`): `v4 = dword_9EC394[8*i]`; if `a1 == v4` and
/// `sub_5572A0(v4, ...) != 0` returns `i`.  The call sets `eax=v4`, `edx=a2`
/// and `ebx = dword_9EC390[8*i] + 0x38`; the model passes those to `probe`.
/// Exhausting the count returns -1.  All dumps have count 0 (immediate -1).
pub fn r619fx_557650(
    a1: u32,
    a2: u32,
    count: i32,
    entries: &[[u32; 8]],
    mut probe: impl FnMut(u32, u32, u32) -> bool,
) -> i32 {
    if count <= 0 {
        return -1;
    }
    let mut idx = 0i32;
    let mut off = 0usize;
    loop {
        if off >= entries.len() {
            return -1;
        }
        let v4 = entries[off][1];
        if a1 == v4 && probe(v4, a2, entries[off][0].wrapping_add(0x38)) {
            return idx;
        }
        idx += 1;
        if idx >= count {
            return -1;
        }
        off += 1;
    }
}

// ===========================================================================
// 0x00417D60 -- 87 B: state transition 3 -> next=6, else -> next=1.
// ===========================================================================

pub const R619FX_417D60_STATE_OFF: usize = 0x2AC; // 684
pub const R619FX_417D60_NEXT_OFF: usize = 0x800; // 2048

/// `sub_417D60` @ 0x00417D60 (`eax=a1`).
///
/// Calls `sub_41AFD0(a1)` first.  If `*(u32*)(a1+0x2AC) == 3`, calls
/// `sub_417100(a1)` and writes 6 to `*(u32*)(a1+0x800)`; otherwise calls
/// `sub_448FC0(a1, 6)` and writes 1.  Returns `a1` (modelled as `true` for the
/// state-3 branch).
pub fn r619fx_417d60(
    obj: &mut [u8],
    mut init: impl FnMut(&mut [u8]),
    mut on_state3: impl FnMut(&mut [u8]),
    mut on_other: impl FnMut(&mut [u8], u32),
) -> bool {
    assert!(obj.len() >= 0x804);
    init(obj);
    let state = u32::from_le_bytes(obj[0x2AC..0x2B0].try_into().unwrap());
    if state == 3 {
        on_state3(obj);
        obj[0x800..0x804].copy_from_slice(&6u32.to_le_bytes());
        true
    } else {
        on_other(obj, 6);
        obj[0x800..0x804].copy_from_slice(&1u32.to_le_bytes());
        false
    }
}

// ===========================================================================
// 0x00433890 -- 87 B: class 0/1/2 from squared radius thresholds.
// ===========================================================================

/// `dword_655B94` pointer per dump: 0x655A54 except gstatecheck2 0x655AA4,
/// dialog 0 (NULL, so the float fields are unmapped in that dump).
pub const R619FX_433890_DUMP_655B94: [u32; 7] = [
    0x0065_5A54,
    0x0065_5A54,
    0x0065_5AA4,
    0x0065_5A54,
    0x0065_5A54,
    0,
    0x0065_5A54,
];
/// `(*(f32*)(ptr+0x3c) bits, *(f32*)(ptr+0x40) bits)` per dump; dialog (NULL
/// pointer) is recorded as `[0, 0]`.
pub const R619FX_433890_DUMP_RADII_BITS: [[u32; 2]; 7] = [
    [0x43FA_0000, 0x43FA_0000],
    [0x43FA_0000, 0x43FA_0000],
    [0x4220_0000, 0x42A0_0000],
    [0x43FA_0000, 0x43FA_0000],
    [0x43FA_0000, 0x43FA_0000],
    [0, 0],
    [0x43FA_0000, 0x43FA_0000],
];

/// `sub_433890` @ 0x00433890 (`eax=a1`, float `a2` on the stack at [ebp+0xc]).
///
/// If `*a1 == 1` returns 0.  Otherwise: if `outer^2 < a2` returns 0; else if
/// `inner^2 >= a2` returns 2; else returns 1, where inner = `[ptr+0x3c]`,
/// outer = `[ptr+0x40]`.  The x87 path loads f32, squares in extended precision
/// and compares against f32 `a2`; the model uses f64 for the squares.
pub fn r619fx_433890(first_word: u32, inner_radius: f32, outer_radius: f32, a2: f32) -> i32 {
    if first_word == 1 {
        return 0;
    }
    let outer_sq = (outer_radius as f64) * (outer_radius as f64);
    if outer_sq < a2 as f64 {
        return 0;
    }
    let inner_sq = (inner_radius as f64) * (inner_radius as f64);
    if inner_sq >= a2 as f64 {
        return 2;
    }
    1
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[test]
    fn r619fx_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(R619FX_NAMES.len(), 14);
        assert_eq!(R619FX_EAS.len(), 14);
        assert_eq!(R619FX_SIZES.len(), 14);
        assert_eq!(R619FX_CODE_SHA256.len(), 14);
        assert_eq!(R619FX_CODE_FNV64.len(), 14);
        assert_eq!(R619FX_CODE.len(), 14);
        assert_eq!(R619FX_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R619FX_CODE[i].len(),
                R619FX_SIZES[i] as usize,
                "{}",
                R619FX_NAMES[i]
            );
            assert_eq!(
                r619fx_fnv64(R619FX_CODE[i]),
                R619FX_CODE_FNV64[i],
                "{}",
                R619FX_NAMES[i]
            );
            assert_eq!(R619FX_CODE_SHA256[i].len(), 64);
            for &(off, target) in R619FX_DIRECT_CALLS[i] {
                assert_eq!(
                    r619fx_call_target(R619FX_CODE[i], R619FX_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R619FX_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 14);
        assert_eq!(R619FX_SIZES.iter().sum::<u16>(), 1200);
        assert_eq!(R619FX_EAS[0], 0x0049_2630);
        assert_eq!(R619FX_SIZES[0], 85);
        assert_eq!(R619FX_EAS[13], 0x0043_3890);
        assert_eq!(R619FX_SIZES[13], 87);
        assert_eq!(
            R619FX_CODE_SHA256[0],
            "c2f7fb0f4f93bb99ce3450baa639ce9a8b9e31063224d10cf11265be33285def"
        );
        assert_eq!(R619FX_CODE_FNV64[13], 0x7F92_3127_9A98_229F);
    }

    #[test]
    fn r619fx_492630_dump_slots_and_lookup() {
        assert_eq!(R619FX_492630_DUMP_SLOTS[0], [0u32; 20]);
        assert_eq!(R619FX_492630_DUMP_SLOTS[5][0], 0x0068_C870);
        assert_eq!(&R619FX_492630_DUMP_SLOTS[5][1..], &[0u32; 19]);
        assert_eq!(R619FX_492630_DUMP_MENU_COUNT, [9, 9, 9, 9, 9, 47, 9]);
        // cmp dword [eax],0 at +0x18; store [edx*4+0x7293a0] at +0x3C.
        assert_eq!(&R619FX_CODE[0][0x18..0x1B], &[0x83, 0x38, 0x00]);
        assert_eq!(
            &R619FX_CODE[0][0x3C..0x43],
            &[0x89, 0x04, 0x95, 0xA0, 0x93, 0x72, 0x00]
        );

        let names: [&[u8]; 4] = [b"a", b"b", b"c", b""];
        let mut slots = [0u32; 20];
        let mut calls = 0usize;
        let mut lookup = |menu: &[u8]| {
            calls += 1;
            assert_eq!(menu, b"present");
            Some(0x0068_C870)
        };
        let r = r619fx_492630(&names, b"present", &mut lookup, &mut slots, |s| {
            s[1] = 7;
            42
        });
        assert_eq!(r, 42);
        assert_eq!(calls, 3);
        assert_eq!(slots[0], 0x0068_C870);
        assert_eq!(slots[1], 7);
        assert_eq!(slots[2], 0x0068_C870);
        assert_eq!(slots[3], 0);

        let mut slots2 = [9u32; 20];
        let mut none = |_: &[u8]| None;
        let r2 = r619fx_492630(&names, b"missing", &mut none, &mut slots2, |_| 5);
        assert_eq!(r2, 5);
        assert_eq!(slots2, [9u32; 20]);
    }

    #[test]
    fn r619fx_4fc9d8_dump_languages_and_ini_lookup() {
        assert_eq!(
            R619FX_4FC9D8_LANGS,
            [
                b"english".as_slice(),
                b"german".as_slice(),
                b"french".as_slice(),
                b"spanish".as_slice(),
                b"italian".as_slice(),
                b"swedish".as_slice(),
            ]
        );
        assert_eq!(
            R619FX_4FC9D8_DUMP_LANG_PTRS,
            [
                0x005B_D35C,
                0x005B_D364,
                0x005B_D36C,
                0x005B_D374,
                0x005B_D37C,
                0x005B_D384
            ]
        );
        assert_eq!(R619FX_4FC9D8_INI_SECTION, b"Language\0");
        assert_eq!(R619FX_4FC9D8_INI_KEY, b"NFS4\0");
        assert_eq!(R619FX_4FC9D8_INI_DEFAULT, b"english\0");
        assert_eq!(R619FX_4FC9D8_DUMP_RESULT, [0; 7]);
        // cmp esi,6 at +0x3E; store [0x8287b8],esi at +0x45.
        assert_eq!(&R619FX_CODE[1][0x3E..0x41], &[0x83, 0xFE, 0x06]);
        assert_eq!(
            &R619FX_CODE[1][0x45..0x4B],
            &[0x89, 0x35, 0xB8, 0x87, 0x82, 0x00]
        );

        let cases: [(&[u8], u32); 6] = [
            (b"english\0", 0),
            (b"German\0", 1),
            (b"FRENCH\0", 2),
            (b"swedish\0", 5),
            (b"dutch\0", 0),
            (b"german \0", 0),
        ];
        for (raw, want) in cases {
            let got = r619fx_4fc9d8(|buf| {
                buf.copy_from_slice(&[0u8; 16]);
                buf[..raw.len()].copy_from_slice(raw);
            });
            assert_eq!(got, want, "raw={:?}", raw);
        }
    }

    #[test]
    fn r619fx_500860_dump_float_bias_scale_and_override() {
        assert_eq!(R619FX_500860_DUMP_7C4BEC, [0; 7]);
        assert_eq!(R619FX_500860_DUMP_7C4BF4, [0; 7]);
        assert_eq!(R619FX_500860_BIAS_BITS, 0x4140_0000);
        assert_eq!(R619FX_500860_SCALE_BITS, 0x4080_0000);
        assert_eq!(R619FX_500860_OVERRIDE_BITS, 0x3F80_0000);
        // store 1.0 at +0x2C; fmul [0x59bc94] at +0x37; fsubr [0x59bc98] at +0x3D.
        assert_eq!(
            &R619FX_CODE[2][0x2C..0x32],
            &[0xC7, 0x00, 0x00, 0x00, 0x80, 0x3F]
        );
        assert_eq!(
            &R619FX_CODE[2][0x37..0x3D],
            &[0xD8, 0x0D, 0x94, 0xBC, 0x59, 0x00]
        );
        assert_eq!(
            &R619FX_CODE[2][0x3D..0x43],
            &[0xD8, 0x2D, 0x98, 0xBC, 0x59, 0x00]
        );

        let mut x = 0.25f32;
        let y = r619fx_500860(&mut x, 0, 0);
        assert_eq!(x, 0.25);
        assert!((y - 11.0).abs() < 1e-6);
        for (a, b) in [(2, 0), (0, 1), (0, 2), (3, 2)] {
            let mut x = 0.25f32;
            let y = r619fx_500860(&mut x, a, b);
            assert_eq!(x, 1.0);
            assert!((y - 8.0).abs() < 1e-6);
        }
        let mut x = 0.25f32;
        let y = r619fx_500860(&mut x, 1, 3);
        assert_eq!(x, 0.25);
        assert!((y - 11.0).abs() < 1e-6);
        let mut x = -2.5f32;
        let y = r619fx_500860(&mut x, 0, 0);
        assert!((y - 22.0).abs() < 1e-6);
    }

    #[test]
    fn r619fx_514810_dump_space_guard_and_dialog_args() {
        assert_eq!(R619FX_514810_ARG, 0x005B_EF04);
        assert_eq!(R619FX_514810_LEN, 384);
        assert_eq!(
            R619FX_514810_DUMP_ARG_WORDS,
            [
                0x0059_E662,
                0x0051_8B40,
                0x0051_7AA0,
                0x0051_7B30,
                0x0051_7BA0,
                0x0051_7C50,
                0x0051_7CE0,
                0x0051_7D70
            ]
        );
        assert_eq!(
            R619FX_514810_DUMP_MSG,
            b"Leading and trailing spaces are not allowed"
        );
        // mov ebx,0x180 at +0x2E; mov edx,0x5bef04 at +0x33; mov eax,1 at +0x38.
        assert_eq!(&R619FX_CODE[3][0x2E..0x33], &[0xBB, 0x80, 0x01, 0x00, 0x00]);
        assert_eq!(&R619FX_CODE[3][0x33..0x38], &[0xBA, 0x04, 0xEF, 0x5B, 0x00]);
        assert_eq!(&R619FX_CODE[3][0x38..0x3D], &[0xB8, 0x01, 0x00, 0x00, 0x00]);

        let calls = Cell::new(0usize);
        let mut dialog = |a1: i32, a2: u32, a3: u32, a4: i32, a5: i32| {
            calls.set(calls.get() + 1);
            assert_eq!((a1, a2, a3, a4, a5), (1, 0x005B_EF04, 0, 384, 0));
            7
        };
        assert_eq!(r619fx_514810(b" ok", &mut dialog), 0);
        assert_eq!(r619fx_514810(b"ok ", &mut dialog), 0);
        assert_eq!(calls.get(), 2);
        assert_eq!(r619fx_514810(b"ok", &mut dialog), 1);
        assert_eq!(r619fx_514810(b"a b", &mut dialog), 1);
        assert_eq!(r619fx_514810(b"", &mut dialog), 1);
        assert_eq!(calls.get(), 2);
    }

    #[test]
    fn r619fx_5180a0_dump_idle_state_and_release_callback() {
        assert_eq!(R619FX_5180A0_DUMP_85368C, [0; 7]);
        assert_eq!(R619FX_5180A0_DUMP_825FA0, [0; 7]);
        assert_eq!(R619FX_5180A0_DUMP_82604C, [0; 7]);
        // cmp [0x85368c],0 at +0x11; call [0x825fa0] +0x1A; call [0x82604c] +0x29.
        assert_eq!(
            &R619FX_CODE[4][0x11..0x18],
            &[0x83, 0x3D, 0x8C, 0x36, 0x85, 0x00, 0x00]
        );
        assert_eq!(
            &R619FX_CODE[4][0x1A..0x20],
            &[0xFF, 0x15, 0xA0, 0x5F, 0x82, 0x00]
        );
        assert_eq!(
            &R619FX_CODE[4][0x29..0x2F],
            &[0xFF, 0x15, 0x4C, 0x60, 0x82, 0x00]
        );
        assert_eq!(
            &R619FX_CODE[4][0x34..0x3A],
            &[0x89, 0x35, 0x8C, 0x36, 0x85, 0x00]
        );
        assert_eq!(&R619FX_CODE[4][0x3D..0x41], &[0x83, 0x78, 0x54, 0x00]);
        assert_eq!(&R619FX_CODE[4][0x4B..0x4E], &[0xFF, 0x51, 0x54]);

        let mut armed = 1u32;
        let mut q = 0usize;
        let mut rec = 0usize;
        let mut inv = 0usize;
        let r = r619fx_5180a0(
            0x1000,
            &mut armed,
            || {
                q += 1;
                0
            },
            || {
                rec += 1;
                1
            },
            0xCAFE,
            |cb, a1, a2| {
                inv += 1;
                assert_eq!((cb, a1, a2), (0xCAFE, 0x1000, 0));
                0x55
            },
        );
        assert_eq!(r, 0x55);
        assert_eq!(armed, 0);
        assert_eq!((q, rec, inv), (1, 1, 1));

        let mut armed = 1u32;
        let mut rec = 0usize;
        let r = r619fx_5180a0(
            7,
            &mut armed,
            || 3,
            || {
                rec += 1;
                0
            },
            0,
            |_, _, _| 9,
        );
        assert_eq!(r, 7);
        assert_eq!(armed, 0);
        assert_eq!(rec, 0);

        let mut armed = 0u32;
        let any = Cell::new(0usize);
        let r = r619fx_5180a0(
            7,
            &mut armed,
            || {
                any.set(any.get() + 1);
                0
            },
            || {
                any.set(any.get() + 1);
                0
            },
            0xCAFE,
            |_, _, _| {
                any.set(any.get() + 1);
                9
            },
        );
        assert_eq!(r, 7);
        assert_eq!(any.get(), 0);
    }

    #[test]
    fn r619fx_566998_dump_module_paths_and_ini_fallback() {
        assert_eq!(
            R619FX_566998_DUMP_IMPORT_PTR,
            [
                0x761A_10D0,
                0x761A_10D0,
                0x761A_10D0,
                0x761A_10D0,
                0x761A_10D0,
                0x7673_10D0,
                0x7673_10D0
            ]
        );
        assert_eq!(
            R619FX_566998_DUMP_PATHS[0],
            b"D:\\GitHub\\nfs4\\build\\game_test\\nfs4.ini"
        );
        assert_eq!(
            R619FX_566998_DUMP_PATHS[5],
            b"D:\\GitHub\\nfs4\\target\\tmp\\retail594_A\\nfs4.ini"
        );
        assert_eq!(R619FX_566998_FALLBACK, b"nfs4.ini\0");
        assert_eq!(R619FX_566998_INI_IMM.to_le_bytes(), *b"ini\0");
        // mov edi,0x825710 at +1; push 0x104 at +6; mov [edi],0x696e69 at +0x2B.
        assert_eq!(&R619FX_CODE[5][0x01..0x06], &[0xBF, 0x10, 0x57, 0x82, 0x00]);
        assert_eq!(&R619FX_CODE[5][0x06..0x0B], &[0x68, 0x04, 0x01, 0x00, 0x00]);
        assert_eq!(
            &R619FX_CODE[5][0x2B..0x31],
            &[0xC7, 0x07, 0x69, 0x6E, 0x69, 0x00]
        );
        assert_eq!(&R619FX_CODE[5][0x49..0x4E], &[0xBE, 0x04, 0xA7, 0x59, 0x00]);

        let mut buf = [0u8; 0x104];
        let put = |buf: &mut [u8; 0x104], path: &[u8]| -> usize {
            buf[..path.len()].copy_from_slice(path);
            buf[path.len()] = 0;
            path.len()
        };

        // Existing exe: extension becomes "ini", exists() sees that path, returns true.
        let p = b"C:\\game\\other.exe";
        let n = put(&mut buf, p);
        let mut seen = Vec::new();
        let r = r619fx_566998(&mut buf, n, |path| {
            seen.push(path.to_vec());
            path == b"C:\\game\\other.ini"
        });
        assert!(r);
        assert_eq!(&buf[..n], b"C:\\game\\other.ini");
        assert_eq!(seen, vec![b"C:\\game\\other.ini".to_vec()]);

        // Missing exe: falls back to nfs4.ini in the same directory.
        let n = put(&mut buf, p);
        let r = r619fx_566998(&mut buf, n, |_| false);
        assert!(!r);
        assert_eq!(r619fx_cstr(&buf), b"C:\\game\\nfs4.ini");

        // No extension: fallback directly, exists() is never consulted.
        let p2 = b"C:\\a.b\\other";
        let n = put(&mut buf, p2);
        let mut exists_calls = 0usize;
        let r = r619fx_566998(&mut buf, n, |_| {
            exists_calls += 1;
            true
        });
        assert!(!r);
        assert_eq!(exists_calls, 0);
        assert_eq!(r619fx_cstr(&buf), b"C:\\a.b\\nfs4.ini");

        // No directory component: basename is replaced at offset 0.
        let p3 = b"other.exe";
        let n = put(&mut buf, p3);
        let r = r619fx_566998(&mut buf, n, |_| false);
        assert!(!r);
        assert_eq!(r619fx_cstr(&buf), b"nfs4.ini");

        // Dump path already ends in nfs4.ini: dot+ini rewrite is idempotent.
        let n = put(&mut buf, R619FX_566998_DUMP_PATHS[0]);
        let r = r619fx_566998(&mut buf, n, |path| path == R619FX_566998_DUMP_PATHS[0]);
        assert!(r);
        assert_eq!(r619fx_cstr(&buf), R619FX_566998_DUMP_PATHS[0]);
    }

    #[test]
    fn r619fx_41cc80_clamp_table_and_immediates() {
        assert_eq!(R619FX_41CC80_TABLE.len(), 8);
        for (a, expect) in R619FX_41CC80_TABLE {
            assert_eq!(r619fx_41cc80(a), expect, "a1={}", a);
        }
        for a in -10..=30i32 {
            let v2 = a + 1;
            let expect = if v2 < 0 {
                32768
            } else if v2 >= 16 {
                1
            } else {
                1 << (15 - v2)
            };
            assert_eq!(r619fx_41cc80(a), expect, "a1={}", a);
        }
        // cmp [ebp-8],0 at +0x26; cmp [ebp-8],0x10 at +0x31; mov [ebp-8],0xf at +0x37.
        assert_eq!(&R619FX_CODE[6][0x26..0x2A], &[0x83, 0x7D, 0xF8, 0x00]);
        assert_eq!(&R619FX_CODE[6][0x31..0x35], &[0x83, 0x7D, 0xF8, 0x10]);
        assert_eq!(
            &R619FX_CODE[6][0x37..0x3E],
            &[0xC7, 0x45, 0xF8, 0x0F, 0x00, 0x00, 0x00]
        );
        assert_eq!(&R619FX_CODE[6][0x3E..0x43], &[0xB8, 0x0F, 0x00, 0x00, 0x00]);
    }

    #[test]
    fn r619fx_4534f0_dump_threshold_bits_and_boundaries() {
        assert_eq!(R619FX_4534F0_DUMP_T0_BITS, 0x3FD5_1EB8_51EB_851F);
        assert_eq!(R619FX_4534F0_DUMP_T1_BITS, 0x3FE5_70A3_D70A_3D71);
        assert_eq!(f64::from_bits(R619FX_4534F0_DUMP_T0_BITS), 0.33);
        assert_eq!(f64::from_bits(R619FX_4534F0_DUMP_T1_BITS), 0.67);
        // fcomp qword [0x593553] at +0x18; fcomp qword [0x59355b] at +0x2D.
        assert_eq!(
            &R619FX_CODE[7][0x18..0x1E],
            &[0xDC, 0x1D, 0x53, 0x35, 0x59, 0x00]
        );
        assert_eq!(
            &R619FX_CODE[7][0x2D..0x33],
            &[0xDC, 0x1D, 0x5B, 0x35, 0x59, 0x00]
        );

        assert_eq!(r619fx_4534f0(0.0), 0);
        assert_eq!(r619fx_4534f0(0.32999998f32), 0);
        assert_eq!(r619fx_4534f0(0.33f32), 1);
        assert_eq!(r619fx_4534f0(0.5), 1);
        assert_eq!(r619fx_4534f0(0.66999996f32), 1);
        assert_eq!(r619fx_4534f0(0.67f32), 2);
        assert_eq!(r619fx_4534f0(1.0), 2);
        assert_eq!(r619fx_4534f0(f32::NAN), 2);
        assert_eq!(r619fx_4534f0(f32::NEG_INFINITY), 0);
        assert_eq!(r619fx_4534f0(f32::INFINITY), 2);
    }

    #[test]
    fn r619fx_490fd0_dump_menu_state_and_index_formula() {
        assert_eq!(
            R619FX_490FD0_DUMP_72939C,
            [
                0x0068_C870,
                0x0068_C870,
                0x0068_C870,
                0x0068_C870,
                0x0068_C870,
                0x0068_C8D0,
                0x0068_C870
            ]
        );
        for (i, &(f16, f18, word)) in R619FX_490FD0_DUMP_FIELDS.iter().enumerate() {
            assert_eq!(word, 100, "dump {}", i);
            assert_eq!(r619fx_490fd0(word, f16, f18), None);
        }
        assert_eq!(
            R619FX_490FD0_DUMP_FIELDS[0],
            (0x0000_0059, 0x0064_0000, 100)
        );
        assert_eq!(
            R619FX_490FD0_DUMP_FIELDS[5],
            (0x0029_0071, 0x0064_0029, 100)
        );
        // cmp word [ecx+0x1a],0x64 at +0x0C; sar edx,0x10 at +0x1D; mov ebx,0x68db34 at +0x2C.
        assert_eq!(&R619FX_CODE[8][0x0C..0x11], &[0x66, 0x83, 0x79, 0x1A, 0x64]);
        assert_eq!(&R619FX_CODE[8][0x1D..0x20], &[0xC1, 0xFA, 0x10]);
        assert_eq!(&R619FX_CODE[8][0x2C..0x31], &[0xBB, 0x34, 0xDB, 0x68, 0x00]);

        assert_eq!(
            r619fx_490fd0(0, 0x0002_0000, 0x0003_0000),
            Some(0x0068_DB34 + 4 * 350)
        );
        assert_eq!(
            r619fx_490fd0(0, 0xFFFF_0000, 0),
            Some(0x0068_DB34u32.wrapping_sub(280))
        );
        assert_eq!(
            r619fx_490fd0(99, 0x0001_0000, 0x0001_0000),
            Some(0x0068_DB34 + 4 * 140)
        );
    }

    #[test]
    fn r619fx_4ec690_dump_submit_pointer_and_truncated_half() {
        assert_eq!(
            R619FX_4EC690_DUMP_9E7FAC,
            [
                0x7122_1200,
                0x7347_1200,
                0x7347_1200,
                0x7347_1200,
                0x7347_1200,
                0x7319_1200,
                0x7319_1200
            ]
        );
        // mov eax,1 / xor edx,edx at +0x13; call [0x9e7fac] at +0x41; sar eax,1 at +0x3E.
        assert_eq!(
            &R619FX_CODE[9][0x13..0x1A],
            &[0xB8, 0x01, 0x00, 0x00, 0x00, 0x31, 0xD2]
        );
        assert_eq!(
            &R619FX_CODE[9][0x41..0x47],
            &[0xFF, 0x15, 0xAC, 0x7F, 0x9E, 0x00]
        );
        assert_eq!(&R619FX_CODE[9][0x3E..0x40], &[0xD1, 0xF8]);
        assert_eq!(&R619FX_CODE[9][0x22..0x27], &[0x05, 0x04, 0x80, 0x00, 0x00]);

        let mut v = vec![0u32; 8194];
        let prepared = Cell::new(0usize);
        let got_half = Cell::new(0i32);
        let mut prep = |a: u32, b: u32| {
            prepared.set(prepared.get() + 1);
            assert_eq!((a, b), (1, 0));
        };
        let mut submit = |half: i32, left: &mut [u32], right: &mut [u32]| {
            got_half.set(half);
            assert_eq!(left.len(), 8192);
            left[0] = 0xAA;
            right[0] = 0xBB;
        };
        assert!(!r619fx_4ec690(&mut v, &mut prep, &mut submit));
        assert_eq!(prepared.get(), 0);

        v[0] = 7; // trunc(7 / 2) = 3
        assert!(r619fx_4ec690(&mut v, &mut prep, &mut submit));
        assert_eq!(prepared.get(), 1);
        assert_eq!(got_half.get(), 3);
        assert_eq!(v[0], 0);
        assert_eq!(v[1], 0xAA);
        assert_eq!(v[8193], 0xBB);

        v[0] = (-7i32) as u32; // trunc(-7 / 2) = -3
        assert!(r619fx_4ec690(&mut v, &mut prep, &mut submit));
        assert_eq!(prepared.get(), 2);
        assert_eq!(got_half.get(), -3);
        assert_eq!(v[0], 0);
    }

    #[test]
    fn r619fx_51da00_dump_globals_and_copy_cursor() {
        assert_eq!(R619FX_51DA00_DUMP_BASE, [0; 7]);
        assert_eq!(R619FX_51DA00_DUMP_CURSOR, [0; 7]);
        // mov eax,[0x85546c] at +0x1F; mov edi,[0x855468] at +0x24; store at +0x49.
        assert_eq!(
            &R619FX_CODE[10][0x1F..0x24],
            &[0xA1, 0x6C, 0x54, 0x85, 0x00]
        );
        assert_eq!(
            &R619FX_CODE[10][0x24..0x2A],
            &[0x8B, 0x3D, 0x68, 0x54, 0x85, 0x00]
        );
        assert_eq!(
            &R619FX_CODE[10][0x49..0x4F],
            &[0x89, 0x15, 0x68, 0x54, 0x85, 0x00]
        );

        let mut base = [0u8; 32];
        let mut cursor = 2u32;
        let r = r619fx_51da00(&mut base, &mut cursor, b"Xhello", 6);
        assert_eq!(r, 5);
        assert_eq!(cursor, 7);
        assert_eq!(&base[2..7], b"hello");

        let r = r619fx_51da00(&mut base, &mut cursor, b"!Z", 1);
        assert_eq!(r, 0);
        assert_eq!(cursor, 7);

        let r = r619fx_51da00(&mut base, &mut cursor, b"ABCDE", 4);
        assert_eq!(r, 3);
        assert_eq!(cursor, 10);
        assert_eq!(&base[7..10], b"BCD");
    }

    #[test]
    fn r619fx_557650_dump_count_zero_and_probe_walk() {
        assert_eq!(R619FX_557650_DUMP_COUNT, [0; 7]);
        assert_eq!(R619FX_557650_DUMP_FIRST_ENTRY, [0; 8]);
        // mov edx,[0x5c57a0] at +0x09; add ecx,0x20 at +0x28; add ebx,0x38 at +0x42.
        assert_eq!(
            &R619FX_CODE[11][0x09..0x0F],
            &[0x8B, 0x15, 0xA0, 0x57, 0x5C, 0x00]
        );
        assert_eq!(&R619FX_CODE[11][0x28..0x2B], &[0x83, 0xC1, 0x20]);
        assert_eq!(&R619FX_CODE[11][0x42..0x45], &[0x83, 0xC3, 0x38]);

        let entries = [
            [0x1000, 11, 0, 0, 0, 0, 0, 0],
            [0x2000, 22, 0, 0, 0, 0, 0, 0],
            [0x3000, 33, 0, 0, 0, 0, 0, 0],
        ];
        let mut calls = 0usize;
        let mut probe = |v4: u32, a2: u32, ctx: u32| {
            calls += 1;
            assert_eq!((v4, a2, ctx), (22, 0xDEAD, 0x2038));
            true
        };
        assert_eq!(r619fx_557650(22, 0xDEAD, 3, &entries, &mut probe), 1);
        assert_eq!(calls, 1);

        let mut no = |_: u32, _: u32, _: u32| false;
        assert_eq!(r619fx_557650(22, 0, 3, &entries, &mut no), -1);
        assert_eq!(r619fx_557650(11, 0, 1, &entries, &mut no), -1);
        assert_eq!(r619fx_557650(11, 0, 1, &entries, |_, _, _| true), 0);

        let mut none = |_: u32, _: u32, _: u32| panic!("must not probe");
        assert_eq!(r619fx_557650(22, 0, 0, &entries, &mut none), -1);
        assert_eq!(r619fx_557650(22, 0, -1, &entries, &mut none), -1);
    }

    #[test]
    fn r619fx_417d60_dump_offsets_and_two_branches() {
        assert_eq!(R619FX_417D60_STATE_OFF, 684);
        assert_eq!(R619FX_417D60_NEXT_OFF, 2048);
        assert_eq!(
            &R619FX_CODE[12][0x15..0x1C],
            &[0x83, 0xB8, 0xAC, 0x02, 0x00, 0x00, 0x03]
        );
        assert_eq!(
            &R619FX_CODE[12][0x29..0x33],
            &[0xC7, 0x80, 0x00, 0x08, 0x00, 0x00, 0x06, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R619FX_CODE[12][0x48..0x52],
            &[0xC7, 0x80, 0x00, 0x08, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00]
        );

        let mut obj = vec![0u8; 0x804];
        obj[0x2AC..0x2B0].copy_from_slice(&3u32.to_le_bytes());
        let log = RefCell::new(Vec::<&str>::new());
        let is_three = r619fx_417d60(
            &mut obj,
            |_| log.borrow_mut().push("init"),
            |o| {
                assert_eq!(u32::from_le_bytes(o[0x2AC..0x2B0].try_into().unwrap()), 3);
                log.borrow_mut().push("three");
            },
            |_, _| log.borrow_mut().push("other"),
        );
        assert!(is_three);
        assert_eq!(*log.borrow(), vec!["init", "three"]);
        assert_eq!(u32::from_le_bytes(obj[0x800..0x804].try_into().unwrap()), 6);

        obj[0x2AC..0x2B0].copy_from_slice(&2u32.to_le_bytes());
        log.borrow_mut().clear();
        let mut seen_arg = 0u32;
        let is_three = r619fx_417d60(
            &mut obj,
            |_| log.borrow_mut().push("init"),
            |_| log.borrow_mut().push("three"),
            |_, a2| {
                seen_arg = a2;
                log.borrow_mut().push("other");
            },
        );
        assert!(!is_three);
        assert_eq!(seen_arg, 6);
        assert_eq!(*log.borrow(), vec!["init", "other"]);
        assert_eq!(u32::from_le_bytes(obj[0x800..0x804].try_into().unwrap()), 1);
    }

    #[test]
    fn r619fx_433890_dump_radius_squares_and_classes() {
        assert_eq!(
            R619FX_433890_DUMP_655B94,
            [
                0x0065_5A54,
                0x0065_5A54,
                0x0065_5AA4,
                0x0065_5A54,
                0x0065_5A54,
                0,
                0x0065_5A54
            ]
        );
        assert_eq!(R619FX_433890_DUMP_RADII_BITS[0], [0x43FA_0000, 0x43FA_0000]);
        assert_eq!(R619FX_433890_DUMP_RADII_BITS[2], [0x4220_0000, 0x42A0_0000]);
        assert_eq!(R619FX_433890_DUMP_RADII_BITS[5], [0, 0]);
        // fcomp [ebp+0xc] at +0x21 and +0x37; ret 4 at +0x54.
        assert_eq!(&R619FX_CODE[13][0x21..0x24], &[0xD8, 0x5D, 0x0C]);
        assert_eq!(&R619FX_CODE[13][0x37..0x3A], &[0xD8, 0x5D, 0x0C]);
        assert_eq!(&R619FX_CODE[13][0x54..0x57], &[0xC2, 0x04, 0x00]);

        let b = |bits: u32| f32::from_bits(bits);
        let (inner, outer) = (b(0x4220_0000), b(0x42A0_0000));
        assert_eq!(inner, 40.0);
        assert_eq!(outer, 80.0);
        assert_eq!(r619fx_433890(1, inner, outer, 0.0), 0);
        assert_eq!(r619fx_433890(0, inner, outer, 100.0), 2);
        assert_eq!(r619fx_433890(0, inner, outer, 1600.0), 2);
        assert_eq!(
            r619fx_433890(0, inner, outer, f32::from_bits(0x44C8_0001)),
            1
        );
        assert_eq!(r619fx_433890(0, inner, outer, 6400.0), 1);
        assert_eq!(
            r619fx_433890(0, inner, outer, f32::from_bits(0x45C8_0001)),
            0
        );

        let (r500, r500b) = (b(0x43FA_0000), b(0x43FA_0000));
        assert_eq!(r500, 500.0);
        assert_eq!(r619fx_433890(0, r500, r500b, 0.0), 2);
        assert_eq!(r619fx_433890(0, r500, r500b, 250000.0), 2);
        assert_eq!(r619fx_433890(0, r500, r500b, 250001.0), 0);
    }
}
