//! Round 615 Batch EP -- dump-numeric alignment of 23 tiny functions (54..58 B).
//!
//! Evidence: code bytes, direct `call rel32` targets, immediates and data
//! globals come from the seven sparse read-only dumps (`pairfinal`,
//! `gstatecheck`, `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`,
//! `pause`) read through `tools/research/dump_align_kit.py` (ranges sidecars;
//! never indexed by VA).  All 23 bodies are byte-identical in 7/7 dumps
//! (`kit.code_pin(ea,size)`).  No image or perceptual metric is used.
//!
//! The bodies are small orchestrators around the direct calls / globals shown
//! below; external callees are injected as closures so the dump-derived
//! register and stack argument contracts are asserted without executing any
//! game data.  Hex-Rays names in `re/decompiled/all/` are used as a cross
//! reference, but the dumped instruction bytes are the authority where the
//! decompiler loses a register or an initializer (e.g. sub_4B34E0 passes the
//! loaded pointer in EAX and stores ECX=0; sub_48E060 sets EAX=0x506 while
//! leaving ECX as the entry argument; sub_550DF0 moves EAX into ECX before
//! calling sub_54F4E0; sub_579E24/579FF4 return the entry EAX).
//!
//! | # | EA | size | dumped shape |
//! |---|---|---|---|
//! | 1 | 0x0043C5D0 | 54 | if [7C4BEC]==1: idx=a1&1 else idx=0; return dword[dword_661950[idx]+0x14C] |
//! | 2 | 0x00453D79 | 54 | filter(UnhandledExceptionFilter)=[58F66C](&local); [825818]=(filter==0); 54D4BD(eax=1); fs:[0]=[ebp-0x20]; return [ebp-0x20] |
//! | 3 | 0x00464410 | 54 | dword_72B830 = dword_679588[dword_68AB00]; dword_68BFD4 = same; return 0 |
//! | 4 | 0x00495840 | 54 | if [7C4BE4]==0: 513070(); 486910(eax=2, ecx=this); return 2 |
//! | 5 | 0x004A14D0 | 54 | if 4E9610()!=0: return 9; return 0 |
//! | 6 | 0x004B34E0 | 54 | if [741BCC]!=0: 545B30(eax=ptr); [741BCC]=0; return a1 |
//! | 7 | 0x00551490 | 55 | stdcall(a1,a2,a3,a4): copy 16B from 54F3B0; if a1==0: a4(eax=&block,edx=a2,ebx=a3); return 1 |
//! | 8 | 0x00580560 | 55 | if a1>3: return; jmp [a1*4+58054C]; case0 4010E0, case1 noop, case2 565970, case3 [58F5E8] |
//! | 9 | 0x00470430 | 56 | if [729284]==0: f32[a1] (4BC7E0(a1,edx=0)) * f64[5942DC](127.0); rint; -> dword_7C3CF0 |
//! | 10 | 0x0048B4D0 | 56 | r=487C70([5B7B2C]); 4894F0(eax=[5B7B2C], edx=r-1); return 0 |
//! | 11 | 0x00550DF0 | 56 | ecx=eax=a1; edx=a1; 54F4E0(eax=0,edx=a1,ebx=&buf[27]); if !=0: [ecx]->[eax+0x80](ecx, buf[9]); return 1 |
//! | 12 | 0x0046FD50 | 57 | 689DC4=7C3D10; 689DC8=7C3D18; 689DCC=7C3D14; return 0 |
//! | 13 | 0x00476420 | 57 | return 0 (dead local block; xor eax,eax at +51; no calls) |
//! | 14 | 0x0048B050 | 57 | return 0 (dead local block; xor eax,eax at +51; byte-identical to 4BEB20) |
//! | 15 | 0x004BEB20 | 57 | return 0 (dead local block; xor eax,eax at +51; byte-identical to 48B050) |
//! | 16 | 0x0054F880 | 57 | GetClientRect([9EDAA8], &rect); *a1=right-left; *a2=bottom-top; return bottom-top |
//! | 17 | 0x0056DAB0 | 57 | if [5C712C]!=0: 545B30(ptr); [5C712C]=[5C7130]=0; always [5C7134]=0; return eax |
//! | 18 | 0x00579E24 | 57 | cdecl(out,a2,a3): v=(low8(a2)<<24)\|(low8(a2)<<8); out[0..1]=v; same for a3 -> out[2..3]; return entry eax |
//! | 19 | 0x00579FF4 | 57 | cdecl(out,a2,a3): byte-identical to 579E24 in 7/7 dumps; return entry eax |
//! | 20 | 0x00465CB0 | 58 | return 0 (dead local block incl. movsx word; xor eax,eax at +52; no calls) |
//! | 21 | 0x0046F8C0 | 58 | return 0 (dead local block; xor eax,eax at +52; no calls) |
//! | 22 | 0x004763C0 | 58 | return 0 (dead local block; xor eax,eax at +52; no calls) |
//! | 23 | 0x0048E060 | 58 | 530080(eax=0x506, ecx=a2) -> [a1+0x58]; if [7C4BF4]==4: 4C6C10(eax=[7C4CE4]) -> [a1+0x58]; return 0 |

#![allow(dead_code)]

/// Dump order used by every `R615EP_*` per-dump array.
pub const R615EP_DUMPS: [&str; 7] = crate::common::DUMPS;

/// Entry EA, body size, SHA-256 and FNV-1a of the dumped code bytes (identical 7/7).
pub const R615EP_EAS: [u32; 23] = [
    0x0043C5D0, 0x00453D79, 0x00464410, 0x00495840, 0x004A14D0, 0x004B34E0, 0x00551490, 0x00580560,
    0x00470430, 0x0048B4D0, 0x00550DF0, 0x0046FD50, 0x00476420, 0x0048B050, 0x004BEB20, 0x0054F880,
    0x0056DAB0, 0x00579E24, 0x00579FF4, 0x00465CB0, 0x0046F8C0, 0x004763C0, 0x0048E060,
];

pub const R615EP_SIZES: [u16; 23] = [
    54, 54, 54, 54, 54, 54, 55, 55, 56, 56, 56, 57, 57, 57, 57, 57, 57, 57, 57, 58, 58, 58, 58,
];

pub const R615EP_CODE_SHA256: [&str; 23] = [
    "fda057a0217ac2d8d2e199e4be72bbeb0f780634e272c883fd8fd399ad035d07",
    "0f2a9790afcb36ad07003da5413c8bb5d65aa007d58d4f4024acd6d1f7c6c971",
    "8a4eecfdeb49a905917b7cd305df085c99ba723f618c9bcbd1a4433e87716c2b",
    "bfb25b383e445c627e63ac4d3de954eaa2e229c5d518cef3a8ef3c24369d12aa",
    "74bc66adc83117ec5887e72b9f823f516a61dc4e2ba7fc31e7fb40170cb7944d",
    "12518872fcb17d2bde4dd1a83af717c006ca7f491e7423cc10741f6c9d0c7724",
    "2af890e9e8bb7829ff804347027b0e58738a16373a39ad36fa38edfa0970cf6f",
    "ae2daff89746d1cea9347d34525bebfd8716b85f9e2c52667711820062cf9eaf",
    "81142679db399d21250a264f7b67a1d42ba0dcdcdb33cfdba5ed39e3b8adf240",
    "3b81f5b81bf5be7d654f284d3ff17676d1ba187e3daec40cd8b17247cc67bc07",
    "c2f7804cc80354bdadc8ffde9ec0f1d991ea69f5fed9de0e49eb8c99848ba780",
    "2750370da183c9930b4aff1e3a12f23d8886fd34255ecfbc5c61de1626fa9ba5",
    "36055fe0e86ff78a2973b746758d1a2cd0bc282f1373c7ca259e1646d2fe5aae",
    "57ce0059cbdb4766dd9259d2f56376b5c3976f01fb4dff7df1edf84a58cc5acf",
    "57ce0059cbdb4766dd9259d2f56376b5c3976f01fb4dff7df1edf84a58cc5acf",
    "b87c0c915845a730e4de9e2ca500249bcb934aa650c63dea7bde4f192380c995",
    "1345b49ac67e394216263985e64ba103c9cc6d64a5c2b1dd8fad1c9cb43f3365",
    "855c94cbfffddef366a1683660f04e5f06e810b429202f351a8374c13741ee44",
    "855c94cbfffddef366a1683660f04e5f06e810b429202f351a8374c13741ee44",
    "3cd374b40b4544adc2a4e0415521e43874b555690767ce30f993b5bb19520ed0",
    "4325b158794dc2b0b293bbefda7aa57755dd0a441e296085c97ca104a1df24f0",
    "f0e58d93327c21ec6c936d6f3cb146c00162a632de9c210d955f99f0e058f648",
    "0cb46390e5b4ddfa544619a7f301c1d55e4956ce83a13e93b4366aa4d104b92e",
];

pub const R615EP_CODE_FNV64: [u64; 23] = [
    0xCF72F54DAA38C166,
    0x69073E872F59C5EF,
    0xF18ADD425DBA0C43,
    0x37E615BD2C3954F6,
    0x6B6178A8D49CE6DF,
    0xC885E4E44E030508,
    0xDEBA86B26CFB899C,
    0xF7552F608C88A776,
    0x05770B72D0DCDDB7,
    0x24430DC19E7934AE,
    0xFA8AC129BBA0F448,
    0x29DD3C7C8FA0ED5F,
    0xF751FE4A20F13F5D,
    0x227FEF57E6EFFC9D,
    0x227FEF57E6EFFC9D,
    0x0719DD100248DB4A,
    0x065943920C59E5AD,
    0x31A74E942AD289C7,
    0x31A74E942AD289C7,
    0xC7922BF01BF6D702,
    0xFD528D124F09E29A,
    0x58B03DAF71D40FD2,
    0x56E19FE312E7D0BE,
];

/// Dumped body per EA (7/7 identical; `pairfinal` hex shown in facts_ep.json).
pub const R615EP_CODE: [&[u8]; 23] = [
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x15, 0xEC, 0x4B,
        0x7C, 0x00, 0x83, 0xFA, 0x01, 0x75, 0x05, 0x21, 0x55, 0xFC, 0xEB, 0x05, 0x31, 0xDB, 0x89,
        0x5D, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x04, 0x85, 0x50, 0x19, 0x66, 0x00, 0x8B, 0x80, 0x4C,
        0x01, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x8D, 0x45, 0xF4, 0x50, 0x2E, 0xFF, 0x15, 0x6C, 0xF6, 0x58, 0x00, 0x85, 0xC0, 0x75, 0x07,
        0xB8, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x02, 0x31, 0xC0, 0xA3, 0x18, 0x58, 0x82, 0x00, 0xB8,
        0x01, 0x00, 0x00, 0x00, 0xE8, 0x1D, 0x97, 0x0F, 0x00, 0x8B, 0x45, 0xE0, 0x64, 0xA3, 0x00,
        0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x15, 0x00, 0xAB, 0x68,
        0x00, 0x8B, 0x14, 0x95, 0x88, 0x95, 0x67, 0x00, 0x89, 0x15, 0x30, 0xB8, 0x72, 0x00, 0x8B,
        0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0x15,
        0xD4, 0xBF, 0x68, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x83, 0x3D, 0xE4, 0x4B, 0x7C, 0x00,
        0x00, 0x75, 0x05, 0xE8, 0x19, 0xD8, 0x07, 0x00, 0xB8, 0x02, 0x00, 0x00, 0x00, 0xE8, 0xAF,
        0x10, 0xFF, 0xFF, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC,
        0xB8, 0x02, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x31, 0xD2, 0x89, 0x55, 0xF8,
        0xE8, 0x2C, 0x81, 0x04, 0x00, 0x85, 0xC0, 0x74, 0x0A, 0xB8, 0x09, 0x00, 0x00, 0x00, 0x89,
        0xEC, 0x5D, 0x5A, 0xC3, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45,
        0xFC, 0x8B, 0x45, 0xF8, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x15, 0xCC, 0x1B,
        0x74, 0x00, 0x85, 0xD2, 0x74, 0x0F, 0x89, 0xD0, 0x31, 0xC9, 0xE8, 0x32, 0x26, 0x09, 0x00,
        0x89, 0x0D, 0xCC, 0x1B, 0x74, 0x00, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC,
        0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x53, 0x56, 0x57, 0x83, 0xEC, 0x10, 0x8B, 0x44, 0x24, 0x20, 0x8B, 0x54, 0x24, 0x24, 0x89,
        0xE7, 0xBE, 0xB0, 0xF3, 0x54, 0x00, 0x8B, 0x4C, 0x24, 0x2C, 0xA5, 0xA5, 0xA5, 0xA5, 0x85,
        0xC0, 0x75, 0x02, 0x89, 0xE0, 0x8B, 0x5C, 0x24, 0x28, 0xFF, 0xD1, 0xB8, 0x01, 0x00, 0x00,
        0x00, 0x83, 0xC4, 0x10, 0x5F, 0x5E, 0x5B, 0xC2, 0x10, 0x00,
    ],
    &[
        0x8B, 0x44, 0x24, 0x04, 0x8B, 0x54, 0x24, 0x08, 0x83, 0xF8, 0x03, 0x77, 0x10, 0xFF, 0x24,
        0x85, 0x4C, 0x05, 0x58, 0x00, 0x52, 0xE8, 0x66, 0x0B, 0xE8, 0xFF, 0x83, 0xC4, 0x04, 0xC2,
        0x08, 0x00, 0x52, 0xE8, 0xEA, 0x53, 0xFE, 0xFF, 0x83, 0xC4, 0x04, 0xC2, 0x08, 0x00, 0x52,
        0x2E, 0xFF, 0x15, 0xE8, 0xF5, 0x58, 0x00, 0xC2, 0x08, 0x00,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x15, 0x84, 0x92, 0x72,
        0x00, 0x85, 0xD2, 0x75, 0x1F, 0x8B, 0x45, 0xF8, 0xE8, 0x94, 0xC3, 0x04, 0x00, 0xD9, 0x5D,
        0xFC, 0xD9, 0x45, 0xFC, 0xDC, 0x0D, 0xDC, 0x42, 0x59, 0x00, 0xE8, 0xCB, 0x67, 0x0D, 0x00,
        0xDB, 0x1D, 0xF0, 0x3C, 0x7C, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0xA1, 0x2C, 0x7B, 0x5B, 0x00,
        0xE8, 0x8C, 0xC7, 0xFF, 0xFF, 0x89, 0x45, 0xF8, 0x8B, 0x55, 0xF8, 0xA1, 0x2C, 0x7B, 0x5B,
        0x00, 0x4A, 0xE8, 0xFB, 0xDF, 0xFF, 0xFF, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xFC, 0x8B, 0x45,
        0xFC, 0xFF, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x83, 0xEC, 0x6C, 0x89, 0xC1, 0x89, 0xE3, 0x89, 0xC2, 0x31, 0xC0, 0xE8,
        0xDD, 0xE6, 0xFF, 0xFF, 0x85, 0xC0, 0x75, 0x07, 0x83, 0xC4, 0x6C, 0x5A, 0x59, 0x5B, 0xC3,
        0x8B, 0x54, 0x24, 0x24, 0x52, 0x8B, 0x01, 0x51, 0xFF, 0x90, 0x80, 0x00, 0x00, 0x00, 0xB8,
        0x01, 0x00, 0x00, 0x00, 0x83, 0xC4, 0x6C, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xA1, 0x10, 0x3D, 0x7C, 0x00, 0xA3,
        0xC4, 0x9D, 0x68, 0x00, 0xA1, 0x18, 0x3D, 0x7C, 0x00, 0xA3, 0xC8, 0x9D, 0x68, 0x00, 0xA1,
        0x14, 0x3D, 0x7C, 0x00, 0xA3, 0xCC, 0x9D, 0x68, 0x00, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x18, 0x89, 0x45, 0xE8, 0x89, 0x55, 0xEC, 0x89, 0x5D, 0xF0,
        0x8B, 0x45, 0xF0, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF4, 0xFF, 0x45, 0xF4, 0x8B, 0x45, 0xEC,
        0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x8B, 0x45, 0xE8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x18, 0x89, 0x45, 0xE8, 0x89, 0x55, 0xEC, 0x89, 0x5D, 0xF0,
        0x8B, 0x45, 0xE8, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF4, 0xFF, 0x45, 0xF4, 0x8B, 0x45, 0xEC,
        0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x8B, 0x45, 0xF0, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x18, 0x89, 0x45, 0xE8, 0x89, 0x55, 0xEC, 0x89, 0x5D, 0xF0,
        0x8B, 0x45, 0xE8, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF4, 0xFF, 0x45, 0xF4, 0x8B, 0x45, 0xEC,
        0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x8B, 0x45, 0xF0, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x51, 0x56, 0x83, 0xEC, 0x10, 0x89, 0xC6, 0x89, 0xD3, 0x89, 0xE0, 0x50, 0x8B, 0x15,
        0xA8, 0xDA, 0x9E, 0x00, 0x52, 0x2E, 0xFF, 0x15, 0xA0, 0xF7, 0x58, 0x00, 0x8B, 0x44, 0x24,
        0x08, 0x8B, 0x0C, 0x24, 0x29, 0xC8, 0x89, 0x06, 0x8B, 0x44, 0x24, 0x0C, 0x8B, 0x74, 0x24,
        0x04, 0x29, 0xF0, 0x89, 0x03, 0x83, 0xC4, 0x10, 0x5E, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x56, 0x8B, 0x15, 0x2C, 0x71, 0x5C, 0x00, 0x85, 0xD2, 0x75, 0x0B, 0x31, 0xF6, 0x89,
        0x35, 0x34, 0x71, 0x5C, 0x00, 0x5E, 0x5A, 0xC3, 0x51, 0x89, 0xD0, 0x31, 0xC9, 0xE8, 0x5F,
        0x80, 0xFD, 0xFF, 0x89, 0x0D, 0x2C, 0x71, 0x5C, 0x00, 0x89, 0x0D, 0x30, 0x71, 0x5C, 0x00,
        0x59, 0x31, 0xF6, 0x89, 0x35, 0x34, 0x71, 0x5C, 0x00, 0x5E, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x8B, 0xEC, 0x50, 0x53, 0x56, 0x8B, 0x75, 0x08, 0x8B, 0x45, 0x0C, 0xC1, 0xE0, 0x18,
        0x8B, 0x5D, 0x0C, 0x66, 0x8B, 0xC3, 0x66, 0xC1, 0xE0, 0x08, 0x89, 0x06, 0x89, 0x46, 0x04,
        0x8B, 0x45, 0x10, 0xC1, 0xE0, 0x18, 0x8B, 0x5D, 0x10, 0x66, 0x8B, 0xC3, 0x66, 0xC1, 0xE0,
        0x08, 0x89, 0x46, 0x08, 0x89, 0x46, 0x0C, 0x5E, 0x5B, 0x58, 0xC9, 0xC3,
    ],
    &[
        0x55, 0x8B, 0xEC, 0x50, 0x53, 0x56, 0x8B, 0x75, 0x08, 0x8B, 0x45, 0x0C, 0xC1, 0xE0, 0x18,
        0x8B, 0x5D, 0x0C, 0x66, 0x8B, 0xC3, 0x66, 0xC1, 0xE0, 0x08, 0x89, 0x06, 0x89, 0x46, 0x04,
        0x8B, 0x45, 0x10, 0xC1, 0xE0, 0x18, 0x8B, 0x5D, 0x10, 0x66, 0x8B, 0xC3, 0x66, 0xC1, 0xE0,
        0x08, 0x89, 0x46, 0x08, 0x89, 0x46, 0x0C, 0x5E, 0x5B, 0x58, 0xC9, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x18, 0x89, 0x45, 0xE8, 0x89, 0x55, 0xEC, 0x89, 0x5D, 0xFC,
        0x8B, 0x45, 0xEC, 0x89, 0x45, 0xF0, 0x8B, 0x45, 0xF0, 0xFF, 0x45, 0xF0, 0x0F, 0xBF, 0x45,
        0xFC, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF4, 0xFF, 0x45, 0xF4, 0x8B, 0x45, 0xE8, 0x89, 0x45,
        0xF8, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x18, 0x89, 0x45, 0xE8, 0x89, 0x55, 0xEC, 0x89, 0x5D, 0xFC,
        0x8B, 0x45, 0xE8, 0x89, 0x45, 0xF0, 0x8B, 0x45, 0xF0, 0xFF, 0x45, 0xF0, 0x8B, 0x45, 0xEC,
        0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF4, 0xFF, 0x45, 0xF4, 0x0F, 0xBF, 0x45, 0xFC, 0x89, 0x45,
        0xF8, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x18, 0x89, 0x45, 0xE8, 0x89, 0x55, 0xEC, 0x89, 0x5D, 0xFC,
        0x0F, 0xBF, 0x45, 0xFC, 0x89, 0x45, 0xF0, 0x8B, 0x45, 0xF0, 0xFF, 0x45, 0xF0, 0x8B, 0x45,
        0xEC, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF4, 0xFF, 0x45, 0xF4, 0x8B, 0x45, 0xE8, 0x89, 0x45,
        0xF8, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0xB8, 0x06, 0x05, 0x00, 0x00,
        0xE8, 0x0C, 0x20, 0x0A, 0x00, 0x8B, 0x55, 0xFC, 0x89, 0x42, 0x58, 0x83, 0x3D, 0xF4, 0x4B,
        0x7C, 0x00, 0x04, 0x75, 0x10, 0xA1, 0xE4, 0x4C, 0x7C, 0x00, 0xE8, 0x83, 0x8B, 0x03, 0x00,
        0x8B, 0x55, 0xFC, 0x89, 0x42, 0x58, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
];

/// Direct `call rel32` instructions as `(offset-in-body, target)`.
pub const R615EP_DIRECT_CALLS: [&[(u8, u32)]; 23] = [
    &[],
    &[(34, 0x0054D4BD)],
    &[],
    &[(18, 0x00513070), (28, 0x00486910)],
    &[(15, 0x004E9610)],
    &[(25, 0x00545B30)],
    &[],
    &[(21, 0x004010E0), (33, 0x00565970)],
    &[(23, 0x004BC7E0), (40, 0x00546C28)],
    &[(15, 0x00487C70), (32, 0x004894F0)],
    &[(14, 0x0054F4E0)],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[(28, 0x00545B30)],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[(15, 0x00530080), (40, 0x004C6C10)],
];

/// Indirect `call r/m32` offsets (`FF /2` or `FF /1`), one list per EA.
pub const R615EP_INDIRECT_CALLS: [&[u8]; 23] = [
    &[],
    &[4],
    &[],
    &[],
    &[],
    &[],
    &[39],
    &[45],
    &[],
    &[],
    &[38],
    &[],
    &[],
    &[],
    &[],
    &[20],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
];

// ---------------------------------------------------------------------------
// Dump-observed constants, globals and helper addresses (7 values in
// R615EP_DUMPS order: pairfinal, gstatecheck, gstatecheck2, inputlive,
// inputlive2, dialog, pause).
// ---------------------------------------------------------------------------

/// dword_7C4BEC: mode tested by sub_43C5D0; 0 in 7/7 dumps.
pub const R615EP_DWORD_7C4BEC: [u32; 7] = [0; 7];
/// dword_661950[0]: table entry read by sub_43C5D0 (index 0 in 7/7 dumps
/// because 7C4BEC==0).  0x0065B030 in six dumps, 0 in `dialog` (dump #5).
pub const R615EP_PTR_661950_0: [u32; 7] = [
    0x0065_B030,
    0x0065_B030,
    0x0065_B030,
    0x0065_B030,
    0x0065_B030,
    0,
    0x0065_B030,
];
/// dword at 0x0065B030+0x14C (the field returned by sub_43C5D0): 0 in all
/// six dumps whose 661950[0] is mapped at 0x0065B030.
pub const R615EP_DWORD_65B030_14C: [u32; 6] = [0; 6];

/// dword_825818: written by sub_453D79 (0 in 7/7 dumps before/after).
pub const R615EP_DWORD_825818: [u32; 7] = [0; 7];
/// IAT slot 0x0058F66C called by sub_453D79 (`call dword ptr cs:[58f66c]`,
/// UnhandledExceptionFilter import).  Values are module-load dependent:
/// 0x761B72E0 x5 then 0x767472E0 x2 (dialog/pause).
pub const R615EP_IAT_58F66C: [u32; 7] = [
    0x761B_72E0,
    0x761B_72E0,
    0x761B_72E0,
    0x761B_72E0,
    0x761B_72E0,
    0x7674_72E0,
    0x7674_72E0,
];

/// dword_68AB00: index read by sub_464410; 0 in 7/7 dumps.
pub const R615EP_DWORD_68AB00: [u32; 7] = [0; 7];
/// First four dwords of dword_679588[] (the table indexed by 68AB00): all 0.
pub const R615EP_TABLE_679588_4: [[u32; 4]; 7] = [[0; 4]; 7];
/// dword_72B830: first destination written by sub_464410; 0 in 7/7 dumps.
pub const R615EP_DWORD_72B830: [u32; 7] = [0; 7];
/// dword_68BFD4: second destination written by sub_464410; 0 in 7/7 dumps.
pub const R615EP_DWORD_68BFD4: [u32; 7] = [0; 7];

/// dword_7C4BE4: flag tested by sub_495840; 0 in 7/7 dumps.
pub const R615EP_DWORD_7C4BE4: [u32; 7] = [0; 7];

/// dword_729284: gate of sub_470430; 1 in six dumps, 0 in `dialog` (#5).
pub const R615EP_DWORD_729284: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
/// f64 at 0x005942DC: bits 0x405FC00000000000 = 127.0 in 7/7 dumps.
pub const R615EP_F64_5942DC_BITS: [u64; 7] = [0x405F_C000_0000_0000; 7];
/// dword_7C3CF0: output of sub_470430; 100 x5 then 97 x2 (dialog/pause).
pub const R615EP_DWORD_7C3CF0: [i32; 7] = [100, 100, 100, 100, 100, 97, 97];

/// dword_741BCC: pointer released by sub_4B34E0; 0 in six dumps,
/// 0x067E5070 in `dialog` (#5).
pub const R615EP_DWORD_741BCC: [u32; 7] = [0, 0, 0, 0, 0, 0x067E_5070, 0];

/// 16 bytes at 0x0054F3B0 copied by Callback (4x movsd): all zero in 7/7.
pub const R615EP_BLOCK_54F3B0_16: [[u32; 4]; 7] = [[0; 4]; 7];

/// dword_5B7B2C: pointer passed to sub_487C70 / sub_4894F0 by sub_48B4D0;
/// 0 in 7/7 dumps.
pub const R615EP_DWORD_5B7B2C: [u32; 7] = [0; 7];

/// dword_7C4BF4: mode tested by sub_48E060; 0 in 7/7 dumps.
pub const R615EP_DWORD_7C4BF4: [u32; 7] = [0; 7];
/// dword_7C4CE4: argument read by sub_48E060 when 7C4BF4==4; 0 in 7/7 dumps.
pub const R615EP_DWORD_7C4CE4: [u32; 7] = [0; 7];

/// dword_7C3D10: source copied to 689DC4 by sub_46FD50; 1 in 7/7 dumps.
pub const R615EP_DWORD_7C3D10: [u32; 7] = [1; 7];
/// dword_7C3D14: source copied to 689DCC by sub_46FD50; 2 in 7/7 dumps.
pub const R615EP_DWORD_7C3D14: [u32; 7] = [2; 7];
/// dword_7C3D18: source copied to 689DC8 by sub_46FD50; 3 in 7/7 dumps.
pub const R615EP_DWORD_7C3D18: [u32; 7] = [3; 7];
/// dword_689DC4: destination of sub_46FD50; 0 in 7/7 dumps.
pub const R615EP_DWORD_689DC4: [u32; 7] = [0; 7];
/// dword_689DC8: destination of sub_46FD50; 0 in 7/7 dumps.
pub const R615EP_DWORD_689DC8: [u32; 7] = [0; 7];
/// dword_689DCC: destination of sub_46FD50; 0 in 7/7 dumps.
pub const R615EP_DWORD_689DCC: [u32; 7] = [0; 7];

/// dword_9EDAA8: HWND passed to the GetClientRect import slot by
/// sub_54F880; a distinct non-zero window handle in every dump.
pub const R615EP_DWORD_9EDAA8: [u32; 7] = [
    0x0026_0594,
    0x00ED_0200,
    0x004F_068A,
    0x08F1_05FE,
    0x03AE_074C,
    0x027F_0CEE,
    0x0CEB_0750,
];
/// IAT slot 0x0058F7A0 called by sub_54F880 (GetClientRect import):
/// 0x76425AB0 x5 then 0x77665AB0 x2.
pub const R615EP_IAT_58F7A0: [u32; 7] = [
    0x7642_5AB0,
    0x7642_5AB0,
    0x7642_5AB0,
    0x7642_5AB0,
    0x7642_5AB0,
    0x7766_5AB0,
    0x7766_5AB0,
];

/// dword_5C712C: pointer released by sub_56DAB0; 0 in 7/7 dumps.
pub const R615EP_DWORD_5C712C: [u32; 7] = [0; 7];
/// dword_5C7130: zeroed with 5C712C by sub_56DAB0; 0 in 7/7 dumps.
pub const R615EP_DWORD_5C7130: [u32; 7] = [0; 7];
/// dword_5C7134: always zeroed by sub_56DAB0; 0 in 7/7 dumps.
pub const R615EP_DWORD_5C7134: [u32; 7] = [0; 7];

/// Jump table dword[0x0058054C + 4*case] used by sub_580560: identical
/// in 7/7 dumps.  Case 0 -> 0x580574 (call 0x4010E0), case 1 -> 0x58057D
/// (ret 8, no-op), case 2 -> 0x580580 (call 0x565970), case 3 -> 0x58058C
/// (call [0x58F5E8]).
pub const R615EP_JUMPTABLE_58054C: [[u32; 4]; 7] =
    [[0x0058_0574, 0x0058_057D, 0x0058_0580, 0x0058_058C]; 7];
/// IAT slot 0x0058F5E8 called by sub_580560 case 3 (OutputDebugStringA):
/// 0x76199350 x5 then 0x76729350 x2.
pub const R615EP_IAT_58F5E8: [u32; 7] = [
    0x7619_9350,
    0x7619_9350,
    0x7619_9350,
    0x7619_9350,
    0x7619_9350,
    0x7672_9350,
    0x7672_9350,
];

/// Indices into R615EP_EAS of the six functions whose dumped body is
/// `... xor eax,eax; mov esp,ebp; pop ebp; ret` with no calls and no
/// absolute memory operands.
pub const R615EP_ZERO_RETURN_INDICES: [usize; 6] = [12, 13, 14, 19, 20, 21];

/// Decode the `call rel32` target at `off` in a dumped body.
pub fn r615ep_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let end = off.checked_add(5)?;
    if code.get(off..end)?.first() != Some(&0xE8) {
        return None;
    }
    let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
    Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
}

fn r615ep_contains(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}

// ===========================================================================
// Function bodies (EA order).
// ===========================================================================

/// `sub_43C5D0` @ 0x0043C5D0: EAX=a1.  Reads dword_7C4BEC into EDX; when it
/// equals 1 the index is `a1 & 1` (`and [ebp-4], edx` at +22, EDX==1), else
/// index 0.  Returns `dword[dword_661950[index] + 0x14C]`.  Dumped 7C4BEC is
/// 0 in 7/7 dumps, so the observed index is 0; 661950[0] is 0x65B030 in six
/// dumps and 0 in `dialog`.
pub fn r615ep_43c5d0(
    a1_eax: u32,
    mode_7c4bec: u32,
    table_661950: impl FnOnce(u32) -> u32,
    field_14c: impl FnOnce(u32) -> u32,
) -> u32 {
    let index = if mode_7c4bec == 1 { a1_eax & 1 } else { 0 };
    let base = table_661950(index);
    field_14c(base)
}

/// `sub_453D79` @ 0x00453D79: SEH handler body (entry expects EBP to point
/// at the establisher frame; it ends by popping EBP/EDX/ECX and returning).
/// `lea eax,[ebp-0xC]; push eax; call dword ptr cs:[0x58F66C]` (the
/// UnhandledExceptionFilter import slot), then `dword_825818 = (result == 0)`
/// (the two arms produce EAX=1 for zero and EAX=0 for non-zero at +22/+15),
/// then `mov eax,1; call 0x54D4BD`, then restore `fs:[0]` from `[ebp-0x20]`
/// and return that same dword in EAX.  `exception_local` models `[ebp-0xC]`.
pub fn r615ep_453d79(
    seh_frame_ebp_minus_20: u32,
    exception_local: &mut u32,
    call_filter_58f66c: impl FnOnce(&mut u32) -> i32,
    call_54d4bd: impl FnOnce(u32),
) -> (u32, u32) {
    let filtered = call_filter_58f66c(exception_local);
    let global_825818 = if filtered == 0 { 1 } else { 0 };
    call_54d4bd(1);
    (seh_frame_ebp_minus_20, global_825818)
}

/// `sub_464410` @ 0x00464410: reads index dword_68AB00 (0 in 7/7 dumps),
/// loads `dword_679588[index]` (first four entries all 0 in 7/7 dumps),
/// stores it to dword_72B830 and (after a dead local `inc`) to dword_68BFD4,
/// and returns 0 (`xor eax,eax` at +41).
pub fn r615ep_464410(
    index_68ab00: u32,
    table_679588: impl FnOnce(u32) -> u32,
    dst_72b830: &mut u32,
    dst_68bfd4: &mut u32,
) -> i32 {
    let value = table_679588(index_68ab00);
    *dst_72b830 = value;
    *dst_68bfd4 = value;
    0
}

/// `sub_495840` @ 0x00495840: ECX = `this`.  If dword_7C4BE4 == 0 (true in
/// 7/7 dumps) calls sub_513070(); then sets EAX=2 and calls sub_486910 with
/// EAX=2 and ECX=`this` (sub_513070 preserves ECX: its prologue pushes ECX
/// and its epilogue pops ECX), and returns 2.
pub fn r615ep_495840(
    this_ecx: u32,
    mode_7c4be4: u32,
    mut call_513070: impl FnMut(),
    mut call_486910: impl FnMut(u32, u32),
) -> i32 {
    if mode_7c4be4 == 0 {
        call_513070();
    }
    call_486910(2, this_ecx);
    2
}

/// `sub_4A14D0` @ 0x004A14D0: `call 0x4E9610`; `test eax,eax`; non-zero
/// returns 9 (`mov eax,9` at +24), zero falls into the zeroed local slot
/// `[ebp-8]` (EDX was zeroed at +10) and returns 0.
pub fn r615ep_4a14d0(call_4e9610: impl FnOnce() -> i32) -> i32 {
    if call_4e9610() != 0 {
        9
    } else {
        0
    }
}

/// `sub_4B34E0` @ 0x004B34E0: EAX=a1.  Reads EDX=dword_741BCC; if non-zero
/// (`dialog` dump has 0x067E5070, six dumps have 0) moves EDX to EAX, zeroes
/// ECX, calls sub_545B30(EAX=pointer), and stores ECX=0 back to dword_741BCC
/// (`mov [0x741bcc], ecx` at +30 -- the decompiler's `sub_545B30(0)` and
/// `dword_741BCC = v1` are mis-rendered).  Returns the saved a1.
pub fn r615ep_4b34e0(a1_eax: u32, g_741bcc: &mut u32, release_545b30: impl FnOnce(u32)) -> u32 {
    let ptr = *g_741bcc;
    if ptr != 0 {
        release_545b30(ptr);
        *g_741bcc = 0;
    }
    a1_eax
}

/// `Callback` @ 0x00551490: stdcall `(a1, a2, a3, a4)` (`ret 0x10` at +52).
/// Copies 16 bytes from 0x0054F3B0 into a stack block with 4x `movsd`
/// (all zero in 7/7 dumps).  `test eax,eax` (a1) skips the call when a1 is
/// non-zero; when a1 == 0 it loads EAX=&block, EBX=a3, EDX=a2 and does
/// `call ecx` (a4) with the register arguments (block, a2, a3).  Returns 1
/// (BOOL true) on both paths.
pub fn r615ep_551490<F: FnOnce(&[u32; 4], u32, u32)>(
    a1: u32,
    a2: u32,
    a3: u32,
    a4_callback: F,
) -> i32 {
    let block = R615EP_BLOCK_54F3B0_16[0];
    if a1 == 0 {
        a4_callback(&block, a2, a3);
    }
    1
}

/// Action selected by the `sub_580560` jump table (dumped at 0x0058054C).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R615Ep580560Action {
    /// case 0 -> 0x00580574: `push edx; call 0x004010E0`.
    Case0Call4010E0,
    /// case 1 -> 0x0058057D: `ret 8` (no-op).
    Case1Noop,
    /// case 2 -> 0x00580580: `push edx; call 0x00565970` (printf_).
    Case2Call565970,
    /// case 3 -> 0x0058058C: `push edx; call dword ptr cs:[0x58F5E8]`.
    Case3CallOutputDebugStringA,
    /// a1 > 3 (unsigned `ja` at +11): `ret 8`, no call.
    OutOfRange,
}

/// `sub_580560` @ 0x00580560: stdcall `(a1, lpOutputString)`.  `cmp eax,3;
/// ja` returns immediately for a1 > 3; otherwise `jmp dword[eax*4+0x58054C]`.
/// Case 0 calls 0x4010E0, case 1 is a bare `ret 8`, case 2 calls 0x565970
/// (printf_), case 3 calls the OutputDebugStringA import slot 0x58F5E8.
/// The dump jump table is `[0x580574, 0x58057D, 0x580580, 0x58058C]` 7/7.
pub fn r615ep_580560_action(a1: u32) -> R615Ep580560Action {
    if a1 > 3 {
        return R615Ep580560Action::OutOfRange;
    }
    match a1 {
        0 => R615Ep580560Action::Case0Call4010E0,
        1 => R615Ep580560Action::Case1Noop,
        2 => R615Ep580560Action::Case2Call565970,
        _ => R615Ep580560Action::Case3CallOutputDebugStringA,
    }
}

/// Dispatch the observed jump-table action: `call(target, msg)` receives the
/// direct target address, or 0x0058F5E8 (the import slot) for case 3.
pub fn r615ep_580560(a1: u32, msg: u32, call: impl FnOnce(u32, u32)) {
    match r615ep_580560_action(a1) {
        R615Ep580560Action::Case0Call4010E0 => call(0x0040_10E0, msg),
        R615Ep580560Action::Case2Call565970 => call(0x0056_5970, msg),
        R615Ep580560Action::Case3CallOutputDebugStringA => call(0x0058_F5E8, msg),
        R615Ep580560Action::Case1Noop | R615Ep580560Action::OutOfRange => {}
    }
}

/// `sub_470430` @ 0x00470430: EAX=a1.  Gate dword_729284 (1 in six dumps,
/// 0 in `dialog`): non-zero returns immediately.  When zero: EDX=0 (left
/// from the gate load), EAX=a1, call sub_4BC7E0 -> f32; `fmul f64[0x5942DC]`
/// (bits 0x405FC00000000000 = 127.0 in 7/7), `_CHP`/rint (call 0x546C28),
/// `fistp dword[0x7C3CF0]` (dumped 100 x5 then 97 x2).
pub fn r615ep_470430(
    a1_eax: u32,
    gate_729284: u32,
    dst_7c3cf0: &mut i32,
    get_value_4bc7e0: impl FnOnce(u32, u32) -> f32,
) {
    if gate_729284 == 0 {
        let value = get_value_4bc7e0(a1_eax, 0);
        let scale = f64::from_bits(R615EP_F64_5942DC_BITS[0]);
        *dst_7c3cf0 = ((value as f64) * scale).round_ties_even() as i32;
    }
}

/// `sub_48B4D0` @ 0x0048B4D0: EAX=dword_5B7B2C (0 in 7/7 dumps); call
/// 0x487C70 -> EAX saved to [ebp-8]; EDX=result, EAX=dword_5B7B2C again,
/// `dec edx` at +31, call 0x4894F0(eax=ptr, edx=result-1); returns 0.
pub fn r615ep_48b4d0(
    ptr_5b7b2c: u32,
    call_487c70: impl FnOnce(u32) -> u32,
    call_4894f0: impl FnOnce(u32, u32),
) -> i32 {
    let result = call_487c70(ptr_5b7b2c);
    call_4894f0(ptr_5b7b2c, result.wrapping_sub(1));
    0
}

/// `sub_550DF0` @ 0x00550DF0: EAX=a1.  `mov ecx,eax; mov ebx,esp;
/// mov edx,eax; xor eax,eax; call 0x54F4E0` -- probe called with
/// (eax=0, edx=a1, ebx=&buf[27 dwords]).  If it returns 0, return 0.
/// Otherwise EDX=dword[esp+0x24] (buf[9]), `mov eax,[ecx]` (vtable of a1;
/// sub_54F4E0 preserves ECX), `push edx; push ecx; call [eax+0x80]`, then
/// return 1.  The 108-byte buffer is initialized to 0 here (sub_54F4E0
/// writes *a3=108 at entry).
pub fn r615ep_550df0(
    a1_eax: u32,
    probe_54f4e0: impl FnOnce(u32, u32, &mut [u32; 27]) -> i32,
    read_vtable: impl FnOnce(u32) -> u32,
    call_vtable_slot_80: impl FnOnce(u32, u32, u32),
) -> i32 {
    let mut buf = [0u32; 27];
    let result = probe_54f4e0(0, a1_eax, &mut buf);
    if result != 0 {
        let vtable = read_vtable(a1_eax);
        call_vtable_slot_80(a1_eax, vtable.wrapping_add(0x80), buf[9]);
        1
    } else {
        0
    }
}

/// `sub_46FD50` @ 0x0046FD50: three straight dword copies:
/// 7C3D10 -> 689DC4, 7C3D18 -> 689DC8, 7C3D14 -> 689DCC (the 2nd/3rd
/// sources are swapped relative to address order).  Dumped sources are
/// (1, 3, 2) in 7/7 dumps and all three destinations are 0 in 7/7.
pub fn r615ep_46fd50(
    src_7c3d10: u32,
    src_7c3d18: u32,
    src_7c3d14: u32,
    dst_689dc4: &mut u32,
    dst_689dc8: &mut u32,
    dst_689dcc: &mut u32,
) -> i32 {
    *dst_689dc4 = src_7c3d10;
    *dst_689dc8 = src_7c3d18;
    *dst_689dcc = src_7c3d14;
    0
}

/// `sub_476420` @ 0x00476420: no calls, no absolute memory operand;
/// dead local-increment block then `xor eax,eax; mov esp,ebp; pop ebp; ret`.
/// Returns 0.
pub fn r615ep_476420() -> i32 {
    0
}

/// `sub_48B050` @ 0x0048B050: same shape as sub_476420 (byte-identical to
/// sub_4BEB20: sha256 57ce0059... in 7/7 dumps); returns 0.
pub fn r615ep_48b050() -> i32 {
    0
}

/// `sub_4BEB20` @ 0x004BEB20: same shape as sub_476420 (byte-identical to
/// sub_48B050: sha256 57ce0059... in 7/7 dumps); returns 0.
pub fn r615ep_4beb20() -> i32 {
    0
}

/// `sub_54F880` @ 0x0054F880: EAX=a1, EDX=a2.  `mov eax,esp; push eax;
/// mov edx,[0x9EDAA8]; push edx; call dword ptr cs:[0x58F7A0]`
/// (GetClientRect(hwnd, &rect)); rect is [left,top,right,bottom] on the
/// stack.  `*a1 = rect.right - rect.left`; EAX = rect.bottom - rect.top;
/// `*a2 = EAX`; returns EAX (the height).  The HWND is a distinct non-zero
/// value in each of the 7 dumps.
pub fn r615ep_54f880(
    hwnd_9edaa8: u32,
    out_width: &mut i32,
    out_height: &mut i32,
    get_client_rect_58f7a0: impl FnOnce(u32, &mut [i32; 4]) -> i32,
) -> i32 {
    let mut rect = [0i32; 4];
    get_client_rect_58f7a0(hwnd_9edaa8, &mut rect);
    *out_width = rect[2] - rect[0];
    let height = rect[3] - rect[1];
    *out_height = height;
    height
}

/// `sub_56DAB0` @ 0x0056DAB0: EDX=dword_5C712C.  If zero: ESI=0,
/// dword_5C7134=0, return with EAX untouched (entry EAX).  If non-zero:
/// EAX=EDX, ECX=0, call 0x545B30(ptr) -> EAX result, then store ECX=0 to
/// both dword_5C712C and dword_5C7130, set dword_5C7134=0, return the
/// callee's EAX.  All three globals are 0 in 7/7 dumps.
pub fn r615ep_56dab0(
    entry_eax: u32,
    g_5c712c: &mut u32,
    g_5c7130: &mut u32,
    g_5c7134: &mut u32,
    release_545b30: impl FnOnce(u32) -> u32,
) -> u32 {
    let result = if *g_5c712c != 0 {
        let ptr = *g_5c712c;
        let r = release_545b30(ptr);
        *g_5c712c = 0;
        *g_5c7130 = 0;
        r
    } else {
        entry_eax
    };
    *g_5c7134 = 0;
    result
}

/// Pack the low byte of `v` into bits 8..15 and 24..31: the dumped sequence
/// is `shl eax,24; mov ax,bx; shl ax,8` (16-bit partial register writes).
fn r615ep_pack_low_byte(v: u32) -> u32 {
    let b = v & 0xFF;
    (b << 24) | (b << 8)
}

/// `sub_579E24` @ 0x00579E24: cdecl `(out, a2, a3)`.  For a2 computes
/// `shl eax,24; mov ax,bx; shl ax,8` = low byte replicated at bits 8..15
/// and 24..31, stores it to out[0] and out[1]; same for a3 to out[2] and
/// out[3].  `push eax` at +3 / `pop eax` at +54 preserves the entry EAX,
/// which is the return value.  Byte-identical to sub_579FF4 in 7/7 dumps.
pub fn r615ep_579e24(entry_eax: u32, out: &mut [u32; 4], a2: u32, a3: u32) -> u32 {
    let v2 = r615ep_pack_low_byte(a2);
    let v3 = r615ep_pack_low_byte(a3);
    out[0] = v2;
    out[1] = v2;
    out[2] = v3;
    out[3] = v3;
    entry_eax
}

/// `sub_579FF4` @ 0x00579FF4: byte-identical to sub_579E24 in 7/7 dumps
/// (sha256 855c94cb...); same four-dword packing and entry-EAX return.
pub fn r615ep_579ff4(entry_eax: u32, out: &mut [u32; 4], a2: u32, a3: u32) -> u32 {
    let v2 = r615ep_pack_low_byte(a2);
    let v3 = r615ep_pack_low_byte(a3);
    out[0] = v2;
    out[1] = v2;
    out[2] = v3;
    out[3] = v3;
    entry_eax
}

/// `sub_465CB0` @ 0x00465CB0: no calls, no absolute memory operand; dead
/// local-increment block (with one `movsx eax, word[ebp-4]`) then
/// `xor eax,eax; mov esp,ebp; pop ebp; ret`.  Returns 0.
pub fn r615ep_465cb0() -> i32 {
    0
}

/// `sub_46F8C0` @ 0x0046F8C0: same shape as sub_465CB0 (different dead
/// block order); no calls, no absolute memory operand; returns 0.
pub fn r615ep_46f8c0() -> i32 {
    0
}

/// `sub_4763C0` @ 0x004763C0: same shape as sub_465CB0 (different dead
/// block order); no calls, no absolute memory operand; returns 0.
pub fn r615ep_4763c0() -> i32 {
    0
}

/// `sub_48E060` @ 0x0048E060: EAX=a1, ECX=a2.  Sets EAX=0x506 (`mov eax,
/// 0x506` at +10, ECX untouched) and calls 0x530080(eax=0x506, ecx=a2);
/// stores the result to dword[a1+0x58].  If dword_7C4BF4 == 4 (0 in 7/7
/// dumps) it loads EAX=dword_7C4CE4 and calls 0x4C6C10, overwriting
/// dword[a1+0x58] with that result.  Returns 0.
pub fn r615ep_48e060(
    a1_eax: u32,
    ecx_a2: u32,
    mode_7c4bf4: u32,
    global_7c4ce4: u32,
    field_58: &mut u32,
    call_530080: impl FnOnce(u32, u32) -> u32,
    call_4c6c10: impl FnOnce(u32) -> u32,
) -> i32 {
    let _ = a1_eax;
    *field_58 = call_530080(0x506, ecx_a2);
    if mode_7c4bf4 == 4 {
        *field_58 = call_4c6c10(global_7c4ce4);
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[test]
    fn r615ep_dump_code_tables_match_23_bodies_and_15_direct_calls() {
        assert_eq!(R615EP_EAS.len(), 23);
        assert_eq!(R615EP_SIZES.len(), 23);
        assert_eq!(R615EP_CODE_SHA256.len(), 23);
        assert_eq!(R615EP_CODE_FNV64.len(), 23);
        assert_eq!(R615EP_CODE.len(), 23);
        assert_eq!(R615EP_DIRECT_CALLS.len(), 23);
        assert_eq!(R615EP_INDIRECT_CALLS.len(), 23);
        assert_eq!(R615EP_EAS[0], 0x0043_C5D0);
        assert_eq!(R615EP_EAS[6], 0x0055_1490);
        assert_eq!(R615EP_EAS[22], 0x0048_E060);
        let mut total = 0usize;
        let mut calls = 0usize;
        let mut indirect = 0usize;
        for i in 0..23 {
            assert_eq!(R615EP_CODE[i].len(), R615EP_SIZES[i] as usize);
            assert_eq!(R615EP_CODE_SHA256[i].len(), 64);
            total += R615EP_CODE[i].len();
            for &(off, target) in R615EP_DIRECT_CALLS[i] {
                assert_eq!(
                    r615ep_call_target(R615EP_CODE[i], R615EP_EAS[i], off as usize),
                    Some(target),
                    "EA {:#x} call at +{}",
                    R615EP_EAS[i],
                    off
                );
                calls += 1;
            }
            for &off in R615EP_INDIRECT_CALLS[i] {
                // Three sites carry a `cs:` prefix (0x2E) before the FF opcode.
                let op = if R615EP_CODE[i][off as usize] == 0x2E {
                    off as usize + 1
                } else {
                    off as usize
                };
                assert_eq!(R615EP_CODE[i][op], 0xFF, "call r/m at {i}+{off}");
                indirect += 1;
            }
        }
        assert_eq!(total, 1290);
        assert_eq!(calls, 15);
        assert_eq!(indirect, 5);
        assert_eq!(R615EP_SIZES.iter().filter(|s| **s == 54).count(), 6);
        assert_eq!(R615EP_SIZES.iter().filter(|s| **s == 55).count(), 2);
        assert_eq!(R615EP_SIZES.iter().filter(|s| **s == 56).count(), 3);
        assert_eq!(R615EP_SIZES.iter().filter(|s| **s == 57).count(), 8);
        assert_eq!(R615EP_SIZES.iter().filter(|s| **s == 58).count(), 4);
        // Two byte-identical pairs in the batch (different entry EAs).
        assert_eq!(R615EP_CODE_SHA256[13], R615EP_CODE_SHA256[14]);
        assert_eq!(R615EP_CODE_SHA256[17], R615EP_CODE_SHA256[18]);
        assert_eq!(R615EP_CODE_FNV64[13], R615EP_CODE_FNV64[14]);
        assert_eq!(R615EP_CODE_FNV64[17], R615EP_CODE_FNV64[18]);
        assert_eq!(R615EP_EAS[13], 0x0048_B050);
        assert_eq!(R615EP_EAS[14], 0x004B_EB20);
        assert_eq!(R615EP_EAS[17], 0x0057_9E24);
        assert_eq!(R615EP_EAS[18], 0x0057_9FF4);
        assert_eq!(
            R615EP_CODE_SHA256[0],
            "fda057a0217ac2d8d2e199e4be72bbeb0f780634e272c883fd8fd399ad035d07"
        );
        assert_eq!(R615EP_CODE_FNV64[0], 0xCF72_F54D_AA38_C166);
        assert_eq!(
            R615EP_CODE_SHA256[22],
            "0cb46390e5b4ddfa544619a7f301c1d55e4956ce83a13e93b4366aa4d104b92e"
        );
        assert_eq!(R615EP_CODE_FNV64[22], 0x56E1_9FE3_12E7_D0BE);
        // Direct call target lists (offsets inside the dumped bodies).
        assert_eq!(R615EP_DIRECT_CALLS[1], &[(34, 0x0054_D4BD)]);
        assert_eq!(
            R615EP_DIRECT_CALLS[3],
            &[(18, 0x0051_3070), (28, 0x0048_6910)]
        );
        assert_eq!(R615EP_DIRECT_CALLS[4], &[(15, 0x004E_9610)]);
        assert_eq!(R615EP_DIRECT_CALLS[5], &[(25, 0x0054_5B30)]);
        assert_eq!(
            R615EP_DIRECT_CALLS[7],
            &[(21, 0x0040_10E0), (33, 0x0056_5970)]
        );
        assert_eq!(
            R615EP_DIRECT_CALLS[8],
            &[(23, 0x004B_C7E0), (40, 0x0054_6C28)]
        );
        assert_eq!(
            R615EP_DIRECT_CALLS[9],
            &[(15, 0x0048_7C70), (32, 0x0048_94F0)]
        );
        assert_eq!(R615EP_DIRECT_CALLS[10], &[(14, 0x0054_F4E0)]);
        assert_eq!(R615EP_DIRECT_CALLS[16], &[(28, 0x0054_5B30)]);
        assert_eq!(
            R615EP_DIRECT_CALLS[22],
            &[(15, 0x0053_0080), (40, 0x004C_6C10)]
        );
        // Indirect calls: cs:[58f66c], ecx, cs:[58f5e8], [eax+0x80], cs:[58f7a0].
        assert_eq!(R615EP_INDIRECT_CALLS[1], &[4]);
        assert_eq!(R615EP_INDIRECT_CALLS[6], &[39]);
        assert_eq!(R615EP_INDIRECT_CALLS[7], &[45]);
        assert_eq!(R615EP_INDIRECT_CALLS[10], &[38]);
        assert_eq!(R615EP_INDIRECT_CALLS[15], &[20]);
        assert_eq!(&R615EP_CODE[6][39..41], &[0xFF, 0xD1]); // call ecx
        assert_eq!(
            &R615EP_CODE[10][38..44],
            &[0xFF, 0x90, 0x80, 0x00, 0x00, 0x00]
        ); // call [eax+0x80]
        assert_eq!(
            &R615EP_CODE[1][4..10],
            &[0x2E, 0xFF, 0x15, 0x6C, 0xF6, 0x58]
        );
        assert_eq!(
            &R615EP_CODE[15][20..26],
            &[0x2E, 0xFF, 0x15, 0xA0, 0xF7, 0x58]
        );
        assert_eq!(
            &R615EP_CODE[7][45..51],
            &[0x2E, 0xFF, 0x15, 0xE8, 0xF5, 0x58]
        );
        assert_eq!(&R615EP_CODE[6][52..55], &[0xC2, 0x10, 0x00]); // ret 0x10
        assert_eq!(&R615EP_CODE[7][29..32], &[0xC2, 0x08, 0x00]); // case 1 ret 8
    }

    #[test]
    fn r615ep_dump_constant_tables_are_exact_in_7_dumps() {
        assert_eq!(R615EP_DWORD_7C4BEC, [0; 7]);
        assert_eq!(R615EP_PTR_661950_0[0], 0x0065_B030);
        assert_eq!(R615EP_PTR_661950_0[5], 0);
        assert!(R615EP_PTR_661950_0
            .iter()
            .enumerate()
            .all(|(i, &p)| (p == 0) == (i == 5)));
        assert_eq!(R615EP_DWORD_65B030_14C, [0; 6]);
        assert_eq!(R615EP_DWORD_825818, [0; 7]);
        assert_eq!(R615EP_IAT_58F66C[0], 0x761B_72E0);
        assert_eq!(R615EP_IAT_58F66C[5], 0x7674_72E0);
        assert!(R615EP_IAT_58F66C.iter().all(|&v| v != 0));
        assert_eq!(R615EP_DWORD_68AB00, [0; 7]);
        assert_eq!(R615EP_TABLE_679588_4, [[0u32; 4]; 7]);
        assert_eq!(R615EP_DWORD_72B830, [0; 7]);
        assert_eq!(R615EP_DWORD_68BFD4, [0; 7]);
        assert_eq!(R615EP_DWORD_7C4BE4, [0; 7]);
        assert_eq!(R615EP_DWORD_729284, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R615EP_F64_5942DC_BITS, [0x405F_C000_0000_0000; 7]);
        assert_eq!(f64::from_bits(R615EP_F64_5942DC_BITS[0]), 127.0);
        assert_eq!(R615EP_DWORD_7C3CF0, [100, 100, 100, 100, 100, 97, 97]);
        assert_eq!(R615EP_DWORD_741BCC[5], 0x067E_5070);
        assert!(R615EP_DWORD_741BCC
            .iter()
            .enumerate()
            .all(|(i, &v)| (v != 0) == (i == 5)));
        assert_eq!(R615EP_BLOCK_54F3B0_16, [[0u32; 4]; 7]);
        assert_eq!(R615EP_DWORD_5B7B2C, [0; 7]);
        assert_eq!(R615EP_DWORD_7C4BF4, [0; 7]);
        assert_eq!(R615EP_DWORD_7C4CE4, [0; 7]);
        assert_eq!(R615EP_DWORD_7C3D10, [1; 7]);
        assert_eq!(R615EP_DWORD_7C3D14, [2; 7]);
        assert_eq!(R615EP_DWORD_7C3D18, [3; 7]);
        assert_eq!(R615EP_DWORD_689DC4, [0; 7]);
        assert_eq!(R615EP_DWORD_689DC8, [0; 7]);
        assert_eq!(R615EP_DWORD_689DCC, [0; 7]);
        assert_eq!(
            R615EP_DWORD_9EDAA8,
            [
                0x0026_0594,
                0x00ED_0200,
                0x004F_068A,
                0x08F1_05FE,
                0x03AE_074C,
                0x027F_0CEE,
                0x0CEB_0750
            ]
        );
        let mut sorted = R615EP_DWORD_9EDAA8;
        sorted.sort_unstable();
        assert!(sorted.windows(2).all(|w| w[0] != w[1]));
        assert_eq!(R615EP_IAT_58F7A0[0], 0x7642_5AB0);
        assert_eq!(R615EP_IAT_58F7A0[6], 0x7766_5AB0);
        assert_eq!(R615EP_DWORD_5C712C, [0; 7]);
        assert_eq!(R615EP_DWORD_5C7130, [0; 7]);
        assert_eq!(R615EP_DWORD_5C7134, [0; 7]);
        assert_eq!(
            R615EP_JUMPTABLE_58054C,
            [[0x0058_0574, 0x0058_057D, 0x0058_0580, 0x0058_058C]; 7]
        );
        assert_eq!(R615EP_IAT_58F5E8[0], 0x7619_9350);
        assert_eq!(R615EP_IAT_58F5E8[6], 0x7672_9350);
    }

    #[test]
    fn r615ep_43c5d0_selects_index_only_in_mode_1_and_reads_field_14c() {
        let index_seen = Cell::new(0xFFFF_FFFFu32);
        let r = r615ep_43c5d0(
            0xDEAD_BEEF,
            R615EP_DWORD_7C4BEC[0],
            |i| {
                index_seen.set(i);
                R615EP_PTR_661950_0[0]
            },
            |base| {
                assert_eq!(base, 0x0065_B030);
                R615EP_DWORD_65B030_14C[0]
            },
        );
        assert_eq!((r, index_seen.get()), (0, 0));
        let r = r615ep_43c5d0(
            7,
            1,
            |i| {
                index_seen.set(i);
                0x1000
            },
            |base| base + 0x14C,
        );
        assert_eq!((r, index_seen.get()), (0x114C, 1));
        let r = r615ep_43c5d0(
            6,
            1,
            |i| {
                index_seen.set(i);
                0x1000
            },
            |base| base + 0x14C,
        );
        assert_eq!((r, index_seen.get()), (0x114C, 0));
        assert!(r615ep_contains(
            &R615EP_CODE[0],
            &[0x8B, 0x04, 0x85, 0x50, 0x19, 0x66, 0x00]
        )); // mov eax,[eax*4+0x661950]
        assert!(r615ep_contains(
            &R615EP_CODE[0],
            &[0x8B, 0x80, 0x4C, 0x01, 0x00, 0x00]
        )); // mov eax,[eax+0x14c]
        assert!(r615ep_contains(&R615EP_CODE[0], &[0x83, 0xFA, 0x01])); // cmp edx,1
    }

    #[test]
    fn r615ep_453d79_filter_result_inverts_into_825818_and_returns_saved_seh() {
        for &(filter_result, want_global) in &[(0i32, 1u32), (1, 0), (0x7FFF_FFFF, 0), (-1, 0)] {
            let events = RefCell::new(Vec::<&'static str>::new());
            let mut local = 0x1111_2222u32;
            let (ret, global) = r615ep_453d79(
                0x0033_0000,
                &mut local,
                |slot| {
                    events.borrow_mut().push("filter");
                    assert_eq!(*slot, 0x1111_2222);
                    filter_result
                },
                |eax| {
                    events.borrow_mut().push("54d4bd");
                    assert_eq!(eax, 1);
                },
            );
            assert_eq!(global, want_global);
            assert_eq!(ret, 0x0033_0000);
            assert_eq!(*events.borrow(), ["filter", "54d4bd"]);
        }
        // The two arms: zero filter result -> mov eax,1; non-zero -> xor eax,eax.
        assert!(r615ep_contains(
            &R615EP_CODE[1],
            &[0xA3, 0x18, 0x58, 0x82, 0x00]
        )); // mov [0x825818],eax
        assert_eq!(R615EP_CODE[1][15], 0xB8); // mov eax,1 (zero-filter arm)
        assert_eq!(&R615EP_CODE[1][22..24], &[0x31, 0xC0]); // xor eax,eax
        assert_eq!(R615EP_IAT_58F66C[0], 0x761B_72E0);
    }

    #[test]
    fn r615ep_464410_copies_table_entry_to_both_globals_and_returns_zero() {
        let mut a = 0xAAAA_AAAAu32;
        let mut b = 0xBBBB_BBBBu32;
        let mut seen = 0u32;
        let r = r615ep_464410(
            R615EP_DWORD_68AB00[0],
            |i| {
                seen = i;
                R615EP_TABLE_679588_4[0][i as usize]
            },
            &mut a,
            &mut b,
        );
        assert_eq!((r, seen, a, b), (0, 0, 0, 0));
        let r = r615ep_464410(2, |i| 0x1000 + i, &mut a, &mut b);
        assert_eq!((r, a, b), (0, 0x1002, 0x1002));
        assert!(r615ep_contains(
            &R615EP_CODE[2],
            &[0x8B, 0x14, 0x95, 0x88, 0x95, 0x67, 0x00]
        )); // mov edx,[edx*4+0x679588]
        assert!(r615ep_contains(
            &R615EP_CODE[2],
            &[0x89, 0x15, 0x30, 0xB8, 0x72, 0x00]
        ));
        assert!(r615ep_contains(
            &R615EP_CODE[2],
            &[0x89, 0x15, 0xD4, 0xBF, 0x68, 0x00]
        ));
    }

    #[test]
    fn r615ep_495840_initializes_when_flag_zero_then_calls_486910_with_eax_2_ecx_this() {
        let events = RefCell::new(Vec::<&'static str>::new());
        let args = Cell::new((0u32, 0u32));
        let r = r615ep_495840(
            0xABCD_1234,
            R615EP_DWORD_7C4BE4[0],
            || events.borrow_mut().push("513070"),
            |eax, ecx| {
                events.borrow_mut().push("486910");
                args.set((eax, ecx));
            },
        );
        assert_eq!(r, 2);
        assert_eq!(*events.borrow(), ["513070", "486910"]);
        assert_eq!(args.get(), (2, 0xABCD_1234));
        events.borrow_mut().clear();
        let r = r615ep_495840(
            0x5555,
            1,
            || events.borrow_mut().push("513070"),
            |eax, ecx| {
                events.borrow_mut().push("486910");
                args.set((eax, ecx));
            },
        );
        assert_eq!(r, 2);
        assert_eq!(*events.borrow(), ["486910"]);
        assert_eq!(args.get(), (2, 0x5555));
        assert!(r615ep_contains(
            &R615EP_CODE[3],
            &[0x83, 0x3D, 0xE4, 0x4B, 0x7C, 0x00, 0x00]
        )); // cmp dword [0x7c4be4],0
        assert!(r615ep_contains(
            &R615EP_CODE[3],
            &[0xB8, 0x02, 0x00, 0x00, 0x00]
        )); // mov eax,2
    }

    #[test]
    fn r615ep_4a14d0_maps_nonzero_probe_to_9() {
        assert_eq!(r615ep_4a14d0(|| 0), 0);
        assert_eq!(r615ep_4a14d0(|| 1), 9);
        assert_eq!(r615ep_4a14d0(|| -1), 9);
        assert!(r615ep_contains(
            &R615EP_CODE[4],
            &[0xB8, 0x09, 0x00, 0x00, 0x00]
        )); // mov eax,9
        assert_eq!(&R615EP_CODE[4][20..22], &[0x85, 0xC0]); // test eax,eax
    }

    #[test]
    fn r615ep_4b34e0_releases_nonzero_pointer_and_clears_to_zero() {
        let mut g = R615EP_DWORD_741BCC[0]; // 0 in pairfinal
        let called = Cell::new(false);
        let r = r615ep_4b34e0(0x1234_5678, &mut g, |_| called.set(true));
        assert_eq!((r, g, called.get()), (0x1234_5678, 0, false));
        let mut g = R615EP_DWORD_741BCC[5]; // 0x067E5070 in dialog
        let seen = Cell::new(0u32);
        let r = r615ep_4b34e0(0x1234_5678, &mut g, |p| seen.set(p));
        assert_eq!((r, g, seen.get()), (0x1234_5678, 0, 0x067E_5070));
        assert!(r615ep_contains(
            &R615EP_CODE[5],
            &[0x89, 0x0D, 0xCC, 0x1B, 0x74, 0x00]
        )); // mov [0x741bcc],ecx
        assert!(r615ep_contains(&R615EP_CODE[5], &[0x89, 0xD0, 0x31, 0xC9])); // mov eax,edx; xor ecx,ecx
    }

    #[test]
    fn r615ep_551490_callback_copies_block_and_calls_a4_only_when_a1_zero() {
        let called = Cell::new(false);
        let args = Cell::new((0u32, 0u32));
        let r = r615ep_551490(1, 0x1111, 0x2222, |block: &[u32; 4], a2, a3| {
            called.set(true);
            args.set((a2, a3));
            assert_eq!(block, &[0u32; 4]);
        });
        assert_eq!(r, 1);
        assert!(!called.get());
        let r = r615ep_551490(0, 0x1111, 0x2222, |block: &[u32; 4], a2, a3| {
            called.set(true);
            args.set((a2, a3));
            assert_eq!(block, &R615EP_BLOCK_54F3B0_16[0]);
        });
        assert_eq!(r, 1);
        assert!(called.get());
        assert_eq!(args.get(), (0x1111, 0x2222));
        assert!(r615ep_contains(
            &R615EP_CODE[6],
            &[0xBE, 0xB0, 0xF3, 0x54, 0x00]
        )); // mov esi,0x54f3b0
        assert!(r615ep_contains(&R615EP_CODE[6], &[0xA5, 0xA5, 0xA5, 0xA5])); // 4x movsd
        assert!(r615ep_contains(&R615EP_CODE[6], &[0x8B, 0x5C, 0x24, 0x28])); // mov ebx,[esp+0x28] (a3)
    }

    #[test]
    fn r615ep_580560_jump_table_dispatches_cases_0_2_3_and_ignores_others() {
        assert_eq!(r615ep_580560_action(0), R615Ep580560Action::Case0Call4010E0);
        assert_eq!(r615ep_580560_action(1), R615Ep580560Action::Case1Noop);
        assert_eq!(r615ep_580560_action(2), R615Ep580560Action::Case2Call565970);
        assert_eq!(
            r615ep_580560_action(3),
            R615Ep580560Action::Case3CallOutputDebugStringA
        );
        assert_eq!(r615ep_580560_action(4), R615Ep580560Action::OutOfRange);
        assert_eq!(
            r615ep_580560_action(0xFFFF_FFFF),
            R615Ep580560Action::OutOfRange
        );
        // Dumped jump-table entries are offsets into this body.
        let ea = R615EP_EAS[7];
        for (case, &target) in R615EP_JUMPTABLE_58054C[0].iter().enumerate() {
            let off = (target - ea) as usize;
            assert!(off < R615EP_CODE[7].len(), "case {case} target in body");
        }
        assert_eq!(R615EP_JUMPTABLE_58054C[0][0] - ea, 20);
        assert_eq!(R615EP_JUMPTABLE_58054C[0][1] - ea, 29);
        assert_eq!(R615EP_JUMPTABLE_58054C[0][2] - ea, 32);
        assert_eq!(R615EP_JUMPTABLE_58054C[0][3] - ea, 44);
        let calls = RefCell::new(Vec::<u32>::new());
        let msg = Cell::new(0u32);
        r615ep_580560(0, 0x7777, |target, m| {
            calls.borrow_mut().push(target);
            msg.set(m);
        });
        assert_eq!(*calls.borrow(), [0x0040_10E0]);
        assert_eq!(msg.get(), 0x7777);
        for ignored in [1u32, 4, 0x8000_0000, 0xFFFF_FFFF] {
            let hit = Cell::new(false);
            r615ep_580560(ignored, 0x7777, |_, _| hit.set(true));
            assert!(!hit.get(), "a1={ignored} must not call");
        }
        let calls = RefCell::new(Vec::<u32>::new());
        r615ep_580560(2, 0x7777, |target, _| calls.borrow_mut().push(target));
        r615ep_580560(3, 0x7777, |target, _| calls.borrow_mut().push(target));
        assert_eq!(*calls.borrow(), [0x0056_5970, 0x0058_F5E8]);
        assert!(r615ep_contains(
            &R615EP_CODE[7],
            &[0xFF, 0x24, 0x85, 0x4C, 0x05, 0x58, 0x00]
        )); // jmp [eax*4+0x58054c]
        assert_eq!(R615EP_IAT_58F5E8[0], 0x7619_9350);
    }

    #[test]
    fn r615ep_470430_gated_scaling_by_127_rint_to_7c3cf0() {
        // Gate non-zero (six dumps): no call, output untouched.
        let mut out = R615EP_DWORD_7C3CF0[0];
        let called = Cell::new(false);
        r615ep_470430(0x1000, R615EP_DWORD_729284[0], &mut out, |_, _| {
            called.set(true);
            1.0
        });
        assert_eq!((out, called.get()), (100, false));
        // Gate zero (dialog dump): probe called with (a1, edx=0).
        let seen = Cell::new((0u32, 0xFFFF_FFFFu32));
        r615ep_470430(0x2000, R615EP_DWORD_729284[5], &mut out, |eax, edx| {
            seen.set((eax, edx));
            100.0 / 127.0
        });
        assert_eq!(seen.get(), (0x2000, 0));
        assert_eq!(out, 100);
        assert_eq!(R615EP_DWORD_7C3CF0[0], out);
        r615ep_470430(0, 0, &mut out, |_, _| 1.0);
        assert_eq!(out, 127);
        r615ep_470430(0, 0, &mut out, |_, _| 0.5);
        assert_eq!(out, 64);
        r615ep_470430(0, 0, &mut out, |_, _| -0.5);
        assert_eq!(out, -64);
        r615ep_470430(0, 0, &mut out, |_, _| 97.0 / 127.0);
        assert_eq!(out, R615EP_DWORD_7C3CF0[5]);
        assert!(r615ep_contains(
            &R615EP_CODE[8],
            &[0xDC, 0x0D, 0xDC, 0x42, 0x59, 0x00]
        )); // fmul qword [0x5942dc]
        assert!(r615ep_contains(
            &R615EP_CODE[8],
            &[0xDB, 0x1D, 0xF0, 0x3C, 0x7C, 0x00]
        )); // fistp dword [0x7c3cf0]
    }

    #[test]
    fn r615ep_48b4d0_calls_487c70_then_4894f0_with_result_minus_one() {
        let second = Cell::new((0u32, 0u32));
        let first_arg = Cell::new(0xFFFF_FFFFu32);
        let r = r615ep_48b4d0(
            R615EP_DWORD_5B7B2C[0],
            |p| {
                first_arg.set(p);
                5
            },
            |eax, edx| second.set((eax, edx)),
        );
        assert_eq!(r, 0);
        assert_eq!(first_arg.get(), 0);
        assert_eq!(second.get(), (0, 4));
        let second = Cell::new((0u32, 0u32));
        let r = r615ep_48b4d0(
            0x3000,
            |p| {
                assert_eq!(p, 0x3000);
                0
            },
            |eax, edx| second.set((eax, edx)),
        );
        assert_eq!(r, 0);
        assert_eq!(second.get(), (0x3000, 0xFFFF_FFFF));
        assert_eq!(R615EP_CODE[9][31], 0x4A); // dec edx between the two calls
        assert!(r615ep_contains(
            &R615EP_CODE[9],
            &[0xA1, 0x2C, 0x7B, 0x5B, 0x00]
        )); // mov eax,[0x5b7b2c]
    }

    #[test]
    fn r615ep_550df0_probe_then_vtable_slot_80_with_field_9() {
        let probe_seen = Cell::new((0xFFFF_FFFFu32, 0u32));
        let r = r615ep_550df0(
            0x1234_0000,
            |eax, edx, buf| {
                probe_seen.set((eax, edx));
                assert_eq!(buf.len(), 27);
                buf[9] = 0xDEAD_BEEF;
                0
            },
            |_| panic!("vtable must not be read when probe returns 0"),
            |_, _, _| panic!("slot must not be called when probe returns 0"),
        );
        assert_eq!(r, 0);
        assert_eq!(probe_seen.get(), (0, 0x1234_0000));
        let slot = Cell::new((0u32, 0u32, 0u32));
        let r = r615ep_550df0(
            0x1234_0000,
            |eax, edx, buf| {
                assert_eq!((eax, edx), (0, 0x1234_0000));
                buf[9] = 0xDEAD_BEEF;
                1
            },
            |this| {
                assert_eq!(this, 0x1234_0000);
                0x7000
            },
            |this, target, field| slot.set((this, target, field)),
        );
        assert_eq!(r, 1);
        assert_eq!(slot.get(), (0x1234_0000, 0x7080, 0xDEAD_BEEF));
        assert!(r615ep_contains(&R615EP_CODE[10], &[0x8B, 0x54, 0x24, 0x24])); // mov edx,[esp+0x24] -> buf[9]
        assert!(r615ep_contains(
            &R615EP_CODE[10],
            &[0xFF, 0x90, 0x80, 0x00, 0x00, 0x00]
        )); // call [eax+0x80]
        assert!(r615ep_contains(&R615EP_CODE[10], &[0x83, 0xC4, 0x6C])); // add esp,0x6c (108-byte buffer)
    }

    #[test]
    fn r615ep_46fd50_copies_three_dumped_sources_in_order() {
        for i in 0..7 {
            let mut a = R615EP_DWORD_689DC4[i];
            let mut b = R615EP_DWORD_689DC8[i];
            let mut c = R615EP_DWORD_689DCC[i];
            let r = r615ep_46fd50(
                R615EP_DWORD_7C3D10[i],
                R615EP_DWORD_7C3D18[i],
                R615EP_DWORD_7C3D14[i],
                &mut a,
                &mut b,
                &mut c,
            );
            assert_eq!(r, 0);
            assert_eq!((a, b, c), (1, 3, 2), "dump {i}");
        }
        assert!(r615ep_contains(
            &R615EP_CODE[11],
            &[0xA1, 0x10, 0x3D, 0x7C, 0x00]
        )); // mov eax,[0x7c3d10]
        assert!(r615ep_contains(
            &R615EP_CODE[11],
            &[0xA1, 0x18, 0x3D, 0x7C, 0x00]
        )); // mov eax,[0x7c3d18]
        assert!(r615ep_contains(
            &R615EP_CODE[11],
            &[0xA1, 0x14, 0x3D, 0x7C, 0x00]
        )); // mov eax,[0x7c3d14]
        assert!(r615ep_contains(
            &R615EP_CODE[11],
            &[0xA3, 0xC4, 0x9D, 0x68, 0x00]
        )); // mov [0x689dc4],eax
        assert!(r615ep_contains(
            &R615EP_CODE[11],
            &[0xA3, 0xC8, 0x9D, 0x68, 0x00]
        )); // mov [0x689dc8],eax
        assert!(r615ep_contains(
            &R615EP_CODE[11],
            &[0xA3, 0xCC, 0x9D, 0x68, 0x00]
        )); // mov [0x689dcc],eax
    }

    #[test]
    fn r615ep_476420_48b050_4beb20_465cb0_46f8c0_4763c0_return_zero_without_side_effects() {
        assert_eq!(r615ep_476420(), 0);
        assert_eq!(r615ep_48b050(), 0);
        assert_eq!(r615ep_4beb20(), 0);
        assert_eq!(r615ep_465cb0(), 0);
        assert_eq!(r615ep_46f8c0(), 0);
        assert_eq!(r615ep_4763c0(), 0);
        for &i in &R615EP_ZERO_RETURN_INDICES {
            let code = R615EP_CODE[i];
            assert!(R615EP_DIRECT_CALLS[i].is_empty(), "EA {:#x}", R615EP_EAS[i]);
            assert!(
                R615EP_INDIRECT_CALLS[i].is_empty(),
                "EA {:#x}",
                R615EP_EAS[i]
            );
            assert!(
                code.ends_with(&[0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3]),
                "EA {:#x} tail",
                R615EP_EAS[i]
            );
            // The probe found no call instruction at all in these bodies; the
            // only memory forms are [ebp-...] stack slots from the dead-local
            // block (raw 0xE8 bytes can occur as a displacement, e.g. 89 45 E8).
        }
        // The six dumped sizes: 57,57,57,58,58,58.
        let sizes: Vec<u16> = R615EP_ZERO_RETURN_INDICES
            .iter()
            .map(|&i| R615EP_SIZES[i])
            .collect();
        assert_eq!(sizes, [57, 57, 57, 58, 58, 58]);
    }

    #[test]
    fn r615ep_54f880_client_rect_width_and_height_and_returns_height() {
        let seen = Cell::new((0u32, 0i32));
        let mut w = -1;
        let mut h = -1;
        let r = r615ep_54f880(R615EP_DWORD_9EDAA8[0], &mut w, &mut h, |hwnd, rect| {
            seen.set((hwnd, 0));
            assert_eq!(hwnd, 0x0026_0594);
            *rect = [10, 20, 110, 220];
            1
        });
        assert_eq!((w, h, r), (100, 200, 200));
        assert_eq!(seen.get().0, R615EP_DWORD_9EDAA8[0]);
        assert_eq!(
            r615ep_54f880(0, &mut w, &mut h, |_, rect| {
                *rect = [0, 0, 640, 480];
                1
            }),
            480
        );
        assert_eq!((w, h), (640, 480));
        assert!(R615EP_DWORD_9EDAA8.iter().all(|&x| x != 0));
        assert!(r615ep_contains(
            &R615EP_CODE[15],
            &[0x8B, 0x15, 0xA8, 0xDA, 0x9E, 0x00]
        )); // mov edx,[0x9edaa8]
        assert!(r615ep_contains(
            &R615EP_CODE[15],
            &[0x8B, 0x44, 0x24, 0x08, 0x8B, 0x0C, 0x24, 0x29, 0xC8]
        )); // right-left
        assert!(r615ep_contains(
            &R615EP_CODE[15],
            &[0x8B, 0x44, 0x24, 0x0C, 0x8B, 0x74, 0x24, 0x04, 0x29, 0xF0]
        )); // bottom-top
        assert_eq!(R615EP_IAT_58F7A0[5], 0x7766_5AB0);
    }

    #[test]
    fn r615ep_56dab0_releases_nonzero_pointer_and_always_zeroes_7134() {
        let mut g2c = R615EP_DWORD_5C712C[0];
        let mut g30 = R615EP_DWORD_5C7130[0];
        let mut g34 = R615EP_DWORD_5C7134[0];
        let called = Cell::new(false);
        let r = r615ep_56dab0(0xCAFE, &mut g2c, &mut g30, &mut g34, |_| {
            called.set(true);
            0
        });
        assert_eq!((r, g2c, g30, g34, called.get()), (0xCAFE, 0, 0, 0, false));
        let mut g2c = 0x1234;
        let mut g30 = 0x5555;
        let mut g34 = 0x9999;
        let seen = Cell::new(0u32);
        let r = r615ep_56dab0(0xCAFE, &mut g2c, &mut g30, &mut g34, |p| {
            seen.set(p);
            0x77
        });
        assert_eq!((r, g2c, g30, g34, seen.get()), (0x77, 0, 0, 0, 0x1234));
        let mut g2c = 1;
        let mut g30 = 2;
        let mut g34 = 3;
        let r = r615ep_56dab0(9, &mut g2c, &mut g30, &mut g34, |_| 0);
        assert_eq!((r, g2c, g30, g34), (0, 0, 0, 0));
        assert!(r615ep_contains(
            &R615EP_CODE[16],
            &[0x89, 0x0D, 0x2C, 0x71, 0x5C, 0x00]
        )); // mov [0x5c712c],ecx
        assert!(r615ep_contains(
            &R615EP_CODE[16],
            &[0x89, 0x0D, 0x30, 0x71, 0x5C, 0x00]
        )); // mov [0x5c7130],ecx
        assert!(r615ep_contains(
            &R615EP_CODE[16],
            &[0x89, 0x35, 0x34, 0x71, 0x5C, 0x00]
        )); // mov [0x5c7134],esi
    }

    #[test]
    fn r615ep_579e24_579ff4_pack_low_byte_twice_into_four_dwords_and_return_entry_eax() {
        for (i, &ea) in [R615EP_EAS[17], R615EP_EAS[18]].iter().enumerate() {
            let mut out = [0u32; 4];
            let ret = if i == 0 {
                r615ep_579e24(0xDEAD_BEEF, &mut out, 0x1122_3344, 0xABCD)
            } else {
                r615ep_579ff4(0xDEAD_BEEF, &mut out, 0x1122_3344, 0xABCD)
            };
            assert_eq!(ret, 0xDEAD_BEEF);
            assert_eq!(out, [0x4400_4400, 0x4400_4400, 0xCD00_CD00, 0xCD00_CD00]);
            assert_eq!(ea, 0x0057_9E24 + 0x1D0 * i as u32);
            let mut out = [0u32; 4];
            let _ = r615ep_579e24(0, &mut out, 0x12, 0x00FF_FF00);
            assert_eq!(out, [0x1200_1200, 0x1200_1200, 0, 0]);
            let mut out = [0u32; 4];
            let _ = r615ep_579ff4(0, &mut out, 0xFFFF_FFFF, 0x1234_5600);
            assert_eq!(out, [0xFF00_FF00, 0xFF00_FF00, 0, 0]);
        }
        assert_eq!(R615EP_CODE_SHA256[17], R615EP_CODE_SHA256[18]);
        for &i in &[17usize, 18] {
            let code = R615EP_CODE[i];
            assert_eq!(&code[0..6], &[0x55, 0x8B, 0xEC, 0x50, 0x53, 0x56]); // push ebp; mov ebp,esp; push eax; push ebx; push esi
            assert!(r615ep_contains(code, &[0xC1, 0xE0, 0x18])); // shl eax,0x18
            assert!(r615ep_contains(code, &[0x66, 0x8B, 0xC3])); // mov ax,bx
            assert!(r615ep_contains(code, &[0x66, 0xC1, 0xE0, 0x08])); // shl ax,8
            assert_eq!(&code[52..57], &[0x5E, 0x5B, 0x58, 0xC9, 0xC3]); // pop esi; pop ebx; pop eax; leave; ret
        }
    }

    #[test]
    fn r615ep_48e060_calls_530080_with_0x506_then_optional_4c6c10_in_mode_4() {
        let first = Cell::new((0xFFFF_FFFFu32, 0xFFFF_FFFFu32));
        let mut field = 0u32;
        let r = r615ep_48e060(
            0x2000_0000,
            0x3333_4444,
            R615EP_DWORD_7C4BF4[0],
            R615EP_DWORD_7C4CE4[0],
            &mut field,
            |eax, ecx| {
                first.set((eax, ecx));
                0xAAAA_0001
            },
            |_| panic!("mode 0 must not call 0x4C6C10"),
        );
        assert_eq!((r, field), (0, 0xAAAA_0001));
        assert_eq!(first.get(), (0x506, 0x3333_4444));
        let mut field = 0u32;
        let second = Cell::new(0xFFFF_FFFFu32);
        let r = r615ep_48e060(
            0x2000_0000,
            0x3333_4444,
            4,
            R615EP_DWORD_7C4CE4[5],
            &mut field,
            |_, _| 0xAAAA_0001,
            |eax| {
                second.set(eax);
                0xBBBB_0002
            },
        );
        assert_eq!((r, field), (0, 0xBBBB_0002));
        assert_eq!(second.get(), 0);
        assert!(r615ep_contains(
            &R615EP_CODE[22],
            &[0xB8, 0x06, 0x05, 0x00, 0x00]
        )); // mov eax,0x506
        assert!(r615ep_contains(
            &R615EP_CODE[22],
            &[0x83, 0x3D, 0xF4, 0x4B, 0x7C, 0x00, 0x04]
        )); // cmp dword [0x7c4bf4],4
        assert!(r615ep_contains(&R615EP_CODE[22], &[0x89, 0x42, 0x58])); // mov [edx+0x58],eax
        assert!(r615ep_contains(
            &R615EP_CODE[22],
            &[0xA1, 0xE4, 0x4C, 0x7C, 0x00]
        )); // mov eax,[0x7c4ce4]
    }
}
