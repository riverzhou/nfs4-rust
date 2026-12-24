//! Round 624 Batch HK -- dump-numeric alignment of 14 functions (199-202 B).
//!
//! Evidence: every code hash, immediate and global below was read from the seven
//! sparse read-only dumps through `tools/research/dump_align_kit.py` (ranges
//! sidecars; never indexed by VA). All 14 bodies are byte-identical in 7/7 dumps
//! (`kit.code_pin(ea, size)`); the SHA-256/FNV-64 pins live in the tables below.
//! Dump globals/tables quoted by the tests were read through the same kit.
//!
//! Dump coverage notes: the `dialog` capture has several not-yet-populated
//! pointer tables (0x5CD09C, 0x64F1A4, 0x65A9CC, 0x89A33C, 0x853B94/0x853B90 all
//! zero there); the other six captures carry them. 0x9EA7A8/0x9EA3A8/0x9EA5A8
//! are rebuilt over time (128-191 of 512 entries differ between captures), while
//! 0x9E9540/0x9E9AC8/0x9E9EE0 are identical in all seven; the 0x5607DF sample
//! below is pinned to the `pairfinal` capture.

#![allow(dead_code)]

pub const R624HK_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R624HK_NAMES: [&str; 14] = [
    "sub_415070",
    "sub_41F3F0",
    "sub_52FBE0",
    "sub_52FCB0",
    "sub_53E150",
    "sub_5607DF",
    "sub_439F10",
    "sub_47A9C0",
    "sub_4E6EB0",
    "sub_4F5FD0",
    "sub_5229A0",
    "sub_488550",
    "sub_54C560",
    "sub_494F70",
];

pub const R624HK_EAS: [u32; 14] = [
    0x0041_5070,
    0x0041_F3F0,
    0x0052_FBE0,
    0x0052_FCB0,
    0x0053_E150,
    0x0056_07DF,
    0x0043_9F10,
    0x0047_A9C0,
    0x004E_6EB0,
    0x004F_5FD0,
    0x0052_29A0,
    0x0048_8550,
    0x0054_C560,
    0x0049_4F70,
];

pub const R624HK_SIZES: [u16; 14] = [
    199, 199, 199, 199, 199, 199, 200, 200, 200, 200, 200, 201, 201, 202,
];

pub const R624HK_CODE_SHA256: [&str; 14] = [
    "12c665670ce2495cf1aa1d8456bb7aa3ea6856363366aaf83c4a81e7ce02d03e",
    "d99144c32d142e62e64c336df3724c52d0f383b18bcde292bd189e429e94eace",
    "028523a08e75a55eaed21700549f1a4d65ee0a7c81e09f57a2d65e39d5ccf607",
    "f4541d9a390a26c3f0e8a2b9da02025fcbe85abd73eed86df03131a4454a85ac",
    "75473ea0dda8eb115e786ed6a011120055672f6c13bb9f0b7a6f6d7d02bc481f",
    "011d891df03653f378e17f14a8a913014d28c50e4dd3871d28825ecf3d2f18ee",
    "199bb7abd05e28b1efbc93bf4081041d626946fb441ea05d37368ef320fc71f3",
    "ddf11b7336d01585f3b5d4d1a3b106a22f209eb71af807154be34d1738886326",
    "a796784645b31e1051f9736e190f66f1a37654916456af31a0d15b4523d1cc95",
    "fa2dd8a3f32ff5205161d58042188870d7cc59d5f2d4f4a8a34508bd6ffa5ee2",
    "6d060861e1283143de3be1e4125f99fe5b26bc84c30a036a4db6264eee9d7212",
    "d774df8d467012c2f3a4cfc722600d5f9fdb266f8801f312b86144cbc4b23f86",
    "29403719eea3cf0a99bbcf8b49c06ebfb76e08dd641e712a0d13c797949d0804",
    "02e2e4f8b6b1ade272fc78be2f4f605bd68d914e704652f6ff0b02c9f10b3b2a",
];

pub const R624HK_CODE_FNV64: [u64; 14] = [
    0x94DC_EA13_0659_2B4D,
    0x7745_C0C5_C440_45D5,
    0xD2F6_D9D3_5A5A_9986,
    0xE019_F808_E5AF_6582,
    0x2489_F6E4_DC72_D66F,
    0x0D51_BA3B_8394_1A2F,
    0xAA8E_EAD2_03E4_0ADC,
    0xDC45_CFA8_0948_47D4,
    0xD423_8DA9_15A2_21AF,
    0x79C4_BDFD_37F6_2A6F,
    0x45D3_F6FD_1F6B_3561,
    0xAF31_EB47_9796_8C4F,
    0xD845_43A1_2472_BCA2,
    0x221B_2336_9D98_5F4A,
];

// ---------------------------------------------------------------------------
// sub_415070: frame gate + 4-byte palette entry lookup around 5CCE00/5CD09C.
// ---------------------------------------------------------------------------
pub const R624HK_415070_FRAME_VA: u32 = 0x0087_EE74;
pub const R624HK_415070_FRAME_DUMP: [u32; 7] = [0; 7];
pub const R624HK_415070_GATE_BIAS: i32 = 2;
pub const R624HK_415070_GATE_LIMIT: i32 = 14;
pub const R624HK_415070_WORD_TABLE_VA: u32 = 0x005C_CE00;
pub const R624HK_415070_WORD_TABLE_HEAD: [u16; 8] = [0xFFFF, 0, 0xFFFF, 0, 0xFFFF, 0, 0xFFFF, 0];
pub const R624HK_415070_WORD_TABLE_DIALOG_HEAD: [u16; 8] = [0; 8];
pub const R624HK_415070_PALETTE_PTR_VA: u32 = 0x005C_D09C;
pub const R624HK_415070_PALETTE_PTR_DUMP: [u32; 7] = [
    0x092D_3678,
    0x0694_3678,
    0x069F_3678,
    0x0696_3678,
    0x0694_3678,
    0,
    0x068C_3678,
];
pub const R624HK_415070_PALETTE_ENTRY0: u32 = 0x0101_0030;
pub const R624HK_415070_PALETTE_ENTRY1: u32 = 0x0101_0020;
pub const R624HK_415070_INDEX_FIELD: usize = 0x6C8;
pub const R624HK_415070_SELECT_FIELD: usize = 0xF8;
pub const R624HK_415070_PARAM_FIELD: usize = 0x1E8;
pub const R624HK_415070_ARG_EBX: u32 = 0x25;
pub const R624HK_415070_MINUS_ONE_WORD: u16 = 0xFFFF;

// ---------------------------------------------------------------------------
// sub_41F3F0: clamp mode to 4, optional halving, call 5499B0 with 0x18/0x20.
// ---------------------------------------------------------------------------
pub const R624HK_41F3F0_MODE_VA: u32 = 0x005C_3AAC;
pub const R624HK_41F3F0_MODE_DUMP: [u32; 7] = [5; 7];
pub const R624HK_41F3F0_FLAGS_VA: u32 = 0x0082_87C0;
pub const R624HK_41F3F0_FLAGS_DUMP: [u32; 7] = [8; 7];
pub const R624HK_41F3F0_LAST_ARG_VA: u32 = 0x009E_F372;
pub const R624HK_41F3F0_LAST_ARG_BYTE: [u8; 7] = [32; 7];
pub const R624HK_41F3F0_MODE_CAP: u32 = 4;
pub const R624HK_41F3F0_ARG_HIGH: u32 = 0x20;
pub const R624HK_41F3F0_ARG_LOW: u32 = 0x18;

// ---------------------------------------------------------------------------
// sub_52FBE0 / sub_52FCB0: font-size setup + text-bounds probe.
// ---------------------------------------------------------------------------
pub const R624HK_FONT_SIZE_VA: u32 = 0x0089_8B28;
pub const R624HK_FONT_SIZE_BITS_DUMP: [u32; 7] = [
    0x4090_0000,
    0x4090_0000,
    0x4090_0000,
    0x4090_0000,
    0x4090_0000,
    0,
    0x402C_CCCD,
];
pub const R624HK_FONT_SCALE_A_VA: u32 = 0x0059_F8E6;
pub const R624HK_FONT_SCALE_B_VA: u32 = 0x0059_F8EA;
pub const R624HK_FONT_SCALE_BITS: u32 = 0x4780_0000; // 65536.0f
pub const R624HK_FONT_QUANT_BITS: u32 = 0x3780_0000; // 2^-16
pub const R624HK_52FBE0_CHAR_HI_VA: u32 = 0x0089_A344;
pub const R624HK_52FCB0_CHAR_HI_VA: u32 = 0x0089_A346;
pub const R624HK_FONT_CHAR_HI_DUMP: [u16; 7] = [0; 7];
pub const R624HK_FONT_MODE_VA: u32 = 0x005C_3998;
pub const R624HK_FONT_MODE_DUMP: [u32; 7] = [0; 7];
pub const R624HK_FONT_MODE_TEMP: u32 = 16;
pub const R624HK_FONT_OBJ_PTR_VA: u32 = 0x0089_A33C;
pub const R624HK_FONT_OBJ_PTR_DUMP: [u32; 7] = [
    0x092D_5F20,
    0x0694_5F20,
    0x069F_5F20,
    0x0696_5F20,
    0x0694_5F20,
    0,
    0x068C_5F20,
];
pub const R624HK_FONT_OBJ_SIZE_FIELD: usize = 196;
pub const R624HK_FONT_OBJ_SIZE_DUMP: [u32; 7] = [
    0x4090_0000,
    0x4090_0000,
    0x4090_0000,
    0x4090_0000,
    0x4090_0000,
    0,
    0x402C_CCC0,
];
pub const R624HK_FONT_OBJ_FLAG_FIELD: usize = 204;
pub const R624HK_FONT_OBJ_FLAG_DUMP: [u32; 7] = [2, 2, 2, 2, 2, 0, 2];
pub const R624HK_FONT_SET_FN: u32 = 0x0055_2550;
pub const R624HK_FONT_MEASURE_FN: u32 = 0x0055_2840;
pub const R624HK_FONT_FLUSH_FN: u32 = 0x0046_9130;
pub const R624HK_RINT_FN: u32 = 0x0054_6C28;
pub const R624HK_FONT_SET_MODE_A: u32 = 2;
pub const R624HK_FONT_SET_MODE_B: u32 = 3;

// ---------------------------------------------------------------------------
// sub_53E150: song/rate globals, enable flag and 2x/180x rate scaling.
// ---------------------------------------------------------------------------
pub const R624HK_53E150_FLAGS_VA: u32 = 0x0082_87C0;
pub const R624HK_53E150_FLAGS_DUMP: [u32; 7] = [8; 7];
pub const R624HK_53E150_SONG_VA: u32 = 0x005C_37F0;
pub const R624HK_53E150_SONG_DUMP: [u32; 7] = [1; 7];
pub const R624HK_53E150_RATE_WORD_VA: u32 = 0x005C_37E0;
pub const R624HK_53E150_RATE_WORD_DUMP: [u16; 7] = [2; 7];
pub const R624HK_53E150_RATE_DWORD_VA: u32 = 0x005C_37DE;
pub const R624HK_53E150_RATE_DWORD_DUMP: [u32; 7] = [0x0002_3F80; 7];
pub const R624HK_53E150_ENABLE_VA: u32 = 0x005C_37EC;
pub const R624HK_53E150_ENABLE_DUMP: [u32; 7] = [0; 7];
pub const R624HK_53E150_STEP_VA: u32 = 0x005C_37E4;
pub const R624HK_53E150_STEP_DUMP: [u32; 7] = [4; 7];
pub const R624HK_53E150_SPAN_VA: u32 = 0x005C_37E8;
pub const R624HK_53E150_SPAN_DUMP: [u32; 7] = [360; 7];
pub const R624HK_53E150_SONG_FIELD: usize = 0x58;
pub const R624HK_53E150_RATE_FIELD: usize = 0x5C;
pub const R624HK_53E150_STEP_FACTOR: u32 = 2;
pub const R624HK_53E150_SPAN_FACTOR: u32 = 180;
pub const R624HK_53E150_INIT_ARG: u32 = 0;

// ---------------------------------------------------------------------------
// sub_5607DF: two 512-entry RGB tables, 9-bit lookup tables, count at 5C5F40.
// ---------------------------------------------------------------------------
pub const R624HK_5607DF_TABLE_7A8_VA: u32 = 0x009E_A7A8;
pub const R624HK_5607DF_TABLE_3A8_VA: u32 = 0x009E_A3A8;
pub const R624HK_5607DF_TABLE_5A8_VA: u32 = 0x009E_A5A8;
pub const R624HK_5607DF_TABLE_9540_VA: u32 = 0x009E_9540;
pub const R624HK_5607DF_TABLE_9AC8_VA: u32 = 0x009E_9AC8;
pub const R624HK_5607DF_TABLE_9EE0_VA: u32 = 0x009E_9EE0;
pub const R624HK_5607DF_COUNT_VA: u32 = 0x005C_5F40;
pub const R624HK_5607DF_COUNT_DUMP: [u32; 7] = [0; 7];
pub const R624HK_5607DF_SAMPLE_INPUT: u32 = 0x1234_5678;
pub const R624HK_5607DF_SAMPLE_OUTPUT: [u32; 2] = [0xC00E_C00F, 0xF857_F857];
pub const R624HK_5607DF_7A8_78: u32 = 0x278E_C000;
pub const R624HK_5607DF_5A8_56: u32 = 0x000F_C028;
pub const R624HK_5607DF_3A8_12: u32 = 0x3582_A883;
pub const R624HK_5607DF_3A8_34: u32 = 0x4683_B8A5;
pub const R624HK_5607DF_9EE0_186: u32 = 0xC000_C000;
pub const R624HK_5607DF_9AC8_37: u32 = 0;
pub const R624HK_5607DF_9540_171: u32 = 0x000E_000F;
pub const R624HK_5607DF_9EE0_220: u32 = 0xF800_F800;
pub const R624HK_5607DF_9AC8_71: u32 = 0x0040_0040;
pub const R624HK_5607DF_9540_205: u32 = 0x0017_0017;
pub const R624HK_5607DF_STATIC_TABLE_SHA256: [&str; 3] = [
    "c8fe2e8239c0fbe812505fc975d848a37e43492d169b0b1f4f8e6b23ed3b8575",
    "558c76ebccf550a2cadaa538b7732d432cf7d183fbfcf95dfb4dc5feb6b05220",
    "49af68bc9f1358d1799dac24146b01fb2b61c9f223c3920f3a400c5fd7189f82",
];

// ---------------------------------------------------------------------------
// sub_439F10: side-of-segment test over 1087 84-byte records, x=+0 y=+8.
// ---------------------------------------------------------------------------
pub const R624HK_439F10_TABLE_PTR_VA: u32 = 0x0064_F1A4;
pub const R624HK_439F10_COUNT_VA: u32 = 0x0065_A9D0;
pub const R624HK_439F10_COUNT_DUMP: [u32; 7] = [1087, 1087, 1087, 1087, 1087, 0, 1087];
pub const R624HK_439F10_TABLE_PTR_DUMP: [u32; 7] = [
    0x05C3_702C,
    0x032A_702C,
    0x0335_702C,
    0x032C_702C,
    0x032A_702C,
    0,
    0x0322_702C,
];
pub const R624HK_439F10_STRIDE: usize = 84;
pub const R624HK_439F10_X_OFF: usize = 0;
pub const R624HK_439F10_Y_OFF: usize = 8;
pub const R624HK_439F10_REC0_X_BITS: u32 = 0xBF66_E200;
pub const R624HK_439F10_REC0_Y_BITS: u32 = 0x3FF3_C880;
pub const R624HK_439F10_REC1_X_BITS: u32 = 0x4031_5480;
pub const R624HK_439F10_REC1_Y_BITS: u32 = 0xBF63_ED00;
pub const R624HK_439F10_LAST_X_BITS: u32 = 0xC091_9640;
pub const R624HK_439F10_LAST_Y_BITS: u32 = 0x4097_5C00;
pub const R624HK_439F10_TABLE_SHA256: &str =
    "ce916c26ab03a284549e817ed9d960c2d850bf0d3ce0c7e2525ebf00a1204212";
pub const R624HK_439F10_SIDE_FAR: i32 = 8;
pub const R624HK_439F10_SIDE_NEAR: i32 = 2;

// ---------------------------------------------------------------------------
// sub_47A9C0: 16.16 rectangle from +0x92/+0x94/+0x96/+0x98, outline then fill.
// ---------------------------------------------------------------------------
pub const R624HK_47A9C0_COLOR_FIELD: usize = 0x60;
pub const R624HK_47A9C0_X_BASE_FIELD: usize = 0x0C;
pub const R624HK_47A9C0_Y_BASE_FIELD: usize = 0x0A;
pub const R624HK_47A9C0_X0_FIELD: usize = 0x92;
pub const R624HK_47A9C0_Y0_FIELD: usize = 0x94;
pub const R624HK_47A9C0_Y1_FIELD: usize = 0x96;
pub const R624HK_47A9C0_X1_FIELD: usize = 0x98;
pub const R624HK_47A9C0_BIAS: i32 = 3;
pub const R624HK_47A9C0_OUTLINE_COLOR: u32 = 0xFF00_0000;
pub const R624HK_47A9C0_COLOR_FN: u32 = 0x0047_A600;
pub const R624HK_47A9C0_RECT_FN: u32 = 0x0053_7910;

// ---------------------------------------------------------------------------
// sub_4E6EB0: 240 active-effect slots (48 B each), two signed RNG steps, tick.
// ---------------------------------------------------------------------------
pub const R624HK_4E6EB0_TABLE_VA: u32 = 0x0081_B00C;
pub const R624HK_4E6EB0_ACTIVE_PTR_VA: u32 = 0x0081_DD0C;
pub const R624HK_4E6EB0_ACTIVE_PTR_DUMP: [u32; 7] = [0; 7];
pub const R624HK_4E6EB0_SLOTS: usize = 240;
pub const R624HK_4E6EB0_STRIDE: usize = 48;
pub const R624HK_4E6EB0_COUNT_OFF: usize = 0;
pub const R624HK_4E6EB0_SCALE_OFF: usize = 8;
pub const R624HK_4E6EB0_X_OFF: usize = 16;
pub const R624HK_4E6EB0_Y_OFF: usize = 24;
pub const R624HK_4E6EB0_DUMP_ACTIVE_SLOTS: usize = 0;
pub const R624HK_4E6EB0_TABLE_SHA256: &str =
    "2ddbd07ddfda5d4f9b1c44c8ff16f7e38027d275af6bf57f317b136060d695a9";
pub const R624HK_4E6EB0_RNG_FN: u32 = 0x0054_74D8;
pub const R624HK_4E6EB0_RNG_MOD: u32 = 3;

// ---------------------------------------------------------------------------
// sub_4F5FD0: speed pulse when in a segment, negated direction, forward step.
// ---------------------------------------------------------------------------
pub const R624HK_4F5FD0_SPEED_TABLE_VA: u32 = 0x0065_A9CC;
pub const R624HK_4F5FD0_COUNT_VA: u32 = 0x0065_A9D0;
pub const R624HK_4F5FD0_COUNT_DUMP: [u32; 7] = [1087, 1087, 1087, 1087, 1087, 0, 1087];
pub const R624HK_4F5FD0_SPEED_BITS: u32 = 0x40F6_2763; // 7.692307949f
pub const R624HK_4F5FD0_LAST_ARG_VA: u32 = 0x005B_0974;
pub const R624HK_4F5FD0_LAST_ARG_BITS: u32 = 0x3F80_0000; // 1.0f
pub const R624HK_4F5FD0_SELECT_FIELD: usize = 0xF8;
pub const R624HK_4F5FD0_BLOCK_FIELD: usize = 0x1CC;
pub const R624HK_4F5FD0_DELTA_FIELD: usize = 0xD8;
pub const R624HK_4F5FD0_LIMIT_FIELD: usize = 0x0C;
pub const R624HK_4F5FD0_DIR_FIELD: usize = 0xB0;
pub const R624HK_4F5FD0_POS_FIELD: usize = 0xC8;
pub const R624HK_4F5FD0_STEP_FN: u32 = 0x0045_BA50;
pub const R624HK_4F5FD0_PULSE_FN: u32 = 0x004F_5F20;

// ---------------------------------------------------------------------------
// sub_5229A0: for each id at 86FA60[i], register six (table, fn, priority).
// ---------------------------------------------------------------------------
pub const R624HK_5229A0_COUNT_VA: u32 = 0x0086_FA88;
pub const R624HK_5229A0_COUNT_DUMP: [u32; 7] = [0; 7];
pub const R624HK_5229A0_IDS_VA: u32 = 0x0086_FA60;
pub const R624HK_5229A0_IDS_FIRST_DUMP: [u32; 7] = [0; 7];
pub const R624HK_5229A0_TABLE_A_VA: u32 = 0x0085_3B94;
pub const R624HK_5229A0_TABLE_B_VA: u32 = 0x0085_3B90;
pub const R624HK_5229A0_TABLE_A_DUMP: [u32; 7] = [
    0x05C3_0878,
    0x032A_0878,
    0x0335_0878,
    0x032C_0878,
    0x032A_0878,
    0,
    0x0322_0878,
];
pub const R624HK_5229A0_TABLE_B_DUMP: [u32; 7] = [
    0x05C3_3A80,
    0x032A_3A80,
    0x0335_3A80,
    0x032C_3A80,
    0x032A_3A80,
    0,
    0x0322_3A80,
];
pub const R624HK_5229A0_HANDLERS: [u32; 6] = [
    0x004F_4310,
    0x004F_6850,
    0x004F_7020,
    0x004F_64E0,
    0x0045_E2B0,
    0x0052_2B70,
];
pub const R624HK_5229A0_PRIORITIES: [u32; 6] = [6, 30, 30, 30, 40, 30];
pub const R624HK_5229A0_TABLE_IS_B: [bool; 6] = [false, true, true, false, false, false];
pub const R624HK_5229A0_REGISTER_FN: u32 = 0x0051_9300;

// ---------------------------------------------------------------------------
// sub_488550: rebuild u32 index array for count at +0x84, pointer at +0xE0.
// ---------------------------------------------------------------------------
pub const R624HK_488550_COUNT_FIELD: usize = 0x84;
pub const R624HK_488550_PTR_FIELD: usize = 0xE0;
pub const R624HK_488550_ALLOC_FN: u32 = 0x0054_5990;
pub const R624HK_488550_FREE_FN: u32 = 0x0054_5B30;
pub const R624HK_488550_ALLOC_TAG_VA: u32 = 0x0059_6641;
pub const R624HK_488550_ALLOC_TAG_DUMP: &[u8] = b"";
pub const R624HK_488550_ALLOC_ALIGN: u32 = 0x10;
pub const R624HK_488550_INDEX_STRIDE: usize = 4;

// ---------------------------------------------------------------------------
// sub_54C560: rotate two 3-vectors by a turn fraction, alias-safe 36-byte copy.
// ---------------------------------------------------------------------------
pub const R624HK_54C560_TURN_DOUBLE_VA: u32 = 0x005A_9E68;
pub const R624HK_54C560_COS_DOUBLE_VA: u32 = 0x005A_9E70;
pub const R624HK_54C560_TURN_DOUBLE_BITS: u64 = 0x4019_21FB_2C75_6DAF; // 6.283184714
pub const R624HK_54C560_TRIG_FN: u32 = 0x0054_7200;
pub const R624HK_54C560_ALIAS_BYTES: usize = 36;
pub const R624HK_54C560_TURN_QUARTER: f32 = 0.25;

// ---------------------------------------------------------------------------
// sub_494F70: set bit 0x80 at +8 on HideMe..HideMe6 until the first miss.
// ---------------------------------------------------------------------------
pub const R624HK_494F70_NAME_VAS: [u32; 6] = [
    0x0059_741C,
    0x0059_7423,
    0x0059_742D,
    0x0059_7435,
    0x0059_743D,
    0x0059_7445,
];
pub const R624HK_494F70_NAMES: [&str; 6] = [
    "HideMe",
    "HideMeToo",
    "HideMe3",
    "HideMe4",
    "HideMe5",
    "HideMe6",
];
pub const R624HK_494F70_FLAG_FIELD: usize = 8;
pub const R624HK_494F70_FLAG_BIT: u8 = 0x80;
pub const R624HK_494F70_LOOKUP_FN: u32 = 0x0047_EE80;

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_pin(i: usize) {
        assert_eq!(R624HK_CODE_SHA256[i].len(), 64);
        assert_ne!(R624HK_CODE_FNV64[i], 0);
        assert!(R624HK_EAS[i] >= 0x0040_0000);
        assert!(R624HK_SIZES[i] >= 199 && R624HK_SIZES[i] <= 202);
    }

    #[test]
    fn r624hk_415070_gate_and_palette_lookup() {
        assert_pin(0);
        assert_eq!(R624HK_EAS[0], 0x0041_5070);
        assert_eq!(R624HK_SIZES[0], 199);
        assert_eq!(R624HK_415070_FRAME_DUMP, [0u32; 7]);
        let gate = R624HK_415070_FRAME_DUMP[0] as i32 + R624HK_415070_GATE_BIAS;
        assert!(gate < R624HK_415070_GATE_LIMIT);
        assert_eq!(
            R624HK_415070_WORD_TABLE_HEAD,
            [0xFFFF, 0, 0xFFFF, 0, 0xFFFF, 0, 0xFFFF, 0]
        );
        assert_eq!(R624HK_415070_WORD_TABLE_DIALOG_HEAD, [0u16; 8]);
        assert_eq!(R624HK_415070_MINUS_ONE_WORD, 0xFFFF);
        // A palette entry is u16 + two u8; index = *(u32*)(a1 + 0x6C8).
        let decode = |e: u32| -> (u16, u8, u8) {
            (
                (e & 0xFFFF) as u16,
                ((e >> 16) & 0xFF) as u8,
                ((e >> 24) & 0xFF) as u8,
            )
        };
        assert_eq!(decode(R624HK_415070_PALETTE_ENTRY0), (0x0030, 1, 1));
        assert_eq!(decode(R624HK_415070_PALETTE_ENTRY1), (0x0020, 1, 1));
        let mut words = [0u16; 8];
        let idx = 3usize;
        words[2 * idx] = 0xFFFF;
        assert_eq!(words[6], 0xFFFF);
        assert_eq!(std::mem::size_of::<u16>() * 2, 4);
        assert_eq!(R624HK_415070_PALETTE_PTR_DUMP[5], 0);
        assert_ne!(R624HK_415070_PALETTE_PTR_DUMP[0], 0);
    }

    #[test]
    fn r624hk_41f3f0_clamped_mode_and_size_argument() {
        assert_pin(1);
        assert_eq!(R624HK_EAS[1], 0x0041_F3F0);
        assert_eq!(R624HK_SIZES[1], 199);
        assert_eq!(R624HK_41F3F0_MODE_DUMP, [5u32; 7]);
        assert_eq!(R624HK_41F3F0_FLAGS_DUMP, [8u32; 7]);
        assert_eq!(R624HK_41F3F0_LAST_ARG_BYTE, [32u8; 7]);
        let pick = |mode: u32, flags: u32| -> u32 {
            let mut v = mode.min(R624HK_41F3F0_MODE_CAP);
            if flags & 1 != 0 {
                v >>= 1;
            }
            if v == 4 || v > 1 {
                R624HK_41F3F0_ARG_HIGH
            } else {
                R624HK_41F3F0_ARG_LOW
            }
        };
        // Dump: mode=5 -> clamped 4; flags=8 (bit0 clear) -> no halving -> 0x20.
        assert_eq!(
            pick(R624HK_41F3F0_MODE_DUMP[0], R624HK_41F3F0_FLAGS_DUMP[0]),
            0x20
        );
        assert_eq!(R624HK_41F3F0_LAST_ARG_BYTE[0], 0x20);
        assert_eq!(pick(1, 8), 0x18);
        assert_eq!(pick(2, 8), 0x20);
        assert_eq!(pick(4, 8), 0x20);
        assert_eq!(pick(2, 9), 0x18);
        assert_eq!(pick(4, 9), 0x20);
    }

    #[test]
    fn r624hk_52fbe0_font_size_and_text_top() {
        assert_pin(2);
        assert_eq!(R624HK_EAS[2], 0x0052_FBE0);
        assert_eq!(R624HK_SIZES[2], 199);
        assert_eq!(R624HK_FONT_CHAR_HI_DUMP, [0u16; 7]);
        assert_eq!(R624HK_FONT_MODE_DUMP, [0u32; 7]);
        assert_eq!(R624HK_FONT_MODE_TEMP, 16);
        assert_eq!(R624HK_FONT_SCALE_BITS, 0x4780_0000);
        assert_eq!(f32::from_bits(R624HK_FONT_SCALE_BITS), 65536.0);
        assert_eq!(R624HK_FONT_QUANT_BITS, 0x3780_0000);
        assert_eq!(f32::from_bits(R624HK_FONT_QUANT_BITS), 1.0 / 65536.0);
        assert_eq!(R624HK_FONT_OBJ_PTR_DUMP[5], 0);
        assert_ne!(R624HK_FONT_OBJ_PTR_DUMP[0], 0);
        // round(0x898B28 * 65536) * 2^-16 must reproduce the font object's
        // +196/+200 size fields in the dumps (4.5 x5, 2.7 in pause, 0 in dialog).
        for i in 0..7 {
            let g = f32::from_bits(R624HK_FONT_SIZE_BITS_DUMP[i]);
            let q = (g * 65536.0).round() as u32;
            let stored = (q as f32) * f32::from_bits(R624HK_FONT_QUANT_BITS);
            assert_eq!(stored.to_bits(), R624HK_FONT_OBJ_SIZE_DUMP[i]);
            if i != 5 {
                assert_eq!(R624HK_FONT_OBJ_FLAG_DUMP[i], 2);
            }
        }
        assert_eq!(R624HK_FONT_SIZE_BITS_DUMP[5], 0);
        assert_eq!(R624HK_FONT_OBJ_SIZE_DUMP[5], 0);
        assert_eq!(R624HK_FONT_OBJ_SIZE_FIELD, 196);
        assert_eq!(R624HK_FONT_OBJ_FLAG_FIELD, 204);
        // 52FBE0 returns rint of the second bounds output (min_y).
        let bounds = [3.25f32, 4.75, 12.0, 9.5]; // min_x, min_y, width, height
        assert_eq!(bounds[1].round() as i32, 5);
        assert_eq!(R624HK_FONT_MEASURE_FN, 0x0055_2840);
        assert_eq!(R624HK_RINT_FN, 0x0054_6C28);
    }

    #[test]
    fn r624hk_52fcb0_font_size_and_text_left() {
        assert_pin(3);
        assert_eq!(R624HK_EAS[3], 0x0052_FCB0);
        assert_eq!(R624HK_SIZES[3], 199);
        assert_ne!(R624HK_52FBE0_CHAR_HI_VA, R624HK_52FCB0_CHAR_HI_VA);
        assert_eq!(R624HK_FONT_CHAR_HI_DUMP, [0u16; 7]);
        for i in 0..7 {
            let g = f32::from_bits(R624HK_FONT_SIZE_BITS_DUMP[i]);
            let q = (g * 65536.0).round() as u32;
            let stored = (q as f32) * f32::from_bits(R624HK_FONT_QUANT_BITS);
            assert_eq!(stored.to_bits(), R624HK_FONT_OBJ_SIZE_DUMP[i]);
        }
        // 52FCB0 reads the first bounds output (min_x), with the last two
        // measure pointers swapped relative to 52FBE0.
        let bounds = [3.25f32, 4.75, 12.0, 9.5];
        assert_eq!(bounds[0].round() as i32, 3);
        assert_eq!(R624HK_FONT_SET_MODE_A, 2);
        assert_eq!(R624HK_FONT_SET_MODE_B, 3);
        assert_eq!(R624HK_FONT_SET_FN, 0x0055_2550);
        assert_eq!(R624HK_FONT_FLUSH_FN, 0x0046_9130);
    }

    #[test]
    fn r624hk_53e150_song_rate_and_duration_scaling() {
        assert_pin(4);
        assert_eq!(R624HK_EAS[4], 0x0053_E150);
        assert_eq!(R624HK_SIZES[4], 199);
        assert_eq!(R624HK_53E150_FLAGS_DUMP, [8u32; 7]);
        assert_eq!(R624HK_53E150_SONG_DUMP, [1u32; 7]);
        assert_eq!(R624HK_53E150_RATE_WORD_DUMP, [2u16; 7]);
        assert_eq!(R624HK_53E150_RATE_DWORD_DUMP, [0x0002_3F80u32; 7]);
        assert_eq!(R624HK_53E150_ENABLE_DUMP, [0u32; 7]);
        assert_eq!(R624HK_53E150_STEP_DUMP, [4u32; 7]);
        assert_eq!(R624HK_53E150_SPAN_DUMP, [360u32; 7]);
        assert_eq!(
            R624HK_53E150_RATE_DWORD_DUMP[0] >> 16,
            R624HK_53E150_RATE_WORD_DUMP[0] as u32
        );
        let apply = |song: u32, rate: u16, flags: u32| -> (u32, u16, u32, u32, u32) {
            let song_out = if song != 0 { song } else { 1 };
            let rate_out = if rate != 0 { rate } else { 1 };
            let enable = u32::from((flags & 1) == 0 && rate_out != 2 && song_out != 4);
            (
                song_out,
                rate_out,
                enable,
                R624HK_53E150_STEP_FACTOR * rate_out as u32,
                R624HK_53E150_SPAN_FACTOR * rate_out as u32,
            )
        };
        assert_eq!(apply(0, 0, 8), (1, 1, 1, 2, 180));
        assert_eq!(apply(1, 2, 8), (1, 2, 0, 4, 360));
        assert_eq!(apply(4, 2, 8), (4, 2, 0, 4, 360));
        assert_eq!(apply(1, 2, 9), (1, 2, 0, 4, 360));
        assert_eq!(apply(1, 3, 8), (1, 3, 1, 6, 540));
        let hi = (R624HK_53E150_RATE_DWORD_DUMP[0] >> 16) as u16;
        assert_eq!(apply(1, hi, 8), (1, 2, 0, 4, 360));
        assert_eq!(R624HK_53E150_INIT_ARG, 0);
    }

    #[test]
    fn r624hk_5607df_rgba_pair_to_rgb565_lookup() {
        assert_pin(5);
        assert_eq!(R624HK_EAS[5], 0x0056_07DF);
        assert_eq!(R624HK_SIZES[5], 199);
        assert_eq!(R624HK_5607DF_COUNT_DUMP, [0u32; 7]);
        for h in R624HK_5607DF_STATIC_TABLE_SHA256 {
            assert_eq!(h.len(), 64);
        }
        let b0 = R624HK_5607DF_SAMPLE_INPUT & 0xFF;
        let b1 = (R624HK_5607DF_SAMPLE_INPUT >> 8) & 0xFF;
        let b2 = (R624HK_5607DF_SAMPLE_INPUT >> 16) & 0xFF;
        let b3 = (R624HK_5607DF_SAMPLE_INPUT >> 24) & 0xFF;
        assert_eq!([b0, b1, b2, b3], [0x78, 0x56, 0x34, 0x12]);
        let sum_alpha = R624HK_5607DF_7A8_78
            .wrapping_add(R624HK_5607DF_3A8_12)
            .wrapping_add(R624HK_5607DF_5A8_56);
        let sum_red = R624HK_5607DF_7A8_78
            .wrapping_add(R624HK_5607DF_3A8_34)
            .wrapping_add(R624HK_5607DF_5A8_56);
        assert_eq!(sum_alpha, 0x5D21_28AB);
        assert_eq!(sum_red, 0x6E22_38CD);
        assert_eq!(sum_alpha >> 23, 186);
        assert_eq!((sum_alpha & 0xFF800) >> 11, 37);
        assert_eq!(sum_alpha & 0x1FF, 171);
        assert_eq!(sum_red >> 23, 220);
        assert_eq!((sum_red & 0xFF800) >> 11, 71);
        assert_eq!(sum_red & 0x1FF, 205);
        let out0 = R624HK_5607DF_9EE0_186
            .wrapping_add(R624HK_5607DF_9AC8_37)
            .wrapping_add(R624HK_5607DF_9540_171);
        let out1 = R624HK_5607DF_9EE0_220
            .wrapping_add(R624HK_5607DF_9AC8_71)
            .wrapping_add(R624HK_5607DF_9540_205);
        assert_eq!(out0, 0xC00E_C00F);
        assert_eq!(out1, 0xF857_F857);
        assert_eq!([out0, out1], R624HK_5607DF_SAMPLE_OUTPUT);
        assert_ne!(out0, out1);
    }

    #[test]
    fn r624hk_439f10_track_segment_side_test() {
        assert_pin(6);
        assert_eq!(R624HK_EAS[6], 0x0043_9F10);
        assert_eq!(R624HK_SIZES[6], 200);
        assert_eq!(R624HK_439F10_STRIDE, 84);
        assert_eq!(R624HK_439F10_X_OFF, 0);
        assert_eq!(R624HK_439F10_Y_OFF, 8);
        assert_eq!(R624HK_439F10_TABLE_SHA256.len(), 64);
        assert_eq!(R624HK_439F10_TABLE_PTR_DUMP[5], 0);
        assert_eq!(R624HK_439F10_COUNT_DUMP[5], 0);
        let rec = |i: usize| -> (f32, f32) {
            match i {
                0 => (
                    f32::from_bits(R624HK_439F10_REC0_X_BITS),
                    f32::from_bits(R624HK_439F10_REC0_Y_BITS),
                ),
                1 => (
                    f32::from_bits(R624HK_439F10_REC1_X_BITS),
                    f32::from_bits(R624HK_439F10_REC1_Y_BITS),
                ),
                1086 => (
                    f32::from_bits(R624HK_439F10_LAST_X_BITS),
                    f32::from_bits(R624HK_439F10_LAST_Y_BITS),
                ),
                _ => unreachable!(),
            }
        };
        let side = |p: [f32; 3], a2: usize| -> i32 {
            let next = if a2 + 1 >= R624HK_439F10_COUNT_DUMP[0] as usize {
                0
            } else {
                a2 + 1
            };
            let (xa, ya) = rec(a2);
            let (xb, yb) = rec(next);
            let lhs = (ya - yb) * (p[0] - xb);
            let rhs = (p[2] - yb) * (xa - xb);
            if lhs < rhs {
                R624HK_439F10_SIDE_FAR
            } else {
                R624HK_439F10_SIDE_NEAR
            }
        };
        assert_eq!(side([0.0, 0.0, 0.0], 0), 8);
        assert_eq!(side([10.0, 0.0, 10.0], 0), 2);
        assert_eq!(side([0.0, 0.0, 0.0], 1086), 8);
        assert_eq!(R624HK_439F10_COUNT_DUMP[0], 1087);
    }

    #[test]
    fn r624hk_47a9c0_rect_outline_then_color_fill() {
        assert_pin(7);
        assert_eq!(R624HK_EAS[7], 0x0047_A9C0);
        assert_eq!(R624HK_SIZES[7], 200);
        assert_eq!(R624HK_47A9C0_OUTLINE_COLOR, 0xFF00_0000);
        let sx = |v: u32| (v as i32) >> 16;
        let x_base = 0x0020_0000u32;
        let y_base = 0x0010_0000u32;
        let x0_extra = 0x0010_0000u32;
        let y0_extra = 0x0020_0000u32;
        let y1_extra = 0x0040_0000u32;
        let x1_extra = 0x0030_0000u32;
        let x0 = sx(x0_extra) + sx(x_base) + R624HK_47A9C0_BIAS;
        let y0 = sx(y0_extra) + sx(y_base) + R624HK_47A9C0_BIAS;
        let x1 = sx(x1_extra) + sx(x_base) + R624HK_47A9C0_BIAS;
        let y1 = sx(y1_extra) + sx(y_base) + R624HK_47A9C0_BIAS;
        assert_eq!((x0, y0, x1, y1), (51, 51, 83, 83));
        let mut calls = [(0i32, 0i32, 0i32, 0i32, 0u32); 2];
        calls[0] = (x0, y0, x1, y1, R624HK_47A9C0_OUTLINE_COLOR);
        let rgb = 0xFF00_0000 | (0x33 << 16) | (0x22 << 8) | 0x11;
        calls[1] = (x0, y0, x1, y1, rgb);
        assert_eq!(calls[1].4, 0xFF33_2211);
        assert_ne!(calls[0].4, calls[1].4);
        assert_eq!(R624HK_47A9C0_COLOR_FN, 0x0047_A600);
        assert_eq!(R624HK_47A9C0_RECT_FN, 0x0053_7910);
    }

    #[test]
    fn r624hk_4e6eb0_240_slot_effect_tick() {
        assert_pin(8);
        assert_eq!(R624HK_EAS[8], 0x004E_6EB0);
        assert_eq!(R624HK_SIZES[8], 200);
        assert_eq!(R624HK_4E6EB0_SLOTS, 240);
        assert_eq!(R624HK_4E6EB0_STRIDE, 48);
        assert_eq!(R624HK_4E6EB0_DUMP_ACTIVE_SLOTS, 0);
        assert_eq!(R624HK_4E6EB0_ACTIVE_PTR_DUMP, [0u32; 7]);
        assert_eq!(R624HK_4E6EB0_TABLE_SHA256.len(), 64);
        assert_eq!(R624HK_4E6EB0_RNG_MOD, 3);
        #[derive(Clone, Copy)]
        struct Slot {
            count: i32,
            scale: f32,
            x: f32,
            y: f32,
        }
        let tick = |s: &mut Slot, rng1: u64, rng2: u64, active: &mut Option<usize>, idx: usize| {
            if s.count == 0 {
                return;
            }
            let step_x = (rng1 % 3) as i32 - 1;
            let step_y = (rng2 % 3) as i32 - 1;
            s.x = step_x as f32 * s.scale + s.x;
            s.y = step_y as f32 * s.scale + s.y;
            s.count -= 1;
            if *active == Some(idx) && s.count == 0 {
                *active = None;
            }
        };
        let mut active = Some(0usize);
        let mut s = Slot {
            count: 2,
            scale: 0.5,
            x: 10.0,
            y: 20.0,
        };
        tick(&mut s, 3, 5, &mut active, 0); // 0 -> -1, 2 -> +1
        assert_eq!((s.x, s.y, s.count), (9.5, 20.5, 1));
        assert_eq!(active, Some(0));
        tick(&mut s, 1, 2, &mut active, 0); // 0, +1
        assert_eq!((s.x, s.y, s.count), (9.5, 21.0, 0));
        assert_eq!(active, None);
        let mut idle = Slot {
            count: 0,
            scale: 0.5,
            x: 1.0,
            y: 2.0,
        };
        let mut a = Some(0usize);
        tick(&mut idle, 0, 0, &mut a, 0);
        assert_eq!((idle.x, idle.y, idle.count), (1.0, 2.0, 0));
        assert_eq!(a, Some(0));
    }

    #[test]
    fn r624hk_4f5fd0_speed_pulse_and_forward_step() {
        assert_pin(9);
        assert_eq!(R624HK_EAS[9], 0x004F_5FD0);
        assert_eq!(R624HK_SIZES[9], 200);
        let delta = f32::from_bits(R624HK_4F5FD0_SPEED_BITS);
        assert!((delta - 7.692307949066162).abs() < 1e-12);
        assert_eq!(R624HK_4F5FD0_LAST_ARG_BITS, 0x3F80_0000);
        assert_eq!(f32::from_bits(R624HK_4F5FD0_LAST_ARG_BITS), 1.0);
        assert_eq!(R624HK_4F5FD0_COUNT_DUMP[0], 1087);
        assert_eq!(R624HK_4F5FD0_COUNT_DUMP[5], 0);
        let fired = |tail: f32, limit: f32| tail + delta < limit;
        assert!(fired(1.0, 10.0));
        assert!(!fired(3.0, 10.0));
        let neg = |v: f32| f32::from_bits(v.to_bits() ^ 0x8000_0000);
        assert_eq!(neg(1.0), -1.0);
        assert_eq!(neg(-2.5), 2.5);
        let dir = [1.0f32, 0.0, -3.0];
        assert_eq!(dir.map(neg), [-1.0, -0.0, 3.0]);
        let mut pos = [4.0f32, 5.0, 6.0];
        pos[1] += delta;
        assert!((pos[1] - 12.692307949066162).abs() < 1e-6);
        assert_eq!(R624HK_4F5FD0_SELECT_FIELD, 0xF8);
        assert_eq!(R624HK_4F5FD0_BLOCK_FIELD, 0x1CC);
        assert_eq!(R624HK_4F5FD0_DELTA_FIELD, 0xD8);
        assert_eq!(R624HK_4F5FD0_LIMIT_FIELD, 0x0C);
        assert_eq!(R624HK_4F5FD0_STEP_FN, 0x0045_BA50);
    }

    #[test]
    fn r624hk_5229a0_register_six_callbacks_per_id() {
        assert_pin(10);
        assert_eq!(R624HK_EAS[10], 0x0052_29A0);
        assert_eq!(R624HK_SIZES[10], 200);
        assert_eq!(R624HK_5229A0_COUNT_DUMP, [0u32; 7]);
        assert_eq!(R624HK_5229A0_IDS_FIRST_DUMP, [0u32; 7]);
        assert_eq!(R624HK_5229A0_TABLE_A_DUMP[5], 0);
        assert_eq!(R624HK_5229A0_TABLE_B_DUMP[5], 0);
        assert_eq!(R624HK_5229A0_HANDLERS.len(), 6);
        assert_eq!(R624HK_5229A0_PRIORITIES, [6, 30, 30, 30, 40, 30]);
        let mut log = Vec::new();
        for id in [0x1111u32, 0x2222u32] {
            for k in 0..6 {
                let table = if R624HK_5229A0_TABLE_IS_B[k] {
                    R624HK_5229A0_TABLE_B_VA
                } else {
                    R624HK_5229A0_TABLE_A_VA
                };
                log.push((
                    table,
                    R624HK_5229A0_HANDLERS[k],
                    R624HK_5229A0_PRIORITIES[k],
                    id,
                ));
            }
        }
        assert_eq!(log.len(), 12);
        assert_eq!(log[0], (R624HK_5229A0_TABLE_A_VA, 0x004F_4310, 6, 0x1111));
        assert_eq!(log[1], (R624HK_5229A0_TABLE_B_VA, 0x004F_6850, 30, 0x1111));
        assert_eq!(log[2], (R624HK_5229A0_TABLE_B_VA, 0x004F_7020, 30, 0x1111));
        assert_eq!(log[4], (R624HK_5229A0_TABLE_A_VA, 0x0045_E2B0, 40, 0x1111));
        assert_eq!(log[6].3, 0x2222);
        assert_eq!(R624HK_5229A0_REGISTER_FN, 0x0051_9300);
    }

    #[test]
    fn r624hk_488550_rebuild_index_array() {
        assert_pin(11);
        assert_eq!(R624HK_EAS[11], 0x0048_8550);
        assert_eq!(R624HK_SIZES[11], 201);
        assert_eq!(R624HK_488550_ALLOC_TAG_DUMP, b"");
        assert_eq!(R624HK_488550_ALLOC_ALIGN, 0x10);
        assert_eq!(R624HK_488550_INDEX_STRIDE, 4);
        // (count, old_ptr, alloc) -> (new_ptr, freed_old, return value; 1 = a1)
        let rebuild = |count: u32, old: u32, alloc: Option<u32>| -> (u32, Option<u32>, u32) {
            if count == 0 {
                let freed = if old != 0 { Some(old) } else { None };
                return (0, freed, 1);
            }
            match alloc {
                None => (old, None, 0),
                Some(new) => {
                    let freed = if old != 0 { Some(old) } else { None };
                    (new, freed, new)
                }
            }
        };
        assert_eq!(rebuild(0, 0x1000, None), (0, Some(0x1000), 1));
        assert_eq!(rebuild(0, 0, None), (0, None, 1));
        assert_eq!(
            rebuild(3, 0x1000, Some(0x2000)),
            (0x2000, Some(0x1000), 0x2000)
        );
        assert_eq!(rebuild(3, 0x1000, None), (0x1000, None, 0));
        assert_eq!(rebuild(3, 0, Some(0x2000)), (0x2000, None, 0x2000));
        let indices: Vec<u32> = (0..3).collect();
        assert_eq!(indices, vec![0, 1, 2]);
        assert_eq!(4 * 3, 12);
        assert_eq!(R624HK_488550_ALLOC_FN, 0x0054_5990);
        assert_eq!(R624HK_488550_FREE_FN, 0x0054_5B30);
    }

    #[test]
    fn r624hk_54c560_rotate_basis_pair_by_turn_fraction() {
        assert_pin(12);
        assert_eq!(R624HK_EAS[12], 0x0054_C560);
        assert_eq!(R624HK_SIZES[12], 201);
        let turn = f64::from_bits(R624HK_54C560_TURN_DOUBLE_BITS);
        assert!((turn - 6.283184714).abs() < 1e-12);
        assert_eq!(R624HK_54C560_ALIAS_BYTES, 36);
        let rotate = |inp: [f32; 9], angle: f32| -> [f32; 9] {
            let s = ((angle as f64) * turn).sin() as f32;
            let c = ((angle as f64) * turn).cos() as f32;
            let mut o = inp;
            for i in 0..3 {
                o[3 + i] = inp[3 + i] * c - inp[6 + i] * s;
                o[6 + i] = inp[6 + i] * c + inp[3 + i] * s;
            }
            o
        };
        let inp = [1.0f32, 2.0, 3.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0];
        assert_eq!(rotate(inp, 0.0), inp);
        let q = rotate(inp, R624HK_54C560_TURN_QUARTER);
        for i in 0..3 {
            assert!((q[i] - inp[i]).abs() < 1e-7);
        }
        assert!(q[3].abs() < 1e-6);
        assert!((q[4] + 1.0).abs() < 1e-6);
        assert!(q[5].abs() < 1e-7);
        assert!((q[6] - 1.0).abs() < 1e-6);
        assert!(q[7].abs() < 1e-6);
        assert!(q[8].abs() < 1e-7);
        // In-place call copies the 36-byte source first and yields the same.
        let mut alias = inp;
        alias = rotate(alias, R624HK_54C560_TURN_QUARTER);
        assert_eq!(alias, q);
        assert_eq!(R624HK_54C560_TRIG_FN, 0x0054_7200);
    }

    #[test]
    fn r624hk_494f70_hide_flags_until_first_missing() {
        assert_pin(13);
        assert_eq!(R624HK_EAS[13], 0x0049_4F70);
        assert_eq!(R624HK_SIZES[13], 202);
        assert_eq!(R624HK_494F70_FLAG_FIELD, 8);
        assert_eq!(R624HK_494F70_FLAG_BIT, 0x80);
        assert_eq!(R624HK_494F70_NAMES.len(), 6);
        assert_eq!(R624HK_494F70_NAMES[0].len() + 1, 7);
        assert_eq!(R624HK_494F70_NAME_VAS[1], R624HK_494F70_NAME_VAS[0] + 7);
        assert_eq!(R624HK_494F70_NAME_VAS[2], R624HK_494F70_NAME_VAS[1] + 10);
        assert_eq!(R624HK_494F70_NAME_VAS[3], R624HK_494F70_NAME_VAS[2] + 8);
        assert_eq!(R624HK_494F70_NAME_VAS[4], R624HK_494F70_NAME_VAS[3] + 8);
        assert_eq!(R624HK_494F70_NAME_VAS[5], R624HK_494F70_NAME_VAS[4] + 8);
        let run = |present: [bool; 6]| -> ([u8; 6], usize, Option<usize>) {
            let mut flags = [0u8; 6];
            let mut lookups = 0;
            for i in 0..6 {
                lookups += 1;
                if !present[i] {
                    return (flags, lookups, None);
                }
                flags[i] |= R624HK_494F70_FLAG_BIT;
            }
            (flags, lookups, Some(5))
        };
        let (flags, lookups, last) = run([true; 6]);
        assert_eq!(flags, [0x80u8; 6]);
        assert_eq!((lookups, last), (6, Some(5)));
        let (flags, lookups, last) = run([true, true, false, true, true, true]);
        assert_eq!(flags, [0x80, 0x80, 0, 0, 0, 0]);
        assert_eq!((lookups, last), (3, None));
        let (flags, lookups, last) = run([false; 6]);
        assert_eq!(flags, [0u8; 6]);
        assert_eq!((lookups, last), (1, None));
        assert_eq!(R624HK_494F70_LOOKUP_FN, 0x0047_EE80);
    }
}
