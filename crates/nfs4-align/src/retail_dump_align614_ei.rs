//! Round 614 Batch EI -- dump-numeric alignment of 28 tiny functions (31..34 B).
//!
//! Evidence: code bytes, direct `call rel32` targets, IAT pointer slots and data
//! globals come from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! Every body is byte-identical in 7/7 dumps.  No image or perceptual metric is
//! used.  IAT names at 0x58F640/0x58F538 (`SetLastError`, `GetCurrentDirectoryA`)
//! come from `re/ida/out/imports.json` at the same EAs.
//!
//! | EA | size | shape |
//! |---|---|---|
//! | 0x00487610, 0x00487670 | 31 | call two flag helpers (0x81 at [a1+8]); return 0 |
//! | 0x004A06B0 | 31 | if dword_7C3C18 != 0: byte[a1+8] |= 1; return 0 |
//! | 0x00545920 | 31 | entry = dword_9E6C4C[a1 & 0xF]; p = 545470(entry,0,0); p ? dword[p+4] : 0 |
//! | 0x00566D60 | 31 | SetLastError(0); return GetCurrentDirectoryA(0x1FF, a1) |
//! | 0x00574E50 | 31 | 574CD0(a1,a2); return 5751A0(a1, "ATS0=1", 1) |
//! | 0x0046F780 | 32 | dword[a1+0x78] = a2; return a2 (ret 4: a2 is a stack arg) |
//! | 0x0046FD90, 0x00477520, 0x0047ED60, 0x0049A470, 0x004A6B00, 0x00506470 | 32 |
//! |  |  | call one no-arg helper; dead store/inc; return 0 |
//! | 0x004A17D0 | 32 | call 4A1670(this); dead store/inc; return 0 |
//! | 0x00555120 | 32 | if a1: free(dword[a1+0x10]) then return free(0x545B30)(a1) = 1 |
//! | 0x0056C7B0 | 32 | v3 = 56AD10(a2); return 56C3A0(a1, v3, 1, 0) |
//! | 0x0048AF20, 0x0048B090 | 33 | call one helper(a1); return a1 |
//! | 0x0049D520 | 33 | 49CD70(1, a2); 49D3A0(a1); return 0 |
//! | 0x00511660 | 33 | call 539120(); return 430CD0(); decompiler st0 chain is phantom |
//! | 0x005450A6 | 33 | return 1 (entry at unaligned 0x5450A6, 33 B prologue/epilogue) |
//! | 0x004010B0 | 34 | if dword_5C38E4 != 0: eax=dword; ecx=0; _nfree_(eax); dword=ecx; return eax |
//! | 0x004515F0..0x004516B0 (5 EAs) | 34 | return 451570(imm, a1, a3, a2), imm = 6,3,2,4,1 |
//! | 0x004517A0 | 34 | return 4516E0(a1, a3, a2) with hidden eax=6 |

#![allow(dead_code)]

/// Dump order used by every `R614EI_*` per-dump array.
pub const R614EI_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// Entry EA of the 28 functions.
pub const R614EI_EAS: [u32; 28] = [
    0x00487610, 0x00487670, 0x004A06B0, 0x00545920, 0x00566D60, 0x00574E50, 0x0046F780, 0x0046FD90,
    0x00477520, 0x0047ED60, 0x0049A470, 0x004A17D0, 0x004A6B00, 0x00506470, 0x00555120, 0x0056C7B0,
    0x0048AF20, 0x0048B090, 0x0049D520, 0x00511660, 0x005450A6, 0x004010B0, 0x004515F0, 0x00451620,
    0x00451650, 0x00451680, 0x004516B0, 0x004517A0,
];

/// Dumped body size in bytes.
pub const R614EI_SIZES: [u16; 28] = [
    31, 31, 31, 31, 31, 31, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 33, 33, 33, 33, 33, 34, 34, 34,
    34, 34, 34, 34,
];

/// SHA-256 of the dumped body bytes (identical 7/7).
pub const R614EI_CODE_SHA256: [&str; 28] = [
    "8d43240c2a8ea037a4d3bc438d5a21df8ee6de41eed2513b17f1fc18f57ba367",
    "8d43240c2a8ea037a4d3bc438d5a21df8ee6de41eed2513b17f1fc18f57ba367",
    "e65a10419ad983e0fa0b8157a9759a1d0a3e0449b687f97016c2131038f5ae9f",
    "ae5fdbd5993d07e4fd3dd92d6275c7ac2692ca2c3884923fb61c24376b59fbea",
    "ecd06e5660d6246f5c2e8a15eaefa5bc292f0cbf8bfee0058d0e9d7f28f7d7cb",
    "01cfaf631d0948b34d74836a61997341af0e18a844e5a2efd717a0133943a420",
    "4d0d7f446f9cb355ee44e891edd6e7cdceb849beea0fedaa71b85c2899cb26a8",
    "64b6f61a9fd17470c204a1c054be7fe013212e428e95f095c87c1881670ac3d0",
    "4ce8dc10d9fbfc9d897e9bdf260d921c37cd723e50d9373270817770070266ce",
    "f6514b6cfb74383d50fe79590a52949ee5a0c42093060cbe0ca222fae6e67433",
    "ab42cc8c9c9c7526deea9a0ea43f7f96d012bb8dd3743537c7c330b8b181e208",
    "abb5303a8ca73c74c752647156335276d065840f178d78e31c2691bffc9b2017",
    "331ac45f71651c7ac51144010c72ab2ba72e2261d49007e4d71af3e2eec495ec",
    "f6514b6cfb74383d50fe79590a52949ee5a0c42093060cbe0ca222fae6e67433",
    "2966002b9db2ede89e67949552bec5ea58c124403129efce5f474ef42d9e4e00",
    "c0340511e83a166d5b8d8ea8633047af4f44ffa3a23c9a7cd5312de3c71cb2f8",
    "f3ce92c86ea186d123df8984cc1625789035548442150178743a7661a56060fd",
    "56840fb55331128e36619ec1a5a423ee3be0d9186caa38b859e19d7fc3329e2d",
    "972d87b7554df61c13b6a92e1f16cbba9f9186c3ecf1505093421b51b0d5415a",
    "93baabc62e7459d771eb4e2a7c2c6f4134f60f9285cdff195af9b6bcf13832b3",
    "ffcb4319e2f4caedd0714f89c727b1c169b3e363f6bc552af4e242ec94692c00",
    "7ec18110562c58c1ece600513550226dbce518f9d1130c3cd20134fd5daefc13",
    "befd39517e0e525746dbaa978c0c9b9721ff11c9282e71ac9f10bfdda9c03346",
    "d86d0aca3a3e5efacf80a0d73aad53eec3d41a3a3d24685a533950df39e001d0",
    "08e8a4c60b2866d6a854ac07ca01cdf79d95f62024fe0c03b75c8e24ff2d9334",
    "71fda0bd5e777340ebfad1999b78a24be6cc1c6a383d882b1e3d596df6601278",
    "f372dcc0f24a403274d417d1969b73b4bac674dc2b5e517c43e752c7cee65f08",
    "e2d969c02b906c38efda732f08d9dba66467c892e0b67c1971500cea02e96e53",
];

/// FNV-1a of the dumped body bytes (identical 7/7).
pub const R614EI_CODE_FNV64: [u64; 28] = [
    0xBD17_7A6B_90C6_B79B,
    0xBD17_7A6B_90C6_B79B,
    0x61A8_D0E3_4FA4_31B7,
    0x956D_5A66_DFBF_5010,
    0x14EB_1D82_E149_9904,
    0x829D_B900_53A0_449F,
    0xC2F4_DC49_BABB_C94A,
    0xFF01_AC11_A5FA_C1B4,
    0x380B_FF3E_F3EF_AC18,
    0x5E5A_219F_283D_AE50,
    0x6669_8151_3950_B51A,
    0xCE95_5C22_C413_9529,
    0x46AE_D0FC_2EBF_2814,
    0x5E5A_219F_283D_AE50,
    0x3AD8_0218_86CA_BCD8,
    0x1615_C394_CF97_F738,
    0x156C_1844_7A8E_75C8,
    0xEB6C_88C4_8776_D5B8,
    0x1B07_B761_9FED_FD2A,
    0xAFAF_A62D_05B0_72E9,
    0xBDE4_FEBE_44BB_FA45,
    0xC563_D5EC_69A6_2893,
    0xE1A7_2434_EE4F_CDF0,
    0xCBB7_EF92_A973_404D,
    0xB202_1C20_151A_784C,
    0x04DA_ADFC_2286_D827,
    0xEB60_3447_6091_723A,
    0xE905_6DD7_FD70_BAB0,
];

/// Dumped body per EA (`pairfinal`; identical in all 7 dumps).
pub const R614EI_CODE: [&[u8]; 28] = [
    // 0: sub_487610 (31 B)
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xE8, 0xAF, 0xFF,
        0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0xE8, 0xC7, 0xFF, 0xFF, 0xFF, 0x31, 0xC0, 0x89, 0xEC, 0x5D,
        0xC3,
    ],
    // 1: sub_487670 (31 B)
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xE8, 0xAF, 0xFF,
        0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0xE8, 0xC7, 0xFF, 0xFF, 0xFF, 0x31, 0xC0, 0x89, 0xEC, 0x5D,
        0xC3,
    ],
    // 2: sub_4A06B0 (31 B)
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x83, 0x3D, 0x18, 0x3C, 0x7C, 0x00,
        0x00, 0x74, 0x07, 0x8B, 0x45, 0xFC, 0x80, 0x48, 0x08, 0x01, 0x31, 0xC0, 0x89, 0xEC, 0x5D,
        0xC3,
    ],
    // 3: sub_545920 (31 B)
    &[
        0x53, 0x52, 0x83, 0xE0, 0x0F, 0x31, 0xDB, 0x31, 0xD2, 0x8B, 0x04, 0x85, 0x4C, 0x6C, 0x9E,
        0x00, 0xE8, 0x3B, 0xFB, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x03, 0x8B, 0x40, 0x04, 0x5A, 0x5B,
        0xC3,
    ],
    // 4: sub_566D60 (31 B)
    &[
        0x53, 0x51, 0x52, 0x89, 0xC3, 0x6A, 0x00, 0x2E, 0xFF, 0x15, 0x40, 0xF6, 0x58, 0x00, 0x53,
        0x68, 0xFF, 0x01, 0x00, 0x00, 0x2E, 0xFF, 0x15, 0x38, 0xF5, 0x58, 0x00, 0x5A, 0x59, 0x5B,
        0xC3,
    ],
    // 5: sub_574E50 (31 B)
    &[
        0x53, 0x51, 0x52, 0x89, 0xC1, 0xE8, 0x76, 0xFE, 0xFF, 0xFF, 0xBB, 0x01, 0x00, 0x00, 0x00,
        0xBA, 0xD0, 0xAE, 0x5A, 0x00, 0x89, 0xC8, 0xE8, 0x35, 0x03, 0x00, 0x00, 0x5A, 0x59, 0x5B,
        0xC3,
    ],
    // 6: sub_46F780 (32 B)
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45,
        0xFC, 0x8B, 0x45, 0x0C, 0x8B, 0x55, 0xFC, 0x89, 0x42, 0x78, 0x89, 0xEC, 0x5D, 0x5A, 0xC2,
        0x04, 0x00,
    ],
    // 7: sub_46FD90 (32 B)
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xE8, 0x22, 0xFD, 0xFF, 0xFF, 0x8B,
        0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0xEC,
        0x5D, 0xC3,
    ],
    // 8: sub_477520 (32 B)
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xE8, 0xA2, 0xEB, 0x08, 0x00, 0x8B,
        0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0xEC,
        0x5D, 0xC3,
    ],
    // 9: sub_47ED60 (32 B)
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xE8, 0xB2, 0xFC, 0x01, 0x00, 0x8B,
        0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0xEC,
        0x5D, 0xC3,
    ],
    // 10: sub_49A470 (32 B)
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xE8, 0xB2, 0xC1, 0x08, 0x00, 0x8B,
        0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0xEC,
        0x5D, 0xC3,
    ],
    // 11: sub_4A17D0 (32 B)
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xE8, 0x92, 0xFE, 0xFF, 0xFF, 0x8B,
        0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0xEC,
        0x5D, 0xC3,
    ],
    // 12: sub_4A6B00 (32 B)
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xE8, 0xC2, 0xF6, 0x07, 0x00, 0x8B,
        0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0xEC,
        0x5D, 0xC3,
    ],
    // 13: sub_506470 (32 B)
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xE8, 0xB2, 0xFC, 0x01, 0x00, 0x8B,
        0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0xEC,
        0x5D, 0xC3,
    ],
    // 14: sub_555120 (32 B)
    &[
        0x52, 0x89, 0xC2, 0x85, 0xC0, 0x74, 0x17, 0x51, 0x8B, 0x48, 0x10, 0x85, 0xC9, 0x74, 0x07,
        0x89, 0xC8, 0xE8, 0xFA, 0x09, 0xFF, 0xFF, 0x89, 0xD0, 0xE8, 0xF3, 0x09, 0xFF, 0xFF, 0x59,
        0x5A, 0xC3,
    ],
    // 15: sub_56C7B0 (32 B)
    &[
        0x53, 0x51, 0x56, 0x89, 0xC6, 0x89, 0xD0, 0xE8, 0x54, 0xE5, 0xFF, 0xFF, 0xB9, 0x01, 0x00,
        0x00, 0x00, 0x89, 0xC2, 0x31, 0xDB, 0x89, 0xF0, 0xE8, 0xD4, 0xFB, 0xFF, 0xFF, 0x5E, 0x59,
        0x5B, 0xC3,
    ],
    // 16: sub_48AF20 (33 B)
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xE8, 0x0F, 0xCF,
        0xFF, 0xFF, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89,
        0xEC, 0x5D, 0xC3,
    ],
    // 17: sub_48B090 (33 B)
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xE8, 0x0F, 0xDF,
        0xFF, 0xFF, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89,
        0xEC, 0x5D, 0xC3,
    ],
    // 18: sub_49D520 (33 B)
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xE8,
        0x3D, 0xF8, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0xE8, 0x65, 0xFE, 0xFF, 0xFF, 0x31, 0xC0, 0x89,
        0xEC, 0x5D, 0xC3,
    ],
    // 19: sub_511660 (33 B)
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0xE8, 0xB1, 0x7A, 0x02, 0x00,
        0xBA, 0x01, 0x00, 0x00, 0x00, 0xE8, 0x57, 0xF6, 0xF1, 0xFF, 0x89, 0x55, 0xFC, 0x89, 0xEC,
        0x5D, 0x5A, 0xC3,
    ],
    // 20: sub_5450A6 (33 B)
    &[
        0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x04, 0x00, 0x00, 0x00, 0xC7,
        0x45, 0xFC, 0x01, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A,
        0x59, 0x5B, 0xC3,
    ],
    // 21: sub_4010B0 (34 B)
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x8B, 0x15, 0xE4, 0x38, 0x5C, 0x00, 0x85, 0xD2, 0x74, 0x0F,
        0x89, 0xD0, 0x31, 0xC9, 0xE8, 0x78, 0x4C, 0x14, 0x00, 0x89, 0x0D, 0xE4, 0x38, 0x5C, 0x00,
        0x5D, 0x5A, 0x59, 0xC3,
    ],
    // 22: sub_4515F0 (34 B)
    &[
        0x53, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B, 0x5D,
        0xFC, 0x8B, 0x55, 0xF8, 0xB8, 0x06, 0x00, 0x00, 0x00, 0xE8, 0x63, 0xFF, 0xFF, 0xFF, 0x89,
        0xEC, 0x5D, 0x5B, 0xC3,
    ],
    // 23: sub_451620 (34 B)
    &[
        0x53, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B, 0x5D,
        0xFC, 0x8B, 0x55, 0xF8, 0xB8, 0x03, 0x00, 0x00, 0x00, 0xE8, 0x33, 0xFF, 0xFF, 0xFF, 0x89,
        0xEC, 0x5D, 0x5B, 0xC3,
    ],
    // 24: sub_451650 (34 B)
    &[
        0x53, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B, 0x5D,
        0xFC, 0x8B, 0x55, 0xF8, 0xB8, 0x02, 0x00, 0x00, 0x00, 0xE8, 0x03, 0xFF, 0xFF, 0xFF, 0x89,
        0xEC, 0x5D, 0x5B, 0xC3,
    ],
    // 25: sub_451680 (34 B)
    &[
        0x53, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B, 0x5D,
        0xFC, 0x8B, 0x55, 0xF8, 0xB8, 0x04, 0x00, 0x00, 0x00, 0xE8, 0xD3, 0xFE, 0xFF, 0xFF, 0x89,
        0xEC, 0x5D, 0x5B, 0xC3,
    ],
    // 26: sub_4516B0 (34 B)
    &[
        0x53, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B, 0x5D,
        0xFC, 0x8B, 0x55, 0xF8, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xE8, 0xA3, 0xFE, 0xFF, 0xFF, 0x89,
        0xEC, 0x5D, 0x5B, 0xC3,
    ],
    // 27: sub_4517A0 (34 B)
    &[
        0x53, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B, 0x5D,
        0xFC, 0x8B, 0x55, 0xF8, 0xB8, 0x06, 0x00, 0x00, 0x00, 0xE8, 0x23, 0xFF, 0xFF, 0xFF, 0x89,
        0xEC, 0x5D, 0x5B, 0xC3,
    ],
];

/// Direct `call rel32` entries per row: `(offset of 0xE8, absolute target)`.
pub const R614EI_CALLS: [&[(u8, u32)]; 28] = [
    &[(12, 0x004875D0), (20, 0x004875F0)],
    &[(12, 0x00487630), (20, 0x00487650)],
    &[],
    &[(16, 0x00545470)],
    &[],
    &[(5, 0x00574CD0), (22, 0x005751A0)],
    &[],
    &[(9, 0x0046FAC0)],
    &[(9, 0x005060D0)],
    &[(9, 0x0049EA20)],
    &[(9, 0x00526630)],
    &[(9, 0x004A1670)],
    &[(9, 0x005261D0)],
    &[(9, 0x00526130)],
    &[(17, 0x00545B30), (24, 0x00545B30)],
    &[(7, 0x0056AD10), (23, 0x0056C3A0)],
    &[(12, 0x00487E40)],
    &[(12, 0x00488FB0)],
    &[(14, 0x0049CD70), (22, 0x0049D3A0)],
    &[(10, 0x00539120), (20, 0x00430CD0)],
    &[],
    &[(19, 0x00545D40)],
    &[(24, 0x00451570)],
    &[(24, 0x00451570)],
    &[(24, 0x00451570)],
    &[(24, 0x00451570)],
    &[(24, 0x00451570)],
    &[(24, 0x004516E0)],
];

/// `dword_8287C0` per dump: all 8, so bit 0 is clear in every dump.
pub const R614EI_DWORD_8287C0: [u32; 7] = [
    0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008,
];

/// `dword_7C3C18` per dump: all 0.
pub const R614EI_DWORD_7C3C18: [u32; 7] = [0; 7];

/// `dword_9E6C4C[0..16]` per dump.  Only slots 0 and 1 are non-null.
pub const R614EI_TABLE_9E6C4C: [[u32; 7]; 16] = [
    [
        0x052E0040, 0x02950040, 0x02A00040, 0x02970040, 0x02950040, 0x02950040, 0x028D0040,
    ],
    [
        0x052E0040, 0x02950040, 0x02A00040, 0x02970040, 0x02950040, 0x02950040, 0x028D0040,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
];

/// ASCII at 0x5AAED0 (same in 7/7 dumps).
pub const R614EI_STR_5AAED0: &str = "ATS0=1";

/// `dword_5C38E4` per dump: all non-zero, so the `_nfree_` branch is taken 7/7.
pub const R614EI_DWORD_5C38E4: [u32; 7] = [
    0x052E0030, 0x02950030, 0x02A00030, 0x02970030, 0x02950030, 0x02950030, 0x028D0030,
];

/// IAT value at 0x58F640 (`SetLastError`) per dump.
pub const R614EI_IAT_58F640: [u32; 7] = [
    0x7619E240, 0x7619E240, 0x7619E240, 0x7619E240, 0x7619E240, 0x7672E240, 0x7672E240,
];

/// IAT value at 0x58F538 (`GetCurrentDirectoryA`) per dump.
pub const R614EI_IAT_58F538: [u32; 7] = [
    0x761B5840, 0x761B5840, 0x761B5840, 0x761B5840, 0x761B5840, 0x76745840, 0x76745840,
];

/// VA of `dword_9E6C4C`, the 16-entry table indexed by `a1 & 0xF` (sub_545920).
pub const R614EI_545920_TABLE_VA: u32 = 0x009E6C4C;
/// VA of `dword_7C3C18`, the flag tested by sub_4A06B0.
pub const R614EI_4A06B0_GLOBAL_VA: u32 = 0x007C3C18;
/// IAT slot of `SetLastError`.
pub const R614EI_566D60_IAT_SETLASTERROR: u32 = 0x0058F640;
/// IAT slot of `GetCurrentDirectoryA`.
pub const R614EI_566D60_IAT_GETCURDIR: u32 = 0x0058F538;
/// Buffer-size argument passed to `GetCurrentDirectoryA`.
pub const R614EI_566D60_BUF_SIZE: u32 = 0x1FF;
/// VA of the "ATS0=1" string passed to sub_5751A0.
pub const R614EI_574E50_STRING_VA: u32 = 0x005AAED0;
/// Byte offset of the dword written by sub_46F780.
pub const R614EI_46F780_FIELD: u16 = 0x78;
/// Byte offset of the pointer freed first by sub_555120.
pub const R614EI_555120_FIELD: u16 = 0x10;
/// VA of `dword_5C38E4`, the pointer consumed by sub_4010B0.
pub const R614EI_4010B0_GLOBAL_VA: u32 = 0x005C38E4;
/// Byte offset of the flags byte touched by sub_487610/sub_487670/sub_4A06B0.
pub const R614EI_FLAG_OFF: u16 = 8;
/// Bits OR-ed by the 4875D0/4875F0 and 487630/487650 helper pairs.
pub const R614EI_FLAG_BITS: u8 = 0x81;
/// Bit OR-ed by sub_4A06B0 (and by 4875D0/487630 alone).
pub const R614EI_FLAG_BIT0: u8 = 1;
/// Selectors passed to sub_451570 by rows 22..26 (EA order).
pub const R614EI_451570_SELECTORS: [u32; 5] = [6, 3, 2, 4, 1];
/// Hidden eax arg passed to sub_4516E0 by sub_4517A0.
pub const R614EI_4516E0_SELECTOR: u32 = 6;
/// Row indices (into `R614EI_CODE`) of the five sub_451570 wrappers.
pub const R614EI_451570_ROWS: [u8; 5] = [22, 23, 24, 25, 26];
/// Row index of sub_4517A0 within `R614EI_CODE`.
pub const R614EI_4517A0_ROW: u8 = 27;

/// Decode the direct `call rel32` at `off` in `code` whose base EA is `ea`.
pub fn r614ei_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    if off + 5 > code.len() || code[off] != 0xE8 {
        return None;
    }
    let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
    Some(
        ea.wrapping_add(off as u32)
            .wrapping_add(5)
            .wrapping_add(rel as u32),
    )
}

/// sub_487610: `sub_4875D0(a1)` then `sub_4875F0(a1)`; each helper ORs one bit
/// (0x01 / 0x80) into byte[a1+8] when `dword_8287C0 & 1 != 0`; returns 0.
pub fn r614ei_487610(flags_at_8: &mut u8, dword_8287c0: u32) -> i32 {
    if dword_8287c0 & 1 != 0 {
        *flags_at_8 |= R614EI_FLAG_BIT0; // sub_4875D0(a1)
        *flags_at_8 |= 0x80; // sub_4875F0(a1)
    }
    0
}

/// sub_487670: `sub_487630(a1)` then `sub_487650(a1)`; each helper ORs one bit
/// (0x01 / 0x80) into byte[a1+8] when `dword_8287C0 & 1 == 0`; returns 0.
pub fn r614ei_487670(flags_at_8: &mut u8, dword_8287c0: u32) -> i32 {
    if dword_8287c0 & 1 == 0 {
        *flags_at_8 |= R614EI_FLAG_BIT0; // sub_487630(a1)
        *flags_at_8 |= 0x80; // sub_487650(a1)
    }
    0
}

/// sub_4A06B0: if `dword_7C3C18 != 0`: `byte[a1+8] |= 1`; returns 0.
pub fn r614ei_4a06b0(flags_at_8: &mut u8, dword_7c3c18: u32) -> i32 {
    if dword_7c3c18 != 0 {
        *flags_at_8 |= R614EI_FLAG_BIT0;
    }
    0
}

/// sub_545920: `entry = dword_9E6C4C[a1 & 0xF]`; `p = sub_545470(entry,0,0)`;
/// if `p != 0` return `dword[p+4]`, else return 0.
pub fn r614ei_545920(
    a1: u32,
    table_9e6c4c: &[u32; 16],
    call_545470: impl FnOnce(u32, u32, u32) -> u32,
    read_dword_4: impl FnOnce(u32) -> u32,
) -> u32 {
    let entry = table_9e6c4c[(a1 & 0xF) as usize];
    let p = call_545470(entry, 0, 0);
    if p != 0 {
        read_dword_4(p)
    } else {
        0
    }
}

/// sub_566D60: `SetLastError(0)`; return `GetCurrentDirectoryA(0x1FF, a1)`
/// (IAT slots 0x58F640 / 0x58F538).
pub fn r614ei_566d60(
    a1: u32,
    set_last_error: impl FnOnce(u32),
    get_current_directory: impl FnOnce(u32, u32) -> u32,
) -> u32 {
    set_last_error(0);
    get_current_directory(R614EI_566D60_BUF_SIZE, a1)
}

/// sub_574E50: `sub_574CD0(a1, a2)`; then `sub_5751A0` with eax=a1, edx=0x5AAED0
/// ("ATS0=1"), ebx=1; returns its BOOL.  `call_5751a0` args are (eax, edx, ebx).
pub fn r614ei_574e50(
    a1: u32,
    a2: u32,
    call_574cd0: impl FnOnce(u32, u32),
    call_5751a0: impl FnOnce(u32, u32, u32) -> i32,
) -> i32 {
    call_574cd0(a1, a2);
    call_5751a0(a1, R614EI_574E50_STRING_VA, 1)
}

/// sub_46F780: `dword[a1+0x78] = a2`; return a2 (`ret 4`: a2 is a stack arg).
pub fn r614ei_46f780(field_78: &mut u32, a2: u32) -> u32 {
    *field_78 = a2;
    a2
}

/// sub_46FD90: `sub_46FAC0()`; dead local store/inc; return 0.
pub fn r614ei_46fd90(call_46fac0: impl FnOnce()) -> i32 {
    call_46fac0();
    0
}

/// sub_477520: `sub_5060D0()`; dead local store/inc; return 0.
pub fn r614ei_477520(call_5060d0: impl FnOnce()) -> i32 {
    call_5060d0();
    0
}

/// sub_47ED60: `sub_49EA20()`; dead local store/inc; return 0.
pub fn r614ei_47ed60(call_49ea20: impl FnOnce()) -> i32 {
    call_49ea20();
    0
}

/// sub_49A470: `sub_526630()`; dead local store/inc; return 0.
pub fn r614ei_49a470(call_526630: impl FnOnce()) -> i32 {
    call_526630();
    0
}

/// sub_4A17D0: `sub_4A1670(this)` (this in ecx); dead local store/inc; return 0.
pub fn r614ei_4a17d0(this: u32, call_4a1670: impl FnOnce(u32)) -> i32 {
    call_4a1670(this);
    0
}

/// sub_4A6B00: `sub_5261D0()`; dead local store/inc; return 0.
pub fn r614ei_4a6b00(call_5261d0: impl FnOnce()) -> i32 {
    call_5261d0();
    0
}

/// sub_506470: `sub_526130()`; dead local store/inc; return 0.
pub fn r614ei_506470(call_526130: impl FnOnce()) -> i32 {
    call_526130();
    0
}

/// sub_555120: if `a1 != 0`: if `dword[a1+0x10] != 0` free it (return ignored);
/// return `free(a1)` (0x545B30 always returns 1).  Returns 0 for a1 == 0.
pub fn r614ei_555120(a1: u32, field_10: &mut u32, mut free: impl FnMut(u32) -> i32) -> i32 {
    if a1 == 0 {
        return 0;
    }
    if *field_10 != 0 {
        let _ = free(*field_10);
    }
    free(a1)
}

/// sub_56C7B0: `v3 = sub_56AD10(a2)`; return `sub_56C3A0(a1, v3, 1, 0)`.
/// `call_56c3a0` args are (eax, edx, ecx, ebx).
pub fn r614ei_56c7b0(
    a1: u32,
    a2: u32,
    call_56ad10: impl FnOnce(u32) -> u32,
    call_56c3a0: impl FnOnce(u32, u32, u32, u32) -> u32,
) -> u32 {
    let v3 = call_56ad10(a2);
    call_56c3a0(a1, v3, 1, 0)
}

/// sub_48AF20: `sub_487E40(a1)`; return a1.
pub fn r614ei_48af20(a1: u32, call_487e40: impl FnOnce(u32)) -> u32 {
    call_487e40(a1);
    a1
}

/// sub_48B090: `sub_488FB0(a1)`; return a1.
pub fn r614ei_48b090(a1: u32, call_488fb0: impl FnOnce(u32)) -> u32 {
    call_488fb0(a1);
    a1
}

/// sub_49D520: `sub_49CD70(eax=1, ecx=a2)`; `sub_49D3A0(a1)`; return 0.
pub fn r614ei_49d520(
    a1: u32,
    a2: u32,
    call_49cd70: impl FnOnce(u32, u32),
    call_49d3a0: impl FnOnce(u32),
) -> i32 {
    call_49cd70(1, a2);
    call_49d3a0(a1);
    0
}

/// sub_511660: `sub_539120()`; return `sub_430CD0()`.
/// Hex-Rays prints a phantom `double a1@<st0>` chain; the 511660 body has no x87
/// op, 539120 zeroes eax before its first call (so incoming eax is unused) and
/// 430CD0 overwrites its st0 slots with cos(0.2)/sin(0.2) from its own calls.
pub fn r614ei_511660(call_539120: impl FnOnce() -> i32, call_430cd0: impl FnOnce() -> i32) -> i32 {
    let _ = call_539120();
    call_430cd0()
}

/// sub_5450A6: returns 1 (body at unaligned 0x5450A6).
pub fn r614ei_5450a6() -> i32 {
    1
}

/// sub_4010B0: if `dword_5C38E4 != 0`: eax=dword; ecx=0; `_nfree_(eax=0x545D40)`;
/// `dword_5C38E4 = ecx` (0); return eax.  With the global 0, eax and the global
/// are unchanged.
pub fn r614ei_4010b0(
    dword_5c38e4: &mut u32,
    entry_eax: u32,
    nfree: impl FnOnce(u32) -> u32,
) -> u32 {
    if *dword_5c38e4 != 0 {
        let ax = *dword_5c38e4;
        let result = nfree(ax);
        *dword_5c38e4 = 0;
        result
    } else {
        entry_eax
    }
}

/// sub_4515F0: return `sub_451570(6, a1, a3, a2)`.
/// `dispatch` args are (eax, edx, ecx, ebx).
pub fn r614ei_4515f0(
    a1: u32,
    a2: u32,
    a3: u32,
    dispatch: impl FnOnce(u32, u32, u32, u32) -> i32,
) -> i32 {
    dispatch(R614EI_451570_SELECTORS[0], a1, a3, a2)
}

/// sub_451620: return `sub_451570(3, a1, a3, a2)`.
pub fn r614ei_451620(
    a1: u32,
    a2: u32,
    a3: u32,
    dispatch: impl FnOnce(u32, u32, u32, u32) -> i32,
) -> i32 {
    dispatch(R614EI_451570_SELECTORS[1], a1, a3, a2)
}

/// sub_451650: return `sub_451570(2, a1, a3, a2)`.
pub fn r614ei_451650(
    a1: u32,
    a2: u32,
    a3: u32,
    dispatch: impl FnOnce(u32, u32, u32, u32) -> i32,
) -> i32 {
    dispatch(R614EI_451570_SELECTORS[2], a1, a3, a2)
}

/// sub_451680: return `sub_451570(4, a1, a3, a2)`.
pub fn r614ei_451680(
    a1: u32,
    a2: u32,
    a3: u32,
    dispatch: impl FnOnce(u32, u32, u32, u32) -> i32,
) -> i32 {
    dispatch(R614EI_451570_SELECTORS[3], a1, a3, a2)
}

/// sub_4516B0: return `sub_451570(1, a1, a3, a2)`.
pub fn r614ei_4516b0(
    a1: u32,
    a2: u32,
    a3: u32,
    dispatch: impl FnOnce(u32, u32, u32, u32) -> i32,
) -> i32 {
    dispatch(R614EI_451570_SELECTORS[4], a1, a3, a2)
}

/// sub_4517A0: return `sub_4516E0(a1@edx, a3@ecx, a2@ebx)` with hidden eax=6.
/// `dispatch` args are (eax, edx, ecx, ebx).
pub fn r614ei_4517a0(
    a1: u32,
    a2: u32,
    a3: u32,
    dispatch: impl FnOnce(u32, u32, u32, u32) -> i32,
) -> i32 {
    dispatch(R614EI_4516E0_SELECTOR, a1, a3, a2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    fn fnv64(bytes: &[u8]) -> u64 {
        let mut h: u64 = 0xCBF2_9CE4_8422_2325;
        for &b in bytes {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    fn dump_table(d: usize) -> [u32; 16] {
        std::array::from_fn(|i| R614EI_TABLE_9E6C4C[i][d])
    }

    #[test]
    fn r614ei_code_bytes_hashes_and_calls_match_dump() {
        assert_eq!(R614EI_EAS.len(), 28);
        assert_eq!(
            R614EI_SIZES,
            [
                31, 31, 31, 31, 31, 31, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 33, 33, 33, 33, 33,
                34, 34, 34, 34, 34, 34, 34
            ]
        );
        assert_eq!(
            R614EI_EAS,
            [
                0x0048_7610,
                0x0048_7670,
                0x004A_06B0,
                0x0054_5920,
                0x0056_6D60,
                0x0057_4E50,
                0x0046_F780,
                0x0046_FD90,
                0x0047_7520,
                0x0047_ED60,
                0x0049_A470,
                0x004A_17D0,
                0x004A_6B00,
                0x0050_6470,
                0x0055_5120,
                0x0056_C7B0,
                0x0048_AF20,
                0x0048_B090,
                0x0049_D520,
                0x0051_1660,
                0x0054_50A6,
                0x0040_10B0,
                0x0045_15F0,
                0x0045_1620,
                0x0045_1650,
                0x0045_1680,
                0x0045_16B0,
                0x0045_17A0
            ]
        );
        let mut direct_calls = 0usize;
        for i in 0..28 {
            assert_eq!(R614EI_CODE[i].len(), R614EI_SIZES[i] as usize, "row {i}");
            assert_eq!(R614EI_CODE_FNV64[i], fnv64(R614EI_CODE[i]), "fnv row {i}");
            for &(off, target) in R614EI_CALLS[i] {
                assert_eq!(
                    r614ei_call_target(R614EI_CODE[i], R614EI_EAS[i], off as usize),
                    Some(target),
                    "call row {i} off {off}"
                );
                direct_calls += 1;
            }
            let e8 = R614EI_CODE[i].iter().filter(|b| **b == 0xE8).count();
            assert_eq!(e8, R614EI_CALLS[i].len(), "e8 count row {i}");
        }
        assert_eq!(direct_calls, 31);
        assert_eq!(
            R614EI_CODE_SHA256[0],
            "8d43240c2a8ea037a4d3bc438d5a21df8ee6de41eed2513b17f1fc18f57ba367"
        );
        assert_eq!(R614EI_CODE_FNV64[0], 0xBD17_7A6B_90C6_B79B);
        assert_eq!(
            R614EI_CODE_SHA256[27],
            "e2d969c02b906c38efda732f08d9dba66467c892e0b67c1971500cea02e96e53"
        );
        assert_eq!(R614EI_CODE_FNV64[27], 0xE905_6DD7_FD70_BAB0);
        // The two 31-byte flag-pair thunks share one body (only rel32 differs).
        assert_eq!(R614EI_CODE_SHA256[0], R614EI_CODE_SHA256[1]);
        assert_eq!(R614EI_CODE[9], R614EI_CODE[13]);
        // Absolute operands in the bodies are the dump VAs cited in the ledger.
        assert!(R614EI_CODE[2]
            .windows(4)
            .any(|w| w == &R614EI_4A06B0_GLOBAL_VA.to_le_bytes()));
        assert!(R614EI_CODE[3]
            .windows(4)
            .any(|w| w == &R614EI_545920_TABLE_VA.to_le_bytes()));
        assert!(R614EI_CODE[4]
            .windows(4)
            .any(|w| w == &R614EI_566D60_IAT_SETLASTERROR.to_le_bytes()));
        assert!(R614EI_CODE[4]
            .windows(4)
            .any(|w| w == &R614EI_566D60_IAT_GETCURDIR.to_le_bytes()));
        assert!(R614EI_CODE[4]
            .windows(5)
            .any(|w| w == &[0x68, 0xFF, 0x01, 0x00, 0x00]));
        assert!(R614EI_CODE[5]
            .windows(4)
            .any(|w| w == &R614EI_574E50_STRING_VA.to_le_bytes()));
        assert_eq!(&R614EI_CODE[6][22..25], &[0x89, 0x42, 0x78]);
        assert_eq!(&R614EI_CODE[14][8..11], &[0x8B, 0x48, 0x10]);
        assert!(R614EI_CODE[21]
            .windows(4)
            .any(|w| w == &R614EI_4010B0_GLOBAL_VA.to_le_bytes()));
        for (row, sel) in R614EI_451570_ROWS.iter().zip(R614EI_451570_SELECTORS) {
            assert_eq!(&R614EI_CODE[*row as usize][20..24], &sel.to_le_bytes());
        }
        assert_eq!(&R614EI_CODE[27][20..24], &6u32.to_le_bytes());
        assert_eq!(R614EI_4517A0_ROW, 27);
    }

    #[test]
    fn r614ei_487610_487670_flag_bits_match_dump_8287c0() {
        assert_eq!(R614EI_DWORD_8287C0, [8; 7]);
        assert_eq!(R614EI_FLAG_OFF, 8);
        assert_eq!(R614EI_FLAG_BITS, 0x81);
        for &g in &R614EI_DWORD_8287C0 {
            assert_eq!(g & 1, 0);
            let mut f = 0x40u8;
            assert_eq!(r614ei_487610(&mut f, g), 0);
            assert_eq!(f, 0x40, "487610 dump g={g:#x}: helpers no-op");
            assert_eq!(r614ei_487670(&mut f, g), 0);
            assert_eq!(f, 0xC1, "487670 dump g={g:#x}: both helper bits set");
        }
        let mut f = 0x01u8;
        assert_eq!(r614ei_487610(&mut f, 1), 0);
        assert_eq!(f, 0x81);
        let mut f = 0x01u8;
        assert_eq!(r614ei_487670(&mut f, 1), 0);
        assert_eq!(f, 0x01);
    }

    #[test]
    fn r614ei_4a06b0_sets_bit0_only_when_7c3c18_nonzero() {
        assert_eq!(R614EI_DWORD_7C3C18, [0; 7]);
        for &g in &R614EI_DWORD_7C3C18 {
            let mut f = 0xA5u8;
            assert_eq!(r614ei_4a06b0(&mut f, g), 0);
            assert_eq!(f, 0xA5, "dump g={g:#x}: bit stays clear");
        }
        let mut f = 0xA4u8;
        assert_eq!(r614ei_4a06b0(&mut f, 1), 0);
        assert_eq!(f, 0xA5);
    }

    #[test]
    fn r614ei_545920_indexes_9e6c4c_table_and_returns_field4() {
        for d in 0..7 {
            assert_ne!(R614EI_TABLE_9E6C4C[0][d], 0, "dump {d} slot 0");
            assert_ne!(R614EI_TABLE_9E6C4C[1][d], 0, "dump {d} slot 1");
            for i in 2..16 {
                assert_eq!(R614EI_TABLE_9E6C4C[i][d], 0, "dump {d} slot {i}");
            }
        }
        assert_eq!(
            R614EI_TABLE_9E6C4C[0],
            [
                0x052E_0040,
                0x0295_0040,
                0x02A0_0040,
                0x0297_0040,
                0x0295_0040,
                0x0295_0040,
                0x028D_0040
            ]
        );
        assert_eq!(
            R614EI_TABLE_9E6C4C[1],
            [
                0x052E_0040,
                0x0295_0040,
                0x02A0_0040,
                0x0297_0040,
                0x0295_0040,
                0x0295_0040,
                0x028D_0040
            ]
        );
        let table = dump_table(0);
        let seen = Cell::new((0u32, 0u32, 0u32));
        let r = r614ei_545920(
            0x30,
            &table,
            |entry, a, b| {
                seen.set((entry, a, b));
                0
            },
            |_| panic!("no field read for null lookup"),
        );
        assert_eq!(r, 0);
        assert_eq!(seen.get(), (0x052E_0040, 0, 0));
        let r = r614ei_545920(
            0x10001,
            &table,
            |entry, a, b| {
                assert_eq!((entry, a, b), (0x052E_0040, 0, 0));
                0x1234
            },
            |p| {
                assert_eq!(p, 0x1234);
                0xABCD
            },
        );
        assert_eq!(r, 0xABCD);
        let r = r614ei_545920(
            0x0E,
            &table,
            |entry, _, _| {
                assert_eq!(entry, 0);
                0
            },
            |_| panic!("slot 14 is null in pairfinal"),
        );
        assert_eq!(r, 0);
    }

    #[test]
    fn r614ei_566d60_set_last_error_then_get_current_directory() {
        assert_eq!(
            R614EI_IAT_58F640,
            [
                0x7619_E240,
                0x7619_E240,
                0x7619_E240,
                0x7619_E240,
                0x7619_E240,
                0x7672_E240,
                0x7672_E240
            ]
        );
        assert_eq!(
            R614EI_IAT_58F538,
            [
                0x761B_5840,
                0x761B_5840,
                0x761B_5840,
                0x761B_5840,
                0x761B_5840,
                0x7674_5840,
                0x7674_5840
            ]
        );
        let log = RefCell::new(Vec::<u32>::new());
        let r = r614ei_566d60(
            0x2222,
            |e| log.borrow_mut().push(e),
            |size, buf| {
                assert_eq!(size, 0x1FF);
                assert_eq!(buf, 0x2222);
                log.borrow_mut().push(size);
                0x55
            },
        );
        assert_eq!(r, 0x55);
        assert_eq!(*log.borrow(), [0, 0x1FF]);
    }

    #[test]
    fn r614ei_574e50_calls_574cd0_then_5751a0_with_ats0_string() {
        assert_eq!(R614EI_STR_5AAED0, "ATS0=1");
        assert_eq!(R614EI_574E50_STRING_VA, 0x005A_AED0);
        let log = RefCell::new(Vec::<u32>::new());
        let r = r614ei_574e50(
            0x1111,
            0x2222,
            |a1, a2| {
                log.borrow_mut().push(a1);
                log.borrow_mut().push(a2);
            },
            |eax, str_va, ebx| {
                assert_eq!(eax, 0x1111);
                assert_eq!(str_va, R614EI_574E50_STRING_VA);
                assert_eq!(ebx, 1);
                log.borrow_mut().push(str_va);
                7
            },
        );
        assert_eq!(r, 7);
        assert_eq!(*log.borrow(), [0x1111, 0x2222, 0x005A_AED0]);
    }

    #[test]
    fn r614ei_46f780_writes_field_78_and_returns_a2() {
        assert_eq!(R614EI_46F780_FIELD, 0x78);
        let mut field = 0x1111_1111u32;
        assert_eq!(r614ei_46f780(&mut field, 0x8000_0001), 0x8000_0001);
        assert_eq!(field, 0x8000_0001);
        assert_eq!(r614ei_46f780(&mut field, 0), 0);
        assert_eq!(field, 0);
    }

    #[test]
    fn r614ei_zero_thunks_call_their_dump_helper_targets() {
        let n = Cell::new(0u32);
        let bump = || n.set(n.get() + 1);
        assert_eq!(r614ei_46fd90(bump), 0);
        assert_eq!(n.get(), 1);
        assert_eq!(r614ei_477520(bump), 0);
        assert_eq!(n.get(), 2);
        assert_eq!(r614ei_47ed60(bump), 0);
        assert_eq!(n.get(), 3);
        assert_eq!(r614ei_49a470(bump), 0);
        assert_eq!(n.get(), 4);
        assert_eq!(r614ei_4a6b00(bump), 0);
        assert_eq!(n.get(), 5);
        assert_eq!(r614ei_506470(bump), 0);
        assert_eq!(n.get(), 6);
        let seen = Cell::new(0u32);
        assert_eq!(r614ei_4a17d0(0xABCD, |x| seen.set(x)), 0);
        assert_eq!(seen.get(), 0xABCD);
        let expect: [(usize, u8, u32); 7] = [
            (7, 9, 0x0046_FAC0),
            (8, 9, 0x0050_60D0),
            (9, 9, 0x0049_EA20),
            (10, 9, 0x0052_6630),
            (11, 9, 0x004A_1670),
            (12, 9, 0x0052_61D0),
            (13, 9, 0x0052_6130),
        ];
        for (row, off, target) in expect {
            assert_eq!(R614EI_CALLS[row], [(off, target)].as_slice(), "row {row}");
        }
    }

    #[test]
    fn r614ei_555120_frees_field10_then_self() {
        assert_eq!(R614EI_555120_FIELD, 0x10);
        let log = RefCell::new(Vec::<u32>::new());
        let mut field = 0x2222u32;
        let r = r614ei_555120(0x1111, &mut field, |p| {
            log.borrow_mut().push(p);
            1
        });
        assert_eq!(r, 1, "returns 545B30(a1), not a1");
        assert_eq!(*log.borrow(), [0x2222, 0x1111]);
        log.borrow_mut().clear();
        let mut field = 0u32;
        let r = r614ei_555120(0x1111, &mut field, |p| {
            log.borrow_mut().push(p);
            1
        });
        assert_eq!(r, 1);
        assert_eq!(*log.borrow(), [0x1111]);
        log.borrow_mut().clear();
        let mut field = 0x3333u32;
        let r = r614ei_555120(0, &mut field, |p| {
            log.borrow_mut().push(p);
            1
        });
        assert_eq!(r, 0);
        assert!(log.borrow().is_empty());
    }

    #[test]
    fn r614ei_56c7b0_maps_a2_then_builds_record() {
        let r = r614ei_56c7b0(
            0xAAAA,
            0x10,
            |a2| {
                assert_eq!(a2, 0x10);
                125
            },
            |eax, edx, ecx, ebx| {
                assert_eq!((eax, edx, ecx, ebx), (0xAAAA, 125, 1, 0));
                0x777
            },
        );
        assert_eq!(r, 0x777);
    }

    #[test]
    fn r614ei_48af20_48b090_call_helper_then_return_arg() {
        let seen = Cell::new(0u32);
        assert_eq!(r614ei_48af20(0x1234_5678, |x| seen.set(x)), 0x1234_5678);
        assert_eq!(seen.get(), 0x1234_5678);
        assert_eq!(r614ei_48af20(0, |_| {}), 0);
        let seen = Cell::new(0u32);
        assert_eq!(r614ei_48b090(0x8765_4321, |x| seen.set(x)), 0x8765_4321);
        assert_eq!(seen.get(), 0x8765_4321);
        assert_eq!(r614ei_48b090(0, |_| {}), 0);
    }

    #[test]
    fn r614ei_49d520_calls_49cd70_then_49d3a0() {
        let log = RefCell::new(Vec::<u32>::new());
        let r = r614ei_49d520(
            0xAAAA,
            0xBBBB,
            |sel, a2| {
                assert_eq!(sel, 1);
                assert_eq!(a2, 0xBBBB);
                log.borrow_mut().push(sel);
            },
            |a1| {
                assert_eq!(a1, 0xAAAA);
                log.borrow_mut().push(a1);
            },
        );
        assert_eq!(r, 0);
        assert_eq!(*log.borrow(), [1, 0xAAAA]);
    }

    #[test]
    fn r614ei_511660_calls_539120_then_430cd0_without_fpu_handoff() {
        let log = RefCell::new(Vec::<u32>::new());
        let r = r614ei_511660(
            || {
                log.borrow_mut().push(1);
                0x11
            },
            || {
                log.borrow_mut().push(2);
                9
            },
        );
        assert_eq!(r, 9);
        assert_eq!(*log.borrow(), [1, 2]);
        assert_eq!(
            R614EI_CALLS[19],
            [(10u8, 0x0053_9120u32), (20, 0x0043_0CD0)].as_slice()
        );
    }

    #[test]
    fn r614ei_5450a6_returns_one() {
        assert_eq!(r614ei_5450a6(), 1);
        assert_eq!(R614EI_SIZES[20], 33);
        assert!(R614EI_CODE[20].windows(4).any(|w| w == &1u32.to_le_bytes()));
        assert_eq!(R614EI_CALLS[20], &[] as &[(u8, u32)]);
    }

    #[test]
    fn r614ei_4010b0_frees_nonzero_5c38e4_across_7_dumps() {
        assert_eq!(
            R614EI_DWORD_5C38E4,
            [
                0x052E_0030,
                0x0295_0030,
                0x02A0_0030,
                0x0297_0030,
                0x0295_0030,
                0x0295_0030,
                0x028D_0030
            ]
        );
        for &g in &R614EI_DWORD_5C38E4 {
            let mut global = g;
            let seen = Cell::new(0u32);
            let r = r614ei_4010b0(&mut global, 0xDEAD_BEEF, |p| {
                seen.set(p);
                0x1234
            });
            assert_eq!(seen.get(), g);
            assert_eq!(global, 0);
            assert_eq!(r, 0x1234);
        }
        let mut global = 0u32;
        let r = r614ei_4010b0(&mut global, 0xCAFE, |_| panic!("_nfree_ must not run"));
        assert_eq!(r, 0xCAFE);
        assert_eq!(global, 0);
    }

    #[test]
    fn r614ei_451570_wrappers_forward_selectors_and_4517a0_uses_4516e0() {
        macro_rules! probe {
            ($f:ident, $sel:expr) => {{
                let seen = Cell::new((0u32, 0u32, 0u32, 0u32));
                let r = $f(0x11, 0x22, 0x33, |a, b, c, d| {
                    seen.set((a, b, c, d));
                    0x41
                });
                assert_eq!(r, 0x41);
                assert_eq!(seen.get(), ($sel, 0x11, 0x33, 0x22));
            }};
        }
        probe!(r614ei_4515f0, 6);
        probe!(r614ei_451620, 3);
        probe!(r614ei_451650, 2);
        probe!(r614ei_451680, 4);
        probe!(r614ei_4516b0, 1);
        probe!(r614ei_4517a0, 6);
        assert_eq!(R614EI_451570_SELECTORS, [6, 3, 2, 4, 1]);
        for &(row, target) in &[
            (22usize, 0x0045_1570u32),
            (23, 0x0045_1570),
            (24, 0x0045_1570),
            (25, 0x0045_1570),
            (26, 0x0045_1570),
            (27, 0x0045_16E0),
        ] {
            assert_eq!(R614EI_CALLS[row], [(24u8, target)].as_slice(), "row {row}");
        }
    }
}
