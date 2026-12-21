//! Round 616 Batch EZ -- dump-numeric alignment of 14 functions (105-109 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! The dump globals/tables quoted in the tests were read through the same kit.
//! No image or perceptual metric is used.

#![allow(dead_code)]

/// Dump order used by every `R616EZ_*` per-dump array.
pub const R616EZ_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R616EZ_NAMES: [&str; 14] = [
    "sub_4887E0",
    "sub_5237A0",
    "sub_4925B0",
    "sub_5765F0",
    "sub_483130",
    "sub_4950D0",
    "sub_4EC8E0",
    "sub_53DC60",
    "sub_552F90",
    "sub_452D30",
    "sub_471DA0",
    "sub_48A8A0",
    "sub_52C980",
    "sub_550790",
];

pub const R616EZ_EAS: [u32; 14] = [
    0x004887E0, 0x005237A0, 0x004925B0, 0x005765F0, 0x00483130, 0x004950D0, 0x004EC8E0, 0x0053DC60,
    0x00552F90, 0x00452D30, 0x00471DA0, 0x0048A8A0, 0x0052C980, 0x00550790,
];

pub const R616EZ_SIZES: [u16; 14] = [
    105, 105, 106, 106, 107, 107, 107, 107, 107, 108, 108, 109, 109, 109,
];

pub const R616EZ_CODE_SHA256: [&str; 14] = [
    "f3b4b561e2db09b5472fbf42a3ba71a691c15030a6860cde7fc8a188789f5b33",
    "2b1c9515988c276b299eb9a12377f3a1c8880ac500d73c13a58a03e738dde23e",
    "f1f961d18fc4ede6c93288ff506f05cb266a77ee472669ccfac7b0d27e2e68b5",
    "ed1d2cb96c52ec88c54decb983071401d42b675c6695c1d607a28510901de214",
    "926efe778358cc8e45a4008fed6fad0bad33b8baa0e08f261717426fae6a6329",
    "7c1945e0d242bce174d16df196824339f5bd6e999bb03e8be1830dda38b26322",
    "918ff1f02f68ba0286f9f5917a4c7a566852e869f2b30b7d1a3cdbdc2150f66d",
    "9a27f548d8a5bc6c3d82deacbac732196483f7e6e06c7ba949ed98f8ff5ea715",
    "e0511a305ad53f9efb27ae65d4cc95aecf26fe6aa29fefa2a341a59db9ada18c",
    "7811399c4cbeea9c120ddcd6e1c7813c7417354d4593fffd3cde9b52db6432ec",
    "b9129d82bdcf00750984c910ebb7a70df8a9a75e2bf1cf4439ab68b7921fe0a4",
    "f3d6f8fbe41aef00ab7dc31f47a66eb971f81e44457b83b8307062029fda7169",
    "694d7c72045b719ff2d6928367a07bc1e06c246970530d24292c1f3b6cd51728",
    "7c04bf4bf9cdaf6e3d08521278e62a982e44bbb959139e0bd3d5e753a84b12ce",
];

pub const R616EZ_CODE_FNV64: [u64; 14] = [
    0x1ACB0A5635E2439D,
    0x1165FB5A4AED300B,
    0x27E7AC5DC668568A,
    0xB75261A28158AB75,
    0xF59523B07CEF957D,
    0x6355CD196C78B493,
    0x4B69B6616194EA05,
    0xEE05C07829C4572C,
    0x154B5FE434A4C0E5,
    0x9B02A22B6F7B556B,
    0xFF39C6E417E12FF2,
    0xE007B6664D4EE2F4,
    0x5ABD40774F55FBA1,
    0x5FB49B61F2EE6AFA,
];

pub const R616EZ_CODE: [&[u8]; 14] = [
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x8B, 0x80, 0xDC,
        0x00, 0x00, 0x00, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x75, 0x22, 0x8B, 0x45, 0xF8,
        0xE8, 0x5D, 0xFF, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x3E, 0x8B, 0x45, 0xF8, 0x8B, 0x80, 0xDC,
        0x00, 0x00, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xC7, 0x40, 0x10, 0x0F, 0x00, 0x00,
        0x00, 0x8B, 0x45, 0xFC, 0x83, 0x38, 0x00, 0x75, 0x1E, 0x8B, 0x45, 0xF8, 0xE8, 0x33, 0xFF,
        0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x14, 0x8B, 0x45, 0xFC, 0x8B, 0x00, 0x89, 0x45, 0xFC, 0x8B,
        0x45, 0xFC, 0xC7, 0x40, 0x10, 0x0F, 0x00, 0x00, 0x00, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x8B, 0x45, 0x14, 0x89, 0x45, 0xFC,
        0x83, 0x7D, 0xFC, 0x00, 0x74, 0x4B, 0x83, 0x3D, 0xC8, 0x87, 0x82, 0x00, 0x00, 0x75, 0x13,
        0xD9, 0x45, 0x1C, 0x83, 0xEC, 0x04, 0xD9, 0x1C, 0x24, 0x8B, 0x45, 0xFC, 0xE8, 0xC1, 0xF8,
        0xFF, 0xFF, 0xEB, 0x2F, 0x8D, 0x7D, 0xF4, 0x8D, 0x75, 0x14, 0xA5, 0xA5, 0x8B, 0x5D, 0xF8,
        0x53, 0x8B, 0x75, 0xF4, 0x56, 0x8B, 0x3D, 0xB0, 0x02, 0x87, 0x00, 0x57, 0xA1, 0xAC, 0x02,
        0x87, 0x00, 0x50, 0x8D, 0x75, 0xEC, 0xBF, 0xAC, 0x02, 0x87, 0x00, 0xE8, 0xB5, 0xD2, 0xFE,
        0xFF, 0x8D, 0x75, 0xEC, 0xA5, 0xA5, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5B, 0xC2, 0x0C, 0x00,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xBA, 0x9D,
        0x73, 0x59, 0x00, 0x8B, 0x40, 0x14, 0xE8, 0xA6, 0x83, 0x0B, 0x00, 0x85, 0xC0, 0x74, 0x47,
        0x8B, 0x45, 0xF8, 0xBA, 0xA1, 0x73, 0x59, 0x00, 0x8B, 0x40, 0x14, 0xE8, 0x92, 0x83, 0x0B,
        0x00, 0x85, 0xC0, 0x74, 0x33, 0xC7, 0x45, 0xFC, 0x12, 0x00, 0x00, 0x00, 0xEB, 0x06, 0x8B,
        0x45, 0xFC, 0xFF, 0x4D, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x7C, 0x16, 0x8B, 0x45, 0xFC, 0x8B,
        0x55, 0xFC, 0x8B, 0x04, 0x85, 0xA0, 0x93, 0x72, 0x00, 0x89, 0x04, 0x95, 0xA4, 0x93, 0x72,
        0x00, 0xEB, 0xDE, 0x8B, 0x45, 0xF8, 0xA3, 0xA0, 0x93, 0x72, 0x00, 0x89, 0xEC, 0x5D, 0x5A,
        0xC3,
    ],
    &[
        0x53, 0x51, 0x56, 0x57, 0x83, 0xEC, 0x04, 0x89, 0xC1, 0x89, 0xD3, 0x8B, 0x30, 0x8B, 0x78,
        0x04, 0x89, 0xF0, 0x31, 0xD2, 0xFF, 0x57, 0x0C, 0x83, 0xF8, 0x04, 0x73, 0x0A, 0x89, 0xD0,
        0x83, 0xC4, 0x04, 0x5F, 0x5E, 0x59, 0x5B, 0xC3, 0xB4, 0xFE, 0xBA, 0x04, 0x00, 0x00, 0x00,
        0x88, 0x5C, 0x24, 0x01, 0x88, 0x24, 0x24, 0x89, 0xE0, 0xBB, 0x04, 0x00, 0x00, 0x00, 0xE8,
        0xE0, 0xFE, 0xFF, 0xFF, 0x8B, 0x49, 0x04, 0x89, 0xE2, 0x89, 0xF0, 0xFF, 0x51, 0x18, 0x83,
        0xF8, 0x04, 0x75, 0x0F, 0xBA, 0x01, 0x00, 0x00, 0x00, 0x89, 0xD0, 0x83, 0xC4, 0x04, 0x5F,
        0x5E, 0x59, 0x5B, 0xC3, 0x31, 0xD2, 0x89, 0xD0, 0x83, 0xC4, 0x04, 0x5F, 0x5E, 0x59, 0x5B,
        0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x55, 0x89, 0xE5, 0x8B, 0x0D, 0x60, 0x6E, 0x72, 0x00, 0x8B, 0x1D,
        0x74, 0x6E, 0x72, 0x00, 0x8B, 0x35, 0x70, 0x6E, 0x72, 0x00, 0x85, 0xC9, 0x7D, 0x04, 0x31,
        0xC0, 0xEB, 0x0C, 0xA1, 0x64, 0x6E, 0x72, 0x00, 0x48, 0x39, 0xC1, 0x7F, 0x02, 0x89, 0xC8,
        0x89, 0xC1, 0x39, 0xF0, 0x7D, 0x0F, 0x8B, 0x15, 0x6C, 0x6E, 0x72, 0x00, 0x89, 0xC6, 0x01,
        0xD0, 0x8D, 0x58, 0xFF, 0xEB, 0x11, 0x39, 0xD8, 0x7E, 0x0D, 0x8B, 0x15, 0x6C, 0x6E, 0x72,
        0x00, 0x89, 0xC6, 0x4A, 0x89, 0xC3, 0x29, 0xD6, 0x89, 0x35, 0x70, 0x6E, 0x72, 0x00, 0x89,
        0x1D, 0x74, 0x6E, 0x72, 0x00, 0x89, 0x0D, 0x60, 0x6E, 0x72, 0x00, 0x5D, 0x5E, 0x5A, 0x59,
        0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B,
        0x45, 0xFC, 0xA3, 0xB4, 0x81, 0x5B, 0x00, 0x8B, 0x45, 0xF8, 0xE8, 0x92, 0xAF, 0x09, 0x00,
        0xA3, 0xE0, 0x9C, 0x72, 0x00, 0xB8, 0xFB, 0x02, 0x00, 0x00, 0xE8, 0x83, 0xAF, 0x09, 0x00,
        0xA3, 0xE4, 0x9C, 0x72, 0x00, 0xB8, 0xFC, 0x02, 0x00, 0x00, 0xE8, 0x74, 0xAF, 0x09, 0x00,
        0x68, 0x40, 0x50, 0x49, 0x00, 0x6A, 0x00, 0xB9, 0xE4, 0x9C, 0x72, 0x00, 0x6A, 0x01, 0xBB,
        0x02, 0x00, 0x00, 0x00, 0xBA, 0xE0, 0x9C, 0x72, 0x00, 0x6A, 0x00, 0xA3, 0xE8, 0x9C, 0x72,
        0x00, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xE8, 0xCB, 0xC8, 0xFE, 0xFF, 0x89, 0xEC, 0x5D, 0x59,
        0x5B, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0x3D, 0x4C, 0x1C, 0x82, 0x00, 0x00, 0x75, 0x31, 0xB8,
        0x0B, 0x00, 0x00, 0x00, 0xE8, 0xD8, 0x00, 0x01, 0x00, 0x50, 0x68, 0x48, 0xA2, 0x59, 0x00,
        0x68, 0x40, 0x1B, 0x82, 0x00, 0xE8, 0x78, 0x95, 0x05, 0x00, 0x83, 0xC4, 0x0C, 0xBA, 0x10,
        0x00, 0x00, 0x00, 0xB8, 0x40, 0x1B, 0x82, 0x00, 0xE8, 0x26, 0xBC, 0x05, 0x00, 0xA3, 0x4C,
        0x1C, 0x82, 0x00, 0xA1, 0x4C, 0x1C, 0x82, 0x00, 0xE8, 0xB7, 0xB9, 0x04, 0x00, 0xA1, 0x4C,
        0x1C, 0x82, 0x00, 0x31, 0xC9, 0xE8, 0xFB, 0x91, 0x05, 0x00, 0x89, 0x0D, 0x4C, 0x1C, 0x82,
        0x00, 0x89, 0x0D, 0xF4, 0xDB, 0x8A, 0x00, 0x89, 0x0D, 0xF8, 0xDB, 0x8A, 0x00, 0x5D, 0x5A,
        0x59, 0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8,
        0x31, 0xD2, 0x89, 0x55, 0xFC, 0xEB, 0x06, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x83, 0x7D,
        0xFC, 0x32, 0x7D, 0x40, 0x8B, 0x55, 0xFC, 0x8D, 0x04, 0xD5, 0x00, 0x00, 0x00, 0x00, 0x01,
        0xD0, 0xC1, 0xE0, 0x02, 0x8B, 0x7D, 0xF8, 0x01, 0xC7, 0x8B, 0x55, 0xFC, 0x8D, 0x04, 0xD5,
        0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1, 0xE0, 0x02, 0x8B, 0x75, 0xF4, 0xB9, 0x24, 0x00,
        0x00, 0x00, 0x01, 0xC6, 0x31, 0xC0, 0xF3, 0xA6, 0x74, 0x05, 0x19, 0xC0, 0x83, 0xD8, 0xFF,
        0x85, 0xC0, 0x74, 0xB8, 0xB0, 0x01, 0xEB, 0x02, 0x30, 0xC0, 0x89, 0xEC, 0x5D, 0x5F, 0x5E,
        0x59, 0xC3,
    ],
    &[
        0x56, 0x57, 0x89, 0xC6, 0x89, 0xD7, 0x89, 0xDA, 0x80, 0xB8, 0xBC, 0x00, 0x00, 0x00, 0x00,
        0x75, 0x06, 0x83, 0x7E, 0x54, 0x00, 0x75, 0x07, 0x89, 0xF0, 0xE8, 0x72, 0xFB, 0xFF, 0xFF,
        0x83, 0x3D, 0x68, 0x44, 0x5C, 0x00, 0x00, 0x74, 0x1D, 0xA1, 0x6C, 0x44, 0x5C, 0x00, 0x3B,
        0x46, 0x54, 0x75, 0x13, 0x8B, 0x35, 0x48, 0x9A, 0x5B, 0x00, 0x89, 0xF8, 0x89, 0xCB, 0xC1,
        0xF8, 0x02, 0xFF, 0x56, 0x10, 0x5F, 0x5E, 0xC3, 0x8B, 0x1D, 0x48, 0x9A, 0x5B, 0x00, 0x8B,
        0x46, 0x54, 0xFF, 0x53, 0x0C, 0x8B, 0x46, 0x54, 0xA3, 0x6C, 0x44, 0x5C, 0x00, 0x8B, 0x35,
        0x48, 0x9A, 0x5B, 0x00, 0x89, 0xF8, 0x89, 0xCB, 0xC1, 0xF8, 0x02, 0xFF, 0x56, 0x10, 0x5F,
        0x5E, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x81, 0xEC, 0xC4, 0x22, 0x00, 0x00, 0x89, 0x45, 0xFC, 0x89, 0x55, 0xEC,
        0x89, 0x5D, 0xF0, 0x89, 0x4D, 0xF4, 0x83, 0x7D, 0xFC, 0x00, 0x7D, 0x09, 0xB8, 0xFF, 0xFF,
        0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0xC3, 0x8D, 0x8D, 0x3C, 0xDD, 0xFF, 0xFF, 0x8D, 0x55, 0xFC,
        0xB8, 0x80, 0x4B, 0x7C, 0x00, 0x31, 0xDB, 0xE8, 0xF7, 0xE2, 0xFF, 0xFF, 0x89, 0x45, 0xF8,
        0x83, 0x7D, 0xF8, 0x00, 0x75, 0x09, 0xB8, 0xFF, 0xFF, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0xC3,
        0x8B, 0x55, 0xEC, 0xC1, 0xE2, 0x09, 0x8B, 0x45, 0xF0, 0xC1, 0xE0, 0x06, 0x01, 0xC2, 0x8B,
        0x45, 0xF4, 0xC1, 0xE0, 0x02, 0x01, 0xD0, 0x8B, 0x84, 0x28, 0x48, 0xDD, 0xFF, 0xFF, 0x89,
        0xEC, 0x5D, 0xC3,
    ],
    &[
        0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x83, 0x3D, 0xB0, 0xA4, 0x68,
        0x00, 0x00, 0x74, 0x4F, 0x68, 0x70, 0xA3, 0x68, 0x00, 0x8B, 0x0D, 0xB0, 0xA4, 0x68, 0x00,
        0x51, 0x2E, 0xFF, 0x15, 0x08, 0xF5, 0x58, 0x00, 0x85, 0xC0, 0x75, 0x07, 0xB8, 0x01, 0x00,
        0x00, 0x00, 0xEB, 0x02, 0x31, 0xC0, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x75, 0x10,
        0xF6, 0x05, 0x70, 0xA3, 0x68, 0x00, 0x10, 0x75, 0xCE, 0xB8, 0x9C, 0xA3, 0x68, 0x00, 0xEB,
        0x18, 0x8B, 0x35, 0xB0, 0xA4, 0x68, 0x00, 0x56, 0x31, 0xFF, 0x2E, 0xFF, 0x15, 0x00, 0xF5,
        0x58, 0x00, 0x89, 0x3D, 0xB0, 0xA4, 0x68, 0x00, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5F, 0x5E,
        0x5A, 0x59, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x66,
        0x8B, 0x50, 0x64, 0x8B, 0x45, 0xFC, 0x66, 0x3B, 0x50, 0x62, 0x7D, 0x0E, 0x8B, 0x45, 0xFC,
        0x66, 0x8B, 0x50, 0x62, 0x8B, 0x45, 0xFC, 0x66, 0x89, 0x50, 0x64, 0x8B, 0x45, 0xFC, 0x8B,
        0x50, 0x60, 0xC1, 0xFA, 0x10, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x5E, 0xC1, 0xF8, 0x10, 0x01,
        0xC2, 0x8B, 0x45, 0xFC, 0x8B, 0x48, 0x62, 0xC1, 0xF9, 0x10, 0x8D, 0x42, 0xFF, 0x39, 0xC1,
        0x7E, 0x1A, 0x8B, 0x45, 0xFC, 0x66, 0x8B, 0x40, 0x62, 0x8B, 0x55, 0xFC, 0x66, 0x8B, 0x4A,
        0x60, 0x89, 0xC2, 0x01, 0xCA, 0x8B, 0x45, 0xFC, 0x4A, 0x66, 0x89, 0x50, 0x64, 0x89, 0xEC,
        0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x8B, 0x45, 0xF4,
        0x25, 0xFF, 0x00, 0x00, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x55, 0xF0, 0x3B,
        0x42, 0x0C, 0x7C, 0x06, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3, 0x8B, 0x55, 0xFC, 0x8D, 0x04,
        0xD5, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1, 0xE0, 0x02, 0x01, 0xC2, 0xC1, 0xE2, 0x03,
        0x8B, 0x45, 0xF0, 0x8B, 0x40, 0x08, 0x01, 0xD0, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF4, 0x8B,
        0x55, 0xF8, 0x3B, 0x02, 0x74, 0x06, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3, 0x8B, 0x45, 0xF8,
        0x83, 0x78, 0x04, 0x00, 0x75, 0x06, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3, 0x8B, 0x45, 0xF8,
        0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x89, 0xC3, 0x85, 0xC0, 0x75, 0x05, 0xBB, 0x50, 0xD6, 0x9E, 0x00, 0x83, 0x3B, 0x00,
        0x74, 0x5A, 0x57, 0x56, 0x52, 0x51, 0x8B, 0x0D, 0x24, 0x3A, 0x5C, 0x00, 0x51, 0xFF, 0x15,
        0xF0, 0xF4, 0x58, 0x00, 0x89, 0xD8, 0xE8, 0x77, 0xF6, 0xFF, 0xFF, 0x8B, 0x03, 0x50, 0x8B,
        0x10, 0xFF, 0x52, 0x08, 0x8B, 0x73, 0x10, 0x85, 0xF6, 0x74, 0x07, 0x89, 0xF0, 0xE8, 0x61,
        0x53, 0xFF, 0xFF, 0xC7, 0x43, 0x10, 0x00, 0x00, 0x00, 0x00, 0xC7, 0x43, 0x04, 0x00, 0x00,
        0x00, 0x00, 0x8B, 0x3D, 0x24, 0x3A, 0x5C, 0x00, 0xC7, 0x43, 0x24, 0x00, 0x00, 0x00, 0x00,
        0x57, 0xC7, 0x03, 0x00, 0x00, 0x00, 0x00, 0xFF, 0x15, 0xD0, 0xF5, 0x58, 0x00, 0x59, 0x5A,
        0x5E, 0x5F, 0x5B, 0xC3,
    ],
];

pub const R616EZ_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[(30, 0x00488760), (72, 0x00488760)],
    &[(42, 0x00523090), (86, 0x00510AB0)],
    &[(21, 0x0054A970), (41, 0x0054A970)],
    &[(59, 0x00576510)],
    &[],
    &[
        (25, 0x00530080),
        (40, 0x00530080),
        (55, 0x00530080),
        (96, 0x00481A00),
    ],
    &[
        (19, 0x004FC9D0),
        (35, 0x00545E80),
        (53, 0x00548540),
        (68, 0x005382E0),
        (80, 0x00545B30),
    ],
    &[],
    &[(25, 0x00552B20)],
    &[(52, 0x00451060)],
    &[],
    &[],
    &[],
    &[(36, 0x0054FE30), (58, 0x00545B30)],
];

// ===========================================================================
// 0x004887E0 -- 105 B: make sure a two-level list has a head and a child.
// ===========================================================================

pub const R616EZ_4887E0_LIST_OFF: u32 = 0xDC;
pub const R616EZ_4887E0_NODE_VALUE: u32 = 0x0F;
pub const R616EZ_4887E0_NODE_VALUE_OFF: u32 = 0x10;
pub const R616EZ_4887E0_NODE_SIZE: u32 = 0x1C;

/// One 28-byte node allocated by `sub_488760` (`+0x10` holds the 0x0F value,
/// `+0` is the next pointer).
#[derive(Default, Debug)]
pub struct R616ez4887e0Node {
    pub next: Option<Box<R616ez4887e0Node>>,
    pub value: u32,
}

/// `sub_4887E0` @ 0x004887E0 (eax=a1, ecx=a2).
///
/// `v4 = *(a1 + 0xDC)`.  If it is null, `sub_488760(a1, a2)` allocates and links
/// a node; on failure return 0, on success reload `v4` and write `v4[4] = 15`.
/// Then if `*v4 == 0` (no child), call `sub_488760` again, reload `v4 = *v4`
/// and write `v4[4] = 15`.  Returns 0 in all modelled paths.
pub fn r616ez_4887e0(
    root: &mut Option<Box<R616ez4887e0Node>>,
    mut alloc: impl FnMut() -> Option<Box<R616ez4887e0Node>>,
) -> i32 {
    if root.is_none() {
        match alloc() {
            Some(node) => *root = Some(node),
            None => return 0,
        }
        root.as_mut().unwrap().value = R616EZ_4887E0_NODE_VALUE;
    }
    if root.as_ref().unwrap().next.is_none() {
        match alloc() {
            Some(node) => root.as_mut().unwrap().next = Some(node),
            None => return 0,
        }
        root.as_mut().unwrap().next.as_mut().unwrap().value = R616EZ_4887E0_NODE_VALUE;
    }
    0
}

// ===========================================================================
// 0x005237A0 -- 105 B: append a segment to the global two-word accumulator.
// ===========================================================================

pub const R616EZ_5237A0_MODE_ADDR: u32 = 0x0082_87C8;
pub const R616EZ_5237A0_ACC_A_ADDR: u32 = 0x0087_02AC;
pub const R616EZ_5237A0_ACC_B_ADDR: u32 = 0x0087_02B0;
pub const R616EZ_5237A0_DUMP_MODE: [u32; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R616EZ_5237A0_DUMP_ACC_A: [u32; 7] = [0; 7];
pub const R616EZ_5237A0_DUMP_ACC_B: [u32; 7] = [0; 7];
/// `flt_86FA8C` bits: 4.0f in six dumps, 0.0f in the dialog dump.
pub const R616EZ_5237A0_DUMP_THIRD_BITS: [u32; 7] = [
    0x4080_0000,
    0x4080_0000,
    0x4080_0000,
    0x4080_0000,
    0x4080_0000,
    0x0000_0000,
    0x4080_0000,
];
pub const R616EZ_5237A0_FOUR_F32: f32 = 4.0;

/// `sub_510AB0` @ 0x00510AB0: the tiny two-word accumulator helper.
///
/// It returns `(a2, a5)` when `a2 != 0 && a4 != 0` (also storing `a4` into the
/// third pointer), `(a2, *a3)` when `a2 != 0 && a4 == 0`, and `(a4, a5)` when
/// `a2 == 0`.
pub fn r616ez_510ab0(acc: &mut [u32; 2], acc_b: &mut u32, a4: u32, a5: u32) {
    let a2 = acc[0];
    if a2 != 0 {
        if a4 != 0 {
            *acc_b = a4;
            acc[1] = a5;
        }
        // acc[0] stays a2 in both a2 != 0 branches
    } else {
        *acc = [a4, a5];
    }
}

/// `sub_5237A0` @ 0x005237A0 (a1, a2, a3 as stack floats; a1 in eax).
///
/// Null a1 returns immediately.  With `dword_8287C8 != 0` it calls `sub_510AB0`
/// and writes the two resulting words to `dword_8702AC/8702B0`; otherwise it
/// tail-calls `sub_523090(a1, a3)`.  The helper return is a pointer to a dead
/// stack pair, modelled as 0.
pub fn r616ez_5237a0(
    a1: Option<u32>,
    a2: u32,
    third_bits: u32,
    mode: u32,
    acc: &mut [u32; 2],
    acc_b: &mut u32,
    mut legacy: impl FnMut(u32, u32, f32) -> u32,
) -> u32 {
    let Some(a1) = a1 else { return 0 };
    if mode != 0 {
        r616ez_510ab0(acc, acc_b, a1, a2);
        0
    } else {
        legacy(a1, a2, f32::from_bits(third_bits))
    }
}

// ===========================================================================
// 0x004925B0 -- 106 B: push a non-network menu name into a 20-word history ring.
// ===========================================================================

pub const R616EZ_4925B0_RING_ADDR: u32 = 0x0072_93A0;
pub const R616EZ_4925B0_RING_DEPTH: usize = 19;
pub const R616EZ_4925B0_NAME_OFF: u32 = 0x14;
pub const R616EZ_4925B0_FILTER_IPX: &str = "ipx";
pub const R616EZ_4925B0_FILTER_RNETHOST: &str = "rnethost";
pub const R616EZ_4925B0_OBJ_PAIRFINAL: u32 = 0x0068_C870;
pub const R616EZ_4925B0_OBJ_DIALOG: u32 = 0x0068_C8D0;
pub const R616EZ_4925B0_NAME_PAIRFINAL: &str = "pause";
pub const R616EZ_4925B0_NAME_DIALOG: &str = "main";
pub const R616EZ_4925B0_RING0_DIALOG: u32 = 0x0068_C870;
pub const R616EZ_4925B0_RING0_NAME_DIALOG: &str = "setup";

/// `sub_4925B0` @ 0x004925B0 (eax=a1 record, ecx=a2 string pointer).
///
/// Compares `*(a1+0x14)` (the record's name) with `"ipx"` then `"rnethost"`.
/// If neither matches, shifts 19 words from `0x7293A0` to `0x7293A4`
/// (i.e. `ring[i+1] = ring[i]` for i=18..0), stores `a1` at `0x7293A0`,
/// and returns a1.  Otherwise returns the nonzero strcmp result (modelled false).
pub fn r616ez_4925b0(name: &str, ring: &mut [u32; 20], a1: u32) -> bool {
    if name == R616EZ_4925B0_FILTER_IPX || name == R616EZ_4925B0_FILTER_RNETHOST {
        return false;
    }
    for i in (0..R616EZ_4925B0_RING_DEPTH).rev() {
        ring[i + 1] = ring[i];
    }
    ring[0] = a1;
    true
}

// ===========================================================================
// 0x005765F0 -- 106 B: write a 4-byte 0xFE packet with a CRC16 tail.
// ===========================================================================

pub const R616EZ_5765F0_HEADER: u8 = 0xFE;
pub const R616EZ_5765F0_LEN: u32 = 4;
pub const R616EZ_5765F0_CRC_INIT: u32 = 64_490; // 0xFBEA
pub const R616EZ_5765F0_CRC_POLY: u32 = 0xA001;
/// First four u16 of the CRC table at 0x5C76A0, identical in 7/7 dumps.
pub const R616EZ_5765F0_CRC_TABLE_HEAD: [u16; 4] = [0x0000, 0xC0C1, 0xC181, 0x0140];
pub const R616EZ_5765F0_PACKET_A2_00: [u8; 4] = [0xFE, 0x00, 0x01, 0x74];
pub const R616EZ_5765F0_PACKET_A2_FF: [u8; 4] = [0xFE, 0xFF, 0x31, 0x44];
/// Caller immediates: `sub_576AD0` passes 0, `sub_576B30` passes 0xFF.
pub const R616EZ_5765F0_CALLER_A2: [u8; 2] = [0x00, 0xFF];

pub fn r616ez_crc16_with_init(init: u32, bytes: &[u8]) -> u16 {
    let mut crc = init & 0xFFFF;
    for &b in bytes {
        crc ^= b as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ R616EZ_5765F0_CRC_POLY
            } else {
                crc >> 1
            };
        }
    }
    crc as u16
}

/// `sub_576510` @ 0x00576510: bytes 2/3 start at zero, CRC16 of all four bytes
/// (init 0xFBEA) is written big-endian into bytes 2..3.
pub fn r616ez_5765f0_packet(a2: u8) -> [u8; 4] {
    let mut pkt = [R616EZ_5765F0_HEADER, a2, 0, 0];
    let crc = r616ez_crc16_with_init(R616EZ_5765F0_CRC_INIT, &pkt);
    pkt[2] = (crc >> 8) as u8;
    pkt[3] = crc as u8;
    pkt
}

/// `sub_5765F0` @ 0x005765F0 (eax=object, dl=a2 byte).
///
/// First calls vtable[3](object, 0) and returns false when the result is < 4.
/// Otherwise builds the 4-byte packet, seals it (`sub_576510`), calls
/// vtable[6](object, packet, 4), and returns `result == 4`.
pub fn r616ez_5765f0(
    a2: u8,
    available: impl FnOnce() -> u32,
    send: impl FnOnce(&[u8; 4]) -> u32,
) -> bool {
    if available() < R616EZ_5765F0_LEN {
        return false;
    }
    let pkt = r616ez_5765f0_packet(a2);
    send(&pkt) == R616EZ_5765F0_LEN
}

// ===========================================================================
// 0x00483130 -- 107 B: clamp the selected index and scroll the visible window.
// ===========================================================================

pub const R616EZ_483130_CUR_ADDR: u32 = 0x0072_6E60;
pub const R616EZ_483130_COUNT_ADDR: u32 = 0x0072_6E64;
pub const R616EZ_483130_PAGE_ADDR: u32 = 0x0072_6E6C;
pub const R616EZ_483130_TOP_ADDR: u32 = 0x0072_6E70;
pub const R616EZ_483130_BOTTOM_ADDR: u32 = 0x0072_6E74;
pub const R616EZ_483130_MODE_ADDR: u32 = 0x0072_6E78;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R616ez483130State {
    pub cur: i32,    // dword_726E60
    pub count: i32,  // dword_726E64
    pub page: i32,   // dword_726E6C
    pub top: i32,    // dword_726E70
    pub bottom: i32, // dword_726E74
}

/// `sub_483130` @ 0x00483130.
///
/// `result = cur >= 0 ? min(cur, count-1) : 0`.  If `result >= top`:
/// when `result > bottom` set `top=result, bottom=result-(page-1)`.
/// Else set `top=result, result+=page, bottom=result-1`.  Then `cur=result_before`
/// and return the (possibly incremented) result.
pub fn r616ez_483130(s: &mut R616ez483130State) -> i32 {
    let v3 = if s.cur >= 0 {
        let last = s.count.wrapping_sub(1);
        if s.cur <= last {
            s.cur
        } else {
            last
        }
    } else {
        0
    };
    let mut result = v3;
    if result >= s.top {
        if result > s.bottom {
            s.top = result;
            s.bottom = result.wrapping_sub(s.page.wrapping_sub(1));
        }
    } else {
        s.top = result;
        result = result.wrapping_add(s.page);
        s.bottom = result.wrapping_sub(1);
    }
    s.cur = v3;
    result
}

// ===========================================================================
// 0x004950D0 -- 107 B: register the three-string confirmation dialog.
// ===========================================================================

pub const R616EZ_4950D0_A2_ADDR: u32 = 0x005B_81B4;
pub const R616EZ_4950D0_RESULT_ADDRS: [u32; 3] = [0x0072_9CE0, 0x0072_9CE4, 0x0072_9CE8];
pub const R616EZ_4950D0_RESOURCE_IDS: [u32; 2] = [0x2FB, 0x2FC];
pub const R616EZ_4950D0_CALLBACK: u32 = 0x0049_5040;
pub const R616EZ_4950D0_CALL_ARGS: [u32; 8] = [
    1,
    0x0072_9CE0,
    0x0072_9CE4,
    2,
    0,
    1,
    0,
    R616EZ_4950D0_CALLBACK,
];
pub const R616EZ_4950D0_DUMP_A2: [u32; 7] = [0x0B; 7];
/// `dword_89A34C` (resource table base) in the seven dumps.
pub const R616EZ_4950D0_DUMP_BASES: [u32; 7] = [
    0x05BA_1A20,
    0x0321_1A20,
    0x032C_1A20,
    0x0323_1A20,
    0x0321_1A20,
    0x0321_1A20,
    0x0319_1A20,
];
/// `530080(id) = base + dword[base+4*id]`; offsets for 0x0B, 0x2FB, 0x2FC.
pub const R616EZ_4950D0_DUMP_OFFSETS: [u32; 3] = [0x25CE, 0x5C3A, 0x5C3E];
pub const R616EZ_4950D0_DUMP_STRINGS: [&str; 3] = ["Resume", "Yes", "No"];
pub const R616EZ_4950D0_CALLER_A2: [u32; 2] = [0x0B, 14]; // dump 5B81B4=0x0B; 495810 passes 14

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R616ez4950d0Setup {
    pub saved_a2: u32,
    pub resolved: [u32; 3],
    pub args: [u32; 8],
}

/// `sub_4950D0` @ 0x004950D0 (fastcall a1=this, a2=mode).
///
/// Stores `a2` at `dword_5B81B4`, resolves `a1`, `0x2FB`, `0x2FC` through
/// `sub_530080` into `729CE0/E4/E8`, then calls `sub_481A00` with
/// `(1, &729CE0, &729CE4, 2, 0, 1, 0, sub_495040)`.
pub fn r616ez_4950d0(a1: u32, a2: u32, mut resolve: impl FnMut(u32) -> u32) -> R616ez4950d0Setup {
    let r0 = resolve(a1);
    let r1 = resolve(R616EZ_4950D0_RESOURCE_IDS[0]);
    let r2 = resolve(R616EZ_4950D0_RESOURCE_IDS[1]);
    R616ez4950d0Setup {
        saved_a2: a2,
        resolved: [r0, r1, r2],
        args: R616EZ_4950D0_CALL_ARGS,
    }
}

// ===========================================================================
// 0x004EC8E0 -- 107 B: lazy-load mouse.fsh, then release it and clear handles.
// ===========================================================================

pub const R616EZ_4EC8E0_HANDLE_ADDR: u32 = 0x0082_1C4C;
pub const R616EZ_4EC8E0_PATH_ADDR: u32 = 0x0082_1B40;
pub const R616EZ_4EC8E0_D4_ADDR: u32 = 0x008A_DBF4;
pub const R616EZ_4EC8E0_D8_ADDR: u32 = 0x008A_DBF8;
pub const R616EZ_4EC8E0_PREFIX_INDEX: u32 = 0x0B;
pub const R616EZ_4EC8E0_PREFIX_PTR: u32 = 0x0059_BB2F;
pub const R616EZ_4EC8E0_PREFIX: &str = "Data\\FeArt\\";
pub const R616EZ_4EC8E0_PATH: &str = "Data\\FeArt\\mouse.fsh";
pub const R616EZ_4EC8E0_DUMP_HANDLE: [u32; 7] = [0; 7];
pub const R616EZ_4EC8E0_DUMP_D4: [u32; 7] = [1, 1, 1, 1, 1, 0, 0];
pub const R616EZ_4EC8E0_DUMP_D8: [u32; 7] = [0; 7];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R616ez4ec8e0State {
    pub handle: u32, // dword_821C4C
    pub d4: u32,     // dword_8ADBF4
    pub d8: u32,     // dword_8ADBF8
}

/// `sub_4EC8E0` @ 0x004EC8E0.
///
/// If `handle == 0`: `prefix = off_5BD2DC[0x0B]` (`"Data\\FeArt\\"`),
/// `sprintf(0x821B40, "%smouse.fsh", prefix)`, `handle = sub_548540(path, 0x10)`.
/// Then `sub_5382E0(handle)`, `result = sub_545B30(handle)` and all three
/// dwords (`821C4C`, `8ADBF4`, `8ADBF8`) are set to 0.  Returns free's result.
pub fn r616ez_4ec8e0(
    state: &mut R616ez4ec8e0State,
    prefix: &str,
    mut load: impl FnMut(&str) -> u32,
    mut release: impl FnMut(u32),
    mut free: impl FnMut(u32) -> i32,
) -> i32 {
    if state.handle == 0 {
        let path = format!("{prefix}mouse.fsh");
        state.handle = load(&path);
    }
    let handle = state.handle;
    release(handle);
    let result = free(handle);
    state.handle = 0;
    state.d4 = 0;
    state.d8 = 0;
    result
}

// ===========================================================================
// 0x0053DC60 -- 107 B: do two 50 x 36-byte profile tables differ?
// ===========================================================================

pub const R616EZ_53DC60_TABLE_A0: u32 = 0x008B_0068;
pub const R616EZ_53DC60_TABLE_A1: u32 = 0x008B_0770;
pub const R616EZ_53DC60_TABLE_B: u32 = 0x008A_F960;
pub const R616EZ_53DC60_RECORDS: usize = 50;
pub const R616EZ_53DC60_RECORD_BYTES: usize = 36;
pub const R616EZ_53DC60_TOTAL: usize = 1800;
/// First 36-byte record of 0x8B0068 (identical at 0x8B0770), 7/7 dumps.
pub const R616EZ_53DC60_RECORD0_A: [u8; 36] = [
    0x01, 0x00, 0x00, 0x00, 0x06, 0x00, 0x00, 0x00, 0x00, 0x00, 0x80, 0x3F, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x80, 0x3F, 0x00, 0x00, 0x80, 0x3F, 0x00, 0x00, 0x80, 0x3F, 0x00, 0x00, 0x80, 0x3F,
    0x00, 0x00, 0x80, 0x3F,
];
pub const R616EZ_53DC60_RECORD0_B: [u8; 36] = [0; 36];
pub const R616EZ_53DC60_FNV_A: u64 = 0xB695_0AAB_CB7C_5233;
pub const R616EZ_53DC60_FNV_B: u64 = 0xD34A_B51B_C386_C5C5;

/// `sub_53DC60` @ 0x0053DC60 (eax=a, edx=b).
///
/// For i in 0..50 compares 36 bytes at `a+36*i` and `b+36*i`; returns 1 on the
/// first difference, 0 when all 50 records are equal.  Missing bytes count as
/// a difference in this model.
pub fn r616ez_53dc60(a: &[u8], b: &[u8]) -> u8 {
    for i in 0..R616EZ_53DC60_RECORDS {
        let start = i * R616EZ_53DC60_RECORD_BYTES;
        let end = start + R616EZ_53DC60_RECORD_BYTES;
        if end > a.len() || end > b.len() {
            return 1;
        }
        if a[start..end] != b[start..end] {
            return 1;
        }
    }
    0
}

// ===========================================================================
// 0x00552F90 -- 107 B: cached vertex-buffer callbacks (vtable[3], vtable[4]).
// ===========================================================================

pub const R616EZ_552F90_CACHE_FLAG_ADDR: u32 = 0x005C_4468;
pub const R616EZ_552F90_CACHE_KEY_ADDR: u32 = 0x005C_446C;
pub const R616EZ_552F90_VTABLE_PTR_ADDR: u32 = 0x005B_9A48;
pub const R616EZ_552F90_VTABLE_ADDR: u32 = 0x005C_59F4;
pub const R616EZ_552F90_VTABLE_3: u32 = 0x0055_B760;
pub const R616EZ_552F90_VTABLE_4: u32 = 0x0055_B780;
pub const R616EZ_552F90_DUMP_CACHE_FLAG: [u32; 7] = [0; 7];
pub const R616EZ_552F90_DUMP_CACHE_KEY: [u32; 7] = [
    0x092D_5EF8,
    0x0694_5EF8,
    0x069F_5EF8,
    0x0696_5EF8,
    0x0694_5EF8,
    0x0686_E490,
    0x068C_5EF8,
];
pub const R616EZ_552F90_DUMP_VTABLE_PTR: [u32; 7] = [0x005C_59F4; 7];
pub const R616EZ_552F90_OBJ_BC_OFF: u32 = 0xBC;
pub const R616EZ_552F90_OBJ_54_OFF: u32 = 0x54;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R616ez552f90Object {
    pub byte_bc: u8,   // +0xBC
    pub field_54: u32, // +0x54
}

/// `sub_552F90` @ 0x00552F90 (eax=obj, edx=arg, ebx=arg, ecx=arg).
///
/// If `obj.byte_bc != 0 || obj.field_54 == 0` calls `sub_552B20(obj)` (reset).
/// If `dword_5C4468 != 0 && dword_5C446C == obj.field_54` it only calls
/// `vtable[4](arg_edx >> 2, arg_ecx)`.  Otherwise it calls
/// `vtable[3](obj.field_54)`, caches `obj.field_54` into `dword_5C446C`, then
/// calls `vtable[4](arg_edx >> 2, arg_ecx)`.  Returns vtable[4]'s result.
pub fn r616ez_552f90(
    obj: &mut R616ez552f90Object,
    edx_arg: u32,
    ecx_arg: u32,
    cache_flag: u32,
    cache_key: &mut u32,
    mut reset: impl FnMut(&mut R616ez552f90Object),
    mut call3: impl FnMut(u32),
    mut call4: impl FnMut(u32, u32) -> u32,
) -> u32 {
    if obj.byte_bc != 0 || obj.field_54 == 0 {
        reset(obj);
    }
    if cache_flag != 0 && *cache_key == obj.field_54 {
        return call4((edx_arg as i32 >> 2) as u32, ecx_arg);
    }
    call3(obj.field_54);
    *cache_key = obj.field_54;
    call4((edx_arg as i32 >> 2) as u32, ecx_arg)
}

// ===========================================================================
// 0x00452D30 -- 108 B: 2-D lookup in a 2220-dword stack buffer filled by 451060.
// ===========================================================================

pub const R616EZ_452D30_TABLE_ADDR: u32 = 0x007C_4B80;
pub const R616EZ_452D30_DUMP_DWORDS: [u32; 10] = [1, 0, 0, 0, 6, 0, 0, 1, 0, 0x7F00_83A0];
pub const R616EZ_452D30_BUFFER_DWORDS: usize = 2220;

/// `sub_452D30` @ 0x00452D30 (eax=a1, edx=a2, ebx=a4, ecx=a3).
///
/// `a1 < 0` returns -1.  Calls `sub_451060(0x7C4B80, &a1, buf, 0)`; failure
/// returns -1.  Otherwise returns `buf[128*a2 + 3 + 16*a4 + a3]`.  This model
/// also returns -1 for an out-of-range index (the original has no guard).
pub fn r616ez_452d30(
    a1: i32,
    a2: u32,
    a3: u32,
    a4: u32,
    mut fill: impl FnMut(u32, &mut [u32; R616EZ_452D30_BUFFER_DWORDS]) -> bool,
) -> i32 {
    if a1 < 0 {
        return -1;
    }
    let mut buf = [0u32; R616EZ_452D30_BUFFER_DWORDS];
    if !fill(a1 as u32, &mut buf) {
        return -1;
    }
    let idx = 128usize
        .wrapping_mul(a2 as usize)
        .wrapping_add(3)
        .wrapping_add(16usize.wrapping_mul(a4 as usize))
        .wrapping_add(a3 as usize);
    if idx >= R616EZ_452D30_BUFFER_DWORDS {
        return -1;
    }
    buf[idx] as i32
}

// ===========================================================================
// 0x00471DA0 -- 108 B: next non-directory entry from a WIN32 find handle.
// ===========================================================================

pub const R616EZ_471DA0_HANDLE_ADDR: u32 = 0x0068_A4B0;
pub const R616EZ_471DA0_FIND_DATA_ADDR: u32 = 0x0068_A370;
pub const R616EZ_471DA0_FILE_NAME_ADDR: u32 = 0x0068_A39C;
pub const R616EZ_471DA0_ATTR_OFF: u32 = 0x0;
pub const R616EZ_471DA0_NAME_OFF: u32 = 0x2C;
pub const R616EZ_471DA0_DIRECTORY_BIT: u32 = 0x10;
pub const R616EZ_471DA0_FIND_NEXT_PTR_ADDR: u32 = 0x0058_F508;
pub const R616EZ_471DA0_FIND_CLOSE_PTR_ADDR: u32 = 0x0058_F500;
pub const R616EZ_471DA0_DUMP_HANDLE: [u32; 7] = [0; 7];
pub const R616EZ_471DA0_DUMP_FIND_NEXT: [u32; 7] = [
    0x761A_34C0,
    0x761A_34C0,
    0x761A_34C0,
    0x761A_34C0,
    0x761A_34C0,
    0x7673_34C0,
    0x7673_34C0,
];
pub const R616EZ_471DA0_DUMP_FIND_CLOSE: [u32; 7] = [
    0x761A_3410,
    0x761A_3410,
    0x761A_3410,
    0x761A_3410,
    0x761A_3410,
    0x7673_3410,
    0x7673_3410,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R616ez471da0State {
    pub handle: u32,
    pub attrs: u32,
    pub name: [u8; 260],
}

impl Default for R616ez471da0State {
    fn default() -> Self {
        Self {
            handle: 0,
            attrs: 0,
            name: [0u8; 260],
        }
    }
}

/// `sub_471DA0` @ 0x00471DA0.
///
/// While the find handle at `0x68A4B0` is nonzero, calls `FindNextFileA` with
/// the WIN32_FIND_DATAA at `0x68A370`; skips entries whose attributes have
/// bit 0x10 (directory); returns `0x68A39C` (the `cFileName` field, offset
/// 0x2C) for the first non-directory entry.  On exhaustion it calls
/// `FindClose`, zeroes the handle and returns 0.
pub fn r616ez_471da0(
    state: &mut R616ez471da0State,
    mut find_next: impl FnMut(u32, &mut u32, &mut [u8; 260]) -> bool,
    mut find_close: impl FnMut(u32),
) -> Option<u32> {
    if state.handle != 0 {
        loop {
            if !find_next(state.handle, &mut state.attrs, &mut state.name) {
                find_close(state.handle);
                state.handle = 0;
                break;
            }
            if state.attrs & R616EZ_471DA0_DIRECTORY_BIT == 0 {
                return Some(R616EZ_471DA0_FILE_NAME_ADDR);
            }
        }
    }
    None
}

// ===========================================================================
// 0x0048A8A0 -- 109 B: clamp the scrollbar thumb and compute the row limit.
// ===========================================================================

pub const R616EZ_48A8A0_D5E_OFF: u32 = 0x5E;
pub const R616EZ_48A8A0_D60_OFF: u32 = 0x60;
pub const R616EZ_48A8A0_D62_OFF: u32 = 0x62;
pub const R616EZ_48A8A0_W64_OFF: u32 = 0x64;
pub const R616EZ_48A8A0_FIXED_SHIFT: u32 = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R616ez48a8a0Return {
    Result(i32),
    SelfPointer,
}

/// `sub_48A8A0` @ 0x0048A8A0 (eax=a1).
///
/// Fields: dword +0x5E, +0x60, +0x62 are 16.16 values; word +0x64 is the
/// thumb.  If `(i16)word64 < (i16)word62` set `word64 = word62`.
/// `result = (d60 >> 16) + (d5e >> 16) - 1` (arithmetic shifts).  If
/// `(d62 >> 16) > result`, set `word64 = (u16)d62 + (u16)d60 - 1` (16-bit wrap)
/// and return a1; else return `result`.
pub fn r616ez_48a8a0(d5e: i32, d60: i32, d62: i32, w64: &mut u16) -> R616ez48a8a0Return {
    let w62 = d62 as i16;
    let mut w = *w64 as i16;
    if w < w62 {
        w = w62;
    }
    let result = (d60 >> R616EZ_48A8A0_FIXED_SHIFT)
        .wrapping_add(d5e >> R616EZ_48A8A0_FIXED_SHIFT)
        .wrapping_sub(1);
    if (d62 >> R616EZ_48A8A0_FIXED_SHIFT) > result {
        *w64 = (d62 as u16).wrapping_add(d60 as u16).wrapping_sub(1);
        R616ez48a8a0Return::SelfPointer
    } else {
        *w64 = w as u16;
        R616ez48a8a0Return::Result(result)
    }
}

// ===========================================================================
// 0x0052C980 -- 109 B: find a valid entry in a STREAM's 296-byte entry table.
// ===========================================================================

pub const R616EZ_52C980_COUNT_OFF: u32 = 0x0C;
pub const R616EZ_52C980_PTR_OFF: u32 = 0x08;
pub const R616EZ_52C980_STRIDE: u32 = 296;
pub const R616EZ_52C980_INDEX_MASK: u32 = 0xFF;
pub const R616EZ_52C980_DUMP_STREAM: u32 = 0x0053_6F64;
pub const R616EZ_52C980_DUMP_MAGIC: u32 = 0x4D52_5453;
pub const R616EZ_52C980_DUMP_COUNT: i32 = 21;
pub const R616EZ_52C980_DUMP_PTR: u32 = 0x0053_6FAD4;
pub const R616EZ_52C980_DUMP_ENTRY0: [u32; 2] = [0x900, 2];
pub const R616EZ_52C980_DUMP_ENTRY1: [u32; 2] = [1, 0];
pub const R616EZ_52C980_DUMP_ENTRY20: [u32; 2] = [0x14, 0];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R616ez52c980Entry {
    pub id: u32,
    pub flag: u32,
}

/// `sub_52C980` @ 0x0052C980 (eax=stream object, edx=a2).
///
/// `idx = a2 & 0xFF`; returns 0 when `idx >= count(+0x0C)`.  Entry address is
/// `*(+8) + 296*idx`; returns that address only when `entry[0] == a2` and
/// `entry[1] != 0`, otherwise 0.  Modelled as the entry index.
pub fn r616ez_52c980(count: i32, entries: &[R616ez52c980Entry], a2: u32) -> Option<usize> {
    let idx = a2 & R616EZ_52C980_INDEX_MASK;
    if idx as i32 >= count {
        return None;
    }
    let e = entries.get(idx as usize)?;
    if e.id != a2 || e.flag == 0 {
        return None;
    }
    Some(idx as usize)
}

// ===========================================================================
// 0x00550790 -- 109 B: destroy a locked, cached window object.
// ===========================================================================

pub const R616EZ_550790_DEFAULT_ADDR: u32 = 0x009E_D650;
pub const R616EZ_550790_LOCK_ADDR: u32 = 0x005C_3A24;
pub const R616EZ_550790_ENTER_PTR_ADDR: u32 = 0x0058_F4F0;
pub const R616EZ_550790_LEAVE_PTR_ADDR: u32 = 0x0058_F5D0;
pub const R616EZ_550790_DETACH: u32 = 0x0054_FE30;
pub const R616EZ_550790_FREE: u32 = 0x0054_5B30;
pub const R616EZ_550790_HANDLE_OFF: u32 = 0x00;
pub const R616EZ_550790_FIELD1_OFF: u32 = 0x04;
pub const R616EZ_550790_PTR4_OFF: u32 = 0x10;
pub const R616EZ_550790_FIELD9_OFF: u32 = 0x24;
pub const R616EZ_550790_DUMP_DEFAULT_HEAD: [u32; 7] = [0; 7];
pub const R616EZ_550790_DUMP_DEFAULT_DWORDS: [u32; 10] = [0, 0, 0, 0, 0, 0x280, 0x1E0, 0, 0, 0];
pub const R616EZ_550790_DUMP_LOCK: [u32; 7] = [
    0x00B4_0FE0,
    0x001F_0FE0,
    0x001F_0FE0,
    0x028F_0FE0,
    0x001F_0FE0,
    0x00A8_0FE0,
    0x001F_0FE0,
];
pub const R616EZ_550790_DUMP_ENTER: [u32; 7] = [
    0x778E_00C0,
    0x778E_00C0,
    0x778E_00C0,
    0x778E_00C0,
    0x778E_00C0,
    0x77B8_00C0,
    0x77B8_00C0,
];
pub const R616EZ_550790_DUMP_LEAVE: [u32; 7] = [
    0x778D_E8C0,
    0x778D_E8C0,
    0x778D_E8C0,
    0x778D_E8C0,
    0x778D_E8C0,
    0x77B7_E8C0,
    0x77B7_E8C0,
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R616ez550790Slot {
    pub handle: u32, // +0x00
    pub field1: u32, // +0x04
    pub ptr4: u32,   // +0x10
    pub field9: u32, // +0x24
}

/// `sub_550790` @ 0x00550790 (eax=a1, null selects `dword_9ED650`).
///
/// If `*slot == 0` it returns immediately.  Otherwise: EnterCriticalSection,
/// `sub_54FE30(slot)`, `vtable[2](*slot)`, if `slot[4] != 0` free it with
/// `sub_545B30`, then `slot[4]=0, slot[1]=0, slot[9]=0, *slot=0`, and
/// LeaveCriticalSection.
pub fn r616ez_550790(
    target: Option<&mut R616ez550790Slot>,
    default: &mut R616ez550790Slot,
    mut enter: impl FnMut(),
    mut detach: impl FnMut(&mut R616ez550790Slot),
    mut destroy: impl FnMut(u32),
    mut free_fn: impl FnMut(u32),
    mut leave: impl FnMut(),
) {
    let slot = match target {
        Some(s) => s,
        None => default,
    };
    if slot.handle == 0 {
        return;
    }
    enter();
    detach(slot);
    destroy(slot.handle);
    if slot.ptr4 != 0 {
        free_fn(slot.ptr4);
    }
    slot.ptr4 = 0;
    slot.field1 = 0;
    slot.field9 = 0;
    slot.handle = 0;
    leave();
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};
    use std::collections::VecDeque;

    fn r616ez_fnv64(data: &[u8]) -> u64 {
        let mut h = 0xCBF2_9CE4_8422_2325u64;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    fn r616ez_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
        let end = off.checked_add(5)?;
        if code.get(off..end)?.first() != Some(&0xE8) {
            return None;
        }
        let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
        Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
    }

    #[test]
    fn r616ez_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(R616EZ_NAMES.len(), 14);
        assert_eq!(R616EZ_EAS.len(), 14);
        assert_eq!(R616EZ_SIZES.len(), 14);
        assert_eq!(R616EZ_CODE_SHA256.len(), 14);
        assert_eq!(R616EZ_CODE_FNV64.len(), 14);
        assert_eq!(R616EZ_CODE.len(), 14);
        assert_eq!(R616EZ_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R616EZ_CODE[i].len(),
                R616EZ_SIZES[i] as usize,
                "{}",
                R616EZ_NAMES[i]
            );
            assert_eq!(
                r616ez_fnv64(R616EZ_CODE[i]),
                R616EZ_CODE_FNV64[i],
                "{}",
                R616EZ_NAMES[i]
            );
            assert_eq!(R616EZ_CODE_SHA256[i].len(), 64);
            for &(off, target) in R616EZ_DIRECT_CALLS[i] {
                assert_eq!(
                    r616ez_call_target(R616EZ_CODE[i], R616EZ_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R616EZ_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 20);
        assert_eq!(
            R616EZ_SIZES,
            [105, 105, 106, 106, 107, 107, 107, 107, 107, 108, 108, 109, 109, 109]
        );
        assert_eq!(R616EZ_EAS[0], 0x0048_87E0);
        assert_eq!(R616EZ_EAS[13], 0x0055_0790);
        // Immediates pinned in the dumped bodies.
        assert_eq!(&R616EZ_CODE[0][0x36..0x3A], &[0xC7, 0x40, 0x10, 0x0F]);
        assert_eq!(&R616EZ_CODE[0][0x5C..0x60], &[0xC7, 0x40, 0x10, 0x0F]);
        assert_eq!(&R616EZ_CODE[3][0x26..0x28], &[0xB4, 0xFE]);
        assert_eq!(
            &R616EZ_CODE[3][0x28..0x2E],
            &[0xBA, 0x04, 0x00, 0x00, 0x00, 0x88]
        );
        assert_eq!(&R616EZ_CODE[5][0x23..0x28], &[0xB8, 0xFB, 0x02, 0x00, 0x00]);
        assert_eq!(&R616EZ_CODE[5][0x32..0x37], &[0xB8, 0xFC, 0x02, 0x00, 0x00]);
        assert_eq!(&R616EZ_CODE[6][0x00..0x02], &[0x51, 0x52]);
        assert_eq!(&R616EZ_CODE[7][0x1C..0x20], &[0x83, 0x7D, 0xFC, 0x32]);
        assert_eq!(
            &R616EZ_CODE[9][0x03..0x09],
            &[0x81, 0xEC, 0xC4, 0x22, 0x00, 0x00]
        );
        assert_eq!(
            &R616EZ_CODE[9][0x61..0x68],
            &[0x8B, 0x84, 0x28, 0x48, 0xDD, 0xFF, 0xFF]
        );
        assert_eq!(&R616EZ_CODE[11][0x2F..0x32], &[0xC1, 0xFA, 0x10]);
        assert_eq!(&R616EZ_CODE[11][0x43..0x46], &[0xC1, 0xF9, 0x10]);
        assert_eq!(
            &R616EZ_CODE[13][0x07..0x0C],
            &[0xBB, 0x50, 0xD6, 0x9E, 0x00]
        );
    }

    #[test]
    fn r616ez_4887e0_two_level_list_defaults_to_15() {
        let mut allocs = 0;
        let mut root = None;
        let ret = r616ez_4887e0(&mut root, || {
            allocs += 1;
            Some(Box::new(R616ez4887e0Node::default()))
        });
        assert_eq!(ret, 0);
        assert_eq!(allocs, 2);
        let head = root.as_ref().unwrap();
        assert_eq!(head.value, 15);
        assert_eq!(head.next.as_ref().unwrap().value, 15);
        // Existing head with a child: no allocation and no field is written.
        let mut existing = Some(Box::new(R616ez4887e0Node {
            next: Some(Box::new(R616ez4887e0Node::default())),
            value: 0,
        }));
        let mut n = 0;
        assert_eq!(
            r616ez_4887e0(&mut existing, || {
                n += 1;
                Some(Box::new(R616ez4887e0Node::default()))
            }),
            0
        );
        assert_eq!(n, 0);
        assert_eq!(existing.as_ref().unwrap().value, 0);
        assert_eq!(existing.as_ref().unwrap().next.as_ref().unwrap().value, 0);
        // Existing head without a child: only the newly linked child gets 15.
        let mut one = Some(Box::new(R616ez4887e0Node {
            next: None,
            value: 0,
        }));
        let mut m = 0;
        assert_eq!(
            r616ez_4887e0(&mut one, || {
                m += 1;
                Some(Box::new(R616ez4887e0Node::default()))
            }),
            0
        );
        assert_eq!(m, 1);
        assert_eq!(one.as_ref().unwrap().value, 0);
        assert_eq!(one.as_ref().unwrap().next.as_ref().unwrap().value, 15);
        // Allocation failure leaves the root null.
        let mut none_root = None;
        assert_eq!(r616ez_4887e0(&mut none_root, || None), 0);
        assert!(none_root.is_none());
        // Second allocation fails after the head was linked.
        let mut half = None;
        let mut k = 0;
        assert_eq!(
            r616ez_4887e0(&mut half, || {
                k += 1;
                if k == 1 {
                    Some(Box::new(R616ez4887e0Node::default()))
                } else {
                    None
                }
            }),
            0
        );
        assert_eq!(half.as_ref().unwrap().value, 15);
        assert!(half.as_ref().unwrap().next.is_none());
        assert_eq!(R616EZ_4887E0_NODE_VALUE, 0x0F);
    }

    #[test]
    fn r616ez_5237a0_accumulator_and_legacy_branch() {
        assert_eq!(R616EZ_5237A0_DUMP_MODE, [1; 7]);
        assert_eq!(R616EZ_5237A0_DUMP_ACC_A, [0; 7]);
        assert_eq!(R616EZ_5237A0_DUMP_ACC_B, [0; 7]);
        assert_eq!(R616EZ_5237A0_DUMP_THIRD_BITS[0], 0x4080_0000);
        assert_eq!(R616EZ_5237A0_DUMP_THIRD_BITS[5], 0x0000_0000);
        assert_eq!(f32::from_bits(0x4080_0000), R616EZ_5237A0_FOUR_F32);
        assert_eq!(f32::from_bits(0x4080_0000), 4.0f32);
        assert_eq!(f32::from_bits(0x0000_0000), 0.0f32);
        let legacy_calls = Cell::new(0usize);
        let mut legacy = |a: u32, b: u32, t: f32| -> u32 {
            legacy_calls.set(legacy_calls.get() + 1);
            assert_eq!((a, b), (0x1111, 0x2222));
            assert_eq!(t, 4.0f32);
            0x7777
        };
        let mut acc = [0u32, 0];
        let mut acc_b = 0u32;
        let ret = r616ez_5237a0(
            Some(0x1111),
            0x2222,
            0x4080_0000,
            1,
            &mut acc,
            &mut acc_b,
            &mut legacy,
        );
        assert_eq!(ret, 0);
        assert_eq!(legacy_calls.get(), 0);
        assert_eq!(acc, [0x1111, 0x2222]);
        assert_eq!(acc_b, 0);
        // acc[0] != 0 and a1 != 0: acc[0] stays, acc[1]=a2, acc_b=a1.
        let ret = r616ez_5237a0(
            Some(0x3333),
            0x4444,
            0x4080_0000,
            1,
            &mut acc,
            &mut acc_b,
            &mut legacy,
        );
        assert_eq!(ret, 0);
        assert_eq!(legacy_calls.get(), 0);
        assert_eq!(acc, [0x1111, 0x4444]);
        assert_eq!(acc_b, 0x3333);
        // acc[0] == 0 branch: both words replaced by (a1, a2).
        let mut acc0 = [0u32, 0];
        let mut b0 = 0u32;
        let _ = r616ez_5237a0(
            Some(0xAAAA),
            0,
            0x4080_0000,
            1,
            &mut acc0,
            &mut b0,
            &mut legacy,
        );
        assert_eq!(acc0, [0xAAAA, 0]);
        assert_eq!(b0, 0);
        // Null a1 returns before touching either global.
        let mut accn = [5u32, 6];
        let mut bn = 7u32;
        assert_eq!(
            r616ez_5237a0(None, 1, 0x4080_0000, 1, &mut accn, &mut bn, &mut legacy),
            0
        );
        assert_eq!((accn, bn), ([5, 6], 7));
        // mode == 0 takes the legacy 523090 path with the float bits untouched.
        let mut acc_l = [0u32, 0];
        let mut b_l = 0u32;
        let mut got = None;
        let ret = r616ez_5237a0(
            Some(0x9999),
            0x8888,
            0x0000_0000,
            0,
            &mut acc_l,
            &mut b_l,
            |a, b, t| {
                got = Some((a, b, t.to_bits()));
                0x7777
            },
        );
        assert_eq!(ret, 0x7777);
        assert_eq!(got, Some((0x9999, 0x8888, 0)));
        assert_eq!((acc_l, b_l), ([0, 0], 0));
    }

    #[test]
    fn r616ez_4925b0_history_ring_filters_network_names() {
        assert_eq!(R616EZ_4925B0_FILTER_IPX, "ipx");
        assert_eq!(R616EZ_4925B0_FILTER_RNETHOST, "rnethost");
        assert_eq!(R616EZ_4925B0_NAME_PAIRFINAL, "pause");
        assert_eq!(R616EZ_4925B0_NAME_DIALOG, "main");
        assert_eq!(R616EZ_4925B0_RING0_DIALOG, 0x0068_C870);
        assert_eq!(R616EZ_4925B0_RING0_NAME_DIALOG, "setup");
        assert_eq!(R616EZ_4925B0_RING_DEPTH, 19);
        let mut ring = [0u32; 20];
        assert!(!r616ez_4925b0("ipx", &mut ring, 0x11));
        assert!(!r616ez_4925b0("rnethost", &mut ring, 0x22));
        assert_eq!(ring, [0u32; 20]);
        // pairfinal ring is all zero; inserting "pause" writes 0x68C870 at [0].
        assert!(r616ez_4925b0(
            "pause",
            &mut ring,
            R616EZ_4925B0_OBJ_PAIRFINAL
        ));
        assert_eq!(ring[0], 0x0068_C870);
        assert_eq!(&ring[1..], &[0u32; 19][..]);
        // dialog ring is [0x68C870, 0, ...]; inserting "main" shifts it to [1].
        let mut dring = [0u32; 20];
        dring[0] = R616EZ_4925B0_RING0_DIALOG;
        assert!(r616ez_4925b0("main", &mut dring, R616EZ_4925B0_OBJ_DIALOG));
        assert_eq!(dring[0], 0x0068_C8D0);
        assert_eq!(dring[1], 0x0068_C870);
        assert_eq!(&dring[2..], &[0u32; 18][..]);
        // The oldest of the 19 copied slots (index 19) is dropped.
        let mut full = [0u32; 20];
        for (i, slot) in full.iter_mut().enumerate() {
            *slot = i as u32 + 1;
        }
        assert!(r616ez_4925b0("x", &mut full, 0xAAAA));
        assert_eq!(full[0], 0xAAAA);
        assert_eq!(full[1], 1);
        assert_eq!(full[19], 19);
    }

    #[test]
    fn r616ez_5765f0_crc_packet_and_available_gate() {
        assert_eq!(
            R616EZ_5765F0_CRC_TABLE_HEAD,
            [0x0000, 0xC0C1, 0xC181, 0x0140]
        );
        assert_eq!(r616ez_crc16_with_init(0, &[0x01]), 0xC0C1);
        assert_eq!(r616ez_crc16_with_init(0, &[0x02]), 0xC181);
        assert_eq!(r616ez_crc16_with_init(0, &[0x03]), 0x0140);
        assert_eq!(R616EZ_5765F0_CRC_INIT, 64_490);
        assert_eq!(R616EZ_5765F0_CALLER_A2, [0x00, 0xFF]);
        assert_eq!(r616ez_5765f0_packet(0), R616EZ_5765F0_PACKET_A2_00);
        assert_eq!(r616ez_5765f0_packet(0xFF), R616EZ_5765F0_PACKET_A2_FF);
        // available < 4: false and no packet is sent.
        let sent = Cell::new(0usize);
        let ok = r616ez_5765f0(
            0xFF,
            || 3,
            |_| {
                sent.set(sent.get() + 1);
                4
            },
        );
        assert!(!ok);
        assert_eq!(sent.get(), 0);
        // available == 4: send receives the 0xFE 0xFF 0x31 0x44 packet.
        let captured = RefCell::new([0u8; 4]);
        let ok = r616ez_5765f0(
            0xFF,
            || 4,
            |p| {
                *captured.borrow_mut() = *p;
                4
            },
        );
        assert!(ok);
        assert_eq!(*captured.borrow(), R616EZ_5765F0_PACKET_A2_FF);
        // send result != 4: false.
        assert!(!r616ez_5765f0(0, || 0x100, |_| 3));
    }

    #[test]
    fn r616ez_483130_scroll_window_clamp_and_return() {
        // All six state dwords are 0 in 7/7 dumps.
        let mut z = R616ez483130State::default();
        assert_eq!(r616ez_483130(&mut z), -1);
        assert_eq!(
            z,
            R616ez483130State {
                cur: -1,
                count: 0,
                page: 0,
                top: -1,
                bottom: -2
            }
        );
        let cases: [(R616ez483130State, i32, R616ez483130State); 7] = [
            (
                R616ez483130State {
                    cur: 0,
                    count: 10,
                    page: 5,
                    top: 0,
                    bottom: 4,
                },
                0,
                R616ez483130State {
                    cur: 0,
                    count: 10,
                    page: 5,
                    top: 0,
                    bottom: 4,
                },
            ),
            (
                R616ez483130State {
                    cur: 8,
                    count: 10,
                    page: 5,
                    top: 0,
                    bottom: 4,
                },
                8,
                R616ez483130State {
                    cur: 8,
                    count: 10,
                    page: 5,
                    top: 8,
                    bottom: 4,
                },
            ),
            (
                R616ez483130State {
                    cur: -2,
                    count: 10,
                    page: 5,
                    top: 0,
                    bottom: 4,
                },
                0,
                R616ez483130State {
                    cur: 0,
                    count: 10,
                    page: 5,
                    top: 0,
                    bottom: 4,
                },
            ),
            (
                R616ez483130State {
                    cur: 3,
                    count: 10,
                    page: 5,
                    top: 6,
                    bottom: 10,
                },
                8,
                R616ez483130State {
                    cur: 3,
                    count: 10,
                    page: 5,
                    top: 3,
                    bottom: 7,
                },
            ),
            (
                R616ez483130State {
                    cur: 15,
                    count: 10,
                    page: 5,
                    top: 0,
                    bottom: 4,
                },
                9,
                R616ez483130State {
                    cur: 9,
                    count: 10,
                    page: 5,
                    top: 9,
                    bottom: 5,
                },
            ),
            (
                R616ez483130State {
                    cur: 5,
                    count: 0,
                    page: 2,
                    top: 0,
                    bottom: 1,
                },
                1,
                R616ez483130State {
                    cur: -1,
                    count: 0,
                    page: 2,
                    top: -1,
                    bottom: 0,
                },
            ),
            (
                R616ez483130State {
                    cur: 4,
                    count: 10,
                    page: 5,
                    top: 0,
                    bottom: 4,
                },
                4,
                R616ez483130State {
                    cur: 4,
                    count: 10,
                    page: 5,
                    top: 0,
                    bottom: 4,
                },
            ),
        ];
        for (mut state, expected_ret, expected_state) in cases {
            assert_eq!(r616ez_483130(&mut state), expected_ret);
            assert_eq!(state, expected_state);
        }
        assert_eq!(R616EZ_483130_CUR_ADDR, 0x0072_6E60);
        assert_eq!(R616EZ_483130_MODE_ADDR, 0x0072_6E78);
    }

    #[test]
    fn r616ez_4950d0_confirmation_dialog_resources() {
        assert_eq!(R616EZ_4950D0_DUMP_A2, [0x0B; 7]);
        assert_eq!(R616EZ_4950D0_DUMP_OFFSETS, [0x25CE, 0x5C3A, 0x5C3E]);
        assert_eq!(R616EZ_4950D0_DUMP_STRINGS, ["Resume", "Yes", "No"]);
        assert_eq!(R616EZ_4950D0_DUMP_BASES[0], 0x05BA_1A20);
        let base = R616EZ_4950D0_DUMP_BASES[0];
        let setup = r616ez_4950d0(0x0B, 0x0B, |id| {
            let off = match id {
                0x0B => R616EZ_4950D0_DUMP_OFFSETS[0],
                0x2FB => R616EZ_4950D0_DUMP_OFFSETS[1],
                0x2FC => R616EZ_4950D0_DUMP_OFFSETS[2],
                _ => panic!("unexpected resource id"),
            };
            base + off
        });
        assert_eq!(setup.resolved, [0x05BA_3FEE, 0x05BA_765A, 0x05BA_765E]);
        assert_eq!(setup.saved_a2, 0x0B);
        assert_eq!(setup.args, R616EZ_4950D0_CALL_ARGS);
        assert_eq!(setup.args[7], 0x0049_5040);
        assert_eq!(R616EZ_4950D0_CALLER_A2, [0x0B, 14]);
        let setup2 = r616ez_4950d0(7, 14, |id| id + 1);
        assert_eq!(setup2.saved_a2, 14);
        assert_eq!(setup2.resolved, [8, 0x2FC, 0x2FD]);
    }

    #[test]
    fn r616ez_4ec8e0_lazy_mouse_fsh_then_clear_handles() {
        assert_eq!(R616EZ_4EC8E0_PREFIX, "Data\\FeArt\\");
        assert_eq!(
            format!("{}mouse.fsh", R616EZ_4EC8E0_PREFIX),
            R616EZ_4EC8E0_PATH
        );
        assert_eq!(R616EZ_4EC8E0_DUMP_HANDLE, [0; 7]);
        assert_eq!(R616EZ_4EC8E0_DUMP_D4, [1, 1, 1, 1, 1, 0, 0]);
        assert_eq!(R616EZ_4EC8E0_DUMP_D8, [0; 7]);
        let log = RefCell::new(Vec::<String>::new());
        let mut state = R616ez4ec8e0State {
            handle: 0,
            d4: 1,
            d8: 0,
        };
        let ret = r616ez_4ec8e0(
            &mut state,
            R616EZ_4EC8E0_PREFIX,
            |path| {
                log.borrow_mut().push(format!("load:{path}"));
                0x1234
            },
            |h| log.borrow_mut().push(format!("release:{h:#x}")),
            |h| {
                log.borrow_mut().push(format!("free:{h:#x}"));
                0x7777
            },
        );
        assert_eq!(ret, 0x7777);
        assert_eq!(
            *log.borrow(),
            vec![
                "load:Data\\FeArt\\mouse.fsh".to_string(),
                "release:0x1234".to_string(),
                "free:0x1234".to_string()
            ]
        );
        assert_eq!(
            state,
            R616ez4ec8e0State {
                handle: 0,
                d4: 0,
                d8: 0
            }
        );
        // A nonzero handle skips path construction and loading.
        let loaded = Cell::new(false);
        let mut state2 = R616ez4ec8e0State {
            handle: 0x99,
            d4: 0,
            d8: 0,
        };
        let got_free = Cell::new(0u32);
        let ret2 = r616ez_4ec8e0(
            &mut state2,
            R616EZ_4EC8E0_PREFIX,
            |_| {
                loaded.set(true);
                1
            },
            |_| {},
            |h| {
                got_free.set(h);
                0x42
            },
        );
        assert_eq!(ret2, 0x42);
        assert!(!loaded.get());
        assert_eq!(got_free.get(), 0x99);
        assert_eq!(state2, R616ez4ec8e0State::default());
    }

    #[test]
    fn r616ez_53dc60_profile_tables_differ_at_record_zero() {
        assert_eq!(R616EZ_53DC60_RECORDS, 50);
        assert_eq!(R616EZ_53DC60_RECORD_BYTES, 36);
        assert_eq!(R616EZ_53DC60_TOTAL, 1800);
        assert_ne!(R616EZ_53DC60_RECORD0_A, R616EZ_53DC60_RECORD0_B);
        assert_eq!(&R616EZ_53DC60_RECORD0_A[0..4], &[1, 0, 0, 0]);
        assert_eq!(&R616EZ_53DC60_RECORD0_A[4..8], &[6, 0, 0, 0]);
        assert_eq!(&R616EZ_53DC60_RECORD0_A[8..12], &[0, 0, 0x80, 0x3F]);
        assert_eq!(R616EZ_53DC60_RECORD0_B, [0u8; 36]);
        assert_ne!(R616EZ_53DC60_FNV_A, R616EZ_53DC60_FNV_B);
        let mut a = [0u8; 1800];
        a[0..36].copy_from_slice(&R616EZ_53DC60_RECORD0_A);
        let b = [0u8; 1800];
        assert_eq!(r616ez_53dc60(&a, &b), 1);
        assert_eq!(r616ez_53dc60(&b, &b), 0);
        assert_eq!(r616ez_53dc60(&a, &a), 0);
        let mut b2 = a;
        assert_eq!(r616ez_53dc60(&a, &b2), 0);
        b2[1799] = 1;
        assert_eq!(r616ez_53dc60(&a, &b2), 1);
        let mut a2 = a;
        a2[36 * 25] = 1;
        assert_eq!(r616ez_53dc60(&a, &a2), 1);
        assert_eq!(r616ez_53dc60(&a[..100], &b[..100]), 1);
    }

    #[test]
    fn r616ez_552f90_vtable_cache_gate_and_reset() {
        assert_eq!(R616EZ_552F90_DUMP_CACHE_FLAG, [0; 7]);
        assert_eq!(R616EZ_552F90_DUMP_CACHE_KEY[0], 0x092D_5EF8);
        assert_eq!(R616EZ_552F90_DUMP_VTABLE_PTR, [0x005C_59F4; 7]);
        assert_eq!(R616EZ_552F90_VTABLE_3, 0x0055_B760);
        assert_eq!(R616EZ_552F90_VTABLE_4, 0x0055_B780);
        let events = RefCell::new(Vec::<u32>::new());
        let mut obj = R616ez552f90Object {
            byte_bc: 0,
            field_54: 0x1234,
        };
        let mut key = R616EZ_552F90_DUMP_CACHE_KEY[0];
        let mut flag = 0u32;
        let ret = r616ez_552f90(
            &mut obj,
            0x400,
            0x55,
            flag,
            &mut key,
            |_| events.borrow_mut().push(0xAAAA),
            |v| events.borrow_mut().push(v),
            |a, b| {
                events.borrow_mut().push((a << 16) | (b & 0xFFFF));
                0x99
            },
        );
        assert_eq!(ret, 0x99);
        assert_eq!(
            events.borrow().as_slice(),
            &[0x1234, (0x100u32 << 16) | 0x55]
        );
        assert_eq!(key, 0x1234);
        // Cached key + nonzero flag: only vtable[4] runs.
        events.borrow_mut().clear();
        flag = 1;
        let ret = r616ez_552f90(
            &mut obj,
            0x404,
            0x66,
            flag,
            &mut key,
            |_| panic!("reset must not run"),
            |_| panic!("vtable[3] must not run"),
            |a, b| {
                events.borrow_mut().push((a << 16) | (b & 0xFFFF));
                7
            },
        );
        assert_eq!(ret, 7);
        assert_eq!(events.borrow().as_slice(), &[(0x101u32 << 16) | 0x66]);
        // Key mismatch: vtable[3] runs again and refreshes the key.
        events.borrow_mut().clear();
        key = 0x9999;
        let _ = r616ez_552f90(
            &mut obj,
            0x400,
            0x77,
            flag,
            &mut key,
            |_| panic!("no reset"),
            |v| events.borrow_mut().push(v),
            |_, _| {
                events.borrow_mut().push(0x7777);
                0
            },
        );
        assert_eq!(events.borrow().as_slice(), &[0x1234, 0x7777]);
        assert_eq!(key, 0x1234);
        // field_54 == 0 triggers reset, which supplies the new field.
        let mut obj2 = R616ez552f90Object {
            byte_bc: 0,
            field_54: 0,
        };
        let mut key2 = 0u32;
        let reset_calls = Cell::new(0usize);
        let _ = r616ez_552f90(
            &mut obj2,
            4,
            0,
            0,
            &mut key2,
            |o| {
                reset_calls.set(reset_calls.get() + 1);
                o.field_54 = 0x55;
            },
            |v| assert_eq!(v, 0x55),
            |_, _| 0,
        );
        assert_eq!(reset_calls.get(), 1);
        assert_eq!(key2, 0x55);
        // byte_bc != 0 also triggers reset even with a nonzero field.
        let mut obj3 = R616ez552f90Object {
            byte_bc: 1,
            field_54: 0x1234,
        };
        let mut key3 = 0u32;
        let n = Cell::new(0usize);
        let _ = r616ez_552f90(
            &mut obj3,
            4,
            0,
            0,
            &mut key3,
            |o| {
                n.set(n.get() + 1);
                o.byte_bc = 0;
            },
            |_| {},
            |_, _| 0,
        );
        assert_eq!(n.get(), 1);
    }

    #[test]
    fn r616ez_452d30_index_formula_and_negative_gate() {
        assert_eq!(
            R616EZ_452D30_DUMP_DWORDS,
            [1, 0, 0, 0, 6, 0, 0, 1, 0, 0x7F00_83A0]
        );
        let seen = Cell::new(u32::MAX);
        let ret = r616ez_452d30(7, 1, 3, 2, |a1, buf| {
            seen.set(a1);
            buf[128 + 3 + 32 + 3] = 0x1234_5678;
            true
        });
        assert_eq!(ret, 0x1234_5678);
        assert_eq!(seen.get(), 7);
        let called = Cell::new(false);
        assert_eq!(
            r616ez_452d30(-1, 0, 0, 0, |_, _| {
                called.set(true);
                true
            }),
            -1
        );
        assert!(!called.get());
        assert_eq!(r616ez_452d30(0, 0, 0, 0, |_, _| false), -1);
        let seen0 = Cell::new(false);
        assert_eq!(
            r616ez_452d30(0, 0, 3, 0, |a1, buf| {
                seen0.set(a1 == 0);
                buf[6] = 99;
                true
            }),
            99
        );
        assert!(seen0.get());
        assert_eq!(r616ez_452d30(0, 20, 0, 0, |_, _| true), -1);
    }

    #[test]
    fn r616ez_471da0_skips_directories_and_closes_handle() {
        assert_eq!(R616EZ_471DA0_DUMP_HANDLE, [0; 7]);
        assert_eq!(R616EZ_471DA0_DUMP_FIND_NEXT[0], 0x761A_34C0);
        assert_eq!(R616EZ_471DA0_DUMP_FIND_CLOSE[0], 0x761A_3410);
        assert_eq!(
            R616EZ_471DA0_FILE_NAME_ADDR - R616EZ_471DA0_FIND_DATA_ADDR,
            0x2C
        );
        let mut st = R616ez471da0State::default();
        assert_eq!(
            r616ez_471da0(&mut st, |_, _, _| panic!("no find"), |_| panic!("no close")),
            None
        );
        let mut st = R616ez471da0State {
            handle: 0x77,
            attrs: 0,
            name: [0; 260],
        };
        let mut seq = VecDeque::from(vec![
            (0x10u32, b"..".to_vec()),
            (0x20u32, b"A.DAM".to_vec()),
        ]);
        let closed = Cell::new(0u32);
        let ret = r616ez_471da0(
            &mut st,
            |h, attrs, name| {
                assert_eq!(h, 0x77);
                if let Some((a, n)) = seq.pop_front() {
                    *attrs = a;
                    name[..n.len()].copy_from_slice(&n);
                    true
                } else {
                    false
                }
            },
            |h| closed.set(h),
        );
        assert_eq!(ret, Some(0x0068_A39C));
        assert_eq!(st.attrs, 0x20);
        assert_eq!(&st.name[..5], &b"A.DAM"[..]);
        assert_eq!(closed.get(), 0);
        assert_eq!(st.handle, 0x77);
        let mut st2 = R616ez471da0State {
            handle: 0x88,
            attrs: 0,
            name: [0; 260],
        };
        let mut left = 2;
        let closed2 = Cell::new(0u32);
        let ret = r616ez_471da0(
            &mut st2,
            |_, attrs, _| {
                if left > 0 {
                    left -= 1;
                    *attrs = 0x10;
                    true
                } else {
                    false
                }
            },
            |h| closed2.set(h),
        );
        assert_eq!(ret, None);
        assert_eq!(closed2.get(), 0x88);
        assert_eq!(st2.handle, 0);
    }

    #[test]
    fn r616ez_48a8a0_signed_clamp_and_row_limit() {
        let mut w = 0u16;
        assert_eq!(
            r616ez_48a8a0(5 << 16, 7 << 16, 2, &mut w),
            R616ez48a8a0Return::Result(11)
        );
        assert_eq!(w, 2);
        let mut w = 0u16;
        assert_eq!(
            r616ez_48a8a0(1 << 16, 3 << 16, 9 << 16, &mut w),
            R616ez48a8a0Return::SelfPointer
        );
        assert_eq!(w, 0xFFFF);
        // Signed 16-bit compare: 0xFFFF (-1) < 2 sets the word to 2.
        let mut w = 0xFFFFu16;
        assert_eq!(
            r616ez_48a8a0(5 << 16, 7 << 16, 2, &mut w),
            R616ez48a8a0Return::Result(11)
        );
        assert_eq!(w, 2);
        // Arithmetic shift: 0xFFFE0000 >> 16 == -2, so result = 3 - 2 - 1 = 0.
        let mut w = 0u16;
        assert_eq!(
            r616ez_48a8a0(0xFFFE_0000u32 as i32, 3 << 16, 1 << 16, &mut w),
            R616ez48a8a0Return::SelfPointer
        );
        assert_eq!(w, 0xFFFF);
        // High word equal to result: Result branch.
        let mut w = 0u16;
        assert_eq!(
            r616ez_48a8a0(0, 0, 0xFFFE_0000u32 as i32, &mut w),
            R616ez48a8a0Return::Result(-1)
        );
        assert_eq!(w, 0);
        // 16-bit wrapping thumb store: 0xFFFF + 0 - 1 = 0xFFFE.
        let mut w = 0xFFFFu16;
        assert_eq!(
            r616ez_48a8a0(0, 0, 0x0001_FFFFu32 as i32, &mut w),
            R616ez48a8a0Return::SelfPointer
        );
        assert_eq!(w, 0xFFFE);
        assert_eq!(R616EZ_48A8A0_FIXED_SHIFT, 16);
        assert_eq!(R616EZ_48A8A0_W64_OFF, 0x64);
    }

    #[test]
    fn r616ez_52c980_stream_entry_lookup_from_pairfinal() {
        assert_eq!(R616EZ_52C980_DUMP_MAGIC, 0x4D52_5453);
        assert_eq!(R616EZ_52C980_DUMP_COUNT, 21);
        assert_eq!(R616EZ_52C980_DUMP_PTR, 0x0053_6FAD4);
        assert_eq!(R616EZ_52C980_DUMP_ENTRY0, [0x900, 2]);
        assert_eq!(R616EZ_52C980_DUMP_ENTRY1, [1, 0]);
        assert_eq!(R616EZ_52C980_DUMP_ENTRY20, [0x14, 0]);
        assert_eq!(R616EZ_52C980_STRIDE, 296);
        let mut entries = vec![R616ez52c980Entry::default(); 21];
        for (i, e) in entries.iter_mut().enumerate() {
            e.id = i as u32;
        }
        entries[0] = R616ez52c980Entry { id: 0x900, flag: 2 };
        assert_eq!(r616ez_52c980(21, &entries, 0x900), Some(0));
        assert_eq!(r616ez_52c980(21, &entries, 0x100), None);
        assert_eq!(r616ez_52c980(21, &entries, 0), None);
        assert_eq!(r616ez_52c980(21, &entries, 1), None);
        assert_eq!(r616ez_52c980(21, &entries, 0x14), None);
        assert_eq!(r616ez_52c980(21, &entries, 21), None);
        assert_eq!(r616ez_52c980(21, &entries, 0xFFFF), None);
        assert_eq!(r616ez_52c980(0, &entries, 0x900), None);
        assert_eq!(r616ez_52c980(21, &[], 0x900), None);
    }

    #[test]
    fn r616ez_550790_locked_teardown_and_default_object() {
        assert_eq!(R616EZ_550790_DUMP_DEFAULT_HEAD, [0; 7]);
        assert_eq!(
            R616EZ_550790_DUMP_DEFAULT_DWORDS,
            [0, 0, 0, 0, 0, 0x280, 0x1E0, 0, 0, 0]
        );
        assert_eq!(R616EZ_550790_DUMP_ENTER[0], 0x778E_00C0);
        assert_eq!(R616EZ_550790_DUMP_LEAVE[0], 0x778D_E8C0);
        assert_eq!(R616EZ_550790_DUMP_LOCK[0], 0x00B4_0FE0);
        let log = RefCell::new(Vec::<u32>::new());
        let mut def = R616ez550790Slot::default();
        r616ez_550790(
            None,
            &mut def,
            || log.borrow_mut().push(1),
            |_| log.borrow_mut().push(2),
            |_| log.borrow_mut().push(3),
            |_| log.borrow_mut().push(4),
            || log.borrow_mut().push(5),
        );
        assert!(log.borrow().is_empty());
        assert_eq!(def, R616ez550790Slot::default());
        let mut slot = R616ez550790Slot {
            handle: 0xABC,
            field1: 7,
            ptr4: 0xDEF,
            field9: 9,
        };
        r616ez_550790(
            Some(&mut slot),
            &mut def,
            || log.borrow_mut().push(1),
            |s| {
                log.borrow_mut().push(0x1000 + s.handle);
                s.field1 = 0xEE;
            },
            |h| log.borrow_mut().push(0x2000 + h),
            |p| log.borrow_mut().push(0x3000 + p),
            || log.borrow_mut().push(5),
        );
        assert_eq!(*log.borrow(), vec![1, 0x1ABC, 0x2ABC, 0x3DEF, 5]);
        assert_eq!(slot, R616ez550790Slot::default());
        log.borrow_mut().clear();
        let mut slot2 = R616ez550790Slot {
            handle: 0x11,
            field1: 3,
            ptr4: 0,
            field9: 4,
        };
        r616ez_550790(
            Some(&mut slot2),
            &mut def,
            || log.borrow_mut().push(1),
            |s| log.borrow_mut().push(0x1000 + s.handle),
            |h| log.borrow_mut().push(0x2000 + h),
            |_| log.borrow_mut().push(0xDEAD),
            || log.borrow_mut().push(5),
        );
        assert_eq!(*log.borrow(), vec![1, 0x1011, 0x2011, 5]);
        assert_eq!(slot2, R616ez550790Slot::default());
    }
}
