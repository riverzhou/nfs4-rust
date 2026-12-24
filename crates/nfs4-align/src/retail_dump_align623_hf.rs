//! Round 623 Batch HF -- dump-numeric alignment of 14 T1 functions (181-184 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`, `gstatecheck2`,
//! `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! 13/14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`);
//! `sub_51E530` is identical in 6/7 and the `pause` dump carries a 5-byte
//! `E9 rel32` detour at its entry (`R623HF_51E530_PAUSE_HOOK`).

#![allow(dead_code)]

pub const R623HF_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R623HF_NAMES: [&str; 14] = [
    "sub_4DE2C0",
    "sub_503040",
    "sub_51E530",
    "sub_524100",
    "sub_549B64",
    "sub_4290B0",
    "sub_4380E0",
    "sub_444FD0",
    "sub_491100",
    "sub_4C6480",
    "sub_4F7B90",
    "sub_528C20",
    "sub_49FD00",
    "sub_403CD0",
];

pub const R623HF_EAS: [u32; 14] = [
    0x004DE2C0, 0x00503040, 0x0051E530, 0x00524100, 0x00549B64, 0x004290B0, 0x004380E0, 0x00444FD0,
    0x00491100, 0x004C6480, 0x004F7B90, 0x00528C20, 0x0049FD00, 0x00403CD0,
];

pub const R623HF_SIZES: [u16; 14] = [
    181, 181, 181, 181, 181, 182, 182, 182, 182, 182, 182, 182, 183, 184,
];

pub const R623HF_CODE_SHA256: [&str; 14] = [
    "0fa688a956677bd61c03fa81ce10f6b0a30437ca2bc03c0b9bf3216a4a6d5443",
    "b7cc4ad32e94d82a36981a5c29b0ab82b83a01908641ac4a50ee5b5ee212f07b",
    "369bf1d440c4cac23776d486419ed19fb0844eefca1eb9b98507ba6a238816cb",
    "0d1c62cea3ecaea697c54ff4bc522135a8a5e56b6407f6f79c78ca7809fb3671",
    "646f7dfea5d28d84027389ea657ef84139a8d33f1a679cfb8c60d5b595a9ae8a",
    "56ba8578b5a2d24822c4403c72148019f4f41c475cebaedbddc256ebce31f8cc",
    "c569b554aac82b5f71d66a1d23a9ad7e1fb5a9a3b807532b74f4de455cf6aaae",
    "387306f99923d7d4ae308afec473ecd9fa8bdeeadf4be46762cd4293f5d219f6",
    "904c7d421ebd76c371f5d5f1e6cee9c3a9a01be41173ef419b9a5d637cb34aa1",
    "88b5e3fb9524ec5df60927185d04a61740013d23ec70fdd878f3f7505850cc87",
    "d938e8c59d5299750344105f011e231dc70ce90c47317b9b0cf0f78a22686991",
    "495861b0e414168bf470db7554fd5db78f5c9b4e0056dd7aa4a0fc2024353366",
    "62d7cd2fd1b6d9413afe5848200f1735844dbbbeb4aaf100b78bbd92c47f1ceb",
    "635cb4d1e733dba0f55e39662d5557aed4f2c42ac1effe272f35bd02b5a838e6",
];

pub const R623HF_CODE_FNV64: [u64; 14] = [
    0x583620F8F32C00AE,
    0xA80F0F02BA93E8AB,
    0x39B619F0962CA238,
    0x397A53BA4B6FDF49,
    0x111D06AA7747050F,
    0x84209F71337BCD23,
    0x80C94C3D850E9BC6,
    0x1E9E68865CF90B85,
    0x0791CDF6EC840CF2,
    0x45E421508ADBBEC0,
    0xD09C2489FDBDD1D9,
    0x2AF7AF6687A7937B,
    0x8E6944C51C086BF8,
    0x508B4394C1C04DB6,
];

pub const R623HF_CODE: [&[u8]; 14] = [
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF4, 0xE8, 0xAF, 0x0B,
        0xFF, 0xFF, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x48, 0x89, 0x45, 0xF8, 0x8B,
        0x45, 0xFC, 0x83, 0x78, 0x20, 0x00, 0x75, 0x19, 0x6A, 0x01, 0x6A, 0x03, 0xD9, 0x45, 0xF8,
        0x83, 0xEC, 0x04, 0xD9, 0x1C, 0x24, 0x8B, 0x45, 0xF4, 0xE8, 0x95, 0xFC, 0xFF, 0xFF, 0x89,
        0xEC, 0x5D, 0xC3, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x4C, 0x83, 0xF8, 0x03, 0x77, 0x67, 0xFF,
        0x24, 0x85, 0xAC, 0xE2, 0x4D, 0x00, 0x6A, 0x01, 0x6A, 0x02, 0xD9, 0x45, 0xF8, 0x83, 0xEC,
        0x04, 0xD9, 0x1C, 0x24, 0x8B, 0x45, 0xF4, 0xE8, 0x6A, 0xFC, 0xFF, 0xFF, 0x89, 0xEC, 0x5D,
        0xC3, 0x6A, 0x01, 0x6A, 0x01, 0xD9, 0x45, 0xF8, 0x83, 0xEC, 0x04, 0xD9, 0x1C, 0x24, 0x8B,
        0x45, 0xF4, 0xE8, 0x51, 0xFC, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0xC3, 0x6A, 0x01, 0x6A, 0x00,
        0xD9, 0x45, 0xF8, 0x83, 0xEC, 0x04, 0xD9, 0x1C, 0x24, 0x8B, 0x45, 0xF4, 0xE8, 0x38, 0xFC,
        0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0xC3, 0x6A, 0x00, 0x6A, 0x03, 0xD9, 0x45, 0xF8, 0x83, 0xEC,
        0x04, 0xD9, 0x1C, 0x24, 0x8B, 0x45, 0xF4, 0xE8, 0x1F, 0xFC, 0xFF, 0xFF, 0x89, 0xEC, 0x5D,
        0xC3,
    ],
    &[
        0x56, 0x57, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x08, 0x04, 0x00, 0x00, 0x89, 0x45, 0xEC, 0x89,
        0x55, 0xE0, 0x89, 0x5D, 0xE4, 0x89, 0x4D, 0xE8, 0x8B, 0x45, 0xE4, 0x89, 0x45, 0xFC, 0x8B,
        0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x8B, 0x75, 0xEC, 0x8D, 0xBD, 0xF8, 0xFB, 0xFF, 0xFF, 0x57,
        0x8A, 0x06, 0x88, 0x07, 0x3C, 0x00, 0x74, 0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02, 0x88,
        0x47, 0x01, 0x83, 0xC7, 0x02, 0x3C, 0x00, 0x75, 0xE8, 0x5F, 0x8B, 0x45, 0xE8, 0x89, 0x45,
        0xF4, 0xBA, 0x77, 0xBE, 0x59, 0x00, 0x8D, 0x85, 0xF8, 0xFB, 0xFF, 0xFF, 0xE8, 0xD4, 0xE5,
        0x04, 0x00, 0x89, 0x45, 0xF0, 0x83, 0x7D, 0xF0, 0x00, 0x74, 0x3E, 0x83, 0x7D, 0xF4, 0x00,
        0x74, 0x38, 0x8D, 0x45, 0xF8, 0x50, 0x68, 0x7D, 0xBE, 0x59, 0x00, 0x8B, 0x45, 0xF0, 0x50,
        0xE8, 0x5B, 0xA9, 0x04, 0x00, 0x83, 0xC4, 0x0C, 0x83, 0xF8, 0x01, 0x75, 0x25, 0x8B, 0x45,
        0xF8, 0x8B, 0x55, 0xE0, 0x89, 0x02, 0x8B, 0x45, 0xE0, 0x83, 0x45, 0xE0, 0x04, 0x8B, 0x45,
        0xF4, 0xFF, 0x4D, 0xF4, 0xBA, 0x80, 0xBE, 0x59, 0x00, 0x31, 0xC0, 0xEB, 0xB4, 0x8B, 0x45,
        0xF4, 0x85, 0xC0, 0x74, 0x05, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5F, 0x5E,
        0xC3,
    ],
    &[
        0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x20, 0x89, 0x45, 0xE0, 0x89, 0x55, 0xE4, 0x89,
        0x5D, 0xE8, 0x89, 0x4D, 0xEC, 0x8D, 0x45, 0xFC, 0x8D, 0x4D, 0xF8, 0x8D, 0x5D, 0xF4, 0x50,
        0x8D, 0x55, 0xF0, 0xB8, 0x90, 0x3A, 0x85, 0x00, 0xE8, 0x45, 0xBA, 0xFF, 0xFF, 0x8B, 0x55,
        0xE0, 0x0F, 0xAF, 0x55, 0xF8, 0xB9, 0x80, 0x02, 0x00, 0x00, 0x89, 0xD0, 0xC1, 0xFA, 0x1F,
        0xF7, 0xF9, 0x89, 0x45, 0xE0, 0x8B, 0x55, 0xE4, 0x8B, 0x5D, 0xF8, 0x0F, 0xAF, 0xD3, 0x89,
        0xD0, 0xC1, 0xFA, 0x1F, 0xF7, 0xF9, 0x89, 0x45, 0xE4, 0x8B, 0x55, 0xE8, 0x8B, 0x75, 0xF8,
        0x0F, 0xAF, 0xD6, 0x89, 0xD0, 0xC1, 0xFA, 0x1F, 0xF7, 0xF9, 0x89, 0x45, 0xE8, 0x8B, 0x55,
        0xEC, 0x8B, 0x7D, 0xF8, 0x0F, 0xAF, 0xD7, 0x89, 0xD0, 0xC1, 0xFA, 0x1F, 0xF7, 0xF9, 0x89,
        0x45, 0xEC, 0x6A, 0x00, 0x8B, 0x45, 0x10, 0x50, 0x8B, 0x45, 0xE4, 0x03, 0x45, 0xEC, 0x50,
        0x8B, 0x45, 0xE0, 0x50, 0x8B, 0x45, 0xE4, 0x03, 0x45, 0xEC, 0x50, 0x8B, 0x45, 0xE0, 0x03,
        0x45, 0xE8, 0x8B, 0x4D, 0xE4, 0x8B, 0x5D, 0xE0, 0x03, 0x5D, 0xE8, 0x8B, 0x55, 0xE4, 0x50,
        0x8B, 0x45, 0xE0, 0xE8, 0x93, 0xF6, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0xC2, 0x04,
        0x00,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x2C, 0x89, 0x45, 0xFC, 0x8B, 0x45,
        0xFC, 0x8B, 0x90, 0xE8, 0x01, 0x00, 0x00, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x01,
        0xD0, 0x8B, 0x04, 0xC5, 0xE0, 0xEB, 0x87, 0x00, 0x8B, 0x55, 0xFC, 0x8B, 0x8A, 0x78, 0x07,
        0x00, 0x00, 0x39, 0xC8, 0x75, 0x04, 0x31, 0xC8, 0xEB, 0x76, 0x8B, 0x1D, 0xB4, 0xE3, 0x87,
        0x00, 0x53, 0xFF, 0x15, 0xF0, 0xF4, 0x58, 0x00, 0x8B, 0x45, 0xFC, 0x8B, 0x90, 0xE8, 0x01,
        0x00, 0x00, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xBB, 0x28, 0x00, 0x00,
        0x00, 0xC1, 0xE0, 0x03, 0x8D, 0x55, 0xD4, 0x05, 0xBC, 0xEB, 0x87, 0x00, 0xE8, 0xF5, 0x44,
        0x02, 0x00, 0x8B, 0x35, 0xB4, 0xE3, 0x87, 0x00, 0x56, 0xFF, 0x15, 0xD0, 0xF5, 0x58, 0x00,
        0x8B, 0x45, 0xFC, 0x8B, 0x80, 0xE8, 0x01, 0x00, 0x00, 0xBA, 0xBC, 0xE3, 0x87, 0x00, 0xC1,
        0xE0, 0x07, 0x01, 0xC2, 0x8D, 0x45, 0xD4, 0xE8, 0xED, 0x0D, 0x00, 0x00, 0x8B, 0x45, 0xFC,
        0x8B, 0x90, 0xE8, 0x01, 0x00, 0x00, 0xC1, 0xE2, 0x07, 0x8B, 0x45, 0xF8, 0x89, 0x82, 0x38,
        0xE4, 0x87, 0x00, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5E, 0x5A, 0x59, 0x5B,
        0xC3,
    ],
    &[
        0x53, 0x51, 0x56, 0x89, 0xC3, 0x89, 0xD0, 0xE8, 0x2C, 0xF5, 0xFF, 0xFF, 0x89, 0xC2, 0x83,
        0xFB, 0xFF, 0x75, 0x4C, 0x21, 0xD0, 0x89, 0xC1, 0x89, 0xC2, 0x89, 0xC6, 0x81, 0xE1, 0xFF,
        0x00, 0x00, 0x00, 0x81, 0xE2, 0x00, 0xFF, 0x00, 0x00, 0x81, 0xE6, 0x00, 0x00, 0xFF, 0x00,
        0x83, 0xFB, 0xFF, 0x75, 0x02, 0x31, 0xF6, 0x85, 0xC9, 0x74, 0x2B, 0x85, 0xD2, 0x74, 0x27,
        0xF6, 0xC1, 0x08, 0x74, 0x28, 0xB8, 0x08, 0x00, 0x00, 0x00, 0xF6, 0xC6, 0x08, 0x74, 0x3D,
        0x80, 0xCC, 0x08, 0xF7, 0xC6, 0x00, 0x00, 0x02, 0x00, 0x74, 0x05, 0x0D, 0x00, 0x00, 0x02,
        0x00, 0x5E, 0x59, 0x5B, 0xC3, 0x89, 0xD8, 0xEB, 0xB0, 0x31, 0xC0, 0x5E, 0x59, 0x5B, 0xC3,
        0xF6, 0xC1, 0x02, 0x74, 0x07, 0xB8, 0x02, 0x00, 0x00, 0x00, 0xEB, 0xD1, 0xF6, 0xC1, 0x04,
        0x74, 0x07, 0xB8, 0x04, 0x00, 0x00, 0x00, 0xEB, 0xC5, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xEB,
        0xBE, 0xF6, 0xC6, 0x10, 0x74, 0x05, 0x80, 0xCC, 0x10, 0xEB, 0xBC, 0xF6, 0xC6, 0x04, 0x74,
        0x05, 0x80, 0xCC, 0x04, 0xEB, 0xB2, 0xF6, 0xC6, 0x20, 0x74, 0x05, 0x80, 0xCC, 0x20, 0xEB,
        0xA8, 0xF6, 0xC6, 0x02, 0x74, 0x05, 0x80, 0xCC, 0x02, 0xEB, 0x9E, 0x80, 0xCC, 0x01, 0xEB,
        0x99,
    ],
    &[
        0x53, 0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xEC, 0x89, 0x55, 0xF0, 0x8B,
        0x45, 0xF0, 0x8B, 0x00, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x0F, 0x84, 0x90, 0x00,
        0x00, 0x00, 0x8B, 0x45, 0xFC, 0x83, 0xB8, 0x30, 0x03, 0x00, 0x00, 0x00, 0x0F, 0x84, 0x80,
        0x00, 0x00, 0x00, 0x8B, 0x1D, 0xE0, 0xE5, 0x5A, 0x00, 0x8B, 0x55, 0xFC, 0x83, 0xC2, 0x14,
        0x8B, 0x45, 0xFC, 0x83, 0xC0, 0x08, 0xE8, 0x29, 0xE4, 0xFF, 0xFF, 0x89, 0x45, 0xF4, 0x83,
        0x7D, 0xF4, 0x00, 0x7C, 0x60, 0x83, 0x3D, 0xEC, 0x4B, 0x7C, 0x00, 0x01, 0x75, 0x14, 0x83,
        0x7D, 0xEC, 0x00, 0x74, 0x07, 0xB8, 0x00, 0xC0, 0x00, 0x00, 0xEB, 0x17, 0xB8, 0xFF, 0x3F,
        0x00, 0x00, 0xEB, 0x10, 0x8B, 0x55, 0xFC, 0xB8, 0x24, 0xEF, 0x5C, 0x00, 0x83, 0xC2, 0x08,
        0xE8, 0x23, 0x02, 0x00, 0x00, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x50, 0x8B, 0x45, 0xF0,
        0x8B, 0x50, 0x08, 0x8B, 0x4D, 0xF4, 0x52, 0x8B, 0x45, 0xF0, 0xBB, 0x40, 0x00, 0x00, 0x00,
        0xBA, 0x41, 0x00, 0x00, 0x00, 0x8B, 0x40, 0x0C, 0xE8, 0x7D, 0x4C, 0x00, 0x00, 0x8B, 0x45,
        0xF0, 0x8B, 0x40, 0x0C, 0xC6, 0x80, 0x98, 0xEF, 0x5C, 0x00, 0x01, 0x89, 0xEC, 0x5D, 0x59,
        0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x81, 0xEC, 0x94, 0x00, 0x00, 0x00, 0x81, 0xED, 0x82, 0x00, 0x00, 0x00,
        0x89, 0x45, 0x6E, 0x89, 0x55, 0x72, 0x89, 0x5D, 0x5A, 0x89, 0x4D, 0x5E, 0x8B, 0x45, 0x72,
        0x89, 0x45, 0x7E, 0xD9, 0x05, 0xC5, 0x28, 0x59, 0x00, 0xDB, 0x45, 0x7E, 0xD8, 0xC9, 0xD9,
        0x5D, 0x6A, 0x8B, 0x45, 0x5A, 0x89, 0x45, 0x7E, 0xDB, 0x45, 0x7E, 0xD8, 0xC9, 0xD9, 0x5D,
        0x76, 0x8B, 0x45, 0x6E, 0x89, 0x45, 0x7E, 0xDB, 0x45, 0x7E, 0xDE, 0xC9, 0xD9, 0x5D, 0x7A,
        0xD9, 0x45, 0x7A, 0xD9, 0xE8, 0xDE, 0xE1, 0xD9, 0x5D, 0x66, 0xD9, 0x45, 0x76, 0xD9, 0xE0,
        0xD8, 0x4D, 0x66, 0xD9, 0x45, 0x6A, 0xD9, 0xE0, 0xD8, 0x4D, 0x7A, 0xDE, 0xC1, 0xD9, 0x5D,
        0x62, 0xD9, 0x45, 0x62, 0x83, 0xEC, 0x04, 0x8D, 0x45, 0xEE, 0xD9, 0x1C, 0x24, 0xE8, 0x55,
        0xEB, 0x10, 0x00, 0x8B, 0x45, 0x5A, 0x89, 0x45, 0x7E, 0x83, 0xEC, 0x04, 0xDB, 0x45, 0x7E,
        0x8D, 0x45, 0x36, 0xD9, 0x1C, 0x24, 0xE8, 0x3E, 0xEB, 0x10, 0x00, 0x8B, 0x55, 0x5E, 0x8D,
        0x5D, 0x12, 0x8D, 0x45, 0xEE, 0xE8, 0x60, 0x38, 0x11, 0x00, 0x8B, 0x5D, 0x5E, 0x8D, 0x55,
        0x36, 0x8D, 0x45, 0x12, 0xE8, 0x52, 0x38, 0x11, 0x00, 0x8D, 0xA5, 0x82, 0x00, 0x00, 0x00,
        0x5D, 0xC3,
    ],
    &[
        0x53, 0x51, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x20, 0x89, 0x45, 0xE0, 0x89, 0x55, 0xE4,
        0x31, 0xD2, 0x89, 0x55, 0xF0, 0x89, 0x55, 0xF4, 0x8D, 0x45, 0xF0, 0x8B, 0x55, 0xE4, 0x50,
        0x8D, 0x4D, 0xF4, 0xA1, 0x5C, 0x1A, 0x66, 0x00, 0x31, 0xDB, 0xE8, 0xB3, 0x70, 0x10, 0x00,
        0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x75, 0x07, 0xB8, 0xFF, 0xFF, 0xFF, 0xFF, 0xEB,
        0x72, 0xA1, 0x5C, 0x1A, 0x66, 0x00, 0x8B, 0x55, 0xF4, 0x01, 0xC2, 0x89, 0x55, 0xEC, 0x8B,
        0x55, 0xF0, 0xBB, 0x10, 0x00, 0x00, 0x00, 0xB8, 0xCC, 0x2F, 0x59, 0x00, 0xE8, 0x64, 0x09,
        0x10, 0x00, 0x89, 0x45, 0xE8, 0x83, 0x7D, 0xE8, 0x00, 0x75, 0x0C, 0xB8, 0xFF, 0xFF, 0xFF,
        0xFF, 0x89, 0xEC, 0x5D, 0x5F, 0x59, 0x5B, 0xC3, 0x8B, 0x5D, 0xF0, 0x8B, 0x55, 0xE8, 0x8B,
        0x45, 0xEC, 0xE8, 0x11, 0x36, 0x10, 0x00, 0x8B, 0x45, 0xE0, 0x8B, 0x80, 0x18, 0x02, 0x00,
        0x00, 0x8B, 0x78, 0x14, 0x8B, 0x5D, 0xF0, 0x8B, 0x55, 0xE8, 0x8B, 0x45, 0xE0, 0x57, 0x8B,
        0x80, 0x74, 0x04, 0x00, 0x00, 0x31, 0xC9, 0xE8, 0x0E, 0xE4, 0x0B, 0x00, 0x89, 0x45, 0xF8,
        0x8B, 0x45, 0xE8, 0xE8, 0xB3, 0x0A, 0x10, 0x00, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5F, 0x59,
        0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0xA1, 0x9C, 0x93, 0x72, 0x00, 0x66, 0x8B, 0x40,
        0x18, 0x89, 0x45, 0xFC, 0xEB, 0x17, 0x8B, 0x45, 0xF0, 0xE8, 0x73, 0x13, 0x00, 0x00, 0x89,
        0x45, 0xF4, 0x83, 0x7D, 0xF4, 0x00, 0x75, 0x58, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x0F,
        0xBF, 0x55, 0xFC, 0x8D, 0x04, 0xD5, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1, 0xE0, 0x02,
        0x29, 0xD0, 0x83, 0x3C, 0xC5, 0x34, 0xDB, 0x68, 0x00, 0x00, 0x0F, 0x84, 0x65, 0x00, 0x00,
        0x00, 0x0F, 0xBF, 0x55, 0xFC, 0x8D, 0x04, 0xD5, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1,
        0xE0, 0x02, 0x29, 0xD0, 0xBA, 0x34, 0xDB, 0x68, 0x00, 0xC1, 0xE0, 0x03, 0x01, 0xC2, 0x89,
        0x55, 0xF8, 0x8B, 0x45, 0xF8, 0xE8, 0x1D, 0x8F, 0x01, 0x00, 0x89, 0x45, 0xF0, 0x83, 0x7D,
        0xF0, 0x00, 0x75, 0x99, 0xEB, 0xA8, 0x8B, 0x45, 0xF0, 0xE8, 0xDA, 0xDE, 0xFE, 0xFF, 0x89,
        0x45, 0xEC, 0x83, 0x7D, 0xEC, 0x00, 0x75, 0x02, 0xEB, 0x95, 0xE8, 0xBA, 0x39, 0x07, 0x00,
        0x85, 0xC0, 0x74, 0x02, 0xEB, 0x8A, 0x83, 0x3D, 0xE4, 0x3C, 0x7C, 0x00, 0x01, 0x75, 0x81,
        0x8B, 0x45, 0xF8, 0x80, 0x48, 0x08, 0x01, 0xE9, 0x75, 0xFF, 0xFF, 0xFF, 0x89, 0xEC, 0x5D,
        0x5A, 0xC3,
    ],
    &[
        0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xFC, 0x8B, 0x55, 0x20,
        0x8D, 0x34, 0x95, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD6, 0xC1, 0xE6, 0x02, 0x01, 0xD6, 0xA1,
        0xA4, 0xF1, 0x64, 0x00, 0xC1, 0xE6, 0x02, 0x8D, 0x7D, 0xF0, 0x01, 0xC6, 0xA5, 0xA5, 0xA5,
        0xD9, 0x45, 0x14, 0xD8, 0x65, 0xF0, 0xD9, 0x5D, 0x14, 0xD9, 0x45, 0x18, 0xD8, 0x65, 0xF4,
        0xD9, 0x5D, 0x18, 0xD9, 0x45, 0x1C, 0xD8, 0x65, 0xF8, 0xD9, 0x5D, 0x1C, 0x8B, 0x45, 0x20,
        0x8B, 0x55, 0xFC, 0x66, 0x89, 0x42, 0x02, 0x8B, 0x45, 0x24, 0x8B, 0x55, 0xFC, 0x66, 0x89,
        0x02, 0xD9, 0x45, 0x14, 0xD8, 0x0D, 0xF9, 0x8D, 0x59, 0x00, 0x83, 0xEC, 0x04, 0xDB, 0x1C,
        0x24, 0x58, 0x89, 0xC2, 0xC1, 0xFA, 0x08, 0x8B, 0x45, 0xFC, 0x66, 0x89, 0x50, 0x04, 0xD9,
        0x45, 0x18, 0xD8, 0x0D, 0xF9, 0x8D, 0x59, 0x00, 0x83, 0xEC, 0x04, 0xDB, 0x1C, 0x24, 0x58,
        0xC1, 0xF8, 0x08, 0x8B, 0x55, 0xFC, 0x66, 0x89, 0x42, 0x06, 0xD9, 0x45, 0x1C, 0xD8, 0x0D,
        0xF9, 0x8D, 0x59, 0x00, 0x83, 0xEC, 0x04, 0xDB, 0x1C, 0x24, 0x58, 0x89, 0xC2, 0xC1, 0xFA,
        0x08, 0x8B, 0x45, 0xFC, 0x66, 0x89, 0x50, 0x08, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0xC2,
        0x14, 0x00,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0x3D, 0x6C, 0x5D, 0x82, 0x00, 0x00,
        0x0F, 0x84, 0x9A, 0x00, 0x00, 0x00, 0xBB, 0x12, 0x00, 0x00, 0x00, 0xB8, 0x42, 0x47, 0x5B,
        0x00, 0x31, 0xD2, 0xE8, 0x5A, 0xF0, 0x04, 0x00, 0x31, 0xFF, 0x31, 0xC9, 0xBA, 0x01, 0x00,
        0x00, 0x00, 0x89, 0x0D, 0xD4, 0x31, 0x5B, 0x00, 0x66, 0x89, 0x3D, 0xFE, 0x44, 0x5B, 0x00,
        0x66, 0x89, 0x3D, 0x02, 0x45, 0x5B, 0x00, 0x66, 0x89, 0x3D, 0xE6, 0x44, 0x5B, 0x00, 0x66,
        0x89, 0x3D, 0x46, 0x45, 0x5B, 0x00, 0x31, 0xDB, 0x66, 0x89, 0x15, 0x48, 0x47, 0x5B, 0x00,
        0x66, 0x89, 0x1D, 0x28, 0x47, 0x5B, 0x00, 0x66, 0x89, 0x15, 0xA0, 0x45, 0x5B, 0x00, 0x89,
        0xD6, 0x66, 0x89, 0x15, 0xA2, 0x45, 0x5B, 0x00, 0x66, 0x89, 0x1D, 0xA4, 0x45, 0x5B, 0x00,
        0x66, 0x89, 0x1D, 0x68, 0x45, 0x5B, 0x00, 0x30, 0xD2, 0x89, 0xF3, 0x66, 0x89, 0x15, 0x6A,
        0x45, 0x5B, 0x00, 0x66, 0x89, 0x1D, 0x6C, 0x45, 0x5B, 0x00, 0x89, 0xD8, 0x31, 0xDE, 0x66,
        0x89, 0x1D, 0xE4, 0x44, 0x5B, 0x00, 0x66, 0x89, 0x35, 0x00, 0x45, 0x5B, 0x00, 0x66, 0xA3,
        0x04, 0x45, 0x5B, 0x00, 0x66, 0xA3, 0x44, 0x45, 0x5B, 0x00, 0x5D, 0x5F, 0x5E, 0x5A, 0x59,
        0x5B, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0xBA, 0x00, 0x2C, 0x01, 0x00, 0xB8, 0x6C, 0xF7, 0x87, 0x00,
        0xE8, 0x58, 0xF0, 0x01, 0x00, 0xBA, 0xC0, 0x5D, 0x00, 0x00, 0xB8, 0x6C, 0x23, 0x89, 0x00,
        0xE8, 0x49, 0xF0, 0x01, 0x00, 0xF6, 0x05, 0xC0, 0x87, 0x82, 0x00, 0x08, 0x74, 0x35, 0xB2,
        0x7F, 0xB0, 0x3F, 0x30, 0xED, 0x88, 0x15, 0x52, 0xF7, 0x5B, 0x00, 0x88, 0x15, 0x51, 0xF7,
        0x5B, 0x00, 0x88, 0x15, 0x50, 0xF7, 0x5B, 0x00, 0x88, 0x15, 0x57, 0xF7, 0x5B, 0x00, 0x88,
        0x2D, 0x56, 0xF7, 0x5B, 0x00, 0xA2, 0x55, 0xF7, 0x5B, 0x00, 0x88, 0x15, 0x54, 0xF7, 0x5B,
        0x00, 0x88, 0x15, 0x53, 0xF7, 0x5B, 0x00, 0x83, 0x3D, 0xE4, 0x4C, 0x7C, 0x00, 0x04, 0x75,
        0x1C, 0x30, 0xD2, 0x88, 0x15, 0x2A, 0xFA, 0x5B, 0x00, 0x88, 0x15, 0x29, 0xFA, 0x5B, 0x00,
        0x88, 0x15, 0x28, 0xFA, 0x5B, 0x00, 0x88, 0x15, 0x2B, 0xFA, 0x5B, 0x00, 0xEB, 0x1D, 0x30,
        0xC9, 0xB0, 0x7F, 0x88, 0x0D, 0x2A, 0xFA, 0x5B, 0x00, 0xA2, 0x29, 0xFA, 0x5B, 0x00, 0xB4,
        0xFF, 0x88, 0x0D, 0x2B, 0xFA, 0x5B, 0x00, 0x88, 0x25, 0x28, 0xFA, 0x5B, 0x00, 0xBA, 0x80,
        0x00, 0x00, 0x00, 0xB8, 0x2C, 0x81, 0x89, 0x00, 0xE8, 0xBA, 0xEF, 0x01, 0x00, 0x5D, 0x5A,
        0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x10, 0x01, 0x00, 0x00, 0x89,
        0x45, 0xFC, 0x31, 0xD2, 0x89, 0x55, 0xF8, 0x8B, 0x5D, 0xF8, 0xFF, 0x45, 0xF8, 0xBA, 0x30,
        0x00, 0x00, 0x00, 0xB8, 0x7D, 0x7A, 0x59, 0x00, 0xFF, 0x55, 0xFC, 0x31, 0xDB, 0x89, 0x5D,
        0xF0, 0xEB, 0x47, 0x8B, 0x45, 0xF4, 0xFF, 0x45, 0xF4, 0x8D, 0xBD, 0xF0, 0xFE, 0xFF, 0xFF,
        0x29, 0xC9, 0x49, 0x31, 0xC0, 0xF2, 0xAE, 0xF7, 0xD1, 0x49, 0x3B, 0x4D, 0xF4, 0x76, 0x0D,
        0x8B, 0x45, 0xF4, 0x80, 0xAC, 0x28, 0xF0, 0xFE, 0xFF, 0xFF, 0x09, 0xEB, 0xD8, 0x8B, 0x5D,
        0xF8, 0xFF, 0x45, 0xF8, 0x8B, 0x45, 0xF0, 0x8B, 0x14, 0x85, 0xC4, 0x85, 0x5B, 0x00, 0x8D,
        0x85, 0xF0, 0xFE, 0xFF, 0xFF, 0xFF, 0x55, 0xFC, 0x8B, 0x45, 0xF0, 0xFF, 0x45, 0xF0, 0x83,
        0x7D, 0xF0, 0x16, 0x7D, 0x31, 0x8B, 0x45, 0xF0, 0x8D, 0xBD, 0xF0, 0xFE, 0xFF, 0xFF, 0x8B,
        0x34, 0x85, 0x6C, 0x85, 0x5B, 0x00, 0x57, 0x8A, 0x06, 0x88, 0x07, 0x3C, 0x00, 0x74, 0x10,
        0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02, 0x88, 0x47, 0x01, 0x83, 0xC7, 0x02, 0x3C, 0x00, 0x75,
        0xE8, 0x5F, 0x31, 0xC0, 0x89, 0x45, 0xF4, 0xEB, 0x88, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A,
        0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45,
        0xF8, 0x8B, 0x90, 0xC8, 0x06, 0x00, 0x00, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x01,
        0xD0, 0xC1, 0xE0, 0x04, 0x83, 0xB8, 0x64, 0xF3, 0x87, 0x00, 0x00, 0x0F, 0x85, 0x77, 0x00,
        0x00, 0x00, 0x8B, 0x45, 0xF8, 0xF6, 0x80, 0xC8, 0x06, 0x00, 0x00, 0x01, 0x74, 0x09, 0xC7,
        0x45, 0xFC, 0x06, 0x00, 0x00, 0x00, 0xEB, 0x07, 0xC7, 0x45, 0xFC, 0x07, 0x00, 0x00, 0x00,
        0x83, 0x3D, 0xF0, 0x4C, 0x7C, 0x00, 0x00, 0x74, 0x0D, 0xB8, 0x0E, 0x00, 0x00, 0x00, 0x8B,
        0x7D, 0xFC, 0x29, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x0D, 0x5C, 0x3B, 0x85, 0x00, 0x8B, 0x5D,
        0xFC, 0x8B, 0x45, 0xF8, 0x8B, 0x90, 0xF8, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0x8B, 0x80,
        0xC8, 0x06, 0x00, 0x00, 0xE8, 0xBF, 0x2D, 0x12, 0x00, 0x8B, 0x45, 0xF8, 0x3B, 0x05, 0x08,
        0x1D, 0x66, 0x00, 0x75, 0x0A, 0xB8, 0x10, 0x00, 0x00, 0x00, 0xE8, 0xEA, 0xB3, 0x02, 0x00,
        0x8B, 0x5D, 0xF8, 0x8B, 0x45, 0xF8, 0xBA, 0x10, 0x00, 0x00, 0x00, 0xE8, 0x8A, 0x58, 0x00,
        0x00, 0x8B, 0x45, 0xF8, 0x80, 0x88, 0xC5, 0x06, 0x00, 0x00, 0x08, 0x89, 0xEC, 0x5D, 0x5F,
        0x5A, 0x59, 0x5B, 0xC3,
    ],
];

pub const R623HF_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[
        (0x0C, 0x004CEE80),
        (0x36, 0x004DDF90),
        (0x61, 0x004DDF90),
        (0x7A, 0x004DDF90),
        (0x93, 0x004DDF90),
        (0xAC, 0x004DDF90),
    ],
    &[(0x57, 0x00551670), (0x78, 0x0054DA18)],
    &[(0x26, 0x00519FA0), (0xA8, 0x0051DC70)],
    &[(0x66, 0x00548660), (0x8E, 0x00524F80)],
    &[(0x07, 0x0054909C)],
    &[(0x42, 0x00427520), (0x78, 0x00429350), (0x9E, 0x0042DDD0)],
    &[
        (0x76, 0x00546CB0),
        (0x8D, 0x00546CB0),
        (0x9B, 0x0054B9E0),
        (0xA9, 0x0054B9E0),
    ],
    &[
        (0x28, 0x0054C0B0),
        (0x57, 0x00545990),
        (0x7A, 0x00548660),
        (0x9D, 0x00503480),
        (0xA8, 0x00545B30),
    ],
    &[
        (0x18, 0x00492490),
        (0x6E, 0x004AA090),
        (0x81, 0x0047F060),
        (0x91, 0x00504B50),
    ],
    &[],
    &[(0x21, 0x00546C10)],
    &[(0x0F, 0x00547C8C), (0x1E, 0x00547C8C), (0xAD, 0x00547C8C)],
    &[],
    &[(0x7C, 0x00526B10), (0x91, 0x0042F150), (0xA1, 0x00409600)],
];

// ---- shared: code shape tests helpers (inside `mod tests`) ----

// ===========================================================================
// sub_4DE2C0 @ 0x004DE2C0  (181 B)
// ===========================================================================
// v4 = sub_4CEE80(a1); f = *(f32 *)(v4+0x48); if *(u32 *)(v4+0x20) == 0:
//   sub_4DDF90(a1, f, 3, 1); else switch (*(u32 *)(v4+0x4C)):
//   0 -> (3, 0), 1 -> (0, 1), 2 -> (1, 1), 3 -> (2, 1); else return that mode.
pub const R623HF_4DE2C0_GET_PTR: u32 = 0x004C_EE80;
pub const R623HF_4DE2C0_DRAW: u32 = 0x004D_DF90;
pub const R623HF_4DE2C0_FIELD_F_OFF: u32 = 0x48;
pub const R623HF_4DE2C0_FLAG_OFF: u32 = 0x20;
pub const R623HF_4DE2C0_MODE_OFF: u32 = 0x4C;
pub const R623HF_4DE2C0_JUMP_TABLE_VA: u32 = 0x004D_E2AC;
pub const R623HF_4DE2C0_JUMP_TABLE: [u32; 4] = [0x004D_E35C, 0x004D_E343, 0x004D_E32A, 0x004D_E311];
/// `(mode value, draw-mode arg, draw-flag arg)`
pub const R623HF_4DE2C0_CASES: [(u32, u32, u32); 4] = [(0, 3, 0), (1, 0, 1), (2, 1, 1), (3, 2, 1)];
pub const R623HF_4DE2C0_NULL_FLAG_CASE: (u32, u32) = (3, 1);

// ===========================================================================
// sub_503040 @ 0x00503040  (181 B)
// ===========================================================================
// stack copy `src` (0x408-byte frame, two-byte copy loop) -> strtok(delims)
// -> sscanf("%f") per token into the caller's dword array; up to `count` tokens.
// Returns 0 iff exactly `count` floats were parsed (count==0 returns 0).
pub const R623HF_503040_FRAME: u32 = 0x408;
pub const R623HF_503040_DELIM1_VA: u32 = 0x0059_BE77;
pub const R623HF_503040_FMT_VA: u32 = 0x0059_BE7D;
pub const R623HF_503040_DELIM2_VA: u32 = 0x0059_BE80;
pub const R623HF_503040_DELIM: &[u8] = b", \t\n\r\0";
pub const R623HF_503040_FMT: &[u8] = b"%f\0";
pub const R623HF_503040_STRTOK: u32 = 0x0055_1670;
pub const R623HF_503040_SSCANF: u32 = 0x0054_DA18;
pub const R623HF_503040_OK: i32 = 0;
pub const R623HF_503040_FAIL: i32 = 1;

// ===========================================================================
// sub_51E530 @ 0x0051E530  (181 B; pause entry is a 5-byte detour)
// ===========================================================================
// sub_519FA0(copy of 4-dword window at 0x853A90, &v9, &v11, &v10, &v12)
// copies window[0..3] verbatim; the second output v11 is window[2].
// Ten sub_51DC70 args built from `v11 * aN / 640` (640 = 0x280).
pub const R623HF_51E530_VIEW_VA: u32 = 0x0085_3A90;
pub const R623HF_51E530_VIEW: [[u32; 4]; 7] = [
    [0, 0, 0x0F00, 0x0870],
    [0, 0, 0x0F00, 0x0870],
    [0, 0, 0x0F00, 0x0870],
    [0, 0, 0x0F00, 0x0870],
    [0, 0, 0x0F00, 0x0870],
    [0, 0, 0x0280, 0x01E0],
    [0, 0, 0x0F00, 0x0870],
];
/// `window[2]` is the scale word (3840 = 6*640 in 6/7, 640 in dialog).
pub const R623HF_51E530_SCALE: [u32; 7] = [3840, 3840, 3840, 3840, 3840, 640, 3840];
pub const R623HF_51E530_DIVISOR: u32 = 640;
pub const R623HF_51E530_RESOLVE: u32 = 0x0051_9FA0;
pub const R623HF_51E530_EMIT: u32 = 0x0051_DC70;
pub const R623HF_51E530_PAUSE_HOOK: [u8; 5] = [0xE9, 0xCF, 0x40, 0xD1, 0x0B];
pub const R623HF_51E530_PAUSE_TARGET: u32 = 0x0C23_2604;
pub const R623HF_51E530_PAUSE_SHA256: &str =
    "102385c6f5f96752b3ca628355fa397e989ae2106066fa868401683be7856b29";
pub const R623HF_51E530_PAUSE_FNV64: u64 = 0x2936_7355_3670_72F4;
pub const R623HF_51E530_TAIL_SHA256: &str =
    "be97a8f08d99ab8adf57bb33aa243cc008d3ccfb31826211bc24a25f9736892b";

// ===========================================================================
// sub_524100 @ 0x00524100  (181 B)
// ===========================================================================
// idx = obj[0x1E8]; table at 0x87EBE0 is 40-byte records; if table[idx].dword[0]
// == obj[0x778] return value^value (0). Otherwise enter CS at 0x87E3B4,
// copy 0x28 bytes from stack local into 0x87EBBC+40*idx, leave CS, call
// 0x524F80 converting local into 0x87E3BC+128*idx, store the local result at
// 0x87E438+128*idx and return 1.
pub const R623HF_524100_TABLE_VA: u32 = 0x0087_EBE0;
pub const R623HF_524100_TABLE_STRIDE: u32 = 40;
pub const R623HF_524100_TABLE_FIELD0: [u32; 7] = [0; 7];
pub const R623HF_524100_OBJ_INDEX_OFF: u32 = 0x1E8;
pub const R623HF_524100_OBJ_VALUE_OFF: u32 = 0x778;
pub const R623HF_524100_LOCAL_LEN: u32 = 0x28;
pub const R623HF_524100_COPY_BASE: u32 = 0x0087_EBBC;
pub const R623HF_524100_CONVERT_BASE: u32 = 0x0087_E3BC;
pub const R623HF_524100_RESULT_BASE: u32 = 0x0087_E438;
pub const R623HF_524100_RESULT_STRIDE: u32 = 128;
pub const R623HF_524100_CS_PTR_VA: u32 = 0x0087_E3B4;
pub const R623HF_524100_CS_PTRS: [u32; 7] = [
    0x00B4_0D20,
    0x001F_0D20,
    0x001F_0D20,
    0x028F_0D20,
    0x001F_0D20,
    0,
    0x001F_0D20,
];
pub const R623HF_524100_CS_ENTER_IAT_VA: u32 = 0x0058_F4F0;
pub const R623HF_524100_CS_LEAVE_IAT_VA: u32 = 0x0058_F5D0;
pub const R623HF_524100_RESULT_FIRST: [u32; 7] = [0; 7];
pub const R623HF_524100_CALL_COPY: u32 = 0x0054_8660;
pub const R623HF_524100_CALL_CONVERT: u32 = 0x0052_4F80;

// ===========================================================================
// sub_549B64 @ 0x00549B64  (181 B)
// ===========================================================================
// v = current & (mask == -1 ? current : mask); v6 = mask==-1 ? 0 : v & 0xFF0000.
// Low byte priority 8,2,4,1; high-byte (dh) priority 8,0x10,4,0x20,2,1 at
// <<8; bit 17 (0x20000) of v6 sets 0x20000. Zero low byte or zero second byte
// returns 0.
pub const R623HF_549B64_CURRENT: u32 = 0x0054_909C;
pub const R623HF_549B64_ALL: i32 = -1;
pub const R623HF_549B64_LOW_BITS: [u32; 4] = [8, 2, 4, 1];
pub const R623HF_549B64_HIGH_BITS: [u32; 6] = [0x800, 0x1000, 0x400, 0x2000, 0x200, 0x100];
pub const R623HF_549B64_THIRD_MASK: u32 = 0x0002_0000;

// ===========================================================================
// sub_4290B0 @ 0x004290B0  (182 B)
// ===========================================================================
// a2[0] null or a2[0]+0x330 == 0 -> return a2[0]. Probe 427520(obj+8,obj+0x14,
// *(u32*)0x5AE5E0); negative -> return probe. Level 0x7C4BEC==1 -> a1!=0 ?
// 49152 : 0x3FFF, else 429350(0x5CEF24, obj+8). 42DDD0(a2[2], v3), then
// byte_5CEF98[a2[3]] = 1 and return a2[3].
pub const R623HF_4290B0_OBJ_PROBE_GATE_OFF: u32 = 0x330;
pub const R623HF_4290B0_PROBE: u32 = 0x0042_7520;
pub const R623HF_4290B0_FALLBACK: u32 = 0x0042_9350;
pub const R623HF_4290B0_APPLY: u32 = 0x0042_DDD0;
pub const R623HF_4290B0_PTR_5AE5E0_VA: u32 = 0x005A_E5E0;
pub const R623HF_4290B0_PTR_5AE5E0: [u32; 7] = [
    0x0066_1DAC,
    0x0066_1DAC,
    0x0066_1DAC,
    0x0066_1DAC,
    0x0066_1DAC,
    0x005C_EF84,
    0x0066_1DAC,
];
pub const R623HF_4290B0_THIS_5CEF24: u32 = 0x005C_EF24;
pub const R623HF_4290B0_LEVEL_VA: u32 = 0x007C_4BEC;
pub const R623HF_4290B0_LEVEL: [u32; 7] = [0; 7];
pub const R623HF_4290B0_SCALE_A1_NZ: u32 = 49_152;
pub const R623HF_4290B0_SCALE_A1_Z: u32 = 0x3FFF;
pub const R623HF_4290B0_TAG_VA: u32 = 0x005C_EF98;
pub const R623HF_4290B0_TAG_BYTES: [[u8; 8]; 7] = [
    [0, 0, 0, 0, 1, 1, 1, 1],
    [0, 0, 0, 0, 1, 1, 1, 1],
    [0, 0, 0, 0, 1, 1, 1, 1],
    [0, 0, 0, 0, 1, 1, 1, 0],
    [0, 0, 0, 0, 1, 1, 1, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 1, 1, 1, 1],
];

// ===========================================================================
// sub_4380E0 @ 0x004380E0  (182 B)
// ===========================================================================
// unit = *(f32*)0x5928C5 = 2^-16. v14=a2*unit, v17=a4*unit, v18=a1*unit,
// v13=1-v18, v12=-v17*v13 - v14*v18; 546CB0(v12), 546CB0((float)a4),
// 54B9E0(a3, ...), 54B9E0(..., ...).
pub const R623HF_4380E0_UNIT_VA: u32 = 0x0059_28C5;
pub const R623HF_4380E0_UNIT_BITS: u32 = 0x3780_0000;
pub const R623HF_4380E0_UNIT: f32 = 1.525_878_906_25e-5;
pub const R623HF_4380E0_CONVERT: u32 = 0x0054_6CB0;
pub const R623HF_4380E0_APPLY: u32 = 0x0054_B9E0;

// ===========================================================================
// sub_444FD0 @ 0x00444FD0  (182 B)
// ===========================================================================
// meta[0]=meta[1]=0; acquire = 54C0B0(*(u32*)0x661A5C, ...), zero -> -1;
// alloc = 545990(0x592FCC, meta[0], 0x10), zero -> -1; 548660(...);
// meta[2] = 503480(*(u32*)(a1+0x474), ..., ecx=0, ebx=meta[0],
//                 *(u32*)(*(u32*)(a1+0x218)+0x14)); 545B30(alloc); return 0.
pub const R623HF_444FD0_FMT_VA: u32 = 0x0059_2FCC;
pub const R623HF_444FD0_FMT_HEAD: [u8; 16] = [
    0x00, 0x25, 0x73, 0x70, 0x25, 0x64, 0x00, 0x25, 0x73, 0x70, 0x00, 0x25, 0x73, 0x2E, 0x74, 0x78,
];
pub const R623HF_444FD0_PTR_VA: u32 = 0x0066_1A5C;
pub const R623HF_444FD0_PTR: [u32; 7] = [0; 7];
pub const R623HF_444FD0_A1_218: u32 = 0x218;
pub const R623HF_444FD0_A1_474: u32 = 0x474;
pub const R623HF_444FD0_NEST_14: u32 = 0x14;
pub const R623HF_444FD0_ACQUIRE: u32 = 0x0054_C0B0;
pub const R623HF_444FD0_ALLOC: u32 = 0x0054_5990;
pub const R623HF_444FD0_COPY: u32 = 0x0054_8660;
pub const R623HF_444FD0_MAP: u32 = 0x0050_3480;
pub const R623HF_444FD0_RELEASE: u32 = 0x0054_5B30;
pub const R623HF_444FD0_FRAME: u32 = 0x20;
pub const R623HF_444FD0_MALLOC_LEN: u32 = 0x10;

// ===========================================================================
// sub_491100 @ 0x00491100  (182 B)
// ===========================================================================
// i = i16[*(u32*)0x72939C + 24]; scan dword rows at 0x68DB34 stride 280:
// while row[0] != 0: r=4AA090(&row); if r && 492490()!=0: v=47F060(r);
// if v && 504B50(v)==0 && 7C3CE4==1: row[2] |= 1; ++i. Return 35*i at the
// zero row.
pub const R623HF_491100_STATE_PTR_VA: u32 = 0x0072_939C;
pub const R623HF_491100_STATE_PTRS: [u32; 7] = [
    0x0068_C870,
    0x0068_C870,
    0x0068_C870,
    0x0068_C870,
    0x0068_C870,
    0x0068_C8D0,
    0x0068_C870,
];
pub const R623HF_491100_START_WORD: [u16; 7] = [0, 0, 0, 0, 0, 41, 0];
pub const R623HF_491100_TABLE_VA: u32 = 0x0068_DB34;
pub const R623HF_491100_ROW_STRIDE: u32 = 280;
pub const R623HF_491100_RET_SCALE: i32 = 35;
pub const R623HF_491100_NONZERO_ROWS: [u16; 7] = [13, 13, 13, 13, 13, 15, 13];
pub const R623HF_491100_ZERO_INDEX: [u16; 7] = [13, 13, 13, 13, 13, 67, 13];
pub const R623HF_491100_RETURNS: [u16; 7] = [455, 455, 455, 455, 455, 2345, 455];
pub const R623HF_491100_ROW0: [[u32; 3]; 7] = [
    [4, 0, 72],
    [4, 0, 72],
    [4, 0, 72],
    [4, 0, 72],
    [4, 0, 72],
    [6, 0, 64],
    [4, 0, 72],
];
/// Dialog starts at row 41; rows 41..66 are nonzero and row 67 is the
/// terminator (35*67 = 2345).
pub const R623HF_491100_DIALOG_ROW41: [u32; 3] = [3, 0, 192];
pub const R623HF_491100_DIALOG_ROW42: [u32; 3] = [6, 0, 192];
pub const R623HF_491100_FLAG_VA: u32 = 0x007C_3CE4;
pub const R623HF_491100_FLAG: [u32; 7] = [0; 7];
pub const R623HF_491100_RESOLVE: u32 = 0x004A_A090;
pub const R623HF_491100_GATE: u32 = 0x0049_2490;
pub const R623HF_491100_LOOKUP: u32 = 0x0047_F060;
pub const R623HF_491100_TEST: u32 = 0x0050_4B50;

// ===========================================================================
// sub_4C6480 @ 0x004C6480  (182 B)
// ===========================================================================
// record = *(u32*)0x64F1A4 + 84*a5; copy first 3 f32; d = (a2,a3,a4) - record;
// result[0]=a6 (word), result[1]=a5 (word); result[2..4] = ((int)(d*65536)>>8)
// as signed low words. flt_598DF9 = 65536.0 = 0x47800000.
pub const R623HF_4C6480_TABLE_VA: u32 = 0x0064_F1A4;
pub const R623HF_4C6480_TABLE_PTRS: [u32; 7] = [
    0x05C3_702C,
    0x032A_702C,
    0x0335_702C,
    0x032C_702C,
    0x032A_702C,
    0,
    0x0322_702C,
];
pub const R623HF_4C6480_RECORD_STRIDE: u32 = 84;
pub const R623HF_4C6480_SCALE_VA: u32 = 0x0059_8DF9;
pub const R623HF_4C6480_SCALE_BITS: u32 = 0x4780_0000;
pub const R623HF_4C6480_SCALE: f32 = 65_536.0;
/// First 4 records of the shared 84-byte record table in 6/7 dumps (dialog has
/// a null table pointer).
pub const R623HF_4C6480_RECORDS: [[u32; 3]; 4] = [
    [0xBF66_E200, 0xBD4B_D000, 0x3FF3_C880],
    [0x4031_5480, 0xBD74_E000, 0xBF63_ED00],
    [0x40CE_30C0, 0xBD8F_0000, 0xC06B_DAC0],
    [0x4122_3290, 0xBD83_8800, 0xC0CE_7440],
];

// ===========================================================================
// sub_4F7B90 @ 0x004F7B90  (182 B)
// ===========================================================================
// if *(u32*)0x825D6C != 0: 546C10(0x5B4742, 0, 0x12) clears 18 bytes, then
// dword_5B31D4=0 and 16 word stores (table below); returns 1.
// If the gate is 0 the body is skipped and eax is unchanged.
pub const R623HF_4F7B90_GATE_VA: u32 = 0x0082_5D6C;
pub const R623HF_4F7B90_GATE: [u32; 7] = [0; 7];
pub const R623HF_4F7B90_CLEAR: u32 = 0x0054_6C10;
pub const R623HF_4F7B90_CLEAR_VA: u32 = 0x005B_4742;
pub const R623HF_4F7B90_CLEAR_LEN: u32 = 0x12;
pub const R623HF_4F7B90_DWORD_VA: u32 = 0x005B_31D4;
pub const R623HF_4F7B90_DWORD_BEFORE: [u32; 7] = [1; 7];
pub const R623HF_4F7B90_WORD_VAS: [u32; 16] = [
    0x005B_44E4,
    0x005B_44E6,
    0x005B_44FE,
    0x005B_4500,
    0x005B_4502,
    0x005B_4504,
    0x005B_4544,
    0x005B_4546,
    0x005B_4568,
    0x005B_456A,
    0x005B_456C,
    0x005B_45A0,
    0x005B_45A2,
    0x005B_45A4,
    0x005B_4728,
    0x005B_4748,
];
pub const R623HF_4F7B90_WORDS_BEFORE: [[u16; 16]; 7] = [
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 308, 1],
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 308, 1],
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 308, 1],
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 308, 1],
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 308, 1],
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 308, 1],
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 308, 1],
];
pub const R623HF_4F7B90_WORDS_AFTER: [u16; 16] = [1, 0, 0, 0, 0, 1, 1, 0, 0, 0, 1, 1, 1, 0, 0, 1];
pub const R623HF_4F7B90_CLEAR_BEFORE: [u16; 9] = [1, 1, 1, 1, 1, 1, 1, 0, 0];
pub const R623HF_4F7B90_CLEAR_AFTER: [u16; 9] = [0, 0, 0, 1, 0, 0, 0, 0, 0];

// ===========================================================================
// sub_528C20 @ 0x00528C20  (182 B)
// ===========================================================================
// 547C8C(0x87F76C, 0x12C00); 547C8C(0x89236C, 0x5DC0); 547C8C(0x89812C, 0x80).
// if *(u32*)0x8287C0 & 8: 8 bytes at 0x5BF750 = [7f,7f,7f,7f,7f,3f,00,7f].
// if *(u32*)0x7C4CE4 == 4: 4 bytes at 0x5BFA28 = 0 else [ff,7f,00,00].
pub const R623HF_528C20_CLEARS: [(u32, u32); 3] = [
    (0x0087_F76C, 76_800),
    (0x0089_236C, 24_000),
    (0x0089_812C, 128),
];
pub const R623HF_528C20_CLEAR: u32 = 0x0054_7C8C;
pub const R623HF_528C20_FLAG_VA: u32 = 0x0082_87C0;
pub const R623HF_528C20_FLAG: [u32; 7] = [8; 7];
pub const R623HF_528C20_MODE_VA: u32 = 0x007C_4CE4;
pub const R623HF_528C20_MODE: [u32; 7] = [0; 7];
pub const R623HF_528C20_TUNING_VA: u32 = 0x005B_F750;
pub const R623HF_528C20_TUNING_BEFORE: [[u8; 8]; 7] = [
    [0x7F, 0x7F, 0x7F, 0x7F, 0x7F, 0x3F, 0x00, 0x7F],
    [0x7F, 0x7F, 0x7F, 0x7F, 0x7F, 0x3F, 0x00, 0x7F],
    [0x7F, 0x7F, 0x7F, 0x7F, 0x7F, 0x3F, 0x00, 0x7F],
    [0x7F, 0x7F, 0x7F, 0x7F, 0x7F, 0x3F, 0x00, 0x7F],
    [0x7F, 0x7F, 0x7F, 0x7F, 0x7F, 0x3F, 0x00, 0x7F],
    [0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x7F, 0x00, 0xFF],
    [0x7F, 0x7F, 0x7F, 0x7F, 0x7F, 0x3F, 0x00, 0x7F],
];
pub const R623HF_528C20_TUNING_AFTER: [u8; 8] = [0x7F, 0x7F, 0x7F, 0x7F, 0x7F, 0x3F, 0x00, 0x7F];
pub const R623HF_528C20_MODE_BYTES_VA: u32 = 0x005B_FA28;
pub const R623HF_528C20_MODE_BYTES_BEFORE: [[u8; 4]; 7] = [[0xFF, 0x7F, 0, 0]; 7];
pub const R623HF_528C20_MODE_BYTES_ELSE: [u8; 4] = [0xFF, 0x7F, 0, 0];
pub const R623HF_528C20_MODE_BYTES_FOUR: [u8; 4] = [0, 0, 0, 0];

// ===========================================================================
// sub_49FD00 @ 0x0049FD00  (183 B)
// ===========================================================================
// call a1(eax=0x597A7D, edx=0x30, ebx=0); for i in 0..22: copy str[i]
// (off_5B856C) into 256-byte frame buffer, subtract 9 from every byte, call
// a1(eax=buf, edx=off_5B85C4[i], ebx=i+1); return i (21).
pub const R623HF_49FD00_PTR_TABLE_VA: u32 = 0x005B_856C;
pub const R623HF_49FD00_PTR_TABLE: [u32; 22] = [
    0x005B_84A8,
    0x005B_84B0,
    0x005B_84B8,
    0x005B_84C0,
    0x005B_84C8,
    0x005B_84D0,
    0x005B_84D8,
    0x005B_84E0,
    0x005B_84E8,
    0x005B_84F0,
    0x005B_84F8,
    0x005B_8508,
    0x005B_8510,
    0x005B_8518,
    0x005B_851C,
    0x005B_8520,
    0x005B_8524,
    0x005B_8528,
    0x005B_8530,
    0x005B_8538,
    0x005B_8548,
    0x005B_8558,
];
pub const R623HF_49FD00_KEY_TABLE_VA: u32 = 0x005B_85C4;
pub const R623HF_49FD00_KEYS: [u32; 22] = [
    49, 49, 49, 50, 50, 50, 51, 52, 53, 54, 55, 56, 12, 57, 58, 59, 60, 61, 62, 63, 0, 0,
];
pub const R623HF_49FD00_RAW: [&[u8]; 22] = [
    b"JLJ[",
    b"KLJ[",
    b"LLJ[",
    b"MLXY",
    b"NLXY",
    b"OLXY",
    b"LJ[\\",
    b"][JLT\\",
    b"PXOJ\\]",
    b"VXWTNb",
    b"VXXW",
    b"VJMUJWM",
    b"\\Tb_RN`",
    b"K^b",
    b"^Y9",
    b"^Y:",
    b"^Y;",
    b"^Y<",
    b"PJ]N\\",
    b"JUU]RN[\\",
    b"X^]Vb`Jb",
    b"[N\\N]bJ",
];
pub const R623HF_49FD00_DECODED: [&[u8]; 22] = [
    b"ACAR",
    b"BCAR",
    b"CCAR",
    b"DCOP",
    b"ECOP",
    b"FCOP",
    b"CARS",
    b"TRACKS",
    b"GOFAST",
    b"MONKEY",
    b"MOON",
    b"MADLAND",
    b"SKYVIEW",
    b"BUY",
    b"UP0",
    b"UP1",
    b"UP2",
    b"UP3",
    b"GATES",
    b"ALLTIERS",
    b"OUTMYWAY",
    b"RESETYA",
];
pub const R623HF_49FD00_INITIAL_STR_VA: u32 = 0x0059_7A7D;
pub const R623HF_49FD00_INITIAL_STR: &[u8] = b"TR 00-15:";
pub const R623HF_49FD00_INITIAL_EDX: u32 = 0x30;
pub const R623HF_49FD00_LOOP_LIMIT: u32 = 22;
pub const R623HF_49FD00_SUB: u8 = 9;
pub const R623HF_49FD00_FRAME: u32 = 0x110;
pub const R623HF_49FD00_BUF_LEN: u32 = 0x100;

// ===========================================================================
// sub_403CD0 @ 0x00403CD0  (184 B)
// ===========================================================================
// idx = obj[0x6C8]; if table[idx*0x50] == 0 (table 0x87F364):
//   v4 = (idx & 1) ? 6 : 7; if *(u32*)0x7C4CF0 != 0: v4 = 14 - v4;
//   526B10(eax=idx, edx=obj[0xF8], ecx=*(u32*)0x853B5C, ebx=v4);
//   if obj == *(u32*)0x661D08: 42F150(0x10); 409600(obj, 0x10);
// always obj[0x6C5] |= 8; return obj.
pub const R623HF_403CD0_TABLE_VA: u32 = 0x0087_F364;
pub const R623HF_403CD0_TABLE_STRIDE: u32 = 0x50;
pub const R623HF_403CD0_TABLE_SLOTS: u32 = 8;
pub const R623HF_403CD0_SLOTS_NONZERO: [u16; 7] = [0; 7];
pub const R623HF_403CD0_OBJ_INDEX_OFF: u32 = 0x6C8;
pub const R623HF_403CD0_OBJ_FIELD_OFF: u32 = 0xF8;
pub const R623HF_403CD0_OBJ_FLAGS_OFF: u32 = 0x6C5;
pub const R623HF_403CD0_FLAG_SET: u8 = 8;
pub const R623HF_403CD0_LEVEL_VA: u32 = 0x007C_4CF0;
pub const R623HF_403CD0_LEVEL: [u32; 7] = [0; 7];
pub const R623HF_403CD0_MENU_STATE_VA: u32 = 0x0085_3B5C;
pub const R623HF_403CD0_MENU_STATE: [u32; 7] = [559, 466, 468, 669, 674, 0, 470];
pub const R623HF_403CD0_PTR_VA: u32 = 0x0066_1D08;
pub const R623HF_403CD0_PTR: [u32; 7] = [
    0x0066_1D98,
    0x0066_1D98,
    0x0066_1D98,
    0x0066_1D98,
    0x0066_1D98,
    0,
    0x0066_1D98,
];
pub const R623HF_403CD0_MENU_CALL: u32 = 0x0052_6B10;
pub const R623HF_403CD0_SELECT: u32 = 0x0042_F150;
pub const R623HF_403CD0_NOTIFY: u32 = 0x0040_9600;
pub const R623HF_403CD0_ARG: u32 = 0x10;

#[cfg(test)]
mod tests {
    use super::*;

    fn r623hf_fnv64(data: &[u8]) -> u64 {
        let mut h: u64 = 0xCBF2_9CE4_8422_2325;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    fn r623hf_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
        let end = off.checked_add(5)?;
        if code.get(off..end)?.first() != Some(&0xE8) {
            return None;
        }
        let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
        Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
    }

    #[test]
    fn r623hf_code_table_matches_7_of_7_shapes() {
        assert_eq!(
            R623HF_DUMPS,
            [
                "pairfinal",
                "gstatecheck",
                "gstatecheck2",
                "inputlive",
                "inputlive2",
                "dialog",
                "pause"
            ]
        );
        assert_eq!(R623HF_NAMES.len(), 14);
        assert_eq!(R623HF_EAS.len(), 14);
        assert_eq!(R623HF_SIZES.len(), 14);
        assert_eq!(R623HF_CODE_SHA256.len(), 14);
        assert_eq!(R623HF_CODE_FNV64.len(), 14);
        assert_eq!(R623HF_CODE.len(), 14);
        assert_eq!(R623HF_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R623HF_CODE[i].len(),
                R623HF_SIZES[i] as usize,
                "{}",
                R623HF_NAMES[i]
            );
            assert_eq!(
                r623hf_fnv64(R623HF_CODE[i]),
                R623HF_CODE_FNV64[i],
                "{}",
                R623HF_NAMES[i]
            );
            assert_eq!(R623HF_CODE_SHA256[i].len(), 64);
            for &(off, target) in R623HF_DIRECT_CALLS[i] {
                assert_eq!(
                    r623hf_call_target(R623HF_CODE[i], R623HF_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R623HF_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 36);
        assert_eq!(R623HF_EAS[0], 0x004D_E2C0);
        assert_eq!(R623HF_EAS[13], 0x0040_3CD0);
        assert_eq!(R623HF_SIZES[0], 181);
        assert_eq!(R623HF_SIZES[13], 184);
        assert_eq!(R623HF_SIZES.iter().map(|&s| s as u32).sum::<u32>(), 2546);
        assert_eq!(R623HF_SIZES.iter().filter(|&&s| s == 181).count(), 5);
        assert_eq!(R623HF_SIZES.iter().filter(|&&s| s == 182).count(), 7);
        assert_eq!(R623HF_SIZES.iter().filter(|&&s| s == 183).count(), 1);
        assert_eq!(R623HF_SIZES.iter().filter(|&&s| s == 184).count(), 1);
        assert_eq!(
            R623HF_CODE_SHA256[0],
            "0fa688a956677bd61c03fa81ce10f6b0a30437ca2bc03c0b9bf3216a4a6d5443"
        );
        assert_eq!(R623HF_CODE_FNV64[0], 0x5836_20F8_F32C_00AE);
        assert_eq!(
            R623HF_CODE_SHA256[13],
            "635cb4d1e733dba0f55e39662d5557aed4f2c42ac1effe272f35bd02b5a838e6"
        );
        assert_eq!(R623HF_CODE_FNV64[13], 0x508B_4394_C1C0_4DB6);
    }

    #[test]
    fn r623hf_51e530_pause_entry_is_a_5_byte_detour() {
        assert_eq!(R623HF_51E530_PAUSE_HOOK, [0xE9, 0xCF, 0x40, 0xD1, 0x0B]);
        assert_eq!(R623HF_51E530_PAUSE_TARGET, 0x0C23_2604);
        let rel = i32::from_le_bytes([
            R623HF_51E530_PAUSE_HOOK[1],
            R623HF_51E530_PAUSE_HOOK[2],
            R623HF_51E530_PAUSE_HOOK[3],
            R623HF_51E530_PAUSE_HOOK[4],
        ]);
        assert_eq!(
            0x0051_E530u32.wrapping_add(5).wrapping_add(rel as u32),
            R623HF_51E530_PAUSE_TARGET
        );
        // The six equal dumps hold `push esi; push edi; push ebp; mov ebp,esp`.
        assert_eq!(&R623HF_CODE[2][..5], &[0x56, 0x57, 0x55, 0x89, 0xE5]);
        assert_eq!(R623HF_51E530_PAUSE_SHA256.len(), 64);
        assert_eq!(
            R623HF_51E530_TAIL_SHA256,
            "be97a8f08d99ab8adf57bb33aa243cc008d3ccfb31826211bc24a25f9736892b"
        );
        // The pause body from +5 is the same 176 bytes as the six equal dumps.
        assert_eq!(R623HF_CODE[2].len() - 5, 176);
    }

    // ---- sub_4DE2C0 -------------------------------------------------------
    fn r623hf_4de2c0(flag: u32, mode: u32) -> (u32, Option<(u32, u32)>) {
        if flag == 0 {
            return (0, Some(R623HF_4DE2C0_NULL_FLAG_CASE));
        }
        match mode {
            0..=3 => (
                0,
                Some((
                    R623HF_4DE2C0_CASES[mode as usize].1,
                    R623HF_4DE2C0_CASES[mode as usize].2,
                )),
            ),
            other => (other, None),
        }
    }

    #[test]
    fn r623hf_4de2c0_dispatches_four_modes_and_null_case() {
        assert_eq!(R623HF_4DE2C0_JUMP_TABLE_VA, 0x004D_E2AC);
        assert_eq!(
            R623HF_4DE2C0_JUMP_TABLE,
            [0x004D_E35C, 0x004D_E343, 0x004D_E32A, 0x004D_E311]
        );
        // Jump table order: case 0 lands at +0x9C, case 1 at +0x83, case 2 at
        // +0x6A, case 3 at +0x51. Each tail is `push 6a <flag>; push <mode>`.
        for (i, &target) in R623HF_4DE2C0_JUMP_TABLE.iter().enumerate() {
            let off = (target - R623HF_EAS[0]) as usize;
            assert_eq!([0x9Cusize, 0x83, 0x6A, 0x51][i], off);
            assert_eq!(R623HF_CODE[0][off], 0x6A);
            assert_eq!(R623HF_CODE[0][off + 1], R623HF_4DE2C0_CASES[i].2 as u8);
            assert_eq!(R623HF_CODE[0][off + 2], 0x6A);
            assert_eq!(R623HF_CODE[0][off + 3], R623HF_4DE2C0_CASES[i].1 as u8);
        }
        assert_eq!(
            &R623HF_CODE[0][0x14..0x1D],
            &[0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x48, 0x89, 0x45, 0xF8]
        );
        assert_eq!(
            &R623HF_CODE[0][0x1D..0x27],
            &[0x8B, 0x45, 0xFC, 0x83, 0x78, 0x20, 0x00, 0x75, 0x19, 0x6A]
        );
        assert_eq!(
            &R623HF_CODE[0][0x3F..0x49],
            &[0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x4C, 0x83, 0xF8, 0x03, 0x77]
        );

        assert_eq!(r623hf_4de2c0(0, 9), (0, Some((3, 1))));
        for (mode, m, f) in R623HF_4DE2C0_CASES {
            assert_eq!(r623hf_4de2c0(1, mode), (0, Some((m, f))));
        }
        assert_eq!(r623hf_4de2c0(1, 4), (4, None));
        assert_eq!(r623hf_4de2c0(1, 0xFFFF_FFFF), (0xFFFF_FFFF, None));
        assert_eq!(
            R623HF_CODE[0][0x26..0x2A],
            [0x6A, 0x01, 0x6A, 0x03],
            "null flag branch calls draw with (3, 1)"
        );
    }

    // ---- sub_503040 -------------------------------------------------------
    fn r623hf_503040(src: &str, count: i32, out: &mut Vec<f32>) -> i32 {
        let tokens: Vec<&str> = src
            .split(|c: char| matches!(c, ',' | ' ' | '\t' | '\n' | '\r'))
            .filter(|s| !s.is_empty())
            .collect();
        let mut it = tokens.into_iter();
        let mut remaining = count;
        loop {
            let token = it.next();
            if token.is_none() || remaining == 0 {
                break;
            }
            match token.unwrap().parse::<f32>() {
                Ok(v) => {
                    out.push(v);
                    remaining -= 1;
                }
                Err(_) => return R623HF_503040_FAIL,
            }
        }
        if remaining == 0 {
            R623HF_503040_OK
        } else {
            R623HF_503040_FAIL
        }
    }

    #[test]
    fn r623hf_503040_tokenizes_and_parses_a_float_list() {
        assert_eq!(R623HF_503040_DELIM1_VA, 0x0059_BE77);
        assert_eq!(R623HF_503040_DELIM2_VA, 0x0059_BE80);
        assert_eq!(R623HF_503040_FMT_VA, 0x0059_BE7D);
        assert_eq!(R623HF_503040_DELIM, b", \t\n\r\0");
        assert_eq!(R623HF_503040_FMT, b"%f\0");
        assert_eq!(R623HF_503040_FRAME, 0x408);
        assert_eq!(
            &R623HF_CODE[1][0x05..0x0B],
            &[0x81, 0xEC, 0x08, 0x04, 0x00, 0x00]
        );
        assert_eq!(&R623HF_CODE[1][0x4C..0x51], &[0xBA, 0x77, 0xBE, 0x59, 0x00]);
        assert_eq!(&R623HF_CODE[1][0x6F..0x74], &[0x68, 0x7D, 0xBE, 0x59, 0x00]);
        assert_eq!(&R623HF_CODE[1][0x9A..0x9F], &[0xBA, 0x80, 0xBE, 0x59, 0x00]);

        let mut out = Vec::new();
        assert_eq!(r623hf_503040("1.5, 2.5,3", 3, &mut out), 0);
        assert_eq!(
            out.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
            [0x3FC0_0000, 0x4020_0000, 0x4040_0000]
        );
        assert_eq!(out[0], 1.5f32);
        assert_eq!(out[1], 2.5f32);
        assert_eq!(out[2], 3.0f32);

        let mut out = Vec::new();
        assert_eq!(
            r623hf_503040("0.25\t-2\r\n4", 3, &mut out),
            R623HF_503040_OK
        );
        assert_eq!(
            out.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
            [0x3E80_0000, 0xC000_0000, 0x4080_0000]
        );

        let mut out = Vec::new();
        assert_eq!(r623hf_503040("1.5,2.5,3", 2, &mut out), 0);
        assert_eq!(out.len(), 2);
        let mut out = Vec::new();
        assert_eq!(r623hf_503040("1.5,2.5,3", 4, &mut out), 1);
        assert_eq!(out.len(), 3);
        let mut out = Vec::new();
        assert_eq!(r623hf_503040("1.5,x", 2, &mut out), 1);
        assert_eq!(out, vec![1.5f32]);
        let mut out = Vec::new();
        assert_eq!(r623hf_503040("1.5,2.5", 0, &mut out), 0);
        assert!(out.is_empty());
        let mut out = Vec::new();
        assert_eq!(r623hf_503040("", 1, &mut out), 1);
        assert!(out.is_empty());
    }

    // ---- sub_51E530 -------------------------------------------------------
    fn r623hf_51e530(a1: i32, a2: i32, a3: i32, a4: i32, a5: i32, scale: i32) -> [i32; 10] {
        let s1 = scale.wrapping_mul(a1) / 640;
        let s2 = scale.wrapping_mul(a2) / 640;
        let s3 = scale.wrapping_mul(a3) / 640;
        let s4 = scale.wrapping_mul(a4) / 640;
        [
            s1,
            s2,
            s2,
            s4.wrapping_add(s1),
            s4.wrapping_add(s1),
            s3.wrapping_add(s2),
            s1,
            s3.wrapping_add(s2),
            a5,
            0,
        ]
    }

    #[test]
    fn r623hf_51e530_builds_ten_split_quad_args_from_window_scale() {
        assert_eq!(R623HF_51E530_VIEW_VA, 0x0085_3A90);
        assert_eq!(R623HF_51E530_DIVISOR, 640);
        assert_eq!(R623HF_51E530_SCALE[0], 3840);
        assert_eq!(R623HF_51E530_SCALE[5], 640);
        for i in 0..7 {
            assert_eq!(R623HF_51E530_VIEW[i][2], R623HF_51E530_SCALE[i]);
            assert_eq!(R623HF_51E530_VIEW[i][0], 0);
            assert_eq!(R623HF_51E530_VIEW[i][1], 0);
            assert_eq!(
                R623HF_51E530_VIEW[i][3],
                if i == 5 { 0x01E0 } else { 0x0870 }
            );
        }
        assert_eq!(&R623HF_CODE[2][0x21..0x26], &[0xB8, 0x90, 0x3A, 0x85, 0x00]);
        assert_eq!(&R623HF_CODE[2][0x32..0x37], &[0xB9, 0x80, 0x02, 0x00, 0x00]);
        assert_eq!(&R623HF_CODE[2][0xB2..0xB5], &[0xC2, 0x04, 0x00]);

        assert_eq!(
            r623hf_51e530(0, 0, 100, 50, 7, 3840),
            [0, 0, 0, 300, 300, 600, 0, 600, 7, 0]
        );
        assert_eq!(
            r623hf_51e530(0, 0, 100, 50, 7, 640),
            [0, 0, 0, 50, 50, 100, 0, 100, 7, 0]
        );
        // Each product is divided on its own and truncates toward zero.
        assert_eq!(
            r623hf_51e530(-5, 5, 6, -6, 1, 100),
            [0, 0, 0, 0, 0, 0, 0, 0, 1, 0]
        );
        let s1 = 641i32.wrapping_mul(100) / 640;
        let s2 = 641i32.wrapping_mul(50) / 640;
        let s3 = 641i32.wrapping_mul(200) / 640;
        let s4 = 641i32.wrapping_mul(300) / 640;
        assert_eq!(
            r623hf_51e530(100, 50, 200, 300, 0, 641),
            [s1, s2, s2, s4 + s1, s4 + s1, s3 + s2, s1, s3 + s2, 0, 0]
        );
        assert_eq!((s1, s2, s3, s4), (100, 50, 200, 300));
    }

    // ---- sub_524100 -------------------------------------------------------
    #[derive(Default, Debug, PartialEq)]
    struct R623hf524100Log {
        enter: u32,
        copy_bytes: u32,
        leave: u32,
        convert: u32,
        stored: Option<i32>,
    }

    fn r623hf_524100(
        table_value: i32,
        obj_value: i32,
        log: &mut R623hf524100Log,
        convert: impl FnOnce() -> i32,
    ) -> i32 {
        if table_value == obj_value {
            return obj_value ^ table_value;
        }
        log.enter += 1;
        log.copy_bytes = R623HF_524100_LOCAL_LEN;
        log.leave += 1;
        log.convert += 1;
        let v = convert();
        log.stored = Some(v);
        1
    }

    #[test]
    fn r623hf_524100_equal_short_circuits_else_locks_converts_and_stores() {
        assert_eq!(R623HF_524100_TABLE_VA, 0x0087_EBE0);
        assert_eq!(R623HF_524100_TABLE_FIELD0, [0u32; 7]);
        assert_eq!(R623HF_524100_RESULT_FIRST, [0u32; 7]);
        assert_eq!(R623HF_524100_TABLE_STRIDE, 40);
        assert_eq!(R623HF_524100_RESULT_STRIDE, 128);
        assert_eq!(R623HF_524100_CS_PTRS[5], 0);
        assert_eq!(R623HF_524100_CS_PTRS[0], 0x00B4_0D20);
        assert_eq!(
            &R623HF_CODE[3][0x10..0x16],
            &[0x8B, 0x90, 0xE8, 0x01, 0x00, 0x00]
        );
        assert_eq!(
            &R623HF_CODE[3][0x29..0x2F],
            &[0x8B, 0x8A, 0x78, 0x07, 0x00, 0x00]
        );
        assert_eq!(&R623HF_CODE[3][0x56..0x5B], &[0xBB, 0x28, 0x00, 0x00, 0x00]);
        assert_eq!(&R623HF_CODE[3][0xA8..0xAD], &[0xB8, 0x01, 0x00, 0x00, 0x00]);

        let mut log = R623hf524100Log::default();
        assert_eq!(
            r623hf_524100(0, 0, &mut log, || panic!("equal path must not convert")),
            0
        );
        assert_eq!(log, R623hf524100Log::default());

        let mut log = R623hf524100Log::default();
        assert_eq!(r623hf_524100(0, 5, &mut log, || 0x1234_5678), 1);
        assert_eq!(
            log,
            R623hf524100Log {
                enter: 1,
                copy_bytes: 0x28,
                leave: 1,
                convert: 1,
                stored: Some(0x1234_5678),
            }
        );
        // xor of the compared values is zero whenever they match.
        let v = 0xDEAD_BEEFu32;
        assert_eq!((v ^ v) as i32, 0);
    }

    // ---- sub_549B64 -------------------------------------------------------
    fn r623hf_549b64(current: i32, mask: i32) -> i32 {
        let v = if mask != -1 { current & mask } else { current };
        let mut v6 = v & 0x00FF_0000;
        if mask == -1 {
            v6 = 0;
        }
        let v5 = (v >> 8) & 0xFF;
        if (v & 0xFF) == 0 || (v & 0xFF00) == 0 {
            return 0;
        }
        let mut result = if v & 8 != 0 {
            8
        } else if v & 2 != 0 {
            2
        } else if v & 4 != 0 {
            4
        } else {
            1
        };
        result |= if v5 & 8 != 0 {
            0x800
        } else if v5 & 0x10 != 0 {
            0x1000
        } else if v5 & 4 != 0 {
            0x400
        } else if v5 & 0x20 != 0 {
            0x2000
        } else if v5 & 2 != 0 {
            0x200
        } else {
            0x100
        };
        if v6 & 0x0002_0000 != 0 {
            result |= 0x0002_0000;
        }
        result
    }

    #[test]
    fn r623hf_549b64_decodes_low_high_and_optional_third_bytes() {
        assert_eq!(R623HF_549B64_CURRENT, 0x0054_909C);
        assert_eq!(R623HF_549B64_ALL, -1);
        assert_eq!(R623HF_549B64_LOW_BITS, [8, 2, 4, 1]);
        assert_eq!(
            R623HF_549B64_HIGH_BITS,
            [0x800, 0x1000, 0x400, 0x2000, 0x200, 0x100]
        );
        assert_eq!(&R623HF_CODE[4][0x0E..0x11], &[0x83, 0xFB, 0xFF]);
        assert_eq!(
            &R623HF_CODE[4][0x1B..0x21],
            &[0x81, 0xE1, 0xFF, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R623HF_CODE[4][0x27..0x2D],
            &[0x81, 0xE6, 0x00, 0x00, 0xFF, 0x00]
        );
        assert_eq!(
            &R623HF_CODE[4][0x4E..0x54],
            &[0xF7, 0xC6, 0x00, 0x00, 0x02, 0x00]
        );

        assert_eq!(r623hf_549b64(0x0001_0101, -1), 0x101);
        assert_eq!(r623hf_549b64(0x0002_0101, -1), 0x101);
        assert_eq!(r623hf_549b64(0x0002_0101, 0x00FF_FFFF), 0x0002_0101);
        assert_eq!(r623hf_549b64(0x0101_0101, 0x00FF_FFFF), 0x101);
        assert_eq!(r623hf_549b64(0, -1), 0);
        assert_eq!(r623hf_549b64(0x0000_0100, -1), 0);
        assert_eq!(r623hf_549b64(0x0001_0000, -1), 0);

        // Low-byte priority order.
        assert_eq!(r623hf_549b64(0x0001_010A, -1), 0x108);
        assert_eq!(r623hf_549b64(0x0001_0106, -1), 0x102);
        assert_eq!(r623hf_549b64(0x0001_0104, -1), 0x104);
        // High-byte priority order.
        for (second, expect) in [
            (0x18u32, 0x801u32),
            (0x14, 0x1001),
            (0x04, 0x401),
            (0x20, 0x2001),
            (0x02, 0x201),
            (0x01, 0x101),
        ] {
            assert_eq!(
                r623hf_549b64((0x0001_0000 | (second << 8) | 1) as i32, -1),
                expect as i32,
                "second={second:#x}"
            );
        }
        // Mask keeps only selected current bits; bit 17 is cleared for mask=-1.
        assert_eq!(r623hf_549b64(0x0101_0101, 0x0000_00FF), 0);
        assert_eq!(r623hf_549b64(0x0001_0101, 0x0000_FFFF), 0x101);
        assert_eq!(r623hf_549b64(0x0002_0101, 0x0003_FFFF), 0x20101);
    }

    // ---- sub_4290B0 -------------------------------------------------------
    fn r623hf_4290b0<F: FnMut(i32) -> i32, G: FnMut() -> i32, H: FnMut(i32, i32)>(
        a1: i32,
        target: &[i32; 4],
        probe_gate: i32,
        level: i32,
        mut probe: F,
        mut fallback: G,
        mut apply: H,
    ) -> (i32, Option<(i32, i32)>, Option<i32>) {
        let object = target[0];
        if object == 0 || probe_gate == 0 {
            return (object, None, None);
        }
        let p = probe(object);
        if p < 0 {
            return (p, None, None);
        }
        let v3 = if level == 1 {
            if a1 != 0 {
                R623HF_4290B0_SCALE_A1_NZ as i32
            } else {
                R623HF_4290B0_SCALE_A1_Z as i32
            }
        } else {
            fallback()
        };
        apply(target[2], v3);
        (target[3], Some((target[2], v3)), Some(target[3]))
    }

    #[test]
    fn r623hf_4290b0_gate_level_scales_apply_and_tag_byte() {
        assert_eq!(R623HF_4290B0_PTR_5AE5E0_VA, 0x005A_E5E0);
        assert_eq!(R623HF_4290B0_LEVEL, [0u32; 7]);
        assert_eq!(R623HF_4290B0_PTR_5AE5E0[0], 0x0066_1DAC);
        assert_eq!(R623HF_4290B0_PTR_5AE5E0[5], 0x005C_EF84);
        assert_eq!(R623HF_4290B0_PTR_5AE5E0[6], 0x0066_1DAC);
        assert_eq!(R623HF_4290B0_TAG_BYTES[5], [0u8; 8]);
        assert_eq!(R623HF_4290B0_TAG_BYTES[0], [0, 0, 0, 0, 1, 1, 1, 1]);
        assert_eq!(R623HF_4290B0_TAG_BYTES[3], [0, 0, 0, 0, 1, 1, 1, 0]);
        assert_eq!(
            &R623HF_CODE[5][0x23..0x2A],
            &[0x83, 0xB8, 0x30, 0x03, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R623HF_CODE[5][0x50..0x57],
            &[0x83, 0x3D, 0xEC, 0x4B, 0x7C, 0x00, 0x01]
        );
        assert_eq!(&R623HF_CODE[5][0x5F..0x64], &[0xB8, 0x00, 0xC0, 0x00, 0x00]);
        assert_eq!(&R623HF_CODE[5][0x66..0x6B], &[0xB8, 0xFF, 0x3F, 0x00, 0x00]);
        assert_eq!(
            &R623HF_CODE[5][0xA9..0xB0],
            &[0xC6, 0x80, 0x98, 0xEF, 0x5C, 0x00, 0x01]
        );

        // Null object returns *a2 without probe.
        let (r, applied, tag) = r623hf_4290b0(
            0,
            &[0, 0, 5, 4],
            1,
            1,
            |_| panic!("null"),
            || panic!("null"),
            |_, _| panic!("null"),
        );
        assert_eq!((r, applied, tag), (0, None, None));
        // Object probe gate zero returns the object pointer.
        let (r, applied, tag) = r623hf_4290b0(
            0,
            &[0x100, 0, 0x200, 3],
            0,
            1,
            |_| panic!("gate"),
            || panic!("gate"),
            |_, _| panic!("gate"),
        );
        assert_eq!((r, applied, tag), (0x100, None, None));

        // Captured level is 0 in all 7 dumps -> fallback() picks the scale.
        let (r, applied, tag) = r623hf_4290b0(
            0,
            &[0x100, 0, 0x200, 3],
            1,
            0,
            |o| {
                assert_eq!(o, 0x100);
                0
            },
            || 777,
            |_, _| {},
        );
        assert_eq!(r, 3);
        assert_eq!(applied, Some((0x200, 777)));
        assert_eq!(tag, Some(3));

        let (r, applied, tag) = r623hf_4290b0(
            1,
            &[0x100, 0, 0x200, 3],
            1,
            1,
            |_| 0,
            || panic!("lvl1"),
            |_, _| {},
        );
        assert_eq!((r, applied, tag), (3, Some((0x200, 49_152)), Some(3)));
        let (_, applied, _) = r623hf_4290b0(
            0,
            &[0x100, 0, 0x200, 3],
            1,
            1,
            |_| 0,
            || panic!("lvl1"),
            |_, _| {},
        );
        assert_eq!(applied, Some((0x200, 0x3FFF)));
        // Negative probe returns immediately.
        let (r, applied, tag) = r623hf_4290b0(
            0,
            &[0x100, 0, 0x200, 3],
            1,
            1,
            |_| -5,
            || panic!("neg"),
            |_, _| panic!("neg"),
        );
        assert_eq!((r, applied, tag), (-5, None, None));
    }

    // ---- sub_4380E0 -------------------------------------------------------
    fn r623hf_4380e0(a1: i32, a2: i32, a4: i32) -> (f32, f32, f32) {
        let unit = f64::from(R623HF_4380E0_UNIT);
        let v14 = (f64::from(a2) * unit) as f32;
        let v17 = (f64::from(a4) * unit) as f32;
        let v18 = (f64::from(a1) * unit) as f32;
        let v13 = (1.0 - f64::from(v18)) as f32;
        let v12 = (-f64::from(v17) * f64::from(v13) - f64::from(v14) * f64::from(v18)) as f32;
        (v12, v18, v17)
    }

    #[test]
    fn r623hf_4380e0_two_axis_interpolation_uses_unit_2pow16() {
        assert_eq!(R623HF_4380E0_UNIT_VA, 0x0059_28C5);
        assert_eq!(R623HF_4380E0_UNIT.to_bits(), 0x3780_0000);
        assert_eq!(R623HF_4380E0_UNIT_BITS, 0x3780_0000);
        assert_eq!(R623HF_4380E0_UNIT, 1.0f32 / 65_536.0);
        assert_eq!(
            &R623HF_CODE[6][0x21..0x27],
            &[0xD9, 0x05, 0xC5, 0x28, 0x59, 0x00]
        );
        assert_eq!(
            &R623HF_CODE[6][0x09..0x0F],
            &[0x81, 0xED, 0x82, 0x00, 0x00, 0x00]
        );

        let (v12, v18, v17) = r623hf_4380e0(0x10000, 0x8000, 0x20000);
        assert_eq!(v12.to_bits(), 0xBF00_0000);
        assert_eq!(v18.to_bits(), 0x3F80_0000);
        assert_eq!(v17.to_bits(), 0x4000_0000);
        assert_eq!((v12, v18, v17), (-0.5, 1.0, 2.0));

        let (v12, v18, v17) = r623hf_4380e0(0x8000, 0x4000, 0x8000);
        assert_eq!(v12.to_bits(), 0xBEC0_0000);
        assert_eq!(v18.to_bits(), 0x3F00_0000);
        assert_eq!(v17.to_bits(), 0x3F00_0000);
        assert_eq!((v12, v18, v17), (-0.375, 0.5, 0.5));

        let (v12, v18, v17) = r623hf_4380e0(1, 1, 1);
        assert_eq!(v12.to_bits(), 0xB780_0000);
        assert_eq!(v18.to_bits(), 0x3780_0000);
        assert_eq!(v17.to_bits(), 0x3780_0000);

        let (v12, v18, v17) = r623hf_4380e0(-1, 2, -3);
        assert_eq!(v12.to_bits(), 0x3840_0140);
        assert_eq!(v18.to_bits(), 0xB780_0000);
        assert_eq!(v17.to_bits(), 0xB840_0000);
        assert_eq!(
            (v12, v18, v17),
            (4.577753134071827e-5, -1.52587890625e-5, -4.57763671875e-5)
        );
    }

    // ---- sub_444FD0 -------------------------------------------------------
    #[derive(Debug, PartialEq)]
    struct R623hf444fd0 {
        ret: i32,
        meta: [i32; 3],
        events: Vec<&'static str>,
    }

    fn r623hf_444fd0(
        meta: [i32; 3],
        acquire_ok: bool,
        alloc_ok: bool,
        map_value: i32,
        mut events: Vec<&'static str>,
    ) -> R623hf444fd0 {
        if !acquire_ok {
            return R623hf444fd0 {
                ret: -1,
                meta,
                events,
            };
        }
        if !alloc_ok {
            return R623hf444fd0 {
                ret: -1,
                meta,
                events,
            };
        }
        events.push("548660");
        let mut out = meta;
        events.push("503480");
        out[2] = map_value;
        events.push("545B30");
        R623hf444fd0 {
            ret: 0,
            meta: out,
            events,
        }
    }

    #[test]
    fn r623hf_444fd0_acquire_alloc_fail_then_map_and_release() {
        assert_eq!(R623HF_444FD0_FMT_VA, 0x0059_2FCC);
        assert_eq!(R623HF_444FD0_FMT_HEAD[0], 0x00);
        assert_eq!(&R623HF_444FD0_FMT_HEAD[1..7], b"%sp%d\0");
        assert_eq!(&R623HF_444FD0_FMT_HEAD[7..11], b"%sp\0");
        assert_eq!(R623HF_444FD0_PTR, [0u32; 7]);
        assert_eq!(R623HF_444FD0_A1_218, 0x218);
        assert_eq!(R623HF_444FD0_A1_474, 0x474);
        assert_eq!(R623HF_444FD0_NEST_14, 0x14);
        assert_eq!(R623HF_444FD0_MALLOC_LEN, 0x10);
        assert_eq!(
            &R623HF_CODE[7][0x0F..0x17],
            &[0x31, 0xD2, 0x89, 0x55, 0xF0, 0x89, 0x55, 0xF4]
        );
        assert_eq!(&R623HF_CODE[7][0x21..0x26], &[0xA1, 0x5C, 0x1A, 0x66, 0x00]);
        assert_eq!(&R623HF_CODE[7][0x52..0x57], &[0xB8, 0xCC, 0x2F, 0x59, 0x00]);
        assert_eq!(
            &R623HF_CODE[7][0x82..0x88],
            &[0x8B, 0x80, 0x18, 0x02, 0x00, 0x00]
        );
        assert_eq!(
            &R623HF_CODE[7][0x95..0x9B],
            &[0x8B, 0x80, 0x74, 0x04, 0x00, 0x00]
        );

        let base = [7, 8, 9];
        let o = r623hf_444fd0(base, false, true, 0x55, Vec::new());
        assert_eq!(o.ret, -1);
        assert_eq!(o.meta, base);
        assert!(o.events.is_empty());
        let o = r623hf_444fd0(base, true, false, 0x55, Vec::new());
        assert_eq!(o.ret, -1);
        assert_eq!(o.meta, base);
        assert!(o.events.is_empty());
        let o = r623hf_444fd0(base, true, true, 0x55, Vec::new());
        assert_eq!(o.ret, 0);
        assert_eq!(o.meta, [7, 8, 0x55]);
        assert_eq!(o.events, ["548660", "503480", "545B30"]);
    }

    // ---- sub_491100 -------------------------------------------------------
    fn r623hf_491100<F, G, H, I>(
        kinds: &[u32],
        flags: &mut [u32],
        start: i32,
        mut resolve: F,
        mut gate: G,
        mut lookup: H,
        mut test: I,
        level: i32,
    ) -> i32
    where
        F: FnMut(usize) -> Option<i32>,
        G: FnMut() -> i32,
        H: FnMut(i32) -> i32,
        I: FnMut(i32) -> i32,
    {
        let mut i = start as usize;
        loop {
            let result = 35 * i as i32;
            if kinds[i] == 0 {
                return result;
            }
            if let Some(v3) = resolve(i) {
                if gate() != 0 {
                    let v2 = lookup(v3);
                    if v2 != 0 && test(v2) == 0 && level == 1 {
                        flags[i] |= 1;
                    }
                }
            }
            i += 1;
        }
    }

    #[test]
    fn r623hf_491100_walks_menu_rows_and_latches_eligibility_bit() {
        assert_eq!(R623HF_491100_STATE_PTR_VA, 0x0072_939C);
        assert_eq!(R623HF_491100_STATE_PTRS[5], 0x0068_C8D0);
        assert_eq!(R623HF_491100_STATE_PTRS[0], 0x0068_C870);
        assert_eq!(R623HF_491100_START_WORD, [0, 0, 0, 0, 0, 41, 0]);
        assert_eq!(R623HF_491100_TABLE_VA, 0x0068_DB34);
        assert_eq!(R623HF_491100_ROW_STRIDE, 280);
        assert_eq!(R623HF_491100_FLAG, [0u32; 7]);
        assert_eq!(R623HF_491100_NONZERO_ROWS[0], 13);
        assert_eq!(R623HF_491100_ZERO_INDEX[0], 13);
        assert_eq!(R623HF_491100_RETURNS[0], 455);
        assert_eq!(R623HF_491100_NONZERO_ROWS[5], 15);
        assert_eq!(R623HF_491100_ZERO_INDEX[5], 67);
        assert_eq!(R623HF_491100_RETURNS[5], 2345);
        for i in 0..7 {
            assert_eq!(
                R623HF_491100_RETURNS[i] as u32,
                35 * R623HF_491100_ZERO_INDEX[i] as u32
            );
        }
        assert_eq!(R623HF_491100_ROW0[0], [4, 0, 72]);
        assert_eq!(R623HF_491100_ROW0[5], [6, 0, 64]);
        assert_eq!(R623HF_491100_DIALOG_ROW41, [3, 0, 192]);
        assert_eq!(R623HF_491100_DIALOG_ROW42, [6, 0, 192]);
        assert_eq!(
            &R623HF_CODE[8][0x3E..0x46],
            &[0x83, 0x3C, 0xC5, 0x34, 0xDB, 0x68, 0x00, 0x00]
        );
        assert_eq!(
            &R623HF_CODE[8][0x9C..0xA3],
            &[0x83, 0x3D, 0xE4, 0x3C, 0x7C, 0x00, 0x01]
        );
        assert_eq!(&R623HF_CODE[8][0xA8..0xAC], &[0x80, 0x48, 0x08, 0x01]);

        let kinds = [4u32, 6, 6, 6, 0];
        let mut flags = [72u32, 64, 64, 64, 0];
        let ret = r623hf_491100(
            &kinds,
            &mut flags,
            0,
            |i| {
                Some(match i {
                    0 => 0x100,
                    1 => 0x101,
                    2 => 0x102,
                    _ => 0x103,
                })
            },
            || 1,
            |v| match v {
                0x100 => 0,
                0x101 => 5,
                0x102 => 6,
                _ => 7,
            },
            |v| if v == 5 { 0 } else { 1 },
            1,
        );
        assert_eq!(ret, 140);
        assert_eq!(flags, [72, 65, 64, 64, 0]);

        let mut flags = [72u32, 64, 64, 64, 0];
        let ret = r623hf_491100(&kinds, &mut flags, 0, |_| None, || 1, |_| 5, |_| 0, 1);
        assert_eq!(ret, 140);
        assert_eq!(flags, [72, 64, 64, 64, 0]);

        let mut flags = [72u32, 64, 64, 64, 0];
        r623hf_491100(&kinds, &mut flags, 0, |_| Some(1), || 0, |_| 5, |_| 0, 1);
        assert_eq!(flags, [72, 64, 64, 64, 0]);

        let mut flags = [72u32, 64, 64, 64, 0];
        r623hf_491100(&kinds, &mut flags, 0, |_| Some(1), || 1, |_| 5, |_| 0, 0);
        assert_eq!(flags, [72, 64, 64, 64, 0]);

        let mut flags = [72u32, 64, 64, 64, 0];
        r623hf_491100(&kinds, &mut flags, 0, |_| Some(1), || 1, |_| 0, |_| 0, 1);
        assert_eq!(flags, [72, 64, 64, 64, 0]);

        let mut flags = [72u32, 64, 64, 64, 0];
        r623hf_491100(&kinds, &mut flags, 0, |_| Some(1), || 1, |_| 5, |_| 1, 1);
        assert_eq!(flags, [72, 64, 64, 64, 0]);

        let mut flags = [72u32, 64, 64, 64, 0];
        let kinds3 = [4u32, 6, 6, 0];
        assert_eq!(
            r623hf_491100(&kinds3, &mut flags, 2, |_| Some(1), || 1, |_| 5, |_| 0, 1),
            105
        );
        let emptied = [0u32];
        let mut no_flags = [0u32];
        assert_eq!(
            r623hf_491100(&emptied, &mut no_flags, 0, |_| None, || 0, |_| 0, |_| 0, 0),
            0
        );
    }

    // ---- sub_4C6480 -------------------------------------------------------
    fn r623hf_4c6480(rec: [f32; 3], p: [f32; 3], a5: u16, a6: i16) -> [u16; 5] {
        let q = |d: f32| ((d * R623HF_4C6480_SCALE) as i32 >> 8) as u16;
        [
            a6 as u16,
            a5,
            q(p[0] - rec[0]),
            q(p[1] - rec[1]),
            q(p[2] - rec[2]),
        ]
    }

    #[test]
    fn r623hf_4c6480_quantizes_record_relative_delta_to_word_fields() {
        assert_eq!(R623HF_4C6480_TABLE_VA, 0x0064_F1A4);
        assert_eq!(R623HF_4C6480_TABLE_PTRS[0], 0x05C3_702C);
        assert_eq!(R623HF_4C6480_TABLE_PTRS[5], 0);
        assert_eq!(R623HF_4C6480_RECORD_STRIDE, 84);
        assert_eq!(R623HF_4C6480_SCALE_VA, 0x0059_8DF9);
        assert_eq!(R623HF_4C6480_SCALE.to_bits(), 0x4780_0000);
        assert_eq!(R623HF_4C6480_SCALE_BITS, 0x4780_0000);
        assert_eq!(
            R623HF_4C6480_RECORDS[0],
            [0xBF66_E200, 0xBD4B_D000, 0x3FF3_C880]
        );
        assert_eq!(
            R623HF_4C6480_RECORDS[3],
            [0x4122_3290, 0xBD83_8800, 0xC0CE_7440]
        );
        assert_eq!(&R623HF_CODE[9][0x0C..0x0F], &[0x8B, 0x55, 0x20]);
        assert_eq!(&R623HF_CODE[9][0x1D..0x22], &[0xA1, 0xA4, 0xF1, 0x64, 0x00]);
        assert_eq!(
            &R623HF_CODE[9][0x5E..0x64],
            &[0xD8, 0x0D, 0xF9, 0x8D, 0x59, 0x00]
        );
        assert_eq!(&R623HF_CODE[9][0x6D..0x70], &[0xC1, 0xFA, 0x08]);
        assert_eq!(&R623HF_CODE[9][0xB3..0xB6], &[0xC2, 0x14, 0x00]);

        assert_eq!(
            r623hf_4c6480([0.0, 0.0, 0.0], [1.0, -1.0, 2.0], 0, 0x1234),
            [0x1234, 0, 0x0100, 0xFF00, 0x0200]
        );
        assert_eq!(
            r623hf_4c6480([1.0, 2.0, 3.0], [1.5, 1.5, 3.25], 1, -2),
            [0xFFFE, 1, 0x0080, 0xFF80, 0x0040]
        );
        // -0.5 * 65536 = -32768, >> 8 = -128.
        assert_eq!(
            r623hf_4c6480([0.0, 0.0, 0.0], [-0.5, 0.0, 0.0], 4, 0)[2],
            0xFF80
        );
        // 1/256 * 65536 = 256, >> 8 = 1.
        assert_eq!(r623hf_4c6480([0.0; 3], [1.0 / 256.0, 0.0, 0.0], 4, 0)[2], 1);
        // Every table entry is a 3-f32 prefix at 84-byte stride; record 1 differs.
        assert_ne!(R623HF_4C6480_RECORDS[0], R623HF_4C6480_RECORDS[1]);
        let r = R623HF_4C6480_RECORDS[1].map(f32::from_bits);
        assert_eq!(
            r.map(|v| v * R623HF_4C6480_SCALE),
            [
                f32::from_bits(0x4031_5480) * 65_536.0,
                f32::from_bits(0xBD74_E000) * 65_536.0,
                f32::from_bits(0xBF63_ED00) * 65_536.0,
            ]
        );
    }

    // ---- sub_4F7B90 -------------------------------------------------------
    fn r623hf_4f7b90(
        gate: u32,
        words: &mut [u16; 16],
        dword: &mut u32,
        clear: &mut [u16; 9],
    ) -> Option<u32> {
        if gate == 0 {
            return None;
        }
        clear.fill(0);
        clear[3] = 1;
        *dword = 0;
        *words = R623HF_4F7B90_WORDS_AFTER;
        Some(1)
    }

    #[test]
    fn r623hf_4f7b90_gate_zero_keeps_state_else_clears_and_writes_sixteen_words() {
        assert_eq!(R623HF_4F7B90_GATE_VA, 0x0082_5D6C);
        assert_eq!(R623HF_4F7B90_GATE, [0u32; 7]);
        assert_eq!(R623HF_4F7B90_DWORD_BEFORE, [1u32; 7]);
        assert_eq!(R623HF_4F7B90_CLEAR_VA, 0x005B_4742);
        assert_eq!(R623HF_4F7B90_CLEAR_LEN, 0x12);
        assert_eq!(R623HF_4F7B90_WORD_VAS[0], 0x005B_44E4);
        assert_eq!(R623HF_4F7B90_WORD_VAS[14], 0x005B_4728);
        assert_eq!(R623HF_4F7B90_WORD_VAS[15], 0x005B_4748);
        assert_eq!(R623HF_4F7B90_WORDS_BEFORE[0][14], 308);
        assert_eq!(R623HF_4F7B90_WORDS_BEFORE[0][15], 1);
        assert_eq!(R623HF_4F7B90_WORDS_AFTER[14], 0);
        assert_eq!(R623HF_4F7B90_WORDS_AFTER[15], 1);
        assert_eq!(R623HF_4F7B90_CLEAR_BEFORE, [1, 1, 1, 1, 1, 1, 1, 0, 0]);
        assert_eq!(R623HF_4F7B90_CLEAR_AFTER, [0, 0, 0, 1, 0, 0, 0, 0, 0]);
        assert_eq!(
            &R623HF_CODE[10][0x08..0x0F],
            &[0x83, 0x3D, 0x6C, 0x5D, 0x82, 0x00, 0x00]
        );
        assert_eq!(
            &R623HF_CODE[10][0x15..0x1A],
            &[0xBB, 0x12, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R623HF_CODE[10][0x1A..0x1F],
            &[0xB8, 0x42, 0x47, 0x5B, 0x00]
        );
        assert_eq!(
            &R623HF_CODE[10][0x2F..0x35],
            &[0x89, 0x0D, 0xD4, 0x31, 0x5B, 0x00]
        );
        assert_eq!(
            &R623HF_CODE[10][0x53..0x59],
            &[0x66, 0x89, 0x15, 0x48, 0x47, 0x5B]
        );
        assert_eq!(
            &R623HF_CODE[10][0x9C..0xA2],
            &[0x66, 0x89, 0x35, 0x00, 0x45, 0x5B]
        );

        // In every dump the gate is zero, so the observed state is untouched.
        let mut words = R623HF_4F7B90_WORDS_BEFORE[0];
        let mut dword = R623HF_4F7B90_DWORD_BEFORE[0];
        let mut clear = R623HF_4F7B90_CLEAR_BEFORE;
        assert_eq!(
            r623hf_4f7b90(R623HF_4F7B90_GATE[0], &mut words, &mut dword, &mut clear),
            None
        );
        assert_eq!(words, R623HF_4F7B90_WORDS_BEFORE[0]);
        assert_eq!(dword, 1);
        assert_eq!(clear, R623HF_4F7B90_CLEAR_BEFORE);

        // Taken branch: clear 18 bytes then publish the 16 words and return 1.
        let mut words = [0u16; 16];
        let mut dword = 5u32;
        let mut clear = R623HF_4F7B90_CLEAR_BEFORE;
        assert_eq!(
            r623hf_4f7b90(1, &mut words, &mut dword, &mut clear),
            Some(1)
        );
        assert_eq!(words, R623HF_4F7B90_WORDS_AFTER);
        assert_eq!(dword, 0);
        assert_eq!(clear, R623HF_4F7B90_CLEAR_AFTER);
        // The 0x5B4748 word is inside the cleared 18-byte range and is re-set.
        let off = (0x005B_4748u32 - R623HF_4F7B90_CLEAR_VA) / 2;
        assert_eq!(off, 3);
        assert_eq!(clear[off as usize], 1);
        // Dword before is the gate=0 run's previous value (1 in every dump).
        assert_eq!(R623HF_4F7B90_DWORD_BEFORE[0], 1);
    }

    // ---- sub_528C20 -------------------------------------------------------
    fn r623hf_528c20(flag: u32, mode: u32, tuning: &mut [u8; 8], mode_bytes: &mut [u8; 4]) {
        if flag & 8 != 0 {
            *tuning = R623HF_528C20_TUNING_AFTER;
        }
        *mode_bytes = if mode == 4 {
            R623HF_528C20_MODE_BYTES_FOUR
        } else {
            R623HF_528C20_MODE_BYTES_ELSE
        };
    }

    #[test]
    fn r623hf_528c20_clears_three_buffers_then_publishes_colour_presets() {
        assert_eq!(R623HF_528C20_CLEAR, 0x0054_7C8C);
        assert_eq!(
            R623HF_528C20_CLEARS,
            [
                (0x0087_F76C, 76_800),
                (0x0089_236C, 24_000),
                (0x0089_812C, 128)
            ]
        );
        assert_eq!(R623HF_528C20_FLAG, [8u32; 7]);
        assert_eq!(R623HF_528C20_MODE, [0u32; 7]);
        assert_eq!(R623HF_528C20_TUNING_BEFORE[5][0], 0xFF);
        assert_eq!(R623HF_528C20_TUNING_BEFORE[0], R623HF_528C20_TUNING_AFTER);
        assert_eq!(R623HF_528C20_MODE_BYTES_BEFORE[0], [0xFF, 0x7F, 0, 0]);
        assert_eq!(
            &R623HF_CODE[11][0x05..0x0A],
            &[0xBA, 0x00, 0x2C, 0x01, 0x00]
        );
        assert_eq!(
            &R623HF_CODE[11][0x14..0x19],
            &[0xBA, 0xC0, 0x5D, 0x00, 0x00]
        );
        assert_eq!(
            &R623HF_CODE[11][0xA3..0xA8],
            &[0xBA, 0x80, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R623HF_CODE[11][0x23..0x2A],
            &[0xF6, 0x05, 0xC0, 0x87, 0x82, 0x00, 0x08]
        );
        assert_eq!(
            &R623HF_CODE[11][0x61..0x68],
            &[0x83, 0x3D, 0xE4, 0x4C, 0x7C, 0x00, 0x04]
        );

        // Captured state: flag=8 (bit 3 set), mode=0 (not 4) in all 7 dumps.
        for i in 0..7 {
            let mut tuning = R623HF_528C20_TUNING_BEFORE[i];
            let mut mode_bytes = R623HF_528C20_MODE_BYTES_BEFORE[i];
            r623hf_528c20(
                R623HF_528C20_FLAG[i],
                R623HF_528C20_MODE[i],
                &mut tuning,
                &mut mode_bytes,
            );
            assert_eq!(tuning, R623HF_528C20_TUNING_AFTER);
            assert_eq!(mode_bytes, R623HF_528C20_MODE_BYTES_ELSE);
        }
        // Dialog currently holds all 0xFF in the tuning block and is overwritten.
        let mut tuning = R623HF_528C20_TUNING_BEFORE[5];
        let mut mode_bytes = R623HF_528C20_MODE_BYTES_BEFORE[5];
        r623hf_528c20(8, 0, &mut tuning, &mut mode_bytes);
        assert_eq!(tuning, R623HF_528C20_TUNING_AFTER);
        // flag bit absent -> tuning untouched; mode 4 -> four zero bytes.
        let mut tuning = R623HF_528C20_TUNING_BEFORE[5];
        r623hf_528c20(0, 4, &mut tuning, &mut mode_bytes);
        assert_eq!(tuning, R623HF_528C20_TUNING_BEFORE[5]);
        assert_eq!(mode_bytes, [0, 0, 0, 0]);
        let mut tuning = R623HF_528C20_TUNING_AFTER;
        r623hf_528c20(8, 4, &mut tuning, &mut mode_bytes);
        assert_eq!(tuning, R623HF_528C20_TUNING_AFTER);
        assert_eq!(mode_bytes, R623HF_528C20_MODE_BYTES_FOUR);
        // 0x12C00 = 76800, 0x5DC0 = 24000, 0x80 = 128.
        assert_eq!(R623HF_528C20_CLEARS[0].1, 0x12C00);
        assert_eq!(R623HF_528C20_CLEARS[1].1, 0x5DC0);
        assert_eq!(R623HF_528C20_CLEARS[2].1, 0x80);
    }

    // ---- sub_49FD00 -------------------------------------------------------
    #[derive(Debug, PartialEq)]
    struct R623hf49fd00Call {
        text: Vec<u8>,
        edx: u32,
        ebx: u32,
    }

    fn r623hf_49fd00(
        raw: &[&[u8]; 22],
        keys: &[u32; 22],
        calls: &mut Vec<R623hf49fd00Call>,
    ) -> i32 {
        calls.push(R623hf49fd00Call {
            text: R623HF_49FD00_INITIAL_STR.to_vec(),
            edx: R623HF_49FD00_INITIAL_EDX,
            ebx: 0,
        });
        for i in 0..22 {
            let mut b = raw[i].to_vec();
            for x in &mut b {
                *x = x.wrapping_sub(R623HF_49FD00_SUB);
            }
            calls.push(R623hf49fd00Call {
                text: b,
                edx: keys[i],
                ebx: i as u32 + 1,
            });
        }
        21
    }

    #[test]
    fn r623hf_49fd00_decodes_22_cheat_words_and_emits_23_callbacks() {
        assert_eq!(R623HF_49FD00_PTR_TABLE_VA, 0x005B_856C);
        assert_eq!(R623HF_49FD00_KEY_TABLE_VA, 0x005B_85C4);
        assert_eq!(R623HF_49FD00_PTR_TABLE[0], 0x005B_84A8);
        assert_eq!(R623HF_49FD00_PTR_TABLE[11], 0x005B_8508);
        assert_eq!(R623HF_49FD00_PTR_TABLE[21], 0x005B_8558);
        assert_eq!(R623HF_49FD00_KEYS[0], 49);
        assert_eq!(R623HF_49FD00_KEYS[12], 12);
        assert_eq!(R623HF_49FD00_KEYS[21], 0);
        assert_eq!(R623HF_49FD00_INITIAL_STR_VA, 0x0059_7A7D);
        assert_eq!(R623HF_49FD00_INITIAL_STR, b"TR 00-15:");
        assert_eq!(R623HF_49FD00_INITIAL_EDX, 0x30);
        assert_eq!(R623HF_49FD00_LOOP_LIMIT, 22);
        assert_eq!(R623HF_49FD00_SUB, 9);
        assert_eq!(R623HF_49FD00_FRAME, 0x110);
        assert_eq!(R623HF_49FD00_BUF_LEN, 0x100);
        assert_eq!(
            &R623HF_CODE[12][0x1C..0x21],
            &[0xBA, 0x30, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R623HF_CODE[12][0x21..0x26],
            &[0xB8, 0x7D, 0x7A, 0x59, 0x00]
        );
        assert_eq!(&R623HF_CODE[12][0x26..0x29], &[0xFF, 0x55, 0xFC]);
        assert_eq!(
            &R623HF_CODE[12][0x4E..0x56],
            &[0x80, 0xAC, 0x28, 0xF0, 0xFE, 0xFF, 0xFF, 0x09]
        );
        assert_eq!(
            &R623HF_CODE[12][0x61..0x67],
            &[0x8B, 0x14, 0x85, 0xC4, 0x85, 0x5B]
        );
        assert_eq!(
            &R623HF_CODE[12][0x77..0x7D],
            &[0x83, 0x7D, 0xF0, 0x16, 0x7D, 0x31]
        );

        for i in 0..22 {
            let decoded: Vec<u8> = R623HF_49FD00_RAW[i]
                .iter()
                .map(|b| b.wrapping_sub(R623HF_49FD00_SUB))
                .collect();
            assert_eq!(decoded, R623HF_49FD00_DECODED[i], "i={i}");
        }
        assert_eq!(R623HF_49FD00_DECODED[0], b"ACAR");
        assert_eq!(R623HF_49FD00_DECODED[12], b"SKYVIEW");
        assert_eq!(R623HF_49FD00_DECODED[21], b"RESETYA");

        let mut calls = Vec::new();
        let ret = r623hf_49fd00(&R623HF_49FD00_RAW, &R623HF_49FD00_KEYS, &mut calls);
        assert_eq!(ret, 21);
        assert_eq!(calls.len(), 23);
        assert_eq!(calls[0].text, b"TR 00-15:".to_vec());
        assert_eq!(calls[0].edx, 0x30);
        assert_eq!(calls[0].ebx, 0);
        assert_eq!(calls[1].text, b"ACAR".to_vec());
        assert_eq!(calls[1].edx, 49);
        assert_eq!(calls[1].ebx, 1);
        assert_eq!(calls[12].text, b"MADLAND".to_vec());
        assert_eq!(calls[12].edx, 56);
        assert_eq!(calls[12].ebx, 12);
        assert_eq!(calls[13].text, b"SKYVIEW".to_vec());
        assert_eq!(calls[13].edx, 12);
        assert_eq!(calls[13].ebx, 13);
        assert_eq!(calls[22].text, b"RESETYA".to_vec());
        assert_eq!(calls[22].edx, 0);
        assert_eq!(calls[22].ebx, 22);
        assert_eq!(calls[13].text.len(), 7);
        assert_eq!(calls[22].text.len(), 7);
    }

    // ---- sub_403CD0 -------------------------------------------------------
    #[derive(Debug, PartialEq)]
    struct R623hf403cd0Menu {
        eax_index: i32,
        edx_field: i32,
        ecx_state: u32,
        ebx_v4: i32,
    }

    #[derive(Debug, PartialEq)]
    struct R623hf403cd0Outcome {
        ret: u32,
        menu: Option<R623hf403cd0Menu>,
        selected: bool,
        notified: bool,
        flags: u8,
    }

    #[allow(clippy::too_many_arguments)]
    fn r623hf_403cd0(
        a1: u32,
        index_field: i32,
        field_f8: i32,
        slot_zero: bool,
        level: u32,
        is_661d08: bool,
        menu_state: u32,
        flags: &mut u8,
    ) -> R623hf403cd0Outcome {
        let mut v4 = if (index_field as u32) & 1 != 0 { 6 } else { 7 };
        let mut menu = None;
        let mut selected = false;
        let mut notified = false;
        if slot_zero {
            if level != 0 {
                v4 = 14 - v4;
            }
            menu = Some(R623hf403cd0Menu {
                eax_index: index_field,
                edx_field: field_f8,
                ecx_state: menu_state,
                ebx_v4: v4,
            });
            if is_661d08 {
                selected = true;
            }
            notified = true;
        }
        *flags |= R623HF_403CD0_FLAG_SET;
        R623hf403cd0Outcome {
            ret: a1,
            menu,
            selected,
            notified,
            flags: *flags,
        }
    }

    #[test]
    fn r623hf_403cd0_zero_slot_calls_menu_select_notify_and_latches_bit8() {
        assert_eq!(R623HF_403CD0_TABLE_VA, 0x0087_F364);
        assert_eq!(R623HF_403CD0_TABLE_STRIDE, 0x50);
        assert_eq!(R623HF_403CD0_TABLE_SLOTS, 8);
        assert_eq!(R623HF_403CD0_SLOTS_NONZERO, [0u16; 7]);
        assert_eq!(R623HF_403CD0_LEVEL, [0u32; 7]);
        assert_eq!(R623HF_403CD0_MENU_STATE, [559, 466, 468, 669, 674, 0, 470]);
        assert_eq!(R623HF_403CD0_MENU_STATE[0], 559);
        assert_eq!(R623HF_403CD0_PTR[0], 0x0066_1D98);
        assert_eq!(R623HF_403CD0_PTR[5], 0);
        assert_eq!(R623HF_403CD0_PTR[6], 0x0066_1D98);
        assert_eq!(
            &R623HF_CODE[13][0x10..0x16],
            &[0x8B, 0x90, 0xC8, 0x06, 0x00, 0x00]
        );
        assert_eq!(
            &R623HF_CODE[13][0x32..0x39],
            &[0xF6, 0x80, 0xC8, 0x06, 0x00, 0x00, 0x01]
        );
        assert_eq!(
            &R623HF_CODE[13][0x3B..0x42],
            &[0xC7, 0x45, 0xFC, 0x06, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R623HF_CODE[13][0x44..0x4B],
            &[0xC7, 0x45, 0xFC, 0x07, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R623HF_CODE[13][0x4B..0x52],
            &[0x83, 0x3D, 0xF0, 0x4C, 0x7C, 0x00, 0x00]
        );
        assert_eq!(
            &R623HF_CODE[13][0xA9..0xB0],
            &[0x80, 0x88, 0xC5, 0x06, 0x00, 0x00, 0x08]
        );

        let a1 = 0x1122_3344u32;
        let mut flags = 0x02u8;
        let o = r623hf_403cd0(a1, 0, 0x1234, true, 0, false, 559, &mut flags);
        assert_eq!(o.ret, a1);
        assert_eq!(
            o.menu,
            Some(R623hf403cd0Menu {
                eax_index: 0,
                edx_field: 0x1234,
                ecx_state: 559,
                ebx_v4: 7
            })
        );
        assert!(!o.selected);
        assert!(o.notified);
        assert_eq!(o.flags, 0x0A);
        assert_eq!(flags, 0x0A);

        let mut flags = 0u8;
        let o = r623hf_403cd0(a1, 5, 0x1234, true, 0, true, 559, &mut flags);
        assert_eq!(o.menu.unwrap().ebx_v4, 6);
        assert!(o.selected);
        assert!(o.notified);

        // Slot present: no calls, but bit 8 still latches.
        let mut flags = 0x01u8;
        let o = r623hf_403cd0(a1, 0, 0x1234, false, 0, true, 559, &mut flags);
        assert_eq!(o.ret, a1);
        assert_eq!(o.menu, None);
        assert!(!o.selected);
        assert!(!o.notified);
        assert_eq!(o.flags, 0x09);

        // level != 0 flips v4 to 14 - v4.
        let mut flags = 0u8;
        let o = r623hf_403cd0(a1, 0, 0, true, 1, false, 0, &mut flags);
        assert_eq!(o.menu.unwrap().ebx_v4, 7);
        let flags2 = 0u8;
        let mut flags = flags2;
        let o = r623hf_403cd0(a1, 1, 0, true, 1, false, 0, &mut flags);
        assert_eq!(o.menu.unwrap().ebx_v4, 8);
        assert_eq!(o.flags, 8);
        assert_eq!(a1.wrapping_add(0), a1);
    }
}
