//! Round 614 Batch EJ -- dump-numeric alignment of 28 tiny functions (34..37 B).
//!
//! Evidence: code bytes, direct `call rel32` targets and data globals come from
//! the seven sparse read-only dumps (`pairfinal`, `gstatecheck`, `gstatecheck2`,
//! `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! Every body is byte-identical in 7/7 dumps.  No image or perceptual metric is
//! used.  Call-target semantics are taken from `re/decompiled/all/`.
//!
//! | EA | size | shape |
//! |---|---|---|
//! | 0x004517D0 .. 0x00451860 (4 EAs) | 34 | `sub_4516E0(eax=3/2/4/1, edx=a1, ebx=a2)` tail call |
//! | 0x0047D8E0 | 34 | `dword_7C4D40=0; dword_7C4BF4=0; return 3` |
//! | 0x005508F0 | 34 | null -> 0x9ED650; `call [*obj+0x44](obj, {0,?,a2}); return v3[0]` |
//! | 0x00551C60 | 34 | copy count words, zero words advance without store; return end |
//! | 0x00568DAE | 34 | `dst[i] = off_5C6D88[src_byte[i]]` for count bytes |
//! | 0x00576AA0 | 34 | indirect call via `[[a1+0x14]+4]+0xC`; `eax >= [edx+8]+4` |
//! | 0x0046FB70..0x0046FC70 (3 EAs) | 35 | call 46FBA0/FC20/FCA0 with 5B2C4C/84/BC; return a1 |
//! | 0x00496230 | 35 | `sub_519890(); return 2` |
//! | 0x004BCBB0 | 35 | `sub_4B8FC0(a1); return sub_4B8DE0(a1, leftover ecx)` |
//! | 0x0055AA40 | 35 | zero 5C685C, 5C6864, 5C6868, 5C686C, 5C6860 |
//! | 0x00579F24, 0x0057A0F4 | 35 | write `((a3&0xFF)<<24)\x7c((a2&0xFF)<<8)` to a1[0],a1[1]; return saved eax |
//! | 0x00451990 | 36 | `v3=a1; return sub_451030(&v3, 0, v2[10])` |
//! | 0x004A2110 | 36 | `++dword_5B874C; return 9` |
//! | 0x005458F0 | 36 | `sub_545470(table[g_5C3998 & 0xF],0,0)`; `result ? [result+4] : result` |
//! | 0x0055C9B0 | 36 | copy 9EDAD4/9EDAD0/9EDAEC -> 5C3910/14/18; return 9EDAEC |
//! | 0x00579E00, 0x00579F00, 0x00579FD0, 0x0057A0D0 | 36 | install two callbacks at +8/+12 or +16/+20 |
//! | 0x004441F0 | 37 | `dword_661A08=0; return 0` |
//! | 0x00463650 | 37 | `sub_526630(); sub_526660(); return 0` |
//! | 0x004641D0 | 37 | `dword[a1+0x2C]=0x5B2490; return 0` |

#![allow(dead_code)]

/// Dump order used by every `R614EJ_*` per-dump array.
pub const R614EJ_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// Entry EA, body size, SHA-256 and FNV-1a of the dumped code bytes (identical 7/7).
pub const R614EJ_EAS: [u32; 28] = [
    0x004517D0, 0x00451800, 0x00451830, 0x00451860, 0x0047D8E0, 0x005508F0, 0x00551C60, 0x00568DAE,
    0x00576AA0, 0x0046FB70, 0x0046FBF0, 0x0046FC70, 0x00496230, 0x004BCBB0, 0x0055AA40, 0x00579F24,
    0x0057A0F4, 0x00451990, 0x004A2110, 0x005458F0, 0x0055C9B0, 0x00579E00, 0x00579F00, 0x00579FD0,
    0x0057A0D0, 0x004441F0, 0x00463650, 0x004641D0,
];

pub const R614EJ_SIZES: [u16; 28] = [
    34, 34, 34, 34, 34, 34, 34, 34, 34, 35, 35, 35, 35, 35, 35, 35, 35, 36, 36, 36, 36, 36, 36, 36,
    36, 37, 37, 37,
];

pub const R614EJ_CODE_SHA256: [&str; 28] = [
    "aedc6c7ee16d3b3e7c0f38d161701dbf637384715cb58bab08d1271ba98de43f",
    "05151a557ae3898257827ad0039c8151f3198edf1502ece2b1ded2ee2e74727f",
    "22ba8a6034886d095557de6ed3e81c41e0db5b3353d353882dd2795b5a71f54a",
    "2f10a67f193468d03f231d7f2df4354f76909f79213d4f49073a2deabfa4e396",
    "bf92d2d8454053a527280a03058b9dc029e1aa917a6e00a045696fced38f5f61",
    "8b49ffde8def7793942969c6dd2f93a409ec6ec09f6992814c350f53851cc908",
    "2faf3b2c257a646f5f3c856ed446cb8f15b62ff62eb69a7dc237dbae713997cf",
    "a6d484b4d7078dabf3a1864cf05304c3cc1fb860b6d5da07607a30120d60f75c",
    "d9915ed198bb18241f5f6a72bb3155d411ec228d376a071e31ed6d8b20026c27",
    "1a1c350248593e6b3919999951a63204cd9a6948672486846c0f525a03c22110",
    "6ff9be642f311919ac6e264c7e52f63533b435af8fff965f11d03d97ebf37929",
    "e99d8b005529ff5e1fcf97ad79d0c0498c709e688c8900545aa3ef2689c9471a",
    "1df08d53082f1854be76060884f969fe4e0a0318259fa24976b219198487f413",
    "1454b493b40df52d11364de846993d13d722fc4216341d50ca5061a15e0e2fb4",
    "f27591dced19404370f51fd9867bb83f0eb8bae790c2f15cfb48be4d276f271e",
    "d5afd09d7b8f3422e5265ec39c2ee7a16b8d3d4e8f6180e1ddfe0397b5340d90",
    "d5afd09d7b8f3422e5265ec39c2ee7a16b8d3d4e8f6180e1ddfe0397b5340d90",
    "9a0b7ad2588791ff6960d7c230d7fece4955f8cfb51801326442a6a3ee02f878",
    "a5023fb8b6d6f213e1c0c52d0e86af1b01b95faf584facb64c1a2864dd275baf",
    "6675d86997b07707d283f1f2b162766dd7fac337a97e8b4f355cec39bf539bf4",
    "838d737fb7f2e611af2119ed49a00a1fa45b80fc138590715f98d56959c0de4a",
    "f0be89bc1c61766e506f656210e1622e5dbed2e10d8c89ade49120079ea9e1b0",
    "090efcc28dbd8d0f5e5ad2a3f5774ade5d474480fe2661ae724f49ca4ab10ba7",
    "b4921c8e68582a3358a55b89ffa064b44591ad3ebd3b5f83238669056cfbab78",
    "b929366021db66ae38eb19d0f6ee01d3a04a6b8c3580c70c15330abacf969e19",
    "38472c0b83b59bee5243f4f005486fba91c3dda3748046b748d982e42b5d54f6",
    "3419eb6da160115414a9e273fab8e37d83c30f9cdab3eede9cc6f6373753ec37",
    "2eb294bb5ef53c352545dd1e6aee2dd1b2c5252e9961fecd8ec125ad3e9049ec",
];

pub const R614EJ_CODE_FNV64: [u64; 28] = [
    0x7E39697C580D541C,
    0x81DFEC8F3BC61FBD,
    0x491177471126CCE7,
    0xE401EAA45170857A,
    0x19B7BDD98160B068,
    0x10525DB0F2DCD92F,
    0xC88C83CBD9CBFEF0,
    0xE0232C9DDECB6AC8,
    0x385DFA89D72FA0F7,
    0xCC65DE9382A8A7FD,
    0x30572E181E94B2C5,
    0x944D5A72884F6A2D,
    0x87D8D79C07ED907A,
    0xF16E0231FD9DBB5F,
    0x2486B648FF187D13,
    0x8C9D1CFD60CEF75B,
    0x8C9D1CFD60CEF75B,
    0xEE64E1D528B0BCAF,
    0xB96760912E647E8D,
    0xF207708608BD8DD5,
    0xC14DE60DD4458A23,
    0x2D410B9A5AB41460,
    0xAB5DDF82246BB3DA,
    0xE5CE740D3A643009,
    0x2868F9C639714AD9,
    0xED0F81111FA2F4E8,
    0xE56AEC167EC3C1E4,
    0xE32605F5B11300CB,
];

/// Dumped body per EA (7/7 identical; 34, 35, 36 or 37 bytes).
pub const R614EJ_CODE: [&[u8]; 28] = [
    &[
        0x53, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B, 0x5D,
        0xFC, 0x8B, 0x55, 0xF8, 0xB8, 0x03, 0x00, 0x00, 0x00, 0xE8, 0xF3, 0xFE, 0xFF, 0xFF, 0x89,
        0xEC, 0x5D, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B, 0x5D,
        0xFC, 0x8B, 0x55, 0xF8, 0xB8, 0x02, 0x00, 0x00, 0x00, 0xE8, 0xC3, 0xFE, 0xFF, 0xFF, 0x89,
        0xEC, 0x5D, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B, 0x5D,
        0xFC, 0x8B, 0x55, 0xF8, 0xB8, 0x04, 0x00, 0x00, 0x00, 0xE8, 0x93, 0xFE, 0xFF, 0xFF, 0x89,
        0xEC, 0x5D, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B, 0x5D,
        0xFC, 0x8B, 0x55, 0xF8, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xE8, 0x63, 0xFE, 0xFF, 0xFF, 0x89,
        0xEC, 0x5D, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x31, 0xD2, 0x89, 0x15, 0x40,
        0x4D, 0x7C, 0x00, 0x89, 0x15, 0xF4, 0x4B, 0x7C, 0x00, 0xB8, 0x03, 0x00, 0x00, 0x00, 0x89,
        0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x52, 0x83, 0xEC, 0x04, 0x85, 0xC0, 0x75, 0x05, 0xB8, 0x50, 0xD6, 0x9E, 0x00, 0x89,
        0xE2, 0x8B, 0x00, 0x52, 0x8B, 0x08, 0x50, 0xFF, 0x51, 0x44, 0x8B, 0x04, 0x24, 0x83, 0xC4,
        0x04, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x51, 0x66, 0x8B, 0x08, 0x66, 0x85, 0xC9, 0x75, 0x0B, 0x83, 0xC2, 0x02, 0x83, 0xC0, 0x02,
        0x4B, 0x75, 0xEF, 0x59, 0xC3, 0x66, 0x89, 0x0A, 0x83, 0xC2, 0x02, 0x83, 0xC0, 0x02, 0x4B,
        0x75, 0xE1, 0x59, 0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0x8B, 0x3D, 0x88, 0x6D, 0x5C, 0x00, 0x31, 0xC9, 0x8A, 0x08, 0x83, 0xEB,
        0x01, 0x8D, 0x40, 0x01, 0x8D, 0x52, 0x04, 0x8B, 0x34, 0x8F, 0x89, 0x72, 0xFC, 0x7F, 0xED,
        0x5F, 0x5E, 0x59, 0xC3,
    ],
    &[
        0x51, 0x52, 0x8B, 0x50, 0x14, 0x8B, 0x4A, 0x04, 0xFF, 0x51, 0x0C, 0x8B, 0x52, 0x08, 0x83,
        0xC2, 0x04, 0x39, 0xD0, 0x72, 0x08, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x5A, 0x59, 0xC3, 0x31,
        0xC0, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xA1, 0x4C, 0x2C, 0x5B, 0x00, 0xE8,
        0x1D, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45,
        0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xA1, 0x84, 0x2C, 0x5B, 0x00, 0xE8,
        0x1D, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45,
        0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xA1, 0xBC, 0x2C, 0x5B, 0x00, 0xE8,
        0x1D, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45,
        0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xE8, 0x52, 0x36, 0x08, 0x00, 0x8B,
        0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0xB8, 0x02, 0x00, 0x00,
        0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xE8, 0xF9, 0xC3, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0xE8, 0x11, 0xC2, 0xFF,
        0xFF, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x31, 0xD2, 0x89, 0x15, 0x5C, 0x68, 0x5C, 0x00, 0x89, 0x15, 0x64, 0x68, 0x5C, 0x00,
        0x89, 0x15, 0x68, 0x68, 0x5C, 0x00, 0x89, 0x15, 0x6C, 0x68, 0x5C, 0x00, 0x89, 0x15, 0x60,
        0x68, 0x5C, 0x00, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x8B, 0xEC, 0x50, 0x53, 0x56, 0x8B, 0x75, 0x08, 0x8B, 0x45, 0x10, 0xC1, 0xE0, 0x18,
        0x8B, 0x5D, 0x0C, 0x66, 0x8B, 0xC3, 0x66, 0xC1, 0xE0, 0x08, 0x89, 0x06, 0x89, 0x46, 0x04,
        0x5E, 0x5B, 0x58, 0xC9, 0xC3,
    ],
    &[
        0x55, 0x8B, 0xEC, 0x50, 0x53, 0x56, 0x8B, 0x75, 0x08, 0x8B, 0x45, 0x10, 0xC1, 0xE0, 0x18,
        0x8B, 0x5D, 0x0C, 0x66, 0x8B, 0xC3, 0x66, 0xC1, 0xE0, 0x08, 0x89, 0x06, 0x89, 0x46, 0x04,
        0x5E, 0x5B, 0x58, 0xC9, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x30, 0x89, 0x45, 0xFC, 0x8D, 0x5D, 0xD0, 0x8D,
        0x45, 0xFC, 0x31, 0xD2, 0xE8, 0x88, 0xF6, 0xFF, 0xFF, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8,
        0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xFF, 0x05, 0x4C, 0x87, 0x5B, 0x00,
        0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0xB8, 0x09, 0x00,
        0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x52, 0xA1, 0x98, 0x39, 0x5C, 0x00, 0x83, 0xE0, 0x0F, 0x31, 0xDB, 0x31, 0xD2, 0x8B,
        0x04, 0x85, 0x4C, 0x6C, 0x9E, 0x00, 0xE8, 0x66, 0xFB, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x03,
        0x8B, 0x40, 0x04, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0xA1, 0xD4, 0xDA, 0x9E, 0x00, 0xA3, 0x10, 0x39, 0x5C, 0x00, 0xA1, 0xD0, 0xDA, 0x9E, 0x00,
        0xA3, 0x14, 0x39, 0x5C, 0x00, 0xA1, 0xEC, 0xDA, 0x9E, 0x00, 0xA3, 0x18, 0x39, 0x5C, 0x00,
        0xA1, 0x18, 0x39, 0x5C, 0x00, 0xC3,
    ],
    &[
        0x55, 0x8B, 0xEC, 0x50, 0x56, 0x8B, 0x75, 0x08, 0x8B, 0x45, 0x0C, 0x89, 0x46, 0x10, 0xC7,
        0x00, 0x5D, 0x9E, 0x57, 0x00, 0x8B, 0x45, 0x10, 0x89, 0x46, 0x14, 0xC7, 0x00, 0x24, 0x9E,
        0x57, 0x00, 0x5E, 0x58, 0xC9, 0xC3,
    ],
    &[
        0x55, 0x8B, 0xEC, 0x50, 0x56, 0x8B, 0x75, 0x08, 0x8B, 0x45, 0x0C, 0x89, 0x46, 0x08, 0xC7,
        0x00, 0x47, 0x9F, 0x57, 0x00, 0x8B, 0x45, 0x10, 0x89, 0x46, 0x0C, 0xC7, 0x00, 0x24, 0x9F,
        0x57, 0x00, 0x5E, 0x58, 0xC9, 0xC3,
    ],
    &[
        0x55, 0x8B, 0xEC, 0x50, 0x56, 0x8B, 0x75, 0x08, 0x8B, 0x45, 0x0C, 0x89, 0x46, 0x10, 0xC7,
        0x00, 0x2D, 0xA0, 0x57, 0x00, 0x8B, 0x45, 0x10, 0x89, 0x46, 0x14, 0xC7, 0x00, 0xF4, 0x9F,
        0x57, 0x00, 0x5E, 0x58, 0xC9, 0xC3,
    ],
    &[
        0x55, 0x8B, 0xEC, 0x50, 0x56, 0x8B, 0x75, 0x08, 0x8B, 0x45, 0x0C, 0x89, 0x46, 0x08, 0xC7,
        0x00, 0x17, 0xA1, 0x57, 0x00, 0x8B, 0x45, 0x10, 0x89, 0x46, 0x0C, 0xC7, 0x00, 0xF4, 0xA0,
        0x57, 0x00, 0x5E, 0x58, 0xC9, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x31, 0xD2, 0x89, 0x15, 0x08,
        0x1A, 0x66, 0x00, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC,
        0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xE8, 0xD2, 0x2F, 0x0C, 0x00, 0xE8,
        0xFD, 0x2F, 0x0C, 0x00, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45,
        0xFC, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xC7, 0x40, 0x2C,
        0x90, 0x24, 0x5B, 0x00, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45,
        0xFC, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
];

/// Direct `call rel32` instructions as `(offset-in-body, target)`.
pub const R614EJ_DIRECT_CALLS: [&[(u8, u32)]; 28] = [
    &[(24, 0x004516E0)],
    &[(24, 0x004516E0)],
    &[(24, 0x004516E0)],
    &[(24, 0x004516E0)],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[(14, 0x0046FBA0)],
    &[(14, 0x0046FC20)],
    &[(14, 0x0046FCA0)],
    &[(9, 0x00519890)],
    &[(18, 0x004B8FC0), (26, 0x004B8DE0)],
    &[],
    &[],
    &[],
    &[(19, 0x00451030)],
    &[],
    &[(21, 0x00545470)],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[(9, 0x00526630), (14, 0x00526660)],
    &[],
];

/// Decode the `call rel32` target at `off` in a dumped body.
pub fn r614ej_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let end = off.checked_add(5)?;
    if code.get(off..end)?.first() != Some(&0xE8) {
        return None;
    }
    let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
    Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
}

// ---------------------------------------------------------------------------
// Dump-observed globals (7 values in R614EJ_DUMPS order).
// ---------------------------------------------------------------------------

/// `dword_7C4D40` (0x007C4D40): 0 in 7/7 dumps.
pub const R614EJ_DWORD_7C4D40: [u32; 7] = [0; 7];
/// `dword_7C4BF4` (0x007C4BF4): 0 in 7/7 dumps.
pub const R614EJ_DWORD_7C4BF4: [u32; 7] = [0; 7];
/// `dword_9ED650` (0x009ED650): 0 in 7/7 dumps (null fallback slot).
pub const R614EJ_DWORD_9ED650: [u32; 7] = [0; 7];

/// `off_5C6D88` (0x005C6D88) -> 0x00A1133C in 7/7 dumps (256-entry dword palette).
pub const R614EJ_DWORD_5C6D88: [u32; 7] = [0x00A1_133C; 7];
/// Palette first 16 dwords at 0x00A1133C: identical in 6/7 dumps (pairfinal et al.).
pub const R614EJ_PALETTE_FIRST16: [u32; 16] = [
    0x0000_0000,
    0x1F00_0000,
    0x3F00_0000,
    0x5F00_0000,
    0x7F00_0000,
    0x9F00_0000,
    0xBF00_0000,
    0xDF00_0000,
    0xFF00_0000,
    0xFF24_2424,
    0xFF48_4848,
    0xFF6D_6D6D,
    0xFF91_9191,
    0xFFB6_B6B6,
    0xFFDA_DADA,
    0xFFFF_FFFF,
];
/// `dialog` dump palette first 16 dwords (differs at indices 0..14; index 15 same).
pub const R614EJ_PALETTE_DIALOG_FIRST16: [u32; 16] = [
    0x00FF_FFFF,
    0x11FF_FFFF,
    0x22FF_FFFF,
    0x33FF_FFFF,
    0x44FF_FFFF,
    0x55FF_FFFF,
    0x66FF_FFFF,
    0x77FF_FFFF,
    0x88FF_FFFF,
    0x99FF_FFFF,
    0xAAFF_FFFF,
    0xBBFF_FFFF,
    0xCCFF_FFFF,
    0xDDFF_FFFF,
    0xEEFF_FFFF,
    0xFFFF_FFFF,
];

/// `dword_5C685C` / `dword_5C6860` / `dword_5C6864` / `dword_5C6868` / `dword_5C686C`.
pub const R614EJ_DWORD_5C685C: [u32; 7] = [0x0057_3D50; 7];
pub const R614EJ_DWORD_5C6860: [u32; 7] = [0x0057_3DE0; 7];
pub const R614EJ_DWORD_5C6864: [u32; 7] = [0x0057_4090; 7];
pub const R614EJ_DWORD_5C6868: [u32; 7] = [0x0057_4100; 7];
pub const R614EJ_DWORD_5C686C: [u32; 7] = [0x0057_4140; 7];

/// `dword_5B874C` (0x005B874C): 1 in 7/7 dumps.
pub const R614EJ_DWORD_5B874C: [u32; 7] = [1; 7];
/// `dword_5C3998` (0x005C3998): 0 in 7/7 dumps.
pub const R614EJ_DWORD_5C3998: [u32; 7] = [0; 7];
/// 16-entry pointer table at 0x009E6C4C: entries 0 and 1 equal, entries 2..15 zero.
pub const R614EJ_TABLE_9E6C4C: [[u32; 16]; 7] = [
    [
        0x052E_0040,
        0x052E_0040,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ],
    [
        0x0295_0040,
        0x0295_0040,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ],
    [
        0x02A0_0040,
        0x02A0_0040,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ],
    [
        0x0297_0040,
        0x0297_0040,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ],
    [
        0x0295_0040,
        0x0295_0040,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ],
    [
        0x0295_0040,
        0x0295_0040,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ],
    [
        0x028D_0040,
        0x028D_0040,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ],
];

/// `dword_9EDAD4` = 640 (0x280) and `dword_9EDAD0` = 480 (0x1E0) in 7/7 dumps.
pub const R614EJ_DWORD_9EDAD4: [u32; 7] = [640; 7];
pub const R614EJ_DWORD_9EDAD0: [u32; 7] = [480; 7];
/// `dword_9EDAEC` in dump order: [0, 0, 0, 0, 0, 1, 0].
pub const R614EJ_DWORD_9EDAEC: [u32; 7] = [0, 0, 0, 0, 0, 1, 0];
/// `dword_5C3910` / `dword_5C3914` / `dword_5C3918`: 0 in 7/7 dumps.
pub const R614EJ_DWORD_5C3910: [u32; 7] = [0; 7];
pub const R614EJ_DWORD_5C3914: [u32; 7] = [0; 7];
pub const R614EJ_DWORD_5C3918: [u32; 7] = [0; 7];

/// `dword_661A08` (0x00661A08): 0 in 7/7 dumps.
pub const R614EJ_DWORD_661A08: [u32; 7] = [0; 7];
/// `dword_5B2490` (0x005B2490): 0x0069828C in 7/7 dumps.
pub const R614EJ_DWORD_5B2490: [u32; 7] = [0x0069_828C; 7];
/// `dword_5B2C4C` / `dword_5B2C84` / `dword_5B2CBC`.
pub const R614EJ_DWORD_5B2C4C: [u32; 7] = [0x006C_9C9C; 7];
pub const R614EJ_DWORD_5B2C84: [u32; 7] = [0x006C_9ECC; 7];
pub const R614EJ_DWORD_5B2CBC: [u32; 7] = [0x006C_A0FC; 7];

// Field offsets / immediates decoded from the dumped bodies.
pub const R614EJ_4516E0_TARGET: u32 = 0x0045_16E0;
pub const R614EJ_4516E0_MODES: [u32; 4] = [3, 2, 4, 1];
pub const R614EJ_47D8E0_G1: u32 = 0x007C_4D40;
pub const R614EJ_47D8E0_G2: u32 = 0x007C_4BF4;
pub const R614EJ_5508F0_FALLBACK: u32 = 0x009E_D650;
pub const R614EJ_5508F0_VTABLE_SLOT: u8 = 0x44;
pub const R614EJ_568DAE_TABLE_PTR: u32 = 0x005C_6D88;
pub const R614EJ_576AA0_OBJ_FIELD: u8 = 0x14;
pub const R614EJ_576AA0_VTABLE_SLOT: u8 = 0x0C;
pub const R614EJ_576AA0_SIZE_FIELD: u8 = 8;
pub const R614EJ_576AA0_HEADER_ADD: u32 = 4;
pub const R614EJ_46FB70_GLOBAL: u32 = 0x005B_2C4C;
pub const R614EJ_46FB70_CALL: u32 = 0x0046_FBA0;
pub const R614EJ_46FBF0_GLOBAL: u32 = 0x005B_2C84;
pub const R614EJ_46FBF0_CALL: u32 = 0x0046_FC20;
pub const R614EJ_46FC70_GLOBAL: u32 = 0x005B_2CBC;
pub const R614EJ_46FC70_CALL: u32 = 0x0046_FCA0;
pub const R614EJ_496230_CALL: u32 = 0x0051_9890;
pub const R614EJ_496230_RETURN: i32 = 2;
pub const R614EJ_4BCBB0_CALLS: [u32; 2] = [0x004B_8FC0, 0x004B_8DE0];
pub const R614EJ_55AA40_GLOBALS: [u32; 5] = [
    0x005C_685C,
    0x005C_6864,
    0x005C_6868,
    0x005C_686C,
    0x005C_6860,
];
pub const R614EJ_579F24_PACK_SHIFTS: [u8; 2] = [24, 8];
pub const R614EJ_451990_CALL: u32 = 0x0045_1030;
pub const R614EJ_451990_A2: u32 = 0;
pub const R614EJ_451990_WORDS: usize = 10;
pub const R614EJ_4A2110_GLOBAL: u32 = 0x005B_874C;
pub const R614EJ_4A2110_RETURN: i32 = 9;
pub const R614EJ_5458F0_INDEX_GLOBAL: u32 = 0x005C_3998;
pub const R614EJ_5458F0_TABLE: u32 = 0x009E_6C4C;
pub const R614EJ_5458F0_MASK: u32 = 0xF;
pub const R614EJ_5458F0_CALL: u32 = 0x0054_5470;
pub const R614EJ_55C9B0_SRC: [u32; 3] = [0x009E_DAD4, 0x009E_DAD0, 0x009E_DAEC];
pub const R614EJ_55C9B0_DST: [u32; 3] = [0x005C_3910, 0x005C_3914, 0x005C_3918];
pub const R614EJ_579E00_FIELDS: [u8; 2] = [0x10, 0x14];
pub const R614EJ_579E00_CALLBACKS: [u32; 2] = [0x0057_9E5D, 0x0057_9E24];
pub const R614EJ_579F00_FIELDS: [u8; 2] = [8, 0x0C];
pub const R614EJ_579F00_CALLBACKS: [u32; 2] = [0x0057_9F47, 0x0057_9F24];
pub const R614EJ_579FD0_FIELDS: [u8; 2] = [0x10, 0x14];
pub const R614EJ_579FD0_CALLBACKS: [u32; 2] = [0x0057_A02D, 0x0057_9FF4];
pub const R614EJ_57A0D0_FIELDS: [u8; 2] = [8, 0x0C];
pub const R614EJ_57A0D0_CALLBACKS: [u32; 2] = [0x0057_A117, 0x0057_A0F4];
pub const R614EJ_4441F0_GLOBAL: u32 = 0x0066_1A08;
pub const R614EJ_463650_CALLS: [u32; 2] = [0x0052_6630, 0x0052_6660];
pub const R614EJ_4641D0_FIELD: u8 = 0x2C;
pub const R614EJ_4641D0_VALUE: u32 = 0x005B_2490;

// ===========================================================================
// Function bodies (EA order).
// ===========================================================================

/// `sub_4517D0` @ 0x004517D0: `sub_4516E0(eax=3, edx=a1, ebx=a2)`.
pub fn r614ej_4517d0(a1: u32, a2: u32, call_4516e0: impl FnOnce(u32, u32, u32) -> i32) -> i32 {
    call_4516e0(3, a1, a2)
}

/// `sub_451800` @ 0x00451800: `sub_4516E0(eax=2, edx=a1, ebx=a2)`.
pub fn r614ej_451800(a1: u32, a2: u32, call_4516e0: impl FnOnce(u32, u32, u32) -> i32) -> i32 {
    call_4516e0(2, a1, a2)
}

/// `sub_451830` @ 0x00451830: `sub_4516E0(eax=4, edx=a1, ebx=a2)`.
pub fn r614ej_451830(a1: u32, a2: u32, call_4516e0: impl FnOnce(u32, u32, u32) -> i32) -> i32 {
    call_4516e0(4, a1, a2)
}

/// `sub_451860` @ 0x00451860: `sub_4516E0(eax=1, edx=a1, ebx=a2)`.
pub fn r614ej_451860(a1: u32, a2: u32, call_4516e0: impl FnOnce(u32, u32, u32) -> i32) -> i32 {
    call_4516e0(1, a1, a2)
}

/// `sub_47D8E0` @ 0x0047D8E0: clear two globals, return 3.
pub fn r614ej_47d8e0(g_7c4d40: &mut u32, g_7c4bf4: &mut u32) -> i32 {
    *g_7c4d40 = 0;
    *g_7c4bf4 = 0;
    3
}

/// `sub_5508F0` @ 0x005508F0: null `a1` selects the 0x9ED650 slot; load the
/// object through the slot, call vtable slot 0x44 with `(obj, &mut v3)` where
/// `v3 = [0, ?, a2]`, then return `v3[0]`.
pub fn r614ej_5508f0(
    a1: u32,
    a2: u32,
    load_object: impl FnOnce(u32) -> u32,
    dispatch: impl FnOnce(u32, &mut [u32; 3]),
) -> u32 {
    let slot = if a1 == 0 { R614EJ_5508F0_FALLBACK } else { a1 };
    let obj = load_object(slot);
    let mut v3 = [0u32; 3];
    v3[2] = a2;
    dispatch(obj, &mut v3);
    v3[0]
}

/// `sub_551C60` @ 0x00551C60: copy `count` words from `src` to `dst`; zero
/// words still advance both pointers but skip the store.  Returns the end
/// index (`a1 + 2*count` in the dumped pointer form).  The do-while body
/// assumes `count >= 1`.
pub fn r614ej_551c60(src: &[u16], dst: &mut [u16], count: u32) -> usize {
    let n = count as usize;
    assert!(n >= 1, "do-while body assumes a non-zero count");
    assert!(src.len() >= n && dst.len() >= n);
    for i in 0..n {
        if src[i] != 0 {
            dst[i] = src[i];
        }
    }
    n
}

/// `sub_568DAE` @ 0x00568DAE: map `count` source bytes through the 256-entry
/// dword palette at `[0x5C6D88]` and store one dword per byte.
pub fn r614ej_568dae(src: &[u8], dst: &mut [u32], palette: &[u32; 256], count: u32) -> usize {
    let n = count as usize;
    assert!(n >= 1, "do-while body assumes a non-zero count");
    assert!(src.len() >= n && dst.len() >= n);
    for i in 0..n {
        dst[i] = palette[src[i] as usize];
    }
    n
}

/// `sub_576AA0` @ 0x00576AA0: call `[[[a1+0x14]+4]+0xC](a2, a3)` returning a
/// 64-bit value in EDX:EAX; true when `eax >= [edx+8] + 4` (unsigned).
pub fn r614ej_576aa0(
    a1: u32,
    a2: u32,
    a3: u32,
    dispatch: impl FnOnce(u32, u32, u32) -> u64,
    size_at_plus_8: impl FnOnce(u32) -> u32,
) -> bool {
    let v3 = dispatch(a1, a2, a3);
    let lo = v3 as u32;
    let hi = (v3 >> 32) as u32;
    lo >= size_at_plus_8(hi).wrapping_add(R614EJ_576AA0_HEADER_ADD)
}

/// `sub_46FB70` @ 0x0046FB70: `sub_46FBA0(dword_5B2C4C)`; return a1.
pub fn r614ej_46fb70(a1: u32, g_5b2c4c: u32, call_46fba0: impl FnOnce(u32)) -> u32 {
    call_46fba0(g_5b2c4c);
    a1
}

/// `sub_46FBF0` @ 0x0046FBF0: `sub_46FC20(dword_5B2C84)`; return a1.
pub fn r614ej_46fbf0(a1: u32, g_5b2c84: u32, call_46fc20: impl FnOnce(u32)) -> u32 {
    call_46fc20(g_5b2c84);
    a1
}

/// `sub_46FC70` @ 0x0046FC70: `sub_46FCA0(dword_5B2CBC)`; return a1.
pub fn r614ej_46fc70(a1: u32, g_5b2cbc: u32, call_46fca0: impl FnOnce(u32)) -> u32 {
    call_46fca0(g_5b2cbc);
    a1
}

/// `sub_496230` @ 0x00496230: `sub_519890()`; return 2.
pub fn r614ej_496230(call_519890: impl FnOnce()) -> i32 {
    call_519890();
    2
}

/// `sub_4BCBB0` @ 0x004BCBB0: `sub_4B8FC0(a1)`; then `sub_4B8DE0(a1, ecx)`.
/// The second argument is the ECX left by the first call (Hex-Rays `v1 // ecx`),
/// modelled as the first closure's return value.
pub fn r614ej_4bcbb0(
    a1: u32,
    call_4b8fc0: impl FnOnce(u32) -> u32,
    call_4b8de0: impl FnOnce(u32, u32) -> i32,
) -> i32 {
    let ecx_after_first = call_4b8fc0(a1);
    call_4b8de0(a1, ecx_after_first)
}

/// `sub_55AA40` @ 0x0055AA40: zero five globals in store order.
pub fn r614ej_55aa40(
    g_5c685c: &mut u32,
    g_5c6864: &mut u32,
    g_5c6868: &mut u32,
    g_5c686c: &mut u32,
    g_5c6860: &mut u32,
) {
    *g_5c685c = 0;
    *g_5c6864 = 0;
    *g_5c6868 = 0;
    *g_5c686c = 0;
    *g_5c6860 = 0;
}

/// Shared 35-byte body of `sub_579F24` / `sub_57A0F4`: pack
/// `((a3 & 0xFF) << 24) | ((a2 & 0xFF) << 8)` into both dwords at `dst`, then
/// return the saved incoming EAX (`pop eax` restores the entry value).
pub fn r614ej_pack_pair(dst: &mut [u32; 2], a2: u16, a3: u32, eax_in: u32) -> u32 {
    let v = ((a3 & 0xFF) << 24) | (((a2 as u32) & 0xFF) << 8);
    dst[0] = v;
    dst[1] = v;
    eax_in
}

/// `sub_579F24` @ 0x00579F24 (shared body with 0x0057A0F4).
pub fn r614ej_579f24(dst: &mut [u32; 2], a2: u16, a3: u32, eax_in: u32) -> u32 {
    r614ej_pack_pair(dst, a2, a3, eax_in)
}

/// `sub_57A0F4` @ 0x0057A0F4 (same 35-byte body as 0x00579F24).
pub fn r614ej_57a0f4(dst: &mut [u32; 2], a2: u16, a3: u32, eax_in: u32) -> u32 {
    r614ej_pack_pair(dst, a2, a3, eax_in)
}

/// `sub_451990` @ 0x00451990: `v3 = a1; return sub_451030(&v3, 0, v2[10])`.
pub fn r614ej_451990(
    a1: u32,
    call_451030: impl FnOnce(&mut u32, u32, &mut [u32; 10]) -> i32,
) -> i32 {
    let mut v3 = a1;
    let mut v2 = [0u32; 10];
    call_451030(&mut v3, R614EJ_451990_A2, &mut v2)
}

/// `sub_4A2110` @ 0x004A2110: `++dword_5B874C`; return 9.
pub fn r614ej_4a2110(counter: &mut u32) -> i32 {
    *counter = counter.wrapping_add(1);
    9
}

/// `sub_5458F0` @ 0x005458F0: `result = sub_545470(table[g_5C3998 & 0xF], 0, 0)`;
/// return `result != 0 ? [result+4] : result`.
pub fn r614ej_5458f0(
    g_5c3998: u32,
    table_9e6c4c: &[u32; 16],
    call_545470: impl FnOnce(u32, u32, u32) -> u32,
    load_plus_4: impl FnOnce(u32) -> u32,
) -> u32 {
    let entry = table_9e6c4c[(g_5c3998 & R614EJ_5458F0_MASK) as usize];
    let result = call_545470(entry, 0, 0);
    if result != 0 {
        load_plus_4(result)
    } else {
        result
    }
}

/// `sub_55C9B0` @ 0x0055C9B0: copy three globals to the 0x5C3910..18 slots and
/// return the third source value.
pub fn r614ej_55c9b0(src: [u32; 3], dst: &mut [u32; 3]) -> u32 {
    dst[0] = src[0];
    dst[1] = src[1];
    dst[2] = src[2];
    src[2]
}

/// Shared 36-byte body of the four callback-installer functions.  `fields[0]`
/// is the dword at `a1+off0`, `fields[1]` the dword at `a1+off1`; the first
/// callback pointer is stored through `a2` and the second through `a3`.  The
/// incoming EAX is returned (`push eax` / `pop eax`).
pub fn r614ej_install_pair(
    fields: &mut [u32; 2],
    a2_addr: u32,
    a2: &mut u32,
    a3_addr: u32,
    a3: &mut u32,
    callback0: u32,
    callback1: u32,
    eax_in: u32,
) -> u32 {
    fields[0] = a2_addr;
    *a2 = callback0;
    fields[1] = a3_addr;
    *a3 = callback1;
    eax_in
}

/// `sub_579E00` @ 0x00579E00: fields +0x10/+0x14; callbacks 0x579E5D/0x579E24.
pub fn r614ej_579e00(
    fields: &mut [u32; 2],
    a2_addr: u32,
    a2: &mut u32,
    a3_addr: u32,
    a3: &mut u32,
    eax_in: u32,
) -> u32 {
    r614ej_install_pair(
        fields,
        a2_addr,
        a2,
        a3_addr,
        a3,
        R614EJ_579E00_CALLBACKS[0],
        R614EJ_579E00_CALLBACKS[1],
        eax_in,
    )
}

/// `sub_579F00` @ 0x00579F00: fields +8/+0xC; callbacks 0x579F47/0x579F24.
pub fn r614ej_579f00(
    fields: &mut [u32; 2],
    a2_addr: u32,
    a2: &mut u32,
    a3_addr: u32,
    a3: &mut u32,
    eax_in: u32,
) -> u32 {
    r614ej_install_pair(
        fields,
        a2_addr,
        a2,
        a3_addr,
        a3,
        R614EJ_579F00_CALLBACKS[0],
        R614EJ_579F00_CALLBACKS[1],
        eax_in,
    )
}

/// `sub_579FD0` @ 0x00579FD0: fields +0x10/+0x14; callbacks 0x57A02D/0x579FF4.
pub fn r614ej_579fd0(
    fields: &mut [u32; 2],
    a2_addr: u32,
    a2: &mut u32,
    a3_addr: u32,
    a3: &mut u32,
    eax_in: u32,
) -> u32 {
    r614ej_install_pair(
        fields,
        a2_addr,
        a2,
        a3_addr,
        a3,
        R614EJ_579FD0_CALLBACKS[0],
        R614EJ_579FD0_CALLBACKS[1],
        eax_in,
    )
}

/// `sub_57A0D0` @ 0x0057A0D0: fields +8/+0xC; callbacks 0x57A117/0x57A0F4.
pub fn r614ej_57a0d0(
    fields: &mut [u32; 2],
    a2_addr: u32,
    a2: &mut u32,
    a3_addr: u32,
    a3: &mut u32,
    eax_in: u32,
) -> u32 {
    r614ej_install_pair(
        fields,
        a2_addr,
        a2,
        a3_addr,
        a3,
        R614EJ_57A0D0_CALLBACKS[0],
        R614EJ_57A0D0_CALLBACKS[1],
        eax_in,
    )
}

/// `sub_4441F0` @ 0x004441F0: `dword_661A08 = 0`; return 0.
pub fn r614ej_4441f0(g_661a08: &mut u32) -> i32 {
    *g_661a08 = 0;
    0
}

/// `sub_463650` @ 0x00463650: `sub_526630(); sub_526660(); return 0`.
pub fn r614ej_463650(call_526630: impl FnOnce(), call_526660: impl FnOnce()) -> i32 {
    call_526630();
    call_526660();
    0
}

/// `sub_4641D0` @ 0x004641D0: `dword[a1+0x2C] = 0x5B2490`; return 0.
pub fn r614ej_4641d0(field_2c: &mut u32) -> i32 {
    *field_2c = R614EJ_4641D0_VALUE;
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r614ej_dump_code_table_matches_dump_shapes() {
        assert_eq!(R614EJ_EAS.len(), 28);
        assert_eq!(R614EJ_SIZES.len(), 28);
        assert_eq!(R614EJ_CODE_SHA256.len(), 28);
        assert_eq!(R614EJ_CODE_FNV64.len(), 28);
        assert_eq!(R614EJ_CODE.len(), 28);
        assert_eq!(R614EJ_DIRECT_CALLS.len(), 28);
        assert_eq!(R614EJ_EAS[0], 0x0045_17D0);
        assert_eq!(R614EJ_EAS[4], 0x0047_D8E0);
        assert_eq!(R614EJ_EAS[27], 0x0046_41D0);
        assert_eq!(R614EJ_SIZES[0], 34);
        assert_eq!(R614EJ_SIZES[8], 34);
        assert_eq!(R614EJ_SIZES[9], 35);
        assert_eq!(R614EJ_SIZES[17], 36);
        assert_eq!(R614EJ_SIZES[25], 37);
        assert_eq!(R614EJ_SIZES[27], 37);
        let mut calls = 0usize;
        for i in 0..28 {
            assert_eq!(
                R614EJ_CODE[i].len(),
                R614EJ_SIZES[i] as usize,
                "EA {:#x}",
                R614EJ_EAS[i]
            );
            for &(off, target) in R614EJ_DIRECT_CALLS[i] {
                assert_eq!(
                    r614ej_call_target(R614EJ_CODE[i], R614EJ_EAS[i], off as usize),
                    Some(target),
                    "EA {:#x} call at +{}",
                    R614EJ_EAS[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 14);
        // 0x579F24 and 0x57A0F4 share the exact same 35-byte body.
        assert_eq!(R614EJ_CODE[15], R614EJ_CODE[16]);
        assert_eq!(R614EJ_CODE_SHA256[15], R614EJ_CODE_SHA256[16]);
        assert_eq!(R614EJ_CODE_FNV64[15], R614EJ_CODE_FNV64[16]);
        assert_eq!(
            R614EJ_CODE_SHA256[0],
            "aedc6c7ee16d3b3e7c0f38d161701dbf637384715cb58bab08d1271ba98de43f"
        );
        assert_eq!(R614EJ_CODE_FNV64[0], 0x7E39_697C_580D_541C);
        assert_eq!(
            R614EJ_CODE_SHA256[27],
            "2eb294bb5ef53c352545dd1e6aee2dd1b2c5252e9961fecd8ec125ad3e9049ec"
        );
        assert_eq!(R614EJ_CODE_FNV64[27], 0xE326_05F5_B113_00CB);

        // Wrapper immediates at +0x13: 3, 2, 4, 1.
        assert_eq!(&R614EJ_CODE[0][0x13..0x18], &[0xB8, 3, 0, 0, 0]);
        assert_eq!(&R614EJ_CODE[1][0x13..0x18], &[0xB8, 2, 0, 0, 0]);
        assert_eq!(&R614EJ_CODE[2][0x13..0x18], &[0xB8, 4, 0, 0, 0]);
        assert_eq!(&R614EJ_CODE[3][0x13..0x18], &[0xB8, 1, 0, 0, 0]);
        for i in 0..4 {
            assert_eq!(
                r614ej_call_target(R614EJ_CODE[i], R614EJ_EAS[i], 24),
                Some(R614EJ_4516E0_TARGET)
            );
        }
        assert_eq!(
            &R614EJ_CODE[4][0x0C..0x12],
            &[0x89, 0x15, 0x40, 0x4D, 0x7C, 0x00]
        );
        assert_eq!(
            &R614EJ_CODE[4][0x12..0x18],
            &[0x89, 0x15, 0xF4, 0x4B, 0x7C, 0x00]
        );
        assert_eq!(&R614EJ_CODE[4][0x18..0x1D], &[0xB8, 3, 0, 0, 0]);
        assert_eq!(&R614EJ_CODE[5][9..14], &[0xB8, 0x50, 0xD6, 0x9E, 0x00]);
        assert_eq!(&R614EJ_CODE[5][0x16..0x19], &[0xFF, 0x51, 0x44]);
        assert_eq!(&R614EJ_CODE[6][1..4], &[0x66, 0x8B, 0x08]);
        assert_eq!(&R614EJ_CODE[6][0x14..0x17], &[0x66, 0x89, 0x0A]);
        assert_eq!(&R614EJ_CODE[7][3..9], &[0x8B, 0x3D, 0x88, 0x6D, 0x5C, 0x00]);
        assert_eq!(
            &R614EJ_CODE[7][0x16..0x1C],
            &[0x8B, 0x34, 0x8F, 0x89, 0x72, 0xFC]
        );
        assert_eq!(&R614EJ_CODE[8][2..5], &[0x8B, 0x50, 0x14]);
        assert_eq!(&R614EJ_CODE[8][8..11], &[0xFF, 0x51, 0x0C]);
        assert_eq!(&R614EJ_CODE[8][0x15..0x1A], &[0xB8, 1, 0, 0, 0]);
        assert_eq!(&R614EJ_CODE[8][0x1D..0x1F], &[0x31, 0xC0]);
        assert_eq!(&R614EJ_CODE[9][9..14], &[0xA1, 0x4C, 0x2C, 0x5B, 0x00]);
        assert_eq!(&R614EJ_CODE[10][9..14], &[0xA1, 0x84, 0x2C, 0x5B, 0x00]);
        assert_eq!(&R614EJ_CODE[11][9..14], &[0xA1, 0xBC, 0x2C, 0x5B, 0x00]);
        assert_eq!(&R614EJ_CODE[12][0x1A..0x1F], &[0xB8, 2, 0, 0, 0]);
        assert_eq!(&R614EJ_CODE[13][18..19], &[0xE8]);
        assert_eq!(&R614EJ_CODE[13][26..27], &[0xE8]);
        for (i, addr) in R614EJ_55AA40_GLOBALS.iter().enumerate() {
            assert!(
                R614EJ_CODE[14]
                    .windows(4)
                    .any(|w| w == &addr.to_le_bytes()[..]),
                "global {i} {addr:#x} not encoded"
            );
        }
        for code in [R614EJ_CODE[15], R614EJ_CODE[16]] {
            assert_eq!(&code[0x0C..0x0F], &[0xC1, 0xE0, 0x18]);
            assert_eq!(&code[0x12..0x15], &[0x66, 0x8B, 0xC3]);
            assert_eq!(&code[0x15..0x19], &[0x66, 0xC1, 0xE0, 0x08]);
            assert_eq!(&code[0x19..0x1D], &[0x89, 0x06, 0x89, 0x46]);
            assert_eq!(code[0x20], 0x58);
        }
        assert_eq!(&R614EJ_CODE[17][5..8], &[0x83, 0xEC, 0x30]);
        assert_eq!(&R614EJ_CODE[17][0x11..0x13], &[0x31, 0xD2]);
        assert_eq!(
            &R614EJ_CODE[18][9..15],
            &[0xFF, 0x05, 0x4C, 0x87, 0x5B, 0x00]
        );
        assert_eq!(&R614EJ_CODE[18][0x1B..0x20], &[0xB8, 9, 0, 0, 0]);
        assert_eq!(&R614EJ_CODE[19][2..7], &[0xA1, 0x98, 0x39, 0x5C, 0x00]);
        assert_eq!(&R614EJ_CODE[19][7..10], &[0x83, 0xE0, 0x0F]);
        assert_eq!(
            &R614EJ_CODE[19][0x0E..0x15],
            &[0x8B, 0x04, 0x85, 0x4C, 0x6C, 0x9E, 0x00]
        );
        assert_eq!(&R614EJ_CODE[19][0x1E..0x21], &[0x8B, 0x40, 0x04]);
        for (i, addr) in R614EJ_55C9B0_SRC
            .iter()
            .chain(R614EJ_55C9B0_DST.iter())
            .enumerate()
        {
            assert!(
                R614EJ_CODE[20]
                    .windows(4)
                    .any(|w| w == &addr.to_le_bytes()[..]),
                "address {i} {addr:#x} not encoded"
            );
        }
        assert_eq!(&R614EJ_CODE[21][0x0B..0x0E], &[0x89, 0x46, 0x10]);
        assert_eq!(
            &R614EJ_CODE[21][0x0E..0x14],
            &[0xC7, 0x00, 0x5D, 0x9E, 0x57, 0x00]
        );
        assert_eq!(&R614EJ_CODE[21][0x17..0x1A], &[0x89, 0x46, 0x14]);
        assert_eq!(
            &R614EJ_CODE[21][0x1A..0x20],
            &[0xC7, 0x00, 0x24, 0x9E, 0x57, 0x00]
        );
        assert_eq!(&R614EJ_CODE[22][0x0B..0x0E], &[0x89, 0x46, 0x08]);
        assert_eq!(
            &R614EJ_CODE[22][0x0E..0x14],
            &[0xC7, 0x00, 0x47, 0x9F, 0x57, 0x00]
        );
        assert_eq!(&R614EJ_CODE[22][0x17..0x1A], &[0x89, 0x46, 0x0C]);
        assert_eq!(
            &R614EJ_CODE[22][0x1A..0x20],
            &[0xC7, 0x00, 0x24, 0x9F, 0x57, 0x00]
        );
        assert_eq!(&R614EJ_CODE[23][0x0B..0x0E], &[0x89, 0x46, 0x10]);
        assert_eq!(
            &R614EJ_CODE[23][0x0E..0x14],
            &[0xC7, 0x00, 0x2D, 0xA0, 0x57, 0x00]
        );
        assert_eq!(&R614EJ_CODE[23][0x17..0x1A], &[0x89, 0x46, 0x14]);
        assert_eq!(
            &R614EJ_CODE[23][0x1A..0x20],
            &[0xC7, 0x00, 0xF4, 0x9F, 0x57, 0x00]
        );
        assert_eq!(&R614EJ_CODE[24][0x0B..0x0E], &[0x89, 0x46, 0x08]);
        assert_eq!(
            &R614EJ_CODE[24][0x0E..0x14],
            &[0xC7, 0x00, 0x17, 0xA1, 0x57, 0x00]
        );
        assert_eq!(&R614EJ_CODE[24][0x17..0x1A], &[0x89, 0x46, 0x0C]);
        assert_eq!(
            &R614EJ_CODE[24][0x1A..0x20],
            &[0xC7, 0x00, 0xF4, 0xA0, 0x57, 0x00]
        );
        assert_eq!(
            &R614EJ_CODE[25][0x0C..0x12],
            &[0x89, 0x15, 0x08, 0x1A, 0x66, 0x00]
        );
        assert_eq!(&R614EJ_CODE[25][0x1E..0x20], &[0x31, 0xC0]);
        assert_eq!(&R614EJ_CODE[26][0x1F..0x21], &[0x31, 0xC0]);
        assert_eq!(
            &R614EJ_CODE[27][0x0C..0x13],
            &[0xC7, 0x40, 0x2C, 0x90, 0x24, 0x5B, 0x00]
        );
        assert_eq!(&R614EJ_CODE[27][0x1F..0x21], &[0x31, 0xC0]);
    }

    #[test]
    fn r614ej_4517d0_wrappers_pass_mode_and_args() {
        assert_eq!(R614EJ_4516E0_MODES, [3, 2, 4, 1]);
        macro_rules! check {
            ($f:ident, $mode:expr) => {{
                let mut seen = None;
                let r = $f(0x1111, 0x2222, |mode, a1, a2| {
                    seen = Some((mode, a1, a2));
                    0x77
                });
                assert_eq!(seen, Some(($mode, 0x1111, 0x2222)));
                assert_eq!(r, 0x77);
            }};
        }
        check!(r614ej_4517d0, 3);
        check!(r614ej_451800, 2);
        check!(r614ej_451830, 4);
        check!(r614ej_451860, 1);
    }

    #[test]
    fn r614ej_47d8e0_clears_two_globals_and_returns_3() {
        assert_eq!(R614EJ_DWORD_7C4D40, [0u32; 7]);
        assert_eq!(R614EJ_DWORD_7C4BF4, [0u32; 7]);
        assert_eq!(R614EJ_47D8E0_G1, 0x007C_4D40);
        assert_eq!(R614EJ_47D8E0_G2, 0x007C_4BF4);
        let (mut a, mut b) = (0xFFFF_FFFFu32, 0x1234_5678u32);
        assert_eq!(r614ej_47d8e0(&mut a, &mut b), 3);
        assert_eq!((a, b), (0, 0));
    }

    #[test]
    fn r614ej_5508f0_null_uses_fallback_and_returns_v3_first_word() {
        assert_eq!(R614EJ_DWORD_9ED650, [0u32; 7]);
        assert_eq!(R614EJ_5508F0_FALLBACK, 0x009E_D650);
        assert_eq!(R614EJ_5508F0_VTABLE_SLOT, 0x44);
        let mut seen_slot = None;
        let r = r614ej_5508f0(
            0,
            0xABCD,
            |slot| {
                seen_slot = Some(slot);
                0x3333_4444
            },
            |obj, v3| {
                assert_eq!(obj, 0x3333_4444);
                assert_eq!(v3[2], 0xABCD);
                v3[0] = 0x55AA;
            },
        );
        assert_eq!(seen_slot, Some(0x009E_D650));
        assert_eq!(r, 0x55AA);
        let r = r614ej_5508f0(
            0x1000,
            0x77,
            |slot| {
                assert_eq!(slot, 0x1000);
                0x2000
            },
            |obj, v3| {
                assert_eq!(obj, 0x2000);
                assert_eq!(v3[2], 0x77);
                v3[0] = 9;
            },
        );
        assert_eq!(r, 9);
    }

    #[test]
    fn r614ej_551c60_copies_nonzero_words_and_returns_end_index() {
        let src = [0u16, 0x1111, 0, 0x2222, 0x3333];
        let mut dst = [0xAAAAu16; 5];
        assert_eq!(r614ej_551c60(&src, &mut dst, 5), 5);
        assert_eq!(dst, [0xAAAA, 0x1111, 0xAAAA, 0x2222, 0x3333]);
        let mut dst = [0xBBBBu16; 5];
        assert_eq!(r614ej_551c60(&src, &mut dst, 3), 3);
        assert_eq!(&dst[..3], &[0xBBBB, 0x1111, 0xBBBB]);
        let mut dst = [0xCCCCu16; 1];
        assert_eq!(r614ej_551c60(&[0], &mut dst, 1), 1);
        assert_eq!(dst, [0xCCCC]);
        let mut dst = [0u16; 2];
        assert_eq!(r614ej_551c60(&[7, 8], &mut dst, 2), 2);
        assert_eq!(dst, [7, 8]);
    }

    #[test]
    fn r614ej_568dae_maps_bytes_through_palette() {
        assert_eq!(R614EJ_DWORD_5C6D88, [0x00A1_133C; 7]);
        assert_eq!(R614EJ_568DAE_TABLE_PTR, 0x005C_6D88);
        assert_eq!(R614EJ_PALETTE_FIRST16[0], 0);
        assert_eq!(R614EJ_PALETTE_FIRST16[1], 0x1F00_0000);
        assert_eq!(R614EJ_PALETTE_FIRST16[15], 0xFFFF_FFFF);
        assert_eq!(R614EJ_PALETTE_DIALOG_FIRST16[0], 0x00FF_FFFF);
        assert_eq!(R614EJ_PALETTE_DIALOG_FIRST16[14], 0xEEFF_FFFF);
        assert_eq!(R614EJ_PALETTE_DIALOG_FIRST16[15], 0xFFFF_FFFF);
        let mut palette = [0u32; 256];
        palette[..16].copy_from_slice(&R614EJ_PALETTE_FIRST16);
        palette[255] = 0x1234_5678;
        let mut dst = [0xFFFF_FFFFu32; 4];
        assert_eq!(r614ej_568dae(&[0, 1, 15, 255], &mut dst, &palette, 4), 4);
        assert_eq!(dst, [0, 0x1F00_0000, 0xFFFF_FFFF, 0x1234_5678]);
        let mut dst = [0xAAAA_AAAAu32; 2];
        assert_eq!(r614ej_568dae(&[15, 0], &mut dst, &palette, 2), 2);
        assert_eq!(dst, [0xFFFF_FFFF, 0]);
    }

    #[test]
    fn r614ej_576aa0_compares_low_word_with_size_plus_4() {
        assert_eq!(R614EJ_576AA0_OBJ_FIELD, 0x14);
        assert_eq!(R614EJ_576AA0_VTABLE_SLOT, 0x0C);
        assert_eq!(R614EJ_576AA0_SIZE_FIELD, 8);
        assert_eq!(R614EJ_576AA0_HEADER_ADD, 4);
        let mut calls = Vec::new();
        let r = r614ej_576aa0(
            0x1000,
            0x2222,
            0x3333,
            |a1, a2, a3| {
                calls.push((a1, a2, a3));
                (0x2000u64 << 32) | 0x14
            },
            |hi| {
                assert_eq!(hi, 0x2000);
                0x10
            },
        );
        assert!(r);
        assert_eq!(calls, [(0x1000, 0x2222, 0x3333)]);
        assert!(!r614ej_576aa0(
            1,
            2,
            3,
            |_, _, _| (0x2000u64 << 32) | 0x13,
            |_| 0x10
        ));
        assert!(r614ej_576aa0(
            1,
            2,
            3,
            |_, _, _| (0x2000u64 << 32) | 0x14,
            |_| 0x10
        ));
        // `add edx,4` wraps at 32 bits: 0xFFFF_FFFF + 4 = 3.
        assert!(!r614ej_576aa0(
            1,
            2,
            3,
            |_, _, _| (0x2000u64 << 32) | 0x2,
            |_| 0xFFFF_FFFF
        ));
        assert!(r614ej_576aa0(
            1,
            2,
            3,
            |_, _, _| (0x2000u64 << 32) | 0x3,
            |_| 0xFFFF_FFFF
        ));
    }

    #[test]
    fn r614ej_46fb70_family_calls_with_global_then_returns_arg() {
        assert_eq!(R614EJ_DWORD_5B2C4C, [0x006C_9C9C; 7]);
        assert_eq!(R614EJ_DWORD_5B2C84, [0x006C_9ECC; 7]);
        assert_eq!(R614EJ_DWORD_5B2CBC, [0x006C_A0FC; 7]);
        let mut seen = None;
        let r = r614ej_46fb70(0x5555, R614EJ_DWORD_5B2C4C[0], |g| seen = Some(g));
        assert_eq!(seen, Some(0x006C_9C9C));
        assert_eq!(r, 0x5555);
        let mut seen = None;
        let r = r614ej_46fbf0(0x5555, R614EJ_DWORD_5B2C84[0], |g| seen = Some(g));
        assert_eq!(seen, Some(0x006C_9ECC));
        assert_eq!(r, 0x5555);
        let mut seen = None;
        let r = r614ej_46fc70(0x5555, R614EJ_DWORD_5B2CBC[0], |g| seen = Some(g));
        assert_eq!(seen, Some(0x006C_A0FC));
        assert_eq!(r, 0x5555);
    }

    #[test]
    fn r614ej_496230_calls_519890_then_returns_2() {
        assert_eq!(R614EJ_496230_CALL, 0x0051_9890);
        assert_eq!(R614EJ_496230_RETURN, 2);
        let mut called = 0u32;
        let r = r614ej_496230(|| called += 1);
        assert_eq!(called, 1);
        assert_eq!(r, 2);
    }

    #[test]
    fn r614ej_4bcbb0_calls_4b8fc0_then_4b8de0_with_leftover_ecx() {
        assert_eq!(R614EJ_4BCBB0_CALLS, [0x004B_8FC0, 0x004B_8DE0]);
        let first = std::cell::Cell::new(0u32);
        let second = std::cell::Cell::new((0u32, 0u32));
        let r = r614ej_4bcbb0(
            0x7777,
            |a1| {
                first.set(a1);
                0xABCD
            },
            |a1, ecx| {
                second.set((a1, ecx));
                0x99
            },
        );
        assert_eq!(r, 0x99);
        assert_eq!(first.get(), 0x7777);
        assert_eq!(second.get(), (0x7777, 0xABCD));
    }

    #[test]
    fn r614ej_55aa40_clears_five_globals() {
        assert_eq!(R614EJ_DWORD_5C685C, [0x0057_3D50; 7]);
        assert_eq!(R614EJ_DWORD_5C6864, [0x0057_4090; 7]);
        assert_eq!(R614EJ_DWORD_5C6868, [0x0057_4100; 7]);
        assert_eq!(R614EJ_DWORD_5C686C, [0x0057_4140; 7]);
        assert_eq!(R614EJ_DWORD_5C6860, [0x0057_3DE0; 7]);
        let (mut a, mut b, mut c, mut d, mut e) = (1u32, 2u32, 3u32, 4u32, 5u32);
        r614ej_55aa40(&mut a, &mut b, &mut c, &mut d, &mut e);
        assert_eq!([a, b, c, d, e], [0; 5]);
    }

    #[test]
    fn r614ej_579f24_and_57a0f4_pack_color_and_return_eax_in() {
        assert_eq!(R614EJ_579F24_PACK_SHIFTS, [24, 8]);
        let mut d = [0xDEAD_BEEFu32; 2];
        assert_eq!(
            r614ej_579f24(&mut d, 0x1234, 0xAB, 0xCAFE_BABE),
            0xCAFE_BABE
        );
        assert_eq!(d, [0xAB00_3400, 0xAB00_3400]);
        let mut d = [0xDEAD_BEEFu32; 2];
        assert_eq!(
            r614ej_57a0f4(&mut d, 0xFFFF, 0x1FF, 0x1234_5678),
            0x1234_5678
        );
        assert_eq!(d, [0xFF00_FF00, 0xFF00_FF00]);
        let mut d = [0u32; 2];
        assert_eq!(r614ej_57a0f4(&mut d, 0x0100, 0x100, 7), 7);
        assert_eq!(d, [0, 0]);
    }

    #[test]
    fn r614ej_451990_passes_wrapper_and_zero_then_returns_callee() {
        assert_eq!(R614EJ_451990_CALL, 0x0045_1030);
        assert_eq!(R614EJ_451990_A2, 0);
        assert_eq!(R614EJ_451990_WORDS, 10);
        let mut seen = None;
        let r = r614ej_451990(0x1234_5678, |v3, a2, v2| {
            assert_eq!(*v3, 0x1234_5678);
            assert_eq!(a2, 0);
            assert_eq!(v2.len(), 10);
            v2[0] = 0xAA;
            v2[9] = 0xBB;
            seen = Some((v2[0], v2[9]));
            0x42
        });
        assert_eq!(r, 0x42);
        assert_eq!(seen, Some((0xAA, 0xBB)));
    }

    #[test]
    fn r614ej_4a2110_increments_counter_returns_9() {
        assert_eq!(R614EJ_DWORD_5B874C, [1u32; 7]);
        assert_eq!(R614EJ_4A2110_GLOBAL, 0x005B_874C);
        assert_eq!(R614EJ_4A2110_RETURN, 9);
        let mut c = 0xFFFF_FFFFu32;
        assert_eq!(r614ej_4a2110(&mut c), 9);
        assert_eq!(c, 0);
        let mut c = 1u32;
        assert_eq!(r614ej_4a2110(&mut c), 9);
        assert_eq!(c, 2);
    }

    #[test]
    fn r614ej_5458f0_masks_index_and_derefs_plus_4() {
        assert_eq!(R614EJ_DWORD_5C3998, [0u32; 7]);
        assert_eq!(R614EJ_TABLE_9E6C4C[0][0], 0x052E_0040);
        assert_eq!(R614EJ_TABLE_9E6C4C[0][1], 0x052E_0040);
        assert_eq!(&R614EJ_TABLE_9E6C4C[0][2..], &[0u32; 14]);
        assert_eq!(R614EJ_TABLE_9E6C4C[1][0], 0x0295_0040);
        assert_eq!(R614EJ_TABLE_9E6C4C[6][0], 0x028D_0040);
        assert_eq!(R614EJ_5458F0_MASK, 0xF);
        assert_eq!(R614EJ_5458F0_CALL, 0x0054_5470);
        let mut table = [0u32; 16];
        table[5] = 0xCAFE;
        let r = r614ej_5458f0(
            0x25,
            &table,
            |entry, a2, a3| {
                assert_eq!((entry, a2, a3), (0xCAFE, 0, 0));
                0x2000
            },
            |p| {
                assert_eq!(p, 0x2000);
                0x77
            },
        );
        assert_eq!(r, 0x77);
        let r = r614ej_5458f0(
            3,
            &table,
            |entry, a2, a3| {
                assert_eq!((entry, a2, a3), (0, 0, 0));
                0
            },
            |_| panic!("must not load [0+4]"),
        );
        assert_eq!(r, 0);
    }

    #[test]
    fn r614ej_55c9b0_copies_three_globals_returns_third() {
        assert_eq!(R614EJ_DWORD_9EDAD4, [640u32; 7]);
        assert_eq!(R614EJ_DWORD_9EDAD0, [480u32; 7]);
        assert_eq!(R614EJ_DWORD_9EDAEC, [0, 0, 0, 0, 0, 1, 0]);
        assert_eq!(R614EJ_DWORD_5C3910, [0u32; 7]);
        assert_eq!(R614EJ_DWORD_5C3914, [0u32; 7]);
        assert_eq!(R614EJ_DWORD_5C3918, [0u32; 7]);
        assert_eq!(R614EJ_55C9B0_SRC, [0x009E_DAD4, 0x009E_DAD0, 0x009E_DAEC]);
        assert_eq!(R614EJ_55C9B0_DST, [0x005C_3910, 0x005C_3914, 0x005C_3918]);
        let mut dst = [0xFFFF_FFFFu32; 3];
        let r = r614ej_55c9b0([640, 480, 0x99], &mut dst);
        assert_eq!(dst, [640, 480, 0x99]);
        assert_eq!(r, 0x99);
    }

    #[test]
    fn r614ej_579e00_family_installs_two_callbacks() {
        assert_eq!(R614EJ_579E00_FIELDS, [0x10, 0x14]);
        assert_eq!(R614EJ_579E00_CALLBACKS, [0x0057_9E5D, 0x0057_9E24]);
        assert_eq!(R614EJ_579F00_FIELDS, [8, 0x0C]);
        assert_eq!(R614EJ_579F00_CALLBACKS, [0x0057_9F47, 0x0057_9F24]);
        assert_eq!(R614EJ_579FD0_FIELDS, [0x10, 0x14]);
        assert_eq!(R614EJ_579FD0_CALLBACKS, [0x0057_A02D, 0x0057_9FF4]);
        assert_eq!(R614EJ_57A0D0_FIELDS, [8, 0x0C]);
        assert_eq!(R614EJ_57A0D0_CALLBACKS, [0x0057_A117, 0x0057_A0F4]);
        macro_rules! check_install {
            ($f:ident, $cb0:expr, $cb1:expr) => {{
                let mut fields = [0u32; 2];
                let mut a2 = 0u32;
                let mut a3 = 0u32;
                let r = $f(&mut fields, 0x1000, &mut a2, 0x2000, &mut a3, 0xFEED);
                assert_eq!(fields, [0x1000, 0x2000]);
                assert_eq!(a2, $cb0);
                assert_eq!(a3, $cb1);
                assert_eq!(r, 0xFEED);
            }};
        }
        check_install!(r614ej_579e00, 0x0057_9E5D, 0x0057_9E24);
        check_install!(r614ej_579f00, 0x0057_9F47, 0x0057_9F24);
        check_install!(r614ej_579fd0, 0x0057_A02D, 0x0057_9FF4);
        check_install!(r614ej_57a0d0, 0x0057_A117, 0x0057_A0F4);
    }

    #[test]
    fn r614ej_4441f0_clears_661a08_returns_0() {
        assert_eq!(R614EJ_DWORD_661A08, [0u32; 7]);
        assert_eq!(R614EJ_4441F0_GLOBAL, 0x0066_1A08);
        let mut g = 0xDEADu32;
        assert_eq!(r614ej_4441f0(&mut g), 0);
        assert_eq!(g, 0);
    }

    #[test]
    fn r614ej_463650_calls_two_functions_then_returns_0() {
        assert_eq!(R614EJ_463650_CALLS, [0x0052_6630, 0x0052_6660]);
        let log = std::cell::Cell::new(0u8);
        let r = r614ej_463650(
            || log.set(log.get() * 10 + 1),
            || log.set(log.get() * 10 + 2),
        );
        assert_eq!(r, 0);
        assert_eq!(log.get(), 12);
    }

    #[test]
    fn r614ej_4641d0_stores_5b2490_at_2c_and_returns_0() {
        assert_eq!(R614EJ_DWORD_5B2490, [0x0069_828C; 7]);
        assert_eq!(R614EJ_4641D0_FIELD, 0x2C);
        assert_eq!(R614EJ_4641D0_VALUE, 0x005B_2490);
        let mut field = 0u32;
        assert_eq!(r614ej_4641d0(&mut field), 0);
        assert_eq!(field, 0x005B_2490);
    }
}
