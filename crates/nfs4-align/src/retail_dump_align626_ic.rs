//! Round 626 Batch IC -- dump-numeric alignment of 26 functions (108..114 B).
//!
//! Evidence comes only from the decompiled bodies and the seven sparse,
//! ranges-mapped dumps loaded through `tools/research/dump_align_kit.py`
//! (`kit.load()`, `kit.code_pin(ea, size)`; no raw VA indexing). All 26 code
//! pins are byte-identical in 7/7 dumps. Every target has `callers=0`, so the
//! small models below are exercised with synthetic inputs plus the dumped
//! globals/tables; external callees are opaque closures returning recorded
//! values.
//!
//! Groups:
//! * 8 B-bit arithmetic helpers: 5<->6 bit channel scale/expand (`577970`,
//!   `577A70`, `577B30`), nibble merge (`551BD0`), paired f32 accumulation
//!   (`56827E`), i16-copy + signed add (`4A6160`).
//! * 9 globals/table readers: `4A2860`, `514C20`, `515200`, `515D70`, `4B2690`,
//!   `4961C0`, `4A2140`, `4EAD30`, `470230`.
//! * 7 Win32 object/COM helpers: `575A50`, `576440` (serial table),
//!   `4643A0`, `466730` (car-select flags), `4961C0`, `574D10`, `44F370`.
//! * 5 list/dispatch helpers: `431950`, `464600`, `47C980`, `4B2690`,
//!   `53C490`.

#![allow(dead_code)]

pub const R626IC_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R626IC_NAMES: [&str; 26] = [
    "sub_575A50",
    "sub_4A2860",
    "sub_514C20",
    "sub_515200",
    "sub_515D70",
    "sub_574D10",
    "sub_577970",
    "sub_577A70",
    "sub_44F370",
    "sub_4643A0",
    "sub_551BD0",
    "sub_576440",
    "sub_4961C0",
    "sub_4B2690",
    "sub_53C490",
    "sub_56827E",
    "sub_577B30",
    "sub_431950",
    "sub_464600",
    "sub_47C980",
    "sub_4EAD30",
    "sub_464B30",
    "sub_4A2140",
    "sub_4A6160",
    "sub_466730",
    "sub_470230",
];

pub const R626IC_EAS: [u32; 26] = [
    0x0057_5A50,
    0x004A_2860,
    0x0051_4C20,
    0x0051_5200,
    0x0051_5D70,
    0x0057_4D10,
    0x0057_7970,
    0x0057_7A70,
    0x0044_F370,
    0x0046_43A0,
    0x0055_1BD0,
    0x0057_6440,
    0x0049_61C0,
    0x004B_2690,
    0x0053_C490,
    0x0056_827E,
    0x0057_7B30,
    0x0043_1950,
    0x0046_4600,
    0x0047_C980,
    0x004E_AD30,
    0x0046_4B30,
    0x004A_2140,
    0x004A_6160,
    0x0046_6730,
    0x0047_0230,
];

pub const R626IC_SIZES: [u16; 26] = [
    108, 109, 109, 109, 109, 109, 109, 109, 110, 110, 110, 110, 111, 111, 111, 111, 111, 112, 112,
    112, 112, 113, 113, 113, 114, 114,
];

pub const R626IC_CODE_SHA256: [&str; 26] = [
    "8bbf30ac6e52812e57b6e20aa420b23874a0cef6935a3d17e659ae58cfb20b41",
    "49d5d23e1417542ccf48403111d5be3b8a1b69c4de684a162ac6bb57db5e4219",
    "c0cd6d3b14daf7b12ff58602b6bca3b18f480904466207481281989704eba7fb",
    "4b139ad87270b6fa32f8e6fae1788cf843d53a7c97a0eacc86d9199dc6236698",
    "6a525a95dfcc8f47e2974706975b2d7b67e4338635e8ca95589863674cde37fa",
    "0a8f240088f79aa356c2b86961a5592aea02a8dd0244b1ff73112ced321cfb20",
    "31063304b8dab33ae094d1d5831a4e1ba8419320f3d5370f7a0f89255b4eeed4",
    "0f16b29f8e69365b00ef2caf36f9bc75ea5cc84fec2d658e1ec770d73c170d6e",
    "2fbf303b1f5cfaf57516db0b1293d38ea1564615b7ac4223e51e5e12a160bcb1",
    "c458d766826e697e80be35523c70d1466255c59d3f6fbe665e6d3b838e709fd1",
    "a633a974030d14f4557dd1186bdcf9bab208131688f5b29fa0ed556a8b61f767",
    "f1592401f409b0372c706662dce5f7c5201ccb86cfb8a0f215bbefff8594552b",
    "805ee9fb7bf7460b239558fa8b804d7bc9371c7e222fb3300fae96002e76995d",
    "5f69891c00cbd98b2ebaf50212bc193605538be319fd763b8b71bd31a0b723d7",
    "75d5aa95a238f48ce11ccb471be9059f5036cac738b726e4a4db8edf3e22169a",
    "3a4de8906a51ec3d75191ee8072ee33a3b1f2c1e15eef9dd1cdaae9128e24a5c",
    "176984f4f4f75cc492bd3e6d838e8be029e223f9ff8279b78cdc30eda5e94430",
    "165d4611ffbcf7c09b77d790092f298cd67d2b5c17eeafcd99fc260fbe9f9190",
    "f2e8e8b707b4e8ab1e67e6f7a29cb69cf866c71929083b3b33b9dbafdb513181",
    "90d3ce86f92b2a084f11ac40a72c1096f77ff6fe21b0241ece6fbad322aa3496",
    "44831ad02fe4e7555e49a8e36cecdf39250164f6b0d9c96c2e13f692e92ce23b",
    "9a7a8c0ca7fe3f0588feec4efa41f252f2b326709e0b241c29e510945f7d68b0",
    "f858bdeb399985a8482e2a0b9ef721aaa499195c4b99f4b58f25a6f73fbb527a",
    "5008cd48a3485d2fcd91cd5a4c608fd0d392dc589cb332e7ae64cf128cd1aa69",
    "4261624b3cec8a24823f22b84925a8dd35e64af814fa1c8900961a2ebf901c19",
    "47638c9ad2fc3aa412165e79c6ae9680fa6d7559e673fbc558c1709a103e31db",
];

pub const R626IC_CODE_FNV64: [u64; 26] = [
    0xBD6F_021E_FCE0_A422,
    0x24CD_343E_6764_A939,
    0xBAB4_8538_88E6_89FA,
    0x2197_92EC_855A_F489,
    0x5604_2CB0_C19F_98CC,
    0x0687_9FF4_5556_511C,
    0x67AD_B624_7D71_07CB,
    0x5765_C5F5_5A0A_C06D,
    0xF706_6DA9_5C22_FD0C,
    0xE270_E714_1F9D_CD4F,
    0xB4F6_B1B3_E763_8A27,
    0xB8CD_3B5D_51B5_B8BF,
    0x5489_8C2F_AF95_FDFE,
    0x084B_F86E_CF73_F2DA,
    0x5C31_824E_E8DF_6355,
    0x694A_4624_BD08_54E9,
    0x4474_6C7C_6564_3A1A,
    0xD8C0_CAD7_37DC_0FF4,
    0xF246_CB39_F3C5_2383,
    0x899B_7D37_AD8A_6F59,
    0x6CF9_52A2_659B_8EB0,
    0x3964_3B9B_F04E_9A13,
    0xF878_5C4E_1645_07CA,
    0xAFFA_80A2_D1FC_B9E2,
    0xD596_8968_D2A7_75E3,
    0x7C58_32C7_BFF6_7A9C,
];

/// All 26 bodies are identical in 7/7 dumps (`kit.code_pin(...).same`).
pub const R626IC_CODE_SAME: [bool; 26] = [true; 26];

// ---------------------------------------------------------------------------
// sub_575A50 / sub_576440 -- Win32 serial port table behind a critical section
// ---------------------------------------------------------------------------
pub const R626IC_SERIAL_CRIT_GLOBAL: u32 = 0x005C_79B0;
pub const R626IC_SERIAL_TABLE: u32 = 0x00A1_1EB0;
pub const R626IC_SERIAL_SLOTS: usize = 16;
pub const R626IC_SERIAL_VALID_CALL: u32 = 0x0057_59B0;
pub const R626IC_SERIAL_INIT_CALL: u32 = 0x0055_5490;
pub const R626IC_SERIAL_READ_CALL: u32 = 0x0057_6330;
pub const R626IC_SERIAL_ESCAPE_CMD: u32 = 6;
pub const R626IC_SERIAL_CRIT_DUMP: [u32; 7] = [0; 7];
pub const R626IC_SERIAL_TABLE_DUMP: [[u32; R626IC_SERIAL_SLOTS]; 7] = [[0; R626IC_SERIAL_SLOTS]; 7];
pub const R626IC_576440_LIMIT_OFFSET: u32 = 0x10;

// ---------------------------------------------------------------------------
// sub_4A2860 -- "compare2" latch + two monotonic copies
// ---------------------------------------------------------------------------
pub const R626IC_4A2860_FLAG_ADDR: u32 = 0x0072_B818;
pub const R626IC_4A2860_SET_PTR_ADDR: u32 = 0x0072_928C;
pub const R626IC_4A2860_COMPARE2_ADDR: u32 = 0x0059_7CA4;
pub const R626IC_4A2860_COMPARE2: &[u8] = b"compare2\0";
pub const R626IC_4A2860_LATCH_ADDRS: [u32; 4] =
    [0x0072_B848, 0x0072_B850, 0x0072_B84C, 0x0072_B854];
/// [flag, 0x72928C, 0x72B848, 0x72B850, 0x72B84C, 0x72B854] in all 7 dumps.
pub const R626IC_4A2860_DUMP: [[u32; 6]; 7] = [[0; 6]; 7];
pub const R626IC_4A2860_ACTIVE_RET: i32 = 9;

// ---------------------------------------------------------------------------
// sub_514C20 / sub_515200 / sub_515D70 -- guard on two i16 fields then copy
// ---------------------------------------------------------------------------
pub const R626IC_GUARD_PTR_GLOBALS: [u32; 3] = [0x0085_26AC, 0x0085_26C0, 0x0085_275C];
pub const R626IC_GUARD_DESTS: [u32; 3] = [0x0085_2928, 0x0085_2EE8, 0x0085_3228];
pub const R626IC_GUARD_LENS: [u32; 3] = [0x54C, 0x340, 0x340];
/// First field dword at +0x94, its signed high word (+0x96) is operand A.
pub const R626IC_GUARD_FIELD_A: u32 = 0x94;
/// Second field dword at +0x96, its signed high word (+0x98) is operand B.
pub const R626IC_GUARD_FIELD_B: u32 = 0x96;
/// The three pointer globals are 0 in all 7 dumps; every destination span is all zero.
pub const R626IC_GUARD_PTR_DUMP: [u32; 7] = [0; 7];
pub const R626IC_GUARD_DEST_ZERO_DUMP: bool = true;

// ---------------------------------------------------------------------------
// sub_574D10 -- "ATD" + a2, then sub_5751A0 with flags=1
// ---------------------------------------------------------------------------
pub const R626IC_574D10_ATD_ADDR: u32 = 0x005A_AEC4;
pub const R626IC_574D10_ATD_DWORD: u32 = 0x0044_5441;
pub const R626IC_574D10_ATD: &[u8] = b"ATD";
pub const R626IC_574D10_PREP_CALL: u32 = 0x0057_4CD0;
pub const R626IC_574D10_OPEN_CALL: u32 = 0x0057_51A0;
pub const R626IC_574D10_FLAGS: u32 = 1;
pub const R626IC_574D10_STACK_BYTES: u32 = 0x50;

// ---------------------------------------------------------------------------
// sub_577970 / sub_577A70 / sub_577B30 -- 5<->6 bit channel arithmetic
// ---------------------------------------------------------------------------
pub const R626IC_577970_MUL: u32 = 255;
pub const R626IC_577970_ADD: u32 = 32;
pub const R626IC_577970_DEN: u32 = 63;
pub const R626IC_577A70_MUL: u32 = 63;
pub const R626IC_577A70_ADD: u32 = 128;
pub const R626IC_577A70_DEN: u32 = 255;
pub const R626IC_577B30_SRC_STRIDE: u32 = 4;

// ---------------------------------------------------------------------------
// sub_44F370 -- "System" + bounded name => struct for sub_4E4FC0
// ---------------------------------------------------------------------------
pub const R626IC_44F370_SYSTEM_ADDR: u32 = 0x0059_33DD;
pub const R626IC_44F370_SYSTEM: &[u8] = b"System\0";
pub const R626IC_44F370_TAG: u32 = 4;
pub const R626IC_44F370_NAME_LIMIT: u32 = 0x77; // strncpy_ length, NUL forced at [0x77]
pub const R626IC_44F370_CALLEE: u32 = 0x0067_6158;
pub const R626IC_44F370_FLAG_ADDR: u32 = 0x0082_64DA;
pub const R626IC_44F370_FLAG_DUMP: [u16; 7] = [0; 7];

// ---------------------------------------------------------------------------
// sub_4643A0 / sub_466730 -- car-select flag bytes + callback install
// ---------------------------------------------------------------------------
pub const R626IC_SELECT_SWAP_GLOBAL: u32 = 0x0082_87C0;
pub const R626IC_SELECT_SWAP_DUMP: [u32; 7] = [8; 7]; // &1 == 0 in all 7 dumps
pub const R626IC_SELECT_NAME_ADDR: u32 = 0x0059_3D81;
pub const R626IC_SELECT_NAME: &[u8] = b"CAR_SELECT_OBJ3DP1\0";
pub const R626IC_SELECT_CALLBACK_OFFSET: u32 = 0x10C;
pub const R626IC_4643A0_FIRST_PTR: u32 = 0x005B_24C8;
pub const R626IC_4643A0_SECOND_PTR: u32 = 0x005B_24E4;
pub const R626IC_4643A0_FIRST_OBJ_DUMP: [u32; 7] = [0x0069_9524; 7];
pub const R626IC_4643A0_SECOND_OBJ_DUMP: [u32; 7] = [0x0069_963C; 7];
pub const R626IC_4643A0_CALLBACK: u32 = 0x0046_4180;
pub const R626IC_466730_FIRST_PTR: u32 = 0x005B_29AC;
pub const R626IC_466730_SECOND_PTR: u32 = 0x005B_29C8;
pub const R626IC_466730_FIRST_OBJ_DUMP: [u32; 7] = [0x006B_C40C; 7];
pub const R626IC_466730_SECOND_OBJ_DUMP: [u32; 7] = [0x006B_C524; 7];
pub const R626IC_466730_CALLBACK: u32 = 0x0046_63D0;
pub const R626IC_SELECT_FLAG_DUMP_A: [u8; 7] = [0x08; 7];
pub const R626IC_SELECT_FLAG_DUMP_B: [u8; 7] = [0x88; 7];

// ---------------------------------------------------------------------------
// sub_551BD0 -- merge non-zero nibbles of a2 nibble stream into a3
// ---------------------------------------------------------------------------
pub const R626IC_551BD0_LOW_MASK: u8 = 0xF0;
pub const R626IC_551BD0_HIGH_MASK: u8 = 0x0F;

// ---------------------------------------------------------------------------
// sub_4961C0 -- saved value + mode threshold
// ---------------------------------------------------------------------------
pub const R626IC_4961C0_MODE_ADDR: u32 = 0x007C_4BEC;
pub const R626IC_4961C0_MODE_DUMP: [u32; 7] = [0; 7];
pub const R626IC_4961C0_GATE_ADDR: u32 = 0x0072_9D34;
pub const R626IC_4961C0_GATE_DUMP: [u32; 7] = [0; 7];
pub const R626IC_4961C0_WIDTH_FULL: u32 = 0x98;
pub const R626IC_4961C0_WIDTH_HALF: u32 = 0x4C;
pub const R626IC_4961C0_TARGET: u32 = 0x0068_C344;

// ---------------------------------------------------------------------------
// sub_4B2690 -- 1234.0 / 1234 globals; returns a1 unchanged
// ---------------------------------------------------------------------------
pub const R626IC_4B2690_SRC_GLOBAL: u32 = 0x0072_B82C;
pub const R626IC_4B2690_COPY_GLOBAL: u32 = 0x0074_1A00;
pub const R626IC_4B2690_F32_ADDR: u32 = 0x005B_9304;
pub const R626IC_4B2690_U32_ADDR: u32 = 0x005B_9308;
pub const R626IC_4B2690_ZERO_ADDR: u32 = 0x005B_930C;
pub const R626IC_4B2690_F32B_ADDR: u32 = 0x0074_1A50;
pub const R626IC_4B2690_ZEROB_ADDR: u32 = 0x0074_1A54;
pub const R626IC_4B2690_DUMP_SRC: [u32; 7] = [0; 7];
pub const R626IC_4B2690_DUMP_F32: [u32; 7] = [0x449A_4000; 7]; // 1234.0f32
pub const R626IC_4B2690_DUMP_U32: [u32; 7] = [0x4D2; 7]; // 1234
pub const R626IC_4B2690_DUMP_ZERO: [u32; 7] = [0x4D2; 7]; // pre-call observation
pub const R626IC_4B2690_DUMP_F32B: [u32; 7] = [0; 7];
pub const R626IC_4B2690_DUMP_ZEROB: [u32; 7] = [0; 7];
pub const R626IC_4B2690_EDX_F32: u32 = 0x3F80_0000; // edx=1.0 before 4B19A0

// ---------------------------------------------------------------------------
// sub_53C490 -- null-first-arg guard; 0x8AF1B0 state head/tail dumps
// ---------------------------------------------------------------------------
pub const R626IC_53C490_STATE_ADDR: u32 = 0x008A_F1B0;
pub const R626IC_53C490_STATE_HEAD_DUMP: [u32; 7] = [
    0x091F_B148,
    0x0686_B148,
    0x0691_B148,
    0x0688_B148,
    0x0686_B148,
    0x0686_B148,
    0x067E_B148,
];
pub const R626IC_53C490_STATE_TAIL_DUMP: [u32; 7] = [2; 7];
pub const R626IC_53C490_BUF_LEN: u32 = 0x78;
pub const R626IC_53C490_EBX: u32 = 0x34;
pub const R626IC_53C490_NEGATIVE: i32 = -18;

// ---------------------------------------------------------------------------
// sub_431950 / sub_464600 / sub_47C980 / sub_464B30 / sub_4A2140
// ---------------------------------------------------------------------------
pub const R626IC_LIST_NEXT_OFFSET: u32 = 0x28;
pub const R626IC_LIST_PREV_OFFSET: u32 = 0x2C;
pub const R626IC_464600_MODE_ERR: u32 = 1;
pub const R626IC_464600_MODE_SELECT: u32 = 3;
pub const R626IC_464600_RET_SELECTED: i32 = 2;
pub const R626IC_464600_FIRST_ARG: u32 = 0;
pub const R626IC_464600_SECOND_ARG: u32 = 0;
pub const R626IC_SELECT_MODE_GLOBAL: u32 = 0x007C_4B80;
pub const R626IC_SELECT_MODE_DUMP: [u32; 7] = [1; 7];
pub const R626IC_SELECT_OTHER_GLOBAL: u32 = 0x0068_BFD4;
pub const R626IC_SELECT_OTHER_DUMP: [u32; 7] = [0; 7];
pub const R626IC_4819F0_GLOBAL: u32 = 0x005B_7614;
pub const R626IC_4819F0_DUMP: [i32; 7] = [0; 7];
pub const R626IC_47C980_STATE_ADDR: u32 = 0x007C_4B30;
pub const R626IC_47C980_STATE_STR: &[u8] = b"River\0";
pub const R626IC_47C980_STATE_DWORD: u32 = 0x6576_6952; // "Rive"
pub const R626IC_47C980_POLL_CALL: u32 = 0x004F_1E40;
pub const R626IC_47C980_LOW_CALL: u32 = 0x0047_C4F0;
pub const R626IC_47C980_EQ_CALL: u32 = 0x0047_C6B0;

/// 8 slots at stride 2/60 bytes; all three tables read zero in 7/7 dumps => count 0.
pub const R626IC_4EAD30_STAMPS_DUMP: [[i32; 8]; 7] = [[0; 8]; 7];
pub const R626IC_4EAD30_IDS_DUMP: [[u32; 8]; 7] = [[0; 8]; 7];
pub const R626IC_4EAD30_FLAGS_DUMP: [[u8; 8]; 7] = [[0; 8]; 7];
pub const R626IC_4EAD30_SLOTS: usize = 8;
pub const R626IC_4EAD30_ID_STRIDE: u32 = 60;
pub const R626IC_4EAD30_FLAG_STRIDE: u32 = 60;

pub const R626IC_464B30_INDEX: u32 = 0xF7;
pub const R626IC_464B30_TABLE: u32 = 0x007C_4B80;
pub const R626IC_464B30_RESULT_GLOBAL: u32 = 0x0068_230C;
pub const R626IC_464B30_MORE_GLOBAL: u32 = 0x0068_2310;
pub const R626IC_464B30_LOOKUP_CALL: u32 = 0x0053_0080;
pub const R626IC_464B30_POST_CALL: u32 = 0x0045_0FC0;
pub const R626IC_464B30_EMPTY_CALL: u32 = 0x0048_1E40;
pub const R626IC_464B30_RESULT_DUMP: [u32; 7] = [0; 7];
pub const R626IC_464B30_MORE_DUMP: [u32; 7] = [0; 7];
pub const R626IC_464B30_RET_MORE: i32 = 5;

pub const R626IC_4A2140_COUNTER: u32 = 0x005B_874C;
pub const R626IC_4A2140_COUNTER_DUMP: [u32; 7] = [1; 7];
pub const R626IC_4A2140_START: i32 = 20;
pub const R626IC_4A2140_RET: i32 = 9;

// ---------------------------------------------------------------------------
// sub_4A6160 -- word copies + signed offset from sub_535480(0x741424)
// ---------------------------------------------------------------------------
pub const R626IC_4A6160_ARG: u32 = 0x0074_1424;
pub const R626IC_4A6160_ARG_DUMP: [u32; 7] = [0x10; 7]; // 16
pub const R626IC_4A6160_SOURCE_WORD: [u32; 4] = [0x06, 0x07, 0x30, 0x31];
pub const R626IC_4A6160_DEST_WORD: [u32; 4] = [0x14, 0x13, 0x16, 0x15];
// word index = byte offset / 2: 0x0c,0x0e,0x60,0x62 -> 0x28,0x26,0x2a,0x2c.

// ---------------------------------------------------------------------------
// sub_470230 -- 0x4C-byte copy + two conditional scalar pairs
// ---------------------------------------------------------------------------
pub const R626IC_470230_DST: u32 = 0x007C_3CD0;
pub const R626IC_470230_SRC: u32 = 0x0068_9E18;
pub const R626IC_470230_COPY_BYTES: u32 = 0x4C; // 19 dwords
pub const R626IC_470230_FLAG_ADDR: u32 = 0x0072_9284;
pub const R626IC_470230_FLAG_DUMP: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
pub const R626IC_470230_GATE_BYTE: u32 = 0x005A_EBF2;
pub const R626IC_470230_GATE_DUMP: [u8; 7] = [1; 7];
pub const R626IC_470230_A_ADDR: u32 = 0x005A_EBFC;
pub const R626IC_470230_B_ADDR: u32 = 0x005A_EC00;
pub const R626IC_470230_A_DUMP: [u32; 7] = [0x64, 0x64, 0x64, 0x64, 0x64, 0x61, 0x61];
pub const R626IC_470230_B_DUMP: [u32; 7] = [0x64, 0x64, 0x64, 0x64, 0x64, 0x7F, 0x61];
pub const R626IC_470230_C_ADDR: u32 = 0x007C_3D00;
pub const R626IC_470230_D_ADDR: u32 = 0x007C_3D04;
pub const R626IC_470230_C_DUMP: [u32; 7] = [0x64, 0x64, 0x64, 0x64, 0x64, 0x61, 0x61];
pub const R626IC_470230_D_DUMP: [u32; 7] = [0x64, 0x64, 0x64, 0x64, 0x64, 0x61, 0x61];
pub const R626IC_470230_SRC_A_ADDR: u32 = 0x0068_9E68;
pub const R626IC_470230_SRC_B_ADDR: u32 = 0x0068_9E64;
pub const R626IC_470230_RET: i32 = 3;

// ===========================================================================
// Table-driven tests (each model is the decompiled control flow, with
// external callees represented as opaque closures).
// ===========================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r626ic_code_pins_26_bodies_are_seven_of_seven_identical() {
        assert_eq!(R626IC_NAMES.len(), 26);
        assert_eq!(R626IC_EAS.len(), 26);
        assert_eq!(R626IC_SIZES.len(), 26);
        assert_eq!(R626IC_CODE_SHA256.len(), 26);
        assert_eq!(R626IC_CODE_FNV64.len(), 26);
        assert!(R626IC_CODE_SAME.iter().all(|&b| b));
        assert_eq!(R626IC_SIZES.iter().sum::<u16>(), 2881);
        for (name, ea) in R626IC_NAMES.iter().zip(R626IC_EAS.iter()) {
            assert!(name.starts_with("sub_"));
            assert_eq!(name[4..], format!("{:X}", ea));
        }
        assert_eq!(R626IC_DUMPS.len(), 7);
    }

    #[test]
    fn r626ic_575a50_serial_escape_after_critical_section() {
        #[derive(Clone)]
        struct St {
            crit: u32,
            slots: [Option<(u32, u32)>; R626IC_SERIAL_SLOTS], // (table entry, handle at +4)
            log: Vec<&'static str>,
        }
        fn model(st: &mut St, a1: u32) -> bool {
            st.log.push("SetLastError(0)");
            if st.crit == 0 {
                st.log.push("sub_555490");
                st.crit = 0x1234_0000;
            }
            st.log.push("EnterCriticalSection");
            let valid = (a1 as usize) < R626IC_SERIAL_SLOTS && st.slots[a1 as usize].is_some();
            if valid {
                st.log.push("EscapeCommFunction");
            }
            st.log.push("LeaveCriticalSection");
            valid
        }
        // Dumped state: crit global == 0 x7, all 16 table slots == 0 x7.
        assert!(R626IC_SERIAL_CRIT_DUMP.iter().all(|&v| v == 0));
        assert!(R626IC_SERIAL_TABLE_DUMP
            .iter()
            .all(|row| row.iter().all(|&v| v == 0)));
        let mut st = St {
            crit: 0,
            slots: [None; R626IC_SERIAL_SLOTS],
            log: vec![],
        };
        assert!(!model(&mut st, 0));
        assert_eq!(st.crit, 0x1234_0000);
        assert!(!st.log.contains(&"EscapeCommFunction"));
        assert_eq!(
            st.log,
            vec![
                "SetLastError(0)",
                "sub_555490",
                "EnterCriticalSection",
                "LeaveCriticalSection"
            ]
        );
        // Synthetic live slot: 5759B0 true -> EscapeCommFunction(handle, 6).
        st.slots[3] = Some((0x0066_0000, 0x55AA));
        assert!(model(&mut st, 3));
        assert!(st.log.contains(&"EscapeCommFunction"));
        assert_eq!(R626IC_SERIAL_ESCAPE_CMD, 6);
        // Index 16 is out of bounds (5759B0 compares < 0x10).
        assert!(!model(&mut st, 16));
    }

    #[test]
    fn r626ic_4a2860_compare2_latch_and_global_copies() {
        fn model(flag: u32, set_ptr: &mut u32, latch: &mut [u32; 4]) -> i32 {
            let mut ret = 0;
            if flag != 0 {
                *set_ptr = R626IC_4A2860_COMPARE2_ADDR;
                ret = R626IC_4A2860_ACTIVE_RET;
            }
            if latch[0] != latch[1] {
                latch[1] = latch[0];
            }
            if latch[2] != latch[3] {
                latch[3] = latch[2];
            }
            ret
        }
        // Dumped: 0x72B818=0, 0x72928C=0, 0x72B848=0x72B850=0x72B84C=0x72B854=0 x7.
        assert!(R626IC_4A2860_DUMP.iter().all(|r| r.iter().all(|&v| v == 0)));
        assert_eq!(&R626IC_4A2860_COMPARE2[..8], &b"compare2"[..]);
        let mut set_ptr = 0u32;
        let mut latch = [0u32; 4];
        assert_eq!(model(0, &mut set_ptr, &mut latch), 0);
        assert_eq!(set_ptr, 0);
        assert_eq!(latch, [0; 4]);
        assert_eq!(model(1, &mut set_ptr, &mut latch), 9);
        assert_eq!(set_ptr, 0x0059_7CA4);
        // Copy direction: source (even) overwrites latched (odd).
        let mut latch2 = [5u32, 0, 7, 0];
        assert_eq!(model(0, &mut set_ptr, &mut latch2), 0);
        assert_eq!(latch2, [5, 5, 7, 7]);
        // Equal values need no write (observable as unchanged).
        let mut latch3 = [9u32, 9, 2, 2];
        assert_eq!(model(0, &mut set_ptr, &mut latch3), 0);
        assert_eq!(latch3, [9, 9, 2, 2]);
    }

    #[test]
    fn r626ic_514c20_515200_515d70_guard_then_copy() {
        fn guard_copy(a2: i32, first: i16, second: i16, src: &[u8], dst: &mut [u8]) -> i32 {
            if i32::from(second) != a2 - i32::from(first) {
                return 1;
            }
            dst.copy_from_slice(src);
            0
        }
        // Dumped pointer globals are 0 x7; all three destination spans are 0.
        assert!(R626IC_GUARD_PTR_DUMP.iter().all(|&v| v == 0));
        assert!(R626IC_GUARD_DEST_ZERO_DUMP);
        assert_eq!(R626IC_GUARD_LENS, [0x54C, 0x340, 0x340]);
        for i in 0..3 {
            let len = R626IC_GUARD_LENS[i] as usize;
            let src: Vec<u8> = (0..len).map(|j| (j % 251) as u8).collect();
            let mut dst = vec![0u8; len];
            // first=7, a2=10, second=3 -> 3 == 10-7: copy.
            assert_eq!(guard_copy(10, 7, 3, &src, &mut dst), 0);
            assert_eq!(dst, src);
            // mismatch keeps the destination untouched.
            let mut dst2 = vec![0xEEu8; len];
            assert_eq!(guard_copy(10, 7, 4, &src, &mut dst2), 1);
            assert!(dst2.iter().all(|&b| b == 0xEE));
            // negative signed fields use arithmetic shift (sar 16).
            let mut dst3 = vec![0u8; len];
            let a2 = 10i32;
            let first = 12i16;
            let second = -2i16; // -2 == 10 - 12
            assert_eq!(guard_copy(a2, first, second, &src, &mut dst3), 0);
            assert_eq!(dst3, src);
        }
    }

    #[test]
    fn r626ic_574d10_copies_atd_and_concatenates_suffix() {
        fn model<F: FnMut(u32, &str, u32) -> i32>(a1: u32, a2: &str, mut sink: F) -> i32 {
            let mut buf = String::from("ATD");
            buf.push_str(a2);
            sink(a1, &buf, R626IC_574D10_FLAGS)
        }
        // Dump: dword at 0x5AAEC4 = 0x00445441 = "ATD\0" in 7/7.
        assert_eq!(R626IC_574D10_ATD_DWORD.to_le_bytes(), *b"ATD ");
        let mut got = String::new();
        let r = model(7, ".DRV", |a1, s, flags| {
            assert_eq!(a1, 7);
            assert_eq!(flags, 1);
            got = s.to_string();
            42
        });
        assert_eq!(r, 42);
        assert_eq!(got, "ATD.DRV");
        let mut got2 = String::new();
        model(1, "", |_, s, _| {
            got2 = s.to_string();
            0
        });
        assert_eq!(got2, "ATD");
        // Buffer is 0x50 bytes on the stack; combined text must fit the 49-byte limit
        // checked by sub_5751A0 (strlen > 0x31 -> false). 0x50 > 0x31.
        assert!(R626IC_574D10_STACK_BYTES > 0x31);
        assert_eq!(R626IC_574D10_OPEN_CALL, 0x0057_51A0);
    }

    #[test]
    fn r626ic_577970_expands_5bit_channels_to_8bit() {
        fn expand(src: &[u8], count: usize) -> (Vec<u8>, Option<u8>) {
            let mut out = vec![0u8; count * 3];
            let mut last = None;
            for i in 0..count {
                for c in 0..3 {
                    let v = u32::from(src[i * 3 + c]);
                    let y = ((R626IC_577970_MUL * v + R626IC_577970_ADD) / R626IC_577970_DEN) as u8;
                    out[i * 3 + c] = y;
                    last = Some(y);
                }
            }
            (out, last)
        }
        assert_eq!(R626IC_577970_MUL, 255);
        assert_eq!(R626IC_577970_ADD, 32);
        assert_eq!(R626IC_577970_DEN, 63);
        let table: Vec<u8> = (0..=63u32).map(|v| ((255 * v + 32) / 63) as u8).collect();
        assert_eq!(table[0], 0);
        assert_eq!(table[63], 255);
        assert_eq!(table[31], 125);
        assert!(table.windows(2).all(|w| w[0] < w[1]));
        let (out, last) = expand(&[0, 31, 63, 1, 62, 32], 2);
        assert_eq!(out, vec![0, 125, 255, 4, 251, 130]);
        assert_eq!(last, Some(130));
        // a1 <= 0: nothing written, returns the incoming pointer (None here).
        assert_eq!(expand(&[], 0), (vec![], None));
    }

    #[test]
    fn r626ic_577a70_compresses_8bit_channels_to_6bit() {
        fn compress(src: &[u8], count: usize) -> (Vec<u8>, Option<u8>) {
            let mut out = vec![0u8; count * 3];
            let mut last = None;
            for i in 0..count {
                for c in 0..3 {
                    let v = u32::from(src[i * 3 + c]);
                    let y = ((R626IC_577A70_MUL * v + R626IC_577A70_ADD) / R626IC_577A70_DEN) as u8;
                    out[i * 3 + c] = y;
                    last = Some(y);
                }
            }
            (out, last)
        }
        assert_eq!(R626IC_577A70_MUL, 63);
        assert_eq!(R626IC_577A70_ADD, 128);
        assert_eq!(R626IC_577A70_DEN, 255);
        let table: Vec<u8> = (0..=255u32).map(|v| ((63 * v + 128) / 255) as u8).collect();
        assert_eq!(table[0], 0);
        assert_eq!(table[255], 63);
        assert_eq!(table[128], 32);
        assert!(table.iter().all(|&v| v <= 63));
        let (out, last) = compress(&[0, 128, 255], 1);
        assert_eq!(out, vec![0, 32, 63]);
        assert_eq!(last, Some(63));
        assert_eq!(compress(&[], 0), (vec![], None));
    }

    #[test]
    fn r626ic_44f370_builds_system_service_struct_then_sets_flag() {
        fn model<F: FnMut(u32, &[u8]) -> i32>(
            a2: &[u8],
            mut callee: F,
        ) -> (i32, u32, Vec<u8>, u16) {
            let tag = R626IC_44F370_TAG;
            assert_eq!(R626IC_44F370_SYSTEM, b"System\0");
            let mut name = vec![0u8; R626IC_44F370_NAME_LIMIT as usize + 1];
            let n = a2.len().min(R626IC_44F370_NAME_LIMIT as usize);
            name[..n].copy_from_slice(&a2[..n]);
            name[R626IC_44F370_NAME_LIMIT as usize] = 0; // explicit byte [ebp+0x74]
            let ret = callee(tag, &name);
            (ret, tag, name, 1u16) // word_8264DA = 1
        }
        assert!(R626IC_44F370_FLAG_DUMP.iter().all(|&v| v == 0));
        assert_eq!(R626IC_44F370_SYSTEM_ADDR, 0x0059_33DD);
        let mut seen_name = Vec::new();
        let (ret, tag, name, flag) = model(b"SvcName", |t, nm| {
            assert_eq!(t, 4);
            seen_name = nm.to_vec();
            17
        });
        assert_eq!(ret, 17);
        assert_eq!(tag, 4);
        assert_eq!(name.len(), 0x78);
        assert_eq!(&name[..8], b"SvcName\0");
        assert!(seen_name
            .iter()
            .all(|&b| b == 0 || b.is_ascii_alphanumeric()));
        assert_eq!(flag, 1);
        // Bounded copy: 0x77 chars kept, forced terminator at [0x77], no overflow.
        let long = vec![b'A'; 200];
        let (_, _, long_name, _) = model(&long, |_, _| 0);
        assert_eq!(long_name.len(), 0x78);
        assert!(long_name[..0x77].iter().all(|&b| b == b'A'));
        assert_eq!(long_name[0x77], 0);
        assert_eq!(R626IC_44F370_CALLEE, 0x0067_6158);
    }

    #[test]
    fn r626ic_4643a0_swaps_object_flags_and_installs_callback() {
        fn model(flag_a: &mut u8, flag_b: &mut u8, swap: bool, log: &mut Vec<&'static str>) {
            *flag_a &= !0x80;
            *flag_b |= 0x80;
            if swap {
                *flag_a |= 0x80;
                *flag_b &= !0x80;
            }
            log.push("47EE80");
            log.push("store_callback");
            log.push("442290");
            log.push("4481B0");
            log.push("464200");
        }
        // Dumps: 5B24C8=0x699524, 5B24E4=0x69963C, +8 bytes = 0x08 / 0x88 x7.
        assert!(R626IC_4643A0_FIRST_OBJ_DUMP
            .iter()
            .all(|&v| v == 0x0069_9524));
        assert!(R626IC_4643A0_SECOND_OBJ_DUMP
            .iter()
            .all(|&v| v == 0x0069_963C));
        assert!(R626IC_SELECT_FLAG_DUMP_A.iter().all(|&v| v == 0x08));
        assert!(R626IC_SELECT_FLAG_DUMP_B.iter().all(|&v| v == 0x88));
        assert!(R626IC_SELECT_SWAP_DUMP.iter().all(|v| v & 1 == 0));
        let mut a = 0x08u8;
        let mut b = 0x88u8;
        let mut log = vec![];
        model(&mut a, &mut b, false, &mut log);
        assert_eq!((a, b), (0x08, 0x88));
        // Global &1 == 0 in all 7 dumps, so the captured branch is the no-swap one.
        for r in R626IC_SELECT_SWAP_DUMP {
            assert_eq!(r & 1, 0);
        }
        let mut a2 = 0x08u8;
        let mut b2 = 0x88u8;
        let mut log2 = vec![];
        model(&mut a2, &mut b2, true, &mut log2);
        assert_eq!((a2, b2), (0x88, 0x08));
        assert_eq!(
            log,
            vec!["47EE80", "store_callback", "442290", "4481B0", "464200"]
        );
        assert_eq!(R626IC_4643A0_CALLBACK, 0x0046_4180);
        assert_eq!(R626IC_SELECT_CALLBACK_OFFSET, 0x10C);
        assert_eq!(&R626IC_SELECT_NAME[..18], &b"CAR_SELECT_OBJ3DP1"[..]);
    }

    #[test]
    fn r626ic_551bd0_merges_only_nonzero_nibbles() {
        fn model(src: &[u8], dst: &mut [u8], a3: u32) -> u32 {
            for i in 0..a3 {
                let byte = src[(i / 2) as usize];
                let nib = if i & 1 != 0 { byte >> 4 } else { byte & 0x0F };
                if nib != 0 {
                    let d = &mut dst[(i / 2) as usize];
                    if i & 1 != 0 {
                        *d = (*d & R626IC_551BD0_HIGH_MASK) | (nib << 4);
                    } else {
                        *d = (*d & R626IC_551BD0_LOW_MASK) | nib;
                    }
                }
            }
            a3
        }
        assert_eq!(R626IC_551BD0_LOW_MASK, 0xF0);
        assert_eq!(R626IC_551BD0_HIGH_MASK, 0x0F);
        let mut dst = [0xF0u8, 0xF0];
        assert_eq!(model(&[0x21, 0x03], &mut dst, 4), 4);
        assert_eq!(dst, [0x21, 0xF3]);
        // Zero source nibbles keep both destination nibbles untouched.
        let mut dst2 = [0xABu8];
        assert_eq!(model(&[0x00, 0x00], &mut dst2, 2), 2);
        assert_eq!(dst2, [0xAB]);
        let mut dst3 = [0x0Fu8];
        assert_eq!(model(&[0x50], &mut dst3, 2), 2);
        assert_eq!(dst3, [0x5F]);
    }

    #[test]
    fn r626ic_576440_bounded_table_read_under_critical_section() {
        fn model(
            slots: &[Option<u32>; R626IC_SERIAL_SLOTS],
            a1: u32,
            a2: u32,
            calls: &mut Vec<(u32, u32)>,
        ) -> i32 {
            let valid = (a1 as usize) < R626IC_SERIAL_SLOTS && slots[a1 as usize].is_some();
            if valid && a2 <= slots[a1 as usize].unwrap() {
                calls.push((a1, a2));
                return 0x5763_30;
            }
            0
        }
        assert!(R626IC_SERIAL_TABLE_DUMP
            .iter()
            .all(|row| row.iter().all(|&v| v == 0)));
        assert!(R626IC_SERIAL_CRIT_DUMP.iter().all(|&v| v == 0));
        let mut slots = [None; R626IC_SERIAL_SLOTS];
        let mut calls = vec![];
        assert_eq!(model(&slots, 0, 0, &mut calls), 0);
        assert!(calls.is_empty());
        slots[2] = Some(R626IC_576440_LIMIT_OFFSET);
        assert_eq!(model(&slots, 2, 16, &mut calls), 0x5763_30);
        assert_eq!(calls, vec![(2, 16)]);
        assert_eq!(model(&slots, 2, 17, &mut calls), 0);
        assert_eq!(calls.len(), 1);
        assert_eq!(model(&slots, 16, 0, &mut calls), 0);
    }

    #[test]
    fn r626ic_4961c0_threshold_branch_and_post_call() {
        fn model<F: FnMut(u32, u32, u32), G: FnMut()>(
            mode: u32,
            gate: u32,
            probe: bool,
            saved: u32,
            mut save_call: F,
            mut post: G,
        ) -> (u32, Vec<&'static str>) {
            let mut log = vec![];
            if gate != 0 && probe {
                log.push("4C0290");
            } else {
                let mut width = R626IC_4961C0_WIDTH_FULL;
                if mode != 1 {
                    width >>= 1;
                }
                log.push("548660");
                save_call(R626IC_4961C0_TARGET, saved, width);
            }
            log.push("4DE9B0");
            post();
            (0, log)
        }
        assert!(R626IC_4961C0_MODE_DUMP.iter().all(|&v| v == 0));
        assert!(R626IC_4961C0_GATE_DUMP.iter().all(|&v| v == 0));
        let mut seen = vec![];
        let (ret, log) = model(0, 0, false, 0xABCD, |t, s, w| seen.push((t, s, w)), || {});
        assert_eq!(ret, 0);
        assert_eq!(seen, vec![(0x0068_C344, 0xABCD, 0x4C)]);
        assert_eq!(log, vec!["548660", "4DE9B0"]);
        let mut seen2 = vec![];
        let (_r, log2) = model(1, 1, true, 5, |t, s, w| seen2.push((t, s, w)), || {});
        assert!(seen2.is_empty());
        assert_eq!(log2, vec!["4C0290", "4DE9B0"]);
        let mut seen3 = vec![];
        model(1, 1, false, 5, |t, s, w| seen3.push((t, s, w)), || {});
        assert_eq!(seen3, vec![(0x0068_C344, 5, 0x98)]);
        let mut seen4 = vec![];
        model(7, 0, false, 0, |t, s, w| seen4.push((t, s, w)), || {});
        assert_eq!(seen4, vec![(0x0068_C344, 0, 0x4C)]);
    }

    #[test]
    fn r626ic_4b2690_global_write_order_and_return() {
        #[derive(Clone, Copy, Default, PartialEq, Debug)]
        struct G {
            copy: u32,
            f32_a: u32,
            u32_a: u32,
            zero_a: u32,
            f32_b: u32,
            zero_b: u32,
        }
        fn model<A: FnOnce(&mut [u8; 260], f32) -> u32, R: FnOnce() -> u32>(
            a1: u32,
            src: u32,
            adjust: A,
            resolve: R,
        ) -> (u32, G, Vec<&'static str>) {
            let mut g = G {
                copy: src,
                ..G::default()
            };
            let mut buf = [0u8; 260];
            let mut log = vec!["4A1950", "4B19A0"];
            let e = adjust(&mut buf, f32::from_bits(R626IC_4B2690_EDX_F32));
            g.f32_a = e;
            g.zero_a = 0;
            log.push("475BD0");
            g.u32_a = resolve();
            g.zero_b = 0;
            g.f32_b = e;
            (a1, g, log)
        }
        // Dumped before: 0x72B82C=0, 0x741A00=0, 0x5B9304=1234.0, 0x5B9308=1234,
        // 0x5B930C=1234, 0x741A50=0, 0x741A54=0 in all 7 dumps.
        assert!(R626IC_4B2690_DUMP_SRC.iter().all(|&v| v == 0));
        assert_eq!(f32::from_bits(R626IC_4B2690_DUMP_F32[0]), 1234.0);
        assert!(R626IC_4B2690_DUMP_U32.iter().all(|&v| v == 0x4D2));
        assert!(R626IC_4B2690_DUMP_ZERO.iter().all(|&v| v == 0x4D2));
        assert!(R626IC_4B2690_DUMP_F32B.iter().all(|&v| v == 0));
        assert!(R626IC_4B2690_DUMP_ZEROB.iter().all(|&v| v == 0));
        let (ret, g, log) = model(
            0x77,
            0x72B82C,
            |buf, one| {
                buf[0] = 0x11;
                assert_eq!(one, 1.0);
                0x3F80_0000
            },
            || 0x4D2,
        );
        assert_eq!(ret, 0x77); // returns a1, not a1+0x118
        assert_eq!(g.copy, 0x72B82C);
        assert_eq!(g.f32_a, 0x3F80_0000);
        assert_eq!(g.u32_a, 0x4D2);
        assert_eq!(g.zero_a, 0);
        assert_eq!(g.f32_b, 0x3F80_0000);
        assert_eq!(g.zero_b, 0);
        assert_eq!(log, vec!["4A1950", "4B19A0", "475BD0"]);
        // Pre-call dump values are overwritten by the model stores.
        assert_eq!(g.f32_b.to_le_bytes(), 1.0f32.to_le_bytes());
    }

    #[test]
    fn r626ic_53c490_guard_and_8af1b0_state_dispatch() {
        fn model<F: FnMut(&mut Vec<&'static str>) -> i32>(
            a1: u32,
            a2: u32,
            mut callee: F,
            log: &mut Vec<&'static str>,
        ) -> (i32, i32) {
            if a1 != 0 {
                return (a2 as i32, a2 as i32);
            }
            if a2 == 0 {
                return (0, 0);
            }
            log.push("547C8C");
            log.push("548660");
            log.push("4E4FC0");
            let r = callee(log);
            (r, r)
        }
        // Dump: first dword of 0x8AF1B0 state varies but all end in 0xB148; +4 is 2 x7.
        assert!(R626IC_53C490_STATE_HEAD_DUMP
            .iter()
            .all(|&v| v & 0xFFFF == 0xB148));
        assert!(R626IC_53C490_STATE_TAIL_DUMP.iter().all(|&v| v == 2));
        let mut log = vec![];
        assert_eq!(
            model(
                1,
                0x55,
                |l| {
                    l.push("unexpected");
                    9
                },
                &mut log
            ),
            (0x55, 0x55)
        );
        assert!(log.is_empty());
        assert_eq!(
            model(
                0,
                0,
                |l| {
                    l.push("unexpected");
                    9
                },
                &mut log
            ),
            (0, 0)
        );
        assert!(log.is_empty());
        let (_, r) = model(
            0,
            0x55,
            |l| {
                assert_eq!(l.len(), 3);
                7
            },
            &mut log,
        );
        assert_eq!(r, 7);
        assert_eq!(log, vec!["547C8C", "548660", "4E4FC0"]);
        assert_eq!(R626IC_53C490_BUF_LEN, 0x78);
        assert_eq!(R626IC_53C490_EBX, 0x34);
        assert_eq!(R626IC_53C490_NEGATIVE, -18);
    }

    #[test]
    fn r626ic_56827e_accumulates_paired_floats() {
        fn model(src: &[f32], count: usize, dst: &mut [f32]) {
            let mut n = count as isize;
            let mut si = 0usize;
            let mut di = 0usize;
            while n > 1 {
                dst[di] += src[si];
                dst[di + 1] += src[si];
                dst[di + 2] += src[si + 1];
                dst[di + 3] += src[si + 1];
                si += 2;
                di += 4;
                n -= 2;
            }
            while n > 0 {
                dst[di] += src[si];
                dst[di + 1] += src[si];
                si += 1;
                di += 2;
                n -= 1;
            }
        }
        let src = [1.0f32, 2.0, 4.0, 8.0, 16.0];
        let mut dst = vec![0.0f32; 10];
        model(&src, 5, &mut dst);
        assert_eq!(
            dst,
            vec![1.0, 1.0, 2.0, 2.0, 4.0, 4.0, 8.0, 8.0, 16.0, 16.0]
        );
        // Dumped float 0x5B9304 is 1234.0f32 (bits 0x449A4000); accumulate it.
        let x = f32::from_bits(R626IC_4B2690_DUMP_F32[0]);
        assert_eq!(x, 1234.0);
        let mut d2 = vec![0.0f32; 4];
        model(&[x, 0.0], 2, &mut d2);
        assert_eq!(d2, vec![1234.0, 1234.0, 0.0, 0.0]);
        // count <= 1: no loop iterations.
        let mut d3 = vec![0.0f32; 2];
        model(&[5.0], 0, &mut d3);
        assert_eq!(d3, vec![0.0, 0.0]);
    }

    #[test]
    fn r626ic_577b30_reads_rgba_and_writes_6bit_bgr() {
        fn model(src: &[[u8; 4]], count: usize) -> (Vec<u8>, Option<u8>) {
            let mut out = vec![0u8; count * 3];
            let mut last = None;
            for i in 0..count {
                let s = src[i];
                let b = ((63 * u32::from(s[2]) + 128) / 255) as u8;
                let g = ((63 * u32::from(s[1]) + 128) / 255) as u8;
                let r = ((63 * u32::from(s[0]) + 128) / 255) as u8;
                out[i * 3] = b;
                out[i * 3 + 1] = g;
                out[i * 3 + 2] = r;
                last = Some(r);
            }
            (out, last)
        }
        assert_eq!(R626IC_577B30_SRC_STRIDE, 4);
        let (out, last) = model(&[[10, 20, 30, 255]], 1);
        assert_eq!(out, vec![7, 5, 2]);
        assert_eq!(last, Some(2));
        // Padded 4-byte source: alpha is ignored, every entry consumes 4 bytes.
        let (out2, _) = model(&[[0, 0, 0, 0], [255, 255, 255, 7]], 2);
        assert_eq!(out2, vec![0, 0, 0, 63, 63, 63]);
    }

    #[test]
    fn r626ic_431950_unlinks_head_node_from_doubly_linked_list() {
        #[derive(Clone, Debug, PartialEq)]
        struct Node {
            next: Option<usize>,
            prev: Option<usize>,
            freed: bool,
        }
        fn model(nodes: &mut [Node], head: usize, reject: bool) -> i32 {
            if reject {
                return 0;
            }
            let Some(first) = nodes[head].next else {
                return 0;
            };
            let after = nodes[first].next;
            nodes[head].next = after;
            if let Some(n) = after {
                nodes[n].prev = Some(head);
            }
            nodes[first].freed = true;
            nodes[first].next = None;
            nodes[first].prev = None;
            1
        }
        let mut nodes = vec![
            Node {
                next: Some(1),
                prev: None,
                freed: false,
            }, // head at 0
            Node {
                next: Some(2),
                prev: Some(0),
                freed: false,
            },
            Node {
                next: None,
                prev: Some(1),
                freed: false,
            },
        ];
        assert_eq!(model(&mut nodes, 0, true), 0);
        assert_eq!(nodes[0].next, Some(1));
        assert_eq!(model(&mut nodes, 0, false), 1);
        assert_eq!(nodes[0].next, Some(2));
        assert_eq!(nodes[2].prev, Some(0));
        assert!(nodes[1].freed);
        assert_eq!(model(&mut nodes, 0, false), 1);
        assert_eq!(nodes[0].next, None);
        assert!(nodes[2].freed);
        assert_eq!(model(&mut nodes, 0, false), 0);
        assert_eq!(nodes[0].next, None);
        assert_eq!(R626IC_LIST_NEXT_OFFSET, 0x28);
        assert_eq!(R626IC_LIST_PREV_OFFSET, 0x2C);
    }

    #[test]
    fn r626ic_464600_mode_dispatch_and_4819f0_count() {
        fn model(a1: u32, n: i32) -> (i32, u8, Vec<&'static str>) {
            let mut out = 0u8;
            let mut log = vec![];
            if a1 == R626IC_464600_MODE_SELECT {
                out = 1;
                return (R626IC_464600_RET_SELECTED, out, log);
            }
            if a1 == R626IC_464600_MODE_ERR {
                if n >= 0 && (a1 as i32) >= n {
                    out = 1;
                    if a1 as i32 == n {
                        return (R626IC_464600_RET_SELECTED, out, log);
                    }
                    log.push("464480(1,0)");
                }
            }
            (0, out, log)
        }
        // Dumps: 0x5B7614=0 x7 (4819F0() = 0), 0x7C4B80=1 x7, 0x68BFD4=0 x7.
        assert!(R626IC_4819F0_DUMP.iter().all(|&v| v == 0));
        assert!(R626IC_SELECT_MODE_DUMP.iter().all(|&v| v == 1));
        assert!(R626IC_SELECT_OTHER_DUMP.iter().all(|&v| v == 0));
        let n = R626IC_4819F0_DUMP[0];
        assert_eq!(model(1, n), (0, 1, vec!["464480(1,0)"]));
        assert_eq!(model(3, 0), (2, 1, vec![]));
        assert_eq!(model(1, 1), (2, 1, vec![]));
        assert_eq!(model(1, -1), (0, 0, vec![]));
        assert_eq!(model(1, 2), (0, 0, vec![]));
        assert_eq!(model(0, 0), (0, 0, vec![]));
        assert_eq!(model(2, 0), (0, 0, vec![]));
    }

    #[test]
    fn r626ic_47c980_river_poll_then_for_input_values() {
        fn model(a1: u32, state: bool, n: u32) -> (u32, u8, Vec<&'static str>) {
            let mut out = 0u8;
            let mut log = vec![];
            if !state {
                out = 1;
                return (0, out, log);
            }
            if a1 != 1 {
                if a1 == 3 {
                    out = 1;
                }
                return (0, out, log);
            }
            if n < 1 {
                if n == 0 {
                    log.push("47C4F0(1)");
                }
            } else if n == 1 {
                log.push("47C6B0");
            } else if n == 2 {
                out = 1;
            }
            (0, out, log)
        }
        // Dump: 0x7C4B30 = "River" x7, polled by 4F1E40(eax=0x7C4B30); 5B7614=0.
        assert_eq!(R626IC_47C980_STATE_DWORD.to_le_bytes(), *b"Rive");
        assert_eq!(&R626IC_47C980_STATE_STR[..5], &b"River"[..]);
        assert!(R626IC_4819F0_DUMP.iter().all(|&v| v == 0));
        assert_eq!(model(1, false, 0), (0, 1, vec![]));
        assert_eq!(model(3, false, 0), (0, 1, vec![]));
        assert_eq!(model(1, true, 0), (0, 0, vec!["47C4F0(1)"]));
        assert_eq!(model(1, true, 1), (0, 0, vec!["47C6B0"]));
        assert_eq!(model(1, true, 2), (0, 1, vec![]));
        assert_eq!(model(1, true, 3), (0, 0, vec![]));
        assert_eq!(model(0, true, 0), (0, 0, vec![]));
        assert_eq!(model(3, true, 0), (0, 1, vec![]));
    }

    #[test]
    fn r626ic_4ead30_counts_eight_valid_slot_descriptors() {
        fn model(stamps: &[i32; 8], ids: &[u32; 8], flags: &[u8; 8]) -> u32 {
            let mut count = 0;
            for i in 0..8 {
                if stamps[i] >= 0 && ids[i] == i as u32 && (flags[i] & 2) != 0 {
                    count += 1;
                }
            }
            count
        }
        assert!(R626IC_4EAD30_STAMPS_DUMP
            .iter()
            .all(|r| r.iter().all(|&v| v == 0)));
        assert!(R626IC_4EAD30_IDS_DUMP
            .iter()
            .all(|r| r.iter().all(|&v| v == 0)));
        assert!(R626IC_4EAD30_FLAGS_DUMP
            .iter()
            .all(|r| r.iter().all(|&v| v == 0)));
        assert_eq!(model(&[0; 8], &[0; 8], &[0; 8]), 0);
        assert_eq!(model(&[0; 8], &[0; 8], &[2; 8]), 1);
        let mut ids = [0u32; 8];
        for (i, id) in ids.iter_mut().enumerate() {
            *id = i as u32;
        }
        assert_eq!(model(&[0; 8], &ids, &[2; 8]), 8);
        let mut stamps = [-1i32; 8];
        stamps[3] = 0;
        stamps[4] = 5;
        let mut flags = [0u8; 8];
        flags[3] = 2;
        flags[4] = 3;
        flags[5] = 2;
        let mut bad_ids = ids;
        bad_ids[4] = 9;
        // slot 3 valid; slot 4 wrong id; slot 5 stamp -1; flags[5] would be valid otherwise.
        assert_eq!(model(&stamps, &bad_ids, &flags), 1);
        assert_eq!(R626IC_4EAD30_SLOTS, 8);
        assert_eq!(R626IC_4EAD30_ID_STRIDE, 60);
        assert_eq!(R626IC_4EAD30_FLAG_STRIDE, 60);
    }

    #[test]
    fn r626ic_464b30_lookup_then_5_or_0() {
        fn model(count: i32, lo: u32, hi: u32) -> (u32, u32, i32, Vec<&'static str>) {
            let mut log = vec!["530080", "450FC0"];
            let res = lo; // dword_68230C = low half
            let _ = hi; // HIDWORD passed as second argument to 450FC0
            if count <= 0 {
                log.push("481E40");
                return (res, 0, 0, log);
            }
            (res, 0, R626IC_464B30_RET_MORE, log) // 682310 = 0, return 5
        }
        assert!(R626IC_SELECT_MODE_DUMP.iter().all(|&v| v == 1));
        assert!(R626IC_464B30_RESULT_DUMP.iter().all(|&v| v == 0));
        assert!(R626IC_464B30_MORE_DUMP.iter().all(|&v| v == 0));
        let (res, more, ret, log) = model(0, 0x1234, 0x0007);
        assert_eq!(res, 0x1234);
        assert_eq!(more, 0);
        assert_eq!(ret, 0);
        assert_eq!(log, vec!["530080", "450FC0", "481E40"]);
        let (res2, more2, ret2, log2) = model(3, 0, 2);
        assert_eq!((res2, more2, ret2), (0, 0, 5));
        assert_eq!(log2, vec!["530080", "450FC0"]);
        assert_eq!(R626IC_464B30_INDEX, 0xF7);
        assert_eq!(R626IC_464B30_TABLE, 0x7C4B80); // dump value 1 at that address
    }

    #[test]
    fn r626ic_4a2140_decrements_counter_and_returns_9() {
        fn model(state: &mut i32, mut probe: impl FnMut(i32) -> bool) -> i32 {
            let mut v1 = *state;
            if v1 <= 1 {
                v1 = R626IC_4A2140_START;
                loop {
                    v1 -= 1;
                    *state = v1;
                    if probe(v1) {
                        break;
                    }
                    v1 = *state;
                }
            } else {
                v1 -= 1;
            }
            *state = v1;
            R626IC_4A2140_RET
        }
        // Dump: counter 0x5B874C = 1 x7, source global 0x72B82C = 0 x7.
        assert!(R626IC_4A2140_COUNTER_DUMP.iter().all(|&v| v == 1));
        assert!(R626IC_4B2690_DUMP_SRC.iter().all(|&v| v == 0));
        let mut seen = vec![];
        let mut st = 1;
        assert_eq!(
            model(&mut st, |i| {
                seen.push(i);
                i == 17
            }),
            9
        );
        assert_eq!(st, 17);
        assert_eq!(seen, vec![19, 18, 17]);
        let mut st2 = 5;
        let mut called = false;
        assert_eq!(
            model(&mut st2, |_| {
                called = true;
                true
            }),
            9
        );
        assert_eq!(st2, 4);
        assert!(!called);
    }

    #[test]
    fn r626ic_4a6160_copies_words_and_adds_signed_offset() {
        fn model(words: &mut [i16; 0x70], arg: u32, callee: impl FnOnce(u32) -> (i16, i16)) -> i32 {
            assert_eq!(arg, R626IC_4A6160_ARG);
            words[20] = words[6];
            words[19] = words[7];
            words[22] = words[49];
            words[21] = words[48];
            let (a, b) = callee(16);
            words[21] = words[21].wrapping_add(a);
            let _ = b;
            0
        }
        assert!(R626IC_4A6160_ARG_DUMP.iter().all(|&v| v == 0x10));
        let mut w = [0i16; 0x70];
        w[6] = 100;
        w[7] = 200;
        w[48] = 300;
        w[49] = 400;
        let mut seen = None;
        let r = model(&mut w, R626IC_4A6160_ARG, |a| {
            seen = Some(a);
            (-10, 7)
        });
        assert_eq!(r, 0);
        assert_eq!(seen, Some(16));
        assert_eq!(w[20], 100);
        assert_eq!(w[19], 200);
        assert_eq!(w[22], 400);
        assert_eq!(w[21], 290);
        // Source word order from disasm: 0x0c,0x0e,0x62,0x60.
        assert_eq!(R626IC_4A6160_SOURCE_WORD, [0x06, 0x07, 0x30, 0x31]);
        assert_eq!(R626IC_4A6160_DEST_WORD, [0x14, 0x13, 0x16, 0x15]);
    }

    #[test]
    fn r626ic_466730_swaps_flags_installs_next_callback() {
        fn model(flag_a: &mut u8, flag_b: &mut u8, swap: bool, log: &mut Vec<&'static str>) {
            *flag_a &= !0x80;
            *flag_b |= 0x80;
            if swap {
                *flag_a |= 0x80;
                *flag_b &= !0x80;
            }
            log.push("47EE80");
            log.push("store_callback");
            log.push("442290");
            log.push("4481B0");
            log.push("465FC0(0)");
            log.push("465F20");
        }
        assert!(R626IC_466730_FIRST_OBJ_DUMP
            .iter()
            .all(|&v| v == 0x006B_C40C));
        assert!(R626IC_466730_SECOND_OBJ_DUMP
            .iter()
            .all(|&v| v == 0x006B_C524));
        assert!(R626IC_SELECT_FLAG_DUMP_A.iter().all(|&v| v == 0x08));
        assert!(R626IC_SELECT_FLAG_DUMP_B.iter().all(|&v| v == 0x88));
        let mut a = 0x08u8;
        let mut b = 0x88u8;
        let mut log = vec![];
        model(&mut a, &mut b, false, &mut log);
        assert_eq!((a, b), (0x08, 0x88));
        assert_eq!(
            log,
            vec![
                "47EE80",
                "store_callback",
                "442290",
                "4481B0",
                "465FC0(0)",
                "465F20"
            ]
        );
        let mut a2 = 0x08u8;
        let mut b2 = 0x88u8;
        let mut log2 = vec![];
        model(&mut a2, &mut b2, true, &mut log2);
        assert_eq!((a2, b2), (0x88, 0x08));
        assert_eq!(R626IC_466730_CALLBACK, 0x0046_63D0);
        assert_eq!(R626IC_SELECT_CALLBACK_OFFSET, 0x10C);
        assert_eq!(R626IC_466730_FIRST_PTR, 0x005B_29AC);
        assert_eq!(R626IC_466730_SECOND_PTR, 0x005B_29C8);
        assert_eq!(R626IC_4643A0_FIRST_PTR, 0x005B_24C8);
    }

    #[test]
    fn r626ic_470230_copies_0x4c_bytes_and_conditional_scalars() {
        #[derive(Clone, Copy, Debug, PartialEq)]
        struct St {
            flag: u32,
            gate: u8,
            a: u32,
            b: u32,
            c: u32,
            d: u32,
            src_a: u32,
            src_b: u32,
        }
        fn model(st: &mut St, copy: (&[u32; 19], &mut [u32; 19])) -> i32 {
            copy.1.copy_from_slice(copy.0);
            if st.flag != 0 {
                st.a = st.src_a;
                st.b = st.src_b;
                if st.gate != 0 {
                    st.c = st.a;
                    st.d = st.b;
                }
            }
            R626IC_470230_RET
        }
        assert_eq!(R626IC_470230_COPY_BYTES, 19 * 4);
        assert!(R626IC_470230_FLAG_DUMP.iter().all(|&v| v == 1 || v == 0));
        assert_eq!(R626IC_470230_FLAG_DUMP, [1, 1, 1, 1, 1, 0, 1]);
        assert!(R626IC_470230_GATE_DUMP.iter().all(|&v| v == 1));
        let src = [0u32; 19];
        let mut dst = [0u32; 19];
        // pairfinal row 0: flag=1, gate=1, a=b=c=d=0x64, src_a=src_b=0 (both dumped 0 x7).
        let mut st = St {
            flag: 1,
            gate: 1,
            a: R626IC_470230_A_DUMP[0],
            b: R626IC_470230_B_DUMP[0],
            c: R626IC_470230_C_DUMP[0],
            d: R626IC_470230_D_DUMP[0],
            src_a: 0,
            src_b: 0,
        };
        assert_eq!(R626IC_470230_A_DUMP[0], 0x64);
        assert_eq!(model(&mut st, (&src, &mut dst)), 3);
        assert_eq!(dst, src);
        assert_eq!((st.a, st.b, st.c, st.d), (0, 0, 0, 0));
        // dialog row 5: flag=0 -> scalar writes skipped, gate sets nothing.
        let mut st5 = St {
            flag: R626IC_470230_FLAG_DUMP[5],
            gate: R626IC_470230_GATE_DUMP[5],
            a: R626IC_470230_A_DUMP[5],
            b: R626IC_470230_B_DUMP[5],
            c: R626IC_470230_C_DUMP[5],
            d: R626IC_470230_D_DUMP[5],
            src_a: 0,
            src_b: 0,
        };
        assert_eq!(R626IC_470230_FLAG_DUMP[5], 0);
        assert_eq!(R626IC_470230_A_DUMP[5], 0x61);
        assert_eq!(R626IC_470230_B_DUMP[5], 0x7F);
        assert_eq!(model(&mut st5, (&src, &mut dst)), 3);
        assert_eq!((st5.a, st5.b, st5.c, st5.d), (0x61, 0x7F, 0x61, 0x61));
        // pause row 6: flag=1, gate=1, a=b=0x61 -> all four become 0.
        assert_eq!(R626IC_470230_FLAG_DUMP[6], 1);
        assert_eq!(R626IC_470230_A_DUMP[6], 0x61);
        assert_eq!(R626IC_470230_B_DUMP[6], 0x61);
        // gate==0 branch: scalar pair copied but c/d untouched.
        let mut stg = St {
            flag: 1,
            gate: 0,
            a: 0,
            b: 0,
            c: 9,
            d: 8,
            src_a: 1,
            src_b: 2,
        };
        assert_eq!(model(&mut stg, (&src, &mut dst)), 3);
        assert_eq!((stg.a, stg.b, stg.c, stg.d), (1, 2, 9, 8));
    }
}
