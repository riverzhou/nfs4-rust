//! Round 613 Batch EE -- dump-numeric alignment of 28 tiny functions (25 B each).
//!
//! Code bytes, vtable slots and record tables come from the seven sparse read-only
//! dumps (`pairfinal`, `gstatecheck`, `gstatecheck2`, `inputlive`, `inputlive2`,
//! `dialog`, `pause`) through `tools/research/dump_align_kit.py`, which maps VAs
//! via each `*.full.bin.ranges.json` sidecar.  No reference image or perceptual
//! metric is used.
//!
//! Two 25-byte body shapes occur, both with zero direct calls:
//!
//! * 19 rows: `mov eax,[ebp-4]; inc dword [ebp-4]; ret` -- the increment of the
//!   stack local is dead, so the returned EAX equals the incoming a1 unchanged.
//! * 9 rows: `mov dword [eax+0x2C], imm32; xor eax,eax; ret` -- installs a static
//!   record VA at object+0x2C and returns 0.  `record+4` points to a NUL-terminated
//!   ASCII label in all seven dumps; the record's first dword is an object pointer.
//!
//! | EA | size | function | dump-disassembly semantics |
//! |---|---|---|---|
//! | 0x004795E0 | 25 | `sub_4795E0` | EAX = a1 (increment of dead local [ebp-4]); 0 calls |
//! | 0x0047BF80 | 25 | `sub_47BF80` | EAX = a1 (increment of dead local [ebp-4]); 0 calls |
//! | 0x00487030 | 25 | `sub_487030` | dword[a1+0x2C] = 0x005B7654 (record label "FORCE_STICKVOLUME"); EAX = 0; 0 calls |
//! | 0x004879E0 | 25 | `sub_4879E0` | dword[a1+0x2C] = 0x005B781C (record label "CARSHADE"); EAX = 0; 0 calls |
//! | 0x00487B00 | 25 | `sub_487B00` | dword[a1+0x2C] = 0x005B788C (record label "germanonly"); EAX = 0; 0 calls |
//! | 0x0048E290 | 25 | `sub_48E290` | dword[a1+0x2C] = 0x005B7E74 (record label "T00"); EAX = 0; 0 calls |
//! | 0x0048FA00 | 25 | `sub_48FA00` | dword[a1+0x2C] = 0x005B8008 (record label "SET_PLAYERNAME1"); EAX = 0; 0 calls |
//! | 0x0048FE80 | 25 | `sub_48FE80` | dword[a1+0x2C] = 0x005B80B0 (record label "SET_PLAYERNAME1"); EAX = 0; 0 calls |
//! | 0x00494E30 | 25 | `sub_494E30` | EAX = a1 (increment of dead local [ebp-4]); 0 calls |
//! | 0x00494E80 | 25 | `sub_494E80` | EAX = a1 (increment of dead local [ebp-4]); 0 calls |
//! | 0x00497400 | 25 | `sub_497400` | EAX = a1 (increment of dead local [ebp-4]); 0 calls |
//! | 0x00497420 | 25 | `sub_497420` | EAX = a1 (increment of dead local [ebp-4]); 0 calls |
//! | 0x0049D4B0 | 25 | `sub_49D4B0` | dword[a1+0x2C] = 0x005B8328 (record label "MMT00"); EAX = 0; 0 calls |
//! | 0x004A1460 | 25 | `sub_4A1460` | dword[a1+0x2C] = 0x005B866C (record label "B01"); EAX = 0; 0 calls |
//! | 0x004A1F30 | 25 | `sub_4A1F30` | dword[a1+0x2C] = 0x005B876C (record label "R00"); EAX = 0; 0 calls |
//! | 0x004A3080 | 25 | `sub_4A3080` | EAX = a1 (increment of dead local [ebp-4]); 0 calls |
//! | 0x004A61E0 | 25 | `sub_4A61E0` | EAX = a1 (increment of dead local [ebp-4]); 0 calls |
//! | 0x004A6260 | 25 | `sub_4A6260` | EAX = a1 (increment of dead local [ebp-4]); 0 calls |
//! | 0x004A75D0 | 25 | `sub_4A75D0` | EAX = a1 (increment of dead local [ebp-4]); 0 calls |
//! | 0x004A7B00 | 25 | `sub_4A7B00` | EAX = a1 (increment of dead local [ebp-4]); 0 calls |
//! | 0x004A8080 | 25 | `sub_4A8080` | EAX = a1 (increment of dead local [ebp-4]); 0 calls |
//! | 0x004A80A0 | 25 | `sub_4A80A0` | EAX = a1 (increment of dead local [ebp-4]); 0 calls |
//! | 0x004AAC20 | 25 | `sub_4AAC20` | EAX = a1 (increment of dead local [ebp-4]); 0 calls |
//! | 0x004AAC40 | 25 | `sub_4AAC40` | EAX = a1 (increment of dead local [ebp-4]); 0 calls |
//! | 0x004AB260 | 25 | `sub_4AB260` | EAX = a1 (increment of dead local [ebp-4]); 0 calls |
//! | 0x004AB470 | 25 | `sub_4AB470` | EAX = a1 (increment of dead local [ebp-4]); 0 calls |
//! | 0x004AD3C0 | 25 | `sub_4AD3C0` | EAX = a1 (increment of dead local [ebp-4]); 0 calls |
//! | 0x004AE760 | 25 | `sub_4AE760` | EAX = a1 (increment of dead local [ebp-4]); 0 calls |

#![allow(dead_code)]

/// Dump order used by every `R613EE_*` per-dump array.
pub const R613EE_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// Entry EA and body size (all 28 bodies are 25 bytes).
pub const R613EE_EAS: [u32; 28] = [
    0x004795E0, 0x0047BF80, 0x00487030, 0x004879E0, 0x00487B00, 0x0048E290, 0x0048FA00, 0x0048FE80,
    0x00494E30, 0x00494E80, 0x00497400, 0x00497420, 0x0049D4B0, 0x004A1460, 0x004A1F30, 0x004A3080,
    0x004A61E0, 0x004A6260, 0x004A75D0, 0x004A7B00, 0x004A8080, 0x004A80A0, 0x004AAC20, 0x004AAC40,
    0x004AB260, 0x004AB470, 0x004AD3C0, 0x004AE760,
];

pub const R613EE_SIZES: [u16; 28] = [25; 28];

/// SHA-256 and FNV-1a of the 25 dumped code bytes; identical in 7/7 dumps.
pub const R613EE_CODE_SHA256: [&str; 28] = [
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "74c7e2507cb72914d5459641f5cae55ee464536ca601db76b680fdd84676b199",
    "a1565d0705926699ec10e4ce5c81c419be6caf8b0cdecb5fd64ddc7cbd969412",
    "1c5a1bfa9ce4ac0f5b856fd093d85e788231648a90f6f372feeadec197475cb8",
    "710ed94a0113f8e803103a7779a29b699fef4f859cecfc269cd89e177b69ce64",
    "2850d9b2a2d41cf58c2341eb23092e7d3a85f7a16ead2ca2877d2bc6271fd5f0",
    "4c02bb02abc9336a078c2f7c95d8169a8046f54646586c64572122df5e216364",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "caca724272423f1cd51aaf06ecb0836c9f64c34c72efcde561e18c4c23e1f70a",
    "f9e2af04b20c3bf89f3cd502678d2d1aff432ca4f124e0faf339ad1c992ffb49",
    "4ca43dd373001d068e07de433b2921c5bd4668155a30747b7ddcd9b368f86912",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
];

pub const R613EE_CODE_FNV64: [u64; 28] = [
    0xA6088D6EC65EB098,
    0xA6088D6EC65EB098,
    0x84513501667785D3,
    0xFA0D3CD9AE4089F5,
    0xA9E555364C960A85,
    0x0EAE5CF5417532CB,
    0x9803A421A6A61FA9,
    0xF655FA8C6B54A991,
    0xA6088D6EC65EB098,
    0xA6088D6EC65EB098,
    0xA6088D6EC65EB098,
    0xA6088D6EC65EB098,
    0xF4BDD6A2FDDDFE14,
    0x1E1339CD670E6AFB,
    0xF151416327CA9564,
    0xA6088D6EC65EB098,
    0xA6088D6EC65EB098,
    0xA6088D6EC65EB098,
    0xA6088D6EC65EB098,
    0xA6088D6EC65EB098,
    0xA6088D6EC65EB098,
    0xA6088D6EC65EB098,
    0xA6088D6EC65EB098,
    0xA6088D6EC65EB098,
    0xA6088D6EC65EB098,
    0xA6088D6EC65EB098,
    0xA6088D6EC65EB098,
    0xA6088D6EC65EB098,
];

/// The dumped code bytes at each EA (`pairfinal`; identical in all 7 dumps).
pub const R613EE_CODE: [&[u8]; 28] = [
    // 19 x identity_postinc_dead: identical 25-byte body.
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    // 9 x set_field_2c: identical except for the imm32 at +15.
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xC7, 0x40, 0x2C,
        0x54, 0x76, 0x5B, 0x00, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xC7, 0x40, 0x2C,
        0x1C, 0x78, 0x5B, 0x00, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xC7, 0x40, 0x2C,
        0x8C, 0x78, 0x5B, 0x00, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xC7, 0x40, 0x2C,
        0x74, 0x7E, 0x5B, 0x00, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xC7, 0x40, 0x2C,
        0x08, 0x80, 0x5B, 0x00, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xC7, 0x40, 0x2C,
        0xB0, 0x80, 0x5B, 0x00, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xC7, 0x40, 0x2C,
        0x28, 0x83, 0x5B, 0x00, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xC7, 0x40, 0x2C,
        0x6C, 0x86, 0x5B, 0x00, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xC7, 0x40, 0x2C,
        0x6C, 0x87, 0x5B, 0x00, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
];

/// Direct `call rel32` entries: none of the 28 bodies contains a call.
pub const R613EE_CALLS: [&[(u8, u32)]; 28] = [
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
];

/// The two shared body templates.
pub const R613EE_IDENTITY_BYTES: [u8; 25] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B,
    0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
];
pub const R613EE_SETTER_PREFIX: [u8; 15] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xC7, 0x40, 0x2C,
];
pub const R613EE_SETTER_SUFFIX: [u8; 6] = [0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3];

/// Row indices into `R613EE_CODE` for the two shapes (19 + 9 = 28).
pub const R613EE_IDENTITY_ROWS: [u8; 19] = [
    0, 1, 8, 9, 10, 11, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27,
];
pub const R613EE_SETTER_ROWS: [u8; 9] = [2, 3, 4, 5, 6, 7, 12, 13, 14];

/// Per-row installed record VA (0 for the 19 identity rows).
pub const R613EE_ROW_RECORD: [u32; 28] = [
    0x00000000, 0x00000000, 0x005B7654, 0x005B781C, 0x005B788C, 0x005B7E74, 0x005B8008, 0x005B80B0,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x005B8328, 0x005B866C, 0x005B876C, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

/// The nine static records, in `R613EE_SETTER_ROWS` order.
pub const R613EE_RECORD_VAS: [u32; 9] = [
    0x005B7654, 0x005B781C, 0x005B788C, 0x005B7E74, 0x005B8008, 0x005B80B0, 0x005B8328, 0x005B866C,
    0x005B876C,
];
/// ASCII string reached through `dword[record+4]` (same in 7/7 dumps).
pub const R613EE_RECORD_LABELS: [&str; 9] = [
    "FORCE_STICKVOLUME",
    "CARSHADE",
    "germanonly",
    "T00",
    "SET_PLAYERNAME1",
    "SET_PLAYERNAME1",
    "MMT00",
    "B01",
    "R00",
];
/// `dword[record+0]` per dump; only the first record differs (dialog 0x006C9094).
pub const R613EE_RECORD_FIRST_DWORD: [[u32; 7]; 9] = [
    [
        0x00694894, 0x00694894, 0x00694894, 0x00694894, 0x00694894, 0x006C9094, 0x00694894,
    ],
    [
        0x006B3924, 0x006B3924, 0x006B3924, 0x006B3924, 0x006B3924, 0x006B3924, 0x006B3924,
    ],
    [
        0x006D059C, 0x006D059C, 0x006D059C, 0x006D059C, 0x006D059C, 0x006D059C, 0x006D059C,
    ],
    [
        0x006A5374, 0x006A5374, 0x006A5374, 0x006A5374, 0x006A5374, 0x006A5374, 0x006A5374,
    ],
    [
        0x00691414, 0x00691414, 0x00691414, 0x00691414, 0x00691414, 0x00691414, 0x00691414,
    ],
    [
        0x006933CC, 0x006933CC, 0x006933CC, 0x006933CC, 0x006933CC, 0x006933CC, 0x006933CC,
    ],
    [
        0x006BA454, 0x006BA454, 0x006BA454, 0x006BA454, 0x006BA454, 0x006BA454, 0x006BA454,
    ],
    [
        0x0068DC4C, 0x0068DC4C, 0x0068DC4C, 0x0068DC4C, 0x0068DC4C, 0x0068DC4C, 0x0068DC4C,
    ],
    [
        0x006BE2AC, 0x006BE2AC, 0x006BE2AC, 0x006BE2AC, 0x006BE2AC, 0x006BE2AC, 0x006BE2AC,
    ],
];

/// The static .rdata vtable slot that holds each target EA in 7/7 dumps
/// (aligned dword in [0x005B0000, 0x005C0000)); 28 first slots, 29 total.
pub const R613EE_SLOT_VA: [u32; 28] = [
    0x005B547C, 0x005B6098, 0x005B43BC, 0x005B42C0, 0x005B42DC, 0x005B3F24, 0x005B3E44, 0x005B40AC,
    0x005B5768, 0x005B576C, 0x005B63F0, 0x005B63E8, 0x005B3ED0, 0x005B41A8, 0x005B41C4, 0x005B5618,
    0x005B6160, 0x005B6164, 0x005B6010, 0x005B6014, 0x005B6310, 0x005B630C, 0x005B5EE8, 0x005B5EEC,
    0x005B50A0, 0x005B5114, 0x005B5200, 0x005B5288,
];
pub const R613EE_STATIC_SLOT_COUNT: [u8; 28] = [
    1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
];

/// The 19 identity rows (`sub_4795E0`, `sub_47BF80`, `sub_494E30`, `sub_494E80`,
/// `sub_497400`, `sub_497420`, `sub_4A3080`, `sub_4A61E0`, `sub_4A6260`,
/// `sub_4A75D0`, `sub_4A7B00`, `sub_4A8080`, `sub_4A80A0`, `sub_4AAC20`,
/// `sub_4AAC40`, `sub_4AB260`, `sub_4AB470`, `sub_4AD3C0`, `sub_4AE760`).
///
/// The dumped 25-byte body is `push ebp; mov ebp,esp; sub esp,8;
/// mov [ebp-8],eax; mov eax,[ebp-8]; mov [ebp-4],eax; mov eax,[ebp-4];
/// inc dword [ebp-4]; mov esp,ebp; pop ebp; ret`.  The load into EAX happens
/// before the increment of the dead stack local, so the observable result is
/// the incoming `a1` unchanged.
pub fn r613ee_identity(a1: u32) -> u32 {
    let mut local = a1;
    let result = local;
    local = local.wrapping_add(1);
    let _ = local;
    result
}

/// The 9 record rows (`sub_487030`, `sub_4879E0`, `sub_487B00`, `sub_48E290`,
/// `sub_48FA00`, `sub_48FE80`, `sub_49D4B0`, `sub_4A1460`, `sub_4A1F30`).
///
/// The dumped 25-byte body is `mov dword [eax+0x2C], imm32; xor eax,eax; ret`.
/// `record` is the immediate (one of `R613EE_RECORD_VAS`): the caller's object
/// field at +0x2C receives it and EAX becomes 0.
pub fn r613ee_set_field_2c(record: u32, field_2c: &mut u32) -> i32 {
    *field_2c = record;
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const IDENTITY_INPUTS: [u32; 6] = [0, 1, 0x7FFF_FFFF, 0x8000_0000, 0xFFFF_FFFF, 0x1234_5678];

    fn fnv1a64(bytes: &[u8]) -> u64 {
        let mut h: u64 = 0xCBF2_9CE4_8422_2325;
        for &b in bytes {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    #[test]
    fn r613ee_code_bytes_hashes_and_tables_match_dump() {
        assert_eq!(R613EE_EAS.len(), 28);
        assert_eq!(R613EE_CODE.len(), 28);
        assert_eq!(R613EE_CALLS.len(), 28);
        assert_eq!(R613EE_SIZES, [25u16; 28]);
        assert_eq!(R613EE_IDENTITY_ROWS.len(), 19);
        assert_eq!(R613EE_SETTER_ROWS.len(), 9);
        assert_eq!(R613EE_EAS[0], 0x0047_95E0);
        assert_eq!(R613EE_EAS[27], 0x004A_E760);
        assert_eq!(R613EE_SLOT_VA[0], 0x005B_547C);
        assert_eq!(R613EE_SLOT_VA[27], 0x005B_5288);
        assert_eq!(R613EE_STATIC_SLOT_COUNT[2], 2);
        assert_eq!(R613EE_SLOT_VA[2], 0x005B_43BC);
        assert_eq!(
            R613EE_CODE_SHA256[0],
            "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd"
        );
        assert_eq!(R613EE_CODE_FNV64[0], 0xA608_8D6E_C65E_B098);
        assert_eq!(
            R613EE_CODE_SHA256[2],
            "74c7e2507cb72914d5459641f5cae55ee464536ca601db76b680fdd84676b199"
        );
        assert_eq!(R613EE_CODE_FNV64[2], 0x8451_3501_6677_85D3);

        let mut identity_pos = 0usize;
        let mut setter_pos = 0usize;
        let mut total_slots = 0u32;
        let mut fnv_mismatch = Vec::new();
        for i in 0..28 {
            let code = R613EE_CODE[i];
            assert_eq!(
                code.len(),
                R613EE_SIZES[i] as usize,
                "EA {:#x}",
                R613EE_EAS[i]
            );
            assert_eq!(R613EE_SIZES[i], 25);
            assert!(R613EE_CALLS[i].is_empty(), "EA {:#x}", R613EE_EAS[i]);
            assert!(
                !code.contains(&0xE8),
                "EA {:#x} call rel32 opcode",
                R613EE_EAS[i]
            );
            if identity_pos < R613EE_IDENTITY_ROWS.len()
                && R613EE_IDENTITY_ROWS[identity_pos] as usize == i
            {
                assert_eq!(code, &R613EE_IDENTITY_BYTES, "EA {:#x}", R613EE_EAS[i]);
                identity_pos += 1;
            } else {
                assert_eq!(R613EE_SETTER_ROWS[setter_pos] as usize, i);
                setter_pos += 1;
                assert_eq!(&code[..15], &R613EE_SETTER_PREFIX);
                assert_eq!(&code[19..], &R613EE_SETTER_SUFFIX);
                let imm = u32::from_le_bytes([code[15], code[16], code[17], code[18]]);
                assert_eq!(
                    imm,
                    R613EE_RECORD_VAS[setter_pos - 1],
                    "EA {:#x}",
                    R613EE_EAS[i]
                );
                assert_eq!(imm, R613EE_ROW_RECORD[i], "EA {:#x}", R613EE_EAS[i]);
            }
            if fnv1a64(code) != R613EE_CODE_FNV64[i] {
                fnv_mismatch.push(i);
            }
            assert_eq!(R613EE_CODE_SHA256[i].len(), 64);
            assert!(!R613EE_CODE_SHA256[i].is_empty());
            assert_ne!(R613EE_SLOT_VA[i], 0);
            total_slots += R613EE_STATIC_SLOT_COUNT[i] as u32;
        }
        assert_eq!(identity_pos, 19);
        assert_eq!(setter_pos, 9);
        assert_eq!(total_slots, 29);
        assert!(
            fnv_mismatch.is_empty(),
            "FNV-1a mismatches: {fnv_mismatch:?}"
        );
        // The 19 identity bodies are byte-identical in 7/7 dumps.
        for i in 1..19 {
            assert_eq!(
                R613EE_CODE[R613EE_IDENTITY_ROWS[i] as usize],
                &R613EE_IDENTITY_BYTES
            );
            assert_eq!(
                R613EE_CODE_SHA256[R613EE_IDENTITY_ROWS[i] as usize],
                R613EE_CODE_SHA256[0]
            );
            assert_eq!(
                R613EE_CODE_FNV64[R613EE_IDENTITY_ROWS[i] as usize],
                R613EE_CODE_FNV64[0]
            );
        }
    }

    #[test]
    fn r613ee_identity_rows_return_incoming_eax() {
        for &row in &R613EE_IDENTITY_ROWS {
            for &input in &IDENTITY_INPUTS {
                assert_eq!(r613ee_identity(input), input, "row {row} input {input:#x}");
            }
        }
    }

    #[test]
    fn r613ee_setter_rows_write_record_2c_and_return_zero() {
        for (k, &row) in R613EE_SETTER_ROWS.iter().enumerate() {
            let mut field_2c = 0xDEAD_BEEF;
            let ret = r613ee_set_field_2c(R613EE_RECORD_VAS[k], &mut field_2c);
            assert_eq!(ret, 0, "row {row}");
            assert_eq!(field_2c, R613EE_RECORD_VAS[k], "row {row}");
            assert_eq!(R613EE_ROW_RECORD[row as usize], R613EE_RECORD_VAS[k]);
            let code = R613EE_CODE[row as usize];
            let imm = u32::from_le_bytes([code[15], code[16], code[17], code[18]]);
            assert_eq!(imm, R613EE_RECORD_VAS[k], "row {row} imm32@+15");
        }
        assert_eq!(R613EE_ROW_RECORD.len(), 28);
    }

    #[test]
    fn r613ee_records_and_vtable_slots_carry_dump_numbers() {
        assert_eq!(
            R613EE_RECORD_LABELS,
            [
                "FORCE_STICKVOLUME",
                "CARSHADE",
                "germanonly",
                "T00",
                "SET_PLAYERNAME1",
                "SET_PLAYERNAME1",
                "MMT00",
                "B01",
                "R00",
            ]
        );
        assert_eq!(
            R613EE_RECORD_FIRST_DWORD[0],
            [
                0x0069_4894,
                0x0069_4894,
                0x0069_4894,
                0x0069_4894,
                0x0069_4894,
                0x006C_9094,
                0x0069_4894,
            ]
        );
        for (k, row) in R613EE_RECORD_FIRST_DWORD.iter().enumerate().skip(1) {
            assert_ne!(row[0], 0, "record {k}");
            assert!(row.iter().all(|&v| v == row[0]), "record {k}: {row:?}");
        }
        assert_eq!(
            R613EE_RECORD_VAS,
            [
                0x005B_7654,
                0x005B_781C,
                0x005B_788C,
                0x005B_7E74,
                0x005B_8008,
                0x005B_80B0,
                0x005B_8328,
                0x005B_866C,
                0x005B_876C,
            ]
        );
        assert_eq!(
            R613EE_SLOT_VA,
            [
                0x005B_547C,
                0x005B_6098,
                0x005B_43BC,
                0x005B_42C0,
                0x005B_42DC,
                0x005B_3F24,
                0x005B_3E44,
                0x005B_40AC,
                0x005B_5768,
                0x005B_576C,
                0x005B_63F0,
                0x005B_63E8,
                0x005B_3ED0,
                0x005B_41A8,
                0x005B_41C4,
                0x005B_5618,
                0x005B_6160,
                0x005B_6164,
                0x005B_6010,
                0x005B_6014,
                0x005B_6310,
                0x005B_630C,
                0x005B_5EE8,
                0x005B_5EEC,
                0x005B_50A0,
                0x005B_5114,
                0x005B_5200,
                0x005B_5288,
            ]
        );
        let mut counts = [1u8; 28];
        counts[2] = 2;
        assert_eq!(R613EE_STATIC_SLOT_COUNT, counts);
    }
}
