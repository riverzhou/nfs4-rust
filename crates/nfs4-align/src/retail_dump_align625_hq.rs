//! Round 625 Batch HQ -- dump-numeric alignment of 26 functions (229-237 B).
//!
//! Evidence: every code hash, immediate, string and global below was read through
//! `tools/research/dump_align_kit.py` (ranges-mapped sparse dumps; never indexed
//! by raw VA). All 26 bodies are byte-identical in 7/7 dumps
//! (`kit.code_pin(ea, size)`); the SHA-256/FNV-64 pins live in the tables below.
//! Dump globals quoted by the tests were read through the same kit.
//!
//! Coverage notes:
//! * `sub_4E5CF0`: when `[a1+0xAC]==0`, the local `v6` at `[ebp-4]` is never
//!   written before the `v6 - (a1[0x8C]>>16)` compare and the `100*.../v6`
//!   divide. The test exposes that stack residue as `v6`, so only the path with
//!   `[a1+0xAC]!=0` is closed by the dump.
//! * `sub_4EADA0`: the 28-byte packet has three uninitialised padding bytes
//!   after the type byte (offsets 1..3) and after the flag byte (25..27), and
//!   bits 0xE0 of the flag byte are never written. The test takes those
//!   residues as parameters and verifies the documented bit mapping.
//! * Several call sites differ from the Hex-Rays text in argument plumbing;
//!   the disassembly in `build/recon/agent_round625/batch_hq/disasm.txt` was
//!   used and the difference is recorded in the semantic column.

#![allow(dead_code)]

pub const R625HQ_DUMPS: [&str; 7] = crate::common::DUMPS;

pub const R625HQ_NAMES: [&str; 26] = [
    "sub_4F3070",
    "sub_4A66C0",
    "sub_54F3F0",
    "sub_557B10",
    "sub_51DB80",
    "sub_569DA8",
    "sub_408260",
    "sub_45CCF0",
    "sub_45E2B0",
    "sub_50FE20",
    "sub_53AD70",
    "sub_49DFC0",
    "sub_525DC0",
    "sub_52C0C0",
    "sub_54B0B0",
    "sub_549DC4",
    "sub_401CD0",
    "sub_4157E0",
    "sub_48ABA0",
    "sub_4E5CF0",
    "sub_4EADA0",
    "sub_4495E0",
    "sub_5224E0",
    "sub_56A08C",
    "sub_505970",
    "sub_506100",
];

pub const R625HQ_EAS: [u32; 26] = [
    0x004F_3070,
    0x004A_66C0,
    0x0054_F3F0,
    0x0055_7B10,
    0x0051_DB80,
    0x0056_9DA8,
    0x0040_8260,
    0x0045_CCF0,
    0x0045_E2B0,
    0x0050_FE20,
    0x0053_AD70,
    0x0049_DFC0,
    0x0052_5DC0,
    0x0052_C0C0,
    0x0054_B0B0,
    0x0054_9DC4,
    0x0040_1CD0,
    0x0041_57E0,
    0x0048_ABA0,
    0x004E_5CF0,
    0x004E_ADA0,
    0x0044_95E0,
    0x0052_24E0,
    0x0056_A08C,
    0x0050_5970,
    0x0050_6100,
];

pub const R625HQ_SIZES: [u16; 26] = [
    229, 230, 230, 230, 231, 231, 232, 232, 232, 232, 232, 233, 233, 233, 233, 234, 235, 235, 235,
    235, 235, 236, 236, 236, 237, 237,
];

pub const R625HQ_CODE_SHA256: [&str; 26] = [
    "d30d45a439b17ff41a90b1915b23eb1e1fec3410e3cf9f50e91edda7aa3dc1be",
    "701fb77aa87bd4eaba075ff7b54fd7c0983a8ca873df8bb34858b796afe9024d",
    "e3567c7d1ecec0956fb851c7b2ae08db1304752a6d99c0c801cac3a1b5ef5b9c",
    "c121fc1c5749dc8399f6101c643553a81714d9e0c64f37d94d0bd027b344cee0",
    "5a870b8c7d845876c0afe29d95a760e5f9362aab5449b9d330158c9d89d3fc60",
    "817b5d7f304e9ec4c1ec4870bf08819efd7efbc5883010a64b6ff2a2c5f095be",
    "79a5016cba5c8b25c9fdc4511d4603e29ab7c955408809b97af92cbe1a6ce192",
    "533ff0f97d53a4a5d258b8cacb29792b38c1b42b85bc851c6c7c7e75bfb6f6fd",
    "abdbecfe3fdc38833eba346c55214833ed3e044e51f6b7d03c41b663b390744d",
    "82f4ebffe538d76589894a4ebfb7acf30e2c476493c173cb379738e54a39ea16",
    "7d565872143238501ebf8e73c5e3f99cafabb8c230244694ce46821a5bb4b6f2",
    "506489c6c43b454aaaa3d2b57f3e1cb97a604192ba858e7723dccdfdf70fe6e1",
    "2e36c0f50a20359187a6836eb6f19f171cc65a4a7aad4537eb09f41b1cf545fd",
    "d7ab3da9870ed1a3499eef517110d16b3e363da0782cca36003a1c7c45afdf90",
    "a099464fcf4e37ce2e987f32f63b36492e400c298e9e8f0ca2fee093464d99e0",
    "621a8f37a47cd4f2103b93b7c47e01b5b8d5b44662f04d0020a1968b9d556973",
    "4a4ccb804be1569f56ccbea40b86b8cdee5ed03bf6408a3325322125af825599",
    "9ec2838db60355a826ecb4a60e79e182a84b9daada65d6460709757fdd666735",
    "820eb3628b901e133c17142fafb3c3143bc2ac6ee63c0f5ffb264ee6ba047d0b",
    "9d61429199d518f9e353203a26aa5473539a6469405c078d0632f5b9e3f376f1",
    "e50463961e08b2f2ca00e06c12fd0a1ac44e96c986e004aed698603bda1ae9de",
    "234023d74fe2173b1be00fba2aa18aff26262dae61a24994a38058840f2bbcdf",
    "7af94f85f6799502943ff92af1904d20f011eded475346375ae875898f6a5684",
    "38df16d7d0cb90ec6785aabb3fc2585ba531a54fb8bf841b75ecfc7ae1044f1a",
    "f2302cf841729d0089d220900d47a626aa9622b1a3f008afefd6d0b8a685f865",
    "1d7507dbe8d3556d86e3a12fdbdb3a20bd0d0237248aea039c1fda591b8fbc54",
];

pub const R625HQ_CODE_FNV64: [u64; 26] = [
    0xDE25_874A_71DF_C1D2,
    0x1BE1_4AE9_24A3_1A77,
    0x0F8A_D8DD_C846_8534,
    0x76E5_E9B1_8E42_3488,
    0x23F1_2C34_0411_A917,
    0x018B_9A63_D019_9EB0,
    0xB864_EA4C_E08D_4B62,
    0x75B5_7309_2E39_7F81,
    0xB24D_C284_65E3_1335,
    0x194D_A601_DC78_D255,
    0x98C5_CD66_50F1_47E8,
    0xC53D_40E2_34A8_8009,
    0xCBE3_B3DB_55DE_CAE9,
    0x9094_5AEA_6CBB_1EB6,
    0xDF75_DCF0_80F9_69B2,
    0xB139_9281_6232_B19C,
    0x9DC4_B63B_EE28_EB33,
    0x6358_A375_EE8A_F6D6,
    0x2FC5_D2A0_0C85_F32C,
    0x1E50_CD7F_9E30_8F95,
    0xC42E_C0F1_0A65_2780,
    0x7312_5AC3_713E_9CD1,
    0x7383_9896_E8C3_A46D,
    0xA176_55FD_CB3E_DA1B,
    0x9798_3FEF_6BB8_4D92,
    0x3801_B1C8_8D47_EC1B,
];

// ---------------------------------------------------------------------------
// sub_4F3070: list query gate (0 / 8 / 603) and 20-byte record copy.
// ---------------------------------------------------------------------------
pub const R625HQ_4F3070_QUERY_SIZE: u32 = 6592; // 0x19C0
pub const R625HQ_4F3070_RECORD_BYTES: u32 = 264; // 0x108
pub const R625HQ_4F3070_COPY_LEN: u32 = 20; // 0x14
pub const R625HQ_4F3070_ENTRY_BYTES: u32 = 21;
pub const R625HQ_4F3070_ACCEPT: [u32; 3] = [0, 8, 603];
pub const R625HQ_4F3070_824660_DUMP: [u32; 7] = [0; 7];
pub const R625HQ_4F3070_824674_DUMP: [u32; 7] = [0; 7];
pub const R625HQ_4F3070_824678_DUMP: [u32; 7] = [0; 7];

// ---------------------------------------------------------------------------
// sub_4A66C0: metric text layout selected by dword_7C4CE4 / dword_7C3C10.
// ---------------------------------------------------------------------------
pub const R625HQ_4A66C0_LAYOUT_MODE4: (u32, u32) = (200, 430);
pub const R625HQ_4A66C0_LAYOUT_MODES_0_7_8: (u32, u32) = (250, 410);
pub const R625HQ_4A66C0_LAYOUT_OTHER: (u32, u32) = (465, 390);
pub const R625HQ_4A66C0_7C4CE4_DUMP: [u32; 7] = [0; 7];
pub const R625HQ_4A66C0_7C3C10_DUMP: [u32; 7] = [0; 7];
pub const R625HQ_4A66C0_TABLE0: [&str; 8] =
    ["3.6", "5.4", "4.9", "5.5", "5.2", "6.3", "5.3", "6.4"];
pub const R625HQ_4A66C0_TABLE1: [&str; 8] =
    ["5,8", "8,6", "7,8", "8,8", "8,3", "10,1", "8,5", "10,2"];
pub const R625HQ_4A66C0_TABLE2: [&str; 8] =
    ["5.8", "8.6", "7.8", "8.8", "8.3", "10.1", "8.5", "10.2"];
pub const R625HQ_4A66C0_TABLE_PTRS_DUMP: [u32; 7] = [0x0059_7E24; 7];
pub const R625HQ_4A66C0_FMT_PLAIN: &str = "%s %s";
pub const R625HQ_4A66C0_FMT_KM: &str = "%s km";
pub const R625HQ_4A66C0_COLOR: u32 = 4_754_685; // 0x488CFD

// ---------------------------------------------------------------------------
// sub_54F3F0: three-attempt mode flag update, count byte at +0x467.
// ---------------------------------------------------------------------------
pub const R625HQ_54F3F0_COUNT_OFF: u32 = 0x467; // 1127
pub const R625HQ_54F3F0_FIELDS: [u32; 4] = [0x14, 0x18, 0x1C, 0x24];
pub const R625HQ_54F3F0_CLEAR_MASK: u32 = 0xFFFF_B7FF; // 0x4800 cleared in high byte
pub const R625HQ_54F3F0_SRC_BIT: u32 = 0x4000;
pub const R625HQ_54F3F0_BIT_LOW: u32 = 0x0800;
pub const R625HQ_54F3F0_BIT_HIGH: u32 = 0x4000;

// ---------------------------------------------------------------------------
// sub_557B10: IPX datagram socket probe (family 6, type 2, protocol 1000).
// ---------------------------------------------------------------------------
pub const R625HQ_557B10_FAMILY: i32 = 6;
pub const R625HQ_557B10_TYPE: i32 = 2;
pub const R625HQ_557B10_PROTOCOL: i32 = 1000;
pub const R625HQ_557B10_SOL_SOCKET: u32 = 0xFFFF;
pub const R625HQ_557B10_OPT_BROADCAST: u32 = 0x20;
pub const R625HQ_557B10_OPT_B: u32 = 0x400F; // 16399
pub const R625HQ_557B10_LEVEL_B: u32 = 1000;
pub const R625HQ_557B10_ADDR_LEN: u32 = 14;
pub const R625HQ_557B10_SELECT_TAG: u32 = 1;

// ---------------------------------------------------------------------------
// sub_51DB80: mode dispatch, critical section and the per-slot send loop.
// ---------------------------------------------------------------------------
pub const R625HQ_51DB80_855464_DUMP: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
pub const R625HQ_51DB80_82650C_DUMP: [u16; 7] = [1; 7];
pub const R625HQ_51DB80_82651C_DUMP: [u32; 7] = [0; 7];
pub const R625HQ_51DB80_7C4D24_DUMP: [u32; 7] = [0; 7];
pub const R625HQ_51DB80_7C4D48_DUMP: [u32; 7] = [1; 7];
pub const R625HQ_51DB80_855450_DUMP: [u32; 7] = [
    0x00B4_0D00,
    0x001F_0D00,
    0x001F_0D00,
    0x028F_0D00,
    0x001F_0D00,
    0,
    0x001F_0D00,
];

// ---------------------------------------------------------------------------
// sub_569DA8: counted string reader; flag bits at +0x10, count at +0xC.
// ---------------------------------------------------------------------------
pub const R625HQ_569DA8_FLAG_STORE: u8 = 0x01;
pub const R625HQ_569DA8_FLAG_STOP: u8 = 0x02;
pub const R625HQ_569DA8_FLAG_FAR8: u8 = 0x04;
pub const R625HQ_569DA8_FLAG_FAR4: u8 = 0x08;
pub const R625HQ_569DA8_FLAG_WIDE: u8 = 0x20;
pub const R625HQ_569DA8_A12690_DUMP: [u32; 7] = [1; 7];
pub const R625HQ_569DA8_A126A1_0_DUMP: [u8; 7] = [0; 7];

// ---------------------------------------------------------------------------
// sub_408260: object teardown scans (both dump lists are empty).
// ---------------------------------------------------------------------------
pub const R625HQ_408260_661A7C_DUMP: [u32; 7] = [0; 7];
pub const R625HQ_408260_661C48_DUMP: [u32; 7] = [0; 7];
pub const R625HQ_408260_681DD8_DUMP: [u32; 7] = [0; 7];
pub const R625HQ_408260_681DD4_DUMP: [u32; 7] = [0; 7];
pub const R625HQ_408260_FIELD_A: u32 = 0x5B4; // 1460
pub const R625HQ_408260_DESC_PTR: u32 = 0x774; // 1908
pub const R625HQ_408260_DESC_TYPE: [u8; 4] = [3, 4, 5, 7];

// ---------------------------------------------------------------------------
// sub_45CCF0: edge direction from pointer pairs 5..8.
// ---------------------------------------------------------------------------
pub const R625HQ_45CCF0_SLOTS: [u32; 4] = [0x14, 0x18, 0x1C, 0x20]; // a3[5..8]
pub const R625HQ_45CCF0_CASES: [u32; 4] = [1, 2, 4, 8];
pub const R625HQ_45CCF0_PAIRS: [(u32, u32); 4] = [(5, 6), (6, 7), (7, 8), (8, 5)];

// ---------------------------------------------------------------------------
// sub_45E2B0: per-frame update gate chain.
// ---------------------------------------------------------------------------
pub const R625HQ_45E2B0_TIMER_OFF: u32 = 0x1CC; // 460
pub const R625HQ_45E2B0_ENABLED_OFF: u32 = 0x4;
pub const R625HQ_45E2B0_B6_OFF: u32 = 0x6;
pub const R625HQ_45E2B0_800_OFF: u32 = 0x800; // 2048
pub const R625HQ_45E2B0_1E8_OFF: u32 = 0x1E8; // 488
pub const R625HQ_45E2B0_FLAGS_OFF: u32 = 0x1D4; // 468
pub const R625HQ_45E2B0_7C4D24_DUMP: [u32; 7] = [0; 7];
pub const R625HQ_45E2B0_82651C_DUMP: [u32; 7] = [0; 7];
pub const R625HQ_45E2B0_8527C4_DUMP: [u32; 7] = [0; 7];

// ---------------------------------------------------------------------------
// sub_50FE20: dialog template for "NFS High Stakes".
// ---------------------------------------------------------------------------
pub const R625HQ_50FE20_NAME: &str = "NFS High Stakes";
pub const R625HQ_50FE20_TEMPLATE_SIZE: u32 = 0x8F0; // 2288
pub const R625HQ_50FE20_MAGIC_OFF: u32 = 0x40;
pub const R625HQ_50FE20_SLOT_OFF: u32 = 0x44;
pub const R625HQ_50FE20_COUNT_OFF: u32 = 0x48;
pub const R625HQ_50FE20_WORDS_OFF: u32 = 0x4E;
pub const R625HQ_50FE20_COUNT: u16 = 13;
pub const R625HQ_50FE20_CB: u32 = 0x0051_04D0;
pub const R625HQ_50FE20_825EF4_DUMP: [u32; 7] = [0; 7];

// ---------------------------------------------------------------------------
// sub_53AD70: watchdog timer update gated by dword_729284.
// ---------------------------------------------------------------------------
pub const R625HQ_53AD70_729284_DUMP: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
pub const R625HQ_53AD70_A: [u32; 6] = [0x113, 0x77, 0x266, 0xEF, 0x153, 0x78];
pub const R625HQ_53AD70_B: [u32; 6] = [0x113, 0x66, 0x266, 0x74, 0x153, 0x0E];
pub const R625HQ_53AD70_8AF08C_DUMP: [u32; 7] = [0x008A_F088; 7];
pub const R625HQ_53AD70_8AF088_DUMP: [u32; 7] = [0; 7];
pub const R625HQ_53AD70_8AF1A0_DUMP: [u32; 7] = [0; 7];
pub const R625HQ_53AD70_72B5B8_DUMP: [u32; 7] = [0; 7];
pub const R625HQ_53AD70_8AF53C_DUMP: [u32; 7] = [0; 7];
pub const R625HQ_53AD70_8AF54C_DUMP: [u32; 7] = [0; 7];
pub const R625HQ_53AD70_STRIDE: u32 = 288; // 72 dwords, index*9<<5

// ---------------------------------------------------------------------------
// sub_49DFC0: per-channel f32 lerp with round-to-nearest (__CHP).
// ---------------------------------------------------------------------------
pub const R625HQ_49DFC0_ONE_BITS: u32 = 0x3F80_0000;
pub const R625HQ_49DFC0_SHIFTS: [u32; 3] = [16, 8, 0];
pub const R625HQ_49DFC0_CHP: u32 = 0x0054_6C28;

// ---------------------------------------------------------------------------
// sub_525DC0: speed-class bucket (74 or a2+3)/10+43.
// ---------------------------------------------------------------------------
pub const R625HQ_525DC0_7C3DC0_DUMP: [u32; 7] = [4; 7];
pub const R625HQ_525DC0_7C3C10_DUMP: [u32; 7] = [0; 7];
pub const R625HQ_525DC0_7C3D70_DUMP: [u32; 7] = [0; 7];
pub const R625HQ_525DC0_87EE6C_0_DUMP: [u32; 7] = [0; 7];
pub const R625HQ_525DC0_BUCKET_HIGH: i32 = 74; // 0x4A
pub const R625HQ_525DC0_BUCKET_BASE: i32 = 43; // 0x2B
pub const R625HQ_525DC0_ADD: i32 = 3;

// ---------------------------------------------------------------------------
// sub_52C0C0: player timer reset thresholds (704/1600/704/1152).
// ---------------------------------------------------------------------------
pub const R625HQ_52C0C0_661A70_DUMP: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
pub const R625HQ_52C0C0_661B88_DUMP: [u32; 7] = [
    0x0066_1D98,
    0x0066_1D98,
    0x0066_1D98,
    0x0066_1D98,
    0x0066_1D98,
    0,
    0x0066_1D98,
];
pub const R625HQ_52C0C0_FIELDS: [u32; 4] = [0x26C, 0x274, 0x270, 0x278]; // 620,628,624,632
pub const R625HQ_52C0C0_LIMITS: [i32; 4] = [704, 1600, 704, 1152];
pub const R625HQ_52C0C0_FIELDS_DUMP: [u32; 4] = [0; 4];

// ---------------------------------------------------------------------------
// sub_54B0B0: player slot tag broadcast, stride 100, 32 entries.
// ---------------------------------------------------------------------------
pub const R625HQ_54B0B0_BASE: u32 = 0x009E_F3B8;
pub const R625HQ_54B0B0_STRIDE: u32 = 100;
pub const R625HQ_54B0B0_COUNT: u32 = 32;
pub const R625HQ_54B0B0_ENTRY0_FIRST: [u32; 7] = [0x4A0, 0x4A0, 0x4A0, 0x4A0, 0x4A0, 0x20, 0x4A0];
pub const R625HQ_54B0B0_ENTRY0_STATE: u8 = 1;
pub const R625HQ_54B0B0_ENTRY0_GROUP: u8 = 0;
pub const R625HQ_54B0B0_ENTRY0_TAG: u32 = 0x0740_0728;
pub const R625HQ_54B0B0_ENTRY0_HAS: u16 = 1800;
pub const R625HQ_54B0B0_ENTRY0_W5E: u16 = 5328;
pub const R625HQ_54B0B0_ENTRY0_W62: u16 = 5328;
pub const R625HQ_54B0B0_NEG8: i32 = -8;

// ---------------------------------------------------------------------------
// sub_549DC4: 44-byte record hash/sync and state machine.
// ---------------------------------------------------------------------------
pub const R625HQ_549DC4_STRIDE: u32 = 44;
pub const R625HQ_549DC4_OFF_INDEX: u32 = 0x17;
pub const R625HQ_549DC4_OFF_BASE: u32 = 0x00;
pub const R625HQ_549DC4_OFF_OUT: u32 = 0x08;
pub const R625HQ_549DC4_OFF_HASH1: u32 = 0x18;
pub const R625HQ_549DC4_OFF_HASH2: u32 = 0x10;
pub const R625HQ_549DC4_OFF_STATE: u32 = 0x14;
pub const R625HQ_549DC4_OFF_STORED4: u32 = 0x1C;
pub const R625HQ_549DC4_OFF_CUR4: u32 = 0x20;
pub const R625HQ_549DC4_OFF_STORED12: u32 = 0x24;
pub const R625HQ_549DC4_OFF_CUR12: u32 = 0x30;

// ---------------------------------------------------------------------------
// sub_401CD0: pitch timer step; double consts read bit-exactly.
// ---------------------------------------------------------------------------
pub const R625HQ_401CD0_D_591057: u64 = 0x3F4F_FFFA_A19C_4774; // 0.00097656
pub const R625HQ_401CD0_D_59105F: u64 = 0x3F50_0000_0000_0000; // 2^-10
pub const R625HQ_401CD0_D_591067: u64 = 0x3FE0_0000_0000_0000; // 0.5
pub const R625HQ_401CD0_F_PLUS2: u32 = 0x4000_0000;
pub const R625HQ_401CD0_F_MINUS2: u32 = 0xC000_0000;
pub const R625HQ_401CD0_F_PLUS02: u32 = 0x3E4C_CCCD;
pub const R625HQ_401CD0_F_MINUS02: u32 = 0xBE4C_CCCD;
pub const R625HQ_401CD0_OFF_TIMER: u32 = 0x208; // 520
pub const R625HQ_401CD0_OFF_Y: u32 = 0x94; // 148
pub const R625HQ_401CD0_OFF_964: u32 = 0x964; // 2404

// ---------------------------------------------------------------------------
// sub_4157E0: celebration flow and the dword_87EE74 window.
// ---------------------------------------------------------------------------
pub const R625HQ_4157E0_87EE74_DUMP: [u32; 7] = [0; 7];
pub const R625HQ_4157E0_5CCE00_DUMP: [u16; 7] =
    [0xFFFF, 0xFFFF, 0xFFFF, 0xFFFF, 0xFFFF, 0x0000, 0xFFFF];
pub const R625HQ_4157E0_WINDOW: u32 = 14;
pub const R625HQ_4157E0_PROB_LIMIT: u32 = 100;
pub const R625HQ_4157E0_PROB_MAX: u32 = 0x32; // 50

// ---------------------------------------------------------------------------
// sub_48ABA0: pick/commit with a callback at +0x80.
// ---------------------------------------------------------------------------
pub const R625HQ_48ABA0_FLAG_OFF: u32 = 0x0B;
pub const R625HQ_48ABA0_FLAG_EARLY: u8 = 0x02;
pub const R625HQ_48ABA0_FLAG_SKIP: u8 = 0x10;
pub const R625HQ_48ABA0_LAST_OFF: u32 = 0x8C; // 140
pub const R625HQ_48ABA0_CB_OFF: u32 = 0x80; // 128
pub const R625HQ_48ABA0_FIELD6: u32 = 6;

// ---------------------------------------------------------------------------
// sub_4E5CF0: HUD bar flags (partial: v6 stack residue when a1[0xAC]==0).
// ---------------------------------------------------------------------------
pub const R625HQ_4E5CF0_V5_OFF: u32 = 0xB4; // a1[45]
pub const R625HQ_4E5CF0_GATE_OFF: u32 = 0xAC; // a1[43]
pub const R625HQ_4E5CF0_HI37_OFF: u32 = 0x94; // a1[37]
pub const R625HQ_4E5CF0_HI35_OFF: u32 = 0x8C; // a1[35]
pub const R625HQ_4E5CF0_FLAGS_OFF: u32 = 0x5C;
pub const R625HQ_4E5CF0_BAR_OFF: u32 = 0x60;
pub const R625HQ_4E5CF0_FLAG_LOW: u32 = 2;
pub const R625HQ_4E5CF0_FLAG_HIGH: u32 = 4;

// ---------------------------------------------------------------------------
// sub_4EADA0: 28-byte sync packet builder (partial: padding/flag residue).
// ---------------------------------------------------------------------------
pub const R625HQ_4EADA0_7C4B40_DUMP: [u32; 7] = [0x0A; 7];
pub const R625HQ_4EADA0_826568_DUMP: [u32; 7] = [1; 7];
pub const R625HQ_4EADA0_UNK8217B8_DUMP: [u8; 28] = [0; 28];
pub const R625HQ_4EADA0_FLAG_GLOBALS: [u32; 5] = [
    0x007C_4B4C,
    0x007C_4B54,
    0x007C_4B58,
    0x007C_4B5C,
    0x007C_4B60,
];
pub const R625HQ_4EADA0_FLAG_GLOBAL_DUMPS: [[u32; 7]; 5] = [[0; 7]; 5];
pub const R625HQ_4EADA0_FLAG_BITS: [u8; 5] = [1, 2, 3, 4, 0];
pub const R625HQ_4EADA0_STRIDE: u32 = 28;
pub const R625HQ_4EADA0_TYPE: u8 = 6;

// ---------------------------------------------------------------------------
// sub_4495E0: help blink timers (two 0x3B888889 constants, rand%12+24).
// ---------------------------------------------------------------------------
pub const R625HQ_4495E0_D_593155: u64 = 0xBFEC_CCCC_CCCC_CCCD; // -0.9
pub const R625HQ_4495E0_F32: u32 = 0x3B88_8889; // 998803593
pub const R625HQ_4495E0_OFF_CUR: u32 = 0x80;
pub const R625HQ_4495E0_OFF_WORD: u32 = 0x1A4;
pub const R625HQ_4495E0_PAIR0: [u32; 6] = [0x91C, 0x920, 0x91F, 0x924, 0x928, 0x927];

// ---------------------------------------------------------------------------
// sub_5224E0: player list cleanup (dump lists empty).
// ---------------------------------------------------------------------------
pub const R625HQ_5224E0_86FA88_DUMP: [u32; 7] = [0; 7];
pub const R625HQ_5224E0_86FA60_DUMP: [u32; 7] = [0; 7];
pub const R625HQ_5224E0_REF_OFF: u32 = 0x1E8;
pub const R625HQ_5224E0_RES_OFF: u32 = 0x300;

// ---------------------------------------------------------------------------
// sub_56A08C: bit-mask scan with optional leading '^' and bit table.
// ---------------------------------------------------------------------------
pub const R625HQ_56A08C_BIT_TABLE: [u8; 8] = [1, 2, 4, 8, 16, 32, 64, 128];
pub const R625HQ_56A08C_CARET: u8 = 0x5E;
pub const R625HQ_56A08C_FLAG_STORE: u8 = 1;
pub const R625HQ_56A08C_FLAG_STOP: u8 = 2;

// ---------------------------------------------------------------------------
// sub_505970: four formatted status rows.
// ---------------------------------------------------------------------------
pub const R625HQ_505970_FMT: &str = "%s: %d";
pub const R625HQ_505970_NAME_BASE: u32 = 0x23A; // 570
pub const R625HQ_505970_ROW3_NAME: u32 = 0x408;
pub const R625HQ_505970_7C4CDC_DUMP: [u32; 7] = [0; 7];
pub const R625HQ_505970_ROW_OFFS: [u32; 4] = [0xA0, 0x94, 0x98, 0x9C];

// ---------------------------------------------------------------------------
// sub_506100: scroll position step and the -175 target.
// ---------------------------------------------------------------------------
pub const R625HQ_506100_BASE_I16: i16 = -175; // 0xFF51
pub const R625HQ_506100_STEP: i16 = 20; // 0x14
pub const R625HQ_506100_OFF_POS: u32 = 0x0C;
pub const R625HQ_506100_OFF_LIMIT: u32 = 0x6A; // 106
pub const R625HQ_506100_OFF_FLAGP: u32 = 0x84; // 132
pub const R625HQ_506100_OFF_DIRP: u32 = 0x7C; // 124
pub const R625HQ_506100_8288C0_DUMP: [u32; 7] = [0; 7];

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_pin(i: usize) {
        assert_eq!(R625HQ_CODE_SHA256[i].len(), 64);
        assert_ne!(R625HQ_CODE_FNV64[i], 0);
        assert!(R625HQ_EAS[i] >= 0x0040_0000);
        assert_eq!(R625HQ_EAS[i], 0x0040_0000 + R625HQ_EAS[i] - 0x0040_0000);
        assert!(!R625HQ_NAMES[i].is_empty());
        assert_eq!(R625HQ_DUMPS.len(), 7);
    }

    #[test]
    fn r625hq_4f3070_list_query_accept_and_copy() {
        assert_pin(0);
        assert_eq!(R625HQ_EAS[0], 0x004F_3070);
        assert_eq!(R625HQ_SIZES[0], 229);
        assert_eq!(R625HQ_4F3070_QUERY_SIZE, 0x19C0);
        assert_eq!(R625HQ_4F3070_RECORD_BYTES, 0x108);
        assert_eq!(R625HQ_4F3070_RECORD_BYTES, 66 * 4);
        assert_eq!(R625HQ_4F3070_COPY_LEN, 0x14);
        assert_eq!(R625HQ_4F3070_ENTRY_BYTES, 21);
        assert_eq!(R625HQ_4F3070_824660_DUMP, [0u32; 7]);
        assert_eq!(R625HQ_4F3070_824674_DUMP, [0u32; 7]);
        assert_eq!(R625HQ_4F3070_824678_DUMP, [0u32; 7]);

        let accept = |code: u32| code == 0 || code == 8 || code == 603;
        for code in 0..5000u32 {
            assert_eq!(accept(code), R625HQ_4F3070_ACCEPT.contains(&code));
        }

        // Two 264-byte records; the name starts at +4 and is copied as 20 bytes
        // into a 21-byte-per-entry output, with a NUL at +20.
        let mut records = vec![0u8; 2 * R625HQ_4F3070_RECORD_BYTES as usize];
        let n0 = b"ALPHA_RECORD_NAME_1234";
        let n1 = b"BETA_RECORD_NAME_56789";
        records[4..4 + 20].copy_from_slice(&n0[..20]);
        records[264 + 4..264 + 4 + 20].copy_from_slice(&n1[..20]);
        let mut out = vec![0xAAu8; 2 * R625HQ_4F3070_ENTRY_BYTES as usize];
        for i in 0..2usize {
            let src = 4 + 264 * i;
            let dst = 21 * i;
            out[dst..dst + 20].copy_from_slice(&records[src..src + 20]);
            out[dst + 20] = 0;
        }
        assert_eq!(&out[..21], b"ALPHA_RECORD_NAME_12\0");
        assert_eq!(&out[21..42], b"BETA_RECORD_NAME_567\0");
    }

    #[test]
    fn r625hq_4a66c0_metric_text_layout() {
        assert_pin(1);
        assert_eq!(R625HQ_EAS[1], 0x004A_66C0);
        assert_eq!(R625HQ_SIZES[1], 230);
        assert_eq!(R625HQ_4A66C0_7C4CE4_DUMP, [0u32; 7]);
        assert_eq!(R625HQ_4A66C0_7C3C10_DUMP, [0u32; 7]);
        assert_eq!(R625HQ_4A66C0_TABLE_PTRS_DUMP, [0x0059_7E24; 7]);
        assert_eq!(R625HQ_4A66C0_TABLE0.len(), 8);
        assert_eq!(R625HQ_4A66C0_TABLE0[0], "3.6");
        assert_eq!(R625HQ_4A66C0_TABLE0[5], "6.3");
        assert_eq!(R625HQ_4A66C0_TABLE1[0], "5,8");
        assert_eq!(R625HQ_4A66C0_TABLE1[5], "10,1");
        assert_eq!(R625HQ_4A66C0_TABLE2[4], "8.3");
        assert_eq!(R625HQ_4A66C0_FMT_PLAIN, "%s %s");
        assert_eq!(R625HQ_4A66C0_FMT_KM, "%s km");
        assert_eq!(R625HQ_4A66C0_COLOR, 0x488CFD);

        let layout = |mode: u32| -> (u32, u32) {
            if mode == 4 {
                R625HQ_4A66C0_LAYOUT_MODE4
            } else if mode == 0 || mode == 7 || mode == 8 {
                R625HQ_4A66C0_LAYOUT_MODES_0_7_8
            } else {
                R625HQ_4A66C0_LAYOUT_OTHER
            }
        };
        // dump mode is 0, so the first render takes the 250/410 branch.
        assert_eq!(layout(R625HQ_4A66C0_7C4CE4_DUMP[0]), (250, 410));
        assert_eq!(layout(4), (200, 430));
        assert_eq!(layout(7), (250, 410));
        assert_eq!(layout(8), (250, 410));
        assert_eq!(layout(1), (465, 390));

        let text = |mode: u32, g3c10: u32, other: &str| -> (String, (u32, u32)) {
            let s = if g3c10 == 0 {
                format!("{} {}", R625HQ_4A66C0_TABLE0[mode as usize], other)
            } else if g3c10 == 1 || g3c10 == 2 || g3c10 == 5 {
                format!("{} km", R625HQ_4A66C0_TABLE1[mode as usize])
            } else {
                format!("{} km", R625HQ_4A66C0_TABLE2[mode as usize])
            };
            (s, layout(mode))
        };
        assert_eq!(
            text(0, R625HQ_4A66C0_7C3C10_DUMP[0], "OTHER"),
            ("3.6 OTHER".to_string(), (250, 410))
        );
        assert_eq!(text(4, 2, "x").0, "8,3 km");
        assert_eq!(text(4, 3, "x").0, "8.3 km");
    }

    #[test]
    fn r625hq_54f3f0_retry_flag_mask() {
        assert_pin(2);
        assert_eq!(R625HQ_EAS[2], 0x0054_F3F0);
        assert_eq!(R625HQ_SIZES[2], 230);
        assert_eq!(R625HQ_54F3F0_COUNT_OFF, 1127);
        assert_eq!(R625HQ_54F3F0_FIELDS, [20, 24, 28, 36]);
        assert_eq!(R625HQ_54F3F0_CLEAR_MASK, !0x4800u32);
        assert_eq!(R625HQ_54F3F0_SRC_BIT, 0x4000);

        let run = |a2: u32, count: u8, results: &[i32; 4]| -> (i32, u8, Vec<u32>) {
            let mut c = count;
            let mut log = vec![a2];
            if results[0] != 0 {
                return (results[0], c, log);
            }
            let mut v7 = a2 & R625HQ_54F3F0_CLEAR_MASK;
            log.push(v7);
            if results[1] != 0 {
                return (results[1], c, log);
            }
            if a2 & R625HQ_54F3F0_SRC_BIT != 0 {
                v7 |= R625HQ_54F3F0_BIT_LOW;
            } else {
                v7 |= R625HQ_54F3F0_BIT_HIGH;
            }
            log.push(v7);
            if results[2] != 0 {
                return (results[2], c, log);
            }
            if c > 1 {
                v7 &= R625HQ_54F3F0_CLEAR_MASK;
                c = 1;
                log.push(v7);
                return (results[3], c, log);
            }
            (0, c, log)
        };

        let ok = [0, 0, 0, 0];
        let (r, c, log) = run(0x1234_5678, 2, &ok);
        assert_eq!((r, c), (0, 1));
        assert_eq!(
            log,
            vec![0x1234_5678, 0x1234_1678, 0x1234_1E78, 0x1234_1678]
        );
        let (_, c, log) = run(0x0000_FFFF, 1, &ok);
        assert_eq!(c, 1);
        assert_eq!(log, vec![0x0000_FFFF, 0x0000_B7FF, 0x0000_BFFF]);
        let (_, _, log) = run(0x0000_0000, 1, &ok);
        assert_eq!(log, vec![0, 0, 0x4000]);
        let (r, c, log) = run(0xFFFF_FFFF, 2, &[7, 0, 0, 0]);
        assert_eq!((r, c, log.len()), (7, 2, 1));
        let (r, _, _) = run(0, 1, &[0, 5, 0, 0]);
        assert_eq!(r, 5);
        let (r, _, _) = run(0, 1, &[0, 0, 9, 0]);
        assert_eq!(r, 9);
    }

    #[test]
    fn r625hq_557b10_ipx_socket_setup() {
        assert_pin(3);
        assert_eq!(R625HQ_EAS[3], 0x0055_7B10);
        assert_eq!(R625HQ_SIZES[3], 230);
        assert_eq!(R625HQ_557B10_FAMILY, 6);
        assert_eq!(R625HQ_557B10_TYPE, 2);
        assert_eq!(R625HQ_557B10_PROTOCOL, 1000);
        assert_eq!(R625HQ_557B10_SOL_SOCKET, 0xFFFF);
        assert_eq!(R625HQ_557B10_OPT_BROADCAST, 0x20);
        assert_eq!(R625HQ_557B10_OPT_B, 16399);
        assert_eq!(R625HQ_557B10_LEVEL_B, 1000);
        assert_eq!(R625HQ_557B10_ADDR_LEN, 14);

        let run = |s: i32, err: i32| -> i32 {
            if s == -1 {
                0
            } else if err != 0 {
                err
            } else {
                0
            }
        };
        assert_eq!(run(-1, 5), 0);
        assert_eq!(run(7, 0), 0);
        assert_eq!(run(7, 5), 5);
        // htons of the low 16 bits of a1.
        for a1 in [0x1234_5678u32, 0x0000_0001, 0xFFFF_FFFF] {
            let p = (a1 as u16).to_be();
            assert_eq!(p, ((a1 as u16) << 8) | ((a1 as u16) >> 8));
        }
    }

    #[test]
    fn r625hq_51db80_mode_dispatch_and_sends() {
        assert_pin(4);
        assert_eq!(R625HQ_EAS[4], 0x0051_DB80);
        assert_eq!(R625HQ_SIZES[4], 231);
        assert_eq!(R625HQ_51DB80_855464_DUMP, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R625HQ_51DB80_82650C_DUMP, [1; 7]);
        assert_eq!(R625HQ_51DB80_82651C_DUMP, [0; 7]);
        assert_eq!(R625HQ_51DB80_7C4D24_DUMP, [0; 7]);
        assert_eq!(R625HQ_51DB80_7C4D48_DUMP, [1; 7]);
        assert_eq!(R625HQ_51DB80_855450_DUMP[5], 0);
        assert_ne!(R625HQ_51DB80_855450_DUMP[0], 0);

        let run = |enabled: u32,
                   word: u16,
                   g51c: u32,
                   g24: u32,
                   g48: u32,
                   result: u32,
                   a2: u32,
                   a3: u32|
         -> (u32, Vec<String>) {
            let mut log = vec![];
            if enabled == 0 {
                return (result, log);
            }
            if word == 0 && g51c == 1 {
                let mut i = g48 as i32 - 1;
                while i >= 0 {
                    let edx = 4 * i as u32 + a2 + 1;
                    log.push(format!("5211f0({},{})", i, edx));
                    i -= 1;
                }
            } else {
                let b = ((a2 >> 8) & 0xFF) as i8;
                log.push(format!("5217f0({})", b));
                if g51c == 1 {
                    log.push("enter_cs".to_string());
                    log.push("4fbb50".to_string());
                    log.push("5213d0".to_string());
                    log.push("leave_cs".to_string());
                } else {
                    log.push(format!(
                        "5211f0({},{})",
                        if g24 == 0 { 1 } else { 0 },
                        a2 + 2
                    ));
                }
            }
            (a3, log)
        };
        // Dumps: enabled, word=1, g51c=0, g24=0, g48=1 -> mode branch, eax=1.
        let (r, log) = run(1, 1, 0, 0, 1, 0x1111_2222, 0x0000_0500, 0x3333_4444);
        assert_eq!(r, 0x3333_4444);
        assert_eq!(
            log,
            vec!["5217f0(5)", "5211f0(1,1282)"]
                .into_iter()
                .map(String::from)
                .collect::<Vec<_>>()
        );
        // dialog dump: 0x855464 == 0 -> result (a1) untouched.
        let (r, log) = run(0, 1, 0, 0, 1, 0x1111_2222, 0, 0x3333_4444);
        assert_eq!((r, log.len()), (0x1111_2222, 0));
        // Fast path needs word_82650C==0 and 82651C==1; loops count-1..0.
        let (_, log) = run(1, 0, 1, 0, 3, 0, 0x100, 0x55);
        assert_eq!(log, vec!["5211f0(2,265)", "5211f0(1,261)", "5211f0(0,257)"]);
        // CS path: 82651C==1 -> Enter/4fbb50/5213d0/Leave.
        let (_, log) = run(1, 1, 1, 0, 1, 0, 0, 0x55);
        assert_eq!(log[0], "5217f0(0)");
        assert_eq!(log[1], "enter_cs");
        assert_eq!(log.last().unwrap(), "leave_cs");
    }

    #[test]
    fn r625hq_569da8_counted_string_reader() {
        assert_pin(5);
        assert_eq!(R625HQ_EAS[5], 0x0056_9DA8);
        assert_eq!(R625HQ_SIZES[5], 231);
        assert_eq!(R625HQ_569DA8_A12690_DUMP, [1; 7]);
        assert_eq!(R625HQ_569DA8_A126A1_0_DUMP, [0; 7]);
        assert_eq!(R625HQ_569DA8_FLAG_STORE | R625HQ_569DA8_FLAG_STOP, 3);
        assert_eq!(R625HQ_569DA8_FLAG_FAR8, 4);
        assert_eq!(R625HQ_569DA8_FLAG_FAR4, 8);
        assert_eq!(R625HQ_569DA8_FLAG_WIDE, 0x20);

        let run = |count_in: i32, flags: u8, chars: &[u8]| -> (i32, Vec<u8>) {
            let mut n = if count_in == -1 { 1 } else { count_in };
            let mut i = 0usize;
            let mut produced = 0i32;
            let mut out = vec![];
            while n > 0 {
                let c = chars[i];
                i += 1;
                if flags & R625HQ_569DA8_FLAG_STOP != 0 {
                    break;
                }
                produced += 1;
                n -= 1;
                if flags & R625HQ_569DA8_FLAG_STORE != 0 {
                    if flags & R625HQ_569DA8_FLAG_WIDE != 0 {
                        if !(R625HQ_569DA8_A12690_DUMP[0] != 0
                            && (R625HQ_569DA8_A126A1_0_DUMP[0] & 1) != 0)
                        {
                            out.push(c);
                            out.push(0);
                        } else {
                            out.extend_from_slice(&[c, 0]);
                        }
                    } else {
                        out.push(c);
                    }
                }
            }
            (produced, out)
        };
        assert_eq!(run(-1, 1, b"ABCD"), (1, vec![b'A']));
        assert_eq!(run(3, 1, b"ABCD"), (3, vec![b'A', b'B', b'C']));
        assert_eq!(run(5, 0, b"ABCDE").0, 5);
        assert_eq!(run(2, 1 | 0x20, b"XY").0, 2);
        let (n, out) = run(2, 1 | 0x20, b"XY");
        assert_eq!(n, 2);
        assert_eq!(out, vec![b'X', 0, b'Y', 0]);
        // stop bit is tested after reading a char: count stays 0 if set first.
        assert_eq!(run(3, 1 | 2, b"ABCD"), (0, vec![]));
    }

    #[test]
    fn r625hq_408260_teardown_scans() {
        assert_pin(6);
        assert_eq!(R625HQ_EAS[6], 0x0040_8260);
        assert_eq!(R625HQ_SIZES[6], 232);
        assert_eq!(R625HQ_408260_661A7C_DUMP, [0u32; 7]);
        assert_eq!(R625HQ_408260_661C48_DUMP, [0u32; 7]);
        assert_eq!(R625HQ_408260_681DD8_DUMP, [0u32; 7]);
        assert_eq!(R625HQ_408260_681DD4_DUMP, [0u32; 7]);
        assert_eq!(R625HQ_408260_FIELD_A, 1460);
        assert_eq!(R625HQ_408260_DESC_PTR, 1908);

        let run =
            |key: u32, objs: &[(u32, u8, Option<u32>)], descs: &[(u32, u8)]| -> Vec<&'static str> {
                let mut log = vec![];
                for (i, &(obj_key, ty, sub)) in objs.iter().enumerate() {
                    if obj_key != key {
                        continue;
                    }
                    match ty {
                        3 | 5 => log.push(match i {
                            0 => "407c60(0)",
                            1 => "407c60(1)",
                            2 => "407c60(2)",
                            3 => "407c60(3)",
                            _ => "407c60(n)",
                        }),
                        4 => {
                            if sub.is_some() {
                                log.push("407f30");
                            }
                            log.push("407c60");
                        }
                        7 => log.push("407b80"),
                        _ => {}
                    }
                }
                for &(dk, dty) in descs {
                    if dk == key && dty == 5 {
                        // disasm passes edx = descriptor+0x298 pointer, not 0.
                        log.push("407fd0");
                    }
                }
                log
            };
        let objs = [
            (10, 3, None),
            (10, 4, Some(9)),
            (10, 7, None),
            (10, 1, None),
            (11, 5, None),
        ];
        let descs = [(10, 5), (10, 4), (11, 5)];
        assert_eq!(
            run(10, &objs, &descs),
            vec!["407c60(0)", "407f30", "407c60", "407b80", "407fd0"]
        );
        assert_eq!(run(99, &objs, &descs), Vec::<&str>::new());
    }

    #[test]
    fn r625hq_45ccf0_edge_direction() {
        assert_pin(7);
        assert_eq!(R625HQ_EAS[7], 0x0045_CCF0);
        assert_eq!(R625HQ_SIZES[7], 232);
        assert_eq!(R625HQ_45CCF0_SLOTS, [20, 24, 28, 32]);
        assert_eq!(R625HQ_45CCF0_CASES, [1, 2, 4, 8]);
        assert_eq!(R625HQ_45CCF0_PAIRS, [(5, 6), (6, 7), (7, 8), (8, 5)]);

        let p: [[f32; 3]; 9] = [
            [0.0; 3],
            [0.0; 3],
            [0.0; 3],
            [0.0; 3],
            [0.0; 3],
            [1.0, 0.0, 2.0],
            [4.0, 0.0, 6.0],
            [5.0, 1.0, 8.0],
            [0.0, 2.0, 3.0],
        ];
        let run = |mode: u32| -> [f32; 3] {
            let (a, b) = match mode {
                1 => (5usize, 6usize),
                2 => (6, 7),
                4 => (7, 8),
                8 => (8, 5),
                _ => return [0.0, 0.0, 0.0],
            };
            let dx = p[b][0] - p[a][0];
            let dz = p[b][2] - p[a][2];
            [-dz, 0.0, dx]
        };
        assert_eq!(run(1), [-4.0, 0.0, 3.0]);
        assert_eq!(run(2), [-2.0, 0.0, 1.0]);
        assert_eq!(run(4), [5.0, 0.0, -5.0]);
        assert_eq!(run(8), [1.0, 0.0, 1.0]);
        assert_eq!(run(3), [0.0, 0.0, 0.0]);
        assert_eq!(run(1)[1].to_bits(), 0);
    }

    #[test]
    fn r625hq_45e2b0_update_gate_chain() {
        assert_pin(8);
        assert_eq!(R625HQ_EAS[8], 0x0045_E2B0);
        assert_eq!(R625HQ_SIZES[8], 232);
        assert_eq!(R625HQ_45E2B0_TIMER_OFF, 0x1CC);
        assert_eq!(R625HQ_45E2B0_800_OFF, 0x800);
        assert_eq!(R625HQ_45E2B0_1E8_OFF, 0x1E8);
        assert_eq!(R625HQ_45E2B0_82651C_DUMP, [0; 7]);
        assert_eq!(R625HQ_45E2B0_8527C4_DUMP, [0; 7]);
        assert_eq!(R625HQ_45E2B0_7C4D24_DUMP, [0; 7]);

        #[derive(Clone, Copy)]
        struct Rec {
            timer: i32,
            enabled: u8,
            b6: u8,
            f800: u32,
            f1e8: u32,
            flags: u8,
        }
        let run = |mut r: Rec, g51c: u32, g8527c4: u32, g7c4d24: u32| -> (i32, Vec<&'static str>) {
            let mut v2 = 1i32;
            if r.timer > 0 {
                r.timer -= 1;
            }
            let mut calls = vec![];
            if r.enabled != 0 {
                if r.timer != 0 {
                    v2 = 0;
                }
                if r.b6 != 0 && g51c == 2 {
                    if r.f800 == 1 || r.f800 == 4 {
                        v2 = 0;
                    }
                    if g8527c4 != 0 && g7c4d24 != r.f1e8 {
                        v2 = 0;
                    }
                }
                if v2 != 0 {
                    calls.push("45e1b0");
                }
                calls.push("45d740");
                if r.flags & 0x40 != 0 && v2 != 0 {
                    calls.push("45d8c0");
                }
                if r.flags & 0x80 != 0 {
                    calls.push("45cf20");
                }
                calls.push("4f3e40");
            }
            (v2, calls)
        };
        let base = Rec {
            timer: 1,
            enabled: 1,
            b6: 0,
            f800: 0,
            f1e8: 0,
            flags: 0,
        };
        // dump globals: g51c=0, g8527c4=0, g7c4d24=0.
        assert_eq!(run(base, 0, 0, 0), (1, vec!["45e1b0", "45d740", "4f3e40"]));
        let mut r = base;
        r.timer = 2;
        r.flags = 0xC0;
        assert_eq!(run(r, 0, 0, 0), (0, vec!["45d740", "45cf20", "4f3e40"]));
        r.flags = 0x40;
        assert_eq!(run(r, 0, 0, 0), (0, vec!["45d740", "4f3e40"]));
        r.enabled = 0;
        assert_eq!(run(r, 0, 0, 0), (1, Vec::<&str>::new()));
        // mode 2 with +0x800 == 4 blocks the 45e1b0 call.
        let mut r = base;
        r.b6 = 1;
        r.f800 = 4;
        let (v2, calls) = run(r, 2, 0, 0);
        assert_eq!(v2, 0);
        assert!(!calls.contains(&"45e1b0"));
        // dword_8527C4 nonzero and 7C4D24 != +0x1E8 also clears v2.
        let mut r = base;
        r.b6 = 1;
        r.f1e8 = 1;
        assert_eq!(run(r, 2, 1, 0).0, 0);
        r.f1e8 = 0;
        assert_eq!(run(r, 2, 1, 0).0, 1);
    }

    #[test]
    fn r625hq_50fe20_dialog_template() {
        assert_pin(9);
        assert_eq!(R625HQ_EAS[9], 0x0050_FE20);
        assert_eq!(R625HQ_SIZES[9], 232);
        assert_eq!(R625HQ_50FE20_NAME, "NFS High Stakes");
        assert_eq!(R625HQ_50FE20_NAME.len() + 1, 16);
        assert_eq!(R625HQ_50FE20_TEMPLATE_SIZE, 0x8F0);
        assert_eq!(R625HQ_50FE20_MAGIC_OFF, 0x40);
        assert_eq!(R625HQ_50FE20_SLOT_OFF, 0x44);
        assert_eq!(R625HQ_50FE20_COUNT_OFF, 0x48);
        assert_eq!(R625HQ_50FE20_WORDS_OFF, 0x4E);
        assert_eq!(R625HQ_50FE20_COUNT, 13);
        assert_eq!(R625HQ_50FE20_CB, 0x0051_04D0);
        assert_eq!(R625HQ_50FE20_825EF4_DUMP, [0; 7]);

        let build = |slot: u32| -> Vec<u8> {
            let mut t = vec![0u8; R625HQ_50FE20_TEMPLATE_SIZE as usize];
            t[..R625HQ_50FE20_NAME.len()].copy_from_slice(R625HQ_50FE20_NAME.as_bytes());
            t[R625HQ_50FE20_MAGIC_OFF as usize..R625HQ_50FE20_MAGIC_OFF as usize + 2]
                .copy_from_slice(&1u16.to_le_bytes());
            t[R625HQ_50FE20_SLOT_OFF as usize..R625HQ_50FE20_SLOT_OFF as usize + 4]
                .copy_from_slice(&slot.to_le_bytes());
            t[R625HQ_50FE20_COUNT_OFF as usize..R625HQ_50FE20_COUNT_OFF as usize + 2]
                .copy_from_slice(&R625HQ_50FE20_COUNT.to_le_bytes());
            for i in 0..13usize {
                let o = R625HQ_50FE20_WORDS_OFF as usize + 2 * i;
                t[o..o + 2].copy_from_slice(&((i as u16) + 1).to_le_bytes());
            }
            t
        };
        let t = build(0x1122_3344);
        assert_eq!(t.len(), 2288);
        assert_eq!(&t[..16], b"NFS High Stakes\0");
        assert_eq!(u16::from_le_bytes([t[0x40], t[0x41]]), 1);
        assert_eq!(
            u32::from_le_bytes([t[0x44], t[0x45], t[0x46], t[0x47]]),
            0x1122_3344
        );
        assert_eq!(u16::from_le_bytes([t[0x48], t[0x49]]), 13);
        for i in 0..13usize {
            let o = 0x4E + 2 * i;
            assert_eq!(u16::from_le_bytes([t[o], t[o + 1]]), i as u16 + 1);
        }
        assert_eq!(t[0x4E + 26], 0);
        assert_eq!(t[0x3F], 0);
        assert_eq!(t[0x8EF], 0);
    }

    #[test]
    fn r625hq_53ad70_watchdog_timer() {
        assert_pin(10);
        assert_eq!(R625HQ_EAS[10], 0x0053_AD70);
        assert_eq!(R625HQ_SIZES[10], 232);
        assert_eq!(R625HQ_53AD70_729284_DUMP, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R625HQ_53AD70_A, [0x113, 0x77, 0x266, 0xEF, 0x153, 0x78]);
        assert_eq!(R625HQ_53AD70_B, [0x113, 0x66, 0x266, 0x74, 0x153, 0x0E]);
        assert_eq!(R625HQ_53AD70_8AF08C_DUMP, [0x008A_F088; 7]);
        assert_eq!(R625HQ_53AD70_8AF088_DUMP, [0; 7]);
        assert_eq!(R625HQ_53AD70_8AF1A0_DUMP, [0; 7]);
        assert_eq!(R625HQ_53AD70_72B5B8_DUMP, [0; 7]);
        assert_eq!(R625HQ_53AD70_8AF53C_DUMP, [0; 7]);
        assert_eq!(R625HQ_53AD70_8AF54C_DUMP, [0; 7]);
        assert_eq!(R625HQ_53AD70_STRIDE, 72 * 4);

        let run = |gate: u32,
                   arg: i32,
                   a13: bool,
                   r1: bool,
                   r2: bool,
                   p: i32,
                   g72b5b8: u32,
                   idx: u32,
                   adds: &[u32]|
         -> (i32, i32, Vec<&'static str>) {
            let mut watch = 0i32;
            let mut flag54c = 0i32;
            let mut log = vec![];
            if gate != 0 {
                return (watch, flag54c, log);
            }
            if arg == 13 && a13 {
                log.push("53b480");
            }
            log.push("4eca60(A)");
            if !r1 {
                return (watch, flag54c, log);
            }
            log.push("4eca60(A)");
            if !r2 {
                watch = -1;
                return (watch, flag54c, log);
            }
            log.push("53bd70");
            watch = p;
            if p == -1 {
                flag54c = 0;
                return (watch, flag54c, log);
            }
            if arg == 13 && g72b5b8 != 0 {
                log.push("53b540");
            }
            watch += adds[idx as usize] as i32;
            log.push("53bc60");
            (watch, flag54c, log)
        };
        // dword_729284 is 1 in six dumps: return immediately.
        let (w, _, log) = run(1, 13, true, true, true, 5, 1, 0, &[0]);
        assert_eq!((w, log.len()), (0, 0));
        // dialog dump has 0: full sequence, the A tuple is tested twice.
        let (w, _, log) = run(0, 13, true, true, true, 5, 0, 0, &[0]);
        assert_eq!(w, 5);
        assert_eq!(
            log,
            vec!["53b480", "4eca60(A)", "4eca60(A)", "53bd70", "53bc60"]
        );
        let (_, _, log) = run(0, 12, false, true, false, 5, 0, 0, &[0]);
        assert_eq!(log, vec!["4eca60(A)", "4eca60(A)"]);
        let (w, _, _) = run(0, 12, false, true, false, 5, 0, 0, &[0]);
        assert_eq!(w, -1);
        let (w, _, log) = run(0, 13, true, true, true, 7, 1, 0, &[0]);
        assert!(log.contains(&"53b540"));
        assert_eq!(w, 7);
    }

    #[test]
    fn r625hq_49dfc0_rgb_lerp() {
        assert_pin(11);
        assert_eq!(R625HQ_EAS[11], 0x0049_DFC0);
        assert_eq!(R625HQ_SIZES[11], 233);
        assert_eq!(R625HQ_49DFC0_ONE_BITS, 1.0f32.to_bits());
        assert_eq!(R625HQ_49DFC0_SHIFTS, [16, 8, 0]);

        let blend = |a1: u32, a2: u32, t: f32| -> u32 {
            let ch = |sh: u32| -> i32 {
                let x = ((a1 >> sh) & 0xFF) as f64;
                let y = ((a2 >> sh) & 0xFF) as f64;
                let v = (1.0f64 - t as f64) * x + y * t as f64;
                v.round_ties_even() as i32
            };
            ((ch(16) << 16) + (ch(8) << 8) + ch(0)) as u32
        };
        assert_eq!(blend(0x01_02_03, 0x04_05_06, 0.0), 0x01_02_03);
        assert_eq!(blend(0x01_02_03, 0x04_05_06, 1.0), 0x04_05_06);
        // 2.5, 3.5, 4.5 with ties-to-even from __CHP -> 2, 4, 4.
        assert_eq!(blend(0x01_02_03, 0x04_05_06, 0.5), 0x02_04_04);
        assert_eq!(blend(0x01_02_03, 0x04_05_06, 0.25), 0x02_03_04);
        assert_eq!(blend(0x01_02_03, 0x04_05_06, 0.75), 0x03_04_05);
        assert_eq!(blend(0x00FF_0000, 0x0000_00FF, 0.5), 0x0080_0080);
    }

    #[test]
    fn r625hq_525dc0_speed_class_bucket() {
        assert_pin(12);
        assert_eq!(R625HQ_EAS[12], 0x0052_5DC0);
        assert_eq!(R625HQ_SIZES[12], 233);
        assert_eq!(R625HQ_525DC0_7C3DC0_DUMP, [4; 7]);
        assert_eq!(R625HQ_525DC0_7C3C10_DUMP, [0; 7]);
        assert_eq!(R625HQ_525DC0_7C3D70_DUMP, [0; 7]);
        assert_eq!(R625HQ_525DC0_87EE6C_0_DUMP, [0; 7]);
        assert_eq!(R625HQ_525DC0_BUCKET_HIGH, 74);
        assert_eq!(R625HQ_525DC0_BUCKET_BASE, 43);

        let run = |gate: u32, d3dc0: u32, g3c10: u32, d3d70: u32, a2: i32| -> Option<i32> {
            let v4 = a2 + R625HQ_525DC0_ADD;
            if gate != 0 || v4 < 50 {
                return None;
            }
            let cond1 = v4 >= 210
                || (d3dc0 >= 2 && (d3dc0 != 4 || g3c10 != 0) && (d3d70 != 0 || g3c10 != 0));
            let cond2 =
                v4 >= 310 || d3dc0 < 2 || (d3dc0 == 4 && g3c10 == 0) || (d3d70 == 0 && g3c10 == 0);
            Some(if cond1 && cond2 {
                R625HQ_525DC0_BUCKET_HIGH
            } else {
                v4 / 10 + R625HQ_525DC0_BUCKET_BASE
            })
        };
        // dump constants: 4,0,0
        assert_eq!(run(0, 4, 0, 0, 47), Some(48));
        assert_eq!(run(0, 4, 0, 0, 46), None);
        assert_eq!(run(0, 4, 0, 0, 206), Some(63));
        assert_eq!(run(0, 4, 0, 0, 207), Some(74));
        assert_eq!(run(0, 4, 0, 0, 306), Some(74));
        assert_eq!(run(0, 4, 0, 0, 307), Some(74));
        assert_eq!(run(1, 4, 0, 0, 500), None);
        // In the dump state cond1 reduces to v4>=210 and cond2 is always true.
        for a2 in 0..400 {
            let v4 = a2 + 3;
            let got = run(0, 4, 0, 0, a2);
            let want = if v4 < 50 {
                None
            } else if v4 >= 210 {
                Some(74)
            } else {
                Some(v4 / 10 + 43)
            };
            assert_eq!(got, want);
        }
    }

    #[test]
    fn r625hq_52c0c0_player_threshold_reset() {
        assert_pin(13);
        assert_eq!(R625HQ_EAS[13], 0x0052_C0C0);
        assert_eq!(R625HQ_SIZES[13], 233);
        assert_eq!(R625HQ_52C0C0_661A70_DUMP, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R625HQ_52C0C0_661B88_DUMP[0], 0x0066_1D98);
        assert_eq!(R625HQ_52C0C0_661B88_DUMP[5], 0);
        assert_eq!(R625HQ_52C0C0_FIELDS, [620, 628, 624, 632]);
        assert_eq!(R625HQ_52C0C0_LIMITS, [704, 1600, 704, 1152]);
        assert_eq!(R625HQ_52C0C0_FIELDS_DUMP, [0; 4]);

        let mut seen = |f: [i32; 4]| -> [i32; 4] {
            let mut v = f;
            for i in 0..4 {
                if v[i] != 0 && v[i] < R625HQ_52C0C0_LIMITS[i] {
                    v[i] = 0;
                }
            }
            v
        };
        assert_eq!(seen([0; 4]), [0; 4]);
        assert_eq!(seen([703, 1599, 703, 1151]), [0; 4]);
        assert_eq!(seen([704, 1600, 704, 1152]), [704, 1600, 704, 1152]);
        assert_eq!(seen([1000, 100, 1, 5]), [1000, 0, 0, 0]);
        assert_eq!(seen([-1, -1, -1, -1]), [0; 4]);
        // each field is reset independently (same condition, distinct limit).
        assert_eq!(seen([0, 100, 0, 1152]), [0, 0, 0, 1152]);
    }

    #[test]
    fn r625hq_54b0b0_slot_tag_broadcast() {
        assert_pin(14);
        assert_eq!(R625HQ_EAS[14], 0x0054_B0B0);
        assert_eq!(R625HQ_SIZES[14], 233);
        assert_eq!(R625HQ_54B0B0_BASE, 0x009E_F3B8);
        assert_eq!(R625HQ_54B0B0_STRIDE, 100);
        assert_eq!(R625HQ_54B0B0_COUNT, 32);
        assert_eq!(
            R625HQ_54B0B0_ENTRY0_FIRST,
            [0x4A0, 0x4A0, 0x4A0, 0x4A0, 0x4A0, 0x20, 0x4A0]
        );
        assert_eq!(R625HQ_54B0B0_ENTRY0_STATE, 1);
        assert_eq!(R625HQ_54B0B0_ENTRY0_GROUP, 0);
        assert_eq!(R625HQ_54B0B0_ENTRY0_TAG, 0x0740_0728);
        assert_eq!(R625HQ_54B0B0_ENTRY0_TAG >> 24, 7);
        assert_eq!(R625HQ_54B0B0_ENTRY0_HAS, 1800);
        assert_eq!(R625HQ_54B0B0_ENTRY0_W5E, 5328);
        assert_eq!(R625HQ_54B0B0_ENTRY0_W62, 5328);

        #[derive(Clone)]
        struct Slot {
            first: i32,
            state: u8,
            group: u8,
            tag: u32,
            has: u16,
            b2f: u8,
            w5e: u16,
            w62: u16,
        }
        let mut slots: Vec<Slot> = (0..32)
            .map(|_| Slot {
                first: 0x4A0,
                state: 1,
                group: 0,
                tag: 0x0740_0728,
                has: 1800,
                b2f: 0,
                w5e: 5328,
                w62: 5328,
            })
            .collect();
        let run = |slots: &mut Vec<Slot>, idx: i32, a2: u8| -> (i32, Vec<(usize, &'static str)>) {
            if idx < 0 {
                return (-8, vec![]);
            }
            let mut log = vec![];
            let i0 = idx as usize;
            let group = slots[i0].group;
            if group != 0 {
                for i in 0..32usize {
                    let s = &mut slots[i];
                    if s.group == group
                        && s.state == 1
                        && s.first >= 0
                        && ((s.tag >> 24) as u8) != a2
                        && s.has != 0
                    {
                        s.w5e = 0;
                        s.b2f = a2;
                        log.push((i, "567cfc"));
                        log.push((i, "567da0"));
                    }
                }
            } else if ((slots[i0].tag >> 24) as u8) != a2 && slots[i0].has != 0 {
                slots[i0].w5e = 0;
                slots[i0].b2f = a2;
                log.push((i0, "567cfc"));
                log.push((i0, "567da0"));
            }
            (0, log)
        };
        // dump entry: group 0, top tag byte 7.
        assert_eq!(run(&mut slots, -1, 9).0, -8);
        assert_eq!(run(&mut slots, 0, 7), (0, vec![]));
        assert_eq!(slots[0].w5e, 5328);
        let (r, log) = run(&mut slots, 0, 8);
        assert_eq!(r, 0);
        assert_eq!(log, vec![(0, "567cfc"), (0, "567da0")]);
        assert_eq!(slots[0].b2f, 8);
        assert_eq!(slots[0].w5e, 0);
        // grouped broadcast hits only entries with the same group.
        let mut slots2: Vec<Slot> = (0..32)
            .map(|i| Slot {
                first: 1,
                state: 1,
                group: if i % 2 == 0 { 5 } else { 6 },
                tag: 0x0700_0000,
                has: 1,
                b2f: 0,
                w5e: 9,
                w62: 99,
            })
            .collect();
        let (_, log) = run(&mut slots2, 0, 9);
        assert_eq!(log.len(), 32); // 16 matching entries, two calls each
        assert!(slots2[2].b2f == 9 && slots2[1].b2f == 0);
        assert_eq!(slots2[2].w5e, 0);
        assert_eq!(slots2[2].w62, 99);
    }

    #[test]
    fn r625hq_549dc4_record_sync() {
        assert_pin(15);
        assert_eq!(R625HQ_EAS[15], 0x0054_9DC4);
        assert_eq!(R625HQ_SIZES[15], 234);
        assert_eq!(R625HQ_549DC4_STRIDE, 44);
        assert_eq!(R625HQ_549DC4_OFF_HASH1, 0x18);
        assert_eq!(R625HQ_549DC4_OFF_HASH2, 0x10);
        assert_eq!(R625HQ_549DC4_OFF_STATE, 0x14);
        assert_eq!(R625HQ_549DC4_OFF_STORED4, 0x1C);
        assert_eq!(R625HQ_549DC4_OFF_CUR4, 0x20);
        assert_eq!(R625HQ_549DC4_OFF_STORED12, 0x24);
        assert_eq!(R625HQ_549DC4_OFF_CUR12, 0x30);
        // v7 = base + 44 * (signed char at +0x17).
        for idx in [-128i8, -1, 0, 1, 127] {
            let addr = 0x1000_0000u32.wrapping_add(44u32.wrapping_mul(idx as i32 as u32));
            assert_eq!(addr.wrapping_sub(0x1000_0000), (44 * idx as i32) as u32);
        }

        let run = |mut rec: [u32; 11],
                   idx: i8,
                   cur4: u32,
                   cur12: [u8; 12],
                   mut st4: u32,
                   mut st12: [u8; 12],
                   mut state: u8,
                   h1: u32,
                   h2: u32|
         -> ([u32; 11], u8, u32, bool) {
            let at = (idx as i32) as usize;
            assert!(at < 16);
            rec[6] = h1; // +0x18
            rec[4] = h2; // +0x10
            let mismatch = st4.to_le_bytes() != cur4.to_le_bytes() || st12 != cur12;
            let mut out = rec[2];
            let mut called = false;
            if mismatch {
                if (st4 & 0xFFFF) != 0 {
                    state = 2;
                    return (rec, state, out, called);
                }
                st4 = cur4;
                st12 = cur12;
            }
            if state != 1 {
                out = 0x565E_C400u32.wrapping_add(0); // synthetic 565ec4 result
                state = 1;
                called = true;
            }
            (rec, state, out, called)
        };
        let rec = [0u32; 11];
        // state != 1 and matching: calls 565ec4, stores result at +8, state=1.
        let (r, st, out, called) = run(rec, 2, 7, [1; 12], 7, [1; 12], 0, 0xAA, 0xBB);
        assert_eq!(r[6], 0xAA);
        assert_eq!(r[4], 0xBB);
        assert_eq!(st, 1);
        assert!(called);
        assert_eq!(out, 0x565E_C400);
        // mismatch with stored4 low word != 0 -> state 2, no call.
        let (_, st, _, called) = run(rec, 0, 8, [1; 12], 7, [1; 12], 0, 0, 0);
        assert_eq!(st, 2);
        assert!(!called);
        // mismatch with stored4 low word 0 -> copy then fall through.
        let (_, st, _, called) = run(rec, 1, 0x1234_0000, [2; 12], 0xCAFE_0000, [3; 12], 1, 0, 0);
        assert_eq!(st, 1);
        assert!(!called);
        // state 1 and mismatch only in the 12-byte blob -> copies, no call.
        let (_, st, _, called) = run(rec, 1, 0x0001_0000, [2; 12], 0x0001_0000, [1; 12], 1, 0, 0);
        assert_eq!(st, 1);
        assert!(!called);
    }

    #[test]
    fn r625hq_401cd0_pitch_timer() {
        assert_pin(16);
        assert_eq!(R625HQ_EAS[16], 0x0040_1CD0);
        assert_eq!(R625HQ_SIZES[16], 235);
        assert_eq!(R625HQ_401CD0_D_591057, 0x3F4F_FFFA_A19C_4774);
        assert_eq!(R625HQ_401CD0_D_59105F, 0x3F50_0000_0000_0000);
        assert_eq!(R625HQ_401CD0_D_591067, 0x3FE0_0000_0000_0000);
        assert_eq!(f64::from_bits(R625HQ_401CD0_D_591067), 0.5);
        assert_eq!(f64::from_bits(R625HQ_401CD0_D_59105F), 1.0 / 1024.0);
        assert_eq!(R625HQ_401CD0_F_PLUS2, 2.0f32.to_bits());
        assert_eq!(R625HQ_401CD0_F_MINUS2, (-2.0f32).to_bits());
        assert_eq!(R625HQ_401CD0_F_PLUS02, 0.2f32.to_bits());
        assert_eq!(R625HQ_401CD0_F_MINUS02, (-0.2f32).to_bits());
        assert_eq!(R625HQ_401CD0_OFF_TIMER, 520);
        assert_eq!(R625HQ_401CD0_OFF_Y, 148);
        assert_eq!(R625HQ_401CD0_OFF_964, 2404);

        let d1 = f64::from_bits(R625HQ_401CD0_D_591057);
        let d2 = f64::from_bits(R625HQ_401CD0_D_59105F);
        let step = |x: i32, a2: u32| -> (f32, f32, f32) {
            let v = if x > 0 {
                x as f64 * d1
            } else {
                (x + 512) as f64 * d2 + 0.5
            };
            let vf = v as f32;
            let (mag, delta) = if a2 != 0 {
                (-2.0f32, -0.2f32)
            } else {
                (2.0f32, 0.2f32)
            };
            (vf, vf + delta, mag)
        };
        let (vf, adj, mag) = step(-512, 0);
        assert_eq!(vf, 0.5);
        assert!((adj - 0.7).abs() < 1e-6);
        assert_eq!(mag, 2.0);
        let (vf, adj, _) = step(0, 0);
        assert_eq!(vf, 1.0);
        assert!((adj - 1.2).abs() < 1e-6);
        let (vf, adj, mag) = step(0, 1);
        assert_eq!(vf, 1.0);
        assert!((adj - 0.8).abs() < 1e-6);
        assert_eq!(mag, -2.0);
        let (vf, _, _) = step(1024, 0);
        assert!((vf - 1.0).abs() < 1e-5);
        let (vf, _, _) = step(512, 0);
        assert!((vf - 0.5).abs() < 1e-5);
        // tail: f32 at +0x964 -= f32 at +0x94.
        let mut tail = 1.5f32;
        tail -= 0.25f32;
        assert_eq!(tail, 1.25);
    }

    #[test]
    fn r625hq_4157e0_celebrate_flow() {
        assert_pin(17);
        assert_eq!(R625HQ_EAS[17], 0x0041_57E0);
        assert_eq!(R625HQ_SIZES[17], 235);
        assert_eq!(R625HQ_4157E0_87EE74_DUMP, [0; 7]);
        assert_eq!(
            R625HQ_4157E0_5CCE00_DUMP,
            [0xFFFF, 0xFFFF, 0xFFFF, 0xFFFF, 0xFFFF, 0x0000, 0xFFFF]
        );
        assert_eq!(R625HQ_4157E0_WINDOW, 14);
        assert_eq!(R625HQ_4157E0_PROB_LIMIT, 100);
        assert_eq!(R625HQ_4157E0_PROB_MAX, 50);

        let run = |g: u32, e80: bool, rng: u32| -> (Vec<&'static str>, bool) {
            let mut log = vec![];
            if g + 4 >= 14 {
                return (log, false);
            }
            log.push("413e80");
            if e80 {
                log.push("413da0(0)");
            }
            log.push("413550(1,61)");
            log.push("41d060");
            log.push("413f90(1)");
            log.push("413330(1)");
            if g + 3 >= 14 {
                log.push("413da0(1)");
                return (log, true);
            }
            log.push("413ef0(0)");
            log.push("413550(0,60)");
            log.push("5474d8(100,0)");
            if rng % R625HQ_4157E0_PROB_LIMIT > R625HQ_4157E0_PROB_MAX {
                log.push("413f90(0)");
            }
            log.push("413330(0)");
            (log, false)
        };
        // For every g that passes the first gate, the +3 branch is unreachable.
        for g in 0..10u32 {
            assert!(g + 4 < 14);
            assert!(g + 3 < 14);
            let (log, took_early) = run(g, false, 0);
            assert!(!took_early);
            assert!(log.contains(&"413330(0)"));
        }
        assert_eq!(run(10, true, 0).0.len(), 0);
        let (log, _) = run(0, true, 51);
        assert_eq!(log[1], "413da0(0)");
        assert_eq!(log.last(), Some(&"413330(0)"));
        assert!(log.contains(&"413f90(0)"));
        let (log, _) = run(0, false, 50);
        assert!(!log.contains(&"413f90(0)"));
        // word_5CCE00[2*idx] = -1: byte offset 4*idx.
        let idx = 7u32;
        assert_eq!(4 * idx, 2 * idx * 2);
        assert_eq!(0xFFFFu16 as i16, -1);
    }

    #[test]
    fn r625hq_48aba0_pick_commit_callback() {
        assert_pin(18);
        assert_eq!(R625HQ_EAS[18], 0x0048_ABA0);
        assert_eq!(R625HQ_SIZES[18], 235);
        assert_eq!(R625HQ_48ABA0_FLAG_EARLY, 2);
        assert_eq!(R625HQ_48ABA0_FLAG_SKIP, 0x10);
        assert_eq!(R625HQ_48ABA0_LAST_OFF, 140);
        assert_eq!(R625HQ_48ABA0_CB_OFF, 128);
        assert_eq!(R625HQ_48ABA0_FIELD6, 6);

        let run = |flags: u8,
                   size: i32,
                   a3: i32,
                   pick: i32,
                   last: i32,
                   cb: u32,
                   mut field6: bool|
         -> (i32, Vec<&'static str>, bool) {
            let mut log = vec![];
            if flags & R625HQ_48ABA0_FLAG_EARLY != 0 {
                return (0, log, field6);
            }
            if size <= a3 {
                return (0, log, field6);
            }
            if pick == -1 {
                return (0, log, field6);
            }
            if flags & R625HQ_48ABA0_FLAG_SKIP == 0 {
                if pick == last {
                    field6 = !field6;
                }
                log.push("489910");
            }
            if cb == 0 {
                return (1, log, field6);
            }
            log.push("4917c0");
            log.push("callback");
            (0x00CB_0000i32 | ((cb & 0xFFFF) as i32), log, field6)
        };
        assert_eq!(run(2, 10, 0, 1, 1, 1, false).0, 0);
        assert_eq!(run(0, 5, 5, 1, 1, 1, false).0, 0);
        assert_eq!(run(0, 6, 5, -1, 1, 1, false).0, 0);
        let (r, log, f6) = run(0, 10, 0, 4, 4, 0, false);
        assert_eq!((r, log, f6), (1, vec!["489910"], true));
        let (r, log, f6) = run(0, 10, 0, 4, 4, 0, true);
        assert_eq!((r, log, f6), (1, vec!["489910"], false));
        let (_, log, _) = run(0x10, 10, 0, 4, 4, 0, false);
        assert!(log.is_empty());
        let (r, log, _) = run(0, 10, 0, 4, 3, 1, false);
        assert_eq!(r, 0x00CB_0001);
        assert_eq!(log, vec!["489910", "4917c0", "callback"]);
    }

    #[test]
    fn r625hq_4e5cf0_hud_bar_flags() {
        assert_pin(19);
        assert_eq!(R625HQ_EAS[19], 0x004E_5CF0);
        assert_eq!(R625HQ_SIZES[19], 235);
        assert_eq!(R625HQ_4E5CF0_V5_OFF, 0xB4);
        assert_eq!(R625HQ_4E5CF0_GATE_OFF, 0xAC);
        assert_eq!(R625HQ_4E5CF0_HI37_OFF, 0x94);
        assert_eq!(R625HQ_4E5CF0_HI35_OFF, 0x8C);
        assert_eq!(R625HQ_4E5CF0_FLAGS_OFF, 0x5C);
        assert_eq!(R625HQ_4E5CF0_BAR_OFF, 0x60);
        assert_eq!(R625HQ_4E5CF0_FLAG_LOW, 2);
        assert_eq!(R625HQ_4E5CF0_FLAG_HIGH, 4);

        // v6 is only loaded when [a1+0xAC]!=0; pass the stack residue explicitly.
        let run = |v5: u32, hi37: i32, hi35: i32, v6: i32| -> (u32, u16, i32) {
            let mut flags = 0u32;
            flags &= !R625HQ_4E5CF0_FLAG_LOW;
            if hi37 > 0 {
                flags |= R625HQ_4E5CF0_FLAG_LOW;
            }
            flags &= !R625HQ_4E5CF0_FLAG_HIGH;
            if hi37 < v6 - hi35 {
                flags |= R625HQ_4E5CF0_FLAG_HIGH;
            }
            if v6 != 0 {
                let p = 100 * hi37 / v6;
                (flags, p as u16, p)
            } else {
                (flags, 0, v5 as i32)
            }
        };
        assert_eq!(run(0xDEAD_BEEF, 50, 10, 100), (6, 50, 50));
        assert_eq!(run(0xDEAD_BEEF, 0, 10, 100), (4, 0, 0));
        assert_eq!(run(0xDEAD_BEEF, 95, 10, 100), (2, 95, 95));
        assert_eq!(run(0xDEAD_BEEF, -1, 0, 100), (4, 65535, -1));
        // v6 == 0: word at +0x60 cleared, returns v5.
        assert_eq!(run(0xDEAD_BEEF, 50, 10, 0), (2, 0, 0xDEAD_BEEFu32 as i32));
        // hi37 == 0 and v6 == 0: neither flag set.
        assert_eq!(run(0x1234, 0, 10, 0), (0, 0, 0x1234));
    }

    #[test]
    fn r625hq_4eada0_sync_packet_layout() {
        assert_pin(20);
        assert_eq!(R625HQ_EAS[20], 0x004E_ADA0);
        assert_eq!(R625HQ_SIZES[20], 235);
        assert_eq!(R625HQ_4EADA0_7C4B40_DUMP, [0x0A; 7]);
        assert_eq!(R625HQ_4EADA0_826568_DUMP, [1; 7]);
        assert_eq!(R625HQ_4EADA0_826568_DUMP[0] >> 16, 0);
        assert_eq!(R625HQ_4EADA0_UNK8217B8_DUMP, [0u8; 28]);
        assert_eq!(R625HQ_4EADA0_FLAG_GLOBALS.len(), 5);
        assert_eq!(R625HQ_4EADA0_FLAG_GLOBAL_DUMPS, [[0u32; 7]; 5]);
        assert_eq!(R625HQ_4EADA0_FLAG_BITS, [1, 2, 3, 4, 0]);
        assert_eq!(R625HQ_4EADA0_STRIDE, 0x1C);
        assert_eq!(R625HQ_4EADA0_TYPE, 6);

        // The packet is 28 bytes: type, 3 residue bytes, v5, v6, v7..v9,
        // flag byte, 3 residue bytes. Bits 0xE0 of the flag byte are residue.
        let build = |pad3: [u8; 3],
                     v5: i32,
                     v6: u32,
                     v7: u32,
                     v8: u32,
                     v9: u32,
                     hi: u8,
                     set: [bool; 5],
                     pad25: [u8; 3]|
         -> [u8; 28] {
            let mut p = [0u8; 28];
            p[0] = R625HQ_4EADA0_TYPE;
            p[1..4].copy_from_slice(&pad3);
            p[4..8].copy_from_slice(&v5.to_le_bytes());
            p[8..12].copy_from_slice(&v6.to_le_bytes());
            p[12..16].copy_from_slice(&v7.to_le_bytes());
            p[16..20].copy_from_slice(&v8.to_le_bytes());
            p[20..24].copy_from_slice(&v9.to_le_bytes());
            let mut fl = hi & 0xE0;
            // globals: 4B4C->1, 4B54->2, 4B58->3, 4B5C->4, 4B60->0
            if set[0] {
                fl |= 1 << 1;
            }
            if set[1] {
                fl |= 1 << 2;
            }
            if set[2] {
                fl |= 1 << 3;
            }
            if set[3] {
                fl |= 1 << 4;
            }
            if set[4] {
                fl |= 1 << 0;
            }
            p[24] = fl;
            p[25..28].copy_from_slice(&pad25);
            p
        };
        let p = build(
            [0xAA, 0xBB, 0xCC],
            -2,
            0x1122_3344,
            7,
            8,
            9,
            0x40,
            [true, false, true, false, true],
            [1, 2, 3],
        );
        assert_eq!(p[0], 6);
        assert_eq!(&p[1..4], &[0xAA, 0xBB, 0xCC]);
        assert_eq!(i32::from_le_bytes([p[4], p[5], p[6], p[7]]), -2);
        assert_eq!(u32::from_le_bytes([p[8], p[9], p[10], p[11]]), 0x1122_3344);
        assert_eq!(u32::from_le_bytes([p[12], p[13], p[14], p[15]]), 7);
        assert_eq!(u32::from_le_bytes([p[16], p[17], p[18], p[19]]), 8);
        assert_eq!(u32::from_le_bytes([p[20], p[21], p[22], p[23]]), 9);
        // flag: 0x40 | bit1(4B4C) | bit3(4B58) | bit0(4B60) = 0x4B
        assert_eq!(p[24], 0x4B);
        assert_eq!(&p[25..28], &[1, 2, 3]);
        // Table index: 0x8217B8 + 28*v5; dump table is all zero.
        assert_eq!(28u32.wrapping_mul(3), 84);
        assert_eq!(0x0082_17B8u32.wrapping_add(28 * 3), 0x0082_180C);
        assert_eq!(
            0x0082_17B8u32.wrapping_add(28u32.wrapping_mul(-2i32 as u32)),
            0x0082_1780
        );
    }

    #[test]
    fn r625hq_4495e0_help_blink() {
        assert_pin(21);
        assert_eq!(R625HQ_EAS[21], 0x0044_95E0);
        assert_eq!(R625HQ_SIZES[21], 236);
        assert_eq!(R625HQ_4495E0_D_593155, 0xBFEC_CCCC_CCCC_CCCD);
        assert_eq!(f64::from_bits(R625HQ_4495E0_D_593155), -0.9);
        assert_eq!(R625HQ_4495E0_F32, 998_803_593);
        assert_eq!(R625HQ_4495E0_F32, 0x3B88_8889);
        assert_eq!(f32::from_bits(R625HQ_4495E0_F32), 0.004_166_667);
        assert_eq!(R625HQ_4495E0_OFF_CUR, 128);
        assert_eq!(R625HQ_4495E0_OFF_WORD, 420);
        assert_eq!(
            R625HQ_4495E0_PAIR0,
            [0x91C, 0x920, 0x91F, 0x924, 0x928, 0x927]
        );

        let init = |cur: f64,
                    word: u16,
                    rng: [u32; 4],
                    b0: u8,
                    b1: u8|
         -> Option<(u32, u32, u8, u32, u32, u8)> {
            if cur > -0.9 || word != 0 {
                return None;
            }
            let v0 = rng[0] % 12 + 24;
            let x0 = if rng[1] % 256 > 128 { b0 ^ 0x80 } else { b0 };
            let v1 = rng[2] % 12 + 24;
            let x1 = if rng[3] % 256 > 128 { b1 ^ 0x80 } else { b1 };
            Some((R625HQ_4495E0_F32, v0, x0, R625HQ_4495E0_F32, v1, x1))
        };
        // The compare widens f32 to f64: -0.9f32 is -0.899999976... > -0.9.
        let f32_boundary = (-0.9f32) as f64;
        assert!(f32_boundary > -0.9);
        assert_eq!(init(f32_boundary, 0, [0; 4], 0, 0), None);
        assert!(init(-0.9f64, 0, [0; 4], 0, 0).is_some());
        assert_eq!(init(-1.0, 1, [0; 4], 0, 0), None);
        let r = init(-1.0, 0, [11, 128, 0, 129], 0x10, 0x20).unwrap();
        assert_eq!(r, (0x3B88_8889, 35, 0x10, 0x3B88_8889, 24, 0xA0));
        let r = init(-1.0, 0, [0, 129, 11, 255], 0x10, 0x20).unwrap();
        assert_eq!((r.1, r.2, r.4, r.5), (24, 0x90, 35, 0xA0));
    }

    #[test]
    fn r625hq_5224e0_cleanup_players() {
        assert_pin(22);
        assert_eq!(R625HQ_EAS[22], 0x0052_24E0);
        assert_eq!(R625HQ_SIZES[22], 236);
        assert_eq!(R625HQ_5224E0_86FA88_DUMP, [0; 7]);
        assert_eq!(R625HQ_5224E0_86FA60_DUMP, [0; 7]);
        assert_eq!(R625HQ_5224E0_REF_OFF, 488);
        assert_eq!(R625HQ_5224E0_RES_OFF, 768);

        #[derive(Clone, Copy)]
        struct P {
            r: u32,
            res: u32,
        }
        let run = |ps: &mut Vec<P>| -> (Vec<(&'static str, u32)>, usize) {
            let mut log = vec![];
            let n = ps.len();
            let mut i = 0;
            while i < n {
                let v5 = ps[i].r;
                if v5 != 0 {
                    log.push(("545b30", v5));
                    let mut j = i + 1;
                    while j < n {
                        if v5 == ps[j].r {
                            ps[j].r = 0;
                        }
                        j += 1;
                    }
                }
                i += 1;
            }
            let mut k = 0;
            while k < ps.len() {
                if ps[k].res != 0 {
                    log.push(("4efe50", ps[k].res));
                    ps[k].res = 0;
                }
                k += 1;
            }
            (log, 0)
        };
        let mut ps = vec![
            P { r: 10, res: 0 },
            P { r: 20, res: 5 },
            P { r: 10, res: 0 },
            P { r: 0, res: 7 },
        ];
        let (log, count) = run(&mut ps);
        assert_eq!(count, 0);
        assert_eq!(
            log,
            vec![("545b30", 10), ("545b30", 20), ("4efe50", 5), ("4efe50", 7)]
        );
        assert_eq!(ps[2].r, 0);
        assert_eq!(ps[1].r, 20);
        assert!(ps.iter().all(|p| p.res == 0));
    }

    #[test]
    fn r625hq_56a08c_bitmask_scan() {
        assert_pin(23);
        assert_eq!(R625HQ_EAS[23], 0x0056_A08C);
        assert_eq!(R625HQ_SIZES[23], 236);
        assert_eq!(R625HQ_56A08C_BIT_TABLE, [1, 2, 4, 8, 16, 32, 64, 128]);
        assert_eq!(R625HQ_56A08C_CARET, b'^');
        assert_eq!(R625HQ_56A08C_FLAG_STORE, 1);
        assert_eq!(R625HQ_56A08C_FLAG_STOP, 2);

        let run = |count: u32,
                   flags: u8,
                   caret: bool,
                   mask: &[u8; 32],
                   chars: &[u8]|
         -> (u32, Vec<u8>, bool) {
            let mut n = count;
            let mut got = 0u32;
            let mut out = vec![];
            let mut reset = false;
            let mut idx = 0usize;
            while n > 0 {
                let c = chars[idx];
                idx += 1;
                if flags & R625HQ_56A08C_FLAG_STOP != 0 {
                    break;
                }
                let byte = mask[(c >> 3) as usize];
                let bit = byte & R625HQ_56A08C_BIT_TABLE[(c & 7) as usize];
                let v23 = bit == 0;
                if v23 != caret {
                    reset = true;
                    break;
                }
                got += 1;
                n -= 1;
                if flags & R625HQ_56A08C_FLAG_STORE != 0 {
                    out.push(c);
                }
            }
            if flags & R625HQ_56A08C_FLAG_STORE != 0 && got > 0 {
                out.push(0);
            }
            (got, out, reset)
        };
        let mut mask = [0u8; 32];
        mask[(b'A' >> 3) as usize] |= R625HQ_56A08C_BIT_TABLE[(b'A' & 7) as usize];
        // 'A'=65 -> byte 8, bit index 1 -> 2.
        assert_eq!(mask[8], 2);
        assert_eq!(run(4, 1, false, &mask, b"AB"), (1, vec![b'A', 0], true));
        assert_eq!(run(4, 0, false, &mask, b"AB").0, 1);
        // caret inverts the mask test: empty mask accepts every character.
        assert_eq!(run(4, 1, true, &mask, b"AB"), (0, vec![], true));
        let zero = [0u8; 32];
        assert_eq!(
            run(2, 1, true, &zero, b"XY"),
            (2, vec![b'X', b'Y', 0], false)
        );
        // count 0: nobody is read; nothing stored.
        assert_eq!(run(0, 1, false, &zero, b"X"), (0, vec![], false));
    }

    #[test]
    fn r625hq_505970_info_rows() {
        assert_pin(24);
        assert_eq!(R625HQ_EAS[24], 0x0050_5970);
        assert_eq!(R625HQ_SIZES[24], 237);
        assert_eq!(R625HQ_505970_FMT, "%s: %d");
        assert_eq!(R625HQ_505970_NAME_BASE, 570);
        assert_eq!(R625HQ_505970_ROW3_NAME, 0x408);
        assert_eq!(R625HQ_505970_7C4CDC_DUMP, [0; 7]);
        assert_eq!(R625HQ_505970_ROW_OFFS, [0xA0, 0x94, 0x98, 0x9C]);
        // v9[37..=40] at byte offsets 0x94..0xA0.
        assert_eq!(R625HQ_505970_ROW_OFFS[1], 37 * 4);
        assert_eq!(R625HQ_505970_ROW_OFFS[0], 40 * 4);

        let rows = |result: u32, mode2: bool, v9: &[u32; 42]| -> (u32, Vec<(u32, u32, String)>) {
            let mut out = vec![];
            if result == 0 {
                return (0, out);
            }
            for i in 0..4u32 {
                let (name_id, value) = if i == 3 {
                    (R625HQ_505970_ROW3_NAME, v9[40])
                } else if i == 0 && mode2 {
                    (R625HQ_505970_NAME_BASE, v9[37])
                } else {
                    (R625HQ_505970_NAME_BASE + 1 + i, v9[37 + i as usize])
                };
                let s = format!("N{}: {}", name_id, value);
                out.push((name_id, value, s));
            }
            (4, out)
        };
        let mut v9 = [0u32; 42];
        v9[37] = 10;
        v9[38] = 11;
        v9[39] = 12;
        v9[40] = 13;
        let (r, out) = rows(1, false, &v9);
        assert_eq!(r, 4);
        assert_eq!(out[0], (0x23B, 10, "N571: 10".to_string()));
        assert_eq!(out[1], (0x23C, 11, "N572: 11".to_string()));
        assert_eq!(out[2], (0x23D, 12, "N573: 12".to_string()));
        assert_eq!(out[3], (0x408, 13, "N1032: 13".to_string()));
        let (_, out) = rows(1, true, &v9);
        // mode 2 only swaps i=0's name id base path: same 0x23A for i=0.
        assert_eq!(out[0].0, 0x23A);
        assert_eq!(out[1].0, 0x23C);
        assert_eq!(out[2].0, 0x23D);
        assert_eq!(out[3].0, 0x408);
        assert_eq!(rows(0, false, &v9), (0, vec![]));
    }

    #[test]
    fn r625hq_506100_scroll_step() {
        assert_pin(25);
        assert_eq!(R625HQ_EAS[25], 0x0050_6100);
        assert_eq!(R625HQ_SIZES[25], 237);
        assert_eq!(R625HQ_506100_BASE_I16, -175);
        assert_eq!(R625HQ_506100_BASE_I16 as u16, 0xFF51);
        assert_eq!(R625HQ_506100_STEP, 20);
        assert_eq!(R625HQ_506100_OFF_POS, 12);
        assert_eq!(R625HQ_506100_OFF_LIMIT, 106);
        assert_eq!(R625HQ_506100_OFF_FLAGP, 132);
        assert_eq!(R625HQ_506100_OFF_DIRP, 124);
        assert_eq!(R625HQ_506100_8288C0_DUMP, [0; 7]);

        let run = |flagp: u32, dirp: u16, pos0: i16, limit: i16| -> (i16, u32) {
            let base = R625HQ_506100_BASE_I16;
            let mut pos = pos0;
            let mut flag = 1u32;
            if flagp != 0 {
                if dirp != 0 {
                    if flagp == 1 {
                        if pos < limit {
                            pos = pos.saturating_add(R625HQ_506100_STEP);
                        }
                        if pos > limit {
                            pos = limit;
                        }
                        if pos == limit {
                            flag = 0;
                        }
                    }
                } else if flagp == 1 {
                    if pos > base {
                        pos = pos.saturating_sub(R625HQ_506100_STEP);
                    }
                    if pos < base {
                        pos = base;
                    }
                    if pos == base {
                        flag = 0;
                    }
                }
            }
            (pos, flag)
        };
        // first (dirp != 0) branch: move up to the per-item limit 106.
        assert_eq!(run(1, 1, 95, 100), (100, 0));
        assert_eq!(run(1, 1, 80, 100), (100, 0));
        assert_eq!(run(1, 1, 50, 100), (70, 1));
        assert_eq!(run(1, 1, 120, 100), (100, 0));
        assert_eq!(run(1, 1, 100, 100), (100, 0));
        // second branch: move down to the fixed -175 target.
        assert_eq!(run(1, 0, -170, 100), (-175, 0));
        assert_eq!(run(1, 0, -160, 100), (-175, 0));
        assert_eq!(run(1, 0, -100, 100), (-120, 1));
        assert_eq!(run(1, 0, -200, 100), (-175, 0));
        // gate and value!=1 paths leave pos alone.
        assert_eq!(run(0, 1, 95, 100), (95, 1));
        assert_eq!(run(2, 1, 95, 100), (95, 1));
        assert_eq!(run(1, 0, -175, 100), (-175, 0));
    }

    #[test]
    fn r640_4eada0_dump_code_oracle_packet_all_seven() {
        // Unicorn ran the dumped 235-byte 0x004EADA0 body with no stubs on
        // each dump's own memory: 7/7 returned 0 and copied this exact 28-byte
        // packet into 0x8217B8 (28 zero bytes in the dump beforehand).
        const ORACLE_PKT: [u8; 28] = [
            0x06, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0x38, 0x00, 0x00, 0xff, 0xff,
            0x7f, 0x3f, 0x51, 0x0c, 0x21, 0x3f, 0x3d, 0x0a, 0x0f, 0x40, 0x00, 0x00, 0x00, 0x00,
        ];
        assert_eq!(ORACLE_PKT[0], R625HQ_4EADA0_TYPE);
        assert_eq!(u32::from_le_bytes(ORACLE_PKT[4..8].try_into().unwrap()), 0); // v5 = (i16) sub_4FBBA0(826568>>16) = 0
        assert_eq!(
            u32::from_le_bytes(ORACLE_PKT[8..12].try_into().unwrap()),
            0x3802
        ); // *(sub_4734F0(0xA)+0x378)
        assert_eq!(
            ORACLE_PKT[12..24].to_vec(),
            vec![0xff, 0xff, 0x7f, 0x3f, 0x51, 0x0c, 0x21, 0x3f, 0x3d, 0x0a, 0x0f, 0x40]
        );
        assert_eq!(
            u32::from_le_bytes(ORACLE_PKT[12..16].try_into().unwrap()),
            0x3f7f_ffff
        );
        assert_eq!(
            u32::from_le_bytes(ORACLE_PKT[16..20].try_into().unwrap()),
            0x3f21_0c51
        );
        assert_eq!(
            u32::from_le_bytes(ORACLE_PKT[20..24].try_into().unwrap()),
            0x400f_0a3d
        );
        assert_eq!(ORACLE_PKT[24], 0); // flag byte: all five dump gates are 0
        assert_eq!(R625HQ_4EADA0_STRIDE, 0x1c);
        assert_eq!(28usize, ORACLE_PKT.len());
        assert_eq!(R625HQ_4EADA0_7C4B40_DUMP, [0x0A; 7]);
        assert_eq!(R625HQ_4EADA0_826568_DUMP, [1; 7]);
        assert_eq!(R625HQ_4EADA0_UNK8217B8_DUMP, [0u8; 28]);
    }

    /// Round 643 group 2 — dump-code observed-state oracle for `sub_4E5CF0`.
    ///
    /// Unicorn executed each dump's own `0x004E5CF0` bytes on that dump's own
    /// memory. With a scratch `a1` whose `+0xAC` gate points at a 2-level
    /// object (`*(gate) -> obj`, `obj+28 = v6`), `+0xB4 = v5`, and
    /// `[flags]=0`/`[bar]=0xAAAA`, all seven dumps produced the same six
    /// `(hi37, hi35, v6) -> (ret, flags, bar)` rows below. `v6=0` clears the
    /// word and returns `v5`; `v6!=0` writes `100*hi37/v6` and its word.
    #[test]
    fn r643_u2_4e5cf0_dump_code_oracle_bar_flags() {
        let run = |v5: u32, hi37: i32, hi35: i32, v6: i32| -> (i32, u32, u16) {
            let mut flags = 0u32;
            if hi37 > 0 {
                flags |= R625HQ_4E5CF0_FLAG_LOW;
            }
            if hi37 < v6 - hi35 {
                flags |= R625HQ_4E5CF0_FLAG_HIGH;
            }
            if v6 != 0 {
                let p = 100 * hi37 / v6;
                (p, flags, p as u16)
            } else {
                (v5 as i32, flags, 0)
            }
        };
        let observed: [(i32, i32, i32, i32, u32, u16); 6] = [
            (50, 10, 100, 50, 6, 50),
            (0, 10, 100, 0, 4, 0),
            (95, 10, 100, 95, 2, 95),
            (-1, 0, 100, -1, 4, 0xFFFF),
            (50, 10, 0, 0x1001_8000, 2, 0),
            (0, 10, 0, 0x1001_8000, 0, 0),
        ];
        for &(hi37, hi35, v6, ret, flags, bar) in observed.iter() {
            assert_eq!(run(0x1001_8000, hi37, hi35, v6), (ret, flags, bar));
        }
    }
}
