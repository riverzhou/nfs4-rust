//! Round 624 Batch HL -- dump-numeric alignment of 14 functions (202-205 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! The dump globals/tables quoted in the tests were read through the same kit;
//! entries that vary per dump are stored as `[_; 7]` arrays in R624HL_DUMPS order.

#![allow(dead_code)]

pub const R624HL_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R624HL_NAMES: [&str; 14] = [
    "sub_55EB10",
    "sub_41F010",
    "sub_464480",
    "sub_512D70",
    "sub_439520",
    "sub_510400",
    "sub_529FD0",
    "sub_53B540",
    "sub_542520",
    "sub_440770",
    "sub_487D70",
    "sub_4E8D30",
    "sub_4EE550",
    "sub_509220",
];

pub const R624HL_EAS: [u32; 14] = [
    0x0055EB10, 0x0041F010, 0x00464480, 0x00512D70, 0x00439520, 0x00510400, 0x00529FD0, 0x0053B540,
    0x00542520, 0x00440770, 0x00487D70, 0x004E8D30, 0x004EE550, 0x00509220,
];

pub const R624HL_SIZES: [u16; 14] = [
    202, 203, 203, 203, 204, 204, 204, 204, 204, 205, 205, 205, 205, 205,
];

pub const R624HL_CODE_SHA256: [&str; 14] = [
    "5a889e7ffa1908fec4a0b1f52204d5b9abaf72437778eabee9ae04427db6e00d",
    "fba728c94c1bf8fab626298dfc2d5c2aa0541a6c8de9a33855010255cb2f2223",
    "bde8f6b4f5db52940ac42dccb2a52390bd2f80ffc95d889c4fbde0e7efab4aba",
    "1043a6f2de850ba87724bafe50774bc652ae8771509e1ed2ca6fb06639f49573",
    "dc703b4955d756f68d1f9a08d4f5d48b8f6c2661162530fbd2e868e933d3b429",
    "59b41e90abaf4b9041721c11087c85f44e7d63b1cfc112d7358f17560337d54b",
    "3236cc746c837f12d78d12bad9641ee37f9c134eb7bbfcb6c785ab19d6bc5b38",
    "f458fb68d844b02e1af38e937b752c092972a929f3c0a457f7ce1f9c93f5bb84",
    "05bea74b54728a2a0a07896ae46405c2de24b4184e065af049650b7e1b3a5b12",
    "d5dd9812d28dbede830cdc1786b947ac9c16f611cf2cd29979b1e1bee8bb88a0",
    "967c3ebf1be79de9249ad5cce75434c3fa5d8358097ce6da38f71608512b166b",
    "b487ab879353ec18254644e5d86c97ae629afe3efb471028ae16cc85dc5ce1e5",
    "2ff9a804d45178eb0efacd2ed2a7427783a72f5c312cc0a520b71de0a89ccd84",
    "ea6c43f058759873eda8981b1d4c7847e88f9a9fcfbd27d2c4f94832c2ca1654",
];

pub const R624HL_CODE_FNV64: [u64; 14] = [
    0x2BA5CA0703288A48,
    0xA77A0E347AEBB8A1,
    0x409A6807419873BF,
    0x22E62DCD706172B2,
    0xD70D43E3BBF1E6D0,
    0x5A398BF527492261,
    0x56EBECD6FBC19E0F,
    0x62841758C0555BE0,
    0x46E88E70F5585BCA,
    0x20A74A1C49FEF02B,
    0x6CA05FD1BD24D35A,
    0x3C48DA319F4B24AC,
    0xAAB7C403D6A869D1,
    0x9F734C6081CD873D,
];

pub const R624HL_CODE: [&[u8]; 14] = [
    &[
        0x53, 0x51, 0x52, 0x57, 0x55, 0x83, 0xEC, 0x10, 0x8B, 0x15, 0xCC, 0x5E, 0x5C, 0x00, 0x83,
        0xFA, 0xFF, 0x75, 0x0B, 0x31, 0xC0, 0x83, 0xC4, 0x10, 0x5D, 0x5F, 0x5A, 0x59, 0x5B, 0xC3,
        0x89, 0xE0, 0x50, 0x68, 0x70, 0xEB, 0x9E, 0x00, 0x68, 0x04, 0x00, 0x01, 0x00, 0x68, 0x04,
        0x00, 0x01, 0x00, 0x52, 0x8B, 0x1D, 0x54, 0xEB, 0x9E, 0x00, 0x53, 0xE8, 0x22, 0xD2, 0x02,
        0x00, 0x85, 0xC0, 0x75, 0xD2, 0xA1, 0xCC, 0x5E, 0x5C, 0x00, 0xE8, 0xC5, 0x01, 0x00, 0x00,
        0x85, 0xC0, 0x75, 0xC4, 0x83, 0x3D, 0x5C, 0xEB, 0x9E, 0x00, 0x00, 0x74, 0x6B, 0xB8, 0x04,
        0x00, 0x00, 0x00, 0x6A, 0x00, 0x6A, 0x10, 0x50, 0x6A, 0x00, 0x6A, 0x00, 0x8B, 0x3D, 0x70,
        0xEB, 0x9E, 0x00, 0x57, 0x68, 0x60, 0xEB, 0x9E, 0x00, 0x8B, 0x2D, 0xCC, 0x5E, 0x5C, 0x00,
        0x55, 0xA1, 0x54, 0xEB, 0x9E, 0x00, 0x50, 0xE8, 0x85, 0xD2, 0x02, 0x00, 0x85, 0xC0, 0x75,
        0x8B, 0x83, 0x3D, 0x58, 0xEB, 0x9E, 0x00, 0x00, 0x74, 0x24, 0xA1, 0x60, 0xEB, 0x9E, 0x00,
        0xE8, 0xE5, 0x00, 0x00, 0x00, 0xA1, 0x6C, 0xEB, 0x9E, 0x00, 0x6A, 0x00, 0x8B, 0x88, 0x80,
        0x00, 0x00, 0x00, 0x51, 0x8B, 0x1D, 0x60, 0xEB, 0x9E, 0x00, 0x53, 0xE8, 0x7D, 0xDF, 0x02,
        0x00, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x83, 0xC4, 0x10, 0x5D, 0x5F, 0x5A, 0x59, 0x5B, 0xC3,
        0xB8, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x93,
    ],
    &[
        0x51, 0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x20, 0x89, 0x45, 0xE0, 0x89, 0x55, 0xE4, 0x89,
        0x5D, 0xE8, 0x8B, 0x55, 0xE0, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0x8D,
        0x14, 0xC5, 0x00, 0x00, 0x00, 0x00, 0xA1, 0x5C, 0x3B, 0x85, 0x00, 0x8B, 0x8A, 0xC0, 0xD0,
        0x5C, 0x00, 0x29, 0xC8, 0x89, 0x45, 0xFC, 0x8B, 0x55, 0xE0, 0x8D, 0x04, 0x95, 0x00, 0x00,
        0x00, 0x00, 0x29, 0xD0, 0x8B, 0x04, 0xC5, 0xBC, 0xD0, 0x5C, 0x00, 0x89, 0x45, 0xF0, 0x8B,
        0x45, 0xF0, 0x83, 0xC0, 0x08, 0x89, 0x45, 0xEC, 0x8B, 0x45, 0xF0, 0x66, 0x8B, 0x40, 0x06,
        0x25, 0xFF, 0xFF, 0x00, 0x00, 0x83, 0xF8, 0x01, 0x7C, 0x15, 0x3D, 0x90, 0x01, 0x00, 0x00,
        0x7F, 0x0E, 0x31, 0xC0, 0x8B, 0x55, 0xF0, 0x66, 0x8B, 0x42, 0x06, 0x89, 0x45, 0xF8, 0xEB,
        0x07, 0xC7, 0x45, 0xF8, 0x06, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0x8B, 0x55, 0xFC, 0xC1,
        0xFA, 0x1F, 0x8B, 0x75, 0xF8, 0xF7, 0xFE, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF0, 0x66, 0x8B,
        0x40, 0x04, 0x25, 0xFF, 0xFF, 0x00, 0x00, 0x8D, 0x58, 0xFF, 0x8B, 0x45, 0xF4, 0x8B, 0x55,
        0xF4, 0xC1, 0xFA, 0x1F, 0xF7, 0xFB, 0x89, 0x55, 0xF4, 0x8B, 0x45, 0xF4, 0x8B, 0x55, 0xE4,
        0x89, 0x02, 0x8B, 0x45, 0xF0, 0x31, 0xD2, 0x66, 0x8B, 0x50, 0x04, 0x8B, 0x45, 0xE8, 0x4A,
        0x89, 0x10, 0x89, 0xEC, 0x5D, 0x5E, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0xEC, 0x00, 0x00, 0x00, 0x81, 0xED, 0x82, 0x00,
        0x00, 0x00, 0x89, 0x45, 0x6E, 0x89, 0x55, 0x66, 0x8B, 0x45, 0x66, 0xE8, 0x51, 0xF0, 0x00,
        0x00, 0x89, 0x45, 0x7A, 0x8B, 0x45, 0x66, 0xE8, 0xA6, 0x19, 0x01, 0x00, 0x89, 0x45, 0x7E,
        0x83, 0xEC, 0x04, 0xDB, 0x45, 0x7E, 0xD9, 0xE0, 0xD9, 0x1C, 0x24, 0x8B, 0x45, 0x6E, 0xE8,
        0xC0, 0x26, 0x01, 0x00, 0x89, 0x45, 0x6A, 0x83, 0x7D, 0x6A, 0xFF, 0x75, 0x04, 0x31, 0xC0,
        0xEB, 0x74, 0x8B, 0x45, 0x6E, 0x8D, 0x55, 0x3E, 0xE8, 0xB8, 0xD3, 0xFE, 0xFF, 0x89, 0x45,
        0x6A, 0x8B, 0x45, 0x66, 0xE8, 0x3D, 0xE4, 0x00, 0x00, 0x8B, 0x00, 0x89, 0x45, 0x72, 0x8B,
        0x55, 0x72, 0x8D, 0x5D, 0x96, 0x8D, 0x45, 0x3E, 0xE8, 0x7A, 0xDC, 0xFE, 0xFF, 0x89, 0x45,
        0x6A, 0x8B, 0x45, 0x66, 0x31, 0xD2, 0xE8, 0x7D, 0xEC, 0x00, 0x00, 0x89, 0x45, 0x76, 0x8D,
        0x45, 0x29, 0x50, 0x8D, 0x45, 0x28, 0x50, 0x8D, 0x45, 0x27, 0x8B, 0x55, 0x76, 0x50, 0x8B,
        0x45, 0x66, 0x8D, 0x4D, 0x26, 0x31, 0xDB, 0xE8, 0x2E, 0xED, 0x00, 0x00, 0x8D, 0x45, 0x96,
        0xE8, 0xF6, 0xCD, 0xFE, 0xFF, 0xE8, 0xA1, 0xC4, 0xFE, 0xFF, 0x8B, 0x45, 0x9A, 0xE8, 0xE9,
        0x2C, 0x01, 0x00, 0xE8, 0x64, 0x12, 0x0A, 0x00, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x8D, 0xA5,
        0x82, 0x00, 0x00, 0x00, 0x5D, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45,
        0xFC, 0xE8, 0x7B, 0xC6, 0xFC, 0xFF, 0x8B, 0x45, 0xFC, 0x8B, 0x7D, 0xFC, 0xC1, 0xE7, 0x07,
        0x03, 0x3C, 0x85, 0x7C, 0x90, 0x82, 0x00, 0xA0, 0x94, 0xA8, 0x81, 0x00, 0x88, 0x87, 0xCC,
        0x90, 0x82, 0x00, 0x8B, 0x7D, 0xFC, 0xC1, 0xE7, 0x07, 0x8B, 0x45, 0xFC, 0x03, 0x3C, 0x85,
        0x7C, 0x90, 0x82, 0x00, 0xA0, 0x95, 0xA8, 0x81, 0x00, 0x88, 0x87, 0xEC, 0x90, 0x82, 0x00,
        0x8B, 0x7D, 0xFC, 0xC1, 0xE7, 0x07, 0x8B, 0x45, 0xFC, 0x03, 0x3C, 0x85, 0x7C, 0x90, 0x82,
        0x00, 0xA0, 0x96, 0xA8, 0x81, 0x00, 0x88, 0x87, 0x0C, 0x91, 0x82, 0x00, 0x8B, 0x7D, 0xFC,
        0xC1, 0xE7, 0x07, 0x8B, 0x45, 0xFC, 0x03, 0x3C, 0x85, 0x7C, 0x90, 0x82, 0x00, 0xA0, 0x97,
        0xA8, 0x81, 0x00, 0x88, 0x87, 0x2C, 0x91, 0x82, 0x00, 0x8B, 0x45, 0xFC, 0xFF, 0x04, 0x85,
        0x7C, 0x90, 0x82, 0x00, 0x8B, 0x45, 0xFC, 0x8B, 0x14, 0x85, 0x7C, 0x90, 0x82, 0x00, 0x83,
        0xFA, 0x20, 0x75, 0x29, 0x8B, 0x45, 0xFC, 0x31, 0xC9, 0x89, 0x0C, 0x85, 0x7C, 0x90, 0x82,
        0x00, 0x8B, 0x45, 0xFC, 0xC1, 0xE0, 0x07, 0x81, 0xEC, 0x80, 0x00, 0x00, 0x00, 0x89, 0xD1,
        0x89, 0xE7, 0x8D, 0xB0, 0xCC, 0x90, 0x82, 0x00, 0xF3, 0xA5, 0xE8, 0x2D, 0x04, 0x00, 0x00,
        0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x18, 0x89, 0x45, 0xE8, 0x89, 0x55, 0xEC, 0x89,
        0x5D, 0xF0, 0x89, 0x4D, 0xF4, 0x8B, 0x55, 0xE8, 0x8B, 0x52, 0x3C, 0x8B, 0x45, 0xEC, 0x3B,
        0x82, 0xA8, 0x05, 0x00, 0x00, 0x7C, 0x0A, 0xB8, 0xFF, 0xFF, 0xFF, 0xFF, 0xE9, 0x97, 0x00,
        0x00, 0x00, 0x8B, 0x82, 0xAC, 0x05, 0x00, 0x00, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xE8, 0x8B,
        0x40, 0x3C, 0x8B, 0x80, 0xB4, 0x05, 0x00, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x55, 0xEC, 0x8D,
        0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1, 0xE0, 0x02, 0x8B, 0x75, 0xF8, 0x01,
        0xC6, 0x8B, 0x7D, 0xF0, 0xA5, 0xA5, 0xA5, 0x8B, 0x55, 0xEC, 0x8D, 0x04, 0x95, 0x00, 0x00,
        0x00, 0x00, 0x01, 0xD0, 0xC1, 0xE0, 0x02, 0x03, 0x45, 0xF8, 0x66, 0x8B, 0x50, 0x0C, 0x8B,
        0x45, 0xF4, 0x66, 0x89, 0x10, 0x8B, 0x55, 0xEC, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00,
        0x01, 0xD0, 0xC1, 0xE0, 0x02, 0x03, 0x45, 0xF8, 0x8A, 0x40, 0x13, 0x24, 0x03, 0x3C, 0x01,
        0x75, 0x06, 0x8B, 0x45, 0xF4, 0x66, 0xD1, 0x38, 0x8B, 0x55, 0xEC, 0x8D, 0x04, 0x95, 0x00,
        0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1, 0xE0, 0x02, 0x03, 0x45, 0xF8, 0x8A, 0x40, 0x13, 0x24,
        0x03, 0x3C, 0x02, 0x75, 0x0B, 0x8B, 0x45, 0xF4, 0x66, 0x8B, 0x18, 0x01, 0xDB, 0x66, 0x89,
        0x18, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x00, 0x09, 0x00, 0x00, 0x89,
        0x45, 0xF0, 0xBB, 0xF0, 0x08, 0x00, 0x00, 0x8D, 0x85, 0x00, 0xF7, 0xFF, 0xFF, 0xBE, 0x0B,
        0xE5, 0x59, 0x00, 0x31, 0xD2, 0x8D, 0xBD, 0x00, 0xF7, 0xFF, 0xFF, 0xE8, 0xE2, 0x67, 0x03,
        0x00, 0xBA, 0x01, 0x00, 0x00, 0x00, 0x57, 0x8A, 0x06, 0x88, 0x07, 0x3C, 0x00, 0x74, 0x10,
        0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02, 0x88, 0x47, 0x01, 0x83, 0xC7, 0x02, 0x3C, 0x00, 0x75,
        0xE8, 0x5F, 0x66, 0x89, 0x95, 0x40, 0xF7, 0xFF, 0xFF, 0x8B, 0x45, 0xF0, 0x89, 0x85, 0x44,
        0xF7, 0xFF, 0xFF, 0x66, 0xC7, 0x85, 0x48, 0xF7, 0xFF, 0xFF, 0x0D, 0x00, 0x31, 0xC9, 0x89,
        0x4D, 0xF8, 0x89, 0x55, 0xFC, 0xEB, 0x0C, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x8B, 0x45,
        0xFC, 0xFF, 0x45, 0xFC, 0x8B, 0x45, 0xF8, 0x66, 0x3B, 0x85, 0x48, 0xF7, 0xFF, 0xFF, 0x7D,
        0x21, 0x0F, 0xBF, 0x45, 0xF8, 0x8D, 0x3C, 0x00, 0x8B, 0x45, 0xFC, 0x66, 0x89, 0x84, 0x2F,
        0x4E, 0xF7, 0xFF, 0xFF, 0x0F, 0xBF, 0x45, 0xF8, 0x31, 0xD2, 0x89, 0x94, 0x85, 0x90, 0xF7,
        0xFF, 0xFF, 0xEB, 0xC7, 0x6A, 0x00, 0x68, 0x60, 0x05, 0x51, 0x00, 0x8D, 0x85, 0x00, 0xF7,
        0xFF, 0xFF, 0x50, 0xFF, 0x15, 0xF8, 0x5E, 0x82, 0x00, 0x83, 0xC4, 0x0C, 0x89, 0x45, 0xF4,
        0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x18, 0x89, 0x45, 0xE8, 0x89, 0x55, 0xEC, 0x89, 0x5D, 0xF0,
        0x89, 0x4D, 0xF4, 0x83, 0x7D, 0x0C, 0x10, 0x7E, 0x0D, 0x68, 0xF5, 0xEF, 0x59, 0x00, 0xE8,
        0xEE, 0x70, 0xED, 0xFF, 0x83, 0xC4, 0x04, 0x8B, 0x45, 0xF4, 0x8B, 0x55, 0xE8, 0x89, 0x82,
        0xD8, 0x00, 0x00, 0x00, 0x8B, 0x45, 0x08, 0x8B, 0x55, 0xE8, 0x89, 0x82, 0xDC, 0x00, 0x00,
        0x00, 0x8B, 0x45, 0x0C, 0x8B, 0x55, 0xE8, 0x89, 0x82, 0xE0, 0x00, 0x00, 0x00, 0x8B, 0x45,
        0xE8, 0xC7, 0x80, 0xE4, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x31, 0xC9, 0x89, 0x4D,
        0xF8, 0xEB, 0x03, 0xFF, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x8B, 0x55, 0xE8, 0x3B, 0x82, 0xE0,
        0x00, 0x00, 0x00, 0x7D, 0x27, 0x8B, 0x1D, 0x98, 0x39, 0x5C, 0x00, 0x8B, 0x55, 0xF4, 0x01,
        0xD2, 0x0F, 0xAF, 0x55, 0x08, 0xB8, 0x24, 0xF0, 0x59, 0x00, 0xE8, 0x39, 0xB9, 0x01, 0x00,
        0x8B, 0x55, 0xF8, 0xC1, 0xE2, 0x03, 0x03, 0x55, 0xE8, 0x89, 0x42, 0x48, 0xEB, 0xC8, 0x8B,
        0x45, 0x18, 0x50, 0x8B, 0x45, 0x14, 0x8B, 0x4D, 0xE8, 0x8B, 0x89, 0xDC, 0x00, 0x00, 0x00,
        0x8B, 0x5D, 0xE8, 0x8B, 0x9B, 0xD8, 0x00, 0x00, 0x00, 0x8B, 0x55, 0xF0, 0x50, 0x8B, 0x45,
        0xEC, 0xE8, 0x46, 0xAE, 0x01, 0x00, 0x8B, 0x45, 0x10, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC,
        0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC2, 0x14, 0x00,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x31, 0xD2, 0x89,
        0x55, 0xF8, 0xA1, 0x8C, 0xF0, 0x8A, 0x00, 0x8B, 0x10, 0x8D, 0x04, 0xD5, 0x00, 0x00, 0x00,
        0x00, 0x01, 0xC2, 0xC1, 0xE2, 0x05, 0x8B, 0x45, 0xF4, 0x8B, 0x84, 0x82, 0x80, 0xF1, 0x8A,
        0x00, 0x89, 0x45, 0xFC, 0x83, 0x3D, 0x1C, 0x65, 0x82, 0x00, 0x02, 0x74, 0x18, 0xA1, 0x68,
        0x65, 0x82, 0x00, 0xC1, 0xF8, 0x10, 0xE8, 0x19, 0x06, 0xFC, 0xFF, 0x98, 0x3B, 0x45, 0xFC,
        0x75, 0x10, 0xE9, 0x73, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0x3B, 0x05, 0x60, 0x29, 0x85,
        0x00, 0x74, 0x68, 0x83, 0x3D, 0x1C, 0x65, 0x82, 0x00, 0x02, 0x75, 0x43, 0xB9, 0x50, 0xBE,
        0x53, 0x00, 0x8D, 0x55, 0xFC, 0xB8, 0x90, 0xF0, 0x8A, 0x00, 0x31, 0xDB, 0xE8, 0x56, 0x9B,
        0xFA, 0xFF, 0xB9, 0x50, 0xBE, 0x53, 0x00, 0x8D, 0x55, 0xFC, 0xB8, 0xB0, 0xF1, 0x8A, 0x00,
        0x31, 0xDB, 0xE8, 0x42, 0x9B, 0xFA, 0xFF, 0xB9, 0x50, 0xBE, 0x53, 0x00, 0x8D, 0x55, 0xFC,
        0xB8, 0xD0, 0xF2, 0x8A, 0x00, 0x31, 0xDB, 0xE8, 0x2E, 0x9B, 0xFA, 0xFF, 0x89, 0xEC, 0x5D,
        0x5A, 0x59, 0x5B, 0xC3, 0xB9, 0x50, 0xBE, 0x53, 0x00, 0x8D, 0x55, 0xFC, 0xB8, 0x90, 0xF0,
        0x8A, 0x00, 0x31, 0xDB, 0xE8, 0x13, 0x9B, 0xFA, 0xFF, 0x8B, 0x45, 0xFC, 0xE8, 0xAB, 0xEF,
        0xFA, 0xFF, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x4C, 0x01, 0x00, 0x00, 0x31, 0xD2, 0x89,
        0x55, 0xF4, 0xB8, 0x03, 0x00, 0x00, 0x00, 0xE8, 0x95, 0xA4, 0xFB, 0xFF, 0x50, 0x68, 0x6B,
        0x9D, 0x5A, 0x00, 0x8D, 0x85, 0xB4, 0xFE, 0xFF, 0xFF, 0x50, 0xE8, 0x33, 0x39, 0x00, 0x00,
        0x83, 0xC4, 0x0C, 0x8D, 0x85, 0xB4, 0xFE, 0xFF, 0xFF, 0xE8, 0xE5, 0x5F, 0x00, 0x00, 0x89,
        0x45, 0xF4, 0xA1, 0xA8, 0x1B, 0x8B, 0x00, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x74,
        0x66, 0x8B, 0x45, 0xF8, 0x50, 0x68, 0x79, 0x9D, 0x5A, 0x00, 0x8D, 0x45, 0xB4, 0x50, 0xE8,
        0x02, 0x39, 0x00, 0x00, 0x83, 0xC4, 0x0C, 0x6A, 0x00, 0x8B, 0x45, 0xF4, 0xB9, 0x3C, 0x1C,
        0x8B, 0x00, 0xBB, 0x20, 0x00, 0x00, 0x00, 0x8D, 0x55, 0xB4, 0xE8, 0x58, 0x0F, 0xFF, 0xFF,
        0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x8B, 0x45, 0xF8, 0x50, 0x68, 0x7F, 0x9D, 0x5A,
        0x00, 0x8D, 0x45, 0xB4, 0x50, 0xE8, 0xCF, 0x38, 0x00, 0x00, 0x83, 0xC4, 0x0C, 0x6A, 0x00,
        0x8B, 0x45, 0xF4, 0xB9, 0x30, 0x1C, 0x8B, 0x00, 0xBB, 0x20, 0x00, 0x00, 0x00, 0x8D, 0x55,
        0xB4, 0xE8, 0x25, 0x0F, 0xFF, 0xFF, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x83, 0x7D,
        0xF4, 0x00, 0x74, 0x0D, 0x8B, 0x45, 0xF4, 0xE8, 0x50, 0x35, 0x00, 0x00, 0x31, 0xC0, 0x89,
        0x45, 0xF4, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xC7, 0x80, 0xEC,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x20, 0xC0, 0x8B, 0x45, 0xFC, 0xC7, 0x80, 0xF0, 0x00, 0x00,
        0x00, 0xD5, 0x78, 0xA9, 0x3F, 0x8B, 0x45, 0xFC, 0xC7, 0x80, 0xF4, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x20, 0xC0, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x04, 0xD9, 0x80, 0x90, 0x00, 0x00, 0x00,
        0xD9, 0xE0, 0xD8, 0x05, 0xD6, 0x2A, 0x59, 0x00, 0x8B, 0x45, 0xFC, 0xD9, 0x80, 0xEC, 0x00,
        0x00, 0x00, 0xD8, 0xD1, 0xDF, 0xE0, 0x9E, 0x73, 0x02, 0xD9, 0xC9, 0xDD, 0xC1, 0x8B, 0x45,
        0xFC, 0xD9, 0x98, 0xEC, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x04, 0xD9, 0x80,
        0x94, 0x00, 0x00, 0x00, 0xD8, 0x05, 0xD6, 0x2A, 0x59, 0x00, 0x8B, 0x45, 0xFC, 0xD9, 0x80,
        0xF0, 0x00, 0x00, 0x00, 0xD8, 0xD1, 0xDF, 0xE0, 0x9E, 0x76, 0x02, 0xD9, 0xC9, 0xDD, 0xC1,
        0x8B, 0x45, 0xFC, 0xD9, 0x98, 0xF0, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x04,
        0xD9, 0x80, 0x98, 0x00, 0x00, 0x00, 0xD9, 0xE0, 0xD8, 0x05, 0xD6, 0x2A, 0x59, 0x00, 0x8B,
        0x45, 0xFC, 0xD9, 0x80, 0xF4, 0x00, 0x00, 0x00, 0xD8, 0xD1, 0xDF, 0xE0, 0x9E, 0x73, 0x02,
        0xD9, 0xC9, 0xDD, 0xC1, 0x8B, 0x45, 0xFC, 0xD9, 0x98, 0xEC, 0x00, 0x00, 0x00, 0x8B, 0x45,
        0xFC, 0xE8, 0x87, 0xFE, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x18, 0x89, 0x45, 0xE8, 0x8B, 0x45, 0xE8,
        0x8B, 0x80, 0xD4, 0x00, 0x00, 0x00, 0x89, 0x45, 0xEC, 0x8B, 0x55, 0xEC, 0x85, 0xD2, 0x74,
        0x15, 0x8B, 0x45, 0xEC, 0x8B, 0x00, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xEC, 0xE8, 0x91, 0xFF,
        0xFF, 0xFF, 0x8B, 0x45, 0xF4, 0xEB, 0xE1, 0x8B, 0x45, 0xE8, 0x89, 0x90, 0xD4, 0x00, 0x00,
        0x00, 0x8B, 0x45, 0xE8, 0x8B, 0x80, 0xD8, 0x00, 0x00, 0x00, 0x89, 0x45, 0xF0, 0x8B, 0x4D,
        0xF0, 0x85, 0xC9, 0x74, 0x15, 0x8B, 0x45, 0xF0, 0x8B, 0x00, 0x89, 0x45, 0xF8, 0x8B, 0x45,
        0xF0, 0xE8, 0xE0, 0xFE, 0xFF, 0xFF, 0x8B, 0x45, 0xF8, 0xEB, 0xE1, 0x8B, 0x45, 0xE8, 0x89,
        0x88, 0xD8, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xE8, 0x8B, 0x80, 0xDC, 0x00, 0x00, 0x00, 0x89,
        0x45, 0xF0, 0x8B, 0x5D, 0xF0, 0x85, 0xDB, 0x74, 0x15, 0x8B, 0x45, 0xF0, 0x8B, 0x00, 0x89,
        0x45, 0xFC, 0x8B, 0x45, 0xF0, 0xE8, 0xAF, 0xFE, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0xEB, 0xE1,
        0x8B, 0x45, 0xE8, 0x89, 0x98, 0xDC, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xE8, 0x83, 0xB8, 0xE0,
        0x00, 0x00, 0x00, 0x00, 0x74, 0x0E, 0x8B, 0x45, 0xE8, 0x8B, 0x80, 0xE0, 0x00, 0x00, 0x00,
        0xE8, 0x07, 0xDD, 0x0B, 0x00, 0x8B, 0x45, 0xE8, 0xC7, 0x80, 0xE0, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x20, 0x8B, 0x0D, 0x38, 0x15, 0x82, 0x00,
        0xE8, 0x0C, 0xD4, 0x06, 0x00, 0x89, 0x45, 0xF0, 0x8B, 0x45, 0xF0, 0x8B, 0x15, 0x30, 0x15,
        0x82, 0x00, 0x29, 0xD0, 0x89, 0x45, 0xF4, 0x83, 0x3D, 0x2C, 0x15, 0x82, 0x00, 0x00, 0x0F,
        0x84, 0x8B, 0x00, 0x00, 0x00, 0x8D, 0x55, 0xE0, 0xA1, 0x28, 0x15, 0x82, 0x00, 0xE8, 0x81,
        0xD6, 0x06, 0x00, 0x8B, 0x45, 0xE4, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x3B, 0x05, 0x34,
        0x15, 0x82, 0x00, 0x7E, 0x6D, 0x8B, 0x45, 0xF8, 0xA3, 0x34, 0x15, 0x82, 0x00, 0x8B, 0x45,
        0xF8, 0x8B, 0x7D, 0xF4, 0x29, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x0D, 0x38, 0x15, 0x82, 0x00,
        0x89, 0xCA, 0x89, 0xC8, 0xC1, 0xFA, 0x1F, 0xC1, 0xE2, 0x03, 0x1B, 0xC2, 0xC1, 0xF8, 0x03,
        0x29, 0xC1, 0x03, 0x4D, 0xFC, 0x85, 0xC9, 0x7E, 0x04, 0x89, 0xC8, 0xEB, 0x04, 0x89, 0xC8,
        0xF7, 0xD8, 0x3D, 0x08, 0x01, 0x00, 0x00, 0x7E, 0x27, 0x89, 0xCA, 0x89, 0xC8, 0xC1, 0xFA,
        0x1F, 0xC1, 0xE2, 0x03, 0x1B, 0xC2, 0xC1, 0xF8, 0x03, 0x8B, 0x15, 0x30, 0x15, 0x82, 0x00,
        0x29, 0xC2, 0x31, 0xC9, 0x89, 0x15, 0x30, 0x15, 0x82, 0x00, 0x8B, 0x45, 0xF0, 0x29, 0xD0,
        0x89, 0x45, 0xF4, 0x89, 0x0D, 0x38, 0x15, 0x82, 0x00, 0x8B, 0x0D, 0x38, 0x15, 0x82, 0x00,
        0x8B, 0x45, 0xF4, 0x89, 0xEC, 0x5D, 0x5F, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x3C, 0x89, 0x45, 0xFC, 0x89, 0x55, 0xEC, 0x8B, 0x55, 0xFC,
        0xF6, 0xC6, 0x80, 0x75, 0x06, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3, 0x31, 0xC0, 0x66, 0x8B,
        0x45, 0xFC, 0xC1, 0xE0, 0x03, 0x25, 0xFF, 0x00, 0x00, 0x00, 0x89, 0x45, 0xF4, 0xDB, 0x45,
        0xF4, 0xD9, 0x5D, 0xF0, 0x8B, 0x45, 0xEC, 0x80, 0x78, 0x03, 0xFF, 0x74, 0x1A, 0x31, 0xC0,
        0x8B, 0x55, 0xEC, 0x8A, 0x42, 0x03, 0x89, 0x45, 0xF8, 0xDF, 0x45, 0xF8, 0xDC, 0x2D, 0xDC,
        0xA2, 0x59, 0x00, 0xD8, 0x7D, 0xF0, 0xD9, 0x5D, 0xF0, 0x31, 0xC0, 0x8B, 0x55, 0xEC, 0x8A,
        0x02, 0x89, 0x45, 0xD4, 0x31, 0xC0, 0x8B, 0x55, 0xEC, 0x8A, 0x42, 0x01, 0x89, 0x45, 0xD8,
        0x31, 0xC0, 0x8B, 0x55, 0xEC, 0x8A, 0x42, 0x02, 0x89, 0x45, 0xF8, 0xDF, 0x45, 0xF8, 0xD8,
        0x4D, 0xF0, 0xE8, 0x59, 0x86, 0x05, 0x00, 0xDB, 0x5D, 0xDC, 0x81, 0x7D, 0xDC, 0xFF, 0x00,
        0x00, 0x00, 0x7E, 0x07, 0xC7, 0x45, 0xDC, 0xFF, 0x00, 0x00, 0x00, 0x31, 0xC0, 0x8B, 0x55,
        0xEC, 0x8A, 0x42, 0x03, 0x89, 0x45, 0xE0, 0x8D, 0x55, 0xC4, 0x8D, 0x45, 0xD4, 0xE8, 0x18,
        0xFC, 0xFF, 0xFF, 0x8B, 0x45, 0xC4, 0xC1, 0xF8, 0x03, 0xC1, 0xE0, 0x0A, 0x80, 0xCC, 0x80,
        0x89, 0xC2, 0x8B, 0x45, 0xC8, 0xC1, 0xF8, 0x03, 0xC1, 0xE0, 0x05, 0x09, 0xC2, 0x8B, 0x45,
        0xCC, 0xC1, 0xF8, 0x03, 0x09, 0xD0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x8B, 0x45,
        0xF4, 0x8B, 0x80, 0x18, 0x0A, 0x00, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x15, 0x24, 0x4D, 0x7C,
        0x00, 0x8B, 0x45, 0xF4, 0x3B, 0x04, 0x95, 0x88, 0x1A, 0x66, 0x00, 0x75, 0x22, 0x83, 0x3D,
        0x00, 0x3C, 0x7C, 0x00, 0x01, 0x75, 0x19, 0x8B, 0x35, 0x54, 0x8F, 0x82, 0x00, 0x85, 0xF6,
        0x74, 0x0F, 0x89, 0xF0, 0x31, 0xFF, 0xE8, 0xE9, 0x6B, 0xFE, 0xFF, 0x89, 0x3D, 0x54, 0x8F,
        0x82, 0x00, 0x8B, 0x45, 0xF4, 0x83, 0xB8, 0x1C, 0x0A, 0x00, 0x00, 0x00, 0x74, 0x1B, 0x8B,
        0x45, 0xF4, 0x8B, 0x80, 0x1C, 0x0A, 0x00, 0x00, 0xE8, 0xC9, 0x6B, 0xFE, 0xFF, 0x8B, 0x45,
        0xF4, 0xC7, 0x80, 0x1C, 0x0A, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x83, 0x7D, 0xFC, 0x00,
        0x74, 0x4B, 0x8B, 0x45, 0xFC, 0x31, 0xDB, 0xE8, 0xAC, 0x6B, 0xFE, 0xFF, 0x89, 0x5D, 0xF8,
        0xEB, 0x06, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x3B, 0x05, 0x60, 0x1A,
        0x66, 0x00, 0x7D, 0x2B, 0x8B, 0x45, 0xF8, 0x8B, 0x04, 0x85, 0x88, 0x1A, 0x66, 0x00, 0x8B,
        0x80, 0x18, 0x0A, 0x00, 0x00, 0x3B, 0x45, 0xFC, 0x75, 0xDA, 0x8B, 0x45, 0xF8, 0x8B, 0x04,
        0x85, 0x88, 0x1A, 0x66, 0x00, 0xC7, 0x80, 0x18, 0x0A, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0xEB, 0xC4, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x5B, 0xC3,
    ],
];

pub const R624HL_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[
        (0x38, 0x0058BD6F),
        (0x46, 0x0055ED20),
        (0x7F, 0x0058BE19),
        (0x96, 0x0055EC90),
        (0xB0, 0x0058CB42),
    ],
    &[],
    &[
        (0x1A, 0x004734F0),
        (0x25, 0x00475E50),
        (0x3B, 0x00476B80),
        (0x53, 0x00451890),
        (0x5E, 0x00472920),
        (0x71, 0x00452170),
        (0x7E, 0x00473180),
        (0x9D, 0x00473250),
        (0xA5, 0x00451320),
        (0xAA, 0x004509D0),
        (0xB2, 0x00477220),
        (0xB7, 0x005057A0),
    ],
    &[(0x10, 0x004DF400), (0xBE, 0x00513260)],
    &[],
    &[(0x29, 0x00546C10)],
    &[(0x1D, 0x004010E0), (0x82, 0x00545990), (0xB5, 0x00544ED0)],
    &[
        (0x42, 0x004FBBA0),
        (0x75, 0x004E5110),
        (0x89, 0x004E5110),
        (0x9D, 0x004E5110),
        (0xB8, 0x004E5110),
        (0xC0, 0x004EA5B0),
    ],
    &[
        (0x16, 0x004FC9D0),
        (0x28, 0x00545E80),
        (0x36, 0x00548540),
        (0x59, 0x00545E80),
        (0x73, 0x005334F0),
        (0x8C, 0x00545E80),
        (0xA6, 0x005334F0),
        (0xBB, 0x00545B30),
    ],
    &[(0xC4, 0x004406C0)],
    &[
        (0x2A, 0x00487D30),
        (0x5B, 0x00487CB0),
        (0x8C, 0x00487CB0),
        (0xB4, 0x00545B30),
    ],
    &[(0x0F, 0x00556150), (0x3A, 0x005563F0)],
    &[(0x7A, 0x00546C28), (0xA3, 0x004EE210)],
    &[(0x42, 0x004EFE50), (0x62, 0x004EFE50), (0x7F, 0x004EFE50)],
];

// ---------------------------------------------------------------------------
// Dump-read constants for the 14 functions.  Every array below was read from
// the seven dumps ordered as R624HL_DUMPS (pairfinal, gstatecheck,
// gstatecheck2, inputlive, inputlive2, dialog, pause) through dump_align_kit.
// ---------------------------------------------------------------------------

// ---- sub_55EB10 @ 0x0055EB10 (202 B) --------------------------------------
pub const R624HL_55EB10_DEVICE_VA: u32 = 0x005C_5ECC;
pub const R624HL_55EB10_DEVICE_DUMP: [i32; 7] = [-1; 7];
/// dword_9EEB54, 58, 5C, 60, 6C, 70 -- all zero in 7/7 dumps.
pub const R624HL_55EB10_STATE_DUMP: [[u32; 7]; 6] = [[0; 7]; 6];
pub const R624HL_55EB10_FORMAT: u32 = 0x0001_0004;
pub const R624HL_55EB10_SAMPLE_COUNT: u32 = 16;
pub const R624HL_55EB10_MODE_4: u32 = 4;
pub const R624HL_55EB10_MODE_1: u32 = 1;
pub const R624HL_55EB10_CTX_PTR_OFF: u32 = 0x80;

// ---- sub_41F010 @ 0x0041F010 (203 B) --------------------------------------
pub const R624HL_41F010_PTR_TABLE_VA: u32 = 0x005C_D0BC;
pub const R624HL_41F010_BASE_TABLE_VA: u32 = 0x005C_D0C0;
pub const R624HL_41F010_RECORD_STRIDE: u32 = 24;
pub const R624HL_41F010_TICK_VA: u32 = 0x0085_3B5C;
pub const R624HL_41F010_TICK_DUMP: [u32; 7] = [559, 466, 468, 669, 674, 0, 470];
pub const R624HL_41F010_BASE_DUMP: [u32; 7] = [
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0,
    0xFFFF_FFFF,
];
/// All 16 records of the pointer table are null in 7/7 dumps.
pub const R624HL_41F010_PTR_DUMP: [u32; 7] = [0; 7];
pub const R624HL_41F010_MAX_DIVISOR: u16 = 0x0190; // 400
pub const R624HL_41F010_FALLBACK_DIVISOR: i32 = 6;

// ---- sub_464480 @ 0x00464480 (203 B) --------------------------------------
// No data globals; dump evidence is the 7/7 code pin plus the 12 direct calls.

// ---- sub_512D70 @ 0x00512D70 (203 B) --------------------------------------
pub const R624HL_512D70_COUNT_VA: u32 = 0x0082_907C;
pub const R624HL_512D70_COUNT_DUMP: [u32; 7] = [24, 9, 10, 15, 17, 0, 11];
pub const R624HL_512D70_SRC_VA: u32 = 0x0081_A894;
pub const R624HL_512D70_SRC_DUMP: [[u8; 4]; 7] = [[0; 4]; 7];
pub const R624HL_512D70_LANE_VA: [u32; 4] = [0x0082_90CC, 0x0082_90EC, 0x0082_910C, 0x0082_912C];
pub const R624HL_512D70_LANES: usize = 4;
pub const R624HL_512D70_LANE_STRIDE: usize = 32;
pub const R624HL_512D70_RECORD_STRIDE: usize = 128;
pub const R624HL_512D70_FLUSH_COUNT: u32 = 32;
/// Byte at `lane[count]` before the call is zero in 7/7 dumps.
pub const R624HL_512D70_AT_COUNT_DUMP: [[u8; 4]; 7] = [[0; 4]; 7];
/// The whole 4 x 32-byte record is zero in 7/7 dumps.
pub const R624HL_512D70_BUFFER_ALL_ZERO: [bool; 7] = [true; 7];

// ---- sub_439520 @ 0x00439520 (204 B) --------------------------------------
pub const R624HL_439520_CONTAINER_OFF: u32 = 0x3C;
pub const R624HL_439520_COUNT_OFF: u32 = 0x5A8;
pub const R624HL_439520_BASE_OFF: u32 = 0x5AC;
pub const R624HL_439520_ENTRY_STRIDE: u32 = 20;
pub const R624HL_439520_DURATION_OFF: u32 = 12;
pub const R624HL_439520_FLAGS_OFF: u32 = 19;
pub const R624HL_439520_FLAGS_MASK: u8 = 3;
pub const R624HL_439520_FAIL: i32 = -1;

// ---- sub_510400 @ 0x00510400 (204 B) --------------------------------------
pub const R624HL_510400_NAME_VA: u32 = 0x0059_E50B;
pub const R624HL_510400_NAME: &[u8] = b"NFS High Stakes\0";
pub const R624HL_510400_FNPTR_VA: u32 = 0x0082_5EF8;
pub const R624HL_510400_FNPTR_DUMP: [u32; 7] = [0; 7];
pub const R624HL_510400_CALLBACK: u32 = 0x0051_0560;
pub const R624HL_510400_BUF_BYTES: u32 = 0x8F0;
pub const R624HL_510400_ENTRY_COUNT: u16 = 13;
pub const R624HL_510400_MAGIC: u16 = 1;

// ---- sub_529FD0 @ 0x00529FD0 (204 B) --------------------------------------
pub const R624HL_529FD0_ERROR_VA: u32 = 0x0059_EFF5;
pub const R624HL_529FD0_ERROR: &[u8] = b"initrender - too many frame buffers specified\n\0";
pub const R624HL_529FD0_MAX_BUFFERS: u32 = 16;
pub const R624HL_529FD0_HEAP_VA: u32 = 0x005C_3998;
pub const R624HL_529FD0_HEAP_DUMP: [u32; 7] = [0; 7];
pub const R624HL_529FD0_NAME_VA: u32 = 0x0059_F024;
pub const R624HL_529FD0_NAME_FIRST_BYTE_DUMP: [u8; 7] = [0; 7];
pub const R624HL_529FD0_OFF_A2: u32 = 0xD8;
pub const R624HL_529FD0_OFF_A3: u32 = 0xDC;
pub const R624HL_529FD0_OFF_A4: u32 = 0xE0;
pub const R624HL_529FD0_OFF_A5: u32 = 0xE4;
pub const R624HL_529FD0_SLOT_BASE_OFF: u32 = 0x48;
pub const R624HL_529FD0_SLOT_STRIDE: u32 = 8;

// ---- sub_53B540 @ 0x0053B540 (204 B) --------------------------------------
pub const R624HL_53B540_TABLE_VA: u32 = 0x008A_F180;
pub const R624HL_53B540_INDEX_PTR_VA: u32 = 0x008A_F08C;
pub const R624HL_53B540_INDEX_DUMP: [u32; 7] = [0; 7];
pub const R624HL_53B540_ROW_WORDS: usize = 72;
pub const R624HL_53B540_MODE_VA: u32 = 0x0082_651C;
pub const R624HL_53B540_MODE_DUMP: [u32; 7] = [0; 7];
pub const R624HL_53B540_CURRENT_VA: u32 = 0x0085_2960;
pub const R624HL_53B540_CURRENT_DUMP: [u32; 7] = [0; 7];
pub const R624HL_53B540_PROBE_VA: u32 = 0x0082_6568;
pub const R624HL_53B540_PROBE_DUMP: [u32; 7] = [1; 7];
pub const R624HL_53B540_PROBE_SHIFT: u32 = 16;
/// Non-zero pairfinal dwords at indices 13..27 that never change across the 7 dumps.
pub const R624HL_53B540_ROW_INVARIANT: [(usize, u32); 14] = [
    (13, 2),
    (15, 1),
    (16, 0x113),
    (17, 0x66),
    (18, 0x16C),
    (19, 0x74),
    (20, 0x59),
    (21, 0x0E),
    (22, 0x16C),
    (23, 0x66),
    (24, 0x193),
    (25, 0x74),
    (26, 0x27),
    (27, 0x0E),
];
pub const R624HL_53B540_ROW12_DUMP: [u32; 7] = [
    0x091F_B148,
    0x0686_B148,
    0x0691_B148,
    0x0688_B148,
    0x0686_B148,
    0x0686_B148,
    0x067E_B148,
];
pub const R624HL_53B540_ROW64_DUMP: [u32; 7] = [
    0x05BA_7655,
    0x0321_7655,
    0x032C_7655,
    0x0323_7655,
    0x0321_7655,
    0x0321_7655,
    0x0319_7655,
];
pub const R624HL_53B540_ROW65_DUMP: [u32; 7] = [
    0x05BA_48B7,
    0x0321_48B7,
    0x032C_48B7,
    0x0323_48B7,
    0x0321_48B7,
    0x0321_48B7,
    0x0319_48B7,
];
pub const R624HL_53B540_NONZERO_COUNT_DUMP: [usize; 7] = [17; 7];
pub const R624HL_53B540_LIST_VAS: [u32; 3] = [0x008A_F090, 0x008A_F1B0, 0x008A_F2D0];
pub const R624HL_53B540_LIST_DUMP: [[u32; 7]; 3] = [
    [
        0x091F_B188,
        0x0686_B188,
        0x0691_B188,
        0x0688_B188,
        0x0686_B188,
        0x0686_B188,
        0x067E_B188,
    ],
    [
        0x091F_B148,
        0x0686_B148,
        0x0691_B148,
        0x0688_B148,
        0x0686_B148,
        0x0686_B148,
        0x067E_B148,
    ],
    [
        0x091F_B108,
        0x0686_B108,
        0x0691_B108,
        0x0688_B108,
        0x0686_B108,
        0x0686_B108,
        0x067E_B108,
    ],
];
pub const R624HL_53B540_CALLBACK: u32 = 0x0053_BE50;

// ---- sub_542520 @ 0x00542520 (204 B) --------------------------------------
pub const R624HL_542520_STATE_VA: u32 = 0x008B_1BA8;
pub const R624HL_542520_STATE_DUMP: [u32; 7] = [0; 7];
pub const R624HL_542520_DRP_VA: u32 = 0x008B_1C3C;
pub const R624HL_542520_SPL_VA: u32 = 0x008B_1C30;
pub const R624HL_542520_BUF_DUMP: [u32; 7] = [0; 7];
pub const R624HL_542520_FMT_WEATHER_VA: u32 = 0x005A_9D6B;
pub const R624HL_542520_FMT_WEATHER: &[u8] = b"%sweather.fsh\0";
pub const R624HL_542520_FMT_DRP_VA: u32 = 0x005A_9D79;
pub const R624HL_542520_FMT_DRP: &[u8] = b"DRP%d\0";
pub const R624HL_542520_FMT_SPL_VA: u32 = 0x005A_9D7F;
pub const R624HL_542520_FMT_SPL: &[u8] = b"SPL%d\0";
pub const R624HL_542520_LOADER_ARG: u32 = 3;
pub const R624HL_542520_BUF_LEN: u32 = 32;

// ---- sub_440770 @ 0x00440770 (205 B) --------------------------------------
pub const R624HL_440770_RANGE_VA: u32 = 0x0059_2AD6;
pub const R624HL_440770_RANGE_BITS: [u32; 7] = [0x3F00_0000; 7];
pub const R624HL_440770_LOW_BITS: u32 = 0xC020_0000;
pub const R624HL_440770_HIGH_BITS: u32 = 0x3FA9_78D5;
pub const R624HL_440770_X_OFF: u32 = 0xEC;
pub const R624HL_440770_Y_OFF: u32 = 0xF0;
pub const R624HL_440770_Z_OFF: u32 = 0xF4;
pub const R624HL_440770_SRC_OFF: [u32; 3] = [0x90, 0x94, 0x98];
pub const R624HL_440770_PTR_OFF: u32 = 4;

// ---- sub_487D70 @ 0x00487D70 (205 B) --------------------------------------
pub const R624HL_487D70_HEAD_OFFS: [u32; 4] = [0xD4, 0xD8, 0xDC, 0xE0];
pub const R624HL_487D70_LIST_CALLS: [u32; 3] = [0x0048_7D30, 0x0048_7CB0, 0x0048_7CB0];
pub const R624HL_487D70_FREE_CALL: u32 = 0x0054_5B30;

// ---- sub_4E8D30 @ 0x004E8D30 (205 B) --------------------------------------
pub const R624HL_4E8D30_BASE_VA: u32 = 0x0082_1530;
pub const R624HL_4E8D30_ENABLE_VA: u32 = 0x0082_152C;
pub const R624HL_4E8D30_MAX_VA: u32 = 0x0082_1534;
pub const R624HL_4E8D30_ACC_VA: u32 = 0x0082_1538;
pub const R624HL_4E8D30_SAMPLE_VA: u32 = 0x0082_1528;
/// base, enable, max, acc, sample -- all zero in 7/7 dumps.
pub const R624HL_4E8D30_STATE_DUMP: [[u32; 7]; 5] = [[0; 7]; 5];
pub const R624HL_4E8D30_CLAMP: i32 = 264;

// ---- sub_4EE550 @ 0x004EE550 (205 B) --------------------------------------
pub const R624HL_4EE550_ALPHA_VA: u32 = 0x0059_A2DC;
pub const R624HL_4EE550_ALPHA_BITS: u64 = 0x406F_E000_0000_0000;
pub const R624HL_4EE550_ALPHA_BYTES: [u8; 8] = [0, 0, 0, 0, 0, 0xE0, 0x6F, 0x40];
pub const R624HL_4EE550_ALPHA: f64 = 255.0;
pub const R624HL_4EE550_COLOR_FLAG: u32 = 0x8000;
pub const R624HL_4EE550_MAX_BYTE: i32 = 255;

// ---- sub_509220 @ 0x00509220 (205 B) --------------------------------------
pub const R624HL_509220_ARR_VA: u32 = 0x0066_1A88;
pub const R624HL_509220_CNT_VA: u32 = 0x0066_1A60;
pub const R624HL_509220_CNT_DUMP: [u32; 7] = [8, 8, 8, 8, 8, 0, 8];
pub const R624HL_509220_ARR_FIRST_DUMP: [u32; 7] = [
    0x0066_1D98,
    0x0066_1D98,
    0x0066_1D98,
    0x0066_1D98,
    0x0066_1D98,
    0,
    0x0066_1D98,
];
pub const R624HL_509220_CUR_INDEX_VA: u32 = 0x007C_4D24;
pub const R624HL_509220_CUR_INDEX_DUMP: [u32; 7] = [0; 7];
pub const R624HL_509220_CUR_MODE_VA: u32 = 0x007C_3C00;
pub const R624HL_509220_CUR_MODE_DUMP: [u32; 7] = [0; 7];
pub const R624HL_509220_SHARED_VA: u32 = 0x0082_8F54;
pub const R624HL_509220_SHARED_DUMP: [u32; 7] = [0; 7];
pub const R624HL_509220_A18_OFF: u32 = 0xA18;
pub const R624HL_509220_A1C_OFF: u32 = 0xA1C;
pub const R624HL_509220_RACER0_A18_DUMP: [u32; 7] = [
    0x05BA_EB60,
    0x0321_EB60,
    0x032C_EB60,
    0x0323_EB60,
    0x0321_EB60,
    0,
    0x0319_EB60,
];
pub const R624HL_509220_RACER0_A1C_DUMP: [u32; 7] = [0; 7];

#[cfg(test)]
mod tests {
    use super::*;

    fn r624hl_fnv64(data: &[u8]) -> u64 {
        let mut h: u64 = 0xCBF2_9CE4_8422_2325;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    fn r624hl_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
        let end = off.checked_add(5)?;
        if code.get(off..end)?.first() != Some(&0xE8) {
            return None;
        }
        let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
        Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
    }

    fn r624hl_imm32(code: &[u8], off: usize) -> u32 {
        u32::from_le_bytes([code[off], code[off + 1], code[off + 2], code[off + 3]])
    }

    fn r624hl_imm16(code: &[u8], off: usize) -> u16 {
        u16::from_le_bytes([code[off], code[off + 1]])
    }

    #[test]
    fn r624hl_code_table_matches_7_of_7_dumps() {
        assert_eq!(
            R624HL_DUMPS,
            [
                "pairfinal",
                "gstatecheck",
                "gstatecheck2",
                "inputlive",
                "inputlive2",
                "dialog",
                "pause"
            ]
        );
        assert_eq!(R624HL_NAMES.len(), 14);
        assert_eq!(R624HL_EAS.len(), 14);
        assert_eq!(R624HL_SIZES.len(), 14);
        assert_eq!(R624HL_CODE_SHA256.len(), 14);
        assert_eq!(R624HL_CODE_FNV64.len(), 14);
        assert_eq!(R624HL_CODE.len(), 14);
        assert_eq!(R624HL_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R624HL_CODE[i].len(),
                R624HL_SIZES[i] as usize,
                "{}",
                R624HL_NAMES[i]
            );
            assert_eq!(
                r624hl_fnv64(R624HL_CODE[i]),
                R624HL_CODE_FNV64[i],
                "{}",
                R624HL_NAMES[i]
            );
            assert_eq!(R624HL_CODE_SHA256[i].len(), 64);
            for &(off, target) in R624HL_DIRECT_CALLS[i] {
                assert_eq!(
                    r624hl_call_target(R624HL_CODE[i], R624HL_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R624HL_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 49);
        assert_eq!(R624HL_SIZES.iter().map(|&s| s as u32).sum::<u32>(), 2856);
        assert_eq!(R624HL_SIZES.iter().filter(|&&s| s == 202).count(), 1);
        assert_eq!(R624HL_SIZES.iter().filter(|&&s| s == 203).count(), 3);
        assert_eq!(R624HL_SIZES.iter().filter(|&&s| s == 204).count(), 5);
        assert_eq!(R624HL_SIZES.iter().filter(|&&s| s == 205).count(), 5);
        assert_eq!(R624HL_NAMES[0], "sub_55EB10");
        assert_eq!(R624HL_EAS[0], 0x0055_EB10);
        assert_eq!(R624HL_SIZES[0], 202);
        assert_eq!(R624HL_NAMES[13], "sub_509220");
        assert_eq!(R624HL_EAS[13], 0x0050_9220);
        assert_eq!(R624HL_SIZES[13], 205);
    }

    #[test]
    fn r624hl_55eb10_guard_device_minus_one() {
        assert_eq!(R624HL_55EB10_DEVICE_VA, 0x005C_5ECC);
        assert_eq!(R624HL_55EB10_DEVICE_DUMP, [-1i32; 7]);
        assert_eq!(R624HL_55EB10_STATE_DUMP, [[0u32; 7]; 6]);
        assert_eq!(R624HL_55EB10_FORMAT, 0x0001_0004);
        assert_eq!(R624HL_55EB10_SAMPLE_COUNT, 16);
        assert_eq!(R624HL_55EB10_CTX_PTR_OFF, 0x80);
        let c = R624HL_CODE[0];
        assert_eq!(r624hl_imm32(c, 0x0A), 0x005C_5ECC);
        assert_eq!(&c[0x0E..0x11], &[0x83, 0xFA, 0xFF]);
        assert_eq!(r624hl_imm32(c, 0x27), 0x0001_0004);
        assert_eq!(r624hl_imm32(c, 0x2C), 0x0001_0004);
        assert_eq!(c[0x59], 4);
        assert_eq!(&c[0x5F..0x61], &[0x6A, 0x10]);
        assert_eq!(r624hl_imm32(c, 0xA4), 0x80);
        assert_eq!(
            R624HL_DIRECT_CALLS[0],
            &[
                (0x38, 0x0058_BD6F),
                (0x46, 0x0055_ED20),
                (0x7F, 0x0058_BE19),
                (0x96, 0x0055_EC90),
                (0xB0, 0x0058_CB42),
            ][..]
        );

        // Model of the two early guards.  With dword_5C5ECC == -1 (7/7 dumps)
        // the function returns 0 before touching any other global.
        let run = |device: i32, state: [u32; 6], init_ret: i32, ed_ret: i32, be_ret: i32| {
            let mut log: Vec<&'static str> = Vec::new();
            if device == -1 {
                return (0i32, log);
            }
            log.push("58BD6F");
            if init_ret != 0 {
                return (0, log);
            }
            log.push("55ED20");
            if ed_ret != 0 {
                return (0, log);
            }
            let mode = if state[2] != 0 { 4u32 } else { 1u32 };
            assert!(mode == 4 || mode == 1);
            log.push("58BE19");
            if be_ret != 0 {
                return (0, log);
            }
            if state[1] != 0 {
                log.extend_from_slice(&["55EC90", "58CB42"]);
            }
            (1, log)
        };
        assert_eq!(run(-1, [0; 6], 0, 0, 0), (0, vec![]));
        assert_eq!(run(0, [0; 6], 1, 0, 0), (0, vec!["58BD6F"]));
        assert_eq!(run(0, [0; 6], 0, 1, 0), (0, vec!["58BD6F", "55ED20"]));
        assert_eq!(
            run(0, [0; 6], 0, 0, 0),
            (1, vec!["58BD6F", "55ED20", "58BE19"])
        );
        assert_eq!(
            run(0, [0, 1, 0, 0, 0, 0], 0, 0, 0),
            (1, vec!["58BD6F", "55ED20", "58BE19", "55EC90", "58CB42"])
        );
    }

    #[test]
    fn r624hl_41f010_slot_clock_modulo() {
        assert_eq!(R624HL_41F010_PTR_TABLE_VA, 0x005C_D0BC);
        assert_eq!(R624HL_41F010_BASE_TABLE_VA, 0x005C_D0C0);
        assert_eq!(R624HL_41F010_RECORD_STRIDE, 24);
        assert_eq!(R624HL_41F010_TICK_VA, 0x0085_3B5C);
        assert_eq!(R624HL_41F010_TICK_DUMP, [559, 466, 468, 669, 674, 0, 470]);
        assert_eq!(
            R624HL_41F010_BASE_DUMP,
            [
                0xFFFF_FFFF,
                0xFFFF_FFFF,
                0xFFFF_FFFF,
                0xFFFF_FFFF,
                0xFFFF_FFFF,
                0,
                0xFFFF_FFFF
            ]
        );
        assert_eq!(R624HL_41F010_PTR_DUMP, [0u32; 7]);
        assert_eq!(R624HL_41F010_MAX_DIVISOR, 400);
        assert_eq!(R624HL_41F010_FALLBACK_DIVISOR, 6);
        let c = R624HL_CODE[1];
        assert_eq!(r624hl_imm32(c, 0x25), 0x0085_3B5C);
        assert_eq!(r624hl_imm32(c, 0x2B), 0x005C_D0C0);
        assert_eq!(r624hl_imm32(c, 0x43), 0x005C_D0BC);
        assert_eq!(r624hl_imm32(c, 0x65), 0x190);
        assert_eq!(r624hl_imm32(c, 0x7C), 6);
        assert_eq!(R624HL_DIRECT_CALLS[1], &[]);

        // (tick - base) / divisor % (width - 1), signed idiv, divisor falls
        // back to 6 when the u16 at +6 is 0 or above 400.
        let sample = |tick: u32, base: u32, width: u16, raw_divisor: u16| -> (i32, i32) {
            let divisor = if raw_divisor != 0 && raw_divisor <= 400 {
                raw_divisor as i32
            } else {
                6
            };
            let diff = tick.wrapping_sub(base) as i32;
            let quotient = diff / divisor;
            let out = quotient % (width as i32 - 1);
            (out, width as i32 - 1)
        };
        assert_eq!(sample(559, 0xFFFF_FFFF, 16, 6), (3, 15));
        assert_eq!(sample(466, 0xFFFF_FFFF, 16, 6), (2, 15));
        assert_eq!(sample(468, 0xFFFF_FFFF, 16, 6), (3, 15));
        assert_eq!(sample(669, 0xFFFF_FFFF, 16, 6), (6, 15));
        assert_eq!(sample(674, 0xFFFF_FFFF, 16, 6), (7, 15));
        assert_eq!(sample(0, 0, 16, 6), (0, 15));
        assert_eq!(sample(470, 0xFFFF_FFFF, 16, 6), (3, 15));
        // Fallback divisor and bounds.
        assert_eq!(sample(559, 0xFFFF_FFFF, 16, 0), (3, 15));
        assert_eq!(sample(559, 0xFFFF_FFFF, 16, 401), (3, 15));
        assert_eq!(sample(559, 0xFFFF_FFFF, 16, 400), (1, 15));
        assert_eq!(sample(559, 0xFFFF_FFFF, 401, 400), (1, 400));
    }

    #[test]
    fn r624hl_464480_early_exit_and_call_order() {
        let c = R624HL_CODE[2];
        assert_eq!(r624hl_imm32(c, 0x07), 0xEC);
        assert_eq!(r624hl_imm32(c, 0x0D), 0x82);
        assert_eq!(&c[0x33..0x35], &[0xD9, 0xE0]); // fchs: -(double)v18
        assert_eq!(&c[0x43..0x47], &[0x83, 0x7D, 0x6A, 0xFF]); // cmp [ebp+0x6a], -1
        assert_eq!(&c[0xBC..0xC1], &[0xB8, 0x01, 0x00, 0x00, 0x00]);
        assert_eq!(
            R624HL_DIRECT_CALLS[2],
            &[
                (0x1A, 0x0047_34F0),
                (0x25, 0x0047_5E50),
                (0x3B, 0x0047_6B80),
                (0x53, 0x0045_1890),
                (0x5E, 0x0047_2920),
                (0x71, 0x0045_2170),
                (0x7E, 0x0047_3180),
                (0x9D, 0x0047_3250),
                (0xA5, 0x0045_1320),
                (0xAA, 0x0045_09D0),
                (0xB2, 0x0047_7220),
                (0xB7, 0x0050_57A0),
            ][..]
        );

        let run = |lookup: i32| -> (u32, Vec<&'static str>) {
            let mut log = vec!["4734F0", "475E50", "476B80"];
            if lookup == -1 {
                return (0, log);
            }
            log.extend_from_slice(&[
                "451890", "472920", "452170", "473180", "473250", "451320", "4509D0", "477220",
                "5057A0",
            ]);
            (1, log)
        };
        let (r, log) = run(-1);
        assert_eq!(r, 0);
        assert_eq!(log, ["4734F0", "475E50", "476B80"]);
        let (r, log) = run(0);
        assert_eq!(r, 1);
        assert_eq!(log.len(), 12);
        assert_eq!(
            log,
            [
                "4734F0", "475E50", "476B80", "451890", "472920", "452170", "473180", "473250",
                "451320", "4509D0", "477220", "5057A0"
            ]
        );
    }

    #[test]
    fn r624hl_512d70_four_lane_append_flush() {
        assert_eq!(R624HL_512D70_COUNT_VA, 0x0082_907C);
        assert_eq!(R624HL_512D70_COUNT_DUMP, [24, 9, 10, 15, 17, 0, 11]);
        assert_eq!(R624HL_512D70_SRC_VA, 0x0081_A894);
        assert_eq!(R624HL_512D70_SRC_DUMP, [[0u8; 4]; 7]);
        assert_eq!(
            R624HL_512D70_LANE_VA,
            [0x0082_90CC, 0x0082_90EC, 0x0082_910C, 0x0082_912C]
        );
        assert_eq!(R624HL_512D70_LANES, 4);
        assert_eq!(R624HL_512D70_LANE_STRIDE, 32);
        assert_eq!(R624HL_512D70_RECORD_STRIDE, 128);
        assert_eq!(R624HL_512D70_FLUSH_COUNT, 32);
        assert_eq!(R624HL_512D70_AT_COUNT_DUMP, [[0u8; 4]; 7]);
        assert_eq!(R624HL_512D70_BUFFER_ALL_ZERO, [true; 7]);
        let c = R624HL_CODE[3];
        assert_eq!(r624hl_imm32(c, 0x26), 0x0081_A894);
        assert_eq!(&c[0x2A..0x2E], &[0x88, 0x87, 0xCC, 0x90]);
        assert_eq!(r624hl_imm32(c, 0x41), 0x0081_A895);
        assert_eq!(&c[0x95..0x98], &[0x83, 0xFA, 0x20]);
        assert_eq!(r624hl_imm32(c, 0xAE), 0x80);
        assert_eq!(
            R624HL_DIRECT_CALLS[3],
            &[(0x10, 0x004D_F400), (0xBE, 0x0051_3260)][..]
        );

        let append = |count: u32, src: [u8; 4]| -> (u32, bool, Option<[[u8; 32]; 4]>) {
            let mut record = [[0u8; 32]; 4];
            for lane in 0..4 {
                record[lane][count as usize] = src[lane];
            }
            let next = count + 1;
            if next == 32 {
                (0, true, Some(record))
            } else {
                (next, false, None)
            }
        };
        for d in 0..7 {
            let (next, flush, copied) =
                append(R624HL_512D70_COUNT_DUMP[d], R624HL_512D70_SRC_DUMP[d]);
            assert_eq!(next, R624HL_512D70_COUNT_DUMP[d] + 1);
            assert!(!flush);
            assert!(copied.is_none());
            assert_eq!(R624HL_512D70_AT_COUNT_DUMP[d], [0u8; 4]);
        }
        let (next, flush, copied) = append(31, [0, 0, 0, 0]);
        assert_eq!(next, 0);
        assert!(flush);
        assert_eq!(copied.unwrap(), [[0u8; 32]; 4]);
        let (next, flush, copied) = append(31, [0x11, 0x22, 0x33, 0x44]);
        assert_eq!(next, 0);
        assert!(flush);
        let record = copied.unwrap();
        for lane in 0..4 {
            assert_eq!(record[lane][31], [0x11, 0x22, 0x33, 0x44][lane]);
            assert!(record[lane][..31].iter().all(|&b| b == 0));
        }
    }

    #[test]
    fn r624hl_439520_twenty_byte_entry_duration_mode() {
        assert_eq!(R624HL_439520_CONTAINER_OFF, 0x3C);
        assert_eq!(R624HL_439520_COUNT_OFF, 0x5A8);
        assert_eq!(R624HL_439520_BASE_OFF, 0x5AC);
        assert_eq!(R624HL_439520_ENTRY_STRIDE, 20);
        assert_eq!(R624HL_439520_DURATION_OFF, 12);
        assert_eq!(R624HL_439520_FLAGS_OFF, 19);
        assert_eq!(R624HL_439520_FLAGS_MASK, 3);
        assert_eq!(R624HL_439520_FAIL, -1);
        let c = R624HL_CODE[4];
        assert_eq!(c[0x19], 0x3C);
        assert_eq!(r624hl_imm32(c, 0x1F), 0x5A8);
        assert_eq!(r624hl_imm32(c, 0x31), 0x5AC);
        assert_eq!(&c[0x73..0x77], &[0x66, 0x8B, 0x50, 0x0C]);
        assert_eq!(&c[0x92..0x96], &[0x24, 0x03, 0x3C, 0x01]);
        assert_eq!(&c[0x9B..0x9E], &[0x66, 0xD1, 0x38]);
        assert_eq!(&c[0xB5..0xB7], &[0x3C, 0x02]);
        assert_eq!(&c[0xBF..0xC1], &[0x01, 0xDB]);
        assert_eq!(R624HL_DIRECT_CALLS[4], &[]);

        #[derive(Clone, Copy, Default)]
        struct Entry {
            d: [u32; 3],
            dur: u16,
            flags: u8,
        }
        let read = |count: u32, entries: &[Entry], idx: i32| -> Option<([u32; 3], i16)> {
            if idx < 0 || idx >= count as i32 {
                return None;
            }
            let e = entries[idx as usize];
            let mut dur = e.dur as i16;
            if e.flags & 3 == 1 {
                dur >>= 1;
            }
            if e.flags & 3 == 2 {
                dur = dur.wrapping_mul(2);
            }
            Some((e.d, dur))
        };
        let entries = [
            Entry {
                d: [11, 22, 33],
                dur: 400,
                flags: 1,
            },
            Entry {
                d: [44, 55, 66],
                dur: 300,
                flags: 2,
            },
            Entry {
                d: [77, 88, 99],
                dur: 301,
                flags: 3,
            },
            Entry {
                d: [1, 2, 3],
                dur: 301,
                flags: 0,
            },
        ];
        assert_eq!(read(4, &entries, 0), Some(([11, 22, 33], 200)));
        assert_eq!(read(4, &entries, 1), Some(([44, 55, 66], 600)));
        assert_eq!(read(4, &entries, 2), Some(([77, 88, 99], 301)));
        assert_eq!(read(4, &entries, 3), Some(([1, 2, 3], 301)));
        assert_eq!(read(4, &entries, 4), None);
        assert_eq!(read(0, &entries, 0), None);
        // A negative i16 duration is halved arithmetically.
        let neg = [Entry {
            d: [0; 3],
            dur: 0x8000,
            flags: 1,
        }];
        assert_eq!(read(1, &neg, 0), Some(([0; 3], -16384)));
    }

    #[test]
    fn r624hl_510400_dialog_descriptor() {
        assert_eq!(R624HL_510400_NAME_VA, 0x0059_E50B);
        assert_eq!(R624HL_510400_NAME, &b"NFS High Stakes\0"[..]);
        assert_eq!(R624HL_510400_FNPTR_VA, 0x0082_5EF8);
        assert_eq!(R624HL_510400_FNPTR_DUMP, [0u32; 7]);
        assert_eq!(R624HL_510400_CALLBACK, 0x0051_0560);
        assert_eq!(R624HL_510400_BUF_BYTES, 0x8F0);
        assert_eq!(R624HL_510400_ENTRY_COUNT, 13);
        assert_eq!(R624HL_510400_MAGIC, 1);
        let c = R624HL_CODE[5];
        assert_eq!(r624hl_imm32(c, 0x12), 0x8F0);
        assert_eq!(r624hl_imm32(c, 0x1D), 0x0059_E50B);
        assert_eq!(r624hl_imm16(c, 0x64), 13);
        assert_eq!(r624hl_imm32(c, 0xAC), 0x0051_0560);
        assert_eq!(r624hl_imm32(c, 0xB9), 0x0082_5EF8);
        assert_eq!(R624HL_DIRECT_CALLS[5], &[(0x29, 0x0054_6C10)][..]);

        let build = |owner: u32| -> Vec<u8> {
            let mut b = vec![0u8; 0x8F0];
            b[..16].copy_from_slice(b"NFS High Stakes\0");
            b[0x40..0x42].copy_from_slice(&1u16.to_le_bytes());
            b[0x44..0x48].copy_from_slice(&owner.to_le_bytes());
            b[0x48..0x4A].copy_from_slice(&13u16.to_le_bytes());
            for i in 0..13usize {
                b[0x4E + 2 * i..0x50 + 2 * i].copy_from_slice(&((i as u16) + 1).to_le_bytes());
            }
            b
        };
        let b = build(0x1234_5678);
        assert_eq!(b.len(), 0x8F0);
        assert_eq!(&b[..16], &b"NFS High Stakes\0"[..]);
        assert_eq!(u16::from_le_bytes([b[0x40], b[0x41]]), 1);
        assert_eq!(
            u32::from_le_bytes([b[0x44], b[0x45], b[0x46], b[0x47]]),
            0x1234_5678
        );
        assert_eq!(u16::from_le_bytes([b[0x48], b[0x49]]), 13);
        for i in 0..13usize {
            let w = u16::from_le_bytes([b[0x4E + 2 * i], b[0x4F + 2 * i]]);
            assert_eq!(w, i as u16 + 1);
            assert_eq!(&b[0x90 + 4 * i..0x94 + 4 * i], &[0, 0, 0, 0]);
        }
        // The captured function pointer at 0x825EF8 is null in 7/7 dumps.
        assert_eq!(R624HL_510400_FNPTR_DUMP[0], 0);
    }

    #[test]
    fn r624hl_529fd0_frame_buffer_descriptor() {
        assert_eq!(R624HL_529FD0_ERROR_VA, 0x0059_EFF5);
        assert_eq!(
            R624HL_529FD0_ERROR,
            &b"initrender - too many frame buffers specified\n\0"[..]
        );
        assert_eq!(R624HL_529FD0_MAX_BUFFERS, 16);
        assert_eq!(R624HL_529FD0_HEAP_VA, 0x005C_3998);
        assert_eq!(R624HL_529FD0_HEAP_DUMP, [0u32; 7]);
        assert_eq!(R624HL_529FD0_NAME_VA, 0x0059_F024);
        assert_eq!(R624HL_529FD0_NAME_FIRST_BYTE_DUMP, [0u8; 7]);
        assert_eq!(R624HL_529FD0_OFF_A2, 0xD8);
        assert_eq!(R624HL_529FD0_OFF_A3, 0xDC);
        assert_eq!(R624HL_529FD0_OFF_A4, 0xE0);
        assert_eq!(R624HL_529FD0_OFF_A5, 0xE4);
        assert_eq!(R624HL_529FD0_SLOT_BASE_OFF, 0x48);
        assert_eq!(R624HL_529FD0_SLOT_STRIDE, 8);
        let c = R624HL_CODE[6];
        assert_eq!(c[0x15], 0x10);
        assert_eq!(r624hl_imm32(c, 0x19), 0x0059_EFF5);
        assert_eq!(r624hl_imm32(c, 0x2D), 0xD8);
        assert_eq!(r624hl_imm32(c, 0x39), 0xDC);
        assert_eq!(r624hl_imm32(c, 0x45), 0xE0);
        assert_eq!(r624hl_imm32(c, 0x4E), 0xE4);
        assert_eq!(c[0x92], 0x48);
        assert_eq!(r624hl_imm32(c, 0x7E), 0x0059_F024);
        assert_eq!(&c[0xC9..0xCB], &[0xC2, 0x14]);
        assert_eq!(
            R624HL_DIRECT_CALLS[6],
            &[
                (0x1D, 0x0040_10E0),
                (0x82, 0x0054_5990),
                (0xB5, 0x0054_4ED0),
            ][..]
        );

        let init = |a2: u32, a3: u32, a4: u32, a5: u32| -> (u32, bool, Vec<(u32, u32)>) {
            let mut error = false;
            if a4 > 16 {
                error = true;
            }
            let mut slots = Vec::new();
            for i in 0..a4 {
                slots.push((0x48 + 8 * i, a3 * 2 * a2));
            }
            (a5, error, slots)
        };
        let (ret, err, slots) = init(2, 3, 3, 0x7777);
        assert_eq!(ret, 0x7777);
        assert!(!err);
        assert_eq!(slots, [(0x48, 12), (0x50, 12), (0x58, 12)]);
        let (_, err, slots) = init(1, 1, 17, 0);
        assert!(err);
        assert_eq!(slots.len(), 17);
        let (_, err, slots) = init(1, 1, 16, 0);
        assert!(!err);
        assert_eq!(slots.len(), 16);
    }

    #[test]
    fn r624hl_53b540_dispatch_row_and_lists() {
        assert_eq!(R624HL_53B540_TABLE_VA, 0x008A_F180);
        assert_eq!(R624HL_53B540_INDEX_PTR_VA, 0x008A_F08C);
        assert_eq!(R624HL_53B540_INDEX_DUMP, [0u32; 7]);
        assert_eq!(R624HL_53B540_ROW_WORDS, 72);
        assert_eq!(R624HL_53B540_MODE_VA, 0x0082_651C);
        assert_eq!(R624HL_53B540_MODE_DUMP, [0u32; 7]);
        assert_eq!(R624HL_53B540_CURRENT_VA, 0x0085_2960);
        assert_eq!(R624HL_53B540_CURRENT_DUMP, [0u32; 7]);
        assert_eq!(R624HL_53B540_PROBE_VA, 0x0082_6568);
        assert_eq!(R624HL_53B540_PROBE_DUMP, [1u32; 7]);
        assert_eq!(R624HL_53B540_PROBE_SHIFT, 16);
        assert_eq!(R624HL_53B540_NONZERO_COUNT_DUMP, [17usize; 7]);
        assert_eq!(R624HL_53B540_ROW12_DUMP, R624HL_53B540_LIST_DUMP[1]);
        assert_eq!(R624HL_53B540_CALLBACK, 0x0053_BE50);
        for d in 0..7 {
            assert_eq!(R624HL_53B540_PROBE_DUMP[d] >> 16, 0);
        }
        assert_eq!(
            R624HL_53B540_ROW_INVARIANT,
            [
                (13, 2),
                (15, 1),
                (16, 0x113),
                (17, 0x66),
                (18, 0x16C),
                (19, 0x74),
                (20, 0x59),
                (21, 0x0E),
                (22, 0x16C),
                (23, 0x66),
                (24, 0x193),
                (25, 0x74),
                (26, 0x27),
                (27, 0x0E),
            ]
        );
        let c = R624HL_CODE[7];
        assert_eq!(r624hl_imm32(c, 0x12), 0x008A_F08C);
        assert_eq!(c[0x23], 5); // shl edx, 5: 72 dwords = 288 bytes
        assert_eq!(r624hl_imm32(c, 0x2A), 0x008A_F180);
        assert_eq!(r624hl_imm32(c, 0x33), 0x0082_651C);
        assert_eq!(c[0x37], 2);
        assert_eq!(r624hl_imm32(c, 0x3B), 0x0082_6568);
        assert_eq!(c[0x41], 0x10);
        assert_eq!(r624hl_imm32(c, 0x57), 0x0085_2960);
        assert_eq!(r624hl_imm32(c, 0x67), 0x0053_BE50);
        assert_eq!(r624hl_imm32(c, 0x6F), 0x008A_F090);

        let run = |mode: u32, v2: u32, current: u32, probe: i32| -> (u32, Vec<&'static str>) {
            if mode == 2 {
                if v2 == current {
                    return (v2, vec![]);
                }
            } else if probe == v2 as i32 {
                return (v2, vec![]);
            }
            if mode == 2 {
                return (v2, vec!["4E5110:8AF090", "4E5110:8AF1B0", "4E5110:8AF2D0"]);
            }
            (v2, vec!["4E5110:8AF090", "4EA5B0"])
        };
        // Captured mode is 0 and current is 0; row 13 is 2, so probe(0) = 0
        // does not match and the single-list branch runs.
        assert_eq!(run(0, 2, 0, 0), (2, vec!["4E5110:8AF090", "4EA5B0"]));
        assert_eq!(run(0, 0, 0, 0), (0, vec![]));
        assert_eq!(run(2, 0, 0, 0), (0, vec![]));
        assert_eq!(
            run(2, 2, 0, 0),
            (2, vec!["4E5110:8AF090", "4E5110:8AF1B0", "4E5110:8AF2D0"])
        );
    }

    #[test]
    fn r624hl_542520_weather_fsh_and_drp_spl() {
        assert_eq!(R624HL_542520_STATE_VA, 0x008B_1BA8);
        assert_eq!(R624HL_542520_STATE_DUMP, [0u32; 7]);
        assert_eq!(R624HL_542520_DRP_VA, 0x008B_1C3C);
        assert_eq!(R624HL_542520_SPL_VA, 0x008B_1C30);
        assert_eq!(R624HL_542520_BUF_DUMP, [0u32; 7]);
        assert_eq!(R624HL_542520_FMT_WEATHER_VA, 0x005A_9D6B);
        assert_eq!(R624HL_542520_FMT_WEATHER, &b"%sweather.fsh\0"[..]);
        assert_eq!(R624HL_542520_FMT_DRP_VA, 0x005A_9D79);
        assert_eq!(R624HL_542520_FMT_DRP, &b"DRP%d\0"[..]);
        assert_eq!(R624HL_542520_FMT_SPL_VA, 0x005A_9D7F);
        assert_eq!(R624HL_542520_FMT_SPL, &b"SPL%d\0"[..]);
        assert_eq!(R624HL_542520_LOADER_ARG, 3);
        assert_eq!(R624HL_542520_BUF_LEN, 32);
        let c = R624HL_CODE[8];
        assert_eq!(r624hl_imm32(c, 0x12), 3);
        assert_eq!(r624hl_imm32(c, 0x1D), 0x005A_9D6B);
        assert_eq!(r624hl_imm32(c, 0x3F), 0x008B_1BA8);
        assert_eq!(r624hl_imm32(c, 0x67), 0x008B_1C3C);
        assert_eq!(r624hl_imm32(c, 0x6C), 0x20);
        assert_eq!(r624hl_imm32(c, 0x9A), 0x008B_1C30);
        assert_eq!(
            R624HL_DIRECT_CALLS[8],
            &[
                (0x16, 0x004F_C9D0),
                (0x28, 0x0054_5E80),
                (0x36, 0x0054_8540),
                (0x59, 0x0054_5E80),
                (0x73, 0x0053_34F0),
                (0x8C, 0x0054_5E80),
                (0xA6, 0x0053_34F0),
                (0xBB, 0x0054_5B30),
            ][..]
        );

        let run = |state: u32, weather_ok: bool, spl_result: u32| -> (u32, Vec<&'static str>) {
            let mut log = vec!["4FC9D0:3", "545E80:weather.fsh", "548540"];
            let mut result = state;
            if state != 0 {
                log.extend_from_slice(&[
                    "545E80:DRP",
                    "5334F0:8B1C3C",
                    "545E80:SPL",
                    "5334F0:8B1C30",
                ]);
                result = spl_result;
            }
            if !weather_ok {
                log.push("545B30");
                return (0, log);
            }
            (result, log)
        };
        assert_eq!(
            run(0, true, 0),
            (0, vec!["4FC9D0:3", "545E80:weather.fsh", "548540"])
        );
        assert_eq!(
            run(0, false, 0),
            (
                0,
                vec!["4FC9D0:3", "545E80:weather.fsh", "548540", "545B30"]
            )
        );
        let (r, log) = run(7, true, 0x99);
        assert_eq!(r, 0x99);
        assert_eq!(log.len(), 7);
        assert_eq!(log[3], "545E80:DRP");
        assert_eq!(log[4], "5334F0:8B1C3C");
        assert_eq!(log[5], "545E80:SPL");
        assert_eq!(log[6], "5334F0:8B1C30");
    }

    #[test]
    fn r624hl_440770_axis_clamp_and_ec_overwrite() {
        assert_eq!(R624HL_440770_RANGE_VA, 0x0059_2AD6);
        assert_eq!(R624HL_440770_RANGE_BITS, [0x3F00_0000; 7]);
        assert_eq!(f32::from_bits(R624HL_440770_RANGE_BITS[0]), 0.5);
        assert_eq!(R624HL_440770_LOW_BITS, 0xC020_0000);
        assert_eq!(f32::from_bits(R624HL_440770_LOW_BITS), -2.5);
        assert_eq!(R624HL_440770_HIGH_BITS, 0x3FA9_78D5);
        assert_eq!(
            f32::from_bits(R624HL_440770_HIGH_BITS).to_bits(),
            R624HL_440770_HIGH_BITS
        );
        assert!((f32::from_bits(R624HL_440770_HIGH_BITS) - 1.324).abs() < 1e-6);
        assert_eq!(R624HL_440770_X_OFF, 0xEC);
        assert_eq!(R624HL_440770_Y_OFF, 0xF0);
        assert_eq!(R624HL_440770_Z_OFF, 0xF4);
        assert_eq!(R624HL_440770_SRC_OFF, [0x90, 0x94, 0x98]);
        assert_eq!(R624HL_440770_PTR_OFF, 4);
        let c = R624HL_CODE[9];
        assert_eq!(r624hl_imm32(c, 0x12), 0xC020_0000);
        assert_eq!(r624hl_imm32(c, 0x1F), 0x3FA9_78D5);
        assert_eq!(r624hl_imm32(c, 0x2C), 0xC020_0000);
        assert_eq!(&c[0x3C..0x3E], &[0xD9, 0xE0]);
        assert_eq!(r624hl_imm32(c, 0x40), 0x0059_2AD6);
        assert_eq!(r624hl_imm32(c, 0xBD), 0xEC);
        assert_eq!(R624HL_DIRECT_CALLS[9], &[(0xC4, 0x0044_06C0)][..]);

        let clamp = |p: [f32; 3], range: f32| -> [f32; 3] {
            let mut out = [
                f32::from_bits(R624HL_440770_LOW_BITS),
                f32::from_bits(R624HL_440770_HIGH_BITS),
                f32::from_bits(R624HL_440770_LOW_BITS),
            ];
            let x = range - p[0];
            if out[0] < x {
                out[0] = x;
            }
            let y = p[1] + range;
            if out[1] > y {
                out[1] = y;
            }
            let z = range - p[2];
            if out[2] < z {
                out[2] = z;
                out[0] = z; // disasm 0xbb stores to [eax+0xec], not +0xf4
            }
            out
        };
        // x clamps to 0.5, y clamps to 0.5, z = -1.5 overwrites offset 0xec.
        assert_eq!(clamp([0.0, 0.0, 2.0], 0.5), [-1.5, 0.5, -1.5]);
        assert_eq!(clamp([0.0, 0.0, 2.0], 0.5)[0], -1.5);
        // z <= -2.5 leaves both 0xec and 0xf4 untouched.
        assert_eq!(
            clamp([0.0, 2.0, 10.0], 0.5),
            [0.5, f32::from_bits(R624HL_440770_HIGH_BITS), -2.5]
        );
        // Lower-bound clamps.
        assert_eq!(clamp([-10.0, -10.0, -10.0], 0.5), [10.5, -9.5, 10.5]);
        assert_eq!(clamp([0.0, 0.0, 0.0], 0.5), [0.5, 0.5, 0.5]);
    }

    #[test]
    fn r624hl_487d70_list_teardown() {
        assert_eq!(R624HL_487D70_HEAD_OFFS, [0xD4, 0xD8, 0xDC, 0xE0]);
        assert_eq!(
            R624HL_487D70_LIST_CALLS,
            [0x0048_7D30, 0x0048_7CB0, 0x0048_7CB0]
        );
        assert_eq!(R624HL_487D70_FREE_CALL, 0x0054_5B30);
        let c = R624HL_CODE[10];
        assert_eq!(c[0x11], 0xD4);
        assert_eq!(c[0x42], 0xD8);
        assert_eq!(c[0x73], 0xDC);
        assert_eq!(c[0xA4], 0xE0);
        assert_eq!(
            R624HL_DIRECT_CALLS[10],
            &[
                (0x2A, 0x0048_7D30),
                (0x5B, 0x0048_7CB0),
                (0x8C, 0x0048_7CB0),
                (0xB4, 0x0054_5B30),
            ][..]
        );

        let teardown = |heads: [Option<usize>; 3],
                        next: &[Option<usize>],
                        slot: Option<usize>|
         -> (
            Vec<(&'static str, usize)>,
            [Option<usize>; 3],
            Option<usize>,
            bool,
        ) {
            let mut log = Vec::new();
            for (list, tag) in [(0usize, "487D30"), (1, "487CB0"), (2, "487CB0")] {
                let mut cur = heads[list];
                while let Some(i) = cur {
                    log.push((tag, i));
                    cur = next[i];
                }
            }
            let mut new_heads = [None; 3];
            let mut free_called = false;
            if slot.is_some() {
                free_called = true;
            }
            new_heads[0] = None;
            new_heads[1] = None;
            new_heads[2] = None;
            (log, new_heads, None, free_called)
        };
        let next = [Some(1), None, Some(3), None, None];
        let (log, heads, slot, free_called) =
            teardown([Some(0), Some(2), Some(4)], &next, Some(0x9000));
        assert_eq!(
            log,
            [
                ("487D30", 0),
                ("487D30", 1),
                ("487CB0", 2),
                ("487CB0", 3),
                ("487CB0", 4)
            ]
        );
        assert_eq!(heads, [None, None, None]);
        assert_eq!(slot, None);
        assert!(free_called);
        let (log, _, _, free_called) = teardown([None, None, None], &next, None);
        assert!(log.is_empty());
        assert!(!free_called);
    }

    #[test]
    fn r624hl_4e8d30_time_rebase_and_clamp() {
        assert_eq!(R624HL_4E8D30_BASE_VA, 0x0082_1530);
        assert_eq!(R624HL_4E8D30_ENABLE_VA, 0x0082_152C);
        assert_eq!(R624HL_4E8D30_MAX_VA, 0x0082_1534);
        assert_eq!(R624HL_4E8D30_ACC_VA, 0x0082_1538);
        assert_eq!(R624HL_4E8D30_SAMPLE_VA, 0x0082_1528);
        assert_eq!(R624HL_4E8D30_STATE_DUMP, [[0u32; 7]; 5]);
        assert_eq!(R624HL_4E8D30_CLAMP, 264);
        let c = R624HL_CODE[11];
        assert_eq!(r624hl_imm32(c, 0x0B), 0x0082_1538);
        assert_eq!(r624hl_imm32(c, 0x1C), 0x0082_1530);
        assert_eq!(r624hl_imm32(c, 0x27), 0x0082_152C);
        assert_eq!(r624hl_imm32(c, 0x36), 0x0082_1528);
        assert_eq!(r624hl_imm32(c, 0x4A), 0x0082_1534);
        assert_eq!(r624hl_imm32(c, 0x8A), 0x108);
        assert_eq!(c[0x72], 3);
        assert_eq!(c[0x9E], 3);
        assert_eq!(
            R624HL_DIRECT_CALLS[11],
            &[(0x0F, 0x0055_6150), (0x3A, 0x0055_63F0)][..]
        );

        fn run(
            t: i32,
            base: &mut i32,
            enable: u32,
            maxv: &mut i32,
            acc: &mut i32,
            sample: i32,
        ) -> i32 {
            let v6 = t;
            let mut v7 = v6.wrapping_sub(*base);
            if enable != 0 {
                let v5 = sample;
                if v5 > *maxv {
                    *maxv = v5;
                    let v0 = *acc / 8;
                    let mut v1 = v5 - v7 + *acc - v0;
                    let v2 = if v1 <= 0 { -v1 } else { v1 };
                    if v2 > 264 {
                        let v3 = *base - v1 / 8;
                        v1 = 0;
                        *base = v3;
                        v7 = v6 - v3;
                    }
                    *acc = v1;
                }
            }
            v7
        }
        // Dump state: enable == 0, base == 0 -> v7 = sub_556150() - 0.
        let (mut base, mut maxv, mut acc) = (0i32, 0i32, 0i32);
        assert_eq!(run(1000, &mut base, 0, &mut maxv, &mut acc, 0), 1000);
        assert_eq!((base, maxv, acc), (0, 0, 0));

        let (mut base, mut maxv, mut acc) = (100, 0, 0);
        assert_eq!(run(1000, &mut base, 1, &mut maxv, &mut acc, 900), 900);
        assert_eq!((base, maxv, acc), (100, 900, 0));

        let (mut base, mut maxv, mut acc) = (0, 0, 0);
        assert_eq!(run(1000, &mut base, 1, &mut maxv, &mut acc, 1400), 1050);
        assert_eq!((base, maxv, acc), (-50, 1400, 0));

        let (mut base, mut maxv, mut acc) = (1000, 0, 0);
        assert_eq!(run(1100, &mut base, 1, &mut maxv, &mut acc, 50), 100);
        assert_eq!((base, maxv, acc), (1000, 50, -50));

        let (mut base, mut maxv, mut acc) = (100, 0, 80);
        assert_eq!(run(1000, &mut base, 1, &mut maxv, &mut acc, 1000), 900);
        assert_eq!((base, maxv, acc), (100, 1000, 170));
    }

    #[test]
    fn r624hl_4ee550_alpha_scaled_rgb555() {
        assert_eq!(R624HL_4EE550_ALPHA_VA, 0x0059_A2DC);
        assert_eq!(R624HL_4EE550_ALPHA_BITS, 0x406F_E000_0000_0000);
        assert_eq!(R624HL_4EE550_ALPHA_BYTES, 255.0f64.to_le_bytes());
        assert_eq!(f64::from_bits(R624HL_4EE550_ALPHA_BITS), 255.0);
        assert_eq!(R624HL_4EE550_ALPHA, 255.0);
        assert_eq!(R624HL_4EE550_COLOR_FLAG, 0x8000);
        assert_eq!(R624HL_4EE550_MAX_BYTE, 255);
        let c = R624HL_CODE[12];
        assert_eq!(c[0x11], 0x80);
        assert_eq!(c[0x37], 0xFF);
        assert_eq!(r624hl_imm32(c, 0x4A), 0x0059_A2DC);
        assert_eq!(r624hl_imm32(c, 0x85), 0xFF);
        assert_eq!(&c[0xB1..0xB4], &[0x80, 0xCC, 0x80]);
        assert_eq!(&c[0xAB..0xAE], &[0xC1, 0xF8, 0x03]);
        assert_eq!(&c[0xBC..0xBF], &[0xC1, 0xE0, 0x05]);
        assert_eq!(
            R624HL_DIRECT_CALLS[12],
            &[(0x7A, 0x0054_6C28), (0xA3, 0x004E_E210)][..]
        );

        let convert = |a1: u32, a2: [u8; 4], lookup: &dyn Fn([i32; 4]) -> [i32; 3]| -> u32 {
            if a1 & 0x8000 == 0 {
                return 0;
            }
            let v12 = a1.wrapping_mul(8) & 0xFF;
            let mut scale = v12 as f32;
            if a2[3] != 0xFF {
                scale = (v12 as f64 / (255.0 - a2[3] as f64)) as f32;
            }
            let mut v8 = (a2[2] as f64 * scale as f64) as i32;
            if v8 > 255 {
                v8 = 255;
            }
            let out = lookup([a2[0] as i32, a2[1] as i32, v8, a2[3] as i32]);
            let v5 = ((out[0] >> 3) << 10) | 0x8000;
            (v5 | ((out[1] >> 3) << 5) | (out[2] >> 3)) as u32
        };
        let lookup = |rgba: [i32; 4]| -> [i32; 3] {
            assert_eq!(rgba[3], 255);
            [80, 160, 240]
        };
        // 8 * 0x8123 & 0xFF = 24; 30 * 24 = 720 -> clamped to 255.
        assert_eq!(convert(0x8123, [10, 20, 30, 255], &lookup), 0xAA9E);
        // The 0x8000 bit is the early-out gate.
        assert_eq!(convert(0x7FFF, [10, 20, 30, 255], &lookup), 0);
        // Alpha 200: scale = 24 / 55, 30 * 0.43636364 = 13.09 -> 13.
        let lookup_alpha = |rgba: [i32; 4]| -> [i32; 3] {
            assert_eq!(rgba[3], 200);
            assert_eq!(rgba[2], 13);
            [80, 160, 240]
        };
        assert_eq!(convert(0x8123, [10, 20, 30, 200], &lookup_alpha), 0xAA9E);
        // Scale zero for a1 == 0x8000.
        let lookup_zero = |rgba: [i32; 4]| -> [i32; 3] {
            assert_eq!(rgba[2], 0);
            [255, 255, 255]
        };
        assert_eq!(convert(0x8000, [10, 20, 30, 255], &lookup_zero), 0xFFFF);
    }

    #[test]
    fn r624hl_509220_racer_a18_release_and_clear() {
        assert_eq!(R624HL_509220_ARR_VA, 0x0066_1A88);
        assert_eq!(R624HL_509220_CNT_VA, 0x0066_1A60);
        assert_eq!(R624HL_509220_CNT_DUMP, [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(
            R624HL_509220_ARR_FIRST_DUMP,
            [
                0x0066_1D98,
                0x0066_1D98,
                0x0066_1D98,
                0x0066_1D98,
                0x0066_1D98,
                0,
                0x0066_1D98
            ]
        );
        assert_eq!(R624HL_509220_CUR_INDEX_VA, 0x007C_4D24);
        assert_eq!(R624HL_509220_CUR_INDEX_DUMP, [0u32; 7]);
        assert_eq!(R624HL_509220_CUR_MODE_VA, 0x007C_3C00);
        assert_eq!(R624HL_509220_CUR_MODE_DUMP, [0u32; 7]);
        assert_eq!(R624HL_509220_SHARED_VA, 0x0082_8F54);
        assert_eq!(R624HL_509220_SHARED_DUMP, [0u32; 7]);
        assert_eq!(R624HL_509220_A18_OFF, 0xA18);
        assert_eq!(R624HL_509220_A1C_OFF, 0xA1C);
        assert_eq!(R624HL_509220_RACER0_A1C_DUMP, [0u32; 7]);
        let c = R624HL_CODE[13];
        assert_eq!(r624hl_imm32(c, 0x12), 0xA18);
        assert_eq!(r624hl_imm32(c, 0x1B), 0x007C_4D24);
        assert_eq!(r624hl_imm32(c, 0x25), 0x0066_1A88);
        assert_eq!(r624hl_imm32(c, 0x2D), 0x007C_3C00);
        assert_eq!(c[0x31], 1);
        assert_eq!(r624hl_imm32(c, 0x36), 0x0082_8F54);
        assert_eq!(r624hl_imm32(c, 0x52), 0xA1C);
        assert_eq!(r624hl_imm32(c, 0x94), 0x0066_1A60);
        assert_eq!(r624hl_imm32(c, 0xA0), 0x0066_1A88);
        assert_eq!(r624hl_imm32(c, 0xBB), 0xA18);
        assert_eq!(
            R624HL_DIRECT_CALLS[13],
            &[
                (0x42, 0x004E_FE50),
                (0x62, 0x004E_FE50),
                (0x7F, 0x004E_FE50),
            ][..]
        );

        let release = |a1_idx: usize,
                       racers: &mut Vec<(u32, u32)>,
                       cur: usize,
                       mode: u32,
                       shared: &mut u32,
                       a2: u32,
                       a1_addr: u32|
         -> (u32, Vec<(u32, u32)>) {
            let mut log = Vec::new();
            let v5 = racers[a1_idx].0;
            if a1_idx == cur && mode == 1 && *shared != 0 {
                log.push((*shared, a2));
                *shared = 0;
            }
            if racers[a1_idx].1 != 0 {
                log.push((racers[a1_idx].1, a2));
                racers[a1_idx].1 = 0;
            }
            if v5 != 0 {
                log.push((v5, a2));
                for i in 0..racers.len() {
                    if racers[i].0 == v5 {
                        racers[i].0 = 0;
                    }
                }
                return (racers.len() as u32, log);
            }
            (a1_addr, log)
        };

        // Six captures have count 8 and a non-zero racer[0].a18; dialog has
        // count 0 and a null array, so no racer can be addressed there.
        let mut observed = 0usize;
        for d in 0..7 {
            if R624HL_509220_CNT_DUMP[d] == 0 {
                assert_eq!(R624HL_509220_ARR_FIRST_DUMP[d], 0);
                continue;
            }
            observed += 1;
            let v5 = R624HL_509220_RACER0_A18_DUMP[d];
            assert_ne!(v5, 0);
            assert_eq!(R624HL_509220_RACER0_A1C_DUMP[d], 0);
            let mut racers: Vec<(u32, u32)> = (0..8)
                .map(|i| {
                    if i == 0 {
                        (v5, 0)
                    } else {
                        (v5 + 0x100 + i as u32, 0)
                    }
                })
                .collect();
            let mut shared = 0u32;
            let (ret, log) = release(0, &mut racers, 0, 0, &mut shared, 0xAAAA, 0x0066_1D98);
            assert_eq!(ret, 8);
            assert_eq!(racers[0].0, 0);
            assert!(racers[1..].iter().all(|&(a18, _)| a18 != 0));
            assert_eq!(log, [(v5, 0xAAAA)]);
        }
        assert_eq!(observed, 6);

        // Shared global + a1c release path, only when mode == 1 and a1 is current.
        let mut racers = vec![(0x1111u32, 0x2222u32), (0x3333, 0)];
        let mut shared = 0x4444u32;
        let (ret, log) = release(0, &mut racers, 0, 1, &mut shared, 0x55, 0x1000);
        assert_eq!(ret, 2);
        assert_eq!(shared, 0);
        assert_eq!(racers[0], (0, 0));
        assert_eq!(racers[1], (0x3333, 0));
        assert_eq!(log, [(0x4444, 0x55), (0x2222, 0x55), (0x1111, 0x55)]);

        // v5 == 0: no loop, returns a1 itself.
        let mut racers = vec![(0u32, 0u32)];
        let mut shared = 0u32;
        let (ret, log) = release(0, &mut racers, 0, 0, &mut shared, 0x77, 0x8888);
        assert_eq!(ret, 0x8888);
        assert!(log.is_empty());
    }
}
