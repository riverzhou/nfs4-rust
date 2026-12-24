//! Round 612 Batch DV -- dump-numeric alignment of 28 tiny functions (55..58 B).
//!
//! Code bytes, direct-call targets, strings and observed globals come from the
//! seven sparse read-only dumps (`pairfinal`, `gstatecheck`, `gstatecheck2`,
//! `inputlive`, `inputlive2`, `dialog`, `pause`) via `tools/research/dump_align_kit.py`,
//! which maps VAs through each `*.full.bin.ranges.json` sidecar.  No reference
//! image or perceptual metric is used.
//!
//! | EA | size | function | dump-disassembly semantics |
//! |---|---|---|---|
//! | 0x00475370 | 55 | `sub_475370` | a1+0x31c -> sub_473450(buf) -> sub_472690 -> sub_471e10(buf,a2); returns 0 |
//! | 0x00511370 | 55 | `sub_511370` | edx=eax=(a1==0); sub_46CE10(eax,edx); sub_4D1BC0() |
//! | 0x00511540 | 55 | `sub_511540` | sub_43A600; 4F7340/522300/539CA0/4CE720/528C20 each followed by 4F7340 |
//! | 0x0052A1C0 | 55 | `sub_52A1C0` | dword[a1+0xd0] = sub_556150(); dword[a1+0xd4] = 0; returns a2 (inc on dead stack copy) |
//! | 0x0042E7E0 | 56 | `sub_42E7E0` | if byte_5AEBF1: sub_41F4C0(0,0), flag=0; else sub_41F4C0(0,dword_7C3CFC), flag=1 |
//! | 0x0044EFA0 | 56 | `sub_44EFA0` | dword_5B05A0=0.1f; if (byte_5C3B08 & byte_5C3B06 & byte_5C3AF2)!=0: =0.001f; returns byte_5C3B08 |
//! | 0x00453950 | 56 | `sub_453950` | SEH frame setup sub_54D438(buf,0x5B0800); call a1(); marks frame byte 0xFF |
//! | 0x00460A10 | 56 | `sub_460A10` | if byte_681808 != 0: sub_44F530(0,&byte_681808,0), byte_681808=0; returns 0 |
//! | 0x00463C80 | 56 | `sub_463C80` | dword_682108=a1; byte[a1+8]|=8; dword[a1+0x58]=1; memset(a2,0,0x28) |
//! | 0x00497440 | 56 | `sub_497440` | dword_72AE00=sub_530080(a1); sub_481E40(1,0x72AE00,1,0x400,0) |
//! | 0x004DE380 | 56 | `sub_4DE380` | sub_4DE2C0(0); if dword_7C4BEC==1: sub_4DDF90(1,7C3E10,7C3E14,7C3DE8) |
//! | 0x005345E0 | 56 | `sub_5345E0` | 9E7FDC(2); 5344E0; 9E7FF0; 9E7FE0; 5344E0; 9E7FF0; 9E7FE0; 534470 |
//! | 0x0056DEC0 | 56 | `sub_56DEC0` | result[0..4]=0; result[6]=[a3+0x18]; result[5]=a4; result[4]=a2 or 0x56DDA0 |
//! | 0x004017D0 | 57 | `sub_4017D0` | ebx=dword_7C4CAC-[a2+0x2b0]; edx=dword_5ABC0C[[a1+0x6d0]]; sub_429A00(a1,edx,ecx,ebx) |
//! | 0x0041C4C0 | 57 | `sub_41C4C0` | if dword_7C4CF0!=0: eax='spdRA.bin' else 'spdFA.bin'; sub_4385D0; sub_41C360(v,ecx=0); dword_5CCF3C=0 |
//! | 0x00438750 | 57 | `sub_438750` | dword_655A48=0; if dword_64F9C8: sub_438720(&64F9C8,old); sub_432F40(old); 439D50; 438BC0; 41E940 |
//! | 0x004501E0 | 57 | `sub_4501E0` | sub_546118(a1,'rb',a2); if handle==0 return 0; sub_5462D0(handle); return 1 |
//! | 0x0048E720 | 57 | `sub_48E720` | returns s[0]=='[' && s[strlen(s)-1]==']' |
//! | 0x004A19D0 | 57 | `sub_4A19D0` | if strcmp(a1,'compare')!=0 && strcmp(a1,'compare2')!=0: dword_72B828=a1; return a1; else 0 |
//! | 0x004EF040 | 57 | `sub_4EF040` | dword_821C9C=0x40000000; 821CA0=0x3FC00000; 821CA4=0x40A00000; 821C50=0x101014 |
//! | 0x005057C0 | 57 | `sub_5057C0` | word_5BE938=word_5BE93A=0; sub_492490('playpan',2,this); sub_505530; word[[[0x5BEB50]+0x38]+0x76]=2 |
//! | 0x0053D530 | 57 | `sub_53D530` | base=0x8B0770 if a1==1 else 0x8B0068; returns base + 36*a2 + 4 |
//! | 0x0054F340 | 57 | `sub_54F340` | 5C433C=edx; 5C4338=eax; if 5C4330==0: SetWindowsHookExA(2,0x54E0E0,0,0) -> 5C4330, 5C4334=1 |
//! | 0x005552A0 | 57 | `sub_5552A0` | sub_54D790(a1,&v5,&v7,&v6,a2); if v5!=0: sub_54D940(v5); return v7[0] |
//! | 0x0055A960 | 57 | `sub_55A960` | if dword_5C3D18: FreeLibrary(it); dword_5C3D18=0; sub_573950(); sub_573B40(dword_5C3D1C) |
//! | 0x0057C9B0 | 57 | `sub_57C9B0` | record=0x9F55AC+3556*a1; arg2=min(a2,0x80000); call [record+0xDB0](record+0xD64,arg2) |
//! | 0x004103E0 | 58 | `sub_4103E0` | p=dword[a1+0x5B4]; if p: dword[p]=2; dword[p+8]=dword_853B5C+0x280; returns that |
//! | 0x004217F0 | 58 | `sub_4217F0` | if byte_5CECC8: 54ADF0(dword_5CECA0,0); if dword_7C4BEC==1 && byte_5CECC9: 54ADF0(dword_5CECA4,0) |

#![allow(dead_code)]

/// Dump order used by every `R612DV_*` per-dump array.
pub const R612DV_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// Entry EA, body size, SHA-256/FNV-1a of the dumped code bytes (identical 7/7).
pub const R612DV_EAS: [u32; 28] = [
    0x00475370, 0x00511370, 0x00511540, 0x0052A1C0, 0x0042E7E0, 0x0044EFA0, 0x00453950, 0x00460A10,
    0x00463C80, 0x00497440, 0x004DE380, 0x005345E0, 0x0056DEC0, 0x004017D0, 0x0041C4C0, 0x00438750,
    0x004501E0, 0x0048E720, 0x004A19D0, 0x004EF040, 0x005057C0, 0x0053D530, 0x0054F340, 0x005552A0,
    0x0055A960, 0x0057C9B0, 0x004103E0, 0x004217F0,
];

pub const R612DV_SIZES: [u16; 28] = [
    55, 55, 55, 55, 56, 56, 56, 56, 56, 56, 56, 56, 56, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57,
    57, 57, 58, 58,
];

pub const R612DV_CODE_SHA256: [&str; 28] = [
    "292a860fb8b73e6934993fa17819e35746457c6741199a482cf3c46234f1f74f",
    "0c2df321583e035480ff592220f2c1b9b25eff91d89875d9939a1738ce2ede49",
    "17c1ed775340ecf8dade05d7cfbe1f63047ddf93824ea79e939eaff14df82ab7",
    "db91d26cdc4aeb1145a6550e0b25051769d4d08351aa8d43b4cd2f2e60e33286",
    "702da04b10a77b35d39753949fcc4ba1d27d9db3c1715c0a8eafc1a1beeb3789",
    "4e2881f72f0255a28015de444a3d773f641457743bf6dbe9e6874e6360b07a76",
    "93eb9df592b59f5e7572f1fa08f67f61c73c4f400bb90d991c1d44a7331aade3",
    "66a8733bd92a4691ddcaeee602dfc0128b7eef0a3069825f1067d3b8180b623d",
    "27315a32ea99348a8f4391097875504157c62dce1e09ad2d5a8f0d612c4866ab",
    "7a7e3440e24d8b5a731e60b3efd6d96a20e8e79d8fc2f1ef879f657b0bbf9d73",
    "c7e63fec35ea0d51d33a9b8efff02813efbda70aace27c950f161eb3fc64f296",
    "bd779567ea8ed5e630c038f9c58808b561bef849e830c9cd81d171379a3bf933",
    "7de98b2a3296d54e10c963c48b7757054205298d57af9453746a6ebe1d8f583a",
    "209860e9c234638a9ff3adf8fd174ad4bc45c10b013986ed61d42bdc41068bd3",
    "82a3c95b86cba7b90e2c4450dcfe86be5093194d775cf97fb81d24b474ca497d",
    "502cb24d1d4aebdef764271d9348cfda037a94a108ec2e46f534e91779a977d0",
    "5b944173057e830a28dd92967dcfed04ad387047b8f05f69b14b3f326d3591a6",
    "081e02517d7f05db4ff9839258c6a00e46be7578d1d8c025f608ba62699433d1",
    "ce886f69693e0f682271d33cd819170feef7b867cef033999c9139441374708f",
    "e6748d3dc942e5739513cd823d92ba6f4d9ebb909e41e2e5841b1ab9969c98dd",
    "fceb6d63d5274eeec2eed240e4748d452bc60b1e5418c513357162d80b354c1e",
    "d16cb9e3e881b7431e41e9d5dd6be85cf2afdc99bbb713e8bb380e87f3f19c76",
    "6ce28a06a5c751f66b0451cb6e0e6394e58f12d0fa4f7f8dc7d7e57d7a94054c",
    "c689cbbbb14172c3680d21c5c2847178806d183ac3435d759aed00639bf35411",
    "b0b57c3e1bc1759b28e0226659516cd2547657ea0559378cf09639a2984694aa",
    "89dd358ba873a0f0d1c8cd5813c77b2f26ece77b84f2fcb4842d27fad27385ff",
    "262503e95b177a75afc21510971e4faaa59baf609147a45758a0bd892cadea38",
    "1e59e8bc03a77013f2e54e8630fda5c8d7564796d43be43755743ce8055d6173",
];

pub const R612DV_CODE_FNV64: [u64; 28] = [
    0x4054DDE836F2BE75,
    0x99B6685E7C99A720,
    0x1A263B2DC74518E5,
    0x90F7D6B2495651E4,
    0xE9B7E56EAA62CF9F,
    0xEAD1ABFB647492A2,
    0x72B05143C94BB5DF,
    0x7AE4FB86C32CFFBE,
    0x5117C7C920A44234,
    0x30C4B220054E4C5F,
    0x1043636A41E34C28,
    0x5D95BA009E0F23BE,
    0xFBFC78F0E64C57E9,
    0x392AD23484D7883F,
    0xDB04CB9C2B478020,
    0xC66D8C16A93D161E,
    0xAD1768C5D2C0F7A9,
    0xDC87C9959B9A3E0D,
    0xD585C0D28B9F16F7,
    0x56158C6A3ABD2BA3,
    0x42993717BBD522A9,
    0x9AD8BFF93A22B185,
    0x10EE51EC7419911B,
    0x8050D6042827924D,
    0xC336B32FBE268659,
    0x839CA2631998789A,
    0xBBEB957842B9D72D,
    0xF4E5799FF8AB229B,
];

/// The dumped code bytes at each EA (`pairfinal`; identical in all 7 dumps).
pub const R612DV_CODE: [&[u8]; 28] = [
    &[
        0x52, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x30, 0x01, 0x00, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45,
        0xFC, 0x05, 0x1C, 0x03, 0x00, 0x00, 0x8D, 0x95, 0xD0, 0xFE, 0xFF, 0xFF, 0xE8, 0xC0, 0xE0,
        0xFF, 0xFF, 0xE8, 0xFB, 0xD2, 0xFF, 0xFF, 0x8D, 0x85, 0xD0, 0xFE, 0xFF, 0xFF, 0xE8, 0x70,
        0xCA, 0xFF, 0xFF, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x75,
        0x07, 0xBA, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x02, 0x31, 0xD2, 0x83, 0x7D, 0xFC, 0x00, 0x75,
        0x07, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x02, 0x31, 0xC0, 0xE8, 0x73, 0xBA, 0xF5, 0xFF,
        0xE8, 0x1E, 0x08, 0xFC, 0xFF, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0xE8, 0xB8, 0x90, 0xF2, 0xFF, 0xE8, 0xF3, 0x5D, 0xFE, 0xFF, 0xE8, 0xAE,
        0x0D, 0x01, 0x00, 0xE8, 0xE9, 0x5D, 0xFE, 0xFF, 0xE8, 0x44, 0x87, 0x02, 0x00, 0xE8, 0xDF,
        0x5D, 0xFE, 0xFF, 0xE8, 0xBA, 0xD1, 0xFB, 0xFF, 0xE8, 0xD5, 0x5D, 0xFE, 0xFF, 0xE8, 0xB0,
        0x76, 0x01, 0x00, 0xE8, 0xCB, 0x5D, 0xFE, 0xFF, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0xE8, 0x7F, 0xBF,
        0x02, 0x00, 0x8B, 0x55, 0xF4, 0x89, 0x82, 0xD0, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF4, 0xC7,
        0x80, 0xD4, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x80, 0x3D, 0xF1, 0xEB, 0x5A, 0x00, 0x00, 0x74, 0x14, 0x31, 0xD2,
        0x31, 0xC0, 0xE8, 0xCA, 0x0C, 0xFF, 0xFF, 0x30, 0xD2, 0x88, 0x15, 0xF1, 0xEB, 0x5A, 0x00,
        0x5D, 0x5A, 0xC3, 0x8B, 0x15, 0xFC, 0x3C, 0x7C, 0x00, 0x31, 0xC0, 0xE8, 0xB2, 0x0C, 0xFF,
        0xFF, 0xC6, 0x05, 0xF1, 0xEB, 0x5A, 0x00, 0x01, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0xBA, 0xCD, 0xCC, 0xCC, 0x3D, 0x31, 0xC0, 0x89, 0x15, 0xA0, 0x05,
        0x5B, 0x00, 0x31, 0xD2, 0xA0, 0x06, 0x3B, 0x5C, 0x00, 0x8A, 0x15, 0xF2, 0x3A, 0x5C, 0x00,
        0x21, 0xC2, 0x31, 0xC0, 0xA0, 0x08, 0x3B, 0x5C, 0x00, 0x85, 0xC2, 0x74, 0x0A, 0xC7, 0x05,
        0xA0, 0x05, 0x5B, 0x00, 0x6F, 0x12, 0x83, 0x3A, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x20, 0x89, 0x45, 0xFC, 0x8D, 0x45, 0xE0,
        0xBA, 0x00, 0x08, 0x5B, 0x00, 0xE8, 0xCF, 0x9A, 0x0F, 0x00, 0x89, 0x55, 0xEC, 0x30, 0xE4,
        0x88, 0x65, 0xF0, 0xFF, 0x55, 0xFC, 0xC6, 0x45, 0xF0, 0xFF, 0x8B, 0x45, 0xE0, 0x64, 0xA3,
        0x00, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x31, 0xD2, 0x89, 0x55,
        0xFC, 0x80, 0x3D, 0x08, 0x18, 0x68, 0x00, 0x00, 0x74, 0x16, 0xBA, 0x08, 0x18, 0x68, 0x00,
        0x31, 0xDB, 0x31, 0xC0, 0xE8, 0xF9, 0xEA, 0xFE, 0xFF, 0x30, 0xD2, 0x88, 0x15, 0x08, 0x18,
        0x68, 0x00, 0x8B, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xA3,
        0x08, 0x21, 0x68, 0x00, 0x8A, 0x50, 0x08, 0x83, 0xC0, 0x5C, 0x80, 0xCA, 0x08, 0xBB, 0x28,
        0x00, 0x00, 0x00, 0x88, 0x50, 0xAC, 0x31, 0xD2, 0xC7, 0x40, 0xFC, 0x01, 0x00, 0x00, 0x00,
        0xE8, 0x5E, 0x2F, 0x0E, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC,
        0xE8, 0x2C, 0x8C, 0x09, 0x00, 0x6A, 0x00, 0xB9, 0x01, 0x00, 0x00, 0x00, 0xBB, 0x00, 0x04,
        0x00, 0x00, 0xBA, 0x00, 0xAE, 0x72, 0x00, 0xA3, 0x00, 0xAE, 0x72, 0x00, 0x89, 0xC8, 0xE8,
        0xCF, 0xA9, 0xFE, 0xFF, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x31, 0xC0, 0xE8, 0x33, 0xFF, 0xFF, 0xFF, 0x8B, 0x15,
        0xEC, 0x4B, 0x7C, 0x00, 0x83, 0xFA, 0x01, 0x75, 0x1B, 0x8B, 0x0D, 0xE8, 0x3D, 0x7C, 0x00,
        0x51, 0x8B, 0x1D, 0x14, 0x3E, 0x7C, 0x00, 0x53, 0x89, 0xD0, 0xFF, 0x35, 0x10, 0x3E, 0x7C,
        0x00, 0xE8, 0xDD, 0xFB, 0xFF, 0xFF, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x6A, 0x02, 0xFF, 0x15, 0xDC, 0x7F, 0x9E, 0x00, 0xE8, 0xEE,
        0xFE, 0xFF, 0xFF, 0xFF, 0x15, 0xF0, 0x7F, 0x9E, 0x00, 0xFF, 0x15, 0xE0, 0x7F, 0x9E, 0x00,
        0xE8, 0xDD, 0xFE, 0xFF, 0xFF, 0xFF, 0x15, 0xF0, 0x7F, 0x9E, 0x00, 0xFF, 0x15, 0xE0, 0x7F,
        0x9E, 0x00, 0xE8, 0x5C, 0xFE, 0xFF, 0xFF, 0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x8B, 0x49, 0x18, 0xC7, 0x00, 0x00, 0x00, 0x00, 0x00, 0xC7, 0x40, 0x04, 0x00, 0x00, 0x00,
        0x00, 0xC7, 0x40, 0x08, 0x00, 0x00, 0x00, 0x00, 0xC7, 0x40, 0x0C, 0x00, 0x00, 0x00, 0x00,
        0x89, 0x48, 0x18, 0x85, 0xD2, 0x74, 0x07, 0x89, 0x58, 0x14, 0x89, 0x50, 0x10, 0xC3, 0xBA,
        0xA0, 0xDD, 0x56, 0x00, 0x89, 0x58, 0x14, 0x89, 0x50, 0x10, 0xC3,
    ],
    &[
        0x53, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B, 0x1D,
        0xAC, 0x4C, 0x7C, 0x00, 0x8B, 0x55, 0xFC, 0x2B, 0x9A, 0xB0, 0x02, 0x00, 0x00, 0x8B, 0x55,
        0xF8, 0x8B, 0x92, 0xD0, 0x06, 0x00, 0x00, 0x8B, 0x14, 0x95, 0x0C, 0xBC, 0x5A, 0x00, 0x8B,
        0x45, 0xF8, 0xE8, 0xFC, 0x81, 0x02, 0x00, 0x89, 0xEC, 0x5D, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x83, 0x3D, 0xF0, 0x4C, 0x7C, 0x00, 0x00, 0x74,
        0x07, 0xB8, 0x7F, 0x1F, 0x59, 0x00, 0xEB, 0x05, 0xB8, 0x89, 0x1F, 0x59, 0x00, 0xE8, 0xEF,
        0xC0, 0x01, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x31, 0xC9, 0xE8, 0x72, 0xFE, 0xFF,
        0xFF, 0x89, 0x0D, 0x3C, 0xCF, 0x5C, 0x00, 0x89, 0xEC, 0x5D, 0x59, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x31, 0xD2, 0x8B, 0x0D, 0xC8, 0xF9, 0x64, 0x00, 0x89, 0x15,
        0x48, 0x5A, 0x65, 0x00, 0x85, 0xC9, 0x74, 0x0A, 0xB8, 0xC8, 0xF9, 0x64, 0x00, 0xE8, 0xAF,
        0xFF, 0xFF, 0xFF, 0xE8, 0xCA, 0xA7, 0xFF, 0xFF, 0xE8, 0xD5, 0x15, 0x00, 0x00, 0xE8, 0x40,
        0x04, 0x00, 0x00, 0xE8, 0xBB, 0x61, 0xFE, 0xFF, 0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xBA, 0xB6,
        0x34, 0x59, 0x00, 0xE8, 0x21, 0x5F, 0x0F, 0x00, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00,
        0x75, 0x07, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0x8B, 0x45, 0xFC, 0xE8, 0xC1, 0x60,
        0x0F, 0x00, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x80,
        0x38, 0x5B, 0x75, 0x1E, 0x8B, 0x7D, 0xFC, 0x29, 0xC9, 0x49, 0x31, 0xC0, 0xF2, 0xAE, 0xF7,
        0xD1, 0x49, 0x8B, 0x45, 0xFC, 0x80, 0x7C, 0x01, 0xFF, 0x5D, 0x75, 0x07, 0xB8, 0x01, 0x00,
        0x00, 0x00, 0xEB, 0x02, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5F, 0x59, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xBA, 0x49,
        0x7B, 0x59, 0x00, 0xE8, 0x89, 0x8F, 0x0A, 0x00, 0x85, 0xC0, 0x74, 0x19, 0x8B, 0x45, 0xFC,
        0xBA, 0x51, 0x7B, 0x59, 0x00, 0xE8, 0x78, 0x8F, 0x0A, 0x00, 0x85, 0xC0, 0x74, 0x08, 0x8B,
        0x45, 0xFC, 0xA3, 0x28, 0xB8, 0x72, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x55, 0x89, 0xE5, 0xB9, 0x00, 0x00, 0x00, 0x40, 0xBB, 0x00, 0x00,
        0xC0, 0x3F, 0xBE, 0x00, 0x00, 0xA0, 0x40, 0xBA, 0x14, 0x10, 0x10, 0x00, 0x89, 0x0D, 0x9C,
        0x1C, 0x82, 0x00, 0x89, 0x1D, 0xA0, 0x1C, 0x82, 0x00, 0x89, 0x35, 0xA4, 0x1C, 0x82, 0x00,
        0x89, 0x15, 0x50, 0x1C, 0x82, 0x00, 0x5D, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x31, 0xD2, 0xB8, 0x59, 0xE0, 0x59, 0x00, 0x66, 0x89, 0x15, 0x38,
        0xE9, 0x5B, 0x00, 0x66, 0x89, 0x15, 0x3A, 0xE9, 0x5B, 0x00, 0xBA, 0x02, 0x00, 0x00, 0x00,
        0xE8, 0xAD, 0xCC, 0xF8, 0xFF, 0xE8, 0x48, 0xFD, 0xFF, 0xFF, 0xA1, 0x50, 0xEB, 0x5B, 0x00,
        0x8B, 0x40, 0x38, 0x66, 0xC7, 0x40, 0x76, 0x02, 0x00, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0xC7, 0x45, 0xFC,
        0x68, 0x00, 0x8B, 0x00, 0x83, 0x7D, 0xF4, 0x01, 0x75, 0x07, 0xC7, 0x45, 0xFC, 0x70, 0x07,
        0x8B, 0x00, 0x8B, 0x55, 0xF8, 0x8D, 0x04, 0xD5, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1,
        0xE0, 0x02, 0x03, 0x45, 0xFC, 0x83, 0xC0, 0x04, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x89, 0x15, 0x3C, 0x43, 0x5C, 0x00, 0x8B, 0x15, 0x30, 0x43, 0x5C, 0x00, 0xA3, 0x38, 0x43,
        0x5C, 0x00, 0x85, 0xD2, 0x74, 0x01, 0xC3, 0x51, 0x52, 0x52, 0x68, 0xE0, 0xE0, 0x54, 0x00,
        0x6A, 0x02, 0x2E, 0xFF, 0x15, 0xF8, 0xF7, 0x58, 0x00, 0xB9, 0x01, 0x00, 0x00, 0x00, 0xA3,
        0x30, 0x43, 0x5C, 0x00, 0x89, 0x0D, 0x34, 0x43, 0x5C, 0x00, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x83, 0xEC, 0x0C, 0x8D, 0x4C, 0x24, 0x08, 0x52, 0x8D, 0x5C, 0x24, 0x08, 0x8D,
        0x54, 0x24, 0x04, 0xE8, 0xD9, 0x84, 0xFF, 0xFF, 0x8B, 0x14, 0x24, 0x85, 0xD2, 0x75, 0x0A,
        0x8B, 0x44, 0x24, 0x08, 0x83, 0xC4, 0x0C, 0x59, 0x5B, 0xC3, 0x89, 0xD0, 0xE8, 0x71, 0x86,
        0xFF, 0xFF, 0x8B, 0x44, 0x24, 0x08, 0x83, 0xC4, 0x0C, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x52, 0x56, 0x8B, 0x15, 0x18, 0x3D, 0x5C, 0x00, 0x8B, 0x1D, 0x1C, 0x3D, 0x5C, 0x00,
        0x85, 0xD2, 0x75, 0x1A, 0x31, 0xF6, 0x31, 0xC0, 0x89, 0x35, 0x18, 0x3D, 0x5C, 0x00, 0xE8,
        0xCE, 0x8F, 0x01, 0x00, 0x89, 0xD8, 0xE8, 0xB7, 0x91, 0x01, 0x00, 0x5E, 0x5A, 0x5B, 0xC3,
        0x51, 0x52, 0x2E, 0xFF, 0x15, 0x14, 0xF5, 0x58, 0x00, 0x59, 0xEB, 0xDA,
    ],
    &[
        0x51, 0x89, 0xD1, 0xC1, 0xE0, 0x02, 0x89, 0xC2, 0xC1, 0xE0, 0x03, 0x29, 0xD0, 0x89, 0xC2,
        0xC1, 0xE0, 0x07, 0x29, 0xD0, 0x05, 0xAC, 0x55, 0x9F, 0x00, 0x81, 0xF9, 0x00, 0x00, 0x08,
        0x00, 0x76, 0x05, 0xB9, 0x00, 0x00, 0x08, 0x00, 0x51, 0x8D, 0x90, 0x64, 0x0D, 0x00, 0x00,
        0x52, 0xFF, 0x90, 0xB0, 0x0D, 0x00, 0x00, 0x83, 0xC4, 0x08, 0x59, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x8B, 0x80,
        0xB4, 0x05, 0x00, 0x00, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x74, 0x19, 0x8B, 0x45,
        0xFC, 0xC7, 0x00, 0x02, 0x00, 0x00, 0x00, 0xA1, 0x5C, 0x3B, 0x85, 0x00, 0x05, 0x80, 0x02,
        0x00, 0x00, 0x8B, 0x55, 0xFC, 0x89, 0x42, 0x08, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x80, 0x3D, 0xC8, 0xEC, 0x5C, 0x00, 0x00, 0x74, 0x0C, 0xA1, 0xA0,
        0xEC, 0x5C, 0x00, 0x31, 0xD2, 0xE8, 0xE7, 0x95, 0x12, 0x00, 0x83, 0x3D, 0xEC, 0x4B, 0x7C,
        0x00, 0x01, 0x75, 0x15, 0x80, 0x3D, 0xC9, 0xEC, 0x5C, 0x00, 0x00, 0x74, 0x0C, 0xA1, 0xA4,
        0xEC, 0x5C, 0x00, 0x31, 0xD2, 0xE8, 0xC9, 0x95, 0x12, 0x00, 0x5D, 0x5A, 0xC3,
    ],
];

/// Direct `call rel32` instructions as `(offset-in-body, target)`.
pub const R612DV_CALLS: [&[(u8, u32)]; 28] = [
    &[(27, 0x473450), (32, 0x472690), (43, 0x471E10)],
    &[(40, 0x46CE10), (45, 0x4D1BC0)],
    &[
        (3, 0x43A600),
        (8, 0x4F7340),
        (13, 0x522300),
        (18, 0x4F7340),
        (23, 0x539CA0),
        (28, 0x4F7340),
        (33, 0x4CE720),
        (38, 0x4F7340),
        (43, 0x528C20),
        (48, 0x4F7340),
    ],
    &[(12, 0x556150)],
    &[(17, 0x41F4C0), (41, 0x41F4C0)],
    &[],
    &[(20, 0x54D438)],
    &[(34, 0x44F530)],
    &[(45, 0x546C10)],
    &[(15, 0x530080), (44, 0x481E40)],
    &[(8, 0x4DE2C0), (46, 0x4DDF90)],
    &[(13, 0x5344E0), (30, 0x5344E0), (47, 0x534470)],
    &[],
    &[(47, 0x429A00)],
    &[(28, 0x4385D0), (41, 0x41C360)],
    &[
        (28, 0x438720),
        (33, 0x432F40),
        (38, 0x439D50),
        (43, 0x438BC0),
        (48, 0x41E940),
    ],
    &[(18, 0x546118), (42, 0x5462D0)],
    &[],
    &[(18, 0x54A970), (35, 0x54A970)],
    &[],
    &[(30, 0x492490), (35, 0x505530)],
    &[],
    &[],
    &[(18, 0x54D790), (42, 0x54D940)],
    &[(29, 0x573950), (36, 0x573B40)],
    &[],
    &[],
    &[(20, 0x54ADF0), (50, 0x54ADF0)],
];

// ---------------------------------------------------------------------------
// Dump-observed globals (7 values in R612DV_DUMPS order).
// ---------------------------------------------------------------------------

pub const R612DV_5AEBF1: [u8; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R612DV_7C3CFC: [u32; 7] = [0x64, 0x64, 0x64, 0x64, 0x64, 0x61, 0x61];
pub const R612DV_5C3AF2: [u8; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R612DV_5C3B06: [u8; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R612DV_5C3B08: [u8; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R612DV_5B05A0: [u32; 7] = [
    0x3DCCCCCD, 0x3DCCCCCD, 0x3DCCCCCD, 0x3DCCCCCD, 0x3DCCCCCD, 0x3DCCCCCD, 0x3DCCCCCD,
];
pub const R612DV_681808: [u8; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R612DV_682108: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DV_72AE00: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DV_7C4BEC: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DV_7C3DE8: [u32; 7] = [0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x1];
pub const R612DV_7C3E14: [u32; 7] = [0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x1];
pub const R612DV_7C3E10: [u32; 7] = [
    0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000,
];
pub const R612DV_9E7FDC: [u32; 7] = [
    0x71291CB0, 0x734E2420, 0x734E2420, 0x734E2420, 0x734E2420, 0x73201A20, 0x73201A20,
];
pub const R612DV_9E7FF0: [u32; 7] = [
    0x712914C0, 0x734E1C20, 0x734E1C20, 0x734E1C20, 0x734E1C20, 0x73201230, 0x73201230,
];
pub const R612DV_9E7FE0: [u32; 7] = [
    0x71291740, 0x734E1EA0, 0x734E1EA0, 0x734E1EA0, 0x734E1EA0, 0x732014B0, 0x732014B0,
];
pub const R612DV_7C4CAC: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DV_7C4CF0: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DV_5CCF3C: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DV_64F9C8: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DV_655A48: [u32; 7] = [0x1234, 0x1234, 0x1234, 0x1234, 0x1234, 0x0, 0x1234];
pub const R612DV_72B828: [u32; 7] = [
    0x7166F6, 0x7166F6, 0x7166F6, 0x7166F6, 0x7166F6, 0x598CA6, 0x7166F6,
];
pub const R612DV_821C9C: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DV_821CA0: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DV_821CA4: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DV_821C50: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DV_5BE938: [u16; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R612DV_5BE93A: [u16; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R612DV_5BEB50: [u32; 7] = [
    0x5BE958, 0x5BE958, 0x5BE958, 0x5BE958, 0x5BE958, 0x5BE958, 0x5BE958,
];
pub const R612DV_8B0068_HEAD0: [u32; 7] = [0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x1];
pub const R612DV_8B0770_HEAD0: [u32; 7] = [0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x1];
pub const R612DV_5C4330: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DV_5C4334: [u32; 7] = [0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x1];
pub const R612DV_5C4338: [u32; 7] = [0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x1];
pub const R612DV_5C433C: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DV_58F7F8_IAT: [u32; 7] = [
    0x7641B790, 0x7641B790, 0x7641B790, 0x7641B790, 0x7641B790, 0x7765B790, 0x7765B790,
];
pub const R612DV_5C3D18: [u32; 7] = [
    0x71220000, 0x73470000, 0x73470000, 0x73470000, 0x73470000, 0x73190000, 0x73190000,
];
pub const R612DV_5C3D1C: [u32; 7] = [0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x1];
pub const R612DV_58F514_IAT: [u32; 7] = [
    0x761A0D80, 0x761A0D80, 0x761A0D80, 0x761A0D80, 0x761A0D80, 0x76730D80, 0x76730D80,
];
pub const R612DV_9F55AC_HEAD0: [u32; 7] = [
    0x32070701, 0x32070701, 0x320C0C01, 0x32070701, 0x32070701, 0x242400, 0x40000001,
];
pub const R612DV_9F635C: [u32; 7] = [
    0x57AFC0, 0x57AFC0, 0x57AB7C, 0x57AFC0, 0x57AFC0, 0x57AFC0, 0x57AFC0,
];
pub const R612DV_853B5C: [u32; 7] = [0x22F, 0x1D2, 0x1D4, 0x29D, 0x2A2, 0x0, 0x1D6];
pub const R612DV_5CECC8: [u8; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R612DV_5CECC9: [u8; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R612DV_5CECA0: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DV_5CECA4: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];

/// `dword_5ABC0C[0..8]`: index table read by sub_4017D0 (same 8 values in 7/7).
pub const R612DV_5ABC0C: [[u32; 8]; 7] = [
    [0, 1, 2, 3, 4, 4, 5, 6],
    [0, 1, 2, 3, 4, 4, 5, 6],
    [0, 1, 2, 3, 4, 4, 5, 6],
    [0, 1, 2, 3, 4, 4, 5, 6],
    [0, 1, 2, 3, 4, 4, 5, 6],
    [0, 1, 2, 3, 4, 4, 5, 6],
    [0, 1, 2, 3, 4, 4, 5, 6],
];

pub const R612DV_5BEB50_OBJ: [u32; 7] = [
    0x6D7644, 0x6D7644, 0x6D7644, 0x6D7644, 0x6D7644, 0x6D7644, 0x6D7644,
];
pub const R612DV_5BEB50_OBJ_WORD76: [u16; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R612DV_853DDC: [u32; 7] = [0x1, 0x1, 0x1, 0x1, 0x1, 0x0, 0x1];

/// `cstr` at 0x00591F7F in all 7 dumps: "spdRA.bin".
pub const R612DV_STR_591F7F: &[u8] = b"spdRA.bin\0";
/// `cstr` at 0x00591F89 in all 7 dumps: "spdFA.bin".
pub const R612DV_STR_591F89: &[u8] = b"spdFA.bin\0";
/// `cstr` at 0x005934B6 in all 7 dumps: "rb".
pub const R612DV_STR_5934B6: &[u8] = b"rb\0";
/// `cstr` at 0x00597B49 in all 7 dumps: "compare".
pub const R612DV_STR_597B49: &[u8] = b"compare\0";
/// `cstr` at 0x00597B51 in all 7 dumps: "compare2".
pub const R612DV_STR_597B51: &[u8] = b"compare2\0";
/// `cstr` at 0x0059E059 in all 7 dumps: "playpan".
pub const R612DV_STR_59E059: &[u8] = b"playpan\0";

/// Decode the `call rel32` target stored at `off` in a dumped body.
pub fn r612dv_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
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

/// `sub_475370` @ 0x00475370 (eax=a1, ebx=a2): 300-byte stack buffer at
/// ebp-0x130; `sub_473450(a1+0x31c, buf)` -> v2; `sub_472690(v2, buf)`;
/// `sub_471e10(buf, a2)`; returns 0.
pub fn r612dv_475370(
    a1: u32,
    a2: u32,
    mut first: impl FnMut(u32, &mut [u8; 300]) -> u32,
    mut second: impl FnMut(u32, &mut [u8; 300]),
    mut third: impl FnMut(&mut [u8; 300], u32),
) -> u32 {
    let mut buf = [0u8; 300];
    let v2 = first(a1.wrapping_add(0x31c), &mut buf);
    second(v2, &mut buf);
    third(&mut buf, a2);
    0
}

/// `sub_511370` @ 0x00511370: computes `a1 == 0` into BOTH eax and edx and
/// passes the pair to `sub_46CE10`, then calls `sub_4D1BC0()`.
pub fn r612dv_511370(a1: u32, mut first: impl FnMut(u32, u32), mut second: impl FnMut()) {
    let z = u32::from(a1 == 0);
    first(z, z);
    second();
}

/// `sub_511540` @ 0x00511540: unwind helper 0x43A600, then
/// 4F7340 -> 522300 -> 4F7340 -> 539CA0 -> 4F7340 -> 4CE720 -> 4F7340 ->
/// 528C20 -> 4F7340.
pub const R612DV_511540_SEQ: [u32; 10] = [
    0x0043_A600,
    0x004F_7340,
    0x0052_2300,
    0x004F_7340,
    0x0053_9CA0,
    0x004F_7340,
    0x004C_E720,
    0x004F_7340,
    0x0052_8C20,
    0x004F_7340,
];

pub fn r612dv_511540(mut call: impl FnMut(u32)) {
    for t in R612DV_511540_SEQ {
        call(t);
    }
}

/// `sub_52A1C0` @ 0x0052A1C0 (eax=a1, edx=a2): `sub_556150()` -> dword[a1+0xd0];
/// dword[a1+0xd4] = 0; returns a2 (the `inc [ebp-4]` touches only the stack copy).
pub fn r612dv_52a1c0(
    a1: u32,
    a2: u32,
    getter: impl FnOnce() -> u32,
    mut write: impl FnMut(u32, u32),
) -> u32 {
    let v = getter();
    write(a1.wrapping_add(0xd0), v);
    write(a1.wrapping_add(0xd4), 0);
    a2
}

/// `sub_42E7E0` @ 0x0042E7E0: toggles byte_5AEBF1.  When it is nonzero:
/// `sub_41F4C0(eax=0, edx=0)`, then flag=0.  When zero:
/// `sub_41F4C0(eax=0, edx=dword_7C3CFC)`, then flag=1.  Returns callee EAX.
pub fn r612dv_42e7e0(
    flag_5aebf1: &mut u8,
    dword_7c3cfc: u32,
    callee: impl FnOnce(u32, u32) -> i32,
) -> i32 {
    if *flag_5aebf1 != 0 {
        let r = callee(0, 0);
        *flag_5aebf1 = 0;
        r
    } else {
        let r = callee(0, dword_7c3cfc);
        *flag_5aebf1 = 1;
        r
    }
}

/// `sub_44EFA0` @ 0x0044EFA0: stores 0.1f (0x3DCCCCCD) at dword_5B05A0; if
/// `byte_5C3B08 & byte_5C3B06 & byte_5C3AF2 != 0` overwrites it with 0.001f
/// (0x3A83126F); returns byte_5C3B08 zero-extended.
pub const R612DV_44EFA0_DEFAULT: u32 = 0x3DCC_CCCD;
pub const R612DV_44EFA0_SMALL: u32 = 0x3A83_126F;

pub fn r612dv_44efa0(
    byte_5c3af2: u8,
    byte_5c3b06: u8,
    byte_5c3b08: u8,
    dword_5b05a0: &mut u32,
) -> u32 {
    *dword_5b05a0 = R612DV_44EFA0_DEFAULT;
    let result = byte_5c3b08 as u32;
    if (byte_5c3b08 & (byte_5c3b06 & byte_5c3af2)) != 0 {
        *dword_5b05a0 = R612DV_44EFA0_SMALL;
    }
    result
}

/// `sub_453950` @ 0x00453950: builds a 0x20-byte SEH frame with
/// `sub_54D438(&frame, 0x5B0800)` (result EDX stored at frame+0x0C), clears
/// frame[0x10], calls the EAX function pointer `a1()`, sets frame[0x10]=0xFF
/// and returns a1's EAX.
pub const R612DV_453950_TABLE: u32 = 0x005B_0800;
pub const R612DV_453950_FRAME_LEN: usize = 0x20;

pub fn r612dv_453950(
    a1: impl FnOnce() -> i32,
    setup: impl FnOnce(&mut [u8; 0x20], u32) -> u32,
) -> (i32, [u8; 0x20]) {
    let mut frame = [0u8; 0x20];
    let edx = setup(&mut frame, R612DV_453950_TABLE);
    frame[0x0c..0x10].copy_from_slice(&edx.to_le_bytes());
    frame[0x10] = 0;
    let r = a1();
    frame[0x10] = 0xff;
    (r, frame)
}

/// `sub_460A10` @ 0x00460A10: when byte_681808 != 0 calls
/// `sub_44F530(eax=0, edx=&byte_681808, ebx=0)` and clears byte_681808;
/// always returns the stack-zeroed result 0.
pub fn r612dv_460a10(flag_681808: &mut u8, callee: impl FnOnce(u32, &mut u8, u32) -> i32) -> i32 {
    if *flag_681808 != 0 {
        callee(0, flag_681808, 0);
        *flag_681808 = 0;
    }
    0
}

/// `sub_463C80` @ 0x00463C80 (eax=a1, ecx=a2): dword_682108=a1;
/// byte[a1+8] |= 8; dword[a1+0x58]=1; `memset(a2, 0, 0x28)` via 0x546C10.
/// Returns `(a1, memset result)`.
pub fn r612dv_463c80(
    a1: u32,
    a2: u32,
    read_byte: impl FnOnce(u32) -> u8,
    mut write_byte: impl FnMut(u32, u8),
    mut write_dword: impl FnMut(u32, u32),
    memset: impl FnOnce(u32, u32, u32) -> u32,
) -> (u32, u32) {
    let v = read_byte(a1.wrapping_add(8)) | 8;
    write_byte(a1.wrapping_add(8), v);
    write_dword(a1.wrapping_add(0x58), 1);
    let ret = memset(a2, 0, 0x28);
    (a1, ret)
}

/// `sub_497440` @ 0x00497440: `dword_72AE00 = sub_530080(a1)`, then
/// `sub_481E40(eax=1, edx=0x72AE00, ecx=1, ebx=0x400, stack=0)`; returns its EAX.
pub const R612DV_497440_SLOT: u32 = 0x0072_AE00;

pub fn r612dv_497440(
    a1: u32,
    slot_72ae00: &mut u32,
    first: impl FnOnce(u32) -> u32,
    second: impl FnOnce(u32, u32, u32, u32, u32) -> i32,
) -> i32 {
    *slot_72ae00 = first(a1);
    second(1, R612DV_497440_SLOT, 1, 0x400, 0)
}

/// `sub_4DE380` @ 0x004DE380: `r = sub_4DE2C0(0)`; if dword_7C4BEC == 1 returns
/// `sub_4DDF90(eax=1, 7C3E10, 7C3E14, 7C3DE8)` (pushed in that reverse order);
/// otherwise returns r.
pub fn r612dv_4de380(
    dword_7c4bec: u32,
    dword_7c3e10: u32,
    dword_7c3e14: u32,
    dword_7c3de8: u32,
    first: impl FnOnce(u32) -> i32,
    second: impl FnOnce(u32, u32, u32, u32) -> i32,
) -> i32 {
    let r = first(0);
    if dword_7c4bec == 1 {
        second(1, dword_7c3e10, dword_7c3e14, dword_7c3de8)
    } else {
        r
    }
}

/// `sub_5345E0` @ 0x005345E0: indirect-slot sequence
/// `[0x9E7FDC](2); 0x5344E0(); [0x9E7FF0](); [0x9E7FE0]();
///  0x5344E0(); [0x9E7FF0](); [0x9E7FE0](); 0x534470()`.
/// `call(target, arg)` models both direct and indirect calls; arg is 2 only
/// for the first (pushed) call.
pub const R612DV_5345E0_SEQ: [(u32, u32); 8] = [
    (0x009E_7FDC, 2),
    (0x0053_44E0, 0),
    (0x009E_7FF0, 0),
    (0x009E_7FE0, 0),
    (0x0053_44E0, 0),
    (0x009E_7FF0, 0),
    (0x009E_7FE0, 0),
    (0x0053_4470, 0),
];

pub fn r612dv_5345e0(mut call: impl FnMut(u32, u32) -> i32) -> i32 {
    let mut r = 0;
    for &(target, arg) in &R612DV_5345E0_SEQ {
        r = call(target, arg);
    }
    r
}

/// `sub_56DEC0` @ 0x0056DEC0 (eax=result, edx=a2, ecx=a3, ebx=a4): zeroes
/// result[0..4]; result[6] = dword[a3+0x18]; result[5] = a4;
/// result[4] = a2 if nonzero else nullsub_7 (0x0056DDA0).
pub const R612DV_56DEC0_NULLSUB: u32 = 0x0056_DDA0;

pub fn r612dv_56dec0(result: &mut [u32; 7], a2: u32, a3_field_18: u32, a4: u32) {
    result[0] = 0;
    result[1] = 0;
    result[2] = 0;
    result[3] = 0;
    result[6] = a3_field_18;
    result[5] = a4;
    result[4] = if a2 != 0 { a2 } else { R612DV_56DEC0_NULLSUB };
}

/// `sub_4017D0` @ 0x004017D0 (eax=a1, edx=a2, ecx=ecx):
/// `ebx = dword_7C4CAC - dword[a2+0x2b0]`;
/// `edx = dword_5ABC0C[dword[a1+0x6d0]]`; calls `sub_429A00` with
/// eax=a1, edx=table entry, ecx unchanged, ebx=delta.
pub const R612DV_4017D0_TABLE: u32 = 0x005A_BC0C;

pub fn r612dv_4017d0(
    a1: u32,
    ecx: u32,
    dword_7c4cac: u32,
    idx_6d0: u32,
    field_2b0: u32,
    table: &[u32],
    callee: impl FnOnce(u32, u32, u32, u32) -> i32,
) -> i32 {
    let delta = dword_7c4cac.wrapping_sub(field_2b0);
    callee(a1, table[idx_6d0 as usize], ecx, delta)
}

/// `sub_41C4C0` @ 0x0041C4C0: `name = dword_7C4CF0 != 0 ? 0x591F7F
/// ("spdRA.bin") : 0x591F89 ("spdFA.bin")`; `v = sub_4385D0(name)`;
/// `sub_41C360(v, ecx=0)`; `dword_5CCF3C = ecx` (=0).  Returns
/// `(sub_41C360 result, dword_5CCF3C)`.
pub const R612DV_41C4C0_NAME_RA: u32 = 0x0059_1F7F;
pub const R612DV_41C4C0_NAME_FA: u32 = 0x0059_1F89;

pub fn r612dv_41c4c0(
    dword_7c4cf0: u32,
    first: impl FnOnce(u32) -> i32,
    second: impl FnOnce(i32, u32) -> i32,
) -> (i32, u32) {
    let name = if dword_7c4cf0 != 0 {
        R612DV_41C4C0_NAME_RA
    } else {
        R612DV_41C4C0_NAME_FA
    };
    let v = first(name);
    let r = second(v, 0);
    (r, 0)
}

/// `sub_438750` @ 0x00438750: dword_655A48=0; if dword_64F9C8 != 0 calls
/// `sub_438720(&dword_64F9C8, old)`; then `sub_432F40(old)` (old kept in ECX),
/// `sub_439D50()`, `sub_438BC0()`, returns `sub_41E940()`.
pub fn r612dv_438750(
    slot_64f9c8: &mut u32,
    dword_655a48: &mut u32,
    remove: impl FnOnce(&mut u32, u32),
    f_432f40: impl FnOnce(u32),
    f_439d50: impl FnOnce(),
    f_438bc0: impl FnOnce(),
    f_41e940: impl FnOnce() -> i32,
) -> i32 {
    *dword_655a48 = 0;
    let old = *slot_64f9c8;
    if old != 0 {
        remove(slot_64f9c8, old);
    }
    f_432f40(old);
    f_439d50();
    f_438bc0();
    f_41e940()
}

/// `sub_4501E0` @ 0x004501E0 (eax=a1, ecx=a2): `h = fopen(a1, "rb", a2)`
/// via 0x546118; if h == 0 return 0; `fclose(h)` via 0x5462D0; return 1.
pub const R612DV_4501E0_MODE: u32 = 0x0059_34B6;

pub fn r612dv_4501e0(
    a1: u32,
    a2: u32,
    fopen: impl FnOnce(u32, u32, u32) -> u32,
    fclose: impl FnOnce(u32) -> i32,
) -> i32 {
    let h = fopen(a1, R612DV_4501E0_MODE, a2);
    if h == 0 {
        return 0;
    }
    fclose(h);
    1
}

/// `sub_48E720` @ 0x0048E720: returns 1 iff `s[0] == '['` and
/// `s[strlen(s) - 1] == ']'`.  `s` includes its trailing NUL.  (For an empty
/// string the original reads one byte before `s`; that case returns 0 here.)
pub fn r612dv_48e720(s: &[u8]) -> u32 {
    let n = s.iter().position(|&b| b == 0).unwrap_or(s.len());
    if s.first() != Some(&b'[') || n == 0 {
        return 0;
    }
    u32::from(s[n - 1] == b']')
}

/// `sub_4A19D0` @ 0x004A19D0: compares a1 against "compare" (0x597B49) and
/// then "compare2" (0x597B51) via 0x54A970; only when both differ sets
/// dword_72B828 = a1 and returns a1.  Returns `(eax, slot_written)`.
pub const R612DV_4A19D0_CMP0: u32 = 0x0059_7B49;
pub const R612DV_4A19D0_CMP1: u32 = 0x0059_7B51;

pub fn r612dv_4a19d0(a1: u32, mut strcmp: impl FnMut(u32, u32) -> i32) -> (i32, bool) {
    let r1 = strcmp(a1, R612DV_4A19D0_CMP0);
    if r1 != 0 {
        let r2 = strcmp(a1, R612DV_4A19D0_CMP1);
        if r2 != 0 {
            return (a1 as i32, true);
        }
        return (r2, false);
    }
    (r1, false)
}

/// `sub_4EF040` @ 0x004EF040: writes 2.0f (0x40000000) at 0x821C9C,
/// 1.5f (0x3FC00000) at 0x821CA0, 5.0f (0x40A00000) at 0x821CA4 and
/// 0x00101014 at 0x821C50.
pub const R612DV_4EF040_WRITES: [(u32, u32); 4] = [
    (0x0082_1C9C, 0x4000_0000),
    (0x0082_1CA0, 0x3FC0_0000),
    (0x0082_1CA4, 0x40A0_0000),
    (0x0082_1C50, 0x0010_1014),
];

pub fn r612dv_4ef040(mut write: impl FnMut(u32, u32)) {
    for &(addr, val) in &R612DV_4EF040_WRITES {
        write(addr, val);
    }
}

/// `sub_5057C0` @ 0x005057C0: zeroes word_5BE938/5BE93A; calls
/// `sub_492490(eax=0x59E059 "playpan", edx=2, ecx=this)` -> (v1, v2);
/// `sub_505530(v1, v2)`; `obj = dword[[0x5BEB50]+0x38]`; word[obj+0x76] = 2;
/// returns obj.
pub const R612DV_5057C0_NAME: u32 = 0x0059_E059;

pub fn r612dv_5057c0(
    this: u32,
    mut write_u16: impl FnMut(u32, u16),
    first: impl FnOnce(u32, u32, u32) -> (i32, u32),
    second: impl FnOnce(i32, u32),
    mut read_u32: impl FnMut(u32) -> u32,
) -> u32 {
    write_u16(0x005B_E938, 0);
    write_u16(0x005B_E93A, 0);
    let (v1, v2) = first(R612DV_5057C0_NAME, 2, this);
    second(v1, v2);
    let root = read_u32(0x005B_EB50);
    let obj = read_u32(root.wrapping_add(0x38));
    write_u16(obj.wrapping_add(0x76), 2);
    obj
}

/// `sub_53D530` @ 0x0053D530 (eax=a1, edx=a2): base = 0x8B0770 when a1 == 1,
/// else 0x8B0068; returns `base + 36*a2 + 4`.
pub const R612DV_53D530_BASE_DEFAULT: u32 = 0x008B_0068;
pub const R612DV_53D530_BASE_ONE: u32 = 0x008B_0770;

pub fn r612dv_53d530(a1: u32, a2: u32) -> u32 {
    let base = if a1 == 1 {
        R612DV_53D530_BASE_ONE
    } else {
        R612DV_53D530_BASE_DEFAULT
    };
    base.wrapping_add(36u32.wrapping_mul(a2)).wrapping_add(4)
}

/// `sub_54F340` @ 0x0054F340: dword_5C433C = edx; dword_5C4338 = eax; if
/// dword_5C4330 (dwThreadId) == 0 calls
/// `SetWindowsHookExA(2, 0x54E0E0, 0, 0)` via [0x58F7F8], stores the handle in
/// dword_5C4330 and sets dword_5C4334 = 1; otherwise returns the incoming eax.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R612DV54F340State {
    pub dword_5c433c: u32,
    pub dword_5c4338: u32,
    pub dword_5c4330: u32,
    pub dword_5c4334: u32,
}

pub const R612DV_54F340_HOOK_TYPE: u32 = 2;
pub const R612DV_54F340_HOOK_PROC: u32 = 0x0054_E0E0;
pub const R612DV_54F340_IAT_SLOT: u32 = 0x0058_F7F8;

pub fn r612dv_54f340(
    state: &mut R612DV54F340State,
    a1: u32,
    a2: u32,
    set_hook: impl FnOnce(u32, u32, u32, u32) -> u32,
) -> u32 {
    state.dword_5c433c = a2;
    state.dword_5c4338 = a1;
    if state.dword_5c4330 != 0 {
        return a1;
    }
    let h = set_hook(R612DV_54F340_HOOK_TYPE, R612DV_54F340_HOOK_PROC, 0, 0);
    state.dword_5c4330 = h;
    state.dword_5c4334 = 1;
    h
}

/// `sub_5552A0` @ 0x0055552A0 (eax=a1, edx=a2, ecx=a3): locals
/// `[v5, v6, v7[0], v7[1], v7[2]]`; v7[1] = a3; `sub_54D790(a1, &v5, &v7,
/// &v6, a2)`; if v5 != 0 calls `sub_54D940(v5)`; returns v7[0].
pub fn r612dv_5552a0(
    a1: u32,
    a2: u32,
    a3: u32,
    lookup: impl FnOnce(u32, u32, &mut [u32; 5]),
    alloc: impl FnOnce(u32) -> u32,
) -> u32 {
    let mut locals = [0u32; 5];
    locals[3] = a3;
    lookup(a1, a2, &mut locals);
    if locals[0] != 0 {
        alloc(locals[0]);
    }
    locals[2]
}

/// `sub_55A960` @ 0x0055A960: if dword_5C3D18 != 0 calls FreeLibrary via
/// [0x58F514]; dword_5C3D18 = 0; `sub_573950()`; returns
/// `sub_573B40(dword_5C3D1C)`.
pub const R612DV_55A960_IAT_SLOT: u32 = 0x0058_F514;

pub fn r612dv_55a960(
    slot_5c3d18: &mut u32,
    dword_5c3d1c: u32,
    free_library: impl FnOnce(u32),
    f_573950: impl FnOnce(),
    f_573b40: impl FnOnce(u32) -> i32,
) -> i32 {
    if *slot_5c3d18 != 0 {
        free_library(*slot_5c3d18);
    }
    *slot_5c3d18 = 0;
    f_573950();
    f_573b40(dword_5c3d1c)
}

/// `sub_57C9B0` @ 0x0057C9B0 (eax=a1, edx=a2): record = 0x9F55AC + 3556*a1;
/// arg2 = min(a2, 0x80000); calls `[record+0xDB0](record+0xD64, arg2)`.
pub const R612DV_57C9B0_TABLE: u32 = 0x009F_55AC;
pub const R612DV_57C9B0_STRIDE: u32 = 3556;
pub const R612DV_57C9B0_CAP: u32 = 0x0008_0000;

pub fn r612dv_57c9b0(a1: u32, a2: u32, callee: impl FnOnce(u32, u32) -> i32) -> i32 {
    let record = R612DV_57C9B0_TABLE.wrapping_add(R612DV_57C9B0_STRIDE.wrapping_mul(a1));
    let capped = if a2 > R612DV_57C9B0_CAP {
        R612DV_57C9B0_CAP
    } else {
        a2
    };
    callee(record.wrapping_add(0xd64), capped)
}

/// `sub_4103E0` @ 0x004103E0 (eax=a1): p = dword[a1+0x5B4]; if p == 0 returns
/// 0; else dword[p] = 2; dword[p+8] = dword_853B5C + 0x280; returns that.
pub fn r612dv_4103e0(field_5b4: u32, dword_853b5c: u32, mut write: impl FnMut(u32, u32)) -> u32 {
    if field_5b4 == 0 {
        return 0;
    }
    write(field_5b4, 2);
    let v = dword_853b5c.wrapping_add(0x280);
    write(field_5b4.wrapping_add(8), v);
    v
}

/// `sub_4217F0` @ 0x004217F0: if byte_5CECC8 != 0 calls
/// `sub_54ADF0(dword_5CECA0, 0)`; if dword_7C4BEC == 1 && byte_5CECC9 != 0 calls
/// `sub_54ADF0(dword_5CECA4, 0)`.  Returns the last EAX (None if never called).
pub fn r612dv_4217f0(
    byte_5cecc8: u8,
    dword_5ceca0: u32,
    dword_7c4bec: u32,
    byte_5cecc9: u8,
    dword_5ceca4: u32,
    mut callee: impl FnMut(u32, u32) -> i32,
) -> Option<i32> {
    let mut result = None;
    if byte_5cecc8 != 0 {
        result = Some(callee(dword_5ceca0, 0));
    }
    if dword_7c4bec == 1 && byte_5cecc9 != 0 {
        result = Some(callee(dword_5ceca4, 0));
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[test]
    fn r612dv_code_bytes_and_call_targets_match_dump() {
        assert_eq!(R612DV_EAS.len(), 28);
        assert_eq!(R612DV_SIZES.len(), 28);
        assert_eq!(R612DV_CODE.len(), 28);
        assert_eq!(R612DV_CALLS.len(), 28);
        assert_eq!(R612DV_EAS[0], 0x0047_5370);
        assert_eq!(R612DV_SIZES[0], 55);
        assert_eq!(R612DV_EAS[27], 0x0042_17F0);
        assert_eq!(R612DV_SIZES[27], 58);
        let mut calls = 0usize;
        for i in 0..28 {
            assert_eq!(
                R612DV_CODE[i].len(),
                R612DV_SIZES[i] as usize,
                "EA {:#x}",
                R612DV_EAS[i]
            );
            for &(off, target) in R612DV_CALLS[i] {
                assert_eq!(
                    r612dv_call_target(R612DV_CODE[i], R612DV_EAS[i], off as usize),
                    Some(target),
                    "EA {:#x} call at +{}",
                    R612DV_EAS[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 48);
        // Indirect call encodings checked at their exact dumped offsets.
        assert_eq!(&R612DV_CODE[6][33..36], &[0xFF, 0x55, 0xFC]);
        assert_eq!(
            &R612DV_CODE[11][7..13],
            &[0xFF, 0x15, 0xDC, 0x7F, 0x9E, 0x00]
        );
        assert_eq!(
            &R612DV_CODE[11][18..24],
            &[0xFF, 0x15, 0xF0, 0x7F, 0x9E, 0x00]
        );
        assert_eq!(
            &R612DV_CODE[11][24..30],
            &[0xFF, 0x15, 0xE0, 0x7F, 0x9E, 0x00]
        );
        assert_eq!(
            &R612DV_CODE[22][32..39],
            &[0x2E, 0xFF, 0x15, 0xF8, 0xF7, 0x58, 0x00]
        );
        assert_eq!(
            &R612DV_CODE[24][47..54],
            &[0x2E, 0xFF, 0x15, 0x14, 0xF5, 0x58, 0x00]
        );
        assert_eq!(
            &R612DV_CODE[25][46..52],
            &[0xFF, 0x90, 0xB0, 0x0D, 0x00, 0x00]
        );
    }

    #[test]
    fn r612dv_475370_builds_stack_buffer_and_calls_three_helpers() {
        assert_eq!(
            R612DV_CALLS[0],
            &[(27, 0x0047_3450), (32, 0x0047_2690), (43, 0x0047_1E10)]
        );
        let log = RefCell::new(Vec::new());
        let ret = r612dv_475370(
            0x0020_0000,
            0x0000_00AB,
            |a, buf| {
                log.borrow_mut().push(("first", a, buf.len() as u32));
                assert_eq!(a, 0x0020_0000 + 0x31c);
                0x5555
            },
            |v, buf| log.borrow_mut().push(("second", v, buf.len() as u32)),
            |buf, a2| log.borrow_mut().push(("third", buf.len() as u32, a2)),
        );
        assert_eq!(ret, 0);
        assert_eq!(
            *log.borrow(),
            vec![
                ("first", 0x0020_0000 + 0x31c, 300),
                ("second", 0x5555, 300),
                ("third", 300, 0xAB)
            ]
        );
    }

    #[test]
    fn r612dv_511370_passes_zero_test_to_46ce10_then_calls_4d1bc0() {
        assert_eq!(R612DV_CALLS[1], &[(40, 0x0046_CE10), (45, 0x004D_1BC0)]);
        for a1 in [0u32, 1, 0x8000_0000, 0xFFFF_FFFF] {
            let seen = Cell::new((9u32, 9u32));
            let hits = Cell::new(0u32);
            r612dv_511370(
                a1,
                |eax, edx| seen.set((eax, edx)),
                || hits.set(hits.get() + 1),
            );
            let z = u32::from(a1 == 0);
            assert_eq!(seen.get(), (z, z), "a1={a1:#x}");
            assert_eq!(hits.get(), 1);
        }
    }

    #[test]
    fn r612dv_511540_runs_alternating_4f7340_sequence() {
        let seen = RefCell::new(Vec::new());
        r612dv_511540(|t| seen.borrow_mut().push(t));
        let expected: Vec<u32> = R612DV_CALLS[2].iter().map(|&(_, t)| t).collect();
        assert_eq!(*seen.borrow(), expected);
        assert_eq!(expected.len(), 10);
        assert_eq!(expected.as_slice(), &R612DV_511540_SEQ);
        assert_eq!(
            expected,
            vec![
                0x0043_A600,
                0x004F_7340,
                0x0052_2300,
                0x004F_7340,
                0x0053_9CA0,
                0x004F_7340,
                0x004C_E720,
                0x004F_7340,
                0x0052_8C20,
                0x004F_7340
            ]
        );
    }

    #[test]
    fn r612dv_52a1c0_stores_getter_result_at_d0_and_zero_at_d4_returns_a2() {
        assert_eq!(R612DV_CALLS[3], &[(12, 0x0055_6150)]);
        let a1 = 0x0020_0000u32;
        let mut writes = Vec::new();
        let called = Cell::new(false);
        let ret = r612dv_52a1c0(
            a1,
            0xDEAD_BEEF,
            || {
                called.set(true);
                0x1234_5678
            },
            |addr, v| writes.push((addr, v)),
        );
        assert!(called.get());
        assert_eq!(writes, vec![(a1 + 0xd0, 0x1234_5678), (a1 + 0xd4, 0)]);
        assert_eq!(ret, 0xDEAD_BEEF);
    }

    #[test]
    fn r612dv_42e7e0_toggles_flag_and_passes_7c3cfc_when_cleared() {
        assert_eq!(R612DV_CALLS[4], &[(17, 0x0041_F4C0), (41, 0x0041_F4C0)]);
        assert_eq!(R612DV_5AEBF1, [1u8; 7]);
        assert_eq!(R612DV_7C3CFC, [0x64, 0x64, 0x64, 0x64, 0x64, 0x61, 0x61]);
        let mut flag = 1u8;
        let args = Cell::new((9u32, 9u32));
        let ret = r612dv_42e7e0(&mut flag, 0x64, |eax, edx| {
            args.set((eax, edx));
            0x77
        });
        assert_eq!((flag, args.get(), ret), (0, (0, 0), 0x77));
        let mut flag = 0u8;
        let ret = r612dv_42e7e0(&mut flag, 0x64, |eax, edx| {
            args.set((eax, edx));
            0x88
        });
        assert_eq!((flag, args.get(), ret), (1, (0, 0x64), 0x88));
    }

    #[test]
    fn r612dv_44efa0_selects_0_1_or_0_001_from_three_bytes() {
        assert_eq!(R612DV_5B05A0, [0x3DCC_CCCD; 7]);
        for i in 0..7 {
            let mut v = 0u32;
            let ret = r612dv_44efa0(R612DV_5C3AF2[i], R612DV_5C3B06[i], R612DV_5C3B08[i], &mut v);
            assert_eq!((ret, v), (0, 0x3DCC_CCCD), "dump {i}");
        }
        let mut v = 0u32;
        assert_eq!(r612dv_44efa0(0x01, 0x02, 0x04, &mut v), 4);
        assert_eq!(v, 0x3DCC_CCCD);
        assert_eq!(r612dv_44efa0(0x04, 0x04, 0x04, &mut v), 4);
        assert_eq!(v, 0x3A83_126F);
        assert_eq!(r612dv_44efa0(0xFF, 0xFF, 0x00, &mut v), 0);
        assert_eq!(v, 0x3DCC_CCCD);
    }

    #[test]
    fn r612dv_453950_installs_seh_frame_calls_a1_and_marks_frame() {
        assert_eq!(R612DV_CALLS[6], &[(20, 0x0054_D438)]);
        assert_eq!(R612DV_453950_TABLE, 0x005B_0800);
        assert_eq!(R612DV_453950_FRAME_LEN, 0x20);
        let seen = Cell::new((0u32, 0u32));
        let (ret, frame) = r612dv_453950(
            || 0x1234_5678,
            |f, edx| {
                seen.set((f.len() as u32, edx));
                0xAABB_CCDD
            },
        );
        assert_eq!(seen.get(), (0x20, 0x005B_0800));
        assert_eq!(ret, 0x1234_5678);
        assert_eq!(frame[0x10], 0xFF);
        assert_eq!(
            u32::from_le_bytes(frame[0x0c..0x10].try_into().unwrap()),
            0xAABB_CCDD
        );
    }

    #[test]
    fn r612dv_460a10_clears_flag_and_calls_44f530_with_flag_pointer() {
        assert_eq!(R612DV_CALLS[7], &[(34, 0x0044_F530)]);
        assert_eq!(R612DV_681808, [0u8; 7]);
        let mut flag = 0u8;
        let hits = Cell::new(0u32);
        assert_eq!(
            r612dv_460a10(&mut flag, |_, _, _| {
                hits.set(hits.get() + 1);
                1
            }),
            0
        );
        assert_eq!((flag, hits.get()), (0, 0));
        let mut flag = 1u8;
        let seen = Cell::new((9u32, 9u32));
        let ret = r612dv_460a10(&mut flag, |eax, f, ebx| {
            seen.set((eax, *f as u32));
            assert_eq!(ebx, 0);
            *f = 0x7F;
            0x55
        });
        assert_eq!(ret, 0);
        assert_eq!(flag, 0);
        assert_eq!(seen.get(), (0, 1));
    }

    #[test]
    fn r612dv_463c80_sets_global_or8_and_field_58_then_memsets() {
        assert_eq!(R612DV_CALLS[8], &[(45, 0x0054_6C10)]);
        let a1 = 0x0020_0000u32;
        let a2 = 0x0030_0000u32;
        let mut byte_writes = Vec::new();
        let mut dword_writes = Vec::new();
        let memset_seen = Cell::new((0u32, 0u32, 0u32));
        let (glob, ret) = r612dv_463c80(
            a1,
            a2,
            |addr| {
                assert_eq!(addr, a1 + 8);
                0x03
            },
            |addr, v| byte_writes.push((addr, v)),
            |addr, v| dword_writes.push((addr, v)),
            |dst, val, n| {
                memset_seen.set((dst, val, n));
                dst
            },
        );
        assert_eq!(glob, a1);
        assert_eq!(byte_writes, vec![(a1 + 8, 0x0B)]);
        assert_eq!(dword_writes, vec![(a1 + 0x58, 1)]);
        assert_eq!(memset_seen.get(), (a2, 0, 0x28));
        assert_eq!(ret, a2);
    }

    #[test]
    fn r612dv_497440_stores_530080_result_at_72ae00_then_calls_481e40() {
        assert_eq!(R612DV_CALLS[9], &[(15, 0x0053_0080), (44, 0x0048_1E40)]);
        assert_eq!(R612DV_72AE00, [0u32; 7]);
        let mut slot = 0u32;
        let seen = Cell::new((0u32, 0u32, 0u32, 0u32, 0u32));
        let ret = r612dv_497440(
            0x1234,
            &mut slot,
            |a| {
                assert_eq!(a, 0x1234);
                0x5678
            },
            |eax, edx, ecx, ebx, stk| {
                seen.set((eax, edx, ecx, ebx, stk));
                0x42
            },
        );
        assert_eq!(slot, 0x5678);
        assert_eq!(seen.get(), (1, 0x0072_AE00, 1, 0x400, 0));
        assert_eq!(ret, 0x42);
    }

    #[test]
    fn r612dv_4de380_calls_4ddf90_only_when_7c4bec_is_one() {
        assert_eq!(R612DV_CALLS[10], &[(8, 0x004D_E2C0), (46, 0x004D_DF90)]);
        assert_eq!(R612DV_7C4BEC, [0u32; 7]);
        assert_eq!(R612DV_7C3E10, [0x3F80_0000u32; 7]);
        assert_eq!(R612DV_7C3E14, [1u32; 7]);
        assert_eq!(R612DV_7C3DE8, [1u32; 7]);
        for i in 0..7 {
            let hits = Cell::new(0u32);
            let ret = r612dv_4de380(
                R612DV_7C4BEC[i],
                R612DV_7C3E10[i],
                R612DV_7C3E14[i],
                R612DV_7C3DE8[i],
                |eax| {
                    assert_eq!(eax, 0);
                    0x99
                },
                |_, _, _, _| {
                    hits.set(hits.get() + 1);
                    0
                },
            );
            assert_eq!((ret, hits.get()), (0x99, 0), "dump {i}");
        }
        let seen = Cell::new((0u32, 0u32, 0u32, 0u32));
        let ret = r612dv_4de380(
            1,
            0x3F80_0000,
            1,
            1,
            |_| 0x99,
            |eax, a, b, c| {
                seen.set((eax, a, b, c));
                0x77
            },
        );
        assert_eq!(seen.get(), (1, 0x3F80_0000, 1, 1));
        assert_eq!(ret, 0x77);
    }

    #[test]
    fn r612dv_5345e0_runs_display_list_init_sequence() {
        assert_eq!(
            R612DV_CALLS[11],
            &[(13, 0x0053_44E0), (30, 0x0053_44E0), (47, 0x0053_4470)]
        );
        assert_eq!(R612DV_5345E0_SEQ.len(), 8);
        for i in 0..7 {
            assert!(R612DV_9E7FDC[i] > 0x7000_0000, "dump {i}");
            assert!(R612DV_9E7FF0[i] > 0x7000_0000, "dump {i}");
            assert!(R612DV_9E7FE0[i] > 0x7000_0000, "dump {i}");
        }
        let seen = RefCell::new(Vec::new());
        let ret = r612dv_5345e0(|t, arg| {
            seen.borrow_mut().push((t, arg));
            seen.borrow().len() as i32
        });
        assert_eq!(*seen.borrow(), R612DV_5345E0_SEQ.to_vec());
        assert_eq!(ret, 8);
        assert_eq!(seen.borrow()[0], (0x009E_7FDC, 2));
        assert_eq!(seen.borrow()[2], (0x009E_7FF0, 0));
        assert_eq!(seen.borrow()[3], (0x009E_7FE0, 0));
    }

    #[test]
    fn r612dv_56dec0_zeroes_four_dwords_and_fills_nullsub_pointer() {
        assert_eq!(R612DV_56DEC0_NULLSUB, 0x0056_DDA0);
        assert_eq!(&R612DV_CODE[12][44..49], &[0xBA, 0xA0, 0xDD, 0x56, 0x00]);
        let mut r = [0xAAAA_AAAAu32; 7];
        r612dv_56dec0(&mut r, 0x1111, 0x2222, 0x3333);
        assert_eq!(r, [0, 0, 0, 0, 0x1111, 0x3333, 0x2222]);
        let mut r = [0xAAAA_AAAAu32; 7];
        r612dv_56dec0(&mut r, 0, 0x2222, 0x3333);
        assert_eq!(r, [0, 0, 0, 0, 0x0056_DDA0, 0x3333, 0x2222]);
    }

    #[test]
    fn r612dv_4017d0_passes_table_entry_ecx_and_ebx_delta_to_429a00() {
        assert_eq!(R612DV_CALLS[13], &[(47, 0x0042_9A00)]);
        assert_eq!(R612DV_7C4CAC, [0u32; 7]);
        for i in 0..7 {
            assert_eq!(R612DV_5ABC0C[i], [0, 1, 2, 3, 4, 4, 5, 6]);
        }
        let seen = Cell::new((0u32, 0u32, 0u32, 0u32));
        let ret = r612dv_4017d0(
            0x1000,
            0xEC,
            0x5000,
            6,
            0x100,
            &R612DV_5ABC0C[0],
            |eax, edx, ecx, ebx| {
                seen.set((eax, edx, ecx, ebx));
                0x42
            },
        );
        assert_eq!(seen.get(), (0x1000, 5, 0xEC, 0x4F00));
        assert_eq!(ret, 0x42);
    }

    #[test]
    fn r612dv_41c4c0_selects_spdra_or_spdfa_by_7c4cf0() {
        assert_eq!(R612DV_41C4C0_NAME_RA, 0x0059_1F7F);
        assert_eq!(R612DV_41C4C0_NAME_FA, 0x0059_1F89);
        assert_eq!(R612DV_STR_591F7F, b"spdRA.bin\0");
        assert_eq!(R612DV_STR_591F89, b"spdFA.bin\0");
        assert_eq!(R612DV_7C4CF0, [0u32; 7]);
        assert_eq!(R612DV_5CCF3C, [0u32; 7]);
        let seen = Cell::new(0u32);
        let (ret, cleared) = r612dv_41c4c0(
            0,
            |name| {
                seen.set(name);
                0x1234
            },
            |v, ecx| {
                assert_eq!(v, 0x1234);
                assert_eq!(ecx, 0);
                0x77
            },
        );
        assert_eq!(seen.get(), R612DV_41C4C0_NAME_FA);
        assert_eq!((ret, cleared), (0x77, 0));
        let seen = Cell::new(0u32);
        let (_, _) = r612dv_41c4c0(
            1,
            |name| {
                seen.set(name);
                1
            },
            |_, _| 0,
        );
        assert_eq!(seen.get(), R612DV_41C4C0_NAME_RA);
    }

    #[test]
    fn r612dv_438750_clears_655a48_removes_nonzero_slot_and_calls_chain() {
        assert_eq!(
            R612DV_CALLS[15],
            &[
                (28, 0x0043_8720),
                (33, 0x0043_2F40),
                (38, 0x0043_9D50),
                (43, 0x0043_8BC0),
                (48, 0x0041_E940)
            ]
        );
        assert_eq!(R612DV_64F9C8, [0u32; 7]);
        assert_eq!(
            R612DV_655A48,
            [0x1234, 0x1234, 0x1234, 0x1234, 0x1234, 0, 0x1234]
        );
        let mut slot = 0u32;
        let mut g = 0xFFFFu32;
        let log = RefCell::new(Vec::new());
        let ret = r612dv_438750(
            &mut slot,
            &mut g,
            |s, old| {
                assert_eq!((*s, old), (0, 0));
                log.borrow_mut().push("remove");
            },
            |old| {
                assert_eq!(old, 0);
                log.borrow_mut().push("432f40");
            },
            || log.borrow_mut().push("439d50"),
            || log.borrow_mut().push("438bc0"),
            || {
                log.borrow_mut().push("41e940");
                0x77
            },
        );
        assert_eq!(g, 0);
        assert_eq!(*log.borrow(), vec!["432f40", "439d50", "438bc0", "41e940"]);
        assert_eq!(ret, 0x77);
        let mut slot = 0x1234u32;
        let mut g = 1u32;
        let removed = Cell::new((0u32, 0u32));
        let ret = r612dv_438750(
            &mut slot,
            &mut g,
            |s, old| {
                removed.set((*s, old));
                *s = 0;
            },
            |_| {},
            || {},
            || {},
            || 0,
        );
        assert_eq!(removed.get(), (0x1234, 0x1234));
        assert_eq!((slot, g, ret), (0, 0, 0));
    }

    #[test]
    fn r612dv_4501e0_opens_rb_and_closes_on_success() {
        assert_eq!(R612DV_CALLS[16], &[(18, 0x0054_6118), (42, 0x0054_62D0)]);
        assert_eq!(R612DV_STR_5934B6, b"rb\0");
        let seen = Cell::new((0u32, 0u32, 0u32));
        let closed = Cell::new(0u32);
        let ret = r612dv_4501e0(
            0x1111,
            0x2222,
            |eax, edx, ecx| {
                seen.set((eax, edx, ecx));
                0x3333
            },
            |h| {
                closed.set(h);
                0
            },
        );
        assert_eq!(seen.get(), (0x1111, R612DV_4501E0_MODE, 0x2222));
        assert_eq!(closed.get(), 0x3333);
        assert_eq!(ret, 1);
        let closed = Cell::new(0u32);
        let ret = r612dv_4501e0(
            0x1111,
            0x2222,
            |_, _, _| 0,
            |h| {
                closed.set(h);
                0
            },
        );
        assert_eq!((ret, closed.get()), (0, 0));
    }

    #[test]
    fn r612dv_48e720_requires_bracket_pair() {
        assert_eq!(&R612DV_CODE[17][14..17], &[0x80, 0x38, 0x5B]);
        assert_eq!(&R612DV_CODE[17][35..40], &[0x80, 0x7C, 0x01, 0xFF, 0x5D]);
        assert_eq!(r612dv_48e720(b"[abc]\0"), 1);
        assert_eq!(r612dv_48e720(b"[]\0"), 1);
        assert_eq!(r612dv_48e720(b"abc]\0"), 0);
        assert_eq!(r612dv_48e720(b"[abc\0"), 0);
        assert_eq!(r612dv_48e720(b"[abc]x\0"), 0);
        assert_eq!(r612dv_48e720(b"[\0"), 0);
        assert_eq!(r612dv_48e720(b"\0"), 0);
        assert_eq!(r612dv_48e720(b"x\0"), 0);
    }

    #[test]
    fn r612dv_4a19d0_compares_two_names_before_storing_72b828() {
        assert_eq!(R612DV_CALLS[18], &[(18, 0x0054_A970), (35, 0x0054_A970)]);
        assert_eq!(R612DV_4A19D0_CMP0, 0x0059_7B49);
        assert_eq!(R612DV_4A19D0_CMP1, 0x0059_7B51);
        assert_eq!(R612DV_STR_597B49, b"compare\0");
        assert_eq!(R612DV_STR_597B51, b"compare2\0");
        assert_eq!(R612DV_72B828[0], 0x0071_66F6);
        let seen = RefCell::new(Vec::new());
        let (ret, stored) = r612dv_4a19d0(0x1234, |a, s| {
            seen.borrow_mut().push((a, s));
            1
        });
        assert_eq!(
            *seen.borrow(),
            vec![(0x1234, R612DV_4A19D0_CMP0), (0x1234, R612DV_4A19D0_CMP1)]
        );
        assert_eq!((ret, stored), (0x1234, true));
        let seen = RefCell::new(Vec::new());
        let (ret, stored) = r612dv_4a19d0(0x1234, |_, s| {
            seen.borrow_mut().push(s);
            0
        });
        assert_eq!(*seen.borrow(), vec![R612DV_4A19D0_CMP0]);
        assert_eq!((ret, stored), (0, false));
        let seen = RefCell::new(Vec::new());
        let (ret, stored) = r612dv_4a19d0(0x1234, |_, s| {
            seen.borrow_mut().push(s);
            if s == R612DV_4A19D0_CMP0 {
                1
            } else {
                0
            }
        });
        assert_eq!(*seen.borrow(), vec![R612DV_4A19D0_CMP0, R612DV_4A19D0_CMP1]);
        assert_eq!((ret, stored), (0, false));
    }

    #[test]
    fn r612dv_4ef040_writes_three_floats_and_0x101014() {
        assert_eq!(
            R612DV_4EF040_WRITES,
            [
                (0x0082_1C9C, 0x4000_0000),
                (0x0082_1CA0, 0x3FC0_0000),
                (0x0082_1CA4, 0x40A0_0000),
                (0x0082_1C50, 0x0010_1014)
            ]
        );
        let mut w = Vec::new();
        r612dv_4ef040(|a, v| w.push((a, v)));
        assert_eq!(w, R612DV_4EF040_WRITES.to_vec());
        assert_eq!(f32::from_bits(0x4000_0000), 2.0);
        assert_eq!(f32::from_bits(0x3FC0_0000), 1.5);
        assert_eq!(f32::from_bits(0x40A0_0000), 5.0);
        assert_eq!(R612DV_821C9C, [0u32; 7]);
        assert_eq!(R612DV_821CA0, [0u32; 7]);
        assert_eq!(R612DV_821CA4, [0u32; 7]);
        assert_eq!(R612DV_821C50, [0u32; 7]);
    }

    #[test]
    fn r612dv_5057c0_clears_words_runs_492490_505530_and_sets_word2() {
        assert_eq!(R612DV_CALLS[20], &[(30, 0x0049_2490), (35, 0x0050_5530)]);
        assert_eq!(R612DV_5BE938, [1u16; 7]);
        assert_eq!(R612DV_5BE93A, [1u16; 7]);
        assert_eq!(R612DV_5BEB50, [0x005B_E958u32; 7]);
        assert_eq!(R612DV_5BEB50_OBJ, [0x006D_7644u32; 7]);
        assert_eq!(R612DV_5BEB50_OBJ_WORD76, [0u16; 7]);
        assert_eq!(R612DV_STR_59E059, b"playpan\0");
        let mut words = Vec::new();
        let mut chain = Vec::new();
        let first_seen = Cell::new((0u32, 0u32, 0u32));
        let second_seen = Cell::new((0u32, 0u32));
        let ret = r612dv_5057c0(
            0x2222,
            |addr, v| words.push((addr, v)),
            |eax, edx, ecx| {
                first_seen.set((eax, edx, ecx));
                (0x1234, 0x5678)
            },
            |eax, edx| second_seen.set((eax as u32, edx)),
            |addr| {
                chain.push(addr);
                if addr == 0x005B_EB50 {
                    0x005B_E958
                } else {
                    assert_eq!(addr, 0x005B_E958 + 0x38);
                    0x006D_7644
                }
            },
        );
        assert_eq!(first_seen.get(), (0x0059_E059, 2, 0x2222));
        assert_eq!(second_seen.get(), (0x1234, 0x5678));
        assert_eq!(
            words,
            vec![(0x005B_E938, 0), (0x005B_E93A, 0), (0x006D_7644 + 0x76, 2)]
        );
        assert_eq!(chain, vec![0x005B_EB50, 0x005B_E958 + 0x38]);
        assert_eq!(ret, 0x006D_7644);
    }

    #[test]
    fn r612dv_53d530_indexes_36_byte_records_from_two_bases() {
        assert_eq!(R612DV_8B0068_HEAD0, [1u32; 7]);
        assert_eq!(R612DV_8B0770_HEAD0, [1u32; 7]);
        assert_eq!(r612dv_53d530(1, 0), 0x008B_0774);
        assert_eq!(r612dv_53d530(0, 0), 0x008B_006C);
        assert_eq!(r612dv_53d530(1, 1), 0x008B_0774 + 36);
        assert_eq!(r612dv_53d530(2, 1), 0x008B_006C + 36);
        assert_eq!(r612dv_53d530(1, 7), 0x008B_0774 + 36 * 7);
        assert_eq!(r612dv_53d530(0, 100), 0x008B_006C + 3600);
    }

    #[test]
    fn r612dv_54f340_installs_wh_keyboard_hook_once() {
        assert_eq!(R612DV_5C4330, [0u32; 7]);
        assert_eq!(R612DV_5C4334, [1u32; 7]);
        assert_eq!(R612DV_5C4338, [1u32; 7]);
        assert_eq!(R612DV_5C433C, [0u32; 7]);
        assert_eq!(
            R612DV_58F7F8_IAT,
            [
                0x7641_B790,
                0x7641_B790,
                0x7641_B790,
                0x7641_B790,
                0x7641_B790,
                0x7765_B790,
                0x7765_B790
            ]
        );
        assert_eq!(R612DV_54F340_IAT_SLOT, 0x0058_F7F8);
        let mut st = R612DV54F340State {
            dword_5c433c: 0,
            dword_5c4338: 1,
            dword_5c4330: 0,
            dword_5c4334: 1,
        };
        let seen = Cell::new((0u32, 0u32, 0u32, 0u32));
        let ret = r612dv_54f340(&mut st, 0x1111, 0x2222, |a, b, c, d| {
            seen.set((a, b, c, d));
            0x3333
        });
        assert_eq!(seen.get(), (2, 0x0054_E0E0, 0, 0));
        assert_eq!(ret, 0x3333);
        assert_eq!(
            (
                st.dword_5c433c,
                st.dword_5c4338,
                st.dword_5c4330,
                st.dword_5c4334
            ),
            (0x2222, 0x1111, 0x3333, 1)
        );
        let hits = Cell::new(0u32);
        let ret = r612dv_54f340(&mut st, 0x4444, 0x5555, |_, _, _, _| {
            hits.set(hits.get() + 1);
            0
        });
        assert_eq!((ret, hits.get()), (0x4444, 0));
        assert_eq!(
            (
                st.dword_5c433c,
                st.dword_5c4338,
                st.dword_5c4330,
                st.dword_5c4334
            ),
            (0x5555, 0x4444, 0x3333, 1)
        );
    }

    #[test]
    fn r612dv_5552a0_seeds_v7_1_and_allocs_only_when_v5_nonzero() {
        assert_eq!(R612DV_CALLS[23], &[(18, 0x0054_D790), (42, 0x0054_D940)]);
        let allocated = Cell::new(0u32);
        let ret = r612dv_5552a0(
            0x1111,
            0x2222,
            0x3333,
            |a1, a2, locals| {
                assert_eq!((a1, a2, locals[3]), (0x1111, 0x2222, 0x3333));
                locals[0] = 0x100;
                locals[1] = 0x200;
                locals[2] = 0x300;
                locals[4] = 0x400;
            },
            |v| {
                allocated.set(v);
                0
            },
        );
        assert_eq!(allocated.get(), 0x100);
        assert_eq!(ret, 0x300);
        let allocated = Cell::new(0u32);
        let ret = r612dv_5552a0(
            0,
            0,
            0,
            |_, _, locals| {
                locals[0] = 0;
                locals[2] = 0x55;
            },
            |v| {
                allocated.set(v);
                0
            },
        );
        assert_eq!(allocated.get(), 0);
        assert_eq!(ret, 0x55);
    }

    #[test]
    fn r612dv_55a960_frees_library_then_clears_slot_and_calls_573950_573b40() {
        assert_eq!(R612DV_CALLS[24], &[(29, 0x0057_3950), (36, 0x0057_3B40)]);
        assert_eq!(R612DV_5C3D1C, [1u32; 7]);
        assert_eq!(
            R612DV_58F514_IAT,
            [
                0x761A_0D80,
                0x761A_0D80,
                0x761A_0D80,
                0x761A_0D80,
                0x761A_0D80,
                0x7673_0D80,
                0x7673_0D80
            ]
        );
        assert_eq!(R612DV_5C3D18[0], 0x7122_0000);
        let mut slot = R612DV_5C3D18[0];
        let freed = Cell::new(0u32);
        let log = RefCell::new(Vec::new());
        let ret = r612dv_55a960(
            &mut slot,
            1,
            |h| {
                freed.set(h);
                log.borrow_mut().push("free");
            },
            || log.borrow_mut().push("573950"),
            |arg| {
                assert_eq!(arg, 1);
                log.borrow_mut().push("573b40");
                0x77
            },
        );
        assert_eq!(freed.get(), 0x7122_0000);
        assert_eq!(slot, 0);
        assert_eq!(*log.borrow(), vec!["free", "573950", "573b40"]);
        assert_eq!(ret, 0x77);
        let mut slot = 0u32;
        let hits = Cell::new(0u32);
        let ret = r612dv_55a960(
            &mut slot,
            1,
            |_| hits.set(hits.get() + 1),
            || {},
            |_| {
                hits.set(hits.get() + 10);
                0
            },
        );
        assert_eq!((slot, hits.get(), ret), (0, 10, 0));
    }

    #[test]
    fn r612dv_57c9b0_caps_size_at_0x80000_and_calls_record_slot() {
        assert_eq!(R612DV_57C9B0_TABLE, 0x009F_55AC);
        assert_eq!(R612DV_57C9B0_STRIDE, 3556);
        assert_eq!(R612DV_57C9B0_CAP, 0x0008_0000);
        assert_eq!(R612DV_9F635C[0], 0x0057_AFC0);
        assert_eq!(R612DV_9F635C[2], 0x0057_AB7C);
        assert_eq!(&R612DV_CODE[25][20..25], &[0x05, 0xAC, 0x55, 0x9F, 0x00]);
        assert_eq!(
            &R612DV_CODE[25][25..31],
            &[0x81, 0xF9, 0x00, 0x00, 0x08, 0x00]
        );
        assert_eq!(
            &R612DV_CODE[25][39..45],
            &[0x8D, 0x90, 0x64, 0x0D, 0x00, 0x00]
        );
        let seen = Cell::new((0u32, 0u32));
        let ret = r612dv_57c9b0(0, 0x100000, |p, n| {
            seen.set((p, n));
            0x55
        });
        assert_eq!(seen.get(), (0x009F_55AC + 0xD64, 0x0008_0000));
        assert_eq!(ret, 0x55);
        let seen = Cell::new((0u32, 0u32));
        r612dv_57c9b0(1, 0x1234, |p, n| {
            seen.set((p, n));
            0
        });
        assert_eq!(seen.get(), (0x009F_55AC + 3556 + 0xD64, 0x1234));
    }

    #[test]
    fn r612dv_4103e0_initialises_pointer_5b4_to_state_2_and_state_ptr_853b5c_280() {
        assert_eq!(R612DV_853B5C, [0x22F, 0x1D2, 0x1D4, 0x29D, 0x2A2, 0, 0x1D6]);
        assert_eq!(R612DV_853DDC, [1, 1, 1, 1, 1, 0, 1]);
        let mut writes = Vec::new();
        let ret = r612dv_4103e0(0x0040_0000, 0x1D2, |addr, v| writes.push((addr, v)));
        assert_eq!(writes, vec![(0x0040_0000, 2), (0x0040_0008, 0x1D2 + 0x280)]);
        assert_eq!(ret, 0x1D2 + 0x280);
        let mut writes = Vec::new();
        assert_eq!(r612dv_4103e0(0, 0x1D2, |addr, v| writes.push((addr, v))), 0);
        assert!(writes.is_empty());
    }

    #[test]
    fn r612dv_4217f0_calls_54adf0_under_two_flag_gates() {
        assert_eq!(R612DV_CALLS[27], &[(20, 0x0054_ADF0), (50, 0x0054_ADF0)]);
        assert_eq!(R612DV_5CECC8, [0u8; 7]);
        assert_eq!(R612DV_5CECC9, [0u8; 7]);
        assert_eq!(R612DV_5CECA0, [0u32; 7]);
        assert_eq!(R612DV_5CECA4, [0u32; 7]);
        assert_eq!(R612DV_7C4BEC, [0u32; 7]);
        let hits = Cell::new(0u32);
        let r = r612dv_4217f0(0, 0, 0, 0, 0, |_, _| {
            hits.set(hits.get() + 1);
            0
        });
        assert_eq!((r, hits.get()), (None, 0));
        let seen = RefCell::new(Vec::new());
        let r = r612dv_4217f0(1, 0x1111, 0, 1, 0x2222, |a, d| {
            seen.borrow_mut().push((a, d));
            0x77
        });
        assert_eq!(*seen.borrow(), vec![(0x1111, 0)]);
        assert_eq!(r, Some(0x77));
        let seen = RefCell::new(Vec::new());
        let r = r612dv_4217f0(1, 0x1111, 1, 1, 0x2222, |a, d| {
            seen.borrow_mut().push((a, d));
            0x77
        });
        assert_eq!(*seen.borrow(), vec![(0x1111, 0), (0x2222, 0)]);
        assert_eq!(r, Some(0x77));
        let hits = Cell::new(0u32);
        let r = r612dv_4217f0(0, 0, 1, 1, 0x2222, |_, _| {
            hits.set(hits.get() + 1);
            5
        });
        assert_eq!((r, hits.get()), (Some(5), 1));
        let r = r612dv_4217f0(0, 0, 2, 1, 0x2222, |_, _| 5);
        assert_eq!(r, None);
    }
}
