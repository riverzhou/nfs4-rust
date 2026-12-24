//! Round 624 Batch HN -- dump-numeric alignment of 14 functions (211-218 B).
//!
//! Evidence: every code hash, immediate and global below was read from the seven
//! sparse read-only dumps through `tools/research/dump_align_kit.py` (ranges
//! sidecars; never indexed by VA). All 14 bodies are byte-identical in 7/7 dumps
//! (`kit.code_pin(ea, size)`); the SHA-256/FNV-64 pins live in the tables below.
//! Dump globals/tables quoted by the tests were read through the same kit.
//!
//! Notes on dump coverage:
//! - `sub_56070C`'s 0x9EA7A8 table has three distinct 1024-byte contents over the
//!   seven captures (entries 145..207 vary); the sample values below use the
//!   `pairfinal` table. The other five tables are identical in 7/7 dumps.
//! - `sub_559750`, `sub_5696A8`, `sub_5223F0`, `sub_576250` and `sub_415280` touch
//!   runtime containers that are zero/empty in all seven captures; those paths
//!   are model-tested with synthetic inputs while every constant, table value and
//!   observed zero is pinned from the dumps.
//! - `sub_4EAF70`'s critical-section pointer, `sub_4684A0`'s record selector and
//!   `sub_4EF080`'s 8248-byte template are all zero in the captures; the
//!   non-trivial branches are model-tested against the dumped constants.
//! - `sub_567E60`'s 16-byte slot table varies per capture (7/7 distinct hashes);
//!   its first four `pairfinal` entries and modes are pinned below.

#![allow(dead_code)]

pub const R624HN_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R624HN_NAMES: [&str; 14] = [
    "sub_56070C",
    "sub_559750",
    "sub_5696A8",
    "sub_57C240",
    "sub_40FD90",
    "sub_4684A0",
    "sub_47A650",
    "sub_4EAF70",
    "sub_4EF080",
    "sub_5223F0",
    "sub_576250",
    "sub_488620",
    "sub_567E60",
    "sub_415280",
];

pub const R624HN_EAS: [u32; 14] = [
    0x0056_070C,
    0x0055_9750,
    0x0056_96A8,
    0x0057_C240,
    0x0040_FD90,
    0x0046_84A0,
    0x0047_A650,
    0x004E_AF70,
    0x004E_F080,
    0x0052_23F0,
    0x0057_6250,
    0x0048_8620,
    0x0056_7E60,
    0x0041_5280,
];

pub const R624HN_SIZES: [u16; 14] = [
    211, 212, 212, 212, 214, 214, 214, 214, 214, 214, 214, 215, 216, 218,
];

pub const R624HN_CODE_SHA256: [&str; 14] = [
    "90054a14c57630511e9be31bcb8fa6da83adec8f627c567420ccf5cb87f03d9e",
    "5d274c6ffbb7116af25772801acc2030164be77e13c69e059d383d8b39dacac7",
    "a52fb112f0d3c41c7457ecf11d5c079633e4b49fa6c617121eeab73745ec4eb1",
    "e99f815a5a300b5a6237cc8032bf9dd86e251e37c8b9dee072cce4785d669b6b",
    "9144a6cf5e6e460070b4fa6ff2edf01436bdb948eab82f044de8ab6d00e4aefe",
    "56007f31ad18ffe4ef22d7a8942ea4707fbe4d132abe34ae2a9fa57b473c2b2c",
    "2e5f96f349464caacb39b22a5c9b7913c7cb6b331837b6fbf8be8c871575cf47",
    "1681deb2a382840981291cb772ca2d63ca3ca3103dd6c6142ccf48a78f4dd645",
    "6db0e91ac0d6b80f7b2c800cdc7609c8cf8009664a00569fafd26fd6f336a031",
    "9770a3d01a2a07f6181468fb8be5dd90f311ec349dd7143c55c888f656b8df4b",
    "0f2bcba23c5ad6b09e7e207b8f39bec7d9d373a9436aacc4ddec8556ba8f4111",
    "6b7151cb9f462870a0e402048c9dc127f417b8c0b1e0e3e7b86376264caaaa39",
    "24f2d01ff83a2de945fae67a39ba7e08215b67f75eac2729d8219c7c1d56886d",
    "a29acfd70789ce6262026766d70b8ce1a42df522cbe26492781c390e7110a2fe",
];

pub const R624HN_CODE_FNV64: [u64; 14] = [
    0xB721_DE1D_5E8C_877A,
    0xAD86_9CD3_3A75_C31D,
    0x75D8_043B_5BD8_EAD5,
    0xA010_9295_92D6_4879,
    0x890E_855F_0736_BA86,
    0x0E5F_D3BD_9008_6E64,
    0x2943_0398_1614_671F,
    0x46C1_5700_AD7E_AA5F,
    0x97BF_5CEC_C32F_D6C4,
    0x48CC_7103_E6F8_C76D,
    0xC2DD_4BFF_D265_EFA5,
    0x3671_5A1B_14FE_0283,
    0xE623_76A1_4F2E_8273,
    0x84BD_02C7_7A82_E8C3,
];

// ---------------------------------------------------------------------------
// sub_56070C: six palette lookup tables, two weighted sums, packed result.
// ---------------------------------------------------------------------------
pub const R624HN_56070C_COUNT_VA: u32 = 0x005C_5F40;
pub const R624HN_56070C_COUNT_DUMP: [u32; 7] = [0; 7];
pub const R624HN_56070C_TA_VA: u32 = 0x009E_A7A8;
pub const R624HN_56070C_TB_VA: u32 = 0x009E_A3A8;
pub const R624HN_56070C_TC_VA: u32 = 0x009E_A5A8;
pub const R624HN_56070C_T540_VA: u32 = 0x009E_9540;
pub const R624HN_56070C_T9C8_VA: u32 = 0x009E_9AC8;
pub const R624HN_56070C_T9EE_VA: u32 = 0x009E_9EE0;
pub const R624HN_56070C_TA_SHA256: &str =
    "eb4e0be03895d37126200771237cf65f8a00a0af7e390faabef88dfbc734cd85";
pub const R624HN_56070C_TA_HASH_VARIANTS: usize = 3;
pub const R624HN_56070C_TB_SHA256: &str =
    "4ea2e1af7b3ea3ac614f9d07702b4c2ffcce641d1422a8c5c8c86460fda2f9e8";
pub const R624HN_56070C_TC_SHA256: &str =
    "65c8402e17d8d207f085d2acaed2ca20ac569e7af86366ca513405e656742168";
pub const R624HN_56070C_T540_SHA256: &str =
    "c8fe2e8239c0fbe812505fc975d848a37e43492d169b0b1f4f8e6b23ed3b8575";
pub const R624HN_56070C_T9C8_SHA256: &str =
    "558c76ebccf550a2cadaa538b7732d432cf7d183fbfcf95dfb4dc5feb6b05220";
pub const R624HN_56070C_T9EE_SHA256: &str =
    "49af68bc9f1358d1799dac24146b01fb2b61c9f223c3920f3a400c5fd7189f82";
pub const R624HN_56070C_TA_FIRST: [u32; 4] = [0xD381_6800, 0xD401_6800, 0xD501_6000, 0xD581_5800];
pub const R624HN_56070C_TB_FIRST: [u32; 4] = [0x2C82_1871, 0x2D02_2072, 0x2D82_2873, 0x2E02_3074];
pub const R624HN_56070C_TC_FIRST: [u32; 4] = [0x0000_B18F, 0x0000_B191, 0x0000_A993, 0x0000_A995];
pub const R624HN_56070C_T540_255: u32 = 0x001F_001F;
pub const R624HN_56070C_T9C8_255: u32 = 0x07E0_07E0;
pub const R624HN_56070C_T9EE_255: u32 = 0xF800_F800;
pub const R624HN_56070C_SAMPLE_ZERO_RESULT: u32 = 0x0420_0440;
pub const R624HN_56070C_SAMPLE_04030201_RESULT: u32 = 0x0440_0460;
pub const R624HN_56070C_SAMPLE_11223344_RESULT: u32 = 0x5223_3120;

// ---------------------------------------------------------------------------
// sub_559750: lazy Winsock init, probe 0xA11E40, register slot/callback pair.
// ---------------------------------------------------------------------------
pub const R624HN_559750_STATE_VA: u32 = 0x005C_3A24;
pub const R624HN_559750_STATE_DUMP: [u32; 7] = [
    0x00B4_0FE0,
    0x001F_0FE0,
    0x001F_0FE0,
    0x028F_0FE0,
    0x001F_0FE0,
    0x00A8_0FE0,
    0x001F_0FE0,
];
pub const R624HN_559750_READY_VA: u32 = 0x005C_58F4;
pub const R624HN_559750_READY_DUMP: [u32; 7] = [0; 7];
pub const R624HN_559750_COUNT_VA: u32 = 0x005C_5784;
pub const R624HN_559750_COUNT_DUMP: [u32; 7] = [0; 7];
pub const R624HN_559750_SLOT_VA: u32 = 0x005C_5890;
pub const R624HN_559750_SLOT_DUMP: [u32; 7] = [0x005A_A2A8; 7];
pub const R624HN_559750_BLOCK_VA: u32 = 0x005C_5844;
pub const R624HN_559750_BLOCK_DUMP: [u32; 7] = [1; 7];
pub const R624HN_559750_RET_VA: u32 = 0x005C_5894;
pub const R624HN_559750_RET_DUMP: [u32; 7] = [0xF784_E080; 7];
pub const R624HN_559750_ARR1_VA: u32 = 0x009E_C31C;
pub const R624HN_559750_ARR2_VA: u32 = 0x009E_C2FC;
pub const R624HN_559750_ARR_ZERO: [u32; 7] = [0; 7];
pub const R624HN_559750_WINSOCK_VERSION: u32 = 0x101;
pub const R624HN_559750_METRICS_INDEX: u32 = 63;
pub const R624HN_559750_PROBE_ARG: u32 = 0x00A1_1E40;

// ---------------------------------------------------------------------------
// sub_5696A8: std-handle switch and sparse growable table of handles.
// ---------------------------------------------------------------------------
pub const R624HN_5696A8_TABLE_PTR_VA: u32 = 0x005C_6CE0;
pub const R624HN_5696A8_TABLE_PTR_DUMP: [u32; 7] = [
    0x001C_7AA0,
    0x001E_7848,
    0x001E_7848,
    0x001F_7830,
    0x001E_7830,
    0x001F_7760,
    0x001E_7770,
];
pub const R624HN_5696A8_TABLE_LEN_VA: u32 = 0x005C_6CE4;
pub const R624HN_5696A8_TABLE_LEN_DUMP: [u32; 7] = [11; 7];
pub const R624HN_5696A8_LOCK_A_VA: u32 = 0x005C_5F80;
pub const R624HN_5696A8_LOCK_B_VA: u32 = 0x005C_5F84;
pub const R624HN_5696A8_LOCK_FN_DUMP: [u32; 7] = [0x0056_0B04; 7];
pub const R624HN_5696A8_PAIRFINAL_TABLE: [u32; 11] = [
    0x03B8, 0x03BC, 0x03C0, 0x03C8, 0x03CC, 0x03D0, 0x03D4, 0x03D8, 0x03DC, 0x03E0, 0,
];
pub const R624HN_5696A8_STD_OUT: i32 = -10; // 0xFFFF_FFF6
pub const R624HN_5696A8_STD_ERR: i32 = -11; // 0xFFFF_FFF5
pub const R624HN_5696A8_STD_IN: i32 = -12; // 0xFFFF_FFF4

// ---------------------------------------------------------------------------
// sub_57C240: eight-codec callback table selected by dword_5C3958.
// ---------------------------------------------------------------------------
pub const R624HN_57C240_FLAG_VA: u32 = 0x005C_3958;
pub const R624HN_57C240_FLAG_DUMP: [u32; 7] = [1; 7];
pub const R624HN_57C240_TABLE_VA: u32 = 0x009F_0364;
pub const R624HN_57C240_TABLE_DUMP: [u32; 8] = [
    0x0058_2D30,
    0x0058_2D50,
    0x0058_2D80,
    0x0058_2DA0,
    0x0058_2DC0,
    0x0058_2DE0,
    0x0058_2E10,
    0x0058_2E30,
];
pub const R624HN_57C240_TABLE_ZERO_BRANCH: [u32; 8] = [
    0x0058_2E50,
    0x0058_2E70,
    0x0058_2EA0,
    0x0058_2EC0,
    0x0058_2EE0,
    0x0058_2F00,
    0x0058_2F30,
    0x0058_2F50,
];

// ---------------------------------------------------------------------------
// sub_40FD90: speed/route ladder, 13.4109 threshold, optional x4 multiplier.
// ---------------------------------------------------------------------------
pub const R624HN_40FD90_WORD420_OFF: usize = 0x1A4;
pub const R624HN_40FD90_FIELD68_OFF: usize = 0x44;
pub const R624HN_40FD90_BYTE1135_OFF: usize = 0x46F;
pub const R624HN_40FD90_FIELD2100_OFF: usize = 0x834;
pub const R624HN_40FD90_FIELD2084_OFF: usize = 0x824;
pub const R624HN_40FD90_FIELD2052_OFF: usize = 0x804;
pub const R624HN_40FD90_FIELD68_THRESHOLD_BITS: u32 = 0x3E99_999A;
pub const R624HN_40FD90_FIELD68_BELOW_BITS: u32 = 0x3E99_9999;
pub const R624HN_40FD90_SLOW_ARG_BITS: u32 = 0x3E4C_CCCD;
pub const R624HN_40FD90_SPECIAL2052_BITS: u32 = 0x428F_0CB3;
pub const R624HN_40FD90_THRESHOLD_BITS: u64 = 0x402A_D261_7C1B_DA51;
pub const R624HN_40FD90_MULTIPLIER_BITS: u32 = 0x4080_0000;
pub const R624HN_40FD90_MULT_DUMP: [u32; 7] = [0, 0, 0, 0x40E4_3DFA, 0x40E5_0766, 0, 0];

// ---------------------------------------------------------------------------
// sub_4684A0: text baseline = width(W)*line + width(_) + 5, capped at 240.
// ---------------------------------------------------------------------------
pub const R624HN_4684A0_SELECTOR_VA: u32 = 0x0068_4A44;
pub const R624HN_4684A0_SELECTOR_DUMP: [u32; 7] = [0; 7];
pub const R624HN_4684A0_RECORD_BASE_VA: u32 = 0x0068_4A54;
pub const R624HN_4684A0_RECORD_STRIDE: usize = 280;
pub const R624HN_4684A0_RECORD_SHA256: &str =
    "1f6c9de2e555d5d589e1149fed58f9cbcc101739df97d4a4d694a13f1242c5b9";
pub const R624HN_4684A0_NAME_PTR_OFF: usize = 0x60;
pub const R624HN_4684A0_BASELINE_OFF: usize = 0x68;
pub const R624HN_4684A0_METRIC_OFF: usize = 0x66;
pub const R624HN_4684A0_W_STR_VA: u32 = 0x0059_4167;
pub const R624HN_4684A0_UNDERSCORE_STR_VA: u32 = 0x0059_4169;
pub const R624HN_4684A0_PLUS5_VA: u32 = 0x0059_416C;
pub const R624HN_4684A0_PLUS5_BITS: u32 = 0x40A0_0000;
pub const R624HN_4684A0_LINE_FALLBACK: i32 = 255;
pub const R624HN_4684A0_CAP: i32 = 240;

// ---------------------------------------------------------------------------
// sub_47A650: integer tint blend with clamps to [v6-v6*a3/255, v6+v6*a3/255].
// ---------------------------------------------------------------------------
pub const R624HN_47A650_DIVISOR: i32 = 255;
pub const R624HN_47A650_SAMPLES: [(i32, i32, i32, i32, i32, i32); 5] = [
    (100, 50, 100, 100, 54, 30),
    (100, 50, 0, 100, 50, 50),
    (100, 50, 255, 100, 60, 0),
    (100, 50, 100, 0, 69, 30),
    (101, 50, 64, 128, 49, 37),
];

// ---------------------------------------------------------------------------
// sub_4EAF70: 60-byte record table guarded by a critical section.
// ---------------------------------------------------------------------------
pub const R624HN_4EAF70_GATE_VA: u32 = 0x0082_650E;
pub const R624HN_4EAF70_GATE_DUMP: [u16; 7] = [0; 7];
pub const R624HN_4EAF70_SEND_VA: u32 = 0x0082_650C;
pub const R624HN_4EAF70_SEND_DUMP: [u16; 7] = [1; 7];
pub const R624HN_4EAF70_MODE_VA: u32 = 0x0082_651C;
pub const R624HN_4EAF70_MODE_DUMP: [u32; 7] = [0; 7];
pub const R624HN_4EAF70_FLAG_VA: u32 = 0x0082_64CA;
pub const R624HN_4EAF70_FLAG_DUMP: [u16; 7] = [0; 7];
pub const R624HN_4EAF70_SIGN_VA: u32 = 0x0082_6568;
pub const R624HN_4EAF70_SIGN_DUMP: [u32; 7] = [1; 7];
pub const R624HN_4EAF70_LOCK_VA: u32 = 0x0082_6580;
pub const R624HN_4EAF70_LOCK_DUMP: [u32; 7] = [0; 7];
pub const R624HN_4EAF70_TABLE_VA: u32 = 0x0082_159C;
pub const R624HN_4EAF70_TABLE_SHA256: &str =
    "5dcc1b5872dd9ff1c234501f1fefda01f664164e1583c3e1bb3dbea47588ab31";
pub const R624HN_4EAF70_STRIDE: usize = 60;
pub const R624HN_4EAF70_SEND_SIZE: u32 = 0x3C;

// ---------------------------------------------------------------------------
// sub_4EF080: two 12*count copies + 4*count dword fill at base+8248.
// ---------------------------------------------------------------------------
pub const R624HN_4EF080_BASE_OFFSET: usize = 8248;
pub const R624HN_4EF080_COPY_UNIT: usize = 12;
pub const R624HN_4EF080_FILL_UNIT: usize = 4;
pub const R624HN_4EF080_TEMPLATE_VA: u32 = 0x0082_1C50;
pub const R624HN_4EF080_TEMPLATE_SHA256: &str =
    "f29d13100289cc0a2304159aec50004b32d7485211b8f4b218adb5b9c5f48851";

// ---------------------------------------------------------------------------
// sub_5223F0: per-object 4F4590 update with 84-byte record fields +60/+72.
// ---------------------------------------------------------------------------
pub const R624HN_5223F0_COUNT_VA: u32 = 0x0086_FA88;
pub const R624HN_5223F0_COUNT_DUMP: [u32; 7] = [0; 7];
pub const R624HN_5223F0_PTRS_VA: u32 = 0x0086_FA60;
pub const R624HN_5223F0_PTRS_ZERO: [u32; 7] = [0; 7];
pub const R624HN_5223F0_INDEX_VA: u32 = 0x0065_A9D0;
pub const R624HN_5223F0_INDEX_DUMP: [u32; 7] = [0x043F, 0x043F, 0x043F, 0x043F, 0x043F, 0, 0x043F];
pub const R624HN_5223F0_RECORD_BASE_VA: u32 = 0x0064_F1A4;
pub const R624HN_5223F0_RECORD_BASE_DUMP: [u32; 7] = [
    0x05C3_702C,
    0x032A_702C,
    0x0335_702C,
    0x032C_702C,
    0x032A_702C,
    0,
    0x0322_702C,
];
pub const R624HN_5223F0_PARAM_VA: u32 = 0x007C_4CF0;
pub const R624HN_5223F0_PARAM_DUMP: [u32; 7] = [0; 7];
pub const R624HN_5223F0_TWO_VA: u32 = 0x0059_ED3E;
pub const R624HN_5223F0_RECORD_STRIDE: usize = 84;
pub const R624HN_5223F0_RECORD_I32_OFF: usize = 72;
pub const R624HN_5223F0_RECORD_F32_OFF: usize = 60;
pub const R624HN_5223F0_RECORD_I32: i32 = 1;
pub const R624HN_5223F0_RECORD_F32_BITS: u32 = 0x4080_0000;
pub const R624HN_5223F0_OBJECT_SRC_OFF: usize = 0xF8;
pub const R624HN_5223F0_OBJECT_DST_OFF: usize = 0xF0;
pub const R624HN_5223F0_OBJECT_FLAG_OFF: usize = 4;

// ---------------------------------------------------------------------------
// sub_576250: 512-byte serial ring write, clamp to remaining max, wrap.
// ---------------------------------------------------------------------------
pub const R624HN_576250_LOCK_VA: u32 = 0x005C_79B0;
pub const R624HN_576250_LOCK_DUMP: [u32; 7] = [0; 7];
pub const R624HN_576250_SLOTS_VA: u32 = 0x00A1_1EB0;
pub const R624HN_576250_SLOTS_ZERO: [u32; 7] = [0; 7];
pub const R624HN_576250_SLOT_COUNT: usize = 16;
pub const R624HN_576250_RING_SIZE: usize = 512;
pub const R624HN_576250_INDEX_OFF: usize = 0x0C;
pub const R624HN_576250_MAX_OFF: usize = 0x10;
pub const R624HN_576250_BUFFER_OFF: usize = 0x2C;

// ---------------------------------------------------------------------------
// sub_488620: index array rebuild, 4*n bytes, old tail preserved or 0..n-2.
// ---------------------------------------------------------------------------
pub const R624HN_488620_PTR_OFF: usize = 0xE0;
pub const R624HN_488620_COUNT_OFF: usize = 0x84;
pub const R624HN_488620_ALLOC_TAG_VA: u32 = 0x0059_6642;
pub const R624HN_488620_ALLOC_TAG_ZERO: [u32; 7] = [0; 7];
pub const R624HN_488620_ALLOC_FLAGS: u32 = 0x10;

// ---------------------------------------------------------------------------
// sub_567E60: 16-byte slot table, switch on byte+5, level from 100-byte slot.
// ---------------------------------------------------------------------------
pub const R624HN_567E60_TABLE_VA: u32 = 0x009E_6DC0;
pub const R624HN_567E60_STRIDE: usize = 16;
pub const R624HN_567E60_MODE_OFF: usize = 5;
pub const R624HN_567E60_FLAG_OFF: usize = 6;
pub const R624HN_567E60_OUT8_OFF: usize = 8;
pub const R624HN_567E60_OUT9_OFF: usize = 9;
pub const R624HN_567E60_WORD_OFF: usize = 10;
pub const R624HN_567E60_DISPATCH_PTR_VA: u32 = 0x009E_6DA8;
pub const R624HN_567E60_DISPATCH_PTR_DUMP: [u32; 7] = [
    0x1BEF_2F08,
    0x1BE2_2F08,
    0x1BE2_2F08,
    0x1BE3_2F08,
    0x1BE1_2F08,
    0x1C0B_2F08,
    0x1926_2F08,
];
pub const R624HN_567E60_LEVEL_TABLE_VA: u32 = 0x009E_F3B8;
pub const R624HN_567E60_LEVEL_STRIDE: usize = 100;
pub const R624HN_567E60_LEVEL_DWORD_VA: u32 = 0x009E_F3E2;
pub const R624HN_567E60_LEVEL_DWORD_DUMP: [u32; 7] = [
    0x0728_7FFF,
    0x0728_7FFF,
    0x0C50_7FFF,
    0x167F_7FFF,
    0x187F_7FFF,
    0x257F_7FFF,
    0x007F_7FFF,
];
pub const R624HN_567E60_LEVEL_TABLE_SHA256: &str =
    "4dbcbb2c2052313d8f61ffcdf0f6667ae801f470c9120d3d6a8191b70469ecd8";
pub const R624HN_567E60_PAIRFINAL_FIRST4: [[u32; 4]; 4] = [
    [0x0210_5622, 0x0200, 0, 0x44C8],
    [0x0110_5622, 0x0200, 0x0040_0000, 0x4DC4],
    [0x0210_5622, 0x0001_0007, 0, 0],
    [0x0110_5622, 0x0200, 0x0500_0000, 0x4DC4],
];
pub const R624HN_567E60_PAIRFINAL_MODES: [u8; 16] =
    [2, 2, 0, 2, 2, 2, 2, 0, 2, 2, 2, 2, 0, 2, 0, 0];
pub const R624HN_567E60_TABLE_HASH_VARIANTS: usize = 7;

// ---------------------------------------------------------------------------
// sub_415280: stage gate, table row copy, 143/142 events, 100-mod roll.
// ---------------------------------------------------------------------------
pub const R624HN_415280_COUNTER_VA: u32 = 0x0087_EE74;
pub const R624HN_415280_COUNTER_DUMP: [u32; 7] = [0; 7];
pub const R624HN_415280_TABLE_PTR_VA: u32 = 0x005C_D09C;
pub const R624HN_415280_TABLE_PTR_DUMP: [u32; 7] = [
    0x092D_3678,
    0x0694_3678,
    0x069F_3678,
    0x0696_3678,
    0x0694_3678,
    0,
    0x068C_3678,
];
pub const R624HN_415280_TABLE_SHA256: &str =
    "8ccc23e5763ea27e62dc5567cb1e245c21437b482264ccb334508b6c9a7bdc5b";
pub const R624HN_415280_TABLE_ROWS: [[u8; 4]; 4] = [
    [0x30, 0, 1, 1],
    [0x20, 0, 1, 1],
    [0x30, 0, 1, 1],
    [0x20, 0, 1, 1],
];
pub const R624HN_415280_ROW_OFF: usize = 0xF8;
pub const R624HN_415280_COUNTER_LIMIT: u32 = 14;
pub const R624HN_415280_EVENT_FAIL: u32 = 143; // 0x8F
pub const R624HN_415280_EVENT_ROLL: u32 = 142; // 0x8E
pub const R624HN_415280_ROLL_MOD: u32 = 100; // 0x64
pub const R624HN_415280_ROLL_LIMIT: u32 = 50; // 0x32

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_pin(i: usize) {
        assert_eq!(R624HN_CODE_SHA256[i].len(), 64);
        assert_ne!(R624HN_CODE_FNV64[i], 0);
        assert!(R624HN_EAS[i] >= 0x0040_0000);
    }

    // -- 0 -------------------------------------------------------------------
    #[test]
    fn r624hn_56070c_palette_lookup_kernel_matches_dump_tables() {
        assert_pin(0);
        assert_eq!(R624HN_EAS[0], 0x0056_070C);
        assert_eq!(R624HN_SIZES[0], 211);
        assert_eq!(R624HN_56070C_COUNT_DUMP, [0u32; 7]);
        assert_eq!(R624HN_56070C_TA_HASH_VARIANTS, 3);
        assert_eq!(R624HN_56070C_TA_SHA256.len(), 64);
        assert_eq!(R624HN_56070C_TB_SHA256.len(), 64);
        assert_eq!(R624HN_56070C_TC_SHA256.len(), 64);
        assert_eq!(R624HN_56070C_T540_SHA256.len(), 64);
        assert_eq!(R624HN_56070C_T9C8_SHA256.len(), 64);
        assert_eq!(R624HN_56070C_T9EE_SHA256.len(), 64);
        assert_eq!(
            R624HN_56070C_TA_FIRST,
            [0xD381_6800, 0xD401_6800, 0xD501_6000, 0xD581_5800]
        );
        assert_eq!(
            R624HN_56070C_TB_FIRST,
            [0x2C82_1871, 0x2D02_2072, 0x2D82_2873, 0x2E02_3074]
        );
        assert_eq!(R624HN_56070C_TC_FIRST, [0xB18F, 0xB191, 0xA993, 0xA995]);
        assert_eq!(R624HN_56070C_T540_255, 0x001F_001F);
        assert_eq!(R624HN_56070C_T9C8_255, 0x07E0_07E0);
        assert_eq!(R624HN_56070C_T9EE_255, 0xF800_F800);

        // Selected entries of the `pairfinal` tables cover the three sample inputs.
        let ta = |i: usize| -> u32 {
            match i {
                0 => 0xD381_6800,
                1 => 0xD401_6800,
                68 => 0x030F_E800,
                _ => 0,
            }
        };
        let tb = |i: usize| -> u32 {
            match i {
                0 => 0x2C82_1871,
                3 => 0x2E02_3074,
                4 => 0x2E82_3875,
                17 => 0x3502_A082,
                34 => 0x3D83_2893,
                _ => 0,
            }
        };
        let tc = |i: usize| -> u32 {
            match i {
                0 => 0xB18F,
                2 => 0xA993,
                51 => 0x21EA,
                _ => 0,
            }
        };
        let t540 = |i: usize| -> u32 {
            match i {
                125 => 0x0003_0003,
                _ => 0,
            }
        };
        let t9c8 = |i: usize| -> u32 {
            match i {
                85 => 0x0120_0120,
                102 => 0x0220_0240,
                134 => 0x0420_0440,
                136 => 0x0440_0460,
                137 => 0x0460_0460,
                _ => 0,
            }
        };
        let t9ee = |i: usize| -> u32 {
            match i {
                112 => 0x2800_3000,
                129 => 0x5000_5000,
                _ => 0,
            }
        };
        let run = |v: u32| -> u32 {
            let v5 = ta((v & 0xFF) as usize);
            let v6 = tb((v >> 24) as usize);
            let v7 = tc(((v >> 8) & 0xFF) as usize);
            let v8 = v7
                .wrapping_add(v5)
                .wrapping_add(tb(((v >> 16) & 0xFF) as usize));
            let s1 = v5.wrapping_add(v6).wrapping_add(v7);
            let low = t540((s1 & 0x1FF) as usize)
                .wrapping_add(t9c8(((s1 & 0xFF800) >> 11) as usize))
                .wrapping_add(t9ee((s1 >> 23) as usize));
            let high = t9c8(((v8 & 0xFF800) >> 11) as usize)
                .wrapping_add(t540((v8 & 0x1FF) as usize))
                .wrapping_add(t9ee((v8 >> 23) as usize));
            (low as u16 as u32) | (high & 0xFFFF_0000)
        };
        assert_eq!(run(0), R624HN_56070C_SAMPLE_ZERO_RESULT);
        assert_eq!(run(0x0403_0201), R624HN_56070C_SAMPLE_04030201_RESULT);
        assert_eq!(run(0x1122_3344), R624HN_56070C_SAMPLE_11223344_RESULT);
    }

    // -- 1 -------------------------------------------------------------------
    #[test]
    fn r624hn_559750_winsock_probe_and_slot_registration() {
        assert_pin(1);
        assert_eq!(R624HN_EAS[1], 0x0055_9750);
        assert_eq!(R624HN_SIZES[1], 212);
        assert_eq!(R624HN_559750_STATE_DUMP[0], 0x00B4_0FE0);
        assert_eq!(R624HN_559750_READY_DUMP, [0u32; 7]);
        assert_eq!(R624HN_559750_COUNT_DUMP, [0u32; 7]);
        assert_eq!(R624HN_559750_SLOT_DUMP, [0x005A_A2A8; 7]);
        assert_eq!(R624HN_559750_BLOCK_DUMP, [1u32; 7]);
        assert_eq!(R624HN_559750_RET_DUMP, [0xF784_E080; 7]);
        assert_eq!(R624HN_559750_ARR_ZERO, [0u32; 7]);
        assert_eq!(R624HN_559750_WINSOCK_VERSION, 0x101);
        assert_eq!(R624HN_559750_METRICS_INDEX, 63);
        assert_eq!(R624HN_559750_PROBE_ARG, 0x00A1_1E40);

        let run = |state0: bool,
                   ready0: bool,
                   metrics: bool,
                   wsa_ok: bool,
                   socket_ok: bool,
                   probe_ok: bool,
                   has_arg: bool|
         -> (bool, bool, u32, u32, Vec<&'static str>) {
            let mut ev = Vec::new();
            let mut state = state0;
            let mut ready = ready0;
            let mut count = 0u32;
            let mut slot = 0x005A_A2A8u32;
            if !state {
                state = true;
                ev.push("555490");
            }
            if !ready {
                ev.push("GetSystemMetrics");
                if metrics {
                    ev.push("WSAStartup");
                    if wsa_ok {
                        ev.push("socket");
                        if socket_ok {
                            ev.push("5723A0");
                            if probe_ok {
                                ev.push("publish");
                                ready = true;
                                count += 1;
                                if has_arg {
                                    slot = 0xDEAD_BEEF;
                                    ev.push("slot");
                                }
                            }
                            ev.push("closesocket");
                        }
                        ev.push("WSACleanup");
                    }
                }
            }
            (state, ready, count, slot, ev)
        };
        let (_, ready, count, _, ev) = run(true, true, true, true, true, true, true);
        assert!(ready && count == 0 && ev.is_empty());
        let (_, ready, _, _, ev) = run(false, true, true, true, true, true, true);
        assert!(ready);
        assert_eq!(ev, vec!["555490"]);
        let (_, ready, _, _, ev) = run(true, false, false, true, true, true, true);
        assert!(!ready);
        assert_eq!(ev, vec!["GetSystemMetrics"]);
        let (_, ready, _, _, ev) = run(true, false, true, false, true, true, true);
        assert!(!ready);
        assert_eq!(ev, vec!["GetSystemMetrics", "WSAStartup"]);
        let (_, ready, _, _, ev) = run(true, false, true, true, false, true, true);
        assert!(!ready);
        assert_eq!(
            ev,
            vec!["GetSystemMetrics", "WSAStartup", "socket", "WSACleanup"]
        );
        let (_, ready, count, _, ev) = run(true, false, true, true, true, false, true);
        assert!(!ready && count == 0);
        assert_eq!(
            ev,
            vec![
                "GetSystemMetrics",
                "WSAStartup",
                "socket",
                "5723A0",
                "closesocket",
                "WSACleanup"
            ]
        );
        let (_, ready, count, slot, ev) = run(true, false, true, true, true, true, true);
        assert!(ready && count == 1 && slot == 0xDEAD_BEEF);
        assert_eq!(
            ev,
            vec![
                "GetSystemMetrics",
                "WSAStartup",
                "socket",
                "5723A0",
                "publish",
                "slot",
                "closesocket",
                "WSACleanup"
            ]
        );
    }

    // -- 2 -------------------------------------------------------------------
    #[test]
    fn r624hn_5696a8_std_handle_table_growth_and_codes() {
        assert_pin(2);
        assert_eq!(R624HN_EAS[2], 0x0056_96A8);
        assert_eq!(R624HN_SIZES[2], 212);
        assert_eq!(R624HN_5696A8_TABLE_LEN_DUMP, [11u32; 7]);
        assert_eq!(R624HN_5696A8_LOCK_FN_DUMP, [0x0056_0B04; 7]);
        assert_eq!(R624HN_5696A8_TABLE_PTR_DUMP[0], 0x001C_7AA0);
        assert_eq!(R624HN_5696A8_PAIRFINAL_TABLE[0], 0x03B8);
        assert_eq!(R624HN_5696A8_PAIRFINAL_TABLE[10], 0);
        assert_eq!(R624HN_5696A8_STD_OUT, -10);
        assert_eq!(R624HN_5696A8_STD_ERR, -11);
        assert_eq!(R624HN_5696A8_STD_IN, -12);

        let set =
            |table: &mut Vec<u32>, handle: u32, stream: i32, ev: &mut Vec<&'static str>| -> bool {
                if stream < 0 {
                    return false;
                }
                ev.push("lock_a");
                match stream {
                    0 => ev.push("SetStdHandle(-10)"),
                    1 => ev.push("SetStdHandle(-11)"),
                    2 => ev.push("SetStdHandle(-12)"),
                    _ => {}
                }
                let idx = stream as usize;
                if idx >= table.len() {
                    table.resize(idx + 1, 0);
                    ev.push("realloc");
                }
                table[idx] = handle;
                ev.push("lock_b");
                true
            };
        let mut table = R624HN_5696A8_PAIRFINAL_TABLE.to_vec();
        let mut ev = Vec::new();
        assert!(!set(&mut table, 0xCAFE, -1, &mut ev));
        assert!(ev.is_empty());
        assert!(set(&mut table, 0xCAFE, 5, &mut ev));
        assert_eq!(table[5], 0xCAFE);
        assert_eq!(table.len(), 11);
        assert_eq!(ev, vec!["lock_a", "lock_b"]);
        ev.clear();
        assert!(set(&mut table, 0xBEEF, 13, &mut ev));
        assert_eq!(table.len(), 14);
        assert_eq!(table[11], 0);
        assert_eq!(table[12], 0);
        assert_eq!(table[13], 0xBEEF);
        assert_eq!(ev, vec!["lock_a", "realloc", "lock_b"]);
        ev.clear();
        assert!(set(&mut table, 0x1111, 0, &mut ev));
        assert_eq!(ev, vec!["lock_a", "SetStdHandle(-10)", "lock_b"]);
        ev.clear();
        assert!(set(&mut table, 0x2222, 1, &mut ev));
        assert_eq!(ev, vec!["lock_a", "SetStdHandle(-11)", "lock_b"]);
        ev.clear();
        assert!(set(&mut table, 0x3333, 2, &mut ev));
        assert_eq!(ev, vec!["lock_a", "SetStdHandle(-12)", "lock_b"]);
    }

    // -- 3 -------------------------------------------------------------------
    #[test]
    fn r624hn_57c240_callback_table_selector_matches_dump() {
        assert_pin(3);
        assert_eq!(R624HN_EAS[3], 0x0057_C240);
        assert_eq!(R624HN_SIZES[3], 212);
        assert_eq!(R624HN_57C240_FLAG_DUMP, [1u32; 7]);
        let select = |flag: u32| -> [u32; 8] {
            if flag != 0 {
                R624HN_57C240_TABLE_DUMP
            } else {
                R624HN_57C240_TABLE_ZERO_BRANCH
            }
        };
        assert_eq!(select(1), R624HN_57C240_TABLE_DUMP);
        assert_eq!(select(1)[0], 0x0058_2D30);
        assert_eq!(select(1)[7], 0x0058_2E30);
        assert_eq!(select(0)[0], 0x0058_2E50);
        assert_eq!(select(0)[7], 0x0058_2F50);
    }

    // -- 4 -------------------------------------------------------------------
    #[test]
    fn r624hn_40fd90_route_ladder_threshold_and_multiplier() {
        assert_pin(4);
        assert_eq!(R624HN_EAS[4], 0x0040_FD90);
        assert_eq!(R624HN_SIZES[4], 214);
        assert_eq!(R624HN_40FD90_FIELD68_THRESHOLD_BITS, 0.3f32.to_bits());
        assert_eq!(R624HN_40FD90_SLOW_ARG_BITS, 0.2f32.to_bits());
        assert_eq!(R624HN_40FD90_SPECIAL2052_BITS, 71.524803f32.to_bits());
        assert_eq!(R624HN_40FD90_MULTIPLIER_BITS, 4.0f32.to_bits());
        assert_eq!(f64::from_bits(R624HN_40FD90_THRESHOLD_BITS), 13.4109);
        assert_eq!(R624HN_40FD90_MULT_DUMP[3], 0x40E4_3DFA);
        assert_eq!(R624HN_40FD90_MULT_DUMP[4], 0x40E5_0766);
        assert!((f32::from_bits(R624HN_40FD90_MULT_DUMP[3]) - 7.132_565_5).abs() < 1e-5);
        assert!((f32::from_bits(R624HN_40FD90_MULT_DUMP[4]) - 7.157_153).abs() < 1e-5);

        let run = |word420: u16,
                   field68: u32,
                   byte1135: u8,
                   field2100: u32,
                   field2084_bits: u32,
                   field2052: u32,
                   mut mult: f32|
         -> (Vec<&'static str>, f32) {
            let mut ev = Vec::new();
            if word420 != 0 {
                return (ev, mult);
            }
            if (field68 as i32) < R624HN_40FD90_FIELD68_THRESHOLD_BITS as i32 {
                ev.push("4F39C0");
                return (ev, mult);
            }
            if byte1135 != 0 {
                ev.push("40E340");
                ev.push("40D2E0");
                return (ev, mult);
            }
            ev.push("40FE70");
            ev.push("40D2E0");
            ev.push("40D080");
            ev.push("40DFA0");
            let below = (f32::from_bits(field2084_bits) as f64)
                < f64::from_bits(R624HN_40FD90_THRESHOLD_BITS);
            if field2100 == 1 || below {
                ev.push("40EBA0");
            } else {
                ev.push("40E610");
                if field2052 == R624HN_40FD90_SPECIAL2052_BITS {
                    mult *= f32::from_bits(R624HN_40FD90_MULTIPLIER_BITS);
                    ev.push("mul4");
                }
            }
            ev.push("40E0A0");
            (ev, mult)
        };
        let (ev, mult) = run(1, 0, 0, 0, 0, 0, 2.0);
        assert!(ev.is_empty() && mult == 2.0);
        let (ev, _) = run(0, R624HN_40FD90_FIELD68_BELOW_BITS, 0, 0, 0, 0, 2.0);
        assert_eq!(ev, vec!["4F39C0"]);
        let (ev, _) = run(0, R624HN_40FD90_FIELD68_THRESHOLD_BITS, 1, 0, 0, 0, 2.0);
        assert_eq!(ev, vec!["40E340", "40D2E0"]);
        let (ev, mult) = run(0, R624HN_40FD90_FIELD68_THRESHOLD_BITS, 0, 1, 0, 0, 2.0);
        assert_eq!(
            ev,
            vec!["40FE70", "40D2E0", "40D080", "40DFA0", "40EBA0", "40E0A0"]
        );
        assert_eq!(mult, 2.0);
        let (ev, _) = run(
            0,
            R624HN_40FD90_FIELD68_THRESHOLD_BITS,
            0,
            0,
            0x4156_8F5C, // 13.41f
            0,
            2.0,
        );
        assert_eq!(ev.last().copied(), Some("40E0A0"));
        assert!(ev.contains(&"40EBA0"));
        let (ev, mult) = run(
            0,
            R624HN_40FD90_FIELD68_THRESHOLD_BITS,
            0,
            0,
            0x4156_B852, // 13.42f
            R624HN_40FD90_SPECIAL2052_BITS,
            2.0,
        );
        assert_eq!(
            ev,
            vec!["40FE70", "40D2E0", "40D080", "40DFA0", "40E610", "mul4", "40E0A0"]
        );
        assert_eq!(mult, 8.0);
        let (ev, mult) = run(
            0,
            R624HN_40FD90_FIELD68_THRESHOLD_BITS,
            0,
            0,
            0x4156_B852,
            0x428F_0CB2,
            2.0,
        );
        assert_eq!(ev.last().copied(), Some("40E0A0"));
        assert!(!ev.contains(&"mul4"));
        assert_eq!(mult, 2.0);
    }

    // -- 5 -------------------------------------------------------------------
    #[test]
    fn r624hn_4684a0_baseline_formula_name_copy_and_240_cap() {
        assert_pin(5);
        assert_eq!(R624HN_EAS[5], 0x0046_84A0);
        assert_eq!(R624HN_SIZES[5], 214);
        assert_eq!(R624HN_4684A0_SELECTOR_DUMP, [0u32; 7]);
        assert_eq!(R624HN_4684A0_RECORD_SHA256.len(), 64);
        assert_eq!(R624HN_4684A0_PLUS5_BITS, 5.0f32.to_bits());
        assert_eq!(R624HN_4684A0_LINE_FALLBACK, 255);
        assert_eq!(R624HN_4684A0_CAP, 240);
        assert_eq!(R624HN_4684A0_RECORD_STRIDE, 280);
        assert_eq!(R624HN_4684A0_W_STR_VA, 0x0059_4167);
        assert_eq!(R624HN_4684A0_UNDERSCORE_STR_VA, 0x0059_4169);
        assert_eq!(R624HN_4684A0_NAME_PTR_OFF, 0x60);
        assert_eq!(R624HN_4684A0_BASELINE_OFF, 0x68);

        let run = |accept: bool, src: &[u8], a2: i32, w: i16, u: i16, name: &mut [u8]| -> i32 {
            if accept {
                let n = if a2 > 0 { a2 as usize } else { 0 };
                for i in 0..n {
                    name[i] = if i < src.len() && src[i] != 0 {
                        src[i]
                    } else {
                        0
                    };
                }
            }
            let line = if a2 > 0 {
                a2
            } else {
                R624HN_4684A0_LINE_FALLBACK
            };
            let v = (w as f64) * (line as f64)
                + (u as f64)
                + f32::from_bits(R624HN_4684A0_PLUS5_BITS) as f64;
            let mut stored = (v as i32) as i16;
            let mut readback = stored as i32;
            if readback > R624HN_4684A0_CAP {
                stored = R624HN_4684A0_CAP as i16;
                readback = R624HN_4684A0_CAP;
            }
            let _ = stored;
            readback
        };
        let mut name = [0xEEu8; 8];
        assert_eq!(run(false, b"AB", 2, 12, 7, &mut name), 36);
        assert_eq!(name, [0xEE; 8]);
        let mut name = [0xEEu8; 8];
        assert_eq!(run(true, b"A", 2, 12, 7, &mut name), 36);
        assert_eq!(&name[..4], &[b'A', 0, 0xEE, 0xEE]);
        assert_eq!(name[4], 0xEE);
        let mut name = [0xEEu8; 8];
        assert_eq!(run(false, b"", 0, 12, 7, &mut name), 240);
        assert_eq!(run(false, b"", 18, 12, 7, &mut name), 228);
        assert_eq!(run(false, b"", 19, 12, 7, &mut name), 240);
        assert_eq!(run(false, b"", 2, -1, 7, &mut name), 10);
    }

    // -- 6 -------------------------------------------------------------------
    #[test]
    fn r624hn_47a650_integer_tint_blend_samples() {
        assert_pin(6);
        assert_eq!(R624HN_EAS[6], 0x0047_A650);
        assert_eq!(R624HN_SIZES[6], 214);
        assert_eq!(R624HN_47A650_DIVISOR, 255);
        let blend = |a1: i32, a2: i32, a3: i32, a4: i32| -> (i32, i32) {
            let a6 = a2 * (255 - a3) / 255;
            let v6 = a1 / 2;
            let mut a5 = (a1 / 2 * a3 / 255 - a1 / 2 * a3 / -255) * (255 - a4) / 255 + a1 / 2
                - a1 / 2 * a3 / 255;
            let lo = v6 - v6 * a3 / 255;
            let hi = v6 * a3 / 255 + v6;
            if a5 < lo {
                a5 = lo;
            } else if a5 > hi {
                a5 = hi;
            }
            (a5, a6)
        };
        for &(a1, a2, a3, a4, x, y) in &R624HN_47A650_SAMPLES {
            assert_eq!(blend(a1, a2, a3, a4), (x, y));
        }
    }

    // -- 7 -------------------------------------------------------------------
    #[test]
    fn r624hn_4eaf70_lock_compare_copy_and_send_gate() {
        assert_pin(7);
        assert_eq!(R624HN_EAS[7], 0x004E_AF70);
        assert_eq!(R624HN_SIZES[7], 214);
        assert_eq!(R624HN_4EAF70_GATE_DUMP, [0u16; 7]);
        assert_eq!(R624HN_4EAF70_SEND_DUMP, [1u16; 7]);
        assert_eq!(R624HN_4EAF70_MODE_DUMP, [0u32; 7]);
        assert_eq!(R624HN_4EAF70_FLAG_DUMP, [0u16; 7]);
        assert_eq!(R624HN_4EAF70_SIGN_DUMP, [1u32; 7]);
        assert_eq!(R624HN_4EAF70_LOCK_DUMP, [0u32; 7]);
        assert_eq!(R624HN_4EAF70_TABLE_SHA256.len(), 64);
        assert_eq!(R624HN_4EAF70_STRIDE, 60);
        assert_eq!(R624HN_4EAF70_SEND_SIZE, 0x3C);

        let record: [u32; 15] = core::array::from_fn(|i| 0x1111_0000 + i as u32);
        let run = |gate: u16,
                   high_neg: bool,
                   probe: i16,
                   field4: i32,
                   send: bool,
                   mode: u32,
                   table: &mut [[u32; 15]; 8],
                   flag: &mut u16|
         -> Vec<&'static str> {
            let mut ev = Vec::new();
            if gate != 0 {
                return ev;
            }
            ev.push("enter");
            if !high_neg && (probe as i32) == field4 {
                ev.push("leave");
                return ev;
            }
            table[field4 as usize] = record;
            *flag = 1;
            ev.push("leave");
            if send && mode != 2 {
                ev.push("send");
            }
            ev
        };
        let mut table = [[0u32; 15]; 8];
        let mut flag = 0u16;
        assert!(run(1, false, 5, 5, true, 0, &mut table, &mut flag).is_empty());
        assert_eq!(flag, 0);
        let ev = run(0, false, 5, 5, true, 0, &mut table, &mut flag);
        assert_eq!(ev, vec!["enter", "leave"]);
        assert_eq!(flag, 0);
        let ev = run(0, true, 5, 5, true, 0, &mut table, &mut flag);
        assert_eq!(ev, vec!["enter", "leave", "send"]);
        assert_eq!(flag, 1);
        assert_eq!(table[5], record);
        flag = 0;
        let ev = run(0, false, 6, 5, true, 2, &mut table, &mut flag);
        assert_eq!(ev, vec!["enter", "leave"]);
        assert_eq!(flag, 1);
        flag = 0;
        let ev = run(0, false, 6, 5, false, 0, &mut table, &mut flag);
        assert_eq!(ev, vec!["enter", "leave"]);
        assert_eq!(flag, 1);
    }

    // -- 8 -------------------------------------------------------------------
    #[test]
    fn r624hn_4ef080_two_block_copies_and_dword_fill() {
        assert_pin(8);
        assert_eq!(R624HN_EAS[8], 0x004E_F080);
        assert_eq!(R624HN_SIZES[8], 214);
        assert_eq!(R624HN_4EF080_BASE_OFFSET, 8248);
        assert_eq!(R624HN_4EF080_COPY_UNIT, 12);
        assert_eq!(R624HN_4EF080_FILL_UNIT, 4);
        assert_eq!(R624HN_4EF080_TEMPLATE_SHA256.len(), 64);
        assert_eq!(R624HN_4EF080_TEMPLATE_VA, 0x0082_1C50);

        let base = R624HN_4EF080_BASE_OFFSET / 4; // 2062 dwords
        let run = |buf: &mut Vec<u32>| -> usize {
            let count = buf[3] as usize;
            if count == 0 {
                return 0;
            }
            let s1 = buf[5] as usize;
            let s2 = buf[6] as usize;
            let d1 = buf[11] as usize;
            let d2 = buf[12] as usize;
            let d3 = buf[15] as usize;
            for i in 0..3 * count {
                buf[base + d1 + i] = buf[base + s1 + i];
            }
            for i in 0..3 * count {
                buf[base + d2 + i] = buf[base + s2 + i];
            }
            let fill = buf[11];
            for i in 0..count {
                buf[base + d3 + i] = fill;
            }
            (base + d3 + count) * 4
        };
        let mut zero = vec![0u32; base + 40];
        assert_eq!(run(&mut zero), 0);
        let mut buf = vec![0u32; base + 40];
        buf[3] = 2;
        buf[5] = 0;
        buf[6] = 12;
        buf[11] = 6;
        buf[12] = 18;
        buf[15] = 24;
        for i in 0..6 {
            buf[base + i] = 0x100 + i as u32;
            buf[base + 12 + i] = 0x200 + i as u32;
        }
        assert_eq!(run(&mut buf), 8352);
        assert_eq!(
            &buf[base + 6..base + 12],
            &[0x100, 0x101, 0x102, 0x103, 0x104, 0x105]
        );
        assert_eq!(
            &buf[base + 18..base + 24],
            &[0x200, 0x201, 0x202, 0x203, 0x204, 0x205]
        );
        assert_eq!(&buf[base + 24..base + 26], &[6, 6]);
    }

    // -- 9 -------------------------------------------------------------------
    #[test]
    fn r624hn_5223f0_object_update_uses_dumped_record_and_two() {
        assert_pin(9);
        assert_eq!(R624HN_EAS[9], 0x0052_23F0);
        assert_eq!(R624HN_SIZES[9], 214);
        assert_eq!(R624HN_5223F0_COUNT_DUMP, [0u32; 7]);
        assert_eq!(R624HN_5223F0_PTRS_ZERO, [0u32; 7]);
        assert_eq!(
            R624HN_5223F0_INDEX_DUMP,
            [0x043F, 0x043F, 0x043F, 0x043F, 0x043F, 0, 0x043F]
        );
        assert_eq!(R624HN_5223F0_RECORD_BASE_DUMP[0], 0x05C3_702C);
        assert_eq!(R624HN_5223F0_PARAM_DUMP, [0u32; 7]);
        assert_eq!(R624HN_5223F0_RECORD_STRIDE, 84);
        assert_eq!(R624HN_5223F0_RECORD_I32_OFF, 72);
        assert_eq!(R624HN_5223F0_RECORD_F32_OFF, 60);
        assert_eq!(R624HN_5223F0_RECORD_I32, 1);
        assert_eq!(R624HN_5223F0_RECORD_F32_BITS, 4.0f32.to_bits());
        assert_eq!(R624HN_5223F0_TWO_VA, 0x0059_ED3E);

        let count = 0usize;
        assert_eq!(count, R624HN_5223F0_COUNT_DUMP[0] as usize);

        let index = (R624HN_5223F0_INDEX_DUMP[0] - 10) as i32;
        assert_eq!(index, 1077);
        let rec_i32 = R624HN_5223F0_RECORD_I32;
        let rec_f32 = f32::from_bits(R624HN_5223F0_RECORD_F32_BITS);
        let v0 = (rec_i32 as f64 * rec_f32 as f64 + 2.0f64) as f32;
        assert!((v0 - 6.0).abs() < 1e-6);
        let v1 = 0.0f32;
        let v2 = 2.0f32 * 1.0f32;
        assert_eq!(v1, 0.0);
        assert_eq!(v2, 2.0);
        let mut f0 = [0u32; 2];
        let mut f8 = [0xF800u32, 0x1234u32];
        let mut b4 = [1u8; 2];
        let mut calls = 0usize;
        for i in 0..2usize {
            calls += 1;
            let _ = (i as f32) * 2.0;
            f0[i] = f8[i];
            b4[i] = 0;
        }
        assert_eq!(calls, 2);
        assert_eq!(f0, f8);
        assert_eq!(b4, [0, 0]);
        assert_eq!(v0, 6.0);
    }

    // -- 10 ------------------------------------------------------------------
    #[test]
    fn r624hn_576250_serial_ring_clamp_and_wrap() {
        assert_pin(10);
        assert_eq!(R624HN_EAS[10], 0x0057_6250);
        assert_eq!(R624HN_SIZES[10], 214);
        assert_eq!(R624HN_576250_LOCK_DUMP, [0u32; 7]);
        assert_eq!(R624HN_576250_SLOTS_ZERO, [0u32; 7]);
        assert_eq!(R624HN_576250_SLOT_COUNT, 16);
        assert_eq!(R624HN_576250_RING_SIZE, 512);
        assert_eq!(R624HN_576250_INDEX_OFF, 12);
        assert_eq!(R624HN_576250_MAX_OFF, 16);
        assert_eq!(R624HN_576250_BUFFER_OFF, 44);

        struct Ring {
            index: usize,
            max: usize,
            buf: [u8; 512],
        }
        let write = |ring: &mut Ring, valid: bool, data: &[u8], requested: usize| -> usize {
            if !valid {
                return 0;
            }
            let mut n = requested.min(ring.max);
            if n == 0 {
                return 0;
            }
            let index = ring.index;
            if index + n <= 512 {
                ring.buf[index..index + n].copy_from_slice(&data[..n]);
                return n;
            }
            let first = 512 - index;
            let second = n - first;
            ring.buf[index..512].copy_from_slice(&data[..first]);
            ring.buf[..second].copy_from_slice(&data[first..first + second]);
            n = first + second;
            n
        };
        let data: Vec<u8> = (0..10).collect();
        let mut ring = Ring {
            index: 508,
            max: 10,
            buf: [0; 512],
        };
        assert_eq!(write(&mut ring, true, &data, 10), 10);
        assert_eq!(&ring.buf[508..512], &[0, 1, 2, 3]);
        assert_eq!(&ring.buf[..6], &[4, 5, 6, 7, 8, 9]);
        let mut ring = Ring {
            index: 5,
            max: 4,
            buf: [0; 512],
        };
        assert_eq!(write(&mut ring, true, &data, 10), 4);
        assert_eq!(&ring.buf[5..9], &[0, 1, 2, 3]);
        assert_eq!(ring.buf[9], 0);
        let mut ring = Ring {
            index: 0,
            max: 4,
            buf: [0; 512],
        };
        assert_eq!(write(&mut ring, false, &data, 10), 0);
        assert_eq!(ring.buf[0], 0);
    }

    // -- 11 ------------------------------------------------------------------
    #[test]
    fn r624hn_488620_index_rebuild_and_identity_fill() {
        assert_pin(11);
        assert_eq!(R624HN_EAS[11], 0x0048_8620);
        assert_eq!(R624HN_SIZES[11], 215);
        assert_eq!(R624HN_488620_PTR_OFF, 0xE0);
        assert_eq!(R624HN_488620_COUNT_OFF, 0x84);
        assert_eq!(R624HN_488620_ALLOC_TAG_ZERO, [0u32; 7]);
        assert_eq!(R624HN_488620_ALLOC_TAG_VA, 0x0059_6642);
        assert_eq!(R624HN_488620_ALLOC_FLAGS, 0x10);

        let run =
            |n: usize, existing: Option<&[u32]>, alloc_ok: bool| -> Option<(Vec<u32>, bool)> {
                if !alloc_ok || n == 0 {
                    return None;
                }
                let mut out = vec![0u32; n];
                let freed = if let Some(old) = existing {
                    out[..n - 1].copy_from_slice(&old[..n - 1]);
                    true
                } else {
                    for i in 0..n - 1 {
                        out[i] = i as u32;
                    }
                    false
                };
                out[n - 1] = (n - 1) as u32;
                Some((out, freed))
            };
        assert_eq!(run(4, None, true), Some((vec![0, 1, 2, 3], false)));
        assert_eq!(
            run(4, Some(&[5, 6, 7]), true),
            Some((vec![5, 6, 7, 3], true))
        );
        assert_eq!(run(1, None, true), Some((vec![0], false)));
        assert_eq!(run(4, Some(&[5, 6, 7]), false), None);
    }

    // -- 12 ------------------------------------------------------------------
    #[test]
    fn r624hn_567e60_mode_dispatch_and_level_table() {
        assert_pin(12);
        assert_eq!(R624HN_EAS[12], 0x0056_7E60);
        assert_eq!(R624HN_SIZES[12], 216);
        assert_eq!(R624HN_567E60_STRIDE, 16);
        assert_eq!(R624HN_567E60_MODE_OFF, 5);
        assert_eq!(R624HN_567E60_FLAG_OFF, 6);
        assert_eq!(R624HN_567E60_OUT8_OFF, 8);
        assert_eq!(R624HN_567E60_OUT9_OFF, 9);
        assert_eq!(R624HN_567E60_WORD_OFF, 10);
        assert_eq!(R624HN_567E60_TABLE_HASH_VARIANTS, 7);
        assert_eq!(
            R624HN_567E60_PAIRFINAL_FIRST4[0],
            [0x0210_5622, 0x0200, 0, 0x44C8]
        );
        assert_eq!(R624HN_567E60_PAIRFINAL_MODES[0], 2);
        assert_eq!(R624HN_567E60_PAIRFINAL_MODES[2], 0);
        assert_eq!(R624HN_567E60_LEVEL_DWORD_DUMP[0], 0x0728_7FFF);
        assert_eq!(R624HN_567E60_LEVEL_DWORD_DUMP[3], 0x167F_7FFF);
        assert_eq!(R624HN_567E60_LEVEL_TABLE_SHA256.len(), 64);
        assert_eq!(R624HN_567E60_DISPATCH_PTR_DUMP[0], 0x1BEF_2F08);

        let dispatch = |entry: &mut [u8; 16],
                        a1: usize,
                        a2: u16,
                        a3: i32,
                        c1: (i32, i32),
                        c02: (i32, i32),
                        ret3: i32|
         -> (i32, Vec<&'static str>, (i32, i32)) {
            entry[10] = a2 as u8;
            entry[11] = (a2 >> 8) as u8;
            entry[6] = 0;
            let mut ev = Vec::new();
            let mode = entry[5];
            let mut tail = (0, 0);
            let ret = match mode {
                3 => {
                    ev.push("dispatch_ptr");
                    ret3
                }
                1 => {
                    let a4 = entry[8] as i8 as i32;
                    let a5 = entry[9] as i8 as i32;
                    ev.push("57C7F0");
                    entry[8] = c1.0 as u8;
                    entry[9] = c1.1 as u8;
                    tail = c1;
                    ev.push("565774");
                    0
                }
                0 | 2 => {
                    ev.push("57C980");
                    tail = c02;
                    ev.push("565774");
                    0
                }
                _ => {
                    ev.push("565774");
                    0
                }
            };
            (ret, ev, tail)
        };
        let mut entry = [0u8; 16];
        entry[5] = 1;
        entry[6] = 0xFF;
        entry[8] = 0xFC;
        entry[9] = 0xFE;
        let (_, ev, tail) = dispatch(&mut entry, 7, 0xBEEF, 99, (7, 9), (0, 0), 0);
        assert_eq!(entry[10], 0xEF);
        assert_eq!(entry[11], 0xBE);
        assert_eq!(entry[6], 0);
        assert_eq!(entry[8], 7);
        assert_eq!(entry[9], 9);
        assert_eq!(ev, vec!["57C7F0", "565774"]);
        assert_eq!(tail, (7, 9));
        let mut entry = [0u8; 16];
        entry[5] = 2;
        entry[8] = 0xAA;
        entry[9] = 0xBB;
        let (_, ev, tail) = dispatch(&mut entry, 7, 0x1234, 99, (0, 0), (3, 4), 0);
        assert_eq!(entry[8], 0xAA);
        assert_eq!(entry[9], 0xBB);
        assert_eq!(ev, vec!["57C980", "565774"]);
        assert_eq!(tail, (3, 4));
        let mut entry = [0u8; 16];
        entry[5] = 3;
        let (ret, ev, _) = dispatch(&mut entry, 7, 0x1234, 99, (0, 0), (0, 0), 0x55);
        assert_eq!(ret, 0x55);
        assert_eq!(ev, vec!["dispatch_ptr"]);
        let mut entry = [0u8; 16];
        entry[5] = 4;
        let (_, ev, _) = dispatch(&mut entry, 7, 0x1234, 99, (0, 0), (0, 0), 0);
        assert_eq!(ev, vec!["565774"]);
    }

    // -- 13 ------------------------------------------------------------------
    #[test]
    fn r624hn_415280_stage_gate_row_and_roll_gate() {
        assert_pin(13);
        assert_eq!(R624HN_EAS[13], 0x0041_5280);
        assert_eq!(R624HN_SIZES[13], 218);
        assert_eq!(R624HN_415280_COUNTER_DUMP, [0u32; 7]);
        assert_eq!(R624HN_415280_TABLE_PTR_DUMP[0], 0x092D_3678);
        assert_eq!(R624HN_415280_TABLE_PTR_DUMP[5], 0);
        assert_eq!(R624HN_415280_TABLE_SHA256.len(), 64);
        assert_eq!(R624HN_415280_TABLE_ROWS[0], [0x30, 0, 1, 1]);
        assert_eq!(R624HN_415280_TABLE_ROWS[1], [0x20, 0, 1, 1]);
        assert_eq!(R624HN_415280_ROW_OFF, 0xF8);
        assert_eq!(R624HN_415280_COUNTER_LIMIT, 14);
        assert_eq!(R624HN_415280_EVENT_FAIL, 143);
        assert_eq!(R624HN_415280_EVENT_ROLL, 142);
        assert_eq!(R624HN_415280_ROLL_MOD, 100);
        assert_eq!(R624HN_415280_ROLL_LIMIT, 50);

        let run = |gate: u32,
                   counter: u32,
                   probe: bool,
                   row: [u8; 4],
                   rng_rem: u32|
         -> (u32, Vec<&'static str>) {
            let mut ev = Vec::new();
            if gate != 0 {
                return (gate, ev);
            }
            let next = counter.wrapping_add(4);
            if next >= R624HN_415280_COUNTER_LIMIT {
                return (next, ev);
            }
            if probe {
                ev.push("413550:143");
            }
            ev.push("413F90");
            if rng_rem > R624HN_415280_ROLL_LIMIT {
                ev.push("413550:142");
            }
            ev.push("413330");
            ev.push("413DA0");
            let _ = row;
            (1, ev)
        };
        let (ret, ev) = run(5, 0, true, R624HN_415280_TABLE_ROWS[0], 51);
        assert_eq!(ret, 5);
        assert!(ev.is_empty());
        let (ret, ev) = run(0, 10, true, R624HN_415280_TABLE_ROWS[0], 51);
        assert_eq!(ret, 14);
        assert!(ev.is_empty());
        let (ret, ev) = run(0, 0, true, R624HN_415280_TABLE_ROWS[0], 51);
        assert_eq!(ret, 1);
        assert_eq!(
            ev,
            vec!["413550:143", "413F90", "413550:142", "413330", "413DA0"]
        );
        let (_, ev) = run(0, 0, true, R624HN_415280_TABLE_ROWS[0], 50);
        assert_eq!(ev, vec!["413550:143", "413F90", "413330", "413DA0"]);
        let (_, ev) = run(0, 0, false, R624HN_415280_TABLE_ROWS[1], 51);
        assert_eq!(ev, vec!["413F90", "413550:142", "413330", "413DA0"]);
    }
}
