//! Round 621 Batch GM -- dump-numeric alignment of 14 functions (117-120 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! `sub_41B1D0` and `sub_41B250` are byte-identical aliases of each other.
//! The dump globals/tables quoted in the tests were read through the same kit.

#![allow(dead_code)]

pub const R621GM_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R621GM_NAMES: [&str; 14] = [
    "sub_56F830",
    "sub_41B1D0",
    "sub_41B250",
    "sub_47FF50",
    "sub_5045C0",
    "sub_555410",
    "sub_40CA40",
    "sub_469050",
    "sub_4753B0",
    "sub_4890B0",
    "sub_579C5C",
    "sub_460F40",
    "sub_49E980",
    "sub_517FE0",
];

pub const R621GM_EAS: [u32; 14] = [
    0x0056_F830,
    0x0041_B1D0,
    0x0041_B250,
    0x0047_FF50,
    0x0050_45C0,
    0x0055_5410,
    0x0040_CA40,
    0x0046_9050,
    0x0047_53B0,
    0x0048_90B0,
    0x0057_9C5C,
    0x0046_0F40,
    0x0049_E980,
    0x0051_7FE0,
];

pub const R621GM_SIZES: [u16; 14] = [
    117, 118, 118, 118, 118, 118, 119, 119, 119, 119, 119, 120, 120, 120,
];

pub const R621GM_CODE_SHA256: [&str; 14] = [
    "30937b39ca996705b8050657284147044fdc04c94911cc2bbefeff65a0e8b66d",
    "a4f869fce493b4bcee4158c15bfedfca0bfc8d42f64780ce3a51a205ac3bf0a3",
    "a4f869fce493b4bcee4158c15bfedfca0bfc8d42f64780ce3a51a205ac3bf0a3",
    "cdff75d016ce9be7bad8b2aa246599896e2fec079f12d9add7ea57710d4eb8d7",
    "4f0512085b0b21f9e17c0a63f7d8e358c03e84d5256d1f9f914ca73a73a2df15",
    "b82e2c0fe1ed25f52cec2fa885b173422f25df08a26b720c8b8e3c4c9f57aa7d",
    "f99a88ad6dc9cb843539b62630d0f7dbaa1a9c4fbe1fda23f195627483b3b2fd",
    "db4bfb1702aae803ae559861cd1e30101363e8edc7c3319153f20a3e95e4f1a2",
    "18744958c72318cf1d28b07f4d2c09ce9f9de15b83e20f0a2778bc2d41d3023d",
    "87a3bdb533943917d446ee5d4f19c899b1c0f04ba723a87c88b88b2ac89d9f54",
    "5f1c8282822c91978dd0fdc8cbf19e39558bd077d7d4fb571268a7a25d222cc3",
    "0c32ae227244f264f7e0f23a82deb227cef557cec565cc65138c083028034f82",
    "8bd8ee0eb527bf11d6b9fb297b77f70ef525e2645ad0117d3778a6bb1f8a6a8e",
    "c7b112fcf46d2b8925f3049ef80df21aa0fa56a393f60c61dd4224051957d3cf",
];

pub const R621GM_CODE_FNV64: [u64; 14] = [
    0xC9AA037222D52E40,
    0x646D5A921B558B58,
    0x646D5A921B558B58,
    0xC347FA9E3039F2BA,
    0x17BA75928D39CAA5,
    0x8E41CBA324FBAFE2,
    0xB7BE8652197CF1F5,
    0x9991FC68AEDCC77E,
    0xE2AA5906BFBBEC3E,
    0xD7CC2D3707179B37,
    0x513E848BF60DC501,
    0x872FB47C950DFB51,
    0x9C80247EF5CE722F,
    0x7D7307E0FF729E16,
];

pub const R621GM_CODE: [&[u8]; 14] = [
    &[
        0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0xD6, 0x89, 0x5D,
        0xF8, 0x89, 0xCF, 0x89, 0xC8, 0xE8, 0x27, 0xE9, 0xFF, 0xFF, 0x01, 0xC2, 0x89, 0x45, 0xFC,
        0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0xC1, 0xE0, 0x02, 0x83, 0xC0, 0x03,
        0x24, 0xFC, 0x89, 0xC1, 0xE8, 0xCA, 0xD5, 0xFF, 0xFF, 0x39, 0xC1, 0x72, 0x2D, 0x31, 0xC9,
        0x8D, 0x1C, 0xB5, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0x29, 0xF3, 0x89, 0xCA, 0xC1,
        0xE3, 0x02, 0xE8, 0xDE, 0x8D, 0xFD, 0xFF, 0x8B, 0x55, 0xFC, 0x8B, 0x45, 0xF4, 0x57, 0x89,
        0xF3, 0x4A, 0xE8, 0xCF, 0xFE, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0xC3, 0x51, 0xE8,
        0xE3, 0xD5, 0xFF, 0xFF, 0x89, 0xC8, 0x29, 0xC4, 0x89, 0xE1, 0xEB, 0xC7,
    ],
    &[
        0x53, 0x51, 0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x28, 0x89, 0xF2, 0x89, 0x45, 0xFC,
        0x8B, 0x75, 0xFC, 0x8B, 0xB6, 0xF8, 0x00, 0x00, 0x00, 0x8D, 0x04, 0xB5, 0x00, 0x00, 0x00,
        0x00, 0x01, 0xF0, 0xC1, 0xE0, 0x02, 0x01, 0xF0, 0x8B, 0x35, 0xA4, 0xF1, 0x64, 0x00, 0xC1,
        0xE0, 0x02, 0x8D, 0x7D, 0xF0, 0x01, 0xC6, 0xA5, 0xA5, 0xA5, 0x8B, 0x5D, 0xFC, 0x8D, 0x4D,
        0xE4, 0x8D, 0x45, 0xF0, 0x8D, 0x7D, 0xD8, 0x83, 0xC3, 0x08, 0x8D, 0x75, 0xE4, 0xD9, 0x00,
        0xD8, 0x23, 0xD9, 0x40, 0x04, 0xD8, 0x63, 0x04, 0xD9, 0x40, 0x08, 0xD8, 0x63, 0x08, 0xD9,
        0x59, 0x08, 0xD9, 0x59, 0x04, 0xD9, 0x19, 0xA5, 0xA5, 0xA5, 0x8D, 0x75, 0xD8, 0x89, 0xD7,
        0xA5, 0xA5, 0xA5, 0x89, 0xD0, 0x89, 0xEC, 0x5D, 0x5F, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x28, 0x89, 0xF2, 0x89, 0x45, 0xFC,
        0x8B, 0x75, 0xFC, 0x8B, 0xB6, 0xF8, 0x00, 0x00, 0x00, 0x8D, 0x04, 0xB5, 0x00, 0x00, 0x00,
        0x00, 0x01, 0xF0, 0xC1, 0xE0, 0x02, 0x01, 0xF0, 0x8B, 0x35, 0xA4, 0xF1, 0x64, 0x00, 0xC1,
        0xE0, 0x02, 0x8D, 0x7D, 0xF0, 0x01, 0xC6, 0xA5, 0xA5, 0xA5, 0x8B, 0x5D, 0xFC, 0x8D, 0x4D,
        0xE4, 0x8D, 0x45, 0xF0, 0x8D, 0x7D, 0xD8, 0x83, 0xC3, 0x08, 0x8D, 0x75, 0xE4, 0xD9, 0x00,
        0xD8, 0x23, 0xD9, 0x40, 0x04, 0xD8, 0x63, 0x04, 0xD9, 0x40, 0x08, 0xD8, 0x63, 0x08, 0xD9,
        0x59, 0x08, 0xD9, 0x59, 0x04, 0xD9, 0x19, 0xA5, 0xA5, 0xA5, 0x8D, 0x75, 0xD8, 0x89, 0xD7,
        0xA5, 0xA5, 0xA5, 0x89, 0xD0, 0x89, 0xEC, 0x5D, 0x5F, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x83, 0x7D, 0xF4,
        0x00, 0x75, 0x04, 0x30, 0xC0, 0xEB, 0x59, 0x8B, 0x7D, 0xF4, 0x29, 0xC9, 0x49, 0x31, 0xC0,
        0xF2, 0xAE, 0xF7, 0xD1, 0x49, 0x89, 0x4D, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x7C, 0x06, 0x83,
        0x7D, 0xFC, 0x08, 0x7E, 0x09, 0x30, 0xC0, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x59, 0xC3, 0x31,
        0xF6, 0x89, 0x75, 0xF8, 0xEB, 0x06, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x8B, 0x45, 0xF8,
        0x3B, 0x45, 0xFC, 0x7D, 0x1D, 0x8B, 0x45, 0xF4, 0x03, 0x45, 0xF8, 0x8A, 0x00, 0x25, 0xFF,
        0x00, 0x00, 0x00, 0xE8, 0x3E, 0xFF, 0xFF, 0xFF, 0x84, 0xC0, 0x75, 0xDC, 0x89, 0xEC, 0x5D,
        0x5F, 0x5E, 0x59, 0xC3, 0xB0, 0x01, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x3C, 0x89, 0x45, 0xF8, 0xFF,
        0x15, 0x1C, 0x80, 0x9E, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x70, 0x89,
        0x45, 0xF4, 0x81, 0x7D, 0xF4, 0x00, 0x00, 0x20, 0x00, 0x7D, 0x44, 0xB9, 0x06, 0x00, 0x00,
        0x00, 0x8D, 0x7D, 0xC4, 0xBE, 0x70, 0xE8, 0x5B, 0x00, 0xF3, 0xA5, 0xB9, 0x06, 0x00, 0x00,
        0x00, 0x8D, 0x7D, 0xDC, 0xBE, 0x88, 0xE8, 0x5B, 0x00, 0xF3, 0xA5, 0x8B, 0x45, 0xF8, 0x8B,
        0x4C, 0x85, 0xC4, 0x51, 0x8B, 0x45, 0xF4, 0x50, 0x8B, 0x45, 0xF8, 0x8B, 0x5C, 0x85, 0xDC,
        0x53, 0x68, 0x6C, 0xC7, 0x59, 0x00, 0x68, 0x56, 0x45, 0x5C, 0x00, 0xE8, 0x16, 0x0C, 0x05,
        0x00, 0x83, 0xC4, 0x14, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x56, 0x83, 0xEC, 0x04, 0x8B, 0x1D, 0x50, 0x47, 0x5C, 0x00, 0x8B, 0x35, 0x4C,
        0x47, 0x5C, 0x00, 0x89, 0xF0, 0xC1, 0xE0, 0x05, 0x89, 0x04, 0x24, 0x89, 0xE0, 0x89, 0xD9,
        0xE8, 0xDD, 0x99, 0x01, 0x00, 0x8B, 0x35, 0x4C, 0x47, 0x5C, 0x00, 0x89, 0xC3, 0x85, 0xC0,
        0x74, 0x34, 0x52, 0x8B, 0x74, 0x24, 0x04, 0xC1, 0xEE, 0x05, 0x31, 0xD2, 0x85, 0xF6, 0x7E,
        0x23, 0xC7, 0x43, 0x1C, 0x45, 0x45, 0x52, 0x46, 0x42, 0x89, 0x4B, 0x18, 0x89, 0xD9, 0x83,
        0xC3, 0x20, 0x39, 0xF2, 0x7C, 0xEC, 0x8D, 0x80, 0x00, 0x00, 0x00, 0x00, 0x8D, 0x92, 0x00,
        0x00, 0x00, 0x00, 0x8D, 0x40, 0x00, 0x89, 0xCB, 0x5A, 0x89, 0x35, 0x4C, 0x47, 0x5C, 0x00,
        0x89, 0x1D, 0x50, 0x47, 0x5C, 0x00, 0x83, 0xC4, 0x04, 0x5E, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x31, 0xD2, 0x89, 0x55, 0xFC,
        0xEB, 0x06, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x3B, 0x05, 0x60, 0x1A,
        0x66, 0x00, 0x7D, 0x4E, 0x8B, 0x45, 0xFC, 0x8B, 0x04, 0x85, 0x88, 0x1A, 0x66, 0x00, 0xF6,
        0x80, 0xF8, 0x01, 0x00, 0x00, 0x01, 0x75, 0x13, 0x8B, 0x45, 0xFC, 0x8B, 0x04, 0x85, 0x88,
        0x1A, 0x66, 0x00, 0xF6, 0x80, 0xF8, 0x01, 0x00, 0x00, 0x20, 0x74, 0xC9, 0x8B, 0x45, 0xFC,
        0x8B, 0x14, 0x85, 0x88, 0x1A, 0x66, 0x00, 0x8B, 0x45, 0xF8, 0x83, 0xC0, 0x08, 0xE8, 0x43,
        0xFF, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0xB0, 0x8B, 0x45, 0xFC, 0x8B, 0x04, 0x85, 0x88, 0x1A,
        0x66, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x31, 0xD2, 0x89, 0x55, 0xF8,
        0x89, 0x55, 0xFC, 0x89, 0x55, 0xF4, 0xEB, 0x0C, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x8B,
        0x45, 0xF4, 0xFF, 0x45, 0xF4, 0x8B, 0x45, 0xF4, 0x3B, 0x05, 0x44, 0x4A, 0x68, 0x00, 0x7D,
        0x41, 0x8B, 0x55, 0xF4, 0x8D, 0x04, 0xD5, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1, 0xE0,
        0x02, 0x29, 0xD0, 0x83, 0x3C, 0xC5, 0x54, 0x4A, 0x68, 0x00, 0x07, 0x75, 0xD4, 0x8B, 0x45,
        0xF0, 0x3B, 0x45, 0xF8, 0x75, 0xC6, 0x8B, 0x55, 0xF4, 0x8D, 0x04, 0xD5, 0x00, 0x00, 0x00,
        0x00, 0x01, 0xD0, 0xC1, 0xE0, 0x02, 0x29, 0xD0, 0x8B, 0x04, 0xC5, 0xAE, 0x4A, 0x68, 0x00,
        0xC1, 0xF8, 0x10, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0xE8, 0xB4, 0xCB, 0xFF, 0xFF, 0x89, 0x45, 0xFC,
        0x83, 0x7D, 0xFC, 0x00, 0x74, 0x51, 0x8B, 0x45, 0xFC, 0xF6, 0x80, 0x78, 0x03, 0x00, 0x00,
        0x08, 0x74, 0x3E, 0x8B, 0x45, 0xFC, 0xE8, 0xE7, 0xCB, 0xFF, 0xFF, 0x89, 0x45, 0xF8, 0x83,
        0x7D, 0xF8, 0x00, 0x74, 0x0C, 0x8B, 0x45, 0xFC, 0x8B, 0x10, 0x8B, 0x45, 0xF8, 0x89, 0x10,
        0xEB, 0x0A, 0x8B, 0x45, 0xFC, 0x8B, 0x00, 0xA3, 0x24, 0xA2, 0x68, 0x00, 0x8B, 0x45, 0xFC,
        0xE8, 0xD0, 0xE2, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0xE8, 0x28, 0x07, 0x0D, 0x00, 0xE8, 0x63,
        0xCB, 0xFF, 0xFF, 0xEB, 0xAD, 0xE8, 0x7C, 0xCB, 0xFF, 0xFF, 0xEB, 0xA6, 0xE8, 0xF5, 0x07,
        0x00, 0x00, 0xE8, 0x00, 0xE9, 0xFF, 0xFF, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x1C, 0x89, 0x45, 0xE4, 0x89, 0x55, 0xE8, 0x89, 0x5D, 0xEC,
        0x89, 0x4D, 0xF0, 0x8B, 0x55, 0xE8, 0x8B, 0x45, 0xE4, 0xE8, 0x83, 0xF3, 0xFF, 0xFF, 0x89,
        0x45, 0xFC, 0x8B, 0x55, 0xFC, 0x8B, 0x45, 0xE4, 0xE8, 0xB5, 0xF3, 0xFF, 0xFF, 0x89, 0x45,
        0xF4, 0x83, 0x7D, 0xF4, 0x00, 0x75, 0x06, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3, 0x8B, 0x55,
        0xEC, 0x8B, 0x45, 0xF4, 0xE8, 0x9B, 0xF9, 0xFF, 0xFF, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8,
        0x00, 0x75, 0x06, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3, 0x8B, 0x55, 0xF0, 0x83, 0xE2, 0x01,
        0x8B, 0x45, 0xF8, 0x8A, 0x58, 0x08, 0x80, 0xE3, 0xFD, 0x01, 0xD2, 0x88, 0x58, 0x08, 0x8B,
        0x45, 0xF8, 0x09, 0x50, 0x08, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x51, 0x56, 0x57, 0x55, 0x83, 0xEC, 0x10, 0x89, 0x04, 0x24, 0x31, 0xF6, 0x31, 0xFF,
        0x8D, 0x4C, 0x24, 0x0C, 0x8D, 0x5C, 0x24, 0x08, 0x8D, 0x54, 0x24, 0x04, 0x89, 0xE0, 0xE8,
        0x52, 0xFD, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x2B, 0x8B, 0x54, 0x24, 0x04, 0x81, 0xFA, 0x93,
        0x00, 0x00, 0x00, 0x75, 0x06, 0x8B, 0x74, 0x24, 0x0C, 0xEB, 0xD7, 0x81, 0xFA, 0x92, 0x00,
        0x00, 0x00, 0x75, 0x09, 0x8B, 0x7C, 0x24, 0x08, 0x8B, 0x2C, 0x24, 0xEB, 0xC6, 0x81, 0xFA,
        0xFE, 0x00, 0x00, 0x00, 0x75, 0xBE, 0x83, 0xFF, 0x03, 0x74, 0x0B, 0x31, 0xC0, 0x83, 0xC4,
        0x10, 0x5D, 0x5F, 0x5E, 0x59, 0x5B, 0xC3, 0xC6, 0x45, 0x00, 0x02, 0x8B, 0x3E, 0x57, 0xFF,
        0x15, 0xA0, 0x6D, 0x9E, 0x00, 0x83, 0xC4, 0x10, 0x5D, 0x5F, 0x5E, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x18, 0x89, 0x45, 0xE8, 0x89, 0x55, 0xEC, 0x8D,
        0x45, 0xF8, 0x50, 0x8B, 0x45, 0xEC, 0x8D, 0x4D, 0xFC, 0xBA, 0x03, 0x3B, 0x59, 0x00, 0x31,
        0xDB, 0xE8, 0x4C, 0xB1, 0x0E, 0x00, 0x8B, 0x45, 0xEC, 0x8B, 0x55, 0xFC, 0x01, 0xD0, 0x89,
        0x45, 0xF0, 0x8B, 0x55, 0xF8, 0xB8, 0x0B, 0x3B, 0x59, 0x00, 0x31, 0xDB, 0xE8, 0x12, 0x4A,
        0x0E, 0x00, 0x89, 0x45, 0xF4, 0x8B, 0x5D, 0xF8, 0x8B, 0x55, 0xF4, 0x8B, 0x45, 0xF0, 0xE8,
        0xD1, 0x76, 0x0E, 0x00, 0x8B, 0x45, 0xF4, 0xE8, 0xE9, 0xE2, 0x08, 0x00, 0x8B, 0x45, 0xE8,
        0x8B, 0x80, 0x4C, 0x04, 0x00, 0x00, 0x8B, 0x90, 0x38, 0x1F, 0x00, 0x00, 0x8B, 0x45, 0xF4,
        0x89, 0x90, 0x38, 0x1F, 0x00, 0x00, 0x8B, 0x45, 0xF4, 0x89, 0xEC, 0x5D, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x31, 0xD2, 0x89, 0x55, 0xFC,
        0x8B, 0x45, 0xF8, 0x83, 0xF8, 0x48, 0x72, 0x4D, 0x76, 0x20, 0x83, 0xF8, 0x4D, 0x72, 0x3F,
        0x76, 0x34, 0x83, 0xF8, 0x50, 0x74, 0x1D, 0xEB, 0x49, 0xC7, 0x45, 0xFC, 0x0D, 0x00, 0x00,
        0x00, 0xEB, 0x40, 0xC7, 0x45, 0xFC, 0x1B, 0x00, 0x00, 0x00, 0xEB, 0x37, 0xC7, 0x45, 0xFC,
        0x00, 0x48, 0x00, 0x00, 0xEB, 0x2E, 0xC7, 0x45, 0xFC, 0x00, 0x50, 0x00, 0x00, 0xEB, 0x25,
        0xC7, 0x45, 0xFC, 0x00, 0x4B, 0x00, 0x00, 0xEB, 0x1C, 0xC7, 0x45, 0xFC, 0x00, 0x4D, 0x00,
        0x00, 0xEB, 0x13, 0x83, 0xF8, 0x4B, 0x74, 0xE9, 0xEB, 0x0C, 0x83, 0xF8, 0x01, 0x72, 0x07,
        0x76, 0xC5, 0x83, 0xF8, 0x1C, 0x74, 0xB7, 0x8B, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x31, 0xD2, 0x89,
        0x55, 0xFC, 0x8B, 0x45, 0xF8, 0x68, 0x05, 0xEA, 0x59, 0x00, 0x83, 0xC0, 0x04, 0x50, 0xFF,
        0x15, 0x90, 0x5F, 0x82, 0x00, 0x83, 0xC4, 0x08, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0xFB,
        0x75, 0x05, 0x31, 0xDB, 0x89, 0x5D, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x75, 0x09, 0xFF, 0x15,
        0xAC, 0x5F, 0x82, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xF8, 0x83, 0x78, 0x54, 0x00, 0x74,
        0x0B, 0x8B, 0x45, 0xFC, 0x31, 0xD2, 0x8B, 0x4D, 0xF8, 0xFF, 0x51, 0x54, 0x83, 0x7D, 0xFC,
        0x00, 0x75, 0x0C, 0xC7, 0x05, 0x8C, 0x36, 0x85, 0x00, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x08,
        0x31, 0xC9, 0x89, 0x0D, 0x8C, 0x36, 0x85, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
];

// ---------------------------------------------------------------------------
// Shared dump tables (pairfinal unless an array is indexed by R621GM_DUMPS).
// ---------------------------------------------------------------------------

/// `dword_661A60` (entity count) and the 8 pointers at `dword_661A88`.
pub const R621GM_ENTITY_COUNT: [u32; 7] = [8, 8, 8, 8, 8, 0, 8];
pub const R621GM_ENTITY_PTRS: [u32; 8] = [
    0x0066_1D98,
    0x0066_286C,
    0x0066_3340,
    0x0066_3E14,
    0x0066_48E8,
    0x0066_53BC,
    0x0066_5E90,
    0x0066_6964,
];
/// `byte[entity + 0x1F8]` for the 8 entities in pairfinal (0x05 then 0x0B x 7).
pub const R621GM_ENTITY_FLAGS: [u8; 8] = [0x05, 0x0B, 0x0B, 0x0B, 0x0B, 0x0B, 0x0B, 0x0B];
/// `dbl_5914D8` = 490000.0 (the radius-squared threshold of sub_40C9E0).
pub const R621GM_RADIUS_SQ_BITS: u64 = 0x411D_E840_0000_0000;
pub const R621GM_RADIUS_SQ_F64: f64 = 490000.0;

// ---------------------------------------------------------------------------
// sub_41B1D0 / sub_41B250 -- table[idx*84] - entity.pos (three f32 components)
// ---------------------------------------------------------------------------
pub const R621GM_41B1D0_INDEX_OFF: u32 = 0xF8;
pub const R621GM_41B1D0_STRIDE: u32 = 84;
pub const R621GM_41B1D0_TABLE_PTR: [u32; 7] = [
    0x05C3_702C,
    0x032A_702C,
    0x0335_702C,
    0x032C_702C,
    0x032A_702C,
    0, // dialog has no 0x64F1A4 mapping
    0x0322_702C,
];
/// pairfinal entity[0] has index 1065 at +0xF8; all six dumps with entities agree.
pub const R621GM_41B1D0_ENTITY0_INDEX: u32 = 1065;
/// Table entry 1065 in pairfinal: 0x05C3702C + 84*1065 = 0x05C4CDA0.
pub const R621GM_41B1D0_ENTRY0_VA: u32 = 0x05C4_CDA0;
/// f32 bits at 0x05C4CDA0 (x,y,z); identical in all six dumps with entities.
pub const R621GM_41B1D0_TABLE_BITS: [u32; 3] = [0xC2A4_CCA0, 0x40F5_A820, 0x427C_204C];
/// Entity 0 position f32 bits per dump: pairfinal, gstatecheck, gstatecheck2,
/// inputlive, inputlive2, pause.
pub const R621GM_41B1D0_POS_BITS: [[u32; 3]; 6] = [
    [0xC2A1_9404, 0x4104_9BF5, 0x4281_E6C1],
    [0xC2A1_C493, 0x4104_D4AA, 0x4282_09E8],
    [0xC2A1_C493, 0x4104_D4AA, 0x4282_09E8],
    [0xC2A1_2658, 0x4104_125C, 0x4281_9790],
    [0xC2A1_215D, 0x4104_0C1D, 0x4281_93F8],
    [0xC2A1_C493, 0x4104_D4AA, 0x4282_09E8],
];
/// Exact f32 result bits of table - entity0 pos for the same six dumps.
pub const R621GM_41B1D0_DELTA_BITS: [[u32; 3]; 6] = [
    [0xBFCE_2700, 0xBF1C_7E50, 0xBFF5_A6C0],
    [0xBFC2_0340, 0xBF20_09A0, 0xBFFE_7080],
    [0xBFC2_0340, 0xBF20_09A0, 0xBFFE_7080],
    [0xBFE9_9200, 0xBF13_E4C0, 0xBFE1_DA80],
    [0xBFEA_D0C0, 0xBF13_80D0, 0xBFE0_F480],
    [0xBFC2_0340, 0xBF20_09A0, 0xBFFE_7080],
];

// ---------------------------------------------------------------------------
// sub_47FF50 -- filename gate (length <= 8, characters validated by sub_47FEF0)
// ---------------------------------------------------------------------------
pub const R621GM_47FF50_FORBIDDEN: [u32; 10] = [0, 9, 42, 47, 58, 60, 62, 63, 92, 124];
pub const R621GM_47FF50_MAX_LEN: usize = 8;
/// Strings read at 0x593B03 and 0x59D0E9 in all seven dumps.
pub const R621GM_47FF50_DUMP_STRINGS: [&str; 3] = [
    "car.fce",
    "hel.fce",
    "bytes, your texture RAM resources are too low to run Need For Speed.",
];

// ---------------------------------------------------------------------------
// sub_5045C0 -- low texture-RAM warning dispatch
// ---------------------------------------------------------------------------
pub const R621GM_5045C0_OBJ_PTRS: [u32; 7] = [
    0x7129_1130,
    0x734E_1890,
    0x734E_1890,
    0x734E_1890,
    0x734E_1890,
    0x7320_0EA0,
    0x7320_0EA0,
];
/// `dword[obj + 0x70]` is 0xC7FFFFFF (signed -939524097) in all seven dumps.
pub const R621GM_5045C0_LOW: i32 = -939_524_097;
pub const R621GM_5045C0_LOW_BITS: u32 = 0xC7FF_FFFF;
pub const R621GM_5045C0_THRESHOLD: i32 = 0x0020_0000;
pub const R621GM_5045C0_MSG_TABLE_VA: u32 = 0x005B_E870;
pub const R621GM_5045C0_TITLE_TABLE_VA: u32 = 0x005B_E888;
pub const R621GM_5045C0_MSG_PTRS: [u32; 6] = [
    0x0059_D0E9,
    0x0059_D171,
    0x0059_D239,
    0x0059_D2F4,
    0x0059_D3A5,
    0x0059_D433,
];
pub const R621GM_5045C0_TITLE_PTRS: [u32; 6] = [
    0x0059_D4D5,
    0x0059_D4DD,
    0x0059_D4E5,
    0x0059_D4F3,
    0x0059_D4FF,
    0x0059_D50A,
];
pub const R621GM_5045C0_TITLES: [&str; 6] = [
    "Warning",
    "Warnung",
    "Avertissement",
    "Advertencia",
    "Attenzione",
    "Varning",
];
pub const R621GM_5045C0_EN_MSG: &str =
    "bytes, your texture RAM resources are too low to run Need For Speed.";
pub const R621GM_5045C0_FORMAT: &str = "%s: At %ld %s\n\n";

// ---------------------------------------------------------------------------
// sub_555410 -- VirtualAlloc-backed 32-byte "FREE" entry pool
// ---------------------------------------------------------------------------
pub const R621GM_555410_COUNT: [u32; 7] = [128, 128, 128, 128, 128, 128, 128];
pub const R621GM_555410_HEADS: [u32; 7] = [
    0x00B4_0CE0,
    0x001F_0CE0,
    0x001F_0CE0,
    0x028F_0CE0,
    0x001F_0CE0,
    0x00A8_0D20,
    0x001F_0CE0,
];
pub const R621GM_555410_BASES: [u32; 7] = [
    0x00B4_0000,
    0x001F_0000,
    0x001F_0000,
    0x028F_0000,
    0x001F_0000,
    0x00A8_0000,
    0x001F_0000,
];
/// Index of the free-list head inside the 128-entry pool (six dumps: 103; dialog 105).
pub const R621GM_555410_HEAD_INDEX: [u32; 7] = [103, 103, 103, 103, 103, 105, 103];
/// Number of entries reachable by following +0x18 from the head (dialog re-pushed 3).
pub const R621GM_555410_FREE_CHAIN: [u32; 7] = [104, 104, 104, 104, 104, 108, 104];
pub const R621GM_555410_TAG_FREE: u32 = 0x4652_4545; // "FREE"
pub const R621GM_555410_ENTRY_SIZE: u32 = 32;
pub const R621GM_555410_PAGE: u32 = 4096;

// ---------------------------------------------------------------------------
// sub_40CA40 -- first flagged entity within radius 700 of (a1+8) x/z
// ---------------------------------------------------------------------------
pub const R621GM_40CA40_POS_BITS: [[u32; 3]; 8] = [
    [0xC2A1_9404, 0x4104_9BF5, 0x4281_E6C1],
    [0xC28E_250D, 0x40CA_6F5E, 0x424F_348E],
    [0xC265_9A62, 0x409A_E14F, 0x423F_8271],
    [0xC244_2CB7, 0x4057_1A0F, 0x420E_D820],
    [0xC20B_E6BD, 0x4011_496F, 0x41FB_3BBD],
    [0xC1DA_7B90, 0x3FCE_13D7, 0x419A_F0D3],
    [0xC154_0F74, 0x3F77_04F0, 0x416B_5DF9],
    [0xC0A7_D2C7, 0x3F19_A3F4, 0x3FF4_4257],
];

// ---------------------------------------------------------------------------
// sub_469050 -- type-7 table lookup, value at +0x5A arithmetic-shifted >> 16
// ---------------------------------------------------------------------------
/// `dword_684A44` is 0 in all seven dumps and 0x684A54 / 0x684AAE read as zero.
pub const R621GM_469050_COUNT: [u32; 7] = [0; 7];
pub const R621GM_469050_FIRST_WORDS: [u32; 7] = [0; 7];
pub const R621GM_469050_VALUE_WORDS: [u32; 7] = [0; 7];
pub const R621GM_469050_STRIDE: usize = 280;
pub const R621GM_469050_TYPE: i32 = 7;
pub const R621GM_469050_VALUE_OFF: usize = 0x5A;
pub const R621GM_469050_SHIFT: u32 = 16;

// ---------------------------------------------------------------------------
// sub_4753B0 -- drain linked list; flag&8 nodes are unlinked and freed
// ---------------------------------------------------------------------------
pub const R621GM_4753B0_HEADS: [u32; 7] = [
    0x052E_F880,
    0x0295_F880,
    0x02A0_F880,
    0x0297_F880,
    0x0295_F880,
    0x0295_F880,
    0x028D_F880,
];
pub const R621GM_4753B0_NODE_COUNTS: [u32; 7] = [23; 7];
/// Number of the 23 nodes whose byte[+0x378]&8 is set, per dump.
pub const R621GM_4753B0_FLAGGED: [u32; 7] = [0; 7];
pub const R621GM_4753B0_FLAG_OFF: u32 = 0x378;
pub const R621GM_4753B0_FLAG_BIT: u8 = 8;
pub const R621GM_4753B0_HEAD_GLOBAL: u32 = 0x0068_A224;

// ---------------------------------------------------------------------------
// sub_4890B0 -- clear bit1 of word[v8+8], then set it from a3&1
// ---------------------------------------------------------------------------
pub const R621GM_4890B0_CALLER_OBJ: [u32; 7] = [0x0069_F67C; 7];
pub const R621GM_4890B0_CALLER_INDEX: [u32; 7] = [0; 7];
pub const R621GM_4890B0_FLAG_OFF: u32 = 8;

// ---------------------------------------------------------------------------
// sub_579C5C -- event stream: 146(len,ptr) + 147(ptr) + 254 terminator
// ---------------------------------------------------------------------------
pub const R621GM_579C5C_IAT_SLOT: u32 = 0x009E_6DA0;
pub const R621GM_579C5C_IAT_VALUES: [u32; 7] = [
    0x1BEF_3074,
    0x1BE2_3074,
    0x1BE2_3074,
    0x1BE3_3074,
    0x1BE1_3074,
    0x1C0B_3074,
    0x1926_3074,
];
/// First four bytes at every one of the seven IAT targets (dump code pointers).
pub const R621GM_579C5C_IAT_HEAD: [u8; 4] = [0x80, 0x3D, 0xF3, 0xA8];
pub const R621GM_579C5C_TAG_147: u32 = 147;
pub const R621GM_579C5C_TAG_146: u32 = 146;
pub const R621GM_579C5C_TAG_254: u32 = 254;
pub const R621GM_579C5C_LEN3: i32 = 3;
pub const R621GM_579C5C_WRITE2: u8 = 2;

// ---------------------------------------------------------------------------
// sub_460F40 -- load "car.fce" at a2+v4, alloc v6 bytes, copy slot 0x1F38
// ---------------------------------------------------------------------------
pub const R621GM_460F40_CAR_FCE_VA: u32 = 0x0059_3B03;
pub const R621GM_460F40_EMPTY_STR_VA: u32 = 0x0059_3B0B;
pub const R621GM_460F40_DUMP_BYTES: &[u8] = b"car.fce\0\0hel.fce\0";
pub const R621GM_460F40_SRC_SLOT_OFF: u32 = 0x44C;
pub const R621GM_460F40_DST_SLOT_OFF: u32 = 0x1F38;

// ---------------------------------------------------------------------------
// sub_49E980 -- scancode/high-word to low-word code table
// ---------------------------------------------------------------------------
pub const R621GM_49E980_MAP: [(u32, u32); 6] = [
    (1, 27),
    (28, 13),
    (0x48, 0x4800),
    (0x4B, 0x4B00),
    (0x4D, 0x4D00),
    (0x50, 0x5000),
];

// ---------------------------------------------------------------------------
// sub_517FE0 -- call IAT(a1+4, "") ; -5 -> 0 ; 0 -> IAT2(); callback(a1,0)
// ---------------------------------------------------------------------------
pub const R621GM_517FE0_IAT_A: u32 = 0x0082_5F90;
pub const R621GM_517FE0_IAT_B: u32 = 0x0082_5FAC;
pub const R621GM_517FE0_STATUS_GLOBAL: u32 = 0x0085_368C;
pub const R621GM_517FE0_IAT_A_VALUES: [u32; 7] = [0; 7];
pub const R621GM_517FE0_IAT_B_VALUES: [u32; 7] = [0; 7];
pub const R621GM_517FE0_STATUS_VALUES: [u32; 7] = [0; 7];
pub const R621GM_517FE0_STR_VA: u32 = 0x0059_EA05;
pub const R621GM_517FE0_CALLBACK_OFF: u32 = 0x54;
pub const R621GM_517FE0_SENTINEL: i32 = -5;

#[cfg(test)]
mod tests {
    use super::*;

    // ---- shared helpers ---------------------------------------------------

    fn f32s(bits: &[u32; 3]) -> [f32; 3] {
        [
            f32::from_bits(bits[0]),
            f32::from_bits(bits[1]),
            f32::from_bits(bits[2]),
        ]
    }

    // ---- 0x0056F830 -------------------------------------------------------

    fn r621gm_56f830_scratch_size(a2: u32, count: u32) -> u32 {
        let n = 12u32 * (a2 + count);
        (n + 3) & !3
    }

    #[test]
    fn r621gm_56f830_stack_scratch_and_record_copy() {
        let code = R621GM_CODE[0];
        assert_eq!(&code[0x14..0x19], &[0xE8, 0x27, 0xE9, 0xFF, 0xFF]);
        assert_eq!(&code[0x27..0x2A], &[0xC1, 0xE0, 0x02]); // shl eax,2 -> 12*(a2+count)
        assert_eq!(&code[0x2A..0x2D], &[0x83, 0xC0, 0x03]); // add eax,3
        assert_eq!(&code[0x2D..0x2F], &[0x24, 0xFC]); // and al,0xFC (align 4)
        assert_eq!(&code[0x31..0x36], &[0xE8, 0xCA, 0xD5, 0xFF, 0xFF]); // call stackavail_
        assert_eq!(&code[0x4D..0x52], &[0xE8, 0xDE, 0x8D, 0xFD, 0xFF]); // call 0x548660
        assert_eq!(&code[0x5C..0x61], &[0xE8, 0xCF, 0xFE, 0xFF, 0xFF]); // call 0x56F760
        assert_eq!(&code[0x68..0x6D], &[0xE8, 0xE3, 0xD5, 0xFF, 0xFF]); // call alloca probe
        assert_eq!(R621GM_SIZES[0], 117);

        // sub_56E170(a3) is *a3 (count), and the stack scratch is 12*(a2+count) bytes.
        // The comparison is unsigned `cmp ecx,eax; jb` (size strictly below available).
        fn model(a2: u32, count: u32, avail: u32, src: &[u8]) -> (Option<u32>, i32, Vec<u8>, u32) {
            let size = r621gm_56f830_scratch_size(a2, count);
            let mut buf = Vec::new();
            let mut scratch = None;
            if size < avail {
                scratch = Some(size);
                buf.resize(size as usize, 0u8);
                let n = (12 * a2 as usize).min(src.len());
                buf[..n].copy_from_slice(&src[..n]);
            }
            (scratch, count as i32 - 1, buf, size)
        }

        assert_eq!(r621gm_56f830_scratch_size(2, 5), 84);
        assert_eq!(12 * (2 + 5), 84);
        assert_eq!(r621gm_56f830_scratch_size(0, 0), 0);
        assert_eq!(r621gm_56f830_scratch_size(1, 1), 24);

        let rec = [0xABu8; 24];
        let (scratch, tail, buf, size) = model(2, 5, 100, &rec);
        assert_eq!(scratch, Some(84));
        assert_eq!(tail, 4);
        assert_eq!(size, 84);
        assert_eq!(&buf[..24], &rec);
        assert!(buf[24..].iter().all(|&b| b == 0));

        // avail == size is NOT enough (`jb` is strict): no scratch buffer.
        let (scratch, tail, buf, _) = model(2, 5, 84, &rec);
        assert_eq!(scratch, None);
        assert_eq!(tail, 4);
        assert!(buf.is_empty());

        // count == 0 -> tail argument count-1 == -1 (sub_56F760 takes its -1 path).
        let (scratch, tail, buf, _) = model(2, 0, 100, &[]);
        assert_eq!(scratch, Some(24));
        assert_eq!(tail, -1);
        assert_eq!(buf.len(), 24);
    }

    // ---- 0x0041B1D0 -------------------------------------------------------

    fn r621gm_rel_bits(table: &[u32; 3], pos: &[u32; 3]) -> [u32; 3] {
        let t = f32s(table);
        let p = f32s(pos);
        [
            (t[0] - p[0]).to_bits(),
            (t[1] - p[1]).to_bits(),
            (t[2] - p[2]).to_bits(),
        ]
    }

    #[test]
    fn r621gm_41b1d0_relative_position_from_dump_f32() {
        let code = R621GM_CODE[1];
        assert_eq!(&code[0x12..0x18], &[0x8B, 0xB6, 0xF8, 0x00, 0x00, 0x00]); // +0xF8 index
        assert_eq!(&code[0x26..0x2C], &[0x8B, 0x35, 0xA4, 0xF1, 0x64, 0x00]); // table ptr
        assert_eq!(&code[0x4B..0x4D], &[0xD8, 0x23]); // fsub [ebx]
        assert_eq!(&code[0x50..0x52], &[0xD8, 0x63]); // fsub [ebx+4]
        assert_eq!(&code[0x56..0x58], &[0xD8, 0x63]); // fsub [ebx+8]
        assert_eq!(R621GM_SIZES[1], 118);

        // stride = ((idx*5)<<2 + idx)<<2 = 84*idx
        assert_eq!(84 * R621GM_41B1D0_ENTITY0_INDEX, 89460);
        assert_eq!(
            0x05C3_702C + 84 * R621GM_41B1D0_ENTITY0_INDEX,
            R621GM_41B1D0_ENTRY0_VA
        );
        assert_eq!(
            R621GM_41B1D0_TABLE_PTR[0] + 84 * R621GM_41B1D0_ENTITY0_INDEX,
            R621GM_41B1D0_ENTRY0_VA
        );

        for k in 0..6 {
            assert_eq!(
                r621gm_rel_bits(&R621GM_41B1D0_TABLE_BITS, &R621GM_41B1D0_POS_BITS[k]),
                R621GM_41B1D0_DELTA_BITS[k],
                "dump index {k}"
            );
        }
        // Explicit f32 view of the pairfinal triple (dump entity 0).
        let pf = r621gm_rel_bits(&R621GM_41B1D0_TABLE_BITS, &R621GM_41B1D0_POS_BITS[0]);
        let pf_f = f32s(&pf);
        assert!((pf_f[0] - (-1.6105652)).abs() < 1e-6);
        assert!((pf_f[1] - (-0.6113024)).abs() < 1e-6);
        assert!((pf_f[2] - (-1.9191513)).abs() < 1e-6);
    }

    // ---- 0x0041B250 -------------------------------------------------------

    #[test]
    fn r621gm_41b250_relative_position_alias_same_bytes() {
        // Byte-identical alias: same sha256 and fnv64, same 118 bytes.
        assert_eq!(R621GM_CODE[1], R621GM_CODE[2]);
        assert_eq!(R621GM_CODE_SHA256[1], R621GM_CODE_SHA256[2]);
        assert_eq!(R621GM_CODE_FNV64[1], R621GM_CODE_FNV64[2]);
        assert_eq!(R621GM_SIZES[1], R621GM_SIZES[2]);
        assert_eq!(R621GM_SIZES[2], 118);

        // Same table/pos subtraction as sub_41B1D0 for every dump triple.
        for k in 0..6 {
            assert_eq!(
                r621gm_rel_bits(&R621GM_41B1D0_TABLE_BITS, &R621GM_41B1D0_POS_BITS[k]),
                R621GM_41B1D0_DELTA_BITS[k]
            );
        }
        assert_eq!(
            &R621GM_CODE[2][0x26..0x2C],
            &[0x8B, 0x35, 0xA4, 0xF1, 0x64, 0x00]
        );
        assert_eq!(&R621GM_CODE[2][0x4B..0x4D], &[0xD8, 0x23]);
    }

    // ---- 0x0047FF50 -------------------------------------------------------

    #[test]
    fn r621gm_47ff50_filename_gate() {
        let code = R621GM_CODE[3];
        assert_eq!(&code[0x2C..0x30], &[0x83, 0x7D, 0xFC, 0x08]); // len <= 8
        assert_eq!(&code[0x5D..0x62], &[0xE8, 0x3E, 0xFF, 0xFF, 0xFF]); // call 0x47FEF0
        assert_eq!(&code[0x62..0x64], &[0x84, 0xC0]); // test al,al
        assert_eq!(R621GM_SIZES[3], 118);

        fn raw_char_ok(c: u32) -> bool {
            if c < 0x3A {
                if c < 9 {
                    c != 0
                } else if c <= 9 {
                    false
                } else if c < 0x2A {
                    true
                } else if c <= 0x2A {
                    false
                } else {
                    c != 47
                }
            } else if c <= 0x3A {
                false
            } else if c < 0x3F {
                if c < 0x3C {
                    true
                } else if c <= 0x3C {
                    false
                } else {
                    c != 62
                }
            } else if c <= 0x3F {
                false
            } else if c >= 0x5C {
                if c > 0x5C {
                    c != 124
                } else {
                    false
                }
            } else {
                true
            }
        }
        fn allowed(c: u32) -> bool {
            !R621GM_47FF50_FORBIDDEN.contains(&c)
        }
        for c in 0..256u32 {
            assert_eq!(raw_char_ok(c), allowed(c), "char {c}");
        }
        assert_eq!((0..256u32).filter(|&c| allowed(c)).count(), 246);

        fn gate(s: &[u8]) -> bool {
            s.len() <= R621GM_47FF50_MAX_LEN && s.iter().all(|&c| allowed(c as u32))
        }
        assert!(gate(R621GM_47FF50_DUMP_STRINGS[0].as_bytes())); // "car.fce"
        assert!(gate(R621GM_47FF50_DUMP_STRINGS[1].as_bytes())); // "hel.fce"
        assert!(!gate(R621GM_47FF50_DUMP_STRINGS[2].as_bytes())); // ',' forbidden
        assert!(gate(b""));
        assert!(gate(b"ABCDEFGH"));
        assert!(!gate(b"ABCDEFGHI"));
        assert!(!gate(b"a/b"));
        assert!(!gate(b"a:b"));
        assert!(!gate(b"a\\b"));
        assert!(!gate(b"a|b"));
        assert!(!gate(b"a*b"));
        assert!(!gate(&[0u8]));
        assert!(gate(b"a=b"));
        assert!(!gate(b"a<b"));
        assert!(!gate(b"a?b"));
    }

    // ---- 0x005045C0 -------------------------------------------------------

    #[test]
    fn r621gm_5045c0_low_texture_ram_message() {
        let code = R621GM_CODE[4];
        assert_eq!(&code[0x0E..0x14], &[0xFF, 0x15, 0x1C, 0x80, 0x9E, 0x00]); // call [0x9E801C]
        assert_eq!(
            &code[0x20..0x27],
            &[0x81, 0x7D, 0xF4, 0x00, 0x00, 0x20, 0x00]
        ); // cmp [ebp-0xC],0x200000
        assert_eq!(&code[0x5B..0x60], &[0x68, 0x6C, 0xC7, 0x59, 0x00]); // format 0x59C76C
        assert_eq!(&code[0x60..0x65], &[0x68, 0x56, 0x45, 0x5C, 0x00]); // stream 0x5C4556
        assert_eq!(&code[0x65..0x6A], &[0xE8, 0x16, 0x0C, 0x05, 0x00]); // call 0x555240
        assert_eq!(R621GM_SIZES[4], 118);

        assert_eq!(R621GM_5045C0_LOW_BITS, 0xC7FF_FFFF);
        assert_eq!(R621GM_5045C0_LOW as u32, R621GM_5045C0_LOW_BITS);
        assert!(R621GM_5045C0_LOW < R621GM_5045C0_THRESHOLD);
        assert_eq!(R621GM_5045C0_THRESHOLD, 2 * 1024 * 1024);

        assert_eq!(R621GM_5045C0_FORMAT.len(), 15);
        assert_eq!(R621GM_5045C0_EN_MSG.len(), 68);
        assert_eq!(R621GM_5045C0_TITLES[0], "Warning");
        assert_eq!(R621GM_5045C0_TITLES[5], "Varning");
        assert_eq!(R621GM_5045C0_TITLES[2].len(), 13);
        assert_eq!(
            R621GM_5045C0_TITLE_TABLE_VA - R621GM_5045C0_MSG_TABLE_VA,
            0x18
        );

        fn model(idx: usize, low: i32) -> Option<(&'static str, &'static str, i32)> {
            if low < R621GM_5045C0_THRESHOLD {
                Some((R621GM_5045C0_TITLES[idx], R621GM_5045C0_EN_MSG, low))
            } else {
                None
            }
        }
        for idx in 0..6 {
            let (title, msg, low) = model(idx, R621GM_5045C0_LOW).unwrap();
            assert_eq!(title, R621GM_5045C0_TITLES[idx]);
            assert_eq!(msg, R621GM_5045C0_EN_MSG);
            assert_eq!(low, -939_524_097);
        }
        assert!(model(0, R621GM_5045C0_THRESHOLD).is_none());
        assert!(model(0, R621GM_5045C0_THRESHOLD + 1).is_none());
        assert!(model(0, R621GM_5045C0_THRESHOLD - 1).is_some());
        assert!(model(0, 0).is_some());
        assert!(model(0, -1).is_some());
    }

    // ---- 0x00555410 -------------------------------------------------------

    #[test]
    fn r621gm_555410_virtualalloc_free_list() {
        let code = R621GM_CODE[5];
        assert_eq!(&code[0x14..0x17], &[0xC1, 0xE0, 0x05]); // shl eax,5 -> 32*count
        assert_eq!(&code[0x1E..0x23], &[0xE8, 0xDD, 0x99, 0x01, 0x00]); // call 0x56EE10
        assert_eq!(
            &code[0x3D..0x44],
            &[0xC7, 0x43, 0x1C, 0x45, 0x45, 0x52, 0x46]
        ); // [ebx+0x1C] = "FREE"
        assert_eq!(&code[0x4A..0x4D], &[0x83, 0xC3, 0x20]); // ebx += 32
        assert_eq!(&code[0x63..0x69], &[0x89, 0x35, 0x4C, 0x47, 0x5C, 0x00]); // store count
        assert_eq!(&code[0x69..0x6F], &[0x89, 0x1D, 0x50, 0x47, 0x5C, 0x00]); // store head
        assert_eq!(R621GM_SIZES[5], 118);

        fn page_round(size: u32) -> u32 {
            let page = R621GM_555410_PAGE;
            page * ((page + size - 1) / page)
        }
        assert_eq!(page_round(32 * 128), 4096);
        assert_eq!(page_round(4096) / 32, 128);
        assert_eq!(R621GM_555410_COUNT, [128; 7]);

        // Build a fresh 128-entry pool with prev links (base..base+32*127).
        fn build(base: u32) -> Vec<(u32, u32)> {
            let mut v = Vec::new();
            for i in 0..128u32 {
                let addr = base + 32 * i;
                let prev = if i == 0 { 0 } else { addr - 32 };
                v.push((prev, R621GM_555410_TAG_FREE));
            }
            v
        }
        let pool = build(0x00B4_0000);
        assert_eq!(pool.len(), 128);
        assert!(pool.iter().all(|&(_, tag)| tag == R621GM_555410_TAG_FREE));
        assert_eq!(pool[0].0, 0);
        assert_eq!(pool[127].0, 0x00B4_0000 + 32 * 126);
        // head after 24 pops (sub_555490 walks +0x18 and pops): index 103.
        let head_idx = 127 - 24;
        assert_eq!(head_idx, 103);
        assert_eq!(0x00B4_0000 + 32 * head_idx, R621GM_555410_HEADS[0]);
        assert_eq!(
            R621GM_555410_HEADS[0],
            R621GM_555410_BASES[0] + 32 * R621GM_555410_HEAD_INDEX[0]
        );
        for k in 0..7 {
            assert_eq!(
                R621GM_555410_BASES[k] + 32 * R621GM_555410_HEAD_INDEX[k],
                R621GM_555410_HEADS[k],
                "dump {k}"
            );
            assert!(R621GM_555410_FREE_CHAIN[k] <= 128);
        }
        // Dialog has 3 re-pushed entries (105 -> 106 -> 107 -> 104 -> ...).
        assert_eq!(R621GM_555410_HEAD_INDEX[5], 105);
        assert_eq!(R621GM_555410_FREE_CHAIN[5], 108);
    }

    // ---- 0x0040CA40 -------------------------------------------------------

    #[test]
    fn r621gm_40ca40_first_entity_within_radius() {
        let code = R621GM_CODE[6];
        assert_eq!(&code[0x1A..0x20], &[0x3B, 0x05, 0x60, 0x1A, 0x66, 0x00]); // cmp eax,[0x661A60]
        assert_eq!(
            &code[0x2C..0x33],
            &[0xF6, 0x80, 0xF8, 0x01, 0x00, 0x00, 0x01]
        ); // test byte [eax+0x1F8],1
        assert_eq!(
            &code[0x3F..0x46],
            &[0xF6, 0x80, 0xF8, 0x01, 0x00, 0x00, 0x20]
        ); // test byte [eax+0x1F8],0x20
        assert_eq!(&code[0x58..0x5D], &[0xE8, 0x43, 0xFF, 0xFF, 0xFF]); // call 0x40C9E0
        assert_eq!(R621GM_SIZES[6], 119);

        assert_eq!(R621GM_RADIUS_SQ_F64, 490000.0);
        assert_eq!(f64::from_bits(R621GM_RADIUS_SQ_BITS), R621GM_RADIUS_SQ_F64);
        assert_eq!(f64::from_bits(R621GM_RADIUS_SQ_BITS).sqrt(), 700.0);

        fn first_entity(flags: &[u8], pos: &[[f32; 3]], px: f32, pz: f32) -> Option<usize> {
            for i in 0..flags.len() {
                if flags[i] & 1 == 0 && flags[i] & 0x20 == 0 {
                    continue;
                }
                let dx = px - pos[i][0];
                let dz = pz - pos[i][2];
                let sum = dx * dx + dz * dz;
                if (sum as f64) <= R621GM_RADIUS_SQ_F64 {
                    return Some(i);
                }
            }
            None
        }

        let pos: [[f32; 3]; 8] = [
            f32s(&R621GM_40CA40_POS_BITS[0]),
            f32s(&R621GM_40CA40_POS_BITS[1]),
            f32s(&R621GM_40CA40_POS_BITS[2]),
            f32s(&R621GM_40CA40_POS_BITS[3]),
            f32s(&R621GM_40CA40_POS_BITS[4]),
            f32s(&R621GM_40CA40_POS_BITS[5]),
            f32s(&R621GM_40CA40_POS_BITS[6]),
            f32s(&R621GM_40CA40_POS_BITS[7]),
        ];
        let flags = R621GM_ENTITY_FLAGS;
        // All 8 dump flags (0x05, 0x0B x7) pass the bit0|bit5 gate.
        assert!(flags.iter().all(|&f| (f & 1) != 0 || (f & 0x20) != 0));
        // Point at entity 0 -> entity 0 (first match in list order).
        assert_eq!(first_entity(&flags, &pos, pos[0][0], pos[0][2]), Some(0));
        // x=650: entities 0..2 are out of radius, entity 3 is the first match.
        assert_eq!(first_entity(&flags, &pos, 650.0, 0.0), Some(3));
        // x=700: nobody is within 700.
        assert_eq!(first_entity(&flags, &pos, 700.0, 0.0), None);
        assert_eq!(first_entity(&flags, &pos, 1000.0, 1000.0), None);
        // Exact boundary dx == 700 is inclusive (`<=`).
        assert_eq!(
            first_entity(&flags, &pos, pos[0][0] + 700.0, pos[0][2]),
            Some(0)
        );

        // Flag gate: 0x04 fails, 0x20 passes, 0x01 passes, 0x00 fails.
        let all_at_0 = [pos[0]; 4];
        let fl = [0x04u8, 0x20, 0x01, 0x00];
        assert_eq!(first_entity(&fl, &all_at_0, pos[0][0], pos[0][2]), Some(1));
        assert_eq!(
            first_entity(&[0x04u8, 0, 0, 0], &all_at_0, pos[0][0], pos[0][2]),
            None
        );
    }

    // ---- 0x00469050 -------------------------------------------------------

    #[test]
    fn r621gm_469050_type7_lookup_high_word() {
        let code = R621GM_CODE[7];
        assert_eq!(&code[0x26..0x2C], &[0x3B, 0x05, 0x44, 0x4A, 0x68, 0x00]); // cmp eax,[0x684A44]
        assert_eq!(
            &code[0x3F..0x47],
            &[0x83, 0x3C, 0xC5, 0x54, 0x4A, 0x68, 0x00, 0x07]
        ); // cmp dword [eax*8+0x684A54],7
        assert_eq!(&code[0x69..0x6C], &[0xC1, 0xF8, 0x10]); // sar eax,0x10
        assert_eq!(R621GM_SIZES[7], 119);

        assert_eq!(R621GM_469050_COUNT, [0u32; 7]);
        assert_eq!(R621GM_469050_FIRST_WORDS, [0u32; 7]);
        assert_eq!(R621GM_469050_VALUE_WORDS, [0u32; 7]);
        assert_eq!(70 * 4, R621GM_469050_STRIDE);
        assert_eq!(0x684A54 + R621GM_469050_STRIDE, 0x684B6C);
        assert_eq!(0x684A54 + R621GM_469050_VALUE_OFF, 0x684AAE);

        fn entry(kind: i32, value: u32) -> Vec<u8> {
            let mut e = vec![0u8; R621GM_469050_STRIDE];
            e[0..4].copy_from_slice(&kind.to_le_bytes());
            e[R621GM_469050_VALUE_OFF..R621GM_469050_VALUE_OFF + 4]
                .copy_from_slice(&value.to_le_bytes());
            e
        }
        fn lookup(entries: &[Vec<u8>], a1: i32) -> i32 {
            let mut seen = 0i32;
            for e in entries {
                let kind = i32::from_le_bytes(e[0..4].try_into().unwrap());
                if kind == R621GM_469050_TYPE {
                    if a1 == seen {
                        let raw = i32::from_le_bytes(
                            e[R621GM_469050_VALUE_OFF..R621GM_469050_VALUE_OFF + 4]
                                .try_into()
                                .unwrap(),
                        );
                        return raw >> R621GM_469050_SHIFT;
                    }
                    seen += 1;
                }
            }
            0
        }
        let table = vec![
            entry(1, 0x1111_1111),
            entry(7, 0x000A_0003),
            entry(7, 0x000B_0000),
            entry(7, 0xFFFF_8000),
        ];
        assert_eq!(lookup(&table, 0), 10);
        assert_eq!(lookup(&table, 1), 11);
        assert_eq!(lookup(&table, 2), -1); // arithmetic shift of 0xFFFF8000
        assert_eq!(lookup(&table, 3), 0);
        assert_eq!(lookup(&table, -1), 0);
        assert_eq!(lookup(&[], 0), 0);
    }

    // ---- 0x004753B0 -------------------------------------------------------

    #[test]
    fn r621gm_4753b0_drains_list_and_unlinks_flagged() {
        let code = R621GM_CODE[8];
        assert_eq!(
            &code[0x18..0x1F],
            &[0xF6, 0x80, 0x78, 0x03, 0x00, 0x00, 0x08]
        ); // test byte [eax+0x378],8
        assert_eq!(&code[0x24..0x29], &[0xE8, 0xE7, 0xCB, 0xFF, 0xFF]); // call 0x471FC0
        assert_eq!(&code[0x43..0x48], &[0xA3, 0x24, 0xA2, 0x68, 0x00]); // mov [0x68A224],eax
        assert_eq!(&code[0x53..0x58], &[0xE8, 0x28, 0x07, 0x0D, 0x00]); // call 0x545B30
        assert_eq!(&code[0x66..0x6B], &[0xE8, 0xF5, 0x07, 0x00, 0x00]); // call 0x475C10
        assert_eq!(&code[0x6B..0x70], &[0xE8, 0x00, 0xE9, 0xFF, 0xFF]); // call 0x473D20
        assert_eq!(R621GM_SIZES[8], 119);

        assert_eq!(R621GM_4753B0_NODE_COUNTS, [23u32; 7]);
        assert_eq!(R621GM_4753B0_FLAGGED, [0u32; 7]);
        assert!(R621GM_4753B0_HEADS.iter().all(|&h| h != 0));

        #[derive(Clone, Copy)]
        struct Node {
            next: Option<usize>,
            flag: u8,
            value: u32,
        }
        fn drain(
            nodes: &mut Vec<Option<Node>>,
            head: &mut Option<usize>,
            log: &mut Vec<&'static str>,
        ) {
            let mut cursor = *head;
            while let Some(cur) = cursor {
                let n = nodes[cur].unwrap();
                if n.flag & R621GM_4753B0_FLAG_BIT != 0 {
                    // sub_471FC0(v0) finds the node whose *node (next) == v0.
                    let mut prev = *head;
                    let mut found = None;
                    while let Some(p) = prev {
                        let pn = nodes[p].unwrap();
                        if pn.next == Some(cur) {
                            found = Some(p);
                            break;
                        }
                        prev = pn.next;
                    }
                    if let Some(p) = found {
                        nodes[p].as_mut().unwrap().next = n.next;
                        log.push("unlink");
                    } else {
                        *head = n.next;
                        log.push("head");
                    }
                    nodes[cur] = None;
                    log.push("free");
                    cursor = *head;
                } else {
                    log.push("next");
                    cursor = n.next;
                }
            }
            log.push("cleanup1");
            log.push("cleanup2");
        }

        // Dump state: 23 nodes, none flagged -> all 23 visited via sub_471F90.
        let mut dump_nodes: Vec<Option<Node>> = (0..23)
            .map(|i| {
                Some(Node {
                    next: if i + 1 < 23 { Some(i + 1) } else { None },
                    flag: 0,
                    value: i as u32,
                })
            })
            .collect();
        let mut head = Some(0usize);
        let mut log = Vec::new();
        drain(&mut dump_nodes, &mut head, &mut log);
        assert_eq!(log.iter().filter(|&&s| s == "next").count(), 23);
        assert_eq!(log[23], "cleanup1");
        assert_eq!(log[24], "cleanup2");
        assert_eq!(head, Some(0));
        assert!(dump_nodes.iter().all(|n| n.is_some()));

        // Middle node flagged -> predecessor's next is rewired (unlink).
        let mut nodes = vec![
            Some(Node {
                next: Some(1),
                flag: 0,
                value: 10,
            }),
            Some(Node {
                next: Some(2),
                flag: 8,
                value: 20,
            }),
            Some(Node {
                next: None,
                flag: 8,
                value: 30,
            }),
        ];
        let mut head = Some(0usize);
        let mut log = Vec::new();
        drain(&mut nodes, &mut head, &mut log);
        assert_eq!(head, Some(0));
        assert_eq!(nodes[0].unwrap().next, None);
        assert!(nodes[1].is_none());
        assert!(nodes[2].is_none());
        assert_eq!(
            log,
            vec![
                "next", "unlink", "free", "next", "unlink", "free", "next", "cleanup1", "cleanup2"
            ]
        );

        // Head flagged -> dword_68A224 = *v0 (global head advances).
        let mut nodes = vec![
            Some(Node {
                next: Some(1),
                flag: 8,
                value: 7,
            }),
            Some(Node {
                next: None,
                flag: 0,
                value: 9,
            }),
        ];
        let mut head = Some(0usize);
        let mut log = Vec::new();
        drain(&mut nodes, &mut head, &mut log);
        assert_eq!(head, Some(1));
        assert!(nodes[0].is_none());
        assert_eq!(log, vec!["head", "free", "next", "cleanup1", "cleanup2"]);
    }

    // ---- 0x004890B0 -------------------------------------------------------

    #[test]
    fn r621gm_4890b0_clear_then_set_flag_bit() {
        let code = R621GM_CODE[9];
        assert_eq!(&code[0x18..0x1D], &[0xE8, 0x83, 0xF3, 0xFF, 0xFF]); // call 0x488450
        assert_eq!(&code[0x26..0x2B], &[0xE8, 0xB5, 0xF3, 0xFF, 0xFF]); // call 0x488490
        assert_eq!(&code[0x40..0x45], &[0xE8, 0x9B, 0xF9, 0xFF, 0xFF]); // call 0x488A90
        assert_eq!(&code[0x60..0x63], &[0x80, 0xE3, 0xFD]); // and bl,0xFD
        assert_eq!(&code[0x63..0x65], &[0x01, 0xD2]); // add edx,edx
        assert_eq!(&code[0x6B..0x6E], &[0x09, 0x50, 0x08]); // or [eax+8],edx
        assert_eq!(R621GM_SIZES[9], 119);

        assert_eq!(R621GM_4890B0_CALLER_OBJ, [0x0069_F67C; 7]);
        assert_eq!(R621GM_4890B0_CALLER_INDEX, [0u32; 7]);

        // The byte store clears bit1, then the dword OR sets 2*(a3&1).
        fn apply(word: u32, a3: u32) -> u32 {
            let mut w = word;
            let mut low = (w & 0xFF) as u8;
            low &= 0xFD;
            w = (w & !0xFF) | low as u32;
            w |= 2 * (a3 & 1);
            w
        }
        for word in [0u32, 1, 2, 3, 0xFFFF_FFFE, 0xFFFF_FFFF, 0x1234_5678] {
            for a3 in [0u32, 1, 2, 3, 0xFFFF_FFFF] {
                let expect = (word & !2) | (2 * (a3 & 1));
                assert_eq!(apply(word, a3), expect);
            }
        }
        assert_eq!(apply(0xFFFF_FFFF, 0), 0xFFFF_FFFD);
        assert_eq!(apply(0xFFFF_FFFF, 1), 0xFFFF_FFFF);
        assert_eq!(apply(0, 1), 2);
        assert_eq!(apply(0, 0), 0);
        assert_eq!(apply(0x1234_5679, 0), 0x1234_5679 & !2);
        assert_eq!(apply(0x1234_5678, 1), 0x1234_567A);

        // Nested lookup model: index -> node (a1+212 list), then (node+4 list)[a4].
        fn first_index(values: &[i32], a2: i32) -> i32 {
            if a2 >= 0 && (values.len() as i32 - 1) >= a2 {
                values[a2 as usize]
            } else {
                -1
            }
        }
        fn walk_chain(chain: &[Option<usize>], head: Option<usize>, steps: i32) -> Option<usize> {
            let mut cur = head?;
            let mut i = 0;
            while i != steps {
                cur = chain.get(cur).copied().flatten()?;
                i += 1;
            }
            Some(cur)
        }
        fn walk_nonzero(chain: &[Option<usize>], head: Option<usize>, steps: i32) -> Option<usize> {
            let mut cur = head?;
            let mut i = 0;
            while i != steps {
                // loop condition tests *v3 != 0 (next pointer) before advancing
                cur = chain.get(cur).copied().flatten()?;
                i += 1;
            }
            Some(cur)
        }
        let values = [0i32, 5];
        let chain_a = [Some(1usize), Some(2), None];
        let chain_b = [Some(1usize), Some(2), None];
        assert_eq!(first_index(&values, 0), 0);
        assert_eq!(first_index(&values, 1), 5);
        assert_eq!(first_index(&values, 2), -1);
        assert_eq!(first_index(&values, -1), -1);
        assert_eq!(walk_chain(&chain_a, Some(0), 1), Some(1));
        assert_eq!(walk_chain(&chain_a, Some(0), 3), None);
        assert_eq!(walk_nonzero(&chain_b, Some(0), 2), Some(2));
        assert_eq!(walk_nonzero(&chain_b, Some(0), 3), None);
        assert_eq!(walk_chain(&chain_a, None, 0), None);

        let mut word = 0x0000_0001u32;
        let node = walk_chain(&chain_a, Some(0), 1).unwrap();
        let leaf = walk_nonzero(&chain_b, Some(0), 2).unwrap();
        assert_eq!((node, leaf), (1, 2));
        word = apply(word, 1);
        assert_eq!(word, 3);
        word = apply(word, 0);
        assert_eq!(word, 1);
    }

    // ---- 0x00579C5C -------------------------------------------------------

    #[test]
    fn r621gm_579c5c_event_stream_capture() {
        let code = R621GM_CODE[10];
        assert_eq!(&code[0x2A..0x30], &[0x81, 0xFA, 0x93, 0x00, 0x00, 0x00]); // cmp edx,147
        assert_eq!(&code[0x38..0x3E], &[0x81, 0xFA, 0x92, 0x00, 0x00, 0x00]); // cmp edx,146
        assert_eq!(&code[0x49..0x4F], &[0x81, 0xFA, 0xFE, 0x00, 0x00, 0x00]); // cmp edx,254
        assert_eq!(&code[0x51..0x54], &[0x83, 0xFF, 0x03]); // cmp edi,3
        assert_eq!(&code[0x61..0x65], &[0xC6, 0x45, 0x00, 0x02]); // mov byte [ebp],2
        assert_eq!(&code[0x68..0x6E], &[0xFF, 0x15, 0xA0, 0x6D, 0x9E, 0x00]); // call [0x9E6DA0]
        assert_eq!(R621GM_SIZES[10], 119);

        assert_eq!(R621GM_579C5C_IAT_SLOT, 0x009E_6DA0);
        assert!(R621GM_579C5C_IAT_VALUES.iter().all(|&p| p != 0));
        assert_eq!(R621GM_579C5C_TAG_147, 0x93);
        assert_eq!(R621GM_579C5C_TAG_146, 0x92);
        assert_eq!(R621GM_579C5C_TAG_254, 0xFE);

        #[derive(Clone, Copy)]
        enum Rec {
            Tag(u32, u32),
            End,
        }
        fn model(recs: &[Rec], mut call: impl FnMut(u32) -> i32) -> (i32, u8, u32) {
            let mut v2: Option<u32> = None;
            let mut v3 = 0i32;
            let mut out = 0u8;
            for r in recs {
                match *r {
                    Rec::Tag(147, val) => v2 = Some(val),
                    Rec::Tag(146, len) => v3 = len as i32,
                    Rec::Tag(254, _) => break,
                    _ => {}
                }
            }
            if v3 != 3 {
                return (0, out, 0);
            }
            out = 2;
            let payload = v2.unwrap();
            (call(payload), out, payload)
        }
        let mut seen = 0u32;
        let (ret, out, payload) = model(
            &[
                Rec::Tag(146, 3),
                Rec::Tag(147, 0x1234_5678),
                Rec::Tag(254, 0),
            ],
            |p| {
                seen = p;
                0x77
            },
        );
        assert_eq!(ret, 0x77);
        assert_eq!(out, 2);
        assert_eq!(payload, 0x1234_5678);
        assert_eq!(seen, 0x1234_5678);

        // Last 147 wins; 146 length != 3 -> return 0, no write.
        let (ret, out, _) = model(
            &[
                Rec::Tag(147, 1),
                Rec::Tag(147, 2),
                Rec::Tag(146, 3),
                Rec::End,
            ],
            |p| p as i32,
        );
        assert_eq!((ret, out), (2, 2));
        let (ret, out, _) = model(&[Rec::Tag(146, 2), Rec::Tag(147, 9), Rec::End], |p| {
            p as i32
        });
        assert_eq!((ret, out), (0, 0));
        let (ret, out, _) = model(&[Rec::Tag(147, 9)], |p| p as i32);
        assert_eq!((ret, out), (0, 0));
    }

    // ---- 0x00460F40 -------------------------------------------------------

    #[test]
    fn r621gm_460f40_loads_car_fce_and_copies_slot() {
        let code = R621GM_CODE[11];
        assert_eq!(&code[0x18..0x1D], &[0xBA, 0x03, 0x3B, 0x59, 0x00]); // edx = 0x593B03
        assert_eq!(&code[0x1F..0x24], &[0xE8, 0x4C, 0xB1, 0x0E, 0x00]); // call 0x54C0B0
        assert_eq!(&code[0x32..0x37], &[0xB8, 0x0B, 0x3B, 0x59, 0x00]); // eax = 0x593B0B
        assert_eq!(&code[0x39..0x3E], &[0xE8, 0x12, 0x4A, 0x0E, 0x00]); // call 0x545990
        assert_eq!(&code[0x4A..0x4F], &[0xE8, 0xD1, 0x76, 0x0E, 0x00]); // call 0x548660
        assert_eq!(&code[0x52..0x57], &[0xE8, 0xE9, 0xE2, 0x08, 0x00]); // call 0x4EF280
        assert_eq!(&code[0x5A..0x60], &[0x8B, 0x80, 0x4C, 0x04, 0x00, 0x00]); // [eax+0x44C]
        assert_eq!(&code[0x60..0x66], &[0x8B, 0x90, 0x38, 0x1F, 0x00, 0x00]); // [eax+0x1F38]
        assert_eq!(&code[0x69..0x6F], &[0x89, 0x90, 0x38, 0x1F, 0x00, 0x00]); // store 0x1F38
        assert_eq!(R621GM_SIZES[11], 120);

        assert_eq!(R621GM_460F40_DUMP_BYTES, b"car.fce\0\0hel.fce\0");
        assert_eq!(&R621GM_460F40_DUMP_BYTES[..8], b"car.fce\0");
        assert_eq!(R621GM_460F40_CAR_FCE_VA + 8, R621GM_460F40_EMPTY_STR_VA);
        assert_eq!(R621GM_460F40_DUMP_BYTES[8], 0); // empty string at 0x593B0B
        assert_eq!(R621GM_460F40_SRC_SLOT_OFF, 0x44C);
        assert_eq!(R621GM_460F40_DST_SLOT_OFF, 0x1F38);

        // Model: path = a2 + v4; alloc(v6); init; copy slot from old+0x44C.
        fn model(a2: u32, v4: u32, v6: u32, old_slot: u32, new_slot: &mut u32) -> (u32, u32) {
            let path = a2 + v4;
            *new_slot = old_slot;
            (path, v6)
        }
        let mut new_slot = 0xAAAA_AAAAu32;
        let (path, size) = model(0x100, 0x28, 0x1F40, 0xDEAD_BEEF, &mut new_slot);
        assert_eq!(path, 0x128);
        assert_eq!(size, 0x1F40);
        assert_eq!(new_slot, 0xDEAD_BEEF);
        assert_eq!(
            R621GM_460F40_SRC_SLOT_OFF + 0x44,
            R621GM_460F40_SRC_SLOT_OFF + 68
        );
    }

    // ---- 0x0049E980 -------------------------------------------------------

    fn r621gm_49e980_map(a1: u32) -> u32 {
        if a1 < 0x48 {
            if a1 != 0 {
                if a1 <= 1 {
                    return 27;
                } else if a1 == 28 {
                    return 13;
                }
            }
        } else if a1 <= 0x48 {
            return 0x4800;
        } else if a1 < 0x4D {
            if a1 == 75 {
                return 0x4B00;
            }
        } else if a1 <= 0x4D {
            return 0x4D00;
        } else if a1 == 80 {
            return 0x5000;
        }
        0
    }

    #[test]
    fn r621gm_49e980_extended_scancode_to_ascii_mapping() {
        let code = R621GM_CODE[12];
        assert_eq!(&code[0x12..0x15], &[0x83, 0xF8, 0x48]); // cmp eax,0x48
        assert_eq!(&code[0x19..0x1C], &[0x83, 0xF8, 0x4D]); // cmp eax,0x4D
        assert_eq!(&code[0x20..0x23], &[0x83, 0xF8, 0x50]); // cmp eax,0x50
        assert_eq!(
            &code[0x27..0x2E],
            &[0xC7, 0x45, 0xFC, 0x0D, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &code[0x30..0x37],
            &[0xC7, 0x45, 0xFC, 0x1B, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &code[0x39..0x40],
            &[0xC7, 0x45, 0xFC, 0x00, 0x48, 0x00, 0x00]
        );
        assert_eq!(
            &code[0x42..0x49],
            &[0xC7, 0x45, 0xFC, 0x00, 0x50, 0x00, 0x00]
        );
        assert_eq!(
            &code[0x4B..0x52],
            &[0xC7, 0x45, 0xFC, 0x00, 0x4B, 0x00, 0x00]
        );
        assert_eq!(
            &code[0x54..0x5B],
            &[0xC7, 0x45, 0xFC, 0x00, 0x4D, 0x00, 0x00]
        );
        assert_eq!(&code[0x64..0x67], &[0x83, 0xF8, 0x01]);
        assert_eq!(&code[0x6B..0x6E], &[0x83, 0xF8, 0x1C]);
        assert_eq!(R621GM_SIZES[12], 120);

        let mut nonzero = 0;
        for a1 in 0..=0x100u32 {
            let expect = match a1 {
                1 => 27,
                28 => 13,
                0x48 => 0x4800,
                0x4B => 0x4B00,
                0x4D => 0x4D00,
                0x50 => 0x5000,
                _ => 0,
            };
            assert_eq!(r621gm_49e980_map(a1), expect, "a1={a1:#x}");
            if expect != 0 {
                nonzero += 1;
            }
        }
        assert_eq!(nonzero, 6);
        for &(a, b) in R621GM_49E980_MAP.iter() {
            assert_eq!(r621gm_49e980_map(a), b);
        }
        assert_eq!(r621gm_49e980_map(0), 0);
        assert_eq!(r621gm_49e980_map(0x49), 0);
        assert_eq!(r621gm_49e980_map(0x4A), 0);
        assert_eq!(r621gm_49e980_map(0x4C), 0);
        assert_eq!(r621gm_49e980_map(0x4E), 0);
        assert_eq!(r621gm_49e980_map(0x4F), 0);
        assert_eq!(r621gm_49e980_map(0x51), 0);
    }

    // ---- 0x00517FE0 -------------------------------------------------------

    #[test]
    fn r621gm_517fe0_callbacks_and_zero_status() {
        let code = R621GM_CODE[13];
        assert_eq!(&code[0x1D..0x23], &[0xFF, 0x15, 0x90, 0x5F, 0x82, 0x00]); // call [0x825F90]
        assert_eq!(&code[0x29..0x2D], &[0x83, 0x7D, 0xFC, 0xFB]); // cmp v3,-5
        assert_eq!(&code[0x3A..0x40], &[0xFF, 0x15, 0xAC, 0x5F, 0x82, 0x00]); // call [0x825FAC]
        assert_eq!(&code[0x46..0x4A], &[0x83, 0x78, 0x54, 0x00]); // cmp [eax+0x54],0
        assert_eq!(&code[0x54..0x57], &[0xFF, 0x51, 0x54]); // call [ecx+0x54]
        assert_eq!(
            &code[0x5D..0x67],
            &[0xC7, 0x05, 0x8C, 0x36, 0x85, 0x00, 0x01, 0x00, 0x00, 0x00]
        ); // dword_85368C = 1
        assert_eq!(&code[0x6B..0x71], &[0x89, 0x0D, 0x8C, 0x36, 0x85, 0x00]); // dword_85368C = 0
        assert_eq!(R621GM_SIZES[13], 120);

        assert_eq!(R621GM_517FE0_IAT_A_VALUES, [0u32; 7]);
        assert_eq!(R621GM_517FE0_IAT_B_VALUES, [0u32; 7]);
        assert_eq!(R621GM_517FE0_STATUS_VALUES, [0u32; 7]);
        assert_eq!(R621GM_517FE0_SENTINEL, -5);
        assert_eq!(R621GM_517FE0_CALLBACK_OFF, 0x54);

        fn cb(a1: i32, arg: i32) -> i32 {
            assert_eq!(arg, 0);
            a1 + 100
        }
        fn model(
            a1: i32,
            first: i32,
            second: i32,
            cb: Option<fn(i32, i32) -> i32>,
            called_second: &mut bool,
            called_cb: &mut bool,
        ) -> (i32, u32) {
            let mut v3 = first;
            if v3 == R621GM_517FE0_SENTINEL {
                v3 = 0;
            }
            if v3 == 0 {
                *called_second = true;
                v3 = second;
            }
            let mut result = a1;
            if let Some(f) = cb {
                *called_cb = true;
                result = f(a1, 0);
            }
            (result, if v3 == 0 { 1 } else { 0 })
        }

        let mut s = false;
        let mut c = false;
        let (ret, st) = model(0x55, -5, 0, None, &mut s, &mut c);
        assert_eq!((ret, st, s, c), (0x55, 1, true, false));

        let mut s = false;
        let mut c = false;
        let (ret, st) = model(0x55, 7, 0, Some(cb), &mut s, &mut c);
        assert_eq!((ret, st, s, c), (0xB9, 0, false, true));

        let mut s = false;
        let mut c = false;
        let (ret, st) = model(0x10, -5, -5, None, &mut s, &mut c);
        assert_eq!((ret, st, s, c), (0x10, 0, true, false));

        let mut s = false;
        let mut c = false;
        let (ret, st) = model(0x10, 0, 0, Some(cb), &mut s, &mut c);
        assert_eq!((ret, st, s, c), (0x74, 1, true, true));

        let mut s = false;
        let mut c = false;
        let (ret, st) = model(0x10, 3, 0, None, &mut s, &mut c);
        assert_eq!((ret, st, s, c), (0x10, 0, false, false));
    }
}
