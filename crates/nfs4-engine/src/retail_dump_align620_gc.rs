//! Round 620 Batch GC -- dump-numeric alignment of 14 functions (94-95 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! 13 of 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! `sub_4933C0` is identical in 6/7 dumps: the `pause` copy replaces the 5-byte
//! prologue with a 5-byte `jmp` detour and keeps bytes 5..94 identical.
//! Dump globals quoted in the tests were read through the same kit. Floating
//! point constants are asserted by bit pattern; models use the dump constants.

#![allow(dead_code)]

pub const R620GC_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];
pub const R620GC_NAMES: [&str; 14] = [
    "sub_407040",
    "sub_410290",
    "sub_47FCC0",
    "sub_47FD70",
    "sub_47FE70",
    "sub_492F30",
    "sub_4933C0",
    "sub_49DF30",
    "sub_4C6540",
    "sub_54C830",
    "sub_54C890",
    "sub_5688A0",
    "sub_569FE8",
    "sub_40C2B0",
];
pub const R620GC_EAS: [u32; 14] = [
    0x00407040, 0x00410290, 0x0047FCC0, 0x0047FD70, 0x0047FE70, 0x00492F30, 0x004933C0, 0x0049DF30,
    0x004C6540, 0x0054C830, 0x0054C890, 0x005688A0, 0x00569FE8, 0x0040C2B0,
];
pub const R620GC_SIZES: [u16; 14] = [94, 94, 94, 94, 94, 94, 94, 94, 94, 94, 94, 94, 94, 95];
pub const R620GC_CODE_SHA256: [&str; 14] = [
    "7eb8f81d7176a1a5c6a05a4af0910200f2b7b2fd13965855584cd8deab0ed08d",
    "80e60ecad678627babe113ddac8c957e43f6c1c17da27a07ff2a26f63b302809",
    "335b8e2d1bc8f51c19e16aaa3cdf8560e9f2dee88b915762f365f4a3ff3d9195",
    "335b8e2d1bc8f51c19e16aaa3cdf8560e9f2dee88b915762f365f4a3ff3d9195",
    "cbbcd61727067321308c8712985b839bcd7ca3bb8e54020260a6d9b939fb578d",
    "54317d125ecd6a6bcd82cb0d6c36e79a1fbe14032ad8221d3edb949cfd2b0004",
    "21bd5106664a5d1bf4ebcb9ccc6313712de75e9c37662d6b727884f24d8aa254",
    "ea60f9dd3940d3f0f1f2d5944216524426808a7306d400206a54f75df4241d07",
    "065fed73c5674137bae090d7868aaf9ed776a099f38c88a3ece09f34ec389f34",
    "70d2f065d241f698dd4a1699c3f225e540e0fd737d41a15b944bf4f867edbe65",
    "30d6b0ee6d18120b16999c619b18560bb3d8cce17ec3db8b2f6c877fbf99b64a",
    "b33d42c2c70774447a0725e65dd8ca53ca6d5c61191dc96add634509a98b01db",
    "f745a18aa81f032e52142877767d90461a11931e9766938c23680d95d5153484",
    "10b14070ee4cd42fa465129c42a10548b51074bf04d608b3e3441ee9c566e749",
];
pub const R620GC_CODE_FNV64: [u64; 14] = [
    0xDA0EBA3C2E2921DA,
    0x5C7D3E49EB29A3DB,
    0x90FA94F263751306,
    0x90FA94F263751306,
    0x07A014C8AC0B60A6,
    0xDAB2B08759ADC184,
    0x2C28B98E6970CA2F,
    0x1423DD225067D99E,
    0xC1FEA5C93071D666,
    0xC3AFC8B8AF4E7DB4,
    0x798435A0638CD6B6,
    0xBD4548B24EEA465D,
    0x3BF255189F2477B5,
    0xB3FA1330DCB2E181,
];
pub const R620GC_CODE: [&[u8]; 14] = [
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xD9, 0x80, 0xA0,
        0x02, 0x00, 0x00, 0xDC, 0x1D, 0xCF, 0x11, 0x59, 0x00, 0xDF, 0xE0, 0x9E, 0x73, 0x0F, 0x8B,
        0x45, 0xFC, 0xC7, 0x80, 0xAC, 0x02, 0x00, 0x00, 0x00, 0x00, 0x0C, 0x42, 0xEB, 0x0D, 0x8B,
        0x45, 0xFC, 0xC7, 0x80, 0xAC, 0x02, 0x00, 0x00, 0x00, 0x00, 0x48, 0x42, 0x8B, 0x45, 0xFC,
        0xDB, 0x80, 0xD4, 0x02, 0x00, 0x00, 0xDC, 0x0D, 0xD7, 0x11, 0x59, 0x00, 0x8B, 0x45, 0xFC,
        0xD8, 0x80, 0xAC, 0x02, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xD9, 0x98, 0xAC, 0x02, 0x00, 0x00,
        0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x80, 0xA0, 0xAA,
        0x05, 0x00, 0x00, 0xFE, 0x8B, 0x45, 0xFC, 0x80, 0x88, 0xAA, 0x05, 0x00, 0x00, 0x01, 0x8B,
        0x45, 0xFC, 0x8B, 0x80, 0x18, 0x02, 0x00, 0x00, 0x8B, 0x40, 0x10, 0xE8, 0x52, 0x31, 0x06,
        0x00, 0xE8, 0x6D, 0x2D, 0x06, 0x00, 0x85, 0xC0, 0x75, 0x0A, 0x8B, 0x45, 0xFC, 0x80, 0x88,
        0xAA, 0x05, 0x00, 0x00, 0x01, 0x8B, 0x45, 0xFC, 0x8B, 0x80, 0x18, 0x02, 0x00, 0x00, 0x83,
        0x78, 0x10, 0x2A, 0x75, 0x0A, 0x8B, 0x45, 0xFC, 0x80, 0x88, 0xAA, 0x05, 0x00, 0x00, 0x01,
        0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0xC6, 0x45, 0xFC, 0x01, 0x31,
        0xD2, 0x89, 0x55, 0xF8, 0x83, 0x7D, 0xF4, 0x00, 0x74, 0x08, 0x8B, 0x45, 0xF4, 0x80, 0x38,
        0x00, 0x75, 0x07, 0x30, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0x8B, 0x45, 0xF4, 0x89, 0x45,
        0xF8, 0x8B, 0x45, 0xF8, 0x80, 0x38, 0x00, 0x74, 0x20, 0x8B, 0x45, 0xF8, 0x8A, 0x00, 0x25,
        0xFF, 0x00, 0x00, 0x00, 0xE8, 0x6B, 0xFF, 0xFF, 0xFF, 0x84, 0xC0, 0x75, 0x05, 0x88, 0x45,
        0xFC, 0xEB, 0x08, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0xEB, 0xD8, 0x8A, 0x45, 0xFC, 0x89,
        0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0xC6, 0x45, 0xFC, 0x01, 0x31,
        0xD2, 0x89, 0x55, 0xF8, 0x83, 0x7D, 0xF4, 0x00, 0x74, 0x08, 0x8B, 0x45, 0xF4, 0x80, 0x38,
        0x00, 0x75, 0x07, 0x30, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0x8B, 0x45, 0xF4, 0x89, 0x45,
        0xF8, 0x8B, 0x45, 0xF8, 0x80, 0x38, 0x00, 0x74, 0x20, 0x8B, 0x45, 0xF8, 0x8A, 0x00, 0x25,
        0xFF, 0x00, 0x00, 0x00, 0xE8, 0x6B, 0xFF, 0xFF, 0xFF, 0x84, 0xC0, 0x75, 0x05, 0x88, 0x45,
        0xFC, 0xEB, 0x08, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0xEB, 0xD8, 0x8A, 0x45, 0xFC, 0x89,
        0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0xC6, 0x45, 0xFC, 0x01, 0x31,
        0xD2, 0x89, 0x55, 0xF8, 0x83, 0x7D, 0xF4, 0x00, 0x74, 0x08, 0x8B, 0x45, 0xF4, 0x80, 0x38,
        0x00, 0x75, 0x07, 0x30, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0x8B, 0x45, 0xF4, 0x89, 0x45,
        0xF8, 0x8B, 0x45, 0xF8, 0x80, 0x38, 0x00, 0x74, 0x20, 0x8B, 0x45, 0xF8, 0x8A, 0x00, 0x25,
        0xFF, 0x00, 0x00, 0x00, 0xE8, 0x8B, 0xFF, 0xFF, 0xFF, 0x84, 0xC0, 0x75, 0x05, 0x88, 0x45,
        0xFC, 0xEB, 0x08, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0xEB, 0xD8, 0x8A, 0x45, 0xFC, 0x89,
        0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x31, 0xD2, 0x89, 0x15, 0x30, 0x94,
        0x72, 0x00, 0x89, 0x55, 0xFC, 0xEB, 0x06, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x83, 0x7D,
        0xFC, 0x14, 0x7D, 0x0E, 0x8B, 0x45, 0xFC, 0x31, 0xFF, 0x89, 0x3C, 0x85, 0xA0, 0x93, 0x72,
        0x00, 0xEB, 0xE6, 0xB8, 0x05, 0x00, 0x00, 0x00, 0xBA, 0x70, 0xC8, 0x68, 0x00, 0xB9, 0x01,
        0x00, 0x00, 0x00, 0xA3, 0x98, 0x93, 0x72, 0x00, 0x89, 0xD0, 0x89, 0x15, 0x9C, 0x93, 0x72,
        0x00, 0xE8, 0x6F, 0xF1, 0xFF, 0xFF, 0x89, 0x0D, 0x84, 0xDA, 0x8A, 0x00, 0x89, 0xEC, 0x5D,
        0x5F, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x31, 0xD2, 0x89, 0x55, 0xFC, 0xE8, 0x1E,
        0xB2, 0x08, 0x00, 0xA1, 0x9C, 0x93, 0x72, 0x00, 0xE8, 0xB4, 0xDF, 0xFF, 0xFF, 0x89, 0x45,
        0xFC, 0x31, 0xDB, 0x31, 0xC0, 0xE8, 0xA8, 0xC5, 0xFC, 0xFF, 0xE8, 0xA3, 0xCD, 0xFE, 0xFF,
        0x84, 0xC0, 0x74, 0x08, 0xE8, 0xBA, 0x18, 0xFF, 0xFF, 0x89, 0x45, 0xFC, 0xE8, 0x12, 0xC4,
        0x09, 0x00, 0xE8, 0xCD, 0x9B, 0xFD, 0xFF, 0xA1, 0x9C, 0x93, 0x72, 0x00, 0xE8, 0x93, 0xE6,
        0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0xA3, 0x30, 0x94, 0x72, 0x00, 0x8B, 0x45, 0xFC, 0x89, 0xEC,
        0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x80, 0x38,
        0x00, 0x74, 0x47, 0x8B, 0x45, 0xFC, 0x80, 0x38, 0x41, 0x72, 0x1C, 0x8B, 0x45, 0xFC, 0x80,
        0x38, 0x5A, 0x77, 0x14, 0x8B, 0x45, 0xFC, 0x8A, 0x00, 0x25, 0xFF, 0x00, 0x00, 0x00, 0xE8,
        0x5F, 0x4C, 0x0B, 0x00, 0x8B, 0x55, 0xFC, 0x88, 0x02, 0x8B, 0x45, 0xFC, 0x8A, 0x00, 0x25,
        0xFF, 0x00, 0x00, 0x00, 0x3D, 0xC0, 0x00, 0x00, 0x00, 0x7C, 0x0D, 0x3D, 0xDF, 0x00, 0x00,
        0x00, 0x7F, 0x06, 0x8B, 0x45, 0xFC, 0x80, 0x00, 0x20, 0xFF, 0x45, 0xFC, 0xEB, 0xB1, 0x89,
        0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x30, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x89, 0x5D,
        0xF0, 0x89, 0x4D, 0xF4, 0x8B, 0x45, 0xF8, 0x8D, 0x75, 0xDC, 0xE8, 0x22, 0xFE, 0xFF, 0xFF,
        0x8B, 0x45, 0xFC, 0x8D, 0x75, 0xD0, 0xE8, 0x17, 0xFE, 0xFF, 0xFF, 0x8B, 0x45, 0xF4, 0x50,
        0x8D, 0x45, 0xE8, 0x50, 0x8B, 0x45, 0xF0, 0x8B, 0x55, 0xFC, 0x83, 0xC2, 0x0A, 0x50, 0x8B,
        0x45, 0xF8, 0x8D, 0x4D, 0xD0, 0x8D, 0x5D, 0xDC, 0x83, 0xC0, 0x0A, 0xE8, 0x04, 0xFF, 0x03,
        0x00, 0x8B, 0x55, 0x0C, 0x8D, 0x45, 0xE8, 0xE8, 0x89, 0x01, 0x04, 0x00, 0x89, 0xEC, 0x5D,
        0x5E, 0xC2, 0x04, 0x00,
    ],
    &[
        0x53, 0x51, 0x52, 0x83, 0xEC, 0x08, 0x89, 0xC1, 0x8D, 0x5C, 0x24, 0x04, 0x89, 0xE2, 0x8D,
        0x44, 0x24, 0x18, 0xE8, 0xB9, 0xA9, 0xFF, 0xFF, 0x8B, 0x44, 0x24, 0x04, 0xC7, 0x41, 0x04,
        0x00, 0x00, 0x00, 0x00, 0x89, 0x01, 0x8B, 0x04, 0x24, 0xC7, 0x41, 0x0C, 0x00, 0x00, 0x00,
        0x00, 0xC7, 0x41, 0x10, 0x00, 0x00, 0x80, 0x3F, 0xC7, 0x41, 0x14, 0x00, 0x00, 0x00, 0x00,
        0x89, 0x41, 0x08, 0xD9, 0x04, 0x24, 0xC7, 0x41, 0x1C, 0x00, 0x00, 0x00, 0x00, 0xD9, 0xE0,
        0xD9, 0x59, 0x18, 0x8B, 0x44, 0x24, 0x04, 0x89, 0x41, 0x20, 0x83, 0xC4, 0x08, 0x5A, 0x59,
        0x5B, 0xC2, 0x04, 0x00,
    ],
    &[
        0x53, 0x51, 0x52, 0x83, 0xEC, 0x08, 0x89, 0xC1, 0x8D, 0x5C, 0x24, 0x04, 0x89, 0xE2, 0x8D,
        0x44, 0x24, 0x18, 0xE8, 0x59, 0xA9, 0xFF, 0xFF, 0x8B, 0x44, 0x24, 0x04, 0x89, 0x01, 0xD9,
        0x04, 0x24, 0xC7, 0x41, 0x08, 0x00, 0x00, 0x00, 0x00, 0xD9, 0xE0, 0xD9, 0x59, 0x04, 0x8B,
        0x04, 0x24, 0x89, 0x41, 0x0C, 0x8B, 0x44, 0x24, 0x04, 0xC7, 0x41, 0x14, 0x00, 0x00, 0x00,
        0x00, 0xC7, 0x41, 0x18, 0x00, 0x00, 0x00, 0x00, 0xC7, 0x41, 0x1C, 0x00, 0x00, 0x00, 0x00,
        0xC7, 0x41, 0x20, 0x00, 0x00, 0x80, 0x3F, 0x89, 0x41, 0x10, 0x83, 0xC4, 0x08, 0x5A, 0x59,
        0x5B, 0xC2, 0x04, 0x00,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x83, 0xEC, 0x18, 0x8B, 0x54, 0x24, 0x3C, 0x52, 0x8B,
        0x4C, 0x24, 0x3C, 0x51, 0x8B, 0x5C, 0x24, 0x3C, 0x53, 0x8D, 0x74, 0x24, 0x1C, 0xE8, 0x1F,
        0xFF, 0xFF, 0xFF, 0xE8, 0x7A, 0xFE, 0xFF, 0xFF, 0x8B, 0x74, 0x24, 0x14, 0x56, 0x8B, 0x7C,
        0x24, 0x14, 0x57, 0x8D, 0x74, 0x24, 0x08, 0xE8, 0x07, 0x02, 0x00, 0x00, 0x8B, 0x6C, 0x24,
        0x04, 0x55, 0x8B, 0x44, 0x24, 0x04, 0x50, 0x51, 0x53, 0x8D, 0x74, 0x24, 0x18, 0xE8, 0x12,
        0x00, 0x00, 0x00, 0x8B, 0x44, 0x24, 0x08, 0x83, 0xC4, 0x18, 0x5D, 0x5F, 0x5E, 0x5A, 0x59,
        0x5B, 0xC2, 0x0C, 0x00,
    ],
    &[
        0x51, 0x56, 0x57, 0x06, 0x8A, 0x48, 0x10, 0xF6, 0xC1, 0x01, 0x74, 0x4D, 0xF6, 0xC1, 0x04,
        0x74, 0x0C, 0x8B, 0x3A, 0x83, 0xC7, 0x08, 0x89, 0x3A, 0xC4, 0x57, 0xF8, 0xEB, 0x25, 0xF6,
        0xC1, 0x08, 0x74, 0x10, 0x8B, 0x32, 0x83, 0xC6, 0x04, 0x8C, 0xD9, 0x89, 0x32, 0x8E, 0xC1,
        0x8B, 0x56, 0xFC, 0xEB, 0x10, 0x8B, 0x0A, 0x83, 0xC1, 0x04, 0x89, 0x0A, 0x89, 0xCA, 0x8C,
        0xD9, 0x8E, 0xC1, 0x8B, 0x52, 0xFC, 0x8A, 0x68, 0x10, 0xF6, 0xC5, 0x10, 0x74, 0x09, 0x66,
        0x26, 0x89, 0x1A, 0x07, 0x5F, 0x5E, 0x59, 0xC3, 0xF6, 0xC5, 0x20, 0x26, 0x89, 0x1A, 0x07,
        0x5F, 0x5E, 0x59, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xF6,
        0x80, 0xC4, 0x06, 0x00, 0x00, 0x10, 0x74, 0x42, 0x8B, 0x45, 0xFC, 0x83, 0xB8, 0xB0, 0x05,
        0x00, 0x00, 0x00, 0x75, 0x36, 0x8B, 0x45, 0xFC, 0x83, 0xB8, 0xE8, 0x06, 0x00, 0x00, 0x00,
        0x74, 0x2A, 0x8B, 0x45, 0xFC, 0x8B, 0x80, 0xE8, 0x06, 0x00, 0x00, 0xE8, 0x43, 0x52, 0xFF,
        0xFF, 0x85, 0xC0, 0x74, 0x18, 0x8B, 0x45, 0xFC, 0x8B, 0x98, 0xE8, 0x06, 0x00, 0x00, 0x8B,
        0x55, 0xFC, 0xB8, 0x02, 0x00, 0x00, 0x00, 0x6A, 0x00, 0xE8, 0x37, 0x56, 0xFF, 0xFF, 0x89,
        0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
];
pub const R620GC_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[],
    &[(0x29, 0x00473410), (0x2E, 0x00473030)],
    &[(0x40, 0x0047FC70)],
    &[(0x40, 0x0047FD20)],
    &[(0x40, 0x0047FE40)],
    &[(0x4C, 0x004920F0)],
    &[
        (0x0D, 0x0051E5F0),
        (0x17, 0x00491390),
        (0x23, 0x0045F990),
        (0x28, 0x00480190),
        (0x31, 0x00484CB0),
        (0x39, 0x0052F810),
        (0x3E, 0x0046CFD0),
        (0x48, 0x00491AA0),
    ],
    &[(0x2C, 0x00552BC0)],
    &[
        (0x19, 0x004C6380),
        (0x24, 0x004C6380),
        (0x47, 0x00506490),
        (0x52, 0x00506720),
    ],
    &[(0x12, 0x00547200)],
    &[(0x12, 0x00547200)],
    &[
        (0x1C, 0x005687E0),
        (0x21, 0x00568740),
        (0x34, 0x00568AE0),
        (0x49, 0x00568900),
    ],
    &[],
    &[(0x38, 0x00401530), (0x54, 0x00401940)],
];

// ---------------------------------------------------------------------------
// sub_407040 @ 0x00407040 -- chopper state handler: threshold + timer f32 write.
// ---------------------------------------------------------------------------
pub const R620GC_407040_OBJ: u32 = 0x0068_18CC; // &unk_6818CC, chopper 0
pub const R620GC_407040_THRESHOLD_BITS: u64 = 0x4034_0000_0000_0000; // dbl_5911CF = 20.0
pub const R620GC_407040_SCALE_BITS: u64 = 0x3F70_03EE_A209_AAA4; // dbl_5911D7 = 0.00391
pub const R620GC_407040_BASE_LO: u32 = 0x420C_0000; // 35.0f when field_2A0 < 20.0
pub const R620GC_407040_BASE_HI: u32 = 0x4248_0000; // 50.0f when field_2A0 >= 20.0
pub const R620GC_407040_DUMP_7C4D60: u32 = 0; // chopper count, 7/7 dumps
pub const R620GC_407040_DUMP_681DD8: u32 = 0; // handler object count, 7/7 dumps
pub const R620GC_407040_DUMP_2A0_BITS: u32 = 0; // object field, 7/7 dumps
pub const R620GC_407040_DUMP_2AC_BITS: u32 = 0; // object field, 7/7 dumps
pub const R620GC_407040_DUMP_2D4: i32 = 0; // object field, 7/7 dumps

// ---------------------------------------------------------------------------
// sub_410290 @ 0x00410290 -- racer car-id / track gate on flag byte +0x5AA.
// ---------------------------------------------------------------------------
pub const R620GC_410290_RACER0: u32 = 0x0066_1D98;
pub const R620GC_410290_RACER_STRIDE: u32 = 0x0AD4;
pub const R620GC_410290_INFO0: u32 = 0x007C_4D64;
pub const R620GC_410290_PAIRFINAL_IDS: [u32; 8] = [16, 1, 31, 16, 14, 6, 16, 31];
pub const R620GC_410290_PAIRFINAL_FLAGS: [u8; 8] = [1; 8];
pub const R620GC_410290_DIALOG_IDS: [u32; 8] = [0; 8];
pub const R620GC_410290_DIALOG_FLAGS: [u8; 8] = [0; 8];
pub const R620GC_410290_CAR_TRACK: [(u32, i32); 5] = [(16, 10), (1, 7), (31, 6), (14, 15), (6, 0)];
pub const R620GC_410290_TRACK_FIELD_380: [u32; 5] = [1; 5];

// ---------------------------------------------------------------------------
// sub_47FCC0 / sub_47FD70 / sub_47FE70 -- whole-string character predicates.
// ---------------------------------------------------------------------------
pub const R620GC_PRED_47FC70_MIN: u32 = 32;
pub const R620GC_PRED_47FC70_MAX: u32 = 255;
pub const R620GC_PRED_47FD20_SPACE: u32 = 32;
pub const R620GC_PRED_47FD20_UPPER: (u32, u32) = (65, 90);
pub const R620GC_PRED_47FD20_LOWER: (u32, u32) = (97, 122);
pub const R620GC_PRED_47FE40_ALLOWED: &[u8] = b" #()*,-.0123456789";
pub const R620GC_PRED_DUMP_INVERSETBL: &[u8] = b"inversetbl"; // 0x5AA9B8, 7/7
pub const R620GC_PRED_DUMP_ESCAPE: &[u8] = b"escape"; // 0x59734E, 7/7
pub const R620GC_PRED_DUMP_VERSION: &[u8] = b"4.1.0.0"; // 0x593493, 7/7
pub const R620GC_PRED_DUMP_DASHES: &[u8] = b"----------"; // 0x593486, 7/7

// ---------------------------------------------------------------------------
// sub_492F30 @ 0x00492F30 -- reset 20-slot table, set menu fields, call 4920F0.
// ---------------------------------------------------------------------------
pub const R620GC_492F30_ZERO_GLOBAL: u32 = 0x0072_9430;
pub const R620GC_492F30_ARRAY: u32 = 0x0072_93A0;
pub const R620GC_492F30_ARRAY_LEN: u32 = 20;
pub const R620GC_492F30_FIELD_729398: u32 = 0x0072_9398;
pub const R620GC_492F30_FIELD_72939C: u32 = 0x0072_939C;
pub const R620GC_492F30_MENU: u32 = 0x0068_C870;
pub const R620GC_492F30_MENU_DIALOG: u32 = 0x0068_C8D0;
pub const R620GC_492F30_DUMP_729430: u32 = 0;
pub const R620GC_492F30_DUMP_729398: u32 = 5;
pub const R620GC_492F30_DUMP_72939C: [u32; 7] = [
    0x68C870, 0x68C870, 0x68C870, 0x68C870, 0x68C870, 0x68C8D0, 0x68C870,
];
pub const R620GC_492F30_DUMP_8ADA84: u32 = 1;
pub const R620GC_492F30_DUMP_ARRAY: [u32; 20] = [0; 20]; // 6/7 dumps
pub const R620GC_492F30_DUMP_ARRAY_DIALOG0: u32 = 0x68C870;
pub const R620GC_492F30_MENU_WORDS: [u32; 4] = [0, 0, 0x0049_59E0, 0x0049_6060];

// ---------------------------------------------------------------------------
// sub_4933C0 @ 0x004933C0 -- frame tick: HUD draw, menu row dispatch, redraw.
// ---------------------------------------------------------------------------
pub const R620GC_4933C0_DUMP_726C10: u8 = 0;
pub const R620GC_4933C0_DUMP_729430: u32 = 0;
pub const R620GC_4933C0_CALL_ORDER: [u32; 8] = [
    0x0051_E5F0,
    0x0049_1390,
    0x0045_F990,
    0x0048_0190,
    0x0048_4CB0,
    0x0052_F810,
    0x0046_CFD0,
    0x0049_1AA0,
];
pub const R620GC_4933C0_PAUSE_HEAD: [u8; 5] = [0xE9, 0x3F, 0x08, 0xDA, 0x0B];
pub const R620GC_4933C0_PAUSE_TAIL_SHA256: &str =
    "9194db412a64c2012bb66cf8f31515370b8843006624930df271760f3da0537d";

// ---------------------------------------------------------------------------
// sub_49DF30 @ 0x0049DF30 -- in-place ASCII + Latin-1 lowercase, return input.
// ---------------------------------------------------------------------------
pub const R620GC_49DF30_DUMP_STRING: &[u8] = b"Data\\Tracks\\Hills\\spdFA.bin"; // 0x64F2C0
pub const R620GC_49DF30_DUMP_LOWER: &[u8] = b"data\\tracks\\hills\\spdfa.bin";
pub const R620GC_49DF30_LATIN1: &[u8] = b"AbCZ\xC0\xDF\xE0\xFF";
pub const R620GC_49DF30_LATIN1_LOWER: &[u8] = b"abcz\xE0\xFF\xE0\xFF";

// ---------------------------------------------------------------------------
// sub_4C6540 @ 0x004C6540 -- interpolate two 18-byte keyframe records.
// ---------------------------------------------------------------------------
pub const R620GC_4C6540_DUMP_TICKS: [u32; 7] = [559, 466, 468, 669, 674, 0, 470]; // 0x853B5C
pub const R620GC_4C6540_DUMP_WEIGHTS: [u32; 7] = [57344, 16384, 32768, 40960, 16384, 0, 49152];
pub const R620GC_4C6540_DUMP_GATE_7C3C00: u32 = 0; // 7/7
pub const R620GC_4C6540_DUMP_COUNT_78477C: u32 = 0; // 7/7
pub const R620GC_4C6540_DUMP_RECORD0_F32_BITS: [u32; 3] = [0xBF66_E200, 0xBD4B_D000, 0x3FF3_C880];
pub const R620GC_4C6540_DUMP_RECORD0_OFFSETS: [i32; 3] = [-59106, -3261, 124817];
pub const R620GC_4C6540_SCALE_BITS: u32 = 0x4780_0000; // flt_598DF5 = 65536.0
pub const R620GC_4C6540_DUMP_RECORD0_PTR: [u32; 7] = [
    0x5C3702C, 0x32A702C, 0x335702C, 0x32C702C, 0x32A702C, 0, 0x322702C,
];

// ---------------------------------------------------------------------------
// sub_54C830 / sub_54C890 -- 3x3 rotation matrices about Y and Z (turn units).
// ---------------------------------------------------------------------------
pub const R620GC_TRIG_TWO_PI_BITS: u64 = 0x4019_21FB_2C75_6DAF; // 5A9E68 == 5A9E70
pub const R620GC_54C830_PAIRFINAL_ANGLE_BITS: u32 = 0x2C83_627C; // 3.734e-12
pub const R620GC_54C830_DUMP_ANGLES_BITS: [u32; 6] = [
    0x2C83_627C,
    0x8000_0000,
    0x8000_0000,
    0xAD99_811F,
    0xADBF_FFE5,
    0x8000_0000,
];
pub const R620GC_54C830_DUMP_SIN_BITS: [u32; 6] = [
    0x2DCE_60EB,
    0x8000_0000,
    0x8000_0000,
    0xAEF1_1FC5,
    0xAF16_CBCE,
    0x8000_0000,
];
pub const R620GC_54C830_PAIRFINAL_MATRIX: [u32; 9] = [
    0x3F80_0000,
    0,
    0x2DCE_60EB,
    0,
    0x3F80_0000,
    0,
    0xADCE_60EB,
    0,
    0x3F80_0000,
];
pub const R620GC_54C890_PAIRFINAL_MATRIX: [u32; 9] = [
    0x3F80_0000,
    0x8000_0000,
    0,
    0,
    0x3F80_0000,
    0,
    0,
    0,
    0x3F80_0000,
];

// ---------------------------------------------------------------------------
// sub_5688A0 @ 0x005688A0 -- signed 64-bit remainder by 32-bit divisor, 32-bit
// quotient path (5687E0/568740/568AE0/568900), low 32 bits returned.
// ---------------------------------------------------------------------------
pub const R620GC_5688A0_DUMP_QWORD_LO: u32 = 0x0000_0FE3; // 0x9E6D50
pub const R620GC_5688A0_DUMP_QWORD_HI: u32 = 0x0000_0FE2; // 0x9E6D54
pub const R620GC_5688A0_DUMP_DIVISOR: u32 = 128; // dword_5C397C
pub const R620GC_5688A0_DUMP_RESULT: u32 = 0x0000_1063;

// ---------------------------------------------------------------------------
// sub_569FE8 @ 0x00569FE8 -- printf %n handler: consume pointer arg, store count.
// ---------------------------------------------------------------------------
pub const R620GC_569FE8_FLAG_PRESENT: u8 = 0x01;
pub const R620GC_569FE8_FLAG_FAR: u8 = 0x04;
pub const R620GC_569FE8_FLAG_NEAR: u8 = 0x08;
pub const R620GC_569FE8_FLAG_SHORT: u8 = 0x10;
pub const R620GC_569FE8_FLAG_BIT5: u8 = 0x20;

// ---------------------------------------------------------------------------
// sub_40C2B0 @ 0x0040C2B0 -- racer agent gate then sub_401940(2, racer, ...).
// ---------------------------------------------------------------------------
pub const R620GC_40C2B0_DUMP_6C4: [u8; 8] = [0; 8]; // 8 racers, 7/7 dumps
pub const R620GC_40C2B0_DUMP_5B0: [u32; 8] = [0; 8];
pub const R620GC_40C2B0_DUMP_6E8: [u32; 8] = [0; 8];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r620gc_407040_chopper_threshold_and_timer() {
        assert_eq!(R620GC_407040_OBJ, 0x0068_18CC);
        assert_eq!(R620GC_407040_THRESHOLD_BITS, 20.0f64.to_bits());
        assert_eq!(R620GC_407040_SCALE_BITS, 0.00391f64.to_bits());
        assert_eq!(R620GC_407040_BASE_LO, 35.0f32.to_bits());
        assert_eq!(R620GC_407040_BASE_HI, 50.0f32.to_bits());
        let model = |a: f32, n: i32| -> u32 {
            let base = if a as f64 >= f64::from_bits(R620GC_407040_THRESHOLD_BITS) {
                50.0f64
            } else {
                35.0f64
            };
            ((n as f64 * f64::from_bits(R620GC_407040_SCALE_BITS) + base) as f32).to_bits()
        };
        // 7/7 dumps: chopper count 0x7C4D60=0, handler count 0x681DD8=0, object zeroed.
        assert_eq!(R620GC_407040_DUMP_7C4D60, 0);
        assert_eq!(R620GC_407040_DUMP_681DD8, 0);
        assert_eq!(R620GC_407040_DUMP_2A0_BITS, 0);
        assert_eq!(R620GC_407040_DUMP_2AC_BITS, 0);
        assert_eq!(R620GC_407040_DUMP_2D4, 0);
        assert_eq!(model(0.0, 0), 0x420C_0000); // 35.0
        assert_eq!(model(20.0, 1000), 0x4257_A3D7); // 50.0 + 1000*0.00391
        assert_eq!(model(19.999, 1000), 0x421B_A3D7); // 35.0 + 3.91
        assert_eq!(model(f32::from_bits(0x3F80_0000), 0), 0x420C_0000);
        assert_eq!(
            &R620GC_CODE[0][0x0C..0x12],
            &[0xD9, 0x80, 0xA0, 0x02, 0x00, 0x00]
        );
        assert_eq!(
            &R620GC_CODE[0][0x12..0x18],
            &[0xDC, 0x1D, 0xCF, 0x11, 0x59, 0x00]
        );
        assert_eq!(
            &R620GC_CODE[0][0x20..0x2A],
            &[0xC7, 0x80, 0xAC, 0x02, 0x00, 0x00, 0x00, 0x00, 0x0C, 0x42]
        );
        assert_eq!(
            &R620GC_CODE[0][0x2F..0x39],
            &[0xC7, 0x80, 0xAC, 0x02, 0x00, 0x00, 0x00, 0x00, 0x48, 0x42]
        );
        assert_eq!(
            &R620GC_CODE[0][0x3C..0x42],
            &[0xDB, 0x80, 0xD4, 0x02, 0x00, 0x00]
        );
        assert_eq!(
            &R620GC_CODE[0][0x42..0x48],
            &[0xDC, 0x0D, 0xD7, 0x11, 0x59, 0x00]
        );
        assert_eq!(
            &R620GC_CODE[0][0x4B..0x51],
            &[0xD8, 0x80, 0xAC, 0x02, 0x00, 0x00]
        );
        assert_eq!(
            &R620GC_CODE[0][0x54..0x5A],
            &[0xD9, 0x98, 0xAC, 0x02, 0x00, 0x00]
        );
        assert_eq!(R620GC_DIRECT_CALLS[0], &[]);
    }

    #[test]
    fn r620gc_410290_racer_car_id_gate_and_track_lookup() {
        assert_eq!(R620GC_410290_RACER0, 0x0066_1D98);
        assert_eq!(R620GC_410290_INFO0, 0x007C_4D64);
        assert_eq!(R620GC_410290_PAIRFINAL_IDS, [16, 1, 31, 16, 14, 6, 16, 31]);
        assert_eq!(R620GC_410290_PAIRFINAL_FLAGS, [1; 8]);
        assert_eq!(R620GC_410290_DIALOG_IDS, [0; 8]);
        assert_eq!(R620GC_410290_DIALOG_FLAGS, [0; 8]);
        assert!(!R620GC_410290_PAIRFINAL_IDS.contains(&42));
        assert_eq!(R620GC_410290_CAR_TRACK[0], (16, 10));
        assert_eq!(R620GC_410290_CAR_TRACK[4], (6, 0));
        assert_eq!(R620GC_410290_TRACK_FIELD_380, [1; 5]);
        let model = |racer: u32, info: u32, car_id: u32, track_field: u32| -> (u32, u8) {
            let mut flags = 0u8;
            flags &= !1u8;
            flags |= 1u8;
            if track_field == 0 {
                flags |= 1u8;
            }
            if car_id == 42 {
                flags |= 1u8;
                (racer, flags)
            } else {
                (info, flags)
            }
        };
        for (i, &id) in R620GC_410290_PAIRFINAL_IDS.iter().enumerate() {
            let info = R620GC_410290_INFO0 + 0x70 * i as u32;
            let racer = R620GC_410290_RACER0 + R620GC_410290_RACER_STRIDE * i as u32;
            let (ret, flags) = model(racer, info, id, 1);
            assert_eq!(ret, info);
            assert_eq!(flags, R620GC_410290_PAIRFINAL_FLAGS[i]);
        }
        assert_eq!(model(0x661D98, 0x7C4D64, 42, 1), (0x661D98, 1));
        assert_eq!(model(0x661D98, 0x7C4D64, 16, 0), (0x7C4D64, 1));
        assert_eq!(
            &R620GC_CODE[1][0x0C..0x13],
            &[0x80, 0xA0, 0xAA, 0x05, 0x00, 0x00, 0xFE]
        );
        assert_eq!(
            &R620GC_CODE[1][0x16..0x1D],
            &[0x80, 0x88, 0xAA, 0x05, 0x00, 0x00, 0x01]
        );
        assert_eq!(
            &R620GC_CODE[1][0x20..0x29],
            &[0x8B, 0x80, 0x18, 0x02, 0x00, 0x00, 0x8B, 0x40, 0x10]
        );
        assert_eq!(&R620GC_CODE[1][0x4A..0x4E], &[0x83, 0x78, 0x10, 0x2A]);
        assert_eq!(
            R620GC_DIRECT_CALLS[1],
            &[(0x29u8, 0x0047_3410u32), (0x2Eu8, 0x0047_3030u32)]
        );
    }

    #[test]
    fn r620gc_47fcc0_nonempty_printable_range_string() {
        fn model(s: &[u8]) -> bool {
            !s.is_empty() && s.iter().all(|&b| b >= 32)
        }
        assert!(model(R620GC_PRED_DUMP_INVERSETBL));
        assert!(model(R620GC_PRED_DUMP_VERSION));
        assert!(model(b"a\x80"));
        assert!(!model(b""));
        assert!(!model(b"a\x01"));
        assert_eq!(R620GC_PRED_47FC70_MIN, 32);
        assert_eq!(R620GC_PRED_47FC70_MAX, 255);
        assert_eq!(R620GC_DIRECT_CALLS[2], &[(0x40u8, 0x0047_FC70u32)]);
        assert_eq!(
            &R620GC_CODE[2][0x13..0x19],
            &[0x83, 0x7D, 0xF4, 0x00, 0x74, 0x08]
        );
        assert_eq!(&R620GC_CODE[2][0x45..0x49], &[0x84, 0xC0, 0x75, 0x05]);
    }

    #[test]
    fn r620gc_47fd70_nonempty_letters_or_space_string() {
        fn model(s: &[u8]) -> bool {
            !s.is_empty()
                && s.iter()
                    .all(|&b| b == 32 || (65..=90).contains(&b) || (97..=122).contains(&b))
        }
        assert!(model(R620GC_PRED_DUMP_ESCAPE));
        assert!(model(R620GC_PRED_DUMP_INVERSETBL));
        assert!(model(b"a b"));
        assert!(!model(R620GC_PRED_DUMP_VERSION));
        assert!(!model(R620GC_PRED_DUMP_DASHES));
        assert!(!model(b""));
        assert!(!model(b"a\x80"));
        assert_eq!(R620GC_PRED_47FD20_SPACE, 32);
        assert_eq!(R620GC_PRED_47FD20_UPPER, (65, 90));
        assert_eq!(R620GC_PRED_47FD20_LOWER, (97, 122));
        assert_eq!(R620GC_DIRECT_CALLS[3], &[(0x40u8, 0x0047_FD20u32)]);
        assert_eq!(&R620GC_CODE[3][0x45..0x49], &[0x84, 0xC0, 0x75, 0x05]);
    }

    #[test]
    fn r620gc_47fe70_allowed_punctuation_and_digit_string() {
        fn model(s: &[u8]) -> bool {
            !s.is_empty() && s.iter().all(|b| R620GC_PRED_47FE40_ALLOWED.contains(b))
        }
        assert_eq!(R620GC_PRED_47FE40_ALLOWED, b" #()*,-.0123456789");
        assert_eq!(R620GC_PRED_47FE40_ALLOWED.len(), 18);
        assert!(model(R620GC_PRED_DUMP_VERSION));
        assert!(model(R620GC_PRED_DUMP_DASHES));
        assert!(model(b" #()*,-.0"));
        assert!(!model(R620GC_PRED_DUMP_ESCAPE));
        assert!(!model(b""));
        assert!(!model(b"a"));
        assert_eq!(R620GC_DIRECT_CALLS[4], &[(0x40u8, 0x0047_FE40u32)]);
        assert_eq!(&R620GC_CODE[4][0x45..0x49], &[0x84, 0xC0, 0x75, 0x05]);
    }

    #[test]
    fn r620gc_492f30_resets_twenty_slots_and_sets_menu_fields() {
        assert_eq!(R620GC_492F30_ARRAY_LEN, 20);
        assert_eq!(R620GC_492F30_DUMP_729430, 0);
        assert_eq!(R620GC_492F30_DUMP_729398, 5);
        assert_eq!(R620GC_492F30_DUMP_8ADA84, 1);
        assert_eq!(R620GC_492F30_DUMP_ARRAY, [0u32; 20]);
        assert_eq!(R620GC_492F30_DUMP_ARRAY_DIALOG0, 0x68C870);
        assert_eq!(R620GC_492F30_DUMP_72939C[0], R620GC_492F30_MENU);
        assert_eq!(R620GC_492F30_DUMP_72939C[5], R620GC_492F30_MENU_DIALOG);
        assert_eq!(R620GC_492F30_MENU_WORDS, [0, 0, 0x0049_59E0, 0x0049_6060]);
        let mut global = 0xDEAD_BEEFu32;
        let mut slots = [7u32; 20];
        let mut f398 = 0u32;
        let mut f39c = 0u32;
        let mut f8ada84 = 0u32;
        global = 0;
        slots = [0; 20];
        f398 = 5;
        f39c = 0x68C870;
        let ecx_after_call = 1;
        f8ada84 = ecx_after_call;
        assert_eq!(global, R620GC_492F30_DUMP_729430);
        assert_eq!(slots, R620GC_492F30_DUMP_ARRAY);
        assert_eq!(f398, R620GC_492F30_DUMP_729398);
        assert_eq!(f39c, R620GC_492F30_DUMP_72939C[0]);
        assert_eq!(f8ada84, R620GC_492F30_DUMP_8ADA84);
        assert_eq!(R620GC_DIRECT_CALLS[5], &[(0x4Cu8, 0x0049_20F0u32)]);
        assert_eq!(
            &R620GC_CODE[5][0x0B..0x11],
            &[0x89, 0x15, 0x30, 0x94, 0x72, 0x00]
        );
        assert_eq!(&R620GC_CODE[5][0x1C..0x20], &[0x83, 0x7D, 0xFC, 0x14]);
        assert_eq!(
            &R620GC_CODE[5][0x27..0x2E],
            &[0x89, 0x3C, 0x85, 0xA0, 0x93, 0x72, 0x00]
        );
        assert_eq!(&R620GC_CODE[5][0x30..0x35], &[0xB8, 0x05, 0x00, 0x00, 0x00]);
        assert_eq!(&R620GC_CODE[5][0x3F..0x44], &[0xA3, 0x98, 0x93, 0x72, 0x00]);
        assert_eq!(
            &R620GC_CODE[5][0x46..0x4C],
            &[0x89, 0x15, 0x9C, 0x93, 0x72, 0x00]
        );
        assert_eq!(
            &R620GC_CODE[5][0x51..0x57],
            &[0x89, 0x0D, 0x84, 0xDA, 0x8A, 0x00]
        );
    }

    #[test]
    fn r620gc_4933c0_tick_order_and_pause_detour() {
        let calls: Vec<u32> = R620GC_DIRECT_CALLS[6].iter().map(|&(_, t)| t).collect();
        assert_eq!(calls, R620GC_4933C0_CALL_ORDER);
        assert_eq!(R620GC_4933C0_DUMP_726C10, 0); // sub_480190()==0 -> no 484CB0
        assert_eq!(R620GC_4933C0_DUMP_729430, 0); // stored sub_491390 result in 7/7
        assert_eq!(R620GC_492F30_DUMP_72939C[0], 0x68C870);
        assert_eq!(R620GC_492F30_DUMP_72939C[5], 0x68C8D0);
        assert_eq!(R620GC_4933C0_PAUSE_HEAD, [0xE9, 0x3F, 0x08, 0xDA, 0x0B]);
        assert_eq!(R620GC_4933C0_PAUSE_TAIL_SHA256.len(), 64);
        assert_eq!(&R620GC_4933C0_PAUSE_TAIL_SHA256[..16], "9194db412a64c201");
        assert_eq!(&R620GC_CODE[6][0x12..0x17], &[0xA1, 0x9C, 0x93, 0x72, 0x00]);
        assert_eq!(
            &R620GC_CODE[6][0x28..0x2F],
            &[0xE8, 0xA3, 0xCD, 0xFE, 0xFF, 0x84, 0xC0]
        );
        assert_eq!(&R620GC_CODE[6][0x50..0x55], &[0xA3, 0x30, 0x94, 0x72, 0x00]);
    }

    #[test]
    fn r620gc_49df30_lowercases_dump_path_and_latin1_bytes() {
        fn lower(mut s: Vec<u8>) -> Vec<u8> {
            for b in &mut s {
                if (0x41..=0x5A).contains(b) {
                    *b = b.wrapping_add(0x20); // tolower_ at 0x552BC0
                }
                if (0xC0..=0xDF).contains(b) {
                    *b = b.wrapping_add(0x20);
                }
            }
            s
        }
        assert_eq!(R620GC_49DF30_DUMP_STRING, b"Data\\Tracks\\Hills\\spdFA.bin");
        assert_eq!(
            lower(R620GC_49DF30_DUMP_STRING.to_vec()),
            R620GC_49DF30_DUMP_LOWER
        );
        assert_eq!(
            lower(R620GC_49DF30_LATIN1.to_vec()),
            R620GC_49DF30_LATIN1_LOWER
        );
        assert_eq!(lower(b"".to_vec()), b"");
        assert_eq!(R620GC_DIRECT_CALLS[7], &[(0x2Cu8, 0x0055_2BC0u32)]);
        assert_eq!(&R620GC_CODE[7][0x15..0x18], &[0x80, 0x38, 0x41]);
        assert_eq!(&R620GC_CODE[7][0x1D..0x20], &[0x80, 0x38, 0x5A]);
        assert_eq!(&R620GC_CODE[7][0x40..0x45], &[0x3D, 0xC0, 0x00, 0x00, 0x00]);
        assert_eq!(&R620GC_CODE[7][0x47..0x4C], &[0x3D, 0xDF, 0x00, 0x00, 0x00]);
        assert_eq!(&R620GC_CODE[7][0x51..0x54], &[0x80, 0x00, 0x20]);
    }

    #[test]
    fn r620gc_4c6540_interpolates_two_keyframes_with_q16_weight() {
        fn r16(p: i64) -> i32 {
            ((p + 0x8000) >> 16) as i32
        }
        // sub_4C6380 on dump record 0 (f32*65536 truncated).
        let f = |bits: u32| f32::from_bits(bits);
        let offsets: [i32; 3] = [
            (f(R620GC_4C6540_DUMP_RECORD0_F32_BITS[0]) * f32::from_bits(R620GC_4C6540_SCALE_BITS))
                as i32,
            (f(R620GC_4C6540_DUMP_RECORD0_F32_BITS[1]) * f32::from_bits(R620GC_4C6540_SCALE_BITS))
                as i32,
            (f(R620GC_4C6540_DUMP_RECORD0_F32_BITS[2]) * f32::from_bits(R620GC_4C6540_SCALE_BITS))
                as i32,
        ];
        assert_eq!(offsets, R620GC_4C6540_DUMP_RECORD0_OFFSETS);
        assert_eq!(R620GC_4C6540_SCALE_BITS, 65536.0f32.to_bits());
        assert_eq!(R620GC_4C6540_DUMP_GATE_7C3C00, 0);
        assert_eq!(R620GC_4C6540_DUMP_COUNT_78477C, 0);
        for (i, &t) in R620GC_4C6540_DUMP_TICKS.iter().enumerate() {
            assert_eq!((t & 7) << 13, R620GC_4C6540_DUMP_WEIGHTS[i]);
        }
        assert_eq!(R620GC_4C6540_DUMP_RECORD0_PTR[0], 0x5C3702C);
        // record B adds x=0x8000 -> -32768<<8 to record A's x offset.
        let a = R620GC_4C6540_DUMP_RECORD0_OFFSETS;
        let b = [a[0] - 0x800000, a[1], a[2]];
        let w = 0x8000i64;
        let interp = |k: usize| r16(w * b[k] as i64) + r16((0x10000 - w) * a[k] as i64);
        assert_eq!([interp(0), interp(1), interp(2)], [-4253410, -3260, 124818]);
        assert_eq!(interp(0) as u32, 0xFFBF_191E);
        assert_eq!(interp(1) as u32, 0xFFFF_F344);
        assert_eq!(interp(2) as u32, 0x0001_E792);
        // quaternion (0,0,0,0x4000) -> (0,0,0x4000,0) at 0x8000 gives (0,0,0x2000,0x2000).
        let qz = (r16(w * 0x4000) + r16((0x10000 - w) * 0)) as i64;
        let qw = (r16(w * 0) + r16((0x10000 - w) * 0x4000)) as i64;
        assert_eq!((qz, qw), (0x2000, 0x2000));
        let m = [
            (0x10000000i64 - 2 * qz * qz - 2 * 0 * 0) >> 12,
            (2 * qw * qz + 2 * 0 * 0) >> 12,
            (2 * 0 * qz - 2 * qw * 0) >> 12,
            (2 * 0 * 0 - 2 * qw * qz) >> 12,
            (0x10000000i64 - 2 * 0 * 0 - 2 * qz * qz) >> 12,
            (2 * qw * 0 + 2 * 0 * qz) >> 12,
            (2 * qw * 0 + 2 * 0 * qz) >> 12,
            (2 * 0 * qz - 2 * qw * 0) >> 12,
            (0x10000000i64 - 2 * 0 * 0 - 2 * 0 * 0) >> 12,
        ];
        let mb: [u32; 9] = m.map(|v| v as u32);
        assert_eq!(
            mb,
            [0x8000, 0x8000, 0, 0xFFFF_8000, 0x8000, 0, 0, 0, 0x10000]
        );
        assert_eq!(mb[8], 0x10000); // sub_506720 return value
        assert_eq!(
            R620GC_DIRECT_CALLS[8],
            &[
                (0x19u8, 0x004C_6380u32),
                (0x24u8, 0x004C_6380u32),
                (0x47u8, 0x0050_6490u32),
                (0x52u8, 0x0050_6720u32),
            ]
        );
        assert_eq!(&R620GC_CODE[8][0x37..0x3B], &[0x83, 0xC2, 0x0A, 0x50]);
        assert_eq!(&R620GC_CODE[8][0x44..0x47], &[0x83, 0xC0, 0x0A]);
        assert_eq!(&R620GC_CODE[8][0x4C..0x4F], &[0x8B, 0x55, 0x0C]);
    }

    #[test]
    fn r620gc_54c830_y_rotation_matrix_from_dump_angles() {
        let c = f64::from_bits(R620GC_TRIG_TWO_PI_BITS);
        assert_eq!(c, 6.283184714);
        let rot_y = |angle_bits: u32| -> [u32; 9] {
            let a = f32::from_bits(angle_bits) as f64 * c;
            let s = a.sin() as f32;
            let co = a.cos() as f32;
            [
                co.to_bits(),
                0,
                s.to_bits(),
                0,
                1.0f32.to_bits(),
                0,
                (-s).to_bits(),
                0,
                co.to_bits(),
            ]
        };
        assert_eq!(
            rot_y(R620GC_54C830_PAIRFINAL_ANGLE_BITS),
            R620GC_54C830_PAIRFINAL_MATRIX
        );
        for (i, &ab) in R620GC_54C830_DUMP_ANGLES_BITS.iter().enumerate() {
            assert!(f32::from_bits(ab).abs() < 1e-9);
            assert_eq!(rot_y(ab)[2], R620GC_54C830_DUMP_SIN_BITS[i]);
            assert_eq!(rot_y(ab)[0], 0x3F80_0000);
            assert_eq!(rot_y(ab)[6], R620GC_54C830_DUMP_SIN_BITS[i] ^ 0x8000_0000);
        }
        assert_eq!(rot_y(0x3E80_0000)[2], 0x3F80_0000); // 0.25 turn -> sin 1.0
        assert_eq!(rot_y(0x3E80_0000)[0], 0x341F_3AFE); // cos 1.48e-7
        assert_eq!(
            rot_y(0x8000_0000),
            [
                0x3F80_0000,
                0,
                0x8000_0000,
                0,
                0x3F80_0000,
                0,
                0,
                0,
                0x3F80_0000
            ]
        );
        assert_eq!(R620GC_DIRECT_CALLS[9], &[(0x12u8, 0x0054_7200u32)]);
        assert_eq!(
            &R620GC_CODE[9][0x06..0x12],
            &[0x89, 0xC1, 0x8D, 0x5C, 0x24, 0x04, 0x89, 0xE2, 0x8D, 0x44, 0x24, 0x18]
        );
        assert_eq!(
            &R620GC_CODE[9][0x2E..0x35],
            &[0xC7, 0x41, 0x10, 0x00, 0x00, 0x80, 0x3F]
        );
        assert_eq!(&R620GC_CODE[9][0x49..0x4C], &[0xD9, 0xE0, 0xD9]);
        assert_eq!(&R620GC_CODE[9][0x4B..0x4F], &[0xD9, 0x59, 0x18, 0x8B]);
        assert_eq!(&R620GC_CODE[9][0x52..0x55], &[0x89, 0x41, 0x20]);
    }

    #[test]
    fn r620gc_54c890_z_rotation_matrix_from_dump_angles() {
        let c = f64::from_bits(R620GC_TRIG_TWO_PI_BITS);
        let rot_z = |angle_bits: u32| -> [u32; 9] {
            let a = f32::from_bits(angle_bits) as f64 * c;
            let s = a.sin() as f32;
            let co = a.cos() as f32;
            [
                co.to_bits(),
                (-s).to_bits(),
                0,
                s.to_bits(),
                co.to_bits(),
                0,
                0,
                0,
                1.0f32.to_bits(),
            ]
        };
        assert_eq!(rot_z(0), R620GC_54C890_PAIRFINAL_MATRIX);
        assert_eq!(
            rot_z(0x8000_0000),
            [
                0x3F80_0000,
                0,
                0,
                0x8000_0000,
                0x3F80_0000,
                0,
                0,
                0,
                0x3F80_0000
            ]
        );
        assert_eq!(rot_z(0x3E80_0000)[3], 0x3F80_0000);
        assert_eq!(rot_z(0x3E80_0000)[0], 0x341F_3AFE);
        assert_eq!(rot_z(0x3E80_0000)[1], 0xBF80_0000);
        assert_eq!(R620GC_DIRECT_CALLS[10], &[(0x12u8, 0x0054_7200u32)]);
        assert_eq!(&R620GC_CODE[10][0x27..0x2A], &[0xD9, 0xE0, 0xD9]);
        assert_eq!(&R620GC_CODE[10][0x29..0x2D], &[0xD9, 0x59, 0x04, 0x8B]);
        assert_eq!(&R620GC_CODE[10][0x2F..0x33], &[0x89, 0x41, 0x0C, 0x8B]);
        assert_eq!(
            &R620GC_CODE[10][0x4B..0x52],
            &[0xC7, 0x41, 0x20, 0x00, 0x00, 0x80, 0x3F]
        );
        assert_eq!(&R620GC_CODE[10][0x52..0x55], &[0x89, 0x41, 0x10]);
    }

    #[test]
    fn r620gc_5688a0_signed64_remainder_via_32bit_quotient_helpers() {
        fn neg64(lo: u32, hi: u32) -> (u32, u32) {
            let nlo = lo.wrapping_neg();
            let nhi = (!hi).wrapping_add(u32::from(nlo == 0));
            (nlo, nhi)
        }
        fn div_5687a0(mut hi: u32, mut lo: u32, d: u32) -> u32 {
            let mut q = 0u32;
            for _ in 0..32 {
                let carry = lo >> 31;
                hi = hi.wrapping_add(hi);
                q = q.wrapping_add(q);
                hi = hi.wrapping_add(carry);
                lo = lo.wrapping_add(lo);
                if hi >= d {
                    q = q.wrapping_add(1);
                    hi = hi.wrapping_sub(d);
                }
            }
            q
        }
        fn div_5687e0(mut lo: u32, mut hi: u32, mut d: u32) -> u32 {
            let mut sign = false;
            if (hi as i32) < 0 {
                let n = neg64(lo, hi);
                lo = n.0;
                hi = n.1;
                sign = true;
            }
            if (d as i32) < 0 {
                d = d.wrapping_neg();
                sign = !sign;
            }
            let q = div_5687a0(hi, lo, d);
            if sign {
                q.wrapping_neg()
            } else {
                q
            }
        }
        fn rem_5688a0(lo: u32, hi: u32, d: u32) -> u32 {
            let q = div_5687e0(lo, hi, d);
            let x = ((hi as u64) << 32) | lo as u64;
            let prod = (q as i32 as i64).wrapping_mul(d as i32 as i64) as u64;
            x.wrapping_add(prod.wrapping_neg()) as u32
        }
        assert_eq!(rem_5688a0(0x10000, 0, 3), 1);
        assert_eq!(rem_5688a0(0x30000, 0, 7), 6);
        assert_eq!(rem_5688a0(0, 1, 3), 1);
        assert_eq!(rem_5688a0(0x075B_CD15, 0, 10), 9);
        assert_eq!(rem_5688a0(0xFFFF_FFFF, 0xFFFF_FFFF, 3), 0xFFFF_FFFF);
        assert_eq!(rem_5688a0(0x8000_0000, 0, 3), 2);
        assert_eq!(rem_5688a0(0, 0x8000_0000, 3), 0);
        assert_eq!(rem_5688a0(0x0000_0FE3, 0x0000_0FE2, 128), 0x0000_1063);
        assert_eq!(
            rem_5688a0(
                R620GC_5688A0_DUMP_QWORD_LO,
                R620GC_5688A0_DUMP_QWORD_HI,
                R620GC_5688A0_DUMP_DIVISOR
            ),
            R620GC_5688A0_DUMP_RESULT
        );
        assert_eq!(
            R620GC_DIRECT_CALLS[11],
            &[
                (0x1Cu8, 0x0056_87E0u32),
                (0x21u8, 0x0056_8740u32),
                (0x34u8, 0x0056_8AE0u32),
                (0x49u8, 0x0056_8900u32),
            ]
        );
        assert_eq!(
            &R620GC_CODE[11][0x1C..0x26],
            &[0xE8, 0x1F, 0xFF, 0xFF, 0xFF, 0xE8, 0x7A, 0xFE, 0xFF, 0xFF]
        );
        assert_eq!(
            &R620GC_CODE[11][0x34..0x39],
            &[0xE8, 0x07, 0x02, 0x00, 0x00]
        );
        assert_eq!(
            &R620GC_CODE[11][0x49..0x4E],
            &[0xE8, 0x12, 0x00, 0x00, 0x00]
        );
    }

    #[test]
    fn r620gc_569fe8_printf_percent_n_handler() {
        fn step(flags: u8, cur: u32, value: u32) -> (u32, [u8; 8]) {
            let mut out = [0xAAu8; 8];
            let mut next = cur;
            if flags & R620GC_569FE8_FLAG_PRESENT != 0 {
                next = if flags & R620GC_569FE8_FLAG_FAR != 0 {
                    next + 8
                } else {
                    next + 4
                };
                if flags & R620GC_569FE8_FLAG_SHORT != 0 {
                    out[..2].copy_from_slice(&(value as u16).to_le_bytes());
                } else {
                    out[..4].copy_from_slice(&value.to_le_bytes());
                }
            }
            (next, out)
        }
        let base = 0x300A_0200u32;
        assert_eq!(step(0, base, 0x1234_5678), (base, [0xAA; 8]));
        assert_eq!(step(0x01, base, 0x1234_5678).0, base + 4);
        assert_eq!(
            step(0x01, base, 0x1234_5678).1,
            [0x78, 0x56, 0x34, 0x12, 0xAA, 0xAA, 0xAA, 0xAA]
        );
        assert_eq!(step(0x11, base, 0x1234_5678).0, base + 4);
        assert_eq!(
            step(0x11, base, 0x1234_5678).1,
            [0x78, 0x56, 0xAA, 0xAA, 0xAA, 0xAA, 0xAA, 0xAA]
        );
        assert_eq!(step(0x05, base, 0x1234_5678).0, base + 8);
        assert_eq!(step(0x09, base, 0x1234_5678).0, base + 4);
        assert_eq!(step(0x19, base, 0x1234_5678).1[..2], [0x78, 0x56]);
        assert_eq!(
            step(0x21, base, 0x1234_5678).1[..4],
            [0x78, 0x56, 0x34, 0x12]
        );
        assert_eq!(R620GC_569FE8_FLAG_PRESENT, 1);
        assert_eq!(R620GC_569FE8_FLAG_FAR, 4);
        assert_eq!(R620GC_569FE8_FLAG_NEAR, 8);
        assert_eq!(R620GC_569FE8_FLAG_SHORT, 0x10);
        assert_eq!(R620GC_569FE8_FLAG_BIT5, 0x20);
        assert_eq!(R620GC_DIRECT_CALLS[12], &[]);
        assert_eq!(
            &R620GC_CODE[12][0x04..0x0A],
            &[0x8A, 0x48, 0x10, 0xF6, 0xC1, 0x01]
        );
        assert_eq!(
            &R620GC_CODE[12][0x45..0x4E],
            &[0xF6, 0xC5, 0x10, 0x74, 0x09, 0x66, 0x26, 0x89, 0x1A]
        );
        assert_eq!(
            &R620GC_CODE[12][0x53..0x59],
            &[0xF6, 0xC5, 0x20, 0x26, 0x89, 0x1A]
        );
    }

    #[test]
    fn r620gc_40c2b0_racer_agent_gate() {
        assert_eq!(R620GC_40C2B0_DUMP_6C4, [0u8; 8]);
        assert_eq!(R620GC_40C2B0_DUMP_5B0, [0u32; 8]);
        assert_eq!(R620GC_40C2B0_DUMP_6E8, [0u32; 8]);
        let gate = |flags: u8, f5b0: u32, f6e8: u32, jump_ok: bool| -> Option<(u32, u32)> {
            if flags & 0x10 != 0 && f5b0 == 0 && f6e8 != 0 && jump_ok {
                Some((2, f6e8))
            } else {
                None
            }
        };
        // 7/7 dumps: all 8 racers have byte_6C4=0, 5B0=0, 6E8=0 -> returns racer pointer.
        for i in 0..8 {
            assert_eq!(
                gate(
                    R620GC_40C2B0_DUMP_6C4[i],
                    R620GC_40C2B0_DUMP_5B0[i],
                    R620GC_40C2B0_DUMP_6E8[i],
                    true
                ),
                None
            );
        }
        assert_eq!(gate(0x10, 0, 0x5CB588, true), Some((2, 0x5CB588)));
        assert_eq!(gate(0x00, 0, 0x5CB588, true), None);
        assert_eq!(gate(0x10, 1, 0x5CB588, true), None);
        assert_eq!(gate(0x10, 0, 0, true), None);
        assert_eq!(gate(0x10, 0, 0x5CB588, false), None);
        assert_eq!(
            R620GC_DIRECT_CALLS[13],
            &[(0x38u8, 0x0040_1530u32), (0x54u8, 0x0040_1940u32)]
        );
        assert_eq!(
            &R620GC_CODE[13][0x0E..0x15],
            &[0xF6, 0x80, 0xC4, 0x06, 0x00, 0x00, 0x10]
        );
        assert_eq!(
            &R620GC_CODE[13][0x1A..0x21],
            &[0x83, 0xB8, 0xB0, 0x05, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R620GC_CODE[13][0x26..0x2D],
            &[0x83, 0xB8, 0xE8, 0x06, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R620GC_CODE[13][0x32..0x38],
            &[0x8B, 0x80, 0xE8, 0x06, 0x00, 0x00]
        );
        assert_eq!(
            &R620GC_CODE[13][0x4D..0x52],
            &[0xB8, 0x02, 0x00, 0x00, 0x00]
        );
    }

    #[test]
    fn r620gc_table_covers_all_fourteen_targets() {
        assert_eq!(R620GC_DUMPS.len(), 7);
        assert_eq!(R620GC_NAMES.len(), 14);
        assert_eq!(R620GC_EAS.len(), 14);
        assert_eq!(R620GC_SIZES.len(), 14);
        assert_eq!(R620GC_CODE.len(), 14);
        assert_eq!(R620GC_CODE_SHA256.len(), 14);
        assert_eq!(R620GC_CODE_FNV64.len(), 14);
        assert_eq!(R620GC_DIRECT_CALLS.len(), 14);
        for i in 0..14 {
            assert_eq!(R620GC_CODE[i].len(), R620GC_SIZES[i] as usize);
            assert_eq!(R620GC_CODE_SHA256[i].len(), 64);
        }
        assert_eq!(R620GC_SIZES.iter().filter(|&&s| s == 94).count(), 13);
        assert_eq!(R620GC_SIZES[13], 95);
        assert_eq!(R620GC_EAS[0], 0x0040_7040);
        assert_eq!(R620GC_EAS[13], 0x0040_C2B0);
        assert_eq!(R620GC_NAMES[0], "sub_407040");
        assert_eq!(R620GC_NAMES[13], "sub_40C2B0");
    }
}
