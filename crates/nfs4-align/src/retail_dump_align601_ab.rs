//! Round 601 batch AB: dump-numeric alignment of eight 4-caller functions.
//!
//! Evidence = decompilation + seven sparse full-process memory dumps, each
//! addressed through its `*.full.bin.ranges.json` sidecar (never mmap[VA]).
//! Dump order: `gstatecheck`, `gstatecheck2`, `inputlive`, `inputlive2`,
//! `pairfinal` (tick 559), R594-A `dialog_snapshot` (tick 0) and R595-C
//! `pause_snapshot` (tick 470).
//!
//! | function | status | key dump observation |
//! |---|---|---|
//! | 5346E0 | verified | 7/7 count 43, same 860-byte table; dialog bank 0x0321D740 |
//! | 452980 | verified | 7/7 live CDB record oracle: (1,1,0)->-1, (5,1,0)->3, (5,1,1)->0 |
//! | 5482B0 | verified | 7/7 gate 1; 8 BNK records, kind 4/2 pointer relocation |
//! | 526480 | verified | 7/7 prefix `Data\Audio\Speech\`, English, 8 names |
//! | 4F21A0 | verified | 7/7 gate 0 zero-slot oracle: claim 0/3/7 = {0x11,slot=2} len18, second call no-op |
//! | 452170 | verified | 7/7 cache 60x(-1,1), Car record {8,1,168} |
//! | 401530 | verified | 56 racer states: all flags gate passes, all result 0 |
//! | 4F02B0 | verified | 7/7 3x3 output at 5BD018 rebuilt bit-exactly |
//!
//! None of these pure functions is wired into engine behaviour.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

/// 64-bit FNV-1a, pinning the dump-read sound table bytes below.
pub fn r601ab_fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

// ===========================================================================
// Dump-derived constants (collect_observations_ab.py / gen_rust_consts_ab.py).
// ===========================================================================

// ---- code pins (7/7 dumps, identical) ----
pub const R601AB_SUB_5346E0_SHA256: &str =
    "e94da4f068484da24e3040355a319954b15df4a9e75048626f79b071ccb69b88";
pub const R601AB_SUB_5346E0_FNV1A64: u64 = 0x747424B2D37EE3C2;
pub const R601AB_SUB_452980_SHA256: &str =
    "032890faa05e3c3fbff945897464bc9f456d2e533c41572270d733265eb373a3";
pub const R601AB_SUB_452980_FNV1A64: u64 = 0xE5CA7B16F7896DDB;
pub const R601AB_SUB_5482B0_SHA256: &str =
    "848e00e6ffbd98010e91cce612892925d483f400a284a58fe01a30f1894f816b";
pub const R601AB_SUB_5482B0_FNV1A64: u64 = 0x953CD5CBDC979B9B;
pub const R601AB_SUB_526480_SHA256: &str =
    "387afdca9494108e47c5d0ace8ea7228ad56535d6dc93f714cd06b0b7d980d2f";
pub const R601AB_SUB_526480_FNV1A64: u64 = 0xD51578E4C17B12C4;
pub const R601AB_SUB_4F21A0_SHA256: &str =
    "b2bd6f7d07dfc4286b0b3ddef52fc49ed5389cb032a1c74db89ba5b6ae40b0ee";
pub const R601AB_SUB_4F21A0_FNV1A64: u64 = 0x29107096B3EC8D5F;
pub const R601AB_SUB_452170_SHA256: &str =
    "6794adf5a90fc2bf1a4c34d75ffd4b141b54354a4bae7304be9dc9d544e4d54b";
pub const R601AB_SUB_452170_FNV1A64: u64 = 0x8CA04E67E0D8E3DA;
pub const R601AB_SUB_401530_SHA256: &str =
    "b5faddbe930cdc4a26e268158ef37c96fef19de13cb9bf64606016020df768a6";
pub const R601AB_SUB_401530_FNV1A64: u64 = 0xE41CF452A647E232;
pub const R601AB_SUB_4F02B0_SHA256: &str =
    "8ab6673408e7bd8bcca3b647c1473793d6ea12bd366676e8c879520a562a6ece";
pub const R601AB_SUB_4F02B0_FNV1A64: u64 = 0xB466D873E927D464;
pub const R601AB_5346E0_SOUND_TABLE: [u8; 860] = [
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xFF, 0xFF, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x74, 0x00, 0x35, 0x00, 0x04, 0x00, 0x02, 0x00, 0x06, 0x00, 0x05, 0x00,
    0x00, 0x00, 0x02, 0x00, 0x6E, 0x66, 0x73, 0x6B, 0x9D, 0x00, 0x10, 0x00, 0x05, 0x00, 0x01, 0x00,
    0x01, 0x00, 0x08, 0x00, 0x02, 0x00, 0x07, 0x00, 0x62, 0x75, 0x74, 0x31, 0x8C, 0x00, 0x10, 0x00,
    0x05, 0x00, 0x01, 0x00, 0x0A, 0x00, 0x08, 0x00, 0x07, 0x00, 0x0C, 0x00, 0x62, 0x75, 0x74, 0x36,
    0x89, 0x00, 0x19, 0x00, 0x05, 0x00, 0x01, 0x00, 0x0B, 0x00, 0x03, 0x00, 0x0C, 0x00, 0x11, 0x00,
    0x63, 0x67, 0x6C, 0x32, 0x0D, 0x00, 0x11, 0x00, 0x01, 0x00, 0x01, 0x00, 0x09, 0x00, 0x07, 0x00,
    0x11, 0x00, 0x12, 0x00, 0x74, 0x65, 0x61, 0x6C, 0x0D, 0x00, 0x11, 0x00, 0x01, 0x00, 0x01, 0x00,
    0x09, 0x00, 0x07, 0x00, 0x12, 0x00, 0x13, 0x00, 0x77, 0x68, 0x69, 0x74, 0x14, 0x00, 0x14, 0x00,
    0x01, 0x00, 0x01, 0x00, 0x06, 0x00, 0x06, 0x00, 0x13, 0x00, 0x14, 0x00, 0x72, 0x64, 0x6F, 0x6E,
    0x0D, 0x00, 0x0C, 0x00, 0x01, 0x00, 0x01, 0x00, 0x09, 0x00, 0x0A, 0x00, 0x14, 0x00, 0x15, 0x00,
    0x72, 0x64, 0x6F, 0x66, 0x11, 0x00, 0x10, 0x00, 0x01, 0x00, 0x01, 0x00, 0x07, 0x00, 0x08, 0x00,
    0x15, 0x00, 0x16, 0x00, 0x62, 0x75, 0x74, 0x34, 0x1C, 0x00, 0x1C, 0x00, 0x01, 0x00, 0x01, 0x00,
    0x02, 0x00, 0x02, 0x00, 0x16, 0x00, 0x17, 0x00, 0x33, 0x32, 0x62, 0x69, 0x11, 0x00, 0x10, 0x00,
    0x01, 0x00, 0x01, 0x00, 0x07, 0x00, 0x08, 0x00, 0x17, 0x00, 0x18, 0x00, 0x62, 0x75, 0x74, 0x35,
    0x10, 0x00, 0x10, 0x00, 0x01, 0x00, 0x01, 0x00, 0x08, 0x00, 0x08, 0x00, 0x18, 0x00, 0x19, 0x00,
    0x75, 0x64, 0x61, 0x31, 0x10, 0x00, 0x10, 0x00, 0x01, 0x00, 0x01, 0x00, 0x08, 0x00, 0x08, 0x00,
    0x19, 0x00, 0x1A, 0x00, 0x64, 0x64, 0x61, 0x31, 0x10, 0x00, 0x10, 0x00, 0x01, 0x00, 0x01, 0x00,
    0x08, 0x00, 0x08, 0x00, 0x1A, 0x00, 0x1B, 0x00, 0x64, 0x64, 0x61, 0x33, 0x10, 0x00, 0x10, 0x00,
    0x01, 0x00, 0x01, 0x00, 0x08, 0x00, 0x08, 0x00, 0x1B, 0x00, 0x1C, 0x00, 0x75, 0x64, 0x61, 0x32,
    0x10, 0x00, 0x10, 0x00, 0x01, 0x00, 0x01, 0x00, 0x08, 0x00, 0x08, 0x00, 0x1C, 0x00, 0x1D, 0x00,
    0x64, 0x64, 0x61, 0x32, 0x72, 0x00, 0x2E, 0x00, 0x04, 0x00, 0x02, 0x00, 0x07, 0x00, 0x09, 0x00,
    0x1D, 0x00, 0x1F, 0x00, 0x79, 0x65, 0x6C, 0x31, 0x10, 0x00, 0x0F, 0x00, 0x01, 0x00, 0x01, 0x00,
    0x08, 0x00, 0x08, 0x00, 0x1F, 0x00, 0x20, 0x00, 0x77, 0x65, 0x65, 0x6C, 0x0F, 0x00, 0x0F, 0x00,
    0x01, 0x00, 0x01, 0x00, 0x08, 0x00, 0x08, 0x00, 0x20, 0x00, 0x21, 0x00, 0x62, 0x61, 0x64, 0x67,
    0x9D, 0x00, 0x10, 0x00, 0x05, 0x00, 0x01, 0x00, 0x01, 0x00, 0x08, 0x00, 0x21, 0x00, 0x26, 0x00,
    0x6E, 0x64, 0x6E, 0x31, 0x9D, 0x00, 0x10, 0x00, 0x05, 0x00, 0x01, 0x00, 0x01, 0x00, 0x08, 0x00,
    0x26, 0x00, 0x2B, 0x00, 0x6E, 0x64, 0x68, 0x31, 0x77, 0x00, 0x10, 0x00, 0x04, 0x00, 0x01, 0x00,
    0x04, 0x00, 0x08, 0x00, 0x2B, 0x00, 0x2F, 0x00, 0x62, 0x6B, 0x30, 0x32, 0x77, 0x00, 0x10, 0x00,
    0x04, 0x00, 0x01, 0x00, 0x04, 0x00, 0x08, 0x00, 0x2F, 0x00, 0x33, 0x00, 0x62, 0x6B, 0x30, 0x31,
    0x66, 0x00, 0x19, 0x00, 0x04, 0x00, 0x01, 0x00, 0x0D, 0x00, 0x03, 0x00, 0x33, 0x00, 0x37, 0x00,
    0x62, 0x6B, 0x30, 0x33, 0x9C, 0x00, 0x1A, 0x00, 0x05, 0x00, 0x01, 0x00, 0x02, 0x00, 0x03, 0x00,
    0x37, 0x00, 0x3C, 0x00, 0x72, 0x62, 0x30, 0x34, 0x9A, 0x00, 0x1A, 0x00, 0x05, 0x00, 0x01, 0x00,
    0x03, 0x00, 0x03, 0x00, 0x3C, 0x00, 0x41, 0x00, 0x72, 0x62, 0x30, 0x32, 0x89, 0x00, 0x26, 0x00,
    0x05, 0x00, 0x02, 0x00, 0x0B, 0x00, 0x0D, 0x00, 0x41, 0x00, 0x45, 0x00, 0x72, 0x62, 0x67, 0x6C,
    0x80, 0x00, 0x12, 0x00, 0x04, 0x00, 0x01, 0x00, 0x00, 0x00, 0x07, 0x00, 0x45, 0x00, 0x49, 0x00,
    0x72, 0x62, 0x30, 0x35, 0x82, 0x00, 0x10, 0x00, 0x05, 0x00, 0x01, 0x00, 0x0F, 0x00, 0x08, 0x00,
    0x49, 0x00, 0x4E, 0x00, 0x72, 0x62, 0x30, 0x33, 0x80, 0x02, 0xE0, 0x01, 0x14, 0x00, 0x0F, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x4E, 0x00, 0x75, 0x00, 0x6D, 0x6D, 0x62, 0x67, 0x0C, 0x00, 0x0C, 0x00,
    0x01, 0x00, 0x01, 0x00, 0x0A, 0x00, 0x0A, 0x00, 0x75, 0x00, 0x76, 0x00, 0x62, 0x75, 0x70, 0x31,
    0x0C, 0x00, 0x0C, 0x00, 0x01, 0x00, 0x01, 0x00, 0x0A, 0x00, 0x0A, 0x00, 0x76, 0x00, 0x77, 0x00,
    0x62, 0x64, 0x6E, 0x31, 0x10, 0x00, 0x10, 0x00, 0x01, 0x00, 0x01, 0x00, 0x08, 0x00, 0x08, 0x00,
    0x77, 0x00, 0x78, 0x00, 0x75, 0x64, 0x61, 0x33, 0x10, 0x00, 0x10, 0x00, 0x01, 0x00, 0x01, 0x00,
    0x08, 0x00, 0x08, 0x00, 0x78, 0x00, 0x79, 0x00, 0x75, 0x64, 0x61, 0x34, 0xF4, 0x00, 0x10, 0x00,
    0x08, 0x00, 0x01, 0x00, 0x06, 0x00, 0x08, 0x00, 0x79, 0x00, 0x81, 0x00, 0x6D, 0x62, 0x30, 0x31,
    0xF4, 0x00, 0x10, 0x00, 0x08, 0x00, 0x01, 0x00, 0x06, 0x00, 0x08, 0x00, 0x81, 0x00, 0x89, 0x00,
    0x6D, 0x62, 0x30, 0x32, 0xA4, 0x00, 0x18, 0x00, 0x06, 0x00, 0x01, 0x00, 0x0E, 0x00, 0x04, 0x00,
    0x89, 0x00, 0x8F, 0x00, 0x42, 0x5F, 0x70, 0x75, 0xA4, 0x00, 0x18, 0x00, 0x06, 0x00, 0x01, 0x00,
    0x0E, 0x00, 0x04, 0x00, 0x8F, 0x00, 0x95, 0x00, 0x62, 0x70, 0x75, 0x68, 0x78, 0x00, 0x17, 0x00,
    0x04, 0x00, 0x01, 0x00, 0x04, 0x00, 0x04, 0x00, 0x95, 0x00, 0x99, 0x00, 0x42, 0x5F, 0x5F, 0x5F,
    0x79, 0x00, 0x18, 0x00, 0x04, 0x00, 0x01, 0x00, 0x03, 0x00, 0x04, 0x00, 0x99, 0x00, 0x9D, 0x00,
    0x42, 0x5F, 0x5F, 0x68, 0x79, 0x00, 0x1D, 0x00, 0x04, 0x00, 0x01, 0x00, 0x03, 0x00, 0x01, 0x00,
    0x9D, 0x00, 0xA1, 0x00, 0x42, 0x5F, 0x5F, 0x67, 0xA0, 0x00, 0xA0, 0x00, 0x05, 0x00, 0x05, 0x00,
    0x00, 0x00, 0x00, 0x00, 0xA1, 0x00, 0xAB, 0x00, 0x00, 0x00, 0x00, 0x00,
];
pub const R601AB_5346E0_SOUND_TABLE_FNV1A64: u64 = 0x832EF85DF190752A;
pub const R601AB_5346E0_SOUND_TABLE_SHA256: &str =
    "3e5f9b2891a30ad0aeac80719c7956284b386129a280c436a5ee843a9be2124b";
pub const R601AB_452980_TYPE4_RECORD: [u32; 43] = [
    0x00000005, 0x00000001, 0x000000AC, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000,
];
pub const R601AB_452980_TYPE5_REC1: [u32; 27] = [
    0x00000001, 0x6F727545, 0x6E616570, 0x756F5420, 0x00000072, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000001, 0x00000002, 0x00000001, 0x00000002, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000002, 0x00000000, 0x00000000, 0x00000002, 0x00000000,
    0x00000000, 0x00000002, 0x00000000,
];
pub const R601AB_452980_TYPE6_REC1: [u32; 84] = [
    0x00000001, 0x00000000, 0x00000000, 0x00000003, 0x00000005, 0x00000002, 0x00000002, 0x00000000,
    0x459C4000, 0x455AC000, 0x451C4000, 0x44BB8000, 0x44960000, 0x42C80000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000002, 0x00000003, 0x3ECCCCCD, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000001, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000004, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R601AB_452980_TYPE6_REC2: [u32; 84] = [
    0x00000002, 0x00000000, 0x00000000, 0x00000003, 0x00000005, 0x00000002, 0x00000002, 0x00000000,
    0x461C4000, 0x45DAC000, 0x459C4000, 0x453B8000, 0x45160000, 0x42C80000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000002, 0x00000003, 0x3F000000, 0x00000000, 0x00000001, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000004, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000005, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R601AB_5482B0_SLOT1_OLD_BASE: u32 = 0x063EEEB0;
pub const R601AB_5482B0_SLOT1_RECORD: [u8; 136] = [
    0x42, 0x4E, 0x4B, 0x6C, 0x04, 0x00, 0x04, 0x00, 0x88, 0x00, 0x00, 0x00, 0xE0, 0x10, 0x01, 0x00,
    0xFF, 0xFF, 0xFF, 0xFF, 0xD4, 0xEE, 0x3E, 0x06, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x08, 0xEF, 0x3E, 0x06, 0x50, 0x54, 0x00, 0x01, 0x06, 0x01, 0x5A, 0x0A, 0x01, 0x0C, 0x13, 0x01,
    0x64, 0xFD, 0x85, 0x02, 0x4D, 0xC4, 0x86, 0x02, 0x00, 0xE9, 0x87, 0x02, 0x4D, 0xC0, 0x91, 0x01,
    0x64, 0x92, 0x01, 0x02, 0x88, 0x04, 0x00, 0x00, 0x00, 0x88, 0x8A, 0x04, 0x38, 0xEF, 0x3E, 0x06,
    0x93, 0x04, 0x00, 0x00, 0x00, 0x00, 0xFF, 0x00, 0x50, 0x54, 0x00, 0x01, 0x06, 0x01, 0x5A, 0x13,
    0x01, 0x64, 0xFD, 0x85, 0x02, 0x3A, 0xAC, 0x86, 0x02, 0x26, 0x61, 0x87, 0x02, 0x3A, 0xA9, 0x91,
    0x01, 0x64, 0x92, 0x01, 0x02, 0x88, 0x04, 0x00, 0x00, 0x9C, 0x10, 0x8A, 0x04, 0xC0, 0x8A, 0x3F,
    0x06, 0x93, 0x04, 0x00, 0x00, 0x00, 0x00, 0xFF,
];
pub const R601AB_5482B0_SLOT3_OLD_BASE: u32 = 0x06529258;
pub const R601AB_5482B0_SLOT3_RECORD: [u8; 140] = [
    0x42, 0x4E, 0x4B, 0x6C, 0x02, 0x00, 0x04, 0x00, 0x8C, 0x00, 0x00, 0x00, 0x74, 0x92, 0x52, 0x06,
    0x90, 0x92, 0x52, 0x06, 0xAC, 0x92, 0x52, 0x06, 0xC8, 0x92, 0x52, 0x06, 0x50, 0x54, 0x00, 0x01,
    0x06, 0x01, 0x19, 0xFD, 0x85, 0x02, 0x31, 0xE4, 0x83, 0x01, 0x07, 0x88, 0x04, 0x00, 0x00, 0x00,
    0x8C, 0x8A, 0x04, 0xE4, 0x92, 0x52, 0x06, 0xFF, 0x50, 0x54, 0x00, 0x01, 0x06, 0x01, 0x19, 0xFD,
    0x85, 0x02, 0x2E, 0xC0, 0x83, 0x01, 0x07, 0x88, 0x04, 0x00, 0x00, 0x1B, 0x54, 0x8A, 0x04, 0xAC,
    0xAD, 0x52, 0x06, 0xFF, 0x50, 0x54, 0x00, 0x01, 0x06, 0x01, 0x19, 0xFD, 0x85, 0x02, 0x37, 0x16,
    0x83, 0x01, 0x07, 0x88, 0x04, 0x00, 0x00, 0x34, 0x68, 0x8A, 0x04, 0xC0, 0xC6, 0x52, 0x06, 0xFF,
    0x50, 0x54, 0x00, 0x01, 0x06, 0x01, 0x19, 0xFD, 0x85, 0x02, 0x40, 0xFE, 0x83, 0x01, 0x07, 0x88,
    0x04, 0x00, 0x00, 0x51, 0xF0, 0x8A, 0x04, 0x48, 0xE4, 0x52, 0x06, 0xFF,
];
pub const R601AB_4F02B0_MATRICES: [[u32; 9]; 7] = [
    [
        0xBF170CCD, 0xBDBF1819, 0xBF4D4D90, 0x00000000, 0x3F7E48DF, 0xBDECAF92, 0x3F4EB01B,
        0xBD8BA765, 0xBF1609B3,
    ], // gstatecheck
    [
        0xBF58D14C, 0xBDA2BE53, 0xBF0694FC, 0x00000000, 0x3F7D1FE6, 0xBE190BB1, 0x3F081C5B,
        0xBE019EFD, 0xBF5661DC,
    ], // gstatecheck2
    [
        0xBF1AB227, 0xBD7DB51A, 0xBF4B5B2F, 0x00000000, 0x3F7F39AC, 0xBD9F35AE, 0x3F4BF935,
        0xBD406A2D, 0xBF1A3A4E,
    ], // inputlive
    [
        0xBF1ED1B1, 0xBDA55CEC, 0xBF47B67E, 0x00000000, 0x3F7EA3C6, 0xBDD2D7B6, 0x3F48C79B,
        0xBD82CDD6, 0xBF1DF9A8,
    ], // inputlive2
    [
        0xBF265A3F, 0xBD9D8E43, 0xBF4195A3, 0x00000000, 0x3F7EAF75, 0xBDCF48EB, 0x3F429571,
        0xBD86B25B, 0xBF257F8E,
    ], // pairfinal
    [
        0x3F800000, 0x00000000, 0x00000000, 0x00000000, 0x3F800000, 0x00000000, 0x00000000,
        0x00000000, 0x3F800000,
    ], // dialog
    [
        0x3F7FD506, 0xBC4D802F, 0xBD0B20C5, 0x00000000, 0x3F702665, 0xBEB15BB4, 0x3D144F7F,
        0x3EB13DEE, 0x3F6FFE14,
    ], // pause
];
pub const R601AB_401530_OBSERVED: [R601ab401530Obs; 56] = [
    R601ab401530Obs {
        now: 559,
        flags: 5,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // pairfinal slot 0
    R601ab401530Obs {
        now: 559,
        flags: 11,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // pairfinal slot 1
    R601ab401530Obs {
        now: 559,
        flags: 11,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // pairfinal slot 2
    R601ab401530Obs {
        now: 559,
        flags: 11,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // pairfinal slot 3
    R601ab401530Obs {
        now: 559,
        flags: 11,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // pairfinal slot 4
    R601ab401530Obs {
        now: 559,
        flags: 11,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // pairfinal slot 5
    R601ab401530Obs {
        now: 559,
        flags: 11,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // pairfinal slot 6
    R601ab401530Obs {
        now: 559,
        flags: 11,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // pairfinal slot 7
    R601ab401530Obs {
        now: 466,
        flags: 5,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // gstatecheck slot 0
    R601ab401530Obs {
        now: 466,
        flags: 11,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // gstatecheck slot 1
    R601ab401530Obs {
        now: 466,
        flags: 11,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // gstatecheck slot 2
    R601ab401530Obs {
        now: 466,
        flags: 11,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // gstatecheck slot 3
    R601ab401530Obs {
        now: 466,
        flags: 11,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // gstatecheck slot 4
    R601ab401530Obs {
        now: 466,
        flags: 11,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // gstatecheck slot 5
    R601ab401530Obs {
        now: 466,
        flags: 11,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // gstatecheck slot 6
    R601ab401530Obs {
        now: 466,
        flags: 11,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // gstatecheck slot 7
    R601ab401530Obs {
        now: 468,
        flags: 5,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // gstatecheck2 slot 0
    R601ab401530Obs {
        now: 468,
        flags: 11,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // gstatecheck2 slot 1
    R601ab401530Obs {
        now: 468,
        flags: 11,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // gstatecheck2 slot 2
    R601ab401530Obs {
        now: 468,
        flags: 11,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // gstatecheck2 slot 3
    R601ab401530Obs {
        now: 468,
        flags: 11,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // gstatecheck2 slot 4
    R601ab401530Obs {
        now: 468,
        flags: 11,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // gstatecheck2 slot 5
    R601ab401530Obs {
        now: 468,
        flags: 11,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // gstatecheck2 slot 6
    R601ab401530Obs {
        now: 468,
        flags: 11,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // gstatecheck2 slot 7
    R601ab401530Obs {
        now: 669,
        flags: 5,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // inputlive slot 0
    R601ab401530Obs {
        now: 669,
        flags: 11,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // inputlive slot 1
    R601ab401530Obs {
        now: 669,
        flags: 11,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // inputlive slot 2
    R601ab401530Obs {
        now: 669,
        flags: 11,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // inputlive slot 3
    R601ab401530Obs {
        now: 669,
        flags: 11,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // inputlive slot 4
    R601ab401530Obs {
        now: 669,
        flags: 11,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // inputlive slot 5
    R601ab401530Obs {
        now: 669,
        flags: 11,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // inputlive slot 6
    R601ab401530Obs {
        now: 669,
        flags: 11,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // inputlive slot 7
    R601ab401530Obs {
        now: 674,
        flags: 5,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // inputlive2 slot 0
    R601ab401530Obs {
        now: 674,
        flags: 11,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // inputlive2 slot 1
    R601ab401530Obs {
        now: 674,
        flags: 11,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // inputlive2 slot 2
    R601ab401530Obs {
        now: 674,
        flags: 11,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // inputlive2 slot 3
    R601ab401530Obs {
        now: 674,
        flags: 11,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // inputlive2 slot 4
    R601ab401530Obs {
        now: 674,
        flags: 11,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // inputlive2 slot 5
    R601ab401530Obs {
        now: 674,
        flags: 11,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // inputlive2 slot 6
    R601ab401530Obs {
        now: 674,
        flags: 11,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // inputlive2 slot 7
    R601ab401530Obs {
        now: 0,
        flags: 0,
        field684: 0,
        prog: None,
    }, // dialog slot 0
    R601ab401530Obs {
        now: 0,
        flags: 0,
        field684: 0,
        prog: None,
    }, // dialog slot 1
    R601ab401530Obs {
        now: 0,
        flags: 0,
        field684: 0,
        prog: None,
    }, // dialog slot 2
    R601ab401530Obs {
        now: 0,
        flags: 0,
        field684: 0,
        prog: None,
    }, // dialog slot 3
    R601ab401530Obs {
        now: 0,
        flags: 0,
        field684: 0,
        prog: None,
    }, // dialog slot 4
    R601ab401530Obs {
        now: 0,
        flags: 0,
        field684: 0,
        prog: None,
    }, // dialog slot 5
    R601ab401530Obs {
        now: 0,
        flags: 0,
        field684: 0,
        prog: None,
    }, // dialog slot 6
    R601ab401530Obs {
        now: 0,
        flags: 0,
        field684: 0,
        prog: None,
    }, // dialog slot 7
    R601ab401530Obs {
        now: 470,
        flags: 5,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // pause slot 0
    R601ab401530Obs {
        now: 470,
        flags: 11,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // pause slot 1
    R601ab401530Obs {
        now: 470,
        flags: 11,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // pause slot 2
    R601ab401530Obs {
        now: 470,
        flags: 11,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // pause slot 3
    R601ab401530Obs {
        now: 470,
        flags: 11,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // pause slot 4
    R601ab401530Obs {
        now: 470,
        flags: 11,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // pause slot 5
    R601ab401530Obs {
        now: 470,
        flags: 11,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // pause slot 6
    R601ab401530Obs {
        now: 470,
        flags: 11,
        field684: 0,
        prog: Some(R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        }),
    }, // pause slot 7
];
pub const R601AB_452170_CAR_RECORD: [u32; 42] = [
    0x00000008, 0x00000001, 0x000000A8, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000,
];

// ===========================================================================
// sub_5346E0 @ 0x005346E0 — 4-byte sound-name lookup in the 43-entry table.
//
// Disassembly: 0x0053471C..0x00534743 compares `a1` with table entry i's
// 4-byte name at 0x8ACEC8 + 20*i + 0x10 via strncmp_(a1, name, 4).  A hit
// calls sub_54CFA0(dword_729290, a1) and stores the result in *out, returning
// i.  A miss calls sub_526460, stores *out, then sub_535060 and strncpy_s
// (sub_54D020) into table[result]+0x10.
// ===========================================================================

pub const R601AB_5346E0_SOUND_COUNT: usize = 43;
pub const R601AB_5346E0_DIALOG_BANK_PTR: u32 = 0x0321_D740;
pub const R601AB_5346E0_DIALOG_BANK_COUNT: u32 = 324;
/// (bank entry index, little-endian key, byte offset from bank base), in the
/// reverse-search order used by sub_54CFA0 (highest index first).
pub const R601AB_5346E0_BANK_ENTRIES: [(u32, u32, u32); 4] = [
    (321, 0x6B73_666E, 6_787_464), // "nfsk"
    (61, 0x3674_7562, 4_502_200),  // "but6"
    (56, 0x3174_7562, 4_491_352),  // "but1"
    (2, 0x6762_6D6D, 1_231_440),   // "mmbg"
];

/// strncmp_(a1, table_name, 4) == 0 over the 20-byte table record.
pub fn r601ab_5346e0_name_matches(table: &[u8; 860], index: usize, key: &[u8]) -> bool {
    let name = &table[index * 20 + 16..index * 20 + 20];
    for (i, &b) in name.iter().enumerate() {
        let a = key.get(i).copied().unwrap_or(0);
        if a != b {
            return false;
        }
        if a == 0 {
            return true;
        }
    }
    true
}

/// The loop `for (i = 0; i < count; ++i) if (strncmp_(a1, name, 4) == 0) return i`.
pub fn r601ab_5346e0_lookup(table: &[u8; 860], count: usize, key: &[u8]) -> Option<usize> {
    (0..count).find(|&i| r601ab_5346e0_name_matches(table, i, key))
}

/// sub_54CFA0: reverse scan of the bank's (key, offset) pairs.
pub fn r601ab_54cfa0_lookup(entries: &[(u32, u32)], key: u32) -> Option<(usize, u32)> {
    entries
        .iter()
        .enumerate()
        .rev()
        .find(|(_, e)| e.0 == key)
        .map(|(i, e)| (i, e.1))
}

/// Hit path of sub_5346E0: table index plus the value written to `*out`
/// (`bank_base + bank_offset`).
pub fn r601ab_5346e0_hit_out(name: &[u8; 4]) -> Option<(usize, u32)> {
    let index = r601ab_5346e0_lookup(&R601AB_5346E0_SOUND_TABLE, R601AB_5346E0_SOUND_COUNT, name)?;
    let key = u32::from_le_bytes(*name);
    let (_entry, offset) = r601ab_5346e0_bank_lookup(key)?;
    Some((index, R601AB_5346E0_DIALOG_BANK_PTR.wrapping_add(offset)))
}

/// Reverse scan over the four dump-observed bank entries.
pub fn r601ab_5346e0_bank_lookup(key: u32) -> Option<(u32, u32)> {
    R601AB_5346E0_BANK_ENTRIES
        .iter()
        .find(|&&(_, k, _)| k == key)
        .map(|&(i, _, off)| (i, off))
}

// ===========================================================================
// sub_452980 @ 0x00452980 — record class classifier.
//
// 451090(4,&a1,&a2,v5,0) reads type-4 records until record[0]==a1 and (when
// dword_5B0718[4] > 1) record[1]==a2.  v11 = v5[a3+2]; -1 exits.  451120 reads
// type-5 record with field0==a2, then 451150 reads type-6 record with
// field0==v6[a3+13].  sub_453090(&v4) is v4[1] (disasm: lea eax,[ebp-0x1fa];
// call 453090; Hex-Rays printed v4[0]).
// ===========================================================================

pub const R601AB_452980_A1: u32 = 1;
pub const R601AB_452980_A2: u32 = 1;
pub const R601AB_452980_FILTER_FIELDS: u32 = 2;
pub const R601AB_452980_5B0718_4_5_6: [u32; 3] = [2, 1, 1];
pub const R601AB_452980_5B0734_4_5_6: [u32; 3] = [172, 108, 336];

/// 450EC0's record filter (a1 = first dword, optional second dword).
pub fn r601ab_452980_filter(record: &[u32], a1: u32, a2: u32, filter_fields: u32) -> bool {
    record[0] != 0 && record[0] == a1 && (filter_fields <= 1 || record[1] == a2)
}

/// Tail of sub_452980: `if (v4[1] != 0) { if (v11 == 0) 0 else 3 } else if
/// (v11 <= 2) v11 else 3`.
pub fn r601ab_452980_classify(v11: i32, type6_d1: u32) -> i32 {
    if type6_d1 != 0 {
        if v11 == 0 {
            0
        } else {
            3
        }
    } else if v11 <= 2 {
        v11
    } else {
        3
    }
}

/// Full observed shape of sub_452980 over one record of each type.  `None`
/// means the fread loop ran past the end of that CDB file (or the record was
/// not found); 451090's failure makes the caller return -1.
pub fn r601ab_452980(
    a1: u32,
    a2: u32,
    a3: usize,
    type4: Option<&[u32; 43]>,
    type5: Option<&[u32; 27]>,
    type6: Option<&[u32; 84]>,
) -> i32 {
    let Some(t4) = type4 else { return -1 };
    if !r601ab_452980_filter(t4, a1, a2, R601AB_452980_FILTER_FIELDS) {
        return -1;
    }
    let v11 = t4[a3 + 2] as i32;
    if v11 == -1 {
        return -1;
    }
    let Some(t5) = type5 else { return -1 };
    let want6 = t5[a3 + 13];
    let Some(t6) = type6 else { return -1 };
    if t6[0] != want6 {
        return -1;
    }
    r601ab_452980_classify(v11, t6[1])
}

// ---------------------------------------------------------------------------
// Round 643 group4: seven-dump >> 452980 live record oracle.
//
// Every dump has FILE structs for the CDB record streams (FILE* values
// 0x5C4626 type4, 0x5C45A4 type5, 0x5C458A type6 in all seven dumps).  The
// buffered record bytes are identical in all seven dumps; only their heap
// addresses differ.  Derivation: _base+0x58 (1 type4 record), _base+0x94
// (11 type5 records; _ptr at +0x100, _cnt 0x438) and _base+0x208
// (11 type6 records; _ptr at +0x4a8, _cnt 0xC10).  Unicorn ran the dump's
// own 452980 body plus 451090/451120/451150/450EC0, stubbing only the
// one-record FILE* fetch 4536F0 with those live buffers (oracle_u4_452980.py).
// Oracle returns, per dump, for (a1,a2,a3): (1,1,0) -1; (5,1,0) 3;
// (5,1,1) 0.  a1=5 is the record's own header word, which selects the live
// type-4 record; (1,1,0) is the real current-call state (7C4B80=7C4CE0=1).
// ---------------------------------------------------------------------------
pub const R643U4_452980_T4_START: [u32; 7] = [
    0x001C_7AD0,
    0x001E_7878,
    0x001E_7878,
    0x001F_7860,
    0x001E_7860,
    0x001F_7790,
    0x001E_77A0,
];
pub const R643U4_452980_T5_START: [u32; 7] = [
    0x001C_29D4,
    0x001E_277C,
    0x001E_277C,
    0x001F_2764,
    0x001E_2764,
    0x001F_2694,
    0x001E_26A4,
];
pub const R643U4_452980_T6_START: [u32; 7] = [
    0x001C_1A88,
    0x001E_1830,
    0x001E_1830,
    0x001F_1818,
    0x001E_1818,
    0x001F_1748,
    0x001E_1758,
];
pub const R643U4_452980_FILE_PTRS: [u32; 3] = [0x005C_4626, 0x005C_45A4, 0x005C_458A];
pub const R643U4_452980_RECORD_COUNTS: [u32; 3] = [1, 11, 11];
pub const R643U4_452980_RECORD_STRIDES: [u32; 3] = [172, 108, 336];
pub const R643U4_452980_T4_SHA256: &str =
    "0a19d05a1eed075415987b0469e98ee906d0b93e8c5ffb17ad859e15cec37f75";
pub const R643U4_452980_T5_SHA256: &str =
    "13509df6448d4c4c2c1fcee27221ca084c478dc9dab8f9df56b110b39d4e7425";
pub const R643U4_452980_T6_SHA256: &str =
    "121e603a9afea9e5ed6c8143d748fc137e97029e0dd68bb8333ba39d81f009d2";

// ===========================================================================
// sub_5482B0 @ 0x005482B0 — rebase one BNK record and its internal pointers.
//
// byte_9EF370 gate; 548280(slot) = record[8] (size); memmove via 548660 from
// old base to new base; kind==4 relocates dwords at +20 + 4*i, other kinds at
// +12 + 4*i, for i < u16[record+6]; finally table[3*slot] = new base.
// ===========================================================================

pub const R601AB_5482B0_FLAG: u8 = 1;
/// (kind, count, size) of the eight BNK records in pairfinal; dialog dump has
/// only slot 0 populated: (4, 38, 768).
pub const R601AB_5482B0_SLOT_SUMMARY: [(u8, u16, i32); 8] = [
    (4, 84, 1072),
    (4, 4, 136),
    (4, 128, 2512),
    (2, 4, 140),
    (2, 58, 1628),
    (4, 70, 1936),
    (2, 8, 336),
    (2, 75, 2196),
];
pub const R601AB_5482B0_DIALOG_SLOT0: (u8, u16, i32) = (4, 38, 768);

pub fn r601ab_5482b0_gate(flag: u8) -> Result<(), i32> {
    if flag == 0 {
        Err(-10)
    } else {
        Ok(())
    }
}

pub fn r601ab_5482b0_record_size(record: &[u8]) -> i32 {
    i32::from_le_bytes([record[8], record[9], record[10], record[11]])
}

pub fn r601ab_5482b0_kind(record: &[u8]) -> u8 {
    record[4]
}

pub fn r601ab_5482b0_count(record: &[u8]) -> u16 {
    u16::from_le_bytes([record[6], record[7]])
}

/// Relocate the nonzero pointer fields of one record in place.
pub fn r601ab_5482b0_rebase(record: &mut [u8], old_base: u32, new_base: u32) -> Result<(), i32> {
    if record.len() < 12 {
        return Err(-1);
    }
    let kind = record[4];
    let count = u16::from_le_bytes([record[6], record[7]]) as usize;
    let field = if kind == 4 { 20usize } else { 12usize };
    if field + count * 4 > record.len() {
        return Err(-1);
    }
    for i in 0..count {
        let at = field + i * 4;
        let old = u32::from_le_bytes(record[at..at + 4].try_into().unwrap());
        if old != 0 {
            let new = new_base.wrapping_add(old.wrapping_sub(old_base));
            record[at..at + 4].copy_from_slice(&new.to_le_bytes());
        }
    }
    Ok(())
}

// ===========================================================================
// sub_526480 @ 0x00526480 — build a speech path and issue a load command.
// ===========================================================================

pub const R601AB_526480_PREFIX: &str = "Data\\Audio\\Speech\\";
pub const R601AB_526480_FORMAT: &str = "%s%s\\%s";
pub const R601AB_526480_SUFFIX: &str = "sp";
pub const R601AB_526480_NAMES: [&str; 8] = [
    "pgnorm", "pgknoc", "pgbegt", "pgexpt", "pgcop", "pgcirc", "pgcirtor", "pgcirKO",
];
pub const R601AB_526480_LOCALES: [&str; 6] = [
    "English", "German", "French", "Spanish", "Italian", "Swedish",
];
pub const R601AB_526480_7C4BEC: u32 = 0;
pub const R601AB_526480_7C4BF4: u32 = 0;
pub const R601AB_526480_7C3C10: u32 = 0;
pub const R601AB_526480_87F340: u32 = 0;
pub const R601AB_526480_5AEBF4: u32 = 1;

pub fn r601ab_526480_build_path(
    prefix: &str,
    locale_index: usize,
    name_index: usize,
    mode: u32,
    variant: u32,
) -> String {
    let mut s = format!(
        "{}{}\\{}",
        prefix, R601AB_526480_LOCALES[locale_index], R601AB_526480_NAMES[name_index]
    );
    if mode == 1 && variant != 4 {
        s.push_str(R601AB_526480_SUFFIX);
    }
    s
}

/// `if (a1 == 0) sub_4206F0(path, 1, 0); else { sub_4206F0(path, 2, 0);
/// dword_87F340 = 1; }`
pub fn r601ab_526480_load_command(a1: u32) -> (u32, bool) {
    if a1 == 0 {
        (1, false)
    } else {
        (2, true)
    }
}

// ===========================================================================
// sub_4F21A0 @ 0x004F21A0 — claim one of eight network slots.
// ===========================================================================

pub const R601AB_4F21A0_GATE: u32 = 0;
pub const R601AB_4F21A0_CS: u32 = 0;
pub const R601AB_4F21A0_SLOTS: [u16; 8] = [0; 8];
pub const R601AB_4F21A0_C2: u16 = 0;
pub const R601AB_4F21A0_PTRS: [u32; 8] = [0; 8];

pub fn r601ab_4f21a0_claimable(gate: u32, slot: i32) -> bool {
    gate == 0 && (0..=7).contains(&slot)
}

/// 18-byte packet: `0x11` followed by the eight u16 slots (16 bytes).
pub fn r601ab_4f21a0_payload(slots: &[u16; 8]) -> [u8; 18] {
    let mut out = [0u8; 18];
    out[0] = 0x11;
    for (i, &s) in slots.iter().enumerate() {
        out[1 + 2 * i..3 + 2 * i].copy_from_slice(&s.to_le_bytes());
    }
    out
}

/// Empty-slot branch: set slot to 2, set word_8264C2=1, build the payload.
/// Returns None for an already occupied slot.
pub fn r601ab_4f21a0_claim(slots: &mut [u16; 8], c2: &mut u16, slot: usize) -> Option<[u8; 18]> {
    if slots[slot] != 0 {
        return None;
    }
    slots[slot] = 2;
    *c2 = 1;
    Some(r601ab_4f21a0_payload(slots))
}

// Round 643 group4: live zero-slot state oracle for 4F21A0
// (oracle_u4_4f21a0.py).  Seven dumps have gate dword_8244D4=0, lock pointer
// dword_824440=0, slot words 8x0, c2 word 0, ptr array 8x0.  Unicorn runs the
// dump's 4F21A0 body; only 4F2CA0 (no-op recorder, sees EAX=0x38),
// Enter/LeaveCriticalSection (IAT -> ret-4 thunks) and 4FB400(chan 0,
// payload, len 0x12; recorder) are stubbed.  Every dump: slot 0/3/7 ->
// slot word=2, word_8264C2=1, payload 18 bytes = 0x11 + 8 LE u16 slot words
// with the claimed word=2, calls = [4F2CA0(0x38), 4FB400(0,buf,0x12)]; a
// second call on the now-nonzero slot only takes lock/unlock after 4F2CA0
// (no payload, c2 stays 1); slot 8, -1 and 0xFFFFFFFF only call 4F2CA0(0x38)
// with no slot/c2 write.
pub const R643U4_4F21A0_4F2CA0_ARG: u32 = 0x38;
pub const R643U4_4F21A0_PAYLOAD_LEN: u32 = 0x12;
pub const R643U4_4F21A0_CLAIM_SLOTS: [usize; 3] = [0, 3, 7];
pub const R643U4_4F21A0_REJECT_SLOTS: [i32; 3] = [8, -1, -1];
pub const R643U4_4F21A0_SLOT0_PAYLOAD: [u8; 18] = [
    0x11, 0x02, 0x00, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];

// ===========================================================================
// sub_452170 @ 0x00452170 — build one save record and bump the Car.CDB counter.
// ===========================================================================

pub const R601AB_452170_RECORD_SIZE: usize = 168;
pub const R601AB_452170_CACHE_LEN: usize = 60;
pub const R601AB_452170_CACHE_UNIQUE: (i32, i32) = (-1, 1);
pub const R601AB_452170_5B0718_1: u32 = 2;
pub const R601AB_452170_5B0734_1: u32 = 168;

/// 44FEE0 scans the 60 in-memory records for an index equal to a2.
/// Every slot index in all seven dumps is -1, so a2=0 misses.
pub fn r601ab_452170_cache_index(a2: i32) -> Option<usize> {
    if a2 == R601AB_452170_CACHE_UNIQUE.0 {
        Some(0)
    } else {
        None
    }
}

/// Observed control flow: zero 168 bytes, read frame, store frame[1] and
/// increment it, write frame, store a1/a2, commit.
pub fn r601ab_452170_step(
    frame: &mut [u32; 42],
    a1: u32,
    a2: u32,
    out: &mut [u32; 42],
    read_ok: bool,
    write_ok: bool,
    commit_ok: bool,
) -> bool {
    out.fill(0);
    if !read_ok {
        return false;
    }
    out[1] = frame[1];
    frame[1] = frame[1].wrapping_add(1);
    if !write_ok {
        return false;
    }
    out[0] = a1;
    out[2] = a2;
    commit_ok
}

// ===========================================================================
// sub_401530 @ 0x00401530 — racer "active race" predicate.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R601ab401530Prog {
    pub v24: u32,
    pub v2c: u32,
    pub v30: u32,
    pub v38: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R601ab401530Obs {
    pub now: u32,
    pub flags: u32,
    pub field684: i32,
    pub prog: Option<R601ab401530Prog>,
}

pub fn r601ab_401530(flags: u32, field684: i32, prog: Option<&R601ab401530Prog>, now: u32) -> bool {
    if flags & 1 == 0 {
        return false;
    }
    if field684 == 3 {
        return false;
    }
    if flags & 1 != 0 && field684 == 4 {
        return false;
    }
    let Some(p) = prog else { return false };
    if (now as i32) <= p.v38 {
        return false;
    }
    (p.v2c as i32) > 0x4000_0000 || p.v30 != 0 || p.v24 != 0
}

// ===========================================================================
// sub_4F02B0 @ 0x004F02B0 — polar yaw/pitch turns and 3x3 matrix product.
// ===========================================================================

pub const R601AB_4F02B0_59A350_BITS: u32 = 0xBF00_0000;
pub const R601AB_4F02B0_59A354_BITS: u64 = 0xBFD0_0000_0000_0000;

/// `sub_54B9E0(R_y(cos_yaw,sin_yaw), R_x(cos_pitch,sin_pitch))`.
pub fn r601ab_4f02b0_matrix(
    cos_yaw: f32,
    sin_yaw: f32,
    cos_pitch: f32,
    sin_pitch: f32,
) -> [f32; 9] {
    let ry = crate::retail_dump_align592_w2a::r592_y_rotation_from_cos_sin(cos_yaw, sin_yaw);
    let rx = crate::retail_dump_align592_w2a::r592_x_rotation_from_cos_sin(cos_pitch, sin_pitch);
    crate::retail_dump_align592_w2a::r592_mat3_mul(ry, rx)
}

/// yaw = atan2(x,z)/(2*pi) + a2 - 0.5, pitch = atan2(sqrt(x*x+z*z),y)/(2*pi)
/// - 0.25.  547250 = fpatan * dbl_5A9E78 (0.159154958 = 1/(2*pi)).
pub fn r601ab_4f02b0_turns(x: f32, y: f32, z: f32, a2: f64) -> (f32, f32) {
    let two_pi = 2.0 * std::f64::consts::PI;
    let yaw = ((f64::from(x.atan2(z)) / two_pi) + a2 - 0.5) as f32;
    let radius = (z * z + x * x).sqrt();
    let pitch = ((f64::from(radius.atan2(y)) / two_pi) - 0.25) as f32;
    (yaw, pitch)
}

// ===========================================================================
// tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r601ab_5346e0_sound_lookup_and_dialog_bank_offsets_match_dump() {
        assert_eq!(R601AB_5346E0_SOUND_COUNT, 43);
        assert_eq!(R601AB_5346E0_SOUND_TABLE.len(), 860);
        assert_eq!(
            r601ab_fnv1a64(&R601AB_5346E0_SOUND_TABLE),
            R601AB_5346E0_SOUND_TABLE_FNV1A64
        );
        assert_eq!(
            R601AB_5346E0_SOUND_TABLE_SHA256,
            "3e5f9b2891a30ad0aeac80719c7956284b386129a280c436a5ee843a9be2124b"
        );
        let name = |i: usize| -> [u8; 4] {
            R601AB_5346E0_SOUND_TABLE[i * 20 + 16..i * 20 + 20]
                .try_into()
                .unwrap()
        };
        assert_eq!(&name(1), b"nfsk");
        assert_eq!(&name(2), b"but1");
        assert_eq!(&name(3), b"but6");
        assert_eq!(&name(30), b"mmbg");
        assert_eq!(&name(0), b"\0\0\0\0");
        assert_eq!(&name(42), b"\0\0\0\0");
        let t = &R601AB_5346E0_SOUND_TABLE;
        assert_eq!(r601ab_5346e0_lookup(t, 43, b"nfsk"), Some(1));
        assert_eq!(r601ab_5346e0_lookup(t, 43, b"but1"), Some(2));
        assert_eq!(r601ab_5346e0_lookup(t, 43, b"but6"), Some(3));
        assert_eq!(r601ab_5346e0_lookup(t, 43, b"mmbg"), Some(30));
        assert_eq!(r601ab_5346e0_lookup(t, 43, b"zzzz"), None);
        assert_eq!(r601ab_5346e0_lookup(t, 43, b"but"), None);
        assert_eq!(r601ab_5346e0_lookup(t, 43, b""), Some(0));
        assert_eq!(R601AB_5346E0_DIALOG_BANK_PTR, 0x0321_D740);
        assert_eq!(R601AB_5346E0_DIALOG_BANK_COUNT, 324);
        assert_eq!(r601ab_5346e0_hit_out(b"nfsk"), Some((1, 59_336_904)));
        assert_eq!(r601ab_5346e0_hit_out(b"but1"), Some((2, 57_040_792)));
        assert_eq!(r601ab_5346e0_hit_out(b"but6"), Some((3, 57_051_640)));
        assert_eq!(r601ab_5346e0_hit_out(b"mmbg"), Some((30, 53_780_880)));
        assert_eq!(r601ab_5346e0_hit_out(b"zzzz"), None);
        // reverse scan picks the last occurrence in the bank table
        assert_eq!(
            r601ab_54cfa0_lookup(&[(7, 100), (7, 200), (8, 300)], 7),
            Some((1, 200))
        );
    }

    #[test]
    fn r601ab_452980_type4_filter_rejects_dump_trophy_record() {
        assert_eq!(&R601AB_452980_TYPE4_RECORD[..3], &[5, 1, 172]);
        assert_eq!(R601AB_452980_FILTER_FIELDS, 2);
        assert_eq!(R601AB_452980_5B0718_4_5_6, [2, 1, 1]);
        assert_eq!(R601AB_452980_5B0734_4_5_6, [172, 108, 336]);
        assert!(!r601ab_452980_filter(&R601AB_452980_TYPE4_RECORD, 1, 1, 2));
        // 451090 reads record i>=1; the single 172-byte record is i=0, so the
        // fread loop ends without a match and v10==0 -> -1.
        assert_eq!(
            r601ab_452980(
                1,
                1,
                0,
                None,
                Some(&R601AB_452980_TYPE5_REC1),
                Some(&R601AB_452980_TYPE6_REC1)
            ),
            -1
        );
        assert_eq!(
            r601ab_452980(
                1,
                1,
                0,
                Some(&R601AB_452980_TYPE4_RECORD),
                Some(&R601AB_452980_TYPE5_REC1),
                Some(&R601AB_452980_TYPE6_REC1)
            ),
            -1
        );
        assert_eq!(R601AB_452980_TYPE5_REC1[0], 1);
        assert_eq!(R601AB_452980_TYPE5_REC1[13], 1);
        assert_eq!(R601AB_452980_TYPE5_REC1[14], 2);
        assert_eq!(R601AB_452980_TYPE6_REC1[0], 1);
        assert_eq!(R601AB_452980_TYPE6_REC1[1], 0);
        assert_eq!(R601AB_452980_TYPE6_REC2[0], 2);
        assert_eq!(R601AB_452980_TYPE6_REC2[1], 0);
        // Same header bytes with a matching filter: a3=0 looks up type-6
        // record 1 (v11=172>2 -> 3), a3=1 looks up record 2 (v11=0 -> 0).
        let mut t4 = R601AB_452980_TYPE4_RECORD;
        t4[0] = 1;
        t4[1] = 1;
        assert_eq!(
            r601ab_452980(
                1,
                1,
                0,
                Some(&t4),
                Some(&R601AB_452980_TYPE5_REC1),
                Some(&R601AB_452980_TYPE6_REC1)
            ),
            3
        );
        assert_eq!(
            r601ab_452980(
                1,
                1,
                1,
                Some(&t4),
                Some(&R601AB_452980_TYPE5_REC1),
                Some(&R601AB_452980_TYPE6_REC2)
            ),
            0
        );
        assert_eq!(r601ab_452980_classify(0, 1), 0);
        assert_eq!(r601ab_452980_classify(1, 1), 3);
        assert_eq!(r601ab_452980_classify(2, 0), 2);
        assert_eq!(r601ab_452980_classify(3, 0), 3);
    }

    #[test]
    fn r601ab_5482b0_rebases_dump_bnk_records() {
        assert_eq!(R601AB_5482B0_FLAG, 1);
        assert_eq!(r601ab_5482b0_gate(0), Err(-10));
        assert_eq!(r601ab_5482b0_gate(1), Ok(()));
        assert_eq!(R601AB_5482B0_DIALOG_SLOT0, (4, 38, 768));

        let mut r1 = R601AB_5482B0_SLOT1_RECORD;
        assert_eq!(r601ab_5482b0_record_size(&r1), 136);
        assert_eq!(r601ab_5482b0_kind(&r1), 4);
        assert_eq!(r601ab_5482b0_count(&r1), 4);
        let old1 = R601AB_5482B0_SLOT1_OLD_BASE;
        assert_eq!(r601ab_5482b0_rebase(&mut r1, old1, old1), Ok(()));
        assert_eq!(r1, R601AB_5482B0_SLOT1_RECORD);
        let new1 = old1 + 0x0010_0000;
        assert_eq!(r601ab_5482b0_rebase(&mut r1, old1, new1), Ok(()));
        assert_eq!(
            u32::from_le_bytes(r1[20..24].try_into().unwrap()),
            new1 + 36
        );
        assert_eq!(u32::from_le_bytes(r1[24..28].try_into().unwrap()), 0);
        assert_eq!(u32::from_le_bytes(r1[28..32].try_into().unwrap()), 0);
        assert_eq!(
            u32::from_le_bytes(r1[32..36].try_into().unwrap()),
            new1 + 88
        );
        assert_eq!(r1[..20], R601AB_5482B0_SLOT1_RECORD[..20]);
        assert_eq!(r1[36..], R601AB_5482B0_SLOT1_RECORD[36..]);
        for i in 0..4 {
            let at = 20 + 4 * i;
            let v = u32::from_le_bytes(R601AB_5482B0_SLOT1_RECORD[at..at + 4].try_into().unwrap());
            if v != 0 {
                assert!(v >= old1 && v < old1 + 136);
            }
        }

        let mut r3 = R601AB_5482B0_SLOT3_RECORD;
        assert_eq!(r601ab_5482b0_record_size(&r3), 140);
        assert_eq!(r601ab_5482b0_kind(&r3), 2);
        assert_eq!(r601ab_5482b0_count(&r3), 4);
        let old3 = R601AB_5482B0_SLOT3_OLD_BASE;
        let new3 = old3 + 0x0010_0000;
        assert_eq!(r601ab_5482b0_rebase(&mut r3, old3, new3), Ok(()));
        for (i, delta) in [28u32, 56, 84, 112].into_iter().enumerate() {
            let at = 12 + 4 * i;
            assert_eq!(
                u32::from_le_bytes(r3[at..at + 4].try_into().unwrap()),
                new3 + delta
            );
        }
        assert_eq!(r3[..12], R601AB_5482B0_SLOT3_RECORD[..12]);
        assert_eq!(r3[28..], R601AB_5482B0_SLOT3_RECORD[28..]);
        for i in 0..4 {
            let at = 12 + 4 * i;
            let v = u32::from_le_bytes(R601AB_5482B0_SLOT3_RECORD[at..at + 4].try_into().unwrap());
            assert!(v >= old3 && v < old3 + 140);
        }
        assert_eq!(R601AB_5482B0_SLOT_SUMMARY[0], (4, 84, 1072));
        assert_eq!(R601AB_5482B0_SLOT_SUMMARY[7], (2, 75, 2196));
    }

    #[test]
    fn r601ab_526480_builds_dump_speech_path_and_command() {
        assert_eq!(R601AB_526480_PREFIX, "Data\\Audio\\Speech\\");
        assert_eq!(R601AB_526480_FORMAT, "%s%s\\%s");
        assert_eq!(R601AB_526480_SUFFIX, "sp");
        assert_eq!(R601AB_526480_NAMES[0], "pgnorm");
        assert_eq!(R601AB_526480_NAMES[7], "pgcirKO");
        assert_eq!(R601AB_526480_LOCALES[0], "English");
        assert_eq!(R601AB_526480_LOCALES[5], "Swedish");
        assert_eq!(R601AB_526480_7C4BEC, 0);
        assert_eq!(R601AB_526480_7C4BF4, 0);
        assert_eq!(R601AB_526480_7C3C10, 0);
        assert_eq!(R601AB_526480_87F340, 0);
        assert_eq!(R601AB_526480_5AEBF4, 1);
        assert_eq!(
            r601ab_526480_build_path(R601AB_526480_PREFIX, 0, 0, 0, 0),
            "Data\\Audio\\Speech\\English\\pgnorm"
        );
        for (i, name) in R601AB_526480_NAMES.iter().enumerate() {
            assert_eq!(
                r601ab_526480_build_path(R601AB_526480_PREFIX, 0, i, 0, 0),
                format!("Data\\Audio\\Speech\\English\\{name}")
            );
        }
        assert_eq!(
            r601ab_526480_build_path(R601AB_526480_PREFIX, 2, 0, 0, 0),
            "Data\\Audio\\Speech\\French\\pgnorm"
        );
        assert_eq!(
            r601ab_526480_build_path(R601AB_526480_PREFIX, 0, 0, 1, 3),
            "Data\\Audio\\Speech\\English\\pgnormsp"
        );
        assert_eq!(
            r601ab_526480_build_path(R601AB_526480_PREFIX, 0, 0, 1, 4),
            "Data\\Audio\\Speech\\English\\pgnorm"
        );
        assert_eq!(r601ab_526480_load_command(0), (1, false));
        assert_eq!(r601ab_526480_load_command(1), (2, true));
        assert_eq!(r601ab_526480_load_command(0xFFFF_FFFF), (2, true));
    }

    #[test]
    fn r601ab_4f21a0_claim_gate_payload_match_zero_dump_state() {
        assert_eq!(R601AB_4F21A0_GATE, 0);
        assert_eq!(R601AB_4F21A0_CS, 0);
        assert_eq!(R601AB_4F21A0_SLOTS, [0u16; 8]);
        assert_eq!(R601AB_4F21A0_C2, 0);
        assert_eq!(R601AB_4F21A0_PTRS, [0u32; 8]);
        for slot in 0..=7 {
            assert!(r601ab_4f21a0_claimable(0, slot));
        }
        assert!(!r601ab_4f21a0_claimable(1, 0));
        assert!(!r601ab_4f21a0_claimable(0, 8));
        assert!(!r601ab_4f21a0_claimable(0, -1));
        let p = r601ab_4f21a0_payload(&R601AB_4F21A0_SLOTS);
        assert_eq!(p.len(), 18);
        assert_eq!(p[0], 0x11);
        assert!(p[1..].iter().all(|&b| b == 0));
        let mut slots = R601AB_4F21A0_SLOTS;
        let mut c2 = 0u16;
        let p = r601ab_4f21a0_claim(&mut slots, &mut c2, 3).unwrap();
        assert_eq!(slots[3], 2);
        assert_eq!(c2, 1);
        assert_eq!(p[0], 0x11);
        assert_eq!(u16::from_le_bytes([p[7], p[8]]), 2);
        assert!(r601ab_4f21a0_claim(&mut slots, &mut c2, 3).is_none());
        assert_eq!(slots[3], 2);
    }

    #[test]
    fn r601ab_452170_increments_dump_car_record_counter() {
        assert_eq!(R601AB_452170_RECORD_SIZE, 168);
        assert_eq!(&R601AB_452170_CAR_RECORD[..3], &[8, 1, 168]);
        assert!(R601AB_452170_CAR_RECORD[3..].iter().all(|&x| x == 0));
        assert_eq!(R601AB_452170_CACHE_LEN, 60);
        assert_eq!(R601AB_452170_CACHE_UNIQUE, (-1, 1));
        assert_eq!(R601AB_452170_5B0718_1, 2);
        assert_eq!(R601AB_452170_5B0734_1, 168);
        assert_eq!(r601ab_452170_cache_index(0), None);
        assert_eq!(r601ab_452170_cache_index(-1), Some(0));
        let mut frame = R601AB_452170_CAR_RECORD;
        let mut out = [0xDEAD_BEEFu32; 42];
        assert!(r601ab_452170_step(
            &mut frame, 0x1234, 7, &mut out, true, true, true
        ));
        assert_eq!(frame[1], 2);
        assert_eq!(out[0], 0x1234);
        assert_eq!(out[1], 1);
        assert_eq!(out[2], 7);
        assert!(out[3..].iter().all(|&x| x == 0));
        let mut f2 = R601AB_452170_CAR_RECORD;
        let mut o2 = [0xAAu32; 42];
        assert!(!r601ab_452170_step(
            &mut f2, 1, 2, &mut o2, false, true, true
        ));
        assert_eq!(f2[1], 1);
        assert!(o2.iter().all(|&x| x == 0));
        let mut f3 = R601AB_452170_CAR_RECORD;
        let mut o3 = [0u32; 42];
        assert!(!r601ab_452170_step(
            &mut f3, 1, 2, &mut o3, true, false, true
        ));
        assert_eq!(f3[1], 2);
        assert_eq!(o3[1], 1);
        assert_eq!(o3[0], 0);
        assert_eq!(o3[2], 0);
        let mut f4 = R601AB_452170_CAR_RECORD;
        let mut o4 = [0u32; 42];
        assert!(!r601ab_452170_step(
            &mut f4, 1, 2, &mut o4, true, true, false
        ));
        assert_eq!(o4[0], 1);
        assert_eq!(o4[1], 1);
        assert_eq!(o4[2], 2);
    }

    #[test]
    fn r601ab_401530_predicate_matches_56_racer_dump_states() {
        assert_eq!(R601AB_401530_OBSERVED.len(), 56);
        for (i, o) in R601AB_401530_OBSERVED.iter().enumerate() {
            assert!(
                !r601ab_401530(o.flags, o.field684, o.prog.as_ref(), o.now),
                "observed state {i} unexpectedly returns 1"
            );
        }
        assert_eq!(R601AB_401530_OBSERVED[0].now, 559);
        assert_eq!(R601AB_401530_OBSERVED[0].flags, 5);
        assert_eq!(R601AB_401530_OBSERVED[1].flags, 11);
        assert_eq!(R601AB_401530_OBSERVED[0].prog.unwrap().v38, 640);
        assert_eq!(R601AB_401530_OBSERVED[24].now, 669);
        assert_eq!(R601AB_401530_OBSERVED[40].now, 0);
        assert_eq!(R601AB_401530_OBSERVED[40].flags, 0);
        assert!(R601AB_401530_OBSERVED[40].prog.is_none());
        let p = R601ab401530Prog {
            v24: 0,
            v2c: 0,
            v30: 0,
            v38: 640,
        };
        assert!(!r601ab_401530(1, 0, Some(&p), 640));
        assert!(!r601ab_401530(1, 0, Some(&p), 641));
        let mut q = p;
        q.v24 = 1;
        assert!(r601ab_401530(1, 0, Some(&q), 641));
        let mut q = p;
        q.v30 = 1;
        assert!(r601ab_401530(1, 0, Some(&q), 641));
        let mut q = p;
        q.v2c = 0x4000_0001;
        assert!(r601ab_401530(1, 0, Some(&q), 641));
        let mut q = p;
        q.v2c = 0x4000_0000;
        assert!(!r601ab_401530(1, 0, Some(&q), 641));
        let mut q = p;
        q.v2c = 0x8000_0000;
        assert!(!r601ab_401530(1, 0, Some(&q), 641));
        assert!(!r601ab_401530(0, 0, Some(&q), 641));
        assert!(!r601ab_401530(1, 3, Some(&q), 641));
        assert!(!r601ab_401530(1, 4, Some(&q), 641));
        assert!(!r601ab_401530(1, 0, None, 641));
        let mut q = p;
        q.v24 = 1;
        assert!(!r601ab_401530(2, 0, Some(&q), 641));
    }

    #[test]
    fn r601ab_4f02b0_matrix_matches_seven_dump_outputs() {
        assert_eq!(f32::from_bits(R601AB_4F02B0_59A350_BITS), -0.5);
        assert_eq!(f64::from_bits(R601AB_4F02B0_59A354_BITS), -0.25);
        let names = [
            "gstatecheck",
            "gstatecheck2",
            "inputlive",
            "inputlive2",
            "pairfinal",
            "dialog",
            "pause",
        ];
        for (dump_idx, m) in R601AB_4F02B0_MATRICES.iter().enumerate() {
            assert_eq!(m[3], 0, "dump {} row1 col0 must be +0.0", names[dump_idx]);
            let cy = f32::from_bits(m[0]);
            let sy = f32::from_bits(m[6]);
            let cp = f32::from_bits(m[4]);
            let sp = f32::from_bits(m[5]);
            let got = r601ab_4f02b0_matrix(cy, sy, cp, sp);
            let got_bits: [u32; 9] = std::array::from_fn(|i| got[i].to_bits());
            assert_eq!(got_bits, *m, "dump {} matrix bits", names[dump_idx]);
            assert!((cy * cy + sy * sy - 1.0).abs() < 1e-5);
            assert!((cp * cp + sp * sp - 1.0).abs() < 1e-5);
        }
        // dialog_snapshot has not yet run the camera update: identity matrix.
        assert_eq!(
            R601AB_4F02B0_MATRICES[5],
            [0x3F80_0000, 0, 0, 0, 0x3F80_0000, 0, 0, 0, 0x3F80_0000]
        );
        // polar-turn formula sanity (not tied to a dump input vector).
        let (yaw, pitch) = r601ab_4f02b0_turns(0.0, 0.0, 1.0, 0.0);
        assert!((yaw - (-0.5)).abs() < 1e-6);
        assert!((pitch - 0.0).abs() < 1e-6);
    }

    #[test]
    fn r643u4_452980_live_cdb_record_oracle_all_seven_dumps() {
        // Dump order: pairfinal, gstatecheck, gstatecheck2, inputlive,
        // inputlive2, dialog, pause.
        assert_eq!(
            R643U4_452980_FILE_PTRS,
            [0x005C_4626, 0x005C_45A4, 0x005C_458A]
        );
        assert_eq!(R643U4_452980_RECORD_COUNTS, [1, 11, 11]);
        assert_eq!(R643U4_452980_RECORD_STRIDES, [172, 108, 336]);
        assert_eq!(R643U4_452980_T4_START.len(), 7);
        assert_eq!(R643U4_452980_T4_START[0], 0x001C_7AD0);
        assert_eq!(R643U4_452980_T5_START[0], 0x001C_29D4);
        assert_eq!(R643U4_452980_T6_START[0], 0x001C_1A88);
        assert_eq!(R643U4_452980_T4_START[3], 0x001F_7860);
        assert_eq!(R643U4_452980_T5_START[3], 0x001F_2764);
        assert_eq!(R643U4_452980_T6_START[3], 0x001F_1818);
        assert_eq!(R643U4_452980_T6_START[6], 0x001E_1758);
        assert_eq!(
            R643U4_452980_T4_SHA256,
            "0a19d05a1eed075415987b0469e98ee906d0b93e8c5ffb17ad859e15cec37f75"
        );
        assert_eq!(
            R643U4_452980_T5_SHA256,
            "13509df6448d4c4c2c1fcee27221ca084c478dc9dab8f9df56b110b39d4e7425"
        );
        assert_eq!(
            R643U4_452980_T6_SHA256,
            "121e603a9afea9e5ed6c8143d748fc137e97029e0dd68bb8333ba39d81f009d2"
        );
        // Per-dump record tables live above 0x100000 in every dump and are
        // distinct heap addresses; the oracle outputs are the same 7/7.
        for i in 0..7 {
            assert!(R643U4_452980_T4_START[i] > 0x0010_0000);
            assert!(R643U4_452980_T5_START[i] > 0x0010_0000);
            assert!(R643U4_452980_T6_START[i] > 0x0010_0000);
        }
        let t4 = &R601AB_452980_TYPE4_RECORD;
        let t5 = &R601AB_452980_TYPE5_REC1;
        let t6a = &R601AB_452980_TYPE6_REC1;
        let t6b = &R601AB_452980_TYPE6_REC2;
        // (1,1,0): current call state, filter rejects record header 5.
        assert_eq!(r601ab_452980(1, 1, 0, Some(t4), Some(t5), Some(t6a)), -1);
        // (5,1,0): live record accepted; v11=172, type6 rec1 d1=0 -> 3.
        assert_eq!(r601ab_452980(5, 1, 0, Some(t4), Some(t5), Some(t6a)), 3);
        // (5,1,1): v11=record[3]=0, type5 a3+13=2 -> type6 rec2 (d1=0) -> 0.
        assert_eq!(r601ab_452980(5, 1, 1, Some(t4), Some(t5), Some(t6b)), 0);
        // Heads the oracle's record selection relies on.
        assert_eq!(t4[0], 5);
        assert_eq!(t4[1], 1);
        assert_eq!(t4[2], 172);
        assert_eq!(t4[3], 0);
        assert_eq!(t5[0], 1);
        assert_eq!(t5[13], 1);
        assert_eq!(t5[14], 2);
        assert_eq!(t6a[0], 1);
        assert_eq!(t6a[1], 0);
        assert_eq!(t6b[0], 2);
        assert_eq!(t6b[1], 0);
    }

    #[test]
    fn r643u4_4f21a0_zero_slot_claim_oracle_all_seven_dumps() {
        assert_eq!(R643U4_4F21A0_4F2CA0_ARG, 0x38);
        assert_eq!(R643U4_4F21A0_PAYLOAD_LEN, 0x12);
        assert_eq!(R643U4_4F21A0_CLAIM_SLOTS, [0, 3, 7]);
        assert_eq!(R643U4_4F21A0_REJECT_SLOTS[0], 8);
        // Dump pre-state shared by all seven dumps.
        assert_eq!(R601AB_4F21A0_GATE, 0);
        assert_eq!(R601AB_4F21A0_SLOTS, [0u16; 8]);
        assert_eq!(R601AB_4F21A0_C2, 0);
        for slot in R643U4_4F21A0_CLAIM_SLOTS {
            let mut slots = R601AB_4F21A0_SLOTS;
            let mut c2 = 0u16;
            let p = r601ab_4f21a0_claim(&mut slots, &mut c2, slot).unwrap();
            assert_eq!(slots[slot], 2);
            assert_eq!(c2, 1);
            assert_eq!(p.len(), R643U4_4F21A0_PAYLOAD_LEN as usize);
            assert_eq!(p[0], 0x11);
            assert_eq!(u16::from_le_bytes([p[1 + 2 * slot], p[2 + 2 * slot]]), 2);
            if slot == 0 {
                assert_eq!(p, R643U4_4F21A0_SLOT0_PAYLOAD);
            }
            // Re-entry on the now-nonzero slot: oracle records no 4FB400.
            assert!(r601ab_4f21a0_claim(&mut slots, &mut c2, slot).is_none());
            assert_eq!(c2, 1);
        }
        // Out-of-range slot: oracle saw only 4F2CA0(0x38), no write.
        for bad in [8i32, -1] {
            assert!(!r601ab_4f21a0_claimable(0, bad));
        }
    }
}
