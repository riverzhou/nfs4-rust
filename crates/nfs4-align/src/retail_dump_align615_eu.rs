//! Round 615 Batch EU -- dump-numeric alignment of 14 functions (77..81 B).
//!
//! Evidence: dumped code bytes, direct `call rel32` targets, indirect import
//! slots, immediates and data globals come from the seven sparse read-only
//! dumps (`pairfinal`, `gstatecheck`, `gstatecheck2`, `inputlive`,
//! `inputlive2`, `dialog`, `pause`) read through `tools/research/dump_align_kit.py`
//! (ranges sidecars, never indexed by VA).  All 14 bodies are byte-identical in
//! 7/7 dumps (`kit.code_pin(ea,size)`).  No image or perceptual metric is used.
//!
//! Hex-Rays in `re/decompiled/all/` loses several live registers in this batch;
//! the dumped instruction stream is the authority.  In particular:
//!   * sub_42E510's loop starts at EDX=0 (`xor edx,edx;` 54AFF0 preserves EDX).
//!   * sub_438BD0 returns the last loop index 3 in EAX (not the whole table).
//!   * sub_450190's printf arguments are `(dest, "%04d.%s", dword[a1+4], "DAM")`.
//!   * sub_4518E0 compares `stricmp_(eax=a2+4, edx=a1)` and reuses live ECX(a3)
//!     for the iterator calls.
//!   * sub_452380 passes live ECX/EDX from 4510C0 to 451300 and keeps EBX=0.
//!   * sub_46CE10 returns the second window() result only when 8287C0 bit 0 is 1;
//!     otherwise the clearwindow() result replaces it.
//!   * sub_5656D4 calls 565774(EAX=a1, EDX=0, EBX=0), 565598(EAX=slot, EDX=256),
//!     then [9F041C](), stores byte[slot]=0, then [9F0414](EAX=a1).
//!   * sub_568900 is a 64-bit low/high add with unsigned low carry.
//!
//! | # | EA | size | dumped shape |
//! |---|---|---|---|
//! | 1 | 0x0042E510 | 77 | 54A5F0(0); 420470(ECX); 54AFF0(); 54A5F0(eax=0..119); if 5CF094: 42E750; return 429D70() |
//! | 2 | 0x00438BD0 | 77 | [655A50]=0; [655A4C]=0x1234; [655A54+80*i]=-1 i=0..3; return 3 |
//! | 3 | 0x00450190 | 77 | 450120(eax=0,edx=a2); strrchr(a2,0x5c)+1; sprintf(dest,"%04d.%s",[a1+4],"DAM"); return 1 |
//! | 4 | 0x004518E0 | 78 | cursor scan: 4515A0; while hit: stricmp(a2+4,a1)==0 ->1; 451750; else 0 |
//! | 5 | 0x00452380 | 78 | 4510C0(&a1,&a2,scratch,ebx=0); if nonzero ->1; scratch={a1,a2}; return 451300(scratch, live ECX/EDX) |
//! | 6 | 0x0046CE10 | 78 | window(2); if a2 flush; 46CA20; if a1 pageflip; window(2); if !(8287C0&1) clear; return EAX |
//! | 7 | 0x0049DEE0 | 78 | 46D730(...); if 729284: *a2=49DE40(*a2); *a4=49DE90(*a4); return *a4 |
//! | 8 | 0x0052C4A0 | 78 | if 7C4BEC>1: for i<7C4D44: if dword[7C4DC8+112*i]!=0 return 1; return 0 |
//! | 9 | 0x00431DA0 | 79 | head=[a1+4]; follow +0x28; for each non-null tail node: zero size at +0x20 ->0 else sum; return sum |
//! | 10 | 0x00477540 | 79 | search 68BE08[0..68AB0C] for a1 ->68AB08=i; result=68BE08[68AB08]; [7C4CE0]=result; return result |
//! | 11 | 0x005656D4 | 79 | slot=9F55AC+3556*a1; 565774(a1,0); 565598(slot,256); [9F041C](); byte[slot]=0; [9F0414](a1); return 0 |
//! | 12 | 0x005251C0 | 80 | [87EE74]=0; [87EE5C]=0; 54B010([87EE44],edx=0); if [87EE68]: 54B010([87EE64],EDX); [87EE68]=EDX; if a1: [87EE80]=1; return EAX |
//! | 13 | 0x00568900 | 80 | dst[0]=a2+a4; dst[1]=a3+a5+(a2>dst[0]); return dst (64-bit add) |
//! | 14 | 0x00412240 | 81 | byte[a1+0x69c]&=0xFE; for i<661A7C: if 41E620(a1,661C48[i])!=0 { |=1; return a1 }; return i |
//!
//! `R615EU_*_SNAPSHOT` constants are the exact values observed in the dumps;
//! globals such as 655A50/655A54/7C4CE0 are later overwritten by other game
//! code after the modelled call, so tests use both the snapshot values and
//! local synthetic buffers for the write paths.

#![allow(dead_code)]

/// Dump order used by every `R615EU_*` per-dump array.
pub const R615EU_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// Entry EA, body size, SHA-256 and FNV-1a of the dumped code bytes (identical 7/7).
pub const R615EU_EAS: [u32; 14] = [
    0x0042E510, 0x00438BD0, 0x00450190, 0x004518E0, 0x00452380, 0x0046CE10, 0x0049DEE0, 0x0052C4A0,
    0x00431DA0, 0x00477540, 0x005656D4, 0x005251C0, 0x00568900, 0x00412240,
];
pub const R615EU_SIZES: [u16; 14] = [77, 77, 77, 78, 78, 78, 78, 78, 79, 79, 79, 80, 80, 81];

pub const R615EU_CODE_SHA256: [&str; 14] = [
    "0d060b9fa4b0d06bc6f38d1c1d4cb357da9695c29ba4a2700cc9d323275fac59",
    "450892220caac2ab2edafa3c460ba16a809fc30a52178edeafbebaabfcd4c9a5",
    "e34731b744e3d71295f55752fa152d6ffb8adb48049cd8573afae136b36dc77b",
    "a74b0290cd6a6b223ae71ca9715c4c8fff7ffeb8b61c8cf37d5903ba86b2b539",
    "9177641cbfe7884061ba5050fb942fcb2d601b65e6fe1252f20adc1e14aa482e",
    "9e6d003120a73ebcdb25f7ac8bf655635393cb302c343816d2c8b23f02d627da",
    "c738cab265c115836e632dea057104e8f1943892b40256fb734eadc2290c0992",
    "3f5bff3280f6a4cd2acf15a214336ad2e8b1e570cd462a07e73e859fb230bed8",
    "70e7728c70d5ae482c7ee467a9f84718750edb111f2ae4520dc72fb99cdab4f3",
    "13cf9b7a0b17929107bede530321d0bf1308a187f6ffa6cbc52d705f5c48516e",
    "31ed7ba07f0a497a25ba44e8d614380f5af8c4b6bc00ebccda4c6b593c206b2d",
    "f5658ddbd2e5dd37d2ed3c083971d5d5de2ae6b931e6a7ae30fd5afb5a20fc0a",
    "c8ff60bfff786cac40f407e2c1777b00a071be621003d93e7234f681a3570d0b",
    "c355795f5df83a88a3ec3c30eb7783b4275407f773114fe1aa0769acca9fe416",
];

pub const R615EU_CODE_FNV64: [u64; 14] = [
    0x32C67655414D7935,
    0x1B4DBE8FB3746C41,
    0xE501BF14C54A4F36,
    0x37E92603073D24C9,
    0x46B8D7059F9D4FFF,
    0xB1D86AEA0239900B,
    0xB44E204F98666371,
    0x63BF577FE4282898,
    0x377BE1298DFFF99F,
    0xCDA0119B287D24BB,
    0xFA8A943917A48024,
    0x6A261009ADC47506,
    0xE339CA476008C10D,
    0xB2E7245D8E4CAAAF,
];

/// Dumped body per EA (7/7 identical; pairfinal hex shown in facts_eu.json).
pub const R615EU_CODE: [&[u8]; 14] = [
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x31, 0xC0, 0xE8, 0xD2, 0xC0, 0x11, 0x00, 0xE8,
        0x4D, 0x1F, 0xFF, 0xFF, 0x31, 0xD2, 0xE8, 0xC6, 0xCA, 0x11, 0x00, 0x89, 0x55, 0xFC, 0xEB,
        0x06, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x78, 0x7D, 0x0A, 0x8B, 0x45,
        0xFC, 0xE8, 0xAD, 0xC0, 0x11, 0x00, 0xEB, 0xEA, 0x80, 0x3D, 0x94, 0xF0, 0x5C, 0x00, 0x00,
        0x74, 0x05, 0xE8, 0xFD, 0x01, 0x00, 0x00, 0xE8, 0x18, 0xB8, 0xFF, 0xFF, 0x89, 0xEC, 0x5D,
        0x5A, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x31, 0xC9, 0xBA, 0x34, 0x12, 0x00, 0x00,
        0x89, 0x0D, 0x50, 0x5A, 0x65, 0x00, 0x89, 0x15, 0x4C, 0x5A, 0x65, 0x00, 0x89, 0x4D, 0xFC,
        0xEB, 0x06, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x04, 0x7D, 0x1B, 0x8B,
        0x55, 0xFC, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1, 0xE0, 0x04, 0xC7,
        0x80, 0x54, 0x5A, 0x65, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xEB, 0xD9, 0x89, 0xEC, 0x5D, 0x5A,
        0x59, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x8B, 0x55, 0xF8,
        0x31, 0xC0, 0xE8, 0x7A, 0xFF, 0xFF, 0xFF, 0x8B, 0x45, 0xF8, 0xBA, 0x5C, 0x00, 0x00, 0x00,
        0xE8, 0x6D, 0x83, 0x0F, 0x00, 0x40, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xF4, 0x68, 0xB8, 0x06,
        0x5B, 0x00, 0x8B, 0x50, 0x04, 0x52, 0x68, 0xAE, 0x34, 0x59, 0x00, 0x8B, 0x45, 0xFC, 0x50,
        0xE8, 0xAF, 0x5C, 0x0F, 0x00, 0x83, 0xC4, 0x10, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC,
        0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x8B, 0x55, 0xF4,
        0x8D, 0x45, 0xFC, 0xE8, 0xA9, 0xFC, 0xFF, 0xFF, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00,
        0x74, 0x28, 0x8B, 0x55, 0xF0, 0x8B, 0x45, 0xF4, 0x83, 0xC0, 0x04, 0xE8, 0x72, 0x5C, 0x0F,
        0x00, 0x85, 0xC0, 0x75, 0x09, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3, 0x8B,
        0x55, 0xF4, 0x8D, 0x45, 0xFC, 0xE8, 0x2A, 0xFE, 0xFF, 0xFF, 0xEB, 0xCF, 0x31, 0xC0, 0x89,
        0xEC, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x18, 0x89, 0x45, 0xFC, 0x89, 0x55, 0xF4, 0x8D,
        0x4D, 0xE8, 0x8D, 0x55, 0xF4, 0x8D, 0x45, 0xFC, 0x31, 0xDB, 0xE8, 0x22, 0xED, 0xFF, 0xFF,
        0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x74, 0x07, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xEB,
        0x1A, 0x8B, 0x45, 0xFC, 0x89, 0x45, 0xE8, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xEC, 0x8D, 0x45,
        0xE8, 0xE8, 0x3E, 0xEF, 0xFF, 0xFF, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0xEC, 0x5D,
        0x59, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x6A, 0x02,
        0xFF, 0x15, 0xDC, 0x7F, 0x9E, 0x00, 0x83, 0x7D, 0xFC, 0x00, 0x74, 0x06, 0xFF, 0x15, 0xF0,
        0x7F, 0x9E, 0x00, 0xE8, 0xEA, 0xFB, 0xFF, 0xFF, 0x83, 0x7D, 0xF8, 0x00, 0x74, 0x06, 0xFF,
        0x15, 0xE0, 0x7F, 0x9E, 0x00, 0x6A, 0x02, 0xFF, 0x15, 0xDC, 0x7F, 0x9E, 0x00, 0xF6, 0x05,
        0xC0, 0x87, 0x82, 0x00, 0x01, 0x75, 0x06, 0xFF, 0x15, 0x10, 0x80, 0x9E, 0x00, 0x89, 0xEC,
        0x5D, 0x59, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x89, 0x5D, 0xF8,
        0x89, 0x4D, 0xFC, 0x8B, 0x4D, 0xFC, 0x8B, 0x5D, 0xF8, 0x8B, 0x55, 0xF4, 0x8B, 0x45, 0xF0,
        0xE8, 0x2D, 0xF8, 0xFC, 0xFF, 0x83, 0x3D, 0x84, 0x92, 0x72, 0x00, 0x00, 0x74, 0x1E, 0x8B,
        0x45, 0xF4, 0x8B, 0x00, 0xE8, 0x2A, 0xFF, 0xFF, 0xFF, 0x8B, 0x55, 0xF4, 0x89, 0x02, 0x8B,
        0x45, 0xF8, 0x8B, 0x00, 0xE8, 0x6B, 0xFF, 0xFF, 0xFF, 0x8B, 0x55, 0xF8, 0x89, 0x02, 0x89,
        0xEC, 0x5D, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x83, 0x3D, 0xEC, 0x4B, 0x7C, 0x00, 0x01,
        0x7E, 0x35, 0x31, 0xC9, 0x89, 0x4D, 0xFC, 0xEB, 0x06, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0x3B, 0x05, 0x44, 0x4D, 0x7C, 0x00, 0x7D, 0x1D, 0x8B, 0x45, 0xFC, 0xC1,
        0xE0, 0x04, 0x89, 0xC2, 0xC1, 0xE0, 0x03, 0x29, 0xD0, 0x83, 0xB8, 0xC8, 0x4D, 0x7C, 0x00,
        0x00, 0x74, 0xD9, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x02, 0x31, 0xC0, 0x89, 0xEC, 0x5D,
        0x5A, 0x59, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x31, 0xD2, 0x89, 0x55, 0xFC,
        0x8B, 0x45, 0xF4, 0x8B, 0x40, 0x04, 0x8B, 0x40, 0x28, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8,
        0x00, 0x74, 0x26, 0x83, 0x7D, 0xF8, 0x00, 0x74, 0x14, 0x8B, 0x45, 0xF8, 0x83, 0x78, 0x20,
        0x00, 0x74, 0x0B, 0x8B, 0x45, 0xF8, 0x8B, 0x40, 0x20, 0x01, 0x45, 0xFC, 0xEB, 0x07, 0x31,
        0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0x8B, 0x45, 0xF8, 0xEB, 0xCE, 0x8B, 0x45, 0xFC, 0x89,
        0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x31, 0xD2, 0x89, 0x55, 0xFC,
        0xEB, 0x06, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x3B, 0x05, 0x0C, 0xAB,
        0x68, 0x00, 0x7D, 0x17, 0x8B, 0x55, 0xFC, 0x8B, 0x45, 0xF8, 0x3B, 0x04, 0x95, 0x08, 0xBE,
        0x68, 0x00, 0x75, 0xE0, 0x8B, 0x45, 0xFC, 0xA3, 0x08, 0xAB, 0x68, 0x00, 0xA1, 0x08, 0xAB,
        0x68, 0x00, 0x8B, 0x04, 0x85, 0x08, 0xBE, 0x68, 0x00, 0xA3, 0xE0, 0x4C, 0x7C, 0x00, 0x89,
        0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x57, 0x89, 0xC6, 0xC1, 0xE0, 0x02, 0x89, 0xC2, 0xC1, 0xE0, 0x03,
        0x29, 0xD0, 0x89, 0xC2, 0xC1, 0xE0, 0x07, 0xBF, 0xAC, 0x55, 0x9F, 0x00, 0x29, 0xD0, 0x31,
        0xDB, 0x01, 0xC7, 0x31, 0xD2, 0x89, 0xF0, 0xE8, 0x76, 0x00, 0x00, 0x00, 0xBA, 0x00, 0x01,
        0x00, 0x00, 0x89, 0xF8, 0xE8, 0x8E, 0xFE, 0xFF, 0xFF, 0xFF, 0x15, 0x1C, 0x04, 0x9F, 0x00,
        0x89, 0xF0, 0xC6, 0x07, 0x00, 0xFF, 0x15, 0x14, 0x04, 0x9F, 0x00, 0x31, 0xC0, 0x5F, 0x5E,
        0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x31, 0xD2, 0xA1, 0x44, 0xEE,
        0x87, 0x00, 0x89, 0x15, 0x74, 0xEE, 0x87, 0x00, 0x89, 0x15, 0x5C, 0xEE, 0x87, 0x00, 0xE8,
        0x2E, 0x5E, 0x02, 0x00, 0x83, 0x3D, 0x68, 0xEE, 0x87, 0x00, 0x00, 0x74, 0x10, 0xA1, 0x64,
        0xEE, 0x87, 0x00, 0xE8, 0x1B, 0x5E, 0x02, 0x00, 0x89, 0x15, 0x68, 0xEE, 0x87, 0x00, 0x83,
        0x7D, 0xFC, 0x00, 0x74, 0x0A, 0xC7, 0x05, 0x80, 0xEE, 0x87, 0x00, 0x01, 0x00, 0x00, 0x00,
        0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x52, 0x57, 0x83, 0xEC, 0x08, 0x89, 0xF2, 0x8B, 0x44, 0x24, 0x18, 0x03, 0x44, 0x24,
        0x20, 0x8B, 0x5C, 0x24, 0x24, 0x89, 0x04, 0x24, 0x8B, 0x44, 0x24, 0x1C, 0x01, 0xD8, 0x8B,
        0x74, 0x24, 0x18, 0x89, 0x44, 0x24, 0x04, 0x3B, 0x34, 0x24, 0x77, 0x11, 0x89, 0xE6, 0x89,
        0xD7, 0xA5, 0xA5, 0x89, 0xD0, 0x83, 0xC4, 0x08, 0x5F, 0x5A, 0x5B, 0xC2, 0x10, 0x00, 0xFF,
        0x44, 0x24, 0x04, 0x89, 0xE6, 0x89, 0xD7, 0xA5, 0xA5, 0x89, 0xD0, 0x83, 0xC4, 0x08, 0x5F,
        0x5A, 0x5B, 0xC2, 0x10, 0x00,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x80, 0xA0,
        0x9C, 0x06, 0x00, 0x00, 0xFE, 0x31, 0xD2, 0x89, 0x55, 0xFC, 0xEB, 0x06, 0x8B, 0x45, 0xFC,
        0xFF, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x3B, 0x05, 0x7C, 0x1A, 0x66, 0x00, 0x7D, 0x20, 0x8B,
        0x45, 0xFC, 0x8B, 0x14, 0x85, 0x48, 0x1C, 0x66, 0x00, 0x8B, 0x45, 0xF8, 0xE8, 0xA2, 0xC3,
        0x00, 0x00, 0x85, 0xC0, 0x74, 0xD9, 0x8B, 0x45, 0xF8, 0x80, 0x88, 0x9C, 0x06, 0x00, 0x00,
        0x01, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
];

// ---------------------------------------------------------------------------
// Dump observations (7 dumps in R615EU_DUMPS order).
// ---------------------------------------------------------------------------

/// byte[0x005CF094]: 1 in six snapshots, 0 in dialog.
pub const R615EU_BYTE_5CF094: [u8; 7] = [1, 1, 1, 1, 1, 0, 1];
/// byte[0x008287C0]: 8 in all seven snapshots; bit 0 is clear.
pub const R615EU_BYTE_8287C0: [u8; 7] = [8, 8, 8, 8, 8, 8, 8];
/// dword[0x00655A50] after later game code; 2 in six, 0 in dialog.
pub const R615EU_DWORD_655A50_SNAPSHOT: [u32; 7] = [2, 2, 2, 2, 2, 0, 2];
/// dword[0x00655A4C]: 4660 (0x1234) in six snapshots, 0 in dialog.
pub const R615EU_DWORD_655A4C_SNAPSHOT: [u32; 7] = [4660, 4660, 4660, 4660, 4660, 0, 4660];
/// dword[0x00655A54 + 80*i] for i=0..3 after later writes: first two slots
/// became 16, last two stay -1 in six snapshots; dialog is all zero.
pub const R615EU_DWORD_655A54_SLOTS: [[u32; 4]; 7] = [
    [16, 16, u32::MAX, u32::MAX],
    [16, 16, u32::MAX, u32::MAX],
    [16, 16, u32::MAX, u32::MAX],
    [16, 16, u32::MAX, u32::MAX],
    [16, 16, u32::MAX, u32::MAX],
    [0, 0, 0, 0],
    [16, 16, u32::MAX, u32::MAX],
];
/// dword[0x00655A60] = 133 in six snapshots (0 in dialog); 0x85 used in a test vector.
pub const R615EU_DWORD_655A60: [u32; 7] = [133, 133, 133, 133, 133, 0, 133];
/// dword[0x007C4BEC]: 0 in all seven snapshots.
pub const R615EU_DWORD_7C4BEC: [i32; 7] = [0; 7];
/// dword[0x007C4D44]: 8 in all seven snapshots.
pub const R615EU_DWORD_7C4D44: [i32; 7] = [8; 7];
/// dword[0x007C4DC8 + 112*i] for i=0..7: all zero in all seven snapshots.
pub const R615EU_DWORD_7C4DC8_FIELDS: [[u32; 8]; 7] = [[0; 8]; 7];
/// dword[0x00729284]: 1 in six snapshots, 0 in dialog.
pub const R615EU_DWORD_729284: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
/// dword[0x0068AB0C], dword[0x0068AB08]: zero in all seven snapshots.
pub const R615EU_DWORD_68AB0C: [i32; 7] = [0; 7];
pub const R615EU_DWORD_68AB08: [i32; 7] = [0; 7];
/// dword[0x0068BE08 + 4*i] for i=0..3: zero in all seven snapshots.
pub const R615EU_DWORD_68BE08_FIRST4: [[u32; 4]; 7] = [[0; 4]; 7];
/// dword[0x007C4CE0]: 1 in all seven snapshots (written after this function).
pub const R615EU_DWORD_7C4CE0_SNAPSHOT: [u32; 7] = [1; 7];
/// dword[0x00661A7C]: zero in all seven snapshots.
pub const R615EU_DWORD_661A7C: [i32; 7] = [0; 7];
/// dword[0x00661C48 + 4*i] for i=0..3: zero in all seven snapshots.
pub const R615EU_DWORD_661C48_FIRST4: [[u32; 4]; 7] = [[0; 4]; 7];
/// dword[0x005B0718 + 4*i] for i=0..3: [1,2,2,2] in all seven snapshots.
pub const R615EU_DWORD_5B0718: [u32; 4] = [1, 2, 2, 2];
/// dword[0x0087EE44/5C/64/68/74/80] in that order: zero in all snapshots.
pub const R615EU_DWORD_87EE_SNAPSHOT: [[u32; 6]; 7] = [[0; 6]; 7];
/// Dumped ASCII constants used by sub_450190 and the name scanner tests.
pub const R615EU_STR_5934AE: &str = "%04d.%s";
pub const R615EU_STR_5B06B8: &str = "DAM";
/// First dword of the 3556-byte slots at 0x9F55AC across snapshots.
pub const R615EU_BYTE_9F55AC_FIRST: [u8; 7] = [1, 1, 1, 1, 1, 0, 1];
/// First four dwords of the 0x9F55AC record in pairfinal (the slot payload).
pub const R615EU_DWORD_9F55AC_RECORD0: [u32; 4] = [0x32070701, 0xFFFF0707, 0x00000002, 0x063B0980];
/// Dumped values of the two function-pointer slots.
pub const R615EU_PTR_9F041C: [u32; 7] = [0x0057B280; 7];
pub const R615EU_PTR_9F0414: [u32; 7] = [0x00564E04; 7];
/// Dumped values of the THRASH import slots (ASLR-dependent pointers, non-null).
pub const R615EU_PTR_9E7FDC: [u32; 7] = [
    0x71291CB0, 0x734E2420, 0x734E2420, 0x734E2420, 0x734E2420, 0x73201A20, 0x73201A20,
];
pub const R615EU_PTR_9E7FF0: [u32; 7] = [
    0x712914C0, 0x734E1C20, 0x734E1C20, 0x734E1C20, 0x734E1C20, 0x73201230, 0x73201230,
];
pub const R615EU_PTR_9E7FE0: [u32; 7] = [
    0x71291740, 0x734E1EA0, 0x734E1EA0, 0x734E1EA0, 0x734E1EA0, 0x732014B0, 0x732014B0,
];
pub const R615EU_PTR_9E8010: [u32; 7] = [
    0x712211D0, 0x734711D0, 0x734711D0, 0x734711D0, 0x734711D0, 0x731911D0, 0x731911D0,
];

/// Six globals touched by sub_5251C0, zero in all seven snapshots.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R615euGlobals87ee {
    pub dword_87ee44: u32,
    pub dword_87ee5c: u32,
    pub dword_87ee64: u32,
    pub dword_87ee68: u32,
    pub dword_87ee74: u32,
    pub dword_87ee80: u32,
}

// ---------------------------------------------------------------------------
// Function bodies (EA order).
// ---------------------------------------------------------------------------

/// `sub_42E510`: the first `54A5F0` takes EAX=0; `420470` is __thiscall and
/// receives the preserved entry ECX; `54AFF0` re-fills the 32-slot table
/// without changing ECX/EDX (EDX was zeroed at +19 and restored at its tail);
/// the loop then calls `54A5F0(eax=i)` for i=0..119.  If byte[0x5CF094] is
/// non-zero it calls `42E750`; the function returns `429D70()`'s EAX.
/// `tick_54a5f0` receives `(eax, ecx)` for the initial call and all 120 loop
/// iterations.  `54A5F0` pushes/pops both registers so ECX stays `ecx_entry`.
pub fn r615eu_42e510(
    ecx_entry: u32,
    flag_5cf094: bool,
    mut tick_54a5f0: impl FnMut(u32, u32),
    mut call_420470: impl FnMut(u32),
    mut call_54aff0: impl FnMut(),
    mut extra_42e750: impl FnMut(),
    finish_429d70: impl FnOnce() -> i32,
) -> i32 {
    tick_54a5f0(0, ecx_entry);
    call_420470(ecx_entry);
    call_54aff0();
    for i in 0..120 {
        tick_54a5f0(i, ecx_entry);
    }
    if flag_5cf094 {
        extra_42e750();
    }
    finish_429d70()
}

/// `sub_438BD0`: [655A50]=0; [655A4C]=0x1234; for i=0..3 write -1 to
/// dword[655A54 + (i*4 + i)*16] = dword[655A54 + 80*i].  The loop counter
/// exits at 4 after EAX was loaded with the previous value 3, so EAX=3.
pub fn r615eu_438bd0(g50: &mut u32, g4c: &mut u32, table: &mut [u32; 80]) -> i32 {
    *g50 = 0;
    *g4c = 0x1234;
    for i in 0..4 {
        table[20 * i] = u32::MAX;
    }
    3
}

/// `sub_450190`: calls `450120(eax=0, edx=a2)` to fill the buffer, finds the
/// last '\\' via strrchr_(edx=0x5c) and increments the returned pointer, then
/// `sprintf(dest, "%04d.%s", dword[a1+4], "DAM")` and returns 1.
pub fn r615eu_450190(
    field_at_a1_plus_4: i32,
    path: &mut String,
    mut fill_450120: impl FnMut(u32, &mut String),
) -> i32 {
    fill_450120(0, path);
    let slash = path.rfind('\\').expect("strrchr_ returned null");
    let dest = slash + 1;
    let formatted = format!("{:04}.{}", field_at_a1_plus_4, R615EU_STR_5B06B8);
    path.replace_range(dest.., &formatted);
    1
}

/// `sub_4518E0`: first `4515A0(&cursor, a2, a3)`; while non-zero compare
/// `stricmp_(eax=a2+4, edx=a1)` with ASCII-only case folding; equal -> 1.
/// Otherwise `451750(&cursor, a2, ecx=a3)` (stricmp leaves ECX=entry a3).
/// Returns 0 when the iterator reports no more entries.
pub fn r615eu_4518e0(
    target: &str,
    a2: u32,
    a3: u32,
    mut first_4515a0: impl FnMut(&mut u32, u32, u32) -> u32,
    mut name_at_a2_plus_4: impl FnMut(u32) -> String,
    mut next_451750: impl FnMut(&mut u32, u32, u32) -> u32,
) -> i32 {
    let mut cursor = 0u32;
    let mut current = first_4515a0(&mut cursor, a2, a3);
    while current != 0 {
        if name_at_a2_plus_4(a2.wrapping_add(4)).eq_ignore_ascii_case(target) {
            return 1;
        }
        current = next_451750(&mut cursor, a2, a3);
    }
    0
}

/// `sub_452380`: 4510C0(EAX=&key, EDX=&value, ECX=&scratch, EBX=0).  The
/// lookup closure receives all four arguments and returns `(EAX, ECX, EDX)`.
/// Non-zero EAX -> 1.  Otherwise scratch[0]=key, scratch[1]=value and
/// 451300(EAX=&scratch) receives the live ECX/EDX left by 4510C0.
pub fn r615eu_452380(
    a1: i32,
    a2: i32,
    mut lookup_4510c0: impl FnMut(&mut i32, &mut i32, &mut [i32; 3], u32) -> (i32, i32, i32),
    mut append_451300: impl FnMut(&mut [i32; 3], i32, i32) -> i32,
) -> i32 {
    let mut key = a1;
    let mut value = a2;
    let mut scratch = [0i32; 3];
    let (found, live_ecx, live_edx) = lookup_4510c0(&mut key, &mut value, &mut scratch, 0);
    if found != 0 {
        return 1;
    }
    scratch[0] = key;
    scratch[1] = value;
    append_451300(&mut scratch, live_ecx, live_edx)
}

/// `sub_46CE10`: window(2); if a2 != 0 flushwindow(); always 46CA20();
/// if a1 != 0 pageflip(); window(2); if bit 0 of byte[0x8287C0] is clear
/// call 9E8010 and return its EAX, otherwise return the second window EAX.
pub fn r615eu_46ce10(
    a1: u32,
    a2: u32,
    byte_8287c0: u8,
    mut call_9e7fdc_window: impl FnMut(u32) -> u32,
    mut call_9e7ff0_flush: impl FnMut(),
    mut call_46ca20_mid: impl FnMut(),
    mut call_9e7fe0_pageflip: impl FnMut(),
    mut call_9e8010_clear: impl FnMut() -> u32,
) -> u32 {
    let _ = call_9e7fdc_window(2);
    if a2 != 0 {
        call_9e7ff0_flush();
    }
    call_46ca20_mid();
    if a1 != 0 {
        call_9e7fe0_pageflip();
    }
    let result = call_9e7fdc_window(2);
    if byte_8287c0 & 1 == 0 {
        call_9e8010_clear()
    } else {
        result
    }
}

/// `sub_49DEE0`: call 46D730(a1, a2, a3, a4).  If dword[0x729284] != 0,
/// replace *a2 = 49DE40(*a2), then *a4 = 49DE90(*a4) and return the latter;
/// otherwise return 46D730's result.  The two scale closures receive EAX=*a2
/// and EAX=*a4 exactly as the dumped calls do.
pub fn r615eu_49dee0(
    a1: u32,
    a2: &mut i32,
    a3: u32,
    a4: &mut i32,
    dword_729284: u32,
    mut call_46d730: impl FnMut(u32, &mut i32, u32, &mut i32) -> i32,
    mut scale_49de40: impl FnMut(i32) -> i32,
    mut scale_49de90: impl FnMut(i32) -> i32,
) -> i32 {
    let base_result = call_46d730(a1, a2, a3, a4);
    if dword_729284 != 0 {
        let scaled2 = scale_49de40(*a2);
        *a2 = scaled2;
        let scaled4 = scale_49de90(*a4);
        *a4 = scaled4;
        return scaled4;
    }
    base_result
}

/// `sub_52C4A0`: signed gate dword[7C4BEC] > 1; for i=0..<signed
/// dword[7C4D44], returns 1 on the first non-zero dword at
/// 7C4DC8 + 112*i (i<<4 saved in EDX, i<<7 then subtract EDX = 112*i); else 0.
pub fn r615eu_52c4a0(flag_7c4bec: i32, count_7c4d44: i32, fields_7c4dc8: &[u32]) -> i32 {
    if flag_7c4bec > 1 {
        let mut i = 0i32;
        while i < count_7c4d44 {
            let idx = (i as usize) * 28;
            assert!(idx < fields_7c4dc8.len());
            if fields_7c4dc8[idx] != 0 {
                return 1;
            }
            i += 1;
        }
    }
    0
}

/// `sub_431DA0`: load head=[a1+4], then next=head->[+0x28].  The loop walks
/// non-null tail nodes, adding dword[node+0x20]; a zero size aborts and
/// returns 0.  The head node's own size is not added.  Wrapping 32-bit sum.
pub fn r615eu_431da0(a1: u32, mut read_u32: impl FnMut(u32) -> u32) -> u32 {
    let head = read_u32(a1.wrapping_add(4));
    let mut next = read_u32(head.wrapping_add(0x28));
    let mut sum = 0u32;
    while next != 0 {
        let size = read_u32(next.wrapping_add(0x20));
        if size == 0 {
            return 0;
        }
        sum = sum.wrapping_add(size);
        next = read_u32(next.wrapping_add(0x28));
    }
    sum
}

/// `sub_477540`: search values_68be08[0..count_68ab0c] for a1; on a match set
/// selected_68ab08=i and break.  Always returns values[selected] after the
/// search and writes it to dword[7C4CE0].  Signed loop bound: negative count
/// performs no iterations.
pub fn r615eu_477540(
    a1: u32,
    count_68ab0c: i32,
    values_68be08: &[u32],
    selected_68ab08: &mut usize,
    output_7c4ce0: &mut u32,
) -> u32 {
    let mut i = 0i32;
    while i < count_68ab0c {
        let idx = i as usize;
        if a1 == values_68be08[idx] {
            *selected_68ab08 = idx;
            break;
        }
        i += 1;
    }
    let result = values_68be08[*selected_68ab08];
    *output_7c4ce0 = result;
    result
}

/// `sub_5656D4`: slot address = 0x9F55AC + 3556*a1 (3556 = (a1*4*8 -
/// a1*4)*128 - a1*28, the dumped shift/add sequence).  Calls
/// 565774(EAX=a1, EDX=0, ECX=entry a2, EBX=0), 565598(EAX=slot, EDX=0x100),
/// [0x9F041C](); stores byte[slot]=0; calls [0x9F0414](EAX=a1); returns 0.
pub fn r615eu_5656d4(
    a1: i32,
    ecx_entry_a2: u32,
    slot_first_byte: &mut u8,
    mut call_565774: impl FnMut(u32, u32, u32, u32),
    mut call_565598: impl FnMut(u32, u32),
    mut call_9f041c: impl FnMut(),
    mut call_9f0414: impl FnMut(u32),
) -> i32 {
    let slot = 0x009F_55ACu32.wrapping_add(3556u32.wrapping_mul(a1 as u32));
    call_565774(a1 as u32, 0, ecx_entry_a2, 0);
    call_565598(slot, 0x100);
    call_9f041c();
    *slot_first_byte = 0;
    call_9f0414(a1 as u32);
    0
}

/// `sub_5251C0`: zeroes [87EE74] and [87EE5C]; calls
/// `54B010(EAX=[87EE44], EDX=0, ECX=entry a2)`.  If [87EE68] is non-zero it
/// calls `54B010(EAX=[87EE64], EDX=returned EDX, ECX=entry a2)` and stores the
/// returned EDX into [87EE68].  If a1 != 0 it sets [87EE80]=1.  Returns EAX.
/// 54B010 pushes/restores ECX/EDX and returns the value in EAX, so in a real
/// dump run EDX stays 0; the closure returns (EAX, EDX) to keep the contract
/// explicit.
pub fn r615eu_5251c0(
    a1: i32,
    ecx_entry: u32,
    globals: &mut R615euGlobals87ee,
    mut call_54b010: impl FnMut(u32, u32, u32) -> (i32, u32),
) -> i32 {
    globals.dword_87ee74 = 0;
    globals.dword_87ee5c = 0;
    let (mut eax, mut edx) = call_54b010(globals.dword_87ee44, 0, ecx_entry);
    if globals.dword_87ee68 != 0 {
        let (next_eax, next_edx) = call_54b010(globals.dword_87ee64, edx, ecx_entry);
        eax = next_eax;
        edx = next_edx;
        globals.dword_87ee68 = edx;
    }
    if a1 != 0 {
        globals.dword_87ee80 = 1;
    }
    eax
}

/// `sub_568900`: a1 pointer arrives in ESI, the four dwords in cdecl stack
/// slots (a2..a5); edx saves a1.  ECX=return pointer; writes
/// dst[0]=a2+a4, dst[1]=a3+a5+carry where carry=(a2 > dst[0]) unsigned.
/// Returns the destination pointer in EAX.
pub fn r615eu_568900(a2: u32, a3: u32, a4: u32, a5: u32, dst: &mut [u32; 2]) -> usize {
    let low = a2.wrapping_add(a4);
    let carry = u32::from(a2 > low);
    let high = a3.wrapping_add(a5).wrapping_add(carry);
    dst[0] = low;
    dst[1] = high;
    dst.as_ptr() as usize
}

/// `sub_412240`: clears bit 0 of byte[a1+0x69c]; then for i=0..<signed
/// dword[661A7C] calls 41E620(EAX=a1, EDX=dword[661C48[i]]).  On the first
/// non-zero result it sets bit 0 and returns a1; otherwise it returns i
/// (=count) with the bit clear.  The predicate closure gets `(a1, table[i])`.
pub fn r615eu_412240(
    a1: u32,
    flags_byte_at_a1_plus_169c: &mut u8,
    count_661a7c: i32,
    table_661c48: &[u32],
    mut call_41e620: impl FnMut(u32, u32) -> i32,
) -> u32 {
    *flags_byte_at_a1_plus_169c &= 0xFE;
    let mut i = 0i32;
    while i < count_661a7c {
        let idx = i as usize;
        if call_41e620(a1, table_661c48[idx]) != 0 {
            *flags_byte_at_a1_plus_169c |= 1;
            return a1;
        }
        i += 1;
    }
    i as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};
    use std::collections::HashMap;

    fn r615eu_fnv1a(bytes: &[u8]) -> u64 {
        let mut hash = 0xCBF2_9CE4_8422_2325u64;
        for &b in bytes {
            hash ^= u64::from(b);
            hash = hash.wrapping_mul(0x0000_0100_0000_01B3);
        }
        hash
    }

    #[test]
    fn r615eu_dump_code_tables_match_14_bodies_and_direct_calls() {
        assert_eq!(R615EU_DUMPS.len(), 7);
        assert_eq!(R615EU_EAS.len(), 14);
        assert_eq!(R615EU_SIZES.len(), 14);
        assert_eq!(R615EU_CODE_SHA256.len(), 14);
        assert_eq!(R615EU_CODE_FNV64.len(), 14);
        assert_eq!(R615EU_CODE.len(), 14);
        for i in 0..14 {
            assert_eq!(R615EU_CODE[i].len(), R615EU_SIZES[i] as usize);
            assert_eq!(r615eu_fnv1a(R615EU_CODE[i]), R615EU_CODE_FNV64[i]);
            assert_eq!(R615EU_CODE_SHA256[i].len(), 64);
            assert!(R615EU_CODE_SHA256[i]
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
        }

        let direct: &[(usize, usize, u32)] = &[
            (0, 9, 0x0054A5F0),
            (0, 14, 0x00420470),
            (0, 21, 0x0054AFF0),
            (0, 46, 0x0054A5F0),
            (0, 62, 0x0042E750),
            (0, 67, 0x00429D70),
            (2, 17, 0x00450120),
            (2, 30, 0x00548520),
            (2, 60, 0x00545E80),
            (3, 18, 0x004515A0),
            (3, 41, 0x00547580),
            (3, 65, 0x00451750),
            (4, 25, 0x004510C0),
            (4, 61, 0x00451300),
            (5, 33, 0x0046CA20),
            (6, 30, 0x0046D730),
            (6, 49, 0x0049DE40),
            (6, 64, 0x0049DE90),
            (10, 37, 0x00565774),
            (10, 49, 0x00565598),
            (11, 29, 0x0054B010),
            (11, 48, 0x0054B010),
            (13, 57, 0x0041E620),
        ];
        for &(fi, off, target) in direct {
            let code = R615EU_CODE[fi];
            assert_eq!(code[off], 0xE8, "call opcode func {fi} +{off}");
            let rel =
                i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]])
                    as i64;
            let computed = R615EU_EAS[fi] as i64 + off as i64 + 5 + rel;
            assert_eq!(computed, target as i64, "call target func {fi} +{off}");
        }

        let indirect: &[(usize, usize, u32)] = &[
            (5, 15, 0x009E_7FDC),
            (5, 27, 0x009E_7FF0),
            (5, 44, 0x009E_7FE0),
            (5, 52, 0x009E_7FDC),
            (5, 67, 0x009E_8010),
            (10, 54, 0x009F_041C),
            (10, 65, 0x009F_0414),
        ];
        for &(fi, off, slot) in indirect {
            let code = R615EU_CODE[fi];
            assert_eq!(&code[off..off + 2], &[0xFF, 0x15]);
            let at =
                u32::from_le_bytes([code[off + 2], code[off + 3], code[off + 4], code[off + 5]]);
            assert_eq!(at, slot, "indirect slot func {fi} +{off}");
        }
    }

    #[test]
    fn r615eu_dump_snapshot_constants_are_exact_in_7_dumps() {
        assert_eq!(
            R615EU_DUMPS,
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
        assert_eq!(R615EU_BYTE_5CF094, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R615EU_BYTE_9F55AC_FIRST, R615EU_BYTE_5CF094);
        assert_eq!(R615EU_BYTE_8287C0, [8; 7]);
        assert_eq!(R615EU_DWORD_729284, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R615EU_DWORD_655A50_SNAPSHOT, [2, 2, 2, 2, 2, 0, 2]);
        assert_eq!(
            R615EU_DWORD_655A4C_SNAPSHOT,
            [4660, 4660, 4660, 4660, 4660, 0, 4660]
        );
        assert_eq!(R615EU_DWORD_655A54_SLOTS[0], [16, 16, u32::MAX, u32::MAX]);
        assert_eq!(R615EU_DWORD_655A54_SLOTS[5], [0; 4]);
        assert_eq!(R615EU_DWORD_655A60, [133, 133, 133, 133, 133, 0, 133]);
        assert_eq!(R615EU_DWORD_7C4BEC, [0; 7]);
        assert_eq!(R615EU_DWORD_7C4D44, [8; 7]);
        assert!(R615EU_DWORD_7C4DC8_FIELDS.iter().flatten().all(|&v| v == 0));
        assert_eq!(R615EU_DWORD_68AB0C, [0; 7]);
        assert_eq!(R615EU_DWORD_68AB08, [0; 7]);
        assert!(R615EU_DWORD_68BE08_FIRST4.iter().flatten().all(|&v| v == 0));
        assert_eq!(R615EU_DWORD_7C4CE0_SNAPSHOT, [1; 7]);
        assert_eq!(R615EU_DWORD_661A7C, [0; 7]);
        assert!(R615EU_DWORD_661C48_FIRST4.iter().flatten().all(|&v| v == 0));
        assert_eq!(R615EU_DWORD_5B0718, [1, 2, 2, 2]);
        assert!(R615EU_DWORD_87EE_SNAPSHOT.iter().flatten().all(|&v| v == 0));
        assert_eq!(R615EU_STR_5934AE, "%04d.%s");
        assert_eq!(R615EU_STR_5B06B8, "DAM");
        assert_eq!(R615EU_PTR_9F041C, [0x0057B280; 7]);
        assert_eq!(R615EU_PTR_9F0414, [0x00564E04; 7]);
        assert!(R615EU_PTR_9E7FDC.iter().all(|&v| v != 0));
        assert!(R615EU_PTR_9E7FF0.iter().all(|&v| v != 0));
        assert!(R615EU_PTR_9E7FE0.iter().all(|&v| v != 0));
        assert!(R615EU_PTR_9E8010.iter().all(|&v| v != 0));
        assert_eq!(R615EU_DWORD_9F55AC_RECORD0[2], 2);
    }

    #[test]
    fn r615eu_42e510_ticks_zero_then_120_and_flagged_extra() {
        fn run(
            flag: bool,
            ecx: u32,
            finish_ret: i32,
        ) -> (i32, Vec<(u32, u32)>, Option<u32>, usize, usize) {
            let mut ticks = Vec::new();
            let mut middle = None;
            let mut restarts = 0usize;
            let mut extras = 0usize;
            let ret = r615eu_42e510(
                ecx,
                flag,
                |eax, got_ecx| ticks.push((eax, got_ecx)),
                |got_ecx| middle = Some(got_ecx),
                || restarts += 1,
                || extras += 1,
                || finish_ret,
            );
            (ret, ticks, middle, restarts, extras)
        }
        let (ret, ticks, middle, restarts, extras) = run(true, 0x1234, 99);
        assert_eq!(ret, 99);
        assert_eq!(middle, Some(0x1234));
        assert_eq!(restarts, 1);
        assert_eq!(extras, 1);
        assert_eq!(ticks.len(), 121);
        assert_eq!(ticks[0], (0, 0x1234));
        assert_eq!(ticks[1], (0, 0x1234));
        assert_eq!(ticks[2], (1, 0x1234));
        assert_eq!(ticks[120], (119, 0x1234));
        assert!(ticks.iter().all(|&(_, c)| c == 0x1234));
        assert_eq!(ticks.iter().filter(|&&(eax, _)| eax == 0).count(), 2);
        let (ret2, ticks2, middle2, restarts2, extras2) = run(false, 7, 5);
        assert_eq!(ret2, 5);
        assert_eq!(middle2, Some(7));
        assert_eq!(restarts2, 1);
        assert_eq!(extras2, 0);
        assert_eq!(ticks2.len(), 121);
        assert_eq!(R615EU_BYTE_5CF094.iter().filter(|&&b| b != 0).count(), 6);
    }

    #[test]
    fn r615eu_438bd0_initializes_globals_and_four_stride20_slots() {
        let mut g50 = 2u32;
        let mut g4c = 0u32;
        let mut table = [0xAAu32; 80];
        let ret = r615eu_438bd0(&mut g50, &mut g4c, &mut table);
        assert_eq!(ret, 3);
        assert_eq!(g50, 0);
        assert_eq!(g4c, 0x1234);
        assert_eq!(g4c, 4660);
        for i in 0..4 {
            assert_eq!(table[20 * i], u32::MAX);
        }
        assert_eq!(table[1], 0xAA);
        assert_eq!(table[20 * 4 - 1], 0xAA);
        assert_eq!(
            R615EU_DWORD_655A4C_SNAPSHOT
                .iter()
                .filter(|&&v| v == 4660)
                .count(),
            6
        );
        assert_eq!(R615EU_DWORD_655A54_SLOTS[0], [16, 16, u32::MAX, u32::MAX]);
        assert_eq!(R615EU_DWORD_655A54_SLOTS[5], [0; 4]);
    }

    #[test]
    fn r615eu_450190_formats_dam_name_after_last_backslash() {
        let mut path = String::new();
        let mut calls = Vec::new();
        let ret = r615eu_450190(7, &mut path, |eax, buf| {
            calls.push(eax);
            buf.clear();
            buf.push_str(r"C:\NFS4\DB\SAVE");
        });
        assert_eq!(ret, 1);
        assert_eq!(calls, [0]);
        assert_eq!(path, r"C:\NFS4\DB\0007.DAM");
        let mut path2 = String::new();
        let ret2 = r615eu_450190(12345, &mut path2, |eax, buf| {
            assert_eq!(eax, 0);
            buf.push_str(r"x\y");
        });
        assert_eq!(ret2, 1);
        assert_eq!(path2, r"x\12345.DAM");
        assert_eq!(format!("{:04}.{}", 7, R615EU_STR_5B06B8), "0007.DAM");
        assert_eq!(R615EU_STR_5934AE, "%04d.%s");
        assert_eq!(R615EU_STR_5B06B8, "DAM");
    }

    #[test]
    fn r615eu_4518e0_case_insensitive_scan_uses_first_then_next() {
        fn run(target: &str, names: &[&str]) -> (i32, u32, u32) {
            let pos = Cell::new(0usize);
            let first_calls = Cell::new(0u32);
            let next_calls = Cell::new(0u32);
            let a2 = 0x0072_B700u32;
            let a3 = 0x005B_0718u32;
            let ret = r615eu_4518e0(
                target,
                a2,
                a3,
                |cursor, got_a2, got_a3| {
                    assert_eq!(got_a2, a2);
                    assert_eq!(got_a3, a3);
                    first_calls.set(first_calls.get() + 1);
                    if names.is_empty() {
                        0
                    } else {
                        *cursor = 1;
                        1
                    }
                },
                |ptr| {
                    assert_eq!(ptr, a2 + 4);
                    names[pos.get()].to_string()
                },
                |cursor, got_a2, got_a3| {
                    assert_eq!(got_a2, a2);
                    assert_eq!(got_a3, a3);
                    next_calls.set(next_calls.get() + 1);
                    let n = pos.get() + 1;
                    pos.set(n);
                    if n < names.len() {
                        *cursor = n as u32 + 1;
                        1
                    } else {
                        0
                    }
                },
            );
            (ret, first_calls.get(), next_calls.get())
        }
        assert_eq!(run("dam", &["DAM", "%04d.%s"]), (1, 1, 0));
        assert_eq!(run("%04d.%s", &["DAM", "%04d.%s"]), (1, 1, 1));
        assert_eq!(run("missing", &["DAM"]), (0, 1, 1));
        assert_eq!(run("x", &[]), (0, 1, 0));
    }

    #[test]
    fn r615eu_452380_lookup_rewrites_key_value_then_appends_with_live_ecx() {
        assert_eq!(R615EU_DWORD_5B0718[2], 2);
        let append_calls = Cell::new(0usize);
        let ret = r615eu_452380(
            1,
            2,
            |key, value, scratch, ebx| {
                assert_eq!(ebx, 0);
                assert_eq!((*key, *value), (1, 2));
                assert_eq!(*scratch, [0; 3]);
                *key = 11;
                *value = 22;
                (0, 0xEC, 0xED)
            },
            |scratch, ecx, edx| {
                append_calls.set(append_calls.get() + 1);
                assert_eq!((ecx, edx), (0xEC, 0xED));
                assert_eq!(*scratch, [11, 22, 0]);
                0x55
            },
        );
        assert_eq!(ret, 0x55);
        assert_eq!(append_calls.get(), 1);

        let append_calls = Cell::new(0usize);
        let ret = r615eu_452380(
            1,
            2,
            |key, value, _scratch, _ebx| {
                *key = 9;
                *value = 8;
                (7, 0xAA, 0xBB)
            },
            |_scratch, _ecx, _edx| {
                append_calls.set(append_calls.get() + 1);
                panic!("append must not run on lookup failure");
            },
        );
        assert_eq!(ret, 1);
        assert_eq!(append_calls.get(), 0);
    }

    #[test]
    fn r615eu_46ce10_present_sequence_uses_8287c0_bit0_zero() {
        fn run(a1: u32, a2: u32, flag: u8) -> (u32, Vec<&'static str>) {
            let log = RefCell::new(Vec::new());
            let mut win_count = 0u32;
            let ret = r615eu_46ce10(
                a1,
                a2,
                flag,
                |arg| {
                    assert_eq!(arg, 2);
                    win_count += 1;
                    log.borrow_mut().push("window");
                    if win_count == 1 {
                        0x1111
                    } else if flag & 1 == 0 {
                        0x2222
                    } else {
                        0x3333
                    }
                },
                || log.borrow_mut().push("flush"),
                || log.borrow_mut().push("46ca20"),
                || log.borrow_mut().push("pageflip"),
                || {
                    log.borrow_mut().push("clear");
                    0xCAFE
                },
            );
            (ret, log.into_inner())
        }
        let (ret, log) = run(0, 0, R615EU_BYTE_8287C0[0]);
        assert_eq!(ret, 0xCAFE);
        assert_eq!(log, ["window", "46ca20", "window", "clear"]);
        let (ret, log) = run(1, 1, R615EU_BYTE_8287C0[0]);
        assert_eq!(ret, 0xCAFE);
        assert_eq!(
            log,
            ["window", "flush", "46ca20", "pageflip", "window", "clear"]
        );
        let (ret, log) = run(0, 0, 9);
        assert_eq!(ret, 0x3333);
        assert_eq!(log, ["window", "46ca20", "window"]);
        assert_eq!(R615EU_BYTE_8287C0, [8; 7]);
    }

    #[test]
    fn r615eu_49dee0_scales_roundtrip_only_when_729284_nonzero() {
        fn run(flag: u32, base_ret: i32, mut a2: i32, mut a4: i32) -> (i32, i32, i32, Vec<i32>) {
            let calls = RefCell::new(Vec::new());
            let mut base_seen = false;
            let ret = r615eu_49dee0(
                0x10,
                &mut a2,
                0x20,
                &mut a4,
                flag,
                |eax, p2, ecx, p4| {
                    assert_eq!((eax, ecx), (0x10, 0x20));
                    assert!(!base_seen);
                    base_seen = true;
                    *p2 += 1;
                    *p4 += 2;
                    base_ret
                },
                |x| {
                    calls.borrow_mut().push(x);
                    x * 640 / 1024
                },
                |x| {
                    calls.borrow_mut().push(x);
                    x * 480 / 1024
                },
            );
            (ret, a2, a4, calls.into_inner())
        }
        let (ret, a2, a4, calls) = run(1, 7, 1023, 1022);
        assert_eq!((ret, a2, a4), (480, 640, 480));
        assert_eq!(calls, [1024, 1024]);
        let (ret, a2, a4, calls) = run(0, 7, 1023, 1022);
        assert_eq!((ret, a2, a4), (7, 1024, 1024));
        assert!(calls.is_empty());
        assert_eq!(R615EU_DWORD_729284.iter().filter(|&&v| v != 0).count(), 6);
    }

    #[test]
    fn r615eu_52c4a0_requires_flag_gt_1_and_any_stride28_field() {
        let mut fields = [0u32; 28 * 8];
        for (&flag, &count) in R615EU_DWORD_7C4BEC.iter().zip(R615EU_DWORD_7C4D44.iter()) {
            assert_eq!(r615eu_52c4a0(flag, count, &fields), 0);
        }
        fields[28 * 7] = 1;
        assert_eq!(r615eu_52c4a0(2, 8, &fields), 1);
        assert_eq!(r615eu_52c4a0(0, 8, &fields), 0);
        assert_eq!(r615eu_52c4a0(1, 8, &fields), 0);
        assert_eq!(r615eu_52c4a0(-1, 8, &fields), 0);
        assert_eq!(r615eu_52c4a0(2, 7, &fields), 0);
        fields[28 * 7] = 0;
        fields[1] = 1;
        assert_eq!(r615eu_52c4a0(2, 8, &fields), 0);
        fields[0] = 1;
        assert_eq!(r615eu_52c4a0(2, 8, &fields), 1);
        assert_eq!(r615eu_52c4a0(2, -1, &fields), 0);
        assert!(R615EU_DWORD_7C4DC8_FIELDS.iter().flatten().all(|&v| v == 0));
    }

    #[test]
    fn r615eu_431da0_sums_tail_nodes_and_zero_size_aborts() {
        let s1 = 133u32; // dump dword[0x655A60] = 0x85 in six snapshots
        let s2 = R615EU_DWORD_655A54_SLOTS[0][0]; // dump dword[0x655A54] = 16
        let mut mem = HashMap::new();
        mem.insert(0x1004u32, 0x2000u32);
        mem.insert(0x2020u32, 0xDEAD_BEEFu32); // head's own size is ignored
        mem.insert(0x2028u32, 0x3000u32);
        mem.insert(0x3020u32, s1);
        mem.insert(0x3028u32, 0x4000u32);
        mem.insert(0x4020u32, s2);
        mem.insert(0x4028u32, 0u32);
        let read = |addr: u32| -> u32 {
            *mem.get(&addr)
                .unwrap_or_else(|| panic!("unexpected read {addr:#x}"))
        };
        assert_eq!(r615eu_431da0(0x1000, read), s1 + s2);
        assert_eq!(R615EU_DWORD_655A60[0], 133);

        let mut mem_tail = HashMap::new();
        mem_tail.insert(0x1004u32, 0x2000u32);
        mem_tail.insert(0x2028u32, 0u32);
        assert_eq!(r615eu_431da0(0x1000, |addr| mem_tail[&addr]), 0);

        let mut mem_zero = HashMap::new();
        mem_zero.insert(0x1004u32, 0x2000u32);
        mem_zero.insert(0x2028u32, 0x3000u32);
        mem_zero.insert(0x3020u32, 0u32);
        mem_zero.insert(0x3028u32, 0x4000u32);
        assert_eq!(r615eu_431da0(0x1000, |addr| mem_zero[&addr]), 0);
    }

    #[test]
    fn r615eu_477540_searches_count_and_caches_selected_table_value() {
        let mut values = [0u32; 4];
        let mut selected = 0usize;
        let mut output = R615EU_DWORD_7C4CE0_SNAPSHOT[0];
        let ret = r615eu_477540(
            0x1234,
            R615EU_DWORD_68AB0C[0],
            &values,
            &mut selected,
            &mut output,
        );
        assert_eq!((ret, selected, output), (0, 0, 0));

        values[0] = 0x1234;
        values[1] = 0x5678;
        values[2] = 0x9ABC;
        selected = 0;
        output = 0;
        let ret = r615eu_477540(0x5678, 3, &values, &mut selected, &mut output);
        assert_eq!((ret, selected, output), (0x5678, 1, 0x5678));
        let ret = r615eu_477540(0xFFFF, 3, &values, &mut selected, &mut output);
        assert_eq!((ret, selected, output), (0x5678, 1, 0x5678));
        selected = 0;
        let ret = r615eu_477540(0x1234, 3, &values, &mut selected, &mut output);
        assert_eq!((ret, selected, output), (0x1234, 0, 0x1234));
        assert!(R615EU_DWORD_68BE08_FIRST4.iter().flatten().all(|&v| v == 0));
    }

    #[test]
    fn r615eu_5656d4_clears_slot_with_3556_stride_and_three_hooks() {
        fn run(a1: i32, ecx: u32, initial: u8) -> (i32, u8, Vec<String>) {
            let mut slot = initial;
            let log = RefCell::new(Vec::new());
            let ret = r615eu_5656d4(
                a1,
                ecx,
                &mut slot,
                |eax, edx, ecx, ebx| {
                    log.borrow_mut()
                        .push(format!("565774({eax:#x},{edx:#x},{ecx:#x},{ebx:#x})"))
                },
                |addr, edx| log.borrow_mut().push(format!("565598({addr:#x},{edx:#x})")),
                || log.borrow_mut().push("9f041c".to_string()),
                |eax| log.borrow_mut().push(format!("9f0414({eax:#x})")),
            );
            (ret, slot, log.into_inner())
        }
        let (ret, slot, log) = run(0, 0x77, R615EU_BYTE_9F55AC_FIRST[0]);
        assert_eq!(ret, 0);
        assert_eq!(slot, 0);
        assert_eq!(
            log,
            [
                "565774(0x0,0x0,0x77,0x0)",
                "565598(0x9f55ac,0x100)",
                "9f041c",
                "9f0414(0x0)"
            ]
        );
        let (ret, slot, log) = run(3, 0x55, 0x5A);
        assert_eq!(ret, 0);
        assert_eq!(slot, 0);
        assert_eq!(
            log,
            [
                "565774(0x3,0x0,0x55,0x0)",
                "565598(0x9f7f58,0x100)",
                "9f041c",
                "9f0414(0x3)"
            ]
        );
        assert_eq!(R615EU_PTR_9F041C, [0x0057B280; 7]);
        assert_eq!(R615EU_PTR_9F0414, [0x00564E04; 7]);
        assert_eq!(R615EU_BYTE_9F55AC_FIRST, [1, 1, 1, 1, 1, 0, 1]);
    }

    #[test]
    fn r615eu_5251c0_zeros_two_globals_and_first_hook_path() {
        let mut g = R615euGlobals87ee {
            dword_87ee44: 0,
            dword_87ee5c: 5,
            dword_87ee64: 0,
            dword_87ee68: 0,
            dword_87ee74: 6,
            dword_87ee80: 0,
        };
        let calls = RefCell::new(Vec::new());
        let ret = r615eu_5251c0(0x10, 0xDEAD, &mut g, |eax, edx, ecx| {
            calls.borrow_mut().push((eax, edx, ecx));
            (0x1234, edx)
        });
        assert_eq!(ret, 0x1234);
        assert_eq!(g.dword_87ee74, 0);
        assert_eq!(g.dword_87ee5c, 0);
        assert_eq!(g.dword_87ee68, 0);
        assert_eq!(g.dword_87ee80, 1);
        assert_eq!(*calls.borrow(), [(0, 0, 0xDEAD)]);

        let mut g = R615euGlobals87ee {
            dword_87ee44: 0x11,
            dword_87ee5c: 9,
            dword_87ee64: 0x77,
            dword_87ee68: 1,
            dword_87ee74: 8,
            dword_87ee80: 0,
        };
        let calls = RefCell::new(Vec::new());
        let ret = r615eu_5251c0(0, 0xDEAD, &mut g, |eax, edx, ecx| {
            calls.borrow_mut().push((eax, edx, ecx));
            if eax == 0x11 {
                (0x111, 0x222)
            } else {
                (0x333, 0x444)
            }
        });
        assert_eq!(ret, 0x333);
        assert_eq!(g.dword_87ee68, 0x444);
        assert_eq!(g.dword_87ee74, 0);
        assert_eq!(g.dword_87ee5c, 0);
        assert_eq!(g.dword_87ee80, 0);
        assert_eq!(*calls.borrow(), [(0x11, 0, 0xDEAD), (0x77, 0x222, 0xDEAD)]);

        for snap in R615EU_DWORD_87EE_SNAPSHOT {
            let mut g = R615euGlobals87ee {
                dword_87ee44: snap[0],
                dword_87ee5c: snap[1],
                dword_87ee64: snap[2],
                dword_87ee68: snap[3],
                dword_87ee74: snap[4],
                dword_87ee80: snap[5],
            };
            let calls = Cell::new(0u32);
            let ret = r615eu_5251c0(1, 0, &mut g, |_, _, _| {
                calls.set(calls.get() + 1);
                (9, 0)
            });
            assert_eq!(ret, 9);
            assert_eq!(calls.get(), 1);
            assert_eq!(g.dword_87ee68, 0);
            assert_eq!(g.dword_87ee80, 1);
        }
    }

    #[test]
    fn r615eu_568900_adds_two_u32_pairs_with_low_carry() {
        let mut dst = [0u32; 2];
        let expected_ptr = dst.as_ptr() as usize;
        let ret = r615eu_568900(0x1234_5678, 0x9ABC_DEF0, 0xEDCB_A988, 0x0FED_CBA9, &mut dst);
        let sum = (0x9ABC_DEF0_1234_5678u64).wrapping_add(0x0FED_CBA9_EDCB_A988u64);
        assert_eq!((dst[0], dst[1]), (sum as u32, (sum >> 32) as u32));
        assert_eq!(ret, expected_ptr);

        let rec = R615EU_DWORD_9F55AC_RECORD0;
        let mut dst2 = [0u32; 2];
        let ret2 = r615eu_568900(rec[0], rec[1], rec[2], rec[3], &mut dst2);
        let sum2 = (((rec[1] as u64) << 32) | rec[0] as u64)
            .wrapping_add(((rec[3] as u64) << 32) | rec[2] as u64);
        assert_eq!((dst2[0], dst2[1]), (sum2 as u32, (sum2 >> 32) as u32));
        assert_eq!(ret2, dst2.as_ptr() as usize);

        let mut dst3 = [0u32; 2];
        let ret3 = r615eu_568900(u32::MAX, u32::MAX, 1, 0, &mut dst3);
        assert_eq!(dst3, [0, 0]);
        assert_eq!(ret3, dst3.as_ptr() as usize);
        let mut dst4 = [0u32; 2];
        let _ = r615eu_568900(1, 0xFFFF_FFFF, 1, 0, &mut dst4);
        assert_eq!(dst4, [2, 0xFFFF_FFFF]);
        let mut dst5 = [0u32; 2];
        let _ = r615eu_568900(0xFFFF_FFFF, 0, 1, 0, &mut dst5);
        assert_eq!(dst5, [0, 1]);
    }

    #[test]
    fn r615eu_412240_clears_bit_then_returns_a1_or_dword_661a7c() {
        for i in 0..7 {
            let mut flags = 0xFFu8;
            let ret = r615eu_412240(0x1234, &mut flags, R615EU_DWORD_661A7C[i], &[], |_, _| {
                panic!("count zero must not call 41E620")
            });
            assert_eq!(ret, 0);
            assert_eq!(flags, 0xFE);
        }
        let table = [3u32, 7, 9];
        let seen = RefCell::new(Vec::new());
        let mut flags = 0xF0u8;
        let ret = r615eu_412240(0xABC, &mut flags, 3, &table, |a1, value| {
            seen.borrow_mut().push((a1, value));
            i32::from(value == 7)
        });
        assert_eq!(ret, 0xABC);
        assert_eq!(flags, 0xF1);
        assert_eq!(*seen.borrow(), [(0xABC, 3), (0xABC, 7)]);

        let seen = RefCell::new(Vec::new());
        let mut flags = 0xF0u8;
        let ret = r615eu_412240(0xABC, &mut flags, 3, &table, |a1, value| {
            seen.borrow_mut().push((a1, value));
            0
        });
        assert_eq!(ret, 3);
        assert_eq!(flags, 0xF0);
        assert_eq!(seen.borrow().len(), 3);
        assert!(R615EU_DWORD_661C48_FIRST4.iter().flatten().all(|&v| v == 0));
    }
}
