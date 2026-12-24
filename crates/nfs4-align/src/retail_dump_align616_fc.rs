//! Round 616 Batch FC -- dump-numeric alignment of 14 functions (122-128 B).
//!
//! Evidence: every code byte, direct `call rel32` target, immediate and data
//! table below comes from the seven sparse read-only dumps (`pairfinal`,
//! `gstatecheck`, `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`,
//! `pause`) read through `tools/research/dump_align_kit.py` (ranges sidecars;
//! never indexed by VA).  All 14 bodies are byte-identical in 7/7 dumps
//! (`kit.code_pin(ea, size)`); dump globals are quoted with their exact values
//! (and per-dump differences noted where the dialog snapshot differs).
//! No image or perceptual metric is used.
//!
//! | # | EA | size | dumped shape |
//! |---|---|---|---|
//! | 1 | 0x0041CC00 | 122 | clamp(a2+1,0,15); 1<<(15-v3) & table[a1] |
//! | 2 | 0x004888E0 | 122 | alloc(0x596645,12,16), zero 12, append to list at a1+4 |
//! | 3 | 0x0042E9C0 | 123 | flag[a1]=1; alloc(0xFFFFFFFF,1,0,0,64) -> slot by a1 |
//! | 4 | 0x0047EE00 | 123 | scan rows from (a1+0x16)>>16; match -> index else -1 |
//! | 5 | 0x004520F0 | 124 | lookup; fail 2.0f; else (float)(sub_475E50/2) |
//! | 6 | 0x004C4060 | 124 | init 0x68-byte object from 0x5BA268/0x5C3A30 |
//! | 7 | 0x004094D0 | 125 | flag & table[a2] guard; callback; OR for 2..17 |
//! | 8 | 0x004213C0 | 125 | lazy init; three sub_530080 ids; sub_481A00(2,..) |
//! | 9 | 0x005562A0 | 126 | CS guard; dedup insert into 8 dword slots |
//! | 10 | 0x00576D20 | 127 | hash byte; len=a1[0xd]+6; virtual call; word at +0x32 |
//! | 11 | 0x00477880 | 128 | copy sub_477830(v[1..4]) (+v[20..23] if mode==1) |
//! | 12 | 0x004B2D60 | 128 | i16 thresholds 30/25: return 0/1/2/3 |
//! | 13 | 0x00518B50 | 128 | 8 rows x 112 B; key at +56; flag at +40 |
//! | 14 | 0x00582970 | 128 | MMX blend do-while; 32.32 accumulator; weights |

#![allow(dead_code)]

pub const R616FC_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R616FC_NAMES: [&str; 14] = [
    "sub_41CC00",
    "sub_4888E0",
    "sub_42E9C0",
    "sub_47EE00",
    "sub_4520F0",
    "sub_4C4060",
    "sub_4094D0",
    "sub_4213C0",
    "sub_5562A0",
    "sub_576D20",
    "sub_477880",
    "sub_4B2D60",
    "sub_518B50",
    "sub_582970",
];

pub const R616FC_EAS: [u32; 14] = [
    0x0041CC00, 0x004888E0, 0x0042E9C0, 0x0047EE00, 0x004520F0, 0x004C4060, 0x004094D0, 0x004213C0,
    0x005562A0, 0x00576D20, 0x00477880, 0x004B2D60, 0x00518B50, 0x00582970,
];

pub const R616FC_SIZES: [u16; 14] = [
    122, 122, 123, 123, 124, 124, 125, 125, 126, 127, 128, 128, 128, 128,
];

pub const R616FC_CODE_SHA256: [&str; 14] = [
    "a98be0fcd3a5384fa1e26aba285434d50814292c076b9cc5f702d5f7b36f254f",
    "1616b5e51905fd7aaf83c9e9c351b4c1bae799997334e9da76c694ed0bfebcc4",
    "8f10b6b4bf3600b5aa434c9e7172e3a9a606a2f89d806b357a4a8f3ac1bd1d43",
    "7c26db00655774e4deb61f0d7eaa9909da9a1b7fb7bb578320c3b9ca2c775cd9",
    "0a698ad4ca8d18c0a7cc40c804a9b80c0b28e082fa4a0caae1b1efb853852220",
    "d12b1400be643666a855cb1cd5b040b859337b300f44662f2a57113e2f4dc298",
    "f573fabe31d2f14fb20e4d29af5af136a5b51ed319f3a145799c953270156cb3",
    "00f339c745188d6033de751d8724be9088be96d61d4ae66d987a4c81bacd1601",
    "da00502190914e950834e4530f9c39a2346b0c266a7568d0574e70075143021c",
    "107826e36a778f2c804d3f5a0a301d8eb2ee593d8b6c1faa121f1fc5ba707151",
    "0d9bef1635e55bb2b80f057d88d409621c17c8c819ed415f336967daaa05748d",
    "ea8543c6e3c0ddb367166a6c7532dc443625ac399cd2137c43f18653ac87958b",
    "1546cb36a96c8fd14e8efb92c0bca42de9c6c7daf7ffaca62185bc3e6c4da11d",
    "994312fd2c6acbbc275110ef5ab856beddf3b5fd4def8a94ca5da6d144fcfda0",
];

pub const R616FC_CODE_FNV64: [u64; 14] = [
    0xA5B2077F1EF7B751,
    0x43E6B3EAD13C3AAA,
    0x3B0E17AC6A64D515,
    0x37BAB4A9063FB24C,
    0x82A1FB9CB7BD2EB7,
    0x2CCC08AED22A6B3A,
    0xA3F421520D362551,
    0xB8945756BD0F1087,
    0x3A2BB951800D87F7,
    0x53DEBF66E1070F2B,
    0x5D90674EC6D54F3F,
    0xEAA916F21F43C03E,
    0x3255FF74622DE0EC,
    0xCFB4BFB7B273FDB4,
];

pub const R616FC_CODE: [&[u8]; 14] = [
    &[
        0x51, 0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xEC, 0x89, 0x55, 0xF0, 0xB8,
        0x07, 0x00, 0x00, 0x00, 0x8B, 0x55, 0xF0, 0x29, 0xD0, 0x89, 0x45, 0xF8, 0xB8, 0x08, 0x00,
        0x00, 0x00, 0x8B, 0x4D, 0xF8, 0x29, 0xC8, 0x89, 0x45, 0xF4, 0x83, 0x7D, 0xF4, 0x00, 0x7D,
        0x05, 0x31, 0xF6, 0x89, 0x75, 0xF4, 0x83, 0x7D, 0xF4, 0x10, 0x7C, 0x07, 0xC7, 0x45, 0xF4,
        0x0F, 0x00, 0x00, 0x00, 0xB8, 0x0F, 0x00, 0x00, 0x00, 0x2B, 0x45, 0xF4, 0x88, 0xC1, 0xB8,
        0x01, 0x00, 0x00, 0x00, 0xD3, 0xE0, 0x89, 0x45, 0xFC, 0x8B, 0x55, 0xEC, 0x8D, 0x04, 0x95,
        0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1, 0xE0, 0x02, 0x01, 0xC2, 0xA1, 0xA4, 0xF1, 0x64,
        0x00, 0xC1, 0xE2, 0x02, 0x8B, 0x44, 0x02, 0x4C, 0x23, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5E,
        0x59, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0xBB, 0x10, 0x00, 0x00,
        0x00, 0xBA, 0x0C, 0x00, 0x00, 0x00, 0xB8, 0x45, 0x66, 0x59, 0x00, 0xE8, 0x91, 0xD0, 0x0B,
        0x00, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x75, 0x04, 0x31, 0xC0, 0xEB, 0x48, 0x8B,
        0x45, 0xF8, 0xBB, 0x0C, 0x00, 0x00, 0x00, 0x31, 0xD2, 0xE8, 0xF5, 0xE2, 0x0B, 0x00, 0x8B,
        0x45, 0xF4, 0x8B, 0x40, 0x04, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x75, 0x0B, 0x8B,
        0x45, 0xF8, 0x8B, 0x55, 0xF4, 0x89, 0x42, 0x04, 0xEB, 0x1A, 0x8B, 0x45, 0xFC, 0x83, 0x38,
        0x00, 0x74, 0x0A, 0x8B, 0x45, 0xFC, 0x8B, 0x00, 0x89, 0x45, 0xFC, 0xEB, 0xEE, 0x8B, 0x45,
        0xF8, 0x8B, 0x55, 0xFC, 0x89, 0x02, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A,
        0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC,
        0xBA, 0x01, 0x00, 0x00, 0x00, 0x89, 0x14, 0x85, 0x60, 0xF3, 0x5C, 0x00, 0x83, 0x7D, 0xFC,
        0x04, 0x75, 0x17, 0x6A, 0x40, 0xA1, 0xD4, 0xF0, 0x5C, 0x00, 0x31, 0xC9, 0x31, 0xDB, 0xE8,
        0xFF, 0xF7, 0xFF, 0xFF, 0xA3, 0x74, 0xF2, 0x5C, 0x00, 0xEB, 0x3C, 0x83, 0x7D, 0xFC, 0x05,
        0x75, 0x1C, 0x6A, 0x40, 0xA1, 0xD4, 0xF0, 0x5C, 0x00, 0x31, 0xC9, 0x31, 0xDB, 0xE8, 0xE2,
        0xF7, 0xFF, 0xFF, 0xA3, 0x7C, 0xF2, 0x5C, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
        0x6A, 0x40, 0xA1, 0xD4, 0xF0, 0x5C, 0x00, 0x31, 0xC9, 0x31, 0xDB, 0xE8, 0xC6, 0xF7, 0xFF,
        0xFF, 0x8B, 0x55, 0xFC, 0x89, 0x04, 0xD5, 0xCC, 0xF2, 0x5C, 0x00, 0x89, 0xEC, 0x5D, 0x5A,
        0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x31,
        0xD2, 0x89, 0x55, 0xFC, 0xEB, 0x06, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x8B, 0x45, 0xF4,
        0x8B, 0x58, 0x16, 0xC1, 0xFB, 0x10, 0x8B, 0x55, 0xFC, 0x01, 0xDA, 0x8D, 0x04, 0xD5, 0x00,
        0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1, 0xE0, 0x02, 0x29, 0xD0, 0x83, 0x3C, 0xC5, 0x34, 0xDB,
        0x68, 0x00, 0x00, 0x74, 0x2F, 0x8B, 0x4D, 0xF8, 0x8B, 0x55, 0xFC, 0x01, 0xDA, 0x8D, 0x04,
        0xD5, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1, 0xE0, 0x02, 0x29, 0xD0, 0x89, 0xCA, 0x8B,
        0x04, 0xC5, 0x4C, 0xDB, 0x68, 0x00, 0xE8, 0x1B, 0xFF, 0xFF, 0xFF, 0x85, 0xC0, 0x75, 0x02,
        0xEB, 0xAA, 0x8B, 0x45, 0xFC, 0xEB, 0x05, 0xB8, 0xFF, 0xFF, 0xFF, 0xFF, 0x89, 0xEC, 0x5D,
        0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0xC4, 0x00, 0x00, 0x00, 0x81, 0xED, 0x82,
        0x00, 0x00, 0x00, 0x89, 0x45, 0x66, 0x8D, 0x4D, 0xBE, 0x8D, 0x55, 0x66, 0x31, 0xDB, 0x31,
        0xC0, 0xE8, 0xDC, 0xEF, 0xFF, 0xFF, 0x89, 0x45, 0x6A, 0x83, 0x7D, 0x6A, 0x00, 0x75, 0x09,
        0xC7, 0x45, 0x7A, 0x00, 0x00, 0x00, 0x40, 0xEB, 0x38, 0x8D, 0x45, 0xC6, 0xE8, 0x22, 0x13,
        0x02, 0x00, 0x89, 0x45, 0x72, 0x8B, 0x45, 0x72, 0xE8, 0x17, 0x3D, 0x02, 0x00, 0x89, 0x45,
        0x6E, 0x8B, 0x45, 0x66, 0x89, 0x45, 0x76, 0x8B, 0x45, 0x76, 0xFF, 0x45, 0x76, 0x8B, 0x45,
        0x6E, 0x8B, 0x55, 0x6E, 0xC1, 0xFA, 0x1F, 0x2B, 0xC2, 0xD1, 0xF8, 0x89, 0x45, 0x7E, 0xDB,
        0x45, 0x7E, 0xD9, 0x5D, 0x7A, 0xD9, 0x45, 0x7A, 0x8D, 0xA5, 0x82, 0x00, 0x00, 0x00, 0x5D,
        0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC,
        0x8B, 0x45, 0xFC, 0xE8, 0xE9, 0xF0, 0xFF, 0xFF, 0x8B, 0x55, 0xF8, 0x89, 0x42, 0x14, 0x8B,
        0x45, 0xF8, 0xC7, 0x40, 0x1C, 0x04, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0xC7, 0x40, 0x20,
        0x01, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0xC6, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0xB9, 0x07,
        0x00, 0x00, 0x00, 0xC7, 0x40, 0x64, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0xBE, 0x68,
        0xA2, 0x5B, 0x00, 0x8D, 0x78, 0x3C, 0xF3, 0xA5, 0x8B, 0x45, 0xF8, 0xC7, 0x40, 0x18, 0x00,
        0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0xBE, 0x30, 0x3A, 0x5C, 0x00, 0x8D, 0x78, 0x58, 0xA5,
        0xA5, 0xA5, 0x8B, 0x45, 0xF8, 0xC7, 0x40, 0x38, 0x00, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D,
        0x5F, 0x5E, 0x59, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x89, 0x5D, 0xFC,
        0x8B, 0x55, 0xF8, 0x8B, 0x45, 0xF4, 0x8B, 0x80, 0x90, 0x02, 0x00, 0x00, 0x85, 0x04, 0x95,
        0x00, 0xBD, 0x5C, 0x00, 0x74, 0x06, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3, 0x8B, 0x5D, 0xF8,
        0x8B, 0x55, 0xFC, 0x8B, 0x45, 0xF4, 0xE8, 0x98, 0xCC, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0x83,
        0xE8, 0x02, 0x83, 0xF8, 0x10, 0x77, 0x1C, 0xFF, 0x24, 0x85, 0x88, 0x94, 0x40, 0x00, 0x8B,
        0x45, 0xF8, 0x8B, 0x14, 0x85, 0x00, 0xBD, 0x5C, 0x00, 0x8B, 0x45, 0xF4, 0x09, 0x90, 0x90,
        0x02, 0x00, 0x00, 0xEB, 0x15, 0x8B, 0x45, 0xF8, 0x8B, 0x14, 0x85, 0x00, 0xBD, 0x5C, 0x00,
        0xF7, 0xD2, 0x8B, 0x45, 0xF4, 0x21, 0x90, 0x90, 0x02, 0x00, 0x00, 0xB8, 0x01, 0x00, 0x00,
        0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0x3D, 0x5C, 0xEA, 0x5C, 0x00, 0x00, 0x75, 0x05,
        0xE8, 0x0C, 0x03, 0x00, 0x00, 0xB9, 0x01, 0x00, 0x00, 0x00, 0xB8, 0xE0, 0x00, 0x00, 0x00,
        0xBB, 0x5B, 0x22, 0x59, 0x00, 0x89, 0x0D, 0x60, 0xEA, 0x5C, 0x00, 0xE8, 0x92, 0xEC, 0x10,
        0x00, 0xA3, 0x98, 0xEB, 0x5C, 0x00, 0xB8, 0xA1, 0x02, 0x00, 0x00, 0x89, 0x1D, 0x9C, 0xEB,
        0x5C, 0x00, 0xE8, 0x7D, 0xEC, 0x10, 0x00, 0xA3, 0xA0, 0xEB, 0x5C, 0x00, 0xB8, 0xA0, 0x02,
        0x00, 0x00, 0xE8, 0x6E, 0xEC, 0x10, 0x00, 0x68, 0x90, 0x0E, 0x42, 0x00, 0x6A, 0x00, 0xBA,
        0x98, 0xEB, 0x5C, 0x00, 0x6A, 0x00, 0xB9, 0xA0, 0xEB, 0x5C, 0x00, 0xBB, 0x02, 0x00, 0x00,
        0x00, 0x6A, 0x00, 0xA3, 0xA4, 0xEB, 0x5C, 0x00, 0x89, 0xD8, 0xE8, 0xC8, 0x05, 0x06, 0x00,
        0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x89, 0xC6, 0x8B, 0x15, 0xE4, 0xA9, 0x9E, 0x00, 0xBB, 0xFF, 0xFF,
        0xFF, 0xFF, 0x85, 0xD2, 0x74, 0x4D, 0x8B, 0x0D, 0xE4, 0xA9, 0x9E, 0x00, 0x51, 0xFF, 0x15,
        0xF0, 0xF4, 0x58, 0x00, 0x31, 0xD2, 0x31, 0xC0, 0x83, 0xB8, 0xB0, 0xA9, 0x9E, 0x00, 0x00,
        0x75, 0x04, 0x85, 0xDB, 0x7C, 0x36, 0x3B, 0xB0, 0xB0, 0xA9, 0x9E, 0x00, 0x74, 0x32, 0x42,
        0x83, 0xC0, 0x04, 0x83, 0xFA, 0x08, 0x7C, 0xE2, 0x83, 0xFB, 0xFF, 0x74, 0x07, 0x89, 0x34,
        0x9D, 0xB0, 0xA9, 0x9E, 0x00, 0x8B, 0x15, 0xE4, 0xA9, 0x9E, 0x00, 0x52, 0xFF, 0x15, 0xD0,
        0xF5, 0x58, 0x00, 0x5E, 0x5A, 0x59, 0x5B, 0xC3, 0xE8, 0x29, 0xFF, 0xFF, 0xFF, 0xEB, 0xAC,
        0x89, 0xD3, 0xEB, 0xCE, 0xA1, 0xE4, 0xA9, 0x9E, 0x00, 0x50, 0xFF, 0x15, 0xD0, 0xF5, 0x58,
        0x00, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x56, 0x57, 0x55, 0x83, 0xEC, 0x08, 0x89, 0xC1, 0x89, 0xD3, 0x89, 0xD0, 0x8B,
        0x3A, 0xE8, 0x4B, 0xFF, 0xFF, 0xFF, 0x31, 0xED, 0x31, 0xD2, 0x8A, 0x51, 0x0D, 0x25, 0xFF,
        0x00, 0x00, 0x00, 0x83, 0xC2, 0x06, 0x88, 0x41, 0x0F, 0x89, 0x14, 0x24, 0x31, 0xD2, 0x8D,
        0x71, 0x0C, 0x8A, 0x51, 0x0D, 0x89, 0xF0, 0x83, 0xC2, 0x06, 0xE8, 0xC4, 0xFE, 0xFF, 0xFF,
        0x8B, 0x43, 0x04, 0x89, 0x44, 0x24, 0x04, 0x89, 0xF2, 0x8B, 0x74, 0x24, 0x04, 0x8B, 0x1C,
        0x24, 0x89, 0xF8, 0xFF, 0x56, 0x18, 0x8B, 0x14, 0x24, 0x39, 0xD0, 0x75, 0x19, 0x31, 0xD0,
        0x66, 0x8B, 0x47, 0x32, 0xBD, 0x01, 0x00, 0x00, 0x00, 0x89, 0x41, 0x08, 0x89, 0xE8, 0x83,
        0xC4, 0x08, 0x5D, 0x5F, 0x5E, 0x59, 0x5B, 0xC3, 0x89, 0x69, 0x08, 0x89, 0xE8, 0x83, 0xC4,
        0x08, 0x5D, 0x5F, 0x5E, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0xA1, 0xEC, 0x4B, 0x7C, 0x00, 0xE8, 0xA0, 0x8A, 0x06,
        0x00, 0x89, 0x45, 0xFC, 0x83, 0x3D, 0xEC, 0x4B, 0x7C, 0x00, 0x01, 0x75, 0x30, 0x8B, 0x45,
        0xFC, 0x8B, 0x40, 0x50, 0xE8, 0x89, 0xFF, 0xFF, 0xFF, 0xA3, 0xA8, 0x4B, 0x7C, 0x00, 0x8B,
        0x45, 0xFC, 0x8B, 0x40, 0x54, 0xE8, 0x79, 0xFF, 0xFF, 0xFF, 0xA3, 0xAC, 0x4B, 0x7C, 0x00,
        0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x58, 0xE8, 0x69, 0xFF, 0xFF, 0xFF, 0xA3, 0xB0, 0x4B, 0x7C,
        0x00, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x04, 0xE8, 0x59, 0xFF, 0xFF, 0xFF, 0xA3, 0x54, 0x4B,
        0x7C, 0x00, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x08, 0xE8, 0x49, 0xFF, 0xFF, 0xFF, 0xA3, 0x58,
        0x4B, 0x7C, 0x00, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x0C, 0xE8, 0x39, 0xFF, 0xFF, 0xFF, 0xA3,
        0x5C, 0x4B, 0x7C, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x89, 0x5D, 0xFC,
        0x8B, 0x45, 0xF4, 0x66, 0x83, 0x78, 0x5A, 0x01, 0x75, 0x06, 0x31, 0xC0, 0x89, 0xEC, 0x5D,
        0xC3, 0x8B, 0x45, 0xF4, 0x8B, 0x50, 0x26, 0xC1, 0xFA, 0x10, 0x8B, 0x45, 0xF4, 0x8B, 0x40,
        0x28, 0xC1, 0xF8, 0x10, 0x01, 0xD0, 0x83, 0xE8, 0x1E, 0x3B, 0x45, 0xF8, 0x7E, 0x06, 0x31,
        0xC0, 0x89, 0xEC, 0x5D, 0xC3, 0x8B, 0x45, 0xF4, 0x8B, 0x40, 0x24, 0xC1, 0xF8, 0x10, 0x8D,
        0x50, 0x19, 0x3B, 0x55, 0xFC, 0x7E, 0x09, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D,
        0xC3, 0x8B, 0x55, 0xF4, 0x8B, 0x52, 0x2A, 0xC1, 0xFA, 0x10, 0x01, 0xD0, 0x83, 0xE8, 0x19,
        0x3B, 0x45, 0xFC, 0x7E, 0x09, 0xB8, 0x02, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3, 0xB8,
        0x03, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x31, 0xD2,
        0x89, 0x55, 0xFC, 0xEB, 0x06, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x08,
        0x7D, 0x56, 0x8B, 0x45, 0xFC, 0xC1, 0xE0, 0x04, 0x89, 0xC2, 0xC1, 0xE0, 0x03, 0x29, 0xD0,
        0xB9, 0x04, 0x00, 0x00, 0x00, 0x05, 0x40, 0x61, 0x82, 0x00, 0x8D, 0x7D, 0xF8, 0x8D, 0x70,
        0x38, 0x31, 0xC0, 0xF3, 0xA6, 0x74, 0x05, 0x19, 0xC0, 0x83, 0xD8, 0xFF, 0x85, 0xC0, 0x75,
        0xC8, 0x8B, 0x45, 0xFC, 0xC1, 0xE0, 0x04, 0x89, 0xC2, 0xC1, 0xE0, 0x03, 0x29, 0xD0, 0x83,
        0xB8, 0x68, 0x61, 0x82, 0x00, 0x00, 0x74, 0x14, 0x8B, 0x45, 0xFC, 0xC1, 0xE0, 0x04, 0x89,
        0xC2, 0xC1, 0xE0, 0x03, 0x29, 0xD0, 0x05, 0x40, 0x61, 0x82, 0x00, 0xEB, 0x02, 0x31, 0xC0,
        0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x55, 0x8B, 0xEC, 0x60, 0x55, 0xBB, 0xFF, 0xFF, 0x00, 0x00, 0x0F, 0x6E, 0xDB, 0x8B, 0x4D,
        0x08, 0x8B, 0x75, 0x0C, 0x8B, 0x7D, 0x10, 0x8B, 0x45, 0x1C, 0x8B, 0x55, 0x20, 0x8B, 0x5D,
        0x18, 0x8B, 0x1B, 0x8B, 0x6D, 0x14, 0x8B, 0x6D, 0x00, 0x0F, 0x6E, 0xCB, 0x0F, 0x6E, 0xD3,
        0x0F, 0x72, 0xD1, 0x10, 0x0F, 0xEB, 0xCA, 0x0F, 0xEF, 0xCB, 0x4A, 0x0F, 0x6E, 0xE2, 0x42,
        0x0F, 0x6E, 0xEA, 0x0F, 0x72, 0xD4, 0x10, 0x0F, 0xEB, 0xE5, 0x0F, 0xEF, 0xE3, 0x0F, 0x60,
        0x44, 0x35, 0x00, 0x0F, 0x7F, 0xCA, 0x0F, 0x71, 0xD2, 0x01, 0x0F, 0xF5, 0xC2, 0x0F, 0x73,
        0xD0, 0x17, 0x51, 0x0F, 0x7E, 0xC1, 0x0F, 0xFD, 0xCC, 0x88, 0x0F, 0x59, 0x03, 0xDA, 0x13,
        0xE8, 0x83, 0xC7, 0x01, 0x49, 0x7F, 0xD9, 0x8B, 0xCD, 0x5D, 0x8B, 0x55, 0x18, 0x89, 0x1A,
        0x8B, 0x55, 0x14, 0x89, 0x0A, 0x61, 0xC9, 0xC3,
    ],
];

pub const R616FC_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[],
    &[(26, 0x00545990), (54, 0x00546C10)],
    &[(44, 0x0042E1F0), (73, 0x0042E1F0), (101, 0x0042E1F0)],
    &[(96, 0x0047ED80)],
    &[(31, 0x004510F0), (57, 0x00473450), (68, 0x00475E50)],
    &[(18, 0x004C3160)],
    &[(51, 0x004161A0)],
    &[
        (15, 0x004216E0),
        (41, 0x00530080),
        (62, 0x00530080),
        (77, 0x00530080),
        (115, 0x00481A00),
    ],
    &[(98, 0x00556230)],
    &[(16, 0x00576C80), (55, 0x00576C20)],
    &[
        (11, 0x004E0330),
        (34, 0x00477830),
        (50, 0x00477830),
        (66, 0x00477830),
        (82, 0x00477830),
        (98, 0x00477830),
        (114, 0x00477830),
    ],
    &[],
    &[],
    &[],
];

/// Decode a direct `call rel32` target at `off` inside a dumped body.
pub fn r616fc_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let end = off.checked_add(5)?;
    if code.get(off..end)?.first() != Some(&0xE8) {
        return None;
    }
    let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
    Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
}

// ===========================================================================
// Dump globals / tables recorded through kit.load() (ranges-mapped reads).
// ===========================================================================

/// `dword_64F1A4` in the seven dumps.  `dialog` has 0 (table absent), the
/// other six point at a heap table; entries at base+0x4c+84*i are 0x7f0 for
/// i=0..30 and 0x3c0 for i=31..63 in those six dumps.
pub const R616FC_64F1A4_PTRS: [u32; 7] = [
    0x05C3_702C,
    0x032A_702C,
    0x0335_702C,
    0x032C_702C,
    0x032A_702C,
    0,
    0x0322_702C,
];
pub const R616FC_41CC00_MASK_A: u32 = 0x7F0;
pub const R616FC_41CC00_MASK_B: u32 = 0x3C0;

/// First 16 bytes at 0x00596645 (the string passed to sub_545990); all 7 dumps agree.
pub const R616FC_596645_BYTES: [u8; 16] = [
    0x00, 0x00, 0x00, 0x2D, 0x00, 0x2D, 0x00, 0x00, 0x00, 0x25, 0x64, 0x00, 0x25, 0x64, 0x00, 0x25,
];

pub const R616FC_5CF0D4_INIT: u32 = 0xFFFF_FFFF;
pub const R616FC_5CF274_INIT: [u32; 7] = [
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0,
    0xFFFF_FFFF,
];
pub const R616FC_5CF27C_INIT: [u32; 7] = R616FC_5CF274_INIT;
pub const R616FC_5CF360_INIT: [u32; 8] = [0; 8];

/// Rows 0..13 at 0x0068DB34, stride 280 bytes: field 0 and field 6 (0x0068DB4C).
/// These are the six dumps where the UI table is the pstitle list; `dialog`
/// has a different SETUP_CI list.
pub const R616FC_47EE00_ROW_ACTIVE: [u32; 14] = [4, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 0];
pub const R616FC_47EE00_ROW_PTR: [u32; 14] = [
    0x0071_66B8,
    0x0071_66C9,
    0x0071_66EE,
    0x0071_6710,
    0,
    0x0071_6742,
    0,
    0,
    0x0071_6785,
    0x0071_679B,
    0x0071_67B4,
    0x0071_67CD,
    0x0071_67E3,
    0x0059_E098,
];
pub const R616FC_47EE00_ROW0_PREFIX: &[u8] = b"pstitle\0";

pub const R616FC_4520F0_TWO_BITS: u32 = 0x4000_0000;

/// 7 dwords at 0x005BA268 copied to a1+0x3c: f32 1.0, 0.0, 1.0, 1.0, 1.0, 1.0, 1.0.
pub const R616FC_5BA268_INIT: [u32; 7] = [
    0x3F80_0000,
    0,
    0x3F80_0000,
    0x3F80_0000,
    0x3F80_0000,
    0x3F80_0000,
    0x3F80_0000,
];
/// 3 dwords at 0x005C3A30 copied to a1+0x58: all zero in 7/7 dumps.
pub const R616FC_5C3A30_INIT: [u32; 3] = [0; 3];

/// 0x005CBD00 in six dumps (dialog is all zero): 1<<i for i=0..18.
pub const R616FC_5CBD00_TABLE: [u32; 19] = [
    1, 2, 4, 8, 16, 32, 64, 128, 256, 512, 1024, 2048, 4096, 8192, 16384, 32768, 65536, 131072,
    262144,
];
/// 17-entry jump table at 0x00409488: 16 x OR target, last entry AND target.
pub const R616FC_4094D0_JUMP_TABLE: [u32; 17] = [
    0x0040_951A,
    0x0040_951A,
    0x0040_951A,
    0x0040_951A,
    0x0040_951A,
    0x0040_951A,
    0x0040_951A,
    0x0040_951A,
    0x0040_951A,
    0x0040_951A,
    0x0040_951A,
    0x0040_951A,
    0x0040_951A,
    0x0040_951A,
    0x0040_951A,
    0x0040_951A,
    0x0040_952F,
];

pub const R616FC_5CEA5C_INIT: u32 = 0;
pub const R616FC_5CEA60_INIT: u32 = 0;
/// 16 bytes at 0x0059225B (the constant stored at 0x005CEB9C): "\0set cdaudio doo".
pub const R616FC_59225B_PREFIX: [u8; 16] = [
    0x00, 0x73, 0x65, 0x74, 0x20, 0x63, 0x64, 0x61, 0x75, 0x64, 0x69, 0x6F, 0x20, 0x64, 0x6F, 0x6F,
];
pub const R616FC_420E90: u32 = 0x0042_0E90;

pub const R616FC_9EA9B0_INIT: [u32; 8] = [0; 8];
pub const R616FC_9EA9E4_INIT: u32 = 0;
/// IAT thunks 0x0058F4F0 (EnterCriticalSection) / 0x0058F5D0 (LeaveCriticalSection).
pub const R616FC_IAT_ENTER: [u32; 7] = [
    0x778E_00C0,
    0x778E_00C0,
    0x778E_00C0,
    0x778E_00C0,
    0x778E_00C0,
    0x77B8_00C0,
    0x77B8_00C0,
];
pub const R616FC_IAT_LEAVE: [u32; 7] = [
    0x778D_E8C0,
    0x778D_E8C0,
    0x778D_E8C0,
    0x778D_E8C0,
    0x778D_E8C0,
    0x77B7_E8C0,
    0x77B7_E8C0,
];

pub const R616FC_7C4BEC_INIT: [u32; 7] = [0; 7];
pub const R616FC_7C4724_PTRS: [u32; 7] = [0x0080_FF01; 7];
/// 24 dwords read at 0x0080FF01 in all seven dumps: all zero.
pub const R616FC_7C4724_WORDS: [u32; 24] = [0; 24];

/// Row 0 of 0x00826140 (stride 112): identical for all 8 rows in all 7 dumps.
pub const R616FC_826140_ROW: [u32; 28] = [
    0,
    0,
    0,
    0,
    0,
    0,
    0x004F_B960,
    0x004F_B8E0,
    0,
    0x004F_B880,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
];

// ===========================================================================
// 1) 0x0041CC00 -- bit-mask lookup with clamped shift.
// ===========================================================================

/// `sub_41CC00` @ 0x0041CC00 (eax=a1, edx=a2).
///
/// `v3 = a2 + 1` (wrapping); clamp to [0,15]; shift = 15-v3;
/// return `table[a1] & (1 << shift)` where `table[a1]` is the dword at
/// `dword_64F1A4 + 0x4c + 84*a1`.
pub fn r616fc_41cc00(a1: u32, a2: i32, table: &[u32]) -> u32 {
    let mut v3 = 7i32.wrapping_sub(a2);
    v3 = 8i32.wrapping_sub(v3);
    if v3 < 0 {
        v3 = 0;
    }
    if v3 >= 16 {
        v3 = 15;
    }
    let shift = (15 - v3) as u32;
    let mask = 1u32 << shift;
    table.get(a1 as usize).copied().unwrap_or(0) & mask
}

// ===========================================================================
// 2) 0x004888E0 -- allocate a 12-byte zeroed node and append to a list.
// ===========================================================================

/// `sub_4888E0` @ 0x004888E0 (eax=a1 struct with head at +4, ecx=a2 unused).
///
/// `sub_545990(0x00596645, 12, 16)` returns a node (0 on failure);
/// `sub_546c10(node, 0, 12)` zeroes it; if `[a1+4] == 0` store the node there,
/// otherwise walk `*node` until 0 and link it; return 1 (0 on allocation failure).
pub fn r616fc_4888e0(
    head: &mut u32,
    mut allocate: impl FnMut(u32, u32, u32) -> u32,
    mut zero12: impl FnMut(u32),
    mut next: impl FnMut(u32) -> u32,
    mut set_next: impl FnMut(u32, u32),
) -> u32 {
    let node = allocate(0x0059_6645, 12, 16);
    if node == 0 {
        return 0;
    }
    zero12(node);
    let mut cur = *head;
    if cur == 0 {
        *head = node;
    } else {
        while next(cur) != 0 {
            cur = next(cur);
        }
        set_next(cur, node);
    }
    1
}

// ===========================================================================
// 3) 0x0042E9C0 -- set a flag and allocate one of three destination slots.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R616fc42e9c0State {
    pub flags: [u32; 8],
    pub slot_274: u32,
    pub slot_27c: u32,
    pub slots_2cc: [u32; 16],
}

impl R616fc42e9c0State {
    pub fn from_dump() -> Self {
        Self {
            flags: [0; 8],
            slot_274: 0xFFFF_FFFF,
            slot_27c: 0xFFFF_FFFF,
            slots_2cc: [0xFFFF_FFFF; 16],
        }
    }
}

/// `sub_42E9C0` @ 0x0042E9C0 (eax=a1).
///
/// `dword_5CF360[a1] = 1`; allocate via `sub_42E1F0(eax=0xFFFFFFFF, edx=1,
/// ecx=0, ebx=0, stack=64)`; a1==4 stores at 0x5CF274, a1==5 at 0x5CF27C,
/// otherwise at `0x5CF2CC[2*a1]` (8*a1 bytes).  Returns the allocation.
pub fn r616fc_42e9c0(
    a1: i32,
    st: &mut R616fc42e9c0State,
    mut call_42e1f0: impl FnMut(u32, u32, u32, u32, u32) -> u32,
) -> u32 {
    st.flags[a1 as usize] = 1;
    let result = call_42e1f0(R616FC_5CF0D4_INIT, 1, 0, 0, 0x40);
    if a1 == 4 {
        st.slot_274 = result;
    } else if a1 == 5 {
        st.slot_27c = result;
    } else {
        st.slots_2cc[(2 * a1) as usize] = result;
    }
    result
}

// ===========================================================================
// 4) 0x0047EE00 -- scan a 70-dword row table until field 0 is zero.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R616fc47ee00Row {
    pub active: u32,
    pub ptr: u32,
}

/// `sub_47EE00` @ 0x0047EE00 (eax=a1, edx=a2).
///
/// `start = (*(int*)(a1+0x16)) >> 16`; for i=0..: if row[start+i].field0 == 0
/// return -1; if `sub_47ED80(row.ptr, a2, a2) != 0` return i.  Rows are 70
/// dwords (280 bytes); field 0 is at +0 and the pointer at +0x18.
pub fn r616fc_47ee00(
    start_row: i32,
    a2: u32,
    rows: &[R616fc47ee00Row],
    mut matches: impl FnMut(u32, u32) -> bool,
) -> i32 {
    let mut i = 0i32;
    loop {
        let idx = start_row.wrapping_add(i);
        let Some(row) = rows.get(idx as usize) else {
            return -1;
        };
        if row.active == 0 {
            return -1;
        }
        if matches(row.ptr, a2) {
            return i;
        }
        i = i.wrapping_add(1);
    }
}

// ===========================================================================
// 5) 0x004520F0 -- lookup record, map to count, return count/2 as f32.
// ===========================================================================

/// `sub_4520F0` @ 0x004520F0 (eax=a1).
///
/// Local block of 0xA8 bytes; `sub_4510F0(eax=0, edx=&a1, ecx=&local, ebx=0)`.
/// On failure return f32 bits 0x40000000 (2.0).  Otherwise
/// `sub_473450(&local[8..]) -> v6`, `sub_475E50(v6) -> v5`, return
/// `(float)(v5 / 2)` using signed truncation toward zero.
pub fn r616fc_4520f0(
    a1: i32,
    local: &mut [u8; 0xA8],
    mut call_4510f0: impl FnMut(i32, i32, &mut [u8; 0xA8]) -> i32,
    mut call_473450: impl FnMut(&[u8; 0xA0]) -> i32,
    mut call_475e50: impl FnMut(i32) -> i32,
) -> f32 {
    let v4 = call_4510f0(0, a1, local);
    if v4 == 0 {
        return f32::from_bits(R616FC_4520F0_TWO_BITS);
    }
    let buf: &[u8; 0xA0] = (&local[..0xA0]).try_into().unwrap();
    let v6 = call_473450(buf);
    let v5 = call_475e50(v6);
    (v5 / 2) as f32
}

// ===========================================================================
// 6) 0x004C4060 -- initialize a 0x68-byte state object from dump constants.
// ===========================================================================

/// `sub_4C4060` @ 0x004C4060 (eax=a1, edx=a2).
///
/// `[a1+0x14] = sub_4C3160(a2)`; sets +0x1c=4, +0x20=1, byte 0=0, +0x64=0,
/// copies 28 bytes from 0x005BA268 to +0x3c, +0x18=0, copies 12 bytes from
/// 0x005C3A30 to +0x58, +0x38=0; returns a1.
pub fn r616fc_4c4060(
    obj: &mut [u8; 0x68],
    a2: i32,
    mut call_4c3160: impl FnMut(i32) -> u32,
) -> &mut [u8; 0x68] {
    fn put_u32(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }
    let result = call_4c3160(a2);
    put_u32(obj, 0x14, result);
    put_u32(obj, 0x1c, 4);
    put_u32(obj, 0x20, 1);
    obj[0] = 0;
    put_u32(obj, 0x64, 0);
    for (i, word) in R616FC_5BA268_INIT.iter().enumerate() {
        put_u32(obj, 0x3c + 4 * i, *word);
    }
    put_u32(obj, 0x18, 0);
    for (i, word) in R616FC_5C3A30_INIT.iter().enumerate() {
        put_u32(obj, 0x58 + 4 * i, *word);
    }
    put_u32(obj, 0x38, 0);
    obj
}

// ===========================================================================
// 7) 0x004094D0 -- guarded flag toggle with a callback.
// ===========================================================================

/// `sub_4094D0` @ 0x004094D0 (eax=a1, edx=a2, ecx=a3, ebx=a4).
///
/// If `(flags & table[a2]) != 0` return 0.  Otherwise call
/// `sub_4161A0(eax=this, edx=a4, ecx=a3, ebx=a2)`; a2 in 2..=17 ORs the mask,
/// all other values AND the inverted mask (which cannot change an unset bit);
/// return 1.  The jump table has 17 entries: a2=18 (index 16) is the AND path.
pub fn r616fc_4094d0(
    this_id: u32,
    flags: &mut u32,
    a2: u32,
    a3: u32,
    a4: u32,
    table: &[u32],
    mut call_4161a0: impl FnMut(u32, u32, u32, u32),
) -> u32 {
    let mask = table.get(a2 as usize).copied().unwrap_or(0);
    if (*flags & mask) != 0 {
        return 0;
    }
    call_4161a0(this_id, a4, a3, a2);
    if (2..=17).contains(&a2) {
        *flags |= mask;
    } else {
        *flags &= !mask;
    }
    1
}

// ===========================================================================
// 8) 0x004213C0 -- lazy subsystem initialization and 3 resource lookups.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R616fc4213c0State {
    pub initialized: u32,
    pub flag_60: u32,
    pub ptr_98: u32,
    pub ptr_9c: u32,
    pub ptr_a0: u32,
    pub ptr_a4: u32,
}

impl R616fc4213c0State {
    pub fn from_dump() -> Self {
        Self {
            initialized: 0,
            flag_60: 0,
            ptr_98: 0,
            ptr_9c: 0,
            ptr_a0: 0,
            ptr_a4: 0,
        }
    }
}

/// `sub_4213C0` @ 0x004213C0.
///
/// If `dword_5CEA5C == 0` call `sub_4216E0`; set `dword_5CEA60 = 1`;
/// `sub_530080(eax=0xE0, ecx=1)` -> 0x5CEB98; `0x5CEB9C = 0x0059225B`;
/// `sub_530080(eax=0x2A1, ecx=1)` -> 0x5CEBA0; `sub_530080(eax=0x2A0, ecx=1)`
/// -> 0x5CEBA4; then `sub_481A00(eax=2, edx=0x5CEB98, ecx=0x5CEBA0, ebx=2,
/// stack a5=0, a6=0, a7=0, a8=0x00420E90)` and return its result.  sub_530080
/// pushes/pops ECX, so ECX=1 survives all three calls.
pub fn r616fc_4213c0(
    st: &mut R616fc4213c0State,
    mut call_4216e0: impl FnMut(),
    mut call_530080: impl FnMut(u32, u32) -> u32,
    mut call_481a00: impl FnMut(u32, u32, u32, u32, u32, u32, u32, u32) -> u32,
) -> u32 {
    if st.initialized == 0 {
        call_4216e0();
    }
    st.flag_60 = 1;
    st.ptr_98 = call_530080(0xE0, 1);
    st.ptr_9c = 0x0059_225B;
    st.ptr_a0 = call_530080(0x2A1, 1);
    st.ptr_a4 = call_530080(0x2A0, 1);
    call_481a00(2, 0x005C_EB98, 0x005C_EBA0, 2, 0, 0, 0, R616FC_420E90)
}

// ===========================================================================
// 9) 0x005562A0 -- critical-section guarded 8-slot dedup insert.
// ===========================================================================

/// `sub_5562A0` @ 0x005562A0 (eax=a1).
///
/// If `dword_9EA9E4 == 0` call `sub_556230`; enter the critical section
/// (IAT 0x0058F4F0).  Scan `dword_9EA9B0[0..8]`: first empty slot with no
/// candidate yet becomes the candidate; a match to a1 returns immediately;
/// after the scan write the candidate if one exists; leave (IAT 0x0058F5D0).
/// Because a1==0 matches the next empty slot, inserting zero never writes.
pub fn r616fc_5562a0(
    a1: u32,
    table: &mut [u32; 8],
    cs: &mut Option<u32>,
    mut create_cs: impl FnMut() -> u32,
    mut enter: impl FnMut(u32),
    mut leave: impl FnMut(u32),
) {
    if cs.is_none() {
        *cs = Some(create_cs());
    }
    let handle = cs.unwrap();
    enter(handle);
    let mut candidate: i32 = -1;
    let mut i = 0usize;
    while i < 8 {
        if table[i] != 0 || candidate >= 0 {
            if a1 == table[i] {
                leave(handle);
                return;
            }
        } else {
            candidate = i as i32;
        }
        i += 1;
    }
    if candidate != -1 {
        table[candidate as usize] = a1;
    }
    leave(handle);
}

// ===========================================================================
// 10) 0x00576D20 -- checksum byte, header clear, virtual call comparison.
// ===========================================================================

/// `sub_576D20` @ 0x00576D20 (ecx=a1, edx=a2; returns eax).
///
/// `edi = *a2`; `sub_576C80(a2) -> al` stored at `a1+0xf`; `len = a1[0xd] + 6`;
/// `sub_576C20(a1+0xc, len)`; then virtual call `vtable[6](eax=edi,
/// edx=a1+0xc)` where `vtable = [a2+4]`.  On `result == len` write
/// `(result ^ len) & 0xFFFF0000 | u16[*edi+0x32]` to `a1+8` and return 1;
/// otherwise write 0 and return 0.
pub fn r616fc_576d20(
    buf: &mut [u8; 0x120],
    object: &[u8; 0x34],
    mut call_576c80: impl FnMut() -> u8,
    mut call_576c20: impl FnMut(&mut [u8], u32),
    mut virtual_call: impl FnMut(&[u8; 0x34], &mut [u8]) -> u32,
) -> u32 {
    let v4 = call_576c80();
    let len = (buf[0x0d] as u32) + 6;
    buf[0x0f] = v4;
    let slice = &mut buf[0x0c..0x0c + len as usize];
    call_576c20(slice, len);
    let slice = &mut buf[0x0c..0x0c + len as usize];
    let v7 = virtual_call(object, slice);
    if v7 == len {
        let word = u16::from_le_bytes([object[0x32], object[0x33]]) as u32;
        let v9 = ((v7 ^ len) & 0xFFFF_0000) | word;
        buf[8..12].copy_from_slice(&v9.to_le_bytes());
        1
    } else {
        buf[8..12].copy_from_slice(&0u32.to_le_bytes());
        0
    }
}

// ===========================================================================
// 11) 0x00477880 -- copy 3 (or 6 when mode==1) BOOL-converted words.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R616fc477880State {
    pub mode: u32,
    pub out_54: [u32; 3],
    pub out_a8: [u32; 3],
}

impl R616fc477880State {
    pub fn from_dump() -> Self {
        Self {
            mode: 0,
            out_54: [0; 3],
            out_a8: [0; 3],
        }
    }
}

/// `sub_477880` @ 0x00477880.
///
/// `v = sub_4E0330(dword_7C4BEC)`; if `dword_7C4BEC == 1` also
/// `0x7C4BA8..B0 = sub_477830(v[20..23])`; always
/// `0x7C4B54..5C = sub_477830(v[1..4])`; return the last result.
pub fn r616fc_477880(
    st: &mut R616fc477880State,
    mut call_4e0330: impl FnMut(u32) -> [u32; 24],
    mut call_477830: impl FnMut(u32) -> u32,
) -> u32 {
    let v = call_4e0330(st.mode);
    if st.mode == 1 {
        st.out_a8[0] = call_477830(v[20]);
        st.out_a8[1] = call_477830(v[21]);
        st.out_a8[2] = call_477830(v[22]);
    }
    st.out_54[0] = call_477830(v[1]);
    st.out_54[1] = call_477830(v[2]);
    let result = call_477830(v[3]);
    st.out_54[2] = result;
    result
}

// ===========================================================================
// 12) 0x004B2D60 -- 4-way threshold classifier on sign-extended i16 fields.
// ===========================================================================

/// `sub_4B2D60` @ 0x004B2D60 (eax=a1, edx=a2, ebx=a3).
///
/// The dumped body reads dwords at a1+0x24/0x26/0x28/0x2a and arithmetic
/// shifts them right 16, i.e. sign-extended i16 fields at a1+0x26 (x),
/// +0x28, +0x2a and +0x2c (range).  word[a1+0x5a] == 1 -> 0;
/// (f28 + f2a - 30) > a2 -> 0; x + 25 > a3 -> 1; range + x - 25 <= a3 -> 3;
/// else 2.
pub fn r616fc_4b2d60(w5a: u16, x: i16, f28: i16, f2a: i16, range: i16, a2: i32, a3: i32) -> i32 {
    if w5a == 1 {
        return 0;
    }
    if (f28 as i32).wrapping_add(f2a as i32).wrapping_sub(30) > a2 {
        return 0;
    }
    let v4 = x as i32;
    if v4.wrapping_add(25) > a3 {
        return 1;
    }
    if (range as i32).wrapping_add(v4).wrapping_sub(25) <= a3 {
        return 3;
    }
    2
}

// ===========================================================================
// 13) 0x00518B50 -- 8-row table lookup by 4-byte key and flag.
// ===========================================================================

/// `sub_518B50` @ 0x00518B50 (eax=a1 key).
///
/// For i in 0..8 compare the 4 bytes at 0x00826140+112*i+56 with the key; on
/// the first match return the row base iff dword[row+40] != 0, else None.
/// If no row matches return None.
pub fn r616fc_518b50(key: u32, rows: &[[u8; 112]; 8]) -> Option<&[u8; 112]> {
    for row in rows.iter() {
        let key_here = u32::from_le_bytes([row[56], row[57], row[58], row[59]]);
        if key_here == key {
            let flag = u32::from_le_bytes([row[40], row[41], row[42], row[43]]);
            return if flag != 0 { Some(row) } else { None };
        }
    }
    None
}

// ===========================================================================
// 14) 0x00582970 -- MMX 16-bit weight blend with 32.32 source accumulator.
// ===========================================================================

/// `sub_582970` @ 0x00582970 (mm0 = previous samples; stack args: count,
/// offset, out, &acc_hi, &acc_lo, hi_inc, lo_inc).
///
/// The loop is a do-while: it runs at least once and repeats while the signed
/// count remaining after decrement is > 0.  Each iteration:
/// `punpcklbw mm0, [*acc_hi + offset]`; weights `mm2 = mm1 >> 1 (u16 lanes)`;
/// `pmaddwd mm0, mm2`; `psrlq mm0, 23`; store low byte; `paddw mm1, mm4`;
/// 64-bit accumulate `(hi:lo) += (hi_inc:lo_inc)`.
pub fn r616fc_582970(
    mm0_in: u64,
    count: i32,
    offset: u32,
    out: &mut [u8],
    acc_hi: &mut u32,
    acc_lo: &mut u32,
    hi_inc: u32,
    lo_inc: u32,
    src: &[u8],
) {
    let mut mm0 = mm0_in;
    let mut hi = *acc_hi;
    let mut lo = *acc_lo;
    let mm3: u64 = 0xFFFF;
    let mut mm1 = ((((lo >> 16) | lo) as u64) ^ mm3) & 0xFFFF_FFFF;
    let ym = lo_inc.wrapping_sub(1);
    let mut mm4 = ((((ym >> 16) | lo_inc) as u64) ^ mm3) & 0xFFFF_FFFF;
    let mut remaining = count;
    let mut out_i = 0usize;
    loop {
        let base = hi.wrapping_add(offset) as usize;
        let s = [src[base], src[base + 1], src[base + 2], src[base + 3]];
        let b = [
            (mm0 & 0xFF) as u8,
            ((mm0 >> 8) & 0xFF) as u8,
            ((mm0 >> 16) & 0xFF) as u8,
            ((mm0 >> 24) & 0xFF) as u8,
        ];
        let mut words = [0u16; 4];
        for j in 0..4 {
            words[j] = (b[j] as u16) | ((s[j] as u16) << 8);
        }
        let mut weights = [0u16; 4];
        for j in 0..4 {
            weights[j] = (((mm1 >> (16 * j)) & 0xFFFF) as u16) >> 1;
        }
        let mut p = [0i32; 2];
        for k in 0..2 {
            let a = words[2 * k] as i16 as i32;
            let b1 = words[2 * k + 1] as i16 as i32;
            let wa = weights[2 * k] as i16 as i32;
            let wb = weights[2 * k + 1] as i16 as i32;
            p[k] = a.wrapping_mul(wa).wrapping_add(b1.wrapping_mul(wb));
        }
        let val = (((p[1] as u32 as u64) << 32) | (p[0] as u32 as u64)) >> 23;
        out[out_i] = val as u8;
        out_i += 1;
        mm0 = val;
        let lo16 = ((mm1 & 0xFFFF) + (mm4 & 0xFFFF)) & 0xFFFF;
        let hi16 = (((mm1 >> 16) & 0xFFFF) + ((mm4 >> 16) & 0xFFFF)) & 0xFFFF;
        mm1 = (hi16 << 16) | lo16;
        let acc =
            (((hi as u64) << 32) | lo as u64).wrapping_add(((hi_inc as u64) << 32) | lo_inc as u64);
        hi = (acc >> 32) as u32;
        lo = acc as u32;
        remaining = remaining.wrapping_sub(1);
        if remaining <= 0 {
            break;
        }
    }
    *acc_hi = hi;
    *acc_lo = lo;
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    fn r616fc_fnv64(data: &[u8]) -> u64 {
        let mut h = 0xCBF2_9CE4_8422_2325u64;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    #[test]
    fn r616fc_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(R616FC_NAMES.len(), 14);
        assert_eq!(R616FC_EAS.len(), 14);
        assert_eq!(R616FC_SIZES.len(), 14);
        assert_eq!(R616FC_CODE_SHA256.len(), 14);
        assert_eq!(R616FC_CODE_FNV64.len(), 14);
        assert_eq!(R616FC_CODE.len(), 14);
        assert_eq!(R616FC_DIRECT_CALLS.len(), 14);
        assert_eq!(R616FC_EAS[0], 0x0041_CC00);
        assert_eq!(R616FC_EAS[13], 0x0058_2970);
        assert_eq!(R616FC_SIZES[0], 122);
        assert_eq!(R616FC_SIZES[13], 128);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R616FC_CODE[i].len(),
                R616FC_SIZES[i] as usize,
                "{}",
                R616FC_NAMES[i]
            );
            assert_eq!(
                r616fc_fnv64(R616FC_CODE[i]),
                R616FC_CODE_FNV64[i],
                "{}",
                R616FC_NAMES[i]
            );
            assert_eq!(R616FC_CODE_SHA256[i].len(), 64);
            for &(off, target) in R616FC_DIRECT_CALLS[i] {
                assert_eq!(
                    r616fc_call_target(R616FC_CODE[i], R616FC_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R616FC_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 26);
        // Key instruction bytes inside the pinned bodies.
        assert!(R616FC_CODE[0]
            .windows(7)
            .any(|w| w == &[0xC7, 0x45, 0xF4, 0x0F, 0x00, 0x00, 0x00]));
        assert!(R616FC_CODE[6]
            .windows(8)
            .any(|w| w == &[0x83, 0xE8, 0x02, 0x83, 0xF8, 0x10, 0x77, 0x1C]));
        assert!(R616FC_CODE[6]
            .windows(7)
            .any(|w| w == &[0xFF, 0x24, 0x85, 0x88, 0x94, 0x40, 0x00]));
        assert!(R616FC_CODE[13]
            .windows(5)
            .any(|w| w == &[0x0F, 0x60, 0x44, 0x35, 0x00]));
        assert!(R616FC_CODE[13].windows(3).any(|w| w == &[0x0F, 0xF5, 0xC2]));
        assert!(R616FC_CODE[13]
            .windows(4)
            .any(|w| w == &[0x0F, 0x73, 0xD0, 0x17]));
        assert!(R616FC_CODE[11]
            .windows(5)
            .any(|w| w == &[0x66, 0x83, 0x78, 0x5A, 0x01]));
    }

    #[test]
    fn r616fc_dump_constants_are_recorded() {
        assert_eq!(R616FC_64F1A4_PTRS[0], 0x05C3_702C);
        assert_eq!(R616FC_64F1A4_PTRS[4], 0x032A_702C);
        assert_eq!(R616FC_64F1A4_PTRS[5], 0);
        assert_eq!(R616FC_64F1A4_PTRS[6], 0x0322_702C);
        assert_eq!(R616FC_41CC00_MASK_A, 0x7F0);
        assert_eq!(R616FC_41CC00_MASK_B, 0x3C0);
        assert_eq!(R616FC_596645_BYTES[0], 0);
        assert_eq!(R616FC_5CF0D4_INIT, u32::MAX);
        assert_eq!(R616FC_5CF274_INIT[5], 0);
        assert_eq!(R616FC_5CF27C_INIT[5], 0);
        assert_eq!(R616FC_5CF360_INIT, [0; 8]);
        assert_eq!(R616FC_47EE00_ROW_ACTIVE[0], 4);
        assert_eq!(R616FC_47EE00_ROW_ACTIVE[13], 0);
        assert_eq!(R616FC_47EE00_ROW_PTR[2], 0x0071_66EE);
        assert_eq!(R616FC_47EE00_ROW0_PREFIX, b"pstitle\0");
        assert_eq!(R616FC_4520F0_TWO_BITS, 2.0f32.to_bits());
        assert_eq!(R616FC_5BA268_INIT[0], 1.0f32.to_bits());
        assert_eq!(R616FC_5BA268_INIT[1], 0);
        assert_eq!(R616FC_5C3A30_INIT, [0; 3]);
        assert_eq!(R616FC_5CBD00_TABLE[0], 1);
        assert_eq!(R616FC_5CBD00_TABLE[17], 0x2_0000);
        assert_eq!(R616FC_5CBD00_TABLE[18], 0x4_0000);
        assert_eq!(R616FC_4094D0_JUMP_TABLE[15], 0x0040_951A);
        assert_eq!(R616FC_4094D0_JUMP_TABLE[16], 0x0040_952F);
        assert_eq!(R616FC_59225B_PREFIX[0], 0);
        assert_eq!(&R616FC_59225B_PREFIX[1..4], b"set");
        assert_eq!(R616FC_9EA9B0_INIT, [0; 8]);
        assert_eq!(R616FC_9EA9E4_INIT, 0);
        assert_eq!(R616FC_IAT_ENTER[0], 0x778E_00C0);
        assert_eq!(R616FC_IAT_ENTER[6], 0x77B8_00C0);
        assert_eq!(R616FC_IAT_LEAVE[0], 0x778D_E8C0);
        assert_eq!(R616FC_IAT_LEAVE[6], 0x77B7_E8C0);
        assert_eq!(R616FC_7C4BEC_INIT, [0; 7]);
        assert_eq!(R616FC_7C4724_PTRS, [0x0080_FF01; 7]);
        assert_eq!(R616FC_7C4724_WORDS, [0; 24]);
        assert_eq!(R616FC_826140_ROW[6], 0x004F_B960);
        assert_eq!(R616FC_826140_ROW[7], 0x004F_B8E0);
        assert_eq!(R616FC_826140_ROW[9], 0x004F_B880);
        assert_eq!(R616FC_826140_ROW[40 / 4], 0);
    }

    #[test]
    fn r616fc_41cc00_mask_table_lookup_and_clamp() {
        let mut table = [0u32; 64];
        for (i, v) in table.iter_mut().enumerate() {
            *v = if i <= 30 {
                R616FC_41CC00_MASK_A
            } else {
                R616FC_41CC00_MASK_B
            };
        }
        let expected_a = [
            (-1, 0),
            (0, 0),
            (3, 0),
            (4, 0x400),
            (5, 0x200),
            (6, 0x100),
            (7, 0x80),
            (8, 0x40),
            (9, 0x20),
            (10, 0x10),
            (11, 0),
            (14, 0),
            (15, 0),
            (100, 0),
        ];
        for (a2, exp) in expected_a {
            assert_eq!(r616fc_41cc00(0, a2, &table), exp, "a2={a2}");
        }
        assert_eq!(r616fc_41cc00(30, 10, &table), 0x10);
        assert_eq!(r616fc_41cc00(31, 5, &table), 0x200);
        assert_eq!(r616fc_41cc00(31, 8, &table), 0x40);
        assert_eq!(r616fc_41cc00(31, 4, &table), 0);
        assert_eq!(r616fc_41cc00(31, 9, &table), 0);
        assert_eq!(r616fc_41cc00(0, i32::MIN, &table), 0);
        assert_eq!(r616fc_41cc00(0, i32::MAX, &table), 0);
    }

    #[test]
    fn r616fc_4888e0_alloc_zero_and_append() {
        let mut head_mut = 0u32;
        let nodes = RefCell::new(vec![[0u32; 3]; 4]);
        let next_id = Cell::new(1u32);
        let alloc_calls = RefCell::new(Vec::new());
        let zero_calls = RefCell::new(Vec::new());
        {
            let alloc = |a: u32, b: u32, c: u32| {
                alloc_calls.borrow_mut().push((a, b, c));
                let id = next_id.get();
                if id <= 3 {
                    next_id.set(id + 1);
                    id
                } else {
                    0
                }
            };
            let zero = |id: u32| {
                zero_calls.borrow_mut().push(id);
                nodes.borrow_mut()[id as usize - 1] = [0; 3];
            };
            let next = |id: u32| nodes.borrow()[id as usize - 1][0];
            let set_next = |id: u32, v: u32| nodes.borrow_mut()[id as usize - 1][0] = v;
            assert_eq!(r616fc_4888e0(&mut head_mut, alloc, zero, next, set_next), 1);
        }
        assert_eq!(head_mut, 1);
        assert_eq!(nodes.borrow()[0], [0; 3]);
        // Second node is appended behind node 1.
        {
            let alloc = |_: u32, _: u32, _: u32| 2u32;
            let zero = |_: u32| {};
            let next = |id: u32| nodes.borrow()[id as usize - 1][0];
            let set_next = |id: u32, v: u32| nodes.borrow_mut()[id as usize - 1][0] = v;
            assert_eq!(r616fc_4888e0(&mut head_mut, alloc, zero, next, set_next), 1);
        }
        assert_eq!(nodes.borrow()[0][0], 2);
        // Failure to allocate returns 0 and leaves the head unchanged.
        {
            let alloc = |_: u32, _: u32, _: u32| 0u32;
            let zero = |_: u32| panic!("zero must not run on alloc failure");
            let next = |id: u32| nodes.borrow()[id as usize - 1][0];
            let set_next = |_: u32, _: u32| panic!("set_next must not run on alloc failure");
            assert_eq!(r616fc_4888e0(&mut head_mut, alloc, zero, next, set_next), 0);
        }
        assert_eq!(head_mut, 1);
        assert_eq!(*alloc_calls.borrow(), vec![(0x0059_6645, 12, 16)]);
        assert_eq!(*zero_calls.borrow(), vec![1]);
    }

    #[test]
    fn r616fc_42e9c0_sets_flag_and_slot() {
        let mut st = R616fc42e9c0State::from_dump();
        let calls = RefCell::new(Vec::new());
        {
            let mut call = |a: u32, b: u32, c: u32, d: u32, e: u32| {
                calls.borrow_mut().push((a, b, c, d, e));
                0xAAAA_0000u32
            };
            assert_eq!(r616fc_42e9c0(0, &mut st, &mut call), 0xAAAA_0000);
        }
        assert_eq!(st.flags[0], 1);
        assert_eq!(st.slots_2cc[0], 0xAAAA_0000);
        assert_eq!(st.slot_274, 0xFFFF_FFFF);
        assert_eq!(st.slot_27c, 0xFFFF_FFFF);
        {
            let mut call = |a: u32, b: u32, c: u32, d: u32, e: u32| {
                calls.borrow_mut().push((a, b, c, d, e));
                0xBBBB_0000u32
            };
            assert_eq!(r616fc_42e9c0(4, &mut st, &mut call), 0xBBBB_0000);
        }
        assert_eq!(st.flags[4], 1);
        assert_eq!(st.slot_274, 0xBBBB_0000);
        assert_eq!(st.slots_2cc[8], 0xFFFF_FFFF);
        {
            let mut call = |a: u32, b: u32, c: u32, d: u32, e: u32| {
                calls.borrow_mut().push((a, b, c, d, e));
                0xCCCC_0000u32
            };
            assert_eq!(r616fc_42e9c0(5, &mut st, &mut call), 0xCCCC_0000);
        }
        assert_eq!(st.slot_27c, 0xCCCC_0000);
        {
            let mut call = |a: u32, b: u32, c: u32, d: u32, e: u32| {
                calls.borrow_mut().push((a, b, c, d, e));
                0xDDDD_0000u32
            };
            assert_eq!(r616fc_42e9c0(1, &mut st, &mut call), 0xDDDD_0000);
        }
        assert_eq!(st.slots_2cc[2], 0xDDDD_0000);
        assert_eq!(
            *calls.borrow(),
            vec![
                (0xFFFF_FFFF, 1, 0, 0, 0x40),
                (0xFFFF_FFFF, 1, 0, 0, 0x40),
                (0xFFFF_FFFF, 1, 0, 0, 0x40),
                (0xFFFF_FFFF, 1, 0, 0, 0x40)
            ]
        );
    }

    #[test]
    fn r616fc_47ee00_scans_rows_until_zero() {
        let mut rows = Vec::new();
        for i in 0..14 {
            rows.push(R616fc47ee00Row {
                active: R616FC_47EE00_ROW_ACTIVE[i],
                ptr: R616FC_47EE00_ROW_PTR[i],
            });
        }
        let seen = RefCell::new(Vec::new());
        let r = r616fc_47ee00(0, 0x1234, &rows, |ptr, a2| {
            seen.borrow_mut().push((ptr, a2));
            false
        });
        assert_eq!(r, -1);
        assert_eq!(seen.borrow().len(), 13);
        assert_eq!(seen.borrow()[0], (0x0071_66B8, 0x1234));
        let r = r616fc_47ee00(0, 0x1234, &rows, |ptr, _| ptr == 0x0071_66EE);
        assert_eq!(r, 2);
        let r = r616fc_47ee00(1, 0x1234, &rows, |ptr, _| ptr == 0x0071_6710);
        assert_eq!(r, 2);
        let calls = Cell::new(0u32);
        let r = r616fc_47ee00(13, 0x1234, &rows, |_, _| {
            calls.set(calls.get() + 1);
            true
        });
        assert_eq!(r, -1);
        assert_eq!(calls.get(), 0);
    }

    #[test]
    fn r616fc_4520f0_fail_returns_two_else_half_count() {
        let mut local = [0u8; 0xA8];
        let got = Cell::new((0i32, 0i32));
        let r = r616fc_4520f0(
            77,
            &mut local,
            |eax, a1, _| {
                got.set((eax, a1));
                0
            },
            |_| panic!("must not run on failure"),
            |_| panic!("must not run on failure"),
        );
        assert_eq!(r.to_bits(), 0x4000_0000);
        assert_eq!(got.get(), (0, 77));

        let mut local = [0u8; 0xA8];
        let seen = Cell::new(0i32);
        let r = r616fc_4520f0(
            7,
            &mut local,
            |_, _, buf| {
                buf[8..12].copy_from_slice(&0xDEAD_BEEFu32.to_le_bytes());
                1
            },
            |buf| {
                assert_eq!(&buf[8..12], &0xDEAD_BEEFu32.to_le_bytes());
                7
            },
            |v| {
                seen.set(v);
                11
            },
        );
        assert_eq!(r, 5.0f32);
        assert_eq!(seen.get(), 7);

        let mut local = [0u8; 0xA8];
        let r = r616fc_4520f0(1, &mut local, |_, _, _| 1, |_| 0, |_| -3);
        assert_eq!(r.to_bits(), (-1.0f32).to_bits());
    }

    #[test]
    fn r616fc_4c4060_initializes_fields_from_dump_constants() {
        let mut obj = [0xAAu8; 0x68];
        let seen_a2 = Cell::new(0i32);
        let ptr = obj.as_ptr();
        {
            let r = r616fc_4c4060(&mut obj, 0x1234, |a2| {
                seen_a2.set(a2);
                0x89AB_CDEF
            });
            assert_eq!(r.as_ptr(), ptr);
        }
        assert_eq!(seen_a2.get(), 0x1234);
        assert_eq!(obj[0], 0);
        let rd = |off: usize| u32::from_le_bytes(obj[off..off + 4].try_into().unwrap());
        assert_eq!(rd(0x14), 0x89AB_CDEF);
        assert_eq!(rd(0x18), 0);
        assert_eq!(rd(0x1c), 4);
        assert_eq!(rd(0x20), 1);
        assert_eq!(rd(0x38), 0);
        assert_eq!(rd(0x64), 0);
        for i in 0..7 {
            assert_eq!(rd(0x3c + 4 * i), R616FC_5BA268_INIT[i]);
        }
        for i in 0..3 {
            assert_eq!(rd(0x58 + 4 * i), R616FC_5C3A30_INIT[i]);
        }
        assert_eq!(obj[1], 0xAA);
        assert_eq!(obj[0x13], 0xAA);
    }

    #[test]
    fn r616fc_4094d0_or_for_2_to_17_clear_otherwise() {
        let calls = RefCell::new(Vec::new());
        for a2 in 2..=17u32 {
            let mut flags = 0u32;
            let ret = r616fc_4094d0(
                0x1000,
                &mut flags,
                a2,
                0xA3,
                0xA4,
                &R616FC_5CBD00_TABLE,
                |eax, edx, ecx, ebx| calls.borrow_mut().push((eax, edx, ecx, ebx)),
            );
            assert_eq!(ret, 1);
            assert_eq!(flags, 1u32 << a2);
            assert_eq!(*calls.borrow().last().unwrap(), (0x1000, 0xA4, 0xA3, a2));
        }
        for a2 in [0u32, 1, 18] {
            calls.borrow_mut().clear();
            let mut flags = 0u32;
            let ret = r616fc_4094d0(
                0x1000,
                &mut flags,
                a2,
                3,
                4,
                &R616FC_5CBD00_TABLE,
                |eax, edx, ecx, ebx| calls.borrow_mut().push((eax, edx, ecx, ebx)),
            );
            assert_eq!(ret, 1);
            assert_eq!(flags, 0);
            assert_eq!(calls.borrow().len(), 1);
            // Bit already set -> early return 0 without the callback.
            let mask = R616FC_5CBD00_TABLE[a2 as usize];
            let mut flags = mask;
            let before = calls.borrow().len();
            let ret = r616fc_4094d0(
                0x1000,
                &mut flags,
                a2,
                3,
                4,
                &R616FC_5CBD00_TABLE,
                |eax, edx, ecx, ebx| calls.borrow_mut().push((eax, edx, ecx, ebx)),
            );
            assert_eq!(ret, 0);
            assert_eq!(flags, mask);
            assert_eq!(calls.borrow().len(), before);
        }
        let mut flags = 0x10u32;
        assert_eq!(
            r616fc_4094d0(
                0x1000,
                &mut flags,
                2,
                0,
                0,
                &R616FC_5CBD00_TABLE,
                |_, _, _, _| {}
            ),
            1
        );
        assert_eq!(flags, 0x14);
    }

    #[test]
    fn r616fc_4213c0_initializes_resources_and_forwards_args() {
        let mut st = R616fc4213c0State::from_dump();
        let init_calls = Cell::new(0u32);
        let ids = RefCell::new(Vec::new());
        let next = Cell::new(0usize);
        let rets = [0x1111u32, 0x2222, 0x3333];
        let args_481a = RefCell::new(None);
        let ret = r616fc_4213c0(
            &mut st,
            || init_calls.set(init_calls.get() + 1),
            |id, ecx| {
                ids.borrow_mut().push((id, ecx));
                let r = rets[next.get()];
                next.set(next.get() + 1);
                r
            },
            |eax, edx, ecx, ebx, a5, a6, a7, a8| {
                *args_481a.borrow_mut() = Some((eax, edx, ecx, ebx, a5, a6, a7, a8));
                0xABCD
            },
        );
        assert_eq!(ret, 0xABCD);
        assert_eq!(init_calls.get(), 1);
        assert_eq!(st.flag_60, 1);
        assert_eq!(st.ptr_98, 0x1111);
        assert_eq!(st.ptr_9c, 0x0059_225B);
        assert_eq!(st.ptr_a0, 0x2222);
        assert_eq!(st.ptr_a4, 0x3333);
        assert_eq!(*ids.borrow(), vec![(0xE0, 1), (0x2A1, 1), (0x2A0, 1)]);
        assert_eq!(
            *args_481a.borrow(),
            Some((2, 0x005C_EB98, 0x005C_EBA0, 2, 0, 0, 0, 0x0042_0E90))
        );
        // Already initialized: skip sub_4216E0.
        st.initialized = 1;
        let _ = r616fc_4213c0(
            &mut st,
            || init_calls.set(init_calls.get() + 1),
            |_, _| 0,
            |_, _, _, _, _, _, _, _| 0,
        );
        assert_eq!(init_calls.get(), 1);
    }

    #[test]
    fn r616fc_5562a0_critical_section_insert_and_dedup() {
        let mut table = R616FC_9EA9B0_INIT;
        let mut cs = None;
        let created = Cell::new(0u32);
        let events = RefCell::new(Vec::new());
        let create = || {
            created.set(created.get() + 1);
            0xCAFE
        };
        {
            let enter = |h: u32| events.borrow_mut().push(('E', h));
            let leave = |h: u32| events.borrow_mut().push(('L', h));
            r616fc_5562a0(0x11, &mut table, &mut cs, create, enter, leave);
        }
        assert_eq!(cs, Some(0xCAFE));
        assert_eq!(table[0], 0x11);
        assert_eq!(*events.borrow(), vec![('E', 0xCAFE), ('L', 0xCAFE)]);
        events.borrow_mut().clear();
        {
            let enter = |h: u32| events.borrow_mut().push(('E', h));
            let leave = |h: u32| events.borrow_mut().push(('L', h));
            r616fc_5562a0(0x11, &mut table, &mut cs, create, enter, leave);
        }
        assert_eq!(created.get(), 1);
        assert_eq!(table[0], 0x11);
        assert_eq!(events.borrow().len(), 2);
        // Inserting zero never writes: it matches the next empty slot.
        {
            let enter = |h: u32| events.borrow_mut().push(('E', h));
            let leave = |h: u32| events.borrow_mut().push(('L', h));
            r616fc_5562a0(0, &mut table, &mut cs, create, enter, leave);
        }
        assert_eq!(table, [0x11, 0, 0, 0, 0, 0, 0, 0]);
        // Full table: no change.
        let mut full = [1u32, 2, 3, 4, 5, 6, 7, 8];
        let mut cs2 = Some(9u32);
        r616fc_5562a0(99, &mut full, &mut cs2, || panic!(), |_| {}, |_| {});
        assert_eq!(full, [1, 2, 3, 4, 5, 6, 7, 8]);
        // A candidate found before an existing match is discarded on early return.
        let mut table = [0u32, 0, 7, 0, 0, 0, 0, 0];
        let mut cs3 = Some(1u32);
        r616fc_5562a0(7, &mut table, &mut cs3, || panic!(), |_| {}, |_| {});
        assert_eq!(table, [0, 0, 7, 0, 0, 0, 0, 0]);
    }

    #[test]
    fn r616fc_576d20_hash_and_virtual_call_contract() {
        let mut buf = [0u8; 0x120];
        buf[0x0d] = 4;
        let mut object = [0u8; 0x34];
        object[0x32] = 0xBE;
        object[0x33] = 0xEF;
        let len_seen = Cell::new(0u32);
        let mut hash_args = None;
        let ret = r616fc_576d20(
            &mut buf,
            &object,
            || 0x42,
            |slice, len| {
                hash_args = Some((slice.len(), len));
                slice[0] = 0x77;
            },
            |obj, slice| {
                assert_eq!(obj[0x32], 0xBE);
                assert_eq!(slice[0], 0x77);
                assert_eq!(slice.len(), 10);
                len_seen.set(slice.len() as u32);
                10
            },
        );
        assert_eq!(ret, 1);
        assert_eq!(buf[0x0f], 0x42);
        assert_eq!(hash_args, Some((10, 10)));
        assert_eq!(len_seen.get(), 10);
        assert_eq!(
            u32::from_le_bytes(buf[8..12].try_into().unwrap()),
            0x0000_EFBE
        );

        let mut buf = [0u8; 0x120];
        buf[0x0d] = 0xFF;
        let mut object = [0u8; 0x34];
        let seen = Cell::new(0u32);
        let ret = r616fc_576d20(&mut buf, &object, || 7, |_, len| seen.set(len), |_, _| 260);
        assert_eq!(seen.get(), 261);
        assert_eq!(ret, 0);
        assert_eq!(u32::from_le_bytes(buf[8..12].try_into().unwrap()), 0);
    }

    #[test]
    fn r616fc_477880_copies_six_or_three_fields() {
        let mut st = R616fc477880State::from_dump();
        let mode_seen = Cell::new(999u32);
        let called = RefCell::new(Vec::new());
        let ret = r616fc_477880(
            &mut st,
            |mode| {
                mode_seen.set(mode);
                [0u32; 24]
            },
            |v| {
                called.borrow_mut().push(v);
                (v as u8 != 1) as u32
            },
        );
        assert_eq!(ret, 1);
        assert_eq!(mode_seen.get(), 0);
        assert_eq!(st.out_54, [1, 1, 1]);
        assert_eq!(st.out_a8, [0, 0, 0]);
        assert_eq!(*called.borrow(), vec![0, 0, 0]);

        let mut st = R616fc477880State {
            mode: 1,
            out_54: [0; 3],
            out_a8: [0; 3],
        };
        called.borrow_mut().clear();
        let mut v = [0u32; 24];
        for (i, x) in v.iter_mut().enumerate() {
            *x = i as u32;
        }
        let ret = r616fc_477880(
            &mut st,
            |mode| {
                mode_seen.set(mode);
                v
            },
            |x| {
                called.borrow_mut().push(x);
                (x as u8 != 1) as u32
            },
        );
        assert_eq!(mode_seen.get(), 1);
        assert_eq!(ret, 1);
        assert_eq!(st.out_a8, [1, 1, 1]);
        assert_eq!(st.out_54, [0, 1, 1]);
        assert_eq!(*called.borrow(), vec![20, 21, 22, 1, 2, 3]);
    }

    #[test]
    fn r616fc_4b2d60_thresholds_and_quadrant() {
        let cases = [
            ((1u16, 0i16, 0i16, 0i16, 0i16, 0i32, 0i32), 0),
            ((2, 0, 100, 100, 0, 169, 0), 0),
            ((2, 0, 100, 100, 0, 170, 24), 1),
            ((2, 0, 100, 100, 0, 170, 25), 3),
            ((2, 0, 100, 100, 100, 170, 25), 2),
            ((2, 10, 100, 100, 100, 170, 35), 2),
            ((2, 10, 100, 100, 100, 170, 85), 3),
            ((2, 0, -5, 0, 0, -36, 0), 0),
            ((2, 0, -5, 0, 0, -35, 25), 3),
            ((2, 50, 10, 20, 40, 0, 74), 1),
            ((2, 50, 10, 20, 40, 0, 75), 3),
        ];
        for ((w, x, f28, f2a, range, a2, a3), exp) in cases {
            assert_eq!(
                r616fc_4b2d60(w, x, f28, f2a, range, a2, a3),
                exp,
                "case {:?}",
                (w, x, f28, f2a, range, a2, a3)
            );
        }
    }

    fn r616fc_row_from_dwords(d: &[u32; 28]) -> [u8; 112] {
        let mut b = [0u8; 112];
        for (i, w) in d.iter().enumerate() {
            b[4 * i..4 * i + 4].copy_from_slice(&w.to_le_bytes());
        }
        b
    }

    #[test]
    fn r616fc_518b50_matches_key_and_requires_flag() {
        let dump_row = r616fc_row_from_dwords(&R616FC_826140_ROW);
        assert_eq!(u32::from_le_bytes(dump_row[56..60].try_into().unwrap()), 0);
        assert_eq!(u32::from_le_bytes(dump_row[40..44].try_into().unwrap()), 0);
        let dump_rows = [dump_row; 8];
        assert!(r616fc_518b50(0, &dump_rows).is_none());
        assert!(r616fc_518b50(0x1234_5678, &dump_rows).is_none());

        let mut rows = [[0u8; 112]; 8];
        rows[2][56..60].copy_from_slice(&0x1122_3344u32.to_le_bytes());
        rows[2][40..44].copy_from_slice(&1u32.to_le_bytes());
        rows[5][56..60].copy_from_slice(&0x1122_3344u32.to_le_bytes());
        rows[5][40..44].copy_from_slice(&2u32.to_le_bytes());
        let found = r616fc_518b50(0x1122_3344, &rows).unwrap();
        assert!(std::ptr::eq(found, &rows[2]));
        rows[2][40..44].copy_from_slice(&0u32.to_le_bytes());
        assert!(r616fc_518b50(0x1122_3344, &rows).is_none());
        assert!(r616fc_518b50(0x5566_7788, &rows).is_none());
    }

    #[test]
    fn r616fc_582970_mmx_weighted_blend_and_accumulator() {
        let src: Vec<u8> = (0..1024).map(|i| (i & 0xFF) as u8).collect();
        let run = |mm0: u64, count: i32, off: u32, hi: u32, lo: u32, a7: u32, a8: u32, n: usize| {
            let mut out = vec![0u8; n];
            let mut h = hi;
            let mut l = lo;
            r616fc_582970(mm0, count, off, &mut out, &mut h, &mut l, a7, a8, &src);
            (out, h, l)
        };
        let (out, h, l) = run(0, 4, 0, 0, 0x8000, 1, 0x10000, 4);
        assert_eq!(out, vec![0, 0, 0, 1]);
        assert_eq!((h, l), (4, 0x48000));
        let (out, h, l) = run(0, 3, 2, 0x100, 0x1234, 0, 0x18000, 3);
        assert_eq!(out, vec![1, 0, 1]);
        assert_eq!((h, l), (0x100, 0x49234));
        let (out, h, l) = run(0, 5, 1, 0, 0xFFFF_FFFF, 0, 0x7FFF_FFFF, 5);
        assert_eq!(out, vec![1, 1, 2, 1, 3]);
        assert_eq!((h, l), (3, 0x7FFF_FFFA));
        let (out, h, l) = run(0, 7, 0, 0, 0x8000, 1, 0x10000, 7);
        assert_eq!(out, vec![0, 0, 0, 1, 2, 2, 3]);
        assert_eq!((h, l), (7, 0x78000));
        let (out, h, l) = run(0, 6, 3, 0x10, 0x100, 2, 0x20000, 6);
        assert_eq!(out, vec![0x12, 0x14, 0x16, 0x18, 0x1A, 0x1C]);
        assert_eq!((h, l), (0x1C, 0xC0100));
        let (out, h, l) = run(0x1122_3344_5566_7788, 3, 2, 0x100, 0x1234, 0, 0x18000, 3);
        assert_eq!(out, vec![2, 0, 1]);
        assert_eq!((h, l), (0x100, 0x49234));
        // do-while: count 0 and count 1 both execute one iteration.
        let (out0, h0, l0) = run(0, 0, 0, 0, 0x8000, 1, 0x10000, 1);
        let (out1, h1, l1) = run(0, 1, 0, 0, 0x8000, 1, 0x10000, 1);
        assert_eq!(out0, vec![0]);
        assert_eq!((h0, l0), (1, 0x18000));
        assert_eq!((out0, h0, l0), (out1, h1, l1));
    }
}
