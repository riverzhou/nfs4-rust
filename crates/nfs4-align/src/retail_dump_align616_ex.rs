//! Round 616 Batch EX -- dump-numeric alignment of 14 functions (92-96 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! The dump globals/tables quoted in the tests were read through the same kit.
//! No image or perceptual metric is used.

#![allow(dead_code)]

pub const R616EX_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R616EX_NAMES: [&str; 14] = [
    "sub_464850",
    "sub_5567B0",
    "sub_47FEF0",
    "sub_568B40",
    "sub_56B700",
    "sub_56BE80",
    "sub_558550",
    "sub_47FC10",
    "sub_4F2E40",
    "sub_576180",
    "sub_45B1A0",
    "sub_51C4F0",
    "sub_53D570",
    "sub_57CC40",
];

pub const R616EX_EAS: [u32; 14] = [
    0x00464850, 0x005567B0, 0x0047FEF0, 0x00568B40, 0x0056B700, 0x0056BE80, 0x00558550, 0x0047FC10,
    0x004F2E40, 0x00576180, 0x0045B1A0, 0x0051C4F0, 0x0053D570, 0x0057CC40,
];

pub const R616EX_SIZES: [u16; 14] = [92, 92, 93, 93, 93, 93, 94, 95, 95, 95, 96, 96, 96, 96];

pub const R616EX_CODE_SHA256: [&str; 14] = [
    "e761c053dc7a54b508550ed28ca20fd8b96b3a5d4d11ffc636f0f07bfd7c2bb3",
    "231ee8c7714b42c823c4fb69ccad0bc519a4a28661123751278b3d9acdca9fae",
    "9ba64cc5712441267437e01b0aa48032abd84707bda1b2e2ffaeb6841e0a2175",
    "b308e5b1f3b007b2ffa627859d63b3622d7b2fb8d6de2a1b660b4c6bee3c32ef",
    "180b8e9040d0eb82428639d4e4dcb5b1256c0b6e73a85836886c2ecc20258b7f",
    "055d258d0d244c1e09d74a3fc1056780dab196b4f1c9a7a7d166e28a94db9bee",
    "48928bdabe468c826e25be42828baf7428997c24c9564bfe825ba27f8aad084f",
    "0872ca3c3c40a4bef155a11feb07ad3650348ebe842e27afcc3c2489506b25b7",
    "525858d60acac4035955e4c448be11451c4ae1d6308794ed87340ad591cc5520",
    "986f0dd0184dd3626a1cc715eb6c8cfd69128d4ba509dfb95117f02d25a88012",
    "11a19fed3a85ed2d66c2ce6e7274706678defcb112ca276e237aa5e4065fe27e",
    "8384f64dd05b6b58cf6180c2dcc3b9a75ae62455402a4135aa57fa2d5a827929",
    "6cb6b29837a4d2cc565d76753d6fb4def829f64887f12c64fb0fd8cc071e9fc0",
    "9840c8827ead382d35dcb1e38ec1c04373bd51084c8fc60566230ee094f4a77e",
];

pub const R616EX_CODE_FNV64: [u64; 14] = [
    0xD5BD25AB295F199C,
    0x8107443C428C39B5,
    0x680B873086B5C50B,
    0xA45C7E0D773F3A05,
    0x957BD4F37D9C46B5,
    0x1730B966697BBA1C,
    0x995DEBEC7E8AE840,
    0x181FF162B06058C6,
    0x8333A5208C967297,
    0x19DF7DF86F0D5A66,
    0xBB0589D418FC8B53,
    0xE4DAA1548C68C8EA,
    0xA2668929CCB14ADA,
    0x4894060E09FAF390,
];

pub const R616EX_CODE: [&[u8]; 14] = [
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x31, 0xD2, 0x89, 0x55, 0xF8, 0xEB, 0x06, 0x8B,
        0x45, 0xF8, 0xFF, 0x45, 0xF8, 0xE8, 0xF7, 0xD7, 0x00, 0x00, 0x3B, 0x45, 0xF8, 0x7E, 0x39,
        0x8B, 0x45, 0xF8, 0x66, 0x83, 0x3C, 0x45, 0xA4, 0x2E, 0x5B, 0x00, 0x00, 0x74, 0xE2, 0x8B,
        0x45, 0xF8, 0xE8, 0xCC, 0x15, 0x01, 0x00, 0x89, 0x45, 0xFC, 0xDB, 0x45, 0xFC, 0xA1, 0x80,
        0x4B, 0x7C, 0x00, 0xD9, 0x5D, 0xFC, 0xE8, 0x59, 0x23, 0x01, 0x00, 0xD8, 0x5D, 0xFC, 0xDF,
        0xE0, 0x9E, 0x72, 0xBF, 0x8B, 0x45, 0xF8, 0xA3, 0xD4, 0xBF, 0x68, 0x00, 0x89, 0xEC, 0x5D,
        0x5A, 0xC3,
    ],
    &[
        0x51, 0x52, 0x56, 0x8B, 0x15, 0xF4, 0xC2, 0x9E, 0x00, 0x8B, 0x35, 0xEC, 0xC2, 0x9E, 0x00,
        0x88, 0xC1, 0x29, 0xC2, 0xD3, 0xE6, 0x83, 0xFA, 0x10, 0x7C, 0x10, 0x89, 0x35, 0xEC, 0xC2,
        0x9E, 0x00, 0x89, 0x15, 0xF4, 0xC2, 0x9E, 0x00, 0x5E, 0x5A, 0x59, 0xC3, 0x53, 0xA1, 0xF8,
        0xC2, 0x9E, 0x00, 0x31, 0xDB, 0xB9, 0x10, 0x00, 0x00, 0x00, 0x66, 0x8B, 0x18, 0x83, 0xC0,
        0x02, 0x29, 0xD1, 0x83, 0xC2, 0x10, 0xD3, 0xE3, 0xA3, 0xF8, 0xC2, 0x9E, 0x00, 0x09, 0xDE,
        0x5B, 0x89, 0x35, 0xEC, 0xC2, 0x9E, 0x00, 0x89, 0x15, 0xF4, 0xC2, 0x9E, 0x00, 0x5E, 0x5A,
        0x59, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xC6, 0x45, 0xFC, 0x01, 0x8B,
        0x45, 0xF8, 0x83, 0xF8, 0x3A, 0x72, 0x28, 0x76, 0x13, 0x83, 0xF8, 0x3F, 0x72, 0x15, 0x76,
        0x0C, 0x83, 0xF8, 0x5C, 0x72, 0x31, 0x76, 0x05, 0x83, 0xF8, 0x7C, 0xEB, 0x28, 0x30, 0xD2,
        0x88, 0x55, 0xFC, 0xEB, 0x23, 0x83, 0xF8, 0x3C, 0x72, 0x1E, 0x76, 0xF2, 0x83, 0xF8, 0x3E,
        0xEB, 0x15, 0x83, 0xF8, 0x09, 0x72, 0x0E, 0x76, 0xE6, 0x83, 0xF8, 0x2A, 0x72, 0x0B, 0x76,
        0xDF, 0x83, 0xF8, 0x2F, 0xEB, 0x02, 0x85, 0xC0, 0x74, 0xD6, 0x8A, 0x45, 0xFC, 0x89, 0xEC,
        0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x57, 0x83, 0xEC, 0x08, 0x89, 0xF3, 0x83, 0xFA, 0x20, 0x7D, 0x29, 0x85, 0xD2,
        0x74, 0x33, 0x88, 0xD1, 0x89, 0xC6, 0xD3, 0xE6, 0xB9, 0x20, 0x00, 0x00, 0x00, 0x29, 0xD1,
        0xD3, 0xF8, 0x89, 0x34, 0x24, 0x89, 0x44, 0x24, 0x04, 0x89, 0xE6, 0x89, 0xDF, 0xA5, 0xA5,
        0x89, 0xD8, 0x83, 0xC4, 0x08, 0x5F, 0x59, 0x5B, 0xC3, 0x31, 0xC9, 0x83, 0xEA, 0x20, 0x89,
        0x0C, 0x24, 0x88, 0xD1, 0xD3, 0xE0, 0xEB, 0xDF, 0x89, 0x04, 0x24, 0xC1, 0xF8, 0x1F, 0x89,
        0x44, 0x24, 0x04, 0x89, 0xE6, 0x89, 0xDF, 0xA5, 0xA5, 0x89, 0xD8, 0x83, 0xC4, 0x08, 0x5F,
        0x59, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0x55, 0x89, 0xC6, 0x89, 0xD1, 0x89, 0xDD, 0x31, 0xFF, 0x85, 0xDB, 0x7E,
        0x1B, 0x8B, 0x1E, 0x31, 0xC0, 0x81, 0xFB, 0x00, 0x00, 0x00, 0x40, 0x73, 0x14, 0x83, 0xC1,
        0x02, 0x83, 0xC6, 0x04, 0x47, 0x66, 0x89, 0x41, 0xFE, 0x39, 0xEF, 0x7C, 0xE5, 0x5D, 0x5F,
        0x5E, 0x59, 0xC3, 0x09, 0xDB, 0x74, 0x25, 0x89, 0xD8, 0x81, 0xE3, 0x00, 0x00, 0xF8, 0x00,
        0xC1, 0xEB, 0x09, 0x89, 0xC2, 0xC1, 0xE8, 0x03, 0x81, 0xE2, 0x00, 0xF8, 0x00, 0x00, 0xC1,
        0xEA, 0x06, 0x83, 0xE0, 0x1F, 0x01, 0xC3, 0x8D, 0x9C, 0x13, 0x00, 0x80, 0x00, 0x00, 0x89,
        0xD8, 0xEB, 0xBF,
    ],
    &[
        0x83, 0xF8, 0x78, 0x73, 0x0F, 0x83, 0xF8, 0x42, 0x73, 0x35, 0x83, 0xF8, 0x40, 0x72, 0x48,
        0x77, 0x16, 0x31, 0xC0, 0xC3, 0x76, 0xBD, 0x83, 0xF8, 0x7D, 0x73, 0x12, 0x83, 0xF8, 0x7A,
        0x72, 0x37, 0x76, 0xEF, 0x83, 0xF8, 0x7B, 0x75, 0x30, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xC3,
        0x76, 0xB1, 0x83, 0xF8, 0x7E, 0x76, 0xB5, 0x83, 0xF8, 0x7F, 0x75, 0x1E, 0xB8, 0x04, 0x00,
        0x00, 0x00, 0xC3, 0x76, 0x10, 0x83, 0xF8, 0x43, 0x76, 0xF3, 0x83, 0xF8, 0x6D, 0x75, 0x0C,
        0xB8, 0x06, 0x00, 0x00, 0x00, 0xC3, 0xB8, 0x07, 0x00, 0x00, 0x00, 0xC3, 0xB8, 0xFF, 0xFF,
        0xFF, 0xFF, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x83, 0xEC, 0x04, 0x89, 0xC3, 0x89, 0xE0, 0x50, 0x68, 0x7E, 0x66,
        0x04, 0x80, 0xBA, 0x01, 0x00, 0x00, 0x00, 0x53, 0x89, 0x54, 0x24, 0x0C, 0xE8, 0xF6, 0x62,
        0x03, 0x00, 0x6A, 0x04, 0x8D, 0x44, 0x24, 0x04, 0x50, 0x6A, 0x08, 0x68, 0xFF, 0xFF, 0x00,
        0x00, 0xB9, 0x01, 0x00, 0x00, 0x00, 0x53, 0x89, 0x4C, 0x24, 0x14, 0xE8, 0x03, 0x63, 0x03,
        0x00, 0x6A, 0x04, 0x8D, 0x44, 0x24, 0x04, 0x50, 0xBE, 0x01, 0x00, 0x00, 0x00, 0x56, 0x6A,
        0x06, 0x53, 0x89, 0x74, 0x24, 0x14, 0xE8, 0xEA, 0x62, 0x03, 0x00, 0x83, 0xC4, 0x04, 0x5E,
        0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xF4, 0x8B, 0x45, 0xF8,
        0x89, 0x45, 0xFC, 0xDB, 0x45, 0xFC, 0xD8, 0x5D, 0x0C, 0xDF, 0xE0, 0x9E, 0x76, 0x3A, 0x8B,
        0x45, 0xF8, 0x89, 0x45, 0xFC, 0xDB, 0x45, 0xFC, 0xD8, 0x5D, 0x14, 0xDF, 0xE0, 0x9E, 0x73,
        0x29, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xFC, 0xDB, 0x45, 0xFC, 0xD8, 0x5D, 0x08, 0xDF, 0xE0,
        0x9E, 0x76, 0x18, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xFC, 0xDB, 0x45, 0xFC, 0xD8, 0x5D, 0x10,
        0xDF, 0xE0, 0x9E, 0x73, 0x07, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x02, 0x31, 0xC0, 0x89,
        0xEC, 0x5D, 0xC2, 0x10, 0x00,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x1C, 0xBB, 0x1C, 0x00, 0x00, 0x00, 0x8D,
        0x45, 0xE4, 0x31, 0xD2, 0xE8, 0xB8, 0x3D, 0x05, 0x00, 0xC7, 0x45, 0xF4, 0x1F, 0x00, 0x00,
        0x00, 0x31, 0xC9, 0x89, 0x4D, 0xF8, 0xC7, 0x45, 0xFC, 0x01, 0x00, 0x00, 0x00, 0xC7, 0x45,
        0xE8, 0xC0, 0x2E, 0x4F, 0x00, 0x8D, 0x55, 0xE4, 0xB8, 0x44, 0x44, 0x82, 0x00, 0xE8, 0x41,
        0x1F, 0xFF, 0xFF, 0xB8, 0x44, 0x44, 0x82, 0x00, 0xBA, 0x8C, 0x00, 0x00, 0x00, 0xE8, 0x82,
        0x20, 0xFF, 0xFF, 0xB8, 0x48, 0x44, 0x82, 0x00, 0xE8, 0xF4, 0x4D, 0x05, 0x00, 0x89, 0xEC,
        0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x89, 0xC3, 0x83, 0x3D, 0xB0, 0x79, 0x5C, 0x00, 0x00, 0x75, 0x0A, 0xE8,
        0xFD, 0xF2, 0xFD, 0xFF, 0xA3, 0xB0, 0x79, 0x5C, 0x00, 0xA1, 0xB0, 0x79, 0x5C, 0x00, 0x50,
        0xFF, 0x15, 0xF0, 0xF4, 0x58, 0x00, 0x89, 0xD8, 0xE8, 0x05, 0xF8, 0xFF, 0xFF, 0x85, 0xC0,
        0x74, 0x1C, 0x8B, 0x1C, 0x9D, 0xB0, 0x1E, 0xA1, 0x00, 0x8B, 0x5B, 0x10, 0xA1, 0xB0, 0x79,
        0x5C, 0x00, 0x50, 0xFF, 0x15, 0xD0, 0xF5, 0x58, 0x00, 0x89, 0xD8, 0x5A, 0x59, 0x5B, 0xC3,
        0x31, 0xDB, 0xA1, 0xB0, 0x79, 0x5C, 0x00, 0x50, 0xFF, 0x15, 0xD0, 0xF5, 0x58, 0x00, 0x89,
        0xD8, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x20, 0x89, 0x45, 0xF0, 0x8B, 0x45, 0xF0, 0x83, 0xC0, 0x58,
        0xE8, 0x4C, 0xC4, 0x0E, 0x00, 0xD9, 0x5D, 0xF4, 0x8B, 0x45, 0xF0, 0x83, 0xC0, 0x14, 0xE8,
        0x3E, 0xC4, 0x0E, 0x00, 0xD9, 0x5D, 0xF8, 0xDD, 0x05, 0xED, 0x38, 0x59, 0x00, 0xD9, 0x45,
        0xF8, 0xD8, 0xC9, 0xD8, 0x4D, 0xF8, 0x8B, 0x45, 0xF0, 0xD8, 0x48, 0x20, 0xDD, 0x5D, 0xE8,
        0xD8, 0x4D, 0xF4, 0xD8, 0x4D, 0xF4, 0xDD, 0x5D, 0xE0, 0x8B, 0x45, 0xF0, 0x83, 0xC0, 0x64,
        0xE8, 0x10, 0xC4, 0x0E, 0x00, 0xDC, 0x4D, 0xE0, 0xDC, 0x45, 0xE8, 0xD9, 0x5D, 0xFC, 0xD9,
        0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x31, 0xD2, 0x31, 0xC0, 0xE8, 0x12, 0x80, 0x01, 0x00, 0x83,
        0x3D, 0xEC, 0x4B, 0x7C, 0x00, 0x02, 0x7C, 0x0A, 0xA1, 0xB4, 0x13, 0x68, 0x00, 0x83, 0xC0,
        0x20, 0xEB, 0x08, 0xA1, 0xB4, 0x13, 0x68, 0x00, 0x83, 0xC0, 0x10, 0xA3, 0x28, 0x3B, 0x85,
        0x00, 0xB9, 0x01, 0x00, 0x00, 0x00, 0xE8, 0x38, 0x1E, 0xF1, 0xFF, 0x89, 0x0D, 0x6C, 0xF2,
        0x5B, 0x00, 0x89, 0x0D, 0x24, 0x3B, 0x85, 0x00, 0xE8, 0x77, 0x3B, 0xFA, 0xFF, 0x89, 0xCA,
        0x89, 0xC8, 0xE8, 0x9E, 0x31, 0xFC, 0xFF, 0xB8, 0x1B, 0x00, 0x00, 0x00, 0xE8, 0xB4, 0x24,
        0xF8, 0xFF, 0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0xC7, 0x45,
        0xFC, 0x68, 0x00, 0x8B, 0x00, 0x83, 0x7D, 0xF0, 0x01, 0x75, 0x07, 0xC7, 0x45, 0xFC, 0x70,
        0x07, 0x8B, 0x00, 0x31, 0xF6, 0x89, 0x75, 0xF8, 0xEB, 0x06, 0x8B, 0x45, 0xF8, 0xFF, 0x45,
        0xF8, 0x83, 0x7D, 0xF8, 0x32, 0x7D, 0x22, 0x8B, 0x55, 0xF8, 0x8D, 0x04, 0xD5, 0x00, 0x00,
        0x00, 0x00, 0x01, 0xD0, 0x8B, 0x55, 0xFC, 0x8B, 0x54, 0x82, 0x04, 0x8B, 0x45, 0xF4, 0x3B,
        0x10, 0x75, 0xDA, 0x8B, 0x45, 0xF8, 0x89, 0xEC, 0x5D, 0x5E, 0xC3, 0xB8, 0xFF, 0xFF, 0xFF,
        0xFF, 0x89, 0xEC, 0x5D, 0x5E, 0xC3,
    ],
    &[
        0x51, 0x52, 0x89, 0xC2, 0x8B, 0x00, 0x25, 0xFF, 0x00, 0x00, 0x00, 0x83, 0xF8, 0x7B, 0x75,
        0x09, 0x8B, 0x42, 0x02, 0xC1, 0xF8, 0x10, 0x5A, 0x59, 0xC3, 0x89, 0xD0, 0x8B, 0x00, 0x83,
        0xE0, 0x7F, 0x8A, 0x80, 0xFC, 0x6C, 0x5C, 0x00, 0x89, 0xC1, 0x83, 0xF8, 0x0F, 0x75, 0x05,
        0xB9, 0x10, 0x00, 0x00, 0x00, 0x53, 0x8B, 0x5A, 0x02, 0xC1, 0xFB, 0x10, 0x0F, 0xAF, 0xCB,
        0x8B, 0x02, 0x25, 0xF0, 0x00, 0x00, 0x00, 0x83, 0xF8, 0x40, 0x75, 0x0C, 0x8D, 0x41, 0x0F,
        0x24, 0xF0, 0xC1, 0xF8, 0x03, 0x5B, 0x5A, 0x59, 0xC3, 0x8D, 0x41, 0x07, 0x24, 0xF8, 0xC1,
        0xF8, 0x03, 0x5B, 0x5A, 0x59, 0xC3,
    ],
];

pub const R616EX_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[(20, 0x00472060), (47, 0x00475E50), (66, 0x00476BF0)],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[(27, 0x0058E866), (56, 0x0058E890), (81, 0x0058E890)],
    &[],
    &[
        (19, 0x00546C10),
        (58, 0x004E4DC0),
        (73, 0x004E4F10),
        (83, 0x00547C8C),
    ],
    &[(14, 0x00555490), (38, 0x005759B0)],
    &[(15, 0x00547600), (29, 0x00547600), (75, 0x00547600)],
    &[
        (9, 0x00534510),
        (51, 0x0042E360),
        (68, 0x004C00B0),
        (77, 0x004DF6E0),
        (87, 0x0049EA00),
    ],
    &[],
    &[],
];

pub const R616EX_464850_COUNT: u32 = 23;
pub const R616EX_464850_ACTIVE: [u16; 23] = [
    257, 257, 0, 0, 257, 257, 257, 257, 257, 0, 257, 257, 257, 257, 257, 257, 0, 0, 0, 0, 0, 0, 0,
];
pub const R616EX_464850_THRESHOLD: [i32; 23] = [
    120000, 20000, 80000, 200000, 30000, 50000, 150000, 225000, 40000, 800000, 200000, 500000,
    500000, 20000, 27000, 175000, 50000, 50000, 50000, 50000, 50000, 50000, 50000,
];
pub const R616EX_5567B0_BITS_LEFT: [u32; 7] = [17, 26, 21, 30, 30, 18, 20];
pub const R616EX_5567B0_BIT_BUF: [u32; 7] = [
    0x00000000, 0x00105340, 0x00000000, 0x00010534, 0x00010534, 0x10534000, 0x0414D000,
];
pub const R616EX_5567B0_PTR: [u32; 7] = [
    0x062A4790, 0x03914B1E, 0x039C3C50, 0x039348C6, 0x039148C6, 0x03909B56, 0x0388F356,
];
pub const R616EX_5567B0_WORD: [u16; 7] = [0xFFFE, 0xFFFF, 0xFFFE, 0xFFFF, 0xFFFF, 0xFFFF, 0xFFFF];
pub const R616EX_53D570_FIELD1: [u32; 50] = [
    6, 3, 41, 42, 5, 19, 31, 1, 35, 39, 16, 2, 18, 4, 13, 14, 22, 20, 32, 36, 49, 12, 33, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];
pub const R616EX_53D570_RECORD0: [u32; 9] = [
    1, 6, 0x3F800000, 0, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000,
];
pub const R616EX_57CC40_BPP: [u8; 128] = [
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x18, 0x00, 0x18, 0x00, 0x00, 0x00, 0x00, 0x10, 0x20, 0x00, 0x20, 0x0F, 0x20, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x04, 0x08, 0x0F, 0x18, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0x01, 0x04, 0x08, 0x00, 0x20, 0x0F, 0x18,
];

/// Decode the `call rel32` target at `off` in a dumped body.
pub fn r616ex_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let end = off.checked_add(5)?;
    if code.get(off..end)?.first() != Some(&0xE8) {
        return None;
    }
    let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
    Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
}

// ===========================================================================
// 0x00464850 -- 92 B: pick the first active row whose threshold the score passes.
// ===========================================================================

/// `sub_464850` @ 0x00464850.
///
/// Loops `i = 0..` while `sub_472060()` (`dword_68A090`) > i.  For an active
/// row (`word_5B2EA4[i] != 0`) it computes `v2 = (float)sub_475E50(i)` (an
/// integer threshold rounded to f32), then compares the f64 result of
/// `sub_476BF0()` against that f32 value with x87 `fcomp`.  If
/// `score >= threshold` it stores `i` into `dword_68BFD4` and returns `i`.
/// Otherwise it returns the row count when the loop runs out.
pub fn r616ex_464850(
    count: u32,
    active: &[u16],
    g_68bfd4: &mut u32,
    mut threshold: impl FnMut(u32) -> i32,
    mut score: impl FnMut() -> f64,
) -> i32 {
    let mut i = 0u32;
    loop {
        if count <= i {
            return count as i32;
        }
        if active.get(i as usize).copied().unwrap_or(0) != 0 {
            let v2 = threshold(i) as f32 as f64;
            if score() >= v2 {
                *g_68bfd4 = i;
                return i as i32;
            }
        }
        i += 1;
    }
}

// ===========================================================================
// 0x005567B0 -- 92 B: consume bits from the global LSB-first bit reader.
// ===========================================================================

/// `sub_5567B0` @ 0x005567B0 (eax = number of bits to consume, 0..31).
///
/// `v1 = dword_9EC2F4 - nbits`; `v2 = dword_9EC2EC << nbits`.  If `v1 < 16`
/// the next u16 is read from `dword_9EC2F8`, the pointer advances by 2 and the
/// bit buffer becomes `(word << (16 - v1)) | v2` with `dword_9EC2F4 = v1 + 16`.
/// In that refill branch eax (the return value) is the new pointer; otherwise
/// the buffer is just shifted, `dword_9EC2F4 = v1`, and eax is still `nbits`.
/// The shift counts use the x86 low-5-bit masking (`wrapping_shl`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R616ex5567b0State {
    pub bits_left: i32,
    pub bit_buf: u32,
    pub ptr: u32,
}

pub fn r616ex_5567b0(state: &mut R616ex5567b0State, nbits: i32, next_word: u16) -> u32 {
    let v1 = state.bits_left - nbits;
    let shifted = state.bit_buf.wrapping_shl(nbits as u32);
    if v1 < 16 {
        state.ptr = state.ptr.wrapping_add(2);
        state.bit_buf = ((next_word as u32).wrapping_shl((16 - v1) as u32)) | shifted;
        state.bits_left = v1 + 16;
        state.ptr
    } else {
        state.bit_buf = shifted;
        state.bits_left = v1;
        nbits as u32
    }
}

// ===========================================================================
// 0x0047FEF0 -- 93 B: 1-byte character class predicate.
// ===========================================================================

/// Bytes for which `sub_47FEF0` returns 0; every other byte (0..=255) returns 1.
pub const R616EX_47FEF0_FALSE: [u32; 10] = [0, 9, 42, 47, 58, 60, 62, 63, 92, 124];

/// `sub_47FEF0` @ 0x0047FEF0 (a1 in eax, result in al).
///
/// Pure comparison tree; no memory is read.  Returns false only for the ten
/// byte values listed above (0, 9, 42, 47, 58, 60, 62, 63, 92, 124) and true
/// for the other 246 values of 0..=255.  Caller `sub_47FF50` uses it to accept
/// strings of length <= 8.
pub fn r616ex_47fef0(a1: u32) -> bool {
    if a1 < 0x3A {
        if a1 < 9 {
            return a1 != 0;
        }
        if a1 <= 9 {
            return false;
        }
        if a1 < 0x2A {
            return true;
        }
        if a1 <= 0x2A {
            return false;
        }
        return a1 != 47;
    }
    if a1 <= 0x3A {
        return false;
    }
    if a1 < 0x3F {
        if a1 < 0x3C {
            return true;
        }
        if a1 <= 0x3C {
            return false;
        }
        return a1 != 62;
    }
    if a1 <= 0x3F {
        return false;
    }
    if a1 >= 0x5C {
        if a1 > 0x5C {
            return a1 != 124;
        }
        return false;
    }
    true
}

// ===========================================================================
// 0x00568B40 -- 93 B: 32x32 -> 64 bit left shift stored through `a3`.
// ===========================================================================

/// `sub_568B40` @ 0x00568B40 (eax = a1, edx = shift, esi = a3).
///
/// Returns the two little-endian dwords of `(i64)(i32)a1 << shift` for
/// 0 <= shift < 64: `shift >= 32` gives lo=0 and hi = a1 << (shift-32);
/// 1..31 gives lo = a1 << shift and hi = (i32)a1 >> (32-shift) (arithmetic);
/// 0 sign-extends a1 into hi.  Negative or >=64 counts follow the x86
/// low-5-bit shift masking exactly as the dumped instructions do.
pub fn r616ex_568b40(a1: u32, a2: i32) -> (u32, u32) {
    if a2 >= 32 {
        (0, a1.wrapping_shl((a2 - 32) as u32))
    } else if a2 != 0 {
        let lo = a1.wrapping_shl(a2 as u32);
        let hi = (a1 as i32).wrapping_shr((32 - a2) as u32) as u32;
        (lo, hi)
    } else {
        (a1, ((a1 as i32) >> 31) as u32)
    }
}

// ===========================================================================
// 0x0056B700 -- 93 B: XRGB8888 -> ARGB1555 with a 0x40000000 brightness gate.
// ===========================================================================

/// `sub_56B700` @ 0x0056B700 (eax=src, edx=dst, ebx=count).
///
/// For every source dword `v`: if `v < 0x40000000` the destination u16 is 0;
/// otherwise it is the ARGB1555 value
/// `0x8000 + ((v & 0xF80000) >> 9) + ((v & 0xF800) >> 6) + ((v >> 3) & 0x1F)`.
/// Returns the last value written (eax); with count <= 0 eax is left as the
/// incoming src pointer (not modelled here, the model returns 0).
pub fn r616ex_56b700_one(v: u32) -> u16 {
    if v < 0x4000_0000 {
        0
    } else {
        (((v & 0x00F8_0000) >> 9) + ((v & 0x0000_F800) >> 6) + ((v >> 3) & 0x1F) + 0x8000) as u16
    }
}

pub fn r616ex_56b700(src: &[u32], dst: &mut [u16]) -> u32 {
    let n = src.len().min(dst.len());
    let mut last = 0u32;
    for i in 0..n {
        let v = r616ex_56b700_one(src[i]);
        dst[i] = v;
        last = v as u32;
    }
    last
}

// ===========================================================================
// 0x0056BE80 -- 93 B: small byte -> code map (values -1 and 0..=7).
// ===========================================================================

/// `sub_56BE80` @ 0x0056BE80 (a1 in eax, result in eax).
///
/// Pure comparison tree.  Non-negative results:
/// 64->0, 65->1, 66->7, 67->4, 109->6, 120->3, 122->0, 123->1, 125->5,
/// 126->2, 127->4.  Every other byte returns -1.
pub fn r616ex_56be80(a1: u32) -> i32 {
    if a1 < 0x78 {
        if a1 < 0x42 {
            if a1 >= 0x40 {
                return (a1 > 0x40) as i32;
            }
            return -1;
        }
        if a1 <= 0x42 {
            return 7;
        }
        if a1 > 0x43 {
            if a1 == 109 {
                return 6;
            }
            return -1;
        }
        return 4;
    }
    if a1 <= 0x78 {
        return 3;
    }
    if a1 < 0x7D {
        if a1 >= 0x7A {
            if a1 <= 0x7A {
                return 0;
            }
            if a1 == 123 {
                return 1;
            }
        }
        return -1;
    }
    if a1 <= 0x7D {
        return 5;
    }
    if a1 > 0x7E {
        if a1 == 127 {
            return 4;
        }
        return -1;
    }
    2
}

// ===========================================================================
// 0x00558550 -- 94 B: non-blocking + SO_KEEPALIVE + TCP_NODELAY socket setup.
// ===========================================================================

pub const R616EX_558550_FIONBIO: u32 = 0x8004_667E;
pub const R616EX_558550_SOL_SOCKET: i32 = 0xFFFF;
pub const R616EX_558550_SO_KEEPALIVE: i32 = 8;
pub const R616EX_558550_IPPROTO_TCP: i32 = 6;
pub const R616EX_558550_TCP_NODELAY: i32 = 1;
pub const R616EX_558550_OPTLEN: i32 = 4;

/// `sub_558550` @ 0x00558550 (eax=socket; ecx is dead, only saved/restored).
///
/// The stack local `optval[0]` is set to 1 before each call:
/// `ioctlsocket(s, 0x8004667E, &1)` (FIONBIO), then
/// `setsockopt(s, 0xFFFF, 8, &1, 4)` (SO_KEEPALIVE), then
/// `setsockopt(s, 6, 1, &1, 4)` (IPPROTO_TCP/TCP_NODELAY).  Returns the last
/// setsockopt result; the ioctlsocket result is ignored.
pub fn r616ex_558550(
    socket: u32,
    mut ioctlsocket: impl FnMut(u32, u32, u32) -> i32,
    mut setsockopt: impl FnMut(u32, i32, i32, u32, i32) -> i32,
) -> i32 {
    ioctlsocket(socket, R616EX_558550_FIONBIO, 1);
    setsockopt(
        socket,
        R616EX_558550_SOL_SOCKET,
        R616EX_558550_SO_KEEPALIVE,
        1,
        R616EX_558550_OPTLEN,
    );
    setsockopt(
        socket,
        R616EX_558550_IPPROTO_TCP,
        R616EX_558550_TCP_NODELAY,
        1,
        R616EX_558550_OPTLEN,
    )
}

// ===========================================================================
// 0x0047FC10 -- 95 B: strict integer point-in-float-rectangle test.
// ===========================================================================

/// `sub_47FC10` @ 0x0047FC10 (eax=a1, edx=a2, stack floats a3,a4,a5,a6).
///
/// `fild a1; fcomp a4` -> requires `(double)a1 > a4`; `a1 < a6`;
/// `(double)a2 > a3`; `a2 < a5`.  All comparisons are strict and the x87
/// compares a 64-bit promoted integer against the f32 argument.  NaN makes
/// every comparison false (jbe/jae after `sahf`).
pub fn r616ex_47fc10(a1: i32, a2: i32, a3: f32, a4: f32, a5: f32, a6: f32) -> bool {
    (a1 as f64) > a4 as f64
        && (a1 as f64) < a6 as f64
        && (a2 as f64) > a3 as f64
        && (a2 as f64) < a5 as f64
}

// ===========================================================================
// 0x004F2E40 -- 95 B: build a 0x1C-byte filter config and reset the 0x8C list.
// ===========================================================================

pub const R616EX_4F2E40_CFG: [u32; 7] = [0, 0x004F2EC0, 0, 0, 0x1F, 0, 1];
pub const R616EX_4F2E40_CFG_BYTES: u32 = 0x1C;
pub const R616EX_4F2E40_LIST: u32 = 0x0082_4444;
pub const R616EX_4F2E40_LIST2: u32 = 0x0082_4448;
pub const R616EX_4F2E40_LIST2_BYTES: u32 = 0x8C;

/// `sub_4F2E40` @ 0x004F2E40.
///
/// `memset(&cfg, 0, 0x1C)` then `cfg+4 = sub_4F2EC0`, `cfg+0x10 = 31`,
/// `cfg+0x14 = 0`, `cfg+0x18 = 1` (cfg+0 and cfg+8/0xC stay zero).
/// Then `sub_4E4DC0(eax=0x824444, edx=&cfg, ecx=0)` registers the config,
/// `sub_4E4F10(eax=0x824444)` flushes the list (its ecx/edx are saved and
/// restored, so the 0x8C in edx survives), and finally
/// `sub_547C8C(eax=0x824448)` reaches `memset(0x824448, 0, 0x8C)` (ebx is
/// zeroed inside sub_547C8C).  Returns the last call's eax.
pub fn r616ex_4f2e40(
    mut register: impl FnMut(u32, [u32; 7], u32),
    mut flush: impl FnMut(u32),
    mut clear: impl FnMut(u32, u32) -> u32,
) -> u32 {
    register(R616EX_4F2E40_LIST, R616EX_4F2E40_CFG, 0);
    flush(R616EX_4F2E40_LIST);
    clear(R616EX_4F2E40_LIST2, R616EX_4F2E40_LIST2_BYTES)
}

// ===========================================================================
// 0x00576180 -- 95 B: critical-section guarded slot field read.
// ===========================================================================

/// `sub_576180` @ 0x00576180 (eax=a1, ecx=a2).
///
/// If `dword_5C79B0 == 0` it is initialised with `sub_555490(a2)`.  Then
/// `EnterCriticalSection(dword_5C79B0)`; if `sub_5759B0(a1)` (a1 < 0x10 and
/// dword_A11EB0[a1] != 0) the result is `*(u32*)(dword_A11EB0[a1] + 0x10)`,
/// otherwise 0; `LeaveCriticalSection` is called in both paths.
pub fn r616ex_576180(
    a1: u32,
    a2: u32,
    lock: &mut u32,
    mut init_lock: impl FnMut(u32) -> u32,
    mut enter: impl FnMut(u32),
    mut leave: impl FnMut(u32),
    lookup: impl Fn(u32) -> Option<u32>,
) -> u32 {
    if *lock == 0 {
        *lock = init_lock(a2);
    }
    let l = *lock;
    enter(l);
    let ret = lookup(a1).unwrap_or(0);
    leave(l);
    ret
}

// ===========================================================================
// 0x0045B1A0 -- 96 B: 0.5 * (v6^2 * field + norm3 * v5^2).
// ===========================================================================

pub const R616EX_45B1A0_HALF_BITS: u64 = 0x3FE0_0000_0000_0000;

/// `sub_45B1A0` @ 0x0045B1A0 (a1 in eax; returns a float in st0).
///
/// Three calls to `sub_547600` (sqrt of the sum of squares of three f32s) at
/// a1+0x58 (v5), a1+0x14 (v6) and a1+0x64 (r3), each rounded to f32 by
/// `fstp dword`.  With `d = *(f64*)0x5938ED = 0.5`:
/// `v3 = v6 * d * v6 * *(f32*)(a1+0x20)`, `v2 = d * v5 * v5`,
/// return `(f32)(r3 * v2 + v3)` (stored as f32 then reloaded to st0).
/// The x87 intermediates are 80-bit; the f64 model differs by at most 1 ulp
/// of the final f32 (tests use values that round exactly).
pub fn r616ex_45b1a0(v5: f32, v6: f32, field20: f32, r3: f32) -> f32 {
    let d = f64::from_bits(R616EX_45B1A0_HALF_BITS);
    let v5 = v5 as f64;
    let v6 = v6 as f64;
    let field = field20 as f64;
    let r3 = r3 as f64;
    let v3 = v6 * d * v6 * field;
    let v2 = d * v5 * v5;
    (r3 * v2 + v3) as f32
}

// ===========================================================================
// 0x0051C4F0 -- 96 B: select 0x6813B4+16/32, store two globals, call chain.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R616ex51c4f0Outcome {
    pub ret: u32,
    pub g_853b28: u32,
    pub g_5bf26c: u32,
    pub g_853b24: u32,
}

/// `sub_51C4F0` @ 0x0051C4F0.
///
/// `sub_534510(eax=0, edx=0)`; then `g_853B28 = g_6813B4 + (g_7C4BEC < 2 ? 0x10 : 0x20)`;
/// `sub_42E360(ecx=1)` and the callee's residual ecx is stored to both
/// `g_5BF26C` and `g_853B24`; `sub_4C00B0()`'s residual ecx is passed as both
/// eax and edx to `sub_4DF6E0`; finally returns `sub_49EA00(27)`.
pub fn r616ex_51c4f0(
    g_7c4bec: u32,
    g_6813b4: u32,
    mut call_534510: impl FnMut(u32, u32),
    mut call_42e360: impl FnMut(u32) -> u32,
    mut call_4c00b0: impl FnMut() -> u32,
    mut call_4df6e0: impl FnMut(u32, u32),
    mut call_49ea00: impl FnMut(u32) -> u32,
) -> R616ex51c4f0Outcome {
    call_534510(0, 0);
    let g_853b28 = g_6813b4.wrapping_add(if (g_7c4bec as i32) < 2 { 0x10 } else { 0x20 });
    let v = call_42e360(1);
    let w = call_4c00b0();
    call_4df6e0(w, w);
    let ret = call_49ea00(27);
    R616ex51c4f0Outcome {
        ret,
        g_853b28,
        g_5bf26c: v,
        g_853b24: v,
    }
}

// ===========================================================================
// 0x0053D570 -- 96 B: linear scan of 50 records (field at +4) in two tables.
// ===========================================================================

/// `sub_53D570` @ 0x0053D570 (eax=a1 table selector, edx=a2 key pointer).
///
/// Picks table 0x8B0068 unless a1 == 1 (then 0x8B0770); both dumped tables
/// are identical in all seven dumps.  Scans i = 0..50 and returns the first
/// i with `table[i*9 + 1] == *a2`, else -1.
pub fn r616ex_53d570(a1: u32, a2: u32, table0: &[u32; 50], table1: &[u32; 50]) -> i32 {
    let t = if a1 == 1 { table1 } else { table0 };
    let mut i = 0usize;
    while i < 50 {
        if t[i] == a2 {
            return i as i32;
        }
        i += 1;
    }
    -1
}

// ===========================================================================
// 0x0057CC40 -- 96 B: packed format-tag -> row size in bytes.
// ===========================================================================

/// `sub_57CC40` @ 0x0057CC40 (eax=a1 points at a 4-byte tag dword and a
/// following word at +4, read as `*(i32*)(a1+2) >> 16`).
///
/// If the low byte of the tag is 0x7B it returns that signed high word
/// unchanged.  Otherwise `w = byte_5C6CFC[tag & 0x7F]` (15 -> 16),
/// `v3 = high_word * w`; for tags with `(tag & 0xF0) == 0x40` it returns
/// `((v3 + 15) & ~0xF) >> 3`, else `((v3 + 7) & ~7) >> 3` (arithmetic shift).
pub fn r616ex_57cc40(tag: u32, high_word: i16) -> i32 {
    let byte = (tag & 0xFF) as u8;
    if byte == 0x7B {
        return high_word as i32;
    }
    let mut w = R616EX_57CC40_BPP[(byte & 0x7F) as usize] as i32;
    if w == 15 {
        w = 16;
    }
    let v3 = (high_word as i32).wrapping_mul(w);
    if (tag & 0xF0) == 0x40 {
        (v3.wrapping_add(15) & !0xF) >> 3
    } else {
        (v3.wrapping_add(7) & !7) >> 3
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r616ex_fnv64(data: &[u8]) -> u64 {
        let mut h = 0xCBF2_9CE4_8422_2325u64;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    #[test]
    fn r616ex_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(R616EX_NAMES.len(), 14);
        assert_eq!(R616EX_EAS.len(), 14);
        assert_eq!(R616EX_SIZES.len(), 14);
        assert_eq!(R616EX_CODE_SHA256.len(), 14);
        assert_eq!(R616EX_CODE_FNV64.len(), 14);
        assert_eq!(R616EX_CODE.len(), 14);
        assert_eq!(R616EX_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R616EX_CODE[i].len(),
                R616EX_SIZES[i] as usize,
                "{}",
                R616EX_NAMES[i]
            );
            assert_eq!(
                r616ex_fnv64(R616EX_CODE[i]),
                R616EX_CODE_FNV64[i],
                "{}",
                R616EX_NAMES[i]
            );
            assert_eq!(R616EX_CODE_SHA256[i].len(), 64);
            for &(off, target) in R616EX_DIRECT_CALLS[i] {
                assert_eq!(
                    r616ex_call_target(R616EX_CODE[i], R616EX_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R616EX_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 20);
        assert_eq!(R616EX_EAS[0], 0x0046_4850);
        assert_eq!(R616EX_EAS[13], 0x0057_CC40);
        assert_eq!(R616EX_SIZES[0], 92);
        assert_eq!(R616EX_SIZES[6], 94);
        assert_eq!(R616EX_SIZES[13], 96);
        // Immediates / opcodes pinned in the dumped bodies.
        assert_eq!(
            &R616EX_CODE[0][33..41],
            &[0x66, 0x83, 0x3C, 0x45, 0xA4, 0x2E, 0x5B, 0x00]
        );
        assert_eq!(&R616EX_CODE[2][17..22], &[0x83, 0xF8, 0x3A, 0x72, 0x28]);
        assert_eq!(
            &R616EX_CODE[4][0x14..0x1a],
            &[0x81, 0xFB, 0x00, 0x00, 0x00, 0x40]
        );
        assert_eq!(
            &R616EX_CODE[6][12..18],
            &[0x68, 0x7E, 0x66, 0x04, 0x80, 0xBA]
        );
        assert_eq!(
            &R616EX_CODE[8][9..16],
            &[0xBB, 0x1C, 0x00, 0x00, 0x00, 0x8D, 0x45]
        );
        assert_eq!(
            &R616EX_CODE[10][37..43],
            &[0xDD, 0x05, 0xED, 0x38, 0x59, 0x00]
        );
        assert_eq!(
            &R616EX_CODE[13][11..17],
            &[0x83, 0xF8, 0x7B, 0x75, 0x09, 0x8B]
        );
    }

    #[test]
    fn r616ex_464850_dump_state_scan_returns_first_passing_active() {
        assert_eq!(R616EX_464850_COUNT, 23);
        assert_eq!(R616EX_464850_ACTIVE[0], 257);
        assert_eq!(R616EX_464850_ACTIVE[2], 0);
        assert_eq!(R616EX_464850_ACTIVE[22], 0);
        assert_eq!(R616EX_464850_THRESHOLD[0], 120000);
        assert_eq!(R616EX_464850_THRESHOLD[1], 20000);
        assert_eq!(R616EX_464850_THRESHOLD[20], 50000);

        // pairfinal dump state: dword_68A090=23, dword_68BFD4=0; score below all
        // active thresholds (min 20000) -> returns 23 and leaves the global at 0.
        let mut g = 0u32;
        let mut calls = 0u32;
        let ret = r616ex_464850(
            R616EX_464850_COUNT,
            &R616EX_464850_ACTIVE,
            &mut g,
            |i| {
                calls += 1;
                R616EX_464850_THRESHOLD[i as usize]
            },
            || 1000.0,
        );
        assert_eq!(ret, 23);
        assert_eq!(g, 0);
        assert_eq!(calls, 13); // active rows: 0,1,4,5,6,7,8,10,11,12,13,14,15

        // score 60000 passes row 1 (threshold 20000) after row 0 (120000) fails.
        let mut g = 0u32;
        let mut seen = Vec::new();
        let ret = r616ex_464850(
            R616EX_464850_COUNT,
            &R616EX_464850_ACTIVE,
            &mut g,
            |i| {
                seen.push(i);
                R616EX_464850_THRESHOLD[i as usize]
            },
            || 60000.0,
        );
        assert_eq!(ret, 1);
        assert_eq!(g, 1);
        assert_eq!(seen, vec![0, 1]);

        // Boundary: score equals the f32 threshold -> accepted (fcomp / jb).
        let mut g = 0u32;
        let ret = r616ex_464850(2, &[1, 0], &mut g, |_| 20000, || 20000.0);
        assert_eq!(ret, 0);
        assert_eq!(g, 0);
        // Inactive rows are skipped; count <= i returns count.
        let mut g = 9u32;
        assert_eq!(r616ex_464850(0, &[], &mut g, |_| 0, || 1.0), 0);
        assert_eq!(g, 9);
    }

    #[test]
    fn r616ex_5567b0_bitrefill_matches_dump_registers() {
        assert_eq!(R616EX_5567B0_BITS_LEFT, [17, 26, 21, 30, 30, 18, 20]);
        assert_eq!(R616EX_5567B0_PTR[0], 0x062A_4790);
        assert_eq!(R616EX_5567B0_WORD[0], 0xFFFE);
        assert_eq!(R616EX_5567B0_WORD[1], 0xFFFF);

        // pairfinal: bits=17, buf=0, ptr=0x62A4790, word=0xFFFE.
        // n=1 -> no refill (17-1=16 not < 16): return n, buffer stays 0.
        let mut s = R616ex5567b0State {
            bits_left: 17,
            bit_buf: 0,
            ptr: 0x062A_4790,
        };
        assert_eq!(r616ex_5567b0(&mut s, 1, 0xFFFE), 1);
        assert_eq!(
            s,
            R616ex5567b0State {
                bits_left: 16,
                bit_buf: 0,
                ptr: 0x062A_4790
            }
        );

        // n=2 -> refill (v1=15): buffer = (0xFFFE << 1) | 0 = 0x1FFFC, left=31.
        let mut s = R616ex5567b0State {
            bits_left: 17,
            bit_buf: 0,
            ptr: 0x062A_4790,
        };
        assert_eq!(r616ex_5567b0(&mut s, 2, 0xFFFE), 0x062A_4792);
        assert_eq!(s.bits_left, 31);
        assert_eq!(s.bit_buf, 0x0001_FFFC);
        assert_eq!(s.ptr, 0x062A_4792);

        // gstatecheck: bits=26, buf=0x105340, ptr=0x3914B1E, word=0xFFFF.
        // n=12 -> v1=14, buf=(0xFFFF<<2)|(0x105340<<12)=0x0537FFFC, left=30.
        let mut s = R616ex5567b0State {
            bits_left: 26,
            bit_buf: 0x0010_5340,
            ptr: 0x0391_4B1E,
        };
        assert_eq!(r616ex_5567b0(&mut s, 12, 0xFFFF), 0x0391_4B20);
        assert_eq!(s.bits_left, 30);
        assert_eq!(s.bit_buf, 0x0537_FFFC);
        assert_eq!(s.ptr, 0x0391_4B20);

        // Nonzero buffer without refill: bits=20, buf=0x1234, n=4 -> 0x12340, left=16.
        let mut s = R616ex5567b0State {
            bits_left: 20,
            bit_buf: 0x1234,
            ptr: 0x1000,
        };
        assert_eq!(r616ex_5567b0(&mut s, 4, 0xFFFF), 4);
        assert_eq!(s.bits_left, 16);
        assert_eq!(s.bit_buf, 0x0001_2340);
        assert_eq!(s.ptr, 0x1000);
    }

    #[test]
    fn r616ex_47fef0_ascii_classifier_table() {
        assert_eq!(R616EX_47FEF0_FALSE, [0, 9, 42, 47, 58, 60, 62, 63, 92, 124]);
        let mut allowed = 0u32;
        for a in 0u32..=255 {
            let expected = !R616EX_47FEF0_FALSE.contains(&a);
            assert_eq!(r616ex_47fef0(a), expected, "byte {a}");
            allowed += expected as u32;
        }
        assert_eq!(allowed, 246);
        for &a in &R616EX_47FEF0_FALSE {
            assert!(!r616ex_47fef0(a));
        }
        assert!(r616ex_47fef0(1));
        assert!(r616ex_47fef0(8));
        assert!(r616ex_47fef0(10));
        assert!(r616ex_47fef0(41));
        assert!(r616ex_47fef0(43));
        assert!(r616ex_47fef0(57));
        assert!(r616ex_47fef0(59));
        assert!(r616ex_47fef0(61));
        assert!(r616ex_47fef0(64));
        assert!(r616ex_47fef0(91));
        assert!(r616ex_47fef0(93));
        assert!(r616ex_47fef0(123));
        assert!(r616ex_47fef0(125));
        assert!(r616ex_47fef0(255));
    }

    #[test]
    fn r616ex_568b40_64bit_shift_matches_byte_shift() {
        assert_eq!(r616ex_568b40(0x1234_5678, 0), (0x1234_5678, 0));
        assert_eq!(r616ex_568b40(0x1234_5678, 1), (0x2468_ACF0, 0));
        assert_eq!(r616ex_568b40(0x1234_5678, 16), (0x5678_0000, 0x1234));
        assert_eq!(r616ex_568b40(0x1234_5678, 31), (0, 0x091A_2B3C));
        assert_eq!(r616ex_568b40(0x1234_5678, 32), (0, 0x1234_5678));
        assert_eq!(r616ex_568b40(0x1234_5678, 33), (0, 0x2468_ACF0));
        assert_eq!(r616ex_568b40(1, 63), (0, 0x8000_0000));
        // Negative a1 sign-extends (the asm uses `sar eax,31` for shift 0 and
        // arithmetic `sar eax,cl` for shifts 1..31).
        assert_eq!(r616ex_568b40(0x8000_0000, 0), (0x8000_0000, 0xFFFF_FFFF));
        assert_eq!(r616ex_568b40(0x8000_0001, 1), (2, 0xFFFF_FFFF));
        assert_eq!(r616ex_568b40(0x8000_0000, 1), (0, 0xFFFF_FFFF));
        // Dump value dword_6813B4=0x123 shifted by 16 is 0x01230000.
        assert_eq!(r616ex_568b40(0x123, 16), (0x0123_0000, 0));
    }

    #[test]
    fn r616ex_56b700_thresholded_argb1555_conversion() {
        assert_eq!(r616ex_56b700_one(0x3FFF_FFFF), 0);
        assert_eq!(r616ex_56b700_one(0x4000_0000), 0x8000);
        assert_eq!(r616ex_56b700_one(0xFFFF_FFFF), 0xFFFF);
        assert_eq!(r616ex_56b700_one(0x005C_59F4), 0);
        assert_eq!(r616ex_56b700_one(0xFF5C_59F4), 0xAD7E);
        assert_eq!(r616ex_56b700_one(0x40FF_0000), 0xFC00);
        assert_eq!(r616ex_56b700_one(0xFF00_0000), 0x8000);
        assert_eq!(r616ex_56b700_one(0x8000_0000), 0x8000);
        let src = [
            0x3FFF_FFFFu32,
            0x4000_0000,
            0xFFFF_FFFF,
            0x005C_59F4,
            0xFF5C_59F4,
            0x40FF_0000,
        ];
        let mut dst = [0xAAAAu16; 6];
        let last = r616ex_56b700(&src, &mut dst);
        assert_eq!(dst, [0, 0x8000, 0xFFFF, 0, 0xAD7E, 0xFC00]);
        assert_eq!(last, 0xFC00);
        // Destination shorter than source: only min(len) entries are touched.
        let mut short = [0xAAAAu16; 2];
        assert_eq!(r616ex_56b700(&src, &mut short), 0x8000);
        assert_eq!(short, [0, 0x8000]);
        assert_eq!(r616ex_56b700(&src, &mut []), 0);
    }

    #[test]
    fn r616ex_56be80_code_map_table() {
        let map = [
            (64u32, 0i32),
            (65, 1),
            (66, 7),
            (67, 4),
            (109, 6),
            (120, 3),
            (122, 0),
            (123, 1),
            (125, 5),
            (126, 2),
            (127, 4),
        ];
        for a in 0u32..=255 {
            let expected = map
                .iter()
                .find(|&&(k, _)| k == a)
                .map(|&(_, v)| v)
                .unwrap_or(-1);
            assert_eq!(r616ex_56be80(a), expected, "byte {a}");
        }
        assert_eq!(r616ex_56be80(63), -1);
        assert_eq!(r616ex_56be80(68), -1);
        assert_eq!(r616ex_56be80(119), -1);
        assert_eq!(r616ex_56be80(121), -1);
        assert_eq!(r616ex_56be80(124), -1);
        assert_eq!(r616ex_56be80(128), -1);
        assert_eq!(r616ex_56be80(0xFFFF_FFFF), -1);
    }

    #[test]
    fn r616ex_558550_sets_socket_options_constants() {
        assert_eq!(R616EX_558550_FIONBIO, 0x8004_667E);
        assert_eq!(R616EX_558550_SOL_SOCKET, 0xFFFF);
        let calls = std::cell::RefCell::new(Vec::new());
        let ret = r616ex_558550(
            0x1234,
            |s, cmd, val| {
                calls.borrow_mut().push(("ioctl", s, cmd, val));
                0
            },
            |s, level, opt, val, len| {
                calls
                    .borrow_mut()
                    .push(("setsockopt", s, level as u32, opt as u32));
                assert_eq!((val, len), (1, 4));
                if level == 6 {
                    0x77
                } else {
                    0
                }
            },
        );
        assert_eq!(ret, 0x77);
        assert_eq!(
            *calls.borrow(),
            vec![
                ("ioctl", 0x1234, 0x8004_667E, 1),
                ("setsockopt", 0x1234, 0xFFFF, 8),
                ("setsockopt", 0x1234, 6, 1),
            ]
        );
    }

    #[test]
    fn r616ex_47fc10_rect_bounds_and_dump_values() {
        // pairfinal dump: dword_821B30=365, dword_821B34=460, flt_726E8C..98=0.0.
        assert!(!r616ex_47fc10(365, 460, 0.0, 0.0, 0.0, 0.0));
        // dialog dump: 359,202; pause dump: 56,103 (same zero bounds).
        assert!(!r616ex_47fc10(359, 202, 0.0, 0.0, 0.0, 0.0));
        assert!(!r616ex_47fc10(56, 103, 0.0, 0.0, 0.0, 0.0));

        assert!(r616ex_47fc10(5, 7, 1.0, 2.0, 8.0, 6.0));
        assert!(!r616ex_47fc10(2, 7, 1.0, 2.0, 8.0, 6.0)); // a1 == a4 -> false
        assert!(!r616ex_47fc10(6, 7, 1.0, 2.0, 8.0, 6.0)); // a1 == a6 -> false
        assert!(!r616ex_47fc10(5, 1, 1.0, 2.0, 8.0, 6.0)); // a2 == a3 -> false
        assert!(!r616ex_47fc10(5, 8, 1.0, 2.0, 8.0, 6.0)); // a2 == a5 -> false
        assert!(!r616ex_47fc10(5, 7, f32::NAN, 2.0, 8.0, 6.0));
        assert!(!r616ex_47fc10(5, 7, 1.0, f32::NAN, 8.0, 6.0));
        assert!(!r616ex_47fc10(-1, 0, -2.0, -1.0, 1.0, 0.5)); // a1 == a4 -> false
        assert!(r616ex_47fc10(-1, 0, -2.0, -1.5, 1.0, 0.5 + 1.0));
    }

    #[test]
    fn r616ex_4f2e40_builds_config_and_calls_register_flush_clear() {
        assert_eq!(R616EX_4F2E40_CFG_BYTES, 0x1C);
        assert_eq!(R616EX_4F2E40_LIST, 0x0082_4444);
        assert_eq!(R616EX_4F2E40_LIST2, 0x0082_4448);
        assert_eq!(R616EX_4F2E40_LIST2_BYTES, 0x8C);
        assert_eq!(R616EX_4F2E40_CFG.len(), 7);
        assert_eq!(R616EX_4F2E40_CFG[1], 0x004F_2EC0);
        assert_eq!(R616EX_4F2E40_CFG[4], 0x1F);
        assert_eq!(R616EX_4F2E40_CFG[5], 0);
        assert_eq!(R616EX_4F2E40_CFG[6], 1);
        assert_eq!(R616EX_4F2E40_CFG[0], 0);
        assert_eq!(R616EX_4F2E40_CFG[2], 0);
        assert_eq!(R616EX_4F2E40_CFG[3], 0);

        let events = std::cell::RefCell::new(Vec::new());
        let ret = r616ex_4f2e40(
            |list, cfg, ecx| {
                events.borrow_mut().push("register");
                assert_eq!(list, 0x0082_4444);
                assert_eq!(cfg, R616EX_4F2E40_CFG);
                assert_eq!(ecx, 0);
            },
            |list| {
                events.borrow_mut().push("flush");
                assert_eq!(list, 0x0082_4444);
            },
            |list2, len| {
                events.borrow_mut().push("clear");
                assert_eq!((list2, len), (0x0082_4448, 0x8C));
                0x99
            },
        );
        assert_eq!(*events.borrow(), vec!["register", "flush", "clear"]);
        assert_eq!(ret, 0x99);
    }

    #[test]
    fn r616ex_576180_lock_guard_returns_slot_field() {
        // pairfinal dump: dword_5C79B0=0, dword_A11EB0[0..16]=0 -> lookup None.
        let mut lock = 0u32;
        let events = std::cell::RefCell::new(Vec::new());
        let ret = r616ex_576180(
            3,
            0x77,
            &mut lock,
            |a2| {
                events.borrow_mut().push(("init", a2));
                0xABC
            },
            |l| events.borrow_mut().push(("enter", l)),
            |l| events.borrow_mut().push(("leave", l)),
            |_| None,
        );
        assert_eq!(ret, 0);
        assert_eq!(lock, 0xABC);
        assert_eq!(
            *events.borrow(),
            vec![("init", 0x77), ("enter", 0xABC), ("leave", 0xABC)]
        );

        // Existing lock: no init; guard true -> field value; enter/leave once.
        let mut lock = 0x55u32;
        let events = std::cell::RefCell::new(Vec::new());
        let ret = r616ex_576180(
            1,
            0x77,
            &mut lock,
            |_| panic!("lock already initialised"),
            |l| events.borrow_mut().push(("enter", l)),
            |l| events.borrow_mut().push(("leave", l)),
            |a1| {
                assert_eq!(a1, 1);
                Some(0x1234)
            },
        );
        assert_eq!(ret, 0x1234);
        assert_eq!(lock, 0x55);
        assert_eq!(*events.borrow(), vec![("enter", 0x55), ("leave", 0x55)]);
    }

    #[test]
    fn r616ex_45b1a0_half_norm_formula() {
        assert_eq!(R616EX_45B1A0_HALF_BITS, 0x3FE0_0000_0000_0000);
        assert_eq!(f64::from_bits(R616EX_45B1A0_HALF_BITS), 0.5);
        // v5=3, v6=2, field=10, r3=5 -> v3=20, v2=4.5, result=42.5.
        assert_eq!(r616ex_45b1a0(3.0, 2.0, 10.0, 5.0), 42.5);
        // 1,1,1,1 -> 0.5*1*1 + 0.5*1*1 = 1.0.
        assert_eq!(r616ex_45b1a0(1.0, 1.0, 1.0, 1.0), 1.0);
        // v5=2.5, v6=1.5, field=3.25, r3=0.75 -> 3.65625 + 2.34375 = 6.0.
        assert_eq!(r616ex_45b1a0(2.5, 1.5, 3.25, 0.75), 6.0);
        assert_eq!(r616ex_45b1a0(0.0, 0.0, 10.0, 5.0), 0.0);
        let got = r616ex_45b1a0(1.234, 5.678, 9.01, 2.345);
        let d = 0.5f64;
        let (a, b, c, r) = (
            1.234f32 as f64,
            5.678f32 as f64,
            9.01f32 as f64,
            2.345f32 as f64,
        );
        let exp = (r * (d * a * a) + b * d * b * c) as f32;
        assert!((got - exp).abs() <= f32::EPSILON * exp.abs().max(1.0));
    }

    #[test]
    fn r616ex_51c4f0_threshold_select_and_call_order() {
        let events = std::cell::RefCell::new(Vec::new());
        let out = r616ex_51c4f0(
            0, // pairfinal dump dword_7C4BEC=0 -> +0x10
            0x123,
            |a, b| events.borrow_mut().push(("534510", a, b)),
            |ecx| {
                events.borrow_mut().push(("42e360", ecx, 0));
                0xAAAA
            },
            || {
                events.borrow_mut().push(("4c00b0", 0, 0));
                0xBBBB
            },
            |a, b| events.borrow_mut().push(("4df6e0", a, b)),
            |a| {
                events.borrow_mut().push(("49ea00", a, 0));
                0xCCCC
            },
        );
        assert_eq!(out.g_853b28, 0x123 + 0x10);
        assert_eq!(out.g_5bf26c, 0xAAAA);
        assert_eq!(out.g_853b24, 0xAAAA);
        assert_eq!(out.ret, 0xCCCC);
        assert_eq!(
            *events.borrow(),
            vec![
                ("534510", 0, 0),
                ("42e360", 1, 0),
                ("4c00b0", 0, 0),
                ("4df6e0", 0xBBBB, 0xBBBB),
                ("49ea00", 27, 0),
            ]
        );

        // dword_7C4BEC >= 2 -> +0x20; pairfinal dword_6813B4=0x123 -> 0x143.
        let out = r616ex_51c4f0(2, 0x123, |_, _| {}, |_| 0, || 0, |_, _| {}, |_| 0);
        assert_eq!(out.g_853b28, 0x143);
        let out = r616ex_51c4f0(1, 0x123, |_, _| {}, |_| 0, || 0, |_, _| {}, |_| 0);
        assert_eq!(out.g_853b28, 0x133);
    }

    #[test]
    fn r616ex_53d570_scans_50_record_field1() {
        assert_eq!(R616EX_53D570_FIELD1.len(), 50);
        assert_eq!(R616EX_53D570_FIELD1[0], 6);
        assert_eq!(R616EX_53D570_FIELD1[2], 41);
        assert_eq!(R616EX_53D570_FIELD1[20], 49);
        assert_eq!(R616EX_53D570_FIELD1[22], 33);
        assert_eq!(R616EX_53D570_FIELD1[23], 0);
        assert_eq!(R616EX_53D570_FIELD1[24], 0);
        assert_eq!(R616EX_53D570_FIELD1[49], 0);
        assert_eq!(
            R616EX_53D570_RECORD0,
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
        let f = &R616EX_53D570_FIELD1;
        assert_eq!(r616ex_53d570(0, 6, f, f), 0);
        assert_eq!(r616ex_53d570(0, 41, f, f), 2);
        assert_eq!(r616ex_53d570(0, 49, f, f), 20);
        assert_eq!(r616ex_53d570(0, 33, f, f), 22);
        assert_eq!(r616ex_53d570(0, 0, f, f), 23);
        assert_eq!(r616ex_53d570(1, 6, f, f), 0);
        assert_eq!(r616ex_53d570(0, 999, f, f), -1);
        assert_eq!(r616ex_53d570(2, 6, f, f), 0);
        // Selection: a1==1 uses table1, any other a1 uses table0.
        let mut t0 = [0u32; 50];
        let mut t1 = [0u32; 50];
        t0[3] = 7;
        t1[5] = 9;
        assert_eq!(r616ex_53d570(0, 9, &t0, &t1), -1);
        assert_eq!(r616ex_53d570(1, 9, &t0, &t1), 5);
        assert_eq!(r616ex_53d570(1, 7, &t0, &t1), -1);
    }

    #[test]
    fn r616ex_57cc40_format_stride_rounding() {
        assert_eq!(R616EX_57CC40_BPP[0x40], 4);
        assert_eq!(R616EX_57CC40_BPP[0x41], 8);
        assert_eq!(R616EX_57CC40_BPP[0x42], 15);
        assert_eq!(R616EX_57CC40_BPP[0x43], 24);
        assert_eq!(R616EX_57CC40_BPP[0x2A], 32);
        assert_eq!(R616EX_57CC40_BPP[0x2D], 15);
        assert_eq!(R616EX_57CC40_BPP[0x7A], 4);
        assert_eq!(R616EX_57CC40_BPP[0x7E], 15);
        assert_eq!(R616EX_57CC40_BPP[0x7F], 24);
        assert_eq!(R616EX_57CC40_BPP[0x6D], 16);
        assert_eq!(R616EX_57CC40_BPP[0x00], 0);

        // 0x40..0x4F use the 16-bit rounding branch ((v3+15)&~15)>>3.
        assert_eq!(r616ex_57cc40(0x40, 3), 2); // 3*4=12 -> 16 bits -> 2 bytes
        assert_eq!(r616ex_57cc40(0x41, 3), 4); // 3*8=24 -> 32 bits -> 4 bytes
        assert_eq!(r616ex_57cc40(0x42, 2), 4); // 2*16=32 -> 4 bytes
        assert_eq!(r616ex_57cc40(0x43, 2), 6); // 2*24=48 -> 6 bytes
                                               // Other tags use the 8-bit rounding branch ((v3+7)&~7)>>3.
        assert_eq!(r616ex_57cc40(0x2D, 2), 4); // 2*16=32 -> 4
        assert_eq!(r616ex_57cc40(0x2A, 3), 12); // 3*32=96 -> 12
        assert_eq!(r616ex_57cc40(0x7A, 3), 2); // 3*4=12 -> 16 bits -> 2
        assert_eq!(r616ex_57cc40(0x7E, 3), 6); // 3*16=48 -> 6
        assert_eq!(r616ex_57cc40(0x7F, 3), 9); // 3*24=72 -> 9
                                               // 0x7B is the raw high-word escape.
        assert_eq!(r616ex_57cc40(0x7B, 0x1234), 0x1234);
        assert_eq!(r616ex_57cc40(0x7B, -1), -1);
        // Zero bpp -> 0.
        assert_eq!(r616ex_57cc40(0x00, 5), 0);
        // The high nibble of the low byte only matters for the 0x40 branch.
        assert_eq!(r616ex_57cc40(0x140, 3), 2);
    }
}
