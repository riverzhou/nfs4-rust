//! Round 617 Batch FE -- dump-numeric alignment of 14 functions (142-151 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! The dump globals/tables quoted in the tests were read through the same kit.
//! No image or perceptual metric is used.

#![allow(dead_code)]

/// Dump order used by every `R617FE_*` per-dump array.
pub const R617FE_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R617FE_NAMES: [&str; 14] = [
    "sub_5487C0",
    "sub_4F15A0",
    "sub_54A560",
    "sub_564590",
    "sub_52C850",
    "sub_554240",
    "sub_427670",
    "sub_491DC0",
    "sub_491E60",
    "sub_4727E0",
    "sub_522FF0",
    "sub_4A6950",
    "sub_489D20",
    "sub_4F24A0",
];

pub const R617FE_EAS: [u32; 14] = [
    0x005487C0, 0x004F15A0, 0x0054A560, 0x00564590, 0x0052C850, 0x00554240, 0x00427670, 0x00491DC0,
    0x00491E60, 0x004727E0, 0x00522FF0, 0x004A6950, 0x00489D20, 0x004F24A0,
];

pub const R617FE_SIZES: [u16; 14] = [
    142, 143, 143, 144, 145, 145, 146, 146, 146, 147, 148, 149, 150, 151,
];

pub const R617FE_CODE_SHA256: [&str; 14] = [
    "508fcfe7e350829bfe6ec31e023cfc8b258245027097b67ff38fbfb20c0753a6",
    "4c4e82171d501ce3aafe67529de6f84ee79289b3a90c880012ce512e519aec18",
    "6b530a9c91bcfad90e756fdb34d72890a6c58cda9e93c9ef9efb30f1afa8ee36",
    "92a8f46c84d0cf71dd6d9fabf9df24aacc4d7a0f1530336968c6aa9bc98e568f",
    "74fbadb875598e9680e49ef0f1d1fdbe73444c457696ae67e6f03d7aff33aea5",
    "e8a3bf867aa58741f4d828c1c4ef2fa9eb9f191853a195f5fde3db21b0cf5b24",
    "22f98fdded6ae77fccba881bb2c1768b2392296ab70d60ca8dcb86a4178343d6",
    "dbc11253630ba2c92fed4e1e5eaf6604aeb8c6ab79c356367ada7b283ee1fe55",
    "ed62902b36ff851c257ddcb6cc8404e2406f12a80140ecdfac612f497f3dcca5",
    "e3a0c14e624069f3b8339a54586dd94f8d4f0709489fce722b5efcfbe1887e0b",
    "3b69067372756e7c5e5e5eeabbfe9c8c5f73661e47334b4ee0d0d8f2b17651a4",
    "f30e16085c429e424a6f6c1be5d1dad993232b56460b0d7183aa2550fcb6ab94",
    "d801c712a3874de96d3644687439128678f8a034bd0fac78441c73dbafe79242",
    "928d59978ba25b24f4b61607c444143309b27f255f412585e2fa4ad81455961b",
];

pub const R617FE_CODE_FNV64: [u64; 14] = [
    0xCD432F856AB86CDC,
    0xE1615E627A3B9FA3,
    0xE8D8A0E68827C24E,
    0x3848A11A776864C6,
    0x7F535724B3FAF22C,
    0x145D4023D7EFD724,
    0xAAD80FC584E12108,
    0x13807D99A1FA22AA,
    0x929848C1B838EDEA,
    0xAAB1C57C3EDDCB7D,
    0xD9BF78AA84D1B0D3,
    0x6528D55A145BDC27,
    0x5C9BCCCE8886C426,
    0x3525CE4DFD75AB36,
];

pub const R617FE_CODE: [&[u8]; 14] = [
    &[
        0x53, 0x51, 0x52, 0xA3, 0x0C, 0x6D, 0x9E, 0x00, 0x85, 0xC0, 0x74, 0x0A, 0x8B, 0x15, 0x30,
        0x6D, 0x9E, 0x00, 0x85, 0xD2, 0x74, 0x1E, 0x83, 0x3D, 0x0C, 0x6D, 0x9E, 0x00, 0x00, 0x75,
        0x11, 0x8B, 0x1D, 0x30, 0x6D, 0x9E, 0x00, 0x85, 0xDB, 0x75, 0x41, 0x8D, 0x80, 0x00, 0x00,
        0x00, 0x00, 0x90, 0x5A, 0x59, 0x5B, 0xC3, 0x68, 0x14, 0x6D, 0x9E, 0x00, 0xB9, 0xFF, 0xFF,
        0xFF, 0xFF, 0xBB, 0x03, 0x00, 0x00, 0x00, 0xB8, 0x70, 0x87, 0x54, 0x00, 0xE8, 0x93, 0xDD,
        0xFF, 0xFF, 0x83, 0x3D, 0x30, 0x6D, 0x9E, 0x00, 0x00, 0x75, 0xDA, 0x31, 0xC0, 0xE8, 0x73,
        0xDF, 0xFF, 0xFF, 0x83, 0x3D, 0x30, 0x6D, 0x9E, 0x00, 0x00, 0x74, 0xF0, 0x5A, 0x59, 0x5B,
        0xC3, 0x89, 0xD8, 0xE8, 0xAF, 0xE1, 0xFF, 0xFF, 0x83, 0x3D, 0x30, 0x6D, 0x9E, 0x00, 0x00,
        0x74, 0xB6, 0x31, 0xC0, 0xE8, 0x4F, 0xDF, 0xFF, 0xFF, 0x83, 0x3D, 0x30, 0x6D, 0x9E, 0x00,
        0x00, 0x75, 0xF0, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0xC7, 0x05, 0x18, 0x65, 0x82,
        0x00, 0x03, 0x00, 0x00, 0x00, 0xC7, 0x05, 0x1C, 0x65, 0x82, 0x00, 0x02, 0x00, 0x00, 0x00,
        0xBB, 0x01, 0x00, 0x00, 0x00, 0xBE, 0x04, 0x00, 0x00, 0x00, 0xB4, 0x01, 0x31, 0xFF, 0x31,
        0xD2, 0x89, 0x1D, 0x40, 0x4D, 0x7C, 0x00, 0x89, 0x35, 0xEC, 0x4B, 0x7C, 0x00, 0x89, 0x3D,
        0x00, 0x3E, 0x82, 0x00, 0x88, 0x25, 0x44, 0x65, 0x82, 0x00, 0x66, 0x89, 0x15, 0x6C, 0x65,
        0x82, 0x00, 0x89, 0x5D, 0xFC, 0xEB, 0x06, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x83, 0x7D,
        0xFC, 0x08, 0x7D, 0x0F, 0x8B, 0x45, 0xFC, 0x66, 0xC7, 0x04, 0x45, 0x6C, 0x65, 0x82, 0x00,
        0xFF, 0xFF, 0xEB, 0xE5, 0xBB, 0x01, 0x00, 0x00, 0x00, 0xE8, 0x29, 0x18, 0x00, 0x00, 0x89,
        0x1D, 0xD4, 0x44, 0x82, 0x00, 0xE8, 0x9E, 0xA3, 0x00, 0x00, 0xE8, 0xA9, 0x54, 0x02, 0x00,
        0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x89, 0xD1, 0xC7, 0x42, 0x08, 0x00, 0x00, 0x00, 0x00, 0xC7, 0x42, 0x04, 0x00, 0x00,
        0x00, 0x00, 0xC7, 0x02, 0x00, 0x00, 0x00, 0x00, 0x80, 0x3D, 0x70, 0xF3, 0x9E, 0x00, 0x00,
        0x75, 0x07, 0xB8, 0xF6, 0xFF, 0xFF, 0xFF, 0x59, 0xC3, 0xE8, 0x38, 0xF7, 0xFF, 0xFF, 0x89,
        0xC2, 0x85, 0xC0, 0x74, 0x56, 0xE8, 0x6D, 0x13, 0x00, 0x00, 0x0F, 0xBE, 0x42, 0x16, 0x89,
        0x01, 0x80, 0x7A, 0x16, 0x00, 0x74, 0x3C, 0x8B, 0x02, 0x8B, 0x40, 0x04, 0x89, 0x41, 0x04,
        0x66, 0x83, 0x7A, 0x1C, 0x00, 0x74, 0x2D, 0x53, 0x8B, 0x42, 0x0C, 0xE8, 0xDD, 0xBB, 0x01,
        0x00, 0x89, 0xC3, 0xC1, 0xE0, 0x02, 0x29, 0xD8, 0xC1, 0xE0, 0x03, 0x01, 0xD8, 0xC1, 0xE0,
        0x03, 0x89, 0xC3, 0xC1, 0xE0, 0x02, 0x01, 0xD8, 0x31, 0xDB, 0x66, 0x8B, 0x5A, 0x1C, 0x31,
        0xD2, 0xF7, 0xF3, 0x89, 0x41, 0x08, 0x5B, 0xE8, 0x38, 0x13, 0x00, 0x00, 0x31, 0xC0, 0x59,
        0xC3, 0xB8, 0xF8, 0xFF, 0xFF, 0xFF, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x55, 0x89, 0xC3, 0x31, 0xC0, 0xE8, 0x42, 0x22, 0xFE, 0xFF, 0x85,
        0xC0, 0x75, 0x4E, 0xBE, 0x01, 0x00, 0x00, 0x00, 0x83, 0x3D, 0x10, 0x62, 0x5C, 0x00, 0x00,
        0x75, 0x0A, 0xE8, 0xFB, 0x23, 0xFE, 0xFF, 0xA3, 0x10, 0x62, 0x5C, 0x00, 0x83, 0x3D, 0x48,
        0x03, 0x9F, 0x00, 0x00, 0x74, 0x3F, 0x85, 0xF6, 0x74, 0x0F, 0x57, 0x8B, 0x3D, 0x24, 0x3A,
        0x5C, 0x00, 0x57, 0xFF, 0x15, 0xF0, 0xF4, 0x58, 0x00, 0x5F, 0x31, 0xED, 0x89, 0xD8, 0x89,
        0x2D, 0x08, 0x62, 0x5C, 0x00, 0xFF, 0x15, 0x48, 0x03, 0x9F, 0x00, 0x85, 0xF6, 0x75, 0x0A,
        0x5D, 0x5E, 0x5A, 0x59, 0x5B, 0xC3, 0x31, 0xF6, 0xEB, 0xB3, 0xA1, 0x24, 0x3A, 0x5C, 0x00,
        0x50, 0xFF, 0x15, 0xD0, 0xF5, 0x58, 0x00, 0xEB, 0xE8, 0xBB, 0x01, 0x00, 0x00, 0x00, 0x8B,
        0x15, 0x10, 0x62, 0x5C, 0x00, 0x31, 0xC0, 0x89, 0x1D, 0x08, 0x62, 0x5C, 0x00, 0xE8, 0xB6,
        0x23, 0xFE, 0xFF, 0x5D, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x31, 0xD2,
        0x89, 0x55, 0xFC, 0x8B, 0x45, 0xF4, 0x8B, 0x48, 0x04, 0x51, 0xFF, 0x15, 0xF0, 0xF4, 0x58,
        0x00, 0x8B, 0x45, 0xF4, 0x8B, 0x58, 0x58, 0x85, 0xDB, 0x75, 0x05, 0x89, 0x5D, 0xF8, 0xEB,
        0x4B, 0x8B, 0x45, 0xF4, 0x8B, 0x40, 0x58, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x8B, 0x50,
        0x0C, 0x8B, 0x45, 0xF4, 0x8B, 0x3D, 0x18, 0x8B, 0x89, 0x00, 0x89, 0x50, 0x58, 0x81, 0xC7,
        0x00, 0x01, 0x00, 0x00, 0x89, 0x3D, 0x18, 0x8B, 0x89, 0x00, 0x75, 0x0A, 0xC7, 0x05, 0x18,
        0x8B, 0x89, 0x00, 0x00, 0x01, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0x8B, 0x08, 0x8B, 0x15, 0x18,
        0x8B, 0x89, 0x00, 0x81, 0xE1, 0xFF, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0x09, 0xD1, 0x89,
        0x08, 0x8B, 0x45, 0xF4, 0x8B, 0x48, 0x04, 0x51, 0xFF, 0x15, 0xD0, 0xF5, 0x58, 0x00, 0x8B,
        0x45, 0xF8, 0x89, 0xEC, 0x5D, 0x5F, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x56, 0x57, 0x83, 0xEC, 0x04, 0x89, 0xC6, 0x89, 0x14, 0x24, 0x89, 0xDF, 0x89, 0xCA, 0xA1,
        0x10, 0x95, 0x9E, 0x00, 0x83, 0xC0, 0x1C, 0xE8, 0x75, 0x9D, 0x01, 0x00, 0x89, 0xC1, 0x85,
        0xC0, 0x75, 0x06, 0x83, 0xC4, 0x04, 0x5F, 0x5E, 0xC3, 0xA1, 0x18, 0x45, 0x5C, 0x00, 0x89,
        0x41, 0x04, 0x40, 0x8B, 0x1D, 0x10, 0x95, 0x9E, 0x00, 0xA3, 0x18, 0x45, 0x5C, 0x00, 0x8B,
        0x43, 0x0C, 0xC7, 0x41, 0x20, 0x03, 0x00, 0x00, 0x00, 0xC7, 0x41, 0x18, 0x00, 0x00, 0x00,
        0x00, 0xC7, 0x41, 0x1C, 0x00, 0x00, 0x00, 0x00, 0x01, 0xF0, 0x89, 0x51, 0x24, 0x89, 0x41,
        0x0C, 0x8B, 0x04, 0x24, 0x89, 0x41, 0x08, 0xA1, 0x98, 0x39, 0x5C, 0x00, 0x89, 0xCA, 0x89,
        0x41, 0x14, 0x8D, 0x43, 0x70, 0x89, 0x79, 0x10, 0xE8, 0x7A, 0x9C, 0x01, 0x00, 0x8B, 0x15,
        0x10, 0x95, 0x9E, 0x00, 0x8B, 0x12, 0xB8, 0x14, 0x95, 0x9E, 0x00, 0xE8, 0x08, 0x27, 0xFF,
        0xFF, 0x8B, 0x41, 0x04, 0x83, 0xC4, 0x04, 0x5F, 0x5E, 0xC3,
    ],
    &[
        0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xEC, 0x89, 0x55, 0xF0, 0x89, 0x5D,
        0xF4, 0x89, 0x4D, 0xF8, 0x83, 0x3D, 0xE4, 0x4B, 0x7C, 0x00, 0x00, 0x75, 0x07, 0xB8, 0xF9,
        0x15, 0x00, 0x00, 0xEB, 0x05, 0xB8, 0x10, 0x27, 0x00, 0x00, 0x8B, 0x4D, 0xF8, 0x29, 0xC8,
        0x89, 0xC2, 0xC1, 0xE0, 0x07, 0x29, 0xD0, 0x8B, 0x1D, 0xE4, 0x4B, 0x7C, 0x00, 0x89, 0xC2,
        0x85, 0xDB, 0x75, 0x07, 0xB9, 0xF9, 0x15, 0x00, 0x00, 0xEB, 0x05, 0xB9, 0x10, 0x27, 0x00,
        0x00, 0x89, 0xD0, 0xC1, 0xFA, 0x1F, 0xF7, 0xF9, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00,
        0x7D, 0x05, 0x31, 0xFF, 0x89, 0x7D, 0xFC, 0x8B, 0x45, 0xEC, 0xE8, 0xC7, 0x71, 0x00, 0x00,
        0x85, 0xC0, 0x75, 0x0F, 0x8B, 0x45, 0xEC, 0x31, 0xD2, 0xE8, 0x39, 0x75, 0x00, 0x00, 0x89,
        0xEC, 0x5D, 0x5F, 0xC3, 0x8B, 0x4D, 0xF0, 0x8B, 0x5D, 0xF4, 0x8B, 0x55, 0xFC, 0x8B, 0x45,
        0xEC, 0xE8, 0xE3, 0x76, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5F, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x66,
        0x8B, 0x40, 0x18, 0x89, 0x45, 0xFC, 0xEB, 0x06, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x0F,
        0xBF, 0x55, 0xFC, 0x8D, 0x04, 0xD5, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1, 0xE0, 0x02,
        0x29, 0xD0, 0x83, 0x3C, 0xC5, 0x34, 0xDB, 0x68, 0x00, 0x00, 0x74, 0x53, 0x0F, 0xBF, 0x55,
        0xFC, 0x8D, 0x04, 0xD5, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1, 0xE0, 0x02, 0x29, 0xD0,
        0x83, 0x3C, 0xC5, 0x6C, 0xDB, 0x68, 0x00, 0x00, 0x74, 0xC2, 0x0F, 0xBF, 0x55, 0xFC, 0x8D,
        0x0C, 0xD5, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD1, 0xC1, 0xE1, 0x02, 0x29, 0xD1, 0xC1, 0xE1,
        0x03, 0x0F, 0xBF, 0x55, 0xFC, 0x8D, 0x04, 0xD5, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1,
        0xE0, 0x02, 0x29, 0xD0, 0xC1, 0xE0, 0x03, 0x05, 0x34, 0xDB, 0x68, 0x00, 0xFF, 0x91, 0x6C,
        0xDB, 0x68, 0x00, 0xEB, 0x8B, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x66,
        0x8B, 0x40, 0x18, 0x89, 0x45, 0xFC, 0xEB, 0x06, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x0F,
        0xBF, 0x55, 0xFC, 0x8D, 0x04, 0xD5, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1, 0xE0, 0x02,
        0x29, 0xD0, 0x83, 0x3C, 0xC5, 0x34, 0xDB, 0x68, 0x00, 0x00, 0x74, 0x53, 0x0F, 0xBF, 0x55,
        0xFC, 0x8D, 0x04, 0xD5, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1, 0xE0, 0x02, 0x29, 0xD0,
        0x83, 0x3C, 0xC5, 0x74, 0xDB, 0x68, 0x00, 0x00, 0x74, 0xC2, 0x0F, 0xBF, 0x55, 0xFC, 0x8D,
        0x0C, 0xD5, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD1, 0xC1, 0xE1, 0x02, 0x29, 0xD1, 0xC1, 0xE1,
        0x03, 0x0F, 0xBF, 0x55, 0xFC, 0x8D, 0x04, 0xD5, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1,
        0xE0, 0x02, 0x29, 0xD0, 0xC1, 0xE0, 0x03, 0x05, 0x34, 0xDB, 0x68, 0x00, 0xFF, 0x91, 0x74,
        0xDB, 0x68, 0x00, 0xEB, 0x8B, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8,
        0x8B, 0x45, 0xF4, 0xE8, 0xF9, 0x0C, 0x00, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xF8, 0xC6,
        0x00, 0x00, 0x8B, 0x55, 0xF8, 0x8B, 0x45, 0xF4, 0xE8, 0x85, 0xFE, 0xFF, 0xFF, 0x8B, 0x45,
        0xF8, 0xE8, 0x2D, 0xDD, 0x02, 0x00, 0x8B, 0x45, 0xF4, 0xE8, 0x65, 0xFF, 0xFF, 0xFF, 0x8B,
        0x7D, 0xF8, 0x89, 0xC6, 0x57, 0x2B, 0xC9, 0x49, 0xB0, 0x00, 0xF2, 0xAE, 0x4F, 0x8A, 0x06,
        0x88, 0x07, 0x3C, 0x00, 0x74, 0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02, 0x88, 0x47, 0x01,
        0x83, 0xC7, 0x02, 0x3C, 0x00, 0x75, 0xE8, 0x5F, 0x8B, 0x7D, 0xF8, 0xBE, 0xE5, 0x44, 0x59,
        0x00, 0x57, 0x2B, 0xC9, 0x49, 0xB0, 0x00, 0xF2, 0xAE, 0x4F, 0x8A, 0x06, 0x88, 0x07, 0x3C,
        0x00, 0x74, 0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02, 0x88, 0x47, 0x01, 0x83, 0xC7, 0x02,
        0x3C, 0x00, 0x75, 0xE8, 0x5F, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x59, 0xC3,
    ],
    &[
        0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x83, 0x3D, 0xC8, 0x87, 0x82,
        0x00, 0x00, 0x0F, 0x85, 0x73, 0x00, 0x00, 0x00, 0xD9, 0x45, 0x20, 0xD8, 0x05, 0xB0, 0xFA,
        0x86, 0x00, 0xD8, 0x0D, 0x7E, 0xED, 0x59, 0x00, 0x83, 0xEC, 0x04, 0xDB, 0x1C, 0x24, 0x58,
        0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x7D, 0x04, 0x31, 0xC0, 0xEB, 0x13, 0x81, 0x7D,
        0xFC, 0x9F, 0x0F, 0x00, 0x00, 0x7E, 0x07, 0xB8, 0x9F, 0x0F, 0x00, 0x00, 0xEB, 0x03, 0x8B,
        0x45, 0xFC, 0x89, 0x45, 0xFC, 0x8D, 0x7D, 0xEC, 0x8D, 0x75, 0x18, 0xA5, 0xA5, 0x8B, 0x75,
        0xF0, 0x8B, 0x7D, 0xEC, 0x56, 0x8B, 0x45, 0xFC, 0x57, 0x8B, 0x14, 0xC5, 0xB8, 0x02, 0x87,
        0x00, 0x52, 0x8B, 0x0C, 0xC5, 0xB4, 0x02, 0x87, 0x00, 0x51, 0x8D, 0x75, 0xF4, 0xE8, 0x45,
        0xDA, 0xFE, 0xFF, 0x8B, 0x45, 0xFC, 0x8D, 0x75, 0xF4, 0x8D, 0x3C, 0xC5, 0xB4, 0x02, 0x87,
        0x00, 0xA5, 0xA5, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0xC2, 0x0C, 0x00,
    ],
    &[
        0x53, 0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0xB9,
        0x10, 0x00, 0x00, 0x00, 0xBA, 0x00, 0x01, 0x00, 0x00, 0x89, 0xCB, 0x89, 0xD0, 0xE8, 0xFF,
        0xAF, 0x0A, 0x00, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xE8, 0xC4, 0x60, 0x0A, 0x00, 0x80,
        0x3D, 0x8C, 0x44, 0x5C, 0x00, 0x08, 0x75, 0x07, 0xB8, 0xFF, 0x00, 0x00, 0x00, 0xEB, 0x02,
        0x31, 0xC0, 0xE8, 0xFD, 0xAF, 0x0A, 0x00, 0x83, 0x3D, 0x6C, 0x14, 0x74, 0x00, 0x00, 0x74,
        0x22, 0x8B, 0x15, 0xE4, 0x4C, 0x7C, 0x00, 0xC1, 0xE2, 0x04, 0x8B, 0x45, 0xF4, 0x8B, 0x94,
        0x82, 0xF8, 0x8A, 0x5B, 0x00, 0xA1, 0x6C, 0x14, 0x74, 0x00, 0xE8, 0xA7, 0x65, 0x0A, 0x00,
        0xE8, 0x92, 0xB1, 0x0A, 0x00, 0xE8, 0x6D, 0x60, 0x0A, 0x00, 0x8B, 0x55, 0xF0, 0x8B, 0x45,
        0xF8, 0x8B, 0x40, 0x20, 0xE8, 0x8F, 0xE6, 0x08, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xF8,
        0xE8, 0x64, 0xB4, 0x0A, 0x00, 0x8B, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xEC, 0x89, 0x55, 0xF0, 0x8B,
        0x45, 0xEC, 0x8B, 0x40, 0x0A, 0xC1, 0xF8, 0x10, 0x3B, 0x45, 0xF0, 0x0F, 0x8F, 0x6B, 0x00,
        0x00, 0x00, 0x8B, 0x55, 0xEC, 0x8B, 0x52, 0x56, 0xC1, 0xFA, 0x10, 0x01, 0xD0, 0x3B, 0x45,
        0xF0, 0x7C, 0x5B, 0x8B, 0x45, 0xEC, 0x8B, 0x80, 0xD8, 0x00, 0x00, 0x00, 0x89, 0x45, 0xF4,
        0x31, 0xDB, 0x89, 0x5D, 0xF8, 0x8B, 0x45, 0xEC, 0x8B, 0x40, 0x0A, 0xC1, 0xF8, 0x10, 0x89,
        0x45, 0xFC, 0x83, 0x7D, 0xF4, 0x00, 0x74, 0x38, 0x8B, 0x45, 0xF0, 0x3B, 0x45, 0xFC, 0x7E,
        0x16, 0x8B, 0x45, 0xF4, 0x8B, 0x55, 0xFC, 0x8B, 0x48, 0x10, 0x8D, 0x04, 0x0A, 0x3B, 0x45,
        0xF0, 0x7E, 0x05, 0x8B, 0x45, 0xF8, 0xEB, 0x1F, 0x8B, 0x45, 0xF4, 0x8B, 0x40, 0x10, 0x40,
        0x01, 0x45, 0xFC, 0x8B, 0x45, 0xF4, 0x8B, 0x00, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF8, 0xFF,
        0x45, 0xF8, 0xEB, 0xC2, 0xB8, 0xFF, 0xFF, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xFC,
        0x0F, 0xBF, 0x45, 0xFC, 0xC1, 0xE0, 0x04, 0x89, 0xC2, 0xC1, 0xE0, 0x03, 0x29, 0xD0, 0xBA,
        0x40, 0x61, 0x82, 0x00, 0x01, 0xC2, 0x89, 0x55, 0xF8, 0xA1, 0x7C, 0x39, 0x5C, 0x00, 0x89,
        0xC2, 0xC1, 0xFA, 0x1F, 0xC1, 0xE2, 0x02, 0x1B, 0xC2, 0xC1, 0xF8, 0x02, 0x8B, 0x55, 0xF8,
        0x66, 0x89, 0x42, 0x2E, 0x8B, 0x55, 0xF8, 0x66, 0x8B, 0x52, 0x2E, 0x8B, 0x45, 0xF8, 0x66,
        0x89, 0x50, 0x30, 0x8B, 0x45, 0xF8, 0x66, 0x8B, 0x50, 0x30, 0x8B, 0x45, 0xF8, 0x66, 0x89,
        0x50, 0x32, 0x8B, 0x75, 0xF4, 0x8B, 0x7D, 0xF8, 0xB9, 0x14, 0x00, 0x00, 0x00, 0x83, 0xC7,
        0x38, 0x57, 0x89, 0xC8, 0xC1, 0xE9, 0x02, 0xF2, 0xA5, 0x8A, 0xC8, 0x80, 0xE1, 0x03, 0xF2,
        0xA4, 0x5F, 0x83, 0x3D, 0x1C, 0x65, 0x82, 0x00, 0x02, 0x75, 0x0A, 0x8B, 0x45, 0xF8, 0xC7,
        0x40, 0x28, 0x01, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x59,
        0xC3,
    ],
];

pub const R617FE_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[
        (72, 0x005465A0),
        (88, 0x00546790),
        (108, 0x005469E0),
        (124, 0x00546790),
    ],
    &[(114, 0x004F2E40), (125, 0x004FB9C0), (130, 0x00516AD0)],
    &[
        (39, 0x00549CC4),
        (50, 0x0054B904),
        (86, 0x00566198),
        (127, 0x0054B91C),
    ],
    &[(9, 0x005467E0), (32, 0x005469B0), (133, 0x005469D0)],
    &[],
    &[(22, 0x0056DFD0), (113, 0x0056DF30), (131, 0x005469D0)],
    &[(100, 0x0042E8A0), (114, 0x0042EC20), (136, 0x0042EDE0)],
    &[],
    &[],
    &[
        (18, 0x004734F0),
        (38, 0x00472690),
        (46, 0x004A0540),
        (54, 0x00472780),
    ],
    &[(118, 0x00510AB0)],
    &[
        (28, 0x00551970),
        (39, 0x0054CA40),
        (62, 0x00551990),
        (100, 0x0054CF60),
        (105, 0x00551B50),
        (110, 0x0054CA30),
        (124, 0x00535060),
        (135, 0x00551E40),
    ],
    &[],
    &[],
];

// ---- dump scalars (order: R617FE_DUMPS) ----
pub const R617FE_DUMP_9E6D0C: [u32; 7] = [
    0x005490F0, 0x005490F0, 0x005490F0, 0x005490F0, 0x005490F0, 0x005490F0, 0x005490F0,
];
pub const R617FE_DUMP_9E6D30: [u32; 7] = [3496, 3340, 3340, 3340, 3340, 3296, 3376];
pub const R617FE_DUMP_9E6D14: [u32; 7] = [3480, 3328, 3328, 3328, 3328, 3284, 3364];
pub const R617FE_DUMP_826518: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R617FE_DUMP_7C4D40: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R617FE_DUMP_7C4BEC: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R617FE_DUMP_823E00: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R617FE_DUMP_8244D4: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R617FE_DUMP_826544: [u8; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R617FE_DUMP_9EF370: [u8; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R617FE_DUMP_5C6210: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R617FE_DUMP_5C6208: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R617FE_DUMP_9F0348: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R617FE_DUMP_898B18: [u32; 7] = [2304, 2304, 2304, 2304, 2304, 2048, 2304];
pub const R617FE_DUMP_9E9510: [u32; 7] = [
    0x052EE0B0, 0x0295E0B0, 0x02A0E0B0, 0x0297E0B0, 0x0295E0B0, 0x0295E0B0, 0x028DE0B0,
];
pub const R617FE_DUMP_5C4518: [u32; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R617FE_DUMP_5C3998: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R617FE_DUMP_7C4BE4: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R617FE_DUMP_8287C8: [u32; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R617FE_DUMP_86FAB0_BITS: [u32; 7] = [
    0x40C00000, 0x40C00000, 0x40C00000, 0x40C00000, 0x40C00000, 0x00000000, 0x40C00000,
];
pub const R617FE_DUMP_59ED7E_BITS: [u32; 7] = [
    0x41000000, 0x41000000, 0x41000000, 0x41000000, 0x41000000, 0x41000000, 0x41000000,
];
pub const R617FE_DUMP_5C448C: [u8; 7] = [16, 16, 16, 16, 16, 16, 16];
pub const R617FE_DUMP_74146C: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R617FE_DUMP_7C4CE4: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R617FE_DUMP_5C397C: [i32; 7] = [128, 128, 128, 128, 128, 128, 128];
pub const R617FE_DUMP_82651C: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R617FE_DUMP_9E9510_00: [u32; 7] = [
    0x00000BA0, 0x00000B04, 0x00000B04, 0x00000B04, 0x00000B04, 0x00000ACC, 0x00000AD4,
];
pub const R617FE_DUMP_9E9510_0C: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R617FE_DUMP_54A560_SLOT0: [(i8, u32, u16, u32, u32); 7] = [
    (1, 0x100, 22050, 177008, 8027),
    (1, 0x100, 22050, 177556, 8052),
    (1, 0x100, 22050, 177092, 8031),
    (1, 0x100, 22050, 178796, 8108),
    (1, 0x100, 22050, 178364, 8089),
    (2, 0x100, 22050, 174560, 7916),
    (1, 0x100, 22050, 175668, 7966),
];
pub const R617FE_DUMP_491D_ROWS: [(u32, u32, u32); 25] = [
    (0x4, 0x0, 0x0),
    (0x6, 0x0, 0x0),
    (0x6, 0x0, 0x0),
    (0x6, 0x0, 0x0),
    (0x6, 0x0, 0x0),
    (0x6, 0x0, 0x0),
    (0x6, 0x0, 0x0),
    (0x6, 0x0, 0x0),
    (0x6, 0x0, 0x0),
    (0x6, 0x0, 0x0),
    (0x6, 0x0, 0x0),
    (0x6, 0x0, 0x0),
    (0x6, 0x0, 0x0),
    (0x0, 0x493F60, 0x493D90),
    (0x6, 0x0, 0x0),
    (0x6, 0x0, 0x0),
    (0x14, 0x4BCB30, 0x4BCB50),
    (0x14, 0x4BCB30, 0x4BCB50),
    (0x14, 0x4BCB30, 0x4BCB50),
    (0x14, 0x4BCB30, 0x4BCB50),
    (0x14, 0x4BCB30, 0x4BCB50),
    (0x6, 0x0, 0x0),
    (0x6, 0x0, 0x0),
    (0x4, 0x0, 0x0),
    (0x0, 0x0, 0x0),
];
pub const R617FE_DUMP_5B8AF8_ROW0: [u32; 16] = [
    0x00597F38, 0x00597F3D, 0x00597F42, 0x00597F47, 0x00597F4C, 0x00597F51, 0x00597F56, 0x00597F5B,
    0x00597F60, 0x00597F65, 0x00597F6A, 0x00597F6F, 0x00597F74, 0x00597F79, 0x00597F7E, 0x00597F83,
];
pub const R617FE_DUMP_68A094_0: u32 = 0x052EF880;

// ===========================================================================
// Shared helper
// ===========================================================================

/// Decode the `call rel32` target at `off` in a dumped body.
pub fn r617fe_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let end = off.checked_add(5)?;
    if code.get(off..end)?.first() != Some(&0xE8) {
        return None;
    }
    let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
    Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
}

// ===========================================================================
// 0x005487C0 -- 142 B: audio worker thread start/stop.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R617fe5487c0State {
    pub callback_9e6d0c: u32,
    pub handle_9e6d30: u32,
    pub thread_9e6d14: u32,
}

/// `sub_5487C0` @ 0x005487C0 (eax = callback).
///
/// Store the callback into `dword_9E6D0C`.  If it is non-null while the thread
/// handle `dword_9E6D30` is zero, start the worker with
/// `sub_5465A0(sub_548770, 0, 3, &dword_9E6D14)` and sleep (`sub_546790(0)`)
/// until the handle becomes non-null.  Otherwise, when the callback is null
/// and the handle is non-null, signal it with `sub_5469E0(handle)` and sleep
/// until it clears.  With no transition the input callback is returned as-is.
pub fn r617fe_5487c0(
    st: &mut R617fe5487c0State,
    callback: u32,
    mut start_thread: impl FnMut(&mut R617fe5487c0State) -> u32,
    mut sleep: impl FnMut(&mut R617fe5487c0State) -> u32,
    mut set_event: impl FnMut(&mut R617fe5487c0State) -> u32,
) -> u32 {
    st.callback_9e6d0c = callback;
    if callback != 0 && st.handle_9e6d30 == 0 {
        let mut r = start_thread(st);
        while st.handle_9e6d30 == 0 {
            r = sleep(st);
        }
        return r;
    }
    if st.callback_9e6d0c == 0 && st.handle_9e6d30 != 0 {
        let mut r = set_event(st);
        while st.handle_9e6d30 != 0 {
            r = sleep(st);
        }
        return r;
    }
    callback
}

// ===========================================================================
// 0x004F15A0 -- 143 B: reset/initialise a block of renderer globals.
// ===========================================================================

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R617fe4f15a0Globals {
    pub d_826518: u32,
    pub d_82651c: u32,
    pub d_7c4d40: u32,
    pub d_7c4bec: u32,
    pub d_823e00: u32,
    pub b_826544: u8,
    pub w_82656c: [u16; 8], // 0x82656C + 2*i, i = 0..7
    pub d_8244d4: u32,
}

impl R617fe4f15a0Globals {
    pub fn from_dump_zeros() -> Self {
        Self {
            d_826518: 0,
            d_82651c: 0,
            d_7c4d40: 0,
            d_7c4bec: 0,
            d_823e00: 0,
            b_826544: 0,
            w_82656c: [0; 8],
            d_8244d4: 0,
        }
    }
}

/// `sub_4F15A0` @ 0x004F15A0.
///
/// Writes 0x826518=3, 0x82651C=2, 0x7C4D40=1, 0x7C4BEC=4, 0x823E00=0,
/// byte 0x826544=1, word 0x82656C=0 and words 0x82656E..0x82657A = 0xFFFF.
/// Then calls 4F2E40, writes 0x8244D4=1, calls 4FB9C0 and 516AD0 and returns
/// the last callee's eax.
pub fn r617fe_4f15a0(
    g: &mut R617fe4f15a0Globals,
    mut call_4f2e40: impl FnMut(&mut R617fe4f15a0Globals) -> u32,
    mut call_4fb9c0: impl FnMut(&mut R617fe4f15a0Globals) -> u32,
    mut call_516ad0: impl FnMut(&mut R617fe4f15a0Globals) -> u32,
) -> u32 {
    g.d_826518 = 3;
    g.d_82651c = 2;
    g.d_7c4d40 = 1;
    g.d_7c4bec = 4;
    g.d_823e00 = 0;
    g.b_826544 = 1;
    g.w_82656c[0] = 0;
    for w in g.w_82656c.iter_mut().skip(1) {
        *w = 0xFFFF;
    }
    call_4f2e40(g);
    g.d_8244d4 = 1;
    call_4fb9c0(g);
    call_516ad0(g)
}

// ===========================================================================
// 0x0054A560 -- 143 B: sample a mixer slot's state into a 3-dword result.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R617fe54a560Entry {
    pub flag_16: i8,
    pub sub_ptr_4: u32,
    pub ticks_1c: u16,
    pub time_index_0c: u32,
}

/// `sub_54A560` @ 0x0054A560 (eax = a1, edx = a2, ecx = a3).
///
/// Zero the 3-dword output, return -10 when byte 0x9EF370 is 0, return -8
/// when `sub_549CC4(a1)` is null.  Otherwise lock (`sub_54B904`), copy the
/// signed byte at entry+0x16 into out[0]; when non-zero copy `[entry[0]+4]`
/// into out[1]; when the u16 at entry+0x1C is non-zero compute
/// `1000 * sub_566198(entry[0xC]) / u16(entry[0x1C])` into out[2], then
/// unlock (`sub_54B91C`) and return 0.
pub fn r617fe_54a560(
    a1: u32,
    out: &mut [u32; 3],
    enabled_9ef370: u8,
    lookup_549cc4: impl FnOnce(u32) -> Option<R617fe54a560Entry>,
    time_566198: impl FnOnce(u32) -> u32,
    mut lock_54b904: impl FnMut(),
    mut unlock_54b91c: impl FnMut(),
) -> i32 {
    out.fill(0);
    if enabled_9ef370 == 0 {
        return -10;
    }
    let e = match lookup_549cc4(a1) {
        Some(e) => e,
        None => return -8,
    };
    lock_54b904();
    out[0] = e.flag_16 as i32 as u32;
    if e.flag_16 != 0 {
        out[1] = e.sub_ptr_4;
        if e.ticks_1c != 0 {
            let numer = (time_566198(e.time_index_0c) as i32).wrapping_mul(1000) as u32;
            out[2] = numer / e.ticks_1c as u32;
        }
    }
    unlock_54b91c();
    0
}

// ===========================================================================
// 0x00564590 -- 144 B: run or defer a global callback under a critical section.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R617fe564590State {
    pub g_5c6210: u32,
    pub g_5c6208: u32,
    pub cb_9f0348: u32,
    pub cs_5c3a24: u32,
}

/// `sub_564590` @ 0x00564590 (eax = argument forwarded to the callback).
///
/// `v0 = !sub_5467E0(0)` (not the main thread).  Lazily create the event in
/// 0x5C6210 via `sub_5469B0`.  With a callback at 0x9F0348: optionally take
/// critical section 0x5C3A24, clear 0x5C6208, invoke the callback with eax,
/// optionally leave the section.  Without a callback: set 0x5C6208=1 and
/// call `sub_5469D0` (SetEvent on the handle in 0x5C6210).
pub fn r617fe_564590(
    st: &mut R617fe564590State,
    arg_eax: u32,
    not_main_thread: bool,
    mut create_event_5469b0: impl FnMut() -> u32,
    mut invoke_callback: impl FnMut(u32) -> u32,
    mut enter_cs: impl FnMut(u32),
    mut leave_cs: impl FnMut(u32),
    mut notify_5469d0: impl FnMut() -> u32,
) {
    if st.g_5c6210 == 0 {
        st.g_5c6210 = create_event_5469b0();
    }
    if st.cb_9f0348 != 0 {
        if not_main_thread {
            enter_cs(st.cs_5c3a24);
        }
        st.g_5c6208 = 0;
        invoke_callback(arg_eax);
        if not_main_thread {
            leave_cs(st.cs_5c3a24);
        }
    } else {
        st.g_5c6208 = 1;
        notify_5469d0();
    }
}

// ===========================================================================
// 0x0052C850 -- 145 B: pop one node from a critical-section-protected list.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R617fe52c850Node {
    pub dword0: u32,
    pub next: Option<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R617fe52c850State {
    pub counter_898b18: u32,
    pub head_58: Option<usize>,
    pub nodes: Vec<R617fe52c850Node>,
}

/// `sub_52C850` @ 0x0052C850 (eax = a1).
///
/// Lock `[a1+4]`; if `[a1+0x58]` is null return null.  Otherwise pop the head
/// node (`[a1+0x58] = node[3]`), add 256 to 0x898B18 (wrap 0 -> 256), OR the
/// low byte of node[0] with the new counter, unlock, and return the node.
pub fn r617fe_52c850(st: &mut R617fe52c850State, mut lock_unlock: impl FnMut(bool)) -> Option<u32> {
    lock_unlock(true);
    let result = match st.head_58 {
        None => None,
        Some(idx) => {
            st.head_58 = st.nodes[idx].next;
            let new_counter = st.counter_898b18.wrapping_add(256);
            st.counter_898b18 = if new_counter == 0 { 256 } else { new_counter };
            let v = (st.nodes[idx].dword0 & 0xFF) | st.counter_898b18;
            st.nodes[idx].dword0 = v;
            Some(v)
        }
    };
    lock_unlock(false);
    result
}

// ===========================================================================
// 0x00554240 -- 145 B: allocate and link a 40-byte node into a global list.
// ===========================================================================

/// `sub_554240` @ 0x00554240 (eax = a1, edx = a2, ecx = a4, ebx = a3).
///
/// Allocate from pool `[0x9E9510]+0x1C` with `sub_56DFD0`.  On success fill
/// node[1]=0x5C4518 (post-increment), node[8]=3, node[6]=node[7]=0,
/// node[3]=a1+[0x9E9510+0xC], node[2]=a2, node[5]=0x5C3998, node[4]=a3,
/// node[9]=ecx; link into `[0x9E9510]+0x70` via `sub_56DF30`, notify
/// `sub_5469D0` with eax=0x9E9514 and edx=[0x9E9510], return node[1].
pub fn r617fe_554240(
    a1: u32,
    a2: u32,
    a3: u32,
    a4_ecx: u32,
    g_9e9510: u32,
    g_9e9510_c: u32,
    g_9e9510_first: u32,
    g_5c4518: &mut u32,
    g_5c3998: u32,
    g_9e9514: u32,
    mut alloc_56dfd0: impl FnMut(u32) -> Option<[u32; 10]>,
    mut link_56df30: impl FnMut(u32, &[u32; 10]),
    mut notify_5469d0: impl FnMut(u32, u32),
) -> u32 {
    let mut n = match alloc_56dfd0(g_9e9510.wrapping_add(0x1C)) {
        Some(n) => n,
        None => return 0,
    };
    let id = *g_5c4518;
    n[1] = id;
    *g_5c4518 = id.wrapping_add(1);
    n[8] = 3;
    n[6] = 0;
    n[7] = 0;
    n[3] = a1.wrapping_add(g_9e9510_c);
    n[2] = a2;
    n[5] = g_5c3998;
    n[4] = a3;
    n[9] = a4_ecx;
    link_56df30(g_9e9510.wrapping_add(0x70), &n);
    notify_5469d0(g_9e9514, g_9e9510_first);
    n[1]
}

// ===========================================================================
// 0x00427670 -- 146 B: scale a 0..denominator value to 0..127 and dispatch.
// ===========================================================================

/// `sub_427670` @ 0x00427670 (eax = a1, edx = a2).
///
/// denom = 10000 when 0x7C4BE4 != 0 else 5625; v7 = 127*(denom-a1)/denom
/// (signed division, clamped to >= 0).  If `sub_42E8A0(a1)` != 0 return
/// `sub_42EDE0(a1, a2, v7, ...)`, else `sub_42EC20(a1, 0)`.
pub fn r617fe_427670(
    a1: i32,
    a2: i32,
    g_7c4be4: u32,
    mut query_42e8a0: impl FnMut(i32) -> u32,
    mut active_42ede0: impl FnMut(i32, i32, i32) -> i32,
    mut idle_42ec20: impl FnMut(i32) -> i32,
) -> i32 {
    let denom: i32 = if g_7c4be4 != 0 { 10000 } else { 5625 };
    let v3 = 127i32.wrapping_mul(denom.wrapping_sub(a1));
    let mut v7 = v3 / denom;
    if v7 < 0 {
        v7 = 0;
    }
    if query_42e8a0(a1) != 0 {
        active_42ede0(a1, a2, v7)
    } else {
        idle_42ec20(a1)
    }
}

// ===========================================================================
// 0x00491DC0 / 0x00491E60 -- 146 B: walk a 280-byte-stride table.
// ===========================================================================

/// Shared loop: start at `start_word`, probe table field at offset 0 via
/// `f0_at`, stop (returning 35*i) at the first zero, otherwise call the
/// callback column via `cb_at` when non-zero and advance i (16-bit wrap).
pub fn r617fe_491d_common(
    a1: u32,
    start_word: i16,
    mut f0_at: impl FnMut(i32) -> u32,
    mut cb_at: impl FnMut(i32) -> u32,
    mut invoke: impl FnMut(u32, u32),
) -> i32 {
    let mut i = start_word;
    loop {
        let idx = i as i32;
        if f0_at(idx) == 0 {
            return 35i32.wrapping_mul(idx);
        }
        let cb = cb_at(idx);
        if cb != 0 {
            invoke(cb, a1);
        }
        i = i.wrapping_add(1);
    }
}

/// `sub_491DC0` @ 0x00491DC0: callback column at table base 0x68DB34 + 0x38.
pub fn r617fe_491dc0(
    a1: u32,
    start_word: i16,
    f0_at: impl FnMut(i32) -> u32,
    cb38_at: impl FnMut(i32) -> u32,
    invoke: impl FnMut(u32, u32),
) -> i32 {
    r617fe_491d_common(a1, start_word, f0_at, cb38_at, invoke)
}

/// `sub_491E60` @ 0x00491E60: callback column at table base 0x68DB34 + 0x40.
pub fn r617fe_491e60(
    a1: u32,
    start_word: i16,
    f0_at: impl FnMut(i32) -> u32,
    cb40_at: impl FnMut(i32) -> u32,
    invoke: impl FnMut(u32, u32),
) -> i32 {
    r617fe_491d_common(a1, start_word, f0_at, cb40_at, invoke)
}

// ===========================================================================
// 0x004727E0 -- 147 B: build a car file name into a caller buffer.
// ===========================================================================

pub const R617FE_4727E0_FINAL_SUFFIX: &[u8] = b".VIV"; // dump 0x5944E5
pub const R617FE_4727E0_CAR: &[u8] = b"car"; // dump 0x5944D8/0x5944DC/0x5944E0
pub const R617FE_4727E0_SLASH: &[u8] = b"\\"; // dump 0x597A87

/// `sub_4727E0` @ 0x004727E0 (eax = a1, edx = a2 buffer).
///
/// Call `sub_4734F0(a1)` (result unused), set `*a2 = 0`, call
/// `sub_472690(a1, a2)` (base name), append `\` via `sub_4A0540(a2)`, append
/// the string from `sub_472780(a1)` (a dumped "car" for all three branches),
/// then append the constant ".VIV" at 0x5944E5.  The byte-pair copies are
/// plain NUL-terminated `strcat`s; the returned AL is the final NUL (0).
pub fn r617fe_4727e0(
    a1: u32,
    out: &mut Vec<u8>,
    mut resolve_4734f0: impl FnMut(u32) -> u32,
    mut fill_base_472690: impl FnMut(u32, &mut Vec<u8>),
    mut append_slash_4a0540: impl FnMut(&mut Vec<u8>),
    mut suffix_472780: impl FnMut(u32) -> &'static [u8],
) -> u8 {
    let _ = resolve_4734f0(a1);
    out.clear();
    fill_base_472690(a1, out);
    append_slash_4a0540(out);
    let s = suffix_472780(a1);
    for &b in s {
        if b == 0 {
            return 0;
        }
        out.push(b);
    }
    out.extend_from_slice(R617FE_4727E0_FINAL_SUFFIX);
    0
}

// ===========================================================================
// 0x00522FF0 -- 148 B: sample a 4000-entry table and store the result.
// ===========================================================================

/// x87 `fistp` with the default round-to-nearest-even control word; an
/// out-of-range/NaN conversion produces the integer indefinite 0x80000000.
pub fn r617fe_fistp(v: f32) -> i32 {
    let r = v.round_ties_even();
    if r >= -2_147_483_648.0 && r < 2_147_483_648.0 {
        r as i32
    } else {
        i32::MIN
    }
}

/// `sub_522FF0` @ 0x00522FF0 (stdcall args a1, a2, f32 a3).
///
/// No-op when 0x8287C8 != 0.  Else idx = clamp((int)((a3 + 0x86FAB0) *
/// 0x59ED7E), 0, 3999), call `sub_510AB0(&v, table[idx].lo, table[idx].hi,
/// a1, a2)` and store the 8-byte result back into table[idx].
pub fn r617fe_522ff0(
    a1: u32,
    a2: u32,
    a3: f32,
    g_8287c8: u32,
    g_86fab0: f32,
    g_59ed7e: f32,
    table: &mut [[u32; 2]; 4000],
    mut sample_510ab0: impl FnMut(u32, u32, u32, u32) -> [u32; 2],
) -> Option<usize> {
    if g_8287c8 != 0 {
        return None;
    }
    let v5 = r617fe_fistp((a3 + g_86fab0) * g_59ed7e);
    let idx = v5.clamp(0, 3999) as usize;
    let lo = table[idx][0];
    let hi = table[idx][1];
    table[idx] = sample_510ab0(lo, hi, a1, a2);
    Some(idx)
}

/// `sub_510AB0` @ 0x00510AB0 (a1 result in esi): the 8-byte selector that
/// 522FF0 passes to `sub_510AB0`.  With a non-zero table lo: keep lo and use
/// a1 when non-zero else table hi; with zero table lo: use (a1, a2).
pub fn r617fe_510ab0(table_lo: u32, table_hi: u32, a1: u32, a2: u32) -> [u32; 2] {
    if table_lo != 0 {
        if a1 != 0 {
            [table_lo, a1]
        } else {
            [table_lo, table_hi]
        }
    } else {
        [a1, a2]
    }
}

// ===========================================================================
// 0x004A6950 -- 149 B: track selection / rendering pipeline call sequence.
// ===========================================================================

/// `sub_4A6950` @ 0x004A6950 (eax = a1, edx = a2).
///
/// h = sub_551970(0x100, 0x100, 0x10, 0x10); sub_54CA40(h);
/// sub_551990(byte[0x5C448C] == 8 ? 0xFF : 0); if 0x74146C != 0:
/// sub_54CF60(0x74146C, table[0x5B8AF8 + 4*((0x7C4CE4<<4)+a2)]); sub_551B50();
/// sub_54CA30(); r = sub_535060([h+0x20], a1); sub_551E40(h); return r.
pub fn r617fe_4a6950(
    a1: u32,
    a2: u32,
    g_5c448c: u8,
    g_74146c: u32,
    g_7c4ce4: u32,
    table_5b8af8: &[u32],
    mut f_551970: impl FnMut(u32, u32, u32, u32) -> u32,
    mut f_54ca40: impl FnMut(u32),
    mut f_551990: impl FnMut(u32),
    mut f_54cf60: impl FnMut(u32, u32),
    mut f_551b50: impl FnMut(),
    mut f_54ca30: impl FnMut(),
    mut f_535060: impl FnMut(u32, u32) -> i32,
    mut f_551e40: impl FnMut(u32),
) -> i32 {
    let h = f_551970(0x100, 0x100, 0x10, 0x10);
    f_54ca40(h);
    f_551990(if g_5c448c == 8 { 0xFF } else { 0 });
    if g_74146c != 0 {
        let index = (g_7c4ce4 as usize) * 16 + a2 as usize;
        f_54cf60(g_74146c, table_5b8af8[index]);
        f_551b50();
    }
    f_54ca30();
    let r = f_535060(h, a1);
    f_551e40(h);
    r
}

// ===========================================================================
// 0x00489D20 -- 150 B: map a coordinate to an entry in a linked span list.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R617fe489d20Node {
    pub next: Option<usize>,
    pub span_10: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R617fe489d20Obj {
    pub dword_0a: u32,
    pub dword_56: u32,
    pub list_0xd8: Option<usize>,
    pub nodes: Vec<R617fe489d20Node>,
}

/// `sub_489D20` @ 0x00489D20 (eax = a1, edx = a2).
///
/// base = sar16([a1+0x0A]); if base <= a2 <= base + sar16([a1+0x56]), walk
/// the list at [a1+0xD8]; entry k matches when a2 > cursor and
/// cursor + node[4] > a2 (strict), advancing cursor by node[4]+1 and k by 1;
/// otherwise return -1.
pub fn r617fe_489d20(obj: &R617fe489d20Obj, a2: i32) -> i32 {
    let base = (obj.dword_0a as i32) >> 16;
    let range = (obj.dword_56 as i32) >> 16;
    if base <= a2 && base.wrapping_add(range) >= a2 {
        let mut cur = obj.list_0xd8;
        let mut k = 0i32;
        let mut v7 = base;
        while let Some(idx) = cur {
            let node = &obj.nodes[idx];
            let len = node.span_10 as i32;
            if a2 > v7 && v7.wrapping_add(len) > a2 {
                return k;
            }
            v7 = v7.wrapping_add(len).wrapping_add(1);
            cur = node.next;
            k += 1;
        }
    }
    -1
}

// ===========================================================================
// 0x004F24A0 -- 151 B: fill one 112-byte renderer record from a 20-byte blob.
// ===========================================================================

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R617fe4f24a0Globals {
    pub d_5c397c: i32,
    pub d_82651c: u32,
    pub records: [[u8; 112]; 8],
}

impl R617fe4f24a0Globals {
    pub fn from_dump() -> Self {
        Self {
            d_5c397c: 128,
            d_82651c: 0,
            records: [[0u8; 112]; 8],
        }
    }
}

/// `sub_4F24A0` @ 0x004F24A0 (eax = a1 source, dx = a2 index).
///
/// rec = 0x826140 + 112*a2; rec.u16[0x2E] = rec.u16[0x30] = rec.u16[0x32]
/// = (0x5C397C / 4) (signed, truncating); copy 20 bytes to rec+0x38; when
/// 0x82651C == 2 set rec.dword[0x28] = 1; return rec.
pub fn r617fe_4f24a0(g: &mut R617fe4f24a0Globals, a1: &[u8; 20], a2: i16) -> usize {
    let idx = a2 as i32 as usize;
    let t = (g.d_5c397c / 4) as u16;
    let flag = g.d_82651c == 2;
    let rec = &mut g.records[idx];
    rec[0x2E..0x30].copy_from_slice(&t.to_le_bytes());
    rec[0x30..0x32].copy_from_slice(&t.to_le_bytes());
    rec[0x32..0x34].copy_from_slice(&t.to_le_bytes());
    rec[0x38..0x4C].copy_from_slice(a1);
    if flag {
        rec[0x28..0x2C].copy_from_slice(&1u32.to_le_bytes());
    }
    idx
}

mod tests {
    use super::*;

    fn r617fe_fnv64(data: &[u8]) -> u64 {
        let mut h = 0xCBF2_9CE4_8422_2325u64;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    #[test]
    fn r617fe_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(R617FE_NAMES.len(), 14);
        assert_eq!(R617FE_EAS.len(), 14);
        assert_eq!(R617FE_SIZES.len(), 14);
        assert_eq!(R617FE_CODE_SHA256.len(), 14);
        assert_eq!(R617FE_CODE_FNV64.len(), 14);
        assert_eq!(R617FE_CODE.len(), 14);
        assert_eq!(R617FE_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R617FE_CODE[i].len(),
                R617FE_SIZES[i] as usize,
                "{}",
                R617FE_NAMES[i]
            );
            assert_eq!(
                r617fe_fnv64(R617FE_CODE[i]),
                R617FE_CODE_FNV64[i],
                "{}",
                R617FE_NAMES[i]
            );
            assert_eq!(R617FE_CODE_SHA256[i].len(), 64);
            for &(off, target) in R617FE_DIRECT_CALLS[i] {
                assert_eq!(
                    r617fe_call_target(R617FE_CODE[i], R617FE_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R617FE_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 33);
        assert_eq!(R617FE_EAS[0], 0x0054_87C0);
        assert_eq!(R617FE_EAS[13], 0x004F_24A0);
        assert_eq!(R617FE_SIZES[0], 142);
        assert_eq!(R617FE_SIZES[13], 151);
        // Immediates pinned in the dumped bodies.
        assert_eq!(&R617FE_CODE[0][3..8], &[0xA3, 0x0C, 0x6D, 0x9E, 0x00]);
        assert_eq!(&R617FE_CODE[0][0x34..0x39], &[0x68, 0x14, 0x6D, 0x9E, 0x00]);
        assert_eq!(&R617FE_CODE[0][0x43..0x48], &[0xB8, 0x70, 0x87, 0x54, 0x00]);
        assert_eq!(
            &R617FE_CODE[1][0x0A..0x14],
            &[0xC7, 0x05, 0x18, 0x65, 0x82, 0x00, 0x03, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R617FE_CODE[1][0x14..0x1E],
            &[0xC7, 0x05, 0x1C, 0x65, 0x82, 0x00, 0x02, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R617FE_CODE[1][0x46..0x4D],
            &[0x66, 0x89, 0x15, 0x6C, 0x65, 0x82, 0x00]
        );
        assert_eq!(
            &R617FE_CODE[2][0x17..0x1E],
            &[0x80, 0x3D, 0x70, 0xF3, 0x9E, 0x00, 0x00]
        );
        assert_eq!(&R617FE_CODE[2][0x20..0x25], &[0xB8, 0xF6, 0xFF, 0xFF, 0xFF]);
        assert_eq!(&R617FE_CODE[2][0x37..0x3B], &[0x0F, 0xBE, 0x42, 0x16]);
        assert_eq!(&R617FE_CODE[2][0x73..0x77], &[0x66, 0x8B, 0x5A, 0x1C]);
        assert_eq!(&R617FE_CODE[2][0x88..0x8D], &[0xB8, 0xF8, 0xFF, 0xFF, 0xFF]);
        assert_eq!(&R617FE_CODE[3][9..14], &[0xE8, 0x42, 0x22, 0xFE, 0xFF]);
        assert_eq!(
            &R617FE_CODE[3][0x17..0x1E],
            &[0x83, 0x3D, 0x10, 0x62, 0x5C, 0x00, 0x00]
        );
        assert_eq!(
            &R617FE_CODE[3][0x2A..0x31],
            &[0x83, 0x3D, 0x48, 0x03, 0x9F, 0x00, 0x00]
        );
        assert_eq!(
            &R617FE_CODE[3][0x50..0x56],
            &[0xFF, 0x15, 0x48, 0x03, 0x9F, 0x00]
        );
        assert_eq!(&R617FE_CODE[4][0x22..0x25], &[0x8B, 0x58, 0x58]);
        assert_eq!(
            &R617FE_CODE[4][0x40..0x46],
            &[0x8B, 0x3D, 0x18, 0x8B, 0x89, 0x00]
        );
        assert_eq!(
            &R617FE_CODE[4][0x49..0x4F],
            &[0x81, 0xC7, 0x00, 0x01, 0x00, 0x00]
        );
        assert_eq!(
            &R617FE_CODE[4][0x57..0x61],
            &[0xC7, 0x05, 0x18, 0x8B, 0x89, 0x00, 0x00, 0x01, 0x00, 0x00]
        );
        assert_eq!(
            &R617FE_CODE[4][0x6C..0x72],
            &[0x81, 0xE1, 0xFF, 0x00, 0x00, 0x00]
        );
        assert_eq!(&R617FE_CODE[5][0x13..0x16], &[0x83, 0xC0, 0x1C]);
        assert_eq!(&R617FE_CODE[5][0x27..0x2C], &[0xA1, 0x18, 0x45, 0x5C, 0x00]);
        assert_eq!(
            &R617FE_CODE[5][0x3E..0x45],
            &[0xC7, 0x41, 0x20, 0x03, 0x00, 0x00, 0x00]
        );
        assert_eq!(&R617FE_CODE[5][0x61..0x66], &[0xA1, 0x98, 0x39, 0x5C, 0x00]);
        assert_eq!(&R617FE_CODE[5][0x6B..0x6E], &[0x8D, 0x43, 0x70]);
        assert_eq!(
            &R617FE_CODE[6][0x13..0x1A],
            &[0x83, 0x3D, 0xE4, 0x4B, 0x7C, 0x00, 0x00]
        );
        assert_eq!(&R617FE_CODE[6][0x1C..0x21], &[0xB8, 0xF9, 0x15, 0x00, 0x00]);
        assert_eq!(&R617FE_CODE[6][0x23..0x28], &[0xB8, 0x10, 0x27, 0x00, 0x00]);
        assert_eq!(&R617FE_CODE[6][0x2F..0x32], &[0xC1, 0xE0, 0x07]);
        assert_eq!(&R617FE_CODE[6][0x40..0x45], &[0xB9, 0xF9, 0x15, 0x00, 0x00]);
        assert_eq!(&R617FE_CODE[6][0x47..0x4C], &[0xB9, 0x10, 0x27, 0x00, 0x00]);
        assert_eq!(&R617FE_CODE[6][0x4E..0x51], &[0xC1, 0xFA, 0x1F]);
        assert_eq!(&R617FE_CODE[7][0x0E..0x12], &[0x66, 0x8B, 0x40, 0x18]);
        assert_eq!(
            &R617FE_CODE[7][0x2F..0x37],
            &[0x83, 0x3C, 0xC5, 0x34, 0xDB, 0x68, 0x00, 0x00]
        );
        assert_eq!(
            &R617FE_CODE[7][0x84..0x8A],
            &[0xFF, 0x91, 0x6C, 0xDB, 0x68, 0x00]
        );
        assert_eq!(&R617FE_CODE[8][0x0E..0x12], &[0x66, 0x8B, 0x40, 0x18]);
        assert_eq!(
            &R617FE_CODE[8][0x2F..0x37],
            &[0x83, 0x3C, 0xC5, 0x34, 0xDB, 0x68, 0x00, 0x00]
        );
        assert_eq!(
            &R617FE_CODE[8][0x84..0x8A],
            &[0xFF, 0x91, 0x74, 0xDB, 0x68, 0x00]
        );
        assert_eq!(&R617FE_CODE[9][0x1D..0x20], &[0xC6, 0x00, 0x00]);
        assert_eq!(&R617FE_CODE[9][0x46..0x48], &[0xF2, 0xAE]);
        assert_eq!(&R617FE_CODE[9][0x65..0x6A], &[0xBE, 0xE5, 0x44, 0x59, 0x00]);
        assert_eq!(
            &R617FE_CODE[10][0x0A..0x11],
            &[0x83, 0x3D, 0xC8, 0x87, 0x82, 0x00, 0x00]
        );
        assert_eq!(&R617FE_CODE[10][0x17..0x1A], &[0xD9, 0x45, 0x20]);
        assert_eq!(
            &R617FE_CODE[10][0x1A..0x20],
            &[0xD8, 0x05, 0xB0, 0xFA, 0x86, 0x00]
        );
        assert_eq!(
            &R617FE_CODE[10][0x20..0x26],
            &[0xD8, 0x0D, 0x7E, 0xED, 0x59, 0x00]
        );
        assert_eq!(&R617FE_CODE[10][0x29..0x2C], &[0xDB, 0x1C, 0x24]);
        assert_eq!(
            &R617FE_CODE[10][0x3A..0x41],
            &[0x81, 0x7D, 0xFC, 0x9F, 0x0F, 0x00, 0x00]
        );
        assert_eq!(
            &R617FE_CODE[10][0x43..0x48],
            &[0xB8, 0x9F, 0x0F, 0x00, 0x00]
        );
        assert_eq!(
            &R617FE_CODE[10][0x63..0x6A],
            &[0x8B, 0x14, 0xC5, 0xB8, 0x02, 0x87, 0x00]
        );
        assert_eq!(
            &R617FE_CODE[11][0x0E..0x13],
            &[0xB9, 0x10, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R617FE_CODE[11][0x13..0x18],
            &[0xBA, 0x00, 0x01, 0x00, 0x00]
        );
        assert_eq!(
            &R617FE_CODE[11][0x2C..0x33],
            &[0x80, 0x3D, 0x8C, 0x44, 0x5C, 0x00, 0x08]
        );
        assert_eq!(
            &R617FE_CODE[11][0x43..0x4A],
            &[0x83, 0x3D, 0x6C, 0x14, 0x74, 0x00, 0x00]
        );
        assert_eq!(&R617FE_CODE[11][0x52..0x55], &[0xC1, 0xE2, 0x04]);
        assert_eq!(
            &R617FE_CODE[11][0x58..0x5F],
            &[0x8B, 0x94, 0x82, 0xF8, 0x8A, 0x5B, 0x00]
        );
        assert_eq!(&R617FE_CODE[12][0x11..0x14], &[0x8B, 0x40, 0x0A]);
        assert_eq!(&R617FE_CODE[12][0x14..0x17], &[0xC1, 0xF8, 0x10]);
        assert_eq!(&R617FE_CODE[12][0x23..0x26], &[0x8B, 0x52, 0x56]);
        assert_eq!(
            &R617FE_CODE[12][0x33..0x39],
            &[0x8B, 0x80, 0xD8, 0x00, 0x00, 0x00]
        );
        assert_eq!(&R617FE_CODE[12][0x61..0x64], &[0x8B, 0x48, 0x10]);
        assert_eq!(
            &R617FE_CODE[12][0x8B..0x90],
            &[0xB8, 0xFF, 0xFF, 0xFF, 0xFF]
        );
        assert_eq!(&R617FE_CODE[13][0x0F..0x13], &[0x0F, 0xBF, 0x45, 0xFC]);
        assert_eq!(&R617FE_CODE[13][0x13..0x16], &[0xC1, 0xE0, 0x04]);
        assert_eq!(&R617FE_CODE[13][0x18..0x1B], &[0xC1, 0xE0, 0x03]);
        assert_eq!(&R617FE_CODE[13][0x1B..0x1D], &[0x29, 0xD0]);
        assert_eq!(
            &R617FE_CODE[13][0x1D..0x22],
            &[0xBA, 0x40, 0x61, 0x82, 0x00]
        );
        assert_eq!(
            &R617FE_CODE[13][0x27..0x2C],
            &[0xA1, 0x7C, 0x39, 0x5C, 0x00]
        );
        assert_eq!(&R617FE_CODE[13][0x3C..0x40], &[0x66, 0x89, 0x42, 0x2E]);
        assert_eq!(&R617FE_CODE[13][0x4A..0x4E], &[0x66, 0x89, 0x50, 0x30]);
        assert_eq!(&R617FE_CODE[13][0x58..0x5C], &[0x66, 0x89, 0x50, 0x32]);
        assert_eq!(
            &R617FE_CODE[13][0x62..0x67],
            &[0xB9, 0x14, 0x00, 0x00, 0x00]
        );
        assert_eq!(&R617FE_CODE[13][0x67..0x6A], &[0x83, 0xC7, 0x38]);
        assert_eq!(
            &R617FE_CODE[13][0x7A..0x81],
            &[0x83, 0x3D, 0x1C, 0x65, 0x82, 0x00, 0x02]
        );
        assert_eq!(
            &R617FE_CODE[13][0x86..0x8D],
            &[0xC7, 0x40, 0x28, 0x01, 0x00, 0x00, 0x00]
        );
    }

    #[test]
    fn r617fe_5487c0_dump_running_state_and_transitions() {
        assert_eq!(R617FE_DUMP_9E6D0C, [0x005490F0; 7]);
        assert_eq!(R617FE_DUMP_9E6D30[0], 3496);
        assert_eq!(R617FE_DUMP_9E6D14[0], 3480);
        for i in 0..7 {
            let mut st = R617fe5487c0State {
                callback_9e6d0c: R617FE_DUMP_9E6D0C[i],
                handle_9e6d30: R617FE_DUMP_9E6D30[i],
                thread_9e6d14: R617FE_DUMP_9E6D14[i],
            };
            let r = r617fe_5487c0(
                &mut st,
                R617FE_DUMP_9E6D0C[i],
                |_| panic!("start must not run in dumped running state"),
                |_| panic!("sleep must not run"),
                |_| panic!("set_event must not run"),
            );
            assert_eq!(r, R617FE_DUMP_9E6D0C[i]);
            assert_eq!(st.handle_9e6d30, R617FE_DUMP_9E6D30[i]);
        }
        // start transition: callback set while handle is zero
        let mut st = R617fe5487c0State {
            callback_9e6d0c: 0,
            handle_9e6d30: 0,
            thread_9e6d14: 0,
        };
        let mut started = 0;
        let mut slept = 0;
        let r = r617fe_5487c0(
            &mut st,
            0x005490F0,
            |s| {
                started += 1;
                s.handle_9e6d30 = 0x1111;
                0x77
            },
            |_| {
                slept += 1;
                0
            },
            |_| panic!("set_event must not run on start"),
        );
        assert_eq!(r, 0x77);
        assert_eq!(started, 1);
        assert_eq!(slept, 0);
        assert_eq!(st.callback_9e6d0c, 0x005490F0);
        assert_eq!(st.handle_9e6d30, 0x1111);
        // stop transition: set_event, then sleep clears the handle
        let mut st = R617fe5487c0State {
            callback_9e6d0c: 0x005490F0,
            handle_9e6d30: 0x1234,
            thread_9e6d14: 0,
        };
        let mut events = 0;
        let mut sleeps = 0;
        let r = r617fe_5487c0(
            &mut st,
            0,
            |_| panic!("start must not run on stop"),
            |s| {
                sleeps += 1;
                s.handle_9e6d30 = 0;
                0x99
            },
            |s| {
                events += 1;
                assert_eq!(s.handle_9e6d30, 0x1234);
                0x55
            },
        );
        assert_eq!(r, 0x99);
        assert_eq!(events, 1);
        assert_eq!(sleeps, 1);
        assert_eq!(st.callback_9e6d0c, 0);
    }

    #[test]
    fn r617fe_4f15a0_dump_zero_block_and_init_values() {
        for v in [
            R617FE_DUMP_826518[0],
            R617FE_DUMP_7C4D40[0],
            R617FE_DUMP_7C4BEC[0],
            R617FE_DUMP_823E00[0],
            R617FE_DUMP_8244D4[0],
        ] {
            assert_eq!(v, 0);
        }
        assert!(R617FE_DUMP_826518.iter().all(|&v| v == 0));
        assert!(R617FE_DUMP_7C4D40.iter().all(|&v| v == 0));
        assert!(R617FE_DUMP_7C4BEC.iter().all(|&v| v == 0));
        assert!(R617FE_DUMP_823E00.iter().all(|&v| v == 0));
        assert!(R617FE_DUMP_8244D4.iter().all(|&v| v == 0));
        assert_eq!(R617FE_DUMP_826544, [0u8; 7]);
        let mut g = R617fe4f15a0Globals::from_dump_zeros();
        let order = std::cell::RefCell::new(Vec::new());
        let r = r617fe_4f15a0(
            &mut g,
            |g| {
                order.borrow_mut().push(1);
                assert_eq!(g.d_826518, 3);
                assert_eq!(g.w_82656c[1], 0xFFFF);
                0x11
            },
            |g| {
                order.borrow_mut().push(2);
                assert_eq!(g.d_8244d4, 1);
                0x22
            },
            |g| {
                order.borrow_mut().push(3);
                assert_eq!(g.d_82651c, 2);
                0x33
            },
        );
        assert_eq!(*order.borrow(), vec![1, 2, 3]);
        assert_eq!(r, 0x33);
        assert_eq!(g.d_826518, 3);
        assert_eq!(g.d_82651c, 2);
        assert_eq!(g.d_7c4d40, 1);
        assert_eq!(g.d_7c4bec, 4);
        assert_eq!(g.d_823e00, 0);
        assert_eq!(g.b_826544, 1);
        assert_eq!(
            g.w_82656c,
            [0, 0xFFFF, 0xFFFF, 0xFFFF, 0xFFFF, 0xFFFF, 0xFFFF, 0xFFFF]
        );
        assert_eq!(g.d_8244d4, 1);
    }

    #[test]
    fn r617fe_54a560_dump_slot0_and_error_paths() {
        assert_eq!(R617FE_DUMP_9EF370, [1u8; 7]);
        for i in 0..7 {
            let (flag, v4, ticks, ret, expect) = R617FE_DUMP_54A560_SLOT0[i];
            let mut out = [0xAAAA_AAAAu32; 3];
            let mut locks = 0u32;
            let mut unlocks = 0u32;
            let r = r617fe_54a560(
                0,
                &mut out,
                R617FE_DUMP_9EF370[i],
                |idx| {
                    assert_eq!(idx, 0);
                    Some(R617fe54a560Entry {
                        flag_16: flag,
                        sub_ptr_4: v4,
                        ticks_1c: ticks,
                        time_index_0c: 0,
                    })
                },
                |idx| {
                    assert_eq!(idx, 0);
                    ret
                },
                || locks += 1,
                || unlocks += 1,
            );
            assert_eq!(r, 0);
            assert_eq!(out, [flag as i32 as u32, v4, expect]);
            assert_eq!((locks, unlocks), (1, 1));
        }
        let mut out = [7u32, 8, 9];
        let r = r617fe_54a560(
            32,
            &mut out,
            1,
            |_| None,
            |_| panic!("time must not be queried"),
            || panic!("lock must not run"),
            || panic!("unlock must not run"),
        );
        assert_eq!(r, -8);
        assert_eq!(out, [0, 0, 0]);
        let mut out = [7u32, 8, 9];
        let r = r617fe_54a560(
            0,
            &mut out,
            0,
            |_| panic!("lookup must not run"),
            |_| panic!("time must not be queried"),
            || panic!("lock must not run"),
            || panic!("unlock must not run"),
        );
        assert_eq!(r, -10);
        assert_eq!(out, [0, 0, 0]);
        let mut out = [7u32, 8, 9];
        let r = r617fe_54a560(
            0,
            &mut out,
            1,
            |_| {
                Some(R617fe54a560Entry {
                    flag_16: 0,
                    sub_ptr_4: 0x100,
                    ticks_1c: 22050,
                    time_index_0c: 0,
                })
            },
            |_| panic!("time must not be queried when flag is zero"),
            || {},
            || {},
        );
        assert_eq!(r, 0);
        assert_eq!(out, [0, 0, 0]);
    }

    #[test]
    fn r617fe_564590_dump_callback_and_deferred_paths() {
        assert!(R617FE_DUMP_9F0348.iter().all(|&v| v == 0));
        assert!(R617FE_DUMP_5C6210.iter().all(|&v| v == 0));
        assert!(R617FE_DUMP_5C6208.iter().all(|&v| v == 0));
        let mut st = R617fe564590State {
            g_5c6210: 0,
            g_5c6208: 0,
            cb_9f0348: 0,
            cs_5c3a24: 0x5C3A24,
        };
        let mut created = 0;
        let mut notified = 0;
        r617fe_564590(
            &mut st,
            0x1234,
            false,
            || {
                created += 1;
                0xE1E1
            },
            |_| panic!("no callback in dumped state"),
            |_| panic!("no enter_cs"),
            |_| panic!("no leave_cs"),
            || {
                notified += 1;
                0
            },
        );
        assert_eq!(created, 1);
        assert_eq!(notified, 1);
        assert_eq!(st.g_5c6210, 0xE1E1);
        assert_eq!(st.g_5c6208, 1);
        let mut st = R617fe564590State {
            g_5c6210: 0xE1E1,
            g_5c6208: 9,
            cb_9f0348: 0x00401000,
            cs_5c3a24: 0x5C3A24,
        };
        let mut enter = 0;
        let mut leave = 0;
        let mut cb = 0;
        r617fe_564590(
            &mut st,
            0xABC,
            true,
            || panic!("event already exists"),
            |arg| {
                cb += 1;
                assert_eq!(arg, 0xABC);
                0
            },
            |cs| {
                enter += 1;
                assert_eq!(cs, 0x5C3A24);
            },
            |cs| {
                leave += 1;
                assert_eq!(cs, 0x5C3A24);
            },
            || panic!("callback path must not notify"),
        );
        assert_eq!((enter, cb, leave), (1, 1, 1));
        assert_eq!(st.g_5c6208, 0);
        let mut st = R617fe564590State {
            g_5c6210: 0xE1E1,
            g_5c6208: 9,
            cb_9f0348: 0x00401000,
            cs_5c3a24: 0x5C3A24,
        };
        let mut cb = 0;
        r617fe_564590(
            &mut st,
            0xDEF,
            false,
            || panic!("event already exists"),
            |arg| {
                cb += 1;
                assert_eq!(arg, 0xDEF);
                0
            },
            |_| panic!("main thread must not enter_cs"),
            |_| panic!("main thread must not leave_cs"),
            || panic!("callback path must not notify"),
        );
        assert_eq!(cb, 1);
        assert_eq!(st.g_5c6208, 0);
    }

    #[test]
    fn r617fe_52c850_dump_counter_and_pop_paths() {
        assert_eq!(
            R617FE_DUMP_898B18,
            [2304, 2304, 2304, 2304, 2304, 2048, 2304]
        );
        let mut st = R617fe52c850State {
            counter_898b18: R617FE_DUMP_898B18[0],
            head_58: Some(0),
            nodes: vec![
                R617fe52c850Node {
                    dword0: 0x12345678,
                    next: Some(1),
                },
                R617fe52c850Node {
                    dword0: 0xAAAAAA00,
                    next: None,
                },
            ],
        };
        let mut locks = 0;
        let r = r617fe_52c850(&mut st, |_| locks += 1);
        assert_eq!(r, Some(0x0A78));
        assert_eq!(st.counter_898b18, 2560);
        assert_eq!(st.head_58, Some(1));
        assert_eq!(st.nodes[0].dword0, 0x0A78);
        assert_eq!(locks, 2);
        let mut st2 = R617fe52c850State {
            counter_898b18: 2304,
            head_58: None,
            nodes: vec![],
        };
        assert_eq!(r617fe_52c850(&mut st2, |_| {}), None);
        assert_eq!(st2.counter_898b18, 2304);
        let mut st3 = R617fe52c850State {
            counter_898b18: 0xFFFFFF00,
            head_58: Some(0),
            nodes: vec![R617fe52c850Node {
                dword0: 0x10,
                next: None,
            }],
        };
        assert_eq!(r617fe_52c850(&mut st3, |_| {}), Some(0x110));
        assert_eq!(st3.counter_898b18, 256);
        let mut st4 = R617fe52c850State {
            counter_898b18: R617FE_DUMP_898B18[5],
            head_58: Some(0),
            nodes: vec![R617fe52c850Node {
                dword0: 0,
                next: None,
            }],
        };
        assert_eq!(r617fe_52c850(&mut st4, |_| {}), Some(2304));
    }

    #[test]
    fn r617fe_554240_dump_pool_offsets_and_node_layout() {
        assert_eq!(R617FE_DUMP_5C4518, [1u32; 7]);
        assert!(R617FE_DUMP_5C3998.iter().all(|&v| v == 0));
        assert!(R617FE_DUMP_9E9510_0C.iter().all(|&v| v == 0));
        let g = R617FE_DUMP_9E9510[0];
        assert_eq!(g, 0x052EE0B0);
        let mut id = R617FE_DUMP_5C4518[0];
        let mut alloc_arg = 0;
        let mut link_arg = 0;
        let mut linked = [0u32; 10];
        let mut notified = None;
        let ret = r617fe_554240(
            0x1000,
            0x2000,
            0x3000,
            0x4000,
            g,
            R617FE_DUMP_9E9510_0C[0],
            R617FE_DUMP_9E9510_00[0],
            &mut id,
            0,
            0x9E9514,
            |p| {
                alloc_arg = p;
                Some([0u32; 10])
            },
            |p, n| {
                link_arg = p;
                linked = *n;
            },
            |a, b| notified = Some((a, b)),
        );
        assert_eq!(ret, 1);
        assert_eq!(id, 2);
        assert_eq!(alloc_arg, g.wrapping_add(0x1C));
        assert_eq!(link_arg, g.wrapping_add(0x70));
        assert_eq!(linked, [0, 1, 0x2000, 0x1000, 0x3000, 0, 0, 0, 3, 0x4000]);
        assert_eq!(notified, Some((0x9E9514, R617FE_DUMP_9E9510_00[0])));
        let mut id = 7;
        let ret = r617fe_554240(
            1,
            2,
            3,
            4,
            g,
            0,
            0,
            &mut id,
            0,
            0x9E9514,
            |_| None,
            |_, _| panic!("no link on alloc failure"),
            |_, _| panic!("no notify on alloc failure"),
        );
        assert_eq!(ret, 0);
        assert_eq!(id, 7);
    }

    #[test]
    fn r617fe_427670_dump_denominator_and_clamp() {
        assert_eq!(R617FE_DUMP_7C4BE4, [0u32; 7]);
        let mut seen = (0, 0, 0);
        let r = r617fe_427670(
            0,
            77,
            0,
            |a1| {
                assert_eq!(a1, 0);
                1
            },
            |a1, a2, v7| {
                seen = (a1, a2, v7);
                1000
            },
            |_| panic!("active path expected"),
        );
        assert_eq!(r, 1000);
        assert_eq!(seen, (0, 77, 127));
        let r = r617fe_427670(
            5000,
            1,
            0,
            |_| 1,
            |_, _, v7| {
                assert_eq!(v7, 14);
                2
            },
            |_| panic!(),
        );
        assert_eq!(r, 2);
        let r = r617fe_427670(
            5000,
            1,
            1,
            |_| 1,
            |_, _, v7| {
                assert_eq!(v7, 63);
                3
            },
            |_| panic!(),
        );
        assert_eq!(r, 3);
        let r = r617fe_427670(
            5625,
            1,
            0,
            |_| 1,
            |_, _, v7| {
                assert_eq!(v7, 0);
                4
            },
            |_| panic!(),
        );
        assert_eq!(r, 4);
        let r = r617fe_427670(
            12000,
            1,
            0,
            |_| 1,
            |_, _, v7| {
                assert_eq!(v7, 0);
                5
            },
            |_| panic!(),
        );
        assert_eq!(r, 5);
        let r = r617fe_427670(
            5625,
            0,
            0,
            |_| 0,
            |_, _, _| panic!("active path not expected"),
            |a1| {
                assert_eq!(a1, 5625);
                -5
            },
        );
        assert_eq!(r, -5);
    }

    #[test]
    fn r617fe_491dc0_and_491e60_walk_dump_rows() {
        assert_eq!(R617FE_DUMP_491D_ROWS.len(), 25);
        let rows = &R617FE_DUMP_491D_ROWS;
        let f0 = |i: i32| -> u32 { rows.get(i as usize).map(|r| r.0).unwrap_or(0) };
        let mut cbs = Vec::new();
        let mut args = Vec::new();
        let r = r617fe_491dc0(
            0x68C870,
            14,
            |i| f0(i),
            |i| rows[i as usize].1,
            |cb, arg| {
                cbs.push(cb);
                args.push(arg);
            },
        );
        assert_eq!(r, 35 * 24);
        assert_eq!(cbs, vec![0x4BCB30; 5]);
        assert_eq!(args, vec![0x68C870; 5]);
        let mut cbs = Vec::new();
        let r = r617fe_491e60(
            0x68C870,
            14,
            |i| f0(i),
            |i| rows[i as usize].2,
            |cb, _| cbs.push(cb),
        );
        assert_eq!(r, 840);
        assert_eq!(cbs, vec![0x4BCB50; 5]);
        let mut n = 0;
        let r = r617fe_491dc0(
            0,
            0,
            |i| f0(i),
            |i| {
                n += 1;
                rows[i as usize].1
            },
            |_, _| panic!("no callbacks for rows 0..12"),
        );
        assert_eq!(r, 35 * 13);
        assert_eq!(n, 13);
        let r = r617fe_491dc0(0, 24, |i| f0(i), |_| panic!(), |_, _| panic!());
        assert_eq!(r, 840);
    }

    #[test]
    fn r617fe_4727e0_dump_suffix_strings_and_concatenation() {
        assert_eq!(R617FE_4727E0_FINAL_SUFFIX, b".VIV");
        assert_eq!(R617FE_4727E0_CAR, b"car");
        assert_eq!(R617FE_4727E0_SLASH, b"\\");
        let mut out = vec![b'X'; 4];
        let mut resolve_calls = 0;
        let r = r617fe_4727e0(
            0,
            &mut out,
            |a1| {
                assert_eq!(a1, 0);
                resolve_calls += 1;
                R617FE_DUMP_68A094_0
            },
            |a1, buf| {
                assert_eq!(a1, 0);
                buf.extend_from_slice(b"cars");
            },
            |buf| buf.extend_from_slice(R617FE_4727E0_SLASH),
            |a1| {
                assert_eq!(a1, 0);
                R617FE_4727E0_CAR
            },
        );
        assert_eq!(r, 0);
        assert_eq!(out, b"cars\\car.VIV");
        assert_eq!(resolve_calls, 1);
        assert_eq!(R617FE_DUMP_68A094_0, 0x052EF880);
        let mut out = Vec::new();
        let r = r617fe_4727e0(
            50,
            &mut out,
            |_| 0,
            |_, b| b.extend_from_slice(b"x"),
            |b| b.push(b'\\'),
            |_| b"",
        );
        assert_eq!(r, 0);
        assert_eq!(out, b"x\\.VIV");
    }

    #[test]
    fn r617fe_522ff0_dump_gate_and_table_write() {
        assert_eq!(R617FE_DUMP_8287C8, [1u32; 7]);
        assert_eq!(
            R617FE_DUMP_86FAB0_BITS,
            [0x40C00000, 0x40C00000, 0x40C00000, 0x40C00000, 0x40C00000, 0, 0x40C00000]
        );
        assert_eq!(R617FE_DUMP_59ED7E_BITS, [0x41000000u32; 7]);
        let mut table = [[0u32; 2]; 4000];
        let mut called = 0;
        let r = r617fe_522ff0(
            0x1111,
            0x2222,
            12.0,
            1,
            6.0,
            8.0,
            &mut table,
            |_, _, _, _| {
                called += 1;
                [9, 9]
            },
        );
        assert_eq!(r, None);
        assert_eq!(called, 0);
        assert_eq!(table[144], [0, 0]);
        let r = r617fe_522ff0(
            0x1111,
            0x2222,
            12.0,
            0,
            6.0,
            8.0,
            &mut table,
            |lo, hi, a1, a2| {
                called += 1;
                assert_eq!((lo, hi, a1, a2), (0, 0, 0x1111, 0x2222));
                r617fe_510ab0(lo, hi, a1, a2)
            },
        );
        assert_eq!(r, Some(144));
        assert_eq!(called, 1);
        assert_eq!(table[144], [0x1111, 0x2222]);
        let r = r617fe_522ff0(
            0x3333,
            0x4444,
            12.0,
            0,
            6.0,
            8.0,
            &mut table,
            |lo, hi, a1, a2| {
                assert_eq!((lo, hi), (0x1111, 0x2222));
                r617fe_510ab0(lo, hi, a1, a2)
            },
        );
        assert_eq!(r, Some(144));
        assert_eq!(table[144], [0x1111, 0x3333]);
        let r = r617fe_522ff0(0, 0, 12.0, 0, 0.0, 8.0, &mut table, r617fe_510ab0);
        assert_eq!(r, Some(96));
        assert_eq!(table[96], [0, 0]);
        assert_eq!(
            r617fe_522ff0(0, 0, -100.0, 0, 6.0, 8.0, &mut table, r617fe_510ab0),
            Some(0)
        );
        assert_eq!(
            r617fe_522ff0(0, 0, 1000.0, 0, 6.0, 8.0, &mut table, r617fe_510ab0),
            Some(3999)
        );
        assert_eq!(
            r617fe_522ff0(0, 0, 0.0625, 0, 0.0, 8.0, &mut table, r617fe_510ab0),
            Some(0)
        );
        assert_eq!(
            r617fe_522ff0(0, 0, 0.1875, 0, 0.0, 8.0, &mut table, r617fe_510ab0),
            Some(2)
        );
    }

    #[test]
    fn r617fe_4a6950_dump_pipeline_and_conditional_table() {
        assert_eq!(R617FE_DUMP_5C448C, [16u8; 7]);
        assert_eq!(R617FE_DUMP_74146C, [0u32; 7]);
        assert_eq!(R617FE_DUMP_7C4CE4, [0u32; 7]);
        assert_eq!(R617FE_DUMP_5B8AF8_ROW0[3], 0x00597F47);
        let ev = std::cell::RefCell::new(Vec::new());
        let r = r617fe_4a6950(
            0x55,
            0,
            16,
            0,
            0,
            &R617FE_DUMP_5B8AF8_ROW0,
            |a, b, c, d| {
                ev.borrow_mut().push(1);
                assert_eq!((a, b, c, d), (0x100, 0x100, 0x10, 0x10));
                0x200
            },
            |h| {
                ev.borrow_mut().push(2);
                assert_eq!(h, 0x200);
            },
            |v| {
                ev.borrow_mut().push(3);
                assert_eq!(v, 0);
            },
            |_, _| panic!("conditional branch must be skipped"),
            || panic!("conditional branch must be skipped"),
            || ev.borrow_mut().push(4),
            |h, a1| {
                ev.borrow_mut().push(5);
                assert_eq!((h, a1), (0x200, 0x55));
                -7
            },
            |h| {
                ev.borrow_mut().push(6);
                assert_eq!(h, 0x200);
            },
        );
        assert_eq!(r, -7);
        assert_eq!(*ev.borrow(), vec![1, 2, 3, 4, 5, 6]);
        let ev = std::cell::RefCell::new(Vec::new());
        let r = r617fe_4a6950(
            0,
            3,
            8,
            5,
            0,
            &R617FE_DUMP_5B8AF8_ROW0,
            |_, _, _, _| {
                ev.borrow_mut().push(1);
                0x300
            },
            |_| ev.borrow_mut().push(2),
            |v| {
                ev.borrow_mut().push(3);
                assert_eq!(v, 0xFF);
            },
            |g, t| {
                ev.borrow_mut().push(4);
                assert_eq!((g, t), (5, 0x00597F47));
            },
            || ev.borrow_mut().push(5),
            || ev.borrow_mut().push(6),
            |h, a1| {
                ev.borrow_mut().push(7);
                assert_eq!((h, a1), (0x300, 0));
                42
            },
            |_| ev.borrow_mut().push(8),
        );
        assert_eq!(r, 42);
        assert_eq!(*ev.borrow(), vec![1, 2, 3, 4, 5, 6, 7, 8]);
    }

    #[test]
    fn r617fe_489d20_spans_and_boundaries() {
        let obj = R617fe489d20Obj {
            dword_0a: 0x0100_0000,
            dword_56: 0x0200_0000,
            list_0xd8: Some(0),
            nodes: vec![
                R617fe489d20Node {
                    next: Some(1),
                    span_10: 10,
                },
                R617fe489d20Node {
                    next: Some(2),
                    span_10: 5,
                },
                R617fe489d20Node {
                    next: None,
                    span_10: 0,
                },
            ],
        };
        assert_eq!(r617fe_489d20(&obj, 0x105), 0);
        assert_eq!(r617fe_489d20(&obj, 0x10D), 1);
        assert_eq!(r617fe_489d20(&obj, 0x100), -1);
        assert_eq!(r617fe_489d20(&obj, 0x10A), -1);
        assert_eq!(r617fe_489d20(&obj, 0x110), -1);
        assert_eq!(r617fe_489d20(&obj, 0x0FF), -1);
        assert_eq!(r617fe_489d20(&obj, 0x300), -1);
        let empty = R617fe489d20Obj {
            dword_0a: 0x0100_0000,
            dword_56: 0x0200_0000,
            list_0xd8: None,
            nodes: vec![],
        };
        assert_eq!(r617fe_489d20(&empty, 0x105), -1);
    }

    #[test]
    fn r617fe_4f24a0_dump_timer_quarter_and_record_copy() {
        assert_eq!(R617FE_DUMP_5C397C, [128i32; 7]);
        assert_eq!(R617FE_DUMP_82651C, [0u32; 7]);
        let mut g = R617fe4f24a0Globals::from_dump();
        let blob: [u8; 20] = [
            0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1A, 0x1B, 0x1C, 0x1D,
            0x1E, 0x1F, 0x20, 0x21, 0x22, 0x23,
        ];
        assert_eq!(r617fe_4f24a0(&mut g, &blob, 0), 0);
        for off in [0x2Eusize, 0x30, 0x32] {
            assert_eq!(
                u16::from_le_bytes(g.records[0][off..off + 2].try_into().unwrap()),
                32
            );
        }
        assert_eq!(&g.records[0][0x38..0x4C], &blob);
        assert_eq!(
            u32::from_le_bytes(g.records[0][0x28..0x2C].try_into().unwrap()),
            0
        );
        assert_eq!(g.records[1], [0u8; 112]);
        g.d_82651c = 2;
        assert_eq!(r617fe_4f24a0(&mut g, &blob, 1), 1);
        assert_eq!(
            u32::from_le_bytes(g.records[1][0x28..0x2C].try_into().unwrap()),
            1
        );
        assert_eq!(&g.records[1][0x38..0x4C], &blob);
        g.d_5c397c = -5;
        assert_eq!(r617fe_4f24a0(&mut g, &blob, 2), 2);
        assert_eq!(
            u16::from_le_bytes(g.records[2][0x2E..0x30].try_into().unwrap()),
            (-1i16) as u16
        );
    }
}
