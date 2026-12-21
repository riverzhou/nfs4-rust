//! Round 607 Batch BI -- dump-numeric alignment of eight 3-caller helpers.
//!
//! Every constant below was read from the seven sparse read-only dumps through
//! their `.full.bin.ranges.json` sidecars (never by indexing full.bin with a
//! VA), or produced by the Unicorn oracle
//! `build/recon/agent_round607/batch_bi/oracle_bi607.py`, which executes the
//! dumped x86-32 body against that same dump's mapped memory.
//!
//! | EA | function | dump observation |
//! |---|---|---|
//! | 0x00475DF0 | `sub_475DF0` | 7 dumps x 23 cars x 8 dwords of car+0x39C (car 0 = 120000/24000/30000/48000/0x3F666666/0x3F352D5A/0x4018F5C3/0) |
//! | 0x00526D90 | `sub_526D90` | 7/7 0x87F364 eight slot flags all 0; oracle clears slot and returns 80*a1 |
//! | 0x0053B000 | `sub_53B000` | 7/7 dword_8AF08C=0x8AF088, *0x8AF088=0; callers pass EAX=1,2,0; only 0..=2 write |
//! | 0x0056A898 | `sub_56A898` | 7 dump strings at 0x7C4EB4 + cget_string_ 0x54D9C0; width/EOF flag matrix |
//! | 0x0057C7C0 | `sub_57C7C0` | 7 dumps x 32 channels at 0x9EF3C4: volume top byte=64 (dialog 15 zero), pan=0; split probes |
//! | 0x00480130 | `sub_480130` | 7/7 0x726C28[0..9]=0 -> 1, [10..14]=0x42FF0000..,1 -> 0 |
//! | 0x004B9260 | `sub_4B9260` | 7/7 car +0x5E/0x8C/0x8E/0x94/0x96 = 0, 0x729284=1 (6 dumps) -> -41, dialog (0) -> -15 |
//! | 0x00546BE0 | `sub_546BE0` | 7/7 0x5C3A28=0x5C3A2C=0x546BB0, 0x5C5FDC=0, 0x9EED30=0, 0x5C5F88=0x560B04; exit import 0x761A6A20 / 0x76736A20 |
//!
//! No reference image, perceptual metric or parameter search is involved.
#![allow(dead_code)]

pub const R607BI_DUMP_ORDER: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub fn r607bi_fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

pub const R607BI_475DF0_CODE: [u8; 42] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x8B, 0x45, 0xF4, 0xE8,
    0xEC, 0xD6, 0xFF, 0xFF, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xF8, 0xC1, 0xE0, 0x02, 0x03, 0x45, 0xFC,
    0x8B, 0x80, 0x9C, 0x03, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
];
pub const R607BI_475DF0_CODE_FNV1A64: u64 = 0xd918597ed466d461;

pub const R607BI_526D90_CODE: [u8; 38] = [
    0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x55, 0xFC, 0x8D, 0x04, 0x95,
    0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1, 0xE0, 0x04, 0x31, 0xD2, 0x89, 0x90, 0x64, 0xF3, 0x87,
    0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
];
pub const R607BI_526D90_CODE_FNV1A64: u64 = 0x317949150eb93fb4;

pub const R607BI_53B000_CODE: [u8; 38] = [
    0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x7C, 0x11,
    0x83, 0x7D, 0xFC, 0x03, 0x7D, 0x0B, 0x8B, 0x15, 0x8C, 0xF0, 0x8A, 0x00, 0x8B, 0x45, 0xFC, 0x89,
    0x02, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
];
pub const R607BI_53B000_CODE_FNV1A64: u64 = 0xfefe19c1e8f99b29;

pub const R607BI_56A898_CODE: [u8; 38] = [
    0x53, 0x52, 0x89, 0xC2, 0x8B, 0x40, 0x0C, 0x8D, 0x58, 0xFF, 0x89, 0x5A, 0x0C, 0x85, 0xC0, 0x74,
    0x0D, 0x89, 0xD0, 0xE8, 0xF0, 0xF0, 0xFF, 0xFF, 0xF6, 0x42, 0x10, 0x02, 0x74, 0x05, 0xB8, 0xFF,
    0xFF, 0xFF, 0xFF, 0x5A, 0x5B, 0xC3,
];
pub const R607BI_56A898_CODE_FNV1A64: u64 = 0x8a15f55ec5f8674f;

pub const R607BI_57C7C0_CODE: [u8; 38] = [
    0x89, 0x13, 0x89, 0x11, 0x83, 0xF8, 0x40, 0x74, 0x0A, 0x7D, 0x09, 0x0F, 0xAF, 0xC2, 0xC1, 0xF8,
    0x06, 0x89, 0x01, 0xC3, 0xB9, 0x7F, 0x00, 0x00, 0x00, 0x29, 0xC1, 0x89, 0xC8, 0x0F, 0xAF, 0xC2,
    0xC1, 0xF8, 0x06, 0x89, 0x03, 0xC3,
];
pub const R607BI_57C7C0_CODE_FNV1A64: u64 = 0x4f097503c5089867;

pub const R607BI_480130_CODE: [u8; 37] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x83, 0x3C, 0x85, 0x28,
    0x6C, 0x72, 0x00, 0x00, 0x75, 0x09, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3, 0x31,
    0xC0, 0x89, 0xEC, 0x5D, 0xC3,
];
pub const R607BI_480130_CODE_FNV1A64: u64 = 0x10dd8d58c56d3a05;

pub const R607BI_4B9260_CODE: [u8; 37] = [
    0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xE8, 0x5E, 0xFF,
    0xFF, 0xFF, 0x89, 0xC2, 0x8B, 0x45, 0xFC, 0xE8, 0xF4, 0xFE, 0xFF, 0xFF, 0x29, 0xC2, 0x89, 0xD0,
    0x89, 0xEC, 0x5D, 0x5A, 0xC3,
];
pub const R607BI_4B9260_CODE_FNV1A64: u64 = 0xe160651a211c778e;

pub const R607BI_546BE0_CODE: [u8; 37] = [
    0x52, 0x89, 0xC2, 0xFF, 0x15, 0x28, 0x3A, 0x5C, 0x00, 0xFF, 0x15, 0x2C, 0x3A, 0x5C, 0x00, 0x83,
    0x3D, 0xDC, 0x5F, 0x5C, 0x00, 0x00, 0x74, 0x06, 0xFF, 0x15, 0xDC, 0x5F, 0x5C, 0x00, 0x89, 0xD0,
    0xE9, 0x97, 0xA1, 0x01, 0x00,
];
pub const R607BI_546BE0_CODE_FNV1A64: u64 = 0x006f53b7ed22acb7;

/// car+0x39C..+0x3BC (8 dwords) for the 23 non-null entries of 0x68A094;
/// identical in all seven dumps (pairfinal indices 0..=22).
pub const R607BI_CAR_STAT_TABLE: [[u32; 8]; 23] = [
    [
        0x0001D4C0, 0x00005DC0, 0x00007530, 0x0000BB80, 0x3F666666, 0x3F352D5A, 0x4018F5C3,
        0x00000000,
    ],
    [
        0x00004E20, 0x00001770, 0x00001388, 0x00001F40, 0x3F5EB852, 0x3F1BF830, 0x40000000,
        0x00000000,
    ],
    [
        0x00013880, 0x00003E80, 0x00004E20, 0x00007D00, 0x3F666666, 0x3F2FA078, 0x401CCCCD,
        0x00000000,
    ],
    [
        0x00030D40, 0x00007530, 0x0000EA60, 0x000186A0, 0x3F733333, 0x3F266666, 0x40126F03,
        0x00000200,
    ],
    [
        0x00007530, 0x00001194, 0x00001194, 0x00001D4C, 0x3F666666, 0x3F2FA078, 0x401CCCCD,
        0x00000000,
    ],
    [
        0x0000C350, 0x00002710, 0x000030D4, 0x00004E20, 0x3F800000, 0x3F245AD0, 0x4011EB85,
        0x00000000,
    ],
    [
        0x000249F0, 0x000057E4, 0x00003A98, 0x00007530, 0x3F801ED4, 0x3F228F5C, 0x40118A32,
        0x00000000,
    ],
    [
        0x00036EE8, 0x000083D6, 0x0000DBBA, 0x00015F90, 0x3F733332, 0x3F0CCCCD, 0x4016004B,
        0x00000100,
    ],
    [
        0x00009C40, 0x00001F40, 0x00002710, 0x00003E80, 0x3F7FFFFF, 0x3F2C7631, 0x401851EC,
        0x00000001,
    ],
    [
        0x000C3500, 0x00009C40, 0x0000EA60, 0x00015F90, 0x3F88F5C3, 0x3F11C7E3, 0x400851EC,
        0x00000000,
    ],
    [
        0x00030D40, 0x00007530, 0x0000C350, 0x00013880, 0x3F7FFFFF, 0x3F210C51, 0x400F0A3D,
        0x00000100,
    ],
    [
        0x0007A120, 0x00001388, 0x00000BB8, 0x00001B58, 0x3F733333, 0x3F2479A8, 0x401D70A5,
        0x00000100,
    ],
    [
        0x0007A120, 0x00001388, 0x00000BB8, 0x00001B58, 0x3F7FFFFF, 0x3F1AB368, 0x401B4396,
        0x00000100,
    ],
    [
        0x00004E20, 0x00001450, 0x00000FA0, 0x00001770, 0x3F5C28F6, 0x3F200000, 0x3FFFC0D9,
        0x00000000,
    ],
    [
        0x00006978, 0x00000FD2, 0x00000FD2, 0x00001A5E, 0x3F666666, 0x3F2E4FA0, 0x401CCCCD,
        0x00000000,
    ],
    [
        0x0002AB98, 0x0000668A, 0x0000AAE6, 0x00011170, 0x3F733333, 0x3F266666, 0x40124C1E,
        0x00000200,
    ],
    [
        0x0000C350, 0x00001388, 0x00000BB8, 0x00001B58, 0x3F70A3D7, 0x3F428F5C, 0x4019064D,
        0x00000000,
    ],
    [
        0x0000C350, 0x00001388, 0x00000BB8, 0x00001B58, 0x3F666666, 0x3F3CC099, 0x401CCCCD,
        0x00000000,
    ],
    [
        0x0000C350, 0x00001388, 0x00000BB8, 0x00001B58, 0x3F6F5C29, 0x3F342458, 0x40120C4A,
        0x00000000,
    ],
    [
        0x0000C350, 0x00001388, 0x00000BB8, 0x00001B58, 0x3F828F5C, 0x3F2A1D9F, 0x400F0A3E,
        0x00000100,
    ],
    [
        0x0000C350, 0x00001388, 0x00000BB8, 0x00001B58, 0x3F8956EA, 0x3F195601, 0x40088DB6,
        0x00000000,
    ],
    [
        0x0000C350, 0x00001388, 0x00000BB8, 0x00001B58, 0x3F733333, 0x3F2A3D72, 0x4008CD9E,
        0x00000200,
    ],
    [
        0x0000C350, 0x00001388, 0x00000BB8, 0x00001B58, 0x3FB766A3, 0x3FFE03F1, 0x40802320,
        0x00000000,
    ],
];
pub const R607BI_CAR_STAT_TABLE_FNV1A64: u64 = 0x105b950c2cf78cae;

/// 0x87F364[20*i] (the active flag of each of the eight 20-dword slots), all seven dumps.
pub const R607BI_87F364_FLAGS: [[u32; 8]; 7] = [
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
];
pub const R607BI_526D90_ORACLE_RETURNS: [u32; 4] = [0, 80, 160, 240];
pub const R607BI_526D90_ORACLE_SENTINEL: u32 = 0xDEADBEEF;
pub const R607BI_526D90_ORACLE_NEXT: u32 = 0xCAFEBABE;

/// dword_8AF08C in all seven dumps: pointer to dword_8AF088, whose value is 0.
pub const R607BI_8AF08C_PTR: u32 = 0x008AF088;
pub const R607BI_8AF088_VALUE: u32 = 0;
/// EAX values the three callers load before calling 0x53B000 (0x514F3D/0x5155BF/0x51629A).
pub const R607BI_53B000_CALLSITE_EAX: [i32; 3] = [1, 2, 0];

/// NUL-terminated strings at 0x7C4EB4 in dump order (cget_string_ source).
pub const R607BI_56A898_TEXT: [&str; 7] = [
    "Scream", "Bogey", "Wild 1", "Scream", "Sleepy", "Wild 1", "Scream",
];
pub const R607BI_56A898_FIRST: [i32; 7] = [83, 66, 87, 83, 83, 87, 83];
pub const R607BI_56A898_SEQ_WIDTH4: [[i32; 6]; 7] = [
    [83, 99, 114, 101, -1, 97],
    [66, 111, 103, 101, -1, 121],
    [87, 105, 108, 100, -1, 32],
    [83, 99, 114, 101, -1, 97],
    [83, 108, 101, 101, -1, 112],
    [87, 105, 108, 100, -1, 32],
    [83, 99, 114, 101, -1, 97],
];
pub const R607BI_56A898_STR_BEFORE: u32 = 0x007C4EB4;

/// 0x9EF3C4 + 100*i: byte 0 top byte = volume, byte 0x2A top byte = pan (32 channels).
pub const R607BI_9EF3C4_VOLUMES: [[u8; 32]; 7] = [
    [
        64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64,
        64, 64, 64, 64, 64, 64, 64, 64, 64,
    ],
    [
        64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64,
        64, 64, 64, 64, 64, 64, 64, 64, 64,
    ],
    [
        64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64,
        64, 64, 64, 64, 64, 64, 64, 64, 64,
    ],
    [
        64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64,
        64, 64, 64, 64, 64, 64, 64, 64, 64,
    ],
    [
        64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64,
        64, 64, 64, 64, 64, 64, 64, 64, 64,
    ],
    [
        64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0,
    ],
    [
        64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64,
        64, 64, 64, 64, 64, 64, 64, 64, 64,
    ],
];
pub const R607BI_9EF3C4_PANS: [[u8; 32]; 7] = [
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0,
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0,
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0,
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0,
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0,
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0,
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0,
    ],
];
/// (volume, pan, ret, out_ecx_a3, out_ebx_a4) oracle probes for 0x57C7C0.
pub const R607BI_57C7C0_PROBES: [[i32; 5]; 11] = [
    [64, 0, 64, 0, 0],
    [64, 100, 64, 100, 100],
    [0, 100, 0, 0, 100],
    [32, 100, 50, 50, 100],
    [96, 100, 48, 100, 48],
    [127, 100, 0, 100, 0],
    [63, 100, 98, 98, 100],
    [65, 100, 96, 100, 96],
    [64, 127, 64, 127, 127],
    [1, 100, 1, 1, 100],
    [126, 100, 1, 100, 1],
];

/// 0x726C28[0..50]; identical in all seven dumps; dword_726CF0 = 5.
pub const R607BI_726C28: [u32; 50] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x42FF0000, 0x43610000, 0x43B04000, 0x43CF8000, 0x00000001, 0x00000002,
    0x00000003, 0x00000004, 0x00000005, 0x00000006, 0x00000011, 0x00000009, 0x0000000B, 0x0000000A,
    0x0000000C, 0x0000000D, 0x0000000E, 0x0000000F, 0x00000010, 0x000000FF, 0x012700BB, 0x00110042,
    0x012700D9, 0x0011003F, 0x012700F7, 0x00110035, 0x01270115, 0x00110043, 0x01270133, 0x00110028,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000,
];
pub const R607BI_480130_ORACLE_RETS: [u32; 15] = [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0];

/// 0x729284 per dump (global selector of the 4B91D0/4B9170 branch).
pub const R607BI_729284: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
pub const R607BI_4B9260_ORACLE_DUMP: [i32; 7] = [-41, -41, -41, -41, -41, -15, -41];
pub const R607BI_4B9260_ORACLE_PROBES: [i32; 3] = [-36, -54, -10];

/// 0x5C3A28, 0x5C3A2C, 0x5C5FDC, 0x5C5F94, 0x5C5F88, 0x9EED30 per dump.
pub const R607BI_EXIT_PTRS: [[u32; 6]; 7] = [
    [
        0x00546BB0, 0x00546BB0, 0x00000000, 0x00000000, 0x00560B04, 0x00000000,
    ],
    [
        0x00546BB0, 0x00546BB0, 0x00000000, 0x00000000, 0x00560B04, 0x00000000,
    ],
    [
        0x00546BB0, 0x00546BB0, 0x00000000, 0x00000000, 0x00560B04, 0x00000000,
    ],
    [
        0x00546BB0, 0x00546BB0, 0x00000000, 0x00000000, 0x00560B04, 0x00000000,
    ],
    [
        0x00546BB0, 0x00546BB0, 0x00000000, 0x00000000, 0x00560B04, 0x00000000,
    ],
    [
        0x00546BB0, 0x00546BB0, 0x00000000, 0x00000000, 0x00560B04, 0x00000000,
    ],
    [
        0x00546BB0, 0x00546BB0, 0x00000000, 0x00000000, 0x00560B04, 0x00000000,
    ],
];
/// Per-dump IAT slot 0x58F4F8 (ExitProcess target).
pub const R607BI_EXIT_IMPORT: [u32; 7] = [
    0x761A6A20, 0x761A6A20, 0x761A6A20, 0x761A6A20, 0x761A6A20, 0x76736A20, 0x76736A20,
];

pub const R607BI_475DF0_CODE_SIZE: usize = 42;

// ---------------------------------------------------------------------------
// pure models
// ---------------------------------------------------------------------------

/// 0x00475DF0: sub_4734F0(a1) -> car pointer (a1 in 0..=0x31 and 0x68A094[a1] != 0),
/// then read the dword at car + 0x39C + 4*a2.  The null/out-of-range lazy-load
/// branch of sub_4734F0 was never taken in the dumps and is modelled as None.
pub fn r607bi_475df0_stat(car_stats: &[[u32; 8]], a1: i32, a2: i32) -> Option<u32> {
    if !(0..=0x31).contains(&a1) {
        return None;
    }
    let row = car_stats.get(a1 as usize)?;
    row.get(a2 as usize).copied()
}

/// 0x00526D90: slot = 20*a1; dword_87F364[slot] = 0; return 80*a1.
/// `slots` is the 8-slot x 20-dword array starting at 0x87F364.
pub fn r607bi_526d90_clear(slots: &mut [u32], a1: i32) -> i32 {
    let ret = 80i32.wrapping_mul(a1);
    if a1 >= 0 && (a1 as usize) < slots.len() / 20 {
        slots[20 * a1 as usize] = 0;
    }
    ret
}

/// 0x0053B000: signed 0 <= value < 3 writes `*cell = value`; always returns value.
pub fn r607bi_53b000(cell: &mut u32, value: i32) -> i32 {
    if (0..3).contains(&value) {
        *cell = value as u32;
    }
    value
}

/// 0x0056A898: field-width-decrementing character read.
/// width is decremented first; if the previous width was 0 the getter is not
/// called and -1 is returned (width wraps to -1).  Otherwise the getter is
/// called; if the getter set the EOF flag (bit 1 of flags) -1 is returned.
pub fn r607bi_56a898(width: &mut i32, flags: u8, get: impl FnOnce(&mut u8) -> i32) -> (i32, u8) {
    let old = *width;
    *width = old.wrapping_sub(1);
    if old == 0 {
        return (-1, flags);
    }
    let mut flags = flags;
    let ch = get(&mut flags);
    if flags & 2 != 0 {
        (-1, flags)
    } else {
        (ch, flags)
    }
}

/// cget_string_ (0x0054D9C0) model used by the 0x56A898 tests: read one byte at
/// `*pos`; on NUL set flags |= 2 and return -1.
pub fn r607bi_cget_string(text: &[u8], pos: &mut usize, flags: &mut u8) -> i32 {
    if *pos >= text.len() || text[*pos] == 0 {
        *flags |= 2;
        -1
    } else {
        let c = text[*pos];
        *pos += 1;
        i32::from(c)
    }
}

/// 0x0057C7C0: split `pan` by `vol` in 0..=127 (64 = centre, both outputs pan).
/// Returns (ret, ecx_out_a3, ebx_out_a4).
pub fn r607bi_57c7c0(vol: i32, pan: i32) -> (i32, i32, i32) {
    let mut a3 = pan;
    let mut a4 = pan;
    let ret;
    if vol == 64 {
        ret = vol;
    } else if vol >= 64 {
        let scaled = pan.wrapping_mul(127 - vol) >> 6;
        a4 = scaled;
        ret = scaled;
    } else {
        let scaled = pan.wrapping_mul(vol) >> 6;
        a3 = scaled;
        ret = scaled;
    }
    (ret, a3, a4)
}

/// 0x00480130: dword_726C28[a1] == 0.
pub fn r607bi_480130(table: &[u32], a1: usize) -> bool {
    table.get(a1).copied() == Some(0)
}

/// 0x004B91D0: the "end" coordinate of the bar (uses 0x729284 and word+0x5E).
pub fn r607bi_4b91d0(
    global_729284: u32,
    word5e: u16,
    f8c: u32,
    f8e: u32,
    f94: u32,
    f96: u32,
) -> i32 {
    if global_729284 != 0 {
        ((f8c as i32) >> 16) + ((f8e as i32) >> 16) - 29
    } else if word5e == 1 {
        ((f8c as i32) >> 16) + ((f8e as i32) >> 16) - 30
    } else {
        ((f94 as i32) >> 16) + ((f96 as i32) >> 16) - 7
    }
}

/// 0x004B9170: the "start" coordinate of the bar.
pub fn r607bi_4b9170(
    global_729284: u32,
    word5e: u16,
    f8c: u32,
    f8e: u32,
    f94: u32,
    f96: u32,
) -> i32 {
    let _ = f8e;
    let _ = f96;
    if global_729284 != 0 {
        ((f8c as i32) >> 16) + 12
    } else if word5e == 1 {
        ((f8c as i32) >> 16) + 29
    } else {
        ((f94 as i32) >> 16) + 8
    }
}

/// 0x004B9260: sub_4B91D0(a1) - sub_4B9170(a1) (EDX holds the first return,
/// EAX the second; `sub edx,eax; mov eax,edx`).
pub fn r607bi_4b9260(
    global_729284: u32,
    word5e: u16,
    f8c: u32,
    f8e: u32,
    f94: u32,
    f96: u32,
) -> i32 {
    r607bi_4b91d0(global_729284, word5e, f8c, f8e, f94, f96).wrapping_sub(r607bi_4b9170(
        global_729284,
        word5e,
        f8c,
        f8e,
        f94,
        f96,
    ))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R607bi546be0Step {
    PreExitA,
    PreExitB,
    PreExitC,
    CrtErrorMode,
    TerminateWith(i32, i32),
    Fini,
    RuntimeExit(i32, i32),
    ExitProcess(u32),
}

/// 0x00546BE0 control flow; `globals` = (5C3A28, 5C3A2C, 5C5FDC, 5C5F94, 5C5F88, 9EED30).
/// The tail is 0x560D9C; the actual ExitProcess target comes from IAT 0x58F4F8.
pub fn r607bi_546be0_path(globals: [u32; 6], exit_code: u32) -> Vec<R607bi546be0Step> {
    let mut steps = vec![R607bi546be0Step::PreExitA, R607bi546be0Step::PreExitB];
    if globals[2] != 0 {
        steps.push(R607bi546be0Step::PreExitC);
    }
    if globals[5] == 0 {
        steps.push(R607bi546be0Step::CrtErrorMode);
        steps.push(R607bi546be0Step::TerminateWith(0, 15));
        steps.push(R607bi546be0Step::Fini);
    } else if globals[3] != 0 {
        steps.push(R607bi546be0Step::RuntimeExit(0, 255));
    }
    steps.push(R607bi546be0Step::ExitProcess(exit_code));
    steps
}

// ---------------------------------------------------------------------------
// tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r607bi_code_pins_match_seven_dump_hashes() {
        const PINS: [(&[u8], u64, usize); 8] = [
            (&R607BI_475DF0_CODE, R607BI_475DF0_CODE_FNV1A64, 42),
            (&R607BI_526D90_CODE, R607BI_526D90_CODE_FNV1A64, 38),
            (&R607BI_53B000_CODE, R607BI_53B000_CODE_FNV1A64, 38),
            (&R607BI_56A898_CODE, R607BI_56A898_CODE_FNV1A64, 38),
            (&R607BI_57C7C0_CODE, R607BI_57C7C0_CODE_FNV1A64, 38),
            (&R607BI_480130_CODE, R607BI_480130_CODE_FNV1A64, 37),
            (&R607BI_4B9260_CODE, R607BI_4B9260_CODE_FNV1A64, 37),
            (&R607BI_546BE0_CODE, R607BI_546BE0_CODE_FNV1A64, 37),
        ];
        for (code, want, size) in PINS {
            assert_eq!(code.len(), size);
            assert_eq!(r607bi_fnv1a64(code), want);
        }
    }

    #[test]
    fn r607bi_475df0_car_stat_getter_matches_dump_rows() {
        let flat: Vec<u8> = R607BI_CAR_STAT_TABLE
            .iter()
            .flat_map(|row| row.iter().flat_map(|v| v.to_le_bytes()))
            .collect();
        assert_eq!(r607bi_fnv1a64(&flat), R607BI_CAR_STAT_TABLE_FNV1A64);
        for (index, row) in R607BI_CAR_STAT_TABLE.iter().enumerate() {
            for (a2, want) in row.iter().enumerate() {
                assert_eq!(
                    r607bi_475df0_stat(&R607BI_CAR_STAT_TABLE, index as i32, a2 as i32),
                    Some(*want),
                    "car {index} a2 {a2}"
                );
            }
        }
        assert_eq!(
            r607bi_475df0_stat(&R607BI_CAR_STAT_TABLE, 0, 0),
            Some(120_000)
        );
        assert_eq!(
            r607bi_475df0_stat(&R607BI_CAR_STAT_TABLE, 0, 4),
            Some(0x3F66_6666)
        );
        assert_eq!(
            r607bi_475df0_stat(&R607BI_CAR_STAT_TABLE, 22, 6),
            Some(0x4080_2320)
        );
        assert_eq!(r607bi_475df0_stat(&R607BI_CAR_STAT_TABLE, 0, 7), Some(0));
        assert_eq!(r607bi_475df0_stat(&R607BI_CAR_STAT_TABLE, -1, 0), None);
        assert_eq!(r607bi_475df0_stat(&R607BI_CAR_STAT_TABLE, 50, 0), None);
        assert_eq!(r607bi_475df0_stat(&R607BI_CAR_STAT_TABLE, 0, 8), None);
    }

    #[test]
    fn r607bi_526d90_clears_dump_slot_and_returns_80_times_index() {
        for flags in R607BI_87F364_FLAGS {
            assert_eq!(flags, [0; 8], "all eight dump slot flags are 0");
        }
        let mut slots = [0u32; 160];
        for a1 in 0..8 {
            assert_eq!(r607bi_526d90_clear(&mut slots, a1), 80 * a1);
            assert_eq!(slots[20 * a1 as usize], 0);
        }
        for a1 in 0..4i32 {
            let mut probe = [0u32; 160];
            probe[20 * a1 as usize] = R607BI_526D90_ORACLE_SENTINEL;
            probe[20 * a1 as usize + 1] = R607BI_526D90_ORACLE_NEXT;
            let ret = r607bi_526d90_clear(&mut probe, a1);
            assert_eq!(ret as u32, R607BI_526D90_ORACLE_RETURNS[a1 as usize]);
            assert_eq!(probe[20 * a1 as usize], 0);
            assert_eq!(probe[20 * a1 as usize + 1], R607BI_526D90_ORACLE_NEXT);
        }
    }

    #[test]
    fn r607bi_53b000_writes_cell_only_for_0_1_2() {
        assert_eq!(R607BI_8AF08C_PTR, 0x008A_F088);
        assert_eq!(R607BI_8AF088_VALUE, 0);
        for value in R607BI_53B000_CALLSITE_EAX {
            let mut cell = R607BI_8AF088_VALUE;
            assert_eq!(r607bi_53b000(&mut cell, value), value);
            assert_eq!(cell, value as u32);
        }
        let cases: [(i32, bool, u32); 6] = [
            (-1, false, 0x1111_1111),
            (0, true, 0),
            (1, true, 1),
            (2, true, 2),
            (3, false, 0x1111_1111),
            (4, false, 0x1111_1111),
        ];
        for (value, writes, want) in cases {
            let mut cell = 0x1111_1111u32;
            assert_eq!(r607bi_53b000(&mut cell, value), value);
            assert_eq!(cell == 0x1111_1111, !writes);
            assert_eq!(cell, want);
        }
    }

    #[test]
    fn r607bi_56a898_width_decrement_matches_dump_string_stream() {
        for (di, text) in R607BI_56A898_TEXT.iter().enumerate() {
            let mut buf = text.as_bytes().to_vec();
            buf.push(0);
            // width -1 flags 0: getter runs, width becomes -2, first char returned.
            let mut width = -1i32;
            let mut pos = 0usize;
            let mut flags = 0u8;
            let (ret, nf) =
                r607bi_56a898(&mut width, flags, |f| r607bi_cget_string(&buf, &mut pos, f));
            assert_eq!(ret, R607BI_56A898_FIRST[di]);
            assert_eq!(width, -2);
            assert_eq!(nf, 0);
            assert_eq!(pos, 1);
            flags = nf;
            // flags bit 1: getter still consumes, but -1 is returned.
            let mut width = -1i32;
            let mut pos = 0usize;
            let mut flags = 2u8;
            let (ret, nf) =
                r607bi_56a898(&mut width, flags, |f| r607bi_cget_string(&buf, &mut pos, f));
            assert_eq!(ret, -1);
            assert_eq!(width, -2);
            assert_eq!(nf, 2);
            assert_eq!(pos, 1);
            // width 0: no getter call at all, width wraps to -1.
            let mut width = 0i32;
            let mut pos = 0usize;
            let (ret, _) = r607bi_56a898(&mut width, 0, |f| r607bi_cget_string(&buf, &mut pos, f));
            assert_eq!(ret, -1);
            assert_eq!(width, -1);
            assert_eq!(pos, 0);
            // flags 0x20 does not suppress the character.
            let mut width = -1i32;
            let mut pos = 0usize;
            let (ret, nf) =
                r607bi_56a898(&mut width, 0x20, |f| r607bi_cget_string(&buf, &mut pos, f));
            assert_eq!(ret, R607BI_56A898_FIRST[di]);
            assert_eq!(nf, 0x20);
            // six calls with width 4: 4 chars, -1 (no getter), next char.
            let mut width = 4i32;
            let mut pos = 0usize;
            let mut got = [0i32; 6];
            for slot in &mut got {
                let (ret, _) =
                    r607bi_56a898(&mut width, 0, |f| r607bi_cget_string(&buf, &mut pos, f));
                *slot = ret;
            }
            assert_eq!(got, R607BI_56A898_SEQ_WIDTH4[di], "dump {di}");
        }
        assert_eq!(R607BI_56A898_STR_BEFORE, 0x007C_4EB4);
    }

    #[test]
    fn r607bi_57c7c0_volume_split_matches_dump_channels_and_probes() {
        for (di, (vols, pans)) in R607BI_9EF3C4_VOLUMES
            .iter()
            .zip(R607BI_9EF3C4_PANS.iter())
            .enumerate()
        {
            for i in 0..32 {
                let (ret, a3, a4) = r607bi_57c7c0(i32::from(vols[i]), i32::from(pans[i]));
                assert_eq!(a3, i32::from(pans[i]));
                assert_eq!(a4, i32::from(pans[i]));
                assert_eq!(ret, i32::from(vols[i]));
                assert_eq!(
                    (ret, a3, a4),
                    (i32::from(vols[i]), 0, 0),
                    "dump {di} channel {i}"
                );
            }
        }
        for [vol, pan, ret, a3, a4] in R607BI_57C7C0_PROBES {
            assert_eq!(
                r607bi_57c7c0(vol, pan),
                (ret, a3, a4),
                "vol {vol} pan {pan}"
            );
        }
        assert_eq!(r607bi_57c7c0(32, 100), (50, 50, 100));
        assert_eq!(r607bi_57c7c0(96, 100), (48, 100, 48));
        assert_eq!(r607bi_57c7c0(64, 127), (64, 127, 127));
    }

    #[test]
    fn r607bi_480130_table_zero_gate_matches_dump() {
        for (i, want) in R607BI_480130_ORACLE_RETS.iter().enumerate() {
            assert_eq!(r607bi_480130(&R607BI_726C28, i), *want != 0, "index {i}");
        }
        for (i, value) in R607BI_726C28.iter().enumerate() {
            assert_eq!(r607bi_480130(&R607BI_726C28, i), *value == 0, "index {i}");
        }
        assert_eq!(R607BI_726C28[0..10], [0; 10]);
        assert_eq!(R607BI_726C28[10], 0x42FF_0000);
        assert_eq!(R607BI_726C28[14], 1);
        assert_eq!(R607BI_726C28[15], 2);
        assert_eq!(r607bi_480130(&R607BI_726C28, 15), false);
    }

    #[test]
    fn r607bi_4b9260_end_minus_start_matches_dump_cars_and_probes() {
        for (di, global) in R607BI_729284.iter().enumerate() {
            for _ in 0..23 {
                let ret = r607bi_4b9260(*global, 0, 0, 0, 0, 0);
                assert_eq!(ret, R607BI_4B9260_ORACLE_DUMP[di], "dump {di}");
            }
        }
        assert_eq!(r607bi_4b9260(1, 0, 0, 0, 0, 0), -41);
        assert_eq!(r607bi_4b9260(0, 0, 0, 0, 0, 0), -15);
        assert_eq!(
            r607bi_4b9260(1, 0, 0x000A_0003, 0x0005_0004, 0, 0),
            R607BI_4B9260_ORACLE_PROBES[0]
        );
        assert_eq!(
            r607bi_4b9260(0, 1, 0x000A_0003, 0x0005_0004, 0, 0),
            R607BI_4B9260_ORACLE_PROBES[1]
        );
        assert_eq!(
            r607bi_4b9260(0, 0, 0, 0, 0x000A_0003, 0x0005_0004),
            R607BI_4B9260_ORACLE_PROBES[2]
        );
    }

    #[test]
    fn r607bi_546be0_exit_path_matches_dump_globals_and_probes() {
        use R607bi546be0Step::*;
        for (di, g) in R607BI_EXIT_PTRS.iter().enumerate() {
            assert_eq!(g[0], 0x0054_6BB0);
            assert_eq!(g[1], 0x0054_6BB0);
            assert_eq!(g[2], 0);
            assert_eq!(g[3], 0);
            assert_eq!(g[4], 0x0056_0B04);
            assert_eq!(g[5], 0);
            let import = R607BI_EXIT_IMPORT[di];
            assert!(import == 0x761A_6A20 || import == 0x7673_6A20);
            for code in [0u32, 7, 0x1234] {
                assert_eq!(
                    r607bi_546be0_path(*g, code),
                    vec![
                        PreExitA,
                        PreExitB,
                        CrtErrorMode,
                        TerminateWith(0, 15),
                        Fini,
                        ExitProcess(code),
                    ]
                );
            }
        }
        let observed = R607BI_EXIT_PTRS[0];
        let mut with_cb = observed;
        with_cb[2] = 0x1002_0200;
        assert_eq!(
            r607bi_546be0_path(with_cb, 5),
            vec![
                PreExitA,
                PreExitB,
                PreExitC,
                CrtErrorMode,
                TerminateWith(0, 15),
                Fini,
                ExitProcess(5),
            ]
        );
        let mut runtime_mode = observed;
        runtime_mode[5] = 1;
        runtime_mode[3] = 0x1002_0210;
        assert_eq!(
            r607bi_546be0_path(runtime_mode, 9),
            vec![PreExitA, PreExitB, RuntimeExit(0, 255), ExitProcess(9)]
        );
        let mut runtime_no_cb = runtime_mode;
        runtime_no_cb[3] = 0;
        assert_eq!(
            r607bi_546be0_path(runtime_no_cb, 9),
            vec![PreExitA, PreExitB, ExitProcess(9)]
        );
    }
}
