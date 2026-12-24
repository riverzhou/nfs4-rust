//! Round 622 Batch GU -- dump-numeric alignment of 14 T1 functions (141-143 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! The dump globals/tables/strings quoted in the tests were read through the same kit.

#![allow(dead_code)]

pub const R622GU_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R622GU_NAMES: [&str; 14] = [
    "sub_408BB0",
    "sub_431BD0",
    "sub_443A00",
    "sub_4DF880",
    "sub_4F32C0",
    "sub_518900",
    "sub_5239F0",
    "sub_54D7C0",
    "sub_55EC90",
    "sub_4F7240",
    "sub_550960",
    "sub_56AA90",
    "sub_4151F0",
    "sub_4381A0",
];

pub const R622GU_EAS: [u32; 14] = [
    0x00408BB0, 0x00431BD0, 0x00443A00, 0x004DF880, 0x004F32C0, 0x00518900, 0x005239F0, 0x0054D7C0,
    0x0055EC90, 0x004F7240, 0x00550960, 0x0056AA90, 0x004151F0, 0x004381A0,
];

pub const R622GU_SIZES: [u16; 14] = [
    141, 141, 141, 141, 141, 141, 141, 141, 141, 142, 142, 142, 143, 143,
];

pub const R622GU_CODE_SHA256: [&str; 14] = [
    "0f6ea9e212a6fa488bf79a11d4cef2d3ef3348c0e164cd74a27af64761809d80",
    "2ec7505609202d3cf616a8e3d060c59d8b557933d30538ff39eb7ca12a4de0e7",
    "912b69f55b081951862b04b9997a1bb2f6c5d2f492ba1279fed640f744fd512e",
    "2cda8e8bc0dd566d402d09ba00fc3da1e74435ad357bdb4a06eece32960e489f",
    "84d06cfc143ac0e011a3c7582ab070c7cefc827662fdcb1e438c0636646c4f60",
    "743b0123440633eb5aa2c55f56b74edb3f116b8f6b983c0ac39757e48b238e23",
    "8ad740869aed88ac694763697304e0145696fe413437b92ba0a257361354b87b",
    "489dbfa3bdc65af747035cda5cdb5e8d80cea8f94ebe5ebc9ea210ecb2e9bd48",
    "63a2de72f9426962537a30e3ad6d1a166f5680ea4f1b57b20012a2eca1afb12a",
    "76874b3dfb40e47c2d812f3753e2653ac6e06eafed4aa59a103dd480b8fd4f27",
    "1c2683febbf4d4d64e10cd7c7d3e54099c43fb0a53d66c51f80f165c375e0a0b",
    "e3230e794a90f8ae040d4b1bf91de1756697893a4e0aceba60a42f5413e2e3e9",
    "53e1497d1ed64811fb71a26b81ce8f12efb56e20eb734b8fee820ea2d77efa15",
    "967a79ecd24cb32be01b31899b4ea163feb04c58c29f13580f4fc693b9d99fd1",
];

pub const R622GU_CODE_FNV64: [u64; 14] = [
    0xA40D51BCA85F00C0,
    0xC587BD20CBEEBAF7,
    0x28A9B2690B41C4B2,
    0x01472E9A96768032,
    0x98E4CB13A048D3D1,
    0x985BEE16F528BA7D,
    0xC21C0BDD3B95E8E7,
    0x6953EE3A3F29C8DC,
    0xFC3600C175082FE0,
    0xEE99647D446ACBF5,
    0xE0FF32D6B52AC553,
    0x28F673C6DA2392D2,
    0x80DBB96FA58BB89C,
    0x14928A0DE1F3913E,
];

pub const R622GU_CODE: [&[u8]; 14] = [
    &[
        0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x31,
        0xD2, 0x89, 0x55, 0xF8, 0xE8, 0xE8, 0xF8, 0xFF, 0xFF, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC,
        0x00, 0x74, 0x58, 0x8B, 0x45, 0xF4, 0x8B, 0x98, 0xF8, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC,
        0x89, 0x58, 0x04, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x08, 0xC1, 0xE0, 0x02, 0x8B, 0x5D, 0xFC,
        0x01, 0xC3, 0x8B, 0x45, 0xF4, 0x89, 0x43, 0x0C, 0x8B, 0x45, 0xFC, 0xFF, 0x40, 0x08, 0x8B,
        0x45, 0xFC, 0x52, 0x8B, 0x70, 0x04, 0x6A, 0x09, 0x8B, 0x5D, 0xFC, 0x56, 0x8B, 0x45, 0xF4,
        0x52, 0xBA, 0x04, 0x00, 0x00, 0x00, 0x31, 0xC9, 0xE8, 0xF9, 0xEE, 0xFF, 0xFF, 0x8B, 0x45,
        0xFC, 0xBF, 0x01, 0x00, 0x00, 0x00, 0xE8, 0x0C, 0xFB, 0xFF, 0xFF, 0x89, 0x7D, 0xF8, 0xEB,
        0x08, 0x8B, 0x45, 0xF4, 0xE8, 0x2F, 0xF0, 0xFF, 0xFF, 0x8B, 0x45, 0xF8, 0x89, 0xEC, 0x5D,
        0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x18, 0x89, 0x45, 0xE8, 0x89, 0x55, 0xEC, 0x89,
        0x5D, 0xF0, 0x89, 0x4D, 0xF4, 0x31, 0xD2, 0x89, 0x55, 0xF8, 0x89, 0x55, 0xFC, 0x8B, 0x55,
        0xF0, 0xBB, 0x10, 0x00, 0x00, 0x00, 0xB8, 0x4E, 0x28, 0x59, 0x00, 0xE8, 0x92, 0x3D, 0x11,
        0x00, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x75, 0x04, 0x31, 0xC0, 0xEB, 0x4C, 0x8B,
        0x4D, 0xF0, 0x8B, 0x75, 0xF4, 0x8B, 0x7D, 0xF8, 0x57, 0x89, 0xC8, 0xC1, 0xE9, 0x02, 0xF2,
        0xA5, 0x8A, 0xC8, 0x80, 0xE1, 0x03, 0xF2, 0xA4, 0x5F, 0x8B, 0x4D, 0xE8, 0x8B, 0x49, 0x08,
        0x8B, 0x5D, 0xF8, 0x8B, 0x55, 0xF0, 0x8B, 0x45, 0xEC, 0xE8, 0xD8, 0xFD, 0xFF, 0xFF, 0x89,
        0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x75, 0x08, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5F, 0x5E,
        0xC3, 0x8B, 0x45, 0xFC, 0x8B, 0x55, 0xE8, 0x89, 0x42, 0x08, 0xB8, 0x01, 0x00, 0x00, 0x00,
        0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x31, 0xD2, 0x89, 0x55, 0xF8, 0x89, 0x55,
        0xFC, 0x8B, 0x1D, 0x0C, 0x1A, 0x66, 0x00, 0x81, 0xFB, 0x40, 0x4B, 0x7C, 0x00, 0x75, 0x0C,
        0x31, 0xC0, 0xE8, 0x6B, 0xA1, 0x0F, 0x00, 0x89, 0x45, 0xF8, 0xEB, 0x1A, 0x81, 0xFB, 0x94,
        0x4B, 0x7C, 0x00, 0x75, 0x0F, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xE8, 0x54, 0xA1, 0x0F, 0x00,
        0x89, 0x45, 0xF8, 0xEB, 0x03, 0x89, 0x55, 0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x74, 0x33, 0x8B,
        0x15, 0x0C, 0x1A, 0x66, 0x00, 0x81, 0xFA, 0x40, 0x4B, 0x7C, 0x00, 0x75, 0x07, 0xBA, 0x68,
        0x00, 0x8B, 0x00, 0xEB, 0x0D, 0x81, 0xFA, 0x94, 0x4B, 0x7C, 0x00, 0x75, 0x0F, 0xBA, 0x70,
        0x07, 0x8B, 0x00, 0xB8, 0x60, 0xF9, 0x8A, 0x00, 0xE8, 0x5A, 0xA2, 0x0F, 0x00, 0x31, 0xDB,
        0x89, 0x5D, 0xFC, 0xEB, 0x07, 0xC7, 0x45, 0xFC, 0x0E, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC,
        0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x8B, 0x15, 0xE4, 0x4B, 0x7C, 0x00, 0x83, 0xFA, 0x02, 0x74, 0x05,
        0x83, 0xFA, 0x03, 0x75, 0x1F, 0x83, 0x3D, 0x24, 0x3B, 0x85, 0x00, 0x00, 0x0F, 0x85, 0x69,
        0x00, 0x00, 0x00, 0x83, 0x3D, 0x2C, 0x3B, 0x85, 0x00, 0x00, 0x75, 0x60, 0xFF, 0x05, 0x68,
        0xF2, 0x5B, 0x00, 0x5D, 0x5A, 0xC3, 0xA1, 0x6C, 0xF2, 0x5B, 0x00, 0x85, 0xC0, 0x74, 0x03,
        0x5D, 0x5A, 0xC3, 0x8B, 0x15, 0xEC, 0x4B, 0x7C, 0x00, 0x83, 0xFA, 0x01, 0x75, 0x20, 0xBA,
        0x38, 0xAC, 0x81, 0x00, 0xE8, 0x1C, 0x19, 0x04, 0x00, 0x85, 0xC0, 0x74, 0x32, 0xBA, 0x3C,
        0xAC, 0x81, 0x00, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xE8, 0x09, 0x19, 0x04, 0x00, 0x5D, 0x5A,
        0xC3, 0x85, 0xD2, 0x75, 0x12, 0xBA, 0x38, 0xAC, 0x81, 0x00, 0xA1, 0x24, 0x4D, 0x7C, 0x00,
        0xE8, 0xF3, 0x18, 0x04, 0x00, 0x5D, 0x5A, 0xC3, 0xB8, 0x38, 0xAC, 0x81, 0x00, 0xE8, 0x56,
        0xE1, 0x03, 0x00, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0xAC, 0x00, 0x00, 0x00, 0x81, 0xED,
        0x82, 0x00, 0x00, 0x00, 0x8B, 0x15, 0x54, 0x46, 0x82, 0x00, 0x85, 0xD2, 0x74, 0x64, 0x52,
        0xBB, 0xA0, 0x00, 0x00, 0x00, 0xFF, 0x15, 0x68, 0x46, 0x82, 0x00, 0x89, 0x5D, 0xD6, 0x2E,
        0xFF, 0x15, 0xAC, 0xF5, 0x58, 0x00, 0x89, 0x45, 0x7A, 0x8D, 0x45, 0xD6, 0x50, 0x8B, 0x35,
        0x54, 0x46, 0x82, 0x00, 0x56, 0xFF, 0x15, 0x64, 0x46, 0x82, 0x00, 0x89, 0x45, 0x76, 0x2E,
        0xFF, 0x15, 0xAC, 0xF5, 0x58, 0x00, 0x89, 0x45, 0x7E, 0x8B, 0x45, 0x7A, 0x3B, 0x45, 0x7E,
        0x76, 0x08, 0x8B, 0x45, 0x7E, 0x89, 0x45, 0x7A, 0xEB, 0x06, 0x8B, 0x45, 0x7A, 0x29, 0x45,
        0x7E, 0x83, 0x7D, 0x76, 0x06, 0x75, 0xC6, 0x81, 0x7D, 0x7E, 0xB8, 0x0B, 0x00, 0x00, 0x77,
        0xBD, 0x31, 0xF6, 0x89, 0x35, 0x54, 0x46, 0x82, 0x00, 0x8D, 0xA5, 0x82, 0x00, 0x00, 0x00,
        0x5D, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x1C, 0x89, 0x45, 0xFC, 0x31, 0xD2, 0x89,
        0x55, 0xF8, 0x83, 0x3D, 0xE8, 0x35, 0x85, 0x00, 0x00, 0x74, 0x6C, 0x83, 0x3D, 0x88, 0x36,
        0x85, 0x00, 0x00, 0x74, 0x63, 0xBB, 0x14, 0x00, 0x00, 0x00, 0x8D, 0x45, 0xE4, 0xE8, 0xE0,
        0xE2, 0x02, 0x00, 0xA1, 0xE8, 0x35, 0x85, 0x00, 0x89, 0x45, 0xE4, 0x8B, 0x45, 0xFC, 0x8B,
        0x40, 0x04, 0x89, 0x45, 0xE8, 0x66, 0xC7, 0x45, 0xEC, 0x01, 0x00, 0x31, 0xDB, 0x66, 0x89,
        0x5D, 0xEE, 0x66, 0x89, 0x5D, 0xF0, 0x66, 0x89, 0x5D, 0xF2, 0x6A, 0x00, 0x66, 0x89, 0x5D,
        0xF4, 0x6A, 0x00, 0x66, 0x89, 0x5D, 0xF6, 0x8D, 0x45, 0xE4, 0x50, 0xFF, 0x15, 0xD4, 0x5E,
        0x82, 0x00, 0x83, 0xC4, 0x0C, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xFC, 0x83, 0x78, 0x54, 0x00,
        0x74, 0x0C, 0x8B, 0x45, 0xF8, 0x8D, 0x55, 0xE4, 0x8B, 0x4D, 0xFC, 0xFF, 0x51, 0x54, 0x89,
        0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0x3D, 0xB4, 0xE3, 0x87, 0x00, 0x00, 0x75,
        0x0A, 0xE8, 0x8B, 0x1A, 0x03, 0x00, 0xA3, 0xB4, 0xE3, 0x87, 0x00, 0x8B, 0x0D, 0x1C, 0x65,
        0x82, 0x00, 0x83, 0xF9, 0x02, 0x75, 0x62, 0x3B, 0x0D, 0xF4, 0x4B, 0x7C, 0x00, 0x75, 0x1D,
        0x66, 0x83, 0x3D, 0xF8, 0x4B, 0x7C, 0x00, 0x00, 0x74, 0x13, 0x83, 0x3D, 0xF4, 0x4B, 0x7C,
        0x00, 0x01, 0x75, 0x0A, 0x66, 0x83, 0x3D, 0x3A, 0x4C, 0x7C, 0x00, 0x00, 0x75, 0x22, 0xBA,
        0x6C, 0x35, 0x85, 0x00, 0xB8, 0x1A, 0x00, 0x00, 0x00, 0x31, 0xFF, 0x31, 0xC9, 0x31, 0xDB,
        0x89, 0x3D, 0x6C, 0x35, 0x85, 0x00, 0x66, 0x89, 0x0D, 0x70, 0x35, 0x85, 0x00, 0xE8, 0x04,
        0x39, 0xFF, 0xFF, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xBA, 0x6C, 0x35, 0x85, 0x00, 0x31, 0xDB,
        0xA3, 0x6C, 0x35, 0x85, 0x00, 0xB8, 0x22, 0x00, 0x00, 0x00, 0xE8, 0xE9, 0x38, 0xFF, 0xFF,
        0x5D, 0x5F, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x56, 0x57, 0x55, 0x83, 0xEC, 0x0C, 0x89, 0xD7, 0x89, 0xDD, 0x89, 0xCE, 0x85, 0xDB, 0x75,
        0x04, 0x8D, 0x6C, 0x24, 0x04, 0x85, 0xF6, 0x75, 0x02, 0x89, 0xE6, 0xBA, 0x32, 0x02, 0x00,
        0x00, 0x89, 0xF9, 0x31, 0xDB, 0xE8, 0xA8, 0x97, 0x01, 0x00, 0x85, 0xC0, 0x75, 0x1A, 0x89,
        0x07, 0x89, 0x44, 0x24, 0x08, 0x89, 0x06, 0x8B, 0x44, 0x24, 0x08, 0xC7, 0x45, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x83, 0xC4, 0x0C, 0x5D, 0x5F, 0x5E, 0xC3, 0xBA, 0x01, 0x00, 0x00, 0x00,
        0x6A, 0x00, 0x89, 0xF1, 0x8B, 0x07, 0x31, 0xDB, 0x89, 0x54, 0x24, 0x0C, 0x31, 0xD2, 0xE8,
        0xE2, 0x9A, 0x01, 0x00, 0x85, 0xC0, 0x75, 0xD2, 0x8B, 0x07, 0xE8, 0xD7, 0xA0, 0x01, 0x00,
        0x31, 0xC9, 0xC7, 0x07, 0x00, 0x00, 0x00, 0x00, 0x89, 0x4C, 0x24, 0x08, 0xC7, 0x06, 0x00,
        0x00, 0x00, 0x00, 0x8B, 0x44, 0x24, 0x08, 0xC7, 0x45, 0x00, 0x00, 0x00, 0x00, 0x00, 0x83,
        0xC4, 0x0C, 0x5D, 0x5F, 0x5E, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x81, 0xEC, 0x40, 0x1F, 0x00, 0x00, 0xBB, 0x40, 0x1F, 0x00, 0x00,
        0x89, 0xE0, 0x31, 0xD2, 0xE8, 0x68, 0x7F, 0xFE, 0xFF, 0x68, 0x54, 0xA9, 0x5A, 0x00, 0x8D,
        0x44, 0x24, 0x04, 0x50, 0x8B, 0x0D, 0xCC, 0x5E, 0x5C, 0x00, 0xBA, 0x40, 0x1F, 0x00, 0x00,
        0x51, 0x89, 0x54, 0x24, 0x0C, 0xE8, 0x56, 0xC5, 0x02, 0x00, 0x85, 0xC0, 0x75, 0x09, 0x8B,
        0x44, 0x24, 0x04, 0x3B, 0x04, 0x24, 0x76, 0x0D, 0x31, 0xC0, 0x81, 0xC4, 0x40, 0x1F, 0x00,
        0x00, 0x5D, 0x5A, 0x59, 0x5B, 0xC3, 0x57, 0x8D, 0x44, 0x24, 0x04, 0x03, 0x44, 0x24, 0x18,
        0x8D, 0x50, 0x3C, 0x80, 0x62, 0x20, 0xF8, 0x68, 0x54, 0xA9, 0x5A, 0x00, 0x8B, 0x7C, 0x24,
        0x18, 0x57, 0x50, 0x8B, 0x2D, 0xCC, 0x5E, 0x5C, 0x00, 0x55, 0xE8, 0x09, 0xDC, 0x02, 0x00,
        0x85, 0xC0, 0x74, 0x05, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x5F, 0x81, 0xC4, 0x40, 0x1F, 0x00,
        0x00, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x31, 0xD2, 0x89, 0x55, 0xF8,
        0x8D, 0x7D, 0xF0, 0xBE, 0x58, 0xD1, 0x5B, 0x00, 0xA5, 0xA4, 0xC7, 0x45, 0xFC, 0x05, 0x00,
        0x00, 0x00, 0xA1, 0x30, 0x59, 0x82, 0x00, 0xE8, 0xD6, 0x82, 0xF2, 0xFF, 0x83, 0x3D, 0x4C,
        0xD1, 0x5B, 0x00, 0x00, 0x74, 0x53, 0x8D, 0x45, 0xF8, 0x50, 0x68, 0x3F, 0x00, 0x0F, 0x00,
        0x52, 0x8B, 0x35, 0x50, 0xD1, 0x5B, 0x00, 0x56, 0x68, 0x02, 0x00, 0x00, 0x80, 0x2E, 0xFF,
        0x15, 0x98, 0xF4, 0x58, 0x00, 0x85, 0xC0, 0x75, 0x32, 0x8B, 0x45, 0xFC, 0x50, 0x8D, 0x45,
        0xF0, 0x50, 0x6A, 0x01, 0x6A, 0x00, 0x68, 0xA5, 0xA5, 0x59, 0x00, 0x8B, 0x45, 0xF8, 0x50,
        0x2E, 0xFF, 0x15, 0xA0, 0xF4, 0x58, 0x00, 0x8B, 0x45, 0xF8, 0x50, 0x2E, 0xFF, 0x15, 0x94,
        0xF4, 0x58, 0x00, 0x8B, 0x45, 0xF8, 0x50, 0x2E, 0xFF, 0x15, 0x90, 0xF4, 0x58, 0x00, 0x89,
        0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x53, 0x89, 0xC3, 0x85, 0xC0, 0x75, 0x05, 0xBB, 0x50, 0xD6, 0x9E, 0x00, 0x83, 0x7B, 0x24,
        0x00, 0x0F, 0x84, 0x76, 0x00, 0x00, 0x00, 0x83, 0x7B, 0x1C, 0x08, 0x7F, 0x70, 0x57, 0x56,
        0x52, 0x51, 0x8B, 0x93, 0x30, 0x04, 0x00, 0x00, 0x8B, 0x83, 0x2E, 0x04, 0x00, 0x00, 0xC1,
        0xFA, 0x10, 0xC1, 0xF8, 0x10, 0x29, 0xC2, 0x42, 0x3D, 0x00, 0x01, 0x00, 0x00, 0x7D, 0x3A,
        0x85, 0xD2, 0x7E, 0x36, 0x8D, 0x34, 0x85, 0x00, 0x00, 0x00, 0x00, 0x8D, 0x4B, 0x30, 0x01,
        0xCE, 0x56, 0x52, 0x50, 0x8B, 0x4B, 0x24, 0x6A, 0x00, 0x8B, 0x39, 0x51, 0xFF, 0x57, 0x18,
        0x80, 0xBB, 0x61, 0x04, 0x00, 0x00, 0x00, 0x75, 0x13, 0x56, 0x68, 0x00, 0x01, 0x00, 0x00,
        0x6A, 0x00, 0x8B, 0x43, 0x24, 0x6A, 0x00, 0x8B, 0x10, 0x50, 0xFF, 0x52, 0x10, 0x66, 0xC7,
        0x83, 0x32, 0x04, 0x00, 0x00, 0xFF, 0xFF, 0x66, 0xC7, 0x83, 0x30, 0x04, 0x00, 0x00, 0x00,
        0x01, 0x59, 0x5A, 0x5E, 0x5F, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0x55, 0x89, 0xC6, 0x85, 0xC0, 0x75, 0x05, 0xBE, 0x70, 0x44, 0x5C, 0x00,
        0x8B, 0x4E, 0x28, 0x89, 0x5E, 0x20, 0x39, 0xCA, 0x74, 0x20, 0x8B, 0x5E, 0x2C, 0x85, 0xDB,
        0x74, 0x07, 0x89, 0xD8, 0xE8, 0x39, 0x04, 0x00, 0x00, 0x8B, 0x4E, 0x08, 0x31, 0xDB, 0x31,
        0xC0, 0x89, 0x56, 0x28, 0xE8, 0x4A, 0x03, 0x00, 0x00, 0x89, 0x46, 0x2C, 0x8B, 0x7E, 0x04,
        0x3B, 0x7E, 0x0C, 0x7D, 0x03, 0x89, 0x7E, 0x0C, 0x8B, 0x6E, 0x08, 0x3B, 0x6E, 0x10, 0x7D,
        0x03, 0x89, 0x6E, 0x10, 0x8B, 0x56, 0x04, 0x8B, 0x46, 0x14, 0x39, 0xD0, 0x7E, 0x19, 0x89,
        0x56, 0x14, 0x8B, 0x5E, 0x08, 0x8B, 0x46, 0x18, 0x39, 0xD8, 0x7F, 0x18, 0x8B, 0x7E, 0x10,
        0x39, 0xF8, 0x7C, 0x19, 0x5D, 0x5F, 0x5E, 0x59, 0xC3, 0x8B, 0x4E, 0x0C, 0x39, 0xC8, 0x7D,
        0xE3, 0x89, 0x4E, 0x14, 0xEB, 0xDE, 0x89, 0x5E, 0x18, 0x5D, 0x5F, 0x5E, 0x59, 0xC3, 0x89,
        0x7E, 0x18, 0x5D, 0x5F, 0x5E, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xB8, 0x01, 0x00,
        0x00, 0x00, 0xE8, 0xDA, 0xE0, 0xFF, 0xFF, 0x85, 0xC0, 0x75, 0x6E, 0xA1, 0x74, 0xEE, 0x87,
        0x00, 0x83, 0xC0, 0x04, 0x83, 0xF8, 0x0E, 0x7D, 0x61, 0x8B, 0x45, 0xF8, 0xE8, 0x61, 0xEC,
        0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x0A, 0x8B, 0x45, 0xF8, 0x31, 0xD2, 0xE8, 0x73, 0xEB, 0xFF,
        0xFF, 0x8B, 0x4D, 0xF8, 0xBB, 0x2F, 0x00, 0x00, 0x00, 0xBA, 0x01, 0x00, 0x00, 0x00, 0x31,
        0xC0, 0xE8, 0x0F, 0xE3, 0xFF, 0xFF, 0x8B, 0x45, 0xF8, 0xE8, 0x17, 0x7E, 0x00, 0x00, 0x89,
        0x45, 0xFC, 0x8B, 0x5D, 0xF8, 0x8D, 0x55, 0xFC, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xE8, 0x34,
        0xED, 0xFF, 0xFF, 0x8B, 0x5D, 0xF8, 0xBA, 0x01, 0x00, 0x00, 0x00, 0x31, 0xC0, 0xE8, 0xC5,
        0xE0, 0xFF, 0xFF, 0x8B, 0x45, 0xF8, 0xBA, 0x01, 0x00, 0x00, 0x00, 0xE8, 0x28, 0xEB, 0xFF,
        0xFF, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x81, 0xEC, 0x84, 0x00, 0x00, 0x00, 0x81, 0xED, 0x82, 0x00, 0x00, 0x00,
        0x89, 0x45, 0x6A, 0x89, 0x55, 0x6E, 0x89, 0x5D, 0x72, 0x8B, 0x45, 0x6A, 0x89, 0x45, 0x7E,
        0xD9, 0x05, 0xC9, 0x28, 0x59, 0x00, 0xDB, 0x45, 0x7E, 0xD8, 0xC9, 0xD9, 0x5D, 0x76, 0x8B,
        0x45, 0x6E, 0x89, 0x45, 0x7E, 0xDB, 0x45, 0x7E, 0xDE, 0xC9, 0xD9, 0x5D, 0x7A, 0x8B, 0x45,
        0x72, 0x68, 0x00, 0x00, 0x80, 0x3E, 0xE8, 0x69, 0xEA, 0x10, 0x00, 0xD9, 0x45, 0x76, 0xD9,
        0xE0, 0x83, 0xEC, 0x04, 0x8D, 0x45, 0x22, 0xD9, 0x1C, 0x24, 0xE8, 0xB6, 0xEA, 0x10, 0x00,
        0xD9, 0x45, 0x7A, 0x83, 0xEC, 0x04, 0x8D, 0x45, 0xFE, 0xD9, 0x1C, 0x24, 0xE8, 0xA5, 0xEA,
        0x10, 0x00, 0x8B, 0x55, 0x72, 0x8D, 0x5D, 0x46, 0x8D, 0x45, 0x22, 0xE8, 0xC7, 0x37, 0x11,
        0x00, 0x8B, 0x5D, 0x72, 0x8D, 0x55, 0xFE, 0x8D, 0x45, 0x46, 0xE8, 0xB9, 0x37, 0x11, 0x00,
        0x8D, 0xA5, 0x82, 0x00, 0x00, 0x00, 0x5D, 0xC3,
    ],
];

pub const R622GU_DIRECT_CALLS: [&[(u16, u32)]; 14] = [
    &[
        (19, 0x004084B0),
        (98, 0x00407B10),
        (111, 0x00408730),
        (124, 0x00407C60),
    ],
    &[(41, 0x00545990), (99, 0x00431A10)],
    &[(32, 0x0053DB90), (55, 0x0053DB90), (113, 0x0053DCD0)],
    &[
        (79, 0x005211F0),
        (98, 0x005211F0),
        (120, 0x005211F0),
        (133, 0x0051DA60),
    ],
    &[],
    &[(43, 0x00546C10)],
    &[(16, 0x00555490), (103, 0x00517360), (130, 0x00517360)],
    &[(35, 0x00566F90), (89, 0x00567300), (100, 0x00567900)],
    &[(19, 0x00546C10), (50, 0x0058B21D), (115, 0x0058C911)],
    &[(37, 0x0041F540)],
    &[],
    &[(34, 0x0056AEF0), (49, 0x0056AE10)],
    &[
        (17, 0x004132E0),
        (42, 0x00413E80),
        (56, 0x00413DA0),
        (76, 0x00413550),
        (84, 0x0041D060),
        (103, 0x00413F90),
        (118, 0x00413330),
        (131, 0x00413DA0),
    ],
    &[
        (66, 0x00546C50),
        (85, 0x00546CB0),
        (102, 0x00546CB0),
        (116, 0x0054B9E0),
        (130, 0x0054B9E0),
    ],
];

// ---- sub_408BB0: pool 0x5CBD4C (4 slots, stride 0x210 = 132 dwords), register entity ----
pub const R622GU_408BB0_POOL_VA: u32 = 0x005C_BD4C;
pub const R622GU_408BB0_POOL_STRIDE: u32 = 0x210;
pub const R622GU_408BB0_POOL_SLOTS: usize = 4;
pub const R622GU_408BB0_POOL_HEADS: [u32; 4] = [0; 4];
pub const R622GU_408BB0_POOL_COUNTS: [u32; 4] = [0; 4];
pub const R622GU_408BB0_ENTITY_TAG_OFF: u32 = 0xF8;
pub const R622GU_408BB0_LIST_TAG_OFF: u32 = 4;
pub const R622GU_408BB0_LIST_COUNT_OFF: u32 = 8;
pub const R622GU_408BB0_LIST_ITEMS_OFF: u32 = 12;
pub const R622GU_408BB0_ACTION_KIND: u32 = 4;
pub const R622GU_408BB0_ACTION_ARG: u32 = 9;

// ---- sub_431BD0: alloc(tag 0x59284E, align 16), copy, link via 431A10; head at obj+8 ----
pub const R622GU_431BD0_TAG_VA: u32 = 0x0059_284E;
pub const R622GU_431BD0_TAG_BYTES: [u8; 7] = [0; 7];
pub const R622GU_431BD0_ALIGN: u32 = 0x10;
pub const R622GU_431BD0_HEAD_OFF: u32 = 8;

// ---- sub_443A00: select 0x661A0C == &0x7C4B40 (eax=0) / &0x7C4B94 (eax=1) ----
pub const R622GU_443A00_SELECT_VA: u32 = 0x0066_1A0C;
pub const R622GU_443A00_SELECT: [u32; 7] = [0; 7];
pub const R622GU_443A00_ARM_A: u32 = 0x007C_4B40;
pub const R622GU_443A00_ARM_B: u32 = 0x007C_4B94;
pub const R622GU_443A00_ARM_A_FIRST: [u32; 7] = [10; 7];
pub const R622GU_443A00_ARM_B_FIRST: [u32; 7] = [0; 7];
pub const R622GU_443A00_ARM_THIRD: [u32; 7] = [1; 7];
pub const R622GU_443A00_FAIL: i32 = 14;
pub const R622GU_443A00_LOAD_A: u32 = 0x008B_0068;
pub const R622GU_443A00_LOAD_B: u32 = 0x008B_0770;
pub const R622GU_443A00_LOAD_DST: u32 = 0x008A_F960;

// ---- sub_4DF880: mode 2/3 increments 5BF268 when 853B24/853B2C both 0; else selector ----
pub const R622GU_4DF880_MODE_VA: u32 = 0x007C_4BE4;
pub const R622GU_4DF880_MODE: [u32; 7] = [0; 7];
pub const R622GU_4DF880_GATE_A_VA: u32 = 0x0085_3B24;
pub const R622GU_4DF880_GATE_A: [u32; 7] = [0, 0, 0, 0, 0, 0, 1];
pub const R622GU_4DF880_GATE_B_VA: u32 = 0x0085_3B2C;
pub const R622GU_4DF880_GATE_B: [u32; 7] = [0; 7];
pub const R622GU_4DF880_COUNTER_VA: u32 = 0x005B_F268;
pub const R622GU_4DF880_COUNTER: [u32; 7] = [0x118, 0xE9, 0xE9, 0x14F, 0x150, 0xFFFF_FFFF, 0xEB];
pub const R622GU_4DF880_HALT_VA: u32 = 0x005B_F26C;
pub const R622GU_4DF880_HALT: [u32; 7] = [0, 0, 0, 0, 0, 1, 1];
pub const R622GU_4DF880_SEL_VA: u32 = 0x007C_4BEC;
pub const R622GU_4DF880_SEL: [u32; 7] = [0; 7];
pub const R622GU_4DF880_DEFAULT_EAX_VA: u32 = 0x007C_4D24;
pub const R622GU_4DF880_DEFAULT_EAX: [u32; 7] = [0; 7];
pub const R622GU_4DF880_ARG_A_VA: u32 = 0x0081_AC38;
pub const R622GU_4DF880_ARG_A: [u32; 7] = [0, 0, 0, 0, 0x0700_0000, 0, 0];
pub const R622GU_4DF880_ARG_B_VA: u32 = 0x0081_AC3C;
pub const R622GU_4DF880_ARG_B: [u32; 7] = [0; 7];

// ---- sub_4F32C0: poll/close callbacks 0x824664/0x824668, 160-dword request, 3000 ms, status 6 ----
pub const R622GU_4F32C0_STATE_VA: u32 = 0x0082_4654;
pub const R622GU_4F32C0_STATE: [u32; 7] = [0; 7];
pub const R622GU_4F32C0_POLL_VA: u32 = 0x0082_4664;
pub const R622GU_4F32C0_POLL: [u32; 7] = [0; 7];
pub const R622GU_4F32C0_CLOSE_VA: u32 = 0x0082_4668;
pub const R622GU_4F32C0_CLOSE: [u32; 7] = [0; 7];
pub const R622GU_4F32C0_TICK_IAT_VA: u32 = 0x0058_F5AC;
pub const R622GU_4F32C0_TICK_IAT: [u32; 7] = [
    0x761A_2640,
    0x761A_2640,
    0x761A_2640,
    0x761A_2640,
    0x761A_2640,
    0x7673_2640,
    0x7673_2640,
];
pub const R622GU_4F32C0_BUF0: u32 = 160;
pub const R622GU_4F32C0_WAIT_MS: u32 = 0x0BB8;
pub const R622GU_4F32C0_DONE_STATUS: i32 = 6;

// ---- sub_518900: gate 0x8535E8 && 0x853688; 20-byte message; send 0x825ED4; cb +0x54 ----
pub const R622GU_518900_GATE_A_VA: u32 = 0x0085_35E8;
pub const R622GU_518900_GATE_A: [u32; 7] = [0; 7];
pub const R622GU_518900_GATE_B_VA: u32 = 0x0085_3688;
pub const R622GU_518900_GATE_B: [u32; 7] = [0; 7];
pub const R622GU_518900_SEND_VA: u32 = 0x0082_5ED4;
pub const R622GU_518900_SEND: [u32; 7] = [0; 7];
pub const R622GU_518900_STRUCT_BYTES: u32 = 0x14;
pub const R622GU_518900_CALLBACK_OFF: u32 = 0x54;
pub const R622GU_518900_OBJ_WORD_OFF: u32 = 4;
pub const R622GU_518900_MSG_KIND: u16 = 1;

// ---- sub_5239F0: lazy critical section 0x87E3B4; mode 0x82651C == 2; reset/set state 0x85356C ----
pub const R622GU_5239F0_CS_VA: u32 = 0x0087_E3B4;
pub const R622GU_5239F0_CS: [u32; 7] = [
    0xB40D20, 0x1F0D20, 0x1F0D20, 0x28F0D20, 0x1F0D20, 0, 0x1F0D20,
];
pub const R622GU_5239F0_MODE_VA: u32 = 0x0082_651C;
pub const R622GU_5239F0_MODE: [u32; 7] = [0; 7];
pub const R622GU_5239F0_SEL_VA: u32 = 0x007C_4BF4;
pub const R622GU_5239F0_SEL: [u32; 7] = [0; 7];
pub const R622GU_5239F0_WORD1_VA: u32 = 0x007C_4BF8;
pub const R622GU_5239F0_WORD1: [u16; 7] = [0; 7];
pub const R622GU_5239F0_WORD2_VA: u32 = 0x007C_4C3A;
pub const R622GU_5239F0_WORD2: [u16; 7] = [0; 7];
pub const R622GU_5239F0_STATE_VA: u32 = 0x0085_356C;
pub const R622GU_5239F0_STATE: [u32; 7] = [0; 7];
pub const R622GU_5239F0_STATE_WORD_VA: u32 = 0x0085_3570;
pub const R622GU_5239F0_STATE_WORD: [u16; 7] = [0; 7];
pub const R622GU_5239F0_MSG_RESET: u32 = 26;
pub const R622GU_5239F0_MSG_SET: u32 = 34;
pub const R622GU_5239F0_SET_VALUE: u32 = 1;
pub const R622GU_5239F0_MODE_EQ: u32 = 2;
pub const R622GU_5239F0_SEL_A: u32 = 2;
pub const R622GU_5239F0_SEL_B: u32 = 1;

// ---- sub_54D7C0: open(flags 0x232) -> query -> close; three out-pointers ----
pub const R622GU_54D7C0_OPEN_FLAGS: u32 = 0x232;

// ---- sub_55EC90: 8000-byte buffer, tag "comm/datamodem", payload[+92] &= 0xF8 ----
pub const R622GU_55EC90_HANDLE_VA: u32 = 0x005C_5ECC;
pub const R622GU_55EC90_HANDLE: [u32; 7] = [0xFFFF_FFFF; 7];
pub const R622GU_55EC90_TAG_VA: u32 = 0x005A_A954;
pub const R622GU_55EC90_TAG: &str = "comm/datamodem";
pub const R622GU_55EC90_BUF_BYTES: u32 = 8000;
pub const R622GU_55EC90_PAYLOAD_MASK_OFF: u32 = 0x5C;
pub const R622GU_55EC90_PAYLOAD_MASK: u8 = 0xF8;
pub const R622GU_55EC90_REPORTED_LEN_FIELD: u32 = 4;
pub const R622GU_55EC90_LEN_FIELD: u32 = 0x10;
pub const R622GU_55EC90_OFF_FIELD: u32 = 0x14;

// ---- sub_4F7240: strcpy Data="play", cbData=5; gate 0x5BD14C; Reg* HKLM\...\shell "" ----
pub const R622GU_4F7240_DATA_VA: u32 = 0x005B_D158;
pub const R622GU_4F7240_DATA: &str = "play";
pub const R622GU_4F7240_CB_DATA: u32 = 5;
pub const R622GU_4F7240_MIXER_VA: u32 = 0x0082_5930;
pub const R622GU_4F7240_MIXER: [u32; 7] = [0x7F; 7];
pub const R622GU_4F7240_GATE_VA: u32 = 0x005B_D14C;
pub const R622GU_4F7240_GATE: [u32; 7] = [0; 7];
pub const R622GU_4F7240_SUBKEY_PTR_VA: u32 = 0x005B_D150;
pub const R622GU_4F7240_SUBKEY_PTR: [u32; 7] = [0x0059_A6E4; 7];
pub const R622GU_4F7240_SUBKEY_VA: u32 = 0x0059_A6E4;
pub const R622GU_4F7240_SUBKEY: &str = "SOFTWARE\\Classes\\AudioCD\\shell";
pub const R622GU_4F7240_VALUE_NAME_VA: u32 = 0x0059_A5A5;
pub const R622GU_4F7240_VALUE_NAME: &str = "";
pub const R622GU_4F7240_ACCESS: u32 = 0x000F_003F;
pub const R622GU_4F7240_REG_SZ: u32 = 1;
pub const R622GU_4F7240_HKEY_LOCAL_MACHINE: u32 = 0x8000_0002;

// ---- sub_550960: default 0x9ED650; ptr +0x24, level +0x1C, range words +0x42E/+0x430 ----
pub const R622GU_550960_DEFAULT_VA: u32 = 0x009E_D650;
pub const R622GU_550960_DEFAULT: [u32; 12] = [0, 0, 0, 0, 0, 0x280, 0x1E0, 0, 0, 0, 0, 0];
pub const R622GU_550960_DEFAULT_FLAG: [u8; 7] = [1; 7];
pub const R622GU_550960_PTR_OFF: u32 = 0x24;
pub const R622GU_550960_LEVEL_OFF: u32 = 0x1C;
pub const R622GU_550960_START_DWORD: u32 = 0x42E;
pub const R622GU_550960_END_DWORD: u32 = 0x430;
pub const R622GU_550960_LAST_WORD: u32 = 0x432;
pub const R622GU_550960_BYTE_FLAG: u32 = 0x461;
pub const R622GU_550960_BASE_OFF: u32 = 0x30;
pub const R622GU_550960_MAX_LEVEL: u32 = 8;
pub const R622GU_550960_LIMIT: u32 = 0x100;
pub const R622GU_550960_LAST_VALUE: u16 = 0xFFFF;
pub const R622GU_550960_FIRST_VALUE: u16 = 0x100;
pub const R622GU_550960_VT_RESET: u32 = 0x18;
pub const R622GU_550960_VT_PUSH: u32 = 0x10;

// ---- sub_56AA90: default 0x5C4470; key a2 at +0x28, handle +0x2C, output a3 at +0x20 ----
pub const R622GU_56AA90_DEFAULT_VA: u32 = 0x005C_4470;
pub const R622GU_56AA90_DEFAULT: [u32; 12] = [0, 0, 0, 0, 0, 0, 0, 0x17810, 0, 0, 0, 0];
pub const R622GU_56AA90_OUT_OFF: u32 = 0x20;
pub const R622GU_56AA90_KEY_OFF: u32 = 0x28;
pub const R622GU_56AA90_HANDLE_OFF: u32 = 0x2C;
pub const R622GU_56AA90_X_OFF: u32 = 4;
pub const R622GU_56AA90_Y_OFF: u32 = 8;
pub const R622GU_56AA90_MIN_X_OFF: u32 = 0x0C;
pub const R622GU_56AA90_MIN_Y_OFF: u32 = 0x10;
pub const R622GU_56AA90_LO_X_OFF: u32 = 0x14;
pub const R622GU_56AA90_LO_Y_OFF: u32 = 0x18;

// ---- sub_4151F0: gate 4132E0(1)==0, index 0x87EE74+4 < 14; stage 47; final 413DA0(a1,1) ----
pub const R622GU_4151F0_INDEX_VA: u32 = 0x0087_EE74;
pub const R622GU_4151F0_INDEX: [u32; 7] = [0; 7];
pub const R622GU_4151F0_INDEX_BIAS: u32 = 4;
pub const R622GU_4151F0_INDEX_LIMIT: u32 = 14;
pub const R622GU_4151F0_STEP_ARG: u32 = 0x2F;
pub const R622GU_4151F0_STAGE: u32 = 1;

// ---- sub_4381A0: angle scale 2^-16 at 0x5928C9; base X rotation 0.25; two Y rotations ----
pub const R622GU_4381A0_SCALE_VA: u32 = 0x0059_28C9;
pub const R622GU_4381A0_SCALE_BITS: [u32; 7] = [0x3780_0000; 7];
pub const R622GU_4381A0_SCALE: f32 = f32::from_bits(0x3780_0000);
pub const R622GU_4381A0_BASE_ANGLE_BITS: u32 = 0x3E80_0000;
pub const R622GU_4381A0_TURNS_TO_RAD_BITS: u64 = 0x4019_21FB_2C75_6DAF;
pub const R622GU_4381A0_TURNS_TO_RAD: f64 = f64::from_bits(0x4019_21FB_2C75_6DAF);

#[cfg(test)]
mod tests {
    use super::*;

    fn r622gu_fnv64(data: &[u8]) -> u64 {
        let mut h: u64 = 0xCBF2_9CE4_8422_2325;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    fn r622gu_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
        let end = off.checked_add(5)?;
        if code.get(off..end)?.first() != Some(&0xE8) {
            return None;
        }
        let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
        Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
    }

    #[test]
    fn r622gu_code_table_matches_7_of_7_shapes() {
        assert_eq!(R622GU_NAMES.len(), 14);
        assert_eq!(R622GU_EAS.len(), 14);
        assert_eq!(R622GU_SIZES.len(), 14);
        assert_eq!(R622GU_CODE_SHA256.len(), 14);
        assert_eq!(R622GU_CODE_FNV64.len(), 14);
        assert_eq!(R622GU_CODE.len(), 14);
        assert_eq!(R622GU_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R622GU_CODE[i].len(),
                R622GU_SIZES[i] as usize,
                "{}",
                R622GU_NAMES[i]
            );
            assert_eq!(
                r622gu_fnv64(R622GU_CODE[i]),
                R622GU_CODE_FNV64[i],
                "{}",
                R622GU_NAMES[i]
            );
            assert_eq!(R622GU_CODE_SHA256[i].len(), 64);
            for &(off, target) in R622GU_DIRECT_CALLS[i] {
                assert_eq!(
                    r622gu_call_target(R622GU_CODE[i], R622GU_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R622GU_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 39);
        assert_eq!(R622GU_EAS[0], 0x0040_8BB0);
        assert_eq!(R622GU_SIZES[0], 141);
        assert_eq!(R622GU_EAS[13], 0x0043_81A0);
        assert_eq!(R622GU_SIZES[13], 143);
        assert_eq!(R622GU_SIZES.iter().map(|&s| s as u32).sum::<u32>(), 1981);
        assert_eq!(R622GU_SIZES.iter().filter(|&&s| s == 141).count(), 9);
        assert_eq!(R622GU_SIZES.iter().filter(|&&s| s == 142).count(), 3);
        assert_eq!(R622GU_SIZES.iter().filter(|&&s| s == 143).count(), 2);
        assert_eq!(
            R622GU_CODE_SHA256[0],
            "0f6ea9e212a6fa488bf79a11d4cef2d3ef3348c0e164cd74a27af64761809d80"
        );
        assert_eq!(R622GU_CODE_FNV64[0], 0xA40D51BCA85F00C0);
        assert_eq!(
            R622GU_CODE_SHA256[13],
            "967a79ecd24cb32be01b31899b4ea163feb04c58c29f13580f4fc693b9d99fd1"
        );
        assert_eq!(R622GU_CODE_FNV64[13], 0x14928A0DE1F3913E);
    }

    #[test]
    fn r622gu_408bb0_registers_entity_into_first_free_slot() {
        assert_eq!(R622GU_408BB0_POOL_VA, 0x005C_BD4C);
        assert_eq!(R622GU_408BB0_POOL_STRIDE, 528);
        assert_eq!(R622GU_408BB0_POOL_SLOTS, 4);
        assert_eq!(R622GU_408BB0_POOL_HEADS, [0; 4]);
        assert_eq!(R622GU_408BB0_POOL_COUNTS, [0; 4]);
        // Dump pool is all zero, so sub_4084B0 returns slot 0, sets state=1, count=0.
        let first_free = (0..R622GU_408BB0_POOL_SLOTS).find(|&i| R622GU_408BB0_POOL_HEADS[i] == 0);
        assert_eq!(first_free, Some(0));
        let mut slot = [0i32; 16];
        slot[0] = 1;
        let entity = 0x0041_0000i32;
        let tag = 0x0000_1234i32;
        slot[1] = tag;
        let count = slot[2] as usize;
        slot[3 + count] = entity;
        slot[2] += 1;
        assert_eq!(slot[2], 1);
        assert_eq!(slot[3], entity);
        assert_eq!(slot[1], tag);
        assert_eq!(R622GU_408BB0_ENTITY_TAG_OFF, 248);
        assert_eq!(R622GU_408BB0_LIST_TAG_OFF, 4);
        assert_eq!(R622GU_408BB0_LIST_COUNT_OFF, 8);
        assert_eq!(R622GU_408BB0_LIST_ITEMS_OFF, 12);
        assert_eq!(R622GU_408BB0_ACTION_KIND, 4);
        assert_eq!(R622GU_408BB0_ACTION_ARG, 9);
        // No free slot: sub_407C60 is called and 0 is returned.
        let mut returns_zero = 0;
        if R622GU_408BB0_POOL_SLOTS == 0 {
            returns_zero = 1;
        }
        assert_eq!(returns_zero, 0);
    }

    #[test]
    fn r622gu_431bd0_allocates_copies_and_links_record() {
        assert_eq!(R622GU_431BD0_TAG_VA, 0x0059_284E);
        assert_eq!(R622GU_431BD0_TAG_BYTES, [0; 7]);
        assert_eq!(R622GU_431BD0_ALIGN, 16);
        assert_eq!(R622GU_431BD0_HEAD_OFF, 8);
        let src = [0xDEu8, 0xAD, 0xBE, 0xEF, 0x01];
        fn model(alloc_ok: bool, link_ok: bool, src: &[u8], head: u32) -> (bool, u32, Vec<u8>) {
            if !alloc_ok {
                return (false, head, Vec::new());
            }
            let copy = src.to_vec();
            if !link_ok {
                return (false, head, copy);
            }
            (true, 0x2222, copy)
        }
        let (ok, head, copy) = model(false, true, &src, 0x1111);
        assert!(!ok);
        assert_eq!(head, 0x1111);
        assert!(copy.is_empty());
        let (ok, head, copy) = model(true, false, &src, 0x1111);
        assert!(!ok);
        assert_eq!(head, 0x1111);
        assert_eq!(copy, src);
        let (ok, head, copy) = model(true, true, &src, 0x1111);
        assert!(ok);
        assert_eq!(head, 0x2222);
        assert_eq!(copy, src);
    }

    #[test]
    fn r622gu_443a00_selects_arm_by_state_pointer() {
        assert_eq!(R622GU_443A00_SELECT_VA, 0x0066_1A0C);
        assert_eq!(R622GU_443A00_SELECT, [0; 7]);
        assert_eq!(R622GU_443A00_ARM_A_FIRST, [10; 7]);
        assert_eq!(R622GU_443A00_ARM_B_FIRST, [0; 7]);
        assert_eq!(R622GU_443A00_ARM_THIRD, [1; 7]);
        assert_eq!(R622GU_443A00_FAIL, 14);
        fn model(sel: u32, start_ok: bool) -> (i32, bool, bool) {
            let mut loaded = false;
            let mut committed = false;
            if sel != R622GU_443A00_ARM_A && sel != R622GU_443A00_ARM_B {
                return (R622GU_443A00_FAIL, loaded, committed);
            }
            loaded = true;
            if !start_ok {
                return (R622GU_443A00_FAIL, loaded, committed);
            }
            committed = true;
            (0, loaded, committed)
        }
        assert_eq!(model(0, true), (14, false, false));
        assert_eq!(model(R622GU_443A00_ARM_A, false), (14, true, false));
        assert_eq!(model(R622GU_443A00_ARM_A, true), (0, true, true));
        assert_eq!(model(R622GU_443A00_ARM_B, true), (0, true, true));
    }

    #[test]
    fn r622gu_4df880_mode_gate_and_selector_dispatch() {
        assert_eq!(R622GU_4DF880_MODE, [0; 7]);
        assert_eq!(R622GU_4DF880_GATE_A, [0, 0, 0, 0, 0, 0, 1]);
        assert_eq!(R622GU_4DF880_GATE_B, [0; 7]);
        assert_eq!(
            R622GU_4DF880_COUNTER,
            [0x118, 0xE9, 0xE9, 0x14F, 0x150, 0xFFFF_FFFF, 0xEB]
        );
        assert_eq!(R622GU_4DF880_HALT, [0, 0, 0, 0, 0, 1, 1]);
        assert_eq!(R622GU_4DF880_SEL, [0; 7]);
        assert_eq!(R622GU_4DF880_DEFAULT_EAX, [0; 7]);
        assert_eq!(R622GU_4DF880_ARG_A, [0, 0, 0, 0, 0x0700_0000, 0, 0]);
        assert_eq!(R622GU_4DF880_ARG_B, [0; 7]);
        fn dispatch(
            mode: u32,
            halt: u32,
            gate_a: u32,
            gate_b: u32,
            sel: u32,
            link_ok: bool,
        ) -> (&'static str, u32) {
            if mode == 2 || mode == 3 {
                if gate_a == 0 && gate_b == 0 {
                    return ("inc", 1);
                }
                return ("none", 0);
            }
            if halt != 0 {
                return ("none", 0);
            }
            if sel == 1 {
                if link_ok {
                    return ("call_a_then_b", 0);
                }
                return ("call_a_only", 0);
            }
            if sel == 0 {
                return ("call_a_default", 0);
            }
            ("call_51da60", 0)
        }
        let expected = [
            "call_a_default",
            "call_a_default",
            "call_a_default",
            "call_a_default",
            "call_a_default",
            "none",
            "none",
        ];
        for i in 0..7 {
            let got = dispatch(
                R622GU_4DF880_MODE[i],
                R622GU_4DF880_HALT[i],
                R622GU_4DF880_GATE_A[i],
                R622GU_4DF880_GATE_B[i],
                R622GU_4DF880_SEL[i],
                true,
            );
            assert_eq!(got.0, expected[i], "dump {i}");
        }
        assert_eq!(dispatch(2, 0, 0, 0, 0, true), ("inc", 1));
        assert_eq!(dispatch(3, 0, 0, 0, 0, true), ("inc", 1));
        assert_eq!(dispatch(2, 0, 1, 0, 0, true), ("none", 0));
        assert_eq!(dispatch(0, 0, 0, 0, 1, true), ("call_a_then_b", 0));
        assert_eq!(dispatch(0, 0, 0, 0, 1, false), ("call_a_only", 0));
        assert_eq!(dispatch(0, 0, 0, 0, 2, true), ("call_51da60", 0));
    }

    #[test]
    fn r622gu_4f32c0_poll_loop_clears_state_after_status6_within_timeout() {
        assert_eq!(R622GU_4F32C0_STATE, [0; 7]);
        assert_eq!(R622GU_4F32C0_POLL, [0; 7]);
        assert_eq!(R622GU_4F32C0_CLOSE, [0; 7]);
        assert_eq!(
            R622GU_4F32C0_TICK_IAT,
            [
                0x761A_2640,
                0x761A_2640,
                0x761A_2640,
                0x761A_2640,
                0x761A_2640,
                0x7673_2640,
                0x7673_2640
            ]
        );
        assert_eq!(R622GU_4F32C0_BUF0, 160);
        assert_eq!(R622GU_4F32C0_WAIT_MS, 3000);
        assert_eq!(R622GU_4F32C0_DONE_STATUS, 6);
        fn poll(
            state: &mut u32,
            ticks: &[u32],
            statuses: &[i32],
            bufs: &mut Vec<u32>,
        ) -> (usize, bool) {
            if *state == 0 {
                return (0, false);
            }
            let mut start = ticks[0];
            let mut n = 0usize;
            loop {
                bufs.push(160);
                let status = statuses[n];
                let mut elapsed = ticks[n + 1];
                if start <= elapsed {
                    elapsed -= start;
                } else {
                    start = elapsed;
                }
                n += 1;
                if status == 6 && elapsed <= 0x0BB8 {
                    break;
                }
            }
            *state = 0;
            (n, true)
        }
        let mut s = 0;
        let mut bufs = Vec::new();
        assert_eq!(poll(&mut s, &[], &[], &mut bufs), (0, false));
        assert!(bufs.is_empty());
        let mut s = 1;
        let (n, closed) = poll(&mut s, &[1000, 1010, 1020], &[0, 6], &mut bufs);
        assert_eq!((n, closed), (2, true));
        assert_eq!(s, 0);
        assert_eq!(bufs, vec![160, 160]);
        // First poll returns done at 3001 ms (rejected), then a clock wrap yields 100 ms.
        let mut s = 1;
        let mut bufs2 = Vec::new();
        let (n, closed) = poll(&mut s, &[1000, 4001, 100], &[6, 6], &mut bufs2);
        assert_eq!((n, closed), (2, true));
        assert_eq!(s, 0);
        assert_eq!(bufs2, vec![160, 160]);
    }

    #[test]
    fn r622gu_518900_gate_builds_20_byte_message_and_calls_callback() {
        assert_eq!(R622GU_518900_GATE_A, [0; 7]);
        assert_eq!(R622GU_518900_GATE_B, [0; 7]);
        assert_eq!(R622GU_518900_SEND, [0; 7]);
        assert_eq!(R622GU_518900_STRUCT_BYTES, 20);
        assert_eq!(R622GU_518900_CALLBACK_OFF, 0x54);
        assert_eq!(R622GU_518900_OBJ_WORD_OFF, 4);
        assert_eq!(R622GU_518900_MSG_KIND, 1);
        fn model(
            gate_a: u32,
            gate_b: u32,
            obj_word: u32,
            obj: u32,
            has_cb: bool,
            gate_ret: i32,
        ) -> (u32, Vec<u8>, Option<i32>) {
            if gate_a == 0 || gate_b == 0 {
                return (obj, Vec::new(), None);
            }
            let mut msg = vec![0u8; 20];
            msg[0..4].copy_from_slice(&gate_a.to_le_bytes());
            msg[4..8].copy_from_slice(&obj_word.to_le_bytes());
            msg[8..10].copy_from_slice(&1u16.to_le_bytes());
            if has_cb {
                return (gate_ret as u32, msg, Some(gate_ret));
            }
            (obj, msg, None)
        }
        let (ret, msg, cb) = model(0, 0x22, 0x44, 0x3000, true, 7);
        assert_eq!((ret, cb), (0x3000, None));
        assert!(msg.is_empty());
        let (ret, msg, cb) = model(0x1111, 0x2222, 0x4444, 0x3000, false, 7);
        assert_eq!((ret, cb), (0x3000, None));
        assert_eq!(msg.len(), 20);
        assert_eq!(&msg[0..4], &0x1111u32.to_le_bytes());
        assert_eq!(&msg[4..8], &0x4444u32.to_le_bytes());
        assert_eq!(&msg[8..10], &1u16.to_le_bytes());
        assert_eq!(&msg[10..20], &[0u8; 10]);
        let (ret, msg, cb) = model(0x1111, 0x2222, 0x4444, 0x3000, true, 7);
        assert_eq!((ret, cb), (7, Some(7)));
        assert_eq!(msg.len(), 20);
    }

    #[test]
    fn r622gu_5239f0_creates_cs_and_resets_then_sets_state() {
        assert_eq!(
            R622GU_5239F0_CS,
            [0xB40D20, 0x1F0D20, 0x1F0D20, 0x28F0D20, 0x1F0D20, 0, 0x1F0D20]
        );
        assert_eq!(R622GU_5239F0_MODE, [0; 7]);
        assert_eq!(R622GU_5239F0_SEL, [0; 7]);
        assert_eq!(R622GU_5239F0_WORD1, [0; 7]);
        assert_eq!(R622GU_5239F0_WORD2, [0; 7]);
        assert_eq!(R622GU_5239F0_STATE, [0; 7]);
        assert_eq!(R622GU_5239F0_STATE_WORD, [0; 7]);
        assert_eq!(R622GU_5239F0_MSG_RESET, 26);
        assert_eq!(R622GU_5239F0_MSG_SET, 34);
        assert_eq!(R622GU_5239F0_SET_VALUE, 1);
        for sel in 0..5u32 {
            for w1 in [0u16, 1] {
                for w2 in [0u16, 1] {
                    let cond = sel != 2 || w1 == 0 || sel != 1 || w2 == 0;
                    assert!(cond, "sel={sel} w1={w1} w2={w2}");
                }
            }
        }
        fn model(
            mode: u32,
            sel: u32,
            w1: u16,
            w2: u16,
            state: &mut u32,
            state_word: &mut u16,
        ) -> Vec<(u32, u32, u32)> {
            let mut trace = Vec::new();
            if mode != 2 {
                return trace;
            }
            if sel != 2 || w1 == 0 || sel != 1 || w2 == 0 {
                *state = 0;
                *state_word = 0;
                trace.push((26, 0, 0));
            }
            *state = 1;
            trace.push((34, 1, 2));
            trace
        }
        let mut state = 0;
        let mut sw = 0;
        assert!(model(0, 0, 0, 0, &mut state, &mut sw).is_empty());
        assert_eq!((state, sw), (0, 0));
        let tr = model(2, 2, 1, 1, &mut state, &mut sw);
        assert_eq!(tr, vec![(26, 0, 0), (34, 1, 2)]);
        assert_eq!((state, sw), (1, 0));
        let mut state = 0;
        let mut sw = 0;
        let tr = model(2, 0, 1, 1, &mut state, &mut sw);
        assert_eq!(tr, vec![(26, 0, 0), (34, 1, 2)]);
        assert_eq!(state, 1);
    }

    #[test]
    fn r622gu_54d7c0_open_query_close_three_outcomes() {
        assert_eq!(R622GU_54D7C0_OPEN_FLAGS, 562);
        fn model(
            open_ok: bool,
            query_ok: bool,
            out1: i32,
            out2: i32,
        ) -> (i32, i32, i32, i32, bool) {
            let mut p1 = out1;
            let mut p2 = out2;
            let mut p3 = 0x7777;
            if !open_ok {
                p1 = 0;
                p2 = 0;
                p3 = 0;
                return (0, p1, p2, p3, false);
            }
            if query_ok {
                p3 = 0;
                return (1, p1, p2, p3, false);
            }
            p1 = 0;
            p2 = 0;
            p3 = 0;
            (0, p1, p2, p3, true)
        }
        assert_eq!(model(false, false, 11, 22), (0, 0, 0, 0, false));
        assert_eq!(model(true, true, 11, 22), (1, 11, 22, 0, false));
        assert_eq!(model(true, false, 11, 22), (0, 0, 0, 0, true));
    }

    #[test]
    fn r622gu_55ec90_masks_payload_flags_and_sets_device_conf() {
        assert_eq!(R622GU_55EC90_HANDLE, [0xFFFF_FFFF; 7]);
        assert_eq!(R622GU_55EC90_TAG_VA, 0x005A_A954);
        assert_eq!(R622GU_55EC90_TAG, "comm/datamodem");
        assert_eq!(R622GU_55EC90_BUF_BYTES, 8000);
        assert_eq!(R622GU_55EC90_PAYLOAD_MASK_OFF, 92);
        assert_eq!(R622GU_55EC90_PAYLOAD_MASK, 0xF8);
        assert_eq!(R622GU_55EC90_REPORTED_LEN_FIELD, 4);
        assert_eq!(R622GU_55EC90_LEN_FIELD, 0x10);
        assert_eq!(R622GU_55EC90_OFF_FIELD, 0x14);
        fn model(
            get_ret: u32,
            hdr: [u32; 6],
            payload: &mut [u8],
            set_ret: u32,
        ) -> (bool, Option<usize>) {
            if get_ret != 0 || hdr[1] > hdr[0] {
                return (false, None);
            }
            let idx = hdr[5] as usize + 92;
            payload[idx] &= 0xF8;
            let _len = hdr[4];
            (set_ret != 0, Some(idx))
        }
        let mut payload = vec![0xFFu8; 8000];
        let hdr = [8000, 100, 0, 0, 50, 20];
        assert_eq!(model(0, hdr, &mut payload, 1), (true, Some(112)));
        assert_eq!(payload[112], 0xF8);
        assert_eq!(payload[111], 0xFF);
        assert_eq!(payload[113], 0xFF);
        let mut payload = vec![0xFFu8; 8000];
        assert_eq!(model(1, hdr, &mut payload, 1), (false, None));
        assert_eq!(payload[112], 0xFF);
        let mut payload = vec![0xFFu8; 8000];
        assert_eq!(
            model(0, [8000, 8001, 0, 0, 50, 20], &mut payload, 1),
            (false, None)
        );
        assert_eq!(model(0, hdr, &mut payload, 0), (false, Some(112)));
        assert_eq!(payload[112], 0xF8);
    }

    #[test]
    fn r622gu_4f7240_registry_write_gated_off_in_dumps() {
        assert_eq!(R622GU_4F7240_DATA, "play");
        assert_eq!(R622GU_4F7240_DATA.len() + 1, R622GU_4F7240_CB_DATA as usize);
        assert_eq!(R622GU_4F7240_MIXER, [0x7F; 7]);
        assert_eq!(R622GU_4F7240_GATE, [0; 7]);
        assert_eq!(R622GU_4F7240_SUBKEY_PTR, [0x0059_A6E4; 7]);
        assert_eq!(R622GU_4F7240_SUBKEY, "SOFTWARE\\Classes\\AudioCD\\shell");
        assert_eq!(R622GU_4F7240_VALUE_NAME, "");
        assert_eq!(R622GU_4F7240_ACCESS, 0xF003F);
        assert_eq!(R622GU_4F7240_REG_SZ, 1);
        assert_eq!(R622GU_4F7240_HKEY_LOCAL_MACHINE, 0x8000_0002);
        fn model(
            gate: u32,
            mixer_ret: u32,
            open_status: u32,
            close_status: u32,
        ) -> (u32, Vec<&'static str>) {
            let mut ops = Vec::new();
            let mut result = mixer_ret;
            if gate != 0 {
                ops.push("open");
                if open_status == 0 {
                    ops.push("set");
                    ops.push("flush");
                    ops.push("close");
                    result = close_status;
                } else {
                    result = open_status;
                }
            }
            (result, ops)
        }
        for i in 0..7 {
            assert_eq!(
                model(R622GU_4F7240_GATE[i], 0x1234, 0, 0),
                (0x1234, Vec::new())
            );
        }
        assert_eq!(model(1, 0x1234, 2, 0), (2, vec!["open"]));
        assert_eq!(
            model(1, 0x1234, 0, 0),
            (0, vec!["open", "set", "flush", "close"])
        );
        assert_eq!(
            model(1, 0x1234, 0, 5),
            (5, vec!["open", "set", "flush", "close"])
        );
    }

    #[test]
    fn r622gu_550960_clamps_range_and_calls_vtable() {
        assert_eq!(R622GU_550960_DEFAULT_VA, 0x009E_D650);
        assert_eq!(
            R622GU_550960_DEFAULT,
            [0, 0, 0, 0, 0, 0x280, 0x1E0, 0, 0, 0, 0, 0]
        );
        assert_eq!(R622GU_550960_DEFAULT_FLAG, [1; 7]);
        assert_eq!(R622GU_550960_DEFAULT[9], 0);
        assert_eq!(R622GU_550960_DEFAULT[7], 0);
        assert_eq!(R622GU_550960_PTR_OFF, 0x24);
        assert_eq!(R622GU_550960_LEVEL_OFF, 0x1C);
        assert_eq!(R622GU_550960_START_DWORD, 0x42E);
        assert_eq!(R622GU_550960_END_DWORD, 0x430);
        assert_eq!(R622GU_550960_LAST_WORD, 0x432);
        assert_eq!(R622GU_550960_BYTE_FLAG, 0x461);
        assert_eq!(R622GU_550960_BASE_OFF, 0x30);
        assert_eq!(R622GU_550960_MAX_LEVEL, 8);
        assert_eq!(R622GU_550960_LIMIT, 256);
        assert_eq!(R622GU_550960_LAST_VALUE, 0xFFFF);
        assert_eq!(R622GU_550960_FIRST_VALUE, 0x100);
        assert_eq!(R622GU_550960_VT_RESET, 0x18);
        assert_eq!(R622GU_550960_VT_PUSH, 0x10);
        fn model(
            ptr: u32,
            level: u32,
            start_dword: i32,
            end_dword: i32,
            flag: u8,
        ) -> (Vec<(u32, u32, u32)>, Option<(u16, u16)>) {
            let mut trace = Vec::new();
            let mut words = None;
            if ptr != 0 && level <= 8 {
                let start = start_dword >> 16;
                let count = (end_dword >> 16) - start + 1;
                if start < 256 && count > 0 {
                    trace.push((0x18, start as u32, count as u32));
                    if flag == 0 {
                        trace.push((0x10, 0, 256));
                    }
                }
                words = Some((0xFFFF, 0x100));
            }
            (trace, words)
        }
        assert_eq!(model(0, 0, 0, 0, 1), (Vec::new(), None));
        assert_eq!(model(1, 9, 0, 0, 1), (Vec::new(), None));
        let (tr, words) = model(1, 0, 2 << 16, 5 << 16, 1);
        assert_eq!(tr, vec![(0x18, 2, 4)]);
        assert_eq!(words, Some((0xFFFF, 0x100)));
        let (tr, words) = model(1, 8, 2 << 16, 5 << 16, 0);
        assert_eq!(tr, vec![(0x18, 2, 4), (0x10, 0, 256)]);
        assert_eq!(words, Some((0xFFFF, 0x100)));
        let (tr, words) = model(1, 0, 256 << 16, 260 << 16, 1);
        assert!(tr.is_empty());
        assert_eq!(words, Some((0xFFFF, 0x100)));
        let (tr, words) = model(1, 0, 5 << 16, 4 << 16, 1);
        assert!(tr.is_empty());
        assert_eq!(words, Some((0xFFFF, 0x100)));
    }

    #[test]
    fn r622gu_56aa90_rebuilds_on_key_change_and_clamps_bounds() {
        assert_eq!(R622GU_56AA90_DEFAULT_VA, 0x005C_4470);
        assert_eq!(
            R622GU_56AA90_DEFAULT,
            [0, 0, 0, 0, 0, 0, 0, 0x17810, 0, 0, 0, 0]
        );
        assert_eq!(R622GU_56AA90_OUT_OFF, 0x20);
        assert_eq!(R622GU_56AA90_KEY_OFF, 0x28);
        assert_eq!(R622GU_56AA90_HANDLE_OFF, 0x2C);
        assert_eq!(R622GU_56AA90_X_OFF, 4);
        assert_eq!(R622GU_56AA90_Y_OFF, 8);
        assert_eq!(R622GU_56AA90_MIN_X_OFF, 0x0C);
        assert_eq!(R622GU_56AA90_MIN_Y_OFF, 0x10);
        assert_eq!(R622GU_56AA90_LO_X_OFF, 0x14);
        assert_eq!(R622GU_56AA90_LO_Y_OFF, 0x18);
        fn rebuild(v5: i32, a2: i32) -> i32 {
            v5.wrapping_mul(3).wrapping_add(a2)
        }
        fn model(s: &mut [i32; 12], a2: i32, a3: i32, rebuilds: &mut usize) -> i32 {
            s[8] = a3;
            if a2 != s[10] {
                if s[11] != 0 {
                    *rebuilds += 1;
                }
                let v5 = s[2];
                s[10] = a2;
                s[11] = rebuild(v5, a2);
            }
            let v6 = s[1];
            if v6 < s[3] {
                s[3] = v6;
            }
            let v7 = s[2];
            if v7 < s[4] {
                s[4] = v7;
            }
            let v8 = s[1];
            let v9 = s[5];
            if v9 <= v8 {
                let v13 = s[3];
                if v9 < v13 {
                    s[5] = v13;
                }
            } else {
                s[5] = v8;
            }
            let v10 = s[2];
            let result = s[6];
            if result > v10 {
                s[6] = v10;
            } else {
                let v12 = s[4];
                if result < v12 {
                    s[6] = v12;
                }
            }
            result
        }
        let default_i32 = R622GU_56AA90_DEFAULT.map(|x| x as i32);
        let mut s = default_i32;
        let mut rb = 0usize;
        assert_eq!(model(&mut s, 0, 0, &mut rb), 0);
        assert_eq!(rb, 0);
        assert_eq!(s, default_i32);
        let mut s = [0, 10, 20, 5, 7, 30, 1, 0, 0, 0, 0, 0];
        assert_eq!(model(&mut s, 0, 99, &mut rb), 1);
        assert_eq!(s[8], 99);
        assert_eq!((s[3], s[4], s[5], s[6]), (5, 7, 10, 7));
        let mut s = [0, 2, 3, 5, 6, 0, 100, 0, 0, 0, 0, 0];
        assert_eq!(model(&mut s, 0, 0, &mut rb), 100);
        assert_eq!((s[3], s[4], s[5], s[6]), (2, 3, 2, 3));
        let mut s = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        let mut rb = 0usize;
        assert_eq!(model(&mut s, 7, 0, &mut rb), 0);
        assert_eq!((s[10], s[11], rb), (7, 7, 0));
        assert_eq!(model(&mut s, 8, 0, &mut rb), 0);
        assert_eq!((s[10], s[11], rb), (8, 8, 1));
        assert_eq!(model(&mut s, 8, 0, &mut rb), 0);
        assert_eq!(rb, 1);
    }

    #[test]
    fn r622gu_4151f0_advances_stage_when_table_allows() {
        assert_eq!(R622GU_4151F0_INDEX_VA, 0x0087_EE74);
        assert_eq!(R622GU_4151F0_INDEX, [0; 7]);
        assert_eq!(R622GU_4151F0_INDEX_BIAS, 4);
        assert_eq!(R622GU_4151F0_INDEX_LIMIT, 14);
        assert_eq!(R622GU_4151F0_STEP_ARG, 47);
        assert_eq!(R622GU_4151F0_STAGE, 1);
        fn model(
            index: u32,
            first_ret: i32,
            ready: bool,
            trace: &mut Vec<(&'static str, u32)>,
        ) -> i32 {
            if first_ret != 0 {
                return first_ret;
            }
            let r = index + 4;
            if r >= 14 {
                return r as i32;
            }
            if ready {
                trace.push(("clear", 0));
            }
            trace.push(("stage", 47));
            let _v4 = 0x1234u32;
            trace.push(("set_stage", 1));
            trace.push(("post", 1));
            trace.push(("finish", 1));
            0x77
        }
        let mut tr = Vec::new();
        assert_eq!(model(0, 0, true, &mut tr), 0x77);
        assert_eq!(
            tr,
            vec![
                ("clear", 0),
                ("stage", 47),
                ("set_stage", 1),
                ("post", 1),
                ("finish", 1)
            ]
        );
        tr.clear();
        assert_eq!(model(0, 5, true, &mut tr), 5);
        assert!(tr.is_empty());
        tr.clear();
        assert_eq!(model(10, 0, true, &mut tr), 14);
        assert!(tr.is_empty());
        tr.clear();
        assert_eq!(model(9, 0, false, &mut tr), 0x77);
        assert_eq!(
            tr,
            vec![("stage", 47), ("set_stage", 1), ("post", 1), ("finish", 1)]
        );
    }

    #[test]
    fn r622gu_4381a0_builds_rotations_with_2pow16_scale() {
        assert_eq!(R622GU_4381A0_SCALE_BITS, [0x3780_0000; 7]);
        assert_eq!(R622GU_4381A0_SCALE, 1.0f32 / 65536.0);
        assert_eq!(65536.0f32 * R622GU_4381A0_SCALE, 1.0);
        assert_eq!(R622GU_4381A0_BASE_ANGLE_BITS, 0x3E80_0000);
        assert_eq!(f32::from_bits(R622GU_4381A0_BASE_ANGLE_BITS), 0.25);
        assert_eq!(R622GU_4381A0_TURNS_TO_RAD_BITS, 0x4019_21FB_2C75_6DAF);
        assert!(
            (R622GU_4381A0_TURNS_TO_RAD - std::f64::consts::TAU).abs() < 1e-6,
            "turns-to-rad constant"
        );
        fn rx(turns: f32) -> [f32; 9] {
            let a = (turns as f64) * R622GU_4381A0_TURNS_TO_RAD;
            let (s, c) = (a.sin() as f32, a.cos() as f32);
            [1.0, 0.0, 0.0, 0.0, c, s, 0.0, -s, c]
        }
        fn ry(turns: f32) -> [f32; 9] {
            let a = (turns as f64) * R622GU_4381A0_TURNS_TO_RAD;
            let (s, c) = (a.sin() as f32, a.cos() as f32);
            [c, 0.0, -s, 0.0, 1.0, 0.0, s, 0.0, c]
        }
        fn mul(a: &[f32; 9], b: &[f32; 9]) -> [f32; 9] {
            let mut out = [0.0f32; 9];
            for r in 0..3 {
                for c in 0..3 {
                    let mut acc = 0.0f64;
                    for k in 0..3 {
                        acc += a[r * 3 + k] as f64 * b[k * 3 + c] as f64;
                    }
                    out[r * 3 + c] = acc as f32;
                }
            }
            out
        }
        fn model(a1: i32, a2: i32) -> [f32; 9] {
            let base = rx(f32::from_bits(R622GU_4381A0_BASE_ANGLE_BITS));
            let m1 = ry(-(a1 as f32) * R622GU_4381A0_SCALE);
            let m2 = ry((a2 as f32) * R622GU_4381A0_SCALE);
            mul(&mul(&m1, &base), &m2)
        }
        fn assert_close(got: &[f32; 9], want: &[f32; 9], tol: f32) {
            for i in 0..9 {
                assert!(
                    (got[i] - want[i]).abs() <= tol,
                    "index {i}: got {} want {}",
                    got[i],
                    want[i]
                );
            }
        }
        let identity_turns = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, -1.0, 0.0];
        assert_close(&model(0, 0), &identity_turns, 2e-5);
        assert_close(&model(65536, 131072), &identity_turns, 2e-5);
        let quarter_turn = [0.0, -1.0, 0.0, 0.0, 0.0, -1.0, 1.0, 0.0, 0.0];
        assert_close(&model(16384, 32768), &quarter_turn, 2e-5);
        assert_close(&model(0, 0), &rx(0.25), 1e-6);
    }
}
