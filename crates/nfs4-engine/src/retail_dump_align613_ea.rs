//! Round 613 Batch EA -- dump-numeric alignment of 28 tiny functions (8..12 B).
//!
//! Code bytes, relative branch targets and observed globals come from the seven
//! sparse read-only dumps (`pairfinal`, `gstatecheck`, `gstatecheck2`,
//! `inputlive`, `inputlive2`, `dialog`, `pause`) via
//! `tools/research/dump_align_kit.py`, which maps VAs through each
//! `*.full.bin.ranges.json` sidecar.  No reference image or perceptual metric is
//! used.  All 28 bodies are byte-identical in 7/7 dumps.  Each function has
//! callers=0 in `docs/data/function_inventory.json` (indirect/dead entries), so
//! every translation is anchored on the dumped bytes, the relative branch
//! targets, and the observed global slots.
//!
//! | EA | size | function | dump-disassembly semantics |
//! |---|---|---|---|
//! | 0x0055AFF0 | 8 | `sub_55AFF0` | xor eax,eax; mov al,byte_9EDAB6; ret -> (u8)byte_9EDAB6 |
//! | 0x0055F300 | 8 | `sub_55F300` | eax=[eax+0x3C]; jmp 0x5761E0 |
//! | 0x0055F510 | 8 | `sub_55F510` | eax=[eax+0x3C]; jmp 0x5761E0 |
//! | 0x0056BE20 | 8 | `sub_56BE20` | shl ebx,2; jmp 0x548660 -> a4 = ebx<<2 |
//! | 0x0054DAB0 | 9 | `sub_54DAB0` | return *a1 - *a2 (u32 wrapping) |
//! | 0x00559740 | 9 | `sub_559740` | *(u32*)(a1+0x44)=a2; return 1 |
//! | 0x00570370 | 9 | `sub_570370` | *(u32*)(a1+0x24)=a2; return 1 |
//! | 0x00545980 | 10 | `sub_545980` | return (u16)*(u16*)(a1-0xE), zero-extended |
//! | 0x00548C44 | 10 | `sub_548C44` | eax=0x5C4556; jmp 0x54D560 (fflush_ of FILE-like stream) |
//! | 0x0054AF73 | 10 | `sub_54AF73` | neg eax; add eax,0x200 -> 512-a1 |
//! | 0x0054AF9A | 10 | `sub_54AF9A` | neg eax; sub eax,0x100 -> -a1-256 |
//! | 0x00554070 | 10 | `sub_554070` | xor ebx,ebx; call 0x553FB0(a1,0) |
//! | 0x00554140 | 10 | `sub_554140` | xor ebx,ebx; call 0x554080(a1,0) |
//! | 0x00557C50 | 10 | `sub_557C50` | byte[a1+0x3C]=0; return 1 |
//! | 0x005701D0 | 10 | `sub_5701D0` | eax+=0xA8; jmp 0x56E170 -> dword[a1+0xA8] |
//! | 0x00551070 | 11 | `sub_551070` | edx=[eax]; push eax; call [edx+0x60] -> vtable slot 96(a1) |
//! | 0x00553950 | 11 | `sub_553950` | dword_5C4468=0 (edx preserved) |
//! | 0x00553C20 | 11 | `sub_553C20` | edx==[eax+4] -> 1; else jmp 0x553C30 (0) |
//! | 0x00555140 | 11 | `sub_555140` | dword_5C451C=eax; return 1 |
//! | 0x0055CEE0 | 11 | `sub_55CEE0` | return edx==[eax+4]; else jmp 0x55CEBB (0) |
//! | 0x0055F2A0 | 11 | `sub_55F2A0` | call 0x55F0E0; return 1 |
//! | 0x0057A300 | 11 | `sub_57A300` | mov edx,[esp+0x10]; mov eax,[esp+0xC]; [edx]=eax; ret |
//! | 0x0057A6A4 | 11 | `sub_57A6A4` | same 11-byte body as sub_57A300 |
//! | 0x0057AA58 | 11 | `sub_57AA58` | same 11-byte body as sub_57A300 |
//! | 0x0057AE30 | 11 | `sub_57AE30` | same 11-byte body as sub_57A300 |
//! | 0x0057BAD4 | 11 | `sub_57BAD4` | same 11-byte body as sub_57A300 |
//! | 0x0057BED0 | 11 | `sub_57BED0` | same 11-byte body as sub_57A300 |
//! | 0x00553A80 | 12 | `sub_553A80` | dword_5C70A8=edx; dword_5C70A4=eax; ret (returns eax) |

#![allow(dead_code)]

pub const R613EA_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// Entry EA of each of the 28 bodies, in ledger order.
pub const R613EA_EAS: [u32; 28] = [
    0x0055AFF0, 0x0055F300, 0x0055F510, 0x0056BE20, 0x0054DAB0, 0x00559740, 0x00570370, 0x00545980,
    0x00548C44, 0x0054AF73, 0x0054AF9A, 0x00554070, 0x00554140, 0x00557C50, 0x005701D0, 0x00551070,
    0x00553950, 0x00553C20, 0x00555140, 0x0055CEE0, 0x0055F2A0, 0x0057A300, 0x0057A6A4, 0x0057AA58,
    0x0057AE30, 0x0057BAD4, 0x0057BED0, 0x00553A80,
];

/// Body size in bytes (8..12).
pub const R613EA_SIZES: [u16; 28] = [
    8, 8, 8, 8, 9, 9, 9, 10, 10, 10, 10, 10, 10, 10, 10, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11,
    11, 11, 12,
];

/// SHA-256 of the dumped code bytes (identical in 7/7 dumps).
pub const R613EA_CODE_SHA256: [&str; 28] = [
    "ba2eb48fd62c53cfc39ae3df80b2533c68cff83bba4817d7ff04b239fe4a34e2",
    "6a1bf285d5eaf4ebeacf1247c4f9fc30d810984af8d2cdbee2d0a1d11173dab5",
    "4b252386da5cb5a78ab539e8e77e843faef141474e8bdaa6bd8f26d706ebdb5c",
    "8d1504881f452945444298d22518eb384cd6948bc38cb370189de47cf739eda2",
    "6da442fdafc7997d63f017f99652b5674ced92117f88c6e544f05e0df0164ebf",
    "8da30f79d9579185c67022e53bb80ea390399ffc586d973abe6f5be62bcfb0ee",
    "ccd88ea1b1143a67a1575e83abd5eaf8abc6b0d0016054702c32d572c4fa9660",
    "eef52620b2fd7c65024530d7579609c796217cf4672e4ab98985a2ccbf2912b9",
    "2a1aa13fc49133984e1a577193875d35d53715f332ca30c22429f830840137f2",
    "16ed5dc6416b74a3be05299166f2da2893846059012222d51f6bc2ec46315b2a",
    "c4a5fa5fd94b40dde0b33a9dc856c15cb2725ab418bfb7b1d77a23cb94d6936f",
    "098dad1a6bb69dc142665c9af60451fdbe0a4ad83251812574ff3872526979a2",
    "098dad1a6bb69dc142665c9af60451fdbe0a4ad83251812574ff3872526979a2",
    "eba3d3154f54eaa77f2313a2c544d5c011be8f9af82f248aebbc64cb473bf7a9",
    "b6d3baedc1d89beda187b7927283f74bf7ba5d07ac55a94a65e201b0e32e4547",
    "fe5ee9a17bebfa78eda843fe523caef7186902555eb710bf1499cd5a9109386e",
    "23660d9893baff83d5a41e93f8389c3e0c068728be0cfb54b122c39dcbec5d5d",
    "bffad3af048464dc1bd888c0e9a32f3421a0690e7b66c6d08b33b1318948d79d",
    "e1c64a1e7556681a28a45979c8f2047af60f812f2002faf0672db553ee3bd672",
    "2e00cec28d4d3ba149fba2a39fdb5ca390cba1bee718198ae621353d7410b2c1",
    "050b286929a592bd13863a9138c12b5a0991d28c0b9d0bddd883864211f9440f",
    "c41a120a07a631abe86061b21f3ca1cbe5930f748990ae0f8d18bfe4fb23c11f",
    "c41a120a07a631abe86061b21f3ca1cbe5930f748990ae0f8d18bfe4fb23c11f",
    "c41a120a07a631abe86061b21f3ca1cbe5930f748990ae0f8d18bfe4fb23c11f",
    "c41a120a07a631abe86061b21f3ca1cbe5930f748990ae0f8d18bfe4fb23c11f",
    "c41a120a07a631abe86061b21f3ca1cbe5930f748990ae0f8d18bfe4fb23c11f",
    "c41a120a07a631abe86061b21f3ca1cbe5930f748990ae0f8d18bfe4fb23c11f",
    "ad0608d908d4485b12dff66dc8825a683af18b69e33eb34c10db8681d7b6962b",
];

/// FNV-1a 64 of the dumped code bytes (identical in 7/7 dumps).
pub const R613EA_CODE_FNV64: [u64; 28] = [
    0x39EB27645EB09873,
    0x7E04BD21F12A7DB2,
    0xE3BFF3A9D2559998,
    0xABDD75E9EE149A04,
    0x6EA0694158B43E63,
    0x7D8C0A10EEE67966,
    0xE3D93B0497997586,
    0x5BB534D045D3F5F2,
    0x9D1F402B0736D7E4,
    0xA3B8B4D82D0A4C80,
    0x03C335E479C0B78F,
    0xFD37D5F63621324F,
    0xFD37D5F63621324F,
    0x00554261AF154E05,
    0x98D637E54DE19756,
    0x3CB3BF915C9765DE,
    0x5FF96A2EE6AAA813,
    0xFCF870BD08D2F780,
    0x838677D74BAFD133,
    0x251F34122B87EBCF,
    0x3C0AACA0295320C2,
    0xA43C58947F245DEF,
    0xA43C58947F245DEF,
    0xA43C58947F245DEF,
    0xA43C58947F245DEF,
    0xA43C58947F245DEF,
    0xA43C58947F245DEF,
    0x221286FF88936125,
];

/// The dumped code bytes at each EA (`pairfinal`; identical in all 7 dumps).
pub const R613EA_CODE: [&[u8]; 28] = [
    // sub_55AFF0
    &[0x31, 0xC0, 0xA0, 0xB6, 0xDA, 0x9E, 0x00, 0xC3],
    // sub_55F300
    &[0x8B, 0x40, 0x3C, 0xE9, 0xD8, 0x6E, 0x01, 0x00],
    // sub_55F510
    &[0x8B, 0x40, 0x3C, 0xE9, 0xC8, 0x6C, 0x01, 0x00],
    // sub_56BE20
    &[0xC1, 0xE3, 0x02, 0xE9, 0x38, 0xC8, 0xFD, 0xFF],
    // sub_54DAB0
    &[0x51, 0x8B, 0x0A, 0x8B, 0x00, 0x29, 0xC8, 0x59, 0xC3],
    // sub_559740
    &[0x89, 0x50, 0x44, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xC3],
    // sub_570370
    &[0x89, 0x50, 0x24, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xC3],
    // sub_545980
    &[0x66, 0x8B, 0x40, 0xF2, 0x25, 0xFF, 0xFF, 0x00, 0x00, 0xC3],
    // sub_548C44
    &[0xB8, 0x56, 0x45, 0x5C, 0x00, 0xE9, 0x12, 0x49, 0x00, 0x00],
    // sub_54AF73
    &[0xF7, 0xD8, 0x05, 0x00, 0x02, 0x00, 0x00, 0x59, 0x5B, 0xC3],
    // sub_54AF9A
    &[0xF7, 0xD8, 0x2D, 0x00, 0x01, 0x00, 0x00, 0x59, 0x5B, 0xC3],
    // sub_554070
    &[0x53, 0x31, 0xDB, 0xE8, 0x38, 0xFF, 0xFF, 0xFF, 0x5B, 0xC3],
    // sub_554140
    &[0x53, 0x31, 0xDB, 0xE8, 0x38, 0xFF, 0xFF, 0xFF, 0x5B, 0xC3],
    // sub_557C50
    &[0xC6, 0x40, 0x3C, 0x00, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xC3],
    // sub_5701D0
    &[0x05, 0xA8, 0x00, 0x00, 0x00, 0xE9, 0x96, 0xDF, 0xFF, 0xFF],
    // sub_551070
    &[
        0x51, 0x52, 0x50, 0x8B, 0x10, 0xFF, 0x52, 0x60, 0x5A, 0x59, 0xC3,
    ],
    // sub_553950
    &[
        0x52, 0x31, 0xD2, 0x89, 0x15, 0x68, 0x44, 0x5C, 0x00, 0x5A, 0xC3,
    ],
    // sub_553C20
    &[
        0x3B, 0x50, 0x04, 0x75, 0x0B, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xC3,
    ],
    // sub_555140
    &[
        0xA3, 0x1C, 0x45, 0x5C, 0x00, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xC3,
    ],
    // sub_55CEE0
    &[
        0x3B, 0x50, 0x04, 0x75, 0xD6, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xC3,
    ],
    // sub_55F2A0
    &[
        0xE8, 0x3B, 0xFE, 0xFF, 0xFF, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xC3,
    ],
    // sub_57A300
    &[
        0x8B, 0x54, 0x24, 0x10, 0x8B, 0x44, 0x24, 0x0C, 0x89, 0x02, 0xC3,
    ],
    // sub_57A6A4
    &[
        0x8B, 0x54, 0x24, 0x10, 0x8B, 0x44, 0x24, 0x0C, 0x89, 0x02, 0xC3,
    ],
    // sub_57AA58
    &[
        0x8B, 0x54, 0x24, 0x10, 0x8B, 0x44, 0x24, 0x0C, 0x89, 0x02, 0xC3,
    ],
    // sub_57AE30
    &[
        0x8B, 0x54, 0x24, 0x10, 0x8B, 0x44, 0x24, 0x0C, 0x89, 0x02, 0xC3,
    ],
    // sub_57BAD4
    &[
        0x8B, 0x54, 0x24, 0x10, 0x8B, 0x44, 0x24, 0x0C, 0x89, 0x02, 0xC3,
    ],
    // sub_57BED0
    &[
        0x8B, 0x54, 0x24, 0x10, 0x8B, 0x44, 0x24, 0x0C, 0x89, 0x02, 0xC3,
    ],
    // sub_553A80
    &[
        0x89, 0x15, 0xA8, 0x70, 0x5C, 0x00, 0xA3, 0xA4, 0x70, 0x5C, 0x00, 0xC3,
    ],
];

/// Direct `call rel32` instructions as `(offset-in-body, target)`.
pub const R613EA_CALLS: [&[(u8, u32)]; 28] = [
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
    &[(3, 0x00553FB0)],
    &[(3, 0x00554080)],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[(0, 0x0055F0E0)],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
];

/// Unconditional tail `jmp rel32` instructions as `(offset-in-body, target)`.
pub const R613EA_TAILS: [&[(u8, u32)]; 28] = [
    &[],
    &[(3, 0x005761E0)],
    &[(3, 0x005761E0)],
    &[(3, 0x00548660)],
    &[],
    &[],
    &[],
    &[],
    &[(5, 0x0054D560)],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[(5, 0x0056E170)],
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

/// Conditional `jcc rel8` targets as `(offset-in-body, target)`.
pub const R613EA_BRANCHES: [&[(u8, u32)]; 28] = [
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
    &[(3, 0x00553C30)],
    &[],
    &[(3, 0x0055CEBB)],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
];

// ---------------------------------------------------------------------------
// Dump-observed globals (7 values in R613EA_DUMPS order).
// ---------------------------------------------------------------------------

/// `byte_9EDAB6` at 0x009EDAB6. 7/7 dumps = [0, 0, 0, 0, 0, 0, 0].
pub const R613EA_BYTE_9EDAB6: [u8; 7] = [0, 0, 0, 0, 0, 0, 0];

/// `dword_5C4468` at 0x005C4468. 7/7 dumps = [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000].
pub const R613EA_DWORD_5C4468: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

/// `dword_5C451C` at 0x005C451C. 7/7 dumps = [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000].
pub const R613EA_DWORD_5C451C: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

/// `dword_5C70A4` at 0x005C70A4. 7/7 dumps = [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000].
pub const R613EA_DWORD_5C70A4: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

/// `dword_5C70A8` at 0x005C70A8. 7/7 dumps = [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000].
pub const R613EA_DWORD_5C70A8: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

/// `dword_5C455E` at 0x005C455E (+8 of the FILE-like object at 0x5C4556). 7/7 dumps = [0x001C1830, 0x001E15D8, 0x001E15D8, 0x001F15C0, 0x001E15C0, 0x001F14F0, 0x001E1500].
pub const R613EA_DWORD_5C455E: [u32; 7] = [
    0x001C1830, 0x001E15D8, 0x001E15D8, 0x001F15C0, 0x001E15C0, 0x001F14F0, 0x001E1500,
];

/// `dword_5C4562` at 0x005C4562 (+12 of the FILE-like object at 0x5C4556). 7/7 dumps = [0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002].
pub const R613EA_DWORD_5C4562: [u32; 7] = [
    0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002,
];

/// `dword_5C4566` at 0x005C4566 (+16 of the FILE-like object at 0x5C4556). 7/7 dumps = [0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001].
pub const R613EA_DWORD_5C4566: [u32; 7] = [
    0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
];

/// 16 bytes at the FILE-like stream object 0x5C4556, one row per dump.
pub const R613EA_STREAM_5C4556_16: [[u8; 16]; 7] = [
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x30, 0x18, 0x1C, 0x00, 0x02, 0x00, 0x00,
        0x00,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xD8, 0x15, 0x1E, 0x00, 0x02, 0x00, 0x00,
        0x00,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xD8, 0x15, 0x1E, 0x00, 0x02, 0x00, 0x00,
        0x00,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xC0, 0x15, 0x1F, 0x00, 0x02, 0x00, 0x00,
        0x00,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xC0, 0x15, 0x1E, 0x00, 0x02, 0x00, 0x00,
        0x00,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xF0, 0x14, 0x1F, 0x00, 0x02, 0x00, 0x00,
        0x00,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x15, 0x1E, 0x00, 0x02, 0x00, 0x00,
        0x00,
    ],
];

/// Dumped bytes of the short callee stub at 0x00553C30 (the else path of sub_553C20).
pub const R613EA_STUB_553C30: [u8; 3] = [0x31, 0xC0, 0xC3];
/// Dumped bytes of the short callee stub at 0x0055CEBB (the else path of sub_55CEE0).
pub const R613EA_STUB_55CEBB: [u8; 3] = [0x31, 0xC0, 0xC3];

// ---------------------------------------------------------------------------
// Relative-branch decoding and FNV-1a helpers (used by the code-byte test).
// ---------------------------------------------------------------------------

/// FNV-1a 64 over the dumped body bytes (matches `R613EA_CODE_FNV64`).
pub fn r613ea_fnv64(bytes: &[u8]) -> u64 {
    let mut h = 0xCBF2_9CE4_8422_2325u64;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

/// Decode a `rel32` at `off + 1..off + 5` relative to the end of the instruction.
pub fn r613ea_rel32(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let bytes = code.get(off + 1..off + 5)?;
    let rel = i32::from_le_bytes(bytes.try_into().ok()?);
    Some(ea.wrapping_add(off as u32 + 5).wrapping_add(rel as u32))
}

/// Decode a `rel8` at `off + 1` relative to the end of the 2-byte instruction.
pub fn r613ea_rel8(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let rel = *code.get(off + 1)? as i8 as i32;
    Some(ea.wrapping_add(off as u32 + 2).wrapping_add(rel as u32))
}

// ---------------------------------------------------------------------------
// sub_55AFF0: xor eax,eax; mov al,[0x9EDAB6]; ret
// ---------------------------------------------------------------------------

/// Returns the zero-extended byte at `byte_9EDAB6` (0 in 7/7 dumps).
pub fn r613ea_55aff0(byte_9edab6: u8) -> u32 {
    byte_9edab6 as u32
}

// ---------------------------------------------------------------------------
// sub_55F300 / sub_55F510: mov eax,[eax+0x3C]; jmp 0x5761E0
// ---------------------------------------------------------------------------

/// Field offset loaded before the tail jump: `[eax + 0x3C]`.
pub const R613EA_55F300_FIELD: u32 = 0x3C;
/// Same field offset in `sub_55F510`.
pub const R613EA_55F510_FIELD: u32 = 0x3C;
/// Shared tail target of `sub_55F300` and `sub_55F510`.
pub const R613EA_5761E0: u32 = 0x0057_61E0;

/// `sub_55F300`: tail-jumps to `sub_5761E0` with `eax = [a1 + 0x3C]`.
pub fn r613ea_55f300(a1: u32, load: impl FnOnce(u32) -> u32, tail: impl FnOnce(u32) -> i32) -> i32 {
    tail(load(a1.wrapping_add(R613EA_55F300_FIELD)))
}

/// `sub_55F510`: identical 8-byte body to `sub_55F300`.
pub fn r613ea_55f510(a1: u32, load: impl FnOnce(u32) -> u32, tail: impl FnOnce(u32) -> i32) -> i32 {
    tail(load(a1.wrapping_add(R613EA_55F510_FIELD)))
}

// ---------------------------------------------------------------------------
// sub_56BE20: shl ebx,2; jmp 0x548660
// ---------------------------------------------------------------------------

/// Tail target of `sub_56BE20`.
pub const R613EA_548660: u32 = 0x0054_8660;

/// `sub_56BE20`: fourth argument becomes `ebx << 2`, then tail-jumps to `sub_548660`.
pub fn r613ea_56be20(
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    tail: impl FnOnce(u32, u32, u32, u32) -> i32,
) -> i32 {
    tail(a1, a2, a3, a4.wrapping_shl(2))
}

// ---------------------------------------------------------------------------
// sub_54DAB0: push ecx; ecx=[edx]; eax=[eax]; sub eax,ecx; pop ecx; ret
// ---------------------------------------------------------------------------

/// `sub_54DAB0`: returns `*a1 - *a2` as a wrapping 32-bit difference.
pub fn r613ea_54dab0(a1: u32, a2: u32) -> u32 {
    a1.wrapping_sub(a2)
}

// ---------------------------------------------------------------------------
// sub_559740 / sub_570370: mov [eax+off],edx; mov eax,1; ret
// ---------------------------------------------------------------------------

/// Store offset in `sub_559740`.
pub const R613EA_559740_FIELD: u32 = 0x44;
/// Store offset in `sub_570370`.
pub const R613EA_570370_FIELD: u32 = 0x24;

/// `sub_559740`: stores `a2` at `a1 + 0x44` and returns 1.
pub fn r613ea_559740(a1: u32, a2: u32, store: impl FnOnce(u32, u32)) -> u32 {
    store(a1.wrapping_add(R613EA_559740_FIELD), a2);
    1
}

/// `sub_570370`: stores `a2` at `a1 + 0x24` and returns 1.
pub fn r613ea_570370(a1: u32, a2: u32, store: impl FnOnce(u32, u32)) -> u32 {
    store(a1.wrapping_add(R613EA_570370_FIELD), a2);
    1
}

// ---------------------------------------------------------------------------
// sub_545980: mov ax,[eax-0xE]; and eax,0xFFFF; ret
// ---------------------------------------------------------------------------

/// `sub_545980`: zero-extended `u16` load from `a1 - 14`.
pub const R613EA_545980_DELTA: u32 = 14;

/// `sub_545980`: loads the `u16` at `a1 - 0xE` and clears the upper 16 bits.
pub fn r613ea_545980(a1: u32, load16: impl FnOnce(u32) -> u16) -> u32 {
    load16(a1.wrapping_sub(R613EA_545980_DELTA)) as u32
}

// ---------------------------------------------------------------------------
// sub_548C44: mov eax,0x5C4556; jmp 0x54D560
// ---------------------------------------------------------------------------

/// FILE-like stream object passed to `fflush_` (also used by `fprintf_` callers).
pub const R613EA_548C44_STREAM: u32 = 0x005C_4556;
/// Tail target (`fflush_`).
pub const R613EA_54D560: u32 = 0x0054_D560;

/// `sub_548C44`: tail-jumps to `fflush_` with `eax = &unk_5C4556`.
pub fn r613ea_548c44(tail: impl FnOnce(u32) -> i32) -> i32 {
    tail(R613EA_548C44_STREAM)
}

// ---------------------------------------------------------------------------
// sub_54AF73: neg eax; add eax,0x200; pop ecx; pop ebx; ret
// ---------------------------------------------------------------------------

/// Constant added after `neg eax` in `sub_54AF73`.
pub const R613EA_54AF73_CONST: u32 = 0x200;

/// `sub_54AF73`: `(-a1) + 0x200` = `512 - a1` (mod 2^32).
pub fn r613ea_54af73(a1: u32) -> u32 {
    R613EA_54AF73_CONST.wrapping_sub(a1)
}

// ---------------------------------------------------------------------------
// sub_54AF9A: neg eax; sub eax,0x100; pop ecx; pop ebx; ret
// ---------------------------------------------------------------------------

/// Constant subtracted after `neg eax` in `sub_54AF9A`.
pub const R613EA_54AF9A_CONST: u32 = 0x100;

/// `sub_54AF9A`: `(-a1) - 0x100` (mod 2^32).
pub fn r613ea_54af9a(a1: u32) -> u32 {
    a1.wrapping_neg().wrapping_sub(R613EA_54AF9A_CONST)
}

// ---------------------------------------------------------------------------
// sub_554070 / sub_554140: push ebx; xor ebx,ebx; call callee; pop ebx; ret
// ---------------------------------------------------------------------------

/// Callee of `sub_554070` (`sub_553FB0`).
pub const R613EA_553FB0: u32 = 0x0055_3FB0;
/// Callee of `sub_554140` (`sub_554080`).
pub const R613EA_554080: u32 = 0x0055_4080;

/// `sub_554070`: clears `ebx` (the second `__usercall` argument) and calls `sub_553FB0(a1, 0)`.
pub fn r613ea_554070(a1: u32, callee: impl FnOnce(u32, u32) -> u32) -> u32 {
    callee(a1, 0)
}

/// `sub_554140`: clears `ebx` and calls `sub_554080(a1, 0)`.
pub fn r613ea_554140(a1: u32, callee: impl FnOnce(u32, u32) -> u32) -> u32 {
    callee(a1, 0)
}

// ---------------------------------------------------------------------------
// sub_557C50: mov byte [eax+0x3C],0; mov eax,1; ret
// ---------------------------------------------------------------------------

/// Byte cleared by `sub_557C50`.
pub const R613EA_557C50_FIELD: u32 = 0x3C;

/// `sub_557C50`: clears the byte at `a1 + 0x3C` and returns 1.
pub fn r613ea_557c50(a1: u32, store: impl FnOnce(u32, u8)) -> u32 {
    store(a1.wrapping_add(R613EA_557C50_FIELD), 0);
    1
}

// ---------------------------------------------------------------------------
// sub_5701D0: add eax,0xA8; jmp 0x56E170
// ---------------------------------------------------------------------------

/// Offset added before the tail jump in `sub_5701D0`.
pub const R613EA_5701D0_DELTA: u32 = 0xA8;
/// Tail target of `sub_5701D0` (`sub_56E170`, returns `*(u32*)a1`).
pub const R613EA_56E170: u32 = 0x0056_E170;

/// `sub_5701D0`: tail-jumps to `sub_56E170` with `eax = a1 + 0xA8`.
pub fn r613ea_5701d0(a1: u32, tail: impl FnOnce(u32) -> u32) -> u32 {
    tail(a1.wrapping_add(R613EA_5701D0_DELTA))
}

// ---------------------------------------------------------------------------
// sub_551070: push ecx; push edx; push eax; edx=[eax]; call [edx+0x60]; pop edx; pop ecx; ret
// ---------------------------------------------------------------------------

/// Virtual-method slot offset called by `sub_551070` (96).
pub const R613EA_551070_SLOT: u32 = 0x60;

/// `sub_551070`: pushes `a1` as the stack argument, loads `vtable = [a1]`, and
/// calls the virtual slot at `vtable + 0x60`.
pub fn r613ea_551070(
    a1: u32,
    load_vtable: impl FnOnce(u32) -> u32,
    call_slot: impl FnOnce(u32, u32, u32) -> i32,
) -> i32 {
    let vtable = load_vtable(a1);
    call_slot(vtable, R613EA_551070_SLOT, a1)
}

// ---------------------------------------------------------------------------
// sub_553950: push edx; xor edx,edx; mov [0x5C4468],edx; pop edx; ret
// ---------------------------------------------------------------------------

/// Global slot zeroed by `sub_553950`.
pub const R613EA_553950_SLOT: u32 = 0x005C_4468;

/// `sub_553950`: writes 0 to `dword_5C4468` (edx is saved/restored).
pub fn r613ea_553950(slot: &mut u32) {
    *slot = 0;
}

// ---------------------------------------------------------------------------
// sub_553C20: cmp edx,[eax+4]; jne 0x553C30; mov eax,1; ret
// ---------------------------------------------------------------------------

/// Else-path target of `sub_553C20` (dump bytes `31 C0 C3` -> return 0).
pub const R613EA_553C20_ELSE: u32 = 0x0055_3C30;

/// `sub_553C20`: returns 1 when `a2 == [a1 + 4]`, otherwise tail-jumps to the
/// `return 0` stub at `0x553C30`.
pub fn r613ea_553c20(
    a1: u32,
    a2: u32,
    load: impl FnOnce(u32) -> u32,
    else_branch: impl FnOnce() -> i32,
) -> i32 {
    if a2 == load(a1.wrapping_add(4)) {
        1
    } else {
        else_branch()
    }
}

// ---------------------------------------------------------------------------
// sub_555140: mov [0x5C451C],eax; mov eax,1; ret
// ---------------------------------------------------------------------------

/// Global slot written by `sub_555140`.
pub const R613EA_555140_SLOT: u32 = 0x005C_451C;

/// `sub_555140`: stores `a1` in `dword_5C451C` and returns 1.
pub fn r613ea_555140(a1: u32, slot: &mut u32) -> u32 {
    *slot = a1;
    1
}

// ---------------------------------------------------------------------------
// sub_55CEE0: cmp edx,[eax+4]; jne 0x55CEBB; mov eax,1; ret
// ---------------------------------------------------------------------------

/// Else-path target of `sub_55CEE0` (dump bytes `31 C0 C3` -> return 0).
pub const R613EA_55CEE0_ELSE: u32 = 0x0055_CEBB;

/// `sub_55CEE0`: returns `a2 == [a1 + 4]` as 0/1; the unequal path jumps to the
/// `xor eax,eax; ret` stub at `0x55CEBB`.
pub fn r613ea_55cee0(a1: u32, a2: u32, load: impl FnOnce(u32) -> u32) -> u32 {
    if a2 == load(a1.wrapping_add(4)) {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// sub_55F2A0: call 0x55F0E0; mov eax,1; ret
// ---------------------------------------------------------------------------

/// Callee of `sub_55F2A0`.
pub const R613EA_55F0E0: u32 = 0x0055_F0E0;

/// `sub_55F2A0`: calls `sub_55F0E0()` (result ignored) and returns 1.
pub fn r613ea_55f2a0(call: impl FnOnce()) -> u32 {
    call();
    1
}

// ---------------------------------------------------------------------------
// sub_57A300 / 57A6A4 / 57AA58 / 57AE30 / 57BAD4 / 57BED0:
//   mov edx,[esp+0x10]; mov eax,[esp+0xc]; mov [edx],eax; ret
// ---------------------------------------------------------------------------

/// Shared body of the six 11-byte `__cdecl` functions: `*a4 = a3; return a3`.
pub fn r613ea_store_ret_arg3(a3: u32, a4: &mut u32) -> u32 {
    *a4 = a3;
    a3
}

/// `sub_57A300`.
pub fn r613ea_57a300(a3: u32, a4: &mut u32) -> u32 {
    r613ea_store_ret_arg3(a3, a4)
}
/// `sub_57A6A4`.
pub fn r613ea_57a6a4(a3: u32, a4: &mut u32) -> u32 {
    r613ea_store_ret_arg3(a3, a4)
}
/// `sub_57AA58`.
pub fn r613ea_57aa58(a3: u32, a4: &mut u32) -> u32 {
    r613ea_store_ret_arg3(a3, a4)
}
/// `sub_57AE30`.
pub fn r613ea_57ae30(a3: u32, a4: &mut u32) -> u32 {
    r613ea_store_ret_arg3(a3, a4)
}
/// `sub_57BAD4`.
pub fn r613ea_57bad4(a3: u32, a4: &mut u32) -> u32 {
    r613ea_store_ret_arg3(a3, a4)
}
/// `sub_57BED0`.
pub fn r613ea_57bed0(a3: u32, a4: &mut u32) -> u32 {
    r613ea_store_ret_arg3(a3, a4)
}

// ---------------------------------------------------------------------------
// sub_553A80: mov [0x5C70A8],edx; mov [0x5C70A4],eax; ret
// ---------------------------------------------------------------------------

/// Global slot written with `edx` (`a2`) by `sub_553A80`.
pub const R613EA_553A80_SLOT_A8: u32 = 0x005C_70A8;
/// Global slot written with `eax` (`a1`, also the return value) by `sub_553A80`.
pub const R613EA_553A80_SLOT_A4: u32 = 0x005C_70A4;

/// `sub_553A80`: `dword_5C70A8 = a2; dword_5C70A4 = a1; return a1`.
pub fn r613ea_553a80(a1: u32, a2: u32, slot_a8: &mut u32, slot_a4: &mut u32) -> u32 {
    *slot_a8 = a2;
    *slot_a4 = a1;
    a1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r613ea_55aff0_returns_zero_extended_byte_9edab6() {
        assert_eq!(R613EA_BYTE_9EDAB6, [0; 7]);
        for &b in &R613EA_BYTE_9EDAB6 {
            assert_eq!(r613ea_55aff0(b), 0);
        }
        assert_eq!(r613ea_55aff0(0xAB), 0x0000_00AB);
        assert_eq!(r613ea_55aff0(0xFF), 0x0000_00FF);
        assert_eq!(R613EA_EAS[0], 0x0055_AFF0);
        assert_eq!(R613EA_SIZES[0], 8);
        assert_eq!(
            R613EA_CODE[0],
            &[0x31, 0xC0, 0xA0, 0xB6, 0xDA, 0x9E, 0x00, 0xC3]
        );
    }

    #[test]
    fn r613ea_55f300_tail_jumps_to_5761e0_with_field_3c() {
        assert_eq!(R613EA_EAS[1], 0x0055_F300);
        assert_eq!(R613EA_SIZES[1], 8);
        assert_eq!(R613EA_TAILS[1], &[(3, 0x0057_61E0)]);
        assert_eq!(R613EA_55F300_FIELD, 0x3C);
        assert_eq!(R613EA_5761E0, 0x0057_61E0);
        assert_eq!(
            R613EA_CODE[1],
            &[0x8B, 0x40, 0x3C, 0xE9, 0xD8, 0x6E, 0x01, 0x00]
        );
        let mut load_arg = 0u32;
        let mut tail_arg = 0u32;
        let ret = r613ea_55f300(
            0x2000,
            |p| {
                load_arg = p;
                0x55AA_1234
            },
            |v| {
                tail_arg = v;
                7
            },
        );
        assert_eq!((load_arg, tail_arg), (0x203C, 0x55AA_1234));
        assert_eq!(ret, 7);
    }

    #[test]
    fn r613ea_55f510_tail_jumps_to_5761e0_with_field_3c() {
        assert_eq!(R613EA_EAS[2], 0x0055_F510);
        assert_eq!(R613EA_SIZES[2], 8);
        assert_eq!(R613EA_TAILS[2], &[(3, 0x0057_61E0)]);
        assert_eq!(R613EA_55F510_FIELD, 0x3C);
        assert_eq!(
            R613EA_CODE[2],
            &[0x8B, 0x40, 0x3C, 0xE9, 0xC8, 0x6C, 0x01, 0x00]
        );
        // Same 8-byte shape as sub_55F300 except for the rel32 displacement.
        assert_eq!(&R613EA_CODE[2][..4], &R613EA_CODE[1][..4]);
        let mut load_arg = 0u32;
        let mut tail_arg = 0u32;
        let ret = r613ea_55f510(
            0x3000,
            |p| {
                load_arg = p;
                0x0102_0304
            },
            |v| {
                tail_arg = v;
                -3
            },
        );
        assert_eq!((load_arg, tail_arg), (0x303C, 0x0102_0304));
        assert_eq!(ret, -3);
    }

    #[test]
    fn r613ea_56be20_shifts_ebx_by_2_then_tail_jumps_to_548660() {
        assert_eq!(R613EA_TAILS[3], &[(3, 0x0054_8660)]);
        assert_eq!(R613EA_548660, 0x0054_8660);
        assert_eq!(
            R613EA_CODE[3],
            &[0xC1, 0xE3, 0x02, 0xE9, 0x38, 0xC8, 0xFD, 0xFF]
        );
        let mut got = (0u32, 0u32, 0u32, 0u32);
        let ret = r613ea_56be20(0x11, 0x22, 0x33, 0x4000_0001, |a, b, c, d| {
            got = (a, b, c, d);
            0x77
        });
        assert_eq!(got, (0x11, 0x22, 0x33, 0x4));
        assert_eq!(ret, 0x77);
        let ret = r613ea_56be20(1, 2, 3, 0xFFFF_FFFF, |_, _, _, d| {
            assert_eq!(d, 0xFFFF_FFFC);
            0
        });
        assert_eq!(ret, 0);
    }

    #[test]
    fn r613ea_54dab0_returns_u32_difference() {
        assert_eq!(r613ea_54dab0(100, 60), 40);
        assert_eq!(r613ea_54dab0(0, 1), u32::MAX);
        // docs/data/pairfinal_state.json + gstate_frame1435_state.json: 3840x2160.
        assert_eq!(r613ea_54dab0(3840, 2160), 1680);
        assert_eq!(
            R613EA_CODE[4],
            &[0x51, 0x8B, 0x0A, 0x8B, 0x00, 0x29, 0xC8, 0x59, 0xC3]
        );
    }

    #[test]
    fn r613ea_559740_stores_a2_at_offset_44_and_returns_1() {
        assert_eq!(R613EA_559740_FIELD, 0x44);
        let mut got = (0u32, 0u32);
        let ret = r613ea_559740(0x1000, 0xDEAD_BEEF, |p, v| got = (p, v));
        assert_eq!(got, (0x1044, 0xDEAD_BEEF));
        assert_eq!(ret, 1);
        assert_eq!(
            R613EA_CODE[5],
            &[0x89, 0x50, 0x44, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xC3]
        );
    }

    #[test]
    fn r613ea_570370_stores_a2_at_offset_24_and_returns_1() {
        assert_eq!(R613EA_570370_FIELD, 0x24);
        let mut got = (0u32, 0u32);
        let ret = r613ea_570370(0x1000, 0x1234_5678, |p, v| got = (p, v));
        assert_eq!(got, (0x1024, 0x1234_5678));
        assert_eq!(ret, 1);
        assert_eq!(
            R613EA_CODE[6],
            &[0x89, 0x50, 0x24, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xC3]
        );
    }

    #[test]
    fn r613ea_545980_loads_u16_at_a1_minus_14_zero_extended() {
        assert_eq!(R613EA_545980_DELTA, 14);
        let mut addr = 0u32;
        let ret = r613ea_545980(0x1000, |p| {
            addr = p;
            0xABCD
        });
        assert_eq!(addr, 0x0FF2);
        assert_eq!(ret, 0x0000_ABCD);
        assert_eq!(r613ea_545980(0, |_| 0xFFFF), 0x0000_FFFF);
        assert_eq!(
            R613EA_CODE[7],
            &[0x66, 0x8B, 0x40, 0xF2, 0x25, 0xFF, 0xFF, 0x00, 0x00, 0xC3]
        );
    }

    #[test]
    fn r613ea_548c44_tail_jumps_to_54d560_with_stream_5c4556() {
        assert_eq!(R613EA_TAILS[8], &[(5, 0x0054_D560)]);
        assert_eq!(R613EA_548C44_STREAM, 0x005C_4556);
        assert_eq!(R613EA_54D560, 0x0054_D560);
        assert_eq!(&R613EA_CODE[8][1..5], &0x005C_4556u32.to_le_bytes());
        assert_eq!(R613EA_CODE[8][5], 0xE9);
        // The 0x5C4556 object looks like a live FILE: zero header, buffer ptr, flag 2.
        for (i, row) in R613EA_STREAM_5C4556_16.iter().enumerate() {
            assert_eq!(&row[0..8], &[0u8; 8], "dump {i}");
            assert_eq!(&row[8..12], &R613EA_DWORD_5C455E[i].to_le_bytes());
            assert_eq!(&row[12..16], &R613EA_DWORD_5C4562[i].to_le_bytes());
        }
        assert_eq!(R613EA_DWORD_5C4562, [2; 7]);
        assert_eq!(R613EA_DWORD_5C4566, [1; 7]);
        assert!(R613EA_DWORD_5C455E.iter().all(|&v| v != 0));
        let mut got = 0u32;
        let ret = r613ea_548c44(|p| {
            got = p;
            0x42
        });
        assert_eq!(got, 0x005C_4556);
        assert_eq!(ret, 0x42);
    }

    #[test]
    fn r613ea_54af73_returns_512_minus_a1() {
        assert_eq!(R613EA_54AF73_CONST, 0x200);
        assert_eq!(r613ea_54af73(0x200), 0);
        assert_eq!(r613ea_54af73(0x100), 0x100);
        assert_eq!(r613ea_54af73(0x300), 0xFFFF_FF00);
        assert_eq!(r613ea_54af73(0xFFFF_FFFF), 0x201);
        assert_eq!(
            R613EA_CODE[9],
            &[0xF7, 0xD8, 0x05, 0x00, 0x02, 0x00, 0x00, 0x59, 0x5B, 0xC3]
        );
    }

    #[test]
    fn r613ea_54af9a_returns_neg_a1_minus_256() {
        assert_eq!(R613EA_54AF9A_CONST, 0x100);
        assert_eq!(r613ea_54af9a(0), 0xFFFF_FF00);
        assert_eq!(r613ea_54af9a(0xFFFF_FF00), 0);
        assert_eq!(r613ea_54af9a(1), 0xFFFF_FEFF);
        assert_eq!(r613ea_54af9a(0x100), 0xFFFF_FE00);
        assert_eq!(
            R613EA_CODE[10],
            &[0xF7, 0xD8, 0x2D, 0x00, 0x01, 0x00, 0x00, 0x59, 0x5B, 0xC3]
        );
    }

    #[test]
    fn r613ea_554070_calls_553fb0_with_a1_and_zero() {
        assert_eq!(R613EA_CALLS[11], &[(3, 0x0055_3FB0)]);
        assert_eq!(R613EA_553FB0, 0x0055_3FB0);
        assert_eq!(R613EA_CODE[11][0], 0x53);
        assert_eq!(&R613EA_CODE[11][1..3], &[0x31, 0xDB]);
        assert_eq!(R613EA_CODE[11][8], 0x5B);
        let mut got = (0u32, u32::MAX);
        let ret = r613ea_554070(0x2222, |a, b| {
            got = (a, b);
            0x99
        });
        assert_eq!(got, (0x2222, 0));
        assert_eq!(ret, 0x99);
    }

    #[test]
    fn r613ea_554140_calls_554080_with_a1_and_zero() {
        assert_eq!(R613EA_CALLS[12], &[(3, 0x0055_4080)]);
        assert_eq!(R613EA_554080, 0x0055_4080);
        // Same 10 bytes as sub_554070 except the rel32 displacement.
        assert_eq!(R613EA_CODE[12], R613EA_CODE[11]);
        assert_eq!(R613EA_CODE_SHA256[12], R613EA_CODE_SHA256[11]);
        let mut got = (0u32, u32::MAX);
        let ret = r613ea_554140(0x3333, |a, b| {
            got = (a, b);
            0x88
        });
        assert_eq!(got, (0x3333, 0));
        assert_eq!(ret, 0x88);
    }

    #[test]
    fn r613ea_557c50_clears_byte_3c_and_returns_1() {
        assert_eq!(R613EA_557C50_FIELD, 0x3C);
        let mut got = (0u32, 0xFFu8);
        let ret = r613ea_557c50(0x1000, |p, v| got = (p, v));
        assert_eq!(got, (0x103C, 0));
        assert_eq!(ret, 1);
        assert_eq!(
            R613EA_CODE[13],
            &[0xC6, 0x40, 0x3C, 0x00, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xC3]
        );
    }

    #[test]
    fn r613ea_5701d0_tail_jumps_to_56e170_with_a1_plus_a8() {
        assert_eq!(R613EA_TAILS[14], &[(5, 0x0056_E170)]);
        assert_eq!(R613EA_5701D0_DELTA, 0xA8);
        assert_eq!(R613EA_56E170, 0x0056_E170);
        let mut got = 0u32;
        let ret = r613ea_5701d0(0x1000, |p| {
            got = p;
            0x1122_3344
        });
        assert_eq!(got, 0x10A8);
        assert_eq!(ret, 0x1122_3344);
        assert_eq!(
            R613EA_CODE[14],
            &[0x05, 0xA8, 0x00, 0x00, 0x00, 0xE9, 0x96, 0xDF, 0xFF, 0xFF]
        );
    }

    #[test]
    fn r613ea_551070_calls_vtable_slot_60_with_a1() {
        assert_eq!(R613EA_551070_SLOT, 0x60);
        assert_eq!(&R613EA_CODE[15][5..8], &[0xFF, 0x52, 0x60]);
        assert_eq!(R613EA_CODE[15][0], 0x51);
        assert_eq!(R613EA_CODE[15][1], 0x52);
        assert_eq!(R613EA_CODE[15][2], 0x50);
        let mut vt_arg = 0u32;
        let mut call_seen = (0u32, 0u32, 0u32);
        let ret = r613ea_551070(
            0x1234_5678,
            |p| {
                vt_arg = p;
                0x0060_0000
            },
            |vt, off, arg| {
                call_seen = (vt, off, arg);
                0x55
            },
        );
        assert_eq!(vt_arg, 0x1234_5678);
        assert_eq!(call_seen, (0x0060_0000, 0x60, 0x1234_5678));
        assert_eq!(ret, 0x55);
    }

    #[test]
    fn r613ea_553950_zeroes_dword_5c4468() {
        assert_eq!(R613EA_DWORD_5C4468, [0; 7]);
        let mut slot = 0xDEAD_BEEFu32;
        r613ea_553950(&mut slot);
        assert_eq!(slot, 0);
        assert_eq!(R613EA_CODE[16][0], 0x52);
        assert_eq!(R613EA_CODE[16][9], 0x5A);
        assert_eq!(
            &R613EA_CODE[16][3..9],
            &[0x89, 0x15, 0x68, 0x44, 0x5C, 0x00]
        );
    }

    #[test]
    fn r613ea_553c20_returns_1_when_field_4_matches_else_553c30() {
        assert_eq!(R613EA_BRANCHES[17], &[(3, 0x0055_3C30)]);
        assert_eq!(R613EA_STUB_553C30, [0x31, 0xC0, 0xC3]);
        let mut load_at = 0u32;
        let mut else_called = 0u32;
        let ret = r613ea_553c20(
            0x2000,
            0xAAAA_BBBB,
            |p| {
                load_at = p;
                0xAAAA_BBBB
            },
            || {
                else_called += 1;
                0
            },
        );
        assert_eq!(load_at, 0x2004);
        assert_eq!((ret, else_called), (1, 0));
        let ret = r613ea_553c20(
            0x2000,
            1,
            |_| 0xAAAA_BBBB,
            || {
                else_called += 1;
                0
            },
        );
        assert_eq!((ret, else_called), (0, 1));
        assert_eq!(&R613EA_CODE[17][..5], &[0x3B, 0x50, 0x04, 0x75, 0x0B]);
    }

    #[test]
    fn r613ea_555140_stores_a1_in_5c451c_and_returns_1() {
        assert_eq!(R613EA_DWORD_5C451C, [0; 7]);
        assert_eq!(R613EA_555140_SLOT, 0x005C_451C);
        let mut slot = 0u32;
        let ret = r613ea_555140(0xCAFE_BABE, &mut slot);
        assert_eq!(slot, 0xCAFE_BABE);
        assert_eq!(ret, 1);
        assert_eq!(&R613EA_CODE[18][1..5], &[0x1C, 0x45, 0x5C, 0x00]);
        assert_eq!(R613EA_CODE[18][0], 0xA3);
    }

    #[test]
    fn r613ea_55cee0_returns_equality_of_a2_and_field_4() {
        assert_eq!(R613EA_BRANCHES[19], &[(3, 0x0055_CEBB)]);
        assert_eq!(R613EA_STUB_55CEBB, [0x31, 0xC0, 0xC3]);
        let mut load_at = 0u32;
        let ret = r613ea_55cee0(0x3000, 0x55AA, |p| {
            load_at = p;
            0x55AA
        });
        assert_eq!(load_at, 0x3004);
        assert_eq!(ret, 1);
        assert_eq!(r613ea_55cee0(0x3000, 0x55AB, |_| 0x55AA), 0);
        assert_eq!(&R613EA_CODE[19][..5], &[0x3B, 0x50, 0x04, 0x75, 0xD6]);
    }

    #[test]
    fn r613ea_55f2a0_calls_55f0e0_then_returns_1() {
        assert_eq!(R613EA_CALLS[20], &[(0, 0x0055_F0E0)]);
        assert_eq!(R613EA_55F0E0, 0x0055_F0E0);
        assert_eq!(R613EA_CODE[20][0], 0xE8);
        let mut called = 0u32;
        let ret = r613ea_55f2a0(|| called += 1);
        assert_eq!(called, 1);
        assert_eq!(ret, 1);
    }

    #[test]
    fn r613ea_57a300_to_57bed0_six_bodies_store_arg3_and_return_it() {
        const SIX: [(usize, u32, fn(u32, &mut u32) -> u32); 6] = [
            (21, 0x0057_A300, r613ea_57a300),
            (22, 0x0057_A6A4, r613ea_57a6a4),
            (23, 0x0057_AA58, r613ea_57aa58),
            (24, 0x0057_AE30, r613ea_57ae30),
            (25, 0x0057_BAD4, r613ea_57bad4),
            (26, 0x0057_BED0, r613ea_57bed0),
        ];
        for &(i, ea, f) in &SIX {
            assert_eq!(R613EA_EAS[i], ea);
            assert_eq!(R613EA_CODE[i], R613EA_CODE[21]);
            assert_eq!(R613EA_CODE_SHA256[i], R613EA_CODE_SHA256[21]);
            assert_eq!(R613EA_CODE_FNV64[i], R613EA_CODE_FNV64[21]);
            let mut out = 0xAAAA_AAAAu32;
            let ret = f(0x1234_5678, &mut out);
            assert_eq!(ret, 0x1234_5678, "EA {ea:#x}");
            assert_eq!(out, 0x1234_5678, "EA {ea:#x}");
        }
        assert_eq!(
            R613EA_CODE[21],
            &[0x8B, 0x54, 0x24, 0x10, 0x8B, 0x44, 0x24, 0x0C, 0x89, 0x02, 0xC3]
        );
        assert_eq!(
            R613EA_CODE_SHA256[21],
            "c41a120a07a631abe86061b21f3ca1cbe5930f748990ae0f8d18bfe4fb23c11f"
        );
        assert_eq!(R613EA_CODE_FNV64[21], 0xA43C_5894_7F24_5DEF);
    }

    #[test]
    fn r613ea_553a80_stores_a2_in_5c70a8_and_a1_in_5c70a4() {
        assert_eq!(R613EA_DWORD_5C70A4, [0; 7]);
        assert_eq!(R613EA_DWORD_5C70A8, [0; 7]);
        assert_eq!(R613EA_553A80_SLOT_A8, 0x005C_70A8);
        assert_eq!(R613EA_553A80_SLOT_A4, 0x005C_70A4);
        let mut a8 = 0u32;
        let mut a4 = 0u32;
        let ret = r613ea_553a80(0x1111_2222, 0x3333_4444, &mut a8, &mut a4);
        assert_eq!(a8, 0x3333_4444);
        assert_eq!(a4, 0x1111_2222);
        assert_eq!(ret, 0x1111_2222);
        assert_eq!(&R613EA_CODE[27][2..6], &[0xA8, 0x70, 0x5C, 0x00]);
        assert_eq!(&R613EA_CODE[27][7..11], &[0xA4, 0x70, 0x5C, 0x00]);
        assert_eq!(R613EA_CODE[27][11], 0xC3);
    }

    #[test]
    fn r613ea_code_bytes_calls_tails_branches_match_dump() {
        assert_eq!(R613EA_EAS.len(), 28);
        assert_eq!(R613EA_SIZES.len(), 28);
        assert_eq!(R613EA_CODE.len(), 28);
        assert_eq!(R613EA_CALLS.len(), 28);
        assert_eq!(R613EA_TAILS.len(), 28);
        assert_eq!(R613EA_BRANCHES.len(), 28);
        assert_eq!(R613EA_EAS[0], 0x0055_AFF0);
        assert_eq!(R613EA_SIZES[0], 8);
        assert_eq!(R613EA_EAS[27], 0x0055_3A80);
        assert_eq!(R613EA_SIZES[27], 12);
        let mut calls = 0usize;
        let mut tails = 0usize;
        let mut branches = 0usize;
        for i in 0..28 {
            assert_eq!(
                R613EA_CODE[i].len(),
                R613EA_SIZES[i] as usize,
                "EA {:#x}",
                R613EA_EAS[i]
            );
            assert_eq!(
                r613ea_fnv64(R613EA_CODE[i]),
                R613EA_CODE_FNV64[i],
                "EA {:#x}",
                R613EA_EAS[i]
            );
            for &(off, target) in R613EA_CALLS[i] {
                assert_eq!(
                    R613EA_CODE[i][off as usize], 0xE8,
                    "EA {:#x}",
                    R613EA_EAS[i]
                );
                assert_eq!(
                    r613ea_rel32(R613EA_CODE[i], R613EA_EAS[i], off as usize),
                    Some(target),
                    "EA {:#x} call +{}",
                    R613EA_EAS[i],
                    off
                );
                calls += 1;
            }
            for &(off, target) in R613EA_TAILS[i] {
                assert_eq!(
                    R613EA_CODE[i][off as usize], 0xE9,
                    "EA {:#x}",
                    R613EA_EAS[i]
                );
                assert_eq!(
                    r613ea_rel32(R613EA_CODE[i], R613EA_EAS[i], off as usize),
                    Some(target),
                    "EA {:#x} jmp +{}",
                    R613EA_EAS[i],
                    off
                );
                tails += 1;
            }
            for &(off, target) in R613EA_BRANCHES[i] {
                assert_eq!(
                    R613EA_CODE[i][off as usize], 0x75,
                    "EA {:#x}",
                    R613EA_EAS[i]
                );
                assert_eq!(
                    r613ea_rel8(R613EA_CODE[i], R613EA_EAS[i], off as usize),
                    Some(target),
                    "EA {:#x} jne +{}",
                    R613EA_EAS[i],
                    off
                );
                branches += 1;
            }
        }
        assert_eq!((calls, tails, branches), (3, 5, 2));
        assert_eq!(R613EA_CALLS[11], &[(3, 0x0055_3FB0)]);
        assert_eq!(R613EA_CALLS[12], &[(3, 0x0055_4080)]);
        assert_eq!(R613EA_CALLS[20], &[(0, 0x0055_F0E0)]);
        assert_eq!(R613EA_TAILS[1], &[(3, 0x0057_61E0)]);
        assert_eq!(R613EA_TAILS[2], &[(3, 0x0057_61E0)]);
        assert_eq!(R613EA_TAILS[3], &[(3, 0x0054_8660)]);
        assert_eq!(R613EA_TAILS[8], &[(5, 0x0054_D560)]);
        assert_eq!(R613EA_TAILS[14], &[(5, 0x0056_E170)]);
        assert_eq!(R613EA_BRANCHES[17], &[(3, 0x0055_3C30)]);
        assert_eq!(R613EA_BRANCHES[19], &[(3, 0x0055_CEBB)]);
        // 554070 and 554140 share bytes; the six 57A* bodies share bytes too.
        assert_eq!(R613EA_CODE[11], R613EA_CODE[12]);
        assert_eq!(R613EA_CODE_SHA256[11], R613EA_CODE_SHA256[12]);
        for i in 22..=26 {
            assert_eq!(R613EA_CODE[i], R613EA_CODE[21]);
            assert_eq!(R613EA_CODE_SHA256[i], R613EA_CODE_SHA256[21]);
            assert_eq!(R613EA_CODE_FNV64[i], R613EA_CODE_FNV64[21]);
        }
        // Every SHA/FNV row is populated; bodies with no outgoing flow end in RET.
        for i in 0..28 {
            if R613EA_CALLS[i].is_empty()
                && R613EA_TAILS[i].is_empty()
                && R613EA_BRANCHES[i].is_empty()
            {
                assert_eq!(
                    R613EA_CODE[i].last(),
                    Some(&0xC3),
                    "EA {:#x}",
                    R613EA_EAS[i]
                );
            }
            assert_eq!(R613EA_CODE_SHA256[i].len(), 64);
            assert_ne!(R613EA_CODE_FNV64[i], 0);
        }
    }
}
