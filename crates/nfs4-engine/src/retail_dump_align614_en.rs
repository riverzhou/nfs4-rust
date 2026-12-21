//! Round 614 Batch EN -- dump-numeric alignment of 28 tiny functions (47..50 B).
//!
//! Evidence: code bytes, direct `call rel32` targets, immediates and data
//! globals come from the seven sparse read-only dumps (`pairfinal`,
//! `gstatecheck`, `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`,
//! `pause`) read through `tools/research/dump_align_kit.py` (ranges sidecars;
//! never indexed by VA).  All 28 bodies are byte-identical in 7/7 dumps
//! (`kit.code_pin(ea,size)`).  No image or perceptual metric is used.
//!
//! The bodies are small orchestrators around the direct calls / globals shown
//! below; external callees are injected as closures so the dump-derived
//! register and stack argument contracts are asserted without executing any
//! game data.  Hex-Rays names in `re/decompiled/all/` are used as a cross
//! reference, but the dumped instruction bytes are the authority where the
//! decompiler loses a register (e.g. sub_4A6280/4B3090 pass the field in EAX,
//! not ECX; sub_495810 passes EAX=0x40D, EDX=14).
//!
//! | # | EA | size | dumped shape |
//! |---|---|---|---|
//! | 1 | 0x00486D40 | 47 | sub_4BC7E0(a1,0) * f32[5963E8]; _CHP; int -> [7C4710], return same int |
//! | 2 | 0x0048F870 | 47 | flags[a1+8] &= 0xFE; if [7C4BF4] in {1,2} flags \|= 1; return 0 |
//! | 3 | 0x0048F8A0 | 47 | flags[a1+8] &= 0x7E; if [7C4BF4] in {1,2} flags \|= 0x81; return 0 |
//! | 4 | 0x0048F900 | 47 | sub_4A0D40(eax=1, edx=&byte_7C4B84, ecx=entry ECX); return 2 |
//! | 5 | 0x00495810 | 47 | sub_4950D0(eax=0x40D, edx=14); return 2 |
//! | 6 | 0x004A3330 | 47 | [72B82C]=[72B980]; [72B830]=[72B980]; return 0 |
//! | 7 | 0x00513B00 | 47 | if table_853680[a1]!=0: sub_517360(eax=2,edx=0,ecx=entry ECX,ebx=0); return 3 |
//! | 8 | 0x00559380 | 47 | if [5C5828]!=0: --count; if old!=1 or WSACleanup()==0 return 1; return 0 |
//! | 9 | 0x00431920 | 48 | while dword[node+0x28]!=0: node=that; return node |
//! | 10 | 0x00470470 | 48 | sub_4BC7E0(a1,0) * f64[5942E4]; _CHP; int -> [7C3CFC] |
//! | 11 | 0x00470560 | 48 | sub_4BC7E0(a1,0) * f64[5942FC]; _CHP; int -> [7C3D08] |
//! | 12 | 0x0048DF30 | 48 | [a1+0x70]*f32[596C6C] + 1.0f -> [7C3E70]; return 0x7C3E28 |
//! | 13 | 0x00515DE0 | 48 | return strcmp_(eax=a1, edx=a2) == 0 |
//! | 14 | 0x0055F4E0 | 48 | if [9EEC8C]!=0 && sub_55F520(eax=ecx=edx=a1)!=0: [9EEC8C](a1); return dword[a1+0x38] |
//! | 15 | 0x0057B290 | 48 | for i=a1..1: i16_sat_add(in[2i-2], in[2i-1]) -> out[i-1] |
//! | 16 | 0x0045E600 | 49 | return a1 + dword[a1 + 4*a2] |
//! | 17 | 0x00470310 | 49 | f32(i32[7C3CFC] * f64[5942BC]) as stack arg -> sub_4BC770(eax=this, f32, 0); return 0 |
//! | 18 | 0x004703F0 | 49 | f32(i32[7C3D08] * f64[5942D4]) as stack arg -> sub_4BC770(eax=this, f32, 0); return 0 |
//! | 19 | 0x00474500 | 49 | return strcmp_(eax=dword[a1]+0x10, edx=dword[a2]+0x10) |
//! | 20 | 0x0047F3C0 | 49 | if (bx:i16)==13: [726BB4]=0; return sub_4ACA70(eax=a1,edx=a2,ebx=bx) |
//! | 21 | 0x004960E0 | 49 | if (bx:i16)==13: [729D34]=0; return sub_4ACA70(eax=a1,edx=a2,ebx=bx) |
//! | 22 | 0x004972A0 | 49 | sub_4964F0(a1, edx=0); [72ADF4]=EDX on return; return a1 |
//! | 23 | 0x004A6280 | 49 | if word[a1+0x5C]!=0: sub_545B30(eax=dword[a1+0x58]); word[a1+0x5C]=0; return a1 |
//! | 24 | 0x004B3090 | 49 | if dword[a1+0x64]!=0: sub_545B30(eax=dword[a1+0x64]); dword[a1+0x64]=0; return a1 |
//! | 25 | 0x004BCAF0 | 49 | if word[a1+0x5E]==2: sub_4BC660(a1); else sub_4BA9C0(a1); return 0 |
//! | 26 | 0x004BCB70 | 49 | if word[a1+0x5E]==2: return sub_4BC640(a1); else return sub_4BA960(a1) |
//! | 27 | 0x00559700 | 49 | getsockname(dword[a1+0x18], a2, &{20, a3}) != -1 |
//! | 28 | 0x0049CD30 | 50 | sub_49C900(a1); sub_49CA60(a1); sub_49CB30(a1); sub_49CC30(a1); return 2 |

#![allow(dead_code)]

/// Dump order used by every `R614EN_*` per-dump array.
pub const R614EN_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// Entry EA, body size, SHA-256 and FNV-1a of the dumped code bytes (identical 7/7).
pub const R614EN_EAS: [u32; 28] = [
    0x00486D40, 0x0048F870, 0x0048F8A0, 0x0048F900, 0x00495810, 0x004A3330, 0x00513B00, 0x00559380,
    0x00431920, 0x00470470, 0x00470560, 0x0048DF30, 0x00515DE0, 0x0055F4E0, 0x0057B290, 0x0045E600,
    0x00470310, 0x004703F0, 0x00474500, 0x0047F3C0, 0x004960E0, 0x004972A0, 0x004A6280, 0x004B3090,
    0x004BCAF0, 0x004BCB70, 0x00559700, 0x0049CD30,
];

pub const R614EN_SIZES: [u16; 28] = [
    47, 47, 47, 47, 47, 47, 47, 47, 48, 48, 48, 48, 48, 48, 48, 49, 49, 49, 49, 49, 49, 49, 49, 49,
    49, 49, 49, 50,
];

pub const R614EN_CODE_SHA256: [&str; 28] = [
    "de2a3884ebda7c6c7a70e023c90375c0dbcae1ae76d24ad20c5564ee7c38439e",
    "84309d70eaebfeb89c315fa318355b13debc221e2a88345b5c291697c23f8a2f",
    "c26c1351be5c7147650d677d89db1ddefbf0644710a2f1269127e1c4e350450a",
    "8878453e76c5d4368a222f2d6334e4696f01221c2b84d126c5e1a21d3f4107eb",
    "05cefe9a0970cdd25899b74645d1644525983c0be75eeaace1b56b507ad47d98",
    "ab8142f9c15671955e2a6745f94d203b81efe1fe209e786378e5f50342639466",
    "e328ce968a8c376340aa2873588699a13c45e14425cb9cb35c191b628e62bf05",
    "209fe929408a8170e69232aaa8bb938de5455b5c97fca398e1fc29389c2e1dd7",
    "b4c99abb45b09230f854bff84062f9645a7add7fe47e0b158da1abb2721ed407",
    "d6152754755d7d4737bbb6b447f0ffb4f49a0ec11b4f55472775fbd6a84df63f",
    "0367c64537aea56fc7855185505b5163898092dd701168cd639f8a4246476ad7",
    "77cf708cea86ad371e0de0ecf3e714ba67923093e22422e562c7383831de2171",
    "f720ee95631999c10e418d5765ba0c4927e325fd25b85fd141d930af6c0dcafe",
    "6ed29bffc6796ab52dfedae00f16ba79e3112e3cccd5b52d01d203b27640f514",
    "6c8c35f6c0bfb411a64467345cdbda4cdd6e9999b3a1669370e6af54bc4abe7d",
    "36031ac4a67cf9b44babd410d662467c85c6faea847f5cfe85d968a823e1934a",
    "c5f9fdc94a70eef3097a95d639adcba6ed777c61a4d213e8bfe14a769c5334da",
    "563204efeb1758217e411ce5b59d7b407fd5c8b6a9f77e0eec58a27de3e2528e",
    "14b188aba8d96bc1578d1d7bc359c7dfe1b6161b254ef5fe93aaa78f9d7dbc0a",
    "9c64b106883a4e9e72ac2538fb8fdb2d573d38c3adbb13f52d2387cacbb27bbf",
    "07c8b2c18406a546d3a21c410b747c9ecc9f11f7f1d9d99d92630a886b630b76",
    "55aba398fe74cc8af19bd70005f5f1c735734c52c9c3f591548c43b21322983b",
    "82e2226810b9e6afb616c93704c8c2dbed6dd418c373dd4116f1dbd571c2b411",
    "389ee094777002535d46ba83fa9bc71e905043118e7fb0e5a50e8011a4a60f9b",
    "5bc367257b3ed54e6fad973467e0a4a9627a728f57a96d5f776e83e0419d9eea",
    "c51b337b49ada880dc72b5091426dd33d11c3149b7af25d22999eac941a67f90",
    "8eb277a288cf5d2a09508038bd2a6c30eec4124ec6a3bd9e91cab230f043c7e8",
    "20cbf87361d9e169b4fc0257ef29e2bb8d6ee8302f41ca4e65a98ac9c8ce3bb3",
];

pub const R614EN_CODE_FNV64: [u64; 28] = [
    0x6BC782B84F640FDF,
    0x2571C1C1001A554F,
    0xDE6125A133704C4F,
    0x468EE01711121F98,
    0x785D58AB1D843B50,
    0x7C176CA3F5CE3D84,
    0x6D58FF4C33E8A15D,
    0x9C332FF6DF4F9A53,
    0xB1D033B973080690,
    0xDA0F419144676361,
    0x4BF585285FC699AA,
    0xF35798222B7E973F,
    0x4F3BFF368D006A83,
    0xBE6928234A5F48ED,
    0xAC6DA2CB60001464,
    0x416252E5B230162E,
    0x612DF15B9B7C93EC,
    0x6ACA813FC0C27D52,
    0x9B8FD09048B7F434,
    0x563278B5BF5781B6,
    0xC1FB7C7391A48B32,
    0x9BC368799C519392,
    0xE1142D0B16A8EC04,
    0x929C22B3457EDAE6,
    0xCFFA024367847EBD,
    0x9401E98DF95ECF48,
    0x4B5ABFB9731E2DBC,
    0xD26DEFC5E8EF27EB,
];

/// Dumped body per EA (7/7 identical; `pairfinal` hex shown in facts_en.json).
pub const R614EN_CODE: [&[u8]; 28] = [
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x31, 0xD2,
        0xE8, 0x8C, 0x5A, 0x03, 0x00, 0xD8, 0x0D, 0xE8, 0x63, 0x59, 0x00, 0xE8, 0xC9, 0xFE, 0x0B,
        0x00, 0xDB, 0x5D, 0xFC, 0x8B, 0x45, 0xFC, 0xA3, 0x10, 0x47, 0x7C, 0x00, 0x89, 0xEC, 0x5D,
        0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x80, 0x60,
        0x08, 0xFE, 0x8B, 0x15, 0xF4, 0x4B, 0x7C, 0x00, 0x83, 0xFA, 0x01, 0x74, 0x05, 0x83, 0xFA,
        0x02, 0x75, 0x07, 0x8B, 0x45, 0xFC, 0x80, 0x48, 0x08, 0x01, 0x31, 0xC0, 0x89, 0xEC, 0x5D,
        0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x80, 0x60,
        0x08, 0x7E, 0x8B, 0x15, 0xF4, 0x4B, 0x7C, 0x00, 0x83, 0xFA, 0x01, 0x74, 0x05, 0x83, 0xFA,
        0x02, 0x75, 0x07, 0x8B, 0x45, 0xFC, 0x80, 0x48, 0x08, 0x81, 0x31, 0xC0, 0x89, 0xEC, 0x5D,
        0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xBA, 0x84, 0x4B, 0x7C, 0x00,
        0xB8, 0x01, 0x00, 0x00, 0x00, 0xE8, 0x27, 0x14, 0x01, 0x00, 0x8B, 0x45, 0xF8, 0x89, 0x45,
        0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0xB8, 0x02, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D,
        0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xBA, 0x0E, 0x00, 0x00, 0x00,
        0xB8, 0x0D, 0x04, 0x00, 0x00, 0xE8, 0xA7, 0xF8, 0xFF, 0xFF, 0x8B, 0x45, 0xF8, 0x89, 0x45,
        0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0xB8, 0x02, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D,
        0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x15, 0x80, 0xB9, 0x72,
        0x00, 0x89, 0x15, 0x2C, 0xB8, 0x72, 0x00, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45,
        0xFC, 0xFF, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0x15, 0x30, 0xB8, 0x72, 0x00, 0x89, 0xEC, 0x5D,
        0x5A, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x31, 0xC0, 0xE8, 0x5E,
        0x39, 0x00, 0x00, 0x85, 0xC0, 0x74, 0x0E, 0xB8, 0x02, 0x00, 0x00, 0x00, 0x31, 0xDB, 0x31,
        0xD2, 0xE8, 0x3C, 0x38, 0x00, 0x00, 0xB8, 0x03, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A,
        0x5B, 0xC3,
    ],
    &[
        0x51, 0x52, 0x8B, 0x15, 0x28, 0x58, 0x5C, 0x00, 0x85, 0xD2, 0x74, 0x1E, 0x8D, 0x4A, 0xFF,
        0x89, 0x0D, 0x28, 0x58, 0x5C, 0x00, 0x85, 0xC9, 0x74, 0x08, 0xB8, 0x01, 0x00, 0x00, 0x00,
        0x5A, 0x59, 0xC3, 0xE8, 0x3E, 0x55, 0x03, 0x00, 0x85, 0xC0, 0x74, 0xEF, 0x31, 0xC0, 0x5A,
        0x59, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xF4, 0x8B, 0x40, 0x28, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x74, 0x0B,
        0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xF8, 0xEB, 0xE9, 0x8B, 0x45, 0xFC, 0x89,
        0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x31, 0xD2,
        0xE8, 0x5C, 0xC3, 0x04, 0x00, 0xD9, 0x5D, 0xFC, 0xD9, 0x45, 0xFC, 0xDC, 0x0D, 0xE4, 0x42,
        0x59, 0x00, 0xE8, 0x93, 0x67, 0x0D, 0x00, 0xDB, 0x1D, 0xFC, 0x3C, 0x7C, 0x00, 0x89, 0xEC,
        0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x31, 0xD2,
        0xE8, 0x6C, 0xC2, 0x04, 0x00, 0xD9, 0x5D, 0xFC, 0xD9, 0x45, 0xFC, 0xDC, 0x0D, 0xFC, 0x42,
        0x59, 0x00, 0xE8, 0xA3, 0x66, 0x0D, 0x00, 0xDB, 0x1D, 0x08, 0x3D, 0x7C, 0x00, 0x89, 0xEC,
        0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xC7, 0x45, 0xFC, 0x28, 0x3E,
        0x7C, 0x00, 0x8B, 0x45, 0xF8, 0x31, 0xD2, 0xE8, 0x95, 0xE8, 0x02, 0x00, 0xD8, 0x0D, 0x6C,
        0x6C, 0x59, 0x00, 0x8B, 0x45, 0xFC, 0xD9, 0xE8, 0xDE, 0xC1, 0xD9, 0x58, 0x48, 0x89, 0xEC,
        0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x8B, 0x45, 0xF8,
        0x89, 0x45, 0xFC, 0x8B, 0x55, 0xFC, 0x8B, 0x45, 0xF4, 0xE8, 0x73, 0x4B, 0x03, 0x00, 0x85,
        0xC0, 0x75, 0x09, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3, 0x31, 0xC0, 0x89,
        0xEC, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x89, 0xC2, 0x8B, 0x1D, 0x8C, 0xEC, 0x9E, 0x00, 0x89, 0xC1, 0x85, 0xDB,
        0x75, 0x07, 0x8B, 0x41, 0x38, 0x5A, 0x59, 0x5B, 0xC3, 0xE8, 0x23, 0x00, 0x00, 0x00, 0x85,
        0xC0, 0x74, 0xF0, 0x89, 0xD0, 0xFF, 0x15, 0x8C, 0xEC, 0x9E, 0x00, 0x8B, 0x41, 0x38, 0x5A,
        0x59, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x8B, 0xEC, 0x60, 0x8B, 0x4D, 0x08, 0x8B, 0x7D, 0x10, 0x8B, 0x75, 0x0C, 0x66, 0x8B,
        0x44, 0x8E, 0xFC, 0x0F, 0x6E, 0xC0, 0x66, 0x8B, 0x44, 0x8E, 0xFE, 0x0F, 0x6E, 0xC8, 0x0F,
        0xED, 0xC1, 0x0F, 0x7E, 0xC0, 0x66, 0x89, 0x44, 0x4F, 0xFE, 0x83, 0xE9, 0x01, 0x7F, 0xE0,
        0x61, 0xC9, 0xC3,
    ],
    &[
        0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x8B, 0x45,
        0xF0, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xF4, 0xC1, 0xE0, 0x02, 0x8B, 0x55, 0xFC, 0x01, 0xC2,
        0x89, 0x55, 0xF8, 0x8B, 0x45, 0xF8, 0x8B, 0x55, 0xFC, 0x8B, 0x08, 0x8D, 0x04, 0x0A, 0x89,
        0xEC, 0x5D, 0x59, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xFC, 0xDB, 0x05, 0xFC, 0x3C, 0x7C, 0x00,
        0xDC, 0x0D, 0xBC, 0x42, 0x59, 0x00, 0x6A, 0x00, 0xD9, 0x5D, 0xF8, 0xD9, 0x45, 0xF8, 0x83,
        0xEC, 0x04, 0xD9, 0x1C, 0x24, 0x8B, 0x45, 0xFC, 0xE8, 0x35, 0xC4, 0x04, 0x00, 0x31, 0xC0,
        0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xFC, 0xDB, 0x05, 0x08, 0x3D, 0x7C, 0x00,
        0xDC, 0x0D, 0xD4, 0x42, 0x59, 0x00, 0x6A, 0x00, 0xD9, 0x5D, 0xF8, 0xD9, 0x45, 0xF8, 0x83,
        0xEC, 0x04, 0xD9, 0x1C, 0x24, 0x8B, 0x45, 0xFC, 0xE8, 0x55, 0xC3, 0x04, 0x00, 0x31, 0xC0,
        0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x8B, 0x45, 0xF0,
        0x8B, 0x00, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF4, 0x8B, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x55,
        0xFC, 0x83, 0xC2, 0x10, 0x8B, 0x45, 0xF8, 0x83, 0xC0, 0x10, 0xE8, 0x43, 0x64, 0x0D, 0x00,
        0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x89, 0x5D, 0xFC,
        0x66, 0x83, 0x7D, 0xFC, 0x0D, 0x75, 0x08, 0x31, 0xD2, 0x89, 0x15, 0xB4, 0x6B, 0x72, 0x00,
        0x0F, 0xBF, 0x5D, 0xFC, 0x8B, 0x55, 0xF8, 0x8B, 0x45, 0xF4, 0xE8, 0x83, 0xD6, 0x02, 0x00,
        0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x89, 0x5D, 0xFC,
        0x66, 0x83, 0x7D, 0xFC, 0x0D, 0x75, 0x08, 0x31, 0xD2, 0x89, 0x15, 0x34, 0x9D, 0x72, 0x00,
        0x0F, 0xBF, 0x5D, 0xFC, 0x8B, 0x55, 0xF8, 0x8B, 0x45, 0xF4, 0xE8, 0x63, 0x69, 0x01, 0x00,
        0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF4, 0x89, 0x45,
        0xF8, 0x8B, 0x45, 0xF8, 0x31, 0xD2, 0xE8, 0x36, 0xF2, 0xFF, 0xFF, 0x89, 0x15, 0xF4, 0xAD,
        0x72, 0x00, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89,
        0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0x66, 0x83, 0x78, 0x5C, 0x00, 0x74, 0x14, 0x8B, 0x45, 0xFC, 0x8B, 0x40,
        0x58, 0xE8, 0x8C, 0xF8, 0x09, 0x00, 0x8B, 0x45, 0xFC, 0x66, 0xC7, 0x40, 0x5C, 0x00, 0x00,
        0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0x83, 0x78, 0x64, 0x00, 0x74, 0x0B, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x64,
        0xE8, 0x7D, 0x2A, 0x09, 0x00, 0x8B, 0x45, 0xFC, 0xC7, 0x40, 0x64, 0x00, 0x00, 0x00, 0x00,
        0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0x66, 0x83, 0x78, 0x5E, 0x02, 0x75, 0x0A, 0x8B, 0x45, 0xF8, 0xE8, 0x4F,
        0xFB, 0xFF, 0xFF, 0xEB, 0x08, 0x8B, 0x45, 0xF8, 0xE8, 0xA5, 0xDE, 0xFF, 0xFF, 0x31, 0xC0,
        0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0x66, 0x83, 0x78, 0x5E, 0x02, 0x75, 0x0C, 0x8B, 0x45, 0xF8, 0xE8, 0xAF,
        0xFA, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0xC3, 0x8B, 0x45, 0xF8, 0xE8, 0xC3, 0xDD, 0xFF, 0xFF,
        0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x51, 0x83, 0xEC, 0x04, 0xC7, 0x04, 0x24, 0x14, 0x00, 0x00, 0x00, 0x89, 0xE1, 0x51,
        0x52, 0x8B, 0x58, 0x18, 0x53, 0xE8, 0x5F, 0x51, 0x03, 0x00, 0x83, 0xF8, 0xFF, 0x74, 0x0B,
        0xB8, 0x01, 0x00, 0x00, 0x00, 0x83, 0xC4, 0x04, 0x59, 0x5B, 0xC3, 0x31, 0xC0, 0x83, 0xC4,
        0x04, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xE8, 0xBF, 0xFB,
        0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0xE8, 0x17, 0xFD, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0xE8, 0xDF,
        0xFD, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0xE8, 0xD7, 0xFE, 0xFF, 0xFF, 0xB8, 0x02, 0x00, 0x00,
        0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
];

/// Direct `call rel32` instructions as `(offset-in-body, target)`.
pub const R614EN_DIRECT_CALLS: [&[(u8, u32)]; 28] = [
    &[(15, 0x004BC7E0), (26, 0x00546C28)],
    &[],
    &[],
    &[(20, 0x004A0D40)],
    &[(20, 0x004950D0)],
    &[],
    &[(13, 0x00517470), (31, 0x00517360)],
    &[(33, 0x0058E8E4)],
    &[],
    &[(15, 0x004BC7E0), (32, 0x00546C28)],
    &[(15, 0x004BC7E0), (32, 0x00546C28)],
    &[(22, 0x004BC7E0)],
    &[(24, 0x0054A970)],
    &[(24, 0x0055F520)],
    &[],
    &[],
    &[(38, 0x004BC770)],
    &[(38, 0x004BC770)],
    &[(40, 0x0054A970)],
    &[(40, 0x004ACA70)],
    &[(40, 0x004ACA70)],
    &[(21, 0x004964F0)],
    &[(31, 0x00545B30)],
    &[(30, 0x00545B30)],
    &[(28, 0x004BC660), (38, 0x004BA9C0)],
    &[(28, 0x004BC640), (40, 0x004BA960)],
    &[(20, 0x0058E878)],
    &[
        (12, 0x0049C900),
        (20, 0x0049CA60),
        (28, 0x0049CB30),
        (36, 0x0049CC30),
    ],
];

// ---------------------------------------------------------------------------
// Dump-observed constants, globals and helper addresses (7 values in
// R614EN_DUMPS order: pairfinal, gstatecheck, gstatecheck2, inputlive,
// inputlive2, dialog, pause).
// ---------------------------------------------------------------------------

/// f32 at 0x005963E8: bits 0x42C80000 = 100.0f in 7/7 dumps.
pub const R614EN_F32_5963E8_BITS: [u32; 7] = [0x42C8_0000; 7];
/// f64 at 0x005942E4: bits 0x405FC00000000000 = 127.0 in 7/7 dumps.
pub const R614EN_F64_5942E4_BITS: [u64; 7] = [0x405F_C000_0000_0000; 7];
/// f64 at 0x005942FC: bits 0x405FC00000000000 = 127.0 in 7/7 dumps.
pub const R614EN_F64_5942FC_BITS: [u64; 7] = [0x405F_C000_0000_0000; 7];
/// f32 at 0x00596C6C: bits 0x40400000 = 3.0f in 7/7 dumps.
pub const R614EN_F32_596C6C_BITS: [u32; 7] = [0x4040_0000; 7];
/// f64 at 0x005942BC: bits 0x3F80204081020408 = 1/127 in 7/7 dumps.
pub const R614EN_F64_5942BC_BITS: [u64; 7] = [0x3F80_2040_8102_0408; 7];
/// f64 at 0x005942D4: bits 0x3F80204081020408 = 1/127 in 7/7 dumps.
pub const R614EN_F64_5942D4_BITS: [u64; 7] = [0x3F80_2040_8102_0408; 7];

/// dword_7C4710: rounded result of sub_486D40 / 100.0; 7/7 dumps = 50.
pub const R614EN_DWORD_7C4710: [i32; 7] = [50; 7];
/// dword_7C3CFC: output of sub_470470 (inverse of dbl_5942BC); 5x100 then 2x97.
pub const R614EN_DWORD_7C3CFC: [i32; 7] = [100, 100, 100, 100, 100, 97, 97];
/// dword_7C3D08: output of sub_470560 (inverse of dbl_5942D4); 5x100 then 2x97.
pub const R614EN_DWORD_7C3D08: [i32; 7] = [100, 100, 100, 100, 100, 97, 97];
/// f32 at 0x007C3E70 = [0x7C3E28 + 0x48]; bits 0x3F800000 = 1.0f in 7/7 dumps.
pub const R614EN_F32_7C3E70_BITS: [u32; 7] = [0x3F80_0000; 7];
/// dword_7C4BF4: mode tested by sub_48F870 / sub_48F8A0; 0 in 7/7 dumps.
pub const R614EN_DWORD_7C4BF4: [u32; 7] = [0; 7];
/// dword_5C5828: WSA reference counter read/decremented by sub_559380; 0 in 7/7.
pub const R614EN_DWORD_5C5828: [u32; 7] = [0; 7];
/// dword_9EEC8C: optional hook called by sub_55F4E0; 0 in 7/7 dumps.
pub const R614EN_DWORD_9EEC8C: [u32; 7] = [0; 7];
/// dword_726BB4: cleared by sub_47F3C0 when BX==13; 0 in 7/7 dumps.
pub const R614EN_DWORD_726BB4: [u32; 7] = [0; 7];
/// dword_729D34: cleared by sub_4960E0 when BX==13; 0 in 7/7 dumps.
pub const R614EN_DWORD_729D34: [u32; 7] = [0; 7];
/// dword_72ADF4: EDX written by sub_4972A0; 0 in 7/7 dumps.
pub const R614EN_DWORD_72ADF4: [u32; 7] = [0; 7];
/// dword_72B980: source copied by sub_4A3330; 0 in 7/7 dumps.
pub const R614EN_DWORD_72B980: [u32; 7] = [0; 7];
/// dword_72B82C: first destination copied by sub_4A3330; 0 in 7/7 dumps.
pub const R614EN_DWORD_72B82C: [u32; 7] = [0; 7];
/// dword_72B830: second destination copied by sub_4A3330; 0 in 7/7 dumps.
pub const R614EN_DWORD_72B830: [u32; 7] = [0; 7];

/// 16 bytes at 0x007C3E28 (returned by sub_48DF30): 7/7 identical.
pub const R614EN_BYTES_7C3E28_16: [[u8; 16]; 7] = [
    [1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0],
    [1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0],
    [1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0],
    [1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0],
    [1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0],
    [1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0],
    [1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0],
];
/// 16 bytes at byte_7C4B84: 12 zeros then 0x06 at +12 (7/7 identical).
pub const R614EN_BYTES_7C4B84_16: [[u8; 16]; 7] = [
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 6, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 6, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 6, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 6, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 6, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 6, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 6, 0, 0, 0],
];
/// First 16 dwords at 0x00853680 (lookup used by sub_513B00); all zero in 7/7.
pub const R614EN_TABLE_853680_16: [[u32; 16]; 7] = [[0; 16]; 7];

pub const R614EN_BYTE_7C4B84: u32 = 0x007C_4B84;
pub const R614EN_DECAL_7C3E28: u32 = 0x007C_3E28;
pub const R614EN_WSACLEANUP_THUNK: u32 = 0x0058_E8E4;
pub const R614EN_GETSOCKNAME_THUNK: u32 = 0x0058_E878;
pub const R614EN_49CD30_STEPS: [u32; 4] = [0x0049_C900, 0x0049_CA60, 0x0049_CB30, 0x0049_CC30];

/// Decode the `call rel32` target at `off` in a dumped body.
pub fn r614en_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let end = off.checked_add(5)?;
    if code.get(off..end)?.first() != Some(&0xE8) {
        return None;
    }
    let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
    Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
}

// ===========================================================================
// Function bodies (EA order).
// ===========================================================================

/// `sub_486D40` @ 0x00486D40: `sub_4BC7E0(a1, edx=0)` loads f32 `[a1+0x70]`
/// into ST0 (both switch arms collapse with index 0); `fmul f32[0x5963E8]`
/// (100.0f), `_CHP` (0x546C28 = rint), `fistp dword [ebp-4]`; store it to
/// dword_7C4710 and return the same int.  The uint field load is `value`.
pub fn r614en_486d40(value: f32, global_7c4710: &mut i32) -> i32 {
    let scale = f32::from_bits(R614EN_F32_5963E8_BITS[0]) as f64;
    let rounded = ((value as f64) * scale).round_ties_even() as i32;
    *global_7c4710 = rounded;
    rounded
}

/// `sub_48F870` @ 0x0048F870: clears bit 0 of byte[a1+8]; sets it again when
/// the dumped mode dword_7C4BF4 is 1 or 2.  Returns 0 in both paths.
pub fn r614en_48f870(mode_7c4bf4: u32, flags_at_a1_plus_8: &mut u8) -> i32 {
    *flags_at_a1_plus_8 &= 0xFE;
    if mode_7c4bf4 == 1 || mode_7c4bf4 == 2 {
        *flags_at_a1_plus_8 |= 0x01;
    }
    0
}

/// `sub_48F8A0` @ 0x0048F8A0: clears bits 7 and 0 (`and 0x7E`) of byte[a1+8];
/// sets both again (`or 0x81`) when dword_7C4BF4 is 1 or 2.  Returns 0.
pub fn r614en_48f8a0(mode_7c4bf4: u32, flags_at_a1_plus_8: &mut u8) -> i32 {
    *flags_at_a1_plus_8 &= 0x7E;
    if mode_7c4bf4 == 1 || mode_7c4bf4 == 2 {
        *flags_at_a1_plus_8 |= 0x81;
    }
    0
}

/// `sub_48F900` @ 0x0048F900: `sub_4A0D40(eax=1, edx=&byte_7C4B84, ecx=entry
/// ECX)`; the saved incoming EAX is only copied to a dead stack slot and the
/// function returns 2 after the call.  Closure args are `(eax, edx, ecx)`.
pub fn r614en_48f900(ecx_entry: u32, call_4a0d40: impl FnOnce(u32, u32, u32)) -> i32 {
    call_4a0d40(1, R614EN_BYTE_7C4B84, ecx_entry);
    2
}

/// `sub_495810` @ 0x00495810: `sub_4950D0(eax=0x40D, edx=14)` (disassembly
/// at +10 `BA 0E000000`, +15 `B8 0D040000`, +20 call 0x4950D0), then returns 2.
/// Closure args are `(eax, edx)`; entry ECX is not read by the body.
pub fn r614en_495810(call_4950d0: impl FnOnce(u32, u32)) -> i32 {
    call_4950d0(0x40D, 14);
    2
}

/// `sub_4A3330` @ 0x004A3330: reads dword_72B980 once into EDX and stores it
/// to both dword_72B82C and dword_72B830 (the stores straddle a dead local
/// `inc`), then returns 0.  All three dump globals are zero in 7/7 dumps.
pub fn r614en_4a3330(source_72b980: u32, dst_72b82c: &mut u32, dst_72b830: &mut u32) -> i32 {
    *dst_72b82c = source_72b980;
    *dst_72b830 = source_72b980;
    0
}

/// `sub_513B00` @ 0x00513B00: lookup `dword_853680[a1]` via leaf sub_517470
/// (EAX-only, preserves ECX); when non-zero calls `sub_517360(eax=2, edx=0,
/// ecx=entry ECX, ebx=0)`.  Always returns 3.  Closure args are
/// `(eax, edx, ecx, ebx)`; the first 16 table dwords are zero in all dumps.
pub fn r614en_513b00(
    a1: u32,
    ecx_entry: u32,
    lookup_517470: impl FnOnce(u32) -> u32,
    call_517360: impl FnOnce(u32, u32, u32, u32),
) -> i32 {
    if lookup_517470(a1) != 0 {
        call_517360(2, 0, ecx_entry, 0);
    }
    3
}

/// `sub_559380` @ 0x00559380: WSA refcount release.  Old count 0 returns 0
/// without touching it.  Otherwise decrements; old count > 1 returns 1 without
/// calling the cleanup thunk.  For old count == 1 the direct call at +33 to
/// 0x0058E8E4 (jmp [0x58F73C], WSACleanup) is made, returning 1 only when the
/// thunk returns 0.  dword_5C5828 is 0 in 7/7 dumps.
pub fn r614en_559380(count_5c5828: &mut u32, wsacleanup_58e8e4: impl FnOnce() -> i32) -> i32 {
    let old = *count_5c5828;
    if old == 0 {
        return 0;
    }
    *count_5c5828 = old - 1;
    if old != 1 || wsacleanup_58e8e4() == 0 {
        1
    } else {
        0
    }
}

/// `sub_431920` @ 0x00431920: follow dword[node+0x28] while it is non-zero
/// and return the last non-null node (the start node when the first link is 0).
pub fn r614en_431920(start: u32, next_node_plus_28: impl Fn(u32) -> u32) -> u32 {
    let mut node = start;
    loop {
        let next = next_node_plus_28(node);
        if next == 0 {
            return node;
        }
        node = next;
    }
}

/// `sub_470470` @ 0x00470470: `sub_4BC7E0(a1, edx=0)` returns f32 `[a1+0x70]`;
/// `fmul f64[0x5942E4]` (127.0), `_CHP`/rint, `fistp dword [0x7C3CFC]`.
/// The dumped global is 5x100 then 2x97; the function has no return value.
pub fn r614en_470470(value: f32, global_7c3cfc: &mut i32) {
    let scale = f64::from_bits(R614EN_F64_5942E4_BITS[0]);
    *global_7c3cfc = ((value as f64) * scale).round_ties_even() as i32;
}

/// `sub_470560` @ 0x00470560: same as sub_470470 with `f64[0x5942FC]`
/// (127.0) and destination `dword[0x7C3D08]` (5x100 then 2x97 in dumps).
pub fn r614en_470560(value: f32, global_7c3d08: &mut i32) {
    let scale = f64::from_bits(R614EN_F64_5942FC_BITS[0]);
    *global_7c3d08 = ((value as f64) * scale).round_ties_even() as i32;
}

/// `sub_48DF30` @ 0x0048DF30: `sub_4BC7E0(a1, edx=0)` f32 `[a1+0x70]`
/// `* f32[0x596C6C]` (3.0f) `+ 1.0f` -> f32 at `[0x7C3E28+0x48]`
/// (0x007C3E70).  Returns EAX = 0x007C3E28; its first 16 dumped bytes are
/// `01000000 00000000 01000000 01000000` and [0x7C3E70] is 1.0f in 7/7 dumps.
pub fn r614en_48df30(value: f32, global_7c3e70: &mut f32) -> u32 {
    let scale = f32::from_bits(R614EN_F32_596C6C_BITS[0]) as f64;
    *global_7c3e70 = ((value as f64) * scale + 1.0) as f32;
    R614EN_DECAL_7C3E28
}

/// `sub_515DE0` @ 0x00515DE0: `return strcmp_(eax=a1, edx=a2) == 0`.
/// The dumped `test eax,eax; jne` path returns 1 for zero and 0 otherwise.
pub fn r614en_515de0(a1: u32, a2: u32, strcmp_54a970: impl FnOnce(u32, u32) -> i32) -> i32 {
    if strcmp_54a970(a1, a2) == 0 { 1 } else { 0 }
}

/// `sub_55F4E0` @ 0x0055F4E0: `a1` enters EAX; EDX and ECX are also set to
/// `a1`.  `hook = dword_9EEC8C` (0 in 7/7 dumps).  If hook is null the probe
/// is not called; otherwise `sub_55F520(eax=a1)` is called, and a non-zero
/// result calls `hook(eax=a1)`.  In every path returns dword[a1+0x38], read
/// at the end.  `hook` is `Option` to model the dumped null pointer.
pub fn r614en_55f4e0<H: FnOnce(u32)>(
    a1: u32,
    field_38: &u32,
    hook_9eec8c: Option<H>,
    probe_55f520: impl FnOnce(u32) -> i32,
) -> u32 {
    if let Some(hook) = hook_9eec8c {
        if probe_55f520(a1) != 0 {
            hook(a1);
        }
    }
    *field_38
}

/// `sub_57B290` @ 0x0057B290: cdecl `(count@[esp+4], input@[esp+8],
/// output@[esp+0xc])`.  With ECX=count, EDI=output, ESI=input the do-while
/// computes for i=count..1 `output[i-1] = paddsw(input[2*i-2],
/// input[2*i-1])` (signed 16-bit saturating add; `0F ED C1`).  Positive count
/// only: count==0 executes the do-body once with underflowed addresses in the
/// original, so this Rust model asserts count>=1.
pub fn r614en_57b290(count: u32, input: &[i16], output: &mut [i16]) {
    let n = count as usize;
    assert!(n >= 1);
    assert!(input.len() >= 2 * n && output.len() >= n);
    for i in (0..n).rev() {
        output[i] = input[2 * i].saturating_add(input[2 * i + 1]);
    }
}

/// `sub_45E600` @ 0x0045E600: EAX=a1 base, EDX=a2 index.  `shl eax,2`, add
/// base, load `ecx=[base+4*index]`, `lea eax,[base+ecx]`; returns that
/// base-relative resolved pointer.  `read_rel` is the dword load at the slot.
pub fn r614en_45e600(base: u32, index: u32, read_rel: impl FnOnce(u32) -> u32) -> u32 {
    let slot = base.wrapping_add(index.wrapping_mul(4));
    base.wrapping_add(read_rel(slot))
}

/// `sub_470310` @ 0x00470310: EAX=this.  `fild i32[0x7C3CFC]` * f64[0x5942BC]
/// (1/127), `fstp f32` then pass that float as cdecl stack arg with 0, calling
/// `sub_4BC770(eax=this, f32, 0)`; returns 0.  Closure args `(this, f32, 0)`.
/// Dumped i32[7C3CFC] = 5x100 + 2x97.
pub fn r614en_470310(
    this_a1: u32,
    global_7c3cfc: i32,
    call_4bc770: impl FnOnce(u32, f32, u32),
) -> i32 {
    let scale = f64::from_bits(R614EN_F64_5942BC_BITS[0]);
    let value = (global_7c3cfc as f64 * scale) as f32;
    call_4bc770(this_a1, value, 0);
    0
}

/// `sub_4703F0` @ 0x004703F0: EAX=this.  `fild i32[0x7C3D08]` * f64[0x5942D4]
/// (1/127) -> f32 stack arg -> `sub_4BC770(eax=this, f32, 0)`; returns 0.
/// Dumped i32[7C3D08] = 5x100 + 2x97.
pub fn r614en_4703f0(
    this_a1: u32,
    global_7c3d08: i32,
    call_4bc770: impl FnOnce(u32, f32, u32),
) -> i32 {
    let scale = f64::from_bits(R614EN_F64_5942D4_BITS[0]);
    let value = (global_7c3d08 as f64 * scale) as f32;
    call_4bc770(this_a1, value, 0);
    0
}

/// `sub_474500` @ 0x00474500: EAX=a1, EDX=a2 are pointers to pointer slots;
/// loads P=*a1, Q=*a2, then calls `strcmp_(eax=P+0x10, edx=Q+0x10)` and
/// returns its int.  The `+0x10` is the string field inside each object.
pub fn r614en_474500(
    slot_a1: &u32,
    slot_a2: &u32,
    strcmp_54a970: impl FnOnce(u32, u32) -> i32,
) -> i32 {
    let p = *slot_a1;
    let q = *slot_a2;
    strcmp_54a970(p.wrapping_add(0x10), q.wrapping_add(0x10))
}

/// `sub_47F3C0` @ 0x0047F3C0: EAX=a1, EDX=a2, BX=i16 a3.  If a3 == 13,
/// zero dword_726BB4.  Then `return sub_4ACA70(eax=a1, edx=a2, ebx=signext(a3))`.
/// Dumped dword_726BB4 = 0 in 7/7 dumps.
pub fn r614en_47f3c0(
    a1: u32,
    a2: u32,
    a3_bx: i16,
    global_726bb4: &mut u32,
    call_4aca70: impl FnOnce(u32, u32, i16) -> i32,
) -> i32 {
    if a3_bx == 13 {
        *global_726bb4 = 0;
    }
    call_4aca70(a1, a2, a3_bx)
}

/// `sub_4960E0` @ 0x004960E0: same shape as sub_47F3C0, but clears
/// dword_729D34 when the BX argument equals 13 (0 in 7/7 dumps), then
/// forwards `(eax=a1, edx=a2, ebx=signext(a3))` to sub_4ACA70.
pub fn r614en_4960e0(
    a1: u32,
    a2: u32,
    a3_bx: i16,
    global_729d34: &mut u32,
    call_4aca70: impl FnOnce(u32, u32, i16) -> i32,
) -> i32 {
    if a3_bx == 13 {
        *global_729d34 = 0;
    }
    call_4aca70(a1, a2, a3_bx)
}

/// `sub_4972A0` @ 0x004972A0: calls `sub_4964F0(eax=a1, edx=0)`, stores
/// whatever EDX the callee returned into dword_72ADF4 (0 in 7/7 dumps), and
/// returns the saved original a1.  `callee_edx` is that EDX-on-return value.
/// (The callee's last loop iteration leaves EDX=signext(hi16 read at +464.)
pub fn r614en_4972a0(
    a1: u32,
    global_72adf4: &mut u32,
    call_4964f0_edx: impl FnOnce(u32) -> u32,
) -> u32 {
    *global_72adf4 = call_4964f0_edx(a1);
    a1
}

/// `sub_4A6280` @ 0x004A6280: EAX=a1.  If word[a1+0x5C] != 0, load EAX =
/// dword[a1+0x58] and call sub_545B30(eax=that), then zero word[a1+0x5C].
/// Returns EAX=a1 (also on the skip path).  Hex-Rays prints an unused a2@ECX,
/// but the dumped bytes at +25/+28 load the argument in EAX; ECX is not read.
pub fn r614en_4a6280(
    a1: u32,
    flag_5c: &mut u16,
    ptr_58: u32,
    release_545b30: impl FnOnce(u32),
) -> u32 {
    if *flag_5c != 0 {
        release_545b30(ptr_58);
        *flag_5c = 0;
    }
    a1
}

/// `sub_4B3090` @ 0x004B3090: EAX=a1.  If dword[a1+0x64] != 0, load EAX =
/// dword[a1+0x64] and call sub_545B30(eax=that); then always store 0 to
/// dword[a1+0x64].  Returns EAX=a1 in both paths.
pub fn r614en_4b3090(a1: u32, field_64: &mut u32, release_545b30: impl FnOnce(u32)) -> u32 {
    let ptr = *field_64;
    if ptr != 0 {
        release_545b30(ptr);
    }
    *field_64 = 0;
    a1
}

/// `sub_4BCAF0` @ 0x004BCAF0: EAX=a1 (pointer to words).  If word[a1+0x5E]
/// == 2 call sub_4BC660(eax=a1), else call sub_4BA9C0(eax=a1); both paths
/// reconverge at `xor eax,eax` and return 0.
pub fn r614en_4bcaf0(
    a1: u32,
    type_5e: u16,
    call_4bc660: impl FnOnce(u32),
    call_4ba9c0: impl FnOnce(u32),
) -> i32 {
    if type_5e == 2 {
        call_4bc660(a1);
    } else {
        call_4ba9c0(a1);
    }
    0
}

/// `sub_4BCB70` @ 0x004BCB70: EAX=a1.  If word[a1+0x5E] == 2 returns
/// `sub_4BC640(a1)`, else returns `sub_4BA960(a1)`; there is no `xor eax,eax`
/// after either call, so the chosen callee's EAX is the function result.
pub fn r614en_4bcb70(
    a1: u32,
    type_5e: u16,
    call_4bc640: impl FnOnce(u32) -> u32,
    call_4ba960: impl FnOnce(u32) -> u32,
) -> u32 {
    if type_5e == 2 {
        call_4bc640(a1)
    } else {
        call_4ba960(a1)
    }
}

/// `sub_559700` @ 0x00559700: EAX=a1, EDX=sockaddr, ECX=a3.  Builds the
/// 8-byte socklen pair `[len=20, capacity=a3]` on the stack, loads
/// `handle = dword[a1+0x18]`, and calls the getsockname thunk 0x0058E878
/// (jmp [0x58F724]).  Returns 1 when the result is not -1, else 0.
pub fn r614en_559700(
    handle_at_a1_plus_0x18: u32,
    sockaddr_edx: u32,
    capacity_ecx: u32,
    getsockname_58e878: impl FnOnce(u32, u32, [u32; 2]) -> i32,
) -> u32 {
    let namelen = [20u32, capacity_ecx];
    if getsockname_58e878(handle_at_a1_plus_0x18, sockaddr_edx, namelen) != -1 {
        1
    } else {
        0
    }
}

/// `sub_49CD30` @ 0x0049CD30: EAX=a1.  Calls sub_49C900, sub_49CA60,
/// sub_49CB30 and sub_49CC30 in that order, each time reloading EAX from the
/// saved a1; then returns 2.  `call_step(a1, target)` receives each target.
pub fn r614en_49cd30(a1: u32, mut call_step: impl FnMut(u32, u32)) -> i32 {
    for &target in &R614EN_49CD30_STEPS {
        call_step(a1, target);
    }
    2
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[test]
    fn r614en_dump_code_tables_match_28_bodies_and_31_direct_calls() {
        assert_eq!(R614EN_EAS.len(), 28);
        assert_eq!(R614EN_SIZES.len(), 28);
        assert_eq!(R614EN_CODE_SHA256.len(), 28);
        assert_eq!(R614EN_CODE_FNV64.len(), 28);
        assert_eq!(R614EN_CODE.len(), 28);
        assert_eq!(R614EN_DIRECT_CALLS.len(), 28);
        assert_eq!(R614EN_EAS[0], 0x0048_6D40);
        assert_eq!(R614EN_EAS[7], 0x0055_9380);
        assert_eq!(R614EN_EAS[8], 0x0043_1920);
        assert_eq!(R614EN_EAS[15], 0x0045_E600);
        assert_eq!(R614EN_EAS[27], 0x0049_CD30);
        let mut total = 0usize;
        let mut calls = 0usize;
        for i in 0..28 {
            assert_eq!(R614EN_CODE[i].len(), R614EN_SIZES[i] as usize);
            assert_eq!(R614EN_CODE_SHA256[i].len(), 64);
            total += R614EN_CODE[i].len();
            for &(off, target) in R614EN_DIRECT_CALLS[i] {
                assert_eq!(
                    r614en_call_target(R614EN_CODE[i], R614EN_EAS[i], off as usize),
                    Some(target),
                    "EA {:#x} call at +{}",
                    R614EN_EAS[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(total, 1350);
        assert_eq!(calls, 31);
        assert_eq!(R614EN_SIZES.iter().filter(|s| **s == 47).count(), 8);
        assert_eq!(R614EN_SIZES.iter().filter(|s| **s == 48).count(), 7);
        assert_eq!(R614EN_SIZES.iter().filter(|s| **s == 49).count(), 12);
        assert_eq!(R614EN_SIZES.iter().filter(|s| **s == 50).count(), 1);
        assert_eq!(
            R614EN_CODE_SHA256[0],
            "de2a3884ebda7c6c7a70e023c90375c0dbcae1ae76d24ad20c5564ee7c38439e"
        );
        assert_eq!(R614EN_CODE_FNV64[0], 0x6BC7_82B8_4F64_0FDF);
        assert_eq!(
            R614EN_CODE_SHA256[27],
            "20cbf87361d9e169b4fc0257ef29e2bb8d6ee8302f41ca4e65a98ac9c8ce3bb3"
        );
        assert_eq!(R614EN_CODE_FNV64[27], 0xD26D_EFC5_E8EF_27EB);
        // Exact call target list of the four-call epilogue.
        assert_eq!(
            R614EN_DIRECT_CALLS[27],
            &[
                (12, 0x0049_C900),
                (20, 0x0049_CA60),
                (28, 0x0049_CB30),
                (36, 0x0049_CC30)
            ]
        );
        // Dump-encoded immediates used by the register-contract tests below.
        assert_eq!(
            &R614EN_CODE[3][10..20],
            &[0xBA, 0x84, 0x4B, 0x7C, 0x00, 0xB8, 1, 0, 0, 0]
        );
        assert_eq!(
            &R614EN_CODE[4][10..20],
            &[0xBA, 0x0E, 0, 0, 0, 0xB8, 0x0D, 0x04, 0, 0]
        );
        assert_eq!(&R614EN_CODE[14][29..32], &[0x0F, 0xED, 0xC1]); // paddsw mm0,mm1
        assert_eq!(&R614EN_CODE[26][5..12], &[0xC7, 0x04, 0x24, 0x14, 0, 0, 0]);
        assert_eq!(&R614EN_CODE[26][25..29], &[0x83, 0xF8, 0xFF, 0x74]); // cmp eax,-1; je
        assert_eq!(&R614EN_CODE[27][12..17], &[0xE8, 0xBF, 0xFB, 0xFF, 0xFF]);
    }

    #[test]
    fn r614en_dump_constant_bits_and_globals_are_exact_in_7_dumps() {
        assert_eq!(R614EN_F32_5963E8_BITS, [0x42C8_0000; 7]);
        assert_eq!(f32::from_bits(R614EN_F32_5963E8_BITS[0]), 100.0);
        assert_eq!(R614EN_F64_5942E4_BITS, [0x405F_C000_0000_0000; 7]);
        assert_eq!(f64::from_bits(R614EN_F64_5942E4_BITS[0]), 127.0);
        assert_eq!(R614EN_F64_5942FC_BITS, [0x405F_C000_0000_0000; 7]);
        assert_eq!(f64::from_bits(R614EN_F64_5942FC_BITS[0]), 127.0);
        assert_eq!(f32::from_bits(R614EN_F32_596C6C_BITS[0]), 3.0);
        assert_eq!(R614EN_F64_5942BC_BITS, [0x3F80_2040_8102_0408; 7]);
        assert_eq!(R614EN_F64_5942D4_BITS, [0x3F80_2040_8102_0408; 7]);
        let inv127 = f64::from_bits(R614EN_F64_5942BC_BITS[0]);
        assert_eq!(inv127, 1.0f64 / 127.0f64);
        assert_eq!(R614EN_DWORD_7C4710, [50; 7]);
        assert_eq!(R614EN_DWORD_7C3CFC, [100, 100, 100, 100, 100, 97, 97]);
        assert_eq!(R614EN_DWORD_7C3D08, [100, 100, 100, 100, 100, 97, 97]);
        assert_eq!(R614EN_F32_7C3E70_BITS, [0x3F80_0000; 7]);
        assert_eq!(f32::from_bits(R614EN_F32_7C3E70_BITS[0]), 1.0);
        assert_eq!(R614EN_DWORD_7C4BF4, [0; 7]);
        assert_eq!(R614EN_DWORD_5C5828, [0; 7]);
        assert_eq!(R614EN_DWORD_9EEC8C, [0; 7]);
        assert_eq!(R614EN_DWORD_726BB4, [0; 7]);
        assert_eq!(R614EN_DWORD_729D34, [0; 7]);
        assert_eq!(R614EN_DWORD_72ADF4, [0; 7]);
        assert_eq!(R614EN_DWORD_72B980, [0; 7]);
        assert_eq!(R614EN_DWORD_72B82C, [0; 7]);
        assert_eq!(R614EN_DWORD_72B830, [0; 7]);
        assert_eq!(R614EN_TABLE_853680_16, [[0u32; 16]; 7]);
        assert_eq!(R614EN_BYTES_7C3E28_16.iter().all(|b| b.len() == 16), true);
        assert_eq!(
            R614EN_BYTES_7C3E28_16[0],
            [1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0]
        );
        assert_eq!(R614EN_BYTES_7C4B84_16[0][0..4], [0, 0, 0, 0]);
        assert_eq!(R614EN_BYTES_7C4B84_16[0][12..16], [6, 0, 0, 0]);
        assert!(
            R614EN_BYTES_7C3E28_16
                .iter()
                .all(|b| *b == R614EN_BYTES_7C3E28_16[0])
        );
        assert!(
            R614EN_BYTES_7C4B84_16
                .iter()
                .all(|b| *b == R614EN_BYTES_7C4B84_16[0])
        );
        assert_eq!(R614EN_WSACLEANUP_THUNK, 0x0058_E8E4);
        assert_eq!(R614EN_GETSOCKNAME_THUNK, 0x0058_E878);
    }

    #[test]
    fn r614en_486d40_scales_100_rounds_nearest_even_and_stores_7c4710() {
        let mut g = -1;
        assert_eq!(r614en_486d40(0.5, &mut g), 50);
        assert_eq!(g, 50);
        assert_eq!(R614EN_DWORD_7C4710[0], g);
        assert_eq!(r614en_486d40(1.0, &mut g), 100);
        assert_eq!(g, 100);
        assert_eq!(r614en_486d40(0.0, &mut g), 0);
        assert_eq!(r614en_486d40(0.125, &mut g), 12);
        assert_eq!(r614en_486d40(0.375, &mut g), 38);
        assert_eq!(r614en_486d40(-0.5, &mut g), -50);
        assert_eq!(g, -50);
        assert_eq!(
            R614EN_DIRECT_CALLS[0],
            &[(15, 0x004B_C7E0), (26, 0x0054_6C28)]
        );
    }

    #[test]
    fn r614en_48f870_48f8a0_apply_dumped_masks_only_for_modes_1_2() {
        for mode in 0u32..5 {
            for init in [0u8, 1, 0x55, 0x7F, 0x80, 0xFE, 0xFF] {
                let mut a = init;
                let ra = r614en_48f870(mode, &mut a);
                let want_a = if mode == 1 || mode == 2 {
                    (init & 0xFE) | 1
                } else {
                    init & 0xFE
                };
                assert_eq!((ra, a), (0, want_a), "48F870 mode {mode} init {init:#x}");
                let mut b = init;
                let rb = r614en_48f8a0(mode, &mut b);
                let want_b = if mode == 1 || mode == 2 {
                    (init & 0x7E) | 0x81
                } else {
                    init & 0x7E
                };
                assert_eq!((rb, b), (0, want_b), "48F8A0 mode {mode} init {init:#x}");
            }
        }
        // Dumped mode is 0 in all seven dumps: both clear-only paths.
        let mut f = 0xFFu8;
        assert_eq!(r614en_48f870(R614EN_DWORD_7C4BF4[0], &mut f), 0);
        assert_eq!(f, 0xFE);
        let mut g = 0x7Fu8;
        assert_eq!(r614en_48f8a0(R614EN_DWORD_7C4BF4[0], &mut g), 0);
        assert_eq!(g, 0x7E);
    }

    #[test]
    fn r614en_48f900_495810_call_contracts_and_return_two() {
        let seen = RefCell::new((0u32, 0u32, 0u32));
        let r = r614en_48f900(0x1122_3344, |eax, edx, ecx| {
            *seen.borrow_mut() = (eax, edx, ecx);
            assert_eq!(edx, 0x007C_4B84);
        });
        assert_eq!(r, 2);
        assert_eq!(*seen.borrow(), (1, R614EN_BYTE_7C4B84, 0x1122_3344));
        assert_eq!(R614EN_BYTES_7C4B84_16[0][0..4], [0, 0, 0, 0]);

        let seen2 = Cell::new((0u32, 0u32));
        let r = r614en_495810(|eax, edx| seen2.set((eax, edx)));
        assert_eq!(r, 2);
        assert_eq!(seen2.get(), (0x40D, 14));
        assert_eq!(seen2.get(), (1037, 14));
        assert_eq!(R614EN_DIRECT_CALLS[3], &[(20, 0x004A_0D40)]);
        assert_eq!(R614EN_DIRECT_CALLS[4], &[(20, 0x0049_50D0)]);
    }

    #[test]
    fn r614en_4a3330_copies_72b980_to_both_slots_and_returns_zero() {
        let mut a = 0xAAAA_AAAAu32;
        let mut b = 0xBBBB_BBBBu32;
        assert_eq!(r614en_4a3330(0x1234_5678, &mut a, &mut b), 0);
        assert_eq!((a, b), (0x1234_5678, 0x1234_5678));
        // Dumped source and both destinations are all zero in 7/7 dumps.
        let mut a = R614EN_DWORD_72B82C[0];
        let mut b = R614EN_DWORD_72B830[0];
        assert_eq!(r614en_4a3330(R614EN_DWORD_72B980[0], &mut a, &mut b), 0);
        assert_eq!((a, b), (0, 0));
    }

    #[test]
    fn r614en_513b00_lookup_gates_cleanup_and_always_returns_three() {
        let mut cleanup_called = false;
        let r = r614en_513b00(
            3,
            0xCAFE_BABE,
            |i| {
                assert_eq!(i, 3);
                R614EN_TABLE_853680_16[0][3]
            },
            |_, _, _, _| cleanup_called = true,
        );
        assert_eq!(r, 3);
        assert!(!cleanup_called);

        let seen = Cell::new((0u32, 0u32, 0u32, 0u32));
        let r = r614en_513b00(
            1,
            0xCAFE_BABE,
            |i| {
                assert_eq!(i, 1);
                1
            },
            |eax, edx, ecx, ebx| seen.set((eax, edx, ecx, ebx)),
        );
        assert_eq!(r, 3);
        assert_eq!(seen.get(), (2, 0, 0xCAFE_BABE, 0));
        assert_eq!(
            R614EN_DIRECT_CALLS[6],
            &[(13, 0x0051_7470), (31, 0x0051_7360)]
        );
    }

    #[test]
    fn r614en_559380_refcount_and_wsacleanup_short_circuit() {
        let mut count = R614EN_DWORD_5C5828[0]; // dumped 0 in 7/7
        let mut called = false;
        assert_eq!(
            r614en_559380(&mut count, || {
                called = true;
                0
            }),
            0
        );
        assert_eq!(count, 0);
        assert!(!called);

        let mut count = 3u32;
        let mut called = false;
        assert_eq!(
            r614en_559380(&mut count, || {
                called = true;
                0
            }),
            1
        );
        assert_eq!(count, 2);
        assert!(!called);

        let mut count = 1u32;
        let mut called = false;
        assert_eq!(
            r614en_559380(&mut count, || {
                called = true;
                0
            }),
            1
        );
        assert_eq!(count, 0);
        assert!(called);

        let mut count = 1u32;
        assert_eq!(r614en_559380(&mut count, || 5), 0);
        assert_eq!(count, 0);
        assert_eq!(R614EN_DIRECT_CALLS[7], &[(33, 0x0058_E8E4)]);
        assert_eq!(R614EN_WSACLEANUP_THUNK, 0x0058_E8E4);
    }

    #[test]
    fn r614en_431920_follows_dword_plus_28_chain_to_its_tail() {
        let visited = RefCell::new(Vec::<u32>::new());
        let next = |node: u32| {
            visited.borrow_mut().push(node);
            match node {
                0x1000 => 0x2000,
                0x2000 => 0x3000,
                0x3000 => 0,
                _ => 0xDEAD,
            }
        };
        assert_eq!(r614en_431920(0x1000, next), 0x3000);
        assert_eq!(*visited.borrow(), [0x1000, 0x2000, 0x3000]);
        // One already at the tail: reads its +0x28 slot once (zero) and stops.
        assert_eq!(
            r614en_431920(0x3000, |x| {
                assert_eq!(x, 0x3000);
                0
            }),
            0x3000
        );
        let start = 0x7777_0000u32;
        assert_eq!(
            r614en_431920(start, |x| {
                assert_eq!(x, start);
                0
            }),
            start
        );
        assert_eq!(&R614EN_CODE[8][18..21], &[0x8B, 0x40, 0x28]);
    }

    #[test]
    fn r614en_470470_470560_scale_dump_values_by_127_and_rint() {
        let mut g = -1;
        r614en_470470(1.0, &mut g);
        assert_eq!(g, 127);
        r614en_470470(0.5, &mut g);
        assert_eq!(g, 64);
        r614en_470470(0.25, &mut g);
        assert_eq!(g, 32);
        r614en_470470(-0.5, &mut g);
        assert_eq!(g, -64);
        r614en_470470(0.0, &mut g);
        assert_eq!(g, 0);

        let mut g = -1;
        r614en_470560(1.0, &mut g);
        assert_eq!(g, 127);
        r614en_470560(0.5, &mut g);
        assert_eq!(g, 64);
        r614en_470560(0.25, &mut g);
        assert_eq!(g, 32);
        r614en_470560(-0.5, &mut g);
        assert_eq!(g, -64);
        r614en_470560(0.0, &mut g);
        assert_eq!(g, 0);
        assert_eq!(
            R614EN_DIRECT_CALLS[9],
            &[(15, 0x004B_C7E0), (32, 0x0054_6C28)]
        );
        assert_eq!(
            R614EN_DIRECT_CALLS[10],
            &[(15, 0x004B_C7E0), (32, 0x0054_6C28)]
        );
    }

    #[test]
    fn r614en_48df30_scales_into_7c3e70_and_returns_the_decal_7c3e28() {
        let mut slot = f32::NAN;
        assert_eq!(r614en_48df30(0.0, &mut slot), 0x007C_3E28);
        assert_eq!(slot.to_bits(), R614EN_F32_7C3E70_BITS[0]);
        assert_eq!(slot, 1.0);
        assert_eq!(r614en_48df30(1.0, &mut slot), R614EN_DECAL_7C3E28);
        assert_eq!(slot, 4.0);
        assert_eq!(r614en_48df30(0.5, &mut slot), R614EN_DECAL_7C3E28);
        assert_eq!(slot, 2.5);
        assert_eq!(r614en_48df30(2.0, &mut slot), R614EN_DECAL_7C3E28);
        assert_eq!(slot, 7.0);
        assert_eq!(R614EN_DIRECT_CALLS[11], &[(22, 0x004B_C7E0)]);
        assert_eq!(R614EN_BYTES_7C3E28_16[0][0], 1);
    }

    #[test]
    fn r614en_515de0_returns_true_only_when_strcmp_reports_zero() {
        let seen = Cell::new((0u32, 0u32));
        let r = r614en_515de0(0x1111, 0x2222, |a, b| {
            seen.set((a, b));
            0
        });
        assert_eq!((r, seen.get()), (1, (0x1111, 0x2222)));
        for d in [-1i32, 1, 0x7FFF_FFFF] {
            let r = r614en_515de0(0x100, 0x200, |a, b| {
                assert_eq!((a, b), (0x100, 0x200));
                d
            });
            assert_eq!(r, 0, "strcmp {d}");
        }
        assert_eq!(R614EN_DIRECT_CALLS[12], &[(24, 0x0054_A970)]);
    }

    #[test]
    fn r614en_55f4e0_null_hook_skips_probe_and_nonzero_probe_calls_hook() {
        let probe_called = Cell::new(false);
        let field = 0x1234_5678u32;
        let r = r614en_55f4e0(0x1000, &field, None::<fn(u32)>, |a| {
            assert_eq!(a, 0x1000);
            probe_called.set(true);
            1
        });
        assert_eq!(r, field);
        assert!(!probe_called.get()); // hook ninec8c was null in all 7 dumps

        let hook_called = Cell::new(false);
        let r = r614en_55f4e0(
            0x2000,
            &field,
            Some(|a: u32| {
                assert_eq!(a, 0x2000);
                hook_called.set(true);
            }),
            |a| {
                assert_eq!(a, 0x2000);
                0
            },
        );
        assert_eq!(r, field);
        assert!(!hook_called.get());

        let events = RefCell::new(Vec::<&'static str>::new());
        let r = r614en_55f4e0(
            0x3000,
            &field,
            Some(|a: u32| {
                assert_eq!(a, 0x3000);
                events.borrow_mut().push("hook");
            }),
            |a| {
                assert_eq!(a, 0x3000);
                events.borrow_mut().push("probe");
                7
            },
        );
        assert_eq!(r, field);
        assert_eq!(*events.borrow(), ["probe", "hook"]);
        assert_eq!(R614EN_DIRECT_CALLS[13], &[(24, 0x0055_F520)]);
    }

    #[test]
    fn r614en_57b290_adds_signed_words_with_saturation_and_writes_output() {
        let input = [32767i16, 1, -32768, -1, 30000, 30000, -30000, -30000];
        let mut out = [-1i16; 4];
        r614en_57b290(4, &input, &mut out);
        assert_eq!(out, [32767, -32768, 32767, -32768]);
        let input2 = [1i16, 2, -2, -1, 100, -250];
        let mut out2 = [0i16; 3];
        r614en_57b290(3, &input2, &mut out2);
        assert_eq!(out2, [3, -3, -150]);
        let mut one = [0i16; 1];
        r614en_57b290(1, &[123, -23], &mut one);
        assert_eq!(one, [100]);
        assert!(R614EN_CODE[14].windows(3).any(|w| w == [0x0F, 0xED, 0xC1]));
        assert_eq!(
            &R614EN_CODE[14][32..38],
            &[0x0F, 0x7E, 0xC0, 0x66, 0x89, 0x44]
        );
    }

    #[test]
    fn r614en_45e600_indexes_dword_table_and_returns_base_plus_relative() {
        let seen = Cell::new(0u32);
        let rel = |slot: u32| {
            seen.set(slot);
            0x40u32
        };
        let r = r614en_45e600(0x0040_0000, 7, rel);
        assert_eq!(seen.get(), 0x0040_0000 + 4 * 7);
        assert_eq!(r, 0x0040_0040);
        let seen2 = Cell::new(0u32);
        let r = r614en_45e600(0x5000, 2, |slot| {
            seen2.set(slot);
            (-0x10i32) as u32
        });
        assert_eq!(seen2.get(), 0x5008);
        assert_eq!(r, 0x4FF0);
        assert_eq!(&R614EN_CODE[15][22..25], &[0xC1, 0xE0, 0x02]);
        assert_eq!(
            &R614EN_CODE[15][39..45],
            &[0x8B, 0x08, 0x8D, 0x04, 0x0A, 0x89]
        );
    }

    #[test]
    fn r614en_470310_4703f0_scale_dump_globals_and_call_4bc770_with_zero() {
        let scale = f64::from_bits(R614EN_F64_5942BC_BITS[0]);
        assert_eq!(scale, 1.0 / 127.0);
        let mut seen = None;
        let r = r614en_470310(0x1234_5678, 100, |this, value, zero| {
            seen = Some((this, value.to_bits(), zero));
        });
        assert_eq!(r, 0);
        let (this, bits, zero) = seen.unwrap();
        assert_eq!(this, 0x1234_5678);
        assert_eq!(zero, 0);
        assert_eq!(bits, 0x3F49_9326); // (100/127) as f32
        assert_eq!(bits, ((100.0f64 / 127.0f64) as f32).to_bits());

        for &g in &R614EN_DWORD_7C3CFC {
            let seen = Cell::new((0u32, 0xFFFF_FFFFu32));
            let r = r614en_470310(0x1234_5678, g, |this, value, zero| {
                seen.set((this, zero));
                assert_eq!(value, (g as f64 * scale) as f32);
            });
            assert_eq!(r, 0);
            assert_eq!(seen.get(), (0x1234_5678, 0));
        }

        let mut other = 0u32;
        let r = r614en_4703f0(0x8765_4321, 97, |this, value, zero| {
            other = this;
            assert_eq!(value.to_bits(), 0x3F43_870E); // (97/127) as f32
            assert_eq!(value, (97.0f64 / 127.0f64) as f32);
            assert_eq!(zero, 0);
        });
        assert_eq!((r, other), (0, 0x8765_4321));
        for &g in &R614EN_DWORD_7C3D08 {
            let r = r614en_4703f0(0x1234_5678, g, |this, value, zero| {
                assert_eq!(this, 0x1234_5678);
                assert_eq!(
                    value,
                    (g as f64 * f64::from_bits(R614EN_F64_5942D4_BITS[0])) as f32
                );
                assert_eq!(zero, 0);
            });
            assert_eq!(r, 0);
        }
        assert_eq!(R614EN_DIRECT_CALLS[16], &[(38, 0x004B_C770)]);
        assert_eq!(R614EN_DIRECT_CALLS[17], &[(38, 0x004B_C770)]);
    }

    #[test]
    fn r614en_474500_derefs_both_slots_and_adds_16_before_strcmp() {
        let a = 0x1111_0000u32;
        let b = 0x2222_0000u32;
        let seen = Cell::new((0u32, 0u32));
        let r = r614en_474500(&a, &b, |eax, edx| {
            seen.set((eax, edx));
            -1
        });
        assert_eq!(r, -1);
        assert_eq!(seen.get(), (0x1111_0010, 0x2222_0010));
        let r = r614en_474500(&a, &b, |eax, edx| {
            assert_eq!((eax, edx), (0x1111_0010, 0x2222_0010));
            0
        });
        assert_eq!(r, 0);
        assert_eq!(R614EN_DIRECT_CALLS[18], &[(40, 0x0054_A970)]);
        assert_eq!(&R614EN_CODE[18][31..36], &[0x83, 0xC2, 0x10, 0x8B, 0x45]);
    }

    #[test]
    fn r614en_47f3c0_4960e0_clear_own_global_only_on_bx_13_then_forward() {
        for &(bx, clears) in &[
            (0i16, false),
            (12, false),
            (13, true),
            (14, false),
            (-1, false),
        ] {
            let mut g1 = 0xDEAD_BEEFu32;
            let r = r614en_47f3c0(0x100, 0x200, bx, &mut g1, |eax, edx, a3| {
                assert_eq!((eax, edx, a3), (0x100, 0x200, bx));
                0x55
            });
            assert_eq!(r, 0x55);
            assert_eq!(g1, if clears { 0 } else { 0xDEAD_BEEF }, "47F3C0 bx {bx}");

            let mut g2 = 0x1234_5678u32;
            let r = r614en_4960e0(0x300, 0x400, bx, &mut g2, |eax, edx, a3| {
                assert_eq!((eax, edx, a3), (0x300, 0x400, bx));
                -7
            });
            assert_eq!(r, -7);
            assert_eq!(g2, if clears { 0 } else { 0x1234_5678 }, "4960E0 bx {bx}");
        }
        assert_eq!(R614EN_DIRECT_CALLS[19], &[(40, 0x004A_CA70)]);
        assert_eq!(R614EN_DIRECT_CALLS[20], &[(40, 0x004A_CA70)]);
        // The compare immediate is 13 and the forwarded BX is sign-extended.
        assert_eq!(
            &R614EN_CODE[19][15..22],
            &[0x66, 0x83, 0x7D, 0xFC, 0x0D, 0x75, 0x08]
        );
        assert_eq!(
            &R614EN_CODE[20][15..22],
            &[0x66, 0x83, 0x7D, 0xFC, 0x0D, 0x75, 0x08]
        );
        assert_eq!(&R614EN_CODE[19][30..31], &[0x0F]);
        assert_eq!(&R614EN_CODE[20][30..31], &[0x0F]);
    }

    #[test]
    fn r614en_4972a0_stores_callee_edx_in_72adf4_and_returns_saved_a1() {
        let mut g = 0;
        let seen = Cell::new(0u32);
        let r = r614en_4972a0(0xA1A2_A3A4, &mut g, |a| {
            seen.set(a);
            0x89AB_CDEF
        });
        assert_eq!(r, 0xA1A2_A3A4);
        assert_eq!(g, 0x89AB_CDEF);
        assert_eq!(seen.get(), 0xA1A2_A3A4);
        let mut g = 0xFFFF_FFFFu32;
        assert_eq!(r614en_4972a0(0, &mut g, |_| 0), 0);
        assert_eq!(g, 0);
        assert_eq!(R614EN_DIRECT_CALLS[21], &[(21, 0x0049_64F0)]);
        assert!(
            R614EN_CODE[21]
                .windows(6)
                .any(|w| w == [0x89, 0x15, 0xF4, 0xAD, 0x72, 0x00])
        );
    }

    #[test]
    fn r614en_4a6280_4b3090_optional_release_then_clear_fields() {
        let mut flag = 0u16;
        let mut called = false;
        let r = r614en_4a6280(0xAA00, &mut flag, 0x7777, |p| {
            assert_eq!(p, 0x7777);
            called = true;
        });
        assert_eq!((r, flag, called), (0xAA00, 0, false));

        let mut flag = 0xFFFFu16;
        let mut released = 0u32;
        let r = r614en_4a6280(0xBB00, &mut flag, 0x8888, |p| released = p);
        assert_eq!((r, flag, released), (0xBB00, 0, 0x8888));

        let mut field = 0u32;
        let mut called = false;
        let r = r614en_4b3090(0xCC00, &mut field, |_| called = true);
        assert_eq!((r, field, called), (0xCC00, 0, false));

        let mut field = 0x9999u32;
        let mut released = 0u32;
        let r = r614en_4b3090(0xDD00, &mut field, |p| released = p);
        assert_eq!((r, field, released), (0xDD00, 0, 0x9999));

        assert_eq!(R614EN_DIRECT_CALLS[22], &[(31, 0x0054_5B30)]);
        assert_eq!(R614EN_DIRECT_CALLS[23], &[(30, 0x0054_5B30)]);
        assert_eq!(&R614EN_CODE[22][28..32], &[0x8B, 0x40, 0x58, 0xE8]);
        assert_eq!(&R614EN_CODE[22][39..45], &[0x66, 0xC7, 0x40, 0x5C, 0, 0]);
        assert_eq!(&R614EN_CODE[23][27..31], &[0x8B, 0x40, 0x64, 0xE8]);
        assert_eq!(&R614EN_CODE[23][38..44], &[0xC7, 0x40, 0x64, 0, 0, 0]);
    }

    #[test]
    fn r614en_4bcaf0_dispatches_on_word_5e_and_always_returns_zero() {
        for mode in [0u16, 1, 2, 3, 0xFFFF] {
            let log = RefCell::new(Vec::<(&'static str, u32)>::new());
            let r = r614en_4bcaf0(
                0x5000,
                mode,
                |a| log.borrow_mut().push(("4BC660", a)),
                |a| log.borrow_mut().push(("4BA9C0", a)),
            );
            assert_eq!(r, 0);
            let want = if mode == 2 { "4BC660" } else { "4BA9C0" };
            assert_eq!(*log.borrow(), [(want, 0x5000)]);
        }
        assert_eq!(
            R614EN_DIRECT_CALLS[24],
            &[(28, 0x004B_C660), (38, 0x004B_A9C0)]
        );
        assert_eq!(
            &R614EN_CODE[24][18..24],
            &[0x66, 0x83, 0x78, 0x5E, 0x02, 0x75]
        );
    }

    #[test]
    fn r614en_4bcb70_tail_dispatches_and_returns_chosen_callee_eax() {
        for mode in [0u16, 1, 2, 3, 0xFFFF] {
            let log = RefCell::new(Vec::<(&'static str, u32)>::new());
            let r = r614en_4bcb70(
                0x6000,
                mode,
                |a| {
                    log.borrow_mut().push(("4BC640", a));
                    0x111
                },
                |a| {
                    log.borrow_mut().push(("4BA960", a));
                    0x222
                },
            );
            let want = if mode == 2 {
                ("4BC640", 0x6000, 0x111)
            } else {
                ("4BA960", 0x6000, 0x222)
            };
            assert_eq!((log.borrow()[0], r), ((want.0, want.1), want.2));
        }
        assert_eq!(
            R614EN_DIRECT_CALLS[25],
            &[(28, 0x004B_C640), (40, 0x004B_A960)]
        );
        assert_eq!(
            &R614EN_CODE[25][18..24],
            &[0x66, 0x83, 0x78, 0x5E, 0x02, 0x75]
        );
    }

    #[test]
    fn r614en_559700_builds_20_and_capacity_socklen_and_maps_result() {
        let seen = Cell::new((0u32, 0u32, [0u32; 2]));
        let r = r614en_559700(0x77, 0x4455_6677, 0x2000, |handle, addr, len| {
            seen.set((handle, addr, len));
            0
        });
        assert_eq!(r, 1);
        assert_eq!(seen.get(), (0x77, 0x4455_6677, [20, 0x2000]));
        let r = r614en_559700(0x88, 0x1234_5678, 0x10, |handle, addr, len| {
            assert_eq!((handle, addr, len), (0x88, 0x1234_5678, [20, 0x10]));
            -1
        });
        assert_eq!(r, 0);
        let r = r614en_559700(0x99, 0, 0, |_, _, _| 5);
        assert_eq!(r, 1);
        assert_eq!(R614EN_DIRECT_CALLS[26], &[(20, 0x0058_E878)]);
        assert_eq!(&R614EN_CODE[26][16..20], &[0x8B, 0x58, 0x18, 0x53]);
    }

    #[test]
    fn r614en_49cd30_calls_four_targets_in_order_with_a1_and_returns_two() {
        let log = RefCell::new(Vec::<(u32, u32)>::new());
        let r = r614en_49cd30(0xABC0, |a, t| log.borrow_mut().push((a, t)));
        assert_eq!(r, 2);
        assert_eq!(
            *log.borrow(),
            [
                (0xABC0, 0x0049_C900),
                (0xABC0, 0x0049_CA60),
                (0xABC0, 0x0049_CB30),
                (0xABC0, 0x0049_CC30)
            ]
        );
        assert_eq!(
            R614EN_49CD30_STEPS,
            [0x0049_C900, 0x0049_CA60, 0x0049_CB30, 0x0049_CC30]
        );
    }
}
