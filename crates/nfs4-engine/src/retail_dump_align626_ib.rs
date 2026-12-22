//! Round 626 Batch IB -- dump-numeric alignment of 26 functions (98..108 B).
//!
//! Evidence is limited to the decompiled bodies and the seven sparse,
//! ranges-mapped dumps loaded through `tools/research/dump_align_kit.py`
//! (`kit.load()`, `kit.code_pin(ea, size)`, never raw VA indexing). All 26
//! bodies are byte-identical in 7/7 dumps. Every target has `callers=0`, so
//! the models below are driven by the dumped globals/immediates and by
//! synthetic inputs; external callees are represented by opaque closures.
//!
//! Groups:
//! * 98 B: `4667E0` (init + clear 3 flag bits), `4A0920` (menu enter),
//!   `545319` (rdtsc timestamp), `5550B0` (buffer init), `56E410`
//!   (locked list lookup), `576110` (serial status).
//! * 100-103 B: `48E600` (39-row key table), `50FC00` (float compare),
//!   `5162C0` (three-slot gate), `4EBFD0`/`4EC040` (callback dispatch),
//!   `559660` (inet_ntoa copy + ntohs), `56BA60` (RGB565 expand).
//! * 104-108 B: `4A27F0`, `41D860`, `53C590`, `4321C0`, `48FE10`,
//!   `4DF520`, `514F50`, `420570`, `479860`, `557CE0`, `443CD0`,
//!   `487BC0`, `5759E0`.

#![allow(dead_code)]

pub const R626IB_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R626IB_NAMES: [&str; 26] = [
    "sub_4667E0",
    "sub_4A0920",
    "sub_545319",
    "sub_5550B0",
    "sub_56E410",
    "sub_576110",
    "sub_48E600",
    "sub_50FC00",
    "sub_5162C0",
    "sub_4EBFD0",
    "sub_4EC040",
    "sub_559660",
    "sub_56BA60",
    "sub_4A27F0",
    "sub_41D860",
    "sub_53C590",
    "sub_4321C0",
    "sub_48FE10",
    "sub_4DF520",
    "sub_514F50",
    "sub_420570",
    "sub_479860",
    "sub_557CE0",
    "sub_443CD0",
    "sub_487BC0",
    "sub_5759E0",
];

pub const R626IB_EAS: [u32; 26] = [
    0x004667E0, 0x004A0920, 0x00545319, 0x005550B0, 0x0056E410, 0x00576110, 0x0048E600, 0x0050FC00,
    0x005162C0, 0x004EBFD0, 0x004EC040, 0x00559660, 0x0056BA60, 0x004A27F0, 0x0041D860, 0x0053C590,
    0x004321C0, 0x0048FE10, 0x004DF520, 0x00514F50, 0x00420570, 0x00479860, 0x00557CE0, 0x00443CD0,
    0x00487BC0, 0x005759E0,
];

pub const R626IB_SIZES: [u16; 26] = [
    98, 98, 98, 98, 98, 98, 100, 100, 100, 101, 101, 101, 103, 104, 105, 105, 106, 106, 106, 106,
    107, 107, 107, 108, 108, 108,
];

pub const R626IB_CODE_SHA256: [&str; 26] = [
    "175c8403124b9394b2867778b2ee734ea0a1fcf912ff9e85b4363c95b6500171",
    "dadd2297869898238fcb720aa3c0119954e5c8f758c3ae61df5afb8a79149562",
    "5e4376cf7ec127b7d8a85a18f0a59b16f53db44fb0dc709e7583fd116abb2948",
    "cc06f23c708c20814ee93dfa375a5d10c7a940f3bab936f3fae88736c39a4732",
    "dfefa9acc2eb2203288c432ffafda779698cb7164c4ae0355e9e1241e9052811",
    "479e73d0fdea91b5c6f7bbccf7e20432e14eb8e87ed8937ce44576b10bcf61ef",
    "36a71f7c98efb09122d4a68be9054379753819773091967dce63365e71681796",
    "5bfcec2569c9511084f4e44f3ab5f3b2d3e41849d0904b48f4b4348b32ecd6fa",
    "1760057e00059666c0aa188e7f9da9a06ad448215470e1815f8bddbc9189e30a",
    "6f7cd18c06852bfb62c555c3205cf2c40973a183d969b2900e3b29e40874dd33",
    "a009d716abdc0b9c03cc9ebbc8b33c5a265e154651683c16686abc23bdbf66b9",
    "496632d1cefe215f16b57ed4e2a3a37a701d4bc6bac855f9c58705ef1d02460a",
    "3ff4df721f451ea7e157308040d50d44fe6b268cfe2b5a2dc7d868773ddf4271",
    "db7d06b9d720a297fb8e5b77d37d4d9395a83c26474149a5a652493ebc794355",
    "a7c281e389e78870a02b2dba7d9a57a9b92d5ec4f1dbb9a8c3abba459494abf6",
    "58b7a7e0f0ae66fbeff6611360bc075018722fc2eba67684660b963714673b61",
    "961d289e6de2e7d0bc565261303c96a7dcfb460a48a5a58b1c4e887d1fbb59c3",
    "9ccfe6f64a6e2e8d368276329c1cf7b3043c164d4229b99139ddf2443dba1a3a",
    "b6d12850552130572ae8ed9b4890b5ce6e4bfe35409881883297ff8832b4ac4d",
    "cfcbcc23d0f6fa5dee6a2d0b9fd22b5e26c91003a489ef5cccd1338a39804d4f",
    "35f46c9398e3a7d6c1ae1c0cf99abb9ce8462ec50dfcc8b83b3d59f4f170ede2",
    "2b11ba272828fb1c37278322c425ecb4eaa7218a4dc05718a863ca4692e3ae7b",
    "440d51cf5d4537ff30e6317362510212e8271e3cb41714a981a900f14c8380df",
    "048da0e46991c1cd221fac82c2442cf8a06f5930e691a0637b7756f39402b3bd",
    "d3528f706ce68d84783bd3fa8f22332cb4bc466c27ca9f7093c45058a55f4ea9",
    "6eac5e34cdae43cf98b9609439513de48e7cfbd465d019511547559c757263a8",
];

pub const R626IB_CODE_FNV64: [u64; 26] = [
    0x2E2BF98FA85A64A2,
    0x25AC8B00A556E709,
    0x9060610119F6ECB8,
    0xB899EBD0CA367359,
    0x96C567AE565ED459,
    0xE858B81552805BA2,
    0x0060F34470B28225,
    0xB329330660965A15,
    0x5D9EF16F4F5B6B37,
    0x0F8807477999FFE9,
    0x96AD36E8A8069DFE,
    0x72CFFF2E06655C99,
    0xE59C18193128CA24,
    0x18F587C53C9032D8,
    0xADA505858BA7F1D8,
    0x2304E82FA111D18E,
    0x134A3751BAB6D41C,
    0x53EFBE3878033952,
    0xD7801269FAC7C805,
    0x11FDA146A49CB3B0,
    0xAB922E991AB76EAD,
    0x99E186A8B4ABBF87,
    0x1CE791D11269D32C,
    0x70870449EEE52DD6,
    0x7257D9EAF1FE4A52,
    0x71C1A53EED0254CD,
];

/// All 26 bodies are identical in 7/7 dumps (`kit.code_pin(...).same`).
pub const R626IB_CODE_SAME: [bool; 26] = [true; 26];

// ---------------------------------------------------------------------------
// 4667E0: store a1 in the stack request, run the init callback, clear bit 0
// of byte +8 on three dumped objects; returns 0.
// ---------------------------------------------------------------------------
pub const R626IB_4667E0_7C4CDC: [u32; 7] = [0; 7];
pub const R626IB_4667E0_FLAG_PTRS: [u32; 3] = [0x006B_D58C, 0x006B_D474, 0x006B_D35C];
pub const R626IB_4667E0_FLAG_BYTE: [u8; 7] = [0x40; 7];
pub const R626IB_4667E0_CLEAR_MASK: u8 = 0xFE;

// 4A0920 / 479860 share the dumped status global read by sub_4819F0.
pub const R626IB_4A0920_5B7614: [u32; 7] = [0; 7];

// 545319: all captures have the timing gate off; counter starts at -1.
pub const R626IB_545319_ENABLED: [u32; 7] = [0; 7];
pub const R626IB_545319_COUNT: [u32; 7] = [u32::MAX; 7];
pub const R626IB_545319_STAMP_HI: [u32; 7] = [0; 7];
pub const R626IB_545319_STAMP_LO: [u32; 7] = [0; 7];

// 5550B0
pub const R626IB_5550B0_5C448C: [u8; 7] = [16; 7];
pub const R626IB_5550B0_COPY_BYTES: u32 = 16;
pub const R626IB_5550B0_THRESHOLD: u32 = 8;
pub const R626IB_5550B0_ALLOC_ARG: u32 = 0x1000;
pub const R626IB_5550B0_BUF_A: u32 = 0x14;
pub const R626IB_5550B0_BUF_B: u32 = 0x54;
pub const R626IB_5550B0_FIELD8: u32 = 0x08;
pub const R626IB_5550B0_FIELD_C: u32 = 0x0C;
pub const R626IB_5550B0_FIELD10: u32 = 0x10;

// 56E410: IAT slots 0x58F4F0 / 0x58F5D0 resolve in 7/7 (two OS address pairs).
pub const R626IB_56E410_IAT_ENTER: [u32; 7] = [
    0x778E_00C0,
    0x778E_00C0,
    0x778E_00C0,
    0x778E_00C0,
    0x778E_00C0,
    0x77B8_00C0,
    0x77B8_00C0,
];
pub const R626IB_56E410_IAT_LEAVE: [u32; 7] = [
    0x778D_E8C0,
    0x778D_E8C0,
    0x778D_E8C0,
    0x778D_E8C0,
    0x778D_E8C0,
    0x77B7_E8C0,
    0x77B7_E8C0,
];
pub const R626IB_56E410_LIST_OFFSET: u32 = 0x08;
pub const R626IB_56E410_LOCK_OFFSET: u32 = 0x18;
pub const R626IB_56E410_LOOKUP_CALL: u32 = 0x0056_DDB0;
pub const R626IB_56E410_PRED_CALL: u32 = 0x0056_DDD0;

// 576110 / 5759E0 share the lazy critical-section pointer and the 16-entry
// serial table (all zero in 7/7 dumps).
pub const R626IB_SERIAL_5C79B0: [u32; 7] = [0; 7];
pub const R626IB_SERIAL_TABLE: [[u32; 16]; 7] = [[0; 16]; 7];
pub const R626IB_SERIAL_TABLE_LEN: u32 = 16;
pub const R626IB_SERIAL_STATUS_OFFSET: u32 = 0x234;
pub const R626IB_SERIAL_HANDLE_OFFSET: u32 = 4;
pub const R626IB_SERIAL_CHECK_CALL: u32 = 0x0057_59B0;
pub const R626IB_SERIAL_CREATE_CALL: u32 = 0x0055_5490;
pub const R626IB_ESCAPE_SET_BREAK: u32 = 5;

// 48E600: 39-row {key, ret, extra} table; row 39 is the zero terminator.
pub const R626IB_48E600_TABLE: u32 = 0x005B_64B4;
pub const R626IB_48E600_STRIDE: u32 = 12;
pub const R626IB_48E600_ENTRIES: usize = 39;
pub const R626IB_48E600_TERMINATOR: u32 = 0x005B_6688;
pub const R626IB_48E600_TERMINATOR_KEY: u32 = 0;
pub const R626IB_48E600_KEYS: [u32; 39] = [
    3, 4, 5, 6, 22, 30, 31, 26, 7, 12, 13, 38, 8, 9, 11, 14, 15, 16, 17, 18, 19, 20, 23, 24, 25,
    27, 28, 39, 29, 32, 33, 34, 35, 36, 40, 10, 41, 2, 42,
];
pub const R626IB_48E600_RETS: [u32; 39] = [
    5855012, 5855018, 5855023, 5855029, 5855036, 5855044, 5855053, 5855061, 5855072, 5855081,
    5855087, 5855100, 5855110, 5855118, 5855123, 5855133, 5855142, 5855148, 5855155, 5855163,
    5855171, 5855182, 5855189, 5855202, 5855213, 5855222, 5855229, 5855237, 5855243, 5855251,
    5855258, 5855263, 5855274, 5855282, 5855290, 5855295, 5855300, 5855308, 5855313,
];

// 50FC00
pub const R626IB_50FC00_FLOAT_OFFSET: u32 = 0x908;

// 5162C0 / 514F50 share the dumped 0x853680 slot table.
pub const R626IB_5162C0_85282C: [u32; 7] = [0; 7];
pub const R626IB_5162C0_7C4CE4: [u32; 7] = [0; 7];
pub const R626IB_5162C0_853680: [u32; 5] = [0; 5];
pub const R626IB_5162C0_SLOTS: [u32; 3] = [4, 2, 3];
pub const R626IB_5162C0_PREPARE_CALL: u32 = 0x0051_7070;
pub const R626IB_5162C0_CHECK_CALL: u32 = 0x0051_7470;
pub const R626IB_5162C0_FIXUP_CALL: u32 = 0x0051_6340;
pub const R626IB_5162C0_SYNC_CALL: u32 = 0x0051_6B90;

// 4EBFD0 / 4EC040
pub const R626IB_DISPATCH_TABLE_OFFSET: u32 = 0x2C;
pub const R626IB_DISPATCH_STRIDE: u32 = 28;
pub const R626IB_DISPATCH_ENTRY_DWORDS: u32 = 7;
pub const R626IB_4EBFD0_CALLBACK_OFFSET: u32 = 0x10;
pub const R626IB_4EC040_CALLBACK_OFFSET: u32 = 0x0C;
pub const R626IB_DISPATCH_MISS: i32 = -1;
pub const R626IB_DISPATCH_INDEX_CALL: u32 = 0x004E_BB00;
pub const R626IB_DISPATCH_TABLE_CALL: u32 = 0x0049_17C0;

// 559660
pub const R626IB_559660_ADDR_OFFSET: u32 = 4;
pub const R626IB_559660_PORT_OFFSET: u32 = 2;
pub const R626IB_559660_NTOA_IAT: u32 = 0x0058_E8CC;
pub const R626IB_559660_NTOHS_IAT: u32 = 0x0058_E830;

// 56BA60
pub const R626IB_56BA60_R_MASK: u32 = 0x1F;
pub const R626IB_56BA60_G_MASK: u32 = 0x3F;
pub const R626IB_56BA60_R_SHIFT: u32 = 0;
pub const R626IB_56BA60_G_SHIFT: u32 = 5;
pub const R626IB_56BA60_B_SHIFT: u32 = 11;
pub const R626IB_56BA60_R_SCALE: u32 = 8;
pub const R626IB_56BA60_G_SCALE: u32 = 4;
pub const R626IB_56BA60_B_SCALE: u32 = 8;
pub const R626IB_56BA60_OUT_STRIDE: u32 = 3;

// 4A27F0
pub const R626IB_4A27F0_72B818: [u32; 7] = [0; 7];
pub const R626IB_4A27F0_72B81C: [u32; 7] = [0; 7];
pub const R626IB_4A27F0_72B820: [u32; 7] = [0; 7];
pub const R626IB_4A27F0_72B824: [u32; 7] = [0; 7];
pub const R626IB_4A27F0_72928C: [u32; 7] = [0; 7];
pub const R626IB_4A27F0_COMPARE_PTR: u32 = 0x0059_7C9C;
pub const R626IB_4A27F0_COMPARE_TEXT: &[u8] = b"compare\0";
pub const R626IB_4A27F0_MISSING_RET: i32 = 9;
pub const R626IB_4A27F0_APPLY_CALL: u32 = 0x004A_2A20;

// 41D860
pub const R626IB_41D860_HEADING_OFFSET: u32 = 0xD4;
pub const R626IB_41D860_HALF_TURN: i32 = 512;
pub const R626IB_41D860_FULL_TURN: i32 = 1024;
pub const R626IB_41D860_GET_CALL: u32 = 0x004F_3C90;

// 53C590
pub const R626IB_53C590_GLOBAL: u32 = 0x008A_F1B0;
pub const R626IB_53C590_ADD_FN: u32 = 0x0053_C560;
pub const R626IB_53C590_ADD2_FN: u32 = 0x0053_C500;
pub const R626IB_53C590_REGISTER_CALL: u32 = 0x004E_5110;
pub const R626IB_53C590_DISCARDED: i32 = -11;
/// dword 1..15 of 0x8AF1B0 are identical in 7/7 dumps (dword 0 is a heap ptr).
pub const R626IB_53C590_8AF1B0_TAIL: [u32; 15] = [
    2, 0, 1, 275, 102, 364, 116, 89, 14, 364, 102, 403, 116, 39, 14,
];
pub const R626IB_53C590_8AF1B0_FIRST: [u32; 7] = [
    153071944, 109490504, 110211400, 109621576, 109490504, 109490504, 108966216,
];

// 4321C0
pub const R626IB_4321C0_KEY_DWORDS: u32 = 4;
pub const R626IB_4321C0_PREPARE_CALL: u32 = 0x0043_17D0;
pub const R626IB_4321C0_FIND_CALL: u32 = 0x0043_1C60;
pub const R626IB_4321C0_MATCH_CALL: u32 = 0x0043_2100;
pub const R626IB_4321C0_RELEASE_CALL: u32 = 0x0043_1CF0;

// 48FE10
pub const R626IB_48FE10_5B8120: [u32; 7] = [0x0069_2F6C; 7];
pub const R626IB_48FE10_5B8120_FIELD1C: [u32; 7] = [0; 7];
pub const R626IB_48FE10_7C4BF4: [u32; 7] = [0; 7];
pub const R626IB_48FE10_OPCARS_PTR: u32 = 0x0059_716B;
pub const R626IB_48FE10_OPCARS_TEXT: &[u8] = b"opcars\0";
pub const R626IB_48FE10_ASSISTS_BUTTON_PTR: u32 = 0x0059_7172;
pub const R626IB_48FE10_ASSISTS_BUTTON_TEXT: &[u8] = b"ASSISTS_BUTTON\0";
pub const R626IB_48FE10_ASSISTS_PTR: u32 = 0x0059_7181;
pub const R626IB_48FE10_ASSISTS_TEXT: &[u8] = b"ASSISTS\0";
pub const R626IB_48FE10_FIELD1C: u32 = 0x1C;
pub const R626IB_48FE10_ADD_CALL: u32 = 0x0047_EE80;
pub const R626IB_48FE10_LINK_CALL: u32 = 0x0048_FA30;

// 4DF520
pub const R626IB_4DF520_853B68: [u32; 7] = [291, 269, 270, 410, 411, 0, 310];
pub const R626IB_4DF520_TABLE_ZERO: [u32; 32] = [0; 32];
pub const R626IB_4DF520_TABLE: u32 = 0x0081_A920;
pub const R626IB_4DF520_INDEX_MASK: u32 = 0x1F;

// 514F50
pub const R626IB_514F50_8526B8: [[u32; 8]; 7] = [[0; 8]; 7];
pub const R626IB_514F50_JOIN_PTR: u32 = 0x0059_E6CE;
pub const R626IB_514F50_JOIN_TEXT: &[u8] = b"join\0";
pub const R626IB_514F50_SLOT: u32 = 2;
pub const R626IB_514F50_PROBE_CALL: u32 = 0x004E_5560;
pub const R626IB_514F50_CHECK_CALL: u32 = 0x004E_5530;
pub const R626IB_514F50_FALLBACK_CALL: u32 = 0x0051_50F0;

// 420570
pub const R626IB_420570_STATE: [u32; 7] = [2, 2, 2, 2, 2, 1, 2];
pub const R626IB_420570_FLAG: [u32; 7] = [0; 7];
pub const R626IB_420570_QUEUE: [u32; 7] = [0; 7];
pub const R626IB_420570_STATE_SHUTDOWN: u32 = 3;
pub const R626IB_420570_PURGE_MS: u32 = 1000;
pub const R626IB_420570_SPECIAL_CALL: u32 = 0x0042_0B90;
pub const R626IB_420570_TEARDOWN_CALL: u32 = 0x0042_1720;
pub const R626IB_420570_DRAIN_CALL: u32 = 0x0054_99C0;
pub const R626IB_420570_PENDING_CALL: u32 = 0x0054_A650;
pub const R626IB_420570_POP_CALL: u32 = 0x0054_A790;
pub const R626IB_420570_FINISH_CALL: u32 = 0x0054_A4C8;

// 479860
pub const R626IB_479860_7C4BEC: [u32; 7] = [0; 7];
pub const R626IB_479860_5B7614: [u32; 7] = [0; 7];
pub const R626IB_479860_STATUS_CALL: u32 = 0x0048_19F0;
pub const R626IB_479860_APPLY_CALL: u32 = 0x004E_0360;
pub const R626IB_479860_RET: i32 = 2;

// 557CE0
pub const R626IB_557CE0_BYTES: u32 = 10;
pub const R626IB_557CE0_HEX_BASE: u32 = 16;
pub const R626IB_557CE0_HEX_TABLE: u32 = 0x005C_7A5C;
pub const R626IB_557CE0_HEX_DIGITS: &[u8] = b"0123456789abcdef";
pub const R626IB_557CE0_ZERO_CHAR: u8 = b'0';
pub const R626IB_557CE0_X_CHAR: u8 = b'x';
pub const R626IB_557CE0_SPACE_CHAR: u8 = b' ';
pub const R626IB_557CE0_ITOA_CALL: u32 = 0x0057_054C;
pub const R626IB_557CE0_TRAILER_OFFSET: u32 = 10;

// 443CD0
pub const R626IB_443CD0_661A0C: [u32; 7] = [0; 7];
pub const R626IB_443CD0_INNER_CALL: u32 = 0x004B_10B0;
pub const R626IB_443CD0_PRED_CALL: u32 = 0x0044_3720;
pub const R626IB_443CD0_OLD_CLEANUP: u32 = 0x0044_2EF0;
pub const R626IB_443CD0_NEW_CLEANUP: u32 = 0x0044_2E50;
pub const R626IB_443CD0_POST_CALL: u32 = 0x0044_38E0;

// 487BC0
pub const R626IB_487BC0_8287D4: [u32; 7] = [1; 7];
pub const R626IB_487BC0_SRC: [u32; 19] = [
    8, 17, 3840, 32, 0, 1, 1, 1, 0, 0, 0, 1, 0, 0, 1, 1, 1, 1065065935, 1,
];
pub const R626IB_487BC0_DST: [u32; 19] = [0; 19];
pub const R626IB_487BC0_COUNT: u32 = 19;
pub const R626IB_487BC0_SRC_ADDR: u32 = 0x007C_3D1C;
pub const R626IB_487BC0_DST_ADDR: u32 = 0x0072_8AB8;
pub const R626IB_487BC0_FOG_PTR: u32 = 0x0059_651A;
pub const R626IB_487BC0_FOG_TEXT: &[u8] = b"GRAPH_FOG\0";
pub const R626IB_487BC0_CASCADE_PTR: u32 = 0x0059_6524;
pub const R626IB_487BC0_CASCADE_TEXT: &[u8] = b"GRAPH_FOG_CASCADE\0";
pub const R626IB_487BC0_PREP_CALL: u32 = 0x0048_7B60;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r626ib_code_pins_all_26() {
        assert_eq!(R626IB_DUMPS.len(), 7);
        assert_eq!(R626IB_NAMES.len(), 26);
        let mut total = 0usize;
        for i in 0..26 {
            assert_eq!(
                R626IB_EAS[i],
                u32::from_str_radix(&R626IB_NAMES[i][4..], 16).unwrap()
            );
            assert_eq!(R626IB_CODE_SHA256[i].len(), 64);
            assert!(R626IB_CODE_SHA256[i]
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()));
            assert_ne!(R626IB_CODE_FNV64[i], 0);
            assert!(R626IB_CODE_SAME[i]);
            total += R626IB_SIZES[i] as usize;
        }
        assert_eq!(total, 2677);
        for (size, count) in [
            (98u16, 6usize),
            (100, 3),
            (101, 3),
            (103, 1),
            (104, 1),
            (105, 2),
            (106, 4),
            (107, 3),
            (108, 3),
        ] {
            assert_eq!(
                R626IB_SIZES.iter().filter(|&&s| s == size).count(),
                count,
                "{size}"
            );
        }
    }

    #[test]
    fn r626ib_4667e0_init_clears_three_flag_bits() {
        assert_eq!(R626IB_4667E0_7C4CDC, [0; 7]);
        assert_eq!(
            R626IB_4667E0_FLAG_PTRS,
            [0x006B_D58C, 0x006B_D474, 0x006B_D35C]
        );
        assert_eq!(R626IB_4667E0_FLAG_BYTE, [0x40; 7]);
        assert_eq!(R626IB_4667E0_FLAG_BYTE[0] & 1, 0);
        assert_eq!(R626IB_4667E0_CLEAR_MASK, 0xFE);

        struct Trace {
            init: (u32, u32, u32),
            setup: u32,
            flags: [u8; 3],
        }
        fn model(a1: u32, t: &mut Trace) {
            // v2[42] = a1; v2[43] = sub_4510F0(nullptr, &7C4CDC, v2, 0)
            t.init = (0, 0x007C_4CDC, 0);
            let _ = a1;
            t.setup += 1; // sub_476B20()
            for f in t.flags.iter_mut() {
                *f &= R626IB_4667E0_CLEAR_MASK;
            }
        }
        let mut t = Trace {
            init: (1, 2, 3),
            setup: 0,
            flags: [0x40; 3],
        };
        model(0xCAFE_BABE, &mut t);
        assert_eq!(t.init, (0, 0x007C_4CDC, 0));
        assert_eq!(t.setup, 1);
        assert_eq!(t.flags, [0x40; 3]);
        let mut u = Trace {
            init: (1, 2, 3),
            setup: 0,
            flags: [0xFF; 3],
        };
        model(0, &mut u);
        assert_eq!(u.flags, [0xFE; 3]);
    }

    #[test]
    fn r626ib_4a0920_menu_enter() {
        assert_eq!(R626IB_4A0920_5B7614, [0; 7]);
        fn model(
            a1: u32,
            status: i32,
            check: bool,
            out: &mut u8,
            log: &mut Vec<&'static str>,
        ) -> i32 {
            *out = 0;
            if a1 != 3 {
                if a1 != 1 {
                    return 0;
                }
                if status == 0 {
                    log.push("484600");
                    if check {
                        log.push("451510");
                    }
                }
            }
            log.push("4A1670");
            2
        }
        for (a1, want_ret, want_log) in [
            (3u32, 2, vec!["4A1670"]),
            (1, 2, vec!["484600", "451510", "4A1670"]),
            (0, 0, vec![]),
            (2, 0, vec![]),
        ] {
            let mut out = 9;
            let mut log = vec![];
            assert_eq!(model(a1, 0, true, &mut out, &mut log), want_ret, "a1={a1}");
            assert_eq!(out, 0);
            assert_eq!(log, want_log);
        }
        let mut out = 9;
        let mut log = vec![];
        assert_eq!(model(1, 0, false, &mut out, &mut log), 2);
        assert_eq!(log, vec!["484600", "4A1670"]);
        log.clear();
        assert_eq!(model(1, 1, true, &mut out, &mut log), 2);
        assert_eq!(log, vec!["4A1670"]);
    }

    #[test]
    fn r626ib_545319_timing_only_when_enabled() {
        assert_eq!(R626IB_545319_ENABLED, [0; 7]);
        assert_eq!(R626IB_545319_COUNT, [u32::MAX; 7]);
        assert_eq!(R626IB_545319_STAMP_HI, [0; 7]);
        assert_eq!(R626IB_545319_STAMP_LO, [0; 7]);
        struct State {
            enabled: u32,
            count: u32,
            hi: u32,
            lo: u32,
            ticks: u32,
        }
        fn model(s: &mut State, rdtsc: u64) {
            if s.enabled != 0 {
                s.ticks += 1; // sub_5452C1()
                s.count = s.count.wrapping_add(1);
                s.hi = (rdtsc >> 32) as u32; // 0x9E6B18
                s.lo = rdtsc as u32; // 0x9E6B1C
            }
        }
        let mut s = State {
            enabled: 0,
            count: u32::MAX,
            hi: 0,
            lo: 0,
            ticks: 0,
        };
        model(&mut s, 0x1122_3344_5566_7788);
        assert_eq!((s.count, s.hi, s.lo, s.ticks), (u32::MAX, 0, 0, 0));
        s.enabled = 1;
        model(&mut s, 0x1122_3344_5566_7788);
        assert_eq!(
            (s.count, s.hi, s.lo, s.ticks),
            (0, 0x1122_3344, 0x5566_7788, 1)
        );
    }

    #[test]
    fn r626ib_5550b0_initialises_transfer_buffers() {
        assert_eq!(R626IB_5550B0_5C448C, [16; 7]);
        #[derive(Clone)]
        struct Obj {
            f8: u32,
            fc: u32,
            f10: u32,
        }
        fn model(
            o: &mut Obj,
            a2: u32,
            byte: u8,
            alloc: impl FnOnce(u32) -> u32,
            calls: &mut Vec<(&'static str, u32)>,
        ) -> i32 {
            o.fc = a2;
            o.f8 = u32::from(byte);
            calls.push(("554f50", R626IB_5550B0_COPY_BYTES));
            calls.push(("554ff0", R626IB_5550B0_COPY_BYTES));
            if o.f8 <= R626IB_5550B0_THRESHOLD {
                if o.f10 == 0 {
                    calls.push(("555210", R626IB_5550B0_ALLOC_ARG));
                    o.f10 = alloc(R626IB_5550B0_ALLOC_ARG);
                }
                calls.push(("5548a0", o.f10));
            }
            1
        }
        let mut o = Obj {
            f8: 0,
            fc: 0,
            f10: 0,
        };
        let mut calls = vec![];
        // Dumped byte 16 > 8: neither the allocation nor 5548A0 runs.
        assert_eq!(
            model(
                &mut o,
                0x1234,
                R626IB_5550B0_5C448C[0],
                |_| 0xDEAD,
                &mut calls
            ),
            1
        );
        assert_eq!((o.f8, o.fc, o.f10), (16, 0x1234, 0));
        assert_eq!(calls, vec![("554f50", 16), ("554ff0", 16)]);
        calls.clear();
        // byte 8: allocate through 555210(0x1000) when field 0x10 is zero.
        assert_eq!(
            model(
                &mut o,
                0x99,
                8,
                |size| {
                    assert_eq!(size, 0x1000);
                    0x2000_0000
                },
                &mut calls
            ),
            1
        );
        assert_eq!(o.f8, 8);
        assert_eq!(o.f10, 0x2000_0000);
        assert_eq!(
            calls,
            vec![
                ("554f50", 16),
                ("554ff0", 16),
                ("555210", 0x1000),
                ("5548a0", 0x2000_0000)
            ]
        );
        // Existing field 0x10 is kept; no allocation call.
        calls.clear();
        o.f10 = 0x77;
        assert_eq!(
            model(&mut o, 0, 8, |_| panic!("must not allocate"), &mut calls),
            1
        );
        assert_eq!(
            calls,
            vec![("554f50", 16), ("554ff0", 16), ("5548a0", 0x77)]
        );
        // byte 9 > 8 skips the branch again.
        calls.clear();
        assert_eq!(
            model(&mut o, 0, 9, |_| panic!("must not allocate"), &mut calls),
            1
        );
        assert_eq!(calls, vec![("554f50", 16), ("554ff0", 16)]);
    }

    #[test]
    fn r626ib_56e410_locked_list_lookup() {
        assert_eq!(
            R626IB_56E410_IAT_ENTER,
            [
                0x778E_00C0,
                0x778E_00C0,
                0x778E_00C0,
                0x778E_00C0,
                0x778E_00C0,
                0x77B8_00C0,
                0x77B8_00C0
            ]
        );
        assert_eq!(
            R626IB_56E410_IAT_LEAVE,
            [
                0x778D_E8C0,
                0x778D_E8C0,
                0x778D_E8C0,
                0x778D_E8C0,
                0x778D_E8C0,
                0x77B7_E8C0,
                0x77B7_E8C0
            ]
        );
        assert_eq!(R626IB_56E410_LIST_OFFSET, 0x08);
        assert_eq!(R626IB_56E410_LOCK_OFFSET, 0x18);
        fn model(
            list: Option<u32>,
            idx: u32,
            node: Option<u32>,
            pred: bool,
            log: &mut Vec<&'static str>,
        ) -> Option<u32> {
            log.push("enter");
            let mut out = None;
            if list.is_some() {
                let n = if idx != 0 {
                    log.push("56ddb0");
                    node
                } else {
                    node
                };
                if n.is_some() && pred {
                    log.push("56ddd0");
                    out = n;
                }
            }
            log.push("leave");
            out
        }
        // Empty list: lock, unlock, null.
        let mut log = vec![];
        assert_eq!(model(None, 0, Some(5), true, &mut log), None);
        assert_eq!(log, vec!["enter", "leave"]);
        // idx 0 uses the list head directly, no 56DDB0 call.
        log.clear();
        assert_eq!(
            model(Some(0x1000), 0, Some(0x1000), true, &mut log),
            Some(0x1000)
        );
        assert_eq!(log, vec!["enter", "56ddd0", "leave"]);
        // idx N passes N-1 to the lookup; null node -> null after unlock.
        log.clear();
        assert_eq!(model(Some(0x1000), 5, None, true, &mut log), None);
        assert_eq!(log, vec!["enter", "56ddb0", "leave"]);
        // Predicate failure returns null, not the node.
        log.clear();
        assert_eq!(model(Some(0x1000), 1, Some(0x2000), false, &mut log), None);
        assert_eq!(log, vec!["enter", "56ddb0", "leave"]);
        // Every path above logs enter/leave in pairs.
        assert_eq!(log.iter().filter(|&&s| s == "enter").count(), 1);
    }

    #[test]
    fn r626ib_48e600_key_lookup() {
        assert_eq!(R626IB_48E600_TABLE, 0x005B_64B4);
        assert_eq!(R626IB_48E600_STRIDE, 12);
        assert_eq!(R626IB_48E600_ENTRIES, 39);
        assert_eq!(
            R626IB_48E600_TABLE + R626IB_48E600_STRIDE * R626IB_48E600_ENTRIES as u32,
            R626IB_48E600_TERMINATOR
        );
        assert_eq!(R626IB_48E600_KEYS[0], 3);
        assert_eq!(R626IB_48E600_KEYS[38], 42);
        assert_eq!(R626IB_48E600_RETS[0], 0x0059_5724);
        assert_eq!(R626IB_48E600_RETS[38], 0x0059_5851);
        fn lookup(rows: &[(u32, u32)], key: u32) -> Option<u32> {
            let mut i = 0usize;
            while rows[i].0 != R626IB_48E600_TERMINATOR_KEY {
                if rows[i].0 == key {
                    return Some(rows[i].1);
                }
                i += 1;
            }
            None
        }
        let mut rows: Vec<(u32, u32)> = R626IB_48E600_KEYS
            .iter()
            .copied()
            .zip(R626IB_48E600_RETS.iter().copied())
            .collect();
        rows.push((R626IB_48E600_TERMINATOR_KEY, 0));
        for i in 0..R626IB_48E600_ENTRIES {
            assert_eq!(
                lookup(&rows, R626IB_48E600_KEYS[i]),
                Some(R626IB_48E600_RETS[i]),
                "row {i}"
            );
        }
        assert_eq!(lookup(&rows, 0), None); // zero terminates, never matches
        assert_eq!(lookup(&rows, 1), None);
        assert_eq!(lookup(&rows, 43), None);
        let mut sorted = R626IB_48E600_KEYS.to_vec();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), R626IB_48E600_ENTRIES);
        assert!(R626IB_48E600_KEYS.iter().all(|&k| k != 0));
    }

    #[test]
    fn r626ib_50fc00_float_compare() {
        assert_eq!(R626IB_50FC00_FLOAT_OFFSET, 0x908);
        fn model(a: f32, b: f32) -> i32 {
            let mut v = 0;
            if a > b {
                v = -1;
            }
            if a < b {
                return 1;
            }
            v
        }
        for (a, b, want) in [
            (2.0f32, 1.0f32, -1),
            (1.0, 2.0, 1),
            (1.0, 1.0, 0),
            (-0.0, 0.0, 0),
            (f32::NAN, 1.0, 0),
            (1.0, f32::NAN, 0),
            (f32::from_bits(0x7F80_0000), f32::from_bits(0x7F80_0000), 0),
        ] {
            assert_eq!(model(a, b), want, "{a} vs {b}");
        }
    }

    #[test]
    fn r626ib_5162c0_slot_check_then_sync() {
        assert_eq!(R626IB_5162C0_85282C, [0; 7]);
        assert_eq!(R626IB_5162C0_7C4CE4, [0; 7]);
        assert_eq!(R626IB_5162C0_853680, [0; 5]);
        assert_eq!(R626IB_5162C0_SLOTS, [4, 2, 3]);
        fn model(
            slots: &[u32; 5],
            g: u32,
            cur: u32,
            fix_ret: i32,
            log: &mut Vec<&'static str>,
        ) -> i32 {
            log.push("517070");
            if slots[4] == 0 || slots[2] == 0 || slots[3] == 0 {
                log.push("516340");
                return fix_ret;
            }
            if g != cur {
                log.push("516b90");
            }
            0
        }
        // Dumped slots 2/3/4 are all zero -> the fixup return is forwarded.
        let mut log = vec![];
        assert_eq!(
            model(
                &R626IB_5162C0_853680,
                R626IB_5162C0_85282C[0],
                R626IB_5162C0_7C4CE4[0],
                7,
                &mut log
            ),
            7
        );
        assert_eq!(log, vec!["517070", "516340"]);
        let slots = [0, 0, 1, 1, 1];
        log.clear();
        assert_eq!(model(&slots, 5, 5, 7, &mut log), 0);
        assert_eq!(log, vec!["517070"]);
        log.clear();
        assert_eq!(model(&slots, 5, 6, 7, &mut log), 0);
        assert_eq!(log, vec!["517070", "516b90"]);
        // Each gate alone forces the fixup branch (short-circuit order 4,2,3).
        for i in [2usize, 3, 4] {
            let mut s = slots;
            s[i] = 0;
            log.clear();
            assert_eq!(model(&s, 5, 6, 0x1234, &mut log), 0x1234);
            assert_eq!(log, vec!["517070", "516340"], "slot {i}");
        }
    }

    #[test]
    fn r626ib_4ebfd0_4ec040_callback_dispatch() {
        assert_eq!(R626IB_DISPATCH_TABLE_OFFSET, 0x2C);
        assert_eq!(R626IB_DISPATCH_STRIDE, 28);
        assert_eq!(R626IB_DISPATCH_ENTRY_DWORDS, 7);
        assert_eq!(R626IB_DISPATCH_STRIDE, R626IB_DISPATCH_ENTRY_DWORDS * 4);
        assert_eq!(R626IB_4EBFD0_CALLBACK_OFFSET, 0x10);
        assert_eq!(R626IB_4EC040_CALLBACK_OFFSET, 0x0C);
        assert_eq!(R626IB_DISPATCH_MISS, -1);
        fn dispatch(
            result: i32,
            table: u32,
            a1: u32,
            cb: &[u32; 7],
            field: usize,
            log: &mut Vec<(u32, u32)>,
        ) -> i32 {
            if result == R626IB_DISPATCH_MISS {
                return result;
            }
            let entry = table.wrapping_add(R626IB_DISPATCH_STRIDE * result as u32);
            if cb[field] != 0 {
                log.push((a1, cb[field]));
                0x700D
            } else {
                entry as i32
            }
        }
        let table = 0x4000_0000u32;
        let mut cb = [0u32; 7];
        cb[4] = 0x00AA_0001; // 0x4EBFD0 slot +0x10
        cb[3] = 0x00AA_0002; // 0x4EC040 slot +0x0C
        for (field, name) in [(4usize, "4EBFD0"), (3, "4EC040")] {
            let mut log = vec![];
            assert_eq!(dispatch(-1, table, 0x55, &cb, field, &mut log), -1);
            assert!(log.is_empty(), "{name}");
            assert_eq!(dispatch(2, table, 0x55, &cb, field, &mut log), 0x700D);
            assert_eq!(log, vec![(0x55, cb[field])], "{name}");
            let mut no_cb = cb;
            no_cb[field] = 0;
            log.clear();
            assert_eq!(
                dispatch(2, table, 0x55, &no_cb, field, &mut log),
                (table + 56) as i32
            );
            assert!(log.is_empty());
        }
    }

    #[test]
    fn r626ib_559660_ntoa_copy_and_ntohs() {
        assert_eq!(R626IB_559660_ADDR_OFFSET, 4);
        assert_eq!(R626IB_559660_PORT_OFFSET, 2);
        fn model(sockaddr: &[u8; 8], out: &mut [u8], out_port: Option<&mut u32>) -> i32 {
            let ip = format!(
                "{}.{}.{}.{}",
                sockaddr[4], sockaddr[5], sockaddr[6], sockaddr[7]
            );
            out[..ip.len()].copy_from_slice(ip.as_bytes());
            out[ip.len()] = 0;
            if let Some(p) = out_port {
                // ntohs of the little-endian word at offset 2 = big-endian bytes.
                *p = u32::from(u16::from_be_bytes([sockaddr[2], sockaddr[3]]));
            }
            1
        }
        let mut sock = [0u8; 8];
        sock[2] = 0x1F;
        sock[3] = 0x90; // 8080 in network order
        sock[4] = 192;
        sock[5] = 168;
        sock[6] = 1;
        sock[7] = 7;
        let mut out = [0u8; 16];
        let mut port = 0u32;
        assert_eq!(model(&sock, &mut out, Some(&mut port)), 1);
        assert_eq!(&out[..12], b"192.168.1.7\0");
        assert_eq!(port, 8080);
        let mut out2 = [0u8; 16];
        assert_eq!(model(&sock, &mut out2, None), 1);
        assert_eq!(&out2[..12], b"192.168.1.7\0");
        // Odd-length address: copy still terminates at the first zero byte.
        let mut s2 = [0u8; 8];
        s2[2] = 0x00;
        s2[3] = 0x50;
        s2[4] = 10;
        s2[5] = 0;
        s2[6] = 0;
        s2[7] = 1;
        let mut out3 = [0u8; 16];
        let mut port3 = 0u32;
        assert_eq!(model(&s2, &mut out3, Some(&mut port3)), 1);
        assert_eq!(&out3[..9], b"10.0.0.1\0");
        assert_eq!(port3, 80);
    }

    #[test]
    fn r626ib_56ba60_rgb565_expand() {
        assert_eq!(R626IB_56BA60_R_MASK, 0x1F);
        assert_eq!(R626IB_56BA60_G_MASK, 0x3F);
        assert_eq!(R626IB_56BA60_OUT_STRIDE, 3);
        fn model(src: &[u16], count: usize) -> Vec<u8> {
            let mut out = Vec::new();
            for &w in src.iter().take(count) {
                let w = u32::from(w);
                out.push((R626IB_56BA60_R_SCALE * (w & R626IB_56BA60_R_MASK)) as u8);
                out.push(
                    (R626IB_56BA60_G_SCALE * ((w >> R626IB_56BA60_G_SHIFT) & R626IB_56BA60_G_MASK))
                        as u8,
                );
                out.push((R626IB_56BA60_B_SCALE * (w >> R626IB_56BA60_B_SHIFT)) as u8);
            }
            out
        }
        assert_eq!(model(&[0xF800], 1), vec![0, 0, 248]);
        assert_eq!(model(&[0x07E0], 1), vec![0, 252, 0]);
        assert_eq!(model(&[0x001F], 1), vec![248, 0, 0]);
        assert_eq!(model(&[0x8410], 1), vec![128, 128, 128]);
        assert_eq!(model(&[0xFFFF, 0x0000], 2), vec![248, 252, 248, 0, 0, 0]);
        // Count is signed: <= 0 writes nothing.
        assert_eq!(model(&[0xF800], 0), Vec::<u8>::new());
    }

    #[test]
    fn r626ib_4a27f0_compare_state_machine() {
        assert_eq!(R626IB_4A27F0_72B818, [0; 7]);
        assert_eq!(R626IB_4A27F0_72B81C, [0; 7]);
        assert_eq!(R626IB_4A27F0_72B820, [0; 7]);
        assert_eq!(R626IB_4A27F0_72B824, [0; 7]);
        assert_eq!(R626IB_4A27F0_72928C, [0; 7]);
        assert_eq!(R626IB_4A27F0_COMPARE_TEXT, b"compare\0");
        assert_eq!(R626IB_4A27F0_COMPARE_PTR, 0x0059_7C9C);
        #[derive(Default, Clone, Copy)]
        struct St {
            cur: u32,
            last: u32,
            prev: u32,
            seen: u32,
        }
        fn model(s: &mut St, a1: u32, calls: &mut Vec<u32>) -> i32 {
            if s.cur == 0 {
                return R626IB_4A27F0_MISSING_RET; // 0x72928C = "compare"
            }
            if s.cur == s.last {
                if s.prev == s.seen {
                    return 0;
                }
                s.seen = s.prev;
            } else {
                s.last = s.cur;
            }
            calls.push(a1);
            0
        }
        let mut s = St::default();
        let mut calls = vec![];
        // Dumped zeros: missing path writes the "compare" pointer and returns 9.
        assert_eq!(model(&mut s, 0x55, &mut calls), 9);
        assert!(calls.is_empty());
        s.cur = 7;
        assert_eq!(model(&mut s, 1, &mut calls), 0);
        assert_eq!(s.last, 7);
        assert_eq!(calls, vec![1]);
        calls.clear();
        assert_eq!(model(&mut s, 2, &mut calls), 0); // prev == seen == 0
        assert!(calls.is_empty());
        s.prev = 9;
        assert_eq!(model(&mut s, 3, &mut calls), 0);
        assert_eq!(s.seen, 9);
        assert_eq!(calls, vec![3]);
        calls.clear();
        assert_eq!(model(&mut s, 4, &mut calls), 0);
        assert!(calls.is_empty());
        s.cur = 8;
        assert_eq!(model(&mut s, 5, &mut calls), 0);
        assert_eq!(s.last, 8);
        assert_eq!(calls, vec![5]);
    }

    #[test]
    fn r626ib_41d860_angle_delta_wrap() {
        assert_eq!(R626IB_41D860_HEADING_OFFSET, 0xD4);
        assert_eq!(R626IB_41D860_HALF_TURN, 512);
        assert_eq!(R626IB_41D860_FULL_TURN, 1024);
        fn model(new: i32, old: i32) -> i32 {
            let mut d = new.wrapping_sub(old);
            if d > R626IB_41D860_HALF_TURN {
                d -= R626IB_41D860_FULL_TURN;
            }
            if d < -R626IB_41D860_HALF_TURN {
                d += R626IB_41D860_FULL_TURN;
            }
            d
        }
        for (new, old, want) in [
            (600, 0, -424),
            (-600, 0, 424),
            (512, 0, 512),
            (513, 0, -511),
            (-512, 0, -512),
            (-513, 0, 511),
            (0, 100, -100),
            (1024, 0, 0),
            (-1024, 0, 0),
            (500, -500, -24),
            (5, 5, 0),
        ] {
            assert_eq!(model(new, old), want, "{new} - {old}");
        }
    }

    #[test]
    fn r626ib_53c590_callback_registration() {
        assert_eq!(R626IB_53C590_GLOBAL, 0x008A_F1B0);
        assert_eq!(R626IB_53C590_ADD_FN, 0x0053_C560);
        assert_eq!(R626IB_53C590_ADD2_FN, 0x0053_C500);
        assert_eq!(R626IB_53C590_REGISTER_CALL, 0x004E_5110);
        assert_eq!(R626IB_53C590_DISCARDED, -11);
        assert_eq!(
            R626IB_53C590_8AF1B0_TAIL,
            [2, 0, 1, 275, 102, 364, 116, 89, 14, 364, 102, 403, 116, 39, 14]
        );
        assert!(R626IB_53C590_8AF1B0_FIRST.iter().all(|&x| x != 0));
        fn model(a1: i32, a2: u32, mut reg: impl FnMut(u32, u32) -> u32) -> u32 {
            if a1 == 0 {
                let _ = reg(R626IB_53C590_ADD_FN, 1);
                reg(R626IB_53C590_ADD2_FN, a2)
            } else if a1 == R626IB_53C590_DISCARDED {
                reg(R626IB_53C590_ADD_FN, 0)
            } else {
                a2
            }
        }
        let mut calls = vec![];
        let r = model(0, 0x1234, |f, a| {
            calls.push((f, a));
            0x6000 + a
        });
        assert_eq!(calls, vec![(0x0053_C560, 1), (0x0053_C500, 0x1234)]);
        assert_eq!(r, 0x6000 + 0x1234);
        calls.clear();
        let r = model(-11, 0x1234, |f, a| {
            calls.push((f, a));
            0x6000 + a
        });
        assert_eq!(calls, vec![(0x0053_C560, 0)]);
        assert_eq!(r, 0x6000);
        calls.clear();
        assert_eq!(model(5, 0x1234, |_, _| panic!("must not register")), 0x1234);
        assert!(calls.is_empty());
    }

    #[test]
    fn r626ib_4321c0_key_lookup_validate() {
        assert_eq!(R626IB_4321C0_KEY_DWORDS, 4);
        fn model(
            key: [u32; 4],
            handle: Option<u32>,
            accept: bool,
            seen: &mut Option<[u32; 4]>,
            released: &mut u32,
        ) -> Option<u32> {
            *seen = Some(key);
            let h = handle?;
            if accept {
                Some(h)
            } else {
                *released += 1;
                None
            }
        }
        let key = [0x1111_0001, 0x2222_0002, 0x3333_0003, 0x4444_0004];
        let mut seen = None;
        let mut released = 0;
        assert_eq!(
            model(key, Some(0x77), true, &mut seen, &mut released),
            Some(0x77)
        );
        assert_eq!(seen, Some(key));
        assert_eq!(released, 0);
        assert_eq!(
            model(key, Some(0x77), false, &mut seen, &mut released),
            None
        );
        assert_eq!(released, 1);
        assert_eq!(model(key, None, true, &mut seen, &mut released), None);
        assert_eq!(released, 1);
    }

    #[test]
    fn r626ib_48fe10_assists_config() {
        assert_eq!(R626IB_48FE10_5B8120, [0x0069_2F6C; 7]);
        assert_eq!(R626IB_48FE10_5B8120_FIELD1C, [0; 7]);
        assert_eq!(R626IB_48FE10_7C4BF4, [0; 7]);
        assert_eq!(R626IB_48FE10_OPCARS_TEXT, b"opcars\0");
        assert_eq!(R626IB_48FE10_ASSISTS_BUTTON_TEXT, b"ASSISTS_BUTTON\0");
        assert_eq!(R626IB_48FE10_ASSISTS_TEXT, b"ASSISTS\0");
        assert_eq!(R626IB_48FE10_FIELD1C, 0x1C);
        fn model(selector: u32, field: &mut u32, log: &mut Vec<&'static str>) -> i32 {
            *field = 0;
            if selector == 1 || selector == 2 {
                *field = R626IB_48FE10_OPCARS_PTR;
            }
            log.push("ASSISTS_BUTTON");
            log.push("ASSISTS");
            log.push("link");
            0
        }
        let mut field = 0;
        let mut log = vec![];
        // Dumped selector 0: field +0x1C stays zero.
        assert_eq!(model(R626IB_48FE10_7C4BF4[0], &mut field, &mut log), 0);
        assert_eq!(field, 0);
        for sel in [1u32, 2] {
            log.clear();
            assert_eq!(model(sel, &mut field, &mut log), 0);
            assert_eq!(field, R626IB_48FE10_OPCARS_PTR, "selector {sel}");
            assert_eq!(log, vec!["ASSISTS_BUTTON", "ASSISTS", "link"]);
        }
        for sel in [0u32, 3, 4] {
            field = 0xDEAD;
            log.clear();
            assert_eq!(model(sel, &mut field, &mut log), 0);
            assert_eq!(field, 0);
            assert_eq!(log, vec!["ASSISTS_BUTTON", "ASSISTS", "link"]);
        }
    }

    #[test]
    fn r626ib_4df520_mask_lookup() {
        assert_eq!(R626IB_4DF520_853B68, [291, 269, 270, 410, 411, 0, 310]);
        assert_eq!(R626IB_4DF520_TABLE_ZERO, [0u32; 32]);
        assert_eq!(R626IB_4DF520_INDEX_MASK, 0x1F);
        fn model(bit: u32, a2: u32, idx: u32, table: &[u32; 32]) -> i32 {
            let v = 1u32 << (bit & 31);
            let cur = table[(idx & R626IB_4DF520_INDEX_MASK) as usize];
            if a2 != 0 {
                let prev = table[((idx.wrapping_sub(1)) & R626IB_4DF520_INDEX_MASK) as usize];
                if ((!prev) & v & cur) != 0 {
                    1
                } else {
                    0
                }
            } else if (v & cur) != 0 {
                1
            } else {
                0
            }
        }
        // The dumped table is all zero for every capture -> always 0.
        for idx in R626IB_4DF520_853B68 {
            for bit in [0u32, 3, 16, 31] {
                for a2 in [0u32, 1] {
                    assert_eq!(model(bit, a2, idx, &R626IB_4DF520_TABLE_ZERO), 0);
                }
            }
        }
        let mut t = [0u32; 32];
        t[5] = 8;
        t[4] = 0;
        assert_eq!(model(3, 0, 5, &t), 1);
        assert_eq!(model(3, 1, 5, &t), 1);
        t[4] = 8;
        assert_eq!(model(3, 1, 5, &t), 0); // already set in previous slot
        t[4] = 0;
        t[5] = 0x10;
        assert_eq!(model(3, 1, 5, &t), 0); // bit absent in current slot
        assert_eq!(model(4, 0, 5, &t), 1);
        let mut w = [0u32; 32];
        w[0] = 2;
        w[31] = 0;
        assert_eq!(model(1, 1, 0, &w), 1); // idx 0 wraps previous slot to 31
        w[31] = 2;
        assert_eq!(model(1, 1, 0, &w), 0);
    }

    #[test]
    fn r626ib_514f50_join_toggle() {
        assert_eq!(R626IB_514F50_8526B8, [[0u32; 8]; 7]);
        assert_eq!(R626IB_514F50_JOIN_TEXT, b"join\0");
        assert_eq!(R626IB_514F50_JOIN_PTR, 0x0059_E6CE);
        assert_eq!(R626IB_514F50_SLOT, 2);
        fn model(
            slot2: u32,
            probe_ret: u32,
            toggle: u32,
            g: &mut u32,
            fallback_ret: u32,
            log: &mut Vec<&'static str>,
        ) -> u32 {
            if slot2 == 0 {
                log.push("5150f0");
                return fallback_ret;
            }
            if probe_ret == 0 {
                return 0;
            }
            log.push("47ee80(join)");
            if toggle != 0 {
                *g &= !1;
            } else {
                *g |= 1;
            }
            0
        }
        // Dumped slot 2 is zero -> fallback path.
        let mut g = 0u32;
        let mut log = vec![];
        assert_eq!(
            model(R626IB_5162C0_853680[2], 0, 0, &mut g, 0x5150, &mut log),
            0x5150
        );
        assert_eq!(log, vec!["5150f0"]);
        assert_eq!(g, 0);
        log.clear();
        assert_eq!(model(1, 0, 0, &mut g, 0x5150, &mut log), 0);
        assert!(log.is_empty());
        assert_eq!(g, 0);
        assert_eq!(model(1, 7, 0, &mut g, 0, &mut log), 0);
        assert_eq!(g, 1);
        assert_eq!(log, vec!["47ee80(join)"]);
        g = 0xFF;
        log.clear();
        assert_eq!(model(1, 7, 1, &mut g, 0, &mut log), 0);
        assert_eq!(g, 0xFE);
        assert_eq!(log, vec!["47ee80(join)"]);
    }

    #[test]
    fn r626ib_420570_shutdown_sequence() {
        assert_eq!(R626IB_420570_STATE, [2, 2, 2, 2, 2, 1, 2]);
        assert_eq!(R626IB_420570_FLAG, [0; 7]);
        assert_eq!(R626IB_420570_QUEUE, [0; 7]);
        assert_eq!(R626IB_420570_STATE_SHUTDOWN, 3);
        assert_eq!(R626IB_420570_PURGE_MS, 1000);
        fn model(
            state: &mut u32,
            flag: u32,
            pending: &mut dyn FnMut() -> i32,
            log: &mut Vec<&'static str>,
        ) {
            if *state == R626IB_420570_STATE_SHUTDOWN {
                log.push("420b90");
                return;
            }
            if flag != 0 {
                log.push("421720");
            }
            *state = 0;
            log.push("5499c0:1000");
            while pending() > 0 {
                log.push("54a790");
            }
            log.push("54a4c8");
            log.push("4205e0");
            log.push("41fd40");
        }
        // Dumped states 1/2 and zero flag: the normal drain path runs.
        for &state in &R626IB_420570_STATE {
            let mut s = state;
            let mut log = vec![];
            let mut p = || 0;
            model(&mut s, R626IB_420570_FLAG[0], &mut p, &mut log);
            assert_eq!(s, 0);
            assert_eq!(log, vec!["5499c0:1000", "54a4c8", "4205e0", "41fd40"]);
        }
        let mut s = 3;
        let mut log = vec![];
        let mut p = || 0;
        model(&mut s, 1, &mut p, &mut log);
        assert_eq!(s, 3);
        assert_eq!(log, vec!["420b90"]);
        let mut s = 2;
        log.clear();
        let mut q = vec![2i32, 1, 0].into_iter();
        let mut p = || q.next().unwrap_or(0);
        model(&mut s, 1, &mut p, &mut log);
        assert_eq!(
            log,
            vec![
                "421720",
                "5499c0:1000",
                "54a790",
                "54a790",
                "54a4c8",
                "4205e0",
                "41fd40"
            ]
        );
    }

    #[test]
    fn r626ib_479860_mode_select() {
        assert_eq!(R626IB_479860_7C4BEC, [0; 7]);
        assert_eq!(R626IB_479860_5B7614, [0; 7]);
        assert_eq!(R626IB_479860_RET, 2);
        fn model(a1: u32, status: u32, sel: u32, flag: &mut u8, apply: &mut Option<u32>) -> i32 {
            *flag = 0;
            if a1 == 0 {
                return 2;
            }
            if a1 <= 1 {
                if status == 0 {
                    *apply = Some(if sel == 1 { sel } else { 0 });
                } else if status != 1 {
                    return 2;
                }
            } else if a1 != 3 {
                return 2;
            }
            *flag = 1;
            2
        }
        let mut flag = 9;
        let mut apply = None;
        assert_eq!(model(0, 0, 0, &mut flag, &mut apply), 2);
        assert_eq!(flag, 0);
        assert_eq!(apply, None);
        assert_eq!(model(1, 0, 0, &mut flag, &mut apply), 2);
        assert_eq!(flag, 1);
        assert_eq!(apply, Some(0));
        apply = None;
        assert_eq!(model(1, 0, 1, &mut flag, &mut apply), 2);
        assert_eq!(apply, Some(1));
        apply = None;
        assert_eq!(model(1, 1, 1, &mut flag, &mut apply), 2);
        assert_eq!(flag, 1);
        assert_eq!(apply, None);
        flag = 9;
        assert_eq!(model(1, 2, 1, &mut flag, &mut apply), 2);
        assert_eq!(flag, 0);
        flag = 0;
        assert_eq!(model(3, 0, 0, &mut flag, &mut apply), 2);
        assert_eq!(flag, 1);
        for a1 in [2u32, 4, 0xFFFF_FFFF] {
            flag = 9;
            assert_eq!(model(a1, 0, 0, &mut flag, &mut apply), 2);
            assert_eq!(flag, 0, "a1={a1}");
        }
    }

    #[test]
    fn r626ib_557ce0_hex_dump() {
        assert_eq!(R626IB_557CE0_BYTES, 10);
        assert_eq!(R626IB_557CE0_HEX_BASE, 16);
        assert_eq!(R626IB_557CE0_HEX_TABLE, 0x005C_7A5C);
        assert_eq!(R626IB_557CE0_HEX_DIGITS, b"0123456789abcdef");
        assert_eq!(R626IB_557CE0_TRAILER_OFFSET, 10);
        fn model(bytes: &[u8; 10], trailer: [u8; 2]) -> (String, u16) {
            let mut s = String::new();
            for b in bytes {
                s.push(R626IB_557CE0_ZERO_CHAR as char);
                s.push(R626IB_557CE0_X_CHAR as char);
                s.push_str(&format!("{b:x}"));
                s.push(R626IB_557CE0_SPACE_CHAR as char);
            }
            (s, u16::from_be_bytes(trailer))
        }
        let bytes = [0x00, 0x0F, 0x10, 0xA5, 0xFF, 0x01, 0x02, 0x03, 0x04, 0x05];
        let (s, tail) = model(&bytes, [0x1F, 0x90]);
        assert_eq!(s, "0x0 0xf 0x10 0xa5 0xff 0x1 0x2 0x3 0x4 0x5 ");
        assert_eq!(tail, 0x1F90);
        let (s, tail) = model(&[0; 10], [0xAB, 0xCD]);
        assert_eq!(s, "0x0 ".repeat(10));
        assert_eq!(tail, 0xABCD);
    }

    #[test]
    fn r626ib_443cd0_generation_cleanup() {
        assert_eq!(R626IB_443CD0_661A0C, [0; 7]);
        fn model(old: u32, new: u32, ret: i32, pred: bool, log: &mut Vec<&'static str>) -> i32 {
            if old != new {
                if pred {
                    log.push("442ef0(old)");
                }
                log.push("442e50(new)");
                log.push("4438e0(a2)");
            }
            ret
        }
        let mut log = vec![];
        assert_eq!(model(5, 5, 0x77, true, &mut log), 0x77);
        assert!(log.is_empty());
        assert_eq!(model(5, 6, 0x77, true, &mut log), 0x77);
        assert_eq!(log, vec!["442ef0(old)", "442e50(new)", "4438e0(a2)"]);
        log.clear();
        assert_eq!(model(5, 6, -1, false, &mut log), -1);
        assert_eq!(log, vec!["442e50(new)", "4438e0(a2)"]);
    }

    #[test]
    fn r626ib_487bc0_fog_copy() {
        assert_eq!(R626IB_487BC0_8287D4, [1; 7]);
        assert_eq!(
            R626IB_487BC0_SRC,
            [8, 17, 3840, 32, 0, 1, 1, 1, 0, 0, 0, 1, 0, 0, 1, 1, 1, 1065065935, 1]
        );
        assert_eq!(R626IB_487BC0_DST, [0; 19]);
        assert_eq!(R626IB_487BC0_COUNT, 19);
        assert_eq!(R626IB_487BC0_FOG_TEXT, b"GRAPH_FOG\0");
        assert_eq!(R626IB_487BC0_CASCADE_TEXT, b"GRAPH_FOG_CASCADE\0");
        assert_eq!(R626IB_487BC0_SRC_ADDR, 0x007C_3D1C);
        assert_eq!(R626IB_487BC0_DST_ADDR, 0x0072_8AB8);
        fn model(init: u32, dst: &mut [u32; 19], log: &mut Vec<&'static str>) {
            if init == 0 {
                log.push("GRAPH_FOG");
                log.push("GRAPH_FOG_CASCADE");
            }
            log.push("487b60");
            *dst = R626IB_487BC0_SRC;
        }
        // Dumped 0x8287D4 = 1: setup block skipped, 19-dword copy still runs.
        let mut dst = [0u32; 19];
        let mut log = vec![];
        model(R626IB_487BC0_8287D4[0], &mut dst, &mut log);
        assert_eq!(dst, R626IB_487BC0_SRC);
        assert_eq!(log, vec!["487b60"]);
        dst = [0; 19];
        log.clear();
        model(0, &mut dst, &mut log);
        assert_eq!(log, vec!["GRAPH_FOG", "GRAPH_FOG_CASCADE", "487b60"]);
        assert_eq!(dst, R626IB_487BC0_SRC);
        // Only the first 19 dwords (76 bytes) are copied.
        assert_eq!(R626IB_487BC0_COUNT * 4, 76);
    }

    #[test]
    fn r626ib_serial_lookup_and_escape() {
        assert_eq!(R626IB_SERIAL_5C79B0, [0; 7]);
        assert_eq!(R626IB_SERIAL_TABLE, [[0u32; 16]; 7]);
        assert_eq!(R626IB_SERIAL_TABLE_LEN, 16);
        assert_eq!(R626IB_SERIAL_STATUS_OFFSET, 0x234);
        assert_eq!(R626IB_SERIAL_HANDLE_OFFSET, 4);
        assert_eq!(R626IB_ESCAPE_SET_BREAK, 5);
        fn lookup(
            a1: u32,
            table: &[u32; 16],
            status: &[u32; 16],
            cs: &mut u32,
            log: &mut Vec<&'static str>,
        ) -> u32 {
            if *cs == 0 {
                *cs = 0x5A5A_0001; // sub_555490 return stored in 0x5C79B0
                log.push("555490");
            }
            log.push("enter");
            let r = if a1 < 16 && table[a1 as usize] != 0 {
                status[a1 as usize]
            } else {
                0
            };
            log.push("leave");
            r
        }
        fn escape(a1: u32, table: &[u32; 16], cs: &mut u32, log: &mut Vec<&'static str>) {
            log.push("SetLastError(0)");
            if *cs == 0 {
                *cs = 0x5A5A_0001;
                log.push("555490");
            }
            log.push("enter");
            if a1 < 16 && table[a1 as usize] != 0 {
                log.push("EscapeCommFunction(handle,5)");
            }
            log.push("leave");
        }
        let zero = [0u32; 16];
        let status = [0u32; 16];
        // Dumped table is all zero: lookup lazily creates the section and returns 0.
        let mut cs = R626IB_SERIAL_5C79B0[0];
        let mut log = vec![];
        assert_eq!(lookup(0, &zero, &status, &mut cs, &mut log), 0);
        assert_eq!(cs, 0x5A5A_0001);
        assert_eq!(log, vec!["555490", "enter", "leave"]);
        for a1 in 0..16u32 {
            let mut cs = 1;
            let mut log = vec![];
            assert_eq!(lookup(a1, &zero, &status, &mut cs, &mut log), 0);
            assert_eq!(log, vec!["enter", "leave"]);
        }
        // Synthetic present entry returns field +0x234; index 16 is out of range.
        let mut table = [0u32; 16];
        table[3] = 0xAAAA_0000;
        let mut st = [0u32; 16];
        st[3] = 0x234;
        let mut cs = 1;
        log.clear();
        assert_eq!(lookup(3, &table, &st, &mut cs, &mut log), 0x234);
        assert_eq!(log, vec!["enter", "leave"]);
        log.clear();
        assert_eq!(lookup(16, &table, &st, &mut cs, &mut log), 0);
        assert_eq!(log, vec!["enter", "leave"]);
        // Escape path: SetLastError(0), lazy CS, then EscapeCommFunction(handle,5).
        let mut cs = 0;
        log.clear();
        escape(3, &table, &mut cs, &mut log);
        assert_eq!(
            log,
            vec![
                "SetLastError(0)",
                "555490",
                "enter",
                "EscapeCommFunction(handle,5)",
                "leave"
            ]
        );
        let mut cs = 0;
        log.clear();
        escape(2, &table, &mut cs, &mut log);
        assert_eq!(log, vec!["SetLastError(0)", "555490", "enter", "leave"]);
    }
}
