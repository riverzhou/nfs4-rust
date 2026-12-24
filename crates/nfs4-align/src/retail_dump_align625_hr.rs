//! Round 625 Batch HR -- dump-numeric alignment of 26 functions (237-248 B).
//!
//! Evidence: every code pin and global value below was read through
//! `tools/research/dump_align_kit.py` (ranges-mapped sparse dumps; never raw VA
//! indexing). All 26 bodies are byte-identical in 7/7 dumps. Dump globals quoted
//! by the tests were read through the same kit; immediate constants and branch
//! layouts were taken from the Capstone disassembly of the pinned bytes, with the
//! Hex-Rays bodies as a guide (a few bodies need the disassembly for exact branch
//! order, e.g. `sub_4D5A60` and `sub_453170`).

#![allow(dead_code)]

pub const R625HR_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R625HR_NAMES: [&str; 26] = [
    "sub_5651A8",
    "sub_42DDD0",
    "sub_42A170",
    "sub_5099C0",
    "sub_4F7CE0",
    "sub_502F40",
    "sub_4828E0",
    "sub_49CB30",
    "sub_49CC30",
    "sub_514FF0",
    "sub_5285B0",
    "sub_462500",
    "sub_563AD0",
    "sub_514660",
    "sub_5174A0",
    "sub_530430",
    "sub_5307F0",
    "sub_5748E0",
    "sub_482CF0",
    "sub_519C50",
    "sub_453170",
    "sub_45E1B0",
    "sub_476CB0",
    "sub_5649F1",
    "sub_40D0E0",
    "sub_4D5A60",
];

pub const R625HR_EAS: [u32; 26] = [
    0x0056_51A8,
    0x0042_DDD0,
    0x0042_A170,
    0x0050_99C0,
    0x004F_7CE0,
    0x0050_2F40,
    0x0048_28E0,
    0x0049_CB30,
    0x0049_CC30,
    0x0051_4FF0,
    0x0052_85B0,
    0x0046_2500,
    0x0056_3AD0,
    0x0051_4660,
    0x0051_74A0,
    0x0053_0430,
    0x0053_07F0,
    0x0057_48E0,
    0x0048_2CF0,
    0x0051_9C50,
    0x0045_3170,
    0x0045_E1B0,
    0x0047_6CB0,
    0x0056_49F1,
    0x0040_D0E0,
    0x004D_5A60,
];

pub const R625HR_SIZES: [u16; 26] = [
    237, 238, 240, 240, 241, 241, 242, 242, 242, 242, 242, 243, 243, 244, 244, 244, 244, 244, 245,
    246, 247, 247, 247, 247, 248, 248,
];

pub const R625HR_CODE_SHA256: [&str; 26] = [
    "965f999251e8d1388e05f0d4392404b85c13870624817c466de157494a460689",
    "86914bd7c8607774653f691198bbee13bba19fac380d23559e2ea3b928bd372b",
    "d90b1a9a17ffb823e79c287ac51a58a970472efbe7708b3263aef70a1ae554bf",
    "97c10b1d7663397c735399c45a7db2efef9a0ffaaf162f1c7aa7d086a336ca5c",
    "6b080190d3d3bcf787f491c797bfb36e55c3b886fd4d63bd9f4503d73d6dc40a",
    "2d79f3e718f69ee58d4ab335173a4a03bc17dc8fb81943b3812cd9bad12b564b",
    "7bf2c9915d14e230cbccf93d9beba8c738357895f5e3382f786cd30c5c9bcc57",
    "2178a9fa47151daf3a5aef61bb2d8558a2d09489aac37d183ad0478e4878594c",
    "1d8fd07764832850fb4801eacc38c5b99ad0619ae4f919d67142fb4278da49b7",
    "531438f87a68819f610aa307d0d94e75f0dba1628d1a5d900b22fff9e1335ff7",
    "930be4c835b9dc2226927c61c38f2d0e7aa55747a984b75b33db8d8b8a2f346a",
    "4d88eac01de553503b0492e361d004a47db7968280f01fa94fe934daaa62a675",
    "c006e2667720230cba7aa0f8834077fd42e1b3ed25fab9323f45122a9e3ccbec",
    "8858d9b61b6998249bb57e3018907a8da648ee726fa3725b0652acc1ea21ad81",
    "f71b5bbfc3b5945641ca6843f32e223b671ecc6e96f7ca7fd67cb72df43347a6",
    "3d66dd844a21cea7069446b2ca2cfabbc909b728d3b79ba8a8a96f6ddef2fd16",
    "0450eb05f9aa47aa49402b8c0f3d15b4a7e8a92b748c3361dcae74be35040ea5",
    "25eb75100b93c9fbaed47b6296c6fa12f8618d9850805c89f7aac5e0f7f12b94",
    "a7b487b38a721a7b49073bb0411b459948805d4e63d481b5f098d86e91bd6d8c",
    "72f9188909b15724b3cf6c0a10d5ae8801555e6aeea528f73408f8a6288ddc1d",
    "99e372e5f421a755bad4e32ca111a6947e299a3b2485e169acc7fdce8d4444e7",
    "7755e4150ec539cd75a0f38f954dd607cf759ebfb759e776efa451dc5a000750",
    "fe31dfd7e3e673f9459eccbca8c69f45655d0e972b70d25ea79fbf21e506ceef",
    "cbd7b49fd78eb5f7dc27b1daba9597f4456cb3c9634f7b64dcc56d725bf7c0cd",
    "1764fb218ee2a7f01bbaca3ef123886e46b610aeabe698217326a4b68912c09a",
    "52c51f09dbc03a3603b60ebec5a5f26eb6c7221d8cc4c928ad6436e485eea4f9",
];

pub const R625HR_CODE_FNV64: [u64; 26] = [
    0x439F05D88AF0AF44,
    0x54B0F88ABCD38B45,
    0xB75FAB153BE1FABD,
    0x11B86A57AB80BE9A,
    0xCB3C161FA0A91D20,
    0x6909E69B3AE73818,
    0x77BF617B4BF97C1C,
    0xDED7F956C395169E,
    0xA4F7E04D116843BE,
    0x6DD4604619A4B3A4,
    0x4D4D06803F1F7B42,
    0xEB31667DD4C268A6,
    0x8C23636B38E58F0C,
    0x6B8BC8AC5E2DF2A5,
    0xAE245531ED1A08A6,
    0x51A06686BD707921,
    0x1A7EAF0570688005,
    0x7B19A1A65BF2B64A,
    0x14C959D1755FA611,
    0x289FB8559937B130,
    0x5C2CABAB55CB081,
    0xA89850CBF67E597,
    0x87684FA6168D712C,
    0xC8EAB4610129BAC7,
    0x8F2C8DDA5A19C4C3,
    0xC5986CCB4B9ABA1,
];

/// Every one of the 26 bodies is identical in all seven dumps.
pub const R625HR_CODE_SAME: [bool; 26] = [true; 26];

// ---------------------------------------------------------------------------
// sub_5651A8: re-initialise three static work buffers and run two callbacks.
// ---------------------------------------------------------------------------
pub const R625HR_5651A8_BASES_DUMP: [u32; 3] = [0x009F_0420, 0x009F_0C28, 0x009F_4D90];
pub const R625HR_5651A8_CB1_DUMP: [u32; 7] = [0x0057_B220; 7];
pub const R625HR_5651A8_CB2_DUMP: [u32; 7] = [
    0x0054_B488,
    0x0054_B488,
    0x0054_B488,
    0x0054_B488,
    0x0054_B488,
    0,
    0x0054_B488,
];
pub const R625HR_5651A8_9F0414_DUMP: [u32; 7] = [0x0056_4E04; 7];
pub const R625HR_5651A8_9F0354: u32 = 0x0057_B220;
pub const R625HR_5651A8_9F0358: u32 = 0x0054_B488;
pub const R625HR_5651A8_9F0414: u32 = 0x0056_4E04;
pub const R625HR_5651A8_CLEAR_BASE: u32 = 0x009F_47C8;
pub const R625HR_5651A8_CLEAR_STRIDE: u32 = 0x0DE4;
pub const R625HR_5651A8_CLEAR_STOP: u32 = 0x1BC80;
pub const R625HR_5651A8_CLEAR_COUNT: u32 = 32;
pub const R625HR_5651A8_FILL_LEN: u32 = 512;
pub const R625HR_5651A8_PRE_CALLS: [u32; 4] = [0x0057_C240, 0x0057_C320, 0x0057_C480, 0x0057_C560];
pub const R625HR_5651A8_MID_CALLS: [u32; 2] = [0x0056_5014, 0x0056_5298];

// ---------------------------------------------------------------------------
// sub_42DDD0: alpha ramp 127*(limit-a5)/limit and the zero-alpha fallback.
// ---------------------------------------------------------------------------
pub const R625HR_42DDD0_5AEBF4_DUMP: [u32; 7] = [1; 7];
pub const R625HR_42DDD0_7C4BE4_DUMP: [u32; 7] = [0; 7];
pub const R625HR_42DDD0_5CF1F4_DUMP: [i32; 7] = [-1, -1, -1, -1, -1, 0, -1];
pub const R625HR_42DDD0_LIMIT_NORMAL: i32 = 5625;
pub const R625HR_42DDD0_LIMIT_FAST: i32 = 10000;
pub const R625HR_42DDD0_ALPHA_MAX: i32 = 127;
pub const R625HR_42DDD0_PRODUCT_SHIFT: i32 = 16;

// ---------------------------------------------------------------------------
// sub_42A170: pick the racer whose +0x2A4 state is one less than the input's.
// ---------------------------------------------------------------------------
pub const R625HR_42A170_COUNT_DUMP: [u32; 7] = [8, 8, 8, 8, 8, 0, 8];
pub const R625HR_42A170_RACERS: [u32; 8] = [
    0x0066_1D98,
    0x0066_286C,
    0x0066_3340,
    0x0066_3E14,
    0x0066_48E8,
    0x0066_53BC,
    0x0066_5E90,
    0x0066_6964,
];
pub const R625HR_42A170_FIELD_2A4: [u32; 8] = [8, 7, 6, 5, 4, 3, 2, 1];
pub const R625HR_42A170_7C4D30_DUMP: [u32; 7] = [0; 7];
pub const R625HR_42A170_7C4BF4_DUMP: [u32; 7] = [0; 7];
pub const R625HR_42A170_7C4BEC_DUMP: [u32; 7] = [0; 7];
pub const R625HR_42A170_FLAG_MASK: u32 = 0x40;
pub const R625HR_42A170_REJECT_TYPES: [u32; 4] = [1, 4, 18, 31];
pub const R625HR_42A170_BYTE_1F8_MASK: u8 = 4;
pub const R625HR_42A170_SET_5A9: u8 = 1;
pub const R625HR_42A170_SET_A0C: u8 = 0x0F;
pub const R625HR_42A170_OFF_2A4: usize = 0x2A4;
pub const R625HR_42A170_OFF_1E8: usize = 0x1E8;
pub const R625HR_42A170_OFF_5A9: usize = 0x5A9;
pub const R625HR_42A170_OFF_A0C: usize = 0xA0C;

// ---------------------------------------------------------------------------
// sub_5099C0: build four sign-flipped points, transform them, override y.
// ---------------------------------------------------------------------------
pub const R625HR_5099C0_SRC_OFF: usize = 0x90;
pub const R625HR_5099C0_TRANSLATE_OFF: usize = 0x08;
pub const R625HR_5099C0_MATRIX_OFF: usize = 0x34;
pub const R625HR_5099C0_MATRIX2_OFF: usize = 0xA4;
pub const R625HR_5099C0_ORIGIN_OFF: usize = 0xC8;
pub const R625HR_5099C0_COUNT: usize = 4;
pub const R625HR_5099C0_STRIDE: usize = 12;
pub const R625HR_5099C0_ROW_SIGNS: [[i8; 3]; 4] =
    [[-1, -1, 1], [1, -1, 1], [1, -1, -1], [-1, -1, -1]];

// ---------------------------------------------------------------------------
// sub_4F7CE0: probe seven init stages; choose one of two grade-word groups.
// ---------------------------------------------------------------------------
pub const R625HR_4F7CE0_825DAC_DUMP: [u32; 7] = [0; 7];
pub const R625HR_4F7CE0_825DB0_DUMP: [u32; 7] = [0; 7];
pub const R625HR_4F7CE0_825DB4_DUMP: [u32; 7] = [0; 7];
pub const R625HR_4F7CE0_WORD_5B462E_DUMP: [u16; 7] = [711; 7];
pub const R625HR_4F7CE0_WORD_5B4632_DUMP: [u16; 7] = [713; 7];
pub const R625HR_4F7CE0_WORD_5B4638_DUMP: [u16; 7] = [716; 7];
pub const R625HR_4F7CE0_WORD_5B463C_DUMP: [u16; 7] = [718; 7];
pub const R625HR_4F7CE0_GROUP_A: [u16; 4] = [729, 730, 731, 732];
pub const R625HR_4F7CE0_GROUP_B: [u16; 4] = [733, 734, 735, 736];
pub const R625HR_4F7CE0_PROBES: [u32; 7] = [
    0x0050_5320,
    0x0050_5340,
    0x0050_5360,
    0x0050_53E0,
    0x0050_5380,
    0x0050_53A0,
    0x0050_53C0,
];

// ---------------------------------------------------------------------------
// sub_502F40: copy a1, strtok by ", \t\n\r", sscanf %d into width-sized slots.
// ---------------------------------------------------------------------------
pub const R625HR_502F40_SEP1: u32 = 0x0059_BE68;
pub const R625HR_502F40_SEP2: u32 = 0x0059_BE71;
pub const R625HR_502F40_FMT: u32 = 0x0059_BE6E;
pub const R625HR_502F40_SEP_BYTES: &[u8] = b", \t\n\r";
pub const R625HR_502F40_FMT_BYTES: &[u8] = b"%d";
pub const R625HR_502F40_BUF_LEN: usize = 0x404;

// ---------------------------------------------------------------------------
// sub_4828E0: lay out up to five text rows in the 0x726E20/0x726E24 tables.
// ---------------------------------------------------------------------------
pub const R625HR_4828E0_726EA0_DW_DUMP: [u32; 7] = [0; 7];
pub const R625HR_4828E0_726EA4_DUMP: [u32; 7] = [0; 7];
pub const R625HR_4828E0_729284_DUMP: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
pub const R625HR_4828E0_726E20_FIRST_DUMP: [u32; 7] = [0; 7];
pub const R625HR_4828E0_726E24_FIRST_DUMP: [u32; 7] = [0; 7];
pub const R625HR_4828E0_ROW_X: u32 = 0x0072_6E20;
pub const R625HR_4828E0_ROW_WH: u32 = 0x0072_6E24;
pub const R625HR_4828E0_ROW_STRIDE: usize = 8;
pub const R625HR_4828E0_MAX_ROWS: i32 = 6;
pub const R625HR_4828E0_H_NORMAL: u16 = 30;
pub const R625HR_4828E0_H_DIALOG: u16 = 18;

// ---------------------------------------------------------------------------
// sub_49CB30 / sub_49CC30: mirrored gate (>= / >) + 4-dword vector check.
// ---------------------------------------------------------------------------
pub const R625HR_49C_7C4B80_DUMP: [u32; 7] = [1; 7];
pub const R625HR_49C_7C4B40_DUMP: [u32; 7] = [10; 7];
pub const R625HR_49C_72B450_DUMP: [u32; 7] = [0; 7];
pub const R625HR_49C_72B4F4_DUMP: [f32; 7] = [0.0; 7];
pub const R625HR_49C_72B570_DUMP: [f32; 7] = [0.0; 7];
pub const R625HR_49C_72B574_DUMP: [f32; 7] = [0.0; 7];
pub const R625HR_49C_72B578_DUMP: [f32; 7] = [0.0; 7];
pub const R625HR_49C_72B57C_DUMP: [f32; 7] = [0.0; 7];
pub const R625HR_49CB30_VEC_DUMP: [[u32; 7]; 4] = [[0; 7]; 4];
pub const R625HR_49CB30_72B588_DUMP: [u32; 7] = [0; 7];
pub const R625HR_49CC30_72B58C_DUMP: [u32; 7] = [0; 7];
pub const R625HR_49C_VEC_A: u32 = 0x0072_B4B4;
pub const R625HR_49C_VEC_B: u32 = 0x0072_B4C4;
pub const R625HR_49C_THRESH_A: u32 = 0x0072_B578;
pub const R625HR_49C_THRESH_B: u32 = 0x0072_B57C;
pub const R625HR_49C_SIGN_MASK: u32 = 0x7FFF_FFFF;
pub const R625HR_49C_FLAG_A: u32 = 0x0072_B588;
pub const R625HR_49C_FLAG_B: u32 = 0x0072_B58C;

// ---------------------------------------------------------------------------
// sub_514FF0: 7-dword event descriptor {3 callbacks, 0, 832, 0, 1}.
// ---------------------------------------------------------------------------
pub const R625HR_514FF0_DESC: [u32; 7] = [0x0051_5270, 0x0051_5E10, 0x0051_5200, 0, 832, 0, 1];
pub const R625HR_514FF0_DESC_LEN: usize = 0x1C;
pub const R625HR_514FF0_8526B8_DUMP: [u32; 7] = [0; 7];
pub const R625HR_514FF0_853568_DUMP: [u32; 7] = [0; 7];
pub const R625HR_514FF0_7C4BEC_DUMP: [u32; 7] = [0; 7];
pub const R625HR_514FF0_826518_DUMP: [u32; 7] = [0; 7];
pub const R625HR_514FF0_FINAL_7C4BEC: u32 = 4;
pub const R625HR_514FF0_FINAL_826518: u32 = 3;

// ---------------------------------------------------------------------------
// sub_5285B0: 200 countdown slots per player; counter index 16*v2+v1.
// ---------------------------------------------------------------------------
pub const R625HR_5285B0_BASE: u32 = 0x0089_236C;
pub const R625HR_5285B0_COUNTERS: u32 = 0x0089_812C;
pub const R625HR_5285B0_SLOTS: usize = 200;
pub const R625HR_5285B0_SLOT_STRIDE: usize = 60;
pub const R625HR_5285B0_PLAYER_STRIDE: usize = 12000;
pub const R625HR_5285B0_PTR_FIELD: usize = 0x70;
pub const R625HR_5285B0_MULT_FIELD: usize = 0x83;
pub const R625HR_5285B0_BYTE_2B: usize = 0x2B;
pub const R625HR_5285B0_MAX_TYPE: i32 = 16;
pub const R625HR_5285B0_ZERO_REGION_LEN: usize = 0x5DC0 + 0x80;
pub const R625HR_5285B0_NONZERO_BYTES_DUMP: [u32; 7] = [0; 7];

// ---------------------------------------------------------------------------
// sub_462500: menu rows "A00".."A03" and the selected row flags.
// ---------------------------------------------------------------------------
pub const R625HR_462500_5B21E4_PTR: u32 = 0x0069_F44C;
pub const R625HR_462500_5B21E4_DUMP: [u32; 7] = [0x0069_F44C; 7];
pub const R625HR_462500_FIELD_74_DUMP: [u32; 7] = [0; 7];
pub const R625HR_462500_V9_DUMP: [u32; 7] = [0; 7];
pub const R625HR_462500_7C4CE0_DUMP: [u32; 7] = [1; 7];
pub const R625HR_462500_7C4B80_DUMP: [u32; 7] = [1; 7];
pub const R625HR_462500_FMT_A: u32 = 0x0059_3C29;
pub const R625HR_462500_FMT_B: u32 = 0x0059_3C2F;
pub const R625HR_462500_FMT_BYTES: &[u8] = b"A%02d";
pub const R625HR_462500_MENU_ITEMS: usize = 4;
pub const R625HR_462500_BIT_80: u8 = 0x80;
pub const R625HR_462500_BIT_08: u8 = 8;
pub const R625HR_462500_FLAG_OFF_8: usize = 8;
pub const R625HR_462500_FLAG_OFF_B: usize = 11;

// ---------------------------------------------------------------------------
// sub_563AD0: fix up relative dwords of a scene record; 771-dword scratch.
// ---------------------------------------------------------------------------
pub const R625HR_563AD0_HEADER_TYPE: usize = 4;
pub const R625HR_563AD0_HEADER_COUNT: usize = 6;
pub const R625HR_563AD0_ARR_NORMAL: usize = 0x0C;
pub const R625HR_563AD0_ARR_TYPE4: usize = 0x14;
pub const R625HR_563AD0_TABLE_DWORDS: usize = 771;
pub const R625HR_563AD0_TABLE_STRIDE: usize = 3;
pub const R625HR_563AD0_TABLE_LAST: usize = 768;
pub const R625HR_563AD0_TABLE_SLOTS: usize = 256;
pub const R625HR_563AD0_OK: i32 = 7;
pub const R625HR_563AD0_FAIL: i32 = 8;

// ---------------------------------------------------------------------------
// sub_514660: "Creating persona" step + copy 0x85292C -> 0x853570.
// ---------------------------------------------------------------------------
pub const R625HR_514660_MSG: u32 = 0x0059_E651;
pub const R625HR_514660_MSG_BYTES: &[u8] = b"Creating persona";
pub const R625HR_514660_SRC_STR: u32 = 0x0085_292C;
pub const R625HR_514660_DST_STR: u32 = 0x0085_3570;
pub const R625HR_514660_853568_DUMP: [u32; 7] = [0; 7];
pub const R625HR_514660_85356C_DUMP: [u32; 7] = [0; 7];
pub const R625HR_514660_SRC_BYTE_DUMP: [u8; 7] = [0; 7];
pub const R625HR_514660_DST_BYTE_DUMP: [u8; 7] = [0; 7];
pub const R625HR_514660_ERR: i32 = -17;

// ---------------------------------------------------------------------------
// sub_5174A0: send command 134/135 with up to five attempts; timeout 250.
// ---------------------------------------------------------------------------
pub const R625HR_5174A0_FN_DUMP: [u32; 7] = [0; 7];
pub const R625HR_5174A0_8535EC_DUMP: [u32; 7] = [0; 7];
pub const R625HR_5174A0_8535E8_DUMP: [u32; 7] = [0; 7];
pub const R625HR_5174A0_82650E_DUMP: [u16; 7] = [0; 7];
pub const R625HR_5174A0_TIMEOUT: i32 = 250;
pub const R625HR_5174A0_CMD_WITH_ARG: u32 = 134;
pub const R625HR_5174A0_CMD_NO_ARG: u32 = 135;
pub const R625HR_5174A0_RETRIES: i32 = 5;
pub const R625HR_5174A0_ARG_OFF: usize = 56;

// ---------------------------------------------------------------------------
// sub_530430 / sub_5307F0: bilinear-nearest tile sampler (rint, alpha test).
// ---------------------------------------------------------------------------
pub const R625HR_530430_ALPHA_MASK: u8 = 0xF0;
pub const R625HR_5307F0_ALPHA_SIGN: u8 = 0x80;
pub const R625HR_530_RINT: u32 = 0x0054_6C28;
pub const R625HR_530_MAX_SRC_W: u32 = 0x4000;
pub const R625HR_530_MAX_SRC_H: u32 = 0x2000;

// ---------------------------------------------------------------------------
// sub_5748E0: "SHP%dx%dx%d" shape lookup, header byte/word/word packing.
// ---------------------------------------------------------------------------
pub const R625HR_5748E0_DEFAULT_CODE: u32 = 16;
pub const R625HR_5748E0_FALLBACK_CODE: u32 = 8;
pub const R625HR_5748E0_MAX_W: u32 = 0x4000;
pub const R625HR_5748E0_MAX_H: u32 = 0x2000;
pub const R625HR_5748E0_FMT: u32 = 0x005A_ACA4;
pub const R625HR_5748E0_FMT_BYTES: &[u8] = b"SHP%dx%dx%d";
pub const R625HR_5748E0_5C3930_DUMP: [u32; 7] = [16; 7];
pub const R625HR_5748E0_5C39A4_DUMP: [u32; 7] = [0; 7];
pub const R625HR_5748E0_5C39B0_DUMP: [u32; 7] = [1; 7];
pub const R625HR_5748E0_HDR_W_OFF: usize = 4;
pub const R625HR_5748E0_HDR_H_OFF: usize = 6;
pub const R625HR_5748E0_FMT_EXTRA: u32 = 0x10;

// ---------------------------------------------------------------------------
// sub_482CF0: choose the active track/other index; message (36,127) on change.
// ---------------------------------------------------------------------------
pub const R625HR_482CF0_5B7614_DUMP: [u32; 7] = [0; 7];
pub const R625HR_482CF0_5B761C_DUMP: [u32; 7] = [0xFFFF_FFFF; 7];
pub const R625HR_482CF0_726CF0_DUMP: [u32; 7] = [5; 7];
pub const R625HR_482CF0_726E50_DUMP: [u32; 7] = [0; 7];
pub const R625HR_482CF0_726C20_DUMP: [u32; 7] = [1; 7];
pub const R625HR_482CF0_726C24_DUMP: [u32; 7] = [0x0072_B6A4; 7];
pub const R625HR_482CF0_726C50_DUMP: [f32; 7] = [127.5; 7];
pub const R625HR_482CF0_MSG: [i32; 2] = [36, 127];
pub const R625HR_482CF0_CALLS: [u32; 4] = [0x0048_01D0, 0x0048_0BB0, 0x0048_29E0, 0x0048_0C70];

// ---------------------------------------------------------------------------
// sub_519C50: layout step 8539F8/40 (or 32 when 8287C0 bit0), 7C3D5C branch.
// ---------------------------------------------------------------------------
pub const R625HR_519C50_8287C0_DUMP: [u32; 7] = [8; 7];
pub const R625HR_519C50_8539F8_DUMP: [u32; 7] = [3840, 3840, 3840, 3840, 3840, 640, 3840];
pub const R625HR_519C50_853A28_DUMP: [u32; 7] = [3840, 3840, 3840, 3840, 3840, 640, 3840];
pub const R625HR_519C50_7C3D5C_DUMP: [u32; 7] = [1; 7];
pub const R625HR_519C50_7C4BEC_DUMP: [u32; 7] = [0; 7];
pub const R625HR_519C50_7C3D54_DUMP: [u32; 7] = [1; 7];
pub const R625HR_519C50_853A44_DUMP: [u32; 7] = [0; 7];
pub const R625HR_519C50_853A4C_DUMP: [u32; 7] = [1080, 1080, 1080, 1080, 1080, 240, 1080];
pub const R625HR_519C50_853A64_DUMP: [u32; 7] = [1080, 1080, 1080, 1080, 1080, 240, 1080];
pub const R625HR_519C50_853A6C_DUMP: [u32; 7] = [1080, 1080, 1080, 1080, 1080, 240, 1080];
pub const R625HR_519C50_8539CC_DUMP: [u32; 7] = [
    0xFFFF_FE1A,
    0xFFFF_FE5D,
    0xFFFF_FE59,
    0xFFFF_FDA2,
    0xFFFF_FDA0,
    2,
    0xFFFF_FE3F,
];
pub const R625HR_519C50_FAST_STEP: i32 = 32;
pub const R625HR_519C50_NORMAL_DIV: i32 = 40;
pub const R625HR_519C50_END_ADD: u32 = 2;
pub const R625HR_519C50_FN_SLOW: u32 = 0x0051_9E60;
pub const R625HR_519C50_FN_FAST: u32 = 0x0051_9D50;

// ---------------------------------------------------------------------------
// sub_453170: fseek(END) then 2/80/2/40/4(/count) fwrite of racer[i] blobs.
// ---------------------------------------------------------------------------
pub const R625HR_453170_RACERS: [u32; 8] = R625HR_42A170_RACERS;
pub const R625HR_453170_TABLE_DUMP: [u32; 7] = [0x0066_1D98; 7];
pub const R625HR_453170_LEN_A: u32 = 0x50;
pub const R625HR_453170_LEN_B: u32 = 0x28;
pub const R625HR_453170_OFF_A: usize = 0xA74;
pub const R625HR_453170_OFF_B: usize = 0x558;
pub const R625HR_453170_REC_A_SHA256: &str =
    "5b6fb58e61fa475939767d68a446f97f1bff02c0e5935a3ea8bb51e6515783d8";
pub const R625HR_453170_REC_B_SHA256: &str =
    "2c34ce1df23b838c5abf2a7f6437cca3d3067ed509ff25f11df6b11b582b51eb";

// ---------------------------------------------------------------------------
// sub_45E1B0: add an object to 0x68146C and test the 8/12/16/0x9C box overlap.
// ---------------------------------------------------------------------------
pub const R625HR_45E1B0_TABLE_DUMP: [u32; 8] = R625HR_42A170_RACERS;
pub const R625HR_45E1B0_COUNT_DUMP: [u32; 7] = [8, 0, 0, 8, 0, 0, 0];
pub const R625HR_45E1B0_7C4D24_DUMP: [u32; 7] = [0; 7];
pub const R625HR_45E1B0_82651C_DUMP: [u32; 7] = [0; 7];
pub const R625HR_45E1B0_8527C4_DUMP: [u32; 7] = [0; 7];
pub const R625HR_45E1B0_R0_POS_BITS: [u32; 3] = [0xC2A1_9404, 0x4104_9BF5, 0x4281_E6C1];
pub const R625HR_45E1B0_R0_R_BITS: u32 = 0x4021_CB66;
pub const R625HR_45E1B0_R1_POS_BITS: [u32; 3] = [0xC28E_250D, 0x40CA_6F5E, 0x424F_348E];
pub const R625HR_45E1B0_R1_R_BITS: u32 = 0x4025_A363;
pub const R625HR_45E1B0_OFF_X: usize = 8;
pub const R625HR_45E1B0_OFF_Y: usize = 12;
pub const R625HR_45E1B0_OFF_Z: usize = 16;
pub const R625HR_45E1B0_OFF_R: usize = 0x9C;
pub const R625HR_45E1B0_OFF_FLAG6: usize = 6;
pub const R625HR_45E1B0_OFF_ID: usize = 0x1E8;

// ---------------------------------------------------------------------------
// sub_476CB0: "%s" then a switch on *(a2+0x18) appending " - %s".
// ---------------------------------------------------------------------------
pub const R625HR_476CB0_JT: [u32; 7] = [
    0x0047_6D01,
    0x0047_6D29,
    0x0047_6DA1,
    0x0047_6D51,
    0x0047_6D84,
    0x0047_6DA1,
    0x0047_6DA1,
];
pub const R625HR_476CB0_FMT_BASE: u32 = 0x0059_468A;
pub const R625HR_476CB0_FMT_SUFFIX: [u32; 4] = [0x0059_468D, 0x0059_4693, 0x0059_4699, 0x0059_469F];
pub const R625HR_476CB0_FMT_BASE_BYTES: &[u8] = b"%s";
pub const R625HR_476CB0_SUFFIX_BYTES: &[u8] = b" - %s";
pub const R625HR_476CB0_CASE_FIELD: usize = 0x18;
pub const R625HR_476CB0_ARG_FIELD: usize = 0x1C;
pub const R625HR_476CB0_STR_OFF: usize = 0x2F4;

// ---------------------------------------------------------------------------
// sub_5649F1: align dest to 8 bytes (1/2/4), copy 32/8/4/2/1; returns end.
// ---------------------------------------------------------------------------
pub const R625HR_5649F1_ALIGN_MASK: u32 = 3;
pub const R625HR_5649F1_BLOCK: usize = 32;
pub const R625HR_5649F1_WORD: usize = 8;

// ---------------------------------------------------------------------------
// sub_40D0E0: forward-vector probe + call 40CF60(id,160) state machine.
// ---------------------------------------------------------------------------
pub const R625HR_40D0E0_FLAG_1F8: usize = 0x1F8;
pub const R625HR_40D0E0_FLAG_MASK: u8 = 2;
pub const R625HR_40D0E0_ABS_1AC: usize = 0x1AC;
pub const R625HR_40D0E0_MATRIX_OFF: usize = 0x34;
pub const R625HR_40D0E0_VEC_1B0: usize = 0x1B0;
pub const R625HR_40D0E0_STATE_834: usize = 0x834;
pub const R625HR_40D0E0_LIMIT_824: usize = 0x824;
pub const R625HR_40D0E0_LIMIT_BITS: i32 = 0x4120_0000;
pub const R625HR_40D0E0_ID: u32 = 160;

// ---------------------------------------------------------------------------
// sub_4D5A60: HUD text colour (0x9FFA0000/0x9FFAFA00) + centred layout.
// ---------------------------------------------------------------------------
pub const R625HR_4D5A60_7C4BEC_DUMP: [u32; 7] = [0; 7];
pub const R625HR_4D5A60_853A98_DUMP: [u32; 7] = [3840, 3840, 3840, 3840, 3840, 640, 3840];
pub const R625HR_4D5A60_853A9C_DUMP: [u32; 7] = [2160, 2160, 2160, 2160, 2160, 480, 2160];
pub const R625HR_4D5A60_7CB08C_BITS_DUMP: [u32; 7] = [
    0x4090_0000,
    0x4090_0000,
    0x4090_0000,
    0x4090_0000,
    0x4090_0000,
    0,
    0x4090_0000,
];
pub const R625HR_4D5A60_599A67_BITS_DUMP: [u32; 7] = [0x41C0_0000; 7];
pub const R625HR_4D5A60_7CB070_BITS_DUMP: [u32; 7] = [
    0x4066_6667,
    0x4066_6667,
    0x4066_6667,
    0x4066_6667,
    0x4066_6667,
    0,
    0x4066_6667,
];
pub const R625HR_4D5A60_5C09A0_DUMP: [u32; 7] = [
    0xFFC0_C0C0,
    0xFFC0_C0C0,
    0xFFC0_C0C0,
    0xFFC0_C0C0,
    0xFFC0_C0C0,
    0xFFFF_FFFF,
    0xFFFF_E440,
];
pub const R625HR_4D5A60_FIELD_A08: usize = 0xA08;
pub const R625HR_4D5A60_MIN_64: i32 = 0x40;
pub const R625HR_4D5A60_MAX_148: i32 = 0x94;
pub const R625HR_4D5A60_MOD_1F: i32 = 0x1F;
pub const R625HR_4D5A60_MOD_10: i32 = 0x10;
pub const R625HR_4D5A60_COLOR_A: u32 = 0x9FFA_0000;
pub const R625HR_4D5A60_COLOR_B: u32 = 0x9FFA_FA00;
pub const R625HR_4D5A60_STRING_ID: u32 = 0x381;
pub const R625HR_4D5A60_HALF: i32 = 2;

#[cfg(test)]
mod tests {
    use super::*;

    fn pin_ok(i: usize) {
        assert_eq!(R625HR_CODE_SHA256[i].len(), 64);
        assert_ne!(R625HR_CODE_FNV64[i], 0);
        assert!(R625HR_EAS[i] >= 0x0040_0000);
        assert!(R625HR_CODE_SAME[i]);
    }

    fn close(a: f32, b: f32, eps: f32) -> bool {
        (a - b).abs() <= eps
    }

    #[test]
    fn r625hr_table_names_eas_sizes() {
        assert_eq!(R625HR_DUMPS.len(), 7);
        assert_eq!(R625HR_NAMES.len(), 26);
        assert_eq!(R625HR_EAS.len(), 26);
        assert_eq!(R625HR_SIZES.len(), 26);
        assert_eq!(R625HR_CODE_SHA256.len(), 26);
        assert_eq!(R625HR_CODE_FNV64.len(), 26);
        assert_eq!(R625HR_CODE_SAME, [true; 26]);
        let expected_sizes: [u16; 26] = [
            237, 238, 240, 240, 241, 241, 242, 242, 242, 242, 242, 243, 243, 244, 244, 244, 244,
            244, 245, 246, 247, 247, 247, 247, 248, 248,
        ];
        for i in 0..26 {
            pin_ok(i);
            assert_eq!(R625HR_SIZES[i], expected_sizes[i]);
            assert_eq!(
                u32::from_str_radix(&R625HR_NAMES[i][4..], 16).unwrap(),
                R625HR_EAS[i]
            );
            assert!(R625HR_CODE_SHA256[i]
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()));
        }
        assert!(R625HR_SIZES.windows(2).all(|w| w[0] <= w[1]));
        assert_eq!(R625HR_EAS[0], 0x0056_51A8);
        assert_eq!(R625HR_EAS[25], 0x004D_5A60);
    }

    #[test]
    fn r625hr_5651a8_init_align_clear() {
        pin_ok(0);
        assert_eq!(R625HR_EAS[0], 0x0056_51A8);
        assert_eq!(R625HR_SIZES[0], 237);
        assert_eq!(
            R625HR_5651A8_BASES_DUMP,
            [0x009F_0420, 0x009F_0C28, 0x009F_4D90]
        );
        assert_eq!(R625HR_5651A8_CB1_DUMP, [0x0057_B220; 7]);
        assert_eq!(R625HR_5651A8_9F0414_DUMP, [0x0056_4E04; 7]);
        assert_eq!(R625HR_5651A8_9F0354, 0x0057_B220);
        assert_eq!(R625HR_5651A8_9F0358, 0x0054_B488);
        assert_eq!(R625HR_5651A8_9F0414, 0x0056_4E04);
        assert_eq!(R625HR_5651A8_CB2_DUMP[5], 0);
        for i in [0usize, 1, 2, 3, 4, 6] {
            assert_eq!(R625HR_5651A8_CB2_DUMP[i], 0x0054_B488);
        }
        for b in R625HR_5651A8_BASES_DUMP {
            assert_eq!(b % 8, 0);
        }
        assert_eq!(R625HR_5651A8_CLEAR_STRIDE, 3556);
        assert_eq!(R625HR_5651A8_CLEAR_STOP, 113792);
        assert_eq!(R625HR_5651A8_CLEAR_STOP / R625HR_5651A8_CLEAR_STRIDE, 32);
        assert_eq!(R625HR_5651A8_CLEAR_COUNT, 32);
        assert_eq!(R625HR_5651A8_FILL_LEN, 512);

        fn model(base: &mut [u32; 3], cb2: Option<u32>, a2: u32, log: &mut Vec<u32>) -> i32 {
            log.extend_from_slice(&R625HR_5651A8_PRE_CALLS);
            *base = [0x009F_0420, 0x009F_0C28, 0x009F_4D90];
            for p in base.iter_mut() {
                while *p % 8 != 0 {
                    *p += 1;
                }
            }
            log.push(R625HR_5651A8_MID_CALLS[0]);
            let saved_a2 = a2;
            log.push(R625HR_5651A8_MID_CALLS[1]);
            assert_eq!(saved_a2, a2);
            let mut i = 0u32;
            let mut count = 0u32;
            loop {
                i += R625HR_5651A8_CLEAR_STRIDE;
                count += 1;
                if i == R625HR_5651A8_CLEAR_STOP {
                    break;
                }
            }
            assert_eq!(count, R625HR_5651A8_CLEAR_COUNT);
            log.push(R625HR_5651A8_9F0354);
            if let Some(f) = cb2 {
                log.push(f);
            }
            0
        }

        let mut base = [0x009F_0421, 0x009F_0C29, 0x009F_4D91];
        let mut log = Vec::new();
        assert_eq!(
            model(&mut base, Some(0x0054_B488), 0xDEAD_BEEF, &mut log),
            0
        );
        assert_eq!(base, R625HR_5651A8_BASES_DUMP);
        assert_eq!(
            log,
            vec![
                0x0057_C240,
                0x0057_C320,
                0x0057_C480,
                0x0057_C560,
                0x0056_5014,
                0x0056_5298,
                0x0057_B220,
                0x0054_B488
            ]
        );
        let mut b2 = [0x009F_0420, 0x009F_0C28, 0x009F_4D90];
        let mut log2 = Vec::new();
        assert_eq!(model(&mut b2, None, 1, &mut log2), 0);
        assert_eq!(log2.len(), 7);
        assert_eq!(*log2.last().unwrap(), 0x0057_B220);
    }

    #[test]
    fn r625hr_42ddd0_alpha_and_fallback() {
        pin_ok(1);
        assert_eq!(R625HR_EAS[1], 0x0042_DDD0);
        assert_eq!(R625HR_SIZES[1], 238);
        assert_eq!(R625HR_42DDD0_5AEBF4_DUMP, [1; 7]);
        assert_eq!(R625HR_42DDD0_7C4BE4_DUMP, [0; 7]);
        assert_eq!(R625HR_42DDD0_5CF1F4_DUMP, [-1, -1, -1, -1, -1, 0, -1]);
        assert_eq!(R625HR_42DDD0_LIMIT_NORMAL, 5625);
        assert_eq!(R625HR_42DDD0_LIMIT_FAST, 10000);
        assert_eq!(R625HR_42DDD0_ALPHA_MAX, 127);
        assert_eq!(R625HR_42DDD0_PRODUCT_SHIFT, 16);

        fn alpha(fast: bool, a5: i32) -> i32 {
            let limit = if fast {
                R625HR_42DDD0_LIMIT_FAST
            } else {
                R625HR_42DDD0_LIMIT_NORMAL
            };
            let a = if a5 >= limit {
                0
            } else {
                (R625HR_42DDD0_ALPHA_MAX * (limit - a5)) / limit
            };
            a.min(R625HR_42DDD0_ALPHA_MAX)
        }
        let cases = [
            (false, 0, 127),
            (false, 1000, 104),
            (false, 5624, 0),
            (false, 5625, 0),
            (false, 6000, 0),
            (false, -100, 127),
            (true, 0, 127),
            (true, 5000, 63),
            (true, 9999, 0),
            (true, 10000, 0),
        ];
        for (fast, a5, want) in cases {
            assert_eq!(alpha(fast, a5), want, "fast={fast} a5={a5}");
        }

        fn trunc_prod(a3: i32, a4: i32) -> i32 {
            let p = a3.wrapping_mul(a4);
            (p as i64 / (1i64 << R625HR_42DDD0_PRODUCT_SHIFT)) as i32
        }
        let pcases = [
            (65535, 1, 0),
            (65536, 1, 1),
            (-65535, 1, 0),
            (-65536, 1, -1),
            (100, 1000, 1),
            (12345, 6789, 1278),
            (0x10000, 0x10000, 0),
        ];
        for (a3, a4, want) in pcases {
            assert_eq!(trunc_prod(a3, a4), want, "a3={a3} a4={a4}");
        }

        fn fallback(fast: bool, v11: i32, table_first: i32) -> &'static str {
            let a = alpha(fast, 5625);
            if a != 0 || v11 == -1 {
                "42ce90"
            } else if table_first != -1 {
                "42cdf0"
            } else {
                "return"
            }
        }
        assert_eq!(fallback(false, 0, R625HR_42DDD0_5CF1F4_DUMP[0]), "return");
        assert_eq!(fallback(false, 0, R625HR_42DDD0_5CF1F4_DUMP[5]), "42cdf0");
        assert_eq!(fallback(false, -1, -1), "42ce90");
        assert_eq!(fallback(true, 0, -1), "42ce90");
    }

    #[test]
    fn r625hr_42a170_target_lookup() {
        pin_ok(2);
        assert_eq!(R625HR_EAS[2], 0x0042_A170);
        assert_eq!(R625HR_SIZES[2], 240);
        assert_eq!(R625HR_42A170_COUNT_DUMP, [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(
            R625HR_42A170_RACERS,
            [
                0x0066_1D98,
                0x0066_286C,
                0x0066_3340,
                0x0066_3E14,
                0x0066_48E8,
                0x0066_53BC,
                0x0066_5E90,
                0x0066_6964
            ]
        );
        assert_eq!(R625HR_42A170_FIELD_2A4, [8, 7, 6, 5, 4, 3, 2, 1]);
        assert_eq!(R625HR_42A170_7C4D30_DUMP, [0; 7]);
        assert_eq!(R625HR_42A170_7C4BF4_DUMP, [0; 7]);
        assert_eq!(R625HR_42A170_7C4BEC_DUMP, [0; 7]);
        assert_eq!(R625HR_42A170_OFF_2A4, 676);
        assert_eq!(R625HR_42A170_OFF_1E8, 488);
        assert_eq!(R625HR_42A170_SET_5A9, 1);
        assert_eq!(R625HR_42A170_SET_A0C, 0x0F);
        assert_eq!(R625HR_42A170_REJECT_TYPES, [1, 4, 18, 31]);

        #[derive(Clone, Copy)]
        struct Out {
            result: i32,
            set_5a9: bool,
            set_a0c: bool,
        }
        fn model(
            idx: usize,
            fields: &[u32; 8],
            flag: u32,
            bf4: u32,
            bec: u32,
            byte1f8: u8,
            state_type: u32,
            count: i32,
        ) -> Out {
            let v4 = fields[idx];
            if v4 == 1 {
                return Out {
                    result: 1,
                    set_5a9: false,
                    set_a0c: false,
                };
            }
            let mut found: Option<usize> = None;
            for j in 0..count as usize {
                if fields[j] == v4 - 1 {
                    found = Some(j);
                }
            }
            let mut out = Out {
                result: count,
                set_5a9: false,
                set_a0c: false,
            };
            if (flag & R625HR_42A170_FLAG_MASK) == 0 || bf4 == 3 || bec > 1 {
                return out;
            }
            let Some(j) = found else {
                return out;
            };
            out.result = j as i32;
            if (byte1f8 & R625HR_42A170_BYTE_1F8_MASK) != 0 {
                return out;
            }
            if R625HR_42A170_REJECT_TYPES.contains(&state_type) {
                out.result = state_type as i32;
                return out;
            }
            out.set_5a9 = true;
            out.set_a0c = true;
            out
        }
        let o = model(0, &R625HR_42A170_FIELD_2A4, 0, 0, 0, 0, 7, 8);
        assert_eq!((o.result, o.set_5a9, o.set_a0c), (8, false, false));
        let o = model(0, &R625HR_42A170_FIELD_2A4, 0x40, 0, 0, 0, 7, 8);
        assert_eq!((o.result, o.set_5a9, o.set_a0c), (1, true, true));
        for t in R625HR_42A170_REJECT_TYPES {
            let o = model(0, &R625HR_42A170_FIELD_2A4, 0x40, 0, 0, 0, t, 8);
            assert_eq!(o.result, t as i32);
            assert!(!o.set_5a9 && !o.set_a0c);
        }
        let o = model(0, &R625HR_42A170_FIELD_2A4, 0x40, 0, 0, 4, 7, 8);
        assert_eq!((o.result, o.set_5a9), (1, false));
        let o = model(7, &R625HR_42A170_FIELD_2A4, 0x40, 0, 0, 0, 7, 8);
        assert_eq!((o.result, o.set_5a9), (1, false));
        let o = model(0, &R625HR_42A170_FIELD_2A4, 0x40, 3, 0, 0, 7, 8);
        assert_eq!((o.result, o.set_5a9), (8, false));
        let o = model(0, &R625HR_42A170_FIELD_2A4, 0x40, 0, 2, 0, 7, 8);
        assert_eq!((o.result, o.set_5a9), (8, false));
    }

    #[test]
    fn r625hr_5099c0_four_point_transform() {
        pin_ok(3);
        assert_eq!(R625HR_EAS[3], 0x0050_99C0);
        assert_eq!(R625HR_SIZES[3], 240);
        assert_eq!(R625HR_5099C0_COUNT, 4);
        assert_eq!(R625HR_5099C0_STRIDE, 12);
        assert_eq!(R625HR_5099C0_SRC_OFF, 0x90);
        assert_eq!(R625HR_5099C0_TRANSLATE_OFF, 0x08);
        assert_eq!(R625HR_5099C0_MATRIX_OFF, 0x34);
        assert_eq!(R625HR_5099C0_MATRIX2_OFF, 0xA4);
        assert_eq!(R625HR_5099C0_ORIGIN_OFF, 0xC8);
        assert_eq!(
            R625HR_5099C0_ROW_SIGNS,
            [[-1, -1, 1], [1, -1, 1], [1, -1, -1], [-1, -1, -1]]
        );

        fn mat_mul(m: &[f32; 9], p: &[f32; 3]) -> [f32; 3] {
            [
                m[0] * p[0] + m[1] * p[1] + m[2] * p[2],
                m[3] * p[0] + m[4] * p[1] + m[5] * p[2],
                m[6] * p[0] + m[7] * p[1] + m[8] * p[2],
            ]
        }
        fn transpose(m: &[f32; 9]) -> [f32; 9] {
            [m[0], m[3], m[6], m[1], m[4], m[7], m[2], m[5], m[8]]
        }
        fn y_override(m: &[f32; 9], origin: &[f32; 3], p: &[f32; 3]) -> f32 {
            let d = [p[0] - origin[0], p[1] - origin[1], p[2] - origin[2]];
            let t = mat_mul(&transpose(m), &d);
            let r = mat_mul(m, &t);
            r[1] + origin[1]
        }
        let v = [2.0f32, 3.0, 5.0];
        let pts: Vec<[f32; 3]> = R625HR_5099C0_ROW_SIGNS
            .iter()
            .map(|s| [s[0] as f32 * v[0], s[1] as f32 * v[1], s[2] as f32 * v[2]])
            .collect();
        assert_eq!(
            pts,
            vec![
                [-2.0, -3.0, 5.0],
                [2.0, -3.0, 5.0],
                [2.0, -3.0, -5.0],
                [-2.0, -3.0, -5.0]
            ]
        );
        let m = [1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let tr = [10.0f32, -4.0, 7.0];
        let mut out: Vec<[f32; 3]> = pts
            .iter()
            .map(|p| {
                let q = mat_mul(&m, p);
                [q[0] + tr[0], q[1] + tr[1], q[2] + tr[2]]
            })
            .collect();
        assert_eq!(
            out,
            vec![
                [8.0, -7.0, 12.0],
                [12.0, -7.0, 12.0],
                [12.0, -7.0, 2.0],
                [8.0, -7.0, 2.0]
            ]
        );
        let org = [0.0f32, 0.0, 0.0];
        for i in 0..4 {
            let y = y_override(&m, &org, &out[i]);
            assert!(close(y, pts[i][1] + tr[1], 1e-6));
            out[i][1] = y;
        }
        let m3 = [2.0f32, 0.0, 0.0, 0.0, 0.5, 0.0, 0.0, 0.0, 4.0];
        let org3 = [1.0f32, 2.0, 3.0];
        let p = [3.0f32, 6.0, 11.0];
        let got = y_override(&m3, &org3, &p);
        assert!(close(got, 3.0, 1e-6), "got {got}");
    }

    #[test]
    fn r625hr_4f7ce0_grade_words() {
        pin_ok(4);
        assert_eq!(R625HR_EAS[4], 0x004F_7CE0);
        assert_eq!(R625HR_SIZES[4], 241);
        assert_eq!(R625HR_4F7CE0_825DAC_DUMP, [0; 7]);
        assert_eq!(R625HR_4F7CE0_825DB0_DUMP, [0; 7]);
        assert_eq!(R625HR_4F7CE0_825DB4_DUMP, [0; 7]);
        assert_eq!(R625HR_4F7CE0_WORD_5B462E_DUMP, [711; 7]);
        assert_eq!(R625HR_4F7CE0_WORD_5B4632_DUMP, [713; 7]);
        assert_eq!(R625HR_4F7CE0_WORD_5B4638_DUMP, [716; 7]);
        assert_eq!(R625HR_4F7CE0_WORD_5B463C_DUMP, [718; 7]);
        assert_eq!(R625HR_4F7CE0_GROUP_A, [729, 730, 731, 732]);
        assert_eq!(R625HR_4F7CE0_GROUP_B, [733, 734, 735, 736]);

        #[derive(Clone, Default)]
        struct St {
            a: [u16; 4],
            flags: [u32; 3],
        }
        fn model(probe: [i32; 7], st: &mut St) -> i32 {
            if probe[0] != 0 {
                return probe[0];
            }
            if probe[1] != 0 {
                return probe[1];
            }
            if probe[2] != 0 {
                return probe[2];
            }
            if probe[3] != 0 {
                return probe[3];
            }
            if probe[4] != 0 {
                st.flags[2] = 1;
            }
            if probe[5] != 0 {
                st.flags[1] = 1;
            }
            let r = probe[6];
            if r != 0 {
                st.flags[0] = 1;
            }
            if st.flags[0] != 0 {
                st.a = R625HR_4F7CE0_GROUP_A;
                return r;
            }
            if st.flags[1] != 0 {
                st.a = R625HR_4F7CE0_GROUP_B;
                return 734;
            }
            r
        }
        let mut st = St {
            a: [711, 713, 716, 718],
            flags: [0; 3],
        };
        assert_eq!(model([0; 7], &mut st), 0);
        assert_eq!(st.a, [711, 713, 716, 718]);
        assert_eq!(model([0, 0, 0, 0, 1, 0, 0], &mut st), 0);
        assert_eq!((st.flags, st.a), ([0, 0, 1], [711, 713, 716, 718]));
        assert_eq!(model([0, 0, 0, 0, 0, 1, 0], &mut st), 734);
        assert_eq!((st.flags, st.a), ([0, 1, 1], [733, 734, 735, 736]));
        let mut st2 = St {
            a: [711, 713, 716, 718],
            flags: [0; 3],
        };
        assert_eq!(model([0, 0, 0, 0, 0, 0, 5], &mut st2), 5);
        assert_eq!((st2.flags, st2.a), ([1, 0, 0], [729, 730, 731, 732]));
        let mut st3 = St {
            a: [711, 713, 716, 718],
            flags: [1, 0, 0],
        };
        assert_eq!(model([0; 7], &mut st3), 0);
        assert_eq!(st3.a, [729, 730, 731, 732]);
        for i in 1..=4 {
            let mut s = St::default();
            assert_eq!(model([0, 0, 0, 0, 0, 0, i], &mut s), i);
        }
        assert_eq!(model([7, 0, 0, 0, 0, 0, 0], &mut St::default()), 7);
        assert_eq!(model([0, 8, 0, 0, 0, 0, 0], &mut St::default()), 8);
        assert_eq!(model([0, 0, 9, 0, 0, 0, 0], &mut St::default()), 9);
        assert_eq!(model([0, 0, 0, 10, 0, 0, 0], &mut St::default()), 10);
    }

    #[test]
    fn r625hr_502f40_parse_ints() {
        pin_ok(5);
        assert_eq!(R625HR_EAS[5], 0x0050_2F40);
        assert_eq!(R625HR_SIZES[5], 241);
        assert_eq!(R625HR_502F40_SEP1, 0x0059_BE68);
        assert_eq!(R625HR_502F40_SEP2, 0x0059_BE71);
        assert_eq!(R625HR_502F40_FMT, 0x0059_BE6E);
        assert_eq!(R625HR_502F40_SEP_BYTES, b", \t\n\r");
        assert_eq!(R625HR_502F40_FMT_BYTES, b"%d");
        assert_eq!(R625HR_502F40_BUF_LEN, 0x404);

        fn parse(s: &str, count: usize, width: usize) -> (Vec<u32>, bool) {
            let mut out = vec![0u32; count];
            let mut left = count;
            let seps = R625HR_502F40_SEP_BYTES;
            for tok in s.split(|c: char| seps.contains(&(c as u8))) {
                if left == 0 {
                    break;
                }
                if tok.is_empty() {
                    continue;
                }
                let Ok(v) = tok.parse::<i32>() else {
                    return (out, true);
                };
                let idx = count - left;
                let u = v as u32;
                match width {
                    1 => out[idx] = u & 0xFF,
                    2 => out[idx] = u & 0xFFFF,
                    4 => out[idx] = u,
                    _ => {}
                }
                left -= 1;
            }
            (out, left != 0)
        }
        let cases: [(&str, usize, usize, &[u32], bool); 8] = [
            ("12,34,56", 3, 1, &[12, 34, 56], false),
            ("7 8 9 10", 3, 2, &[7, 8, 9], false),
            ("1000,2000", 2, 4, &[1000, 2000], false),
            ("5,", 2, 1, &[5, 0], true),
            ("abc,5", 2, 1, &[0, 0], true),
            ("-1,255", 2, 1, &[255, 255], false),
            ("1\t2\n3\r4", 4, 4, &[1, 2, 3, 4], false),
            ("", 1, 1, &[0], true),
        ];
        for (s, count, width, want, want_rc) in cases {
            let (got, rc) = parse(s, count, width);
            assert_eq!(got, want, "s={s:?} count={count} width={width}");
            assert_eq!(rc, want_rc, "s={s:?} count={count} width={width}");
        }
        let (got, rc) = parse("", 0, 1);
        assert!(got.is_empty());
        assert!(!rc);
        let (got, rc) = parse("65537", 1, 2);
        assert_eq!(got, vec![1]);
        assert!(!rc);
    }

    #[test]
    fn r625hr_4828e0_row_layout() {
        pin_ok(6);
        assert_eq!(R625HR_EAS[6], 0x0048_28E0);
        assert_eq!(R625HR_SIZES[6], 242);
        assert_eq!(R625HR_4828E0_726EA0_DW_DUMP, [0; 7]);
        assert_eq!(R625HR_4828E0_726EA4_DUMP, [0; 7]);
        assert_eq!(R625HR_4828E0_729284_DUMP, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R625HR_4828E0_726E20_FIRST_DUMP, [0; 7]);
        assert_eq!(R625HR_4828E0_726E24_FIRST_DUMP, [0; 7]);
        assert_eq!(R625HR_4828E0_ROW_X, 0x0072_6E20);
        assert_eq!(R625HR_4828E0_ROW_WH, 0x0072_6E24);
        assert_eq!(R625HR_4828E0_ROW_STRIDE, 8);
        assert_eq!(R625HR_4828E0_MAX_ROWS, 6);
        assert_eq!(R625HR_4828E0_H_NORMAL, 30);
        assert_eq!(R625HR_4828E0_H_DIALOG, 18);

        fn model(a1: i32, a2: &[u32], h_mode: bool) -> Vec<(u16, u16, u16, u16)> {
            let mut rows = vec![(0u16, 0u16, 0u16, 0u16); a1.max(0) as usize];
            let v10: u16 = 0;
            let mut v11: u32 = 0;
            for i in 0..a1 {
                if a1 >= R625HR_4828E0_MAX_ROWS {
                    continue;
                }
                let v12: u16 = if a2[i as usize] == 0 {
                    0
                } else if a2[i as usize] == 1 {
                    10
                } else {
                    20
                };
                let h: u16 = if h_mode {
                    R625HR_4828E0_H_NORMAL
                } else {
                    R625HR_4828E0_H_DIALOG
                };
                rows[i as usize] = (v11 as u16, v10, v12, h);
                v11 = v11.wrapping_add(h as u32);
            }
            rows
        }
        let rows = model(4, &[1, 0, 1, 1], true);
        assert_eq!(
            rows,
            vec![
                (0, 0, 10, 30),
                (30, 0, 0, 30),
                (60, 0, 10, 30),
                (90, 0, 10, 30)
            ]
        );
        let rows = model(4, &[1, 0, 1, 1], false);
        assert_eq!(rows[0], (0, 0, 10, 18));
        assert_eq!(rows[3].0, 54);
        let rows = model(6, &[1; 6], true);
        assert_eq!(rows, vec![(0, 0, 0, 0); 6]);
        let rows = model(2, &[0, 2], true);
        assert_eq!(rows, vec![(0, 0, 0, 30), (30, 0, 20, 30)]);
    }

    #[test]
    fn r625hr_49cb30_ge_gate_update() {
        pin_ok(7);
        assert_eq!(R625HR_EAS[7], 0x0049_CB30);
        assert_eq!(R625HR_SIZES[7], 242);
        assert_eq!(R625HR_49C_7C4B80_DUMP, [1; 7]);
        assert_eq!(R625HR_49C_7C4B40_DUMP, [10; 7]);
        assert_eq!(R625HR_49C_72B450_DUMP, [0; 7]);
        assert_eq!(R625HR_49C_72B4F4_DUMP, [0.0; 7]);
        assert_eq!(R625HR_49C_72B570_DUMP, [0.0; 7]);
        assert_eq!(R625HR_49C_72B574_DUMP, [0.0; 7]);
        assert_eq!(R625HR_49C_72B578_DUMP, [0.0; 7]);
        assert_eq!(R625HR_49CB30_VEC_DUMP, [[0; 7]; 4]);
        assert_eq!(R625HR_49CB30_72B588_DUMP, [0; 7]);
        assert_eq!(R625HR_49C_VEC_A, 0x0072_B4B4);
        assert_eq!(R625HR_49C_THRESH_A, 0x0072_B578);
        assert_eq!(R625HR_49C_SIGN_MASK, 0x7FFF_FFFF);
        assert_eq!(R625HR_49C_FLAG_A, 0x0072_B588);

        fn gate(strict: bool, dist: f32, thr: f32, vec: [u32; 4]) -> bool {
            let cmp = if strict { dist > thr } else { dist >= thr };
            cmp && vec.iter().any(|v| (v & R625HR_49C_SIGN_MASK) != 0)
        }
        assert!(!gate(false, 0.0, R625HR_49C_72B578_DUMP[0], [0, 0, 0, 0]));
        let cases = [
            (false, 0.0f32, 0.0f32, [0u32, 0, 0, 0], false),
            (false, 0.0, 0.0, [0x8000_0000, 0, 0, 0], false),
            (false, 0.0, 0.0, [0, 0, 1, 0], true),
            (false, -0.01, 0.0, [1, 0, 0, 0], false),
            (false, 0.0, 0.01, [1, 0, 0, 0], false),
            (false, 0.01, 0.01, [1, 0, 0, 0], true),
            (false, 1.0, 0.0, [0, 0, 0, 0x8000_0001], true),
            (true, 0.0, 0.0, [1, 0, 0, 0], false),
            (true, 0.01, 0.0, [1, 0, 0, 0], true),
        ];
        for (strict, d, t, v, want) in cases {
            assert_eq!(gate(strict, d, t, v), want, "{d} {t} {v:?}");
        }
        fn model_update(thr: f32, acc: &mut f32, flag: &mut u32, log: &mut Vec<u32>) {
            log.push(0x0054_7C8C);
            *acc += thr;
            log.push(0x0045_1320);
            *flag = 1;
            log.push(0x0047_6B80);
            log.push(0x0050_57A0);
            log.push(0x0049_C440);
        }
        let mut acc = 0.0f32;
        let mut flag = 0u32;
        let mut log = Vec::new();
        model_update(1.5, &mut acc, &mut flag, &mut log);
        assert_eq!(acc, 1.5);
        assert_eq!(flag, 1);
        assert_eq!(
            log,
            vec![
                0x0054_7C8C,
                0x0045_1320,
                0x0047_6B80,
                0x0050_57A0,
                0x0049_C440
            ]
        );
        assert_eq!(R625HR_49C_VEC_B, 0x0072_B4C4);
        assert_eq!(R625HR_49C_THRESH_B, 0x0072_B57C);
        assert_eq!(R625HR_49C_FLAG_B, 0x0072_B58C);
    }

    #[test]
    fn r625hr_49cc30_gt_gate_update() {
        pin_ok(8);
        assert_eq!(R625HR_EAS[8], 0x0049_CC30);
        assert_eq!(R625HR_SIZES[8], 242);
        assert_eq!(R625HR_49C_72B57C_DUMP, [0.0; 7]);
        assert_eq!(R625HR_49CC30_72B58C_DUMP, [0; 7]);
        assert_eq!(R625HR_49CC30_72B58C_DUMP, R625HR_49CB30_72B588_DUMP);
        fn gate(dist: f32, thr: f32, vec: [u32; 4]) -> bool {
            dist > thr && vec.iter().any(|v| (v & R625HR_49C_SIGN_MASK) != 0)
        }
        let cases = [
            (0.0f32, 0.0f32, [1u32, 0, 0, 0], false),
            (0.01, 0.0, [1, 0, 0, 0], true),
            (0.0, 0.0, [0, 0x8000_0000, 0, 0], false),
            (0.0, 0.0, [0, 0, 0, 0x8000_0001], false),
            (1.0, 2.0, [1, 0, 0, 0], false),
        ];
        for (d, t, v, want) in cases {
            assert_eq!(gate(d, t, v), want, "{d} {t} {v:?}");
        }
        assert_eq!(R625HR_49C_FLAG_B, 0x0072_B58C);
        assert_eq!(R625HR_49C_THRESH_B, 0x0072_B57C);
        assert_eq!(R625HR_49C_VEC_B, 0x0072_B4C4);
        assert_eq!(R625HR_49C_7C4B40_DUMP, [10; 7]);
    }

    #[test]
    fn r625hr_514ff0_descriptor_and_flow() {
        pin_ok(9);
        assert_eq!(R625HR_EAS[9], 0x0051_4FF0);
        assert_eq!(R625HR_SIZES[9], 242);
        assert_eq!(
            R625HR_514FF0_DESC,
            [0x0051_5270, 0x0051_5E10, 0x0051_5200, 0, 832, 0, 1]
        );
        assert_eq!(R625HR_514FF0_DESC_LEN, 0x1C);
        assert_eq!(R625HR_514FF0_8526B8_DUMP, [0; 7]);
        assert_eq!(R625HR_514FF0_853568_DUMP, [0; 7]);
        assert_eq!(R625HR_514FF0_7C4BEC_DUMP, [0; 7]);
        assert_eq!(R625HR_514FF0_826518_DUMP, [0; 7]);
        assert_eq!(R625HR_514FF0_FINAL_7C4BEC, 4);
        assert_eq!(R625HR_514FF0_FINAL_826518, 3);

        fn model(first: bool, ready: bool) -> (u8, u32, u32) {
            if first {
                return (0, 0, 0);
            }
            if ready {
                return (1, R625HR_514FF0_FINAL_7C4BEC, R625HR_514FF0_FINAL_826518);
            }
            (0, 0, 0)
        }
        assert_eq!(model(true, true).0, 0);
        assert_eq!(
            model(false, true),
            (1, R625HR_514FF0_FINAL_7C4BEC, R625HR_514FF0_FINAL_826518)
        );
        assert_eq!(model(false, false), (0, 0, 0));
        assert_eq!(R625HR_514FF0_DESC[0], 0x0051_5270);
        assert_eq!(R625HR_514FF0_DESC[1], 0x0051_5E10);
        assert_eq!(R625HR_514FF0_DESC[2], 0x0051_5200);
        assert_eq!(R625HR_514FF0_DESC[4], 832);
        assert_eq!(R625HR_514FF0_DESC[6], 1);
        assert_eq!(R625HR_514FF0_DESC[3], 0);
        assert_eq!(R625HR_514FF0_DESC[5], 0);
    }

    #[test]
    fn r625hr_5285b0_slot_countdown() {
        pin_ok(10);
        assert_eq!(R625HR_EAS[10], 0x0052_85B0);
        assert_eq!(R625HR_SIZES[10], 242);
        assert_eq!(R625HR_5285B0_BASE, 0x0089_236C);
        assert_eq!(R625HR_5285B0_COUNTERS, 0x0089_812C);
        assert_eq!(R625HR_5285B0_SLOTS, 200);
        assert_eq!(R625HR_5285B0_SLOT_STRIDE, 60);
        assert_eq!(R625HR_5285B0_PLAYER_STRIDE, 12000);
        assert_eq!(R625HR_5285B0_PTR_FIELD, 0x70);
        assert_eq!(R625HR_5285B0_MULT_FIELD, 0x83);
        assert_eq!(R625HR_5285B0_BYTE_2B, 0x2B);
        assert_eq!(R625HR_5285B0_MAX_TYPE, 16);
        assert_eq!(R625HR_5285B0_ZERO_REGION_LEN, 24000 + 128);
        assert_eq!(R625HR_5285B0_NONZERO_BYTES_DUMP, [0; 7]);
        assert_eq!(200 * 60, R625HR_5285B0_PLAYER_STRIDE);

        #[derive(Clone, Copy)]
        struct Slot {
            active: u32,
            out_byte: u8,
        }
        fn model(
            v2: usize,
            slot: &mut Slot,
            owner_type: i32,
            owner_div: i32,
            owner_mult: u8,
            counters: &mut [u32; 32],
        ) {
            if slot.active == 0 {
                return;
            }
            let v5 = owner_div;
            let v6 = owner_mult;
            let v1 = owner_type;
            if v1 > 0 && v1 < R625HR_5285B0_MAX_TYPE {
                counters[16 * v2 + v1 as usize] += 1;
            }
            slot.out_byte = ((slot.active as i32 * v6 as i32) / v5) as u8;
            slot.active = slot.active.wrapping_sub(1);
            if slot.out_byte == 0 {
                slot.active = 0;
            }
        }
        let mut counters = [0u32; 32];
        let mut s = Slot {
            active: 10,
            out_byte: 0,
        };
        model(0, &mut s, 1, 1000, 100, &mut counters);
        assert_eq!((s.active, s.out_byte), (9, 1));
        assert_eq!(counters[1], 1);
        let mut s = Slot {
            active: 5,
            out_byte: 0,
        };
        model(0, &mut s, 0, 1000, 100, &mut counters);
        assert_eq!((s.active, s.out_byte), (0, 0));
        assert_eq!(counters[0], 0);
        let mut s = Slot {
            active: 10,
            out_byte: 0,
        };
        model(1, &mut s, 15, 100, 255, &mut counters);
        assert_eq!((s.active, s.out_byte), (9, 25));
        assert_eq!(counters[16 + 15], 1);
        let mut s = Slot {
            active: 0,
            out_byte: 7,
        };
        model(1, &mut s, 15, 100, 255, &mut counters);
        assert_eq!((s.active, s.out_byte), (0, 7));
        assert_eq!(counters[16 + 15], 1);
        let mut s = Slot {
            active: 1,
            out_byte: 0,
        };
        model(0, &mut s, 16, 100, 255, &mut counters);
        assert_eq!(counters[16], 0);
        assert_eq!(s.out_byte, 2);
        assert_eq!(s.active, 0);
    }

    #[test]
    fn r625hr_462500_menu_items() {
        pin_ok(11);
        assert_eq!(R625HR_EAS[11], 0x0046_2500);
        assert_eq!(R625HR_SIZES[11], 243);
        assert_eq!(R625HR_462500_5B21E4_PTR, 0x0069_F44C);
        assert_eq!(R625HR_462500_5B21E4_DUMP, [0x0069_F44C; 7]);
        assert_eq!(R625HR_462500_FIELD_74_DUMP, [0; 7]);
        assert_eq!(R625HR_462500_V9_DUMP, [0; 7]);
        assert_eq!(R625HR_462500_7C4CE0_DUMP, [1; 7]);
        assert_eq!(R625HR_462500_7C4B80_DUMP, [1; 7]);
        assert_eq!(R625HR_462500_FMT_A, 0x0059_3C29);
        assert_eq!(R625HR_462500_FMT_B, 0x0059_3C2F);
        assert_eq!(R625HR_462500_FMT_BYTES, b"A%02d");
        assert_eq!(R625HR_462500_MENU_ITEMS, 4);
        assert_eq!(R625HR_462500_BIT_80, 0x80);
        assert_eq!(R625HR_462500_BIT_08, 8);
        assert_eq!(R625HR_462500_FLAG_OFF_8, 8);
        assert_eq!(R625HR_462500_FLAG_OFF_B, 11);

        #[derive(Clone, Copy, Default, Debug, PartialEq)]
        struct Item {
            flags8: u8,
            flags11: u8,
        }
        fn model(v12: i32, items: &mut [Item; 4]) -> i32 {
            for it in items.iter_mut() {
                it.flags8 |= 0x80;
            }
            if v12 != -1 {
                let i = v12 as usize;
                items[i].flags11 &= !8u8;
                if v12 == 3 {
                    items[i].flags11 |= 8;
                }
                items[i].flags8 &= !0x80;
                return v12;
            }
            -1
        }
        let mut items = [Item::default(); 4];
        assert_eq!(model(-1, &mut items), -1);
        assert_eq!(
            items.iter().map(|i| i.flags8).collect::<Vec<_>>(),
            vec![0x80; 4]
        );
        let mut items = [Item::default(); 4];
        assert_eq!(model(3, &mut items), 3);
        assert_eq!(items[0].flags8, 0x80);
        assert_eq!(
            items[3],
            Item {
                flags8: 0,
                flags11: 8
            }
        );
        let mut items = [Item {
            flags8: 0,
            flags11: 0xFF,
        }; 4];
        assert_eq!(model(0, &mut items), 0);
        assert_eq!(
            items[0],
            Item {
                flags8: 0,
                flags11: 0xF7
            }
        );
        assert_eq!(items[1].flags8, 0x80);
        assert_eq!(format!("A{:02}", 3), "A03");
        assert_eq!(format!("A{:02}", 12), "A12");
        let mut names = Vec::new();
        for i in 0..4 {
            names.push(format!("A{i:02}"));
        }
        assert_eq!(names, vec!["A00", "A01", "A02", "A03"]);
    }

    #[test]
    fn r625hr_563ad0_relative_fixup() {
        pin_ok(12);
        assert_eq!(R625HR_EAS[12], 0x0056_3AD0);
        assert_eq!(R625HR_SIZES[12], 243);
        assert_eq!(R625HR_563AD0_HEADER_TYPE, 4);
        assert_eq!(R625HR_563AD0_HEADER_COUNT, 6);
        assert_eq!(R625HR_563AD0_ARR_NORMAL, 0x0C);
        assert_eq!(R625HR_563AD0_ARR_TYPE4, 0x14);
        assert_eq!(R625HR_563AD0_TABLE_DWORDS, 771);
        assert_eq!(R625HR_563AD0_TABLE_STRIDE, 3);
        assert_eq!(R625HR_563AD0_TABLE_LAST, 768);
        assert_eq!(R625HR_563AD0_TABLE_SLOTS, 256);
        assert_eq!(R625HR_563AD0_OK, 7);
        assert_eq!(R625HR_563AD0_FAIL, 8);
        assert_eq!(
            R625HR_563AD0_TABLE_LAST / R625HR_563AD0_TABLE_STRIDE,
            R625HR_563AD0_TABLE_SLOTS
        );

        fn table_init() -> Vec<i32> {
            let mut t = vec![0i32; 771];
            let mut k = 0usize;
            loop {
                k += 3;
                t[k] = -1;
                if k == 768 {
                    break;
                }
            }
            t
        }
        let t = table_init();
        assert_eq!(t[3], -1);
        assert_eq!(t[768], -1);
        assert_eq!(t[0], 0);
        assert_eq!(t.iter().filter(|x| **x == -1).count(), 256);

        fn model(a1_base: u32, is_type4: bool, entries: &mut [u32; 4], cb: fn(u32) -> i32) -> i32 {
            let mut rc = 7i32;
            let arr_base = a1_base + if is_type4 { 0x14 } else { 0x0C };
            for i in 0..4usize {
                if entries[i] == 0 {
                    continue;
                }
                entries[i] = entries[i].wrapping_add(arr_base + 4 * i as u32);
                if cb(entries[i]) != 7 {
                    rc = 8;
                }
            }
            rc
        }
        let base = 0x1000_0000u32;
        let mut e = [0u32, 8, 0, 16];
        assert_eq!(model(base, false, &mut e, |_| 7), 7);
        assert_eq!(e, [0, base + 0x0C + 4 + 8, 0, base + 0x0C + 12 + 16]);
        let mut e4 = [4u32, 0, 0, 0];
        assert_eq!(model(base, true, &mut e4, |_| 7), 7);
        assert_eq!(e4[0], base + 0x14 + 4);
        let mut e = [8u32, 0, 0, 0];
        assert_eq!(model(base, false, &mut e, |_| 8), 8);
        assert_eq!(model(base, false, &mut [0u32; 4], |_| 8), 7);
    }

    #[test]
    fn r625hr_514660_loading_persona() {
        pin_ok(13);
        assert_eq!(R625HR_EAS[13], 0x0051_4660);
        assert_eq!(R625HR_SIZES[13], 244);
        assert_eq!(R625HR_514660_MSG, 0x0059_E651);
        assert_eq!(R625HR_514660_MSG_BYTES, b"Creating persona");
        assert_eq!(R625HR_514660_SRC_STR, 0x0085_292C);
        assert_eq!(R625HR_514660_DST_STR, 0x0085_3570);
        assert_eq!(R625HR_514660_853568_DUMP, [0; 7]);
        assert_eq!(R625HR_514660_85356C_DUMP, [0; 7]);
        assert_eq!(R625HR_514660_SRC_BYTE_DUMP, [0; 7]);
        assert_eq!(R625HR_514660_DST_BYTE_DUMP, [0; 7]);
        assert_eq!(R625HR_514660_ERR, -17);

        fn copy(src: &[u8]) -> Vec<u8> {
            let mut out = Vec::new();
            for &b in src {
                out.push(b);
                if b == 0 {
                    break;
                }
            }
            out
        }
        assert_eq!(copy(&[0]), vec![0]);
        assert_eq!(copy(&[b'a', b'b', 0, b'c']), vec![b'a', b'b', 0]);
        #[derive(Clone, Copy, PartialEq, Debug)]
        enum R {
            Ret0,
        }
        fn model(states: &[i32], a1_present: bool, a1_byte: &mut u8) -> R {
            for &s in states {
                if s == -17 {
                    if a1_present {
                        *a1_byte = 1;
                    }
                    return R::Ret0;
                }
                if s != 0 {
                    return R::Ret0;
                }
            }
            R::Ret0
        }
        let mut b = 0;
        assert_eq!(model(&[0, -17], true, &mut b), R::Ret0);
        assert_eq!(b, 1);
        let mut b = 0;
        assert_eq!(model(&[0, 0], false, &mut b), R::Ret0);
        assert_eq!(b, 0);
        let mut b = 0;
        assert_eq!(model(&[-17], true, &mut b), R::Ret0);
        assert_eq!(b, 1);
        let mut b = 0;
        assert_eq!(model(&[5], true, &mut b), R::Ret0);
        assert_eq!(b, 0);
    }

    #[test]
    fn r625hr_5174a0_retry_codes() {
        pin_ok(14);
        assert_eq!(R625HR_EAS[14], 0x0051_74A0);
        assert_eq!(R625HR_SIZES[14], 244);
        assert_eq!(R625HR_5174A0_FN_DUMP, [0; 7]);
        assert_eq!(R625HR_5174A0_8535EC_DUMP, [0; 7]);
        assert_eq!(R625HR_5174A0_8535E8_DUMP, [0; 7]);
        assert_eq!(R625HR_5174A0_82650E_DUMP, [0; 7]);
        assert_eq!(R625HR_5174A0_TIMEOUT, 250);
        assert_eq!(R625HR_5174A0_CMD_WITH_ARG, 134);
        assert_eq!(R625HR_5174A0_CMD_NO_ARG, 135);
        assert_eq!(R625HR_5174A0_RETRIES, 5);
        assert_eq!(R625HR_5174A0_ARG_OFF, 56);

        fn model(
            a1: Option<u32>,
            a3: i32,
            ready: bool,
            results: &[i32],
            calls: &mut Vec<(u32, u32, u32)>,
            flag: &mut u16,
        ) -> i32 {
            if !ready {
                return 0;
            }
            if a3 > R625HR_5174A0_TIMEOUT {
                *flag = 1;
                return 0;
            }
            let (cmd, arg) = if a1.is_some() {
                (R625HR_5174A0_CMD_WITH_ARG, a1.unwrap())
            } else {
                (R625HR_5174A0_CMD_NO_ARG, 0)
            };
            let mut last = 0;
            for i in 0..R625HR_5174A0_RETRIES {
                last = results.get(i as usize).copied().unwrap_or(-1);
                calls.push((cmd, arg, a3 as u32));
                if last >= 0 {
                    break;
                }
            }
            if last < 0 {
                *flag = 1;
            }
            last
        }
        let mut calls = Vec::new();
        let mut flag = 0;
        assert_eq!(
            model(Some(0x1234), 100, true, &[7], &mut calls, &mut flag),
            7
        );
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0], (134, 0x1234, 100));
        assert_eq!(flag, 0);
        let mut calls = Vec::new();
        let mut flag = 0;
        assert_eq!(
            model(
                None,
                100,
                true,
                &[-1, -2, -3, -4, -5],
                &mut calls,
                &mut flag
            ),
            -5
        );
        assert_eq!(calls.len(), 5);
        assert!(calls.iter().all(|c| c.0 == 135));
        assert_eq!(flag, 1);
        let mut calls = Vec::new();
        let mut flag = 0;
        assert_eq!(model(None, 251, true, &[7], &mut calls, &mut flag), 0);
        assert_eq!(flag, 1);
        assert!(calls.is_empty());
        let mut flag = 0;
        assert_eq!(model(None, 100, false, &[7], &mut calls, &mut flag), 0);
        assert_eq!(flag, 0);
        let mut calls = Vec::new();
        let mut flag = 0;
        assert_eq!(model(None, 250, true, &[-1, 0], &mut calls, &mut flag), 0);
        assert_eq!(calls.len(), 2);
        assert_eq!(flag, 0);
    }

    fn r625_sample(
        src: &[u16],
        src_w: usize,
        src_h: usize,
        dst_w: usize,
        dst_h: usize,
        sign_test: bool,
    ) -> (Vec<u16>, bool) {
        let v13 = (src_h as f64 / dst_h as f64) as f32;
        let v12 = (src_w as f64 / dst_w as f64) as f32;
        let mut out = Vec::new();
        let mut flag = false;
        for i in 0..dst_h {
            let mut v14 = 0.0f32;
            let row = src_w * ((i as f64 * v13 as f64).round_ties_even() as i32) as usize;
            for _ in 0..dst_w {
                let col = v14.round_ties_even() as i32 as usize;
                let px = src[row + col];
                let hi = (px >> 8) as u8;
                let hit = if sign_test {
                    hi < 0x80
                } else {
                    (hi & 0xF0) == 0
                };
                if hit {
                    flag = true;
                }
                out.push(px);
                v14 += v12;
            }
        }
        (out, flag)
    }

    #[test]
    fn r625hr_530430_alpha_mask_sampler() {
        pin_ok(15);
        assert_eq!(R625HR_EAS[15], 0x0053_0430);
        assert_eq!(R625HR_SIZES[15], 244);
        assert_eq!(R625HR_530430_ALPHA_MASK, 0xF0);
        assert_eq!(R625HR_530_RINT, 0x0054_6C28);
        assert_eq!(R625HR_530_MAX_SRC_W, 0x4000);
        assert_eq!(R625HR_530_MAX_SRC_H, 0x2000);

        let mut src = vec![0u16; 16];
        for r in 0..4 {
            for c in 0..4 {
                src[r * 4 + c] = ((r * 4 + c) as u16) | (0x08u16 << 8);
            }
        }
        let (out, flag) = r625_sample(&src, 4, 4, 4, 4, false);
        assert_eq!(out, src);
        assert!(flag);
        // hi=0x08: (hi & 0xF0)==0 -> hit for 530430; hi=0x10: no hit.
        let low = [0x0800u16, 0x0801, 0x0802, 0x0803];
        assert!(r625_sample(&low, 2, 2, 2, 2, false).1);
        let high = [0x1000u16, 0x1001, 0x1002, 0x1003];
        assert!(!r625_sample(&high, 2, 2, 2, 2, false).1);
        // hi=0x70 is NOT hit by the mask test (0x70 & 0xF0 = 0x70), but is hit by sign test.
        let mid = [0x7000u16, 0x7001, 0x7002, 0x7003];
        assert!(!r625_sample(&mid, 2, 2, 2, 2, false).1);
        assert!(r625_sample(&mid, 2, 2, 2, 2, true).1);
        let hi90 = [0x9000u16, 0x9001, 0x9002, 0x9003];
        assert!(!r625_sample(&hi90, 2, 2, 2, 2, false).1);
        assert!(!r625_sample(&hi90, 2, 2, 2, 2, true).1);

        // 5x5 -> 2x2: v13=v12=2.5; ties-to-even picks 0 and 2 (not 3).
        let mut src5 = vec![0u16; 25];
        for r in 0..5 {
            for c in 0..5 {
                src5[r * 5 + c] = ((r * 5 + c) as u16) | 0x0800;
            }
        }
        let (out, flag) = r625_sample(&src5, 5, 5, 2, 2, false);
        assert!(flag);
        assert_eq!(out, vec![src5[0], src5[2], src5[10], src5[12]]);
        // 3x3 -> 2x2: 1.5 ties-to-even -> index 2.
        let mut src3 = vec![0u16; 9];
        for r in 0..3 {
            for c in 0..3 {
                src3[r * 3 + c] = ((r * 3 + c) as u16) | 0x0800;
            }
        }
        let (out, _) = r625_sample(&src3, 3, 3, 2, 2, false);
        assert_eq!(out, vec![src3[0], src3[2], src3[6], src3[8]]);
    }

    #[test]
    fn r625hr_5307f0_sign_mask_sampler() {
        pin_ok(16);
        assert_eq!(R625HR_EAS[16], 0x0053_07F0);
        assert_eq!(R625HR_SIZES[16], 244);
        assert_eq!(R625HR_5307F0_ALPHA_SIGN, 0x80);
        assert_eq!(R625HR_530_RINT, 0x0054_6C28);
        let src = [0x0800u16, 0x7F00, 0x8000, 0x9000];
        // hi 0x08 and 0x7F are < 0x80 -> flag; 0x80/0x90 are not.
        assert!(r625_sample(&src, 2, 2, 2, 2, true).1);
        let src_hi = [0x8000u16, 0x8001, 0x8002, 0x8003];
        assert!(!r625_sample(&src_hi, 2, 2, 2, 2, true).1);
        // Difference from 530430: hi=0x70 sets the sign-test flag but not the mask flag.
        let mid = [0x7000u16, 0x7001, 0x7002, 0x7003];
        assert!(r625_sample(&mid, 2, 2, 2, 2, true).1);
        assert!(!r625_sample(&mid, 2, 2, 2, 2, false).1);
        // 5x5 -> 2x2 ties-to-even (same sampling positions as 530430).
        let mut src5 = vec![0u16; 25];
        for r in 0..5 {
            for c in 0..5 {
                src5[r * 5 + c] = ((r * 5 + c) as u16) | 0x0100;
            }
        }
        let (out, flag) = r625_sample(&src5, 5, 5, 2, 2, true);
        assert!(flag);
        assert_eq!(out, vec![src5[0], src5[2], src5[10], src5[12]]);
    }

    #[test]
    fn r625hr_5748e0_shape_lookup() {
        pin_ok(17);
        assert_eq!(R625HR_EAS[17], 0x0057_48E0);
        assert_eq!(R625HR_SIZES[17], 244);
        assert_eq!(R625HR_5748E0_DEFAULT_CODE, 16);
        assert_eq!(R625HR_5748E0_FALLBACK_CODE, 8);
        assert_eq!(R625HR_5748E0_MAX_W, 16384);
        assert_eq!(R625HR_5748E0_MAX_H, 8192);
        assert_eq!(R625HR_5748E0_FMT, 0x005A_ACA4);
        assert_eq!(R625HR_5748E0_FMT_BYTES, b"SHP%dx%dx%d");
        assert_eq!(R625HR_5748E0_5C3930_DUMP, [16; 7]);
        assert_eq!(R625HR_5748E0_5C39A4_DUMP, [0; 7]);
        assert_eq!(R625HR_5748E0_5C39B0_DUMP, [1; 7]);
        assert_eq!(R625HR_5748E0_HDR_W_OFF, 4);
        assert_eq!(R625HR_5748E0_HDR_H_OFF, 6);
        assert_eq!(R625HR_5748E0_FMT_EXTRA, 0x10);

        fn name(w: u32, h: u32, code: u32) -> String {
            format!("SHP{}x{}x{}", w, h, code)
        }
        assert_eq!(name(640, 480, 16), "SHP640x480x16");
        assert_eq!(name(1280, 1024, 16), "SHP1280x1024x16");
        fn size_arg(w: u32, h: u32, code: u32) -> u32 {
            let a = (w.wrapping_mul(code).wrapping_add(7)) & !7u32;
            let b = a / code;
            (b.wrapping_mul(code) >> 3)
                .wrapping_mul(h)
                .wrapping_add(R625HR_5748E0_FMT_EXTRA)
        }
        assert_eq!(size_arg(640, 480, 16), 614416);
        assert_eq!(size_arg(1280, 1024, 16), 2621456);
        assert_eq!(size_arg(1, 1, 1), 17);
        fn valid(w: u32, h: u32, have_code: bool) -> bool {
            w <= R625HR_5748E0_MAX_W && h <= R625HR_5748E0_MAX_H && have_code
        }
        assert!(valid(16384, 8192, true));
        assert!(!valid(16385, 8192, true));
        assert!(!valid(16384, 8193, true));
        assert!(!valid(640, 480, false));
        fn resolve(a4: u32, g: u32) -> u32 {
            if a4 != 0 {
                a4
            } else if g != 0 {
                g
            } else {
                8
            }
        }
        assert_eq!(resolve(0, R625HR_5748E0_5C3930_DUMP[0]), 16);
        assert_eq!(resolve(0, 0), 8);
        assert_eq!(resolve(32, 16), 32);
        fn header(code: u32, w: u16, h: u16) -> [u8; 8] {
            let mut b = [0u8; 8];
            b[0..4].copy_from_slice(&(code & 0xff).to_le_bytes());
            b[4..6].copy_from_slice(&w.to_le_bytes());
            b[6..8].copy_from_slice(&h.to_le_bytes());
            b
        }
        assert_eq!(header(16, 640, 480), [16, 0, 0, 0, 0x80, 0x02, 0xE0, 0x01]);
        fn lookup_fail(fail: bool, nonzero: bool, counter: &mut u32) -> bool {
            if fail {
                if nonzero {
                    *counter += 1;
                }
                return true;
            }
            false
        }
        let mut c = 0;
        assert!(lookup_fail(true, true, &mut c));
        assert_eq!(c, 1);
        let mut c = 0;
        assert!(lookup_fail(true, false, &mut c));
        assert_eq!(c, 0);
    }

    #[test]
    fn r625hr_482cf0_track_select() {
        pin_ok(18);
        assert_eq!(R625HR_EAS[18], 0x0048_2CF0);
        assert_eq!(R625HR_SIZES[18], 245);
        assert_eq!(R625HR_482CF0_5B7614_DUMP, [0; 7]);
        assert_eq!(R625HR_482CF0_5B761C_DUMP, [0xFFFF_FFFF; 7]);
        assert_eq!(R625HR_482CF0_726CF0_DUMP, [5; 7]);
        assert_eq!(R625HR_482CF0_726E50_DUMP, [0; 7]);
        assert_eq!(R625HR_482CF0_726C20_DUMP, [1; 7]);
        assert_eq!(R625HR_482CF0_726C24_DUMP, [0x0072_B6A4; 7]);
        assert_eq!(R625HR_482CF0_726C50_DUMP, [127.5; 7]);
        assert_eq!(R625HR_482CF0_MSG, [36, 127]);
        assert_eq!(
            R625HR_482CF0_CALLS,
            [0x0048_01D0, 0x0048_0BB0, 0x0048_29E0, 0x0048_0C70]
        );

        #[derive(Clone, Copy, PartialEq, Debug, Default)]
        struct St {
            a: i32,
            b: i32,
            msg: u32,
        }
        fn model(v4: i32, v5: i32, st: &mut St, n_tracks: i32, n_other: i32) -> u32 {
            let mut msg = 0;
            if v4 < 0 || v4 >= n_tracks {
                if v5 < 0 || v5 >= n_other {
                    st.a = -1;
                    st.b = -1;
                } else {
                    if st.b != v5 {
                        msg += 1;
                    }
                    st.b = v5;
                    st.a = -1;
                }
            } else {
                if st.a != v4 {
                    msg += 1;
                }
                st.a = v4;
                st.b = -1;
            }
            st.msg += msg;
            0
        }
        let mut st = St {
            a: 0,
            b: -1,
            msg: 0,
        };
        assert_eq!(model(0, 0, &mut st, 5, 0), 0);
        assert_eq!((st.a, st.b, st.msg), (0, -1, 0));
        assert_eq!(model(2, 0, &mut st, 5, 0), 0);
        assert_eq!((st.a, st.b, st.msg), (2, -1, 1));
        assert_eq!(model(5, 0, &mut st, 5, 0), 0);
        assert_eq!((st.a, st.b, st.msg), (-1, -1, 1));
        let mut st2 = St {
            a: 0,
            b: -1,
            msg: 0,
        };
        model(9, 0, &mut st2, 5, 1);
        assert_eq!((st2.a, st2.b, st2.msg), (-1, 0, 1));
        model(9, 0, &mut st2, 5, 1);
        assert_eq!(st2.msg, 1);
        let mut st3 = St {
            a: 0,
            b: -1,
            msg: 0,
        };
        model(0, 0, &mut st3, 5, 0);
        assert_eq!(st3.msg, 0);
        model(0, 0, &mut st3, 5, 0);
        assert_eq!(st3.msg, 0);
    }

    #[test]
    fn r625hr_519c50_layout_update() {
        pin_ok(19);
        assert_eq!(R625HR_EAS[19], 0x0051_9C50);
        assert_eq!(R625HR_SIZES[19], 246);
        assert_eq!(R625HR_519C50_8287C0_DUMP, [8; 7]);
        assert_eq!(
            R625HR_519C50_8539F8_DUMP,
            [3840, 3840, 3840, 3840, 3840, 640, 3840]
        );
        assert_eq!(
            R625HR_519C50_853A28_DUMP,
            [3840, 3840, 3840, 3840, 3840, 640, 3840]
        );
        assert_eq!(R625HR_519C50_7C3D5C_DUMP, [1; 7]);
        assert_eq!(R625HR_519C50_7C4BEC_DUMP, [0; 7]);
        assert_eq!(R625HR_519C50_7C3D54_DUMP, [1; 7]);
        assert_eq!(R625HR_519C50_853A44_DUMP, [0; 7]);
        assert_eq!(
            R625HR_519C50_853A4C_DUMP,
            [1080, 1080, 1080, 1080, 1080, 240, 1080]
        );
        assert_eq!(
            R625HR_519C50_853A64_DUMP,
            [1080, 1080, 1080, 1080, 1080, 240, 1080]
        );
        assert_eq!(
            R625HR_519C50_853A6C_DUMP,
            [1080, 1080, 1080, 1080, 1080, 240, 1080]
        );
        assert_eq!(
            R625HR_519C50_8539CC_DUMP,
            [
                0xFFFF_FE1A,
                0xFFFF_FE5D,
                0xFFFF_FE59,
                0xFFFF_FDA2,
                0xFFFF_FDA0,
                2,
                0xFFFF_FE3F
            ]
        );
        assert_eq!(R625HR_519C50_FAST_STEP, 32);
        assert_eq!(R625HR_519C50_NORMAL_DIV, 40);
        assert_eq!(R625HR_519C50_END_ADD, 2);
        assert_eq!(R625HR_519C50_FN_SLOW, 0x0051_9E60);
        assert_eq!(R625HR_519C50_FN_FAST, 0x0051_9D50);

        #[derive(Clone, Copy, PartialEq, Debug)]
        enum Call {
            Slow(i32),
            Fast(i32),
        }
        #[allow(clippy::too_many_arguments)]
        fn model(
            a1: i32,
            bits: u32,
            f8539f8: i32,
            v5: i32,
            after: i32,
            f7c3d5c: u32,
            f7c4bec: u32,
            f8539cc: &mut u32,
            f7c3d54: u32,
            calls: &mut Vec<Call>,
        ) -> i32 {
            let mut v10 = if (bits & 1) != 0 {
                R625HR_519C50_FAST_STEP
            } else {
                f8539f8 / R625HR_519C50_NORMAL_DIV
            };
            if a1 < 0 {
                v10 = -v10;
            }
            if f7c3d5c == 0 || f7c4bec == 1 {
                calls.push(Call::Slow(v10));
            } else {
                calls.push(Call::Fast(v10));
            }
            if f7c4bec == 1 {
                calls.push(Call::Slow(v10));
                calls.push(Call::Slow(v10));
            }
            if v5 > after {
                *f8539cc = f7c3d54 + R625HR_519C50_END_ADD;
                return f7c3d54 as i32 + R625HR_519C50_END_ADD as i32;
            }
            v5
        }
        let mut cc = 0xFFFF_FE1A;
        let mut calls = Vec::new();
        assert_eq!(
            model(0, 8, 3840, 3840, 3840, 1, 0, &mut cc, 1, &mut calls),
            3840
        );
        assert_eq!(calls, vec![Call::Fast(96)]);
        assert_eq!(cc, 0xFFFF_FE1A);
        let mut calls = Vec::new();
        let mut cc = 2;
        assert_eq!(
            model(-1, 8, 3840, 3840, 3840, 0, 0, &mut cc, 1, &mut calls),
            3840
        );
        assert_eq!(calls, vec![Call::Slow(-96)]);
        let mut calls = Vec::new();
        assert_eq!(
            model(0, 8, 640, 3840, 3840, 1, 1, &mut cc, 1, &mut calls),
            3840
        );
        assert_eq!(calls, vec![Call::Slow(16), Call::Slow(16), Call::Slow(16)]);
        let mut calls = Vec::new();
        assert_eq!(
            model(0, 1, 3840, 3840, 3840, 1, 0, &mut cc, 1, &mut calls),
            3840
        );
        assert_eq!(calls, vec![Call::Fast(32)]);
        let mut calls = Vec::new();
        let mut cc = 0;
        assert_eq!(
            model(0, 8, 3840, 3840, 1000, 1, 0, &mut cc, 1, &mut calls),
            3
        );
        assert_eq!(cc, 3);
        // dump-derived dialog step: 640/40 = 16
        assert_eq!(
            R625HR_519C50_8539F8_DUMP[5] / R625HR_519C50_NORMAL_DIV as u32,
            16
        );
        assert_eq!(
            R625HR_519C50_8539F8_DUMP[0] / R625HR_519C50_NORMAL_DIV as u32,
            96
        );
    }

    #[test]
    fn r625hr_453170_racer_blob_write() {
        pin_ok(20);
        assert_eq!(R625HR_EAS[20], 0x0045_3170);
        assert_eq!(R625HR_SIZES[20], 247);
        assert_eq!(R625HR_453170_RACERS, R625HR_42A170_RACERS);
        assert_eq!(R625HR_453170_TABLE_DUMP, [0x0066_1D98; 7]);
        assert_eq!(R625HR_453170_LEN_A, 0x50);
        assert_eq!(R625HR_453170_LEN_B, 0x28);
        assert_eq!(R625HR_453170_OFF_A, 0xA74);
        assert_eq!(R625HR_453170_OFF_B, 0x558);
        assert_eq!(R625HR_453170_REC_A_SHA256.len(), 64);
        assert_eq!(R625HR_453170_REC_B_SHA256.len(), 64);

        #[derive(Clone, Debug, PartialEq)]
        enum Op {
            SeekEnd,
            W2(u16),
            W80(usize),
            W2b(u16),
            W40(usize),
            W4(u32),
            WBlob(u32),
        }
        fn model(count: u32, fail_at: Option<usize>) -> (bool, Vec<Op>) {
            let mut ops = vec![Op::SeekEnd];
            let seq = [
                Op::W2(0x50),
                Op::W80(0),
                Op::W2b(0x28),
                Op::W40(0),
                Op::W4(count),
            ];
            for (i, op) in seq.iter().enumerate() {
                if fail_at == Some(i) {
                    return (false, ops);
                }
                ops.push(op.clone());
            }
            if count != 0 {
                if fail_at == Some(5) {
                    return (false, ops);
                }
                ops.push(Op::WBlob(count));
            }
            (true, ops)
        }
        let (ok, ops) = model(0, None);
        assert!(ok);
        assert_eq!(
            ops,
            vec![
                Op::SeekEnd,
                Op::W2(0x50),
                Op::W80(0),
                Op::W2b(0x28),
                Op::W40(0),
                Op::W4(0)
            ]
        );
        let (ok, ops) = model(0x1234, None);
        assert!(ok);
        assert_eq!(*ops.last().unwrap(), Op::WBlob(0x1234));
        let (ok, ops) = model(0x1234, Some(5));
        assert!(!ok);
        assert_eq!(ops.last(), Some(&Op::W4(0x1234)));
        for i in 0..5 {
            let (ok, _) = model(0x1234, Some(i));
            assert!(!ok, "fail at {i}");
        }
        assert_eq!(2 + 0x50 + 2 + 0x28 + 4, 128);
    }

    #[test]
    fn r625hr_45e1b0_collision_scan() {
        pin_ok(21);
        assert_eq!(R625HR_EAS[21], 0x0045_E1B0);
        assert_eq!(R625HR_SIZES[21], 247);
        assert_eq!(R625HR_45E1B0_TABLE_DUMP, R625HR_42A170_RACERS);
        assert_eq!(R625HR_45E1B0_COUNT_DUMP, [8, 0, 0, 8, 0, 0, 0]);
        assert_eq!(R625HR_45E1B0_7C4D24_DUMP, [0; 7]);
        assert_eq!(R625HR_45E1B0_82651C_DUMP, [0; 7]);
        assert_eq!(R625HR_45E1B0_8527C4_DUMP, [0; 7]);
        assert_eq!(R625HR_45E1B0_OFF_X, 8);
        assert_eq!(R625HR_45E1B0_OFF_Y, 12);
        assert_eq!(R625HR_45E1B0_OFF_Z, 16);
        assert_eq!(R625HR_45E1B0_OFF_R, 0x9C);
        assert_eq!(R625HR_45E1B0_OFF_FLAG6, 6);
        assert_eq!(R625HR_45E1B0_OFF_ID, 0x1E8);

        let r0 = [
            f32::from_bits(R625HR_45E1B0_R0_POS_BITS[0]),
            f32::from_bits(R625HR_45E1B0_R0_POS_BITS[1]),
            f32::from_bits(R625HR_45E1B0_R0_POS_BITS[2]),
        ];
        let r1 = [
            f32::from_bits(R625HR_45E1B0_R1_POS_BITS[0]),
            f32::from_bits(R625HR_45E1B0_R1_POS_BITS[1]),
            f32::from_bits(R625HR_45E1B0_R1_POS_BITS[2]),
        ];
        let rad0 = f32::from_bits(R625HR_45E1B0_R0_R_BITS);
        let rad1 = f32::from_bits(R625HR_45E1B0_R1_R_BITS);
        let sum = rad0 + rad1;
        assert!(close(rad0, 2.5280395, 1e-6));
        assert!(close(rad1, 2.5880973, 1e-6));
        assert!((r0[0] - r1[0]).abs() > sum);
        assert!((r0[2] - r1[2]).abs() > sum);

        #[derive(Clone, Copy)]
        struct Obj {
            pos: [f32; 3],
            r: f32,
            b6: u8,
            id: u32,
        }
        #[allow(clippy::too_many_arguments)]
        fn model_add(
            a1: &Obj,
            table: &mut Vec<Obj>,
            count: &mut usize,
            d82651c: u32,
            d8527c4: u32,
            d7c4d24: u32,
            hits: &mut Vec<(usize, usize)>,
        ) {
            table.push(*a1);
            let n = *count;
            for i in 0..n {
                let v2 = table[i];
                let skip =
                    a1.b6 != 0 && d82651c == 2 && d8527c4 != 0 && d7c4d24 == a1.id && v2.b6 != 0;
                if !skip {
                    let rr = a1.r + v2.r;
                    if (a1.pos[0] - v2.pos[0]).abs() < rr
                        && (a1.pos[1] - v2.pos[1]).abs() < rr
                        && (a1.pos[2] - v2.pos[2]).abs() < rr
                    {
                        hits.push((n, i));
                    }
                }
            }
            *count += 1;
        }
        let o0 = Obj {
            pos: r0,
            r: rad0,
            b6: 1,
            id: 0,
        };
        let o1 = Obj {
            pos: r1,
            r: rad1,
            b6: 1,
            id: 1,
        };
        let mut table = vec![o0, o1];
        let mut count = 2usize;
        let mut hits = Vec::new();
        model_add(&o0, &mut table, &mut count, 0, 0, 0, &mut hits);
        assert_eq!(count, 3);
        assert_eq!(hits, vec![(2, 0)]);
        let mut table = vec![o0, o1];
        let mut count = 2usize;
        let mut hits = Vec::new();
        model_add(&o0, &mut table, &mut count, 2, 1, 0, &mut hits);
        assert_eq!(count, 3);
        assert!(hits.is_empty());
        let mut table = vec![o0];
        let mut count = 1usize;
        let mut hits = Vec::new();
        let far = Obj {
            pos: [100.0, 100.0, 100.0],
            r: 0.5,
            b6: 1,
            id: 9,
        };
        model_add(&far, &mut table, &mut count, 0, 0, 0, &mut hits);
        assert!(hits.is_empty());
        assert_eq!(count, 2);
    }

    #[test]
    fn r625hr_476cb0_label_suffix_switch() {
        pin_ok(22);
        assert_eq!(R625HR_EAS[22], 0x0047_6CB0);
        assert_eq!(R625HR_SIZES[22], 247);
        assert_eq!(
            R625HR_476CB0_JT,
            [
                0x0047_6D01,
                0x0047_6D29,
                0x0047_6DA1,
                0x0047_6D51,
                0x0047_6D84,
                0x0047_6DA1,
                0x0047_6DA1
            ]
        );
        assert_eq!(R625HR_476CB0_FMT_BASE, 0x0059_468A);
        assert_eq!(
            R625HR_476CB0_FMT_SUFFIX,
            [0x0059_468D, 0x0059_4693, 0x0059_4699, 0x0059_469F]
        );
        assert_eq!(R625HR_476CB0_FMT_BASE_BYTES, b"%s");
        assert_eq!(R625HR_476CB0_SUFFIX_BYTES, b" - %s");
        assert_eq!(R625HR_476CB0_CASE_FIELD, 0x18);
        assert_eq!(R625HR_476CB0_ARG_FIELD, 0x1C);
        assert_eq!(R625HR_476CB0_STR_OFF, 0x2F4);

        #[derive(Clone, Copy, PartialEq, Debug)]
        enum Branch {
            Addr2f4,
            Code3,
            Code4,
            None,
        }
        fn branch(kind: u32) -> Branch {
            match R625HR_476CB0_JT[kind as usize] {
                0x0047_6D01 | 0x0047_6D29 => Branch::Addr2f4,
                0x0047_6D51 => Branch::Code3,
                0x0047_6D84 => Branch::Code4,
                _ => Branch::None,
            }
        }
        let table = [
            (0u32, Branch::Addr2f4),
            (1, Branch::Addr2f4),
            (2, Branch::None),
            (3, Branch::Code3),
            (4, Branch::Code4),
            (5, Branch::None),
            (6, Branch::None),
        ];
        for (k, want) in table {
            assert_eq!(branch(k), want, "kind {k}");
        }
        let base = "Player";
        assert_eq!(format!("{}{}", base, " - 7"), "Player - 7");
        assert_eq!(format!("{}", base), base);
    }

    #[test]
    fn r625hr_5649f1_unaligned_copy() {
        pin_ok(23);
        assert_eq!(R625HR_EAS[23], 0x0056_49F1);
        assert_eq!(R625HR_SIZES[23], 247);
        assert_eq!(R625HR_5649F1_ALIGN_MASK, 3);
        assert_eq!(R625HR_5649F1_BLOCK, 32);
        assert_eq!(R625HR_5649F1_WORD, 8);

        fn model_copy(base_low: usize, src: &[u8]) -> (Vec<u8>, usize) {
            let mut buf = vec![0xAAu8; src.len() + 32];
            let mut d = 0usize;
            let mut s = 0usize;
            let mut n = src.len() as i32;
            let mut addr = base_low;
            if (addr & 3) != 0 {
                if (addr & 1) != 0 && n >= 1 {
                    buf[d] = src[s];
                    d += 1;
                    s += 1;
                    n -= 1;
                    addr += 1;
                }
                if (addr & 2) != 0 && n >= 2 {
                    buf[d..d + 2].copy_from_slice(&src[s..s + 2]);
                    d += 2;
                    s += 2;
                    n -= 2;
                    addr += 2;
                }
                if (addr & 4) != 0 && n >= 4 {
                    buf[d..d + 4].copy_from_slice(&src[s..s + 4]);
                    d += 4;
                    s += 4;
                    n -= 4;
                    addr += 4;
                }
            }
            n -= 32;
            while n >= 0 {
                buf[d..d + 32].copy_from_slice(&src[s..s + 32]);
                d += 32;
                s += 32;
                n -= 32;
            }
            n += 24;
            while n >= 0 {
                buf[d..d + 8].copy_from_slice(&src[s..s + 8]);
                d += 8;
                s += 8;
                n -= 8;
            }
            n += 8;
            if n != 0 {
                if n >= 4 {
                    buf[d..d + 4].copy_from_slice(&src[s..s + 4]);
                    d += 4;
                    s += 4;
                    n -= 4;
                }
                if n >= 2 {
                    buf[d..d + 2].copy_from_slice(&src[s..s + 2]);
                    d += 2;
                    s += 2;
                    n -= 2;
                }
                if n != 0 {
                    buf[d] = src[s];
                    d += 1;
                }
            }
            (buf[..d].to_vec(), d)
        }
        for base_low in 0..8usize {
            for len in 0..=100usize {
                let src: Vec<u8> = (0..len).map(|i| (i * 7 + 3) as u8).collect();
                let (out, d) = model_copy(base_low, &src);
                assert_eq!(d, len, "base_low={base_low} len={len}");
                assert_eq!(out, src, "base_low={base_low} len={len}");
            }
        }
        let src = vec![1u8, 2, 3, 4, 5, 6, 7, 8, 9];
        let (out, d) = model_copy(3, &src);
        assert_eq!(out, src);
        assert_eq!(d, src.len());
    }

    #[test]
    fn r625hr_40d0e0_forward_probe() {
        pin_ok(24);
        assert_eq!(R625HR_EAS[24], 0x0040_D0E0);
        assert_eq!(R625HR_SIZES[24], 248);
        assert_eq!(R625HR_40D0E0_FLAG_1F8, 0x1F8);
        assert_eq!(R625HR_40D0E0_FLAG_MASK, 2);
        assert_eq!(R625HR_40D0E0_ABS_1AC, 0x1AC);
        assert_eq!(R625HR_40D0E0_MATRIX_OFF, 0x34);
        assert_eq!(R625HR_40D0E0_VEC_1B0, 0x1B0);
        assert_eq!(R625HR_40D0E0_STATE_834, 0x834);
        assert_eq!(R625HR_40D0E0_LIMIT_824, 0x824);
        assert_eq!(R625HR_40D0E0_LIMIT_BITS, 0x4120_0000);
        assert_eq!(f32::from_bits(R625HR_40D0E0_LIMIT_BITS as u32), 10.0);
        assert_eq!(R625HR_40D0E0_ID, 160);

        fn model(
            flag1f8: u8,
            abs1ac: u32,
            mat: &[f32; 9],
            vec: &[f32; 3],
            state834: u32,
            v824_bits: i32,
            calls: &mut Vec<(u32, u32)>,
        ) {
            if (flag1f8 & R625HR_40D0E0_FLAG_MASK) == 0 || (abs1ac & R625HR_49C_SIGN_MASK) == 0 {
                return;
            }
            let out = [
                mat[0] * vec[0] + mat[1] * vec[1] + mat[2] * vec[2],
                mat[3] * vec[0] + mat[4] * vec[1] + mat[5] * vec[2],
                mat[6] * vec[0] + mat[7] * vec[1] + mat[8] * vec[2],
            ];
            let v6 = out[2];
            if state834 != 0 {
                if state834 == 1 {
                    calls.push((1, R625HR_40D0E0_ID));
                }
            } else if v824_bits < R625HR_40D0E0_LIMIT_BITS && v6 < 0.0 {
                calls.push((0, R625HR_40D0E0_ID));
            }
        }
        let ident = [1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let neg = [0.0f32, 0.0, -1.0];
        let mut calls = Vec::new();
        model(0, 1, &ident, &neg, 0, 0, &mut calls);
        assert!(calls.is_empty());
        model(2, 0, &ident, &neg, 0, 0, &mut calls);
        assert!(calls.is_empty());
        model(2, 0x8000_0000, &ident, &neg, 0, 0, &mut calls);
        assert!(calls.is_empty());
        model(2, 1, &ident, &neg, 0, 0x4120_0000, &mut calls);
        assert!(calls.is_empty());
        model(2, 1, &ident, &neg, 0, 0x4110_0000, &mut calls);
        assert_eq!(calls, vec![(0, 160)]);
        calls.clear();
        model(2, 1, &ident, &neg, 1, 0x4120_0000, &mut calls);
        assert_eq!(calls, vec![(1, 160)]);
        calls.clear();
        model(2, 1, &ident, &neg, 2, 0, &mut calls);
        assert!(calls.is_empty());
        let pos = [0.0f32, 0.0, 1.0];
        model(2, 1, &ident, &pos, 0, 0, &mut calls);
        assert!(calls.is_empty());
        let mat2 = [0.0f32, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0];
        model(2, 1, &mat2, &[5.0, 6.0, 7.0], 0, 0, &mut calls);
        assert_eq!(calls, vec![(0, 160)]);
    }

    #[test]
    fn r625hr_4d5a60_text_layout_color() {
        pin_ok(25);
        assert_eq!(R625HR_EAS[25], 0x004D_5A60);
        assert_eq!(R625HR_SIZES[25], 248);
        assert_eq!(R625HR_4D5A60_7C4BEC_DUMP, [0; 7]);
        assert_eq!(
            R625HR_4D5A60_853A98_DUMP,
            [3840, 3840, 3840, 3840, 3840, 640, 3840]
        );
        assert_eq!(
            R625HR_4D5A60_853A9C_DUMP,
            [2160, 2160, 2160, 2160, 2160, 480, 2160]
        );
        assert_eq!(
            R625HR_4D5A60_7CB08C_BITS_DUMP,
            [
                0x4090_0000,
                0x4090_0000,
                0x4090_0000,
                0x4090_0000,
                0x4090_0000,
                0,
                0x4090_0000
            ]
        );
        assert_eq!(R625HR_4D5A60_599A67_BITS_DUMP, [0x41C0_0000; 7]);
        assert_eq!(
            R625HR_4D5A60_7CB070_BITS_DUMP,
            [
                0x4066_6667,
                0x4066_6667,
                0x4066_6667,
                0x4066_6667,
                0x4066_6667,
                0,
                0x4066_6667
            ]
        );
        assert_eq!(
            R625HR_4D5A60_5C09A0_DUMP,
            [
                0xFFC0_C0C0,
                0xFFC0_C0C0,
                0xFFC0_C0C0,
                0xFFC0_C0C0,
                0xFFC0_C0C0,
                0xFFFF_FFFF,
                0xFFFF_E440
            ]
        );
        assert_eq!(f32::from_bits(R625HR_4D5A60_7CB08C_BITS_DUMP[0]), 4.5);
        assert_eq!(f32::from_bits(R625HR_4D5A60_599A67_BITS_DUMP[0]), 24.0);
        assert!(close(
            f32::from_bits(R625HR_4D5A60_7CB070_BITS_DUMP[0]),
            3.6,
            1e-6
        ));
        assert_eq!(R625HR_4D5A60_FIELD_A08, 0xA08);
        assert_eq!(R625HR_4D5A60_MIN_64, 64);
        assert_eq!(R625HR_4D5A60_MAX_148, 148);
        assert_eq!(R625HR_4D5A60_MOD_1F, 31);
        assert_eq!(R625HR_4D5A60_MOD_10, 16);
        assert_eq!(R625HR_4D5A60_COLOR_A, 0x9FFA_0000);
        assert_eq!(R625HR_4D5A60_COLOR_B, 0x9FFA_FA00);
        assert_eq!(R625HR_4D5A60_STRING_ID, 0x381);
        assert_eq!(R625HR_4D5A60_HALF, 2);

        fn color_for(v: i32) -> Option<u32> {
            if v < R625HR_4D5A60_MIN_64 {
                return None;
            }
            if v < R625HR_4D5A60_MAX_148 && (v & R625HR_4D5A60_MOD_1F) < R625HR_4D5A60_MOD_10 {
                Some(R625HR_4D5A60_COLOR_A)
            } else {
                Some(R625HR_4D5A60_COLOR_B)
            }
        }
        assert_eq!(color_for(63), None);
        assert_eq!(color_for(64), Some(R625HR_4D5A60_COLOR_A));
        assert_eq!(color_for(79), Some(R625HR_4D5A60_COLOR_A));
        assert_eq!(color_for(80), Some(R625HR_4D5A60_COLOR_B));
        assert_eq!(color_for(128), Some(R625HR_4D5A60_COLOR_A));
        assert_eq!(color_for(143), Some(R625HR_4D5A60_COLOR_A));
        assert_eq!(color_for(144), Some(R625HR_4D5A60_COLOR_B));
        assert_eq!(color_for(147), Some(R625HR_4D5A60_COLOR_B));
        assert_eq!(color_for(148), Some(R625HR_4D5A60_COLOR_B));
        assert_eq!(color_for(200), Some(R625HR_4D5A60_COLOR_B));

        #[allow(clippy::too_many_arguments)]
        fn layout(
            t: i32,
            w: i32,
            h: i32,
            scale: f32,
            line: f32,
            fast: bool,
            a1: i32,
        ) -> (i32, i32) {
            let x = (w - t) / 2;
            let mut y = (h as f64 - (scale as f64 * line as f64)).round_ties_even() as i32;
            if fast && a1 == 0 {
                y -= h / 2;
            }
            (x, y)
        }
        assert_eq!(layout(1000, 3840, 2160, 4.5, 24.0, false, 1).1, 2052);
        assert_eq!(layout(1000, 3840, 2160, 4.5, 24.0, true, 0).1, 2052 - 1080);
        assert_eq!(layout(1000, 3840, 2160, 4.5, 24.0, true, 1).1, 2052);
        assert_eq!(layout(1000, 3840, 2160, 4.5, 24.0, false, 0).1, 2052);
        assert_eq!(layout(0, 3840, 2160, 4.5, 24.0, false, 1).0, 1920);
        assert_eq!(layout(1000, 3840, 2160, 4.5, 24.0, false, 1).0, 1420);
        assert_eq!(layout(1000, 640, 480, 0.0, 24.0, false, 1).1, 480);
        assert_eq!((4.5f64 * 24.0f64) as i32, 108);
        assert_eq!(2160 - 108, 2052);
        assert_eq!(2160 / 2, 1080);
    }
}
