//! Round 622 Batch GX -- dump-numeric alignment of 14 T1 functions (149-154 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! The dump globals/tables/strings quoted in the tests were read through the same kit.

#![allow(dead_code)]

pub const R622GX_DUMPS: [&str; 7] = crate::common::DUMPS;

pub const R622GX_NAMES: [&str; 14] = [
    "sub_529E60",
    "sub_468580",
    "sub_471A10",
    "sub_542F50",
    "sub_56FBB0",
    "sub_460FC0",
    "sub_405630",
    "sub_453C90",
    "sub_4B8FC0",
    "sub_554F50",
    "sub_5660D8",
    "sub_49ABE0",
    "sub_4C2C00",
    "sub_407F30",
];

pub const R622GX_EAS: [u32; 14] = [
    0x00529E60, 0x00468580, 0x00471A10, 0x00542F50, 0x0056FBB0, 0x00460FC0, 0x00405630, 0x00453C90,
    0x004B8FC0, 0x00554F50, 0x005660D8, 0x0049ABE0, 0x004C2C00, 0x00407F30,
];

pub const R622GX_SIZES: [u16; 14] = [
    149, 150, 150, 150, 150, 151, 152, 152, 152, 152, 152, 153, 153, 154,
];

pub const R622GX_CODE_SHA256: [&str; 14] = [
    "4e550125d5db480c2eb7118fbf52080364633a287118d0c758d42a15615f6441",
    "4c00f3b75673e9a87f0b70c02d5b4c7e82242ac03bfa6acdf4c25cf0d7fab944",
    "d49a13f20548cd82bea0e8254b673375004d7748b735458e2cf5913915eb568a",
    "3f92930b04aecc5c8aa1fa407eabfbc202ea8ad57bce16fd7109398467dd10cf",
    "6fc8de2c86ec13b23af1ec6e998cfee35323879f9eaddf52351be64efa865a22",
    "297beaa6efe09fa132efa23508b4dc083b5c357243c78ea5b12bd36da98e046a",
    "391d277fb435474a9374dfd5e3b5e636140e1786f993a4ca7094344c4a9f10a2",
    "735ea45b0e4efc1140563973dcdb236ea4f1eb1b194129ca7832858ccdfe600b",
    "2d9eec338ac618c15f4fc9b818ea8c6cc23e4a55225fe7dc53f9ecd120f150ed",
    "37ae99fd0413144d40f4f8a0bb6f4437f41d388b1a89f58889251a9ede8a0582",
    "236261e61b28cc20f4905c1f0e06a98e5d173f039beec5c81b476f3a2face278",
    "07437faeb5a5f7d6950cdfcc37d7a8952aee986d9f0de7615138c7ad24d215cb",
    "3f6d0419e8f467096165f41874f1124425d2d7a93b81e8e2dd5a55a8fc3f25fa",
    "cb1a86aeb7e93b09725f6486d83bfa838f19cf3b48df768a2d066fbfc522aa7d",
];

pub const R622GX_CODE_FNV64: [u64; 14] = [
    0x5BD3BDDEF021B756,
    0xA35B06DF4959CF87,
    0x4B43F0BDE2500EFA,
    0xA94E9C7DFE610171,
    0x257B53B1556CF384,
    0xE4C851B1DEF702BE,
    0x80E5B795721D1092,
    0x8EFE601EF5D1242E,
    0x7A4A102075162413,
    0xB15DB46C058CD9FA,
    0x499C6911097B0365,
    0xD1056F857DEA7B2F,
    0x696DA5093636BEA3,
    0x27B3FF8A339B9256,
];

pub const R622GX_CODE: [&[u8]; 14] = [
    &[
        0x53, 0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF4,
        0xE8, 0x5C, 0x40, 0xF1, 0xFF, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xF4, 0x83, 0x3C, 0x85, 0x68,
        0x19, 0x66, 0x00, 0x01, 0x75, 0x07, 0x81, 0x65, 0xFC, 0x00, 0x00, 0x00, 0xFF, 0x8B, 0x55,
        0xF4, 0x8B, 0x45, 0xFC, 0x3B, 0x04, 0x95, 0xE4, 0xF5, 0x87, 0x00, 0x75, 0x0D, 0x8B, 0x45,
        0xF4, 0x83, 0x3C, 0x85, 0x70, 0x0F, 0x66, 0x00, 0x00, 0x74, 0x3A, 0x31, 0xFF, 0x89, 0x7D,
        0xF8, 0xEB, 0x06, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x81, 0x7D, 0xF8, 0x58, 0x02, 0x00,
        0x00, 0x7D, 0x24, 0x8B, 0x45, 0xF8, 0xC1, 0xE0, 0x07, 0x8B, 0x55, 0xF4, 0x30, 0xDB, 0x88,
        0x9C, 0x50, 0xE0, 0xF7, 0x87, 0x00, 0x8B, 0x45, 0xF8, 0xC1, 0xE0, 0x07, 0x8B, 0x55, 0xF4,
        0x88, 0x9C, 0x50, 0xE1, 0xF7, 0x87, 0x00, 0xEB, 0xCD, 0x8B, 0x55, 0xF4, 0x8B, 0x45, 0xFC,
        0x89, 0x04, 0x95, 0xE4, 0xF5, 0x87, 0x00, 0x89, 0xEC, 0x5D, 0x5F, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00,
        0x0F, 0x8C, 0x7B, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0x3B, 0x05, 0x44, 0x4A, 0x68, 0x00,
        0x7D, 0x70, 0x8B, 0x55, 0xF8, 0x8D, 0x04, 0xD5, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1,
        0xE0, 0x02, 0x29, 0xD0, 0xC1, 0xE0, 0x03, 0x05, 0x54, 0x4A, 0x68, 0x00, 0x83, 0xC0, 0x26,
        0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x50, 0x02, 0xC1, 0xFA, 0x10, 0x89, 0xD0, 0xC1,
        0xFA, 0x1F, 0x2B, 0xC2, 0xD1, 0xF8, 0x8B, 0x55, 0xFC, 0x8B, 0x12, 0xC1, 0xFA, 0x10, 0x01,
        0xC2, 0x89, 0x15, 0x30, 0x1B, 0x82, 0x00, 0x8B, 0x45, 0xFC, 0x8B, 0x50, 0x04, 0xC1, 0xFA,
        0x10, 0x89, 0xD0, 0xC1, 0xFA, 0x1F, 0x2B, 0xC2, 0xD1, 0xF8, 0x8B, 0x55, 0xFC, 0x0F, 0xBF,
        0x12, 0x01, 0xC2, 0x89, 0x15, 0x34, 0x1B, 0x82, 0x00, 0x89, 0xD3, 0x31, 0xC0, 0x8B, 0x15,
        0x30, 0x1B, 0x82, 0x00, 0xE8, 0x00, 0x41, 0x08, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x30, 0x01, 0x00, 0x00, 0x81, 0xED,
        0xAE, 0x01, 0x00, 0x00, 0x89, 0x85, 0xAA, 0x01, 0x00, 0x00, 0xB8, 0x01, 0x00, 0x00, 0x00,
        0x8D, 0x7D, 0x7E, 0xE8, 0x9A, 0xAF, 0x08, 0x00, 0x89, 0xC6, 0x57, 0x8A, 0x06, 0x88, 0x07,
        0x3C, 0x00, 0x74, 0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02, 0x88, 0x47, 0x01, 0x83, 0xC7,
        0x02, 0x3C, 0x00, 0x75, 0xE8, 0x5F, 0x8D, 0x45, 0x7E, 0xBE, 0x9E, 0x44, 0x59, 0x00, 0x8D,
        0x7D, 0x7E, 0xE8, 0xDE, 0xEA, 0x02, 0x00, 0x57, 0x2B, 0xC9, 0x49, 0xB0, 0x00, 0xF2, 0xAE,
        0x4F, 0x8A, 0x06, 0x88, 0x07, 0x3C, 0x00, 0x74, 0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02,
        0x88, 0x47, 0x01, 0x83, 0xC7, 0x02, 0x3C, 0x00, 0x75, 0xE8, 0x5F, 0x8D, 0x45, 0x7E, 0xE8,
        0xB4, 0xEA, 0x02, 0x00, 0x8B, 0x95, 0xAA, 0x01, 0x00, 0x00, 0x8D, 0x45, 0x7E, 0xE8, 0xB6,
        0xFE, 0xFF, 0xFF, 0x8D, 0xA5, 0xAE, 0x01, 0x00, 0x00, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x31, 0xD2, 0x89, 0x55,
        0xFC, 0x8B, 0x45, 0xF4, 0x8B, 0x0C, 0x85, 0x68, 0x19, 0x66, 0x00, 0x83, 0xF9, 0x01, 0x75,
        0x03, 0x89, 0x4D, 0xFC, 0x8B, 0x55, 0xF4, 0x8B, 0x45, 0xFC, 0x3B, 0x04, 0x95, 0x98, 0x1B,
        0x8B, 0x00, 0x75, 0x0D, 0x8B, 0x45, 0xF4, 0x83, 0x3C, 0x85, 0x70, 0x0F, 0x66, 0x00, 0x00,
        0x74, 0x45, 0x31, 0xC0, 0x89, 0x45, 0xF8, 0xEB, 0x06, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8,
        0x8B, 0x45, 0xF8, 0x3B, 0x05, 0xD4, 0x1B, 0x8B, 0x00, 0x7D, 0x2D, 0x8B, 0x55, 0xF4, 0x8D,
        0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1, 0xE0, 0x07, 0x89, 0xC1, 0xC1, 0xE1,
        0x04, 0x29, 0xC1, 0x8B, 0x55, 0xF8, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0,
        0x30, 0xD2, 0x88, 0x94, 0x81, 0x51, 0x1C, 0x8B, 0x00, 0xEB, 0xC2, 0x8B, 0x55, 0xF4, 0x8B,
        0x45, 0xFC, 0x89, 0x04, 0x95, 0x98, 0x1B, 0x8B, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x56, 0x57, 0x83, 0xEC, 0x14, 0x89, 0xC7, 0x89, 0xD6, 0x8D, 0x44, 0x24, 0x10,
        0x50, 0x8D, 0x44, 0x24, 0x04, 0x50, 0x6A, 0x00, 0xBA, 0x10, 0x00, 0x00, 0x00, 0x68, 0x1A,
        0x01, 0x00, 0x00, 0x8D, 0x5E, 0x28, 0x89, 0x54, 0x24, 0x20, 0x53, 0x8B, 0x4F, 0x1C, 0x51,
        0xE8, 0x8A, 0xEC, 0x01, 0x00, 0x89, 0x46, 0x24, 0x85, 0xC0, 0x7E, 0x3A, 0x83, 0x7F, 0x30,
        0x01, 0x75, 0x16, 0x80, 0x7F, 0x3C, 0x00, 0x74, 0x10, 0x89, 0xE2, 0x89, 0xF8, 0x8B, 0x4E,
        0x24, 0xE8, 0xFF, 0x82, 0xFE, 0xFF, 0x85, 0xC0, 0x75, 0x1E, 0x8B, 0x46, 0x1C, 0x80, 0x38,
        0x00, 0x74, 0x09, 0x8B, 0x44, 0x24, 0x10, 0x3B, 0x47, 0x34, 0x74, 0x17, 0x8B, 0x46, 0x1C,
        0xC6, 0x00, 0x00, 0xC7, 0x46, 0x24, 0x00, 0x00, 0x00, 0x00, 0x31, 0xC0, 0x83, 0xC4, 0x14,
        0x5F, 0x5E, 0x59, 0x5B, 0xC3, 0x89, 0xE2, 0x8D, 0x5E, 0x04, 0x89, 0xF8, 0xE8, 0x27, 0xFE,
        0xFF, 0xFF, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x83, 0xC4, 0x14, 0x5F, 0x5E, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x1C, 0x89, 0x45, 0xE4, 0x89, 0x55, 0xE8, 0x8D,
        0x45, 0xF8, 0x50, 0x8B, 0x45, 0xE8, 0x8D, 0x4D, 0xFC, 0xBA, 0x0C, 0x3B, 0x59, 0x00, 0x31,
        0xDB, 0xE8, 0xCC, 0xB0, 0x0E, 0x00, 0x8B, 0x45, 0xE8, 0x8B, 0x55, 0xFC, 0x01, 0xD0, 0x89,
        0x45, 0xF0, 0x8B, 0x55, 0xF8, 0xB8, 0x14, 0x3B, 0x59, 0x00, 0x31, 0xDB, 0xE8, 0x92, 0x49,
        0x0E, 0x00, 0x89, 0x45, 0xF4, 0x8B, 0x5D, 0xF8, 0x8B, 0x55, 0xF4, 0x8B, 0x45, 0xF0, 0xE8,
        0x51, 0x76, 0x0E, 0x00, 0x8B, 0x45, 0xF4, 0xE8, 0x69, 0xE2, 0x08, 0x00, 0x8D, 0x45, 0xF8,
        0x50, 0x8B, 0x45, 0xE8, 0x8D, 0x4D, 0xFC, 0xBA, 0x15, 0x3B, 0x59, 0x00, 0x31, 0xDB, 0xE8,
        0x83, 0xB0, 0x0E, 0x00, 0x8B, 0x45, 0xE8, 0x8B, 0x4D, 0xFC, 0x01, 0xC8, 0x89, 0x45, 0xEC,
        0x6A, 0x00, 0x8B, 0x5D, 0xE4, 0x6A, 0x01, 0x8B, 0x55, 0xEC, 0x6A, 0x00, 0x8B, 0x45, 0xF4,
        0x31, 0xC9, 0xE8, 0xD2, 0xE8, 0x08, 0x00, 0x8B, 0x45, 0xF4, 0x89, 0xEC, 0x5D, 0x59, 0x5B,
        0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0xBB, 0x0C, 0x00, 0x00, 0x00, 0xB8, 0x44,
        0xBC, 0x5C, 0x00, 0x31, 0xD2, 0xE8, 0xC7, 0x15, 0x14, 0x00, 0xBB, 0x38, 0x00, 0x00, 0x00,
        0xB8, 0x0C, 0xBC, 0x5C, 0x00, 0x31, 0xD2, 0xE8, 0xB6, 0x15, 0x14, 0x00, 0x31, 0xD2, 0x89,
        0x55, 0xFC, 0xEB, 0x06, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x3B, 0x05,
        0xD8, 0x1D, 0x68, 0x00, 0x7D, 0x50, 0x8B, 0x55, 0xFC, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00,
        0x00, 0x29, 0xD0, 0xBA, 0x44, 0xBC, 0x5C, 0x00, 0xC1, 0xE0, 0x02, 0x01, 0xC2, 0x8B, 0x45,
        0xFC, 0x8B, 0x04, 0x85, 0xD4, 0x1D, 0x68, 0x00, 0x89, 0x90, 0x98, 0x02, 0x00, 0x00, 0x8B,
        0x45, 0xFC, 0x8B, 0x04, 0x85, 0xD4, 0x1D, 0x68, 0x00, 0xC7, 0x80, 0x8C, 0x02, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0x8B, 0x04, 0x85, 0xD4, 0x1D, 0x68, 0x00, 0xC7,
        0x80, 0x90, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xEB, 0x9F, 0x89, 0xEC, 0x5D, 0x5A,
        0x5B, 0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x89, 0xC1, 0x85, 0xDB, 0x74, 0x15, 0x85, 0xD2, 0x75,
        0x07, 0x31, 0xC0, 0x5D, 0x5F, 0x5E, 0x59, 0xC3, 0xB8, 0xFF, 0xFF, 0xFF, 0xFF, 0x5D, 0x5F,
        0x5E, 0x59, 0xC3, 0x30, 0xE4, 0x88, 0x25, 0x20, 0xEC, 0x67, 0x00, 0x8B, 0x01, 0x8B, 0x18,
        0x81, 0xFB, 0x05, 0x00, 0x00, 0xC0, 0x75, 0x2C, 0x8B, 0x70, 0x18, 0x8B, 0x78, 0x14, 0x56,
        0x85, 0xFF, 0x74, 0x07, 0xB8, 0x78, 0x38, 0x59, 0x00, 0xEB, 0x05, 0xB8, 0x80, 0x38, 0x59,
        0x00, 0x50, 0x68, 0x88, 0x38, 0x59, 0x00, 0x68, 0x20, 0xEC, 0x67, 0x00, 0xE8, 0x94, 0x21,
        0x0F, 0x00, 0x83, 0xC4, 0x10, 0xEB, 0x1A, 0x89, 0xD8, 0xE8, 0x18, 0xFD, 0xFF, 0xFF, 0x50,
        0x68, 0xBC, 0x38, 0x59, 0x00, 0x68, 0x20, 0xEC, 0x67, 0x00, 0xE8, 0x78, 0x21, 0x0F, 0x00,
        0x83, 0xC4, 0x0C, 0x8B, 0x41, 0x04, 0xE8, 0x7D, 0xFE, 0xFF, 0xFF, 0x85, 0xD2, 0x75, 0x07,
        0x31, 0xC0, 0x5D, 0x5F, 0x5E, 0x59, 0xC3, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x5D, 0x5F, 0x5E,
        0x59, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x8B, 0x15, 0x84, 0x92, 0x72,
        0x00, 0x85, 0xD2, 0x0F, 0x85, 0x7B, 0x00, 0x00, 0x00, 0x89, 0x55, 0xF8, 0xEB, 0x06, 0x8B,
        0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x8B, 0x45, 0xF4, 0x8B, 0x50, 0x5C, 0xC1, 0xFA, 0x10, 0x8B,
        0x04, 0x55, 0x5E, 0x94, 0x5B, 0x00, 0xC1, 0xF8, 0x10, 0x3B, 0x45, 0xF8, 0x7E, 0x58, 0xC1,
        0xE2, 0x02, 0x8D, 0x04, 0xD5, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0x89, 0xC2, 0x8B, 0x45,
        0xF8, 0x8B, 0x84, 0x82, 0x20, 0x99, 0x5B, 0x00, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00,
        0x74, 0xC1, 0x8B, 0x45, 0xFC, 0x8B, 0x00, 0xE8, 0xAA, 0xB7, 0x07, 0x00, 0x8B, 0x55, 0xFC,
        0x66, 0x89, 0x42, 0x04, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x0C, 0xE8, 0x98, 0xB7, 0x07, 0x00,
        0x8B, 0x55, 0xFC, 0x66, 0x89, 0x42, 0x10, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x18, 0xE8, 0x86,
        0xB7, 0x07, 0x00, 0x8B, 0x55, 0xFC, 0x66, 0x89, 0x42, 0x1C, 0xEB, 0x8A, 0x89, 0xEC, 0x5D,
        0x5A, 0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0x55, 0x83, 0xEC, 0x08, 0x89, 0x5C, 0x24, 0x04, 0x89, 0xC1, 0x89, 0xD6,
        0x31, 0xFF, 0x85, 0xDB, 0x0F, 0x8E, 0x77, 0x00, 0x00, 0x00, 0x8B, 0x01, 0x8B, 0x19, 0xC1,
        0xE8, 0x10, 0xC1, 0xEB, 0x18, 0x25, 0xFF, 0x00, 0x00, 0x00, 0x0F, 0xAF, 0xC3, 0xBD, 0xFF,
        0x00, 0x00, 0x00, 0x31, 0xD2, 0x05, 0x80, 0x00, 0x00, 0x00, 0xF7, 0xF5, 0x89, 0xDA, 0xC1,
        0xE0, 0x10, 0xC1, 0xE2, 0x18, 0x09, 0xC2, 0x8B, 0x01, 0xC1, 0xE8, 0x08, 0x21, 0xE8, 0x0F,
        0xAF, 0xC3, 0x89, 0x14, 0x24, 0x31, 0xD2, 0x05, 0x80, 0x00, 0x00, 0x00, 0xF7, 0xF5, 0x8B,
        0x2C, 0x24, 0xC1, 0xE0, 0x08, 0x09, 0xC5, 0x8B, 0x01, 0x25, 0xFF, 0x00, 0x00, 0x00, 0x0F,
        0xAF, 0xC3, 0x31, 0xD2, 0xBB, 0xFF, 0x00, 0x00, 0x00, 0x05, 0x80, 0x00, 0x00, 0x00, 0xF7,
        0xF3, 0x83, 0xC1, 0x04, 0x83, 0xC6, 0x04, 0x47, 0x09, 0xC5, 0x8B, 0x5C, 0x24, 0x04, 0x89,
        0x6E, 0xFC, 0x39, 0xDF, 0x7C, 0x8C, 0x8D, 0x40, 0x00, 0x83, 0xC4, 0x08, 0x5D, 0x5F, 0x5E,
        0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x89, 0xD1, 0x80, 0x3D, 0x70, 0xF3, 0x9E, 0x00, 0x00, 0x75, 0x08, 0xB8, 0xF6,
        0xFF, 0xFF, 0xFF, 0x59, 0x5B, 0xC3, 0x8B, 0x14, 0x85, 0x30, 0x12, 0xA1, 0x00, 0xE8, 0x0B,
        0x58, 0xFE, 0xFF, 0x0F, 0xBF, 0x42, 0x08, 0x0F, 0xBF, 0x5A, 0x0E, 0x48, 0x39, 0xC3, 0x7D,
        0x5D, 0x0F, 0xBF, 0x42, 0x0A, 0x0F, 0xBF, 0x5A, 0x0E, 0x01, 0xD8, 0x0F, 0xBF, 0x5A, 0x08,
        0x39, 0xD8, 0x7C, 0x06, 0x0F, 0xBF, 0x5A, 0x08, 0x29, 0xD8, 0x89, 0xC3, 0xC1, 0xE0, 0x02,
        0x29, 0xD8, 0x8D, 0x1C, 0x85, 0x00, 0x00, 0x00, 0x00, 0x8D, 0x42, 0x28, 0x01, 0xD8, 0x8B,
        0x59, 0x04, 0x89, 0x58, 0x04, 0x8B, 0x59, 0x0C, 0x89, 0x58, 0x08, 0x8B, 0x5A, 0x04, 0x89,
        0x18, 0x66, 0x8B, 0x42, 0x0E, 0x66, 0xFF, 0x42, 0x0E, 0x8B, 0x41, 0x04, 0x01, 0x42, 0x10,
        0x8B, 0x4A, 0x04, 0x8B, 0x42, 0x04, 0xFF, 0x42, 0x04, 0xE8, 0xBE, 0x57, 0xFE, 0xFF, 0x89,
        0xC8, 0x59, 0x5B, 0xC3, 0xE8, 0xB4, 0x57, 0xFE, 0xFF, 0xB8, 0xF3, 0xFF, 0xFF, 0xFF, 0x59,
        0x5B, 0xC3,
    ],
    &[
        0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0xB8, 0x04, 0x00, 0x00, 0x00,
        0xE8, 0x4C, 0xFD, 0xFF, 0xFF, 0xA1, 0xE8, 0xB3, 0x72, 0x00, 0x8B, 0x10, 0x83, 0xFA, 0x0A,
        0x75, 0x1C, 0xB8, 0x09, 0x00, 0x00, 0x00, 0xE8, 0x46, 0xFE, 0xFF, 0xFF, 0x89, 0x45, 0xF8,
        0xB9, 0xC9, 0x00, 0x00, 0x00, 0x8B, 0x7D, 0xF8, 0x8D, 0x75, 0x18, 0xF3, 0xA5, 0xEB, 0x1D,
        0x69, 0xCA, 0x24, 0x03, 0x00, 0x00, 0x8D, 0x50, 0x04, 0x01, 0xCA, 0x89, 0x55, 0xF8, 0xB9,
        0xC9, 0x00, 0x00, 0x00, 0x8B, 0x7D, 0xF8, 0x8D, 0x75, 0x18, 0xF3, 0xA5, 0xFF, 0x00, 0xB8,
        0x04, 0x00, 0x00, 0x00, 0x31, 0xFF, 0xE8, 0xFB, 0xFC, 0xFF, 0xFF, 0x89, 0x7D, 0xFC, 0x83,
        0x7D, 0xFC, 0x0A, 0x7D, 0x21, 0x8B, 0x45, 0xFC, 0xE8, 0xFA, 0xFD, 0xFF, 0xFF, 0x89, 0x45,
        0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x74, 0x10, 0x8B, 0x45, 0xFC, 0x8B, 0x55, 0xF8, 0x89, 0x02,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0xEB, 0xD9, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59,
        0xC2, 0x24, 0x03,
    ],
    &[
        0x51, 0x52, 0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0xE8, 0xB2, 0xFB, 0xFF, 0xFF, 0xB9,
        0x01, 0x00, 0x00, 0x00, 0x31, 0xD2, 0xA1, 0xF4, 0x4B, 0x7C, 0x00, 0x89, 0x15, 0xE4, 0x4B,
        0x7C, 0x00, 0x89, 0x0D, 0x84, 0xDA, 0x8A, 0x00, 0x39, 0xC8, 0x72, 0x2E, 0x76, 0x07, 0x83,
        0xF8, 0x02, 0x74, 0x1E, 0xEB, 0x25, 0x83, 0x3D, 0x9C, 0x4C, 0x7C, 0x00, 0x00, 0x75, 0x07,
        0xB8, 0x02, 0x00, 0x00, 0x00, 0xEB, 0x05, 0xB8, 0x03, 0x00, 0x00, 0x00, 0xE8, 0x33, 0x38,
        0x06, 0x00, 0xEB, 0x13, 0x89, 0xC8, 0xE8, 0x2A, 0x38, 0x06, 0x00, 0xEB, 0x0A, 0xB8, 0x04,
        0x00, 0x00, 0x00, 0xE8, 0x1E, 0x38, 0x06, 0x00, 0x31, 0xC0, 0xE8, 0x17, 0x38, 0x06, 0x00,
        0x31, 0xD2, 0xB8, 0xAC, 0x8C, 0x59, 0x00, 0xE8, 0x3B, 0xFB, 0xFC, 0xFF, 0x89, 0x45, 0xFC,
        0xE8, 0xE3, 0x39, 0x06, 0x00, 0x31, 0xF6, 0xE8, 0x4C, 0x51, 0xFD, 0xFF, 0x89, 0x35, 0x84,
        0xDA, 0x8A, 0x00, 0xE8, 0x91, 0xFB, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5E,
        0x5A, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x8B, 0x1D, 0xBC, 0x9D, 0x68,
        0x00, 0x89, 0x45, 0xF8, 0x31, 0xD2, 0x89, 0x55, 0xFC, 0xEB, 0x06, 0x8B, 0x45, 0xFC, 0xFF,
        0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x03, 0x7D, 0x5D, 0x8B, 0x3D, 0x48, 0x2C, 0x5B, 0x00, 0x8B,
        0x1D, 0x44, 0x2C, 0x5B, 0x00, 0x0F, 0xAF, 0xDF, 0x89, 0xD8, 0x25, 0xFF, 0xFF, 0x00, 0x00,
        0xA3, 0x44, 0x2C, 0x5B, 0x00, 0x89, 0xD8, 0x25, 0x00, 0xFF, 0xFF, 0x00, 0xC1, 0xE8, 0x08,
        0x01, 0xC0, 0x89, 0xC2, 0xC1, 0xE0, 0x04, 0x29, 0xD0, 0xC1, 0xE8, 0x10, 0xC1, 0xE0, 0x06,
        0x8B, 0x0D, 0x5C, 0x3B, 0x85, 0x00, 0x05, 0x40, 0x01, 0x00, 0x00, 0x01, 0xC1, 0x8B, 0x55,
        0xFC, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1, 0xE0, 0x03, 0x29, 0xD0,
        0xC1, 0xE0, 0x02, 0x03, 0x45, 0xF8, 0x89, 0x48, 0x30, 0xEB, 0x97, 0x8B, 0x45, 0xF8, 0xC7,
        0x00, 0x02, 0x00, 0x00, 0x00, 0x89, 0x1D, 0xBC, 0x9D, 0x68, 0x00, 0x89, 0xEC, 0x5D, 0x5F,
        0x5A, 0x59, 0x5B, 0xC3,
    ],
];

pub const R622GX_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[(0x0F, 0x0043DED0)],
    &[(0x8B, 0x004EC710)],
    &[
        (0x21, 0x004FC9D0),
        (0x4D, 0x004A0540),
        (0x77, 0x004A0540),
        (0x85, 0x00471950),
    ],
    &[],
    &[(0x2D, 0x0058E86C), (0x4C, 0x00557F00), (0x84, 0x0056FA60)],
    &[
        (0x1F, 0x0054C0B0),
        (0x39, 0x00545990),
        (0x4A, 0x00548660),
        (0x52, 0x004EF280),
        (0x68, 0x0054C0B0),
        (0x89, 0x004EF920),
    ],
    &[(0x14, 0x00546C10), (0x25, 0x00546C10)],
    &[
        (0x57, 0x00545E80),
        (0x63, 0x00453A10),
        (0x73, 0x00545E80),
        (0x7E, 0x00453B90),
    ],
    &[(0x61, 0x005347D0), (0x73, 0x005347D0), (0x85, 0x005347D0)],
    &[],
    &[(0x1C, 0x0054B904), (0x81, 0x0054B91C), (0x8B, 0x0054B91C)],
    &[
        (0x0F, 0x0049A940),
        (0x25, 0x0049AA50),
        (0x60, 0x0049A940),
        (0x71, 0x0049AA50),
    ],
    &[
        (0x09, 0x004C27C0),
        (0x48, 0x00526480),
        (0x51, 0x00526480),
        (0x5D, 0x00526480),
        (0x64, 0x00526480),
        (0x70, 0x004927B0),
        (0x78, 0x00526660),
        (0x7F, 0x00497DD0),
        (0x8A, 0x004C2820),
    ],
    &[],
];

// ---- sub_529E60: dword_43DED0(a1) result; when table[a1]==1 keep top byte; changed/forced -> clear 600 rows ----
pub const R622GX_529E60_ENABLED_VA: u32 = 0x0066_1968;
pub const R622GX_529E60_PREV_VA: u32 = 0x0087_F5E4;
pub const R622GX_529E60_FORCE_VA: u32 = 0x0066_0F70;
pub const R622GX_529E60_CELLS_VA: u32 = 0x0087_F7E0;
pub const R622GX_529E60_ENABLED: [u32; 12] = [0; 12];
pub const R622GX_529E60_FORCE: [u32; 18] = [0; 18];
pub const R622GX_529E60_PREV0: [u32; 7] = [2, 2, 2, 2, 2, 0, 23];
pub const R622GX_529E60_PREV5: [u32; 7] = [2097184, 2097184, 2097184, 2097184, 2097184, 0, 2097184];
pub const R622GX_529E60_CELLS_HEAD0: [u8; 16] =
    [0, 0, 0, 0, 0, 1, 0, 0, 60, 48, 92, 0, 20, 0, 0, 0];
pub const R622GX_529E60_LOOP_LIMIT: u32 = 600;
pub const R622GX_529E60_ROW_STRIDE: u32 = 128;
pub const R622GX_529E60_MASK: u32 = 0xFF00_0000;
pub const R622GX_529E60_ENABLED_VALUE: u32 = 1;

// ---- sub_468580: record = 0x684A54 + 280*idx; midpoint of shifted dwords; call 4EC710 ----
pub const R622GX_468580_COUNT_VA: u32 = 0x0068_4A44;
pub const R622GX_468580_TABLE_VA: u32 = 0x0068_4A54;
pub const R622GX_468580_RECORD_STRIDE: u32 = 280;
pub const R622GX_468580_FIELD_OFF: u32 = 0x26;
pub const R622GX_468580_X_VA: u32 = 0x0082_1B30;
pub const R622GX_468580_Y_VA: u32 = 0x0082_1B34;
pub const R622GX_468580_COUNT: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R622GX_468580_X: [i32; 7] = [365, 365, 365, 365, 365, 359, 56];
pub const R622GX_468580_Y: [i32; 7] = [460, 460, 460, 460, 460, 202, 103];
pub const R622GX_468580_REC0_HEAD: [u8; 40] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
];

// ---- sub_471A10: copy sub_4FC9D0() string in 2-byte units, append dump string 0x59449E ('Cars'), call 471950 ----
pub const R622GX_471A10_CARS_VA: u32 = 0x0059_449E;
pub const R622GX_471A10_CARS: &str = "Cars";
pub const R622GX_471A10_CARS_HEAD: [u8; 16] =
    [67, 97, 114, 115, 0, 42, 46, 42, 0, 46, 0, 46, 46, 0, 46, 0];
pub const R622GX_471A10_BUF_BYTES: u32 = 300;
pub const R622GX_471A10_FRAME_ADJUST: u32 = 0x1AE;
pub const R622GX_471A10_STACK_BYTES: u32 = 0x130;

// ---- sub_542F50: boolean table[a1]==1 -> 0/1; changed/forced -> zero 12*count bytes of row a1 ----
pub const R622GX_542F50_ENABLED_VA: u32 = 0x0066_1968;
pub const R622GX_542F50_PREV_VA: u32 = 0x008B_1B98;
pub const R622GX_542F50_FORCE_VA: u32 = 0x0066_0F70;
pub const R622GX_542F50_COUNT_VA: u32 = 0x008B_1BD4;
pub const R622GX_542F50_TABLE_VA: u32 = 0x008B_1C51;
pub const R622GX_542F50_PREV5: [u32; 7] = [100, 100, 100, 100, 100, 0, 100];
pub const R622GX_542F50_COUNT: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R622GX_542F50_ROW_STRIDE: u32 = 9600;
pub const R622GX_542F50_ITEM_STRIDE: u32 = 12;
pub const R622GX_542F50_ENABLED_VALUE: u32 = 1;

// ---- sub_56FBB0: recvfrom(a1+0x1C, a2+0x28, 282, 0, &from, fromlen=16); length a2+0x24; gate/addrlen checks ----
pub const R622GX_56FBB0_RECVFROM_IAT: u32 = 0x0058_E86C;
pub const R622GX_56FBB0_RECVFROM_WORD: [u32; 7] = [
    0xF71C25FF, 0xF71C25FF, 0xF71C25FF, 0xF71C25FF, 0xF71C25FF, 0xF71C25FF, 0xF71C25FF,
];
pub const R622GX_56FBB0_SOCK_OFF: u32 = 0x1C;
pub const R622GX_56FBB0_BUF_OFF: u32 = 0x28;
pub const R622GX_56FBB0_LEN_OFF: u32 = 0x24;
pub const R622GX_56FBB0_MODE_OFF: u32 = 0x30;
pub const R622GX_56FBB0_FLAG_OFF: u32 = 0x3C;
pub const R622GX_56FBB0_ADDRLEN_OFF: u32 = 0x34;
pub const R622GX_56FBB0_PTR_OFF: u32 = 0x1C;
pub const R622GX_56FBB0_RECV_LEN: u32 = 0x11A;
pub const R622GX_56FBB0_FROM_INIT: u32 = 16;
pub const R622GX_56FBB0_FROM_OFF: u32 = 0x10;
pub const R622GX_56FBB0_PAYLOAD_OFF: u32 = 4;
pub const R622GX_56FBB0_MODE_GATE: u32 = 1;
pub const R622GX_56FBB0_GUARD_VA: u32 = 0x0055_7F00;
pub const R622GX_56FBB0_DECODE_VA: u32 = 0x0056_FA60;

// ---- sub_460FC0: lookup 'hel.fce' (a2+off), sub_545990(''), 548660, 4EF280; lookup 'hel00.tga', 4EF920(0,1,0) ----
pub const R622GX_460FC0_VIV_FMT_VA: u32 = 0x0059_3AF0;
pub const R622GX_460FC0_VIV_FMT: &str = "choppers\\%s\\%s.viv";
pub const R622GX_460FC0_FCE_VA: u32 = 0x0059_3B0C;
pub const R622GX_460FC0_FCE: &str = "hel.fce";
pub const R622GX_460FC0_SEP_VA: u32 = 0x0059_3B14;
pub const R622GX_460FC0_SEP_BYTE: u8 = 0;
pub const R622GX_460FC0_TGA_VA: u32 = 0x0059_3B15;
pub const R622GX_460FC0_TGA: &str = "hel00.tga";

// ---- sub_405630: memset 0x5CBC44/12 and 0x5CBC0C/56; for i<0x681DD8: obj+0x298=0x5CBC44+12*i, +0x28C/+0x290=0 ----
pub const R622GX_405630_ZERO_A_VA: u32 = 0x005C_BC44;
pub const R622GX_405630_ZERO_A_BYTES: u32 = 12;
pub const R622GX_405630_ZERO_B_VA: u32 = 0x005C_BC0C;
pub const R622GX_405630_ZERO_B_BYTES: u32 = 0x38;
pub const R622GX_405630_LIST_VA: u32 = 0x0068_1DD4;
pub const R622GX_405630_COUNT_VA: u32 = 0x0068_1DD8;
pub const R622GX_405630_FIELD_TABLE: u32 = 0x298;
pub const R622GX_405630_FIELD_B: u32 = 0x28C;
pub const R622GX_405630_FIELD_C: u32 = 0x290;
pub const R622GX_405630_ENTRY_STRIDE: u32 = 12;
pub const R622GX_405630_COUNT: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R622GX_405630_LIST0: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];

// ---- sub_453C90: SEH filter: a3!=0 -> a2!=0 ? -1 : 0; AV code formats write/read + addr at 0x67EC20, calls 453B90, returns a2!=0 ----
pub const R622GX_453C90_BUFFER_VA: u32 = 0x0067_EC20;
pub const R622GX_453C90_EXCEPTION_CODE: u32 = 0xC000_0005;
pub const R622GX_453C90_WRITE_VA: u32 = 0x0059_3878;
pub const R622GX_453C90_READ_VA: u32 = 0x0059_3880;
pub const R622GX_453C90_WRITE: &str = "write";
pub const R622GX_453C90_READ: &str = "read";
pub const R622GX_453C90_FMT_AV_VA: u32 = 0x0059_3888;
pub const R622GX_453C90_FMT_AV: &str = "EXCEPTION_ACCESS_VIOLATION: %s attempted @0x%08X\n";
pub const R622GX_453C90_FMT_OTHER_VA: u32 = 0x0059_38BC;
pub const R622GX_453C90_FMT_OTHER: &str = "%s \n";
pub const R622GX_453C90_CODE_NAME_VA: u32 = 0x0045_3A10;
pub const R622GX_453C90_CONTEXT_DUMP_VA: u32 = 0x0045_3B90;
pub const R622GX_453C90_SPRINTF_VA: u32 = 0x0054_5E80;

// ---- sub_4B8FC0: if gate 0x729284==0: v1=field+0x5C>>16; count=word 0x5B9460[v1]; walk row 0x5B9920+28*v1 ----
pub const R622GX_4B8FC0_GATE_VA: u32 = 0x0072_9284;
pub const R622GX_4B8FC0_GATE: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
pub const R622GX_4B8FC0_FIELD_OFF: u32 = 0x5C;
pub const R622GX_4B8FC0_COUNT_TABLE_VA: u32 = 0x005B_9460;
pub const R622GX_4B8FC0_ROW_TABLE_VA: u32 = 0x005B_9920;
pub const R622GX_4B8FC0_ROW_STRIDE: u32 = 28;
pub const R622GX_4B8FC0_SLOT_STRIDE: u32 = 4;
pub const R622GX_4B8FC0_COUNTS: [i16; 8] = [5, 5, 7, 5, 5, 5, 24, 13];
pub const R622GX_4B8FC0_ROW0: [u32; 5] =
    [0x005B974C, 0x005B9794, 0x005B9728, 0x005B97DC, 0x005B9800];
pub const R622GX_4B8FC0_ROW1: [u32; 5] =
    [0x005B98B4, 0x00000000, 0x005B9728, 0x005B98D8, 0x005B98FC];
pub const R622GX_4B8FC0_ROW2: [u32; 7] = [
    0x005B9848, 0x005B986C, 0x005B9824, 0x005B9890, 0x005B9890, 0x005B9890, 0x005B9890,
];
pub const R622GX_4B8FC0_READ_OFFS: [u32; 3] = [0, 0x0C, 0x18];
pub const R622GX_4B8FC0_WRITE_OFFS: [u32; 3] = [4, 0x10, 0x1C];
pub const R622GX_4B8FC0_HASH_VA: u32 = 0x0053_47D0;

// ---- sub_554F50: premultiply ARGB channel by alpha: (alpha*ch+128)/255 for B,G,R; keep alpha; return last B ----
pub const R622GX_554F50_ROUND: u32 = 0x80;
pub const R622GX_554F50_DEN: u32 = 0xFF;
pub const R622GX_554F50_ALPHA_SHIFT: u32 = 24;
pub const R622GX_554F50_CHANNEL_SHIFTS: [u32; 3] = [16, 8, 0];
pub const R622GX_554F50_ITEM_BYTES: u32 = 4;

// ---- sub_5660D8: flag 0x9EF370; entry=table[a1]; ring: cap/head/count words, total dword, sum dword, 12-byte slots at +0x28 ----
pub const R622GX_5660D8_FLAG_VA: u32 = 0x009E_F370;
pub const R622GX_5660D8_FLAG: [u8; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R622GX_5660D8_TABLE_VA: u32 = 0x00A1_1230;
pub const R622GX_5660D8_PTRS: [u32; 7] = [
    0x0536EB20, 0x029DEB20, 0x02A8EB20, 0x029FEB20, 0x029DEB20, 0x029DEB20, 0x0295EB20,
];
pub const R622GX_5660D8_CAPS: [i16; 7] = [300, 300, 300, 300, 300, 300, 300];
pub const R622GX_5660D8_HEADS: [i16; 7] = [136, 126, 126, 192, 192, 241, 142];
pub const R622GX_5660D8_COUNTS: [i16; 7] = [120, 120, 120, 121, 121, 118, 119];
pub const R622GX_5660D8_TOTALS: [u32; 7] = [256, 246, 246, 313, 313, 359, 261];
pub const R622GX_5660D8_SUMS: [u32; 7] = [176400, 176400, 176400, 177884, 177884, 173460, 174944];
pub const R622GX_5660D8_SLOT0: [u32; 7] = [256, 246, 246, 13, 13, 59, 261];
pub const R622GX_5660D8_CAP_OFF: u32 = 8;
pub const R622GX_5660D8_HEAD_OFF: u32 = 0x0A;
pub const R622GX_5660D8_COUNT_OFF: u32 = 0x0E;
pub const R622GX_5660D8_TOTAL_OFF: u32 = 4;
pub const R622GX_5660D8_SUM_OFF: u32 = 0x10;
pub const R622GX_5660D8_SLOTS_OFF: u32 = 0x28;
pub const R622GX_5660D8_SLOT_BYTES: u32 = 12;
pub const R622GX_5660D8_DISABLED: i32 = -10;
pub const R622GX_5660D8_FULL: i32 = -13;
pub const R622GX_5660D8_LOCK_VA: u32 = 0x0054_B904;
pub const R622GX_5660D8_UNLOCK_VA: u32 = 0x0054_B91C;

// ---- sub_49ABE0: 804-byte record into 10-slot table; count==10 -> slot 9 else slot count and ++count; label slots 0..9 ----
pub const R622GX_49ABE0_GLOBAL_VA: u32 = 0x0072_B3E8;
pub const R622GX_49ABE0_PTRS: [u32; 7] = [
    0x052FE840, 0x0296E840, 0x02A1E840, 0x0298E840, 0x0296E840, 0x0296E840, 0x028EE840,
];
pub const R622GX_49ABE0_FIRST_DWORD: [u32; 7] = [10, 10, 10, 10, 10, 10, 10];
pub const R622GX_49ABE0_SECOND_DWORD: [u32; 7] = [4, 4, 4, 4, 4, 3, 3];
pub const R622GX_49ABE0_RECORD_BYTES: u32 = 804;
pub const R622GX_49ABE0_RECORD_DWORDS: u32 = 201;
pub const R622GX_49ABE0_SLOTS: u32 = 10;
pub const R622GX_49ABE0_LAST_SLOT: u32 = 9;
pub const R622GX_49ABE0_LOCK_ARG: u32 = 4;
pub const R622GX_49ABE0_LOCK_VA: u32 = 0x0049_A940;
pub const R622GX_49ABE0_SLOT_VA: u32 = 0x0049_AA50;

// ---- sub_4C2C00: 4C27C0; be4=0; 8ADA84=1; switch 7C4BF4 (0->4,1->7C4C9C?3:2,2->1) -> 526480; 526480(0); 4927B0('postgame'); 526660; 497DD0; 8ADA84=0; 4C2820 ----
pub const R622GX_4C2C00_MODE_VA: u32 = 0x007C_4BF4;
pub const R622GX_4C2C00_EXTRA_VA: u32 = 0x007C_4C9C;
pub const R622GX_4C2C00_BE4_VA: u32 = 0x007C_4BE4;
pub const R622GX_4C2C00_FLAG_VA: u32 = 0x008A_DA84;
pub const R622GX_4C2C00_MODE: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R622GX_4C2C00_EXTRA: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R622GX_4C2C00_BE4: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R622GX_4C2C00_FLAG: [u32; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R622GX_4C2C00_POSTGAME_VA: u32 = 0x0059_8CAC;
pub const R622GX_4C2C00_POSTGAME: &str = "postgame";
pub const R622GX_4C2C00_SEL_0: u32 = 4;
pub const R622GX_4C2C00_SEL_1_ZERO: u32 = 2;
pub const R622GX_4C2C00_SEL_1_NONZERO: u32 = 3;
pub const R622GX_4C2C00_SEL_2: u32 = 1;
pub const R622GX_4C2C00_SEL_DEFAULT: u32 = 4;

// ---- sub_407F30: three LCG steps 0x5B2C44 = (0x5B2C48*0x5B2C44)&0xFFFF; result[39*i+12] = ((30*((v1&0xFFFF00)>>8))>>16<<6)+320+0x853B5C ----
pub const R622GX_407F30_STATE_VA: u32 = 0x0068_9DBC;
pub const R622GX_407F30_MUL_VA: u32 = 0x005B_2C48;
pub const R622GX_407F30_SEED_VA: u32 = 0x005B_2C44;
pub const R622GX_407F30_BIAS_VA: u32 = 0x0085_3B5C;
pub const R622GX_407F30_S44: [u32; 7] = [46487, 46667, 20007, 43415, 30511, 4168396545, 59935];
pub const R622GX_407F30_S48: [u32; 7] = [
    81753235, 83969625, 84042093, 112316563, 112377093, 1, 179530453,
];
pub const R622GX_407F30_ADD: [i32; 7] = [559, 466, 468, 669, 674, 0, 470];
pub const R622GX_407F30_DBC: [u32; 7] = [
    2900538775, 1780135499, 747195943, 526231959, 266630959, 0, 2095049247,
];
pub const R622GX_407F30_OUTS: [[i32; 3]; 7] = [
    [1263, 1967, 2735],
    [1490, 1106, 1298],
    [852, 1492, 2644],
    [2077, 2077, 1437],
    [2274, 1954, 1570],
    [1152, 320, 320],
    [1494, 1622, 1238],
];
pub const R622GX_407F30_FINAL: [u32; 7] = [
    3304972093, 155701731, 972860563, 2302871357, 1548591859, 44801, 2151787827,
];
pub const R622GX_407F30_LOOP: u32 = 3;
pub const R622GX_407F30_RESULT_TAG: i32 = 2;
pub const R622GX_407F30_FIELD_INDEX: u32 = 12;
pub const R622GX_407F30_RECORD_STRIDE: u32 = 39;
pub const R622GX_407F30_X_BASE: i32 = 320;
pub const R622GX_407F30_X_SCALE: u32 = 6;

#[cfg(test)]
mod tests {
    use super::*;

    fn r622gx_fnv64(data: &[u8]) -> u64 {
        let mut h: u64 = 0xCBF2_9CE4_8422_2325;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    fn r622gx_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
        let end = off.checked_add(5)?;
        if code.get(off..end)?.first() != Some(&0xE8) {
            return None;
        }
        let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
        Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
    }

    fn r622gx_find(code: &[u8], pat: &[u8]) -> usize {
        code.windows(pat.len())
            .position(|w| w == pat)
            .unwrap_or_else(|| panic!("pattern {:02X?} not found", pat))
    }

    #[test]
    fn r622gx_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(R622GX_NAMES.len(), 14);
        assert_eq!(R622GX_EAS.len(), 14);
        assert_eq!(R622GX_SIZES.len(), 14);
        assert_eq!(R622GX_CODE_SHA256.len(), 14);
        assert_eq!(R622GX_CODE_FNV64.len(), 14);
        assert_eq!(R622GX_CODE.len(), 14);
        assert_eq!(R622GX_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R622GX_CODE[i].len(),
                R622GX_SIZES[i] as usize,
                "{}",
                R622GX_NAMES[i]
            );
            assert_eq!(
                r622gx_fnv64(R622GX_CODE[i]),
                R622GX_CODE_FNV64[i],
                "{}",
                R622GX_NAMES[i]
            );
            assert_eq!(R622GX_CODE_SHA256[i].len(), 64);
            for &(off, target) in R622GX_DIRECT_CALLS[i] {
                assert_eq!(
                    r622gx_call_target(R622GX_CODE[i], R622GX_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R622GX_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 40);
        assert_eq!(R622GX_EAS[0], 0x0052_9E60);
        assert_eq!(R622GX_SIZES[0], 149);
        assert_eq!(R622GX_EAS[13], 0x0040_7F30);
        assert_eq!(R622GX_SIZES[13], 154);
        assert_eq!(R622GX_SIZES.iter().map(|&s| s as u32).sum::<u32>(), 2120);
        assert_eq!(R622GX_SIZES.iter().filter(|&&s| s == 149).count(), 1);
        assert_eq!(R622GX_SIZES.iter().filter(|&&s| s == 150).count(), 4);
        assert_eq!(R622GX_SIZES.iter().filter(|&&s| s == 151).count(), 1);
        assert_eq!(R622GX_SIZES.iter().filter(|&&s| s == 152).count(), 5);
        assert_eq!(R622GX_SIZES.iter().filter(|&&s| s == 153).count(), 2);
        assert_eq!(R622GX_SIZES.iter().filter(|&&s| s == 154).count(), 1);
        assert_eq!(
            R622GX_CODE_SHA256[0],
            "4e550125d5db480c2eb7118fbf52080364633a287118d0c758d42a15615f6441"
        );
        assert_eq!(R622GX_CODE_FNV64[0], 0x5BD3BDDEF021B756);
        assert_eq!(
            R622GX_CODE_SHA256[13],
            "cb1a86aeb7e93b09725f6486d83bfa838f19cf3b48df768a2d066fbfc522aa7d"
        );
        assert_eq!(R622GX_CODE_FNV64[13], 0x27B3FF8A339B9256);
    }

    #[test]
    fn r622gx_529e60_toggle_clears_600_rows_when_changed_or_forced() {
        assert_eq!(R622GX_529E60_ENABLED_VA, 0x0066_1968);
        assert_eq!(R622GX_529E60_PREV_VA, 0x0087_F5E4);
        assert_eq!(R622GX_529E60_FORCE_VA, 0x0066_0F70);
        assert_eq!(R622GX_529E60_CELLS_VA, 0x0087_F7E0);
        assert_eq!(R622GX_529E60_ENABLED, [0u32; 12]);
        assert_eq!(R622GX_529E60_FORCE, [0u32; 18]);
        assert_eq!(R622GX_529E60_PREV0, [2, 2, 2, 2, 2, 0, 23]);
        assert_eq!(
            R622GX_529E60_PREV5,
            [2_097_184, 2_097_184, 2_097_184, 2_097_184, 2_097_184, 0, 2_097_184]
        );
        assert_eq!(R622GX_529E60_CELLS_HEAD0[..8], [0, 0, 0, 0, 0, 1, 0, 0]);
        assert_eq!(R622GX_529E60_LOOP_LIMIT, 600);
        assert_eq!(R622GX_529E60_ROW_STRIDE, 128);
        assert_eq!(R622GX_529E60_MASK, 0xFF00_0000);

        fn toggle(
            enabled: bool,
            prev: u32,
            forced: bool,
            input: u32,
            cells: &mut [u8],
            a1: usize,
        ) -> (u32, bool) {
            let v = if enabled {
                input & R622GX_529E60_MASK
            } else {
                input
            };
            let mut cleared = false;
            if v != prev || forced {
                for i in 0..R622GX_529E60_LOOP_LIMIT as usize {
                    cells[128 * i + 2 * a1] = 0;
                    cells[128 * i + 2 * a1 + 1] = 0;
                }
                cleared = true;
            }
            (v, cleared)
        }
        let mut cells = vec![0xAAu8; 128 * 600];
        let (v, cleared) = toggle(true, 2, false, 0x1234_5678, &mut cells, 0);
        assert_eq!((v, cleared), (0x1200_0000, true));
        assert_eq!(cells[0], 0);
        assert_eq!(cells[1], 0);
        assert_eq!(cells[2], 0xAA);
        assert_eq!(cells[128], 0);
        assert_eq!(cells[128 * 599 + 1], 0);
        assert_eq!(cells.iter().filter(|&&b| b == 0).count(), 1200);
        let (v, cleared) = toggle(true, 0x1200_0000, false, 0x1234_5678, &mut cells, 0);
        assert_eq!((v, cleared), (0x1200_0000, false));
        let (v, cleared) = toggle(false, 0x1200_0000, false, 0x1234_5678, &mut cells, 0);
        assert_eq!((v, cleared), (0x1234_5678, true));
        let mut c2 = vec![0xAAu8; 128 * 600];
        let (v, cleared) = toggle(false, 7, true, 7, &mut c2, 5);
        assert_eq!((v, cleared), (7, true));
        assert_eq!(c2[10], 0);
        assert_eq!(c2[11], 0);
        assert_eq!(c2[12], 0xAA);
        assert_eq!(c2[128 * 599 + 11], 0);
        assert_eq!(c2.iter().filter(|&&b| b == 0).count(), 1200);
        assert_eq!(
            r622gx_find(R622GX_CODE[0], &[0xE8, 0x5C, 0x40, 0xF1, 0xFF]),
            0xF
        );
        assert_eq!(
            r622gx_find(
                R622GX_CODE[0],
                &[0x83, 0x3C, 0x85, 0x68, 0x19, 0x66, 0x00, 0x01]
            ),
            0x1A
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[0], &[0x81, 0x65, 0xFC, 0x00, 0x00, 0x00, 0xFF]),
            0x24
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[0], &[0x3B, 0x04, 0x95, 0xE4, 0xF5, 0x87, 0x00]),
            0x31
        );
        assert_eq!(
            r622gx_find(
                R622GX_CODE[0],
                &[0x83, 0x3C, 0x85, 0x70, 0x0F, 0x66, 0x00, 0x00]
            ),
            0x3D
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[0], &[0x81, 0x7D, 0xF8, 0x58, 0x02, 0x00, 0x00]),
            0x54
        );
        assert_eq!(r622gx_find(R622GX_CODE[0], &[0xC1, 0xE0, 0x07]), 0x60);
        assert_eq!(
            r622gx_find(R622GX_CODE[0], &[0x88, 0x9C, 0x50, 0xE0, 0xF7, 0x87, 0x00]),
            0x68
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[0], &[0x88, 0x9C, 0x50, 0xE1, 0xF7, 0x87, 0x00]),
            0x78
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[0], &[0x89, 0x04, 0x95, 0xE4, 0xF5, 0x87, 0x00]),
            0x87
        );
    }

    #[test]
    fn r622gx_468580_midpoint_from_overlapping_dwords_and_4ec710_call() {
        assert_eq!(R622GX_468580_COUNT_VA, 0x0068_4A44);
        assert_eq!(R622GX_468580_TABLE_VA, 0x0068_4A54);
        assert_eq!(R622GX_468580_RECORD_STRIDE, 280);
        assert_eq!(R622GX_468580_FIELD_OFF, 0x26);
        assert_eq!(R622GX_468580_X_VA, 0x0082_1B30);
        assert_eq!(R622GX_468580_Y_VA, 0x0082_1B34);
        assert_eq!(R622GX_468580_COUNT, [0u32; 7]);
        assert_eq!(R622GX_468580_X, [365, 365, 365, 365, 365, 359, 56]);
        assert_eq!(R622GX_468580_Y, [460, 460, 460, 460, 460, 202, 103]);
        assert_eq!(R622GX_468580_REC0_HEAD, [0u8; 40]);

        fn midpoint(rec: &[u8]) -> (i32, i32) {
            let d26 = i32::from_le_bytes([rec[0x26], rec[0x27], rec[0x28], rec[0x29]]);
            let d28 = i32::from_le_bytes([rec[0x28], rec[0x29], rec[0x2A], rec[0x2B]]);
            let d2a = i32::from_le_bytes([rec[0x2A], rec[0x2B], rec[0x2C], rec[0x2D]]);
            let w26 = i16::from_le_bytes([rec[0x26], rec[0x27]]) as i32;
            ((d28 >> 16) / 2 + (d26 >> 16), (d2a >> 16) / 2 + w26)
        }
        fn bounded(idx: i32, count: u32, rec: &[u8]) -> Result<(i32, i32), i32> {
            if idx < 0 || idx >= count as i32 {
                return Err(idx);
            }
            Ok(midpoint(rec))
        }
        let mut rec = [0u8; R622GX_468580_RECORD_STRIDE as usize];
        let words: [i16; 4] = [-40, -100, 1000, 2000];
        for (i, w) in words.iter().enumerate() {
            rec[0x26 + 2 * i..0x28 + 2 * i].copy_from_slice(&w.to_le_bytes());
        }
        assert_eq!(midpoint(&rec), (400, 960));
        assert_eq!(bounded(-1, 0, &rec), Err(-1));
        assert_eq!(bounded(0, 0, &rec), Err(0));
        assert_eq!(bounded(0, 3, &rec), Ok((400, 960)));
        assert_eq!(bounded(3, 3, &rec), Err(3));
        let zero_rec = [0u8; 280];
        for i in 0..7usize {
            assert_eq!(midpoint(&zero_rec), (0, 0));
            assert_eq!(
                bounded(i as i32, R622GX_468580_COUNT[i], &zero_rec),
                Err(i as i32)
            );
        }
        assert_eq!(r622gx_find(R622GX_CODE[1], &[0x83, 0x7D, 0xF8, 0x00]), 0xB);
        assert_eq!(
            r622gx_find(R622GX_CODE[1], &[0x3B, 0x05, 0x44, 0x4A, 0x68, 0x00]),
            0x18
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[1], &[0x8D, 0x04, 0xD5, 0x00, 0x00, 0x00, 0x00]),
            0x23
        );
        assert_eq!(r622gx_find(R622GX_CODE[1], &[0xC1, 0xE0, 0x02]), 0x2C);
        assert_eq!(r622gx_find(R622GX_CODE[1], &[0xC1, 0xE0, 0x03]), 0x31);
        assert_eq!(r622gx_find(R622GX_CODE[1], &[0x83, 0xC0, 0x26]), 0x39);
        assert_eq!(r622gx_find(R622GX_CODE[1], &[0xC1, 0xFA, 0x10]), 0x45);
        assert_eq!(r622gx_find(R622GX_CODE[1], &[0x2B, 0xC2]), 0x4D);
        assert_eq!(r622gx_find(R622GX_CODE[1], &[0xD1, 0xF8]), 0x4F);
        assert_eq!(
            r622gx_find(R622GX_CODE[1], &[0x89, 0x15, 0x30, 0x1B, 0x82, 0x00]),
            0x5B
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[1], &[0x89, 0x15, 0x34, 0x1B, 0x82, 0x00]),
            0x7B
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[1], &[0xE8, 0x00, 0x41, 0x08, 0x00]),
            0x8B
        );
    }

    #[test]
    fn r622gx_471a10_copies_two_byte_units_and_appends_cars() {
        assert_eq!(R622GX_471A10_CARS_VA, 0x0059_449E);
        assert_eq!(R622GX_471A10_CARS, "Cars");
        assert_eq!(
            R622GX_471A10_CARS_HEAD,
            [b'C', b'a', b'r', b's', 0, b'*', b'.', b'*', 0, b'.', 0, b'.', b'.', 0, b'.', 0]
        );
        assert_eq!(R622GX_471A10_BUF_BYTES, 300);
        assert_eq!(R622GX_471A10_FRAME_ADJUST, 0x1AE);
        assert_eq!(R622GX_471A10_STACK_BYTES, 0x130);

        fn copy_units(dst: &mut [u8], src: &[u8], mut di: usize) -> usize {
            let mut si = 0usize;
            loop {
                let first = src[si];
                dst[di] = first;
                if first == 0 {
                    break;
                }
                let second = src[si + 1];
                si += 2;
                dst[di + 1] = second;
                di += 2;
                if second == 0 {
                    break;
                }
            }
            di
        }
        let mut buf = [0xAAu8; 300];
        copy_units(&mut buf, b"data\\cars\0", 0);
        assert_eq!(&buf[..10], b"data\\cars\0");
        assert_eq!(buf[10], 0xAA);
        let len = b"data\\cars\0".iter().position(|&b| b == 0).unwrap();
        assert_eq!(len, 9);
        copy_units(&mut buf, b"Cars\0", len);
        assert_eq!(&buf[..14], b"data\\carsCars\0");
        assert_eq!(buf[14], 0xAA);
        let mut buf2 = [0u8; 300];
        copy_units(&mut buf2, b"abc\0", 0);
        assert_eq!(&buf2[..4], b"abc\0");
        let mut buf3 = [0u8; 300];
        copy_units(&mut buf3, b"ab\0", 0);
        assert_eq!(&buf3[..3], b"ab\0");
        assert_eq!(
            r622gx_find(R622GX_CODE[2], &[0x81, 0xEC, 0x30, 0x01, 0x00, 0x00]),
            0x7
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[2], &[0x81, 0xED, 0xAE, 0x01, 0x00, 0x00]),
            0xD
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[2], &[0x89, 0x85, 0xAA, 0x01, 0x00, 0x00]),
            0x13
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[2], &[0xE8, 0x9A, 0xAF, 0x08, 0x00]),
            0x21
        );
        assert_eq!(r622gx_find(R622GX_CODE[2], &[0x3C, 0x00]), 0x2D);
        assert_eq!(r622gx_find(R622GX_CODE[2], &[0x88, 0x47, 0x01]), 0x37);
        assert_eq!(
            r622gx_find(R622GX_CODE[2], &[0xBE, 0x9E, 0x44, 0x59, 0x00]),
            0x45
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[2], &[0xE8, 0xDE, 0xEA, 0x02, 0x00]),
            0x4D
        );
        assert_eq!(r622gx_find(R622GX_CODE[2], &[0xB0, 0x00]), 0x56);
        assert_eq!(
            r622gx_find(R622GX_CODE[2], &[0xE8, 0xB4, 0xEA, 0x02, 0x00]),
            0x77
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[2], &[0xE8, 0xB6, 0xFE, 0xFF, 0xFF]),
            0x85
        );
    }

    #[test]
    fn r622gx_542f50_zeroes_12_byte_items_of_row_when_boolean_changes() {
        assert_eq!(R622GX_542F50_ENABLED_VA, 0x0066_1968);
        assert_eq!(R622GX_542F50_PREV_VA, 0x008B_1B98);
        assert_eq!(R622GX_542F50_FORCE_VA, 0x0066_0F70);
        assert_eq!(R622GX_542F50_COUNT_VA, 0x008B_1BD4);
        assert_eq!(R622GX_542F50_TABLE_VA, 0x008B_1C51);
        assert_eq!(R622GX_542F50_PREV5, [100, 100, 100, 100, 100, 0, 100]);
        assert_eq!(R622GX_542F50_COUNT, [0u32; 7]);
        assert_eq!(R622GX_542F50_ROW_STRIDE, 9600);
        assert_eq!(R622GX_542F50_ITEM_STRIDE, 12);

        fn toggle(
            enabled_table: u32,
            prev: u32,
            forced: bool,
            count: u32,
            table: &mut [u8],
            a1: usize,
        ) -> u32 {
            let v = (enabled_table == R622GX_542F50_ENABLED_VALUE) as u32;
            if v != prev || forced {
                for i in 0..count as usize {
                    table[9600 * a1 + 12 * i] = 0;
                }
            }
            v
        }
        let mut table = vec![0xAAu8; 9600 * 2];
        assert_eq!(toggle(1, 0, false, 300, &mut table, 1), 1);
        assert_eq!(table[9600], 0);
        assert_eq!(table[9600 + 1], 0xAA);
        assert_eq!(table[9600 + 12 * 299], 0);
        assert_eq!(table[9600 + 12 * 300 - 1], 0xAA);
        assert_eq!(table.iter().filter(|&&b| b == 0).count(), 300);
        let mut t2 = vec![0xAAu8; 9600 * 2];
        assert_eq!(toggle(0, 0, false, 300, &mut t2, 0), 0);
        assert!(t2.iter().all(|&b| b == 0xAA));
        assert_eq!(toggle(7, 0, false, 300, &mut t2, 0), 0);
        assert_eq!(toggle(1, 100, false, 0, &mut t2, 0), 1);
        let mut t3 = vec![0xAAu8; 9600 * 2];
        assert_eq!(toggle(0, 0, true, 5, &mut t3, 0), 0);
        assert_eq!(t3[0], 0);
        assert_eq!(t3[48], 0);
        assert_eq!(t3[49], 0xAA);
        assert_eq!(t3.iter().filter(|&&b| b == 0).count(), 5);
        assert_eq!(
            r622gx_find(R622GX_CODE[3], &[0x8B, 0x0C, 0x85, 0x68, 0x19, 0x66, 0x00]),
            0x13
        );
        assert_eq!(r622gx_find(R622GX_CODE[3], &[0x83, 0xF9, 0x01]), 0x1A);
        assert_eq!(
            r622gx_find(R622GX_CODE[3], &[0x3B, 0x04, 0x95, 0x98, 0x1B, 0x8B, 0x00]),
            0x28
        );
        assert_eq!(
            r622gx_find(
                R622GX_CODE[3],
                &[0x83, 0x3C, 0x85, 0x70, 0x0F, 0x66, 0x00, 0x00]
            ),
            0x34
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[3], &[0x3B, 0x05, 0xD4, 0x1B, 0x8B, 0x00]),
            0x4E
        );
        assert_eq!(r622gx_find(R622GX_CODE[3], &[0xC1, 0xE0, 0x07]), 0x62);
        assert_eq!(r622gx_find(R622GX_CODE[3], &[0xC1, 0xE1, 0x04]), 0x67);
        assert_eq!(r622gx_find(R622GX_CODE[3], &[0x29, 0xC1]), 0x6A);
        assert_eq!(r622gx_find(R622GX_CODE[3], &[0x30, 0xD2]), 0x78);
        assert_eq!(
            r622gx_find(R622GX_CODE[3], &[0x88, 0x94, 0x81, 0x51, 0x1C, 0x8B, 0x00]),
            0x7A
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[3], &[0x89, 0x04, 0x95, 0x98, 0x1B, 0x8B, 0x00]),
            0x89
        );
    }

    #[test]
    fn r622gx_56fbb0_recvfrom_282_bytes_gate_and_addrlen() {
        assert_eq!(R622GX_56FBB0_RECVFROM_IAT, 0x0058_E86C);
        assert_eq!(R622GX_56FBB0_RECVFROM_WORD, [0xF71C_25FF; 7]);
        assert_eq!(R622GX_56FBB0_SOCK_OFF, 0x1C);
        assert_eq!(R622GX_56FBB0_BUF_OFF, 0x28);
        assert_eq!(R622GX_56FBB0_LEN_OFF, 0x24);
        assert_eq!(R622GX_56FBB0_MODE_OFF, 0x30);
        assert_eq!(R622GX_56FBB0_FLAG_OFF, 0x3C);
        assert_eq!(R622GX_56FBB0_ADDRLEN_OFF, 0x34);
        assert_eq!(R622GX_56FBB0_PTR_OFF, 0x1C);
        assert_eq!(R622GX_56FBB0_RECV_LEN, 282);
        assert_eq!(R622GX_56FBB0_FROM_INIT, 16);
        assert_eq!(R622GX_56FBB0_FROM_OFF, 0x10);
        assert_eq!(R622GX_56FBB0_PAYLOAD_OFF, 4);

        #[derive(Clone, Copy)]
        struct In {
            recv: i32,
            mode: u32,
            flag: u8,
            guard: i32,
            first: u8,
            fromlen: u32,
            expected: u32,
        }
        fn run(s: In, log: &mut Vec<&'static str>) -> i32 {
            if s.recv <= 0 {
                return 0;
            }
            if s.mode == R622GX_56FBB0_MODE_GATE && s.flag != 0 {
                log.push("557f00");
                if s.guard != 0 {
                    return 0;
                }
            }
            if s.first == 0 || s.fromlen != s.expected {
                log.push("clear");
                return 0;
            }
            log.push("56fa60");
            1
        }
        let base = In {
            recv: 100,
            mode: 0,
            flag: 0,
            guard: 0,
            first: 1,
            fromlen: 16,
            expected: 16,
        };
        let mut log = Vec::new();
        assert_eq!(run(base, &mut log), 1);
        assert_eq!(log, vec!["56fa60"]);
        let mut log = Vec::new();
        assert_eq!(run(In { recv: 0, ..base }, &mut log), 0);
        assert!(log.is_empty());
        let mut log = Vec::new();
        assert_eq!(run(In { recv: -1, ..base }, &mut log), 0);
        let mut log = Vec::new();
        assert_eq!(
            run(
                In {
                    mode: 1,
                    flag: 1,
                    guard: 1,
                    ..base
                },
                &mut log
            ),
            0
        );
        assert_eq!(log, vec!["557f00"]);
        let mut log = Vec::new();
        assert_eq!(
            run(
                In {
                    mode: 1,
                    flag: 1,
                    guard: 0,
                    ..base
                },
                &mut log
            ),
            1
        );
        assert_eq!(log, vec!["557f00", "56fa60"]);
        let mut log = Vec::new();
        assert_eq!(run(In { first: 0, ..base }, &mut log), 0);
        assert_eq!(log, vec!["clear"]);
        let mut log = Vec::new();
        assert_eq!(
            run(
                In {
                    fromlen: 17,
                    ..base
                },
                &mut log
            ),
            0
        );
        assert_eq!(log, vec!["clear"]);
        assert_eq!(
            r622gx_find(R622GX_CODE[4], &[0xBA, 0x10, 0x00, 0x00, 0x00]),
            0x17
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[4], &[0x68, 0x1A, 0x01, 0x00, 0x00]),
            0x1C
        );
        assert_eq!(r622gx_find(R622GX_CODE[4], &[0x8D, 0x5E, 0x28]), 0x21);
        assert_eq!(r622gx_find(R622GX_CODE[4], &[0x8B, 0x4F, 0x1C]), 0x29);
        assert_eq!(
            r622gx_find(R622GX_CODE[4], &[0xE8, 0x8A, 0xEC, 0x01, 0x00]),
            0x2D
        );
        assert_eq!(r622gx_find(R622GX_CODE[4], &[0x89, 0x46, 0x24]), 0x32);
        assert_eq!(r622gx_find(R622GX_CODE[4], &[0x83, 0x7F, 0x30, 0x01]), 0x39);
        assert_eq!(r622gx_find(R622GX_CODE[4], &[0x80, 0x7F, 0x3C, 0x00]), 0x3F);
        assert_eq!(r622gx_find(R622GX_CODE[4], &[0x8B, 0x4E, 0x24]), 0x49);
        assert_eq!(
            r622gx_find(R622GX_CODE[4], &[0xE8, 0xFF, 0x82, 0xFE, 0xFF]),
            0x4C
        );
        assert_eq!(r622gx_find(R622GX_CODE[4], &[0x80, 0x38, 0x00]), 0x58);
        assert_eq!(r622gx_find(R622GX_CODE[4], &[0x3B, 0x47, 0x34]), 0x61);
        assert_eq!(r622gx_find(R622GX_CODE[4], &[0xC6, 0x00, 0x00]), 0x69);
        assert_eq!(
            r622gx_find(R622GX_CODE[4], &[0xC7, 0x46, 0x24, 0x00, 0x00, 0x00, 0x00]),
            0x6C
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[4], &[0xE8, 0x27, 0xFE, 0xFF, 0xFF]),
            0x84
        );
    }

    #[test]
    fn r622gx_460fc0_two_hel_lookups_and_4ef920_present_call() {
        assert_eq!(R622GX_460FC0_VIV_FMT_VA, 0x0059_3AF0);
        assert_eq!(R622GX_460FC0_VIV_FMT, "choppers\\%s\\%s.viv");
        assert_eq!(R622GX_460FC0_FCE_VA, 0x0059_3B0C);
        assert_eq!(R622GX_460FC0_FCE, "hel.fce");
        assert_eq!(R622GX_460FC0_SEP_VA, 0x0059_3B14);
        assert_eq!(R622GX_460FC0_SEP_BYTE, 0);
        assert_eq!(R622GX_460FC0_TGA_VA, 0x0059_3B15);
        assert_eq!(R622GX_460FC0_TGA, "hel00.tga");

        fn run(
            a2: u32,
            off_a: u32,
            size_a: u32,
            v3: u32,
            off_b: u32,
            log: &mut Vec<&'static str>,
        ) -> u32 {
            log.push("54c0b0:hel.fce");
            let v10 = a2.wrapping_add(off_a);
            log.push("545990:empty");
            log.push("548660");
            log.push("4ef280");
            log.push("54c0b0:hel00.tga");
            let v14 = a2.wrapping_add(off_b);
            log.push("4ef920");
            assert_eq!(v10, 0x1010);
            assert_eq!(v14, 0x1024);
            assert_eq!(size_a, 0x20);
            v3
        }
        let mut log = Vec::new();
        let r = run(0x1000, 0x10, 0x20, 0x1234, 0x24, &mut log);
        assert_eq!(r, 0x1234);
        assert_eq!(
            log,
            vec![
                "54c0b0:hel.fce",
                "545990:empty",
                "548660",
                "4ef280",
                "54c0b0:hel00.tga",
                "4ef920"
            ]
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[5], &[0xBA, 0x0C, 0x3B, 0x59, 0x00]),
            0x18
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[5], &[0xE8, 0xCC, 0xB0, 0x0E, 0x00]),
            0x1F
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[5], &[0xB8, 0x14, 0x3B, 0x59, 0x00]),
            0x32
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[5], &[0xE8, 0x92, 0x49, 0x0E, 0x00]),
            0x39
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[5], &[0xE8, 0x51, 0x76, 0x0E, 0x00]),
            0x4A
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[5], &[0xE8, 0x69, 0xE2, 0x08, 0x00]),
            0x52
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[5], &[0xBA, 0x15, 0x3B, 0x59, 0x00]),
            0x61
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[5], &[0xE8, 0x83, 0xB0, 0x0E, 0x00]),
            0x68
        );
        assert_eq!(r622gx_find(R622GX_CODE[5], &[0x6A, 0x00]), 0x78);
        assert_eq!(r622gx_find(R622GX_CODE[5], &[0x6A, 0x01]), 0x7D);
        assert_eq!(
            r622gx_find(R622GX_CODE[5], &[0xE8, 0xD2, 0xE8, 0x08, 0x00]),
            0x89
        );
    }

    #[test]
    fn r622gx_405630_memsets_two_tables_and_links_entity_rows() {
        assert_eq!(R622GX_405630_ZERO_A_VA, 0x005C_BC44);
        assert_eq!(R622GX_405630_ZERO_A_BYTES, 12);
        assert_eq!(R622GX_405630_ZERO_B_VA, 0x005C_BC0C);
        assert_eq!(R622GX_405630_ZERO_B_BYTES, 56);
        assert_eq!(R622GX_405630_LIST_VA, 0x0068_1DD4);
        assert_eq!(R622GX_405630_COUNT_VA, 0x0068_1DD8);
        assert_eq!(R622GX_405630_FIELD_TABLE, 0x298);
        assert_eq!(R622GX_405630_FIELD_B, 0x28C);
        assert_eq!(R622GX_405630_FIELD_C, 0x290);
        assert_eq!(R622GX_405630_ENTRY_STRIDE, 12);
        assert_eq!(R622GX_405630_COUNT, [0u32; 7]);
        assert_eq!(R622GX_405630_LIST0, [0u32; 7]);

        fn run(
            zero_a: &mut [u8],
            zero_b: &mut [u8],
            count: u32,
            objs: &[usize],
            fields: &mut Vec<[u32; 3]>,
        ) -> u32 {
            zero_a.fill(0);
            zero_b.fill(0);
            for i in 0..count as usize {
                let f = [0x5CBC44u32 + 12 * i as u32, 0, 0];
                fields[objs[i]] = f;
            }
            count
        }
        let mut za = vec![0xAAu8; 12];
        let mut zb = vec![0xAAu8; 0x38];
        let objs = [1usize, 0, 3];
        let mut fields = vec![[0xFFFF_FFFFu32; 3]; 4];
        assert_eq!(run(&mut za, &mut zb, 3, &objs, &mut fields), 3);
        assert!(za.iter().all(|&b| b == 0));
        assert!(zb.iter().all(|&b| b == 0));
        assert_eq!(fields[objs[0]], [0x005C_BC44, 0, 0]);
        assert_eq!(fields[objs[1]], [0x005C_BC44 + 12, 0, 0]);
        assert_eq!(fields[objs[2]], [0x005C_BC44 + 24, 0, 0]);
        assert_eq!(fields[2], [0xFFFF_FFFF; 3]);
        assert_eq!(0x5CBC44u32.wrapping_add(12 * 3), 0x005C_BC68);
        assert_eq!(
            r622gx_find(R622GX_CODE[6], &[0xBB, 0x0C, 0x00, 0x00, 0x00]),
            0x8
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[6], &[0xB8, 0x44, 0xBC, 0x5C, 0x00]),
            0xD
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[6], &[0xE8, 0xC7, 0x15, 0x14, 0x00]),
            0x14
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[6], &[0xBB, 0x38, 0x00, 0x00, 0x00]),
            0x19
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[6], &[0xB8, 0x0C, 0xBC, 0x5C, 0x00]),
            0x1E
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[6], &[0xE8, 0xB6, 0x15, 0x14, 0x00]),
            0x25
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[6], &[0x3B, 0x05, 0xD8, 0x1D, 0x68, 0x00]),
            0x3A
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[6], &[0x8B, 0x04, 0x85, 0xD4, 0x1D, 0x68, 0x00]),
            0x5B
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[6], &[0x89, 0x90, 0x98, 0x02, 0x00, 0x00]),
            0x62
        );
        assert_eq!(
            r622gx_find(
                R622GX_CODE[6],
                &[0xC7, 0x80, 0x8C, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]
            ),
            0x72
        );
        assert_eq!(
            r622gx_find(
                R622GX_CODE[6],
                &[0xC7, 0x80, 0x90, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]
            ),
            0x86
        );
    }

    #[test]
    fn r622gx_453c90_access_violation_message_and_filter_result() {
        assert_eq!(R622GX_453C90_BUFFER_VA, 0x0067_EC20);
        assert_eq!(R622GX_453C90_EXCEPTION_CODE, 0xC000_0005);
        assert_eq!(R622GX_453C90_WRITE_VA, 0x0059_3878);
        assert_eq!(R622GX_453C90_READ_VA, 0x0059_3880);
        assert_eq!(R622GX_453C90_WRITE, "write");
        assert_eq!(R622GX_453C90_READ, "read");
        assert_eq!(R622GX_453C90_FMT_AV_VA, 0x0059_3888);
        assert_eq!(
            R622GX_453C90_FMT_AV,
            "EXCEPTION_ACCESS_VIOLATION: %s attempted @0x%08X\n"
        );
        assert_eq!(R622GX_453C90_FMT_OTHER_VA, 0x0059_38BC);
        assert_eq!(R622GX_453C90_FMT_OTHER, "%s \n");
        assert_eq!(R622GX_453C90_FMT_AV.matches('%').count(), 2);
        assert_eq!(R622GX_453C90_FMT_OTHER.matches('%').count(), 1);

        fn run(
            a2: u32,
            a3: u32,
            code: u32,
            is_write: bool,
            addr: u32,
            other: &str,
        ) -> (i32, Option<String>) {
            if a3 != 0 {
                return (if a2 != 0 { -1 } else { 0 }, None);
            }
            let buf = if code == R622GX_453C90_EXCEPTION_CODE {
                let op = if is_write {
                    R622GX_453C90_WRITE
                } else {
                    R622GX_453C90_READ
                };
                format!(
                    "EXCEPTION_ACCESS_VIOLATION: {} attempted @0x{:08X}\n",
                    op, addr
                )
            } else {
                format!("{} \n", other)
            };
            ((a2 != 0) as i32, Some(buf))
        }
        let (ret, msg) = run(0x55, 0, 0xC000_0005, true, 0xDEAD_BEEF, "");
        assert_eq!(ret, 1);
        assert_eq!(
            msg.unwrap(),
            "EXCEPTION_ACCESS_VIOLATION: write attempted @0xDEADBEEF\n"
        );
        let (ret, msg) = run(0, 0, 0xC000_0005, false, 0x1234_5678, "");
        assert_eq!(ret, 0);
        assert_eq!(
            msg.unwrap(),
            "EXCEPTION_ACCESS_VIOLATION: read attempted @0x12345678\n"
        );
        let (ret, msg) = run(0x55, 0, 0x8000_0003, false, 0, "breakpoint");
        assert_eq!(ret, 1);
        assert_eq!(msg.unwrap(), "breakpoint \n");
        assert_eq!(run(0, 5, 0, false, 0, ""), (0, None));
        assert_eq!(run(1, 5, 0, false, 0, ""), (-1, None));
        assert_eq!(r622gx_find(R622GX_CODE[7], &[0x85, 0xDB]), 0x8);
        assert_eq!(r622gx_find(R622GX_CODE[7], &[0x85, 0xD2]), 0xC);
        assert_eq!(
            r622gx_find(R622GX_CODE[7], &[0x88, 0x25, 0x20, 0xEC, 0x67, 0x00]),
            0x23
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[7], &[0x81, 0xFB, 0x05, 0x00, 0x00, 0xC0]),
            0x2D
        );
        assert_eq!(r622gx_find(R622GX_CODE[7], &[0x8B, 0x78, 0x14]), 0x38);
        assert_eq!(
            r622gx_find(R622GX_CODE[7], &[0xB8, 0x78, 0x38, 0x59, 0x00]),
            0x40
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[7], &[0xB8, 0x80, 0x38, 0x59, 0x00]),
            0x47
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[7], &[0x68, 0x88, 0x38, 0x59, 0x00]),
            0x4D
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[7], &[0x68, 0x20, 0xEC, 0x67, 0x00]),
            0x52
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[7], &[0xE8, 0x94, 0x21, 0x0F, 0x00]),
            0x57
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[7], &[0xE8, 0x18, 0xFD, 0xFF, 0xFF]),
            0x63
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[7], &[0x68, 0xBC, 0x38, 0x59, 0x00]),
            0x69
        );
        assert_eq!(r622gx_find(R622GX_CODE[7], &[0x8B, 0x41, 0x04]), 0x7B);
        assert_eq!(
            r622gx_find(R622GX_CODE[7], &[0xE8, 0x7D, 0xFE, 0xFF, 0xFF]),
            0x7E
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[7], &[0xB8, 0x01, 0x00, 0x00, 0x00]),
            0x8E
        );
    }

    #[test]
    fn r622gx_4b8fc0_gate_and_per_category_pointer_rows() {
        assert_eq!(R622GX_4B8FC0_GATE_VA, 0x0072_9284);
        assert_eq!(R622GX_4B8FC0_GATE, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R622GX_4B8FC0_FIELD_OFF, 0x5C);
        assert_eq!(R622GX_4B8FC0_COUNT_TABLE_VA, 0x005B_9460);
        assert_eq!(R622GX_4B8FC0_ROW_TABLE_VA, 0x005B_9920);
        assert_eq!(R622GX_4B8FC0_ROW_STRIDE, 28);
        assert_eq!(R622GX_4B8FC0_SLOT_STRIDE, 4);
        assert_eq!(R622GX_4B8FC0_COUNTS, [5, 5, 7, 5, 5, 5, 24, 13]);
        assert_eq!(
            R622GX_4B8FC0_ROW0,
            [0x005B974C, 0x005B9794, 0x005B9728, 0x005B97DC, 0x005B9800]
        );
        assert_eq!(
            R622GX_4B8FC0_ROW1,
            [0x005B98B4, 0x00000000, 0x005B9728, 0x005B98D8, 0x005B98FC]
        );
        assert_eq!(
            R622GX_4B8FC0_ROW2,
            [0x005B9848, 0x005B986C, 0x005B9824, 0x005B9890, 0x005B9890, 0x005B9890, 0x005B9890]
        );
        assert_eq!(R622GX_4B8FC0_READ_OFFS, [0, 0x0C, 0x18]);
        assert_eq!(R622GX_4B8FC0_WRITE_OFFS, [4, 0x10, 0x1C]);
        assert_eq!(R622GX_4B8FC0_HASH_VA, 0x0053_47D0);
        assert_eq!(R622GX_4B8FC0_ROW1[1], 0);

        fn calls(row: &[u32]) -> usize {
            row.iter().filter(|&&p| p != 0).count() * 3
        }
        fn walk(gate: u32, input: u32, v1: usize, rows: &[&[u32]]) -> (u32, usize) {
            let mut result = input;
            let mut n = 0usize;
            if gate == 0 {
                let count = R622GX_4B8FC0_COUNTS[v1] as usize;
                let mut i = 0usize;
                loop {
                    result = count as u32;
                    if count <= i {
                        break;
                    }
                    if let Some(&p) = rows[v1].get(i) {
                        if p != 0 {
                            n += 3;
                        }
                    }
                    i += 1;
                }
            }
            (result, n)
        }
        let rows: [&[u32]; 3] = [
            &R622GX_4B8FC0_ROW0,
            &R622GX_4B8FC0_ROW1,
            &R622GX_4B8FC0_ROW2,
        ];
        assert_eq!(calls(&R622GX_4B8FC0_ROW0), 15);
        assert_eq!(calls(&R622GX_4B8FC0_ROW1), 12);
        assert_eq!(calls(&R622GX_4B8FC0_ROW2), 21);
        assert_eq!(walk(0, 0x1111, 0, &rows), (5, 15));
        assert_eq!(walk(0, 0x1111, 1, &rows), (5, 12));
        assert_eq!(walk(0, 0x1111, 2, &rows), (7, 21));
        assert_eq!(walk(1, 0x1111, 0, &rows), (0x1111, 0));
        assert_eq!(
            r622gx_find(R622GX_CODE[8], &[0x8B, 0x15, 0x84, 0x92, 0x72, 0x00]),
            0xA
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[8], &[0x0F, 0x85, 0x7B, 0x00, 0x00, 0x00]),
            0x12
        );
        assert_eq!(r622gx_find(R622GX_CODE[8], &[0x8B, 0x50, 0x5C]), 0x26);
        assert_eq!(r622gx_find(R622GX_CODE[8], &[0xC1, 0xFA, 0x10]), 0x29);
        assert_eq!(
            r622gx_find(R622GX_CODE[8], &[0x8B, 0x04, 0x55, 0x5E, 0x94, 0x5B, 0x00]),
            0x2C
        );
        assert_eq!(r622gx_find(R622GX_CODE[8], &[0xC1, 0xF8, 0x10]), 0x33);
        assert_eq!(r622gx_find(R622GX_CODE[8], &[0xC1, 0xE2, 0x02]), 0x3B);
        assert_eq!(
            r622gx_find(R622GX_CODE[8], &[0x8D, 0x04, 0xD5, 0x00, 0x00, 0x00, 0x00]),
            0x3E
        );
        assert_eq!(r622gx_find(R622GX_CODE[8], &[0x29, 0xD0]), 0x45);
        assert_eq!(
            r622gx_find(R622GX_CODE[8], &[0x8B, 0x84, 0x82, 0x20, 0x99, 0x5B, 0x00]),
            0x4C
        );
        assert_eq!(r622gx_find(R622GX_CODE[8], &[0x8B, 0x00]), 0x5F);
        assert_eq!(
            r622gx_find(R622GX_CODE[8], &[0xE8, 0xAA, 0xB7, 0x07, 0x00]),
            0x61
        );
        assert_eq!(r622gx_find(R622GX_CODE[8], &[0x66, 0x89, 0x42, 0x04]), 0x69);
        assert_eq!(r622gx_find(R622GX_CODE[8], &[0x8B, 0x40, 0x0C]), 0x70);
        assert_eq!(
            r622gx_find(R622GX_CODE[8], &[0xE8, 0x98, 0xB7, 0x07, 0x00]),
            0x73
        );
        assert_eq!(r622gx_find(R622GX_CODE[8], &[0x66, 0x89, 0x42, 0x10]), 0x7B);
        assert_eq!(r622gx_find(R622GX_CODE[8], &[0x8B, 0x40, 0x18]), 0x82);
        assert_eq!(
            r622gx_find(R622GX_CODE[8], &[0xE8, 0x86, 0xB7, 0x07, 0x00]),
            0x85
        );
        assert_eq!(r622gx_find(R622GX_CODE[8], &[0x66, 0x89, 0x42, 0x1C]), 0x8D);
    }

    #[test]
    fn r622gx_554f50_premultiplies_argb_channels_by_alpha() {
        assert_eq!(R622GX_554F50_ROUND, 0x80);
        assert_eq!(R622GX_554F50_DEN, 0xFF);
        assert_eq!(R622GX_554F50_ALPHA_SHIFT, 24);
        assert_eq!(R622GX_554F50_CHANNEL_SHIFTS, [16, 8, 0]);
        assert_eq!(R622GX_554F50_ITEM_BYTES, 4);

        fn scale(ch: u32, alpha: u32) -> u32 {
            (alpha * ch + R622GX_554F50_ROUND) / R622GX_554F50_DEN
        }
        fn blend(p: u32) -> (u32, u32) {
            let a = p >> 24;
            let r = scale((p >> 16) & 0xFF, a);
            let g = scale((p >> 8) & 0xFF, a);
            let b = scale(p & 0xFF, a);
            ((a << 24) | (r << 16) | (g << 8) | b, b)
        }
        fn blend_run(src_ptr: u32, src: &[u32], dst: &mut [u32], n: usize) -> u32 {
            if n == 0 {
                return src_ptr;
            }
            let mut ret = 0;
            for i in 0..n {
                let (o, b) = blend(src[i]);
                dst[i] = o;
                ret = b;
            }
            ret
        }
        assert_eq!(blend(0x8010_2030), (0x8008_1018, 24));
        assert_eq!(blend(0xFF11_2233), (0xFF11_2233, 0x33));
        assert_eq!(blend(0xFFFF_FFFF), (0xFFFF_FFFF, 255));
        assert_eq!(blend(0xFF00_0000), (0xFF00_0000, 0));
        assert_eq!(blend(0x0000_0000), (0, 0));
        for a in 0..=255u32 {
            assert_eq!(scale(255, a), a);
            if a == 0 {
                assert_eq!(scale(123, a), 0);
            }
            for ch in 0..=255u32 {
                let v = scale(ch, a);
                assert!(v <= 255);
                assert_eq!(v, (a * ch + 128) / 255);
            }
        }
        let src = [0xFF11_2233u32, 0x8010_2030];
        let mut dst = [0u32; 2];
        assert_eq!(blend_run(0xDEAD, &src, &mut dst, 2), 24);
        assert_eq!(dst, [0xFF11_2233, 0x8008_1018]);
        assert_eq!(blend_run(0xDEAD, &src, &mut dst, 0), 0xDEAD);
        assert_eq!(r622gx_find(R622GX_CODE[9], &[0x89, 0xC1]), 0xB);
        assert_eq!(r622gx_find(R622GX_CODE[9], &[0x85, 0xDB]), 0x11);
        assert_eq!(r622gx_find(R622GX_CODE[9], &[0xC1, 0xE8, 0x10]), 0x1D);
        assert_eq!(r622gx_find(R622GX_CODE[9], &[0xC1, 0xEB, 0x18]), 0x20);
        assert_eq!(
            r622gx_find(R622GX_CODE[9], &[0x25, 0xFF, 0x00, 0x00, 0x00]),
            0x23
        );
        assert_eq!(r622gx_find(R622GX_CODE[9], &[0x0F, 0xAF, 0xC3]), 0x28);
        assert_eq!(
            r622gx_find(R622GX_CODE[9], &[0xBD, 0xFF, 0x00, 0x00, 0x00]),
            0x2B
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[9], &[0x05, 0x80, 0x00, 0x00, 0x00]),
            0x32
        );
        assert_eq!(r622gx_find(R622GX_CODE[9], &[0xF7, 0xF5]), 0x37);
        assert_eq!(r622gx_find(R622GX_CODE[9], &[0xC1, 0xE0, 0x10]), 0x3B);
        assert_eq!(r622gx_find(R622GX_CODE[9], &[0xC1, 0xE2, 0x18]), 0x3E);
        assert_eq!(r622gx_find(R622GX_CODE[9], &[0xC1, 0xE0, 0x08]), 0x5C);
        assert_eq!(r622gx_find(R622GX_CODE[9], &[0xF7, 0xF3]), 0x77);
        assert_eq!(r622gx_find(R622GX_CODE[9], &[0x89, 0x6E, 0xFC]), 0x86);
    }

    #[test]
    fn r622gx_5660d8_ring_append_sequence_fields_and_errors() {
        assert_eq!(R622GX_5660D8_FLAG_VA, 0x009E_F370);
        assert_eq!(R622GX_5660D8_FLAG, [1u8; 7]);
        assert_eq!(R622GX_5660D8_TABLE_VA, 0x00A1_1230);
        assert_eq!(
            R622GX_5660D8_PTRS,
            [0x0536EB20, 0x029DEB20, 0x02A8EB20, 0x029FEB20, 0x029DEB20, 0x029DEB20, 0x0295EB20]
        );
        assert_eq!(R622GX_5660D8_CAPS, [300i16; 7]);
        assert_eq!(R622GX_5660D8_HEADS, [136, 126, 126, 192, 192, 241, 142]);
        assert_eq!(R622GX_5660D8_COUNTS, [120, 120, 120, 121, 121, 118, 119]);
        assert_eq!(R622GX_5660D8_TOTALS, [256, 246, 246, 313, 313, 359, 261]);
        assert_eq!(
            R622GX_5660D8_SUMS,
            [176400, 176400, 176400, 177884, 177884, 173460, 174944]
        );
        assert_eq!(R622GX_5660D8_SLOT0, [256, 246, 246, 13, 13, 59, 261]);
        assert_eq!(R622GX_5660D8_DISABLED, -10);
        assert_eq!(R622GX_5660D8_FULL, -13);
        for i in 0..7 {
            let cap = R622GX_5660D8_CAPS[i] as u32;
            let idx = (R622GX_5660D8_HEADS[i] as u32 + R622GX_5660D8_COUNTS[i] as u32) % cap;
            assert_eq!(idx, R622GX_5660D8_TOTALS[i] % cap);
            assert_eq!(R622GX_5660D8_SLOT0[i], idx);
            assert!(R622GX_5660D8_COUNTS[i] < R622GX_5660D8_CAPS[i] - 1);
        }
        assert_eq!(R622GX_5660D8_CAP_OFF, 8);
        assert_eq!(R622GX_5660D8_HEAD_OFF, 0x0A);
        assert_eq!(R622GX_5660D8_COUNT_OFF, 0x0E);
        assert_eq!(R622GX_5660D8_TOTAL_OFF, 4);
        assert_eq!(R622GX_5660D8_SUM_OFF, 0x10);
        assert_eq!(R622GX_5660D8_SLOTS_OFF, 0x28);
        assert_eq!(R622GX_5660D8_SLOT_BYTES, 12);

        fn step(
            flag: u8,
            cap: i32,
            head: i32,
            count: i32,
            total: u32,
            sum: u32,
            carry: u32,
        ) -> Result<(u32, i32, u32, u32, u32), i32> {
            if flag == 0 {
                return Err(R622GX_5660D8_DISABLED);
            }
            if count >= cap - 1 {
                return Err(R622GX_5660D8_FULL);
            }
            let idx = (head + count) % cap;
            let slot_va = (R622GX_5660D8_SLOTS_OFF as i32 + 12 * idx) as u32;
            Ok((
                total,
                count + 1,
                sum.wrapping_add(carry),
                total.wrapping_add(1),
                slot_va,
            ))
        }
        assert_eq!(step(0, 300, 0, 0, 0, 0, 1), Err(-10));
        assert_eq!(step(1, 300, 0, 299, 0, 0, 1), Err(-13));
        assert_eq!(
            step(1, 300, 136, 120, 256, 176400, 1484),
            Ok((256, 121, 177884, 257, 0x28 + 12 * 256))
        );
        assert_eq!(
            step(1, 300, 192, 121, 313, 177884, 1456),
            Ok((313, 122, 179340, 314, 0x28 + 12 * 13))
        );
        assert_eq!(0x28 + 12 * 256, 0xC28);
        assert_eq!(
            r622gx_find(R622GX_CODE[10], &[0x80, 0x3D, 0x70, 0xF3, 0x9E, 0x00, 0x00]),
            0x4
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[10], &[0xB8, 0xF6, 0xFF, 0xFF, 0xFF]),
            0xD
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[10], &[0x8B, 0x14, 0x85, 0x30, 0x12, 0xA1, 0x00]),
            0x15
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[10], &[0xE8, 0x0B, 0x58, 0xFE, 0xFF]),
            0x1C
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[10], &[0x0F, 0xBF, 0x42, 0x08]),
            0x21
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[10], &[0x0F, 0xBF, 0x5A, 0x0E]),
            0x25
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[10], &[0x0F, 0xBF, 0x42, 0x0A]),
            0x2E
        );
        assert_eq!(r622gx_find(R622GX_CODE[10], &[0x39, 0xD8]), 0x3C);
        assert_eq!(r622gx_find(R622GX_CODE[10], &[0x29, 0xD8]), 0x44);
        assert_eq!(
            r622gx_find(R622GX_CODE[10], &[0x8D, 0x1C, 0x85, 0x00, 0x00, 0x00, 0x00]),
            0x4D
        );
        assert_eq!(r622gx_find(R622GX_CODE[10], &[0x8D, 0x42, 0x28]), 0x54);
        assert_eq!(r622gx_find(R622GX_CODE[10], &[0x8B, 0x59, 0x04]), 0x59);
        assert_eq!(r622gx_find(R622GX_CODE[10], &[0x89, 0x58, 0x04]), 0x5C);
        assert_eq!(r622gx_find(R622GX_CODE[10], &[0x89, 0x58, 0x08]), 0x62);
        assert_eq!(r622gx_find(R622GX_CODE[10], &[0x89, 0x18]), 0x68);
        assert_eq!(
            r622gx_find(R622GX_CODE[10], &[0x66, 0xFF, 0x42, 0x0E]),
            0x6E
        );
        assert_eq!(r622gx_find(R622GX_CODE[10], &[0x01, 0x42, 0x10]), 0x75);
        assert_eq!(r622gx_find(R622GX_CODE[10], &[0xFF, 0x42, 0x04]), 0x7E);
        assert_eq!(
            r622gx_find(R622GX_CODE[10], &[0xE8, 0xBE, 0x57, 0xFE, 0xFF]),
            0x81
        );
        assert_eq!(r622gx_find(R622GX_CODE[10], &[0x89, 0xC8]), 0x86);
        assert_eq!(
            r622gx_find(R622GX_CODE[10], &[0xE8, 0xB4, 0x57, 0xFE, 0xFF]),
            0x8B
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[10], &[0xB8, 0xF3, 0xFF, 0xFF, 0xFF]),
            0x90
        );
    }

    #[test]
    fn r622gx_49abe0_copies_804_byte_record_into_ten_slots() {
        assert_eq!(R622GX_49ABE0_GLOBAL_VA, 0x0072_B3E8);
        assert_eq!(
            R622GX_49ABE0_PTRS,
            [0x052FE840, 0x0296E840, 0x02A1E840, 0x0298E840, 0x0296E840, 0x0296E840, 0x028EE840]
        );
        assert_eq!(R622GX_49ABE0_FIRST_DWORD, [10u32; 7]);
        assert_eq!(R622GX_49ABE0_SECOND_DWORD, [4, 4, 4, 4, 4, 3, 3]);
        assert_eq!(R622GX_49ABE0_RECORD_BYTES, 804);
        assert_eq!(R622GX_49ABE0_RECORD_BYTES, R622GX_49ABE0_RECORD_DWORDS * 4);
        assert_eq!(R622GX_49ABE0_SLOTS, 10);
        assert_eq!(R622GX_49ABE0_LAST_SLOT, 9);
        assert_eq!(R622GX_49ABE0_LOCK_ARG, 4);

        fn dest(count: u32) -> (usize, bool, u32) {
            if count == R622GX_49ABE0_SLOTS {
                (
                    R622GX_49ABE0_LAST_SLOT as usize,
                    false,
                    4 + 804 * R622GX_49ABE0_LAST_SLOT,
                )
            } else {
                (count as usize, true, 4 + 804 * count)
            }
        }
        assert_eq!(dest(10), (9, false, 4 + 804 * 9));
        assert_eq!(dest(3), (3, true, 4 + 804 * 3));
        assert_eq!(4 + 804 * 9, 7240);
        assert_eq!(4 + 804 * 3, 2416);
        let mut slots: Vec<Option<u32>> = vec![Some(0); 10];
        let mut last_ret = 0u32;
        for i in 0..10 {
            let p = slots[i];
            if p.is_none() {
                last_ret = 0;
                break;
            }
            slots[i] = Some(i as u32);
            last_ret = i as u32;
        }
        assert_eq!(last_ret, 9);
        assert_eq!(
            slots.iter().map(|s| s.unwrap()).collect::<Vec<_>>(),
            (0..10).collect::<Vec<u32>>()
        );
        let slots: Vec<Option<u32>> = vec![Some(0), None, Some(0)];
        let mut ret = 0u32;
        for i in 0..10 {
            if i >= slots.len() || slots[i].is_none() {
                ret = 0;
                break;
            }
            ret = i as u32;
        }
        assert_eq!(ret, 0);
        assert_eq!(
            r622gx_find(R622GX_CODE[11], &[0xB8, 0x04, 0x00, 0x00, 0x00]),
            0xA
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[11], &[0xE8, 0x4C, 0xFD, 0xFF, 0xFF]),
            0xF
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[11], &[0xA1, 0xE8, 0xB3, 0x72, 0x00]),
            0x14
        );
        assert_eq!(r622gx_find(R622GX_CODE[11], &[0x83, 0xFA, 0x0A]), 0x1B);
        assert_eq!(
            r622gx_find(R622GX_CODE[11], &[0xB8, 0x09, 0x00, 0x00, 0x00]),
            0x20
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[11], &[0xE8, 0x46, 0xFE, 0xFF, 0xFF]),
            0x25
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[11], &[0xB9, 0xC9, 0x00, 0x00, 0x00]),
            0x2D
        );
        assert_eq!(r622gx_find(R622GX_CODE[11], &[0xF3, 0xA5]), 0x38);
        assert_eq!(
            r622gx_find(R622GX_CODE[11], &[0x69, 0xCA, 0x24, 0x03, 0x00, 0x00]),
            0x3C
        );
        assert_eq!(r622gx_find(R622GX_CODE[11], &[0xFF, 0x00]), 0x57);
        assert_eq!(
            r622gx_find(R622GX_CODE[11], &[0xE8, 0xFB, 0xFC, 0xFF, 0xFF]),
            0x60
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[11], &[0x83, 0x7D, 0xFC, 0x0A]),
            0x68
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[11], &[0xE8, 0xFA, 0xFD, 0xFF, 0xFF]),
            0x71
        );
        assert_eq!(r622gx_find(R622GX_CODE[11], &[0x8B, 0x55, 0xF8]), 0x82);
        assert_eq!(r622gx_find(R622GX_CODE[11], &[0xC2, 0x24, 0x03]), 0x96);
    }

    #[test]
    fn r622gx_4c2c00_mode_switch_and_postgame_flow_order() {
        assert_eq!(R622GX_4C2C00_MODE_VA, 0x007C_4BF4);
        assert_eq!(R622GX_4C2C00_EXTRA_VA, 0x007C_4C9C);
        assert_eq!(R622GX_4C2C00_BE4_VA, 0x007C_4BE4);
        assert_eq!(R622GX_4C2C00_FLAG_VA, 0x008A_DA84);
        assert_eq!(R622GX_4C2C00_MODE, [0u32; 7]);
        assert_eq!(R622GX_4C2C00_EXTRA, [0u32; 7]);
        assert_eq!(R622GX_4C2C00_BE4, [0u32; 7]);
        assert_eq!(R622GX_4C2C00_FLAG, [1u32; 7]);
        assert_eq!(R622GX_4C2C00_POSTGAME, "postgame");
        assert_eq!(R622GX_4C2C00_POSTGAME.len(), 8);

        fn choose(mode: u32, extra: u32) -> u32 {
            if mode < 1 {
                R622GX_4C2C00_SEL_0
            } else if mode == 1 {
                if extra == 0 {
                    R622GX_4C2C00_SEL_1_ZERO
                } else {
                    R622GX_4C2C00_SEL_1_NONZERO
                }
            } else if mode == 2 {
                R622GX_4C2C00_SEL_2
            } else {
                R622GX_4C2C00_SEL_DEFAULT
            }
        }
        assert_eq!(choose(0, 0), 4);
        assert_eq!(choose(1, 0), 2);
        assert_eq!(choose(1, 1), 3);
        assert_eq!(choose(2, 0), 1);
        assert_eq!(choose(3, 0), 4);
        fn run(mode: u32, extra: u32, v3: u32, log: &mut Vec<String>) -> u32 {
            log.push("4c27c0".into());
            log.push("be4=0".into());
            log.push("8ada84=1".into());
            log.push(format!("526480:{}", choose(mode, extra)));
            log.push("526480:0".into());
            log.push("4927b0:postgame".into());
            log.push("526660".into());
            log.push("497dd0".into());
            log.push("8ada84=0".into());
            log.push("4c2820".into());
            v3
        }
        let mut log = Vec::new();
        assert_eq!(run(0, 0, 0x55AA, &mut log), 0x55AA);
        assert_eq!(
            log.iter().map(|s| s.as_str()).collect::<Vec<_>>(),
            vec![
                "4c27c0",
                "be4=0",
                "8ada84=1",
                "526480:4",
                "526480:0",
                "4927b0:postgame",
                "526660",
                "497dd0",
                "8ada84=0",
                "4c2820"
            ]
        );
        assert_eq!(log.len(), 10);
        assert_eq!(
            r622gx_find(R622GX_CODE[12], &[0xE8, 0xB2, 0xFB, 0xFF, 0xFF]),
            0x9
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[12], &[0xA1, 0xF4, 0x4B, 0x7C, 0x00]),
            0x15
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[12], &[0x89, 0x15, 0xE4, 0x4B, 0x7C, 0x00]),
            0x1A
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[12], &[0x89, 0x0D, 0x84, 0xDA, 0x8A, 0x00]),
            0x20
        );
        assert_eq!(r622gx_find(R622GX_CODE[12], &[0x39, 0xC8]), 0x26);
        assert_eq!(r622gx_find(R622GX_CODE[12], &[0x83, 0xF8, 0x02]), 0x2C);
        assert_eq!(
            r622gx_find(R622GX_CODE[12], &[0x83, 0x3D, 0x9C, 0x4C, 0x7C, 0x00, 0x00]),
            0x33
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[12], &[0xB8, 0x02, 0x00, 0x00, 0x00]),
            0x3C
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[12], &[0xB8, 0x03, 0x00, 0x00, 0x00]),
            0x43
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[12], &[0xE8, 0x33, 0x38, 0x06, 0x00]),
            0x48
        );
        assert_eq!(r622gx_find(R622GX_CODE[12], &[0x89, 0xC8]), 0x4F);
        assert_eq!(
            r622gx_find(R622GX_CODE[12], &[0xE8, 0x2A, 0x38, 0x06, 0x00]),
            0x51
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[12], &[0xB8, 0x04, 0x00, 0x00, 0x00]),
            0x58
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[12], &[0xE8, 0x1E, 0x38, 0x06, 0x00]),
            0x5D
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[12], &[0xE8, 0x17, 0x38, 0x06, 0x00]),
            0x64
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[12], &[0xB8, 0xAC, 0x8C, 0x59, 0x00]),
            0x6B
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[12], &[0xE8, 0x3B, 0xFB, 0xFC, 0xFF]),
            0x70
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[12], &[0xE8, 0xE3, 0x39, 0x06, 0x00]),
            0x78
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[12], &[0xE8, 0x4C, 0x51, 0xFD, 0xFF]),
            0x7F
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[12], &[0x89, 0x35, 0x84, 0xDA, 0x8A, 0x00]),
            0x84
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[12], &[0xE8, 0x91, 0xFB, 0xFF, 0xFF]),
            0x8A
        );
        assert_eq!(r622gx_find(R622GX_CODE[12], &[0x89, 0xEC]), 0x92);
    }

    #[test]
    fn r622gx_407f30_three_lcg_steps_seed_dump_outputs_and_state() {
        assert_eq!(R622GX_407F30_STATE_VA, 0x0068_9DBC);
        assert_eq!(R622GX_407F30_MUL_VA, 0x005B_2C48);
        assert_eq!(R622GX_407F30_SEED_VA, 0x005B_2C44);
        assert_eq!(R622GX_407F30_BIAS_VA, 0x0085_3B5C);
        assert_eq!(
            R622GX_407F30_S44,
            [46487, 46667, 20007, 43415, 30511, 4168396545, 59935]
        );
        assert_eq!(
            R622GX_407F30_S48,
            [81753235, 83969625, 84042093, 112316563, 112377093, 1, 179530453]
        );
        assert_eq!(R622GX_407F30_ADD, [559, 466, 468, 669, 674, 0, 470]);
        assert_eq!(
            R622GX_407F30_DBC,
            [2900538775, 1780135499, 747195943, 526231959, 266630959, 0, 2095049247]
        );
        assert_eq!(R622GX_407F30_LOOP, 3);
        assert_eq!(R622GX_407F30_RESULT_TAG, 2);
        assert_eq!(R622GX_407F30_FIELD_INDEX, 12);
        assert_eq!(R622GX_407F30_RECORD_STRIDE, 39);
        assert_eq!(R622GX_407F30_FIELD_INDEX * 4, 0x30);
        assert_eq!(R622GX_407F30_RECORD_STRIDE * 4, 156);

        fn run(s44: u32, s48: u32, add: i32, dbc: u32, out: &mut [i32; 3]) -> u32 {
            let mut c44 = s44;
            let mut v1 = dbc;
            for i in 0..3 {
                v1 = s48.wrapping_mul(c44);
                c44 = v1 & 0xFFFF;
                let x = (v1 & 0x00FF_FF00) >> 8;
                out[i] = ((((30u32.wrapping_mul(x)) >> 16) << 6) as i32) + 0x140 + add;
            }
            v1
        }
        for i in 0..7 {
            let mut out = [0i32; 3];
            let v1 = run(
                R622GX_407F30_S44[i],
                R622GX_407F30_S48[i],
                R622GX_407F30_ADD[i],
                R622GX_407F30_DBC[i],
                &mut out,
            );
            assert_eq!(out, R622GX_407F30_OUTS[i], "dump {i}");
            assert_eq!(v1, R622GX_407F30_FINAL[i], "dump {i}");
        }
        assert_eq!(R622GX_407F30_OUTS[0], [1263, 1967, 2735]);
        assert_eq!(R622GX_407F30_OUTS[5], [1152, 320, 320]);
        assert_eq!(R622GX_407F30_FINAL[5], 44801);
        let mut result = [0i32; 3 * 39];
        for i in 0..3 {
            result[39 * i + 12] = R622GX_407F30_OUTS[0][i];
        }
        assert_eq!(result[12], 1263);
        assert_eq!(result[39 + 12], 1967);
        assert_eq!(result[78 + 12], 2735);
        assert_eq!(result[13], 0);
        assert_eq!(R622GX_407F30_RESULT_TAG, 2);
        assert_eq!(
            r622gx_find(R622GX_CODE[13], &[0x8B, 0x1D, 0xBC, 0x9D, 0x68, 0x00]),
            0xA
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[13], &[0x83, 0x7D, 0xFC, 0x03]),
            0x20
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[13], &[0x8B, 0x3D, 0x48, 0x2C, 0x5B, 0x00]),
            0x26
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[13], &[0x8B, 0x1D, 0x44, 0x2C, 0x5B, 0x00]),
            0x2C
        );
        assert_eq!(r622gx_find(R622GX_CODE[13], &[0x0F, 0xAF, 0xDF]), 0x32);
        assert_eq!(
            r622gx_find(R622GX_CODE[13], &[0x25, 0xFF, 0xFF, 0x00, 0x00]),
            0x37
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[13], &[0xA3, 0x44, 0x2C, 0x5B, 0x00]),
            0x3C
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[13], &[0x25, 0x00, 0xFF, 0xFF, 0x00]),
            0x43
        );
        assert_eq!(r622gx_find(R622GX_CODE[13], &[0xC1, 0xE8, 0x08]), 0x48);
        assert_eq!(r622gx_find(R622GX_CODE[13], &[0xC1, 0xE0, 0x04]), 0x4F);
        assert_eq!(r622gx_find(R622GX_CODE[13], &[0x29, 0xD0]), 0x52);
        assert_eq!(r622gx_find(R622GX_CODE[13], &[0xC1, 0xE8, 0x10]), 0x54);
        assert_eq!(r622gx_find(R622GX_CODE[13], &[0xC1, 0xE0, 0x06]), 0x57);
        assert_eq!(
            r622gx_find(R622GX_CODE[13], &[0x8B, 0x0D, 0x5C, 0x3B, 0x85, 0x00]),
            0x5A
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[13], &[0x05, 0x40, 0x01, 0x00, 0x00]),
            0x60
        );
        assert_eq!(r622gx_find(R622GX_CODE[13], &[0x89, 0x48, 0x30]), 0x7E);
        assert_eq!(
            r622gx_find(R622GX_CODE[13], &[0xC7, 0x00, 0x02, 0x00, 0x00, 0x00]),
            0x86
        );
        assert_eq!(
            r622gx_find(R622GX_CODE[13], &[0x89, 0x1D, 0xBC, 0x9D, 0x68, 0x00]),
            0x8C
        );
    }
}
