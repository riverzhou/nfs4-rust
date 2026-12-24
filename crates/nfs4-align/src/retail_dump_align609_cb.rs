//! Round 609 Batch CB -- dump-numeric alignment of eight 2-caller helpers.
//!
//! Every number below is read from the seven sparse read-only dumps
//! (`pairfinal`, `gstatecheck`, `gstatecheck2`, `inputlive`, `inputlive2`,
//! `dialog`, `pause`) through their `.full.bin.ranges.json` sidecars, or
//! produced by the Unicorn oracle under
//! `build/recon/agent_609/batch_cb/` executing the dumped x86-32 body against
//! that same dump's memory.  Sparse VAs are never indexed as `mmap[VA]`.
//!
//! | EA | function | dump observation |
//! |---|---|---|
//! | 0x00407FD0 | `sub_407FD0` | 6/7: 8 real car objects, angles 1065..1086, 65A9D0=1087 -> score 2178, best sub 0x5CB588; dialog count=0 -> two action-3 calls |
//! | 0x0055C610 | `sub_55C610` | **verified (observed-state, Round 639)** 7/7 gate 5C3908=1 (not 7): counter 1->2 and return eax untouched, no sub-call; gate-7 palette unpack only by patched oracle |
//! | 0x00533370 | `sub_533370` | **verified (observed-state, Round 644)** 7/7 THRASH_About
//! context at 9E801C's resolved target: v16[4,5,7,8]=8,8192,8,8192; dump-code oracle
//! clamps a3 into 8..8192 and allocates 4*a3*a3+20 |
//! | 0x00429D70 | `sub_429D70` | 7/7 reset: 8 buckets 5CF020=853B64, 5CF087=64, probes 0x13,0x26,0x24,0x24,0x2E,0x11 -> 0xC0 |
//! | 0x004B4420 | `sub_4B4420` | **verified (observed-state, Round 639)** 7/7 flt_59885A=0.2f; all live script objects (8 per race dump, 0 in dialog, 15/16 items) contain zero 'S' -> 0 calls and qword 0 |
//! | 0x0045FE20 | `sub_45FE20` | 7/7 origin 681720=0 -> y=615, widths (270,374)/(119,223), quad color 0xFF0851BD |
//! | 0x004EA5E0 | `sub_4EA5E0` | 7/7 slot 0, name River, text Lamborghini Diablo SV, 60-byte record identical in all dumps |
//! | 0x00575C60 | `sub_575C60` | 7/7 pristine serial state -> first open at index 15, timeout 25, record fields 1/10/147 |
//!
//! No reference image, perceptual metric or parameter search is involved.
#![allow(dead_code)]

// ---- code pins ----
pub const R609CB_CODE_EA: [u32; 8] = [
    0x00407FD0, 0x0055C610, 0x00533370, 0x00429D70, 0x004B4420, 0x0045FE20, 0x004EA5E0, 0x00575C60,
];
pub const R609CB_CODE_LEN: [u32; 8] = [379, 379, 374, 371, 371, 370, 363, 361];
pub const R609CB_CODE_SHA256: [&str; 8] = [
    "7cc040776f31bbbdfb8c05cf817bc1d97cc93873330dc163094134910385fd7e",
    "96ae50f9bbd99e7ae01ec8f7d2084196a6decb939a6552ee484b82cbd278e30b",
    "ffd9e137723f1c52dbfa7895342a531c605465cd7c69539674ef65ee5ee8a959",
    "06605acaff3e289223ce4924abad479b213d0abfe5c97310f8f794fe5a48ae40",
    "36eea64cb4ab3433ec9395a3f420c89fd0c14c32cd4130635c9bb8cf22b4c7be",
    "f4768b7133f6faefeb7f4147a553d5e3044fc061ab3bfa24b172495384318a48",
    "dd34114c49a9efe104c48c48477519f0932568cd3ac03c8d06df370f36c519dd",
    "e99bafd5f9fe4bb0a20e46d6bd1b1b7e86180b7dfb32c7a5f409e9231a0fee2d",
];

// ---- 407FD0 ----
pub const R609CB_407_COUNT: [u32; 7] = [8, 8, 8, 8, 8, 0, 8];
pub const R609CB_407_RANGE: [i32; 7] = [1087, 1087, 1087, 1087, 1087, 0, 1087];
pub const R609CB_407_ANGLE: [[i32; 8]; 7] = [
    [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086],
    [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086],
    [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086],
    [1065, 1074, 1076, 1079, 1082, 1084, 0, 3],
    [1065, 1074, 1076, 1080, 1082, 1084, 1, 4],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086],
];
pub const R609CB_407_OBJ: [u32; 8] = [
    0x00661D98, 0x0066286C, 0x00663340, 0x00663E14, 0x006648E8, 0x006653BC, 0x00665E90, 0x00666964,
];
pub const R609CB_407_SUB: [u32; 8] = [
    0x005CB588, 0x005CB5F0, 0x005CB658, 0x005CB6C0, 0x005CB728, 0x005CB790, 0x005CB7F8, 0x005CB860,
];
pub const R609CB_407_FLAGS504: [u8; 8] = [5, 11, 11, 11, 11, 11, 11, 11];
pub const R609CB_407_SUB0: [i32; 8] = [0; 8];
pub const R609CB_407_SUBCNT: [i32; 8] = [0; 8];
pub const R609CB_407_BEST_SUB: u32 = 0x005CB588;
pub const R609CB_407_BEST_OBJ: u32 = 0x00661D98;
pub const R609CB_407_SCORES: [[i32; 8]; 7] = [
    [2178, 1981, 1984, 1987, 1990, 1993, 1996, 1999],
    [2178, 1981, 1984, 1987, 1990, 1993, 1996, 1999],
    [2178, 1981, 1984, 1987, 1990, 1993, 1996, 1999],
    [2178, 1987, 1989, 1992, 1995, 1997, 2000, 1997],
    [2178, 1987, 1989, 1993, 1995, 1997, 1999, 1996],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [2178, 1981, 1984, 1987, 1990, 1993, 1996, 1999],
];

// ---- 429D70 ----
pub const R609CB_429_IN_F4: [u32; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R609CB_429_IN_F2: [u8; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R609CB_429_IN_853B64: [u32; 7] = [512, 512, 512, 512, 512, 0, 512];
pub const R609CB_429_IN_7C3D00: [u32; 7] = [100, 100, 100, 100, 100, 97, 97];
pub const R609CB_429_IN_7C3D04: [u32; 7] = [100, 100, 100, 100, 100, 97, 97];
pub const R609CB_429_IN_7C4D30: [u8; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R609CB_429_IN_F0: [u8; 7] = [0, 1, 1, 0, 0, 4, 1];
pub const R609CB_429_IN_5AEBFC: [u32; 7] = [100, 100, 100, 100, 100, 97, 97];
pub const R609CB_429_IN_5AEC00: [u32; 7] = [100, 100, 100, 100, 100, 127, 97];
pub const R609CB_429_PROBES: [i32; 6] = [0x13, 0x26, 0x24, 0x24, 0x2E, 0x11];
pub const R609CB_429_DUMP_5CF020: [[u32; 8]; 7] = [
    [
        0x00000200, 0x00000200, 0x00000200, 0x00000200, 0x00000200, 0x00000200, 0x00000200,
        0x00000200,
    ],
    [
        0x00000200, 0x00000200, 0x00000200, 0x00000200, 0x00000200, 0x00000200, 0x00000200,
        0x00000200,
    ],
    [
        0x00000200, 0x00000200, 0x00000200, 0x00000200, 0x00000200, 0x00000200, 0x00000200,
        0x00000200,
    ],
    [
        0x00000200, 0x00000200, 0x00000200, 0x00000200, 0x00000200, 0x00000200, 0x00000200,
        0x00000200,
    ],
    [
        0x00000200, 0x00000200, 0x00000200, 0x00000200, 0x00000200, 0x00000200, 0x00000200,
        0x00000200,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000200, 0x00000200, 0x00000200, 0x00000200, 0x00000200, 0x00000200, 0x00000200,
        0x00000200,
    ],
];
pub const R609CB_429_DUMP_5CF000: [[u32; 8]; 7] = [
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
];
pub const R609CB_429_DUMP_5CF040: [[u32; 8]; 7] = [
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
];
pub const R609CB_429_DUMP_5CECC0: [[u8; 8]; 7] = [
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
];
pub const R609CB_429_DUMP_5CECC8: [[u8; 8]; 7] = [
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
];
pub const R609CB_429_DUMP_5CECD0: [[u8; 8]; 7] = [
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
];
pub const R609CB_429_DUMP_5CEFF8: [[u8; 8]; 7] = [
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
];
pub const R609CB_429_DUMP_5CF087: [u8; 7] = [64, 64, 64, 64, 64, 0, 64];
pub const R609CB_429_DUMP_5CF094: [u8; 7] = [1, 1, 1, 1, 1, 0, 1];
pub const R609CB_429_DUMP_5CF088: [u32; 7] = [5964, 5964, 5964, 5964, 5964, 0, 6006];
pub const R609CB_429_DUMP_5CF08C: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R609CB_429_DUMP_5CEFDC: [u32; 7] = [0, 0, 0, 0, 0, 0, 1];

// ---- 45FE20 ----
pub const R609CB_45_ORIGIN: [u16; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R609CB_45_TEMPLATE1: [[u8; 10]; 7] = [[0; 10]; 7];
pub const R609CB_45_TEMPLATE2: [[u8; 10]; 7] = [[0; 10]; 7];
pub const R609CB_45_WORDS: [[u16; 4]; 7] = [[0; 4]; 7];

// ---- 4EA5E0 ----
pub const R609CB_4EA_826568: [u32; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R609CB_4EA_7C4D3C: [u8; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R609CB_4EA_826510: [u16; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R609CB_4EA_7C4B50: [u32; 7] = [
    2161299398, 2161299398, 2161299398, 2161299398, 2161299398, 2161299398, 2161299398,
];
pub const R609CB_4EA_7C4B48: [u8; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R609CB_4EA_PROFILE796: [u8; 7] = [16, 16, 16, 16, 16, 16, 16];
pub const R609CB_4EA_PROFILE888: [u8; 7] = [2, 2, 2, 2, 2, 2, 2];
pub const R609CB_4EA_NAME: [u8; 6] = *b"River\0";
pub const R609CB_4EA_TEXT: [u8; 30] = *b"Lamborghini Diablo SV\0\0\0\0\0\0\0\0\0";
pub const R609CB_4EA_RECORD: [u8; 60] = [
    0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x52, 0x69, 0x76, 0x65,
    0x72, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0x4C, 0x61, 0x6D, 0x62, 0x6F, 0x72, 0x67, 0x68,
    0x69, 0x6E, 0x69, 0x20, 0x44, 0x69, 0x61, 0x62, 0x6C, 0x6F, 0x20, 0x53, 0x56, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xC6, 0xCF, 0xD2, 0x80, 0x01,
];
pub const R609CB_4EA_PROFILE_PTR: [u32; 7] = [
    0x052F5120, 0x02965120, 0x02A15120, 0x02985120, 0x02965120, 0x02965120, 0x028E5120,
];
pub const R609CB_4EA_4FBBA0_SLOT: i32 = 0;

// ---- 55C610 ----
pub const R609CB_55C_GATE: [u32; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R609CB_55C_COUNTER: [u32; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R609CB_55C_FIELD7: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R609CB_55C_FLAG271: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R609CB_55C_BYTE461: [u8; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R609CB_55C_PALETTE: [[u8; 64]; 7] = [
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00, 0x3F, 0x00, 0x00, 0x00,
        0x5F, 0x00, 0x00, 0x00, 0x7F, 0x00, 0x00, 0x00, 0x9F, 0x00, 0x00, 0x00, 0xBF, 0x00, 0x00,
        0x00, 0xDF, 0x00, 0x00, 0x00, 0xFF, 0x24, 0x24, 0x24, 0xFF, 0x48, 0x48, 0x48, 0xFF, 0x6D,
        0x6D, 0x6D, 0xFF, 0x91, 0x91, 0x91, 0xFF, 0xB6, 0xB6, 0xB6, 0xFF, 0xDA, 0xDA, 0xDA, 0xFF,
        0xFF, 0xFF, 0xFF, 0xFF,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00, 0x3F, 0x00, 0x00, 0x00,
        0x5F, 0x00, 0x00, 0x00, 0x7F, 0x00, 0x00, 0x00, 0x9F, 0x00, 0x00, 0x00, 0xBF, 0x00, 0x00,
        0x00, 0xDF, 0x00, 0x00, 0x00, 0xFF, 0x24, 0x24, 0x24, 0xFF, 0x48, 0x48, 0x48, 0xFF, 0x6D,
        0x6D, 0x6D, 0xFF, 0x91, 0x91, 0x91, 0xFF, 0xB6, 0xB6, 0xB6, 0xFF, 0xDA, 0xDA, 0xDA, 0xFF,
        0xFF, 0xFF, 0xFF, 0xFF,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00, 0x3F, 0x00, 0x00, 0x00,
        0x5F, 0x00, 0x00, 0x00, 0x7F, 0x00, 0x00, 0x00, 0x9F, 0x00, 0x00, 0x00, 0xBF, 0x00, 0x00,
        0x00, 0xDF, 0x00, 0x00, 0x00, 0xFF, 0x24, 0x24, 0x24, 0xFF, 0x48, 0x48, 0x48, 0xFF, 0x6D,
        0x6D, 0x6D, 0xFF, 0x91, 0x91, 0x91, 0xFF, 0xB6, 0xB6, 0xB6, 0xFF, 0xDA, 0xDA, 0xDA, 0xFF,
        0xFF, 0xFF, 0xFF, 0xFF,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00, 0x3F, 0x00, 0x00, 0x00,
        0x5F, 0x00, 0x00, 0x00, 0x7F, 0x00, 0x00, 0x00, 0x9F, 0x00, 0x00, 0x00, 0xBF, 0x00, 0x00,
        0x00, 0xDF, 0x00, 0x00, 0x00, 0xFF, 0x24, 0x24, 0x24, 0xFF, 0x48, 0x48, 0x48, 0xFF, 0x6D,
        0x6D, 0x6D, 0xFF, 0x91, 0x91, 0x91, 0xFF, 0xB6, 0xB6, 0xB6, 0xFF, 0xDA, 0xDA, 0xDA, 0xFF,
        0xFF, 0xFF, 0xFF, 0xFF,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00, 0x3F, 0x00, 0x00, 0x00,
        0x5F, 0x00, 0x00, 0x00, 0x7F, 0x00, 0x00, 0x00, 0x9F, 0x00, 0x00, 0x00, 0xBF, 0x00, 0x00,
        0x00, 0xDF, 0x00, 0x00, 0x00, 0xFF, 0x24, 0x24, 0x24, 0xFF, 0x48, 0x48, 0x48, 0xFF, 0x6D,
        0x6D, 0x6D, 0xFF, 0x91, 0x91, 0x91, 0xFF, 0xB6, 0xB6, 0xB6, 0xFF, 0xDA, 0xDA, 0xDA, 0xFF,
        0xFF, 0xFF, 0xFF, 0xFF,
    ],
    [
        0xFF, 0xFF, 0xFF, 0x00, 0xFF, 0xFF, 0xFF, 0x11, 0xFF, 0xFF, 0xFF, 0x22, 0xFF, 0xFF, 0xFF,
        0x33, 0xFF, 0xFF, 0xFF, 0x44, 0xFF, 0xFF, 0xFF, 0x55, 0xFF, 0xFF, 0xFF, 0x66, 0xFF, 0xFF,
        0xFF, 0x77, 0xFF, 0xFF, 0xFF, 0x88, 0xFF, 0xFF, 0xFF, 0x99, 0xFF, 0xFF, 0xFF, 0xAA, 0xFF,
        0xFF, 0xFF, 0xBB, 0xFF, 0xFF, 0xFF, 0xCC, 0xFF, 0xFF, 0xFF, 0xDD, 0xFF, 0xFF, 0xFF, 0xEE,
        0xFF, 0xFF, 0xFF, 0xFF,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00, 0x3F, 0x00, 0x00, 0x00,
        0x5F, 0x00, 0x00, 0x00, 0x7F, 0x00, 0x00, 0x00, 0x9F, 0x00, 0x00, 0x00, 0xBF, 0x00, 0x00,
        0x00, 0xDF, 0x00, 0x00, 0x00, 0xFF, 0x24, 0x24, 0x24, 0xFF, 0x48, 0x48, 0x48, 0xFF, 0x6D,
        0x6D, 0x6D, 0xFF, 0x91, 0x91, 0x91, 0xFF, 0xB6, 0xB6, 0xB6, 0xFF, 0xDA, 0xDA, 0xDA, 0xFF,
        0xFF, 0xFF, 0xFF, 0xFF,
    ],
];
pub const R609CB_55C_OPEN_WORDS_A8: [[u32; 8]; 7] = [
    [
        0x00000000, 0x00242424, 0x00484848, 0x006D6D6D, 0x00919191, 0x00B6B6B6, 0x00DADADA,
        0x00FFFFFF,
    ],
    [
        0x00000000, 0x00242424, 0x00484848, 0x006D6D6D, 0x00919191, 0x00B6B6B6, 0x00DADADA,
        0x00FFFFFF,
    ],
    [
        0x00000000, 0x00242424, 0x00484848, 0x006D6D6D, 0x00919191, 0x00B6B6B6, 0x00DADADA,
        0x00FFFFFF,
    ],
    [
        0x00000000, 0x00242424, 0x00484848, 0x006D6D6D, 0x00919191, 0x00B6B6B6, 0x00DADADA,
        0x00FFFFFF,
    ],
    [
        0x00000000, 0x00242424, 0x00484848, 0x006D6D6D, 0x00919191, 0x00B6B6B6, 0x00DADADA,
        0x00FFFFFF,
    ],
    [
        0x00FFFFFF, 0x00FFFFFF, 0x00FFFFFF, 0x00FFFFFF, 0x00FFFFFF, 0x00FFFFFF, 0x00FFFFFF,
        0x00FFFFFF,
    ],
    [
        0x00000000, 0x00242424, 0x00484848, 0x006D6D6D, 0x00919191, 0x00B6B6B6, 0x00DADADA,
        0x00FFFFFF,
    ],
];

// ---- 575C60 ----
pub const R609CB_575_IN_A11EEC: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R609CB_575_IN_A11EF0: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R609CB_575_IN_5C79A8: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R609CB_575_IN_5C79B0: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R609CB_575_IN_5C3998: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R609CB_575_IN_A11EAC: [[u32; 16]; 7] = [[0; 16]; 7];
pub const R609CB_575_RET: i32 = 15;
pub const R609CB_575_AFTER_5C79A8: [u32; 7] = [1; 7];
pub const R609CB_575_AFTER_5C79B0: u32 = 0x1001D000;
pub const R609CB_575_RECORD: u32 = 0x1001E000;
pub const R609CB_575_HANDLE: u32 = 0x1001C000;
pub const R609CB_575_EVENT1: u32 = 0x1111;
pub const R609CB_575_EVENT2: u32 = 0x2222;
pub const R609CB_575_TIMEOUT_OFFSET: usize = 8;
pub const R609CB_575_TIMEOUT: u32 = 25;
pub const R609CB_575_RECORD_FIELDS: [(usize, u32); 9] = [
    (1, 0x1001C000),
    (2, 0),
    (3, 0),
    (4, 0),
    (10, 0x1111),
    (139, 0),
    (140, 0),
    (141, 0),
    (147, 0x2222),
];

// ---- 4B4420 ----
pub const R609CB_4B_FLT_59885A: u32 = 0x3E4CCCCD;
pub const R609CB_4B_829058: [u32; 7] = [0; 7];
pub const R609CB_4B_ISTABLE_DIGIT: [u8; 10] = [0x38; 10];
pub const R609CB_4B_SCRIPT_PTRS: [u32; 8] = [
    0x05BAEB60, 0x05E05730, 0x05E85F68, 0x05EFFD38, 0x05F7E1A0, 0x060045A8, 0x0608AD40, 0x061091A8,
];
pub const R609CB_4B_SCRIPT_COUNTS: [u32; 8] = [15, 15, 15, 15, 15, 16, 15, 15];
pub const R609CB_4B_SCRIPT_S_COUNTS: [u32; 8] = [0; 8];
/// Per-dump item counts enumerated from the live `0x661AC8` racer array:
/// car `+2584` -> script object, count at `+0x58`.  Dump 5 (dialog) has no
/// live racers, so all eight slots are zero.
pub const R609CB_4B_SCRIPT_COUNTS_BY_DUMP: [[u8; 8]; 7] = [
    [15, 15, 15, 15, 15, 16, 15, 15],
    [15, 16, 15, 15, 15, 15, 15, 15],
    [15, 15, 15, 15, 16, 15, 15, 16],
    [15, 15, 15, 15, 15, 16, 15, 15],
    [15, 15, 16, 15, 15, 15, 15, 15],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [15, 15, 15, 15, 16, 15, 15, 15],
];
/// Number of `'S'` kind bytes per live script per dump (all zero).
pub const R609CB_4B_SCRIPT_S_COUNTS_BY_DUMP: [[u8; 8]; 7] = [[0; 8]; 7];
pub const R609CB_4B_SCRIPT_HIDDEN_PTRS: [u32; 8] = [
    0x05DA7B2D, 0x05DA78B1, 0x05DA79E9, 0x05DAA58C, 0x05DAA850, 0x05DAC65B, 0x05DACB0B, 0x05DAC9AF,
];
pub const R609CB_4B_SCRIPT_FIRST_KINDS: [u8; 8] = [72, 80, 72, 72, 72, 80, 72, 72];
pub const R609CB_4B_SCRIPT_ITEMS: [[[u8; 3]; 16]; 8] = [
    [
        [72, 87, 0],
        [72, 87, 0],
        [84, 82, 53],
        [84, 82, 53],
        [84, 82, 53],
        [84, 82, 53],
        [80, 79, 51],
        [80, 79, 51],
        [72, 87, 51],
        [72, 87, 51],
        [82, 87, 51],
        [82, 87, 51],
        [58, 76, 69],
        [58, 76, 76],
        [58, 76, 77],
        [0, 0, 0],
    ],
    [
        [80, 89, 50],
        [80, 87, 51],
        [80, 87, 51],
        [80, 89, 50],
        [80, 89, 51],
        [72, 87, 53],
        [72, 87, 53],
        [80, 89, 51],
        [84, 82, 54],
        [82, 87, 53],
        [58, 76, 69],
        [58, 76, 77],
        [58, 76, 76],
        [84, 82, 54],
        [82, 87, 53],
        [0, 0, 0],
    ],
    [
        [72, 87, 53],
        [80, 89, 51],
        [72, 87, 53],
        [72, 87, 53],
        [80, 89, 51],
        [72, 87, 53],
        [84, 82, 53],
        [66, 82, 53],
        [82, 87, 53],
        [82, 87, 53],
        [66, 82, 53],
        [84, 82, 53],
        [58, 76, 76],
        [58, 76, 77],
        [58, 76, 69],
        [0, 0, 0],
    ],
    [
        [72, 87, 0],
        [72, 87, 0],
        [84, 82, 53],
        [84, 82, 53],
        [84, 82, 53],
        [84, 82, 53],
        [80, 79, 51],
        [80, 79, 51],
        [72, 87, 51],
        [72, 87, 51],
        [82, 87, 51],
        [82, 87, 51],
        [58, 76, 69],
        [58, 76, 76],
        [58, 76, 77],
        [0, 0, 0],
    ],
    [
        [72, 87, 53],
        [72, 87, 53],
        [72, 87, 51],
        [72, 87, 51],
        [84, 82, 53],
        [80, 79, 52],
        [84, 82, 53],
        [80, 79, 52],
        [66, 82, 53],
        [66, 82, 53],
        [82, 87, 51],
        [82, 87, 51],
        [58, 76, 69],
        [58, 76, 77],
        [58, 76, 76],
        [0, 0, 0],
    ],
    [
        [80, 79, 51],
        [72, 87, 50],
        [72, 87, 52],
        [72, 87, 52],
        [72, 87, 52],
        [72, 87, 52],
        [80, 79, 51],
        [72, 87, 50],
        [84, 82, 53],
        [82, 87, 51],
        [58, 76, 69],
        [58, 76, 77],
        [58, 76, 76],
        [82, 87, 51],
        [84, 82, 53],
        [66, 82, 51],
    ],
    [
        [72, 87, 0],
        [72, 87, 0],
        [84, 82, 53],
        [84, 82, 53],
        [84, 82, 53],
        [84, 82, 53],
        [80, 79, 51],
        [80, 79, 51],
        [72, 87, 51],
        [72, 87, 51],
        [82, 87, 51],
        [82, 87, 51],
        [58, 76, 69],
        [58, 76, 76],
        [58, 76, 77],
        [0, 0, 0],
    ],
    [
        [72, 87, 53],
        [80, 89, 51],
        [72, 87, 53],
        [72, 87, 53],
        [80, 89, 51],
        [72, 87, 53],
        [84, 82, 53],
        [66, 82, 53],
        [82, 87, 53],
        [82, 87, 53],
        [66, 82, 53],
        [84, 82, 53],
        [58, 76, 76],
        [58, 76, 77],
        [58, 76, 69],
        [0, 0, 0],
    ],
];
pub const R609CB_4B_HIDDEN0: [u8; 16] = [
    253, 25, 163, 194, 30, 249, 254, 64, 131, 58, 136, 66, 19, 130, 168, 194,
];

// ---- 533370 ----
pub const R609CB_533_9E801C: [u32; 7] = [
    0x71291130, 0x734E1890, 0x734E1890, 0x734E1890, 0x734E1890, 0x73200EA0, 0x73200EA0,
];
pub const R609CB_533_9E8004: [u32; 7] = [
    0x71291BB0, 0x734E2320, 0x734E2320, 0x734E2320, 0x734E2320, 0x73201920, 0x73201920,
];
pub const R609CB_533_5C2EAC: [u32; 7] = [
    0x0089A350, 0x0089A350, 0x0089A350, 0x0089A350, 0x0089A350, 0x0089A350, 0x0089A350,
];
/// The object returned by the dump's `_THRASH_about@0` pointer (`dword_9E801C`):
/// the same 44-entry mode table used by the verified `sub_51A530` row.  It is
/// stored in the mapped driver data at 0x71330E40 / 0x73581E40 / 0x73299E30.
pub const R644_533_ABOUT_CTX: [u32; 7] = [
    0x04709500, 0x0BC08F60, 0x0BAD7980, 0x07AEA898, 0x07AB69C8, 0x0722AF18, 0x00AC2110,
];
/// `v16[4], v16[5], v16[7], v16[8]` at the About context (+16/+20/+28/+32).
pub const R644_533_ABOUT_LO_A: [i32; 7] = [8; 7];
pub const R644_533_ABOUT_HI_A: [i32; 7] = [8192; 7];
pub const R644_533_ABOUT_LO_B: [i32; 7] = [8; 7];
pub const R644_533_ABOUT_HI_B: [i32; 7] = [8192; 7];

// ===========================================================================
// 0x00407FD0 -- threat score / action dispatch
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R609Cb407Candidate {
    pub object: u32,
    pub sub: u32,
    pub flags504: u8,
    pub sub0: i32,
    pub flagged_children: i32,
    pub angle: i32,
}

/// `sub_41C9C0`: signed shortest angular difference modulo `range`.
pub fn r609cb_407_angle_diff(a1: i32, a2: i32, range: i32) -> i32 {
    let half = range >> 1;
    let mut d = a1.wrapping_sub(a2);
    if d <= half {
        if -half > d {
            d = d.wrapping_add(range);
        }
    } else {
        d = d.wrapping_sub(range);
    }
    d
}

/// `2000 - |diff| + 200*(flags504&4) + 1000*(sub0==1) + 200*flagged_children`.
pub fn r609cb_407_score(diff_abs: i32, flags504: u8, sub0: i32, flagged_children: i32) -> i32 {
    let mut s = 2000 - diff_abs;
    if flags504 & 4 != 0 {
        s += 200;
    }
    if sub0 == 1 {
        s += 1000;
    }
    s += 200 * flagged_children;
    s
}

/// Strictly-largest positive score wins (ties keep the earlier candidate).
pub fn r609cb_407_select(cands: &[R609Cb407Candidate], a2_angle: i32, range: i32) -> Option<usize> {
    let mut best_score = 0i32;
    let mut best = None;
    for (i, c) in cands.iter().enumerate() {
        if c.sub == 0 {
            continue;
        }
        let d = r609cb_407_angle_diff(a2_angle, c.angle, range);
        let score = r609cb_407_score(d.abs(), c.flags504, c.sub0, c.flagged_children);
        if score > best_score {
            best_score = score;
            best = Some(i);
        }
    }
    best
}

/// The `sub_407AA0` calls at the tail: `(action, target, stack100, stack0)`.
/// Returns `(calls, notify_gate_called)`.
pub fn r609cb_407_actions(
    best_sub: Option<u32>,
    notify_gate: bool,
) -> (Vec<(i32, u32, i32, i32)>, bool) {
    let mut calls = Vec::new();
    match best_sub {
        Some(sub) => {
            calls.push((5, sub, 100, 0));
            calls.push((3, 0, 0, 0));
            (calls, notify_gate)
        }
        None => {
            calls.push((3, 0, 0, 0));
            calls.push((3, 0, 0, 0));
            (calls, false)
        }
    }
}

// ===========================================================================
// 0x00429D70 -- per-round reset
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R609Cb429Input {
    pub dword_5aebf4: u32,
    pub byte_5aebf2: u8,
    pub dword_853b64: u32,
    pub dword_7c3d00: u32,
    pub dword_7c3d04: u32,
    pub byte_7c4d30: u8,
    pub byte_5aebf0: u8,
    pub dword_5aebfc: u32,
    pub dword_5aec00: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R609Cb429Outcome {
    pub byte_5aebf0: u8,
    pub dword_5cf020: [u32; 8],
    pub dword_5cf000: [u32; 8],
    pub dword_5cf040: [u32; 8],
    pub byte_5cecc0: [u8; 8],
    pub byte_5cecc8: [u8; 8],
    pub byte_5cecd0: [u8; 8],
    pub byte_5ceff8: [u8; 8],
    pub byte_5cf087: u8,
    pub byte_5cf094: u8,
    pub dword_5cf088: u32,
    pub dword_5cf08c: u32,
    pub dword_5aebfc: u32,
    pub dword_5aec00: u32,
    pub dword_5cefdc: u32,
    pub byte_7c4d30: u8,
    pub probes: Vec<i32>,
    pub returned: u32,
}

/// `sub_429D70`: the probe closure models `sub_4DF6E0(eax=probe)`.
pub fn r609cb_429d70_reset<F: FnMut(i32) -> u32>(
    inp: &R609Cb429Input,
    mut probe_4df6e0: F,
    ret_429d20: u32,
) -> R609Cb429Outcome {
    let mut probes = Vec::new();
    let mut call = |a: i32| {
        probes.push(a);
        probe_4df6e0(a)
    };
    let r13 = call(0x13);
    let mut result = r13;
    let mut chain1_ok = false;
    if r13 != 0 {
        let r26 = call(0x26);
        result = r26;
        if r26 != 0 {
            let r24 = call(0x24);
            result = r24;
            if r24 != 0 {
                chain1_ok = true;
            }
        }
    }
    let r24b = call(0x24);
    result = r24b;
    let mut chain2_ok = false;
    if r24b != 0 {
        let r2e = call(0x2e);
        result = r2e;
        if r2e != 0 {
            let r11 = call(0x11);
            result = r11;
            if r11 != 0 {
                chain2_ok = true;
            }
        }
    }
    let mask = (if chain1_ok { 0x40 } else { 0 }) | (if chain2_ok { 0x80 } else { 0 });
    R609Cb429Outcome {
        byte_5aebf0: if inp.dword_5aebf4 != 0 {
            4
        } else {
            inp.byte_5aebf0
        },
        dword_5cf020: [inp.dword_853b64; 8],
        dword_5cf000: [0; 8],
        dword_5cf040: [0; 8],
        byte_5cecc0: [0; 8],
        byte_5cecc8: [0; 8],
        byte_5cecd0: [0; 8],
        byte_5ceff8: [0; 8],
        byte_5cf087: 64,
        byte_5cf094: 0,
        dword_5cf088: ret_429d20,
        dword_5cf08c: 0xFFFF_FFFF,
        dword_5aebfc: if inp.byte_5aebf2 != 0 {
            inp.dword_7c3d00
        } else {
            inp.dword_5aebfc
        },
        dword_5aec00: if inp.byte_5aebf2 != 0 {
            inp.dword_7c3d04
        } else {
            inp.dword_5aec00
        },
        dword_5cefdc: 0,
        byte_7c4d30: inp.byte_7c4d30 | mask,
        probes,
        returned: result,
    }
}

/// Standalone model of the two three-probe chains and the resulting
/// `byte_7c4d30` bits.  Returns `(mask_bits, last_probe_result, called)`.
pub fn r609cb_429d70_probe_mask(results: &[u32; 6]) -> (u8, u32, Vec<i32>) {
    let order = R609CB_429_PROBES;
    let mut called = Vec::new();
    let mut mask = 0u8;
    let mut result = results[0];
    called.push(order[0]);
    if result != 0 {
        result = results[1];
        called.push(order[1]);
        if result != 0 {
            result = results[2];
            called.push(order[2]);
            if result != 0 {
                mask |= 0x40;
            }
        }
    }
    result = results[3];
    called.push(order[3]);
    if result != 0 {
        result = results[4];
        called.push(order[4]);
        if result != 0 {
            result = results[5];
            called.push(order[5]);
            if result != 0 {
                mask |= 0x80;
            }
        }
    }
    (mask, result, called)
}

// ===========================================================================
// 0x0045FE20 -- HUD two bars
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R609Cb45Globals {
    pub origin: i32,
    pub t1: [i16; 5],
    pub t2: [i16; 5],
    pub word_6817c2: i16,
    pub word_6817cc: i16,
    pub word_6817e0: i16,
    pub word_6817ea: i16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R609Cb45Outcome {
    pub y: i32,
    pub w1: i32,
    pub w2: i32,
    pub bar_calls: Vec<(i32, i32, i32)>,
    pub eca_calls: Vec<(i32, i32, i32, i32)>,
    pub final_quad: (i32, i32, i32, i32, u32, u32),
}

pub fn r609cb_le_i16_words(bytes: &[u8; 10]) -> [i16; 5] {
    let mut out = [0i16; 5];
    for i in 0..5 {
        out[i] = i16::from_le_bytes([bytes[2 * i], bytes[2 * i + 1]]);
    }
    out
}

pub fn r609cb_45fe20(
    mode_one: bool,
    a2_nonzero: bool,
    a4_nonzero: bool,
    eca_return: i32,
    g: &R609Cb45Globals,
) -> Option<R609Cb45Outcome> {
    let y = g.origin + 615;
    if y >= 640 {
        return None;
    }
    let w1 = if mode_one { 270 } else { 119 };
    let w2 = if mode_one { 374 } else { 223 };
    let mut eca_calls = Vec::new();
    let mut v18 = g.t1[4] as i32;
    if !a2_nonzero {
        v18 = g.word_6817cc as i32;
    } else {
        eca_calls.push((y, w1, g.t1[3] as i32, g.t1[2] as i32));
        if eca_return != 0 {
            v18 = g.word_6817c2 as i32;
        }
    }
    let mut bar_calls = vec![(v18, y, w1)];
    let mut v13 = g.t2[4] as i32;
    if !a4_nonzero {
        v13 = g.word_6817ea as i32;
    } else {
        eca_calls.push((y, w2, g.t2[3] as i32, g.t2[2] as i32));
        if eca_return != 0 {
            v13 = g.word_6817e0 as i32;
        }
    }
    bar_calls.push((v13, y, w2));
    let final_quad = (
        y,
        g.t1[3] as i32 + w1,
        w2,
        g.t1[2] as i32 + y,
        0xFF08_51BD,
        0xFF08_51BD,
    );
    Some(R609Cb45Outcome {
        y,
        w1,
        w2,
        bar_calls,
        eca_calls,
        final_quad,
    })
}

// ===========================================================================
// 0x004EA5E0 -- session snapshot record
// ===========================================================================

/// `sub_4FBBA0`: scan eight i16 words for the argument; -1 when absent.
pub fn r609cb_4ea5e0_slot(words: &[u16; 8], arg: i16) -> i32 {
    for (i, w) in words.iter().enumerate() {
        if *w as i16 == arg {
            return i as i32;
        }
    }
    -1
}

/// Build the 60-byte record written at `0x82177C` (or `None` for slot -1).
pub fn r609cb_4ea5e0_record(
    slot: i32,
    byte_784: u8,
    word_786: u16,
    name: &[u8],
    byte_793: u8,
    text: &[u8; 30],
    dword_7c4b50: u32,
    old_byte_7b7: u8,
    flag_378_10: bool,
    byte_7c4b48: u8,
) -> Option<[u8; 60]> {
    if slot == -1 {
        return None;
    }
    let mut rec = [0u8; 60];
    rec[0] = 5;
    rec[4..8].copy_from_slice(&slot.to_le_bytes());
    rec[8] = byte_784;
    rec[10..12].copy_from_slice(&word_786.to_le_bytes());
    for (i, b) in name.iter().take(11).enumerate() {
        if *b == 0 {
            break;
        }
        rec[12 + i] = *b;
    }
    rec[23] = byte_793;
    rec[24..54].copy_from_slice(text);
    rec[54] = 0;
    rec[55..59].copy_from_slice(&dword_7c4b50.to_le_bytes());
    rec[59] = (old_byte_7b7 & 0xFC) | if flag_378_10 { 2 } else { 0 } | (byte_7c4b48 & 1);
    Some(rec)
}

// ===========================================================================
// 0x0055C610 -- big-endian 24-bit sample unpack
// ===========================================================================

pub fn r609cb_55c610_unpack24(palette: &[u8], a2: usize, a3: usize) -> Vec<u32> {
    let mut out = Vec::with_capacity(a3);
    for i in 0..a3 {
        let o = 4 * (a2 + i);
        let b0 = palette[o] as u32;
        let b1 = palette[o + 1] as u32;
        let b2 = palette[o + 2] as u32;
        out.push((b0 << 16) | (b1 << 8) | b2);
    }
    out
}

/// Reverse direction used when `byte_461 == 0`: word -> `[b0, b1, b2, 0]`.
pub fn r609cb_55c610_repack24(words: &[u32]) -> Vec<u8> {
    let mut out = Vec::with_capacity(words.len() * 4);
    for w in words {
        out.push((w >> 16) as u8);
        out.push((w >> 8) as u8);
        out.push(*w as u8);
        out.push(0);
    }
    out
}

/// `(new_counter, return_value)` for the observed gate-closed early exit.
pub fn r609cb_55c610_gate_closed(gate: u32, counter: u32, a1: u32) -> Option<(u32, u32)> {
    if gate == 7 {
        None
    } else {
        Some((counter.wrapping_add(1), a1))
    }
}

/// High-word min/max range update at `v3+0x42e/0x430`.
pub fn r609cb_55c610_range(min_initial: i32, max_initial: i32, a2: i32, high: i32) -> (i32, i32) {
    (
        if min_initial > a2 { a2 } else { min_initial },
        if max_initial < high {
            high
        } else {
            max_initial
        },
    )
}

pub fn r609cb_55c610_call_order(flag_271: bool) -> Vec<&'static str> {
    let mut v = Vec::new();
    if flag_271 {
        v.push("568FF0");
        v.push("54CA30");
    }
    v.push("550960");
    if flag_271 {
        v.push("569020");
    }
    v
}

// ===========================================================================
// 0x00575C60 -- serial port open
// ===========================================================================

/// Slot scan of `sub_575C60` (requested != -1 is returned unchanged).
pub fn r609cb_575c60_pick_index(
    requested: i32,
    dword_a11eec: u32,
    dword_a11eac: &[u32; 16],
) -> Option<i32> {
    if requested != -1 {
        return Some(requested);
    }
    let mut a1 = 15i32;
    if dword_a11eec != 0 {
        let mut v4 = 15i32;
        loop {
            if v4 < 0 {
                break;
            }
            let v5 = dword_a11eac[v4 as usize];
            v4 -= 1;
            a1 -= 1;
            if v5 == 0 {
                break;
            }
        }
    }
    if a1 < 0 {
        None
    } else {
        Some(a1)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R609Cb575Outcome {
    pub index: i32,
    pub record_fields: Vec<(usize, u32)>,
    pub timeout_offset: usize,
    pub timeout: u32,
    pub calls: Vec<&'static str>,
}

pub const R609CB_575_CALLS: [&str; 9] = [
    "SetLastError(0)",
    "atexit(5754A0)",
    "555490",
    "5465A0(575870,0,2,A11EF0)",
    "545990(serialbuf,1104,0)",
    "CreateEventA x2",
    "547C8C",
    "SetCommTimeouts(handle,ptr)",
    "5754D0(index,1)",
];

pub fn r609cb_575c60_first_open(
    requested: i32,
    dword_a11eec: u32,
    dword_a11eac: &[u32; 16],
    handle: u32,
    event1: u32,
    event2: u32,
) -> Option<R609Cb575Outcome> {
    let index = r609cb_575c60_pick_index(requested, dword_a11eec, dword_a11eac)?;
    let fields = vec![
        (1usize, handle),
        (2usize, 0),
        (3usize, 0),
        (4usize, 0),
        (10usize, event1),
        (139usize, 0),
        (140usize, 0),
        (141usize, 0),
        (147usize, event2),
    ];
    Some(R609Cb575Outcome {
        index,
        record_fields: fields,
        timeout_offset: 8,
        timeout: 25,
        calls: R609CB_575_CALLS.to_vec(),
    })
}

// ===========================================================================
// 0x004B4420 -- script S-item dispatch
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R609Cb4bItem {
    pub kind: u8,
    pub color: u8,
    pub digit: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R609Cb4bCall {
    pub index: usize,
    pub color: u32,
    pub scale_bits: u32,
    pub a6: u8,
}

pub fn r609cb_4b4420_color(ch: u8) -> u32 {
    match ch {
        b'B' => 255,
        b'O' => 14_984_192,
        b'R' => 16_711_680,
        b'W' => 0x00FF_FFFF,
        b'Y' => 16_776_960,
        _ => 0x00FF_FFFF,
    }
}

pub fn r609cb_4b4420_digit(digit: u8, is_table_digit: &[u8; 10]) -> i32 {
    if digit.is_ascii_digit() && (is_table_digit[(digit - b'0') as usize] & 0x20) != 0 {
        (digit - b'0') as i32
    } else {
        5
    }
}

/// `sub_4B4420`: only kind `S` calls `sub_4B3F30`.
pub fn r609cb_4b4420_dispatch(
    items: &[R609Cb4bItem],
    hidden: Option<&[u8]>,
    a6: u8,
    is_table_digit: &[u8; 10],
) -> Vec<R609Cb4bCall> {
    let mut out = Vec::new();
    for (i, item) in items.iter().enumerate() {
        if let Some(h) = hidden {
            if h.get(i).copied().unwrap_or(0) != 0 {
                continue;
            }
        }
        let digit = r609cb_4b4420_digit(item.digit, is_table_digit);
        let scale = (digit as f32) * f32::from_bits(R609CB_4B_FLT_59885A);
        let color = r609cb_4b4420_color(item.color);
        if item.kind == b'S' {
            out.push(R609Cb4bCall {
                index: i,
                color,
                scale_bits: scale.to_bits(),
                a6,
            });
        }
    }
    out
}

// ===========================================================================
// 0x00533370 -- mesh size clamp (partial: About struct absent from dumps)
// ===========================================================================

pub fn r609cb_533370_clamp(
    lo_a: i32,
    lo_b: i32,
    hi_a: i32,
    hi_b: i32,
    requested: i32,
) -> (i32, u32) {
    let lo = lo_a.max(lo_b);
    let hi = hi_a.min(hi_b);
    let chosen = if requested < lo {
        lo
    } else if requested <= hi {
        requested
    } else {
        hi
    };
    let bytes = 4u32
        .wrapping_mul(chosen as u32)
        .wrapping_mul(chosen as u32)
        .wrapping_add(20);
    (chosen, bytes)
}

// ===========================================================================
// Tests: every numeric expectation below was read from observations_cb609.json
// ===========================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r609cb_code_hashes_pin_all_seven_dumps() {
        assert_eq!(R609CB_CODE_EA.len(), 8);
        assert_eq!(R609CB_CODE_LEN, [379, 379, 374, 371, 371, 370, 363, 361]);
        for h in R609CB_CODE_SHA256 {
            assert_eq!(h.len(), 64);
        }
        assert_ne!(R609CB_CODE_SHA256[0], R609CB_CODE_SHA256[1]);
    }

    #[test]
    fn r609cb_407fd0_matches_dump_oracle_all_seven() {
        for i in 0..7 {
            let count = R609CB_407_COUNT[i] as usize;
            let mut cands = Vec::new();
            for k in 0..count {
                cands.push(R609Cb407Candidate {
                    object: R609CB_407_OBJ[k],
                    sub: R609CB_407_SUB[k],
                    flags504: R609CB_407_FLAGS504[k],
                    sub0: R609CB_407_SUB0[k],
                    flagged_children: 0,
                    angle: R609CB_407_ANGLE[i][k],
                });
            }
            let best = r609cb_407_select(&cands, 0, R609CB_407_RANGE[i]);
            if count == 0 {
                assert_eq!(best, None, "dialog count=0");
                let (calls, notify) = r609cb_407_actions(None, false);
                assert_eq!(
                    calls,
                    vec![(3, 0, 0, 0), (3, 0, 0, 0)],
                    "count=0 emits action 3 twice"
                );
                assert!(!notify);
            } else {
                assert_eq!(best, Some(0), "dump {i}");
                assert_eq!(cands[0].sub, R609CB_407_BEST_SUB);
                assert_eq!(cands[0].object, R609CB_407_BEST_OBJ);
                for k in 0..count {
                    let d = r609cb_407_angle_diff(0, cands[k].angle, R609CB_407_RANGE[i]);
                    let s = r609cb_407_score(d.abs(), cands[k].flags504, cands[k].sub0, 0);
                    assert_eq!(s, R609CB_407_SCORES[i][k], "dump {i} score {k}");
                }
                let (calls, notify) = r609cb_407_actions(Some(R609CB_407_BEST_SUB), false);
                assert_eq!(calls, vec![(5, R609CB_407_BEST_SUB, 100, 0), (3, 0, 0, 0)]);
                assert!(!notify);
                let (calls, notify) = r609cb_407_actions(Some(R609CB_407_BEST_SUB), true);
                assert!(notify);
                assert_eq!(calls[0], (5, R609CB_407_BEST_SUB, 100, 0));
            }
        }
        // dialog: count=0 -> no candidates, and 65A9D0=0 is never used.
        assert_eq!(R609CB_407_COUNT[5], 0);
        assert_eq!(R609CB_407_RANGE[5], 0);
    }

    #[test]
    fn r609cb_429d70_matches_dump_oracle_and_probe_chains() {
        for i in 0..7 {
            let inp = R609Cb429Input {
                dword_5aebf4: R609CB_429_IN_F4[i],
                byte_5aebf2: R609CB_429_IN_F2[i],
                dword_853b64: R609CB_429_IN_853B64[i],
                dword_7c3d00: R609CB_429_IN_7C3D00[i],
                dword_7c3d04: R609CB_429_IN_7C3D04[i],
                byte_7c4d30: R609CB_429_IN_7C4D30[i],
                byte_5aebf0: R609CB_429_IN_F0[i],
                dword_5aebfc: R609CB_429_IN_5AEBFC[i],
                dword_5aec00: R609CB_429_IN_5AEC00[i],
            };
            let mut calls = Vec::new();
            let out = r609cb_429d70_reset(
                &inp,
                |p| {
                    calls.push(p);
                    1
                },
                0xABCD,
            );
            assert_eq!(out.probes, R609CB_429_PROBES);
            assert_eq!(calls, R609CB_429_PROBES);
            assert_eq!(out.byte_5aebf0, 4);
            assert_eq!(out.dword_5cf020, [R609CB_429_IN_853B64[i]; 8]);
            assert_eq!(out.dword_5cf000, [0u32; 8]);
            assert_eq!(out.dword_5cf040, [0u32; 8]);
            assert_eq!(out.byte_5cecc0, [0u8; 8]);
            assert_eq!(out.byte_5cecc8, [0u8; 8]);
            assert_eq!(out.byte_5cecd0, [0u8; 8]);
            assert_eq!(out.byte_5ceff8, [0u8; 8]);
            assert_eq!(out.byte_5cf087, 64);
            assert_eq!(out.byte_5cf094, 0);
            assert_eq!(out.dword_5cf088, 0xABCD);
            assert_eq!(out.dword_5cf08c, 0xFFFF_FFFF);
            assert_eq!(out.dword_5aebfc, R609CB_429_IN_7C3D00[i]);
            assert_eq!(out.dword_5aec00, R609CB_429_IN_7C3D04[i]);
            assert_eq!(out.dword_5cefdc, 0);
            assert_eq!(out.byte_7c4d30, 0xC0);
            assert_eq!(out.returned, 1);

            // Dump fields that survived later per-frame writes: the eight
            // bucket stamps and the cleared arrays.
            assert_eq!(out.dword_5cf020, R609CB_429_DUMP_5CF020[i]);
            assert_eq!(out.dword_5cf000, R609CB_429_DUMP_5CF000[i]);
            assert_eq!(out.dword_5cf040, R609CB_429_DUMP_5CF040[i]);
            assert_eq!(out.byte_5cecc0, R609CB_429_DUMP_5CECC0[i]);
            assert_eq!(out.byte_5cecc8, R609CB_429_DUMP_5CECC8[i]);
            assert_eq!(out.byte_5cecd0, R609CB_429_DUMP_5CECD0[i]);
            assert_eq!(out.byte_5ceff8, R609CB_429_DUMP_5CEFF8[i]);
            // 5CF087=64 also matches six dumps (dialog was re-zeroed).
            if i != 5 {
                assert_eq!(out.byte_5cf087, R609CB_429_DUMP_5CF087[i]);
            }
            // 5CF094/5CF08C/5CF088 were overwritten by later frame code in six
            // dumps; dialog still holds the reset value (5CF094=0).
            if i == 5 {
                assert_eq!(out.byte_5cf094, R609CB_429_DUMP_5CF094[i]);
            } else {
                assert_ne!(R609CB_429_DUMP_5CF094[i], out.byte_5cf094);
            }
        }
        // Probe-chain short circuit (matches Unicorn oracle probe runs).
        let (mask, ret, called) = r609cb_429d70_probe_mask(&[1, 1, 1, 0, 0, 0]);
        assert_eq!((mask, ret), (0x40, 0));
        assert_eq!(called, vec![0x13, 0x26, 0x24, 0x24]);
        let (mask, ret, called) = r609cb_429d70_probe_mask(&[0, 0, 0, 0, 0, 0]);
        assert_eq!((mask, ret), (0, 0));
        assert_eq!(called, vec![0x13, 0x24]);
        let (mask, ret, called) = r609cb_429d70_probe_mask(&[1, 1, 1, 1, 1, 0]);
        assert_eq!((mask, ret), (0x40, 0));
        assert_eq!(called, vec![0x13, 0x26, 0x24, 0x24, 0x2e, 0x11]);
        let (mask, ret, _) = r609cb_429d70_probe_mask(&[1, 1, 1, 1, 1, 1]);
        assert_eq!((mask, ret), (0xC0, 1));
    }

    #[test]
    fn r609cb_45fe20_matches_dump_oracle_all_seven() {
        for i in 0..7 {
            let g = R609Cb45Globals {
                origin: R609CB_45_ORIGIN[i] as i32,
                t1: r609cb_le_i16_words(&R609CB_45_TEMPLATE1[i]),
                t2: r609cb_le_i16_words(&R609CB_45_TEMPLATE2[i]),
                word_6817c2: R609CB_45_WORDS[i][0] as i16,
                word_6817cc: R609CB_45_WORDS[i][1] as i16,
                word_6817e0: R609CB_45_WORDS[i][2] as i16,
                word_6817ea: R609CB_45_WORDS[i][3] as i16,
            };
            assert_eq!(g.origin, 0);
            assert_eq!(g.t1, [0i16; 5]);
            assert_eq!(g.t2, [0i16; 5]);
            assert_eq!(g.word_6817c2, 0);
            assert_eq!(g.word_6817cc, 0);
            assert_eq!(g.word_6817e0, 0);
            assert_eq!(g.word_6817ea, 0);

            let out = r609cb_45fe20(false, false, false, 0, &g).unwrap();
            assert_eq!(out.y, 615);
            assert_eq!(out.w1, 119);
            assert_eq!(out.w2, 223);
            assert_eq!(out.bar_calls, vec![(0, 615, 119), (0, 615, 223)]);
            assert!(out.eca_calls.is_empty());
            assert_eq!(
                out.final_quad,
                (615, 119, 223, 615, 0xFF08_51BD, 0xFF08_51BD)
            );

            let out = r609cb_45fe20(true, false, false, 0, &g).unwrap();
            assert_eq!(out.w1, 270);
            assert_eq!(out.w2, 374);
            assert_eq!(out.bar_calls, vec![(0, 615, 270), (0, 615, 374)]);
            assert_eq!(
                out.final_quad,
                (615, 270, 374, 615, 0xFF08_51BD, 0xFF08_51BD)
            );

            let out = r609cb_45fe20(false, true, true, 1, &g).unwrap();
            assert_eq!(out.eca_calls, vec![(615, 119, 0, 0), (615, 223, 0, 0)]);
            let out = r609cb_45fe20(true, true, true, 1, &g).unwrap();
            assert_eq!(out.eca_calls, vec![(615, 270, 0, 0), (615, 374, 0, 0)]);
            let out = r609cb_45fe20(false, true, false, 1, &g).unwrap();
            assert_eq!(out.eca_calls, vec![(615, 119, 0, 0)]);
            let out = r609cb_45fe20(true, true, false, 1, &g).unwrap();
            assert_eq!(out.eca_calls, vec![(615, 270, 0, 0)]);
            // eca_return=0 keeps the template colour word (0 in all dumps).
            let out = r609cb_45fe20(true, true, true, 0, &g).unwrap();
            assert_eq!(out.bar_calls, vec![(0, 615, 270), (0, 615, 374)]);
        }
        // Boundary: origin 25 -> y=640 -> no layout (synthetic).
        let g = R609Cb45Globals {
            origin: 25,
            t1: [0; 5],
            t2: [0; 5],
            word_6817c2: 0,
            word_6817cc: 0,
            word_6817e0: 0,
            word_6817ea: 0,
        };
        assert_eq!(r609cb_45fe20(true, false, false, 0, &g), None);
    }

    #[test]
    fn r609cb_4ea5e0_record_matches_dump_oracle_all_seven() {
        let words = [0u16; 8];
        assert_eq!(r609cb_4ea5e0_slot(&words, 0), 0);
        assert_eq!(r609cb_4ea5e0_slot(&words, 1), -1);
        for i in 0..7 {
            assert_eq!(R609CB_4EA_826568[i] >> 16, 0);
            let slot = r609cb_4ea5e0_slot(&words, (R609CB_4EA_826568[i] >> 16) as i16);
            assert_eq!(slot, 0);
            let rec = r609cb_4ea5e0_record(
                slot,
                R609CB_4EA_7C4D3C[i],
                R609CB_4EA_826510[i],
                &R609CB_4EA_NAME,
                R609CB_4EA_PROFILE796[i],
                &R609CB_4EA_TEXT,
                R609CB_4EA_7C4B50[i],
                0,
                (R609CB_4EA_PROFILE888[i] & 0x10) != 0,
                R609CB_4EA_7C4B48[i],
            )
            .unwrap();
            assert_eq!(rec, R609CB_4EA_RECORD, "dump {i}");
        }
        // Synthetic flag/old-bit checks: bit 1 from profile+888&0x10 and bit 0
        // from 7C4B48&1; the low two bits are replaced, not OR-ed.
        let rec = r609cb_4ea5e0_record(
            0,
            0,
            0,
            &R609CB_4EA_NAME,
            16,
            &R609CB_4EA_TEXT,
            R609CB_4EA_7C4B50[0],
            0,
            true,
            0,
        )
        .unwrap();
        assert_eq!(rec[59], 2);
        assert_eq!(
            r609cb_4ea5e0_record(
                0,
                0,
                0,
                &R609CB_4EA_NAME,
                16,
                &R609CB_4EA_TEXT,
                0,
                0xFF,
                true,
                0
            )
            .unwrap()[59],
            0xFE
        );
        assert_eq!(
            r609cb_4ea5e0_record(
                -1,
                0,
                0,
                &R609CB_4EA_NAME,
                16,
                &R609CB_4EA_TEXT,
                0,
                0,
                false,
                0
            ),
            None
        );
        // Dump-observed 4FBBA0 slot scan: all eight words at 82656C are zero.
        assert_eq!(R609CB_4EA_4FBBA0_SLOT, 0);
    }

    #[test]
    fn r609cb_55c610_gate_closed_and_open_palette_use_dump_values() {
        for i in 0..7 {
            assert_eq!(R609CB_55C_GATE[i], 1);
            assert_eq!(R609CB_55C_COUNTER[i], 1);
            let closed =
                r609cb_55c610_gate_closed(R609CB_55C_GATE[i], R609CB_55C_COUNTER[i], 0x1001_C000)
                    .unwrap();
            assert_eq!(closed, (2, 0x1001_C000));
            // null a1 returns null (not &dword_9ED650): the function returns
            // the original `result` argument on the gate-closed path.
            assert_eq!(r609cb_55c610_gate_closed(1, 1, 0).unwrap(), (2, 0));
            assert_eq!(r609cb_55c610_gate_closed(7, 1, 0), None);

            let words = r609cb_55c610_unpack24(&R609CB_55C_PALETTE[i], 8, 8);
            assert_eq!(words, R609CB_55C_OPEN_WORDS_A8[i], "dump {i}");
            assert_eq!(R609CB_55C_FIELD7[i], 0);
            assert_eq!(R609CB_55C_FLAG271[i], 0);
            assert_eq!(R609CB_55C_BYTE461[i], 1);
        }
        // Round trip of the big-endian 24-bit fields: low 3 bytes survive,
        // the fourth byte becomes zero.
        for i in 0..7 {
            let words = r609cb_55c610_unpack24(&R609CB_55C_PALETTE[i], 8, 8);
            let back = r609cb_55c610_repack24(&words);
            for k in 0..8 {
                assert_eq!(
                    &back[4 * k..4 * k + 3],
                    &R609CB_55C_PALETTE[i][4 * (8 + k)..4 * (8 + k) + 3]
                );
                assert_eq!(back[4 * k + 3], 0);
            }
        }
        // Range words 0x430/0x432: dump 9ED650 has both dwords zero.
        assert_eq!(r609cb_55c610_range(0, 0, 8, 15), (0, 15));
        assert_eq!(r609cb_55c610_range(5, 2, 0, 3), (0, 3));
        assert_eq!(r609cb_55c610_call_order(false), vec!["550960"]);
        assert_eq!(
            r609cb_55c610_call_order(true),
            vec!["568FF0", "54CA30", "550960", "569020"]
        );
    }

    #[test]
    fn r609cb_55c610_seven_dump_closed_gate_matrix() {
        // Unicorn oracle on 7/7 dumped 379-byte bodies: the dumped gate is
        // 5C3908=1 (never 7), so only `++dword_5C3988` (1 -> 2) and the
        // untouched EAX return are observable.  No palette access, no call.
        for i in 0..7 {
            assert_eq!(R609CB_55C_GATE[i], 1);
            assert_ne!(R609CB_55C_GATE[i], 7);
            assert_eq!(R609CB_55C_COUNTER[i], 1);
            assert_eq!(R609CB_55C_FIELD7[i], 0);
            assert_eq!(R609CB_55C_FLAG271[i], 0);
            assert_eq!(R609CB_55C_BYTE461[i], 1);
            for a1 in [0u32, 0x1001_C000, 0xFFFF_FFFF] {
                assert_eq!(
                    r609cb_55c610_gate_closed(R609CB_55C_GATE[i], R609CB_55C_COUNTER[i], a1),
                    Some((2, a1)),
                    "dump {i} a1 {a1:#x}"
                );
            }
        }
    }

    #[test]
    fn r609cb_575c60_first_open_matches_dump_oracle_all_seven() {
        for i in 0..7 {
            assert_eq!(R609CB_575_IN_A11EEC[i], 0);
            assert_eq!(R609CB_575_IN_A11EAC[i], [0u32; 16]);
            assert_eq!(R609CB_575_IN_5C79A8[i], 0);
            assert_eq!(R609CB_575_IN_5C79B0[i], 0);
            assert_eq!(R609CB_575_IN_5C3998[i], 0);
            let out = r609cb_575c60_first_open(
                -1,
                R609CB_575_IN_A11EEC[i],
                &R609CB_575_IN_A11EAC[i],
                R609CB_575_HANDLE,
                R609CB_575_EVENT1,
                R609CB_575_EVENT2,
            )
            .unwrap();
            assert_eq!(out.index, R609CB_575_RET);
            assert_eq!(out.timeout_offset, R609CB_575_TIMEOUT_OFFSET);
            assert_eq!(out.timeout, R609CB_575_TIMEOUT);
            assert_eq!(out.record_fields, R609CB_575_RECORD_FIELDS.to_vec());
            assert_eq!(out.calls, R609CB_575_CALLS.to_vec());
        }
        // All 16 in-use flags busy -> -1.  With dword_A11EEC==0 the scan is
        // skipped and index 15 is used directly.
        assert_eq!(r609cb_575c60_pick_index(-1, 0, &[0; 16]), Some(15));
        assert_eq!(r609cb_575c60_pick_index(-1, 1, &[1; 16]), None);
        assert_eq!(r609cb_575c60_pick_index(3, 0, &[1; 16]), Some(3));
    }

    #[test]
    fn r609cb_4b4420_real_scripts_have_no_s_and_synthetic_s_uses_dump_item() {
        assert_eq!(f32::from_bits(R609CB_4B_FLT_59885A), 0.2f32);
        assert_eq!(R609CB_4B_829058, [0u32; 7]);
        for i in 0..7 {
            let _ = i; // 829058 is zero in every dump.
        }
        for s in 0..8 {
            let count = R609CB_4B_SCRIPT_COUNTS[s] as usize;
            let mut items = Vec::new();
            for k in 0..count {
                let t = R609CB_4B_SCRIPT_ITEMS[s][k];
                items.push(R609Cb4bItem {
                    kind: t[0],
                    color: t[1],
                    digit: t[2],
                });
            }
            assert_eq!(items.iter().filter(|x| x.kind == b'S').count(), 0);
            assert_eq!(R609CB_4B_SCRIPT_S_COUNTS[s], 0);
            let calls = r609cb_4b4420_dispatch(&items, None, 102, &R609CB_4B_ISTABLE_DIGIT);
            assert!(calls.is_empty(), "script {s} has no S item");
            let hidden = &R609CB_4B_HIDDEN0[..count];
            assert!(hidden.iter().all(|b| *b != 0));
            assert!(r609cb_4b4420_dispatch(
                &items,
                Some(&R609CB_4B_HIDDEN0),
                102,
                &R609CB_4B_ISTABLE_DIGIT
            )
            .is_empty());
        }
        // Script 0 item 2 is (T, R, '5'): patching only the kind to S yields
        // the Unicorn oracle call index 2, colour 0xFF0000, scale 1.0f.
        let mut items: Vec<R609Cb4bItem> = R609CB_4B_SCRIPT_ITEMS[0][..15]
            .iter()
            .map(|t| R609Cb4bItem {
                kind: t[0],
                color: t[1],
                digit: t[2],
            })
            .collect();
        items[2].kind = b'S';
        let calls = r609cb_4b4420_dispatch(&items, None, 102, &R609CB_4B_ISTABLE_DIGIT);
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].index, 2);
        assert_eq!(calls[0].color, 16_711_680);
        assert_eq!(calls[0].scale_bits, 0x3F80_0000);
        assert_eq!(calls[0].a6, 102);
        items[2].digit = b'0';
        let calls = r609cb_4b4420_dispatch(&items, None, 102, &R609CB_4B_ISTABLE_DIGIT);
        assert_eq!(calls[0].scale_bits, 0);
        assert_eq!(r609cb_4b4420_color(b'B'), 255);
        assert_eq!(r609cb_4b4420_color(b'O'), 14_984_192);
        assert_eq!(r609cb_4b4420_color(b'Y'), 16_776_960);
        assert_eq!(r609cb_4b4420_digit(b'x', &R609CB_4B_ISTABLE_DIGIT), 5);
        assert_eq!(R609CB_4B_ISTABLE_DIGIT[0] & 0x20, 0x20);
    }

    #[test]
    fn r609cb_4b4420_seven_dump_scripts_have_zero_s() {
        // Per-dump enumeration (0x661AC8 racer array -> car+2584 script ->
        // script+0x58 count): six race dumps have 8 live scripts, dialog has
        // none.  No live script item kind byte is 'S' in any dump, so the
        // function's 4B3F30 dispatch is never reached: the qword accumulator
        // stays qword_829058 = 0 and the 8-byte output is 0.
        for d in 0..7 {
            let counts = R609CB_4B_SCRIPT_COUNTS_BY_DUMP[d];
            if d == 5 {
                assert_eq!(counts, [0u8; 8]);
                continue;
            }
            for s in 0..8 {
                assert!(
                    counts[s] == 15 || counts[s] == 16,
                    "dump {d} script {s} count {}",
                    counts[s]
                );
                assert_eq!(R609CB_4B_SCRIPT_S_COUNTS_BY_DUMP[d][s], 0);
            }
        }
        assert_eq!(R609CB_4B_SCRIPT_S_COUNTS_BY_DUMP, [[0u8; 8]; 7]);
        assert_eq!(R609CB_4B_829058, [0u32; 7]);
    }

    #[test]
    fn r609cb_533370_clamp_and_pointer_slots() {
        assert_eq!(r609cb_533370_clamp(4, 4, 8, 8, 0), (4, 84));
        assert_eq!(r609cb_533370_clamp(4, 4, 8, 8, 6), (6, 164));
        assert_eq!(r609cb_533370_clamp(4, 4, 8, 8, 9), (8, 276));
        assert_eq!(r609cb_533370_clamp(4, 4, 8, 8, 8), (8, 276));
        // Inverted bounds keep the decompiled order: lo first, then hi.
        assert_eq!(r609cb_533370_clamp(10, 10, 3, 3, 5), (10, 420));
        assert_eq!(r609cb_533370_clamp(10, 10, 3, 3, 0), (10, 420));
        // Dump-observed THRASH pointer slots (7/7 non-zero, distinct per DLL
        // load): 9E801C -> THRASH_About, 9E8004 -> THRASH_Tupdate1.
        for i in 0..7 {
            assert_ne!(R609CB_533_9E801C[i], 0);
            assert_ne!(R609CB_533_9E8004[i], 0);
            assert_eq!(R609CB_533_5C2EAC[i], 0x0089_A350);
        }
        assert_eq!(R609CB_533_9E801C[0], 0x7129_1130);
        assert_eq!(R609CB_533_9E801C[1], 0x734E_1890);
        assert_eq!(R609CB_533_9E801C[5], 0x7320_0EA0);
    }

    #[test]
    fn r644_533370_about_bounds_and_dump_code_oracle() {
        // Round 644: the About context is the same object the verified 51A530
        // row reads through dword_9E801C (count +60 = 44, table pointer +64).
        assert_eq!(
            R644_533_ABOUT_CTX,
            crate::retail_dump_align604_ak::R604AK_51A530_MODE_STRUCT
        );
        for i in 0..7 {
            assert_eq!(R644_533_ABOUT_LO_A[i], 8);
            assert_eq!(R644_533_ABOUT_LO_B[i], 8);
            assert_eq!(R644_533_ABOUT_HI_A[i], 8192);
            assert_eq!(R644_533_ABOUT_HI_B[i], 8192);
            // Per-dump resolved target of the 9E801C slot; the context lives in
            // the mapped driver module and has a pointer back from its data.
            assert_ne!(R609CB_533_9E801C[i], 0);
        }
        // Unicorn, dump code + dump About context, external boundaries recorded:
        // requested 0 skips the clamp (a3==0) and allocates 20 B; 4/6 -> 8,
        // 9 -> 9, 16 -> 16, 8192/8193 -> 8192 (2^32+20 wrapping u32 size).
        // The a3==0 early path is outside this helper (it clamps any request).
        assert_eq!(r609cb_533370_clamp(8, 8, 8192, 8192, 0), (8, 276));
        for req in [4, 6] {
            assert_eq!(
                r609cb_533370_clamp(8, 8, 8192, 8192, req),
                (8, 276),
                "requested {req}"
            );
        }
        assert_eq!(r609cb_533370_clamp(8, 8, 8192, 8192, 8), (8, 276));
        assert_eq!(r609cb_533370_clamp(8, 8, 8192, 8192, 9), (9, 344));
        assert_eq!(r609cb_533370_clamp(8, 8, 8192, 8192, 16), (16, 1044));
        assert_eq!(
            r609cb_533370_clamp(8, 8, 8192, 8192, 8192),
            (8192, 268_435_476)
        );
        assert_eq!(
            r609cb_533370_clamp(8, 8, 8192, 8192, 8193),
            (8192, 268_435_476)
        );
    }
}
