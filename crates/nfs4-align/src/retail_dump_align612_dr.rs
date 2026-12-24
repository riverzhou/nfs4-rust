//! Round 612 Batch DR -- dump-numeric alignment of 28 tiny functions (42..45 B).
//!
//! Code bytes, call targets and observed globals come from the seven sparse
//! read-only dumps (`pairfinal`, `gstatecheck`, `gstatecheck2`, `inputlive`,
//! `inputlive2`, `dialog`, `pause`) via `tools/research/dump_align_kit.py`,
//! which maps VAs through each `*.full.bin.ranges.json` sidecar.  The dumped
//! bytes are authoritative over the decompiler where they disagree.
//!
//! | EA | size | function | dump-disassembly semantics |
//! |---|---|---|---|
//! | 0x0049DD70 | 42 | `sub_49DD70` | if dword_729284 != 0: dword_5C09A4 = arg; else dword_72B5C0 = arg; return arg |
//! | 0x004B2DE0 | 42 | `sub_4B2DE0` | calls 0x4B2D60(a1,a2,a3); returns 1 iff result != 0 |
//! | 0x004B70B0 | 42 | `sub_4B70B0` | a1 != 0 picks dword_7C4B94 else dword_7C4B40; then 0x472780(selected) |
//! | 0x00551080 | 42 | `sub_551080` | v4={4, unset, a2}, out=0; vtable[0x30](a1, &v4, &out); return out |
//! | 0x00432780 | 43 | `sub_432780` | 0x548660(eax=dword_64F1AC, edx=a1, ebx=a2, ecx); dword_64F1AC += a2; return a2 |
//! | 0x00475A80 | 43 | `sub_475A80` | r=0x475A70(); if r != 0: dword[r+0x31C] = dword[a1]; return r |
//! | 0x00486BB0 | 43 | `sub_486BB0` | 0x486B00(eax=a1+8, edx=dword[a1], ebx=a2, ecx=a3) |
//! | 0x00489550 | 43 | `sub_489550` | if 0x487C70(a1) != 0: return sar16(dword[a1+0x64]); else return -1 |
//! | 0x00489620 | 43 | `sub_489620` | swap dword[a1+0xB4] with a2; return the old dword |
//! | 0x004BCBE0 | 43 | `sub_4BCBE0` | byte[a1+0x5B]=dl; byte[a1+0x5A]=bl; return bl |
//! | 0x004EB1B0 | 43 | `sub_4EB1B0` | 0x4EB320(eax=0x5BCFB0, edx=a1+1, ebx=a2-1) |
//! | 0x004EB1E0 | 43 | `sub_4EB1E0` | identical 43-byte body to sub_4EB1B0; same 0x4EB320(0x5BCFB0, a1+1, a2-1) |
//! | 0x00503F00 | 43 | `sub_503F00` | dword[a1]=0x800000; 0x545990(eax=0x59C662, edx=0x800000, ebx=0, ecx=a2) |
//! | 0x00505480 | 43 | `sub_505480` | r=0x47EE80(a1,a2); if r != 0: byte[r+8] |= 0x80; return r |
//! | 0x005054B0 | 43 | `sub_5054B0` | r=0x47EE80(a1,a2); if r != 0: byte[r+8] &= 0x7F; return r |
//! | 0x00545440 | 43 | `sub_545440` | node=a1+0x10; do node=dword[node+(a3?0x14:0x10)] while a2>dword[node+4]; 0 if word[node]==0x4253 else node |
//! | 0x00564AF0 | 43 | `sub_564AF0` | a2<=0 -> 0; scan i<a2 for (i8)byte[0x9F034C+i] == a1; 1/0 |
//! | 0x004EBDD0 | 44 | `sub_4EBDD0` | if dword[a1+0x2C] != 0: 0x4EBC00(a1, dword[a1+0x2C]); else return a1 |
//! | 0x004FC5B0 | 44 | `sub_4FC5B0` | 0x548660(eax=edx+1, edx=0x5BD250, ecx=ecx, ebx=0x32) |
//! | 0x00549A10 | 44 | `sub_549A10` | if byte_9EF370==0 -> -10; v=0x549CC4(); if v==0 -> -8; byte[v+0x44]=dl; 0x54ADF0(dword[v+8]); return 0 |
//! | 0x00557550 | 44 | `sub_557550` | stack words {a2&0xFF000000, a2&0xFFFFFF, a1}; ebx=&words, edx=1, eax passes through to 0x56F9F0 |
//! | 0x005646C0 | 44 | `sub_5646C0` | r=0x5467E0(0); if r: while 0!=dword_5C6210 && 0==dword_5C6208 {0x546790(1); r=0x54A790()}; else if dword_5C6210!=0: r=0x546A20(dword_5C6210); return r |
//! | 0x00573D50 | 44 | `sub_573D50` | if dword_5C3908==0 ret (eax unchanged); else 0x574090(eax=0, ecx=this), r=0x580600(eax=1, ecx=0), both globals=0, return r |
//! | 0x00576E30 | 44 | `sub_576E30` | a1==0 -> 1; v=dword[a1+8]; dword[a1+8]=v-1; if v>0 -> 1; else 0x576DA0(eax=dword[a2+0x14], edx=a2, ebx=dword[a1+4]&0x7F) |
//! | 0x0041DF30 | 45 | `sub_41DF30` | returns 1; the stack increments only touch dead copies |
//! | 0x0048AEF0 | 45 | `sub_48AEF0` | v=0x4917C0(a1); 0x48AE90(a1, v); return 0 |
//! | 0x004E8E20 | 45 | `sub_4E8E20` | loop r=0x52E0F0(a1); if r==0 return 0; 0x52E200(a1, r) |
//! | 0x005115C0 | 45 | `sub_5115C0` | call 0x46CF00,0x43A730,0x522370,0x539CC0,0x528CE0,0x4CD6B0,0x542510,0x511210 in order; return last |

#![allow(dead_code)]

/// Dump order used by every `R612DR_*` per-dump array.
pub const R612DR_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// Entry EA, body size, and SHA-256/FNV-1a of the dumped code bytes (identical 7/7).
pub const R612DR_EAS: [u32; 28] = [
    0x0049DD70, 0x004B2DE0, 0x004B70B0, 0x00551080, 0x00432780, 0x00475A80, 0x00486BB0, 0x00489550,
    0x00489620, 0x004BCBE0, 0x004EB1B0, 0x004EB1E0, 0x00503F00, 0x00505480, 0x005054B0, 0x00545440,
    0x00564AF0, 0x004EBDD0, 0x004FC5B0, 0x00549A10, 0x00557550, 0x005646C0, 0x00573D50, 0x00576E30,
    0x0041DF30, 0x0048AEF0, 0x004E8E20, 0x005115C0,
];

pub const R612DR_SIZES: [u16; 28] = [
    42, 42, 42, 42, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 44, 44, 44, 44, 44, 44, 44,
    45, 45, 45, 45,
];

pub const R612DR_CODE_SHA256: [&str; 28] = [
    "34c6dd55398b8b7c12dfc66d423d904c642e41e6a09ed11092c8043bde6622ab",
    "2f863743e35b754aa7e3b1e25660e9c949c4769fce922d9099289abb62afe6e2",
    "7aedb08985c6ef02ebedff4f54cb0516f4db9b81377ac3e1e73f0c81bde324a2",
    "5e89d51f4834aeff35f1585930ffed478e7d97d32100fe30b632330633975e71",
    "bc0cf27a05c61bce17ad67c763f65d2d2ecf6ab03b16c879f72361c682cd979a",
    "d5bf40e4e48cdd4c59ad0cbaf0ff819655cbbd2f6c379a420b8992f5bf24c328",
    "6bbd72151ea1940337604ee77bbb66e6a8a0a99083ada78d900bd3c631393b8a",
    "252cac08191457a9fd0c49225dffa0682a965c914ec0fa49296c0730520c0120",
    "22a1d3edc9462a7e3d954bdbed6104b2765534aa3ec7a0c29fb4756ee7b6947c",
    "af1bfe2305dda4370723b6edec40a940b02519c98c5eb38485442905248a1079",
    "23b3ab0b812ad5fbe6969e93c4d93cfe21429a7c7110cb8f899899d5cafde371",
    "50f4b7d32f7fe59ac7be45ba2c3b5bbf6abe77c2302dcfb7b53540b228e6e490",
    "17a3515695621848e7e01d992aebbe7aa2694f133f451f38e4385ca0c4224489",
    "35f548295ef4ee966ea6fb7d26630ce10470efab7af0c401c86b88720a536b9d",
    "06539fe4206b5f7c257ddc055819b5deacc2c9448b7c1531bdc212f67d11a734",
    "cbfb1d8e8eb0c6d01a45245a61c463c950d5a302413ddc0545d5bd34c0c4ef89",
    "308a79b5a4a3673c0a0e23cf7e05155f186d92a02840646970a983b7ef774e9a",
    "6b9246ec98a75dda3710712913a7ffba80cf8c7b20e79efc258cfa39c9edd28e",
    "1b1f06f70f5231e4dbd57e66b4f057912e4a9fc6a56908d8ac467fa476af7286",
    "13fb90ba053ed4e4a719c3826d6d8d4b62ce3376a69cac5f161132c81787c677",
    "89fdf5958689db723e9433814c4c8dcb1303dcd0ab4b2d7302f173126e36614c",
    "b9cce8f85ecdcb4ee588e4c95c567599956be56874e9f1fd99635058473eef73",
    "4bab1efa9448e774f964f4957ea24fe01ea204666fcee4ce5a04c6687d5746de",
    "b97af1934b895d27f8ac4e749ab1d07a721261ecc84222d4e059cb9f68383425",
    "70d3963f70d56fc596ca90c50abef0f1af309a7a702e89e5ae47a323e175d75a",
    "70a1c926c4b617134404fc9055d4896e1b2fc58261e07871f737cdaf5e70732d",
    "183b57fbcc15f4fa3f9500611c6fd4ee514c1f7facb556cd9f98ce63fc00d01a",
    "3ed97aef8f05b0dcaa983549575ffb0dc38b1aebf1ec90231abc0dc2c8ff6cfd",
];

pub const R612DR_CODE_FNV64: [u64; 28] = [
    0x1280259B0162320F,
    0x9A96058EF2A7A6CF,
    0x0CB24F320C795600,
    0x8342CEF6861B1360,
    0x20D0BBC47235AC15,
    0xE05693D29F736B83,
    0x5F972945610CC157,
    0x78AADCF5949D5C42,
    0x9BED2A431E2A3F90,
    0x4311C9BC9BDAF871,
    0x15F2DEE33C1F09A7,
    0xF4720961AB883F57,
    0x3908FE793146E76B,
    0xA56A70F2D33AF8B9,
    0x1CFBEB1EC5A153DC,
    0x00C871CB5E3EC38B,
    0x0C890074C65C561A,
    0xBEA6A51E5EDB8B4F,
    0xFD9BD245F5D2DC0C,
    0xE30704309F9EE5FB,
    0xE8A9DDB69E29E79B,
    0x5D2946C8BC4A322B,
    0x57ACE61BF4BAFEDB,
    0x5E13B1D3B9D83C0E,
    0x6764DFCD18249D11,
    0xB61B8F29421684EE,
    0x11E40375BF654D21,
    0xA95140FDD73D0AA7,
];

/// The dumped code bytes at each EA (`pairfinal`; identical in all 7 dumps).
pub const R612DR_CODE: [&[u8]; 28] = [
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x83, 0x3D, 0x84, 0x92, 0x72, 0x00,
        0x00, 0x74, 0x0C, 0x8B, 0x45, 0xFC, 0xA3, 0xA4, 0x09, 0x5C, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
        0x8B, 0x45, 0xFC, 0xA3, 0xC0, 0xB5, 0x72, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x89, 0x5D, 0xFC,
        0x8B, 0x5D, 0xFC, 0x8B, 0x55, 0xF8, 0x8B, 0x45, 0xF4, 0xE8, 0x63, 0xFF, 0xFF, 0xFF, 0x85,
        0xC0, 0x74, 0x05, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x75, 0x07,
        0xA1, 0x40, 0x4B, 0x7C, 0x00, 0xEB, 0x05, 0xA1, 0x94, 0x4B, 0x7C, 0x00, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xE8, 0xAA, 0xB6, 0xFB, 0xFF, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x51, 0x52, 0x83, 0xEC, 0x08, 0x31, 0xD2, 0x89, 0x14, 0x24, 0x89, 0xE2, 0xB9, 0x04, 0x00,
        0x00, 0x00, 0x52, 0x8D, 0x54, 0x24, 0x08, 0x89, 0x4C, 0x24, 0x08, 0x52, 0x8B, 0x08, 0x50,
        0xFF, 0x51, 0x30, 0x8B, 0x04, 0x24, 0x83, 0xC4, 0x08, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x53, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B, 0x5D,
        0xFC, 0x8B, 0x55, 0xF8, 0xA1, 0xAC, 0xF1, 0x64, 0x00, 0xE8, 0xC3, 0x5E, 0x11, 0x00, 0x8B,
        0x45, 0xFC, 0x01, 0x05, 0xAC, 0xF1, 0x64, 0x00, 0x89, 0xEC, 0x5D, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xE8, 0xE1, 0xFF, 0xFF, 0xFF,
        0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x74, 0x0E, 0x8B, 0x45, 0xF8, 0x8B, 0x10, 0x8B,
        0x45, 0xFC, 0x89, 0x90, 0x1C, 0x03, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x89, 0x5D,
        0xFC, 0x8B, 0x4D, 0xFC, 0x8B, 0x5D, 0xF8, 0x8B, 0x55, 0xF4, 0x8B, 0x12, 0x8B, 0x45, 0xF4,
        0x83, 0xC0, 0x08, 0xE8, 0x2A, 0xFF, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x59, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xE8, 0x0F, 0xE7,
        0xFF, 0xFF, 0x85, 0xC0, 0x75, 0x09, 0xB8, 0xFF, 0xFF, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0xC3,
        0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x64, 0xC1, 0xF8, 0x10, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x8B, 0x45, 0xF4,
        0x8B, 0x80, 0xB4, 0x00, 0x00, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xF8, 0x8B, 0x55, 0xF4,
        0x89, 0x82, 0xB4, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x88, 0x55, 0xF8, 0x88, 0x5D, 0xFC,
        0x8B, 0x45, 0xF0, 0x89, 0x45, 0xF4, 0x8A, 0x45, 0xF8, 0x8B, 0x55, 0xF4, 0x88, 0x42, 0x5B,
        0x8A, 0x45, 0xFC, 0x8B, 0x55, 0xF4, 0x88, 0x42, 0x5A, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x89, 0x5D, 0xF8,
        0x8B, 0x45, 0xF4, 0x89, 0x45, 0xFC, 0x8B, 0x5D, 0xF8, 0x4B, 0x8B, 0x55, 0xFC, 0xB8, 0xB0,
        0xCF, 0x5B, 0x00, 0x42, 0xE8, 0x49, 0x01, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x89, 0x5D, 0xF8,
        0x8B, 0x45, 0xF4, 0x89, 0x45, 0xFC, 0x8B, 0x5D, 0xF8, 0x4B, 0x8B, 0x55, 0xFC, 0xB8, 0xB0,
        0xCF, 0x5B, 0x00, 0x42, 0xE8, 0x19, 0x01, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xBA,
        0x00, 0x00, 0x80, 0x00, 0xC7, 0x00, 0x00, 0x00, 0x80, 0x00, 0x31, 0xDB, 0xB8, 0x62, 0xC6,
        0x59, 0x00, 0xE8, 0x6B, 0x1A, 0x04, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x8B, 0x55, 0xF8,
        0x8B, 0x45, 0xF4, 0xE8, 0xE9, 0x99, 0xF7, 0xFF, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00,
        0x74, 0x07, 0x8B, 0x45, 0xFC, 0x80, 0x48, 0x08, 0x80, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x8B, 0x55, 0xF8,
        0x8B, 0x45, 0xF4, 0xE8, 0xB9, 0x99, 0xF7, 0xFF, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00,
        0x74, 0x07, 0x8B, 0x45, 0xFC, 0x80, 0x60, 0x08, 0x7F, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x83, 0xC0, 0x10, 0x85, 0xDB, 0x75, 0x12, 0x8B, 0x40, 0x10, 0x3B, 0x50, 0x04, 0x7F, 0xF8,
        0x66, 0x81, 0x38, 0x53, 0x42, 0x75, 0x02, 0x31, 0xC0, 0xC3, 0x8B, 0x40, 0x14, 0x3B, 0x50,
        0x04, 0x7F, 0xF8, 0x66, 0x81, 0x38, 0x53, 0x42, 0x75, 0xF0, 0x31, 0xC0, 0xC3,
    ],
    &[
        0x53, 0x51, 0x89, 0xC3, 0x89, 0xD1, 0x31, 0xC0, 0x85, 0xD2, 0x7E, 0x12, 0x8B, 0x90, 0x49,
        0x03, 0x9F, 0x00, 0xC1, 0xFA, 0x18, 0x39, 0xDA, 0x74, 0x0A, 0x40, 0x39, 0xC8, 0x7C, 0xEE,
        0x31, 0xC0, 0x59, 0x5B, 0xC3, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x83, 0x78,
        0x2C, 0x00, 0x74, 0x14, 0x8B, 0x45, 0xF8, 0x8B, 0x40, 0x2C, 0x89, 0x45, 0xFC, 0x8B, 0x55,
        0xFC, 0x8B, 0x45, 0xF8, 0xE8, 0x09, 0xFE, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x89, 0x5D, 0xF8,
        0x8B, 0x45, 0xF4, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xBB, 0x32, 0x00, 0x00, 0x00, 0xBA,
        0x50, 0xD2, 0x5B, 0x00, 0x40, 0xE8, 0x88, 0xC0, 0x04, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x80, 0x3D, 0x70, 0xF3, 0x9E, 0x00, 0x00, 0x75, 0x06, 0xB8, 0xF6, 0xFF, 0xFF, 0xFF, 0xC3,
        0xE8, 0xA0, 0x02, 0x00, 0x00, 0x85, 0xC0, 0x75, 0x06, 0xB8, 0xF8, 0xFF, 0xFF, 0xFF, 0xC3,
        0x88, 0x50, 0x44, 0x8B, 0x40, 0x08, 0xE8, 0xB7, 0x13, 0x00, 0x00, 0x31, 0xC0, 0xC3,
    ],
    &[
        0x83, 0xEC, 0x0C, 0x89, 0x54, 0x24, 0x08, 0x89, 0xDA, 0x81, 0xE2, 0xFF, 0xFF, 0xFF, 0x00,
        0x81, 0xE3, 0x00, 0x00, 0x00, 0xFF, 0x89, 0x54, 0x24, 0x04, 0x89, 0x1C, 0x24, 0x89, 0xE3,
        0xBA, 0x01, 0x00, 0x00, 0x00, 0xE8, 0x78, 0x84, 0x01, 0x00, 0x83, 0xC4, 0x0C, 0xC3,
    ],
    &[
        0x53, 0x52, 0x31, 0xC0, 0xE8, 0x17, 0x21, 0xFE, 0xFF, 0x85, 0xC0, 0x0F, 0x84, 0x65, 0xFF,
        0xFF, 0xFF, 0x31, 0xD2, 0x3B, 0x15, 0x10, 0x62, 0x5C, 0x00, 0x74, 0x0E, 0x8B, 0x1D, 0x08,
        0x62, 0x5C, 0x00, 0x39, 0xDA, 0x0F, 0x84, 0x37, 0xFF, 0xFF, 0xFF, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x83, 0x3D, 0x08, 0x39, 0x5C, 0x00, 0x00, 0x75, 0x01, 0xC3, 0x51, 0x31, 0xC0, 0xE8, 0x2E,
        0x03, 0x00, 0x00, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x31, 0xC9, 0xE8, 0x92, 0xC8, 0x00, 0x00,
        0x89, 0x0D, 0x08, 0x39, 0x5C, 0x00, 0x89, 0x0D, 0xBC, 0x39, 0x5C, 0x00, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x85, 0xC0, 0x74, 0x0D, 0x8B, 0x58, 0x08, 0x8D, 0x4B, 0xFF, 0x89, 0x48, 0x08,
        0x85, 0xDB, 0x7E, 0x08, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x59, 0x5B, 0xC3, 0x8B, 0x58, 0x04,
        0x83, 0xE3, 0x7F, 0x8B, 0x42, 0x14, 0xE8, 0x47, 0xFF, 0xFF, 0xFF, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x8B, 0x45, 0xF0,
        0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89,
        0x45, 0xFC, 0x8B, 0x45, 0xF8, 0xE8, 0xB7, 0x68, 0x00, 0x00, 0x8B, 0x4D, 0xF8, 0x89, 0xC2,
        0x89, 0xC8, 0xE8, 0x7B, 0xFF, 0xFF, 0xFF, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xE8, 0xBE,
        0x52, 0x04, 0x00, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x74, 0x0D, 0x8B, 0x55, 0xFC,
        0x8B, 0x45, 0xF8, 0xE8, 0xBA, 0x53, 0x04, 0x00, 0xEB, 0xE2, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0xE8, 0x38, 0xB9, 0xF5, 0xFF, 0xE8, 0x63, 0x91, 0xF2, 0xFF, 0xE8, 0x9E,
        0x0D, 0x01, 0x00, 0xE8, 0xE9, 0x86, 0x02, 0x00, 0xE8, 0x04, 0x77, 0x01, 0x00, 0xE8, 0xCF,
        0xC0, 0xFB, 0xFF, 0xE8, 0x2A, 0x0F, 0x03, 0x00, 0xE8, 0x25, 0xFC, 0xFF, 0xFF, 0x5D, 0xC3,
    ],
];

/// Direct `call rel32` instructions as `(offset-in-body, target)`.
pub const R612DR_CALLS: [&[(u8, u32)]; 28] = [
    &[],
    &[(24, 0x4B2D60)],
    &[(33, 0x472780)],
    &[],
    &[(24, 0x548660)],
    &[(10, 0x475A70)],
    &[(33, 0x486B00)],
    &[(12, 0x487C70)],
    &[],
    &[],
    &[(34, 0x4EB320)],
    &[(34, 0x4EB320)],
    &[(32, 0x545990)],
    &[(18, 0x47EE80)],
    &[(18, 0x47EE80)],
    &[],
    &[],
    &[(34, 0x4EBC00)],
    &[(35, 0x548660)],
    &[(15, 0x549CC4), (36, 0x54ADF0)],
    &[(35, 0x56F9F0)],
    &[(4, 0x5467E0)],
    &[(13, 0x574090), (25, 0x580600)],
    &[(36, 0x576DA0)],
    &[],
    &[(20, 0x4917C0), (32, 0x48AE90)],
    &[(13, 0x52E0F0), (33, 0x52E200)],
    &[
        (3, 0x46CF00),
        (8, 0x43A730),
        (13, 0x522370),
        (18, 0x539CC0),
        (23, 0x528CE0),
        (28, 0x4CD6B0),
        (33, 0x542510),
        (38, 0x511210),
    ],
];

// ---------------------------------------------------------------------------
// Dump-observed globals (7 values in R612DR_DUMPS order).
// ---------------------------------------------------------------------------

pub const R612DR_729284: [u32; 7] = [0x1, 0x1, 0x1, 0x1, 0x1, 0x0, 0x1];
pub const R612DR_5C09A4: [u32; 7] = [
    0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
];
pub const R612DR_72B5C0: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DR_7C4B94: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DR_7C4B40: [u32; 7] = [0xA, 0xA, 0xA, 0xA, 0xA, 0xA, 0xA];
pub const R612DR_64F1AC: [u32; 7] = [
    0x5DB13F5, 0x34213F5, 0x34D13F5, 0x34413F5, 0x34213F5, 0x0, 0x33A13F5,
];
pub const R612DR_5BCFB0_DWORD0: [u32; 7] = [0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x1];
pub const R612DR_5C3908: [u32; 7] = [0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x1];
pub const R612DR_5C39BC: [u32; 7] = [
    0x573D80, 0x573D80, 0x573D80, 0x573D80, 0x573D80, 0x573D80, 0x573D80,
];
pub const R612DR_5C6210: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DR_5C6208: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DR_9F0348_DWORD0: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DR_5BD250_DWORD0: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DR_9EF370_DWORD: [u32; 7] = [
    0x207F01, 0x207F01, 0x207F01, 0x207F01, 0x207F01, 0x207F01, 0x200001,
];
pub const R612DR_9EF370_BYTE: [u8; 7] = [1, 1, 1, 1, 1, 1, 1];

/// Bytes at 0x9F034C..0x9F0377 read by `sub_564AF0` (7 dumps; the top byte of
/// the dword loaded at 0x9F0349+i is the sign-extended byte i of this table).
pub const R612DR_9F034C: [[u8; 44]; 7] = [
    [
        0x11, 0x00, 0x00, 0x00, 0x00, 0x04, 0x00, 0x01, 0x20, 0xB2, 0x57, 0x00, 0x88, 0xB4, 0x54,
        0x00, 0xAC, 0xB4, 0x54, 0x00, 0xF4, 0xB4, 0x54, 0x00, 0x30, 0x2D, 0x58, 0x00, 0x50, 0x2D,
        0x58, 0x00, 0x80, 0x2D, 0x58, 0x00, 0xA0, 0x2D, 0x58, 0x00, 0xC0, 0x2D, 0x58, 0x00,
    ],
    [
        0x0E, 0x00, 0x00, 0x00, 0x00, 0x04, 0x00, 0x01, 0x20, 0xB2, 0x57, 0x00, 0x88, 0xB4, 0x54,
        0x00, 0xAC, 0xB4, 0x54, 0x00, 0xF4, 0xB4, 0x54, 0x00, 0x30, 0x2D, 0x58, 0x00, 0x50, 0x2D,
        0x58, 0x00, 0x80, 0x2D, 0x58, 0x00, 0xA0, 0x2D, 0x58, 0x00, 0xC0, 0x2D, 0x58, 0x00,
    ],
    [
        0x0E, 0x00, 0x00, 0x00, 0x00, 0x04, 0x00, 0x01, 0x20, 0xB2, 0x57, 0x00, 0x88, 0xB4, 0x54,
        0x00, 0xAC, 0xB4, 0x54, 0x00, 0xF4, 0xB4, 0x54, 0x00, 0x30, 0x2D, 0x58, 0x00, 0x50, 0x2D,
        0x58, 0x00, 0x80, 0x2D, 0x58, 0x00, 0xA0, 0x2D, 0x58, 0x00, 0xC0, 0x2D, 0x58, 0x00,
    ],
    [
        0x11, 0x00, 0x00, 0x00, 0x00, 0x04, 0x00, 0x01, 0x20, 0xB2, 0x57, 0x00, 0x88, 0xB4, 0x54,
        0x00, 0xAC, 0xB4, 0x54, 0x00, 0xF4, 0xB4, 0x54, 0x00, 0x30, 0x2D, 0x58, 0x00, 0x50, 0x2D,
        0x58, 0x00, 0x80, 0x2D, 0x58, 0x00, 0xA0, 0x2D, 0x58, 0x00, 0xC0, 0x2D, 0x58, 0x00,
    ],
    [
        0x10, 0x00, 0x00, 0x00, 0x00, 0x04, 0x00, 0x01, 0x20, 0xB2, 0x57, 0x00, 0x88, 0xB4, 0x54,
        0x00, 0xAC, 0xB4, 0x54, 0x00, 0xF4, 0xB4, 0x54, 0x00, 0x30, 0x2D, 0x58, 0x00, 0x50, 0x2D,
        0x58, 0x00, 0x80, 0x2D, 0x58, 0x00, 0xA0, 0x2D, 0x58, 0x00, 0xC0, 0x2D, 0x58, 0x00,
    ],
    [
        0x10, 0x00, 0x00, 0x00, 0x00, 0x04, 0x00, 0x01, 0x20, 0xB2, 0x57, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x30, 0x2D, 0x58, 0x00, 0x50, 0x2D,
        0x58, 0x00, 0x80, 0x2D, 0x58, 0x00, 0xA0, 0x2D, 0x58, 0x00, 0xC0, 0x2D, 0x58, 0x00,
    ],
    [
        0x11, 0x00, 0x00, 0x00, 0x00, 0x04, 0x00, 0x01, 0x20, 0xB2, 0x57, 0x00, 0x88, 0xB4, 0x54,
        0x00, 0xAC, 0xB4, 0x54, 0x00, 0xF4, 0xB4, 0x54, 0x00, 0x30, 0x2D, 0x58, 0x00, 0x50, 0x2D,
        0x58, 0x00, 0x80, 0x2D, 0x58, 0x00, 0xA0, 0x2D, 0x58, 0x00, 0xC0, 0x2D, 0x58, 0x00,
    ],
];

/// Decode the `call rel32` target stored at `off` in a dumped body.
pub fn r612dr_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let end = off.checked_add(5)?;
    if *code.get(off)? != 0xE8 {
        return None;
    }
    let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
    Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
}

// ===========================================================================
// Function bodies (EA order)
// ===========================================================================

/// `sub_49DD70` @ 0x0049DD70: when `dword_729284 != 0` store `arg` to
/// `0x5C09A4`, otherwise to `0x72B5C0`; always return `arg`.
pub fn r612dr_49dd70(
    arg: u32,
    flag_729284: u32,
    out_5c09a4: &mut u32,
    out_72b5c0: &mut u32,
) -> u32 {
    if flag_729284 != 0 {
        *out_5c09a4 = arg;
    } else {
        *out_72b5c0 = arg;
    }
    arg
}

/// `sub_4B2DE0` @ 0x004B2DE0: forward `(eax,edx,ebx)` to `sub_4B2D60`;
/// the `test eax,eax / je` pair returns 1 iff the callee result is non-zero.
pub fn r612dr_4b2de0(a1: u32, a2: u32, a3: u32, callee: impl FnOnce(u32, u32, u32) -> u32) -> u32 {
    u32::from(callee(a1, a2, a3) != 0)
}

/// `sub_4B70B0` @ 0x004B70B0: a non-zero `a1` selects `dword_7C4B94` (0 in
/// all seven dumps), zero selects `dword_7C4B40` (10 in all seven dumps);
/// the selected word is passed to `sub_472780` and its result returned.
pub fn r612dr_4b70b0(
    a1: u32,
    dword_7c4b94: u32,
    dword_7c4b40: u32,
    callee: impl FnOnce(u32) -> i32,
) -> i32 {
    let v = if a1 != 0 { dword_7c4b94 } else { dword_7c4b40 };
    callee(v)
}

/// `sub_551080` @ 0x00551080 (`a1@eax`, `a2@ecx`): builds `v4 = {4, ?, a2}`
/// and `out = 0`, then calls vtable slot `[dword[a1]+0x30](a1, &v4, &out)`
/// (stdcall, three pushes) and returns `out`.  `v4[1]` is never written.
pub fn r612dr_551080(
    a1: u32,
    a2: u32,
    call_vtable_30: impl FnOnce(u32, &mut [u32; 3], &mut u32),
) -> u32 {
    let mut out = 0u32;
    let mut v4 = [4u32, 0xDEAD_BEEF, a2];
    call_vtable_30(a1, &mut v4, &mut out);
    out
}

/// `sub_432780` @ 0x00432780: `sub_548660(eax=dword_64F1AC, edx=a1, ebx=a2,
/// ecx=incoming ecx)`, then `dword_64F1AC += a2` and return `a2`.
pub fn r612dr_432780(
    a1: u32,
    a2: u32,
    ecx_in: u32,
    acc_64f1ac: &mut u32,
    callee: impl FnOnce(u32, u32, u32, u32),
) -> u32 {
    let old = *acc_64f1ac;
    callee(old, a1, ecx_in, a2);
    let next = old.wrapping_add(a2);
    *acc_64f1ac = next;
    a2
}

/// `sub_475A80` @ 0x00475A80: `r = sub_475A70()`; if `r != 0`, read
/// `dword[a1]` and store it at `dword[r+0x31C]`; return `r`.
pub fn r612dr_475a80(
    read_a1: impl FnOnce() -> u32,
    lookup_475a70: impl FnOnce() -> u32,
    write_u32: impl FnOnce(u32, u32),
) -> u32 {
    let result = lookup_475a70();
    if result != 0 {
        let v = read_a1();
        write_u32(result + 0x31C, v);
    }
    result
}

/// `sub_486BB0` @ 0x00486BB0: `sub_486B00(eax=a1+8, edx=dword[a1],
/// ebx=a2, ecx=a3)`.
pub fn r612dr_486bb0(
    a1: u32,
    a1_head: u32,
    a2: u32,
    a3: u32,
    callee: impl FnOnce(u32, u32, u32, u32) -> u32,
) -> u32 {
    callee(a1.wrapping_add(8), a1_head, a2, a3)
}

/// `sub_489550` @ 0x00489550: `if sub_487C70(a1) != 0` return
/// `sar16(dword[a1+0x64])`, else `-1`.
pub fn r612dr_489550(
    a1: u32,
    probe_487c70: impl FnOnce(u32) -> u32,
    read_u32: impl FnOnce(u32) -> u32,
) -> i32 {
    if probe_487c70(a1) != 0 {
        (read_u32(a1.wrapping_add(0x64)) as i32) >> 16
    } else {
        -1
    }
}

/// `sub_489620` @ 0x00489620: swap `dword[a1+0xB4]` with `a2`; return old.
pub fn r612dr_489620(field_b4: &mut u32, a2: u32) -> u32 {
    let old = *field_b4;
    *field_b4 = a2;
    old
}

/// `sub_4BCBE0` @ 0x004BCBE0: `byte[a1+0x5B]=dl`, `byte[a1+0x5A]=bl`,
/// return `bl` (AL; the upper EAX bits come from `a1`, callers use AL).
pub fn r612dr_4bcbe0(dl: u8, bl: u8, byte_5b: &mut u8, byte_5a: &mut u8) -> u8 {
    *byte_5b = dl;
    *byte_5a = bl;
    bl
}

/// `sub_4EB1B0` @ 0x004EB1B0: `sub_4EB320(eax=0x5BCFB0, edx=a1+1,
/// ebx=a2-1)`.  The dump's `mov eax,0x5bcfb0` loads the object address, not
/// `dword_5BCFB0` as the decompiled text suggests.
pub fn r612dr_4eb1b0(a1: u32, a2: u32, callee: impl FnOnce(u32, u32, u32) -> u32) -> u32 {
    callee(0x005B_CFB0, a1.wrapping_add(1), a2.wrapping_sub(1))
}

/// `sub_4EB1E0` @ 0x004EB1E0: same translation as `sub_4EB1B0`; the 43-byte
/// bodies differ only at byte +35 (the call rel32 displacement).
pub fn r612dr_4eb1e0(a1: u32, a2: u32, callee: impl FnOnce(u32, u32, u32) -> u32) -> u32 {
    callee(0x005B_CFB0, a1.wrapping_add(1), a2.wrapping_sub(1))
}

/// `sub_503F00` @ 0x00503F00: `dword[a1] = 0x800000`, then
/// `sub_545990(eax=0x59C662, edx=0x800000, ebx=0, ecx=a2)`.
pub fn r612dr_503f00(
    write_vtable: &mut u32,
    ecx_in: u32,
    callee: impl FnOnce(u32, u32, u32, u32) -> u32,
) -> u32 {
    *write_vtable = 0x0080_0000;
    callee(0x0059_C662, 0x0080_0000, 0, ecx_in)
}

/// `sub_505480` @ 0x00505480: `r = sub_47EE80(a1,a2)`; if `r != 0`,
/// `byte[r+8] |= 0x80`; return `r`.
pub fn r612dr_505480(
    a1: u32,
    a2: u32,
    lookup_47ee80: impl FnOnce(u32, u32) -> u32,
    read_u8: impl FnOnce(u32) -> u8,
    write_u8: impl FnOnce(u32, u8),
) -> u32 {
    let result = lookup_47ee80(a1, a2);
    if result != 0 {
        let addr = result.wrapping_add(8);
        let v = read_u8(addr);
        write_u8(addr, v | 0x80);
    }
    result
}

/// `sub_5054B0` @ 0x005054B0: `r = sub_47EE80(a1,a2)`; if `r != 0`,
/// `byte[r+8] &= 0x7F`; return `r`.
pub fn r612dr_5054b0(
    a1: u32,
    a2: u32,
    lookup_47ee80: impl FnOnce(u32, u32) -> u32,
    read_u8: impl FnOnce(u32) -> u8,
    write_u8: impl FnOnce(u32, u8),
) -> u32 {
    let result = lookup_47ee80(a1, a2);
    if result != 0 {
        let addr = result.wrapping_add(8);
        let v = read_u8(addr);
        write_u8(addr, v & 0x7F);
    }
    result
}

/// `sub_545440` @ 0x00545440: node = `a1+0x10`; repeat
/// `node = dword[node + (a3 != 0 ? 0x14 : 0x10)]` while `a2 > dword[node+4]`
/// (signed); return 0 when `word[node] == 0x4253`, else `node`.
pub fn r612dr_545440(
    a1: u32,
    a2: u32,
    a3: u32,
    read_u32: impl Fn(u32) -> u32,
    read_u16: impl Fn(u32) -> u16,
) -> u32 {
    let mut node = a1.wrapping_add(0x10);
    let delta = if a3 != 0 { 0x14u32 } else { 0x10u32 };
    loop {
        node = read_u32(node.wrapping_add(delta));
        if (a2 as i32) <= (read_u32(node.wrapping_add(4)) as i32) {
            break;
        }
    }
    if read_u16(node) == 0x4253 {
        0
    } else {
        node
    }
}

/// `sub_564AF0` @ 0x00564AF0: for `a2 > 0` scan `i in 0..a2` comparing the
/// sign-extended byte at `0x9F034C+i` (the top byte of the dword loaded at
/// `0x9F0349+i`) with `a1`; return 1 on the first match, otherwise 0.
pub fn r612dr_564af0(a1: u32, a2: i32, table_9f034c: &[u8]) -> u32 {
    if a2 <= 0 {
        return 0;
    }
    let want = a1 as i32;
    for &b in table_9f034c.iter().take(a2 as usize) {
        if (b as i8) as i32 == want {
            return 1;
        }
    }
    0
}

/// `sub_4EBDD0` @ 0x004EBDD0: if `dword[a1+0x2C] != 0` return
/// `sub_4EBC00(a1, dword[a1+0x2C])`; otherwise return `a1` unchanged.
pub fn r612dr_4ebdd0(a1: u32, field_2c: u32, callee: impl FnOnce(u32, u32) -> u32) -> u32 {
    if field_2c != 0 {
        callee(a1, field_2c)
    } else {
        a1
    }
}

/// `sub_4FC5B0` @ 0x004FC5B0: `sub_548660(eax=edx+1, edx=0x5BD250,
/// ecx=incoming ecx, ebx=0x32)`.  EDX is the buffer argument, ECX is passed
/// through as the fourth word (the decompiled `this`).
pub fn r612dr_4fc5b0(
    edx_in: u32,
    ecx_in: u32,
    callee: impl FnOnce(u32, u32, u32, u32) -> u32,
) -> u32 {
    callee(edx_in.wrapping_add(1), 0x005B_D250, ecx_in, 0x32)
}

/// `sub_549A10` @ 0x00549A10: if `byte[0x9EF370] == 0` return -10; `v =
/// sub_549CC4()`; if `v == 0` return -8; `byte[v+0x44] = dl`; call
/// `sub_54ADF0(eax=dword[v+8])` and return 0.
pub fn r612dr_549a10(
    dl: u8,
    flag_9ef370: u8,
    init_549cc4: impl FnOnce() -> u32,
    write_u8: impl FnOnce(u32, u8),
    read_u32: impl FnOnce(u32) -> u32,
    release_54adf0: impl FnOnce(u32) -> u32,
) -> i32 {
    if flag_9ef370 == 0 {
        return -10;
    }
    let obj = init_549cc4();
    if obj == 0 {
        return -8;
    }
    write_u8(obj.wrapping_add(0x44), dl);
    let p = read_u32(obj.wrapping_add(8));
    release_54adf0(p);
    0
}

/// `sub_557550` @ 0x00557550: pushes three words
/// `{a2 & 0xFF000000, a2 & 0x00FFFFFF, a1}`, sets `ebx = esp`, `edx = 1`,
/// leaves `eax` untouched, and calls `sub_56F9F0`.
pub fn r612dr_557550(
    eax_in: u32,
    a1_edx: u32,
    a2_ebx: u32,
    callee: impl FnOnce(u32, u32, &[u32; 3]) -> i32,
) -> i32 {
    let words = [a2_ebx & 0xFF00_0000, a2_ebx & 0x00FF_FFFF, a1_edx];
    callee(eax_in, 1, &words)
}

/// `sub_5646C0` @ 0x005646C0: `r = sub_5467E0(0)`; if `r != 0` loop
/// while `0 != dword_5C6210 && 0 == dword_5C6208`, calling `sub_546790(1)`
/// then `r = sub_54A790()`; else if `dword_5C6210 != 0` return
/// `sub_546A20(dword_5C6210)`; return `r`.  This 44-byte block is also the
/// tail of `sub_564690` (`je` targets at 0x564636 / 0x564620).
pub fn r612dr_5646c0(
    g_5c6210: &std::cell::Cell<u32>,
    g_5c6208: &std::cell::Cell<u32>,
    probe_5467e0: impl FnOnce(u32) -> u32,
    sleep_546790: &mut impl FnMut(u32),
    poll_54a790: &mut impl FnMut(u32) -> u32,
    shutdown_546a20: impl FnOnce(u32) -> u32,
) -> u32 {
    let mut result = probe_5467e0(0);
    if result != 0 {
        let v1 = 0u32;
        while v1 != g_5c6210.get() && v1 == g_5c6208.get() {
            sleep_546790(1);
            let arg = g_5c6208.get();
            result = poll_54a790(arg);
        }
    } else if g_5c6210.get() != 0 {
        result = shutdown_546a20(g_5c6210.get());
    }
    result
}

/// `sub_573D50` @ 0x00573D50: if `dword_5C3908 == 0` return the incoming EAX
/// untouched; otherwise `sub_574090(eax=0, ecx=this)`, then
/// `r = sub_580600(eax=1, ecx=0)`; store 0 to both `0x5C3908` and `0x5C39BC`;
/// return `r`.
pub fn r612dr_573d50(
    eax_in: u32,
    ecx_in: u32,
    guard_5c3908: u32,
    first_574090: impl FnOnce(u32, u32),
    second_580600: impl FnOnce(u32, u32) -> u32,
    out_5c3908: &mut u32,
    out_5c39bc: &mut u32,
) -> u32 {
    if guard_5c3908 == 0 {
        return eax_in;
    }
    first_574090(0, ecx_in);
    let result = second_580600(1, 0);
    *out_5c3908 = 0;
    *out_5c39bc = 0;
    result
}

/// `sub_576E30` @ 0x00576E30: `a1 == 0` -> 1; otherwise decrement
/// `dword[a1+8]` (store `v-1`), return 1 when the old `v > 0`; for `v <= 0`
/// call `sub_576DA0(eax=dword[a2+0x14], edx=a2, ebx=dword[a1+4] & 0x7F)`.
pub fn r612dr_576e30(
    a1: u32,
    a2: u32,
    read_u32: impl Fn(u32) -> u32,
    write_u32: impl FnOnce(u32, u32),
    callee: impl FnOnce(u32, u32, u32) -> u32,
) -> u32 {
    if a1 == 0 {
        return 1;
    }
    let v = read_u32(a1.wrapping_add(8));
    write_u32(a1.wrapping_add(8), v.wrapping_sub(1));
    if (v as i32) > 0 {
        return 1;
    }
    let mask = read_u32(a1.wrapping_add(4)) & 0x7F;
    let eax = read_u32(a2.wrapping_add(0x14));
    callee(eax, a2, mask)
}

/// `sub_41DF30` @ 0x0041DF30: returns 1; the stores/increments to the two
/// stack locals do not feed the return value.
pub fn r612dr_41df30() -> u32 {
    1
}

/// `sub_48AEF0` @ 0x0048AEF0: `v = sub_4917C0(a1)`; `sub_48AE90(a1, v)`;
/// return 0.
pub fn r612dr_48aef0(
    a1: u32,
    first_4917c0: impl FnOnce(u32) -> u32,
    second_48ae90: impl FnOnce(u32, u32),
) -> u32 {
    let v = first_4917c0(a1);
    second_48ae90(a1, v);
    0
}

/// `sub_4E8E20` @ 0x004E8E20: loop `r = sub_52E0F0(a1)`; stop and return 0
/// when `r == 0`, else call `sub_52E200(a1, r)` and repeat.
pub fn r612dr_4e8e20(
    a1: u32,
    step_52e0f0: &mut impl FnMut(u32) -> u32,
    consume_52e200: &mut impl FnMut(u32, u32),
) -> u32 {
    loop {
        let r = step_52e0f0(a1);
        if r == 0 {
            return 0;
        }
        consume_52e200(a1, r);
    }
}

/// `sub_5115C0` @ 0x005115C0: calls (in order) 0x46CF00, 0x43A730,
/// 0x522370, 0x539CC0, 0x528CE0, 0x4CD6B0, 0x542510, 0x511210 and returns
/// the last result.  `callee(i)` receives the index 0..=7 in that order.
pub fn r612dr_5115c0(callee: &mut impl FnMut(u32) -> u32) -> u32 {
    let mut result = 0u32;
    for i in 0..8 {
        result = callee(i);
    }
    result
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    fn r612dr_fnv64(bytes: &[u8]) -> u64 {
        let mut h = 0xCBF2_9CE4_8422_2325u64;
        for &b in bytes {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    #[test]
    fn r612dr_code_bytes_and_call_targets_match_dump() {
        assert_eq!(R612DR_EAS.len(), 28);
        assert_eq!(R612DR_SIZES.len(), 28);
        assert_eq!(R612DR_CODE.len(), 28);
        assert_eq!(R612DR_CALLS.len(), 28);
        assert_eq!(R612DR_EAS[0], 0x0049_DD70);
        assert_eq!(R612DR_SIZES[0], 42);
        assert_eq!(R612DR_EAS[27], 0x0051_15C0);
        assert_eq!(R612DR_SIZES[27], 45);
        let mut calls = 0usize;
        for i in 0..28 {
            assert_eq!(
                R612DR_CODE[i].len(),
                R612DR_SIZES[i] as usize,
                "EA {:#x}",
                R612DR_EAS[i]
            );
            assert_eq!(
                r612dr_fnv64(R612DR_CODE[i]),
                R612DR_CODE_FNV64[i],
                "EA {:#x}",
                R612DR_EAS[i]
            );
            for &(off, target) in R612DR_CALLS[i] {
                assert_eq!(
                    r612dr_call_target(R612DR_CODE[i], R612DR_EAS[i], off as usize),
                    Some(target),
                    "EA {:#x} call at +{}",
                    R612DR_EAS[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 32);
        assert_eq!(R612DR_SIZES[16], 43);
        assert_eq!(
            R612DR_CODE_SHA256[0],
            "34c6dd55398b8b7c12dfc66d423d904c642e41e6a09ed11092c8043bde6622ab"
        );
    }

    #[test]
    fn r612dr_49dd70_selects_destination_by_729284() {
        assert_eq!(R612DR_729284, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R612DR_5C09A4, [u32::MAX; 7]);
        assert_eq!(R612DR_72B5C0, [0; 7]);
        for i in 0..7 {
            let arg = 0x1234_0000 + i as u32;
            let (mut a, mut b) = (0xAAAA_AAAAu32, 0xBBBB_BBBBu32);
            let ret = r612dr_49dd70(arg, R612DR_729284[i], &mut a, &mut b);
            assert_eq!(ret, arg);
            if R612DR_729284[i] != 0 {
                assert_eq!((a, b), (arg, 0xBBBB_BBBB), "dump {i}");
            } else {
                assert_eq!((a, b), (0xAAAA_AAAA, arg), "dump {i}");
            }
        }
    }

    #[test]
    fn r612dr_4b2de0_returns_bool_of_4b2d60() {
        assert_eq!(R612DR_CALLS[1], &[(24, 0x004B_2D60)]);
        let cases: [(u32, u32, u32); 4] = [
            (0, 0, 0),
            (7, 1, 1),
            (9, 0x8000_0000, 1),
            (1, 0xFFFF_FFFF, 1),
        ];
        for &(arg, ret, expect) in &cases {
            let seen = Cell::new((0u32, 0u32, 0u32));
            let got = r612dr_4b2de0(arg, arg + 1, arg + 2, |a, b, c| {
                seen.set((a, b, c));
                ret
            });
            assert_eq!(seen.get(), (arg, arg + 1, arg + 2));
            assert_eq!(got, expect);
        }
    }

    #[test]
    fn r612dr_4b70b0_selects_7c4b94_or_7c4b40_then_calls_472780() {
        assert_eq!(R612DR_CALLS[2], &[(33, 0x0047_2780)]);
        assert_eq!(R612DR_7C4B94, [0; 7]);
        assert_eq!(R612DR_7C4B40, [10; 7]);
        for i in 0..7 {
            let seen = Cell::new(0u32);
            let r = r612dr_4b70b0(0, R612DR_7C4B94[i], R612DR_7C4B40[i], |v| {
                seen.set(v);
                0x77
            });
            assert_eq!((r, seen.get()), (0x77, 10), "dump {i}");
            let seen = Cell::new(0u32);
            let r = r612dr_4b70b0(1, R612DR_7C4B94[i], R612DR_7C4B40[i], |v| {
                seen.set(v);
                0x88
            });
            assert_eq!((r, seen.get()), (0x88, 0), "dump {i}");
        }
        // Non-dump values confirm the selector is `a1 != 0`, not a constant.
        assert_eq!(r612dr_4b70b0(0, 111, 222, |v| v as i32), 222);
        assert_eq!(r612dr_4b70b0(5, 111, 222, |v| v as i32), 111);
    }

    #[test]
    fn r612dr_551080_virtual_call_with_4_arg2_struct_returns_out() {
        let mut seen_this = 0u32;
        let mut seen_v4 = [0u32; 3];
        let out = r612dr_551080(0xAA00, 0xBEEF, |this, v4, out| {
            seen_this = this;
            seen_v4 = *v4;
            assert_eq!(v4[0], 4);
            assert_eq!(v4[2], 0xBEEF);
            assert_eq!(v4[1], 0xDEAD_BEEF);
            assert_eq!(*out, 0);
            *out = 0x51;
        });
        assert_eq!(out, 0x51);
        assert_eq!(seen_this, 0xAA00);
        assert_eq!(seen_v4, [4, 0xDEAD_BEEF, 0xBEEF]);
        // out is initialised to zero and returned even when the callee leaves it alone.
        assert_eq!(r612dr_551080(1, 2, |_, _, _| {}), 0);
    }

    #[test]
    fn r612dr_432780_calls_548660_with_64f1ac_and_adds_a2() {
        assert_eq!(R612DR_CALLS[4], &[(24, 0x0054_8660)]);
        for i in 0..7 {
            let before = R612DR_64F1AC[i];
            let mut acc = before;
            let a1 = 0x1234_5678u32;
            let a2 = 0x24u32;
            let ecx = 0x99u32;
            let seen = Cell::new((0u32, 0u32, 0u32, 0u32));
            let r = r612dr_432780(a1, a2, ecx, &mut acc, |eax, edx, ecx, ebx| {
                seen.set((eax, edx, ecx, ebx))
            });
            assert_eq!(seen.get(), (before, a1, ecx, a2), "dump {i}");
            assert_eq!(acc, before.wrapping_add(a2), "dump {i}");
            assert_eq!(r, a2);
        }
        let mut acc = u32::MAX;
        let seen = Cell::new((0u32, 0u32, 0u32, 0u32));
        let r = r612dr_432780(1, 2, 3, &mut acc, |a, b, c, d| seen.set((a, b, c, d)));
        assert_eq!(seen.get(), (u32::MAX, 1, 3, 2));
        assert_eq!(acc, 1);
        assert_eq!(r, 2);
    }

    #[test]
    fn r612dr_475a80_stores_dword_at_31c_when_lookup_nonzero() {
        assert_eq!(R612DR_CALLS[5], &[(10, 0x0047_5A70)]);
        let log = RefCell::new(Vec::<(&'static str, u32, u32)>::new());
        let r = r612dr_475a80(
            || {
                log.borrow_mut().push(("read", 0, 0));
                0xCAFE
            },
            || {
                log.borrow_mut().push(("lookup", 0, 0));
                0x2000_0000
            },
            |addr, v| log.borrow_mut().push(("write", addr, v)),
        );
        assert_eq!(r, 0x2000_0000);
        assert_eq!(
            *log.borrow(),
            vec![
                ("lookup", 0, 0),
                ("read", 0, 0),
                ("write", 0x2000_031C, 0xCAFE)
            ]
        );
        let read_hits = Cell::new(0u32);
        let r = r612dr_475a80(
            || {
                read_hits.set(read_hits.get() + 1);
                1
            },
            || 0,
            |_, _| panic!("must not write when lookup returns 0"),
        );
        assert_eq!((r, read_hits.get()), (0, 0));
    }

    #[test]
    fn r612dr_486bb0_calls_486b00_with_head_and_a1_plus8() {
        assert_eq!(R612DR_CALLS[6], &[(33, 0x0048_6B00)]);
        let seen = Cell::new((0u32, 0u32, 0u32, 0u32));
        let r = r612dr_486bb0(0x1000, 0xAAAA, 0x22, 0x33, |eax, edx, ebx, ecx| {
            seen.set((eax, edx, ebx, ecx));
            0x99
        });
        assert_eq!(seen.get(), (0x1008, 0xAAAA, 0x22, 0x33));
        assert_eq!(r, 0x99);
        let seen = Cell::new((0u32, 0u32, 0u32, 0u32));
        r612dr_486bb0(u32::MAX, 0, 1, 2, |eax, edx, ebx, ecx| {
            seen.set((eax, edx, ebx, ecx));
            0
        });
        assert_eq!(seen.get(), (7, 0, 1, 2));
    }

    #[test]
    fn r612dr_489550_returns_sar16_64_or_minus_one() {
        assert_eq!(R612DR_CALLS[7], &[(12, 0x0048_7C70)]);
        let seen = Cell::new(0u32);
        let r = r612dr_489550(
            0x1000,
            |a| {
                assert_eq!(a, 0x1000);
                1
            },
            |addr| {
                seen.set(addr);
                0x8001_0000
            },
        );
        assert_eq!(r, -32767);
        assert_eq!(seen.get(), 0x1064);
        let r = r612dr_489550(0x1000, |_| 0, |_| panic!("field must not be read"));
        assert_eq!(r, -1);
        assert_eq!(r612dr_489550(0, |_| 1, |_| 0x1234_5678), 0x1234);
        assert_eq!(r612dr_489550(0, |_| 1, |_| 0x8000_0000), -32768);
    }

    #[test]
    fn r612dr_489620_swaps_field_b4() {
        let mut field = 0x1111_2222u32;
        let old = r612dr_489620(&mut field, 0x3333_4444);
        assert_eq!((old, field), (0x1111_2222, 0x3333_4444));
        assert_eq!(r612dr_489620(&mut field, 0), 0x3333_4444);
        assert_eq!(field, 0);
    }

    #[test]
    fn r612dr_4bcbe0_stores_a2_at_5b_a3_at_5a_and_returns_a3() {
        assert!(R612DR_CODE[9]
            .windows(3)
            .any(|w| w == &[0x88u8, 0x42, 0x5B][..]));
        assert!(R612DR_CODE[9]
            .windows(3)
            .any(|w| w == &[0x88u8, 0x42, 0x5A][..]));
        let (mut b5b, mut b5a) = (0xAAu8, 0xBBu8);
        let r = r612dr_4bcbe0(0x12, 0x34, &mut b5b, &mut b5a);
        assert_eq!((b5b, b5a, r), (0x12, 0x34, 0x34));
        let (mut b5b, mut b5a) = (0u8, 0xFFu8);
        let r = r612dr_4bcbe0(0xFE, 0x00, &mut b5b, &mut b5a);
        assert_eq!((b5b, b5a, r), (0xFE, 0x00, 0x00));
    }

    #[test]
    fn r612dr_4eb1b0_calls_4eb320_with_5bcfb0_a1_plus1_a2_minus1() {
        assert_eq!(R612DR_CALLS[10], &[(34, 0x004E_B320)]);
        assert_eq!(R612DR_5BCFB0_DWORD0, [1; 7]);
        let seen = Cell::new((0u32, 0u32, 0u32));
        let r = r612dr_4eb1b0(0x100, 0x20, |eax, edx, ebx| {
            seen.set((eax, edx, ebx));
            0x55
        });
        assert_eq!(seen.get(), (0x005B_CFB0, 0x101, 0x1F));
        assert_eq!(r, 0x55);
        let seen = Cell::new((0u32, 0u32, 0u32));
        r612dr_4eb1b0(u32::MAX, 0, |eax, edx, ebx| {
            seen.set((eax, edx, ebx));
            0
        });
        assert_eq!(seen.get(), (0x005B_CFB0, 0, 0xFFFF_FFFF));
    }

    #[test]
    fn r612dr_4eb1e0_differs_from_4eb1b0_only_in_call_rel32() {
        assert_eq!(R612DR_CALLS[11], &[(34, 0x004E_B320)]);
        assert_eq!(&R612DR_CODE[10][..35], &R612DR_CODE[11][..35]);
        assert_eq!(&R612DR_CODE[10][39..], &R612DR_CODE[11][39..]);
        assert_eq!(R612DR_CODE[10][34], 0xE8);
        assert_eq!(R612DR_CODE[11][34], 0xE8);
        assert_ne!(R612DR_CODE[10], R612DR_CODE[11]);
        assert_ne!(R612DR_CODE_FNV64[10], R612DR_CODE_FNV64[11]);
        let seen = Cell::new((0u32, 0u32, 0u32));
        let r = r612dr_4eb1e0(0x100, 0x20, |eax, edx, ebx| {
            seen.set((eax, edx, ebx));
            0x66
        });
        assert_eq!(seen.get(), (0x005B_CFB0, 0x101, 0x1F));
        assert_eq!(r, 0x66);
    }

    #[test]
    fn r612dr_503f00_writes_800000_and_calls_545990() {
        assert_eq!(R612DR_CALLS[12], &[(32, 0x0054_5990)]);
        let mut slot = 0x1111_2222u32;
        let seen = Cell::new((0u32, 0u32, 0u32, 0u32));
        let r = r612dr_503f00(&mut slot, 0xABCD, |eax, edx, ebx, ecx| {
            seen.set((eax, edx, ebx, ecx));
            0x99
        });
        assert_eq!(slot, 0x0080_0000);
        assert_eq!(seen.get(), (0x0059_C662, 0x0080_0000, 0, 0xABCD));
        assert_eq!(r, 0x99);
    }

    #[test]
    fn r612dr_505480_ors_byte_bit7_at_ptr_plus8() {
        assert_eq!(R612DR_CALLS[13], &[(18, 0x0047_EE80)]);
        let seen = Cell::new((0u32, 0u32));
        let flag = Cell::new(0x0Fu8);
        let r = r612dr_505480(
            0x100,
            0x200,
            |a, b| {
                assert_eq!((a, b), (0x100, 0x200));
                0x3000
            },
            |addr| {
                seen.set((addr, 0));
                flag.get()
            },
            |addr, v| {
                seen.set((seen.get().0, addr));
                flag.set(v);
            },
        );
        assert_eq!(r, 0x3000);
        assert_eq!(seen.get(), (0x3008, 0x3008));
        assert_eq!(flag.get(), 0x8F);
        let hits = Cell::new(0u32);
        let r = r612dr_505480(
            1,
            2,
            |_, _| 0,
            |_| {
                hits.set(hits.get() + 1);
                0
            },
            |_, _| hits.set(hits.get() + 1),
        );
        assert_eq!((r, hits.get()), (0, 0));
    }

    #[test]
    fn r612dr_5054b0_ands_byte_bit7_clear_at_ptr_plus8() {
        assert_eq!(R612DR_CALLS[14], &[(18, 0x0047_EE80)]);
        let seen = Cell::new((0u32, 0u32));
        let flag = Cell::new(0xFFu8);
        let r = r612dr_5054b0(
            0x100,
            0x200,
            |a, b| {
                assert_eq!((a, b), (0x100, 0x200));
                0x3000
            },
            |addr| {
                seen.set((addr, 0));
                flag.get()
            },
            |addr, v| {
                seen.set((seen.get().0, addr));
                flag.set(v);
            },
        );
        assert_eq!(r, 0x3000);
        assert_eq!(seen.get(), (0x3008, 0x3008));
        assert_eq!(flag.get(), 0x7F);
        let flag = Cell::new(0x80u8);
        r612dr_5054b0(0, 0, |_, _| 0x3000, |_| flag.get(), |_, v| flag.set(v));
        assert_eq!(flag.get(), 0x00);
        let hits = Cell::new(0u32);
        let r = r612dr_5054b0(
            1,
            2,
            |_, _| 0,
            |_| {
                hits.set(hits.get() + 1);
                0
            },
            |_, _| hits.set(hits.get() + 1),
        );
        assert_eq!((r, hits.get()), (0, 0));
    }

    #[test]
    fn r612dr_545440_walks_tree_by_a3_branch_and_checks_4253() {
        use std::collections::HashMap;
        let a1 = 0x1000u32;
        let mut m32 = HashMap::<u32, u32>::new();
        let mut m16 = HashMap::<u32, u16>::new();
        m32.insert(a1 + 0x20, 0x2000); // a3 == 0 first node
        m32.insert(a1 + 0x24, 0x3000); // a3 != 0 first node
        m32.insert(0x2004, 5);
        m16.insert(0x2000, 0x4253);
        m32.insert(0x2010, 0x3000);
        m32.insert(0x3004, 100);
        m16.insert(0x3000, 0x1111);
        m32.insert(0x3014, 0x4000);
        m32.insert(0x4004, 200);
        m16.insert(0x4000, 0x2222);
        let r32 = |a: u32| *m32.get(&a).unwrap_or(&0);
        let r16 = |a: u32| *m16.get(&a).unwrap_or(&0);
        assert_eq!(r612dr_545440(a1, 100, 0, r32, r16), 0x3000);
        assert_eq!(r612dr_545440(a1, 5, 0, r32, r16), 0);
        assert_eq!(r612dr_545440(a1, 50, 0, r32, r16), 0x3000);
        assert_eq!(r612dr_545440(a1, 100, 1, r32, r16), 0x3000);
        assert_eq!(r612dr_545440(a1, 101, 1, r32, r16), 0x4000);
        assert_eq!(r612dr_545440(a1, 50, 1, r32, r16), 0x3000);
        // Signed comparison: key -1 is below a2 = 0, so the walk continues.
        let mut signed = m32.clone();
        signed.insert(0x3004, u32::MAX);
        let sr32 = |a: u32| *signed.get(&a).unwrap_or(&0);
        assert_eq!(r612dr_545440(a1, 0, 1, sr32, r16), 0x4000);
    }

    #[test]
    fn r612dr_564af0_scans_sign_extended_bytes_at_9f034c() {
        assert_eq!(R612DR_9F0348_DWORD0, [0; 7]);
        assert_eq!(R612DR_CALLS[16], &[]);
        for i in 0..7 {
            let first = R612DR_9F034C[i][0];
            assert_eq!(
                r612dr_564af0(first as u32, 44, &R612DR_9F034C[i]),
                1,
                "dump {i}"
            );
            assert_eq!(r612dr_564af0(first as u32, 0, &R612DR_9F034C[i]), 0);
            assert_eq!(r612dr_564af0(0x7F, 44, &R612DR_9F034C[i]), 0);
            assert_eq!(R612DR_9F034C[i][8], 0x20);
            assert_eq!(r612dr_564af0(0x20, 44, &R612DR_9F034C[i]), 1);
            assert_eq!(r612dr_564af0(0x20, 8, &R612DR_9F034C[i]), 0);
            assert_eq!(r612dr_564af0(first as u32, 1, &R612DR_9F034C[i]), 1);
        }
        assert_eq!(R612DR_9F034C[0][0], 0x11);
        assert_eq!(R612DR_9F034C[1][0], 0x0E);
        assert_eq!(R612DR_9F034C[4][0], 0x10);
        assert_eq!(R612DR_9F034C[6][0], 0x11);
        // Top byte of the dword loaded at 0x9F0349+i is sign-extended.
        assert_eq!(r612dr_564af0(0xFFFF_FF80, 1, &[0x80]), 1);
        assert_eq!(r612dr_564af0(0x80, 1, &[0x80]), 0);
        assert_eq!(r612dr_564af0(0, -1, &[0]), 0);
        assert_eq!(r612dr_564af0(0, 1, &[1]), 0);
    }

    #[test]
    fn r612dr_4ebdd0_calls_4ebc00_with_field_2c_or_returns_a1() {
        assert_eq!(R612DR_CALLS[17], &[(34, 0x004E_BC00)]);
        let seen = Cell::new((0u32, 0u32));
        let r = r612dr_4ebdd0(0x1000, 0xABCD, |a, b| {
            seen.set((a, b));
            0x77
        });
        assert_eq!(r, 0x77);
        assert_eq!(seen.get(), (0x1000, 0xABCD));
        let hits = Cell::new(0u32);
        let r = r612dr_4ebdd0(0x1000, 0, |_, _| {
            hits.set(hits.get() + 1);
            0
        });
        assert_eq!((r, hits.get()), (0x1000, 0));
    }

    #[test]
    fn r612dr_4fc5b0_calls_548660_with_edx_plus1_5bd250_ecx_32() {
        assert_eq!(R612DR_CALLS[18], &[(35, 0x0054_8660)]);
        assert_eq!(R612DR_5BD250_DWORD0, [0; 7]);
        let seen = Cell::new((0u32, 0u32, 0u32, 0u32));
        let r = r612dr_4fc5b0(0x1000, 0x2000, |eax, edx, ecx, ebx| {
            seen.set((eax, edx, ecx, ebx));
            0x77
        });
        assert_eq!(seen.get(), (0x1001, 0x005B_D250, 0x2000, 0x32));
        assert_eq!(r, 0x77);
        let seen = Cell::new((0u32, 0u32, 0u32, 0u32));
        r612dr_4fc5b0(u32::MAX, 0, |eax, edx, ecx, ebx| {
            seen.set((eax, edx, ecx, ebx));
            0
        });
        assert_eq!(seen.get(), (0, 0x005B_D250, 0, 0x32));
    }

    #[test]
    fn r612dr_549a10_checks_9ef370_byte_then_549cc4_and_writes_44() {
        assert_eq!(R612DR_CALLS[19], &[(15, 0x0054_9CC4), (36, 0x0054_ADF0)]);
        assert_eq!(R612DR_9EF370_BYTE, [1; 7]);
        let init_hits = Cell::new(0u32);
        let r = r612dr_549a10(
            0x42,
            0,
            || {
                init_hits.set(init_hits.get() + 1);
                0
            },
            |_, _| panic!(),
            |_| panic!(),
            |_| panic!(),
        );
        assert_eq!((r, init_hits.get()), (-10, 0));
        let r = r612dr_549a10(0x42, 1, || 0, |_, _| panic!(), |_| panic!(), |_| panic!());
        assert_eq!(r, -8);
        let wr = Cell::new((0u32, 0u8));
        let rel = Cell::new(0u32);
        let r = r612dr_549a10(
            0x42,
            R612DR_9EF370_BYTE[0],
            || 0x2000,
            |addr, v| wr.set((addr, v)),
            |addr| {
                assert_eq!(addr, 0x2008);
                0xCAFE
            },
            |p| {
                rel.set(p);
                0x1234
            },
        );
        assert_eq!(r, 0);
        assert_eq!(wr.get(), (0x2044, 0x42));
        assert_eq!(rel.get(), 0xCAFE);
    }

    #[test]
    fn r612dr_557550_builds_3_word_stack_args_and_passes_eax() {
        assert_eq!(R612DR_CALLS[20], &[(35, 0x0056_F9F0)]);
        let seen = Cell::new((0u32, 0u32));
        let mut words = [0u32; 3];
        let r = r612dr_557550(0x1122_3344, 0xAABB_CCDD, 0x1234_5678, |eax, edx, w| {
            seen.set((eax, edx));
            words = *w;
            0x55
        });
        assert_eq!(seen.get(), (0x1122_3344, 1));
        assert_eq!(words, [0x1200_0000, 0x0034_5678, 0xAABB_CCDD]);
        assert_eq!(r, 0x55);
        let seen = Cell::new(0u32);
        let r = r612dr_557550(0x826140, 0, 0, |eax, _, _| {
            seen.set(eax);
            0
        });
        assert_eq!((seen.get(), r), (0x826140, 0));
    }

    #[test]
    fn r612dr_5646c0_loops_while_zero_and_globals_equal_or_shuts_down() {
        assert_eq!(R612DR_CALLS[21], &[(4, 0x0054_67E0)]);
        assert_eq!(R612DR_5C6210, [0; 7]);
        assert_eq!(R612DR_5C6208, [0; 7]);

        let g10 = Cell::new(0u32);
        let g08 = Cell::new(0u32);
        let mut sleep = |_: u32| panic!("no sleep");
        let mut poll = |_: u32| -> u32 { panic!("no poll") };
        assert_eq!(
            r612dr_5646c0(
                &g10,
                &g08,
                |a| {
                    assert_eq!(a, 0);
                    0
                },
                &mut sleep,
                &mut poll,
                |_| panic!("no shutdown")
            ),
            0
        );

        let g10 = Cell::new(0x1234u32);
        let g08 = Cell::new(0u32);
        let shutdown_seen = Cell::new(0u32);
        let mut sleep = |_: u32| panic!("no sleep");
        let mut poll = |_: u32| -> u32 { panic!("no poll") };
        let r = r612dr_5646c0(
            &g10,
            &g08,
            |_| 0,
            &mut sleep,
            &mut poll,
            |p| {
                shutdown_seen.set(p);
                0x77
            },
        );
        assert_eq!((r, shutdown_seen.get()), (0x77, 0x1234));

        let g10 = Cell::new(0u32);
        let g08 = Cell::new(0u32);
        let mut sleep = |_: u32| panic!("no sleep");
        let mut poll = |_: u32| -> u32 { panic!("no poll") };
        assert_eq!(
            r612dr_5646c0(&g10, &g08, |_| 7, &mut sleep, &mut poll, |_| panic!()),
            7
        );

        // One loop iteration: poll sets 5C6208 to a non-zero value.
        let g10 = Cell::new(0x22u32);
        let g08 = Cell::new(0u32);
        let sleeps = Cell::new(0u32);
        let mut sleep = |n: u32| {
            assert_eq!(n, 1);
            sleeps.set(sleeps.get() + 1);
        };
        let mut poll = |eax: u32| {
            assert_eq!(eax, 0);
            g08.set(0x55);
            9
        };
        let r = r612dr_5646c0(&g10, &g08, |_| 7, &mut sleep, &mut poll, |_| panic!());
        assert_eq!((r, sleeps.get(), g08.get()), (9, 1, 0x55));

        // One loop iteration: poll changes 5C6210 to zero.
        let g10 = Cell::new(0x22u32);
        let g08 = Cell::new(0u32);
        let sleeps = Cell::new(0u32);
        let mut sleep = |_: u32| sleeps.set(sleeps.get() + 1);
        let mut poll = |_eax: u32| {
            g10.set(0);
            0x66
        };
        let r = r612dr_5646c0(&g10, &g08, |_| 7, &mut sleep, &mut poll, |_| panic!());
        assert_eq!((r, sleeps.get()), (0x66, 1));

        // Non-zero probe with 5C6210 != 0 and 5C6208 != 0 skips the loop.
        let g10 = Cell::new(0x22u32);
        let g08 = Cell::new(0x77u32);
        let mut sleep = |_: u32| panic!("no sleep");
        let mut poll = |_: u32| -> u32 { panic!("no poll") };
        assert_eq!(
            r612dr_5646c0(&g10, &g08, |_| 7, &mut sleep, &mut poll, |_| panic!()),
            7
        );
    }

    #[test]
    fn r612dr_573d50_zeroing_globals_after_two_calls_when_guard_nonzero() {
        assert_eq!(R612DR_CALLS[22], &[(13, 0x0057_4090), (25, 0x0058_0600)]);
        assert_eq!(R612DR_5C3908, [1; 7]);
        assert_eq!(R612DR_5C39BC, [5717376; 7]);
        for i in 0..7 {
            let mut g08 = R612DR_5C3908[i];
            let mut gbc = R612DR_5C39BC[i];
            let log = RefCell::new(Vec::<(&'static str, u32, u32)>::new());
            let r = r612dr_573d50(
                0x99,
                0x4000,
                g08,
                |eax, ecx| log.borrow_mut().push(("first", eax, ecx)),
                |eax, ecx| {
                    log.borrow_mut().push(("second", eax, ecx));
                    0x77
                },
                &mut g08,
                &mut gbc,
            );
            assert_eq!(r, 0x77);
            assert_eq!((g08, gbc), (0, 0));
            assert_eq!(*log.borrow(), vec![("first", 0, 0x4000), ("second", 1, 0)]);
        }
        let hits = Cell::new(0u32);
        let mut g08 = 0x1234u32;
        let mut gbc = 0x5678u32;
        let r = r612dr_573d50(
            0x99,
            0x4000,
            0,
            |_, _| hits.set(hits.get() + 1),
            |_, _| {
                hits.set(hits.get() + 1);
                0
            },
            &mut g08,
            &mut gbc,
        );
        assert_eq!((r, hits.get(), g08, gbc), (0x99, 0, 0x1234, 0x5678));
    }

    #[test]
    fn r612dr_576e30_decrements_field8_then_calls_576da0_on_nonpositive() {
        use std::collections::HashMap;
        assert_eq!(R612DR_CALLS[23], &[(36, 0x0057_6DA0)]);
        let reads = Cell::new(0u32);
        let r = r612dr_576e30(
            0,
            0x1000,
            |_| {
                reads.set(reads.get() + 1);
                0
            },
            |_, _| panic!(),
            |_, _, _| panic!(),
        );
        assert_eq!((r, reads.get()), (1, 0));

        // v = 2: store 1, return 1 (uses the pre-decrement value).
        let mem = RefCell::new(HashMap::<u32, u32>::new());
        mem.borrow_mut().insert(0x1008, 2);
        let callee_hits = Cell::new(0u32);
        let r = r612dr_576e30(
            0x1000,
            0x2000,
            |a| *mem.borrow().get(&a).unwrap_or(&0),
            |a, v| {
                mem.borrow_mut().insert(a, v);
            },
            |_, _, _| {
                callee_hits.set(callee_hits.get() + 1);
                0
            },
        );
        assert_eq!((r, callee_hits.get()), (1, 0));
        assert_eq!(mem.borrow().get(&0x1008), Some(&1));

        // v = 1: store 0, still return 1.
        mem.borrow_mut().insert(0x1008, 1);
        let r = r612dr_576e30(
            0x1000,
            0x2000,
            |a| *mem.borrow().get(&a).unwrap_or(&0),
            |a, v| {
                mem.borrow_mut().insert(a, v);
            },
            |_, _, _| panic!("v=1 must not call 576DA0"),
        );
        assert_eq!(r, 1);
        assert_eq!(mem.borrow().get(&0x1008), Some(&0));

        // v = 0: store 0xFFFFFFFF, then call with (eax=[a2+0x14], edx=a2, ebx=field4&0x7F).
        mem.borrow_mut().insert(0x1008, 0);
        mem.borrow_mut().insert(0x1004, 0x1234_5689);
        mem.borrow_mut().insert(0x2000 + 0x14, 0xCAFE);
        let seen = Cell::new((0u32, 0u32, 0u32));
        let r = r612dr_576e30(
            0x1000,
            0x2000,
            |a| *mem.borrow().get(&a).unwrap_or(&0),
            |a, v| {
                mem.borrow_mut().insert(a, v);
            },
            |eax, edx, ebx| {
                seen.set((eax, edx, ebx));
                0x55
            },
        );
        assert_eq!(seen.get(), (0xCAFE, 0x2000, 0x09));
        assert_eq!(r, 0x55);
        assert_eq!(mem.borrow().get(&0x1008), Some(&0xFFFF_FFFF));

        // Negative old value also takes the callee path (signed jle).
        mem.borrow_mut().insert(0x1008, 0x8000_0000);
        let seen = Cell::new((0u32, 0u32, 0u32));
        let r = r612dr_576e30(
            0x1000,
            0x2000,
            |a| *mem.borrow().get(&a).unwrap_or(&0),
            |a, v| {
                mem.borrow_mut().insert(a, v);
            },
            |eax, edx, ebx| {
                seen.set((eax, edx, ebx));
                0x66
            },
        );
        assert_eq!(seen.get(), (0xCAFE, 0x2000, 0x09));
        assert_eq!(r, 0x66);
        assert_eq!(mem.borrow().get(&0x1008), Some(&0x7FFF_FFFF));
    }

    #[test]
    fn r612dr_41df30_returns_one() {
        assert_eq!(r612dr_41df30(), 1);
        assert_eq!(
            &R612DR_CODE[24][36..45],
            &[0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3]
        );
    }

    #[test]
    fn r612dr_48aef0_calls_4917c0_then_48ae90_returns_zero() {
        assert_eq!(R612DR_CALLS[25], &[(20, 0x0049_17C0), (32, 0x0048_AE90)]);
        let log = RefCell::new(Vec::<(&'static str, u32, u32)>::new());
        let r = r612dr_48aef0(
            0x1000,
            |a| {
                log.borrow_mut().push(("first", a, 0));
                0xCAFE
            },
            |a, b| log.borrow_mut().push(("second", a, b)),
        );
        assert_eq!(r, 0);
        assert_eq!(
            *log.borrow(),
            vec![("first", 0x1000, 0), ("second", 0x1000, 0xCAFE)]
        );
    }

    #[test]
    fn r612dr_4e8e20_loops_52e0f0_until_zero_calling_52e200() {
        assert_eq!(R612DR_CALLS[26], &[(13, 0x0052_E0F0), (33, 0x0052_E200)]);
        let seq = RefCell::new(std::collections::VecDeque::from(vec![0x10u32, 0x20, 0]));
        let log = RefCell::new(Vec::<(&'static str, u32, u32)>::new());
        let mut step = |a: u32| {
            assert_eq!(a, 0x1000);
            log.borrow_mut().push(("step", a, 0));
            seq.borrow_mut().pop_front().unwrap()
        };
        let mut consume = |a: u32, b: u32| log.borrow_mut().push(("consume", a, b));
        let r = r612dr_4e8e20(0x1000, &mut step, &mut consume);
        assert_eq!(r, 0);
        assert_eq!(
            *log.borrow(),
            vec![
                ("step", 0x1000, 0),
                ("consume", 0x1000, 0x10),
                ("step", 0x1000, 0),
                ("consume", 0x1000, 0x20),
                ("step", 0x1000, 0)
            ]
        );
        let log = RefCell::new(Vec::<(&'static str, u32, u32)>::new());
        let mut step = |_: u32| {
            log.borrow_mut().push(("step", 0, 0));
            0
        };
        let mut consume = |_, _: u32| log.borrow_mut().push(("consume", 0, 0));
        assert_eq!(r612dr_4e8e20(0, &mut step, &mut consume), 0);
        assert_eq!(*log.borrow(), vec![("step", 0, 0)]);
    }

    #[test]
    fn r612dr_5115c0_calls_eight_routines_in_order_and_returns_last() {
        assert_eq!(
            R612DR_CALLS[27],
            &[
                (3, 0x0046_CF00),
                (8, 0x0043_A730),
                (13, 0x0052_2370),
                (18, 0x0053_9CC0),
                (23, 0x0052_8CE0),
                (28, 0x004C_D6B0),
                (33, 0x0054_2510),
                (38, 0x0051_1210)
            ]
        );
        let log = RefCell::new(Vec::<u32>::new());
        let r = r612dr_5115c0(&mut |i| {
            log.borrow_mut().push(i);
            10 + i
        });
        assert_eq!(r, 17);
        assert_eq!(*log.borrow(), vec![0, 1, 2, 3, 4, 5, 6, 7]);
        assert_eq!(r612dr_5115c0(&mut |_| 0), 0);
    }
}
