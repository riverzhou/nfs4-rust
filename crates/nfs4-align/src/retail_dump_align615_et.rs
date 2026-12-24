//! Round 615 Batch ET -- dump-numeric alignment of 14 functions (72..76 B).
//!
//! Evidence: code bytes, direct `call rel32` targets, immediates and data
//! globals come from the seven sparse read-only dumps (`pairfinal`,
//! `gstatecheck`, `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`,
//! `pause`) read through `tools/research/dump_align_kit.py` (ranges sidecars;
//! never indexed by VA).  All 14 bodies are byte-identical in 7/7 dumps
//! (`kit.code_pin(ea,size)`).  No image or perceptual metric is used.
//!
//! Hex-Rays output in `re/decompiled/all/` cross-checks the semantics, while
//! the dumped machine code is the authority where the decompiler loses a
//! register: sub_47A600 passes a1 in EAX and a3 in ECX to sub_4EE210 (EDX is
//! the local buffer), and sub_4D1B70 reads EDX = dword_7C4BEC back from
//! sub_43C610 to index dword_661A88.
//!
//! Every external callee is injected as a closure; dumped scalar values, bit
//! patterns and thresholds are asserted from the seven-dump constants below.
//! Floats are checked by exact bit pattern (0 ULP) or against an explicit
//! <= 1e-7 absolute bound where a real-valued sum is involved.
//!
//! | # | EA | size | dumped shape |
//! |---|---|---|---|
//! | 1 | 0x004E9E00 | 72 | sub_555510(old) x3 clears 821570/826580/826584; sub_547C8C(82177C,0x3C) zero-fills 60 B; EAX=8217B8 |
//! | 2 | 0x00406D20 | 73 | f32[a1+0x2A4] = i32[a1+0xD4] * f64[0x59119F]; if f32 < 0.0 add 1.0 |
//! | 3 | 0x004C6660 | 73 | if 7C4BE4==0 && 7C4BE8!=0: "SaveData\\" + "ghost.gst" -> sub_4C62F0 |
//! | 4 | 0x00477830 | 74 | return (i8)a1 != 1 \|\| (dword_7C3E88[34*(a1>>28)] & 4) != 0 |
//! | 5 | 0x00489910 | 74 | [a1+0x8C]=a2; if a2>=0: node=sub_4884E0(a1,a2); [node+0x18]=a3; return sub_489B80(a1) |
//! | 6 | 0x0048F100 | 74 | ax = bit1(word[a1+0x1E]) ? -1 : (fnptr, |=2, 4EBDD0 if [a1+0x2C]!=0) |
//! | 7 | 0x0049CE30 | 74 | gate obj_72B420, [obj+0x5C], 72B448; sub_4EF160(field); sub_4ED8A0(field,g,a1) |
//! | 8 | 0x004D1B70 | 74 | 7C4BEC==1 -> 0; 43C610(0,7C4D24)==661A88[7C4BEC]; 43DED0(0)==1; 828FDC==0; 7CBACC!=0 |
//! | 9 | 0x00539F30 | 74 | table = 7C4BEC==1 ? 853A30 + (a1[4]<<5) : 853A10; sub_51A2C0(table,0x78,7C4CF4) |
//! | 10 | 0x0047A600 | 76 | out = FF000000 \| (v4&FF)<<16 \| (v5&FF)<<8 \| (v6&FF) from 4EE210(eax=a1,edx=&buf,ecx=a3); return a2 |
//! | 11 | 0x0047FD20 | 76 | sub_47FC70(a1) && (a1==32 \|\| 65..90 \|\| 97..122) |
//! | 12 | 0x00489310 | 76 | a3>=0 ? sub_4891C0(a1,a2,a3+571,a4) : sub_489130(a1,a2,"-",a4,0) |
//! | 13 | 0x00552AA0 | 76 | f32[a1+0xD0..0xDC] = a2, a2+a4, a3, a3+a5; sub_552550(a1,6,1) |
//! | 14 | 0x00553C40 | 76 | ptr=9E9510; if [ptr+0x18]!=0 clear [+0x20]; 5469D0; spin while i=0!=[ptr] && ecx && ecx==[ptr+0x18]: 546790(0) |

#![allow(dead_code)]

pub const R615ET_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R615ET_EAS: [u32; 14] = [
    0x004E9E00, 0x00406D20, 0x004C6660, 0x00477830, 0x00489910, 0x0048F100, 0x0049CE30, 0x004D1B70,
    0x00539F30, 0x0047A600, 0x0047FD20, 0x00489310, 0x00552AA0, 0x00553C40,
];
pub const R615ET_SIZES: [u16; 14] = [72, 73, 73, 74, 74, 74, 74, 74, 74, 76, 76, 76, 76, 76];

pub const R615ET_CODE_SHA256: [&str; 14] = [
    "82ecefbacb6be77ba4b3100160fca5a0abf3b5bf8e36a0cf37ba683bb8153d95",
    "1ce813cd549defb78b6a81baeb5673affb6c1be87abc5eede26e7e90048f5ba9",
    "58c9f424b414e70df6e7db000fc0d31b09dc5dc8f702534f27594bec7dcbfc37",
    "41e51b33b816a32987818a5487901b7a9d4bdf28efc228078dbdb2817806d9ce",
    "aec7257d1253ea86120b8bae80fb549eec0a0e51d7bf12d860519ef1623e2eab",
    "f0ce05f6acfb7b4b52ec95c11172f04b25de295af87ab38d5ab6b30deabdeba4",
    "d711edec2d17279d35a074119b3c9e1c3f037eede10b962a7ddfa36f5920e2c4",
    "3aca28ccc41193f59cf4e8fcaa770d6c50c48f298f3cd0c75bd1423bff2aa3af",
    "13d55cb6dfc4009810aa5d409bce8689b8c805d0cd74de24b752b0d6f4625503",
    "08e2e557d9adeb85ad66cbc1b3a5b4e30a0ab3e7dbbce8289f1008e81bda8f8c",
    "b8776959b1cd581782f8efbc097d78ab2e7d28c0260fccfa694e5f1dfec5eaa5",
    "ee7314f5f9ca2e0da0ae131256290c9be7bbc7575d21b5dd2f3a87ed6720c9c7",
    "abf934509d0ee8fa6d657a954205aea0e848d571b47142b9fe3bd02f7f776cc8",
    "f9cfdb6aa32386efef4c17090e76289fc29964259e9f82c92bf6efad0b300356",
];
pub const R615ET_CODE_FNV64: [u64; 14] = [
    0x26FEBEADFEBCB190,
    0xC2FD78838D9D4F4D,
    0xEE73C3A79238FE13,
    0x98EE6429EEA2559A,
    0x130875B920904BBB,
    0x7FAB15D1828CE1E3,
    0x86BB2D81FD5FAB64,
    0x2C2D3420D10686A0,
    0x699D5216BAA19D57,
    0x1120A81D6C516A1E,
    0x0E26199BD1211A42,
    0xF9B4A04DBC1665F4,
    0x9F91FF2A261D5976,
    0x5434B5AAA1632899,
];

/// Dumped body bytes per EA (7/7 identical; `pairfinal` copy shown).
pub const R615ET_CODE: [&[u8]; 14] = [
    &[
        0x52, 0x55, 0x89, 0xE5, 0xA1, 0x70, 0x15, 0x82, 0x00, 0xE8, 0x02, 0xB7, 0x06, 0x00, 0x31,
        0xD2, 0xA1, 0x80, 0x65, 0x82, 0x00, 0x89, 0x15, 0x70, 0x15, 0x82, 0x00, 0xE8, 0xF0, 0xB6,
        0x06, 0x00, 0xA1, 0x84, 0x65, 0x82, 0x00, 0x89, 0x15, 0x80, 0x65, 0x82, 0x00, 0xE8, 0xE0,
        0xB6, 0x06, 0x00, 0xB8, 0x7C, 0x17, 0x82, 0x00, 0x89, 0x15, 0x84, 0x65, 0x82, 0x00, 0xBA,
        0x3C, 0x00, 0x00, 0x00, 0xE8, 0x47, 0xDE, 0x05, 0x00, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xDB, 0x80, 0xD4,
        0x00, 0x00, 0x00, 0xDC, 0x0D, 0x9F, 0x11, 0x59, 0x00, 0x8B, 0x45, 0xFC, 0xD9, 0x98, 0xA4,
        0x02, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xD9, 0xEE, 0xD9, 0x80, 0xA4, 0x02, 0x00, 0x00, 0xDD,
        0x5D, 0xF4, 0xDC, 0x5D, 0xF4, 0xDF, 0xE0, 0x9E, 0x76, 0x0E, 0xD9, 0xE8, 0xDC, 0x45, 0xF4,
        0x8B, 0x45, 0xFC, 0xD9, 0x98, 0xA4, 0x02, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x81, 0xEC, 0x00, 0x01, 0x00, 0x00, 0x83, 0x3D, 0xE4, 0x4B, 0x7C, 0x00,
        0x00, 0x75, 0x33, 0x83, 0x3D, 0xE8, 0x4B, 0x7C, 0x00, 0x00, 0x74, 0x2A, 0xB8, 0x01, 0x00,
        0x00, 0x00, 0xE8, 0x4B, 0x63, 0x03, 0x00, 0x50, 0x68, 0xFD, 0x8D, 0x59, 0x00, 0x8D, 0x85,
        0x00, 0xFF, 0xFF, 0xFF, 0x50, 0xE8, 0xE9, 0xF7, 0x07, 0x00, 0x83, 0xC4, 0x0C, 0x8D, 0x85,
        0x00, 0xFF, 0xFF, 0xFF, 0xE8, 0x4B, 0xFC, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xC1, 0xE0,
        0x18, 0xC1, 0xF8, 0x18, 0x83, 0xF8, 0x01, 0x74, 0x0A, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89,
        0xEC, 0x5D, 0x5A, 0xC3, 0x8B, 0x55, 0xFC, 0xC1, 0xEA, 0x1C, 0x89, 0xD0, 0xC1, 0xE0, 0x04,
        0x01, 0xD0, 0xF6, 0x04, 0xC5, 0x88, 0x3E, 0x7C, 0x00, 0x04, 0x74, 0x0A, 0xB8, 0x01, 0x00,
        0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xEC, 0x89, 0x55, 0xF0, 0x89, 0x5D, 0xF4,
        0x8B, 0x45, 0xEC, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF0, 0x8B, 0x55, 0xF8, 0x89, 0x82, 0x8C,
        0x00, 0x00, 0x00, 0x83, 0x7D, 0xF0, 0xFF, 0x7E, 0x17, 0x8B, 0x55, 0xF0, 0x8B, 0x45, 0xF8,
        0xE8, 0x9E, 0xEB, 0xFF, 0xFF, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xF4, 0x8B, 0x55, 0xFC, 0x89,
        0x42, 0x18, 0x8B, 0x45, 0xEC, 0xE8, 0x2A, 0x02, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x66, 0x8B,
        0x40, 0x1E, 0xC1, 0xE0, 0x0E, 0x66, 0xC1, 0xF8, 0x0F, 0x66, 0x85, 0xC0, 0x75, 0x28, 0x8B,
        0x45, 0xFC, 0x83, 0x38, 0x00, 0x74, 0x08, 0x8B, 0x45, 0xFC, 0x8B, 0x55, 0xFC, 0xFF, 0x12,
        0x8B, 0x45, 0xFC, 0x80, 0x48, 0x1E, 0x02, 0x8B, 0x45, 0xFC, 0x83, 0x78, 0x2C, 0x00, 0x74,
        0x08, 0x8B, 0x45, 0xFC, 0xE8, 0x8B, 0xCC, 0x05, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x8B, 0x15, 0x20, 0xB4, 0x72, 0x00, 0x85, 0xD2, 0x74, 0x35,
        0x8B, 0x4A, 0x5C, 0x89, 0xD0, 0x85, 0xC9, 0x74, 0x2C, 0x83, 0x3D, 0x48, 0xB4, 0x72, 0x00,
        0x00, 0x74, 0x23, 0x89, 0xC8, 0xE8, 0x08, 0x23, 0x05, 0x00, 0xD9, 0x45, 0x10, 0x83, 0xEC,
        0x04, 0x8B, 0x15, 0x48, 0xB4, 0x72, 0x00, 0xA1, 0x20, 0xB4, 0x72, 0x00, 0xD9, 0x1C, 0x24,
        0x8B, 0x40, 0x5C, 0xE8, 0x2C, 0x0A, 0x05, 0x00, 0x5D, 0x5A, 0x59, 0xC2, 0x04, 0x00,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0x3D, 0xEC, 0x4B, 0x7C, 0x00, 0x01, 0x74, 0x36, 0x31,
        0xC0, 0x8B, 0x15, 0x24, 0x4D, 0x7C, 0x00, 0xE8, 0x85, 0xAA, 0xF6, 0xFF, 0x8B, 0x0C, 0x95,
        0x88, 0x1A, 0x66, 0x00, 0x39, 0xC8, 0x75, 0x1E, 0x31, 0xC8, 0xE8, 0x33, 0xC3, 0xF6, 0xFF,
        0x83, 0xF8, 0x01, 0x75, 0x12, 0x83, 0x3D, 0xDC, 0x8F, 0x82, 0x00, 0x00, 0x75, 0x09, 0x83,
        0x3D, 0xCC, 0xBA, 0x7C, 0x00, 0x00, 0x75, 0x02, 0x31, 0xC0, 0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x83, 0x3D, 0xEC, 0x4B,
        0x7C, 0x00, 0x01, 0x75, 0x1B, 0x8B, 0x1D, 0xF4, 0x4C, 0x7C, 0x00, 0x8B, 0x45, 0xFC, 0x8B,
        0x40, 0x04, 0xC1, 0xE0, 0x05, 0xBA, 0x78, 0x00, 0x00, 0x00, 0x05, 0x30, 0x3A, 0x85, 0x00,
        0xEB, 0x10, 0xBA, 0x78, 0x00, 0x00, 0x00, 0xB8, 0x10, 0x3A, 0x85, 0x00, 0x8B, 0x1D, 0xF4,
        0x4C, 0x7C, 0x00, 0xE8, 0x4C, 0x03, 0xFE, 0xFF, 0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x18, 0x89, 0x45, 0xFC, 0x89, 0x55, 0xF8, 0x8B, 0x45,
        0xFC, 0x8D, 0x55, 0xE8, 0xE8, 0xF8, 0x3B, 0x07, 0x00, 0x8B, 0x4D, 0xE8, 0x81, 0xE1, 0xFF,
        0x00, 0x00, 0x00, 0xC1, 0xE1, 0x10, 0x81, 0xC9, 0x00, 0x00, 0x00, 0xFF, 0x8B, 0x45, 0xEC,
        0x25, 0xFF, 0x00, 0x00, 0x00, 0xC1, 0xE0, 0x08, 0x09, 0xC1, 0x8B, 0x55, 0xF0, 0x81, 0xE2,
        0xFF, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0x09, 0xD1, 0x89, 0x08, 0x89, 0xEC, 0x5D, 0x59,
        0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xC6, 0x45, 0xFC, 0x01, 0x8B, 0x45,
        0xF8, 0xE8, 0x3B, 0xFF, 0xFF, 0xFF, 0x88, 0x45, 0xFC, 0x80, 0x7D, 0xFC, 0x00, 0x74, 0x27,
        0x83, 0x7D, 0xF8, 0x20, 0x74, 0x18, 0x83, 0x7D, 0xF8, 0x41, 0x7C, 0x06, 0x83, 0x7D, 0xF8,
        0x5A, 0x7E, 0x0C, 0x83, 0x7D, 0xF8, 0x61, 0x7C, 0x0A, 0x83, 0x7D, 0xF8, 0x7A, 0x7F, 0x04,
        0xB0, 0x01, 0xEB, 0x02, 0x30, 0xC0, 0x88, 0x45, 0xFC, 0x8A, 0x45, 0xFC, 0x89, 0xEC, 0x5D,
        0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x89, 0x5D, 0xF8,
        0x89, 0x4D, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x7D, 0x19, 0x8B, 0x5D, 0xF8, 0x8B, 0x55, 0xF4,
        0x6A, 0x00, 0x8B, 0x45, 0xF0, 0xB9, 0x48, 0x66, 0x59, 0x00, 0xE8, 0xF3, 0xFD, 0xFF, 0xFF,
        0x89, 0xEC, 0x5D, 0xC3, 0x8B, 0x4D, 0xFC, 0x81, 0xC1, 0x3B, 0x02, 0x00, 0x00, 0x8B, 0x5D,
        0xF8, 0x8B, 0x55, 0xF4, 0x8B, 0x45, 0xF0, 0xE8, 0x68, 0xFE, 0xFF, 0xFF, 0x89, 0xEC, 0x5D,
        0xC3,
    ],
    &[
        0x53, 0x52, 0xD9, 0x44, 0x24, 0x0C, 0xD9, 0x44, 0x24, 0x10, 0x8B, 0x54, 0x24, 0x0C, 0xBB,
        0x01, 0x00, 0x00, 0x00, 0xD9, 0xC9, 0xD8, 0x44, 0x24, 0x14, 0xD9, 0xC9, 0xD8, 0x44, 0x24,
        0x18, 0x89, 0x90, 0xD0, 0x00, 0x00, 0x00, 0x8B, 0x54, 0x24, 0x10, 0xD9, 0xC9, 0xD9, 0x98,
        0xD4, 0x00, 0x00, 0x00, 0x89, 0x90, 0xD8, 0x00, 0x00, 0x00, 0xBA, 0x06, 0x00, 0x00, 0x00,
        0xD9, 0x98, 0xDC, 0x00, 0x00, 0x00, 0xE8, 0x69, 0xFA, 0xFF, 0xFF, 0x5A, 0x5B, 0xC2, 0x10,
        0x00,
    ],
    &[
        0x51, 0x52, 0x8B, 0x15, 0x10, 0x95, 0x9E, 0x00, 0x85, 0xD2, 0x74, 0x34, 0x8B, 0x4A, 0x18,
        0x85, 0xC9, 0x74, 0x07, 0xC7, 0x41, 0x20, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x15, 0x10, 0x95,
        0x9E, 0x00, 0x8B, 0x12, 0xB8, 0x14, 0x95, 0x9E, 0x00, 0xE8, 0x64, 0x2D, 0xFF, 0xFF, 0x31,
        0xD2, 0xA1, 0x10, 0x95, 0x9E, 0x00, 0x3B, 0x10, 0x74, 0x09, 0x85, 0xC9, 0x74, 0x05, 0x3B,
        0x48, 0x18, 0x74, 0x03, 0x5A, 0x59, 0xC3, 0x89, 0xD0, 0xE8, 0x06, 0x2B, 0xFF, 0xFF, 0xEB,
        0xE2,
    ],
];

/// Direct `call rel32` sites as `(offset-in-body, target)` decoded from the dump bytes.
pub const R615ET_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[
        (9, 0x00555510),
        (27, 0x00555510),
        (43, 0x00555510),
        (64, 0x00547C8C),
    ],
    &[],
    &[(32, 0x004FC9D0), (50, 0x00545E80), (64, 0x004C62F0)],
    &[],
    &[(45, 0x004884E0), (65, 0x00489B80)],
    &[(64, 0x004EBDD0)],
    &[(35, 0x004EF160), (63, 0x004ED8A0)],
    &[(22, 0x0043C610), (40, 0x0043DED0)],
    &[(63, 0x0051A2C0)],
    &[(19, 0x004EE210)],
    &[(16, 0x0047FC70)],
    &[(40, 0x00489130), (67, 0x004891C0)],
    &[(66, 0x00552550)],
    &[(39, 0x005469D0), (69, 0x00546790)],
];

// --- dump-observed globals (7 values in R615ET_DUMPS order) ---
pub const R615ET_DWORD_821570: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R615ET_DWORD_826580: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R615ET_DWORD_826584: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R615ET_DWORD_7C4BE4: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R615ET_DWORD_7C4BE8: [u32; 7] = [0x22E, 0x0, 0x0, 0x29C, 0x2A1, 0x0, 0x0];
pub const R615ET_DWORD_7C4BEC: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R615ET_DWORD_7C4BF4: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R615ET_DWORD_7C4CF4: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R615ET_DWORD_7C4D24: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R615ET_DWORD_72B420: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R615ET_DWORD_72B448: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R615ET_DWORD_828FDC: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x1];
pub const R615ET_DWORD_7CBACC: [u32; 7] = [0x1, 0x1, 0x1, 0x1, 0x1, 0x0, 0x1];
pub const R615ET_DWORD_661950_0: [u32; 7] = [
    0x65B030, 0x65B030, 0x65B030, 0x65B030, 0x65B030, 0x0, 0x65B030,
];
pub const R615ET_DWORD_661958_0: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x65F1D0];
pub const R615ET_DWORD_661A88_0: [u32; 7] = [
    0x661D98, 0x661D98, 0x661D98, 0x661D98, 0x661D98, 0x0, 0x661D98,
];
pub const R615ET_DWORD_9E9510: [u32; 7] = [
    0x52EE0B0, 0x295E0B0, 0x2A0E0B0, 0x297E0B0, 0x295E0B0, 0x295E0B0, 0x28DE0B0,
];
pub const R615ET_9E9510_FIRST: [u32; 7] = [0xBA0, 0xB04, 0xB04, 0xB04, 0xB04, 0xACC, 0xAD4];
pub const R615ET_9E9510_FIELD18: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R615ET_9E9510_FIELD20: [u32; 7] = [0x3, 0x3, 0x3, 0x3, 0x3, 0x3, 0x3];
pub const R615ET_DWORD_5C4750: [u32; 7] = [
    0xB40CE0, 0x1F0CE0, 0x1F0CE0, 0x28F0CE0, 0x1F0CE0, 0xA80D20, 0x1F0CE0,
];

/// `dword_7C3E88[34*i]` low bytes used by sub_477830; all 7 dumps agree.
pub const R615ET_TABLE_7C3E88_16: [u32; 16] = [
    0x1, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0,
];

/// First 8 dwords at 0x00661A88 (pairfinal / 6 of 7 dumps; dialog snapshot has zeros).
pub const R615ET_TABLE_661A88_8: [u32; 8] = [
    0x00661D98, 0x0066286C, 0x00663340, 0x00663E14, 0x006648E8, 0x006653BC, 0x00665E90, 0x00666964,
];

/// First 16 dwords at 0x00853A10 (pairfinal; identical in 6/7 dumps).
pub const R615ET_TABLE_853A10_16: [u32; 16] = [
    0x00000000, 0xFFFFFFC4, 0x00000F00, 0x00000870, 0x00000000, 0x00000078, 0x00000F00, 0x00000780,
    0x00000000, 0xFFFFFDE4, 0x00000F00, 0x00000870, 0x00000000, 0x00000000, 0x00000F00, 0x00000438,
];
/// First 16 dwords at 0x00853A30 (pairfinal; identical in 6/7 dumps).
pub const R615ET_TABLE_853A30_16: [u32; 16] = [
    0x00000000, 0xFFFFFDE4, 0x00000F00, 0x00000870, 0x00000000, 0x00000000, 0x00000F00, 0x00000438,
    0x00000000, 0x0000021C, 0x00000F00, 0x00000870, 0x00000000, 0x00000438, 0x00000F00, 0x00000438,
];

/// f64 at 0x0059119F: bits 0x3F4FFFFAA19C4774 (7/7 dumps), just below 2^-10.
pub const R615ET_F64_59119F_BITS: [u64; 7] = [0x3F4FFFFAA19C4774; 7];
/// f32 at 0x005AA248: bits 0x37800000 = 2^-16 (7/7 dumps).
pub const R615ET_F32_5AA248_BITS: [u32; 7] = [0x37800000; 7];

/// 60 zero bytes at 0x0082177C..0x008217B8 in 7/7 dumps (zeroed by sub_547C8C).
pub const R615ET_BYTES_82177C_60_ZERO: bool = true;
/// Format string at 0x00598DFD = "%sghost.gst" (7/7).
pub const R615ET_FMT_598DFD: [u8; 12] = [37, 115, 103, 104, 111, 115, 116, 46, 103, 115, 116, 0];
/// Prefix table entry 1 at 0x0059BAA6 = "SaveData\\" (7/7 dumps).
pub const R615ET_PREFIX_59BAA6: [u8; 10] = [83, 97, 118, 101, 68, 97, 116, 97, 92, 0];
/// asc_596648 = "-" (2 bytes, 7/7 dumps).
pub const R615ET_MINUS_596648: [u8; 2] = [45, 0];

// ---------------------------------------------------------------------------
// Dumped immediate shapes used by the models below.
// ---------------------------------------------------------------------------

/// 60-byte zero-fill destination of `sub_4E9E00` (`mov eax,0x82177C; edx=0x3C`).
pub const R615ET_ZERO_REGION: u32 = 0x0082_177C;
pub const R615ET_ZERO_REGION_LEN: u32 = 0x3C;
/// EAX returned by `sub_547C8C(0x82177C, 0x3C)`: the fill ends here.
pub const R615ET_ZERO_REGION_END: u32 = R615ET_ZERO_REGION + R615ET_ZERO_REGION_LEN;

/// Decode a `call rel32` at `off` in a dumped body (the only direct-call form here).
pub fn r615et_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let end = off.checked_add(5)?;
    if code.get(off..end)?.first() != Some(&0xE8) {
        return None;
    }
    let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
    Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
}

// ===========================================================================
// Function models (EA order of R615ET_EAS).
// ===========================================================================

/// `sub_4E9E00` @ 0x004E9E00 (72 B), no arguments.
///
/// `eax=dword_821570; call sub_555510; dword_821570=0` repeated for
/// `dword_826580` and `dword_826584`, then `eax=0x82177C, edx=0x3C` and a
/// tail call to `sub_547C8C` (EBX=0, the CRT-style zero fill).  The fill walks
/// EAX forward by 60 bytes and hands back EAX = 0x8217B8.  Callback args are
/// the old argument loaded into EAX before each clear; the return is the
/// zero-fill result.
pub fn r615et_4e9e00(
    g_821570: &mut u32,
    g_826580: &mut u32,
    g_826584: &mut u32,
    mut clear_555510: impl FnMut(u32) -> u32,
    zero_fill_547c8c: impl FnOnce(u32, u32) -> u32,
) -> u32 {
    clear_555510(*g_821570);
    *g_821570 = 0;
    clear_555510(*g_826580);
    *g_826580 = 0;
    clear_555510(*g_826584);
    *g_826584 = 0;
    zero_fill_547c8c(R615ET_ZERO_REGION, R615ET_ZERO_REGION_LEN)
}

/// `sub_406D20` @ 0x00406D20 (73 B), EAX = object.
///
/// `fild dword[a1+0xD4]; fmul qword[0x59119F]; fstp f32[a1+0x2A4]`; then the
/// f32 is widened back to f64 and compared with 0.0: when negative, `fld1;
/// fadd` adds 1.0 in x87 and stores f32[a1+0x2A4] again.  The constant is the
/// dumped f64 bits `0x3F4FFFFAA19C4774` (2^-10 minus 2.5e-9).
pub fn r615et_406d20(value_at_212: i32, slot_2a4: &mut f32) {
    let scale = f64::from_bits(R615ET_F64_59119F_BITS[0]);
    let scaled = (value_at_212 as f64 * scale) as f32;
    *slot_2a4 = if f64::from(scaled) < 0.0 {
        (f64::from(scaled) + 1.0) as f32
    } else {
        scaled
    };
}

/// `sub_4C6660` @ 0x004C6660 (73 B), no arguments.
///
/// Only when `dword_7C4BE4 == 0 && dword_7C4BE8 != 0`: `sub_4FC9D0(eax=1)`
/// indexes `off_5BD2DC` (entry 1 is `"SaveData\\"`), `sprintf_(buf,
/// "%sghost.gst", prefix)` builds the 256-byte path, and `sub_4C62F0(eax=buf)`
/// receives it.  Returns `Some(path)` with the callback invoked, else `None`.
pub fn r615et_4c6660(
    g_7c4be4: u32,
    g_7c4be8: u32,
    prefix_from_4fc9d0_eax1: &str,
    mut dispatch_4c62f0: impl FnMut(&str),
) -> Option<String> {
    if g_7c4be4 != 0 || g_7c4be8 == 0 {
        return None;
    }
    let path = format!("{prefix_from_4fc9d0_eax1}ghost.gst");
    dispatch_4c62f0(&path);
    Some(path)
}

/// `sub_477830` @ 0x00477830 (74 B), EAX = a1.
///
/// `shl eax,24; sar eax,24; cmp eax,1` tests the sign-extended low byte of a1.
/// If it is not 1 the answer is 1.  Otherwise index = a1 >> 28 and the answer
/// is bit 2 of the dword at `0x7C3E88 + 34*4*index` (stride 136).  In all seven
/// dumps the 16-entry stride table has only entry 0 non-zero (=1).
pub fn r615et_477830(a1: u32, table_7c3e88: &[u32; 16]) -> u32 {
    if (a1 as u8 as i8) != 1 {
        return 1;
    }
    let index = (a1 >> 28) as usize;
    u32::from(table_7c3e88[index] & 4 != 0)
}

/// `sub_489910` @ 0x00489910 (74 B), EAX=a1, EDX=a2, EBX=a3.
///
/// `*(u32*)(a1+0x8C) = a2` always.  When signed a2 >= 0 (the dumped bytes
/// `cmp [ebp-0x10],-1; jle`), call `sub_4884E0(eax=a1, edx=a2)` and store a3
/// at `[node+0x18]` with no null check.  Then tail-call `sub_489B80(eax=a1)`
/// and return its EAX.  `nodes_plus_18[i]` stands for `*(node_i+0x18)`.
pub fn r615et_489910(
    a1: u32,
    a2: i32,
    a3: u32,
    field_8c: &mut u32,
    find_4884e0: impl FnOnce(u32, i32) -> Option<usize>,
    nodes_plus_18: &mut [u32],
    call_489b80: impl FnOnce(u32) -> u32,
) -> u32 {
    *field_8c = a2 as u32;
    if a2 >= 0 {
        let idx = find_4884e0(a1, a2).expect("sub_4884E0 returned null; retail writes [0+0x18]");
        nodes_plus_18[idx] = a3;
    }
    call_489b80(a1)
}

/// `sub_48F100` @ 0x0048F100 (74 B), EAX = a1.
///
/// `ax = i16((word[a1+0x1E] << 14) >> 15)` is -1 when bit 1 of that word is
/// set (early return, no side effects) and 0 otherwise.  On the 0 path: if
/// `dword[a1] != 0` call the fn pointer there (EAX=EDX=a1 not modelled);
/// `byte[a1+0x1E] |= 2`; when `dword[a1+0x2C] != 0` return `sub_4EBDD0(a1)`
/// low 16 bits, else return low 16 bits of a1.
pub fn r615et_48f100(
    a1: u32,
    flags_1e: &mut u16,
    dword_at_a1: u32,
    dword_2c: u32,
    call_fnptr_at_a1: impl FnOnce(),
    call_4ebdd0: impl FnOnce(u32) -> u32,
) -> i16 {
    let ax = ((*flags_1e << 14) as i16) >> 15;
    if ax != 0 {
        return ax;
    }
    if dword_at_a1 != 0 {
        call_fnptr_at_a1();
    }
    *flags_1e |= 2;
    if dword_2c != 0 {
        return call_4ebdd0(a1) as i16;
    }
    a1 as i16
}

/// `sub_49CE30` @ 0x0049CE30 (74 B), `__stdcall(float a1)` (`[ebp+0x10]`).
///
/// `edx = dword_72B420`; if 0 the body returns the incoming EAX (no write).
/// `eax = edx`; if `dword[edx+0x5C] == 0` or `dword_72B448 == 0` return EAX =
/// dword_72B420.  Otherwise `sub_4EF160(eax=dword[edx+0x5C])`, reload that
/// field into EAX, EDX = dword_72B448, push the float and call
/// `sub_4ED8A0(eax=field, edx=g, f32)` whose EAX is returned.
pub fn r615et_49ce30(
    entry_eax: u32,
    obj_72b420: u32,
    field_5c_of_obj: u32,
    g_72b448: u32,
    a1: f32,
    call_4ef160: impl FnOnce(u32),
    call_4ed8a0: impl FnOnce(u32, u32, f32) -> u32,
) -> u32 {
    if obj_72b420 == 0 {
        return entry_eax;
    }
    if field_5c_of_obj == 0 || g_72b448 == 0 {
        return obj_72b420;
    }
    call_4ef160(field_5c_of_obj);
    call_4ed8a0(field_5c_of_obj, g_72b448, a1)
}

/// `sub_4D1B70` @ 0x004D1B70 (74 B), no arguments.
///
/// If `dword_7C4BEC == 1` return 0.  Else EAX=0, EDX=dword_7C4D24, call
/// `sub_43C610`; on return EDX = dword_7C4BEC (43C610 loads it), so
/// `ecx = dword_661A88[dword_7C4BEC]`.  When EAX != ECX return 0.  Then
/// `sub_43DED0(eax = v0 ^ v2)` (== 0 here) must return 1, `dword_828FDC`
/// must be 0 and `dword_7CBACC` must be non-zero, else 0; otherwise 1.
pub fn r615et_4d1b70(
    g_7c4bec: u32,
    g_7c4d24: u32,
    table_661a88: &[u32],
    call_43c610: impl FnOnce(u32, u32) -> u32,
    call_43ded0: impl FnOnce(u32) -> u32,
    g_828fdc: u32,
    g_7cbacc: u32,
) -> u32 {
    if g_7c4bec == 1 {
        return 0;
    }
    let v0 = call_43c610(0, g_7c4d24);
    let v2 = table_661a88[g_7c4bec as usize];
    if v0 != v2 {
        return 0;
    }
    let result = call_43ded0(v2 ^ v0);
    if result != 1 || g_828fdc != 0 || g_7cbacc == 0 {
        return 0;
    }
    1
}

/// `sub_539F30` @ 0x00539F30 (74 B), EAX = a1 (pointer; field at +4).
///
/// `dword_7C4BEC == 1`: EAX = `0x853A30 + (dword[a1+4] << 5)`; otherwise EAX =
/// `0x853A10`.  EDX = 0x78, EBX = dword_7C4CF4 in both paths, then tail-call
/// `sub_51A2C0(eax=table, edx=120, ebx=g)` and return its EAX.
pub fn r615et_539f30(
    a1_field4: u32,
    g_7c4bec: u32,
    g_7c4cf4: u32,
    call_51a2c0: impl FnOnce(u32, u32, u32) -> u32,
) -> u32 {
    let eax = if g_7c4bec == 1 {
        0x0085_3A30u32.wrapping_add(a1_field4 << 5)
    } else {
        0x0085_3A10
    };
    call_51a2c0(eax, 0x78, g_7c4cf4)
}

/// `sub_47A600` @ 0x0047A600 (76 B), EAX=a1, EDX=a2 (out ptr), ECX=a3.
///
/// The dumped body loads EAX=[ebp-4] (=saved a1), EDX=&local and leaves ECX=a3
/// untouched before calling `sub_4EE210` (Hex-Rays prints the first argument as
/// `a3` because ECX is the callee's third register).  After the call the three
/// locals hold v4=[ebp-0x18], v5=[ebp-0x14], v6=[ebp-0x10] and the body writes
/// `*a2 = (v6&0xff) | (v5&0xff)<<8 | (v4&0xff)<<16 | 0xFF000000`, returning a2.
/// `call_4ee210(eax, ecx)` returns `[v4, v5, v6]`.
pub fn r615et_47a600(
    a1: u32,
    a2_addr: u32,
    a3: u32,
    out_a2: &mut u32,
    call_4ee210: impl FnOnce(u32, u32) -> [u32; 3],
) -> u32 {
    let v = call_4ee210(a1, a3);
    *out_a2 = (v[2] & 0xff) | ((v[1] & 0xff) << 8) | ((v[0] & 0xff) << 16) | 0xFF00_0000;
    a2_addr
}

/// `sub_47FD20` @ 0x0047FD20 (76 B), EAX = a1.
///
/// `al = sub_47FC70(a1)` (its dumped body is `a1 >= 32 && a1 <= 255`).  When
/// false return 0.  When true return `a1 == 32 || (65..=90) || (97..=122)`.
pub fn r615et_47fd20(a1: i32, printable_47fc70: impl FnOnce(i32) -> bool) -> bool {
    if !printable_47fc70(a1) {
        return false;
    }
    a1 == 32 || (65..=90).contains(&a1) || (97..=122).contains(&a1)
}

/// `sub_489310` @ 0x00489310 (76 B), EAX=a1, EDX=a2, ECX=a3, EBX=a4.
///
/// Signed branch on ECX: non-negative → `sub_4891C0(eax=a1, edx=a2,
/// ecx=a3+0x23B, ebx=a4)` (0x23B = 571); negative → `sub_489130(eax=a1,
/// edx=a2, ecx=0x596648 ("-"), ebx=a4, stack 0)`.  Tail-call EAX is returned.
pub fn r615et_489310(
    a1: u32,
    a2: u32,
    a3: i32,
    a4: u32,
    call_4891c0: impl FnOnce(u32, u32, u32, u32) -> u32,
    call_489130: impl FnOnce(u32, u32, u32, u32, u32) -> u32,
) -> u32 {
    if a3 >= 0 {
        call_4891c0(a1, a2, a3.wrapping_add(0x23B) as u32, a4)
    } else {
        call_489130(a1, a2, 0x0059_6648, a4, 0)
    }
}

/// `sub_552AA0` @ 0x00552AA0 (76 B), EAX=a1, `__stdcall` four floats
/// (`[esp+4..0x10]` = a2,a3,a4,a5; `ret 0x10`).
///
/// The body stores dword[a1+0xD0]=a2, f32[a1+0xD4]=a2+a4 (x87 extended add,
/// one f32 store), dword[a1+0xD8]=a3, f32[a1+0xDC]=a3+a5, then calls
/// `sub_552550(eax=a1, edx=6, ebx=1)` and returns its EAX.
pub fn r615et_552aa0(
    a1: u32,
    a2: f32,
    a3: f32,
    a4: f32,
    a5: f32,
    slots_d0_to_dc: &mut [f32; 4],
    call_552550: impl FnOnce(u32, u32, u32) -> i32,
) -> i32 {
    slots_d0_to_dc[0] = a2;
    slots_d0_to_dc[1] = (f64::from(a2) + f64::from(a4)) as f32;
    slots_d0_to_dc[2] = a3;
    slots_d0_to_dc[3] = (f64::from(a3) + f64::from(a5)) as f32;
    call_552550(a1, 6, 1)
}

/// `sub_553C40` @ 0x00553C40 (76 B), no arguments.
///
/// `edx = dword_9E9510`; 0 returns the incoming EAX.  Otherwise
/// `ecx = dword[edx+0x18]`; if non-zero `dword[ecx+0x20] = 0`.  Then
/// `sub_5469D0` (its wrapper preserves ECX and EDX) and `edx = 0` (i).
/// The loop reloads `eax = dword_9E9510` and breaks when `i == dword[eax]`,
/// ECX == 0, or the saved ECX differs from the current `dword[eax+0x18]`.
/// Otherwise `sub_546790(eax=i)` is called and EDX (i) is unchanged by that
/// wrapper, so the slept argument is always 0; EAX=dword_9E9510 on return.
/// `max_sleeps` bounds the replay of the (potentially unbounded) retail spin.
pub fn r615et_553c40(
    g_9e9510: u32,
    entry_eax: u32,
    first_dword: u32,
    field_18_snapshot: u32,
    zero_field_18_plus_20: impl FnOnce(),
    call_5469d0: impl FnOnce(),
    mut read_field_18: impl FnMut() -> u32,
    mut sleep_546790: impl FnMut(u32) -> u32,
    max_sleeps: usize,
) -> u32 {
    if g_9e9510 == 0 {
        return entry_eax;
    }
    if field_18_snapshot != 0 {
        zero_field_18_plus_20();
    }
    call_5469d0();
    let i = 0u32;
    for _ in 0..max_sleeps {
        if i == first_dword || field_18_snapshot == 0 || field_18_snapshot != read_field_18() {
            return g_9e9510;
        }
        sleep_546790(i);
    }
    g_9e9510
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[test]
    fn r615et_dump_code_tables_match_14_bodies_and_22_direct_calls() {
        assert_eq!(R615ET_EAS.len(), 14);
        assert_eq!(R615ET_SIZES.len(), 14);
        assert_eq!(R615ET_CODE_SHA256.len(), 14);
        assert_eq!(R615ET_CODE_FNV64.len(), 14);
        assert_eq!(R615ET_CODE.len(), 14);
        assert_eq!(R615ET_DIRECT_CALLS.len(), 14);
        assert_eq!(R615ET_EAS[0], 0x004E_9E00);
        assert_eq!(R615ET_EAS[13], 0x0055_3C40);
        let mut total = 0usize;
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(R615ET_CODE[i].len(), R615ET_SIZES[i] as usize);
            assert_eq!(R615ET_CODE_SHA256[i].len(), 64);
            total += R615ET_CODE[i].len();
            for &(off, target) in R615ET_DIRECT_CALLS[i] {
                assert_eq!(
                    r615et_call_target(R615ET_CODE[i], R615ET_EAS[i], off as usize),
                    Some(target),
                    "EA {:#x} call at +{}",
                    R615ET_EAS[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(total, 1042);
        assert_eq!(calls, 22);
        assert_eq!(R615ET_SIZES.iter().filter(|s| **s == 72).count(), 1);
        assert_eq!(R615ET_SIZES.iter().filter(|s| **s == 73).count(), 2);
        assert_eq!(R615ET_SIZES.iter().filter(|s| **s == 74).count(), 6);
        assert_eq!(R615ET_SIZES.iter().filter(|s| **s == 76).count(), 5);
        assert_eq!(
            R615ET_CODE_SHA256[0],
            "82ecefbacb6be77ba4b3100160fca5a0abf3b5bf8e36a0cf37ba683bb8153d95"
        );
        assert_eq!(R615ET_CODE_FNV64[0], 0x26FE_BEAD_FEBC_B190);
        assert_eq!(
            R615ET_CODE_SHA256[13],
            "f9cfdb6aa32386efef4c17090e76289fc29964259e9f82c92bf6efad0b300356"
        );
        assert_eq!(R615ET_CODE_FNV64[13], 0x5434_B5AA_A163_2899);
        assert_eq!(
            R615ET_DIRECT_CALLS[0],
            &[
                (9, 0x0055_5510),
                (27, 0x0055_5510),
                (43, 0x0055_5510),
                (64, 0x0054_7C8C)
            ]
        );
        assert!(R615ET_DIRECT_CALLS[1].is_empty());
        assert!(R615ET_DIRECT_CALLS[3].is_empty());
        assert_eq!(
            R615ET_DIRECT_CALLS[2],
            &[(32, 0x004F_C9D0), (50, 0x0054_5E80), (64, 0x004C_62F0)]
        );
        assert_eq!(
            R615ET_DIRECT_CALLS[13],
            &[(39, 0x0054_69D0), (69, 0x0054_6790)]
        );
        // Dump-encoded immediates used by the per-function tests below.
        assert_eq!(&R615ET_CODE[0][59..64], &[0xBA, 0x3C, 0, 0, 0]);
        assert_eq!(&R615ET_CODE[0][48..53], &[0xB8, 0x7C, 0x17, 0x82, 0x00]);
        assert_eq!(
            &R615ET_CODE[1][18..24],
            &[0xDC, 0x0D, 0x9F, 0x11, 0x59, 0x00]
        );
        assert_eq!(&R615ET_CODE[4][27..33], &[0x89, 0x82, 0x8C, 0, 0, 0]);
        assert_eq!(&R615ET_CODE[4][33..37], &[0x83, 0x7D, 0xF0, 0xFF]);
        assert_eq!(&R615ET_CODE[5][13..17], &[0x66, 0x8B, 0x40, 0x1E]);
        assert_eq!(
            &R615ET_CODE[8][0x14..0x1A],
            &[0x8B, 0x1D, 0xF4, 0x4C, 0x7C, 0x00]
        );
        assert_eq!(
            &R615ET_CODE[9][0x0D..0x13],
            &[0x8B, 0x45, 0xFC, 0x8D, 0x55, 0xE8]
        );
        assert_eq!(&R615ET_CODE[11][0x12..0x16], &[0x83, 0x7D, 0xFC, 0x00]);
        assert_eq!(&R615ET_CODE[12][0x02..0x06], &[0xD9, 0x44, 0x24, 0x0C]);
    }

    #[test]
    fn r615et_dump_constants_and_globals_are_exact_in_7_dumps() {
        assert_eq!(R615ET_DUMPS.len(), 7);
        assert_eq!(R615ET_DUMPS[0], "pairfinal");
        assert_eq!(R615ET_DUMPS[6], "pause");
        assert_eq!(R615ET_DWORD_821570, [0; 7]);
        assert_eq!(R615ET_DWORD_826580, [0; 7]);
        assert_eq!(R615ET_DWORD_826584, [0; 7]);
        assert_eq!(R615ET_DWORD_7C4BE4, [0; 7]);
        assert_eq!(R615ET_DWORD_7C4BE8, [558, 0, 0, 668, 673, 0, 0]);
        assert_eq!(R615ET_DWORD_7C4BEC, [0; 7]);
        assert_eq!(R615ET_DWORD_7C4BF4, [0; 7]);
        assert_eq!(R615ET_DWORD_7C4CF4, [0; 7]);
        assert_eq!(R615ET_DWORD_7C4D24, [0; 7]);
        assert_eq!(R615ET_DWORD_72B420, [0; 7]);
        assert_eq!(R615ET_DWORD_72B448, [0; 7]);
        assert_eq!(R615ET_DWORD_828FDC, [0, 0, 0, 0, 0, 0, 1]);
        assert_eq!(R615ET_DWORD_7CBACC, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(
            R615ET_DWORD_661950_0,
            [0x65B030, 0x65B030, 0x65B030, 0x65B030, 0x65B030, 0, 0x65B030]
        );
        assert_eq!(R615ET_DWORD_661958_0, [0, 0, 0, 0, 0, 0, 0x65F1D0]);
        assert_eq!(
            R615ET_DWORD_661A88_0,
            [0x661D98, 0x661D98, 0x661D98, 0x661D98, 0x661D98, 0, 0x661D98]
        );
        assert_eq!(
            R615ET_DWORD_9E9510,
            [0x52EE0B0, 0x295E0B0, 0x2A0E0B0, 0x297E0B0, 0x295E0B0, 0x295E0B0, 0x28DE0B0]
        );
        assert_eq!(
            R615ET_9E9510_FIRST,
            [0xBA0, 0xB04, 0xB04, 0xB04, 0xB04, 0xACC, 0xAD4]
        );
        assert_eq!(R615ET_9E9510_FIELD18, [0; 7]);
        assert_eq!(R615ET_9E9510_FIELD20, [3; 7]);
        assert_eq!(
            R615ET_DWORD_5C4750,
            [0xB40CE0, 0x1F0CE0, 0x1F0CE0, 0x28F0CE0, 0x1F0CE0, 0xA80D20, 0x1F0CE0]
        );
        assert_eq!(R615ET_TABLE_7C3E88_16[0], 1);
        assert!(R615ET_TABLE_7C3E88_16[1..].iter().all(|v| *v == 0));
        assert_eq!(R615ET_TABLE_661A88_8[0], 0x0066_1D98);
        assert_eq!(R615ET_TABLE_661A88_8[7], 0x0066_6964);
        assert_eq!(R615ET_TABLE_853A10_16[1], 0xFFFF_FFC4);
        assert_eq!(R615ET_TABLE_853A10_16[5], 0x0000_0078);
        assert_eq!(R615ET_TABLE_853A10_16[9], 0xFFFF_FDE4);
        assert_eq!(R615ET_TABLE_853A30_16[1], 0xFFFF_FDE4);
        assert_eq!(R615ET_TABLE_853A30_16[8], 0);
        assert_eq!(R615ET_TABLE_853A30_16[15], 0x0000_0438);
        assert_eq!(R615ET_F64_59119F_BITS, [0x3F4F_FFFA_A19C_4774; 7]);
        let c = f64::from_bits(R615ET_F64_59119F_BITS[0]);
        assert!(c < 1.0f64 / 1024.0);
        assert!((1.0f64 / 1024.0 - c).abs() <= 2.6e-9);
        assert_eq!(R615ET_F32_5AA248_BITS, [0x3780_0000; 7]);
        assert_eq!(f32::from_bits(R615ET_F32_5AA248_BITS[0]), 2.0f32.powi(-16));
        assert!(R615ET_BYTES_82177C_60_ZERO);
        assert_eq!(&R615ET_PREFIX_59BAA6[..9], b"SaveData\\");
        assert_eq!(&R615ET_FMT_598DFD[..], b"%sghost.gst\0");
        assert_eq!(&R615ET_MINUS_596648[..], b"-\0");
        assert_eq!(R615ET_ZERO_REGION, 0x0082_177C);
        assert_eq!(R615ET_ZERO_REGION_END, 0x0082_17B8);
    }

    #[test]
    fn r615et_4e9e00_clears_three_globals_then_zeroes_60_bytes() {
        let seen = RefCell::new(Vec::<u32>::new());
        let (mut a, mut b, mut c) = (
            R615ET_DWORD_821570[0],
            R615ET_DWORD_826580[0],
            R615ET_DWORD_826584[0],
        );
        let ret = r615et_4e9e00(
            &mut a,
            &mut b,
            &mut c,
            |old| {
                seen.borrow_mut().push(old);
                0u32
            },
            |ptr, len| {
                assert_eq!((ptr, len), (R615ET_ZERO_REGION, R615ET_ZERO_REGION_LEN));
                ptr + len
            },
        );
        assert_eq!(*seen.borrow(), [0u32, 0, 0]);
        assert_eq!((a, b, c), (0, 0, 0));
        assert_eq!(ret, 0x0082_17B8);
        assert_eq!(ret, R615ET_ZERO_REGION_END);

        // Non-zero inputs: each old value is loaded into EAX before the clear
        // is stored, and the last call target receives (0x82177C, 0x3C).
        let seen2 = RefCell::new(Vec::<u32>::new());
        let (mut a, mut b, mut c) = (0x1111_1111u32, 0x2222_2222u32, 0x3333_3333u32);
        let ret = r615et_4e9e00(
            &mut a,
            &mut b,
            &mut c,
            |old| {
                seen2.borrow_mut().push(old);
                0u32
            },
            |p, n| p + n,
        );
        assert_eq!(*seen2.borrow(), [0x1111_1111, 0x2222_2222, 0x3333_3333]);
        assert_eq!((a, b, c), (0, 0, 0));
        assert_eq!(ret, 0x0082_17B8);
    }

    #[test]
    fn r615et_406d20_scales_i32_by_59119f_and_wraps_negatives() {
        let mut slot = f32::NAN;
        r615et_406d20(0, &mut slot);
        assert_eq!(slot.to_bits(), 0x0000_0000);
        r615et_406d20(1, &mut slot);
        assert_eq!(slot.to_bits(), 0x3A7F_FFD5);
        r615et_406d20(-1, &mut slot);
        assert_eq!(slot.to_bits(), 0x3F7F_C000);
        r615et_406d20(1024, &mut slot);
        assert_eq!(slot.to_bits(), 0x3F7F_FFD5);
        r615et_406d20(-1024, &mut slot);
        assert_eq!(slot.to_bits(), 0x362C_0000);
        r615et_406d20(-512, &mut slot);
        assert_eq!(slot.to_bits(), 0x3F00_0016);
        r615et_406d20(-1000, &mut slot);
        assert_eq!(slot.to_bits(), 0x3CC0_0540);
        r615et_406d20(123456789, &mut slot);
        assert_eq!(slot.to_bits(), 0x47EB_797B);
        r615et_406d20(-123456789, &mut slot);
        assert_eq!(slot.to_bits(), 0xC7EB_78FB);
        // Wrapping branch value: exact bits <= 0.5 ULP away from 1 - c.
        let c = f64::from_bits(R615ET_F64_59119F_BITS[0]);
        r615et_406d20(-1, &mut slot);
        assert!((f64::from(slot) - (1.0 - c)).abs() <= 5.0e-8);
        r615et_406d20(3, &mut slot);
        let want = (3.0f64 * c) as f32;
        assert_eq!(slot.to_bits(), want.to_bits());
        assert!((f64::from(slot) - 3.0 * c).abs() <= 3.0e-9);
    }

    #[test]
    fn r615et_4c6660_builds_savedata_ghost_path_only_when_gate_open() {
        let prefix = std::str::from_utf8(&R615ET_PREFIX_59BAA6[..9]).unwrap();
        assert_eq!(prefix, "SaveData\\");
        let mut got = None::<String>;
        let out = r615et_4c6660(
            R615ET_DWORD_7C4BE4[0],
            R615ET_DWORD_7C4BE8[0],
            prefix,
            |p| got = Some(p.to_owned()),
        );
        assert_eq!(out.as_deref(), Some("SaveData\\ghost.gst"));
        assert_eq!(got.as_deref(), Some("SaveData\\ghost.gst"));
        assert_eq!(out.as_deref().unwrap().len(), 18);
        for i in 0..7 {
            let called = Cell::new(false);
            let out = r615et_4c6660(
                R615ET_DWORD_7C4BE4[i],
                R615ET_DWORD_7C4BE8[i],
                prefix,
                |_| called.set(true),
            );
            let want = R615ET_DWORD_7C4BE4[i] == 0 && R615ET_DWORD_7C4BE8[i] != 0;
            assert_eq!(out.is_some(), want, "dump {i}");
            assert_eq!(called.get(), want, "dump {i}");
        }
        // Closed gates: dword_7C4BE4 != 0, or dword_7C4BE8 == 0.
        let mut called = false;
        assert_eq!(r615et_4c6660(1, 558, prefix, |_| called = true), None);
        assert_eq!(r615et_4c6660(0, 0, prefix, |_| called = true), None);
        assert!(!called);
    }

    #[test]
    fn r615et_477830_checks_low_byte_one_then_high_nibble_flag() {
        let t = R615ET_TABLE_7C3E88_16;
        assert_eq!(r615et_477830(1, &t), 0); // AL=1, index 0, table[0]=1 has bit 2 clear
        assert_eq!(r615et_477830(0x3000_0001, &t), 0);
        assert_eq!(r615et_477830(0x3000_0002, &t), 1);
        assert_eq!(r615et_477830(0, &t), 1);
        assert_eq!(r615et_477830(0x100, &t), 1);
        assert_eq!(r615et_477830(0xFFFF_FF01, &t), 0); // AL sign-extends to 1, index 15
        for a1 in [
            0u32,
            1,
            2,
            0x80,
            0xFF,
            0x100,
            0x0100_0001,
            0x1000_0001,
            0xFFFF_FFFF,
            0xFFFF_FF01,
            0x7FFF_FF01,
        ] {
            let want = if (a1 as u8 as i8) != 1 {
                1
            } else {
                u32::from(t[(a1 >> 28) as usize] & 4 != 0)
            };
            assert_eq!(r615et_477830(a1, &t), want, "{a1:#010x}");
        }
        let mut t2 = t;
        t2[3] = 4;
        assert_eq!(r615et_477830(0x3000_0001, &t2), 1);
        assert_eq!(r615et_477830(0x3000_0002, &t2), 1);
        assert_eq!(r615et_477830(0, &t2), 1);
    }

    #[test]
    fn r615et_489910_stores_node_and_field_then_calls_489b80() {
        let mut field = 0xDEAD_BEEFu32;
        let mut nodes = [0xAAAA_AAAAu32, 0xBBBB_BBBBu32, 0xCCCC_CCCCu32];
        let find_seen = Cell::new((0u32, 0i32));
        let call_seen = RefCell::new(Vec::<u32>::new());
        let ret = r615et_489910(
            0x1000,
            1,
            0x5A5A_5A5A,
            &mut field,
            |a, b| {
                find_seen.set((a, b));
                Some(1)
            },
            &mut nodes,
            |a| {
                call_seen.borrow_mut().push(a);
                77
            },
        );
        assert_eq!(ret, 77);
        assert_eq!(field, 1);
        assert_eq!(find_seen.get(), (0x1000, 1));
        assert_eq!(nodes, [0xAAAA_AAAA, 0x5A5A_5A5A, 0xCCCC_CCCC]);
        assert_eq!(*call_seen.borrow(), [0x1000]);

        // Negative a2: stored to +0x8C, no lookup/write, sub_489B80 still called.
        let mut field = 0xDEAD_BEEFu32;
        let mut nodes = [1u32; 3];
        let ret = r615et_489910(
            0x1000,
            -1,
            0x1234,
            &mut field,
            |_, _| panic!("sub_4884E0 must not run for a2=-1"),
            &mut nodes,
            |a| {
                assert_eq!(a, 0x1000);
                5
            },
        );
        assert_eq!((ret, field), (5, 0xFFFF_FFFF));
        assert_eq!(nodes, [1, 1, 1]);
        let mut field = 0;
        let ret = r615et_489910(
            0x2000,
            -2,
            0x1234,
            &mut field,
            |_, _| panic!("sub_4884E0 must not run for a2=-2"),
            &mut nodes,
            |_| 5,
        );
        assert_eq!((ret, field), (5, 0xFFFF_FFFE));
        // a2=-1 uses signed compare (`jle`), a2=0 is allowed through.
        let mut field = 0;
        let mut nodes = [9u32; 3];
        let ret = r615et_489910(
            0x3000,
            0,
            0x77,
            &mut field,
            |a, b| {
                assert_eq!((a, b), (0x3000, 0));
                Some(2)
            },
            &mut nodes,
            |_| 3,
        );
        assert_eq!((ret, field, nodes[2]), (3, 0, 0x77));
    }

    #[test]
    fn r615et_48f100_bit1_early_out_or_init_callback_and_4ebdd0() {
        // Bit 1 set => AX = -1, no callback, flags untouched.
        let mut flags = 0xFFFFu16;
        let called = Cell::new(false);
        let ret = r615et_48f100(
            0x4000_1234,
            &mut flags,
            0x1111,
            0x2222,
            || called.set(true),
            |_| panic!("4EBDD0 must not run when bit 1 is set"),
        );
        assert_eq!(ret, -1);
        assert_eq!(flags, 0xFFFF);
        assert!(!called.get());
        let mut flags = 2u16;
        assert_eq!(r615et_48f100(0x1234, &mut flags, 1, 1, || {}, |_| 0), -1);
        assert_eq!(flags, 2);

        // Bit 1 clear: callback (when [a1]!=0), |= 2, then 4EBDD0 when [a1+0x2C]!=0.
        let mut flags = 0u16;
        let cb = Cell::new(0u32);
        let ret = r615et_48f100(
            0x4000_1234,
            &mut flags,
            1,
            1,
            || cb.set(cb.get() + 1),
            |a| {
                assert_eq!(a, 0x4000_1234);
                0xABCD_1234
            },
        );
        assert_eq!(ret, 0x1234); // only AX of the callee EAX is returned
        assert_eq!(flags, 0x0002);
        assert_eq!(cb.get(), 1);

        // [a1]==0 skips the fn pointer; [a1+0x2C]==0 skips 4EBDD0 and returns AX=a1.
        let mut flags = 1u16;
        let cb = Cell::new(0u32);
        let ret = r615et_48f100(
            0x4000_8765,
            &mut flags,
            0,
            0,
            || cb.set(cb.get() + 1),
            |_| panic!("4EBDD0 must not run"),
        );
        assert_eq!(ret, 0x8765u16 as i16);
        assert_eq!(flags, 0x0003);
        assert_eq!(cb.get(), 0);

        // Another clear-bit-1-only value: flags=4 => |=2 -> 6.
        let mut flags = 4u16;
        let ret = r615et_48f100(0x4000_0007, &mut flags, 0, 0, || {}, |_| 0);
        assert_eq!((ret, flags), (7, 6));
    }

    #[test]
    fn r615et_49ce30_gates_on_two_globals_and_5c_field() {
        let mut hit = Cell::new(false);
        let ret = r615et_49ce30(
            0xDEAD_BEEF,
            0,
            0xAAAA,
            0xBBBB,
            0.5,
            |_| hit.set(true),
            |_, _, _| {
                hit.set(true);
                9
            },
        );
        assert_eq!(ret, 0xDEAD_BEEF);
        assert!(!hit.get());
        // obj non-zero, field 0 -> returns obj without calls.
        let ret = r615et_49ce30(
            0xDEAD,
            0x1000,
            0,
            0x3000,
            0.5,
            |_| hit.set(true),
            |_, _, _| {
                hit.set(true);
                9
            },
        );
        assert_eq!(ret, 0x1000);
        assert!(!hit.get());
        // obj and field non-zero, g_72B448 == 0 -> returns obj, no calls.
        let ret = r615et_49ce30(
            0xDEAD,
            0x1000,
            0x2000,
            0,
            0.5,
            |_| hit.set(true),
            |_, _, _| {
                hit.set(true);
                9
            },
        );
        assert_eq!(ret, 0x1000);
        assert!(!hit.get());

        // Full path: 4EF160(field), then 4ED8A0(field, g_72B448, a1) -> returned.
        let events = RefCell::new(Vec::<&'static str>::new());
        let ret = r615et_49ce30(
            0xDEAD,
            0x1000,
            0x2000,
            0x3000,
            1.25f32,
            |p| {
                assert_eq!(p, 0x2000);
                events.borrow_mut().push("4EF160");
            },
            |eax, edx, f| {
                assert_eq!((eax, edx), (0x2000, 0x3000));
                assert_eq!(f.to_bits(), 1.25f32.to_bits());
                events.borrow_mut().push("4ED8A0");
                0x1234
            },
        );
        assert_eq!(ret, 0x1234);
        assert_eq!(*events.borrow(), ["4EF160", "4ED8A0"]);
        // The float loaded with `fld dword [ebp+0x10]; fstp dword [esp]` keeps
        // every bit (checked on a non-round value).
        let odd = f32::from_bits(0x3F80_0001);
        let ret = r615et_49ce30(
            0xDEAD,
            0x1000,
            0x2000,
            0x3000,
            odd,
            |_| {},
            |_, _, f| {
                assert_eq!(f.to_bits(), 0x3F80_0001);
                1
            },
        );
        assert_eq!(ret, 1);
    }

    #[test]
    fn r615et_4d1b70_gates_on_register_chain_and_two_globals() {
        let table = R615ET_TABLE_661A88_8;
        // g_7c4bec == 1 -> 0 without any call.
        let hit = Cell::new(false);
        let ret = r615et_4d1b70(
            1,
            0,
            &table,
            |_, _| {
                hit.set(true);
                0
            },
            |_| {
                hit.set(true);
                1
            },
            0,
            1,
        );
        assert_eq!((ret, hit.get()), (0, false));

        // pairfinal-style chain: 43C610 -> table[0]=0x661D98 and 43DED0(0) -> 2.
        let seen = Cell::new((0u32, 0u32));
        let ret = r615et_4d1b70(
            0,
            R615ET_DWORD_7C4D24[0],
            &table,
            |eax, edx| {
                seen.set((eax, edx));
                0x0066_1D98
            },
            |eax| {
                assert_eq!(eax, 0);
                2
            },
            0,
            1,
        );
        assert_eq!(ret, 0);
        assert_eq!(seen.get(), (0, 0));

        // Full pass.
        assert_eq!(r615et_4d1b70(0, 0, &table, |_, _| table[0], |_| 1, 0, 1), 1);
        // Each later gate independently rejects.
        assert_eq!(r615et_4d1b70(0, 0, &table, |_, _| table[0], |_| 1, 1, 1), 0);
        assert_eq!(r615et_4d1b70(0, 0, &table, |_, _| table[0], |_| 1, 0, 0), 0);
        assert_eq!(r615et_4d1b70(0, 0, &table, |_, _| table[0], |_| 2, 0, 1), 0);
        // v0 != v2 -> 0 without calling 43DED0.
        assert_eq!(
            r615et_4d1b70(
                0,
                0,
                &table,
                |_, _| 0x1111_2222,
                |_| panic!("43DED0 must not run"),
                0,
                1
            ),
            0
        );
        // The later table index is EDX on return from 43C610 = g_7c4bec.
        assert_eq!(
            r615et_4d1b70(
                2,
                0,
                &table,
                |_, _| table[2],
                |eax| {
                    assert_eq!(eax, 0);
                    1
                },
                0,
                1
            ),
            1
        );
    }

    #[test]
    fn r615et_539f30_selects_table_by_7c4bec_and_calls_51a2c0() {
        let seen = Cell::new((0u32, 0u32, 0u32));
        let ret = r615et_539f30(
            0,
            R615ET_DWORD_7C4BEC[0],
            R615ET_DWORD_7C4CF4[0],
            |eax, edx, ebx| {
                seen.set((eax, edx, ebx));
                123
            },
        );
        assert_eq!(ret, 123);
        assert_eq!(seen.get(), (0x0085_3A10, 0x78, 0));
        let ret = r615et_539f30(2, 1, 0, |eax, edx, ebx| {
            seen.set((eax, edx, ebx));
            7
        });
        assert_eq!(ret, 7);
        assert_eq!(seen.get(), (0x0085_3A30 + 64, 0x78, 0));
        let ret = r615et_539f30(3, 1, 42, |eax, edx, ebx| {
            seen.set((eax, edx, ebx));
            0
        });
        assert_eq!(ret, 0);
        assert_eq!(seen.get(), (0x0085_3A30 + 96, 0x78, 42));
        // First 16 dwords of both dump tables (pairfinal; 6/7 identical).
        assert_eq!(R615ET_TABLE_853A10_16[1], 0xFFFF_FFC4);
        assert_eq!(R615ET_TABLE_853A10_16[5], 0x78);
        assert_eq!(R615ET_TABLE_853A30_16[1], 0xFFFF_FDE4);
        assert_eq!(R615ET_TABLE_853A30_16[9], 0x21C);
        assert_eq!(R615ET_TABLE_853A30_16[15], 0x438);
    }

    #[test]
    fn r615et_47a600_packs_bgr_locals_into_argb_msb_and_returns_a2() {
        let seen = Cell::new((0u32, 0u32));
        let mut out = 0u32;
        let ret = r615et_47a600(
            0x1111_2222,
            0x3333_4444,
            0x5555_6666,
            &mut out,
            |eax, ecx| {
                seen.set((eax, ecx));
                [0x1122_3344, 0x5566_7788, 0x99AA_BBCC]
            },
        );
        assert_eq!(seen.get(), (0x1111_2222, 0x5555_6666)); // EAX=a1, ECX=a3
        assert_eq!(out, 0xFF44_88CC);
        assert_eq!(ret, 0x3333_4444);
        let mut out = 0u32;
        let ret = r615et_47a600(0, 0xAAAA_0000, 7, &mut out, |eax, ecx| {
            assert_eq!((eax, ecx), (0, 7));
            [0xFFFF_FF01, 0xFFFF_FF02, 0xFFFF_FF03]
        });
        assert_eq!(out, 0xFF01_0203);
        assert_eq!(ret, 0xAAAA_0000);
        let mut out = 0u32;
        let ret = r615et_47a600(1, 2, 3, &mut out, |_, _| [0, 0, 0]);
        assert_eq!((out, ret), (0xFF00_0000, 2));
    }

    #[test]
    fn r615et_47fd20_gates_alnum_on_47fc70() {
        let printable = |x: i32| (32..=255).contains(&x);
        for x in -2..=260 {
            let want = (32..=255).contains(&x)
                && (x == 32 || (65..=90).contains(&x) || (97..=122).contains(&x));
            assert_eq!(r615et_47fd20(x, printable), want, "x={x}");
        }
        // Short-circuit: 47FC70 false -> false even for alnum; true -> ASCII-set test only.
        assert!(!r615et_47fd20(65, |_| false));
        assert!(!r615et_47fd20(300, |_| true));
        assert!(r615et_47fd20(32, |_| true));
        assert!(!r615et_47fd20(48, |_| true));
        assert!(!r615et_47fd20(64, |_| true));
        assert!(!r615et_47fd20(91, |_| true));
        assert!(!r615et_47fd20(96, |_| true));
        assert!(!r615et_47fd20(123, |_| true));
        // The helper's dumped bounds: 0x20 ..= 0xFF.
        let helper = |x: i32| x >= 0x20 && x <= 0xFF;
        assert_eq!(helper(31), false);
        assert_eq!(helper(32), true);
        assert_eq!(helper(255), true);
        assert_eq!(helper(256), false);
    }

    #[test]
    fn r615et_489310_branches_on_sign_to_4891c0_or_489130() {
        let seen = Cell::new((0u32, 0u32, 0u32, 0u32));
        let ret = r615et_489310(
            0x11,
            0x22,
            0,
            0x44,
            |eax, edx, ecx, ebx| {
                seen.set((eax, edx, ecx, ebx));
                77
            },
            |_, _, _, _, _| panic!("489130 must not run for a3>=0"),
        );
        assert_eq!(ret, 77);
        assert_eq!(seen.get(), (0x11, 0x22, 571, 0x44));
        assert_eq!(571, 0x23B);

        let seen5 = Cell::new((0u32, 0u32, 0u32, 0u32, 0xFFFF_FFFFu32));
        let ret = r615et_489310(
            0x11,
            0x22,
            -1,
            0x44,
            |_, _, _, _| panic!("4891C0 must not run for a3<0"),
            |eax, edx, ecx, ebx, stk| {
                seen5.set((eax, edx, ecx, ebx, stk));
                55
            },
        );
        assert_eq!(ret, 55);
        assert_eq!(seen5.get(), (0x11, 0x22, 0x0059_6648, 0x44, 0));
        assert_eq!(&R615ET_MINUS_596648, b"-\0");

        // a3+0x23B wraps like `add ecx,0x23b`.
        let ret = r615et_489310(
            1,
            2,
            i32::MAX,
            4,
            |eax, edx, ecx, ebx| {
                assert_eq!((eax, edx, ebx), (1, 2, 4));
                assert_eq!(ecx, (i32::MAX as u32).wrapping_add(571));
                9
            },
            |_, _, _, _, _| panic!("no"),
        );
        assert_eq!(ret, 9);
    }

    #[test]
    fn r615et_552aa0_stores_rect_bounds_and_calls_552550() {
        let mut slots = [f32::NAN; 4];
        let seen = Cell::new((0u32, 0u32, 0u32));
        let ret = r615et_552aa0(
            0x1000,
            1.5,
            -2.25,
            0.25,
            4.0,
            &mut slots,
            |eax, edx, ebx| {
                seen.set((eax, edx, ebx));
                9
            },
        );
        assert_eq!(ret, 9);
        assert_eq!(seen.get(), (0x1000, 6, 1));
        assert_eq!(slots, [1.5, 1.75, -2.25, 1.75]);
        assert_eq!(slots[0].to_bits(), 1.5f32.to_bits());
        assert_eq!(slots[2].to_bits(), (-2.25f32).to_bits());

        let ret = r615et_552aa0(0x1000, 0.1, 0.2, 0.3, 0.4, &mut slots, |_, _, _| 0);
        assert_eq!(ret, 0);
        assert_eq!(slots[0].to_bits(), 0.1f32.to_bits());
        assert_eq!(slots[2].to_bits(), 0.2f32.to_bits());
        // x87 adds in extended precision and rounds once on fstp dword: <= 0.5 ULP
        // of f32 at these magnitudes (also well inside 1e-7 of the real sum).
        let exact_sum = f64::from(0.1f32) + f64::from(0.3f32);
        assert_eq!(slots[1], exact_sum as f32);
        assert!((f64::from(slots[1]) - exact_sum).abs() <= 1e-7);
        assert!((f64::from(slots[1]) - 0.4f64).abs() <= 1e-7);
        let exact_sum2 = f64::from(0.2f32) + f64::from(0.4f32);
        assert_eq!(slots[3], exact_sum2 as f32);
        assert!((f64::from(slots[3]) - exact_sum2).abs() <= 1e-7);
    }

    #[test]
    fn r615et_553c40_clears_field20_then_spins_until_field18_changes() {
        for i in 0..7 {
            let g = R615ET_DWORD_9E9510[i];
            assert_ne!(g, 0);
            let hits = Cell::new(0u32);
            let ret = r615et_553c40(
                g,
                0xDEAD,
                R615ET_9E9510_FIRST[i],
                0,
                || panic!("field_18=0 so the +0x20 clear must be skipped"),
                || hits.set(hits.get() + 1),
                || panic!("field_18=0 breaks before reading"),
                |_| panic!("field_18=0 never sleeps"),
                8,
            );
            assert_eq!(ret, g);
            assert_eq!(hits.get(), 1); // only sub_5469D0
        }
        assert_eq!(R615ET_9E9510_FIELD18, [0; 7]);

        // g==0: return the incoming EAX, call nothing.
        let any = Cell::new(false);
        let ret = r615et_553c40(
            0,
            0x1234,
            0,
            0,
            || any.set(true),
            || any.set(true),
            || {
                any.set(true);
                0
            },
            |_| {
                any.set(true);
                0
            },
            8,
        );
        assert_eq!(ret, 0x1234);
        assert!(!any.get());

        // Non-zero field_18: clear [ecx+0x20], then spin while the snapshot
        // matches current [ptr+0x18].  EDX (i) is preserved by sub_546790.
        let seq = RefCell::new(vec![0x2000u32, 0x2000, 0x2001]);
        let sleeps = RefCell::new(Vec::<u32>::new());
        let cleared = Cell::new(0u32);
        let ret = r615et_553c40(
            0x5000,
            0,
            0xBA0,
            0x2000,
            || cleared.set(1),
            || {},
            || seq.borrow_mut().remove(0),
            |i| {
                sleeps.borrow_mut().push(i);
                0
            },
            8,
        );
        assert_eq!(ret, 0x5000);
        assert_eq!(cleared.get(), 1);
        assert_eq!(*sleeps.borrow(), [0, 0]);

        // first_dword == 0 breaks before the field_18 comparison.
        let ret = r615et_553c40(
            0x5000,
            0,
            0,
            0x2000,
            || {},
            || {},
            || panic!("must not read when i == [ptr]"),
            |_| panic!("no sleep"),
            8,
        );
        assert_eq!(ret, 0x5000);

        // max_sleeps bounds the replay of a retail spin that never observes a change.
        let sleeps = Cell::new(0u32);
        let ret = r615et_553c40(
            0x5000,
            0,
            0xBA0,
            0x2000,
            || {},
            || {},
            || 0x2000,
            |i| {
                assert_eq!(i, 0);
                sleeps.set(sleeps.get() + 1);
                0
            },
            5,
        );
        assert_eq!(ret, 0x5000);
        assert_eq!(sleeps.get(), 5);
    }
}
