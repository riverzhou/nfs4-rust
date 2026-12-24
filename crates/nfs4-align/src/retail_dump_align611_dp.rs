//! Round 611 Batch DP -- dump-numeric alignment of 28 tiny functions (35..40 B).
//!
//! Code bytes, call targets and observed globals come from the seven sparse
//! read-only dumps (`pairfinal`, `gstatecheck`, `gstatecheck2`, `inputlive`,
//! `inputlive2`, `dialog`, `pause`) via `tools/research/dump_align_kit.py`,
//! which maps VAs through each `*.full.bin.ranges.json` sidecar.  No reference
//! image or perceptual metric is used.
//!
//! | EA | size | function | dump-disassembly semantics |
//! |---|---|---|---|
//! | 0x00556810 | 35 | `sub_556810` | dword_9EC2EC >> 26 -> table 0x9EADE8 entry; entry & 0xFF -> 0x5567B0; entry SAR 22 |
//! | 0x0056B7D0 | 35 | `sub_56B7D0` | writes count i16 words (low 16 bits of each 4-byte source element); returns src + 4*count |
//! | 0x00586AB0 | 35 | `sub_586AB0` | record = 0x9F55AC + 3556*a1; byte[record+3] = dl; tail call 0x565724(record) |
//! | 0x00445350 | 36 | `sub_445350` | calls 0x509220(a1); returns a2 (the extra increment is on a dead stack copy) |
//! | 0x00460DB0 | 36 | `sub_460DB0` | calls 0x547250(f32[a1+0x18], f32[a1+0x20]) and returns the f64 result narrowed to f32 |
//! | 0x0046F5A0 | 36 | `sub_46F5A0` | dword_5B2C48 = a1|1; dword_5B2C44 = a2|1; returns a2|1 |
//! | 0x005133A0 | 36 | `sub_5133A0` | if dword_82581C == 0 and dword_8290A0 <= 1: call 0x513070, else EAX untouched |
//! | 0x0053C340 | 36 | `sub_53C340` | 0x4E4F10(eax=0x8AF1B0, ecx=this); then 0x517360(eax=28, edx=0, ecx=this, ebx=0x53C490) |
//! | 0x00561714 | 36 | `sub_561714` | bounded strlen: returns first NUL index capped at limit (loads byte[limit] before the break) |
//! | 0x00565DBF | 36 | `sub_565DBF` | xor eax,eax; sahf; AX=5, BL=2; div bl; lahf; cmp ah,2 -> returns 1 |
//! | 0x004038C0 | 37 | `sub_4038C0` | returns 1 when a1 != 0, else 0 |
//! | 0x0046CE70 | 37 | `sub_46CE70` | calls 0x438230(dword_7C3D3C); stores EDX into 0x687BC0/0x687BBC/0x687BC4; returns EAX |
//! | 0x004974D0 | 37 | `sub_4974D0` | if dword_5B82F4 != -1: call 0x4514A0(dword_7C4B80, dword_5B82F8), then 0x497480() |
//! | 0x004F7A38 | 37 | `sub_4F7A38` | OpenMutexA(0x1F0001, 0, "NFS4_RUNNING_MUTEX"); if non-null CloseHandle and return 1, else 0 |
//! | 0x00570790 | 37 | `sub_570790` | popcount(a1): loop a1 &= a1 - 1 |
//! | 0x00410420 | 38 | `sub_410420` | if byte[a1+0x5A9] & 1: dword[a1+0x804] = 0; returns a1 |
//! | 0x004217C0 | 38 | `sub_4217C0` | q = sub_5474D8(a1,a2) / dword_7C4CEC; dword_5CEBB8 = q % dword_7C4CEC; dword_5CEBBC = 0; returns q |
//! | 0x00439290 | 38 | `sub_439290` | calls 0x439120(); then 0x519300(eax=dword_853B90, edx=0x4391B0, ecx=30, ebx=0) |
//! | 0x0049E8C0 | 38 | `sub_49E8C0` | if sub_54CE50(0x38) != 0 and sub_54CE50(0x19) != 0: return sub_49FCE0(); else return eax |
//! | 0x004C30B0 | 38 | `sub_4C30B0` | calls 0x4C2CC0(eax=3, edx=a1, ebx=8); returns eax + 7 |
//! | 0x00401FD0 | 39 | `sub_401FD0` | zeroes dword[a1+0x930] and dword[a1+0x934]; returns a1 |
//! | 0x00566400 | 39 | `sub_566400` | writes 12-byte record (dword -1, word 0, byte +6=0, +7=0x7F, +8=0x40, +9..11=0); returns 0 |
//! | 0x0056A870 | 39 | `sub_56A870` | '0'..'9' -> c-0x30; else tolower(c) 'a'..'f' -> c-0x57; else 16 |
//! | 0x0056F900 | 39 | `sub_56F900` | if dword[a1+0x34] != 0: destroy(ptr), free(reloaded field), field = 0; returns free result |
//! | 0x004017A0 | 40 | `sub_4017A0` | returns a2 (the increments are on dead stack copies); identical 40-byte body in four EAs |
//! | 0x00415360 | 40 | `sub_415360` | returns a2 (the increments are on dead stack copies); identical 40-byte body in four EAs |
//! | 0x00415E40 | 40 | `sub_415E40` | returns a2 (the increments are on dead stack copies); identical 40-byte body in four EAs |
//! | 0x004164F0 | 40 | `sub_4164F0` | returns a2 (the increments are on dead stack copies); identical 40-byte body in four EAs |

#![allow(dead_code)]

/// Dump order used by every `R611DP_*` per-dump array.
pub const R611DP_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// Entry EA, body size, and SHA-256/FNV-1a of the dumped code bytes (identical 7/7).
pub const R611DP_EAS: [u32; 28] = [
    0x00556810, 0x0056B7D0, 0x00586AB0, 0x00445350, 0x00460DB0, 0x0046F5A0, 0x005133A0, 0x0053C340,
    0x00561714, 0x00565DBF, 0x004038C0, 0x0046CE70, 0x004974D0, 0x004F7A38, 0x00570790, 0x00410420,
    0x004217C0, 0x00439290, 0x0049E8C0, 0x004C30B0, 0x00401FD0, 0x00566400, 0x0056A870, 0x0056F900,
    0x004017A0, 0x00415360, 0x00415E40, 0x004164F0,
];

pub const R611DP_SIZES: [u16; 28] = [
    35, 35, 35, 36, 36, 36, 36, 36, 36, 36, 37, 37, 37, 37, 37, 38, 38, 38, 38, 38, 39, 39, 39, 39,
    40, 40, 40, 40,
];

pub const R611DP_CODE_SHA256: [&str; 28] = [
    "1dd5138255135153741af529ac4262a2c3368255052bca6de6ae464fdf3feadf",
    "2fcadcaa083c0605be1c61cfbf00c750d1e583c8eba6a9b28a0d2e7248bd3f87",
    "69159b01d30cb62299ff0cdee53a3ac94f4fa0f2001b7e19e3494c0874c0dcbb",
    "e1a27f65bd1afcc6309a6a395101e728a756d5a1ec49221e1489649f4034a0ab",
    "ffde21a61a3c74fdee5ce308d22bce1b7b3c150c78231f609a7efe1aa8873fb6",
    "4deb03d512971de2007d6f922a8dfcf1f35a668c37bce7124235565477480fd7",
    "2211784acec549191cb2d0b65f2ed482bc68ff6e014cba242b62b6343978d90d",
    "5063c00379980f08be7dc550686d4102a51c4659365fbcb2c3926f8be4e63aa7",
    "9d8bc97444cfd457f1466e3ddcfe23318765644fb52885eaac30f33960efd1d5",
    "ad93390e9e3af7f38ef741ec8e2e9192840ba90045829f217804e750b3b27eef",
    "2fc6fbd484a52af32af67b1290428270d68532cdd214dc9280ca68fd8bbb4e0b",
    "2a146cfcefb053e69a40e7417682225fa9faf5753189dac38cbed48183c8a5f3",
    "c9bbeb4b762b301a1119885acc3acfc6004fd474ace9485ed131763ce30ec9f0",
    "c327a193fd399c671de7773773ecc01df08700847a206ee4cc207960e9358e15",
    "5f61fbb2ef5299d5a7b79233ed3e0941210d07a3ed485a1dc737667978d8350a",
    "b022adeb364e80db3c35000cc76d3e4009c72989d0fdce155b522ba5c7ca778b",
    "95adb97ae608e8ef8f62c69999ae68b138908c44f76dd341804e7b805d7f0698",
    "d964f44ecc762282ac46b0d5686fd68c05a885b0e2c685ea42654cf372041051",
    "41e670948a333bf930ea2258b6482c71f453580c92ab025d25e333be287fddde",
    "65026b19190109f43a866ef03b12bffaf5162d2502ccbe92ffed915f6214d882",
    "dc7d4c790fe6516168b4b81429410618deee5d4988ef143c5f6ecd95d7831684",
    "15988cd3ab556ae32df9ecc29e53f6d3b3628f196a07f87917e19d86eabccb2d",
    "1f03835159dff5a8d112244827a02abe81a6fe1b3fdf80a5524b3d1519f539be",
    "dd48d511aa386ac317ab087e51b4b1c36cb775834dfc1de10d28e86b13d8ef36",
    "07c4a654ab3ae6f85cac6749c09da3ccfa3bea5a5abc694189168fbd77d984a8",
    "07c4a654ab3ae6f85cac6749c09da3ccfa3bea5a5abc694189168fbd77d984a8",
    "07c4a654ab3ae6f85cac6749c09da3ccfa3bea5a5abc694189168fbd77d984a8",
    "07c4a654ab3ae6f85cac6749c09da3ccfa3bea5a5abc694189168fbd77d984a8",
];

pub const R611DP_CODE_FNV64: [u64; 28] = [
    0x79738AC488FC4213,
    0x4931149AAB701AD5,
    0xD5DFC867B558E85A,
    0xDBFFFC92E8EECCCA,
    0x0EDAAB2707986E84,
    0x823CD5E18D373C32,
    0xFE5BBFC0B59AC72D,
    0x41E1C61531671490,
    0xD315DE34EA4208DB,
    0x531FD0D47CE19DFC,
    0x03164530B12470CD,
    0x6266FD40F53C87F8,
    0x3AD956CF446ADA0F,
    0x4D6745E7FF4E22EF,
    0xB6AD7CF519770245,
    0xCCE30497C112FDC7,
    0x6AD94988534D7385,
    0x33F8BE7AEE240CD2,
    0x9C163E35ACEF919E,
    0x4ADCD83055AD85CC,
    0xB7CC1E6C48B03AAE,
    0x978B7A9C9045C865,
    0xC01DE35C570CEF74,
    0x3FBCE2D2C8F4FA10,
    0xE32A0C78C0566F16,
    0xE32A0C78C0566F16,
    0xE32A0C78C0566F16,
    0xE32A0C78C0566F16,
];

/// The dumped code bytes at each EA (`pairfinal`; identical in all 7 dumps).
pub const R611DP_CODE: [&[u8]; 28] = [
    &[
        0x52, 0xA1, 0xEC, 0xC2, 0x9E, 0x00, 0xC1, 0xE8, 0x1A, 0x8B, 0x14, 0x85, 0xE8, 0xAD, 0x9E,
        0x00, 0x89, 0xD0, 0x25, 0xFF, 0x00, 0x00, 0x00, 0xE8, 0x84, 0xFF, 0xFF, 0xFF, 0x89, 0xD0,
        0xC1, 0xF8, 0x16, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x56, 0x89, 0xDE, 0x31, 0xC9, 0x85, 0xDB, 0x7E, 0x16, 0x83, 0xC2, 0x02, 0x66, 0x8B,
        0x18, 0x83, 0xC0, 0x04, 0x41, 0x66, 0x89, 0x5A, 0xFE, 0x39, 0xF1, 0x7C, 0xEE, 0x8D, 0x44,
        0x20, 0x00, 0x5E, 0x59, 0xC3,
    ],
    &[
        0x51, 0x89, 0xD1, 0xC1, 0xE0, 0x02, 0x89, 0xC2, 0xC1, 0xE0, 0x03, 0x29, 0xD0, 0x89, 0xC2,
        0xC1, 0xE0, 0x07, 0x29, 0xD0, 0x05, 0xAC, 0x55, 0x9F, 0x00, 0x88, 0x48, 0x03, 0xE8, 0x53,
        0xEC, 0xFD, 0xFF, 0x59, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x8B, 0x45, 0xF4,
        0xE8, 0xBC, 0x3E, 0x0C, 0x00, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF,
        0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xFF, 0x70, 0x20,
        0x8B, 0x45, 0xF8, 0xFF, 0x70, 0x18, 0xE8, 0x86, 0x64, 0x0E, 0x00, 0xD9, 0x5D, 0xFC, 0xD9,
        0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B, 0x45, 0xF8,
        0x0C, 0x01, 0xA3, 0x48, 0x2C, 0x5B, 0x00, 0x8B, 0x45, 0xFC, 0x0C, 0x01, 0xA3, 0x44, 0x2C,
        0x5B, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x51, 0x55, 0x89, 0xE5, 0x83, 0x3D, 0x1C, 0x58, 0x82, 0x00, 0x00, 0x75, 0x14, 0x8B, 0x0D,
        0xA0, 0x90, 0x82, 0x00, 0x83, 0xF9, 0x01, 0x74, 0x04, 0x85, 0xC9, 0x75, 0x05, 0xE8, 0xAF,
        0xFC, 0xFF, 0xFF, 0x5D, 0x59, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0xB8, 0xB0, 0xF1, 0x8A, 0x00, 0xBB, 0x90, 0xC4, 0x53, 0x00,
        0xE8, 0xBC, 0x8B, 0xFA, 0xFF, 0x31, 0xD2, 0xB8, 0x1C, 0x00, 0x00, 0x00, 0xE8, 0x00, 0xB0,
        0xFD, 0xFF, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0x06, 0x89, 0xD1, 0x89, 0xDF, 0x89, 0xC2, 0x8E, 0xC1, 0x31, 0xC0, 0x89,
        0xD6, 0x26, 0x8A, 0x1E, 0x42, 0x84, 0xDB, 0x74, 0x07, 0x39, 0xF8, 0x74, 0x03, 0x40, 0xEB,
        0xEF, 0x07, 0x5F, 0x5E, 0x59, 0xC3,
    ],
    &[
        0x53, 0x52, 0x31, 0xC0, 0x9E, 0xB8, 0x05, 0x00, 0x00, 0x00, 0xBB, 0x02, 0x00, 0x00, 0x00,
        0xF6, 0xF3, 0x9F, 0x80, 0xFC, 0x02, 0xB8, 0x00, 0x00, 0x00, 0x00, 0x75, 0x05, 0xB8, 0x01,
        0x00, 0x00, 0x00, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x55, 0xF8, 0x85, 0xD2,
        0x74, 0x09, 0xC7, 0x45, 0xFC, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x03, 0x89, 0x55, 0xFC, 0x8B,
        0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0xA1, 0x3C, 0x3D, 0x7C, 0x00, 0x31, 0xD2, 0xE8, 0xB0, 0xB3, 0xFC,
        0xFF, 0x89, 0x15, 0xC0, 0x7B, 0x68, 0x00, 0x89, 0x15, 0xBC, 0x7B, 0x68, 0x00, 0x89, 0x15,
        0xC4, 0x7B, 0x68, 0x00, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0x3D, 0xF4, 0x82, 0x5B, 0x00, 0xFF, 0x74, 0x15, 0x8B, 0x15,
        0xF8, 0x82, 0x5B, 0x00, 0xA1, 0x80, 0x4B, 0x7C, 0x00, 0xE8, 0xB3, 0x9F, 0xFB, 0xFF, 0xE8,
        0x8E, 0xFF, 0xFF, 0xFF, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x52, 0x68, 0xA8, 0xA5, 0x59, 0x00, 0x6A, 0x00, 0x68, 0x01, 0x00, 0x1F, 0x00, 0xFF,
        0x15, 0xE4, 0xF5, 0x58, 0x00, 0x85, 0xC0, 0x74, 0x0A, 0x50, 0xFF, 0x15, 0xBC, 0xF4, 0x58,
        0x00, 0x31, 0xC0, 0x40, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x51, 0x52, 0x89, 0xC1, 0x31, 0xD2, 0x85, 0xC0, 0x74, 0x16, 0x89, 0xC1, 0xF7, 0xD9, 0xF7,
        0xD1, 0x21, 0xC8, 0x42, 0x85, 0xC0, 0x75, 0xF3, 0x8D, 0x80, 0x00, 0x00, 0x00, 0x00, 0x8D,
        0x52, 0x00, 0x89, 0xD0, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xF6, 0x80, 0xA9,
        0x05, 0x00, 0x00, 0x01, 0x74, 0x0D, 0x8B, 0x45, 0xFC, 0xC7, 0x80, 0x04, 0x08, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0xE8, 0x0E, 0x5D, 0x12, 0x00, 0x8B, 0x0D, 0xEC, 0x4C, 0x7C,
        0x00, 0x31, 0xD2, 0xF7, 0xF1, 0x89, 0x15, 0xB8, 0xEB, 0x5C, 0x00, 0x31, 0xD2, 0x89, 0x15,
        0xBC, 0xEB, 0x5C, 0x00, 0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0xE8, 0x85, 0xFE, 0xFF, 0xFF, 0xB9, 0x1E, 0x00, 0x00,
        0x00, 0xBA, 0xB0, 0x91, 0x43, 0x00, 0xA1, 0x90, 0x3B, 0x85, 0x00, 0x31, 0xDB, 0xE8, 0x4F,
        0x00, 0x0E, 0x00, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0xB8, 0x38, 0x00, 0x00, 0x00, 0xE8, 0x83, 0xE5, 0x0A, 0x00, 0x85, 0xC0,
        0x74, 0x13, 0xB8, 0x19, 0x00, 0x00, 0x00, 0xE8, 0x75, 0xE5, 0x0A, 0x00, 0x85, 0xC0, 0x74,
        0x05, 0xE8, 0xFC, 0x13, 0x00, 0x00, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x55, 0xFC, 0xBB,
        0x08, 0x00, 0x00, 0x00, 0xB8, 0x03, 0x00, 0x00, 0x00, 0xE8, 0xF3, 0xFB, 0xFF, 0xFF, 0x83,
        0xC0, 0x07, 0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xC7, 0x80, 0x30,
        0x09, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xC7, 0x80, 0x34, 0x09, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0xC7, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xC6, 0x40, 0x06, 0x00, 0x66, 0xC7, 0x40, 0x04, 0x00,
        0x00, 0xC6, 0x40, 0x07, 0x7F, 0xC6, 0x40, 0x08, 0x40, 0xC6, 0x40, 0x09, 0x00, 0xC6, 0x40,
        0x0A, 0x00, 0xC6, 0x40, 0x0B, 0x00, 0x31, 0xC0, 0xC3,
    ],
    &[
        0x83, 0xF8, 0x30, 0x7C, 0x09, 0x83, 0xF8, 0x39, 0x7F, 0x04, 0x83, 0xE8, 0x30, 0xC3, 0xE8,
        0x3D, 0x83, 0xFE, 0xFF, 0x83, 0xF8, 0x61, 0x7C, 0x09, 0x83, 0xF8, 0x66, 0x7F, 0x04, 0x83,
        0xE8, 0x57, 0xC3, 0xB8, 0x10, 0x00, 0x00, 0x00, 0xC3,
    ],
    &[
        0x51, 0x52, 0x89, 0xC2, 0x8B, 0x48, 0x34, 0x85, 0xC9, 0x75, 0x03, 0x5A, 0x59, 0xC3, 0x89,
        0xC8, 0xE8, 0xEB, 0xE5, 0xFF, 0xFF, 0x8B, 0x42, 0x34, 0xE8, 0x13, 0x62, 0xFD, 0xFF, 0xC7,
        0x42, 0x34, 0x00, 0x00, 0x00, 0x00, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x8B, 0x45, 0xF0,
        0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x8B, 0x45, 0xF0,
        0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x8B, 0x45, 0xF0,
        0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x8B, 0x45, 0xF0,
        0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
];

/// Direct `call rel32` instructions as `(offset-in-body, target)`.
pub const R611DP_CALLS: [&[(u8, u32)]; 28] = [
    &[(23, 0x5567B0)],
    &[],
    &[(28, 0x565724)],
    &[(15, 0x509220)],
    &[(21, 0x547250)],
    &[],
    &[(28, 0x513070)],
    &[(15, 0x4E4F10), (27, 0x517360)],
    &[],
    &[],
    &[],
    &[(11, 0x438230)],
    &[(24, 0x4514A0), (29, 0x497480)],
    &[],
    &[],
    &[],
    &[(5, 0x5474D8)],
    &[(6, 0x439120), (28, 0x519300)],
    &[(8, 0x54CE50), (22, 0x54CE50), (31, 0x49FCE0)],
    &[(24, 0x4C2CC0)],
    &[],
    &[],
    &[(14, 0x552BC0)],
    &[(16, 0x56DF00), (24, 0x545B30)],
    &[],
    &[],
    &[],
    &[],
];

// ---------------------------------------------------------------------------
// Dump-observed globals (7 values in R611DP_DUMPS order).
// ---------------------------------------------------------------------------

pub const R611DP_9EC2EC: [u32; 7] = [0x0, 0x105340, 0x0, 0x10534, 0x10534, 0x10534000, 0x414D000];
pub const R611DP_9EADE8_INDEX: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x4, 0x1];
pub const R611DP_9EADE8_ENTRY: [u32; 7] = [0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x1];
pub const R611DP_9F55AC_BYTE3: [u8; 7] = [50, 50, 50, 50, 50, 0, 64];
pub const R611DP_5B2C48: [u32; 7] = [
    0x4DF7493, 0x5014659, 0x502616D, 0x6B1D093, 0x6B2BD05, 0x1, 0xAB36AD5,
];
pub const R611DP_5B2C44: [u32; 7] = [0xB597, 0xB64B, 0x4E27, 0xA997, 0x772F, 0xF874AF01, 0xEA1F];
pub const R611DP_82581C: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R611DP_8290A0: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R611DP_7C3D3C: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R611DP_687BBC: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R611DP_687BC0: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R611DP_687BC4: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R611DP_5B82F4: [u32; 7] = [
    0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
];
pub const R611DP_5B82F8: [u32; 7] = [
    0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
];
pub const R611DP_7C4B80: [u32; 7] = [0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x1];
pub const R611DP_58F5E4_OPENMUTEX: [u32; 7] = [
    0x76192E60, 0x76192E60, 0x76192E60, 0x76192E60, 0x76192E60, 0x76722E60, 0x76722E60,
];
pub const R611DP_58F4BC_CLOSEHANDLE: [u32; 7] = [
    0x761A3150, 0x761A3150, 0x761A3150, 0x761A3150, 0x761A3150, 0x76733150, 0x76733150,
];
pub const R611DP_7C4CEC: [u32; 7] = [0x2, 0x2, 0x2, 0x2, 0x2, 0x2, 0x2];
pub const R611DP_5CEBB8: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x1, 0x0, 0x1];
pub const R611DP_5CEBBC: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R611DP_853B90: [u32; 7] = [
    0x5C33A80, 0x32A3A80, 0x3353A80, 0x32C3A80, 0x32A3A80, 0x0, 0x3223A80,
];
pub const R611DP_5C3968: [u32; 7] = [0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x1];
pub const R611DP_5C396C: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R611DP_59A5A8_DWORD0: [u32; 7] = [
    0x3453464E, 0x3453464E, 0x3453464E, 0x3453464E, 0x3453464E, 0x3453464E, 0x3453464E,
];
pub const R611DP_8AF1B0_HEAD0: [u32; 7] = [
    0x91FB148, 0x686B148, 0x691B148, 0x688B148, 0x686B148, 0x686B148, 0x67EB148,
];

/// Name string at 0x0059A5A8 (19 bytes including NUL, read from all 7 dumps).
pub const R611DP_MUTEX_NAME: &[u8] = b"NFS4_RUNNING_MUTEX\0";
/// Decode the `call rel32` target stored at `off` in a dumped body.
pub fn r611dp_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let end = off.checked_add(5)?;
    if code.get(off..end)?.first() != Some(&0xE8) {
        return None;
    }
    let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
    Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
}

// ===========================================================================
// Function bodies (EA order)
// ===========================================================================

/// `sub_556810` @ 0x00556810:
/// `idx = dword_9EC2EC >> 26`; `entry = dword_9EADE8[idx]`; call
/// `sub_5567B0(entry & 0xFF)`; return `(i32)entry >> 22` (SAR, not SHR).
pub fn r611dp_556810(word_9ec2ec: u32, table: &[u32], callee: impl FnOnce(u8)) -> i32 {
    let entry = table[((word_9ec2ec >> 26) & 0x3F) as usize];
    callee((entry & 0xFF) as u8);
    (entry as i32) >> 22
}

/// `sub_56B7D0` @ 0x0056B7D0: `count = ebx` (signed; <= 0 skips the loop).
/// Each iteration reads `word[eax]`, advances `eax` by 4, writes it to
/// `word[edx]`, advances `edx` by 2.  Returns the final `eax` advance in bytes.
pub fn r611dp_56b7d0(src: &[u32], dst: &mut [i16], count: i32) -> usize {
    if count <= 0 {
        return 0;
    }
    let n = count as usize;
    for i in 0..n {
        dst[i] = src[i] as u16 as i16;
    }
    n * 4
}

/// `sub_586AB0` @ 0x00586AB0: `record = 0x9F55AC + 3556 * a1` (shl/sub chain
/// `((4a*8 - 4a) << 7) - 28a = 3556a`); `byte[record+3] = dl`; tail call
/// `sub_565724(record)` and return its EAX.
pub const R611DP_586AB0_TABLE: u32 = 0x009F_55AC;
pub const R611DP_586AB0_STRIDE: u32 = 3556;

pub fn r611dp_586ab0(
    a1: u32,
    dl: u8,
    write_byte: impl FnOnce(u32, u8),
    callee: impl FnOnce(u32) -> i32,
) -> i32 {
    let record = R611DP_586AB0_TABLE.wrapping_add(R611DP_586AB0_STRIDE.wrapping_mul(a1));
    write_byte(record + 3, dl);
    callee(record)
}

/// `sub_445350` @ 0x00445350: calls `sub_509220(a1)`, then returns `a2`
/// unchanged (`inc [ebp-4]` only touches a dead stack copy after EAX is loaded).
pub fn r611dp_445350(a1: u32, a2: u32, callee: impl FnOnce(u32)) -> u32 {
    callee(a1);
    a2
}

/// `sub_460DB0` @ 0x00460DB0: pushes `[a1+0x20]` then `[a1+0x18]`, calls
/// `sub_547250(f32, f32) -> f64`, stores it through `fstp dword` and returns
/// that narrowed `f32` in ST0.
pub const R611DP_460DB0_FIELD_LO: usize = 0x18;
pub const R611DP_460DB0_FIELD_HI: usize = 0x20;

pub fn r611dp_460db0(obj: &[u8], callee: impl FnOnce(f32, f32) -> f64) -> f32 {
    let lo = f32::from_le_bytes(obj[0x18..0x1C].try_into().unwrap());
    let hi = f32::from_le_bytes(obj[0x20..0x24].try_into().unwrap());
    callee(lo, hi) as f32
}

/// `sub_46F5A0` @ 0x0046F5A0: `[0x5B2C48] = a1 | 1`, `[0x5B2C44] = a2 | 1`,
/// returns the second stored value (`or al,1` is on EAX, then stored).
pub fn r611dp_46f5a0(a1: u32, a2: u32, dword_5b2c48: &mut u32, dword_5b2c44: &mut u32) -> u32 {
    *dword_5b2c48 = a1 | 1;
    *dword_5b2c44 = a2 | 1;
    *dword_5b2c44
}

/// `sub_5133A0` @ 0x005133A0: calls `sub_513070()` iff
/// `dword_82581C == 0 && dword_8290A0 <= 1` (unsigned); otherwise returns
/// with the incoming EAX untouched (`None` models that untouched return).
pub fn r611dp_5133a0(
    dword_82581c: u32,
    dword_8290a0: u32,
    callee: impl FnOnce() -> i32,
) -> Option<i32> {
    if dword_82581c == 0 && dword_8290a0 <= 1 {
        Some(callee())
    } else {
        None
    }
}

/// `sub_53C340` @ 0x0053C340 (`__thiscall`, `this` in ECX):
/// `sub_4E4F10(eax=0x8AF1B0, ecx=this)` (ECX is push/pop preserved by the
/// callee), then `sub_517360(eax=28, edx=0, ecx=this, ebx=0x53C490)`.
pub const R611DP_53C340_OBJ: u32 = 0x008A_F1B0;
pub const R611DP_53C340_CALLBACK: u32 = 0x0053_C490;
pub const R611DP_53C340_PRIORITY: u32 = 28;

pub fn r611dp_53c340(
    this: u32,
    init: impl FnOnce(u32, u32),
    schedule: impl FnOnce(u32, u32, u32, u32) -> i32,
) -> i32 {
    init(R611DP_53C340_OBJ, this);
    schedule(R611DP_53C340_PRIORITY, 0, this, R611DP_53C340_CALLBACK)
}

/// `sub_561714` @ 0x00561714 (`eax=ptr, dx=selector, ebx=limit`): bounded
/// strlen.  The loop reads the byte at index `i`, then breaks when it is NUL
/// or when `i == limit`; the byte at index `limit` is loaded before breaking.
pub fn r611dp_561714(s: &[u8], limit: u32) -> u32 {
    let mut i = 0u32;
    loop {
        let b = s.get(i as usize).copied().unwrap_or(0);
        if b == 0 || i == limit {
            return i;
        }
        i += 1;
    }
}

/// `sub_565DBF` @ 0x00565DBF: `xor eax,eax; sahf; mov eax,5; mov ebx,2;
/// div bl; lahf; cmp ah,2; sete`.  `div bl` gives AL=2, AH=1; the LAHF flags
/// image is 0x02 (only the reserved bit), so `ah == 2` and EAX = 1.
pub fn r611dp_565dbf() -> u32 {
    u32::from(0x02u8 == 2)
}

/// `sub_4038C0` @ 0x004038C0: returns `a1 != 0` as 1/0.
pub fn r611dp_4038c0(a1: u32) -> u32 {
    u32::from(a1 != 0)
}

/// `sub_46CE70` @ 0x0046CE70: `edx = 0; eax = [0x7C3D3C]; call 0x438230`
/// (returns EAX, EDX = 0 kept from the caller); then stores EDX to
/// 0x687BC0, 0x687BBC, 0x687BC4 and returns EAX.
pub fn r611dp_46ce70(arg_7c3d3c: u32, callee: impl FnOnce(u32) -> (u32, u32)) -> (u32, [u32; 3]) {
    let (eax, edx) = callee(arg_7c3d3c);
    (eax, [edx, edx, edx])
}

/// `sub_4974D0` @ 0x004974D0: when `dword_5B82F4 != -1`, calls
/// `sub_4514A0(eax=dword_7C4B80, edx=dword_5B82F8)` then `sub_497480()`.
pub fn r611dp_4974d0(
    guard_5b82f4: u32,
    arg_5b82f8: u32,
    arg_7c4b80: u32,
    first: impl FnOnce(u32, u32),
    second: impl FnOnce(),
) {
    if guard_5b82f4 != u32::MAX {
        first(arg_7c4b80, arg_5b82f8);
        second();
    }
}

/// `sub_4F7A38` @ 0x004F7A38: `OpenMutexA(0x1F0001, FALSE, "NFS4_RUNNING_MUTEX")`;
/// a non-null handle is closed with `CloseHandle` and the return becomes 1.
pub const R611DP_4F7A38_ACCESS: u32 = 0x001F_0001;
pub const R611DP_4F7A38_OPENMUTEX_SLOT: u32 = 0x0058_F5E4;
pub const R611DP_4F7A38_CLOSEHANDLE_SLOT: u32 = 0x0058_F4BC;

pub fn r611dp_4f7a38(
    open_mutex: impl FnOnce(u32, u32, &[u8]) -> u32,
    close_handle: impl FnOnce(u32),
) -> u32 {
    let handle = open_mutex(R611DP_4F7A38_ACCESS, 0, R611DP_MUTEX_NAME);
    if handle != 0 {
        close_handle(handle);
        1
    } else {
        0
    }
}

/// `sub_570790` @ 0x00570790: popcount via `a1 &= a1 - 1` (`neg ecx; not ecx`
/// computes `a1 - 1`), counting the iterations.
pub fn r611dp_570790(mut a1: u32) -> u32 {
    let mut count = 0u32;
    while a1 != 0 {
        a1 &= a1.wrapping_sub(1);
        count += 1;
    }
    count
}

/// `sub_410420` @ 0x00410420: when `byte[a1+0x5A9] & 1`, clears
/// `dword[a1+0x804]` to zero; always returns a1.
pub fn r611dp_410420(
    a1: u32,
    read_byte: impl FnOnce(u32) -> u8,
    clear_dword: impl FnOnce(u32),
) -> u32 {
    if read_byte(a1 + 0x5A9) & 1 != 0 {
        clear_dword(a1 + 0x804);
    }
    a1
}

/// `sub_4217C0` @ 0x004217C0: `v = sub_5474D8(a1, a2)`; unsigned-divide by
/// `dword_7C4CEC`: returns quotient, stores remainder to 0x5CEBB8 and zero
/// to 0x5CEBBC.
pub fn r611dp_4217c0(
    a1: u32,
    a2: u32,
    divisor: u32,
    ticks: impl FnOnce(u32, u32) -> u32,
) -> (u32, u32) {
    let v = ticks(a1, a2);
    (v / divisor, v % divisor)
}

/// `sub_439290` @ 0x00439290: calls `sub_439120()`, then
/// `sub_519300(eax=dword_853B90, edx=0x4391B0, ecx=30, ebx=0)` and returns it.
pub fn r611dp_439290(
    slot_853b90: u32,
    first: impl FnOnce(),
    schedule: impl FnOnce(u32, u32, u32, u32) -> i32,
) -> i32 {
    first();
    schedule(slot_853b90, 0x0043_91B0, 30, 0)
}

/// `sub_49E8C0` @ 0x0049E8C0: `if sub_54CE50(0x38) != 0 { if
/// sub_54CE50(0x19) != 0 { return sub_49FCE0(); } } return last EAX`.
pub fn r611dp_49e8c0(mut probe: impl FnMut(u32) -> u32, last: impl FnOnce() -> i32) -> i32 {
    let first = probe(0x38);
    if first != 0 {
        let second = probe(0x19);
        if second != 0 {
            return last();
        }
        return second as i32;
    }
    first as i32
}

/// `sub_4C30B0` @ 0x004C30B0: `edx = a1; ebx = 8; eax = 3; call 0x4C2CC0;
/// add eax, 7`.  The callee receives EAX=3, EDX=a1, EBX=8.
pub fn r611dp_4c30b0(a1: u32, callee: impl FnOnce(u32, u32, u32) -> i32) -> i32 {
    callee(3, a1, 8).wrapping_add(7)
}

/// `sub_401FD0` @ 0x00401FD0: zeroes `dword[a1+0x930]` and `dword[a1+0x934]`,
/// returning a1.
pub fn r611dp_401fd0(a1: u32, mut write_zero: impl FnMut(u32)) -> u32 {
    write_zero(a1 + 0x930);
    write_zero(a1 + 0x934);
    a1
}

/// `sub_566400` @ 0x00566400: initialises a 12-byte record:
/// `dword[0] = -1`, `word[4] = 0`, `byte[6] = 0`, `byte[7] = 0x7F`,
/// `byte[8] = 0x40`, `byte[9..12] = 0`; returns 0.
pub const R611DP_566400_INIT: [u8; 12] = [
    0xFF, 0xFF, 0xFF, 0xFF, 0x00, 0x00, 0x00, 0x7F, 0x40, 0x00, 0x00, 0x00,
];

pub fn r611dp_566400(dst: &mut [u8; 12]) -> u32 {
    *dst = R611DP_566400_INIT;
    0
}

/// `sub_56A870` @ 0x0056A870: one hex digit.  `'0'..='9'` -> c-0x30;
/// otherwise `tolower(c)` (`sub_552BC0`), `'a'..='f'` -> c-0x57; else 16.
pub fn r611dp_56a870(c: i32, tolower: impl FnOnce(i32) -> i32) -> i32 {
    if (0x30..=0x39).contains(&c) {
        c - 0x30
    } else {
        let lower = tolower(c);
        if (0x61..=0x66).contains(&lower) {
            lower - 0x57
        } else {
            16
        }
    }
}

/// `sub_56F900` @ 0x0056F900: when `dword[a1+0x34] != 0`, calls
/// `sub_56DF00(ptr)`, reloads `dword[a1+0x34]`, calls `sub_545B30(ptr)`,
/// stores 0 to `dword[a1+0x34]`, and returns the free call's EAX.
/// When the field is null, returns a1 (EAX at entry) and calls nothing.
pub fn r611dp_56f900(
    base: u32,
    field_34: &std::cell::Cell<u32>,
    destroy: impl FnOnce(u32),
    free: impl FnOnce(u32) -> i32,
) -> i32 {
    if field_34.get() == 0 {
        return base as i32;
    }
    destroy(field_34.get());
    let ptr = field_34.get();
    let result = free(ptr);
    field_34.set(0);
    result
}

/// `sub_4017A0` @ 0x004017A0: stores a1/a2 in stack locals, copies them to
/// two more locals and post-increments those copies (dead); returns a2.
pub fn r611dp_4017a0(_a1: u32, a2: u32) -> u32 {
    a2
}

/// `sub_415360` @ 0x00415360: identical 40-byte body to sub_4017A0; returns a2.
pub fn r611dp_415360(_a1: u32, a2: u32) -> u32 {
    a2
}

/// `sub_415E40` @ 0x00415E40: identical 40-byte body to sub_4017A0; returns a2.
pub fn r611dp_415e40(_a1: u32, a2: u32) -> u32 {
    a2
}

/// `sub_4164F0` @ 0x004164F0: identical 40-byte body to sub_4017A0; returns a2.
pub fn r611dp_4164f0(_a1: u32, a2: u32) -> u32 {
    a2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r611dp_code_bytes_and_call_targets_match_dump() {
        assert_eq!(R611DP_EAS.len(), 28);
        assert_eq!(R611DP_SIZES.len(), 28);
        assert_eq!(R611DP_CODE.len(), 28);
        assert_eq!(R611DP_CALLS.len(), 28);
        assert_eq!(R611DP_EAS[0], 0x0055_6810);
        assert_eq!(R611DP_SIZES[0], 35);
        assert_eq!(R611DP_EAS[27], 0x0041_64F0);
        assert_eq!(R611DP_SIZES[27], 40);
        let mut calls = 0usize;
        for i in 0..28 {
            assert_eq!(
                R611DP_CODE[i].len(),
                R611DP_SIZES[i] as usize,
                "EA {:#x}",
                R611DP_EAS[i]
            );
            for &(off, target) in R611DP_CALLS[i] {
                assert_eq!(
                    r611dp_call_target(R611DP_CODE[i], R611DP_EAS[i], off as usize),
                    Some(target),
                    "EA {:#x} call at +{}",
                    R611DP_EAS[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 20);
        assert_eq!(
            R611DP_CODE_SHA256[0],
            "1dd5138255135153741af529ac4262a2c3368255052bca6de6ae464fdf3feadf"
        );
        // sub_565DBF: xor eax,eax; sahf; mov eax,5; mov ebx,2; div bl; lahf; cmp ah,2 ...
        assert_eq!(
            R611DP_CODE[9],
            &[
                0x53, 0x52, 0x31, 0xC0, 0x9E, 0xB8, 0x05, 0x00, 0x00, 0x00, 0xBB, 0x02, 0x00, 0x00,
                0x00, 0xF6, 0xF3, 0x9F, 0x80, 0xFC, 0x02, 0xB8, 0x00, 0x00, 0x00, 0x00, 0x75, 0x05,
                0xB8, 0x01, 0x00, 0x00, 0x00, 0x5A, 0x5B, 0xC3,
            ]
        );
        // The four 40-byte bodies (indices 24..28) are byte-identical.
        for i in 25..28 {
            assert_eq!(R611DP_CODE[i], R611DP_CODE[24]);
            assert_eq!(R611DP_CODE_SHA256[i], R611DP_CODE_SHA256[24]);
        }
    }

    #[test]
    fn r611dp_556810_indexes_table_by_top6_bits_and_returns_sar22() {
        assert_eq!(
            R611DP_9EC2EC,
            [
                0,
                0x0010_5340,
                0,
                0x0001_0534,
                0x0001_0534,
                0x1053_4000,
                0x0414_D000
            ]
        );
        assert_eq!(R611DP_9EADE8_INDEX, [0, 0, 0, 0, 0, 4, 1]);
        assert_eq!(R611DP_9EADE8_ENTRY, [1; 7]);
        for i in 0..7 {
            let mut table = [0u32; 64];
            table[R611DP_9EADE8_INDEX[i] as usize] = R611DP_9EADE8_ENTRY[i];
            let mut arg = 0u8;
            let ret = r611dp_556810(R611DP_9EC2EC[i], &table, |b| arg = b);
            assert_eq!((arg, ret), (1, 0), "dump {i}");
        }
        let mut table = [0u32; 64];
        table[63] = 0x7FC0_0000;
        let mut arg = 0u8;
        assert_eq!(r611dp_556810(63 << 26, &table, |b| arg = b), 0x1FF);
        assert_eq!(arg, 0);
        table[5] = 0x8000_00AB;
        let mut arg = 0u8;
        assert_eq!(r611dp_556810(5 << 26, &table, |b| arg = b), -512);
        assert_eq!(arg, 0xAB);
    }

    #[test]
    fn r611dp_56b7d0_packs_low_words_and_returns_4n_advance() {
        let src = [0x1234_ABCDu32, 0xFFFF_8001, 0x0000_7FFF, 0xDEAD_BEEF];
        let mut dst = [0i16; 4];
        assert_eq!(r611dp_56b7d0(&src, &mut dst, 3), 12);
        assert_eq!(dst[..3], [0xABCDu16 as i16, 0x8001u16 as i16, 0x7FFF]);
        assert_eq!(r611dp_56b7d0(&src, &mut dst, 0), 0);
        assert_eq!(r611dp_56b7d0(&src, &mut dst, -3), 0);
        assert_eq!(r611dp_56b7d0(&src, &mut dst, 4), 16);
        assert_eq!(dst[3], 0xBEEFu16 as i16);
    }

    #[test]
    fn r611dp_586ab0_writes_byte3_of_stride3556_entry_and_calls_565724() {
        assert_eq!(R611DP_CALLS[2], &[(28, 0x0056_5724)]);
        assert_eq!(
            R611DP_9F55AC_BYTE3,
            [0x32, 0x32, 0x32, 0x32, 0x32, 0x00, 0x40]
        );
        let mut written = None;
        let mut called = 0u32;
        let ret = r611dp_586ab0(
            0,
            0xAB,
            |addr, b| written = Some((addr, b)),
            |addr| {
                called = addr;
                0x55
            },
        );
        assert_eq!(written, Some((0x009F_55AF, 0xAB)));
        assert_eq!(called, 0x009F_55AC);
        assert_eq!(ret, 0x55);
        let mut addrs = (0u32, 0u32);
        r611dp_586ab0(
            1,
            7,
            |addr, _| addrs.0 = addr,
            |addr| {
                addrs.1 = addr;
                0
            },
        );
        assert_eq!(addrs, (0x009F_55AF + 3556, 0x009F_55AC + 3556));
    }

    #[test]
    fn r611dp_445350_calls_509220_with_a1_and_returns_a2() {
        assert_eq!(R611DP_CALLS[3], &[(15, 0x0050_9220)]);
        let mut seen = None;
        let ret = r611dp_445350(0x1111_2222, 0xDEAD_BEEF, |a| seen = Some(a));
        assert_eq!(seen, Some(0x1111_2222));
        assert_eq!(ret, 0xDEAD_BEEF);
    }

    #[test]
    fn r611dp_460db0_passes_f32_fields_18_20_and_narrows_result() {
        assert_eq!(R611DP_CALLS[4], &[(21, 0x0054_7250)]);
        let mut obj = [0u8; 0x24];
        obj[0x18..0x1C].copy_from_slice(&1.5f32.to_le_bytes());
        obj[0x20..0x24].copy_from_slice(&(-2.25f32).to_le_bytes());
        let mut seen = (0f32, 0f32);
        let ret = r611dp_460db0(&obj, |a, b| {
            seen = (a, b);
            3.75f64
        });
        assert_eq!(seen, (1.5, -2.25));
        assert_eq!(ret, 3.75f32);
        let wide = 1.0f64 + 1.0f64 / 3.0f64;
        assert_eq!(r611dp_460db0(&obj, |_, _| wide), wide as f32);
    }

    #[test]
    fn r611dp_46f5a0_orm1_stores_both_globals_and_returns_second() {
        for i in 0..7 {
            assert_eq!(R611DP_5B2C48[i] | 1, R611DP_5B2C48[i], "dump {i}");
            assert_eq!(R611DP_5B2C44[i] | 1, R611DP_5B2C44[i], "dump {i}");
            let mut a = R611DP_5B2C48[i];
            let mut b = R611DP_5B2C44[i];
            let ret = r611dp_46f5a0(a, b, &mut a, &mut b);
            assert_eq!(
                (a, b, ret),
                (R611DP_5B2C48[i], R611DP_5B2C44[i], R611DP_5B2C44[i])
            );
        }
        let mut x = 0u32;
        let mut y = 0u32;
        assert_eq!(r611dp_46f5a0(0x10, 0x20, &mut x, &mut y), 0x21);
        assert_eq!((x, y), (0x11, 0x21));
    }

    #[test]
    fn r611dp_5133a0_calls_513070_only_when_guards_allow() {
        assert_eq!(R611DP_82581C, [0; 7]);
        assert_eq!(R611DP_8290A0, [0; 7]);
        let mut hits = 0;
        for i in 0..7 {
            let ret = r611dp_5133a0(R611DP_82581C[i], R611DP_8290A0[i], || {
                hits += 1;
                0x77
            });
            assert_eq!(ret, Some(0x77));
        }
        assert_eq!(hits, 7);
        assert_eq!(r611dp_5133a0(1, 0, || 7), None);
        assert_eq!(r611dp_5133a0(0, 2, || 7), None);
        assert_eq!(r611dp_5133a0(0, 1, || 7), Some(7));
    }

    #[test]
    fn r611dp_53c340_initialises_8af1b0_and_schedules_53c490() {
        assert_eq!(R611DP_CALLS[7], &[(15, 0x004E_4F10), (27, 0x0051_7360)]);
        assert_eq!(
            R611DP_8AF1B0_HEAD0,
            [
                0x091F_B148,
                0x0686_B148,
                0x0691_B148,
                0x0688_B148,
                0x0686_B148,
                0x0686_B148,
                0x067E_B148
            ]
        );
        let mut init_seen = (0u32, 0u32);
        let mut sched_seen = (0u32, 0u32, 0u32, 0u32);
        let ret = r611dp_53c340(
            0x2222,
            |a, b| init_seen = (a, b),
            |a, b, c, d| {
                sched_seen = (a, b, c, d);
                0x77
            },
        );
        assert_eq!(init_seen, (R611DP_53C340_OBJ, 0x2222));
        assert_eq!(sched_seen, (28, 0, 0x2222, R611DP_53C340_CALLBACK));
        assert_eq!(ret, 0x77);
    }

    #[test]
    fn r611dp_561714_bounded_strlen_stops_at_nul_or_limit() {
        assert_eq!(R611DP_59A5A8_DWORD0, [0x3453_464E; 7]);
        assert_eq!(R611DP_MUTEX_NAME, b"NFS4_RUNNING_MUTEX\0");
        assert_eq!(r611dp_561714(R611DP_MUTEX_NAME, 4), 4);
        assert_eq!(r611dp_561714(R611DP_MUTEX_NAME, 18), 18);
        assert_eq!(r611dp_561714(R611DP_MUTEX_NAME, u32::MAX), 18);
        assert_eq!(r611dp_561714(R611DP_MUTEX_NAME, 0), 0);
        assert_eq!(r611dp_561714(b"abc\0", 2), 2);
        assert_eq!(r611dp_561714(b"abc\0", 3), 3);
        assert_eq!(r611dp_561714(b"abc\0", 10), 3);
        assert_eq!(r611dp_561714(b"\0abc", 0), 0);
    }

    #[test]
    fn r611dp_565dbf_returns_one_after_5_div_2_lahf_check() {
        assert_eq!(r611dp_565dbf(), 1);
        assert_eq!(R611DP_5C3968, [1; 7]);
        assert_eq!(R611DP_5C396C, [0; 7]);
        let c = R611DP_CODE[9];
        // mov eax,5; mov ebx,2; div bl; lahf; cmp ah,2
        assert_eq!(&c[5..11], &[0xB8, 0x05, 0x00, 0x00, 0x00, 0xBB]);
        assert_eq!(&c[11..17], &[0x02, 0x00, 0x00, 0x00, 0xF6, 0xF3]);
        assert_eq!(&c[17..21], &[0x9F, 0x80, 0xFC, 0x02]);
    }

    #[test]
    fn r611dp_4038c0_returns_one_iff_nonzero() {
        assert_eq!(r611dp_4038c0(0), 0);
        for v in [1u32, 2, 0x8000_0000, 0xFFFF_FFFF] {
            assert_eq!(r611dp_4038c0(v), 1);
        }
    }

    #[test]
    fn r611dp_46ce70_calls_438230_and_writes_edx_to_three_globals() {
        assert_eq!(R611DP_CALLS[11], &[(11, 0x0043_8230)]);
        assert_eq!(R611DP_7C3D3C, [0; 7]);
        assert_eq!(R611DP_687BBC, [0; 7]);
        assert_eq!(R611DP_687BC0, [0; 7]);
        assert_eq!(R611DP_687BC4, [0; 7]);
        for i in 0..7 {
            let mut seen = 0u32;
            let (eax, globals) = r611dp_46ce70(R611DP_7C3D3C[i], |arg| {
                seen = arg;
                (5, 0)
            });
            assert_eq!(seen, R611DP_7C3D3C[i]);
            assert_eq!((eax, globals), (5, [0; 3]));
        }
        let mut seen = 0u32;
        let (eax, globals) = r611dp_46ce70(0x99, |arg| {
            seen = arg;
            (0x1111, 0x2222)
        });
        assert_eq!(seen, 0x99);
        assert_eq!((eax, globals), (0x1111, [0x2222; 3]));
    }

    #[test]
    fn r611dp_4974d0_skips_when_guard_is_minus_one() {
        assert_eq!(R611DP_CALLS[12], &[(24, 0x0045_14A0), (29, 0x0049_7480)]);
        assert_eq!(R611DP_5B82F4, [u32::MAX; 7]);
        assert_eq!(R611DP_7C4B80, [1; 7]);
        assert_eq!(R611DP_5B82F8, [u32::MAX; 7]);
        for i in 0..7 {
            let hits = std::cell::Cell::new(0u32);
            r611dp_4974d0(
                R611DP_5B82F4[i],
                R611DP_5B82F8[i],
                R611DP_7C4B80[i],
                |_, _| hits.set(hits.get() + 1),
                || hits.set(hits.get() + 1),
            );
            assert_eq!(hits.get(), 0, "dump {i}");
        }
        let order = std::cell::Cell::new(0u32);
        let seen = std::cell::Cell::new((0u32, 0u32));
        r611dp_4974d0(
            0,
            0xAA,
            0xBB,
            |a, b| {
                assert_eq!(order.get(), 0);
                order.set(1);
                seen.set((a, b));
            },
            || {
                assert_eq!(order.get(), 1);
                order.set(2);
            },
        );
        assert_eq!((seen.get(), order.get()), ((0xBB, 0xAA), 2));
        let hits = std::cell::Cell::new(0u32);
        r611dp_4974d0(
            0xFFFF_FFFE,
            0,
            0,
            |_, _| hits.set(hits.get() + 1),
            || hits.set(hits.get() + 1),
        );
        assert_eq!(hits.get(), 2);
    }

    #[test]
    fn r611dp_4f7a38_probes_running_mutex_and_closes_handle() {
        assert_eq!(R611DP_59A5A8_DWORD0, [0x3453_464E; 7]);
        assert_eq!(R611DP_MUTEX_NAME, b"NFS4_RUNNING_MUTEX\0");
        assert_eq!(
            R611DP_58F5E4_OPENMUTEX,
            [
                0x7619_2E60,
                0x7619_2E60,
                0x7619_2E60,
                0x7619_2E60,
                0x7619_2E60,
                0x7672_2E60,
                0x7672_2E60
            ]
        );
        assert_eq!(
            R611DP_58F4BC_CLOSEHANDLE,
            [
                0x761A_3150,
                0x761A_3150,
                0x761A_3150,
                0x761A_3150,
                0x761A_3150,
                0x7673_3150,
                0x7673_3150
            ]
        );
        let mut args = (0u32, 0u32, 0usize);
        let mut closed = None;
        let mut name_seen = [0u8; 19];
        let ret = r611dp_4f7a38(
            |access, inherit, name| {
                args = (access, inherit, name.len());
                name_seen.copy_from_slice(name);
                0x1234
            },
            |h| closed = Some(h),
        );
        assert_eq!(ret, 1);
        assert_eq!(args, (0x001F_0001, 0, 19));
        assert_eq!(&name_seen, R611DP_MUTEX_NAME);
        assert_eq!(closed, Some(0x1234));
        let mut close_hits = 0;
        assert_eq!(r611dp_4f7a38(|_, _, _| 0, |_| close_hits += 1), 0);
        assert_eq!(close_hits, 0);
    }

    #[test]
    fn r611dp_570790_counts_set_bits_with_a1_and_a1_minus_1() {
        let expect = [0u32, 6, 0, 6, 6, 6, 6];
        for i in 0..7 {
            assert_eq!(r611dp_570790(R611DP_9EC2EC[i]), expect[i], "dump {i}");
        }
        assert_eq!(r611dp_570790(0), 0);
        assert_eq!(r611dp_570790(1), 1);
        assert_eq!(r611dp_570790(0x8000_0000), 1);
        assert_eq!(r611dp_570790(0xFFFF_FFFF), 32);
        assert_eq!(r611dp_570790(0x5555_5555), 16);
    }

    #[test]
    fn r611dp_410420_clears_field_804_when_flag_5a9_bit0_set() {
        let a1 = 0x0020_0000u32;
        let mut read = None;
        let mut cleared = None;
        let ret = r611dp_410420(
            a1,
            |addr| {
                read = Some(addr);
                0x01
            },
            |addr| cleared = Some(addr),
        );
        assert_eq!(read, Some(a1 + 0x5A9));
        assert_eq!(cleared, Some(a1 + 0x804));
        assert_eq!(ret, a1);
        let mut cleared = None;
        let ret = r611dp_410420(a1, |_| 0xFE, |addr| cleared = Some(addr));
        assert_eq!(cleared, None);
        assert_eq!(ret, a1);
        let mut cleared = None;
        r611dp_410420(a1, |_| 0x03, |addr| cleared = Some(addr));
        assert_eq!(cleared, Some(a1 + 0x804));
    }

    #[test]
    fn r611dp_4217c0_divides_5474d8_result_by_7c4cec() {
        assert_eq!(R611DP_CALLS[16], &[(5, 0x0054_74D8)]);
        assert_eq!(R611DP_7C4CEC, [2; 7]);
        assert_eq!(R611DP_5CEBB8, [0, 0, 0, 0, 1, 0, 1]);
        assert_eq!(R611DP_5CEBBC, [0; 7]);
        let mut seen = (0u32, 0u32);
        for i in 0..7 {
            let v = 1000 + i as u32;
            let (q, r) = r611dp_4217c0(0x11, 0x22, R611DP_7C4CEC[i], |a, b| {
                seen = (a, b);
                v
            });
            assert_eq!(seen, (0x11, 0x22));
            assert_eq!((q, r), (v / 2, v % 2));
        }
        let (q, r) = r611dp_4217c0(0, 0, 2, |_, _| u32::MAX);
        assert_eq!((q, r), (u32::MAX / 2, u32::MAX % 2));
        assert_eq!(q * 2 + r, u32::MAX);
        let (q, r) = r611dp_4217c0(0, 0, 7, |_, _| 100);
        assert_eq!((q, r), (14, 2));
    }

    #[test]
    fn r611dp_439290_calls_439120_then_schedules_4391b0_at_30() {
        assert_eq!(R611DP_CALLS[17], &[(6, 0x0043_9120), (28, 0x0051_9300)]);
        assert_eq!(
            R611DP_853B90,
            [
                0x05C3_3A80,
                0x032A_3A80,
                0x0335_3A80,
                0x032C_3A80,
                0x032A_3A80,
                0,
                0x0322_3A80
            ]
        );
        let log = std::cell::RefCell::new(Vec::new());
        let ret = r611dp_439290(
            R611DP_853B90[0],
            || log.borrow_mut().push("first"),
            |a, b, c, d| {
                log.borrow_mut().push("second");
                assert_eq!((a, b, c, d), (R611DP_853B90[0], 0x0043_91B0, 30, 0));
                0
            },
        );
        assert_eq!(*log.borrow(), vec!["first", "second"]);
        assert_eq!(ret, 0);
    }

    #[test]
    fn r611dp_49e8c0_checks_54ce50_38_and_19_then_calls_49fce0() {
        assert_eq!(
            R611DP_CALLS[18],
            &[(8, 0x0054_CE50), (22, 0x0054_CE50), (31, 0x0049_FCE0)]
        );
        let mut seen = Vec::new();
        let ret = r611dp_49e8c0(
            |n| {
                seen.push(n);
                0
            },
            || 99,
        );
        assert_eq!(ret, 0);
        assert_eq!(seen, vec![0x38]);
        seen.clear();
        let ret = r611dp_49e8c0(
            |n| {
                seen.push(n);
                if n == 0x38 {
                    1
                } else {
                    0
                }
            },
            || 99,
        );
        assert_eq!(ret, 0);
        assert_eq!(seen, vec![0x38, 0x19]);
        let mut last = 0;
        let ret = r611dp_49e8c0(
            |_| 7,
            || {
                last += 1;
                0x99
            },
        );
        assert_eq!(ret, 0x99);
        assert_eq!(last, 1);
    }

    #[test]
    fn r611dp_4c30b0_calls_4c2cc0_3_a1_8_and_adds_7() {
        assert_eq!(R611DP_CALLS[19], &[(24, 0x004C_2CC0)]);
        let mut seen = (0u32, 0u32, 0u32);
        let ret = r611dp_4c30b0(0x1234, |a, b, c| {
            seen = (a, b, c);
            0x100
        });
        assert_eq!(seen, (3, 0x1234, 8));
        assert_eq!(ret, 0x107);
        let ret = r611dp_4c30b0(0, |_, _, _| -7);
        assert_eq!(ret, 0);
    }

    #[test]
    fn r611dp_401fd0_zeroes_dwords_930_934_and_returns_a1() {
        let mut writes = Vec::new();
        let ret = r611dp_401fd0(0x0020_0000, |addr| writes.push(addr));
        assert_eq!(ret, 0x0020_0000);
        assert_eq!(writes, vec![0x0020_0000 + 0x930, 0x0020_0000 + 0x934]);
    }

    #[test]
    fn r611dp_566400_initialises_12_byte_record_and_returns_zero() {
        let mut dst = [0xAAu8; 12];
        assert_eq!(r611dp_566400(&mut dst), 0);
        assert_eq!(dst, [0xFF, 0xFF, 0xFF, 0xFF, 0, 0, 0, 0x7F, 0x40, 0, 0, 0]);
        assert_eq!(
            u32::from_le_bytes([dst[0], dst[1], dst[2], dst[3]]),
            u32::MAX
        );
        assert_eq!(u16::from_le_bytes([dst[4], dst[5]]), 0);
    }

    #[test]
    fn r611dp_56a870_parses_one_hex_digit_with_tolower_fallback() {
        for c in b'0'..=b'9' {
            assert_eq!(
                r611dp_56a870(c as i32, |_| -> i32 { panic!("tolower must not run") }),
                (c - b'0') as i32
            );
        }
        assert_eq!(r611dp_56a870('a' as i32, |c| c), 10);
        assert_eq!(r611dp_56a870('f' as i32, |c| c), 15);
        assert_eq!(r611dp_56a870('A' as i32, |c| c | 0x20), 10);
        assert_eq!(r611dp_56a870('F' as i32, |c| c | 0x20), 15);
        assert_eq!(r611dp_56a870('G' as i32, |c| c | 0x20), 16);
        assert_eq!(r611dp_56a870('`' as i32, |c| c), 16);
        assert_eq!(r611dp_56a870('g' as i32, |c| c), 16);
    }

    #[test]
    fn r611dp_56f900_destroys_and_frees_field_34_then_zeroes_it() {
        assert_eq!(R611DP_CALLS[23], &[(16, 0x0056_DF00), (24, 0x0054_5B30)]);
        let base = 0x0020_0000u32;
        let field = std::cell::Cell::new(0u32);
        let calls = std::cell::Cell::new(0u32);
        let ret = r611dp_56f900(
            base,
            &field,
            |_| calls.set(calls.get() + 1),
            |_| {
                calls.set(calls.get() + 1);
                0
            },
        );
        assert_eq!(ret, base as i32);
        assert_eq!(calls.get(), 0);

        let field = std::cell::Cell::new(0x1234u32);
        let mut seen = (0u32, 0u32);
        let ret = r611dp_56f900(
            base,
            &field,
            |p| {
                seen.0 = p;
                field.set(0x5678);
            },
            |p| {
                seen.1 = p;
                9
            },
        );
        assert_eq!(seen, (0x1234, 0x5678));
        assert_eq!(field.get(), 0);
        assert_eq!(ret, 9);
    }

    #[test]
    fn r611dp_4017a0_returns_second_argument() {
        assert_eq!(r611dp_4017a0(0x1111, 0x2222), 0x2222);
        assert_eq!(r611dp_4017a0(0, 0), 0);
        assert_eq!(r611dp_4017a0(u32::MAX, 0x8000_0000), 0x8000_0000);
    }

    #[test]
    fn r611dp_415360_returns_second_argument() {
        assert_eq!(r611dp_415360(0x1111, 0x2222), 0x2222);
        assert_eq!(r611dp_415360(u32::MAX, 1), 1);
    }

    #[test]
    fn r611dp_415e40_returns_second_argument() {
        assert_eq!(r611dp_415e40(0x1111, 0x2222), 0x2222);
        assert_eq!(r611dp_415e40(7, 0), 0);
    }

    #[test]
    fn r611dp_4164f0_returns_second_argument() {
        assert_eq!(r611dp_4164f0(0x1111, 0x2222), 0x2222);
        assert_eq!(r611dp_4164f0(0, 0xFFFF_FFFF), 0xFFFF_FFFF);
    }
}
