//! Round 616 Batch FA -- dump-numeric alignment of 14 functions (109-118 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! The dump globals/tables quoted in the tests were read through the same kit.
//! No image or perceptual metric is used.

#![allow(dead_code)]

/// Dump order used by every `R616FA_*` per-dump array.
pub const R616FA_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R616FA_NAMES: [&str; 14] = [
    "sub_56BB50",
    "sub_575E40",
    "sub_52DAA0",
    "sub_47C6B0",
    "sub_4AA090",
    "sub_4F22B0",
    "sub_56FA60",
    "sub_5644AC",
    "sub_43DDE0",
    "sub_466E10",
    "sub_41BBC0",
    "sub_54A448",
    "sub_5709C0",
    "sub_442960",
];

pub const R616FA_EAS: [u32; 14] = [
    0x0056BB50, 0x00575E40, 0x0052DAA0, 0x0047C6B0, 0x004AA090, 0x004F22B0, 0x0056FA60, 0x005644AC,
    0x0043DDE0, 0x00466E10, 0x0041BBC0, 0x0054A448, 0x005709C0, 0x00442960,
];

pub const R616FA_SIZES: [u16; 14] = [
    109, 109, 110, 111, 111, 112, 112, 113, 114, 115, 117, 117, 117, 118,
];

pub const R616FA_CODE_SHA256: [&str; 14] = [
    "4eb5599224c8149ef4ecc6b37f30da32ce01059acf6b6159472db6c33e70e58f",
    "ce8c9fb0f792d82acb596832ff7c75ab64e981153fd3bfd77ed70bbbd7c83f27",
    "1e58f678d081c4c1760debaab5fef79caefe706ba8dc022a5aebf4c75297cc85",
    "3c1d2978afcf4f21f9641aa19572f3c02443c7f2735a5d5d7d2cf0c551541e3d",
    "e45497bd552ecbc6d2fcbf39ed5096b6f8f5a73aa7f13d454c1ec8a49f3b8c2e",
    "75f8a1571f051bdc6bbb64a35f2f1f71ad6a1fe51b63917958818ea9c0e4ba25",
    "e02739f99b1257bcfa4055045723a74c5ecde45e2b052428823d90c551529e17",
    "ac1ec2c5c9b19a0a113714f20fa1ed60f9e37b2ab9277f2b6d1972b57a104235",
    "a36328c3b6d494cc44d95e797bf79c15bad3235eb25b0837943ea6f42bace298",
    "72f5a49f8e918b191827822bb867111f1e6bd1b83c5672efed21a8df0835d8e1",
    "73793268fda0f92c3f50783578517f0496cf4719fed64b649d26b36a041da192",
    "f7a40a0efa43caece700bcddb4d7d96cf87f865dab6522481279300e11e13f9b",
    "d7414822bd0cf7a706748fb1ac4af502157ea463903f45263e91abf2bfad525c",
    "1f526e216aae5e517afb409a47a77d398a33abdc4c89260a3487ff2c1cebdf2e",
];

pub const R616FA_CODE_FNV64: [u64; 14] = [
    0x87D12F6151415EB4,
    0x69029B01645A4B1B,
    0x150679F754C5C87F,
    0xF05DFDDC79CDAED5,
    0x4D8DBF88C398E1A2,
    0xEFBBE6CBA88A9E08,
    0x26D47738E7CD3BB3,
    0xC3DB0807B172B533,
    0xABD7A987130042C0,
    0x04BB0239D0999D30,
    0x15B9C550B4A4B0C1,
    0xD31E964B714CE109,
    0x2D97D5ED998D4731,
    0x2055DE59F27ECE98,
];

pub const R616FA_CODE: [&[u8]; 14] = [
    &[
        0x51, 0x56, 0x57, 0x55, 0x83, 0xEC, 0x04, 0x89, 0xC1, 0x89, 0x1C, 0x24, 0x8B, 0x34, 0x24,
        0x31, 0xDB, 0x85, 0xF6, 0x7E, 0x48, 0x66, 0x8B, 0x01, 0x8B, 0x2D, 0x80, 0x6D, 0x5C, 0x00,
        0x25, 0xFF, 0xFF, 0x00, 0x00, 0x39, 0xE8, 0x74, 0x3E, 0x89, 0xC7, 0x89, 0xC6, 0xC1, 0xFF,
        0x0A, 0xC1, 0xFE, 0x05, 0x83, 0xE0, 0x1F, 0x83, 0xE7, 0x1F, 0x83, 0xE6, 0x1F, 0xC1, 0xE7,
        0x13, 0xC1, 0xE6, 0x0B, 0x81, 0xCF, 0x00, 0x00, 0x00, 0xFF, 0xC1, 0xE0, 0x03, 0x09, 0xFE,
        0x09, 0xC6, 0x89, 0x32, 0x8B, 0x3C, 0x24, 0x83, 0xC1, 0x02, 0x43, 0x83, 0xC2, 0x04, 0x39,
        0xFB, 0x7C, 0xB8, 0x83, 0xC4, 0x04, 0x5D, 0x5F, 0x5E, 0x59, 0xC3, 0xC7, 0x02, 0x00, 0x00,
        0x00, 0x00, 0xEB, 0xE2,
    ],
    &[
        0x51, 0x56, 0x57, 0x89, 0xC6, 0x89, 0xD7, 0x83, 0x3D, 0xB0, 0x79, 0x5C, 0x00, 0x00, 0x75,
        0x0A, 0xE8, 0x3B, 0xF6, 0xFD, 0xFF, 0xA3, 0xB0, 0x79, 0x5C, 0x00, 0xA1, 0xB0, 0x79, 0x5C,
        0x00, 0x50, 0xFF, 0x15, 0xF0, 0xF4, 0x58, 0x00, 0x89, 0xF0, 0xE8, 0x43, 0xFB, 0xFF, 0xFF,
        0x85, 0xC0, 0x74, 0x0B, 0x89, 0xF0, 0xE8, 0x68, 0x03, 0x00, 0x00, 0x39, 0xF8, 0x7D, 0x14,
        0x31, 0xDB, 0xA1, 0xB0, 0x79, 0x5C, 0x00, 0x50, 0xFF, 0x15, 0xD0, 0xF5, 0x58, 0x00, 0x89,
        0xD8, 0x5F, 0x5E, 0x59, 0xC3, 0x89, 0xFA, 0x89, 0xF0, 0xE8, 0x67, 0x00, 0x00, 0x00, 0x89,
        0xC3, 0xA1, 0xB0, 0x79, 0x5C, 0x00, 0x50, 0xFF, 0x15, 0xD0, 0xF5, 0x58, 0x00, 0x89, 0xD8,
        0x5F, 0x5E, 0x59, 0xC3,
    ],
    &[
        0x53, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x8B, 0x45,
        0xF0, 0x8D, 0x5D, 0xFC, 0x8D, 0x55, 0xF8, 0xE8, 0x45, 0xEC, 0xFF, 0xFF, 0x85, 0xC0, 0x74,
        0x14, 0x68, 0x2B, 0xF4, 0x59, 0x00, 0xE8, 0x17, 0x36, 0xED, 0xFF, 0x83, 0xC4, 0x04, 0x31,
        0xC0, 0x89, 0xEC, 0x5D, 0x5B, 0xC3, 0x83, 0x7D, 0xF4, 0x01, 0x7C, 0x0B, 0x8B, 0x45, 0xF4,
        0x8B, 0x55, 0xF8, 0x3B, 0x42, 0x1C, 0x7E, 0x14, 0x68, 0x55, 0xF4, 0x59, 0x00, 0xE8, 0xF2,
        0x35, 0xED, 0xFF, 0x83, 0xC4, 0x04, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5B, 0xC3, 0x8B, 0x55,
        0xF4, 0xC1, 0xE2, 0x04, 0x8B, 0x45, 0xF8, 0x8B, 0x58, 0x18, 0x8D, 0x42, 0xF0, 0x01, 0xD8,
        0x89, 0xEC, 0x5D, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0xB8, 0x21, 0x02, 0x00, 0x00, 0xE8, 0xC0, 0x39, 0x0B,
        0x00, 0xA3, 0x7C, 0xC5, 0x68, 0x00, 0xB8, 0x14, 0x02, 0x00, 0x00, 0xE8, 0xB1, 0x39, 0x0B,
        0x00, 0xA3, 0x80, 0xC5, 0x68, 0x00, 0xB8, 0x2E, 0x03, 0x00, 0x00, 0xE8, 0xA2, 0x39, 0x0B,
        0x00, 0xA3, 0x84, 0xC5, 0x68, 0x00, 0xB8, 0xFD, 0x02, 0x00, 0x00, 0xE8, 0x93, 0x39, 0x0B,
        0x00, 0x6A, 0xFF, 0x68, 0x70, 0xC8, 0x47, 0x00, 0x6A, 0x01, 0x6A, 0x1D, 0xB9, 0x84, 0xC5,
        0x68, 0x00, 0x68, 0x6E, 0x3C, 0x7C, 0x00, 0xBB, 0x02, 0x00, 0x00, 0x00, 0xBA, 0x7C, 0xC5,
        0x68, 0x00, 0x6A, 0x00, 0xA3, 0x88, 0xC5, 0x68, 0x00, 0x89, 0xD8, 0xE8, 0xD6, 0x59, 0x00,
        0x00, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x8B, 0x00,
        0x83, 0xF8, 0x08, 0x72, 0x4F, 0x76, 0x12, 0x83, 0xF8, 0x0C, 0x74, 0x1B, 0xEB, 0x3F, 0x8B,
        0x45, 0xF8, 0x8B, 0x40, 0x60, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0x8B, 0x45, 0xF8, 0x8B, 0x80,
        0xB0, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0xE8, 0x85, 0x84, 0xFE, 0xFF, 0x89,
        0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xBA, 0x48, 0x81, 0x59, 0x00, 0x8B, 0x40, 0x14, 0xE8, 0xA2,
        0xD4, 0x09, 0x00, 0x85, 0xC0, 0x75, 0x0A, 0xB8, 0x4F, 0x81, 0x59, 0x00, 0x89, 0xEC, 0x5D,
        0x5A, 0xC3, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0x83, 0xF8, 0x06, 0x74, 0xB5, 0x31,
        0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x66, 0x83, 0x3D, 0x0C, 0x65, 0x82, 0x00, 0x00, 0x0F, 0x84, 0x5B,
        0x00, 0x00, 0x00, 0x66, 0x83, 0x3D, 0x0E, 0x65, 0x82, 0x00, 0x00, 0x75, 0x51, 0x83, 0x3D,
        0xD4, 0x44, 0x82, 0x00, 0x00, 0x75, 0x48, 0x83, 0x3D, 0x18, 0x65, 0x82, 0x00, 0x03, 0x75,
        0x3F, 0x83, 0x3D, 0x1C, 0x65, 0x82, 0x00, 0x02, 0x74, 0x2C, 0xA1, 0x00, 0x3E, 0x82, 0x00,
        0xE8, 0x3F, 0x05, 0x00, 0x00, 0x89, 0xC2, 0xC1, 0xE0, 0x02, 0x29, 0xD0, 0xC1, 0xE0, 0x02,
        0x29, 0xD0, 0x83, 0x3C, 0x85, 0x1C, 0x3E, 0x82, 0x00, 0x00, 0x74, 0x0C, 0xB8, 0x48, 0x3D,
        0x82, 0x00, 0xE8, 0xAF, 0x4E, 0x06, 0x00, 0x85, 0xC0, 0xC7, 0x05, 0xD4, 0x44, 0x82, 0x00,
        0x01, 0x00, 0x00, 0x00, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x56, 0x89, 0xD1, 0x89, 0xDE, 0x8B, 0x50, 0x30, 0x85, 0xD2, 0x74, 0x0A, 0x83, 0xFA,
        0x01, 0x74, 0x20, 0x31, 0xC0, 0x5E, 0x59, 0xC3, 0x89, 0xF2, 0x8B, 0x58, 0x34, 0x89, 0xC8,
        0xE8, 0xDD, 0x8B, 0xFD, 0xFF, 0x31, 0xC0, 0x66, 0x8B, 0x41, 0x02, 0x50, 0xE8, 0xA1, 0xED,
        0x01, 0x00, 0x5E, 0x59, 0xC3, 0xBB, 0x04, 0x00, 0x00, 0x00, 0x8D, 0x41, 0x02, 0x89, 0xF2,
        0xE8, 0xBF, 0x8B, 0xFD, 0xFF, 0xBB, 0x06, 0x00, 0x00, 0x00, 0x8D, 0x56, 0x04, 0x8D, 0x41,
        0x06, 0xE8, 0xAF, 0x8B, 0xFD, 0xFF, 0xBB, 0x02, 0x00, 0x00, 0x00, 0x8D, 0x56, 0x0A, 0x8D,
        0x41, 0x0C, 0xE8, 0x9F, 0x8B, 0xFD, 0xFF, 0x31, 0xC0, 0x66, 0x8B, 0x41, 0x0C, 0x50, 0xE8,
        0x63, 0xED, 0x01, 0x00, 0x5E, 0x59, 0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0x55, 0x83, 0xEC, 0x14, 0x89, 0x44, 0x24, 0x10, 0x89, 0xD6, 0x89, 0xDF,
        0x89, 0x04, 0x24, 0x8A, 0x50, 0x03, 0xBD, 0xFF, 0xFF, 0xFF, 0xFF, 0xF6, 0xC2, 0x02, 0x75,
        0x37, 0x83, 0xC0, 0x04, 0x89, 0x04, 0x24, 0x8D, 0x4C, 0x24, 0x0C, 0x8D, 0x5C, 0x24, 0x08,
        0x8D, 0x54, 0x24, 0x04, 0x89, 0xE0, 0xE8, 0xEC, 0x54, 0x01, 0x00, 0x85, 0xC0, 0x74, 0x1F,
        0x81, 0x7C, 0x24, 0x04, 0xFD, 0x00, 0x00, 0x00, 0x75, 0xDF, 0x8B, 0x04, 0x24, 0x89, 0xFB,
        0x89, 0xF2, 0xE8, 0x82, 0x55, 0x01, 0x00, 0x89, 0xC5, 0xEB, 0xCF, 0x83, 0xC0, 0x08, 0xEB,
        0xC7, 0x85, 0xED, 0x7C, 0x08, 0x8B, 0x44, 0x24, 0x10, 0x80, 0x48, 0x03, 0x01, 0x89, 0xE8,
        0x83, 0xC4, 0x14, 0x5D, 0x5F, 0x5E, 0x59, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xE8, 0x9E,
        0xFF, 0xFF, 0xFF, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x75, 0x07, 0xC7, 0x45, 0xF8,
        0x02, 0x00, 0x00, 0x00, 0x31, 0xDB, 0x89, 0x5D, 0xF0, 0xEB, 0x06, 0x8B, 0x45, 0xF0, 0xFF,
        0x45, 0xF0, 0x83, 0x7D, 0xF0, 0x20, 0x7D, 0x0F, 0x8B, 0x55, 0xF0, 0x8B, 0x45, 0xF8, 0x89,
        0x04, 0x95, 0xF0, 0x0E, 0x66, 0x00, 0xEB, 0xE5, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x31,
        0xC0, 0xE8, 0x5F, 0xFF, 0xFF, 0xFF, 0x89, 0x45, 0xF4, 0x83, 0x7D, 0xF4, 0x00, 0x74, 0x12,
        0x8B, 0x55, 0xFC, 0x8B, 0x45, 0xF4, 0x89, 0x04, 0x95, 0xF0, 0x0E, 0x66, 0x00, 0x8B, 0x45,
        0xF4, 0xEB, 0xDB, 0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xBB,
        0x40, 0x16, 0x00, 0x00, 0xBA, 0x28, 0x4A, 0x68, 0x00, 0xE8, 0x33, 0x18, 0x0E, 0x00, 0xE8,
        0x5E, 0x00, 0x00, 0x00, 0xA1, 0x28, 0x4A, 0x68, 0x00, 0x83, 0xF8, 0x01, 0x72, 0x07, 0x76,
        0x37, 0x83, 0xF8, 0x02, 0x74, 0x39, 0xA1, 0x54, 0x6D, 0x9E, 0x00, 0xBB, 0xA0, 0x76, 0x46,
        0x00, 0xA3, 0x60, 0x60, 0x68, 0x00, 0xA3, 0x5C, 0x60, 0x68, 0x00, 0x31, 0xD2, 0xA1, 0x34,
        0x60, 0x68, 0x00, 0x89, 0x15, 0x64, 0x60, 0x68, 0x00, 0x8B, 0x15, 0x38, 0x60, 0x68, 0x00,
        0xE8, 0x01, 0xB2, 0x01, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3, 0xE8, 0xA6, 0x01, 0x00,
        0x00, 0xEB, 0xC7, 0xE8, 0xFF, 0x17, 0x00, 0x00, 0xEB, 0xC0,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xF6, 0x80,
        0xA8, 0x05, 0x00, 0x00, 0x08, 0x74, 0x5A, 0xA1, 0x5C, 0x3B, 0x85, 0x00, 0x8B, 0x55, 0xFC,
        0x3B, 0x82, 0xD0, 0x05, 0x00, 0x00, 0x7E, 0x4A, 0x8B, 0x45, 0xFC, 0x80, 0xA0, 0xA8, 0x05,
        0x00, 0x00, 0xF7, 0x8B, 0x45, 0xFC, 0x8B, 0x80, 0xF4, 0x05, 0x00, 0x00, 0x83, 0xF8, 0x01,
        0x72, 0x30, 0x76, 0x0A, 0x83, 0xF8, 0x02, 0x74, 0x17, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0x8B,
        0x45, 0xFC, 0xC7, 0x80, 0xF4, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D,
        0x5A, 0xC3, 0x8B, 0x45, 0xFC, 0xC7, 0x80, 0xF4, 0x05, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00,
        0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0x85, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x52, 0x89, 0xC2, 0x80, 0x3D, 0x70, 0xF3, 0x9E, 0x00, 0x00, 0x75, 0x08, 0xB8, 0xF6,
        0xFF, 0xFF, 0xFF, 0x5A, 0x59, 0xC3, 0x89, 0xD0, 0xE8, 0x60, 0xF8, 0xFF, 0xFF, 0x89, 0xC1,
        0x85, 0xC0, 0x74, 0x4B, 0x56, 0x89, 0xD0, 0xE8, 0x56, 0x00, 0x00, 0x00, 0xE8, 0xB9, 0xFC,
        0xFF, 0xFF, 0x83, 0xF8, 0x01, 0x75, 0x14, 0x53, 0xB8, 0x68, 0xA0, 0x54, 0x00, 0x31, 0xDB,
        0xE8, 0xB7, 0x02, 0x00, 0x00, 0x89, 0x1D, 0xAC, 0xF3, 0x9E, 0x00, 0x5B, 0x8B, 0x41, 0x0C,
        0xE8, 0x84, 0xBE, 0x01, 0x00, 0x80, 0x79, 0x18, 0x00, 0x75, 0x08, 0x8B, 0x41, 0x04, 0xE8,
        0x1A, 0x34, 0xFE, 0xFF, 0x31, 0xF6, 0x31, 0xC0, 0x89, 0x34, 0x95, 0xC4, 0x6F, 0x9E, 0x00,
        0x5E, 0x5A, 0x59, 0xC3, 0xB8, 0xF8, 0xFF, 0xFF, 0xFF, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x56, 0x57, 0x55, 0x83, 0xEC, 0x04, 0x89, 0xC7, 0x89, 0xD5, 0x31, 0xD2, 0x8D,
        0xB0, 0x88, 0x00, 0x00, 0x00, 0x89, 0x14, 0x24, 0x8B, 0x87, 0x84, 0x00, 0x00, 0x00, 0x8B,
        0x0C, 0x24, 0x48, 0x39, 0xC8, 0x76, 0x45, 0x8A, 0x0C, 0x24, 0xB8, 0x01, 0x00, 0x00, 0x00,
        0x8B, 0x5F, 0x50, 0xD3, 0xE0, 0x85, 0xD8, 0x75, 0x09, 0x8B, 0x14, 0x24, 0x42, 0x83, 0xC6,
        0x64, 0xEB, 0xD5, 0x6B, 0x0C, 0x24, 0x64, 0x89, 0xF3, 0x89, 0xEA, 0x8B, 0x47, 0x04, 0xE8,
        0x91, 0x68, 0xFE, 0xFF, 0x85, 0xC0, 0x74, 0xE3, 0xA1, 0x74, 0x57, 0x5C, 0x00, 0x89, 0x84,
        0x39, 0xE4, 0x00, 0x00, 0x00, 0x89, 0xF0, 0x83, 0xC4, 0x04, 0x5D, 0x5F, 0x5E, 0x59, 0x5B,
        0xC3, 0x31, 0xC0, 0x83, 0xC4, 0x04, 0x5D, 0x5F, 0x5E, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8,
        0xBA, 0x5D, 0x2D, 0x59, 0x00, 0xE8, 0x07, 0xC5, 0x03, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45,
        0xFC, 0x80, 0x48, 0x08, 0x01, 0x8B, 0x15, 0x04, 0x4D, 0x7C, 0x00, 0x83, 0xFA, 0x05, 0x7C,
        0x13, 0x8D, 0x42, 0xFB, 0xE8, 0xBA, 0x00, 0x03, 0x00, 0x85, 0xC0, 0x74, 0x07, 0x8B, 0x45,
        0xFC, 0x80, 0x60, 0x08, 0xFE, 0x8B, 0x45, 0xF8, 0xBA, 0x66, 0x2D, 0x59, 0x00, 0xE8, 0xD2,
        0xC4, 0x03, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8A, 0x58, 0x08, 0x80, 0xCB, 0x01,
        0x8B, 0x0D, 0x04, 0x4D, 0x7C, 0x00, 0x88, 0x58, 0x08, 0x83, 0xF9, 0x05, 0x7C, 0x07, 0x8B,
        0x45, 0xFC, 0x80, 0x60, 0x08, 0xFE, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
];

pub const R616FA_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[],
    &[
        (16, 0x00555490),
        (40, 0x005759B0),
        (51, 0x005761E0),
        (84, 0x00575F00),
    ],
    &[(22, 0x0052C700), (36, 0x004010E0), (73, 0x004010E0)],
    &[
        (11, 0x00530080),
        (26, 0x00530080),
        (41, 0x00530080),
        (56, 0x00530080),
        (101, 0x004820F0),
    ],
    &[(54, 0x00492550), (73, 0x00547580)],
    &[(60, 0x004F2830), (92, 0x005571C0)],
    &[
        (30, 0x00548660),
        (42, 0x0058E830),
        (60, 0x00548660),
        (76, 0x00548660),
        (92, 0x00548660),
        (104, 0x0058E830),
    ],
    &[(51, 0x005799D0), (77, 0x00579A80)],
    &[(13, 0x0043DD90), (76, 0x0043DD90)],
    &[
        (24, 0x00548660),
        (29, 0x00466E90),
        (90, 0x00482070),
        (101, 0x00467020),
        (108, 0x00468680),
    ],
    &[],
    &[
        (23, 0x00549CC4),
        (37, 0x0054A4C8),
        (42, 0x0054A130),
        (60, 0x0054A740),
        (75, 0x0056631C),
        (89, 0x0052D8C0),
    ],
    &[(74, 0x005572A0)],
    &[(20, 0x0047EE80), (49, 0x00472A50), (73, 0x0047EE80)],
];

/// Dump values of `dword_9E6D50` (same seven-dump order).
pub const R616FA_9E6D50: [u32; 7] = [4067, 3961, 3963, 4528, 4528, 2331, 5713];
/// Dump values of `dword_9E6D54` (same seven-dump order).
pub const R616FA_9E6D54: [u32; 7] = [4066, 3960, 3962, 4527, 4527, 2328, 5712];
/// Dump values of `dword_853B5C` (same seven-dump order).
pub const R616FA_853B5C: [u32; 7] = [559, 466, 468, 669, 674, 0, 470];
/// Dump values of `dword_7C4D04` (same seven-dump order).
pub const R616FA_7C4D04: [u32; 7] = [2, 2, 2, 2, 2, 2, 2];
/// Dump values of `dword_5C5774` (same seven-dump order).
pub const R616FA_5C5774: [u32; 7] = [450, 450, 450, 450, 450, 450, 450];

/// Decode the `call rel32` target at `off` in a dumped body.
pub fn r616fa_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let end = off.checked_add(5)?;
    if code.get(off..end)?.first() != Some(&0xE8) {
        return None;
    }
    let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
    Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
}

fn r616fa_fnv64(data: &[u8]) -> u64 {
    let mut h = 0xCBF2_9CE4_8422_2325u64;
    for &b in data {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

// ===========================================================================
// 0x0056BB50 -- 109 B: 16-bit 555 pixel key -> XRGB8888.
// ===========================================================================

/// `dword_5C6D80` is 0 in all seven dumps: zero words are the transparent key.
pub const R616FA_56BB50_KEY: u32 = 0;

/// Dump u16 inputs: 0x9E6D50=0x0FE3, 0x5C59F4=0xB700, 0x5C59F6=0x0055,
/// 0x7C3D00=100, plus zero and 0xFFFF.
pub const R616FA_56BB50_SRC: [u16; 6] = [0x0000, 0x0FE3, 0xB700, 0x0055, 0x0064, 0xFFFF];

/// Expected XRGB8888 words (alpha forced to 0xFF, red in bits 16..23).
pub const R616FA_56BB50_DST: [u32; 6] = [
    0x0000_0000,
    0xFF18_F818,
    0xFF68_C000,
    0xFF00_10A8,
    0xFF00_1820,
    0xFFF8_F8F8,
];

/// `sub_56BB50` @ 0x0056BB50 (eax=src, edx=dst, ebx=count).
///
/// Each `u16` word equal to the transparent key writes 0; otherwise the 5-bit
/// fields are widened to 8 bits (`r<<3`, `g<<11`, `b<<19`) with alpha 0xFF.
/// The return value is the last iteration's `(word & 0x1F) << 3` (or the key).
pub fn r616fa_56bb50(src: &[u16], dst: &mut [u32], count: u32, key: u32) -> u32 {
    let n = (count as usize).min(src.len()).min(dst.len());
    let mut ret = 0u32;
    for i in 0..n {
        let v = src[i] as u32;
        if v == key {
            dst[i] = 0;
            ret = v;
        } else {
            let r = (v & 0x1F) << 3;
            dst[i] = r | 0xFF00_0000 | (((v >> 5) & 0x1F) << 11) | (((v >> 10) & 0x1F) << 19);
            ret = r;
        }
    }
    ret
}

// ===========================================================================
// 0x00575E40 -- 109 B: critical-section guarded queue work dispatch.
// ===========================================================================

/// `dword_5C79B0` (critical-section handle) is 0 in all seven dumps.
pub const R616FA_575E40_CS_INIT: u32 = 0;

/// `sub_575E40` @ 0x00575E40 (eax=a1, edx=a2, ecx=a3).
///
/// Lazy-init `dword_5C79B0 = sub_555490(a3)` when zero, then
/// `EnterCriticalSection`, test `sub_5759B0(a1) && sub_5761E0(a1) >= a2`;
/// on success call `sub_575F00(a1, a2)`, always `LeaveCriticalSection`.
pub fn r616fa_575e40<I, E, G, T, W, L>(
    a1: u32,
    a2: i32,
    a3: u32,
    cs: &mut u32,
    mut init: I,
    mut enter: E,
    mut guard: G,
    mut get_time: T,
    mut work: W,
    mut leave: L,
) -> i32
where
    I: FnMut(u32) -> u32,
    E: FnMut(u32),
    G: FnMut(u32) -> bool,
    T: FnMut(u32) -> i32,
    W: FnMut(u32, i32) -> i32,
    L: FnMut(u32),
{
    if *cs == 0 {
        *cs = init(a3);
    }
    let handle = *cs;
    enter(handle);
    let ret = if guard(a1) && get_time(a1) >= a2 {
        work(a1, a2)
    } else {
        0
    };
    leave(handle);
    ret
}

// ===========================================================================
// 0x0052DAA0 -- 110 B: stream tap table lookup (1-based).
// ===========================================================================

pub const R616FA_52DAA0_MSG_HANDLE_PTR: u32 = 0x0059_F42B;
pub const R616FA_52DAA0_MSG_TAP_PTR: u32 = 0x0059_F455;
pub const R616FA_52DAA0_MSG_HANDLE: &[u8] = b"STREAM_taphandle - invalid stream handle\n";
pub const R616FA_52DAA0_MSG_TAP: &[u8] = b"STREAM_taphandle - invalid tap number\n";
pub const R616FA_52DAA0_MSG_HANDLE_FNV64: u64 = 0xFC03_F850_EF58_6373;
pub const R616FA_52DAA0_MSG_TAP_FNV64: u64 = 0x73B7_A3A8_0428_58E1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R616fa52daa0TapTable {
    pub base: u32,
    pub count: u32,
}

/// `sub_52DAA0` @ 0x0052DAA0 (eax=a1 handle, edx=1-based tap number).
///
/// `sub_52C700(a1, &out_edx, &out_ebx)` returns nonzero on a bad handle and
/// reports `0x59F42B`; otherwise `a2` must be in `1..=[table+0x1C]` and the
/// result is `[table+0x18] + 16*a2 - 16`, else report `0x59F455` and return 0.
pub fn r616fa_52daa0<L, E>(a2: i32, lookup: L, mut report: E) -> u32
where
    L: FnOnce() -> Option<R616fa52daa0TapTable>,
    E: FnMut(u32),
{
    match lookup() {
        None => {
            report(R616FA_52DAA0_MSG_HANDLE_PTR);
            0
        }
        Some(t) => {
            if a2 >= 1 && a2 <= t.count as i32 {
                t.base.wrapping_add((a2 as u32) << 4).wrapping_sub(16)
            } else {
                report(R616FA_52DAA0_MSG_TAP_PTR);
                0
            }
        }
    }
}

// ===========================================================================
// 0x0047C6B0 -- 111 B: four string-resource allocations + registration.
// ===========================================================================

pub const R616FA_47C6B0_ALLOC_IDS: [u32; 4] = [0x221, 0x214, 0x32E, 0x2FD];
pub const R616FA_47C6B0_TABLE_PTR: u32 = 0x007C_3C6E;
pub const R616FA_47C6B0_TABLE_LEN: usize = 29;
pub const R616FA_47C6B0_TABLE_FNV64: u64 = 0x5785_53B8_3D4C_9CEF;
pub const R616FA_47C6B0_CALLBACK: u32 = 0x0047_C870;
pub const R616FA_47C6B0_FLAG: u32 = 1;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R616fa47c6b0Call {
    pub eax: u32,
    pub edx: u32,
    pub ecx: u32,
    pub ebx: u32,
    pub stack: [u32; 6],
}

/// `sub_47C6B0` @ 0x0047C6B0 (`this` in eax).
///
/// Four `sub_530080` calls with 0x221/0x214/0x32E/0x2FD are stored in
/// `68C57C/68C580/68C584/68C588`; then
/// `sub_4820F0(eax=2, edx=68C57C, ecx=68C584, ebx=2, stack=[0,7C3C6E,0x1D,1,
/// 0x47C870,0xFFFFFFFF])` is called and its result returned.
pub fn r616fa_47c6b0<A, R>(mut alloc: A, mut register: R) -> (u32, [u32; 4], R616fa47c6b0Call)
where
    A: FnMut(u32) -> u32,
    R: FnMut(&R616fa47c6b0Call) -> u32,
{
    let mut globals = [0u32; 4];
    for i in 0..4 {
        globals[i] = alloc(R616FA_47C6B0_ALLOC_IDS[i]);
    }
    let call = R616fa47c6b0Call {
        eax: 2,
        edx: 0x0068_C57C,
        ecx: 0x0068_C584,
        ebx: 2,
        stack: [
            0,
            R616FA_47C6B0_TABLE_PTR,
            0x1D,
            R616FA_47C6B0_FLAG,
            R616FA_47C6B0_CALLBACK,
            0xFFFF_FFFF,
        ],
    };
    let ret = register(&call);
    (ret, globals, call)
}

// ===========================================================================
// 0x004AA090 -- 111 B: car kind -> texture/name pointer.
// ===========================================================================

pub const R616FA_4AA090_MAINCR_PTR: u32 = 0x0059_8148;
pub const R616FA_4AA090_CR_CIRC_PTR: u32 = 0x0059_814F;
pub const R616FA_4AA090_MAINCR: &[u8] = b"maincr";
pub const R616FA_4AA090_CR_CIRC: &[u8] = b"Cr_Circ";
pub const R616FA_4AA090_MAINCR_FNV64: u64 = 0xA984_3A73_E8EF_C2B9;
pub const R616FA_4AA090_CR_CIRC_FNV64: u64 = 0x7B5F_DBE6_755A_4816;

/// `sub_4AA090` @ 0x004AA090 (eax=a1 record).
///
/// `kind=*a1`: 6 -> `[a1+0x60]`, 8 -> `[a1+0xB0]`; 12 -> `sub_492550()`'s
/// object name at `+0x14` compared with "maincr", equal returns "Cr_Circ"
/// (`0x59814F`); every other kind returns null.
pub fn r616fa_4aa090<F>(
    kind: u32,
    field_60: u32,
    field_b0: u32,
    mut name_is_maincr: F,
) -> Option<u32>
where
    F: FnMut(&[u8]) -> bool,
{
    if kind < 8 {
        if kind == 6 {
            Some(field_60)
        } else {
            None
        }
    } else if kind == 8 {
        Some(field_b0)
    } else if kind == 12 && name_is_maincr(R616FA_4AA090_MAINCR) {
        Some(R616FA_4AA090_CR_CIRC_PTR)
    } else {
        None
    }
}

// ===========================================================================
// 0x004F22B0 -- 112 B: one-shot conditional table dispatch.
// ===========================================================================

pub const R616FA_4F22B0_DUMP_W82650C: u16 = 1;
pub const R616FA_4F22B0_DUMP_W82650E: u16 = 0;
pub const R616FA_4F22B0_CALL_ARG: u32 = 0x0082_3D48;
pub const R616FA_4F22B0_ROW_STRIDE: u32 = 15;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct R616fa4f22b0State {
    pub word_82650c: u16,
    pub word_82650e: u16,
    pub dword_8244d4: u32,
    pub dword_826518: u32,
    pub dword_82651c: u32,
}

/// `sub_4F22B0` @ 0x004F22B0.
///
/// Gate: `word_82650C != 0 && word_82650E == 0 && dword_8244D4 == 0 &&
/// dword_826518 == 3`. When `dword_82651C != 2`, look up
/// `sub_4F2830(dword_823E00)` (returns -1 if `dword_823DFC == 0`) and test
/// `dword[0x823E1C + 15*idx*4]`; nonzero calls `sub_5571C0(0x823D48)`.
/// The gate always sets `dword_8244D4 = 1`.
pub fn r616fa_4f22b0<L, T, C>(
    state: &mut R616fa4f22b0State,
    dword_823e00: u32,
    mut lookup: L,
    mut row: T,
    mut call_5571c0: C,
) -> bool
where
    L: FnMut(u32) -> i32,
    T: FnMut(i32) -> u32,
    C: FnMut(u32) -> i32,
{
    if state.word_82650c == 0
        || state.word_82650e != 0
        || state.dword_8244d4 != 0
        || state.dword_826518 != 3
    {
        return false;
    }
    let mut called = false;
    if state.dword_82651c != 2 {
        let idx = lookup(dword_823e00);
        if row(idx) != 0 {
            call_5571c0(R616FA_4F22B0_CALL_ARG);
            called = true;
        }
    }
    state.dword_8244d4 = 1;
    called
}

// ===========================================================================
// 0x0056FA60 -- 112 B: packet-header copy + ntohs (modes 0 / 1).
// ===========================================================================

/// `sub_56FA60` @ 0x0056FA60 (eax=a1 object, edx=a2 dst, ebx=a3 src).
///
/// `[a1+0x30]` selects the layout: 0 copies `[a1+0x34]` bytes to a2 and
/// byte-swaps the word at a2+2; 1 copies 4/6/2 bytes to a2+2/+6/+12 and
/// byte-swaps the word at a2+12; any other mode returns 0 without work.
pub fn r616fa_56fa60<C, R, N>(
    mode: u32,
    a2: u32,
    a3: u32,
    field_34: u32,
    mut copy: C,
    mut read_u16: R,
    mut ntohs: N,
) -> u16
where
    C: FnMut(u32, u32, u32),
    R: FnMut(u32) -> u16,
    N: FnMut(u16) -> u16,
{
    match mode {
        0 => {
            copy(a2, a3, field_34);
            ntohs(read_u16(a2.wrapping_add(2)))
        }
        1 => {
            copy(a2.wrapping_add(2), a3, 4);
            copy(a2.wrapping_add(6), a3.wrapping_add(4), 6);
            copy(a2.wrapping_add(12), a3.wrapping_add(10), 2);
            ntohs(read_u16(a2.wrapping_add(12)))
        }
        _ => 0,
    }
}

// ===========================================================================
// 0x005644AC -- 113 B: parse records; remember the last tag 0xFD decode.
// ===========================================================================

/// `sub_5644AC` @ 0x005644AC (eax=a1, edx/ebx preserved for `sub_579A80`).
///
/// Starts at `a1+4` (or `a1+8` when bit 1 of `byte[a1+3]` is set); loops
/// `sub_5799D0(&cursor, &tag, ...)` until false. Each `tag == 0xFD` overwrites
/// `v1 = sub_579A80(cursor, edx, ebx)`. If `v1 >= 0`, sets bit 0 of
/// `byte[a1+3]`; returns `v1` (-1 when no decode happened).
pub fn r616fa_5644ac<F, D>(
    flag_byte: &mut u8,
    a1: u32,
    edx_in: u32,
    ebx_in: u32,
    mut next_record: F,
    mut on_tag_fd: D,
) -> i32
where
    F: FnMut(&mut u32) -> Option<u32>,
    D: FnMut(u32, u32, u32) -> i32,
{
    let mut cursor = if *flag_byte & 2 != 0 {
        a1.wrapping_add(8)
    } else {
        a1.wrapping_add(4)
    };
    let mut v1: i32 = -1;
    while let Some(tag) = next_record(&mut cursor) {
        if tag == 0xFD {
            v1 = on_tag_fd(cursor, edx_in, ebx_in);
        }
    }
    if v1 >= 0 {
        *flag_byte |= 1;
    }
    v1
}

// ===========================================================================
// 0x0043DDE0 -- 114 B: build the 32-entry slot successor table.
// ===========================================================================

pub const R616FA_43DDE0_ENTRIES: usize = 32;
pub const R616FA_43DDE0_FALLBACK: u32 = 2;

pub const R616FA_43DDE0_PAIRFINAL_TABLE: [u32; 32] = [
    1, 6, 1, 2, 1, 1, 3, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
];
pub const R616FA_43DDE0_PAUSE_TABLE: [u32; 32] = [
    2, 2, 6, 1, 2, 2, 3, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2,
];
pub const R616FA_43DDE0_FNV_PAIRFINAL: u64 = 0x5B15_D381_E5B4_48E3;
pub const R616FA_43DDE0_FNV_PAUSE: u64 = 0xE2BE_6A4A_D236_2E13;
pub const R616FA_43DDE0_FNV_DIALOG: u64 = 0x8421_AE12_6C7C_ED25;

/// `sub_43DDE0` @ 0x0043DDE0.
///
/// `v2 = sub_43DD90(1)`, or 2 when that returns 0; fill all 32 entries of
/// `dword_660EF0` with v2; then repeatedly `next = sub_43DD90(0)` and write
/// `dword_660EF0[prev] = next` until `next == 0`. Returns 0.
pub fn r616fa_43dde0<A>(mut alloc: A) -> [u32; 32]
where
    A: FnMut(bool) -> u32,
{
    let first = alloc(true);
    let v2 = if first == 0 {
        R616FA_43DDE0_FALLBACK
    } else {
        first
    };
    let mut table = [v2; R616FA_43DDE0_ENTRIES];
    let mut prev = v2;
    loop {
        let next = alloc(false);
        if next == 0 {
            break;
        }
        if let Some(slot) = table.get_mut(prev as usize) {
            *slot = next;
        }
        prev = next;
    }
    table
}

// ===========================================================================
// 0x00466E10 -- 115 B: copy 0x1640-byte block, dispatch on mode, reset clock.
// ===========================================================================

pub const R616FA_466E10_BLOCK_ADDR: u32 = 0x0068_4A28;
pub const R616FA_466E10_BLOCK_LEN: usize = 0x1640;
pub const R616FA_466E10_BLOCK_FNV64: u64 = 0x146D_46D0_C237_C025;
pub const R616FA_466E10_HANDLER: u32 = 0x0046_76A0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct R616fa466e10State {
    pub dword_686060: u32,
    pub dword_68605c: u32,
    pub dword_686064: u32,
    pub dword_686034: u32,
    pub dword_686038: u32,
}

/// `sub_466E10` @ 0x00466E10 (eax=a1, ecx=a2).
///
/// Copies 0x1640 bytes from `0x684A28` to a2 (`sub_548660`), calls
/// `sub_466E90(a1)`, dispatches `dword_684A28` 1 -> `sub_467020`,
/// 2 -> `sub_468680`, then sets `686060 = 68605C = dword_9E6D54`,
/// `686064 = 0`, and returns `sub_482070(686034, 686038, 0x4676A0)`.
pub fn r616fa_466e10<C0, C1, C2, C3>(
    a1: u32,
    src_block: &[u8],
    dst_block: &mut [u8],
    mut call_466e90: C0,
    mut call_467020: C1,
    mut call_468680: C2,
    mut call_482070: C3,
    time_9e6d54: u32,
    state: &mut R616fa466e10State,
) -> u32
where
    C0: FnMut(u32),
    C1: FnMut(),
    C2: FnMut(),
    C3: FnMut(u32, u32, u32) -> u32,
{
    let n = R616FA_466E10_BLOCK_LEN
        .min(src_block.len())
        .min(dst_block.len());
    dst_block[..n].copy_from_slice(&src_block[..n]);
    call_466e90(a1);
    let mode = if dst_block.len() >= 4 {
        u32::from_le_bytes([dst_block[0], dst_block[1], dst_block[2], dst_block[3]])
    } else {
        0
    };
    if mode != 0 {
        if mode <= 1 {
            call_467020();
        } else if mode == 2 {
            call_468680();
        }
    }
    state.dword_686060 = time_9e6d54;
    state.dword_68605c = time_9e6d54;
    state.dword_686064 = 0;
    call_482070(
        state.dword_686034,
        state.dword_686038,
        R616FA_466E10_HANDLER,
    )
}

// ===========================================================================
// 0x0041BBC0 -- 117 B: per-object timeout flag + state machine.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R616fa41bbc0Obj {
    /// Byte at object offset 0x5A8.
    pub flags: u8,
    /// Dword at object offset 0x5D0.
    pub deadline: u32,
    /// Dword at object offset 0x5F4.
    pub state: u32,
}

/// `sub_41BBC0` @ 0x0041BBC0 (eax=a1 pointer, returned as-is in some paths).
///
/// When bit 3 of `[a1+0x5A8]` is set and `dword_853B5C > [a1+0x5D0]` (signed),
/// clears bit 3 and advances `[a1+0x5F4]`: 1 -> 0, 2 -> 1 (returns a1);
/// 0 returns 0; other values return the value. Otherwise returns a1 (flag
/// clear) or `dword_853B5C` (deadline not exceeded).
pub fn r616fa_41bbc0(obj_ptr: u32, obj: &mut R616fa41bbc0Obj, now: u32) -> u32 {
    if obj.flags & 8 != 0 {
        if (now as i32) > (obj.deadline as i32) {
            obj.flags &= !8;
            match obj.state {
                0 => return 0,
                1 => {
                    obj.state = 0;
                    return obj_ptr;
                }
                2 => {
                    obj.state = 1;
                    return obj_ptr;
                }
                other => return other,
            }
        }
        return now;
    }
    obj_ptr
}

// ===========================================================================
// 0x0054A448 -- 117 B: teardown one stream entry, return error code.
// ===========================================================================

pub const R616FA_54A448_ERR_GATE: i32 = -10;
pub const R616FA_54A448_ERR_LOOKUP: i32 = -8;
pub const R616FA_54A448_MAIN_CB: u32 = 0x0054_A068;
pub const R616FA_54A448_9EF3AC: [u32; 7] = [
    5_545_136, 5_545_136, 5_545_136, 5_545_136, 5_545_136, 5_545_136, 5_545_136,
];
pub const R616FA_54A448_SLOT0: [u32; 7] = [
    87_484_256, 43_902_816, 44_623_712, 44_033_888, 43_902_816, 43_902_816, 43_378_528,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R616fa54a448Entry {
    pub field_4: u32,
    pub field_c: u32,
    pub field_18: u8,
}

/// `sub_54A448` @ 0x0054A448 (eax=a1 index).
///
/// Gate `byte_9EF370 == 0` returns -10; lookup `sub_549CC4(a1)` null returns -8.
/// Then `sub_54A4C8(a1)`, `sub_54A130() == 1` -> `sub_54A740(0x54A068, 0)` and
/// `dword_9EF3AC = 0`; `sub_56631C([ecx+0xC])`; if `byte[ecx+0x18] == 0`
/// `sub_52D8C0([ecx+4])`; finally `dword_9E6FC4[a1] = 0` and return 0.
pub fn r616fa_54a448<L, F1, F2, F3, F4, F5>(
    a1: u32,
    gate: u8,
    mut lookup: L,
    mut call_54a4c8: F1,
    mut call_54a130: F2,
    mut call_54a740: F3,
    mut call_56631c: F4,
    mut call_52d8c0: F5,
    g_9ef3ac: &mut u32,
    table: &mut [u32],
) -> i32
where
    L: FnMut(u32) -> Option<R616fa54a448Entry>,
    F1: FnMut(u32),
    F2: FnMut() -> i32,
    F3: FnMut(u32, u32),
    F4: FnMut(u32),
    F5: FnMut(u32),
{
    if gate == 0 {
        return R616FA_54A448_ERR_GATE;
    }
    let entry = match lookup(a1) {
        Some(e) => e,
        None => return R616FA_54A448_ERR_LOOKUP,
    };
    call_54a4c8(a1);
    if call_54a130() == 1 {
        call_54a740(R616FA_54A448_MAIN_CB, 0);
        *g_9ef3ac = 0;
    }
    call_56631c(entry.field_c);
    if entry.field_18 == 0 {
        call_52d8c0(entry.field_4);
    }
    if let Some(slot) = table.get_mut(a1 as usize) {
        *slot = 0;
    }
    0
}

// ===========================================================================
// 0x005709C0 -- 117 B: pick the first ready slot in a 100-byte-stride array.
// ===========================================================================

/// `sub_5709C0` @ 0x005709C0 (eax=a1, edx=a2).
///
/// `count = [a1+0x84]`, `mask = [a1+0x50]`; iterates `i < count-1` (unsigned),
/// tests bit `i & 31` of the mask and calls
/// `sub_5572A0([a1+4], a2, 100*i, a1+0x88+100*i)`; on nonzero writes
/// `dword_5C5774` to `a1+0xE4+100*i` and returns the slot pointer
/// `a1+0x88+100*i`, else null.
pub fn r616fa_5709c0<P, S>(
    base: u32,
    count: u32,
    mask: u32,
    field_4: u32,
    a2: u32,
    mut probe: P,
    mut store: S,
) -> Option<u32>
where
    P: FnMut(u32, u32, u32, u32) -> bool,
    S: FnMut(u32, u32),
{
    if count == 0 {
        return None;
    }
    let limit = count - 1;
    let mut i = 0u32;
    while i < limit {
        let bit = 1u32 << (i & 31);
        if (mask & bit) != 0 {
            let ecx = i.wrapping_mul(100);
            let slot_off = 0x88u32.wrapping_add(ecx);
            let slot = base.wrapping_add(slot_off);
            if probe(field_4, a2, ecx, slot) {
                store(0xE4u32.wrapping_add(ecx), R616FA_5C5774[0]);
                return Some(slot);
            }
        }
        i += 1;
    }
    None
}

// ===========================================================================
// 0x00442960 -- 118 B: enable two menu entries ("showcase", "compare").
// ===========================================================================

pub const R616FA_442960_SHOWCASE_PTR: u32 = 0x0059_2D5D;
pub const R616FA_442960_COMPARE_PTR: u32 = 0x0059_2D66;
pub const R616FA_442960_SHOWCASE: &[u8] = b"showcase";
pub const R616FA_442960_COMPARE: &[u8] = b"compare";
pub const R616FA_442960_SHOWCASE_FNV64: u64 = 0xCE56_E095_9AB8_FFD0;
pub const R616FA_442960_COMPARE_FNV64: u64 = 0x56D1_2EA0_8627_4034;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R616fa442960Entry {
    Showcase,
    Compare,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct R616fa442960Flags {
    pub showcase_byte8: u8,
    pub compare_byte8: u8,
}

/// `sub_442960` @ 0x00442960 (`this` in eax).
///
/// `sub_47EE80(this, "showcase")`: set bit 0; if `dword_7C4D04 >= 5` and
/// `sub_472A50(dword_7C4D04 - 5) != 0`, clear bit 0. Then
/// `sub_47EE80(this, "compare")`: set bit 0; if `dword_7C4D04 >= 5`, clear it.
/// Returns the compare entry pointer.
pub fn r616fa_442960<L, C>(
    this: u32,
    dword_7c4d04: u32,
    flags: &mut R616fa442960Flags,
    mut lookup: L,
    mut check_472a50: C,
) -> R616fa442960Entry
where
    L: FnMut(u32, u32) -> R616fa442960Entry,
    C: FnMut(u32) -> bool,
{
    let _showcase = lookup(this, R616FA_442960_SHOWCASE_PTR);
    flags.showcase_byte8 |= 1;
    if dword_7c4d04 >= 5 && check_472a50(dword_7c4d04 - 5) {
        flags.showcase_byte8 &= !1;
    }
    let compare = lookup(this, R616FA_442960_COMPARE_PTR);
    flags.compare_byte8 |= 1;
    if dword_7c4d04 >= 5 {
        flags.compare_byte8 &= !1;
    }
    compare
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn r616fa_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(R616FA_NAMES.len(), 14);
        assert_eq!(R616FA_EAS.len(), 14);
        assert_eq!(R616FA_SIZES.len(), 14);
        assert_eq!(R616FA_CODE_SHA256.len(), 14);
        assert_eq!(R616FA_CODE_FNV64.len(), 14);
        assert_eq!(R616FA_CODE.len(), 14);
        assert_eq!(R616FA_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R616FA_CODE[i].len(),
                R616FA_SIZES[i] as usize,
                "{}",
                R616FA_NAMES[i]
            );
            assert_eq!(
                r616fa_fnv64(R616FA_CODE[i]),
                R616FA_CODE_FNV64[i],
                "{}",
                R616FA_NAMES[i]
            );
            assert_eq!(R616FA_CODE_SHA256[i].len(), 64);
            for &(off, target) in R616FA_DIRECT_CALLS[i] {
                assert_eq!(
                    r616fa_call_target(R616FA_CODE[i], R616FA_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R616FA_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 41);
        assert_eq!(R616FA_EAS[0], 0x0056_BB50);
        assert_eq!(R616FA_EAS[13], 0x0044_2960);
        assert_eq!(R616FA_SIZES[0], 109);
        assert_eq!(R616FA_SIZES[7], 113);
        assert_eq!(R616FA_SIZES[13], 118);
    }

    #[test]
    fn r616fa_56bb50_rgb555_to_xrgb8888_uses_dump_key() {
        assert_eq!(R616FA_56BB50_KEY, 0);
        let src = R616FA_56BB50_SRC;
        let mut dst = [0xDEAD_BEEFu32; 6];
        let ret = r616fa_56bb50(&src, &mut dst, 6, R616FA_56BB50_KEY);
        assert_eq!(dst, R616FA_56BB50_DST);
        assert_eq!(ret, (0xFFFFu32 & 0x1F) << 3);
        // Dumped sample words: u16@0x9E6D50=4067, u16@0x5C59F4=46848,
        // u16@0x5C59F6=85, u16@0x7C3D00=100.
        assert_eq!(0x0FE3u32, 4067);
        assert_eq!(0xB700u32, 46848);
        assert_eq!(0x0055u32, 85);
        assert_eq!(0x0064u32, 100);
        // Dumped dword@0x5C59F4 = 5617408 = 0x0055B700: low word 0xB700, high 0x0055.
        assert_eq!(0x0055_B700u32, 5617408);
        assert_eq!((0x0055_B700u32 as u16), 0xB700);
        assert_eq!(((0x0055_B700u32 >> 16) as u16), 0x0055);
        // Transparent word writes 0; one-word conversion also covers 0xFFFF.
        let mut one = [0u32; 1];
        assert_eq!(r616fa_56bb50(&[0], &mut one, 1, 0), 0);
        assert_eq!(one, [0]);
        assert_eq!(r616fa_56bb50(&[0xFFFF], &mut one, 1, 0), 0xF8);
        assert_eq!(one, [0xFFF8_F8F8]);
    }

    #[test]
    fn r616fa_575e40_cs_init_guard_time_gate_and_work() {
        assert_eq!(R616FA_575E40_CS_INIT, 0);
        let log = RefCell::new(Vec::<String>::new());
        let mut cs = 0u32;
        let ret = r616fa_575e40(
            3,
            R616FA_9E6D54[0] as i32,
            0x99,
            &mut cs,
            |a3| {
                log.borrow_mut().push(format!("init({:#x})", a3));
                0x1234
            },
            |h| log.borrow_mut().push(format!("enter({:#x})", h)),
            |a1| {
                log.borrow_mut().push(format!("guard({})", a1));
                true
            },
            |a1| {
                log.borrow_mut().push(format!("time({})", a1));
                R616FA_9E6D50[0] as i32
            },
            |a1, a2| {
                log.borrow_mut().push(format!("work({},{})", a1, a2));
                77
            },
            |h| log.borrow_mut().push(format!("leave({:#x})", h)),
        );
        assert_eq!(ret, 77);
        assert_eq!(cs, 0x1234);
        assert_eq!(
            log.borrow().join(","),
            "init(0x99),enter(0x1234),guard(3),time(3),work(3,4066),leave(0x1234)"
        );
        // Second call: already initialized, guard false short-circuits time/work.
        log.borrow_mut().clear();
        let ret = r616fa_575e40(
            3,
            4066,
            0x99,
            &mut cs,
            |_| panic!("must not re-init"),
            |h| log.borrow_mut().push(format!("enter({:#x})", h)),
            |_| false,
            |_| panic!("must not time"),
            |_, _| panic!("must not work"),
            |h| log.borrow_mut().push(format!("leave({:#x})", h)),
        );
        assert_eq!(ret, 0);
        assert_eq!(log.borrow().join(","), "enter(0x1234),leave(0x1234)");
        // Guard true but time < a2 -> 0, still leave.
        log.borrow_mut().clear();
        let ret = r616fa_575e40(
            3,
            4067,
            0x99,
            &mut cs,
            |_| panic!("must not re-init"),
            |h| log.borrow_mut().push(format!("enter({:#x})", h)),
            |_| true,
            |_| 4066,
            |_, _| panic!("must not work"),
            |h| log.borrow_mut().push(format!("leave({:#x})", h)),
        );
        assert_eq!(ret, 0);
        assert_eq!(log.borrow().join(","), "enter(0x1234),leave(0x1234)");
    }

    #[test]
    fn r616fa_52daa0_stream_tap_lookup_and_error_strings() {
        assert_eq!(R616FA_52DAA0_MSG_HANDLE.len(), 41);
        assert_eq!(R616FA_52DAA0_MSG_TAP.len(), 38);
        assert_eq!(
            r616fa_fnv64(R616FA_52DAA0_MSG_HANDLE),
            R616FA_52DAA0_MSG_HANDLE_FNV64
        );
        assert_eq!(
            r616fa_fnv64(R616FA_52DAA0_MSG_TAP),
            R616FA_52DAA0_MSG_TAP_FNV64
        );
        let reports = RefCell::new(Vec::<u32>::new());
        let mut report = |p: u32| reports.borrow_mut().push(p);
        // Bad handle.
        assert_eq!(r616fa_52daa0(1, || None, &mut report), 0);
        assert_eq!(*reports.borrow(), vec![R616FA_52DAA0_MSG_HANDLE_PTR]);
        // Good handle, 1-based range 1..=2, base 0x1000 -> stride 16.
        let table = R616fa52daa0TapTable {
            base: 0x1000,
            count: 2,
        };
        assert_eq!(r616fa_52daa0(1, || Some(table), &mut report), 0x1000);
        assert_eq!(r616fa_52daa0(2, || Some(table), &mut report), 0x1010);
        reports.borrow_mut().clear();
        assert_eq!(r616fa_52daa0(0, || Some(table), &mut report), 0);
        assert_eq!(r616fa_52daa0(3, || Some(table), &mut report), 0);
        assert_eq!(r616fa_52daa0(-1, || Some(table), &mut report), 0);
        assert_eq!(
            *reports.borrow(),
            vec![
                R616FA_52DAA0_MSG_TAP_PTR,
                R616FA_52DAA0_MSG_TAP_PTR,
                R616FA_52DAA0_MSG_TAP_PTR
            ]
        );
    }

    #[test]
    fn r616fa_47c6b0_four_allocations_and_registration_args() {
        assert_eq!(
            r616fa_fnv64(&[0u8; R616FA_47C6B0_TABLE_LEN]),
            R616FA_47C6B0_TABLE_FNV64
        );
        let ids = RefCell::new(Vec::<u32>::new());
        let mut next = [0x111u32, 0x222, 0x333, 0x444].into_iter();
        let mut got_call: Option<R616fa47c6b0Call> = None;
        let (ret, globals, call) = r616fa_47c6b0(
            |id| {
                ids.borrow_mut().push(id);
                next.next().unwrap()
            },
            |c| {
                got_call = Some(c.clone());
                0x55
            },
        );
        assert_eq!(*ids.borrow(), R616FA_47C6B0_ALLOC_IDS);
        assert_eq!(globals, [0x111, 0x222, 0x333, 0x444]);
        assert_eq!(ret, 0x55);
        let c = got_call.unwrap();
        assert_eq!(
            (c.eax, c.edx, c.ecx, c.ebx),
            (2, 0x0068_C57C, 0x0068_C584, 2)
        );
        assert_eq!(c.stack, [0, 0x007C_3C6E, 0x1D, 1, 0x0047_C870, 0xFFFF_FFFF]);
        assert_eq!(call, c);
    }

    #[test]
    fn r616fa_4aa090_kind_table_and_name_compare() {
        assert_eq!(R616FA_4AA090_MAINCR.len(), 6);
        assert_eq!(R616FA_4AA090_CR_CIRC.len(), 7);
        assert_eq!(
            r616fa_fnv64(R616FA_4AA090_MAINCR),
            R616FA_4AA090_MAINCR_FNV64
        );
        assert_eq!(
            r616fa_fnv64(R616FA_4AA090_CR_CIRC),
            R616FA_4AA090_CR_CIRC_FNV64
        );
        let mut seen = Vec::<Vec<u8>>::new();
        let mut cmp = |name: &[u8]| {
            seen.push(name.to_vec());
            name == b"maincr"
        };
        assert_eq!(r616fa_4aa090(6, 0xAAAA, 0xBBBB, &mut cmp), Some(0xAAAA));
        assert_eq!(r616fa_4aa090(8, 0xAAAA, 0xBBBB, &mut cmp), Some(0xBBBB));
        for k in [0u32, 1, 2, 3, 4, 5, 7, 9, 10, 11, 13, 0xFFFF_FFFF] {
            assert_eq!(r616fa_4aa090(k, 0xAAAA, 0xBBBB, &mut cmp), None);
        }
        assert_eq!(
            r616fa_4aa090(12, 0xAAAA, 0xBBBB, &mut cmp),
            Some(R616FA_4AA090_CR_CIRC_PTR)
        );
        assert_eq!(seen, vec![b"maincr".to_vec()]);
        assert_eq!(r616fa_4aa090(12, 0, 0, |_| false), None);
    }

    #[test]
    fn r616fa_4f22b0_gate_and_row_dispatch() {
        // Dump state: word_82650C=1, word_82650E=0, dword_8244D4=0,
        // dword_826518=0 (not 3) -> gate closed, flag untouched.
        let mut dump_state = R616fa4f22b0State {
            word_82650c: R616FA_4F22B0_DUMP_W82650C,
            word_82650e: R616FA_4F22B0_DUMP_W82650E,
            dword_8244d4: 0,
            dword_826518: 0,
            dword_82651c: 0,
        };
        assert!(!r616fa_4f22b0(
            &mut dump_state,
            0,
            |_| panic!("lookup must not run"),
            |_| panic!("row must not run"),
            |_| panic!("call must not run")
        ));
        assert_eq!(dump_state.dword_8244d4, 0);

        // Synthetic open gate with the dumped empty table: dword_823DFC=0
        // makes sub_4F2830 return -1 and row(-1) at 0x823DE0 is 0.
        let mut state = R616fa4f22b0State {
            word_82650c: 1,
            word_82650e: 0,
            dword_8244d4: 0,
            dword_826518: 3,
            dword_82651c: 0,
        };
        let seen = RefCell::new(Vec::<i32>::new());
        let called = r616fa_4f22b0(
            &mut state,
            0,
            |arg| {
                assert_eq!(arg, 0);
                -1
            },
            |idx| {
                seen.borrow_mut().push(idx);
                0
            },
            |_| panic!("row zero must not call"),
        );
        assert!(!called);
        assert_eq!(state.dword_8244d4, 1);
        assert_eq!(*seen.borrow(), vec![-1]);

        // Nonzero row calls sub_5571C0(0x823D48).
        let mut state2 = R616fa4f22b0State {
            word_82650c: 1,
            word_82650e: 0,
            dword_8244d4: 0,
            dword_826518: 3,
            dword_82651c: 0,
        };
        let args = RefCell::new(Vec::<u32>::new());
        let called = r616fa_4f22b0(
            &mut state2,
            0,
            |_| 4,
            |idx| {
                assert_eq!(idx, 4);
                7
            },
            |a| {
                args.borrow_mut().push(a);
                1
            },
        );
        assert!(called);
        assert_eq!(*args.borrow(), vec![R616FA_4F22B0_CALL_ARG]);
        assert_eq!(state2.dword_8244d4, 1);

        // dword_82651C == 2 skips lookup but still marks the flag.
        let mut state3 = R616fa4f22b0State {
            word_82650c: 1,
            word_82650e: 0,
            dword_8244d4: 0,
            dword_826518: 3,
            dword_82651c: 2,
        };
        assert!(!r616fa_4f22b0(
            &mut state3,
            0,
            |_| panic!("must skip"),
            |_| panic!("must skip"),
            |_| panic!("must skip")
        ));
        assert_eq!(state3.dword_8244d4, 1);

        // Each gate term closes the gate.
        for mut st in [
            R616fa4f22b0State {
                word_82650c: 0,
                ..state3
            },
            R616fa4f22b0State {
                word_82650e: 1,
                ..state3
            },
            R616fa4f22b0State {
                dword_8244d4: 1,
                dword_826518: 3,
                ..state3
            },
            R616fa4f22b0State {
                dword_826518: 2,
                ..state3
            },
        ] {
            let before = st.dword_8244d4;
            assert!(!r616fa_4f22b0(
                &mut st,
                0,
                |_| panic!("gate closed"),
                |_| panic!("gate closed"),
                |_| panic!("gate closed")
            ));
            assert_eq!(st.dword_8244d4, before);
        }
    }

    #[test]
    fn r616fa_56fa60_mode_copy_layouts_and_ntohs() {
        let a2 = 0x1000usize;
        let a3 = 0x2000usize;
        let mem = RefCell::new(vec![0u8; 0x3000]);
        let calls = RefCell::new(Vec::<(u32, u32, u32)>::new());
        let swap = |v: u16| v.swap_bytes();
        // Mode 0: field_34=4, dst word at a2+2 becomes 0x0FE3.
        mem.borrow_mut()[a3 + 2..a3 + 4].copy_from_slice(&[0xE3, 0x0F]);
        let ret = {
            let copy = |d: u32, s: u32, n: u32| {
                calls.borrow_mut().push((d, s, n));
                let mut m = mem.borrow_mut();
                let (d, s, n) = (d as usize, s as usize, n as usize);
                let bytes: Vec<u8> = m[s..s + n].to_vec();
                m[d..d + n].copy_from_slice(&bytes);
            };
            let read = |at: u32| {
                let m = mem.borrow();
                let at = at as usize;
                u16::from_le_bytes([m[at], m[at + 1]])
            };
            r616fa_56fa60(0, a2 as u32, a3 as u32, 4, copy, read, swap)
        };
        assert_eq!(ret, 0xE30F);
        assert_eq!(*calls.borrow(), vec![(0x1000, 0x2000, 4)]);
        // Mode 1: copies 4/6/2 bytes and byte-swaps the word at a2+12.
        calls.borrow_mut().clear();
        mem.borrow_mut()[a3 + 10..a3 + 12].copy_from_slice(&[0xE3, 0x0F]);
        let ret = {
            let copy = |d: u32, s: u32, n: u32| {
                calls.borrow_mut().push((d, s, n));
                let mut m = mem.borrow_mut();
                let (d, s, n) = (d as usize, s as usize, n as usize);
                let bytes: Vec<u8> = m[s..s + n].to_vec();
                m[d..d + n].copy_from_slice(&bytes);
            };
            let read = |at: u32| {
                let m = mem.borrow();
                let at = at as usize;
                u16::from_le_bytes([m[at], m[at + 1]])
            };
            r616fa_56fa60(1, a2 as u32, a3 as u32, 99, copy, read, swap)
        };
        assert_eq!(ret, 0xE30F);
        assert_eq!(
            *calls.borrow(),
            vec![
                (0x1002, 0x2000, 4),
                (0x1006, 0x2004, 6),
                (0x100C, 0x200A, 2)
            ]
        );
        // Unknown mode: no copy, no read, returns 0.
        calls.borrow_mut().clear();
        let ret = r616fa_56fa60(
            2,
            a2 as u32,
            a3 as u32,
            7,
            |_, _, _| panic!("no copy"),
            |_| panic!("no read"),
            |_| panic!("no ntohs"),
        );
        assert_eq!(ret, 0);
    }

    #[test]
    fn r616fa_5644ac_scan_loop_tag_fd_and_flag_bit() {
        // Initial byte has bit 1 set -> cursor starts at a1+8.
        let mut flag = 0x02u8;
        let cursors = RefCell::new(Vec::<u32>::new());
        let tags = [0x10u32, 0xFD, 0x20, 0xFD];
        let mut pos = 0usize;
        let decoded = RefCell::new(Vec::<(u32, u32, u32)>::new());
        let v = r616fa_5644ac(
            &mut flag,
            0x1000,
            0xAAAA,
            0xBBBB,
            |cursor| {
                cursors.borrow_mut().push(*cursor);
                if pos >= tags.len() {
                    return None;
                }
                let tag = tags[pos];
                pos += 1;
                *cursor += 4;
                Some(tag)
            },
            |cursor, edx, ebx| {
                decoded.borrow_mut().push((cursor, edx, ebx));
                if cursor == 0x1018 {
                    7
                } else {
                    -1
                }
            },
        );
        assert_eq!(v, 7);
        assert_eq!(flag, 0x03);
        assert_eq!(
            *cursors.borrow(),
            vec![0x1008, 0x100C, 0x1010, 0x1014, 0x1018]
        );
        assert_eq!(
            *decoded.borrow(),
            vec![(0x1010, 0xAAAA, 0xBBBB), (0x1018, 0xAAAA, 0xBBBB)]
        );
        // Without bit 1, starts at a1+4; a single successful 0xFD decode sets bit 0.
        let mut flag = 0x00u8;
        let mut first_only = true;
        let v = r616fa_5644ac(
            &mut flag,
            0x1000,
            1,
            2,
            |cursor| {
                if !first_only {
                    return None;
                }
                first_only = false;
                assert_eq!(*cursor, 0x1004);
                *cursor += 4;
                Some(0xFD)
            },
            |cursor, edx, ebx| {
                assert_eq!((cursor, edx, ebx), (0x1008, 1, 2));
                3
            },
        );
        assert_eq!(v, 3);
        assert_eq!(flag, 0x01);
        // No records -> -1 and no flag bit.
        let mut flag = 0x80u8;
        let v = r616fa_5644ac(&mut flag, 0x1000, 0, 0, |_| None, |_, _, _| panic!());
        assert_eq!(v, -1);
        assert_eq!(flag, 0x80);
    }

    fn r616fa_words_to_bytes(words: &[u32]) -> Vec<u8> {
        let mut out = Vec::with_capacity(words.len() * 4);
        for w in words {
            out.extend_from_slice(&w.to_le_bytes());
        }
        out
    }

    #[test]
    fn r616fa_43dde0_builds_dump_slot_chain_tables() {
        // dump 0x7C3CB0[0..4] = [1,6,3,2] (pairfinal) -> alloc sequence 1,6,3,2,0.
        let mut seq = [1u32, 6, 3, 2, 0].into_iter();
        let mut n = 0usize;
        let t = r616fa_43dde0(|first| {
            assert_eq!(first, n == 0);
            n += 1;
            seq.next().unwrap()
        });
        assert_eq!(t, R616FA_43DDE0_PAIRFINAL_TABLE);
        assert_eq!(n, 5);
        assert_eq!(
            r616fa_fnv64(&r616fa_words_to_bytes(&t)),
            R616FA_43DDE0_FNV_PAIRFINAL
        );
        // dump pause 0x7C3CB0[0..4] = [2,6,3,1] -> alloc sequence 2,6,3,1,0.
        let mut seq = [2u32, 6, 3, 1, 0].into_iter();
        let t = r616fa_43dde0(|_| seq.next().unwrap());
        assert_eq!(t, R616FA_43DDE0_PAUSE_TABLE);
        assert_eq!(
            r616fa_fnv64(&r616fa_words_to_bytes(&t)),
            R616FA_43DDE0_FNV_PAUSE
        );
        // dialog 0x660EF0 is 128 zero bytes.
        assert_eq!(r616fa_fnv64(&[0u8; 128]), R616FA_43DDE0_FNV_DIALOG);
        // First allocation 0 -> fallback v2=2 and no further nodes.
        assert_eq!(r616fa_43dde0(|_| 0), [R616FA_43DDE0_FALLBACK; 32]);
    }

    #[test]
    fn r616fa_466e10_block_copy_mode_dispatch_and_clock() {
        let mut dst = vec![0xFFu8; R616FA_466E10_BLOCK_LEN];
        let src = vec![0u8; R616FA_466E10_BLOCK_LEN];
        assert_eq!(r616fa_fnv64(&src), R616FA_466E10_BLOCK_FNV64);
        assert_eq!(src.iter().filter(|&&b| b != 0).count(), 0);
        let log = RefCell::new(Vec::<String>::new());
        let mut state = R616fa466e10State {
            dword_686034: 0x11,
            dword_686038: 0x22,
            ..Default::default()
        };
        for &time in &R616FA_9E6D54 {
            log.borrow_mut().clear();
            let ret = r616fa_466e10(
                0x99,
                &src,
                &mut dst,
                |a1| log.borrow_mut().push(format!("466e90:{:#x}", a1)),
                || log.borrow_mut().push("467020".into()),
                || log.borrow_mut().push("468680".into()),
                |a, b, c| {
                    log.borrow_mut()
                        .push(format!("482070:{:#x},{:#x},{:#x}", a, b, c));
                    0x77
                },
                time,
                &mut state,
            );
            assert_eq!(ret, 0x77);
            assert_eq!(state.dword_686060, time);
            assert_eq!(state.dword_68605c, time);
            assert_eq!(state.dword_686064, 0);
            assert_eq!(
                *log.borrow(),
                vec![
                    "466e90:0x99".to_string(),
                    "482070:0x11,0x22,0x4676a0".to_string()
                ]
            );
        }
        assert!(dst.iter().all(|&b| b == 0));
        // Mode 1 -> 467020, mode 2 -> 468680, other modes -> neither.
        for (mode, expect) in [(1u32, "467020"), (2, "468680"), (3, ""), (0, "")] {
            let mut s = src.clone();
            s[0..4].copy_from_slice(&mode.to_le_bytes());
            let mut d = vec![0xFFu8; R616FA_466E10_BLOCK_LEN];
            let log = RefCell::new(Vec::<&'static str>::new());
            let _ = r616fa_466e10(
                0,
                &s,
                &mut d,
                |_| {},
                || log.borrow_mut().push("467020"),
                || log.borrow_mut().push("468680"),
                |_, _, _| 0,
                1,
                &mut state,
            );
            assert_eq!(log.borrow().join(","), expect, "mode {}", mode);
        }
    }

    #[test]
    fn r616fa_41bbc0_flag_timeout_and_state_machine() {
        let now = R616FA_853B5C[0];
        // Flag clear -> return the object pointer unchanged.
        let mut o = R616fa41bbc0Obj {
            flags: 0x01,
            deadline: 0,
            state: 1,
        };
        assert_eq!(r616fa_41bbc0(0x2000, &mut o, now), 0x2000);
        assert_eq!(o.state, 1);
        // Flag set, now <= deadline (signed) -> return now, flag stays.
        let mut o = R616fa41bbc0Obj {
            flags: 0x08 | 0x01,
            deadline: now,
            state: 2,
        };
        assert_eq!(r616fa_41bbc0(0x2000, &mut o, now), now);
        assert_eq!(o.flags, 0x09);
        assert_eq!(o.state, 2);
        // Flag set, now > deadline -> clear only bit 3; state 1 -> 0.
        let mut o = R616fa41bbc0Obj {
            flags: 0x0B,
            deadline: now - 1,
            state: 1,
        };
        assert_eq!(r616fa_41bbc0(0x2000, &mut o, now), 0x2000);
        assert_eq!(o.flags, 0x03);
        assert_eq!(o.state, 0);
        // state 2 -> 1.
        let mut o = R616fa41bbc0Obj {
            flags: 0x08,
            deadline: now - 1,
            state: 2,
        };
        assert_eq!(r616fa_41bbc0(0x2000, &mut o, now), 0x2000);
        assert_eq!(o.flags, 0);
        assert_eq!(o.state, 1);
        // state 0 -> returns 0; state >=3 returns the value unchanged.
        let mut o = R616fa41bbc0Obj {
            flags: 0x08,
            deadline: now - 1,
            state: 0,
        };
        assert_eq!(r616fa_41bbc0(0x2000, &mut o, now), 0);
        assert_eq!(o.flags, 0);
        let mut o = R616fa41bbc0Obj {
            flags: 0x08,
            deadline: now - 1,
            state: 3,
        };
        assert_eq!(r616fa_41bbc0(0x2000, &mut o, now), 3);
        assert_eq!(o.flags, 0);
        assert_eq!(o.state, 3);
        // Every dumped dword_853B5C value fires against deadline = now-1.
        for &now in &R616FA_853B5C {
            let mut o = R616fa41bbc0Obj {
                flags: 8,
                deadline: now.wrapping_sub(1),
                state: 2,
            };
            assert_eq!(r616fa_41bbc0(0x2000, &mut o, now), 0x2000);
            assert_eq!(o.flags, 0);
            assert_eq!(o.state, 1);
        }
    }

    #[test]
    fn r616fa_54a448_gate_lookup_and_teardown_order() {
        assert_eq!(R616FA_54A448_ERR_GATE, -10);
        assert_eq!(R616FA_54A448_ERR_LOOKUP, -8);
        let entry = R616fa54a448Entry {
            field_4: 0x1111,
            field_c: 0x2222,
            field_18: 0,
        };
        let log = RefCell::new(Vec::<String>::new());
        let mut g = R616FA_54A448_9EF3AC[0];
        let mut table = R616FA_54A448_SLOT0.to_vec();
        let ret = r616fa_54a448(
            0,
            1,
            |a1| {
                log.borrow_mut().push(format!("lookup({})", a1));
                Some(entry)
            },
            |a1| log.borrow_mut().push(format!("54a4c8({})", a1)),
            || {
                log.borrow_mut().push("54a130".into());
                1
            },
            |a, b| log.borrow_mut().push(format!("54a740({:#x},{})", a, b)),
            |c| log.borrow_mut().push(format!("56631c({:#x})", c)),
            |v| log.borrow_mut().push(format!("52d8c0({:#x})", v)),
            &mut g,
            &mut table,
        );
        assert_eq!(ret, 0);
        assert_eq!(g, 0);
        assert_eq!(table[0], 0);
        assert_eq!(
            log.borrow().join(","),
            "lookup(0),54a4c8(0),54a130,54a740(0x54a068,0),56631c(0x2222),52d8c0(0x1111)"
        );
        // gate off -> -10, lookup not called.
        let mut g = 77u32;
        let mut t = vec![9u32];
        assert_eq!(
            r616fa_54a448(
                0,
                0,
                |_| panic!("lookup must not run"),
                |_| panic!(),
                || panic!(),
                |_, _| panic!(),
                |_| panic!(),
                |_| panic!(),
                &mut g,
                &mut t
            ),
            -10
        );
        assert_eq!(g, 77);
        // lookup null -> -8, no teardown calls.
        let mut g = 77u32;
        let mut t = vec![9u32];
        assert_eq!(
            r616fa_54a448(
                0,
                1,
                |_| None,
                |_| panic!(),
                || panic!(),
                |_, _| panic!(),
                |_| panic!(),
                |_| panic!(),
                &mut g,
                &mut t
            ),
            -8
        );
        assert_eq!(g, 77);
        // 54a130()!=1 keeps 9EF3AC and skips 54a740; field_18!=0 skips 52d8c0.
        let log = RefCell::new(Vec::<&'static str>::new());
        let mut g = 77u32;
        let mut t = vec![9u32];
        assert_eq!(
            r616fa_54a448(
                0,
                1,
                |_| Some(R616fa54a448Entry {
                    field_4: 5,
                    field_c: 6,
                    field_18: 1,
                }),
                |_| log.borrow_mut().push("54a4c8"),
                || 0,
                |_, _| log.borrow_mut().push("54a740"),
                |_| log.borrow_mut().push("56631c"),
                |_| log.borrow_mut().push("52d8c0"),
                &mut g,
                &mut t
            ),
            0
        );
        assert_eq!(g, 77);
        assert_eq!(*log.borrow(), vec!["54a4c8", "56631c"]);
        assert_eq!(t[0], 0);
    }

    #[test]
    fn r616fa_5709c0_mask_stride_and_slot_return() {
        assert_eq!(R616FA_5C5774, [450; 7]);
        // count=4 -> checks i=0..2 only (i < count-1); mask=0b1010 -> i=1 only.
        let probes = RefCell::new(Vec::<(u32, u32, u32, u32)>::new());
        let stores = RefCell::new(Vec::<(u32, u32)>::new());
        let r = r616fa_5709c0(
            0x3000,
            4,
            0b1010,
            0x55,
            0x66,
            |f4, a2, ecx, slot| {
                probes.borrow_mut().push((f4, a2, ecx, slot));
                ecx == 100
            },
            |off, v| stores.borrow_mut().push((off, v)),
        );
        assert_eq!(r, Some(0x3000 + 0x88 + 100));
        assert_eq!(
            *probes.borrow(),
            vec![(0x55, 0x66, 100, 0x3000 + 0x88 + 100)]
        );
        assert_eq!(*stores.borrow(), vec![(0xE4 + 100, 450)]);
        // mask=0b0111 -> probe i=0 and i=1 false, i=2 true.
        let probes = RefCell::new(Vec::<u32>::new());
        let stores = RefCell::new(Vec::<(u32, u32)>::new());
        let r = r616fa_5709c0(
            0x3000,
            4,
            0b0111,
            0,
            0,
            |_, _, ecx, _| {
                probes.borrow_mut().push(ecx);
                ecx == 200
            },
            |off, v| stores.borrow_mut().push((off, v)),
        );
        assert_eq!(r, Some(0x3000 + 0x88 + 200));
        assert_eq!(*probes.borrow(), vec![0, 100, 200]);
        assert_eq!(*stores.borrow(), vec![(0xE4 + 200, 450)]);
        // count=1 -> limit 0 -> no probe; count=0 -> None.
        assert_eq!(
            r616fa_5709c0(
                0,
                1,
                0xFFFF_FFFF,
                0,
                0,
                |_, _, _, _| panic!(),
                |_, _| panic!()
            ),
            None
        );
        assert_eq!(
            r616fa_5709c0(
                0,
                0,
                0xFFFF_FFFF,
                0,
                0,
                |_, _, _, _| panic!(),
                |_, _| panic!()
            ),
            None
        );
        // x86 shift masks i by 31: count=35, mask=1<<1 matches i=1 and i=33.
        let probes = RefCell::new(Vec::<u32>::new());
        let r = r616fa_5709c0(
            0,
            35,
            1 << 1,
            0,
            0,
            |_, _, ecx, _| {
                probes.borrow_mut().push(ecx);
                ecx == 3300
            },
            |_, _| {},
        );
        assert_eq!(r, Some(0x88 + 3300));
        assert_eq!(*probes.borrow(), vec![100, 3300]);
        // mask bit 0 never set -> None without probes.
        assert_eq!(
            r616fa_5709c0(0, 3, 0, 0, 0, |_, _, _, _| panic!(), |_, _| panic!()),
            None
        );
    }

    #[test]
    fn r616fa_442960_showcase_compare_flags_and_dump_level() {
        assert_eq!(R616FA_442960_SHOWCASE.len(), 8);
        assert_eq!(R616FA_442960_COMPARE.len(), 7);
        assert_eq!(
            r616fa_fnv64(R616FA_442960_SHOWCASE),
            R616FA_442960_SHOWCASE_FNV64
        );
        assert_eq!(
            r616fa_fnv64(R616FA_442960_COMPARE),
            R616FA_442960_COMPARE_FNV64
        );
        assert_eq!(R616FA_7C4D04, [2; 7]);
        // Dump level 2 (<5): both bits set, check_472a50 not called.
        let lookups = RefCell::new(Vec::<(u32, u32)>::new());
        let mut flags = R616fa442960Flags::default();
        let ret = r616fa_442960(
            0x1234,
            2,
            &mut flags,
            |this, name| {
                lookups.borrow_mut().push((this, name));
                if name == R616FA_442960_SHOWCASE_PTR {
                    R616fa442960Entry::Showcase
                } else {
                    R616fa442960Entry::Compare
                }
            },
            |_| panic!("must not check below 5"),
        );
        assert_eq!(ret, R616fa442960Entry::Compare);
        assert_eq!(flags.showcase_byte8, 1);
        assert_eq!(flags.compare_byte8, 1);
        assert_eq!(
            *lookups.borrow(),
            vec![
                (0x1234, R616FA_442960_SHOWCASE_PTR),
                (0x1234, R616FA_442960_COMPARE_PTR)
            ]
        );
        // Level 5 with check true -> both cleared; check receives 0.
        let mut flags = R616fa442960Flags::default();
        let args = RefCell::new(Vec::<u32>::new());
        let _ = r616fa_442960(
            0,
            5,
            &mut flags,
            |_, name| {
                if name == R616FA_442960_SHOWCASE_PTR {
                    R616fa442960Entry::Showcase
                } else {
                    R616fa442960Entry::Compare
                }
            },
            |v| {
                args.borrow_mut().push(v);
                true
            },
        );
        assert_eq!(*args.borrow(), vec![0]);
        assert_eq!(flags.showcase_byte8, 0);
        assert_eq!(flags.compare_byte8, 0);
        // Level 7 check false -> showcase stays set, compare still cleared.
        let mut flags = R616fa442960Flags::default();
        let args = RefCell::new(Vec::<u32>::new());
        let _ = r616fa_442960(
            0,
            7,
            &mut flags,
            |_, name| {
                if name == R616FA_442960_SHOWCASE_PTR {
                    R616fa442960Entry::Showcase
                } else {
                    R616fa442960Entry::Compare
                }
            },
            |v| {
                args.borrow_mut().push(v);
                false
            },
        );
        assert_eq!(*args.borrow(), vec![2]);
        assert_eq!(flags.showcase_byte8, 1);
        assert_eq!(flags.compare_byte8, 0);
        // Other bits are preserved (OR 1 then AND !1).
        let mut flags = R616fa442960Flags {
            showcase_byte8: 0x80,
            compare_byte8: 0x80,
        };
        let _ = r616fa_442960(
            0,
            5,
            &mut flags,
            |_, _| R616fa442960Entry::Compare,
            |_| true,
        );
        assert_eq!(flags.showcase_byte8, 0x80);
        assert_eq!(flags.compare_byte8, 0x80);
    }
}
