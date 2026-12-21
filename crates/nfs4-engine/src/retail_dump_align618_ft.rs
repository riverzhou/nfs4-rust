//! Round 618 Batch FT -- dump-numeric alignment of 14 functions (77-79 B).
//!
//! Every code byte, direct `call rel32` target and immediate quoted below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! Global/table values quoted in the tests were read through the same kit.
//! No image or perceptual metric is involved.

#![allow(dead_code)]

/// Dump order used by every `R618FT_*` per-dump array.
pub const R618FT_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R618FT_NAMES: [&str; 14] = [
    "sub_47F060",
    "sub_4DF460",
    "sub_4F3350",
    "sub_511690",
    "sub_45ED40",
    "sub_45FCC0",
    "sub_55A9A0",
    "sub_566800",
    "sub_56CBA0",
    "sub_418F10",
    "sub_43DD90",
    "sub_464BF0",
    "sub_47BF30",
    "sub_4A8640",
];

pub const R618FT_EAS: [u32; 14] = [
    0x0047_F060,
    0x004D_F460,
    0x004F_3350,
    0x0051_1690,
    0x0045_ED40,
    0x0045_FCC0,
    0x0055_A9A0,
    0x0056_6800,
    0x0056_CBA0,
    0x0041_8F10,
    0x0043_DD90,
    0x0046_4BF0,
    0x0047_BF30,
    0x004A_8640,
];

pub const R618FT_SIZES: [u16; 14] = [77, 77, 77, 77, 78, 78, 78, 78, 78, 79, 79, 79, 79, 79];

pub const R618FT_CODE_SHA256: [&str; 14] = [
    "69f95219617dcd030dc00decede9e477e581253d979407702c3868f347010eeb",
    "d7d0530f4861326c7b96c5bbcc38cc86581846e90cae09914b261855cf4c10fd",
    "19b0a07ecb1c0eed7c6eaee773c4b7253a49f53ed9ba78aecc54927fff444d0e",
    "9ad37d0f11f19d71c30414667fce72b5a9e83f969e845be68396f2ab8fa5aa1e",
    "ea60b4b2a762ef1c3c19eba678c4fd2b294bdfd99497131c356a197b1ee91bcd",
    "8ef68e19dea216a6914306a4c9e100442e5a8650a032906946bf2e1a117fe2e2",
    "4cf2825d5329f6b9228d1e554aee5250ef91311ec945cd8e13cee7da41c39aba",
    "83bd6796bb94fcb742f09ab7ff2b5eb760dbede2cec6f53b83ec454a96e6e504",
    "802b199cc5b6c97a74badb5fcdbcc0aa0963e0eeef903b356dafbaec5e68ae7c",
    "808d0c1115f91b146ab1bc9e6f99edacc859668539f8d43a581157f7a606413e",
    "b96809cd7e3dbd46f3a6795ea9ab84360564075835d05ed4ca3dadaa8abe2ad5",
    "f95f72b7a02a6c7f80568c6cd59ed785b5ed8eac352a21cb49d69ef4965ef95c",
    "1d662d01f0f8e760617da26dfcc36362ecb4caaf02e0ad52555b0786df61869f",
    "ef69923824fb9da3bfcbe506581dc597de40b63f750c131859bd3d1ef72d2025",
];

pub const R618FT_CODE_FNV64: [u64; 14] = [
    0x6DAC_0B48_EA1B_DF3A,
    0x0386_8F0D_6433_1DD9,
    0xB7C9_1AB6_0134_F46C,
    0x446E_0922_E3CA_0302,
    0xC227_C8B0_3751_B49F,
    0x095C_3B9A_36E9_0DC9,
    0x4770_EA8D_1531_4D1D,
    0xA4E9_E642_261D_0E2E,
    0xD57F_A276_E912_5F87,
    0xD072_9095_0B52_5571,
    0xCDBD_27AE_567E_1C04,
    0x5CE4_601E_DA82_00A7,
    0x3440_5883_8834_B9F3,
    0x7FE4_A278_6BAB_3482,
];

pub const R618FT_CODE: [&[u8]; 14] = [
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xC7, 0x45, 0xFC, 0x44, 0x3D,
        0x5B, 0x00, 0x8B, 0x45, 0xFC, 0x83, 0x38, 0x00, 0x74, 0x2D, 0x8B, 0x55, 0xF8, 0x8B, 0x45,
        0xFC, 0x8B, 0x00, 0xE8, 0xFA, 0x84, 0x0C, 0x00, 0x85, 0xC0, 0x75, 0x13, 0x8B, 0x45, 0xFC,
        0xF6, 0x40, 0x18, 0x02, 0x74, 0x13, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A,
        0xC3, 0x8B, 0x45, 0xFC, 0x83, 0x45, 0xFC, 0x1C, 0xEB, 0xCB, 0x31, 0xC0, 0x89, 0xEC, 0x5D,
        0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x88, 0x45, 0xFC, 0x89, 0x55, 0xF8, 0xA0, 0x97, 0xA8,
        0x81, 0x00, 0x24, 0x0F, 0x3C, 0x03, 0x75, 0x15, 0x31, 0xD2, 0x8A, 0x55, 0xFC, 0x8B, 0x45,
        0xF8, 0x48, 0x39, 0xC2, 0x7D, 0x22, 0x8A, 0x45, 0xFC, 0xFE, 0x45, 0xFC, 0xEB, 0x1A, 0xA0,
        0x97, 0xA8, 0x81, 0x00, 0x24, 0x0F, 0x3C, 0x04, 0x75, 0x0F, 0x31, 0xC0, 0x8A, 0x45, 0xFC,
        0x85, 0xC0, 0x7E, 0x06, 0x8A, 0x45, 0xFC, 0xFE, 0x4D, 0xFC, 0x8A, 0x45, 0xFC, 0x89, 0xEC,
        0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0x3D, 0x50, 0x46, 0x82, 0x00, 0x00, 0x74, 0x3D, 0x83, 0x3D, 0x58,
        0x46, 0x82, 0x00, 0x00, 0x74, 0x34, 0x83, 0x3D, 0x5C, 0x46, 0x82, 0x00, 0x00, 0x74, 0x2B,
        0x83, 0x3D, 0x60, 0x46, 0x82, 0x00, 0x00, 0x74, 0x22, 0x83, 0x3D, 0x64, 0x46, 0x82, 0x00,
        0x00, 0x74, 0x19, 0x83, 0x3D, 0x68, 0x46, 0x82, 0x00, 0x00, 0x74, 0x10, 0x83, 0x3D, 0x6C,
        0x46, 0x82, 0x00, 0x00, 0x74, 0x07, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x5D, 0xC3, 0x31, 0xC0,
        0x5D, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0xB9, 0x06, 0x00, 0x00, 0x00, 0xBA, 0x00, 0x1A, 0x44,
        0x00, 0xA1, 0x90, 0x3B, 0x85, 0x00, 0x31, 0xDB, 0xE8, 0x54, 0x7C, 0x00, 0x00, 0xB9, 0x64,
        0x00, 0x00, 0x00, 0xBA, 0x20, 0x16, 0x51, 0x00, 0xA1, 0x90, 0x3B, 0x85, 0x00, 0x31, 0xDB,
        0xE8, 0x3E, 0x7C, 0x00, 0x00, 0xB9, 0x64, 0x00, 0x00, 0x00, 0xBA, 0x60, 0x16, 0x51, 0x00,
        0xA1, 0x94, 0x3B, 0x85, 0x00, 0x31, 0xDB, 0xE8, 0x28, 0x7C, 0x00, 0x00, 0x5D, 0x5A, 0x59,
        0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x66, 0xC7,
        0x40, 0x0C, 0x3D, 0x02, 0x8B, 0x45, 0xFC, 0x66, 0xC7, 0x40, 0x0E, 0x40, 0x00, 0x8B, 0x45,
        0xFC, 0xC7, 0x40, 0x7C, 0x14, 0x17, 0x68, 0x00, 0x8B, 0x45, 0xFC, 0xBA, 0x01, 0x00, 0x00,
        0x00, 0xC7, 0x80, 0x84, 0x00, 0x00, 0x00, 0x18, 0x17, 0x68, 0x00, 0x66, 0x89, 0x15, 0x14,
        0x17, 0x68, 0x00, 0xC7, 0x05, 0x18, 0x17, 0x68, 0x00, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC,
        0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x68, 0x5A, 0x4B, 0x00, 0xFF, 0xB9, 0x0F, 0x00, 0x00,
        0x00, 0xBB, 0x53, 0x01, 0x00, 0x00, 0xA1, 0x20, 0x17, 0x68, 0x00, 0xBA, 0x8A, 0x01, 0x00,
        0x00, 0x05, 0x13, 0x01, 0x00, 0x00, 0xE8, 0x67, 0x7C, 0x0D, 0x00, 0x6A, 0xFF, 0xB9, 0x0D,
        0x00, 0x00, 0x00, 0xBB, 0x51, 0x01, 0x00, 0x00, 0xA1, 0x20, 0x17, 0x68, 0x00, 0xBA, 0x8B,
        0x01, 0x00, 0x00, 0x05, 0x14, 0x01, 0x00, 0x00, 0xE8, 0x47, 0x7C, 0x0D, 0x00, 0x5D, 0x5A,
        0x59, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x89, 0xC2, 0x80, 0x38, 0x21, 0x75, 0x26, 0x42, 0x83, 0x3D, 0x1C, 0x3D, 0x5C, 0x00,
        0x00, 0x75, 0x0A, 0xC7, 0x05, 0x1C, 0x3D, 0x5C, 0x00, 0x01, 0x00, 0x00, 0x00, 0x83, 0x3D,
        0x18, 0x3D, 0x5C, 0x00, 0x00, 0x75, 0x1B, 0x89, 0xD0, 0xE8, 0xB4, 0xFB, 0xFF, 0xFF, 0x5A,
        0xC3, 0xB8, 0x88, 0xA7, 0x5A, 0x00, 0xE8, 0x68, 0x0E, 0x00, 0x00, 0x85, 0xC0, 0x74, 0xCD,
        0x89, 0xC2, 0xEB, 0xC9, 0xE8, 0x7B, 0xFF, 0xFF, 0xFF, 0x89, 0xD0, 0xE8, 0x94, 0xFB, 0xFF,
        0xFF, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x89, 0xC2, 0x80, 0x3D, 0x70, 0xF3, 0x9E, 0x00, 0x00, 0x75, 0x07, 0xB8, 0xF6, 0xFF,
        0xFF, 0xFF, 0x5A, 0xC3, 0xE8, 0xEC, 0x50, 0xFE, 0xFF, 0x89, 0xD0, 0xE8, 0xF9, 0xE6, 0xFF,
        0xFF, 0x89, 0xC2, 0x85, 0xC0, 0x7C, 0x1D, 0xE8, 0xF2, 0x50, 0xFE, 0xFF, 0x89, 0xD0, 0xC1,
        0xE0, 0x02, 0x29, 0xD0, 0xC1, 0xE0, 0x03, 0x01, 0xD0, 0x8B, 0x04, 0x85, 0xE2, 0xF3, 0x9E,
        0x00, 0xC1, 0xF8, 0x18, 0x5A, 0xC3, 0xE8, 0xD5, 0x50, 0xFE, 0xFF, 0xB8, 0xF8, 0xFF, 0xFF,
        0xFF, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0x55, 0x83, 0xEC, 0x08, 0x89, 0x54, 0x24, 0x04, 0xF7, 0xC3, 0x00, 0x00,
        0x00, 0xFF, 0x74, 0x31, 0xBF, 0x0F, 0x00, 0x00, 0x00, 0x89, 0xC5, 0x89, 0x1C, 0x24, 0x31,
        0xF6, 0x8B, 0x1C, 0x24, 0x8B, 0x44, 0x24, 0x04, 0x89, 0xF9, 0x89, 0xF2, 0xE8, 0x81, 0xFE,
        0xFF, 0xFF, 0x83, 0xC5, 0x04, 0x4F, 0x46, 0x89, 0x45, 0xFC, 0x83, 0xFE, 0x10, 0x7C, 0xE3,
        0x83, 0xC4, 0x08, 0x5D, 0x5F, 0x5E, 0x59, 0xC3, 0x89, 0xD3, 0x81, 0xE3, 0xFF, 0xFF, 0xFF,
        0x00, 0xEB, 0xC5,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x31, 0xD2, 0x89, 0x55, 0xF8,
        0xEB, 0x06, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x03, 0x7D, 0x21, 0x8B,
        0x45, 0xF8, 0x8B, 0x14, 0x85, 0x74, 0xCE, 0x5C, 0x00, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00,
        0x00, 0x01, 0xC2, 0x01, 0xD2, 0x8B, 0x45, 0xF8, 0x89, 0x14, 0x85, 0x74, 0xCE, 0x5C, 0x00,
        0xEB, 0xD3, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89,
        0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x8B, 0x15, 0x4C, 0x19, 0x66, 0x00, 0x89,
        0x45, 0xF8, 0x31, 0xC9, 0x89, 0x4D, 0xFC, 0x83, 0x7D, 0xF8, 0x00, 0x74, 0x02, 0x31, 0xD2,
        0x83, 0xFA, 0x04, 0x7D, 0x0D, 0x83, 0x3C, 0x95, 0xB0, 0x3C, 0x7C, 0x00, 0x00, 0x75, 0x03,
        0x42, 0xEB, 0xEE, 0x83, 0xFA, 0x04, 0x7D, 0x0B, 0x8B, 0x04, 0x95, 0xB0, 0x3C, 0x7C, 0x00,
        0x89, 0x45, 0xFC, 0x42, 0x8B, 0x45, 0xFC, 0x89, 0x15, 0x4C, 0x19, 0x66, 0x00, 0x89, 0xEC,
        0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x53, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x74, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0xBB, 0x50,
        0x01, 0x00, 0x00, 0xB8, 0x68, 0x23, 0x68, 0x00, 0x31, 0xD2, 0xE8, 0x02, 0x20, 0x0E, 0x00,
        0x8B, 0x45, 0xF8, 0x8D, 0x5D, 0x8C, 0x83, 0xC0, 0x04, 0x31, 0xD2, 0xE8, 0x02, 0xC5, 0xFE,
        0xFF, 0x8B, 0x55, 0xFC, 0x8D, 0x45, 0xC0, 0xC1, 0xE2, 0x02, 0xBB, 0x68, 0x23, 0x68, 0x00,
        0x01, 0xD0, 0x31, 0xD2, 0xE8, 0x1B, 0xC5, 0xFE, 0xFF, 0xB8, 0x68, 0x23, 0x68, 0x00, 0x89,
        0xEC, 0x5D, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45,
        0xFC, 0x8B, 0x45, 0xFC, 0x66, 0x8B, 0x50, 0x0C, 0x8B, 0x45, 0xFC, 0x66, 0x89, 0x50, 0x28,
        0x8B, 0x45, 0xFC, 0x66, 0x8B, 0x50, 0x0E, 0x8B, 0x45, 0xFC, 0x66, 0x89, 0x50, 0x26, 0x8B,
        0x45, 0xFC, 0x66, 0x8B, 0x50, 0x5A, 0x8B, 0x45, 0xFC, 0x66, 0x89, 0x50, 0x2C, 0x8B, 0x45,
        0xFC, 0x66, 0x8B, 0x50, 0x58, 0x8B, 0x45, 0xFC, 0x66, 0x89, 0x50, 0x2A, 0x31, 0xC0, 0x89,
        0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B,
        0x45, 0xFC, 0x50, 0x8B, 0x45, 0xF8, 0x50, 0x68, 0x5E, 0x80, 0x59, 0x00, 0x68, 0xD0, 0x14,
        0x74, 0x00, 0xE8, 0x1B, 0xD8, 0x09, 0x00, 0x83, 0xC4, 0x10, 0x6A, 0x00, 0x6A, 0x00, 0x6A,
        0x01, 0xB9, 0x10, 0x8C, 0x5B, 0x00, 0xBB, 0x01, 0x00, 0x00, 0x00, 0x6A, 0x00, 0xBA, 0x08,
        0x8C, 0x5B, 0x00, 0xB8, 0x02, 0x00, 0x00, 0x00, 0xE8, 0x77, 0x93, 0xFD, 0xFF, 0x89, 0xEC,
        0x5D, 0x59, 0x5B, 0xC3,
    ],
];

/// Direct `call rel32` sites as (offset in body, target VA).
pub const R618FT_DIRECT_CALLS: [&[(u16, u32)]; 14] = [
    &[(0x21, 0x00547580)],
    &[],
    &[],
    &[(0x17, 0x00519300), (0x2D, 0x00519300), (0x43, 0x00519300)],
    &[],
    &[(0x24, 0x00537950), (0x44, 0x00537950)],
    &[
        (0x27, 0x0055A580),
        (0x33, 0x0055B840),
        (0x40, 0x0055A960),
        (0x47, 0x0055A580),
    ],
    &[
        (0x13, 0x0054B904),
        (0x1A, 0x00564F18),
        (0x25, 0x0054B91C),
        (0x42, 0x0054B91C),
    ],
    &[(0x2A, 0x0056CA50)],
    &[],
    &[],
    &[(0x19, 0x00546C10), (0x29, 0x00451120), (0x40, 0x00451150)],
    &[],
    &[(0x20, 0x00545E80), (0x44, 0x00481A00)],
];

// ===========================================================================
// Shared helpers
// ===========================================================================

pub fn r618ft_fnv64(data: &[u8]) -> u64 {
    let mut h = 0xCBF2_9CE4_8422_2325u64;
    for &b in data {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

/// Decode the `call rel32` target at `off` in a dumped body.
pub fn r618ft_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let end = off.checked_add(5)?;
    if code.get(off..end)?.first() != Some(&0xE8) {
        return None;
    }
    let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
    Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
}

// ===========================================================================
// 0x0047F060 -- 77 B: menu/mode name -> flags bit 1 lookup.
// ===========================================================================

/// All 65 `(name, flags)` records at `off_5B3D44`, stride 0x1C.  The list is
/// terminated by the null name pointer at 0x5B4460 (record 65).
pub const R618FT_47F060_TABLE: [(&[u8], u8); 65] = [
    (b"gridtest", 0x21),
    (b"mainCR", 0x20),
    (b"Cr_Troph", 0x21),
    (b"Cr_Upgrd", 0x80),
    (b"Cr_Stand", 0x20),
    (b"Cr_Circ", 0x20),
    (b"Cr_garag", 0x80),
    (b"Cr_show", 0x20),
    (b"options", 0x21),
    (b"main", 0x20),
    (b"cedbasic", 0x20),
    (b"car1", 0x10),
    (b"car2", 0x10),
    (b"present", 0x13),
    (b"repair1", 0x80),
    (b"repair2", 0x80),
    (b"opponent", 0x20),
    (b"location", 0x21),
    (b"pause", 0x00),
    (b"aituner", 0x20),
    (b"pshud1p", 0x00),
    (b"pshud2p", 0x00),
    (b"psaudio", 0x00),
    (b"psoption", 0x00),
    (b"pscamera", 0x00),
    (b"psoptn2", 0x00),
    (b"pscntl1", 0x00),
    (b"psgraph", 0x00),
    (b"hud", 0x21),
    (b"level", 0x20),
    (b"mainmult", 0x20),
    (b"mainsplt", 0x20),
    (b"connect", 0x20),
    (b"rnetlog", 0x20),
    (b"rnetname", 0x20),
    (b"rnetmain", 0x20),
    (b"rnetloby", 0x20),
    (b"rnetpit", 0x20),
    (b"ipx", 0x20),
    (b"loadsave", 0x21),
    (b"setup", 0x21),
    (b"showcase", 0x13),
    (b"slides", 0x13),
    (b"interior", 0x13),
    (b"compare", 0x11),
    (b"compare2", 0x11),
    (b"camera", 0x01),
    (b"credits", 0x41),
    (b"postgame", 0x00),
    (b"control1", 0x01),
    (b"graphics", 0x01),
    (b"advgrph", 0x01),
    (b"records", 0x00),
    (b"deadzone", 0x01),
    (b"psdeadz", 0x00),
    (b"audfeed", 0x01),
    (b"funkeys", 0x01),
    (b"hardkeys", 0x01),
    (b"audio", 0x21),
    (b"force", 0x01),
    (b"psforce", 0x00),
    (b"trkinfo", 0x03),
    (b"credits1", 0x43),
    (b"PlayPan", 0x00),
    (b"CommPan", 0x00),
];

/// `sub_47F060` @ 0x0047F060 (`eax=name`).
///
/// Case-insensitive scan of the 0x1C-stride table; returns `flags & 2 != 0`
/// for the first match ("present", "showcase", "slides", "interior",
/// "trkinfo", "credits1" in the dumped table), `false` otherwise.
pub fn r618ft_47f060(name: &[u8], table: &[(&[u8], u8)]) -> bool {
    for &(entry, flags) in table {
        if entry.eq_ignore_ascii_case(name) {
            return (flags & 2) != 0;
        }
    }
    false
}

// ===========================================================================
// 0x004DF460 -- 77 B: clamp one menu value according to UI mode nibble.
// ===========================================================================

/// `byte_81A897` is 0x00 in all seven dumps, so the low nibble is mode 0 and
/// this call identity-transforms its first argument in every captured state.
pub const R618FT_4DF460_BYTE_81A897: [u8; 7] = [0; 7];

/// `sub_4DF460` @ 0x004DF460 (`al=a1, edx=a2`).
///
/// mode = `byte_81A897 & 0x0F`: mode 3 -> `a1+1` while `a1 < a2-1`;
/// mode 4 -> `a1-1` while `a1 != 0`; otherwise `a1` unchanged.
pub fn r618ft_4df460(a1: u8, a2: i32, mode: u8) -> u8 {
    match mode {
        3 if (a1 as i32) < a2 - 1 => a1.wrapping_add(1),
        4 if a1 != 0 => a1.wrapping_sub(1),
        _ => a1,
    }
}

// ===========================================================================
// 0x004F3350 -- 77 B: RasEnumConnections-style API readiness predicate.
// ===========================================================================

/// Dump values of `hLibModule` (0x824650) followed by the six proc pointers
/// 0x824658..0x82466C in dump order; all eight words are zero in 7/7 dumps.
pub const R618FT_4F3350_DUMP_POINTERS: [[u32; 8]; 7] = [[0; 8]; 7];

/// `sub_4F3350` @ 0x004F3350: true iff the library handle and all six
/// resolved entry points are non-null.
pub fn r618ft_4f3350(lib_module: u32, proc_ptrs: [u32; 6]) -> bool {
    lib_module != 0 && proc_ptrs.iter().all(|&p| p != 0)
}

// ===========================================================================
// 0x00511690 -- 77 B: register three animation/input callbacks.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R618ftTimerReg {
    /// scheduler object (`eax`, read from 0x853B90 for the first two calls and
    /// 0x853B94 for the third)
    pub queue: u32,
    /// priority (`ecx`)
    pub priority: u32,
    /// callback (`edx`)
    pub callback: u32,
    /// payload (`ebx`, always 0)
    pub arg: u32,
}

/// Dump values at 0x853B90 per dump (pairfinal..pause).
pub const R618FT_511690_QUEUE0: [u32; 7] = [
    0x05C3_3A80,
    0x032A_3A80,
    0x0335_3A80,
    0x032C_3A80,
    0x032A_3A80,
    0x0000_0000,
    0x0322_3A80,
];

/// Dump values at 0x853B94 per dump (pairfinal..pause).
pub const R618FT_511690_QUEUE1: [u32; 7] = [
    0x05C3_0878,
    0x032A_0878,
    0x0335_0878,
    0x032C_0878,
    0x032A_0878,
    0x0000_0000,
    0x0322_0878,
];

pub const R618FT_511690_CB0: u32 = 0x0044_1A00;
pub const R618FT_511690_CB1: u32 = 0x0051_1620;
pub const R618FT_511690_CB2: u32 = 0x0051_1660;

/// `sub_511690` @ 0x00511690: enqueue (6, 0x441A00) and (100, 0x511620) on
/// the 0x853B90 queue and (100, 0x511660) on the 0x853B94 queue.
pub fn r618ft_511690(q0: u32, q1: u32, mut register: impl FnMut(R618ftTimerReg) -> u32) -> u32 {
    register(R618ftTimerReg {
        queue: q0,
        priority: 6,
        callback: R618FT_511690_CB0,
        arg: 0,
    });
    register(R618ftTimerReg {
        queue: q0,
        priority: 0x64,
        callback: R618FT_511690_CB1,
        arg: 0,
    });
    register(R618ftTimerReg {
        queue: q1,
        priority: 0x64,
        callback: R618FT_511690_CB2,
        arg: 0,
    })
}

// ===========================================================================
// 0x0045ED40 -- 78 B: initialise a 573/64 x 64-sized object record and its
// two shared one-count globals.
// ===========================================================================

pub const R618FT_45ED40_HEIGHT: u16 = 573;
pub const R618FT_45ED40_WIDTH: u16 = 64;
pub const R618FT_45ED40_WORD_681714: u32 = 0x0068_1714;
pub const R618FT_45ED40_DWORD_681718: u32 = 0x0068_1718;

/// Dump values of `word_681714` and `dword_681718` (two dwords at 0x681714)
/// per dump: both zero in 7/7 captures (this initialiser had not run yet).
pub const R618FT_45ED40_DUMP_GLOBALS: [[u32; 2]; 7] = [[0, 0]; 7];

/// `sub_45ED40` @ 0x0045ED40 (`eax=record`).  Returns `record`.
pub fn r618ft_45ed40<'a>(
    rec: &'a mut [u8; 0x88],
    word_681714: &mut u16,
    dword_681718: &mut u32,
) -> &'a mut [u8; 0x88] {
    rec[12..14].copy_from_slice(&R618FT_45ED40_HEIGHT.to_le_bytes());
    rec[14..16].copy_from_slice(&R618FT_45ED40_WIDTH.to_le_bytes());
    rec[0x7C..0x80].copy_from_slice(&R618FT_45ED40_WORD_681714.to_le_bytes());
    rec[0x84..0x88].copy_from_slice(&R618FT_45ED40_DWORD_681718.to_le_bytes());
    *word_681714 = 1;
    *dword_681718 = 1;
    rec
}

// ===========================================================================
// 0x0045FCC0 -- 78 B: draw two nested HUD/bevel frames.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R618ftFrameArgs {
    pub a1: i32, // eax
    pub a2: i32, // edx
    pub a3: i32, // ecx
    pub a4: i32, // ebx
    pub a5: i32, // stack argument
}

/// `dword_681720` is zero in 7/7 dumps, so both frame origins are 0x113 and
/// 0x114 in the captured states.
pub const R618FT_45FCC0_DWORD_681720: [u32; 7] = [0; 7];

/// `sub_45FCC0` @ 0x0045FCC0: first frame (base+0x113, 0x18A, 15, 0x153,
/// 0xFF004B5A), second frame (base+0x114, 0x18B, 13, 0x151, -1); returns the
/// second `sub_537950` result.
pub fn r618ft_45fcc0(base: i32, mut frame: impl FnMut(R618ftFrameArgs) -> i32) -> i32 {
    frame(R618ftFrameArgs {
        a1: base.wrapping_add(0x113),
        a2: 0x18A,
        a3: 0x0F,
        a4: 0x153,
        a5: -16_757_926,
    });
    frame(R618ftFrameArgs {
        a1: base.wrapping_add(0x114),
        a2: 0x18B,
        a3: 0x0D,
        a4: 0x151,
        a5: -1,
    })
}

// ===========================================================================
// 0x0055A9A0 -- 78 B: resolve THRASH driver name (env / "!prefix") and load it.
// ===========================================================================

pub const R618FT_55A9A0_ENV: &[u8] = b"THRASH_DRIVERNAME";

/// Dump values of `dword_5C3D1C` and `dword_5C3D18` per dump: already
/// initialised (1) and no module loaded (0) in 7/7 snapshots.
pub const R618FT_55A9A0_DUMP_STATE: [[u32; 2]; 7] = [[1, 0]; 7];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R618ft55a9a0State {
    pub initialized: u32, // 0x5C3D1C
    pub module: u32,      // 0x5C3D18
}

/// `sub_55A9A0` @ 0x0055A9A0 (`eax=a1`).
///
/// `*a1 == '!'` -> driver name is `a1+1`; otherwise look up
/// `THRASH_DRIVERNAME` via getenv_ and use it when found, else `a1` itself.
/// Sets the init flag, unloads a previous module, then returns
/// `sub_55A580(name)`.
pub fn r618ft_55a9a0(
    a1: &[u8],
    mut getenv: impl FnMut(&[u8]) -> Option<Vec<u8>>,
    state: &mut R618ft55a9a0State,
    mut unload: impl FnMut(),
    mut load: impl FnMut(&[u8]) -> i32,
) -> i32 {
    let name: Vec<u8> = if a1.first() == Some(&b'!') {
        a1[1..].to_vec()
    } else {
        getenv(R618FT_55A9A0_ENV).unwrap_or_else(|| a1.to_vec())
    };
    if state.initialized == 0 {
        state.initialized = 1;
    }
    if state.module != 0 {
        unload();
    }
    load(&name)
}

// ===========================================================================
// 0x00566800 -- 78 B: lookup a garage record and return its palette byte.
// ===========================================================================

/// `byte_9EF370` in dump order: 1 in 7/7 dumps.
pub const R618FT_566800_BYTE_9EF370: [u8; 7] = [1; 7];

/// `dword_9EF3E2[25 * 0]` (record 0) in dump order.
pub const R618FT_566800_REC0: [u32; 7] = [
    0x0728_7FFF,
    0x0728_7FFF,
    0x0C50_7FFF,
    0x0728_7FFF,
    0x0728_7FFF,
    0x257F_7FFF,
    0x007F_7FFF,
];

/// `dword_9EF3E2[25 * 1]` (record 1) in dump order.
pub const R618FT_566800_REC1: [u32; 7] = [
    0x0E7F_7FFF,
    0x007F_7FFF,
    0x007F_7FFF,
    0x167F_7FFF,
    0x187F_7FFF,
    0x4B7F_7FFF,
    0x257F_7FFF,
];

/// `sub_566800` @ 0x00566800 (`eax=arg`).
///
/// If `byte_9EF370 == 0` returns -10.  Otherwise lock, `sub_564F18(arg)`;
/// a negative lookup returns -8 after unlocking, else unlock and return
/// `((i32)dword_9EF3E2[25 * idx]) >> 24` (arithmetic shift, dumped records
/// give 7/12/37/22/24/75...).
pub fn r618ft_566800(
    byte_9ef370: u8,
    arg: i32,
    mut lock: impl FnMut(),
    mut unlock: impl FnMut(),
    mut lookup: impl FnMut(i32) -> i32,
    table: &[u32],
) -> i32 {
    if byte_9ef370 == 0 {
        return -10;
    }
    lock();
    let idx = lookup(arg);
    if idx < 0 {
        unlock();
        return -8;
    }
    unlock();
    let word = table[25 * idx as usize];
    (word as i32) >> 24
}

// ===========================================================================
// 0x0056CBA0 -- 78 B: expand two ARGB colors into a 16-entry ARGB ramp.
// ===========================================================================

/// Byte-channel weighted average used by `sub_56CA50`: every channel is
/// `clamp((a2*ch(a1) + a3*ch(a4)) / (a2 + a3), 0, 255)`.
pub fn r618ft_56ca50(a1: u32, a2: i32, a3: i32, a4: u32) -> u32 {
    let denom = a2 + a3;
    let channel = |shift: u32| -> u32 {
        let x =
            (a2 * (((a1 >> shift) & 0xFF) as i32) + a3 * (((a4 >> shift) & 0xFF) as i32)) / denom;
        x.clamp(0, 255) as u32
    };
    (channel(24) << 24) | (channel(16) << 16) | (channel(8) << 8) | channel(0)
}

pub const R618FT_56CBA0_STEPS: usize = 16;
pub const R618FT_56CBA0_WEIGHT: i32 = 15;

/// `sub_56CBA0` @ 0x0056CBA0 (`eax=out, edx=a2, ebx=a3`).
///
/// If the high byte of `a3` is zero, `a3` becomes `a2 & 0x00FFFFFF`.  Writes
/// 16 colors `sub_56CA50(a2, i, 15-i, a3)` for i=0..15 (i=0 is a3, i=15 is
/// a2) and returns the last one.
pub fn r618ft_56cba0(a2: u32, mut a3: u32, out: &mut [u32; R618FT_56CBA0_STEPS]) -> u32 {
    if a3 & 0xFF00_0000 == 0 {
        a3 = a2 & 0x00FF_FFFF;
    }
    let mut result = 0;
    for i in 0..R618FT_56CBA0_STEPS {
        result = r618ft_56ca50(a2, i as i32, R618FT_56CBA0_WEIGHT - i as i32, a3);
        out[i] = result;
    }
    result
}

// ===========================================================================
// 0x00418F10 -- 79 B: multiply the three 5CCE74 coefficients by 10.
// ===========================================================================

/// Dump values of `dword_5CCE74[0..3]` per dump (0xFFFFFFFD = -3).
pub const R618FT_418F10_DUMP_VALUES: [[i32; 3]; 7] = [
    [1, -3, -3],
    [1, 1, -3],
    [1, -3, -3],
    [1, 1, -3],
    [1, 1, -3],
    [0, 0, 0],
    [1, 1, -3],
];

/// `sub_418F10` @ 0x00418F10: `for i in 0..3: dword_5CCE74[i] *= 10`.
pub fn r618ft_418f10(v: &mut [i32; 3]) -> &mut [i32; 3] {
    for x in v.iter_mut() {
        *x = x.wrapping_mul(10);
    }
    v
}

// ===========================================================================
// 0x0043DD90 -- 79 B: pop the next non-zero slot from 7C3CB0[0..4).
// ===========================================================================

/// Dump value of `dword_66194C` (cursor) per dump.
pub const R618FT_43DD90_DUMP_CURSOR: [i32; 7] = [4, 4, 4, 4, 4, 0, 4];

/// Dump values of `dword_7C3CB0[0..4]` per dump.
pub const R618FT_43DD90_DUMP_SLOTS: [[i32; 4]; 7] = [
    [1, 6, 3, 2],
    [1, 6, 3, 2],
    [1, 6, 3, 2],
    [1, 6, 3, 2],
    [1, 6, 3, 2],
    [2, 6, 3, 1],
    [2, 6, 3, 1],
];

/// `sub_43DD90` @ 0x0043DD90 (`eax=a1`).
///
/// `a1 != 0` resets the cursor to 0.  Skips zero slots, returns the first
/// non-zero slot and stores index+1 back into `dword_66194C`; returns 0 when
/// none remain.
pub fn r618ft_43dd90(a1: i32, cursor: &mut i32, slots: &[i32; 4]) -> i32 {
    let mut v1 = *cursor;
    let mut v3 = 0;
    if a1 != 0 {
        v1 = 0;
    }
    while v1 < 4 && slots[v1 as usize] == 0 {
        v1 += 1;
    }
    if v1 < 4 {
        v3 = slots[v1 as usize];
        v1 += 1;
    }
    *cursor = v1;
    v3
}

// ===========================================================================
// 0x00464BF0 -- 79 B: clear the 0x150-byte global record, collect records
// into a 27-dword scratch area and emit from scratch[a2+13] into the global.
// ===========================================================================

pub const R618FT_464BF0_GLOBAL: u32 = 0x0068_2368;
pub const R618FT_464BF0_GLOBAL_LEN: usize = 0x150;
pub const R618FT_464BF0_COLLECT_KIND: u32 = 5; // 451120 -> 450EC0(5, ...)
pub const R618FT_464BF0_EMIT_KIND: u32 = 6; // 451150 -> 450EC0(6, ...)
pub const R618FT_464BF0_SCRATCH_DWORDS: usize = 27;
pub const R618FT_464BF0_SCRATCH_SKIP: usize = 13;

/// 0x682368 as 84 zero dwords in all seven dumps (`_WORD`/`_DWORD` cleared).
pub const R618FT_464BF0_DUMP_GLOBAL_WORDS: [u32; 84] = [0; 84];

/// `sub_464BF0` @ 0x00464BF0 (`eax=a1, edx=a2`).
///
/// 1) memset_(0x682368, 0, 0x150); 2) `sub_451120(a1+4, 0, scratch)` (kind 5);
/// 3) `sub_451150(&scratch[a2+13], 0, &dword_682368)` (kind 6); returns the
/// global address.
pub fn r618ft_464bf0<'a>(
    a1: &[u32],
    a2: usize,
    scratch: &'a mut [u32; R618FT_464BF0_SCRATCH_DWORDS],
    global: &'a mut [u8; R618FT_464BF0_GLOBAL_LEN],
    mut collect: impl FnMut(&[u32], &mut [u32; R618FT_464BF0_SCRATCH_DWORDS]),
    mut emit: impl FnMut(&mut [u32], &mut [u8; R618FT_464BF0_GLOBAL_LEN]),
) -> &'a mut [u8; R618FT_464BF0_GLOBAL_LEN] {
    global.fill(0);
    collect(&a1[1..], scratch);
    let start = a2 + R618FT_464BF0_SCRATCH_SKIP;
    assert!(start <= R618FT_464BF0_SCRATCH_DWORDS);
    emit(&mut scratch[start..], global);
    global
}

// ===========================================================================
// 0x0047BF30 -- 79 B: copy four 16-bit fields (x/y of two sub-points).
// ===========================================================================

/// `sub_47BF30` @ 0x0047BF30 (`eax=a1`), returns 0.
///
/// `a1[20]=a1[6]` (0x28<-0x0C), `a1[19]=a1[7]` (0x26<-0x0E),
/// `a1[22]=a1[45]` (0x2C<-0x5A), `a1[21]=a1[44]` (0x2A<-0x58).
pub fn r618ft_47bf30(a1: &mut [u16; 46]) -> i32 {
    a1[20] = a1[6];
    a1[19] = a1[7];
    a1[22] = a1[45];
    a1[21] = a1[44];
    0
}

// ===========================================================================
// 0x004A8640 -- 79 B: format a min/max range message and open the dialog.
// ===========================================================================

pub const R618FT_4A8640_FMT: &[u8] = b"Min Value %d, Max Value %d";
pub const R618FT_4A8640_FMT_ADDR: u32 = 0x0059_805E;
pub const R618FT_4A8640_BUF: u32 = 0x0074_14D0;
pub const R618FT_4A8640_WARNING_PTR: u32 = 0x0059_813C; // "Warning!"
pub const R618FT_4A8640_BUFFER_PTR: u32 = 0x0074_14D0;
pub const R618FT_4A8640_OK_PTR: u32 = 0x0059_8145; // "OK"

/// First byte of the sprintf buffer at 0x7414D0 in dump order: empty (0) x7.
pub const R618FT_4A8640_DUMP_BUF_FIRST: [u8; 7] = [0; 7];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R618ft481a00Args {
    pub a1: u32,
    pub a2: u32,
    pub a3: u32,
    pub a4: u32,
    pub a5: u32,
    pub a6: u32,
    pub a7: u32,
    pub a8: u32,
}

/// Constant arguments passed to `sub_481A00` @ 0x00481A00.
pub const R618FT_4A8640_DIALOG_ARGS: R618ft481a00Args = R618ft481a00Args {
    a1: 2,
    a2: 0x005B_8C08,
    a3: 0x005B_8C10,
    a4: 1,
    a5: 0,
    a6: 1,
    a7: 0,
    a8: 0,
};

/// `sub_4A8640` @ 0x004A8640 (`eax=min, edx=max`).
///
/// `sprintf_(&unk_7414D0, "Min Value %d, Max Value %d", min, max)` then
/// returns `sub_481A00(2, &off_5B8C08, &off_5B8C10, 1, 0, 1, 0, 0)`: a
/// "Warning!" dialog whose second string is the 0x7414D0 buffer and whose
/// button label is "OK".
pub fn r618ft_4a8640(
    min: i32,
    max: i32,
    text: &mut Vec<u8>,
    mut dialog: impl FnMut(R618ft481a00Args) -> i32,
) -> i32 {
    text.clear();
    text.extend_from_slice(format!("Min Value {}, Max Value {}", min, max).as_bytes());
    text.push(0);
    dialog(R618FT_4A8640_DIALOG_ARGS)
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn r618ft_anchor(code: &[u8], off: usize, pat: &[u8]) {
        assert_eq!(&code[off..off + pat.len()], pat, "anchor at {:#x}", off);
    }

    #[test]
    fn r618ft_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(R618FT_NAMES.len(), 14);
        assert_eq!(R618FT_EAS.len(), 14);
        assert_eq!(R618FT_SIZES.len(), 14);
        assert_eq!(R618FT_CODE_SHA256.len(), 14);
        assert_eq!(R618FT_CODE_FNV64.len(), 14);
        assert_eq!(R618FT_CODE.len(), 14);
        assert_eq!(R618FT_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R618FT_CODE[i].len(),
                R618FT_SIZES[i] as usize,
                "{}",
                R618FT_NAMES[i]
            );
            assert_eq!(
                r618ft_fnv64(R618FT_CODE[i]),
                R618FT_CODE_FNV64[i],
                "{}",
                R618FT_NAMES[i]
            );
            assert_eq!(R618FT_CODE_SHA256[i].len(), 64);
            for &(off, target) in R618FT_DIRECT_CALLS[i] {
                assert_eq!(
                    r618ft_call_target(R618FT_CODE[i], R618FT_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R618FT_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 20);
        assert_eq!(R618FT_SIZES.iter().sum::<u16>(), 1093);
        assert_eq!(R618FT_EAS[0], 0x0047_F060);
        assert_eq!(R618FT_SIZES[0], 77);
        assert_eq!(R618FT_EAS[13], 0x004A_8640);
        assert_eq!(R618FT_SIZES[13], 79);
    }

    #[test]
    fn r618ft_47f060_dump_table_flag2_lookup() {
        r618ft_anchor(R618FT_CODE[0], 0x0D, &[0x44, 0x3D, 0x5B, 0x00]);
        r618ft_anchor(R618FT_CODE[0], 0x0A, &[0xC7, 0x45, 0xFC]);
        r618ft_anchor(R618FT_CODE[0], 0x2D, &[0xF6, 0x40, 0x18, 0x02]);
        r618ft_anchor(R618FT_CODE[0], 0x40, &[0x83, 0x45, 0xFC, 0x1C]);
        assert_eq!(R618FT_47F060_TABLE.len(), 65);
        assert_eq!(R618FT_47F060_TABLE[0], (&b"gridtest"[..], 0x21));
        assert_eq!(R618FT_47F060_TABLE[9], (&b"main"[..], 0x20));
        assert_eq!(R618FT_47F060_TABLE[24], (&b"pscamera"[..], 0x00));
        assert_eq!(R618FT_47F060_TABLE[64], (&b"CommPan"[..], 0x00));
        let flagged: Vec<&[u8]> = R618FT_47F060_TABLE
            .iter()
            .filter(|(_, f)| f & 2 != 0)
            .map(|(n, _)| *n)
            .collect();
        assert_eq!(
            flagged,
            vec![
                &b"present"[..],
                &b"showcase"[..],
                &b"slides"[..],
                &b"interior"[..],
                &b"trkinfo"[..],
                &b"credits1"[..]
            ]
        );
        assert!(r618ft_47f060(b"present", &R618FT_47F060_TABLE));
        assert!(r618ft_47f060(b"SHOWCASE", &R618FT_47F060_TABLE));
        assert!(r618ft_47f060(b"credits1", &R618FT_47F060_TABLE));
        assert!(!r618ft_47f060(b"gridtest", &R618FT_47F060_TABLE));
        assert!(!r618ft_47f060(b"mainCR", &R618FT_47F060_TABLE));
        assert!(!r618ft_47f060(b"credits", &R618FT_47F060_TABLE));
        assert!(!r618ft_47f060(b"no-such-name", &R618FT_47F060_TABLE));
    }

    #[test]
    fn r618ft_4df460_dump_mode_nibble_and_wrap_edges() {
        r618ft_anchor(R618FT_CODE[1], 0x0C, &[0xA0, 0x97, 0xA8, 0x81, 0x00]);
        r618ft_anchor(R618FT_CODE[1], 0x11, &[0x24, 0x0F]);
        r618ft_anchor(R618FT_CODE[1], 0x13, &[0x3C, 0x03]);
        r618ft_anchor(R618FT_CODE[1], 0x33, &[0x3C, 0x04]);
        assert_eq!(R618FT_4DF460_BYTE_81A897, [0u8; 7]);
        // captured mode nibble is 0 -> identity
        for &v in &[0u8, 1, 5, 127, 255] {
            assert_eq!(r618ft_4df460(v, 10, 0), v);
        }
        assert_eq!(r618ft_4df460(5, 10, 3), 6);
        assert_eq!(r618ft_4df460(8, 10, 3), 9);
        assert_eq!(r618ft_4df460(9, 10, 3), 9);
        assert_eq!(r618ft_4df460(10, 10, 3), 10);
        assert_eq!(r618ft_4df460(255, 300, 3), 0);
        assert_eq!(r618ft_4df460(5, 10, 4), 4);
        assert_eq!(r618ft_4df460(1, 10, 4), 0);
        assert_eq!(r618ft_4df460(0, 10, 4), 0);
        assert_eq!(r618ft_4df460(5, 10, 5), 5);
    }

    #[test]
    fn r618ft_4f3350_dump_all_zero_pointer_set() {
        r618ft_anchor(
            R618FT_CODE[2],
            0x03,
            &[0x83, 0x3D, 0x50, 0x46, 0x82, 0x00, 0x00],
        );
        r618ft_anchor(
            R618FT_CODE[2],
            0x39,
            &[0x83, 0x3D, 0x6C, 0x46, 0x82, 0x00, 0x00],
        );
        for row in &R618FT_4F3350_DUMP_POINTERS {
            assert_eq!(row, &[0u32; 8]);
            assert!(!r618ft_4f3350(
                row[0],
                [row[1], row[2], row[3], row[4], row[5], row[6]]
            ));
        }
        let all = [1u32; 6];
        assert!(r618ft_4f3350(0x1000_0000, all));
        for zero_at in 0..6 {
            let mut p = all;
            p[zero_at] = 0;
            assert!(!r618ft_4f3350(0x1000_0000, p));
        }
        assert!(!r618ft_4f3350(0, all));
    }

    #[test]
    fn r618ft_511690_dump_queues_and_callback_registrations() {
        r618ft_anchor(R618FT_CODE[3], 0x0C, &[0x00, 0x1A, 0x44, 0x00]);
        r618ft_anchor(R618FT_CODE[3], 0x11, &[0x90, 0x3B, 0x85, 0x00]);
        r618ft_anchor(R618FT_CODE[3], 0x1C, &[0xB9, 0x64, 0x00, 0x00, 0x00]);
        r618ft_anchor(R618FT_CODE[3], 0x3D, &[0x94, 0x3B, 0x85, 0x00]);
        assert_eq!(
            R618FT_511690_QUEUE0,
            [
                0x05C3_3A80,
                0x032A_3A80,
                0x0335_3A80,
                0x032C_3A80,
                0x032A_3A80,
                0,
                0x0322_3A80
            ]
        );
        assert_eq!(
            R618FT_511690_QUEUE1,
            [
                0x05C3_0878,
                0x032A_0878,
                0x0335_0878,
                0x032C_0878,
                0x032A_0878,
                0,
                0x0322_0878
            ]
        );
        assert_eq!(R618FT_511690_CB0, 0x0044_1A00);
        assert_eq!(R618FT_511690_CB1, 0x0051_1620);
        assert_eq!(R618FT_511690_CB2, 0x0051_1660);
        let mut got = Vec::new();
        let ret = r618ft_511690(R618FT_511690_QUEUE0[0], R618FT_511690_QUEUE1[0], |r| {
            got.push(r);
            got.len() as u32
        });
        assert_eq!(ret, 3);
        assert_eq!(
            got,
            vec![
                R618ftTimerReg {
                    queue: 0x05C3_3A80,
                    priority: 6,
                    callback: 0x0044_1A00,
                    arg: 0
                },
                R618ftTimerReg {
                    queue: 0x05C3_3A80,
                    priority: 0x64,
                    callback: 0x0051_1620,
                    arg: 0
                },
                R618ftTimerReg {
                    queue: 0x05C3_0878,
                    priority: 0x64,
                    callback: 0x0051_1660,
                    arg: 0
                },
            ]
        );
        // every dump's queue pair is non-zero except the dialog capture (both 0)
        for (i, (q0, q1)) in R618FT_511690_QUEUE0
            .iter()
            .zip(R618FT_511690_QUEUE1.iter())
            .enumerate()
        {
            assert_eq!(*q0 == 0, i == 5);
            assert_eq!(*q1 == 0, i == 5);
        }
    }

    #[test]
    fn r618ft_45ed40_dump_globals_and_record_field_init() {
        r618ft_anchor(R618FT_CODE[4], 0x11, &[0x3D, 0x02]);
        r618ft_anchor(R618FT_CODE[4], 0x1A, &[0x40, 0x00]);
        r618ft_anchor(R618FT_CODE[4], 0x22, &[0x14, 0x17, 0x68, 0x00]);
        r618ft_anchor(R618FT_CODE[4], 0x34, &[0x18, 0x17, 0x68, 0x00]);
        r618ft_anchor(R618FT_CODE[4], 0x3B, &[0x14, 0x17, 0x68, 0x00]);
        assert_eq!(R618FT_45ED40_HEIGHT, 573);
        assert_eq!(R618FT_45ED40_WIDTH, 64);
        for row in &R618FT_45ED40_DUMP_GLOBALS {
            assert_eq!(row, &[0u32, 0]);
        }
        let mut rec = [0xAAu8; 0x88];
        let mut w = 0u16;
        let mut d = 0u32;
        let ret = r618ft_45ed40(&mut rec, &mut w, &mut d);
        assert_eq!(&ret[12..14], &[0x3D, 0x02]);
        assert_eq!(&ret[14..16], &[0x40, 0x00]);
        assert_eq!(&ret[0x7C..0x80], &0x0068_1714u32.to_le_bytes());
        assert_eq!(&ret[0x84..0x88], &0x0068_1718u32.to_le_bytes());
        assert_eq!(w, 1);
        assert_eq!(d, 1);
        assert!(rec[16..0x7C].iter().all(|&b| b == 0xAA));
        assert!(rec[0x80..0x84].iter().all(|&b| b == 0xAA));
        assert!(rec[..12].iter().all(|&b| b == 0xAA));
    }

    #[test]
    fn r618ft_45fcc0_dump_base_zero_two_frame_args() {
        r618ft_anchor(R618FT_CODE[5], 0x06, &[0x68, 0x5A, 0x4B, 0x00, 0xFF]);
        r618ft_anchor(R618FT_CODE[5], 0x0B, &[0xB9, 0x0F, 0, 0, 0]);
        r618ft_anchor(R618FT_CODE[5], 0x15, &[0xA1, 0x20, 0x17, 0x68, 0x00]);
        r618ft_anchor(R618FT_CODE[5], 0x1F, &[0x05, 0x13, 0x01, 0x00, 0x00]);
        r618ft_anchor(R618FT_CODE[5], 0x3F, &[0x05, 0x14, 0x01, 0x00, 0x00]);
        assert_eq!(R618FT_45FCC0_DWORD_681720, [0u32; 7]);
        let mut calls = Vec::new();
        let ret = r618ft_45fcc0(0, |a| {
            calls.push(a);
            if calls.len() == 1 {
                0
            } else {
                0x1234
            }
        });
        assert_eq!(ret, 0x1234);
        assert_eq!(
            calls,
            vec![
                R618ftFrameArgs {
                    a1: 0x113,
                    a2: 0x18A,
                    a3: 0x0F,
                    a4: 0x153,
                    a5: -16_757_926
                },
                R618ftFrameArgs {
                    a1: 0x114,
                    a2: 0x18B,
                    a3: 0x0D,
                    a4: 0x151,
                    a5: -1
                },
            ]
        );
        let mut calls2 = Vec::new();
        let _ = r618ft_45fcc0(0x100, |a| {
            calls2.push(a);
            0
        });
        assert_eq!(calls2[0].a1, 0x213);
        assert_eq!(calls2[1].a1, 0x214);
    }

    #[test]
    fn r618ft_55a9a0_dump_state_env_name_and_bang_prefix() {
        r618ft_anchor(R618FT_CODE[6], 0x03, &[0x80, 0x38, 0x21]);
        r618ft_anchor(
            R618FT_CODE[6],
            0x09,
            &[0x83, 0x3D, 0x1C, 0x3D, 0x5C, 0x00, 0x00],
        );
        r618ft_anchor(
            R618FT_CODE[6],
            0x12,
            &[0xC7, 0x05, 0x1C, 0x3D, 0x5C, 0x00, 0x01, 0, 0, 0],
        );
        r618ft_anchor(R618FT_CODE[6], 0x2E, &[0xB8, 0x88, 0xA7, 0x5A, 0x00]);
        assert_eq!(R618FT_55A9A0_ENV, b"THRASH_DRIVERNAME");
        for row in &R618FT_55A9A0_DUMP_STATE {
            assert_eq!(row, &[1u32, 0]);
        }
        // "!"-prefixed: never calls getenv, strips the bang.
        let mut state = R618ft55a9a0State {
            initialized: 1,
            module: 0,
        };
        let env_calls = RefCell::new(0u32);
        let unloads = RefCell::new(0u32);
        let loaded = RefCell::new(Vec::<Vec<u8>>::new());
        let ret = r618ft_55a9a0(
            b"!thrash",
            |_| {
                *env_calls.borrow_mut() += 1;
                None
            },
            &mut state,
            || *unloads.borrow_mut() += 1,
            |n| {
                loaded.borrow_mut().push(n.to_vec());
                42
            },
        );
        assert_eq!(ret, 42);
        assert_eq!(*env_calls.borrow(), 0);
        assert_eq!(*unloads.borrow(), 0);
        assert_eq!(*loaded.borrow(), vec![b"thrash".to_vec()]);
        assert_eq!(state.initialized, 1);
        assert_eq!(state.module, 0);
        // env found: uses the env value and passes THRASH_DRIVERNAME.
        let mut state2 = R618ft55a9a0State {
            initialized: 0,
            module: 0,
        };
        let seen_key = RefCell::new(Vec::<u8>::new());
        let loaded2 = RefCell::new(Vec::<Vec<u8>>::new());
        let ret2 = r618ft_55a9a0(
            b"nfs4.exe",
            |key| {
                seen_key.borrow_mut().extend_from_slice(key);
                Some(b"thrash3d".to_vec())
            },
            &mut state2,
            || panic!("no module, no unload"),
            |n| {
                loaded2.borrow_mut().push(n.to_vec());
                1
            },
        );
        assert_eq!(ret2, 1);
        assert_eq!(state2.initialized, 1);
        assert_eq!(*seen_key.borrow(), b"THRASH_DRIVERNAME".to_vec());
        assert_eq!(*loaded2.borrow(), vec![b"thrash3d".to_vec()]);
        // env missing: falls back to the original argument.
        let mut state3 = R618ft55a9a0State {
            initialized: 1,
            module: 0,
        };
        let loaded3 = RefCell::new(Vec::<Vec<u8>>::new());
        let _ = r618ft_55a9a0(
            b"zz.dll",
            |_| None,
            &mut state3,
            || panic!("no module, no unload"),
            |n| {
                loaded3.borrow_mut().push(n.to_vec());
                0
            },
        );
        assert_eq!(*loaded3.borrow(), vec![b"zz.dll".to_vec()]);
        // a loaded module triggers unload once before load.
        let mut state4 = R618ft55a9a0State {
            initialized: 1,
            module: 7,
        };
        let unloads4 = RefCell::new(0u32);
        let loaded4 = RefCell::new(Vec::<Vec<u8>>::new());
        let _ = r618ft_55a9a0(
            b"!next",
            |_| unreachable!(),
            &mut state4,
            || *unloads4.borrow_mut() += 1,
            |n| {
                assert_eq!(*unloads4.borrow(), 1);
                loaded4.borrow_mut().push(n.to_vec());
                0
            },
        );
        assert_eq!(*unloads4.borrow(), 1);
        assert_eq!(*loaded4.borrow(), vec![b"next".to_vec()]);
    }

    #[test]
    fn r618ft_566800_dump_table_sar24_and_lock_paths() {
        r618ft_anchor(
            R618FT_CODE[7],
            0x03,
            &[0x80, 0x3D, 0x70, 0xF3, 0x9E, 0x00, 0x00],
        );
        r618ft_anchor(
            R618FT_CODE[7],
            0x36,
            &[0x8B, 0x04, 0x85, 0xE2, 0xF3, 0x9E, 0x00],
        );
        r618ft_anchor(R618FT_CODE[7], 0x3D, &[0xC1, 0xF8, 0x18]);
        assert_eq!(R618FT_566800_BYTE_9EF370, [1u8; 7]);
        for (i, &word) in R618FT_566800_REC0.iter().enumerate() {
            let events = RefCell::new(Vec::<&'static str>::new());
            let ret = r618ft_566800(
                R618FT_566800_BYTE_9EF370[i],
                -1,
                || events.borrow_mut().push("lock"),
                || events.borrow_mut().push("unlock"),
                |arg| {
                    events.borrow_mut().push("lookup");
                    assert_eq!(arg, -1);
                    0
                },
                std::slice::from_ref(&word),
            );
            assert_eq!(ret, (word as i32) >> 24, "dump {i}");
            assert_eq!(*events.borrow(), vec!["lock", "lookup", "unlock"]);
        }
        assert_eq!((R618FT_566800_REC0[0] as i32) >> 24, 7);
        assert_eq!((R618FT_566800_REC0[2] as i32) >> 24, 12);
        assert_eq!((R618FT_566800_REC0[5] as i32) >> 24, 37);
        assert_eq!((R618FT_566800_REC0[6] as i32) >> 24, 0);
        // index 1 reads table[25] from the same stride.
        let mut table = vec![0u32; 26];
        table[25] = R618FT_566800_REC1[3];
        let ret = r618ft_566800(
            1,
            12345,
            || {},
            || {},
            |arg| {
                assert_eq!(arg, 12345);
                1
            },
            &table,
        );
        assert_eq!(ret, 22);
        assert_eq!((R618FT_566800_REC1[0] as i32) >> 24, 14);
        assert_eq!((R618FT_566800_REC1[4] as i32) >> 24, 24);
        assert_eq!((R618FT_566800_REC1[5] as i32) >> 24, 75);
        assert_eq!((R618FT_566800_REC1[6] as i32) >> 24, 37);
        // disabled flag: -10, no lock/lookup.
        let hit = RefCell::new(false);
        let ret = r618ft_566800(
            0,
            0,
            || *hit.borrow_mut() = true,
            || *hit.borrow_mut() = true,
            |_| {
                *hit.borrow_mut() = true;
                0
            },
            &[],
        );
        assert_eq!(ret, -10);
        assert!(!*hit.borrow());
        // negative lookup: -8 after lock+unlock.
        let events = RefCell::new(Vec::<&'static str>::new());
        let ret = r618ft_566800(
            1,
            0,
            || events.borrow_mut().push("lock"),
            || events.borrow_mut().push("unlock"),
            |_| {
                events.borrow_mut().push("lookup");
                -8
            },
            &[],
        );
        assert_eq!(ret, -8);
        assert_eq!(*events.borrow(), vec!["lock", "lookup", "unlock"]);
    }

    #[test]
    fn r618ft_56cba0_dump_colors_make_16_entry_ramp() {
        r618ft_anchor(R618FT_CODE[8], 0x0B, &[0xF7, 0xC3, 0x00, 0x00, 0x00, 0xFF]);
        r618ft_anchor(R618FT_CODE[8], 0x13, &[0xBF, 0x0F, 0, 0, 0]);
        r618ft_anchor(R618FT_CODE[8], 0x37, &[0x83, 0xFE, 0x10]);
        r618ft_anchor(R618FT_CODE[8], 0x46, &[0x81, 0xE3, 0xFF, 0xFF, 0xFF, 0x00]);
        let mut out = [0u32; 16];
        let ret = r618ft_56cba0(0x0728_7FFF, 0x0C50_7FFF, &mut out);
        assert_eq!(ret, out[15]);
        assert_eq!(out[0], 0x0C50_7FFF);
        assert_eq!(out[1], 0x0B4D_7FFF);
        assert_eq!(out[8], 0x093A_7FFF);
        assert_eq!(out[14], 0x072A_7FFF);
        assert_eq!(out[15], 0x0728_7FFF);
        // alpha ramps 0x0C -> 0x07 over the dumped pairfinal/gstatecheck2 words.
        let mut out2 = [0u32; 16];
        r618ft_56cba0(0xFFEE_DDCC, 0x0011_2233, &mut out2);
        // high byte of a3 is 0 -> a3 := a2 & 0x00FFFFFF = 0x00EEDDCC
        assert_eq!(out2[0], 0x00EE_DDCC);
        assert_eq!(out2[1], 0x11EE_DDCC);
        assert_eq!(out2[14], 0xEEEE_DDCC);
        assert_eq!(out2[15], 0xFFEE_DDCC);
        // direct channel clamp check for the helper
        assert_eq!(r618ft_56ca50(0, 0, 15, 0xFF00_0000), 0xFF00_0000);
        assert_eq!(r618ft_56ca50(0xFFFF_FFFF, 15, 0, 0), 0xFFFF_FFFF);
    }

    #[test]
    fn r618ft_418f10_dump_coefficients_times_ten() {
        r618ft_anchor(
            R618FT_CODE[9],
            0x20,
            &[0x8B, 0x14, 0x85, 0x74, 0xCE, 0x5C, 0x00],
        );
        r618ft_anchor(
            R618FT_CODE[9],
            0x35,
            &[0x89, 0x14, 0x85, 0x74, 0xCE, 0x5C, 0x00],
        );
        assert_eq!(
            R618FT_418F10_DUMP_VALUES,
            [
                [1, -3, -3],
                [1, 1, -3],
                [1, -3, -3],
                [1, 1, -3],
                [1, 1, -3],
                [0, 0, 0],
                [1, 1, -3]
            ]
        );
        for row in &R618FT_418F10_DUMP_VALUES {
            let mut v = *row;
            r618ft_418f10(&mut v);
            assert_eq!(v, [row[0] * 10, row[1] * 10, row[2] * 10]);
        }
        let mut v = [1, 1, -3];
        assert_eq!(r618ft_418f10(&mut v), &[10, 10, -30]);
        let mut z = [0, 0, 0];
        r618ft_418f10(&mut z);
        assert_eq!(z, [0, 0, 0]);
        let mut big = [i32::MAX, i32::MIN, 1];
        let before = big;
        r618ft_418f10(&mut big);
        assert_eq!(
            big,
            [before[0].wrapping_mul(10), before[1].wrapping_mul(10), 10]
        );
    }

    #[test]
    fn r618ft_43dd90_dump_cursor_and_slot_pop() {
        r618ft_anchor(R618FT_CODE[10], 0x08, &[0x8B, 0x15, 0x4C, 0x19, 0x66, 0x00]);
        r618ft_anchor(
            R618FT_CODE[10],
            0x23,
            &[0x83, 0x3C, 0x95, 0xB0, 0x3C, 0x7C, 0x00, 0x00],
        );
        r618ft_anchor(
            R618FT_CODE[10],
            0x35,
            &[0x8B, 0x04, 0x95, 0xB0, 0x3C, 0x7C, 0x00],
        );
        r618ft_anchor(R618FT_CODE[10], 0x43, &[0x89, 0x15, 0x4C, 0x19, 0x66, 0x00]);
        assert_eq!(R618FT_43DD90_DUMP_CURSOR, [4, 4, 4, 4, 4, 0, 4]);
        assert_eq!(
            R618FT_43DD90_DUMP_SLOTS,
            [
                [1, 6, 3, 2],
                [1, 6, 3, 2],
                [1, 6, 3, 2],
                [1, 6, 3, 2],
                [1, 6, 3, 2],
                [2, 6, 3, 1],
                [2, 6, 3, 1]
            ]
        );
        // pairfinal: cursor 4 is exhausted -> 0 and stays 4.
        let mut cur = R618FT_43DD90_DUMP_CURSOR[0];
        assert_eq!(r618ft_43dd90(0, &mut cur, &R618FT_43DD90_DUMP_SLOTS[0]), 0);
        assert_eq!(cur, 4);
        // a1 != 0 restarts and yields the full 1,6,3,2 sequence.
        let mut seq = Vec::new();
        cur = R618FT_43DD90_DUMP_CURSOR[0];
        for k in 0..5 {
            seq.push(r618ft_43dd90(
                if k == 0 { 1 } else { 0 },
                &mut cur,
                &R618FT_43DD90_DUMP_SLOTS[0],
            ));
            assert_eq!(cur, if k < 4 { (k + 1) as i32 } else { 4 });
        }
        assert_eq!(seq, vec![1, 6, 3, 2, 0]);
        // dialog capture: cursor 0 with [2,6,3,1] -> 2 first.
        let mut cur2 = R618FT_43DD90_DUMP_CURSOR[5];
        assert_eq!(cur2, 0);
        let mut seq2 = Vec::new();
        loop {
            let v = r618ft_43dd90(0, &mut cur2, &R618FT_43DD90_DUMP_SLOTS[5]);
            if v == 0 {
                break;
            }
            seq2.push(v);
        }
        assert_eq!(seq2, vec![2, 6, 3, 1]);
        assert_eq!(cur2, 4);
        // zero slots are skipped, cursor still advances past the hit.
        let slots = [0, 0, 5, 0];
        let mut cur3 = 0;
        assert_eq!(r618ft_43dd90(0, &mut cur3, &slots), 5);
        assert_eq!(cur3, 3);
    }

    #[test]
    fn r618ft_464bf0_dump_zero_global_and_scratch_slice() {
        r618ft_anchor(R618FT_CODE[11], 0x0D, &[0xBB, 0x50, 0x01, 0x00, 0x00]);
        r618ft_anchor(R618FT_CODE[11], 0x12, &[0xB8, 0x68, 0x23, 0x68, 0x00]);
        r618ft_anchor(R618FT_CODE[11], 0x37, &[0xBB, 0x68, 0x23, 0x68, 0x00]);
        r618ft_anchor(R618FT_CODE[11], 0x45, &[0xB8, 0x68, 0x23, 0x68, 0x00]);
        assert_eq!(R618FT_464BF0_GLOBAL, 0x0068_2368);
        assert_eq!(R618FT_464BF0_GLOBAL_LEN, 0x150);
        assert_eq!(R618FT_464BF0_DUMP_GLOBAL_WORDS.len(), 84);
        assert!(R618FT_464BF0_DUMP_GLOBAL_WORDS.iter().all(|&w| w == 0));
        let a1 = [0xAAAA_0000u32, 0x1111_2222, 0x3333_4444, 0x5555_6666];
        let mut scratch = [0x5555_5555u32; 27];
        let mut global = [0xFFu8; 0x150];
        let seen = RefCell::new(Vec::<u32>::new());
        let ret = r618ft_464bf0(
            &a1,
            3,
            &mut scratch,
            &mut global,
            |src, s| {
                seen.borrow_mut().push(src[0]);
                assert_eq!(src[0], 0x1111_2222);
                assert_eq!(src.len(), 3);
                assert!(s.iter().all(|&w| w == 0x5555_5555));
                s[0] = 0x0101_0101;
                s[16] = 0x2222_2222;
                s[26] = 0x3333_3333;
            },
            |s, g| {
                assert_eq!(s.len(), 27 - 16);
                assert_eq!(s[0], 0x2222_2222);
                assert_eq!(s[10], 0x3333_3333);
                assert_eq!(s[13 - 13], 0x2222_2222);
                g[12..16].copy_from_slice(&s[0].to_le_bytes());
            },
        );
        assert_eq!(seen.borrow().as_slice(), &[0x1111_2222u32]);
        assert_eq!(&ret[12..16], &0x2222_2222u32.to_le_bytes());
        assert!(ret[..12].iter().all(|&b| b == 0));
        assert!(ret[16..].iter().all(|&b| b == 0));
        assert!(global[..12].iter().all(|&b| b == 0));
        assert!(global[16..].iter().all(|&b| b == 0));
        // a2 = 0 starts emission at scratch[13].
        let mut scratch2 = [0u32; 27];
        for (i, w) in scratch2.iter_mut().enumerate() {
            *w = 0x8000_0000 + i as u32;
        }
        let mut global2 = [0xAAu8; 0x150];
        let _ = r618ft_464bf0(
            &a1,
            0,
            &mut scratch2,
            &mut global2,
            |_, _| {},
            |s, g| {
                assert_eq!(s.len(), 14);
                assert_eq!(s[0], 0x8000_0000 + 13);
                assert_eq!(s[13], 0x8000_0000 + 26);
                g[0..4].copy_from_slice(&s[0].to_le_bytes());
            },
        );
        assert_eq!(&global2[0..4], &(0x8000_0000u32 + 13).to_le_bytes());
        assert!(global2[4..].iter().all(|&b| b == 0));
    }

    #[test]
    fn r618ft_47bf30_four_word_copies_and_zero_return() {
        r618ft_anchor(R618FT_CODE[12], 0x13, &[0x66, 0x8B, 0x50, 0x0C]);
        r618ft_anchor(R618FT_CODE[12], 0x1A, &[0x66, 0x89, 0x50, 0x28]);
        r618ft_anchor(R618FT_CODE[12], 0x21, &[0x66, 0x8B, 0x50, 0x0E]);
        r618ft_anchor(R618FT_CODE[12], 0x28, &[0x66, 0x89, 0x50, 0x26]);
        r618ft_anchor(R618FT_CODE[12], 0x2F, &[0x66, 0x8B, 0x50, 0x5A]);
        r618ft_anchor(R618FT_CODE[12], 0x36, &[0x66, 0x89, 0x50, 0x2C]);
        r618ft_anchor(R618FT_CODE[12], 0x3D, &[0x66, 0x8B, 0x50, 0x58]);
        r618ft_anchor(R618FT_CODE[12], 0x44, &[0x66, 0x89, 0x50, 0x2A]);
        r618ft_anchor(R618FT_CODE[12], 0x48, &[0x31, 0xC0]);
        let mut a = [0u16; 46];
        for (i, w) in a.iter_mut().enumerate() {
            *w = (i as u16) * 3 + 1;
        }
        let src = a;
        let ret = r618ft_47bf30(&mut a);
        assert_eq!(ret, 0);
        assert_eq!(a[20], src[6]);
        assert_eq!(a[19], src[7]);
        assert_eq!(a[22], src[45]);
        assert_eq!(a[21], src[44]);
        assert_eq!(a[20], 19);
        assert_eq!(a[19], 22);
        assert_eq!(a[22], 136);
        assert_eq!(a[21], 133);
        for i in 0..46 {
            if !(19..=22).contains(&i) {
                assert_eq!(a[i], src[i], "index {i}");
            }
        }
        // second application is idempotent (sources 6/7/44/45 are untouched)
        let before = a;
        r618ft_47bf30(&mut a);
        assert_eq!(a, before);
    }

    #[test]
    fn r618ft_4a8640_dump_format_and_dialog_arguments() {
        r618ft_anchor(R618FT_CODE[13], 0x16, &[0x68, 0x5E, 0x80, 0x59, 0x00]);
        r618ft_anchor(R618FT_CODE[13], 0x1B, &[0x68, 0xD0, 0x14, 0x74, 0x00]);
        r618ft_anchor(R618FT_CODE[13], 0x28, &[0x6A, 0x00, 0x6A, 0x00, 0x6A, 0x01]);
        r618ft_anchor(R618FT_CODE[13], 0x2E, &[0xB9, 0x10, 0x8C, 0x5B, 0x00]);
        r618ft_anchor(R618FT_CODE[13], 0x38, &[0x6A, 0x00]);
        r618ft_anchor(R618FT_CODE[13], 0x3A, &[0xBA, 0x08, 0x8C, 0x5B, 0x00]);
        assert_eq!(R618FT_4A8640_FMT, b"Min Value %d, Max Value %d");
        assert_eq!(R618FT_4A8640_FMT_ADDR, 0x0059_805E);
        assert_eq!(R618FT_4A8640_BUF, 0x0074_14D0);
        assert_eq!(R618FT_4A8640_WARNING_PTR, 0x0059_813C);
        assert_eq!(R618FT_4A8640_BUFFER_PTR, 0x0074_14D0);
        assert_eq!(R618FT_4A8640_OK_PTR, 0x0059_8145);
        assert_eq!(R618FT_4A8640_DUMP_BUF_FIRST, [0u8; 7]);
        let mut text = vec![1u8, 2, 3];
        let got = RefCell::new(Vec::new());
        let ret = r618ft_4a8640(-5, 10, &mut text, |a| {
            got.borrow_mut().push(a);
            7
        });
        assert_eq!(text, b"Min Value -5, Max Value 10\0".to_vec());
        assert_eq!(ret, 7);
        assert_eq!(
            *got.borrow(),
            vec![R618ft481a00Args {
                a1: 2,
                a2: 0x005B_8C08,
                a3: 0x005B_8C10,
                a4: 1,
                a5: 0,
                a6: 1,
                a7: 0,
                a8: 0,
            }]
        );
        let mut text2 = Vec::new();
        let _ = r618ft_4a8640(0, 100, &mut text2, |_| 0);
        assert_eq!(text2, b"Min Value 0, Max Value 100\0".to_vec());
    }
}
