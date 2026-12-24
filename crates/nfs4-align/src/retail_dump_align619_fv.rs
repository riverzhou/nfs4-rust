//! Round 619 Batch FV -- dump-numeric alignment of 14 functions (81-83 B).
//!
//! Every code byte, direct `call rel32` target, immediate and global value
//! quoted below was read through `tools/research/dump_align_kit.py` from the
//! seven sparse read-only dumps (ranges sidecars, never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! No image or perceptual metric is involved.

#![allow(dead_code)]

/// Dump order used by every `R619FV_*` per-dump array.
pub const R619FV_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R619FV_NAMES: [&str; 14] = [
    "sub_4A4470",
    "sub_53D5D0",
    "sub_54CBF0",
    "sub_553240",
    "sub_41D1F0",
    "sub_45E3A0",
    "sub_4A9670",
    "sub_4FB880",
    "sub_5194F0",
    "sub_560D48",
    "sub_58B127",
    "sub_58BBA0",
    "sub_40B1E0",
    "sub_42E820",
];

pub const R619FV_EAS: [u32; 14] = [
    0x004A_4470,
    0x0053_D5D0,
    0x0054_CBF0,
    0x0055_3240,
    0x0041_D1F0,
    0x0045_E3A0,
    0x004A_9670,
    0x004F_B880,
    0x0051_94F0,
    0x0056_0D48,
    0x0058_B127,
    0x0058_BBA0,
    0x0040_B1E0,
    0x0042_E820,
];

pub const R619FV_SIZES: [u16; 14] = [81, 81, 81, 81, 82, 82, 82, 82, 82, 82, 82, 82, 83, 83];

pub const R619FV_CODE_SHA256: [&str; 14] = [
    "51585a98c1f57f2224df0cf543c039357658939970a0cccc3df995e45581f4f0",
    "23e7d2fa8d3d2c491b78db0dc233add2215b237690fa902b626db0145b200018",
    "10b9e48de16788defbddce2ec204d03c3837f220442a1ba00b6313d7e2706f20",
    "3e285a897d7aff92ce3f0c1fb77c623eee1f02d6392d2c9bd2eebd6189fe6e0d",
    "76a9e7f481389ec21ae393d7f4542ef6cfd8945e955853e2d7dd261c7cfaf66b",
    "ffcc72bbd28ccd1ba052399e31b84c4489f8ded224036d2cd8369febee49b069",
    "91b34d0837fbde5ee5c1c31761c33011e8c2c09573fe812a9fed90174ff39413",
    "6b32a35605b23177308b87ac1394334f5123568ce4414a58250a69b7a4fd5bc8",
    "b20bdb1427dbf65f930b2bc9b7f975150eb7dee73ee09f3007c932832fe4e003",
    "705dae372beaf9779acb975103c4f45158b0762c4042fc44b027542d80aa0609",
    "ad9a4868725bf6795d54ba48a92543455bc998a60fb87467a96f36f1a22338ff",
    "8166c335323120b9d3bd85c47117537361c6e1343c85b217b52aeac18dbe9e97",
    "d2c3302c9c42fe9ec83591ff7592491af69ca0972a50819c1d75ef5559866693",
    "09e921da8566fe6acb6d0cf49af49cca4f7263b16825cdda3fc4fd259bfe49a9",
];

pub const R619FV_CODE_FNV64: [u64; 14] = [
    0xDAAC_5259_47E4_707B,
    0x57AE_1C7B_C798_4016,
    0xC112_B9BF_7131_364A,
    0x40B4_2726_AB22_959C,
    0xFDF1_FFE1_33BE_0029,
    0x492D_67A6_0D62_11FB,
    0xE966_EE6C_2EA1_C83E,
    0x20AF_914F_5056_F4FB,
    0x2DED_1B62_20F1_3407,
    0xF4B5_13CD_9534_447A,
    0x812D_04F8_26B6_17AB,
    0x659F_3064_49AD_9E66,
    0xDEFA_4E73_38DA_2E9E,
    0xEB1B_CAB3_3C1E_1F6B,
];

pub const R619FV_CODE: [&[u8]; 14] = [
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x31, 0xD2, 0x89, 0x55, 0xFC, 0x89, 0x55, 0xF8,
        0xEB, 0x0C, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x83,
        0x7D, 0xF8, 0x02, 0x7F, 0x26, 0x8B, 0x45, 0xF8, 0x8B, 0x04, 0x85, 0x18, 0x48, 0x7C, 0x00,
        0x83, 0xE0, 0x7F, 0x83, 0xF8, 0x7F, 0x75, 0xE2, 0x8B, 0x45, 0xF8, 0x8B, 0x04, 0x85, 0x24,
        0x48, 0x7C, 0x00, 0x83, 0xE0, 0x7F, 0x83, 0xF8, 0x7F, 0x74, 0xCA, 0xEB, 0xCE, 0x8B, 0x45,
        0xFC, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0xC7, 0x45, 0xFC, 0x68,
        0x00, 0x8B, 0x00, 0x83, 0x7D, 0xF4, 0x01, 0x75, 0x07, 0xC7, 0x45, 0xFC, 0x70, 0x07, 0x8B,
        0x00, 0x31, 0xF6, 0x89, 0x75, 0xF8, 0xEB, 0x06, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x83,
        0x7D, 0xF8, 0x32, 0x7D, 0x14, 0x8B, 0x55, 0xF8, 0x8B, 0x45, 0xF4, 0xE8, 0xE3, 0xFE, 0xFF,
        0xFF, 0x84, 0xC0, 0x75, 0xE5, 0x8B, 0x45, 0xF8, 0xEB, 0x05, 0xB8, 0xFF, 0xFF, 0xFF, 0xFF,
        0x89, 0xEC, 0x5D, 0x5E, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x31, 0xC0, 0xA0, 0x8C, 0x44, 0x5C, 0x00, 0x83, 0xC0, 0x07, 0x24, 0xF8,
        0x8B, 0x15, 0x7C, 0x44, 0x5C, 0x00, 0x89, 0xC1, 0xA1, 0x84, 0x44, 0x5C, 0x00, 0x29, 0xD0,
        0x8B, 0x1D, 0x80, 0x44, 0x5C, 0x00, 0x89, 0xC2, 0xA1, 0x88, 0x44, 0x5C, 0x00, 0x29, 0xD8,
        0x0F, 0xAF, 0xD0, 0x0F, 0xAF, 0xD1, 0x89, 0xD0, 0xC1, 0xFA, 0x1F, 0xC1, 0xE2, 0x03, 0x1B,
        0xC2, 0xC1, 0xF8, 0x03, 0x83, 0xC0, 0x12, 0x83, 0xF9, 0x08, 0x75, 0x05, 0x05, 0x00, 0x03,
        0x00, 0x00, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x56, 0x57, 0x55, 0x89, 0xC5, 0x89, 0xD7, 0x89, 0xCE, 0x89, 0xDA, 0x85, 0xDB, 0x74, 0x36,
        0x89, 0xD0, 0xD1, 0xF8, 0x0F, 0xAF, 0xC6, 0x8D, 0x1C, 0x07, 0xB9, 0x02, 0x00, 0x00, 0x00,
        0x89, 0xD8, 0x8B, 0x44, 0x01, 0xFC, 0xF7, 0xD9, 0x8D, 0x0C, 0xCD, 0x20, 0x00, 0x00, 0x00,
        0xD3, 0xE8, 0x89, 0xE9, 0x29, 0xC1, 0x89, 0xC8, 0x74, 0x14, 0x85, 0xC9, 0x7E, 0x04, 0x4A,
        0x8D, 0x3C, 0x33, 0xD1, 0xFA, 0x85, 0xD2, 0x75, 0xCA, 0x31, 0xC0, 0x5D, 0x5F, 0x5E, 0xC3,
        0x89, 0xD8, 0x5D, 0x5F, 0x5E, 0xC3,
    ],
    &[
        0x50, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0xC7, 0x45, 0xF8, 0x00, 0x00, 0x80, 0x3F, 0xA1,
        0xE4, 0x4C, 0x7C, 0x00, 0x83, 0xE8, 0x0C, 0x83, 0xF8, 0x06, 0x77, 0x29, 0xFF, 0x24, 0x85,
        0xD4, 0xD1, 0x41, 0x00, 0x83, 0x3D, 0xF0, 0x4C, 0x7C, 0x00, 0x00, 0x75, 0x19, 0xC7, 0x45,
        0xF8, 0xC3, 0xF5, 0x88, 0x3F, 0xEB, 0x10, 0xC7, 0x45, 0xF8, 0x14, 0xAE, 0x87, 0x3F, 0xEB,
        0x07, 0xC7, 0x45, 0xF8, 0x0A, 0xD7, 0x83, 0x3F, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0xD9,
        0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x58, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x1C, 0x89, 0x45, 0xE4, 0x89, 0x55, 0xE8, 0x89, 0x5D, 0xEC,
        0x89, 0x4D, 0xF0, 0x8B, 0x45, 0xE4, 0x8B, 0x55, 0xF0, 0x29, 0xD0, 0x89, 0x45, 0xF4, 0x8B,
        0x45, 0xE8, 0x8B, 0x4D, 0x08, 0x29, 0xC8, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xEC, 0x8B, 0x5D,
        0x0C, 0x29, 0xD8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xF4, 0x0F, 0xAF, 0x45, 0xF4, 0x8B, 0x55,
        0xF8, 0x0F, 0xAF, 0x55, 0xF8, 0x01, 0xD0, 0x8B, 0x55, 0xFC, 0x0F, 0xAF, 0x55, 0xFC, 0x01,
        0xD0, 0x89, 0xEC, 0x5D, 0xC2, 0x08, 0x00,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0xD9, 0x45, 0x18, 0x83, 0xEC, 0x08, 0xDD, 0x1C, 0x24,
        0xD9, 0x45, 0x14, 0x83, 0xEC, 0x08, 0xDD, 0x1C, 0x24, 0x68, 0xD0, 0x80, 0x59, 0x00, 0x68,
        0xD0, 0x14, 0x74, 0x00, 0xE8, 0xE9, 0xC7, 0x09, 0x00, 0x83, 0xC4, 0x18, 0x6A, 0x00, 0x6A,
        0x00, 0x6A, 0x01, 0xB9, 0x10, 0x8C, 0x5B, 0x00, 0xBB, 0x01, 0x00, 0x00, 0x00, 0x6A, 0x00,
        0xBA, 0x08, 0x8C, 0x5B, 0x00, 0xB8, 0x02, 0x00, 0x00, 0x00, 0xE8, 0x45, 0x83, 0xFD, 0xFF,
        0x5D, 0x5A, 0x59, 0x5B, 0xC2, 0x08, 0x00,
    ],
    &[
        0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x89, 0x5D,
        0xF8, 0x8B, 0x45, 0xF4, 0x8A, 0x00, 0x88, 0x45, 0xFC, 0x66, 0x83, 0x3D, 0x0E, 0x65, 0x82,
        0x00, 0x00, 0x75, 0x26, 0x31, 0xC0, 0x8A, 0x45, 0xFC, 0x83, 0xF8, 0x16, 0x7D, 0x1C, 0x31,
        0xC0, 0x8A, 0x45, 0xFC, 0x98, 0x8D, 0x0C, 0x85, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x5D, 0xF8,
        0x8B, 0x55, 0xF4, 0x8B, 0x45, 0xF0, 0xFF, 0x91, 0x84, 0xD2, 0x5B, 0x00, 0xB8, 0x01, 0x00,
        0x00, 0x00, 0x89, 0xEC, 0x5D, 0x59, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x31, 0xD2, 0x89, 0x55, 0xFC,
        0xEB, 0x06, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x55, 0xF8, 0x3B,
        0x42, 0x04, 0x7D, 0x2B, 0x8B, 0x45, 0xFC, 0xC1, 0xE0, 0x04, 0x03, 0x45, 0xF8, 0x83, 0x78,
        0x0C, 0x00, 0x74, 0xE0, 0x8B, 0x45, 0xFC, 0xC1, 0xE0, 0x04, 0x8B, 0x55, 0xF8, 0x01, 0xC2,
        0x8B, 0x45, 0xFC, 0xC1, 0xE0, 0x04, 0x03, 0x45, 0xF8, 0x8B, 0x40, 0x10, 0xFF, 0x52, 0x0C,
        0xEB, 0xC4, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x56, 0x57, 0x89, 0xC6, 0x89, 0xD7, 0x6A, 0x00, 0x2E, 0xFF, 0x15, 0x88, 0xF5,
        0x58, 0x00, 0x89, 0xC3, 0x89, 0xFA, 0x31, 0xC0, 0xE8, 0xB4, 0xFD, 0xFF, 0xFF, 0xBA, 0xBC,
        0x61, 0x5C, 0x00, 0xFF, 0x15, 0x4C, 0x5F, 0x5C, 0x00, 0xE8, 0x4C, 0x75, 0x01, 0x00, 0x89,
        0xF0, 0xE8, 0xF5, 0x79, 0x01, 0x00, 0xB8, 0x21, 0x00, 0x00, 0x00, 0xE8, 0x77, 0x1C, 0x00,
        0x00, 0xFF, 0x15, 0x8C, 0x5F, 0x5C, 0x00, 0xB8, 0xFF, 0x00, 0x00, 0x00, 0xE8, 0x67, 0x1C,
        0x00, 0x00, 0x5F, 0x5E, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x83, 0x3D, 0x50, 0xAC, 0x5C, 0x00, 0x00, 0x55, 0x8B, 0xEC, 0x75, 0x1F, 0x68, 0x50, 0xAC,
        0x5C, 0x00, 0x68, 0x3C, 0x9C, 0x5C, 0x00, 0xE8, 0xB6, 0xEB, 0xFF, 0xFF, 0x85, 0xC0, 0x74,
        0x0C, 0xC7, 0x05, 0x50, 0xAC, 0x5C, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xEB, 0x23, 0x83, 0x3D,
        0x50, 0xAC, 0x5C, 0x00, 0xFF, 0xB8, 0x49, 0x00, 0x00, 0x80, 0x74, 0x15, 0xFF, 0x75, 0x18,
        0xFF, 0x75, 0x14, 0xFF, 0x75, 0x10, 0xFF, 0x75, 0x0C, 0xFF, 0x75, 0x08, 0xFF, 0x15, 0x50,
        0xAC, 0x5C, 0x00, 0x5D, 0xC2, 0x14, 0x00,
    ],
    &[
        0x83, 0x3D, 0xDC, 0xAC, 0x5C, 0x00, 0x00, 0x55, 0x8B, 0xEC, 0x75, 0x1F, 0x68, 0xDC, 0xAC,
        0x5C, 0x00, 0x68, 0xB4, 0x9E, 0x5C, 0x00, 0xE8, 0x3D, 0xE1, 0xFF, 0xFF, 0x85, 0xC0, 0x74,
        0x0C, 0xC7, 0x05, 0xDC, 0xAC, 0x5C, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xEB, 0x23, 0x83, 0x3D,
        0xDC, 0xAC, 0x5C, 0x00, 0xFF, 0xB8, 0x49, 0x00, 0x00, 0x80, 0x74, 0x15, 0xFF, 0x75, 0x18,
        0xFF, 0x75, 0x14, 0xFF, 0x75, 0x10, 0xFF, 0x75, 0x0C, 0xFF, 0x75, 0x08, 0xFF, 0x15, 0xDC,
        0xAC, 0x5C, 0x00, 0x5D, 0xC2, 0x14, 0x00,
    ],
    &[
        0x52, 0x56, 0x55, 0x89, 0xE5, 0x8B, 0x15, 0x4C, 0x4D, 0x7C, 0x00, 0x3B, 0x15, 0x54, 0x4D,
        0x7C, 0x00, 0x7D, 0x0C, 0xC7, 0x05, 0x1C, 0xCA, 0x5C, 0x00, 0x49, 0xEE, 0xA0, 0x41, 0xEB,
        0x0A, 0xC7, 0x05, 0x1C, 0xCA, 0x5C, 0x00, 0xDF, 0xCF, 0x32, 0x41, 0x31, 0xF6, 0x89, 0x35,
        0x20, 0xCA, 0x5C, 0x00, 0x89, 0x35, 0x24, 0xCA, 0x5C, 0x00, 0x89, 0x35, 0x28, 0xCA, 0x5C,
        0x00, 0x89, 0x35, 0x2C, 0xCA, 0x5C, 0x00, 0x89, 0x35, 0x18, 0xCA, 0x5C, 0x00, 0x89, 0x35,
        0x14, 0xCA, 0x5C, 0x00, 0x5D, 0x5E, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x8A, 0x15, 0xF2, 0xEB, 0x5A, 0x00, 0x84, 0xD2, 0x74, 0x26, 0xA1,
        0x00, 0x3D, 0x7C, 0x00, 0x31, 0xD2, 0xA3, 0xFC, 0xEB, 0x5A, 0x00, 0xA1, 0x04, 0x3D, 0x7C,
        0x00, 0x89, 0x15, 0x00, 0x3D, 0x7C, 0x00, 0xA3, 0x00, 0xEC, 0x5A, 0x00, 0x89, 0x15, 0x04,
        0x3D, 0x7C, 0x00, 0x30, 0xD2, 0xEB, 0x16, 0xA1, 0xFC, 0xEB, 0x5A, 0x00, 0xA3, 0x00, 0x3D,
        0x7C, 0x00, 0xA1, 0x00, 0xEC, 0x5A, 0x00, 0xB2, 0x01, 0xA3, 0x04, 0x3D, 0x7C, 0x00, 0x88,
        0x15, 0xF2, 0xEB, 0x5A, 0x00, 0x5D, 0x5A, 0xC3,
    ],
];

/// Direct `call rel32` sites as (offset in body, target VA).
pub const R619FV_DIRECT_CALLS: [&[(u16, u32)]; 14] = [
    &[],
    &[(0x38, 0x0053D4F0)],
    &[],
    &[],
    &[],
    &[],
    &[(0x22, 0x00545E80), (0x46, 0x00481A00)],
    &[],
    &[],
    &[
        (0x17, 0x00560B18),
        (0x27, 0x005782C0),
        (0x2E, 0x00578770),
        (0x38, 0x005629FC),
        (0x48, 0x005629FC),
    ],
    &[(0x16, 0x00589CF8)],
    &[(0x16, 0x00589CF8)],
    &[],
    &[],
];

/// FNV-1a 64 over a dumped function body.
pub fn r619fv_fnv64(data: &[u8]) -> u64 {
    let mut h = 0xCBF2_9CE4_8422_2325u64;
    for &b in data {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

/// Decode the `call rel32` target at `off` in a dumped body.
pub fn r619fv_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let end = off.checked_add(5)?;
    if code.get(off..end)?.first() != Some(&0xE8) {
        return None;
    }
    let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
    Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
}

// ===========================================================================
// 0x004A4470 -- 81 B: count indices where both masked score words are 0x7F.
// ===========================================================================

/// `dword_7C4818[0..3]` in dump order (pairfinal..pause): all zero.
pub const R619FV_4A4470_A: [[u32; 3]; 7] = [[0; 3]; 7];
/// `dword_7C4824[0..3]` in dump order: all zero.
pub const R619FV_4A4470_B: [[u32; 3]; 7] = [[0; 3]; 7];

/// `sub_4A4470` @ 0x004A4470: `v2=0; for i in 0..=2 { if a[i]&0x7F==0x7F &&
/// b[i]&0x7F==0x7F { v2+=1 } }; return v2`. Caller `sub_4A4540` case 3 ORs
/// `1 << dword_7C4CE4` into one of the two arrays (dword_74140C == 3 / 7).
pub fn r619fv_4a4470(a: &[u32; 3], b: &[u32; 3]) -> i32 {
    let mut v2 = 0;
    for i in 0..3 {
        if a[i] & 0x7F == 0x7F && b[i] & 0x7F == 0x7F {
            v2 += 1;
        }
    }
    v2
}

// ===========================================================================
// 0x0053D5D0 -- 81 B: first zero entry of the 50-record player flag table.
// ===========================================================================

/// `sub_53D4F0(a1, i)` returns `table[36*i]`; the 50 sampled flag bytes at
/// 0x8B0068 (a1 != 1) and 0x8B0770 (a1 == 1) are identical in all seven
/// dumps: 23 ones followed by 27 zeros.
pub const R619FV_53D5D0_FLAGS0: [u8; 50] = [
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];
pub const R619FV_53D5D0_FLAGS1: [u8; 50] = R619FV_53D5D0_FLAGS0;

/// `sub_53D5D0` @ 0x0053D5D0 (`eax=a1`): return the first `i` in `0..50`
/// for which `sub_53D4F0(a1, i)` is zero, else -1. The two table addresses
/// 0x8B0068/0x8B0770 loaded at +0x0B/+0x18 into the local are dead stores;
/// the actual selection happens inside `sub_53D4F0`.
pub fn r619fv_53d5d0(flags: &[u8; 50]) -> i32 {
    for i in 0..50 {
        if flags[i] == 0 {
            return i as i32;
        }
    }
    -1
}

// ===========================================================================
// 0x0054CBF0 -- 81 B: surface byte size from dumped rectangle and bpp globals.
// ===========================================================================

/// Dump values of the four dwords 0x5C447C, 0x5C4480, 0x5C4484, 0x5C4488 in
/// dump order: zero in 7/7 dumps.
pub const R619FV_54CBF0_DUMP_DWORDS: [[u32; 4]; 7] = [[0; 4]; 7];
/// `byte_5C448C` in dump order: 0x10 (16 bpp) in 7/7 dumps.
pub const R619FV_54CBF0_DUMP_BPP: [u8; 7] = [0x10; 7];

/// `sub_54CBF0` @ 0x0054CBF0: `v0=(bpp+7)&0xF8`;
/// `p = v0*(dword_5C4488-dword_5C4480)*(dword_5C4484-dword_5C447C)` in 32-bit
/// wrapping arithmetic; C signed `/8` truncates toward zero, which is
/// `(p + (p<0 ? 7 : 0)) >> 3`; then `+18`, and `+0x300` iff `v0==8`.
pub fn r619fv_54cbf0(bpp: u8, w0: u32, w1: u32, h0: u32, h1: u32) -> i32 {
    let v0 = (bpp as u32).wrapping_add(7) & 0xF8;
    let p = v0
        .wrapping_mul(w1.wrapping_sub(w0))
        .wrapping_mul(h1.wrapping_sub(h0)) as i32;
    let adjusted = p.wrapping_add(if p < 0 { 7 } else { 0 });
    let mut result = (adjusted >> 3).wrapping_add(18);
    if v0 == 8 {
        result = result.wrapping_add(0x300);
    }
    result
}

// ===========================================================================
// 0x00553240 -- 81 B: binary search for a u16 key in a stride-11 table.
// ===========================================================================

/// `sub_553240` @ 0x00553240 (`eax=key, edx=base, ecx=stride, ebx=count`).
/// Binary search: `mid=count>>1; entry=base+stride*mid; key_at_entry =
/// HIWORD(*(u32*)(entry-2))` (the u16 at `entry`). Match returns `entry`;
/// `key > key_at_entry` sets `count=(count-1)>>1, base=entry+stride`,
/// otherwise `count>>=1`; `count==0` returns 0. Caller 0x005532E0 passes
/// stride 11 and `count=*(u32*)(a1+32)`, `base=*(u32*)(a1+48)`, `key=a2`.
pub fn r619fv_553240(
    key: i32,
    base: i32,
    stride: i32,
    count: i32,
    key_at: impl Fn(i32) -> u16,
) -> i32 {
    let mut base = base;
    let mut count = count;
    if count == 0 {
        return 0;
    }
    loop {
        let mid = count >> 1;
        let entry = base.wrapping_add(stride.wrapping_mul(mid));
        let k = key_at(entry) as i32;
        if key == k {
            return entry;
        }
        if key.wrapping_sub(k) > 0 {
            count = count.wrapping_sub(1);
            base = entry.wrapping_add(stride);
        }
        count >>= 1;
        if count == 0 {
            return 0;
        }
    }
}

// ===========================================================================
// 0x0041D1F0 -- 82 B: 3D acceleration multiplier from two dumped globals.
// ===========================================================================

/// Jump-table entries at 0x41D1D4 for `mode-12` in 0..=6, identical in 7/7 dumps.
pub const R619FV_41D1F0_JT: [u32; 7] = [
    0x0041_D22D, // 12 -> 1.03
    0x0041_D234, // 13 -> default
    0x0041_D234, // 14 -> default
    0x0041_D224, // 15 -> 1.06
    0x0041_D22D, // 16 -> 1.03
    0x0041_D234, // 17 -> default
    0x0041_D212, // 18 -> flag==0 ? 1.07 : default
];
pub const R619FV_41D1F0_BITS_103: u32 = 0x3F83_D70A; // 1.03f
pub const R619FV_41D1F0_BITS_106: u32 = 0x3F87_AE14; // 1.06f
pub const R619FV_41D1F0_BITS_107: u32 = 0x3F88_F5C3; // 1.07f
pub const R619FV_41D1F0_BITS_100: u32 = 0x3F80_0000; // 1.0f
/// `dword_7C4CE4` in dump order: zero in 7/7 dumps.
pub const R619FV_41D1F0_DUMP_MODE: [u32; 7] = [0; 7];
/// `dword_7C4CF0` in dump order: zero in 7/7 dumps.
pub const R619FV_41D1F0_DUMP_FLAG: [u32; 7] = [0; 7];

/// `sub_41D1F0` @ 0x0041D1F0: switch on `dword_7C4CE4`: 12/16 -> 1.03f,
/// 15 -> 1.06f, 18 with `dword_7C4CF0==0` -> 1.07f, otherwise 1.0f.
pub fn r619fv_41d1f0(mode: u32, flag: u32) -> f32 {
    let bits = match mode {
        12 | 16 => R619FV_41D1F0_BITS_103,
        15 => R619FV_41D1F0_BITS_106,
        18 if flag == 0 => R619FV_41D1F0_BITS_107,
        _ => R619FV_41D1F0_BITS_100,
    };
    f32::from_bits(bits)
}

// ===========================================================================
// 0x0045E3A0 -- 82 B: squared integer distance to a dumped point.
// ===========================================================================

/// Four sample `(x,y,z)` triples from the 379-entry dump table at 0x5B099C
/// (x), 0x5B09A0 (y), 0x5B09A4 (z), stride 16.
pub const R619FV_45E3A0_PTS: [[i32; 3]; 4] =
    [[104, 82, 19], [95, 99, 104], [16, 11, 25], [240, 240, 240]];
/// Ids at 0x5B09A8 for the first three sample points (stride 16).
pub const R619FV_45E3A0_IDS: [i32; 3] = [3, 8, 7];
/// Squared distances 0-1, 0-2 and 0-378 computed from those dumped entries.
pub const R619FV_45E3A0_DIST: [i32; 3] = [7595, 12821, 92301];

/// `sub_45E3A0` @ 0x0045E3A0: `(eax-ecx)^2 + (edx-[ebp+8])^2 +
/// (ebx-[ebp+0xC])^2` in 32-bit wrapping arithmetic. Caller 0x0045E400
/// passes `(eax,edx,ebx)=point`, `(ecx,[ebp+8],[ebp+0xC])=table entry`.
pub fn r619fv_45e3a0(eax: i32, edx: i32, ecx: i32, ebx: i32, s1: i32, s2: i32) -> i32 {
    let dx = eax.wrapping_sub(ecx);
    let dy = edx.wrapping_sub(s1);
    let dz = ebx.wrapping_sub(s2);
    dx.wrapping_mul(dx)
        .wrapping_add(dy.wrapping_mul(dy))
        .wrapping_add(dz.wrapping_mul(dz))
}

// ===========================================================================
// 0x004A9670 -- 82 B: "Min Value %f, Max Value %f" warning dialog.
// ===========================================================================

pub const R619FV_4A9670_FMT: &[u8] = b"Min Value %f, Max Value %f";
pub const R619FV_4A9670_FMT_ADDR: u32 = 0x0059_80D0;
pub const R619FV_4A9670_BUF: u32 = 0x0074_14D0;
pub const R619FV_4A9670_WARNING_PTR: u32 = 0x0059_813C; // *0x5B8C08
pub const R619FV_4A9670_OK_PTR: u32 = 0x0059_8145; // *0x5B8C10
/// First byte of the 0x7414D0 sprintf buffer in dump order: empty (0) x7
/// (all 256 bytes read there are zero in every dump).
pub const R619FV_4A9670_DUMP_BUF_FIRST: [u8; 7] = [0; 7];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R619fv481a00Args {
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
pub const R619FV_4A9670_DIALOG_ARGS: R619fv481a00Args = R619fv481a00Args {
    a1: 2,
    a2: 0x005B_8C08,
    a3: 0x005B_8C10,
    a4: 1,
    a5: 0,
    a6: 1,
    a7: 0,
    a8: 0,
};

/// `sub_4A9670` @ 0x004A9670 (stdcall, two f32 args on the stack at
/// [ebp+0x14]/[ebp+0x18], pushed as min then max by caller 0x004A96D0).
/// `sprintf_(&unk_7414D0, "Min Value %f, Max Value %f", min, max)` then
/// returns `sub_481A00(2, &off_5B8C08, &off_5B8C10, 1, 0, 1, 0, 0)`: a
/// "Warning!" dialog whose second string is the 0x7414D0 buffer and whose
/// button label is "OK".
pub fn r619fv_4a9670(
    min: f32,
    max: f32,
    text: &mut Vec<u8>,
    mut dialog: impl FnMut(R619fv481a00Args) -> i32,
) -> i32 {
    text.clear();
    text.extend_from_slice(format!("Min Value {:.6}, Max Value {:.6}", min, max).as_bytes());
    text.push(0);
    dialog(R619FV_4A9670_DIALOG_ARGS)
}

// ===========================================================================
// 0x004FB880 -- 82 B: tag dispatch through the 22-entry table at 0x5BD284.
// ===========================================================================

/// 22 dwords at 0x5BD284, identical in 7/7 dumps.
pub const R619FV_4FB880_TABLE: [u32; 22] = [
    0x004F_C5B0,
    0x004F_BDC0,
    0x004F_C370,
    0x004F_C620,
    0x004E_AF00,
    0x004E_AF70,
    0x004E_AE90,
    0x004F_C260,
    0x0051_DA00,
    0x0051_DB80,
    0x0051_B460,
    0x0051_D380,
    0x0047_A070,
    0x0044_F220,
    0x0052_3CA0,
    0x0052_40A0,
    0x0052_3E90,
    0x004F_2270,
    0x004E_B050,
    0x004E_B1B0,
    0x004E_B100,
    0x004E_B1E0,
];
/// `word_82650E` in dump order: zero in 7/7 dumps (dispatch enabled).
pub const R619FV_4FB880_WORD_82650E: [u16; 7] = [0; 7];

/// `sub_4FB880` @ 0x004FB880 (`eax=a1, edx=a2`): tag = `*a2` (u8). If
/// `word_82650E==0 && tag<0x16`, call `table[tag](eax=a1, edx=a2,
/// ecx=4*tag)`; always returns 1.
pub fn r619fv_4fb880(
    word_82650e: u16,
    a1: u32,
    tag: u8,
    table: &[u32; 22],
    mut dispatch: impl FnMut(u32, u32, u32, u32),
) -> i32 {
    if word_82650e == 0 && (tag as u32) < 0x16 {
        let idx = tag as u32;
        dispatch(table[idx as usize], a1, tag as u32, idx * 4);
    }
    1
}

// ===========================================================================
// 0x005194F0 -- 82 B: invoke every non-null callback in a queue object.
// ===========================================================================

/// Dump values of the queue pointer globals 0x853B90 and 0x853B94 per dump.
pub const R619FV_5194F0_QUEUE0_PTRS: [u32; 7] = [
    0x05C3_3A80,
    0x032A_3A80,
    0x0335_3A80,
    0x032C_3A80,
    0x032A_3A80,
    0,
    0x0322_3A80,
];
pub const R619FV_5194F0_QUEUE1_PTRS: [u32; 7] = [
    0x05C3_0878,
    0x032A_0878,
    0x0335_0878,
    0x032C_0878,
    0x032A_0878,
    0,
    0x0322_0878,
];
/// Counts at `*0x853B90 + 4` / `*0x853B94 + 4` per dump: 36 / 56, or 0 when
/// the queue pointer itself is zero (dialog).
pub const R619FV_5194F0_COUNTS: [[u32; 2]; 7] = [
    [36, 56],
    [36, 56],
    [36, 56],
    [36, 56],
    [36, 56],
    [0, 0],
    [36, 56],
];
/// First three `(callback, arg)` pairs at object+8+16*i (+4 callback, +8 arg).
pub const R619FV_5194F0_SAMPLE: [[(u32, u32); 3]; 2] = [
    [
        (0x0044_1A00, 0),
        (0x0052_B400, 0x0066_1D98),
        (0x0052_B400, 0x0066_286C),
    ],
    [
        (0x004F_4310, 0x0066_1D98),
        (0x004F_4310, 0x0066_286C),
        (0x004F_4310, 0x0066_3340),
    ],
];

/// `sub_5194F0` @ 0x005194F0 (`eax=object`): for i in `0..*(u32*)(obj+4)`,
/// if `*(u32*)(obj+16*i+12) != 0` call it with `eax=*(u32*)(obj+16*i+16)`.
/// With the 8-byte queue header this is record i at obj+8+16*i, callback at
/// record+4 and arg at record+8. Returns the final i (= count).
pub fn r619fv_5194f0(
    count: u32,
    mut slot: impl FnMut(usize) -> (u32, u32),
    mut call: impl FnMut(u32, u32),
) -> u32 {
    let mut i = 0u32;
    while i < count {
        let (callback, arg) = slot(i as usize);
        if callback != 0 {
            call(callback, arg);
        }
        i += 1;
    }
    i
}

// ===========================================================================
// 0x00560D48 -- 82 B: CRT startup sequence (module handle + hooks + init).
// ===========================================================================

pub const R619FV_560D48_HOOK_A_SLOT: u32 = 0x005C_5F4C;
pub const R619FV_560D48_HOOK_B_SLOT: u32 = 0x005C_5F8C;
pub const R619FV_560D48_HOOK_A_TARGET: u32 = 0x0056_0AFC; // sub_560AFC -> nullsub_3
pub const R619FV_560D48_HOOK_B_TARGET: u32 = 0x0058_1648; // __SigInit_
pub const R619FV_560D48_HOOK_A_EDX: u32 = 0x005C_61BC;
pub const R619FV_560D48_GETMODULE_IMPORT: u32 = 0x0058_F588; // cs:[0x58F588] GetModuleHandleA
pub const R619FV_560D48_INITRTNS_ARGS: [u32; 2] = [0x21, 0xFF];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R619fv560d48Event {
    GetModuleHandleA,
    Sub560b18 { eax: u32, edx: u32, ebx: u32 },
    HookA { edx: u32 },
    InitStackLimits,
    NewExceptionHandler { eax: u32 },
    InitRtns { eax: u32 },
    HookB,
}

/// `sub_560D48` @ 0x00560D48 (`eax=entry_eax, edx=entry_edx`).
/// Order from the dumped body: GetModuleHandleA(NULL); `sub_560B18(eax=0,
/// edx=entry_edx, ebx=hmod)`; indirect hook A (edx=0x5C61BC);
/// `__init_stack_limits_`; `__NewExceptionHandler_` (eax=entry_eax);
/// `__InitRtns(0x21)`; indirect hook B; return `__InitRtns(0xFF)`.
pub fn r619fv_560d48(
    entry_eax: u32,
    entry_edx: u32,
    mut get_module_handle_a: impl FnMut() -> u32,
    mut init_rtns: impl FnMut(u32) -> u32,
    mut step: impl FnMut(R619fv560d48Event),
) -> u32 {
    step(R619fv560d48Event::GetModuleHandleA);
    let hmod = get_module_handle_a();
    step(R619fv560d48Event::Sub560b18 {
        eax: 0,
        edx: entry_edx,
        ebx: hmod,
    });
    step(R619fv560d48Event::HookA {
        edx: R619FV_560D48_HOOK_A_EDX,
    });
    step(R619fv560d48Event::InitStackLimits);
    step(R619fv560d48Event::NewExceptionHandler { eax: entry_eax });
    let _first = init_rtns(R619FV_560D48_INITRTNS_ARGS[0]);
    step(R619fv560d48Event::HookB);
    init_rtns(R619FV_560D48_INITRTNS_ARGS[1])
}

// ===========================================================================
// 0x0058B127 / 0x0058BBA0 -- 82 B: lazy TAPI proc resolution, 5-arg forward.
// ===========================================================================

pub const R619FV_58B_ERR: u32 = 0x8000_0049;
pub const R619FV_58B_GET_PTR: u32 = 0x0058_9CF8; // _GetTheFunctionPtr@8
pub const R619FV_58B127_SLOT: u32 = 0x005C_AC50;
pub const R619FV_58B127_NAME: u32 = 0x005C_9C3C; // "lineGetDevCaps"
pub const R619FV_58B127_NAME_STR: &[u8] = b"lineGetDevCaps";
pub const R619FV_58BBA0_SLOT: u32 = 0x005C_ACDC;
pub const R619FV_58BBA0_NAME: u32 = 0x005C_9EB4; // "lineMakeCall"
pub const R619FV_58BBA0_NAME_STR: &[u8] = b"lineMakeCall";
/// `(dword_5CAC50, dword_5CACDC)` per dump: both zero in 7/7 dumps.
pub const R619FV_58B_DUMP_SLOTS: [[u32; 2]; 7] = [[0; 2]; 7];

/// Shared body of `sub_58B127` / `sub_58BBA0`: if `*slot==0`, call
/// `GetTheFunctionPtr(name, slot)`. A non-zero return means failure: store
/// -1 in the slot and return that code (0x80000049). A zero return leaves
/// the resolved proc pointer in the slot. If the slot is -1 return
/// 0x80000049 without calling; otherwise forward the five stack args.
pub fn r619fv_58b_call(
    slot: &mut u32,
    mut resolve: impl FnMut(&mut u32) -> u32,
    mut invoke: impl FnMut(u32, [u32; 5]) -> u32,
    args: [u32; 5],
) -> u32 {
    if *slot == 0 {
        let r = resolve(slot);
        if r != 0 {
            *slot = u32::MAX;
            return r;
        }
    }
    if *slot == u32::MAX {
        return R619FV_58B_ERR;
    }
    invoke(*slot, args)
}

// ===========================================================================
// 0x0040B1E0 -- 83 B: choose a time constant and clear a 0x1C-byte state block.
// ===========================================================================

pub const R619FV_40B1E0_GT: u32 = 0x41A0_EE49; // 20.11635f
pub const R619FV_40B1E0_GE: u32 = 0x4132_CFDF; // 11.17575f
/// `(dword_7C4D4C, dword_7C4D54)` per dump: (1, 7) in 7/7 dumps.
pub const R619FV_40B1E0_DUMP_IN: [[u32; 2]; 7] = [[1, 7]; 7];
/// `dword_5CCA1C` per dump: 1101065801 in 6 dumps, 0 in dialog.
pub const R619FV_40B1E0_DUMP_OUT_5CCA1C: [u32; 7] = [
    1_101_065_801,
    1_101_065_801,
    1_101_065_801,
    1_101_065_801,
    1_101_065_801,
    0,
    1_101_065_801,
];
/// `dword_5CCA20` (also 0x5CCA24/28/2C) per dump: zero in 7/7 dumps.
pub const R619FV_40B1E0_DUMP_ZERO: [u32; 7] = [0; 7];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R619fv40b1e0State {
    pub dword_5cca1c: u32,
    pub dword_5cca14: u32,
    pub dword_5cca18: u32,
    pub dword_5cca20: u32,
    pub dword_5cca24: u32,
    pub dword_5cca28: u32,
    pub dword_5cca2c: u32,
}

/// `sub_40B1E0` @ 0x0040B1E0: if `dword_7C4D4C >= dword_7C4D54` store
/// 0x4132CFDF (1093849055) into `dword_5CCA1C`, else 0x41A0EE49
/// (1101065801); then zero 0x5CCA20, 24, 28, 2C, 18, 14.
pub fn r619fv_40b1e0(dword_7c4d4c: u32, dword_7c4d54: u32) -> R619fv40b1e0State {
    let c = if dword_7c4d4c >= dword_7c4d54 {
        R619FV_40B1E0_GE
    } else {
        R619FV_40B1E0_GT
    };
    R619fv40b1e0State {
        dword_5cca1c: c,
        dword_5cca14: 0,
        dword_5cca18: 0,
        dword_5cca20: 0,
        dword_5cca24: 0,
        dword_5cca28: 0,
        dword_5cca2c: 0,
    }
}

// ===========================================================================
// 0x0042E820 -- 83 B: toggle between two saved-value pairs.
// ===========================================================================

/// `byte_5AEBF2` per dump: 1 in 7/7 dumps.
pub const R619FV_42E820_DUMP_BYTE: [u8; 7] = [1; 7];
/// `(dword_7C3D00, dword_7C3D04)` per dump.
pub const R619FV_42E820_DUMP_7C3D: [[u32; 2]; 7] = [
    [100, 100],
    [100, 100],
    [100, 100],
    [100, 100],
    [100, 100],
    [97, 97],
    [97, 97],
];
/// `(dword_5AEBFC, dword_5AEC00)` per dump.
pub const R619FV_42E820_DUMP_5AEB: [[u32; 2]; 7] = [
    [100, 100],
    [100, 100],
    [100, 100],
    [100, 100],
    [100, 100],
    [97, 127],
    [97, 97],
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R619fv42e820State {
    pub byte_5aebf2: u8,
    pub dword_7c3d00: u32,
    pub dword_7c3d04: u32,
    pub dword_5aebfc: u32,
    pub dword_5aec00: u32,
}

/// `sub_42E820` @ 0x0042E820: if `byte_5AEBF2 != 0`, save 7C3D00->5AEBFC and
/// 7C3D04->5AEC00, zero 7C3D00/7C3D04, set byte=0 and return old 7C3D04;
/// otherwise restore 5AEBFC->7C3D00 and 5AEC00->7C3D04, set byte=1 and
/// return old 5AEC00.
pub fn r619fv_42e820(st: &mut R619fv42e820State) -> u32 {
    if st.byte_5aebf2 != 0 {
        st.dword_5aebfc = st.dword_7c3d00;
        let r = st.dword_7c3d04;
        st.dword_7c3d00 = 0;
        st.dword_5aec00 = r;
        st.dword_7c3d04 = 0;
        st.byte_5aebf2 = 0;
        r
    } else {
        st.dword_7c3d00 = st.dword_5aebfc;
        let r = st.dword_5aec00;
        st.byte_5aebf2 = 1;
        st.dword_7c3d04 = r;
        r
    }
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn r619fv_anchor(code: &[u8], off: usize, pat: &[u8]) {
        assert_eq!(&code[off..off + pat.len()], pat, "anchor at {:#x}", off);
    }

    #[test]
    fn r619fv_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(R619FV_NAMES.len(), 14);
        assert_eq!(R619FV_EAS.len(), 14);
        assert_eq!(R619FV_SIZES.len(), 14);
        assert_eq!(R619FV_CODE_SHA256.len(), 14);
        assert_eq!(R619FV_CODE_FNV64.len(), 14);
        assert_eq!(R619FV_CODE.len(), 14);
        assert_eq!(R619FV_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R619FV_CODE[i].len(),
                R619FV_SIZES[i] as usize,
                "{}",
                R619FV_NAMES[i]
            );
            assert_eq!(
                r619fv_fnv64(R619FV_CODE[i]),
                R619FV_CODE_FNV64[i],
                "{}",
                R619FV_NAMES[i]
            );
            assert_eq!(R619FV_CODE_SHA256[i].len(), 64);
            for &(off, target) in R619FV_DIRECT_CALLS[i] {
                assert_eq!(
                    r619fv_call_target(R619FV_CODE[i], R619FV_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R619FV_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 10);
        assert_eq!(R619FV_SIZES.iter().sum::<u16>(), 1146);
        assert_eq!(R619FV_EAS[0], 0x004A_4470);
        assert_eq!(R619FV_SIZES[0], 81);
        assert_eq!(R619FV_EAS[13], 0x0042_E820);
        assert_eq!(R619FV_SIZES[13], 83);
    }

    #[test]
    fn r619fv_4a4470_dump_zero_arrays_and_low7_count() {
        r619fv_anchor(R619FV_CODE[0], 0x2D, &[0x83, 0xE0, 0x7F, 0x83, 0xF8, 0x7F]);
        r619fv_anchor(R619FV_CODE[0], 0x29, &[0x18, 0x48, 0x7C, 0x00]);
        r619fv_anchor(R619FV_CODE[0], 0x3B, &[0x24, 0x48, 0x7C, 0x00]);
        assert_eq!(R619FV_4A4470_A, [[0u32; 3]; 7]);
        assert_eq!(R619FV_4A4470_B, [[0u32; 3]; 7]);
        for i in 0..7 {
            assert_eq!(r619fv_4a4470(&R619FV_4A4470_A[i], &R619FV_4A4470_B[i]), 0);
        }
        assert_eq!(r619fv_4a4470(&[0x7F, 0xFF, 0x7E], &[0xFF, 0x7F, 0x7F]), 2);
        assert_eq!(r619fv_4a4470(&[0x7F; 3], &[0x7F; 3]), 3);
        assert_eq!(r619fv_4a4470(&[0x80, 0x00, 0xFF], &[0x7F, 0x7F, 0x7F]), 1);
        assert_eq!(r619fv_4a4470(&[0xFF; 3], &[0xFF; 3]), 3);
    }

    #[test]
    fn r619fv_53d5d0_dump_flag_tables_first_zero_23() {
        r619fv_anchor(
            R619FV_CODE[1],
            0x0B,
            &[0xC7, 0x45, 0xFC, 0x68, 0x00, 0x8B, 0x00],
        );
        r619fv_anchor(
            R619FV_CODE[1],
            0x18,
            &[0xC7, 0x45, 0xFC, 0x70, 0x07, 0x8B, 0x00],
        );
        r619fv_anchor(R619FV_CODE[1], 0x2C, &[0x83, 0x7D, 0xF8, 0x32]);
        r619fv_anchor(R619FV_CODE[1], 0x46, &[0xB8, 0xFF, 0xFF, 0xFF, 0xFF]);
        assert_eq!(R619FV_53D5D0_FLAGS0, R619FV_53D5D0_FLAGS1);
        assert_eq!(&R619FV_53D5D0_FLAGS0[..23], &[1u8; 23]);
        assert_eq!(&R619FV_53D5D0_FLAGS0[23..], &[0u8; 27]);
        assert_eq!(r619fv_53d5d0(&R619FV_53D5D0_FLAGS0), 23);
        assert_eq!(r619fv_53d5d0(&R619FV_53D5D0_FLAGS1), 23);
        let mut all_one = [1u8; 50];
        assert_eq!(r619fv_53d5d0(&all_one), -1);
        all_one[0] = 0;
        assert_eq!(r619fv_53d5d0(&all_one), 0);
        all_one[0] = 1;
        all_one[49] = 0;
        assert_eq!(r619fv_53d5d0(&all_one), 49);
    }

    #[test]
    fn r619fv_54cbf0_dump_zero_rect_bpp16_returns_18() {
        r619fv_anchor(R619FV_CODE[2], 0x05, &[0xA0, 0x8C, 0x44, 0x5C, 0x00]);
        r619fv_anchor(R619FV_CODE[2], 0x0A, &[0x83, 0xC0, 0x07, 0x24, 0xF8]);
        r619fv_anchor(R619FV_CODE[2], 0x40, &[0x83, 0xC0, 0x12, 0x83, 0xF9, 0x08]);
        r619fv_anchor(R619FV_CODE[2], 0x48, &[0x05, 0x00, 0x03, 0x00, 0x00]);
        assert_eq!(R619FV_54CBF0_DUMP_DWORDS, [[0u32; 4]; 7]);
        assert_eq!(R619FV_54CBF0_DUMP_BPP, [0x10u8; 7]);
        for i in 0..7 {
            let d = R619FV_54CBF0_DUMP_DWORDS[i];
            assert_eq!(
                r619fv_54cbf0(R619FV_54CBF0_DUMP_BPP[i], d[1], d[3], d[0], d[2]),
                18
            );
        }
        assert_eq!(r619fv_54cbf0(8, 0, 320, 0, 200), 64_786);
        assert_eq!(r619fv_54cbf0(32, 0, 640, 0, 480), 1_228_818);
        assert_eq!(r619fv_54cbf0(24, 0, 800, 0, 600), 1_440_018);
        assert_eq!(r619fv_54cbf0(16, 8, 0, 0, 1), 2);
        assert_eq!(r619fv_54cbf0(1, 0, 8, 0, 1), 794);
    }

    #[test]
    fn r619fv_553240_binary_search_u16_keys_stride_11() {
        r619fv_anchor(R619FV_CODE[3], 0x20, &[0x8B, 0x44, 0x01, 0xFC]);
        r619fv_anchor(R619FV_CODE[3], 0x2D, &[0xD3, 0xE8]);
        r619fv_anchor(R619FV_CODE[3], 0x3F, &[0xD1, 0xFA]);
        const KEYS: [u16; 9] = [32, 40, 50, 60, 70, 80, 90, 100, 120];
        let base = 0x1000i32;
        let stride = 11i32;
        let mut buf = vec![0xAAu8; (KEYS.len() as i32 * stride) as usize + 2];
        for (i, k) in KEYS.iter().enumerate() {
            let off = i * 11;
            buf[off..off + 2].copy_from_slice(&k.to_le_bytes());
        }
        let read = |addr: i32| -> u16 {
            let off = (addr - base) as usize;
            u16::from_le_bytes([buf[off], buf[off + 1]])
        };
        for (i, k) in KEYS.iter().enumerate() {
            assert_eq!(
                r619fv_553240(*k as i32, base, stride, KEYS.len() as i32, read),
                base + 11 * i as i32,
                "key {k}"
            );
        }
        for missing in [31, 35, 130, 0xFFFF] {
            assert_eq!(
                r619fv_553240(missing, base, stride, KEYS.len() as i32, read),
                0,
                "missing {missing}"
            );
        }
        assert_eq!(r619fv_553240(32, base, stride, 0, read), 0);
        assert_eq!(r619fv_553240(32, base, stride, 1, read), base);
        let small = |addr: i32| -> u16 {
            if addr == base {
                32
            } else {
                40
            }
        };
        assert_eq!(r619fv_553240(40, base, stride, 2, small), base + stride);
        assert_eq!(r619fv_553240(33, base, stride, 2, small), 0);
    }

    #[test]
    fn r619fv_41d1f0_dump_mode0_and_switch_bits() {
        r619fv_anchor(
            R619FV_CODE[4],
            0x1B,
            &[0xFF, 0x24, 0x85, 0xD4, 0xD1, 0x41, 0x00],
        );
        r619fv_anchor(
            R619FV_CODE[4],
            0x22,
            &[0x83, 0x3D, 0xF0, 0x4C, 0x7C, 0x00, 0x00],
        );
        r619fv_anchor(R619FV_CODE[4], 0x2E, &[0xC3, 0xF5, 0x88, 0x3F]);
        r619fv_anchor(R619FV_CODE[4], 0x37, &[0x14, 0xAE, 0x87, 0x3F]);
        r619fv_anchor(R619FV_CODE[4], 0x40, &[0x0A, 0xD7, 0x83, 0x3F]);
        assert_eq!(
            R619FV_41D1F0_JT,
            [
                0x0041_D22D,
                0x0041_D234,
                0x0041_D234,
                0x0041_D224,
                0x0041_D22D,
                0x0041_D234,
                0x0041_D212
            ]
        );
        assert_eq!(R619FV_41D1F0_DUMP_MODE, [0u32; 7]);
        assert_eq!(R619FV_41D1F0_DUMP_FLAG, [0u32; 7]);
        for i in 0..7 {
            let r = r619fv_41d1f0(R619FV_41D1F0_DUMP_MODE[i], R619FV_41D1F0_DUMP_FLAG[i]);
            assert_eq!(r.to_bits(), 0x3F80_0000, "dump {i}");
            assert_eq!(r, 1.0f32);
        }
        assert_eq!(r619fv_41d1f0(12, 1).to_bits(), 0x3F83_D70A);
        assert_eq!(r619fv_41d1f0(16, 0).to_bits(), 0x3F83_D70A);
        assert_eq!(r619fv_41d1f0(15, 0).to_bits(), 0x3F87_AE14);
        assert_eq!(r619fv_41d1f0(18, 0).to_bits(), 0x3F88_F5C3);
        assert_eq!(r619fv_41d1f0(18, 1).to_bits(), 0x3F80_0000);
        for m in [0u32, 11, 13, 14, 17, 19, 0xFFFF_FFFF] {
            assert_eq!(r619fv_41d1f0(m, 0).to_bits(), 0x3F80_0000, "mode {m}");
        }
        assert_eq!(1.03f32.to_bits(), 0x3F83_D70A);
        assert_eq!(1.06f32.to_bits(), 0x3F87_AE14);
        assert_eq!(1.07f32.to_bits(), 0x3F88_F5C3);
        assert!((r619fv_41d1f0(15, 0) - 1.06).abs() <= 1e-7);
        assert!((r619fv_41d1f0(18, 0) - 1.07).abs() <= 1e-7);
    }

    #[test]
    fn r619fv_45e3a0_dump_point_distances() {
        r619fv_anchor(R619FV_CODE[5], 0x36, &[0x0F, 0xAF, 0x45, 0xF4]);
        r619fv_anchor(R619FV_CODE[5], 0x3D, &[0x0F, 0xAF, 0x55, 0xF8]);
        r619fv_anchor(R619FV_CODE[5], 0x46, &[0x0F, 0xAF, 0x55, 0xFC]);
        r619fv_anchor(R619FV_CODE[5], 0x4F, &[0xC2, 0x08, 0x00]);
        assert_eq!(R619FV_45E3A0_IDS, [3, 8, 7]);
        let dist = |a: [i32; 3], b: [i32; 3]| r619fv_45e3a0(a[0], a[1], b[0], a[2], b[1], b[2]);
        let p = R619FV_45E3A0_PTS;
        assert_eq!(dist(p[0], p[1]), R619FV_45E3A0_DIST[0]);
        assert_eq!(dist(p[0], p[2]), R619FV_45E3A0_DIST[1]);
        assert_eq!(dist(p[0], p[3]), R619FV_45E3A0_DIST[2]);
        assert_eq!(dist(p[0], p[1]), 7595);
        assert_eq!(dist(p[0], p[2]), 12821);
        assert_eq!(dist(p[0], p[3]), 92301);
        assert_eq!(dist(p[0], p[0]), 0);
        assert_eq!(r619fv_45e3a0(0, 0, 0, 0, 0, 0), 0);
        assert_eq!(r619fv_45e3a0(1, 2, 4, 8, 16, 32), 781);
    }

    #[test]
    fn r619fv_4a9670_dump_format_and_dialog_arguments() {
        r619fv_anchor(R619FV_CODE[6], 0x18, &[0x68, 0xD0, 0x80, 0x59, 0x00]);
        r619fv_anchor(R619FV_CODE[6], 0x1D, &[0x68, 0xD0, 0x14, 0x74, 0x00]);
        r619fv_anchor(R619FV_CODE[6], 0x30, &[0xB9, 0x10, 0x8C, 0x5B, 0x00]);
        r619fv_anchor(R619FV_CODE[6], 0x3C, &[0xBA, 0x08, 0x8C, 0x5B, 0x00]);
        r619fv_anchor(R619FV_CODE[6], 0x41, &[0xB8, 0x02, 0x00, 0x00, 0x00]);
        assert_eq!(R619FV_4A9670_FMT, b"Min Value %f, Max Value %f");
        assert_eq!(R619FV_4A9670_FMT_ADDR, 0x0059_80D0);
        assert_eq!(R619FV_4A9670_BUF, 0x0074_14D0);
        assert_eq!(R619FV_4A9670_WARNING_PTR, 0x0059_813C);
        assert_eq!(R619FV_4A9670_OK_PTR, 0x0059_8145);
        assert_eq!(R619FV_4A9670_DUMP_BUF_FIRST, [0u8; 7]);
        let mut text = vec![1u8, 2, 3];
        let got = RefCell::new(Vec::new());
        let ret = r619fv_4a9670(1.5, 2.25, &mut text, |a| {
            got.borrow_mut().push(a);
            7
        });
        assert_eq!(text, b"Min Value 1.500000, Max Value 2.250000\0".to_vec());
        assert_eq!(ret, 7);
        assert_eq!(*got.borrow(), vec![R619FV_4A9670_DIALOG_ARGS]);
        let mut text2 = Vec::new();
        let _ = r619fv_4a9670(-5.0, 10.0, &mut text2, |_| 0);
        assert_eq!(
            text2,
            b"Min Value -5.000000, Max Value 10.000000\0".to_vec()
        );
    }

    #[test]
    fn r619fv_4fb880_dump_table_22_dispatch() {
        r619fv_anchor(
            R619FV_CODE[7],
            0x18,
            &[0x66, 0x83, 0x3D, 0x0E, 0x65, 0x82, 0x00, 0x00],
        );
        r619fv_anchor(R619FV_CODE[7], 0x27, &[0x83, 0xF8, 0x16]);
        r619fv_anchor(R619FV_CODE[7], 0x42, &[0xFF, 0x91, 0x84, 0xD2, 0x5B, 0x00]);
        r619fv_anchor(R619FV_CODE[7], 0x48, &[0xB8, 0x01, 0x00, 0x00, 0x00]);
        assert_eq!(R619FV_4FB880_WORD_82650E, [0u16; 7]);
        assert_eq!(R619FV_4FB880_TABLE.len(), 22);
        assert_eq!(R619FV_4FB880_TABLE[0], 0x004F_C5B0);
        assert_eq!(R619FV_4FB880_TABLE[21], 0x004E_B1E0);
        for i in 0..7 {
            let mut seen = Vec::new();
            for tag in 0..22u8 {
                seen.clear();
                let ret = r619fv_4fb880(
                    R619FV_4FB880_WORD_82650E[i],
                    0x1111,
                    tag,
                    &R619FV_4FB880_TABLE,
                    |f, a, d, c| seen.push((f, a, d, c)),
                );
                assert_eq!(ret, 1);
                assert_eq!(
                    seen,
                    vec![(
                        R619FV_4FB880_TABLE[tag as usize],
                        0x1111,
                        tag as u32,
                        4 * tag as u32
                    )],
                    "dump {i} tag {tag}"
                );
            }
        }
        for tag in [22u8, 23, 0xFF] {
            let mut seen = Vec::new();
            let ret = r619fv_4fb880(0, 1, tag, &R619FV_4FB880_TABLE, |f, _, _, _| seen.push(f));
            assert_eq!(ret, 1);
            assert!(seen.is_empty(), "tag {tag}");
        }
        let mut seen = Vec::new();
        let ret = r619fv_4fb880(1, 1, 0, &R619FV_4FB880_TABLE, |f, _, _, _| seen.push(f));
        assert_eq!(ret, 1);
        assert!(seen.is_empty());
    }

    #[test]
    fn r619fv_5194f0_dump_queue_counts_and_iteration() {
        r619fv_anchor(R619FV_CODE[8], 0x1D, &[0x3B, 0x42, 0x04]);
        r619fv_anchor(R619FV_CODE[8], 0x25, &[0xC1, 0xE0, 0x04]);
        r619fv_anchor(R619FV_CODE[8], 0x2B, &[0x83, 0x78, 0x0C, 0x00]);
        r619fv_anchor(R619FV_CODE[8], 0x45, &[0x8B, 0x40, 0x10]);
        r619fv_anchor(R619FV_CODE[8], 0x48, &[0xFF, 0x52, 0x0C]);
        assert_eq!(R619FV_5194F0_QUEUE0_PTRS[0], 0x05C3_3A80);
        assert_eq!(R619FV_5194F0_QUEUE1_PTRS[0], 0x05C3_0878);
        assert_eq!(R619FV_5194F0_QUEUE0_PTRS[5], 0);
        assert_eq!(R619FV_5194F0_QUEUE1_PTRS[5], 0);
        assert_eq!(R619FV_5194F0_COUNTS[0], [36, 56]);
        assert_eq!(R619FV_5194F0_COUNTS[5], [0, 0]);
        assert_eq!(R619FV_5194F0_SAMPLE[0][0], (0x0044_1A00, 0));
        assert_eq!(R619FV_5194F0_SAMPLE[0][2], (0x0052_B400, 0x0066_286C));
        assert_eq!(R619FV_5194F0_SAMPLE[1][0], (0x004F_4310, 0x0066_1D98));
        assert_eq!(R619FV_5194F0_SAMPLE[1][2], (0x004F_4310, 0x0066_3340));
        for q in 0..2 {
            let count = R619FV_5194F0_COUNTS[0][q];
            let calls = RefCell::new(Vec::new());
            let ret = r619fv_5194f0(
                count,
                |i| {
                    if i < 3 {
                        R619FV_5194F0_SAMPLE[q][i]
                    } else {
                        (0x0052_B400, i as u32)
                    }
                },
                |cb, arg| calls.borrow_mut().push((cb, arg)),
            );
            assert_eq!(ret, count);
            assert_eq!(calls.borrow().len(), count as usize);
            assert_eq!(calls.borrow()[0], R619FV_5194F0_SAMPLE[q][0]);
            assert_eq!(calls.borrow()[2], R619FV_5194F0_SAMPLE[q][2]);
            assert_eq!(calls.borrow()[count as usize - 1], (0x0052_B400, count - 1));
        }
        let mut seen = Vec::new();
        let ret = r619fv_5194f0(
            3,
            |i| {
                if i == 1 {
                    (0, 0xDEAD)
                } else {
                    (0x10 + i as u32, i as u32)
                }
            },
            |cb, arg| seen.push((cb, arg)),
        );
        assert_eq!(ret, 3);
        assert_eq!(seen, vec![(0x10, 0), (0x12, 2)]);
        assert_eq!(
            r619fv_5194f0(0, |_| unreachable!(), |_, _| unreachable!()),
            0
        );
    }

    #[test]
    fn r619fv_560d48_dump_hook_slots_and_order() {
        r619fv_anchor(
            R619FV_CODE[9],
            0x0A,
            &[0x2E, 0xFF, 0x15, 0x88, 0xF5, 0x58, 0x00],
        );
        r619fv_anchor(R619FV_CODE[9], 0x1C, &[0xBA, 0xBC, 0x61, 0x5C, 0x00]);
        r619fv_anchor(R619FV_CODE[9], 0x21, &[0xFF, 0x15, 0x4C, 0x5F, 0x5C, 0x00]);
        r619fv_anchor(R619FV_CODE[9], 0x33, &[0xB8, 0x21, 0x00, 0x00, 0x00]);
        r619fv_anchor(R619FV_CODE[9], 0x3D, &[0xFF, 0x15, 0x8C, 0x5F, 0x5C, 0x00]);
        r619fv_anchor(R619FV_CODE[9], 0x43, &[0xB8, 0xFF, 0x00, 0x00, 0x00]);
        assert_eq!(R619FV_560D48_HOOK_A_TARGET, 0x0056_0AFC);
        assert_eq!(R619FV_560D48_HOOK_B_TARGET, 0x0058_1648);
        assert_eq!(R619FV_560D48_GETMODULE_IMPORT, 0x0058_F588);
        assert_eq!(R619FV_560D48_INITRTNS_ARGS, [0x21, 0xFF]);
        let events = RefCell::new(Vec::new());
        let mut n = 0;
        let ret = r619fv_560d48(
            0x1234,
            0x5678,
            || 0x7700_0000,
            |arg| {
                n += 1;
                events
                    .borrow_mut()
                    .push(R619fv560d48Event::InitRtns { eax: arg });
                if n == 1 {
                    11
                } else {
                    77
                }
            },
            |ev| events.borrow_mut().push(ev),
        );
        assert_eq!(ret, 77);
        assert_eq!(
            *events.borrow(),
            vec![
                R619fv560d48Event::GetModuleHandleA,
                R619fv560d48Event::Sub560b18 {
                    eax: 0,
                    edx: 0x5678,
                    ebx: 0x7700_0000
                },
                R619fv560d48Event::HookA { edx: 0x005C_61BC },
                R619fv560d48Event::InitStackLimits,
                R619fv560d48Event::NewExceptionHandler { eax: 0x1234 },
                R619fv560d48Event::InitRtns { eax: 0x21 },
                R619fv560d48Event::HookB,
                R619fv560d48Event::InitRtns { eax: 0xFF },
            ]
        );
    }

    #[test]
    fn r619fv_58b127_dump_lazy_resolver_state_machine() {
        r619fv_anchor(R619FV_CODE[10], 0x11, &[0x68, 0x3C, 0x9C, 0x5C, 0x00]);
        r619fv_anchor(
            R619FV_CODE[10],
            0x1F,
            &[0xC7, 0x05, 0x50, 0xAC, 0x5C, 0x00, 0xFF, 0xFF, 0xFF, 0xFF],
        );
        r619fv_anchor(R619FV_CODE[10], 0x32, &[0xB8, 0x49, 0x00, 0x00, 0x80]);
        r619fv_anchor(R619FV_CODE[10], 0x48, &[0xFF, 0x15, 0x50, 0xAC, 0x5C, 0x00]);
        assert_eq!(R619FV_58B127_NAME_STR, b"lineGetDevCaps");
        assert_eq!(R619FV_58B127_NAME, 0x005C_9C3C);
        assert_eq!(R619FV_58B127_SLOT, 0x005C_AC50);
        assert_eq!(R619FV_58B_ERR, 0x8000_0049);
        assert_eq!(R619FV_58B_DUMP_SLOTS, [[0u32; 2]; 7]);
        let args = [1, 2, 3, 4, 5];
        let seen = RefCell::new(Vec::new());
        let mut slot = 0u32;
        let ret = r619fv_58b_call(
            &mut slot,
            |s| {
                *s = 0x7788_99AA;
                0
            },
            |p, a| {
                seen.borrow_mut().push((p, a));
                4242
            },
            args,
        );
        assert_eq!(ret, 4242);
        assert_eq!(slot, 0x7788_99AA);
        assert_eq!(*seen.borrow(), vec![(0x7788_99AA, args)]);
        let mut slot = 0u32;
        let ret = r619fv_58b_call(
            &mut slot,
            |_s| R619FV_58B_ERR,
            |_, _| panic!("must not call"),
            args,
        );
        assert_eq!(ret, R619FV_58B_ERR);
        assert_eq!(slot, u32::MAX);
        let ret = r619fv_58b_call(
            &mut slot,
            |_| panic!("cached -1 must not resolve"),
            |_, _| panic!("must not call"),
            args,
        );
        assert_eq!(ret, R619FV_58B_ERR);
        assert_eq!(slot, u32::MAX);
        let mut slot = 0x1234_5678u32;
        let ret = r619fv_58b_call(
            &mut slot,
            |_| panic!("cached pointer must not resolve"),
            |p, a| {
                assert_eq!(p, 0x1234_5678);
                assert_eq!(a, args);
                7
            },
            args,
        );
        assert_eq!(ret, 7);
        assert_eq!(slot, 0x1234_5678);
        let mut slot = 0xAAAAu32;
        let ret = r619fv_58b_call(
            &mut slot,
            |_| unreachable!(),
            |_, a| a[0] + a[1] * 10 + a[2] * 100 + a[3] * 1000 + a[4] * 10000,
            [1, 2, 3, 4, 5],
        );
        assert_eq!(ret, 54_321);
    }

    #[test]
    fn r619fv_58bba0_dump_lazy_resolver_state_machine() {
        r619fv_anchor(R619FV_CODE[11], 0x11, &[0x68, 0xB4, 0x9E, 0x5C, 0x00]);
        r619fv_anchor(
            R619FV_CODE[11],
            0x1F,
            &[0xC7, 0x05, 0xDC, 0xAC, 0x5C, 0x00, 0xFF, 0xFF, 0xFF, 0xFF],
        );
        r619fv_anchor(R619FV_CODE[11], 0x32, &[0xB8, 0x49, 0x00, 0x00, 0x80]);
        assert_eq!(R619FV_58BBA0_NAME_STR, b"lineMakeCall");
        assert_eq!(R619FV_58BBA0_NAME, 0x005C_9EB4);
        assert_eq!(R619FV_58BBA0_SLOT, 0x005C_ACDC);
        let args = [9, 8, 7, 6, 5];
        let mut slot = 0u32;
        let ret = r619fv_58b_call(
            &mut slot,
            |s| {
                *s = 0xCAFE_BABE;
                0
            },
            |p, a| {
                assert_eq!(p, 0xCAFE_BABE);
                assert_eq!(a, args);
                31337
            },
            args,
        );
        assert_eq!(ret, 31_337);
        assert_eq!(slot, 0xCAFE_BABE);
        let mut slot = 0u32;
        assert_eq!(
            r619fv_58b_call(
                &mut slot,
                |_| R619FV_58B_ERR,
                |_, _| panic!("must not call"),
                args
            ),
            R619FV_58B_ERR
        );
        assert_eq!(slot, u32::MAX);
        assert_eq!(
            r619fv_58b_call(
                &mut slot,
                |_| panic!("must not resolve again"),
                |_, _| panic!("must not call"),
                args
            ),
            R619FV_58B_ERR
        );
    }

    #[test]
    fn r619fv_40b1e0_dump_1_lt_7_branch_and_zeroing() {
        r619fv_anchor(R619FV_CODE[12], 0x19, &[0x49, 0xEE, 0xA0, 0x41]);
        r619fv_anchor(R619FV_CODE[12], 0x25, &[0xDF, 0xCF, 0x32, 0x41]);
        r619fv_anchor(R619FV_CODE[12], 0x2B, &[0x89, 0x35, 0x20, 0xCA, 0x5C, 0x00]);
        assert_eq!(R619FV_40B1E0_DUMP_IN, [[1, 7]; 7]);
        assert_eq!(R619FV_40B1E0_DUMP_ZERO, [0u32; 7]);
        for i in 0..7 {
            let st = r619fv_40b1e0(R619FV_40B1E0_DUMP_IN[i][0], R619FV_40B1E0_DUMP_IN[i][1]);
            assert_eq!(st.dword_5cca1c, 0x41A0_EE49, "dump {i}");
            assert_eq!(st.dword_5cca1c, 1_101_065_801);
            assert_eq!(st.dword_5cca14, 0);
            assert_eq!(st.dword_5cca18, 0);
            assert_eq!(
                [
                    st.dword_5cca20,
                    st.dword_5cca24,
                    st.dword_5cca28,
                    st.dword_5cca2c
                ],
                [0, 0, 0, 0]
            );
            if R619FV_40B1E0_DUMP_OUT_5CCA1C[i] != 0 {
                assert_eq!(st.dword_5cca1c, R619FV_40B1E0_DUMP_OUT_5CCA1C[i]);
            }
        }
        assert_eq!(r619fv_40b1e0(7, 7).dword_5cca1c, 0x4132_CFDF);
        assert_eq!(r619fv_40b1e0(8, 7).dword_5cca1c, 0x4132_CFDF);
        assert_eq!(r619fv_40b1e0(6, 7).dword_5cca1c, 0x41A0_EE49);
        assert_eq!(r619fv_40b1e0(0, 0).dword_5cca1c, 0x4132_CFDF);
        assert_eq!(0x4132_CFDF, 1_093_849_055);
        assert_eq!(0x41A0_EE49, 1_101_065_801);
        assert!((f32::from_bits(0x4132_CFDF) - 11.17575).abs() < 1e-5);
        assert!((f32::from_bits(0x41A0_EE49) - 20.11635).abs() < 1e-5);
    }

    #[test]
    fn r619fv_42e820_dump_toggle_state() {
        r619fv_anchor(R619FV_CODE[13], 0x04, &[0x8A, 0x15, 0xF2, 0xEB, 0x5A, 0x00]);
        r619fv_anchor(R619FV_CODE[13], 0x15, &[0xA3, 0xFC, 0xEB, 0x5A, 0x00]);
        r619fv_anchor(R619FV_CODE[13], 0x25, &[0xA3, 0x00, 0xEC, 0x5A, 0x00]);
        r619fv_anchor(R619FV_CODE[13], 0x4A, &[0x88, 0x15, 0xF2, 0xEB, 0x5A, 0x00]);
        assert_eq!(R619FV_42E820_DUMP_BYTE, [1u8; 7]);
        assert_eq!(R619FV_42E820_DUMP_7C3D[0], [100, 100]);
        assert_eq!(R619FV_42E820_DUMP_7C3D[5], [97, 97]);
        assert_eq!(R619FV_42E820_DUMP_5AEB[5], [97, 127]);
        let mut st = R619fv42e820State {
            byte_5aebf2: 1,
            dword_7c3d00: 100,
            dword_7c3d04: 100,
            dword_5aebfc: 100,
            dword_5aec00: 100,
        };
        assert_eq!(r619fv_42e820(&mut st), 100);
        assert_eq!(st.byte_5aebf2, 0);
        assert_eq!([st.dword_7c3d00, st.dword_7c3d04], [0, 0]);
        assert_eq!([st.dword_5aebfc, st.dword_5aec00], [100, 100]);
        assert_eq!(r619fv_42e820(&mut st), 100);
        assert_eq!(st.byte_5aebf2, 1);
        assert_eq!([st.dword_7c3d00, st.dword_7c3d04], [100, 100]);
        let mut st = R619fv42e820State {
            byte_5aebf2: 1,
            dword_7c3d00: 97,
            dword_7c3d04: 97,
            dword_5aebfc: 97,
            dword_5aec00: 127,
        };
        assert_eq!(r619fv_42e820(&mut st), 97);
        assert_eq!([st.dword_5aebfc, st.dword_5aec00], [97, 97]);
        assert_eq!([st.dword_7c3d00, st.dword_7c3d04], [0, 0]);
        assert_eq!(st.byte_5aebf2, 0);
        let mut st = R619fv42e820State {
            byte_5aebf2: 0,
            dword_7c3d00: 0,
            dword_7c3d04: 0,
            dword_5aebfc: 0x1111_2222,
            dword_5aec00: 0x3333_4444,
        };
        assert_eq!(r619fv_42e820(&mut st), 0x3333_4444);
        assert_eq!(
            [st.dword_7c3d00, st.dword_7c3d04],
            [0x1111_2222, 0x3333_4444]
        );
        assert_eq!(st.byte_5aebf2, 1);
        for i in 0..7 {
            let mut st = R619fv42e820State {
                byte_5aebf2: R619FV_42E820_DUMP_BYTE[i],
                dword_7c3d00: R619FV_42E820_DUMP_7C3D[i][0],
                dword_7c3d04: R619FV_42E820_DUMP_7C3D[i][1],
                dword_5aebfc: R619FV_42E820_DUMP_5AEB[i][0],
                dword_5aec00: R619FV_42E820_DUMP_5AEB[i][1],
            };
            let expect = if R619FV_42E820_DUMP_BYTE[i] != 0 {
                R619FV_42E820_DUMP_7C3D[i][1]
            } else {
                R619FV_42E820_DUMP_5AEB[i][1]
            };
            assert_eq!(r619fv_42e820(&mut st), expect, "dump {i}");
        }
    }
}
