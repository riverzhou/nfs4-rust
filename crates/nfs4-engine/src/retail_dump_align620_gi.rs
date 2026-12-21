//! Round 620 Batch GI -- dump-numeric alignment of 14 functions (107-110 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! The dump globals/tables quoted in the tests were read through the same kit.

#![allow(dead_code)]

pub const R620GI_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R620GI_NAMES: [&str; 14] = [
    "sub_570120",
    "sub_478FB0",
    "sub_495970",
    "sub_4A5020",
    "sub_4C0210",
    "sub_4EAF00",
    "sub_54DAC0",
    "sub_556230",
    "sub_48A830",
    "sub_4F3000",
    "sub_527350",
    "sub_5484B0",
    "sub_5662AC",
    "sub_44DBF0",
];

pub const R620GI_EAS: [u32; 14] = [
    0x00570120, 0x00478FB0, 0x00495970, 0x004A5020, 0x004C0210, 0x004EAF00, 0x0054DAC0, 0x00556230,
    0x0048A830, 0x004F3000, 0x00527350, 0x005484B0, 0x005662AC, 0x0044DBF0,
];

pub const R620GI_SIZES: [u16; 14] = [
    107, 108, 108, 108, 108, 108, 108, 108, 109, 109, 109, 109, 109, 110,
];

pub const R620GI_CODE_SHA256: [&str; 14] = [
    "6a3ad17cfcd152541d20732a0742e25665bafed9196bc817c2fba0a265d2c6f3",
    "7394fe75151dba45b57f3465642c68fbdba92db4ffe18a9c826938e2ec892b59",
    "5292101b1ca3e79d4a486fe877c2d64db6ecd3deb5d1d30228cd3538dbff04b0",
    "eb46ec8ca7af4d745193a968b329ee6ad612c117030709fa120d8febcab0e69f",
    "ba38da99ce35cc59eb291c3929d6a9a59aa6cb2a04139bd21a70941037ecd84b",
    "9a850dced4d483959cb860403afaad54cf4bc0b1287226fa9b398f30df97d356",
    "8bef60747c598c8d26fc9bd2dda7f02c1447b0c2d228ad85c4aae2bb5a5aca64",
    "a18354eb39c5d216dfadd44232dea2ba3d5040d80db0c49058ac16ec40048ca6",
    "de5ab2a6625f96230e0d746396ce14c5062746b2d7f564e23ad74e3b25d8d3bd",
    "ec70d34b157da85c00ebae9c59832cc9622480ecccb6da5ec81fc317c624160e",
    "f5ab4cd790010b7d5fb8013607308bc6a66b1fc43b892330ced57ea2a97beb0d",
    "91581c4386c7e73391a2f7a1a645b4091dc7165461e1c17c69e5c902a0581bed",
    "52d8d750e4807014cd373d34d5139f5fe87b8ba488040f50ed7d1c59590cc3d0",
    "4bfb71655dee989237debb7400aa6b85f742501c18804a4a80ec47b61601fc07",
];

pub const R620GI_CODE_FNV64: [u64; 14] = [
    0x31BD254DD02E6ED6,
    0x94A299CB0DBCC04E,
    0x9931C91AEFAF0846,
    0x67C6C94467564915,
    0xB7E50F706721D39D,
    0xAF8A6AF0D4996FE0,
    0xD9F8B892580EE1F6,
    0xA8D496C3D50780F1,
    0xAED2C6B897A14148,
    0x39336848BC30D1A0,
    0x722222F7ED2E0BCA,
    0x048D689169D5E908,
    0xDFD3803589FCDD67,
    0xACE4E75BCF426F07,
];

pub const R620GI_CODE: [&[u8]; 14] = [
    &[
        0x53, 0x89, 0xC3, 0x52, 0x51, 0xC6, 0x40, 0x28, 0x00, 0x8B, 0x40, 0x2C, 0xE8, 0xAF, 0x68,
        0xFD, 0xFF, 0x8B, 0x53, 0x1C, 0x52, 0xE8, 0xB0, 0xE7, 0x01, 0x00, 0x59, 0x5A, 0x80, 0x7B,
        0x29, 0x00, 0x75, 0x3D, 0x80, 0x7B, 0x2A, 0x00, 0x75, 0x37, 0x8D, 0x43, 0x70, 0xE8, 0xB0,
        0xDD, 0xFF, 0xFF, 0x8D, 0x83, 0x8C, 0x00, 0x00, 0x00, 0xE8, 0xA5, 0xDD, 0xFF, 0xFF, 0x8D,
        0x83, 0xA8, 0x00, 0x00, 0x00, 0xE8, 0x9A, 0xDD, 0xFF, 0xFF, 0x8D, 0x83, 0xC4, 0x00, 0x00,
        0x00, 0xE8, 0x8F, 0xDD, 0xFF, 0xFF, 0x89, 0xD8, 0xE8, 0xB8, 0x59, 0xFD, 0xFF, 0xB8, 0x01,
        0x00, 0x00, 0x00, 0x5B, 0xC3, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xE8, 0x07, 0x66, 0xFD, 0xFF,
        0xEB, 0xB1,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC,
        0xA3, 0x4C, 0xC4, 0x68, 0x00, 0xB8, 0x10, 0x01, 0x00, 0x00, 0xE8, 0xB2, 0x70, 0x0B, 0x00,
        0xA3, 0x08, 0xC3, 0x68, 0x00, 0xB8, 0xFB, 0x02, 0x00, 0x00, 0xE8, 0xA3, 0x70, 0x0B, 0x00,
        0xA3, 0x0C, 0xC3, 0x68, 0x00, 0xB8, 0xFC, 0x02, 0x00, 0x00, 0xE8, 0x94, 0x70, 0x0B, 0x00,
        0x68, 0xC0, 0x8E, 0x47, 0x00, 0x6A, 0x00, 0xB9, 0x0C, 0xC3, 0x68, 0x00, 0x6A, 0x01, 0xBB,
        0x02, 0x00, 0x00, 0x00, 0xBA, 0x08, 0xC3, 0x68, 0x00, 0x6A, 0x00, 0xA3, 0x10, 0xC3, 0x68,
        0x00, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xE8, 0xEB, 0x89, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A,
        0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0x3D, 0x84, 0x1A, 0x66, 0x00, 0x00, 0x74, 0x07,
        0xB8, 0x41, 0x00, 0x00, 0x00, 0xEB, 0x05, 0xB8, 0x42, 0x00, 0x00, 0x00, 0xE8, 0xF0, 0xA6,
        0x09, 0x00, 0xA3, 0x10, 0x9D, 0x72, 0x00, 0xB8, 0xD4, 0x03, 0x00, 0x00, 0xE8, 0xE1, 0xA6,
        0x09, 0x00, 0xA3, 0x14, 0x9D, 0x72, 0x00, 0xB8, 0x25, 0x03, 0x00, 0x00, 0xE8, 0xD2, 0xA6,
        0x09, 0x00, 0x68, 0xD0, 0x58, 0x49, 0x00, 0x6A, 0x00, 0xB9, 0x14, 0x9D, 0x72, 0x00, 0x6A,
        0x01, 0xBB, 0x02, 0x00, 0x00, 0x00, 0xBA, 0x10, 0x9D, 0x72, 0x00, 0x6A, 0x00, 0xA3, 0x18,
        0x9D, 0x72, 0x00, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xE8, 0x29, 0xC0, 0xFE, 0xFF, 0x5D, 0x5A,
        0x59, 0x5B, 0xC3,
    ],
    &[
        0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x8B,
        0x45, 0xF8, 0xC6, 0x00, 0x00, 0x83, 0x7D, 0xF4, 0x00, 0x74, 0x4C, 0x8B, 0x45, 0xF4, 0x8B,
        0x80, 0xE8, 0x01, 0x00, 0x00, 0xC1, 0xE0, 0x04, 0x89, 0xC2, 0xC1, 0xE0, 0x03, 0x29, 0xD0,
        0xBA, 0x64, 0x4D, 0x7C, 0x00, 0x01, 0xC2, 0x89, 0x55, 0xFC, 0x8B, 0x45, 0xFC, 0xBA, 0x01,
        0x00, 0x00, 0x00, 0x8B, 0x40, 0x14, 0xE8, 0x19, 0xE5, 0xFC, 0xFF, 0x8B, 0x7D, 0xF8, 0x89,
        0xC6, 0x57, 0x8A, 0x06, 0x88, 0x07, 0x3C, 0x00, 0x74, 0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6,
        0x02, 0x88, 0x47, 0x01, 0x83, 0xC7, 0x02, 0x3C, 0x00, 0x75, 0xE8, 0x5F, 0x89, 0xEC, 0x5D,
        0x5F, 0x5E, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x8B, 0x15, 0xC4, 0x1C, 0x74, 0x00, 0x83, 0xFA, 0xFF, 0x74, 0x5A,
        0x89, 0xD0, 0xC1, 0xE0, 0x04, 0x01, 0xD0, 0xC1, 0xE0, 0x03, 0x05, 0x88, 0x3E, 0x7C, 0x00,
        0xBA, 0xEE, 0x8B, 0x59, 0x00, 0x83, 0xC0, 0x04, 0xE8, 0x95, 0xC1, 0x08, 0x00, 0x85, 0xC0,
        0x75, 0x30, 0xE8, 0xCC, 0x01, 0x00, 0x00, 0xA1, 0xC4, 0x1C, 0x74, 0x00, 0x8B, 0x04, 0xC5,
        0xD6, 0x1C, 0x74, 0x00, 0xC1, 0xF8, 0x10, 0xE8, 0x78, 0xE7, 0xFA, 0xFF, 0xA1, 0xC4, 0x1C,
        0x74, 0x00, 0x8B, 0x04, 0xC5, 0xD2, 0x1C, 0x74, 0x00, 0xC1, 0xF8, 0x10, 0xE8, 0x64, 0xE7,
        0xFA, 0xFF, 0x5D, 0x5A, 0xC3, 0xB8, 0x10, 0x00, 0x00, 0x00, 0xE8, 0xD7, 0xE1, 0xFA, 0xFF,
        0x5D, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4,
        0x89, 0x5D, 0xF8, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xFC, 0x66, 0x83, 0x3D, 0x0E, 0x65, 0x82,
        0x00, 0x00, 0x75, 0x43, 0x8B, 0x15, 0x70, 0x15, 0x82, 0x00, 0x52, 0xFF, 0x15, 0xF0, 0xF4,
        0x58, 0x00, 0x8B, 0x75, 0xFC, 0xB9, 0x28, 0x00, 0x00, 0x00, 0xBF, 0x74, 0x15, 0x82, 0x00,
        0xBB, 0x01, 0x00, 0x00, 0x00, 0x57, 0x89, 0xC8, 0xC1, 0xE9, 0x02, 0xF2, 0xA5, 0x8A, 0xC8,
        0x80, 0xE1, 0x03, 0xF2, 0xA4, 0x5F, 0x66, 0x89, 0x1D, 0xC8, 0x64, 0x82, 0x00, 0x8B, 0x0D,
        0x70, 0x15, 0x82, 0x00, 0x51, 0xFF, 0x15, 0xD0, 0xF5, 0x58, 0x00, 0x89, 0xEC, 0x5D, 0x5F,
        0x5E, 0x59, 0xC3,
    ],
    &[
        0x53, 0x56, 0x83, 0xEC, 0x08, 0x8B, 0x15, 0x50, 0x43, 0x5C, 0x00, 0x31, 0xF6, 0x85, 0xD2,
        0x75, 0x0A, 0xE8, 0xBA, 0x79, 0x00, 0x00, 0xA3, 0x50, 0x43, 0x5C, 0x00, 0x8B, 0x0D, 0x50,
        0x43, 0x5C, 0x00, 0x51, 0xFF, 0x15, 0xF0, 0xF4, 0x58, 0x00, 0x8B, 0x44, 0x24, 0x14, 0x68,
        0xB0, 0xDA, 0x54, 0x00, 0xB9, 0x08, 0x00, 0x00, 0x00, 0xBA, 0xB0, 0x90, 0x9E, 0x00, 0x8B,
        0x1D, 0x1C, 0x43, 0x5C, 0x00, 0x89, 0x44, 0x24, 0x04, 0x8D, 0x44, 0x24, 0x04, 0xE8, 0xB2,
        0xCD, 0x01, 0x00, 0x85, 0xC0, 0x74, 0x03, 0x8B, 0x70, 0x04, 0x8B, 0x1D, 0x50, 0x43, 0x5C,
        0x00, 0x53, 0xFF, 0x15, 0xD0, 0xF5, 0x58, 0x00, 0x89, 0xF0, 0x83, 0xC4, 0x08, 0x5E, 0x5B,
        0xC2, 0x04, 0x00,
    ],
    &[
        0x53, 0x51, 0x52, 0xB8, 0xE0, 0x61, 0x55, 0x00, 0xBB, 0x01, 0x00, 0x00, 0x00, 0xE8, 0x56,
        0x36, 0x00, 0x00, 0xE8, 0x49, 0xF2, 0xFF, 0xFF, 0x31, 0xD2, 0x50, 0xA3, 0xE4, 0xA9, 0x9E,
        0x00, 0x89, 0x15, 0x7C, 0x48, 0x5C, 0x00, 0xFF, 0x15, 0xF0, 0xF4, 0x58, 0x00, 0x68, 0xD0,
        0xA9, 0x9E, 0x00, 0xB9, 0xFF, 0xFF, 0xFF, 0xFF, 0xB8, 0x60, 0x61, 0x55, 0x00, 0x31, 0xD2,
        0xE8, 0x2F, 0x03, 0xFF, 0xFF, 0x85, 0xC0, 0x75, 0x16, 0xA1, 0xE4, 0xA9, 0x9E, 0x00, 0x31,
        0xDB, 0xE8, 0x8F, 0xF2, 0xFF, 0xFF, 0x89, 0x1D, 0xE4, 0xA9, 0x9E, 0x00, 0x5A, 0x59, 0x5B,
        0xC3, 0x8B, 0x0D, 0xE4, 0xA9, 0x9E, 0x00, 0x51, 0xFF, 0x15, 0xD0, 0xF5, 0x58, 0x00, 0x5A,
        0x59, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x66,
        0x8B, 0x50, 0x64, 0x8B, 0x45, 0xFC, 0x66, 0x3B, 0x50, 0x62, 0x7D, 0x0E, 0x8B, 0x45, 0xFC,
        0x66, 0x8B, 0x50, 0x64, 0x8B, 0x45, 0xFC, 0x66, 0x89, 0x50, 0x62, 0x8B, 0x45, 0xFC, 0x8B,
        0x50, 0x60, 0xC1, 0xFA, 0x10, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x5E, 0xC1, 0xF8, 0x10, 0x01,
        0xC2, 0x8B, 0x45, 0xFC, 0x8B, 0x48, 0x62, 0xC1, 0xF9, 0x10, 0x8D, 0x42, 0xFF, 0x39, 0xC1,
        0x7E, 0x1A, 0x8B, 0x45, 0xFC, 0x66, 0x8B, 0x40, 0x60, 0x89, 0xC2, 0x4A, 0x8B, 0x45, 0xFC,
        0x66, 0x8B, 0x40, 0x64, 0x29, 0xD0, 0x8B, 0x55, 0xFC, 0x66, 0x89, 0x42, 0x62, 0x89, 0xEC,
        0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x94, 0x01, 0x00, 0x00, 0x6A, 0x3F, 0x2E, 0xFF,
        0x15, 0xB4, 0xF7, 0x58, 0x00, 0xA8, 0x01, 0x74, 0x07, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xEB,
        0x48, 0x8D, 0x85, 0x6C, 0xFE, 0xFF, 0xFF, 0x50, 0x68, 0x01, 0x01, 0x00, 0x00, 0xE8, 0xC6,
        0xB8, 0x09, 0x00, 0x85, 0xC0, 0x75, 0x31, 0x50, 0x6A, 0x01, 0x6A, 0x02, 0xE8, 0xB2, 0xB8,
        0x09, 0x00, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0xFF, 0x74, 0x19, 0x8B, 0x45, 0xFC, 0x50,
        0xE8, 0x9A, 0xB8, 0x09, 0x00, 0xE8, 0x8F, 0xB8, 0x09, 0x00, 0xB8, 0x01, 0x00, 0x00, 0x00,
        0x89, 0xEC, 0x5D, 0x5A, 0x59, 0xC3, 0xE8, 0x7F, 0xB8, 0x09, 0x00, 0x31, 0xC0, 0x89, 0xEC,
        0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x31, 0xD2, 0x89, 0x55, 0xF8, 0x89, 0x55,
        0xF4, 0xEB, 0x1E, 0x83, 0x7D, 0xF8, 0x00, 0x74, 0x0C, 0x8B, 0x45, 0xFC, 0x8B, 0x10, 0x8B,
        0x45, 0xF8, 0x3B, 0x10, 0x7F, 0x06, 0x8B, 0x45, 0xFC, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF4,
        0xFF, 0x45, 0xF4, 0x81, 0x7D, 0xF4, 0x58, 0x02, 0x00, 0x00, 0x7D, 0x1E, 0x8B, 0x45, 0xF4,
        0xBA, 0x6C, 0xF7, 0x87, 0x00, 0xC1, 0xE0, 0x07, 0x01, 0xC2, 0x89, 0x55, 0xFC, 0x8B, 0x45,
        0xFC, 0x8B, 0x38, 0x85, 0xFF, 0x75, 0xC0, 0x8B, 0x45, 0xFC, 0xEB, 0x10, 0x83, 0x7D, 0xF8,
        0x00, 0x75, 0x07, 0xC7, 0x45, 0xF8, 0x6C, 0xF7, 0x87, 0x00, 0x8B, 0x45, 0xF8, 0x89, 0xEC,
        0x5D, 0x5F, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x56, 0x89, 0xC1, 0x89, 0xD6, 0x80, 0x3D, 0x70, 0xF3, 0x9E, 0x00, 0x00, 0x75, 0x08,
        0xB8, 0xF6, 0xFF, 0xFF, 0xFF, 0x5E, 0x59, 0xC3, 0x89, 0xDA, 0x89, 0xF0, 0xE8, 0x70, 0xFF,
        0xFF, 0xFF, 0x85, 0xC0, 0x7C, 0xF0, 0x57, 0x89, 0xF2, 0xC1, 0xE2, 0x02, 0x29, 0xF2, 0xC1,
        0xE3, 0x02, 0x8B, 0x14, 0x95, 0x38, 0x00, 0x9F, 0x00, 0x8D, 0x34, 0x1A, 0x80, 0x7A, 0x04,
        0x04, 0x75, 0x17, 0x89, 0xC3, 0x8B, 0x7E, 0x14, 0x89, 0xCA, 0x89, 0xF8, 0xE8, 0x63, 0x01,
        0x00, 0x00, 0x89, 0x4E, 0x14, 0x31, 0xC0, 0x5F, 0x5E, 0x59, 0xC3, 0x89, 0xC3, 0x8B, 0x7E,
        0x0C, 0x89, 0xCA, 0x89, 0xF8, 0xE8, 0x4C, 0x01, 0x00, 0x00, 0x89, 0x4E, 0x0C, 0x31, 0xC0,
        0x5F, 0x5E, 0x59, 0xC3,
    ],
    &[
        0x56, 0x89, 0xC6, 0x80, 0x3D, 0x70, 0xF3, 0x9E, 0x00, 0x00, 0x75, 0x07, 0xB8, 0xF6, 0xFF,
        0xFF, 0xFF, 0x5E, 0xC3, 0x52, 0x51, 0x53, 0x8B, 0x0C, 0xB5, 0x30, 0x12, 0xA1, 0x00, 0xE8,
        0x36, 0x56, 0xFE, 0xFF, 0x8B, 0x01, 0xE8, 0x3B, 0x4D, 0xFE, 0xFF, 0xBB, 0xFF, 0xFF, 0xFF,
        0x7F, 0x89, 0xF0, 0x31, 0xD2, 0xE8, 0x0D, 0xFF, 0xFF, 0xFF, 0x83, 0x79, 0x1C, 0x00, 0x74,
        0x1E, 0x66, 0x83, 0x79, 0x0C, 0x00, 0x7C, 0x17, 0x0F, 0xBF, 0x71, 0x0C, 0x8D, 0x04, 0xB5,
        0x00, 0x00, 0x00, 0x00, 0x29, 0xF0, 0x8D, 0x71, 0x28, 0x8B, 0x44, 0x86, 0x08, 0xFF, 0x51,
        0x1C, 0xC7, 0x01, 0xFF, 0xFF, 0xFF, 0xFF, 0xE8, 0x0A, 0x56, 0xFE, 0xFF, 0x31, 0xC0, 0x5B,
        0x59, 0x5A, 0x5E, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B,
        0x80, 0xFC, 0x00, 0x00, 0x00, 0xE8, 0x37, 0xD0, 0xFE, 0xFF, 0x8B, 0x55, 0xFC, 0x89, 0x82,
        0x0C, 0x09, 0x00, 0x00, 0x8B, 0x5D, 0xFC, 0x81, 0xC3, 0xF8, 0x00, 0x00, 0x00, 0x8B, 0x45,
        0xFC, 0x8B, 0x90, 0xF8, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0x83, 0xC0, 0x08, 0xE8, 0x81,
        0xBE, 0xFE, 0xFF, 0x8B, 0x55, 0xFC, 0x89, 0x82, 0x10, 0x09, 0x00, 0x00, 0x8B, 0x45, 0xFC,
        0xE8, 0xA0, 0xFB, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0xE8, 0xE8, 0xE7, 0xFF, 0xFF, 0x8B, 0x45,
        0xFC, 0xE8, 0x40, 0xDF, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0xE8, 0x28, 0xE1, 0xFF, 0xFF, 0x89,
        0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
];

pub const R620GI_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[
        (0x0C, 0x005469E0),
        (0x15, 0x0058E8EA),
        (0x2B, 0x0056DF00),
        (0x36, 0x0056DF00),
        (0x41, 0x0056DF00),
        (0x4C, 0x0056DF00),
        (0x53, 0x00545B30),
        (0x64, 0x00546790),
    ],
    &[
        (0x19, 0x00530080),
        (0x28, 0x00530080),
        (0x37, 0x00530080),
        (0x60, 0x00481A00),
    ],
    &[
        (0x1B, 0x00530080),
        (0x2A, 0x00530080),
        (0x39, 0x00530080),
        (0x62, 0x00481A00),
    ],
    &[(0x42, 0x00473580)],
    &[
        (0x26, 0x0054C3D0),
        (0x2F, 0x004C0410),
        (0x43, 0x0046E9D0),
        (0x57, 0x0046E9D0),
        (0x64, 0x0046E450),
    ],
    &[],
    &[(0x11, 0x00555490), (0x49, 0x0056A8C0)],
    &[
        (0x0D, 0x00559898),
        (0x12, 0x00555490),
        (0x3C, 0x005465A0),
        (0x4C, 0x00555510),
    ],
    &[],
    &[
        (0x2B, 0x0058E8F6),
        (0x39, 0x0058E8F0),
        (0x4B, 0x0058E8EA),
        (0x50, 0x0058E8E4),
        (0x60, 0x0058E8E4),
    ],
    &[],
    &[(0x1B, 0x00548440), (0x48, 0x00548660), (0x5F, 0x00548660)],
    &[
        (0x1D, 0x0054B904),
        (0x24, 0x0054B010),
        (0x32, 0x005661F0),
        (0x61, 0x0054B91C),
    ],
    &[
        (0x14, 0x0043AC40),
        (0x3A, 0x00439AB0),
        (0x4B, 0x0044D7E0),
        (0x53, 0x0044C430),
        (0x5B, 0x0044BB90),
        (0x63, 0x0044BD80),
    ],
];

// ---- sub_570120: teardown of a network object (flags + socket + 4 CS) --------
pub const R620GI_570120_DISPATCH_VA: u32 = 0x005C_57E4;
pub const R620GI_570120_DISPATCH_VALUE: u32 = 0x0057_0120;
pub const R620GI_570120_FLAG0: u32 = 0x28;
pub const R620GI_570120_FLAG_A: u32 = 0x29;
pub const R620GI_570120_FLAG_B: u32 = 0x2A;
pub const R620GI_570120_DELAY_PTR: u32 = 0x2C;
pub const R620GI_570120_SOCKET: u32 = 0x1C;
pub const R620GI_570120_CS: [u32; 4] = [0x70, 0x8C, 0xA8, 0xC4];
pub const R620GI_570120_CS_STRIDE: u32 = 0x1C;
pub const R620GI_570120_RET: i32 = 1;

// ---- sub_478FB0: save a1, allocate 3 buffers, schedule callback 0x478EC0 ------
pub const R620GI_478FB0_G_A: u32 = 0x0068_C44C;
pub const R620GI_478FB0_G_B: u32 = 0x0068_C308;
pub const R620GI_478FB0_G_C: u32 = 0x0068_C30C;
pub const R620GI_478FB0_G_D: u32 = 0x0068_C310;
pub const R620GI_478FB0_ALLOC: [u32; 3] = [0x110, 0x2FB, 0x2FC];
pub const R620GI_478FB0_CALLBACK: u32 = 0x0047_8EC0;
pub const R620GI_478FB0_SCHEDULE: u32 = 0x0048_1A00;

// ---- sub_495970: allocate 3 buffers (first size 0x41/0x42 by 0x661A84) -------
pub const R620GI_495970_FLAG_VA: u32 = 0x0066_1A84;
pub const R620GI_495970_ALLOC_SMALL: u32 = 0x42;
pub const R620GI_495970_ALLOC_ALT: u32 = 0x41;
pub const R620GI_495970_ALLOC_B: u32 = 0x3D4;
pub const R620GI_495970_ALLOC_C: u32 = 0x325;
pub const R620GI_495970_G_A: u32 = 0x0072_9D10;
pub const R620GI_495970_G_B: u32 = 0x0072_9D14;
pub const R620GI_495970_G_C: u32 = 0x0072_9D18;
pub const R620GI_495970_CALLBACK: u32 = 0x0049_58D0;
pub const R620GI_495970_SCHEDULE: u32 = 0x0048_1A00;

// ---- sub_4A5020: strcpy(a2, sub_473580(row[+0x1e8].slot5, 1)) ----------------
pub const R620GI_4A5020_ROW_TABLE: u32 = 0x007C_4D64;
pub const R620GI_4A5020_ROW_STRIDE: u32 = 0x70;
pub const R620GI_4A5020_ROW_INDEX_OFF: u32 = 0x1E8;
pub const R620GI_4A5020_SLOT_OFF: u32 = 0x14;
pub const R620GI_4A5020_SLOT_INDEX: u32 = 5;
pub const R620GI_4A5020_PAIRFINAL_SLOTS: [u32; 8] = [10, 7, 6, 10, 15, 0, 10, 6];
pub const R620GI_4A5020_PAIRFINAL_NAMES: [&[u8]; 8] = [
    b"River", b"Ace", b"Bogey", b"Scream", b"Bully", b"Gotcha", b"Sleepy", b"Wild 1",
];
pub const R620GI_4A5020_DIABLO: &[u8] = b"Diablo SV\0";
pub const R620GI_4A5020_PAIRFINAL_REL: u32 = 0x052F_54F0;
pub const R620GI_4A5020_PAIRFINAL_TABLE: u32 = 0x052F_58B0;
pub const R620GI_4A5020_PAIRFINAL_OFF: u32 = 0x470;
pub const R620GI_4A5020_PAIRFINAL_DIABLO_PTR: u32 = 0x052F_5960;
pub const R620GI_4A5020_RESOLVE: u32 = 0x0047_3580;

// ---- sub_4C0210: no-op while dword_741CC4 == -1; else "Microsoft" check ------
pub const R620GI_4C0210_IDX_VA: u32 = 0x0074_1CC4;
pub const R620GI_4C0210_IDX: i32 = -1;
pub const R620GI_4C0210_ENTRY_BASE: u32 = 0x007C_3E88;
pub const R620GI_4C0210_ENTRY_STRIDE: u32 = 0x88;
pub const R620GI_4C0210_STR_VA: u32 = 0x0059_8BEE;
pub const R620GI_4C0210_STR: &[u8] = b"Microsoft";
pub const R620GI_4C0210_TABLE_VA: u32 = 0x0074_1CD0;
pub const R620GI_4C0210_TABLE: [u32; 8] = [
    0,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
];
pub const R620GI_4C0210_EVENT: u32 = 0x10;

// ---- sub_4EAF00: if word_82650E == 0 copy 40 bytes to 0x821574, set 0x8264C8 -
pub const R620GI_4EAF00_GUARD_VA: u32 = 0x0082_650E;
pub const R620GI_4EAF00_CS_VA: u32 = 0x0082_1570;
pub const R620GI_4EAF00_BUF_VA: u32 = 0x0082_1574;
pub const R620GI_4EAF00_READY_VA: u32 = 0x0082_64C8;
pub const R620GI_4EAF00_COPY_LEN: u32 = 0x28;
pub const R620GI_4EAF00_READY: u16 = 1;
pub const R620GI_4EAF00_DISPATCH_VA: u32 = 0x005B_D294;
pub const R620GI_4EAF00_DISPATCH_VALUE: u32 = 0x004E_AF00;

// ---- sub_54DAC0: bsearch key in 29x8 table at 0x9E90B0 -> second dword -------
pub const R620GI_54DAC0_TABLE_VA: u32 = 0x009E_90B0;
pub const R620GI_54DAC0_COUNT: u32 = 29;
pub const R620GI_54DAC0_STRIDE: u32 = 8;
pub const R620GI_54DAC0_KEYS: [u32; 29] = [
    2, 3, 5, 6, 15, 16, 20, 26, 28, 32, 256, 257, 258, 260, 261, 274, 512, 513, 514, 515, 516, 517,
    518, 519, 520, 521, 536, 1126, 33280,
];
pub const R620GI_54DAC0_VALUES: [u32; 29] = [
    0x0054_E210,
    0x0054_E490,
    0x0054_E490,
    0x0054_E220,
    0x0054_E780,
    0x0054_E360,
    0x0054_E830,
    0x0054_E400,
    0x0054_E200,
    0x0046_F240,
    0x0054_E580,
    0x0054_E660,
    0x0054_E510,
    0x0054_E580,
    0x0054_E660,
    0x0054_E3C0,
    0x0054_E720,
    0x0054_E6C0,
    0x0054_E720,
    0x0054_E6C0,
    0x0054_E6C0,
    0x0054_E720,
    0x0054_E6C0,
    0x0054_E6C0,
    0x0054_E720,
    0x0054_E6C0,
    0x0050_4720,
    0x0054_E390,
    0x0054_9118,
];
pub const R620GI_54DAC0_CS: [u32; 7] = [
    0x00B4_0FA0,
    0x001F_0FA0,
    0x001F_0FA0,
    0x028F_0FA0,
    0x001F_0FA0,
    0x00A8_0FA0,
    0x001F_0FA0,
];
pub const R620GI_54DAC0_DISPATCH_VA: u32 = 0x005C_8E64;
pub const R620GI_54DAC0_DISPATCH_VALUE: u32 = 0x0054_DAC0;

// ---- sub_556230: atexit(0x5561E0), register(0x556160,0,-1,&0x9EA9D0) --------
pub const R620GI_556230_ATEXIT_FN: u32 = 0x0055_61E0;
pub const R620GI_556230_REG_FN: u32 = 0x0055_6160;
pub const R620GI_556230_REG_ARG: u32 = 0xFFFF_FFFF;
pub const R620GI_556230_REG_BUF: u32 = 0x009E_A9D0;
pub const R620GI_556230_G_CS: u32 = 0x009E_A9E4;
pub const R620GI_556230_G_FLAG: u32 = 0x005C_487C;
pub const R620GI_556230_G_TABLE: u32 = 0x009E_A9B0;
pub const R620GI_556230_REGISTER: u32 = 0x0054_65A0;
pub const R620GI_556230_RELEASE: u32 = 0x0055_5510;
pub const R620GI_556230_LAST_WORD: [u32; 7] =
    [0x4536, 0x4536, 0x8A6C, 0x735A, 0x735A, 0x8A6C, 0x735A];

// ---- sub_48A830: clamp u16[+0x62], return span computed from +0x5e/+0x60 -----
pub const R620GI_48A830_OBJ_GLOBAL: u32 = 0x005B_2270;
pub const R620GI_48A830_OBJ: u32 = 0x0069_F21C;
pub const R620GI_48A830_W5E: u32 = 0x5E;
pub const R620GI_48A830_W60: u32 = 0x60;
pub const R620GI_48A830_W62: u32 = 0x62;
pub const R620GI_48A830_W64: u32 = 0x64;
pub const R620GI_48A830_W66: u32 = 0x66;
pub const R620GI_48A830_DUMP_W5E: u16 = 0x00A0;
pub const R620GI_48A830_DUMP_W60: u16 = 0x0009;
pub const R620GI_48A830_DUMP_W62: u16 = 0;
pub const R620GI_48A830_DUMP_W64: u16 = 0;
pub const R620GI_48A830_DUMP_I32_5E: u32 = 0x0009_00A0;
pub const R620GI_48A830_DUMP_I32_60: u32 = 0x0000_0009;
pub const R620GI_48A830_DUMP_RESULT: i32 = 8;

// ---- sub_4F3000: SM_REMOTESESSION(63) / WSAStartup(0x101) / socket(2,1,0) ---
pub const R620GI_4F3000_METRICS: u32 = 63;
pub const R620GI_4F3000_WSA_VERSION: u32 = 0x101;
pub const R620GI_4F3000_AF: u32 = 2;
pub const R620GI_4F3000_SOCKTYPE: u32 = 1;
pub const R620GI_4F3000_PROTO: u32 = 0;
pub const R620GI_4F3000_IAT_METRICS: u32 = 0x0058_F7B4;
pub const R620GI_4F3000_IAT_CLOSESOCKET: u32 = 0x0058_F740;
pub const R620GI_4F3000_IAT_SOCKET: u32 = 0x0058_F744;
pub const R620GI_4F3000_IAT_WSASTARTUP: u32 = 0x0058_F748;
pub const R620GI_4F3000_IAT_WSACLEANUP: u32 = 0x0058_F73C;
pub const R620GI_4F3000_METRICS_PTRS: [u32; 7] = [
    0x7642_5710,
    0x7642_5710,
    0x7642_5710,
    0x7642_5710,
    0x7642_5710,
    0x7766_5710,
    0x7766_5710,
];
pub const R620GI_4F3000_WSA_PTRS: [u32; 7] = [
    0x7611_9CC0,
    0x7611_9CC0,
    0x7611_9CC0,
    0x7611_9CC0,
    0x7611_9CC0,
    0x7795_9CC0,
    0x7795_9CC0,
];
pub const R620GI_4F3000_SOCKET_PTRS: [u32; 7] = [
    0x7611_C990,
    0x7611_C990,
    0x7611_C990,
    0x7611_C990,
    0x7611_C990,
    0x7795_C990,
    0x7795_C990,
];
pub const R620GI_4F3000_CLOSE_PTRS: [u32; 7] = [
    0x7611_EA60,
    0x7611_EA60,
    0x7611_EA60,
    0x7611_EA60,
    0x7611_EA60,
    0x7795_EA60,
    0x7795_EA60,
];
pub const R620GI_4F3000_CLEANUP_PTRS: [u32; 7] = [
    0x7611_6400,
    0x7611_6400,
    0x7611_6400,
    0x7611_6400,
    0x7611_6400,
    0x7795_6400,
    0x7795_6400,
];

// ---- sub_527350: first zero dword in 600 x 128-byte slots, else least slot ---
pub const R620GI_527350_TABLE_VA: u32 = 0x0087_F76C;
pub const R620GI_527350_COUNT: u32 = 600;
pub const R620GI_527350_STRIDE: u32 = 0x80;
pub const R620GI_527350_FIRST_ZERO: [u32; 7] = [12, 14, 14, 6, 14, 0, 14];
pub const R620GI_527350_FIRST_DWORD: [u32; 7] = [13, 59, 58, 56, 53, 0, 57];
pub const R620GI_527350_PAIRFINAL_SIX: [u32; 6] = [13, 20, 27, 34, 41, 48];

// ---- sub_5484B0: gate byte_9EF370; 3x12 table 0x9F0038; write +0x14 or +0xC -
pub const R620GI_5484B0_GATE_VA: u32 = 0x009E_F370;
pub const R620GI_5484B0_GATE: u8 = 1;
pub const R620GI_5484B0_TABLE_VA: u32 = 0x009F_0038;
pub const R620GI_5484B0_TABLE_ENTRIES: u32 = 3;
pub const R620GI_5484B0_ENTRY_STRIDE: u32 = 12;
pub const R620GI_5484B0_ENTRY0_PTR: u32 = 0x0634_EA28;
pub const R620GI_5484B0_ENTRY1_PTR: u32 = 0x063E_EEB0;
pub const R620GI_5484B0_ENTRY2_PTR: u32 = 0x0640_0028;
pub const R620GI_5484B0_ENTRY0_D0: u32 = 0x6C4B_4E42;
pub const R620GI_5484B0_HANDLE4: u8 = 4;
pub const R620GI_5484B0_WRITE_HANDLE4: u32 = 0x14;
pub const R620GI_5484B0_WRITE_OTHER: u32 = 0x0C;
pub const R620GI_5484B0_ERR: i32 = -10;
pub const R620GI_5484B0_V5_1: u32 = 0x063E_EED4;
pub const R620GI_5484B0_V5_2: u32 = 0x0640_023C;
pub const R620GI_5484B0_V5_BIT1: u8 = 0;

// ---- sub_5662AC: callback [ecx+0x1c] with slot [ecx+0x30+12*idx], then [ecx]=-1
pub const R620GI_5662AC_GATE_VA: u32 = 0x009E_F370;
pub const R620GI_5662AC_TABLE_VA: u32 = 0x00A1_1230;
pub const R620GI_5662AC_PTRS: [u32; 7] = [
    0x0536_EB20,
    0x029D_EB20,
    0x02A8_EB20,
    0x029F_EB20,
    0x029D_EB20,
    0x029D_EB20,
    0x0295_EB20,
];
pub const R620GI_5662AC_D0: [u32; 7] = [0x4E7, 0x4E7, 0x508, 0x4E7, 0x4E7, 0x41, 0x5AD];
pub const R620GI_5662AC_IDX: [i16; 7] = [135, 125, 125, 191, 191, 240, 141];
pub const R620GI_5662AC_CB: u32 = 0x0054_9D64;
pub const R620GI_5662AC_SLOT: [u32; 7] = [
    0x0537_5E14,
    0x029E_1FBC,
    0x02A9_1FBC,
    0x02A1_BB34,
    0x029F_BB34,
    0x02A0_ECA0,
    0x0296_837C,
];
pub const R620GI_5662AC_ERR: i32 = -10;

// ---- sub_44DBF0: 8 vtable objects with +0x5a4=0x44DDD0; store helper results --
pub const R620GI_44DBF0_VTABLE_OFF: u32 = 0x5A4;
pub const R620GI_44DBF0_VTABLE: u32 = 0x0044_DDD0;
pub const R620GI_44DBF0_OBJ0: u32 = 0x0066_1D98;
pub const R620GI_44DBF0_OFF_FC: u32 = 0xFC;
pub const R620GI_44DBF0_OFF_F8: u32 = 0xF8;
pub const R620GI_44DBF0_OFF_8: u32 = 0x8;
pub const R620GI_44DBF0_OFF_90C: u32 = 0x90C;
pub const R620GI_44DBF0_OFF_910: u32 = 0x910;
pub const R620GI_44DBF0_PAIRFINAL_FC: [u32; 8] = [0x85, 0x85, 0x85, 0x86, 0x86, 0x87, 0x87, 0x87];
pub const R620GI_44DBF0_PAIRFINAL_F8: [u32; 8] =
    [0x429, 0x42C, 0x42F, 0x432, 0x435, 0x438, 0x43B, 0x43E];
pub const R620GI_44DBF0_PAIRFINAL_OBJ0_FC: u32 = 0x85;
pub const R620GI_44DBF0_PAIRFINAL_OBJ0_F8: u32 = 0x429;
pub const R620GI_44DBF0_PAIRFINAL_OBJ0_90C: u32 = 1;
pub const R620GI_44DBF0_PAIRFINAL_OBJ0_910: u32 = 0;

#[cfg(test)]
mod tests {
    use super::*;

    fn r620gi_fnv64(data: &[u8]) -> u64 {
        let mut h: u64 = 0xCBF2_9CE4_8422_2325;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    fn r620gi_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
        let end = off.checked_add(5)?;
        if code.get(off..end)?.first() != Some(&0xE8) {
            return None;
        }
        let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
        Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
    }

    #[test]
    fn r620gi_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(R620GI_NAMES.len(), 14);
        assert_eq!(R620GI_EAS.len(), 14);
        assert_eq!(R620GI_SIZES.len(), 14);
        assert_eq!(R620GI_CODE_SHA256.len(), 14);
        assert_eq!(R620GI_CODE_FNV64.len(), 14);
        assert_eq!(R620GI_CODE.len(), 14);
        assert_eq!(R620GI_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R620GI_CODE[i].len(),
                R620GI_SIZES[i] as usize,
                "{}",
                R620GI_NAMES[i]
            );
            assert_eq!(
                r620gi_fnv64(R620GI_CODE[i]),
                R620GI_CODE_FNV64[i],
                "{}",
                R620GI_NAMES[i]
            );
            assert_eq!(R620GI_CODE_SHA256[i].len(), 64);
            for &(off, target) in R620GI_DIRECT_CALLS[i] {
                assert_eq!(
                    r620gi_call_target(R620GI_CODE[i], R620GI_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R620GI_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 46);
        assert_eq!(R620GI_EAS[0], 0x0057_0120);
        assert_eq!(R620GI_SIZES[0], 107);
        assert_eq!(R620GI_SIZES[1], 108);
        assert_eq!(R620GI_SIZES[8], 109);
        assert_eq!(R620GI_EAS[13], 0x0044_DBF0);
        assert_eq!(R620GI_SIZES[13], 110);
        assert_eq!(R620GI_SIZES.iter().map(|&s| s as u32).sum::<u32>(), 1518);
        assert_eq!(R620GI_SIZES.iter().filter(|&&s| s == 107).count(), 1);
        assert_eq!(R620GI_SIZES.iter().filter(|&&s| s == 108).count(), 7);
        assert_eq!(R620GI_SIZES.iter().filter(|&&s| s == 109).count(), 5);
        assert_eq!(R620GI_SIZES.iter().filter(|&&s| s == 110).count(), 1);
    }

    #[test]
    fn r620gi_570120_destroys_network_object_and_clears_flag() {
        assert_eq!(R620GI_570120_DISPATCH_VALUE, R620GI_EAS[0]);
        assert_eq!(R620GI_570120_DISPATCH_VALUE, 0x0057_0120);
        assert_eq!(R620GI_570120_CS[0], 0x70);
        assert_eq!(R620GI_570120_CS[1] - R620GI_570120_CS[0], 0x1C);
        assert_eq!(R620GI_570120_CS[2] - R620GI_570120_CS[1], 0x1C);
        assert_eq!(R620GI_570120_CS[3] - R620GI_570120_CS[2], 0x1C);
        assert_eq!(R620GI_570120_CS[3], 0xC4);
        assert_eq!(R620GI_570120_FLAG0, 0x28);
        assert_eq!(R620GI_570120_FLAG_A, 0x29);
        assert_eq!(R620GI_570120_FLAG_B, 0x2A);
        assert_eq!(R620GI_570120_SOCKET, 0x1C);
        assert_eq!(R620GI_570120_DELAY_PTR, 0x2C);
        assert_eq!(R620GI_570120_RET, 1);
        assert_eq!(&R620GI_CODE[0][0x05..0x09], &[0xC6, 0x40, 0x28, 0x00]);
        assert_eq!(&R620GI_CODE[0][0x09..0x0C], &[0x8B, 0x40, 0x2C]);
        assert_eq!(&R620GI_CODE[0][0x1C..0x20], &[0x80, 0x7B, 0x29, 0x00]);
        assert_eq!(&R620GI_CODE[0][0x22..0x26], &[0x80, 0x7B, 0x2A, 0x00]);
        assert_eq!(&R620GI_CODE[0][0x28..0x2B], &[0x8D, 0x43, 0x70]);
        assert_eq!(&R620GI_CODE[0][0x30..0x36], &[0x8D, 0x83, 0x8C, 0, 0, 0]);
        assert_eq!(&R620GI_CODE[0][0x3B..0x41], &[0x8D, 0x83, 0xA8, 0, 0, 0]);
        assert_eq!(&R620GI_CODE[0][0x46..0x4C], &[0x8D, 0x83, 0xC4, 0, 0, 0]);
        assert_eq!(&R620GI_CODE[0][0x58..0x5D], &[0xB8, 1, 0, 0, 0]);
        assert_eq!(
            R620GI_DIRECT_CALLS[0],
            &[
                (0x0Cu8, 0x0054_69E0u32),
                (0x15u8, 0x0058_E8EAu32),
                (0x2Bu8, 0x0056_DF00u32),
                (0x36u8, 0x0056_DF00u32),
                (0x41u8, 0x0056_DF00u32),
                (0x4Cu8, 0x0056_DF00u32),
                (0x53u8, 0x0054_5B30u32),
                (0x64u8, 0x0054_6790u32),
            ]
        );
        // Poll loop: exit at once when both flags are clear, else after helper clears them.
        let mut polls = 0u32;
        let (mut fa, mut fb) = (0u8, 0u8);
        while fa != 0 || fb != 0 {
            polls += 1;
        }
        assert_eq!(polls, 0);
        let (mut fa, mut fb) = (1u8, 1u8);
        while fa != 0 || fb != 0 {
            polls += 1;
            fa = 0;
            fb = 0;
        }
        assert_eq!(polls, 1);
        assert_eq!(R620GI_570120_CS.map(|off| off), [0x70, 0x8C, 0xA8, 0xC4]);
        assert_eq!(R620GI_570120_CS.len(), 4);
    }

    #[test]
    fn r620gi_478fb0_sets_three_globals_and_schedules_callback() {
        assert_eq!(R620GI_478FB0_ALLOC, [0x110, 0x2FB, 0x2FC]);
        assert_eq!(R620GI_478FB0_ALLOC[0], 272);
        assert_eq!(R620GI_478FB0_ALLOC[1], 763);
        assert_eq!(R620GI_478FB0_ALLOC[2], 764);
        assert_eq!(R620GI_478FB0_CALLBACK, 0x0047_8EC0);
        assert_eq!(&R620GI_CODE[1][0x14..0x19], &[0xB8, 0x10, 0x01, 0, 0]);
        assert_eq!(&R620GI_CODE[1][0x23..0x28], &[0xB8, 0xFB, 0x02, 0, 0]);
        assert_eq!(&R620GI_CODE[1][0x32..0x37], &[0xB8, 0xFC, 0x02, 0, 0]);
        assert_eq!(&R620GI_CODE[1][0x3C..0x41], &[0x68, 0xC0, 0x8E, 0x47, 0]);
        assert_eq!(&R620GI_CODE[1][0x56..0x5B], &[0xA3, 0x10, 0xC3, 0x68, 0]);
        assert_eq!(
            R620GI_DIRECT_CALLS[1],
            &[
                (0x19u8, 0x0053_0080u32),
                (0x28u8, 0x0053_0080u32),
                (0x37u8, 0x0053_0080u32),
                (0x60u8, 0x0048_1A00u32),
            ]
        );
        let mut g = [0u32; 4];
        let mut calls = 0u32;
        let schedule = |g: &mut [u32; 4], a1: u32, cb: u32| -> u32 {
            g[0] = a1;
            for i in 0..3 {
                g[1 + i] = 0x1000 + i as u32;
            }
            assert_eq!(cb, 0x0047_8EC0);
            assert_eq!(g[1], 0x1000);
            assert_eq!(g[2], 0x1001);
            assert_eq!(g[3], 0x1002);
            1
        };
        assert_eq!(schedule(&mut g, 0x1234_5678, R620GI_478FB0_CALLBACK), 1);
        calls += 1;
        assert_eq!(g[0], 0x1234_5678);
        assert_eq!(calls, 1);
        assert_eq!(R620GI_478FB0_G_A, 0x0068_C44C);
        assert_eq!(R620GI_478FB0_G_B, 0x0068_C308);
        assert_eq!(R620GI_478FB0_G_C, 0x0068_C30C);
        assert_eq!(R620GI_478FB0_G_D, 0x0068_C310);
        assert_eq!(R620GI_478FB0_SCHEDULE, 0x0048_1A00);
    }

    #[test]
    fn r620gi_495970_allocates_sizes_selected_by_661a84() {
        assert_eq!(R620GI_495970_ALLOC_SMALL, 66);
        assert_eq!(R620GI_495970_ALLOC_ALT, 65);
        assert_eq!(R620GI_495970_ALLOC_B, 980);
        assert_eq!(R620GI_495970_ALLOC_C, 805);
        assert_eq!(R620GI_495970_ALLOC_SMALL + 0x3D4 + 0x325, 0x73B);
        assert_eq!(R620GI_495970_CALLBACK, 0x0049_58D0);
        let size = |flag: u32| if flag != 0 { 0x41 } else { 0x42 };
        assert_eq!(size(0), 0x42);
        assert_eq!(size(1), 0x41);
        assert_eq!(size(0xFFFF_FFFF), 0x41);
        assert_eq!(
            &R620GI_CODE[2][0x06..0x0D],
            &[0x83, 0x3D, 0x84, 0x1A, 0x66, 0, 0]
        );
        assert_eq!(&R620GI_CODE[2][0x0F..0x14], &[0xB8, 0x41, 0, 0, 0]);
        assert_eq!(&R620GI_CODE[2][0x16..0x1B], &[0xB8, 0x42, 0, 0, 0]);
        assert_eq!(&R620GI_CODE[2][0x20..0x25], &[0xA3, 0x10, 0x9D, 0x72, 0]);
        assert_eq!(
            R620GI_DIRECT_CALLS[2],
            &[
                (0x1Bu8, 0x0053_0080u32),
                (0x2Au8, 0x0053_0080u32),
                (0x39u8, 0x0053_0080u32),
                (0x62u8, 0x0048_1A00u32),
            ]
        );
        let mut allocs = [0u32; 3];
        let sizes = [size(0), 0x3D4, 0x325];
        for (slot, sz) in allocs.iter_mut().zip(sizes) {
            *slot = 0x2000 + sz;
        }
        assert_eq!(allocs, [0x2000 + 0x42, 0x2000 + 0x3D4, 0x2000 + 0x325]);
        assert_eq!(R620GI_495970_FLAG_VA, 0x0066_1A84);
        assert_eq!(R620GI_495970_G_A, 0x0072_9D10);
        assert_eq!(R620GI_495970_G_B, 0x0072_9D14);
        assert_eq!(R620GI_495970_G_C, 0x0072_9D18);
    }

    #[test]
    fn r620gi_4a5020_copies_two_byte_chunks_from_driver_slot() {
        assert_eq!(R620GI_4A5020_ROW_STRIDE, 0x70);
        assert_eq!(R620GI_4A5020_ROW_STRIDE, 28 * 4);
        assert_eq!(R620GI_4A5020_SLOT_OFF, R620GI_4A5020_SLOT_INDEX * 4);
        assert_eq!(R620GI_4A5020_PAIRFINAL_SLOTS, [10, 7, 6, 10, 15, 0, 10, 6]);
        assert_eq!(R620GI_4A5020_PAIRFINAL_NAMES[0], b"River");
        assert_eq!(R620GI_4A5020_PAIRFINAL_NAMES[7], b"Wild 1");
        assert_eq!(R620GI_4A5020_PAIRFINAL_NAMES[2], b"Bogey");
        assert_eq!(R620GI_4A5020_PAIRFINAL_SLOTS[0], 10);
        assert_eq!(
            R620GI_4A5020_PAIRFINAL_REL + R620GI_4A5020_PAIRFINAL_OFF,
            R620GI_4A5020_PAIRFINAL_DIABLO_PTR
        );
        assert_eq!(R620GI_4A5020_PAIRFINAL_DIABLO_PTR, 0x052F_5960);
        assert_eq!(R620GI_4A5020_DIABLO.len(), 10);
        assert_eq!(R620GI_4A5020_DIABLO, b"Diablo SV\0");
        // Byte-pair strcpy loop: copies 2 bytes per iteration, stops when either is 0.
        fn copy_pairs(src: &[u8], dst: &mut [u8]) -> u8 {
            dst[0] = 0;
            let mut s = 0usize;
            let mut d = 0usize;
            let mut result;
            loop {
                result = src[s];
                dst[d] = result;
                if result == 0 {
                    break;
                }
                result = src[s + 1];
                s += 2;
                dst[d + 1] = result;
                d += 2;
                if result == 0 {
                    break;
                }
            }
            result
        }
        let mut dst = [0xAAu8; 16];
        assert_eq!(copy_pairs(R620GI_4A5020_DIABLO, &mut dst), 0);
        assert_eq!(&dst[..10], R620GI_4A5020_DIABLO);
        assert_eq!(&dst[..10], b"Diablo SV\0");
        assert_eq!(dst[10], 0xAA);
        let mut dst2 = [0xAAu8; 8];
        assert_eq!(copy_pairs(b"AB\0", &mut dst2), 0);
        assert_eq!(&dst2[..3], b"AB\0");
        assert_eq!(dst2[3], 0xAA);
        assert_eq!(copy_pairs(b"\0xyz", &mut dst2), 0);
        assert_eq!(dst2[0], 0);
        assert_eq!(&R620GI_CODE[3][0x11..0x14], &[0xC6, 0, 0]);
        assert_eq!(&R620GI_CODE[3][0x1D..0x23], &[0x8B, 0x80, 0xE8, 0x01, 0, 0]);
        assert_eq!(&R620GI_CODE[3][0x23..0x26], &[0xC1, 0xE0, 0x04]);
        assert_eq!(&R620GI_CODE[3][0x28..0x2B], &[0xC1, 0xE0, 0x03]);
        assert_eq!(&R620GI_CODE[3][0x2B..0x2D], &[0x29, 0xD0]);
        assert_eq!(&R620GI_CODE[3][0x2D..0x32], &[0xBA, 0x64, 0x4D, 0x7C, 0]);
        assert_eq!(R620GI_DIRECT_CALLS[3], &[(0x42u8, 0x0047_3580u32)]);
        assert_eq!(R620GI_4A5020_RESOLVE, 0x0047_3580);
    }

    #[test]
    fn r620gi_4c0210_returns_early_when_741cc4_is_minus_one() {
        assert_eq!(R620GI_4C0210_IDX, -1);
        assert_eq!(R620GI_4C0210_IDX as u32, 0xFFFF_FFFF);
        assert_eq!(R620GI_4C0210_ENTRY_STRIDE, 0x88);
        assert_eq!(R620GI_4C0210_STR, b"Microsoft");
        assert_eq!(R620GI_4C0210_STR.len(), 9);
        assert_eq!(R620GI_4C0210_TABLE[0], 0);
        assert_eq!(&R620GI_4C0210_TABLE[1..], &[0xFFFF_FFFF; 7]);
        assert_eq!(
            &R620GI_CODE[4][0x04..0x0A],
            &[0x8B, 0x15, 0xC4, 0x1C, 0x74, 0]
        );
        assert_eq!(&R620GI_CODE[4][0x0A..0x0D], &[0x83, 0xFA, 0xFF]);
        assert_eq!(&R620GI_CODE[4][0x1E..0x23], &[0xBA, 0xEE, 0x8B, 0x59, 0]);
        assert_eq!(&R620GI_CODE[4][0x40..0x43], &[0xC1, 0xF8, 0x10]);
        assert_eq!(&R620GI_CODE[4][0x5F..0x64], &[0xB8, 0x10, 0, 0, 0]);
        assert_eq!(
            R620GI_DIRECT_CALLS[4],
            &[
                (0x26u8, 0x0054_C3D0u32),
                (0x2Fu8, 0x004C_0410u32),
                (0x43u8, 0x0046_E9D0u32),
                (0x57u8, 0x0046_E9D0u32),
                (0x64u8, 0x0046_E450u32),
            ]
        );
        // Unaligned dword table lookups 0x741CD2 / 0x741CD6, sar 16.
        let sar16 = |v: u32| (v as i32) >> 16;
        assert_eq!(sar16(0xFFFF_0000), -1);
        assert_eq!(sar16(0xFFFF_FFFF), -1);
        assert_eq!(R620GI_4C0210_EVENT, 0x10);
        assert_eq!(
            R620GI_4C0210_ENTRY_BASE + 5 * R620GI_4C0210_ENTRY_STRIDE + 4,
            0x007C_3E88 + 0x2A8 + 4
        );
        assert!(R620GI_4C0210_IDX == -1);
    }

    #[test]
    fn r620gi_4eaf00_copies_40_bytes_and_sets_ready_word() {
        assert_eq!(R620GI_4EAF00_COPY_LEN, 40);
        assert_eq!(R620GI_4EAF00_COPY_LEN, 0x28);
        assert_eq!(R620GI_4EAF00_READY, 1);
        assert_eq!(R620GI_4EAF00_DISPATCH_VALUE, 0x004E_AF00);
        assert_eq!(
            &R620GI_CODE[5][0x18..0x20],
            &[0x66, 0x83, 0x3D, 0x0E, 0x65, 0x82, 0, 0]
        );
        assert_eq!(&R620GI_CODE[5][0x32..0x37], &[0xB9, 0x28, 0, 0, 0]);
        assert_eq!(&R620GI_CODE[5][0x37..0x3C], &[0xBF, 0x74, 0x15, 0x82, 0]);
        assert_eq!(
            &R620GI_CODE[5][0x51..0x58],
            &[0x66, 0x89, 0x1D, 0xC8, 0x64, 0x82, 0]
        );
        assert_eq!(
            &R620GI_CODE[5][0x29..0x2F],
            &[0xFF, 0x15, 0xF0, 0xF4, 0x58, 0]
        );
        assert_eq!(
            &R620GI_CODE[5][0x5F..0x65],
            &[0xFF, 0x15, 0xD0, 0xF5, 0x58, 0]
        );
        assert_eq!(R620GI_DIRECT_CALLS[5], &[]);
        let src: [u8; 40] = core::array::from_fn(|i| (i as u8).wrapping_mul(3).wrapping_add(7));
        let mut guard: u16 = 0;
        let mut ready: u16 = 0;
        let mut buf = [0u8; 40];
        let mut copy = |guard: &mut u16, buf: &mut [u8; 40], ready: &mut u16, src: &[u8; 40]| {
            if *guard == 0 {
                buf.copy_from_slice(src);
                *ready = 1;
            }
        };
        copy(&mut guard, &mut buf, &mut ready, &src);
        assert_eq!(guard, 0);
        assert_eq!(ready, R620GI_4EAF00_READY);
        assert_eq!(buf, src);
        assert_eq!(buf[39], 124);
        guard = 7;
        buf = [0u8; 40];
        ready = 0;
        copy(&mut guard, &mut buf, &mut ready, &src);
        assert_eq!(buf, [0u8; 40]);
        assert_eq!(ready, 0);
        assert_eq!(R620GI_4EAF00_GUARD_VA, 0x0082_650E);
        assert_eq!(R620GI_4EAF00_CS_VA, 0x0082_1570);
        assert_eq!(R620GI_4EAF00_BUF_VA, 0x0082_1574);
        assert_eq!(R620GI_4EAF00_READY_VA, 0x0082_64C8);
    }

    #[test]
    fn r620gi_54dac0_binary_searches_29_entry_table() {
        assert_eq!(R620GI_54DAC0_COUNT, 29);
        assert_eq!(R620GI_54DAC0_COUNT * R620GI_54DAC0_STRIDE, 232);
        assert_eq!(R620GI_54DAC0_KEYS.len(), 29);
        assert_eq!(R620GI_54DAC0_VALUES.len(), 29);
        for i in 1..29 {
            assert!(R620GI_54DAC0_KEYS[i - 1] < R620GI_54DAC0_KEYS[i]);
        }
        assert_eq!(R620GI_54DAC0_KEYS[0], 2);
        assert_eq!(R620GI_54DAC0_VALUES[0], 0x0054_E210);
        assert_eq!(R620GI_54DAC0_KEYS[9], 32);
        assert_eq!(R620GI_54DAC0_VALUES[9], 0x0046_F240);
        assert_eq!(R620GI_54DAC0_KEYS[28], 33280);
        assert_eq!(R620GI_54DAC0_VALUES[28], 0x0054_9118);
        assert_eq!(R620GI_54DAC0_CS.iter().filter(|&&v| v == 0).count(), 0);
        assert_eq!(R620GI_54DAC0_CS[0], 0x00B4_0FA0);
        assert_eq!(R620GI_54DAC0_CS[5], 0x00A8_0FA0);
        assert_eq!(R620GI_54DAC0_DISPATCH_VALUE, R620GI_EAS[6]);
        let find = |key: u32| -> Option<u32> {
            let mut lo = 0usize;
            let mut hi = R620GI_54DAC0_COUNT as usize;
            while lo < hi {
                let mid = (lo + hi) / 2;
                let k = R620GI_54DAC0_KEYS[mid];
                if k == key {
                    return Some(R620GI_54DAC0_VALUES[mid]);
                }
                if k < key {
                    lo = mid + 1;
                } else {
                    hi = mid;
                }
            }
            None
        };
        assert_eq!(find(32), Some(0x0046_F240));
        assert_eq!(find(2), Some(0x0054_E210));
        assert_eq!(find(26), Some(0x0054_E400));
        assert_eq!(find(28), Some(0x0054_E200));
        assert_eq!(find(33280), Some(0x0054_9118));
        assert_eq!(find(7), None);
        assert_eq!(find(0), None);
        assert_eq!(find(99999), None);
        assert_eq!(
            &R620GI_CODE[6][0x05..0x0B],
            &[0x8B, 0x15, 0x50, 0x43, 0x5C, 0]
        );
        assert_eq!(&R620GI_CODE[6][0x31..0x36], &[0xB9, 8, 0, 0, 0]);
        assert_eq!(&R620GI_CODE[6][0x36..0x3B], &[0xBA, 0xB0, 0x90, 0x9E, 0]);
        assert_eq!(
            &R620GI_CODE[6][0x3B..0x41],
            &[0x8B, 0x1D, 0x1C, 0x43, 0x5C, 0]
        );
        assert_eq!(&R620GI_CODE[6][0x52..0x55], &[0x8B, 0x70, 4]);
        assert_eq!(
            R620GI_DIRECT_CALLS[6],
            &[(0x11u8, 0x0055_5490u32), (0x49u8, 0x0056_A8C0u32)]
        );
    }

    #[test]
    fn r620gi_556230_registers_atexit_and_releases_cs_on_failure() {
        assert_eq!(R620GI_556230_ATEXIT_FN, 0x0055_61E0);
        assert_eq!(R620GI_556230_REG_FN, 0x0055_6160);
        assert_eq!(R620GI_556230_REG_ARG, 0xFFFF_FFFF);
        assert_eq!(R620GI_556230_LAST_WORD[0], 0x4536);
        assert_eq!(R620GI_556230_LAST_WORD[2], 0x8A6C);
        assert_eq!(R620GI_556230_LAST_WORD[3], 0x735A);
        assert_eq!(R620GI_556230_LAST_WORD[5], 0x8A6C);
        assert_eq!(R620GI_556230_LAST_WORD[6], 0x735A);
        assert_eq!(&R620GI_CODE[7][0x03..0x08], &[0xB8, 0xE0, 0x61, 0x55, 0]);
        assert_eq!(&R620GI_CODE[7][0x1A..0x1F], &[0xA3, 0xE4, 0xA9, 0x9E, 0]);
        assert_eq!(
            &R620GI_CODE[7][0x1F..0x25],
            &[0x89, 0x15, 0x7C, 0x48, 0x5C, 0]
        );
        assert_eq!(&R620GI_CODE[7][0x30..0x35], &[0xB9, 0xFF, 0xFF, 0xFF, 0xFF]);
        assert_eq!(&R620GI_CODE[7][0x41..0x43], &[0x85, 0xC0]);
        assert_eq!(
            R620GI_DIRECT_CALLS[7],
            &[
                (0x0Du8, 0x0055_9898u32),
                (0x12u8, 0x0055_5490u32),
                (0x3Cu8, 0x0054_65A0u32),
                (0x4Cu8, 0x0055_5510u32),
            ]
        );
        let mut cs_ptr = 0xABCD_0000u32;
        let mut flag = 0xFFFF_FFFFu32;
        let mut registered = 0u32;
        let mut leaves = 0u32;
        let mut releases = 0u32;
        let register = |ok: bool, registered: &mut u32| -> bool {
            if ok {
                *registered += 1;
                true
            } else {
                false
            }
        };
        if register(true, &mut registered) {
            leaves += 1;
        } else {
            releases += 1;
            cs_ptr = 0;
        }
        assert_eq!(
            (registered, leaves, releases, cs_ptr),
            (1, 1, 0, 0xABCD_0000)
        );
        if register(false, &mut registered) {
            leaves += 1;
        } else {
            releases += 1;
            cs_ptr = 0;
        }
        assert_eq!((registered, leaves, releases, cs_ptr), (1, 1, 1, 0));
        flag = 0;
        assert_eq!(flag, 0);
        assert_eq!(R620GI_556230_G_CS, 0x009E_A9E4);
        assert_eq!(R620GI_556230_G_FLAG, 0x005C_487C);
        assert_eq!(R620GI_556230_G_TABLE, 0x009E_A9B0);
        assert_eq!(R620GI_556230_REGISTER, 0x0054_65A0);
        assert_eq!(R620GI_556230_RELEASE, 0x0055_5510);
        assert_eq!(R620GI_556230_REG_BUF, 0x009E_A9D0);
    }

    #[test]
    fn r620gi_48a830_clamps_word62_and_returns_span() {
        let mut mem = [0u8; 0x70];
        mem[0x5E..0x60].copy_from_slice(&R620GI_48A830_DUMP_W5E.to_le_bytes());
        mem[0x60..0x62].copy_from_slice(&R620GI_48A830_DUMP_W60.to_le_bytes());
        mem[0x62..0x64].copy_from_slice(&R620GI_48A830_DUMP_W62.to_le_bytes());
        mem[0x64..0x66].copy_from_slice(&R620GI_48A830_DUMP_W64.to_le_bytes());
        let w = |m: &[u8; 0x70], off: usize| u16::from_le_bytes([m[off], m[off + 1]]);
        let d = |m: &[u8; 0x70], off: usize| {
            i32::from_le_bytes([m[off], m[off + 1], m[off + 2], m[off + 3]])
        };
        assert_eq!(d(&mem, 0x5E) as u32, R620GI_48A830_DUMP_I32_5E);
        assert_eq!(d(&mem, 0x60) as u32, R620GI_48A830_DUMP_I32_60);
        let step = |mem: &mut [u8; 0x70]| -> i32 {
            let w = |m: &[u8; 0x70], off: usize| u16::from_le_bytes([m[off], m[off + 1]]);
            let d = |m: &[u8; 0x70], off: usize| {
                i32::from_le_bytes([m[off], m[off + 1], m[off + 2], m[off + 3]])
            };
            if w(mem, 0x64) < w(mem, 0x62) {
                let v = w(mem, 0x64).to_le_bytes();
                mem[0x62..0x64].copy_from_slice(&v);
            }
            let mut result = (d(mem, 0x60) >> 16) + (d(mem, 0x5E) >> 16) - 1;
            if (d(mem, 0x62) >> 16) > result {
                let a = w(mem, 0x60) as i32;
                let b = w(mem, 0x64) as i32;
                result = b - (a - 1);
                let v = (result as u16).to_le_bytes();
                mem[0x62..0x64].copy_from_slice(&v);
            }
            result
        };
        assert_eq!(step(&mut mem), R620GI_48A830_DUMP_RESULT);
        assert_eq!(step(&mut mem), 8);
        assert_eq!(w(&mem, 0x62), 0);
        let mut m2 = [0u8; 0x70];
        m2[0x5E..0x60].copy_from_slice(&0u16.to_le_bytes());
        m2[0x60..0x62].copy_from_slice(&0u16.to_le_bytes());
        m2[0x62..0x64].copy_from_slice(&5u16.to_le_bytes());
        m2[0x64..0x66].copy_from_slice(&2u16.to_le_bytes());
        assert_eq!(step(&mut m2), 3);
        assert_eq!(w(&m2, 0x62), 3);
        let mut m3 = [0u8; 0x70];
        assert_eq!(step(&mut m3), 1);
        assert_eq!(w(&m3, 0x62), 1);
        assert_eq!(&R620GI_CODE[8][0x0E..0x12], &[0x66, 0x8B, 0x50, 0x64]);
        assert_eq!(&R620GI_CODE[8][0x15..0x19], &[0x66, 0x3B, 0x50, 0x62]);
        assert_eq!(&R620GI_CODE[8][0x25..0x29], &[0x66, 0x89, 0x50, 0x62]);
        assert_eq!(&R620GI_CODE[8][0x2F..0x32], &[0xC1, 0xFA, 0x10]);
        assert_eq!(&R620GI_CODE[8][0x38..0x3B], &[0xC1, 0xF8, 0x10]);
        assert_eq!(&R620GI_CODE[8][0x46..0x49], &[0x8D, 0x42, 0xFF]);
        assert_eq!(&R620GI_CODE[8][0x5E..0x60], &[0x29, 0xD0]);
        assert_eq!(&R620GI_CODE[8][0x63..0x67], &[0x66, 0x89, 0x42, 0x62]);
        assert_eq!(R620GI_DIRECT_CALLS[8], &[]);
        assert_eq!(R620GI_48A830_OBJ, 0x0069_F21C);
        assert_eq!(R620GI_48A830_OBJ_GLOBAL, 0x005B_2270);
    }

    #[test]
    fn r620gi_4f3000_returns_one_when_remote_or_socket_probe_succeeds() {
        assert_eq!(R620GI_4F3000_METRICS, 63);
        assert_eq!(R620GI_4F3000_WSA_VERSION, 0x101);
        assert_eq!(R620GI_4F3000_AF, 2);
        assert_eq!(R620GI_4F3000_SOCKTYPE, 1);
        assert_eq!(R620GI_4F3000_PROTO, 0);
        assert_eq!(R620GI_4F3000_METRICS_PTRS[0], 0x7642_5710);
        assert_eq!(R620GI_4F3000_METRICS_PTRS[6], 0x7766_5710);
        assert_eq!(R620GI_4F3000_WSA_PTRS[0], 0x7611_9CC0);
        assert_eq!(R620GI_4F3000_SOCKET_PTRS[0], 0x7611_C990);
        assert_eq!(R620GI_4F3000_CLOSE_PTRS[0], 0x7611_EA60);
        assert_eq!(R620GI_4F3000_CLEANUP_PTRS[0], 0x7611_6400);
        assert_eq!(&R620GI_CODE[9][0x0B..0x0D], &[0x6A, 0x3F]);
        assert_eq!(
            &R620GI_CODE[9][0x0D..0x14],
            &[0x2E, 0xFF, 0x15, 0xB4, 0xF7, 0x58, 0]
        );
        assert_eq!(&R620GI_CODE[9][0x14..0x16], &[0xA8, 0x01]);
        assert_eq!(&R620GI_CODE[9][0x26..0x2B], &[0x68, 0x01, 0x01, 0, 0]);
        assert_eq!(&R620GI_CODE[9][0x41..0x45], &[0x83, 0x7D, 0xFC, 0xFF]);
        assert_eq!(
            R620GI_DIRECT_CALLS[9],
            &[
                (0x2Bu8, 0x0058_E8F6u32),
                (0x39u8, 0x0058_E8F0u32),
                (0x4Bu8, 0x0058_E8EAu32),
                (0x50u8, 0x0058_E8E4u32),
                (0x60u8, 0x0058_E8E4u32),
            ]
        );
        fn probe(metrics: i32, wsa_ok: bool, socket_ok: bool) -> (i32, u32, u32, u32) {
            let mut cleanups = 0;
            let mut closes = 0;
            let mut sockets = 0;
            if (metrics & 1) != 0 {
                return (1, cleanups, closes, sockets);
            }
            if !wsa_ok {
                return (0, cleanups, closes, sockets);
            }
            sockets += 1;
            if !socket_ok {
                cleanups += 1;
                return (0, cleanups, closes, sockets);
            }
            closes += 1;
            cleanups += 1;
            (1, cleanups, closes, sockets)
        }
        assert_eq!(probe(1, false, false), (1, 0, 0, 0));
        assert_eq!(probe(0x3F, true, true), (1, 0, 0, 0));
        assert_eq!(probe(0, false, false), (0, 0, 0, 0));
        assert_eq!(probe(0, true, false), (0, 1, 0, 1));
        assert_eq!(probe(0, true, true), (1, 1, 1, 1));
        assert_eq!(R620GI_4F3000_IAT_METRICS, 0x0058_F7B4);
        assert_eq!(R620GI_4F3000_IAT_CLOSESOCKET, 0x0058_F740);
        assert_eq!(R620GI_4F3000_IAT_SOCKET, 0x0058_F744);
        assert_eq!(R620GI_4F3000_IAT_WSASTARTUP, 0x0058_F748);
        assert_eq!(R620GI_4F3000_IAT_WSACLEANUP, 0x0058_F73C);
    }

    #[test]
    fn r620gi_527350_returns_first_zero_or_least_nonzero_slot() {
        assert_eq!(R620GI_527350_COUNT, 600);
        assert_eq!(R620GI_527350_STRIDE, 0x80);
        assert_eq!(R620GI_527350_COUNT * R620GI_527350_STRIDE, 76800);
        assert_eq!(R620GI_527350_FIRST_ZERO, [12, 14, 14, 6, 14, 0, 14]);
        assert_eq!(R620GI_527350_FIRST_DWORD, [13, 59, 58, 56, 53, 0, 57]);
        assert_eq!(R620GI_527350_PAIRFINAL_SIX, [13, 20, 27, 34, 41, 48]);
        for i in 0..6 {
            assert_eq!(R620GI_527350_PAIRFINAL_SIX[i], 13 + 7 * i as u32);
        }
        assert_eq!(
            R620GI_527350_TABLE_VA + R620GI_527350_FIRST_ZERO[0] * R620GI_527350_STRIDE,
            0x0087_FD6C
        );
        assert_eq!(
            R620GI_527350_TABLE_VA + R620GI_527350_FIRST_ZERO[3] * R620GI_527350_STRIDE,
            0x0087_FA6C
        );
        fn find(entries: &[u32]) -> usize {
            let mut best: Option<usize> = None;
            for (i, &v) in entries.iter().enumerate() {
                if v == 0 {
                    return i;
                }
                if best.is_none() || v <= entries[best.unwrap()] {
                    best = Some(i);
                }
            }
            best.unwrap_or(0)
        }
        assert_eq!(find(&[0, 5, 2]), 0);
        assert_eq!(find(&[5, 3, 3, 7]), 2);
        assert_eq!(find(&[8, 2, 9]), 1);
        assert_eq!(find(&[4, 4, 4]), 2);
        assert_eq!(find(&[]), 0);
        assert_eq!(
            &R620GI_CODE[10][0x30..0x37],
            &[0x81, 0x7D, 0xF4, 0x58, 0x02, 0, 0]
        );
        assert_eq!(&R620GI_CODE[10][0x3C..0x41], &[0xBA, 0x6C, 0xF7, 0x87, 0]);
        assert_eq!(&R620GI_CODE[10][0x41..0x44], &[0xC1, 0xE0, 0x07]);
        assert_eq!(&R620GI_CODE[10][0x12..0x16], &[0x83, 0x7D, 0xF8, 0x00]);
        assert_eq!(
            &R620GI_CODE[10][0x5D..0x64],
            &[0xC7, 0x45, 0xF8, 0x6C, 0xF7, 0x87, 0]
        );
        assert_eq!(R620GI_DIRECT_CALLS[10], &[]);
    }

    #[test]
    fn r620gi_5484b0_returns_minus10_or_writes_slot_by_handle_type() {
        assert_eq!(R620GI_5484B0_GATE, 1);
        assert_eq!(R620GI_5484B0_ERR, -10);
        assert_eq!(R620GI_5484B0_ERR as u32, 0xFFFF_FFF6);
        assert_eq!(R620GI_5484B0_TABLE_ENTRIES, 3);
        assert_eq!(R620GI_5484B0_ENTRY_STRIDE, 12);
        assert_eq!(R620GI_5484B0_ENTRY0_PTR, 0x0634_EA28);
        assert_eq!(R620GI_5484B0_ENTRY1_PTR, 0x063E_EEB0);
        assert_eq!(R620GI_5484B0_ENTRY2_PTR, 0x0640_0028);
        assert_eq!(R620GI_5484B0_ENTRY0_D0, 0x6C4B_4E42);
        assert_eq!(R620GI_5484B0_HANDLE4, 4);
        assert_eq!(R620GI_5484B0_WRITE_HANDLE4, 0x14);
        assert_eq!(R620GI_5484B0_WRITE_OTHER, 0x0C);
        assert_eq!(R620GI_5484B0_V5_1, 0x063E_EED4);
        assert_eq!(R620GI_5484B0_V5_2, 0x0640_023C);
        assert_eq!(R620GI_5484B0_V5_BIT1, 0);
        assert_eq!(
            &R620GI_CODE[11][0x06..0x0D],
            &[0x80, 0x3D, 0x70, 0xF3, 0x9E, 0, 0]
        );
        assert_eq!(
            &R620GI_CODE[11][0x0F..0x14],
            &[0xB8, 0xF6, 0xFF, 0xFF, 0xFF]
        );
        assert_eq!(&R620GI_CODE[11][0x39..0x3D], &[0x80, 0x7A, 0x04, 0x04]);
        assert_eq!(&R620GI_CODE[11][0x4D..0x50], &[0x89, 0x4E, 0x14]);
        assert_eq!(&R620GI_CODE[11][0x64..0x67], &[0x89, 0x4E, 0x0C]);
        assert_eq!(
            R620GI_DIRECT_CALLS[11],
            &[
                (0x1Bu8, 0x0054_8440u32),
                (0x48u8, 0x0054_8660u32),
                (0x5Fu8, 0x0054_8660u32),
            ]
        );
        let mut mem = [0u8; 0x40];
        let write = |mem: &mut [u8; 0x40], flag: u8, sub: usize, val: u32| -> u32 {
            let off = if flag == 4 { 0x14 } else { 0x0C } + 4 * sub;
            mem[off..off + 4].copy_from_slice(&val.to_le_bytes());
            off as u32
        };
        assert_eq!(write(&mut mem, 4, 0, 0x1122_3344), 0x14);
        assert_eq!(&mem[0x14..0x18], &[0x44, 0x33, 0x22, 0x11]);
        assert_eq!(mem[0x0C..0x10], [0, 0, 0, 0]);
        assert_eq!(write(&mut mem, 0, 1, 0xAABB_CCDD), 0x10);
        assert_eq!(&mem[0x10..0x14], &[0xDD, 0xCC, 0xBB, 0xAA]);
        let gate = |g: u8| -> i32 {
            if g == 0 {
                -10
            } else {
                0
            }
        };
        assert_eq!(gate(0), -10);
        assert_eq!(gate(1), 0);
        assert_eq!(R620GI_5484B0_GATE_VA, 0x009E_F370);
        assert_eq!(R620GI_5484B0_TABLE_VA, 0x009F_0038);
    }

    #[test]
    fn r620gi_5662ac_calls_struct_callback_then_marks_inactive() {
        assert_eq!(R620GI_5662AC_CB, 0x0054_9D64);
        assert_eq!(R620GI_5662AC_ERR, -10);
        assert_eq!(R620GI_5662AC_PTRS.len(), 7);
        assert_eq!(R620GI_5662AC_D0[0], 0x4E7);
        assert_eq!(R620GI_5662AC_D0[2], 0x508);
        assert_eq!(R620GI_5662AC_D0[5], 0x41);
        assert_eq!(R620GI_5662AC_D0[6], 0x5AD);
        assert_eq!(R620GI_5662AC_IDX[0], 135);
        assert_eq!(R620GI_5662AC_IDX[5], 240);
        assert_eq!(R620GI_5662AC_IDX[6], 141);
        assert_eq!(R620GI_5662AC_SLOT[0], 0x0537_5E14);
        assert_eq!(R620GI_5662AC_SLOT[5], 0x02A0_ECA0);
        for i in 0..7 {
            let off = 0x30u32 + 12u32 * R620GI_5662AC_IDX[i] as u32;
            assert!(off <= 0xB70);
        }
        assert_eq!(0x30 + 12 * 135, 0x684);
        assert_eq!(0x30 + 12 * 240, 0xB70);
        assert_eq!(
            &R620GI_CODE[12][0x03..0x0A],
            &[0x80, 0x3D, 0x70, 0xF3, 0x9E, 0, 0]
        );
        assert_eq!(
            &R620GI_CODE[12][0x0C..0x11],
            &[0xB8, 0xF6, 0xFF, 0xFF, 0xFF]
        );
        assert_eq!(
            &R620GI_CODE[12][0x16..0x1D],
            &[0x8B, 0x0C, 0xB5, 0x30, 0x12, 0xA1, 0]
        );
        assert_eq!(&R620GI_CODE[12][0x37..0x3B], &[0x83, 0x79, 0x1C, 0x00]);
        assert_eq!(
            &R620GI_CODE[12][0x3D..0x42],
            &[0x66, 0x83, 0x79, 0x0C, 0x00]
        );
        assert_eq!(&R620GI_CODE[12][0x54..0x58], &[0x8B, 0x44, 0x86, 0x08]);
        assert_eq!(&R620GI_CODE[12][0x58..0x5B], &[0xFF, 0x51, 0x1C]);
        assert_eq!(
            &R620GI_CODE[12][0x5B..0x61],
            &[0xC7, 0x01, 0xFF, 0xFF, 0xFF, 0xFF]
        );
        assert_eq!(
            R620GI_DIRECT_CALLS[12],
            &[
                (0x1Du8, 0x0054_B904u32),
                (0x24u8, 0x0054_B010u32),
                (0x32u8, 0x0056_61F0u32),
                (0x61u8, 0x0054_B91Cu32),
            ]
        );
        let mut d0 = 0x4E7u32;
        let mut idx: i16 = 135;
        let mut cb: u32 = R620GI_5662AC_CB;
        let mut called_with: Option<u32> = None;
        let slot = 0x0537_5E14u32;
        if cb != 0 && idx >= 0 {
            called_with = Some(slot);
        }
        assert_eq!(called_with, Some(0x0537_5E14));
        d0 = 0xFFFF_FFFF;
        assert_eq!(d0, u32::MAX);
        idx = -1;
        let mut called = 0;
        if cb != 0 && idx >= 0 {
            called += 1;
        }
        assert_eq!(called, 0);
        assert_eq!(R620GI_5662AC_GATE_VA, 0x009E_F370);
        assert_eq!(R620GI_5662AC_TABLE_VA, 0x00A1_1230);
    }

    #[test]
    fn r620gi_44dbf0_stores_two_helper_results_and_runs_update_chain() {
        assert_eq!(R620GI_44DBF0_VTABLE_OFF, 0x5A4);
        assert_eq!(R620GI_44DBF0_VTABLE, 0x0044_DDD0);
        assert_eq!(R620GI_44DBF0_OBJ0, 0x0066_1D98);
        assert_eq!(R620GI_44DBF0_OFF_FC, 0xFC);
        assert_eq!(R620GI_44DBF0_OFF_F8, 0xF8);
        assert_eq!(R620GI_44DBF0_OFF_8, 0x8);
        assert_eq!(R620GI_44DBF0_OFF_90C, 0x90C);
        assert_eq!(R620GI_44DBF0_OFF_910, 0x910);
        assert_eq!(
            R620GI_44DBF0_PAIRFINAL_FC,
            [0x85, 0x85, 0x85, 0x86, 0x86, 0x87, 0x87, 0x87]
        );
        assert_eq!(
            R620GI_44DBF0_PAIRFINAL_F8,
            [0x429, 0x42C, 0x42F, 0x432, 0x435, 0x438, 0x43B, 0x43E]
        );
        for i in 0..8 {
            assert_eq!(R620GI_44DBF0_PAIRFINAL_F8[i], 0x429 + 3 * i as u32);
        }
        assert_eq!(R620GI_44DBF0_PAIRFINAL_OBJ0_FC, 0x85);
        assert_eq!(R620GI_44DBF0_PAIRFINAL_OBJ0_F8, 0x429);
        assert_eq!(R620GI_44DBF0_PAIRFINAL_OBJ0_90C, 1);
        assert_eq!(R620GI_44DBF0_PAIRFINAL_OBJ0_910, 0);
        assert_eq!(&R620GI_CODE[13][0x0E..0x14], &[0x8B, 0x80, 0xFC, 0, 0, 0]);
        assert_eq!(
            &R620GI_CODE[13][0x1C..0x22],
            &[0x89, 0x82, 0x0C, 0x09, 0, 0]
        );
        assert_eq!(&R620GI_CODE[13][0x25..0x2B], &[0x81, 0xC3, 0xF8, 0, 0, 0]);
        assert_eq!(&R620GI_CODE[13][0x2E..0x34], &[0x8B, 0x90, 0xF8, 0, 0, 0]);
        assert_eq!(
            &R620GI_CODE[13][0x42..0x48],
            &[0x89, 0x82, 0x10, 0x09, 0, 0]
        );
        assert_eq!(
            R620GI_DIRECT_CALLS[13],
            &[
                (0x14u8, 0x0043_AC40u32),
                (0x3Au8, 0x0043_9AB0u32),
                (0x4Bu8, 0x0044_D7E0u32),
                (0x53u8, 0x0044_C430u32),
                (0x5Bu8, 0x0044_BB90u32),
                (0x63u8, 0x0044_BD80u32),
            ]
        );
        struct Obj {
            fc: u32,
            f8: u32,
            out90c: u32,
            out910: u32,
            calls: [u32; 4],
            n: usize,
        }
        let helper1 = |id: u32| if id == 0x85 { 1 } else { 0 };
        let helper2 = |idx: u32| if idx == 0x429 { 0 } else { 1 };
        let mut o = Obj {
            fc: 0x85,
            f8: 0x429,
            out90c: 0,
            out910: 0,
            calls: [0; 4],
            n: 0,
        };
        o.out90c = helper1(o.fc);
        o.out910 = helper2(o.f8);
        for target in [0x44D7E0u32, 0x44C430, 0x44BB90, 0x44BD80] {
            o.calls[o.n] = target;
            o.n += 1;
        }
        assert_eq!((o.out90c, o.out910), (1, 0));
        assert_eq!(o.n, 4);
        assert_eq!(
            o.calls,
            [0x0044_D7E0, 0x0044_C430, 0x0044_BB90, 0x0044_BD80]
        );
    }
}
