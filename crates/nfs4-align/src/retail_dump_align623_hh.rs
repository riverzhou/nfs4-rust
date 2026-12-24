//! Round 623 Batch HH -- dump-numeric alignment of 14 functions (189-191 B).
//!
//! Evidence: every code hash, immediate and global below was read from the seven
//! sparse read-only dumps through `tools/research/dump_align_kit.py` (ranges
//! sidecars; never indexed by VA). All 14 bodies are byte-identical in 7/7 dumps
//! (`kit.code_pin(ea, size)`); the SHA-256/FNV-64 pins live in the tables below.
//! Dump globals/tables quoted by the tests were read through the same kit.
//!
//! Notes on dump coverage: the racer pointer at +0x5B0 (used by `sub_41B110`,
//! `sub_429A00`) is zero in all seven captures, and `sub_4413C0`'s slot table is
//! populated only in the `pause` capture. Those code paths are therefore
//! model-tested with synthetic inputs while every constant/offset they use is
//! pinned from the dumps.

#![allow(dead_code)]

pub const R623HH_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R623HH_NAMES: [&str; 14] = [
    "sub_41B110",
    "sub_45E400",
    "sub_516810",
    "sub_53B480",
    "sub_407BA0",
    "sub_429A00",
    "sub_511E70",
    "sub_517240",
    "sub_54AD30",
    "sub_557D80",
    "sub_4413C0",
    "sub_471950",
    "sub_4A7D50",
    "sub_4EE950",
];

pub const R623HH_EAS: [u32; 14] = [
    0x0041_B110,
    0x0045_E400,
    0x0051_6810,
    0x0053_B480,
    0x0040_7BA0,
    0x0042_9A00,
    0x0051_1E70,
    0x0051_7240,
    0x0054_AD30,
    0x0055_7D80,
    0x0044_13C0,
    0x0047_1950,
    0x004A_7D50,
    0x004E_E950,
];

pub const R623HH_SIZES: [u16; 14] = [
    189, 189, 189, 189, 190, 190, 190, 190, 190, 190, 191, 191, 191, 191,
];

pub const R623HH_CODE_SHA256: [&str; 14] = [
    "ed03ec72bb125a9ef845a9be0209941aef19558a4aacd04733d02ecaacf3f6fd",
    "3b51a74fea8fece7954f607c891302e58d093876b4c32063f5790d01ee4f90fc",
    "16b5499313e0d2d25f070c3f07ab2d169e15d9a2fadd6efe134ca54fd581b912",
    "645addee26e31077b3d0b9bc638854070178e08497734ba8ddef6ccb47c17c96",
    "cc04b924c8c049d1c874f51e9faecf40f9720d233ae5b8e7a83e24177788accf",
    "0106ed527ecf0ed4b9d3a271f542e86b50b142fa9645127919d1409794f3df2a",
    "b35d0243a338b6c47cf5dd062c658f6b29966c23ead840e001e1925599a827e0",
    "fe691e081fbb8a70e7f25f2823d3df4eb650f6daacd39cb0448291227cd54603",
    "524e2d76924422abdfb62961d0077212615fee40286106fcd4511d48a744d04f",
    "4f909787fd4314d74c8dbd25d33bbb1a4dc5f9fd4e293a19d38e7e8f980023f8",
    "7dd8592ccc37e8bce8a1b07fae3169159fd44061b4bbf2ec97499aab409197a3",
    "39b3212d48d095d72f4951abc792feb91f12ed535954f3cb021d330bb7d79652",
    "56fe36bc54e80c62341d4c30463a80eaef9d9ef70f299dfcd85b2129d330a88c",
    "e5a49b314589c3a59ca1062bd79fabdeb944d5cd50112c26e88d82106a2c0b46",
];

pub const R623HH_CODE_FNV64: [u64; 14] = [
    0xD639_4999_7EC5_0550,
    0xBBB3_CDF8_6505_7F6C,
    0x9F13_5784_8208_BC1D,
    0xDE5F_3280_CDB7_400B,
    0xC361_1CE6_0395_D38B,
    0x1854_2D25_9EEF_6488,
    0x849E_30E5_BC02_C316,
    0xC2A9_E3D1_4BD6_7E99,
    0xEBAC_82E7_C4B2_3750,
    0x980E_68AB_480C_778B,
    0x4183_BF0E_03B3_F9CB,
    0x3799_5A1E_F774_ED48,
    0x2CF1_4EE6_387B_1F64,
    0xC0A6_A272_13DB_7ED4,
];

// ---------------------------------------------------------------------------
// sub_41B110: world position + 0.4 * velocity, relative to object position.
// ---------------------------------------------------------------------------
pub const R623HH_41B110_SCALE_BITS: u32 = 0x3ECC_CCCD; // 0.4f32
pub const R623HH_41B110_STATE_PTR_OFF: usize = 0x5B0; // 1456
pub const R623HH_41B110_POS_OFF: usize = 8;
pub const R623HH_41B110_VEL_OFF: usize = 0x14; // 20
pub const R623HH_41B110_SUB_818_OFF: usize = 0x818; // 2072
pub const R623HH_41B110_OUT_828_OFF: usize = 0x828; // 2088
pub const R623HH_41B110_RACER0_POS_BITS: [u32; 3] = [0xC2A1_9404, 0x4104_9BF5, 0x4281_E6C1];
pub const R623HH_41B110_RACER0_5B0_DUMP: [u32; 7] = [0; 7];
pub const R623HH_41B110_RACER0_5B4_DUMP: [u32; 7] = [
    0x005C_B588,
    0x005C_B588,
    0x005C_B588,
    0x005C_B588,
    0x005C_B588,
    0,
    0x005C_B588,
];

// ---------------------------------------------------------------------------
// sub_45E400: argmin over 379 {a,b,c,out} 16-byte records, early-out at score 0.
// ---------------------------------------------------------------------------
pub const R623HH_45E400_COUNT: usize = 379;
pub const R623HH_45E400_STRIDE: usize = 16;
pub const R623HH_45E400_TABLE_VA: u32 = 0x005B_099C;
pub const R623HH_45E400_FIRST4: [[u32; 4]; 4] = [
    [104, 82, 19, 3],
    [95, 99, 104, 8],
    [16, 11, 25, 7],
    [93, 97, 104, 8],
];
pub const R623HH_45E400_LAST: [u32; 4] = [240, 240, 240, 4];
pub const R623HH_45E400_TABLE_SHA256: &str =
    "2d68c5d91e9ec8e4dfff1aec75381780d155d6d9df24f7eb4aaaf8547530d4a1";

// ---------------------------------------------------------------------------
// sub_516810: version check -> optional config verify -> status/fallback.
// ---------------------------------------------------------------------------
pub const R623HH_516810_STATUS_ARG: u32 = 0x2B;
pub const R623HH_516810_ERR_ARG: u32 = 0x347;
pub const R623HH_516810_FALLBACK_ARG: u32 = 0x17;
pub const R623HH_516810_STATUS_VA: u32 = 0x0085_3568;
pub const R623HH_516810_STATUS_FALLBACK: u32 = 0xFFFF_FFFE;
pub const R623HH_516810_BUF_VA: u32 = 0x0085_2760;
pub const R623HH_516810_CALLBACK: u32 = 0x0051_7890;
pub const R623HH_516810_MSG_VA: u32 = 0x0059_E786;
pub const R623HH_516810_MSG: &str = "Verifying game version.";
pub const R623HH_516810_DUMP_STATUS: [u32; 7] = [0; 7];
pub const R623HH_516810_DUMP_BUF_NONZERO: [usize; 7] = [0; 7];

// ---------------------------------------------------------------------------
// sub_53B480: six-entry key search, remember index and toggle on re-select.
// ---------------------------------------------------------------------------
pub const R623HH_53B480_PTR_VA: u32 = 0x008A_F08C;
pub const R623HH_53B480_INDEX_VA: u32 = 0x008A_F088;
pub const R623HH_53B480_TABLE_VA: u32 = 0x008A_F090;
pub const R623HH_53B480_STRIDE: u32 = 288;
pub const R623HH_53B480_COUNT: u32 = 6;
pub const R623HH_53B480_INDEX_DUMP: [u32; 7] = [0; 7];
pub const R623HH_53B480_HEADER_COUNT: [u32; 7] = [6; 7];
pub const R623HH_53B480_HEADER_CURRENT: [u32; 7] = [0; 7];
pub const R623HH_53B480_HEADER_FLAG: [u32; 7] = [1; 7];
pub const R623HH_53B480_ENTRIES: [[u32; 6]; 6] = [
    [0x113, 0x66, 0x129, 0x74, 0x16, 0x0E],
    [0x129, 0x66, 0x182, 0x74, 0x59, 0x0E],
    [0x182, 0x66, 0x1A9, 0x74, 0x27, 0x0E],
    [0x1A9, 0x66, 0x216, 0x74, 0x6D, 0x0E],
    [0x216, 0x66, 0x233, 0x74, 0x1D, 0x0E],
    [0x233, 0x66, 0x269, 0x74, 0x36, 0x0E],
];

// ---------------------------------------------------------------------------
// sub_407BA0: mirror-camera state init (0xFF_FFFF marker), tick, gated submit.
// ---------------------------------------------------------------------------
pub const R623HH_407BA0_OBJ_PTR_VA: u32 = 0x0066_1AC8;
pub const R623HH_407BA0_OBJ_PTR_DUMP: [u32; 7] = [
    0x0066_1D98,
    0x0066_1D98,
    0x0066_1D98,
    0x0066_1D98,
    0x0066_1D98,
    0,
    0x0066_1D98,
];
pub const R623HH_407BA0_MIRROR_PTR_OFF: usize = 0x5B4;
pub const R623HH_407BA0_MIRROR_PTR_DUMP: [u32; 7] = [
    0x005C_B588,
    0x005C_B588,
    0x005C_B588,
    0x005C_B588,
    0x005C_B588,
    0,
    0x005C_B588,
];
pub const R623HH_407BA0_TICK_VA: u32 = 0x0085_3B5C;
pub const R623HH_407BA0_TICK_DUMP: [u32; 7] = [559, 466, 468, 669, 674, 0, 470];
pub const R623HH_407BA0_GATE_A_VA: u32 = 0x0068_1DD8;
pub const R623HH_407BA0_GATE_A_DUMP: [u32; 7] = [0; 7];
pub const R623HH_407BA0_GATE_B_VA: u32 = 0x0066_1A80;
pub const R623HH_407BA0_GATE_B_DUMP: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
pub const R623HH_407BA0_INIT_MAGIC: u32 = 0x00FF_FFFF;
pub const R623HH_407BA0_MIRROR_DUMP: [u32; 26] = [
    0,
    0,
    0,
    0,
    0x0066_1D98,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0x280,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
];

// ---------------------------------------------------------------------------
// sub_429A00: frame gate, squared value clamped to 5625 / 10000, calls 0x5259B0.
// ---------------------------------------------------------------------------
pub const R623HH_429A00_STATE_PTR_OFF: usize = 0x5B0;
pub const R623HH_429A00_MATCH_OFF: usize = 0x1E8;
pub const R623HH_429A00_FRAME_VA: u32 = 0x007C_4D24;
pub const R623HH_429A00_MODE_VA: u32 = 0x007C_4BEC;
pub const R623HH_429A00_ALT_VA: u32 = 0x007C_4BE4;
pub const R623HH_429A00_FRAME_DUMP: [u32; 7] = [0; 7];
pub const R623HH_429A00_MODE_DUMP: [u32; 7] = [0; 7];
pub const R623HH_429A00_ALT_DUMP: [u32; 7] = [0; 7];
pub const R623HH_429A00_VEC_VA: u32 = 0x005C_EF24;
pub const R623HH_429A00_VEC_PAIRFINAL: [u32; 8] = [
    0xC29F_7FC3,
    0x410A_0FB5,
    0x4280_658D,
    0xBF16_1377,
    0x34C8_0000,
    0xBF4F_5E14,
    0x3DD1_4000,
    0x3F7D_F200,
];
pub const R623HH_429A00_VEC_TAIL: [u32; 5] = [
    0xBF16_1377,
    0x34C8_0000,
    0xBF4F_5E14,
    0x3DD1_4000,
    0x3F7D_F200,
];
pub const R623HH_429A00_LIMIT_BASE: i32 = 5625;
pub const R623HH_429A00_LIMIT_ALT: i32 = 10000;

// ---------------------------------------------------------------------------
// sub_511E70: 32-byte PackBits-like decode into byte_8524D8; returns bytes used.
// ---------------------------------------------------------------------------
pub const R623HH_511E70_CURSOR_VA: u32 = 0x0082_9078;
pub const R623HH_511E70_CURSOR_DUMP: [u32; 7] = [0; 7];
pub const R623HH_511E70_STREAM_VA: u32 = 0x0082_AE98;
pub const R623HH_511E70_STREAM_PREFIX: [u8; 16] = [
    0x20, 0x00, 0x20, 0x00, 0x20, 0x00, 0x20, 0x00, 0x20, 0x00, 0x20, 0x00, 0x20, 0x00, 0x20, 0x00,
];
pub const R623HH_511E70_OUT_VA: u32 = 0x0085_24D8;
pub const R623HH_511E70_OUT_NONZERO: [usize; 7] = [0; 7];

// ---------------------------------------------------------------------------
// sub_517240: registry-backed media init, 88/0/1 struct, ready flag / rollback.
// ---------------------------------------------------------------------------
pub const R623HH_517240_FLAG_VA: u32 = 0x0085_35D4;
pub const R623HH_517240_FLAG_DUMP: [u32; 7] = [0; 7];
pub const R623HH_517240_NAME_VA: u32 = 0x0059_E90D;
pub const R623HH_517240_NAME: &str = "NFS 4";
pub const R623HH_517240_BUF_VA: u32 = 0x0085_3698;
pub const R623HH_517240_BUF_NONZERO: [usize; 7] = [0; 7];
pub const R623HH_517240_OBJ_VA: u32 = 0x0085_35E0;
pub const R623HH_517240_OBJ_NONZERO: [usize; 7] = [0; 7];
pub const R623HH_517240_CB_VA: u32 = 0x0085_35C0;
pub const R623HH_517240_CB_NONZERO: [usize; 7] = [0; 7];
pub const R623HH_517240_STRUCT: [u32; 7] = [0, 0, 0, 0, 0x58, 0, 1];

// ---------------------------------------------------------------------------
// sub_54AD30: 32 x 100-byte slot table; tag = a2 << 16; peer byte at +0x37.
// ---------------------------------------------------------------------------
pub const R623HH_54AD30_TABLE_VA: u32 = 0x009E_F3B8;
pub const R623HH_54AD30_STRIDE: usize = 100;
pub const R623HH_54AD30_ENTRIES: usize = 32;
pub const R623HH_54AD30_STATE_OFF: usize = 0x0C;
pub const R623HH_54AD30_CLEAR_OFF: usize = 0x14;
pub const R623HH_54AD30_TAG_OFF: usize = 0x1C;
pub const R623HH_54AD30_LEVEL_OFF: usize = 0x2A;
pub const R623HH_54AD30_PEER_OFF: usize = 0x37;
pub const R623HH_54AD30_PAIRFINAL_IDS: [i32; 32] = [
    1184, 1057, 98, 1091, 1124, 1157, 1222, 1255, 1288, 1321, 1354, 1387, 1420, 1453, 1486, 1519,
    1552, 1585, 626, 659, 692, 725, 758, 791, 824, 857, 890, 923, 956, 989, 1022, 1055,
];
pub const R623HH_54AD30_PAIRFINAL_ACTIVE_MASK: u32 = 0xC001_00FB;
pub const R623HH_54AD30_PAIRFINAL_ACTIVE_COUNT: u32 = 10;
pub const R623HH_54AD30_PAIRFINAL_ENTRY0_TAG: u32 = 0x0018_0000;
pub const R623HH_54AD30_PAIRFINAL_ENTRY0_LEVEL: i32 = 7;
pub const R623HH_54AD30_PAIRFINAL_PEER_NONZERO: usize = 0;
pub const R623HH_54AD30_PAIRFINAL_TABLE_SHA256: &str =
    "4dbcbb2c2052313d8f61ffcdf0f6667ae801f470c9120d3d6a8191b70469ecd8";

// ---------------------------------------------------------------------------
// sub_557D80: Winsock init, register slot 0 on two callback tables.
// ---------------------------------------------------------------------------
pub const R623HH_557D80_STATE_VA: u32 = 0x005C_3A24;
pub const R623HH_557D80_STATE_DUMP: [u32; 7] = [
    0x00B4_0FE0,
    0x001F_0FE0,
    0x001F_0FE0,
    0x028F_0FE0,
    0x001F_0FE0,
    0x00A8_0FE0,
    0x001F_0FE0,
];
pub const R623HH_557D80_READY_VA: u32 = 0x005C_5824;
pub const R623HH_557D80_READY_DUMP: [u32; 7] = [0; 7];
pub const R623HH_557D80_CB0_VA: u32 = 0x005C_57E0;
pub const R623HH_557D80_CB1_VA: u32 = 0x005C_57E4;
pub const R623HH_557D80_CB0_DUMP: [u32; 7] = [0x0055_7B10; 7];
pub const R623HH_557D80_CB1_DUMP: [u32; 7] = [0x0057_0120; 7];
pub const R623HH_557D80_SLOT0_VA: u32 = 0x005C_57C4;
pub const R623HH_557D80_SLOT0_DUMP: [u32; 7] = [0x005A_A2A4; 7];
pub const R623HH_557D80_COUNT_VA: u32 = 0x005C_5784;
pub const R623HH_557D80_COUNT_DUMP: [u32; 7] = [0; 7];
pub const R623HH_557D80_RET_VA: u32 = 0x005C_57C8;
pub const R623HH_557D80_RET_DUMP: [u32; 7] = [0x121E_C2E0; 7];
pub const R623HH_557D80_ARR1_VA: u32 = 0x009E_C31C;
pub const R623HH_557D80_ARR2_VA: u32 = 0x009E_C2FC;
pub const R623HH_557D80_ARR_NONZERO: [usize; 7] = [0; 7];
pub const R623HH_557D80_BLOCK_VA: u32 = 0x005C_7644;
pub const R623HH_557D80_BLOCK_DWORDS: [u32; 8] = [
    0,
    0,
    0x0057_15B0,
    0x0057_1670,
    0x0057_1730,
    0x0057_1810,
    0x0057_1910,
    0x0057_19B0,
];
pub const R623HH_557D80_WINSOCK_VERSION: u32 = 0x101;

// ---------------------------------------------------------------------------
// sub_4413C0: slot table -> object table -> switch on class (25..31).
// ---------------------------------------------------------------------------
pub const R623HH_4413C0_SLOT_VA: u32 = 0x0066_1958;
pub const R623HH_4413C0_TABLE_VA: u32 = 0x0066_0DF0;
pub const R623HH_4413C0_FLAGS_VA: u32 = 0x007C_4D30;
pub const R623HH_4413C0_FLAGS_DUMP: [u32; 7] = [0; 7];
pub const R623HH_4413C0_CTX_VA: u32 = 0x0068_1DD4;
pub const R623HH_4413C0_CTX_DUMP: [u32; 7] = [0; 7];
pub const R623HH_4413C0_JT_VA: u32 = 0x0044_1398;
pub const R623HH_4413C0_JT: [u32; 7] = [
    0x0044_1443,
    0x0044_142F,
    0x0044_1456,
    0x0044_1456,
    0x0044_1456,
    0x0044_1439,
    0x0044_1466,
];
pub const R623HH_4413C0_660DF0: [u32; 16] = [
    0,
    0,
    0x0065_AD10,
    0,
    0x0065_B030,
    0,
    0x0065_B350,
    0,
    0x0065_B670,
    0,
    0x0065_B990,
    0,
    0x0065_BCB0,
    0,
    0x0065_BFD0,
    0,
];
pub const R623HH_4413C0_PAUSE_SLOT0: u32 = 0x0065_F1D0;
pub const R623HH_4413C0_PAUSE_RESULT: u32 = 23;
pub const R623HH_4413C0_PAUSE_V4_INDEX: usize = 46;
pub const R623HH_4413C0_PAUSE_V4: u32 = 0x0065_F1D0;

// ---------------------------------------------------------------------------
// sub_471950: find first unused P### folder by create/delete exist.nam probe.
// ---------------------------------------------------------------------------
pub const R623HH_471950_FMT_VA: u32 = 0x0059_4498;
pub const R623HH_471950_FMT: &str = "P%03d";
pub const R623HH_471950_EXIST_VA: u32 = 0x0059_448B;
pub const R623HH_471950_EXIST: &str = "exist.nam";
pub const R623HH_471950_MODE_VA: u32 = 0x0059_4495;
pub const R623HH_471950_MODE: &str = "wb";
pub const R623HH_471950_SLASH_VA: u32 = 0x0059_7A87;
pub const R623HH_471950_SLASH: &str = "\\";

// ---------------------------------------------------------------------------
// sub_4A7D50: switch(a1+1) selects a 2D direction, calls 0x4B2700(x,y).
// ---------------------------------------------------------------------------
pub const R623HH_4A7D50_JT_VA: u32 = 0x004A_7D2C;
pub const R623HH_4A7D50_JT: [u32; 9] = [
    0x004A_7D72,
    0x004A_7D7F,
    0x004A_7D8D,
    0x004A_7D9D,
    0x004A_7DAB,
    0x004A_7DB8,
    0x004A_7DC6,
    0x004A_7DD6,
    0x004A_7DE4,
];
pub const R623HH_4A7D50_PAIRS: [(i8, i8); 9] = [
    (0, 0),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
    (0, -1),
    (1, -1),
    (1, 0),
    (1, 1),
];
pub const R623HH_4A7D50_SET_X_VA: u32 = 0x0074_1A50;
pub const R623HH_4A7D50_SET_Y_VA: u32 = 0x0074_1A54;
pub const R623HH_4A7D50_SET_DUMP: [u32; 7] = [0; 7];
pub const R623HH_4A7D50_DEFAULT_TARGET: u32 = 0x004A_7DEF;

// ---------------------------------------------------------------------------
// sub_4EE950: rescale V by 255/(255-A) when A != 255, clamp to 255, lookup RGB.
// ---------------------------------------------------------------------------
pub const R623HH_4EE950_ALPHA_MAX_VA: u32 = 0x0059_A2E4;
pub const R623HH_4EE950_ALPHA_MAX_BITS: u64 = 0x406F_E000_0000_0000; // 255.0
pub const R623HH_4EE950_SIX_VA: u32 = 0x0059_A2D4;
pub const R623HH_4EE950_SIX_BITS: u64 = 0x4018_0000_0000_0000; // 6.0 (helper 0x4EE210)
pub const R623HH_4EE950_VALUE_MAX: i32 = 255;

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_pin(i: usize) {
        assert_eq!(R623HH_CODE_SHA256[i].len(), 64);
        assert_ne!(R623HH_CODE_FNV64[i], 0);
        assert!(R623HH_EAS[i] >= 0x0040_0000);
    }

    #[test]
    fn r623hh_41b110_scale_position_and_field_copy() {
        assert_pin(0);
        assert_eq!(R623HH_EAS[0], 0x0041_B110);
        assert_eq!(R623HH_SIZES[0], 189);
        assert_eq!(R623HH_41B110_SCALE_BITS, 0.4f32.to_bits());
        let scale = f32::from_bits(R623HH_41B110_SCALE_BITS);
        assert!((scale - 0.4).abs() < 1e-7);
        assert_eq!(R623HH_41B110_RACER0_5B0_DUMP, [0u32; 7]);
        assert!(R623HH_41B110_RACER0_5B4_DUMP[..5]
            .iter()
            .all(|&p| p == 0x005C_B588));

        let model = |pos: [f32; 3], vel: [f32; 3], obj: [f32; 3], sub818: u32| {
            let p = [
                pos[0] + vel[0] * scale,
                pos[1] + vel[1] * scale,
                pos[2] + vel[2] * scale,
            ];
            ([p[0] - obj[0], p[1] - obj[1], p[2] - obj[2]], sub818)
        };
        let (out, copied) = model(
            [1.0, 2.0, 3.0],
            [10.0, 20.0, 30.0],
            [0.5, 1.5, 2.5],
            0x3FC0_0000,
        );
        assert!((out[0] - 4.5).abs() < 1e-6);
        assert!((out[1] - 8.5).abs() < 1e-6);
        assert!((out[2] - 12.5).abs() < 1e-6);
        assert_eq!(copied, 0x3FC0_0000);
        let r0: Vec<f32> = R623HH_41B110_RACER0_POS_BITS
            .iter()
            .map(|&b| f32::from_bits(b))
            .collect();
        assert!((r0[0] + 80.789093).abs() < 1e-5);
        assert!((r0[1] - 8.288075).abs() < 1e-5);
        assert!((r0[2] - 64.950691).abs() < 1e-5);
    }

    #[test]
    fn r623hh_45e400_argmin_over_379_and_zero_early_exit() {
        assert_pin(1);
        assert_eq!(R623HH_EAS[1], 0x0045_E400);
        assert_eq!(R623HH_SIZES[1], 189);
        assert_eq!(R623HH_45E400_COUNT, 379);
        assert_eq!(R623HH_45E400_STRIDE, 16);
        assert_eq!(R623HH_45E400_FIRST4[0], [0x68, 0x52, 0x13, 0x03]);
        assert_eq!(R623HH_45E400_FIRST4[1], [0x5F, 0x63, 0x68, 0x08]);
        assert_eq!(R623HH_45E400_FIRST4[2], [0x10, 0x0B, 0x19, 0x07]);
        assert_eq!(R623HH_45E400_FIRST4[3], [0x5D, 0x61, 0x68, 0x08]);
        assert_eq!(R623HH_45E400_LAST, [240, 240, 240, 4]);
        assert_eq!(R623HH_45E400_TABLE_SHA256.len(), 64);

        let select = |scores: &[i32; R623HH_45E400_COUNT]| -> usize {
            let mut best = scores[0];
            let mut best_i = 0usize;
            let mut i = 1usize;
            while i < R623HH_45E400_COUNT {
                let s = scores[i];
                if s < best {
                    best = s;
                    best_i = i;
                    if s == 0 {
                        break;
                    }
                }
                i += 1;
            }
            best_i
        };
        let mut scores = [100i32; R623HH_45E400_COUNT];
        scores[7] = 5;
        scores[300] = 6;
        assert_eq!(select(&scores), 7);
        scores[300] = 5; // tie at 5: first (7) wins because comparison is strict
        assert_eq!(select(&scores), 7);
        scores[3] = 0;
        scores[4] = -1; // zero at index 3 stops the scan before the lower value
        assert_eq!(select(&scores), 3);
        let mut zero_first = [100i32; R623HH_45E400_COUNT];
        zero_first[0] = 0;
        zero_first[9] = -1; // index 0 zero does not stop the scan
        assert_eq!(select(&zero_first), 9);
    }

    #[test]
    fn r623hh_516810_version_verify_branches_and_fallback_status() {
        assert_pin(2);
        assert_eq!(R623HH_EAS[2], 0x0051_6810);
        assert_eq!(R623HH_SIZES[2], 189);
        assert_eq!(R623HH_516810_STATUS_ARG, 0x2B);
        assert_eq!(R623HH_516810_ERR_ARG, 0x347);
        assert_eq!(R623HH_516810_FALLBACK_ARG, 0x17);
        assert_eq!(R623HH_516810_MSG, "Verifying game version.");
        assert_eq!(R623HH_516810_MSG.len(), 23);
        assert_eq!(R623HH_516810_DUMP_STATUS, [0u32; 7]);
        assert_eq!(R623HH_516810_DUMP_BUF_NONZERO, [0usize; 7]);
        assert_eq!(R623HH_516810_STATUS_FALLBACK, 0xFFFF_FFFE);

        let model =
            |f1630: bool, f3f0: bool, status: &mut u32, log: &mut Vec<&'static str>| -> u32 {
                log.push("530080:2b");
                log.push("517920:1");
                if f1630 {
                    log.push("517920:1:msg");
                    if f3f0 {
                        log.push("530080:347");
                        log.push("517920:1");
                        return 1;
                    }
                    log.push("517980:1");
                    log.push("47c450:buf");
                    0
                } else {
                    log.push("517980:1");
                    if *status == 0 {
                        *status = R623HH_516810_STATUS_FALLBACK;
                    }
                    log.push("517680:status");
                    log.push("517360:17:0");
                    0
                }
            };
        let mut log = Vec::new();
        let mut status = 0u32;
        assert_eq!(model(false, false, &mut status, &mut log), 0);
        assert_eq!(status, 0xFFFF_FFFE);
        assert_eq!(
            log,
            vec![
                "530080:2b",
                "517920:1",
                "517980:1",
                "517680:status",
                "517360:17:0"
            ]
        );
        let mut log = Vec::new();
        let mut status = 7u32;
        assert_eq!(model(false, true, &mut status, &mut log), 0);
        assert_eq!(status, 7);
        let mut log = Vec::new();
        let mut status = 0u32;
        assert_eq!(model(true, true, &mut status, &mut log), 1);
        assert_eq!(
            log,
            vec![
                "530080:2b",
                "517920:1",
                "517920:1:msg",
                "530080:347",
                "517920:1"
            ]
        );
        let mut log = Vec::new();
        assert_eq!(model(true, false, &mut status, &mut log), 0);
        assert_eq!(log.last(), Some(&"47c450:buf"));
    }

    #[test]
    fn r623hh_53b480_six_entry_search_and_reselect_toggle() {
        assert_pin(3);
        assert_eq!(R623HH_EAS[3], 0x0053_B480);
        assert_eq!(R623HH_SIZES[3], 189);
        assert_eq!(R623HH_53B480_STRIDE, 288);
        assert_eq!(R623HH_53B480_INDEX_DUMP, [0u32; 7]);
        assert_eq!(R623HH_53B480_HEADER_COUNT, [6u32; 7]);
        assert_eq!(R623HH_53B480_HEADER_CURRENT, [0u32; 7]);
        assert_eq!(R623HH_53B480_HEADER_FLAG, [1u32; 7]);
        assert_eq!(
            R623HH_53B480_ENTRIES[0],
            [0x113, 0x66, 0x129, 0x74, 0x16, 0x0E]
        );
        assert_eq!(
            R623HH_53B480_ENTRIES[5],
            [0x233, 0x66, 0x269, 0x74, 0x36, 0x0E]
        );

        #[derive(Clone)]
        struct State {
            current: u32,
            flag: u32,
            f110: u32,
            f114: u32,
        }
        let search = |state: &mut State, hits: &[bool; 6]| -> Option<usize> {
            for i in 0..6 {
                if hits[i] {
                    if state.current == i as u32 {
                        state.flag = u32::from(state.flag == 0);
                    }
                    state.current = i as u32;
                    state.f114 = 0;
                    state.f110 = 0;
                    return Some(i);
                }
            }
            None
        };
        let mut st = State {
            current: 0,
            flag: 1,
            f110: 9,
            f114: 9,
        };
        assert_eq!(
            search(&mut st, &[true, false, false, false, false, false]),
            Some(0)
        );
        assert_eq!((st.current, st.flag, st.f110, st.f114), (0, 0, 0, 0));
        let mut st = State {
            current: 0,
            flag: 1,
            f110: 9,
            f114: 9,
        };
        assert_eq!(
            search(&mut st, &[false, false, true, false, false, false]),
            Some(2)
        );
        assert_eq!((st.current, st.flag, st.f110, st.f114), (2, 1, 0, 0));
        assert_eq!(
            search(&mut st, &[false, false, true, false, false, false]),
            Some(2)
        );
        assert_eq!((st.current, st.flag), (2, 0));
        assert_eq!(search(&mut st, &[false; 6]), None);
        assert_eq!(st.current, 2);
    }

    #[test]
    fn r623hh_407ba0_mirror_state_init_tick_and_gated_submit() {
        assert_pin(4);
        assert_eq!(R623HH_EAS[4], 0x0040_7BA0);
        assert_eq!(R623HH_SIZES[4], 190);
        assert_eq!(R623HH_407BA0_OBJ_PTR_DUMP[0], 0x0066_1D98);
        assert_eq!(R623HH_407BA0_OBJ_PTR_DUMP[5], 0);
        assert_eq!(R623HH_407BA0_MIRROR_PTR_DUMP[0], 0x005C_B588);
        assert_eq!(R623HH_407BA0_TICK_DUMP, [559, 466, 468, 669, 674, 0, 470]);
        assert_eq!(R623HH_407BA0_GATE_A_DUMP, [0u32; 7]);
        assert_eq!(R623HH_407BA0_GATE_B_DUMP, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R623HH_407BA0_MIRROR_DUMP[4], 0x0066_1D98);
        assert_eq!(R623HH_407BA0_MIRROR_DUMP[14], 0x280);
        assert_eq!(R623HH_407BA0_INIT_MAGIC, 0x00FF_FFFF);

        let model = |f: &mut [u32; 26],
                     tick: u32,
                     gate: bool,
                     r414710: u32,
                     r407aa0: u32,
                     log: &mut Vec<&'static str>|
         -> u32 {
            if f[0] == 0 {
                f[0] = 1;
                f[1] = tick;
                f[2] = R623HH_407BA0_INIT_MAGIC;
                f[15] = 0;
                f[25] = 0;
                f[24] = 0;
                f[4] = 0x0066_1D98;
            }
            f[9] = f[9].wrapping_add(1);
            f[10] = 0;
            f[5] = 0;
            log.push("414710");
            if gate {
                log.push("4153d0");
                log.push("407aa0:0,4,0,v2,0,0");
                r407aa0
            } else {
                r414710
            }
        };
        let mut f = [0u32; 26];
        let mut log = Vec::new();
        assert_eq!(model(&mut f, 559, false, 0x1111, 0x2222, &mut log), 0x1111);
        assert_eq!(
            &f[..16],
            &[
                1,
                559,
                0x00FF_FFFF,
                0,
                0x0066_1D98,
                0,
                0,
                0,
                0,
                1,
                0,
                0,
                0,
                0,
                0,
                0
            ]
        );
        assert_eq!(f[24], 0);
        assert_eq!(f[25], 0);
        assert_eq!(log, vec!["414710"]);
        assert_eq!(model(&mut f, 560, true, 0x1111, 0x2222, &mut log), 0x2222);
        assert_eq!(f[9], 2);
        assert_eq!(f[1], 559);
        assert_eq!(log.last(), Some(&"407aa0:0,4,0,v2,0,0"));
        // A dump-shaped mirror block starts at index 0 (uninitialised).
        let mut from_dump = R623HH_407BA0_MIRROR_DUMP;
        assert_eq!(from_dump[0], 0);
        let mut log = Vec::new();
        assert_eq!(model(&mut from_dump, 559, false, 9, 8, &mut log), 9);
        assert_eq!(from_dump[9], 1);
    }

    #[test]
    fn r623hh_429a00_frame_gate_square_clamp_and_call_args() {
        assert_pin(5);
        assert_eq!(R623HH_EAS[5], 0x0042_9A00);
        assert_eq!(R623HH_SIZES[5], 190);
        assert_eq!(R623HH_429A00_FRAME_DUMP, [0u32; 7]);
        assert_eq!(R623HH_429A00_MODE_DUMP, [0u32; 7]);
        assert_eq!(R623HH_429A00_ALT_DUMP, [0u32; 7]);
        assert_eq!(R623HH_429A00_LIMIT_BASE, 0x15F9);
        assert_eq!(R623HH_429A00_LIMIT_ALT, 0x2710);
        let v = R623HH_429A00_VEC_PAIRFINAL;
        let f: Vec<f32> = v.iter().map(|&b| f32::from_bits(b)).collect();
        assert!((f[0] + 79.749535).abs() < 1e-5);
        assert!((f[1] - 8.628835).abs() < 1e-5);
        assert!((f[2] - 64.198341).abs() < 1e-5);
        assert_eq!(&v[3..], &R623HH_429A00_VEC_TAIL);

        let model = |p_match: u32,
                     frame: u32,
                     mode: u32,
                     alt: u32,
                     n: i32,
                     a2: u32,
                     log: &mut Vec<&'static str>|
         -> (u32, u32) {
            if frame != p_match {
                return (p_match, 0);
            }
            if mode == 1 {
                log.push("43c380");
            }
            let sq0 = n.wrapping_mul(n);
            let limit = if alt == 0 {
                R623HH_429A00_LIMIT_BASE
            } else {
                R623HH_429A00_LIMIT_ALT
            };
            let sq = if limit < sq0 { limit } else { sq0 };
            log.push("5259b0");
            (a2, sq as u32)
        };
        let mut log = Vec::new();
        assert_eq!(model(123, 124, 0, 0, 100, 77, &mut log), (123, 0));
        assert!(log.is_empty());
        assert_eq!(model(123, 123, 0, 0, 100, 77, &mut log), (77, 5625));
        assert_eq!(log, vec!["5259b0"]);
        let mut log = Vec::new();
        assert_eq!(model(123, 123, 1, 1, 100, 77, &mut log), (77, 10000));
        assert_eq!(log, vec!["43c380", "5259b0"]);
        let mut log = Vec::new();
        assert_eq!(model(123, 123, 0, 0, 50, 77, &mut log), (77, 2500));
        assert_eq!(model(123, 123, 0, 1, 50, 77, &mut log), (77, 2500));
    }

    #[test]
    fn r623hh_511e70_packbits_decode_and_consumed_bytes() {
        assert_pin(6);
        assert_eq!(R623HH_EAS[6], 0x0051_1E70);
        assert_eq!(R623HH_SIZES[6], 190);
        assert_eq!(R623HH_511E70_CURSOR_DUMP, [0u32; 7]);
        assert_eq!(R623HH_511E70_OUT_NONZERO, [0usize; 7]);
        assert_eq!(&R623HH_511E70_STREAM_PREFIX[..4], &[0x20, 0x00, 0x20, 0x00]);

        fn decode(input: &[u8]) -> ([u8; 32], usize) {
            let mut out = [0u8; 32];
            let mut in_i = 0usize;
            let mut out_i = 0usize;
            while out_i < 32 {
                let c = input[in_i] as i8;
                in_i += 1;
                if c <= 0 {
                    let n = (-(c as i32)) as usize;
                    for _ in 0..n {
                        out[out_i] = input[in_i];
                        out_i += 1;
                        in_i += 1;
                    }
                } else {
                    let n = c as usize;
                    for _ in 0..n {
                        out[out_i] = input[in_i];
                        out_i += 1;
                    }
                    in_i += 1;
                }
            }
            (out, in_i)
        }
        let mut stream = [0u8; 64];
        for (i, b) in R623HH_511E70_STREAM_PREFIX.iter().enumerate() {
            stream[i] = *b;
        }
        let (out, used) = decode(&stream);
        assert_eq!(used, 2);
        assert!(out.iter().all(|&b| b == 0));
        // control -4 = four literal bytes, then control 28 repeats one byte.
        let mut s = vec![0xFCu8, 1, 2, 3, 4, 0x1C, 0xAA];
        s.resize(64, 0);
        let (out, used) = decode(&s);
        assert_eq!(used, 7);
        assert_eq!(&out[..4], &[1, 2, 3, 4]);
        assert!(out[4..].iter().all(|&b| b == 0xAA));
        // control 0 consumes one byte and copies nothing.
        let mut padded = [0u8; 64];
        padded[..3].copy_from_slice(&[0x00, 0x20, 0x55]);
        let (out, used) = decode(&padded);
        assert_eq!(used, 3);
        assert!(out.iter().all(|&b| b == 0x55));
    }

    #[test]
    fn r623hh_517240_media_init_struct_88_and_rollback() {
        assert_pin(7);
        assert_eq!(R623HH_EAS[7], 0x0051_7240);
        assert_eq!(R623HH_SIZES[7], 190);
        assert_eq!(R623HH_517240_FLAG_DUMP, [0u32; 7]);
        assert_eq!(R623HH_517240_NAME, "NFS 4");
        assert_eq!(R623HH_517240_BUF_NONZERO, [0usize; 7]);
        assert_eq!(R623HH_517240_OBJ_NONZERO, [0usize; 7]);
        assert_eq!(R623HH_517240_CB_NONZERO, [0usize; 7]);
        assert_eq!(R623HH_517240_STRUCT, [0, 0, 0, 0, 0x58, 0, 1]);

        let model =
            |flag: &mut u32, r4e4dc0: bool, r5465a0: bool, log: &mut Vec<&'static str>| -> u32 {
                if *flag != 0 {
                    return 1;
                }
                log.push("4faf20:nfs4");
                log.push("memset:28");
                log.push("4e4dc0");
                if !r4e4dc0 {
                    return 0;
                }
                log.push("4e4f10:-1");
                log.push("5465a0");
                if r5465a0 {
                    *flag = 1;
                    return 1;
                }
                log.push("4e4e70");
                0
            };
        let mut flag = 1u32;
        let mut log = Vec::new();
        assert_eq!(model(&mut flag, false, false, &mut log), 1);
        assert!(log.is_empty());
        let mut flag = 0u32;
        let mut log = Vec::new();
        assert_eq!(model(&mut flag, false, false, &mut log), 0);
        assert_eq!(flag, 0);
        assert_eq!(log, vec!["4faf20:nfs4", "memset:28", "4e4dc0"]);
        let mut flag = 0u32;
        let mut log = Vec::new();
        assert_eq!(model(&mut flag, true, false, &mut log), 0);
        assert_eq!(flag, 0);
        assert_eq!(log.last(), Some(&"4e4e70"));
        let mut flag = 0u32;
        let mut log = Vec::new();
        assert_eq!(model(&mut flag, true, true, &mut log), 1);
        assert_eq!(flag, 1);
        assert!(log.contains(&"4e4f10:-1"));
    }

    #[test]
    fn r623hh_54ad30_slot_lookup_and_peer_tag_updates() {
        assert_pin(8);
        assert_eq!(R623HH_EAS[8], 0x0054_AD30);
        assert_eq!(R623HH_SIZES[8], 190);
        assert_eq!(R623HH_54AD30_STRIDE, 100);
        assert_eq!(R623HH_54AD30_ENTRIES, 32);
        assert_eq!(R623HH_54AD30_PAIRFINAL_ACTIVE_COUNT, 10);
        assert_eq!(
            R623HH_54AD30_PAIRFINAL_ACTIVE_MASK.count_ones(),
            R623HH_54AD30_PAIRFINAL_ACTIVE_COUNT
        );
        assert_eq!(R623HH_54AD30_PAIRFINAL_IDS[0], 1184);
        assert_eq!(R623HH_54AD30_PAIRFINAL_IDS[31], 1055);
        assert_eq!(R623HH_54AD30_PAIRFINAL_ENTRY0_TAG, 0x0018_0000);
        assert_eq!(R623HH_54AD30_PAIRFINAL_ENTRY0_LEVEL, 7);
        assert_eq!(R623HH_54AD30_PAIRFINAL_PEER_NONZERO, 0);
        assert_eq!(R623HH_54AD30_PAIRFINAL_TABLE_SHA256.len(), 64);

        let lookup = |id: i32| -> Option<usize> {
            if id < 0 {
                return None;
            }
            let i = (id as u32 & 31) as usize;
            if (R623HH_54AD30_PAIRFINAL_ACTIVE_MASK >> i) & 1 != 0
                && R623HH_54AD30_PAIRFINAL_IDS[i] == id
            {
                Some(i)
            } else {
                None
            }
        };
        assert_eq!(lookup(1184), Some(0));
        assert_eq!(lookup(1091), Some(3));
        assert_eq!(lookup(1124), Some(4));
        assert_eq!(lookup(98), None); // inactive slot
        assert_eq!(lookup(1), None);
        assert_eq!(lookup(-1), None);

        #[derive(Clone, Copy)]
        struct Peer {
            id: i32,
            state: u8,
            tag: u32,
            clear: u32,
            level: i32,
            peer: u8,
        }
        let mut tbl = [Peer {
            id: 0,
            state: 0,
            tag: 0,
            clear: 0,
            level: 0,
            peer: 0,
        }; 32];
        for i in 0..32 {
            tbl[i].id = R623HH_54AD30_PAIRFINAL_IDS[i];
            tbl[i].state = u8::from((R623HH_54AD30_PAIRFINAL_ACTIVE_MASK >> i) & 1 != 0);
            tbl[i].level = i as i32;
        }
        let model = |tbl: &mut [Peer; 32],
                     idx: Option<usize>,
                     a2: u32,
                     calls: &mut Vec<(usize, i32)>|
         -> i32 {
            let idx = match idx {
                Some(i) => i,
                None => return -8,
            };
            let v5 = a2 << 16;
            if v5 == tbl[idx].tag {
                return (tbl[idx].tag ^ v5) as i32;
            }
            let v7 = tbl[idx].peer;
            if v7 != 0 {
                for i in 0..32 {
                    if tbl[i].peer == v7 && tbl[i].state == 1 && tbl[i].id >= 0 {
                        tbl[i].tag = v5;
                        tbl[i].clear = 0;
                        calls.push((i, tbl[i].level));
                    }
                }
            } else {
                tbl[idx].tag = v5;
                tbl[idx].clear = 0;
                calls.push((idx, tbl[idx].level));
            }
            0
        };
        let mut calls = Vec::new();
        assert_eq!(model(&mut tbl, None, 3, &mut calls), -8);
        tbl[0].tag = 0x0003_0000;
        assert_eq!(model(&mut tbl, Some(0), 3, &mut calls), 0);
        assert!(calls.is_empty());
        tbl[0].tag = 0;
        tbl[0].clear = 0x55;
        assert_eq!(model(&mut tbl, Some(0), 7, &mut calls), 0);
        assert_eq!(tbl[0].tag, 0x0007_0000);
        assert_eq!(tbl[0].clear, 0);
        assert_eq!(calls, vec![(0, 0)]);
        // peer != 0: update every active slot sharing the peer byte.
        tbl[1].peer = 9;
        tbl[4].peer = 9;
        tbl[4].state = 1;
        tbl[5].peer = 9;
        tbl[5].state = 0;
        calls.clear();
        assert_eq!(model(&mut tbl, Some(1), 2, &mut calls), 0);
        assert_eq!(calls, vec![(1, 1), (4, 4)]);
        assert_eq!(tbl[5].tag, 0);
    }

    #[test]
    fn r623hh_557d80_winsock_startup_and_callback_slot_registration() {
        assert_pin(9);
        assert_eq!(R623HH_EAS[9], 0x0055_7D80);
        assert_eq!(R623HH_SIZES[9], 190);
        assert!(R623HH_557D80_STATE_DUMP
            .iter()
            .all(|&p| p & 0xFFFF == 0x0FE0));
        assert_eq!(R623HH_557D80_READY_DUMP, [0u32; 7]);
        assert_eq!(R623HH_557D80_CB0_DUMP, [0x0055_7B10; 7]);
        assert_eq!(R623HH_557D80_CB1_DUMP, [0x0057_0120; 7]);
        assert_eq!(R623HH_557D80_SLOT0_DUMP, [0x005A_A2A4; 7]);
        assert_eq!(R623HH_557D80_COUNT_DUMP, [0u32; 7]);
        assert_eq!(R623HH_557D80_RET_DUMP, [0x121E_C2E0; 7]);
        assert_eq!(R623HH_557D80_ARR_NONZERO, [0usize; 7]);
        assert_eq!(R623HH_557D80_BLOCK_DWORDS[0], 0);
        assert_eq!(R623HH_557D80_BLOCK_DWORDS[2], 0x0057_15B0);
        assert_eq!(R623HH_557D80_WINSOCK_VERSION, 0x101);

        #[derive(Clone)]
        struct S {
            state: u32,
            ready: u32,
            slot0: u32,
            count: u32,
            arr1: [u32; 8],
            arr2: [u32; 8],
        }
        let model = |s: &mut S,
                     a1: u32,
                     wsa_ok: bool,
                     cb0_ok: bool,
                     log: &mut Vec<&'static str>|
         -> Option<u32> {
            if s.state == 0 {
                log.push("555490");
                s.state = 0x555490;
            }
            if s.ready == 0 && wsa_ok {
                log.push("wsaStartup:101");
                if cb0_ok {
                    s.ready = 1;
                    log.push("cb1");
                    let i = s.count as usize;
                    s.arr1[i] = 0x005C_57C4;
                    s.arr2[i] = 0x005C_7644;
                    s.count += 1;
                    if a1 != 0 {
                        s.slot0 = a1;
                        log.push("slot0=a1");
                    }
                }
                log.push("wsacleanup");
            }
            if s.ready != 0 {
                Some(0x005C_57C8)
            } else {
                None
            }
        };
        let mut s = S {
            state: 0x00B4_0FE0,
            ready: 0,
            slot0: 0x005A_A2A4,
            count: 0,
            arr1: [0; 8],
            arr2: [0; 8],
        };
        let mut log = Vec::new();
        assert_eq!(
            model(&mut s, 0xDEAD_BEEF, true, true, &mut log),
            Some(0x005C_57C8)
        );
        assert_eq!(s.ready, 1);
        assert_eq!(s.count, 1);
        assert_eq!(s.arr1[0], 0x005C_57C4);
        assert_eq!(s.arr2[0], 0x005C_7644);
        assert_eq!(s.slot0, 0xDEAD_BEEF);
        assert_eq!(log, vec!["wsaStartup:101", "cb1", "slot0=a1", "wsacleanup"]);
        let mut s = S {
            state: 0,
            ready: 0,
            slot0: 0x005A_A2A4,
            count: 0,
            arr1: [0; 8],
            arr2: [0; 8],
        };
        let mut log = Vec::new();
        assert_eq!(model(&mut s, 0, true, true, &mut log), Some(0x005C_57C8));
        assert_eq!(s.state, 0x555490);
        assert_eq!(s.slot0, 0x005A_A2A4);
        assert!(!log.contains(&"slot0=a1"));
        let mut s = S {
            state: 0x1F0FE0,
            ready: 0,
            slot0: 0,
            count: 0,
            arr1: [0; 8],
            arr2: [0; 8],
        };
        let mut log = Vec::new();
        assert_eq!(model(&mut s, 1, true, false, &mut log), None);
        assert_eq!(s.ready, 0);
        assert_eq!(log, vec!["wsaStartup:101", "wsacleanup"]);
        let mut log = Vec::new();
        assert_eq!(model(&mut s, 1, false, true, &mut log), None);
        assert!(log.is_empty());
    }

    #[test]
    fn r623hh_4413c0_class_dispatch_gate_and_31_fallback() {
        assert_pin(10);
        assert_eq!(R623HH_EAS[10], 0x0044_13C0);
        assert_eq!(R623HH_SIZES[10], 191);
        assert_eq!(R623HH_4413C0_FLAGS_DUMP, [0u32; 7]);
        assert_eq!(R623HH_4413C0_CTX_DUMP, [0u32; 7]);
        assert_eq!(R623HH_4413C0_JT[0], 0x0044_1443);
        assert_eq!(R623HH_4413C0_JT[1], 0x0044_142F);
        assert_eq!(R623HH_4413C0_JT[2], 0x0044_1456);
        assert_eq!(R623HH_4413C0_JT[4], 0x0044_1456);
        assert_eq!(R623HH_4413C0_JT[5], 0x0044_1439);
        assert_eq!(R623HH_4413C0_JT[6], 0x0044_1466);
        assert_eq!(R623HH_4413C0_660DF0[2], 0x0065_AD10);
        assert_eq!(R623HH_4413C0_660DF0[14], 0x0065_BFD0);
        assert_eq!(R623HH_4413C0_PAUSE_SLOT0, 0x0065_F1D0);
        assert_eq!(R623HH_4413C0_PAUSE_RESULT, 0x17);
        assert_eq!(R623HH_4413C0_PAUSE_V4_INDEX, 46);
        assert_eq!(R623HH_4413C0_PAUSE_V4, 0x0065_F1D0);

        let model = |slot: Option<u32>,
                     result: u32,
                     v4: u32,
                     flags: u32,
                     ctx: Option<u32>,
                     ctx_29c: u32,
                     a1: u32,
                     log: &mut Vec<&'static str>|
         -> u32 {
            if slot.is_none() {
                return 0;
            }
            if result == 0 {
                return 0;
            }
            if v4 == 0 {
                return 0;
            }
            if flags & 0x20 != 0 {
                match result {
                    25 => {
                        if ctx.is_some() && ctx_29c != 0 {
                            log.push("43ed10");
                        } else {
                            log.push("43ed80");
                        }
                    }
                    26 => log.push("43e5d0"),
                    27 | 28 | 29 => log.push("43ed80"),
                    30 => log.push("43f2c0"),
                    31 => log.push("43ed10"),
                    _ => {}
                }
            } else if result == 31 {
                log.push("43ed10");
            }
            a1
        };
        let mut log = Vec::new();
        assert_eq!(model(None, 23, 1, 0, None, 0, 0xAA, &mut log), 0);
        assert_eq!(model(Some(1), 0, 1, 0, None, 0, 0xAA, &mut log), 0);
        assert_eq!(model(Some(1), 23, 0, 0, None, 0, 0xAA, &mut log), 0);
        assert!(log.is_empty());
        assert_eq!(model(Some(1), 23, 1, 0, None, 0, 0xAA, &mut log), 0xAA);
        assert!(log.is_empty()); // pause: result 23, flags 0 -> no call
        assert_eq!(model(Some(1), 31, 1, 0, None, 0, 0xAA, &mut log), 0xAA);
        assert_eq!(log, vec!["43ed10"]);
        log.clear();
        assert_eq!(model(Some(1), 26, 1, 0x20, None, 0, 0xAA, &mut log), 0xAA);
        assert_eq!(log, vec!["43e5d0"]);
        log.clear();
        assert_eq!(model(Some(1), 27, 1, 0x20, None, 0, 0xAA, &mut log), 0xAA);
        assert_eq!(log, vec!["43ed80"]);
        log.clear();
        assert_eq!(model(Some(1), 30, 1, 0x20, None, 0, 0xAA, &mut log), 0xAA);
        assert_eq!(log, vec!["43f2c0"]);
        log.clear();
        assert_eq!(model(Some(1), 25, 1, 0x20, None, 0, 0xAA, &mut log), 0xAA);
        assert_eq!(log, vec!["43ed80"]);
        log.clear();
        assert_eq!(
            model(Some(1), 25, 1, 0x20, Some(0x681D_D4), 1, 0xAA, &mut log),
            0xAA
        );
        assert_eq!(log, vec!["43ed10"]);
        log.clear();
        assert_eq!(model(Some(1), 23, 1, 0x20, None, 0, 0xAA, &mut log), 0xAA);
        assert!(log.is_empty());
    }

    #[test]
    fn r623hh_471950_pnnn_probe_until_missing() {
        assert_pin(11);
        assert_eq!(R623HH_EAS[11], 0x0047_1950);
        assert_eq!(R623HH_SIZES[11], 191);
        assert_eq!(R623HH_471950_FMT, "P%03d");
        assert_eq!(R623HH_471950_EXIST, "exist.nam");
        assert_eq!(R623HH_471950_MODE, "wb");
        assert_eq!(R623HH_471950_SLASH, "\\");
        assert_eq!(format!("{}", format!("P{:03}", 0)), "P000");
        assert_eq!(format!("P{:03}", 12), "P012");

        let model = |dir: &str, exists: &dyn Fn(&str) -> bool| -> Vec<String> {
            let mut base = dir.to_string();
            if !base.ends_with('\\') {
                base.push('\\');
            }
            let mut tried = Vec::new();
            let mut n = 0u32;
            loop {
                let cand = format!("{}{}", base, format!("P{:03}", n));
                let probe = exists(&cand);
                tried.push(cand);
                if !probe {
                    break;
                }
                n += 1;
            }
            tried
        };
        let tried = model("save", &|p| p.ends_with("P000") || p.ends_with("P001"));
        assert_eq!(tried, vec!["save\\P000", "save\\P001", "save\\P002"]);
        let tried = model("save\\", &|_| false);
        assert_eq!(tried, vec!["save\\P000"]);
        let tried = model("", &|_| false);
        assert_eq!(tried, vec!["\\P000"]);
        // sub_4718A0 appends exist.nam and uses fopen(..., "wb") + DeleteFileA.
        let probe_path = |cand: &str| format!("{}\\{}", cand, R623HH_471950_EXIST);
        assert_eq!(probe_path("save\\P000"), "save\\P000\\exist.nam");
    }

    #[test]
    fn r623hh_4a7d50_switch_nine_directions_and_setter() {
        assert_pin(12);
        assert_eq!(R623HH_EAS[12], 0x004A_7D50);
        assert_eq!(R623HH_SIZES[12], 191);
        assert_eq!(R623HH_4A7D50_JT.len(), 9);
        assert_eq!(R623HH_4A7D50_JT[0], 0x004A_7D72);
        assert_eq!(R623HH_4A7D50_JT[8], 0x004A_7DE4);
        assert_eq!(R623HH_4A7D50_PAIRS[0], (0, 0));
        assert_eq!(R623HH_4A7D50_PAIRS[1], (0, 1));
        assert_eq!(R623HH_4A7D50_PAIRS[2], (-1, 1));
        assert_eq!(R623HH_4A7D50_PAIRS[3], (-1, 0));
        assert_eq!(R623HH_4A7D50_PAIRS[4], (-1, -1));
        assert_eq!(R623HH_4A7D50_PAIRS[5], (0, -1));
        assert_eq!(R623HH_4A7D50_PAIRS[6], (1, -1));
        assert_eq!(R623HH_4A7D50_PAIRS[7], (1, 0));
        assert_eq!(R623HH_4A7D50_PAIRS[8], (1, 1));
        assert_eq!(R623HH_4A7D50_SET_DUMP, [0u32; 7]);

        let model = |a1: i32| -> Option<(f32, f32, u32)> {
            if !(-1..=7).contains(&a1) {
                return None;
            }
            let (x, y) = R623HH_4A7D50_PAIRS[(a1 + 1) as usize];
            let xf = x as f32;
            let yf = y as f32;
            // sub_4B2700 stores x at 0x741A50, y at 0x741A54 and returns x bits.
            Some((xf, yf, xf.to_bits()))
        };
        for a1 in -1..=7 {
            let (x, y, bits) = model(a1).unwrap();
            assert_eq!(bits, x.to_bits());
            assert!(x == 0.0 || x == -1.0 || x == 1.0);
            assert!(y == 0.0 || y == -1.0 || y == 1.0);
        }
        assert_eq!(model(-2), None);
        assert_eq!(model(8), None);
        assert_eq!(0.0f32.to_bits(), 0);
        assert_eq!(1.0f32.to_bits(), 0x3F80_0000);
        assert_eq!((-1.0f32).to_bits(), 0xBF80_0000);
    }

    #[test]
    fn r623hh_4ee950_alpha_scaled_value_and_rgb_lookup_write() {
        assert_pin(13);
        assert_eq!(R623HH_EAS[13], 0x004E_E950);
        assert_eq!(R623HH_SIZES[13], 191);
        assert_eq!(R623HH_4EE950_ALPHA_MAX_BITS, 255.0f64.to_bits());
        assert_eq!(R623HH_4EE950_SIX_BITS, 6.0f64.to_bits());
        let dmax = f64::from_bits(R623HH_4EE950_ALPHA_MAX_BITS);
        assert!((dmax - 255.0).abs() < 1e-12);
        let dsix = f64::from_bits(R623HH_4EE950_SIX_BITS);
        assert!((dsix - 6.0).abs() < 1e-12);

        let model = |dst: &mut [u8; 4],
                     src: &[u8; 4],
                     a3: u32,
                     log: &mut Vec<([u8; 4], u32)>|
         -> Option<[u8; 3]> {
            if dst[3] == 0 {
                return None;
            }
            let mut scale = dst[2] as f32;
            if src[3] != 0xFF {
                scale = (dst[2] as f64 / (dmax - src[3] as f64)) as f32;
            }
            let mut v = ((src[2] as f64) * (scale as f64)).trunc() as i32;
            if v > R623HH_4EE950_VALUE_MAX {
                v = R623HH_4EE950_VALUE_MAX;
            }
            let input = [src[0], src[1], v as u8, src[3]];
            log.push((input, a3));
            // Stand-in for sub_4EE210: returns R,G,B for the lookup.
            let out = [input[2], input[1], input[0]];
            dst[2] = out[0];
            dst[1] = out[1];
            dst[0] = out[2];
            Some(out)
        };
        let mut log = Vec::new();
        let mut dst = [10u8, 20, 128, 0];
        assert_eq!(model(&mut dst, &[100, 150, 200, 0x80], 7, &mut log), None);
        assert_eq!(dst, [10, 20, 128, 0]);
        assert!(log.is_empty());
        let mut dst = [10u8, 20, 128, 255];
        let out = model(&mut dst, &[100, 150, 200, 0x80], 7, &mut log).unwrap();
        assert_eq!(log, vec![([100, 150, 201, 128], 7)]);
        assert_eq!(out, [201, 150, 100]);
        assert_eq!(dst, [100, 150, 201, 255]);
        log.clear();
        let mut dst = [10u8, 20, 128, 255];
        let out = model(&mut dst, &[100, 150, 200, 0xFF], 3, &mut log).unwrap();
        assert_eq!(log, vec![([100, 150, 255, 255], 3)]);
        assert_eq!(out[0], 255);
        // truncation: 1 * 3/(255-253) = 1.5 -> 1
        log.clear();
        let mut dst = [1u8, 2, 3, 255];
        let out = model(&mut dst, &[1, 2, 1, 253], 9, &mut log).unwrap();
        assert_eq!(log[0].0[2], 1);
        assert_eq!(out[0], 1);
        // 255 scale exactly: 200 * 1 = 200
        log.clear();
        let mut dst = [1u8, 2, 1, 255];
        let out = model(&mut dst, &[1, 2, 200, 254], 9, &mut log).unwrap();
        assert_eq!(log[0].0[2], 200);
        assert_eq!(out[0], 200);
    }
}
