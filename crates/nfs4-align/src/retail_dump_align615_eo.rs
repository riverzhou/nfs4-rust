//! Round 615 Batch EO -- dump-numeric alignment of 23 tiny functions (50..54 B).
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
//! decompiler loses a register (e.g. sub_587A18 receives the output pointer in
//! EDX and the callback slot in ECX; sub_416550 never reloads ECX between its
//! two calls; sub_4B3520 returns its EAX argument although Hex-Rays says void;
//! sub_511620 leaves EDX=1 before the last call).
//!
//! | # | EA | size | dumped shape |
//! |---|---|---|---|
//! | 1 | 0x004AB280 | 50 | word[a1+0x66]=0; if dword_729398!=9 word[a1+0x64]=1; return a1 |
//! | 2 | 0x004ACA30 | 50 | return dword_7419F0!=0 ? 7 : 0 |
//! | 3 | 0x00552050 | 50 | loop { sub_54A790(); x=sub_552010(); if sub_5521C0(x,x)==0 or x!=0 return x } |
//! | 4 | 0x004636E0 | 51 | if a1==0 return 0; *a2=1; [dword_682108+0x58]=0; return 3 |
//! | 5 | 0x00479820 | 51 | if bx==13 dword_68C3F4=1; return sub_4ACA70(eax=a1,edx=a2,ebx=signext16(bx)) |
//! | 6 | 0x00486EB0 | 51 | sub_486E90(a1); f32(i32[7C3ECC]*f32[5963F4]) -> sub_4BC770(a1,f32,0); return 0 |
//! | 7 | 0x00494ED0 | 51 | sub_4948B0(a2); if byte[a1+8]&0x80==0 sub_4949B0(a1); return 0 |
//! | 8 | 0x00550820 | 51 | obj=*[a1?a1:9ED650]; v3={out,edx,a2}; u16 ok=[*obj+0x40](obj,&v3); ok? -1 : v3[0] |
//! | 9 | 0x00475E90 | 52 | sscanf_(dword[a1+0x18], "CIRCUIT%d", &v); dword_68AB04=v; return 5 |
//! | 10 | 0x0049E880 | 52 | dword_7C3E20 = dword_7C3DC0 = dword_7C3C10!=0 ? 2 : 0 |
//! | 11 | 0x004B6760 | 52 | stores EAX/EDX/EBX to dead locals only; return 0 |
//! | 12 | 0x00541840 | 52 | sub_5400A0(eax=1,edx=2); sub_53FBD0(eax=2); return a1 |
//! | 13 | 0x00541880 | 52 | sub_5400A0(eax=1,edx=3); sub_53FBD0(eax=3); return a1 |
//! | 14 | 0x005418C0 | 52 | sub_5400A0(eax=1,edx=4); sub_53FBD0(eax=4); return a1 |
//! | 15 | 0x005529A0 | 52 | a1[1]==a2[1] ? u16(a1[0])-u16(a2[0]) : u16(a1[1])-u16(a2[1]) |
//! | 16 | 0x0057B0B0 | 52 | cdecl (count,in,out): out[i-1]=(((u16)paddsw(in[2i-2],in[2i-1]))^0x8000)>>8 |
//! | 17 | 0x00587A18 | 52 | i=sub_587EC0(eax); EDX struct: 0,-1,0,i,(ebx>>1)u16,0; [ecx]=0x587900; return 20 |
//! | 18 | 0x00587D38 | 52 | EDX struct: 1,0,0,a2+a4,a4+2,a2,a4; [ecx]=0x587C50; return 28 |
//! | 19 | 0x004B3520 | 53 | dword_741BB0=dword_741BBC=dword_741BAC=dword_741BA8=0; return a1 |
//! | 20 | 0x00511620 | 53 | sub_5197D0(a1);46C9B0();4CD930();4E6EB0();eax=5286B0();return 4307C0(eax,edx=1) |
//! | 21 | 0x00519100 | 53 | s = a1==-1 ? 0 : inet_ntoa(a1); return sub_518FF0(s) |
//! | 22 | 0x00416550 | 54 | sub_413330(0,0,ecx_entry,0); sub_413330(0,2,ecx_after_first,0); return a1 |
//! | 23 | 0x004318E0 | 54 | node=a2; loop { v=dword[node+0x28]; if v==0||stricmp(a1,v)==0 return v; node=v } |

#![allow(dead_code)]

pub const R615EO_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// Entry EA, body size, SHA-256 and FNV-1a of the dumped code bytes (identical 7/7).
pub const R615EO_EAS: [u32; 23] = [
    0x004AB280, 0x004ACA30, 0x00552050, 0x004636E0, 0x00479820, 0x00486EB0, 0x00494ED0, 0x00550820,
    0x00475E90, 0x0049E880, 0x004B6760, 0x00541840, 0x00541880, 0x005418C0, 0x005529A0, 0x0057B0B0,
    0x00587A18, 0x00587D38, 0x004B3520, 0x00511620, 0x00519100, 0x00416550, 0x004318E0,
];

pub const R615EO_SIZES: [u16; 23] = [
    50, 50, 50, 51, 51, 51, 51, 51, 52, 52, 52, 52, 52, 52, 52, 52, 52, 52, 53, 53, 53, 54, 54,
];

pub const R615EO_CODE_SHA256: [&str; 23] = [
    "3040d7532ed7a64f103851b70b162d4f674021937b3179b67c5be329fbf232eb",
    "b6ceb5d8a33749306fddd8c41fb18a24d2aac297b5ac19d148c48bd6396c9ff9",
    "34449a759370ab09267521831a561af0cd939b65fc19ed1099ccf06dce206c9c",
    "085afafd4c4210593506990582f2f184e36328a70ccef01246a08a712a5ff8eb",
    "3bd6a372b1165f4d175014b3aaeec6330eddc5dd006ebd50a6d3bb3dcca3860d",
    "4cda038d4c0f442171edae7ad7b6e4702b09a319ac589fa1d89cc4a5cdac33fc",
    "34659e3a3ac178691246803e6f2edeb2bd6f0f9b737a7d5f1d242c9377044263",
    "4a378775718c368af99e558d4c3d2542efb8bc4df81c7770e4b38080cbaf6adc",
    "af2f8874c4613e46fd437c352fa91416b2e09ef34539e399407e38d418546857",
    "2e99b81f590866d0f087bc71de737c4a1cc624bdf2234c5df62e6264b4da7556",
    "75b3359df512800ed772870a9927b5b14146e2fda3aecae213d561e5c7f35064",
    "445a93a3dc359be886e6958bcceb0732ff54de64723bc59b4d2090b44d14694b",
    "69612b5527bf6bc8dff5bd805813bb767c9c7fbd3c969be74fed4fa5bf404585",
    "00b1576f51c0e09428243230f761767332b27a695cdf924b43e422ee420567e7",
    "fc5cf146859a38bd447046647d651cbd8aadeb2c930b920dddb56e2cd23e0005",
    "e4876f707ce1ab1c144dfbf3b1301cf9e1f9012bb43f1ec0df9df317e5ade829",
    "419ea84116173f42d7da382bfd46ef815ed50a9b10eb65b6c529d9a9d74c139b",
    "fe470e41684d2a6ea0f4d7c7077af5d4e6bd233d1409fc6b4f736c5d8aaa0a8f",
    "7e1fdceb7e1227aa8efb72cbef3f67337dd54c6b1d7d7f6971527664f382b76b",
    "37901a5dfbe58501fb76e70d299a596e1fe7e0a8e00797d9d47a8d4d2ffcd69a",
    "4bc9334ada6accb3e8e02850ac3b5656209634973505e1b36088d8a311968131",
    "7248a0e3a33ba150065294215bed16adfb09225531c75dbc94575a4dcda198b2",
    "190f8ca225c7746ab07b34165a62ade4557dee2b3bec2e2d75ff3f944a3c54db",
];

pub const R615EO_CODE_FNV64: [u64; 23] = [
    0x9F5102C81A090119,
    0x153A0C900D9FD0A0,
    0x2A7C59A488C504CB,
    0x2E48088508280BE6,
    0xDD593F426827F2C1,
    0x080D6129ABF2E888,
    0xD057F43112F950B6,
    0x3B79CC3397F0E2AD,
    0x3CA9152C671EFD03,
    0xB9AA6665C91DCB58,
    0xC5D85589318FC028,
    0xC9992CAEE9E325FC,
    0xF719384F6F22C79A,
    0x58D5E2D8C9019F26,
    0xCFAC03C091986594,
    0x0F1DFEF567AF45F5,
    0xF4DCE9CA41717016,
    0x1EDA62898FBAA2CB,
    0xECA3969B724ECFD5,
    0x38DAC661DA9E12E5,
    0xCC047FFEF8D047FE,
    0x845F4A4E3845AAB5,
    0xAE5ABFE560AB68A5,
];

/// Dumped body per EA (7/7 identical; `pairfinal` hex shown in facts.json).
pub const R615EO_CODE: [&[u8]; 23] = [
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45,
        0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x15, 0x98, 0x93, 0x72, 0x00, 0x66, 0xC7, 0x40, 0x66, 0x00,
        0x00, 0x83, 0xFA, 0x09, 0x74, 0x09, 0x8B, 0x45, 0xFC, 0x66, 0xC7, 0x40, 0x64, 0x01, 0x00,
        0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x31, 0xD2, 0x89, 0x55, 0xF8,
        0x8B, 0x45, 0xF4, 0x89, 0x45, 0xFC, 0x83, 0x3D, 0xF0, 0x19, 0x74, 0x00, 0x00, 0x74, 0x09,
        0xC7, 0x45, 0xF8, 0x07, 0x00, 0x00, 0x00, 0xEB, 0x03, 0x89, 0x55, 0xF8, 0x8B, 0x45, 0xF8,
        0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x31, 0xDB, 0x89, 0xD8, 0xE8, 0x34, 0x87, 0xFF, 0xFF, 0xE8, 0xAF, 0xFF,
        0xFF, 0xFF, 0x89, 0xC2, 0x89, 0xC1, 0xE8, 0x56, 0x01, 0x00, 0x00, 0x85, 0xC0, 0x75, 0x08,
        0x85, 0xC9, 0x89, 0xC8, 0x5A, 0x59, 0x5B, 0xC3, 0x85, 0xD2, 0x74, 0xDB, 0x85, 0xC9, 0x89,
        0xC8, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x83, 0x7D, 0xF8,
        0x00, 0x75, 0x06, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3, 0x8B, 0x45, 0xFC, 0xC6, 0x00, 0x01,
        0xA1, 0x08, 0x21, 0x68, 0x00, 0xC7, 0x40, 0x58, 0x00, 0x00, 0x00, 0x00, 0xB8, 0x03, 0x00,
        0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x89, 0x5D, 0xFC,
        0x66, 0x83, 0x7D, 0xFC, 0x0D, 0x75, 0x0A, 0xC7, 0x05, 0xF4, 0xC3, 0x68, 0x00, 0x01, 0x00,
        0x00, 0x00, 0x0F, 0xBF, 0x5D, 0xFC, 0x8B, 0x55, 0xF8, 0x8B, 0x45, 0xF4, 0xE8, 0x21, 0x32,
        0x03, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xE8, 0xCF, 0xFF,
        0xFF, 0xFF, 0xDB, 0x05, 0xCC, 0x3E, 0x7C, 0x00, 0x6A, 0x00, 0xD8, 0x0D, 0xF4, 0x63, 0x59,
        0x00, 0x83, 0xEC, 0x04, 0xD9, 0x1C, 0x24, 0x8B, 0x45, 0xFC, 0xE8, 0x93, 0x58, 0x03, 0x00,
        0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x8B, 0x45, 0xF8,
        0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0xE8, 0xC3, 0xF9, 0xFF, 0xFF, 0x8B,
        0x45, 0xF4, 0x8A, 0x50, 0x08, 0xF6, 0xC2, 0x80, 0x75, 0x05, 0xE8, 0xB3, 0xFA, 0xFF, 0xFF,
        0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x51, 0x52, 0x83, 0xEC, 0x04, 0x85, 0xC0, 0x75, 0x05, 0xB8, 0x50, 0xD6, 0x9E, 0x00, 0x89,
        0xE2, 0x8B, 0x00, 0x52, 0x8B, 0x08, 0x50, 0xFF, 0x51, 0x40, 0x66, 0xA9, 0xFF, 0xFF, 0x75,
        0x09, 0x8B, 0x04, 0x24, 0x83, 0xC4, 0x04, 0x5A, 0x59, 0xC3, 0xB8, 0xFF, 0xFF, 0xFF, 0xFF,
        0x83, 0xC4, 0x04, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8D, 0x45, 0xFC, 0x50, 0x8B,
        0x45, 0xF8, 0x68, 0x66, 0x46, 0x59, 0x00, 0x8B, 0x50, 0x18, 0x52, 0xE8, 0x69, 0x7B, 0x0D,
        0x00, 0x83, 0xC4, 0x0C, 0x8B, 0x45, 0xFC, 0xA3, 0x04, 0xAB, 0x68, 0x00, 0xB8, 0x05, 0x00,
        0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x8B, 0x15, 0x10, 0x3C, 0x7C, 0x00, 0x85, 0xD2, 0x74, 0x15,
        0xB9, 0x02, 0x00, 0x00, 0x00, 0x89, 0x0D, 0x20, 0x3E, 0x7C, 0x00, 0x89, 0x0D, 0xC0, 0x3D,
        0x7C, 0x00, 0x5D, 0x5A, 0x59, 0xC3, 0x89, 0x15, 0x20, 0x3E, 0x7C, 0x00, 0x89, 0x15, 0xC0,
        0x3D, 0x7C, 0x00, 0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x18, 0x89, 0x45, 0xE8, 0x89, 0x55, 0xEC, 0x89, 0x5D, 0xFC,
        0x31, 0xD2, 0x89, 0x55, 0xF0, 0x8B, 0x45, 0xEC, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF4, 0xFF,
        0x45, 0xF4, 0x0F, 0xBF, 0x45, 0xFC, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8,
        0x8B, 0x45, 0xF0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xBA, 0x02, 0x00, 0x00, 0x00,
        0xB8, 0x01, 0x00, 0x00, 0x00, 0xE8, 0x47, 0xE8, 0xFF, 0xFF, 0xB8, 0x02, 0x00, 0x00, 0x00,
        0xE8, 0x6D, 0xE3, 0xFF, 0xFF, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF,
        0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xBA, 0x03, 0x00, 0x00, 0x00,
        0xB8, 0x01, 0x00, 0x00, 0x00, 0xE8, 0x07, 0xE8, 0xFF, 0xFF, 0xB8, 0x03, 0x00, 0x00, 0x00,
        0xE8, 0x2D, 0xE3, 0xFF, 0xFF, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF,
        0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xBA, 0x04, 0x00, 0x00, 0x00,
        0xB8, 0x01, 0x00, 0x00, 0x00, 0xE8, 0xC7, 0xE7, 0xFF, 0xFF, 0xB8, 0x04, 0x00, 0x00, 0x00,
        0xE8, 0xED, 0xE2, 0xFF, 0xFF, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF,
        0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x66, 0x8B, 0x4A, 0x02, 0x66, 0x8B, 0x58, 0x02, 0x66, 0x39, 0xCB, 0x75, 0x11,
        0x31, 0xC9, 0x66, 0x8B, 0x08, 0x31, 0xC0, 0x66, 0x8B, 0x02, 0x29, 0xC1, 0x89, 0xC8, 0x59,
        0x5B, 0xC3, 0x89, 0xD8, 0x89, 0xCA, 0x25, 0xFF, 0xFF, 0x00, 0x00, 0x81, 0xE2, 0xFF, 0xFF,
        0x00, 0x00, 0x29, 0xD0, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x8B, 0xEC, 0x60, 0x8B, 0x4D, 0x08, 0x8B, 0x7D, 0x10, 0x8B, 0x75, 0x0C, 0x66, 0x8B,
        0x44, 0x8E, 0xFC, 0x0F, 0x6E, 0xC0, 0x66, 0x8B, 0x44, 0x8E, 0xFE, 0x0F, 0x6E, 0xC8, 0x0F,
        0xED, 0xC1, 0x0F, 0x7E, 0xC0, 0x35, 0x00, 0x80, 0x00, 0x00, 0x88, 0x64, 0x39, 0xFF, 0x83,
        0xE9, 0x01, 0x7F, 0xDC, 0x61, 0xC9, 0xC3,
    ],
    &[
        0xE8, 0xA3, 0x04, 0x00, 0x00, 0xC7, 0x02, 0x00, 0x00, 0x00, 0x00, 0xC7, 0x42, 0x04, 0xFF,
        0xFF, 0xFF, 0xFF, 0xC7, 0x42, 0x08, 0x00, 0x00, 0x00, 0x00, 0x66, 0xC7, 0x42, 0x12, 0x00,
        0x00, 0xD1, 0xFB, 0x89, 0x42, 0x0C, 0x66, 0x89, 0x5A, 0x10, 0xB8, 0x14, 0x00, 0x00, 0x00,
        0xC7, 0x01, 0x00, 0x79, 0x58, 0x00, 0xC3,
    ],
    &[
        0x56, 0xC7, 0x00, 0x01, 0x00, 0x00, 0x00, 0xC7, 0x40, 0x04, 0x00, 0x00, 0x00, 0x00, 0xC7,
        0x40, 0x08, 0x00, 0x00, 0x00, 0x00, 0x8D, 0x34, 0x1A, 0x89, 0x70, 0x0C, 0x89, 0x50, 0x14,
        0x8D, 0x73, 0x02, 0x89, 0x70, 0x10, 0x89, 0x58, 0x18, 0xB8, 0x1C, 0x00, 0x00, 0x00, 0xC7,
        0x01, 0x50, 0x7C, 0x58, 0x00, 0x5E, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x31, 0xD2, 0x89, 0x15, 0xB0,
        0x1B, 0x74, 0x00, 0x89, 0x15, 0xBC, 0x1B, 0x74, 0x00, 0x89, 0x15, 0xAC, 0x1B, 0x74, 0x00,
        0x89, 0x15, 0xA8, 0x1B, 0x74, 0x00, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC,
        0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0xE8, 0xA1, 0x81, 0x00, 0x00,
        0xE8, 0x7C, 0xB3, 0xF5, 0xFF, 0xE8, 0xF7, 0xC2, 0xFB, 0xFF, 0xE8, 0x72, 0x58, 0xFD, 0xFF,
        0xE8, 0x6D, 0x70, 0x01, 0x00, 0xBA, 0x01, 0x00, 0x00, 0x00, 0xE8, 0x73, 0xF1, 0xF1, 0xFF,
        0x89, 0x55, 0xFC, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x83, 0x7D, 0xF4, 0xFF,
        0x75, 0x04, 0x31, 0xC0, 0xEB, 0x15, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8,
        0x50, 0xE8, 0xA8, 0x57, 0x07, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xE8, 0xC1, 0xFE,
        0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x31, 0xDB, 0x31, 0xD2,
        0x31, 0xC0, 0xE8, 0xCA, 0xCD, 0xFF, 0xFF, 0xBA, 0x02, 0x00, 0x00, 0x00, 0x31, 0xDB, 0x31,
        0xC0, 0xE8, 0xBC, 0xCD, 0xFF, 0xFF, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC,
        0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x8B, 0x45, 0xF8,
        0x8B, 0x40, 0x28, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x74, 0x14, 0x8B, 0x55, 0xFC,
        0x8B, 0x45, 0xF4, 0xE8, 0x7A, 0x5C, 0x11, 0x00, 0x85, 0xC0, 0x74, 0x05, 0x8B, 0x45, 0xFC,
        0xEB, 0xE0, 0x8B, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
];

/// Direct `call rel32` instructions as `(offset-in-body, target)`.
pub const R615EO_DIRECT_CALLS: [&[(u8, u32)]; 23] = [
    &[],
    &[],
    &[(7, 0x0054A790), (12, 0x00552010), (21, 0x005521C0)],
    &[],
    &[(42, 0x004ACA70)],
    &[(12, 0x00486E90), (40, 0x004BC770)],
    &[(24, 0x004948B0), (40, 0x004949B0)],
    &[],
    &[(26, 0x0054DA18)],
    &[],
    &[],
    &[(20, 0x005400A0), (30, 0x0053FBD0)],
    &[(20, 0x005400A0), (30, 0x0053FBD0)],
    &[(20, 0x005400A0), (30, 0x0053FBD0)],
    &[],
    &[],
    &[(0, 0x00587EC0)],
    &[],
    &[],
    &[
        (10, 0x005197D0),
        (15, 0x0046C9B0),
        (20, 0x004CD930),
        (25, 0x004E6EB0),
        (30, 0x005286B0),
        (40, 0x004307C0),
    ],
    &[(31, 0x0058E8CC), (42, 0x00518FF0)],
    &[(17, 0x00413330), (31, 0x00413330)],
    &[(33, 0x00547580)],
];

// ---------------------------------------------------------------------------
// Dump-observed constants, globals and helper addresses (7 values in
// R615EO_DUMPS order: pairfinal, gstatecheck, gstatecheck2, inputlive,
// inputlive2, dialog, pause).
// ---------------------------------------------------------------------------

/// dword_729398: mode compared with 9 by sub_4AB280; 5 in 7/7 dumps.
pub const R615EO_DWORD_729398: [u32; 7] = [5; 7];
/// dword_7419F0: gate tested by sub_4ACA30; 0 in 7/7 dumps.
pub const R615EO_DWORD_7419F0: [u32; 7] = [0; 7];
/// dword_682108: object pointer whose +0x58 dword sub_4636E0 clears; 0 in 7/7.
pub const R615EO_DWORD_682108: [u32; 7] = [0; 7];
/// dword_68C3F4: flag set to 1 by sub_479820 when BX==13; 0 in 7/7 dumps.
pub const R615EO_DWORD_68C3F4: [u32; 7] = [0; 7];
/// dword_7C3ECC: i32 scaled by sub_486EB0; 75 in 7/7 dumps.
pub const R615EO_DWORD_7C3ECC: [i32; 7] = [75; 7];
/// f32 at 0x005963F4: bits 0x3C23D70A = 0.01f in 7/7 dumps.
pub const R615EO_F32_5963F4_BITS: [u32; 7] = [0x3C23_D70A; 7];
/// dword_9ED650: fallback object slot used by sub_550820 when a1 is null;
/// 0 in 7/7 dumps (so the null fallback dereferences a null object).
pub const R615EO_DWORD_9ED650: [u32; 7] = [0; 7];
/// dword_68AB04: parsed CIRCUIT number written by sub_475E90; 0 in 7/7 dumps.
pub const R615EO_DWORD_68AB04: [u32; 7] = [0; 7];
/// dword_7C3C10: flag tested by sub_49E880; 0 in 7/7 dumps.
pub const R615EO_DWORD_7C3C10: [u32; 7] = [0; 7];
/// dword_7C3E20: first output of sub_49E880; pre-call value 1 in 7/7 dumps.
pub const R615EO_DWORD_7C3E20: [u32; 7] = [1; 7];
/// dword_7C3DC0: second output of sub_49E880; pre-call value 4 in 7/7 dumps.
pub const R615EO_DWORD_7C3DC0: [u32; 7] = [4; 7];
/// dword_741BB0: first global zeroed by sub_4B3520; 0 in 7/7 dumps.
pub const R615EO_DWORD_741BB0: [u32; 7] = [0; 7];
/// dword_741BBC: second global zeroed by sub_4B3520; 0 in 7/7 dumps.
pub const R615EO_DWORD_741BBC: [u32; 7] = [0; 7];
/// dword_741BAC: third global zeroed by sub_4B3520; 0 in 7/7 dumps.
pub const R615EO_DWORD_741BAC: [u32; 7] = [0; 7];
/// dword_741BA8: fourth global zeroed by sub_4B3520; 0 in 7/7 dumps.
pub const R615EO_DWORD_741BA8: [u32; 7] = [0; 7];

/// Address of the "CIRCUIT%d" format string pushed by sub_475E90.
pub const R615EO_FMT_594666_ADDR: u32 = 0x0059_4666;
/// The 10 dumped bytes at 0x00594666: "CIRCUIT%d\0" in 7/7 dumps.
pub const R615EO_FMT_594666: &[u8] = b"CIRCUIT%d\0";
/// Fallback object slot address when sub_550820 gets a1 == 0.
pub const R615EO_DEFAULT_9ED650: u32 = 0x009E_D650;
/// Callback address written by sub_587A18 to [ecx].
pub const R615EO_CALLBACK_587900: u32 = 0x0058_7900;
/// Callback address written by sub_587D38 to [ecx].
pub const R615EO_CALLBACK_587C50: u32 = 0x0058_7C50;

/// Decode the `call rel32` target at `off` in a dumped body.
pub fn r615eo_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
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

/// `sub_4AB280` @ 0x004AB280: EAX=a1.  Clears word[a1+0x66]; when the dumped
/// mode dword_729398 (5 in 7/7 dumps) is not 9, sets word[a1+0x64]=1; returns
/// a1.  The +0x64 word is left untouched on the mode==9 path.
pub fn r615eo_4ab280(a1: u32, global_729398: u32, word_64: &mut u16, word_66: &mut u16) -> u32 {
    *word_66 = 0;
    if global_729398 != 9 {
        *word_64 = 1;
    }
    a1
}

/// `sub_4ACA30` @ 0x004ACA30: returns 7 when dword_7419F0 is non-zero, else 0.
/// The incoming EAX is saved to dead locals only.  Dumped dword_7419F0 = 0.
pub fn r615eo_4aca30(global_7419f0: u32) -> i32 {
    if global_7419f0 != 0 {
        7
    } else {
        0
    }
}

/// `sub_552050` @ 0x00552050: EBX is zeroed once and stays 0.  Loop:
/// `sub_54A790()`; `x = sub_552010()`; EDX=ECX=x; `sub_5521C0(x,x)`; if the
/// probe returns 0 return x; otherwise if x != 0 return x; else repeat.
pub fn r615eo_552050(
    mut call_54a790: impl FnMut(),
    mut call_552010: impl FnMut() -> u32,
    mut call_5521c0: impl FnMut(u32, u32) -> i32,
) -> u32 {
    loop {
        call_54a790();
        let x = call_552010();
        if call_5521c0(x, x) == 0 {
            return x;
        }
        if x != 0 {
            return x;
        }
    }
}

/// `sub_4636E0` @ 0x004636E0: EAX=a1, EDX=a2.  If a1 == 0 return 0 without
/// touching anything.  Otherwise *a2 = 1, dword[dword_682108 + 0x58] = 0 and
/// return 3.  Dumped dword_682108 is 0 in 7/7 dumps, so the non-null path
/// would write to 0x58 in that state; `field_58` models that dword field.
pub fn r615eo_4636e0(a1: u32, a2_byte: &mut u8, field_58: &mut u32) -> i32 {
    if a1 == 0 {
        return 0;
    }
    *a2_byte = 1;
    *field_58 = 0;
    3
}

/// `sub_479820` @ 0x00479820: EAX=a1, EDX=a2, BX=a3.  If the low word is 13
/// set dword_68C3F4=1 (dumped 0 in 7/7); then sign-extend BX into EBX and
/// tail-call sub_4ACA70(eax=a1, edx=a2, ebx=signext16(a3)), returning it.
pub fn r615eo_479820(
    a1: u32,
    a2: u32,
    a3_bx: i16,
    global_68c3f4: &mut u32,
    call_4aca70: impl FnOnce(u32, u32, i32) -> i32,
) -> i32 {
    if a3_bx == 13 {
        *global_68c3f4 = 1;
    }
    call_4aca70(a1, a2, a3_bx as i32)
}

/// `sub_486EB0` @ 0x00486EB0: EAX=a1.  `sub_486E90(a1)`; then
/// `fild i32[0x7C3ECC]` (75 in 7/7 dumps), `fmul f32[0x5963F4]` (0.01f, bits
/// 0x3C23D70A), store as f32, and call `sub_4BC770(eax=a1, f32, 0)`; return 0.
pub fn r615eo_486eb0(
    a1: u32,
    global_7c3ecc: i32,
    call_486e90: impl FnOnce(u32),
    call_4bc770: impl FnOnce(u32, f32, u32),
) -> i32 {
    call_486e90(a1);
    let value =
        ((global_7c3ecc as f64) * (f32::from_bits(R615EO_F32_5963F4_BITS[0]) as f64)) as f32;
    call_4bc770(a1, value, 0);
    0
}

/// `sub_494ED0` @ 0x00494ED0: EAX=a1, EDX=a2.  Calls `sub_4948B0(eax=a2)`
/// (the increment of the saved local is dead); then if bit 7 of byte[a1+8] is
/// clear calls `sub_4949B0(eax=a1)`; returns 0.
pub fn r615eo_494ed0(
    a1: u32,
    a2: u32,
    flags_at_a1_plus_8: u8,
    call_4948b0: impl FnOnce(u32),
    call_4949b0: impl FnOnce(u32),
) -> i32 {
    call_4948b0(a2);
    if flags_at_a1_plus_8 & 0x80 == 0 {
        call_4949b0(a1);
    }
    0
}

/// `sub_550820` @ 0x00550820: EAX=a1 (pointer to an object slot, null ->
/// dword_9ED650, dumped 0 in 7/7), ECX=a2.  The pushes leave the stack struct
/// v3 = {out, entry EDX, a2}.  `object = *slot`; `vtable = *object`; the
/// indirect call at +22 (`ff 51 40`) invokes vtable[0x40](object, &v3) and
/// tests its low 16 bits: non-zero -> -1, zero -> v3[0].
pub fn r615eo_550820(
    a1_ptr: u32,
    a2_ecx: u32,
    edx_entry: u32,
    read_object: impl FnOnce(u32) -> u32,
    call_vtable_plus40: impl FnOnce(u32, &mut [u32; 3]) -> u16,
) -> i32 {
    let slot = if a1_ptr == 0 {
        R615EO_DEFAULT_9ED650
    } else {
        a1_ptr
    };
    let object = read_object(slot);
    let mut v3 = [0u32, edx_entry, a2_ecx];
    if call_vtable_plus40(object, &mut v3) != 0 {
        -1
    } else {
        v3[0] as i32
    }
}

/// `sub_475E90` @ 0x00475E90: EAX=a1.  `sscanf_(dword[a1+0x18], "CIRCUIT%d",
/// &v)`; store v to dword_68AB04 (0 in 7/7 dumps); return 5.  The local v is
/// uninitialised before sscanf_ in the original; the model starts it at 0 and
/// asserts the successful-parse path.
pub fn r615eo_475e90(
    string_at_a1_plus_18: u32,
    sscanf_54da18: impl FnOnce(u32, u32, &mut i32) -> i32,
    global_68ab04: &mut i32,
) -> i32 {
    let mut parsed = 0i32;
    let _ = sscanf_54da18(string_at_a1_plus_18, R615EO_FMT_594666_ADDR, &mut parsed);
    *global_68ab04 = parsed;
    5
}

/// `sub_49E880` @ 0x0049E880: no arguments.  If dword_7C3C10 != 0 (dumped 0
/// in 7/7) write 2 to both dword_7C3E20 and dword_7C3DC0, else write 0 to
/// both.  The dumped pre-call values are 1 and 4 respectively.
pub fn r615eo_49e880(flag_7c3c10: u32, g_7c3e20: &mut u32, g_7c3dc0: &mut u32) {
    let v = if flag_7c3c10 != 0 { 2 } else { 0 };
    *g_7c3e20 = v;
    *g_7c3dc0 = v;
}

/// `sub_4B6760` @ 0x004B6760: EAX=a1, EDX=a2, EBX=a3 are copied into dead
/// stack locals (with dead increments); the only live result is EAX=0.
pub fn r615eo_4b6760(_a1: u32, _a2: u32, _a3_bx: i16) -> i32 {
    0
}

/// Shared body of `sub_541840`/`sub_541880`/`sub_5418C0`: call
/// `sub_5400A0(eax=1, edx=n)`, then `sub_53FBD0(eax=n)`, and return a1.
pub fn r615eo_5418x0(
    a1: u32,
    n: u32,
    call_5400a0: impl FnOnce(u32, u32),
    call_53fbd0: impl FnOnce(u32),
) -> u32 {
    call_5400a0(1, n);
    call_53fbd0(n);
    a1
}

/// `sub_541840` @ 0x00541840: n = 2 immediate in the dumped body.
pub fn r615eo_541840(
    a1: u32,
    call_5400a0: impl FnOnce(u32, u32),
    call_53fbd0: impl FnOnce(u32),
) -> u32 {
    r615eo_5418x0(a1, 2, call_5400a0, call_53fbd0)
}

/// `sub_541880` @ 0x00541880: n = 3 immediate in the dumped body.
pub fn r615eo_541880(
    a1: u32,
    call_5400a0: impl FnOnce(u32, u32),
    call_53fbd0: impl FnOnce(u32),
) -> u32 {
    r615eo_5418x0(a1, 3, call_5400a0, call_53fbd0)
}

/// `sub_5418C0` @ 0x005418C0: n = 4 immediate in the dumped body.
pub fn r615eo_5418c0(
    a1: u32,
    call_5400a0: impl FnOnce(u32, u32),
    call_53fbd0: impl FnOnce(u32),
) -> u32 {
    r615eo_5418x0(a1, 4, call_5400a0, call_53fbd0)
}

/// `sub_5529A0` @ 0x005529A0: EAX=a1, EDX=a2 point at two u16 pairs.  When
/// the second words match, return zero-extended a1[0]-a2[0]; otherwise return
/// zero-extended a1[1]-a2[1].
pub fn r615eo_5529a0(a1: [u16; 2], a2: [u16; 2]) -> i32 {
    if a1[1] == a2[1] {
        a1[0] as i32 - a2[0] as i32
    } else {
        a1[1] as i32 - a2[1] as i32
    }
}

/// `sub_57B0B0` @ 0x0057B0B0: cdecl (count@[esp+4], input@[esp+8],
/// output@[esp+0xc]).  With ECX=count, EDI=output, ESI=input the do-while
/// computes for i=count..1 `output[i-1] = ((paddsw(input[2i-2],
/// input[2i-1]) as u16) ^ 0x8000) >> 8`.  Positive count only: count==0
/// underflows in the original, so this Rust model asserts count >= 1.
pub fn r615eo_57b0b0(count: u32, input: &[i16], output: &mut [u8]) {
    let n = count as usize;
    assert!(n >= 1);
    assert!(input.len() >= 2 * n && output.len() >= n);
    for i in (0..n).rev() {
        let sum = input[2 * i].saturating_add(input[2 * i + 1]) as u16;
        output[i] = ((sum ^ 0x8000) >> 8) as u8;
    }
}

/// 20-byte structure filled by `sub_587A18` through its EDX argument.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R615EO_587A18Out {
    pub field_0: u32,
    pub field_4: u32,
    pub field_8: u32,
    pub index_12: u32,
    pub half_16: u16,
    pub pad_18: u16,
}

/// `sub_587A18` @ 0x00587A18: EAX=id, EDX=output struct, ECX=callback slot,
/// EBX=a1.  Calls `sub_587EC0(eax=id)` (returns an index in EAX; the callee
/// preserves EDX), fills the 20-byte struct at EDX with
/// {0, 0xFFFFFFFF, 0, index, (a1 >> 1) as u16, 0}, writes 0x00587900 to
/// [ECX], and returns 20.
pub fn r615eo_587a18(
    id_eax: u32,
    out: &mut R615EO_587A18Out,
    callback_slot: &mut u32,
    a1_ebx: u32,
    find_587ec0: impl FnOnce(u32) -> u32,
) -> u32 {
    let index = find_587ec0(id_eax);
    out.field_0 = 0;
    out.field_4 = 0xFFFF_FFFF;
    out.field_8 = 0;
    out.index_12 = index;
    out.half_16 = ((a1_ebx as i32) >> 1) as u16;
    out.pad_18 = 0;
    *callback_slot = R615EO_CALLBACK_587900;
    0x14
}

/// 28-byte structure filled by `sub_587D38` through its EAX argument.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R615EO_587D38Out {
    pub field_0: u32,
    pub field_4: u32,
    pub field_8: u32,
    pub field_c: u32,
    pub field_10: u32,
    pub field_14: u32,
    pub field_18: u32,
}

/// `sub_587D38` @ 0x00587D38: EAX=out, EDX=a2, ECX=callback slot, EBX=a4.
/// Fills the 28-byte struct at EAX with {1, 0, 0, a2+a4, a4+2, a2, a4},
/// writes 0x00587C50 to [ECX], and returns 28.
pub fn r615eo_587d38(
    a2_edx: u32,
    a4_ebx: u32,
    out: &mut R615EO_587D38Out,
    callback_slot: &mut u32,
) -> u32 {
    out.field_0 = 1;
    out.field_4 = 0;
    out.field_8 = 0;
    out.field_c = a2_edx.wrapping_add(a4_ebx);
    out.field_10 = a4_ebx.wrapping_add(2);
    out.field_14 = a2_edx;
    out.field_18 = a4_ebx;
    *callback_slot = R615EO_CALLBACK_587C50;
    0x1C
}

/// `sub_4B3520` @ 0x004B3520: EAX=a1.  Stores 0 to dword_741BB0,
/// dword_741BBC, dword_741BAC and dword_741BA8 (all 0 in 7/7 dumps) and
/// returns a1 (Hex-Rays prints void, but the dumped epilogue leaves EAX=a1).
pub fn r615eo_4b3520(
    a1: u32,
    g_741bb0: &mut u32,
    g_741bbc: &mut u32,
    g_741bac: &mut u32,
    g_741ba8: &mut u32,
) -> u32 {
    *g_741bb0 = 0;
    *g_741bbc = 0;
    *g_741bac = 0;
    *g_741ba8 = 0;
    a1
}

/// `sub_511620` @ 0x00511620: EAX=a1.  Calls `sub_5197D0(a1)`, then
/// `sub_46C9B0()`, `sub_4CD930()`, `sub_4E6EB0()`, `eax=sub_5286B0()`, and
/// finally `sub_4307C0(eax=that, edx=1)`, returning its result.  The body
/// sets EDX=1 immediately before the last call and does not otherwise set EAX.
pub fn r615eo_511620(
    a1: u32,
    call_5197d0: impl FnOnce(u32),
    call_46c9b0: impl FnOnce(),
    call_4cd930: impl FnOnce(),
    call_4e6eb0: impl FnOnce(),
    call_5286b0: impl FnOnce() -> u32,
    call_4307c0: impl FnOnce(u32, u32) -> i32,
) -> i32 {
    call_5197d0(a1);
    call_46c9b0();
    call_4cd930();
    call_4e6eb0();
    let eax = call_5286b0();
    call_4307c0(eax, 1)
}

/// `sub_519100` @ 0x00519100: EAX=a1 (in_addr value).  If a1 == -1 the
/// inet_ntoa thunk (0x58E8CC, `ff 25 ...`) is skipped and s=0; otherwise
/// s=inet_ntoa(a1).  Returns sub_518FF0(s).
pub fn r615eo_519100(
    a1: u32,
    inet_ntoa_58e8cc: impl FnOnce(u32) -> u32,
    call_518ff0: impl FnOnce(u32) -> u32,
) -> u32 {
    let s = if a1 == 0xFFFF_FFFF {
        0
    } else {
        inet_ntoa_58e8cc(a1)
    };
    call_518ff0(s)
}

/// `sub_416550` @ 0x00416550: EAX=a1, ECX=a2.  The body zeroes EAX/EDX/EBX
/// and calls `sub_413330(0, 0, ecx_entry, 0)`, then sets EDX=2, zeroes
/// EAX/EBX again and calls `sub_413330(0, 2, ecx_after_first, 0)` without
/// reloading ECX; returns a1.  The closure returns the ECX value it leaves.
pub fn r615eo_416550(
    a1: u32,
    ecx_entry: u32,
    mut call_413330: impl FnMut(u32, u32, u32, u32) -> u32,
) -> u32 {
    let ecx_after_first = call_413330(0, 0, ecx_entry, 0);
    call_413330(0, 2, ecx_after_first, 0);
    a1
}

/// `sub_4318E0` @ 0x004318E0: EAX=a1, EDX=a2.  Loop: v = dword[node+0x28];
/// if v==0 or `stricmp_(a1, v)` (direct call to 0x547580) is 0 return v;
/// else node = v and repeat.
pub fn r615eo_4318e0(
    a1: u32,
    a2_start: u32,
    read_next_plus_28: impl Fn(u32) -> u32,
    stricmp_547580: impl Fn(u32, u32) -> i32,
) -> u32 {
    let mut node = a2_start;
    loop {
        let v = read_next_plus_28(node);
        if v == 0 || stricmp_547580(a1, v) == 0 {
            return v;
        }
        node = v;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[test]
    fn r615eo_dump_code_tables_match_23_bodies_and_27_direct_calls() {
        assert_eq!(R615EO_EAS.len(), 23);
        assert_eq!(R615EO_SIZES.len(), 23);
        assert_eq!(R615EO_CODE_SHA256.len(), 23);
        assert_eq!(R615EO_CODE_FNV64.len(), 23);
        assert_eq!(R615EO_CODE.len(), 23);
        assert_eq!(R615EO_DIRECT_CALLS.len(), 23);
        assert_eq!(R615EO_EAS[0], 0x004A_B280);
        assert_eq!(R615EO_EAS[2], 0x0055_2050);
        assert_eq!(R615EO_EAS[22], 0x0043_18E0);
        let mut total = 0usize;
        let mut calls = 0usize;
        for i in 0..23 {
            assert_eq!(R615EO_CODE[i].len(), R615EO_SIZES[i] as usize);
            assert_eq!(R615EO_CODE_SHA256[i].len(), 64);
            total += R615EO_CODE[i].len();
            for &(off, target) in R615EO_DIRECT_CALLS[i] {
                assert_eq!(
                    r615eo_call_target(R615EO_CODE[i], R615EO_EAS[i], off as usize),
                    Some(target),
                    "EA {:#x} call at +{}",
                    R615EO_EAS[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(total, 1192);
        assert_eq!(calls, 27);
        assert_eq!(R615EO_SIZES.iter().filter(|s| **s == 50).count(), 3);
        assert_eq!(R615EO_SIZES.iter().filter(|s| **s == 51).count(), 5);
        assert_eq!(R615EO_SIZES.iter().filter(|s| **s == 52).count(), 10);
        assert_eq!(R615EO_SIZES.iter().filter(|s| **s == 53).count(), 3);
        assert_eq!(R615EO_SIZES.iter().filter(|s| **s == 54).count(), 2);
        assert_eq!(
            R615EO_CODE_SHA256[0],
            "3040d7532ed7a64f103851b70b162d4f674021937b3179b67c5be329fbf232eb"
        );
        assert_eq!(R615EO_CODE_FNV64[0], 0x9F51_02C8_1A09_0119);
        assert_eq!(
            R615EO_CODE_SHA256[22],
            "190f8ca225c7746ab07b34165a62ade4557dee2b3bec2e2d75ff3f944a3c54db"
        );
        assert_eq!(R615EO_CODE_FNV64[22], 0xAE5A_BFE5_60AB_68A5);
        // Exact call target lists for the multi-call bodies.
        assert_eq!(
            R615EO_DIRECT_CALLS[2],
            &[(7, 0x0054_A790), (12, 0x0055_2010), (21, 0x0055_21C0)]
        );
        assert_eq!(
            R615EO_DIRECT_CALLS[19],
            &[
                (10, 0x0051_97D0),
                (15, 0x0046_C9B0),
                (20, 0x004C_D930),
                (25, 0x004E_6EB0),
                (30, 0x0052_86B0),
                (40, 0x0043_07C0)
            ]
        );
        assert_eq!(
            R615EO_DIRECT_CALLS[21],
            &[(17, 0x0041_3330), (31, 0x0041_3330)]
        );
        assert_eq!(R615EO_DIRECT_CALLS[10], &[]);
        // Dump-encoded instruction bytes used by the contract tests below.
        assert_eq!(
            &R615EO_CODE[5][17..23],
            &[0xDB, 0x05, 0xCC, 0x3E, 0x7C, 0x00]
        );
        assert_eq!(
            &R615EO_CODE[5][25..31],
            &[0xD8, 0x0D, 0xF4, 0x63, 0x59, 0x00]
        );
        assert_eq!(&R615EO_CODE[7][22..25], &[0xFF, 0x51, 0x40]);
        assert_eq!(&R615EO_CODE[15][29..32], &[0x0F, 0xED, 0xC1]);
        assert_eq!(&R615EO_CODE[15][32..37], &[0x0F, 0x7E, 0xC0, 0x35, 0x00]);
        assert_eq!(
            &R615EO_CODE[16][45..51],
            &[0xC7, 0x01, 0x00, 0x79, 0x58, 0x00]
        );
        assert_eq!(
            &R615EO_CODE[17][44..50],
            &[0xC7, 0x01, 0x50, 0x7C, 0x58, 0x00]
        );
        assert_eq!(&R615EO_CODE[22][15..18], &[0x8B, 0x40, 0x28]);
    }

    #[test]
    fn r615eo_dump_constants_and_globals_are_exact_in_7_dumps() {
        assert_eq!(R615EO_DWORD_729398, [5; 7]);
        assert_eq!(R615EO_DWORD_7419F0, [0; 7]);
        assert_eq!(R615EO_DWORD_682108, [0; 7]);
        assert_eq!(R615EO_DWORD_68C3F4, [0; 7]);
        assert_eq!(R615EO_DWORD_7C3ECC, [75; 7]);
        assert_eq!(R615EO_F32_5963F4_BITS, [0x3C23_D70A; 7]);
        assert_eq!(f32::from_bits(R615EO_F32_5963F4_BITS[0]), 0.01f32);
        assert_eq!(R615EO_DWORD_9ED650, [0; 7]);
        assert_eq!(R615EO_DWORD_68AB04, [0; 7]);
        assert_eq!(R615EO_DWORD_7C3C10, [0; 7]);
        assert_eq!(R615EO_DWORD_7C3E20, [1; 7]);
        assert_eq!(R615EO_DWORD_7C3DC0, [4; 7]);
        assert_eq!(R615EO_DWORD_741BB0, [0; 7]);
        assert_eq!(R615EO_DWORD_741BBC, [0; 7]);
        assert_eq!(R615EO_DWORD_741BAC, [0; 7]);
        assert_eq!(R615EO_DWORD_741BA8, [0; 7]);
        assert_eq!(R615EO_FMT_594666, b"CIRCUIT%d\0");
        assert_eq!(R615EO_FMT_594666_ADDR, 0x0059_4666);
        assert_eq!(R615EO_DEFAULT_9ED650, 0x009E_D650);
        assert_eq!(R615EO_CALLBACK_587900, 0x0058_7900);
        assert_eq!(R615EO_CALLBACK_587C50, 0x0058_7C50);
    }

    #[test]
    fn r615eo_4ab280_clears_66_and_sets_64_unless_mode_is_9() {
        let mut w64 = 0xABCDu16;
        let mut w66 = 0x1234u16;
        assert_eq!(
            r615eo_4ab280(0x1111_0000, R615EO_DWORD_729398[0], &mut w64, &mut w66),
            0x1111_0000
        );
        assert_eq!((w64, w66), (1, 0));
        let mut w64 = 0xABCDu16;
        let mut w66 = 0x1234u16;
        assert_eq!(r615eo_4ab280(0x2222, 9, &mut w64, &mut w66), 0x2222);
        assert_eq!((w64, w66), (0xABCD, 0));
    }

    #[test]
    fn r615eo_4aca30_returns_7_only_when_7419f0_is_nonzero() {
        assert_eq!(r615eo_4aca30(R615EO_DWORD_7419F0[0]), 0);
        assert_eq!(r615eo_4aca30(1), 7);
        assert_eq!(r615eo_4aca30(0xFFFF_FFFF), 7);
    }

    #[test]
    fn r615eo_552050_loops_only_while_x_is_zero_and_probe_nonzero() {
        let events = RefCell::new(Vec::<(u8, u32)>::new());
        let mut xs = [0u32, 0, 5].into_iter();
        let r = r615eo_552050(
            || events.borrow_mut().push((0, 0)),
            || xs.next().unwrap(),
            |a, b| {
                assert_eq!(a, b);
                events.borrow_mut().push((2, a));
                1
            },
        );
        assert_eq!(r, 5);
        assert_eq!(
            *events.borrow(),
            vec![(0, 0), (2, 0), (0, 0), (2, 0), (0, 0), (2, 5)]
        );

        let mut ticks = 0;
        let r = r615eo_552050(
            || ticks += 1,
            || 0,
            |a, b| {
                assert_eq!((a, b), (0, 0));
                0
            },
        );
        assert_eq!((r, ticks), (0, 1));

        let r = r615eo_552050(
            || {},
            || 7,
            |a, b| {
                assert_eq!((a, b), (7, 7));
                1
            },
        );
        assert_eq!(r, 7);
    }

    #[test]
    fn r615eo_4636e0_returns_zero_for_null_a1_else_marks_a2_and_clears_58() {
        let mut b = 0xAAu8;
        let mut f = 0x1234_5678u32;
        assert_eq!(r615eo_4636e0(0, &mut b, &mut f), 0);
        assert_eq!((b, f), (0xAA, 0x1234_5678));
        assert_eq!(r615eo_4636e0(0x1000, &mut b, &mut f), 3);
        assert_eq!((b, f), (1, 0));
        assert_eq!(R615EO_DWORD_682108, [0; 7]);
    }

    #[test]
    fn r615eo_479820_sets_68c3f4_only_for_13_and_forwards_signextended_bx() {
        let seen = Cell::new((0u32, 0u32, 0i32));
        let mut g = 0xDEADu32;
        let r = r615eo_479820(0x100, 0x200, 13, &mut g, |a, b, c| {
            seen.set((a, b, c));
            0x55
        });
        assert_eq!(r, 0x55);
        assert_eq!(g, 1);
        assert_eq!(seen.get(), (0x100, 0x200, 13));

        let mut g = R615EO_DWORD_68C3F4[0];
        let r = r615eo_479820(0x100, 0x200, -32768, &mut g, |a, b, c| {
            seen.set((a, b, c));
            -7
        });
        assert_eq!(r, -7);
        assert_eq!(g, 0);
        assert_eq!(seen.get(), (0x100, 0x200, -32768));
    }

    #[test]
    fn r615eo_486eb0_calls_486e90_then_scales_7c3ecc_by_5963f4() {
        let events = RefCell::new(Vec::<(u8, u32, f32, u32)>::new());
        let r = r615eo_486eb0(
            0x3000,
            R615EO_DWORD_7C3ECC[0],
            |a| events.borrow_mut().push((0, a, 0.0, 0)),
            |a, v, z| events.borrow_mut().push((1, a, v, z)),
        );
        assert_eq!(r, 0);
        let ev = events.borrow();
        assert_eq!(ev.len(), 2);
        assert_eq!((ev[0].0, ev[0].1), (0, 0x3000));
        assert_eq!(
            (ev[1].0, ev[1].1, ev[1].2, ev[1].3),
            (1, 0x3000, 0.75f32, 0)
        );
        assert_eq!(ev[1].2.to_bits(), 0.75f32.to_bits());
        drop(ev);

        let mut got = f32::NAN;
        let r = r615eo_486eb0(1, 100, |_| {}, |_, v, _| got = v);
        assert_eq!(r, 0);
        assert_eq!(got, 1.0f32);
    }

    #[test]
    fn r615eo_494ed0_calls_4948b0_then_4949b0_only_when_sign_bit_clear() {
        let events = RefCell::new(Vec::<(u8, u32)>::new());
        let r = r615eo_494ed0(
            0x4000,
            0x5000,
            0x7F,
            |a| events.borrow_mut().push((0, a)),
            |a| events.borrow_mut().push((1, a)),
        );
        assert_eq!(r, 0);
        assert_eq!(*events.borrow(), vec![(0, 0x5000), (1, 0x4000)]);
        events.borrow_mut().clear();
        let r = r615eo_494ed0(
            0x4000,
            0x5000,
            0x80,
            |a| events.borrow_mut().push((0, a)),
            |a| events.borrow_mut().push((1, a)),
        );
        assert_eq!(r, 0);
        assert_eq!(*events.borrow(), vec![(0, 0x5000)]);
    }

    #[test]
    fn r615eo_550820_defaults_to_9ed650_and_reads_v3_out_or_returns_minus_one() {
        let seen = RefCell::new([0u32; 3]);
        let r = r615eo_550820(
            0,
            0xCAFE,
            0x1234,
            |slot| {
                assert_eq!(slot, R615EO_DEFAULT_9ED650);
                0x7000
            },
            |obj, v3| {
                assert_eq!(obj, 0x7000);
                *seen.borrow_mut() = *v3;
                v3[0] = 0x99;
                0
            },
        );
        assert_eq!(r, 0x99);
        assert_eq!(*seen.borrow(), [0, 0x1234, 0xCAFE]);

        let r = r615eo_550820(
            0x8000,
            1,
            2,
            |slot| {
                assert_eq!(slot, 0x8000);
                0x9000
            },
            |obj, v3| {
                assert_eq!(obj, 0x9000);
                assert_eq!(v3[2], 1);
                1
            },
        );
        assert_eq!(r, -1);

        // Dumped 9ED650 slot is 0 in 7/7 dumps, so the null fallback loads 0.
        let r = r615eo_550820(
            0,
            0,
            0,
            |slot| {
                assert_eq!(slot, R615EO_DEFAULT_9ED650);
                R615EO_DWORD_9ED650[0]
            },
            |obj, _| {
                assert_eq!(obj, 0);
                0
            },
        );
        assert_eq!(r, 0);
    }

    #[test]
    fn r615eo_475e90_parses_circuit_format_and_stores_68ab04() {
        let seen = RefCell::new((0u32, 0u32));
        let mut g = 0x1234i32;
        let r = r615eo_475e90(
            0x5500,
            |s, fmt, out| {
                *seen.borrow_mut() = (s, fmt);
                *out = 7;
                1
            },
            &mut g,
        );
        assert_eq!(r, 5);
        assert_eq!(g, 7);
        assert_eq!(*seen.borrow(), (0x5500, R615EO_FMT_594666_ADDR));
        assert_eq!(R615EO_FMT_594666, b"CIRCUIT%d\0");
    }

    #[test]
    fn r615eo_49e880_sets_both_globals_to_two_or_zero() {
        let mut a = 0xAAAA_AAAAu32;
        let mut b = 0xBBBB_BBBBu32;
        r615eo_49e880(R615EO_DWORD_7C3C10[0], &mut a, &mut b);
        assert_eq!((a, b), (0, 0));
        r615eo_49e880(1, &mut a, &mut b);
        assert_eq!((a, b), (2, 2));
        assert_eq!(R615EO_DWORD_7C3E20, [1; 7]);
        assert_eq!(R615EO_DWORD_7C3DC0, [4; 7]);
    }

    #[test]
    fn r615eo_4b6760_returns_zero_ignoring_three_args() {
        assert_eq!(r615eo_4b6760(0, 0, 0), 0);
        assert_eq!(r615eo_4b6760(0x1234_5678, 0x9ABC_DEF0, -1), 0);
        assert_eq!(r615eo_4b6760(0xFFFF_FFFF, 0xFFFF_FFFF, i16::MIN), 0);
        assert_eq!(R615EO_DIRECT_CALLS[10], &[]);
    }

    #[test]
    fn r615eo_541840_541880_5418c0_dispatch_2_3_4_and_return_a1() {
        let events = RefCell::new(Vec::<(u8, u32, u32)>::new());
        let r = r615eo_541840(
            0xABC,
            |eax, edx| events.borrow_mut().push((0, eax, edx)),
            |eax| events.borrow_mut().push((1, eax, 0)),
        );
        assert_eq!(r, 0xABC);
        assert_eq!(*events.borrow(), vec![(0, 1, 2), (1, 2, 0)]);

        events.borrow_mut().clear();
        let r = r615eo_541880(
            0xDEF,
            |eax, edx| events.borrow_mut().push((0, eax, edx)),
            |eax| events.borrow_mut().push((1, eax, 0)),
        );
        assert_eq!(r, 0xDEF);
        assert_eq!(*events.borrow(), vec![(0, 1, 3), (1, 3, 0)]);

        events.borrow_mut().clear();
        let r = r615eo_5418c0(
            0x123,
            |eax, edx| events.borrow_mut().push((0, eax, edx)),
            |eax| events.borrow_mut().push((1, eax, 0)),
        );
        assert_eq!(r, 0x123);
        assert_eq!(*events.borrow(), vec![(0, 1, 4), (1, 4, 0)]);
    }

    #[test]
    fn r615eo_5529a0_compares_second_word_then_first_word() {
        assert_eq!(r615eo_5529a0([5, 9], [2, 9]), 3);
        assert_eq!(r615eo_5529a0([2, 9], [5, 9]), -3);
        assert_eq!(r615eo_5529a0([0, 10], [0xFFFF, 9]), 1);
        assert_eq!(r615eo_5529a0([0, 9], [0xFFFF, 10]), -1);
        assert_eq!(r615eo_5529a0([0xFFFF, 7], [0, 7]), 65535);
        assert_eq!(r615eo_5529a0([0, 0], [0, 0]), 0);
    }

    #[test]
    fn r615eo_57b0b0_saturates_pairs_and_stores_biased_high_byte() {
        let input: [i16; 8] = [0x1234, 1, 32767, 32767, -32768, -32768, 0, 0];
        let mut out = [0xAAu8; 4];
        r615eo_57b0b0(4, &input, &mut out);
        assert_eq!(out, [0x92, 0xFF, 0x00, 0x80]);
        let mut one = [0u8; 1];
        r615eo_57b0b0(1, &[0x0100, 0x0000], &mut one);
        assert_eq!(one, [0x81]);
    }

    #[test]
    fn r615eo_587a18_fills_20_byte_struct_and_587900_callback() {
        assert_eq!(std::mem::size_of::<R615EO_587A18Out>(), 20);
        let mut out = R615EO_587A18Out {
            field_0: 0xAA,
            field_4: 0xBB,
            field_8: 0xCC,
            index_12: 0xDD,
            half_16: 0xEE,
            pad_18: 0xFF,
        };
        let mut cb = 0u32;
        let mut seen_id = 0u32;
        let r = r615eo_587a18(0x1234_5678, &mut out, &mut cb, 0x10, |id| {
            seen_id = id;
            9
        });
        assert_eq!(r, 0x14);
        assert_eq!(seen_id, 0x1234_5678);
        assert_eq!(
            (
                out.field_0,
                out.field_4,
                out.field_8,
                out.index_12,
                out.half_16,
                out.pad_18
            ),
            (0, 0xFFFF_FFFF, 0, 9, 8, 0)
        );
        assert_eq!(cb, R615EO_CALLBACK_587900);

        let mut out = out;
        let mut cb = 0u32;
        let r = r615eo_587a18(0, &mut out, &mut cb, 0xFFFF_FFFF, |_| 0);
        assert_eq!(r, 20);
        assert_eq!(out.half_16, 0xFFFF);
        assert_eq!(cb, 0x0058_7900);
    }

    #[test]
    fn r615eo_587d38_fills_28_byte_struct_and_587c50_callback() {
        assert_eq!(std::mem::size_of::<R615EO_587D38Out>(), 28);
        let mut out = R615EO_587D38Out {
            field_0: 0,
            field_4: 0,
            field_8: 0,
            field_c: 0,
            field_10: 0,
            field_14: 0,
            field_18: 0,
        };
        let mut cb = 0u32;
        let r = r615eo_587d38(0x1000, 0x40, &mut out, &mut cb);
        assert_eq!(r, 0x1C);
        assert_eq!(
            (
                out.field_0,
                out.field_4,
                out.field_8,
                out.field_c,
                out.field_10,
                out.field_14,
                out.field_18
            ),
            (1, 0, 0, 0x1040, 0x42, 0x1000, 0x40)
        );
        assert_eq!(cb, R615EO_CALLBACK_587C50);
    }

    #[test]
    fn r615eo_4b3520_zeroes_four_globals_and_returns_a1() {
        let (mut a, mut b, mut c, mut d) = (1u32, 2, 3, 4);
        assert_eq!(
            r615eo_4b3520(0xFEED, &mut a, &mut b, &mut c, &mut d),
            0xFEED
        );
        assert_eq!((a, b, c, d), (0, 0, 0, 0));
        assert_eq!(
            (
                R615EO_DWORD_741BB0[0],
                R615EO_DWORD_741BBC[0],
                R615EO_DWORD_741BAC[0],
                R615EO_DWORD_741BA8[0]
            ),
            (0, 0, 0, 0)
        );
    }

    #[test]
    fn r615eo_511620_calls_six_steps_in_order_and_returns_last() {
        let events = RefCell::new(Vec::<(u8, u32)>::new());
        let r = r615eo_511620(
            0x1111,
            |a| events.borrow_mut().push((0, a)),
            || events.borrow_mut().push((1, 0)),
            || events.borrow_mut().push((2, 0)),
            || events.borrow_mut().push((3, 0)),
            || {
                events.borrow_mut().push((4, 0));
                0xABC
            },
            |eax, edx| {
                events.borrow_mut().push((5, eax));
                events.borrow_mut().push((6, edx));
                0x777
            },
        );
        assert_eq!(r, 0x777);
        assert_eq!(
            *events.borrow(),
            vec![
                (0, 0x1111),
                (1, 0),
                (2, 0),
                (3, 0),
                (4, 0),
                (5, 0xABC),
                (6, 1)
            ]
        );
    }

    #[test]
    fn r615eo_519100_maps_minus_one_to_null_and_calls_inet_ntoa_otherwise() {
        let events = RefCell::new(Vec::<(u8, u32)>::new());
        let r = r615eo_519100(
            0xFFFF_FFFF,
            |a| {
                events.borrow_mut().push((0, a));
                0xDEAD
            },
            |s| {
                events.borrow_mut().push((1, s));
                0x42
            },
        );
        assert_eq!(r, 0x42);
        assert_eq!(*events.borrow(), vec![(1, 0)]);

        events.borrow_mut().clear();
        let r = r615eo_519100(
            0x0102_0304,
            |a| {
                assert_eq!(a, 0x0102_0304);
                events.borrow_mut().push((0, a));
                0x5555
            },
            |s| {
                assert_eq!(s, 0x5555);
                events.borrow_mut().push((1, s));
                0x77
            },
        );
        assert_eq!(r, 0x77);
        assert_eq!(*events.borrow(), vec![(0, 0x0102_0304), (1, 0x5555)]);
    }

    #[test]
    fn r615eo_416550_calls_413330_twice_with_0_0_and_0_2() {
        let events = RefCell::new(Vec::<(u32, u32, u32, u32)>::new());
        let r = r615eo_416550(0x2222, 0xCAFE, |eax, edx, ecx, ebx| {
            events.borrow_mut().push((eax, edx, ecx, ebx));
            if edx == 0 {
                0xBEEF
            } else {
                0
            }
        });
        assert_eq!(r, 0x2222);
        assert_eq!(*events.borrow(), vec![(0, 0, 0xCAFE, 0), (0, 2, 0xBEEF, 0)]);
    }

    #[test]
    fn r615eo_4318e0_walks_plus_28_chain_until_stricmp_or_null() {
        let visited = RefCell::new(Vec::<u32>::new());
        let next = |node: u32| -> u32 {
            visited.borrow_mut().push(node);
            match node {
                0x100 => 0x200,
                0x200 => 0x300,
                0x300 => 0,
                _ => panic!("unexpected node {node:#x}"),
            }
        };
        let r = r615eo_4318e0(0xAA, 0x100, next, |a, b| {
            assert_eq!(a, 0xAA);
            if b == 0x200 {
                0
            } else {
                1
            }
        });
        assert_eq!(r, 0x200);
        assert_eq!(*visited.borrow(), vec![0x100]);

        let visited = RefCell::new(Vec::<u32>::new());
        let next = |node: u32| -> u32 {
            visited.borrow_mut().push(node);
            if node == 0x100 {
                0x200
            } else {
                0
            }
        };
        let r = r615eo_4318e0(0xAA, 0x100, next, |_, _| 1);
        assert_eq!(r, 0);
        assert_eq!(*visited.borrow(), vec![0x100, 0x200]);

        let r = r615eo_4318e0(
            0xAA,
            0x500,
            |node| {
                assert_eq!(node, 0x500);
                0
            },
            |_, _| panic!("stricmp must not be called for a null link"),
        );
        assert_eq!(r, 0);
    }
}
