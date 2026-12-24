//! Round 615 Batch EV -- dump-numeric alignment of 14 functions (81-85 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! The dump globals/tables quoted in the tests were read through the same kit.
//! No image or perceptual metric is used.

#![allow(dead_code)]

use std::cell::Cell;

/// Dump order used by every `R615EV_*` per-dump array.
pub const R615EV_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R615EV_NAMES: [&str; 14] = [
    "sub_4BCCF0",
    "sub_5764B0",
    "sub_505FF0",
    "sub_58BA9E",
    "sub_552C30",
    "sub_55B180",
    "sub_49E800",
    "sub_4E6BD0",
    "sub_5687E0",
    "sub_40C9E0",
    "sub_4C19F0",
    "sub_52E380",
    "sub_56B760",
    "sub_56B860",
];

pub const R615EV_EAS: [u32; 14] = [
    0x004BCCF0, 0x005764B0, 0x00505FF0, 0x0058BA9E, 0x00552C30, 0x0055B180, 0x0049E800, 0x004E6BD0,
    0x005687E0, 0x0040C9E0, 0x004C19F0, 0x0052E380, 0x0056B760, 0x0056B860,
];

pub const R615EV_SIZES: [u16; 14] = [81, 81, 82, 82, 83, 83, 84, 84, 84, 85, 85, 85, 85, 85];

pub const R615EV_CODE_SHA256: [&str; 14] = [
    "60396f99dad7a5edd0409096af1bf029c4d5c4d78e6548aa499544635be9da43",
    "d236a701fdbad0a1dedb45dbb85ed811643e98aa76b8ae87ed3da3ba744e1eb3",
    "552365cf1a7279a068123e38f2545157b2f52b921ec959e24d877ad1c72c104d",
    "77c794246a92f8c492187d0d886b3598ced3b11fcb1afffc3233e11c79074503",
    "ca5f24b8d3c7ee34d291070257e257c3ae0057a6dbf670a6b7e27093d94f8865",
    "25b757095cb49c4e290b3d59aab1456d13294e137eec0159b5c6679218f33d25",
    "acdab7223516865310492c1638370105a261ecb7cdd3bdaa0ee546bb01d5eeb1",
    "8760a2291764a4379ae0b62338d09188c584ffe013f3ebc246ef7440373e27b2",
    "438b0e7f9849e72d4ac8e18fd5b67365a3a00a993c2e5dfdb1fc3ae3a5e866c3",
    "326c22b895da545b847aa5904bd7a6ffba53858789c5b800e2fe5fb5095a69e2",
    "caea6a8054599a112b071abdb0d7b6aaeb13d0947c66a00e9f5a30979edb8c73",
    "34e0326a9534a5d47f3a4822da6f7a35a47ccc90b5fc65095aa8be604c4456f1",
    "5e0db2641e08ad48f6562189120f7823a7550e12d48b03c1f0720e968bfc044c",
    "5d4c84153e068914eee237a7e9ad218e585c6054cf317c3694dfbd64cb3f5ab4",
];

pub const R615EV_CODE_FNV64: [u64; 14] = [
    0xF52F19CC3F74178E,
    0xB9270A4381F169AF,
    0x2A8FB4A7D91E835E,
    0xC1594169BEA8C6E7,
    0xC79CC3DA0B53F42D,
    0xF50D8B282D20FD21,
    0x5DAAF5C77ABEF3F9,
    0xDEFECAC45B96C440,
    0x582A6A76F7800677,
    0xEE905648EB34726A,
    0x39BBD9B24F9592B2,
    0x2D48F166F74A1D83,
    0xD4079FF679297685,
    0x4F60697FA20A002D,
];

pub const R615EV_CODE: [&[u8]; 14] = [
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x0F, 0xBF, 0x45, 0x1A, 0x8D, 0x48,
        0xFF, 0x0F, 0xBF, 0x45, 0x18, 0x8D, 0x58, 0xFF, 0x68, 0xC5, 0x51, 0x08, 0x80, 0x0F, 0xBF,
        0x45, 0x14, 0x68, 0xC5, 0x51, 0x08, 0x80, 0x8D, 0x50, 0x01, 0x68, 0xC5, 0x51, 0x08, 0x80,
        0x0F, 0xBF, 0x45, 0x16, 0x68, 0xC5, 0x51, 0x08, 0x80, 0x40, 0xE8, 0xF4, 0xAA, 0x07, 0x00,
        0x8B, 0x45, 0x1C, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D,
        0x5A, 0x59, 0x5B, 0xC2, 0x0C, 0x00,
    ],
    &[
        0x56, 0x57, 0x89, 0xC6, 0x89, 0xDF, 0xE8, 0xF5, 0xF4, 0xFF, 0xFF, 0x31, 0xDB, 0x85, 0xC0,
        0x74, 0x36, 0x8B, 0x1D, 0x50, 0x6D, 0x9E, 0x00, 0x01, 0xCB, 0x8D, 0x0C, 0xB5, 0x00, 0x00,
        0x00, 0x00, 0x8B, 0x81, 0xB0, 0x1E, 0xA1, 0x00, 0x3B, 0x50, 0x10, 0x7E, 0x11, 0x3B, 0x1D,
        0x50, 0x6D, 0x9E, 0x00, 0x7E, 0x09, 0x31, 0xC0, 0xE8, 0xA6, 0x02, 0xFD, 0xFF, 0xEB, 0xE4,
        0x89, 0xFB, 0x89, 0xF0, 0xE8, 0x3B, 0xFE, 0xFF, 0xFF, 0x89, 0xC3, 0x89, 0xD8, 0x5F, 0x5E,
        0x8D, 0x40, 0x00, 0x8B, 0xC9, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x55, 0x89, 0xE5, 0x31, 0xD2, 0x89, 0x15, 0xB4, 0x88, 0x82, 0x00,
        0xE8, 0xFC, 0xF3, 0xFF, 0xFF, 0x8B, 0x0D, 0x50, 0x8E, 0x82, 0x00, 0x85, 0xC9, 0x74, 0x07,
        0x89, 0xC8, 0xE8, 0xFB, 0x4F, 0x04, 0x00, 0x6A, 0x40, 0xBA, 0x11, 0x00, 0x00, 0x00, 0x8B,
        0x0D, 0x00, 0x3D, 0x7C, 0x00, 0xA1, 0x98, 0xF0, 0x5C, 0x00, 0x31, 0xDB, 0x31, 0xF6, 0x89,
        0x1D, 0x50, 0x8E, 0x82, 0x00, 0xE8, 0xBA, 0x81, 0xF2, 0xFF, 0x89, 0x35, 0xB8, 0x88, 0x82,
        0x00, 0x5D, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x83, 0x3D, 0xD0, 0xAC, 0x5C, 0x00, 0x00, 0x55, 0x8B, 0xEC, 0x75, 0x1F, 0x68, 0xD0, 0xAC,
        0x5C, 0x00, 0x68, 0x7C, 0x9E, 0x5C, 0x00, 0xE8, 0x3F, 0xE2, 0xFF, 0xFF, 0x85, 0xC0, 0x74,
        0x0C, 0xC7, 0x05, 0xD0, 0xAC, 0x5C, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xEB, 0x23, 0x83, 0x3D,
        0xD0, 0xAC, 0x5C, 0x00, 0xFF, 0xB8, 0x49, 0x00, 0x00, 0x80, 0x74, 0x15, 0xFF, 0x75, 0x18,
        0xFF, 0x75, 0x14, 0xFF, 0x75, 0x10, 0xFF, 0x75, 0x0C, 0xFF, 0x75, 0x08, 0xFF, 0x15, 0xD0,
        0xAC, 0x5C, 0x00, 0x5D, 0xC2, 0x14, 0x00,
    ],
    &[
        0x51, 0x52, 0x89, 0xC2, 0x8B, 0x0D, 0x48, 0x9A, 0x5B, 0x00, 0xA1, 0x64, 0x44, 0x5C, 0x00,
        0xFF, 0x51, 0x18, 0x8B, 0x0D, 0x48, 0x9A, 0x5B, 0x00, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00,
        0x00, 0xFF, 0x51, 0x14, 0xA3, 0x64, 0x44, 0x5C, 0x00, 0x89, 0x15, 0x60, 0x44, 0x5C, 0x00,
        0x31, 0xC0, 0x85, 0xD2, 0x7E, 0x1D, 0x31, 0xD2, 0x8B, 0x0D, 0x64, 0x44, 0x5C, 0x00, 0x89,
        0x04, 0x11, 0x8B, 0x0D, 0x60, 0x44, 0x5C, 0x00, 0x40, 0x83, 0xC2, 0x04, 0x39, 0xC8, 0x7C,
        0xE9, 0x8D, 0x44, 0x20, 0x00, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x57, 0xFF, 0x15, 0x1C, 0x80, 0x9E, 0x00, 0x89, 0xC1, 0x31, 0xD2,
        0x31, 0xF6, 0x8B, 0x9A, 0xF0, 0x59, 0x5C, 0x00, 0x3B, 0x59, 0x34, 0x7F, 0x19, 0xC1, 0xE3,
        0x02, 0x8B, 0x41, 0x38, 0x01, 0xD8, 0x8B, 0x38, 0x85, 0xFF, 0x74, 0x0B, 0x89, 0xF8, 0xE8,
        0xBF, 0xFF, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x10, 0x83, 0xC2, 0x04, 0x83, 0xFA, 0x04, 0x7C,
        0xD4, 0x89, 0xF0, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC3, 0x8B, 0xB2, 0xF0, 0x59, 0x5C, 0x00,
        0x89, 0xF0, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x1C, 0x01, 0x00, 0x00, 0x89, 0x45, 0xFC, 0xBA, 0x03,
        0x01, 0x00, 0x00, 0x8D, 0x85, 0xE4, 0xFE, 0xFF, 0xFF, 0xE8, 0x43, 0x51, 0x0B, 0x00, 0x31,
        0xC0, 0x8A, 0x85, 0xE4, 0xFE, 0xFF, 0xFF, 0x8D, 0x55, 0xE8, 0x83, 0xE8, 0x40, 0xE8, 0xD0,
        0x51, 0x0B, 0x00, 0x85, 0xC0, 0x75, 0x12, 0x8B, 0x45, 0xEC, 0xF7, 0x65, 0xF4, 0x72, 0x0E,
        0xF7, 0x65, 0xF0, 0x72, 0x09, 0x3B, 0x45, 0xFC, 0x73, 0x04, 0x31, 0xC0, 0xEB, 0x05, 0xB8,
        0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x31, 0xD2, 0x89, 0x55, 0xF8, 0x89, 0x55,
        0xF4, 0xEB, 0x06, 0x8B, 0x45, 0xF4, 0xFF, 0x45, 0xF4, 0x81, 0x7D, 0xF4, 0xF0, 0x00, 0x00,
        0x00, 0x7D, 0x2A, 0x8B, 0x55, 0xF4, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0,
        0xBA, 0x0C, 0xB0, 0x81, 0x00, 0xC1, 0xE0, 0x04, 0x01, 0xC2, 0x89, 0x55, 0xFC, 0x8B, 0x45,
        0xFC, 0x8B, 0x38, 0x85, 0xFF, 0x75, 0xCF, 0x8B, 0x45, 0xFC, 0x89, 0x45, 0xF8, 0xEB, 0xC7,
        0x8B, 0x45, 0xF8, 0x89, 0xEC, 0x5D, 0x5F, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x8B, 0x4C, 0x24, 0x1C, 0x8B, 0x5C, 0x24, 0x18, 0x31, 0xD2, 0x85,
        0xDB, 0x7C, 0x28, 0x85, 0xC9, 0x7D, 0x05, 0x80, 0xF2, 0x01, 0xF7, 0xD9, 0x51, 0x8B, 0x6C,
        0x24, 0x1C, 0x55, 0x8B, 0x44, 0x24, 0x1C, 0x50, 0xE8, 0x95, 0xFF, 0xFF, 0xFF, 0x89, 0xC1,
        0x85, 0xD2, 0x74, 0x02, 0xF7, 0xD8, 0x5D, 0x5A, 0x59, 0x5B, 0xC2, 0x0C, 0x00, 0x57, 0x56,
        0x53, 0x8B, 0x7C, 0x24, 0x20, 0x57, 0x8D, 0x74, 0x24, 0x24, 0xBA, 0x01, 0x00, 0x00, 0x00,
        0xE8, 0xB0, 0x02, 0x00, 0x00, 0x5E, 0x5F, 0xEB, 0xBE,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF8, 0x83, 0x7D, 0xF8,
        0x00, 0x74, 0x3D, 0x8B, 0x45, 0xF0, 0xD9, 0x00, 0x8B, 0x45, 0xF8, 0xD8, 0x60, 0x08, 0xD9,
        0x5D, 0xF4, 0x8B, 0x45, 0xF0, 0xD9, 0x40, 0x08, 0x8B, 0x45, 0xF8, 0xD8, 0x60, 0x10, 0xD9,
        0x5D, 0xFC, 0xD9, 0x45, 0xFC, 0xD8, 0xC8, 0xD9, 0x45, 0xF4, 0xD8, 0xC8, 0xDE, 0xC1, 0xDC,
        0x1D, 0xD8, 0x14, 0x59, 0x00, 0xDF, 0xE0, 0x9E, 0x77, 0x09, 0xB8, 0x01, 0x00, 0x00, 0x00,
        0x89, 0xEC, 0x5D, 0xC3, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0xA1, 0x98, 0x3C, 0x7C, 0x00, 0x8B, 0x04, 0x45, 0x7E, 0x45, 0x5B, 0x00,
        0xC1, 0xF8, 0x10, 0xA3, 0xB0, 0x3C, 0x7C, 0x00, 0xA1, 0x9C, 0x3C, 0x7C, 0x00, 0x8B, 0x04,
        0x45, 0x7E, 0x45, 0x5B, 0x00, 0xC1, 0xF8, 0x10, 0xA3, 0xB4, 0x3C, 0x7C, 0x00, 0xA1, 0xA0,
        0x3C, 0x7C, 0x00, 0x8B, 0x04, 0x45, 0x7E, 0x45, 0x5B, 0x00, 0xC1, 0xF8, 0x10, 0xA3, 0xB8,
        0x3C, 0x7C, 0x00, 0xA1, 0xA4, 0x3C, 0x7C, 0x00, 0x8B, 0x04, 0x45, 0x7E, 0x45, 0x5B, 0x00,
        0xC1, 0xF8, 0x10, 0xA3, 0xBC, 0x3C, 0x7C, 0x00, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF4, 0x8D,
        0x5D, 0xFC, 0x8D, 0x55, 0xF8, 0xE8, 0x67, 0xE3, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x0F, 0x68,
        0x52, 0xF6, 0x59, 0x00, 0xE8, 0x39, 0x2D, 0xED, 0xFF, 0x83, 0xC4, 0x04, 0xEB, 0x21, 0x8B,
        0x45, 0xF8, 0x83, 0x78, 0x28, 0x00, 0x75, 0x18, 0x8B, 0x45, 0xFC, 0x83, 0x78, 0x08, 0x00,
        0x74, 0x08, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3, 0xB8, 0x01, 0x00, 0x00, 0x00,
        0xEB, 0x02, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0x55, 0x89, 0xC1, 0x89, 0xD6, 0x89, 0xDD, 0x31, 0xFF, 0x85, 0xDB, 0x7E,
        0x40, 0x8B, 0x19, 0x09, 0xDB, 0x74, 0x25, 0x89, 0xD8, 0x81, 0xE3, 0x00, 0x00, 0xF8, 0x00,
        0xC1, 0xEB, 0x09, 0x89, 0xC2, 0xC1, 0xE8, 0x03, 0x81, 0xE2, 0x00, 0xF8, 0x00, 0x00, 0xC1,
        0xEA, 0x06, 0x83, 0xE0, 0x1F, 0x01, 0xC3, 0x8D, 0x9C, 0x13, 0x00, 0x80, 0x00, 0x00, 0x83,
        0xC6, 0x02, 0x83, 0xC1, 0x04, 0x47, 0x66, 0x89, 0x5E, 0xFE, 0x39, 0xEF, 0x7C, 0xC6, 0x8D,
        0x80, 0x00, 0x00, 0x00, 0x00, 0x5D, 0x5F, 0x5E, 0x59, 0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0x55, 0x89, 0xC1, 0x89, 0xD6, 0x89, 0xDD, 0x31, 0xFF, 0x85, 0xDB, 0x7E,
        0x40, 0x8B, 0x19, 0x89, 0xD8, 0x81, 0xE3, 0x00, 0x00, 0xF8, 0x00, 0xC1, 0xEB, 0x08, 0x89,
        0xC2, 0xC1, 0xE8, 0x03, 0x81, 0xE2, 0x00, 0xFC, 0x00, 0x00, 0xC1, 0xEA, 0x05, 0x83, 0xE0,
        0x1F, 0x01, 0xC3, 0x01, 0xD3, 0x83, 0xC6, 0x02, 0x83, 0xC1, 0x04, 0x47, 0x66, 0x89, 0x5E,
        0xFE, 0x39, 0xEF, 0x7C, 0xCF, 0x8D, 0x80, 0x00, 0x00, 0x00, 0x00, 0x8D, 0x92, 0x00, 0x00,
        0x00, 0x00, 0x8D, 0x40, 0x00, 0x5D, 0x5F, 0x5E, 0x59, 0xC3,
    ],
];

pub const R615EV_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[(55, 0x00537820)],
    &[(6, 0x005759B0), (53, 0x00546790), (64, 0x00576330)],
    &[(15, 0x00505400), (32, 0x0054B010), (65, 0x0042E1F0)],
    &[(22, 0x00589CF8)],
    &[],
    &[(44, 0x0055B170)],
    &[(24, 0x00553960), (43, 0x00553A00)],
    &[],
    &[(38, 0x005687A0), (75, 0x00568AE0)],
    &[],
    &[],
    &[(20, 0x0052C700), (34, 0x004010E0)],
    &[],
    &[],
];

/// Decode the `call rel32` target at `off` in a dumped body.
pub fn r615ev_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let end = off.checked_add(5)?;
    if code.get(off..end)?.first() != Some(&0xE8) {
        return None;
    }
    let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
    Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
}

// ===========================================================================
// 0x004BCCF0 -- 81 B: inset rectangle via sub_537820; returns third argument.
// ===========================================================================

/// Four identical stack colours pushed before the call at +55.
pub const R615EV_4BCCF0_COLOR: u32 = 0x8008_51C5;

/// `sub_4BCCF0` @ 0x004BCCF0.
///
/// `a1`/`a2` are two packed `i16` pairs (low word = x, high word = y).
/// The dumped body sign-extends the four words, adds +1 to the first pair and
/// -1 to the second pair, then calls `sub_537820` with eax=y1+1, edx=x1+1,
/// ecx=y2-1, ebx=x2-1 and four stack args `0x800851C5`.  It returns `a3`
/// (the `inc dword [ebp-4]` is dead and does not change the return value).
pub fn r615ev_4bccf0(
    a1: u32,
    a2: u32,
    a3: u32,
    mut call_537820: impl FnMut([i32; 4], [u32; 4]),
) -> u32 {
    let x1 = a1 as i16 as i32;
    let y1 = (a1 >> 16) as i16 as i32;
    let x2 = a2 as i16 as i32;
    let y2 = (a2 >> 16) as i16 as i32;
    call_537820([y1 + 1, x1 + 1, y2 - 1, x2 - 1], [R615EV_4BCCF0_COLOR; 4]);
    a3
}

// ===========================================================================
// 0x005764B0 -- 81 B: queue poll with deadline; forwards to sub_576330.
// ===========================================================================

/// `sub_5764B0` @ 0x005764B0 (eax=a1, ebx=a2, edx=ready_at, ecx=delta).
///
/// Guard `sub_5759B0(a1)`: `a1 < 0x10 && dword_A11EB0[a1] != 0`.  When the guard
/// fails, return 0.  Otherwise `deadline = dword_9E6D50 + delta`; while
/// `ready_at > row[a1].field_0x10 && deadline > dword_9E6D50`, call
/// `sub_546790(0)` (= `SleepEx(0, true)`).  Finally return
/// `sub_576330(a1, ready_at, a1*4, a2)`.
///
/// `base_time` is a `Cell` because the real sleep lets the global advance.
pub fn r615ev_5764b0<G, R, S, F>(
    a1: u32,
    a2: u32,
    ready_at: i32,
    delta: i32,
    guard: G,
    base_time: &Cell<i32>,
    row_deadline: R,
    mut sleep0: S,
    mut forward: F,
) -> i32
where
    G: FnOnce(u32) -> bool,
    R: Fn(u32) -> i32,
    S: FnMut(),
    F: FnMut(u32, i32, u32, u32) -> i32,
{
    if !guard(a1) {
        return 0;
    }
    let deadline = base_time.get().wrapping_add(delta);
    while ready_at > row_deadline(a1) && deadline > base_time.get() {
        sleep0();
    }
    forward(a1, ready_at, a1.wrapping_mul(4), a2)
}

// ===========================================================================
// 0x00505FF0 -- 82 B: reset/clear a device or audio object.
// ===========================================================================

pub const R615EV_505FF0_ARG_EDX: u32 = 0x11;
pub const R615EV_505FF0_ARG_STACK: u8 = 0x40;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R615ev505ff0Result {
    pub ret: i32,
    pub g_8288b4: u32,
    pub g_8288b8: u32,
    pub g_828e50: u32,
}

/// `sub_505FF0` @ 0x00505FF0 (`this` in ecx).
///
/// Clears `dword_8288B4`, calls `sub_505400(this)`, frees `dword_828E50` via
/// `sub_54B010` when nonzero, clears it, then calls
/// `sub_42E1F0(eax=5CF098[0], edx=0x11, ecx=7C3D00, stack=0x40)` and clears
/// `dword_8288B8`.  The callee's result is returned unchanged.
pub fn r615ev_505ff0(
    this: u32,
    g_828e50_initial: u32,
    g_5cf098_0: u32,
    g_7c3d00: u32,
    mut call_505400: impl FnMut(u32),
    mut free_54b010: impl FnMut(u32),
    mut call_42e1f0: impl FnMut(u32, u32, u32, u8) -> i32,
) -> R615ev505ff0Result {
    let mut g_828e50 = g_828e50_initial;
    call_505400(this);
    if g_828e50 != 0 {
        free_54b010(g_828e50);
    }
    g_828e50 = 0;
    let ret = call_42e1f0(
        g_5cf098_0,
        R615EV_505FF0_ARG_EDX,
        g_7c3d00,
        R615EV_505FF0_ARG_STACK,
    );
    R615ev505ff0Result {
        ret,
        g_8288b4: 0,
        g_8288b8: 0,
        g_828e50,
    }
}

// ===========================================================================
// 0x0058BA9E -- 82 B: lazy TAPI `lineInitialize` import wrapper.
// ===========================================================================

pub const R615EV_58BA9E_ERR: u32 = 0x8000_0049;
pub const R615EV_58BA9E_FAILED: u32 = 0xFFFF_FFFF;

/// `sub_58BA9E` @ 0x0058BA9E (stdcall, five stack args).
///
/// `dword_5CACD0` is the cache: 0 = unresolved, -1 = failed, otherwise the
/// function pointer.  On the first call it calls
/// `GetTheFunctionPtr("lineInitialize", &dword_5CACD0)` (`sub_589CF8`).
/// A nonzero resolver result is stored as the -1 sentinel and returned; 0
/// falls through and invokes the resolved pointer with the five args.  Later
/// calls with -1 return `0x80000049` without resolving; any other nonzero
/// cache value is invoked directly.
pub fn r615ev_58ba9e(
    cache: &mut u32,
    args: [u32; 5],
    mut resolve: impl FnMut(&mut u32) -> u32,
    mut invoke: impl FnMut(u32, [u32; 5]) -> u32,
) -> u32 {
    if *cache == 0 {
        let err = resolve(cache);
        if err != 0 {
            *cache = R615EV_58BA9E_FAILED;
            return err;
        }
    }
    if *cache == R615EV_58BA9E_FAILED {
        return R615EV_58BA9E_ERR;
    }
    invoke(*cache, args)
}

// ===========================================================================
// 0x00552C30 -- 83 B: resize an index array via two vtable calls.
// ===========================================================================

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R615ev552c30Result {
    pub ret: u32,
    pub indices: Vec<u32>,
}

/// `sub_552C30` @ 0x00552C30 (a1 in eax).
///
/// Calls `off_5B9A48[6](obj, a1)` (vtable +0x18 -> 0x0055B750), then
/// `off_5B9A48[5](a1*4)` (vtable +0x14 -> 0x0055B820), which returns the new
/// count in edx and the buffer pointer in eax.  It stores those in
/// `dword_5C4460`/`dword_5C4464` and fills the buffer with `0..count`.
/// Returns the count (0 when count <= 0).
pub fn r615ev_552c30(
    a1: u32,
    mut call_slot6: impl FnMut(u32),
    mut call_slot5: impl FnMut() -> u64,
) -> R615ev552c30Result {
    call_slot6(a1);
    let v = call_slot5();
    let count = (v >> 32) as u32;
    let mut indices = Vec::new();
    if (count as i32) > 0 {
        indices.reserve(count as usize);
        for i in 0..count {
            indices.push(i);
        }
        R615ev552c30Result {
            ret: count,
            indices,
        }
    } else {
        R615ev552c30Result { ret: 0, indices }
    }
}

// ===========================================================================
// 0x0055B180 -- 83 B: probe one hard-coded id (4) through a context callback.
// ===========================================================================

pub const R615EV_55B180_ID: u32 = 4;
pub const R615EV_55B170_FLAG: u32 = 4;

pub struct R615ev55b180Context {
    pub field_34: u32,
    pub field_38: Vec<u32>,
}

/// `sub_55B180` @ 0x0055B180 (a1 in edi).
///
/// Calls the callback at `dword_9E801C(a1)` and gets a context.  The single
/// candidate id is `dword_5C59F0[0]` (4).  It returns 4 when
/// `4 <= field_34` and `field_38[4]` is nonzero with bit 2 clear
/// (`sub_55B170(v) = v & 4`), otherwise 0.
pub fn r615ev_55b180(a1: u32, get_context: impl FnOnce(u32) -> R615ev55b180Context) -> u32 {
    let ctx = get_context(a1);
    if R615EV_55B180_ID <= ctx.field_34 {
        if let Some(&v) = ctx.field_38.get(R615EV_55B180_ID as usize) {
            if v != 0 && (v & R615EV_55B170_FLAG) == 0 {
                return R615EV_55B180_ID;
            }
        }
    }
    0
}

// ===========================================================================
// 0x0049E800 -- 84 B: is the free disk space at least `required_bytes`?
// ===========================================================================

pub const R615EV_49E800_CWD_SIZE: u32 = 0x103;
pub const R615EV_49E800_DRIVE_BIAS: u32 = 0x40;

/// `sub_49E800` @ 0x0049E800 (eax=required_bytes, ecx=destination for getcwd).
///
/// Calls `getcwd_(buf, 0x103)`, then `dos_getdiskfree_(buf[0]-0x40, &out)`
/// (`sub_553960`, `sub_553A00`).  With
/// `out = [total_clusters, free_clusters, sectors_per_cluster, bytes_per_sector]`
/// it returns true iff the diskfree call succeeded and either
/// `free * bytes_per_sector` overflows 32 bits, or multiplying by
/// `sectors_per_cluster` overflows, or the final 32-bit product is
/// `>= required_bytes`.
pub fn r615ev_49e800(
    required_bytes: u32,
    mut getcwd: impl FnMut(&mut [u8; 0x11C], u32),
    mut diskfree: impl FnMut(i32, &mut [u32; 4]) -> bool,
) -> bool {
    let mut cwd = [0u8; 0x11C];
    getcwd(&mut cwd, R615EV_49E800_CWD_SIZE);
    let drive = (cwd[0] as u32).wrapping_sub(R615EV_49E800_DRIVE_BIAS) as i32;
    let mut out = [0u32; 4];
    if !diskfree(drive, &mut out) {
        return false;
    }
    let (p1, o1) = out[1].overflowing_mul(out[3]);
    if o1 {
        return true;
    }
    let (p2, o2) = p1.overflowing_mul(out[2]);
    if o2 {
        return true;
    }
    p2 >= required_bytes
}

// ===========================================================================
// 0x004E6BD0 -- 84 B: last free slot in a 240-entry x 0x30 table.
// ===========================================================================

pub const R615EV_4E6BD0_BASE: u32 = 0x0081_B00C;
pub const R615EV_4E6BD0_STRIDE: u32 = 0x30;
pub const R615EV_4E6BD0_COUNT: usize = 240;
pub const R615EV_4E6BD0_DUMP_RET: u32 = 0x0081_DCDC;

/// `sub_4E6BD0` @ 0x004E6BD0.
///
/// Scans 240 records at `dword_81B00C` with stride 0x30 and returns the address
/// of the last record whose first dword is 0 (0 when none is free).
pub fn r615ev_4e6bd0(first_dwords: &[u32]) -> u32 {
    let mut result = 0u32;
    for i in 0..R615EV_4E6BD0_COUNT {
        let v = first_dwords.get(i).copied().unwrap_or(0);
        if v == 0 {
            result = R615EV_4E6BD0_BASE.wrapping_add(R615EV_4E6BD0_STRIDE * i as u32);
        }
    }
    result
}

// ===========================================================================
// 0x005687E0 -- 84 B: signed 64/32 division (32 quotient bits).
// ===========================================================================

/// `sub_5687E0` @ 0x005687E0 (stdcall: lo, hi, divisor).
///
/// `(a1, a2)` is a 64-bit dividend (`lo`, `hi` signed); `a3` is a signed
/// 32-bit divisor.  A negative dividend is negated with `sub_568AE0` (64-bit
/// two's complement), a negative divisor is negated, and the sign of the
/// quotient is the XOR of the two signs.  `sub_5687A0` performs 32 iterations
/// of shift/subtract on `(lo, hi)` and yields 32 quotient bits (so it assumes
/// the quotient fits in 32 bits; otherwise the low 32 bits are produced).
/// The result is returned in eax.
pub fn r615ev_5687e0(lo: u32, hi: i32, divisor: i32) -> i32 {
    let mut a1 = lo;
    let mut a2 = hi as u32;
    let mut neg = false;
    if hi < 0 {
        let (nlo, carry) = (!a1).overflowing_add(1);
        let nhi = (!a2).wrapping_add(carry as u32);
        a1 = nlo;
        a2 = nhi;
        neg = true;
    }
    let mut d = divisor as u32;
    if divisor < 0 {
        d = d.wrapping_neg();
        neg = !neg;
    }
    let mut rem = a2;
    let mut low = a1;
    let mut q = 0u32;
    for _ in 0..32 {
        q = q.wrapping_shl(1);
        let carry = low >> 31;
        low = low.wrapping_shl(1);
        rem = rem.wrapping_shl(1).wrapping_add(carry);
        if rem >= d {
            q = q.wrapping_add(1);
            rem = rem.wrapping_sub(d);
        }
    }
    if neg {
        q = q.wrapping_neg();
    }
    q as i32
}

// ===========================================================================
// 0x0040C9E0 -- 85 B: 2-D squared-distance gate (threshold 490000.0 = 700^2).
// ===========================================================================

pub const R615EV_40C9E0_THRESHOLD_BITS: u64 = 0x411D_E840_0000_0000;
pub const R615EV_40C9E0_THRESHOLD_F64: f64 = 490_000.0;

/// `sub_40C9E0` @ 0x0040C9E0 (eax=float*, edx=target record).
///
/// Returns false for a null target.  Otherwise computes
/// `dx = a1[0] - *(f32*)(a2+8)`, `dz = a1[2] - *(f32*)(a2+0x10)` in f32 and
/// tests `dz*dz + dx*dx <= f64[0x5914D8]` (490000.0 in 7/7 dumps).
/// The x87 intermediate is 80-bit; this model evaluates the two exact f32
/// products in f64 (worst-case rounding < 1e-9 near 490000; tests stay
/// >= 1e-3 away from the boundary except the exact 700.0 case).
pub fn r615ev_40c9e0(point_x: f32, point_z: f32, target: Option<(f32, f32)>) -> bool {
    let Some((tx, tz)) = target else {
        return false;
    };
    let dx = (point_x - tx) as f64;
    let dz = (point_z - tz) as f64;
    dz * dz + dx * dx <= R615EV_40C9E0_THRESHOLD_F64
}

// ===========================================================================
// 0x004C19F0 -- 85 B: four arithmetic-shift-by-16 table lookups.
// ===========================================================================

/// Raw dwords read at `0x5B457E + 2*index` for indices 0..=5 (7/7 dumps).
pub const R615EV_4C19F0_TABLE_DWORDS: [u32; 6] = [
    0x0000_0000,
    0x0002_0000,
    0x0001_0002,
    0x0006_0001,
    0x0004_0006,
    0x0003_0004,
];

/// `sub_4C19F0` @ 0x004C19F0.
///
/// Reads `dword_7C3C98/9C/A0/A4` indices, loads `dword[0x5B457E + 2*index]`,
/// arithmetic-shifts right 16, stores the results to
/// `dword_7C3CB0/B4/B8/BC`, and returns the last value.
pub fn r615ev_4c19f0(indices: [u32; 4], read_dword: impl Fn(u32) -> u32) -> [i32; 4] {
    let mut out = [0i32; 4];
    for (k, &idx) in indices.iter().enumerate() {
        out[k] = (read_dword(idx) as i32) >> 16;
    }
    out
}

// ===========================================================================
// 0x0052E380 -- 85 B: STREAM_isendofstream handle/flag check.
// ===========================================================================

pub const R615EV_52E380_STREAM_MAGIC: u32 = 0x4D52_5453; // "STRM"

/// The stream header pointed to by `*handle` (v2 in the decompiled code).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R615ev52e380Stream {
    pub magic: u32,
    pub field_28: u32,
}

/// The handle passed in eax: `stream` is `*handle`; `field_8` is `[handle+8]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R615ev52e380Handle {
    pub stream: Option<R615ev52e380Stream>,
    pub field_8: u32,
}

/// `sub_52E380` @ 0x0052E380 (eax = handle).
///
/// `sub_52C700(handle, &v2, &v3)` accepts only a non-null handle whose `*handle`
/// points at magic `0x4D525453` ("STRM"), otherwise `sub_4010E0` reports
/// "STREAM_isendofstream - invalid stream handle\n" and the result is false.
/// For a valid stream it returns `[v2+0x28] == 0 && [v3+8] == 0`.
pub fn r615ev_52e380(handle: Option<R615ev52e380Handle>) -> bool {
    let Some(h) = handle else {
        return false;
    };
    let Some(s) = h.stream else {
        return false;
    };
    if s.magic != R615EV_52E380_STREAM_MAGIC {
        return false;
    }
    if s.field_28 != 0 {
        return false;
    }
    h.field_8 == 0
}

// ===========================================================================
// 0x0056B760 -- 85 B: XRGB8888 -> ARGB1555 (opaque alpha bit 0x8000).
// ===========================================================================

pub const R615EV_56B760_MASK_RED: u32 = 0x00F8_0000;
pub const R615EV_56B760_MASK_GREEN: u32 = 0x0000_F800;
pub const R615EV_56B760_MASK_BLUE: u32 = 0x0000_001F;
pub const R615EV_56B760_ALPHA: u32 = 0x0000_8000;

/// `sub_56B760` @ 0x0056B760 (eax=src u32*, edx=dst u16*, ebx=count).
///
/// For each of `count` dwords: a zero source word stays 0; otherwise
/// `0x8000 + ((v & 0xF80000) >> 9) + ((v & 0xF800) >> 6) + ((v >> 3) & 0x1F)`
/// is stored as u16 (5-5-5 with the alpha bit set).
pub fn r615ev_56b760_one(v: u32) -> u16 {
    if v == 0 {
        0
    } else {
        ((((v & R615EV_56B760_MASK_RED) >> 9)
            + ((v >> 3) & R615EV_56B760_MASK_BLUE)
            + ((v & R615EV_56B760_MASK_GREEN) >> 6)
            + R615EV_56B760_ALPHA)
            & 0xFFFF) as u16
    }
}

pub fn r615ev_56b760(src: &[u32], dst: &mut [u16]) -> usize {
    let n = src.len().min(dst.len());
    for i in 0..n {
        dst[i] = r615ev_56b760_one(src[i]);
    }
    n
}

// ===========================================================================
// 0x0056B860 -- 85 B: XRGB8888 -> RGB565.
// ===========================================================================

pub const R615EV_56B860_MASK_RED: u32 = 0x00F8_0000;
pub const R615EV_56B860_MASK_GREEN: u32 = 0x0000_FC00;
pub const R615EV_56B860_MASK_BLUE: u32 = 0x0000_001F;

/// `sub_56B860` @ 0x0056B860 (eax=src u32*, edx=dst u16*, ebx=count).
///
/// For each of `count` dwords:
/// `((v & 0xF80000) >> 8) + ((v & 0xFC00) >> 5) + ((v >> 3) & 0x1F)`
/// stored as u16 (RGB565, no alpha bit, no zero special case).
pub fn r615ev_56b860_one(v: u32) -> u16 {
    ((((v & R615EV_56B860_MASK_RED) >> 8)
        + ((v & R615EV_56B860_MASK_GREEN) >> 5)
        + ((v >> 3) & R615EV_56B860_MASK_BLUE))
        & 0xFFFF) as u16
}

pub fn r615ev_56b860(src: &[u32], dst: &mut [u16]) -> usize {
    let n = src.len().min(dst.len());
    for i in 0..n {
        dst[i] = r615ev_56b860_one(src[i]);
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r615ev_fnv64(data: &[u8]) -> u64 {
        let mut h = 0xCBF2_9CE4_8422_2325u64;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    #[test]
    fn r615ev_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(R615EV_NAMES.len(), 14);
        assert_eq!(R615EV_EAS.len(), 14);
        assert_eq!(R615EV_SIZES.len(), 14);
        assert_eq!(R615EV_CODE_SHA256.len(), 14);
        assert_eq!(R615EV_CODE_FNV64.len(), 14);
        assert_eq!(R615EV_CODE.len(), 14);
        assert_eq!(R615EV_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R615EV_CODE[i].len(),
                R615EV_SIZES[i] as usize,
                "{}",
                R615EV_NAMES[i]
            );
            assert_eq!(
                r615ev_fnv64(R615EV_CODE[i]),
                R615EV_CODE_FNV64[i],
                "{}",
                R615EV_NAMES[i]
            );
            assert_eq!(R615EV_CODE_SHA256[i].len(), 64);
            for &(off, target) in R615EV_DIRECT_CALLS[i] {
                assert_eq!(
                    r615ev_call_target(R615EV_CODE[i], R615EV_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R615EV_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 15);
        assert_eq!(R615EV_EAS[0], 0x004B_CCF0);
        assert_eq!(R615EV_EAS[13], 0x0056_B860);
        assert_eq!(R615EV_SIZES[0], 81);
        assert_eq!(R615EV_SIZES[6], 84);
        assert_eq!(R615EV_SIZES[13], 85);
        // Immediates pinned in the dumped bodies.
        assert_eq!(&R615EV_CODE[0][23..28], &[0x68, 0xC5, 0x51, 0x08, 0x80]);
        assert_eq!(&R615EV_CODE[0][32..37], &[0x68, 0xC5, 0x51, 0x08, 0x80]);
        assert_eq!(&R615EV_CODE[0][40..45], &[0x68, 0xC5, 0x51, 0x08, 0x80]);
        assert_eq!(&R615EV_CODE[0][49..54], &[0x68, 0xC5, 0x51, 0x08, 0x80]);
        assert_eq!(R615EV_4BCCF0_COLOR, 0x8008_51C5);
        assert_eq!(&R615EV_CODE[4][15..18], &[0xFF, 0x51, 0x18]);
        assert_eq!(&R615EV_CODE[4][31..34], &[0xFF, 0x51, 0x14]);
        assert_eq!(&R615EV_CODE[5][5..7], &[0xFF, 0x15]);
        assert_eq!(&R615EV_CODE[5][44..46], &[0xE8, 0xBF]);
        assert_eq!(&R615EV_CODE[12][26..30], &[0x00, 0x00, 0xF8, 0x00]);
        assert_eq!(&R615EV_CODE[12][40..44], &[0x00, 0xF8, 0x00, 0x00]);
        assert_eq!(&R615EV_CODE[13][36..40], &[0x00, 0xFC, 0x00, 0x00]);
    }

    #[test]
    fn r615ev_4bccf0_draws_inset_rect_and_returns_a3() {
        let mut seen: Option<([i32; 4], [u32; 4])> = None;
        let ret = r615ev_4bccf0(0x0014_001E, 0x0032_0028, 42, |regs, colors| {
            seen = Some((regs, colors));
        });
        assert_eq!(ret, 42);
        assert_eq!(seen, Some(([21, 31, 49, 39], [0x8008_51C5; 4])));
        // Sign extension of the packed i16 words: x1=-32768, y1=-1, x2=0, y2=1.
        let mut regs = [0i32; 4];
        let ret = r615ev_4bccf0(0xFFFF_8000, 0x0001_0000, 0xDEAD_BEEF, |r, _| {
            regs = r;
        });
        assert_eq!(ret, 0xDEAD_BEEF);
        assert_eq!(regs, [0, -32767, 0, -1]);
        assert_eq!(
            r615ev_call_target(R615EV_CODE[0], 0x004B_CCF0, 55),
            Some(0x0053_7820)
        );
    }

    #[test]
    fn r615ev_5764b0_guard_false_on_dump_and_deadline_loop() {
        // Dump state: dword_A11EB0[0..16] are all 0 in 7/7 dumps, so
        // sub_5759B0(1) is false and the function returns 0 before any work.
        let base = Cell::new(4067i32);
        let mut forward_called = false;
        let ret = r615ev_5764b0(
            1,
            1,
            1,
            1,
            |_| false,
            &base,
            |_| 10,
            || panic!("must not sleep when the guard fails"),
            |_, _, _, _| {
                forward_called = true;
                99
            },
        );
        assert_eq!(ret, 0);
        assert!(!forward_called);

        // Deadline loop: ready_at=100 > row 10, deadline=4068 > base 4067 ->
        // sleep once; the sleep advances dword_9E6D50 to 4068 and the loop ends.
        let base = Cell::new(4067i32);
        let mut sleeps = 0u32;
        let mut fwd = None;
        let ret = r615ev_5764b0(
            1,
            1,
            100,
            1,
            |_| true,
            &base,
            |_| 10,
            || {
                sleeps += 1;
                base.set(base.get() + 1);
            },
            |a1, ready, ecx, ebx| {
                fwd = Some((a1, ready, ecx, ebx));
                0x55AA
            },
        );
        assert_eq!(ret, 0x55AA);
        assert_eq!(sleeps, 1);
        assert_eq!(fwd, Some((1, 100, 4, 1)));

        // ready_at <= row deadline: no sleep; delta negative also stops the loop.
        let base = Cell::new(4067i32);
        let mut sleeps = 0u32;
        let ret = r615ev_5764b0(
            2,
            3,
            5,
            1,
            |_| true,
            &base,
            |_| 10,
            || sleeps += 1,
            |_, _, _, _| 7,
        );
        assert_eq!(ret, 7);
        assert_eq!(sleeps, 0);
        let ret = r615ev_5764b0(
            2,
            3,
            5,
            -1,
            |_| true,
            &base,
            |_| 0,
            || sleeps += 1,
            |_, _, _, _| 8,
        );
        assert_eq!(ret, 8);
        assert_eq!(sleeps, 0);
        assert_eq!(
            r615ev_call_target(R615EV_CODE[1], 0x0057_64B0, 6),
            Some(0x0057_59B0)
        );
        assert_eq!(
            r615ev_call_target(R615EV_CODE[1], 0x0057_64B0, 53),
            Some(0x0054_6790)
        );
        assert_eq!(
            r615ev_call_target(R615EV_CODE[1], 0x0057_64B0, 64),
            Some(0x0057_6330)
        );
    }

    #[test]
    fn r615ev_505ff0_clears_globals_and_forwards_42e1f0_args() {
        let mut cleared = None;
        let mut freed = None;
        let mut args = None;
        let r = r615ev_505ff0(
            0x1111_2222,
            0,
            0,
            100,
            |t| cleared = Some(t),
            |p| freed = Some(p),
            |a, b, c, d| {
                args = Some((a, b, c, d));
                0x77
            },
        );
        assert_eq!(r.ret, 0x77);
        assert_eq!(cleared, Some(0x1111_2222));
        assert_eq!(freed, None);
        assert_eq!(args, Some((0, 0x11, 100, 0x40)));
        assert_eq!((r.g_8288b4, r.g_8288b8, r.g_828e50), (0, 0, 0));

        // Nonzero dword_828E50 is passed to sub_54B010 and then cleared.
        let mut freed = None;
        let r = r615ev_505ff0(
            1,
            0x828E50,
            0,
            97,
            |_| {},
            |p| freed = Some(p),
            |a, b, c, d| {
                assert_eq!((a, b, c, d), (0, 0x11, 97, 0x40));
                -3
            },
        );
        assert_eq!(freed, Some(0x828E50));
        assert_eq!(r.ret, -3);
        assert_eq!(r.g_828e50, 0);
        assert_eq!(
            r615ev_call_target(R615EV_CODE[2], 0x0050_5FF0, 15),
            Some(0x0050_5400)
        );
        assert_eq!(
            r615ev_call_target(R615EV_CODE[2], 0x0050_5FF0, 32),
            Some(0x0054_B010)
        );
        assert_eq!(
            r615ev_call_target(R615EV_CODE[2], 0x0050_5FF0, 65),
            Some(0x0042_E1F0)
        );
    }

    #[test]
    fn r615ev_58ba9e_lazy_resolve_state_machine() {
        let args = [1u32, 2, 3, 4, 5];
        // Dump state: dword_5CACD0 == 0 and dword_5CAB44 == 0 in 7/7 dumps.
        let mut cache = 0u32;
        let mut resolved_with = None;
        let mut invoked = None;
        let ret = r615ev_58ba9e(
            &mut cache,
            args,
            |c| {
                resolved_with = Some(c as *mut u32);
                *c = 0xDEAD_BEEF;
                0
            },
            |p, a| {
                invoked = Some((p, a));
                0x1234_5678
            },
        );
        assert!(resolved_with.is_some());
        assert_eq!(ret, 0x1234_5678);
        assert_eq!(cache, 0xDEAD_BEEF);
        assert_eq!(invoked, Some((0xDEAD_BEEF, args)));

        // Failure: cache becomes -1, the resolver error is returned; a second
        // call returns 0x80000049 without calling the resolver again.
        let mut cache = 0u32;
        let mut calls = 0u32;
        let ret = r615ev_58ba9e(
            &mut cache,
            args,
            |_| {
                calls += 1;
                0x8000_0049
            },
            |_, _| panic!("must not invoke"),
        );
        assert_eq!(ret, 0x8000_0049);
        assert_eq!(cache, 0xFFFF_FFFF);
        let ret = r615ev_58ba9e(
            &mut cache,
            args,
            |_| panic!("cached failure must not resolve"),
            |_, _| panic!("cached failure must not invoke"),
        );
        assert_eq!(ret, 0x8000_0049);
        assert_eq!(calls, 1);

        // Already resolved pointer: invoked directly.
        let mut cache = 0xCAFE_BABE;
        let ret = r615ev_58ba9e(
            &mut cache,
            args,
            |_| panic!("must not resolve"),
            |p, a| {
                assert_eq!(p, 0xCAFE_BABE);
                assert_eq!(a, args);
                9
            },
        );
        assert_eq!(ret, 9);
        assert_eq!(
            r615ev_call_target(R615EV_CODE[3], 0x0058_BA9E, 22),
            Some(0x0058_9CF8)
        );
        assert_eq!(
            &R615EV_CODE[3][50..57],
            &[0xb8, 0x49, 0x00, 0x00, 0x80, 0x74, 0x15]
        );
    }

    #[test]
    fn r615ev_552c30_vtable_calls_and_index_fill_400() {
        let mut slot6_arg = None;
        let mut slot5_calls = 0u32;
        let r = r615ev_552c30(
            0x640,
            |a| slot6_arg = Some(a),
            || {
                slot5_calls += 1;
                (400u64 << 32) | 0x1234_5678
            },
        );
        assert_eq!(slot6_arg, Some(0x640));
        assert_eq!(slot5_calls, 1);
        assert_eq!(r.ret, 400);
        assert_eq!(r.indices.len(), 400);
        assert_eq!(r.indices[0], 0);
        assert_eq!(r.indices[399], 399);
        assert_eq!(
            r.indices.iter().enumerate().all(|(i, &v)| i as u32 == v),
            true
        );

        let r = r615ev_552c30(1, |_| {}, || 0);
        assert_eq!(r.ret, 0);
        assert!(r.indices.is_empty());
        let r = r615ev_552c30(1, |_| {}, || 0x8000_0000u64 << 32);
        assert_eq!(r.ret, 0);
        assert!(r.indices.is_empty());
        assert_eq!(
            r615ev_call_target(R615EV_CODE[4], 0x0055_2C30, 15),
            None // indirect call [ecx+0x18]
        );
    }

    #[test]
    fn r615ev_55b180_checks_id4_flag() {
        let mut seen = None;
        let ret = r615ev_55b180(7, |a| {
            seen = Some(a);
            R615ev55b180Context {
                field_34: 10,
                field_38: vec![0, 0, 0, 0, 0x100, 0],
            }
        });
        assert_eq!(seen, Some(7));
        assert_eq!(ret, 4);

        let ret = r615ev_55b180(0, |_| R615ev55b180Context {
            field_34: 10,
            field_38: vec![0, 0, 0, 0, 0x104, 0],
        });
        assert_eq!(ret, 0);
        let ret = r615ev_55b180(0, |_| R615ev55b180Context {
            field_34: 10,
            field_38: vec![0, 0, 0, 0, 0, 0],
        });
        assert_eq!(ret, 0);
        let ret = r615ev_55b180(0, |_| R615ev55b180Context {
            field_34: 3,
            field_38: vec![0, 0, 0, 0, 0x100, 0],
        });
        assert_eq!(ret, 0);
        assert_eq!(
            r615ev_call_target(R615EV_CODE[5], 0x0055_B180, 44),
            Some(0x0055_B170)
        );
        assert_eq!(&R615EV_CODE[5][44..46], &[0xE8, 0xBF]);
    }

    #[test]
    fn r615ev_49e800_disk_space_threshold_and_overflow() {
        let mut seen_size = None;
        let mut seen_drive = None;
        let mut seen_out = None;
        let ok = r615ev_49e800(
            0x10_0000,
            |buf, size| {
                seen_size = Some(size);
                buf[0] = b'C';
            },
            |drive, out| {
                seen_drive = Some(drive);
                out.copy_from_slice(&[1000, 300, 8, 512]);
                seen_out = Some(*out);
                true
            },
        );
        assert_eq!(seen_size, Some(0x103));
        assert_eq!(seen_drive, Some(3)); // 'C' - 0x40
        assert_eq!(seen_out, Some([1000, 300, 8, 512]));
        assert!(ok);
        assert_eq!(300u32 * 512 * 8, 1_228_800);

        let ok = r615ev_49e800(
            0x18A4,
            |buf, _| buf[0] = b'C',
            |_, out| {
                out.copy_from_slice(&[10, 1, 8, 512]);
                true
            },
        );
        assert!(!ok); // 4096 < 6308
        let ok = r615ev_49e800(
            0x18A4,
            |buf, _| buf[0] = b'C',
            |_, out| {
                out.copy_from_slice(&[10, 2, 8, 512]);
                true
            },
        );
        assert!(ok); // 8192 >= 6308

        // 32-bit multiplication overflow returns true (enough space).
        let ok = r615ev_49e800(
            u32::MAX,
            |buf, _| buf[0] = b'D',
            |_, out| {
                out.copy_from_slice(&[0, 0x8000_0000, 2, 2]);
                true
            },
        );
        assert!(ok);
        let ok = r615ev_49e800(
            u32::MAX,
            |buf, _| buf[0] = b'D',
            |_, out| {
                out.copy_from_slice(&[0, 1, 1, 1]);
                true
            },
        );
        assert!(!ok);
        // diskfree failure -> false
        let ok = r615ev_49e800(0, |buf, _| buf[0] = b'C', |_, _| false);
        assert!(!ok);
        assert_eq!(
            r615ev_call_target(R615EV_CODE[6], 0x0049_E800, 24),
            Some(0x0055_3960)
        );
        assert_eq!(
            r615ev_call_target(R615EV_CODE[6], 0x0049_E800, 43),
            Some(0x0055_3A00)
        );
    }

    #[test]
    fn r615ev_4e6bd0_scans_240_records_returns_81dcdc() {
        assert_eq!(R615EV_4E6BD0_COUNT, 240);
        assert_eq!(
            R615EV_4E6BD0_BASE + R615EV_4E6BD0_STRIDE * 239,
            R615EV_4E6BD0_DUMP_RET
        );
        let mut first = [0u32; 240];
        assert_eq!(r615ev_4e6bd0(&first), 0x0081_DCDC);
        first[239] = 1;
        assert_eq!(r615ev_4e6bd0(&first), 0x0081_DCAC); // index 238
        first = [1u32; 240];
        assert_eq!(r615ev_4e6bd0(&first), 0);
        first[7] = 0;
        first[100] = 0;
        assert_eq!(r615ev_4e6bd0(&first), 0x0081_B00C + 0x30 * 100);
    }

    #[test]
    fn r615ev_5687e0_signed_64_div_32() {
        // Dump values: dword_9E6D50=4067, dword_5C397C=128.
        assert_eq!(r615ev_5687e0(4067, 0, 128), 31);
        // Dump qword at 0x9E6D50 = 0x0000_0FE2_0000_0FE3 with high > divisor:
        // the 32-iteration shift/subtract algorithm yields 0xFFFFFFFF.
        assert_eq!(r615ev_5687e0(4067, 4066, 128), -1);
        assert_eq!(r615ev_5687e0(100, 0, 7), 14);
        assert_eq!(r615ev_5687e0(0xFFFF_FF9C, -1, 7), -14); // -100 / 7
        assert_eq!(r615ev_5687e0(100, 0, -7), -14); // 100 / -7
        assert_eq!(r615ev_5687e0(0, 0, 5), 0);
        assert_eq!(r615ev_5687e0(0, 1, 2), i32::MIN); // 2^32 / 2 = 2^31
        assert_eq!(r615ev_5687e0(0xFFFF_FFFF, -1, 2), 0); // -1 / 2 trunc -> 0
        assert_eq!(r615ev_5687e0(0x1234_5678, 0, 0x09AB_CDEF), 1);
        assert_eq!(
            r615ev_call_target(R615EV_CODE[8], 0x0056_87E0, 38),
            Some(0x0056_87A0)
        );
        assert_eq!(
            r615ev_call_target(R615EV_CODE[8], 0x0056_87E0, 75),
            Some(0x0056_8AE0)
        );
    }

    #[test]
    fn r615ev_40c9e0_distance_gate_490000() {
        assert_eq!(
            R615EV_40C9E0_THRESHOLD_F64.to_bits(),
            R615EV_40C9E0_THRESHOLD_BITS
        );
        assert_eq!(R615EV_40C9E0_THRESHOLD_BITS, 0x411D_E840_0000_0000);
        // pairfinal entity 0 / 1 positions (f32 bits read from the dump).
        let e0x = f32::from_bits(0xC2A1_9404);
        let e0z = f32::from_bits(0x4281_E6C1);
        let e1x = f32::from_bits(0xC28E_250D);
        let e1z = f32::from_bits(0x424F_348E);
        assert!(r615ev_40c9e0(e0x, e0z, Some((e1x, e1z))));
        assert!(r615ev_40c9e0(e0x, e0z, Some((e0x, e0z))));
        assert!(!r615ev_40c9e0(e0x, e0z, None));
        assert!(r615ev_40c9e0(700.0, 0.0, Some((0.0, 0.0))));
        assert!(!r615ev_40c9e0(700.0001, 0.0, Some((0.0, 0.0))));
        assert!(r615ev_40c9e0(0.0, -700.0, Some((0.0, 0.0))));
        assert!(!r615ev_40c9e0(500.0, 500.0, Some((0.0, 0.0))));
    }

    #[test]
    fn r615ev_4c19f0_reads_sar16_table() {
        let rd = |i: u32| R615EV_4C19F0_TABLE_DWORDS[i as usize];
        assert_eq!(r615ev_4c19f0([2, 3, 5, 1], rd), [1, 6, 3, 2]);
        assert_eq!(r615ev_4c19f0([1, 3, 5, 2], rd), [2, 6, 3, 1]);
        // High words observed at 0x5B457E+2*i+2 for i=1,2,3,5.
        assert_eq!((0x0002_0000u32 as i32) >> 16, 2);
        assert_eq!((0x0001_0002u32 as i32) >> 16, 1);
        assert_eq!((0x0006_0001u32 as i32) >> 16, 6);
        assert_eq!((0x0003_0004u32 as i32) >> 16, 3);
    }

    #[test]
    fn r615ev_52e380_stream_endofstream_checks() {
        let good_stream = R615ev52e380Stream {
            magic: 0x4D52_5453,
            field_28: 0,
        };
        let good = R615ev52e380Handle {
            stream: Some(good_stream),
            field_8: 0,
        };
        assert!(r615ev_52e380(Some(good)));
        assert!(!r615ev_52e380(None));
        assert!(!r615ev_52e380(Some(R615ev52e380Handle {
            field_8: 1,
            ..good
        })));
        assert!(!r615ev_52e380(Some(R615ev52e380Handle {
            stream: Some(R615ev52e380Stream {
                field_28: 1,
                ..good_stream
            }),
            ..good
        })));
        assert!(!r615ev_52e380(Some(R615ev52e380Handle {
            stream: Some(R615ev52e380Stream {
                magic: 0,
                ..good_stream
            }),
            ..good
        })));
        assert!(!r615ev_52e380(Some(R615ev52e380Handle {
            stream: None,
            ..good
        })));
        assert_eq!(
            r615ev_call_target(R615EV_CODE[11], 0x0052_E380, 20),
            Some(0x0052_C700)
        );
        assert_eq!(
            r615ev_call_target(R615EV_CODE[11], 0x0052_E380, 34),
            Some(0x0040_10E0)
        );
    }

    #[test]
    fn r615ev_56b760_argb1555_conversion() {
        // 0x005C59F4, 4, 0xFE3 are dump values at 0x5B9A48, 0x5C59F0, 0x9E6D50.
        let src = [0x005C_59F4u32, 0, 0x0000_0FE3, 0x00FF_FFFF, 0xFF00_0000];
        let mut dst = [0xFFFFu16; 5];
        assert_eq!(r615ev_56b760(&src, &mut dst), 5);
        assert_eq!(dst, [0xAD7E, 0, 0x803C, 0xFFFF, 0x8000]);
        assert_eq!(r615ev_56b760_one(0x00FF_0000), 0xFC00);
        assert_eq!(r615ev_56b760_one(0x0000_FF00), 0x83E0);
        assert_eq!(r615ev_56b760_one(0x0000_00FF), 0x801F);
        assert_eq!(r615ev_56b760(&src, &mut dst[..2]), 2);
    }

    #[test]
    fn r615ev_56b860_rgb565_conversion() {
        let src = [0x005C_59F4u32, 0, 0x0000_0FE3, 0x00FF_FFFF, 0xFF00_0000];
        let mut dst = [0xFFFFu16; 5];
        assert_eq!(r615ev_56b860(&src, &mut dst), 5);
        assert_eq!(dst, [0x5ADE, 0, 0x007C, 0xFFFF, 0]);
        assert_eq!(r615ev_56b860_one(0x00FF_0000), 0xF800);
        assert_eq!(r615ev_56b860_one(0x0000_FF00), 0x07E0);
        assert_eq!(r615ev_56b860_one(0x0000_00FF), 0x001F);
        assert_eq!(r615ev_56b860(&src, &mut dst[..2]), 2);
    }
}
