//! Round 606 Batch BA -- dump-numeric alignment of eight 3-caller helpers.
//!
//! Every constant below was read from the seven sparse read-only dumps through
//! their `.full.bin.ranges.json` sidecars (never by indexing full.bin with a
//! VA), or produced by the Unicorn oracle
//! `build/recon/agent_round606/batch_ba/oracle_ba606.py`, which executes the
//! dumped x86-32 body against that same dump's mapped memory.
//!
//! | EA | function | dump observation |
//! |---|---|---|
//! | 0x00451930 | `sub_451930` | 7/7 name buffer 0x72B700 empty; 60 cache keys all 0xffffffff; 40-byte Players.CDB record template + flag gate |
//! | 0x0051A2C0 | `sub_51A2C0` | 7/7 record 0x853A10/0x853A30/0x853A70 forwarding; per-dump call trampoline ends `jmp 0x539E60` |
//! | 0x0054BDA0 | `sub_54BDA0` | dump BIGF headers -> 2; C0FB bytes -> 1; zero / EAGA dword -> 0 |
//! | 0x00401710 | `sub_401710` | 6 populated dumps x 8 racers (dialog racer_table all 0): candidate = speed_mps - 22.222401 (0x41B1C77A) -> all negative, cap stays 0; probes |
//! | 0x0053D630 | `sub_53D630` | 7 dumps x 23 live car keys -> 0x8B0068 / 0x8B0770 + 36*i + 8 |
//! | 0x00565774 | `sub_565774` | 7 dumps x 8 records: +4/+5 target, +6/+7 signed direction |
//! | 0x00451A10 | `sub_451A10` | 0x5B07D8 = [41,42,-1,-1,4,35,31,16]; 9 dump f32 values |
//! | 0x005706F0 | `sub_5706F0` | 54-byte EAGAME format at 0x5AAAE8; 4 dump 16-byte signatures -> 42 chars |
//!
//! No reference image, perceptual metric or parameter search is involved.
#![allow(dead_code)]

pub const R606BA_DUMP_ORDER: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub fn r606ba_fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

pub const R606BA_451930_CODE: [u8; 87] = [
    0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x34, 0x89, 0x45, 0xF4, 0x8D, 0x55, 0xCC, 0x8D, 0x45, 0xFC,
    0xE8, 0x5B, 0xFC, 0xFF, 0xFF, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x74, 0x32, 0x8B, 0x55,
    0xF4, 0x8D, 0x45, 0xD0, 0xE8, 0x27, 0x5C, 0x0F, 0x00, 0x85, 0xC0, 0x75, 0x16, 0x8D, 0x45, 0xCC,
    0xE8, 0x3B, 0x09, 0x00, 0x00, 0x85, 0xC0, 0x75, 0x0A, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC,
    0x5D, 0x5A, 0xC3, 0x8D, 0x55, 0xCC, 0x8D, 0x45, 0xFC, 0xE8, 0xD2, 0xFD, 0xFF, 0xFF, 0xEB, 0xC5,
    0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
];
pub const R606BA_451930_CODE_FNV1A64: u64 = 0x9c8b516c715f43f9;

pub const R606BA_51A2C0_CODE: [u8; 86] = [
    0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x89, 0x5D, 0xFC,
    0x8B, 0x45, 0xFC, 0x50, 0x8B, 0x45, 0xF8, 0x50, 0x8B, 0x45, 0xF4, 0x8B, 0x48, 0x0C, 0x8B, 0x5D,
    0xF4, 0x8B, 0x5B, 0x08, 0x8B, 0x55, 0xF4, 0x8B, 0x52, 0x04, 0x8B, 0x45, 0xF4, 0x8B, 0x00, 0xE8,
    0x0C, 0x5D, 0x7F, 0x00, 0x8B, 0x45, 0xF4, 0x8B, 0x48, 0x1C, 0x8B, 0x5D, 0xF4, 0x8B, 0x5B, 0x18,
    0x8B, 0x55, 0xF4, 0x8B, 0x52, 0x14, 0x8B, 0x45, 0xF4, 0x8B, 0x40, 0x10, 0xE8, 0x0F, 0xFE, 0xFF,
    0xFF, 0x89, 0xEC, 0x5D, 0x59, 0xC3,
];
pub const R606BA_51A2C0_CODE_FNV1A64: u64 = 0x3a8f7f136675cd99;
pub const R606BA_51A2C0_CODE_NORMALIZED_FNV1A64: u64 = 0xfad94f834fa3fee9;

pub const R606BA_54BDA0_CODE: [u8; 85] = [
    0x53, 0x51, 0x52, 0x89, 0xC2, 0xB9, 0x02, 0x00, 0x00, 0x00, 0x8B, 0x00, 0x0F, 0xC8, 0xF7, 0xD9,
    0x8D, 0x0C, 0xCD, 0x20, 0x00, 0x00, 0x00, 0xD3, 0xE8, 0x31, 0xDB, 0x3D, 0xFB, 0xC0, 0x00, 0x00,
    0x75, 0x0B, 0xBB, 0x01, 0x00, 0x00, 0x00, 0x89, 0xD8, 0x5A, 0x59, 0x5B, 0xC3, 0xB9, 0x04, 0x00,
    0x00, 0x00, 0x89, 0xD0, 0x8B, 0x00, 0x0F, 0xC8, 0xF7, 0xD9, 0x8D, 0x0C, 0xCD, 0x20, 0x00, 0x00,
    0x00, 0xD3, 0xE8, 0x3D, 0x46, 0x47, 0x49, 0x42, 0x75, 0xDD, 0xBB, 0x02, 0x00, 0x00, 0x00, 0x89,
    0xD8, 0x5A, 0x59, 0x5B, 0xC3,
];
pub const R606BA_54BDA0_CODE_FNV1A64: u64 = 0xe659dccebd02d597;

pub const R606BA_401710_CODE: [u8; 83] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x74, 0x40, 0x8B,
    0x45, 0xF8, 0x8B, 0x80, 0xF8, 0x00, 0x00, 0x00, 0xE8, 0xD3, 0xBE, 0x01, 0x00, 0x8B, 0x45, 0xF8,
    0xD8, 0xA8, 0x24, 0x08, 0x00, 0x00, 0xD9, 0x5D, 0xFC, 0xD9, 0x45, 0xFC, 0x8B, 0x45, 0xF8, 0x8B,
    0x80, 0xB4, 0x05, 0x00, 0x00, 0xD9, 0x40, 0x2C, 0xD8, 0xD1, 0xDF, 0xE0, 0x9E, 0x73, 0x02, 0xD9,
    0xC9, 0xDD, 0xC1, 0x8B, 0x45, 0xF8, 0x8B, 0x80, 0xB4, 0x05, 0x00, 0x00, 0xD9, 0x58, 0x2C, 0x89,
    0xEC, 0x5D, 0xC3,
];
pub const R606BA_401710_CODE_FNV1A64: u64 = 0x564debfba5c5ee32;

pub const R606BA_53D630_CODE: [u8; 83] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0xC7, 0x45, 0xF8, 0x68,
    0x00, 0x8B, 0x00, 0x83, 0x7D, 0xF0, 0x01, 0x75, 0x07, 0xC7, 0x45, 0xF8, 0x70, 0x07, 0x8B, 0x00,
    0x8B, 0x55, 0xF4, 0x8B, 0x45, 0xF0, 0xE8, 0x15, 0xFF, 0xFF, 0xFF, 0x89, 0x45, 0xFC, 0x83, 0x7D,
    0xFC, 0xFF, 0x74, 0x19, 0x8B, 0x55, 0xFC, 0x8D, 0x04, 0xD5, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0,
    0xC1, 0xE0, 0x02, 0x03, 0x45, 0xF8, 0x83, 0xC0, 0x08, 0x89, 0xEC, 0x5D, 0xC3, 0x31, 0xC0, 0x89,
    0xEC, 0x5D, 0xC3,
];
pub const R606BA_53D630_CODE_FNV1A64: u64 = 0x76346d315de0414f;

pub const R606BA_565774_CODE: [u8; 83] = [
    0x51, 0x89, 0xD1, 0xC1, 0xE0, 0x02, 0x89, 0xC2, 0xC1, 0xE0, 0x03, 0x29, 0xD0, 0x89, 0xC2, 0xC1,
    0xE0, 0x07, 0x29, 0xD0, 0x05, 0xAC, 0x55, 0x9F, 0x00, 0x88, 0x48, 0x04, 0x0F, 0xBE, 0x50, 0x01,
    0x88, 0x58, 0x05, 0x39, 0xCA, 0x7C, 0x19, 0xC6, 0x40, 0x06, 0xFF, 0x0F, 0xBE, 0x50, 0x02, 0x39,
    0xDA, 0x7D, 0x13, 0xC6, 0x40, 0x07, 0x01, 0xE8, 0x74, 0xFF, 0xFF, 0xFF, 0x31, 0xC0, 0x59, 0xC3,
    0xC6, 0x40, 0x06, 0x01, 0xEB, 0xE5, 0xC6, 0x40, 0x07, 0xFF, 0xE8, 0x61, 0xFF, 0xFF, 0xFF, 0x31,
    0xC0, 0x59, 0xC3,
];
pub const R606BA_565774_CODE_FNV1A64: u64 = 0x7dd150be575493c4;

pub const R606BA_451A10_CODE: [u8; 82] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xD9, 0x40, 0x20, 0xE8,
    0x04, 0x52, 0x0F, 0x00, 0xDB, 0x5D, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x4D, 0xFC, 0x83, 0x7D, 0xFC,
    0x00, 0x7D, 0x06, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3, 0x83, 0x7D, 0xFC, 0x08, 0x75, 0x09, 0xB8,
    0x27, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3, 0x83, 0x7D, 0xFC, 0x01, 0x76, 0x06, 0x31, 0xC0,
    0x89, 0xEC, 0x5D, 0xC3, 0x8B, 0x45, 0xFC, 0x8B, 0x04, 0x85, 0xD8, 0x07, 0x5B, 0x00, 0x89, 0xEC,
    0x5D, 0xC3,
];
pub const R606BA_451A10_CODE_FNV1A64: u64 = 0x88f5937c3b6b7e0a;

pub const R606BA_5706F0_CODE: [u8; 82] = [
    0x51, 0x31, 0xC9, 0x8A, 0x48, 0x0F, 0x51, 0x31, 0xC9, 0x8A, 0x48, 0x0E, 0x51, 0x31, 0xC9, 0x8A,
    0x48, 0x0D, 0x51, 0x31, 0xC9, 0x8A, 0x48, 0x0C, 0x51, 0x31, 0xC9, 0x8A, 0x48, 0x0B, 0x51, 0x31,
    0xC9, 0x8A, 0x48, 0x0A, 0x51, 0x31, 0xC9, 0x8A, 0x48, 0x09, 0x51, 0x31, 0xC9, 0x8A, 0x48, 0x08,
    0x51, 0x31, 0xC9, 0x66, 0x8B, 0x48, 0x06, 0x51, 0x31, 0xC9, 0x66, 0x8B, 0x48, 0x04, 0x51, 0x8B,
    0x08, 0x51, 0x68, 0xE8, 0xAA, 0x5A, 0x00, 0x52, 0xE8, 0x43, 0x57, 0xFD, 0xFF, 0x83, 0xC4, 0x34,
    0x59, 0xC3,
];
pub const R606BA_5706F0_CODE_FNV1A64: u64 = 0x56f762e15dc788ad;

pub const R606BA_CODE_SHA256: [&str; 8] = [
    "c2dbdaea10a6dd34a26eae577cdf4e3ffb331ce7370186e2d1f6867321ea8d37",
    "61430ada70c23f2bc2e053640be5bc6a9a5fb98fc6bdb45221fd234669d53d63",
    "ba9b2b592c6ad741f9f93c8a453339cc92ed49f17ef1a1507cb94135575b575f",
    "43a3b5676598a6a85ea5d162db5fed848184d0b3dca0f98cc255329bf085126f",
    "91c994a8f50d0749a09e5957c00f0b8f89c7c9c9fbc52564e35516e536caf0ea",
    "3524f29230797dd02383a24ef10046fef909453c5185f71fc40ba6b97f405330",
    "e650c0a3c45bd5cec17734ad3727b11bbe63314dffd8e2d86ccba7bb8c75d192",
    "df1425500e1a0c22f74ccb08ec52a9deeccbe500a1d18227003ca3de30fc57a3",
];

pub const R606BA_51A2C0_CALL_REL32: [i32; 7] = [
    8346892, 109468940, 110386444, 121855244, 191388940, 112614668, 110124300,
];
pub const R606BA_51A2C0_CALL_THUNK: [u32; 7] = [
    0x00D10000, 0x06D80000, 0x06E60000, 0x07950000, 0x0BBA0000, 0x07080000, 0x06E20000,
];
pub const R606BA_51A2C0_THUNK_JMP_TARGET: [u32; 7] = [0x0053_9E60; 7];

// sub_54BDA0 @ 0x0054BDA0: bswap(dword) >> 16 == 0xC0FB -> 1; bswap(dword) ==
// 0x42494746 ("BIGF" bytes) -> 2; otherwise 0.
pub const R606BA_54BDA0_BIGF_DWORD: u32 = 0x46474942;
pub const R606BA_54BDA0_C0FB_CODE_DWORD: u32 = 0xE8FFFBC0;
pub const R606BA_54BDA0_C0FB_DATA_DWORD: u32 = 0x0059FBC0;

pub fn r606ba_54bda0_magic(dword_le: u32) -> u32 {
    let swapped = dword_le.swap_bytes();
    if swapped >> 16 == 0xC0FB {
        1
    } else if swapped == 0x4249_4746 {
        2
    } else {
        0
    }
}

// sub_451A10 @ 0x00451A10: trunc(f32[a1+0x20]) (0x546C28 sets x87 RC=3) then
// v4 = (int)v - 1; v4<0 -> 0; v4==8 -> 39; (u32)v4<=1 -> dword_5B07D8[v4]; else 0.
pub const R606BA_451A10_TABLE: [i32; 8] = [41, 42, -1, -1, 4, 35, 31, 16];

/// (f32 bit pattern, value, oracle return) from pairfinal dump addresses
/// 0x5AEE18 (1.0), 0x5A974C (2.0), 0x5BCEF8 (9.0), 0x5AB608 (2.5),
/// 0x5B939C (9.5), 0x5A96FC (0.5), 0x5A96F0 (3.0), 0x5AEEDC (1.5), 0x5AEF30 (10.0).
pub const R606BA_451A10_FLOAT_CASES: [(u32, f32, i32); 9] = [
    (0x40400000, 3.0f32, 0i32),
    (0x3f000000, 0.5f32, 0i32),
    (0x40000000, 2.0f32, 42i32),
    (0x40200000, 2.5f32, 42i32),
    (0x3f800000, 1.0f32, 41i32),
    (0x3fc00000, 1.5f32, 41i32),
    (0x41200000, 10.0f32, 0i32),
    (0x41180000, 9.5f32, 39i32),
    (0x41100000, 9.0f32, 39i32),
];

pub fn r606ba_451a10_map(value: f32) -> i32 {
    let truncated = value.trunc() as i32;
    let v4 = truncated.wrapping_sub(1);
    if v4 < 0 {
        return 0;
    }
    if v4 == 8 {
        return 39;
    }
    if (v4 as u32) <= 1 {
        return R606BA_451A10_TABLE[v4 as usize];
    }
    0
}

pub const R606BA_565774_PAIRFINAL_BEFORE_FLAT: [u8; 64] = [
    0x01, 0x07, 0x07, 0x32, 0x07, 0x07, 0xFF, 0xFF, 0x01, 0x0D, 0x0E, 0x32, 0x0D, 0x0E, 0xFF, 0xFF,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xFF, 0xFF, 0x01, 0x08, 0x0B, 0x32, 0x08, 0x0B, 0xFF, 0xFF,
    0x01, 0x07, 0x08, 0x32, 0x07, 0x08, 0xFF, 0xFF, 0x01, 0x0C, 0x0C, 0x32, 0x0C, 0x0C, 0xFF, 0xFF,
    0x01, 0x03, 0x03, 0x32, 0x03, 0x03, 0xFF, 0xFF, 0x01, 0x4E, 0x4E, 0x00, 0x4E, 0x4E, 0xFF, 0xFF,
];
pub const R606BA_565774_PAIRFINAL_AFTER_FLAT: [u8; 64] = [
    0x01, 0x07, 0x07, 0x32, 0x07, 0x07, 0xFF, 0xFF, 0x01, 0x0D, 0x0E, 0x32, 0x0D, 0x0E, 0xFF, 0xFF,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xFF, 0xFF, 0x01, 0x08, 0x0B, 0x32, 0x08, 0x0B, 0xFF, 0xFF,
    0x01, 0x07, 0x08, 0x32, 0x07, 0x08, 0xFF, 0xFF, 0x01, 0x0C, 0x0C, 0x32, 0x0C, 0x0C, 0xFF, 0xFF,
    0x01, 0x03, 0x03, 0x32, 0x03, 0x03, 0xFF, 0xFF, 0x01, 0x4E, 0x4E, 0x00, 0x4E, 0x4E, 0xFF, 0xFF,
];
pub const R606BA_565774_ORACLE_CASES: [[i32; 6]; 56] = [
    [7, 7, 7, 7, -1, -1],
    [13, 14, 13, 14, -1, -1],
    [0, 0, 0, 0, -1, -1],
    [8, 11, 8, 11, -1, -1],
    [7, 8, 7, 8, -1, -1],
    [12, 12, 12, 12, -1, -1],
    [3, 3, 3, 3, -1, -1],
    [78, 78, 78, 78, -1, -1],
    [7, 7, 7, 7, -1, -1],
    [0, 0, 0, 0, -1, -1],
    [20, 21, 20, 21, -1, -1],
    [14, 19, 14, 19, -1, -1],
    [8, 9, 8, 9, -1, -1],
    [12, 12, 12, 12, -1, -1],
    [3, 3, 3, 3, -1, -1],
    [78, 78, 78, 78, -1, -1],
    [12, 12, 12, 12, -1, -1],
    [0, 0, 0, 0, -1, -1],
    [35, 36, 35, 36, -1, -1],
    [31, 40, 31, 40, -1, -1],
    [10, 11, 10, 11, -1, -1],
    [2, 15, 0, 0, -1, -1],
    [7, 7, 7, 7, -1, -1],
    [3, 3, 3, 3, -1, -1],
    [7, 7, 7, 7, -1, -1],
    [21, 22, 21, 22, -1, -1],
    [0, 0, 0, 0, -1, -1],
    [8, 9, 8, 9, -1, -1],
    [0, 0, 0, 0, -1, -1],
    [12, 12, 12, 12, -1, -1],
    [3, 3, 3, 3, -1, -1],
    [78, 78, 78, 78, -1, -1],
    [7, 7, 7, 7, -1, -1],
    [23, 24, 23, 24, -1, -1],
    [0, 0, 0, 0, -1, -1],
    [8, 9, 8, 9, -1, -1],
    [0, 0, 0, 0, -1, -1],
    [12, 12, 12, 12, -1, -1],
    [3, 3, 3, 3, -1, -1],
    [78, 78, 78, 78, -1, -1],
    [36, 36, 0, 0, -1, -1],
    [75, 75, 75, 75, -1, -1],
    [36, 36, 0, 0, -1, -1],
    [36, 36, 0, 0, -1, -1],
    [36, 36, 0, 0, -1, -1],
    [36, 36, 0, 0, -1, -1],
    [36, 36, 0, 0, -1, -1],
    [36, 36, 0, 0, -1, -1],
    [0, 0, 0, 0, -1, -1],
    [36, 36, 0, 0, -1, -1],
    [36, 36, 0, 0, -1, -1],
    [0, 0, 0, 0, -1, -1],
    [36, 36, 0, 0, -1, -1],
    [36, 36, 0, 0, -1, -1],
    [0, 0, 0, 0, -1, -1],
    [0, 0, 0, 0, -1, -1],
];
pub const R606BA_565774_PROBES: [[i32; 4]; 6] = [
    [8, 8, 1, 1],
    [7, 7, -1, -1],
    [8, 7, 1, -1],
    [7, 8, -1, 1],
    [0, 255, -1, 1],
    [255, 0, 1, -1],
];
// sub_565774 @ 0x00565774: entry = 0x9F55AC + 3556*a1; byte[4]=a2, byte[5]=a3;
// byte[6] = (i8)byte[1] < a2 ? 1 : -1; byte[7] = (i8)byte[2] >= a3 ? -1 : 1.
pub const R606BA_565774_BASE: u32 = 0x9F55_AC;
pub const R606BA_565774_STRIDE: u32 = 3556;

pub fn r606ba_565774_entry_addr(index: u32) -> u32 {
    R606BA_565774_BASE.wrapping_add(R606BA_565774_STRIDE.wrapping_mul(index))
}

pub fn r606ba_565774_direction(prev_x: i32, prev_y: i32, target_x: i32, target_y: i32) -> (i8, i8) {
    let dx: i8 = if prev_x < target_x { 1 } else { -1 };
    let dy: i8 = if prev_y >= target_y { -1 } else { 1 };
    (dx, dy)
}

pub fn r606ba_565774_update(rec: &mut [u8; 8], target_x: i32, target_y: i32) -> (i8, i8) {
    let prev_x = i32::from(rec[1] as i8);
    let prev_y = i32::from(rec[2] as i8);
    rec[4] = target_x as u8;
    rec[5] = target_y as u8;
    let (dx, dy) = r606ba_565774_direction(prev_x, prev_y, target_x, target_y);
    rec[6] = dx as u8;
    rec[7] = dy as u8;
    (dx, dy)
}

pub const R606BA_53D630_KEYS: [u32; 50] = [
    0x00000006, 0x00000003, 0x00000029, 0x0000002A, 0x00000005, 0x00000013, 0x0000001F, 0x00000001,
    0x00000023, 0x00000027, 0x00000010, 0x00000002, 0x00000012, 0x00000004, 0x0000000D, 0x0000000E,
    0x00000016, 0x00000014, 0x00000020, 0x00000024, 0x00000031, 0x0000000C, 0x00000021, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000,
];
pub const R606BA_53D630_LIVE_KEYS: [u32; 23] = [
    0x00000006, 0x00000003, 0x00000029, 0x0000002A, 0x00000005, 0x00000013, 0x0000001F, 0x00000001,
    0x00000023, 0x00000027, 0x00000010, 0x00000002, 0x00000012, 0x00000004, 0x0000000D, 0x0000000E,
    0x00000016, 0x00000014, 0x00000020, 0x00000024, 0x00000031, 0x0000000C, 0x00000021,
];
pub const R606BA_53D630_ENTRY0: [u32; 9] = [
    0x00000001, 0x00000006, 0x3F800000, 0x00000000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000,
    0x3F800000,
];
// sub_53D630 @ 0x0053D630: selector 1 -> base 0x8B0770 else 0x8B0068; index =
// sub_53D570(selector, *a2) scans 50 entries of 9 dwords for entry[1] == key
// (returns -1 if absent); address = base + 36*index + 8 (0 when index == -1).
pub const R606BA_53D630_BASE0: u32 = 0x008B_0068;
pub const R606BA_53D630_BASE1: u32 = 0x008B_0770;
pub const R606BA_53D630_STRIDE: u32 = 36;
pub const R606BA_53D630_BIAS: u32 = 8;

pub fn r606ba_53d570_lookup(key: u32) -> i32 {
    let mut i = 0usize;
    while i < R606BA_53D630_KEYS.len() {
        if R606BA_53D630_KEYS[i] == key {
            return i as i32;
        }
        i += 1;
    }
    -1
}

pub fn r606ba_53d630_entry(selector: i32, index: i32) -> Option<u32> {
    if index == -1 {
        return None;
    }
    let base = if selector == 1 {
        R606BA_53D630_BASE1
    } else {
        R606BA_53D630_BASE0
    };
    Some(
        base.wrapping_add(R606BA_53D630_STRIDE.wrapping_mul(index as u32))
            .wrapping_add(R606BA_53D630_BIAS),
    )
}

pub fn r606ba_53d630_lookup(selector: i32, key: u32) -> Option<u32> {
    let idx = r606ba_53d570_lookup(key);
    if idx == -1 {
        None
    } else {
        r606ba_53d630_entry(selector, idx)
    }
}

pub const R606BA_51A2C0_RECORDS_BY_DUMP: [[u32; 24]; 7] = [
    [
        0x00000000, 0xFFFFFFC4, 0x00000F00, 0x00000870, 0x00000000, 0x00000078, 0x00000F00,
        0x00000780, 0x00000000, 0xFFFFFDE4, 0x00000F00, 0x00000870, 0x00000000, 0x00000000,
        0x00000F00, 0x00000438, 0x00000564, 0xFFFFFF5A, 0x00000361, 0x0000021C, 0x00000564,
        0x0000000E, 0x00000361, 0x00000129,
    ],
    [
        0x00000000, 0xFFFFFFC4, 0x00000F00, 0x00000870, 0x00000000, 0x00000078, 0x00000F00,
        0x00000780, 0x00000000, 0xFFFFFDE4, 0x00000F00, 0x00000870, 0x00000000, 0x00000000,
        0x00000F00, 0x00000438, 0x00000564, 0xFFFFFF5A, 0x00000361, 0x0000021C, 0x00000564,
        0x0000000E, 0x00000361, 0x00000129,
    ],
    [
        0x00000000, 0xFFFFFFC4, 0x00000F00, 0x00000870, 0x00000000, 0x00000078, 0x00000F00,
        0x00000780, 0x00000000, 0xFFFFFDE4, 0x00000F00, 0x00000870, 0x00000000, 0x00000000,
        0x00000F00, 0x00000438, 0x00000564, 0xFFFFFF5A, 0x00000361, 0x0000021C, 0x00000564,
        0x0000000E, 0x00000361, 0x00000129,
    ],
    [
        0x00000000, 0xFFFFFFC4, 0x00000F00, 0x00000870, 0x00000000, 0x00000078, 0x00000F00,
        0x00000780, 0x00000000, 0xFFFFFDE4, 0x00000F00, 0x00000870, 0x00000000, 0x00000000,
        0x00000F00, 0x00000438, 0x00000564, 0xFFFFFF5A, 0x00000361, 0x0000021C, 0x00000564,
        0x0000000E, 0x00000361, 0x00000129,
    ],
    [
        0x00000000, 0xFFFFFFC4, 0x00000F00, 0x00000870, 0x00000000, 0x00000078, 0x00000F00,
        0x00000780, 0x00000000, 0xFFFFFDE4, 0x00000F00, 0x00000870, 0x00000000, 0x00000000,
        0x00000F00, 0x00000438, 0x00000564, 0xFFFFFF5A, 0x00000361, 0x0000021C, 0x00000564,
        0x0000000E, 0x00000361, 0x00000129,
    ],
    [
        0x00000000, 0x00000000, 0x00000280, 0x000001E0, 0x00000000, 0x00000000, 0x00000280,
        0x000001E0, 0x00000000, 0xFFFFFF88, 0x00000280, 0x000001E0, 0x00000000, 0x00000000,
        0x00000280, 0x000000F0, 0x00000000, 0xFFFFFFD8, 0x00000001, 0x00000078, 0x00000000,
        0x00000000, 0x00000001, 0x00000001,
    ],
    [
        0x00000000, 0xFFFFFFC4, 0x00000F00, 0x00000870, 0x00000000, 0x00000078, 0x00000F00,
        0x00000780, 0x00000000, 0xFFFFFDE4, 0x00000F00, 0x00000870, 0x00000000, 0x00000000,
        0x00000F00, 0x00000438, 0x00000564, 0xFFFFFF5A, 0x00000361, 0x0000021C, 0x00000564,
        0x0000000E, 0x00000361, 0x00000129,
    ],
];
// sub_51A2C0 @ 0x0051A2C0: first call forwards the 8-dword record as
// (EAX,EDX,ECX,EBX)=a1[0..4] with stack args (a2,a3); second call forwards
// (EAX,EDX,ECX,EBX)=(a1[4],a1[5],a1[7],a1[6]).
// R606BA_51A2C0_RECORDS_BY_DUMP[d] is [rec0(8 dwords), rec1(8), rec2(8)] flattened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R606BA51a2c0Calls {
    pub first: [u32; 6],
    pub second: [u32; 4],
}

pub fn r606ba_51a2c0_forward(rec: &[u32; 8], a2: u32, a3: u32) -> R606BA51a2c0Calls {
    R606BA51a2c0Calls {
        first: [rec[0], rec[1], rec[3], rec[2], a2, a3],
        second: [rec[4], rec[5], rec[7], rec[6]],
    }
}

/// Dumps with a populated racer_table: pairfinal, gstatecheck, gstatecheck2,
/// inputlive, inputlive2, pause (dialog has racer_table[0..8] == 0).
pub const R606BA_401710_DUMP_ORDER: [&str; 6] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "pause",
];

pub const R606BA_401710_SPEED_BITS: [[u32; 8]; 6] = [
    [
        0x3E21DAFE, 0x40B62D60, 0x4097B996, 0x409DB095, 0x40AEE6AE, 0x4084BF29, 0x408C3588,
        0x40683C14,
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
        0x3E1E57CA, 0x41B0E087, 0x41A03686, 0x41964BE6, 0x41998330, 0x418808DC, 0x418E1F91,
        0x418D0B4F,
    ],
    [
        0x3E1E572F, 0x41B18A36, 0x41932FEA, 0x4199441D, 0x419C7D54, 0x41942E46, 0x41A9E4C8,
        0x418CE849,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
];
pub const R606BA_401710_ROAD_NODES: [u32; 8] = [
    0x00000429, 0x0000042C, 0x0000042F, 0x00000432, 0x00000435, 0x00000438, 0x0000043B, 0x0000043E,
];
pub const R606BA_401710_CAP_BITS: [[u32; 8]; 6] = [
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
pub const R606BA_401710_CANDIDATE_BITS: [[u32; 8]; 6] = [
    [
        0xC1B083C4, 0xC1843C22, 0xC18BD914, 0xC18A5B55, 0xC1860DCE, 0xC19097B0, 0xC18EBA18,
        0xC194BFF8,
    ],
    [
        0xC1B1C77A, 0xC1B1C77A, 0xC1B1C77A, 0xC1B1C77A, 0xC1B1C77A, 0xC1B1C77A, 0xC1B1C77A,
        0xC1B1C77A,
    ],
    [
        0xC1B1C77A, 0xC1B1C77A, 0xC1B1C77A, 0xC1B1C77A, 0xC1B1C77A, 0xC1B1C77A, 0xC1B1C77A,
        0xC1B1C77A,
    ],
    [
        0xC1B08ACA, 0xBDE6F300, 0xC00C87A0, 0xC05BDCA0, 0xC0422250, 0xC0A6FA78, 0xC08E9FA4,
        0xC092F0AC,
    ],
    [
        0xC1B08ACC, 0xBCF51000, 0xC074BC80, 0xC0441AE8, 0xC02A5130, 0xC06CC9A0, 0xBF7C5640,
        0xC0937CC4,
    ],
    [
        0xC1B1C77A, 0xC1B1C77A, 0xC1B1C77A, 0xC1B1C77A, 0xC1B1C77A, 0xC1B1C77A, 0xC1B1C77A,
        0xC1B1C77A,
    ],
];
pub const R606BA_401710_PROBES: [[u32; 2]; 3] = [
    [0xC18C3C22, 0xC1843C22],
    [0xC1787844, 0xC1787844],
    [0xC1843C22, 0xC1843C22],
];
// sub_401710 @ 0x00401710: if a1 != 0: sub_41D600(a1+0xF8) returns the
// f32-valued speed limit in ST0; candidate = f32(speed_mps - limit);
// agent = *(a1+0x5B4); agent+0x2C = max(agent+0x2C, candidate) (f32 compare).
// a1 == 0 is a pure no-op.  R606BA_401710_PROBES are (cap_set_bits,
// cap_after_bits) for pairfinal racer 1: below, above, equal.
pub const R606BA_401710_LIMIT_BITS: u32 = 0x41B1_C77A;
pub const R606BA_401710_LIMIT: f32 = f32::from_bits(R606BA_401710_LIMIT_BITS);

pub fn r606ba_401710_candidate(speed_mps: f32, limit: f32) -> f32 {
    (f64::from(speed_mps) - f64::from(limit)) as f32
}

pub fn r606ba_401710_update(cap: f32, speed_mps: f32, limit: f32) -> f32 {
    let candidate = r606ba_401710_candidate(speed_mps, limit);
    if cap >= candidate {
        cap
    } else {
        candidate
    }
}

pub const R606BA_451930_RECORD_TEMPLATE: [u8; 40] = [
    0x01, 0x00, 0x00, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
    0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
    0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
];
// sub_451930 @ 0x00451930: name scan over Players.CDB records (loader index 0
// is hard-coded by sub_4515A0/sub_451750: `xor eax,eax` at 0x4515B3 / 0x451763).
// Each record is 40 bytes (dword_5B0734[0] = 0x28), name at +4 (20 bytes),
// flags at +24.  Accept = stricmp(record+4, name) == 0 && (flags & 1) == 0;
// a name mismatch never calls sub_4522A0 (&& short circuit).
pub const R606BA_451930_SCREAM: &[u8] = b"Scream";
pub const R606BA_451930_BOGEY: &[u8] = b"Bogey";
pub const R606BA_451930_CASE_RETS: [i32; 9] = [0, 0, 1, 0, 0, 1, 1, 1, 0];
pub const R606BA_451930_CASE_FLAG_CALLS: [i32; 9] = [0, 0, 1, 1, 0, 2, 1, 1, 0];
pub const R606BA_451930_CASE_DELIVERED: [i32; 9] = [1, 1, 1, 1, 1, 2, 2, 1, 0];
pub const R606BA_451930_CACHE_KEYS_ALL_FF: u32 = 0xFFFF_FFFF;

pub fn r606ba_451930_stricmp_eq(a: &[u8], b: &[u8]) -> bool {
    let mut i = 0usize;
    loop {
        let ca = *a.get(i).unwrap_or(&0);
        let cb = *b.get(i).unwrap_or(&0);
        let la = if ca.is_ascii_uppercase() { ca + 32 } else { ca };
        let lb = if cb.is_ascii_uppercase() { cb + 32 } else { cb };
        if la != lb {
            return false;
        }
        if la == 0 {
            return true;
        }
        i += 1;
    }
}

pub fn r606ba_451930_accepts(rec: &[u8; 40], name: &[u8]) -> bool {
    let flags = u32::from_le_bytes([rec[24], rec[25], rec[26], rec[27]]);
    r606ba_451930_stricmp_eq(&rec[4..24], name) && (flags & 1) == 0
}

pub fn r606ba_451930_scan(records: &[[u8; 40]], name: &[u8]) -> bool {
    records.iter().any(|r| r606ba_451930_accepts(r, name))
}

pub const R606BA_5706F0_FMT: &[u8] = b"EAGAME:%08x.%04x%04x.%02x%02x%02x%02x.%02x%02x%02x%02x";

pub const R606BA_5706F0_INPUTS_FLAT: [u8; 64] = [
    0x45, 0x41, 0x47, 0x41, 0x4D, 0x45, 0x3A, 0x25, 0x30, 0x38, 0x78, 0x2E, 0x25, 0x30, 0x34, 0x78,
    0x29, 0x00, 0x00, 0x00, 0x2A, 0x00, 0x00, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
    0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x01, 0x00, 0x04, 0x94, 0xA1, 0xC2, 0xF5, 0x9B, 0x04, 0x41,
    0x00, 0x00, 0x7E, 0x3F, 0x00, 0x80, 0x7F, 0x40, 0x00, 0x00, 0x7E, 0x3F, 0x00, 0x00, 0x00, 0x3C,
];
pub const R606BA_5706F0_OUTPUTS: [&str; 4] = [
    "EAGAME:41474145.454d253a.3038782e.25303478",
    "EAGAME:00000029.002a0000.ffffffff.ffffffff",
    "EAGAME:00000000.00010001.0494a1c2.f59b0441",
    "EAGAME:3f7e0000.8000407f.00007e3f.0000003c",
];

// sub_5706F0 @ 0x005706F0: sprintf_(dst, "EAGAME:%08x.%04x%04x.%02x%02x%02x%02x.%02x%02x%02x%02x",
// dword[0], u16[4], u16[6], u8[8..16]) -> 42 chars.
pub fn r606ba_5706f0_format(sig: &[u8; 16]) -> String {
    format!(
        "EAGAME:{:08x}.{:04x}{:04x}.{:02x}{:02x}{:02x}{:02x}.{:02x}{:02x}{:02x}{:02x}",
        u32::from_le_bytes([sig[0], sig[1], sig[2], sig[3]]),
        u16::from_le_bytes([sig[4], sig[5]]),
        u16::from_le_bytes([sig[6], sig[7]]),
        sig[8],
        sig[9],
        sig[10],
        sig[11],
        sig[12],
        sig[13],
        sig[14],
        sig[15]
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r606ba_code_pins_match_seven_dump_hashes() {
        assert_eq!(
            r606ba_fnv1a64(&R606BA_451930_CODE),
            R606BA_451930_CODE_FNV1A64
        );
        assert_eq!(
            r606ba_fnv1a64(&R606BA_54BDA0_CODE),
            R606BA_54BDA0_CODE_FNV1A64
        );
        assert_eq!(
            r606ba_fnv1a64(&R606BA_401710_CODE),
            R606BA_401710_CODE_FNV1A64
        );
        assert_eq!(
            r606ba_fnv1a64(&R606BA_53D630_CODE),
            R606BA_53D630_CODE_FNV1A64
        );
        assert_eq!(
            r606ba_fnv1a64(&R606BA_565774_CODE),
            R606BA_565774_CODE_FNV1A64
        );
        assert_eq!(
            r606ba_fnv1a64(&R606BA_451A10_CODE),
            R606BA_451A10_CODE_FNV1A64
        );
        assert_eq!(
            r606ba_fnv1a64(&R606BA_5706F0_CODE),
            R606BA_5706F0_CODE_FNV1A64
        );
        assert_eq!(
            r606ba_fnv1a64(&R606BA_51A2C0_CODE),
            R606BA_51A2C0_CODE_FNV1A64
        );
        let mut norm = R606BA_51A2C0_CODE;
        norm[0x30..0x34].fill(0);
        assert_eq!(r606ba_fnv1a64(&norm), R606BA_51A2C0_CODE_NORMALIZED_FNV1A64);
        assert_eq!(
            [
                R606BA_451930_CODE.len(),
                R606BA_51A2C0_CODE.len(),
                R606BA_54BDA0_CODE.len(),
                R606BA_401710_CODE.len(),
                R606BA_53D630_CODE.len(),
                R606BA_565774_CODE.len(),
                R606BA_451A10_CODE.len(),
                R606BA_5706F0_CODE.len(),
            ],
            [87, 86, 85, 83, 83, 83, 82, 82]
        );
        assert!(R606BA_CODE_SHA256.iter().all(|s| s.len() == 64));
        // per-dump call rel32 -> thunk -> jmp 0x539E60
        for i in 0..7 {
            let thunk = 0x51A2F4u32.wrapping_add(R606BA_51A2C0_CALL_REL32[i] as u32);
            assert_eq!(thunk, R606BA_51A2C0_CALL_THUNK[i]);
            assert_eq!(R606BA_51A2C0_THUNK_JMP_TARGET[i], 0x0053_9E60);
        }
        assert_eq!(R606BA_51A2C0_CALL_THUNK[0], 0x00D1_0000);
    }

    #[test]
    fn r606ba_54bda0_magic_matches_dump_bigf_and_c0fb() {
        assert_eq!(R606BA_54BDA0_BIGF_DWORD.to_le_bytes(), *b"BIGF");
        assert_eq!(r606ba_54bda0_magic(R606BA_54BDA0_BIGF_DWORD), 2);
        assert_eq!(r606ba_54bda0_magic(R606BA_54BDA0_C0FB_CODE_DWORD), 1);
        assert_eq!(r606ba_54bda0_magic(R606BA_54BDA0_C0FB_DATA_DWORD), 1);
        assert_eq!(R606BA_54BDA0_C0FB_DATA_DWORD & 0xFFFF, 0xFBC0);
        assert_eq!(
            R606BA_54BDA0_C0FB_DATA_DWORD.to_le_bytes()[0..2],
            [0xC0, 0xFB]
        );
        assert_eq!(r606ba_54bda0_magic(0), 0);
        assert_eq!(r606ba_54bda0_magic(0x4147_4145), 0);
        assert_eq!(r606ba_54bda0_magic(0x1234_5678), 0);
    }

    #[test]
    fn r606ba_451a10_float_cases_match_dump_table() {
        assert_eq!(R606BA_451A10_TABLE, [41, 42, -1, -1, 4, 35, 31, 16]);
        for &(bits, value, expected) in &R606BA_451A10_FLOAT_CASES {
            assert_eq!(value.to_bits(), bits, "bits {bits:#010x}");
            assert_eq!(r606ba_451a10_map(value), expected, "bits {bits:#010x}");
        }
        // 0x5AEE18 = 1.0 -> 41; 0x5A974C = 2.0 -> 42; 0x5BCEF8 = 9.0 -> 39;
        // 0x5AB608 = 2.5 -> 42; 0x5B939C = 9.5 -> 39; 0x5AEF30 = 10.0 -> 0.
        assert_eq!(r606ba_451a10_map(1.0), 41);
        assert_eq!(r606ba_451a10_map(2.0), 42);
        assert_eq!(r606ba_451a10_map(9.0), 39);
        assert_eq!(r606ba_451a10_map(2.5), 42);
        assert_eq!(r606ba_451a10_map(9.5), 39);
        assert_eq!(r606ba_451a10_map(0.0), 0);
        assert_eq!(r606ba_451a10_map(-1.0), 0);
        assert_eq!(r606ba_451a10_map(10.0), 0);
        assert_eq!(r606ba_451a10_map(3.0), 0);
        assert_eq!(r606ba_451a10_map(1.5), 41);
    }

    #[test]
    fn r606ba_565774_directions_match_dump_entries() {
        for i in 0..8 {
            let mut rec = [0u8; 8];
            rec.copy_from_slice(&R606BA_565774_PAIRFINAL_BEFORE_FLAT[i * 8..i * 8 + 8]);
            let after = &R606BA_565774_PAIRFINAL_AFTER_FLAT[i * 8..i * 8 + 8];
            let target_x = i32::from(rec[4]);
            let target_y = i32::from(rec[5]);
            let (dx, dy) = r606ba_565774_update(&mut rec, target_x, target_y);
            assert_eq!(&rec[..], after, "pairfinal entry {i}");
            assert_eq!(rec[6] as i8, dx);
            assert_eq!(rec[7] as i8, dy);
            assert_eq!(
                r606ba_565774_entry_addr(i as u32),
                0x9F55AC + 3556 * i as u32
            );
        }
        for (i, c) in R606BA_565774_ORACLE_CASES.iter().enumerate() {
            let (dx, dy) = r606ba_565774_direction(c[0], c[1], c[2], c[3]);
            assert_eq!(i32::from(dx), c[4], "oracle case {i}");
            assert_eq!(i32::from(dy), c[5], "oracle case {i}");
        }
        for (i, p) in R606BA_565774_PROBES.iter().enumerate() {
            let (dx, dy) = r606ba_565774_direction(7, 7, p[0], p[1]);
            assert_eq!(i32::from(dx), p[2], "probe {i}");
            assert_eq!(i32::from(dy), p[3], "probe {i}");
        }
    }

    #[test]
    fn r606ba_53d630_car_keys_map_to_dump_table_entries() {
        assert_eq!(R606BA_53D630_KEYS.len(), 50);
        assert_eq!(R606BA_53D630_LIVE_KEYS.len(), 23);
        assert_eq!(
            R606BA_53D630_ENTRY0,
            [
                1,
                6,
                0x3F80_0000,
                0,
                0x3F80_0000,
                0x3F80_0000,
                0x3F80_0000,
                0x3F80_0000,
                0x3F80_0000
            ]
        );
        for (i, &key) in R606BA_53D630_LIVE_KEYS.iter().enumerate() {
            assert_eq!(r606ba_53d570_lookup(key), i as i32);
            assert_eq!(
                r606ba_53d630_lookup(0, key),
                Some(0x008B_0068 + 36 * i as u32 + 8)
            );
            assert_eq!(
                r606ba_53d630_lookup(1, key),
                Some(0x008B_0770 + 36 * i as u32 + 8)
            );
        }
        assert_eq!(r606ba_53d630_lookup(0, 0x4147_4145), None);
        assert_eq!(r606ba_53d630_entry(0, -1), None);
        assert_eq!(r606ba_53d630_entry(0, 0), Some(0x008B_0070));
        assert_eq!(r606ba_53d630_entry(1, 2), Some(0x008B_07C0));
        assert_eq!(r606ba_53d570_lookup(0), 23); // 23 live keys, then 27 zero keys
        assert_eq!(r606ba_53d570_lookup(0x4147_4145), -1);
    }

    #[test]
    fn r606ba_51a2c0_records_forward_to_both_callees() {
        for d in 0..7 {
            for i in 0..3 {
                let mut rec = [0u32; 8];
                rec.copy_from_slice(&R606BA_51A2C0_RECORDS_BY_DUMP[d][i * 8..i * 8 + 8]);
                let calls = r606ba_51a2c0_forward(&rec, 120, 0);
                assert_eq!(
                    calls.first,
                    [rec[0], rec[1], rec[3], rec[2], 120, 0],
                    "dump {d} rec {i} first"
                );
                assert_eq!(
                    calls.second,
                    [rec[4], rec[5], rec[7], rec[6]],
                    "dump {d} rec {i} second"
                );
            }
        }
        let r0 = &R606BA_51A2C0_RECORDS_BY_DUMP[0][0..8];
        let rec0: [u32; 8] = r0.try_into().unwrap();
        assert_eq!(
            r606ba_51a2c0_forward(&rec0, 120, 0).first,
            [0, 0xFFFF_FFC4, 0x870, 0xF00, 120, 0]
        );
        assert_eq!(
            r606ba_51a2c0_forward(&rec0, 120, 0).second,
            [0, 120, 0x780, 0xF00]
        );
    }

    #[test]
    fn r606ba_401710_speed_cap_matches_dump_racers() {
        assert_eq!(R606BA_401710_LIMIT_BITS, 0x41B1_C77A);
        assert_eq!(R606BA_401710_LIMIT.to_bits(), 0x41B1_C77A);
        assert_eq!(R606BA_401710_LIMIT, f32::from_bits(0x41B1_C77A));
        for d in 0..R606BA_401710_SPEED_BITS.len() {
            for i in 0..8 {
                let speed = f32::from_bits(R606BA_401710_SPEED_BITS[d][i]);
                let cap = f32::from_bits(R606BA_401710_CAP_BITS[d][i]);
                let candidate = r606ba_401710_candidate(speed, R606BA_401710_LIMIT);
                assert_eq!(
                    candidate.to_bits(),
                    R606BA_401710_CANDIDATE_BITS[d][i],
                    "dump {d} racer {i} candidate"
                );
                assert!(candidate < 0.0);
                assert_eq!(
                    r606ba_401710_update(cap, speed, R606BA_401710_LIMIT).to_bits(),
                    R606BA_401710_CAP_BITS[d][i],
                    "dump {d} racer {i} cap"
                );
                assert!(R606BA_401710_ROAD_NODES[i] > 675 || R606BA_401710_ROAD_NODES[i] <= 126);
            }
        }
        let speed = f32::from_bits(R606BA_401710_SPEED_BITS[0][1]);
        let candidate = r606ba_401710_candidate(speed, R606BA_401710_LIMIT);
        assert_eq!(candidate.to_bits(), R606BA_401710_CANDIDATE_BITS[0][1]);
        for (i, p) in R606BA_401710_PROBES.iter().enumerate() {
            let set = f32::from_bits(p[0]);
            let out = r606ba_401710_update(set, speed, R606BA_401710_LIMIT);
            assert_eq!(out.to_bits(), p[1], "probe {i}");
        }
        assert_eq!(R606BA_401710_PROBES[0][1], candidate.to_bits());
        assert_eq!(R606BA_401710_PROBES[2][1], candidate.to_bits());
        assert_ne!(R606BA_401710_PROBES[1][1], candidate.to_bits());
    }

    #[test]
    fn r606ba_451930_name_flag_gate_matches_dump_records() {
        let template = R606BA_451930_RECORD_TEMPLATE;
        assert_eq!(u32::from_le_bytes(template[0..4].try_into().unwrap()), 1);
        assert_eq!(
            u32::from_le_bytes(template[24..28].try_into().unwrap()),
            R606BA_451930_CACHE_KEYS_ALL_FF
        );
        assert!(!r606ba_451930_accepts(&template, R606BA_451930_SCREAM));
        assert!(!r606ba_451930_accepts(&template, &[]));

        let mut rec = template;
        rec[4..24].fill(0);
        rec[4..4 + R606BA_451930_SCREAM.len()].copy_from_slice(R606BA_451930_SCREAM);
        assert!(!r606ba_451930_accepts(&rec, R606BA_451930_SCREAM));
        rec[24..28].copy_from_slice(&0xFFFF_FFFEu32.to_le_bytes());
        assert!(r606ba_451930_accepts(&rec, R606BA_451930_SCREAM));
        assert!(r606ba_451930_accepts(&rec, b"SCREAM"));
        assert!(!r606ba_451930_accepts(&rec, R606BA_451930_BOGEY));
        assert!(!r606ba_451930_accepts(&rec, &[]));

        let mut reject = template;
        reject[4..24].fill(0);
        reject[4..4 + R606BA_451930_SCREAM.len()].copy_from_slice(R606BA_451930_SCREAM);
        let mut bogey = rec;
        bogey[4..24].fill(0);
        bogey[4..4 + R606BA_451930_BOGEY.len()].copy_from_slice(R606BA_451930_BOGEY);

        assert!(r606ba_451930_scan(&[reject, rec], R606BA_451930_SCREAM));
        assert!(r606ba_451930_scan(&[bogey, rec], R606BA_451930_SCREAM));
        assert!(!r606ba_451930_scan(&[bogey], R606BA_451930_SCREAM));
        assert!(!r606ba_451930_scan(&[], R606BA_451930_SCREAM));
        assert_eq!(R606BA_451930_CASE_RETS, [0, 0, 1, 0, 0, 1, 1, 1, 0]);
        assert_eq!(R606BA_451930_CASE_FLAG_CALLS, [0, 0, 1, 1, 0, 2, 1, 1, 0]);
        assert_eq!(R606BA_451930_CASE_DELIVERED, [1, 1, 1, 1, 1, 2, 2, 1, 0]);
    }

    #[test]
    fn r606ba_5706f0_formats_dump_signatures() {
        assert_eq!(
            R606BA_5706F0_FMT,
            b"EAGAME:%08x.%04x%04x.%02x%02x%02x%02x.%02x%02x%02x%02x"
        );
        assert_eq!(R606BA_5706F0_FMT.len(), 54);
        for i in 0..4 {
            let mut sig = [0u8; 16];
            sig.copy_from_slice(&R606BA_5706F0_INPUTS_FLAT[i * 16..i * 16 + 16]);
            let out = r606ba_5706f0_format(&sig);
            assert_eq!(out, R606BA_5706F0_OUTPUTS[i], "input {i}");
            assert_eq!(out.len(), 42);
            assert!(out.starts_with("EAGAME:"));
        }
        assert_eq!(
            R606BA_5706F0_OUTPUTS[0],
            "EAGAME:41474145.454d253a.3038782e.25303478"
        );
        assert_eq!(
            R606BA_5706F0_OUTPUTS[1],
            "EAGAME:00000029.002a0000.ffffffff.ffffffff"
        );
    }
}
