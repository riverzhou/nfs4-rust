//! Round 620 Batch GG -- dump-numeric alignment of 14 functions (103-105 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! The dump globals/tables quoted in the tests were read through the same kit.

#![allow(dead_code)]

pub const R620GG_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R620GG_NAMES: [&str; 14] = [
    "sub_49AAC0",
    "sub_4B71F0",
    "sub_52DA30",
    "sub_5360A0",
    "sub_568E5D",
    "sub_574090",
    "sub_4108E0",
    "sub_411AC0",
    "sub_4E8E50",
    "sub_517B30",
    "sub_556950",
    "sub_5616AC",
    "sub_479F10",
    "sub_4A4FB0",
];

pub const R620GG_EAS: [u32; 14] = [
    0x0049AAC0, 0x004B71F0, 0x0052DA30, 0x005360A0, 0x00568E5D, 0x00574090, 0x004108E0, 0x00411AC0,
    0x004E8E50, 0x00517B30, 0x00556950, 0x005616AC, 0x00479F10, 0x004A4FB0,
];

pub const R620GG_SIZES: [u16; 14] = [
    103, 103, 103, 103, 103, 103, 104, 104, 104, 104, 104, 104, 105, 105,
];

pub const R620GG_CODE_SHA256: [&str; 14] = [
    "182a29ba85f6f4707ac5f0dc8897167d8616ab8678cf5df8b4b6871ea28ed883",
    "d018210c310ad96a12e4f15b121a7eb562becac19dfde73c5d2577f5bd4dc25a",
    "9d26df60c1bcb6d0ccfcf9d98bd6a6b5db0cad59f9d41fae3b9b5a67366c414a",
    "7db05be3dc6370be603a59983dead096f1aa33468424cd4d30873e9c7fd1b0a5",
    "d367e695fea63c1493c0e1333841c29f7fd326576fbcdbeb6cb2eeb412fd5a77",
    "2ce90837b36fb8232b9e67de5f0b52df21f42cd44589e0fa41e0162b8cdfaec2",
    "99915cbbc55a18cea8d36eb0464370046d989355b19a96c19a94143507a76528",
    "cd58d7782a59f8105cf50e92dd84e5e65426f21c58638e2e9f746eac2375c2fb",
    "5c897d516ee76d3881c74c0e2dd318f2ab874670286810c0aa323911c5ffbf17",
    "bffb0bf60ade0b9d592f80f7f0291c1afca5f3ebb8ae2b6c3f759866e2bc2a45",
    "85a2723ec1373038bd30eb2a31a446c90480d47d0b85a8c369b671e326c110c5",
    "442bdada0c56e16193b1f63b9e3d379697e49cf3842dc4ea1dbf8ec1391123e5",
    "f72aa19a552f957c017c7c0fe01fd32c0a90d2022025276e1743642d0c6f6135",
    "39f5651c39a251943284ac47308a8474e70b7f828390202a9f363446aa6fb757",
];

pub const R620GG_CODE_FNV64: [u64; 14] = [
    0x26093E5A_364D7230,
    0xD6C2BE33_F1D847D0,
    0x49536754_BC11CCD7,
    0xA607C47B_523DE062,
    0xE7A8A0D1_9A1C5CF4,
    0xF2C8FAB1_30AC9AD7,
    0xD4756008_3893BF10,
    0xDD2F8024_35B867F8,
    0x9740BB07_82FB9CB8,
    0x03BB3C30_06C15847,
    0x67FA80EF_0324FAFC,
    0x4CD0B894_C67EF00F,
    0xA3F93CD4_EB7449A2,
    0xD4ECD859_5982F7DB,
];

pub const R620GG_CODE: [&[u8]; 14] = [
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xA1, 0xE8, 0xB3, 0x72, 0x00,
        0x83, 0x38, 0x0A, 0x7D, 0x0A, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
        0xB8, 0x04, 0x00, 0x00, 0x00, 0xE8, 0x58, 0xFE, 0xFF, 0xFF, 0xA1, 0xE8, 0xB3, 0x72, 0x00,
        0x8B, 0x00, 0x48, 0xE8, 0x5B, 0xFF, 0xFF, 0xFF, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00,
        0x75, 0x0A, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0x8B, 0x45, 0xF8,
        0x8B, 0x55, 0xFC, 0x3B, 0x82, 0x10, 0x03, 0x00, 0x00, 0x7D, 0x0A, 0xB8, 0x01, 0x00, 0x00,
        0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x8B, 0x0D, 0x80, 0x1B, 0x74, 0x00, 0x89,
        0x45, 0xF8, 0xE8, 0x5A, 0xAE, 0xFB, 0xFF, 0x89, 0x45, 0xFC, 0x8B, 0x0D, 0x80, 0x1B, 0x74,
        0x00, 0x41, 0x89, 0xCA, 0x89, 0xC8, 0xC1, 0xFA, 0x1F, 0x8B, 0x4D, 0xFC, 0xF7, 0xF9, 0x89,
        0xD0, 0x89, 0x15, 0x80, 0x1B, 0x74, 0x00, 0xE8, 0x07, 0xBE, 0xFB, 0xFF, 0x8B, 0x0D, 0x80,
        0x1B, 0x74, 0x00, 0x3B, 0x45, 0xF8, 0x75, 0x15, 0x89, 0xC8, 0xE8, 0x05, 0xD3, 0xFB, 0xFF,
        0x8B, 0x0D, 0x80, 0x1B, 0x74, 0x00, 0x85, 0xC0, 0x74, 0x04, 0x89, 0xC8, 0xEB, 0x08, 0x89,
        0x0D, 0x80, 0x1B, 0x74, 0x00, 0xEB, 0xB8, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x53, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x8B, 0x45,
        0xF0, 0x8D, 0x5D, 0xFC, 0x8D, 0x55, 0xF8, 0xE8, 0xB5, 0xEC, 0xFF, 0xFF, 0x85, 0xC0, 0x74,
        0x12, 0x68, 0xFC, 0xF3, 0x59, 0x00, 0xE8, 0x87, 0x36, 0xED, 0xFF, 0x83, 0xC4, 0x04, 0x89,
        0xEC, 0x5D, 0x5B, 0xC3, 0x8B, 0x45, 0xF4, 0x8B, 0x55, 0xF8, 0x89, 0x42, 0x38, 0x83, 0x7D,
        0xF4, 0x00, 0x74, 0x22, 0x8B, 0x45, 0xF8, 0x83, 0x78, 0x28, 0x01, 0x74, 0x05, 0x89, 0xEC,
        0x5D, 0x5B, 0xC3, 0x8B, 0x55, 0xF8, 0x8B, 0x52, 0x30, 0x8B, 0x45, 0xF8, 0x8B, 0x80, 0x68,
        0x01, 0x00, 0x00, 0xE8, 0xCE, 0x03, 0x03, 0x00, 0x89, 0xEC, 0x5D, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0xF6, 0x05, 0xC0, 0x87, 0x82, 0x00, 0x01, 0x74, 0x3A,
        0xBA, 0x02, 0x00, 0x00, 0x00, 0xB8, 0xBF, 0x02, 0x00, 0x00, 0xE8, 0xB2, 0x30, 0xF3, 0xFF,
        0x68, 0x1C, 0x2F, 0x5C, 0x00, 0x68, 0xFC, 0x2E, 0x5C, 0x00, 0x68, 0xDC, 0x2E, 0x5C, 0x00,
        0x68, 0xBC, 0x2E, 0x5C, 0x00, 0xFF, 0x15, 0xEC, 0x7F, 0x9E, 0x00, 0xB8, 0xBF, 0x02, 0x00,
        0x00, 0x31, 0xD2, 0xE8, 0x8C, 0x30, 0xF3, 0xFF, 0x5D, 0x5A, 0x59, 0x5B, 0xC3, 0xB9, 0x1C,
        0x2F, 0x5C, 0x00, 0xBB, 0xFC, 0x2E, 0x5C, 0x00, 0xBA, 0xDC, 0x2E, 0x5C, 0x00, 0xB8, 0xBC,
        0x2E, 0x5C, 0x00, 0xE8, 0x5E, 0xED, 0xF1, 0xFF, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x56, 0x8D, 0x70, 0xFF, 0x83, 0xEB, 0x04, 0x78, 0x3F, 0x8B, 0x06, 0x8B, 0x4E, 0x03,
        0x0F, 0xC8, 0x0F, 0xC9, 0x0D, 0x00, 0x00, 0x00, 0xFF, 0x81, 0xC9, 0x00, 0x00, 0x00, 0xFF,
        0x89, 0x02, 0x89, 0x4A, 0x04, 0x8B, 0x46, 0x06, 0x8B, 0x4E, 0x09, 0x0F, 0xC8, 0x0F, 0xC9,
        0x0D, 0x00, 0x00, 0x00, 0xFF, 0x81, 0xC9, 0x00, 0x00, 0x00, 0xFF, 0x89, 0x42, 0x08, 0x89,
        0x4A, 0x0C, 0x83, 0xEB, 0x04, 0x8D, 0x76, 0x0C, 0x8D, 0x52, 0x10, 0x79, 0xC1, 0x83, 0xC3,
        0x03, 0x78, 0x16, 0x8B, 0x06, 0x0F, 0xC8, 0x0D, 0x00, 0x00, 0x00, 0xFF, 0x89, 0x02, 0x83,
        0xEB, 0x01, 0x8D, 0x76, 0x03, 0x8D, 0x52, 0x04, 0x79, 0xEA, 0x5E, 0x59, 0xC3,
    ],
    &[
        0x53, 0x52, 0x56, 0x89, 0xC3, 0x83, 0x3D, 0x50, 0xE3, 0xA1, 0x00, 0x00, 0x75, 0x33, 0x83,
        0x3D, 0x8C, 0xDA, 0x9E, 0x00, 0x00, 0x74, 0x0A, 0xB8, 0x50, 0xD6, 0x9E, 0x00, 0xE8, 0x7F,
        0xCB, 0xFD, 0xFF, 0x85, 0xDB, 0x74, 0x13, 0x8A, 0x63, 0x1E, 0x84, 0xE4, 0x74, 0x05, 0x80,
        0xFC, 0xFF, 0x75, 0x17, 0x8B, 0x73, 0x34, 0x85, 0xF6, 0x75, 0x1F, 0xB8, 0x01, 0x00, 0x00,
        0x00, 0x5E, 0x5A, 0x5B, 0xC3, 0xE8, 0x6A, 0xFF, 0xFF, 0xFF, 0xEB, 0xC6, 0x31, 0xD2, 0x88,
        0xE2, 0x89, 0xD8, 0xE8, 0x1D, 0xFF, 0xFF, 0xFF, 0x5E, 0x5A, 0x5B, 0xC3, 0xB8, 0x50, 0xD6,
        0x9E, 0x00, 0x89, 0xF2, 0xE8, 0x8D, 0xC9, 0xFD, 0xFF, 0x5E, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0xC7, 0x45, 0xF8, 0x00, 0x00,
        0x80, 0x3F, 0x8B, 0x45, 0xF4, 0x8B, 0x90, 0xD8, 0x01, 0x00, 0x00, 0x8D, 0x04, 0x95, 0x00,
        0x00, 0x00, 0x00, 0x29, 0xD0, 0x8D, 0x14, 0x85, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF4,
        0x8B, 0x80, 0xE0, 0x00, 0x00, 0x00, 0xD9, 0x45, 0xF8, 0xD8, 0x8C, 0x82, 0xE0, 0xFC, 0x5B,
        0x00, 0xD9, 0x5D, 0xF8, 0x8B, 0x45, 0xF4, 0x83, 0xB8, 0xDC, 0x04, 0x00, 0x00, 0x00, 0x74,
        0x0E, 0xD9, 0xE8, 0xD8, 0x45, 0xF8, 0xD8, 0x0D, 0xE0, 0x17, 0x59, 0x00, 0xD9, 0x5D, 0xF8,
        0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0xD9, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x83, 0x3D, 0x04, 0xCF, 0x5C,
        0x00, 0x00, 0x74, 0x11, 0x83, 0x3D, 0x98, 0xCE, 0x5C, 0x00, 0x00, 0x74, 0x08, 0x31, 0xDB,
        0x89, 0x1D, 0x98, 0xCE, 0x5C, 0x00, 0x83, 0x3D, 0x08, 0xCF, 0x5C, 0x00, 0x00, 0x74, 0x10,
        0x83, 0x3D, 0x9C, 0xCE, 0x5C, 0x00, 0x00, 0x74, 0x07, 0x31, 0xC0, 0xA3, 0x9C, 0xCE, 0x5C,
        0x00, 0x83, 0x3D, 0x0C, 0xCF, 0x5C, 0x00, 0x00, 0x74, 0x11, 0x83, 0x3D, 0xA0, 0xCE, 0x5C,
        0x00, 0x00, 0x74, 0x08, 0x31, 0xDB, 0x89, 0x1D, 0xA0, 0xCE, 0x5C, 0x00, 0x8B, 0x45, 0xF8,
        0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xE8, 0x8E,
        0x52, 0x04, 0x00, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x74, 0x3A, 0x8B, 0x45, 0xFC,
        0x81, 0x38, 0x4D, 0x41, 0x44, 0x6D, 0x74, 0x16, 0x8B, 0x45, 0xFC, 0x81, 0x38, 0x4D, 0x41,
        0x44, 0x65, 0x74, 0x0B, 0x8B, 0x45, 0xFC, 0x81, 0x38, 0x4D, 0x41, 0x44, 0x6B, 0x75, 0x0E,
        0xFF, 0x05, 0x48, 0x15, 0x82, 0x00, 0x8B, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0x8B,
        0x55, 0xFC, 0x8B, 0x45, 0xF8, 0xE8, 0x5B, 0x53, 0x04, 0x00, 0x8B, 0x45, 0xF8, 0xE8, 0xD3,
        0x54, 0x04, 0x00, 0x85, 0xC0, 0x74, 0xA9, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x31, 0xD2,
        0x52, 0x89, 0x55, 0xFC, 0x52, 0x8B, 0x0D, 0xE4, 0x35, 0x85, 0x00, 0x51, 0xFF, 0x15, 0x98,
        0x5E, 0x82, 0x00, 0x83, 0xC4, 0x0C, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x75, 0x11,
        0xBB, 0x18, 0x00, 0x00, 0x00, 0xB8, 0x80, 0x36, 0x85, 0x00, 0x31, 0xD2, 0xE8, 0xA2, 0xF0,
        0x02, 0x00, 0x31, 0xF6, 0x89, 0x35, 0xE4, 0x35, 0x85, 0x00, 0x89, 0x35, 0x80, 0x36, 0x85,
        0x00, 0x8B, 0x45, 0xF8, 0x83, 0x78, 0x54, 0x00, 0x74, 0x0B, 0x8B, 0x45, 0xFC, 0x31, 0xD2,
        0x8B, 0x4D, 0xF8, 0xFF, 0x51, 0x54, 0x89, 0xEC, 0x5D, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x56, 0x57, 0x89, 0xC6, 0x89, 0xDF, 0x89, 0xD0, 0x89, 0xCA, 0x8B, 0x4C, 0x24, 0x0C, 0x8D,
        0x3C, 0xDD, 0x00, 0x00, 0x00, 0x00, 0x01, 0xF0, 0x31, 0xF6, 0x8A, 0x18, 0x00, 0xCB, 0x88,
        0x5A, 0x02, 0x8A, 0x58, 0x04, 0x00, 0xCB, 0x88, 0x5A, 0x06, 0x8A, 0x58, 0x08, 0x00, 0xCB,
        0x88, 0x5A, 0x0A, 0x8A, 0x58, 0x0C, 0x00, 0xCB, 0x88, 0x5A, 0x0E, 0x8A, 0x58, 0x10, 0x00,
        0xCB, 0x88, 0x5A, 0x12, 0x8A, 0x58, 0x14, 0x00, 0xCB, 0x88, 0x5A, 0x16, 0x8A, 0x58, 0x18,
        0x00, 0xCB, 0x88, 0x5A, 0x1A, 0x83, 0xC2, 0x20, 0x8A, 0x58, 0x1C, 0x46, 0x00, 0xCB, 0x01,
        0xF8, 0x88, 0x5A, 0xFE, 0x83, 0xFE, 0x08, 0x7C, 0xB6, 0x5F, 0x5E, 0xC2, 0x04, 0x00,
    ],
    &[
        0x53, 0x51, 0x66, 0xC7, 0x42, 0x1E, 0x00, 0x00, 0x8A, 0x18, 0x80, 0xFB, 0x2D, 0x75, 0x06,
        0x80, 0x4A, 0x1E, 0x08, 0xEB, 0x42, 0x80, 0xFB, 0x23, 0x75, 0x06, 0x80, 0x4A, 0x1E, 0x01,
        0xEB, 0x37, 0x80, 0xFB, 0x2B, 0x75, 0x13, 0x8A, 0x6A, 0x1E, 0x80, 0xCD, 0x04, 0x88, 0xEB,
        0x88, 0x6A, 0x1E, 0x80, 0xE3, 0xFD, 0x88, 0x5A, 0x1E, 0xEB, 0x1F, 0x80, 0xFB, 0x20, 0x75,
        0x12, 0x8A, 0x7A, 0x1E, 0xF6, 0xC7, 0x04, 0x75, 0x12, 0x88, 0xF9, 0x80, 0xC9, 0x02, 0x88,
        0x4A, 0x1E, 0xEB, 0x08, 0x80, 0xFB, 0x30, 0x75, 0x11, 0x88, 0x5A, 0x16, 0x40, 0x8A, 0x18,
        0x80, 0xFB, 0x2D, 0x75, 0xB6, 0x80, 0x4A, 0x1E, 0x08, 0xEB, 0xF2, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x31, 0xD2, 0x89, 0x55, 0xFC, 0xEB, 0x13,
        0x8B, 0x45, 0xFC, 0x31, 0xDB, 0x66, 0x89, 0x1C, 0x45, 0xEC, 0x37, 0x5B, 0x00, 0x8B, 0x45,
        0xFC, 0xFF, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x10, 0x7D, 0x3B, 0x8B, 0x45, 0xFC, 0x3B, 0x05,
        0x1C, 0x47, 0x7C, 0x00, 0x7D, 0xDC, 0x8B, 0x45, 0xFC, 0x05, 0xA1, 0x09, 0x00, 0x00, 0x8B,
        0x55, 0xFC, 0x66, 0x89, 0x04, 0x55, 0x50, 0xC4, 0x68, 0x00, 0x8B, 0x45, 0xFC, 0x66, 0xC7,
        0x04, 0x45, 0xEC, 0x37, 0x5B, 0x00, 0x01, 0x00, 0x8B, 0x45, 0xFC, 0xC7, 0x04, 0x85, 0x0C,
        0x38, 0x5B, 0x00, 0x6B, 0x7C, 0x1A, 0xFF, 0xEB, 0xB9, 0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x8B,
        0x45, 0xF8, 0xC6, 0x00, 0x00, 0x83, 0x7D, 0xF4, 0x00, 0x74, 0x49, 0x8B, 0x45, 0xF4, 0x8B,
        0x80, 0xE8, 0x01, 0x00, 0x00, 0xC1, 0xE0, 0x04, 0x89, 0xC2, 0xC1, 0xE0, 0x03, 0x29, 0xD0,
        0xBA, 0x64, 0x4D, 0x7C, 0x00, 0x01, 0xC2, 0x89, 0x55, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x40,
        0x14, 0x31, 0xD2, 0xE8, 0x8C, 0xE5, 0xFC, 0xFF, 0x8B, 0x7D, 0xF8, 0x89, 0xC6, 0x57, 0x8A,
        0x06, 0x88, 0x07, 0x3C, 0x00, 0x74, 0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02, 0x88, 0x47,
        0x01, 0x83, 0xC7, 0x02, 0x3C, 0x00, 0x75, 0xE8, 0x5F, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0xC3,
    ],
];

pub const R620GG_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[(0x23, 0x0049A940), (0x30, 0x0049AA50)],
    &[(0x11, 0x00472060), (0x34, 0x00473030), (0x46, 0x00474540)],
    &[(0x16, 0x0052C700), (0x24, 0x004010E0), (0x5D, 0x0055DE60)],
    &[(0x19, 0x00469170), (0x3F, 0x00469170), (0x5D, 0x00454E60)],
    &[],
    &[
        (0x1C, 0x00550C30),
        (0x41, 0x00574040),
        (0x4E, 0x00574000),
        (0x5E, 0x00550A80),
    ],
    &[],
    &[],
    &[(0x0D, 0x0052E0F0), (0x50, 0x0052E200), (0x58, 0x0052E380)],
    &[(0x39, 0x00546C10)],
    &[],
    &[],
    &[],
    &[(0x3F, 0x00473580)],
];

// ---- per-function dump constants -----------------------------------------

// sub_49AAC0: count gate 10, sort helper 4, sorted-word lookup, object limit +0x310
pub const R620GG_49AAC0_COUNT: u32 = 10;
pub const R620GG_49AAC0_SORT_COUNT: u32 = 4;
pub const R620GG_49AAC0_SLOT_WORD: u16 = 0;
pub const R620GG_49AAC0_FIRST_LIMIT: u32 = 12_832;
pub const R620GG_49AAC0_LAST_LIMIT_NORMAL: u32 = 12_634;
pub const R620GG_49AAC0_LAST_LIMIT_DIALOG: u32 = 12_918;
pub const R620GG_49AAC0_OBJ_SIZE: u32 = 804;
pub const R620GG_49AAC0_LIMIT_OFF: u32 = 0x310;

// sub_4B71F0: 23 objects at 0x68A094; fields +0x378 flags / +0x380 handle / +0x31C limit
pub const R620GG_4B71F0_SLOTS: u32 = 23;
pub const R620GG_4B71F0_START: u32 = 0;
pub const R620GG_4B71F0_ARG: u32 = 1;
pub const R620GG_4B71F0_HANDLE_OFF: u32 = 0x380;
pub const R620GG_4B71F0_FLAGS_OFF: u32 = 0x378;
pub const R620GG_4B71F0_LIMIT_OFF: u32 = 0x31C;
pub const R620GG_4B71F0_REG: u32 = 0;
pub const R620GG_4B71F0_CURRENT: u32 = 10;
pub const R620GG_4B71F0_SPECIAL: u32 = 22;
pub const R620GG_4B71F0_EXTRA: u32 = 0;
pub const R620GG_4B71F0_FIRST_MATCH: u32 = 6;
pub const R620GG_4B71F0_HANDLES: [u32; 23] = [
    1, 3, 2, 1, 2, 2, 1, 1, 2, 0, 1, 0, 0, 3, 2, 1, 1, 2, 2, 1, 0, 1, 255,
];
pub const R620GG_4B71F0_FLAGS: [u32; 23] = [
    0x3802, 0x3902, 0xC103, 0xC003, 0x3902, 0x3902, 0x38A2, 0x3AA2, 0x3902, 0x4001, 0x3802, 0x7802,
    0x7822, 0x3922, 0x3902, 0x2802, 0x4012, 0x4013, 0x4012, 0x4013, 0x4011, 0x4012, 0x4020,
];
pub const R620GG_4B71F0_LIMITS: [u32; 23] = [
    6, 3, 41, 42, 5, 19, 31, 1, 35, 39, 16, 2, 18, 4, 13, 14, 22, 20, 32, 36, 49, 12, 33,
];

// sub_52DA30: 'STRM' object, +0x38 greedy field, +0x28 state gate, error string 0x59F3FC
pub const R620GG_52DA30_MAGIC: u32 = 0x4D52_5453;
pub const R620GG_52DA30_GREEDY_OFF: u32 = 0x38;
pub const R620GG_52DA30_STATE_OFF: u32 = 0x28;
pub const R620GG_52DA30_ARG_OFF: u32 = 0x30;
pub const R620GG_52DA30_ARG2_OFF: u32 = 0x168;
pub const R620GG_52DA30_OBJ_STATE: [u32; 7] = [2; 7];
pub const R620GG_52DA30_OBJ_GREEDY: [u32; 7] = [0; 7];
pub const R620GG_52DA30_ERR_VA: u32 = 0x0059_F3FC;
pub const R620GG_52DA30_ERR: &[u8] = b"STREAM_setgreedystate - invalid stream handle\n";

// sub_5360A0: dword_8287C0=8 (even), 4 rect floats, 0x9E7FEC target, resize id 0x2BF
pub const R620GG_5360A0_FLAG_VA: u32 = 0x0082_87C0;
pub const R620GG_5360A0_FLAG: [u32; 7] = [8; 7];
pub const R620GG_5360A0_A_BITS: [u32; 7] = [0x4564_0000; 7];
pub const R620GG_5360A0_B_BITS: [u32; 7] = [0x4570_0000; 7];
pub const R620GG_5360A0_DIALOG_A_BITS: u32 = 0x43B1_8000;
pub const R620GG_5360A0_DIALOG_B_BITS: u32 = 0x43C1_8000;
pub const R620GG_5360A0_ID: u32 = 0x2BF;
pub const R620GG_5360A0_DISPATCH_TARGET: u32 = 0xFF24_048B;

// sub_568E5D: 24-bit source bytes from dump string 0x59F3FC -> 0xFFRRGGBB
pub const R620GG_568E5D_SRC: &[u8; 15] = b"STREAM_setgreed";
pub const R620GG_568E5D_OUT4: [u32; 4] = [0xFF53_5452, 0xFF45_414D, 0xFF5F_7365, 0xFF74_6772];
pub const R620GG_568E5D_OUT5_LAST: u32 = 0xFF65_6564;

// sub_574090: all three early-call globals are 0 in the captured states
pub const R620GG_574090_A1E350: [u32; 7] = [0; 7];
pub const R620GG_574090_9EDA8C: [u32; 7] = [0; 7];
pub const R620GG_574090_9ED650: [u32; 7] = [0; 7];
pub const R620GG_574090_BYTE30_OFF: u32 = 0x1E;
pub const R620GG_574090_DWORD52_OFF: u32 = 0x34;

// sub_4108E0: 12x3 float table at 0x5BFCE0, scale 0.5 at 0x5917E0
pub const R620GG_4108E0_TABLE_VA: u32 = 0x005B_FCE0;
pub const R620GG_4108E0_TABLE_BITS: [u32; 36] = [
    0x3F80_0000,
    0x3F5E_B852,
    0x3F40_0000,
    0x3F80_0000,
    0x3F5E_B852,
    0x3F40_0000,
    0x3F80_0000,
    0x3F5E_B852,
    0x3F40_0000,
    0x3F66_6666,
    0x3F48_72B0,
    0x3F2C_CCCD,
    0x3F80_0000,
    0x3F5E_B852,
    0x3F40_0000,
    0x3F80_0000,
    0x3F5E_B852,
    0x3F40_0000,
    0x3F4C_CCCD,
    0x3F32_2D0E,
    0x3F19_999A,
    0x3F80_0000,
    0x3F5E_B852,
    0x3F40_0000,
    0x3F19_999A,
    0x3F05_A1CB,
    0x3EE6_6666,
    0x3F66_6666,
    0x3F48_72B0,
    0x3F2C_CCCD,
    0x3F80_0000,
    0x3F5E_B852,
    0x3F40_0000,
    0x3F80_0000,
    0x3F5E_B852,
    0x3F40_0000,
];
pub const R620GG_4108E0_HALF_VA: u32 = 0x0059_17E0;
pub const R620GG_4108E0_HALF_BITS: u32 = 0x3F00_0000;
pub const R620GG_4108E0_IDX118_OFF: u32 = 0x1D8;
pub const R620GG_4108E0_IDX56_OFF: u32 = 0xE0;
pub const R620GG_4108E0_FLAG311_OFF: u32 = 0x4DC;

// sub_411AC0: three gate/value pairs; gates all zero, values 0 or 0xFFFFFFE2 (-30)
pub const R620GG_411AC0_GATES_VA: [u32; 3] = [0x005C_CF04, 0x005C_CF08, 0x005C_CF0C];
pub const R620GG_411AC0_VALS_VA: [u32; 3] = [0x005C_CE98, 0x005C_CE9C, 0x005C_CEA0];
pub const R620GG_411AC0_GATE_DUMP: [u32; 3] = [0; 3];
pub const R620GG_411AC0_VALS_DUMP: [[u32; 3]; 7] = [
    [0, 0, 0xFFFF_FFE2],
    [0xFFFF_FFE2, 0, 0],
    [0, 0, 0xFFFF_FFE2],
    [0xFFFF_FFE2, 0, 0],
    [0xFFFF_FFE2, 0, 0],
    [0, 0, 0],
    [0xFFFF_FFE2, 0, 0],
];

// sub_4E8E50: MADm/MADe/MADk tags, counter 0x821548
pub const R620GG_4E8E50_MAGIC: [u32; 3] = [0x6D44_414D, 0x6544_414D, 0x6B44_414D];
pub const R620GG_4E8E50_MAGIC_ASCII: [&[u8; 4]; 3] = [b"MADm", b"MADe", b"MADk"];
pub const R620GG_4E8E50_COUNTER_VA: u32 = 0x0082_1548;
pub const R620GG_4E8E50_COUNTER: [u32; 7] = [0; 7];
pub const R620GG_4E8E50_TAG_COUNTS: [[u8; 7]; 3] = [
    [2, 5, 2, 5, 5, 4, 2],
    [12, 9, 12, 9, 9, 9, 11],
    [8, 8, 8, 8, 8, 8, 8],
];

// sub_517B30: indirect callee [0x825E98] is null in the dumps; 0x853680 24 bytes zero
pub const R620GG_517B30_CALL_VA: u32 = 0x0082_5E98;
pub const R620GG_517B30_CALL_PTR: [u32; 7] = [0; 7];
pub const R620GG_517B30_ID_VA: u32 = 0x0085_35E4;
pub const R620GG_517B30_ID: [u32; 7] = [0; 7];
pub const R620GG_517B30_OBJ_VA: u32 = 0x0085_3680;
pub const R620GG_517B30_OBJ_BYTES: [u8; 24] = [0; 24];
pub const R620GG_517B30_OBJ_LEN: u32 = 0x18;
pub const R620GG_517B30_CALLBACK_OFF: u32 = 0x54;

// sub_556950: 8x8 lanes; first eight dwords of dump buffer 0x9EABE8
pub const R620GG_556950_DUMP_DWORDS: [u32; 8] = [
    0x000D_350A,
    0x000D_3EFE,
    0x000D_F97A,
    0x000F_68AC,
    0x000F_36A6,
    0x000F_ECB0,
    0x000F_0B5C,
    0x000F_5C28,
];
pub const R620GG_556950_ROWS: u32 = 8;
pub const R620GG_556950_STRIDE_MUL: u32 = 8;
pub const R620GG_556950_DST_ROW: u32 = 32;
pub const R620GG_556950_DST_LANE: u32 = 4;
pub const R620GG_556950_DST_OFF: u32 = 2;

// sub_5616AC: flag byte +0x1E, zero marker byte +0x16; bits 1,2,4,8
pub const R620GG_5616AC_FLAG_OFF: u32 = 0x1E;
pub const R620GG_5616AC_ZERO_OFF: u32 = 0x16;
pub const R620GG_5616AC_BITS: [u8; 4] = [1, 2, 4, 8];

// sub_479F10: 16 slots; count 0x7C471C=1; label base 0x9A1; colour 0xFF1A7C6B
pub const R620GG_479F10_COUNT: u32 = 1;
pub const R620GG_479F10_SLOTS: usize = 16;
pub const R620GG_479F10_LABEL_BASE: u16 = 0x09A1;
pub const R620GG_479F10_COLOR: i32 = -15_041_429;
pub const R620GG_479F10_DUMP_ENABLED: [u16; 16] = [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
pub const R620GG_479F10_DUMP_LABEL: [u16; 16] = [0; 16];
pub const R620GG_479F10_DUMP_COLOR: [i32; 16] =
    [-15_041_429, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

// sub_4A4FB0: 8 rows of 112 bytes at 0x7C4D64; row field +0x14; entry index +0x1E8
pub const R620GG_4A4FB0_TABLE_VA: u32 = 0x007C_4D64;
pub const R620GG_4A4FB0_STRIDE: u32 = 112;
pub const R620GG_4A4FB0_FIELD5_OFF: u32 = 0x14;
pub const R620GG_4A4FB0_INDEX_OFF: u32 = 0x1E8;
pub const R620GG_4A4FB0_NAMES: [&[u8]; 8] = [
    b"River", b"Ace", b"Bogey", b"Scream", b"Bully", b"Gotcha", b"Sleepy", b"Wild 1",
];
pub const R620GG_4A4FB0_ROW0_NAME: &[u8] = b"River";
pub const R620GG_4A4FB0_ROW0_FIELD5: u32 = 10;

#[cfg(test)]
mod tests {
    use super::*;

    fn r620gg_fnv64(data: &[u8]) -> u64 {
        let mut h: u64 = 0xCBF2_9CE4_8422_2325;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    fn r620gg_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
        let end = off.checked_add(5)?;
        if code.get(off..end)?.first() != Some(&0xE8) {
            return None;
        }
        let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
        Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
    }

    fn r620gg_near(a: f32, b: f32) -> bool {
        (a - b).abs() <= 1.0e-6
    }

    #[test]
    fn r620gg_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(R620GG_DUMPS.len(), 7);
        assert_eq!(R620GG_NAMES.len(), 14);
        assert_eq!(R620GG_EAS.len(), 14);
        assert_eq!(R620GG_SIZES.len(), 14);
        assert_eq!(R620GG_CODE_SHA256.len(), 14);
        assert_eq!(R620GG_CODE_FNV64.len(), 14);
        assert_eq!(R620GG_CODE.len(), 14);
        assert_eq!(R620GG_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R620GG_CODE[i].len(),
                R620GG_SIZES[i] as usize,
                "{}",
                R620GG_NAMES[i]
            );
            assert_eq!(
                r620gg_fnv64(R620GG_CODE[i]),
                R620GG_CODE_FNV64[i],
                "{}",
                R620GG_NAMES[i]
            );
            assert_eq!(R620GG_CODE_SHA256[i].len(), 64);
            for &(off, target) in R620GG_DIRECT_CALLS[i] {
                assert_eq!(
                    r620gg_call_target(R620GG_CODE[i], R620GG_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R620GG_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 20);
        assert_eq!(R620GG_EAS[0], 0x0049_AAC0);
        assert_eq!(R620GG_EAS[6], 0x0041_08E0);
        assert_eq!(R620GG_EAS[13], 0x004A_4FB0);
        assert_eq!(R620GG_SIZES[0], 103);
        assert_eq!(R620GG_SIZES[6], 104);
        assert_eq!(R620GG_SIZES[12], 105);
        assert_eq!(R620GG_SIZES.iter().map(|&s| s as u32).sum::<u32>(), 1452);
        assert_eq!(R620GG_SIZES.iter().filter(|&&s| s == 103).count(), 6);
        assert_eq!(R620GG_SIZES.iter().filter(|&&s| s == 104).count(), 6);
        assert_eq!(R620GG_SIZES.iter().filter(|&&s| s == 105).count(), 2);
    }

    #[test]
    fn r620gg_49aac0_selects_sorted_slot_and_compares_limit() {
        assert_eq!(R620GG_49AAC0_COUNT, 10);
        assert_eq!(R620GG_49AAC0_SORT_COUNT, 4);
        assert_eq!(R620GG_49AAC0_SLOT_WORD, 0);
        assert_eq!(R620GG_49AAC0_FIRST_LIMIT, 12_832);
        assert_eq!(R620GG_49AAC0_LAST_LIMIT_NORMAL, 12_634);
        assert_eq!(R620GG_49AAC0_LAST_LIMIT_DIALOG, 12_918);
        assert_eq!(R620GG_49AAC0_OBJ_SIZE, 804);
        assert_eq!(R620GG_49AAC0_LIMIT_OFF, 0x310);
        let evaluate = |count: i32, slot_word: u16, limit: u32, a1: i32| -> bool {
            if count < R620GG_49AAC0_COUNT as i32 {
                return true;
            }
            if slot_word as i32 > count {
                return true;
            }
            a1 < limit as i32
        };
        assert!(evaluate(10, 0, R620GG_49AAC0_FIRST_LIMIT, 12_831));
        assert!(!evaluate(10, 0, R620GG_49AAC0_FIRST_LIMIT, 12_832));
        assert!(evaluate(10, 0, R620GG_49AAC0_FIRST_LIMIT, 0));
        assert!(!evaluate(10, 0, R620GG_49AAC0_FIRST_LIMIT, 20_000));
        assert!(evaluate(9, 0, R620GG_49AAC0_FIRST_LIMIT, 20_000));
        assert!(evaluate(10, 11, R620GG_49AAC0_FIRST_LIMIT, 20_000));
        assert!(evaluate(10, 10, R620GG_49AAC0_FIRST_LIMIT, 12_831));
        assert_eq!(
            R620GG_DIRECT_CALLS[0],
            &[(0x23, 0x0049_A940), (0x30, 0x0049_AA50)]
        );
        assert_eq!(
            &R620GG_CODE[0][0x0A..0x12],
            &[0xA1, 0xE8, 0xB3, 0x72, 0x00, 0x83, 0x38, 0x0A]
        );
        assert_eq!(&R620GG_CODE[0][0x1E..0x23], &[0xB8, 0x04, 0x00, 0x00, 0x00]);
        assert_eq!(
            &R620GG_CODE[0][0x4E..0x54],
            &[0x3B, 0x82, 0x10, 0x03, 0x00, 0x00]
        );
    }

    #[test]
    fn r620gg_4b71f0_scans_23_slots_and_skips_ineligible_handles() {
        assert_eq!(R620GG_4B71F0_SLOTS, 23);
        assert_eq!(R620GG_4B71F0_START, 0);
        assert_eq!(R620GG_4B71F0_ARG, 1);
        assert_eq!(R620GG_4B71F0_HANDLE_OFF, 896);
        assert_eq!(R620GG_4B71F0_FLAGS_OFF, 888);
        assert_eq!(R620GG_4B71F0_LIMIT_OFF, 796);
        assert_eq!(R620GG_4B71F0_REG, 0);
        assert_eq!(R620GG_4B71F0_CURRENT, 10);
        assert_eq!(R620GG_4B71F0_SPECIAL, 22);
        assert_eq!(R620GG_4B71F0_HANDLES.len(), 23);
        assert_eq!(R620GG_4B71F0_FLAGS.len(), 23);
        assert_eq!(R620GG_4B71F0_LIMITS.len(), 23);
        assert_eq!(R620GG_4B71F0_HANDLES[1], 3);
        assert_eq!(R620GG_4B71F0_HANDLES[6], 1);
        assert_eq!(R620GG_4B71F0_FLAGS[6], 0x38A2);
        assert_eq!(R620GG_4B71F0_LIMITS[6], 31);
        let eligible = |i: usize| -> bool {
            let f = R620GG_4B71F0_FLAGS[i];
            let lim = R620GG_4B71F0_LIMITS[i];
            if f & 0x10 != 0 {
                return false;
            }
            if f & 0x08 != 0 || i as u32 == R620GG_4B71F0_SPECIAL {
                return false;
            }
            let v3 = f & 4 != 0;
            let v4 = lim < 50;
            let v5 = f & 1 != 0;
            let v6 = f & 0x40 != 0;
            if !v3 && v4 && !v5 && !v6 {
                return true;
            }
            match R620GG_4B71F0_REG {
                0 => (v6 && v4 && !v5 && !v3) || i as u32 == R620GG_4B71F0_CURRENT,
                1 => {
                    (v6 && v4 && !v5 && !v3)
                        || i as u32 == R620GG_4B71F0_CURRENT
                        || i as u32 == R620GG_4B71F0_EXTRA
                }
                _ => false,
            }
        };
        let scan = |arg: u32| -> u32 {
            let mut idx = R620GG_4B71F0_START;
            for _ in 0..R620GG_4B71F0_SLOTS {
                idx = (idx + 1) % R620GG_4B71F0_SLOTS;
                if R620GG_4B71F0_HANDLES[idx as usize] == arg && eligible(idx as usize) {
                    return idx;
                }
            }
            u32::MAX
        };
        assert_eq!(scan(1), R620GG_4B71F0_FIRST_MATCH);
        assert_eq!(scan(1), 6);
        assert_eq!(scan(3), 1);
        assert_eq!(scan(0), 11);
        assert!(!eligible(3));
        assert!(eligible(6));
        assert!(!eligible(22));
        assert_eq!(
            R620GG_DIRECT_CALLS[1],
            &[
                (0x11, 0x0047_2060),
                (0x34, 0x0047_3030),
                (0x46, 0x0047_4540),
            ]
        );
        assert_eq!(
            &R620GG_CODE[1][0x08..0x0E],
            &[0x8B, 0x0D, 0x80, 0x1B, 0x74, 0x00]
        );
        assert_eq!(&R620GG_CODE[1][0x24..0x27], &[0xC1, 0xFA, 0x1F]);
        assert_eq!(&R620GG_CODE[1][0x2A..0x2C], &[0xF7, 0xF9]);
        assert_eq!(
            &R620GG_CODE[1][0x2E..0x34],
            &[0x89, 0x15, 0x80, 0x1B, 0x74, 0x00]
        );
        assert_eq!(&R620GG_CODE[1][0x34..0x39], &[0xE8, 0x07, 0xBE, 0xFB, 0xFF]);
        assert_eq!(&R620GG_CODE[1][0x46..0x4B], &[0xE8, 0x05, 0xD3, 0xFB, 0xFF]);
    }

    #[test]
    fn r620gg_52da30_writes_greedy_state_and_checks_stream_state() {
        assert_eq!(R620GG_52DA30_MAGIC, 0x4D52_5453);
        assert_eq!(R620GG_52DA30_MAGIC.to_le_bytes(), *b"STRM");
        assert_eq!(R620GG_52DA30_GREEDY_OFF, 56);
        assert_eq!(R620GG_52DA30_STATE_OFF, 40);
        assert_eq!(R620GG_52DA30_ARG_OFF, 48);
        assert_eq!(R620GG_52DA30_ARG2_OFF, 360);
        assert_eq!(R620GG_52DA30_OBJ_STATE, [2; 7]);
        assert_eq!(R620GG_52DA30_OBJ_GREEDY, [0; 7]);
        assert_eq!(R620GG_52DA30_ERR.len(), 46);
        assert_eq!(
            R620GG_52DA30_ERR,
            b"STREAM_setgreedystate - invalid stream handle\n"
        );
        assert_eq!(R620GG_52DA30_ERR_VA, 0x0059_F3FC);
        // model: valid STRM object; write +0x38; fire only when a2 != 0 && +0x28 == 1
        let apply = |a2: u32, state: u32| -> (u32, bool) { (a2, a2 != 0 && state == 1) };
        let (greedy, fired) = apply(1, 2);
        assert_eq!(greedy, 1);
        assert!(!fired);
        let (greedy, fired) = apply(0, 1);
        assert_eq!(greedy, 0);
        assert!(!fired);
        let (greedy, fired) = apply(5, 1);
        assert_eq!(greedy, 5);
        assert!(fired);
        assert_eq!(
            R620GG_DIRECT_CALLS[2],
            &[
                (0x16, 0x0052_C700),
                (0x24, 0x0040_10E0),
                (0x5D, 0x0055_DE60),
            ]
        );
        assert_eq!(&R620GG_CODE[2][0x16..0x1B], &[0xE8, 0xB5, 0xEC, 0xFF, 0xFF]);
        assert_eq!(&R620GG_CODE[2][0x1F..0x24], &[0x68, 0xFC, 0xF3, 0x59, 0x00]);
        assert_eq!(&R620GG_CODE[2][0x37..0x3A], &[0x89, 0x42, 0x38]);
        assert_eq!(&R620GG_CODE[2][0x43..0x47], &[0x83, 0x78, 0x28, 0x01]);
        assert_eq!(
            &R620GG_CODE[2][0x57..0x5D],
            &[0x8B, 0x80, 0x68, 0x01, 0x00, 0x00]
        );
        assert_eq!(&R620GG_CODE[2][0x5D..0x62], &[0xE8, 0xCE, 0x03, 0x03, 0x00]);
    }

    #[test]
    fn r620gg_5360a0_even_flag_calls_resize_with_abcd_and_odd_flag_swaps_cd() {
        assert_eq!(R620GG_5360A0_FLAG, [8; 7]);
        assert_eq!(R620GG_5360A0_FLAG[0] & 1, 0);
        assert_eq!(R620GG_5360A0_A_BITS, [0x4564_0000; 7]);
        assert_eq!(R620GG_5360A0_B_BITS, [0x4570_0000; 7]);
        assert_eq!(R620GG_5360A0_DIALOG_A_BITS, 0x43B1_8000);
        assert_eq!(R620GG_5360A0_DIALOG_B_BITS, 0x43C1_8000);
        assert_eq!(R620GG_5360A0_ID, 703);
        assert_eq!(R620GG_5360A0_DISPATCH_TARGET, 0xFF24_048B);
        let a = 0x4564_0000u32;
        let b = 0x4570_0000u32;
        let c = 0x43B1_8000u32;
        let d = 0x43C1_8000u32;
        let even_order = [a, b, c, d];
        let odd_order = [a, b, d, c];
        assert_eq!(
            even_order,
            [0x4564_0000, 0x4570_0000, 0x43B1_8000, 0x43C1_8000]
        );
        assert_ne!(even_order, odd_order);
        assert_eq!(odd_order[2], d);
        assert_eq!(odd_order[3], c);
        assert_eq!(
            R620GG_DIRECT_CALLS[3],
            &[
                (0x19, 0x0046_9170),
                (0x3F, 0x0046_9170),
                (0x5D, 0x0045_4E60),
            ]
        );
        assert_eq!(
            &R620GG_CODE[3][0x06..0x0D],
            &[0xF6, 0x05, 0xC0, 0x87, 0x82, 0x00, 0x01]
        );
        assert_eq!(&R620GG_CODE[3][0x14..0x19], &[0xB8, 0xBF, 0x02, 0x00, 0x00]);
        assert_eq!(&R620GG_CODE[3][0x19..0x1E], &[0xE8, 0xB2, 0x30, 0xF3, 0xFF]);
        assert_eq!(&R620GG_CODE[3][0x1E..0x23], &[0x68, 0x1C, 0x2F, 0x5C, 0x00]);
        assert_eq!(&R620GG_CODE[3][0x23..0x28], &[0x68, 0xFC, 0x2E, 0x5C, 0x00]);
        assert_eq!(&R620GG_CODE[3][0x28..0x2D], &[0x68, 0xDC, 0x2E, 0x5C, 0x00]);
        assert_eq!(&R620GG_CODE[3][0x2D..0x32], &[0x68, 0xBC, 0x2E, 0x5C, 0x00]);
        assert_eq!(
            &R620GG_CODE[3][0x32..0x38],
            &[0xFF, 0x15, 0xEC, 0x7F, 0x9E, 0x00]
        );
        assert_eq!(&R620GG_CODE[3][0x49..0x4E], &[0xB9, 0x1C, 0x2F, 0x5C, 0x00]);
        assert_eq!(&R620GG_CODE[3][0x4E..0x53], &[0xBB, 0xFC, 0x2E, 0x5C, 0x00]);
        assert_eq!(&R620GG_CODE[3][0x53..0x58], &[0xBA, 0xDC, 0x2E, 0x5C, 0x00]);
        assert_eq!(&R620GG_CODE[3][0x58..0x5D], &[0xB8, 0xBC, 0x2E, 0x5C, 0x00]);
        assert_eq!(&R620GG_CODE[3][0x5D..0x62], &[0xE8, 0x5E, 0xED, 0xF1, 0xFF]);
    }

    #[test]
    fn r620gg_568e5d_converts_24bit_rgb_to_0xff_argb_dwords() {
        assert_eq!(R620GG_568E5D_SRC, b"STREAM_setgreed");
        let convert = |src: &[u8], n: usize| -> Vec<u32> {
            (0..n)
                .map(|i| {
                    0xFF00_0000u32
                        | ((src[3 * i] as u32) << 16)
                        | ((src[3 * i + 1] as u32) << 8)
                        | src[3 * i + 2] as u32
                })
                .collect()
        };
        assert_eq!(convert(&R620GG_568E5D_SRC[..12], 4), R620GG_568E5D_OUT4);
        assert_eq!(
            convert(&R620GG_568E5D_SRC[..15], 5)[4],
            R620GG_568E5D_OUT5_LAST
        );
        assert_eq!(convert(b"", 0), Vec::<u32>::new());
        for n in 0..=5usize {
            let v = convert(&R620GG_568E5D_SRC[..15], n);
            assert_eq!(v.len(), n);
            assert!(v.iter().all(|&x| x & 0xFF00_0000 == 0xFF00_0000));
        }
        assert_eq!(convert(&R620GG_568E5D_SRC[..3], 1), vec![0xFF53_5452]);
        assert_eq!(&R620GG_CODE[4][0x02..0x05], &[0x8D, 0x70, 0xFF]);
        assert_eq!(&R620GG_CODE[4][0x0A..0x0F], &[0x8B, 0x06, 0x8B, 0x4E, 0x03]);
        assert_eq!(&R620GG_CODE[4][0x13..0x18], &[0x0D, 0x00, 0x00, 0x00, 0xFF]);
        assert_eq!(
            &R620GG_CODE[4][0x23..0x29],
            &[0x8B, 0x46, 0x06, 0x8B, 0x4E, 0x09]
        );
        assert_eq!(
            &R620GG_CODE[4][0x41..0x47],
            &[0x8D, 0x76, 0x0C, 0x8D, 0x52, 0x10]
        );
        assert_eq!(
            &R620GG_CODE[4][0x5C..0x62],
            &[0x8D, 0x76, 0x03, 0x8D, 0x52, 0x04]
        );
        assert_eq!(R620GG_DIRECT_CALLS[4], &[]);
    }

    #[test]
    fn r620gg_574090_dispatches_by_byte30_and_dword52_after_zero_globals() {
        assert_eq!(R620GG_574090_A1E350, [0; 7]);
        assert_eq!(R620GG_574090_9EDA8C, [0; 7]);
        assert_eq!(R620GG_574090_9ED650, [0; 7]);
        assert_eq!(R620GG_574090_BYTE30_OFF, 30);
        assert_eq!(R620GG_574090_DWORD52_OFF, 52);
        #[derive(Debug, PartialEq)]
        enum Step {
            One,
            Call574000(u8),
            Call550A80(u32),
        }
        let step = |a1_present: bool, b30: u8, d52: u32| -> Step {
            if !a1_present {
                return Step::One;
            }
            if b30 != 0 && b30 != 0xFF {
                return Step::Call574000(b30);
            }
            if d52 == 0 {
                Step::One
            } else {
                Step::Call550A80(d52)
            }
        };
        assert_eq!(step(false, 5, 7), Step::One);
        assert_eq!(step(true, 0, 0), Step::One);
        assert_eq!(step(true, 0xFF, 0), Step::One);
        assert_eq!(step(true, 0, 7), Step::Call550A80(7));
        assert_eq!(step(true, 0xFF, 7), Step::Call550A80(7));
        assert_eq!(step(true, 5, 0), Step::Call574000(5));
        assert_eq!(step(true, 5, 7), Step::Call574000(5));
        assert_eq!(
            R620GG_DIRECT_CALLS[5],
            &[
                (0x1C, 0x0055_0C30),
                (0x41, 0x0057_4040),
                (0x4E, 0x0057_4000),
                (0x5E, 0x0055_0A80),
            ]
        );
        assert_eq!(
            &R620GG_CODE[5][0x05..0x0C],
            &[0x83, 0x3D, 0x50, 0xE3, 0xA1, 0x00, 0x00]
        );
        assert_eq!(
            &R620GG_CODE[5][0x0E..0x15],
            &[0x83, 0x3D, 0x8C, 0xDA, 0x9E, 0x00, 0x00]
        );
        assert_eq!(&R620GG_CODE[5][0x25..0x28], &[0x8A, 0x63, 0x1E]);
        assert_eq!(&R620GG_CODE[5][0x2C..0x2F], &[0x80, 0xFC, 0xFF]);
        assert_eq!(&R620GG_CODE[5][0x31..0x34], &[0x8B, 0x73, 0x34]);
        assert_eq!(&R620GG_CODE[5][0x38..0x3D], &[0xB8, 0x01, 0x00, 0x00, 0x00]);
        assert_eq!(&R620GG_CODE[5][0x57..0x5C], &[0xB8, 0x50, 0xD6, 0x9E, 0x00]);
        assert_eq!(&R620GG_CODE[5][0x5E..0x63], &[0xE8, 0x8D, 0xC9, 0xFD, 0xFF]);
    }

    #[test]
    fn r620gg_4108e0_multiplies_dump_ratio_and_halves_when_flagged() {
        assert_eq!(R620GG_4108E0_TABLE_BITS.len(), 36);
        assert_eq!(f32::from_bits(R620GG_4108E0_TABLE_BITS[0]), 1.0);
        assert_eq!(
            f32::from_bits(R620GG_4108E0_TABLE_BITS[1]).to_bits(),
            0x3F5E_B852
        );
        assert_eq!(f32::from_bits(R620GG_4108E0_TABLE_BITS[2]), 0.75);
        assert_eq!(f32::from_bits(R620GG_4108E0_HALF_BITS), 0.5);
        assert_eq!(R620GG_4108E0_IDX118_OFF, 0x1D8);
        assert_eq!(R620GG_4108E0_IDX56_OFF, 0xE0);
        assert_eq!(R620GG_4108E0_FLAG311_OFF, 0x4DC);
        let eval = |row: usize, col: usize, flagged: bool| -> f32 {
            let v2 = f32::from_bits(R620GG_4108E0_TABLE_BITS[3 * row + col]);
            if flagged {
                (v2 + 1.0) * f32::from_bits(R620GG_4108E0_HALF_BITS)
            } else {
                v2
            }
        };
        for (row, col, want) in [
            (0usize, 0usize, 1.0f32),
            (0, 1, 0.87),
            (0, 2, 0.75),
            (3, 0, 0.9),
            (3, 1, 0.783),
            (3, 2, 0.675),
            (6, 0, 0.8),
            (6, 1, 0.696),
            (6, 2, 0.6),
            (8, 0, 0.6),
            (8, 1, 0.522),
            (8, 2, 0.45),
            (11, 1, 0.87),
        ] {
            assert!(
                r620gg_near(eval(row, col, false), want),
                "row {row} col {col}"
            );
        }
        assert!(r620gg_near(eval(0, 1, true), 0.935));
        assert!(r620gg_near(eval(0, 0, true), 1.0));
        assert!(r620gg_near(eval(3, 0, true), 0.95));
        assert!(r620gg_near(eval(8, 2, true), 0.725));
        for &b in R620GG_4108E0_TABLE_BITS.iter() {
            let v = f32::from_bits(b);
            assert!(v.is_finite() && v > 0.0);
        }
        assert_eq!(R620GG_DIRECT_CALLS[6], &[]);
        assert_eq!(
            &R620GG_CODE[6][0x0A..0x11],
            &[0xC7, 0x45, 0xF8, 0x00, 0x00, 0x80, 0x3F]
        );
        assert_eq!(
            &R620GG_CODE[6][0x14..0x1A],
            &[0x8B, 0x90, 0xD8, 0x01, 0x00, 0x00]
        );
        assert_eq!(
            &R620GG_CODE[6][0x2D..0x33],
            &[0x8B, 0x80, 0xE0, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R620GG_CODE[6][0x36..0x3D],
            &[0xD8, 0x8C, 0x82, 0xE0, 0xFC, 0x5B, 0x00]
        );
        assert_eq!(
            &R620GG_CODE[6][0x43..0x4A],
            &[0x83, 0xB8, 0xDC, 0x04, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R620GG_CODE[6][0x51..0x57],
            &[0xD8, 0x0D, 0xE0, 0x17, 0x59, 0x00]
        );
    }

    #[test]
    fn r620gg_411ac0_clears_three_gate_value_pairs_and_returns_eax() {
        assert_eq!(R620GG_411AC0_GATE_DUMP, [0; 3]);
        assert_eq!(R620GG_411AC0_VALS_DUMP[0], [0, 0, 0xFFFF_FFE2]);
        assert_eq!(R620GG_411AC0_VALS_DUMP[1], [0xFFFF_FFE2, 0, 0]);
        assert_eq!(R620GG_411AC0_VALS_DUMP[5], [0, 0, 0]);
        assert_eq!(R620GG_411AC0_VALS_VA[2] - R620GG_411AC0_VALS_VA[0], 8);
        assert_eq!(R620GG_411AC0_GATES_VA[2] - R620GG_411AC0_GATES_VA[0], 8);
        let apply = |gates: &mut [u32; 3], vals: &mut [u32; 3], ret: u32| -> u32 {
            for i in 0..3 {
                if gates[i] != 0 && vals[i] != 0 {
                    vals[i] = 0;
                }
            }
            ret
        };
        let mut gates = R620GG_411AC0_GATE_DUMP;
        let mut vals = R620GG_411AC0_VALS_DUMP[0];
        assert_eq!(apply(&mut gates, &mut vals, 0x1234_5678), 0x1234_5678);
        assert_eq!(vals, R620GG_411AC0_VALS_DUMP[0]);
        let mut gates = [1u32, 0, 1];
        let mut vals = [5u32, 7, 9];
        assert_eq!(apply(&mut gates, &mut vals, 42), 42);
        assert_eq!(vals, [0, 7, 0]);
        assert_eq!(gates, [1, 0, 1]);
        assert_eq!(R620GG_DIRECT_CALLS[7], &[]);
        assert_eq!(
            &R620GG_CODE[7][0x0A..0x11],
            &[0x83, 0x3D, 0x04, 0xCF, 0x5C, 0x00, 0x00]
        );
        assert_eq!(
            &R620GG_CODE[7][0x13..0x1A],
            &[0x83, 0x3D, 0x98, 0xCE, 0x5C, 0x00, 0x00]
        );
        assert_eq!(
            &R620GG_CODE[7][0x1E..0x24],
            &[0x89, 0x1D, 0x98, 0xCE, 0x5C, 0x00]
        );
        assert_eq!(
            &R620GG_CODE[7][0x24..0x2B],
            &[0x83, 0x3D, 0x08, 0xCF, 0x5C, 0x00, 0x00]
        );
        assert_eq!(
            &R620GG_CODE[7][0x3D..0x44],
            &[0x83, 0x3D, 0x0C, 0xCF, 0x5C, 0x00, 0x00]
        );
        assert_eq!(
            &R620GG_CODE[7][0x51..0x57],
            &[0x89, 0x1D, 0xA0, 0xCE, 0x5C, 0x00]
        );
        assert_eq!(&R620GG_CODE[7][0x60..0x63], &[0xFF, 0x45, 0xFC]);
    }

    #[test]
    fn r620gg_4e8e50_scans_mad_tags_and_increments_dword_821548() {
        assert_eq!(R620GG_4E8E50_MAGIC[0].to_le_bytes(), *b"MADm");
        assert_eq!(R620GG_4E8E50_MAGIC[1].to_le_bytes(), *b"MADe");
        assert_eq!(R620GG_4E8E50_MAGIC[2].to_le_bytes(), *b"MADk");
        assert_eq!(R620GG_4E8E50_MAGIC_ASCII, [b"MADm", b"MADe", b"MADk"]);
        assert_eq!(R620GG_4E8E50_MAGIC[0], 1_833_189_709);
        assert_eq!(R620GG_4E8E50_MAGIC[1], 1_698_971_981);
        assert_eq!(R620GG_4E8E50_MAGIC[2], 1_799_635_277);
        assert_eq!(R620GG_4E8E50_COUNTER, [0; 7]);
        assert_eq!(R620GG_4E8E50_COUNTER_VA, 0x0082_1548);
        assert_eq!(R620GG_4E8E50_TAG_COUNTS[2], [8; 7]);
        let scan = |tags: &[u32], counter: &mut u32, end: bool| -> Option<usize> {
            for (i, &tag) in tags.iter().enumerate() {
                if R620GG_4E8E50_MAGIC.contains(&tag) {
                    *counter += 1;
                    return Some(i);
                }
            }
            let _ = end;
            None
        };
        let mut c = 0;
        assert_eq!(
            scan(&[0x1111_1111, 0x6D44_414D, 0x6B44_414D], &mut c, true),
            Some(1)
        );
        assert_eq!(c, 1);
        assert_eq!(scan(&[0x6544_414D], &mut c, false), Some(0));
        assert_eq!(c, 2);
        assert_eq!(scan(&[0x6B44_414D], &mut c, true), Some(0));
        assert_eq!(c, 3);
        assert_eq!(scan(&[0x1234_5678, 0x9ABC_DEF0], &mut c, true), None);
        assert_eq!(c, 3);
        assert_eq!(
            R620GG_DIRECT_CALLS[8],
            &[
                (0x0D, 0x0052_E0F0),
                (0x50, 0x0052_E200),
                (0x58, 0x0052_E380),
            ]
        );
        assert_eq!(
            &R620GG_CODE[8][0x1E..0x24],
            &[0x81, 0x38, 0x4D, 0x41, 0x44, 0x6D]
        );
        assert_eq!(
            &R620GG_CODE[8][0x29..0x2F],
            &[0x81, 0x38, 0x4D, 0x41, 0x44, 0x65]
        );
        assert_eq!(
            &R620GG_CODE[8][0x34..0x3A],
            &[0x81, 0x38, 0x4D, 0x41, 0x44, 0x6B]
        );
        assert_eq!(
            &R620GG_CODE[8][0x3C..0x42],
            &[0xFF, 0x05, 0x48, 0x15, 0x82, 0x00]
        );
    }

    #[test]
    fn r620gg_517b30_clears_stream_and_invokes_optional_callback() {
        assert_eq!(R620GG_517B30_CALL_PTR, [0; 7]);
        assert_eq!(R620GG_517B30_ID, [0; 7]);
        assert_eq!(R620GG_517B30_OBJ_BYTES, [0; 24]);
        assert_eq!(R620GG_517B30_OBJ_LEN, 24);
        assert_eq!(R620GG_517B30_CALLBACK_OFF, 84);
        let run = |first_result: u32, callback: Option<u32>, obj: &mut [u8; 24]| -> (u32, bool) {
            let mut memset = false;
            if first_result == 0 {
                *obj = [0u8; 24];
                memset = true;
            }
            let _id = 0u32;
            let _head = 0u32;
            match callback {
                Some(r) => (r, memset),
                None => (first_result, memset),
            }
        };
        let mut obj = [0xABu8; 24];
        let (r, memset) = run(0, None, &mut obj);
        assert_eq!(r, 0);
        assert!(memset);
        assert_eq!(obj, [0u8; 24]);
        let mut obj = [0xABu8; 24];
        let (r, memset) = run(7, Some(9), &mut obj);
        assert_eq!(r, 9);
        assert!(!memset);
        assert_eq!(obj, [0xABu8; 24]);
        let mut obj = [0u8; 24];
        let (r, memset) = run(7, None, &mut obj);
        assert_eq!(r, 7);
        assert!(!memset);
        assert_eq!(R620GG_DIRECT_CALLS[9], &[(0x39, 0x0054_6C10)]);
        assert_eq!(
            &R620GG_CODE[9][0x1B..0x21],
            &[0xFF, 0x15, 0x98, 0x5E, 0x82, 0x00]
        );
        assert_eq!(&R620GG_CODE[9][0x2D..0x32], &[0xBB, 0x18, 0x00, 0x00, 0x00]);
        assert_eq!(&R620GG_CODE[9][0x32..0x37], &[0xB8, 0x80, 0x36, 0x85, 0x00]);
        assert_eq!(&R620GG_CODE[9][0x39..0x3E], &[0xE8, 0xA2, 0xF0, 0x02, 0x00]);
        assert_eq!(&R620GG_CODE[9][0x4F..0x53], &[0x83, 0x78, 0x54, 0x00]);
        assert_eq!(&R620GG_CODE[9][0x5D..0x60], &[0xFF, 0x51, 0x54]);
    }

    #[test]
    fn r620gg_556950_adds_bias_to_eight_by_eight_byte_lanes() {
        assert_eq!(R620GG_556950_ROWS, 8);
        assert_eq!(R620GG_556950_STRIDE_MUL, 8);
        assert_eq!(R620GG_556950_DST_ROW, 32);
        assert_eq!(R620GG_556950_DST_LANE, 4);
        assert_eq!(R620GG_556950_DST_OFF, 2);
        let mut src = [0u8; 32];
        for (i, &dw) in R620GG_556950_DUMP_DWORDS.iter().enumerate() {
            src[4 * i..4 * i + 4].copy_from_slice(&dw.to_le_bytes());
        }
        let fill = |src: &[u8], a1: usize, a2: usize, a4: usize, a5: u8, dst: &mut [u8; 256]| {
            let stride = 8 * a4;
            for k in 0..8usize {
                for j in 0..8usize {
                    let s = a1 + a2 + k * stride + j * 4;
                    dst[k * 32 + j * 4 + 2] = src[s].wrapping_add(a5);
                }
            }
        };
        let mut dst = [0u8; 256];
        fill(&src, 0, 0, 0, 0x20, &mut dst);
        for k in 0..8usize {
            for j in 0..8usize {
                assert_eq!(dst[k * 32 + j * 4 + 2], src[j * 4].wrapping_add(0x20));
                assert_eq!(dst[k * 32 + j * 4], 0);
                assert_eq!(dst[k * 32 + j * 4 + 1], 0);
                assert_eq!(dst[k * 32 + j * 4 + 3], 0);
            }
        }
        assert_eq!(dst[2], 0x2A);
        assert_eq!(dst[6], 0x1E);
        assert_eq!(dst[30], 0x48);
        let mut src2 = [0u8; 256];
        for (i, b) in src2.iter_mut().enumerate() {
            *b = (i as u8).wrapping_mul(7).wrapping_add(3);
        }
        let mut dst2 = [0u8; 256];
        fill(&src2, 0, 0, 4, 0x80, &mut dst2);
        for k in 0..8usize {
            for j in 0..8usize {
                let s = k * 32 + j * 4;
                assert_eq!(dst2[k * 32 + j * 4 + 2], src2[s].wrapping_add(0x80));
            }
        }
        assert_eq!(R620GG_DIRECT_CALLS[10], &[]);
        assert_eq!(&R620GG_CODE[10][0x02..0x04], &[0x89, 0xC6]);
        assert_eq!(
            &R620GG_CODE[10][0x0E..0x15],
            &[0x8D, 0x3C, 0xDD, 0x00, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R620GG_CODE[10][0x19..0x20],
            &[0x8A, 0x18, 0x00, 0xCB, 0x88, 0x5A, 0x02]
        );
        assert_eq!(&R620GG_CODE[10][0x50..0x53], &[0x83, 0xC2, 0x20]);
        assert_eq!(&R620GG_CODE[10][0x5B..0x5E], &[0x88, 0x5A, 0xFE]);
        assert_eq!(&R620GG_CODE[10][0x5E..0x61], &[0x83, 0xFE, 0x08]);
        assert_eq!(&R620GG_CODE[10][0x65..0x68], &[0xC2, 0x04, 0x00]);
    }

    #[test]
    fn r620gg_5616ac_parses_flag_prefix_chars_into_byte30() {
        assert_eq!(R620GG_5616AC_FLAG_OFF, 30);
        assert_eq!(R620GG_5616AC_ZERO_OFF, 22);
        assert_eq!(R620GG_5616AC_BITS, [1, 2, 4, 8]);
        let parse = |s: &[u8]| -> (usize, u8, u8) {
            let mut flags = 0u8;
            let mut zero = 0u8;
            let mut i = 0usize;
            loop {
                let c = s[i];
                match c {
                    b'-' => flags |= 8,
                    b'#' => flags |= 1,
                    b'+' => {
                        flags |= 4;
                        flags &= 0xFD;
                    }
                    b' ' => {
                        if flags & 4 == 0 {
                            flags |= 2;
                        }
                    }
                    b'0' => zero = 0x30,
                    _ => return (i, flags, zero),
                }
                i += 1;
            }
        };
        assert_eq!(parse(b"-#+ 0x"), (5, 0x0D, 0x30));
        assert_eq!(parse(b"+ 0-z"), (4, 0x0C, 0x30));
        assert_eq!(parse(b"  A"), (2, 0x02, 0));
        assert_eq!(parse(b"#Z"), (1, 0x01, 0));
        assert_eq!(parse(b"x"), (0, 0x00, 0));
        assert_eq!(parse(b"00Z"), (2, 0x00, 0x30));
        assert_eq!(parse(b"--#Z"), (3, 0x09, 0));
        assert_eq!(parse(b"++Z"), (2, 0x04, 0));
        assert_eq!(R620GG_DIRECT_CALLS[11], &[]);
        assert_eq!(
            &R620GG_CODE[11][0x02..0x08],
            &[0x66, 0xC7, 0x42, 0x1E, 0x00, 0x00]
        );
        assert_eq!(&R620GG_CODE[11][0x0A..0x0D], &[0x80, 0xFB, 0x2D]);
        assert_eq!(&R620GG_CODE[11][0x0F..0x13], &[0x80, 0x4A, 0x1E, 0x08]);
        assert_eq!(&R620GG_CODE[11][0x1A..0x1E], &[0x80, 0x4A, 0x1E, 0x01]);
        assert_eq!(&R620GG_CODE[11][0x20..0x23], &[0x80, 0xFB, 0x2B]);
        assert_eq!(
            &R620GG_CODE[11][0x25..0x30],
            &[0x8A, 0x6A, 0x1E, 0x80, 0xCD, 0x04, 0x88, 0xEB, 0x88, 0x6A, 0x1E]
        );
        assert_eq!(&R620GG_CODE[11][0x30..0x33], &[0x80, 0xE3, 0xFD]);
        assert_eq!(&R620GG_CODE[11][0x33..0x36], &[0x88, 0x5A, 0x1E]);
        assert_eq!(&R620GG_CODE[11][0x38..0x3B], &[0x80, 0xFB, 0x20]);
        assert_eq!(&R620GG_CODE[11][0x40..0x43], &[0xF6, 0xC7, 0x04]);
        assert_eq!(&R620GG_CODE[11][0x47..0x4A], &[0x80, 0xC9, 0x02]);
        assert_eq!(&R620GG_CODE[11][0x4F..0x52], &[0x80, 0xFB, 0x30]);
        assert_eq!(&R620GG_CODE[11][0x54..0x57], &[0x88, 0x5A, 0x16]);
    }

    #[test]
    fn r620gg_479f10_initializes_sixteen_slots_and_returns_15() {
        assert_eq!(R620GG_479F10_COUNT, 1);
        assert_eq!(R620GG_479F10_SLOTS, 16);
        assert_eq!(R620GG_479F10_LABEL_BASE, 2465);
        assert_eq!(R620GG_479F10_COLOR, -15_041_429);
        assert_eq!(R620GG_479F10_COLOR as u32, 0xFF1A_7C6B);
        assert_eq!(R620GG_479F10_DUMP_ENABLED[0], 1);
        assert_eq!(&R620GG_479F10_DUMP_ENABLED[1..], &[0u16; 15]);
        assert_eq!(R620GG_479F10_DUMP_LABEL, [0; 16]);
        assert_eq!(R620GG_479F10_DUMP_COLOR[0], R620GG_479F10_COLOR);
        assert_eq!(&R620GG_479F10_DUMP_COLOR[1..], &[0i32; 15]);
        let init = |n: u32| -> ([u16; 16], [u16; 16], [i32; 16], i32) {
            let mut enabled = [0u16; 16];
            let mut label = [0u16; 16];
            let mut color = [0i32; 16];
            let mut result = 0i32;
            for i in 0..16usize {
                if i as u32 >= n {
                    enabled[i] = 0;
                } else {
                    label[i] = (i as u16).wrapping_add(R620GG_479F10_LABEL_BASE);
                    enabled[i] = 1;
                    color[i] = R620GG_479F10_COLOR;
                }
                result = i as i32;
            }
            (enabled, label, color, result)
        };
        let (enabled, label, color, result) = init(1);
        assert_eq!(enabled, R620GG_479F10_DUMP_ENABLED);
        assert_eq!(label[0], 2465);
        assert_eq!(&label[1..], &[0u16; 15]);
        assert_eq!(color, R620GG_479F10_DUMP_COLOR);
        assert_eq!(result, 15);
        let (enabled, label, color, _) = init(16);
        assert_eq!(enabled, [1u16; 16]);
        assert_eq!(label[0], 2465);
        assert_eq!(label[15], 2480);
        assert_eq!(color, [R620GG_479F10_COLOR; 16]);
        let (enabled, label, color, result) = init(0);
        assert_eq!(enabled, [0u16; 16]);
        assert_eq!(label, [0u16; 16]);
        assert_eq!(color, [0i32; 16]);
        assert_eq!(result, 15);
        assert_eq!(R620GG_DIRECT_CALLS[12], &[]);
        assert_eq!(
            &R620GG_CODE[12][0x14..0x1C],
            &[0x66, 0x89, 0x1C, 0x45, 0xEC, 0x37, 0x5B, 0x00]
        );
        assert_eq!(
            &R620GG_CODE[12][0x2B..0x31],
            &[0x3B, 0x05, 0x1C, 0x47, 0x7C, 0x00]
        );
        assert_eq!(
            &R620GG_CODE[12][0x36..0x3B],
            &[0x05, 0xA1, 0x09, 0x00, 0x00]
        );
        assert_eq!(
            &R620GG_CODE[12][0x3E..0x46],
            &[0x66, 0x89, 0x04, 0x55, 0x50, 0xC4, 0x68, 0x00]
        );
        assert_eq!(
            &R620GG_CODE[12][0x49..0x53],
            &[0x66, 0xC7, 0x04, 0x45, 0xEC, 0x37, 0x5B, 0x00, 0x01, 0x00]
        );
        assert_eq!(
            &R620GG_CODE[12][0x56..0x61],
            &[0xC7, 0x04, 0x85, 0x0C, 0x38, 0x5B, 0x00, 0x6B, 0x7C, 0x1A, 0xFF]
        );
    }

    #[test]
    fn r620gg_4a4fb0_copies_table_row_string_until_nul() {
        assert_eq!(R620GG_4A4FB0_TABLE_VA, 0x007C_4D64);
        assert_eq!(R620GG_4A4FB0_STRIDE, 112);
        assert_eq!(R620GG_4A4FB0_FIELD5_OFF, 0x14);
        assert_eq!(R620GG_4A4FB0_INDEX_OFF, 0x1E8);
        assert_eq!(R620GG_4A4FB0_ROW0_NAME, b"River");
        assert_eq!(R620GG_4A4FB0_ROW0_FIELD5, 10);
        assert_eq!(R620GG_4A4FB0_NAMES[0], b"River");
        assert_eq!(R620GG_4A4FB0_NAMES[7], b"Wild 1");
        assert_eq!(R620GG_4A4FB0_NAMES.len(), 8);
        let copy = |src: &[u8], dst: &mut Vec<u8>| {
            dst.clear();
            dst.push(0);
            if src.is_empty() {
                return;
            }
            let mut i = 0usize;
            loop {
                let b = src[i];
                if i == 0 {
                    dst[0] = b;
                } else {
                    dst.push(b);
                }
                if b == 0 {
                    return;
                }
                i += 1;
            }
        };
        let mut dst = Vec::new();
        copy(b"River\0", &mut dst);
        assert_eq!(dst, b"River\0");
        let mut dst = Vec::new();
        copy(b"\0", &mut dst);
        assert_eq!(dst, b"\0");
        let mut dst = Vec::new();
        copy(b"", &mut dst);
        assert_eq!(dst, b"\0");
        let mut dst = Vec::new();
        copy(b"Wild 1\0tail", &mut dst);
        assert_eq!(dst, b"Wild 1\0");
        assert_eq!(R620GG_DIRECT_CALLS[13], &[(0x3F, 0x0047_3580)]);
        assert_eq!(
            &R620GG_CODE[13][0x1D..0x23],
            &[0x8B, 0x80, 0xE8, 0x01, 0x00, 0x00]
        );
        assert_eq!(&R620GG_CODE[13][0x23..0x26], &[0xC1, 0xE0, 0x04]);
        assert_eq!(
            &R620GG_CODE[13][0x2D..0x32],
            &[0xBA, 0x64, 0x4D, 0x7C, 0x00]
        );
        assert_eq!(&R620GG_CODE[13][0x3A..0x3D], &[0x8B, 0x40, 0x14]);
        assert_eq!(
            &R620GG_CODE[13][0x3F..0x44],
            &[0xE8, 0x8C, 0xE5, 0xFC, 0xFF]
        );
        assert_eq!(&R620GG_CODE[13][0x4A..0x4E], &[0x8A, 0x06, 0x88, 0x07]);
        assert_eq!(
            &R620GG_CODE[13][0x52..0x58],
            &[0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02]
        );
        assert_eq!(&R620GG_CODE[13][0x5B..0x5E], &[0x83, 0xC7, 0x02]);
    }
}
