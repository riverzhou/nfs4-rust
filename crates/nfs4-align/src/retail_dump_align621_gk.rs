//! Round 621 Batch GK -- dump-numeric alignment of 14 functions (111-114 B).
//!
//! Evidence: every code byte, direct `call rel32` target, indirect call site and
//! immediate below comes from the seven sparse read-only dumps (`pairfinal`,
//! `gstatecheck`, `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`)
//! read through `tools/research/dump_align_kit.py` (ranges sidecars; never indexed
//! by VA). All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! The dump globals/tables quoted in the tests were read through the same kit.

#![allow(dead_code)]

pub const R621GK_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R621GK_NAMES: [&str; 14] = [
    "sub_549EE8",
    "sub_54CEF0",
    "sub_576CB0",
    "sub_43ED10",
    "sub_463C10",
    "sub_48E500",
    "sub_5189F0",
    "sub_4B2CE0",
    "sub_4C33C0",
    "sub_4FABF0",
    "sub_56AC40",
    "sub_444220",
    "sub_4B7D70",
    "sub_4E0550",
];

pub const R621GK_EAS: [u32; 14] = [
    0x00549EE8, 0x0054CEF0, 0x00576CB0, 0x0043ED10, 0x00463C10, 0x0048E500, 0x005189F0, 0x004B2CE0,
    0x004C33C0, 0x004FABF0, 0x0056AC40, 0x00444220, 0x004B7D70, 0x004E0550,
];

pub const R621GK_SIZES: [u16; 14] = [
    111, 111, 111, 112, 112, 112, 112, 113, 113, 113, 113, 114, 114, 114,
];

pub const R621GK_CODE_SHA256: [&str; 14] = [
    "efccdfd4baaa2ab4fd784743219c70f93d7e226ab6636f157130e2b05cb18144",
    "0c26682d14520fe1e3b911a81089507c855546b2e9549fe95c797c58e8d044fc",
    "266d854c8e49eb5456fb2e037bcf274f17bb3bf9fee2781f4416aa452b9bdeab",
    "203e15921daa4b86659326b5d7953a79ca3ff6161daf727464e566f9e81afd89",
    "69ad8be434fecc7b5079b9450209e4d57aea9c880a28820bc3f3c03aa0121e1a",
    "502c86d81531d16a8c9640657f759b536a6dc2b0db92c3a4dab3ac4653d4a949",
    "e16cdee7fa16552238620c250ecbca8b73b1a4d054792a847c6a31d81475cc01",
    "d98e79052f2c98bde78357c4ea8d1260ff97ae18e11b79a0aaecd1f67f326c44",
    "4a0dd0cfe6400c4118865a5a525bef8953452a21c440e18de99cc6cf91350c82",
    "37d42861577323f4397611b1491d43ee08f8b06ad037aa36ff446c715f4aef01",
    "0a62d3f8ad975e3f51c26af035d1531788b68367f7dda29013464328aeb65c7e",
    "a4ef8d7d592f2ec25799038df9d934d34b69b6316fdffd91c33ba002d48ee9fa",
    "b240bb93c9c8fbe434917965f3653d00361c91e503dfadf388aab77d4abef241",
    "12c7d699da8e45ea3bb10c5508896abb969309d5cc97d283633557c3a32bfff8",
];

pub const R621GK_CODE_FNV64: [u64; 14] = [
    0x5DA0546EFA1330D3,
    0x4F521A35E1C30069,
    0x7095B3D857FD5788,
    0x2EBCF4CB2BD29AAE,
    0x6237FD5D55EDC6AA,
    0xB8DC57997B437748,
    0xC441E1F5B3E56A21,
    0x072997CF1B6FD311,
    0xF9C40528BE97D829,
    0xD96EC9DFE40285A2,
    0xA607803FD9104AE4,
    0x30C56C74875CE10B,
    0x2FE289283E72CE69,
    0xA6D4FF5A675AD327,
];

pub const R621GK_CODE: [&[u8]; 14] = [
    &[
        0x53, 0x51, 0x83, 0xEC, 0x10, 0x89, 0xC3, 0x8B, 0x42, 0x08, 0x89, 0x44, 0x24, 0x04, 0x8D,
        0x42, 0x0C, 0x89, 0x44, 0x24, 0x0C, 0x0F, 0xBE, 0x4B, 0x17, 0x8D, 0x04, 0x8D, 0x00, 0x00,
        0x00, 0x00, 0x29, 0xC8, 0xC1, 0xE0, 0x02, 0x29, 0xC8, 0xC1, 0xE0, 0x02, 0x8B, 0x0B, 0x01,
        0xC1, 0x8B, 0x41, 0x04, 0x89, 0x02, 0x8B, 0x44, 0x24, 0x04, 0x01, 0x41, 0x1C, 0x8B, 0x41,
        0x20, 0xFF, 0x41, 0x20, 0x8B, 0x43, 0x0C, 0x89, 0xE2, 0xE8, 0xA6, 0xC1, 0x01, 0x00, 0x89,
        0x41, 0x0C, 0x83, 0x79, 0x08, 0x00, 0x7C, 0x0B, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x83, 0xC4,
        0x10, 0x59, 0x5B, 0xC3, 0x8B, 0x41, 0x0C, 0x89, 0x41, 0x08, 0xB8, 0x01, 0x00, 0x00, 0x00,
        0x83, 0xC4, 0x10, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x57, 0x89, 0xC6, 0x83, 0xE6, 0x3F, 0x69, 0xF6, 0x7E, 0x48, 0x06,
        0x00, 0xC1, 0xF8, 0x06, 0x89, 0xC3, 0x8D, 0x88, 0x00, 0x01, 0x00, 0x00, 0xC0, 0xE5, 0x07,
        0x19, 0xD2, 0x00, 0xED, 0x19, 0xC9, 0x31, 0xC8, 0x25, 0xFF, 0x00, 0x00, 0x00, 0x29, 0xC8,
        0x8B, 0x04, 0x85, 0x84, 0x68, 0x5C, 0x00, 0x31, 0xD0, 0x29, 0xD0, 0x89, 0xC7, 0x89, 0xD8,
        0xC0, 0xE4, 0x07, 0x19, 0xD2, 0x00, 0xE4, 0x19, 0xC9, 0x31, 0xC8, 0x25, 0xFF, 0x00, 0x00,
        0x00, 0x29, 0xC8, 0x8B, 0x04, 0x85, 0x84, 0x68, 0x5C, 0x00, 0x31, 0xD0, 0x29, 0xD0, 0xF7,
        0xD8, 0xC1, 0xF8, 0x02, 0xC1, 0xFE, 0x09, 0x0F, 0xAF, 0xC6, 0xC1, 0xF8, 0x15, 0x01, 0xF8,
        0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x56, 0x57, 0x55, 0x83, 0xEC, 0x08, 0x89, 0xC6, 0x89, 0xDF, 0x89, 0xCB, 0x83, 0xC0, 0x12,
        0x8B, 0x4C, 0x24, 0x18, 0x89, 0x44, 0x24, 0x04, 0x85, 0xC9, 0x75, 0x1F, 0xC6, 0x46, 0x0E,
        0xFC, 0x8B, 0x54, 0x24, 0x04, 0xC6, 0x46, 0x0C, 0xFE, 0x89, 0xF8, 0x88, 0x5E, 0x0D, 0xE8,
        0x7F, 0x19, 0xFD, 0xFF, 0x83, 0xC4, 0x08, 0x5D, 0x5F, 0x5E, 0xC2, 0x04, 0x00, 0x8D, 0x4A,
        0x54, 0x89, 0xC8, 0xE8, 0x1C, 0x79, 0xFF, 0xFF, 0x8B, 0x6A, 0x2C, 0x89, 0x2C, 0x24, 0x45,
        0x89, 0x6A, 0x2C, 0x8B, 0x14, 0x24, 0x89, 0x56, 0x04, 0x89, 0xC2, 0x89, 0xC8, 0xE8, 0x23,
        0x79, 0xFF, 0xFF, 0x8A, 0x56, 0x04, 0xC7, 0x46, 0x08, 0xFF, 0xFF, 0xFF, 0xFF, 0x80, 0xE2,
        0x7F, 0x88, 0x56, 0x0E, 0xEB, 0xB0,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x15, 0xD4, 0x1D,
        0x68, 0x00, 0x85, 0xD2, 0x74, 0x55, 0x8B, 0x8A, 0x9C, 0x02, 0x00, 0x00, 0x89, 0xD0, 0x85,
        0xC9, 0x74, 0x08, 0x8B, 0x45, 0xF8, 0x89, 0x48, 0x08, 0xEB, 0x0C, 0x8B, 0x45, 0xF8, 0x8B,
        0x50, 0x04, 0x8B, 0x45, 0xF8, 0x89, 0x50, 0x08, 0x83, 0x3D, 0xF8, 0x4C, 0x7C, 0x00, 0x00,
        0x74, 0x09, 0xC7, 0x45, 0xFC, 0x00, 0x00, 0x20, 0x41, 0xEB, 0x07, 0xC7, 0x45, 0xFC, 0x00,
        0x00, 0x00, 0x41, 0xD9, 0x45, 0xFC, 0xA1, 0xD4, 0x1D, 0x68, 0x00, 0x83, 0xEC, 0x04, 0x8D,
        0x90, 0x7C, 0x02, 0x00, 0x00, 0xD9, 0x1C, 0x24, 0x8B, 0x45, 0xF8, 0xE8, 0x26, 0xFF, 0xFF,
        0xFF, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xA1, 0x08, 0x21, 0x68, 0x00, 0x83,
        0x78, 0x58, 0x01, 0x75, 0x26, 0x8B, 0x45, 0xF8, 0x66, 0xC7, 0x40, 0x26, 0x00, 0x00, 0x8B,
        0x45, 0xF8, 0x66, 0xC7, 0x40, 0x28, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0x66, 0xC7, 0x40, 0x2A,
        0x80, 0x02, 0x8B, 0x45, 0xF8, 0x66, 0xC7, 0x40, 0x2C, 0xE0, 0x01, 0xEB, 0x30, 0x8B, 0x45,
        0xF8, 0x66, 0xC7, 0x40, 0x26, 0x32, 0x00, 0x8B, 0x45, 0xF8, 0x66, 0xC7, 0x40, 0x28, 0x00,
        0x00, 0x8B, 0x45, 0xF8, 0x66, 0xC7, 0x40, 0x2A, 0x01, 0x00, 0x8B, 0x45, 0xF8, 0x66, 0xC7,
        0x40, 0x2C, 0x01, 0x00, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45,
        0xFC, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x31, 0xD2, 0x89,
        0x55, 0xFC, 0xEB, 0x06, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xC1, 0xE0,
        0x04, 0x83, 0xB8, 0x94, 0x66, 0x5B, 0x00, 0x00, 0x74, 0x3F, 0x8B, 0x55, 0xFC, 0xC1, 0xE2,
        0x04, 0x8B, 0x92, 0x98, 0x66, 0x5B, 0x00, 0x8B, 0x45, 0xF4, 0xE8, 0x44, 0x90, 0x0B, 0x00,
        0x85, 0xC0, 0x75, 0xD3, 0x8B, 0x45, 0xFC, 0xC1, 0xE0, 0x04, 0x8B, 0x80, 0x94, 0x66, 0x5B,
        0x00, 0x3B, 0x45, 0xF8, 0x74, 0x0F, 0x8B, 0x45, 0xFC, 0xC1, 0xE0, 0x04, 0x83, 0xB8, 0x94,
        0x66, 0x5B, 0x00, 0x01, 0x75, 0xB3, 0x8B, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3, 0xB8, 0xFF,
        0xFF, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0xC8, 0x00, 0x00, 0x00, 0x81, 0xED, 0x82,
        0x00, 0x00, 0x00, 0x89, 0x45, 0x7E, 0x31, 0xD2, 0x89, 0x55, 0x7A, 0xBB, 0xC0, 0x00, 0x00,
        0x00, 0x8D, 0x45, 0xBA, 0xE8, 0xF9, 0xE1, 0x02, 0x00, 0x83, 0x3D, 0x88, 0x36, 0x85, 0x00,
        0x00, 0x74, 0x35, 0x8D, 0x45, 0xBA, 0x50, 0x8B, 0x45, 0x7E, 0x8B, 0x58, 0x04, 0x53, 0xFF,
        0x15, 0x80, 0x5F, 0x82, 0x00, 0x83, 0xC4, 0x08, 0x89, 0x45, 0x7A, 0x8B, 0x45, 0x7E, 0x8B,
        0x40, 0x04, 0x89, 0x45, 0xBA, 0x8B, 0x45, 0x7E, 0x83, 0x78, 0x54, 0x00, 0x74, 0x0C, 0x8B,
        0x45, 0x7A, 0x8D, 0x55, 0xBA, 0x8B, 0x4D, 0x7E, 0xFF, 0x51, 0x54, 0x8D, 0xA5, 0x82, 0x00,
        0x00, 0x00, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x89, 0x5D, 0xF8,
        0x8B, 0x45, 0xF0, 0xF6, 0x40, 0x0B, 0x80, 0x75, 0x55, 0x8B, 0x45, 0xF0, 0x66, 0xFF, 0x48,
        0x5C, 0x8B, 0x45, 0xF0, 0x8B, 0x40, 0x5A, 0xC1, 0xF8, 0x10, 0x85, 0xC0, 0x7D, 0x09, 0x8B,
        0x45, 0xF0, 0x66, 0xC7, 0x40, 0x5C, 0x00, 0x00, 0x8B, 0x45, 0xF0, 0x66, 0x8B, 0x50, 0x5C,
        0x8B, 0x45, 0xF0, 0x66, 0x3B, 0x50, 0x5E, 0x7D, 0x0E, 0x8B, 0x45, 0xF0, 0x66, 0x8B, 0x50,
        0x5C, 0x8B, 0x45, 0xF0, 0x66, 0x89, 0x50, 0x5E, 0x83, 0x7D, 0xF8, 0x00, 0x75, 0x08, 0x8B,
        0x45, 0xF0, 0xE8, 0x7F, 0xFE, 0xFF, 0xFF, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xFC, 0x8B, 0x45,
        0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x15,
        0xBC, 0x9F, 0x68, 0x00, 0x8B, 0x45, 0xFC, 0x89, 0x50, 0x14, 0x8B, 0x45, 0xFC, 0xC7, 0x40,
        0x20, 0x01, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x14, 0xE8, 0xC2, 0xF4, 0xFA,
        0xFF, 0x8B, 0x7D, 0xFC, 0x89, 0xC6, 0x8D, 0x7F, 0x58, 0xA5, 0xA5, 0xA5, 0x8B, 0x45, 0xFC,
        0xC7, 0x40, 0x64, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xB9, 0x07, 0x00, 0x00, 0x00,
        0xC7, 0x40, 0x24, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xBE, 0x68, 0xA2, 0x5B, 0x00,
        0x8D, 0x78, 0x3C, 0xF3, 0xA5, 0x8B, 0x45, 0xFC, 0xC7, 0x40, 0x18, 0x00, 0x00, 0x00, 0x00,
        0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xEC, 0x89, 0x55, 0xF0, 0x89, 0x5D,
        0xF4, 0x89, 0x4D, 0xF8, 0x8B, 0x45, 0xF8, 0x50, 0x8B, 0x45, 0xF4, 0x50, 0x6A, 0x00, 0x6A,
        0x00, 0x8B, 0x45, 0xF0, 0x50, 0x8B, 0x45, 0xEC, 0x50, 0x2E, 0xFF, 0x15, 0x9C, 0xF4, 0x58,
        0x00, 0x85, 0xC0, 0x75, 0x38, 0x8B, 0x75, 0xF4, 0xB2, 0x2F, 0x8A, 0x06, 0x3A, 0xC2, 0x74,
        0x12, 0x3C, 0x00, 0x74, 0x0C, 0x46, 0x8A, 0x06, 0x3A, 0xC2, 0x74, 0x07, 0x46, 0x3C, 0x00,
        0x75, 0xEA, 0x2B, 0xF6, 0x89, 0x75, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x74, 0x08, 0x8B, 0x45,
        0xFC, 0xC6, 0x00, 0x5C, 0xEB, 0xD2, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5E,
        0xC3, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5E, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x81, 0xEC, 0x40, 0x01, 0x00, 0x00, 0x89, 0xC3, 0xB2, 0x2A, 0x89,
        0xC6, 0x8A, 0x06, 0x3A, 0xC2, 0x74, 0x12, 0x3C, 0x00, 0x74, 0x0C, 0x46, 0x8A, 0x06, 0x3A,
        0xC2, 0x74, 0x07, 0x46, 0x3C, 0x00, 0x75, 0xEA, 0x2B, 0xF6, 0x85, 0xF6, 0x75, 0x20, 0xB2,
        0x3F, 0x89, 0xDE, 0x8A, 0x06, 0x3A, 0xC2, 0x74, 0x12, 0x3C, 0x00, 0x74, 0x0C, 0x46, 0x8A,
        0x06, 0x3A, 0xC2, 0x74, 0x07, 0x46, 0x3C, 0x00, 0x75, 0xEA, 0x2B, 0xF6, 0x85, 0xF6, 0x74,
        0x07, 0xB8, 0xFF, 0xFF, 0xFF, 0xFF, 0xEB, 0x13, 0x89, 0xE0, 0x50, 0x53, 0x2E, 0xFF, 0x15,
        0x04, 0xF5, 0x58, 0x00, 0x83, 0xF8, 0xFF, 0x74, 0x03, 0x8B, 0x04, 0x24, 0x81, 0xC4, 0x40,
        0x01, 0x00, 0x00, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0xE8, 0x15, 0x31, 0x0B, 0x00, 0x83, 0x3D, 0x1C, 0x58,
        0x82, 0x00, 0x00, 0x75, 0x55, 0xE8, 0x57, 0x49, 0x0C, 0x00, 0xE8, 0x02, 0x31, 0x0B, 0x00,
        0x83, 0x3D, 0x1C, 0x58, 0x82, 0x00, 0x00, 0x75, 0x42, 0xE8, 0x34, 0x11, 0x00, 0x00, 0xE8,
        0xEF, 0x30, 0x0B, 0x00, 0x83, 0x3D, 0x1C, 0x58, 0x82, 0x00, 0x00, 0x75, 0x2F, 0xE8, 0x51,
        0x16, 0x00, 0x00, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x75, 0x21, 0xE8, 0xD3, 0x30,
        0x0B, 0x00, 0x83, 0x3D, 0x1C, 0x58, 0x82, 0x00, 0x00, 0x75, 0x13, 0xE8, 0x25, 0xAD, 0x00,
        0x00, 0xE8, 0xC0, 0x30, 0x0B, 0x00, 0xA1, 0x1C, 0x58, 0x82, 0x00, 0x85, 0xC0, 0x74, 0x05,
        0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xA1, 0x54, 0x6D, 0x9E, 0x00,
        0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x55, 0xF8, 0x3B, 0x82, 0xDC, 0x00, 0x00, 0x00,
        0x74, 0x35, 0x8B, 0x45, 0xF8, 0x8B, 0x80, 0xD4, 0x00, 0x00, 0x00, 0x83, 0xE8, 0x10, 0x85,
        0xC0, 0x7D, 0x04, 0x31, 0xC0, 0xEB, 0x0C, 0x3D, 0xFF, 0x00, 0x00, 0x00, 0x7E, 0x05, 0xB8,
        0xFF, 0x00, 0x00, 0x00, 0x8B, 0x55, 0xF8, 0x89, 0x82, 0xD4, 0x00, 0x00, 0x00, 0x8B, 0x45,
        0xFC, 0x8B, 0x55, 0xF8, 0x89, 0x82, 0xDC, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0x83, 0xB8,
        0xD4, 0x00, 0x00, 0x00, 0x00, 0x75, 0x0A, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D,
        0x5A, 0xC3, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0xC7, 0x45,
        0xFC, 0x0E, 0x00, 0x00, 0x00, 0x31, 0xC9, 0x89, 0x4D, 0xF8, 0xEB, 0x06, 0x8B, 0x45, 0xF8,
        0xFF, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x3B, 0x45, 0xFC, 0x7D, 0x42, 0x8B, 0x55, 0xF8, 0x8B,
        0x14, 0xD5, 0xA4, 0xC9, 0x5B, 0x00, 0x8B, 0x4D, 0xF4, 0x89, 0xC8, 0xC1, 0xE0, 0x04, 0x01,
        0xC8, 0xC1, 0xE0, 0x03, 0x05, 0x88, 0x3E, 0x7C, 0x00, 0x83, 0xC0, 0x04, 0xE8, 0x33, 0xBE,
        0x06, 0x00, 0x85, 0xC0, 0x74, 0xCA, 0x8B, 0x4D, 0xF8, 0x8B, 0x55, 0xF4, 0x8B, 0x45, 0xF0,
        0xFF, 0x14, 0xCD, 0xA8, 0xC9, 0x5B, 0x00, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D,
        0x59, 0xC3, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x59, 0xC3,
    ],
];

pub const R621GK_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[(0x45, 0x005660D8)],
    &[],
    &[(0x2C, 0x00548660), (0x3F, 0x0056E610), (0x58, 0x0056E630)],
    &[(0x65, 0x0043ECA0)],
    &[],
    &[(0x37, 0x00547580)],
    &[(0x22, 0x00546C10)],
    &[(0x5C, 0x004B2BC0)],
    &[(0x29, 0x004728B0)],
    &[],
    &[],
    &[
        (0x06, 0x004F7340),
        (0x14, 0x00508B90),
        (0x19, 0x004F7340),
        (0x27, 0x00445380),
        (0x2C, 0x004F7340),
        (0x3A, 0x004458B0),
        (0x48, 0x004F7340),
        (0x56, 0x0044EFA0),
        (0x5B, 0x004F7340),
    ],
    &[],
    &[(0x48, 0x0054C3D0)],
];

// ---- sub_549EE8: select 44-byte record by signed byte a1+0x17; bump rec +0x1C/+0x20; timestamp 5660D8 ----
pub const R621GK_549EE8_RECORD_STRIDE: u32 = 44;
pub const R621GK_549EE8_INDEX_OFF: u32 = 0x17;
pub const R621GK_549EE8_TABLE_PTR_OFF: u32 = 0x0C;
pub const R621GK_549EE8_RECORD_COPY_FIELD_OFF: u32 = 4;
pub const R621GK_549EE8_RECORD_ACCUM_OFF: u32 = 0x1C;
pub const R621GK_549EE8_RECORD_COUNT_OFF: u32 = 0x20;
pub const R621GK_549EE8_RECORD_TS_OFF: u32 = 0x0C;
pub const R621GK_549EE8_RECORD_FIRST_TS_OFF: u32 = 8;
pub const R621GK_549EE8_ARG2_ACCUM_OFF: u32 = 8;
pub const R621GK_549EE8_ARG2_OUT_TAIL_OFF: u32 = 0x0C;
pub const R621GK_549EE8_RET: u32 = 1;

// ---- sub_54CEF0: fixed-point cosine from 257-entry dump sine table at 0x5C6884 ----
pub const R621GK_54CEF0_TABLE_VA: u32 = 0x005C_6884;
pub const R621GK_54CEF0_TABLE_LEN: usize = 257;
pub const R621GK_54CEF0_IMUL: u32 = 0x0006_487E; // 411774
pub const R621GK_54CEF0_TABLE: [u32; 257] = [
    0, 402, 804, 1206, 1608, 2010, 2412, 2814, 3215, 3617, 4018, 4420, 4821, 5222, 5622, 6023,
    6423, 6823, 7223, 7623, 8022, 8421, 8819, 9218, 9616, 10013, 10410, 10807, 11204, 11600, 11995,
    12390, 12785, 13179, 13573, 13966, 14359, 14751, 15142, 15533, 15923, 16313, 16702, 17091,
    17479, 17866, 18253, 18638, 19024, 19408, 19792, 20175, 20557, 20938, 21319, 21699, 22078,
    22456, 22833, 23210, 23586, 23960, 24334, 24707, 25079, 25450, 25820, 26189, 26557, 26925,
    27291, 27656, 28020, 28383, 28745, 29105, 29465, 29824, 30181, 30538, 30893, 31247, 31600,
    31952, 32302, 32651, 32999, 33346, 33692, 34036, 34379, 34721, 35061, 35400, 35738, 36074,
    36409, 36743, 37075, 37406, 37736, 38064, 38390, 38716, 39039, 39361, 39682, 40002, 40319,
    40636, 40950, 41263, 41575, 41885, 42194, 42501, 42806, 43110, 43412, 43712, 44011, 44308,
    44603, 44897, 45189, 45480, 45768, 46055, 46340, 46624, 46906, 47186, 47464, 47740, 48015,
    48288, 48558, 48828, 49095, 49360, 49624, 49886, 50145, 50403, 50659, 50914, 51166, 51416,
    51665, 51911, 52155, 52398, 52639, 52877, 53114, 53348, 53581, 53811, 54040, 54266, 54491,
    54713, 54933, 55152, 55368, 55582, 55794, 56004, 56212, 56417, 56621, 56822, 57022, 57219,
    57414, 57606, 57797, 57986, 58172, 58356, 58538, 58718, 58895, 59070, 59243, 59414, 59583,
    59749, 59913, 60075, 60235, 60392, 60547, 60700, 60850, 60998, 61144, 61288, 61429, 61568,
    61705, 61839, 61971, 62100, 62228, 62353, 62475, 62596, 62714, 62829, 62942, 63053, 63162,
    63268, 63371, 63473, 63571, 63668, 63762, 63854, 63943, 64030, 64114, 64197, 64276, 64353,
    64428, 64501, 64571, 64638, 64703, 64766, 64826, 64884, 64939, 64992, 65043, 65091, 65136,
    65179, 65220, 65258, 65294, 65327, 65358, 65386, 65412, 65436, 65457, 65475, 65491, 65505,
    65516, 65524, 65531, 65534, 65536,
];

// ---- sub_576CB0: packet header: tag 0xFE, op a3, flags 0xFC or (seq&0x7F); seq++ from a2+0x2C ----
pub const R621GK_576CB0_SEQ_OFF: u32 = 4;
pub const R621GK_576CB0_MINUS1_OFF: u32 = 8;
pub const R621GK_576CB0_TAG_OFF: u32 = 0x0C;
pub const R621GK_576CB0_OP_OFF: u32 = 0x0D;
pub const R621GK_576CB0_FLAGS_OFF: u32 = 0x0E;
pub const R621GK_576CB0_PAYLOAD_OFF: u32 = 0x12;
pub const R621GK_576CB0_TAG_FE: u8 = 0xFE;
pub const R621GK_576CB0_FLAGS_FC: u8 = 0xFC;
pub const R621GK_576CB0_SEQ_MASK: u8 = 0x7F;
pub const R621GK_576CB0_CTX_OFF: u32 = 0x54;
pub const R621GK_576CB0_CTX_COUNTER_OFF: u32 = 0x2C;

// ---- sub_43ED10: target 0x681DD4; copy [obj+0x29C] or [result+4] to result+8; scale 10/8 ----
pub const R621GK_43ED10_GLOBAL_VA: u32 = 0x0068_1DD4;
pub const R621GK_43ED10_GLOBAL: [u32; 7] = [0; 7];
pub const R621GK_43ED10_FLAG_VA: u32 = 0x007C_4CF8;
pub const R621GK_43ED10_FLAG: [u32; 7] = [0; 7];
pub const R621GK_43ED10_TARGET_FIELD: u32 = 0x29C;
pub const R621GK_43ED10_FALLBACK_OFF: u32 = 4;
pub const R621GK_43ED10_OUT_OFF: u32 = 8;
pub const R621GK_43ED10_CTX_OFF: u32 = 0x27C;
pub const R621GK_43ED10_F32_10_BITS: u32 = 0x4120_0000;
pub const R621GK_43ED10_F32_8_BITS: u32 = 0x4100_0000;

// ---- sub_463C10: dword[0x682108]+0x58 == 1 -> (0,0,640,480) else (50,0,1,1) ----
pub const R621GK_463C10_GLOBAL_VA: u32 = 0x0068_2108;
pub const R621GK_463C10_GLOBAL: [u32; 7] = [0; 7];
pub const R621GK_463C10_STATE_OFF: u32 = 0x58;
pub const R621GK_463C10_WORD_OFFS: [u32; 4] = [0x26, 0x28, 0x2A, 0x2C];
pub const R621GK_463C10_FULL_MODE: [u16; 4] = [0, 0, 640, 480];
pub const R621GK_463C10_OTHER_MODE: [u16; 4] = [50, 0, 1, 1];
pub const R621GK_463C10_FULL_STATE: u32 = 1;

// ---- sub_48E500: type/name table at 0x5B6694 (246 entries, stride 16); wildcard type 1 ----
pub const R621GK_48E500_TABLE_VA: u32 = 0x005B_6694;
pub const R621GK_48E500_COUNT: usize = 246;
pub const R621GK_48E500_TERMINATOR_VA: u32 = 0x005B_75F4;
pub const R621GK_48E500_STRIDE: u32 = 16;
pub const R621GK_48E500_TYPE_OFF: u32 = 0;
pub const R621GK_48E500_NAME_OFF: u32 = 4;
pub const R621GK_48E500_WILDCARD_TYPE: u32 = 1;
pub const R621GK_48E500_TYPE_SUM: u32 = 4356;
pub const R621GK_48E500_TABLE: [(&str, u32); 246] = [
    ("flags", 1),
    ("x", 1),
    ("y", 1),
    ("priority", 1),
    ("help", 1),
    ("codelink", 1),
    ("postonly", 1),
    ("mainonly", 1),
    ("EnableForDemo", 1),
    ("EnableForE3Demo", 1),
    ("text", 3),
    ("ypos", 41),
    ("textID", 41),
    ("fps", 2),
    ("baseName", 2),
    ("numFrames", 2),
    ("filename", 2),
    ("text", 4),
    ("texttype", 4),
    ("listname", 4),
    ("color", 4),
    ("italic", 4),
    ("scale", 4),
    ("ypos", 4),
    ("align", 4),
    ("image", 5),
    ("filename", 5),
    ("fadelevel", 5),
    ("borderColor", 5),
    ("text", 22),
    ("maxvisitem", 22),
    ("listname", 22),
    ("ypos", 22),
    ("notitle", 22),
    ("maxvisitem", 30),
    ("listname", 30),
    ("maxvisitem", 31),
    ("listname", 31),
    ("totalwidth", 31),
    ("text", 6),
    ("nextmenu", 6),
    ("buttontype", 6),
    ("value", 6),
    ("listname", 6),
    ("listpos", 6),
    ("listoff", 6),
    ("listx", 6),
    ("listy", 6),
    ("ypos", 6),
    ("align", 6),
    ("text", 7),
    ("value", 7),
    ("boxPosition", 7),
    ("wpos_start_x", 12),
    ("wpos_start_y", 12),
    ("wpos_start_z", 12),
    ("wang_start_x", 12),
    ("wang_start_y", 12),
    ("wang_start_z", 12),
    ("wangvel_start_x", 12),
    ("wangvel_start_y", 12),
    ("wangvel_start_z", 12),
    ("objecttype", 12),
    ("scripted", 12),
    ("reflection", 12),
    ("usercontroled", 12),
    ("genericobject", 12),
    ("szShareTexture", 12),
    ("subObject", 12),
    ("w", 9),
    ("nVisible", 9),
    ("title", 8),
    ("head0", 8),
    ("head1", 8),
    ("head2", 8),
    ("head3", 8),
    ("head4", 8),
    ("head5", 8),
    ("head6", 8),
    ("head7", 8),
    ("head8", 8),
    ("head9", 8),
    ("w", 8),
    ("h", 8),
    ("nVisible", 8),
    ("nCol", 8),
    ("C0w", 8),
    ("C1w", 8),
    ("C2w", 8),
    ("C3w", 8),
    ("C4w", 8),
    ("C5w", 8),
    ("C6w", 8),
    ("C7w", 8),
    ("C8w", 8),
    ("C9w", 8),
    ("nextmenu", 8),
    ("w", 11),
    ("h", 11),
    ("text", 14),
    ("text", 15),
    ("text", 16),
    ("text", 17),
    ("text", 18),
    ("status", 14),
    ("status", 15),
    ("status", 16),
    ("status", 17),
    ("status", 18),
    ("bminmax", 15),
    ("bminmax", 16),
    ("bminmax", 17),
    ("bminmax", 18),
    ("min", 15),
    ("min", 16),
    ("min", 17),
    ("min", 18),
    ("max", 15),
    ("max", 16),
    ("max", 17),
    ("max", 18),
    ("unittype", 15),
    ("unittype", 16),
    ("unittype", 17),
    ("unittype", 18),
    ("impstr", 15),
    ("impstr", 16),
    ("impstr", 17),
    ("impstr", 18),
    ("metstr", 15),
    ("metstr", 16),
    ("metstr", 17),
    ("metstr", 18),
    ("nfractdig", 17),
    ("nfractdig", 18),
    ("text", 19),
    ("percenttype", 20),
    ("slidertype", 20),
    ("ypos", 20),
    ("useypos", 20),
    ("usealpha", 20),
    ("alpha", 20),
    ("snap", 20),
    ("r0_step", 20),
    ("r0_val", 20),
    ("r1_step", 20),
    ("r1_val", 20),
    ("r2_step", 20),
    ("r2_val", 20),
    ("text", 20),
    ("minlabeltext", 20),
    ("maxlabeltext", 20),
    ("Title", 21),
    ("XAxisLabel", 21),
    ("YAxisLabel", 21),
    ("Width", 21),
    ("Height", 21),
    ("XDivisions", 21),
    ("YDivisions", 21),
    ("XAxisMin", 21),
    ("XAxisMas", 21),
    ("YAxisMin", 21),
    ("YAxisMax", 21),
    ("XAxisData", 21),
    ("YAxisData", 21),
    ("NumPoints", 21),
    ("text", 23),
    ("player", 23),
    ("ypos", 23),
    ("title", 24),
    ("oktxt", 24),
    ("prevtxt", 24),
    ("w", 24),
    ("h", 24),
    ("vsx", 24),
    ("vsy", 24),
    ("vsw", 24),
    ("vsh", 24),
    ("hx", 24),
    ("hy", 24),
    ("hw", 24),
    ("hh", 24),
    ("cx", 24),
    ("cy", 24),
    ("cw", 24),
    ("ch", 24),
    ("okx", 24),
    ("oky", 24),
    ("prevx", 24),
    ("prevy", 24),
    ("ypos", 24),
    ("w0", 28),
    ("w1", 28),
    ("w2", 28),
    ("w3", 28),
    ("h", 28),
    ("maxvis", 28),
    ("text", 26),
    ("emptytext", 26),
    ("maxvis", 26),
    ("text", 32),
    ("fAlloced", 32),
    ("nLines", 32),
    ("width", 32),
    ("height", 32),
    ("nLinesVisible", 32),
    ("nFirstVisible", 32),
    ("color0", 33),
    ("color1", 33),
    ("color2", 33),
    ("color3", 33),
    ("width", 33),
    ("height", 33),
    ("thickness", 33),
    ("align", 33),
    ("style", 33),
    ("vidtype", 36),
    ("vidMode", 36),
    ("player", 36),
    ("image1", 36),
    ("image2", 36),
    ("filename1", 36),
    ("filename2", 36),
    ("fSlidesOnAndOff", 40),
    ("width", 40),
    ("height", 40),
    ("slideX", 40),
    ("slideY", 40),
    ("hsOnOffButtontop", 40),
    ("hsOnOffButtonleft", 40),
    ("hsOnOffButtonwidth", 40),
    ("hsOnOffButtonheight", 40),
    ("mnuName", 40),
    ("flags", 30),
    ("flags", 31),
    ("w", 10),
    ("h", 10),
    ("defFontSize", 10),
    ("defFontColor", 10),
    ("defBackColor", 10),
    ("defGridColor", 10),
    ("hiFontColor", 10),
    ("hiColor", 10),
    ("HeaderTID", 10),
    ("HeaderColWidths", 10),
    ("ColJusts", 10),
];

// ---- sub_5189F0: memset 0xC0; gate 0x853688; fn [0x825F80](a1+4, buf); cb a1+0x54 ----
pub const R621GK_5189F0_GATE_VA: u32 = 0x0085_3688;
pub const R621GK_5189F0_GATE: [u32; 7] = [0; 7];
pub const R621GK_5189F0_FN_VA: u32 = 0x0082_5F80;
pub const R621GK_5189F0_FN: [u32; 7] = [0; 7];
pub const R621GK_5189F0_BUF_DWORDS: usize = 48;
pub const R621GK_5189F0_BUF_BYTES: u32 = 0xC0;
pub const R621GK_5189F0_FIELD_OFF: u32 = 4;
pub const R621GK_5189F0_CALLBACK_OFF: u32 = 0x54;

// ---- sub_4B2CE0: flag bit 0x80 at +0xB; dec signed word +0x5C; min +0x5E; call 4B2BC0 if a3==0 ----
pub const R621GK_4B2CE0_FLAG_BYTE_OFF: u32 = 0x0B;
pub const R621GK_4B2CE0_FLAG_MASK: u8 = 0x80;
pub const R621GK_4B2CE0_DEC_WORD_OFF: u32 = 0x5C;
pub const R621GK_4B2CE0_SIGN_DWORD_OFF: u32 = 0x5A;
pub const R621GK_4B2CE0_SIGN_SHIFT: u32 = 16;
pub const R621GK_4B2CE0_MIN_WORD_OFF: u32 = 0x5E;

// ---- sub_4C33C0: slot5=0x689FBC(22), slot8=1; sub_4728B0(22)+940 triple -> slots 22..24; 28B 0x5BA268 -> 15..21 ----
pub const R621GK_4C33C0_GLOBAL_VA: u32 = 0x0068_9FBC;
pub const R621GK_4C33C0_GLOBAL: [u32; 7] = [22; 7];
pub const R621GK_4C33C0_SLOT5_OFF: u32 = 0x14;
pub const R621GK_4C33C0_SLOT8_OFF: u32 = 0x20;
pub const R621GK_4C33C0_SLOT8_VALUE: u32 = 1;
pub const R621GK_4C33C0_SLOT9_OFF: u32 = 0x24;
pub const R621GK_4C33C0_SLOT6_OFF: u32 = 0x18;
pub const R621GK_4C33C0_SLOT25_OFF: u32 = 0x64;
pub const R621GK_4C33C0_TRIPLE_OFF: u32 = 0x58;
pub const R621GK_4C33C0_MATRIX_DST_OFF: u32 = 0x3C;
pub const R621GK_4C33C0_MATRIX_SRC_VA: u32 = 0x005B_A268;
pub const R621GK_4C33C0_MATRIX_BITS: [u32; 7] = [
    0x3F80_0000,
    0,
    0x3F80_0000,
    0x3F80_0000,
    0x3F80_0000,
    0x3F80_0000,
    0x3F80_0000,
];
pub const R621GK_4C33C0_DEVICE_PTR_TABLE_VA: u32 = 0x0068_A094;
pub const R621GK_4C33C0_DEVICE_INDEX: usize = 22;
pub const R621GK_4C33C0_DEVICE_PTRS: [u32; 7] = [
    0x052F_48B0,
    0x0296_48B0,
    0x02A1_48B0,
    0x0298_48B0,
    0x0296_48B0,
    0x0296_48B0,
    0x028E_48B0,
];
pub const R621GK_4C33C0_DEVICE_ADDEND: u32 = 940;
pub const R621GK_4C33C0_TRIPLE_BITS: [u32; 3] = [0x3FB7_66A3, 0x3FFE_03F1, 0x4080_2320];
pub const R621GK_4C33C0_TRIPLE_F32: [f32; 3] = [1.432_819_7, 1.984_495_3, 4.004_287_7];

// ---- sub_4FABF0: RegQueryValueExA via IAT 0x58F49C; replace '/' 0x2F with '\\' 0x5C ----
pub const R621GK_4FABF0_IAT_VA: u32 = 0x0058_F49C;
pub const R621GK_4FABF0_IAT: [u32; 7] = [
    0x76DF_F080,
    0x76DF_F080,
    0x76DF_F080,
    0x76DF_F080,
    0x76DF_F080,
    0x76B6_F080,
    0x76B6_F080,
];
pub const R621GK_4FABF0_FORWARD_SLASH: u8 = 0x2F;
pub const R621GK_4FABF0_BACKSLASH: u8 = 0x5C;
pub const R621GK_4FABF0_DUMP_REG_PATH: &str =
    "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Shell Folders";
pub const R621GK_4FABF0_DUMP_REG_PATH_LEN: usize = 64;

// ---- sub_56AC40: reject '*' 0x2A / '?' 0x3F; FindFirstFileA via IAT 0x58F504; return attributes ----
pub const R621GK_56AC40_IAT_VA: u32 = 0x0058_F504;
pub const R621GK_56AC40_IAT: [u32; 7] = [
    0x761A_3450,
    0x761A_3450,
    0x761A_3450,
    0x761A_3450,
    0x761A_3450,
    0x7673_3450,
    0x7673_3450,
];
pub const R621GK_56AC40_STAR: u8 = 0x2A;
pub const R621GK_56AC40_QUESTION: u8 = 0x3F;
pub const R621GK_56AC40_FIND_DATA_BYTES: u32 = 0x140;
pub const R621GK_56AC40_INVALID: i32 = -1;

// ---- sub_444220: 4F7340/508B90/445380/4458B0/44EFA0 probe chain gated by dword 0x82581C ----
pub const R621GK_444220_GLOBAL_VA: u32 = 0x0082_581C;
pub const R621GK_444220_GLOBAL: [u32; 7] = [0; 7];
pub const R621GK_444220_CALL_SEQUENCE: [u32; 9] = [
    0x004F_7340,
    0x0050_8B90,
    0x004F_7340,
    0x0044_5380,
    0x004F_7340,
    0x0044_58B0,
    0x004F_7340,
    0x0044_EFA0,
    0x004F_7340,
];
pub const R621GK_444220_GLOBAL_CMP_OFFSETS: [usize; 4] = [0x0B, 0x1E, 0x31, 0x4D];

// ---- sub_4B7D70: now 0x9E6D54; once per tick counter +0xD4 -= 16 clamp [0,255]; stamp +0xDC; ret ==0 ----
pub const R621GK_4B7D70_NOW_VA: u32 = 0x009E_6D54;
pub const R621GK_4B7D70_NOW: [u32; 7] = [4066, 3960, 3962, 4527, 4527, 2328, 5712];
pub const R621GK_4B7D70_COUNTER_OFF: u32 = 0xD4;
pub const R621GK_4B7D70_STAMP_OFF: u32 = 0xDC;
pub const R621GK_4B7D70_DEC: i32 = 16;
pub const R621GK_4B7D70_MAX: i32 = 255;

// ---- sub_4E0550: 14 (name,handler) pairs at 0x5BC9A4/0x5BC9A8 stride 8; device name at 0x7C3E88 + 136*a2 + 4 ----
pub const R621GK_4E0550_STR_TABLE_VA: u32 = 0x005B_C9A4;
pub const R621GK_4E0550_FN_TABLE_VA: u32 = 0x005B_C9A8;
pub const R621GK_4E0550_COUNT: usize = 14;
pub const R621GK_4E0550_STRIDE: u32 = 8;
pub const R621GK_4E0550_DEV_TABLE_VA: u32 = 0x007C_3E88;
pub const R621GK_4E0550_DEV_STRIDE: u32 = 136;
pub const R621GK_4E0550_DEV_NAME_OFF: u32 = 4;
pub const R621GK_4E0550_DEV0_FLAG: u32 = 1;
pub const R621GK_4E0550_DEV_OTHER_FLAGS: [u32; 13] = [0; 13];
pub const R621GK_4E0550_DEV0_NAME: &str = "Wireless Link ";
pub const R621GK_4E0550_NAMES: [&str; 14] = [
    "Microsoft SideWinder game pad",
    "Microsoft SideWinder Freestyle Pro",
    "Microsoft SideWinder Force Feedback Wheel",
    "Microsoft SideWinder 3D Pro",
    "Microsoft SideWinder Precision Pro",
    "Gravis GrIP",
    "Gravis Xterminator",
    "Logitech WingMan Extreme Digital",
    "Logitech WingMan Force",
    "Logitech ThunderPad",
    "CH F-16 Combat Stick",
    "CH Steering Wheel",
    "ThrustMaster Sprint Racing Wheel",
    "Saitek Cyborg 3D Digital Stick",
];
pub const R621GK_4E0550_HANDLERS: [u32; 14] = [
    0x004E_05D0,
    0x004E_06C0,
    0x004E_0F40,
    0x004E_0E40,
    0x004E_0790,
    0x004E_0890,
    0x004E_0980,
    0x004E_0A90,
    0x004E_0B90,
    0x004E_0C90,
    0x004E_0D30,
    0x004E_1130,
    0x004E_1030,
    0x004E_1250,
];

#[cfg(test)]
mod tests {
    use super::*;

    fn r621gk_fnv64(data: &[u8]) -> u64 {
        let mut h: u64 = 0xCBF2_9CE4_8422_2325;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    fn r621gk_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
        let end = off.checked_add(5)?;
        if code.get(off..end)?.first() != Some(&0xE8) {
            return None;
        }
        let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
        Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
    }

    #[test]
    fn r621gk_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(R621GK_NAMES.len(), 14);
        assert_eq!(R621GK_EAS.len(), 14);
        assert_eq!(R621GK_SIZES.len(), 14);
        assert_eq!(R621GK_CODE_SHA256.len(), 14);
        assert_eq!(R621GK_CODE_FNV64.len(), 14);
        assert_eq!(R621GK_CODE.len(), 14);
        assert_eq!(R621GK_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R621GK_CODE[i].len(),
                R621GK_SIZES[i] as usize,
                "{}",
                R621GK_NAMES[i]
            );
            assert_eq!(
                r621gk_fnv64(R621GK_CODE[i]),
                R621GK_CODE_FNV64[i],
                "{}",
                R621GK_NAMES[i]
            );
            assert_eq!(R621GK_CODE_SHA256[i].len(), 64);
            for &(off, target) in R621GK_DIRECT_CALLS[i] {
                assert_eq!(
                    r621gk_call_target(R621GK_CODE[i], R621GK_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R621GK_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 19);
        assert_eq!(R621GK_EAS[0], 0x0054_9EE8);
        assert_eq!(R621GK_SIZES[0], 111);
        assert_eq!(R621GK_EAS[2], 0x0057_6CB0);
        assert_eq!(R621GK_SIZES[2], 111);
        assert_eq!(R621GK_EAS[3], 0x0043_ED10);
        assert_eq!(R621GK_SIZES[3], 112);
        assert_eq!(R621GK_EAS[7], 0x004B_2CE0);
        assert_eq!(R621GK_SIZES[7], 113);
        assert_eq!(R621GK_EAS[11], 0x0044_4220);
        assert_eq!(R621GK_SIZES[11], 114);
        assert_eq!(R621GK_EAS[13], 0x004E_0550);
        assert_eq!(R621GK_SIZES[13], 114);
        assert_eq!(R621GK_SIZES.iter().map(|&s| s as u32).sum::<u32>(), 1575);
        assert_eq!(R621GK_SIZES.iter().filter(|&&s| s == 111).count(), 3);
        assert_eq!(R621GK_SIZES.iter().filter(|&&s| s == 112).count(), 4);
        assert_eq!(R621GK_SIZES.iter().filter(|&&s| s == 113).count(), 4);
        assert_eq!(R621GK_SIZES.iter().filter(|&&s| s == 114).count(), 3);
        assert_eq!(
            R621GK_CODE_SHA256[0],
            "efccdfd4baaa2ab4fd784743219c70f93d7e226ab6636f157130e2b05cb18144"
        );
        assert_eq!(R621GK_CODE_FNV64[0], 0x5DA0_546E_FA13_30D3);
        assert_eq!(
            R621GK_CODE_SHA256[13],
            "12c7d699da8e45ea3bb10c5508896abb969309d5cc97d283633557c3a32bfff8"
        );
        assert_eq!(R621GK_CODE_FNV64[13], 0xA6D4_FF5A_675A_D327);
    }

    #[test]
    fn r621gk_549ee8_selects_44_byte_record_by_signed_index() {
        assert_eq!(R621GK_549EE8_RECORD_STRIDE, 44);
        assert_eq!(R621GK_549EE8_INDEX_OFF, 0x17);
        assert_eq!(R621GK_549EE8_TABLE_PTR_OFF, 0x0C);
        assert_eq!(R621GK_549EE8_RECORD_COPY_FIELD_OFF, 4);
        assert_eq!(R621GK_549EE8_RECORD_ACCUM_OFF, 0x1C);
        assert_eq!(R621GK_549EE8_RECORD_COUNT_OFF, 0x20);
        assert_eq!(R621GK_549EE8_RECORD_TS_OFF, 0x0C);
        assert_eq!(R621GK_549EE8_RECORD_FIRST_TS_OFF, 8);
        assert_eq!(R621GK_549EE8_ARG2_ACCUM_OFF, 8);
        assert_eq!(R621GK_549EE8_ARG2_OUT_TAIL_OFF, 0x0C);
        assert_eq!(R621GK_549EE8_RET, 1);

        // 44 bytes = 11 dwords. `movsx` sign-extends the index byte, so index -1
        // from a base pointing at slot 1 lands on slot 0.
        fn step(
            records: &mut [[u32; 11]; 3],
            base: isize,
            idx: i8,
            a2: &mut [u32; 4],
            ts: u32,
        ) -> u32 {
            let rec = &mut records[(base + idx as isize) as usize];
            a2[0] = rec[1];
            rec[7] = rec[7].wrapping_add(a2[2]);
            rec[8] = rec[8].wrapping_add(1);
            rec[3] = ts;
            if (rec[2] as i32) < 0 {
                rec[2] = ts;
            }
            1
        }
        let mut records = [[0u32; 11]; 3];
        records[0][1] = 0x1122_3344;
        records[0][2] = 0xFFFF_FFFE;
        records[0][7] = 100;
        records[0][8] = 7;
        let mut a2 = [0u32; 4];
        a2[2] = 40;
        assert_eq!(step(&mut records, 1, -1, &mut a2, 900), 1);
        assert_eq!(a2[0], 0x1122_3344);
        assert_eq!(records[0][7], 140);
        assert_eq!(records[0][8], 8);
        assert_eq!(records[0][3], 900);
        assert_eq!(records[0][2], 900);
        records[0][2] = 5;
        a2[2] = 2;
        assert_eq!(step(&mut records, 1, -1, &mut a2, 901), 1);
        assert_eq!(records[0][2], 5);
        assert_eq!(records[0][7], 142);
        assert_eq!(records[0][8], 9);
        assert_eq!(records[0][3], 901);
        assert_eq!(records[1], [0u32; 11]);

        assert_eq!(&R621GK_CODE[0][0x07..0x0A], &[0x8B, 0x42, 0x08]);
        assert_eq!(&R621GK_CODE[0][0x15..0x19], &[0x0F, 0xBE, 0x4B, 0x17]);
        assert_eq!(&R621GK_CODE[0][0x19..0x20], &[0x8D, 0x04, 0x8D, 0, 0, 0, 0]);
        assert_eq!(
            &R621GK_CODE[0][0x20..0x2A],
            &[0x29, 0xC8, 0xC1, 0xE0, 0x02, 0x29, 0xC8, 0xC1, 0xE0, 0x02]
        );
        assert_eq!(&R621GK_CODE[0][0x2E..0x33], &[0x8B, 0x41, 0x04, 0x89, 0x02]);
        assert_eq!(
            &R621GK_CODE[0][0x37..0x40],
            &[0x01, 0x41, 0x1C, 0x8B, 0x41, 0x20, 0xFF, 0x41, 0x20]
        );
        assert_eq!(&R621GK_CODE[0][0x40..0x45], &[0x8B, 0x43, 0x0C, 0x89, 0xE2]);
        assert_eq!(
            &R621GK_CODE[0][0x4A..0x51],
            &[0x89, 0x41, 0x0C, 0x83, 0x79, 0x08, 0x00]
        );
        assert_eq!(
            &R621GK_CODE[0][0x5E..0x64],
            &[0x8B, 0x41, 0x0C, 0x89, 0x41, 0x08]
        );
    }

    fn r621gk_54cef0_cos_q16(a1: u32) -> i32 {
        let table = &R621GK_54CEF0_TABLE;
        let mut esi = ((a1 & 0x3F).wrapping_mul(R621GK_54CEF0_IMUL)) as i32;
        let eax = (a1 as i32) >> 6;
        let ebx = eax;

        let ch = (((eax as u32).wrapping_add(0x100)) >> 8) as u8;
        let cf1 = (ch >> 1) & 1;
        let edx = if cf1 != 0 { u32::MAX } else { 0 };
        let ch1 = ch.wrapping_shl(7);
        let cf2 = (ch1 >> 7) & 1;
        let ecx = if cf2 != 0 { u32::MAX } else { 0 };
        let idx = (((eax as u32 ^ ecx) & 0xFF).wrapping_sub(ecx)) as usize;
        let edi = ((table[idx] ^ edx).wrapping_sub(edx)) as i32;

        let ah = ((ebx as u32) >> 8) as u8;
        let cf1 = (ah >> 1) & 1;
        let edx = if cf1 != 0 { u32::MAX } else { 0 };
        let ah1 = ah.wrapping_shl(7);
        let cf2 = (ah1 >> 7) & 1;
        let ecx = if cf2 != 0 { u32::MAX } else { 0 };
        let idx = (((ebx as u32 ^ ecx) & 0xFF).wrapping_sub(ecx)) as usize;
        let mut v = (((table[idx] ^ edx).wrapping_sub(edx)) as i32).wrapping_neg();
        v >>= 2;
        esi >>= 9;
        let p = v.wrapping_mul(esi) >> 21;
        edi.wrapping_add(p)
    }

    #[test]
    fn r621gk_54cef0_fixed_point_cosine_from_dump_sine_table() {
        assert_eq!(R621GK_54CEF0_TABLE_VA, 0x005C_6884);
        assert_eq!(R621GK_54CEF0_TABLE_LEN, 257);
        assert_eq!(R621GK_54CEF0_TABLE.len(), R621GK_54CEF0_TABLE_LEN);
        assert_eq!(R621GK_54CEF0_IMUL, 411774);
        assert_eq!(R621GK_54CEF0_TABLE[0], 0);
        assert_eq!(R621GK_54CEF0_TABLE[1], 402);
        assert_eq!(R621GK_54CEF0_TABLE[2], 804);
        assert_eq!(R621GK_54CEF0_TABLE[16], 6423);
        assert_eq!(R621GK_54CEF0_TABLE[64], 25079);
        assert_eq!(R621GK_54CEF0_TABLE[128], 46340);
        assert_eq!(R621GK_54CEF0_TABLE[192], 60547);
        assert_eq!(R621GK_54CEF0_TABLE[255], 65534);
        assert_eq!(R621GK_54CEF0_TABLE[256], 65536);
        for &(angle, want) in &[
            (0u32, 65536i32),
            (1, 65536),
            (63, 65536),
            (64, 65534),
            (256, 65516),
            (1024, 65220),
            (4096, 60547),
            (8192, 46340),
            (12288, 25079),
            (16384, 0),
            (24576, -46340),
            (32768, -65536),
            (49152, 0),
            (65535, 65536),
        ] {
            assert_eq!(r621gk_54cef0_cos_q16(angle), want, "angle {angle}");
        }
        let mut max_err = 0.0f64;
        for a in 0..65536u32 {
            let got = r621gk_54cef0_cos_q16(a) as f64;
            let want = 65536.0 * (std::f64::consts::TAU * a as f64 / 65536.0).cos();
            let e = (got - want).abs();
            if e > max_err {
                max_err = e;
            }
        }
        assert!(max_err < 2.5, "max_err={max_err}");

        assert_eq!(&R621GK_CODE[1][0x07..0x0A], &[0x83, 0xE6, 0x3F]);
        assert_eq!(
            &R621GK_CODE[1][0x0A..0x10],
            &[0x69, 0xF6, 0x7E, 0x48, 0x06, 0x00]
        );
        assert_eq!(&R621GK_CODE[1][0x10..0x13], &[0xC1, 0xF8, 0x06]);
        assert_eq!(
            &R621GK_CODE[1][0x15..0x1B],
            &[0x8D, 0x88, 0x00, 0x01, 0x00, 0x00]
        );
        assert_eq!(
            &R621GK_CODE[1][0x2D..0x34],
            &[0x8B, 0x04, 0x85, 0x84, 0x68, 0x5C, 0x00]
        );
        assert_eq!(&R621GK_CODE[1][0x5B..0x5E], &[0xC1, 0xF8, 0x02]);
        assert_eq!(&R621GK_CODE[1][0x5E..0x61], &[0xC1, 0xFE, 0x09]);
        assert_eq!(&R621GK_CODE[1][0x61..0x64], &[0x0F, 0xAF, 0xC6]);
        assert_eq!(&R621GK_CODE[1][0x64..0x67], &[0xC1, 0xF8, 0x15]);
        assert_eq!(&R621GK_CODE[1][0x67..0x69], &[0x01, 0xF8]);
    }

    #[test]
    fn r621gk_576cb0_builds_packet_header_and_sequence() {
        assert_eq!(R621GK_576CB0_TAG_FE, 0xFE);
        assert_eq!(R621GK_576CB0_FLAGS_FC, 0xFC);
        assert_eq!(R621GK_576CB0_SEQ_MASK, 0x7F);
        assert_eq!(R621GK_576CB0_PAYLOAD_OFF, 0x12);
        assert_eq!(R621GK_576CB0_CTX_OFF, 0x54);
        assert_eq!(R621GK_576CB0_CTX_COUNTER_OFF, 0x2C);

        fn step(has_ctx: bool, seq: &mut u32, a3: u8) -> [u8; 0x20] {
            let mut buf = [0u8; 0x20];
            buf[0x0C] = 0xFE;
            buf[0x0D] = a3;
            if has_ctx {
                let s = *seq;
                *seq = seq.wrapping_add(1);
                buf[4..8].copy_from_slice(&s.to_le_bytes());
                buf[8..12].copy_from_slice(&(-1i32).to_le_bytes());
                buf[0x0E] = (s as u8) & 0x7F;
            } else {
                buf[0x0E] = 0xFC;
            }
            buf
        }
        let mut seq = 0x80u32;
        let buf = step(false, &mut seq, 0x2A);
        assert_eq!(seq, 0x80);
        assert_eq!(buf[0x0C], 0xFE);
        assert_eq!(buf[0x0D], 0x2A);
        assert_eq!(buf[0x0E], 0xFC);
        assert_eq!(&buf[4..12], &[0u8; 8]);
        let buf = step(true, &mut seq, 0x2A);
        assert_eq!(seq, 0x81);
        assert_eq!(&buf[4..8], &0x80u32.to_le_bytes());
        assert_eq!(&buf[8..12], &(-1i32).to_le_bytes());
        assert_eq!(buf[0x0E], 0x00);
        assert_eq!(buf[0x0C], 0xFE);
        assert_eq!(buf[0x0D], 0x2A);
        let buf = step(true, &mut seq, 0x7F);
        assert_eq!(&buf[4..8], &0x81u32.to_le_bytes());
        assert_eq!(buf[0x0E], 0x01);
        assert_eq!(seq, 0x82);

        assert_eq!(&R621GK_CODE[2][0x0C..0x0F], &[0x83, 0xC0, 0x12]);
        assert_eq!(&R621GK_CODE[2][0x1B..0x1F], &[0xC6, 0x46, 0x0E, 0xFC]);
        assert_eq!(&R621GK_CODE[2][0x23..0x27], &[0xC6, 0x46, 0x0C, 0xFE]);
        assert_eq!(&R621GK_CODE[2][0x29..0x2C], &[0x88, 0x5E, 0x0D]);
        assert_eq!(&R621GK_CODE[2][0x3A..0x3D], &[0x8D, 0x4A, 0x54]);
        assert_eq!(&R621GK_CODE[2][0x44..0x47], &[0x8B, 0x6A, 0x2C]);
        assert_eq!(&R621GK_CODE[2][0x4B..0x4E], &[0x89, 0x6A, 0x2C]);
        assert_eq!(&R621GK_CODE[2][0x51..0x54], &[0x89, 0x56, 0x04]);
        assert_eq!(&R621GK_CODE[2][0x5D..0x60], &[0x8A, 0x56, 0x04]);
        assert_eq!(
            &R621GK_CODE[2][0x60..0x67],
            &[0xC7, 0x46, 0x08, 0xFF, 0xFF, 0xFF, 0xFF]
        );
        assert_eq!(&R621GK_CODE[2][0x67..0x6A], &[0x80, 0xE2, 0x7F]);
    }

    #[test]
    fn r621gk_43ed10_copies_target_and_scales_from_flags() {
        assert_eq!(R621GK_43ED10_GLOBAL_VA, 0x0068_1DD4);
        assert_eq!(R621GK_43ED10_GLOBAL, [0u32; 7]);
        assert_eq!(R621GK_43ED10_FLAG_VA, 0x007C_4CF8);
        assert_eq!(R621GK_43ED10_FLAG, [0u32; 7]);
        assert_eq!(R621GK_43ED10_TARGET_FIELD, 0x29C);
        assert_eq!(R621GK_43ED10_CTX_OFF, 0x27C);
        assert_eq!(R621GK_43ED10_F32_10_BITS, 0x4120_0000);
        assert_eq!(R621GK_43ED10_F32_8_BITS, 0x4100_0000);
        assert_eq!(f32::from_bits(R621GK_43ED10_F32_10_BITS), 10.0);
        assert_eq!(f32::from_bits(R621GK_43ED10_F32_8_BITS), 8.0);

        fn step(
            present: bool,
            target: u32,
            flag: bool,
            result: &mut [u32; 4],
            ret: u32,
        ) -> (u32, u32) {
            if !present {
                return (ret, 0);
            }
            result[2] = if target != 0 { target } else { result[1] };
            let scale = if flag {
                R621GK_43ED10_F32_10_BITS
            } else {
                R621GK_43ED10_F32_8_BITS
            };
            (ret.wrapping_add(scale), scale)
        }
        let mut result = [11u32, 77, 0, 0];
        assert_eq!(step(false, 0, false, &mut result, 0x1234), (0x1234, 0));
        assert_eq!(result[2], 0);
        assert_eq!(
            step(true, 0, false, &mut result, 0x1234),
            (0x1234u32.wrapping_add(0x4100_0000), 0x4100_0000)
        );
        assert_eq!(result[2], 77);
        result[2] = 0;
        assert_eq!(
            step(true, 0x5566, true, &mut result, 0x1234),
            (0x1234u32.wrapping_add(0x4120_0000), 0x4120_0000)
        );
        assert_eq!(result[2], 0x5566);

        assert_eq!(
            &R621GK_CODE[3][0x0B..0x11],
            &[0x8B, 0x15, 0xD4, 0x1D, 0x68, 0x00]
        );
        assert_eq!(
            &R621GK_CODE[3][0x15..0x1B],
            &[0x8B, 0x8A, 0x9C, 0x02, 0x00, 0x00]
        );
        assert_eq!(&R621GK_CODE[3][0x24..0x27], &[0x89, 0x48, 0x08]);
        assert_eq!(&R621GK_CODE[3][0x2C..0x2F], &[0x8B, 0x50, 0x04]);
        assert_eq!(&R621GK_CODE[3][0x32..0x35], &[0x89, 0x50, 0x08]);
        assert_eq!(
            &R621GK_CODE[3][0x35..0x3C],
            &[0x83, 0x3D, 0xF8, 0x4C, 0x7C, 0x00, 0x00]
        );
        assert_eq!(
            &R621GK_CODE[3][0x3E..0x45],
            &[0xC7, 0x45, 0xFC, 0x00, 0x00, 0x20, 0x41]
        );
        assert_eq!(
            &R621GK_CODE[3][0x47..0x4E],
            &[0xC7, 0x45, 0xFC, 0x00, 0x00, 0x00, 0x41]
        );
        assert_eq!(
            &R621GK_CODE[3][0x59..0x5F],
            &[0x8D, 0x90, 0x7C, 0x02, 0x00, 0x00]
        );
        assert_eq!(&R621GK_CODE[3][0x5F..0x62], &[0xD9, 0x1C, 0x24]);
    }

    #[test]
    fn r621gk_463c10_sets_four_words_from_mode() {
        assert_eq!(R621GK_463C10_GLOBAL_VA, 0x0068_2108);
        assert_eq!(R621GK_463C10_GLOBAL, [0u32; 7]);
        assert_eq!(R621GK_463C10_STATE_OFF, 0x58);
        assert_eq!(R621GK_463C10_WORD_OFFS, [0x26, 0x28, 0x2A, 0x2C]);
        assert_eq!(R621GK_463C10_FULL_MODE, [0, 0, 640, 480]);
        assert_eq!(R621GK_463C10_OTHER_MODE, [50, 0, 1, 1]);

        fn step(state: u32) -> [u16; 4] {
            if state == R621GK_463C10_FULL_STATE {
                R621GK_463C10_FULL_MODE
            } else {
                R621GK_463C10_OTHER_MODE
            }
        }
        assert_eq!(step(1), [0, 0, 0x280, 0x1E0]);
        assert_eq!(step(0), [0x32, 0, 1, 1]);
        assert_eq!(step(0xFFFF_FFFF), [50, 0, 1, 1]);

        assert_eq!(&R621GK_CODE[4][0x09..0x0E], &[0xA1, 0x08, 0x21, 0x68, 0x00]);
        assert_eq!(&R621GK_CODE[4][0x0E..0x12], &[0x83, 0x78, 0x58, 0x01]);
        assert_eq!(
            &R621GK_CODE[4][0x17..0x1D],
            &[0x66, 0xC7, 0x40, 0x26, 0x00, 0x00]
        );
        assert_eq!(
            &R621GK_CODE[4][0x20..0x26],
            &[0x66, 0xC7, 0x40, 0x28, 0x00, 0x00]
        );
        assert_eq!(
            &R621GK_CODE[4][0x29..0x2F],
            &[0x66, 0xC7, 0x40, 0x2A, 0x80, 0x02]
        );
        assert_eq!(
            &R621GK_CODE[4][0x32..0x38],
            &[0x66, 0xC7, 0x40, 0x2C, 0xE0, 0x01]
        );
        assert_eq!(
            &R621GK_CODE[4][0x3D..0x43],
            &[0x66, 0xC7, 0x40, 0x26, 0x32, 0x00]
        );
        assert_eq!(
            &R621GK_CODE[4][0x4F..0x55],
            &[0x66, 0xC7, 0x40, 0x2A, 0x01, 0x00]
        );
        assert_eq!(
            &R621GK_CODE[4][0x58..0x5E],
            &[0x66, 0xC7, 0x40, 0x2C, 0x01, 0x00]
        );
        assert_eq!(&R621GK_CODE[4][0x6A..0x6C], &[0x31, 0xC0]);
    }

    #[test]
    fn r621gk_48e500_finds_wildcard_or_typed_property_index() {
        assert_eq!(R621GK_48E500_TABLE_VA, 0x005B_6694);
        assert_eq!(R621GK_48E500_COUNT, 246);
        assert_eq!(R621GK_48E500_STRIDE, 16);
        assert_eq!(
            R621GK_48E500_TABLE_VA + R621GK_48E500_STRIDE * R621GK_48E500_COUNT as u32,
            R621GK_48E500_TERMINATOR_VA
        );
        assert_eq!(R621GK_48E500_TABLE.len(), R621GK_48E500_COUNT);
        assert_eq!(
            R621GK_48E500_TABLE.iter().map(|&(_, t)| t).sum::<u32>(),
            R621GK_48E500_TYPE_SUM
        );
        assert_eq!(R621GK_48E500_TABLE[0], ("flags", 1));
        assert_eq!(R621GK_48E500_TABLE[10], ("text", 3));
        assert_eq!(R621GK_48E500_TABLE[17], ("text", 4));
        assert_eq!(R621GK_48E500_TABLE[69], ("w", 9));
        assert_eq!(R621GK_48E500_TABLE[135], ("text", 19));
        assert_eq!(R621GK_48E500_TABLE[148], ("r2_val", 20));
        assert_eq!(R621GK_48E500_TABLE[243], ("HeaderTID", 10));
        assert_eq!(R621GK_48E500_TABLE[244], ("HeaderColWidths", 10));
        assert_eq!(R621GK_48E500_TABLE[245], ("ColJusts", 10));

        fn lookup(name: &str, ty: u32, table: &[(&str, u32)]) -> i32 {
            for (i, &(n, t)) in table.iter().enumerate() {
                if n.eq_ignore_ascii_case(name) && (t == ty || t == R621GK_48E500_WILDCARD_TYPE) {
                    return i as i32;
                }
            }
            -1
        }
        for &(name, ty, want) in &[
            ("flags", 1u32, 0i32),
            ("flags", 99, 0),
            ("x", 5, 1),
            ("text", 3, 10),
            ("text", 4, 17),
            ("text", 22, 29),
            ("text", 6, 39),
            ("text", 7, 50),
            ("w", 9, 69),
            ("w", 11, 97),
            ("text", 19, 135),
            ("r2_val", 20, 148),
            ("text", 9, -1),
            ("missing", 1, -1),
            ("text", 0, -1),
        ] {
            assert_eq!(lookup(name, ty, &R621GK_48E500_TABLE), want, "{name}/{ty}");
        }

        assert_eq!(&R621GK_CODE[5][0x1C..0x1F], &[0xC1, 0xE0, 0x04]);
        assert_eq!(
            &R621GK_CODE[5][0x1F..0x26],
            &[0x83, 0xB8, 0x94, 0x66, 0x5B, 0x00, 0x00]
        );
        assert_eq!(
            &R621GK_CODE[5][0x2E..0x34],
            &[0x8B, 0x92, 0x98, 0x66, 0x5B, 0x00]
        );
        assert_eq!(&R621GK_CODE[5][0x4C..0x4F], &[0x3B, 0x45, 0xF8]);
        assert_eq!(
            &R621GK_CODE[5][0x57..0x5E],
            &[0x83, 0xB8, 0x94, 0x66, 0x5B, 0x00, 0x01]
        );
        assert_eq!(&R621GK_CODE[5][0x67..0x6C], &[0xB8, 0xFF, 0xFF, 0xFF, 0xFF]);
    }

    #[test]
    fn r621gk_5189f0_zeroes_buffer_and_runs_gated_callback() {
        assert_eq!(R621GK_5189F0_GATE_VA, 0x0085_3688);
        assert_eq!(R621GK_5189F0_GATE, [0u32; 7]);
        assert_eq!(R621GK_5189F0_FN_VA, 0x0082_5F80);
        assert_eq!(R621GK_5189F0_FN, [0u32; 7]);
        assert_eq!(R621GK_5189F0_BUF_DWORDS, 48);
        assert_eq!(R621GK_5189F0_BUF_BYTES, 0xC0);
        assert_eq!(R621GK_5189F0_FIELD_OFF, 4);
        assert_eq!(R621GK_5189F0_CALLBACK_OFF, 0x54);

        fn step(
            gate: bool,
            fn_ret: u32,
            field4: u32,
            cb_ret: Option<u32>,
            a1: u32,
        ) -> (u32, [u32; 48], Option<(u32, u32, u32)>) {
            let mut buf = [0u32; 48];
            if !gate {
                return (a1, buf, None);
            }
            let r = fn_ret;
            buf[0] = field4;
            match cb_ret {
                Some(cb) => (cb, buf, Some((r, buf[0], a1))),
                None => (a1, buf, None),
            }
        }
        let (ret, buf, cb) = step(false, 0x1111, 0x2222, Some(0x3333), 0xAAAA);
        assert_eq!(ret, 0xAAAA);
        assert_eq!(buf, [0u32; 48]);
        assert_eq!(cb, None);
        let (ret, buf, cb) = step(true, 0x1111, 0x2222, None, 0xAAAA);
        assert_eq!(ret, 0xAAAA);
        assert_eq!(buf[0], 0x2222);
        assert!(buf[1..].iter().all(|&v| v == 0));
        assert_eq!(cb, None);
        let (ret, buf, cb) = step(true, 0x1111, 0x2222, Some(0x3333), 0xAAAA);
        assert_eq!(ret, 0x3333);
        assert_eq!(buf[0], 0x2222);
        assert_eq!(cb, Some((0x1111, 0x2222, 0xAAAA)));

        assert_eq!(&R621GK_CODE[6][0x15..0x17], &[0x31, 0xD2]);
        assert_eq!(&R621GK_CODE[6][0x17..0x1A], &[0x89, 0x55, 0x7A]);
        assert_eq!(&R621GK_CODE[6][0x1A..0x1F], &[0xBB, 0xC0, 0x00, 0x00, 0x00]);
        assert_eq!(&R621GK_CODE[6][0x1F..0x22], &[0x8D, 0x45, 0xBA]);
        assert_eq!(
            &R621GK_CODE[6][0x27..0x2E],
            &[0x83, 0x3D, 0x88, 0x36, 0x85, 0x00, 0x00]
        );
        assert_eq!(&R621GK_CODE[6][0x37..0x3A], &[0x8B, 0x58, 0x04]);
        assert_eq!(
            &R621GK_CODE[6][0x3B..0x41],
            &[0xFF, 0x15, 0x80, 0x5F, 0x82, 0x00]
        );
        assert_eq!(&R621GK_CODE[6][0x4D..0x50], &[0x89, 0x45, 0xBA]);
        assert_eq!(&R621GK_CODE[6][0x53..0x57], &[0x83, 0x78, 0x54, 0x00]);
        assert_eq!(&R621GK_CODE[6][0x62..0x65], &[0xFF, 0x51, 0x54]);
    }

    #[test]
    fn r621gk_4b2ce0_decrements_signed_counter_and_minimum() {
        assert_eq!(R621GK_4B2CE0_FLAG_BYTE_OFF, 0x0B);
        assert_eq!(R621GK_4B2CE0_FLAG_MASK, 0x80);
        assert_eq!(R621GK_4B2CE0_DEC_WORD_OFF, 0x5C);
        assert_eq!(R621GK_4B2CE0_SIGN_DWORD_OFF, 0x5A);
        assert_eq!(R621GK_4B2CE0_SIGN_SHIFT, 16);
        assert_eq!(R621GK_4B2CE0_MIN_WORD_OFF, 0x5E);

        #[derive(Clone, Copy)]
        struct Obj {
            flag: u8,
            w5c: u16,
            w5e: u16,
        }
        fn step(obj: &mut Obj, a2: u32, a3: u32, called: &mut bool) -> u32 {
            if obj.flag & R621GK_4B2CE0_FLAG_MASK != 0 {
                return 0xCAFE_0001; // eax is left as a1 (the object pointer)
            }
            obj.w5c = obj.w5c.wrapping_sub(1);
            if (obj.w5c as i16) < 0 {
                obj.w5c = 0;
            }
            if (obj.w5c as i16) < (obj.w5e as i16) {
                obj.w5e = obj.w5c;
            }
            if a3 == 0 {
                *called = true;
            }
            a2
        }
        let mut called = false;
        let mut o = Obj {
            flag: 0x80,
            w5c: 100,
            w5e: 90,
        };
        assert_eq!(step(&mut o, 0x5555, 1, &mut called), 0xCAFE_0001);
        assert_eq!((o.w5c, o.w5e, called), (100, 90, false));
        o.flag = 0;
        assert_eq!(step(&mut o, 0x5555, 1, &mut called), 0x5555);
        assert_eq!((o.w5c, o.w5e), (99, 90));
        assert!(!called);
        let mut o2 = Obj {
            flag: 0,
            w5c: 50,
            w5e: 90,
        };
        assert_eq!(step(&mut o2, 0x5555, 0, &mut called), 0x5555);
        assert_eq!((o2.w5c, o2.w5e), (49, 49));
        assert!(called);
        called = false;
        let mut o3 = Obj {
            flag: 0,
            w5c: 0,
            w5e: 0x10,
        };
        assert_eq!(step(&mut o3, 7, 1, &mut called), 7);
        assert_eq!((o3.w5c, o3.w5e), (0, 0));
        assert!(!called);

        assert_eq!(&R621GK_CODE[7][0x12..0x16], &[0xF6, 0x40, 0x0B, 0x80]);
        assert_eq!(&R621GK_CODE[7][0x1B..0x1F], &[0x66, 0xFF, 0x48, 0x5C]);
        assert_eq!(&R621GK_CODE[7][0x22..0x25], &[0x8B, 0x40, 0x5A]);
        assert_eq!(&R621GK_CODE[7][0x25..0x28], &[0xC1, 0xF8, 0x10]);
        assert_eq!(&R621GK_CODE[7][0x2A..0x2C], &[0x7D, 0x09]);
        assert_eq!(
            &R621GK_CODE[7][0x2F..0x35],
            &[0x66, 0xC7, 0x40, 0x5C, 0x00, 0x00]
        );
        assert_eq!(&R621GK_CODE[7][0x38..0x3C], &[0x66, 0x8B, 0x50, 0x5C]);
        assert_eq!(&R621GK_CODE[7][0x3F..0x43], &[0x66, 0x3B, 0x50, 0x5E]);
        assert_eq!(&R621GK_CODE[7][0x4F..0x53], &[0x66, 0x89, 0x50, 0x5E]);
        assert_eq!(&R621GK_CODE[7][0x53..0x57], &[0x83, 0x7D, 0xF8, 0x00]);
        assert_eq!(&R621GK_CODE[7][0x61..0x64], &[0x8B, 0x45, 0xF4]);
    }

    #[test]
    fn r621gk_4c33c0_copies_device_triple_and_identity_matrix() {
        assert_eq!(R621GK_4C33C0_GLOBAL_VA, 0x0068_9FBC);
        assert_eq!(R621GK_4C33C0_GLOBAL, [22u32; 7]);
        assert_eq!(R621GK_4C33C0_DEVICE_INDEX, 22);
        assert_eq!(R621GK_4C33C0_DEVICE_ADDEND, 940);
        assert_eq!(R621GK_4C33C0_TRIPLE_OFF, 0x58);
        assert_eq!(R621GK_4C33C0_MATRIX_DST_OFF, 0x3C);
        assert_eq!(R621GK_4C33C0_MATRIX_SRC_VA, 0x005B_A268);
        assert_eq!(
            R621GK_4C33C0_MATRIX_BITS.map(f32::from_bits),
            [1.0, 0.0, 1.0, 1.0, 1.0, 1.0, 1.0]
        );
        for i in 0..3 {
            let bits = R621GK_4C33C0_TRIPLE_BITS[i];
            assert_eq!(bits, [0x3FB7_66A3, 0x3FFE_03F1, 0x4080_2320][i]);
            assert!((f32::from_bits(bits) - R621GK_4C33C0_TRIPLE_F32[i]).abs() < 1e-6);
        }
        let mut distinct = R621GK_4C33C0_DEVICE_PTRS.to_vec();
        distinct.sort_unstable();
        distinct.dedup();
        assert_eq!(distinct.len(), 5);
        assert_eq!(R621GK_4C33C0_DEVICE_PTRS[0], 0x052F_48B0);
        assert_eq!(R621GK_4C33C0_DEVICE_PTRS[6], 0x028E_48B0);

        let mut slots = [0u32; 26];
        slots[5] = 22;
        slots[8] = R621GK_4C33C0_SLOT8_VALUE;
        slots[22..25].copy_from_slice(&R621GK_4C33C0_TRIPLE_BITS);
        slots[25] = 0;
        slots[9] = 0;
        slots[15..22].copy_from_slice(&R621GK_4C33C0_MATRIX_BITS);
        slots[6] = 0;
        assert_eq!(slots[5], 22);
        assert_eq!(slots[8], 1);
        assert_eq!(&slots[22..25], &R621GK_4C33C0_TRIPLE_BITS);
        assert_eq!(&slots[15..22], &R621GK_4C33C0_MATRIX_BITS);
        assert_eq!(slots[25], 0);
        assert_eq!(slots[9], 0);
        assert_eq!(slots[6], 0);

        assert_eq!(
            &R621GK_CODE[8][0x0D..0x13],
            &[0x8B, 0x15, 0xBC, 0x9F, 0x68, 0x00]
        );
        assert_eq!(&R621GK_CODE[8][0x16..0x19], &[0x89, 0x50, 0x14]);
        assert_eq!(
            &R621GK_CODE[8][0x1C..0x23],
            &[0xC7, 0x40, 0x20, 0x01, 0x00, 0x00, 0x00]
        );
        assert_eq!(&R621GK_CODE[8][0x26..0x29], &[0x8B, 0x40, 0x14]);
        assert_eq!(
            &R621GK_CODE[8][0x33..0x39],
            &[0x8D, 0x7F, 0x58, 0xA5, 0xA5, 0xA5]
        );
        assert_eq!(
            &R621GK_CODE[8][0x3C..0x43],
            &[0xC7, 0x40, 0x64, 0x00, 0x00, 0x00, 0x00]
        );
        assert_eq!(&R621GK_CODE[8][0x46..0x4B], &[0xB9, 0x07, 0x00, 0x00, 0x00]);
        assert_eq!(
            &R621GK_CODE[8][0x4B..0x52],
            &[0xC7, 0x40, 0x24, 0x00, 0x00, 0x00, 0x00]
        );
        assert_eq!(&R621GK_CODE[8][0x55..0x5A], &[0xBE, 0x68, 0xA2, 0x5B, 0x00]);
        assert_eq!(&R621GK_CODE[8][0x5A..0x5D], &[0x8D, 0x78, 0x3C]);
        assert_eq!(&R621GK_CODE[8][0x5D..0x5F], &[0xF3, 0xA5]);
        assert_eq!(
            &R621GK_CODE[8][0x62..0x69],
            &[0xC7, 0x40, 0x18, 0x00, 0x00, 0x00, 0x00]
        );
    }

    #[test]
    fn r621gk_4fabf0_reg_query_and_slash_to_backslash() {
        assert_eq!(R621GK_4FABF0_IAT_VA, 0x0058_F49C);
        assert_eq!(
            R621GK_4FABF0_IAT,
            [
                0x76DF_F080,
                0x76DF_F080,
                0x76DF_F080,
                0x76DF_F080,
                0x76DF_F080,
                0x76B6_F080,
                0x76B6_F080
            ]
        );
        assert_eq!(R621GK_4FABF0_FORWARD_SLASH, b'/');
        assert_eq!(R621GK_4FABF0_BACKSLASH, b'\\');
        assert_eq!(
            R621GK_4FABF0_DUMP_REG_PATH.len(),
            R621GK_4FABF0_DUMP_REG_PATH_LEN
        );
        assert!(!R621GK_4FABF0_DUMP_REG_PATH.as_bytes().contains(&b'/'));

        fn fix(buf: &mut [u8]) -> u32 {
            let mut i = 0usize;
            loop {
                let b = buf[i];
                if b == b'/' {
                    buf[i] = b'\\';
                    i += 1;
                } else if b == 0 {
                    return 1;
                } else {
                    i += 1;
                }
            }
        }
        let mut b = *b"a/b/c\0";
        assert_eq!(fix(&mut b), 1);
        assert_eq!(&b[..5], b"a\\b\\c");
        assert_eq!(b[5], 0);
        let mut b = *b"plain\0";
        assert_eq!(fix(&mut b), 1);
        assert_eq!(&b[..6], b"plain\0");
        let mut b = *b"/\0";
        assert_eq!(fix(&mut b), 1);
        assert_eq!(&b[..2], b"\\\0");
        let mut reg = R621GK_4FABF0_DUMP_REG_PATH.as_bytes().to_vec();
        reg.push(0);
        assert_eq!(fix(&mut reg), 1);
        assert_eq!(
            &reg[..R621GK_4FABF0_DUMP_REG_PATH_LEN],
            R621GK_4FABF0_DUMP_REG_PATH.as_bytes()
        );

        assert_eq!(
            &R621GK_CODE[9][0x27..0x2E],
            &[0x2E, 0xFF, 0x15, 0x9C, 0xF4, 0x58, 0x00]
        );
        assert_eq!(&R621GK_CODE[9][0x35..0x37], &[0xB2, 0x2F]);
        assert_eq!(&R621GK_CODE[9][0x39..0x3B], &[0x3A, 0xC2]);
        assert_eq!(&R621GK_CODE[9][0x3D..0x3F], &[0x3C, 0x00]);
        assert_eq!(&R621GK_CODE[9][0x5B..0x5E], &[0xC6, 0x00, 0x5C]);
        assert_eq!(&R621GK_CODE[9][0x60..0x65], &[0xB8, 0x01, 0x00, 0x00, 0x00]);
        assert_eq!(&R621GK_CODE[9][0x6A..0x6C], &[0x31, 0xC0]);
    }

    #[test]
    fn r621gk_56ac40_rejects_wildcards_and_returns_file_attributes() {
        assert_eq!(R621GK_56AC40_IAT_VA, 0x0058_F504);
        assert_eq!(
            R621GK_56AC40_IAT,
            [
                0x761A_3450,
                0x761A_3450,
                0x761A_3450,
                0x761A_3450,
                0x761A_3450,
                0x7673_3450,
                0x7673_3450
            ]
        );
        assert_eq!(R621GK_56AC40_STAR, b'*');
        assert_eq!(R621GK_56AC40_QUESTION, b'?');
        assert_eq!(R621GK_56AC40_FIND_DATA_BYTES, 0x140);
        assert_eq!(R621GK_56AC40_INVALID, -1);

        fn step(name: &str, find_ret: i32, attr: u32) -> i32 {
            if name.bytes().any(|b| b == b'*' || b == b'?') {
                return -1;
            }
            if find_ret == -1 {
                -1
            } else {
                attr as i32
            }
        }
        assert_eq!(step("*.txt", 0, 0x20), -1);
        assert_eq!(step("a?.txt", 0, 0x20), -1);
        assert_eq!(step("PLAIN.TXT", 0, 0x20), 0x20);
        assert_eq!(step("PLAIN.TXT", -1, 0x20), -1);

        assert_eq!(&R621GK_CODE[10][0x0C..0x0E], &[0xB2, 0x2A]);
        assert_eq!(&R621GK_CODE[10][0x2C..0x2E], &[0xB2, 0x3F]);
        assert_eq!(
            &R621GK_CODE[10][0x4C..0x51],
            &[0xB8, 0xFF, 0xFF, 0xFF, 0xFF]
        );
        assert_eq!(
            &R621GK_CODE[10][0x57..0x5E],
            &[0x2E, 0xFF, 0x15, 0x04, 0xF5, 0x58, 0x00]
        );
        assert_eq!(&R621GK_CODE[10][0x5E..0x61], &[0x83, 0xF8, 0xFF]);
        assert_eq!(&R621GK_CODE[10][0x63..0x66], &[0x8B, 0x04, 0x24]);
        assert_eq!(
            &R621GK_CODE[10][0x66..0x6C],
            &[0x81, 0xC4, 0x40, 0x01, 0x00, 0x00]
        );
    }

    #[test]
    fn r621gk_444220_aborts_on_global_or_probe_result() {
        assert_eq!(R621GK_444220_GLOBAL_VA, 0x0082_581C);
        assert_eq!(R621GK_444220_GLOBAL, [0u32; 7]);
        assert_eq!(R621GK_444220_CALL_SEQUENCE.len(), 9);
        assert_eq!(R621GK_444220_CALL_SEQUENCE[0], 0x004F_7340);
        assert_eq!(R621GK_444220_CALL_SEQUENCE[5], 0x0044_58B0);
        assert_eq!(R621GK_444220_CALL_SEQUENCE[8], 0x004F_7340);

        fn run(global_at: [bool; 4], mid_ret: u32, global_after: bool) -> (u32, Vec<u32>) {
            let mut calls = Vec::new();
            calls.push(0x004F_7340u32);
            if global_at[0] {
                return (1, calls);
            }
            calls.push(0x0050_8B90);
            calls.push(0x004F_7340);
            if global_at[1] {
                return (1, calls);
            }
            calls.push(0x0044_5380);
            calls.push(0x004F_7340);
            if global_at[2] {
                return (1, calls);
            }
            calls.push(0x0044_58B0);
            if mid_ret != 0 {
                return (1, calls);
            }
            calls.push(0x004F_7340);
            if global_at[3] {
                return (1, calls);
            }
            calls.push(0x0044_EFA0);
            calls.push(0x004F_7340);
            if global_after {
                return (1, calls);
            }
            (0, calls)
        }
        let (r, c) = run([false; 4], 0, false);
        assert_eq!(r, 0);
        assert_eq!(c, R621GK_444220_CALL_SEQUENCE.to_vec());
        let (r, c) = run([true, false, false, false], 0, false);
        assert_eq!((r, c), (1, vec![0x004F_7340]));
        let (r, c) = run([false; 4], 1, false);
        assert_eq!(r, 1);
        assert_eq!(c, R621GK_444220_CALL_SEQUENCE[..6].to_vec());
        let (r, c) = run([false, false, false, true], 0, false);
        assert_eq!(r, 1);
        assert_eq!(c, R621GK_444220_CALL_SEQUENCE[..7].to_vec());
        let (r, c) = run([false; 4], 0, true);
        assert_eq!(r, 1);
        assert_eq!(c.len(), 9);

        for &off in &R621GK_444220_GLOBAL_CMP_OFFSETS {
            assert_eq!(
                &R621GK_CODE[11][off..off + 7],
                &[0x83, 0x3D, 0x1C, 0x58, 0x82, 0x00, 0x00]
            );
        }
        assert_eq!(
            &R621GK_CODE[11][0x60..0x69],
            &[0xA1, 0x1C, 0x58, 0x82, 0x00, 0x85, 0xC0, 0x74, 0x05]
        );
        assert_eq!(
            &R621GK_CODE[11][0x69..0x6E],
            &[0xB8, 0x01, 0x00, 0x00, 0x00]
        );
    }

    #[test]
    fn r621gk_4b7d70_steps_counter_once_per_now_tick() {
        assert_eq!(R621GK_4B7D70_NOW_VA, 0x009E_6D54);
        assert_eq!(
            R621GK_4B7D70_NOW,
            [4066, 3960, 3962, 4527, 4527, 2328, 5712]
        );
        assert_eq!(R621GK_4B7D70_COUNTER_OFF, 0xD4);
        assert_eq!(R621GK_4B7D70_STAMP_OFF, 0xDC);
        assert_eq!(R621GK_4B7D70_DEC, 16);
        assert_eq!(R621GK_4B7D70_MAX, 255);

        fn step(counter: &mut i32, stamp: &mut u32, now: u32) -> bool {
            if now != *stamp {
                let mut v = *counter - R621GK_4B7D70_DEC;
                if v < 0 {
                    v = 0;
                } else if v > R621GK_4B7D70_MAX {
                    v = R621GK_4B7D70_MAX;
                }
                *counter = v;
                *stamp = now;
            }
            *counter == 0
        }
        let mut counter = 100i32;
        let mut stamp = 0u32;
        for &now in &R621GK_4B7D70_NOW {
            assert!(!step(&mut counter, &mut stamp, now));
        }
        assert_eq!((counter, stamp), (4, 5712));
        assert!(!step(&mut counter, &mut stamp, 5712));
        assert_eq!(counter, 4);
        assert!(step(&mut counter, &mut stamp, 6000));
        assert_eq!((counter, stamp), (0, 6000));
        assert!(step(&mut counter, &mut stamp, 6000));
        let mut c = 10i32;
        let mut s = 0u32;
        assert!(step(&mut c, &mut s, 1));
        assert_eq!(c, 0);
        let mut c = 300i32;
        let mut s = 0u32;
        assert!(!step(&mut c, &mut s, 1));
        assert_eq!(c, 255);
        assert!(!step(&mut c, &mut s, 2));
        assert_eq!(c, 239);

        assert_eq!(
            &R621GK_CODE[12][0x0A..0x0F],
            &[0xA1, 0x54, 0x6D, 0x9E, 0x00]
        );
        assert_eq!(
            &R621GK_CODE[12][0x18..0x1E],
            &[0x3B, 0x82, 0xDC, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R621GK_CODE[12][0x23..0x29],
            &[0x8B, 0x80, 0xD4, 0x00, 0x00, 0x00]
        );
        assert_eq!(&R621GK_CODE[12][0x29..0x2C], &[0x83, 0xE8, 0x10]);
        assert_eq!(
            &R621GK_CODE[12][0x34..0x39],
            &[0x3D, 0xFF, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R621GK_CODE[12][0x3B..0x40],
            &[0xB8, 0xFF, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R621GK_CODE[12][0x43..0x49],
            &[0x89, 0x82, 0xD4, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R621GK_CODE[12][0x4F..0x55],
            &[0x89, 0x82, 0xDC, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R621GK_CODE[12][0x58..0x5F],
            &[0x83, 0xB8, 0xD4, 0x00, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R621GK_CODE[12][0x61..0x66],
            &[0xB8, 0x01, 0x00, 0x00, 0x00]
        );
        assert_eq!(&R621GK_CODE[12][0x6B..0x6D], &[0x31, 0xC0]);
    }

    #[test]
    fn r621gk_4e0550_matches_device_name_and_calls_handler() {
        assert_eq!(R621GK_4E0550_STR_TABLE_VA, 0x005B_C9A4);
        assert_eq!(R621GK_4E0550_FN_TABLE_VA, 0x005B_C9A8);
        assert_eq!(R621GK_4E0550_COUNT, 14);
        assert_eq!(R621GK_4E0550_STRIDE, 8);
        assert_eq!(R621GK_4E0550_DEV_TABLE_VA, 0x007C_3E88);
        assert_eq!(R621GK_4E0550_DEV_STRIDE, 136);
        assert_eq!(R621GK_4E0550_DEV_NAME_OFF, 4);
        assert_eq!(
            R621GK_4E0550_DEV_TABLE_VA + 13 * R621GK_4E0550_DEV_STRIDE,
            0x007C_4570
        );
        assert_eq!(R621GK_4E0550_DEV0_FLAG, 1);
        assert_eq!(R621GK_4E0550_DEV_OTHER_FLAGS, [0u32; 13]);
        assert_eq!(R621GK_4E0550_DEV0_NAME, "Wireless Link ");
        assert_eq!(R621GK_4E0550_NAMES[0], "Microsoft SideWinder game pad");
        assert_eq!(R621GK_4E0550_NAMES[13], "Saitek Cyborg 3D Digital Stick");
        assert_eq!(R621GK_4E0550_HANDLERS[0], 0x004E_05D0);
        assert_eq!(R621GK_4E0550_HANDLERS[8], 0x004E_0B90);
        assert_eq!(R621GK_4E0550_HANDLERS[11], 0x004E_1130);
        assert_eq!(R621GK_4E0550_HANDLERS[13], 0x004E_1250);
        let mut hs = R621GK_4E0550_HANDLERS.to_vec();
        hs.sort_unstable();
        hs.dedup();
        assert_eq!(hs.len(), 14);

        fn step(dev_name: &str) -> (u32, Option<(u32, usize)>) {
            for i in 0..R621GK_4E0550_COUNT {
                if dev_name.contains(R621GK_4E0550_NAMES[i]) {
                    return (1, Some((R621GK_4E0550_HANDLERS[i], i)));
                }
            }
            (0, None)
        }
        assert_eq!(step(R621GK_4E0550_DEV0_NAME), (0, None));
        assert_eq!(
            step("Microsoft SideWinder game pad (1)"),
            (1, Some((0x004E_05D0, 0)))
        );
        assert_eq!(
            step("Logitech WingMan Force Feedback"),
            (1, Some((0x004E_0B90, 8)))
        );
        assert_eq!(step("CH Steering Wheel"), (1, Some((0x004E_1130, 11))));
        assert_eq!(
            step("Saitek Cyborg 3D Digital Stick"),
            (1, Some((0x004E_1250, 13)))
        );
        assert_eq!(step("Unknown pad"), (0, None));

        assert_eq!(
            &R621GK_CODE[13][0x0D..0x14],
            &[0xC7, 0x45, 0xFC, 0x0E, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R621GK_CODE[13][0x2C..0x33],
            &[0x8B, 0x14, 0xD5, 0xA4, 0xC9, 0x5B, 0x00]
        );
        assert_eq!(&R621GK_CODE[13][0x38..0x3B], &[0xC1, 0xE0, 0x04]);
        assert_eq!(&R621GK_CODE[13][0x3D..0x40], &[0xC1, 0xE0, 0x03]);
        assert_eq!(
            &R621GK_CODE[13][0x40..0x45],
            &[0x05, 0x88, 0x3E, 0x7C, 0x00]
        );
        assert_eq!(&R621GK_CODE[13][0x45..0x48], &[0x83, 0xC0, 0x04]);
        assert_eq!(&R621GK_CODE[13][0x4D..0x4F], &[0x85, 0xC0]);
        assert_eq!(
            &R621GK_CODE[13][0x5A..0x61],
            &[0xFF, 0x14, 0xCD, 0xA8, 0xC9, 0x5B, 0x00]
        );
        assert_eq!(
            &R621GK_CODE[13][0x61..0x66],
            &[0xB8, 0x01, 0x00, 0x00, 0x00]
        );
    }
}
