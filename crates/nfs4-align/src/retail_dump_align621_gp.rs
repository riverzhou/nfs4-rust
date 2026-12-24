//! Round 621 Batch GP -- dump-numeric alignment of 14 functions (125-127 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! Global/table values quoted in the tests were read through the same kit.

#![allow(dead_code)]

pub const R621GP_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R621GP_NAMES: [&str; 14] = [
    "sub_4B7170",
    "sub_418B30",
    "sub_4EC200",
    "sub_51B4B0",
    "sub_565D00",
    "sub_403C50",
    "sub_418CE0",
    "sub_418F60",
    "sub_4CEF70",
    "sub_4D1240",
    "sub_5027C0",
    "sub_518240",
    "sub_525930",
    "sub_565298",
];

pub const R621GP_EAS: [u32; 14] = [
    0x004B7170, 0x00418B30, 0x004EC200, 0x0051B4B0, 0x00565D00, 0x00403C50, 0x00418CE0, 0x00418F60,
    0x004CEF70, 0x004D1240, 0x005027C0, 0x00518240, 0x00525930, 0x00565298,
];

pub const R621GP_SIZES: [u16; 14] = [
    125, 126, 126, 126, 126, 127, 127, 127, 127, 127, 127, 127, 127, 127,
];

pub const R621GP_CODE_SHA256: [&str; 14] = [
    "9b6992806443c989d883cd5c9c5bc8cc549b5ce53ca01cff185ed12753e93a03",
    "b1ca409dcecf97e30c52cc9282980948d1a2588dd3b7aae58206f2d83cfd7bab",
    "246e21280383e9ad104257f96808204d95e75ef277a24c84860f5228e9b4f006",
    "3970c2e50ece0332edd03b6adddd18811bdbaa4ad6f21c63e9eee03eadab0188",
    "47f8f2625638505d7a8e601b9d56872f3af7d41fa412a9a6de904ed5d9c19a52",
    "2d012f4b317e4dd784cab0f8a4bf6e2ba3108128f8ef424f457c9aa3cf82b019",
    "8ab0dc47f8622442d98b215c8048efbaf055ae64b9426764c414179b84de2e22",
    "2d012f4b317e4dd784cab0f8a4bf6e2ba3108128f8ef424f457c9aa3cf82b019",
    "3d52ad88420fbe1536bf64b6133432602b75fac4fdab6b10ccc5e31c69bac8d4",
    "e4b9b8a66ea23e6db4dbea6bbfc5bcbfc5ffc4d58c5fa21005ad0d8cb51bebe3",
    "4f51022a9b9df9fc0f4840502cae3aff258ca2f8a88b5a64fb517528414c5869",
    "e0cd611c918c25979b149739b1a404a915e436c208e97018ffce0f553062ed0e",
    "5e19b6cd59f9a4f3f1f13e980327cceb1100a21e7d75f3b6d4083580eea07731",
    "d7f275893a254f1ecafa81037beeb2c1fd3103d29b8ea1c833b3ea1fdad24002",
];

pub const R621GP_CODE_FNV64: [u64; 14] = [
    0x41A7304A789C065E,
    0xD832F9A40156545C,
    0x2398A9579C22961C,
    0xA25BD002905C6E27,
    0xF2B6C5F11011256C,
    0x7923E8F2B60200E3,
    0x381BC3992BC6A07D,
    0x7923E8F2B60200E3,
    0x099BAB0BA7EAD7F0,
    0xE25B16FCB20EADC8,
    0xC9F64C26B7B0B502,
    0x4D8BE96D0A45B2A0,
    0xDF37C21B16E3A48C,
    0x0F892CFA990F5C15,
];

pub const R621GP_CODE: [&[u8]; 14] = [
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0xAC, 0x00, 0x00, 0x00, 0x81, 0xED, 0x82,
        0x00, 0x00, 0x00, 0xA1, 0x40, 0x4B, 0x7C, 0x00, 0x89, 0x45, 0x7E, 0x8D, 0x4D, 0xD6, 0xBA,
        0xDC, 0x4C, 0x7C, 0x00, 0x31, 0xDB, 0x31, 0xC0, 0xE8, 0x55, 0x9F, 0xF9, 0xFF, 0x83, 0x7D,
        0xE2, 0x00, 0x74, 0x21, 0x8B, 0x45, 0xE2, 0x50, 0x8B, 0x45, 0x7E, 0xE8, 0xD3, 0xB5, 0xFB,
        0xFF, 0x50, 0x68, 0x90, 0x89, 0x59, 0x00, 0x68, 0x80, 0x1A, 0x74, 0x00, 0xE8, 0xC3, 0xEC,
        0x08, 0x00, 0x83, 0xC4, 0x10, 0xEB, 0x1B, 0x8B, 0x45, 0x7E, 0xE8, 0xB6, 0xB5, 0xFB, 0xFF,
        0x50, 0x68, 0x95, 0x89, 0x59, 0x00, 0x68, 0x80, 0x1A, 0x74, 0x00, 0xE8, 0xA6, 0xEC, 0x08,
        0x00, 0x83, 0xC4, 0x0C, 0xB8, 0x80, 0x1A, 0x74, 0x00, 0x8D, 0xA5, 0x82, 0x00, 0x00, 0x00,
        0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x31, 0xD2, 0x89, 0x55, 0xF8,
        0xEB, 0x1E, 0x8B, 0x45, 0xFC, 0xF6, 0x80, 0xF8, 0x01, 0x00, 0x00, 0x20, 0x74, 0x0C, 0x8B,
        0x45, 0xFC, 0x83, 0xB8, 0xEC, 0x06, 0x00, 0x00, 0x01, 0x74, 0x2E, 0x8B, 0x45, 0xF8, 0xFF,
        0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x03, 0x7D, 0x44, 0x8B, 0x45, 0xF8, 0x8B, 0x04, 0x85, 0x2C,
        0xCE, 0x5C, 0x00, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x74, 0xE1, 0x8B, 0x45, 0xF8,
        0x83, 0x3C, 0x85, 0x38, 0xCE, 0x5C, 0x00, 0x07, 0x7E, 0xBC, 0xEB, 0xD2, 0x8B, 0x45, 0xF4,
        0xD9, 0x80, 0x04, 0x08, 0x00, 0x00, 0xD8, 0x0D, 0x80, 0x1E, 0x59, 0x00, 0xD9, 0x98, 0x04,
        0x08, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0x83, 0x2C, 0x85, 0xD4, 0xCE, 0x5C, 0x00, 0x07, 0xEB,
        0xB0, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x8B, 0x45, 0xF4,
        0xC7, 0x40, 0x04, 0xFF, 0x0F, 0x00, 0x00, 0x8B, 0x45, 0xF4, 0xC7, 0x40, 0x08, 0x00, 0x00,
        0x00, 0x00, 0x8B, 0x45, 0xF4, 0xC7, 0x40, 0x0C, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8,
        0x8B, 0x55, 0xF4, 0x89, 0x02, 0x31, 0xD2, 0x89, 0x55, 0xFC, 0xEB, 0x06, 0x8B, 0x45, 0xFC,
        0xFF, 0x45, 0xFC, 0x81, 0x7D, 0xFC, 0x00, 0x10, 0x00, 0x00, 0x7D, 0x32, 0x8B, 0x45, 0xFC,
        0xC1, 0xE0, 0x05, 0x03, 0x45, 0xF4, 0xC7, 0x40, 0x18, 0x80, 0x00, 0x80, 0x37, 0x8B, 0x45,
        0xFC, 0xC1, 0xE0, 0x05, 0x03, 0x45, 0xF4, 0xC7, 0x40, 0x1C, 0x00, 0xFF, 0x7F, 0x3F, 0x8B,
        0x45, 0xFC, 0xC1, 0xE0, 0x05, 0x03, 0x45, 0xF4, 0xC7, 0x40, 0x24, 0x00, 0x00, 0x00, 0x00,
        0xEB, 0xBF, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8,
        0x00, 0x74, 0x65, 0x8B, 0x45, 0xF8, 0xBA, 0xC8, 0x01, 0x00, 0x00, 0xE8, 0xBD, 0xC7, 0x02,
        0x00, 0xEB, 0x05, 0x8B, 0x45, 0xF8, 0xFF, 0x00, 0x8B, 0x45, 0xF8, 0x83, 0x38, 0x0F, 0x7D,
        0x49, 0x8B, 0x45, 0xF8, 0x8B, 0x00, 0xE8, 0x18, 0x3F, 0x04, 0x00, 0x89, 0x45, 0xFC, 0x8B,
        0x75, 0xFC, 0x85, 0xF6, 0x74, 0x35, 0x8B, 0x75, 0xFC, 0x8B, 0x45, 0xF8, 0x8B, 0x00, 0x01,
        0xC0, 0x89, 0xC7, 0xC1, 0xE7, 0x04, 0x29, 0xC7, 0x8B, 0x45, 0xF8, 0x83, 0xC0, 0x04, 0x01,
        0xC7, 0x57, 0x8A, 0x06, 0x88, 0x07, 0x3C, 0x00, 0x74, 0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6,
        0x02, 0x88, 0x47, 0x01, 0x83, 0xC7, 0x02, 0x3C, 0x00, 0x75, 0xE8, 0x5F, 0xEB, 0xAA, 0x89,
        0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x83, 0xEC, 0x08, 0x8B, 0x4C, 0x24, 0x14, 0x8B, 0x5C, 0x24, 0x10, 0xC1, 0xE3, 0x03,
        0x8B, 0x54, 0x24, 0x18, 0x01, 0xCB, 0x89, 0xC8, 0x39, 0xD9, 0x73, 0x48, 0xD9, 0x40, 0x04,
        0xD8, 0x00, 0xD9, 0xC0, 0xDC, 0x0D, 0x54, 0xAA, 0x5A, 0x00, 0xDD, 0xD1, 0xDC, 0x05, 0x5C,
        0xAA, 0x5A, 0x00, 0xDD, 0xD9, 0xD9, 0x18, 0x8B, 0x08, 0x81, 0xE1, 0xFF, 0xFF, 0x0F, 0x00,
        0x83, 0xC0, 0x08, 0x81, 0xF9, 0xFF, 0x7F, 0x00, 0x00, 0x76, 0x28, 0x81, 0xF9, 0x00, 0x80,
        0x0F, 0x00, 0x73, 0x20, 0x81, 0xF9, 0x00, 0x00, 0x08, 0x00, 0x73, 0x11, 0x66, 0xC7, 0x02,
        0xFF, 0x7F, 0x83, 0xC2, 0x02, 0x39, 0xD8, 0x72, 0xB8, 0x83, 0xC4, 0x08, 0x5B, 0xC3, 0x66,
        0xC7, 0x02, 0x00, 0x80, 0xEB, 0xED, 0x66, 0x89, 0x0A, 0x83, 0xC2, 0x02, 0x39, 0xD8, 0x72,
        0xA2, 0x83, 0xC4, 0x08, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B,
        0x90, 0xF8, 0x00, 0x00, 0x00, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1,
        0xE0, 0x02, 0x01, 0xC2, 0xA1, 0xA4, 0xF1, 0x64, 0x00, 0xC1, 0xE2, 0x02, 0x01, 0xD0, 0xB9,
        0x06, 0x00, 0x00, 0x00, 0x2B, 0x48, 0x44, 0x8B, 0x55, 0xFC, 0x3B, 0x8A, 0xC4, 0x05, 0x00,
        0x00, 0x7F, 0x11, 0x8B, 0x40, 0x48, 0x83, 0xC0, 0x07, 0x8B, 0x55, 0xFC, 0x3B, 0x82, 0xC4,
        0x05, 0x00, 0x00, 0x7D, 0x09, 0x83, 0x05, 0x9C, 0xCE, 0x5C, 0x00, 0x64, 0xEB, 0x20, 0x8B,
        0x45, 0xFC, 0x83, 0xB8, 0xC4, 0x05, 0x00, 0x00, 0x07, 0x7D, 0x0D, 0x83, 0x05, 0x98, 0xCE,
        0x5C, 0x00, 0x64, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0xC3, 0x83, 0x05, 0xA0, 0xCE, 0x5C, 0x00,
        0x64, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xC7,
        0x80, 0x04, 0x08, 0x00, 0x00, 0x0C, 0x93, 0x56, 0x41, 0x8B, 0x45, 0xF8, 0xE8, 0xF0, 0xF3,
        0xFF, 0xFF, 0xD9, 0x5D, 0xFC, 0x8B, 0x45, 0xF8, 0xD9, 0x80, 0x04, 0x08, 0x00, 0x00, 0xD8,
        0x5D, 0xFC, 0xDF, 0xE0, 0x9E, 0x76, 0x0C, 0x8B, 0x45, 0xFC, 0x8B, 0x55, 0xF8, 0x89, 0x82,
        0x04, 0x08, 0x00, 0x00, 0x83, 0x3D, 0xF0, 0x4C, 0x7C, 0x00, 0x00, 0x74, 0x12, 0x8B, 0x45,
        0xF8, 0x8A, 0x90, 0x07, 0x08, 0x00, 0x00, 0x80, 0xF2, 0x80, 0x88, 0x90, 0x07, 0x08, 0x00,
        0x00, 0x8B, 0x45, 0xF8, 0xF6, 0x80, 0xA9, 0x05, 0x00, 0x00, 0x02, 0x74, 0x12, 0x8B, 0x45,
        0xF8, 0x8A, 0x98, 0x07, 0x08, 0x00, 0x00, 0x80, 0xF3, 0x80, 0x88, 0x98, 0x07, 0x08, 0x00,
        0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B,
        0x90, 0xF8, 0x00, 0x00, 0x00, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1,
        0xE0, 0x02, 0x01, 0xC2, 0xA1, 0xA4, 0xF1, 0x64, 0x00, 0xC1, 0xE2, 0x02, 0x01, 0xD0, 0xB9,
        0x06, 0x00, 0x00, 0x00, 0x2B, 0x48, 0x44, 0x8B, 0x55, 0xFC, 0x3B, 0x8A, 0xC4, 0x05, 0x00,
        0x00, 0x7F, 0x11, 0x8B, 0x40, 0x48, 0x83, 0xC0, 0x07, 0x8B, 0x55, 0xFC, 0x3B, 0x82, 0xC4,
        0x05, 0x00, 0x00, 0x7D, 0x09, 0x83, 0x05, 0x9C, 0xCE, 0x5C, 0x00, 0x64, 0xEB, 0x20, 0x8B,
        0x45, 0xFC, 0x83, 0xB8, 0xC4, 0x05, 0x00, 0x00, 0x07, 0x7D, 0x0D, 0x83, 0x05, 0x98, 0xCE,
        0x5C, 0x00, 0x64, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0xC3, 0x83, 0x05, 0xA0, 0xCE, 0x5C, 0x00,
        0x64, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x24, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x25, 0x00,
        0x00, 0xFF, 0x00, 0xC1, 0xF8, 0x10, 0x89, 0x45, 0xDC, 0x8B, 0x45, 0xFC, 0x25, 0x00, 0xFF,
        0x00, 0x00, 0xC1, 0xF8, 0x08, 0x89, 0x45, 0xE0, 0x8B, 0x45, 0xFC, 0x25, 0xFF, 0x00, 0x00,
        0x00, 0x89, 0x45, 0xE4, 0xC7, 0x45, 0xE8, 0x80, 0x00, 0x00, 0x00, 0x8D, 0x55, 0xEC, 0x8D,
        0x45, 0xDC, 0xE8, 0xAD, 0xEF, 0x01, 0x00, 0x83, 0x7D, 0xF4, 0x50, 0x7D, 0x2E, 0xC7, 0x45,
        0xF4, 0x50, 0x00, 0x00, 0x00, 0x8D, 0x55, 0xDC, 0x8D, 0x45, 0xEC, 0xE8, 0x45, 0xF2, 0x01,
        0x00, 0x8B, 0x55, 0xDC, 0xC1, 0xE2, 0x10, 0x81, 0xCA, 0x00, 0x00, 0x00, 0xFF, 0x8B, 0x45,
        0xE0, 0xC1, 0xE0, 0x08, 0x09, 0xD0, 0x0B, 0x45, 0xE4, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0x8B,
        0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x8B, 0x55, 0xF4,
        0x8B, 0x45, 0xF8, 0x89, 0x04, 0x95, 0xC4, 0xBA, 0x7C, 0x00, 0x8B, 0x45, 0xF4, 0x8B, 0x04,
        0x85, 0xC4, 0xBA, 0x7C, 0x00, 0xDB, 0x05, 0x98, 0x3A, 0x85, 0x00, 0xD8, 0x58, 0x0C, 0xDF,
        0xE0, 0x9E, 0x75, 0x19, 0xA1, 0x98, 0x3A, 0x85, 0x00, 0x48, 0x89, 0x45, 0xFC, 0xDB, 0x45,
        0xFC, 0x8B, 0x45, 0xF4, 0x8B, 0x04, 0x85, 0xC4, 0xBA, 0x7C, 0x00, 0xD9, 0x58, 0x0C, 0x8B,
        0x45, 0xF4, 0x8B, 0x04, 0x85, 0xC4, 0xBA, 0x7C, 0x00, 0xDB, 0x05, 0x9C, 0x3A, 0x85, 0x00,
        0xD8, 0x58, 0x08, 0xDF, 0xE0, 0x9E, 0x75, 0x19, 0xA1, 0x9C, 0x3A, 0x85, 0x00, 0x48, 0x89,
        0x45, 0xFC, 0xDB, 0x45, 0xFC, 0x8B, 0x45, 0xF4, 0x8B, 0x04, 0x85, 0xC4, 0xBA, 0x7C, 0x00,
        0xD9, 0x58, 0x08, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x81, 0xB8,
        0x50, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x3F, 0x7C, 0x61, 0x8B, 0x45, 0xFC, 0x81, 0xB8,
        0x4C, 0x05, 0x00, 0x00, 0x00, 0x00, 0x40, 0x3F, 0x7C, 0x52, 0x8B, 0x45, 0xFC, 0xDB, 0x80,
        0x64, 0x04, 0x00, 0x00, 0xD9, 0xE1, 0xD8, 0x1D, 0xD0, 0xBD, 0x59, 0x00, 0xDF, 0xE0, 0x9E,
        0x76, 0x3C, 0x8B, 0x45, 0xFC, 0xD9, 0x80, 0x3C, 0x04, 0x00, 0x00, 0xD9, 0xE1, 0xD8, 0x1D,
        0xD4, 0xBD, 0x59, 0x00, 0xDF, 0xE0, 0x9E, 0x77, 0x26, 0x8B, 0x5D, 0xFC, 0x83, 0xC3, 0x14,
        0xD9, 0xEE, 0x8B, 0x45, 0xFC, 0x83, 0xC0, 0x14, 0xD9, 0x00, 0xD8, 0xC9, 0xD9, 0x40, 0x04,
        0xD8, 0xCA, 0xD9, 0x40, 0x08, 0xD8, 0xCB, 0xD9, 0x5B, 0x08, 0xD9, 0x5B, 0x04, 0xD9, 0x1B,
        0xDD, 0xC0, 0x89, 0xEC, 0x5D, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x31, 0xD2,
        0x89, 0x55, 0xFC, 0x8B, 0x55, 0xF8, 0xBB, 0x20, 0x00, 0x00, 0x00, 0xB8, 0x5D, 0x36, 0x85,
        0x00, 0x83, 0xC2, 0x04, 0xE8, 0xB9, 0x4D, 0x03, 0x00, 0x30, 0xE4, 0x88, 0x25, 0x7C, 0x36,
        0x85, 0x00, 0x8B, 0x45, 0xF8, 0x83, 0xC0, 0x24, 0x50, 0x8B, 0x45, 0xF8, 0x83, 0xC0, 0x04,
        0x50, 0xFF, 0x15, 0xA4, 0x5F, 0x82, 0x00, 0x83, 0xC4, 0x08, 0x89, 0x45, 0xFC, 0x8B, 0x45,
        0xF8, 0x83, 0x78, 0x54, 0x00, 0x74, 0x0B, 0x8B, 0x45, 0xFC, 0x31, 0xD2, 0x8B, 0x4D, 0xF8,
        0xFF, 0x51, 0x54, 0x83, 0x7D, 0xFC, 0x00, 0x75, 0x0C, 0xC7, 0x05, 0x90, 0x36, 0x85, 0x00,
        0x01, 0x00, 0x00, 0x00, 0xEB, 0x08, 0x31, 0xFF, 0x89, 0x3D, 0x90, 0x36, 0x85, 0x00, 0x89,
        0xEC, 0x5D, 0x5F, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x31, 0xD2, 0x89, 0x55, 0xFC, 0xEB, 0x30,
        0x8B, 0x45, 0xFC, 0x8B, 0x3C, 0x85, 0x84, 0xEE, 0x87, 0x00, 0x85, 0xFF, 0x74, 0x4A, 0x8B,
        0x45, 0xFC, 0x31, 0xD2, 0x89, 0x14, 0x85, 0x84, 0xEE, 0x87, 0x00, 0x8B, 0x45, 0xFC, 0x89,
        0x15, 0x7C, 0xEE, 0x87, 0x00, 0x89, 0x14, 0xC5, 0x28, 0xF3, 0x87, 0x00, 0x8B, 0x45, 0xFC,
        0xFF, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x02, 0x7D, 0x34, 0x8B, 0x45, 0xFC, 0x8B, 0x04, 0x85,
        0x54, 0xEE, 0x87, 0x00, 0xE8, 0x2C, 0x56, 0x02, 0x00, 0x85, 0xC0, 0x74, 0xE1, 0x8B, 0x45,
        0xFC, 0x83, 0x3C, 0xC5, 0x28, 0xF3, 0x87, 0x00, 0x00, 0x75, 0xAA, 0xEB, 0xD2, 0x8B, 0x45,
        0xFC, 0x89, 0x3D, 0x7C, 0xEE, 0x87, 0x00, 0x89, 0x3C, 0xC5, 0x28, 0xF3, 0x87, 0x00, 0xEB,
        0xC0, 0x89, 0xEC, 0x5D, 0x5F, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x52, 0x56, 0xA8, 0x08, 0x75, 0x12, 0xA8, 0x02, 0x75, 0x26, 0xA8, 0x04, 0x75, 0x3A,
        0xA8, 0x01, 0x75, 0x50, 0x31, 0xC0, 0x5E, 0x5A, 0x59, 0xC3, 0xA1, 0x10, 0x04, 0x9F, 0x00,
        0xBE, 0x00, 0x04, 0x00, 0x00, 0xA3, 0x18, 0x04, 0x9F, 0x00, 0x66, 0x89, 0x35, 0x50, 0x03,
        0x9F, 0x00, 0xEB, 0xE2, 0xA1, 0x08, 0x04, 0x9F, 0x00, 0xB9, 0x00, 0x02, 0x00, 0x00, 0xA3,
        0x18, 0x04, 0x9F, 0x00, 0x66, 0x89, 0x0D, 0x50, 0x03, 0x9F, 0x00, 0xEB, 0xCA, 0x53, 0xA1,
        0x0C, 0x04, 0x9F, 0x00, 0xBB, 0x00, 0x02, 0x00, 0x00, 0xA3, 0x18, 0x04, 0x9F, 0x00, 0x66,
        0x89, 0x1D, 0x50, 0x03, 0x9F, 0x00, 0x5B, 0xEB, 0xB0, 0xA1, 0x04, 0x04, 0x9F, 0x00, 0xBA,
        0x00, 0x01, 0x00, 0x00, 0xA3, 0x18, 0x04, 0x9F, 0x00, 0x66, 0x89, 0x15, 0x50, 0x03, 0x9F,
        0x00, 0x31, 0xC0, 0x5E, 0x5A, 0x59, 0xC3,
    ],
];

pub const R621GP_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[
        (0x26, 0x004510F0),
        (0x38, 0x00472780),
        (0x48, 0x00545E80),
        (0x55, 0x00472780),
        (0x65, 0x00545E80),
    ],
    &[],
    &[],
    &[(0x1A, 0x00547C8C), (0x33, 0x0055F400)],
    &[],
    &[],
    &[(0x1B, 0x004180F0)],
    &[],
    &[(0x3E, 0x004EDF60), (0x56, 0x004EE210)],
    &[],
    &[],
    &[(0x22, 0x0054D020)],
    &[(0x4F, 0x0054AFB0)],
    &[],
];
// total direct calls: 12

// ===================================================================================
// Per-function constants: all numeric values below were read from the seven dumps
// through kit (ranges sidecars). "x7" = identical in all seven dumps.
// ===================================================================================

// ---- sub_4B7170: %s%d / %s name formatting into 0x741A80 ----
pub const R621GP_4B7170_NAME_ID: u32 = 10; // dword_7C4B40 = 0xA x7
pub const R621GP_4B7170_DESC: [u32; 8] = [0, 1, 0, 0, 2, 0, 0, 0]; // 0x7C4CDC x7
pub const R621GP_4B7170_BUF_VA: u32 = 0x00741A80;
pub const R621GP_4B7170_FMT_A_VA: u32 = 0x00598990;
pub const R621GP_4B7170_FMT_B_VA: u32 = 0x00598995;
pub const R621GP_4B7170_FMT_A: &[u8] = b"%s%d\0";
pub const R621GP_4B7170_FMT_B: &[u8] = b"%s\0";
pub const R621GP_4B7170_BUF_ZERO_RUN: usize = 32; // 0x741A80 32 zero bytes x7

// ---- sub_418B30: 3-slot gate; scale f32 +0x804 by 0x591E80; --7 on 0x5CCED4 ----
pub const R621GP_418B30_GATE_BYTE_OFF: u32 = 0x1F8;
pub const R621GP_418B30_GATE_BYTE_MASK: u8 = 0x20;
pub const R621GP_418B30_MODE_OFF: u32 = 0x6EC;
pub const R621GP_418B30_MODE_VALUE: u32 = 1;
pub const R621GP_418B30_FIELD_OFF: u32 = 0x804;
pub const R621GP_418B30_LIMIT_MAX: i32 = 7;
pub const R621GP_418B30_SLOTS: usize = 3;
pub const R621GP_418B30_DECAY: i32 = 7;
pub const R621GP_418B30_SCALE_BITS: u32 = 0x3F000000; // 0.5f x7
pub const R621GP_418B30_PTR_VA: u32 = 0x005CCE2C;
pub const R621GP_418B30_LIMIT_VA: u32 = 0x005CCE38;
pub const R621GP_418B30_COUNTDOWN_VA: u32 = 0x005CCED4;
pub const R621GP_418B30_SCALE_VA: u32 = 0x00591E80;
pub const R621GP_418B30_PTRS: [[u32; 3]; 7] = [
    [0x665E90, 0x666964, 0x0],
    [0x0, 0x665E90, 0x6653BC],
    [0x0, 0x0, 0x0],
    [0x0, 0x666964, 0x666964],
    [0x0, 0x6653BC, 0x666964],
    [0x0, 0x0, 0x0],
    [0x0, 0x0, 0x666964],
];
pub const R621GP_418B30_LIMIT: [[i32; 3]; 7] = [
    [3, 6, 10],
    [10, 6, 3],
    [10, 10, 10],
    [10, 3, 3],
    [10, 2, 9],
    [0, 0, 0],
    [10, 10, 3],
];
pub const R621GP_418B30_COUNTDOWN: [[i32; 3]; 7] = [
    [-8, -9, 0],
    [0, -9, -8],
    [0, 0, 0],
    [0, -8, -4],
    [0, -8, -2],
    [0, 0, 0],
    [0, 0, -8],
];
// 9 mapped slot objects in 6 dumps all showed byte[+0x1F8]=0x0B, dword[+0x6EC]=0
pub const R621GP_418B30_MAPPED_SLOT_READS: usize = 9;
pub const R621GP_418B30_OBS_BYTE_1F8: u8 = 0x0B;
pub const R621GP_418B30_OBS_MODE: u32 = 0;
pub const R621GP_418B30_OBS_FIELD0_BITS: u32 = 0x4284CF88; // 66.4053345f pairfinal slot0
pub const R621GP_418B30_OBS_FIELD1_BITS: u32 = 0x427AC4C6; // 62.6921616f pairfinal slot1
pub const R621GP_418B30_OBS_FIELD0_HALF_BITS: u32 = 0x4204CF88;

// ---- sub_4EC200: 4096 records, stride 32, set +0x18/+0x1C/+0x24 ----
pub const R621GP_4EC200_MAGIC_COUNT: u32 = 0xFFF;
pub const R621GP_4EC200_RECORDS: usize = 0x1000;
pub const R621GP_4EC200_STRIDE: usize = 32;
pub const R621GP_4EC200_OFF_A: u32 = 0x18;
pub const R621GP_4EC200_OFF_B: u32 = 0x1C;
pub const R621GP_4EC200_OFF_C: u32 = 0x24;
pub const R621GP_4EC200_A_BITS: u32 = 0x37800080; // 1.5259022e-5f
pub const R621GP_4EC200_B_BITS: u32 = 0x3F7FFF00; // 0.99998474f
pub const R621GP_4EC200_BUF_BYTES: usize = 32 * 0x1000 + 8;
pub const R621GP_4EC200_RETURN: i32 = 4095;

// ---- sub_51B4B0: memset 456 then up to 15 x 30-byte name slots at +4 ----
pub const R621GP_51B4B0_ZERO_BYTES: u32 = 0x1C8; // 456
pub const R621GP_51B4B0_MAX_COUNT: u32 = 15;
pub const R621GP_51B4B0_SLOT_BASE: u32 = 4;
pub const R621GP_51B4B0_SLOT_STRIDE: u32 = 30;
pub const R621GP_51B4B0_SLOT_BYTES: usize = 456;
pub const R621GP_51B4B0_TABLE_COUNT_VA: u32 = 0x009EEB64;
pub const R621GP_51B4B0_TABLE_PTR_VA: u32 = 0x009EEB80;
pub const R621GP_51B4B0_OBS_COUNT: u32 = 0; // 7/7 dumps
pub const R621GP_51B4B0_OBS_TABLE: u32 = 0; // 7/7 dumps

// ---- sub_565D00: f32 pair -> 20-bit rounded word with sentinel clamp ----
pub const R621GP_565D00_SCALE_BITS: u64 = 0x3FE0000000000000; // 0.5 x7
pub const R621GP_565D00_BIAS_BITS: u64 = 0x4168000000000000; // 12582912.0 x7
pub const R621GP_565D00_MASK: u32 = 0xFFFFF;
pub const R621GP_565D00_LOW_MAX: u32 = 0x7FFF;
pub const R621GP_565D00_SENTINEL_LOW: u32 = 0x7FFF;
pub const R621GP_565D00_SENTINEL_HIGH: u32 = 0x8000;
pub const R621GP_565D00_HIGH_MIN: u32 = 0xF8000;
pub const R621GP_565D00_HIGH_SPLIT: u32 = 0x80000;

// ---- sub_403C50 / sub_418F60 (byte-identical, sha 2d012f4b...019): window counters ----
pub const R621GP_403C50_RECORD_STRIDE: u32 = 84;
pub const R621GP_403C50_INDEX_OFF: u32 = 0xF8;
pub const R621GP_403C50_TABLE_PTR_VA: u32 = 0x0064F1A4;
pub const R621GP_403C50_REC_A_OFF: u32 = 0x44;
pub const R621GP_403C50_REC_B_OFF: u32 = 0x48;
pub const R621GP_403C50_FIELD_OFF: u32 = 0x5C4; // 1476
pub const R621GP_403C50_A_BASE: i32 = 6;
pub const R621GP_403C50_B_ADD: i32 = 7;
pub const R621GP_403C50_FIELD_SPLIT: i32 = 7;
pub const R621GP_403C50_STEP: i32 = 100;
pub const R621GP_403C50_COUNTER_SHORT_VA: u32 = 0x005CCE98; // field < 7
pub const R621GP_403C50_COUNTER_FAIL_VA: u32 = 0x005CCE9C;
pub const R621GP_403C50_COUNTER_LONG_VA: u32 = 0x005CCEA0; // field >= 7
pub const R621GP_403C50_TABLE: [u32; 7] = [
    0x05C3702C, 0x032A702C, 0x0335702C, 0x032C702C, 0x032A702C, 0, 0x0322702C,
];
pub const R621GP_403C50_COUNTERS: [[i32; 3]; 7] = [
    [0, 0, -30],
    [-30, 0, 0],
    [0, 0, -30],
    [-30, 0, 0],
    [-30, 0, 0],
    [0, 0, 0],
    [-30, 0, 0],
];
pub const R621GP_403C50_RECORDS_SCANNED: usize = 64;
pub const R621GP_403C50_RECORD_FIELDS_OBSERVED: (i32, i32) = (1, 1); // 64 x 6 dumps

// ---- sub_418CE0: init f32 +0x804 to 13.4109, clamp vs sub_4180F0, xor sign bits ----
pub const R621GP_418CE0_FIELD_OFF: u32 = 0x804;
pub const R621GP_418CE0_INIT_BITS: u32 = 0x4156930C; // 13.410900115966797f
pub const R621GP_418CE0_SIGN_OFF: u32 = 0x807;
pub const R621GP_418CE0_SIGN_XOR: u8 = 0x80;
pub const R621GP_418CE0_FLAG_VA: u32 = 0x007C4CF0;
pub const R621GP_418CE0_ALT_FLAG_VA: u32 = 0x007C4CF8;
pub const R621GP_418CE0_MODE_OFF: u32 = 0x66C;
pub const R621GP_418CE0_MODE_BYTE_OFF: u32 = 0x5A9;
pub const R621GP_418CE0_MODE_MASK: u8 = 2;
pub const R621GP_418CE0_LIMIT_HIGH_BITS: u32 = 0x4217FD7E; // 37.997551f (sub_4180F0)
pub const R621GP_418CE0_LIMIT_LOW_BITS: u32 = 0x418F0CB3; // 17.881201f (sub_4180F0)
pub const R621GP_418CE0_FLAG_OBSERVED: u32 = 0; // 7/7
pub const R621GP_418CE0_ALT_FLAG_OBSERVED: u32 = 0; // 7/7

// ---- sub_4CEF70: ARGB colour through HSV helper, max-channel floor 0x50 ----
pub const R621GP_4CEF70_R_MASK: u32 = 0x00FF0000;
pub const R621GP_4CEF70_G_MASK: u32 = 0x0000FF00;
pub const R621GP_4CEF70_B_MASK: u32 = 0x000000FF;
pub const R621GP_4CEF70_ALPHA_OR: u32 = 0xFF000000;
pub const R621GP_4CEF70_ALPHA_INIT: u32 = 0x80; // fourth arg to sub_4EDF60
pub const R621GP_4CEF70_V_FLOOR: i32 = 0x50; // 80
pub const R621GP_4CEF70_DUMP_RESULTS: usize = 8; // 0x8108B8 = 8 x6; dialog = 0
pub const R621GP_4CEF70_LOW_RGB_18: u32 = 0xFF181818;
pub const R621GP_4CEF70_LOW_OUT_18: u32 = 0xFF505050;
pub const R621GP_4CEF70_LOW_RGB_13: u32 = 0xFF131318;
pub const R621GP_4CEF70_LOW_OUT_13: u32 = 0xFF3F3F50;
pub const R621GP_4CEF70_DUMP_INPUTS: [[u32; 8]; 6] = [
    [
        0xFFF1FBFF, 0xFFEEFBFF, 0xFFFF0C00, 0xFFFFD101, 0xFF181818, 0xFFE9F3FF, 0xFF4C57FF,
        0xFFFFD100,
    ],
    [
        0xFFF1FBFF, 0xFFFFD100, 0xFFFF0C00, 0xFFFF0701, 0xFFEFFFFF, 0xFF4C57FF, 0xFFFFD100,
        0xFFE3FAFF,
    ],
    [
        0xFFF1FBFF, 0xFFFFD101, 0xFFEEFBFF, 0xFFFFE018, 0xFFE9F3FF, 0xFF131318, 0xFF4241FF,
        0xFFFFD100,
    ],
    [
        0xFFF1FBFF, 0xFFEEFBFF, 0xFFFF0C00, 0xFFFFD101, 0xFF181818, 0xFFE9F3FF, 0xFF4C57FF,
        0xFFFFD100,
    ],
    [
        0xFFF1FBFF, 0xFFFF0C00, 0xFF181818, 0xFF4697FF, 0xFFFFD100, 0xFFF1FBFF, 0xFFFFD100,
        0xFFF1FBFF,
    ],
    [
        0xFFF1FBFF, 0xFFFFD100, 0xFF4C57FF, 0xFFFFE018, 0xFF0076FF, 0xFFEFFFFF, 0xFFFF0701,
        0xFFEFFFFF,
    ],
];
pub const R621GP_4CEF70_DUMP_OUTPUTS: [[u32; 8]; 6] = [
    [
        0xFFFFD100, 0xFF4C57FF, 0xFFE9F3FF, 0xFF505050, 0xFFFFD101, 0xFFFF0C00, 0xFFEEFBFF,
        0xFFF1FBFF,
    ],
    [
        0xFFE3FAFF, 0xFFFFD100, 0xFF4C57FF, 0xFFEFFFFF, 0xFFFF0701, 0xFFFF0C00, 0xFFFFD100,
        0xFFF1FBFF,
    ],
    [
        0xFFFFD100, 0xFF4241FF, 0xFF3F3F50, 0xFFE9F3FF, 0xFFFFE018, 0xFFEEFBFF, 0xFFFFD101,
        0xFFF1FBFF,
    ],
    [
        0xFFFFD100, 0xFF4C57FF, 0xFFE9F3FF, 0xFF505050, 0xFFFFD101, 0xFFFF0C00, 0xFFEEFBFF,
        0xFFF1FBFF,
    ],
    [
        0xFFF1FBFF, 0xFFFFD100, 0xFFF1FBFF, 0xFFFFD100, 0xFF4697FF, 0xFF505050, 0xFFFF0C00,
        0xFFF1FBFF,
    ],
    [
        0xFFEFFFFF, 0xFFFF0701, 0xFFEFFFFF, 0xFF0076FF, 0xFFFFE018, 0xFF4C57FF, 0xFFFFD100,
        0xFFF1FBFF,
    ],
];

// ---- sub_4D1240: assign cell pointer; exact f32 equality decrements width/height ----
pub const R621GP_4D1240_W_VA: u32 = 0x00853A98;
pub const R621GP_4D1240_H_VA: u32 = 0x00853A9C;
pub const R621GP_4D1240_CELLS_VA: u32 = 0x007CBAC4;
pub const R621GP_4D1240_CELL0_PTR: u32 = 0x0081154C; // dword_7CBAC4[0] x7
pub const R621GP_4D1240_CELL0_W_BITS: u32 = 0x43C3C000; // +0xC = 391.5f x7
pub const R621GP_4D1240_CELL0_H_BITS: u32 = 0x4403A000; // +0x8 = 526.5f x7
pub const R621GP_4D1240_W: [i32; 7] = [0xF00, 0xF00, 0xF00, 0xF00, 0xF00, 0x280, 0xF00];
pub const R621GP_4D1240_H: [i32; 7] = [0x870, 0x870, 0x870, 0x870, 0x870, 0x1E0, 0x870];
pub const R621GP_4D1240_W_BITS_3840: u32 = 0x45700000;
pub const R621GP_4D1240_H_BITS_2160: u32 = 0x45070000;
pub const R621GP_4D1240_W_BITS_640: u32 = 0x44200000;
pub const R621GP_4D1240_H_BITS_480: u32 = 0x43F00000;

// ---- sub_5027C0: two bit-pattern gates + |int|>64 + |f32|<=5 -> zero vector +0x14 ----
pub const R621GP_5027C0_GATE_A_OFF: u32 = 0x550;
pub const R621GP_5027C0_GATE_A_BITS: i32 = 0x3F000000; // 0.5f
pub const R621GP_5027C0_GATE_B_OFF: u32 = 0x54C;
pub const R621GP_5027C0_GATE_B_BITS: i32 = 0x3F400000; // 0.75f
pub const R621GP_5027C0_INT_OFF: u32 = 0x464;
pub const R621GP_5027C0_FLT_OFF: u32 = 0x43C;
pub const R621GP_5027C0_THRESH_INT_BITS: u32 = 0x42800000; // 64.0f x7
pub const R621GP_5027C0_THRESH_FLT_BITS: u32 = 0x40A00000; // 5.0f x7
pub const R621GP_5027C0_VECTOR_OFF: u32 = 0x14;
pub const R621GP_5027C0_VECTOR_LEN: usize = 3;

// ---- sub_518240: strncpy_ 32 bytes, handler [0x825FA4], callback +0x54 ----
pub const R621GP_518240_NAME_OFF: u32 = 4;
pub const R621GP_518240_ARG_OFF: u32 = 0x24;
pub const R621GP_518240_CB_OFF: u32 = 0x54;
pub const R621GP_518240_NAME_LEN: usize = 0x20;
pub const R621GP_518240_DST_VA: u32 = 0x0085365D;
pub const R621GP_518240_FLAG_VA: u32 = 0x0085367C;
pub const R621GP_518240_HANDLER_VA: u32 = 0x00825FA4;
pub const R621GP_518240_OK_VA: u32 = 0x00853690;
pub const R621GP_518240_HANDLER_OBSERVED: u32 = 0; // x7
pub const R621GP_518240_BUFFER_ZERO_RUN: usize = 0x40; // 0x85365D..0x85369C zero x7
pub const R621GP_518240_FLAG_OBSERVED: u8 = 0; // x7
pub const R621GP_518240_OK_OBSERVED: u32 = 0; // x7

// ---- sub_525930: loop 2 (live dump byte 0x02; old .asm says 32), 4 globals ----
pub const R621GP_525930_SLOTS: usize = 2;
pub const R621GP_525930_PROBE_PTR_VA: u32 = 0x0087EE54;
pub const R621GP_525930_CUR_VA: u32 = 0x0087EE7C;
pub const R621GP_525930_PENDING_VA: u32 = 0x0087EE84;
pub const R621GP_525930_ACTIVE_VA: u32 = 0x0087F328;
pub const R621GP_525930_ACTIVE_STRIDE: u32 = 8;
pub const R621GP_525930_ENABLED_VA: u32 = 0x009EF370;
pub const R621GP_525930_ENABLED_OBSERVED: u8 = 1; // 0x9EF370 = 1 x7
pub const R621GP_525930_ALL_ZERO_OBSERVED: bool = true; // arrays/cur 0 x7

// ---- sub_565298: bitmask -> one of four table pointers + word 1024/512/256 ----
pub const R621GP_565298_WORD_VA: u32 = 0x009F0350;
pub const R621GP_565298_CURRENT_VA: u32 = 0x009F0418;
pub const R621GP_565298_PTR_BIT1_VA: u32 = 0x009F0404;
pub const R621GP_565298_PTR_BIT2_VA: u32 = 0x009F0408;
pub const R621GP_565298_PTR_BIT4_VA: u32 = 0x009F040C;
pub const R621GP_565298_PTR_BIT8_VA: u32 = 0x009F0410;
pub const R621GP_565298_PTR_BIT1: u32 = 0x0057B0B0;
pub const R621GP_565298_PTR_BIT2: u32 = 0x0057B0F0;
pub const R621GP_565298_PTR_BIT4: u32 = 0x0057B290;
pub const R621GP_565298_PTR_BIT8: u32 = 0x0057B1A0;
pub const R621GP_565298_WORD_BIT1: u16 = 256;
pub const R621GP_565298_WORD_BIT2: u16 = 512;
pub const R621GP_565298_WORD_BIT4: u16 = 512;
pub const R621GP_565298_WORD_BIT8: u16 = 1024;
pub const R621GP_565298_WORD_OBSERVED: u16 = 0x0400; // word 0x9F0350 x7
pub const R621GP_565298_CURRENT_OBSERVED: u32 = 0x0057B1A0; // 0x9F0418 == 0x9F0410 x7

#[cfg(test)]
mod tests {
    use super::*;

    fn r621gp_fnv64(data: &[u8]) -> u64 {
        let mut h: u64 = 0xCBF2_9CE4_8422_2325;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    fn r621gp_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
        let end = off.checked_add(5)?;
        if code.get(off..end)?.first() != Some(&0xE8) {
            return None;
        }
        let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
        Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
    }

    fn r621gp_has(code: &[u8], off: usize, expect: &[u8]) {
        assert_eq!(&code[off..off + expect.len()], expect, "code +{off:#x}");
    }

    #[test]
    fn r621gp_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(R621GP_NAMES.len(), 14);
        assert_eq!(R621GP_EAS.len(), 14);
        assert_eq!(R621GP_SIZES.len(), 14);
        assert_eq!(R621GP_CODE_SHA256.len(), 14);
        assert_eq!(R621GP_CODE_FNV64.len(), 14);
        assert_eq!(R621GP_CODE.len(), 14);
        assert_eq!(R621GP_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R621GP_CODE[i].len(),
                R621GP_SIZES[i] as usize,
                "{}",
                R621GP_NAMES[i]
            );
            assert_eq!(
                r621gp_fnv64(R621GP_CODE[i]),
                R621GP_CODE_FNV64[i],
                "{}",
                R621GP_NAMES[i]
            );
            assert_eq!(R621GP_CODE_SHA256[i].len(), 64);
            for &(off, target) in R621GP_DIRECT_CALLS[i] {
                assert_eq!(
                    r621gp_call_target(R621GP_CODE[i], R621GP_EAS[i], off as usize),
                    Some(target),
                    "{} call +{off:#x}",
                    R621GP_NAMES[i]
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 12);
        assert_eq!(R621GP_EAS[0], 0x004B7170);
        assert_eq!(R621GP_SIZES[0], 125);
        assert_eq!(R621GP_EAS[1], 0x00418B30);
        assert_eq!(R621GP_SIZES[1], 126);
        assert_eq!(R621GP_EAS[4], 0x00565D00);
        assert_eq!(R621GP_SIZES[4], 126);
        assert_eq!(R621GP_EAS[5], 0x00403C50);
        assert_eq!(R621GP_SIZES[5], 127);
        assert_eq!(R621GP_EAS[13], 0x00565298);
        assert_eq!(R621GP_SIZES[13], 127);
        assert_eq!(R621GP_SIZES.iter().map(|&s| s as u32).sum::<u32>(), 1772);
        assert_eq!(R621GP_SIZES.iter().filter(|&&s| s == 125).count(), 1);
        assert_eq!(R621GP_SIZES.iter().filter(|&&s| s == 126).count(), 4);
        assert_eq!(R621GP_SIZES.iter().filter(|&&s| s == 127).count(), 9);
        // sub_403C50 and sub_418F60 are byte-identical in all seven dumps.
        assert_eq!(R621GP_CODE[5], R621GP_CODE[7]);
        assert_eq!(
            R621GP_CODE_SHA256[5],
            "2d012f4b317e4dd784cab0f8a4bf6e2ba3108128f8ef424f457c9aa3cf82b019"
        );
        assert_eq!(R621GP_CODE_SHA256[5], R621GP_CODE_SHA256[7]);
        assert_eq!(R621GP_CODE_FNV64[5], 0x7923_E8F2_B602_00E3);
        assert_eq!(R621GP_CODE_FNV64[7], R621GP_CODE_FNV64[5]);
        assert_eq!(
            R621GP_CODE_SHA256[13],
            "d7f275893a254f1ecafa81037beeb2c1fd3103d29b8ea1c833b3ea1fdad24002"
        );
        assert_eq!(R621GP_CODE_FNV64[13], 0x0F89_2CFA_990F_5C15);
    }

    #[test]
    fn r621gp_4b7170_formats_name_with_optional_numeric_suffix() {
        assert_eq!(R621GP_4B7170_NAME_ID, 0xA);
        assert_eq!(R621GP_4B7170_DESC, [0, 1, 0, 0, 2, 0, 0, 0]);
        assert_eq!(R621GP_4B7170_BUF_VA, 0x0074_1A80);
        assert_eq!(R621GP_4B7170_FMT_A_VA, 0x0059_8990);
        assert_eq!(R621GP_4B7170_FMT_B_VA, 0x0059_8995);
        assert_eq!(R621GP_4B7170_FMT_A, b"%s%d\0");
        assert_eq!(R621GP_4B7170_FMT_B, b"%s\0");
        assert_eq!(R621GP_4B7170_BUF_ZERO_RUN, 32);
        r621gp_has(R621GP_CODE[0], 18, &[0xA1, 0x40, 0x4B, 0x7C, 0x00]);
        r621gp_has(R621GP_CODE[0], 29, &[0xBA, 0xDC, 0x4C, 0x7C, 0x00]);
        r621gp_has(R621GP_CODE[0], 38, &[0xE8, 0x55, 0x9F, 0xF9, 0xFF]);
        r621gp_has(R621GP_CODE[0], 43, &[0x83, 0x7D, 0xE2, 0x00]);
        r621gp_has(R621GP_CODE[0], 62, &[0x68, 0x90, 0x89, 0x59, 0x00]);
        r621gp_has(R621GP_CODE[0], 67, &[0x68, 0x80, 0x1A, 0x74, 0x00]);
        r621gp_has(R621GP_CODE[0], 91, &[0x68, 0x95, 0x89, 0x59, 0x00]);
        let fmt = |has_suffix: bool, name: &str, suffix: i32| -> String {
            if has_suffix {
                format!("{name}{suffix}")
            } else {
                name.to_string()
            }
        };
        assert_eq!(fmt(true, "car", R621GP_4B7170_NAME_ID as i32), "car10");
        assert_eq!(fmt(false, "car", R621GP_4B7170_NAME_ID as i32), "car");
    }

    #[test]
    fn r621gp_418b30_scales_field_and_decays_countdown_when_gate_passes() {
        assert_eq!(R621GP_418B30_GATE_BYTE_OFF, 0x1F8);
        assert_eq!(R621GP_418B30_GATE_BYTE_MASK, 0x20);
        assert_eq!(R621GP_418B30_MODE_OFF, 0x6EC);
        assert_eq!(R621GP_418B30_FIELD_OFF, 0x804);
        assert_eq!(R621GP_418B30_SCALE_BITS, 0x3F00_0000);
        assert_eq!(f32::from_bits(R621GP_418B30_SCALE_BITS), 0.5);
        assert_eq!(R621GP_418B30_PTRS[0], [0x665E90, 0x666964, 0]);
        assert_eq!(R621GP_418B30_LIMIT[4], [10, 2, 9]);
        assert_eq!(R621GP_418B30_COUNTDOWN[0], [-8, -9, 0]);
        assert_eq!(
            R621GP_418B30_PTRS
                .iter()
                .flatten()
                .filter(|&&p| p != 0)
                .count(),
            9
        );
        assert_eq!(R621GP_418B30_MAPPED_SLOT_READS, 9);
        // All 9 mapped slot objects fail the gate in the dumps.
        assert_eq!(R621GP_418B30_OBS_BYTE_1F8 & R621GP_418B30_GATE_BYTE_MASK, 0);
        assert_ne!(R621GP_418B30_OBS_MODE, R621GP_418B30_MODE_VALUE);
        fn pass(
            slots: &[u32; 3],
            limits: &[i32; 3],
            countdown: &mut [i32; 3],
            gate_byte: &[u8; 3],
            gate_mode: &[u32; 3],
            field: &mut f32,
            scale: f32,
        ) -> i32 {
            let mut ret = 0i32;
            for i in 0..3 {
                let p = slots[i];
                if p != 0 && limits[i] <= 7 && (gate_byte[i] & 0x20) != 0 && gate_mode[i] == 1 {
                    *field *= scale;
                    countdown[i] -= 7;
                }
                ret = i as i32;
            }
            ret
        }
        let mut field = f32::from_bits(R621GP_418B30_OBS_FIELD0_BITS);
        let mut cd = R621GP_418B30_COUNTDOWN[0];
        let observed_limits = R621GP_418B30_LIMIT[0];
        let ret = pass(
            &[0x665E90, 0, 0],
            &observed_limits,
            &mut cd,
            &[0x2B, 0x2B, 0x2B],
            &[1, 1, 1],
            &mut field,
            0.5,
        );
        assert_eq!(ret, 2);
        assert_eq!(field.to_bits(), R621GP_418B30_OBS_FIELD0_HALF_BITS);
        assert!((field - 33.202667_f32).abs() < 1e-5);
        assert_eq!(cd, [-15, -9, 0]);
        // observed gate byte 0x0B fails (0x0B & 0x20 == 0): nothing changes.
        let mut field2 = f32::from_bits(R621GP_418B30_OBS_FIELD1_BITS);
        let mut cd2 = R621GP_418B30_COUNTDOWN[0];
        pass(
            &[0, 0x666964, 0],
            &observed_limits,
            &mut cd2,
            &[0x0B, 0x0B, 0x0B],
            &[0, 0, 0],
            &mut field2,
            0.5,
        );
        assert_eq!(field2.to_bits(), R621GP_418B30_OBS_FIELD1_BITS);
        assert_eq!(cd2, [-8, -9, 0]);
        r621gp_has(
            R621GP_CODE[1],
            20,
            &[0xF6, 0x80, 0xF8, 0x01, 0x00, 0x00, 0x20],
        );
        r621gp_has(
            R621GP_CODE[1],
            32,
            &[0x83, 0xB8, 0xEC, 0x06, 0x00, 0x00, 0x01],
        );
        r621gp_has(R621GP_CODE[1], 90, &[0xD9, 0x80, 0x04, 0x08, 0x00, 0x00]);
        r621gp_has(R621GP_CODE[1], 96, &[0xD8, 0x0D, 0x80, 0x1E, 0x59, 0x00]);
        r621gp_has(
            R621GP_CODE[1],
            111,
            &[0x83, 0x2C, 0x85, 0xD4, 0xCE, 0x5C, 0x00, 0x07],
        );
    }

    #[test]
    fn r621gp_4ec200_initialises_4096_stride32_records() {
        assert_eq!(R621GP_4EC200_MAGIC_COUNT, 4095);
        assert_eq!(R621GP_4EC200_RECORDS, 4096);
        assert_eq!(R621GP_4EC200_STRIDE, 32);
        assert_eq!(R621GP_4EC200_OFF_A, 24);
        assert_eq!(R621GP_4EC200_OFF_B, 28);
        assert_eq!(R621GP_4EC200_OFF_C, 36);
        assert_eq!(R621GP_4EC200_BUF_BYTES, 131_080);
        assert_eq!(R621GP_4EC200_RETURN, 4095);
        let fa = f32::from_bits(R621GP_4EC200_A_BITS);
        let fb = f32::from_bits(R621GP_4EC200_B_BITS);
        assert!((fa as f64 - 1.0 / 65535.0).abs() < 1e-9);
        assert!((fb as f64 - 65535.0 / 65536.0).abs() < 1e-9);
        let mut buf = vec![0xAAu8; R621GP_4EC200_BUF_BYTES];
        let a2 = 0x1234_5678u32;
        buf[0..4].copy_from_slice(&a2.to_le_bytes());
        buf[4..8].copy_from_slice(&0xFFFu32.to_le_bytes());
        buf[8..12].copy_from_slice(&0u32.to_le_bytes());
        buf[12..16].copy_from_slice(&0u32.to_le_bytes());
        let mut ret = -1i32;
        for i in 0..R621GP_4EC200_RECORDS {
            let off = i * R621GP_4EC200_STRIDE;
            buf[off + 0x18..off + 0x1C].copy_from_slice(&R621GP_4EC200_A_BITS.to_le_bytes());
            buf[off + 0x1C..off + 0x20].copy_from_slice(&R621GP_4EC200_B_BITS.to_le_bytes());
            buf[off + 0x24..off + 0x28].copy_from_slice(&0u32.to_le_bytes());
            ret = i as i32;
        }
        assert_eq!(ret, R621GP_4EC200_RETURN);
        assert_eq!(&buf[0..4], &a2.to_le_bytes());
        assert_eq!(&buf[4..8], &0xFFFu32.to_le_bytes());
        assert_eq!(&buf[8..12], &0u32.to_le_bytes());
        assert_eq!(&buf[12..16], &0u32.to_le_bytes());
        assert_eq!(&buf[16..24], &[0xAA; 8]);
        assert_eq!(
            u32::from_le_bytes(buf[24..28].try_into().unwrap()),
            R621GP_4EC200_A_BITS
        );
        assert_eq!(
            u32::from_le_bytes(buf[28..32].try_into().unwrap()),
            R621GP_4EC200_B_BITS
        );
        assert_eq!(&buf[32..36], &[0xAA; 4]);
        assert_eq!(&buf[36..40], &[0u8; 4]);
        let last = 4095 * 32;
        assert_eq!(
            u32::from_le_bytes(buf[last + 24..last + 28].try_into().unwrap()),
            R621GP_4EC200_A_BITS
        );
        assert_eq!(
            u32::from_le_bytes(buf[last + 28..last + 32].try_into().unwrap()),
            R621GP_4EC200_B_BITS
        );
        assert_eq!(&buf[last + 36..last + 40], &[0u8; 4]);
        assert_eq!(buf.len(), 131_080);
        r621gp_has(
            R621GP_CODE[2],
            15,
            &[0xC7, 0x40, 0x04, 0xFF, 0x0F, 0x00, 0x00],
        );
        r621gp_has(
            R621GP_CODE[2],
            63,
            &[0x81, 0x7D, 0xFC, 0x00, 0x10, 0x00, 0x00],
        );
        r621gp_has(
            R621GP_CODE[2],
            81,
            &[0xC7, 0x40, 0x18, 0x80, 0x00, 0x80, 0x37],
        );
        r621gp_has(
            R621GP_CODE[2],
            97,
            &[0xC7, 0x40, 0x1C, 0x00, 0xFF, 0x7F, 0x3F],
        );
        r621gp_has(
            R621GP_CODE[2],
            113,
            &[0xC7, 0x40, 0x24, 0x00, 0x00, 0x00, 0x00],
        );
    }

    #[test]
    fn r621gp_51b4b0_zeroes_456_bytes_and_fills_up_to_15_name_slots() {
        assert_eq!(R621GP_51B4B0_ZERO_BYTES, 456);
        assert_eq!(R621GP_51B4B0_MAX_COUNT, 15);
        assert_eq!(R621GP_51B4B0_SLOT_BASE, 4);
        assert_eq!(R621GP_51B4B0_SLOT_STRIDE, 30);
        assert_eq!(R621GP_51B4B0_SLOT_BYTES, 456);
        assert_eq!(R621GP_51B4B0_SLOT_BASE as usize + 15 * 30, 454);
        assert_eq!(R621GP_51B4B0_OBS_COUNT, 0);
        assert_eq!(R621GP_51B4B0_OBS_TABLE, 0);
        r621gp_has(R621GP_CODE[3], 21, &[0xBA, 0xC8, 0x01, 0x00, 0x00]);
        r621gp_has(R621GP_CODE[3], 26, &[0xE8, 0xBD, 0xC7, 0x02, 0x00]);
        r621gp_has(R621GP_CODE[3], 41, &[0x83, 0x38, 0x0F]);
        r621gp_has(R621GP_CODE[3], 51, &[0xE8, 0x18, 0x3F, 0x04, 0x00]);
        r621gp_has(R621GP_CODE[3], 78, &[0xC1, 0xE7, 0x04]);
        r621gp_has(R621GP_CODE[3], 81, &[0x29, 0xC7]);
        r621gp_has(R621GP_CODE[3], 86, &[0x83, 0xC0, 0x04]);
        fn fill(obj: &mut Vec<u8>, names: &[&str]) -> usize {
            obj.resize(R621GP_51B4B0_SLOT_BYTES, 0xEE);
            obj.fill(0);
            let ptr = obj.as_mut_ptr() as usize;
            let mut count = 0usize;
            loop {
                if count >= 15 {
                    return ptr;
                }
                let Some(name) = names.get(count).copied() else {
                    return 0;
                };
                let base = 4 + 30 * count;
                for (k, &b) in name.as_bytes().iter().enumerate() {
                    obj[base + k] = b;
                }
                obj[base + name.len()] = 0;
                count += 1;
                obj[0..4].copy_from_slice(&(count as u32).to_le_bytes());
            }
        }
        let mut obj = Vec::new();
        let ret3 = fill(&mut obj, &["a", "Tcp_0", "modem"]);
        assert_eq!(ret3, 0);
        assert_eq!(u32::from_le_bytes(obj[0..4].try_into().unwrap()), 3);
        assert_eq!(&obj[4..6], b"a\0");
        assert_eq!(&obj[34..40], b"Tcp_0\0");
        assert_eq!(&obj[64..70], b"modem\0");
        assert_eq!(obj.len(), 456);
        assert_eq!(&obj[454..456], &[0u8; 2]);
        let names15: Vec<String> = (0..15).map(|i| format!("n{i}")).collect();
        let refs15: Vec<&str> = names15.iter().map(|s| s.as_str()).collect();
        let mut obj15 = Vec::new();
        let ret15 = fill(&mut obj15, &refs15);
        assert_ne!(ret15, 0);
        assert_eq!(u32::from_le_bytes(obj15[0..4].try_into().unwrap()), 15);
        assert_eq!(&obj15[4..7], b"n0\0");
        assert_eq!(&obj15[4 + 30 * 14..4 + 30 * 14 + 4], b"n14\0");
        let names16: Vec<String> = (0..16).map(|i| format!("n{i}")).collect();
        let refs16: Vec<&str> = names16.iter().map(|s| s.as_str()).collect();
        let mut obj16 = Vec::new();
        let ret16 = fill(&mut obj16, &refs16);
        assert_ne!(ret16, 0);
        assert_eq!(u32::from_le_bytes(obj16[0..4].try_into().unwrap()), 15);
        assert_eq!(obj16.len(), 456);
    }

    #[test]
    fn r621gp_565d00_packs_float_pairs_to_20bit_words_with_sentinels() {
        assert_eq!(f64::from_bits(R621GP_565D00_SCALE_BITS), 0.5);
        assert_eq!(f64::from_bits(R621GP_565D00_BIAS_BITS), 12_582_912.0);
        assert_eq!(R621GP_565D00_MASK, 0xFFFFF);
        assert_eq!(R621GP_565D00_LOW_MAX, 0x7FFF);
        assert_eq!(R621GP_565D00_HIGH_MIN, 0xF8000);
        assert_eq!(R621GP_565D00_HIGH_SPLIT, 0x80000);
        r621gp_has(R621GP_CODE[4], 27, &[0xD9, 0x40, 0x04]);
        r621gp_has(R621GP_CODE[4], 34, &[0xDC, 0x0D, 0x54, 0xAA, 0x5A, 0x00]);
        r621gp_has(R621GP_CODE[4], 42, &[0xDC, 0x05, 0x5C, 0xAA, 0x5A, 0x00]);
        r621gp_has(R621GP_CODE[4], 50, &[0xD9, 0x18]);
        r621gp_has(R621GP_CODE[4], 54, &[0x81, 0xE1, 0xFF, 0xFF, 0x0F, 0x00]);
        r621gp_has(R621GP_CODE[4], 63, &[0x81, 0xF9, 0xFF, 0x7F, 0x00, 0x00]);
        r621gp_has(R621GP_CODE[4], 71, &[0x81, 0xF9, 0x00, 0x80, 0x0F, 0x00]);
        r621gp_has(R621GP_CODE[4], 79, &[0x81, 0xF9, 0x00, 0x00, 0x08, 0x00]);
        let scale = f64::from_bits(R621GP_565D00_SCALE_BITS);
        let bias = f64::from_bits(R621GP_565D00_BIAS_BITS);
        let probe = ((6.0f64) * scale + bias) as f32;
        assert_eq!(probe.to_bits(), 0x4B40_0003);
        assert!((probe as f64 - 12_582_915.0).abs() < 0.001);
        fn pack(pairs: &[(f32, f32)]) -> Vec<u16> {
            let scale = 0.5f64;
            let bias = 12_582_912.0f64;
            let mut out = Vec::new();
            for &(a, b) in pairs {
                let sum = a + b;
                let v = (((sum as f64) * scale + bias) as f32).to_bits() & 0xFFFFF;
                if v > 0x7FFF && v < 0xF8000 {
                    out.push(if v >= 0x80000 { 0x8000 } else { 0x7FFF });
                } else {
                    out.push(v as u16);
                }
            }
            out
        }
        let pairs = [
            (0.0f32, 0.0f32),
            (2.0, 4.0),
            (65534.0, 0.0),
            (65536.0, 0.0),
            (0xFFFFE as f32, 0.0),
            (0x100000 as f32, 0.0),
            (0x1F0000 as f32, 0.0),
            (0x1F0002 as f32, 0.0),
            (0x1EFFFE as f32, 0.0),
        ];
        assert_eq!(
            pack(&pairs),
            vec![0, 3, 0x7FFF, 0x7FFF, 0x7FFF, 0x8000, 0x8000, 0x8001, 0x8000]
        );
        assert_eq!(pack(&[]), Vec::<u16>::new());
        assert_eq!(pack(&[(0.0, 0.0)]), vec![0]);
    }

    #[test]
    fn r621gp_403c50_window_classifier_adds_100_to_one_of_three_counters() {
        assert_eq!(R621GP_403C50_RECORD_STRIDE, 84);
        assert_eq!(R621GP_403C50_INDEX_OFF, 0xF8);
        assert_eq!(R621GP_403C50_REC_A_OFF, 0x44);
        assert_eq!(R621GP_403C50_REC_B_OFF, 0x48);
        assert_eq!(R621GP_403C50_FIELD_OFF, 0x5C4);
        assert_eq!(R621GP_403C50_A_BASE, 6);
        assert_eq!(R621GP_403C50_B_ADD, 7);
        assert_eq!(R621GP_403C50_STEP, 100);
        assert_eq!(
            R621GP_403C50_TABLE,
            [0x05C3702C, 0x032A702C, 0x0335702C, 0x032C702C, 0x032A702C, 0, 0x0322702C]
        );
        assert_eq!(R621GP_403C50_TABLE[0], 0x05C3_702C);
        assert_eq!(R621GP_403C50_TABLE[5], 0);
        assert_eq!(R621GP_403C50_COUNTERS[0], [0, 0, -30]);
        assert_eq!(R621GP_403C50_COUNTERS[1], [-30, 0, 0]);
        assert_eq!(
            R621GP_403C50_COUNTERS
                .iter()
                .flatten()
                .filter(|&&v| v == -30)
                .count(),
            6
        );
        assert_eq!(R621GP_403C50_RECORDS_SCANNED, 64);
        assert_eq!(R621GP_403C50_RECORD_FIELDS_OBSERVED, (1, 1));
        assert_eq!(
            R621GP_403C50_A_BASE - R621GP_403C50_RECORD_FIELDS_OBSERVED.0,
            5
        );
        assert_eq!(
            R621GP_403C50_RECORD_FIELDS_OBSERVED.1 + R621GP_403C50_B_ADD,
            8
        );
        r621gp_has(R621GP_CODE[5], 14, &[0x8B, 0x90, 0xF8, 0x00, 0x00, 0x00]);
        r621gp_has(R621GP_CODE[5], 34, &[0xA1, 0xA4, 0xF1, 0x64, 0x00]);
        r621gp_has(R621GP_CODE[5], 44, &[0xB9, 0x06, 0x00, 0x00, 0x00]);
        r621gp_has(R621GP_CODE[5], 49, &[0x2B, 0x48, 0x44]);
        r621gp_has(R621GP_CODE[5], 55, &[0x3B, 0x8A, 0xC4, 0x05, 0x00, 0x00]);
        r621gp_has(R621GP_CODE[5], 63, &[0x8B, 0x40, 0x48]);
        r621gp_has(R621GP_CODE[5], 66, &[0x83, 0xC0, 0x07]);
        r621gp_has(
            R621GP_CODE[5],
            80,
            &[0x83, 0x05, 0x9C, 0xCE, 0x5C, 0x00, 0x64],
        );
        r621gp_has(
            R621GP_CODE[5],
            101,
            &[0x83, 0x05, 0x98, 0xCE, 0x5C, 0x00, 0x64],
        );
        r621gp_has(
            R621GP_CODE[5],
            114,
            &[0x83, 0x05, 0xA0, 0xCE, 0x5C, 0x00, 0x64],
        );
        fn classify(a1: i32, field: i32, rec_a: i32, rec_b: i32, c: &mut [i32; 3]) -> i32 {
            let ecx = 6 - rec_a;
            if ecx > field {
                c[1] += 100;
                return ecx;
            }
            let eax = rec_b + 7;
            if eax < field {
                c[1] += 100;
                return eax;
            }
            if field >= 7 {
                c[2] += 100;
            } else {
                c[0] += 100;
            }
            a1
        }
        let a1 = 0x1234_5678i32;
        let mut c = R621GP_403C50_COUNTERS[0];
        assert_eq!(classify(a1, 6, 1, 1, &mut c), a1);
        assert_eq!(c, [100, 0, -30]);
        for field in [7, 8] {
            let mut c = [0, 0, -30];
            assert_eq!(classify(a1, field, 1, 1, &mut c), a1);
            assert_eq!(c, [0, 0, 70], "field {field}");
        }
        let mut c = [0, 0, -30];
        assert_eq!(classify(a1, 9, 1, 1, &mut c), 8);
        assert_eq!(c, [0, 100, -30]);
        let mut c = [0, 0, -30];
        assert_eq!(classify(a1, 5, 1, 1, &mut c), a1);
        assert_eq!(c, [100, 0, -30]);
        let mut c = [0, 0, -30];
        assert_eq!(classify(a1, 4, 1, 1, &mut c), 5);
        assert_eq!(c, [0, 100, -30]);
        let mut c = [0, 0, -30];
        assert_eq!(classify(a1, 10, 1, 1, &mut c), 8);
        assert_eq!(c, [0, 100, -30]);
        let mut c = [0, 0, -30];
        assert_eq!(classify(a1, 5, 1, 1, &mut c), a1);
        assert_eq!(c, [100, 0, -30]);
    }

    #[test]
    fn r621gp_418f60_is_byte_identical_to_403c50_and_same_classifier() {
        assert_eq!(R621GP_EAS[7], 0x0041_8F60);
        assert_eq!(R621GP_CODE[7].len(), 127);
        assert_eq!(R621GP_CODE[7], R621GP_CODE[5]);
        assert_eq!(R621GP_CODE_SHA256[7], R621GP_CODE_SHA256[5]);
        assert_eq!(R621GP_CODE_FNV64[7], R621GP_CODE_FNV64[5]);
        r621gp_has(R621GP_CODE[7], 34, &[0xA1, 0xA4, 0xF1, 0x64, 0x00]);
        r621gp_has(
            R621GP_CODE[7],
            80,
            &[0x83, 0x05, 0x9C, 0xCE, 0x5C, 0x00, 0x64],
        );
        r621gp_has(
            R621GP_CODE[7],
            101,
            &[0x83, 0x05, 0x98, 0xCE, 0x5C, 0x00, 0x64],
        );
        r621gp_has(
            R621GP_CODE[7],
            114,
            &[0x83, 0x05, 0xA0, 0xCE, 0x5C, 0x00, 0x64],
        );
        fn classify(a1: i32, field: i32, rec_a: i32, rec_b: i32, c: &mut [i32; 3]) -> i32 {
            let ecx = 6 - rec_a;
            if ecx > field {
                c[1] += 100;
                return ecx;
            }
            let eax = rec_b + 7;
            if eax < field {
                c[1] += 100;
                return eax;
            }
            if field >= 7 {
                c[2] += 100;
            } else {
                c[0] += 100;
            }
            a1
        }
        let mut c = [0, 0, -30];
        assert_eq!(classify(77, 6, 1, 1, &mut c), 77);
        assert_eq!(c, [100, 0, -30]);
        let mut c = [-30, 0, 0];
        assert_eq!(classify(77, 10, 1, 1, &mut c), 8);
        assert_eq!(c, [-30, 100, 0]);
    }

    #[test]
    fn r621gp_418ce0_inits_f32_clamps_and_toggles_sign_bit() {
        assert_eq!(R621GP_418CE0_FIELD_OFF, 0x804);
        assert_eq!(R621GP_418CE0_SIGN_OFF, 0x807);
        assert_eq!(R621GP_418CE0_INIT_BITS, 0x4156_930C);
        let init = f32::from_bits(R621GP_418CE0_INIT_BITS);
        assert!((init - 13.4109f32).abs() < 1e-6);
        let hi = f32::from_bits(R621GP_418CE0_LIMIT_HIGH_BITS);
        let lo = f32::from_bits(R621GP_418CE0_LIMIT_LOW_BITS);
        assert!((hi - 37.997551f32).abs() < 1e-4);
        assert!((lo - 17.881201f32).abs() < 1e-4);
        assert!(init < lo && lo < hi);
        assert_eq!(R621GP_418CE0_FLAG_OBSERVED, 0);
        assert_eq!(R621GP_418CE0_ALT_FLAG_OBSERVED, 0);
        r621gp_has(
            R621GP_CODE[6],
            14,
            &[0xC7, 0x80, 0x04, 0x08, 0x00, 0x00, 0x0C, 0x93, 0x56, 0x41],
        );
        r621gp_has(R621GP_CODE[6], 27, &[0xE8, 0xF0, 0xF3, 0xFF, 0xFF]);
        r621gp_has(R621GP_CODE[6], 44, &[0xD8, 0x5D, 0xFC]);
        r621gp_has(
            R621GP_CODE[6],
            64,
            &[0x83, 0x3D, 0xF0, 0x4C, 0x7C, 0x00, 0x00],
        );
        r621gp_has(R621GP_CODE[6], 76, &[0x8A, 0x90, 0x07, 0x08, 0x00, 0x00]);
        r621gp_has(
            R621GP_CODE[6],
            94,
            &[0xF6, 0x80, 0xA9, 0x05, 0x00, 0x00, 0x02],
        );
        fn run(field_bits: u32, ret_bits: u32, flag: u32, mode_byte: u8) -> (u32, u32) {
            let mut bits = field_bits;
            if f32::from_bits(bits) > f32::from_bits(ret_bits) {
                bits = ret_bits;
            }
            let mut toggles = 0u32;
            if flag != 0 {
                toggles += 1;
            }
            if (mode_byte & 2) != 0 {
                toggles += 1;
            }
            if toggles % 2 == 1 {
                bits ^= 0x8000_0000;
            }
            (bits, toggles)
        }
        assert_eq!(
            run(R621GP_418CE0_INIT_BITS, R621GP_418CE0_LIMIT_HIGH_BITS, 0, 0),
            (R621GP_418CE0_INIT_BITS, 0)
        );
        assert_eq!(
            run(R621GP_418CE0_INIT_BITS, R621GP_418CE0_LIMIT_HIGH_BITS, 1, 0),
            (0xC156_930C, 1)
        );
        assert_eq!(
            run(R621GP_418CE0_INIT_BITS, R621GP_418CE0_LIMIT_LOW_BITS, 0, 2),
            (0xC156_930C, 1)
        );
        assert_eq!(
            run(R621GP_418CE0_INIT_BITS, R621GP_418CE0_LIMIT_HIGH_BITS, 1, 2),
            (R621GP_418CE0_INIT_BITS, 2)
        );
        let low20 = 20.0f32.to_bits();
        assert_eq!(
            run(low20, R621GP_418CE0_LIMIT_LOW_BITS, 0, 0),
            (R621GP_418CE0_LIMIT_LOW_BITS, 0)
        );
        assert!((f32::from_bits(0xC156_930C) + 13.4109f32).abs() < 1e-5);
    }

    #[test]
    fn r621gp_4cef70_raises_dark_colour_value_floor_to_80() {
        assert_eq!(R621GP_4CEF70_R_MASK, 0x00FF_0000);
        assert_eq!(R621GP_4CEF70_G_MASK, 0x0000_FF00);
        assert_eq!(R621GP_4CEF70_B_MASK, 0x0000_00FF);
        assert_eq!(R621GP_4CEF70_ALPHA_OR, 0xFF00_0000);
        assert_eq!(R621GP_4CEF70_V_FLOOR, 80);
        assert_eq!(R621GP_4CEF70_DUMP_RESULTS, 8);
        assert_eq!(R621GP_4CEF70_LOW_RGB_18, 0xFF18_1818);
        assert_eq!(R621GP_4CEF70_LOW_OUT_18, 0xFF50_5050);
        assert_eq!(R621GP_4CEF70_LOW_RGB_13, 0xFF13_1318);
        assert_eq!(R621GP_4CEF70_LOW_OUT_13, 0xFF3F_3F50);
        r621gp_has(R621GP_CODE[8], 13, &[0x25, 0x00, 0x00, 0xFF, 0x00]);
        r621gp_has(
            R621GP_CODE[8],
            49,
            &[0xC7, 0x45, 0xE8, 0x80, 0x00, 0x00, 0x00],
        );
        r621gp_has(R621GP_CODE[8], 67, &[0x83, 0x7D, 0xF4, 0x50]);
        r621gp_has(R621GP_CODE[8], 97, &[0x81, 0xCA, 0x00, 0x00, 0x00, 0xFF]);
        r621gp_has(R621GP_CODE[8], 62, &[0xE8, 0xAD, 0xEF, 0x01, 0x00]);
        r621gp_has(R621GP_CODE[8], 86, &[0xE8, 0x45, 0xF2, 0x01, 0x00]);
        fn brightness_floor(color: u32) -> u32 {
            let r = ((color >> 16) & 0xFF) as f32;
            let g = ((color >> 8) & 0xFF) as f32;
            let b = (color & 0xFF) as f32;
            let max = r.max(g).max(b);
            let min = r.min(g).min(b);
            if max >= 80.0 {
                return color;
            }
            let v = 80.0f32;
            let d = max - min;
            let s = if max == 0.0 { 0.0 } else { d / max };
            let mut h = if d == 0.0 {
                0.0
            } else if max == r {
                60.0 * (((g - b) / d) % 6.0)
            } else if max == g {
                60.0 * (((b - r) / d) + 2.0)
            } else {
                60.0 * (((r - g) / d) + 4.0)
            };
            if h < 0.0 {
                h += 360.0;
            }
            let c = v * s;
            let hp = h / 60.0;
            let x = c * (1.0 - ((hp % 2.0) - 1.0).abs());
            let (r1, g1, b1) = if hp < 1.0 {
                (c, x, 0.0)
            } else if hp < 2.0 {
                (x, c, 0.0)
            } else if hp < 3.0 {
                (0.0, c, x)
            } else if hp < 4.0 {
                (0.0, x, c)
            } else if hp < 5.0 {
                (x, 0.0, c)
            } else {
                (c, 0.0, x)
            };
            let m = v - c;
            let r8 = (r1 + m) as u32;
            let g8 = (g1 + m) as u32;
            let b8 = (b1 + m) as u32;
            0xFF00_0000 | (r8 << 16) | (g8 << 8) | b8
        }
        assert_eq!(
            brightness_floor(R621GP_4CEF70_LOW_RGB_18),
            R621GP_4CEF70_LOW_OUT_18
        );
        assert_eq!(
            brightness_floor(R621GP_4CEF70_LOW_RGB_13),
            R621GP_4CEF70_LOW_OUT_13
        );
        let mut transformed = 0usize;
        for d in 0..6 {
            for k in 0..8 {
                let input = R621GP_4CEF70_DUMP_INPUTS[d][7 - k];
                let output = R621GP_4CEF70_DUMP_OUTPUTS[d][k];
                assert_eq!(output >> 24, 0xFF);
                assert_eq!(brightness_floor(input), output, "dump {d} row {k}");
                if output != input {
                    transformed += 1;
                    let mx = (output >> 16 & 0xFF)
                        .max(output >> 8 & 0xFF)
                        .max(output & 0xFF);
                    assert_eq!(mx, 0x50);
                }
            }
        }
        assert_eq!(transformed, 4);
        let mut alpha_all = 0usize;
        for d in 0..6 {
            for &o in &R621GP_4CEF70_DUMP_OUTPUTS[d] {
                if o >> 24 == 0xFF {
                    alpha_all += 1;
                }
            }
        }
        assert_eq!(alpha_all, 48);
    }

    #[test]
    fn r621gp_4d1240_stores_ptr_and_decrements_exact_width_height_matches() {
        assert_eq!(
            R621GP_4D1240_W,
            [0xF00, 0xF00, 0xF00, 0xF00, 0xF00, 0x280, 0xF00]
        );
        assert_eq!(
            R621GP_4D1240_H,
            [0x870, 0x870, 0x870, 0x870, 0x870, 0x1E0, 0x870]
        );
        assert_eq!(
            (R621GP_4D1240_W[0] as f32).to_bits(),
            R621GP_4D1240_W_BITS_3840
        );
        assert_eq!(
            (R621GP_4D1240_H[0] as f32).to_bits(),
            R621GP_4D1240_H_BITS_2160
        );
        assert_eq!(
            (R621GP_4D1240_W[5] as f32).to_bits(),
            R621GP_4D1240_W_BITS_640
        );
        assert_eq!(
            (R621GP_4D1240_H[5] as f32).to_bits(),
            R621GP_4D1240_H_BITS_480
        );
        assert_eq!(R621GP_4D1240_CELL0_PTR, 0x0081_154C);
        let cw = f32::from_bits(R621GP_4D1240_CELL0_W_BITS);
        let ch = f32::from_bits(R621GP_4D1240_CELL0_H_BITS);
        assert_eq!(cw, 391.5);
        assert_eq!(ch, 526.5);
        for d in 0..7 {
            assert_ne!(R621GP_4D1240_W[d] as f32, cw, "dump {d}");
            assert_ne!(R621GP_4D1240_H[d] as f32, ch, "dump {d}");
        }
        r621gp_has(
            R621GP_CODE[9],
            18,
            &[0x89, 0x04, 0x95, 0xC4, 0xBA, 0x7C, 0x00],
        );
        r621gp_has(R621GP_CODE[9], 35, &[0xDB, 0x05, 0x98, 0x3A, 0x85, 0x00]);
        r621gp_has(R621GP_CODE[9], 41, &[0xD8, 0x58, 0x0C]);
        r621gp_has(R621GP_CODE[9], 84, &[0xDB, 0x05, 0x9C, 0x3A, 0x85, 0x00]);
        r621gp_has(R621GP_CODE[9], 90, &[0xD8, 0x58, 0x08]);
        fn assign(
            cells: &mut [(f32, f32)],
            arr: &mut [u32; 4],
            idx: usize,
            ptr: u32,
            w: i32,
            h: i32,
        ) {
            arr[idx] = ptr;
            if cells[idx].0 == w as f32 {
                cells[idx].0 = (w - 1) as f32;
            }
            if cells[idx].1 == h as f32 {
                cells[idx].1 = (h - 1) as f32;
            }
        }
        let mut cells = [
            (391.5f32, 526.5f32),
            (0.0, 0.0),
            (0.0, 0.0),
            (1094.0, 818.0),
        ];
        let mut arr = [0u32; 4];
        assign(&mut cells, &mut arr, 0, R621GP_4D1240_CELL0_PTR, 3840, 2160);
        assert_eq!(arr[0], 0x0081_154C);
        assert_eq!(cells[0], (391.5, 526.5));
        assign(&mut cells, &mut arr, 0, R621GP_4D1240_CELL0_PTR, 640, 480);
        assert_eq!(cells[0], (391.5, 526.5));
        let mut m = [(3840.0f32, 2160.0f32)];
        let mut a = [0u32; 4];
        assign(&mut m, &mut a, 0, 0xDEAD_BEEF, 3840, 2160);
        assert_eq!(a[0], 0xDEAD_BEEF);
        assert_eq!(m[0], (3839.0, 2159.0));
        let mut half = [(3840.0f32, 2160.5f32)];
        let mut a2 = [0u32; 4];
        assign(&mut half, &mut a2, 0, 0xDEAD_BEEF, 3840, 2160);
        assert_eq!(half[0], (3839.0, 2160.5));
        let mut height_only = [(123.5f32, 2160.0f32)];
        let mut a3 = [0u32; 4];
        assign(&mut height_only, &mut a3, 0, 0xDEAD_BEEF, 3840, 2160);
        assert_eq!(height_only[0], (123.5, 2159.0));
    }

    #[test]
    fn r621gp_5027c0_threshold_gate_zeroes_three_floats_by_sign_preserving_zero() {
        assert_eq!(R621GP_5027C0_GATE_A_BITS, 0x3F00_0000);
        assert_eq!(R621GP_5027C0_GATE_B_BITS, 0x3F40_0000);
        assert_eq!(f32::from_bits(R621GP_5027C0_GATE_A_BITS as u32), 0.5);
        assert_eq!(f32::from_bits(R621GP_5027C0_GATE_B_BITS as u32), 0.75);
        assert_eq!(f32::from_bits(R621GP_5027C0_THRESH_INT_BITS), 64.0);
        assert_eq!(f32::from_bits(R621GP_5027C0_THRESH_FLT_BITS), 5.0);
        r621gp_has(
            R621GP_CODE[10],
            13,
            &[0x81, 0xB8, 0x50, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x3F],
        );
        r621gp_has(
            R621GP_CODE[10],
            28,
            &[0x81, 0xB8, 0x4C, 0x05, 0x00, 0x00, 0x00, 0x00, 0x40, 0x3F],
        );
        r621gp_has(R621GP_CODE[10], 43, &[0xDB, 0x80, 0x64, 0x04, 0x00, 0x00]);
        r621gp_has(R621GP_CODE[10], 51, &[0xD8, 0x1D, 0xD0, 0xBD, 0x59, 0x00]);
        r621gp_has(R621GP_CODE[10], 65, &[0xD9, 0x80, 0x3C, 0x04, 0x00, 0x00]);
        r621gp_has(R621GP_CODE[10], 73, &[0xD8, 0x1D, 0xD4, 0xBD, 0x59, 0x00]);
        r621gp_has(R621GP_CODE[10], 90, &[0xD9, 0xEE]);
        #[derive(Clone, Copy, Debug, PartialEq)]
        struct S {
            gate_a: i32,
            gate_b: i32,
            i464: i32,
            f43c: f32,
            v: [f32; 3],
        }
        fn apply(s: &mut S) {
            if s.gate_a >= R621GP_5027C0_GATE_A_BITS
                && s.gate_b >= R621GP_5027C0_GATE_B_BITS
                && (s.i464 as f32).abs() > f32::from_bits(R621GP_5027C0_THRESH_INT_BITS)
                && !(s.f43c.abs() > f32::from_bits(R621GP_5027C0_THRESH_FLT_BITS))
            {
                for x in &mut s.v {
                    *x *= 0.0;
                }
            }
        }
        let base = S {
            gate_a: 0x3F00_0000,
            gate_b: 0x3F40_0000,
            i464: 65,
            f43c: 5.0,
            v: [-1.0, 2.0, -3.0],
        };
        let mut s = base;
        apply(&mut s);
        assert_eq!(s.v.map(f32::to_bits), [0x8000_0000, 0, 0x8000_0000]);
        let mut s = S { i464: 64, ..base };
        apply(&mut s);
        assert_eq!(s.v, [-1.0, 2.0, -3.0]);
        let mut s = S { i464: -65, ..base };
        apply(&mut s);
        assert_eq!(s.v.map(f32::to_bits), [0x8000_0000, 0, 0x8000_0000]);
        let mut s = S {
            f43c: 5.0001,
            ..base
        };
        apply(&mut s);
        assert_eq!(s.v, [-1.0, 2.0, -3.0]);
        let mut s = S { f43c: -5.0, ..base };
        apply(&mut s);
        assert_eq!(s.v.map(f32::to_bits), [0x8000_0000, 0, 0x8000_0000]);
        let mut s = S {
            f43c: f32::NAN,
            ..base
        };
        apply(&mut s);
        assert_eq!(s.v.map(f32::to_bits), [0x8000_0000, 0, 0x8000_0000]);
        let mut s = S {
            gate_a: 0x3EFF_FFFF,
            ..base
        };
        apply(&mut s);
        assert_eq!(s.v, [-1.0, 2.0, -3.0]);
        let mut s = S {
            gate_b: 0x3F3F_FFFF,
            ..base
        };
        apply(&mut s);
        assert_eq!(s.v, [-1.0, 2.0, -3.0]);
    }

    #[test]
    fn r621gp_518240_copies_32byte_name_then_calls_handler_and_optional_callback() {
        assert_eq!(R621GP_518240_NAME_OFF, 4);
        assert_eq!(R621GP_518240_ARG_OFF, 0x24);
        assert_eq!(R621GP_518240_CB_OFF, 0x54);
        assert_eq!(R621GP_518240_NAME_LEN, 32);
        assert_eq!(R621GP_518240_HANDLER_OBSERVED, 0);
        assert_eq!(R621GP_518240_BUFFER_ZERO_RUN, 64);
        assert_eq!(R621GP_518240_FLAG_OBSERVED, 0);
        assert_eq!(R621GP_518240_OK_OBSERVED, 0);
        r621gp_has(R621GP_CODE[11], 21, &[0xBB, 0x20, 0x00, 0x00, 0x00]);
        r621gp_has(R621GP_CODE[11], 26, &[0xB8, 0x5D, 0x36, 0x85, 0x00]);
        r621gp_has(R621GP_CODE[11], 34, &[0xE8, 0xB9, 0x4D, 0x03, 0x00]);
        r621gp_has(R621GP_CODE[11], 41, &[0x88, 0x25, 0x7C, 0x36, 0x85, 0x00]);
        r621gp_has(R621GP_CODE[11], 61, &[0xFF, 0x15, 0xA4, 0x5F, 0x82, 0x00]);
        r621gp_has(R621GP_CODE[11], 67, &[0x83, 0xC4, 0x08]);
        r621gp_has(R621GP_CODE[11], 76, &[0x83, 0x78, 0x54, 0x00]);
        r621gp_has(
            R621GP_CODE[11],
            99,
            &[0xC7, 0x05, 0x90, 0x36, 0x85, 0x00, 0x01, 0x00, 0x00, 0x00],
        );
        fn strncpy_(dst: &mut [u8; 32], src: &[u8]) {
            let mut i = 0usize;
            while i < 32 && i < src.len() && src[i] != 0 {
                dst[i] = src[i];
                i += 1;
            }
            while i < 32 {
                dst[i] = 0;
                i += 1;
            }
        }
        let mut dst = [0xAAu8; 32];
        strncpy_(&mut dst, b"ABC");
        assert_eq!(&dst[0..4], b"ABC\0");
        assert_eq!(&dst[4..32], &[0u8; 28]);
        let mut dst = [0xAAu8; 32];
        let src: Vec<u8> = vec![b'x'; 40];
        strncpy_(&mut dst, &src);
        assert_eq!(&dst[0..32], &[b'x'; 32]);
        let mut dst = [0xAAu8; 32];
        strncpy_(&mut dst, b"");
        assert_eq!(dst, [0u8; 32]);
        fn flow(
            src: &[u8],
            handler_ret: i32,
            cb_ret: Option<i32>,
            a1_token: i32,
        ) -> (i32, bool, [u8; 32]) {
            let mut dst = [0xAAu8; 32];
            strncpy_(&mut dst, src);
            let flag = 0u8;
            assert_eq!(flag, 0);
            let r = handler_ret;
            let ret = match cb_ret {
                Some(v) => v,
                None => a1_token,
            };
            (ret, r == 0, dst)
        }
        let (ret, ok, out) = flow(b"NFS4_AI", 0, None, 0x1111_0000);
        assert_eq!(ret, 0x1111_0000);
        assert!(ok);
        assert_eq!(&out[0..9], b"NFS4_AI\0\0");
        let (ret, ok, _) = flow(b"NFS4_AI", 5, None, 0x1111_0000);
        assert_eq!(ret, 0x1111_0000);
        assert!(!ok);
        let (ret, ok, _) = flow(b"NFS4_AI", 0, Some(0x2222_0000), 0x1111_0000);
        assert_eq!(ret, 0x2222_0000);
        assert!(ok);
        let (ret, ok, _) = flow(b"NFS4_AI", 1, Some(0x2222_0000), 0x1111_0000);
        assert_eq!(ret, 0x2222_0000);
        assert!(!ok);
    }

    #[test]
    fn r621gp_525930_clears_two_slots_when_probe_succeeds() {
        assert_eq!(R621GP_525930_SLOTS, 2);
        assert_eq!(R621GP_525930_ENABLED_OBSERVED, 1);
        assert!(R621GP_525930_ALL_ZERO_OBSERVED);
        r621gp_has(R621GP_CODE[12], 63, &[0x83, 0x7D, 0xFC, 0x02]);
        r621gp_has(
            R621GP_CODE[12],
            72,
            &[0x8B, 0x04, 0x85, 0x54, 0xEE, 0x87, 0x00],
        );
        r621gp_has(
            R621GP_CODE[12],
            18,
            &[0x8B, 0x3C, 0x85, 0x84, 0xEE, 0x87, 0x00],
        );
        r621gp_has(
            R621GP_CODE[12],
            34,
            &[0x89, 0x14, 0x85, 0x84, 0xEE, 0x87, 0x00],
        );
        r621gp_has(R621GP_CODE[12], 44, &[0x89, 0x15, 0x7C, 0xEE, 0x87, 0x00]);
        r621gp_has(
            R621GP_CODE[12],
            50,
            &[0x89, 0x14, 0xC5, 0x28, 0xF3, 0x87, 0x00],
        );
        r621gp_has(R621GP_CODE[12], 79, &[0xE8, 0x2C, 0x56, 0x02, 0x00]);
        r621gp_has(R621GP_CODE[12], 106, &[0x89, 0x3D, 0x7C, 0xEE, 0x87, 0x00]);
        fn sweep(
            probe_in: &[u32; 2],
            probe: impl Fn(u32) -> i32,
            active: &mut [u32; 2],
            pending: &mut [u32; 2],
            cur: &mut u32,
        ) {
            for i in 0..2 {
                if probe(probe_in[i]) != 0 && active[i] != 0 {
                    pending[i] = 0;
                    *cur = 0;
                    active[i] = 0;
                }
            }
        }
        let mut active = [0x1111u32, 0x2222];
        let mut pending = [0x3333u32, 0x4444];
        let mut cur = 0x1111u32;
        sweep(
            &[7, 9],
            |x| if x == 7 { 1 } else { 0 },
            &mut active,
            &mut pending,
            &mut cur,
        );
        assert_eq!(active, [0, 0x2222]);
        assert_eq!(pending, [0, 0x4444]);
        assert_eq!(cur, 0);
        let mut active = [0x1111u32, 0x2222];
        let mut pending = [0x3333u32, 0x4444];
        let mut cur = 0x1111u32;
        sweep(&[7, 9], |_| 1, &mut active, &mut pending, &mut cur);
        assert_eq!(active, [0, 0]);
        assert_eq!(pending, [0, 0]);
        assert_eq!(cur, 0);
        let mut active = [0u32, 0x2222];
        let mut pending = [0x3333u32, 0x4444];
        let mut cur = 0x9999u32;
        sweep(&[7, 9], |_| 1, &mut active, &mut pending, &mut cur);
        assert_eq!(active, [0, 0]);
        assert_eq!(pending, [0x3333, 0]);
        assert_eq!(cur, 0);
        let mut active = [0x1111u32, 0x2222];
        let mut pending = [0x3333u32, 0x4444];
        let mut cur = 0x1111u32;
        sweep(&[7, 9], |_| 0, &mut active, &mut pending, &mut cur);
        assert_eq!(active, [0x1111, 0x2222]);
        assert_eq!(pending, [0x3333, 0x4444]);
        assert_eq!(cur, 0x1111);
    }

    #[test]
    fn r621gp_565298_selects_table_pointer_and_word_by_bit_priority() {
        assert_eq!(R621GP_565298_PTR_BIT1, 0x0057_B0B0);
        assert_eq!(R621GP_565298_PTR_BIT2, 0x0057_B0F0);
        assert_eq!(R621GP_565298_PTR_BIT4, 0x0057_B290);
        assert_eq!(R621GP_565298_PTR_BIT8, 0x0057_B1A0);
        assert_eq!(R621GP_565298_WORD_OBSERVED, 0x0400);
        assert_eq!(R621GP_565298_WORD_OBSERVED, 1024);
        assert_eq!(R621GP_565298_CURRENT_OBSERVED, R621GP_565298_PTR_BIT8);
        r621gp_has(R621GP_CODE[13], 3, &[0xA8, 0x08]);
        r621gp_has(R621GP_CODE[13], 7, &[0xA8, 0x02]);
        r621gp_has(R621GP_CODE[13], 11, &[0xA8, 0x04]);
        r621gp_has(R621GP_CODE[13], 15, &[0xA8, 0x01]);
        r621gp_has(R621GP_CODE[13], 25, &[0xA1, 0x10, 0x04, 0x9F, 0x00]);
        r621gp_has(R621GP_CODE[13], 30, &[0xBE, 0x00, 0x04, 0x00, 0x00]);
        r621gp_has(R621GP_CODE[13], 35, &[0xA3, 0x18, 0x04, 0x9F, 0x00]);
        r621gp_has(
            R621GP_CODE[13],
            40,
            &[0x66, 0x89, 0x35, 0x50, 0x03, 0x9F, 0x00],
        );
        r621gp_has(R621GP_CODE[13], 49, &[0xA1, 0x08, 0x04, 0x9F, 0x00]);
        r621gp_has(R621GP_CODE[13], 54, &[0xB9, 0x00, 0x02, 0x00, 0x00]);
        r621gp_has(R621GP_CODE[13], 74, &[0xA1, 0x0C, 0x04, 0x9F, 0x00]);
        r621gp_has(R621GP_CODE[13], 99, &[0xA1, 0x04, 0x04, 0x9F, 0x00]);
        r621gp_has(R621GP_CODE[13], 104, &[0xBA, 0x00, 0x01, 0x00, 0x00]);
        #[derive(Clone, Copy, Debug, PartialEq)]
        struct Reg {
            ptr: u32,
            word: u16,
        }
        fn select(reg: &mut Reg, al: u8) -> i32 {
            if al & 8 != 0 {
                reg.ptr = R621GP_565298_PTR_BIT8;
                reg.word = R621GP_565298_WORD_BIT8;
            } else if al & 2 != 0 {
                reg.ptr = R621GP_565298_PTR_BIT2;
                reg.word = R621GP_565298_WORD_BIT2;
            } else if al & 4 != 0 {
                reg.ptr = R621GP_565298_PTR_BIT4;
                reg.word = R621GP_565298_WORD_BIT4;
            } else if al & 1 != 0 {
                reg.ptr = R621GP_565298_PTR_BIT1;
                reg.word = R621GP_565298_WORD_BIT1;
            }
            0
        }
        for al in 0u8..16 {
            let expected = if al & 8 != 0 {
                (R621GP_565298_PTR_BIT8, R621GP_565298_WORD_BIT8)
            } else if al & 2 != 0 {
                (R621GP_565298_PTR_BIT2, R621GP_565298_WORD_BIT2)
            } else if al & 4 != 0 {
                (R621GP_565298_PTR_BIT4, R621GP_565298_WORD_BIT4)
            } else if al & 1 != 0 {
                (R621GP_565298_PTR_BIT1, R621GP_565298_WORD_BIT1)
            } else {
                (R621GP_565298_CURRENT_OBSERVED, R621GP_565298_WORD_OBSERVED)
            };
            let mut reg = Reg {
                ptr: R621GP_565298_CURRENT_OBSERVED,
                word: R621GP_565298_WORD_OBSERVED,
            };
            assert_eq!(select(&mut reg, al), 0);
            assert_eq!((reg.ptr, reg.word), expected, "al {al:#x}");
        }
    }
}
