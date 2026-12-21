//! Round 607 Batch BJ -- dump-numeric alignment of eight more 3-caller helpers.
//!
//! Every numeric constant below was produced by `collect_observations_bj607.py`
//! (dump reads through `*.full.bin.ranges.json`) or by the Unicorn oracle in
//! that script, which executes the dumped x86-32 body against the same dump's
//! mapped memory.  Seven sparse snapshots were read: pairfinal, gstatecheck,
//! gstatecheck2, inputlive, inputlive2, dialog (Round594 capture A attempt6),
//! pause (Round595 capture C).
//!
//! | EA | body | dump observation |
//! |---|---|---|
//! | 0x00488C40 | 35 B | 7x8 live racer records (0x661D98 + 0xAD4*i) fields +12/+88 -> arithmetic shift sum, oracle returns match every bit pattern |
//! | 0x00576510 | 33 B | 7 dump 12-byte buffers at 0x005BA2FC: zero +2/+3, CRC16(whole buffer) -> big-endian word +2; ret = crc>>8 |
//! | 0x00576C20 | 33 B | same buffers, field +4/+5; pairfinal after=..dedb ret=0xDB, dialog after=0x170e ret=0x0E |
//! | 0x00575B40 | 30 B | 7/7 lock 0x5C79B0=0 + all 16 slots 0xA11EB0[0..16]=0 -> gate false, no call; forced slot[5]=0x5CD090 -> 5754D0(EAX=5,EDX=2,ECX=5) |
//! | 0x00471F70 | 29 B | 7/7 dword_68A224 != 0 (head pointer), dword_68A4B4 before=0 -> oracle returns head and writes cache=head |
//! | 0x00545520 | 29 B | dump allocator free-list (pool 0x9E6C4C -> sentinel +3 nodes): unlink node, word 0x40004246->0, 16/20 links repaired |
//! | 0x0040A4C0 | 28 B | 7x8 live driver records at 0x7C4D64+112*i: idx=[a1+108] -> 32-byte table entry 0x5ABC80+32*idx -> name pointer (7x8/7x8 ret match) |
//! | 0x004512C0 | 28 B | wrapper sets EAX=3 EDX=a1 -> sub_450D70; dump state table len=2 (5B0718[3]), caller dword1=1, handle 0x5C460C, recsize 8880; oracle ret 1, 0xff buffer ret 0 |
//!
//! No reference image, perceptual metric or parameter search is involved.
#![allow(dead_code)]

use crate::retail_dump_align606_bf::{r606bf_574a60, R606BF_574A60_TABLE};

pub const R607BJ_DUMP_ORDER: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub fn r607bj_fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash = 0xCBF2_9CE4_8422_2325u64;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01B3);
    }
    hash
}

pub const R607BJ_488C40_CODE: [u8; 35] = [
    0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x50, 0x0C,
    0xC1, 0xFA, 0x10, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x58, 0xC1, 0xF8, 0x10, 0x01, 0xD0, 0x89, 0xEC,
    0x5D, 0x5A, 0xC3,
];
pub const R607BJ_488C40_CODE_FNV1A64: u64 = 0x81F32B0826267177;
pub const R607BJ_488C40_CODE_SHA256: &str =
    "c5efe704988631b8ea3312e55346f3f11ec0becbfb8dacd7d3936e332300031d";

pub const R607BJ_576510_CODE: [u8; 33] = [
    0x51, 0x89, 0xC1, 0xC6, 0x40, 0x03, 0x00, 0x8A, 0x40, 0x03, 0x88, 0x41, 0x02, 0x89, 0xC8, 0xE8,
    0x3C, 0xE5, 0xFF, 0xFF, 0x89, 0xC2, 0xC1, 0xF8, 0x08, 0x88, 0x51, 0x03, 0x88, 0x41, 0x02, 0x59,
    0xC3,
];
pub const R607BJ_576510_CODE_FNV1A64: u64 = 0x9A7CE6371794447E;
pub const R607BJ_576510_CODE_SHA256: &str =
    "cfa44821cb2e87db829065a3764796f7813231b6adc44992d25349f47809dab4";

pub const R607BJ_576C20_CODE: [u8; 33] = [
    0x51, 0x89, 0xC1, 0xC6, 0x40, 0x05, 0x00, 0x8A, 0x40, 0x05, 0x88, 0x41, 0x04, 0x89, 0xC8, 0xE8,
    0x2C, 0xDE, 0xFF, 0xFF, 0x89, 0xC2, 0xC1, 0xF8, 0x08, 0x88, 0x51, 0x05, 0x88, 0x41, 0x04, 0x59,
    0xC3,
];
pub const R607BJ_576C20_CODE_FNV1A64: u64 = 0xC00C2E0B4A3173FB;
pub const R607BJ_576C20_CODE_SHA256: &str =
    "a704150bbb517c269bc9295673e4ed75fba23ecaf7f7702e8ef46d4d0449fcc8";

pub const R607BJ_575B40_CODE: [u8; 30] = [
    0x51, 0x89, 0xC1, 0xE8, 0x68, 0xFE, 0xFF, 0xFF, 0x85, 0xC0, 0x75, 0x02, 0x59, 0xC3, 0x52, 0xBA,
    0x02, 0x00, 0x00, 0x00, 0x89, 0xC8, 0xE8, 0x75, 0xF9, 0xFF, 0xFF, 0x5A, 0x59, 0xC3,
];
pub const R607BJ_575B40_CODE_FNV1A64: u64 = 0x6FE3E624FA1938ED;
pub const R607BJ_575B40_CODE_SHA256: &str =
    "1c7b08d73da837543395d0d3c3ac249971358f4396bde829b58205fcc0e69dab";

pub const R607BJ_471F70_CODE: [u8; 29] = [
    0x52, 0x55, 0x89, 0xE5, 0x8B, 0x15, 0x24, 0xA2, 0x68, 0x00, 0x85, 0xD2, 0x75, 0x04, 0x31, 0xC0,
    0xEB, 0x02, 0x89, 0xD0, 0x89, 0x15, 0xB4, 0xA4, 0x68, 0x00, 0x5D, 0x5A, 0xC3,
];
pub const R607BJ_471F70_CODE_FNV1A64: u64 = 0x9EC9F105A59334EB;
pub const R607BJ_471F70_CODE_SHA256: &str =
    "16fd63b9fe96bc6ec0ddd2895a2d603bf3ca67b7c565eb7d4c77d45e0a285df6";

pub const R607BJ_545520_CODE: [u8; 29] = [
    0x51, 0x8B, 0x42, 0x14, 0x8B, 0x4A, 0x10, 0x89, 0x48, 0x10, 0x89, 0x41, 0x14, 0x8A, 0x62, 0x03,
    0x66, 0xC7, 0x02, 0x00, 0x00, 0x80, 0xE4, 0xBF, 0x88, 0x62, 0x03, 0x59, 0xC3,
];
pub const R607BJ_545520_CODE_FNV1A64: u64 = 0x8285F6C0CBFFBE99;
pub const R607BJ_545520_CODE_SHA256: &str =
    "8060cf99b1b8d6e1d6204c1c9abdf031fd3f94ddc57ebdc31f15fb2b069a961c";

pub const R607BJ_40A4C0_CODE: [u8; 28] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x6C, 0xC1,
    0xE0, 0x05, 0x8B, 0x80, 0x80, 0xBC, 0x5A, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
];
pub const R607BJ_40A4C0_CODE_FNV1A64: u64 = 0xE1C6CE17FB23DB9E;
pub const R607BJ_40A4C0_CODE_SHA256: &str =
    "cd891785a04e5d53efb6de6d9ef8e506f699f138109e3faaf30d0db65a44fc96";

pub const R607BJ_4512C0_CODE: [u8; 28] = [
    0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x55, 0xFC, 0xB8, 0x03, 0x00,
    0x00, 0x00, 0xE8, 0x99, 0xFA, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
];
pub const R607BJ_4512C0_CODE_FNV1A64: u64 = 0x0346BFC6CC22364C;
pub const R607BJ_4512C0_CODE_SHA256: &str =
    "950556eb9f0c0838cc65cc09e2a8df9bb39bb7eb696ebb9839237648329b0e18";

pub const R607BJ_488C40_RACER_BASE: u32 = 0x00661D98;
pub const R607BJ_488C40_RACER_STRIDE: u32 = 0x0AD4;
pub const R607BJ_488C40_A12_BITS: [[u32; 8]; 7] = [
    [
        0x41049BF5, 0x40CA6F5E, 0x409AE14F, 0x40571A0F, 0x4011496F, 0x3FCE13D7, 0x3F7704F0,
        0x3F19A3F4,
    ],
    [
        0x4104D4AA, 0x40D62951, 0x409DF170, 0x4061C9CD, 0x4018B740, 0x3FCCADCB, 0x3F824E5A,
        0x3F219FBC,
    ],
    [
        0x4104D4AA, 0x40D3A53C, 0x409DF170, 0x4061C9CD, 0x401D5EA3, 0x3FCD6F4E, 0x3F824E5A,
        0x3F306646,
    ],
    [
        0x4104125C, 0x4064A571, 0x402CD4DF, 0x3FF37378, 0x3F94A10D, 0x3F6CFEC7, 0x3F208899,
        0x3F1D1220,
    ],
    [
        0x41040C1D, 0x405E0A65, 0x40334D67, 0x3FDC38F3, 0x3F96ECDF, 0x3F4202D8, 0x3F0A479F,
        0x3F1E2EEE,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x4104D4AA, 0x40D11D65, 0x40A07952, 0x4061C9CD, 0x401D5EA3, 0x3FCD6F4E, 0x3F8439D0,
        0x3F1DC8CE,
    ],
];
pub const R607BJ_488C40_A88_BITS: [[u32; 8]; 7] = [
    [
        0xAD716602, 0x39AC5FAF, 0xB795E334, 0x3982C232, 0xB7C8E089, 0x385A4C29, 0xB59726DF,
        0xB82D2718,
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
        0xABDB7DC0, 0x378F4D40, 0x390D0FDC, 0x38E05E1F, 0x38DF6761, 0x3808E53D, 0x38677A9F,
        0xB68ECF75,
    ],
    [
        0x2D54F3C8, 0xB6F7008D, 0x3915395D, 0xB72CFC51, 0x38217264, 0x38B3AFC5, 0xB74CB8F5,
        0xB461C632,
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
pub const R607BJ_488C40_ORACLE_RET: [[u32; 8]; 7] = [
    [
        0xFFFFEE75, 0x00007A76, 0xFFFFF82F, 0x000079D9, 0xFFFFF7D9, 0x00007828, 0xFFFFF50E,
        0xFFFFF746,
    ],
    [
        0x00004104, 0x000040D6, 0x0000409D, 0x00004061, 0x00004018, 0x00003FCC, 0x00003F82,
        0x00003F21,
    ],
    [
        0x00004104, 0x000040D3, 0x0000409D, 0x00004061, 0x0000401D, 0x00003FCD, 0x00003F82,
        0x00003F30,
    ],
    [
        0xFFFFECDF, 0x000077F3, 0x00007939, 0x000078D3, 0x00007873, 0x00007774, 0x00007787,
        0xFFFFF5AB,
    ],
    [
        0x00006E58, 0xFFFFF755, 0x00007948, 0xFFFFF708, 0x000077B7, 0x000077F5, 0xFFFFF656,
        0xFFFFF37F,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00004104, 0x000040D1, 0x000040A0, 0x00004061, 0x0000401D, 0x00003FCD, 0x00003F84,
        0x00003F1D,
    ],
];

pub const R607BJ_576510_INPUT: [[u8; 12]; 7] = [
    [
        0x5A, 0x49, 0x15, 0xBF, 0xBD, 0x1B, 0x4F, 0x3F, 0xA9, 0xDF, 0x96, 0x3D,
    ],
    [
        0x5A, 0x49, 0x15, 0xBF, 0xBD, 0x1B, 0x4F, 0x3F, 0xA9, 0xDF, 0x96, 0x3D,
    ],
    [
        0x5A, 0x49, 0x15, 0xBF, 0xBD, 0x1B, 0x4F, 0x3F, 0xA9, 0xDF, 0x96, 0x3D,
    ],
    [
        0x5A, 0x49, 0x15, 0xBF, 0xBD, 0x1B, 0x4F, 0x3F, 0xA9, 0xDF, 0x96, 0x3D,
    ],
    [
        0x5A, 0x49, 0x15, 0xBF, 0xBD, 0x1B, 0x4F, 0x3F, 0xA9, 0xDF, 0x96, 0x3D,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x80, 0x47, 0x00, 0x00, 0x00, 0x00,
    ],
    [
        0x5A, 0x49, 0x15, 0xBF, 0xBD, 0x1B, 0x4F, 0x3F, 0xA9, 0xDF, 0x96, 0x3D,
    ],
];
pub const R607BJ_576510_AFTER: [[u8; 12]; 7] = [
    [
        0x5A, 0x49, 0x85, 0xDA, 0xBD, 0x1B, 0x4F, 0x3F, 0xA9, 0xDF, 0x96, 0x3D,
    ],
    [
        0x5A, 0x49, 0x85, 0xDA, 0xBD, 0x1B, 0x4F, 0x3F, 0xA9, 0xDF, 0x96, 0x3D,
    ],
    [
        0x5A, 0x49, 0x85, 0xDA, 0xBD, 0x1B, 0x4F, 0x3F, 0xA9, 0xDF, 0x96, 0x3D,
    ],
    [
        0x5A, 0x49, 0x85, 0xDA, 0xBD, 0x1B, 0x4F, 0x3F, 0xA9, 0xDF, 0x96, 0x3D,
    ],
    [
        0x5A, 0x49, 0x85, 0xDA, 0xBD, 0x1B, 0x4F, 0x3F, 0xA9, 0xDF, 0x96, 0x3D,
    ],
    [
        0x00, 0x00, 0x0E, 0x17, 0x00, 0x00, 0x80, 0x47, 0x00, 0x00, 0x00, 0x00,
    ],
    [
        0x5A, 0x49, 0x85, 0xDA, 0xBD, 0x1B, 0x4F, 0x3F, 0xA9, 0xDF, 0x96, 0x3D,
    ],
];
pub const R607BJ_576510_RET: [u32; 7] = [
    0x00000085, 0x00000085, 0x00000085, 0x00000085, 0x00000085, 0x0000000E, 0x00000085,
];

pub const R607BJ_576510_WORD_AFTER: [u32; 7] = [
    0x0000DA85, 0x0000DA85, 0x0000DA85, 0x0000DA85, 0x0000DA85, 0x0000170E, 0x0000DA85,
];

pub const R607BJ_576C20_INPUT: [[u8; 12]; 7] = [
    [
        0x5A, 0x49, 0x15, 0xBF, 0xBD, 0x1B, 0x4F, 0x3F, 0xA9, 0xDF, 0x96, 0x3D,
    ],
    [
        0x5A, 0x49, 0x15, 0xBF, 0xBD, 0x1B, 0x4F, 0x3F, 0xA9, 0xDF, 0x96, 0x3D,
    ],
    [
        0x5A, 0x49, 0x15, 0xBF, 0xBD, 0x1B, 0x4F, 0x3F, 0xA9, 0xDF, 0x96, 0x3D,
    ],
    [
        0x5A, 0x49, 0x15, 0xBF, 0xBD, 0x1B, 0x4F, 0x3F, 0xA9, 0xDF, 0x96, 0x3D,
    ],
    [
        0x5A, 0x49, 0x15, 0xBF, 0xBD, 0x1B, 0x4F, 0x3F, 0xA9, 0xDF, 0x96, 0x3D,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x80, 0x47, 0x00, 0x00, 0x00, 0x00,
    ],
    [
        0x5A, 0x49, 0x15, 0xBF, 0xBD, 0x1B, 0x4F, 0x3F, 0xA9, 0xDF, 0x96, 0x3D,
    ],
];
pub const R607BJ_576C20_AFTER: [[u8; 12]; 7] = [
    [
        0x5A, 0x49, 0x15, 0xBF, 0xDB, 0xDE, 0x4F, 0x3F, 0xA9, 0xDF, 0x96, 0x3D,
    ],
    [
        0x5A, 0x49, 0x15, 0xBF, 0xDB, 0xDE, 0x4F, 0x3F, 0xA9, 0xDF, 0x96, 0x3D,
    ],
    [
        0x5A, 0x49, 0x15, 0xBF, 0xDB, 0xDE, 0x4F, 0x3F, 0xA9, 0xDF, 0x96, 0x3D,
    ],
    [
        0x5A, 0x49, 0x15, 0xBF, 0xDB, 0xDE, 0x4F, 0x3F, 0xA9, 0xDF, 0x96, 0x3D,
    ],
    [
        0x5A, 0x49, 0x15, 0xBF, 0xDB, 0xDE, 0x4F, 0x3F, 0xA9, 0xDF, 0x96, 0x3D,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x0E, 0x17, 0x80, 0x47, 0x00, 0x00, 0x00, 0x00,
    ],
    [
        0x5A, 0x49, 0x15, 0xBF, 0xDB, 0xDE, 0x4F, 0x3F, 0xA9, 0xDF, 0x96, 0x3D,
    ],
];
pub const R607BJ_576C20_RET: [u32; 7] = [
    0x000000DB, 0x000000DB, 0x000000DB, 0x000000DB, 0x000000DB, 0x0000000E, 0x000000DB,
];

pub const R607BJ_576C20_WORD_AFTER: [u32; 7] = [
    0x0000DEDB, 0x0000DEDB, 0x0000DEDB, 0x0000DEDB, 0x0000DEDB, 0x0000170E, 0x0000DEDB,
];

pub const R607BJ_575B40_SLOTS: [[u32; 16]; 7] = [
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000,
    ],
];
pub const R607BJ_575B40_LOCK_5C79B0: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

pub const R607BJ_575B40_DELAY_5C79AC: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

pub const R607BJ_575B40_FORCED_SLOT_INDEX: u32 = 5;
pub const R607BJ_575B40_FORCED_SLOT_VALUE: u32 = 0x005CD090;
pub const R607BJ_575B40_FORCED_EDX: u32 = 0x00000002;
pub const R607BJ_575B40_FORCED_EAX: u32 = 0x00000005;
pub const R607BJ_575B40_FORCED_ECX: u32 = 0x00000005;
pub const R607BJ_575B40_GATE_A1: [u32; 5] =
    [0x00000000, 0x00000001, 0x0000000F, 0x00000010, 0xFFFFFFFF];
pub const R607BJ_575B40_GATE_RET: [[u32; 5]; 7] = [
    [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000],
];
pub const R607BJ_471F70_G68A224: [u32; 7] = [
    0x052EF880, 0x0295F880, 0x02A0F880, 0x0297F880, 0x0295F880, 0x0295F880, 0x028DF880,
];

pub const R607BJ_471F70_G68A4B4_BEFORE: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

pub const R607BJ_471F70_ORACLE_RET: [u32; 7] = [
    0x052EF880, 0x0295F880, 0x02A0F880, 0x0297F880, 0x0295F880, 0x0295F880, 0x028DF880,
];

pub const R607BJ_471F70_G68A4B4_AFTER: [u32; 7] = [
    0x052EF880, 0x0295F880, 0x02A0F880, 0x0297F880, 0x0295F880, 0x0295F880, 0x028DF880,
];

pub const R607BJ_471F70_HEAD_FIRST8: [[u32; 8]; 7] = [
    [
        0x052F02B8, 0x00000029, 0x052EFC50, 0x052F0010, 0x20574D42, 0x0000354D, 0x00000000,
        0x00000000,
    ],
    [
        0x029602B8, 0x00000029, 0x0295FC50, 0x02960010, 0x20574D42, 0x0000354D, 0x00000000,
        0x00000000,
    ],
    [
        0x02A102B8, 0x00000029, 0x02A0FC50, 0x02A10010, 0x20574D42, 0x0000354D, 0x00000000,
        0x00000000,
    ],
    [
        0x029802B8, 0x00000029, 0x0297FC50, 0x02980010, 0x20574D42, 0x0000354D, 0x00000000,
        0x00000000,
    ],
    [
        0x029602B8, 0x00000029, 0x0295FC50, 0x02960010, 0x20574D42, 0x0000354D, 0x00000000,
        0x00000000,
    ],
    [
        0x029602B8, 0x00000029, 0x0295FC50, 0x02960010, 0x20574D42, 0x0000354D, 0x00000000,
        0x00000000,
    ],
    [
        0x028E02B8, 0x00000029, 0x028DFC50, 0x028E0010, 0x20574D42, 0x0000354D, 0x00000000,
        0x00000000,
    ],
];
pub const R607BJ_545520_POOL: [u32; 7] = [
    0x052E0040, 0x02950040, 0x02A00040, 0x02970040, 0x02950040, 0x02950040, 0x028D0040,
];
pub const R607BJ_545520_SENTINEL: [u32; 7] = [
    0x052E0050, 0x02950050, 0x02A00050, 0x02970050, 0x02950050, 0x02950050, 0x028D0050,
];
pub const R607BJ_545520_NODE_COUNT: [u32; 7] = [3, 3, 3, 3, 3, 1, 3];
pub const R607BJ_545520_NODES: [&[R607BJ545520Node]; 7] = [
    &[
        R607BJ545520Node {
            va: 0x05C345A8,
            word: 0x40004246,
            size: 0x00001558,
            link16: 0x06685AC0,
            link20: 0x052E0050,
        },
        R607BJ545520Node {
            va: 0x06685AC0,
            word: 0x40004246,
            size: 0x02B75628,
            link16: 0x091FB1B8,
            link20: 0x05C345A8,
        },
        R607BJ545520Node {
            va: 0x091FB1B8,
            word: 0x40004246,
            size: 0x000D84A0,
            link16: 0x052E0050,
            link20: 0x06685AC0,
        },
    ],
    &[
        R607BJ545520Node {
            va: 0x032A45A8,
            word: 0x40004246,
            size: 0x00001558,
            link16: 0x03CFC7F8,
            link20: 0x02950050,
        },
        R607BJ545520Node {
            va: 0x03CFC7F8,
            word: 0x40004246,
            size: 0x02B6E8F0,
            link16: 0x0686B1B8,
            link20: 0x032A45A8,
        },
        R607BJ545520Node {
            va: 0x0686B1B8,
            word: 0x40004246,
            size: 0x000D84A0,
            link16: 0x02950050,
            link20: 0x03CFC7F8,
        },
    ],
    &[
        R607BJ545520Node {
            va: 0x033545A8,
            word: 0x40004246,
            size: 0x00001558,
            link16: 0x03DAEE58,
            link20: 0x02A00050,
        },
        R607BJ545520Node {
            va: 0x03DAEE58,
            word: 0x40004246,
            size: 0x02B6C290,
            link16: 0x0691B1B8,
            link20: 0x033545A8,
        },
        R607BJ545520Node {
            va: 0x0691B1B8,
            word: 0x40004246,
            size: 0x000D84A0,
            link16: 0x02A00050,
            link20: 0x03DAEE58,
        },
    ],
    &[
        R607BJ545520Node {
            va: 0x032C45A8,
            word: 0x40004246,
            size: 0x00001558,
            link16: 0x03D15AC0,
            link20: 0x02970050,
        },
        R607BJ545520Node {
            va: 0x03D15AC0,
            word: 0x40004246,
            size: 0x02B75628,
            link16: 0x0688B1B8,
            link20: 0x032C45A8,
        },
        R607BJ545520Node {
            va: 0x0688B1B8,
            word: 0x40004246,
            size: 0x000D84A0,
            link16: 0x02970050,
            link20: 0x03D15AC0,
        },
    ],
    &[
        R607BJ545520Node {
            va: 0x032A45A8,
            word: 0x40004246,
            size: 0x00001558,
            link16: 0x03CFC528,
            link20: 0x02950050,
        },
        R607BJ545520Node {
            va: 0x03CFC528,
            word: 0x40004246,
            size: 0x02B6EBC0,
            link16: 0x0686B1B8,
            link20: 0x032A45A8,
        },
        R607BJ545520Node {
            va: 0x0686B1B8,
            word: 0x40004246,
            size: 0x000D84A0,
            link16: 0x02950050,
            link20: 0x03CFC528,
        },
    ],
    &[R607BJ545520Node {
        va: 0x0389D1B8,
        word: 0x40004246,
        size: 0x02F47AC8,
        link16: 0x02950050,
        link20: 0x02950050,
    }],
    &[
        R607BJ545520Node {
            va: 0x032245A8,
            word: 0x40004246,
            size: 0x00001558,
            link16: 0x03C7DA60,
            link20: 0x028D0050,
        },
        R607BJ545520Node {
            va: 0x03C7DA60,
            word: 0x40004246,
            size: 0x02B6D688,
            link16: 0x067EB1B8,
            link20: 0x032245A8,
        },
        R607BJ545520Node {
            va: 0x067EB1B8,
            word: 0x40004246,
            size: 0x000D84A0,
            link16: 0x028D0050,
            link20: 0x03C7DA60,
        },
    ],
];
pub const R607BJ_545520_FIRST: [R607BJ545520Case; 7] = [
    R607BJ545520Case {
        node: 0x05C345A8,
        link16: 0x06685AC0,
        link20: 0x052E0050,
        word_before: 0x40004246,
        word_after: 0x00000000,
        link16_slot20_after: 0x052E0050,
        link20_slot16_after: 0x06685AC0,
        ret: 0x052E0050,
        byte3_before: 0x40,
    },
    R607BJ545520Case {
        node: 0x032A45A8,
        link16: 0x03CFC7F8,
        link20: 0x02950050,
        word_before: 0x40004246,
        word_after: 0x00000000,
        link16_slot20_after: 0x02950050,
        link20_slot16_after: 0x03CFC7F8,
        ret: 0x02950050,
        byte3_before: 0x40,
    },
    R607BJ545520Case {
        node: 0x033545A8,
        link16: 0x03DAEE58,
        link20: 0x02A00050,
        word_before: 0x40004246,
        word_after: 0x00000000,
        link16_slot20_after: 0x02A00050,
        link20_slot16_after: 0x03DAEE58,
        ret: 0x02A00050,
        byte3_before: 0x40,
    },
    R607BJ545520Case {
        node: 0x032C45A8,
        link16: 0x03D15AC0,
        link20: 0x02970050,
        word_before: 0x40004246,
        word_after: 0x00000000,
        link16_slot20_after: 0x02970050,
        link20_slot16_after: 0x03D15AC0,
        ret: 0x02970050,
        byte3_before: 0x40,
    },
    R607BJ545520Case {
        node: 0x032A45A8,
        link16: 0x03CFC528,
        link20: 0x02950050,
        word_before: 0x40004246,
        word_after: 0x00000000,
        link16_slot20_after: 0x02950050,
        link20_slot16_after: 0x03CFC528,
        ret: 0x02950050,
        byte3_before: 0x40,
    },
    R607BJ545520Case {
        node: 0x0389D1B8,
        link16: 0x02950050,
        link20: 0x02950050,
        word_before: 0x40004246,
        word_after: 0x00000000,
        link16_slot20_after: 0x02950050,
        link20_slot16_after: 0x02950050,
        ret: 0x02950050,
        byte3_before: 0x40,
    },
    R607BJ545520Case {
        node: 0x032245A8,
        link16: 0x03C7DA60,
        link20: 0x028D0050,
        word_before: 0x40004246,
        word_after: 0x00000000,
        link16_slot20_after: 0x028D0050,
        link20_slot16_after: 0x03C7DA60,
        ret: 0x028D0050,
        byte3_before: 0x40,
    },
];
pub const R607BJ_40A4C0_OBJ_BASE: u32 = 0x007C4D64;
pub const R607BJ_40A4C0_OBJ_STRIDE: u32 = 112;
pub const R607BJ_40A4C0_IDX_OFFSET: u32 = 108;
pub const R607BJ_40A4C0_TABLE_BASE: u32 = 0x005ABC80;
pub const R607BJ_40A4C0_TABLE_STRIDE: u32 = 32;
pub const R607BJ_40A4C0_PTRS: [u32; 24] = [
    0x005912B7, 0x005912BB, 0x005912C2, 0x005912C9, 0x005912CF, 0x005912D6, 0x005912DC, 0x005912E3,
    0x005912EA, 0x005912F1, 0x005912F9, 0x005912FE, 0x00591304, 0x0059130C, 0x00591312, 0x00591319,
    0x00591321, 0x00591329, 0x00591330, 0x00591337, 0x0059133B, 0x00591343, 0x0059134B, 0x00591352,
];

pub const R607BJ_40A4C0_NAMES: [&str; 24] = [
    "Ace", "Scream", "Gotcha", "Bully", "Sleepy", "Bogey", "Wild 1", "Shield", "Smooth", "Trigger",
    "Blue", "Moose", "Blender", "Fancy", "Sterno", "DedBeat", "Ram Rod", "Gotcha", "Wild 1", "Ace",
    "LedFoot", "Muligan", "CUL8TR", "GO4GOLD",
];
pub const R607BJ_40A4C0_IDX: [[u32; 8]; 7] = [
    [
        0x00000000, 0x00000000, 0x00000005, 0x00000001, 0x00000003, 0x00000002, 0x00000004,
        0x00000006,
    ],
    [
        0x00000000, 0x00000006, 0x00000004, 0x00000005, 0x00000000, 0x00000003, 0x00000001,
        0x00000002,
    ],
    [
        0x00000000, 0x00000001, 0x00000000, 0x00000006, 0x00000002, 0x00000003, 0x00000004,
        0x00000005,
    ],
    [
        0x00000000, 0x00000000, 0x00000005, 0x00000001, 0x00000003, 0x00000002, 0x00000004,
        0x00000006,
    ],
    [
        0x00000000, 0x00000005, 0x00000003, 0x00000004, 0x00000006, 0x00000000, 0x00000001,
        0x00000002,
    ],
    [
        0x00000000, 0x00000005, 0x00000004, 0x00000006, 0x00000000, 0x00000002, 0x00000001,
        0x00000003,
    ],
    [
        0x00000000, 0x00000006, 0x00000003, 0x00000001, 0x00000004, 0x00000002, 0x00000005,
        0x00000000,
    ],
];
pub const R607BJ_40A4C0_ORACLE_RET: [[u32; 8]; 7] = [
    [
        0x005912B7, 0x005912B7, 0x005912D6, 0x005912BB, 0x005912C9, 0x005912C2, 0x005912CF,
        0x005912DC,
    ],
    [
        0x005912B7, 0x005912DC, 0x005912CF, 0x005912D6, 0x005912B7, 0x005912C9, 0x005912BB,
        0x005912C2,
    ],
    [
        0x005912B7, 0x005912BB, 0x005912B7, 0x005912DC, 0x005912C2, 0x005912C9, 0x005912CF,
        0x005912D6,
    ],
    [
        0x005912B7, 0x005912B7, 0x005912D6, 0x005912BB, 0x005912C9, 0x005912C2, 0x005912CF,
        0x005912DC,
    ],
    [
        0x005912B7, 0x005912D6, 0x005912C9, 0x005912CF, 0x005912DC, 0x005912B7, 0x005912BB,
        0x005912C2,
    ],
    [
        0x005912B7, 0x005912D6, 0x005912CF, 0x005912DC, 0x005912B7, 0x005912C2, 0x005912BB,
        0x005912C9,
    ],
    [
        0x005912B7, 0x005912DC, 0x005912C9, 0x005912BB, 0x005912CF, 0x005912C2, 0x005912D6,
        0x005912B7,
    ],
];
pub const R607BJ_4512C0_TABLE_INDEX: u32 = 3;
pub const R607BJ_4512C0_G_5B0718_3: [u32; 7] = [2, 2, 2, 2, 2, 2, 2];

pub const R607BJ_4512C0_G_5B07A0_3: [u32; 7] = [
    0x00679754, 0x00679754, 0x00679754, 0x00679754, 0x00679754, 0x00679754, 0x00679754,
];

pub const R607BJ_4512C0_G_7C4B80: [u32; 7] = [
    0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
];

pub const R607BJ_4512C0_G_7C4CE0: [u32; 7] = [
    0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
];

pub const R607BJ_4512C0_OFF_5B076C_3: [u32; 7] = [
    0x00679660, 0x00679660, 0x00679660, 0x00679660, 0x00679660, 0x00679660, 0x00679660,
];

pub const R607BJ_4512C0_HANDLE: [u32; 7] = [
    0x005C460C, 0x005C460C, 0x005C460C, 0x005C460C, 0x005C460C, 0x005C460C, 0x005C460C,
];

pub const R607BJ_4512C0_RECORD_SIZE: [u32; 7] = [8880, 8880, 8880, 8880, 8880, 8880, 8880];

pub const R607BJ_4512C0_FIRST_SLOT: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

pub const R607BJ_4512C0_NORMAL_RET: [u32; 7] = [
    0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
];

pub const R607BJ_4512C0_DIRECT_450D70_RET: [u32; 7] = [
    0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
];

pub const R607BJ_4512C0_FAST_DWORD1: [u32; 7] = [
    0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
];

pub const R607BJ_4512C0_FAST_RET: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

pub const R607BJ_4512C0_LIBC_SEQ: [&str; 6] =
    ["fseek", "fread", "fseek", "ftell", "fseek", "fwrite"];

// ===========================================================================
// sub_488C40 @ 0x00488C40 -- (signed)[a1+12]>>16 + [a1+88]>>16
// ===========================================================================
// 35 B: 52 55 89 e5 83 ec 04 89 45 fc 8b 45 fc 8b 50 0c c1 fa 10 ...
// The two shifts are SAR (arithmetic, signed), both addends are 16.16
// fixed-point dwords (the surrounding list-layout code at 0x48A170 /
// 0x48AB00 compares the result with screen-coordinate budgets).  The oracle was run
// on all 7 dumps x 8 racer records at 0x661D98+0xAD4*i with the real fields
// +12/+88, so it covers positive and negative fixed-point values.
pub fn r607bj_488c40(a12_bits: u32, a88_bits: u32) -> i32 {
    ((a12_bits as i32) >> 16) + ((a88_bits as i32) >> 16)
}

// ===========================================================================
// sub_576510 / sub_576C20 @ 0x00576510 / 0x00576C20 -- write 16-bit CRC fields
// ===========================================================================
// Both bodies: clear a 16-bit field, call sub_574A60(buf,len) (CRC16 with
// table 0x5C76A0, seed 0xFBEA), then store the CRC big-endian into the field
// and return crc>>8.  sub_576510 uses field +2/+3, sub_576C20 uses +4/+5.
// 7/7 dumps x 12-byte buffer at 0x005BA2FC (first qword 0xBF15495A,0x3F4F1BBD
// in 6 dumps; dialog has the all-zero template 0,0x47800000) were executed
// through the dumped body; every after-byte and return matched.
pub const R607BJ_576510_FIELD: usize = 2;
pub const R607BJ_576C20_FIELD: usize = 4;

fn r607bj_crc_field(buf: &mut [u8], len: usize, field: usize) -> i32 {
    assert!(field + 1 < len && len <= buf.len());
    buf[field + 1] = 0;
    buf[field] = buf[field + 1];
    let crc = r606bf_574a60(&buf[..len], &R606BF_574A60_TABLE);
    buf[field + 1] = (crc & 0xFF) as u8;
    buf[field] = (crc >> 8) as u8;
    (crc >> 8) as i32
}

pub fn r607bj_576510(buf: &mut [u8], len: usize) -> i32 {
    r607bj_crc_field(buf, len, R607BJ_576510_FIELD)
}

pub fn r607bj_576c20(buf: &mut [u8], len: usize) -> i32 {
    r607bj_crc_field(buf, len, R607BJ_576C20_FIELD)
}

// ===========================================================================
// sub_575B40 @ 0x00575B40 -- dispatch to COM slot writer when slot is live
// ===========================================================================
// 30 B: push ecx; mov ecx,eax; call 5759B0 (index<0x10 && A11EB0[index]!=0);
// test eax,eax; je done; mov edx,2; mov eax,ecx; call 5754D0(eax=a1,edx=2).
// All 7 dumps: 0x5C79B0=0, 0x5C79AC=0, A11EB0[0..16]=0 -> gate false for
// a1=0,1,15,16,0xFFFFFFFF (oracle returns EAX=0, no 5754D0 call).  Forcing
// slot[5]=0x5CD090 (a dump-live pointer) reaches the hook with EAX=5 EDX=2 ECX=5.
pub const R607BJ_575B40_SLOT_COUNT: u32 = 16;

pub fn r607bj_5759b0(index: u32, slots: &[u32; 16]) -> bool {
    index < R607BJ_575B40_SLOT_COUNT && slots[index as usize] != 0
}

pub fn r607bj_575b40(index: u32, slots: &[u32; 16]) -> Option<(u32, u32)> {
    if r607bj_5759b0(index, slots) {
        Some((index, 2))
    } else {
        None
    }
}

// ===========================================================================
// sub_471F70 @ 0x00471F70 -- list-head getter with cache write
// ===========================================================================
// 29 B: edx=dword_68A224; if edx!=0 eax=edx else eax=0; dword_68A4B4=edx.
// 7/7 dumps head is a non-zero heap pointer (0x52EF880 .. 0x28DF880) whose
// first 8 dwords are a self-consistent object (0x52EF880 -> 0x52F02B8, 0x29,
// 0x52EFC50, 0x52F0010, 0x20574D42, 0x354D, 0, 0); cache dword_68A4B4 is 0
// before the call.  Oracle returns the head and sets the cache to that head.
pub fn r607bj_471f70(head: u32) -> (u32, u32) {
    let result = if head != 0 { head } else { 0 };
    (result, head)
}

// ===========================================================================
// sub_545520 @ 0x00545520 -- unlink a block from the allocator free list
// ===========================================================================
// 29 B: eax=[edx+20], ecx=[edx+16]; [eax+16]=ecx; [ecx+20]=eax; ah=[edx+3];
// word[edx]=0; ah&=0xBF; [edx+3]=ah.  Return EAX keeps its upper 16 bits from
// [edx+20] but AH is replaced by byte3&0xBF and AL is [edx+20]&0xFF.
// The dump allocator (dword_9E6C4C -> pool 0x52E0040, sentinel 0x52E0050) has
// a real free list: 6 dumps 3 nodes (sizes 0x1558, 0x2b6..., 0xd84a0) and
// dialog 1 node.  Every node's word is 0x40004246 (magic 0x4246, bit 0x40 in
// byte3).  Oracle unlinking the first node: word -> 0, [link16+20]=link20,
// [link20+16]=link16, return EAX=link20-ah-zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R607BJ545520Node {
    pub va: u32,
    pub word: u32,
    pub size: u32,
    pub link16: u32,
    pub link20: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R607BJ545520Case {
    pub node: u32,
    pub link16: u32,
    pub link20: u32,
    pub word_before: u32,
    pub word_after: u32,
    pub link16_slot20_after: u32,
    pub link20_slot16_after: u32,
    pub ret: u32,
    pub byte3_before: u8,
}

pub fn r607bj_545520(link16: u32, link20: u32, byte3: u8) -> (u32, u32, u32, u8) {
    let new_byte3 = byte3 & 0xBF;
    let ret = (link20 & 0xFFFF_0000) | (u32::from(new_byte3) << 8) | (link20 & 0xFF);
    (link20, link16, ret, new_byte3)
}

// ===========================================================================
// sub_40A4C0 @ 0x0040A4C0 -- driver name pointer from the roster table
// ===========================================================================
// 28 B: mov eax,[eax+0x6c]; shl eax,5; mov eax,[eax+0x5ABC80].
// Six dumps contain eight driver records at 0x7C4D64+112*i (i=0..7) whose
// +108 dword is the roster index; 0x5ABC80 is a 24-entry table of 32-byte
// driver records whose first dword is a name pointer ("Ace", "Scream", ...,
// "GO4GOLD").  Oracle returned exactly table[idx] for all 56 observations.
pub fn r607bj_40a4c0(index: u32, name_ptrs: &[u32; 24]) -> u32 {
    name_ptrs[index as usize]
}

// ===========================================================================
// sub_4512C0 @ 0x004512C0 -- wrapper: sub_450D70(3, a1, a2)
// ===========================================================================
// 28 B: mov edx,[ebp-4] (a1); mov eax,3; call 0x450D70 (ECX left unchanged
// but sub_450D70 never reads ECX; its EDX argument is what its body forwards
// in EBX).  Observed dump state for the three callers' shared record:
// 5B0718[3]=2, 7C4B80=1, 7C4CE0=1, 5B07A0[3]=0x679754 (first slot 0),
// 5B076C[3]=0x679660 -> handle 0x5C460C, 5B0734[3]=8880 bytes.
// Oracle on the caller-shaped struct {1,1,-1}: return 1 with libc leaf
// sequence fseek,fread,fseek,ftell,fseek,fwrite, identical to calling
// sub_450D70 directly.  On a dump 0xff... buffer (dword1=-1) the early
// gate (table_len>1 && dword1<1) returns 0 without touching libc.
pub fn r607bj_4512c0_outcome(
    table_len: u32,
    caller_dword1: i32,
    first_slot_present: bool,
) -> Option<u32> {
    if table_len > 1 && caller_dword1 < 1 {
        return Some(0);
    }
    if !first_slot_present {
        return Some(1);
    }
    None
}

pub fn r607bj_4512c0_table_index() -> u32 {
    R607BJ_4512C0_TABLE_INDEX
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r607bj_code_pins_match_seven_dumps() {
        assert_eq!(
            r607bj_fnv1a64(&R607BJ_488C40_CODE),
            R607BJ_488C40_CODE_FNV1A64
        );
        assert_eq!(
            r607bj_fnv1a64(&R607BJ_576510_CODE),
            R607BJ_576510_CODE_FNV1A64
        );
        assert_eq!(
            r607bj_fnv1a64(&R607BJ_576C20_CODE),
            R607BJ_576C20_CODE_FNV1A64
        );
        assert_eq!(
            r607bj_fnv1a64(&R607BJ_575B40_CODE),
            R607BJ_575B40_CODE_FNV1A64
        );
        assert_eq!(
            r607bj_fnv1a64(&R607BJ_471F70_CODE),
            R607BJ_471F70_CODE_FNV1A64
        );
        assert_eq!(
            r607bj_fnv1a64(&R607BJ_545520_CODE),
            R607BJ_545520_CODE_FNV1A64
        );
        assert_eq!(
            r607bj_fnv1a64(&R607BJ_40A4C0_CODE),
            R607BJ_40A4C0_CODE_FNV1A64
        );
        assert_eq!(
            r607bj_fnv1a64(&R607BJ_4512C0_CODE),
            R607BJ_4512C0_CODE_FNV1A64
        );
        assert_eq!(R607BJ_488C40_CODE.len(), 35);
        assert_eq!(R607BJ_576510_CODE.len(), 33);
        assert_eq!(R607BJ_576C20_CODE.len(), 33);
        assert_eq!(R607BJ_575B40_CODE.len(), 30);
        assert_eq!(R607BJ_471F70_CODE.len(), 29);
        assert_eq!(R607BJ_545520_CODE.len(), 29);
        assert_eq!(R607BJ_40A4C0_CODE.len(), 28);
        assert_eq!(R607BJ_4512C0_CODE.len(), 28);
        assert_eq!(R607BJ_488C40_CODE[0..4], [0x52, 0x55, 0x89, 0xE5]);
        assert_eq!(R607BJ_471F70_CODE[0..2], [0x52, 0x55]);
        assert_eq!(R607BJ_4512C0_CODE[0..2], [0x52, 0x55]);
        assert_eq!(R607BJ_40A4C0_CODE[0..2], [0x55, 0x89]);
        assert_eq!(R607BJ_DUMP_ORDER.len(), 7);
    }

    #[test]
    fn r607bj_488c40_matches_dump_racer_fixed_point_fields() {
        let mut saw_negative = 0;
        let mut saw_positive = 0;
        for d in 0..7 {
            for i in 0..8 {
                let got = r607bj_488c40(R607BJ_488C40_A12_BITS[d][i], R607BJ_488C40_A88_BITS[d][i]);
                assert_eq!(
                    got as u32, R607BJ_488C40_ORACLE_RET[d][i],
                    "dump {d} racer {i}"
                );
                if got < 0 {
                    saw_negative += 1;
                } else {
                    saw_positive += 1;
                }
            }
        }
        assert_eq!(saw_negative + saw_positive, 56);
        assert!(saw_negative > 0 && saw_positive > 0);
        // sar, not shr: the high half of 0x80000000 is -32768.
        assert_eq!(r607bj_488c40(0x8000_0000, 0), -32768);
        assert_eq!(r607bj_488c40(0x8000_0000, 0x8000_0000), -65536);
        assert_eq!(r607bj_488c40(0x7FFF_FFFF, 0x7FFF_FFFF), 65534);
        assert_eq!(r607bj_488c40(0xFFFF_0000, 0), -1);
        assert_eq!(r607bj_488c40(0x0001_0000, 0x0002_0000), 3);
    }

    #[test]
    fn r607bj_crc_fields_match_dump_buffers() {
        for d in 0..7 {
            let mut b = R607BJ_576510_INPUT[d];
            let ret = r607bj_576510(&mut b, 12);
            assert_eq!(b, R607BJ_576510_AFTER[d], "576510 dump {d}");
            assert_eq!(ret as u32, R607BJ_576510_RET[d]);
            // The CRC word is stored big-endian: byte[2]=crc>>8, byte[3]=crc&0xFF.
            // R607BJ_576510_WORD_AFTER is the same dump bytes read little-endian.
            let be = u32::from(u16::from_be_bytes([b[2], b[3]]));
            assert_eq!(be, (ret as u32) << 8 | u32::from(b[3]));
            assert_eq!(
                u32::from(u16::from_le_bytes([b[2], b[3]])),
                R607BJ_576510_WORD_AFTER[d]
            );
            assert_eq!(ret as u32, be >> 8);

            let mut b = R607BJ_576C20_INPUT[d];
            let ret = r607bj_576c20(&mut b, 12);
            assert_eq!(b, R607BJ_576C20_AFTER[d], "576C20 dump {d}");
            assert_eq!(ret as u32, R607BJ_576C20_RET[d]);
            let be = u32::from(u16::from_be_bytes([b[4], b[5]]));
            assert_eq!(be, (ret as u32) << 8 | u32::from(b[5]));
            assert_eq!(
                u32::from(u16::from_le_bytes([b[4], b[5]])),
                R607BJ_576C20_WORD_AFTER[d]
            );
            assert_eq!(ret as u32, be >> 8);
        }
        assert_eq!(R607BJ_576510_INPUT[0][0..4], [0x5A, 0x49, 0x15, 0xBF]);
        assert_eq!(R607BJ_576510_AFTER[0][0..4], [0x5A, 0x49, 0x85, 0xDA]);
        assert_eq!(R607BJ_576510_RET[0], 0x85);
        assert_eq!(R607BJ_576C20_AFTER[0][4..6], [0xDB, 0xDE]);
        assert_eq!(R607BJ_576C20_RET[0], 0xDB);
        assert_eq!(R607BJ_576510_AFTER[5][2..4], [0x0E, 0x17]);
        assert_eq!(R607BJ_576510_RET[5], 0x0E);
        assert_eq!(R607BJ_576C20_AFTER[5][4..6], [0x0E, 0x17]);
        assert_eq!(R607BJ_576C20_RET[5], 0x0E);
    }

    #[test]
    fn r607bj_575b40_gate_and_forced_call_match_dump_tables() {
        for d in 0..7 {
            assert_eq!(R607BJ_575B40_SLOTS[d], [0u32; 16]);
            assert_eq!(R607BJ_575B40_LOCK_5C79B0[d], 0);
            assert_eq!(R607BJ_575B40_DELAY_5C79AC[d], 0);
            for &a1 in &R607BJ_575B40_GATE_A1 {
                assert_eq!(r607bj_575b40(a1, &R607BJ_575B40_SLOTS[d]), None);
            }
            for k in 0..5 {
                assert_eq!(R607BJ_575B40_GATE_RET[d][k], 0);
            }
        }
        let mut forced = R607BJ_575B40_SLOTS[0];
        forced[R607BJ_575B40_FORCED_SLOT_INDEX as usize] = R607BJ_575B40_FORCED_SLOT_VALUE;
        assert_eq!(
            r607bj_575b40(R607BJ_575B40_FORCED_SLOT_INDEX, &forced),
            Some((5, 2))
        );
        assert_eq!(R607BJ_575B40_FORCED_EDX, 2);
        assert_eq!(R607BJ_575B40_FORCED_EAX, 5);
        assert_eq!(R607BJ_575B40_FORCED_ECX, 5);
        assert!(!r607bj_5759b0(16, &forced));
        assert!(!r607bj_5759b0(0xFFFF_FFFF, &forced));
    }

    #[test]
    fn r607bj_471f70_head_and_cache_match_seven_dumps() {
        for d in 0..7 {
            let head = R607BJ_471F70_G68A224[d];
            assert_ne!(head, 0);
            assert_eq!(head, R607BJ_471F70_ORACLE_RET[d]);
            assert_eq!(R607BJ_471F70_G68A4B4_BEFORE[d], 0);
            assert_eq!(R607BJ_471F70_G68A4B4_AFTER[d], head);
            assert_eq!(r607bj_471f70(head), (head, head));
            assert_eq!(R607BJ_471F70_HEAD_FIRST8[d][1], 0x29);
            assert_eq!(R607BJ_471F70_HEAD_FIRST8[d][4], 0x20574D42);
            assert_eq!(R607BJ_471F70_HEAD_FIRST8[d][5], 0x354D);
        }
        assert_eq!(R607BJ_471F70_G68A224[0], 0x052EF880);
        assert_eq!(R607BJ_471F70_G68A224[5], 0x0295F880);
        assert_eq!(r607bj_471f70(0), (0, 0));
    }

    #[test]
    fn r607bj_545520_unlinks_dumped_free_list_nodes() {
        for d in 0..7 {
            let nodes = R607BJ_545520_NODES[d];
            assert_eq!(nodes.len() as u32, R607BJ_545520_NODE_COUNT[d]);
            assert_eq!(R607BJ_545520_NODE_COUNT[d], if d == 5 { 1 } else { 3 });
            let sentinel = R607BJ_545520_SENTINEL[d];
            for i in 0..nodes.len() {
                assert_eq!(nodes[i].word, 0x4000_4246);
                let want16 = if i + 1 < nodes.len() {
                    nodes[i + 1].va
                } else {
                    sentinel
                };
                let want20 = if i > 0 { nodes[i - 1].va } else { sentinel };
                assert_eq!(nodes[i].link16, want16, "dump {d} node {i} +16");
                assert_eq!(nodes[i].link20, want20, "dump {d} node {i} +20");
            }
            let c = R607BJ_545520_FIRST[d];
            assert_eq!(c.byte3_before, 0x40);
            assert_eq!(c.word_before, 0x4000_4246);
            assert_eq!(c.word_after, 0);
            assert_eq!(c.link16_slot20_after, c.link20);
            assert_eq!(c.link20_slot16_after, c.link16);
            let (slot20, slot16, ret, byte3) = r607bj_545520(c.link16, c.link20, c.byte3_before);
            assert_eq!(slot20, c.link20);
            assert_eq!(slot16, c.link16);
            assert_eq!(ret, c.ret);
            assert_eq!(byte3, 0x00);
            assert_eq!(ret, c.link20);
        }
        assert_eq!(R607BJ_545520_POOL[0], 0x052E0040);
        assert_eq!(R607BJ_545520_SENTINEL[0], 0x052E0050);
        assert_eq!(R607BJ_545520_NODES[0][0].va, 0x05C345A8);
        assert_eq!(R607BJ_545520_NODES[0][0].size, 0x1558);
        assert_eq!(R607BJ_545520_NODES[5][0].link16, R607BJ_545520_SENTINEL[5]);
        assert_eq!(R607BJ_545520_NODES[5][0].link20, R607BJ_545520_SENTINEL[5]);
    }

    #[test]
    fn r607bj_40a4c0_driver_roster_matches_dump_objects() {
        assert_eq!(R607BJ_40A4C0_NAMES.len(), 24);
        assert_eq!(R607BJ_40A4C0_NAMES[0], "Ace");
        assert_eq!(R607BJ_40A4C0_NAMES[1], "Scream");
        assert_eq!(R607BJ_40A4C0_NAMES[6], "Wild 1");
        assert_eq!(R607BJ_40A4C0_NAMES[14], "Sterno");
        assert_eq!(R607BJ_40A4C0_NAMES[23], "GO4GOLD");
        assert_eq!(R607BJ_40A4C0_PTRS[0], 0x005912B7);
        assert_eq!(R607BJ_40A4C0_PTRS[1], 0x005912BB);
        assert_eq!(R607BJ_40A4C0_PTRS[6], 0x005912DC);
        assert_eq!(R607BJ_40A4C0_OBJ_BASE, 0x007C4D64);
        assert_eq!(
            R607BJ_40A4C0_OBJ_BASE + R607BJ_40A4C0_OBJ_STRIDE * 7 + R607BJ_40A4C0_IDX_OFFSET,
            0x007C5074 + 108
        );
        assert_eq!(
            R607BJ_40A4C0_TABLE_BASE + R607BJ_40A4C0_TABLE_STRIDE * 23,
            0x005ABF60
        );
        for d in 0..7 {
            for i in 0..8 {
                let idx = R607BJ_40A4C0_IDX[d][i];
                assert!(idx < 24, "dump {d} obj {i}");
                let got = r607bj_40a4c0(idx, &R607BJ_40A4C0_PTRS);
                assert_eq!(got, R607BJ_40A4C0_PTRS[idx as usize]);
                assert_eq!(got, R607BJ_40A4C0_ORACLE_RET[d][i], "dump {d} obj {i}");
            }
        }
        assert_eq!(R607BJ_40A4C0_IDX[0], [0, 0, 5, 1, 3, 2, 4, 6]);
        assert_eq!(R607BJ_40A4C0_IDX[1], [0, 6, 4, 5, 0, 3, 1, 2]);
        assert_eq!(R607BJ_40A4C0_IDX[6], [0, 6, 3, 1, 4, 2, 5, 0]);
    }

    #[test]
    fn r607bj_4512c0_wrapper_gate_matches_dump_state() {
        assert_eq!(r607bj_4512c0_table_index(), 3);
        for d in 0..7 {
            assert_eq!(R607BJ_4512C0_G_5B0718_3[d], 2);
            assert_eq!(R607BJ_4512C0_G_5B07A0_3[d], 0x00679754);
            assert_eq!(R607BJ_4512C0_G_7C4B80[d], 1);
            assert_eq!(R607BJ_4512C0_G_7C4CE0[d], 1);
            assert_eq!(R607BJ_4512C0_OFF_5B076C_3[d], 0x00679660);
            assert_eq!(R607BJ_4512C0_HANDLE[d], 0x005C460C);
            assert_eq!(R607BJ_4512C0_RECORD_SIZE[d], 8880);
            assert_eq!(R607BJ_4512C0_FIRST_SLOT[d], 0);
            assert_eq!(R607BJ_4512C0_NORMAL_RET[d], 1);
            assert_eq!(R607BJ_4512C0_DIRECT_450D70_RET[d], 1);
            assert_eq!(R607BJ_4512C0_FAST_DWORD1[d], 0xFFFF_FFFF);
            assert_eq!(R607BJ_4512C0_FAST_RET[d], 0);
            assert_eq!(
                r607bj_4512c0_outcome(
                    R607BJ_4512C0_G_5B0718_3[d],
                    R607BJ_4512C0_G_7C4CE0[d] as i32,
                    false
                ),
                Some(1)
            );
            assert_eq!(
                r607bj_4512c0_outcome(
                    R607BJ_4512C0_G_5B0718_3[d],
                    R607BJ_4512C0_FAST_DWORD1[d] as i32,
                    false
                ),
                Some(0)
            );
        }
        assert_eq!(r607bj_4512c0_outcome(2, 1, false), Some(1));
        assert_eq!(r607bj_4512c0_outcome(2, 0, false), Some(0));
        assert_eq!(r607bj_4512c0_outcome(2, -1, false), Some(0));
        assert_eq!(r607bj_4512c0_outcome(1, -1, false), Some(1));
        assert_eq!(r607bj_4512c0_outcome(2, 1, true), None);
        assert_eq!(
            R607BJ_4512C0_LIBC_SEQ,
            ["fseek", "fread", "fseek", "ftell", "fseek", "fwrite"]
        );
    }
}
