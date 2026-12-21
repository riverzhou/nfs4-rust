//! Round 623 Batch HB -- dump-numeric alignment of 14 T1 functions (167-169 B).
//!
//! Evidence: every code byte and direct `call rel32` target below comes from the
//! seven sparse read-only dumps (`pairfinal`, `gstatecheck`, `gstatecheck2`,
//! `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! The dump globals/tables/strings quoted in the tests were read through the same kit.

#![allow(dead_code)]

pub const R623HB_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R623HB_NAMES: [&str; 14] = [
    "sub_4ED7F0",
    "sub_514180",
    "sub_5722F0",
    "sub_4718A0",
    "sub_517BA0",
    "sub_5808F0",
    "sub_4056E0",
    "sub_45D690",
    "sub_482630",
    "sub_4E7AD0",
    "sub_510350",
    "sub_54A8B8",
    "sub_55F580",
    "sub_565E18",
];

pub const R623HB_EAS: [u32; 14] = [
    0x004ED7F0, 0x00514180, 0x005722F0, 0x004718A0, 0x00517BA0, 0x005808F0, 0x004056E0, 0x0045D690,
    0x00482630, 0x004E7AD0, 0x00510350, 0x0054A8B8, 0x0055F580, 0x00565E18,
];

pub const R623HB_SIZES: [u16; 14] = [
    167, 167, 167, 168, 168, 168, 169, 169, 169, 169, 169, 169, 169, 169,
];

pub const R623HB_CODE_SHA256: [&str; 14] = [
    "d63394e1788f1c04653db03288fd734511148effc7ad61778f7ff3a61a891a71",
    "8709bb44bb8aaca3c3804c118db2f18abeea0ea27cbac60d620a8e416d534a54",
    "9540bb94da8f008f69ee193731ae124a45c8e6dd34691ab757d6ff376322d199",
    "e1da58000c5687701d8dca852fa0429d0930a2fd47ba9e27bb590ec65866ef1d",
    "6836456912ef7767b42c3d84d749dfcfe3fd6ecde1a4bba1a5aa395212e4da4a",
    "b36b6862def33f4a2e8f713c27371bf74f8b69e0e6848129e7536bffe08fd28f",
    "3d57a802aaac456a9046ae0c27c057a710580b5c76c9aa5fd92df8ca279f8afd",
    "1ff068110a16ea922b0353a541c1e57fdd05e831375713d3d97c8f26d9a7de9c",
    "d00c197214b7c80fa3bda9026c7abe0ee8f1506dfe8037ca2c587ac2a614e2c7",
    "d546950eb3c64df7599171dad5c7dd2afddfafce3d5754b691c822ad55140a94",
    "476ba0ebf08293abf932d9a10616f0c36e54c8de593e30cb2b34e7d21f931950",
    "0be90640969003424a99a99d8dc364129ad22b61e5c05208acfc9f0e5e714889",
    "702c46c0546b3c5acd9bf29e9d2a288e5abd46670211e06a11680bb393792a18",
    "9ca782ff6648b7d32803ec014d42cb9cd676f699991858ecd466ef94f74447b0",
];

pub const R623HB_CODE_FNV64: [u64; 14] = [
    0x48F0C93EA41B6276,
    0xBA61EB0A07B1C0BC,
    0x0C3FB104E74047EF,
    0xF12CF23048A11838,
    0xE709674D0C3B78A3,
    0xC29CA84FCA2B424A,
    0xCB23470361B6173D,
    0xF825706AA90D1961,
    0xEBE0B385CBBDA5E5,
    0x118F867D83C46755,
    0x94592BE3635F7BE1,
    0xFECE25DBB1EB9D78,
    0xC7A083189DCC0EB0,
    0x090CC18DD705AB86,
];

pub const R623HB_CODE: [&[u8]; 14] = [
    &[
        0x53, 0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x1C, 0x89, 0x45, 0xE4, 0x89, 0x55, 0xE8, 0x8B,
        0x45, 0xE4, 0x05, 0x38, 0x20, 0x00, 0x00, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x8B, 0x55,
        0xE4, 0x8B, 0x4A, 0x3C, 0x01, 0xC8, 0x89, 0x45, 0xEC, 0x8B, 0x45, 0xE4, 0x8B, 0x40, 0x0C,
        0x89, 0x45, 0xF0, 0x8B, 0x45, 0xF0, 0xC1, 0xE0, 0x02, 0x8B, 0x55, 0xE8, 0x83, 0xC0, 0x0C,
        0x89, 0x02, 0x8B, 0x55, 0xE8, 0xB8, 0x75, 0xA2, 0x59, 0x00, 0x8B, 0x12, 0x31, 0xDB, 0xE8,
        0x51, 0x81, 0x05, 0x00, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF4, 0xC7, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x8B, 0x45, 0xE4, 0x8B, 0x10, 0x8B, 0x45, 0xF4, 0x89, 0x50, 0x04, 0x8B, 0x45, 0xE4,
        0x8B, 0x50, 0x0C, 0x8B, 0x45, 0xF4, 0x89, 0x50, 0x08, 0x8B, 0x45, 0xF4, 0x83, 0xC0, 0x0C,
        0x89, 0x45, 0xFC, 0xFF, 0x4D, 0xF0, 0x83, 0x7D, 0xF0, 0xFF, 0x74, 0x1A, 0x8B, 0x45, 0xEC,
        0xD9, 0x00, 0x8B, 0x45, 0xFC, 0xD9, 0x18, 0x8B, 0x45, 0xEC, 0x83, 0x45, 0xEC, 0x04, 0x8B,
        0x45, 0xFC, 0x83, 0x45, 0xFC, 0x04, 0xEB, 0xDD, 0x8B, 0x45, 0xF4, 0x89, 0xEC, 0x5D, 0x59,
        0x5B, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x1C, 0xBB, 0x1C, 0x00, 0x00, 0x00, 0x8D, 0x45,
        0xE4, 0x31, 0xD2, 0xE8, 0x79, 0x2A, 0x03, 0x00, 0xC7, 0x45, 0xFC, 0x01, 0x00, 0x00, 0x00,
        0xC7, 0x45, 0xF4, 0x4C, 0x05, 0x00, 0x00, 0xC7, 0x45, 0xE4, 0x40, 0x4B, 0x51, 0x00, 0xC7,
        0x45, 0xE8, 0xF0, 0x4B, 0x51, 0x00, 0xC7, 0x45, 0xEC, 0x20, 0x4C, 0x51, 0x00, 0x8D, 0x55,
        0xE4, 0xB8, 0xB0, 0x26, 0x85, 0x00, 0xE8, 0xF9, 0x0B, 0xFD, 0xFF, 0xB8, 0xB0, 0x26, 0x85,
        0x00, 0xBB, 0x30, 0x49, 0x51, 0x00, 0xE8, 0x3A, 0x0D, 0xFD, 0xFF, 0x31, 0xC0, 0x31, 0xD2,
        0xA3, 0x68, 0x35, 0x85, 0x00, 0xB8, 0x03, 0x00, 0x00, 0x00, 0xE8, 0x77, 0x31, 0x00, 0x00,
        0x8B, 0x15, 0x68, 0x35, 0x85, 0x00, 0x85, 0xD2, 0x74, 0x17, 0x83, 0xFA, 0xEF, 0x75, 0x07,
        0xB8, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x22, 0xB8, 0x02, 0x00, 0x00, 0x00, 0x31, 0xDB, 0x31,
        0xD2, 0xEB, 0x10, 0xE8, 0x81, 0x36, 0x00, 0x00, 0x85, 0xC0, 0x74, 0xD6, 0xB8, 0x02, 0x00,
        0x00, 0x00, 0x31, 0xDB, 0xE8, 0x41, 0x31, 0x00, 0x00, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A,
        0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x55, 0x83, 0xEC, 0x10, 0x89, 0x04, 0x24, 0x8D, 0x44, 0x24, 0x04,
        0x50, 0x68, 0x3F, 0x00, 0x0F, 0x00, 0x6A, 0x00, 0x68, 0x64, 0xAB, 0x5A, 0x00, 0xBA, 0xFF,
        0xFF, 0xFF, 0xFF, 0x68, 0x01, 0x00, 0x00, 0x80, 0x89, 0x54, 0x24, 0x20, 0x2E, 0xFF, 0x15,
        0x98, 0xF4, 0x58, 0x00, 0x85, 0xC0, 0x74, 0x0D, 0x8B, 0x44, 0x24, 0x0C, 0x83, 0xC4, 0x10,
        0x5D, 0x5E, 0x5A, 0x59, 0x5B, 0xC3, 0x8D, 0x44, 0x24, 0x08, 0x50, 0x8D, 0x44, 0x24, 0x10,
        0x50, 0x6A, 0x00, 0x6A, 0x00, 0x68, 0xA0, 0xAB, 0x5A, 0x00, 0x8B, 0x5C, 0x24, 0x18, 0xB9,
        0x04, 0x00, 0x00, 0x00, 0x53, 0x89, 0x4C, 0x24, 0x20, 0x2E, 0xFF, 0x15, 0x9C, 0xF4, 0x58,
        0x00, 0x85, 0xC0, 0x75, 0xC7, 0x8B, 0x44, 0x24, 0x0C, 0x8B, 0x34, 0x24, 0x39, 0xF0, 0x74,
        0xBC, 0x83, 0xFE, 0xFF, 0x74, 0xB7, 0x6A, 0x04, 0x8D, 0x44, 0x24, 0x04, 0x50, 0x6A, 0x03,
        0x6A, 0x00, 0x68, 0xA0, 0xAB, 0x5A, 0x00, 0x8B, 0x6C, 0x24, 0x18, 0x55, 0x2E, 0xFF, 0x15,
        0xA0, 0xF4, 0x58, 0x00, 0x8B, 0x44, 0x24, 0x0C, 0x83, 0xC4, 0x10, 0x5D, 0x5E, 0x5A, 0x59,
        0x5B, 0xC3,
    ],
    &[
        0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x34, 0x01, 0x00, 0x00, 0x89, 0x45,
        0xF8, 0x8B, 0x75, 0xF8, 0x8D, 0xBD, 0xCC, 0xFE, 0xFF, 0xFF, 0xBA, 0x95, 0x44, 0x59, 0x00,
        0x57, 0x8A, 0x06, 0x88, 0x07, 0x3C, 0x00, 0x74, 0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02,
        0x88, 0x47, 0x01, 0x83, 0xC7, 0x02, 0x3C, 0x00, 0x75, 0xE8, 0x5F, 0x8D, 0x85, 0xCC, 0xFE,
        0xFF, 0xFF, 0xBE, 0x8B, 0x44, 0x59, 0x00, 0x8D, 0xBD, 0xCC, 0xFE, 0xFF, 0xFF, 0xE8, 0x52,
        0xEC, 0x02, 0x00, 0x57, 0x2B, 0xC9, 0x49, 0xB0, 0x00, 0xF2, 0xAE, 0x4F, 0x8A, 0x06, 0x88,
        0x07, 0x3C, 0x00, 0x74, 0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02, 0x88, 0x47, 0x01, 0x83,
        0xC7, 0x02, 0x3C, 0x00, 0x75, 0xE8, 0x5F, 0x8D, 0x85, 0xCC, 0xFE, 0xFF, 0xFF, 0xE8, 0xFD,
        0x47, 0x0D, 0x00, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x75, 0x04, 0x31, 0xC0, 0xEB,
        0x18, 0x8B, 0x45, 0xFC, 0xE8, 0xA0, 0x49, 0x0D, 0x00, 0x8D, 0x85, 0xCC, 0xFE, 0xFF, 0xFF,
        0xE8, 0xF5, 0xBA, 0x0D, 0x00, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5F, 0x5E,
        0x5A, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x14, 0x05, 0x00, 0x00, 0x89, 0x45, 0xFC,
        0x31, 0xD2, 0x89, 0x55, 0xF8, 0xBB, 0x0C, 0x05, 0x00, 0x00, 0x8D, 0x85, 0xEC, 0xFA, 0xFF,
        0xFF, 0xE8, 0x4C, 0xF0, 0x02, 0x00, 0x6A, 0x00, 0x6A, 0x00, 0x8D, 0x85, 0xEC, 0xFA, 0xFF,
        0xFF, 0x50, 0x68, 0xE5, 0xE9, 0x59, 0x00, 0x8B, 0x0D, 0xE4, 0x35, 0x85, 0x00, 0x51, 0xFF,
        0x15, 0xA8, 0x5E, 0x82, 0x00, 0x83, 0xC4, 0x14, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00,
        0x75, 0x40, 0x8B, 0x45, 0xFC, 0x83, 0x78, 0x54, 0x00, 0x74, 0x0F, 0x8B, 0x45, 0xF8, 0x8D,
        0x95, 0xEC, 0xFA, 0xFF, 0xFF, 0x8B, 0x4D, 0xFC, 0xFF, 0x51, 0x54, 0xBB, 0x0C, 0x05, 0x00,
        0x00, 0x8D, 0x85, 0xEC, 0xFA, 0xFF, 0xFF, 0x31, 0xD2, 0xE8, 0xF9, 0xEF, 0x02, 0x00, 0x6A,
        0x00, 0x6A, 0x00, 0x8D, 0x85, 0xEC, 0xFA, 0xFF, 0xFF, 0x50, 0xFF, 0x15, 0xAC, 0x5E, 0x82,
        0x00, 0x83, 0xC4, 0x0C, 0xEB, 0xB7, 0x8B, 0x45, 0xFC, 0x83, 0x78, 0x54, 0x00, 0x74, 0x0B,
        0x8B, 0x45, 0xF8, 0x31, 0xD2, 0x8B, 0x4D, 0xFC, 0xFF, 0x51, 0x54, 0x89, 0xEC, 0x5D, 0x5A,
        0x59, 0x5B, 0xC3,
    ],
    &[
        0x56, 0x57, 0x55, 0x83, 0xEC, 0x10, 0x89, 0x44, 0x24, 0x0C, 0x89, 0x54, 0x24, 0x08, 0x89,
        0x5C, 0x24, 0x04, 0x89, 0xCB, 0x31, 0xD2, 0x89, 0x14, 0x24, 0xFF, 0x15, 0x1C, 0x80, 0x9E,
        0x00, 0xBA, 0x01, 0x00, 0x00, 0x00, 0x8B, 0x48, 0x3C, 0x89, 0xC6, 0x39, 0xD1, 0x0F, 0x8C,
        0x5C, 0x00, 0x00, 0x00, 0x8B, 0x40, 0x40, 0xB9, 0x28, 0x00, 0x00, 0x00, 0x83, 0xC0, 0x28,
        0x8B, 0x6C, 0x24, 0x0C, 0x3B, 0x28, 0x75, 0x3B, 0x8B, 0x6C, 0x24, 0x08, 0x3B, 0x68, 0x04,
        0x75, 0x32, 0x8B, 0x78, 0x08, 0x47, 0x8B, 0x6C, 0x24, 0x04, 0x66, 0x83, 0xE7, 0xFE, 0x39,
        0xEF, 0x75, 0x22, 0x83, 0x78, 0x10, 0x00, 0x74, 0x1C, 0x83, 0x7C, 0x24, 0x20, 0x00, 0x74,
        0x05, 0x3B, 0x58, 0x18, 0x7C, 0x2A, 0x83, 0x7C, 0x24, 0x20, 0x00, 0x75, 0x09, 0x8B, 0x7E,
        0x40, 0x3B, 0x5C, 0x39, 0x14, 0x7C, 0x1A, 0x83, 0xC0, 0x28, 0x42, 0x8B, 0x7E, 0x3C, 0x83,
        0xC1, 0x28, 0x39, 0xFA, 0x7E, 0xAF, 0x8B, 0x04, 0x24, 0x83, 0xC4, 0x10, 0x5D, 0x5F, 0x5E,
        0xC2, 0x04, 0x00, 0x89, 0x14, 0x24, 0x8B, 0x04, 0x24, 0x83, 0xC4, 0x10, 0x5D, 0x5F, 0x5E,
        0xC2, 0x04, 0x00,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xC7, 0x80, 0x88,
        0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xC7, 0x80, 0x98, 0x02, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xC7, 0x80, 0x9C, 0x02, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xC7, 0x80, 0xA0, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x8B, 0x45, 0xFC, 0xC7, 0x80, 0xA4, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x8B,
        0x45, 0xFC, 0xC7, 0x80, 0xA8, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC,
        0xC7, 0x80, 0xAC, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xC7, 0x80,
        0xB0, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xC7, 0x80, 0xB4, 0x02,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xC7, 0x80, 0xB8, 0x02, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xC7, 0x80, 0xBC, 0x02, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x8B, 0x45, 0xFC, 0xC7, 0x80, 0x30, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF0, 0x8B, 0x45, 0xF0,
        0xD9, 0x00, 0x8B, 0x45, 0xF4, 0xD8, 0x60, 0x08, 0x8B, 0x45, 0x0C, 0xD9, 0x18, 0x8B, 0x45,
        0xF0, 0xD9, 0x40, 0x08, 0x8B, 0x45, 0xF4, 0xD8, 0x60, 0x10, 0x8B, 0x45, 0x0C, 0xD9, 0x58,
        0x08, 0x8B, 0x45, 0x0C, 0xC7, 0x40, 0x04, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x55, 0x0C, 0x8B,
        0x45, 0xF4, 0x83, 0xC0, 0x34, 0xE8, 0xEA, 0x99, 0x0E, 0x00, 0xD9, 0x5D, 0xF8, 0x8B, 0x45,
        0xF4, 0xD9, 0x80, 0x90, 0x00, 0x00, 0x00, 0xD8, 0x45, 0x08, 0xD9, 0x5D, 0xFC, 0xD9, 0x45,
        0xF8, 0xD9, 0xE1, 0xD8, 0x5D, 0xFC, 0xDF, 0xE0, 0x9E, 0x76, 0x04, 0x31, 0xC0, 0xEB, 0x3A,
        0x8B, 0x55, 0x0C, 0x8B, 0x45, 0xF4, 0x83, 0xC0, 0x4C, 0xE8, 0xB9, 0x99, 0x0E, 0x00, 0xD9,
        0x5D, 0xF8, 0x8B, 0x45, 0xF4, 0xD9, 0x80, 0x98, 0x00, 0x00, 0x00, 0xD8, 0x45, 0x08, 0xD9,
        0x5D, 0xFC, 0xD9, 0x45, 0xF8, 0xD9, 0xE1, 0xD8, 0x5D, 0xFC, 0xDF, 0xE0, 0x9E, 0x76, 0x08,
        0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC2, 0x08, 0x00, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC,
        0x5D, 0xC2, 0x08, 0x00,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x31, 0xD2, 0x89, 0x55, 0xFC, 0xC7, 0x05,
        0x1C, 0x76, 0x5B, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xE8, 0x34, 0xF2, 0xFF, 0xFF, 0x89, 0x45,
        0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x7C, 0x2E, 0x8B, 0x45, 0xF8, 0x3B, 0x05, 0xF0, 0x6C, 0x72,
        0x00, 0x7D, 0x23, 0xA1, 0x14, 0x76, 0x5B, 0x00, 0x3B, 0x45, 0xF8, 0x74, 0x0F, 0xBA, 0x7F,
        0x00, 0x00, 0x00, 0xB8, 0x24, 0x00, 0x00, 0x00, 0xE8, 0x77, 0xBA, 0xFA, 0xFF, 0x8B, 0x45,
        0xF8, 0xA3, 0x14, 0x76, 0x5B, 0x00, 0xEB, 0x0A, 0xC7, 0x05, 0x14, 0x76, 0x5B, 0x00, 0xFF,
        0xFF, 0xFF, 0xFF, 0xB8, 0x50, 0x6C, 0x72, 0x00, 0xBB, 0x50, 0x6C, 0x72, 0x00, 0xE8, 0x34,
        0xDB, 0xFF, 0xFF, 0x8B, 0x15, 0x24, 0x6C, 0x72, 0x00, 0xA1, 0x20, 0x6C, 0x72, 0x00, 0xE8,
        0x04, 0xE5, 0xFF, 0xFF, 0xB8, 0x50, 0x6C, 0x72, 0x00, 0xE8, 0x9A, 0xED, 0xFF, 0xFF, 0xB8,
        0x50, 0x6C, 0x72, 0x00, 0xE8, 0x70, 0xEE, 0xFF, 0xFF, 0xB8, 0x50, 0x6C, 0x72, 0x00, 0x8B,
        0x15, 0x14, 0x76, 0x5B, 0x00, 0xE8, 0xA0, 0xE5, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0x89, 0xEC,
        0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x2C, 0x89, 0x45, 0xD4, 0x89, 0x55, 0xD8, 0x89, 0x5D, 0xDC,
        0x89, 0x4D, 0xE0, 0x8D, 0x45, 0xF8, 0x8D, 0x4D, 0xF4, 0x8D, 0x5D, 0xF0, 0x50, 0x8D, 0x55,
        0xEC, 0xB8, 0x90, 0x3A, 0x85, 0x00, 0xE8, 0xA7, 0x24, 0x03, 0x00, 0x8B, 0x45, 0xF4, 0x89,
        0x45, 0xFC, 0xDB, 0x45, 0xFC, 0xD8, 0x0D, 0xC6, 0xA0, 0x59, 0x00, 0xD9, 0x5D, 0xE4, 0x8B,
        0x45, 0xF8, 0x89, 0x45, 0xFC, 0xDB, 0x45, 0xFC, 0xD8, 0x0D, 0xCA, 0xA0, 0x59, 0x00, 0xD9,
        0x5D, 0xE8, 0x8B, 0x45, 0xD4, 0xD9, 0x00, 0xD8, 0x4D, 0xE4, 0xD9, 0x18, 0x8B, 0x45, 0xD4,
        0xD9, 0x40, 0x04, 0xD8, 0x4D, 0xE8, 0xD9, 0x58, 0x04, 0x8B, 0x45, 0xD8, 0xD9, 0x00, 0xD8,
        0x4D, 0xE4, 0xD9, 0x18, 0x8B, 0x45, 0xD8, 0xD9, 0x40, 0x04, 0xD8, 0x4D, 0xE8, 0xD9, 0x58,
        0x04, 0x8B, 0x45, 0xDC, 0xD9, 0x00, 0xD8, 0x4D, 0xE4, 0xD9, 0x18, 0x8B, 0x45, 0xDC, 0xD9,
        0x40, 0x04, 0xD8, 0x4D, 0xE8, 0xD9, 0x58, 0x04, 0x8B, 0x45, 0xE0, 0xD9, 0x00, 0xD8, 0x4D,
        0xE4, 0xD9, 0x18, 0x8B, 0x45, 0xE0, 0xD9, 0x40, 0x04, 0xD8, 0x4D, 0xE8, 0xD9, 0x58, 0x04,
        0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0xA1, 0x70, 0x2E, 0x85,
        0x00, 0x8B, 0x55, 0xF4, 0x89, 0x42, 0x28, 0xA0, 0x6C, 0x2E, 0x85, 0x00, 0x8B, 0x55, 0xF4,
        0x88, 0x42, 0x24, 0x8B, 0x15, 0x48, 0x2E, 0x85, 0x00, 0x8B, 0x45, 0xF4, 0x89, 0x50, 0x34,
        0x8B, 0x15, 0x3C, 0x2E, 0x85, 0x00, 0x8B, 0x45, 0xF4, 0x89, 0x50, 0x30, 0xA1, 0x54, 0x2E,
        0x85, 0x00, 0x8B, 0x55, 0xF4, 0x89, 0x42, 0x2C, 0xA1, 0x4C, 0x2E, 0x85, 0x00, 0x03, 0x05,
        0x40, 0x2E, 0x85, 0x00, 0x8B, 0x15, 0x58, 0x2E, 0x85, 0x00, 0x01, 0xC2, 0x89, 0x55, 0xF8,
        0xA1, 0x50, 0x2E, 0x85, 0x00, 0x8B, 0x0D, 0x44, 0x2E, 0x85, 0x00, 0x8B, 0x15, 0x5C, 0x2E,
        0x85, 0x00, 0x01, 0xC8, 0x01, 0xC2, 0x89, 0x55, 0xFC, 0x83, 0x7D, 0xF8, 0x00, 0x75, 0x09,
        0x8B, 0x45, 0xF4, 0xC6, 0x40, 0x25, 0x64, 0xEB, 0x22, 0x8B, 0x55, 0xFC, 0x8D, 0x04, 0x95,
        0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0xC1, 0xE0, 0x03, 0x01, 0xC2, 0xC1, 0xE2, 0x02, 0x89,
        0xD0, 0xC1, 0xFA, 0x1F, 0xF7, 0x7D, 0xF8, 0x8B, 0x55, 0xF4, 0x88, 0x42, 0x25, 0x89, 0xEC,
        0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x89, 0xC3, 0x80, 0x3D, 0x70, 0xF3, 0x9E, 0x00, 0x00, 0x74, 0x1D, 0x83, 0xFB,
        0xFF, 0x75, 0x20, 0x31, 0xC9, 0x31, 0xDB, 0x89, 0xDA, 0x89, 0xC8, 0x41, 0xE8, 0xE0, 0xFF,
        0xFF, 0xFF, 0x83, 0xF9, 0x40, 0x7C, 0xF1, 0x31, 0xC0, 0x59, 0x5B, 0xC3, 0xB8, 0xF6, 0xFF,
        0xFF, 0xFF, 0x59, 0x5B, 0xC3, 0x89, 0xD8, 0xE8, 0xDF, 0x92, 0x01, 0x00, 0x85, 0xC0, 0x75,
        0x64, 0x56, 0x89, 0xDA, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0xB9, 0xB8, 0xF3, 0x9E,
        0x00, 0x29, 0xD0, 0x8D, 0x91, 0x80, 0x0C, 0x00, 0x00, 0x8B, 0x34, 0x85, 0x38, 0x00, 0x9F,
        0x00, 0x8B, 0x41, 0x07, 0xC1, 0xF8, 0x18, 0x39, 0xD8, 0x75, 0x07, 0x8B, 0x01, 0xE8, 0xEC,
        0x06, 0x00, 0x00, 0x83, 0xC1, 0x64, 0x39, 0xD1, 0x75, 0xE8, 0x31, 0xD2, 0x89, 0xD8, 0x66,
        0x8B, 0x56, 0x06, 0xE8, 0x28, 0xFF, 0xFF, 0xFF, 0x8D, 0x04, 0x9D, 0x00, 0x00, 0x00, 0x00,
        0x29, 0xD8, 0x31, 0xD2, 0x89, 0x14, 0x85, 0x38, 0x00, 0x9F, 0x00, 0x30, 0xD2, 0x88, 0x14,
        0x85, 0x40, 0x00, 0x9F, 0x00, 0x31, 0xC0, 0x5E, 0x59, 0x5B, 0xC3, 0xB8, 0xF8, 0xFF, 0xFF,
        0xFF, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0x55, 0x83, 0xEC, 0x04, 0x8B, 0x3D, 0x7C, 0x39, 0x5C, 0x00, 0x89, 0xC6,
        0x89, 0xD1, 0xF6, 0xC3, 0xFF, 0x0F, 0x85, 0x85, 0x00, 0x00, 0x00, 0xBD, 0xF8, 0x79, 0x5C,
        0x00, 0x85, 0xF6, 0x74, 0x59, 0x66, 0x83, 0x7E, 0x2E, 0x00, 0x75, 0x13, 0x89, 0xFA, 0x89,
        0xF8, 0xC1, 0xFA, 0x1F, 0xC1, 0xE2, 0x04, 0x1B, 0xC2, 0xC1, 0xF8, 0x04, 0x66, 0x89, 0x46,
        0x2E, 0x66, 0x83, 0x7E, 0x30, 0x00, 0x75, 0x15, 0xC7, 0x04, 0x24, 0x0A, 0x00, 0x00, 0x00,
        0x89, 0xFA, 0x89, 0xF8, 0xC1, 0xFA, 0x1F, 0xF7, 0x3C, 0x24, 0x66, 0x89, 0x46, 0x30, 0x66,
        0x83, 0x7E, 0x32, 0x00, 0x75, 0x16, 0xB8, 0x0A, 0x00, 0x00, 0x00, 0x89, 0xFA, 0x89, 0x04,
        0x24, 0xC1, 0xFA, 0x1F, 0x89, 0xF8, 0xF7, 0x3C, 0x24, 0x66, 0x89, 0x46, 0x32, 0x66, 0xC7,
        0x46, 0x2C, 0x03, 0x00, 0x53, 0x89, 0xEA, 0x89, 0xF0, 0xBB, 0xF8, 0x5E, 0x5C, 0x00, 0x89,
        0x3D, 0x7C, 0x39, 0x5C, 0x00, 0xE8, 0x7F, 0x7D, 0xFF, 0xFF, 0x8B, 0x3D, 0x7C, 0x39, 0x5C,
        0x00, 0x83, 0xC4, 0x04, 0x5D, 0x5F, 0x5E, 0x59, 0xC3, 0xBD, 0x14, 0x7A, 0x5C, 0x00, 0xE9,
        0x76, 0xFF, 0xFF, 0xFF,
    ],
    &[
        0x56, 0x57, 0x55, 0x83, 0xEC, 0x08, 0x89, 0xC6, 0x89, 0xD7, 0x89, 0x5C, 0x24, 0x04, 0x89,
        0xCD, 0x80, 0x3D, 0x70, 0xF3, 0x9E, 0x00, 0x00, 0x74, 0x3C, 0x8B, 0x15, 0x30, 0x12, 0xA1,
        0x00, 0x31, 0xDB, 0x31, 0xC9, 0x85, 0xD2, 0x74, 0x15, 0x83, 0xC1, 0x04, 0x43, 0x81, 0xF9,
        0x80, 0x00, 0x00, 0x00, 0x7D, 0x29, 0x83, 0xB9, 0x30, 0x12, 0xA1, 0x00, 0x00, 0x75, 0xEB,
        0x89, 0xF2, 0x89, 0xD8, 0xE8, 0x93, 0x67, 0x01, 0x00, 0x85, 0xC0, 0x7D, 0x1A, 0xB8, 0xFA,
        0xFF, 0xFF, 0xFF, 0x83, 0xC4, 0x08, 0x5D, 0x5F, 0x5E, 0xC3, 0xB8, 0xF6, 0xFF, 0xFF, 0xFF,
        0xEB, 0xF2, 0xB8, 0xF7, 0xFF, 0xFF, 0xFF, 0xEB, 0xEB, 0xE8, 0x70, 0x67, 0x01, 0x00, 0x89,
        0x34, 0x24, 0x31, 0xD2, 0x01, 0xC6, 0xE8, 0x64, 0x67, 0x01, 0x00, 0x29, 0xC7, 0x89, 0xB1,
        0x30, 0x12, 0xA1, 0x00, 0xB9, 0x0C, 0x00, 0x00, 0x00, 0x8D, 0x47, 0xCC, 0xF7, 0xF1, 0x66,
        0x89, 0x46, 0x08, 0x8B, 0x04, 0x24, 0x89, 0x6E, 0x20, 0x89, 0x46, 0x18, 0x8B, 0x44, 0x24,
        0x04, 0x89, 0x46, 0x1C, 0xC7, 0x06, 0xFF, 0xFF, 0xFF, 0xFF, 0x89, 0xD8, 0x83, 0xC4, 0x08,
        0x5D, 0x5F, 0x5E, 0xC3,
    ],
];
// ---------------------------------------------------------------------------
// Dump-pinned constants (read through tools/research/dump_align_kit.py)
// ---------------------------------------------------------------------------

// sub_4ED7F0: tag pointer 0x0059A275 is "\0Cannot support texture ...".
pub const R623HB_4ED7F0_TAG_U32: u32 = 0x6E61_4300;
pub const R623HB_4ED7F0_TAG_HEAD: [u8; 12] = *b"\0Cannot supp";
pub const R623HB_4ED7F0_FLOAT_BASE: u32 = 0x2038; // 8248
pub const R623HB_4ED7F0_DELTA_OFF: u32 = 0x3C; // a1[15]

// sub_514180: 28-byte callback struct v7 and the two zeroed globals.
pub const R623HB_514180_V7: [u32; 7] =
    [0x0051_4B40, 0x0051_4BF0, 0x0051_4C20, 0, 0x0000_054C, 0, 1];
pub const R623HB_514180_8526B0: [u32; 4] = [0; 4];
pub const R623HB_514180_STATE: [i32; 7] = [0; 7];

// sub_5722F0: registry key/value strings and the three relocated IAT slots.
pub const R623HB_5722F0_KEY: &[u8] =
    b"Software\\Microsoft\\Windows\\CurrentVersion\\Internet Settings\0";
pub const R623HB_5722F0_VALUE: &[u8] = b"EnableAutodial\0";
pub const R623HB_5722F0_IAT_OPEN: [u32; 7] = [
    0x76DF_F240,
    0x76DF_F240,
    0x76DF_F240,
    0x76DF_F240,
    0x76DF_F240,
    0x76B6_F240,
    0x76B6_F240,
];
pub const R623HB_5722F0_IAT_QUERY: [u32; 7] = [
    0x76DF_F080,
    0x76DF_F080,
    0x76DF_F080,
    0x76DF_F080,
    0x76DF_F080,
    0x76B6_F080,
    0x76B6_F080,
];
pub const R623HB_5722F0_IAT_SET: [u32; 7] = [
    0x76E0_06F0,
    0x76E0_06F0,
    0x76E0_06F0,
    0x76E0_06F0,
    0x76E0_06F0,
    0x76B7_06F0,
    0x76B7_06F0,
];

// sub_4718A0: separator, suffix, mode and 0x134-byte stack path buffer.
pub const R623HB_4718A0_EXIST_NAM: &[u8] = b"exist.nam\0";
pub const R623HB_4718A0_WB: &[u8] = b"wb\0";
pub const R623HB_4718A0_SEP: &[u8] = b"\\\0";
pub const R623HB_4718A0_BUF: u32 = 0x134;

// sub_517BA0: enum thunks are zero in all seven dumps; name and callback offset.
pub const R623HB_517BA0_NAME: &[u8] = b"NFS High Stakes\0";
pub const R623HB_517BA0_IAT_BEGIN: [u32; 7] = [0; 7];
pub const R623HB_517BA0_IAT_NEXT: [u32; 7] = [0; 7];
pub const R623HB_517BA0_HENUM: [u32; 7] = [0; 7];
pub const R623HB_517BA0_BUF: u32 = 0x50C;
pub const R623HB_517BA0_CB_OFF: u32 = 0x54;

// sub_5808F0: relocated indirect target at 0x9E801C (all seven point at code).
pub const R623HB_5808F0_FNPTR: [u32; 7] = [
    0x7129_1130,
    0x734E_1890,
    0x734E_1890,
    0x734E_1890,
    0x734E_1890,
    0x7320_0EA0,
    0x7320_0EA0,
];

// sub_4056E0: the 12 dword offsets cleared in the record.
pub const R623HB_4056E0_OFFSETS: [u32; 12] = [
    0x288, 0x298, 0x29C, 0x2A0, 0x2A4, 0x2A8, 0x2AC, 0x2B0, 0x2B4, 0x2B8, 0x2BC, 0x330,
];

// sub_45D690: caller 45D8C0 scales by 2^-16, compares against 2.0, then 2^16.
pub const R623HB_45D690_CALLER_SCALE_BITS: [u32; 3] = [0x3780_0000, 0x4000_0000, 0x4780_0000];

// sub_482630: hover inputs, five overlapping 3-dword records, and the slider table.
pub const R623HB_482630_X: [i32; 7] = [0x1CC, 0x1CC, 0x1CC, 0x1CC, 0x1CC, 0xCA, 0x67];
pub const R623HB_482630_Y: [i32; 7] = [0x16D, 0x16D, 0x16D, 0x16D, 0x16D, 0x167, 0x38];
pub const R623HB_482630_MODE: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
pub const R623HB_482630_COUNT: [i32; 7] = [5; 7];
pub const R623HB_482630_PREV: [i32; 7] = [0; 7];
pub const R623HB_482630_STATE_5B761C: [i32; 7] = [-1; 7];
pub const R623HB_482630_RECT_D0: [u32; 5] = [
    0x0000_00FF,
    0x0011_0042,
    0x0011_003F,
    0x0011_0035,
    0x0011_0043,
];
pub const R623HB_482630_RECT_D1: [u32; 5] = [
    0x0127_00BB,
    0x0127_00D9,
    0x0127_00F7,
    0x0127_0115,
    0x0127_0133,
];
pub const R623HB_482630_RECT_D2: [u32; 5] = [
    0x0011_0042,
    0x0011_003F,
    0x0011_0035,
    0x0011_0043,
    0x0011_0028,
];
pub const R623HB_482630_HOVER: [i32; 7] = [-1, -1, -1, -1, -1, 0, -1];
pub const R623HB_482630_726C20: u32 = 1;
pub const R623HB_482630_726C24: u32 = 0x0072_B6A4;
pub const R623HB_482630_SLIDER_BITS: [u32; 4] =
    [0x42FF_0000, 0x4361_0000, 0x43B0_4000, 0x43CF_8000];
pub const R623HB_482630_726C50_TAIL: [u32; 4] = [1, 2, 3, 4];

// sub_4E7AD0: two screen rects in 0x853A90 and the two 1/640, 1/480 reciprocals.
pub const R623HB_4E7AD0_DIMS: [[u32; 2]; 7] = [
    [3840, 2160],
    [3840, 2160],
    [3840, 2160],
    [3840, 2160],
    [3840, 2160],
    [640, 480],
    [3840, 2160],
];
pub const R623HB_4E7AD0_INV640: u32 = 0x3ACC_CCCD;
pub const R623HB_4E7AD0_INV480: u32 = 0x3B08_8889;

// sub_510350: eleven global counters/fields are zero in all seven dumps.
pub const R623HB_510350_GLOBALS: [u32; 11] = [0; 11];
pub const R623HB_510350_RATIO_FALLBACK: u8 = 0x64;

// sub_54A8B8: gate byte, first descriptor pointer/count, and 32-record scan match
// counts for a1 = 0..3 (seven dumps, dialog empty for a1 != 0).
pub const R623HB_54A8B8_GATE: [u8; 7] = [1; 7];
pub const R623HB_54A8B8_PTR0: [u32; 7] = [
    0x0634_EA28,
    0x039C_69C8,
    0x03A7_6D58,
    0x039D_EA28,
    0x039C_5490,
    0x0687_14C8,
    0x0394_69C8,
];
pub const R623HB_54A8B8_COUNT0: [u16; 7] = [84, 84, 84, 84, 84, 38, 84];
pub const R623HB_54A8B8_COUNTS_1_3: [u16; 3] = [4, 128, 4];
pub const R623HB_54A8B8_MATCH_COUNTS: [[u8; 7]; 4] = [
    [15, 18, 18, 15, 16, 31, 21],
    [4, 4, 4, 4, 4, 4, 4],
    [2, 1, 1, 2, 2, 0, 1],
    [4, 3, 3, 4, 4, 0, 3],
];
pub const R623HB_54A8B8_FLAG_STEP: u32 = 12;

// sub_55F580: clock dword 0x80 and the three tables it indexes.
pub const R623HB_55F580_CLOCK: [u32; 7] = [0x80; 7];
pub const R623HB_55F580_TABLE_OFF: [u32; 8] = [
    5,
    0x0057_6870,
    0x0057_6A50,
    0x0057_6AA0,
    0x0057_6AD0,
    0x0057_6B30,
    1,
    0,
];
pub const R623HB_55F580_TABLE_ON: [u32; 8] = [
    0,
    0x0057_7360,
    0x0057_76B0,
    0x0057_7770,
    0x0057_77B0,
    0x0057_7840,
    0x0057_7BE0,
    0x0057_7BE0,
];
pub const R623HB_55F580_TABLE_IFACE: [u32; 8] = [
    0x0055_F430,
    0x0055_F4C0,
    0x0055_F4E0,
    0x0055_F510,
    0x0055_F520,
    0x0055_F530,
    0x0055_F560,
    0,
];

// sub_565E18: gate, first occupied slot (index 1 follows), its header fields and
// the 0x57C5F0 stub `xor eax,eax; ret`.
pub const R623HB_565E18_GATE: [u8; 7] = [1; 7];
pub const R623HB_565E18_SLOT0: [u32; 7] = [
    0x0536_EB20,
    0x029D_EB20,
    0x02A8_EB20,
    0x029F_EB20,
    0x029D_EB20,
    0x029D_EB20,
    0x0295_EB20,
];
pub const R623HB_565E18_ZERO_TAIL: [u32; 31] = [0; 31];
pub const R623HB_565E18_SLOT0_WORD8: [u16; 7] = [300; 7];
pub const R623HB_565E18_SLOT0_F18: [u32; 7] = R623HB_565E18_SLOT0;
pub const R623HB_565E18_SLOT0_F1C: [u32; 7] = [0x0054_9D64; 7];
pub const R623HB_565E18_SLOT0_F20: [u32; 7] = [0x0054_9D80; 7];
pub const R623HB_565E18_STUB: [u8; 3] = [0x31, 0xC0, 0xC3];

mod tests {
    use super::*;

    fn fnv64(data: &[u8]) -> u64 {
        let mut h: u64 = 0xCBF2_9CE4_8422_2325;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    fn find(code: &[u8], pat: &[u8]) -> Option<usize> {
        code.windows(pat.len()).position(|w| w == pat)
    }

    fn occurrences(code: &[u8], pat: &[u8]) -> usize {
        code.windows(pat.len()).filter(|w| *w == pat).count()
    }

    fn call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
        if code.get(off).copied()? != 0xE8 {
            return None;
        }
        let rel = i32::from_le_bytes([
            *code.get(off + 1)?,
            *code.get(off + 2)?,
            *code.get(off + 3)?,
            *code.get(off + 4)?,
        ]);
        Some((ea + off as u32 + 5).wrapping_add(rel as u32))
    }

    fn close_f32(a: f32, b: f32) -> bool {
        (a - b).abs() <= 1e-6
    }

    #[test]
    fn r623hb_code_table_matches_7_of_7_shapes() {
        assert_eq!(R623HB_NAMES.len(), 14);
        assert_eq!(R623HB_EAS.len(), 14);
        assert_eq!(R623HB_SIZES.len(), 14);
        assert_eq!(R623HB_CODE.len(), 14);
        assert_eq!(R623HB_CODE_SHA256.len(), 14);
        assert_eq!(R623HB_DUMPS.len(), 7);
        assert_eq!(
            R623HB_SIZES.iter().map(|&s| s as u32).sum::<u32>(),
            167 * 3 + 168 * 3 + 169 * 8
        );
        assert_eq!(R623HB_CODE.iter().map(|c| c.len()).sum::<usize>(), 2357);
        for i in 0..14 {
            assert_eq!(
                R623HB_CODE[i].len(),
                R623HB_SIZES[i] as usize,
                "{}",
                R623HB_NAMES[i]
            );
            assert_eq!(
                fnv64(R623HB_CODE[i]),
                R623HB_CODE_FNV64[i],
                "{}",
                R623HB_NAMES[i]
            );
            assert_eq!(R623HB_CODE_SHA256[i].len(), 64);
        }

        // 31 direct call rel32 sites decoded from the dumped bytes.
        let expect: [&[(usize, u32)]; 14] = [
            &[(0x4A, 0x0054_5990)],
            &[
                (0x12, 0x0054_6C10),
                (0x42, 0x004E_4DC0),
                (0x51, 0x004E_4F10),
                (0x64, 0x0051_7360),
                (0x8A, 0x0051_7890),
                (0x9A, 0x0051_7360),
            ],
            &[],
            &[
                (0x49, 0x004A_0540),
                (0x76, 0x0054_6118),
                (0x8B, 0x0054_62D0),
                (0x96, 0x0054_D430),
            ],
            &[(0x1F, 0x0054_6C10), (0x72, 0x0054_6C10)],
            &[],
            &[],
            &[(0x41, 0x0054_70C0), (0x72, 0x0054_70C0)],
            &[
                (0x17, 0x0048_1880),
                (0x44, 0x0042_E0F0),
                (0x67, 0x0048_01D0),
                (0x77, 0x0048_0BB0),
                (0x81, 0x0048_1450),
                (0x8B, 0x0048_1530),
                (0x9B, 0x0048_0C70),
            ],
            &[(0x24, 0x0051_9FA0)],
            &[],
            &[
                (0x1B, 0x0054_A8B8),
                (0x34, 0x0056_3BD0),
                (0x67, 0x0054_B010),
                (0x7B, 0x0054_A860),
            ],
            &[(0x8C, 0x0055_7390)],
            &[
                (0x40, 0x0057_C5F0),
                (0x63, 0x0057_C5F0),
                (0x6F, 0x0057_C5F0),
            ],
        ];
        let mut total = 0usize;
        for i in 0..14 {
            total += expect[i].len();
            for &(off, target) in expect[i] {
                assert_eq!(
                    call_target(R623HB_CODE[i], R623HB_EAS[i], off),
                    Some(target),
                    "{} +{:#x}",
                    R623HB_NAMES[i],
                    off
                );
            }
        }
        assert_eq!(total, 31);
    }

    /* ---------------- sub_4ED7F0 (0x004ED7F0, 167 B) ---------------- */

    fn floats_4ed7f0(a1: &[u32], count: usize) -> Vec<f32> {
        let delta = a1[0x3C / 4] as usize;
        let base = 0x2038 + delta;
        (0..count)
            .map(|i| f32::from_bits(a1[(base + 4 * i) / 4]))
            .collect()
    }

    fn build_4ed7f0(first: u32, count: u32, floats: &[f32]) -> (Vec<u32>, u32) {
        let size = 4 * count + 12;
        let mut out = vec![0u32; (size / 4) as usize];
        out[1] = first;
        out[2] = count;
        for (i, f) in floats.iter().enumerate() {
            out[3 + i] = f.to_bits();
        }
        (out, size)
    }

    #[test]
    fn r623hb_4ed7f0_copies_count_floats_into_size_tagged_block() {
        assert_eq!(R623HB_4ED7F0_TAG_U32, 0x6E61_4300);
        assert_eq!(R623HB_4ED7F0_TAG_HEAD, *b"\0Cannot supp");
        assert_eq!(R623HB_4ED7F0_FLOAT_BASE, 8248);
        let code = R623HB_CODE[0];
        assert_eq!(find(code, &[0x05, 0x38, 0x20, 0x00, 0x00]), Some(0x11));
        assert_eq!(find(code, &[0x8B, 0x4A, 0x3C]), Some(0x1F));
        assert_eq!(find(code, &[0x8B, 0x40, 0x0C]), Some(0x2A));
        assert_eq!(find(code, &[0xC1, 0xE0, 0x02]), Some(0x33));
        assert_eq!(find(code, &[0xB8, 0x75, 0xA2, 0x59, 0x00]), Some(0x41));
        assert_eq!(
            find(code, &[0xC7, 0x00, 0x00, 0x00, 0x00, 0x00]),
            Some(0x55)
        );

        let (out, size) = build_4ed7f0(0x1122_3344, 2, &[1.5, -2.25]);
        assert_eq!(size, 20);
        assert_eq!(out, vec![0, 0x1122_3344, 2, 0x3FC0_0000, 0xC010_0000]);
        assert_eq!(out.len() * 4, size as usize);

        // The copy source is (char*)a1 + a1[15] + 0x2038; a1[3] is the float count.
        let mut a1 = vec![0u32; 0x2400 / 4];
        a1[0x0C / 4] = 2;
        a1[0x3C / 4] = 8;
        a1[(0x2038 + 8) / 4] = 1.5f32.to_bits();
        a1[(0x2038 + 12) / 4] = (-2.25f32).to_bits();
        assert_eq!(floats_4ed7f0(&a1, 2), vec![1.5, -2.25]);

        let (out0, size0) = build_4ed7f0(0xABCD_0001, 0, &[]);
        assert_eq!(size0, 12);
        assert_eq!(out0, vec![0, 0xABCD_0001, 0]);
    }

    /* ---------------- sub_514180 (0x00514180, 167 B) ---------------- */

    fn run_514180(mut probe: impl FnMut(&mut i32) -> i32) -> (i32, i32, Vec<String>) {
        let mut state = 0i32; // dump dword_853568
        let mut log = vec![
            "memset(v7,0,0x1c)".to_string(),
            "4e4dc0(eax=0x8526b0,edx=&v7)".to_string(),
            "4e4f10(eax=0x8526b0,ebx=0x514930)".to_string(),
            "517360(eax=3,edx=0)".to_string(),
        ];
        while state == 0 {
            log.push("517890(eax=v7[0]=0x514b40)".to_string());
            let r = probe(&mut state);
            if r != 0 {
                log.push("517360(eax=2,edx=0)".to_string());
                return (0, state, log);
            }
        }
        if state == -17 {
            return (1, state, log);
        }
        log.push("517360(eax=2,edx=0)".to_string());
        (0, state, log)
    }

    #[test]
    fn r623hb_514180_lifecycle_registers_callbacks_and_waits_for_state() {
        assert_eq!(
            R623HB_514180_V7,
            [0x0051_4B40, 0x0051_4BF0, 0x0051_4C20, 0, 0x54C, 0, 1]
        );
        assert_eq!(R623HB_514180_8526B0, [0; 4]);
        assert_eq!(R623HB_514180_STATE, [0; 7]);
        let code = R623HB_CODE[1];
        assert_eq!(find(code, &[0xBB, 0x1C, 0x00, 0x00, 0x00]), Some(0x08));
        assert_eq!(
            find(code, &[0xC7, 0x45, 0xFC, 0x01, 0x00, 0x00, 0x00]),
            Some(0x17)
        );
        assert_eq!(
            find(code, &[0xC7, 0x45, 0xF4, 0x4C, 0x05, 0x00, 0x00]),
            Some(0x1E)
        );
        assert_eq!(
            find(code, &[0xC7, 0x45, 0xE4, 0x40, 0x4B, 0x51, 0x00]),
            Some(0x25)
        );
        assert_eq!(
            find(code, &[0xC7, 0x45, 0xE8, 0xF0, 0x4B, 0x51, 0x00]),
            Some(0x2C)
        );
        assert_eq!(
            find(code, &[0xC7, 0x45, 0xEC, 0x20, 0x4C, 0x51, 0x00]),
            Some(0x33)
        );
        assert_eq!(occurrences(code, &[0xB8, 0xB0, 0x26, 0x85, 0x00]), 2);
        assert_eq!(find(code, &[0xBB, 0x30, 0x49, 0x51, 0x00]), Some(0x4C));
        assert_eq!(find(code, &[0xA3, 0x68, 0x35, 0x85, 0x00]), Some(0x5A));
        assert_eq!(find(code, &[0x83, 0xFA, 0xEF]), Some(0x73));
        assert_eq!(find(code, &[0xB8, 0x01, 0x00, 0x00, 0x00]), Some(0x78));
        assert_eq!(find(code, &[0xB8, 0x03, 0x00, 0x00, 0x00]), Some(0x5F));

        let (r, st, log) = run_514180(|s| {
            *s = -17;
            0
        });
        assert_eq!((r, st), (1, -17));
        assert_eq!(log.len(), 5);
        assert_eq!(log[4], "517890(eax=v7[0]=0x514b40)");
        assert!(!log.contains(&"517360(eax=2,edx=0)".to_string()));

        let (r, st, log) = run_514180(|s| {
            *s = 4;
            0
        });
        assert_eq!((r, st), (0, 4));
        assert_eq!(log.last().unwrap(), "517360(eax=2,edx=0)");

        let (r, st, log) = run_514180(|_s| 1);
        assert_eq!((r, st), (0, 0));
        assert_eq!(log.last().unwrap(), "517360(eax=2,edx=0)");
    }

    /* ---------------- sub_5722F0 (0x005722F0, 167 B) ---------------- */

    fn run_5722f0(
        input: i32,
        open_ok: bool,
        query_ok: bool,
        old: i32,
    ) -> (i32, Vec<&'static str>, Option<i32>) {
        let mut data = -1i32;
        if !open_ok {
            return (data, vec!["RegOpenKeyExA:fail"], None);
        }
        let mut log = vec!["RegOpenKeyExA:ok"];
        if query_ok {
            data = old;
            log.push("RegQueryValueExA:ok");
            if data != input && input != -1 {
                log.push("RegSetValueExA:EnableAutodial,type=3,cbData=4");
                return (data, log, Some(input));
            }
        } else {
            log.push("RegQueryValueExA:fail");
        }
        (data, log, None)
    }

    #[test]
    fn r623hb_5722f0_reads_and_writes_registry_autodial_dword() {
        assert_eq!(
            R623HB_5722F0_KEY,
            b"Software\\Microsoft\\Windows\\CurrentVersion\\Internet Settings\0"
        );
        assert_eq!(R623HB_5722F0_VALUE, b"EnableAutodial\0");
        assert_eq!(
            R623HB_5722F0_IAT_OPEN,
            [
                0x76DF_F240,
                0x76DF_F240,
                0x76DF_F240,
                0x76DF_F240,
                0x76DF_F240,
                0x76B6_F240,
                0x76B6_F240
            ]
        );
        assert_eq!(
            R623HB_5722F0_IAT_QUERY,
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
        assert_eq!(
            R623HB_5722F0_IAT_SET,
            [
                0x76E0_06F0,
                0x76E0_06F0,
                0x76E0_06F0,
                0x76E0_06F0,
                0x76E0_06F0,
                0x76B7_06F0,
                0x76B7_06F0
            ]
        );
        let code = R623HB_CODE[2];
        assert_eq!(find(code, &[0x68, 0x3F, 0x00, 0x0F, 0x00]), Some(0x10));
        assert_eq!(find(code, &[0x68, 0x64, 0xAB, 0x5A, 0x00]), Some(0x17));
        assert_eq!(find(code, &[0x68, 0x01, 0x00, 0x00, 0x80]), Some(0x21));
        assert_eq!(occurrences(code, &[0x68, 0xA0, 0xAB, 0x5A, 0x00]), 2);
        assert_eq!(find(code, &[0x83, 0xFE, 0xFF]), Some(0x79));
        assert_eq!(
            find(code, &[0xFF, 0x15, 0x98, 0xF4, 0x58, 0x00]),
            Some(0x2B)
        );
        assert_eq!(
            find(code, &[0xFF, 0x15, 0x9C, 0xF4, 0x58, 0x00]),
            Some(0x64)
        );
        assert_eq!(
            find(code, &[0xFF, 0x15, 0xA0, 0xF4, 0x58, 0x00]),
            Some(0x94)
        );
        assert_eq!(find(code, &[0x6A, 0x04]), Some(0x7E));
        assert_eq!(find(code, &[0x6A, 0x03]), Some(0x85));

        assert_eq!(
            run_5722f0(1, false, false, 0),
            (-1, vec!["RegOpenKeyExA:fail"], None)
        );
        assert_eq!(
            run_5722f0(1, true, false, 0),
            (-1, vec!["RegOpenKeyExA:ok", "RegQueryValueExA:fail"], None)
        );
        assert_eq!(
            run_5722f0(1, true, true, 1),
            (1, vec!["RegOpenKeyExA:ok", "RegQueryValueExA:ok"], None)
        );
        assert_eq!(
            run_5722f0(-1, true, true, 7),
            (7, vec!["RegOpenKeyExA:ok", "RegQueryValueExA:ok"], None)
        );
        let (r, log, written) = run_5722f0(1, true, true, 7);
        assert_eq!((r, written), (7, Some(1)));
        assert_eq!(log.len(), 3);
    }

    /* ---------------- sub_4718A0 (0x004718A0, 168 B) ---------------- */

    fn build_path_4718a0(input: &str) -> String {
        let mut path = input.to_string();
        if path.is_empty() || !path.ends_with('\\') {
            path.push('\\');
        }
        path.push_str("exist.nam");
        path
    }

    fn run_4718a0(input: &str, fopen_ok: bool) -> (i32, String, Vec<&'static str>) {
        let path = build_path_4718a0(input);
        if !fopen_ok {
            return (0, path, vec!["fopen:fail"]);
        }
        (1, path, vec!["fopen:ok", "fclose", "54d430"])
    }

    #[test]
    fn r623hb_4718a0_builds_exist_nam_path_and_fopens_wb() {
        assert_eq!(R623HB_4718A0_EXIST_NAM, b"exist.nam\0");
        assert_eq!(R623HB_4718A0_WB, b"wb\0");
        assert_eq!(R623HB_4718A0_SEP, b"\\\0");
        assert_eq!(R623HB_4718A0_BUF, 0x134);
        let code = R623HB_CODE[3];
        assert_eq!(
            find(code, &[0x81, 0xEC, 0x34, 0x01, 0x00, 0x00]),
            Some(0x07)
        );
        assert_eq!(find(code, &[0xBA, 0x95, 0x44, 0x59, 0x00]), Some(0x19));
        assert_eq!(find(code, &[0xBE, 0x8B, 0x44, 0x59, 0x00]), Some(0x3E));

        assert_eq!(build_path_4718a0("P000"), "P000\\exist.nam");
        assert_eq!(build_path_4718a0("C:\\SAVE\\"), "C:\\SAVE\\exist.nam");
        assert_eq!(build_path_4718a0(""), "\\exist.nam");
        assert_eq!(
            run_4718a0("P001", false),
            (0, "P001\\exist.nam".to_string(), vec!["fopen:fail"])
        );
        assert_eq!(run_4718a0("P001", true).0, 1);
        assert_eq!(
            run_4718a0("P001", true).2,
            vec!["fopen:ok", "fclose", "54d430"]
        );
    }

    /* ---------------- sub_517BA0 (0x00517BA0, 168 B) ---------------- */

    fn run_517ba0(a1: u32, cb_ret: Option<i32>, begin: i32, nexts: &[i32]) -> (i32, Vec<String>) {
        let mut log = vec![format!(
            "enum_begin(eax=0x{a1:x},enum=0x8535e4,name=0x59e9e5,size=0x50c)"
        )];
        let mut r = begin;
        let mut i = 0usize;
        while r == 0 {
            if cb_ret.is_some() {
                log.push("cb(ecx=a1,edx=frame)".to_string());
            }
            log.push("memset(buf,0,0x50c)".to_string());
            r = nexts[i];
            i += 1;
            log.push("enum_next(buf,0,0)".to_string());
        }
        if let Some(v) = cb_ret {
            log.push("cb(ecx=a1,edx=0)".to_string());
            (v, log)
        } else {
            (a1 as i32, log)
        }
    }

    #[test]
    fn r623hb_517ba0_enumerates_high_stakes_devices_via_callbacks() {
        assert_eq!(R623HB_517BA0_NAME, b"NFS High Stakes\0");
        assert_eq!(R623HB_517BA0_IAT_BEGIN, [0; 7]);
        assert_eq!(R623HB_517BA0_IAT_NEXT, [0; 7]);
        assert_eq!(R623HB_517BA0_HENUM, [0; 7]);
        assert_eq!(R623HB_517BA0_BUF, 0x50C);
        assert_eq!(R623HB_517BA0_CB_OFF, 0x54);
        let code = R623HB_CODE[4];
        assert_eq!(
            find(code, &[0x81, 0xEC, 0x14, 0x05, 0x00, 0x00]),
            Some(0x06)
        );
        assert_eq!(occurrences(code, &[0xBB, 0x0C, 0x05, 0x00, 0x00]), 2);
        assert_eq!(find(code, &[0x68, 0xE5, 0xE9, 0x59, 0x00]), Some(0x2F));
        assert_eq!(
            find(code, &[0x8B, 0x0D, 0xE4, 0x35, 0x85, 0x00]),
            Some(0x34)
        );
        assert_eq!(
            find(code, &[0xFF, 0x15, 0xA8, 0x5E, 0x82, 0x00]),
            Some(0x3B)
        );
        assert_eq!(
            find(code, &[0xFF, 0x15, 0xAC, 0x5E, 0x82, 0x00]),
            Some(0x82)
        );
        assert_eq!(occurrences(code, &[0x83, 0x78, 0x54, 0x00]), 2);
        assert_eq!(occurrences(code, &[0xFF, 0x51, 0x54]), 2);

        let (r, log) = run_517ba0(0x1111, Some(42), 0, &[0, 1]);
        assert_eq!(r, 42);
        assert_eq!(
            log.iter()
                .filter(|s| s.as_str() == "cb(ecx=a1,edx=frame)")
                .count(),
            2
        );
        assert_eq!(log.last().unwrap(), "cb(ecx=a1,edx=0)");
        assert_eq!(log.len(), 1 + 2 * 3 + 1);

        let (r, log) = run_517ba0(0x1111, None, 1, &[]);
        assert_eq!((r, log.len()), (0x1111, 1));

        let (r, log) = run_517ba0(0x1111, Some(7), 0x8000_4005u32 as i32, &[]);
        assert_eq!(r, 7);
        assert_eq!(log.len(), 2);
    }

    /* ---------------- sub_5808F0 (0x005808F0, 168 B) ---------------- */

    #[derive(Clone, Copy)]
    struct Rec5808 {
        key0: u32,
        key1: u32,
        field8: u32,
        nonzero: u32,
        limit0: u32,
        limit1: u32,
    }

    fn run_5808f0(recs: &[Rec5808], a1: u32, a2: u32, a3: u32, a4: u32, a5: bool) -> u32 {
        if recs.is_empty() {
            return 0;
        }
        for (i, r) in recs.iter().enumerate() {
            if r.key0 == a1 && r.key1 == a2 {
                let v11 = r.field8.wrapping_add(1) & 0xFFFF_FFFE;
                if v11 == a4 && r.nonzero != 0 && ((a5 && a3 < r.limit1) || (!a5 && a3 < r.limit0))
                {
                    return i as u32 + 1;
                }
            }
        }
        0
    }

    #[test]
    fn r623hb_5808f0_scans_40_byte_records_for_matching_parity_and_limit() {
        assert_eq!(
            R623HB_5808F0_FNPTR,
            [
                0x7129_1130,
                0x734E_1890,
                0x734E_1890,
                0x734E_1890,
                0x734E_1890,
                0x7320_0EA0,
                0x7320_0EA0
            ]
        );
        let code = R623HB_CODE[5];
        assert_eq!(
            find(code, &[0xFF, 0x15, 0x1C, 0x80, 0x9E, 0x00]),
            Some(0x19)
        );
        assert_eq!(find(code, &[0x8B, 0x48, 0x3C]), Some(0x24));
        assert_eq!(find(code, &[0x8B, 0x40, 0x40]), Some(0x31));
        assert_eq!(find(code, &[0xB9, 0x28, 0x00, 0x00, 0x00]), Some(0x34));
        assert_eq!(occurrences(code, &[0x83, 0xC0, 0x28]), 2);
        assert_eq!(find(code, &[0x3B, 0x28]), Some(0x40));
        assert_eq!(find(code, &[0x66, 0x83, 0xE7, 0xFE]), Some(0x55));
        assert_eq!(find(code, &[0x83, 0x78, 0x10, 0x00]), Some(0x5D));
        assert_eq!(find(code, &[0x3B, 0x58, 0x18]), Some(0x6A));
        assert_eq!(find(code, &[0x3B, 0x5C, 0x39, 0x14]), Some(0x79));
        assert_eq!(occurrences(code, &[0xC2, 0x04, 0x00]), 2);

        let recs = [
            Rec5808 {
                key0: 0x10,
                key1: 0x20,
                field8: 5,
                nonzero: 1,
                limit0: 8,
                limit1: 10,
            },
            Rec5808 {
                key0: 0x100,
                key1: 0x200,
                field8: 5,
                nonzero: 1,
                limit0: 8,
                limit1: 10,
            },
            Rec5808 {
                key0: 0x100,
                key1: 0x200,
                field8: 5,
                nonzero: 0,
                limit0: 8,
                limit1: 10,
            },
        ];
        assert_eq!(run_5808f0(&recs, 0x100, 0x200, 9, 6, true), 2);
        assert_eq!(run_5808f0(&recs, 0x100, 0x200, 9, 6, false), 0);
        assert_eq!(run_5808f0(&recs, 0x100, 0x200, 7, 6, false), 2);
        assert_eq!(run_5808f0(&recs, 0x100, 0x200, 9, 7, true), 0);
        assert_eq!(run_5808f0(&recs, 0x100, 0x200, 10, 6, true), 0);
        assert_eq!(run_5808f0(&recs, 0x10, 0x20, 1, 6, true), 1);
        assert_eq!(run_5808f0(&recs, 0x100, 0x201, 9, 6, true), 0);
        assert_eq!(run_5808f0(&[], 0, 0, 0, 0, true), 0);
        // odd field8 also lands on even v11: 6+1=7 -> &0xFFFE = 6.
        let odd = [Rec5808 {
            key0: 1,
            key1: 2,
            field8: 6,
            nonzero: 1,
            limit0: 100,
            limit1: 100,
        }];
        assert_eq!(run_5808f0(&odd, 1, 2, 5, 6, true), 1);
    }

    /* ---------------- sub_4056E0 (0x004056E0, 169 B) ---------------- */

    fn clear_4056e0(buf: &mut [u32]) {
        for off in R623HB_4056E0_OFFSETS {
            buf[(off / 4) as usize] = 0;
        }
    }

    #[test]
    fn r623hb_4056e0_zeroes_twelve_fields_in_large_record() {
        assert_eq!(
            R623HB_4056E0_OFFSETS,
            [0x288, 0x298, 0x29C, 0x2A0, 0x2A4, 0x2A8, 0x2AC, 0x2B0, 0x2B4, 0x2B8, 0x2BC, 0x330]
        );
        let code = R623HB_CODE[6];
        for (k, off) in R623HB_4056E0_OFFSETS.iter().enumerate() {
            let pat = [
                0xC7,
                0x80,
                (off & 0xFF) as u8,
                (off >> 8) as u8,
                (off >> 16) as u8,
                0,
                0,
                0,
                0,
                0,
            ];
            assert_eq!(find(code, &pat), Some(0x0C + 0x0D * k), "field {off:#x}");
        }
        assert_eq!(occurrences(code, &[0xC7, 0x80]), 12);

        let mut buf = vec![0xA5A5_A5A5u32; 0x400 / 4];
        clear_4056e0(&mut buf);
        let zeroes: Vec<u32> = buf
            .iter()
            .enumerate()
            .filter(|(_, &v)| v == 0)
            .map(|(i, _)| (i * 4) as u32)
            .collect();
        assert_eq!(zeroes, R623HB_4056E0_OFFSETS.to_vec());
    }

    /* ---------------- sub_45D690 (0x0045D690, 169 B) ---------------- */

    fn run_45d690(a1: &[f32], a2: &[f32], a4: f32) -> (bool, [f32; 3]) {
        let mut out = [0f32; 3];
        out[0] = a2[0] - a1[2];
        out[2] = a2[2] - a1[4];
        out[1] = 0.0;
        let v9 = a1[13] * out[0] + a1[14] * out[1] + a1[15] * out[2];
        if v9.abs() > a1[36] + a4 {
            return (false, out);
        }
        let v10 = a1[19] * out[0] + a1[20] * out[1] + a1[21] * out[2];
        (v10.abs() <= a1[38] + a4, out)
    }

    #[test]
    fn r623hb_45d690_projects_point_and_checks_abs_dot_thresholds() {
        assert_eq!(
            R623HB_45D690_CALLER_SCALE_BITS,
            [0x3780_0000, 0x4000_0000, 0x4780_0000]
        );
        let code = R623HB_CODE[7];
        assert_eq!(find(code, &[0xD8, 0x60, 0x08]), Some(0x14));
        assert_eq!(find(code, &[0xD8, 0x60, 0x10]), Some(0x25));
        assert_eq!(
            find(code, &[0xC7, 0x40, 0x04, 0x00, 0x00, 0x00, 0x00]),
            Some(0x31)
        );
        assert_eq!(find(code, &[0x83, 0xC0, 0x34]), Some(0x3E));
        assert_eq!(find(code, &[0x83, 0xC0, 0x4C]), Some(0x6F));
        assert_eq!(
            find(code, &[0xD9, 0x80, 0x90, 0x00, 0x00, 0x00]),
            Some(0x4C)
        );
        assert_eq!(
            find(code, &[0xD9, 0x80, 0x98, 0x00, 0x00, 0x00]),
            Some(0x7D)
        );
        assert_eq!(occurrences(code, &[0xD9, 0xE1]), 2);
        assert_eq!(occurrences(code, &[0xD8, 0x45, 0x08]), 2);
        assert_eq!(occurrences(code, &[0xC2, 0x08, 0x00]), 2);

        let mut a1 = [0f32; 40];
        a1[2] = 100.0;
        a1[4] = 200.0;
        a1[13] = 1.0;
        a1[36] = 5.0;
        a1[38] = 7.0;

        let (ok, out) = run_45d690(&a1, &[103.0, 999.0, 204.0], 0.0);
        assert!(ok);
        assert_eq!(out, [3.0, 0.0, 4.0]);
        assert_eq!(out[1].to_bits(), 0);

        // |dot| is inclusive: 5.0 <= 5.0; 6.0 > 5.0 rejects before the second dot.
        assert!(run_45d690(&a1, &[105.0, 0.0, 204.0], 0.0).0);
        assert!(!run_45d690(&a1, &[106.0, 0.0, 204.0], 0.0).0);
        assert!(run_45d690(&a1, &[106.0, 0.0, 204.0], 1.0).0);

        // Second axis uses a1+0x4c and the +0x98 tolerance; out[2]=4 -> 4 <= 7.
        a1[21] = 1.0;
        assert!(run_45d690(&a1, &[103.0, 0.0, 204.0], 0.0).0);
        assert!(!run_45d690(&a1, &[103.0, 0.0, 208.0], 0.0).0);
        assert!(run_45d690(&a1, &[103.0, 0.0, 208.0], 1.0).0);

        // Fractional inputs stay well inside the 1e-6 float bound.
        a1[13] = 2.0;
        let (ok, out) = run_45d690(&a1, &[100.5, 0.0, 204.0], 0.0);
        assert!(ok);
        assert!(close_f32(out[0], 0.5));
        assert!(close_f32(out[2], 4.0));
    }

    /* ---------------- sub_482630 (0x00482630, 169 B) ---------------- */

    fn hi16_at(bytes: &[u8; 12], off: usize) -> i32 {
        i32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]]) >> 16
    }

    fn hover_481880(mode: u32, x: i32, y: i32, count: i32, rects: &[[u8; 12]; 5]) -> i32 {
        for i in 0..count as usize {
            let r = &rects[i];
            let t = hi16_at(r, 2);
            let u = hi16_at(r, 8) + t;
            let v = hi16_at(r, 4);
            let w = hi16_at(r, 4) + hi16_at(r, 6);
            let hit = if mode != 0 {
                x > t && x < u && y > v && y < w - 12
            } else {
                x > t - 1 && x < u && y > v - 15 && y < w + 10
            };
            if hit {
                return i as i32;
            }
        }
        -1
    }

    fn rects_482630() -> [[u8; 12]; 5] {
        let mut rects = [[0u8; 12]; 5];
        for i in 0..5 {
            rects[i][0..4].copy_from_slice(&R623HB_482630_RECT_D0[i].to_le_bytes());
            rects[i][4..8].copy_from_slice(&R623HB_482630_RECT_D1[i].to_le_bytes());
            rects[i][8..12].copy_from_slice(&R623HB_482630_RECT_D2[i].to_le_bytes());
        }
        rects
    }

    fn run_482630(v6: i32, count: i32, prev: i32) -> (i32, Vec<String>) {
        let mut log = Vec::new();
        let next;
        if v6 < 0 || v6 >= count {
            next = -1;
        } else {
            if prev != v6 {
                log.push("42e0f0(eax=36,edx=127)".to_string());
            }
            next = v6;
        }
        log.push("4801d0(eax=0x726c50)".to_string());
        log.push("480bb0(eax=1,edx=0x72b6a4)".to_string());
        log.push("481450(eax=0x726c50)".to_string());
        log.push("481530(eax=0x726c50)".to_string());
        log.push(format!("480c70(eax=0x726c50,edx={next})"));
        (next, log)
    }

    #[test]
    fn r623hb_482630_resolves_hover_index_and_runs_render_pipeline() {
        assert_eq!(R623HB_482630_STATE_5B761C, [-1; 7]);
        assert_eq!(R623HB_482630_PREV, [0; 7]);
        assert_eq!(R623HB_482630_COUNT, [5; 7]);
        assert_eq!(R623HB_482630_726C20, 1);
        assert_eq!(R623HB_482630_726C24, 0x0072_B6A4);
        assert_eq!(
            R623HB_482630_SLIDER_BITS,
            [0x42FF_0000, 0x4361_0000, 0x43B0_4000, 0x43CF_8000]
        );
        assert_eq!(R623HB_482630_726C50_TAIL, [1, 2, 3, 4]);
        let rects = rects_482630();
        let got: Vec<i32> = (0..7)
            .map(|i| {
                hover_481880(
                    R623HB_482630_MODE[i],
                    R623HB_482630_X[i],
                    R623HB_482630_Y[i],
                    R623HB_482630_COUNT[i],
                    &rects,
                )
            })
            .collect();
        assert_eq!(got, R623HB_482630_HOVER);

        let code = R623HB_CODE[8];
        assert_eq!(
            find(
                code,
                &[0xC7, 0x05, 0x1C, 0x76, 0x5B, 0x00, 0xFF, 0xFF, 0xFF, 0xFF]
            ),
            Some(0x0D)
        );
        assert_eq!(
            find(
                code,
                &[0xC7, 0x05, 0x14, 0x76, 0x5B, 0x00, 0xFF, 0xFF, 0xFF, 0xFF]
            ),
            Some(0x53)
        );
        assert_eq!(find(code, &[0xBA, 0x7F, 0x00, 0x00, 0x00]), Some(0x3A));
        assert_eq!(find(code, &[0xB8, 0x24, 0x00, 0x00, 0x00]), Some(0x3F));
        assert_eq!(
            find(code, &[0x3B, 0x05, 0xF0, 0x6C, 0x72, 0x00]),
            Some(0x28)
        );
        assert_eq!(occurrences(code, &[0xB8, 0x50, 0x6C, 0x72, 0x00]), 4);
        assert_eq!(find(code, &[0xBB, 0x50, 0x6C, 0x72, 0x00]), Some(0x62));
        assert_eq!(
            find(code, &[0x8B, 0x15, 0x24, 0x6C, 0x72, 0x00]),
            Some(0x6C)
        );
        assert_eq!(find(code, &[0xA1, 0x20, 0x6C, 0x72, 0x00]), Some(0x72));
        assert_eq!(
            find(code, &[0x8B, 0x15, 0x14, 0x76, 0x5B, 0x00]),
            Some(0x95)
        );

        let (next, log) = run_482630(-1, 5, 0);
        assert_eq!(next, -1);
        assert_eq!(log.len(), 5);
        assert_eq!(log.last().unwrap(), "480c70(eax=0x726c50,edx=-1)");

        let (next, log) = run_482630(0, 5, 0);
        assert_eq!(next, 0);
        assert_eq!(log.len(), 5);
        assert!(!log.iter().any(|s| s.starts_with("42e0f0")));

        let (next, log) = run_482630(3, 5, 0);
        assert_eq!(next, 3);
        assert_eq!(log[0], "42e0f0(eax=36,edx=127)");

        assert_eq!(run_482630(5, 5, 0).0, -1);
        assert_eq!(run_482630(-2, 5, 0).0, -1);
    }

    /* ---------------- sub_4E7AD0 (0x004E7AD0, 169 B) ---------------- */

    fn run_4e7ad0(w: u32, h: u32, v: &mut [[f32; 2]; 4]) -> [f32; 2] {
        let sx = (w as i32) as f32 * f32::from_bits(R623HB_4E7AD0_INV640);
        let sy = (h as i32) as f32 * f32::from_bits(R623HB_4E7AD0_INV480);
        for p in v.iter_mut() {
            p[0] *= sx;
            p[1] *= sy;
        }
        v[3]
    }

    #[test]
    fn r623hb_4e7ad0_scales_four_vectors_by_screen_resolution() {
        assert_eq!(R623HB_4E7AD0_INV640, 0x3ACC_CCCD);
        assert_eq!(R623HB_4E7AD0_INV480, 0x3B08_8889);
        assert_eq!(
            R623HB_4E7AD0_DIMS,
            [
                [3840, 2160],
                [3840, 2160],
                [3840, 2160],
                [3840, 2160],
                [3840, 2160],
                [640, 480],
                [3840, 2160]
            ]
        );
        assert_eq!(
            (3840.0f32 * f32::from_bits(0x3ACC_CCCD)).to_bits(),
            6.0f32.to_bits()
        );
        assert_eq!(
            (2160.0f32 * f32::from_bits(0x3B08_8889)).to_bits(),
            4.5f32.to_bits()
        );
        assert_eq!(
            (640.0f32 * f32::from_bits(0x3ACC_CCCD)).to_bits(),
            1.0f32.to_bits()
        );
        assert_eq!(
            (480.0f32 * f32::from_bits(0x3B08_8889)).to_bits(),
            1.0f32.to_bits()
        );

        let code = R623HB_CODE[9];
        assert_eq!(find(code, &[0xB8, 0x90, 0x3A, 0x85, 0x00]), Some(0x1F));
        assert_eq!(
            find(code, &[0xD8, 0x0D, 0xC6, 0xA0, 0x59, 0x00]),
            Some(0x32)
        );
        assert_eq!(
            find(code, &[0xD8, 0x0D, 0xCA, 0xA0, 0x59, 0x00]),
            Some(0x44)
        );
        assert_eq!(occurrences(code, &[0xDB, 0x45, 0xFC]), 2);
        assert_eq!(occurrences(code, &[0x8B, 0x45, 0xF8]), 1);
        assert_eq!(occurrences(code, &[0xD8, 0x4D, 0xE4]), 4);
        assert_eq!(occurrences(code, &[0xD8, 0x4D, 0xE8]), 4);

        let mut v = [[100.0f32, -50.5], [0.125, 33.0], [-1.0, 2.0], [3.0, -4.0]];
        let a3 = run_4e7ad0(3840, 2160, &mut v);
        assert_eq!(v[0], [600.0, -227.25]);
        assert_eq!(v[1], [0.75, 148.5]);
        assert_eq!(v[2], [-6.0, 9.0]);
        assert_eq!(v[3], [18.0, -18.0]);
        assert_eq!(a3, [18.0, -18.0]);

        let mut v1 = [[100.0f32, -50.5], [0.125, 33.0], [-1.0, 2.0], [3.0, -4.0]];
        assert_eq!(run_4e7ad0(640, 480, &mut v1), [3.0, -4.0]);
        assert_eq!(v1[0], [100.0, -50.5]);
    }

    /* ---------------- sub_510350 (0x00510350, 169 B) ---------------- */

    #[derive(Clone, Copy, Default)]
    struct Set510350 {
        g3c: u32,
        g40: u32,
        g44: u32,
        g48: u32,
        g4c: u32,
        g50: u32,
        g54: u32,
        g58: u32,
        g5c: u32,
        g6c: u32,
        g70: u32,
    }

    fn run_510350(s: &Set510350, a1: u32) -> (u32, Vec<u8>) {
        let mut out = vec![0u8; 0x38];
        out[0x28..0x2C].copy_from_slice(&s.g70.to_le_bytes());
        out[0x24] = s.g6c as u8;
        out[0x34..0x38].copy_from_slice(&s.g48.to_le_bytes());
        out[0x30..0x34].copy_from_slice(&s.g3c.to_le_bytes());
        out[0x2C..0x30].copy_from_slice(&s.g54.to_le_bytes());
        let den = s.g40.wrapping_add(s.g4c).wrapping_add(s.g58);
        let num = s.g44.wrapping_add(s.g50).wrapping_add(s.g5c);
        if den != 0 {
            let q = 100u32.wrapping_mul(num) / den;
            out[0x25] = q as u8;
            (q, out)
        } else {
            out[0x25] = 0x64;
            (a1, out)
        }
    }

    #[test]
    fn r623hb_510350_copies_settings_and_computes_percent_or_100() {
        assert_eq!(R623HB_510350_GLOBALS, [0; 11]);
        assert_eq!(R623HB_510350_RATIO_FALLBACK, 0x64);
        let code = R623HB_CODE[10];
        assert_eq!(find(code, &[0xA1, 0x70, 0x2E, 0x85, 0x00]), Some(0x0B));
        assert_eq!(find(code, &[0xA0, 0x6C, 0x2E, 0x85, 0x00]), Some(0x16));
        assert_eq!(
            find(code, &[0x8B, 0x15, 0x48, 0x2E, 0x85, 0x00]),
            Some(0x21)
        );
        assert_eq!(
            find(code, &[0x8B, 0x15, 0x3C, 0x2E, 0x85, 0x00]),
            Some(0x2D)
        );
        assert_eq!(find(code, &[0xA1, 0x54, 0x2E, 0x85, 0x00]), Some(0x39));
        assert_eq!(find(code, &[0xA1, 0x4C, 0x2E, 0x85, 0x00]), Some(0x44));
        assert_eq!(
            find(code, &[0x03, 0x05, 0x40, 0x2E, 0x85, 0x00]),
            Some(0x49)
        );
        assert_eq!(
            find(code, &[0x8B, 0x15, 0x58, 0x2E, 0x85, 0x00]),
            Some(0x4F)
        );
        assert_eq!(find(code, &[0xA1, 0x50, 0x2E, 0x85, 0x00]), Some(0x5A));
        assert_eq!(
            find(code, &[0x8B, 0x0D, 0x44, 0x2E, 0x85, 0x00]),
            Some(0x5F)
        );
        assert_eq!(
            find(code, &[0x8B, 0x15, 0x5C, 0x2E, 0x85, 0x00]),
            Some(0x65)
        );
        assert_eq!(find(code, &[0x83, 0x7D, 0xF8, 0x00]), Some(0x72));
        assert_eq!(find(code, &[0xC6, 0x40, 0x25, 0x64]), Some(0x7B));
        assert_eq!(find(code, &[0xF7, 0x7D, 0xF8]), Some(0x9A));
        assert_eq!(find(code, &[0x88, 0x42, 0x25]), Some(0xA0));

        // All eleven globals are zero in 7/7 dumps -> fallback branch.
        let (ret, out) = run_510350(&Set510350::default(), 0xDEAD_BEEF);
        assert_eq!(ret, 0xDEAD_BEEF);
        assert_eq!(out[0x25], 100);
        assert!(out[..0x25].iter().all(|&b| b == 0));
        assert!(out[0x26..].iter().all(|&b| b == 0));

        let s = Set510350 {
            g3c: 0xAABB_CCDD,
            g40: 2,
            g44: 5,
            g48: 0x1122_3344,
            g4c: 3,
            g50: 6,
            g54: 0x5566_7788,
            g58: 5,
            g5c: 9,
            g6c: 0x1234,
            g70: 0xCAFE_BABE,
        };
        let (ret, out) = run_510350(&s, 0xDEAD_BEEF);
        assert_eq!(ret, 200);
        assert_eq!(out[0x24], 0x34);
        assert_eq!(out[0x25], 200);
        assert_eq!(&out[0x28..0x2C], &0xCAFE_BABE_u32.to_le_bytes());
        assert_eq!(&out[0x2C..0x30], &0x5566_7788_u32.to_le_bytes());
        assert_eq!(&out[0x30..0x34], &0xAABB_CCDD_u32.to_le_bytes());
        assert_eq!(&out[0x34..0x38], &0x1122_3344_u32.to_le_bytes());
    }

    /* ---------------- sub_54A8B8 (0x0054A8B8, 169 B) ---------------- */

    fn run_54a8b8(
        a1: i32,
        gate: u8,
        check: i32,
        tops: &[i8; 32],
        desc: &mut [u32; 12],
        flags: &mut [u8; 36],
        counts: &[u16; 4],
        log: &mut Vec<String>,
    ) -> i32 {
        if gate == 0 {
            return -10;
        }
        if a1 == -1 {
            for i in 0..64 {
                log.push(format!("54a8b8(eax={i},edx=0)"));
            }
            return 0;
        }
        if check != 0 {
            return -8;
        }
        let ai = a1 as usize;
        for i in 0..32 {
            if tops[i] as i32 == a1 {
                log.push(format!("54b010(rec={i})"));
            }
        }
        log.push(format!("54a860(eax={a1},edx={})", counts[ai]));
        desc[3 * ai] = 0;
        flags[12 * ai] = 0;
        0
    }

    #[test]
    fn r623hb_54a8b8_clears_matching_records_and_descriptor() {
        assert_eq!(R623HB_54A8B8_GATE, [1; 7]);
        assert_eq!(
            R623HB_54A8B8_PTR0,
            [
                0x0634_EA28,
                0x039C_69C8,
                0x03A7_6D58,
                0x039D_EA28,
                0x039C_5490,
                0x0687_14C8,
                0x0394_69C8
            ]
        );
        assert_eq!(R623HB_54A8B8_COUNT0, [84, 84, 84, 84, 84, 38, 84]);
        assert_eq!(R623HB_54A8B8_COUNTS_1_3, [4, 128, 4]);
        assert_eq!(
            R623HB_54A8B8_MATCH_COUNTS,
            [
                [15, 18, 18, 15, 16, 31, 21],
                [4, 4, 4, 4, 4, 4, 4],
                [2, 1, 1, 2, 2, 0, 1],
                [4, 3, 3, 4, 4, 0, 3]
            ]
        );
        assert_eq!(R623HB_54A8B8_FLAG_STEP, 12);
        let code = R623HB_CODE[11];
        assert_eq!(
            find(code, &[0x80, 0x3D, 0x70, 0xF3, 0x9E, 0x00, 0x00]),
            Some(0x04)
        );
        assert_eq!(find(code, &[0x83, 0xFB, 0xFF]), Some(0x0D));
        assert_eq!(find(code, &[0x83, 0xF9, 0x40]), Some(0x20));
        assert_eq!(find(code, &[0xB8, 0xF6, 0xFF, 0xFF, 0xFF]), Some(0x2A));
        assert_eq!(find(code, &[0xB8, 0xF8, 0xFF, 0xFF, 0xFF]), Some(0xA1));
        assert_eq!(
            find(code, &[0x8B, 0x34, 0x85, 0x38, 0x00, 0x9F, 0x00]),
            Some(0x54)
        );
        assert_eq!(find(code, &[0x8B, 0x41, 0x07]), Some(0x5B));
        assert_eq!(find(code, &[0xC1, 0xF8, 0x18]), Some(0x5E));
        assert_eq!(find(code, &[0x83, 0xC1, 0x64]), Some(0x6C));
        assert_eq!(find(code, &[0x66, 0x8B, 0x56, 0x06]), Some(0x77));
        assert_eq!(
            find(code, &[0x89, 0x14, 0x85, 0x38, 0x00, 0x9F, 0x00]),
            Some(0x8B)
        );
        assert_eq!(
            find(code, &[0x88, 0x14, 0x85, 0x40, 0x00, 0x9F, 0x00]),
            Some(0x94)
        );

        let mut tops = [-1i8; 32];
        tops[2] = 0;
        tops[5] = 0;
        tops[17] = 0;
        let mut desc = [0x1111_1111u32; 12];
        desc[3] = 0x2222_2222;
        let mut flags = [0xAAu8; 36];
        let mut log = Vec::new();
        let r = run_54a8b8(
            0,
            1,
            0,
            &tops,
            &mut desc,
            &mut flags,
            &[84, 4, 128, 4],
            &mut log,
        );
        assert_eq!(r, 0);
        assert_eq!(
            log,
            vec![
                "54b010(rec=2)",
                "54b010(rec=5)",
                "54b010(rec=17)",
                "54a860(eax=0,edx=84)"
            ]
        );
        assert_eq!(desc[0], 0);
        assert_eq!(desc[1], 0x1111_1111);
        assert_eq!(desc[3], 0x2222_2222);
        assert_eq!(flags[0], 0);
        assert_eq!(flags[1], 0xAA);

        assert_eq!(
            run_54a8b8(
                0,
                0,
                0,
                &tops,
                &mut desc,
                &mut flags,
                &[84, 4, 128, 4],
                &mut Vec::new()
            ),
            -10
        );
        assert_eq!(
            run_54a8b8(
                0,
                1,
                1,
                &tops,
                &mut desc,
                &mut flags,
                &[84, 4, 128, 4],
                &mut Vec::new()
            ),
            -8
        );
        let mut log = Vec::new();
        assert_eq!(
            run_54a8b8(
                -1,
                1,
                0,
                &tops,
                &mut desc,
                &mut flags,
                &[84, 4, 128, 4],
                &mut log
            ),
            0
        );
        assert_eq!(log.len(), 64);
        assert_eq!(log[0], "54a8b8(eax=0,edx=0)");
        assert_eq!(log[63], "54a8b8(eax=63,edx=0)");
    }

    /* ---------------- sub_55F580 (0x0055F580, 169 B) ---------------- */

    fn run_55f580(a1: Option<&mut [u16; 26]>, a2: bool, backend: i32) -> (i32, Vec<String>) {
        let mut log = Vec::new();
        let v3: u32 = if a2 { 0x005C_7A14 } else { 0x005C_79F8 };
        let present = a1.is_some();
        if let Some(w) = a1 {
            if w[23] == 0 {
                w[23] = (0x80i32 / 16) as u16;
            }
            if w[24] == 0 {
                w[24] = (0x80i32 / 10) as u16;
            }
            if w[25] == 0 {
                w[25] = (0x80i32 / 10) as u16;
            }
            w[22] = 3;
        }
        log.push(format!(
            "557390(a1_present={present},v3=0x{v3:08x},ebx=0x005c5ef8,a2={a2})"
        ));
        (backend, log)
    }

    #[test]
    fn r623hb_55f580_fills_audio_defaults_and_returns_backend_result() {
        assert_eq!(R623HB_55F580_CLOCK, [0x80; 7]);
        assert_eq!(
            R623HB_55F580_TABLE_OFF,
            [
                5,
                0x0057_6870,
                0x0057_6A50,
                0x0057_6AA0,
                0x0057_6AD0,
                0x0057_6B30,
                1,
                0
            ]
        );
        assert_eq!(
            R623HB_55F580_TABLE_ON,
            [
                0,
                0x0057_7360,
                0x0057_76B0,
                0x0057_7770,
                0x0057_77B0,
                0x0057_7840,
                0x0057_7BE0,
                0x0057_7BE0
            ]
        );
        assert_eq!(
            R623HB_55F580_TABLE_IFACE,
            [
                0x0055_F430,
                0x0055_F4C0,
                0x0055_F4E0,
                0x0055_F510,
                0x0055_F520,
                0x0055_F530,
                0x0055_F560,
                0
            ]
        );
        let code = R623HB_CODE[12];
        assert_eq!(occurrences(code, &[0x8B, 0x3D, 0x7C, 0x39, 0x5C, 0x00]), 2);
        assert_eq!(find(code, &[0xF6, 0xC3, 0xFF]), Some(0x11));
        assert_eq!(find(code, &[0xBD, 0xF8, 0x79, 0x5C, 0x00]), Some(0x1A));
        assert_eq!(find(code, &[0xBD, 0x14, 0x7A, 0x5C, 0x00]), Some(0x9F));
        assert_eq!(find(code, &[0x66, 0x83, 0x7E, 0x2E, 0x00]), Some(0x23));
        assert_eq!(find(code, &[0x66, 0x83, 0x7E, 0x30, 0x00]), Some(0x3D));
        assert_eq!(find(code, &[0x66, 0x83, 0x7E, 0x32, 0x00]), Some(0x59));
        assert_eq!(
            find(code, &[0x66, 0xC7, 0x46, 0x2C, 0x03, 0x00]),
            Some(0x76)
        );
        assert_eq!(find(code, &[0xBB, 0xF8, 0x5E, 0x5C, 0x00]), Some(0x81));
        assert_eq!(
            find(code, &[0x89, 0x3D, 0x7C, 0x39, 0x5C, 0x00]),
            Some(0x86)
        );
        assert_eq!(find(code, &[0xC1, 0xF8, 0x04]), Some(0x36));

        let mut w = [0u16; 26];
        let (ret, log) = run_55f580(Some(&mut w), false, 9);
        assert_eq!(ret, 9);
        assert_eq!(w[22], 3);
        assert_eq!(w[23], 8);
        assert_eq!(w[24], 12);
        assert_eq!(w[25], 12);
        assert_eq!(
            log,
            vec!["557390(a1_present=true,v3=0x005c79f8,ebx=0x005c5ef8,a2=false)"]
        );

        let mut w2 = [0u16; 26];
        w2[22] = 7;
        w2[23] = 1;
        w2[24] = 2;
        w2[25] = 3;
        let (_, log) = run_55f580(Some(&mut w2), true, 0);
        assert_eq!(&w2[22..26], &[3, 1, 2, 3]);
        assert_eq!(
            log,
            vec!["557390(a1_present=true,v3=0x005c7a14,ebx=0x005c5ef8,a2=true)"]
        );

        let (ret, log) = run_55f580(None, false, 5);
        assert_eq!(ret, 5);
        assert_eq!(
            log,
            vec!["557390(a1_present=false,v3=0x005c79f8,ebx=0x005c5ef8,a2=false)"]
        );
    }

    /* ---------------- sub_565E18 (0x00565E18, 169 B) ---------------- */

    fn run_565e18(
        gate: u8,
        slots: &mut [u32; 32],
        header: &mut [u32; 11],
        a1: u32,
        a2: u32,
        a3: u32,
        a4: u32,
    ) -> (i32, Vec<String>) {
        let mut log = Vec::new();
        if gate == 0 {
            return (-10, log);
        }
        let mut idx = 0usize;
        while idx < 32 && slots[idx] != 0 {
            idx += 1;
        }
        if idx >= 32 {
            return (-9, log);
        }
        log.push(format!("57c5f0(eax={idx},edx=0x{a1:x})->0"));
        log.push(format!("57c5f0(eax=0,edx=0x{a1:x})->0"));
        log.push("57c5f0(eax=0,edx=0)->0".to_string());
        let base = a1; // the dumped 0x57C5F0 stub returns 0 in eax and never touches edx
        slots[idx] = base;
        let count = (a2.wrapping_sub(52) / 12) as u16;
        header[0] = 0xFFFF_FFFF;
        header[2] = (header[2] & 0xFFFF_0000) | count as u32;
        header[6] = a1;
        header[7] = a4;
        header[8] = a3;
        (idx as i32, log)
    }

    #[test]
    fn r623hb_565e18_allocates_slot_index_and_writes_44_byte_header() {
        assert_eq!(R623HB_565E18_GATE, [1; 7]);
        assert_eq!(
            R623HB_565E18_SLOT0,
            [
                0x0536_EB20,
                0x029D_EB20,
                0x02A8_EB20,
                0x029F_EB20,
                0x029D_EB20,
                0x029D_EB20,
                0x0295_EB20
            ]
        );
        assert_eq!(R623HB_565E18_ZERO_TAIL, [0; 31]);
        assert_eq!(R623HB_565E18_SLOT0_WORD8, [300; 7]);
        assert_eq!(R623HB_565E18_SLOT0_F18, R623HB_565E18_SLOT0);
        assert_eq!(R623HB_565E18_SLOT0_F1C, [0x0054_9D64; 7]);
        assert_eq!(R623HB_565E18_SLOT0_F20, [0x0054_9D80; 7]);
        assert_eq!(R623HB_565E18_STUB, [0x31, 0xC0, 0xC3]);

        let code = R623HB_CODE[13];
        assert_eq!(
            find(code, &[0x80, 0x3D, 0x70, 0xF3, 0x9E, 0x00, 0x00]),
            Some(0x10)
        );
        assert_eq!(
            find(code, &[0x8B, 0x15, 0x30, 0x12, 0xA1, 0x00]),
            Some(0x19)
        );
        assert_eq!(
            find(code, &[0x81, 0xF9, 0x80, 0x00, 0x00, 0x00]),
            Some(0x2B)
        );
        assert_eq!(find(code, &[0xB8, 0xF6, 0xFF, 0xFF, 0xFF]), Some(0x55));
        assert_eq!(find(code, &[0xB8, 0xF7, 0xFF, 0xFF, 0xFF]), Some(0x5C));
        assert_eq!(find(code, &[0xB8, 0xFA, 0xFF, 0xFF, 0xFF]), Some(0x49));
        assert_eq!(find(code, &[0xB9, 0x0C, 0x00, 0x00, 0x00]), Some(0x7C));
        assert_eq!(find(code, &[0x8D, 0x47, 0xCC]), Some(0x81));
        assert_eq!(find(code, &[0xF7, 0xF1]), Some(0x84));
        assert_eq!(find(code, &[0x66, 0x89, 0x46, 0x08]), Some(0x86));
        assert_eq!(find(code, &[0x89, 0x6E, 0x20]), Some(0x8D));
        assert_eq!(find(code, &[0x89, 0x46, 0x18]), Some(0x90));
        assert_eq!(find(code, &[0x89, 0x46, 0x1C]), Some(0x97));
        assert_eq!(
            find(code, &[0xC7, 0x06, 0xFF, 0xFF, 0xFF, 0xFF]),
            Some(0x9A)
        );
        assert_eq!(
            find(code, &[0x89, 0xB1, 0x30, 0x12, 0xA1, 0x00]),
            Some(0x76)
        );

        // 7/7 dumps: slot 0 occupied, slots 1..31 zero -> index 1.
        let mut slots = [0u32; 32];
        slots[0] = R623HB_565E18_SLOT0[0];
        let mut header = [0x5555_5555u32; 11];
        let (idx, log) = run_565e18(
            1,
            &mut slots,
            &mut header,
            0x1000,
            172,
            0xAAAA_0003,
            0xBBBB_0004,
        );
        assert_eq!(idx, 1);
        assert_eq!(slots[1], 0x1000);
        assert_eq!(log.len(), 3);
        assert_eq!(header[0], 0xFFFF_FFFF);
        assert_eq!(header[2] & 0xFFFF, 10);
        assert_eq!(header[2] >> 16, 0x5555);
        assert_eq!(header[6], 0x1000);
        assert_eq!(header[7], 0xBBBB_0004);
        assert_eq!(header[8], 0xAAAA_0003);
        assert_eq!(header[1], 0x5555_5555);

        // all-zero table -> slot 0; full table -> -9; gate 0 -> -10.
        let mut empty = [0u32; 32];
        let mut h = [0u32; 11];
        assert_eq!(run_565e18(1, &mut empty, &mut h, 0x40, 52, 1, 2).0, 0);
        assert_eq!(empty[0], 0x40);
        assert_eq!(h[2] & 0xFFFF, 0);
        let mut full = [7u32; 32];
        assert_eq!(run_565e18(1, &mut full, &mut h, 0x40, 0, 1, 2).0, -9);
        let mut s = [0u32; 32];
        assert_eq!(run_565e18(0, &mut s, &mut h, 0x40, 0, 1, 2).0, -10);
        assert!(s.iter().all(|&v| v == 0));

        // u16 truncation of the unsigned (a2-52)/12 quotient.
        let mut s2 = [0u32; 32];
        let mut h2 = [0u32; 11];
        run_565e18(1, &mut s2, &mut h2, 0x80, 52 + 12 * 70000, 1, 2);
        assert_eq!(h2[2] & 0xFFFF, 0x1170);
    }
}
