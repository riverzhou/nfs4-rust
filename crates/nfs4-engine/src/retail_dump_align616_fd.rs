//! Round 616 Batch FD -- dump-numeric alignment of 14 functions (128-142 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! The dump globals/tables quoted in the tests were read through the same kit.
//! No image or perceptual metric is used.

#![allow(dead_code)]

/// Dump order used by every `R616FD_*` per-dump array.
pub const R616FD_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R616FD_NAMES: [&str; 14] = [
    "sub_582A90",
    "sub_46DA70",
    "sub_42A990",
    "sub_549A40",
    "sub_41E620",
    "sub_4B91D0",
    "sub_41BB30",
    "sub_5265A0",
    "sub_566EE0",
    "sub_410510",
    "sub_401AA0",
    "sub_4E1340",
    "sub_432480",
    "sub_52C8F0",
];

pub const R616FD_EAS: [u32; 14] = [
    0x00582A90, 0x0046DA70, 0x0042A990, 0x00549A40, 0x0041E620, 0x004B91D0, 0x0041BB30, 0x005265A0,
    0x00566EE0, 0x00410510, 0x00401AA0, 0x004E1340, 0x00432480, 0x0052C8F0,
];

pub const R616FD_SIZES: [u16; 14] = [
    128, 129, 130, 130, 131, 131, 134, 135, 135, 136, 137, 141, 142, 142,
];

pub const R616FD_CODE_SHA256: [&str; 14] = [
    "ceabc730716d6d8bb4d184fce33bc9942ec8b8d0af1858ef5f7eb8c8e360e002",
    "f25cebfaff66c6d7ba1e13258ad60aa41db910dd462339b64109b5a1389544cf",
    "3fc026e6676d7dab0e0926bc4e9b0c79cdf7dc70f6c912739bcd1d611dc36c84",
    "6de40cd0cad63511158f39761ec8a7b74eeba285b4f1c22428a85e9965466323",
    "08fc8267e2c115bed15b3ae440306cb0d86410bc5b95d9003e88b56814175f59",
    "2db9bf69e799d3dded0e9f5dd3202bc68952ff125c7b985ce5f9c8cf15b99134",
    "74b2d89bc226f09ad6ae4ba3d56b56fd5b75b7ed62d39dcea9d5a32fb127e553",
    "05e3ab71fa1229bae4e738d11afc9abef9dd9ea81d2ca9a85700ba8092d2342f",
    "f40c10c1df026f3bddf675aa6f7795ab7e8fd6f08fa1b5457e32657330938bea",
    "aada702785562fd0171678b4a4eeed24409d13498696934d18f1b6780f720748",
    "8387958e21cda2e78a637d9e6eda5aa92064681cd98cb194b15827ca34145f16",
    "6c76eb5c74a857e42ad8b0cd8358c9c7c8500eab1718d1f6995e945449792649",
    "8eb8a82c7e2611d61c2f7b78f2a449b03c5e08a596bc40f26520e9e5c3c7b5b6",
    "b0c6eb5338a5aa149c7ef81c032811bc6270d59dfd75ff46a5adeb8b9ad0690d",
];

pub const R616FD_CODE_FNV64: [u64; 14] = [
    0xE781D918123FF5D1,
    0xCA63A7276CD1CAAF,
    0x8294B959A660D5B8,
    0x942E351241BF9234,
    0x4E336867BF84BF6E,
    0x5A287789E25D6D81,
    0x4C081432DB092C5C,
    0xCD8EEFC01F569AEE,
    0x5A4676B18C5D9B5A,
    0xD3B73EBFCEAE107A,
    0x866D5EEA70D8155F,
    0x0BCD8333FACB62B3,
    0x6F0310011EB4458A,
    0x59D1B5607CD8B84F,
];

pub const R616FD_CODE: [&[u8]; 14] = [
    &[
        0x55, 0x8B, 0xEC, 0x60, 0x55, 0xBB, 0xFF, 0xFF, 0x00, 0x00, 0x0F, 0x6E, 0xDB, 0x8B, 0x4D,
        0x08, 0x8B, 0x75, 0x0C, 0x8B, 0x7D, 0x10, 0x8B, 0x45, 0x1C, 0x8B, 0x55, 0x20, 0x8B, 0x5D,
        0x18, 0x8B, 0x1B, 0x8B, 0x6D, 0x14, 0x8B, 0x6D, 0x00, 0x0F, 0x6E, 0xCB, 0x0F, 0x6E, 0xD3,
        0x0F, 0x72, 0xD1, 0x10, 0x0F, 0xEB, 0xCA, 0x0F, 0xEF, 0xCB, 0x4A, 0x0F, 0x6E, 0xE2, 0x42,
        0x0F, 0x6E, 0xEA, 0x0F, 0x72, 0xD4, 0x10, 0x0F, 0xEB, 0xE5, 0x0F, 0xEF, 0xE3, 0x0F, 0x6E,
        0x04, 0x6E, 0x0F, 0x7F, 0xCA, 0x0F, 0x71, 0xD2, 0x01, 0x0F, 0xF5, 0xC2, 0x0F, 0x73, 0xD0,
        0x0F, 0x51, 0x0F, 0x7E, 0xC1, 0x0F, 0xFD, 0xCC, 0x66, 0x89, 0x0F, 0x59, 0x03, 0xDA, 0x13,
        0xE8, 0x83, 0xC7, 0x02, 0x49, 0x7F, 0xD9, 0x8B, 0xCD, 0x5D, 0x8B, 0x55, 0x18, 0x89, 0x1A,
        0x8B, 0x55, 0x14, 0x89, 0x0A, 0x61, 0xC9, 0xC3,
    ],
    &[
        0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0x3D, 0x3C, 0x94, 0x68, 0x00, 0x00, 0x75,
        0x12, 0xE8, 0x6B, 0xF8, 0xFF, 0xFF, 0x83, 0x3D, 0x3C, 0x94, 0x68, 0x00, 0x00, 0x75, 0x0D,
        0x31, 0xC0, 0xEB, 0x59, 0x83, 0x3D, 0x48, 0x7C, 0x68, 0x00, 0x00, 0x75, 0x4B, 0xBE, 0x01,
        0x00, 0x00, 0x00, 0x8B, 0x3D, 0xAC, 0x9D, 0x68, 0x00, 0x89, 0x35, 0x48, 0x7C, 0x68, 0x00,
        0x85, 0xFF, 0x75, 0x1E, 0x56, 0xA1, 0x3C, 0x94, 0x68, 0x00, 0x50, 0x68, 0x90, 0xF2, 0x46,
        0x00, 0x6A, 0x04, 0x8B, 0x10, 0x50, 0xFF, 0x52, 0x10, 0xB8, 0x10, 0x00, 0x00, 0x00, 0xE8,
        0x32, 0x00, 0x00, 0x00, 0x83, 0x3D, 0xAC, 0x9D, 0x68, 0x00, 0x00, 0x74, 0x0F, 0xB8, 0x10,
        0x00, 0x00, 0x00, 0xE8, 0x3F, 0x15, 0x00, 0x00, 0xE8, 0xBA, 0x06, 0x00, 0x00, 0xA1, 0xAC,
        0x9D, 0x68, 0x00, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x04, 0x01, 0x00, 0x00, 0xB8,
        0x06, 0x00, 0x00, 0x00, 0x8D, 0xBD, 0xFC, 0xFE, 0xFF, 0xFF, 0xE8, 0x22, 0x20, 0x0D, 0x00,
        0x89, 0xC6, 0xBB, 0x10, 0x00, 0x00, 0x00, 0x57, 0x8A, 0x06, 0x88, 0x07, 0x3C, 0x00, 0x74,
        0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02, 0x88, 0x47, 0x01, 0x83, 0xC7, 0x02, 0x3C, 0x00,
        0x75, 0xE8, 0x5F, 0xBE, 0xF5, 0x22, 0x59, 0x00, 0x8D, 0xBD, 0xFC, 0xFE, 0xFF, 0xFF, 0x31,
        0xD2, 0x57, 0x2B, 0xC9, 0x49, 0xB0, 0x00, 0xF2, 0xAE, 0x4F, 0x8A, 0x06, 0x88, 0x07, 0x3C,
        0x00, 0x74, 0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02, 0x88, 0x47, 0x01, 0x83, 0xC7, 0x02,
        0x3C, 0x00, 0x75, 0xE8, 0x5F, 0x8D, 0x85, 0xFC, 0xFE, 0xFF, 0xFF, 0xE8, 0xE7, 0x5C, 0xFF,
        0xFF, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x57, 0x89, 0xC3, 0x89, 0xD1, 0x80, 0x3D, 0x70, 0xF3, 0x9E, 0x00, 0x00, 0x75,
        0x58, 0x80, 0x3D, 0x72, 0xF3, 0x9E, 0x00, 0x00, 0x74, 0x55, 0x83, 0x3D, 0x84, 0xF3, 0x9E,
        0x00, 0x00, 0x75, 0x0A, 0xC7, 0x05, 0x84, 0xF3, 0x9E, 0x00, 0x60, 0xB7, 0x54, 0x00, 0xE8,
        0x1F, 0xBA, 0x00, 0x00, 0xA3, 0x80, 0xF3, 0x9E, 0x00, 0x31, 0xFF, 0x89, 0x3D, 0x78, 0xF3,
        0x9E, 0x00, 0x89, 0x3D, 0x7C, 0xF3, 0x9E, 0x00, 0xC6, 0x05, 0x71, 0xF3, 0x9E, 0x00, 0x7F,
        0x89, 0xCA, 0x89, 0xD8, 0xE8, 0xD0, 0x00, 0x00, 0x00, 0x89, 0xCA, 0xE8, 0x1D, 0xF8, 0xFF,
        0xFF, 0x89, 0xC1, 0x85, 0xC0, 0x7C, 0x16, 0xC6, 0x05, 0x70, 0xF3, 0x9E, 0x00, 0x01, 0x31,
        0xC0, 0x5F, 0x59, 0x5B, 0xC3, 0xC6, 0x05, 0x72, 0xF3, 0x9E, 0x00, 0x10, 0xEB, 0xA2, 0xE8,
        0x80, 0xF8, 0xFF, 0xFF, 0x89, 0xC8, 0x5F, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x1C, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x31, 0xD2, 0x89,
        0x55, 0xEC, 0xC7, 0x45, 0xF8, 0x00, 0x00, 0x16, 0x43, 0x8B, 0x45, 0xF0, 0x83, 0xB8, 0xF4,
        0x05, 0x00, 0x00, 0x00, 0x75, 0x32, 0x83, 0x3D, 0xFC, 0x4C, 0x7C, 0x00, 0x00, 0x74, 0x10,
        0xD9, 0x45, 0xF8, 0xD9, 0xC0, 0xDC, 0x0D, 0xE8, 0x1F, 0x59, 0x00, 0xDD, 0xD9, 0xD9, 0x5D,
        0xF8, 0x83, 0x3D, 0xF8, 0x4C, 0x7C, 0x00, 0x00, 0x74, 0x10, 0xD9, 0x45, 0xF8, 0xD9, 0xC0,
        0xDC, 0x0D, 0xF0, 0x1F, 0x59, 0x00, 0xDD, 0xD9, 0xD9, 0x5D, 0xF8, 0x8B, 0x55, 0xF4, 0x83,
        0xC2, 0x08, 0x8B, 0x45, 0xF0, 0x83, 0xC0, 0x08, 0xE8, 0xA9, 0xB1, 0x0C, 0x00, 0xD9, 0x5D,
        0xFC, 0xD9, 0x45, 0xFC, 0xD8, 0x5D, 0xF8, 0xDF, 0xE0, 0x9E, 0x73, 0x07, 0xC7, 0x45, 0xEC,
        0x01, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xEC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x83, 0x3D, 0x84, 0x92, 0x72,
        0x00, 0x00, 0x74, 0x22, 0x8B, 0x45, 0xFC, 0x8B, 0x90, 0x8C, 0x00, 0x00, 0x00, 0xC1, 0xFA,
        0x10, 0x8B, 0x45, 0xFC, 0x8B, 0x80, 0x8E, 0x00, 0x00, 0x00, 0xC1, 0xF8, 0x10, 0x01, 0xD0,
        0x83, 0xE8, 0x1D, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0x8B, 0x45, 0xFC, 0x66, 0x83, 0x78, 0x5E,
        0x01, 0x75, 0x22, 0x8B, 0x45, 0xFC, 0x8B, 0x90, 0x8C, 0x00, 0x00, 0x00, 0xC1, 0xFA, 0x10,
        0x8B, 0x45, 0xFC, 0x8B, 0x80, 0x8E, 0x00, 0x00, 0x00, 0xC1, 0xF8, 0x10, 0x01, 0xD0, 0x83,
        0xE8, 0x1E, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0x8B, 0x45, 0xFC, 0x8B, 0x90, 0x94, 0x00, 0x00,
        0x00, 0xC1, 0xFA, 0x10, 0x8B, 0x45, 0xFC, 0x8B, 0x80, 0x96, 0x00, 0x00, 0x00, 0xC1, 0xF8,
        0x10, 0x01, 0xD0, 0x83, 0xE8, 0x07, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x80, 0x88,
        0xA8, 0x05, 0x00, 0x00, 0x08, 0xA1, 0x5C, 0x3B, 0x85, 0x00, 0x83, 0xC0, 0x40, 0x8B, 0x55,
        0xFC, 0x89, 0x82, 0xD0, 0x05, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0x8B, 0x80, 0xF4, 0x05, 0x00,
        0x00, 0x83, 0xF8, 0x01, 0x72, 0x3D, 0x76, 0x17, 0x83, 0xF8, 0x02, 0xEB, 0x24, 0x8B, 0x45,
        0xFC, 0xC7, 0x80, 0xF4, 0x05, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A,
        0xC3, 0x8B, 0x45, 0xFC, 0xC7, 0x80, 0xF4, 0x05, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x89,
        0xEC, 0x5D, 0x5A, 0xC3, 0x8B, 0x45, 0xFC, 0xC7, 0x80, 0xF4, 0x05, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0x85, 0xC0, 0x74, 0xC6, 0x8B, 0x45, 0xFC, 0xC7,
        0x80, 0xF4, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x8B,
        0x45, 0xF4, 0x83, 0xF8, 0x31, 0x72, 0x4A, 0x76, 0x07, 0x83, 0xF8, 0x40, 0x74, 0x0D, 0xEB,
        0x41, 0x8B, 0x45, 0xF8, 0x83, 0xC0, 0x30, 0x89, 0x45, 0xFC, 0xEB, 0x3C, 0x8B, 0x55, 0xF8,
        0x83, 0xFA, 0x01, 0x75, 0x09, 0xE8, 0x01, 0x0F, 0x02, 0x00, 0x21, 0xD0, 0xEB, 0x1D, 0x83,
        0x7D, 0xF8, 0x08, 0x75, 0x14, 0xE8, 0xF2, 0x0E, 0x02, 0x00, 0x89, 0xC2, 0x83, 0xE2, 0x01,
        0x8B, 0x45, 0xF8, 0x83, 0xC0, 0x40, 0x01, 0xD0, 0xEB, 0x06, 0x8B, 0x45, 0xF8, 0x83, 0xC0,
        0x40, 0x89, 0x45, 0xFC, 0xEB, 0x06, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xFC, 0x6A, 0x40, 0x8B,
        0x55, 0xFC, 0xB9, 0x7F, 0x00, 0x00, 0x00, 0xA1, 0xB0, 0xF0, 0x5C, 0x00, 0x31, 0xDB, 0xE8,
        0x74, 0x7C, 0xF0, 0xFF, 0xA3, 0x34, 0xF3, 0x87, 0x00, 0x89, 0xEC, 0x5D, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x55, 0x83, 0x3D, 0x44, 0x62, 0x5C, 0x00, 0x00, 0x74, 0x4F, 0x8B,
        0x0D, 0x3C, 0x62, 0x5C, 0x00, 0x51, 0xFF, 0x15, 0xF0, 0xF4, 0x58, 0x00, 0x8B, 0x35, 0x40,
        0x62, 0x5C, 0x00, 0x31, 0xDB, 0x85, 0xF6, 0x7E, 0x19, 0x8B, 0x15, 0x44, 0x62, 0x5C, 0x00,
        0xC1, 0xE6, 0x05, 0x31, 0xC0, 0x80, 0x3C, 0x02, 0x00, 0x74, 0x08, 0x83, 0xC0, 0x20, 0x43,
        0x39, 0xF0, 0x7C, 0xF2, 0x3B, 0x1D, 0x40, 0x62, 0x5C, 0x00, 0x7C, 0x1E, 0x8B, 0x2D, 0x3C,
        0x62, 0x5C, 0x00, 0x55, 0xFF, 0x15, 0xD0, 0xF5, 0x58, 0x00, 0x89, 0xD8, 0x5D, 0x5E, 0x5A,
        0x59, 0x5B, 0xC3, 0x31, 0xC0, 0xE8, 0x5C, 0xFE, 0xFF, 0xFF, 0xEB, 0xA8, 0x89, 0xDE, 0xA1,
        0x44, 0x62, 0x5C, 0x00, 0xC1, 0xE6, 0x05, 0xBA, 0x20, 0x00, 0x00, 0x00, 0x01, 0xF0, 0xE8,
        0x30, 0x0D, 0xFE, 0xFF, 0xA1, 0x44, 0x62, 0x5C, 0x00, 0xC6, 0x04, 0x06, 0x01, 0xEB, 0xC1,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B,
        0x90, 0xF8, 0x00, 0x00, 0x00, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1,
        0xE0, 0x02, 0x01, 0xC2, 0xA1, 0xA4, 0xF1, 0x64, 0x00, 0xC1, 0xE2, 0x02, 0x01, 0xD0, 0xB9,
        0x06, 0x00, 0x00, 0x00, 0x2B, 0x48, 0x44, 0x8B, 0x55, 0xFC, 0x3B, 0x8A, 0xC4, 0x05, 0x00,
        0x00, 0x74, 0x11, 0x8B, 0x40, 0x48, 0x83, 0xC0, 0x07, 0x8B, 0x55, 0xFC, 0x3B, 0x82, 0xC4,
        0x05, 0x00, 0x00, 0x75, 0x0C, 0x81, 0x05, 0x9C, 0xCE, 0x5C, 0x00, 0x96, 0x00, 0x00, 0x00,
        0xEB, 0x26, 0x8B, 0x45, 0xFC, 0x83, 0xB8, 0xC4, 0x05, 0x00, 0x00, 0x07, 0x7D, 0x10, 0x81,
        0x05, 0x98, 0xCE, 0x5C, 0x00, 0x96, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0xC3,
        0x81, 0x05, 0xA0, 0xCE, 0x5C, 0x00, 0x96, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x59,
        0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x8B, 0x45, 0xF0, 0x8B,
        0x80, 0xB4, 0x05, 0x00, 0x00, 0x89, 0x45, 0xF4, 0x83, 0x7D, 0xF4, 0x00, 0x74, 0x66, 0xC7,
        0x45, 0xFC, 0x08, 0x00, 0x00, 0x00, 0x31, 0xDB, 0x89, 0x5D, 0xF8, 0xEB, 0x14, 0x8B, 0x40,
        0x40, 0x3B, 0x45, 0xF0, 0x75, 0x06, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xF8,
        0xFF, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x8B, 0x55, 0xF4, 0x3B, 0x42, 0x3C, 0x7D, 0x20, 0x8B,
        0x45, 0xF8, 0xC1, 0xE0, 0x02, 0x03, 0x45, 0xF4, 0x83, 0x7D, 0xFC, 0x08, 0x74, 0xD2, 0x8B,
        0x55, 0xF8, 0xC1, 0xE2, 0x02, 0x03, 0x55, 0xF4, 0x8B, 0x40, 0x40, 0x89, 0x42, 0x3C, 0xEB,
        0xCF, 0x8B, 0x45, 0xF4, 0xFF, 0x48, 0x3C, 0x8B, 0x45, 0xF4, 0x8B, 0x40, 0x3C, 0xC1, 0xE0,
        0x02, 0x03, 0x45, 0xF4, 0xC7, 0x40, 0x40, 0x00, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A,
        0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0xEC, 0x00, 0x00, 0x00, 0x81, 0xED,
        0x82, 0x00, 0x00, 0x00, 0x89, 0x45, 0x7A, 0x89, 0x55, 0x7E, 0xB9, 0x13, 0x00, 0x00, 0x00,
        0x8D, 0x7D, 0x2E, 0xBE, 0x14, 0xCA, 0x5B, 0x00, 0xF3, 0xA5, 0xB9, 0x26, 0x00, 0x00, 0x00,
        0x8D, 0x7D, 0x96, 0xBE, 0x60, 0xCA, 0x5B, 0x00, 0xF3, 0xA5, 0x83, 0x7D, 0x7A, 0x01, 0x75,
        0x37, 0x83, 0x7D, 0x7E, 0x02, 0x75, 0x0B, 0x8B, 0x5D, 0x7E, 0x8B, 0x45, 0x7A, 0x8D, 0x55,
        0x96, 0xEB, 0x1F, 0x8B, 0x5D, 0x7E, 0x8B, 0x55, 0x7E, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00,
        0x00, 0x01, 0xD0, 0xC1, 0xE0, 0x02, 0x29, 0xD0, 0x8D, 0x55, 0x96, 0xC1, 0xE0, 0x02, 0x01,
        0xC2, 0x8B, 0x45, 0x7A, 0xE8, 0x9E, 0xF0, 0xFF, 0xFF, 0xEB, 0x0D, 0x8B, 0x45, 0x7A, 0x8D,
        0x55, 0x2E, 0x31, 0xDB, 0xE8, 0x8F, 0xF0, 0xFF, 0xFF, 0x8D, 0xA5, 0x82, 0x00, 0x00, 0x00,
        0x5D, 0x5F, 0x5E, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x1C, 0x89, 0x45, 0xE4, 0x89, 0x55, 0xE8, 0x31, 0xD2,
        0x89, 0x55, 0xEC, 0xEB, 0x06, 0x8B, 0x45, 0xEC, 0xFF, 0x45, 0xEC, 0x8B, 0x45, 0xEC, 0x3B,
        0x45, 0xE4, 0x7D, 0x67, 0x8B, 0x45, 0xE8, 0x8B, 0x00, 0xC1, 0xF8, 0x10, 0x25, 0xFF, 0x00,
        0x00, 0x00, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xE8, 0x8B, 0x00, 0xC1, 0xF8, 0x08, 0x25, 0xFF,
        0x00, 0x00, 0x00, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xE8, 0x8B, 0x00, 0x25, 0xFF, 0x00, 0x00,
        0x00, 0x89, 0x45, 0xFC, 0x8B, 0x55, 0xF4, 0x03, 0x55, 0xF8, 0x03, 0x55, 0xFC, 0xB9, 0x03,
        0x00, 0x00, 0x00, 0x89, 0xD0, 0xC1, 0xFA, 0x1F, 0xF7, 0xF9, 0x89, 0x45, 0xF0, 0x8B, 0x55,
        0xF0, 0xC1, 0xE2, 0x10, 0x81, 0xCA, 0x00, 0x00, 0x00, 0xFF, 0x8B, 0x45, 0xF0, 0xC1, 0xE0,
        0x08, 0x09, 0xD0, 0x0B, 0x45, 0xF0, 0x8B, 0x55, 0xE8, 0x83, 0x45, 0xE8, 0x04, 0x89, 0x02,
        0xEB, 0x8B, 0x89, 0xEC, 0x5D, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8,
        0x8B, 0x45, 0xF8, 0xC7, 0x40, 0x04, 0x01, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0xC7, 0x40,
        0x0C, 0x00, 0x00, 0x00, 0x00, 0x31, 0xD2, 0x89, 0x55, 0xFC, 0x8B, 0x45, 0xF4, 0x8B, 0x48,
        0x04, 0x51, 0xFF, 0x15, 0xF0, 0xF4, 0x58, 0x00, 0x8B, 0x45, 0xF4, 0x8B, 0x58, 0x54, 0x85,
        0xDB, 0x75, 0x1A, 0x8B, 0x45, 0xF8, 0x89, 0x58, 0x08, 0x8B, 0x45, 0xF8, 0x8B, 0x55, 0xF4,
        0x89, 0x42, 0x4C, 0x8B, 0x45, 0xF8, 0x8B, 0x55, 0xF4, 0x89, 0x42, 0x50, 0xEB, 0x18, 0x8B,
        0x45, 0xF4, 0x8B, 0x50, 0x54, 0x8B, 0x45, 0xF8, 0x89, 0x50, 0x08, 0x8B, 0x45, 0xF4, 0x8B,
        0x50, 0x54, 0x8B, 0x45, 0xF8, 0x89, 0x42, 0x0C, 0x8B, 0x45, 0xF8, 0x8B, 0x55, 0xF4, 0x89,
        0x42, 0x54, 0x8B, 0x45, 0xF4, 0x8B, 0x70, 0x04, 0x56, 0xFF, 0x15, 0xD0, 0xF5, 0x58, 0x00,
        0x89, 0xEC, 0x5D, 0x5E, 0x59, 0x5B, 0xC3,
    ],
];

pub const R616FD_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[],
    &[
        (16, 0x0046D2F0),
        (89, 0x0046DB00),
        (108, 0x0046F020),
        (113, 0x0046E1A0),
    ],
    &[(25, 0x004FC9D0), (116, 0x004206F0)],
    &[
        (44, 0x00555490),
        (79, 0x00549B64),
        (86, 0x005492B8),
        (119, 0x0054933C),
    ],
    &[(98, 0x004E9830)],
    &[],
    &[],
    &[(50, 0x005474D8), (65, 0x005474D8), (119, 0x0042E290)],
    &[(95, 0x00566DA0), (119, 0x00547C8C)],
    &[],
    &[],
    &[(109, 0x004E0450), (124, 0x004E0450)],
    &[],
    &[],
];

pub const R616FD_46DA70_OBJ: [u32; 7] = [
    0x0DD6986C, 0x180DDC8C, 0x180EECFC, 0x180E260C, 0x180C7BEC, 0x180FA934, 0x17F0C38C,
];
pub const R616FD_46DA70_INITED: [u32; 7] = [
    0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
];
pub const R616FD_46DA70_STATUS: [u32; 7] = [
    0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
];
pub const R616FD_549A40_READY: [u8; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R616FD_549A40_BYTE371: [u8; 7] = [127, 127, 127, 127, 127, 127, 0];
pub const R616FD_549A40_BYTE372: [u8; 7] = [32, 32, 32, 32, 32, 32, 32];
pub const R616FD_549A40_G378: [u32; 7] = [
    0x00000BF4, 0x00000BA2, 0x00000BA6, 0x00000D5D, 0x00000D5F, 0x00000694, 0x00001084,
];
pub const R616FD_549A40_G37C: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R616FD_549A40_G380: [u32; 7] = [
    0x00B40E40, 0x001F0E40, 0x001F0E40, 0x028F0E40, 0x001F0E40, 0x00A80E40, 0x001F0E40,
];
pub const R616FD_549A40_G384: [u32; 7] = [
    0x0054B760, 0x0054B760, 0x0054B760, 0x0054B760, 0x0054B760, 0x0054B760, 0x0054B760,
];
pub const R616FD_41E620_7C4CFC: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R616FD_41E620_7C4CF8: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R616FD_41BB30_853B5C: [u32; 7] = [559, 466, 468, 669, 674, 0, 470];
pub const R616FD_5265A0_5CF0B0: [u32; 7] = [
    0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0xFFFFFFFF, 0x00000002,
];
pub const R616FD_5265A0_87F334: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R616FD_5265A0_7C3D08: [u32; 7] = [100, 100, 100, 100, 100, 97, 97];
pub const R616FD_566EE0_5C6240: [u32; 7] = [64, 64, 64, 64, 64, 64, 64];
pub const R616FD_566EE0_5C6244: [u32; 7] = [
    0x1BC20000, 0x1BB50000, 0x1BB50000, 0x1BB60000, 0x1BB40000, 0x1BCA0000, 0x18F90000,
];
pub const R616FD_566EE0_5C623C: [u32; 7] = [
    0x00B40F60, 0x001F0F60, 0x001F0F60, 0x028F0F60, 0x001F0F60, 0x00A80F60, 0x001F0F60,
];
pub const R616FD_410510_64F1A4: [u32; 7] = [
    0x05C3702C, 0x032A702C, 0x0335702C, 0x032C702C, 0x032A702C, 0x00000000, 0x0322702C,
];
pub const R616FD_410510_5CCE9C: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R616FD_410510_5CCE98: [u32; 7] = [
    0x00000000, 0xFFFFFFE2, 0x00000000, 0xFFFFFFE2, 0xFFFFFFE2, 0x00000000, 0xFFFFFFE2,
];
pub const R616FD_410510_5CCEA0: [u32; 7] = [
    0xFFFFFFE2, 0x00000000, 0xFFFFFFE2, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R616FD_5CCE30: [u32; 7] = [
    0x00666964, 0x00665E90, 0x00000000, 0x00666964, 0x006653BC, 0x00000000, 0x00000000,
];
pub const R616FD_52C8F0_58F4F0: [u32; 7] = [
    0x778E00C0, 0x778E00C0, 0x778E00C0, 0x778E00C0, 0x778E00C0, 0x77B800C0, 0x77B800C0,
];
pub const R616FD_52C8F0_58F5D0: [u32; 7] = [
    0x778DE8C0, 0x778DE8C0, 0x778DE8C0, 0x778DE8C0, 0x778DE8C0, 0x77B7E8C0, 0x77B7E8C0,
];
pub const R616FD_432480_655B9C: [u32; 7] = [135, 135, 135, 135, 135, 0, 135];

pub const R616FD_549A40_INIT_384: u32 = 0x0054_B760; // dump dword_9EF384 = 5551968
pub const R616FD_41E620_BASE_F32: u32 = 0x4316_0000; // 150.0f32
pub const R616FD_41E620_SCALE_A_F64: u64 = 0x3FEC_CCCC_CCCC_CCCD; // 0.9
pub const R616FD_41E620_SCALE_B_F64: u64 = 0x3FE3_3333_3333_3333; // 0.6
pub const R616FD_582A90_MASK: u32 = 0xFFFF;
pub const R616FD_42A990_SUFFIX: &[u8] = b"fesfx ";
pub const R616FD_42A990_PREFIX_PTR: u32 = 0x0059_BAE8;
pub const R616FD_42A990_PREFIX: &[u8] = b"Data\\Audio\\SFX\\";

// ===========================================================================
// Shared helper
// ===========================================================================

/// Decode the `call rel32` target at `off` in a dumped body.
pub fn r616fd_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let end = off.checked_add(5)?;
    if code.get(off..end)?.first() != Some(&0xE8) {
        return None;
    }
    let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
    Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
}

// ===========================================================================
// 0x00582A90 -- 128 B: 16-bit-lane MMX linear interpolation over a table.
// ===========================================================================

/// `sub_582A90` @ 0x00582A90 (cdecl, 7 stack args).
///
/// The body keeps a 64-bit phase `(hi:lo)` (the high dword is the table index,
/// the high word of `lo` is a 16-bit fraction).  Each iteration:
///   * `mm1` holds two 16-bit weights `(1-frac, frac)` (with the exact
///     `(x | x>>16) ^ 0xffff` initialisation and `psrlw 1` before use);
///   * loads the 32-bit table pair at `a2 + 2*hi`, does `pmaddwd` with the
///     shifted weights, `psrlq 15`, stores the low 16 bits;
///   * advances `mm1` with `paddw mm1, mm4` where `mm4` encodes the step's
///     complement, then adds the 64-bit step `(step_hi:step_lo)` with carry.
/// The loop is a do/while (`dec ecx; jg`), so a non-positive count still runs
/// one iteration.  Finally `*a5 = lo` and `*a4 = hi`.
pub fn r616fd_582a90(
    count: i32,
    mut read_pair: impl FnMut(u32) -> [u16; 2],
    out: &mut [u16],
    hi: &mut u32,
    lo: &mut u32,
    step_hi: u32,
    step_lo: u32,
) -> usize {
    let x = *lo;
    let mut w: [u16; 4] = [!(((x & 0xffff) | (x >> 16)) as u16), (x >> 16) as u16, 0, 0];
    let s = step_lo.wrapping_sub(1);
    let mut dw: [u16; 4] = [
        !(((s >> 16) as u16) | (step_lo as u16)),
        (step_lo >> 16) as u16,
        0,
        0,
    ];
    let mut acc_hi = *hi;
    let mut acc_lo = *lo;
    let mut n = 0usize;
    let mut remaining = count;
    loop {
        let pair = read_pair(acc_hi);
        let p0 = pair[0] as i16 as i32;
        let p1 = pair[1] as i16 as i32;
        let m0 = (w[0] >> 1) as i32;
        let m1 = (w[1] >> 1) as i32;
        let prod = p0.wrapping_mul(m0).wrapping_add(p1.wrapping_mul(m1)) as u32;
        let sample = ((prod >> 15) & 0xffff) as u16;
        if let Some(slot) = out.get_mut(n) {
            *slot = sample;
        }
        n += 1;
        w[0] = w[0].wrapping_add(dw[0]);
        w[1] = w[1].wrapping_add(dw[1]);
        let (new_lo, carry) = acc_lo.overflowing_add(step_lo);
        acc_hi = acc_hi.wrapping_add(step_hi).wrapping_add(carry as u32);
        acc_lo = new_lo;
        remaining = remaining.wrapping_sub(1);
        if remaining <= 0 {
            break;
        }
    }
    *lo = acc_lo;
    *hi = acc_hi;
    n
}

// ===========================================================================
// 0x0046DA70 -- 129 B: lazy singleton init / status query.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R616fd46da70State {
    pub obj_68943c: u32,
    pub inited_687c48: u32,
    pub status_689dac: u32,
}

/// `sub_46DA70` @ 0x0046DA70.
///
/// If `dword_68943C == 0` call `sub_46D2F0`; if it is still 0 return 0.
/// Otherwise if `dword_687C48 != 0` return `dword_689DAC` immediately.
/// Set `dword_687C48 = 1`; if `dword_689DAC == 0` invoke the object's
/// vtable slot +0x10 with `(obj, 4, sub_46F290, obj, 1)` and call
/// `sub_46DB00`.  Then, when `dword_689DAC != 0`, call `sub_46F020` and
/// `sub_46E1A0`.  Return `dword_689DAC`.
pub fn r616fd_46da70(
    st: &mut R616fd46da70State,
    init: impl FnOnce(&mut R616fd46da70State),
    vtable_call: impl FnOnce(u32, u32, u32, u32, u32),
    after_46db00: impl FnOnce(&mut R616fd46da70State),
    f_46f020: impl FnOnce(&mut R616fd46da70State),
    f_46e1a0: impl FnOnce(&mut R616fd46da70State),
) -> u32 {
    if st.obj_68943c == 0 {
        init(st);
        if st.obj_68943c == 0 {
            return 0;
        }
    } else if st.inited_687c48 != 0 {
        return st.status_689dac;
    }
    st.inited_687c48 = 1;
    if st.status_689dac == 0 {
        vtable_call(st.obj_68943c, 4, 0x0046_F290, st.obj_68943c, 1);
        after_46db00(st);
    }
    if st.status_689dac != 0 {
        f_46f020(st);
        f_46e1a0(st);
    }
    st.status_689dac
}

// ===========================================================================
// 0x0042A990 -- 130 B: "Data\Audio\SFX\" + "fesfx" then sub_4206F0(buf,0,16).
// ===========================================================================

/// `sub_42A990` @ 0x0042A990.
///
/// `eax = 6` selects `dword_5BD2DC[6]` via `sub_4FC9D0` (dump value
/// 0x0059BAE8 = "Data\Audio\SFX\"), copies it into a 260-byte stack buffer,
/// appends the dump string at 0x005922F5 ("fesfx"), then calls
/// `sub_4206F0(buf, 0, 16)`.  The copy loops are byte-pair strcpy loops; the
/// result is a plain NUL-terminated concatenation.
pub fn r616fd_42a990(
    prefix: &[u8],
    suffix: &[u8],
    out: &mut [u8; 260],
    mut call_4206f0: impl FnMut(&[u8], u32, u32) -> i32,
) -> i32 {
    out.fill(0);
    let mut len = 0usize;
    for &b in prefix {
        out[len] = b;
        len += 1;
        if b == 0 {
            break;
        }
    }
    let mut at = if len > 0 && out[len - 1] == 0 {
        len - 1
    } else {
        len
    };
    for &b in suffix {
        out[at] = b;
        at += 1;
        if b == 0 {
            break;
        }
    }
    call_4206f0(&out[..at], 0, 16)
}

// ===========================================================================
// 0x00549A40 -- 130 B: lazy audio-init with error code return.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R616fd549a40State {
    pub ready_9ef370: u8,
    pub byte_9ef371: u8,
    pub byte_9ef372: u8,
    pub dword_9ef378: u32,
    pub dword_9ef37c: u32,
    pub dword_9ef380: u32,
    pub dword_9ef384: u32,
}

/// `sub_549A40` @ 0x00549A40 (eax=a1, edx=a2).
///
/// If `byte_9EF370 != 0` return 0.  Default `byte_9EF372 = 0x10` when zero,
/// `dword_9EF384 = 0x54B760` when zero, store `sub_555490()` in
/// `dword_9EF380`, zero `dword_9EF378` / `dword_9EF37C`, set `byte_9EF371 =
/// 0x7F`, then `v1 = sub_549B64(a1, a2)`, `v4 = sub_5492B8(v1, a2)`.
/// If `v4 >= 0`: set `byte_9EF370 = 1` and return 0; otherwise call
/// `sub_54933C(v4)` and return `v4` (negative).
pub fn r616fd_549a40(
    st: &mut R616fd549a40State,
    a1: u32,
    a2: u32,
    mut call_555490: impl FnMut() -> u32,
    mut call_549b64: impl FnMut(u32, u32) -> u32,
    mut call_5492b8: impl FnMut(u32, u32) -> i32,
    mut call_54933c: impl FnMut(i32) -> i32,
) -> i32 {
    if st.ready_9ef370 != 0 {
        return 0;
    }
    if st.byte_9ef372 == 0 {
        st.byte_9ef372 = 0x10;
    }
    if st.dword_9ef384 == 0 {
        st.dword_9ef384 = R616FD_549A40_INIT_384;
    }
    st.dword_9ef380 = call_555490();
    st.dword_9ef378 = 0;
    st.dword_9ef37c = 0;
    st.byte_9ef371 = 0x7f;
    let v1 = call_549b64(a1, a2);
    let v4 = call_5492b8(v1, a2);
    if v4 >= 0 {
        st.ready_9ef370 = 1;
        return 0;
    }
    call_54933c(v4);
    v4
}

// ===========================================================================
// 0x0041E620 -- 131 B: distance < scaled 150.0 threshold predicate.
// ===========================================================================

/// `sub_41E620` @ 0x0041E620 (eax=a1, edx=a2, ecx=a3).
///
/// `v5 = 150.0f` (0x43160000).  When `dword[a1+0x5F4] == 0` and
/// `dword_7C4CFC != 0`, `v5 = (f32)(150.0 * dbl_591FE8)`; when additionally
/// `dword_7C4CF8 != 0`, `v5 = (f32)(v5 * dbl_591FF0)`.  Dump doubles are
/// 0.9 and 0.6, so the thresholds are 150.0 / 135.0 / 81.0.  Then
/// `v6 = sub_4E9830(a3, a2+8)` (Euclidean distance of two vec3s) and the
/// result is `1` iff `v6 < v5` (strict, f32 compare).
pub fn r616fd_41e620(
    a1_5f4: u32,
    g_7c4cfc: u32,
    g_7c4cf8: u32,
    mut distance: impl FnMut() -> f32,
) -> u32 {
    let mut v5 = f32::from_bits(R616FD_41E620_BASE_F32);
    if a1_5f4 == 0 {
        if g_7c4cfc != 0 {
            v5 = (150.0f64 * f64::from_bits(R616FD_41E620_SCALE_A_F64)) as f32;
        }
        if g_7c4cf8 != 0 {
            v5 = (v5 as f64 * f64::from_bits(R616FD_41E620_SCALE_B_F64)) as f32;
        }
    }
    if distance() < v5 {
        1
    } else {
        0
    }
}

/// Dump-derived f32 vec3s from pairfinal player struct (0x00666964 + 8/16/96)
/// used by the 41E620 test; exact bit patterns are asserted in the test.
pub const R616FD_41E620_VEC_A: [u32; 3] = [0xC0A7_D2C7, 0x3F19_A3F4, 0x3FF4_4257];
pub const R616FD_41E620_VEC_B: [u32; 3] = [0x3FF4_4257, 0x4050_8B22, 0xBEAB_5136];
pub const R616FD_41E620_VEC_C: [u32; 3] = [0x37CF_755F, 0x4544_4576, 0x4559_595C];

// ===========================================================================
// 0x004B91D0 -- 131 B: pick one of three 16.16-word sums minus constants.
// ===========================================================================

/// `sub_4B91D0` @ 0x004B91D0 (eax=a1).
///
/// `if dword_729284 != 0` return `(sar16([a1+0x8C]) + sar16([a1+0x8E])) - 29`.
/// Else `if word[a1+0x5E] == 1` return the same sum minus 30.
/// Else return `(sar16([a1+0x94]) + sar16([a1+0x96])) - 7`.
/// The dwords at +0x8E / +0x96 are unaligned overlaps with the 16.16 words.
pub fn r616fd_4b91d0(g_729284: u32, w_5e: u16, d_8c: u32, d_8e: u32, d_94: u32, d_96: u32) -> i32 {
    if g_729284 != 0 {
        return ((d_8c as i32) >> 16) + ((d_8e as i32) >> 16) - 29;
    }
    if w_5e == 1 {
        return ((d_8c as i32) >> 16) + ((d_8e as i32) >> 16) - 30;
    }
    ((d_94 as i32) >> 16) + ((d_96 as i32) >> 16) - 7
}

// ===========================================================================
// 0x0041BB30 -- 134 B: timestamp + flag update and 0->1->2->0 state cycle.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R616fd41bb30State {
    pub byte_5a8: u8,
    pub dword_5d0: u32,
    pub dword_5f4: u32,
}

/// `sub_41BB30` @ 0x0041BB30 (eax=a1).
///
/// `byte[a1+0x5A8] |= 8`; `dword[a1+0x5D0] = dword_853B5C + 64`; then the
/// state `dword[a1+0x5F4]` cycles `0 -> 1 -> 2 -> 0` (anything `>= 2 -> 0`).
/// The function returns `a1`; the state transition is what the tests assert.
pub fn r616fd_41bb30(st: &mut R616fd41bb30State, g_853b5c: u32) -> u32 {
    st.byte_5a8 |= 8;
    st.dword_5d0 = g_853b5c.wrapping_add(64);
    st.dword_5f4 = match st.dword_5f4 {
        0 => 1,
        1 => 2,
        _ => 0,
    };
    st.dword_5f4
}

// ===========================================================================
// 0x005265A0 -- 135 B: map an event/state index then log via sub_42E290.
// ===========================================================================

/// `sub_5265A0` @ 0x005265A0 (eax=a1, edx=a2, ecx=a3).
///
/// Index mapping before the single `sub_42E290(dword_5CF0B0, index, 127, 64)`:
///   * `a1 == 0x31` -> `index = a2 + 48`;
///   * `a1 == 0x40 && a2 == 1` -> `index = (hi32(prng64()) & lo32(prng64())) + 64`;
///   * `a1 == 0x40 && a2 == 8` -> `index = (lo32(prng64()) & 1) + 72`;
///   * `a1 == 0x40` otherwise -> `index = a2 + 64`;
///   * otherwise -> `index = a1`.
/// The result of `sub_42E290` is stored in `dword_87F334` and returned.
/// (`sub_5474D8` ignores its register arguments; it is a 160-bit LCG.)
pub fn r616fd_5265a0(
    a1: u32,
    a2: u32,
    g_5cf0b0: u32,
    g_87f334: &mut u32,
    mut prng64: impl FnMut() -> u64,
    mut call_42e290: impl FnMut(u32, u32, u32, u32) -> u32,
) -> u32 {
    let index = if a1 == 0x31 {
        a2.wrapping_add(0x30)
    } else if a1 == 0x40 {
        if a2 == 1 {
            let r = prng64();
            let lo = r as u32;
            let hi = (r >> 32) as u32;
            (hi & lo).wrapping_add(0x40)
        } else if a2 == 8 {
            (prng64() as u32 & 1).wrapping_add(72)
        } else {
            a2.wrapping_add(0x40)
        }
    } else {
        a1
    };
    let result = call_42e290(g_5cf0b0, index, 127, 64);
    *g_87f334 = result;
    result
}

// ===========================================================================
// 0x00566EE0 -- 135 B: claim the first free 32-byte slot under a critical section.
// ===========================================================================

/// `sub_566EE0` @ 0x00566EE0 (`this` in ecx).
///
/// If `dword_5C6244 == 0` call `sub_566DA0(0, this)` (lazy table allocation).
/// `EnterCriticalSection(dword_5C623C)`; scan `dword_5C6240` slots of 32 bytes
/// at `dword_5C6244` for the first whose byte 0 is zero.  If the scan finds a
/// free slot (`v1 < count`): zero its 32 bytes (`sub_547C8C(ptr, 0x20)`) and
/// set byte 0 to 1.  `LeaveCriticalSection`; return the slot index.
/// Dump state: count=64, slot 0 occupied (`byte[0]=1`), slot 1 byte=0.
pub fn r616fd_566ee0(
    slots: &mut Vec<u8>,
    count: usize,
    mut ensure: impl FnMut(&mut Vec<u8>),
    mut enter: impl FnMut(),
    mut leave: impl FnMut(),
) -> usize {
    if slots.is_empty() {
        ensure(slots);
    }
    enter();
    let mut v1 = 0usize;
    if count > 0 {
        let mut v2 = 0usize;
        loop {
            if slots[v2] == 0 {
                break;
            }
            v2 += 32;
            v1 += 1;
            if v2 >= 32 * count {
                break;
            }
        }
    }
    if v1 < count {
        let start = 32 * v1;
        for b in &mut slots[start..start + 32] {
            *b = 0;
        }
        slots[start] = 1;
    }
    leave();
    v1
}

// ===========================================================================
// 0x00410510 -- 136 B: classify the player's state against a 84-byte record.
// ===========================================================================

/// `sub_410510` @ 0x00410510 (eax=a1).
///
/// `index = dword[a1+0xF8]`; `rec = dword_64F1A4 + 84*index`.
/// If `6 - dword[rec+0x44] == dword[a1+0x5C4]` -> `dword_5CCE9C += 150`,
/// return `rec`.  Else if `dword[rec+0x48] + 7 == dword[a1+0x5C4]` ->
/// `dword_5CCE9C += 150`, return `dword[rec+0x48] + 7`.  Else if
/// `dword[a1+0x5C4] >= 7` -> `dword_5CCEA0 += 150`, else
/// `dword_5CCE98 += 150`; return `a1`.
pub fn r616fd_410510(
    a1: u32,
    a1_248: u32,
    a1_1476: i32,
    table_base: u32,
    mut read_44_48: impl FnMut(u32) -> (i32, i32),
    g_5cce9c: &mut u32,
    g_5cce98: &mut u32,
    g_5ccea0: &mut u32,
) -> u32 {
    let rec = table_base.wrapping_add(a1_248.wrapping_mul(84));
    let (f44, f48) = read_44_48(rec);
    if 6i32.wrapping_sub(f44) == a1_1476 {
        *g_5cce9c = g_5cce9c.wrapping_add(150);
        return rec;
    }
    if f48.wrapping_add(7) == a1_1476 {
        *g_5cce9c = g_5cce9c.wrapping_add(150);
        return f48.wrapping_add(7) as u32;
    }
    if a1_1476 >= 7 {
        *g_5ccea0 = g_5ccea0.wrapping_add(150);
    } else {
        *g_5cce98 = g_5cce98.wrapping_add(150);
    }
    a1
}

// ===========================================================================
// 0x00401AA0 -- 137 B: unlink a1 from a counted array at [a1+0x5B4].
// ===========================================================================

/// `sub_401AA0` @ 0x00401AA0 (eax=a1).
///
/// `v4 = dword[a1+0x5B4]` (null -> return it).  `count = dword[v4+0x3C]`,
/// entries `dword[v4+0x40 + 4*i]`.  Scan for the first entry equal to `a1`;
/// once found (sentinel `8`), shift every later entry left by one slot.
/// Then `--count`; write 0 to `entry[count]` (i.e. `[v4+4*count+0x40]`), and
/// return `v4 + 4*count`.  When count was 0 the decrement gives -1 and the
/// zero write aliases the count dword itself (`[v4+0x3C] = 0`).
/// Dump: count == 0 for all four live player records.
///
/// Returns the slot index written with 0 (`-1` when it aliased the count).
pub fn r616fd_401aa0(a1: u32, count: &mut i32, entries: &mut [u32]) -> i32 {
    if *count > 0 {
        let n = *count as usize;
        let mut found = 8usize;
        for i in 0..n {
            if found == 8 {
                if entries[i] == a1 {
                    found = i;
                }
            } else {
                entries[i - 1] = entries[i];
            }
        }
    }
    let new_count = count.wrapping_sub(1);
    if new_count >= 0 {
        entries[new_count as usize] = 0;
        *count = new_count;
    } else {
        // the zero store lands on the count dword itself
        *count = 0;
    }
    new_count
}

// ===========================================================================
// 0x004E1340 -- 141 B: select one of the two dump tables and forward to 4E0450.
// ===========================================================================

/// `sub_4E1340` @ 0x004E1340 (eax=a1, edx=a2).
///
/// Copies the 19-dword table at 0x005BCA14 and the 38-dword table at
/// 0x005BCA60 onto the stack (the latter is two 19-dword rows), then:
///   * `a1 != 1` -> `sub_4E0450(a1, table1, 0)`;
///   * `a1 == 1 && a2 == 2` -> `sub_4E0450(1, &table2[0], 2)`;
///   * `a1 == 1` otherwise -> `sub_4E0450(1, &table2[19*a2], a2)`.
/// `sub_4E0450` then copies 76/152 bytes into fixed buffers (0x7C4724,
/// 0x7C4770, 0x7C47BC) according to its `ebx` length argument.
pub fn r616fd_4e1340(
    a1: u32,
    a2: u32,
    table1: &[u32; 19],
    table2: &[u32; 38],
    mut call_4e0450: impl FnMut(u32, &[u32], u32),
) {
    if a1 != 1 {
        call_4e0450(a1, table1, 0);
        return;
    }
    if a2 == 2 {
        call_4e0450(a1, &table2[..19], 2);
    } else {
        let start = 19usize.wrapping_mul(a2 as usize);
        call_4e0450(a1, &table2[start..start + 19], a2);
    }
}

// ===========================================================================
// 0x00432480 -- 142 B: replace each 32-bit pixel by the average of its low 3 bytes.
// ===========================================================================

/// `sub_432480` @ 0x00432480 (eax=count, edx=pixel pointer).
///
/// For `i in 0..count`: `v = (byte2 + byte1 + byte0) / 3` (signed `idiv 3`),
/// then store `v | (v << 16) | 0xFF000000 | (v << 8)` back into the pixel.
/// Returns `i` (== count).  Dump image record 0 has count 399 and pixel
/// 0xFF414683 -> 0xFF585858; record 1 is 0xFFEDEDED -> 0xFFEDEDED.
pub fn r616fd_432480(count: u32, pixels: &mut [u32]) -> u32 {
    let mut i = 0u32;
    while i < count {
        let x = pixels[i as usize];
        let a = (x >> 16) & 0xff;
        let b = (x >> 8) & 0xff;
        let c = x & 0xff;
        let v = (a + b + c) / 3;
        pixels[i as usize] = v | (v << 16) | 0xFF00_0000 | (v << 8);
        i += 1;
    }
    i
}

// ===========================================================================
// 0x0052C8F0 -- 142 B: append a node to a doubly-linked list under a lock.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R616fd52c8f0List {
    pub crit_4: u32,
    pub head_4c: u32,
    pub field_50: u32,
    pub tail_54: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R616fd52c8f0Node {
    pub d0: u32,
    pub d1: u32,
    pub d2: u32,
    pub d3: u32,
}

/// `sub_52C8F0` @ 0x0052C8F0 (eax=a1 list, edx=a2 node).
///
/// `a2[1] = 1; a2[3] = 0;` then `EnterCriticalSection(*(a1+4))`.
/// If `tail = dword[a1+0x54]` is nonzero: `a2[2] = tail; dword[tail+12] = a2`.
/// Else: `a2[2] = 0; dword[a1+0x4C] = a2; dword[a1+0x50] = a2`.
/// Finally `dword[a1+0x54] = a2;` `LeaveCriticalSection(*(a1+4))`.
/// Node ids are 1-based indices into `nodes`; 0 means null.
pub fn r616fd_52c8f0(
    list: &mut R616fd52c8f0List,
    nodes: &mut Vec<R616fd52c8f0Node>,
    node_id: u32,
    mut enter: impl FnMut(u32),
    mut leave: impl FnMut(u32),
) {
    let idx = (node_id - 1) as usize;
    nodes[idx].d1 = 1;
    nodes[idx].d3 = 0;
    enter(list.crit_4);
    let tail = list.tail_54;
    if tail != 0 {
        nodes[idx].d2 = tail;
        nodes[(tail - 1) as usize].d3 = node_id;
    } else {
        nodes[idx].d2 = 0;
        list.head_4c = node_id;
        list.field_50 = node_id;
    }
    list.tail_54 = node_id;
    leave(list.crit_4);
}

// ===========================================================================
// Extra dump tables / records quoted by the tests (all read via the kit).
// ===========================================================================

pub const R616FD_42A990_TABLE: [u32; 8] = [
    0x0059_BAA5,
    0x0059_BAA6,
    0x0059_BAB0,
    0x0059_BABD,
    0x0059_BACB,
    0x0059_BAD6,
    0x0059_BAE8,
    0x0059_BAF8,
];

pub const R616FD_4B91D0_729284: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
pub const R616FD_4B91D0_821B30: [u32; 7] = [365, 365, 365, 365, 365, 359, 56];

/// `player + 0x8C/0x8E/0x94/0x96` (four live player dumps).
pub const R616FD_4B91D0_D8C: [u32; 4] = [0x3CA2_AECD, 0x0000_0000, 0x3C18_C27A, 0x3C01_2837];
pub const R616FD_4B91D0_D8E: [u32; 4] = [0x1ED4_3CA2, 0x1ED4_0000, 0x1ED4_3C18, 0xFFFF_3C01];
pub const R616FD_4B91D0_D94: [u32; 4] = [0x3F22_8F5C, 0x3F22_8F5C, 0x3F22_8F5C, 0x3F21_0C51];
pub const R616FD_4B91D0_D96: [u32; 4] = [0x8A32_3F22, 0x8A32_3F22, 0x8A32_3F22, 0x0A3D_3F21];
pub const R616FD_4B91D0_W5E: [u16; 4] = [48513, 0, 15561, 15645];
pub const R616FD_4B91D0_EXPECTED: [i32; 4] = [23385, 7863, 23247, 15331];

/// Index (`player+0xF8`) and `player+0x5C4` for the four live player dumps.
pub const R616FD_410510_INDEX: [u32; 4] = [1086, 1083, 3, 1084];
pub const R616FD_410510_C5C4: [i32; 4] = [7, 6, 6, 6];

/// `v4 = [player+0x5B4]` and `[v4+0x3C]` for the four live player dumps.
pub const R616FD_401AA0_Q: [u32; 4] = [0x005C_B860, 0x005C_B7F8, 0x005C_B860, 0x005C_B790];

pub const R616FD_4E1340_TABLE1: [u32; 19] = [
    19716,
    19204,
    18436,
    20484,
    536_885_508,
    1_090_526_724,
    1_509_960_708,
    1_124_085_252,
    1_207_968_516,
    1_107_308_548,
    1_375_736_580,
    1_392_516_868,
    1_275_078_148,
    738_210_564,
    771_765_252,
    1_308_635_396,
    1_459_622_148,
    1_241_523_204,
    1_258_300_676,
];

pub const R616FD_4E1340_TABLE2: [u32; 38] = [
    1_191_191_044,
    1_140_858_884,
    1_375_736_580,
    1_174_413_572,
    536_885_508,
    1_090_526_724,
    1_509_960_708,
    1_358_958_596,
    1_459_622_148,
    1_157_632_516,
    1_476_406_532,
    1_392_516_868,
    1_493_177_604,
    1_124_085_252,
    1_442_852_612,
    1_308_635_396,
    1_107_308_548,
    1_207_968_516,
    1_056_978_180,
    19716,
    19204,
    18436,
    20484,
    20996,
    18692,
    20740,
    1_258_300_676,
    1_291_858_436,
    18180,
    20228,
    1_342_183_684,
    1_275_078_148,
    738_210_564,
    771_765_252,
    1_325_406_212,
    1_224_742_660,
    1_241_523_204,
    973_088_516,
];

/// Dump image record 0 (count 399, pixels at 0x5C80ACC) and record 1/4 heads.
pub const R616FD_432480_RECORD0_COUNT: u32 = 399;
pub const R616FD_432480_RECORD0_PIXELS: [u32; 4] = [0xFF41_4683; 4];
pub const R616FD_432480_RECORD1_PIXELS: [u32; 4] = [0xFFED_EDED; 4];
pub const R616FD_432480_RECORD4_PIXELS: [u32; 4] =
    [0xFF4F_548C, 0xFF7E_82AC, 0xFF79_7EB3, 0xFF3D_4687];

mod tests {
    use super::*;

    fn r616fd_fnv64(data: &[u8]) -> u64 {
        let mut h = 0xCBF2_9CE4_8422_2325u64;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    #[test]
    fn r616fd_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(R616FD_NAMES.len(), 14);
        assert_eq!(R616FD_EAS.len(), 14);
        assert_eq!(R616FD_SIZES.len(), 14);
        assert_eq!(R616FD_CODE_SHA256.len(), 14);
        assert_eq!(R616FD_CODE_FNV64.len(), 14);
        assert_eq!(R616FD_CODE.len(), 14);
        assert_eq!(R616FD_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R616FD_CODE[i].len(),
                R616FD_SIZES[i] as usize,
                "{}",
                R616FD_NAMES[i]
            );
            assert_eq!(
                r616fd_fnv64(R616FD_CODE[i]),
                R616FD_CODE_FNV64[i],
                "{}",
                R616FD_NAMES[i]
            );
            assert_eq!(R616FD_CODE_SHA256[i].len(), 64);
            for &(off, target) in R616FD_DIRECT_CALLS[i] {
                assert_eq!(
                    r616fd_call_target(R616FD_CODE[i], R616FD_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R616FD_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 18);
        assert_eq!(R616FD_EAS[0], 0x0058_2A90);
        assert_eq!(R616FD_EAS[13], 0x0052_C8F0);
        assert_eq!(R616FD_SIZES[0], 128);
        assert_eq!(R616FD_SIZES[13], 142);
        // Immediates pinned in the dumped bodies.
        assert_eq!(&R616FD_CODE[0][5..10], &[0xBB, 0xFF, 0xFF, 0x00, 0x00]);
        assert_eq!(&R616FD_CODE[1][0x48..0x4C], &[0x90, 0xF2, 0x46, 0x00]);
        assert_eq!(&R616FD_CODE[2][0x3F..0x44], &[0xBE, 0xF5, 0x22, 0x59, 0x00]);
        assert_eq!(&R616FD_CODE[3][0x28..0x2C], &[0x60, 0xB7, 0x54, 0x00]);
        assert_eq!(
            &R616FD_CODE[4][0x11..0x18],
            &[0xC7, 0x45, 0xF8, 0x00, 0x00, 0x16, 0x43]
        );
        assert_eq!(
            &R616FD_CODE[5][0x0A..0x11],
            &[0x83, 0x3D, 0x84, 0x92, 0x72, 0x00, 0x00]
        );
        assert_eq!(&R616FD_CODE[6][0x19..0x1C], &[0x83, 0xC0, 0x40]);
        assert_eq!(&R616FD_CODE[7][0x11..0x14], &[0x83, 0xF8, 0x31]);
        assert_eq!(&R616FD_CODE[8][0x2D..0x30], &[0xC1, 0xE6, 0x05]);
        assert_eq!(&R616FD_CODE[9][0x22..0x27], &[0xA1, 0xA4, 0xF1, 0x64, 0x00]);
        assert_eq!(
            &R616FD_CODE[10][0x0E..0x14],
            &[0x8B, 0x80, 0xB4, 0x05, 0x00, 0x00]
        );
        assert_eq!(
            &R616FD_CODE[11][0x21..0x26],
            &[0xBE, 0x14, 0xCA, 0x5B, 0x00]
        );
        assert_eq!(
            &R616FD_CODE[12][0x6D..0x73],
            &[0x81, 0xCA, 0x00, 0x00, 0x00, 0xFF]
        );
        assert_eq!(
            &R616FD_CODE[13][0x2F..0x35],
            &[0xFF, 0x15, 0xF0, 0xF4, 0x58, 0x00]
        );
    }

    #[test]
    fn r616fd_582a90_interpolates_with_fixed_point_weights() {
        assert_eq!(R616FD_582A90_MASK, 0xFFFF);
        assert_eq!(&R616FD_CODE[0][0x50..0x54], &[0x0F, 0x71, 0xD2, 0x01]);
        assert_eq!(&R616FD_CODE[0][0x57..0x5B], &[0x0F, 0x73, 0xD0, 0x0F]);

        // f=0.5 then 0.75, table pair (0,1000): exact 500 then 750.
        let table = [0u16, 1000, 0, 1000, 0, 0];
        let mut out = [0u16; 2];
        let mut hi = 0u32;
        let mut lo = 0x8000_0000u32;
        let n = r616fd_582a90(
            2,
            |idx| {
                let i = idx as usize;
                [table[i], table[i + 1]]
            },
            &mut out,
            &mut hi,
            &mut lo,
            0,
            0x4000_0000,
        );
        assert_eq!(n, 2);
        assert_eq!(out, [500, 750]);
        assert_eq!(hi, 1); // 0x80000000 + 2*0x40000000 carries into hi
        assert_eq!(lo, 0);

        // Signed 16-bit table words: (-1000, 1000).
        let table = [-1000i16 as u16, 1000u16, 0, 0];
        let mut out = [0u16; 1];
        let mut hi = 0u32;
        let mut lo = 0x8000_0000u32;
        r616fd_582a90(
            1,
            |idx| {
                let i = idx as usize;
                [table[i], table[i + 1]]
            },
            &mut out,
            &mut hi,
            &mut lo,
            0,
            0,
        );
        assert_eq!(out[0], 0); // -1000*0x3fff + 1000*0x4000 = 1000; >>15 = 0
        let mut out = [0u16; 1];
        let mut hi = 0u32;
        let mut lo = 0xC000_0000u32;
        r616fd_582a90(
            1,
            |idx| {
                let i = idx as usize;
                [table[i], table[i + 1]]
            },
            &mut out,
            &mut hi,
            &mut lo,
            0,
            0,
        );
        assert_eq!(out[0], 500);

        // step_hi=2 walks the pair index; fraction 0 keeps weights (0xffff,0).
        let table = [1000u16, 0, 2000, 0];
        let mut out = [0u16; 2];
        let mut hi = 0u32;
        let mut lo = 0u32;
        let n = r616fd_582a90(
            2,
            |idx| {
                let i = idx as usize;
                [table[i], table[i + 1]]
            },
            &mut out,
            &mut hi,
            &mut lo,
            2,
            0,
        );
        assert_eq!(n, 2);
        assert_eq!(out, [999, 1999]);
        assert_eq!(hi, 4);
        assert_eq!(lo, 0);

        // do/while: count 0 still runs once.
        let mut out = [0u16; 1];
        let mut hi = 0u32;
        let mut lo = 0u32;
        let n = r616fd_582a90(0, |_| [1000, 0], &mut out, &mut hi, &mut lo, 0, 0);
        assert_eq!(n, 1);
        assert_eq!(out[0], 999);
    }

    #[test]
    fn r616fd_46da70_dump_state_short_circuits_and_init_paths() {
        // 7/7 dumps: obj != 0, inited = 1, status = 1 -> early return, no calls.
        for i in 0..7 {
            let mut st = R616fd46da70State {
                obj_68943c: R616FD_46DA70_OBJ[i],
                inited_687c48: R616FD_46DA70_INITED[i],
                status_689dac: R616FD_46DA70_STATUS[i],
            };
            let ret = r616fd_46da70(
                &mut st,
                |_| panic!("init must not run"),
                |_, _, _, _, _| panic!("vtable must not run"),
                |_| panic!("db00 must not run"),
                |_| panic!("f020 must not run"),
                |_| panic!("e1a0 must not run"),
            );
            assert_eq!(ret, R616FD_46DA70_STATUS[i]);
        }
        assert!(R616FD_46DA70_OBJ.iter().all(|&x| x != 0));
        assert_eq!(R616FD_46DA70_OBJ[0], 0x0DD6_986C);

        // init fails: obj stays 0 -> return 0, inited untouched.
        let mut st = R616fd46da70State {
            obj_68943c: 0,
            inited_687c48: 0,
            status_689dac: 0,
        };
        let ret = r616fd_46da70(
            &mut st,
            |_| {},
            |_, _, _, _, _| panic!(),
            |_| panic!(),
            |_| panic!(),
            |_| panic!(),
        );
        assert_eq!(ret, 0);
        assert_eq!(st.inited_687c48, 0);

        // init succeeds: vtable(obj,4,0x46F290,obj,1), sub_46DB00 sets status.
        let mut st = R616fd46da70State {
            obj_68943c: 0,
            inited_687c48: 0,
            status_689dac: 0,
        };
        let mut vcall = None;
        let mut db00 = false;
        let mut f020 = false;
        let mut e1a0 = false;
        let ret = r616fd_46da70(
            &mut st,
            |s| s.obj_68943c = 0x1234_5678,
            |obj, a, handler, obj2, d| vcall = Some((obj, a, handler, obj2, d)),
            |s| {
                db00 = true;
                s.status_689dac = 5;
            },
            |_| f020 = true,
            |_| e1a0 = true,
        );
        assert_eq!(ret, 5);
        assert_eq!(vcall, Some((0x1234_5678, 4, 0x0046_F290, 0x1234_5678, 1)));
        assert!(db00 && f020 && e1a0);
        assert_eq!(st.inited_687c48, 1);

        // obj != 0 but inited == 0 -> straight to vtable; db00 leaves status 0.
        let mut st = R616fd46da70State {
            obj_68943c: 0x99,
            inited_687c48: 0,
            status_689dac: 0,
        };
        let ret = r616fd_46da70(
            &mut st,
            |_| panic!(),
            |obj, a, handler, obj2, d| {
                assert_eq!((obj, a, handler, obj2, d), (0x99, 4, 0x0046_F290, 0x99, 1));
            },
            |_| {},
            |_| panic!("status 0 -> f020 skipped"),
            |_| panic!("status 0 -> e1a0 skipped"),
        );
        assert_eq!(ret, 0);
        assert_eq!(st.inited_687c48, 1);
    }

    #[test]
    fn r616fd_42a990_builds_sfx_bank_path_and_forwards() {
        assert_eq!(R616FD_42A990_TABLE[6], R616FD_42A990_PREFIX_PTR);
        assert_eq!(R616FD_42A990_PREFIX, b"Data\\Audio\\SFX\\");
        assert_eq!(R616FD_42A990_SUFFIX, b"fesfx ");
        assert_eq!(R616FD_42A990_TABLE[5], 0x0059_BAD6);
        let mut buf = [0u8; 260];
        let mut seen: Option<(Vec<u8>, u32, u32)> = None;
        let ret = r616fd_42a990(
            R616FD_42A990_PREFIX,
            R616FD_42A990_SUFFIX,
            &mut buf,
            |s, a, b| {
                seen = Some((s.to_vec(), a, b));
                0x1234
            },
        );
        assert_eq!(ret, 0x1234);
        let (s, a, b) = seen.unwrap();
        assert_eq!(&s[..21], b"Data\\Audio\\SFX\\fesfx\0");
        assert_eq!(a, 0);
        assert_eq!(b, 16);
        assert_eq!(&buf[..21], b"Data\\Audio\\SFX\\fesfx\0");
    }

    #[test]
    fn r616fd_549a40_dump_ready_short_circuit_and_init_paths() {
        // 7/7 dumps have byte_9EF370 = 1 -> return 0 without touching anything.
        for i in 0..7 {
            let mut st = R616fd549a40State {
                ready_9ef370: R616FD_549A40_READY[i],
                byte_9ef371: R616FD_549A40_BYTE371[i],
                byte_9ef372: R616FD_549A40_BYTE372[i],
                dword_9ef378: R616FD_549A40_G378[i],
                dword_9ef37c: R616FD_549A40_G37C[i],
                dword_9ef380: R616FD_549A40_G380[i],
                dword_9ef384: R616FD_549A40_G384[i],
            };
            let before = st;
            let ret = r616fd_549a40(
                &mut st,
                0x11,
                0x22,
                || panic!("555490"),
                |_, _| panic!("549b64"),
                |_, _| panic!("5492b8"),
                |_| panic!("54933c"),
            );
            assert_eq!(ret, 0);
            assert_eq!(st, before);
        }
        assert_eq!(R616FD_549A40_G384, [0x0054_B760; 7]);

        // fresh state: defaults 0x10 and 0x54B760, then successful init.
        let mut st = R616fd549a40State {
            ready_9ef370: 0,
            byte_9ef371: 0,
            byte_9ef372: 0,
            dword_9ef378: 1,
            dword_9ef37c: 2,
            dword_9ef380: 3,
            dword_9ef384: 0,
        };
        let ret = r616fd_549a40(
            &mut st,
            0x11,
            0x22,
            || 0xCAFE,
            |a, b| {
                assert_eq!((a, b), (0x11, 0x22));
                0xABC
            },
            |a, b| {
                assert_eq!((a, b), (0xABC, 0x22));
                7
            },
            |_| panic!("no error"),
        );
        assert_eq!(ret, 0);
        assert_eq!(st.ready_9ef370, 1);
        assert_eq!(st.byte_9ef371, 0x7f);
        assert_eq!(st.byte_9ef372, 0x10);
        assert_eq!(st.dword_9ef378, 0);
        assert_eq!(st.dword_9ef37c, 0);
        assert_eq!(st.dword_9ef380, 0xCAFE);
        assert_eq!(st.dword_9ef384, 0x54B760);

        // negative error path: 54933C gets the code, v4 is returned.
        let mut st = R616fd549a40State {
            ready_9ef370: 0,
            byte_9ef371: 0,
            byte_9ef372: 0,
            dword_9ef378: 0,
            dword_9ef37c: 0,
            dword_9ef380: 0,
            dword_9ef384: 0x54B760,
        };
        let mut err = None;
        let ret = r616fd_549a40(
            &mut st,
            1,
            2,
            || 0,
            |_, _| 0,
            |_, _| -5,
            |e| {
                err = Some(e);
                0
            },
        );
        assert_eq!(ret, -5);
        assert_eq!(err, Some(-5));
        assert_eq!(st.ready_9ef370, 0);
    }

    fn r616fd_vec3(bits: [u32; 3]) -> [f32; 3] {
        [
            f32::from_bits(bits[0]),
            f32::from_bits(bits[1]),
            f32::from_bits(bits[2]),
        ]
    }

    fn r616fd_dist(a: [f32; 3], b: [f32; 3]) -> f32 {
        let dx = a[0] - b[0];
        let dy = a[1] - b[1];
        let dz = a[2] - b[2];
        (dx * dx + dy * dy + dz * dz).sqrt()
    }

    #[test]
    fn r616fd_41e620_threshold_uses_dump_scale_and_distance() {
        assert_eq!(R616FD_41E620_BASE_F32, 0x4316_0000);
        assert_eq!(f32::from_bits(R616FD_41E620_BASE_F32), 150.0);
        assert_eq!(f64::from_bits(R616FD_41E620_SCALE_A_F64), 0.9);
        assert_eq!(f64::from_bits(R616FD_41E620_SCALE_B_F64), 0.6);
        assert_eq!(R616FD_41E620_7C4CFC, [0u32; 7]);
        assert_eq!(R616FD_41E620_7C4CF8, [0u32; 7]);

        let a = r616fd_vec3(R616FD_41E620_VEC_A);
        let b = r616fd_vec3(R616FD_41E620_VEC_B);
        let c = r616fd_vec3(R616FD_41E620_VEC_C);
        let d_ab = r616fd_dist(a, b);
        let d_ac = r616fd_dist(a, c);
        assert!((d_ab - 7.953561).abs() < 1e-3, "d_ab={d_ab}");
        assert!((d_ac - 4683.837).abs() < 1e-1, "d_ac={d_ac}");
        assert_eq!(r616fd_41e620(0, 0, 0, || d_ab), 1);
        assert_eq!(r616fd_41e620(0, 0, 0, || d_ac), 0);

        // strict compare: 150.0 -> 0, just below -> 1.
        assert_eq!(r616fd_41e620(0, 0, 0, || 150.0), 0);
        assert_eq!(r616fd_41e620(0, 0, 0, || 149.999), 1);
        // flag 7C4CFC only -> 150*0.9 = 135.0.
        assert_eq!(r616fd_41e620(0, 1, 0, || 135.0), 0);
        assert_eq!(r616fd_41e620(0, 1, 0, || 134.999), 1);
        // both flags -> 150*0.9*0.6 = 81.0.
        assert_eq!(r616fd_41e620(0, 1, 1, || 81.0), 0);
        assert_eq!(r616fd_41e620(0, 1, 1, || 80.999), 1);
        // a1+0x5F4 != 0 skips both multiplications.
        assert_eq!(r616fd_41e620(1, 1, 1, || 150.0), 0);
        assert_eq!(r616fd_41e620(1, 1, 1, || 149.999), 1);
    }

    #[test]
    fn r616fd_4b91d0_three_branches_match_dump_fields() {
        assert_eq!(R616FD_4B91D0_729284, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R616FD_4B91D0_821B30[0], 365);
        // The four live player dumps all take the dword_729284 != 0 branch.
        for i in 0..4 {
            let got = r616fd_4b91d0(
                R616FD_4B91D0_729284[[0, 1, 3, 4][i]],
                R616FD_4B91D0_W5E[i],
                R616FD_4B91D0_D8C[i],
                R616FD_4B91D0_D8E[i],
                R616FD_4B91D0_D94[i],
                R616FD_4B91D0_D96[i],
            );
            assert_eq!(got, R616FD_4B91D0_EXPECTED[i], "live dump {}", i);
        }
        // w5e == 1 branch: (16 + 32) - 30 = 18.
        assert_eq!(
            r616fd_4b91d0(0, 1, 0x0010_0000, 0x0020_0000, 0x0030_0000, 0x0040_0000),
            18
        );
        // fallback branch: (16 + 32) - 7 = 41.
        assert_eq!(
            r616fd_4b91d0(0, 0, 0x0010_0000, 0x0020_0000, 0x0010_0000, 0x0020_0000),
            41
        );
        // sar (not shr): 0xFFFF3C01 >> 16 == -1.
        assert_eq!((0xFFFF_3C01u32 as i32) >> 16, -1);
        assert_eq!(r616fd_4b91d0(1, 0, 0x3C01_2837, 0xFFFF_3C01, 0, 0), 15331);
    }

    #[test]
    fn r616fd_41bb30_sets_timestamp_and_cycles_state() {
        for i in 0..7 {
            let mut st = R616fd41bb30State {
                byte_5a8: 0,
                dword_5d0: 0,
                dword_5f4: 0,
            };
            let ret = r616fd_41bb30(&mut st, R616FD_41BB30_853B5C[i]);
            assert_eq!(ret, 1);
            assert_eq!(st.byte_5a8, 8);
            assert_eq!(st.dword_5d0, R616FD_41BB30_853B5C[i] + 64);
            assert_eq!(st.dword_5f4, 1);
        }
        assert_eq!(R616FD_41BB30_853B5C[0], 559);
        assert_eq!(R616FD_41BB30_853B5C[0] + 64, 623);
        let mut st = R616fd41bb30State {
            byte_5a8: 0xF3,
            dword_5d0: 0,
            dword_5f4: 1,
        };
        assert_eq!(r616fd_41bb30(&mut st, 0), 2);
        assert_eq!(st.byte_5a8, 0xFB);
        assert_eq!(st.dword_5d0, 64);
        assert_eq!(st.dword_5f4, 2);
        assert_eq!(r616fd_41bb30(&mut st, 0), 0);
        assert_eq!(r616fd_41bb30(&mut st, 0), 1);
        st.dword_5f4 = 7;
        assert_eq!(r616fd_41bb30(&mut st, 0), 0);
    }

    #[test]
    fn r616fd_5265a0_maps_index_and_stores_result() {
        assert_eq!(R616FD_5265A0_5CF0B0, [2, 2, 2, 2, 2, 0xFFFF_FFFF, 2]);
        assert_eq!(R616FD_5265A0_87F334, [0u32; 7]);
        assert_eq!(R616FD_5265A0_7C3D08[0], 100);

        let mut g = 0u32;
        let mut seen: Vec<(u32, u32, u32, u32)> = Vec::new();
        let ret = r616fd_5265a0(
            0x31,
            5,
            2,
            &mut g,
            || panic!("no prng for 0x31"),
            |a, b, c, d| {
                seen.push((a, b, c, d));
                0x99
            },
        );
        assert_eq!(ret, 0x99);
        assert_eq!(g, 0x99);
        assert_eq!(seen, vec![(2, 53, 127, 64)]);

        // a1=0x40, a2=1: (hi32 & lo32) + 64.
        let mut g = 0u32;
        let mut idx = 0u32;
        let ret = r616fd_5265a0(
            0x40,
            1,
            2,
            &mut g,
            || 0x0000_0003_0000_0005,
            |_, b, _, _| {
                idx = b;
                7
            },
        );
        assert_eq!(ret, 7);
        assert_eq!(idx, 65);
        assert_eq!(g, 7);

        // a1=0x40, a2=8: (lo32 & 1) + 72.
        let mut g = 0u32;
        let mut idx = 0u32;
        r616fd_5265a0(
            0x40,
            8,
            2,
            &mut g,
            || 1,
            |_, b, _, _| {
                idx = b;
                0
            },
        );
        assert_eq!(idx, 73);
        let mut g = 0u32;
        let mut idx = 0u32;
        r616fd_5265a0(
            0x40,
            8,
            2,
            &mut g,
            || 0,
            |_, b, _, _| {
                idx = b;
                0
            },
        );
        assert_eq!(idx, 72);

        // a1=0x40 other a2 -> a2 + 64; other a1 -> a1.
        let mut g = 0u32;
        let mut idx = 0u32;
        r616fd_5265a0(
            0x40,
            7,
            2,
            &mut g,
            || panic!(),
            |_, b, _, _| {
                idx = b;
                0
            },
        );
        assert_eq!(idx, 71);
        let mut g = 0u32;
        let mut idx = 0u32;
        r616fd_5265a0(
            0x30,
            9,
            2,
            &mut g,
            || panic!(),
            |_, b, _, _| {
                idx = b;
                0
            },
        );
        assert_eq!(idx, 0x30);
        let mut g = 0u32;
        let mut idx = 0u32;
        r616fd_5265a0(
            0x41,
            9,
            2,
            &mut g,
            || panic!(),
            |_, b, _, _| {
                idx = b;
                0
            },
        );
        assert_eq!(idx, 0x41);
        // hi32 & lo32 wrap: 0xFFFFFFFF + 64 -> 0x3F.
        let mut g = 0u32;
        let mut idx = 0u32;
        r616fd_5265a0(
            0x40,
            1,
            2,
            &mut g,
            || 0xFFFF_FFFF_FFFF_FFFF,
            |_, b, _, _| {
                idx = b;
                0
            },
        );
        assert_eq!(idx, 0x3F);
    }

    #[test]
    fn r616fd_566ee0_finds_first_free_slot_in_dump_layout() {
        assert_eq!(R616FD_566EE0_5C6240, [64u32; 7]);
        assert_eq!(R616FD_566EE0_5C6244[0], 0x1BC2_0000);
        let mut slots = vec![0u8; 64 * 32];
        slots[..8].copy_from_slice(&[1, 4, 0, 0, 0x68, 0x0E, 0, 0]);
        let events = std::cell::RefCell::new(Vec::new());
        let idx = r616fd_566ee0(
            &mut slots,
            64,
            |_| panic!("ensure"),
            || events.borrow_mut().push("enter"),
            || events.borrow_mut().push("leave"),
        );
        assert_eq!(idx, 1);
        assert_eq!(*events.borrow(), vec!["enter", "leave"]);
        assert_eq!(&slots[..8], &[1, 4, 0, 0, 0x68, 0x0E, 0, 0]);
        assert_eq!(slots[32], 1);
        assert!(slots[33..64].iter().all(|&b| b == 0));

        // All 64 slots occupied -> returns 64 and clears nothing.
        let mut full = vec![1u8; 64 * 32];
        let idx = r616fd_566ee0(&mut full, 64, |_| {}, || {}, || {});
        assert_eq!(idx, 64);
        assert!(full.iter().all(|&b| b == 1));

        // Empty table -> ensure called, then slot 0 claimed.
        let mut empty: Vec<u8> = Vec::new();
        let mut ensured = false;
        let idx = r616fd_566ee0(
            &mut empty,
            64,
            |v| {
                ensured = true;
                v.resize(64 * 32, 0);
            },
            || {},
            || {},
        );
        assert!(ensured);
        assert_eq!(idx, 0);
        assert_eq!(empty[0], 1);
        assert!(empty[1..].iter().all(|&b| b == 0));
    }

    #[test]
    fn r616fd_410510_classifies_player_state_against_dump_record() {
        assert_eq!(R616FD_410510_64F1A4[0], 0x05C3_702C);
        assert_eq!(R616FD_410510_5CCE9C, [0u32; 7]);
        let live: [(usize, u32, u32, i32, u32); 4] = [
            (0, 0x0066_6964, 1086, 7, 0x05C3_702C),
            (1, 0x0066_5E90, 1083, 6, 0x032A_702C),
            (3, 0x0066_6964, 3, 6, 0x032C_702C),
            (4, 0x0066_53BC, 1084, 6, 0x032A_702C),
        ];
        for (i, a1, idx, c5c4, base) in live {
            let mut c9c = R616FD_410510_5CCE9C[i];
            let mut c98 = R616FD_410510_5CCE98[i];
            let mut ca0 = R616FD_410510_5CCEA0[i];
            let ret = r616fd_410510(
                a1,
                idx,
                c5c4,
                base,
                |rec| {
                    assert_eq!(rec, base.wrapping_add(idx.wrapping_mul(84)));
                    (1, 1)
                },
                &mut c9c,
                &mut c98,
                &mut ca0,
            );
            assert_eq!(ret, a1);
            assert_eq!(c9c, R616FD_410510_5CCE9C[i]);
            if c5c4 >= 7 {
                assert_eq!(ca0, R616FD_410510_5CCEA0[i].wrapping_add(150));
                assert_eq!(c98, R616FD_410510_5CCE98[i]);
            } else {
                assert_eq!(c98, R616FD_410510_5CCE98[i].wrapping_add(150));
                assert_eq!(ca0, R616FD_410510_5CCEA0[i]);
            }
        }
        assert_eq!(R616FD_410510_5CCEA0[0].wrapping_add(150), 0x0000_0078);

        // first branch: 6 - f44 == c5c4 -> 5CCE9C += 150, return rec.
        let mut c9c = 0u32;
        let mut c98 = 0u32;
        let mut ca0 = 0u32;
        let ret = r616fd_410510(
            0x1111,
            0,
            6,
            0x1000,
            |rec| {
                assert_eq!(rec, 0x1000);
                (0, 0)
            },
            &mut c9c,
            &mut c98,
            &mut ca0,
        );
        assert_eq!(ret, 0x1000);
        assert_eq!((c9c, c98, ca0), (150, 0, 0));

        // second branch: f48 + 7 == c5c4 -> return f48 + 7.
        let mut c9c = 0u32;
        let mut c98 = 0u32;
        let mut ca0 = 0u32;
        let ret = r616fd_410510(
            0x1111,
            0,
            7,
            0x1000,
            |_| (1, 0),
            &mut c9c,
            &mut c98,
            &mut ca0,
        );
        assert_eq!(ret, 7);
        assert_eq!((c9c, c98, ca0), (150, 0, 0));

        // default low: c5c4 < 7 -> 5CCE98 += 150.
        let mut c9c = 0u32;
        let mut c98 = 0u32;
        let mut ca0 = 0u32;
        let ret = r616fd_410510(
            0x1111,
            0,
            6,
            0x1000,
            |_| (5, 5),
            &mut c9c,
            &mut c98,
            &mut ca0,
        );
        assert_eq!(ret, 0x1111);
        assert_eq!((c9c, c98, ca0), (0, 150, 0));
    }

    #[test]
    fn r616fd_401aa0_removes_matching_entry_and_dump_empty_count() {
        assert_eq!(
            R616FD_401AA0_Q,
            [0x005C_B860, 0x005C_B7F8, 0x005C_B860, 0x005C_B790]
        );
        for i in 0..4 {
            let mut count = 0i32;
            let mut entries = [0u32; 4];
            let ret = r616fd_401aa0(R616FD_5CCE30[[0, 1, 3, 4][i]], &mut count, &mut entries);
            assert_eq!(ret, -1);
            assert_eq!(count, 0);
            assert_eq!(entries, [0u32; 4]);
        }
        // remove middle entry: later entries shift left, last is zeroed.
        let mut count = 3i32;
        let mut entries = [10u32, 20, 30, 0];
        let ret = r616fd_401aa0(20, &mut count, &mut entries);
        assert_eq!(ret, 2);
        assert_eq!(count, 2);
        assert_eq!(entries, [10, 30, 0, 0]);
        // not found: no shift, last entry is still dropped.
        let mut count = 3i32;
        let mut entries = [10u32, 20, 30, 0];
        let ret = r616fd_401aa0(99, &mut count, &mut entries);
        assert_eq!(ret, 2);
        assert_eq!(entries, [10, 20, 0, 0]);
        // remove first entry.
        let mut count = 4i32;
        let mut entries = [7u32, 8, 9, 10];
        let ret = r616fd_401aa0(7, &mut count, &mut entries);
        assert_eq!(ret, 3);
        assert_eq!(entries, [8, 9, 10, 0]);
    }

    #[test]
    fn r616fd_4e1340_selects_dump_rows() {
        assert_eq!(R616FD_4E1340_TABLE1[0], 19716);
        assert_eq!(R616FD_4E1340_TABLE1[4], 536_885_508);
        assert_eq!(R616FD_4E1340_TABLE2[0], 1_191_191_044);
        assert_eq!(R616FD_4E1340_TABLE2[19], 19716);
        assert_eq!(R616FD_4E1340_TABLE2[37], 973_088_516);

        let mut calls: Vec<(u32, u32, u32, usize)> = Vec::new();
        let mut push = |a: u32, row: &[u32], b: u32| {
            calls.push((a, row[0], b, row.len()));
        };
        r616fd_4e1340(
            1,
            0,
            &R616FD_4E1340_TABLE1,
            &R616FD_4E1340_TABLE2,
            |a, row, b| push(a, row, b),
        );
        r616fd_4e1340(
            1,
            1,
            &R616FD_4E1340_TABLE1,
            &R616FD_4E1340_TABLE2,
            |a, row, b| push(a, row, b),
        );
        r616fd_4e1340(
            1,
            2,
            &R616FD_4E1340_TABLE1,
            &R616FD_4E1340_TABLE2,
            |a, row, b| push(a, row, b),
        );
        r616fd_4e1340(
            2,
            5,
            &R616FD_4E1340_TABLE1,
            &R616FD_4E1340_TABLE2,
            |a, row, b| push(a, row, b),
        );
        assert_eq!(
            calls,
            vec![
                (1, 1_191_191_044, 0, 19),
                (1, 19716, 1, 19),
                (1, 1_191_191_044, 2, 19),
                (2, 19716, 0, 19),
            ]
        );
    }

    #[test]
    fn r616fd_432480_averages_low_three_bytes_of_dump_words() {
        assert_eq!(R616FD_432480_655B9C, [135, 135, 135, 135, 135, 0, 135]);
        assert_eq!(R616FD_432480_RECORD0_COUNT, 399);
        let mut px = R616FD_432480_RECORD0_PIXELS;
        let n = r616fd_432480(px.len() as u32, &mut px);
        assert_eq!(n, 4);
        assert_eq!(px, [0xFF58_5858; 4]);
        let mut px = R616FD_432480_RECORD1_PIXELS;
        r616fd_432480(4, &mut px);
        assert_eq!(px, [0xFFED_EDED; 4]);
        let mut px = R616FD_432480_RECORD4_PIXELS;
        r616fd_432480(4, &mut px);
        assert_eq!(px, [0xFF65_6565, 0xFF8E_8E8E, 0xFF8E_8E8E, 0xFF58_5858]);
        let mut one = [0xFFFF_FFFFu32];
        r616fd_432480(1, &mut one);
        assert_eq!(one, [0xFFFF_FFFF]);
        assert_eq!(r616fd_432480(0, &mut []), 0);
    }

    #[test]
    fn r616fd_52c8f0_appends_to_doubly_linked_list_tail() {
        assert_eq!(R616FD_52C8F0_58F4F0[0], 0x778E_00C0);
        assert_eq!(R616FD_52C8F0_58F5D0[0], 0x778D_E8C0);
        assert_eq!(R616FD_52C8F0_58F4F0[5], 0x77B8_00C0);
        let mut list = R616fd52c8f0List {
            crit_4: 0x00B4_0F60,
            head_4c: 0,
            field_50: 0,
            tail_54: 0,
        };
        let mut nodes = vec![
            R616fd52c8f0Node {
                d0: 0,
                d1: 0,
                d2: 0,
                d3: 0
            };
            2
        ];
        let events: std::cell::RefCell<Vec<(&str, u32)>> = std::cell::RefCell::new(Vec::new());
        r616fd_52c8f0(
            &mut list,
            &mut nodes,
            1,
            |c| events.borrow_mut().push(("enter", c)),
            |c| events.borrow_mut().push(("leave", c)),
        );
        assert_eq!(list.head_4c, 1);
        assert_eq!(list.field_50, 1);
        assert_eq!(list.tail_54, 1);
        assert_eq!(
            nodes[0],
            R616fd52c8f0Node {
                d0: 0,
                d1: 1,
                d2: 0,
                d3: 0
            }
        );
        assert_eq!(
            *events.borrow(),
            vec![("enter", 0x00B4_0F60), ("leave", 0x00B4_0F60)]
        );

        r616fd_52c8f0(&mut list, &mut nodes, 2, |_| {}, |_| {});
        assert_eq!(list.head_4c, 1);
        assert_eq!(list.field_50, 1);
        assert_eq!(list.tail_54, 2);
        assert_eq!(nodes[1].d2, 1);
        assert_eq!(nodes[0].d3, 2);
        assert_eq!(nodes[1].d1, 1);
        assert_eq!(nodes[1].d3, 0);
    }
}
