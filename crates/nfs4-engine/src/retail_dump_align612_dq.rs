//! Round 612 Batch DQ -- dump-numeric alignment of 28 tiny functions (40..42 B).
//!
//! Code bytes, direct call targets, strings and observed globals come from the
//! seven sparse read-only dumps (`pairfinal`, `gstatecheck`, `gstatecheck2`,
//! `inputlive`, `inputlive2`, `dialog`, `pause`) via
//! `tools/research/dump_align_kit.py` (ranges-mapped reads; never VA-indexed).
//! No reference image or perceptual metric is used.
//!
//! | EA | size | function | dump-disassembly semantics |
//! |---|---|---|---|
//! | 0x00416520 | 40 | `sub_416520` | returns a2; both post-increments are on dead stack copies (same 40-byte body as round611) |
//! | 0x00452080 | 40 | `sub_452080` | if dword_67EC10 - 1 >= a1 (signed): dword_67EB44[a1], else 0 |
//! | 0x004B6FE0 | 40 | `sub_4B6FE0` | sprintf_(&unk_741A60, "go%02d", a1); returns &unk_741A60 |
//! | 0x0055DEB0 | 40 | `sub_55DEB0` | v3=55E220(); v4=55CFE0(6, hi(v3), lo(v3), a2); 55D110(v4, a1); 55D0D0(ecx) |
//! | 0x0055DEE0 | 40 | `sub_55DEE0` | v3=55E220(); v4=55CFE0(7, hi(v3), lo(v3), a2); 55D110(v4, a1); 55D0D0(ecx) |
//! | 0x0055EFB0 | 40 | `sub_55EFB0` | if dword_9EEB74 != 0: 58A50E(dword_9EEB74,0,0); dword_5C799C=0x5AA998 |
//! | 0x00560320 | 40 | `sub_560320` | 5C39D0=a1; 5C39D8=5C39C8+a1; 5C39D4=a2; 5C39DC=5C39CC+a2; returns old 5C39CC |
//! | 0x0056F9F0 | 40 | `sub_56F9F0` | if a1==0 or [a1+0x28]==0: 0; v3=[a1+0x34]; if v3!=0: 56F830(a1,a2,v3,a3) else 56F680(a1,a2,a3) |
//! | 0x00408350 | 41 | `sub_408350` | ptr=[a1+0x774]; if byte[ptr]==3: 407C60(a1) else ptr |
//! | 0x00461320 | 41 | `sub_461320` | 509BE0(a1, a2, a3, f32[a1+0x33C], &unk_8AA36C) |
//! | 0x00475AF0 | 41 | `sub_475AF0` | v=475A70(); if v!=0: dword[v+0x380]=a1, returns a1; else 0 |
//! | 0x00475B20 | 41 | `sub_475B20` | v=475A70(); if v!=0: byte[v+0x3B9]=a1, returns v with AL=a1; else 0 |
//! | 0x00475B50 | 41 | `sub_475B50` | v=475A70(); if v!=0: dword[v+0x378]=a1, returns a1; else 0 |
//! | 0x00475F10 | 41 | `sub_475F10` | if dword_7C4CE0 >= 1: 4764E0(eax=0x5B3240, ebx=a1); else returns a1 |
//! | 0x00480100 | 41 | `sub_480100` | dword_726C28[a1] = (a2 == 0); returns that BOOL |
//! | 0x004B6FB0 | 41 | `sub_4B6FB0` | sprintf_(a1, "%sgengo.viv", 4FC9D0(eax=0xB)) |
//! | 0x004B7010 | 41 | `sub_4B7010` | sprintf_(a1, "%strkgo.viv", 4FC9D0(eax=0xD)) |
//! | 0x00522A70 | 41 | `sub_522A70` | 509BE0(a1, a2, a3, f32[a1+0x1F0], &unk_8AA360) |
//! | 0x0053CA20 | 41 | `sub_53CA20` | 4E52A0(eax=0x8AF2D0, edx=a1, ecx=a2); then 4E52A0(eax=0x8AF090, edx=a1, ecx=leftover) |
//! | 0x00545950 | 41 | `sub_545950` | if word[a1-0x0E] & 0x100: 5455F0(word) + leftover EDX + dword[a1-0x0C]; else 0 |
//! | 0x005601C0 | 41 | `sub_5601C0` | v=55DF40(a1,0); if v==0: 0; 55DC50(v); return 55DB00(EDX, a2) |
//! | 0x0056631C | 41 | `sub_56631C` | if byte_9EF370==0: -10; hi32(57C5F0(a1,a2)) -> index; dword_A11230[index]=0; return 0 |
//! | 0x00566640 | 41 | `sub_566640` | if byte_9EF370==0: -10; v=549CC4(a1); if v==0: -8; 52D9A0(dword[v+4]); return 0 |
//! | 0x00568110 | 41 | `sub_568110` | sums interleaved f32 pairs a2[2i]+a2[2i+1] into consecutive f32; returns a3+4*a1 |
//! | 0x0056ADE0 | 41 | `sub_56ADE0` | if dword_5C6CF8!=0: 545B30(old); dword_5C6CF8=0; returns that EAX, else incoming EAX |
//! | 0x0057CB00 | 41 | `sub_57CB00` | if byte_9E6DC0[16*a1+5]==3: call [0x9E6DB0](a1,a3) else 586AB0(a2); returns 0 |
//! | 0x004528C0 | 42 | `sub_4528C0` | dword_676170=1; dword_676174=a1; dword_676178=a2; returns a2 |
//! | 0x00453550 | 42 | `sub_453550` | v=4534F0(a1); word=(i16 at 0x5B0798+2v); returns 530080(sign-extended word) (64-bit) |

#![allow(dead_code)]

/// Dump order used by every `R612DQ_*` per-dump array.
pub const R612DQ_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// Entry EA, body size, SHA-256 and FNV-1a of the dumped code (identical 7/7).
pub const R612DQ_EAS: [u32; 28] = [
    0x00416520, 0x00452080, 0x004B6FE0, 0x0055DEB0, 0x0055DEE0, 0x0055EFB0, 0x00560320, 0x0056F9F0,
    0x00408350, 0x00461320, 0x00475AF0, 0x00475B20, 0x00475B50, 0x00475F10, 0x00480100, 0x004B6FB0,
    0x004B7010, 0x00522A70, 0x0053CA20, 0x00545950, 0x005601C0, 0x0056631C, 0x00566640, 0x00568110,
    0x0056ADE0, 0x0057CB00, 0x004528C0, 0x00453550,
];

pub const R612DQ_SIZES: [u16; 28] = [
    40, 40, 40, 40, 40, 40, 40, 40, 41, 41, 41, 41, 41, 41, 41, 41, 41, 41, 41, 41, 41, 41, 41, 41,
    41, 41, 42, 42,
];

pub const R612DQ_CODE_SHA256: [&str; 28] = [
    "07c4a654ab3ae6f85cac6749c09da3ccfa3bea5a5abc694189168fbd77d984a8",
    "e5f2cf96b94041df7797c12daaa0049fda7ae552f9bed39c148630221fc01bf1",
    "7f6017bc0abfcad163706ed589e89f6f75333bf972e3936085fb93ec58457aba",
    "bfb34f2fee4cf9ef3efb3c00ff444c945f3e05055b8524f8a33fdba88bb98bfc",
    "61798353be4bec84d4a54cabd76d00168383617a633197826aca084f125cc587",
    "4a894e8bf1590c7c88f4641260a35fb6cd3a8cb57ade2c53bd79468e41bc6a3a",
    "33d5b54798b7253f7724a92cc560b439cc23c5313b73f012db653739dde01ec0",
    "c31428e34d3409d0910e074b827563bb61d1846844de06c307ff2bad9c8b4fa7",
    "f2aed666436e9cd8a9008ca6540bb521f606b530551ee07bf4baf9b8584e70b8",
    "8466cb9a45d701b25a21503d3c70421b690a6b2ee57d22e1e3fb44feb1fc9daa",
    "0d029ad3f9d87cf26c4985b8e0fe800ff6ac42f277913e7f416fa788faa092c3",
    "a909e08737d38ed59ec0fed05aa9be34e8ac16127aebe8107d8290e3f233ef92",
    "7653e31ff7e805cc0d8db295b132d773a273398a317f2c749e4009738ebf5012",
    "0391b1b2dbccf9cac07ca2c4ec96db2a6bca9110225d0c7195931cca4bf162ce",
    "2bd200c6ab36db4efbac75dcff27c91058cdb4be24e85ae1c5869fb0fdffe9e6",
    "42829bde00c00e7e30e8a0ce1672368e781d164de9fb42c075afd3d844fad67f",
    "05bc038b20c813d08d026c1c4a4613cf798c983a82691ac9e7505227367626ab",
    "6ec79f9367643f406e20249fdfd4b758edfd8f5357d3981294682463541aebb8",
    "2cd07f868a69ee958a5ecf7da17ec19215555c91c04980cd6c7fdac639524f4a",
    "a56ae679d4e322cb14cd953d0ba7dd92b5e518d34a1ab2bf2a4c81cce0c1a4ab",
    "55d0abedfbc1b11c40c14555ae6fa55ebf207fb2c949ace7e6dfafd9f73f9478",
    "20ef38ef16b7d623cea9684d2dffce96f08bae27abb513935f3a388688b34d6e",
    "89443725bb6c5de205f3a27054bc77e52435216d14796140dc54b205651f2cc2",
    "f75e21049853689a275235ecd5fa18f79585e885e883b732185a7fdc3b0f4232",
    "557f0b3c73264b9863c32747186af40ab5328ee29c5a601ccfecd3788cb0f914",
    "87662cf0a2b7edecec592079e4e79fa3ed7652168007b7c16f99f514587e040e",
    "df560ab32f6a722f2f4b0d8ba3a38a9e9c007c3a50f75075d0d3149376057de6",
    "c16f33bb6604f9242a786814cc8f1562241135f0b182bf8c047e530028ad6919",
];

pub const R612DQ_CODE_FNV64: [u64; 28] = [
    0xE32A0C78C0566F16,
    0xD17741121C96D847,
    0x89BA88C549B6D209,
    0xB5C9CF01B1DDAD15,
    0x69581CFAB0CA5D85,
    0x5C6D5BAAC2CBA086,
    0xE0565ECA09D8F8EF,
    0x2B6D93D6FC98D4AF,
    0xEBD06F13BF13A4D7,
    0xEE522CDB0A7F979E,
    0x4AEC7E10A9AB7C64,
    0x2D3B2B817724666F,
    0x602BE4FC4811AFCC,
    0x662AAAF6A097AB64,
    0x8AB35EC6657913AB,
    0x7A283B0176A6B271,
    0x1A1E92EE0C7472F1,
    0x862065AF8367A71A,
    0x71ADFB29DA7EFBE3,
    0x500521C95D7E58E3,
    0x2760D2CB11EC2FE4,
    0x6CE65E688930B85A,
    0xF8674D310A329F76,
    0x8E6DD4015DF3673F,
    0xB2A2AE0AF38C2259,
    0x74E16477B5814279,
    0xBAA839A3ED4141E3,
    0x79BD9F6A4C2458EB,
];

/// Dumped code bytes at each EA (`pairfinal`; identical in all 7 dumps).
pub const R612DQ_CODE: [&[u8]; 28] = [
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x8B, 0x45, 0xF0,
        0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0xA1, 0x10, 0xEC, 0x67, 0x00, 0x48,
        0x3B, 0x45, 0xFC, 0x7D, 0x06, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3, 0x8B, 0x45, 0xFC, 0x8B,
        0x04, 0x85, 0x44, 0xEB, 0x67, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x50, 0x68, 0x7A,
        0x89, 0x59, 0x00, 0x68, 0x60, 0x1A, 0x74, 0x00, 0xE8, 0x84, 0xEE, 0x08, 0x00, 0x83, 0xC4,
        0x0C, 0xB8, 0x60, 0x1A, 0x74, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x51, 0x56, 0x89, 0xC6, 0xE8, 0x67, 0x03, 0x00, 0x00, 0x89, 0xC1, 0xB8, 0x06, 0x00, 0x00,
        0x00, 0xE8, 0x1B, 0xF1, 0xFF, 0xFF, 0x89, 0xF2, 0x89, 0xC1, 0xE8, 0x42, 0xF2, 0xFF, 0xFF,
        0x89, 0xC8, 0xE8, 0xFB, 0xF1, 0xFF, 0xFF, 0x5E, 0x59, 0xC3,
    ],
    &[
        0x51, 0x56, 0x89, 0xC6, 0xE8, 0x37, 0x03, 0x00, 0x00, 0x89, 0xC1, 0xB8, 0x07, 0x00, 0x00,
        0x00, 0xE8, 0xEB, 0xF0, 0xFF, 0xFF, 0x89, 0xF2, 0x89, 0xC1, 0xE8, 0x12, 0xF2, 0xFF, 0xFF,
        0x89, 0xC8, 0xE8, 0xCB, 0xF1, 0xFF, 0xFF, 0x5E, 0x59, 0xC3,
    ],
    &[
        0x52, 0x8B, 0x15, 0x74, 0xEB, 0x9E, 0x00, 0x85, 0xD2, 0x75, 0x02, 0x5A, 0xC3, 0x51, 0x53,
        0x6A, 0x00, 0x6A, 0x00, 0x52, 0xBB, 0x98, 0xA9, 0x5A, 0x00, 0xE8, 0x40, 0xB5, 0x02, 0x00,
        0x89, 0x1D, 0x9C, 0x79, 0x5C, 0x00, 0x5B, 0x59, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x8B, 0x0D, 0xC8, 0x39, 0x5C, 0x00, 0xA3, 0xD0, 0x39, 0x5C, 0x00, 0x01, 0xC8, 0xA3,
        0xD8, 0x39, 0x5C, 0x00, 0xA1, 0xCC, 0x39, 0x5C, 0x00, 0x89, 0x15, 0xD4, 0x39, 0x5C, 0x00,
        0x01, 0xC2, 0x89, 0x15, 0xDC, 0x39, 0x5C, 0x00, 0x59, 0xC3,
    ],
    &[
        0x56, 0x85, 0xC0, 0x74, 0x14, 0x83, 0x78, 0x28, 0x00, 0x74, 0x0E, 0x8B, 0x70, 0x34, 0x85,
        0xF6, 0x75, 0x0B, 0xE8, 0x79, 0xFC, 0xFF, 0xFF, 0x5E, 0xC3, 0x31, 0xC0, 0x5E, 0xC3, 0x51,
        0x89, 0xF1, 0xE8, 0x1B, 0xFE, 0xFF, 0xFF, 0x59, 0x5E, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x8B, 0x80, 0x74,
        0x07, 0x00, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x80, 0x38, 0x03, 0x75, 0x08, 0x8B,
        0x45, 0xF8, 0xE8, 0xEB, 0xF8, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B, 0x45, 0xF8,
        0x68, 0x6C, 0xA3, 0x8A, 0x00, 0x8B, 0x55, 0xFC, 0xFF, 0xB0, 0x3C, 0x03, 0x00, 0x00, 0x8B,
        0x45, 0xF8, 0xE8, 0x9B, 0x88, 0x0A, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xE8, 0x71, 0xFF, 0xFF, 0xFF,
        0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x74, 0x0C, 0x8B, 0x45, 0xF8, 0x8B, 0x55, 0xFC,
        0x89, 0x82, 0x80, 0x03, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xE8, 0x41, 0xFF, 0xFF, 0xFF,
        0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x74, 0x0C, 0x8A, 0x45, 0xF8, 0x8B, 0x55, 0xFC,
        0x88, 0x82, 0xB9, 0x03, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xE8, 0x11, 0xFF, 0xFF, 0xFF,
        0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x74, 0x0C, 0x8B, 0x45, 0xF8, 0x8B, 0x55, 0xFC,
        0x89, 0x82, 0x78, 0x03, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x15, 0xE0, 0x4C,
        0x7C, 0x00, 0x83, 0xFA, 0x01, 0x7C, 0x0D, 0x8B, 0x5D, 0xFC, 0xB8, 0x40, 0x32, 0x5B, 0x00,
        0xE8, 0xAD, 0x05, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x83, 0x7D, 0xFC,
        0x00, 0x75, 0x07, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x02, 0x31, 0xC0, 0x8B, 0x55, 0xF8,
        0x89, 0x04, 0x95, 0x28, 0x6C, 0x72, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0xB8, 0x0B, 0x00, 0x00, 0x00, 0xE8,
        0x0D, 0x5A, 0x04, 0x00, 0x50, 0x68, 0x6E, 0x89, 0x59, 0x00, 0x8B, 0x45, 0xFC, 0x50, 0xE8,
        0xAE, 0xEE, 0x08, 0x00, 0x83, 0xC4, 0x0C, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0xB8, 0x0D, 0x00, 0x00, 0x00, 0xE8,
        0xAD, 0x59, 0x04, 0x00, 0x50, 0x68, 0x81, 0x89, 0x59, 0x00, 0x8B, 0x45, 0xFC, 0x50, 0xE8,
        0x4E, 0xEE, 0x08, 0x00, 0x83, 0xC4, 0x0C, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B, 0x45, 0xF8,
        0x68, 0x60, 0xA3, 0x8A, 0x00, 0x8B, 0x55, 0xFC, 0xFF, 0xB0, 0xF0, 0x01, 0x00, 0x00, 0x8B,
        0x45, 0xF8, 0xE8, 0x4B, 0x71, 0xFE, 0xFF, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x55, 0xFC, 0xB8, 0xD0,
        0xF2, 0x8A, 0x00, 0xE8, 0x69, 0x88, 0xFA, 0xFF, 0x8B, 0x55, 0xFC, 0xB8, 0x90, 0xF0, 0x8A,
        0x00, 0xE8, 0x5C, 0x88, 0xFA, 0xFF, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x89, 0xC2, 0x8D, 0x5A, 0xF0, 0x31, 0xC9, 0x66, 0x8B, 0x4B, 0x02, 0x31,
        0xC0, 0xF6, 0xC5, 0x01, 0x75, 0x04, 0x5A, 0x59, 0x5B, 0xC3, 0x89, 0xC8, 0xE8, 0x80, 0xFC,
        0xFF, 0xFF, 0x03, 0x53, 0x04, 0x01, 0xD0, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x31, 0xDB, 0xE8, 0x77, 0xDD, 0xFF, 0xFF, 0x31, 0xC9, 0x89, 0xC2, 0x85, 0xC0,
        0x75, 0x05, 0x89, 0xC8, 0x59, 0x5B, 0xC3, 0xE8, 0x75, 0xDA, 0xFF, 0xFF, 0x89, 0xD0, 0xE8,
        0x1E, 0xD9, 0xFF, 0xFF, 0x89, 0xC1, 0x89, 0xC8, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x89, 0xC2, 0x80, 0x3D, 0x70, 0xF3, 0x9E, 0x00, 0x00, 0x75, 0x07, 0xB8, 0xF6, 0xFF,
        0xFF, 0xFF, 0x5A, 0xC3, 0x51, 0x89, 0xD0, 0xE8, 0xB9, 0x62, 0x01, 0x00, 0x31, 0xC9, 0x31,
        0xC0, 0x89, 0x0C, 0x95, 0x30, 0x12, 0xA1, 0x00, 0x59, 0x5A, 0xC3,
    ],
    &[
        0x80, 0x3D, 0x70, 0xF3, 0x9E, 0x00, 0x00, 0x75, 0x06, 0xB8, 0xF6, 0xFF, 0xFF, 0xFF, 0xC3,
        0xE8, 0x70, 0x36, 0xFE, 0xFF, 0x85, 0xC0, 0x75, 0x06, 0xB8, 0xF8, 0xFF, 0xFF, 0xFF, 0xC3,
        0x8B, 0x40, 0x04, 0xE8, 0x3A, 0x73, 0xFC, 0xFF, 0x31, 0xC0, 0xC3,
    ],
    &[
        0x8B, 0x54, 0x24, 0x08, 0x8B, 0x44, 0x24, 0x0C, 0x8B, 0x4C, 0x24, 0x04, 0xC1, 0xE1, 0x02,
        0x01, 0xC1, 0x39, 0xC8, 0x73, 0x13, 0xD9, 0x02, 0x83, 0xC0, 0x04, 0xD8, 0x42, 0x04, 0x83,
        0xC2, 0x08, 0xD9, 0x58, 0xFC, 0x39, 0xC8, 0x72, 0xEE, 0x90, 0xC3,
    ],
    &[
        0x51, 0x52, 0x8B, 0x15, 0xF8, 0x6C, 0x5C, 0x00, 0x85, 0xD2, 0x75, 0x0B, 0x31, 0xC9, 0x89,
        0x0D, 0xF8, 0x6C, 0x5C, 0x00, 0x5A, 0x59, 0xC3, 0x89, 0xD0, 0xE8, 0x32, 0xAD, 0xFD, 0xFF,
        0x31, 0xC9, 0x89, 0x0D, 0xF8, 0x6C, 0x5C, 0x00, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x51, 0x89, 0xDA, 0x89, 0xC1, 0xC1, 0xE1, 0x04, 0x81, 0xC1, 0xC0, 0x6D, 0x9E, 0x00, 0x80,
        0x79, 0x05, 0x03, 0x75, 0x0C, 0x52, 0x50, 0xFF, 0x15, 0xB0, 0x6D, 0x9E, 0x00, 0x31, 0xC0,
        0x59, 0xC3, 0xE8, 0x8B, 0x9F, 0x00, 0x00, 0x31, 0xC0, 0x59, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0xC7, 0x05, 0x70,
        0x61, 0x67, 0x00, 0x01, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0xA3, 0x74, 0x61, 0x67, 0x00,
        0x8B, 0x45, 0xFC, 0xA3, 0x78, 0x61, 0x67, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xE8, 0x8F, 0xFF,
        0xFF, 0xFF, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x04, 0x45, 0x96, 0x07, 0x5B, 0x00,
        0xC1, 0xF8, 0x10, 0xE8, 0x0A, 0xCB, 0x0D, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
];

/// Direct `call rel32` instructions as `(offset-in-body, target)`.
pub const R612DQ_CALLS: [&[(u8, u32)]; 28] = [
    &[],
    &[],
    &[(23, 0x545E80)],
    &[
        (4, 0x55E220),
        (16, 0x55CFE0),
        (25, 0x55D110),
        (32, 0x55D0D0),
    ],
    &[
        (4, 0x55E220),
        (16, 0x55CFE0),
        (25, 0x55D110),
        (32, 0x55D0D0),
    ],
    &[(25, 0x58A50E)],
    &[],
    &[(18, 0x56F680), (32, 0x56F830)],
    &[(32, 0x407C60)],
    &[(32, 0x509BE0)],
    &[(10, 0x475A70)],
    &[(10, 0x475A70)],
    &[(10, 0x475A70)],
    &[(30, 0x4764E0)],
    &[],
    &[(14, 0x4FC9D0), (29, 0x545E80)],
    &[(14, 0x4FC9D0), (29, 0x545E80)],
    &[(32, 0x509BE0)],
    &[(18, 0x4E52A0), (31, 0x4E52A0)],
    &[(27, 0x5455F0)],
    &[(4, 0x55DF40), (22, 0x55DC50), (29, 0x55DB00)],
    &[(22, 0x57C5F0)],
    &[(15, 0x549CC4), (33, 0x52D9A0)],
    &[],
    &[(25, 0x545B30)],
    &[(32, 0x586AB0)],
    &[],
    &[(12, 0x4534F0), (33, 0x530080)],
];

// ---------------------------------------------------------------------------
// Dump-observed globals and tables (7 values in R612DQ_DUMPS order).
// ---------------------------------------------------------------------------

pub const R612DQ_67EC10: [i32; 7] = [12, 12, 12, 12, 12, 12, 12];
pub const R612DQ_67EB44: [[u32; 12]; 7] = [
    [
        0x1C18C0, 0x1C18C9, 0x1C18D6, 0x1C18DC, 0x1C18E6, 0x1C18F2, 0x1C18FB, 0x1C1903, 0x1C1908,
        0x1C1911, 0x1C191C, 0x1C1925,
    ],
    [
        0x1E1668, 0x1E1671, 0x1E167E, 0x1E1684, 0x1E168E, 0x1E169A, 0x1E16A3, 0x1E16AB, 0x1E16B0,
        0x1E16B9, 0x1E16C4, 0x1E16CD,
    ],
    [
        0x1E1668, 0x1E1671, 0x1E167E, 0x1E1684, 0x1E168E, 0x1E169A, 0x1E16A3, 0x1E16AB, 0x1E16B0,
        0x1E16B9, 0x1E16C4, 0x1E16CD,
    ],
    [
        0x1F1650, 0x1F1659, 0x1F1666, 0x1F166C, 0x1F1676, 0x1F1682, 0x1F168B, 0x1F1693, 0x1F1698,
        0x1F16A1, 0x1F16AC, 0x1F16B5,
    ],
    [
        0x1E1650, 0x1E1659, 0x1E1666, 0x1E166C, 0x1E1676, 0x1E1682, 0x1E168B, 0x1E1693, 0x1E1698,
        0x1E16A1, 0x1E16AC, 0x1E16B5,
    ],
    [
        0x1F1580, 0x1F1589, 0x1F1596, 0x1F159C, 0x1F15A6, 0x1F15B2, 0x1F15BB, 0x1F15C3, 0x1F15C8,
        0x1F15D1, 0x1F15DC, 0x1F15E5,
    ],
    [
        0x1E1590, 0x1E1599, 0x1E15A6, 0x1E15AC, 0x1E15B6, 0x1E15C2, 0x1E15CB, 0x1E15D3, 0x1E15D8,
        0x1E15E1, 0x1E15EC, 0x1E15F5,
    ],
];
pub const R612DQ_9EEB74: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R612DQ_5C799C: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R612DQ_5C39C8: [u32; 7] = [
    0x00000780, 0x00000780, 0x000001B0, 0x00000780, 0x00000780, 0x00000140, 0x00000780,
];
pub const R612DQ_5C39CC: [u32; 7] = [
    0x00000438, 0x00000438, 0x0000010E, 0x00000438, 0x00000438, 0x000000F0, 0x00000438,
];
pub const R612DQ_5C39D0: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000564, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R612DQ_5C39D4: [i32; 7] = [-60, -60, -166, -60, -60, 0x0, -60];
pub const R612DQ_5C39D8: [u32; 7] = [
    0x00000780, 0x00000780, 0x00000714, 0x00000780, 0x00000780, 0x00000140, 0x00000780,
];
pub const R612DQ_5C39DC: [u32; 7] = [
    0x000003FC, 0x000003FC, 0x00000068, 0x000003FC, 0x000003FC, 0x000000F0, 0x000003FC,
];
pub const R612DQ_8AA36C: [[u32; 4]; 7] = [
    [0x400040, 0x100D, 0xFF04, 0x200020],
    [0x400040, 0x100D, 0xFF04, 0x200020],
    [0x400040, 0x100D, 0xFF04, 0x200020],
    [0x400040, 0x100D, 0xFF04, 0x200020],
    [0x400040, 0x100D, 0xFF04, 0x200020],
    [0x0, 0x0, 0x0, 0x0],
    [0x400040, 0x100D, 0xFF04, 0x200020],
];
pub const R612DQ_8AA360: [[u32; 4]; 7] = [
    [0x400040, 0x100C, 0xFF04, 0x400040],
    [0x400040, 0x100C, 0xFF04, 0x400040],
    [0x400040, 0x100C, 0xFF04, 0x400040],
    [0x400040, 0x100C, 0xFF04, 0x400040],
    [0x400040, 0x100C, 0xFF04, 0x400040],
    [0x0, 0x0, 0x0, 0x0],
    [0x400040, 0x100C, 0xFF04, 0x400040],
];
pub const R612DQ_7C4CE0: [u32; 7] = [
    0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
];
pub const R612DQ_5B3240: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R612DQ_726C28_HEAD: [[u32; 8]; 7] = [
    [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
];
pub const R612DQ_9EF370: [u8; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R612DQ_A11230_0: [u32; 7] = [
    0x0536EB20, 0x029DEB20, 0x02A8EB20, 0x029FEB20, 0x029DEB20, 0x029DEB20, 0x0295EB20,
];
pub const R612DQ_5C6CF8: [u32; 7] = [
    0x052E00A0, 0x029500A0, 0x02A000A0, 0x029700A0, 0x029500A0, 0x029500A0, 0x028D00A0,
];
pub const R612DQ_9E6DB0: [u32; 7] = [
    0x1BEF2E94, 0x1BE22E94, 0x1BE22E94, 0x1BE32E94, 0x1BE12E94, 0x1C0B2E94, 0x19262E94,
];
pub const R612DQ_9E6DC0_KIND: [[u8; 16]; 7] = [
    [2, 2, 0, 2, 2, 2, 2, 0, 2, 2, 2, 2, 0, 2, 0, 0],
    [2, 0, 2, 2, 2, 2, 2, 0, 2, 2, 2, 0, 0, 2, 0, 0],
    [2, 0, 2, 2, 2, 2, 2, 2, 0, 2, 2, 2, 0, 0, 0, 0],
    [2, 2, 0, 2, 2, 2, 2, 0, 2, 2, 0, 0, 2, 0, 2, 0],
    [2, 2, 0, 2, 2, 2, 2, 0, 0, 2, 2, 0, 2, 0, 0, 2],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 2, 2, 2, 2, 2, 2, 2, 0, 2, 0],
];
pub const R612DQ_676170: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R612DQ_676174: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R612DQ_676178: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R612DQ_5B0798_I16: [[i16; 12]; 7] = [
    [
        322, 339, 334, 0, -27016, 103, -26976, 103, -26808, 103, -26796, 103,
    ],
    [
        322, 339, 334, 0, -27016, 103, -26976, 103, -26808, 103, -26796, 103,
    ],
    [
        322, 339, 334, 0, -27016, 103, -26976, 103, -26808, 103, -26796, 103,
    ],
    [
        322, 339, 334, 0, -27016, 103, -26976, 103, -26808, 103, -26796, 103,
    ],
    [
        322, 339, 334, 0, -27016, 103, -26976, 103, -26808, 103, -26796, 103,
    ],
    [
        322, 339, 334, 0, -27016, 103, -26976, 103, -26808, 103, -26796, 103,
    ],
    [
        322, 339, 334, 0, -27016, 103, -26976, 103, -26808, 103, -26796, 103,
    ],
];
pub const R612DQ_741A60_HEAD: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

/// Dumped NUL-terminated format/message strings (all 7 dumps).
pub const R612DQ_FMT_GO: &[u8] = b"go%02d\0";
pub const R612DQ_FMT_GENGO: &[u8] = b"%sgengo.viv\0";
pub const R612DQ_FMT_TRKGO: &[u8] = b"%strkgo.viv\0";
pub const R612DQ_MSG_HANGUP: &[u8] = b"Hangup - lineDrop processed\n\0";
/// Decode the `call rel32` target stored at `off` in a dumped body.
pub fn r612dq_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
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

/// `sub_416520` @ 0x00416520: stores a1/a2 in stack locals, copies them and
/// post-increments the copies (dead); returns a2.  The 40-byte body is
/// byte-identical to the return-a2 bodies in round611.
pub fn r612dq_416520(_a1: u32, a2: u32) -> u32 {
    a2
}

/// `sub_452080` @ 0x00452080: signed guard `dword_67EC10 - 1 >= a1`, then
/// `dword_67EB44[a1]`; otherwise 0.  (The real code would index negative a1
/// out of bounds; the port returns 0 for negative indices.)
pub fn r612dq_452080(a1: i32, count: i32, table: &[u32]) -> u32 {
    let last = count.wrapping_sub(1);
    if a1 >= 0 && last >= a1 {
        table[a1 as usize]
    } else {
        0
    }
}

/// `sub_4B6FE0` @ 0x004B6FE0: `sprintf_(&unk_741A60, "go%02d", a1)` and
/// returns the address of the static buffer.  The Rust port returns the
/// formatted text (the C `%02d` field is matched for positive and negative a1).
pub fn r612dq_4b6fe0(a1: i32) -> String {
    format!("go{a1:02}")
}

/// `sub_55DEB0` @ 0x0055DEB0: `v3 = sub_55E220()` (64-bit in EDX:EAX);
/// `v4 = sub_55CFE0(6, hi(v3), lo(v3), a2)`; `sub_55D110(v4, a1)` leaves the
/// handle in ECX; returns `sub_55D0D0(ECX)`.  `attach` returns the ECX value
/// that the real callee leaves behind.
pub fn r612dq_55deb0(
    a1: u32,
    a2: u32,
    time_pair: impl FnOnce() -> u64,
    create: impl FnOnce(u32, u32, u32, u32) -> u32,
    attach: impl FnOnce(u32, u32) -> u32,
    finish: impl FnOnce(u32) -> u32,
) -> u32 {
    let v3 = time_pair();
    let v4 = create(6, (v3 >> 32) as u32, v3 as u32, a2);
    let ecx = attach(v4, a1);
    finish(ecx)
}

/// `sub_55DEE0` @ 0x0055DEE0: same 40-byte shape as sub_55DEB0 with kind 7.
pub fn r612dq_55dee0(
    a1: u32,
    a2: u32,
    time_pair: impl FnOnce() -> u64,
    create: impl FnOnce(u32, u32, u32, u32) -> u32,
    attach: impl FnOnce(u32, u32) -> u32,
    finish: impl FnOnce(u32) -> u32,
) -> u32 {
    let v3 = time_pair();
    let v4 = create(7, (v3 >> 32) as u32, v3 as u32, a2);
    let ecx = attach(v4, a1);
    finish(ecx)
}

/// `sub_55EFB0` @ 0x0055EFB0: when `dword_9EEB74 != 0`, calls
/// `sub_58A50E(dword_9EEB74, 0, 0)` and stores `0x5AA998` to `dword_5C799C`.
/// A zero guard skips both and leaves EAX untouched (modelled as `None`).
pub const R612DQ_55EFB0_MSG: u32 = 0x005A_A998;

pub fn r612dq_55efb0(
    guard_9eeb74: u32,
    out_5c799c: &mut u32,
    callback: impl FnOnce(u32, u32, u32) -> u32,
) -> Option<u32> {
    if guard_9eeb74 == 0 {
        return None;
    }
    let result = callback(guard_9eeb74, 0, 0);
    *out_5c799c = R612DQ_55EFB0_MSG;
    Some(result)
}

/// `sub_560320` @ 0x00560320: copies a1/a2 into the X/Y fields, recomputes the
/// right/bottom corners from the base extents at 0x5C39C8 / 0x5C39CC, and
/// returns the old base height (`dword_5C39CC`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R612DQ_Rect {
    pub base_w: u32,
    pub base_h: u32,
    pub x: u32,
    pub y: u32,
    pub x2: u32,
    pub y2: u32,
}

pub fn r612dq_560320(a1: u32, a2: u32, rect: &mut R612DQ_Rect) -> u32 {
    let old_h = rect.base_h;
    rect.x = a1;
    rect.x2 = rect.base_w.wrapping_add(a1);
    rect.y = a2;
    rect.y2 = rect.base_h.wrapping_add(a2);
    old_h
}

/// `sub_56F9F0` @ 0x0056F9F0: null object or null field +0x28 -> 0; a non-null
/// field +0x34 selects `sub_56F830(a1, a2, v3, a3)`, otherwise
/// `sub_56F680(a1, a2, a3)`.
pub fn r612dq_56f9f0(
    a1: u32,
    a2: u32,
    a3: u32,
    read_u32: impl Fn(u32) -> u32,
    call_with_v3: impl FnOnce(u32, u32, u32, u32) -> i32,
    call_plain: impl FnOnce(u32, u32, u32) -> i32,
) -> i32 {
    if a1 == 0 || read_u32(a1.wrapping_add(0x28)) == 0 {
        return 0;
    }
    let v3 = read_u32(a1.wrapping_add(0x34));
    if v3 != 0 {
        call_with_v3(a1, a2, v3, a3)
    } else {
        call_plain(a1, a2, a3)
    }
}

/// `sub_408350` @ 0x00408350: `ptr = dword[a1+0x774]`; if `byte[ptr] == 3`,
/// return `sub_407C60(a1)`, otherwise return `ptr`.
pub fn r612dq_408350(
    a1: u32,
    read_ptr: impl FnOnce(u32) -> u32,
    read_byte: impl FnOnce(u32) -> u8,
    fallback: impl FnOnce(u32) -> u32,
) -> u32 {
    let ptr = read_ptr(a1.wrapping_add(0x774));
    if read_byte(ptr) == 3 {
        fallback(a1)
    } else {
        ptr
    }
}

/// `sub_461320` @ 0x00461320: `sub_509BE0(a1, a2, a3, f32[a1+0x33C], &unk_8AA36C)`.
pub const R612DQ_461320_DESC: u32 = 0x008A_A36C;

pub fn r612dq_461320(
    a1: u32,
    a2: u32,
    a3: u32,
    read_u32: impl FnOnce(u32) -> u32,
    callee: impl FnOnce(u32, u32, u32, u32, u32) -> u32,
) -> u32 {
    let field = read_u32(a1.wrapping_add(0x33C));
    callee(a1, a2, a3, field, R612DQ_461320_DESC)
}

/// `sub_475AF0` @ 0x00475AF0: `v = sub_475A70()`; when non-null, stores a1
/// to `dword[v+0x380]` and returns a1; otherwise returns 0.
pub fn r612dq_475af0(
    a1: u32,
    resolve: impl FnOnce() -> u32,
    write_field: impl FnOnce(u32, u32),
) -> u32 {
    let v = resolve();
    if v != 0 {
        write_field(v.wrapping_add(0x380), a1);
        a1
    } else {
        0
    }
}

/// `sub_475B20` @ 0x00475B20: `v = sub_475A70()`; when non-null, stores the
/// low byte a1 to `byte[v+0x3B9]` and returns EAX=v with AL replaced by a1.
pub fn r612dq_475b20(
    a1: u8,
    resolve: impl FnOnce() -> u32,
    write_byte: impl FnOnce(u32, u8),
) -> u32 {
    let v = resolve();
    if v != 0 {
        write_byte(v.wrapping_add(0x3B9), a1);
        (v & 0xFFFF_FF00) | a1 as u32
    } else {
        0
    }
}

/// `sub_475B50` @ 0x00475B50: like sub_475AF0 but stores to `dword[v+0x378]`.
pub fn r612dq_475b50(
    a1: u32,
    resolve: impl FnOnce() -> u32,
    write_field: impl FnOnce(u32, u32),
) -> u32 {
    let v = resolve();
    if v != 0 {
        write_field(v.wrapping_add(0x378), a1);
        a1
    } else {
        0
    }
}

/// `sub_475F10` @ 0x00475F10: `if dword_7C4CE0 >= 1` call
/// `sub_4764E0(eax=0x5B3240, ebx=a1)`; otherwise EAX is still a1.
pub const R612DQ_475F10_OBJ: u32 = 0x005B_3240;

pub fn r612dq_475f10(a1: u32, guard_7c4ce0: i32, callee: impl FnOnce(u32, u32) -> u32) -> u32 {
    if guard_7c4ce0 >= 1 {
        callee(R612DQ_475F10_OBJ, a1)
    } else {
        a1
    }
}

/// `sub_480100` @ 0x00480100: `dword_726C28[a1] = (a2 == 0)`, returns the BOOL.
pub fn r612dq_480100(a1: u32, a2: u32, table: &mut [u32]) -> u32 {
    let result = u32::from(a2 == 0);
    table[a1 as usize] = result;
    result
}

/// `sub_4B6FB0` @ 0x004B6FB0: `sprintf_(a1, "%sgengo.viv", sub_4FC9D0(eax=0xB))`.
pub fn r612dq_4b6fb0(prefix: &str) -> String {
    format!("{prefix}gengo.viv")
}

/// `sub_4B7010` @ 0x004B7010: `sprintf_(a1, "%strkgo.viv", sub_4FC9D0(eax=0xD))`.
pub fn r612dq_4b7010(prefix: &str) -> String {
    format!("{prefix}trkgo.viv")
}

/// `sub_522A70` @ 0x00522A70: `sub_509BE0(a1, a2, a3, f32[a1+0x1F0], &unk_8AA360)`.
pub const R612DQ_522A70_DESC: u32 = 0x008A_A360;

pub fn r612dq_522a70(
    a1: u32,
    a2: u32,
    a3: u32,
    read_u32: impl FnOnce(u32) -> u32,
    callee: impl FnOnce(u32, u32, u32, u32, u32) -> u32,
) -> u32 {
    let field = read_u32(a1.wrapping_add(0x1F0));
    callee(a1, a2, a3, field, R612DQ_522A70_DESC)
}

/// `sub_53CA20` @ 0x0053CA20: `sub_4E52A0(eax=0x8AF2D0, edx=a1, ecx=a2)`, then
/// `sub_4E52A0(eax=0x8AF090, edx=a1, ecx=leftover)`.  The first closure returns
/// the ECX value left by the first callee; the second call's result is returned.
pub fn r612dq_53ca20(
    a1: u32,
    a2: u32,
    first: impl FnOnce(u32, u32, u32) -> u32,
    second: impl FnOnce(u32, u32, u32) -> u32,
) -> u32 {
    let ecx = first(0x008A_F2D0, a1, a2);
    second(0x008A_F090, a1, ecx)
}

/// `sub_545950` @ 0x00545950: header = a1-0x10; word = word[header+2]; when
/// bit 0x100 is set, returns `sub_5455F0(word) + EDX + dword[header+4]`
/// (the EDX used after the call is whatever the callee leaves; the closure
/// returns it).  Otherwise returns 0 without calling.
pub fn r612dq_545950(
    a1: u32,
    read_u16: impl FnOnce(u32) -> u16,
    read_u32: impl FnOnce(u32) -> u32,
    callee: impl FnOnce(u16) -> (u32, u32),
) -> u32 {
    let header = a1.wrapping_sub(0x10);
    let flags = read_u16(header.wrapping_add(2));
    if flags & 0x0100 == 0 {
        return 0;
    }
    let (eax, edx) = callee(flags);
    eax.wrapping_add(edx)
        .wrapping_add(read_u32(header.wrapping_add(4)))
}

/// `sub_5601C0` @ 0x005601C0: `v2 = sub_55DF40(a1, 0)`; if null return 0;
/// `sub_55DC50(v2)` leaves EDX; returns `sub_55DB00(EDX, a2)` (a2 in EBX).
pub fn r612dq_5601c0(
    a1: u32,
    a2: u32,
    find: impl FnOnce(u32, u32) -> u32,
    release: impl FnOnce(u32) -> u32,
    submit: impl FnOnce(u32, u32) -> u32,
) -> u32 {
    let v2 = find(a1, 0);
    if v2 == 0 {
        return 0;
    }
    let edx = release(v2);
    submit(edx, a2)
}

/// `sub_56631C` @ 0x0056631C: disabled -> -10; else call sub_57C5F0 with
/// EAX=EDX=a1, ECX=a2, take the high 32 bits of its 64-bit result as an index
/// into dword_A11230, zero that entry and return 0.
pub fn r612dq_56631c(
    a1: u32,
    a2: u32,
    enabled: bool,
    resolve: impl FnOnce(u32, u32) -> u64,
    clear: impl FnOnce(u32),
) -> i32 {
    if !enabled {
        return -10;
    }
    let result = resolve(a1, a2);
    clear((result >> 32) as u32);
    0
}

/// `sub_566640` @ 0x00566640: disabled -> -10; `v2 = sub_549CC4(a1)`; null ->
/// -8; else `sub_52D9A0(dword[v2+4])` and return 0.
pub fn r612dq_566640(
    a1: u32,
    enabled: bool,
    lookup: impl FnOnce(u32) -> u32,
    read_u32: impl FnOnce(u32) -> u32,
    callee: impl FnOnce(u32) -> u32,
) -> i32 {
    if !enabled {
        return -10;
    }
    let v2 = lookup(a1);
    if v2 == 0 {
        return -8;
    }
    callee(read_u32(v2.wrapping_add(4)));
    0
}

/// `sub_568110` @ 0x00568110 (cdecl: count, pairs, dst): sums each interleaved
/// f32 pair with `fld/fadd/fstp` (one f32 result per pair) and returns
/// `dst + 4*count` as the byte advance.
pub fn r612dq_568110(count: u32, pairs: &[f32], out: &mut [f32]) -> u32 {
    let n = count as usize;
    assert!(pairs.len() >= n.saturating_mul(2), "pairs too short");
    assert!(out.len() >= n, "out too short");
    for i in 0..n {
        out[i] = pairs[2 * i] + pairs[2 * i + 1];
    }
    count.wrapping_mul(4)
}

/// `sub_56ADE0` @ 0x0056ADE0: when `dword_5C6CF8 != 0`, frees it with
/// `sub_545B30`, clears the slot and returns that EAX; a null slot clears the
/// slot and returns the incoming EAX untouched.
pub fn r612dq_56ade0(
    incoming_eax: u32,
    slot_5c6cf8: &mut u32,
    free: impl FnOnce(u32) -> u32,
) -> u32 {
    let old = *slot_5c6cf8;
    if old != 0 {
        let result = free(old);
        *slot_5c6cf8 = 0;
        result
    } else {
        *slot_5c6cf8 = 0;
        incoming_eax
    }
}

/// `sub_57CB00` @ 0x0057CB00: when `byte_9E6DC0[16*a1+5] == 3`, calls the
/// indirect slot `[0x9E6DB0]` with (a1, a3); otherwise calls `sub_586AB0(a2)`.
/// Returns 0 in both cases.
pub const R612DQ_57CB00_KIND_TABLE: u32 = 0x009E_6DC0;
pub const R612DQ_57CB00_DISPATCH_SLOT: u32 = 0x009E_6DB0;

pub fn r612dq_57cb00(
    a1: u32,
    a2: u32,
    a3: u32,
    kind_at: impl FnOnce(u32) -> u8,
    indirect: impl FnOnce(u32, u32) -> u32,
    fallback: impl FnOnce(u32) -> u32,
) -> u32 {
    let addr = R612DQ_57CB00_KIND_TABLE
        .wrapping_add(a1.wrapping_mul(16))
        .wrapping_add(5);
    if kind_at(addr) == 3 {
        indirect(a1, a3);
    } else {
        fallback(a2);
    }
    0
}

/// `sub_4528C0` @ 0x004528C0: writes `dword_676170 = 1`, `dword_676174 = a1`,
/// `dword_676178 = a2`; returns a2.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R612DQ_Triple {
    pub enabled: u32,
    pub a: u32,
    pub b: u32,
}

pub fn r612dq_4528c0(a1: u32, a2: u32, state: &mut R612DQ_Triple) -> u32 {
    state.enabled = 1;
    state.a = a1;
    state.b = a2;
    a2
}

/// `sub_453550` @ 0x00453550: `v = sub_4534F0(a1)`; loads the 32-bit dword at
/// `0x5B0796 + 2*v`, arithmetic-shifts it right by 16 (the sign-extended i16
/// at 0x5B0798 + 2*v) and returns the 64-bit result of `sub_530080(word)`.
pub const R612DQ_453550_TABLE: u32 = 0x005B_0798;

pub fn r612dq_453550(
    a1: u32,
    first: impl FnOnce(u32) -> u32,
    read_i16: impl FnOnce(u32) -> i16,
    second: impl FnOnce(u32) -> u64,
) -> u64 {
    let v = first(a1);
    let word = read_i16(R612DQ_453550_TABLE.wrapping_add(v.wrapping_mul(2)));
    second(word as i32 as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r612dq_code_bytes_and_call_targets_match_dump() {
        assert_eq!(R612DQ_EAS.len(), 28);
        assert_eq!(R612DQ_SIZES.len(), 28);
        assert_eq!(R612DQ_CODE.len(), 28);
        assert_eq!(R612DQ_CALLS.len(), 28);
        assert_eq!(R612DQ_EAS[0], 0x0041_6520);
        assert_eq!(R612DQ_SIZES[0], 40);
        assert_eq!(R612DQ_EAS[8], 0x0040_8350);
        assert_eq!(R612DQ_SIZES[8], 41);
        assert_eq!(R612DQ_EAS[26], 0x0045_28C0);
        assert_eq!(R612DQ_SIZES[26], 42);
        assert_eq!(R612DQ_EAS[27], 0x0045_3550);
        assert_eq!(R612DQ_SIZES[27], 42);
        let mut calls = 0usize;
        for i in 0..28 {
            assert_eq!(
                R612DQ_CODE[i].len(),
                R612DQ_SIZES[i] as usize,
                "EA {:#x}",
                R612DQ_EAS[i]
            );
            for &(off, target) in R612DQ_CALLS[i] {
                assert_eq!(
                    r612dq_call_target(R612DQ_CODE[i], R612DQ_EAS[i], off as usize),
                    Some(target),
                    "EA {:#x} call at +{}",
                    R612DQ_EAS[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 36);
        assert_eq!(
            R612DQ_CODE_SHA256[0],
            "07c4a654ab3ae6f85cac6749c09da3ccfa3bea5a5abc694189168fbd77d984a8"
        );
        // sub_416520 is the same return-a2 body as round611's four copies.
        assert_eq!(
            R612DQ_CODE[0],
            &[
                0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x8B, 0x45,
                0xF0, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x8B, 0x45, 0xF4, 0x89,
                0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
            ]
        );
    }

    #[test]
    fn r612dq_416520_returns_second_argument() {
        assert_eq!(r612dq_416520(0x1111, 0x2222), 0x2222);
        assert_eq!(r612dq_416520(0, 0), 0);
        assert_eq!(r612dq_416520(u32::MAX, 0x8000_0000), 0x8000_0000);
    }

    #[test]
    fn r612dq_452080_returns_table_entry_within_count_else_zero() {
        assert_eq!(R612DQ_67EC10, [12; 7]);
        for i in 0..7 {
            let t = &R612DQ_67EB44[i];
            for a1 in 0..12 {
                assert_eq!(
                    r612dq_452080(a1, R612DQ_67EC10[i], t),
                    t[a1 as usize],
                    "dump {i} index {a1}"
                );
            }
            assert_eq!(r612dq_452080(12, R612DQ_67EC10[i], t), 0);
            assert_eq!(r612dq_452080(-1, R612DQ_67EC10[i], t), 0);
        }
        assert_eq!(r612dq_452080(0, 0, &[7]), 0);
        assert_eq!(r612dq_452080(0, 1, &[7]), 7);
        assert_eq!(r612dq_452080(1, 1, &[7]), 0);
    }

    #[test]
    fn r612dq_4b6fe0_formats_go_plus_two_digits() {
        assert_eq!(R612DQ_FMT_GO, b"go%02d\0");
        assert_eq!(R612DQ_741A60_HEAD, [0; 7]);
        assert_eq!(r612dq_4b6fe0(0), "go00");
        assert_eq!(r612dq_4b6fe0(7), "go07");
        assert_eq!(r612dq_4b6fe0(42), "go42");
        assert_eq!(r612dq_4b6fe0(100), "go100");
        assert_eq!(r612dq_4b6fe0(-1), "go-1");
    }

    #[test]
    fn r612dq_55deb0_calls_six_route_and_threads_ecx() {
        assert_eq!(
            R612DQ_CALLS[3],
            &[
                (4, 0x55E220),
                (16, 0x55CFE0),
                (25, 0x55D110),
                (32, 0x55D0D0)
            ]
        );
        let mut seen_create = (0u32, 0u32, 0u32, 0u32);
        let mut seen_attach = (0u32, 0u32);
        let ret = r612dq_55deb0(
            0xAAAA,
            0xBBBB,
            || 0x1122_3344_5566_7788u64,
            |kind, hi, lo, a2| {
                seen_create = (kind, hi, lo, a2);
                0x5000
            },
            |v4, a1| {
                seen_attach = (v4, a1);
                0x6000
            },
            |ecx| {
                assert_eq!(ecx, 0x6000);
                0x77
            },
        );
        assert_eq!(seen_create, (6, 0x1122_3344, 0x5566_7788, 0xBBBB));
        assert_eq!(seen_attach, (0x5000, 0xAAAA));
        assert_eq!(ret, 0x77);
    }

    #[test]
    fn r612dq_55dee0_calls_seven_route_and_threads_ecx() {
        assert_eq!(
            R612DQ_CALLS[4],
            &[
                (4, 0x55E220),
                (16, 0x55CFE0),
                (25, 0x55D110),
                (32, 0x55D0D0)
            ]
        );
        let mut kind_seen = 0u32;
        let ret = r612dq_55dee0(
            0xAAAA,
            0xBBBB,
            || 0x0000_0001_0000_0002u64,
            |kind, hi, lo, a2| {
                kind_seen = kind;
                assert_eq!((hi, lo, a2), (1, 2, 0xBBBB));
                0x5000
            },
            |v4, a1| {
                assert_eq!((v4, a1), (0x5000, 0xAAAA));
                0x6000
            },
            |ecx| {
                assert_eq!(ecx, 0x6000);
                0x88
            },
        );
        assert_eq!(kind_seen, 7);
        assert_eq!(ret, 0x88);
    }

    #[test]
    fn r612dq_55efb0_skips_null_guard_and_sets_hangup_string() {
        assert_eq!(R612DQ_9EEB74, [0; 7]);
        assert_eq!(R612DQ_5C799C, [0; 7]);
        assert_eq!(R612DQ_MSG_HANGUP, b"Hangup - lineDrop processed\n\0");
        for i in 0..7 {
            let mut out = R612DQ_5C799C[i];
            let ret = r612dq_55efb0(R612DQ_9EEB74[i], &mut out, |_, _, _| {
                panic!("guard zero must not call")
            });
            assert_eq!(ret, None);
            assert_eq!(out, 0, "dump {i}");
        }
        let mut out = 0u32;
        let mut seen = (0u32, 0u32, 0u32);
        let ret = r612dq_55efb0(0x1234, &mut out, |a, b, c| {
            seen = (a, b, c);
            0x55
        });
        assert_eq!(seen, (0x1234, 0, 0));
        assert_eq!(out, 0x005A_A998);
        assert_eq!(ret, Some(0x55));
    }

    #[test]
    fn r612dq_560320_recomputes_dumped_rect_corners() {
        for i in 0..7 {
            let mut rect = R612DQ_Rect {
                base_w: R612DQ_5C39C8[i],
                base_h: R612DQ_5C39CC[i],
                ..Default::default()
            };
            let ret = r612dq_560320(R612DQ_5C39D0[i], R612DQ_5C39D4[i] as u32, &mut rect);
            assert_eq!(ret, R612DQ_5C39CC[i], "dump {i}");
            assert_eq!(rect.x, R612DQ_5C39D0[i], "dump {i}");
            assert_eq!(rect.y, R612DQ_5C39D4[i] as u32, "dump {i}");
            assert_eq!(rect.x2, R612DQ_5C39D8[i], "dump {i}");
            assert_eq!(rect.y2, R612DQ_5C39DC[i], "dump {i}");
        }
    }

    #[test]
    fn r612dq_56f9f0_dispatches_on_optional_fields() {
        assert_eq!(R612DQ_CALLS[7], &[(18, 0x56F680), (32, 0x56F830)]);
        let base = 0x1000u32;
        let mut got = (0u32, 0u32, 0u32, 0u32);
        let ret = r612dq_56f9f0(
            base,
            0x22,
            0x33,
            |addr| match addr {
                0x1028 => 1,
                0x1034 => 0xCAFE,
                _ => panic!("unexpected read {addr:#x}"),
            },
            |a1, a2, v3, a3| {
                got = (a1, a2, v3, a3);
                0x99
            },
            |_, _, _| panic!("v3 non-null must call 56F830"),
        );
        assert_eq!(got, (base, 0x22, 0xCAFE, 0x33));
        assert_eq!(ret, 0x99);

        let mut plain = (0u32, 0u32, 0u32);
        let ret = r612dq_56f9f0(
            base,
            0x22,
            0x33,
            |addr| match addr {
                0x1028 => 1,
                0x1034 => 0,
                _ => panic!("unexpected read {addr:#x}"),
            },
            |_, _, _, _| panic!("v3 null must call 56F680"),
            |a1, a2, a3| {
                plain = (a1, a2, a3);
                -5
            },
        );
        assert_eq!(plain, (base, 0x22, 0x33));
        assert_eq!(ret, -5);

        assert_eq!(
            r612dq_56f9f0(0, 1, 2, |_| panic!("a1 null"), |_, _, _, _| 0, |_, _, _| 0),
            0
        );
        assert_eq!(
            r612dq_56f9f0(base, 1, 2, |_| 0, |_, _, _, _| 0, |_, _, _| 0),
            0
        );
    }

    #[test]
    fn r612dq_408350_returns_field_or_calls_407c60_when_head_is_3() {
        assert_eq!(R612DQ_CALLS[8], &[(32, 0x407C60)]);
        let a1 = 0x2000u32;
        let ret = r612dq_408350(
            a1,
            |addr| {
                assert_eq!(addr, a1 + 0x774);
                0x3000
            },
            |ptr| {
                assert_eq!(ptr, 0x3000);
                3
            },
            |arg| {
                assert_eq!(arg, a1);
                0x7777
            },
        );
        assert_eq!(ret, 0x7777);
        let ret = r612dq_408350(a1, |_| 0x3000, |_| 2, |_| panic!("byte != 3"));
        assert_eq!(ret, 0x3000);
        let ret = r612dq_408350(a1, |_| 0x3000, |_| 0, |_| panic!("byte != 3"));
        assert_eq!(ret, 0x3000);
    }

    #[test]
    fn r612dq_461320_passes_field_33c_and_descriptor_to_509be0() {
        assert_eq!(R612DQ_CALLS[9], &[(32, 0x509BE0)]);
        assert_eq!(
            R612DQ_8AA36C[0],
            [0x0040_0040, 0x0000_100D, 0x0000_FF04, 0x0020_0020]
        );
        assert_eq!(R612DQ_8AA36C[5], [0; 4]);
        for i in [0usize, 1, 2, 3, 4, 6] {
            assert_eq!(R612DQ_8AA36C[i], R612DQ_8AA36C[0], "dump {i}");
        }
        let mut seen = (0u32, 0u32, 0u32, 0u32, 0u32);
        let ret = r612dq_461320(
            0x1000,
            0x2000,
            0x3000,
            |addr| {
                assert_eq!(addr, 0x1000 + 0x33C);
                0x3F80_0000
            },
            |a, b, c, f, d| {
                seen = (a, b, c, f, d);
                0x42
            },
        );
        assert_eq!(seen, (0x1000, 0x2000, 0x3000, 0x3F80_0000, 0x008A_A36C));
        assert_eq!(ret, 0x42);
    }

    #[test]
    fn r612dq_475af0_writes_field_380_when_object_exists() {
        assert_eq!(R612DQ_CALLS[10], &[(10, 0x475A70)]);
        let mut written = None;
        let ret = r612dq_475af0(0x1234, || 0x2000, |addr, val| written = Some((addr, val)));
        assert_eq!(written, Some((0x2380, 0x1234)));
        assert_eq!(ret, 0x1234);
        let mut hit = false;
        let ret = r612dq_475af0(0x1234, || 0, |_, _| hit = true);
        assert_eq!((ret, hit), (0, false));
    }

    #[test]
    fn r612dq_475b20_writes_byte_3b9_and_returns_obj_with_low_byte() {
        assert_eq!(R612DQ_CALLS[11], &[(10, 0x475A70)]);
        let mut written = None;
        let ret = r612dq_475b20(0xAB, || 0x1234_5600, |addr, b| written = Some((addr, b)));
        assert_eq!(written, Some((0x1234_5600 + 0x3B9, 0xAB)));
        assert_eq!(ret, 0x1234_56AB);
        let ret = r612dq_475b20(0xAB, || 0, |_, _| panic!("null object"));
        assert_eq!(ret, 0);
        assert_eq!(
            r612dq_475b20(0x00FF, || 0x0000_0100, |_, _| {}),
            0x0000_01FF
        );
    }

    #[test]
    fn r612dq_475b50_writes_field_378_when_object_exists() {
        assert_eq!(R612DQ_CALLS[12], &[(10, 0x475A70)]);
        let mut written = None;
        let ret = r612dq_475b50(0x1234, || 0x2000, |addr, val| written = Some((addr, val)));
        assert_eq!(written, Some((0x2378, 0x1234)));
        assert_eq!(ret, 0x1234);
        let mut hit = false;
        let ret = r612dq_475b50(0x1234, || 0, |_, _| hit = true);
        assert_eq!((ret, hit), (0, false));
    }

    #[test]
    fn r612dq_475f10_calls_4764e0_only_when_guard_ge_one() {
        assert_eq!(R612DQ_CALLS[13], &[(30, 0x4764E0)]);
        assert_eq!(R612DQ_7C4CE0, [1; 7]);
        assert_eq!(R612DQ_5B3240, [0; 7]);
        let mut seen = (0u32, 0u32);
        let ret = r612dq_475f10(0x1234, R612DQ_7C4CE0[0] as i32, |a, b| {
            seen = (a, b);
            0x77
        });
        assert_eq!(seen, (0x5B3240, 0x1234));
        assert_eq!(ret, 0x77);
        let mut hit = false;
        let ret = r612dq_475f10(0x1234, 0, |_, _| {
            hit = true;
            0
        });
        assert_eq!((ret, hit), (0x1234, false));
        assert_eq!(
            r612dq_475f10(0x1234, -1, |_, _| panic!("guard < 1")),
            0x1234
        );
    }

    #[test]
    fn r612dq_480100_stores_zero_test_result_in_indexed_table() {
        assert_eq!(R612DQ_726C28_HEAD, [[0u32; 8]; 7]);
        let mut table = [0u32; 8];
        assert_eq!(r612dq_480100(3, 0, &mut table), 1);
        assert_eq!(table[3], 1);
        assert_eq!(r612dq_480100(4, 9, &mut table), 0);
        assert_eq!(table[4], 0);
        assert_eq!(table, [0, 0, 0, 1, 0, 0, 0, 0]);
    }

    #[test]
    fn r612dq_4b6fb0_formats_gengo_path() {
        assert_eq!(R612DQ_FMT_GENGO, b"%sgengo.viv\0");
        assert_eq!(R612DQ_CALLS[15], &[(14, 0x4FC9D0), (29, 0x545E80)]);
        assert_eq!(r612dq_4b6fb0("DATA/"), "DATA/gengo.viv");
        assert_eq!(r612dq_4b6fb0(""), "gengo.viv");
    }

    #[test]
    fn r612dq_4b7010_formats_trkgo_path() {
        assert_eq!(R612DQ_FMT_TRKGO, b"%strkgo.viv\0");
        assert_eq!(R612DQ_CALLS[16], &[(14, 0x4FC9D0), (29, 0x545E80)]);
        assert_eq!(r612dq_4b7010("DATA/"), "DATA/trkgo.viv");
        assert_eq!(r612dq_4b7010("x"), "xtrkgo.viv");
    }

    #[test]
    fn r612dq_522a70_passes_field_1f0_and_descriptor_to_509be0() {
        assert_eq!(R612DQ_CALLS[17], &[(32, 0x509BE0)]);
        assert_eq!(
            R612DQ_8AA360[0],
            [0x0040_0040, 0x0000_100C, 0x0000_FF04, 0x0040_0040]
        );
        assert_eq!(R612DQ_8AA360[5], [0; 4]);
        for i in [0usize, 1, 2, 3, 4, 6] {
            assert_eq!(R612DQ_8AA360[i], R612DQ_8AA360[0], "dump {i}");
        }
        let mut seen = (0u32, 0u32, 0u32, 0u32, 0u32);
        let ret = r612dq_522a70(
            0x1000,
            0x2000,
            0x3000,
            |addr| {
                assert_eq!(addr, 0x1000 + 0x1F0);
                0x4000_0000
            },
            |a, b, c, f, d| {
                seen = (a, b, c, f, d);
                0x43
            },
        );
        assert_eq!(seen, (0x1000, 0x2000, 0x3000, 0x4000_0000, 0x008A_A360));
        assert_eq!(ret, 0x43);
    }

    #[test]
    fn r612dq_53ca20_calls_4e52a0_twice_with_threaded_ecx() {
        assert_eq!(R612DQ_CALLS[18], &[(18, 0x4E52A0), (31, 0x4E52A0)]);
        let mut first = (0u32, 0u32, 0u32);
        let mut second = (0u32, 0u32, 0u32);
        let ret = r612dq_53ca20(
            0xAA,
            0xBB,
            |a, b, c| {
                first = (a, b, c);
                0x5555
            },
            |a, b, c| {
                second = (a, b, c);
                0x77
            },
        );
        assert_eq!(first, (0x8AF2D0, 0xAA, 0xBB));
        assert_eq!(second, (0x8AF090, 0xAA, 0x5555));
        assert_eq!(ret, 0x77);
    }

    #[test]
    fn r612dq_545950_decodes_bit8_header_and_adds_callee_fields() {
        assert_eq!(R612DQ_CALLS[19], &[(27, 0x5455F0)]);
        let a1 = 0x1000u32;
        let mut hit = 0u32;
        let ret = r612dq_545950(
            a1,
            |addr| {
                assert_eq!(addr, a1 - 0x0E);
                0x1234
            },
            |_| panic!("bit 8 clear"),
            |_| {
                hit += 1;
                (0, 0)
            },
        );
        assert_eq!((ret, hit), (0, 0));
        let mut read32 = None;
        let ret = r612dq_545950(
            a1,
            |addr| {
                assert_eq!(addr, a1 - 0x0E);
                0x1134
            },
            |addr| {
                read32 = Some(addr);
                0x3000
            },
            |flags| {
                assert_eq!(flags, 0x1134);
                (0x1111, 0x2222)
            },
        );
        assert_eq!(read32, Some(a1 - 0x0C));
        assert_eq!(ret, 0x6333);
    }

    #[test]
    fn r612dq_5601c0_finds_releases_and_submits() {
        assert_eq!(
            R612DQ_CALLS[20],
            &[(4, 0x55DF40), (22, 0x55DC50), (29, 0x55DB00)]
        );
        let mut find_seen = (0u32, 0u32);
        let mut release_seen = 0u32;
        let mut submit_seen = (0u32, 0u32);
        let ret = r612dq_5601c0(
            0xAA,
            0xBB,
            |a, b| {
                find_seen = (a, b);
                0x4000
            },
            |v| {
                release_seen = v;
                0x9000
            },
            |a, b| {
                submit_seen = (a, b);
                0x77
            },
        );
        assert_eq!(find_seen, (0xAA, 0));
        assert_eq!(release_seen, 0x4000);
        assert_eq!(submit_seen, (0x9000, 0xBB));
        assert_eq!(ret, 0x77);
        let ret = r612dq_5601c0(0xAA, 0xBB, |_, _| 0, |_| panic!(), |_, _| panic!());
        assert_eq!(ret, 0);
    }

    #[test]
    fn r612dq_56631c_clears_indexed_a11230_entry_from_high_half() {
        assert_eq!(R612DQ_CALLS[21], &[(22, 0x57C5F0)]);
        assert_eq!(R612DQ_9EF370, [1; 7]);
        assert_eq!(
            R612DQ_A11230_0,
            [87485216, 43903776, 44624672, 44034848, 43903776, 43903776, 43379488]
        );
        let mut table = R612DQ_A11230_0;
        let mut seen = (0u32, 0u32);
        let mut cleared = None;
        let ret = r612dq_56631c(
            0x1111,
            0x2222,
            true,
            |a, b| {
                seen = (a, b);
                (1u64 << 32) | 0xDEAD
            },
            |idx| {
                cleared = Some(idx);
                table[idx as usize] = 0;
            },
        );
        assert_eq!(seen, (0x1111, 0x2222));
        assert_eq!(cleared, Some(1));
        assert_eq!(table[1], 0);
        assert_eq!(ret, 0);
        let hit = std::cell::Cell::new(false);
        let ret = r612dq_56631c(
            0,
            0,
            false,
            |_, _| {
                hit.set(true);
                0
            },
            |_| hit.set(true),
        );
        assert_eq!(ret, -10);
        assert!(!hit.get());
    }

    #[test]
    fn r612dq_566640_looks_up_object_and_calls_52d9a0() {
        assert_eq!(R612DQ_CALLS[22], &[(15, 0x549CC4), (33, 0x52D9A0)]);
        let mut seen_lookup = 0u32;
        let mut seen_read = None;
        let mut seen_call = 0u32;
        let ret = r612dq_566640(
            0xAA,
            true,
            |a| {
                seen_lookup = a;
                0x2000
            },
            |addr| {
                seen_read = Some(addr);
                0x3000
            },
            |p| {
                seen_call = p;
                0x77
            },
        );
        assert_eq!(seen_lookup, 0xAA);
        assert_eq!(seen_read, Some(0x2004));
        assert_eq!(seen_call, 0x3000);
        assert_eq!(ret, 0);
        let ret = r612dq_566640(0xAA, true, |_| 0, |_| panic!(), |_| panic!());
        assert_eq!(ret, -8);
        let ret = r612dq_566640(0xAA, false, |_| panic!(), |_| panic!(), |_| panic!());
        assert_eq!(ret, -10);
    }

    #[test]
    fn r612dq_568110_sums_interleaved_f32_pairs() {
        let pairs = [1.5f32, -2.25, 10.0, 0.5, -1.0, 2.0, 7.0, 8.0];
        let mut out = [9.0f32; 4];
        assert_eq!(r612dq_568110(3, &pairs, &mut out), 12);
        assert_eq!(out, [-0.75, 10.5, 1.0, 9.0]);
        assert_eq!(r612dq_568110(0, &pairs, &mut out), 0);
        assert_eq!(out, [-0.75, 10.5, 1.0, 9.0]);
        let mut one = [0.0f32; 1];
        assert_eq!(r612dq_568110(1, &[0.1f32, 0.2f32], &mut one), 4);
        assert_eq!(one[0], 0.1f32 + 0.2f32);
    }

    #[test]
    fn r612dq_56ade0_frees_nonzero_slot_and_returns_incoming_eax_when_null() {
        assert_eq!(R612DQ_CALLS[24], &[(25, 0x545B30)]);
        for i in 0..7 {
            assert_ne!(R612DQ_5C6CF8[i], 0, "dump {i}");
            let mut slot = R612DQ_5C6CF8[i];
            let mut freed = 0u32;
            let ret = r612dq_56ade0(0x1234, &mut slot, |v| {
                freed = v;
                0x77
            });
            assert_eq!(freed, R612DQ_5C6CF8[i], "dump {i}");
            assert_eq!(slot, 0);
            assert_eq!(ret, 0x77);
        }
        let mut slot = 0u32;
        let mut hit = false;
        let ret = r612dq_56ade0(0x1234, &mut slot, |_| {
            hit = true;
            0
        });
        assert_eq!(ret, 0x1234);
        assert!(!hit);
        assert_eq!(slot, 0);
    }

    #[test]
    fn r612dq_57cb00_dispatches_on_kind_byte_3_else_586ab0() {
        assert_eq!(R612DQ_CALLS[25], &[(32, 0x586AB0)]);
        assert!(R612DQ_9E6DC0_KIND.iter().flatten().all(|&k| k != 3));
        assert!(R612DQ_9E6DB0.iter().all(|&p| p != 0));
        for i in 0..7 {
            for a1 in 0..16u32 {
                let k = R612DQ_9E6DC0_KIND[i][a1 as usize];
                let mut got_fallback = None;
                let mut indirect_hit = false;
                let ret = r612dq_57cb00(
                    a1,
                    0x2222,
                    0x3333,
                    |addr| {
                        assert_eq!(addr, 0x009E_6DC0 + 16 * a1 + 5);
                        k
                    },
                    |_, _| {
                        indirect_hit = true;
                        0
                    },
                    |a2| {
                        got_fallback = Some(a2);
                        0
                    },
                );
                assert_eq!(ret, 0);
                assert!(!indirect_hit, "dump {i} a1 {a1}");
                assert_eq!(got_fallback, Some(0x2222));
            }
        }
        let mut indirect = (0u32, 0u32);
        let mut fallback_hit = false;
        let ret = r612dq_57cb00(
            5,
            0x2222,
            0x3333,
            |_| 3,
            |a1, a3| {
                indirect = (a1, a3);
                0
            },
            |_| {
                fallback_hit = true;
                0
            },
        );
        assert_eq!(indirect, (5, 0x3333));
        assert!(!fallback_hit);
        assert_eq!(ret, 0);
    }

    #[test]
    fn r612dq_4528c0_writes_triple_and_returns_second() {
        assert_eq!(R612DQ_676170, [0; 7]);
        assert_eq!(R612DQ_676174, [0; 7]);
        assert_eq!(R612DQ_676178, [0; 7]);
        let mut state = R612DQ_Triple::default();
        let ret = r612dq_4528c0(0x1234, 0x5678, &mut state);
        assert_eq!(ret, 0x5678);
        assert_eq!((state.enabled, state.a, state.b), (1, 0x1234, 0x5678));
    }

    #[test]
    fn r612dq_453550_indexes_signed_word_table_and_returns_callee_u64() {
        assert_eq!(R612DQ_CALLS[27], &[(12, 0x4534F0), (33, 0x530080)]);
        for i in 0..7 {
            assert_eq!(R612DQ_5B0798_I16[i], R612DQ_5B0798_I16[0], "dump {i}");
        }
        assert_eq!(
            R612DQ_5B0798_I16[0],
            [322, 339, 334, 0, -27016, 103, -26976, 103, -26808, 103, -26796, 103]
        );
        let mut seen = (0u32, 0u32);
        let ret = r612dq_453550(
            0x1234,
            |a| {
                seen.0 = a;
                1
            },
            |addr| {
                seen.1 = addr;
                R612DQ_5B0798_I16[0][1]
            },
            |word| {
                assert_eq!(word, 339);
                0x1234_5678_9ABC_DEF0u64
            },
        );
        assert_eq!(seen, (0x1234, 0x5B0798 + 2));
        assert_eq!(ret, 0x1234_5678_9ABC_DEF0);
        let mut seen_neg = 0u32;
        let ret = r612dq_453550(
            0,
            |_| 4,
            |_| R612DQ_5B0798_I16[0][4],
            |word| {
                seen_neg = word;
                0
            },
        );
        assert_eq!(seen_neg, (-27016i32) as u32);
        assert_eq!(ret, 0);
    }
}
