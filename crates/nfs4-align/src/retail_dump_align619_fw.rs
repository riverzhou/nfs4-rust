//! Round 619 Batch FW -- dump-numeric alignment of 14 functions (83-85 B).
//!
//! Every code byte, direct `call rel32` target and immediate quoted below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! Global/table values quoted in the tests were read through the same kit.
//! No image or perceptual metric is involved.

#![allow(dead_code)]

pub const R619FW_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R619FW_NAMES: [&str; 14] = [
    "sub_472000",
    "sub_473670",
    "sub_4A90B0",
    "sub_5695D0",
    "sub_56DF70",
    "sub_41E990",
    "sub_481F00",
    "sub_48AE90",
    "sub_4C6700",
    "sub_4DF400",
    "sub_517DB0",
    "sub_580780",
    "sub_40A500",
    "sub_40CC60",
];

pub const R619FW_EAS: [u32; 14] = [
    0x00472000, 0x00473670, 0x004A90B0, 0x005695D0, 0x0056DF70, 0x0041E990, 0x00481F00, 0x0048AE90,
    0x004C6700, 0x004DF400, 0x00517DB0, 0x00580780, 0x0040A500, 0x0040CC60,
];

pub const R619FW_SIZES: [u16; 14] = [83, 83, 83, 83, 83, 84, 84, 84, 84, 84, 84, 84, 85, 85];

pub const R619FW_CODE_SHA256: [&str; 14] = [
    "27f54c3c88fad433f39662aa3327a25b49997de47dba0f747e95be330948400e",
    "66a381fcadd438a0ce87a8ce80bcc7952381022b79de9c5a72a9975226d3165b",
    "e6e7985fc02e27e0ba403e9c272155ea19f187285a698f990d567bda8ccc6682",
    "59b0af0a19dfb713347f9b33532b2f17db9b241df866578742458e1ea13c80fc",
    "04d4386bfa42c37b885729b7b0e8cfb26ec6c4401a25e3f01a14a1350b70a31a",
    "d2810330c1b24bd1bfb1a461d1eac1bcc845813ac30db7b579c10ee0e3ce5aec",
    "f45ffb4f4ecb91ae4a852844a4b43a129b821ef764f74b5f6ddfe5f8a20c447f",
    "a85ee93ffc6e6f7d7b0c9c754b775158aeb9cbc5458a977235a496c1adbc1807",
    "dd72f7c7fad23563f119251b3f79d6eac09b571d64df4587ad0c2d2ead0a722d",
    "56cc7c4c984d3b400b5462179d776fe554433222b715610122aa6b6679d42330",
    "766808ecb582311ac4590e748c6a6cc7afba0e7495b0188ae031a06a86793fe2",
    "63421cabf1c5714832a7b66ed513fc36bb243065ac9ce272b564860ec82a406e",
    "8daff26a7352ec5172b87d37da17a18c855bd09a4a9174a878035954f4cc9da4",
    "f5c568be34b332afa6cad88756223f46d7d79e2c98b59b16935730d810bd0e7c",
];

pub const R619FW_CODE_FNV64: [u64; 14] = [
    0xBFE4EDAEE11D6164,
    0x54C07AAE418C5081,
    0xA3B6B3C9C10EB624,
    0xAF66BFE7315488E4,
    0x1461F632045D25EE,
    0xA9BB46381D3D7628,
    0xE99E0DC72EAA9965,
    0x1DB91B156FEDE104,
    0x711BCD7A868BD5E7,
    0x28A72E98E51BAC40,
    0xCFEB5D11A78AB385,
    0xB2A5A70DB734E38F,
    0x720EDEA3D8B5C1F6,
    0xF40884A3362B7F65,
];

pub const R619FW_CODE: [&[u8]; 14] = [
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0xE8, 0x60, 0xFF, 0xFF,
        0xFF, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x75, 0x0A, 0x8B, 0x45, 0xF4, 0xA3, 0x24,
        0xA2, 0x68, 0x00, 0xEB, 0x2A, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x4D, 0xF8, 0x85,
        0xC9, 0x74, 0x10, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0xE8, 0x55, 0xFF, 0xFF, 0xFF, 0x89,
        0x45, 0xF8, 0xEB, 0xE9, 0x8B, 0x45, 0xF4, 0x8B, 0x55, 0xFC, 0x89, 0x02, 0x8B, 0x45, 0xF4,
        0x89, 0x08, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0xA1, 0x24, 0xA2, 0x68, 0x00, 0x89, 0x45, 0xFC,
        0x8B, 0x55, 0xFC, 0x85, 0xD2, 0x74, 0x30, 0x8B, 0x45, 0xFC, 0x8B, 0x00, 0xA3, 0x24, 0xA2,
        0x68, 0x00, 0x8B, 0x45, 0xFC, 0xF6, 0x80, 0x78, 0x03, 0x00, 0x00, 0x08, 0x74, 0x08, 0x8B,
        0x45, 0xFC, 0xE8, 0xCC, 0x1C, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xE8, 0x24, 0x00, 0x00, 0x00,
        0x8B, 0x45, 0xFC, 0xE8, 0x7C, 0x24, 0x0D, 0x00, 0xEB, 0xC1, 0x89, 0x15, 0x24, 0xA2, 0x68,
        0x00, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x88, 0x45, 0xF8, 0x88, 0x55, 0xFC, 0x31,
        0xC0, 0x8A, 0x45, 0xFC, 0x50, 0x31, 0xC0, 0x8A, 0x45, 0xF8, 0x50, 0x68, 0x97, 0x80, 0x59,
        0x00, 0x68, 0xD0, 0x14, 0x74, 0x00, 0xE8, 0xA7, 0xCD, 0x09, 0x00, 0x83, 0xC4, 0x10, 0x6A,
        0x00, 0x6A, 0x00, 0x6A, 0x01, 0xB9, 0x10, 0x8C, 0x5B, 0x00, 0xBB, 0x01, 0x00, 0x00, 0x00,
        0x6A, 0x00, 0xBA, 0x08, 0x8C, 0x5B, 0x00, 0xB8, 0x02, 0x00, 0x00, 0x00, 0xE8, 0x03, 0x89,
        0xFD, 0xFF, 0x89, 0xEC, 0x5D, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x8B, 0x0D, 0xE0, 0x6C, 0x5C, 0x00, 0xA1, 0xE4, 0x6C, 0x5C, 0x00, 0x3B,
        0x05, 0x88, 0x6C, 0x5C, 0x00, 0x73, 0x04, 0x31, 0xC0, 0xEB, 0x2F, 0x85, 0xC0, 0x7E, 0x26,
        0x8B, 0x1D, 0xE4, 0x6C, 0x5C, 0x00, 0x89, 0xCA, 0x31, 0xC0, 0xC1, 0xE3, 0x02, 0x83, 0x3C,
        0x02, 0x00, 0x75, 0x0C, 0x31, 0xC0, 0x89, 0x0D, 0xE0, 0x6C, 0x5C, 0x00, 0x5A, 0x59, 0x5B,
        0xC3, 0x83, 0xC0, 0x04, 0x39, 0xD8, 0x7C, 0xE7, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0x0D,
        0xE0, 0x6C, 0x5C, 0x00, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x56, 0x89, 0xC3, 0x89, 0xD6, 0x8B, 0x50, 0x18, 0x52, 0xFF, 0x15, 0xF0, 0xF4,
        0x58, 0x00, 0x85, 0xF6, 0x74, 0x1C, 0x8B, 0x43, 0x0C, 0xC7, 0x06, 0x00, 0x00, 0x00, 0x00,
        0x8B, 0x0B, 0x89, 0x73, 0x0C, 0x41, 0x89, 0x0B, 0x85, 0xC0, 0x75, 0x15, 0x89, 0x73, 0x08,
        0x80, 0x4B, 0x04, 0x01, 0x8B, 0x73, 0x18, 0x56, 0xFF, 0x15, 0xD0, 0xF5, 0x58, 0x00, 0x5E,
        0x59, 0x5B, 0xC3, 0x89, 0x30, 0x80, 0x4B, 0x04, 0x01, 0x8B, 0x73, 0x18, 0x56, 0xFF, 0x15,
        0xD0, 0xF5, 0x58, 0x00, 0x5E, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x31, 0xD2, 0x89, 0x55, 0xFC, 0xEB, 0x06, 0x8B,
        0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x81, 0x7D, 0xFC, 0x00, 0x01, 0x00, 0x00, 0x7D, 0x16, 0x8B,
        0x55, 0xFC, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0x83, 0x3C, 0xC5, 0xBC,
        0xD0, 0x5C, 0x00, 0x00, 0x75, 0xDB, 0x81, 0x7D, 0xFC, 0x00, 0x01, 0x00, 0x00, 0x75, 0x0A,
        0xB8, 0xFF, 0xFF, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0x8B, 0x45, 0xFC, 0x89, 0x45,
        0xF8, 0x8B, 0x45, 0xF8, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xFC, 0x31, 0xD2, 0x89, 0x55, 0xF8,
        0x80, 0x3D, 0x08, 0x6D, 0x72, 0x00, 0x00, 0x74, 0x34, 0x8B, 0x45, 0xFC, 0x66, 0x3D, 0x1B,
        0x00, 0x72, 0x25, 0x76, 0x11, 0x66, 0x3D, 0x20, 0x00, 0x74, 0x14, 0xEB, 0x21, 0xC7, 0x45,
        0xF8, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x18, 0xC7, 0x45, 0xF8, 0x03, 0x00, 0x00, 0x00, 0xEB,
        0x0F, 0xC7, 0x45, 0xF8, 0x02, 0x00, 0x00, 0x00, 0xEB, 0x06, 0x66, 0x3D, 0x0D, 0x00, 0x74,
        0xDF, 0x8B, 0x45, 0xF8, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x8B, 0x45, 0xF4,
        0x66, 0x8B, 0x50, 0x0C, 0x8B, 0x45, 0xF4, 0x66, 0x89, 0x50, 0x28, 0x8B, 0x45, 0xF4, 0x66,
        0x8B, 0x50, 0x0E, 0x8B, 0x45, 0xF4, 0x66, 0x89, 0x50, 0x26, 0x8B, 0x45, 0xF4, 0x66, 0x8B,
        0x50, 0x58, 0x8B, 0x45, 0xF4, 0x66, 0x89, 0x50, 0x2A, 0x8B, 0x45, 0xF4, 0x66, 0x8B, 0x50,
        0x5A, 0x8B, 0x45, 0xF4, 0x66, 0x89, 0x50, 0x2C, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B,
        0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC,
        0x00, 0x74, 0x3B, 0x8B, 0x45, 0xFC, 0xBB, 0xA8, 0x18, 0x00, 0x00, 0xBA, 0xD8, 0x2E, 0x78,
        0x00, 0xE8, 0x2C, 0x72, 0x08, 0x00, 0x8B, 0x15, 0x7C, 0x47, 0x78, 0x00, 0x8D, 0x1C, 0xD5,
        0x00, 0x00, 0x00, 0x00, 0x01, 0xD3, 0x01, 0xDB, 0x8B, 0x45, 0xFC, 0xBA, 0x80, 0x47, 0x78,
        0x00, 0xB9, 0x01, 0x00, 0x00, 0x00, 0xE8, 0x09, 0x72, 0x08, 0x00, 0x89, 0x0D, 0x00, 0x3C,
        0x7C, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xBA, 0x94,
        0xA8, 0x81, 0x00, 0xE8, 0xC9, 0x21, 0x04, 0x00, 0x8B, 0x45, 0xFC, 0x80, 0xB8, 0x98, 0xA8,
        0x81, 0x00, 0x00, 0x75, 0x15, 0xA0, 0x97, 0xA8, 0x81, 0x00, 0x24, 0x0F, 0x8B, 0x55, 0xFC,
        0x88, 0x82, 0x98, 0xA8, 0x81, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0xA0, 0x97, 0xA8, 0x81,
        0x00, 0x24, 0x0F, 0x8B, 0x55, 0xFC, 0x88, 0x82, 0x98, 0xA8, 0x81, 0x00, 0x80, 0x25, 0x97,
        0xA8, 0x81, 0x00, 0xF0, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x31, 0xD2,
        0x89, 0x55, 0xFC, 0x83, 0x3D, 0xE8, 0x35, 0x85, 0x00, 0x00, 0x74, 0x15, 0x52, 0x52, 0x8B,
        0x1D, 0xE8, 0x35, 0x85, 0x00, 0x53, 0xFF, 0x15, 0x9C, 0x5E, 0x82, 0x00, 0x83, 0xC4, 0x0C,
        0x89, 0x45, 0xFC, 0x31, 0xF6, 0x89, 0x35, 0x84, 0x36, 0x85, 0x00, 0x8B, 0x45, 0xF8, 0x83,
        0x78, 0x54, 0x00, 0x74, 0x0B, 0x8B, 0x45, 0xFC, 0x31, 0xD2, 0x8B, 0x4D, 0xF8, 0xFF, 0x51,
        0x54, 0x89, 0xEC, 0x5D, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x85, 0xC0, 0x75, 0x05, 0xB8, 0x80, 0x02, 0x00, 0x00, 0x85, 0xD2, 0x75, 0x05, 0xBA, 0xE0,
        0x01, 0x00, 0x00, 0x85, 0xDB, 0x75, 0x05, 0xBB, 0x10, 0x00, 0x00, 0x00, 0x89, 0x1D, 0x30,
        0x39, 0x5C, 0x00, 0x8B, 0x1D, 0x40, 0x39, 0x5C, 0x00, 0xA3, 0x28, 0x39, 0x5C, 0x00, 0x29,
        0xD8, 0xA3, 0x48, 0x39, 0x5C, 0x00, 0xA1, 0x44, 0x39, 0x5C, 0x00, 0x89, 0x15, 0x2C, 0x39,
        0x5C, 0x00, 0x29, 0xC2, 0x89, 0x15, 0x4C, 0x39, 0x5C, 0x00, 0x83, 0x3D, 0x08, 0x39, 0x5C,
        0x00, 0x00, 0x0F, 0x84, 0xAD, 0xA5, 0xFE, 0xFF, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x89, 0x5D, 0xFC,
        0x8B, 0x45, 0xF4, 0x8B, 0x80, 0x18, 0x02, 0x00, 0x00, 0x8B, 0x40, 0x6C, 0xC1, 0xE0, 0x05,
        0x8B, 0x90, 0x98, 0xBC, 0x5A, 0x00, 0x8B, 0x14, 0x95, 0x40, 0xBC, 0x5A, 0x00, 0x8B, 0x45,
        0xF8, 0x89, 0x10, 0x8B, 0x45, 0xF4, 0x8B, 0x80, 0x18, 0x02, 0x00, 0x00, 0x8B, 0x40, 0x6C,
        0xC1, 0xE0, 0x05, 0x8B, 0x90, 0x9C, 0xBC, 0x5A, 0x00, 0x8B, 0x14, 0x95, 0x60, 0xBC, 0x5A,
        0x00, 0x8B, 0x45, 0xFC, 0x89, 0x10, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x80, 0xA0,
        0xA8, 0x05, 0x00, 0x00, 0xFB, 0x8B, 0x45, 0xFC, 0x8B, 0x15, 0x3C, 0xCA, 0x5C, 0x00, 0x4A,
        0xC6, 0x40, 0x04, 0x01, 0x89, 0x15, 0x3C, 0xCA, 0x5C, 0x00, 0x8B, 0x45, 0xFC, 0xF6, 0x80,
        0xF8, 0x01, 0x00, 0x00, 0x10, 0x74, 0x08, 0x8B, 0x45, 0xFC, 0xE8, 0x54, 0xBD, 0x00, 0x00,
        0x8B, 0x45, 0xFC, 0xF6, 0x80, 0xF8, 0x01, 0x00, 0x00, 0x20, 0x74, 0x08, 0x8B, 0x45, 0xFC,
        0xE8, 0xF0, 0x6B, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
];

pub const R619FW_472000_HEADS: [u32; 7] = [
    0x052EF880, 0x0295F880, 0x02A0F880, 0x0297F880, 0x0295F880, 0x0295F880, 0x028DF880,
];

pub const R619FW_472000_FIRST_NEXT: [u32; 7] = [
    0x052F02B8, 0x029602B8, 0x02A102B8, 0x029802B8, 0x029602B8, 0x029602B8, 0x028E02B8,
];

pub const R619FW_472000_TAILS: [u32; 7] = [
    0x052F48B0, 0x029648B0, 0x02A148B0, 0x029848B0, 0x029648B0, 0x029648B0, 0x028E48B0,
];

pub const R619FW_473670_NODE_FLAGS: [u8; 23] = [
    0x02, 0x02, 0x03, 0x03, 0x02, 0x02, 0xA2, 0xA2, 0x02, 0x01, 0x02, 0x02, 0x22, 0x22, 0x02, 0x02,
    0x12, 0x13, 0x12, 0x13, 0x11, 0x12, 0x20,
];

pub const R619FW_473670_TAIL_FLAG: [u8; 7] = [0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20];

pub const R619FW_473670_FLAG8_COUNT: [u8; 7] = [0, 0, 0, 0, 0, 0, 0];

pub const R619FW_472000_LIST_LEN: [u8; 7] = [23, 23, 23, 23, 23, 23, 23];

pub const R619FW_4A90B0_FMT_ADDR: u32 = 0x0059_8097;
pub const R619FW_4A90B0_FMT: &[u8] = b"Min Value %d, Max Value %d";
pub const R619FW_4A90B0_BUF: u32 = 0x0074_14D0;
pub const R619FW_4A90B0_WARNING_PTR: u32 = 0x0059_813C;
pub const R619FW_4A90B0_OK_PTR: u32 = 0x0059_8145;
pub const R619FW_4A90B0_WARNING: &[u8] = b"Warning!";
pub const R619FW_4A90B0_OK: &[u8] = b"OK";
pub const R619FW_4A90B0_DIALOG_ARGS: [u32; 8] = [2, 0x005B_8C08, 0x005B_8C10, 1, 0, 1, 0, 0];

pub const R619FW_5695D0_PTR: [u32; 7] = [
    0x001C7AA0, 0x001E7848, 0x001E7848, 0x001F7830, 0x001E7830, 0x001F7760, 0x001E7770,
];

pub const R619FW_5695D0_COUNT: [u32; 7] = [
    0x0000000B, 0x0000000B, 0x0000000B, 0x0000000B, 0x0000000B, 0x0000000B, 0x0000000B,
];

pub const R619FW_5695D0_THRESHOLD: [u32; 7] = [
    0x00000014, 0x00000014, 0x00000014, 0x00000014, 0x00000014, 0x00000014, 0x00000014,
];

pub const R619FW_5695D0_FIRST_WORDS: [[u32; 4]; 7] = [
    [952, 956, 960, 968],
    [248, 256, 260, 416],
    [256, 264, 268, 408],
    [400, 408, 412, 416],
    [408, 416, 420, 436],
    [772, 744, 788, 392],
    [808, 836, 696, 388],
];

pub const R619FW_56DF70_LOCK_THUNK: [u32; 7] = [
    0x778E00C0, 0x778E00C0, 0x778E00C0, 0x778E00C0, 0x778E00C0, 0x77B800C0, 0x77B800C0,
];

pub const R619FW_56DF70_UNLOCK_THUNK: [u32; 7] = [
    0x778DE8C0, 0x778DE8C0, 0x778DE8C0, 0x778DE8C0, 0x778DE8C0, 0x77B7E8C0, 0x77B7E8C0,
];

pub const R619FW_41E990_FIRST_FIELD: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

pub const R619FW_481F00_FLAG: [u8; 7] = [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];

pub const R619FW_48AE90_SRC_DST: [(usize, usize); 4] = [(6, 20), (7, 19), (44, 21), (45, 22)];

pub const R619FW_4C6700_COUNT_78477C: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

pub const R619FW_4C6700_GLOBAL_7C3C00: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

pub const R619FW_4C6700_TAG1: u32 = 0x0078_2ED8;
pub const R619FW_4C6700_TAG2: u32 = 0x0078_4780;
pub const R619FW_4C6700_SIZE1: u32 = 0x18A8;
pub const R619FW_4C6700_SIZE_STRIDE: u32 = 18;
pub const R619FW_4C6700_FREE_THUNK: u32 = 0x0054_D950;
pub const R619FW_4C6700_FREE_TARGET: u32 = 0x0056_7440;

pub const R619FW_4DF400_WORD_8554B0_0: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x07000000, 0x00000000, 0x00000000,
];

pub const R619FW_4DF400_BYTE_81A897: [u8; 7] = [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];

pub const R619FW_4DF400_TABLE_81A898: [[u8; 16]; 7] = [
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00,
    ],
    [
        0x07, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00,
    ],
];

pub const R619FW_517DB0_HANDLE_8535E8: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

pub const R619FW_517DB0_FLAG_853684: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

pub const R619FW_517DB0_CB_825E9C: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

pub const R619FW_580780_GLOBALS: [[u32; 8]; 7] = [
    [0x10, 0x280, 0x280, 0x1E0, 0x1E0, 0x0, 0x0, 0x1],
    [0x10, 0x280, 0x280, 0x1E0, 0x1E0, 0x0, 0x0, 0x1],
    [0x10, 0x280, 0x280, 0x1E0, 0x1E0, 0x0, 0x0, 0x1],
    [0x10, 0x280, 0x280, 0x1E0, 0x1E0, 0x0, 0x0, 0x1],
    [0x10, 0x280, 0x280, 0x1E0, 0x1E0, 0x0, 0x0, 0x1],
    [0x10, 0x280, 0x280, 0x1E0, 0x1E0, 0x0, 0x0, 0x1],
    [0x10, 0x280, 0x280, 0x1E0, 0x1E0, 0x0, 0x0, 0x1],
];

pub const R619FW_40A500_X_TABLE: [u32; 16] = [
    0x00000000, 0x7FD2D606, 0x7F58CA06, 0x7FFAFA27, 0x7FF4281B, 0x7FF4B24A, 0x7FFF7F7F, 0x00000000,
    0xFFFFD573, 0xFF7D5415, 0xFFFFF9A0, 0xFFB97A04, 0xFFD2CA56, 0xFF965B5C, 0xFFFFFDFD, 0xFF80FFFC,
];

pub const R619FW_40A500_Y_TABLE: [u32; 16] = [
    0xFFFFD573, 0xFF7D5415, 0xFFFFF9A0, 0xFFB97A04, 0xFFD2CA56, 0xFF965B5C, 0xFFFFFDFD, 0xFF80FFFC,
    0x005912B7, 0x00000000, 0x00000002, 0x00000002, 0x00000002, 0x00FFFFFF, 0x00000004, 0x00000000,
];

pub const R619FW_40A500_X_INDEX: [u32; 8] = [
    0x00000004, 0x00000000, 0x00000001, 0x00000003, 0x00000000, 0x00000000, 0x00000002, 0x00000000,
];

pub const R619FW_40A500_Y_INDEX: [u32; 8] = [
    0x00000000, 0x00000001, 0x00000005, 0x00000000, 0x00000003, 0x00000004, 0x00000003, 0x00000000,
];

pub const R619FW_40CC60_COUNTER_5CCA3C: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

// ===========================================================================
// Shared helpers
// ===========================================================================

pub fn r619fw_fnv64(data: &[u8]) -> u64 {
    let mut h = 0xCBF2_9CE4_8422_2325u64;
    for &b in data {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

/// Decode the `call rel32` target at `off` in a dumped body.
pub fn r619fw_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let end = off.checked_add(5)?;
    if code.get(off..end)?.first() != Some(&0xE8) {
        return None;
    }
    let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
    Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
}

/// Direct `call rel32` sites as (offset in body, target VA).
pub const R619FW_DIRECT_CALLS: [&[(u16, u32)]; 14] = [
    &[(0x0B, 0x0047_1F70), (0x36, 0x0047_1F90)],
    &[
        (0x2F, 0x0047_5370),
        (0x37, 0x0047_36D0),
        (0x3F, 0x0054_5B30),
    ],
    &[(0x24, 0x0054_5E80), (0x48, 0x0048_1A00)],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[(0x1F, 0x0054_D950), (0x42, 0x0054_D950)],
    &[(0x12, 0x0052_15E0)],
    &[],
    &[],
    &[],
    &[(0x37, 0x0041_89F0), (0x4B, 0x0040_38A0)],
];

// ===========================================================================
// 0x00472000 -- 83 B: append a1 to the global singly-linked list (0x68A224).
// ===========================================================================

/// `sub_471F70` returns the head (0x68A224), `sub_471F90` advances to the next
/// dword; the loop leaves the tail in v4, links tail->a1 and clears a1->next.
/// Empty list: head=a1 and a1->next is NOT touched.
pub trait R619fw472000Links {
    fn next(&mut self, node: u32) -> u32;
    fn set_next(&mut self, node: u32, next: u32);
}

pub fn r619fw_472000(head: &mut u32, a1: u32, links: &mut impl R619fw472000Links) -> u32 {
    if *head == 0 {
        *head = a1;
    } else {
        let mut cursor = *head;
        let mut tail = 0u32;
        while cursor != 0 {
            tail = cursor;
            cursor = links.next(cursor);
        }
        links.set_next(tail, a1);
        links.set_next(a1, 0);
    }
    a1
}

// ===========================================================================
// 0x00473670 -- 83 B: drain the global list, freeing each node.
// ===========================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum R619fw473670Event {
    Flag8(u32),
    Step(u32),
    Free(u32),
}

pub fn r619fw_473670(
    head: &mut u32,
    mut next: impl FnMut(u32) -> u32,
    mut flag_byte: impl FnMut(u32) -> u8,
    mut event: impl FnMut(R619fw473670Event),
) -> u32 {
    while *head != 0 {
        let node = *head;
        *head = next(node);
        if flag_byte(node) & 8 != 0 {
            event(R619fw473670Event::Flag8(node));
        }
        event(R619fw473670Event::Step(node));
        event(R619fw473670Event::Free(node));
    }
    *head = 0;
    0
}

// ===========================================================================
// 0x004A90B0 -- 83 B: sprintf range message and open the dialog.
// ===========================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R619fw481a00Args {
    pub eax: u32,
    pub edx: u32,
    pub ecx: u32,
    pub ebx: u32,
    pub s0: u32,
    pub s1: u32,
    pub s2: u32,
    pub s3: u32,
}

pub fn r619fw_4a90b0(
    a1: u8,
    a2: u8,
    mut sprintf: impl FnMut(&[u8], u8, u8) -> Vec<u8>,
    mut dialog: impl FnMut(R619fw481a00Args) -> i32,
) -> i32 {
    let _buf = sprintf(R619FW_4A90B0_FMT, a1, a2);
    dialog(R619fw481a00Args {
        eax: 2,
        edx: R619FW_4A90B0_DIALOG_ARGS[1],
        ecx: R619FW_4A90B0_DIALOG_ARGS[2],
        ebx: 1,
        s0: 0,
        s1: 1,
        s2: 0,
        s3: 0,
    })
}

// ===========================================================================
// 0x005695D0 -- 83 B: predicate over count/threshold and the pointer array.
// ===========================================================================

/// Returns `(eax, value written back to 0x5C6CE0)`.  The function always
/// writes the original pointer value back to 0x5C6CE0.
pub fn r619fw_5695d0(ptr: u32, count: u32, threshold: u32, words: &[u32]) -> (u32, u32) {
    if count < threshold {
        return (0, ptr);
    }
    if (count as i32) <= 0 {
        return (1, ptr);
    }
    for i in 0..count as usize {
        if words[i] == 0 {
            return (0, ptr);
        }
    }
    (1, ptr)
}

// ===========================================================================
// 0x0056DF70 -- 83 B: critical-section protected tail enqueue.
// ===========================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R619fw56df70Queue {
    pub count: u32,
    pub flags: u8,
    pub head: u32,
    pub tail: u32,
    pub lock: u32,
}

/// Node ids are 1-based indices into `next`; 0 is the null pointer.
pub fn r619fw_56df70(
    q: &mut R619fw56df70Queue,
    node: u32,
    next: &mut [u32],
    mut lock: impl FnMut(u32),
    mut unlock: impl FnMut(u32),
) {
    lock(q.lock);
    if node != 0 {
        let old_tail = q.tail;
        next[(node - 1) as usize] = 0;
        q.count = q.count.wrapping_add(1);
        q.tail = node;
        if old_tail == 0 {
            q.head = node;
        } else {
            next[(old_tail - 1) as usize] = node;
        }
        q.flags |= 1;
    }
    unlock(q.lock);
}

// ===========================================================================
// 0x0041E990 -- 84 B: first free slot in the 256 x 24-byte table (0x5CD0BC).
// ===========================================================================

pub fn r619fw_41e990(first_fields: &[u32; 256]) -> i32 {
    let mut i = 0usize;
    while i < 256 && first_fields[i] != 0 {
        i += 1;
    }
    if i == 256 {
        -1
    } else {
        i as i32
    }
}

// ===========================================================================
// 0x00481F00 -- 84 B: text-input key classification when 0x726D08 is enabled.
// ===========================================================================

pub fn r619fw_481f00(enabled: u8, a1: u16) -> i32 {
    if enabled == 0 {
        return 0;
    }
    if a1 < 0x1B {
        return (a1 == 13) as i32;
    }
    if a1 <= 0x1B {
        return 3;
    }
    if a1 == 32 {
        return 2;
    }
    0
}

// ===========================================================================
// 0x0048AE90 -- 84 B: four u16 field copies, returns a2.
// ===========================================================================

pub fn r619fw_48ae90(rec: &mut [u16], a2: i32) -> i32 {
    rec[20] = rec[6];
    rec[19] = rec[7];
    rec[21] = rec[44];
    rec[22] = rec[45];
    a2
}

// ===========================================================================
// 0x004C6700 -- 84 B: two register-level calls to the 0x54D950 thunk
// (which jumps to 0x567440); stores the post-call ECX into 0x7C3C00.
// ===========================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R619fw4c6700Call {
    pub eax: u32,
    pub edx: u32,
    pub ebx: u32,
    pub ecx_set: bool,
    pub ecx: u32,
}

pub fn r619fw_4c6700(
    result: u32,
    count_78477c: u32,
    global_7c3c00: &mut u32,
    mut call: impl FnMut(R619fw4c6700Call) -> (u32, u32),
) -> u32 {
    if result == 0 {
        return 0;
    }
    let _ = call(R619fw4c6700Call {
        eax: result,
        edx: R619FW_4C6700_TAG1,
        ebx: R619FW_4C6700_SIZE1,
        ecx_set: false,
        ecx: 0,
    });
    let (eax, ecx) = call(R619fw4c6700Call {
        eax: result,
        edx: R619FW_4C6700_TAG2,
        ebx: count_78477c.wrapping_mul(R619FW_4C6700_SIZE_STRIDE),
        ecx_set: true,
        ecx: 1,
    });
    *global_7c3c00 = ecx;
    eax
}

// ===========================================================================
// 0x004DF400 -- 84 B: copy 0x8554B0[a1] into 0x81A894, take low nibble of
// 0x81A897 into table[a1], clear the low nibble if the slot was non-zero.
// ===========================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct R619fw4df400State {
    pub byte_81a897: u8,
    pub table_81a898: [u8; 16],
}

pub fn r619fw_4df400(
    a1: usize,
    state: &mut R619fw4df400State,
    mut table_word_8554b0: impl FnMut(usize) -> u32,
) -> u8 {
    let word = table_word_8554b0(a1);
    state.byte_81a897 = (word >> 24) as u8;
    let low = state.byte_81a897 & 0x0F;
    if state.table_81a898[a1] != 0 {
        state.table_81a898[a1] = low;
        state.byte_81a897 &= 0xF0;
    } else {
        state.table_81a898[a1] = low;
    }
    low
}

// ===========================================================================
// 0x00517DB0 -- 84 B: release a global handle, clear 0x853684, then optional
// vtable callback at +0x54.
// ===========================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R619fw517db0State {
    pub handle_8535e8: u32,
    pub flag_853684: u32,
}

pub fn r619fw_517db0(
    a1: u32,
    fn_54: Option<u32>,
    state: &mut R619fw517db0State,
    mut call_825e9c: impl FnMut(u32, u32, u32) -> u32,
    mut call_54: impl FnMut(u32, u32) -> u32,
) -> u32 {
    let mut result = 0u32;
    if state.handle_8535e8 != 0 {
        result = call_825e9c(state.handle_8535e8, 0, 0);
    }
    state.flag_853684 = 0;
    if fn_54.is_some() {
        return call_54(a1, 0);
    }
    result
}

// ===========================================================================
// 0x00580780 -- 84 B: display geometry defaults and derived widths/heights.
// ===========================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R619fw580780State {
    pub dword_5c3930: u32,
    pub dword_5c3928: u32,
    pub dword_5c3948: u32,
    pub dword_5c392c: u32,
    pub dword_5c394c: u32,
    pub dword_5c3940: u32,
    pub dword_5c3944: u32,
    pub dword_5c3908: u32,
}

pub fn r619fw_580780(
    a1: u32,
    a2: u32,
    a3: u32,
    state: &mut R619fw580780State,
    mut tail_56ad80: impl FnMut(u32, u32) -> u32,
) -> u32 {
    let a1 = if a1 == 0 { 640 } else { a1 };
    let a2 = if a2 == 0 { 480 } else { a2 };
    let a3 = if a3 == 0 { 16 } else { a3 };
    state.dword_5c3930 = a3;
    state.dword_5c3928 = a1;
    state.dword_5c3948 = a1.wrapping_sub(state.dword_5c3940);
    let old44 = state.dword_5c3944;
    state.dword_5c392c = a2;
    state.dword_5c394c = a2.wrapping_sub(old44);
    if state.dword_5c3908 == 0 {
        return tail_56ad80(old44, a2.wrapping_sub(old44));
    }
    old44
}

// ===========================================================================
// 0x0040A500 -- 85 B: two table lookups keyed by [a1+0x218]+0x6C.
// ===========================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R619fw40a500Object {
    pub ptr_218: u32,
    pub index_6c: u32,
}

pub fn r619fw_40a500(
    obj: &R619fw40a500Object,
    out1: &mut u32,
    out2: &mut u32,
    out2_addr: u32,
) -> u32 {
    let _ = obj.ptr_218;
    let idx = obj.index_6c as usize;
    *out1 = R619FW_40A500_X_TABLE[R619FW_40A500_X_INDEX[idx] as usize];
    *out2 = R619FW_40A500_Y_TABLE[R619FW_40A500_Y_INDEX[idx] as usize];
    out2_addr
}

// ===========================================================================
// 0x0040CC60 -- 85 B: clear bit 2 of +0x5A8, decrement 0x5CCA3C, mark +4=1,
// and dispatch the +0x1F8 bit 0x10 / 0x20 callbacks.
// ===========================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R619fw40cc60Rec {
    pub byte_5a8: u8,
    pub byte_4: u8,
    pub byte_1f8: u8,
}

pub fn r619fw_40cc60(
    rec: &mut R619fw40cc60Rec,
    a1_addr: u32,
    counter_5cca3c: &mut u32,
    mut on_4189f0: impl FnMut(u32),
    mut on_4038a0: impl FnMut(u32) -> u32,
) -> u32 {
    rec.byte_5a8 &= 0xFB;
    *counter_5cca3c = counter_5cca3c.wrapping_sub(1);
    rec.byte_4 = 1;
    if rec.byte_1f8 & 0x10 != 0 {
        on_4189f0(a1_addr);
    }
    if rec.byte_1f8 & 0x20 != 0 {
        return on_4038a0(a1_addr);
    }
    a1_addr
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn r619fw_anchor(code: &[u8], off: usize, pat: &[u8]) {
        assert_eq!(&code[off..off + pat.len()], pat, "anchor at {:#x}", off);
    }

    #[test]
    fn r619fw_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(R619FW_NAMES.len(), 14);
        assert_eq!(R619FW_EAS.len(), 14);
        assert_eq!(R619FW_SIZES.len(), 14);
        assert_eq!(R619FW_CODE_SHA256.len(), 14);
        assert_eq!(R619FW_CODE_FNV64.len(), 14);
        assert_eq!(R619FW_CODE.len(), 14);
        assert_eq!(R619FW_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R619FW_CODE[i].len(),
                R619FW_SIZES[i] as usize,
                "{}",
                R619FW_NAMES[i]
            );
            assert_eq!(
                r619fw_fnv64(R619FW_CODE[i]),
                R619FW_CODE_FNV64[i],
                "{}",
                R619FW_NAMES[i]
            );
            assert_eq!(R619FW_CODE_SHA256[i].len(), 64);
            for &(off, target) in R619FW_DIRECT_CALLS[i] {
                assert_eq!(
                    r619fw_call_target(R619FW_CODE[i], R619FW_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R619FW_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 12);
        assert_eq!(R619FW_SIZES.iter().sum::<u16>(), 1173);
        assert_eq!(R619FW_EAS[0], 0x0047_2000);
        assert_eq!(R619FW_SIZES[0], 83);
        assert_eq!(R619FW_EAS[13], 0x0040_CC60);
        assert_eq!(R619FW_SIZES[13], 85);
    }

    #[derive(Default)]
    struct R619fwMapLinks(HashMap<u32, u32>);

    impl R619fw472000Links for R619fwMapLinks {
        fn next(&mut self, node: u32) -> u32 {
            *self.0.get(&node).unwrap_or(&0)
        }
        fn set_next(&mut self, node: u32, next: u32) {
            self.0.insert(node, next);
        }
    }

    #[test]
    fn r619fw_472000_dump_list_append_tail_and_empty_head() {
        r619fw_anchor(R619FW_CODE[0], 0x0B, &[0xE8, 0x60, 0xFF, 0xFF, 0xFF]);
        r619fw_anchor(R619FW_CODE[0], 0x1C, &[0xA3, 0x24, 0xA2, 0x68, 0x00]);
        r619fw_anchor(R619FW_CODE[0], 0x36, &[0xE8, 0x55, 0xFF, 0xFF, 0xFF]);
        r619fw_anchor(R619FW_CODE[0], 0x46, &[0x89, 0x02]);
        r619fw_anchor(R619FW_CODE[0], 0x4B, &[0x89, 0x08]);
        assert_eq!(R619FW_472000_HEADS.len(), 7);
        assert_eq!(R619FW_472000_HEADS[0], 0x052E_F880);
        assert_eq!(R619FW_472000_HEADS[6], 0x028D_F880);
        assert_eq!(R619FW_472000_FIRST_NEXT[0], 0x052F_02B8);
        assert_eq!(R619FW_472000_TAILS[0], 0x052F_48B0);
        assert_eq!(R619FW_472000_LIST_LEN, [23u8; 7]);
        // Replay the dump's first link, then append a new node at the tail.
        let head0 = R619FW_472000_HEADS[0];
        let next0 = R619FW_472000_FIRST_NEXT[0];
        let mut links = R619fwMapLinks::default();
        links.0.insert(head0, next0);
        links.0.insert(next0, 0);
        let mut head = head0;
        let new_node = 0x0052_ABCDu32;
        assert_eq!(r619fw_472000(&mut head, new_node, &mut links), new_node);
        assert_eq!(head, head0);
        assert_eq!(links.next(next0), new_node);
        assert_eq!(links.next(new_node), 0);
        // Empty list: head becomes a1 and a1's next dword is left untouched.
        let mut empty = R619fwMapLinks::default();
        let mut head = 0u32;
        assert_eq!(r619fw_472000(&mut head, new_node, &mut empty), new_node);
        assert_eq!(head, new_node);
        assert!(!empty.0.contains_key(&new_node));
        assert_eq!(empty.next(new_node), 0);
    }

    #[test]
    fn r619fw_473670_dump_flags_drain_and_flag8_order() {
        r619fw_anchor(R619FW_CODE[1], 0x07, &[0xA1, 0x24, 0xA2, 0x68, 0x00]);
        r619fw_anchor(R619FW_CODE[1], 0x1B, &[0xA3, 0x24, 0xA2, 0x68, 0x00]);
        r619fw_anchor(
            R619FW_CODE[1],
            0x23,
            &[0xF6, 0x80, 0x78, 0x03, 0x00, 0x00, 0x08],
        );
        r619fw_anchor(R619FW_CODE[1], 0x46, &[0x89, 0x15, 0x24, 0xA2, 0x68, 0x00]);
        r619fw_anchor(R619FW_CODE[1], 0x4C, &[0x31, 0xC0]);
        assert_eq!(R619FW_473670_NODE_FLAGS.len(), 23);
        assert_eq!(R619FW_473670_NODE_FLAGS[0], 2);
        assert_eq!(R619FW_473670_NODE_FLAGS[6], 162);
        assert_eq!(R619FW_473670_TAIL_FLAG, [32u8; 7]);
        assert_eq!(R619FW_473670_FLAG8_COUNT, [0u8; 7]);
        assert!(R619FW_473670_NODE_FLAGS.iter().all(|f| f & 8 == 0));
        let mut events = Vec::new();
        let mut head = 1u32;
        let ret = r619fw_473670(
            &mut head,
            |n| if n < 23 { n + 1 } else { 0 },
            |n| R619FW_473670_NODE_FLAGS[(n - 1) as usize],
            |e| events.push(e),
        );
        assert_eq!(ret, 0);
        assert_eq!(head, 0);
        assert_eq!(events.len(), 46);
        assert_eq!(events[0], R619fw473670Event::Step(1));
        assert_eq!(events[1], R619fw473670Event::Free(1));
        assert_eq!(events[44], R619fw473670Event::Step(23));
        assert_eq!(events[45], R619fw473670Event::Free(23));
        assert!(!events
            .iter()
            .any(|e| matches!(e, R619fw473670Event::Flag8(_))));
        // A node with bit 3 set emits Flag8 before its Step/Free pair.
        let mut events = Vec::new();
        let mut head = 1u32;
        r619fw_473670(
            &mut head,
            |n| if n < 2 { n + 1 } else { 0 },
            |n| if n == 2 { 8 } else { 0 },
            |e| events.push(e),
        );
        assert_eq!(
            events,
            vec![
                R619fw473670Event::Step(1),
                R619fw473670Event::Free(1),
                R619fw473670Event::Flag8(2),
                R619fw473670Event::Step(2),
                R619fw473670Event::Free(2),
            ]
        );
    }

    #[test]
    fn r619fw_4a90b0_dump_format_and_dialog_arguments() {
        r619fw_anchor(R619FW_CODE[2], 0x1A, &[0x68, 0x97, 0x80, 0x59, 0x00]);
        r619fw_anchor(R619FW_CODE[2], 0x1F, &[0x68, 0xD0, 0x14, 0x74, 0x00]);
        r619fw_anchor(R619FW_CODE[2], 0x32, &[0xB9, 0x10, 0x8C, 0x5B, 0x00]);
        r619fw_anchor(R619FW_CODE[2], 0x37, &[0xBB, 0x01, 0x00, 0x00, 0x00]);
        r619fw_anchor(R619FW_CODE[2], 0x3E, &[0xBA, 0x08, 0x8C, 0x5B, 0x00]);
        r619fw_anchor(R619FW_CODE[2], 0x43, &[0xB8, 0x02, 0x00, 0x00, 0x00]);
        assert_eq!(R619FW_4A90B0_FMT, b"Min Value %d, Max Value %d");
        assert_eq!(R619FW_4A90B0_WARNING, b"Warning!");
        assert_eq!(R619FW_4A90B0_OK, b"OK");
        assert_eq!(R619FW_4A90B0_WARNING_PTR, 0x0059_813C);
        assert_eq!(R619FW_4A90B0_OK_PTR, 0x0059_8145);
        assert_eq!(R619FW_4A90B0_DIALOG_ARGS[0], 2);
        assert_eq!(R619FW_4A90B0_DIALOG_ARGS[1], 0x005B_8C08);
        assert_eq!(R619FW_4A90B0_DIALOG_ARGS[2], 0x005B_8C10);
        assert_eq!(&R619FW_4A90B0_DIALOG_ARGS[3..], &[1, 0, 1, 0, 0]);
        let buf = std::cell::RefCell::new(Vec::<u8>::new());
        let seen = std::cell::RefCell::new(None::<R619fw481a00Args>);
        let ret = r619fw_4a90b0(
            5,
            200,
            |fmt, a1, a2| {
                assert_eq!(fmt, R619FW_4A90B0_FMT);
                let s = format!("Min Value {a1}, Max Value {a2}");
                *buf.borrow_mut() = s.into_bytes();
                buf.borrow().clone()
            },
            |args| {
                *seen.borrow_mut() = Some(args);
                -3
            },
        );
        assert_eq!(ret, -3);
        assert_eq!(*buf.borrow(), b"Min Value 5, Max Value 200".to_vec());
        let args = seen.borrow().unwrap();
        assert_eq!(args.eax, R619FW_4A90B0_DIALOG_ARGS[0]);
        assert_eq!(args.edx, R619FW_4A90B0_DIALOG_ARGS[1]);
        assert_eq!(args.ecx, R619FW_4A90B0_DIALOG_ARGS[2]);
        assert_eq!(args.ebx, R619FW_4A90B0_DIALOG_ARGS[3]);
        assert_eq!([args.s0, args.s1, args.s2, args.s3], [0, 1, 0, 0]);
    }

    #[test]
    fn r619fw_5695d0_dump_count_below_threshold_and_word_scan() {
        r619fw_anchor(R619FW_CODE[3], 0x03, &[0x8B, 0x0D, 0xE0, 0x6C, 0x5C, 0x00]);
        r619fw_anchor(R619FW_CODE[3], 0x09, &[0xA1, 0xE4, 0x6C, 0x5C, 0x00]);
        r619fw_anchor(R619FW_CODE[3], 0x0E, &[0x3B, 0x05, 0x88, 0x6C, 0x5C, 0x00]);
        r619fw_anchor(R619FW_CODE[3], 0x1E, &[0x8B, 0x1D, 0xE4, 0x6C, 0x5C, 0x00]);
        r619fw_anchor(R619FW_CODE[3], 0x33, &[0x89, 0x0D, 0xE0, 0x6C, 0x5C, 0x00]);
        assert_eq!(R619FW_5695D0_COUNT, [11u32; 7]);
        assert_eq!(R619FW_5695D0_THRESHOLD, [20u32; 7]);
        for i in 0..7 {
            assert_ne!(R619FW_5695D0_PTR[i], 0);
            let (ret, ptr_after) = r619fw_5695d0(
                R619FW_5695D0_PTR[i],
                R619FW_5695D0_COUNT[i],
                R619FW_5695D0_THRESHOLD[i],
                &R619FW_5695D0_FIRST_WORDS[i],
            );
            assert_eq!(ret, 0, "dump {i}: 11 < 20");
            assert_eq!(ptr_after, R619FW_5695D0_PTR[i]);
            assert!(R619FW_5695D0_FIRST_WORDS[i][0] != 0);
        }
        let mut words = [1u32; 32];
        assert_eq!(r619fw_5695d0(0x1234, 20, 20, &words), (1, 0x1234));
        words[19] = 0;
        assert_eq!(r619fw_5695d0(0x1234, 20, 20, &words), (0, 0x1234));
        assert_eq!(r619fw_5695d0(0x1234, 0, 0, &[]), (1, 0x1234));
        assert_eq!(r619fw_5695d0(0x1234, 0, 1, &[]), (0, 0x1234));
        assert_eq!(r619fw_5695d0(0x1234, u32::MAX, 0, &[]), (1, 0x1234));
        let zeros = [0u32; 20];
        assert_eq!(r619fw_5695d0(0x1234, 20, 20, &zeros), (0, 0x1234));
    }

    #[test]
    fn r619fw_56df70_dump_lock_thunks_and_tail_enqueue() {
        r619fw_anchor(R619FW_CODE[4], 0x07, &[0x8B, 0x50, 0x18]);
        r619fw_anchor(R619FW_CODE[4], 0x0B, &[0xFF, 0x15, 0xF0, 0xF4, 0x58, 0x00]);
        r619fw_anchor(R619FW_CODE[4], 0x35, &[0xFF, 0x15, 0xD0, 0xF5, 0x58, 0x00]);
        r619fw_anchor(R619FW_CODE[4], 0x49, &[0xFF, 0x15, 0xD0, 0xF5, 0x58, 0x00]);
        assert_eq!(R619FW_56DF70_LOCK_THUNK[0], 0x778E_00C0);
        assert_eq!(R619FW_56DF70_LOCK_THUNK[6], 0x77B8_00C0);
        assert_eq!(R619FW_56DF70_UNLOCK_THUNK[0], 0x778D_E8C0);
        assert_eq!(R619FW_56DF70_UNLOCK_THUNK[6], 0x77B7_E8C0);
        assert_eq!(R619FW_56DF70_LOCK_THUNK[0], R619FW_56DF70_LOCK_THUNK[4]);
        let cs = 0x00A1_0000u32;
        let events = std::cell::RefCell::new(Vec::new());
        let mut q = R619fw56df70Queue {
            count: 0,
            flags: 0,
            head: 0,
            tail: 0,
            lock: cs,
        };
        let mut next = [0u32; 3];
        let mut lock = |p| events.borrow_mut().push((b'L', p));
        let mut unlock = |p| events.borrow_mut().push((b'U', p));
        r619fw_56df70(&mut q, 1, &mut next, &mut lock, &mut unlock);
        assert_eq!(*events.borrow(), vec![(b'L', cs), (b'U', cs)]);
        assert_eq!(q.count, 1);
        assert_eq!(q.flags, 1);
        assert_eq!((q.head, q.tail), (1, 1));
        assert_eq!(next, [0, 0, 0]);
        events.borrow_mut().clear();
        r619fw_56df70(&mut q, 2, &mut next, &mut lock, &mut unlock);
        assert_eq!(q.count, 2);
        assert_eq!(q.flags, 1);
        assert_eq!((q.head, q.tail), (1, 2));
        assert_eq!(next, [2, 0, 0]);
        assert_eq!(events.borrow().len(), 2);
        events.borrow_mut().clear();
        r619fw_56df70(&mut q, 0, &mut next, &mut lock, &mut unlock);
        assert_eq!(q.count, 2);
        assert_eq!((q.head, q.tail), (1, 2));
        assert_eq!(next, [2, 0, 0]);
        assert_eq!(*events.borrow(), vec![(b'L', cs), (b'U', cs)]);
    }

    #[test]
    fn r619fw_41e990_dump_zero_first_field_and_slot_scan() {
        r619fw_anchor(
            R619FW_CODE[5],
            0x14,
            &[0x81, 0x7D, 0xFC, 0x00, 0x01, 0x00, 0x00],
        );
        r619fw_anchor(
            R619FW_CODE[5],
            0x29,
            &[0x83, 0x3C, 0xC5, 0xBC, 0xD0, 0x5C, 0x00, 0x00],
        );
        r619fw_anchor(R619FW_CODE[5], 0x3C, &[0xB8, 0xFF, 0xFF, 0xFF, 0xFF]);
        assert_eq!(R619FW_41E990_FIRST_FIELD, [0u32; 7]);
        let dump_table = [0u32; 256];
        assert_eq!(r619fw_41e990(&dump_table), 0);
        let mut t = [1u32; 256];
        assert_eq!(r619fw_41e990(&t), -1);
        t[255] = 0;
        assert_eq!(r619fw_41e990(&t), 255);
        t[0] = 0;
        assert_eq!(r619fw_41e990(&t), 0);
        let mut t2 = [0xFFFF_FFFFu32; 256];
        t2[17] = 0;
        assert_eq!(r619fw_41e990(&t2), 17);
    }

    #[test]
    fn r619fw_481f00_dump_disabled_flag_and_key_classes() {
        r619fw_anchor(
            R619FW_CODE[6],
            0x0F,
            &[0x80, 0x3D, 0x08, 0x6D, 0x72, 0x00, 0x00],
        );
        r619fw_anchor(R619FW_CODE[6], 0x1B, &[0x66, 0x3D, 0x1B, 0x00]);
        r619fw_anchor(R619FW_CODE[6], 0x23, &[0x66, 0x3D, 0x20, 0x00]);
        r619fw_anchor(R619FW_CODE[6], 0x46, &[0x66, 0x3D, 0x0D, 0x00]);
        assert_eq!(R619FW_481F00_FLAG, [0u8; 7]);
        for &key in &[0u16, 12, 13, 26, 27, 28, 31, 32, 33, 65, 0xFFFF] {
            assert_eq!(r619fw_481f00(R619FW_481F00_FLAG[0], key), 0, "key {key}");
        }
        assert_eq!(r619fw_481f00(1, 13), 1);
        assert_eq!(r619fw_481f00(1, 27), 3);
        assert_eq!(r619fw_481f00(1, 32), 2);
        for &key in &[0u16, 1, 12, 14, 26, 28, 31, 33, 0x1000, 0xFFFF] {
            assert_eq!(r619fw_481f00(1, key), 0, "key {key}");
        }
    }

    #[test]
    fn r619fw_48ae90_four_word_copies_and_a2_return() {
        for &(off, b) in &[
            (0x0Fusize, &[0x66u8, 0x8B, 0x50, 0x0C][..]),
            (0x16, &[0x66, 0x89, 0x50, 0x28][..]),
            (0x1D, &[0x66, 0x8B, 0x50, 0x0E][..]),
            (0x24, &[0x66, 0x89, 0x50, 0x26][..]),
            (0x2B, &[0x66, 0x8B, 0x50, 0x58][..]),
            (0x32, &[0x66, 0x89, 0x50, 0x2A][..]),
            (0x39, &[0x66, 0x8B, 0x50, 0x5A][..]),
            (0x40, &[0x66, 0x89, 0x50, 0x2C][..]),
        ] {
            r619fw_anchor(R619FW_CODE[7], off, b);
        }
        assert_eq!(
            R619FW_48AE90_SRC_DST,
            [(6, 20), (7, 19), (44, 21), (45, 22)]
        );
        let mut rec = [0u16; 48];
        for (i, w) in rec.iter_mut().enumerate() {
            *w = (i as u16).wrapping_mul(3).wrapping_add(1);
        }
        let src = rec;
        let ret = r619fw_48ae90(&mut rec, 7);
        assert_eq!(ret, 7);
        assert_eq!(rec[20], src[6]);
        assert_eq!(rec[19], src[7]);
        assert_eq!(rec[21], src[44]);
        assert_eq!(rec[22], src[45]);
        assert_eq!(rec[20], 19);
        assert_eq!(rec[19], 22);
        assert_eq!(rec[21], 133);
        assert_eq!(rec[22], 136);
        for i in 0..48 {
            if !(19..=22).contains(&i) {
                assert_eq!(rec[i], src[i], "index {i}");
            }
        }
        let before = rec;
        r619fw_48ae90(&mut rec, -9);
        assert_eq!(rec, before);
    }

    #[test]
    fn r619fw_4c6700_dump_count_zero_and_two_thunk_calls() {
        r619fw_anchor(R619FW_CODE[8], 0x0C, &[0x83, 0x7D, 0xFC, 0x00]);
        r619fw_anchor(R619FW_CODE[8], 0x15, &[0xBB, 0xA8, 0x18, 0x00, 0x00]);
        r619fw_anchor(R619FW_CODE[8], 0x1A, &[0xBA, 0xD8, 0x2E, 0x78, 0x00]);
        r619fw_anchor(R619FW_CODE[8], 0x24, &[0x8B, 0x15, 0x7C, 0x47, 0x78, 0x00]);
        r619fw_anchor(R619FW_CODE[8], 0x33, &[0x01, 0xDB]);
        r619fw_anchor(R619FW_CODE[8], 0x38, &[0xBA, 0x80, 0x47, 0x78, 0x00]);
        r619fw_anchor(R619FW_CODE[8], 0x3D, &[0xB9, 0x01, 0x00, 0x00, 0x00]);
        r619fw_anchor(R619FW_CODE[8], 0x47, &[0x89, 0x0D, 0x00, 0x3C, 0x7C, 0x00]);
        assert_eq!(R619FW_4C6700_COUNT_78477C, [0u32; 7]);
        assert_eq!(R619FW_4C6700_GLOBAL_7C3C00, [0u32; 7]);
        assert_eq!(R619FW_4C6700_TAG1, 0x0078_2ED8);
        assert_eq!(R619FW_4C6700_TAG2, 0x0078_4780);
        assert_eq!(R619FW_4C6700_SIZE1, 0x18A8);
        assert_eq!(R619FW_4C6700_FREE_THUNK, 0x0054_D950);
        assert_eq!(R619FW_4C6700_FREE_TARGET, 0x0056_7440);
        let mut calls = Vec::new();
        let mut global = R619FW_4C6700_GLOBAL_7C3C00[0];
        let count = R619FW_4C6700_COUNT_78477C[0];
        let ret = r619fw_4c6700(0x1234, count, &mut global, |c| {
            calls.push(c);
            if calls.len() == 1 {
                (0, 0)
            } else {
                (0, !0x1234u32)
            }
        });
        assert_eq!(ret, 0);
        assert_eq!(global, !0x1234u32);
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0].eax, 0x1234);
        assert_eq!(calls[0].edx, 0x0078_2ED8);
        assert_eq!(calls[0].ebx, 0x18A8);
        assert!(!calls[0].ecx_set);
        assert_eq!(calls[1].eax, 0x1234);
        assert_eq!(calls[1].edx, 0x0078_4780);
        assert_eq!(calls[1].ebx, 0);
        assert!(calls[1].ecx_set);
        assert_eq!(calls[1].ecx, 1);
        // count*18 for a non-zero count; zero input skips both calls.
        let mut calls = Vec::new();
        let mut global = 0;
        let _ = r619fw_4c6700(9, 5, &mut global, |c| {
            calls.push(c);
            (7, 8)
        });
        assert_eq!(calls[1].ebx, 90);
        assert_eq!(calls.len(), 2);
        assert_eq!(global, 8);
        let mut global = 0xAAAAu32;
        let mut called = false;
        let ret = r619fw_4c6700(0, 5, &mut global, |_| {
            called = true;
            (0, 0)
        });
        assert_eq!(ret, 0);
        assert!(!called);
        assert_eq!(global, 0xAAAA);
    }

    #[test]
    fn r619fw_4df400_dump_81a897_nibble_and_table_branch() {
        r619fw_anchor(R619FW_CODE[9], 0x0D, &[0xBA, 0x94, 0xA8, 0x81, 0x00]);
        r619fw_anchor(
            R619FW_CODE[9],
            0x1A,
            &[0x80, 0xB8, 0x98, 0xA8, 0x81, 0x00, 0x00],
        );
        r619fw_anchor(R619FW_CODE[9], 0x23, &[0xA0, 0x97, 0xA8, 0x81, 0x00]);
        r619fw_anchor(R619FW_CODE[9], 0x28, &[0x24, 0x0F]);
        r619fw_anchor(
            R619FW_CODE[9],
            0x48,
            &[0x80, 0x25, 0x97, 0xA8, 0x81, 0x00, 0xF0],
        );
        assert_eq!(R619FW_4DF400_WORD_8554B0_0, [0, 0, 0, 0, 0x0700_0000, 0, 0]);
        assert_eq!(R619FW_4DF400_BYTE_81A897, [0u8; 7]);
        assert_eq!(R619FW_4DF400_TABLE_81A898[4][0], 7);
        for i in 0..7 {
            let mut state = R619fw4df400State {
                byte_81a897: R619FW_4DF400_BYTE_81A897[i],
                table_81a898: R619FW_4DF400_TABLE_81A898[i],
            };
            let ret = r619fw_4df400(0, &mut state, |_| R619FW_4DF400_WORD_8554B0_0[i]);
            if i == 4 {
                assert_eq!(ret, 7);
                assert_eq!(state.table_81a898[0], 7);
                assert_eq!(state.byte_81a897, 0);
            } else {
                assert_eq!(ret, 0);
                assert_eq!(state.table_81a898[0], 0);
                assert_eq!(state.byte_81a897, 0);
            }
        }
        // Slot zero: the global nibble stays in the high half.
        let mut state = R619fw4df400State {
            byte_81a897: 0,
            table_81a898: [0; 16],
        };
        assert_eq!(r619fw_4df400(3, &mut state, |_| 0xAB00_0000), 0xB);
        assert_eq!(state.table_81a898[3], 0xB);
        assert_eq!(state.byte_81a897, 0xAB);
        // Non-zero slot: the low nibble is cleared after the copy.
        let mut state = R619fw4df400State {
            byte_81a897: 0,
            table_81a898: {
                let mut t = [0u8; 16];
                t[3] = 1;
                t
            },
        };
        assert_eq!(r619fw_4df400(3, &mut state, |_| 0xCD00_0000), 0xD);
        assert_eq!(state.table_81a898[3], 0xD);
        assert_eq!(state.byte_81a897, 0xC0);
    }

    #[test]
    fn r619fw_517db0_dump_zero_handle_and_callback_paths() {
        r619fw_anchor(
            R619FW_CODE[10],
            0x12,
            &[0x83, 0x3D, 0xE8, 0x35, 0x85, 0x00, 0x00],
        );
        r619fw_anchor(R619FW_CODE[10], 0x1D, &[0x8B, 0x1D, 0xE8, 0x35, 0x85, 0x00]);
        r619fw_anchor(R619FW_CODE[10], 0x24, &[0xFF, 0x15, 0x9C, 0x5E, 0x82, 0x00]);
        r619fw_anchor(R619FW_CODE[10], 0x32, &[0x89, 0x35, 0x84, 0x36, 0x85, 0x00]);
        r619fw_anchor(R619FW_CODE[10], 0x3B, &[0x83, 0x78, 0x54, 0x00]);
        r619fw_anchor(R619FW_CODE[10], 0x49, &[0xFF, 0x51, 0x54]);
        assert_eq!(R619FW_517DB0_HANDLE_8535E8, [0u32; 7]);
        assert_eq!(R619FW_517DB0_FLAG_853684, [0u32; 7]);
        assert_eq!(R619FW_517DB0_CB_825E9C, [0u32; 7]);
        let mut state = R619fw517db0State {
            handle_8535e8: 0,
            flag_853684: 0,
        };
        let called = std::cell::Cell::new(false);
        let ret = r619fw_517db0(
            0x2222,
            None,
            &mut state,
            |_, _, _| {
                called.set(true);
                0
            },
            |_, _| {
                called.set(true);
                0
            },
        );
        assert_eq!(ret, 0);
        assert!(!called.get());
        assert_eq!(state.flag_853684, 0);
        let ret = r619fw_517db0(
            0x2222,
            Some(0x1111),
            &mut state,
            |_, _, _| 0,
            |a, b| {
                assert_eq!((a, b), (0x2222, 0));
                9
            },
        );
        assert_eq!(ret, 9);
        let events = std::cell::RefCell::new(Vec::new());
        let mut state = R619fw517db0State {
            handle_8535e8: 0x3333,
            flag_853684: 0x77,
        };
        let ret = r619fw_517db0(
            0x2222,
            None,
            &mut state,
            |h, a, b| {
                events.borrow_mut().push(('R', h, a, b));
                0x55
            },
            |_, _| panic!("no vtable callback"),
        );
        assert_eq!(ret, 0x55);
        assert_eq!(*events.borrow(), vec![('R', 0x3333, 0, 0)]);
        assert_eq!(state.flag_853684, 0);
        let events = std::cell::RefCell::new(Vec::new());
        let mut state = R619fw517db0State {
            handle_8535e8: 0x3333,
            flag_853684: 0x77,
        };
        let ret = r619fw_517db0(
            0x2222,
            Some(0x1111),
            &mut state,
            |h, _, _| {
                events.borrow_mut().push(('R', h));
                0x55
            },
            |a, b| {
                events.borrow_mut().push(('V', a));
                assert_eq!(b, 0);
                0x99
            },
        );
        assert_eq!(ret, 0x99);
        assert_eq!(*events.borrow(), vec![('R', 0x3333), ('V', 0x2222)]);
        assert_eq!(state.flag_853684, 0);
    }

    #[test]
    fn r619fw_580780_dump_globals_defaults_and_tail_call() {
        r619fw_anchor(R619FW_CODE[11], 0x04, &[0xB8, 0x80, 0x02, 0x00, 0x00]);
        r619fw_anchor(R619FW_CODE[11], 0x0D, &[0xBA, 0xE0, 0x01, 0x00, 0x00]);
        r619fw_anchor(R619FW_CODE[11], 0x16, &[0xBB, 0x10, 0x00, 0x00, 0x00]);
        r619fw_anchor(R619FW_CODE[11], 0x1B, &[0x89, 0x1D, 0x30, 0x39, 0x5C, 0x00]);
        r619fw_anchor(R619FW_CODE[11], 0x21, &[0x8B, 0x1D, 0x40, 0x39, 0x5C, 0x00]);
        r619fw_anchor(R619FW_CODE[11], 0x27, &[0xA3, 0x28, 0x39, 0x5C, 0x00]);
        r619fw_anchor(R619FW_CODE[11], 0x2E, &[0xA3, 0x48, 0x39, 0x5C, 0x00]);
        r619fw_anchor(R619FW_CODE[11], 0x33, &[0xA1, 0x44, 0x39, 0x5C, 0x00]);
        r619fw_anchor(R619FW_CODE[11], 0x38, &[0x89, 0x15, 0x2C, 0x39, 0x5C, 0x00]);
        r619fw_anchor(R619FW_CODE[11], 0x40, &[0x89, 0x15, 0x4C, 0x39, 0x5C, 0x00]);
        r619fw_anchor(
            R619FW_CODE[11],
            0x46,
            &[0x83, 0x3D, 0x08, 0x39, 0x5C, 0x00, 0x00],
        );
        r619fw_anchor(R619FW_CODE[11], 0x4D, &[0x0F, 0x84, 0xAD, 0xA5, 0xFE, 0xFF]);
        assert_eq!(
            R619FW_580780_GLOBALS,
            [[16, 640, 640, 480, 480, 0, 0, 1]; 7]
        );
        for i in 0..7 {
            let g = R619FW_580780_GLOBALS[i];
            let mut state = R619fw580780State {
                dword_5c3930: g[0],
                dword_5c3928: g[1],
                dword_5c3948: g[2],
                dword_5c392c: g[3],
                dword_5c394c: g[4],
                dword_5c3940: g[5],
                dword_5c3944: g[6],
                dword_5c3908: g[7],
            };
            let ret = r619fw_580780(0, 0, 0, &mut state, |_, _| panic!("flag 1"));
            assert_eq!(ret, 0);
            assert_eq!(
                [
                    state.dword_5c3930,
                    state.dword_5c3928,
                    state.dword_5c3948,
                    state.dword_5c392c,
                    state.dword_5c394c,
                    state.dword_5c3940,
                    state.dword_5c3944,
                    state.dword_5c3908
                ],
                g
            );
        }
        let mut state = R619fw580780State {
            dword_5c3930: 0,
            dword_5c3928: 0,
            dword_5c3948: 0,
            dword_5c392c: 0,
            dword_5c394c: 0,
            dword_5c3940: 100,
            dword_5c3944: 50,
            dword_5c3908: 0,
        };
        let mut tail = None;
        let ret = r619fw_580780(800, 600, 32, &mut state, |a, b| {
            tail = Some((a, b));
            0x1234
        });
        assert_eq!(ret, 0x1234);
        assert_eq!(tail, Some((50, 550)));
        assert_eq!(state.dword_5c3930, 32);
        assert_eq!(state.dword_5c3928, 800);
        assert_eq!(state.dword_5c3948, 700);
        assert_eq!(state.dword_5c392c, 600);
        assert_eq!(state.dword_5c394c, 550);
        let mut state = R619fw580780State {
            dword_5c3930: 0,
            dword_5c3928: 0,
            dword_5c3948: 0,
            dword_5c392c: 0,
            dword_5c394c: 0,
            dword_5c3940: 640,
            dword_5c3944: 480,
            dword_5c3908: 1,
        };
        let ret = r619fw_580780(0, 0, 0, &mut state, |_, _| panic!("flag 1"));
        assert_eq!(ret, 480);
        assert_eq!(state.dword_5c3930, 16);
        assert_eq!(state.dword_5c3928, 640);
        assert_eq!(state.dword_5c3948, 0);
        assert_eq!(state.dword_5c392c, 480);
        assert_eq!(state.dword_5c394c, 0);
    }

    #[test]
    fn r619fw_40a500_dump_tables_eight_index_rows() {
        r619fw_anchor(R619FW_CODE[12], 0x12, &[0x8B, 0x80, 0x18, 0x02, 0x00, 0x00]);
        r619fw_anchor(R619FW_CODE[12], 0x18, &[0x8B, 0x40, 0x6C]);
        r619fw_anchor(R619FW_CODE[12], 0x1B, &[0xC1, 0xE0, 0x05]);
        r619fw_anchor(R619FW_CODE[12], 0x1E, &[0x8B, 0x90, 0x98, 0xBC, 0x5A, 0x00]);
        r619fw_anchor(
            R619FW_CODE[12],
            0x24,
            &[0x8B, 0x14, 0x95, 0x40, 0xBC, 0x5A, 0x00],
        );
        r619fw_anchor(R619FW_CODE[12], 0x3F, &[0x8B, 0x90, 0x9C, 0xBC, 0x5A, 0x00]);
        r619fw_anchor(
            R619FW_CODE[12],
            0x45,
            &[0x8B, 0x14, 0x95, 0x60, 0xBC, 0x5A, 0x00],
        );
        assert_eq!(R619FW_40A500_X_INDEX, [4, 0, 1, 3, 0, 0, 2, 0]);
        assert_eq!(R619FW_40A500_Y_INDEX, [0, 1, 5, 0, 3, 4, 3, 0]);
        let expected = [
            (0x7FF4_281B, 0xFFFF_D573),
            (0x0000_0000, 0xFF7D_5415),
            (0x7FD2_D606, 0xFF96_5B5C),
            (0x7FFA_FA27, 0xFFFF_D573),
            (0x0000_0000, 0xFFB9_7A04),
            (0x0000_0000, 0xFFD2_CA56),
            (0x7F58_CA06, 0xFFB9_7A04),
            (0x0000_0000, 0xFFFF_D573),
        ];
        for idx in 0..8usize {
            let obj = R619fw40a500Object {
                ptr_218: 0x005A_0000,
                index_6c: idx as u32,
            };
            let mut out1 = 0u32;
            let mut out2 = 0u32;
            let out2_addr = 0x1234_5678u32 + idx as u32;
            let ret = r619fw_40a500(&obj, &mut out1, &mut out2, out2_addr);
            assert_eq!(ret, out2_addr);
            assert_eq!(out1, expected[idx].0, "x index {idx}");
            assert_eq!(out2, expected[idx].1, "y index {idx}");
            assert_eq!(
                out1,
                R619FW_40A500_X_TABLE[R619FW_40A500_X_INDEX[idx] as usize]
            );
            assert_eq!(
                out2,
                R619FW_40A500_Y_TABLE[R619FW_40A500_Y_INDEX[idx] as usize]
            );
        }
    }

    #[test]
    fn r619fw_40cc60_dump_counter_zero_and_flag_callbacks() {
        r619fw_anchor(
            R619FW_CODE[13],
            0x0D,
            &[0x80, 0xA0, 0xA8, 0x05, 0x00, 0x00, 0xFB],
        );
        r619fw_anchor(R619FW_CODE[13], 0x17, &[0x8B, 0x15, 0x3C, 0xCA, 0x5C, 0x00]);
        r619fw_anchor(R619FW_CODE[13], 0x1D, &[0x4A]);
        r619fw_anchor(R619FW_CODE[13], 0x1E, &[0xC6, 0x40, 0x04, 0x01]);
        r619fw_anchor(R619FW_CODE[13], 0x22, &[0x89, 0x15, 0x3C, 0xCA, 0x5C, 0x00]);
        r619fw_anchor(
            R619FW_CODE[13],
            0x2B,
            &[0xF6, 0x80, 0xF8, 0x01, 0x00, 0x00, 0x10],
        );
        r619fw_anchor(
            R619FW_CODE[13],
            0x3F,
            &[0xF6, 0x80, 0xF8, 0x01, 0x00, 0x00, 0x20],
        );
        r619fw_anchor(R619FW_CODE[13], 0x48, &[0x8B, 0x45, 0xFC]);
        assert_eq!(R619FW_40CC60_COUNTER_5CCA3C, [0u32; 7]);
        for i in 0..7 {
            let mut rec = R619fw40cc60Rec {
                byte_5a8: 0xFF,
                byte_4: 0,
                byte_1f8: 0,
            };
            let mut counter = R619FW_40CC60_COUNTER_5CCA3C[i];
            let ret = r619fw_40cc60(
                &mut rec,
                0x005A_1234,
                &mut counter,
                |_| panic!("no 0x10 flag"),
                |_| panic!("no 0x20 flag"),
            );
            assert_eq!(ret, 0x005A_1234);
            assert_eq!(rec.byte_5a8, 0xFB);
            assert_eq!(rec.byte_4, 1);
            assert_eq!(counter, 0xFFFF_FFFF);
        }
        let mut events = Vec::new();
        let mut rec = R619fw40cc60Rec {
            byte_5a8: 0xFF,
            byte_4: 0,
            byte_1f8: 0x10,
        };
        let mut counter = 5u32;
        let ret = r619fw_40cc60(
            &mut rec,
            0x77,
            &mut counter,
            |a| events.push(('A', a)),
            |_| panic!("no 0x20 flag"),
        );
        assert_eq!(ret, 0x77);
        assert_eq!(events, vec![('A', 0x77)]);
        assert_eq!(counter, 4);
        assert_eq!(rec.byte_4, 1);
        assert_eq!(rec.byte_5a8, 0xFB);
        let events = std::cell::RefCell::new(Vec::new());
        let mut rec = R619fw40cc60Rec {
            byte_5a8: 0,
            byte_4: 0,
            byte_1f8: 0x30,
        };
        let mut counter = 0u32;
        let ret = r619fw_40cc60(
            &mut rec,
            0x77,
            &mut counter,
            |a| events.borrow_mut().push(('A', a)),
            |a| {
                events.borrow_mut().push(('B', a));
                0xBEEF
            },
        );
        assert_eq!(ret, 0xBEEF);
        assert_eq!(*events.borrow(), vec![('A', 0x77), ('B', 0x77)]);
        assert_eq!(counter, 0xFFFF_FFFF);
    }
}
