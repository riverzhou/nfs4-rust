//! Round 615 Batch ES -- dump-numeric alignment of 14 functions (65..71 B).
//!
//! Evidence is taken only from the seven sparse, ranges-mapped read-only
//! dumps through `tools/research/dump_align_kit.py` (`pairfinal`,
//! `gstatecheck`, `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`,
//! `pause`; never indexed by VA) plus `docs/data/pairfinal_state.json` for
//! the camera vector bits.  All 14 bodies are byte-identical in 7/7 dumps
//! (`kit.code_pin(ea,size)`), and all 25 direct `call rel32` targets below
//! are decoded from the dumped bytes.  No image or perceptual metric is used.
//!
//! Callers are 2 per function.  External callees are injected as closures so
//! the dumped register/stack contract and global thresholds can be asserted
//! without executing game data.  The per-dump arrays preserve real snapshot
//! differences (dialog has 7C8B64=0, 661A64=0, 5C3934=5, zero racer table;
//! pause has 5CEFDC=1 before the write under test; driver ASLR pointers vary).
//!
//! | # | EA | size | dumped shape |
//! |---|---|---|---|
//! | 1 | 0x0042E420 | 65 | dword_5CEFDC=0; if dword_5CEA70==3 call 420C20; 54A5F0(eax=0x78); if byte_5AEBF1: 41F4C0(eax=0,edx=7C3CFC) |
//! | 2 | 0x004C2820 | 65 | 8 calls in fixed order; copy 741D74->5C3930 and 741D78->5C3934 after call 4; return call 8 |
//! | 3 | 0x004EDBA0 | 66 | p=[9E801C](); v0=[p+0x30]; byte[v0+0xc]&1 -> 3; if byte[v0+0x1c]&1==0 call 4010E0("Cannot support texture type"); -> 7 |
//! | 4 | 0x00506050 | 66 | if 8288B8!=0: count=8288B4; if count==0 return 505FF0(); count-=8288BC; if <=0 call 505FF0(); return 505400(); else return entry EAX |
//! | 5 | 0x00431860 | 67 | byte[a1]=0; [a1+0x20]=0; if [a1+0x24]!=0: 545B30([a1+0x24]), [a1+0x24]=0; return 545B30(a1) |
//! | 6 | 0x0046CEA0 | 67 | edx=(b66<<16)|0xFF000000|(b65<<8)|b64 from 7C8B64..66; call 469170(eax=3,edx) |
//! | 7 | 0x0052ADF0 | 67 | for i<661A64: 898AD4[i]=0; 898B14=0; return 52AF70() |
//! | 8 | 0x00546E80 | 67 | a3(eax)>0: for i: dst[i]=src[i]+add[i] (3 f32); return src+12*count |
//! | 9 | 0x0058A349 | 67 | cached call ptr 5CAB9C; 0 -> 589CF8("lineDeallocateCall",&slot), fail -> -1 and return HR; -1 -> 0x80000049; else call ptr(a1) |
//! | 10 | 0x00473990 | 68 | if a1!=0: 4FC9D0(1), sprintf(dst,"%sCars",..); else 4FC9D0(4), sprintf(dst,"%s",..) |
//! | 11 | 0x0055DE60 | 69 | slot=9EDAF0+104*(a1&0x1F); if slot!=0: 56E3A0(slot+0x1C,0x55CEB0); if obj: byte[obj+0x11]=a2; return 55D0D0(obj) |
//! | 12 | 0x0044F170 | 70 | cdecl 5 args; dead local increments; return arg5 ([ebp+0x18]) |
//! | 13 | 0x0052D420 | 70 | return 296*a1(eax)+12*a2(edx)+368+16*a3(ebx) |
//! | 14 | 0x004A33E0 | 71 | return a1 && (byte[a1+0x1F8]&4) && dword_7C4BEC>1 && word_8264FC[dword[a1+0x1E8]]!=0 |

#![allow(dead_code)]

/// Dump order used by every `R615ES_*` per-dump array.
pub const R615ES_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// Entry EA, body size, SHA-256 and FNV-1a of the dumped code bytes (identical 7/7).
pub const R615ES_EAS: [u32; 14] = [
    0x0042E420, 0x004C2820, 0x004EDBA0, 0x00506050, 0x00431860, 0x0046CEA0, 0x0052ADF0, 0x00546E80,
    0x0058A349, 0x00473990, 0x0055DE60, 0x0044F170, 0x0052D420, 0x004A33E0,
];

pub const R615ES_SIZES: [u16; 14] = [65, 65, 66, 66, 67, 67, 67, 67, 67, 68, 69, 70, 70, 71];

pub const R615ES_CODE_SHA256: [&str; 14] = [
    "92b35c496dc6ad71419d49660096209c893fc380ae6abfb12ce606f87f33471d",
    "a3d75ea3c94094b31db88441ae7da197710747d562c504b15c8d2fac9d5c07b6",
    "e3182caebd133f9bfe573f5fedd2ba38f92b2248d5bceaf33761a581e968609a",
    "0b8f7585655720e5af87350ed74bc8f03fb5a517b285878e79a218335fd0b715",
    "eab7b78d7095d5ed5b43635c186f5d04cc1ddc37cfc00731e5ab6da8c4b16288",
    "1f410d7f0128d14f396964f599d3a2ca64f05ba8c4f5af8e8617fa560e7ba560",
    "a7eed0172ccb781c461b07b36bd95f75472838ab615a50872ed3133f9107e9c5",
    "23974a1ae8d584c7fa7530f76cea0a6734b145147fb1ec052a2b209692986806",
    "1f0c8aed80a30014d65c7b05c4c47ab43fbf67baec36db8eb3ddf187ddac6ce7",
    "a44d705dbbe4407e8620c6e04f193520054826cf7200e0ea4a95974415049d7b",
    "07f3a86006d2679a26f13dd5acafa6e078a308e3cd603875015e6cbce5cb0239",
    "3b9244be016bd27dc81504e9c3664c87912c23937f698a3c5e3565a45bed4509",
    "004272584fa095d4c91239c6bd52584e4c313969716743aa7951e0ed6a98c1ba",
    "000567f8bc13b904a33e129fbf3de64156bc7176e9baa662d729208b9587963c",
];

pub const R615ES_CODE_FNV64: [u64; 14] = [
    0xCE1889412EB03B6A,
    0x67AF6550C309B1A1,
    0xCA3B388818688EB0,
    0xD3442362A4F75E4A,
    0xA0644D0276618E25,
    0x1295FD393E7DAE61,
    0x2BDC770A82B3219E,
    0x110A1A63DD2756E1,
    0x82456FC0DC0C3847,
    0xD22C82D0125ACEC6,
    0x8CF609F0CB001B7C,
    0xC339713170CD9ECC,
    0x91F07ACF9EDB935D,
    0xE56E1B795B21B7B4,
];

/// Dumped bodies in EA order (7/7 identical).  Their total is 945 bytes.
pub const R615ES_CODE: [&[u8]; 14] = [
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x31, 0xD2, 0x8B, 0x0D, 0x70, 0xEA, 0x5C, 0x00, 0x89, 0x15,
        0xDC, 0xEF, 0x5C, 0x00, 0x83, 0xF9, 0x03, 0x75, 0x05, 0xE8, 0xE3, 0x27, 0xFF, 0xFF, 0xB8,
        0x78, 0x00, 0x00, 0x00, 0xE8, 0xA9, 0xC1, 0x11, 0x00, 0x80, 0x3D, 0xF1, 0xEB, 0x5A, 0x00,
        0x00, 0x74, 0x0D, 0x8B, 0x15, 0xFC, 0x3C, 0x7C, 0x00, 0x31, 0xC0, 0xE8, 0x63, 0x10, 0xFF,
        0xFF, 0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0xE8, 0x28, 0xB0, 0xFD, 0xFF, 0xE8, 0x43, 0xDC, 0xF5, 0xFF, 0xE8, 0x7E,
        0xDE, 0xF5, 0xFF, 0xE8, 0x59, 0xA2, 0x02, 0x00, 0xA1, 0x74, 0x1D, 0x74, 0x00, 0xA3, 0x30,
        0x39, 0x5C, 0x00, 0xA1, 0x78, 0x1D, 0x74, 0x00, 0xA3, 0x34, 0x39, 0x5C, 0x00, 0xE8, 0x00,
        0xF2, 0xFF, 0xFF, 0xE8, 0x4B, 0xF6, 0xFF, 0xFF, 0xE8, 0x16, 0x1C, 0x07, 0x00, 0xE8, 0x11,
        0x1D, 0x07, 0x00, 0x5D, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0xFF, 0x15, 0x1C, 0x80, 0x9E, 0x00, 0x89,
        0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x30, 0xF6, 0x40, 0x0C, 0x01, 0x75, 0x1A, 0xF6,
        0x40, 0x1C, 0x01, 0x75, 0x0D, 0x68, 0x76, 0xA2, 0x59, 0x00, 0xE8, 0x13, 0x35, 0xF1, 0xFF,
        0x83, 0xC4, 0x04, 0xB8, 0x07, 0x00, 0x00, 0x00, 0xEB, 0x05, 0xB8, 0x03, 0x00, 0x00, 0x00,
        0x89, 0xEC, 0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x55, 0x89, 0xE5, 0x83, 0x3D, 0xB8, 0x88, 0x82, 0x00, 0x00, 0x74, 0x30, 0x8B,
        0x0D, 0xB4, 0x88, 0x82, 0x00, 0x85, 0xC9, 0x75, 0x09, 0xE8, 0x83, 0xFF, 0xFF, 0xFF, 0x5D,
        0x59, 0x5B, 0xC3, 0xA1, 0xBC, 0x88, 0x82, 0x00, 0x89, 0xCB, 0x29, 0xC3, 0x89, 0x1D, 0xB4,
        0x88, 0x82, 0x00, 0x85, 0xDB, 0x7F, 0x05, 0xE8, 0x67, 0xFF, 0xFF, 0xFF, 0xE8, 0x72, 0xF3,
        0xFF, 0xFF, 0x5D, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xC6, 0x00, 0x00,
        0x8B, 0x45, 0xFC, 0xC7, 0x40, 0x20, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0x83, 0x78,
        0x24, 0x00, 0x74, 0x15, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x24, 0xE8, 0xA3, 0x42, 0x11, 0x00,
        0x8B, 0x45, 0xFC, 0xC7, 0x40, 0x24, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xE8, 0x91,
        0x42, 0x11, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x31, 0xC0, 0xA0, 0x66, 0x8B, 0x7C, 0x00, 0x89,
        0xC2, 0x31, 0xC0, 0xC1, 0xE2, 0x10, 0xA0, 0x65, 0x8B, 0x7C, 0x00, 0x81, 0xCA, 0x00, 0x00,
        0x00, 0xFF, 0xC1, 0xE0, 0x08, 0x09, 0xC2, 0x31, 0xC0, 0xA0, 0x64, 0x8B, 0x7C, 0x00, 0x09,
        0xC2, 0x89, 0x55, 0xFC, 0x8B, 0x55, 0xFC, 0xB8, 0x03, 0x00, 0x00, 0x00, 0xE8, 0x92, 0xC2,
        0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x31, 0xD2, 0x89, 0x55, 0xFC, 0xEB,
        0x06, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x3B, 0x05, 0x64, 0x1A, 0x66,
        0x00, 0x7D, 0x0E, 0x8B, 0x45, 0xFC, 0x31, 0xF6, 0x89, 0x34, 0x85, 0xD4, 0x8A, 0x89, 0x00,
        0xEB, 0xE1, 0x31, 0xFF, 0x89, 0x3D, 0x14, 0x8B, 0x89, 0x00, 0xE8, 0x44, 0x01, 0x00, 0x00,
        0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0xC3,
    ],
    &[
        0x56, 0x57, 0x89, 0xC6, 0x89, 0xDF, 0x89, 0xD0, 0x85, 0xF6, 0x7E, 0x34, 0x89, 0xCB, 0x89,
        0xFA, 0xD9, 0x00, 0xD8, 0x02, 0xD9, 0x40, 0x04, 0xD8, 0x42, 0x04, 0xD9, 0x40, 0x08, 0xD8,
        0x42, 0x08, 0xD9, 0xCA, 0x8D, 0x40, 0x0C, 0xD9, 0x1B, 0xD9, 0x5B, 0x04, 0xD9, 0x5B, 0x08,
        0x83, 0xC1, 0x0C, 0x4E, 0x75, 0xD9, 0x8D, 0x80, 0x00, 0x00, 0x00, 0x00, 0x8D, 0x92, 0x00,
        0x00, 0x00, 0x00, 0x90, 0x5F, 0x5E, 0xC3,
    ],
    &[
        0x83, 0x3D, 0x9C, 0xAB, 0x5C, 0x00, 0x00, 0x75, 0x1F, 0x68, 0x9C, 0xAB, 0x5C, 0x00, 0x68,
        0xD0, 0x98, 0x5C, 0x00, 0xE8, 0x97, 0xF9, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x0C, 0xC7, 0x05,
        0x9C, 0xAB, 0x5C, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xEB, 0x18, 0x83, 0x3D, 0x9C, 0xAB, 0x5C,
        0x00, 0xFF, 0xB8, 0x49, 0x00, 0x00, 0x80, 0x74, 0x0A, 0xFF, 0x74, 0x24, 0x04, 0xFF, 0x15,
        0x9C, 0xAB, 0x5C, 0x00, 0xC2, 0x04, 0x00,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x83, 0x7D, 0xF8,
        0x00, 0x74, 0x12, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xE8, 0x24, 0x90, 0x08, 0x00, 0x50, 0x68,
        0xEC, 0x44, 0x59, 0x00, 0xEB, 0x10, 0xB8, 0x04, 0x00, 0x00, 0x00, 0xE8, 0x12, 0x90, 0x08,
        0x00, 0x50, 0x68, 0xF3, 0x44, 0x59, 0x00, 0x8B, 0x45, 0xFC, 0x50, 0xE8, 0xB3, 0x24, 0x0D,
        0x00, 0x83, 0xC4, 0x0C, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x51, 0x89, 0xC3, 0x89, 0xD1, 0x89, 0xC2, 0x83, 0xE2, 0x1F, 0x8D, 0x04, 0x95, 0x00,
        0x00, 0x00, 0x00, 0x29, 0xD0, 0xC1, 0xE0, 0x02, 0x01, 0xD0, 0x8B, 0x15, 0xF0, 0xDA, 0x9E,
        0x00, 0xC1, 0xE0, 0x03, 0x01, 0xD0, 0x75, 0x03, 0x59, 0x5B, 0xC3, 0xBA, 0xB0, 0xCE, 0x55,
        0x00, 0x83, 0xC0, 0x1C, 0xE8, 0x0A, 0x05, 0x01, 0x00, 0x85, 0xC0, 0x74, 0xEC, 0x88, 0x48,
        0x11, 0xE8, 0x2E, 0xF2, 0xFF, 0xFF, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x8B, 0x45, 0x08, 0x89, 0x45, 0xEC, 0x8B, 0x45, 0xEC,
        0xFF, 0x45, 0xEC, 0x8B, 0x45, 0x0C, 0x89, 0x45, 0xF0, 0x8B, 0x45, 0xF0, 0xFF, 0x45, 0xF0,
        0x8B, 0x45, 0x10, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF4, 0xFF, 0x45, 0xF4, 0x8B, 0x45, 0x14,
        0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x8B, 0x45, 0x18, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x89, 0x5D, 0xFC,
        0x8B, 0x55, 0xF4, 0x8D, 0x1C, 0xD5, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD3, 0xC1, 0xE3, 0x02,
        0x01, 0xD3, 0xC1, 0xE3, 0x03, 0x8B, 0x55, 0xF8, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00,
        0x29, 0xD0, 0xC1, 0xE0, 0x02, 0x8D, 0x93, 0x70, 0x01, 0x00, 0x00, 0x01, 0xC2, 0x8B, 0x45,
        0xFC, 0xC1, 0xE0, 0x04, 0x01, 0xD0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x74, 0x32,
        0x8B, 0x45, 0xFC, 0xF6, 0x80, 0xF8, 0x01, 0x00, 0x00, 0x04, 0x74, 0x26, 0x83, 0x3D, 0xEC,
        0x4B, 0x7C, 0x00, 0x01, 0x7E, 0x1D, 0x8B, 0x45, 0xFC, 0x8B, 0x80, 0xE8, 0x01, 0x00, 0x00,
        0x66, 0x83, 0x3C, 0x45, 0xFC, 0x64, 0x82, 0x00, 0x00, 0x74, 0x09, 0xB8, 0x01, 0x00, 0x00,
        0x00, 0x89, 0xEC, 0x5D, 0xC3, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
];

/// Direct `call rel32` instructions as `(offset-in-body, target)`; 25 total.
pub const R615ES_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[(24, 0x00420C20), (34, 0x0054A5F0), (56, 0x0041F4C0)],
    &[
        (3, 0x0049D850),
        (8, 0x00420470),
        (13, 0x004206B0),
        (18, 0x004ECA90),
        (43, 0x004C1A50),
        (48, 0x004C1EA0),
        (53, 0x00534470),
        (58, 0x00534570),
    ],
    &[(40, 0x004010E0)],
    &[(24, 0x00505FF0), (52, 0x00505FF0), (57, 0x00505400)],
    &[(40, 0x00545B30), (58, 0x00545B30)],
    &[(57, 0x00469170)],
    &[(55, 0x0052AF70)],
    &[],
    &[(19, 0x00589CF8)],
    &[(23, 0x004FC9D0), (41, 0x004FC9D0), (56, 0x00545E80)],
    &[(49, 0x0056E3A0), (61, 0x0055D0D0)],
    &[],
    &[],
    &[],
];

// ---------------------------------------------------------------------------
// Dump-observed globals and thresholds (7 values in R615ES_DUMPS order).
// ---------------------------------------------------------------------------

/// dword_5CEFDC: written to 0 by sub_42E420; 1 in pause before that write.
pub const R615ES_DWORD_5CEFDC: [u32; 7] = [0, 0, 0, 0, 0, 0, 1];
/// dword_5CEA70: 2 in six dumps, 1 in dialog; never 3 in these snapshots.
pub const R615ES_DWORD_5CEA70: [u32; 7] = [2, 2, 2, 2, 2, 1, 2];
/// byte_5AEBF1: 1 in 7/7 dumps, so sub_42E420 takes the 41F4C0 path.
pub const R615ES_BYTE_5AEBF1: [u8; 7] = [1; 7];
/// dword_7C3CFC: passed in EDX to sub_41F4C0; 5x100 then 2x97.
pub const R615ES_I32_7C3CFC: [i32; 7] = [100, 100, 100, 100, 100, 97, 97];

/// dword_741D74 copied to dword_5C3930 after the first four calls.
pub const R615ES_DWORD_741D74: [u32; 7] = [16; 7];
/// dword_741D78 copied to dword_5C3934 after the first four calls.
pub const R615ES_DWORD_741D78: [u32; 7] = [1; 7];
/// Initial dword_5C3930 in the dumps.
pub const R615ES_DWORD_5C3930: [u32; 7] = [16; 7];
/// Initial dword_5C3934; dialog starts at 5 and is overwritten with 1.
pub const R615ES_DWORD_5C3934: [u32; 7] = [1, 1, 1, 1, 1, 5, 1];

/// [0x9E801C]: `_THRASH_about@0` entry in nfs4_thrash_driver.dll, per dump.
pub const R615ES_ABOUT_FN_PTR_9E801C: [u32; 7] = [
    0x71291130, 0x734E1890, 0x734E1890, 0x734E1890, 0x734E1890, 0x73200EA0, 0x73200EA0,
];
/// Pointer returned by `_THRASH_about` (read from the driver return global chain).
pub const R615ES_ABOUT_RETURNED: [u32; 7] = [
    0x04709500, 0x0BC08F60, 0x0BAD7980, 0x07AEA898, 0x07AB69C8, 0x0722AF18, 0x00AC2110,
];
/// First dword at the returned about structure: 0x44334438 in 7/7 dumps.
pub const R615ES_ABOUT_TAG0: [u32; 7] = [0x44334438; 7];
/// dword[about+0x30] consumed by sub_4EDBA0 as `v0`.
pub const R615ES_ABOUT_CAPS_PTR: [u32; 7] = [
    0x04721318, 0x00CE0300, 0x00D315E0, 0x00B4E120, 0x00D7D780, 0x00AEBC38, 0x00AFC760,
];
/// byte[caps+0xc] & 1: 1 in 7/7, hence sub_4EDBA0 returns 3 in every dump.
pub const R615ES_CAPS_BYTE_0C: [u8; 7] = [1; 7];
/// byte[caps+0x1c] & 1: 1 in 7/7, so the 0x59A276 error call is not taken.
pub const R615ES_CAPS_BYTE_1C: [u8; 7] = [1; 7];
/// String pushed by the error call at +40; also at dump VA 0x0059A276.
pub const R615ES_STRING_59A276: &[u8] = b"Cannot support texture type";
/// VA of that C string.
pub const R615ES_STRING_PTR_59A276: u32 = 0x0059_A276;

/// Globals read by sub_506050; all zero in 7/7 dumps -> early return of entry EAX.
pub const R615ES_DWORD_8288B8: [u32; 7] = [0; 7];
pub const R615ES_DWORD_8288B4: [u32; 7] = [0; 7];
pub const R615ES_DWORD_8288BC: [u32; 7] = [0; 7];

/// Four bytes at 0x7C8B64 (b64,b65,b66,unused b67); dialog is all zero.
pub const R615ES_BYTES_7C8B64: [[u8; 4]; 7] = [
    [0xC8, 0xA0, 0xA0, 0xFF],
    [0xC8, 0xA0, 0xA0, 0xFF],
    [0xC8, 0xA0, 0xA0, 0xFF],
    [0xC8, 0xA0, 0xA0, 0xFF],
    [0xC8, 0xA0, 0xA0, 0xFF],
    [0x00, 0x00, 0x00, 0x00],
    [0xC8, 0xA0, 0xA0, 0xFF],
];
/// EDX produced by sub_46CEA0: 0xFFA0A0C8 x6, 0xFF000000 in dialog.
pub const R615ES_ARG_7C8B64: [u32; 7] = [
    0xFFA0A0C8, 0xFFA0A0C8, 0xFFA0A0C8, 0xFFA0A0C8, 0xFFA0A0C8, 0xFF000000, 0xFFA0A0C8,
];

/// dword_661A64: 8 in six dumps, 0 in dialog.
pub const R615ES_I32_661A64: [i32; 7] = [8, 8, 8, 8, 8, 0, 8];
/// First eight dwords at 0x898AD4 before sub_52ADF0 clears them (dialog all zero).
pub const R615ES_DWORD_898AD4_FIRST8: [[u32; 8]; 7] = [
    [
        0x00666964, 0x00665E90, 0x006653BC, 0x006648E8, 0x00663E14, 0x00663340, 0x0066286C,
        0x00661D98,
    ],
    [
        0x00666964, 0x00665E90, 0x006653BC, 0x006648E8, 0x00663E14, 0x00663340, 0x0066286C,
        0x00661D98,
    ],
    [
        0x00666964, 0x00665E90, 0x006653BC, 0x006648E8, 0x00663E14, 0x00663340, 0x0066286C,
        0x00661D98,
    ],
    [
        0x00666964, 0x00665E90, 0x006653BC, 0x006648E8, 0x00663E14, 0x00663340, 0x0066286C,
        0x00661D98,
    ],
    [
        0x00666964, 0x00665E90, 0x006653BC, 0x006648E8, 0x00663E14, 0x00663340, 0x0066286C,
        0x00661D98,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00666964, 0x00665E90, 0x006653BC, 0x006648E8, 0x00663E14, 0x00663340, 0x0066286C,
        0x00661D98,
    ],
];
/// dword_898B14 before sub_52ADF0 writes 0: 8 in six dumps, 0 in dialog.
pub const R615ES_DWORD_898B14: [u32; 7] = [8, 8, 8, 8, 8, 0, 8];

/// dword_9EDAF0 base pointer of the 32 x 104-byte bucket array.
pub const R615ES_DWORD_9EDAF0: [u32; 7] = [
    0x1BC30000, 0x1BB60000, 0x1BB60000, 0x1BB70000, 0x1BB50000, 0x1BCB0000, 0x18FA0000,
];
/// EDX callback passed to sub_56E3A0 by sub_55DE60.
pub const R615ES_CALLBACK_55CEB0: u32 = 0x0055_CEB0;

/// Format strings read by sub_473990, cstr at 0x005944EC / 0x005944F3 in 7/7 dumps.
pub const R615ES_STRING_5944EC: &[u8] = b"%sCars";
pub const R615ES_STRING_5944F3: &[u8] = b"%s";
pub const R615ES_FMT_PTR_5944EC: u32 = 0x0059_44EC;
pub const R615ES_FMT_PTR_5944F3: u32 = 0x0059_44F3;
/// `sub_4FC9D0(1)` -> [0x5BD2DC+4] = 0x59BAA6, cstr "SaveData\\".
pub const R615ES_PTR_5BD2DC_1: [u32; 7] = [0x0059BAA6; 7];
pub const R615ES_PTR_5BD2DC_4: [u32; 7] = [0x0059BACB; 7];
pub const R615ES_STRING_5BD2DC_1: &[u8] = b"SaveData\\";
pub const R615ES_STRING_5BD2DC_4: &[u8] = b"Data\\Cars\\";

/// Cached function-pointer slot read/written by sub_58A349; 0 in 7/7 dumps.
pub const R615ES_DWORD_5CAB9C: [u32; 7] = [0; 7];
/// Name passed to sub_589CF8; cstr at this VA is "lineDeallocateCall" in 7/7.
pub const R615ES_NAME_PTR_5C98D0: u32 = 0x005C_98D0;
pub const R615ES_STRING_5C98D0: &[u8] = b"lineDeallocateCall";
/// HRESULT returned when the cached slot is the -1 lookup-failure sentinel.
pub const R615ES_E_FAIL_80000049: i32 = 0x8000_0049u32 as i32;

/// dword_7C4BEC: signed threshold in sub_4A33E0; 0 in 7/7 dumps (not > 1).
pub const R615ES_I32_7C4BEC: [i32; 7] = [0; 7];
/// First 16 words at 0x8264FC; index 8 is 1, everything before it is 0.
pub const R615ES_WORD_8264FC_FIRST16: [[u16; 16]; 7] = [
    [0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0],
];
/// dword_661A88[0]: pointer to racer 0; dialog has no racers (0).
pub const R615ES_RACER0_PTR_661A88: [u32; 7] = [
    0x00661D98, 0x00661D98, 0x00661D98, 0x00661D98, 0x00661D98, 0x00000000, 0x00661D98,
];
/// dword[racer0+0x1E8] (word_8264FC index): 0 in the six live dumps.
pub const R615ES_RACER0_INDEX_1E8: [u32; 7] = [0; 7];
/// byte[racer0+0x1F8]: 0x05 (bit 2 / 4 set) in six live dumps, absent in dialog.
pub const R615ES_RACER0_FLAGS_1F8: [u8; 7] = [5, 5, 5, 5, 5, 0, 5];
/// byte[racer+0x1F8] for the first eight racer pointers (dialog all zero).
pub const R615ES_RACER_FLAGS_1F8_FIRST8: [[u8; 8]; 7] = [
    [5, 11, 11, 11, 11, 11, 11, 11],
    [5, 11, 11, 11, 11, 11, 11, 11],
    [5, 11, 11, 11, 11, 11, 11, 11],
    [5, 11, 11, 11, 11, 11, 11, 11],
    [5, 11, 11, 11, 11, 11, 11, 11],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [5, 11, 11, 11, 11, 11, 11, 11],
];

/// pairfinal_state.json camera_pose[0].position bits; found verbatim at
/// pairfinal dump VA 0x0066183C (bf7e9fc2 700e0a41 d1648042).
pub const R615ES_CAMERA_POSITION_BITS: [u32; 3] = [0xC29F7EBF, 0x410A0E70, 0x428064D1];
/// camera_pose[0].forward bits; pairfinal dump VA 0x0065AD54.
pub const R615ES_CAMERA_FORWARD_BITS: [u32; 3] = [0x3F4DB800, 0xBE013000, 0xBF14E200];
/// camera_pose[0].right bits; pairfinal dump VA 0x0065AD3C.
pub const R615ES_CAMERA_RIGHT_BITS: [u32; 3] = [0xBF161377, 0x34C80000, 0xBF4F5E14];

/// sub_4C2820's ordered direct helpers (8 calls).
pub const R615ES_HELPERS_4C2820: [u32; 8] = [
    0x0049D850, 0x00420470, 0x004206B0, 0x004ECA90, 0x004C1A50, 0x004C1EA0, 0x00534470, 0x00534570,
];

/// Decode the `call rel32` target at `off` in a dumped body.
pub fn r615es_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let end = off.checked_add(5)?;
    if code.get(off..end)?.first() != Some(&0xE8) {
        return None;
    }
    let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
    Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
}

// ===========================================================================
// Function bodies (target list order).
// ===========================================================================

/// `sub_42E420` @ 0x0042E420: zero dword_5CEFDC; if dword_5CEA70==3 call
/// 0x420C20; call 0x54A5F0 with EAX=0x78 (its `mov edx,eax` at entry makes
/// the argument EAX, fixing the decompiler's EBX attribution).  If
/// byte_5AEBF1 != 0 (true in 7/7 dumps) call 0x41F4C0 with EAX=0,
/// EDX=dword_7C3CFC and return its EAX; otherwise return 54A5F0's EAX.
pub fn r615es_42e420(
    dword_5cea70: u32,
    byte_5aebf1: u8,
    dword_7c3cfc: i32,
    dword_5cefdc: &mut u32,
    call_420c20: impl FnOnce(),
    call_54a5f0: impl FnOnce(u32) -> i32,
    call_41f4c0: impl FnOnce(u32, i32) -> i32,
) -> i32 {
    *dword_5cefdc = 0;
    if dword_5cea70 == 3 {
        call_420c20();
    }
    let baseline = call_54a5f0(0x78);
    if byte_5aebf1 != 0 {
        call_41f4c0(0, dword_7c3cfc)
    } else {
        baseline
    }
}

/// `sub_4C2820` @ 0x004C2820: calls 0x49D850, 0x420470, 0x4206B0, 0x4ECA90
/// (all with no explicit arguments set by this body), then copies
/// dword_741D74 -> dword_5C3930 and dword_741D78 -> dword_5C3934, then calls
/// 0x4C1A50, 0x4C1EA0, 0x534470, 0x534570.  Returns EAX from the last call;
/// the dumped values 16 and 1 overwrite every initial state (dialog 5 -> 1).
pub fn r615es_4c2820(
    dword_741d74: u32,
    dword_741d78: u32,
    dword_5c3930: &mut u32,
    dword_5c3934: &mut u32,
    mut call: impl FnMut(u32) -> i32,
) -> i32 {
    for &target in &R615ES_HELPERS_4C2820[..4] {
        call(target);
    }
    *dword_5c3930 = dword_741d74;
    *dword_5c3934 = dword_741d78;
    let mut result = 0;
    for &target in &R615ES_HELPERS_4C2820[4..] {
        result = call(target);
    }
    result
}

/// `sub_4EDBA0` @ 0x004EDBA0: call dword ptr [0x9E801C] (`_THRASH_about@0`),
/// v0 = dword[ret+0x30]; if byte[v0+0xc]&1 return 3; if byte[v0+0x1c]&1==0
/// call sub_4010E0(0x59A276 "Cannot support texture type"); return 7.
/// The dump chain gives v0 at R615ES_ABOUT_CAPS_PTR with 0xc=0x1c=1 in 7/7,
/// so the dumped return is 3 and the error path is never taken.
pub fn r615es_4edba0(
    about: impl FnOnce() -> u32,
    field_30: impl FnOnce(u32) -> u32,
    byte_0c: impl FnOnce(u32) -> u8,
    byte_1c: impl FnOnce(u32) -> u8,
    call_4010e0: impl FnOnce(u32),
) -> i32 {
    let p = about();
    let v0 = field_30(p);
    if byte_0c(v0) & 1 != 0 {
        return 3;
    }
    if byte_1c(v0) & 1 == 0 {
        call_4010e0(R615ES_STRING_PTR_59A276);
    }
    7
}

/// `sub_506050` @ 0x00506050: if dword_8288B8==0 return entry EAX (the
/// `je` at +12 goes to the epilogue with EAX untouched; Hex-Rays shows an
/// uninitialised `result` here).  Otherwise count=dword_8288B4; count==0
/// returns sub_505FF0()'s EAX; else new=count-dword_8288BC, store it, and
/// if new (signed) <= 0 call 505FF0() (result ignored), finally return
/// sub_505400()'s EAX.  All three dump globals are 0 in 7/7 dumps.
pub fn r615es_506050(
    eax_in: u32,
    dword_8288b8: u32,
    dword_8288b4: &mut u32,
    dword_8288bc: u32,
    call_505ff0: impl FnOnce() -> i32,
    call_505400: impl FnOnce() -> i32,
) -> i32 {
    if dword_8288b8 == 0 {
        return eax_in as i32;
    }
    let old = *dword_8288b4;
    if old == 0 {
        return call_505ff0();
    }
    let new = old.wrapping_sub(dword_8288bc);
    *dword_8288b4 = new;
    if (new as i32) <= 0 {
        call_505ff0();
    }
    call_505400()
}

/// `sub_431860` @ 0x00431860: EAX=a1 is a usercall pointer (decompiler's
/// `__usercall`).  Zero byte[a1] and dword[a1+0x20]; if dword[a1+0x24]!=0
/// call sub_545B30(dword[a1+0x24]) and clear +0x24; then always call
/// sub_545B30(a1) and return its EAX.  Both calls pass the pointer in EAX
/// (bytes at +40/+58 load EAX from [a1+0x24] / [a1]).
pub fn r615es_431860(
    a1: u32,
    byte_0: &mut u8,
    dword_20: &mut u32,
    dword_24: &mut u32,
    mut call_545b30: impl FnMut(u32) -> i32,
) -> i32 {
    *byte_0 = 0;
    *dword_20 = 0;
    if *dword_24 != 0 {
        let old = *dword_24;
        call_545b30(old);
        *dword_24 = 0;
    }
    call_545b30(a1)
}

/// Build the EDX color word of `sub_46CEA0`: b66<<16 | 0xFF000000 | b65<<8 | b64.
pub const fn r615es_46cea0_arg(b64: u8, b65: u8, b66: u8) -> u32 {
    ((b66 as u32) << 16) | 0xFF00_0000 | ((b65 as u32) << 8) | (b64 as u32)
}

/// `sub_46CEA0` @ 0x0046CEA0: reads bytes at 0x7C8B66, 0x7C8B65, 0x7C8B64
/// in that order, ORs alpha 0xFF into the top byte, then calls
/// `sub_469170(eax=3, edx=color)`.  Dumped bytes are C8 A0 A0 (6 dumps) or
/// 00 00 00 (dialog); the call returns the callee's EAX.
pub fn r615es_46cea0(b64: u8, b65: u8, b66: u8, call_469170: impl FnOnce(u32, u32) -> i32) -> i32 {
    let color = r615es_46cea0_arg(b64, b65, b66);
    call_469170(3, color)
}

/// `sub_52ADF0` @ 0x0052ADF0: for i in 0..dword_661A64 (signed `<`) set
/// dword_898AD4[i]=0; then dword_898B14=0; return sub_52AF70()'s EAX.
/// dword_661A64 is 8 in six dumps and 0 in dialog; 898AD4 is already zero
/// in dialog and holds eight racer pointers otherwise.
pub fn r615es_52adf0(
    dword_661a64: i32,
    table_898ad4: &mut [u32],
    dword_898b14: &mut u32,
    call_52af70: impl FnOnce() -> i32,
) -> i32 {
    if dword_661a64 > 0 {
        let n = dword_661a64 as usize;
        assert!(table_898ad4.len() >= n);
        for slot in &mut table_898ad4[..n] {
            *slot = 0;
        }
    }
    *dword_898b14 = 0;
    call_52af70()
}

/// `sub_546E80` @ 0x00546E80: register contract is EAX=count (a3), EDX=src
/// (a2), ECX=dst (a1), EBX=addend (a4), confirmed by bytes `mov esi,eax;
/// mov edi,ebx; mov eax,edx; mov ebx,ecx`.  For count>0 and i in 0..count:
/// dst[i][0..3] = src[i][0..3] + addend[i][0..3] (3 f32).  Returns the
/// advanced EAX = src + 12*count; for count<=0 (`jle`) returns src unchanged.
pub fn r615es_546e80(
    src_base: u32,
    dst: &mut [[f32; 3]],
    src: &[[f32; 3]],
    addend: &[[f32; 3]],
    count: i32,
) -> u32 {
    if count <= 0 {
        return src_base;
    }
    let n = count as usize;
    assert!(dst.len() >= n && src.len() >= n && addend.len() >= n);
    for i in 0..n {
        for c in 0..3 {
            dst[i][c] = src[i][c] + addend[i][c];
        }
    }
    src_base.wrapping_add((n as u32).wrapping_mul(12))
}

/// `sub_58A349` @ 0x0058A349: cached pointer slot dword_5CAB9C.  If slot==0
/// call sub_589CF8(name=a0x005C98D0 "lineDeallocateCall", out=&slot) which
/// returns HRESULT and writes the resolved pointer; a non-zero HRESULT sets
/// slot=-1 and returns the HRESULT.  In the common path: slot==-1 returns
/// 0x80000049; otherwise call slot(a1) and return its EAX.  Slot is 0 and
/// the name string is "lineDeallocateCall" in 7/7 dumps.
pub fn r615es_58a349(
    slot_5cab9c: &mut u32,
    a1: u32,
    resolve_line_deallocate: impl FnOnce(u32, &mut u32) -> i32,
    call_resolved: impl FnOnce(u32, u32) -> i32,
) -> i32 {
    if *slot_5cab9c == 0 {
        let hr = resolve_line_deallocate(R615ES_NAME_PTR_5C98D0, slot_5cab9c);
        if hr != 0 {
            *slot_5cab9c = 0xFFFF_FFFF;
            return hr;
        }
    }
    let ptr = *slot_5cab9c;
    if ptr == 0xFFFF_FFFF {
        return R615ES_E_FAIL_80000049;
    }
    call_resolved(ptr, a1)
}

/// `sub_473990` @ 0x00473990: EAX=a1 flag, EDX=a2 destination buffer.  If
/// a1!=0: EAX=1 -> sub_4FC9D0 -> EAX=table[1]=0x59BAA6 "SaveData\\", then
/// push that, push "%sCars" (0x5944EC), push a2, call sprintf (0x545E80).
/// If a1==0: EAX=4 -> table[4]=0x59BACB "Data\\Cars\\", format "%s"
/// (0x5944F3).  Returns sprintf's EAX.  Both strings are identical 7/7.
pub fn r615es_473990(
    a1: u32,
    dst: u32,
    resolve_text_4fc9d0: impl FnOnce(u32) -> u32,
    call_sprintf_545e80: impl FnOnce(u32, u32, u32) -> i32,
) -> i32 {
    let (index, format) = if a1 != 0 {
        (1u32, R615ES_FMT_PTR_5944EC)
    } else {
        (4u32, R615ES_FMT_PTR_5944F3)
    };
    let text = resolve_text_4fc9d0(index);
    call_sprintf_545e80(dst, format, text)
}

/// `sub_55DE60` @ 0x0055DE60: EAX=a1 (only AL's low five bits used), EDX=a2
/// enters ECX.  slot = 9EDAF0 + 104*(a1 & 0x1F) (the multiply is the
/// lea/sub/shl/add/shl sequence at +11..+31).  If slot==0 return 0; else
/// call sub_56E3A0(eax=slot+0x1C, edx=0x55CEB0); if result==0 return 0;
/// byte[result+0x11] = low byte of a2 (the decompiler lost v3=CL); then
/// return sub_55D0D0(result).  Dump dword_9EDAF0 is non-zero in 7/7.
pub fn r615es_55de60(
    dword_9edaf0: u32,
    a1: u32,
    a2: u32,
    find_56e3a0: impl FnOnce(u32, u32) -> u32,
    store_byte_11: impl FnOnce(u32, u8),
    call_55d0d0: impl FnOnce(u32) -> i32,
) -> i32 {
    let index = a1 & 0x1F;
    let slot = dword_9edaf0.wrapping_add(index.wrapping_mul(104));
    if slot == 0 {
        return 0;
    }
    let obj = find_56e3a0(slot.wrapping_add(0x1C), R615ES_CALLBACK_55CEB0);
    if obj == 0 {
        return 0;
    }
    store_byte_11(obj, a2 as u8);
    call_55d0d0(obj)
}

/// `sub_44F170` @ 0x0044F170: cdecl with five visible arguments.  Copies
/// each [ebp+8..0x18] into a dead stack local and increments that local, but
/// only the last copy is loaded into EAX before the epilogue; therefore this
/// is a pure `return a5` (fifth argument, at [ebp+0x18]) with no side effect.
pub fn r615es_44f170(_a1: u32, _a2: u32, _a3: u32, _a4: u32, a5: u32) -> u32 {
    a5
}

/// `sub_52D420` @ 0x0052D420: EAX=a1, EDX=a2, EBX=a3.  296*a1 is built by
/// lea/shl/add/shl at +14..+2e, 12*a2 by lea/sub/shl at +26..+32, then
/// +0x170 (368) and 16*a3 (`shl eax,4`) at +3a..+40.
/// Caller 0x52D470 validates a1 in 2..=256, a2 in 1..=16, a3 in 1..=a2.
pub const fn r615es_52d420(a1: u32, a2: u32, a3: u32) -> u32 {
    a1.wrapping_mul(296)
        .wrapping_add(a2.wrapping_mul(12))
        .wrapping_add(368)
        .wrapping_add(a3.wrapping_mul(16))
}

/// `sub_4A33E0` @ 0x004A33E0: EAX=a1; short-circuit
/// a1 != 0 && (byte[a1+0x1F8] & 4) != 0 && dword_7C4BEC > 1 (signed) &&
/// word_8264FC[dword[a1+0x1E8]] != 0.  Returns 1 or 0.  In 7/7 dumps
/// dword_7C4BEC==0, so the dump return is 0; racer 0 has flags 0x05 but
/// index 0 maps to word 0.  Only word index 8 of the probed first 16 is 1.
pub fn r615es_4a33e0(
    a1: u32,
    flags_1f8: impl FnOnce(u32) -> u8,
    index_1e8: impl FnOnce(u32) -> u32,
    dword_7c4bec: i32,
    word_8264fc: impl FnOnce(u32) -> u16,
) -> u32 {
    if a1 == 0 {
        return 0;
    }
    if flags_1f8(a1) & 4 == 0 {
        return 0;
    }
    if dword_7c4bec <= 1 {
        return 0;
    }
    let index = index_1e8(a1);
    if word_8264fc(index) != 0 {
        1
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[test]
    fn r615es_42e420_zeroes_5cefdc_and_selects_dumped_branch() {
        for i in 0..7 {
            let mut g = R615ES_DWORD_5CEFDC[i];
            let events = RefCell::new(Vec::<&'static str>::new());
            let r = r615es_42e420(
                R615ES_DWORD_5CEA70[i],
                R615ES_BYTE_5AEBF1[i],
                R615ES_I32_7C3CFC[i],
                &mut g,
                || panic!("420C20 must not run: dword_5CEA70 is never 3 in dumps"),
                |eax| {
                    assert_eq!(eax, 0x78);
                    events.borrow_mut().push("54a5f0");
                    -10
                },
                |eax, edx| {
                    assert_eq!(eax, 0);
                    assert_eq!(edx, R615ES_I32_7C3CFC[i]);
                    events.borrow_mut().push("41f4c0");
                    0x4242
                },
            );
            assert_eq!(r, 0x4242);
            assert_eq!(g, 0);
            assert_eq!(events.borrow().as_slice(), &["54a5f0", "41f4c0"]);
        }
        // Synthetic path: mode==3 runs 420C20; byte_5AEBF1==0 returns 54A5F0's EAX.
        let mut g = 0xDEAD_BEEF;
        let events = RefCell::new(Vec::<&'static str>::new());
        let r = r615es_42e420(
            3,
            0,
            100,
            &mut g,
            || events.borrow_mut().push("420c20"),
            |eax| {
                assert_eq!(eax, 0x78);
                events.borrow_mut().push("54a5f0");
                0x55
            },
            |_, _| panic!("byte_5AEBF1==0 must not call 41F4C0"),
        );
        assert_eq!(r, 0x55);
        assert_eq!(g, 0);
        assert_eq!(events.borrow().as_slice(), &["420c20", "54a5f0"]);
    }

    #[test]
    fn r615es_4c2820_dump_call_order_copies_and_result() {
        for i in 0..7 {
            let mut g30 = R615ES_DWORD_5C3930[i];
            let mut g34 = R615ES_DWORD_5C3934[i];
            let calls = RefCell::new(Vec::<u32>::new());
            let r = r615es_4c2820(
                R615ES_DWORD_741D74[i],
                R615ES_DWORD_741D78[i],
                &mut g30,
                &mut g34,
                |target| {
                    calls.borrow_mut().push(target);
                    if calls.borrow().len() == 8 {
                        0x0A0B_0C0D
                    } else {
                        0
                    }
                },
            );
            assert_eq!(calls.borrow().as_slice(), &R615ES_HELPERS_4C2820);
            assert_eq!((g30, g34), (R615ES_DWORD_741D74[i], R615ES_DWORD_741D78[i]));
            assert_eq!((g30, g34), (16, 1));
            if i == 5 {
                assert_eq!(R615ES_DWORD_5C3934[i], 5);
            }
            assert_eq!(r, 0x0A0B_0C0D);
        }
        let c = &R615ES_CODE[1][..];
        assert_eq!(r615es_call_target(c, R615ES_EAS[1], 18), Some(0x004E_CA90));
        assert_eq!(
            &c[0x17..0x1F],
            &[0xA1, 0x74, 0x1D, 0x74, 0x00, 0xA3, 0x30, 0x39]
        );
        assert_eq!(r615es_call_target(c, R615ES_EAS[1], 43), Some(0x004C_1A50));
    }

    #[test]
    fn r615es_4edba0_dump_about_caps_returns_three_and_error_paths() {
        for i in 0..7 {
            let error = Cell::new(0u32);
            let r = r615es_4edba0(
                || R615ES_ABOUT_RETURNED[i],
                |p| {
                    assert_eq!(p, R615ES_ABOUT_RETURNED[i]);
                    R615ES_ABOUT_CAPS_PTR[i]
                },
                |v0| {
                    assert_eq!(v0, R615ES_ABOUT_CAPS_PTR[i]);
                    R615ES_CAPS_BYTE_0C[i]
                },
                |v0| {
                    assert_eq!(v0, R615ES_ABOUT_CAPS_PTR[i]);
                    R615ES_CAPS_BYTE_1C[i]
                },
                |msg| error.set(msg),
            );
            assert_eq!(r, 3);
            assert_eq!(error.get(), 0);
            assert_eq!(R615ES_ABOUT_TAG0[i], 0x4433_4438);
        }
        let error = Cell::new(0u32);
        let r = r615es_4edba0(
            || 0x1111,
            |p| {
                assert_eq!(p, 0x1111);
                0x2222
            },
            |v0| {
                assert_eq!(v0, 0x2222);
                0
            },
            |v0| {
                assert_eq!(v0, 0x2222);
                0
            },
            |msg| error.set(msg),
        );
        assert_eq!(r, 7);
        assert_eq!(error.get(), R615ES_STRING_PTR_59A276);
        let r = r615es_4edba0(
            || 0x1111,
            |_| 0x2222,
            |_| 0,
            |_| 1,
            |_| panic!("bit 0 of +0x1c set: no error call"),
        );
        assert_eq!(r, 7);
        let r = r615es_4edba0(
            || 0x1111,
            |_| 0x2222,
            |_| 1,
            |_| 0,
            |_| panic!("earlier bit 0 of +0xc returns 3 before +0x1c test"),
        );
        assert_eq!(r, 3);
    }

    #[test]
    fn r615es_506050_dump_zero_state_returns_entry_eax_and_update_paths() {
        for i in 0..7 {
            let mut remaining = R615ES_DWORD_8288B4[i];
            let r = r615es_506050(
                0x1234_5678,
                R615ES_DWORD_8288B8[i],
                &mut remaining,
                R615ES_DWORD_8288BC[i],
                || panic!("505FF0 must not run with dumped zero globals"),
                || panic!("505400 must not run with dumped zero globals"),
            );
            assert_eq!(r, 0x1234_5678);
            assert_eq!(remaining, 0);
        }
        let events = RefCell::new(Vec::<&'static str>::new());
        let mut remaining = 10u32;
        let r = r615es_506050(
            0,
            1,
            &mut remaining,
            3,
            || {
                events.borrow_mut().push("505ff0");
                0x55
            },
            || {
                events.borrow_mut().push("505400");
                0x77
            },
        );
        assert_eq!((r, remaining), (0x77, 7));
        assert_eq!(events.borrow().as_slice(), &["505400"]);

        let events = RefCell::new(Vec::<&'static str>::new());
        let mut remaining = 5u32;
        let r = r615es_506050(
            0,
            1,
            &mut remaining,
            7,
            || {
                events.borrow_mut().push("505ff0");
                0x55
            },
            || {
                events.borrow_mut().push("505400");
                0x77
            },
        );
        assert_eq!((r, remaining), (0x77, (-2i32) as u32));
        assert_eq!(events.borrow().as_slice(), &["505ff0", "505400"]);

        let events = RefCell::new(Vec::<&'static str>::new());
        let mut remaining = 7u32;
        let r = r615es_506050(
            0,
            1,
            &mut remaining,
            7,
            || {
                events.borrow_mut().push("505ff0");
                0x55
            },
            || {
                events.borrow_mut().push("505400");
                0x77
            },
        );
        assert_eq!((r, remaining), (0x77, 0));
        assert_eq!(events.borrow().as_slice(), &["505ff0", "505400"]);

        let events = RefCell::new(Vec::<&'static str>::new());
        let mut remaining = 0u32;
        let r = r615es_506050(
            0,
            1,
            &mut remaining,
            99,
            || {
                events.borrow_mut().push("505ff0");
                0x55
            },
            || panic!("count==0 returns 505FF0 directly"),
        );
        assert_eq!((r, remaining), (0x55, 0));
        assert_eq!(events.borrow().as_slice(), &["505ff0"]);
    }

    #[test]
    fn r615es_431860_clears_and_releases_24_then_a1() {
        let a1 = R615ES_DWORD_898AD4_FIRST8[0][0]; // dumped racer pointer 0x00666964
        let events = RefCell::new(Vec::<u32>::new());
        let idx = Cell::new(0usize);
        let returns = [0x11i32, 0x22];
        let mut byte0 = 0xAAu8;
        let mut d20 = 0xFFFF_FFFFu32;
        let mut d24 = 0x1234_5678u32;
        let r = r615es_431860(a1, &mut byte0, &mut d20, &mut d24, |p| {
            events.borrow_mut().push(p);
            let i = idx.get();
            idx.set(i + 1);
            returns[i]
        });
        assert_eq!(r, 0x22);
        assert_eq!((byte0, d20, d24), (0, 0, 0));
        assert_eq!(events.borrow().as_slice(), &[0x1234_5678, a1]);

        let events = RefCell::new(Vec::<u32>::new());
        let mut byte0 = 0x55u8;
        let mut d20 = 7u32;
        let mut d24 = 0u32;
        let r = r615es_431860(a1, &mut byte0, &mut d20, &mut d24, |p| {
            events.borrow_mut().push(p);
            0x33
        });
        assert_eq!(r, 0x33);
        assert_eq!((byte0, d20, d24), (0, 0, 0));
        assert_eq!(events.borrow().as_slice(), &[a1]);
    }

    #[test]
    fn r615es_46cea0_builds_ff_argb_from_dumped_7c8b64_and_calls_469170() {
        for i in 0..7 {
            let b = R615ES_BYTES_7C8B64[i];
            let expected = R615ES_ARG_7C8B64[i];
            assert_eq!(r615es_46cea0_arg(b[0], b[1], b[2]), expected);
            let seen = Cell::new((0u32, 0u32));
            let r = r615es_46cea0(b[0], b[1], b[2], |eax, edx| {
                seen.set((eax, edx));
                0x1234
            });
            assert_eq!(r, 0x1234);
            assert_eq!(seen.get(), (3, expected));
        }
        assert_eq!(R615ES_ARG_7C8B64[0], 0xFFA0_A0C8);
        assert_eq!(R615ES_ARG_7C8B64[5], 0xFF00_0000);
        assert_eq!(r615es_46cea0_arg(0x12, 0x34, 0x56), 0xFF56_3412);
    }

    #[test]
    fn r615es_52adf0_clears_dumped_661a64_slots_then_calls_52af70() {
        for i in 0..7 {
            let mut table = R615ES_DWORD_898AD4_FIRST8[i];
            let mut g = R615ES_DWORD_898B14[i];
            let r = r615es_52adf0(R615ES_I32_661A64[i], &mut table, &mut g, || 0x5151);
            assert_eq!(r, 0x5151);
            assert_eq!(g, 0);
            assert_eq!(table, [0u32; 8]);
        }
        let mut table = [0xDEAD_BEEFu32; 8];
        let mut g = 77u32;
        let r = r615es_52adf0(R615ES_I32_661A64[5], &mut table, &mut g, || 5);
        assert_eq!(r, 5);
        assert_eq!(g, 0);
        assert_eq!(table, [0xDEAD_BEEF; 8]);
        assert_eq!(R615ES_I32_661A64[5], 0);
        assert_eq!(R615ES_DWORD_898AD4_FIRST8[5], [0u32; 8]);
    }

    #[test]
    fn r615es_546e80_adds_dumped_camera_vectors_and_returns_advanced_src() {
        let pos = [
            f32::from_bits(R615ES_CAMERA_POSITION_BITS[0]),
            f32::from_bits(R615ES_CAMERA_POSITION_BITS[1]),
            f32::from_bits(R615ES_CAMERA_POSITION_BITS[2]),
        ];
        let fwd = [
            f32::from_bits(R615ES_CAMERA_FORWARD_BITS[0]),
            f32::from_bits(R615ES_CAMERA_FORWARD_BITS[1]),
            f32::from_bits(R615ES_CAMERA_FORWARD_BITS[2]),
        ];
        let right = [
            f32::from_bits(R615ES_CAMERA_RIGHT_BITS[0]),
            f32::from_bits(R615ES_CAMERA_RIGHT_BITS[1]),
            f32::from_bits(R615ES_CAMERA_RIGHT_BITS[2]),
        ];
        let src = [pos, fwd];
        let addend = [fwd, right];
        let mut dst = [[f32::NAN; 3]; 2];
        let src_base = 0x0066_183Cu32; // pairfinal dump VA of position
        let ret = r615es_546e80(src_base, &mut dst, &src, &addend, 2);
        assert_eq!(ret, src_base + 24);
        let exp0: [f32; 3] = [-78.94396209716797, 8.502365112304688, 63.615333557128906];
        let exp1: [f32; 3] = [
            0.21735435724258423,
            -0.12615929543972015,
            -1.3916027545928955,
        ];
        for c in 0..3 {
            assert!(
                (dst[0][c] - exp0[c]).abs() <= 1e-5,
                "pos+fwd[{}]={} exp={} tol=1e-5",
                c,
                dst[0][c],
                exp0[c]
            );
            assert!(
                (dst[1][c] - exp1[c]).abs() <= 1e-5,
                "fwd+right[{}]={} exp={} tol=1e-5",
                c,
                dst[1][c],
                exp1[c]
            );
        }
        let mut untouched = [[f32::NAN; 3]; 1];
        assert_eq!(
            r615es_546e80(src_base, &mut untouched, &src, &addend, 0),
            src_base
        );
        assert!(untouched[0][0].is_nan());
        assert_eq!(R615ES_CODE[7][2..4], [0x89, 0xC6]); // mov esi,eax -> count in EAX
        assert_eq!(R615ES_CODE[7][4..6], [0x89, 0xDF]); // mov edi,ebx -> addend in EBX
        assert_eq!(R615ES_CODE[7][6..8], [0x89, 0xD0]); // mov eax,edx -> src in EDX
        assert_eq!(R615ES_CODE[7][8..10], [0x85, 0xF6]); // test esi,esi (count)
    }

    #[test]
    fn r615es_58a349_resolves_or_uses_sentinel_line_deallocate() {
        for i in 0..7 {
            let mut slot = R615ES_DWORD_5CAB9C[i];
            let seen = Cell::new((0u32, 0u32));
            let r = r615es_58a349(
                &mut slot,
                0x1111_2222,
                |name, s| {
                    assert_eq!(name, R615ES_NAME_PTR_5C98D0);
                    assert_eq!(*s, 0);
                    *s = 0x1234_5678;
                    0
                },
                |ptr, arg| {
                    seen.set((ptr, arg));
                    0x55
                },
            );
            assert_eq!(r, 0x55);
            assert_eq!(slot, 0x1234_5678);
            assert_eq!(seen.get(), (0x1234_5678, 0x1111_2222));
        }
        let mut cached = 0x3000_4000u32;
        let r = r615es_58a349(
            &mut cached,
            0xABCD,
            |_, _| panic!("cached slot must not resolve again"),
            |ptr, arg| {
                assert_eq!((ptr, arg), (0x3000_4000, 0xABCD));
                0x66
            },
        );
        assert_eq!(r, 0x66);
        assert_eq!(cached, 0x3000_4000);

        let mut sentinel = 0xFFFF_FFFFu32;
        let r = r615es_58a349(
            &mut sentinel,
            1,
            |_, _| panic!("sentinel avoids resolver"),
            |_, _| panic!("sentinel avoids indirect call"),
        );
        assert_eq!(r, R615ES_E_FAIL_80000049);
        assert_eq!(r, -2_147_483_575);
        assert_eq!(sentinel, 0xFFFF_FFFF);

        let mut failed = 0u32;
        let r = r615es_58a349(
            &mut failed,
            1,
            |_, s| {
                assert_eq!(*s, 0);
                0x8007_007Eu32 as i32
            },
            |_, _| panic!("HRESULT failure must not call slot"),
        );
        assert_eq!(r, 0x8007_007Eu32 as i32);
        assert_eq!(failed, 0xFFFF_FFFF);
        assert_eq!(R615ES_STRING_5C98D0, b"lineDeallocateCall");
    }

    #[test]
    fn r615es_473990_formats_savedata_cars_or_data_cars_from_dump_strings() {
        assert_eq!(R615ES_STRING_5944EC, b"%sCars");
        assert_eq!(R615ES_STRING_5944F3, b"%s");
        assert_eq!(R615ES_STRING_5BD2DC_1, b"SaveData\\");
        assert_eq!(R615ES_STRING_5BD2DC_4, b"Data\\Cars\\");

        let out = RefCell::new(String::new());
        let r = r615es_473990(
            1,
            0x0010_0000,
            |idx| {
                assert_eq!(idx, 1);
                R615ES_PTR_5BD2DC_1[0]
            },
            |dst, fmt, text| {
                assert_eq!(dst, 0x0010_0000);
                assert_eq!(fmt, R615ES_FMT_PTR_5944EC);
                assert_eq!(text, R615ES_PTR_5BD2DC_1[0]);
                out.borrow_mut()
                    .push_str(std::str::from_utf8(R615ES_STRING_5BD2DC_1).unwrap());
                out.borrow_mut().push_str("Cars");
                7
            },
        );
        assert_eq!(r, 7);
        assert_eq!(out.borrow().as_str(), "SaveData\\Cars");

        let out = RefCell::new(String::new());
        let r = r615es_473990(
            0,
            0x0020_0000,
            |idx| {
                assert_eq!(idx, 4);
                R615ES_PTR_5BD2DC_4[0]
            },
            |dst, fmt, text| {
                assert_eq!(dst, 0x0020_0000);
                assert_eq!(fmt, R615ES_FMT_PTR_5944F3);
                assert_eq!(text, R615ES_PTR_5BD2DC_4[0]);
                out.borrow_mut()
                    .push_str(std::str::from_utf8(R615ES_STRING_5BD2DC_4).unwrap());
                8
            },
        );
        assert_eq!(r, 8);
        assert_eq!(out.borrow().as_str(), "Data\\Cars\\");
    }

    #[test]
    fn r615es_55de60_uses_low5_bucket_and_writes_a2_low_byte() {
        for i in 0..7 {
            let base = R615ES_DWORD_9EDAF0[i];
            let seen = Cell::new((0u32, 0u32));
            let stored = Cell::new((0u32, 0u8));
            let r = r615es_55de60(
                base,
                0,
                0x1234_56AB,
                |container, callback| {
                    seen.set((container, callback));
                    0x5000
                },
                |obj, tag| stored.set((obj, tag)),
                |obj| {
                    assert_eq!(obj, 0x5000);
                    0x777
                },
            );
            assert_eq!(r, 0x777);
            assert_eq!(seen.get(), (base + 0x1C, R615ES_CALLBACK_55CEB0));
            assert_eq!(stored.get(), (0x5000, 0xAB));
        }
        let base = 0x1BC3_0000u32;
        let seen = Cell::new(0u32);
        let r = r615es_55de60(
            base,
            0xFFFF_FFE3,
            0x22,
            |container, callback| {
                assert_eq!(callback, 0x55_CEB0);
                seen.set(container);
                0x6000
            },
            |_, _| {},
            |obj| {
                assert_eq!(obj, 0x6000);
                0
            },
        );
        assert_eq!(r, 0);
        assert_eq!(seen.get(), base.wrapping_add(3 * 104 + 0x1C));

        let mut zero_base = 0u32;
        for _ in 0..5 {
            zero_base = zero_base.wrapping_sub(104);
        }
        let r = r615es_55de60(
            zero_base,
            5,
            0,
            |_, _| panic!("slot zero returns before 56E3A0"),
            |_, _| panic!("slot zero must not store"),
            |_| panic!("slot zero must not finalize"),
        );
        assert_eq!(r, 0);
        let r = r615es_55de60(
            base,
            0,
            0,
            |_, _| 0,
            |_, _| panic!("null lookup result must not store"),
            |_| panic!("null lookup result must not finalize"),
        );
        assert_eq!(r, 0);
    }

    #[test]
    fn r615es_44f170_returns_fifth_cdecl_argument() {
        for i in 0..7 {
            let a5 = R615ES_I32_661A64[i] as u32;
            assert_eq!(r615es_44f170(12, 1, 60, 11, a5), a5);
        }
        assert_eq!(r615es_44f170(0, 0, 0, 0, 0x0059_BAA6), 0x0059_BAA6);
        assert_eq!(
            r615es_44f170(u32::MAX, 0x1111, 0x2222, 0x3333, 0xCAFE_BABE),
            0xCAFE_BABE
        );
    }

    #[test]
    fn r615es_52d420_computes_layout_offset_and_matches_caller_ranges() {
        let cases = [
            (2u32, 1u32, 1u32, 988u32),
            (2, 16, 16, 1408),
            (8, 1, 1, 2764),
            (8, 8, 8, 2960),
            (256, 16, 16, 76592),
            (2, 1, 2, 1004),
        ];
        for (a1, a2, a3, want) in cases {
            assert_eq!(r615es_52d420(a1, a2, a3), want);
        }
        for a1 in [2u32, 3, 8, 16, 255, 256] {
            for a2 in 1..=16u32 {
                for a3 in [1u32, a2] {
                    assert_eq!(
                        r615es_52d420(a1, a2, a3),
                        296 * a1 + 12 * a2 + 368 + 16 * a3
                    );
                }
            }
        }
    }

    #[test]
    fn r615es_4a33e0_requires_object_bit4_mode_gt_1_and_word_table() {
        for i in 0..7 {
            let flags_read = Cell::new(false);
            let index_read = Cell::new(false);
            let got = r615es_4a33e0(
                R615ES_RACER0_PTR_661A88[i],
                |p| {
                    flags_read.set(true);
                    assert_eq!(p, R615ES_RACER0_PTR_661A88[i]);
                    R615ES_RACER0_FLAGS_1F8[i]
                },
                |p| {
                    index_read.set(true);
                    assert_eq!(p, R615ES_RACER0_PTR_661A88[i]);
                    R615ES_RACER0_INDEX_1E8[i]
                },
                R615ES_I32_7C4BEC[i],
                |idx| R615ES_WORD_8264FC_FIRST16[i][idx as usize],
            );
            assert_eq!(got, 0);
            assert_eq!(flags_read.get(), i != 5);
            assert!(!index_read.get());
        }
        let calls = RefCell::new(Vec::<&'static str>::new());
        let got = r615es_4a33e0(
            0x1000,
            |_| {
                calls.borrow_mut().push("flags");
                4
            },
            |_| {
                calls.borrow_mut().push("index");
                8
            },
            2,
            |idx| {
                assert_eq!(idx, 8);
                1
            },
        );
        assert_eq!(got, 1);
        assert_eq!(calls.borrow().as_slice(), &["flags", "index"]);

        assert_eq!(
            r615es_4a33e0(
                0,
                |_| panic!("a1=0 short-circuits"),
                |_| panic!(),
                2,
                |_| panic!()
            ),
            0
        );
        assert_eq!(
            r615es_4a33e0(
                0x1000,
                |_| 0x0B,
                |_| panic!("no index"),
                2,
                |_| panic!("no word")
            ),
            0
        );
        assert_eq!(
            r615es_4a33e0(
                0x1000,
                |_| 4,
                |_| panic!("mode<=1"),
                1,
                |_| panic!("no word")
            ),
            0
        );
        assert_eq!(
            r615es_4a33e0(
                0x1000,
                |_| 4,
                |_| panic!("mode<=1"),
                -1,
                |_| panic!("no word")
            ),
            0
        );
        assert_eq!(
            r615es_4a33e0(
                0x1000,
                |_| 4,
                |_| 8,
                2,
                |idx| {
                    assert_eq!(idx, 8);
                    1
                }
            ),
            1
        );
        assert_eq!(
            r615es_4a33e0(
                0x1000,
                |_| 4,
                |_| 0,
                2,
                |idx| {
                    assert_eq!(idx, 0);
                    0
                }
            ),
            0
        );
    }

    #[test]
    fn r615es_dump_code_tables_match_14_bodies_and_25_direct_calls() {
        assert_eq!(R615ES_EAS.len(), 14);
        assert_eq!(R615ES_SIZES.len(), 14);
        assert_eq!(R615ES_CODE_SHA256.len(), 14);
        assert_eq!(R615ES_CODE_FNV64.len(), 14);
        assert_eq!(R615ES_CODE.len(), 14);
        assert_eq!(R615ES_DIRECT_CALLS.len(), 14);
        assert_eq!(R615ES_EAS[0], 0x0042_E420);
        assert_eq!(R615ES_EAS[13], 0x004A_33E0);
        assert_eq!(R615ES_SIZES[0], 65);
        assert_eq!(R615ES_SIZES[13], 71);
        let mut total = 0usize;
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(R615ES_CODE[i].len(), R615ES_SIZES[i] as usize);
            assert_eq!(R615ES_CODE_SHA256[i].len(), 64);
            total += R615ES_CODE[i].len();
            calls += R615ES_DIRECT_CALLS[i].len();
            for &(off, target) in R615ES_DIRECT_CALLS[i] {
                assert_eq!(
                    r615es_call_target(R615ES_CODE[i], R615ES_EAS[i], off as usize),
                    Some(target),
                    "EA {:#x} call at +{}",
                    R615ES_EAS[i],
                    off
                );
            }
        }
        assert_eq!(total, 945);
        assert_eq!(calls, 25);
        assert_eq!(
            R615ES_CODE_SHA256[0],
            "92b35c496dc6ad71419d49660096209c893fc380ae6abfb12ce606f87f33471d"
        );
        assert_eq!(R615ES_CODE_FNV64[0], 0xCE1889412EB03B6A);
        assert_eq!(
            R615ES_CODE_SHA256[13],
            "000567f8bc13b904a33e129fbf3de64156bc7176e9baa662d729208b9587963c"
        );
        assert_eq!(R615ES_CODE_FNV64[13], 0xE56E1B795B21B7B4);
        assert_eq!(
            R615ES_DIRECT_CALLS[0],
            &[(24, 0x0042_0C20), (34, 0x0054_A5F0), (56, 0x0041_F4C0)]
        );
        assert_eq!(R615ES_DIRECT_CALLS[1].len(), 8);
        assert_eq!(R615ES_DIRECT_CALLS[8], &[(19, 0x0058_9CF8)]);
        assert_eq!(
            R615ES_DIRECT_CALLS[10],
            &[(49, 0x0056_E3A0), (61, 0x0055_D0D0)]
        );
        assert_eq!(R615ES_SIZES.iter().filter(|s| **s == 65).count(), 2);
        assert_eq!(R615ES_SIZES.iter().filter(|s| **s == 66).count(), 2);
        assert_eq!(R615ES_SIZES.iter().filter(|s| **s == 67).count(), 5);
        assert_eq!(R615ES_SIZES.iter().filter(|s| **s == 68).count(), 1);
        assert_eq!(R615ES_SIZES.iter().filter(|s| **s == 69).count(), 1);
        assert_eq!(R615ES_SIZES.iter().filter(|s| **s == 70).count(), 2);
        assert_eq!(R615ES_SIZES.iter().filter(|s| **s == 71).count(), 1);
    }

    #[test]
    fn r615es_dump_constants_and_globals_are_exact_in_7_dumps() {
        assert_eq!(R615ES_DWORD_5CEFDC, [0, 0, 0, 0, 0, 0, 1]);
        assert_eq!(R615ES_DWORD_5CEA70, [2, 2, 2, 2, 2, 1, 2]);
        assert_eq!(R615ES_BYTE_5AEBF1, [1; 7]);
        assert_eq!(R615ES_I32_7C3CFC, [100, 100, 100, 100, 100, 97, 97]);
        assert_eq!(R615ES_DWORD_741D74, [16; 7]);
        assert_eq!(R615ES_DWORD_741D78, [1; 7]);
        assert_eq!(R615ES_DWORD_5C3930, [16; 7]);
        assert_eq!(R615ES_DWORD_5C3934, [1, 1, 1, 1, 1, 5, 1]);
        assert_eq!(
            R615ES_ABOUT_FN_PTR_9E801C,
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
        assert_eq!(
            R615ES_ABOUT_RETURNED,
            [
                0x0470_9500,
                0x0BC0_8F60,
                0x0BAD_7980,
                0x07AE_A898,
                0x07AB_69C8,
                0x0722_AF18,
                0x00AC_2110
            ]
        );
        assert_eq!(
            R615ES_ABOUT_CAPS_PTR,
            [
                0x0472_1318,
                0x00CE_0300,
                0x00D3_15E0,
                0x00B4_E120,
                0x00D7_D780,
                0x00AE_BC38,
                0x00AF_C760
            ]
        );
        assert_eq!(R615ES_ABOUT_TAG0, [0x4433_4438; 7]);
        assert_eq!(R615ES_CAPS_BYTE_0C, [1; 7]);
        assert_eq!(R615ES_CAPS_BYTE_1C, [1; 7]);
        assert_eq!(R615ES_STRING_59A276, b"Cannot support texture type");
        assert_eq!(R615ES_STRING_5944EC, b"%sCars");
        assert_eq!(R615ES_STRING_5944F3, b"%s");
        assert_eq!(R615ES_STRING_5C98D0, b"lineDeallocateCall");
        assert_eq!(R615ES_STRING_5BD2DC_1, b"SaveData\\");
        assert_eq!(R615ES_STRING_5BD2DC_4, b"Data\\Cars\\");
        assert_eq!(R615ES_PTR_5BD2DC_1, [0x0059_BAA6; 7]);
        assert_eq!(R615ES_PTR_5BD2DC_4, [0x0059_BACB; 7]);
        assert_eq!(R615ES_DWORD_8288B8, [0; 7]);
        assert_eq!(R615ES_DWORD_8288B4, [0; 7]);
        assert_eq!(R615ES_DWORD_8288BC, [0; 7]);
        assert_eq!(R615ES_BYTES_7C8B64[0], [0xC8, 0xA0, 0xA0, 0xFF]);
        assert_eq!(R615ES_BYTES_7C8B64[5], [0, 0, 0, 0]);
        assert_eq!(R615ES_ARG_7C8B64[5], 0xFF00_0000);
        assert_eq!(R615ES_I32_661A64, [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(
            R615ES_DWORD_898AD4_FIRST8[0],
            [
                0x0066_6964,
                0x0066_5E90,
                0x0066_53BC,
                0x0066_48E8,
                0x0066_3E14,
                0x0066_3340,
                0x0066_286C,
                0x0066_1D98
            ]
        );
        assert_eq!(R615ES_DWORD_898AD4_FIRST8[5], [0; 8]);
        assert_eq!(R615ES_DWORD_898B14, [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(
            R615ES_DWORD_9EDAF0,
            [
                0x1BC3_0000,
                0x1BB6_0000,
                0x1BB6_0000,
                0x1BB7_0000,
                0x1BB5_0000,
                0x1BCB_0000,
                0x18FA_0000
            ]
        );
        assert_eq!(R615ES_I32_7C4BEC, [0; 7]);
        assert_eq!(
            R615ES_WORD_8264FC_FIRST16[0],
            [0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0]
        );
        assert_eq!(
            R615ES_WORD_8264FC_FIRST16[5],
            [0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0]
        );
        assert_eq!(
            R615ES_RACER0_PTR_661A88,
            [
                0x0066_1D98,
                0x0066_1D98,
                0x0066_1D98,
                0x0066_1D98,
                0x0066_1D98,
                0,
                0x0066_1D98
            ]
        );
        assert_eq!(R615ES_RACER0_INDEX_1E8, [0; 7]);
        assert_eq!(R615ES_RACER0_FLAGS_1F8, [5, 5, 5, 5, 5, 0, 5]);
        assert_eq!(
            R615ES_RACER_FLAGS_1F8_FIRST8[0],
            [5, 11, 11, 11, 11, 11, 11, 11]
        );
        assert_eq!(R615ES_RACER_FLAGS_1F8_FIRST8[5], [0; 8]);
        assert_eq!(
            R615ES_CAMERA_POSITION_BITS,
            [0xC29F7EBF, 0x410A0E70, 0x428064D1]
        );
        assert_eq!(
            R615ES_CAMERA_FORWARD_BITS,
            [0x3F4DB800, 0xBE013000, 0xBF14E200]
        );
        assert_eq!(
            R615ES_CAMERA_RIGHT_BITS,
            [0xBF161377, 0x34C80000, 0xBF4F5E14]
        );
        assert_eq!(R615ES_CALLBACK_55CEB0, 0x0055_CEB0);
        assert_eq!(R615ES_NAME_PTR_5C98D0, 0x005C_98D0);
        assert_eq!(R615ES_STRING_PTR_59A276, 0x0059_A276);
        assert_eq!(R615ES_FMT_PTR_5944EC, 0x0059_44EC);
        assert_eq!(R615ES_FMT_PTR_5944F3, 0x0059_44F3);
        assert_eq!(R615ES_E_FAIL_80000049, -2_147_483_575);
    }
}
