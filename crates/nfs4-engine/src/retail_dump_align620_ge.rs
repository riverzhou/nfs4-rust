//! Round 620 Batch GE -- dump-numeric alignment of 14 functions (97-99 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! The dump globals/tables quoted in the tests were read through the same kit.

#![allow(dead_code)]

pub const R620GE_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R620GE_NAMES: [&str; 14] = [
    "sub_504140",
    "sub_561950",
    "sub_406FD0",
    "sub_417AE0",
    "sub_417B50",
    "sub_452BB0",
    "sub_473920",
    "sub_518750",
    "sub_56F7C0",
    "sub_41D170",
    "sub_439EA0",
    "sub_44FE60",
    "sub_475630",
    "sub_475800",
];

pub const R620GE_EAS: [u32; 14] = [
    0x00504140, 0x00561950, 0x00406FD0, 0x00417AE0, 0x00417B50, 0x00452BB0, 0x00473920, 0x00518750,
    0x0056F7C0, 0x0041D170, 0x00439EA0, 0x0044FE60, 0x00475630, 0x00475800,
];

pub const R620GE_SIZES: [u16; 14] = [97, 97, 98, 98, 98, 98, 98, 98, 98, 99, 99, 99, 99, 99];

pub const R620GE_CODE_SHA256: [&str; 14] = [
    "c52495c5a619b939f6e924c357b51b1e1338a2c6a457f0ec239c3bb6830aa976",
    "72568d55ab5c38ab848470df62a84dd6aa65250eef17ce5b2b7a027e0baf2e41",
    "41a23d92aa7c0b89216186ba1d194d91468ed5bb9c65a5b4d2c9802a4542ba97",
    "9d9c51da1392e7f8b691a03482db67cf88486ff7ee1f2b7a53144676dd169c5f",
    "54e99dd8328f6f25415e036cbaa30429ed5ae2563c6ad4c3048c3a0eb9afe20d",
    "9d91d21db45b6e1f1597ca9629bf6ca43c5878c5ee1d0e742a59a1632d396b48",
    "19feff4696d8c534450117f5b8badd00faf91f1d0351b73aaf1589c4c3c0c50a",
    "c022c3f8add95eb5115ca2664f3aab0bdb2a2b63bee31d9dc1ed321bd6c283d0",
    "0eeacfbbb328f1b3fa4926f7a192d76637714bc2f24d8510a426bbf718933a56",
    "685e9bb2134f231ac2886e8eb770ddc32a71be4fee95cfbe17275800741a2850",
    "1d12b03774d072cbd71beff95aefe0dc3f8076d1b8282713c0e1568bd208b398",
    "0a2799db7f432996aa118955cdc20b6c1bed2d6bb242132e1b0e33b22b279de2",
    "bfda77be2eda1b7419014d3aae2fd31839553ea1722293bbedda56d15842a7ed",
    "f787bc9bd34a98b60c73629999d6892d590fc418f6f8c8080dddfad289847861",
];

pub const R620GE_CODE_FNV64: [u64; 14] = [
    0x50AAE5461ACEAFCE,
    0x485300C744D5BE99,
    0xA97BA09CE19E4944,
    0x7F073DEEC3CD66ED,
    0xB9EDB6939DBC5B82,
    0x461DE32EC93BEEBC,
    0xFDDDA7795C4714EF,
    0x2D8D6159FC048610,
    0x29A9E3A1EAF8B861,
    0xEBC8B08A05BEA9E0,
    0xA68FEB27E3ACB5A6,
    0x564A383583E39F52,
    0xE94C9C03D7101544,
    0xE588C163368586D8,
];

pub const R620GE_CODE: [&[u8]; 14] = [
    &[
        0x51, 0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x31, 0xD2, 0x89, 0x15, 0xC4, 0x87,
        0x82, 0x00, 0x89, 0x55, 0xF8, 0xEB, 0x06, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x83, 0x7D,
        0xF8, 0x04, 0x7D, 0x38, 0x8B, 0x45, 0xF8, 0x8B, 0x3C, 0xC5, 0xDC, 0xE7, 0x5B, 0x00, 0x8B,
        0x45, 0xF8, 0x57, 0x8B, 0x14, 0xC5, 0xD8, 0xE7, 0x5B, 0x00, 0x52, 0xFF, 0x15, 0x0C, 0x80,
        0x9E, 0x00, 0x85, 0xC0, 0x74, 0x05, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0x45, 0xFC, 0x8A,
        0x4D, 0xF8, 0x8B, 0x45, 0xFC, 0xD3, 0xE0, 0x09, 0x05, 0xC4, 0x87, 0x82, 0x00, 0xEB, 0xBC,
        0x89, 0xEC, 0x5D, 0x5F, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x56, 0x57, 0x06, 0x55, 0x83, 0xEC, 0x04, 0x8E, 0xC2, 0x89, 0xC7, 0x8B, 0x53, 0x28, 0x89,
        0xCD, 0x85, 0xD2, 0x7E, 0x45, 0x31, 0xD2, 0x89, 0xE0, 0x66, 0x26, 0x8B, 0x17, 0x83, 0xC7,
        0x02, 0xE8, 0x3C, 0x6F, 0x01, 0x00, 0x89, 0xC1, 0x83, 0xF8, 0xFF, 0x74, 0x0D, 0x3B, 0x43,
        0x28, 0x7F, 0x22, 0x89, 0xE6, 0x49, 0x83, 0xF9, 0xFF, 0x75, 0x08, 0x83, 0x7B, 0x28, 0x00,
        0x7F, 0xD6, 0xEB, 0x19, 0x31, 0xD2, 0x89, 0xD8, 0x8A, 0x16, 0xFF, 0xD5, 0x8B, 0x43, 0x28,
        0x48, 0x46, 0x89, 0x43, 0x28, 0xEB, 0xE0, 0xC7, 0x43, 0x28, 0x00, 0x00, 0x00, 0x00, 0x83,
        0xC4, 0x04, 0x5D, 0x07, 0x5F, 0x5E, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xF6, 0x80, 0xF0,
        0x01, 0x00, 0x00, 0x04, 0x74, 0x1B, 0x8B, 0x45, 0xFC, 0x83, 0xB8, 0x44, 0x01, 0x00, 0x00,
        0x00, 0x75, 0x0F, 0x8B, 0x45, 0xFC, 0xC7, 0x80, 0xAC, 0x02, 0x00, 0x00, 0x00, 0x00, 0x20,
        0x41, 0xEB, 0x0D, 0x8B, 0x45, 0xFC, 0xC7, 0x80, 0xAC, 0x02, 0x00, 0x00, 0x00, 0x00, 0xC8,
        0x41, 0x8B, 0x45, 0xFC, 0xDB, 0x80, 0xD4, 0x02, 0x00, 0x00, 0xDC, 0x0D, 0xC7, 0x11, 0x59,
        0x00, 0x8B, 0x45, 0xFC, 0xD8, 0x80, 0xAC, 0x02, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xD9, 0x98,
        0xAC, 0x02, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xC7, 0x80, 0x88,
        0x06, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xE8, 0xD2, 0x34, 0x00, 0x00,
        0x8B, 0x45, 0xFC, 0xE8, 0xFA, 0xF2, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0xE8, 0xD2, 0xA4, 0xFF,
        0xFF, 0x8B, 0x45, 0xFC, 0xE8, 0x0A, 0xA3, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0xE8, 0x12, 0xA0,
        0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0xE8, 0xFA, 0x34, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xE8, 0x62,
        0x9D, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0xE8, 0x1A, 0xA6, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0xE8,
        0xD2, 0x3F, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xC7, 0x80, 0x88,
        0x06, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xE8, 0x62, 0x34, 0x00, 0x00,
        0x8B, 0x45, 0xFC, 0xE8, 0xBA, 0xEF, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0xE8, 0x62, 0xA4, 0xFF,
        0xFF, 0x8B, 0x45, 0xFC, 0xE8, 0x9A, 0xA2, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0xE8, 0xA2, 0x9F,
        0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0xE8, 0x8A, 0x34, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xE8, 0xF2,
        0x9C, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0xE8, 0xAA, 0xA5, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0xE8,
        0x62, 0x3F, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x78, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF4,
        0x8D, 0x5D, 0x88, 0x83, 0xC0, 0x04, 0x31, 0xD2, 0xE8, 0x54, 0xE5, 0xFF, 0xFF, 0x89, 0x45,
        0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x75, 0x04, 0x31, 0xC0, 0xEB, 0x32, 0x31, 0xC9, 0x89, 0x4D,
        0xFC, 0xEB, 0x06, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x3B, 0x45, 0xB8,
        0x7D, 0x18, 0x8B, 0x45, 0xFC, 0xC1, 0xE0, 0x02, 0x03, 0x45, 0xF4, 0x83, 0x78, 0x08, 0xFF,
        0x75, 0xE3, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3, 0xB8, 0x01, 0x00, 0x00,
        0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0xE8, 0x34, 0xE7, 0xFF, 0xFF, 0x89, 0x45, 0xF4,
        0x31, 0xD2, 0x89, 0x55, 0xEC, 0xEB, 0x06, 0x8B, 0x45, 0xEC, 0xFF, 0x45, 0xEC, 0x8B, 0x45,
        0xEC, 0x3B, 0x45, 0xF4, 0x7D, 0x39, 0x8B, 0x45, 0xEC, 0xE8, 0xD4, 0xEF, 0xFF, 0xFF, 0x89,
        0x45, 0xF8, 0x8B, 0x45, 0xEC, 0x40, 0x89, 0x45, 0xF0, 0xEB, 0x06, 0x8B, 0x45, 0xF0, 0xFF,
        0x45, 0xF0, 0x8B, 0x45, 0xF0, 0x3B, 0x45, 0xF4, 0x7D, 0xD0, 0x8B, 0x45, 0xF0, 0xE8, 0xB2,
        0xEF, 0xFF, 0xFF, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xF8, 0x8B, 0x10, 0x8B, 0x45, 0xFC, 0x3B,
        0x10, 0xEB, 0xDB, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x31, 0xD2,
        0x89, 0x55, 0xFC, 0x83, 0x3D, 0xEC, 0x35, 0x85, 0x00, 0x00, 0x7E, 0x1D, 0x8B, 0x1D, 0xEC,
        0x35, 0x85, 0x00, 0x53, 0xFF, 0x15, 0x0C, 0x5E, 0x82, 0x00, 0x83, 0xC4, 0x04, 0x89, 0x45,
        0xFC, 0xC7, 0x05, 0xEC, 0x35, 0x85, 0x00, 0xEC, 0xFF, 0xFF, 0xFF, 0x31, 0xFF, 0x89, 0x3D,
        0x94, 0x36, 0x85, 0x00, 0x89, 0x3D, 0x38, 0x36, 0x85, 0x00, 0x8B, 0x45, 0xF8, 0x83, 0x78,
        0x54, 0x00, 0x74, 0x0B, 0x8B, 0x45, 0xFC, 0x31, 0xD2, 0x8B, 0x4D, 0xF8, 0xFF, 0x51, 0x54,
        0x89, 0xEC, 0x5D, 0x5F, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x56, 0x57, 0x55, 0x83, 0xEC, 0x04, 0x89, 0xC6, 0x89, 0xDD, 0x8B, 0x5C, 0x24, 0x14, 0x89,
        0xD8, 0xE8, 0x9B, 0xE9, 0xFF, 0xFF, 0x31, 0xFF, 0x39, 0xC2, 0x74, 0x1C, 0x89, 0xD8, 0x89,
        0x53, 0x1C, 0xE8, 0xFB, 0xEA, 0xFF, 0xFF, 0x89, 0x04, 0x24, 0x85, 0xC0, 0x75, 0x1A, 0x89,
        0xF8, 0x83, 0xC4, 0x04, 0x5D, 0x5F, 0x5E, 0xC2, 0x04, 0x00, 0x89, 0xF0, 0x8B, 0x59, 0x04,
        0x8B, 0x51, 0x08, 0xFF, 0x56, 0x24, 0x89, 0xC7, 0xEB, 0xE6, 0x53, 0x8B, 0x50, 0x0C, 0x89,
        0xF0, 0x8B, 0x74, 0x24, 0x04, 0x89, 0xEB, 0xFF, 0x56, 0x08, 0x89, 0xC7, 0x89, 0xF8, 0x83,
        0xC4, 0x04, 0x5D, 0x5F, 0x5E, 0xC2, 0x04, 0x00,
    ],
    &[
        0x50, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0xA1, 0x10, 0x4D, 0x7C, 0x00, 0x83, 0xF8, 0x01,
        0x72, 0x24, 0x76, 0x10, 0x83, 0xF8, 0x02, 0x74, 0x14, 0xEB, 0x1F, 0xC7, 0x45, 0xF8, 0xE1,
        0x7A, 0x54, 0x3F, 0xEB, 0x16, 0xC7, 0x45, 0xF8, 0xAE, 0x47, 0x61, 0x3F, 0xEB, 0x0D, 0xC7,
        0x45, 0xF8, 0x33, 0x33, 0x73, 0x3F, 0xEB, 0x04, 0x85, 0xC0, 0x74, 0xE1, 0xD9, 0xE8, 0xD9,
        0xEE, 0xD9, 0x45, 0xF8, 0xD8, 0xD1, 0xDF, 0xE0, 0x9E, 0x73, 0x04, 0xD9, 0xC9, 0xEB, 0x09,
        0xD8, 0xD2, 0xDF, 0xE0, 0x9E, 0x76, 0x02, 0xD9, 0xCA, 0xDD, 0xC1, 0xDD, 0xC2, 0xD9, 0x5D,
        0xFC, 0xD9, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x58, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xEC, 0x8B, 0x45, 0xEC,
        0xD9, 0x80, 0x88, 0x05, 0x00, 0x00, 0x8B, 0x45, 0xEC, 0xD8, 0x80, 0x94, 0x05, 0x00, 0x00,
        0xD9, 0x05, 0xE9, 0x29, 0x59, 0x00, 0xD9, 0xC9, 0xD8, 0xC9, 0x8B, 0x45, 0xF8, 0xD8, 0x28,
        0xD9, 0x5D, 0xFC, 0x8B, 0x45, 0xEC, 0xD9, 0x80, 0x90, 0x05, 0x00, 0x00, 0x8B, 0x45, 0xEC,
        0xD8, 0x80, 0x9C, 0x05, 0x00, 0x00, 0xDE, 0xC9, 0x8B, 0x45, 0xF8, 0xD8, 0x68, 0x08, 0xD9,
        0x5D, 0xF0, 0xD9, 0x45, 0xFC, 0xD8, 0xC8, 0xD9, 0x45, 0xF0, 0xD8, 0xC8, 0xDE, 0xC1, 0xD9,
        0x5D, 0xF4, 0xD9, 0x45, 0xF4, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x31, 0xD2, 0x89, 0x55, 0xF8,
        0x89, 0x55, 0xFC, 0x83, 0x7D, 0xF4, 0x00, 0x74, 0x08, 0x8B, 0x45, 0xF4, 0x80, 0x38, 0x00,
        0x75, 0x0A, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0x31, 0xC0, 0xE8,
        0x1F, 0xF6, 0x04, 0x00, 0xE8, 0xFA, 0x0A, 0x01, 0x00, 0x83, 0xE8, 0x5E, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xF4, 0x31, 0xD2, 0xE8, 0x9A, 0xF3, 0x04, 0x00, 0x98, 0x89, 0x45, 0xF8, 0x8B,
        0x45, 0xF8, 0x3B, 0x45, 0xFC, 0x7F, 0x0A, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D,
        0x5A, 0xC3, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x8B,
        0x45, 0xF0, 0x31, 0xDB, 0x31, 0xD2, 0xE8, 0x4E, 0x28, 0x0D, 0x00, 0x8B, 0x4D, 0xF0, 0xBB,
        0x01, 0x00, 0x00, 0x00, 0xBA, 0x04, 0x00, 0x00, 0x00, 0x8D, 0x45, 0xF8, 0xE8, 0xB1, 0x29,
        0x0D, 0x00, 0x8B, 0x45, 0xF8, 0x83, 0xF8, 0x02, 0x75, 0x10, 0x8B, 0x55, 0xF4, 0x8B, 0x45,
        0xF0, 0xE8, 0x1E, 0xFF, 0xFF, 0xFF, 0x89, 0x45, 0xFC, 0xEB, 0x07, 0xC7, 0x45, 0xFC, 0x01,
        0x00, 0x00, 0x00, 0x83, 0x7D, 0xFC, 0x00, 0x74, 0x07, 0xB8, 0xFF, 0xFF, 0xFF, 0xFF, 0xEB,
        0x02, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x31, 0xC0, 0xBF, 0x90, 0x9E, 0x68, 0x00, 0xE8, 0xBE,
        0x71, 0x08, 0x00, 0x89, 0xC6, 0x57, 0x8A, 0x06, 0x88, 0x07, 0x3C, 0x00, 0x74, 0x10, 0x8A,
        0x46, 0x01, 0x83, 0xC6, 0x02, 0x88, 0x47, 0x01, 0x83, 0xC7, 0x02, 0x3C, 0x00, 0x75, 0xE8,
        0x5F, 0x89, 0xF8, 0xBE, 0x3D, 0x45, 0x59, 0x00, 0xE8, 0x06, 0xAD, 0x02, 0x00, 0x57, 0x2B,
        0xC9, 0x49, 0xB0, 0x00, 0xF2, 0xAE, 0x4F, 0x8A, 0x06, 0x88, 0x07, 0x3C, 0x00, 0x74, 0x10,
        0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02, 0x88, 0x47, 0x01, 0x83, 0xC7, 0x02, 0x3C, 0x00, 0x75,
        0xE8, 0x5F, 0x89, 0xF8, 0x5D, 0x5F, 0x5E, 0x59, 0xC3,
    ],
];

pub const R620GE_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[],
    &[(0x1F, 0x005788B0)],
    &[],
    &[
        (0x19, 0x0041AFD0),
        (0x21, 0x00416E00),
        (0x29, 0x00411FE0),
        (0x31, 0x00411E20),
        (0x39, 0x00411B30),
        (0x41, 0x0041B020),
        (0x49, 0x00411890),
        (0x51, 0x00412150),
        (0x59, 0x0041BB10),
    ],
    &[
        (0x19, 0x0041AFD0),
        (0x21, 0x00416B30),
        (0x29, 0x00411FE0),
        (0x31, 0x00411E20),
        (0x39, 0x00411B30),
        (0x41, 0x0041B020),
        (0x49, 0x00411890),
        (0x51, 0x00412150),
        (0x59, 0x0041BB10),
    ],
    &[(0x17, 0x00451120)],
    &[(0x07, 0x00472060), (0x27, 0x00472920), (0x49, 0x00472920)],
    &[],
    &[(0x10, 0x0056E170), (0x20, 0x0056E2E0)],
    &[],
    &[],
    &[(0x2C, 0x0049F4B0), (0x31, 0x00460990), (0x41, 0x0049F240)],
    &[(0x15, 0x00547E98), (0x2A, 0x00548010), (0x3D, 0x00475590)],
    &[(0x0D, 0x004FC9D0), (0x35, 0x004A0540)],
];

// ---- sub_504140: OR four probe results (dword_9E800C pairs) into dword_8287C4 ----
pub const R620GE_504140_MASK_VA: u32 = 0x0082_87C4;
pub const R620GE_504140_MASK_DUMP: [u32; 7] = [0xF; 7];
pub const R620GE_504140_TABLE_A_VA: u32 = 0x005B_E7D8;
pub const R620GE_504140_TABLE_B_VA: u32 = 0x005B_E7DC;
pub const R620GE_504140_STRIDE: u32 = 8;
pub const R620GE_504140_COUNT: u32 = 4;
pub const R620GE_504140_PAIR_A: [u32; 4] = [13, 13, 4, 104];
pub const R620GE_504140_PAIR_B: [u32; 4] = [1, 0, 2, 1];
pub const R620GE_504140_IAT_VA: u32 = 0x009E_800C;
pub const R620GE_504140_IAT_TARGETS: [u32; 7] = [
    0x7122_1360,
    0x7347_1360,
    0x7347_1360,
    0x7347_1360,
    0x7347_1360,
    0x7319_1360,
    0x7319_1360,
];

// ---- sub_561950: wctomb_ loop, remaining capacity at [ebx+0x28], byte callback ----
pub const R620GE_561950_COUNT_OFF: u32 = 0x28;
pub const R620GE_561950_WCTOMB: u32 = 0x0057_88B0;
pub const R620GE_561950_FAIL: i32 = -1;

// ---- sub_406FD0: flag/field gate -> base f32, plus i32[+0x2D4] * 0.00391 ----
pub const R620GE_406FD0_FLAG_OFF: u32 = 0x1F0;
pub const R620GE_406FD0_FLAG_MASK: u8 = 4;
pub const R620GE_406FD0_FIELD144_OFF: u32 = 0x144;
pub const R620GE_406FD0_OUT_OFF: u32 = 0x2AC;
pub const R620GE_406FD0_FIELD2D4_OFF: u32 = 0x2D4;
pub const R620GE_406FD0_BASE_10_BITS: u32 = 0x4120_0000;
pub const R620GE_406FD0_BASE_25_BITS: u32 = 0x41C8_0000;
pub const R620GE_406FD0_SCALE_BITS: u64 = 0x3F70_03EE_A209_AAA4;

// ---- sub_417AE0 / sub_417B50: set dword[+0x688]=1, then nine fixed calls --------
pub const R620GE_417AE0_FLAG_OFF: u32 = 0x688;
pub const R620GE_417AE0_FLAG_VAL: u32 = 1;
pub const R620GE_417AE0_STEPS: [u32; 9] = [
    0x0041_AFD0,
    0x0041_6E00,
    0x0041_1FE0,
    0x0041_1E20,
    0x0041_1B30,
    0x0041_B020,
    0x0041_1890,
    0x0041_2150,
    0x0041_BB10,
];
pub const R620GE_417B50_STEPS: [u32; 9] = [
    0x0041_AFD0,
    0x0041_6B30,
    0x0041_1FE0,
    0x0041_1E20,
    0x0041_1B30,
    0x0041_B020,
    0x0041_1890,
    0x0041_2150,
    0x0041_BB10,
];

// ---- sub_452BB0: sub_451120 fills 27-dword v2; reject if any slot<count is -1 ----
pub const R620GE_452BB0_STACK_BYTES: u32 = 0x78;
pub const R620GE_452BB0_V2_COUNT_OFF: u32 = 0x30;
pub const R620GE_452BB0_SLOT_BASE: u32 = 8;
pub const R620GE_452BB0_SLOT_STRIDE: u32 = 4;

// ---- sub_473920: count=sub_472060(); upper-triangle item calls via sub_472920 ----
pub const R620GE_473920_COUNT: u32 = 0x0047_2060;
pub const R620GE_473920_ITEM: u32 = 0x0047_2920;

// ---- sub_518750: timer>0 -> IAT call and timer=-20; clear two flags; callback ----
pub const R620GE_518750_TIMER_VA: u32 = 0x0085_35EC;
pub const R620GE_518750_ZEROED1_VA: u32 = 0x0085_3694;
pub const R620GE_518750_ZEROED2_VA: u32 = 0x0085_3638;
pub const R620GE_518750_IAT_VA: u32 = 0x0082_5E0C;
pub const R620GE_518750_TIMER_DUMP: [i32; 7] = [0; 7];
pub const R620GE_518750_ZEROED1_DUMP: [u32; 7] = [0; 7];
pub const R620GE_518750_ZEROED2_DUMP: [u32; 7] = [0; 7];
pub const R620GE_518750_IAT_DUMP: [u32; 7] = [0; 7];
pub const R620GE_518750_TIMER_RESET: i32 = -20;
pub const R620GE_518750_CALLBACK_OFF: u32 = 0x54;

// ---- sub_56F7C0: state dword vs edx; callback at a1+0x24 or v8[2] --------------
pub const R620GE_56F7C0_WRITE_OFF: u32 = 0x1C;
pub const R620GE_56F7C0_A1_CALL_OFF: u32 = 0x24;
pub const R620GE_56F7C0_V8_CALL_OFF: u32 = 8;
pub const R620GE_56F7C0_V8_FIELD_OFF: u32 = 0x0C;

// ---- sub_41D170: mode dword 0x7C4D10 -> 0.83/0.88/0.95, clamp to [0,1] ---------
pub const R620GE_41D170_MODE_VA: u32 = 0x007C_4D10;
pub const R620GE_41D170_MODE_DUMP: [u32; 7] = [1; 7];
pub const R620GE_41D170_083_BITS: u32 = 0x3F54_7AE1;
pub const R620GE_41D170_088_BITS: u32 = 0x3F61_47AE;
pub const R620GE_41D170_095_BITS: u32 = 0x3F73_3333;

// ---- sub_439EA0: squared distance from a1(x,z) to a2 bounds midpoint -----------
pub const R620GE_439EA0_A1_X_OFF: u32 = 0;
pub const R620GE_439EA0_A1_Z_OFF: u32 = 8;
pub const R620GE_439EA0_A2_X0_OFF: u32 = 0x588;
pub const R620GE_439EA0_A2_X1_OFF: u32 = 0x594;
pub const R620GE_439EA0_A2_Z0_OFF: u32 = 0x590;
pub const R620GE_439EA0_A2_Z1_OFF: u32 = 0x59C;
pub const R620GE_439EA0_HALF_VA: u32 = 0x0059_29E9;
pub const R620GE_439EA0_HALF_BITS: u32 = 0x3F00_0000;
pub const R620GE_439EA0_BLOCK0_X0_BITS: u32 = 0xC161_58BC;
pub const R620GE_439EA0_BLOCK0_X1_BITS: u32 = 0x4219_35F4;
pub const R620GE_439EA0_BLOCK0_Z0_BITS: u32 = 0xC206_C137;
pub const R620GE_439EA0_BLOCK0_Z1_BITS: u32 = 0x418F_2C80;
pub const R620GE_439EA0_BLOCK1_X0_BITS: u32 = 0x417F_C560;
pub const R620GE_439EA0_BLOCK1_X1_BITS: u32 = 0x42B8_528A;
pub const R620GE_439EA0_BLOCK1_Z0_BITS: u32 = 0xC26C_B6D8;
pub const R620GE_439EA0_BLOCK1_Z1_BITS: u32 = 0x418B_A046;

// ---- sub_44FE60: null/empty -> true, else (i16)sub_49F240 <= sub_460990 - 94 ----
pub const R620GE_44FE60_THRESHOLD: u32 = 0x5E;
pub const R620GE_44FE60_TIMER: u32 = 0x0046_0990;
pub const R620GE_44FE60_VALUE: u32 = 0x0049_F240;
pub const R620GE_44FE60_PREP: u32 = 0x0049_F4B0;

// ---- sub_475630: fseek(a1,0); fread u32 version; version==2 -> sub_475590 ------
pub const R620GE_475630_VERSION: u32 = 2;
pub const R620GE_475630_READ_BYTES: u32 = 4;
pub const R620GE_475630_FSEEK: u32 = 0x0054_7E98;
pub const R620GE_475630_FREAD: u32 = 0x0054_8010;
pub const R620GE_475630_HANDLER: u32 = 0x0047_5590;

// ---- sub_475800: copy sub_4FC9D0(0)="" into 0x689E90, append sep + plac path ---
pub const R620GE_475800_BUF_VA: u32 = 0x0068_9E90;
pub const R620GE_475800_PATH_STR_VA: u32 = 0x0059_453D;
pub const R620GE_475800_PATH_STR: &[u8] = b"data\\plac.viv";
pub const R620GE_475800_ROOT_PTR: [u32; 7] = [0x0059_BAA5; 7];
pub const R620GE_475800_ROOT_STR: &[u8] = b"";
pub const R620GE_475800_BUF_FIRST_BYTE: [u8; 7] = [0; 7];
pub const R620GE_475800_SEP_STR_VA: u32 = 0x0059_7A87;
pub const R620GE_475800_PATH_HELPER: u32 = 0x004A_0540;

#[cfg(test)]
mod tests {
    use super::*;

    fn r620ge_fnv64(data: &[u8]) -> u64 {
        let mut h: u64 = 0xCBF2_9CE4_8422_2325;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    fn r620ge_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
        let end = off.checked_add(5)?;
        if code.get(off..end)?.first() != Some(&0xE8) {
            return None;
        }
        let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
        Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
    }

    #[test]
    fn r620ge_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(R620GE_NAMES.len(), 14);
        assert_eq!(R620GE_EAS.len(), 14);
        assert_eq!(R620GE_SIZES.len(), 14);
        assert_eq!(R620GE_CODE_SHA256.len(), 14);
        assert_eq!(R620GE_CODE_FNV64.len(), 14);
        assert_eq!(R620GE_CODE.len(), 14);
        assert_eq!(R620GE_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R620GE_CODE[i].len(),
                R620GE_SIZES[i] as usize,
                "{}",
                R620GE_NAMES[i]
            );
            assert_eq!(
                r620ge_fnv64(R620GE_CODE[i]),
                R620GE_CODE_FNV64[i],
                "{}",
                R620GE_NAMES[i]
            );
            assert_eq!(R620GE_CODE_SHA256[i].len(), 64);
            for &(off, target) in R620GE_DIRECT_CALLS[i] {
                assert_eq!(
                    r620ge_call_target(R620GE_CODE[i], R620GE_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R620GE_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 33);
        assert_eq!(R620GE_EAS[0], 0x0050_4140);
        assert_eq!(R620GE_EAS[13], 0x0047_5800);
        assert_eq!(R620GE_NAMES[0], "sub_504140");
        assert_eq!(R620GE_NAMES[13], "sub_475800");
        assert_eq!(R620GE_SIZES.iter().map(|&s| s as u32).sum::<u32>(), 1375);
        assert_eq!(R620GE_SIZES.iter().filter(|&&s| s == 97).count(), 2);
        assert_eq!(R620GE_SIZES.iter().filter(|&&s| s == 98).count(), 7);
        assert_eq!(R620GE_SIZES.iter().filter(|&&s| s == 99).count(), 5);
        let mut shas: Vec<&str> = R620GE_CODE_SHA256.to_vec();
        shas.sort_unstable();
        shas.dedup();
        assert_eq!(shas.len(), 14);
    }

    #[test]
    fn r620ge_504140_builds_four_probe_bitmask() {
        assert_eq!(R620GE_504140_MASK_DUMP, [0xF; 7]);
        assert_eq!(R620GE_504140_COUNT, 4);
        assert_eq!(R620GE_504140_STRIDE, 8);
        assert_eq!(R620GE_504140_TABLE_B_VA - R620GE_504140_TABLE_A_VA, 4);
        assert_eq!(R620GE_504140_PAIR_A, [13, 13, 4, 104]);
        assert_eq!(R620GE_504140_PAIR_B, [1, 0, 2, 1]);
        assert_eq!(R620GE_504140_IAT_TARGETS[0], 0x7122_1360);
        assert_eq!(R620GE_504140_IAT_TARGETS[6], 0x7319_1360);
        assert_eq!(R620GE_504140_IAT_TARGETS[0] & 0xFFFF, 0x1360);
        assert_eq!(R620GE_504140_IAT_TARGETS[5] & 0xFFFF, 0x1360);
        fn mask(probe: impl Fn(usize) -> bool) -> u32 {
            let mut m = 0u32;
            for i in 0..4 {
                if probe(i) {
                    m |= 1 << i;
                }
            }
            m
        }
        assert_eq!(mask(|_| false), 0);
        assert_eq!(mask(|i| i == 0), 1);
        assert_eq!(mask(|i| i == 3), 8);
        assert_eq!(mask(|i| i != 1), 0b1101);
        assert_eq!(mask(|_| true), 0xF);
        assert_eq!(mask(|_| true), R620GE_504140_MASK_DUMP[0]);
        assert_eq!(
            &R620GE_CODE[0][0x0B..0x11],
            &[0x89, 0x15, 0xC4, 0x87, 0x82, 0x00]
        );
        assert_eq!(&R620GE_CODE[0][0x1C..0x20], &[0x83, 0x7D, 0xF8, 0x04]);
        assert_eq!(
            &R620GE_CODE[0][0x25..0x2C],
            &[0x8B, 0x3C, 0xC5, 0xDC, 0xE7, 0x5B, 0x00]
        );
        assert_eq!(
            &R620GE_CODE[0][0x30..0x37],
            &[0x8B, 0x14, 0xC5, 0xD8, 0xE7, 0x5B, 0x00]
        );
        assert_eq!(
            &R620GE_CODE[0][0x38..0x3E],
            &[0xFF, 0x15, 0x0C, 0x80, 0x9E, 0x00]
        );
        assert_eq!(
            &R620GE_CODE[0][0x50..0x58],
            &[0xD3, 0xE0, 0x09, 0x05, 0xC4, 0x87, 0x82, 0x00]
        );
    }

    #[test]
    fn r620ge_561950_emits_wctomb_bytes_until_count_zero() {
        assert_eq!(R620GE_561950_COUNT_OFF, 0x28);
        assert_eq!(R620GE_561950_WCTOMB, 0x0057_88B0);
        fn conv(w: u16) -> Option<&'static [u8]> {
            match w {
                0x41 => Some(&[0x41]),
                0x42 => Some(&[0x42]),
                0x43 => Some(&[0x43]),
                0x20AC => Some(&[0x80, 0x1F]),
                0 => Some(&[0]),
                _ => None,
            }
        }
        fn run(seq: &[u16], mut count: i32) -> (Vec<u8>, i32, Option<i32>) {
            let mut out = Vec::new();
            let mut ret = None;
            let mut idx = 0usize;
            while count > 0 && idx < seq.len() {
                let w = seq[idx];
                idx += 1;
                match conv(w) {
                    None => ret = Some(-1),
                    Some(bytes) => {
                        let len = bytes.len() as i32;
                        ret = Some(len);
                        if len > count {
                            count = 0;
                            return (out, count, ret);
                        }
                        for &b in bytes {
                            out.push(b);
                            count -= 1;
                        }
                    }
                }
            }
            (out, count, ret)
        }
        assert_eq!(
            run(&[0x41, 0x42, 0x43, 0x44], 3),
            (vec![0x41, 0x42, 0x43], 0, Some(1))
        );
        assert_eq!(run(&[0x20AC], 1), (vec![], 0, Some(2)));
        assert_eq!(run(&[0x20AC], 2), (vec![0x80, 0x1F], 0, Some(2)));
        assert_eq!(run(&[0x9999, 0x41], 1), (vec![0x41], 0, Some(1)));
        assert_eq!(run(&[0x41], 0), (vec![], 0, None));
        assert_eq!(run(&[0x41], -5), (vec![], -5, None));
        assert_eq!(run(&[0x41], 2), (vec![0x41], 1, Some(1)));
        assert_eq!(run(&[0, 0x42], 1), (vec![0], 0, Some(1)));
        assert_eq!(R620GE_561950_FAIL, -1);
        assert_eq!(&R620GE_CODE[1][0x0B..0x0E], &[0x8B, 0x53, 0x28]);
        assert_eq!(
            &R620GE_CODE[1][0x18..0x1F],
            &[0x66, 0x26, 0x8B, 0x17, 0x83, 0xC7, 0x02]
        );
        assert_eq!(&R620GE_CODE[1][0x1F..0x24], &[0xE8, 0x3C, 0x6F, 0x01, 0x00]);
        assert_eq!(&R620GE_CODE[1][0x26..0x29], &[0x83, 0xF8, 0xFF]);
        assert_eq!(&R620GE_CODE[1][0x2B..0x2E], &[0x3B, 0x43, 0x28]);
        assert_eq!(
            &R620GE_CODE[1][0x52..0x59],
            &[0xC7, 0x43, 0x28, 0x00, 0x00, 0x00, 0x00]
        );
    }

    #[test]
    fn r620ge_406fd0_selects_base_speed_then_adds_scaled_field() {
        assert_eq!(f32::from_bits(R620GE_406FD0_BASE_10_BITS), 10.0);
        assert_eq!(f32::from_bits(R620GE_406FD0_BASE_25_BITS), 25.0);
        assert_eq!(R620GE_406FD0_SCALE_BITS, 0x3F70_03EE_A209_AAA4);
        assert_eq!(f64::from_bits(R620GE_406FD0_SCALE_BITS), 0.00391_f64);
        assert_eq!(R620GE_406FD0_SCALE_BITS, 0.00391_f64.to_bits());
        assert_eq!(R620GE_406FD0_FLAG_MASK, 4);
        fn step(flag: u8, field_144: u32, field_2d4: i32) -> f32 {
            let base = if flag & R620GE_406FD0_FLAG_MASK == 0 || field_144 != 0 {
                f32::from_bits(R620GE_406FD0_BASE_25_BITS)
            } else {
                f32::from_bits(R620GE_406FD0_BASE_10_BITS)
            };
            (base as f64 + field_2d4 as f64 * f64::from_bits(R620GE_406FD0_SCALE_BITS)) as f32
        }
        assert_eq!(step(0, 0, 0).to_bits(), R620GE_406FD0_BASE_25_BITS);
        assert_eq!(step(4, 0, 0).to_bits(), R620GE_406FD0_BASE_10_BITS);
        assert_eq!(step(4, 1, 0).to_bits(), R620GE_406FD0_BASE_25_BITS);
        assert_eq!(step(0x07, 0, 0).to_bits(), R620GE_406FD0_BASE_10_BITS);
        assert_eq!(step(4, 0, 100).to_bits(), 0x4126_4189);
        assert_eq!(step(0, 0, 100).to_bits(), 0x41CB_20C5);
        assert_eq!(step(4, 0, -1000).to_bits(), 0x40C2_E148);
        assert_eq!(step(4, 0, 12345).to_bits(), 0x4269_1368);
        assert!((step(4, 0, 100) as f64 - 10.391).abs() <= 1e-6);
        assert!((step(0, 0, 100) as f64 - 25.391).abs() <= 1e-6);
        assert!((step(4, 0, 12345) as f64 - 58.26895).abs() <= 1e-5);
        assert_eq!(
            &R620GE_CODE[2][0x0C..0x13],
            &[0xF6, 0x80, 0xF0, 0x01, 0x00, 0x00, 0x04]
        );
        assert_eq!(
            &R620GE_CODE[2][0x18..0x21],
            &[0x83, 0xB8, 0x44, 0x01, 0x00, 0x00, 0x00, 0x75, 0x0F]
        );
        assert_eq!(
            &R620GE_CODE[2][0x24..0x2E],
            &[0xC7, 0x80, 0xAC, 0x02, 0x00, 0x00, 0x00, 0x00, 0x20, 0x41]
        );
        assert_eq!(
            &R620GE_CODE[2][0x33..0x3D],
            &[0xC7, 0x80, 0xAC, 0x02, 0x00, 0x00, 0x00, 0x00, 0xC8, 0x41]
        );
        assert_eq!(
            &R620GE_CODE[2][0x40..0x4C],
            &[0xDB, 0x80, 0xD4, 0x02, 0x00, 0x00, 0xDC, 0x0D, 0xC7, 0x11, 0x59, 0x00]
        );
        assert_eq!(
            &R620GE_CODE[2][0x4F..0x5E],
            &[
                0xD8, 0x80, 0xAC, 0x02, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xD9, 0x98, 0xAC, 0x02, 0x00,
                0x00
            ]
        );
    }

    #[test]
    fn r620ge_417ae0_and_417b50_run_nine_step_setup_with_one_different_callee() {
        assert_eq!(R620GE_417AE0_STEPS.len(), 9);
        assert_eq!(R620GE_417B50_STEPS.len(), 9);
        assert_eq!(R620GE_417AE0_STEPS[0], 0x0041_AFD0);
        assert_eq!(R620GE_417AE0_STEPS[1], 0x0041_6E00);
        assert_eq!(R620GE_417B50_STEPS[1], 0x0041_6B30);
        assert_eq!(R620GE_417AE0_STEPS[8], 0x0041_BB10);
        let diffs: Vec<usize> = (0..9)
            .filter(|&i| R620GE_417AE0_STEPS[i] != R620GE_417B50_STEPS[i])
            .collect();
        assert_eq!(diffs, vec![1]);
        for i in 0..9 {
            if i != 1 {
                assert_eq!(R620GE_417AE0_STEPS[i], R620GE_417B50_STEPS[i]);
            }
        }
        fn run(flag: &mut u32, log: &mut Vec<u32>, steps: &[u32], last_ret: i32) -> i32 {
            *flag = 1;
            log.extend_from_slice(steps);
            last_ret
        }
        let mut flag = 0u32;
        let mut log = Vec::new();
        assert_eq!(run(&mut flag, &mut log, &R620GE_417AE0_STEPS, 0), 0);
        assert_eq!(flag, R620GE_417AE0_FLAG_VAL);
        assert_eq!(log, R620GE_417AE0_STEPS.to_vec());
        let mut flag2 = 0u32;
        let mut log2 = Vec::new();
        assert_eq!(run(&mut flag2, &mut log2, &R620GE_417B50_STEPS, 7), 7);
        assert_eq!(log2[1], 0x0041_6B30);
        assert_eq!(R620GE_417AE0_FLAG_OFF, 0x688);
        assert_eq!(
            &R620GE_CODE[3][0x0C..0x16],
            &[0xC7, 0x80, 0x88, 0x06, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00]
        );
        assert_eq!(&R620GE_CODE[3][0x19..0x1E], &[0xE8, 0xD2, 0x34, 0x00, 0x00]);
        assert_eq!(&R620GE_CODE[4][0x21..0x26], &[0xE8, 0xBA, 0xEF, 0xFF, 0xFF]);
        assert_eq!(&R620GE_CODE[4][0x59..0x5E], &[0xE8, 0x62, 0x3F, 0x00, 0x00]);
    }

    #[test]
    fn r620ge_452bb0_requires_no_minus_one_slot_below_count() {
        assert_eq!(R620GE_452BB0_STACK_BYTES, 0x78);
        assert_eq!(R620GE_452BB0_V2_COUNT_OFF, 0x30);
        assert_eq!(R620GE_452BB0_SLOT_BASE, 8);
        assert_eq!(R620GE_452BB0_SLOT_STRIDE, 4);
        fn run(lookup: i32, count: i32, slots: &[i32]) -> i32 {
            if lookup == 0 {
                return 0;
            }
            let mut i = 0i32;
            while i < count {
                if slots[i as usize] == -1 {
                    return 0;
                }
                i += 1;
            }
            1
        }
        assert_eq!(run(0, 3, &[5, 6, 7]), 0);
        assert_eq!(run(1, 0, &[-1]), 1);
        assert_eq!(run(1, 3, &[5, 6, 7]), 1);
        assert_eq!(run(1, 3, &[5, -1, 7]), 0);
        assert_eq!(run(1, 3, &[5, 6, 7, -1]), 1);
        assert_eq!(run(1, 2, &[0, 0, -1]), 1);
        assert_eq!(run(1, -1, &[-1]), 1);
        assert_eq!(run(1, 1, &[-1]), 0);
        assert_eq!(
            &R620GE_CODE[5][0x06..0x0C],
            &[0x83, 0xEC, 0x78, 0x89, 0x45, 0xF4]
        );
        assert_eq!(
            &R620GE_CODE[5][0x0F..0x17],
            &[0x8D, 0x5D, 0x88, 0x83, 0xC0, 0x04, 0x31, 0xD2]
        );
        assert_eq!(&R620GE_CODE[5][0x17..0x1C], &[0xE8, 0x54, 0xE5, 0xFF, 0xFF]);
        assert_eq!(&R620GE_CODE[5][0x39..0x3C], &[0x3B, 0x45, 0xB8]);
        assert_eq!(&R620GE_CODE[5][0x47..0x4B], &[0x83, 0x78, 0x08, 0xFF]);
    }

    #[test]
    fn r620ge_473920_calls_item_for_upper_triangle_pairs() {
        fn run(count: i32) -> (usize, Vec<i32>) {
            let count_calls = 1usize;
            let mut items = Vec::new();
            let mut i = 0i32;
            while i < count {
                items.push(i);
                let mut j = i + 1;
                while j < count {
                    items.push(j);
                    j += 1;
                }
                i += 1;
            }
            (count_calls, items)
        }
        assert_eq!(run(0), (1, vec![]));
        assert_eq!(run(1), (1, vec![0]));
        let (calls, items) = run(3);
        assert_eq!(calls, 1);
        assert_eq!(items, vec![0, 1, 2, 1, 2, 2]);
        let (calls4, items4) = run(4);
        assert_eq!(calls4, 1);
        assert_eq!(items4.len(), 10);
        assert_eq!(items4.iter().filter(|&&x| x == 0).count(), 1);
        assert_eq!(items4.iter().filter(|&&x| x == 3).count(), 4);
        assert_eq!(items4.iter().sum::<i32>(), 20);
        assert_eq!(R620GE_473920_COUNT, 0x0047_2060);
        assert_eq!(R620GE_473920_ITEM, 0x0047_2920);
        // cmp edx,[eax] at +0x59 is followed by an unconditional jmp at +0x5B:
        // the pair comparison has no branch and its flags are overwritten at +0x41.
        assert_eq!(&R620GE_CODE[6][0x59..0x5D], &[0x3B, 0x10, 0xEB, 0xDB]);
        assert_eq!(&R620GE_CODE[6][0x07..0x0C], &[0xE8, 0x34, 0xE7, 0xFF, 0xFF]);
        assert_eq!(&R620GE_CODE[6][0x27..0x2C], &[0xE8, 0xD4, 0xEF, 0xFF, 0xFF]);
        assert_eq!(&R620GE_CODE[6][0x49..0x4E], &[0xE8, 0xB2, 0xEF, 0xFF, 0xFF]);
    }

    #[test]
    fn r620ge_518750_resets_timer_flags_and_calls_callback() {
        assert_eq!(R620GE_518750_TIMER_DUMP, [0; 7]);
        assert_eq!(R620GE_518750_ZEROED1_DUMP, [0; 7]);
        assert_eq!(R620GE_518750_ZEROED2_DUMP, [0; 7]);
        assert_eq!(R620GE_518750_IAT_DUMP, [0; 7]);
        assert_eq!(R620GE_518750_TIMER_RESET, -20);
        assert_eq!(R620GE_518750_TIMER_RESET, 0xFFFF_FFECu32 as i32);
        assert_eq!(R620GE_518750_CALLBACK_OFF, 0x54);
        fn step(
            timer: &mut i32,
            z1: &mut u32,
            z2: &mut u32,
            iat_ret: i32,
            has_cb: bool,
            cb_ret: i32,
        ) -> (i32, Option<(i32, i32)>) {
            let mut result = 0i32;
            if *timer > 0 {
                result = iat_ret;
                *timer = -20;
            }
            *z1 = 0;
            *z2 = 0;
            if has_cb {
                (cb_ret, Some((result, 0)))
            } else {
                (result, None)
            }
        }
        let mut timer = 0;
        let mut z1 = 7;
        let mut z2 = 9;
        assert_eq!(
            step(&mut timer, &mut z1, &mut z2, 123, false, 55),
            (0, None)
        );
        assert_eq!((timer, z1, z2), (0, 0, 0));
        let mut timer = 0;
        let mut z1 = 7;
        let mut z2 = 9;
        assert_eq!(
            step(&mut timer, &mut z1, &mut z2, 123, true, 55),
            (55, Some((0, 0)))
        );
        assert_eq!((timer, z1, z2), (0, 0, 0));
        let mut timer = 5;
        let mut z1 = 7;
        let mut z2 = 9;
        assert_eq!(
            step(&mut timer, &mut z1, &mut z2, 123, false, 55),
            (123, None)
        );
        assert_eq!((timer, z1, z2), (-20, 0, 0));
        let mut timer = 5;
        let mut z1 = 7;
        let mut z2 = 9;
        assert_eq!(
            step(&mut timer, &mut z1, &mut z2, 123, true, 55),
            (55, Some((123, 0)))
        );
        assert_eq!((timer, z1, z2), (-20, 0, 0));
        let mut timer = -3;
        let mut z1 = 7;
        let mut z2 = 9;
        assert_eq!(
            step(&mut timer, &mut z1, &mut z2, 123, false, 55),
            (0, None)
        );
        assert_eq!((timer, z1, z2), (-3, 0, 0));
        assert_eq!(
            &R620GE_CODE[7][0x12..0x19],
            &[0x83, 0x3D, 0xEC, 0x35, 0x85, 0x00, 0x00]
        );
        assert_eq!(
            &R620GE_CODE[7][0x22..0x28],
            &[0xFF, 0x15, 0x0C, 0x5E, 0x82, 0x00]
        );
        assert_eq!(
            &R620GE_CODE[7][0x2E..0x38],
            &[0xC7, 0x05, 0xEC, 0x35, 0x85, 0x00, 0xEC, 0xFF, 0xFF, 0xFF]
        );
        assert_eq!(
            &R620GE_CODE[7][0x3A..0x46],
            &[0x89, 0x3D, 0x94, 0x36, 0x85, 0x00, 0x89, 0x3D, 0x38, 0x36, 0x85, 0x00]
        );
        assert_eq!(
            &R620GE_CODE[7][0x4F..0x5A],
            &[0x8B, 0x45, 0xFC, 0x31, 0xD2, 0x8B, 0x4D, 0xF8, 0xFF, 0x51, 0x54]
        );
    }

    #[test]
    fn r620ge_56f7c0_dispatches_on_state_dword_and_lookup_result() {
        fn run(edx: i32, state_dword: i32, lookup: Option<i32>) -> (i32, Option<i32>, Option<u32>) {
            if edx == state_dword {
                return (1, None, Some(0x24));
            }
            match lookup {
                None => (0, Some(edx), None),
                Some(v) => (v, Some(edx), Some(8)),
            }
        }
        assert_eq!(run(0, 0, None), (1, None, Some(0x24)));
        assert_eq!(run(7, 7, Some(9)), (1, None, Some(0x24)));
        assert_eq!(run(0, 5, None), (0, Some(0), None));
        assert_eq!(run(0, 5, Some(9)), (9, Some(0), Some(8)));
        assert_eq!(run(7, 5, Some(9)), (9, Some(7), Some(8)));
        assert_eq!(R620GE_56F7C0_WRITE_OFF, 0x1C);
        assert_eq!(R620GE_56F7C0_A1_CALL_OFF, 0x24);
        assert_eq!(R620GE_56F7C0_V8_CALL_OFF, 8);
        assert_eq!(R620GE_56F7C0_V8_FIELD_OFF, 0x0C);
        assert_eq!(&R620GE_CODE[8][0x0A..0x0E], &[0x8B, 0x5C, 0x24, 0x14]);
        assert_eq!(&R620GE_CODE[8][0x10..0x15], &[0xE8, 0x9B, 0xE9, 0xFF, 0xFF]);
        assert_eq!(&R620GE_CODE[8][0x17..0x19], &[0x39, 0xC2]);
        assert_eq!(&R620GE_CODE[8][0x19..0x1B], &[0x74, 0x1C]);
        assert_eq!(&R620GE_CODE[8][0x1D..0x20], &[0x89, 0x53, 0x1C]);
        assert_eq!(&R620GE_CODE[8][0x20..0x25], &[0xE8, 0xFB, 0xEA, 0xFF, 0xFF]);
        assert_eq!(&R620GE_CODE[8][0x3F..0x42], &[0xFF, 0x56, 0x24]);
        assert_eq!(&R620GE_CODE[8][0x46..0x4A], &[0x53, 0x8B, 0x50, 0x0C]);
        assert_eq!(&R620GE_CODE[8][0x52..0x55], &[0xFF, 0x56, 0x08]);
    }

    #[test]
    fn r620ge_41d170_clamps_mode_selected_threshold() {
        assert_eq!(R620GE_41D170_MODE_DUMP, [1; 7]);
        assert_eq!(f32::from_bits(R620GE_41D170_083_BITS), 0.83f32);
        assert_eq!(f32::from_bits(R620GE_41D170_088_BITS), 0.88f32);
        assert_eq!(f32::from_bits(R620GE_41D170_095_BITS), 0.95f32);
        assert_eq!(0.83f32.to_bits(), R620GE_41D170_083_BITS);
        assert_eq!(0.88f32.to_bits(), R620GE_41D170_088_BITS);
        assert_eq!(0.95f32.to_bits(), R620GE_41D170_095_BITS);
        fn select(mode: u32) -> Option<f32> {
            match mode {
                0 => Some(f32::from_bits(R620GE_41D170_083_BITS)),
                1 => Some(f32::from_bits(R620GE_41D170_088_BITS)),
                2 => Some(f32::from_bits(R620GE_41D170_095_BITS)),
                _ => None,
            }
        }
        fn clamp(x: f32) -> f32 {
            if x.is_nan() {
                0.0
            } else if x < 0.0 {
                0.0
            } else if x > 1.0 {
                1.0
            } else {
                x
            }
        }
        assert_eq!(select(0).unwrap().to_bits(), R620GE_41D170_083_BITS);
        assert_eq!(select(1).unwrap().to_bits(), R620GE_41D170_088_BITS);
        assert_eq!(select(2).unwrap().to_bits(), R620GE_41D170_095_BITS);
        assert_eq!(select(3), None);
        assert_eq!(clamp(-1.0).to_bits(), 0);
        assert_eq!(clamp(-0.0).to_bits(), 0x8000_0000);
        assert_eq!(clamp(0.5).to_bits(), 0.5f32.to_bits());
        assert_eq!(clamp(1.0).to_bits(), 1.0f32.to_bits());
        assert_eq!(clamp(2.0).to_bits(), 1.0f32.to_bits());
        assert_eq!(clamp(f32::NAN).to_bits(), 0);
        assert_eq!(clamp(f32::INFINITY).to_bits(), 1.0f32.to_bits());
        assert_eq!(clamp(f32::NEG_INFINITY).to_bits(), 0);
        assert_eq!(
            clamp(select(R620GE_41D170_MODE_DUMP[0]).unwrap()).to_bits(),
            R620GE_41D170_088_BITS
        );
        assert_eq!(&R620GE_CODE[9][0x07..0x0C], &[0xA1, 0x10, 0x4D, 0x7C, 0x00]);
        assert_eq!(
            &R620GE_CODE[9][0x0C..0x18],
            &[0x83, 0xF8, 0x01, 0x72, 0x24, 0x76, 0x10, 0x83, 0xF8, 0x02, 0x74, 0x14]
        );
        assert_eq!(
            &R620GE_CODE[9][0x1A..0x21],
            &[0xC7, 0x45, 0xF8, 0xE1, 0x7A, 0x54, 0x3F]
        );
        assert_eq!(
            &R620GE_CODE[9][0x23..0x2A],
            &[0xC7, 0x45, 0xF8, 0xAE, 0x47, 0x61, 0x3F]
        );
        assert_eq!(
            &R620GE_CODE[9][0x2C..0x33],
            &[0xC7, 0x45, 0xF8, 0x33, 0x33, 0x73, 0x3F]
        );
        assert_eq!(
            &R620GE_CODE[9][0x39..0x45],
            &[0xD9, 0xE8, 0xD9, 0xEE, 0xD9, 0x45, 0xF8, 0xD8, 0xD1, 0xDF, 0xE0, 0x9E]
        );
        assert_eq!(
            &R620GE_CODE[9][0x45..0x54],
            &[
                0x73, 0x04, 0xD9, 0xC9, 0xEB, 0x09, 0xD8, 0xD2, 0xDF, 0xE0, 0x9E, 0x76, 0x02, 0xD9,
                0xCA
            ]
        );
    }

    #[test]
    fn r620ge_439ea0_squared_distance_to_block_bounds_midpoint() {
        assert_eq!(f32::from_bits(R620GE_439EA0_HALF_BITS), 0.5);
        assert_eq!(R620GE_439EA0_HALF_VA, 0x0059_29E9);
        let x0 = f32::from_bits(R620GE_439EA0_BLOCK0_X0_BITS);
        let x1 = f32::from_bits(R620GE_439EA0_BLOCK0_X1_BITS);
        let z0 = f32::from_bits(R620GE_439EA0_BLOCK0_Z0_BITS);
        let z1 = f32::from_bits(R620GE_439EA0_BLOCK0_Z1_BITS);
        assert_eq!(x0.to_bits(), R620GE_439EA0_BLOCK0_X0_BITS);
        assert!(x0 < x1 && z0 < z1);
        fn dist(ax: f32, az: f32, x0: f32, x1: f32, z0: f32, z1: f32) -> f32 {
            let dx = ax - (x0 + x1) * 0.5f32;
            let dz = az - 0.5f32 * (z0 + z1);
            dx * dx + dz * dz
        }
        assert_eq!(dist(0.0, 0.0, x0, x1, z0, z1).to_bits(), 0x4350_FB10);
        assert_eq!(dist(10.0, 20.0, x0, x1, z0, z1).to_bits(), 0x4443_A89E);
        assert_eq!(dist(1.5, -2.5, x0, x1, z0, z1).to_bits(), 0x430D_AC4C);
        assert_eq!(
            dist(12.109262466430664, -7.895978927612305, x0, x1, z0, z1).to_bits(),
            0
        );
        assert!((dist(0.0, 0.0, x0, x1, z0, z1) as f64 - 208.980712890625).abs() <= 1e-4);
        assert_eq!(
            dist(0.0, 0.0, x0, x1, z0, z1),
            dist(0.0, 0.0, x1, x0, z1, z0)
        );
        let bx0 = f32::from_bits(R620GE_439EA0_BLOCK1_X0_BITS);
        let bx1 = f32::from_bits(R620GE_439EA0_BLOCK1_X1_BITS);
        let bz0 = f32::from_bits(R620GE_439EA0_BLOCK1_Z0_BITS);
        let bz1 = f32::from_bits(R620GE_439EA0_BLOCK1_Z1_BITS);
        assert!(bx0 < bx1 && bz0 < bz1);
        assert_eq!(dist(0.0, 0.0, bx0, bx1, bz0, bz1).to_bits(), 0x4551_F302);
        assert_eq!(dist(10.0, 20.0, bx0, bx1, bz0, bz1).to_bits(), 0x4561_C399);
        assert_eq!(
            &R620GE_CODE[10][0x0F..0x15],
            &[0xD9, 0x80, 0x88, 0x05, 0x00, 0x00]
        );
        assert_eq!(
            &R620GE_CODE[10][0x18..0x1E],
            &[0xD8, 0x80, 0x94, 0x05, 0x00, 0x00]
        );
        assert_eq!(
            &R620GE_CODE[10][0x1E..0x24],
            &[0xD9, 0x05, 0xE9, 0x29, 0x59, 0x00]
        );
        assert_eq!(&R620GE_CODE[10][0x2B..0x2D], &[0xD8, 0x28]);
        assert_eq!(
            &R620GE_CODE[10][0x33..0x39],
            &[0xD9, 0x80, 0x90, 0x05, 0x00, 0x00]
        );
        assert_eq!(
            &R620GE_CODE[10][0x3C..0x42],
            &[0xD8, 0x80, 0x9C, 0x05, 0x00, 0x00]
        );
        assert_eq!(&R620GE_CODE[10][0x47..0x4A], &[0xD8, 0x68, 0x08]);
    }

    #[test]
    fn r620ge_44fe60_timer_threshold_with_sign_extended_value() {
        assert_eq!(R620GE_44FE60_THRESHOLD, 0x5E);
        assert_eq!(R620GE_44FE60_THRESHOLD, 94);
        fn expired(a1: Option<&[u8]>, timer: i32, raw: i32) -> bool {
            match a1 {
                None => true,
                Some(bytes) if bytes.is_empty() || bytes[0] == 0 => true,
                Some(_) => {
                    let v2 = timer.wrapping_sub(94);
                    let v = (raw as i16) as i32;
                    v <= v2
                }
            }
        }
        assert!(expired(None, 0, 0));
        assert!(expired(Some(b""), 0, 0));
        assert!(expired(Some(b"\0abc"), 0, 0));
        assert!(expired(Some(b"x"), 94, 0));
        assert!(!expired(Some(b"x"), 94, 1));
        assert!(expired(Some(b"x"), 94, -1));
        assert!(expired(Some(b"x"), 94, 0x8000));
        assert!(!expired(Some(b"x"), 94, 0x7FFF));
        assert!(expired(Some(b"x"), 93, -1));
        assert!(!expired(Some(b"x"), 93, 0));
        assert!(expired(Some(b"x"), 100, 6));
        assert!(!expired(Some(b"x"), 100, 7));
        assert_eq!(
            &R620GE_CODE[11][0x12..0x20],
            &[0x83, 0x7D, 0xF4, 0x00, 0x74, 0x08, 0x8B, 0x45, 0xF4, 0x80, 0x38, 0x00, 0x75, 0x0A]
        );
        assert_eq!(
            &R620GE_CODE[11][0x2C..0x31],
            &[0xE8, 0x1F, 0xF6, 0x04, 0x00]
        );
        assert_eq!(
            &R620GE_CODE[11][0x31..0x36],
            &[0xE8, 0xFA, 0x0A, 0x01, 0x00]
        );
        assert_eq!(&R620GE_CODE[11][0x36..0x39], &[0x83, 0xE8, 0x5E]);
        assert_eq!(
            &R620GE_CODE[11][0x41..0x46],
            &[0xE8, 0x9A, 0xF3, 0x04, 0x00]
        );
        assert_eq!(&R620GE_CODE[11][0x46..0x47], &[0x98]);
        assert_eq!(&R620GE_CODE[11][0x4D..0x50], &[0x3B, 0x45, 0xFC]);
        assert_eq!(&R620GE_CODE[11][0x50..0x52], &[0x7F, 0x0A]);
    }

    #[test]
    fn r620ge_475630_reads_version_and_gates_on_two() {
        fn run(version: u32, handler: i32) -> i32 {
            let v6 = if version == 2 { handler } else { 1 };
            if v6 != 0 {
                -1
            } else {
                0
            }
        }
        assert_eq!(run(2, 0), 0);
        assert_eq!(run(2, 1), -1);
        assert_eq!(run(2, -1), -1);
        assert_eq!(run(1, 0), -1);
        assert_eq!(run(0, 0), -1);
        assert_eq!(run(3, 0), -1);
        assert_eq!(R620GE_475630_VERSION, 2);
        assert_eq!(R620GE_475630_READ_BYTES, 4);
        assert_eq!(R620GE_475630_FSEEK, 0x0054_7E98);
        assert_eq!(R620GE_475630_FREAD, 0x0054_8010);
        assert_eq!(R620GE_475630_HANDLER, 0x0047_5590);
        assert_eq!(&R620GE_CODE[12][0x11..0x15], &[0x31, 0xDB, 0x31, 0xD2]);
        assert_eq!(
            &R620GE_CODE[12][0x15..0x1A],
            &[0xE8, 0x4E, 0x28, 0x0D, 0x00]
        );
        assert_eq!(
            &R620GE_CODE[12][0x1D..0x22],
            &[0xBB, 0x01, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R620GE_CODE[12][0x22..0x27],
            &[0xBA, 0x04, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R620GE_CODE[12][0x2A..0x2F],
            &[0xE8, 0xB1, 0x29, 0x0D, 0x00]
        );
        assert_eq!(
            &R620GE_CODE[12][0x32..0x37],
            &[0x83, 0xF8, 0x02, 0x75, 0x10]
        );
        assert_eq!(
            &R620GE_CODE[12][0x3D..0x42],
            &[0xE8, 0x1E, 0xFF, 0xFF, 0xFF]
        );
        assert_eq!(
            &R620GE_CODE[12][0x47..0x4E],
            &[0xC7, 0x45, 0xFC, 0x01, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R620GE_CODE[12][0x54..0x5B],
            &[0xB8, 0xFF, 0xFF, 0xFF, 0xFF, 0xEB, 0x02]
        );
    }

    #[test]
    fn r620ge_475800_builds_root_relative_plac_viv_path() {
        assert_eq!(R620GE_475800_PATH_STR, b"data\\plac.viv");
        assert_eq!(R620GE_475800_PATH_STR.len(), 13);
        assert!(R620GE_475800_ROOT_STR.is_empty());
        assert_eq!(R620GE_475800_ROOT_PTR, [0x0059_BAA5; 7]);
        assert_eq!(R620GE_475800_BUF_FIRST_BYTE, [0; 7]);
        fn append_sep(buf: &mut Vec<u8>) {
            if buf.is_empty() || *buf.last().unwrap() != b'\\' {
                buf.push(b'\\');
            }
        }
        let mut buf: Vec<u8> = R620GE_475800_ROOT_STR.to_vec();
        append_sep(&mut buf);
        buf.extend_from_slice(R620GE_475800_PATH_STR);
        assert_eq!(buf, b"\\data\\plac.viv".to_vec());
        assert_eq!(buf.len(), 14);
        assert_eq!(buf[0], b'\\');
        assert_eq!(&buf[1..], b"data\\plac.viv");
        let mut buf2 = b"SaveData\\".to_vec();
        append_sep(&mut buf2);
        buf2.extend_from_slice(R620GE_475800_PATH_STR);
        assert_eq!(buf2, b"SaveData\\data\\plac.viv".to_vec());
        let mut buf3 = b"Data".to_vec();
        append_sep(&mut buf3);
        buf3.extend_from_slice(R620GE_475800_PATH_STR);
        assert_eq!(buf3, b"Data\\data\\plac.viv".to_vec());
        assert_eq!(R620GE_475800_SEP_STR_VA, 0x0059_7A87);
        assert_eq!(R620GE_475800_PATH_HELPER, 0x004A_0540);
        assert_eq!(
            &R620GE_CODE[13][0x06..0x12],
            &[0x31, 0xC0, 0xBF, 0x90, 0x9E, 0x68, 0x00, 0xE8, 0xBE, 0x71, 0x08, 0x00]
        );
        assert_eq!(
            &R620GE_CODE[13][0x2E..0x35],
            &[0x89, 0xF8, 0xBE, 0x3D, 0x45, 0x59, 0x00]
        );
        assert_eq!(
            &R620GE_CODE[13][0x35..0x3A],
            &[0xE8, 0x06, 0xAD, 0x02, 0x00]
        );
        assert_eq!(
            &R620GE_CODE[13][0x3B..0x43],
            &[0x2B, 0xC9, 0x49, 0xB0, 0x00, 0xF2, 0xAE, 0x4F]
        );
    }
}
