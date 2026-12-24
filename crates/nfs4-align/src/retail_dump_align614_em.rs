//! Round 614 Batch EM -- dump-numeric alignment of 28 small functions (43..47 B).
//!
//! Code bytes, relative call/branch targets and observed globals come from the seven
//! sparse read-only dumps (`pairfinal`, `gstatecheck`, `gstatecheck2`, `inputlive`,
//! `inputlive2`, `dialog`, `pause`) via `tools/research/dump_align_kit.py`, which
//! maps VAs through each `*.full.bin.ranges.json` sidecar.  No reference image or
//! perceptual metric is used.  All 28 bodies are byte-identical in 7/7 dumps
//! (`kit.code_pin`).  Every function has callers=0 in the inventory (indirect/dead
//! entries), so each translation is anchored on the dumped bytes, decoded relative
//! targets and the observed global slots.
//!
//! | # | EA | size | function | dump-disassembly semantics |
//! |---|---|---|---|---|
//! | 1 | 0x00574E20 | 43 | `sub_574E20` | 3 calls: sub_574CD0(a1,a2); sub_5751A0(a1,0x5AAEC4); sub_574EE0(a1,2*dword_5C397C) |
//! | 2 | 0x0057A200 | 43 | `sub_57A200` | ((add+mul*(a2-1))>>16)+1+[byte 0x0F==0]-(i32 dword 0x0B>>24) |
//! | 3 | 0x0057A550 | 43 | `sub_57A550` | ((add+mul*(a2-1))>>16)+1+[byte 0x11==0]-(i32 dword 0x0D>>24) |
//! | 4 | 0x0057A940 | 43 | `sub_57A940` | identical bytes to sub_57A550 (byte 0x11, dword 0x0D) |
//! | 5 | 0x0057ACC0 | 43 | `sub_57ACC0` | ((add+mul*(a2-1))>>16)+1+[byte 0x15==0]-(i32 dword 0x11>>24) |
//! | 6 | 0x0057B9A0 | 43 | `sub_57B9A0` | ((add+mul*(a2-1))>>16)+1+[byte 0x1D==0]-(i32 dword 0x19>>24) |
//! | 7 | 0x0057BDD0 | 43 | `sub_57BDD0` | identical bytes to sub_57ACC0 (byte 0x15, dword 0x11) |
//! | 8 | 0x004654D0 | 44 | `sub_4654D0` | copy 16 B @0x5B2938; sub_4801D0(&block, ecx); return sub_49FD00(0x4653E0) |
//! | 9 | 0x0048F8D0 | 44 | `sub_48F8D0` | sub_4A0D40(eax=0, edx=0x7C4B30, ecx=in); return 2 |
//! | 10 | 0x00514150 | 44 | `sub_514150` | if dword_8526B4: sub_545B30(dword,0); dword_8526B4=0; return 0 |
//! | 11 | 0x00514FC0 | 44 | `sub_514FC0` | if dword_8526BC: sub_545B30(dword,0); dword_8526BC=0; return 0 |
//! | 12 | 0x00515660 | 44 | `sub_515660` | if dword_852754: sub_545B30(dword,0); dword_852754=0; return 0 |
//! | 13 | 0x0053BE50 | 44 | `sub_53BE50` | result=(*a2==0); *a2=result; return result |
//! | 14 | 0x00557D50 | 44 | `sub_557D50` | return (memcmp(a1+4, a2+4, 8) == 0) as 0/1 |
//! | 15 | 0x0056AF80 | 44 | `sub_56AF80` | 5C6CF4=a2; 5C6CF8=arg; [arg+4]=0; A11330=arg+4*a2; [arg]=a2-2 |
//! | 16 | 0x0056FC50 | 44 | `sub_56FC50` | u8[a2+0xC] vs *u8[[a1+0x1C]]; then sub_5572A0(u32[a2+8], u32[a2+8])!=0 |
//! | 17 | 0x00497210 | 45 | `sub_497210` | sub_4EC990(a1+0x26) != 0 ? 7 : 0 |
//! | 18 | 0x004B68B0 | 45 | `sub_4B68B0` | return 1 (args only enter dead stack locals) |
//! | 19 | 0x00548C14 | 45 | `sub_548C14` | printf_(a1,&va_slot); return fflush_(0x5C4556) with ecx=0 |
//! | 20 | 0x00576840 | 45 | `sub_576840` | if [obj+0x28]==0 return obj; loop vtable[0x10](obj), then sub_576770([obj+0x14]); 0 exits |
//! | 21 | 0x00587700 | 45 | `sub_587700` | a1=[a2,0,a4,(i32)a3>>1]; *a5=0x587654; *a6=0x587650; return 0x10; ret 8 |
//! | 22 | 0x00514BF0 | 46 | `sub_514BF0` | return u32(*a1 == u32[a2+0x38]) |
//! | 23 | 0x00515E10 | 46 | `sub_515E10` | return u32(*a1 == u32[a2+0x24]) |
//! | 24 | 0x0053BE20 | 46 | `sub_53BE20` | return u32(*a1 == u32[a2+0x04]) |
//! | 25 | 0x00463750 | 47 | `sub_463750` | if a1: *a2=1; u32[dword_682108+0x58]=5; sub_505FB0(); return 0 |
//! | 26 | 0x00465500 | 47 | `sub_465500` | sub_482030(eax=0x4654D0, edx=0x4654B0); return 2 |
//! | 27 | 0x00486CE0 | 47 | `sub_486CE0` | trunc(sub_4BC7E0(a1,0)*f32[0x5963E0]) -> dword_7C470C; return it |
//! | 28 | 0x00486D10 | 47 | `sub_486D10` | trunc(sub_4BC7E0(a1,0)*f32[0x5963E4]) -> dword_7C4708; return it |

#![allow(dead_code)]

pub const R614EM_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// Entry EA of each body, in ledger order.
pub const R614EM_EAS: [u32; 28] = [
    0x00574E20, 0x0057A200, 0x0057A550, 0x0057A940, 0x0057ACC0, 0x0057B9A0, 0x0057BDD0, 0x004654D0,
    0x0048F8D0, 0x00514150, 0x00514FC0, 0x00515660, 0x0053BE50, 0x00557D50, 0x0056AF80, 0x0056FC50,
    0x00497210, 0x004B68B0, 0x00548C14, 0x00576840, 0x00587700, 0x00514BF0, 0x00515E10, 0x0053BE20,
    0x00463750, 0x00465500, 0x00486CE0, 0x00486D10,
];

/// Body size in bytes (43..47).
pub const R614EM_SIZES: [u16; 28] = [
    43, 43, 43, 43, 43, 43, 43, 44, 44, 44, 44, 44, 44, 44, 44, 44, 45, 45, 45, 45, 45, 46, 46, 46,
    47, 47, 47, 47,
];

/// SHA-256 of the dumped code bytes (identical in 7/7 dumps).
pub const R614EM_CODE_SHA256: [&str; 28] = [
    "d5a43e3bb03a3a792ac31f75933f7063c0ff6be46d161d14f4f416fae7380fd0",
    "5922284e3825f192c3098aa820a5d48e8161cccf1e4d0ec7257c16fa8e6451f8",
    "4938a2f8d5b34b431f6ed32a4e7c705cacb4f9afdee437bf5e014f46d3287ee6",
    "4938a2f8d5b34b431f6ed32a4e7c705cacb4f9afdee437bf5e014f46d3287ee6",
    "822c24775138ad0e2e811bf45c157eb75aa11f6ce4cf266b765ffb28b61e3e61",
    "a8ca899140737490a0c556c99cf9903ea58b6aa6b9e1402642640e44a79d29b3",
    "822c24775138ad0e2e811bf45c157eb75aa11f6ce4cf266b765ffb28b61e3e61",
    "b150a7e97c46f07be1373b19c15b015f4249de66e4cfcd67a2b3f1db97055c07",
    "c4af4e7c3e073eeaa69ff52ecef735d0e52925c4e8fdb4a0b8ba6431e2a44c4d",
    "37cde31da1e2f5bec0253114424c99abd1f7485c6519dab3733da343e8d442e8",
    "af557c0df1c0b2b49626d9f3ad823a492020662d0bd3cd8bd3210e90c0cc53b9",
    "d7575771993e98312ed1867e4090d283b7728138be85c1ff66deaf9fa47c80ac",
    "d92abab5ff786bde26456d2e7496ff3fcffbfc07b03b54e1885da8357e9be83c",
    "d87031a6c984e891ec883d32f816e405a5785855955292e00cc0b505b03002f6",
    "e3e76175683bbc0f8c239bd7ac25f5405f66ba690907ea7862a246bc53ece4f8",
    "639825d9c561e38876d65c78fa64ed6882068d423f682ae193bcfa5aaf74c02d",
    "8b20b4c8070131fdffff00b81fbab7f1e07433a9c0c03a55231537536540244a",
    "1299888ea6866905a4f9ab535b651bf960a0ab30e5f99f2bd48b3cc17b99cb7e",
    "8c1ec6a17b546f40e944d1f953ebf6664140ce902e6845ce9702f141cfaeb22a",
    "882866f81b40e47bc785052d3b441d73d5f504790cd92bf651fc02dbf0c45180",
    "eb963f4746e2667180c0009fb3908e6269447c715c08ba26e2b7e14593719549",
    "7106ad11fdd532f8816c3b9b12b5f3829686bf80105820da9553d3c79517b27a",
    "dfbc8edd05b9ef898e4c84abb7881d0d91b9cad63c45194a2805ac557923920c",
    "e0e87054a271f362636c244c47a6eff373922750ebf9a62aed6037015571ad67",
    "acfec1bb3d6c92d6754bbd757874edaa91f7865989e230c687c2377ace2af3e5",
    "5826a47f830e427ddc5c49cead8a2f881ed0b82908a59264427ea107631da3ed",
    "fe72b26f2b12286ee74f2a09d9f1f754e344db11bdfc59c56ae41e630cfbdfe0",
    "ed59b82707f30663ffb9da4c76ec9c80cb69d619d35437272bb20414b996290f",
];

/// FNV-1a 64 of the dumped code bytes (identical in 7/7 dumps).
pub const R614EM_CODE_FNV64: [u64; 28] = [
    0x2D2F5FF88968F5D0,
    0xE5E88B02C619DDF7,
    0x8C9A0F3E856B6A37,
    0x8C9A0F3E856B6A37,
    0x721E8E211AAD3D8F,
    0x35042F19F29E44BF,
    0x721E8E211AAD3D8F,
    0xB5E18A3E147AE345,
    0x7905C71ED737ADD5,
    0xACC76F5FA0A3CBF0,
    0x295466D47B583A42,
    0xB846929D61E64979,
    0x46672DA13C4D14F9,
    0x9B92F441016412B4,
    0x8CC8CC458CAE1663,
    0x44C10E70BDC27D12,
    0xC01A2C059AF74A0E,
    0xDEFB4C23F0E8E9B1,
    0x416C74B0FDA2959D,
    0xD94C5C1FD0C7BE8F,
    0x8EC47A2D5C1ED989,
    0x806A002E7F9176DB,
    0x8A81BB6AA71EE82F,
    0x1DDB1F8EFD9A168F,
    0x7446B351C70BEE24,
    0x27F81D6F9BE04683,
    0xE91DA11B697D8510,
    0x7A6B08797CE9FBBB,
];

/// The dumped code bytes at each EA (`pairfinal`; identical in all 7 dumps).
pub const R614EM_CODE: [&[u8]; 28] = [
    // sub_574E20
    &[
        0x53, 0x51, 0x52, 0x89, 0xC1, 0xE8, 0xA6, 0xFE, 0xFF, 0xFF, 0xBA, 0xC4, 0xAE, 0x5A, 0x00,
        0x89, 0xC8, 0x31, 0xDB, 0xE8, 0x68, 0x03, 0x00, 0x00, 0x8B, 0x15, 0x7C, 0x39, 0x5C, 0x00,
        0x89, 0xC8, 0x01, 0xD2, 0xE8, 0x99, 0x00, 0x00, 0x00, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    // sub_57A200
    &[
        0x53, 0x8B, 0x54, 0x24, 0x08, 0x8B, 0x44, 0x24, 0x0C, 0x8B, 0x5A, 0x08, 0x48, 0x0F, 0xAF,
        0xC3, 0x03, 0x42, 0x04, 0x89, 0xD1, 0xC1, 0xE8, 0x10, 0x8A, 0x5A, 0x0F, 0x40, 0x84, 0xDB,
        0x75, 0x01, 0x40, 0x8B, 0x51, 0x0B, 0xC1, 0xFA, 0x18, 0x29, 0xD0, 0x5B, 0xC3,
    ],
    // sub_57A550
    &[
        0x53, 0x8B, 0x54, 0x24, 0x08, 0x8B, 0x44, 0x24, 0x0C, 0x8B, 0x5A, 0x08, 0x48, 0x0F, 0xAF,
        0xC3, 0x03, 0x42, 0x04, 0x89, 0xD1, 0xC1, 0xE8, 0x10, 0x8A, 0x5A, 0x11, 0x40, 0x84, 0xDB,
        0x75, 0x01, 0x40, 0x8B, 0x51, 0x0D, 0xC1, 0xFA, 0x18, 0x29, 0xD0, 0x5B, 0xC3,
    ],
    // sub_57A940
    &[
        0x53, 0x8B, 0x54, 0x24, 0x08, 0x8B, 0x44, 0x24, 0x0C, 0x8B, 0x5A, 0x08, 0x48, 0x0F, 0xAF,
        0xC3, 0x03, 0x42, 0x04, 0x89, 0xD1, 0xC1, 0xE8, 0x10, 0x8A, 0x5A, 0x11, 0x40, 0x84, 0xDB,
        0x75, 0x01, 0x40, 0x8B, 0x51, 0x0D, 0xC1, 0xFA, 0x18, 0x29, 0xD0, 0x5B, 0xC3,
    ],
    // sub_57ACC0
    &[
        0x53, 0x8B, 0x54, 0x24, 0x08, 0x8B, 0x44, 0x24, 0x0C, 0x8B, 0x5A, 0x08, 0x48, 0x0F, 0xAF,
        0xC3, 0x03, 0x42, 0x04, 0x89, 0xD1, 0xC1, 0xE8, 0x10, 0x8A, 0x5A, 0x15, 0x40, 0x84, 0xDB,
        0x75, 0x01, 0x40, 0x8B, 0x51, 0x11, 0xC1, 0xFA, 0x18, 0x29, 0xD0, 0x5B, 0xC3,
    ],
    // sub_57B9A0
    &[
        0x53, 0x8B, 0x54, 0x24, 0x08, 0x8B, 0x44, 0x24, 0x0C, 0x8B, 0x5A, 0x08, 0x48, 0x0F, 0xAF,
        0xC3, 0x03, 0x42, 0x04, 0x89, 0xD1, 0xC1, 0xE8, 0x10, 0x8A, 0x5A, 0x1D, 0x40, 0x84, 0xDB,
        0x75, 0x01, 0x40, 0x8B, 0x51, 0x19, 0xC1, 0xFA, 0x18, 0x29, 0xD0, 0x5B, 0xC3,
    ],
    // sub_57BDD0
    &[
        0x53, 0x8B, 0x54, 0x24, 0x08, 0x8B, 0x44, 0x24, 0x0C, 0x8B, 0x5A, 0x08, 0x48, 0x0F, 0xAF,
        0xC3, 0x03, 0x42, 0x04, 0x89, 0xD1, 0xC1, 0xE8, 0x10, 0x8A, 0x5A, 0x15, 0x40, 0x84, 0xDB,
        0x75, 0x01, 0x40, 0x8B, 0x51, 0x11, 0xC1, 0xFA, 0x18, 0x29, 0xD0, 0x5B, 0xC3,
    ],
    // sub_4654D0
    &[
        0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x8D, 0x7D, 0xF0, 0xBE, 0x38, 0x29, 0x5B,
        0x00, 0xA5, 0xA5, 0xA5, 0xA5, 0x8D, 0x45, 0xF0, 0xE8, 0xE4, 0xAC, 0x01, 0x00, 0xB8, 0xE0,
        0x53, 0x46, 0x00, 0xE8, 0x0A, 0xA8, 0x03, 0x00, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0xC3,
    ],
    // sub_48F8D0
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xBA, 0x30, 0x4B, 0x7C, 0x00,
        0x31, 0xC0, 0xE8, 0x5A, 0x14, 0x01, 0x00, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45,
        0xFC, 0xFF, 0x45, 0xFC, 0xB8, 0x02, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    // sub_514150
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x15, 0xB4, 0x26,
        0x85, 0x00, 0x85, 0xD2, 0x74, 0x0F, 0x89, 0xD0, 0x31, 0xC9, 0xE8, 0xC2, 0x19, 0x03, 0x00,
        0x89, 0x0D, 0xB4, 0x26, 0x85, 0x00, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0xC3,
    ],
    // sub_514FC0
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x15, 0xBC, 0x26,
        0x85, 0x00, 0x85, 0xD2, 0x74, 0x0F, 0x89, 0xD0, 0x31, 0xC9, 0xE8, 0x52, 0x0B, 0x03, 0x00,
        0x89, 0x0D, 0xBC, 0x26, 0x85, 0x00, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0xC3,
    ],
    // sub_515660
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x15, 0x54, 0x27,
        0x85, 0x00, 0x85, 0xD2, 0x74, 0x0F, 0x89, 0xD0, 0x31, 0xC9, 0xE8, 0xB2, 0x04, 0x03, 0x00,
        0x89, 0x0D, 0x54, 0x27, 0x85, 0x00, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0xC3,
    ],
    // sub_53BE50
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x8B, 0x45, 0xF8,
        0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x83, 0x38, 0x00, 0x75, 0x07, 0xB8, 0x01, 0x00, 0x00,
        0x00, 0xEB, 0x02, 0x31, 0xC0, 0x8B, 0x55, 0xFC, 0x89, 0x02, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    // sub_557D50
    &[
        0x51, 0x56, 0x57, 0xB9, 0x08, 0x00, 0x00, 0x00, 0x8D, 0x7B, 0x04, 0x8D, 0x72, 0x04, 0x31,
        0xC0, 0xF3, 0xA6, 0x74, 0x05, 0x19, 0xC0, 0x83, 0xD8, 0xFF, 0x85, 0xC0, 0x75, 0x09, 0xB8,
        0x01, 0x00, 0x00, 0x00, 0x5F, 0x5E, 0x59, 0xC3, 0x31, 0xC0, 0x5F, 0x5E, 0x59, 0xC3,
    ],
    // sub_56AF80
    &[
        0x53, 0x51, 0x89, 0x15, 0xF4, 0x6C, 0x5C, 0x00, 0xA3, 0xF8, 0x6C, 0x5C, 0x00, 0x8D, 0x0C,
        0x95, 0x00, 0x00, 0x00, 0x00, 0xC7, 0x40, 0x04, 0x00, 0x00, 0x00, 0x00, 0x8D, 0x1C, 0x08,
        0x83, 0xEA, 0x02, 0x89, 0x1D, 0x30, 0x13, 0xA1, 0x00, 0x89, 0x10, 0x59, 0x5B, 0xC3,
    ],
    // sub_56FC50
    &[
        0x53, 0x51, 0x8B, 0x48, 0x1C, 0x8A, 0x5A, 0x0C, 0x3A, 0x19, 0x74, 0x08, 0xB8, 0x01, 0x00,
        0x00, 0x00, 0x59, 0x5B, 0xC3, 0x8D, 0x58, 0x04, 0x8B, 0x02, 0x8B, 0x4A, 0x08, 0x89, 0xC2,
        0x89, 0xC8, 0xE8, 0x2B, 0x76, 0xFE, 0xFF, 0x85, 0xC0, 0x75, 0xE3, 0x59, 0x5B, 0xC3,
    ],
    // sub_497210
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x8B, 0x45, 0xF8, 0x83, 0xC0, 0x26, 0xE8, 0x60, 0x57,
        0x05, 0x00, 0x85, 0xC0, 0x74, 0x05, 0xB8, 0x07, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    // sub_4B68B0
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x8B, 0x45, 0xF4,
        0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x8B, 0x45, 0xF0, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    // sub_548C14
    &[
        0x83, 0xEC, 0x04, 0x8D, 0x44, 0x24, 0x0C, 0x89, 0x04, 0x24, 0x89, 0xE0, 0x50, 0x8B, 0x54,
        0x24, 0x0C, 0x52, 0xE8, 0x45, 0xCD, 0x01, 0x00, 0x83, 0xC4, 0x08, 0xB8, 0x56, 0x45, 0x5C,
        0x00, 0x31, 0xC9, 0xE8, 0x26, 0x49, 0x00, 0x00, 0x89, 0x0C, 0x24, 0x83, 0xC4, 0x04, 0xC3,
    ],
    // sub_576840
    &[
        0x53, 0x51, 0x52, 0x89, 0xC2, 0x8B, 0x48, 0x14, 0x8B, 0x59, 0x04, 0x83, 0x78, 0x28, 0x00,
        0x74, 0x09, 0x89, 0xD0, 0xFF, 0x53, 0x10, 0x85, 0xC0, 0x75, 0x04, 0x5A, 0x59, 0x5B, 0xC3,
        0x89, 0xC8, 0xE8, 0x0B, 0xFF, 0xFF, 0xFF, 0x85, 0xC0, 0x75, 0xE8, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    // sub_587700
    &[
        0xC7, 0x40, 0x04, 0x00, 0x00, 0x00, 0x00, 0x89, 0x10, 0xD1, 0xF9, 0x89, 0x58, 0x08, 0x89,
        0x48, 0x0C, 0x8B, 0x44, 0x24, 0x04, 0xC7, 0x00, 0x54, 0x76, 0x58, 0x00, 0x8B, 0x44, 0x24,
        0x08, 0xC7, 0x00, 0x50, 0x76, 0x58, 0x00, 0xB8, 0x10, 0x00, 0x00, 0x00, 0xC2, 0x08, 0x00,
    ],
    // sub_514BF0
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x8B, 0x45, 0xF8,
        0x89, 0x45, 0xFC, 0x8B, 0x55, 0xF4, 0x8B, 0x12, 0x8B, 0x45, 0xFC, 0x3B, 0x50, 0x38, 0x75,
        0x09, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3, 0x31, 0xC0, 0x89, 0xEC, 0x5D,
        0xC3,
    ],
    // sub_515E10
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x8B, 0x45, 0xF8,
        0x89, 0x45, 0xFC, 0x8B, 0x55, 0xF4, 0x8B, 0x12, 0x8B, 0x45, 0xFC, 0x3B, 0x50, 0x24, 0x75,
        0x09, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3, 0x31, 0xC0, 0x89, 0xEC, 0x5D,
        0xC3,
    ],
    // sub_53BE20
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x8B, 0x45, 0xF8,
        0x89, 0x45, 0xFC, 0x8B, 0x55, 0xF4, 0x8B, 0x12, 0x8B, 0x45, 0xFC, 0x3B, 0x50, 0x04, 0x75,
        0x09, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3, 0x31, 0xC0, 0x89, 0xEC, 0x5D,
        0xC3,
    ],
    // sub_463750
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x83, 0x7D, 0xF8,
        0x00, 0x74, 0x17, 0x8B, 0x45, 0xFC, 0xC6, 0x00, 0x01, 0xA1, 0x08, 0x21, 0x68, 0x00, 0xC7,
        0x40, 0x58, 0x05, 0x00, 0x00, 0x00, 0xE8, 0x37, 0x28, 0x0A, 0x00, 0x31, 0xC0, 0x89, 0xEC,
        0x5D, 0xC3,
    ],
    // sub_465500
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xBA, 0xB0, 0x54, 0x46, 0x00,
        0xB8, 0xD0, 0x54, 0x46, 0x00, 0xE8, 0x17, 0xCB, 0x01, 0x00, 0x8B, 0x45, 0xF8, 0x89, 0x45,
        0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0xB8, 0x02, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D,
        0x5A, 0xC3,
    ],
    // sub_486CE0
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x31, 0xD2,
        0xE8, 0xEC, 0x5A, 0x03, 0x00, 0xD8, 0x0D, 0xE0, 0x63, 0x59, 0x00, 0xE8, 0x29, 0xFF, 0x0B,
        0x00, 0xDB, 0x5D, 0xFC, 0x8B, 0x45, 0xFC, 0xA3, 0x0C, 0x47, 0x7C, 0x00, 0x89, 0xEC, 0x5D,
        0x5A, 0xC3,
    ],
    // sub_486D10
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x31, 0xD2,
        0xE8, 0xBC, 0x5A, 0x03, 0x00, 0xD8, 0x0D, 0xE4, 0x63, 0x59, 0x00, 0xE8, 0xF9, 0xFE, 0x0B,
        0x00, 0xDB, 0x5D, 0xFC, 0x8B, 0x45, 0xFC, 0xA3, 0x08, 0x47, 0x7C, 0x00, 0x89, 0xEC, 0x5D,
        0x5A, 0xC3,
    ],
];

/// Direct `call rel32` instructions as `(offset-in-body, target)`.
pub const R614EM_CALLS: [&[(u8, u32)]; 28] = [
    &[(5, 0x00574CD0), (19, 0x005751A0), (34, 0x00574EE0)],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[(23, 0x004801D0), (33, 0x0049FD00)],
    &[(17, 0x004A0D40)],
    &[(25, 0x00545B30)],
    &[(25, 0x00545B30)],
    &[(25, 0x00545B30)],
    &[],
    &[],
    &[],
    &[(32, 0x005572A0)],
    &[(27, 0x004EC990)],
    &[],
    &[(18, 0x00565970), (33, 0x0054D560)],
    &[(32, 0x00576770)],
    &[],
    &[],
    &[],
    &[],
    &[(36, 0x00505FB0)],
    &[(20, 0x00482030)],
    &[(15, 0x004BC7E0), (26, 0x00546C28)],
    &[(15, 0x004BC7E0), (26, 0x00546C28)],
];

/// Conditional `jcc rel8` instructions as `(offset-in-body, target)`.
pub const R614EM_BRANCHES: [&[(u8, u32)]; 28] = [
    &[],
    &[(30, 0x0057A221)],
    &[(30, 0x0057A571)],
    &[(30, 0x0057A961)],
    &[(30, 0x0057ACE1)],
    &[(30, 0x0057B9C1)],
    &[(30, 0x0057BDF1)],
    &[],
    &[],
    &[(19, 0x00514174)],
    &[(19, 0x00514FE4)],
    &[(19, 0x00515684)],
    &[(24, 0x0053BE71)],
    &[(18, 0x00557D69), (27, 0x00557D76)],
    &[],
    &[(10, 0x0056FC64), (39, 0x0056FC5C)],
    &[(34, 0x00497239)],
    &[],
    &[],
    &[(15, 0x0057685A), (24, 0x0057685E), (39, 0x00576851)],
    &[],
    &[(29, 0x00514C18)],
    &[(29, 0x00515E38)],
    &[(29, 0x0053BE48)],
    &[(16, 0x00463779)],
    &[],
    &[],
    &[],
];

// ---------------------------------------------------------------------------
// Relative-branch decoding and FNV-1a helpers (used by the code-byte test).
// ---------------------------------------------------------------------------

/// FNV-1a 64 over the dumped body bytes (matches `R614EM_CODE_FNV64`).
pub fn r614em_fnv64(bytes: &[u8]) -> u64 {
    let mut h = 0xCBF2_9CE4_8422_2325u64;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

/// Decode a `rel32` at `off + 1..off + 5` relative to the end of the instruction.
pub fn r614em_rel32(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let bytes = code.get(off + 1..off + 5)?;
    let rel = i32::from_le_bytes(bytes.try_into().ok()?);
    Some(ea.wrapping_add(off as u32 + 5).wrapping_add(rel as u32))
}

/// Decode a `rel8` at `off + 1` relative to the end of the 2-byte instruction.
pub fn r614em_rel8(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let rel = *code.get(off + 1)? as i8 as i32;
    Some(ea.wrapping_add(off as u32 + 2).wrapping_add(rel as u32))
}

// ---------------------------------------------------------------------------
// Dump-observed constants (7 values in R614EM_DUMPS order, unless noted).
// ---------------------------------------------------------------------------

/// `dword_5C397C` = 128 (0x80) in 7/7 dumps.
pub const R614EM_DWORD_5C397C: [u32; 7] = [0x80; 7];
/// `dword_682108` = 0 (null at capture) in 7/7 dumps.
pub const R614EM_DWORD_682108: [u32; 7] = [0; 7];
/// `dword_7C470C` = 100 in 7/7 dumps.
pub const R614EM_DWORD_7C470C: [u32; 7] = [100; 7];
/// `dword_7C4708` = 100 in 7/7 dumps.
pub const R614EM_DWORD_7C4708: [u32; 7] = [100; 7];
/// `dword_8526B4` = 0 in 7/7 dumps.
pub const R614EM_DWORD_8526B4: [u32; 7] = [0; 7];
/// `dword_8526BC` = 0 in 7/7 dumps.
pub const R614EM_DWORD_8526BC: [u32; 7] = [0; 7];
/// `dword_852754` = 0 in 7/7 dumps.
pub const R614EM_DWORD_852754: [u32; 7] = [0; 7];
/// `dword_5C6CF4` = 0x3800 = 14336 in 7/7 dumps.
pub const R614EM_DWORD_5C6CF4: [u32; 7] = [0x3800; 7];
/// Starting global pointer of the 0x3800-entry ring in `pairfinal`.
pub const R614EM_5C6CF8_PAIRFINAL: u32 = 0x052E_00A0;
/// End pointer `dword_A11330` in `pairfinal`.
pub const R614EM_A11330_PAIRFINAL: u32 = 0x052E_E0A0;
/// Raw bits of `f32_5963E0` = 0x42C80000 = 100.0 in 7/7 dumps.
pub const R614EM_F32_5963E0_BITS: [u32; 7] = [0x42C8_0000; 7];
/// Raw bits of `f32_5963E4` = 0x42C80000 = 100.0 in 7/7 dumps.
pub const R614EM_F32_5963E4_BITS: [u32; 7] = [0x42C8_0000; 7];
/// `f32_5963E0` as a Rust float.
pub const R614EM_F32_5963E0: f32 = 100.0;
/// `f32_5963E4` as a Rust float.
pub const R614EM_F32_5963E4: f32 = 100.0;

/// First 8 bytes at 0x005AAEC4: `41 54 44 00 54 00 00 00` ("ATD\0T\0\0\0"), 7/7.
pub const R614EM_5AAEC4_HEAD: [u8; 8] = [0x41, 0x54, 0x44, 0x00, 0x54, 0x00, 0x00, 0x00];
/// 16 bytes copied from 0x005B2938 in `sub_4654D0` (7/7).
pub const R614EM_5B2938_BYTES: [u8; 16] = [
    0x00, 0x00, 0x48, 0x42, 0x00, 0x00, 0x20, 0x41, 0x00, 0x00, 0xC8, 0x43, 0x00, 0x80, 0x1D, 0x44,
];
/// First 8 bytes at 0x007C4B30: `52 69 76 65 72 00 31 00` ("River\0" "1\0"), 7/7.
pub const R614EM_7C4B30_HEAD: [u8; 8] = [0x52, 0x69, 0x76, 0x65, 0x72, 0x00, 0x31, 0x00];
/// FNV-1a 64 of 8 code bytes at 0x004653E0 (7/7).
pub const R614EM_AUX_4653E0_FNV64: u64 = 0x28A3_157D_C7A0_A789;
/// FNV-1a 64 of 8 code bytes at 0x004654B0 (7/7).
pub const R614EM_AUX_4654B0_FNV64: u64 = 0x312F_EB9D_442F_BB41;
/// FNV-1a 64 of 5 code bytes at 0x00587650 (7/7).
pub const R614EM_AUX_587650_FNV64: u64 = 0x897C_3CAB_ADBF_9D86;
/// FNV-1a 64 of 8 code bytes at 0x00587654 (7/7).
pub const R614EM_AUX_587654_FNV64: u64 = 0x838E_7936_0BD7_000C;

// ---------------------------------------------------------------------------
// sub_574E20: sub_574CD0(a1,a2); sub_5751A0(a1,0x5AAEC4); sub_574EE0(a1,2*[0x5C397C])
// ---------------------------------------------------------------------------

/// Literal `edx = 0x5AAEC4` passed to `sub_5751A0`.
pub const R614EM_574E20_FMT: u32 = 0x005A_AEC4;
/// `call +5` target.
pub const R614EM_574E20_CD0: u32 = 0x0057_4CD0;
/// `call +19` target.
pub const R614EM_574E20_1A0: u32 = 0x0057_51A0;
/// `call +34` target.
pub const R614EM_574E20_EE0: u32 = 0x0057_4EE0;

/// `sub_574E20`: three calls in order (`a1` in eax; `a2` only reaches the first).
pub fn r614em_574e20(
    a1: u32,
    a2: u32,
    dword_5c397c: u32,
    mut call_574cd0: impl FnMut(u32, u32),
    mut call_5751a0: impl FnMut(u32, u32),
    mut call_574ee0: impl FnMut(u32, u32) -> u32,
) -> u32 {
    call_574cd0(a1, a2);
    call_5751a0(a1, R614EM_574E20_FMT);
    call_574ee0(a1, dword_5c397c.wrapping_mul(2))
}

// ---------------------------------------------------------------------------
// sub_57A200/57A550/57A940/57ACC0/57B9A0/57BDD0: u32 table value formula
// ---------------------------------------------------------------------------

pub const R614EM_57A200_BYTE: usize = 0x0F;
pub const R614EM_57A200_DWORD: usize = 0x0B;
pub const R614EM_57A550_BYTE: usize = 0x11;
pub const R614EM_57A550_DWORD: usize = 0x0D;
pub const R614EM_57A940_BYTE: usize = 0x11;
pub const R614EM_57A940_DWORD: usize = 0x0D;
pub const R614EM_57ACC0_BYTE: usize = 0x15;
pub const R614EM_57ACC0_DWORD: usize = 0x11;
pub const R614EM_57B9A0_BYTE: usize = 0x1D;
pub const R614EM_57B9A0_DWORD: usize = 0x19;
pub const R614EM_57BDD0_BYTE: usize = 0x15;
pub const R614EM_57BDD0_DWORD: usize = 0x11;

/// Shared body of the six `sub_57A2xx` wrappers:
/// `(([a1+4] + [a1+8]*(a2-1)) >> 16) + 1 + ([a1+byte_off]==0) - ([a1+dword_off] >> 24)`.
/// The last term is a sign-extended top byte, i.e. `(i32 dword) >> 24`.
pub fn r614em_57axxx(buf: &[u8; 32], byte_off: usize, dword_off: usize, a2: u32) -> u32 {
    let add = u32::from_le_bytes(buf[4..8].try_into().unwrap());
    let mul = u32::from_le_bytes(buf[8..12].try_into().unwrap());
    let sum = add.wrapping_add(mul.wrapping_mul(a2.wrapping_sub(1)));
    let mut v = (sum >> 16).wrapping_add(1);
    if buf[byte_off] == 0 {
        v = v.wrapping_add(1);
    }
    let top = i32::from_le_bytes(buf[dword_off..dword_off + 4].try_into().unwrap()) >> 24;
    v.wrapping_sub(top as u32)
}

pub fn r614em_57a200(buf: &[u8; 32], a2: u32) -> u32 {
    r614em_57axxx(buf, R614EM_57A200_BYTE, R614EM_57A200_DWORD, a2)
}
pub fn r614em_57a550(buf: &[u8; 32], a2: u32) -> u32 {
    r614em_57axxx(buf, R614EM_57A550_BYTE, R614EM_57A550_DWORD, a2)
}
pub fn r614em_57a940(buf: &[u8; 32], a2: u32) -> u32 {
    r614em_57axxx(buf, R614EM_57A940_BYTE, R614EM_57A940_DWORD, a2)
}
pub fn r614em_57acc0(buf: &[u8; 32], a2: u32) -> u32 {
    r614em_57axxx(buf, R614EM_57ACC0_BYTE, R614EM_57ACC0_DWORD, a2)
}
pub fn r614em_57b9a0(buf: &[u8; 32], a2: u32) -> u32 {
    r614em_57axxx(buf, R614EM_57B9A0_BYTE, R614EM_57B9A0_DWORD, a2)
}
pub fn r614em_57bdd0(buf: &[u8; 32], a2: u32) -> u32 {
    r614em_57axxx(buf, R614EM_57BDD0_BYTE, R614EM_57BDD0_DWORD, a2)
}

// ---------------------------------------------------------------------------
// sub_4654D0: copy 16 B from 0x5B2938; sub_4801D0(&block, ecx); sub_49FD00(0x4653E0)
// ---------------------------------------------------------------------------

pub const R614EM_5B2938: u32 = 0x005B_2938;
pub const R614EM_4653E0: u32 = 0x0046_53E0;
pub const R614EM_4801D0: u32 = 0x0048_01D0;
pub const R614EM_49FD00: u32 = 0x0049_FD00;

/// `sub_4654D0`: copies the dumped 16-byte block (f32 50, 10, 400, 630), passes
/// `&block` in eax and the incoming ecx through to `sub_4801D0`, then calls
/// `sub_49FD00(0x004653E0)` and returns its eax.
pub fn r614em_4654d0(
    ecx_in: u32,
    mut call_4801d0: impl FnMut([u8; 16], u32),
    mut call_49fd00: impl FnMut(u32) -> u32,
) -> u32 {
    call_4801d0(R614EM_5B2938_BYTES, ecx_in);
    call_49fd00(R614EM_4653E0)
}

// ---------------------------------------------------------------------------
// sub_48F8D0: sub_4A0D40(eax=0, edx=0x7C4B30, ecx=in); return 2
// ---------------------------------------------------------------------------

pub const R614EM_7C4B30: u32 = 0x007C_4B30;
pub const R614EM_4A0D40: u32 = 0x004A_0D40;

/// `sub_48F8D0`: `eax=0`, `edx=0x007C4B30`, `ecx` unchanged; returns 2.
pub fn r614em_48f8d0(ecx_in: u32, mut call_4a0d40: impl FnMut(u32, u32, u32)) -> u32 {
    call_4a0d40(0, R614EM_7C4B30, ecx_in);
    2
}

// ---------------------------------------------------------------------------
// sub_514150 / sub_514FC0 / sub_515660: if nonzero free it and store 0; return 0
// ---------------------------------------------------------------------------

pub const R614EM_545B30: u32 = 0x0054_5B30;

fn r614em_cleanup(global: u32, call_545b30: impl FnOnce(u32, u32)) -> (u32, u32) {
    if global != 0 {
        call_545b30(global, 0);
    }
    (0, 0)
}

/// `sub_514150`: `if (dword_8526B4 != 0) { sub_545B30(dword,0); dword_8526B4=0; } return 0`.
/// Returns `(eax, final dword_8526B4)`.
pub fn r614em_514150(global: u32, call_545b30: impl FnOnce(u32, u32)) -> (u32, u32) {
    r614em_cleanup(global, call_545b30)
}
/// `sub_514FC0`: same body with `dword_8526BC`.
pub fn r614em_514fc0(global: u32, call_545b30: impl FnOnce(u32, u32)) -> (u32, u32) {
    r614em_cleanup(global, call_545b30)
}
/// `sub_515660`: same body with `dword_852754`.
pub fn r614em_515660(global: u32, call_545b30: impl FnOnce(u32, u32)) -> (u32, u32) {
    r614em_cleanup(global, call_545b30)
}

// ---------------------------------------------------------------------------
// sub_53BE50: BOOL *a2 = (*a2 == 0); returns the new *a2
// ---------------------------------------------------------------------------

pub fn r614em_53be50(a2: &mut u32) -> u32 {
    let result = if *a2 == 0 { 1 } else { 0 };
    *a2 = result;
    result
}

// ---------------------------------------------------------------------------
// sub_557D50: returns (memcmp(a1+4, a2+4, 8) == 0) as 0/1
// ---------------------------------------------------------------------------

pub fn r614em_557d50(a1: &[u8], a2: &[u8]) -> u32 {
    (a1.get(4..12) == a2.get(4..12)) as u32
}

// ---------------------------------------------------------------------------
// sub_56AF80: initialise a ring descriptor at `result` for `a2` entries
// ---------------------------------------------------------------------------

pub const R614EM_5C6CF4: u32 = 0x005C_6CF4;
pub const R614EM_5C6CF8: u32 = 0x005C_6CF8;
pub const R614EM_A11330: u32 = 0x00A1_1330;

/// `sub_56AF80`: `dword_5C6CF4=a2; dword_5C6CF8=result; result[1]=0;
/// dword_A11330=result+4*a2; result[0]=a2-2; return result`.
pub fn r614em_56af80(result: u32, a2: u32, mut write32: impl FnMut(u32, u32)) -> u32 {
    write32(R614EM_5C6CF4, a2);
    write32(R614EM_5C6CF8, result);
    write32(result.wrapping_add(4), 0);
    write32(R614EM_A11330, result.wrapping_add(a2.wrapping_mul(4)));
    write32(result, a2.wrapping_sub(2));
    result
}

// ---------------------------------------------------------------------------
// sub_56FC50: tag compare, then sub_5572A0([a2+8], [a2+8]); nonzero -> 1
// ---------------------------------------------------------------------------

pub const R614EM_56FC50_CMP_OFF: usize = 0x1C;
pub const R614EM_56FC50_TAG_OFF: usize = 0x0C;
pub const R614EM_56FC50_ARG_OFF: usize = 0x08;

/// `sub_56FC50`: compares `u8[a2+0xC]` with `*u8[[a1+0x1C]]`; on equality calls
/// `sub_5572A0(u32[a2+8], u32[a2+8])` and returns 1 if either check is nonzero.
pub fn r614em_56fc50(
    a1_deref_byte: u8,
    a2_tag: u8,
    a2_v8: u32,
    mut call_5572a0: impl FnMut(u32, u32) -> u32,
) -> u32 {
    if a2_tag != a1_deref_byte {
        return 1;
    }
    (call_5572a0(a2_v8, a2_v8) != 0) as u32
}

// ---------------------------------------------------------------------------
// sub_497210: return sub_4EC990(a1+0x26) != 0 ? 7 : 0
// ---------------------------------------------------------------------------

pub const R614EM_497210_DELTA: u32 = 0x26;
pub const R614EM_4EC990: u32 = 0x004E_C990;

pub fn r614em_497210(a1: u32, mut call_4ec990: impl FnMut(u32) -> u32) -> u32 {
    let r = call_4ec990(a1.wrapping_add(R614EM_497210_DELTA));
    if r != 0 {
        7
    } else {
        r
    }
}

// ---------------------------------------------------------------------------
// sub_4B68B0: returns 1 (only dead stack locals)
// ---------------------------------------------------------------------------

pub fn r614em_4b68b0() -> u32 {
    1
}

// ---------------------------------------------------------------------------
// sub_548C14: printf_(fmt, va_list); return fflush_(0x5C4556)
// ---------------------------------------------------------------------------

pub const R614EM_548C14_STREAM: u32 = 0x005C_4556;
pub const R614EM_565970: u32 = 0x0056_5970;
pub const R614EM_54D560: u32 = 0x0054_D560;
/// `printf_`'s second argument is the stack slot at `esp_in - 4`.
pub const R614EM_548C14_VA_LIST_OFFSET: u32 = 0xFFFF_FFFC;

/// `sub_548C14`: forwards `(fmt, &va_slot)` to `printf_` (0x565970), then calls
/// `fflush_` (0x54D560) with `eax=0x5C4556, ecx=0` and returns its eax.
pub fn r614em_548c14(
    esp_in: u32,
    fmt: u32,
    mut call_565970: impl FnMut(u32, u32),
    mut call_54d560: impl FnMut(u32, u32) -> u32,
) -> u32 {
    call_565970(fmt, esp_in.wrapping_add(R614EM_548C14_VA_LIST_OFFSET));
    call_54d560(R614EM_548C14_STREAM, 0)
}

// ---------------------------------------------------------------------------
// sub_576840: loop while the vtable slot and sub_576770 report work
// ---------------------------------------------------------------------------

pub const R614EM_576840_PTR_OFF: u32 = 0x14;
pub const R614EM_576840_FLAG_OFF: u32 = 0x28;
pub const R614EM_576770: u32 = 0x0057_6770;

/// `sub_576840`: if `[obj+0x28]==0` returns obj. Otherwise loops:
/// call `[[[obj+0x14]+4]+0x10](obj)`; return 0 if it returns 0;
/// call `sub_576770([obj+0x14])`; return 0 if that returns 0; else repeat.
pub fn r614em_576840(
    obj: u32,
    field14: u32,
    field28: u32,
    mut call_vtable_10: impl FnMut(u32) -> u32,
    mut call_576770: impl FnMut(u32) -> u32,
) -> u32 {
    if field28 == 0 {
        return obj;
    }
    loop {
        if call_vtable_10(obj) == 0 {
            return 0;
        }
        if call_576770(field14) == 0 {
            return 0;
        }
    }
}

// ---------------------------------------------------------------------------
// sub_587700: fill a 4-dword descriptor and two callback pointers; return 16
// ---------------------------------------------------------------------------

pub const R614EM_587650: u32 = 0x0058_7650;
pub const R614EM_587654: u32 = 0x0058_7654;

/// `sub_587700`: `a1[1]=0; a1[0]=a2; a1[2]=a4; a1[3]=(i32)a3>>1;
/// *a5=0x587654; *a6=0x587650; return 0x10` (then `ret 8`).
pub fn r614em_587700(
    a1: &mut [u32; 4],
    a2: u32,
    a3: u32,
    a4: u32,
    a5: &mut u32,
    a6: &mut u32,
) -> u32 {
    a1[1] = 0;
    a1[0] = a2;
    a1[2] = a4;
    a1[3] = ((a3 as i32) >> 1) as u32;
    *a5 = R614EM_587654;
    *a6 = R614EM_587650;
    0x10
}

// ---------------------------------------------------------------------------
// sub_514BF0 / sub_515E10 / sub_53BE20: *a1 == *(u32*)(a2 + offset)
// ---------------------------------------------------------------------------

fn r614em_compare_dword_at(a1: &[u8], a2: &[u8], off: usize) -> u32 {
    let (Some(lhs), Some(rhs)) = (a1.get(..4), a2.get(off..off + 4)) else {
        return 0;
    };
    (lhs == rhs) as u32
}

pub const R614EM_514BF0_OFF: usize = 0x38;
pub const R614EM_515E10_OFF: usize = 0x24;
pub const R614EM_53BE20_OFF: usize = 0x04;

pub fn r614em_514bf0(a1: &[u8], a2: &[u8]) -> u32 {
    r614em_compare_dword_at(a1, a2, R614EM_514BF0_OFF)
}
pub fn r614em_515e10(a1: &[u8], a2: &[u8]) -> u32 {
    r614em_compare_dword_at(a1, a2, R614EM_515E10_OFF)
}
pub fn r614em_53be20(a1: &[u8], a2: &[u8]) -> u32 {
    r614em_compare_dword_at(a1, a2, R614EM_53BE20_OFF)
}

// ---------------------------------------------------------------------------
// sub_463750: if a1 != 0 set *a2=1, [dword_682108+0x58]=5, call sub_505FB0()
// ---------------------------------------------------------------------------

pub const R614EM_682108: u32 = 0x0068_2108;
pub const R614EM_463750_STATE_OFF: u32 = 0x58;
pub const R614EM_505FB0: u32 = 0x0050_5FB0;

pub fn r614em_463750(
    a1: u32,
    a2: u32,
    global_682108: u32,
    mut write8: impl FnMut(u32, u8),
    mut write32: impl FnMut(u32, u32),
    mut call_505fb0: impl FnMut(),
) -> u32 {
    if a1 != 0 {
        write8(a2, 1);
        write32(global_682108.wrapping_add(R614EM_463750_STATE_OFF), 5);
        call_505fb0();
    }
    0
}

// ---------------------------------------------------------------------------
// sub_465500: sub_482030(eax=0x4654D0, edx=0x4654B0); return 2
// ---------------------------------------------------------------------------

pub const R614EM_4654D0: u32 = 0x0046_54D0;
pub const R614EM_4654B0: u32 = 0x0046_54B0;
pub const R614EM_482030: u32 = 0x0048_2030;

pub fn r614em_465500(mut call_482030: impl FnMut(u32, u32)) -> u32 {
    call_482030(R614EM_4654D0, R614EM_4654B0);
    2
}

// ---------------------------------------------------------------------------
// sub_486CE0 / sub_486D10: trunc(sub_4BC7E0(a1,0) * 100.0) -> dword slot; return it
// ---------------------------------------------------------------------------

pub const R614EM_5963E0: u32 = 0x0059_63E0;
pub const R614EM_5963E4: u32 = 0x0059_63E4;
pub const R614EM_7C470C: u32 = 0x007C_470C;
pub const R614EM_7C4708: u32 = 0x007C_4708;
pub const R614EM_4BC7E0: u32 = 0x004B_C7E0;
pub const R614EM_546C28: u32 = 0x0054_6C28;

fn r614em_scale_trunc_store(
    a1: u32,
    factor: f32,
    sample_4bc7e0: impl FnOnce(u32) -> f64,
    store: impl FnOnce(i32),
) -> i32 {
    let v = sample_4bc7e0(a1) * factor as f64;
    let r = v.trunc() as i32;
    store(r);
    r
}

/// `sub_486CE0`: `dword_7C470C = (i32)trunc(sub_4BC7E0(a1,0) * f32[0x5963E0])`;
/// the body calls the x87 truncation helper at 0x546C28 before `fistp`.
pub fn r614em_486ce0(
    a1: u32,
    sample_4bc7e0: impl FnOnce(u32) -> f64,
    store: impl FnOnce(i32),
) -> i32 {
    r614em_scale_trunc_store(a1, R614EM_F32_5963E0, sample_4bc7e0, store)
}

/// `sub_486D10`: same body with `f32[0x5963E4]` and `dword_7C4708`.
pub fn r614em_486d10(
    a1: u32,
    sample_4bc7e0: impl FnOnce(u32) -> f64,
    store: impl FnOnce(i32),
) -> i32 {
    r614em_scale_trunc_store(a1, R614EM_F32_5963E4, sample_4bc7e0, store)
}

// ---------------------------------------------------------------------------
// Tests.
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn r614em_code_pins_and_relative_flow_match_tables() {
        assert_eq!(R614EM_EAS.len(), 28);
        for i in 0..28 {
            let code = R614EM_CODE[i];
            assert_eq!(code.len(), R614EM_SIZES[i] as usize, "size i={i}");
            assert_eq!(r614em_fnv64(code), R614EM_CODE_FNV64[i], "fnv i={i}");
            for &(off, target) in R614EM_CALLS[i] {
                assert_eq!(code[off as usize], 0xE8, "call opcode i={i} off={off}");
                assert_eq!(
                    r614em_rel32(code, R614EM_EAS[i], off as usize),
                    Some(target),
                    "call target i={i} off={off}"
                );
            }
            for &(off, target) in R614EM_BRANCHES[i] {
                assert_eq!(
                    r614em_rel8(code, R614EM_EAS[i], off as usize),
                    Some(target),
                    "branch target i={i} off={off}"
                );
            }
        }
    }

    #[test]
    fn r614em_574e20_calls_fmt_and_doubled_5c397c() {
        assert_eq!(R614EM_DWORD_5C397C, [0x80; 7]);
        assert_eq!(
            R614EM_5AAEC4_HEAD,
            [0x41, 0x54, 0x44, 0x00, 0x54, 0x00, 0x00, 0x00]
        );
        let mut c1 = (0u32, 0u32);
        let mut c2 = (0u32, 0u32);
        let mut c3 = (0u32, 0u32);
        let ret = r614em_574e20(
            0x1111,
            0x2222,
            R614EM_DWORD_5C397C[0],
            |a, b| c1 = (a, b),
            |a, b| c2 = (a, b),
            |a, b| {
                c3 = (a, b);
                0x77
            },
        );
        assert_eq!(c1, (0x1111, 0x2222));
        assert_eq!(c2, (0x1111, R614EM_574E20_FMT));
        assert_eq!(c3, (0x1111, 0x100));
        assert_eq!(ret, 0x77);
    }

    #[test]
    fn r614em_57a2xx_table_formula() {
        type F = fn(&[u8; 32], u32) -> u32;
        let cases: [(&str, F, usize, usize); 6] = [
            (
                "57A200",
                r614em_57a200,
                R614EM_57A200_BYTE,
                R614EM_57A200_DWORD,
            ),
            (
                "57A550",
                r614em_57a550,
                R614EM_57A550_BYTE,
                R614EM_57A550_DWORD,
            ),
            (
                "57A940",
                r614em_57a940,
                R614EM_57A940_BYTE,
                R614EM_57A940_DWORD,
            ),
            (
                "57ACC0",
                r614em_57acc0,
                R614EM_57ACC0_BYTE,
                R614EM_57ACC0_DWORD,
            ),
            (
                "57B9A0",
                r614em_57b9a0,
                R614EM_57B9A0_BYTE,
                R614EM_57B9A0_DWORD,
            ),
            (
                "57BDD0",
                r614em_57bdd0,
                R614EM_57BDD0_BYTE,
                R614EM_57BDD0_DWORD,
            ),
        ];
        for (name, f, byte_off, dword_off) in cases {
            let mut b = [0u8; 32];
            b[4..8].copy_from_slice(&0x2000u32.to_le_bytes());
            b[8..12].copy_from_slice(&0x0001_0000u32.to_le_bytes());
            b[dword_off + 3] = 0xFE; // top byte sign-extends to -2
            b[byte_off] = 0;
            assert_eq!(f(&b, 3), 6, "{name}: value, flag byte 0");
            b[byte_off] = 1;
            assert_eq!(f(&b, 3), 5, "{name}: value, flag byte 1");
            // a2=0 makes (a2-1)=u32::MAX; with mul=1/add=0 the huge sum wraps.
            let mut z = b;
            z[4..8].fill(0);
            z[8..12].copy_from_slice(&1u32.to_le_bytes());
            assert_eq!(f(&z, 0), 0x1_0002, "{name}: wrapping a2-1");
        }
        assert_eq!(R614EM_CODE[2], R614EM_CODE[3]);
        assert_eq!(R614EM_CODE[4], R614EM_CODE[6]);
    }

    #[test]
    fn r614em_4654d0_copies_rect_block_and_calls_49fd00() {
        let mut f = [0f32; 4];
        for (i, slot) in f.iter_mut().enumerate() {
            *slot = f32::from_le_bytes(R614EM_5B2938_BYTES[i * 4..i * 4 + 4].try_into().unwrap());
        }
        assert_eq!(f, [50.0, 10.0, 400.0, 630.0]);
        let mut got_block = None;
        let mut got_ecx = None;
        let mut got_fn = None;
        let ret = r614em_4654d0(
            0xCAFE,
            |b, c| {
                got_block = Some(b);
                got_ecx = Some(c);
            },
            |p| {
                got_fn = Some(p);
                0x99
            },
        );
        assert_eq!(got_block, Some(R614EM_5B2938_BYTES));
        assert_eq!(got_ecx, Some(0xCAFE));
        assert_eq!(got_fn, Some(R614EM_4653E0));
        assert_eq!(ret, 0x99);
        assert_eq!(R614EM_AUX_4653E0_FNV64, 0x28A3_157D_C7A0_A789);
    }

    #[test]
    fn r614em_48f8d0_passes_river_block_and_returns_2() {
        assert_eq!(
            R614EM_7C4B30_HEAD,
            [0x52, 0x69, 0x76, 0x65, 0x72, 0x00, 0x31, 0x00]
        );
        let mut args = None;
        let ret = r614em_48f8d0(0xBEEF, |a, b, c| args = Some((a, b, c)));
        assert_eq!(args, Some((0, R614EM_7C4B30, 0xBEEF)));
        assert_eq!(ret, 2);
    }

    #[test]
    fn r614em_514150_clears_dword_8526b4() {
        assert_eq!(R614EM_DWORD_8526B4, [0; 7]);
        let mut called = None;
        let out = r614em_514150(0, |a, b| called = Some((a, b)));
        assert_eq!(out, (0, 0));
        assert_eq!(called, None);
        let mut called = None;
        let out = r614em_514150(0x1234_5678, |a, b| called = Some((a, b)));
        assert_eq!(out, (0, 0));
        assert_eq!(called, Some((0x1234_5678, 0)));
    }

    #[test]
    fn r614em_514fc0_clears_dword_8526bc() {
        assert_eq!(R614EM_DWORD_8526BC, [0; 7]);
        let mut called = None;
        assert_eq!(r614em_514fc0(0, |a, b| called = Some((a, b))), (0, 0));
        assert_eq!(called, None);
        let mut called = None;
        assert_eq!(
            r614em_514fc0(0x8765_4321, |a, b| called = Some((a, b))),
            (0, 0)
        );
        assert_eq!(called, Some((0x8765_4321, 0)));
    }

    #[test]
    fn r614em_515660_clears_dword_852754() {
        assert_eq!(R614EM_DWORD_852754, [0; 7]);
        let mut called = None;
        assert_eq!(r614em_515660(0, |a, b| called = Some((a, b))), (0, 0));
        assert_eq!(called, None);
        let mut called = None;
        assert_eq!(
            r614em_515660(0x0BAD_F00D, |a, b| called = Some((a, b))),
            (0, 0)
        );
        assert_eq!(called, Some((0x0BAD_F00D, 0)));
    }

    #[test]
    fn r614em_53be50_toggles_dword_and_returns_new_value() {
        let mut v = 0u32;
        assert_eq!(r614em_53be50(&mut v), 1);
        assert_eq!(v, 1);
        assert_eq!(r614em_53be50(&mut v), 0);
        assert_eq!(v, 0);
        let mut v = 0x55u32;
        assert_eq!(r614em_53be50(&mut v), 0);
        assert_eq!(v, 0);
    }

    #[test]
    fn r614em_557d50_compares_8_bytes_at_offset_4() {
        let a = [0u8, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
        let mut b = a;
        assert_eq!(r614em_557d50(&a, &b), 1);
        b[0] ^= 0xFF;
        b[3] ^= 0xFF;
        assert_eq!(r614em_557d50(&a, &b), 1);
        b[11] ^= 0xFF;
        assert_eq!(r614em_557d50(&a, &b), 0);
        b[11] ^= 0xFF;
        b[4] ^= 0x80;
        assert_eq!(r614em_557d50(&a, &b), 0);
    }

    #[test]
    fn r614em_56af80_initialises_ring_slots_with_a2_3800() {
        assert_eq!(R614EM_DWORD_5C6CF4, [0x3800; 7]);
        assert_eq!(
            R614EM_A11330_PAIRFINAL - R614EM_5C6CF8_PAIRFINAL,
            4 * R614EM_DWORD_5C6CF4[0]
        );
        let mut w = BTreeMap::new();
        let r = r614em_56af80(R614EM_5C6CF8_PAIRFINAL, R614EM_DWORD_5C6CF4[0], |a, v| {
            w.insert(a, v);
        });
        assert_eq!(r, R614EM_5C6CF8_PAIRFINAL);
        assert_eq!(w.get(&R614EM_5C6CF4), Some(&0x3800));
        assert_eq!(w.get(&R614EM_5C6CF8), Some(&R614EM_5C6CF8_PAIRFINAL));
        assert_eq!(w.get(&(R614EM_5C6CF8_PAIRFINAL + 4)), Some(&0));
        assert_eq!(w.get(&R614EM_A11330), Some(&R614EM_A11330_PAIRFINAL));
        assert_eq!(w.get(&R614EM_5C6CF8_PAIRFINAL), Some(&0x37FE));
    }

    #[test]
    fn r614em_56fc50_compares_tag_and_forwarded_call() {
        let mut calls = 0;
        let r = r614em_56fc50(0x11, 0x22, 0x3333, |a, b| {
            calls += 1;
            assert_eq!(a, b);
            0
        });
        assert_eq!((r, calls), (1, 0));
        let mut args = None;
        let r = r614em_56fc50(0x11, 0x11, 0x3333, |a, b| {
            args = Some((a, b));
            0
        });
        assert_eq!(r, 0);
        assert_eq!(args, Some((0x3333, 0x3333)));
        assert_eq!(r614em_56fc50(0x11, 0x11, 0x3333, |_, _| 9), 1);
    }

    #[test]
    fn r614em_497210_maps_nonzero_probe_to_7() {
        assert_eq!(R614EM_497210_DELTA, 0x26);
        let mut arg = None;
        assert_eq!(
            r614em_497210(0x1000, |a| {
                arg = Some(a);
                0
            }),
            0
        );
        assert_eq!(arg, Some(0x1026));
        let mut arg = None;
        assert_eq!(
            r614em_497210(0x1000, |a| {
                arg = Some(a);
                3
            }),
            7
        );
        assert_eq!(arg, Some(0x1026));
    }

    #[test]
    fn r614em_4b68b0_returns_1() {
        assert_eq!(r614em_4b68b0(), 1);
        assert_eq!(&R614EM_CODE[17][36..41], &[0xB8, 0x01, 0x00, 0x00, 0x00]);
    }

    #[test]
    fn r614em_548c14_forwards_to_printf_and_fflush_5c4556() {
        assert_eq!(R614EM_548C14_STREAM, 0x005C_4556);
        assert_eq!(R614EM_548C14_VA_LIST_OFFSET, 0xFFFF_FFFC);
        let mut pf = None;
        let mut ff = None;
        let ret = r614em_548c14(
            0x1000,
            0x1122_3344,
            |f, va| pf = Some((f, va)),
            |s, c| {
                ff = Some((s, c));
                0x77
            },
        );
        assert_eq!(pf, Some((0x1122_3344, 0x0FFC)));
        assert_eq!(ff, Some((R614EM_548C14_STREAM, 0)));
        assert_eq!(ret, 0x77);
    }

    #[test]
    fn r614em_576840_loops_while_vtable_and_576770_report_work() {
        let mut v_calls = 0;
        let mut w_calls = 0;
        let r = r614em_576840(
            0xABCD,
            0x1234,
            0,
            |_| {
                v_calls += 1;
                1
            },
            |_| {
                w_calls += 1;
                1
            },
        );
        assert_eq!(r, 0xABCD);
        assert_eq!((v_calls, w_calls), (0, 0));

        let mut v_calls = 0;
        let r = r614em_576840(
            0xABCD,
            0x1234,
            1,
            |o| {
                assert_eq!(o, 0xABCD);
                v_calls += 1;
                0
            },
            |_| panic!("sub_576770 must not run"),
        );
        assert_eq!((r, v_calls), (0, 1));

        let mut v_calls = 0;
        let mut w_calls = 0;
        let r = r614em_576840(
            0xABCD,
            0x1234,
            1,
            |o| {
                assert_eq!(o, 0xABCD);
                v_calls += 1;
                1
            },
            |p| {
                assert_eq!(p, 0x1234);
                w_calls += 1;
                if w_calls < 3 {
                    7
                } else {
                    0
                }
            },
        );
        assert_eq!(r, 0);
        assert_eq!((v_calls, w_calls), (3, 3));
    }

    #[test]
    fn r614em_587700_fills_desc_and_two_callback_pointers() {
        let mut desc = [0xAAAA_AAAAu32; 4];
        let mut a5 = 0u32;
        let mut a6 = 0u32;
        let ret = r614em_587700(
            &mut desc,
            0x1234_5678,
            0xFFFF_FFFE,
            0x9ABC_DEF0,
            &mut a5,
            &mut a6,
        );
        assert_eq!(desc, [0x1234_5678, 0, 0x9ABC_DEF0, 0xFFFF_FFFF]);
        assert_eq!(a5, 0x0058_7654);
        assert_eq!(a6, 0x0058_7650);
        assert_eq!(ret, 0x10);
        assert_eq!(R614EM_AUX_587650_FNV64, 0x897C_3CAB_ADBF_9D86);
        assert_eq!(R614EM_AUX_587654_FNV64, 0x838E_7936_0BD7_000C);
    }

    #[test]
    fn r614em_514bf0_515e10_53be20_compare_dword_at_offsets() {
        let cases: [(&str, fn(&[u8], &[u8]) -> u32, usize); 3] = [
            ("514BF0", r614em_514bf0, R614EM_514BF0_OFF),
            ("515E10", r614em_515e10, R614EM_515E10_OFF),
            ("53BE20", r614em_53be20, R614EM_53BE20_OFF),
        ];
        for (name, f, off) in cases {
            let lhs = 0xDEAD_BEEFu32.to_le_bytes();
            let mut rhs = [0u8; 0x40];
            rhs[off..off + 4].copy_from_slice(&lhs);
            assert_eq!(f(&lhs, &rhs), 1, "{name}: equal");
            rhs[off] ^= 1;
            assert_eq!(f(&lhs, &rhs), 0, "{name}: differs");
            let mut rhs = [0u8; 0x40];
            let other = if off == R614EM_53BE20_OFF {
                8
            } else {
                R614EM_53BE20_OFF
            };
            rhs[other..other + 4].copy_from_slice(&lhs);
            assert_eq!(f(&lhs, &rhs), 0, "{name}: other offset");
        }
    }

    #[test]
    fn r614em_463750_sets_flag_and_state_5_when_a1_nonzero() {
        assert_eq!(R614EM_DWORD_682108, [0; 7]);
        let mut w8 = None;
        let mut w32 = None;
        let mut called = 0;
        let r = r614em_463750(
            0x1234,
            0x2000_0000,
            0x2000_0000,
            |a, v| w8 = Some((a, v)),
            |a, v| w32 = Some((a, v)),
            || called += 1,
        );
        assert_eq!(r, 0);
        assert_eq!(w8, Some((0x2000_0000, 1)));
        assert_eq!(w32, Some((0x2000_0058, 5)));
        assert_eq!(called, 1);
        let r = r614em_463750(
            0,
            0x2000_0000,
            0x2000_0000,
            |_, _| panic!("no byte write"),
            |_, _| panic!("no dword write"),
            || panic!("no call"),
        );
        assert_eq!(r, 0);
    }

    #[test]
    fn r614em_465500_registers_4654d0_4654b0_and_returns_2() {
        let mut reg = None;
        let r = r614em_465500(|a, b| reg = Some((a, b)));
        assert_eq!(reg, Some((R614EM_4654D0, R614EM_4654B0)));
        assert_eq!(r, 2);
        assert_eq!(R614EM_EAS[7], R614EM_4654D0);
        assert_eq!(R614EM_AUX_4654B0_FNV64, 0x312F_EB9D_442F_BB41);
    }

    #[test]
    fn r614em_486ce0_scales_by_100_and_truncates_to_dword_7c470c() {
        assert_eq!(R614EM_F32_5963E0_BITS, [0x42C8_0000; 7]);
        assert_eq!(f32::from_bits(R614EM_F32_5963E0_BITS[0]), 100.0);
        assert_eq!(R614EM_DWORD_7C470C, [100; 7]);
        let mut arg = None;
        let mut stored = None;
        let ret = r614em_486ce0(
            0x1234,
            |a| {
                arg = Some(a);
                2.3456
            },
            |v| stored = Some(v),
        );
        assert_eq!(arg, Some(0x1234));
        assert_eq!(stored, Some(234));
        assert_eq!(ret, 234);
        let mut stored = None;
        assert_eq!(r614em_486ce0(0, |_| -2.3456, |v| stored = Some(v)), -234);
        assert_eq!(stored, Some(-234));
        let mut stored = None;
        assert_eq!(r614em_486ce0(0, |_| 1.0, |v| stored = Some(v)), 100);
        assert_eq!(stored, Some(100));
    }

    #[test]
    fn r614em_486d10_scales_by_100_and_truncates_to_dword_7c4708() {
        assert_eq!(R614EM_F32_5963E4_BITS, [0x42C8_0000; 7]);
        assert_eq!(f32::from_bits(R614EM_F32_5963E4_BITS[0]), 100.0);
        assert_eq!(R614EM_DWORD_7C4708, [100; 7]);
        let mut arg = None;
        let mut stored = None;
        let ret = r614em_486d10(
            0x4321,
            |a| {
                arg = Some(a);
                1.2345
            },
            |v| stored = Some(v),
        );
        assert_eq!(arg, Some(0x4321));
        assert_eq!(stored, Some(123));
        assert_eq!(ret, 123);
        let mut stored = None;
        assert_eq!(r614em_486d10(0, |_| -1.2345, |v| stored = Some(v)), -123);
        assert_eq!(stored, Some(-123));
        let mut stored = None;
        assert_eq!(r614em_486d10(0, |_| 1.0, |v| stored = Some(v)), 100);
        assert_eq!(stored, Some(100));
    }
}
