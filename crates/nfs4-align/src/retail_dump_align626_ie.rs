//! Round 626 Batch IE -- dump-numeric alignment of 26 functions (121..127 B).
//!
//! Evidence is limited to the decompiled bodies/disassembly and the seven sparse,
//! ranges-mapped dumps loaded through `tools/research/dump_align_kit.py`
//! (`kit.load()`, `kit.code_pin(ea, size)`, never raw VA indexing). All 26
//! bodies are byte-identical in 7/7 dumps. Every target has `callers=0`, so the
//! models below are driven by the dumped globals/immediates and by synthetic
//! inputs; external callees are represented by opaque closures.
//!
//! Groups:
//! * 121 B: `47BEB0` word state machine, `4EBE00` 28-byte slot dispatch,
//!   `57BD00` float-magic byte quantiser.
//! * 122 B: `445E90` 24-slot colour reset, `4923B0` type-3 table scan,
//!   `4A3360` ZoomSlider/GlamNext setup, `4B67A0` status word, `5155E0` join
//!   toggle, `52CD00` stream open.
//! * 123 B: `445FC0` mirrored reset, `5689D0` 64-bit shift, `572050` release bit.
//! * 124 B: `55E170` limit window under a critical section, `5682ED`/`57B471`
//!   even-lane AXPY variants.
//! * 125 B: `4F1480` record loop, `568369` odd-lane AXPY.
//! * 126 B: `462EB0`/`47D240` id registration, `54E490` client-rect callback,
//!   `557C60` ten-byte parser, `5590F0` teardown.
//! * 127 B: `504720` FOURCC reply, `506D70` 4-lane lerp, `575AC0` modem status,
//!   `57B4ED` odd-lane AXPY with stride-2 source.

#![allow(dead_code)]

pub const R626IE_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R626IE_NAMES: [&str; 26] = [
    "sub_47BEB0",
    "sub_4EBE00",
    "sub_57BD00",
    "sub_445E90",
    "sub_4923B0",
    "sub_4A3360",
    "sub_4B67A0",
    "sub_5155E0",
    "sub_52CD00",
    "sub_445FC0",
    "sub_5689D0",
    "sub_572050",
    "sub_55E170",
    "sub_5682ED",
    "sub_57B471",
    "sub_4F1480",
    "sub_568369",
    "sub_462EB0",
    "sub_47D240",
    "sub_54E490",
    "sub_557C60",
    "sub_5590F0",
    "sub_504720",
    "sub_506D70",
    "sub_575AC0",
    "sub_57B4ED",
];

pub const R626IE_EAS: [u32; 26] = [
    0x0047BEB0, 0x004EBE00, 0x0057BD00, 0x00445E90, 0x004923B0, 0x004A3360, 0x004B67A0, 0x005155E0,
    0x0052CD00, 0x00445FC0, 0x005689D0, 0x00572050, 0x0055E170, 0x005682ED, 0x0057B471, 0x004F1480,
    0x00568369, 0x00462EB0, 0x0047D240, 0x0054E490, 0x00557C60, 0x005590F0, 0x00504720, 0x00506D70,
    0x00575AC0, 0x0057B4ED,
];

pub const R626IE_SIZES: [u16; 26] = [
    121, 121, 121, 122, 122, 122, 122, 122, 122, 123, 123, 123, 124, 124, 124, 125, 125, 126, 126,
    126, 126, 126, 127, 127, 127, 127,
];

pub const R626IE_CODE_SHA256: [&str; 26] = [
    "020f3cceb28b963c8159a4530c6598c726cdcafaca60ff95d84823ec6bc71571",
    "9db1e8ea277c560930620c359d10d0f0333c13b886d326a7fd60b1ffcddca09d",
    "03f01d6a9497629445d7d8cab27eb34c92bf03dddb6b693cb7b54e0716e7e10f",
    "99acf6b3b8daf4972a4668399f2697a95a343479e3d3f387ae3dfbfe4a38afdb",
    "9233bdc233139235e9f7e4e5f1bb1f53cf5d832bb6b6976826df0b3064bcede5",
    "7c3a6c39e3a7c84ca27448ff05b93afca688771b230ee8f8ae12979a1fcb7c31",
    "df9531e037b94e1b759c50f1afaa9c91c173b7ea5ba09c7331f0b7744237adff",
    "b5b4a8f2cc13f77c13be211ac3a7315d252c60b2655fc6c72acdf650d43943d0",
    "414f0b999e410c5e7705d9208fcaa532232d2d52e57c67afc16b4aadc43698ba",
    "9b2c0e749c64e645b835d71070e3617ef314ec7c67f15e2c1f01bf1219dcd211",
    "23f7445e0269cb60d4d70e0f5905ba5b96846224629e2a3baed6eb2c88c348e0",
    "d06028644fb467253e681dca55569b74fbca0394f43152f14d192a7a2c70050b",
    "97155629ea86ab84fface76a9662536c55ba30393d175872ab591ce539c96e1c",
    "330ccddd76922fa4247ddfc541318899f4c26a970cdebedaaeb0294006ba200e",
    "26bca60a50ea2fa5cb7333d0b3ba20f2c956835db5a891c3a3651b34a16c5156",
    "a83c0e357c3398394fbb996e9ecd5ccef8dba5e519f4073b82668352e58cb3a6",
    "ae48557e2aaf8dc20ee490c44768d5e2555e14c46cb9f585d97ca976546b797a",
    "56f233113257d390be2ba8beb6ec2614520e6a3bdf9e9b5a2bb870466eb9d3d3",
    "3b01f834aceef3c4d9d75190bd47eab24217fd5b25f7242d17587272c53ee218",
    "bc30723544ee63e4e074e22b45ee583aa020eee834f3641d6bd484ed81e64b97",
    "2a19e35be5f7c48cd515b0023e03af96b7ebb6652e8b640dfbe91918ad74f0cb",
    "fb124ae030ab31fefeb0c08bb726f20238f0411023a8c6c50eec3e165eeadd4a",
    "3e5f24f17ac1f1bcb9be5a588e88881582ef67ebbdabc30d7638529a8f31a495",
    "c9e9d0eb4a97781595c4f9a3c10c4f7bc48c8a6bfc74e99cf7c40df39286a83e",
    "309a097efd8e946eadc064995697ccf0bc73013542a485f21067da725871bca0",
    "376a928d5c88a5d53b707f26110f667373ab03aa77f71b5e180b1860714aed28",
];

pub const R626IE_CODE_FNV64: [u64; 26] = [
    0x60E79D6F397CD826,
    0x606BA7241D608140,
    0x5A71C5E1E4F9AA3D,
    0xDA420A71CF85AF1F,
    0xE5725912C73975E0,
    0x7800E8C3F73ABDFF,
    0xFF8487E100B477CF,
    0x79D5B198DBE7655D,
    0xBA811145E7CE2D7C,
    0x7B77C5B7CC7EB6A8,
    0x07B88718A1FDB326,
    0x8674656CFFE1CFE5,
    0x191A38E40426AC7A,
    0xEF4603CD37825D83,
    0x2A4F0816567258AF,
    0x69ED5028C3F84F73,
    0x4DDD4F39984EA84F,
    0x96AEE9F5A7C42BEB,
    0x5976245B1CB847D8,
    0xCD9D977EA96A9A55,
    0x93C4B07DE4024A47,
    0xD76B322AE3FF7AB7,
    0x78604CCC6CF95766,
    0x1439E8E8D3119A67,
    0xE29D4F291924BF3E,
    0x3131C83DFD33BBB3,
];

/// All 26 bodies are identical in 7/7 dumps (`kit.code_pin(...).same`).
pub const R626IE_CODE_SAME: [bool; 26] = [true; 26];

// ---------------------------------------------------------------------------
// sub_47BEB0 @ 0x0047BEB0: predicate then two u16 fields (offsets 0xAE/0xAC).
// ---------------------------------------------------------------------------
pub const R626IE_47BEB0_W174: u32 = 0xAE; // 174
pub const R626IE_47BEB0_W172: u32 = 0xAC; // 172
pub const R626IE_47BEB0_PRED: u32 = 0x0047_A2D0;

// ---------------------------------------------------------------------------
// sub_4EBE00 @ 0x004EBE00: getter+0x2C -> 28-byte slot lookup -> +0x18 fn.
// ---------------------------------------------------------------------------
pub const R626IE_4EBE00_GETTER: u32 = 0x0049_17C0;
pub const R626IE_4EBE00_STRUCT_DISP: u32 = 0x2C;
pub const R626IE_4EBE00_LOOKUP: u32 = 0x004E_BB00;
pub const R626IE_4EBE00_ENTRY_STRIDE: u32 = 28;
pub const R626IE_4EBE00_ENTRY_CALLBACK: u32 = 24;

// ---------------------------------------------------------------------------
// sub_57BD00 @ 0x0057BD00: f32 + 12582912.0 (dump f64 at 0x5AB42C), mask 20 bits.
// ---------------------------------------------------------------------------
pub const R626IE_57BD00_MAGIC_F64: f64 = 12_582_912.0;
pub const R626IE_57BD00_MAGIC_BITS: u64 = 0x4168_0000_0000_0000;
pub const R626IE_57BD00_MANTISSA_MASK: u32 = 0x000F_FFFF;
pub const R626IE_57BD00_LOW_MAX: u32 = 0x7FFF;
pub const R626IE_57BD00_HIGH_MIN: u32 = 0xF8000;
pub const R626IE_57BD00_SIGN_SPLIT: u32 = 0x80000;
pub const R626IE_57BD00_BIAS: u32 = 0x80;

// ---------------------------------------------------------------------------
// sub_445E90 @ 0x00445E90 / sub_445FC0 @ 0x00445FC0: reset the 24-slot colour
// ring. Layout is contiguous: 675FF0[25], then 676054[24]; 675FF4 == 675FF0+1.
// ---------------------------------------------------------------------------
pub const R626IE_445E90_STATE: u32 = 0x0067_1184;
pub const R626IE_445FC0_STATE: u32 = 0x0067_118C;
pub const R626IE_445E90_FILL: u32 = 0xFF5F_5F9F;
pub const R626IE_445E90_MARK: u32 = 0xFF1F_1F5F;
pub const R626IE_445FC0_MARK: u32 = 0xFF2F_2F7F;
pub const R626IE_445E90_SLOTS: usize = 24;
pub const R626IE_445FC0_MOD: u32 = 12;
pub const R626IE_445E90_STATE_DUMP: [u32; 7] = [0; 7];
pub const R626IE_445FC0_STATE_DUMP: [u32; 7] = [0; 7];
pub const R626IE_445_RING_BASE: u32 = 0x0067_5FF0;

// ---------------------------------------------------------------------------
// sub_4923B0 @ 0x004923B0: 7293A0!=0 -> start = (*(i32*)(72939C+22)>>16), scan
// 280-byte rows of 68DB34 for word0==3 -> return dword at +0x58.
// ---------------------------------------------------------------------------
pub const R626IE_4923B0_FLAG: u32 = 0x0072_93A0;
pub const R626IE_4923B0_PTR: u32 = 0x0072_939C;
pub const R626IE_4923B0_TABLE: u32 = 0x0068_DB34;
pub const R626IE_4923B0_STRIDE: usize = 280;
pub const R626IE_4923B0_INDEX_OFF: usize = 22;
pub const R626IE_4923B0_RESULT_OFF: usize = 0x58;
pub const R626IE_4923B0_START_RAW: i32 = 0x0029_0071;
pub const R626IE_4923B0_START_INDEX: usize = 41;
pub const R626IE_4923B0_ENTRY_WORD: u32 = 3;
pub const R626IE_4923B0_RESULT: u32 = 0x0321_8CE1;
pub const R626IE_4923B0_FLAG_DUMP: [u32; 7] = [0, 0, 0, 0, 0, 0x0068_C870, 0];
pub const R626IE_4923B0_PTR_DUMP: [u32; 7] = [
    0x0068_C870,
    0x0068_C870,
    0x0068_C870,
    0x0068_C870,
    0x0068_C870,
    0x0068_C8D0,
    0x0068_C870,
];

// ---------------------------------------------------------------------------
// sub_4A3360 @ 0x004A3360: reset three globals, build ZoomSlider/GlamNext.
// ---------------------------------------------------------------------------
pub const R626IE_4A3360_72B980_DUMP: [u32; 7] = [0; 7];
pub const R626IE_4A3360_72B830_DUMP: [u32; 7] = [0; 7];
pub const R626IE_4A3360_72B82C_DUMP: [u32; 7] = [0; 7];
pub const R626IE_4A3360_ZOOM_STR: u32 = 0x0059_7D53;
pub const R626IE_4A3360_ZOOM_BYTES: &[u8] = b"ZoomSlider\0";
pub const R626IE_4A3360_GLAM_STR: u32 = 0x0059_7D5E;
pub const R626IE_4A3360_GLAM_BYTES: &[u8] = b"GlamNext\0";
pub const R626IE_4A3360_ZOOM_TAG: u32 = 0x004A_3150;
pub const R626IE_4A3360_CALLBACK: u32 = 0x004A_32F0;
pub const R626IE_4A3360_CALLBACK_OFFSET: u32 = 0x84;
pub const R626IE_4A3360_FIND: u32 = 0x0047_EE80;
pub const R626IE_4A3360_TAG_CALL: u32 = 0x004B_C840;
pub const R626IE_4A3360_SCALE_CALL: u32 = 0x004B_C770;
pub const R626IE_4A3360_APPLY_CALL: u32 = 0x004A_3200;

// ---------------------------------------------------------------------------
// sub_4B67A0 @ 0x004B67A0: status word; dumped 7C4D04 == 2 in 7/7.
// ---------------------------------------------------------------------------
pub const R626IE_4B67A0_7C4D04_DUMP: [u32; 7] = [2; 7];
pub const R626IE_4B67A0_DWORD100: u32 = 0x64;
pub const R626IE_4B67A0_WORD200: u32 = 0xC8;
pub const R626IE_4B67A0_BYTE260: u32 = 0x104;
pub const R626IE_4B67A0_BYTE259: u32 = 0x103;
pub const R626IE_4B67A0_BYTE208: u32 = 0xD0;
pub const R626IE_4B67A0_BYTE8: u32 = 0x08;
pub const R626IE_4B67A0_BYTE8_MASK: u8 = 0x99;

// ---------------------------------------------------------------------------
// sub_5155E0 @ 0x005155E0: check sub_517470(2/3), ticket 0x852758, "join".
// ---------------------------------------------------------------------------
pub const R626IE_5155E0_852758_DUMP: [u32; 7] = [0; 7];
pub const R626IE_5155E0_JOIN_STR: u32 = 0x0059_E714;
pub const R626IE_5155E0_JOIN_BYTES: &[u8] = b"join\0";
pub const R626IE_5155E0_CHECK_ARGS: [u32; 2] = [2, 3];
pub const R626IE_5155E0_CHECK: u32 = 0x0051_7470;
pub const R626IE_5155E0_EARLY: u32 = 0x0051_5690;
pub const R626IE_5155E0_TICKET: u32 = 0x004E_5560;
pub const R626IE_5155E0_STATE: u32 = 0x004E_5530;
pub const R626IE_5155E0_FIND: u32 = 0x0047_EE80;
pub const R626IE_5155E0_BYTE8: u32 = 0x08;

// ---------------------------------------------------------------------------
// sub_52CD00 @ 0x0052CD00: open = sub_55DB00(a1[0x168]) -> a1[0x160].
// ---------------------------------------------------------------------------
pub const R626IE_52CD00_FMT: u32 = 0x0059_F105;
pub const R626IE_52CD00_FMT_BYTES: &[u8] = b"STREAM - unable to open file '%s'\n\0";
pub const R626IE_52CD00_NAME_OFFSET: u32 = 0x5C;
pub const R626IE_52CD00_FIELD360: u32 = 0x168;
pub const R626IE_52CD00_FIELD352: u32 = 0x160;
pub const R626IE_52CD00_FIELD48: u32 = 0x30;
pub const R626IE_52CD00_OPEN_CALL: u32 = 0x0055_DB00;
pub const R626IE_52CD00_INIT_CALL: u32 = 0x0052_D150;
pub const R626IE_52CD00_LOG_CALL: u32 = 0x0040_10E0;

// ---------------------------------------------------------------------------
// sub_5689D0 @ 0x005689D0: logical 64-bit right shift of (a4:a3) by a5.
// ---------------------------------------------------------------------------
pub const R626IE_5689D0_SHIFT32: u32 = 32;

// ---------------------------------------------------------------------------
// sub_572050 @ 0x00572050: entry lookup then clear bit ((entry-base-136)/100).
// ---------------------------------------------------------------------------
pub const R626IE_572050_FIELD28: u32 = 0x1C;
pub const R626IE_572050_VTABLE: u32 = 0x0C;
pub const R626IE_572050_ARG10: u32 = 0x10;
pub const R626IE_572050_BITFIELD: u32 = 0x50;
pub const R626IE_572050_ENTRY_BASE: u32 = 0x88;
pub const R626IE_572050_ENTRY_STRIDE: u32 = 100;
pub const R626IE_572050_LOOKUP: u32 = 0x0057_09C0;
pub const R626IE_572050_VTABLE_SLOT: u32 = 0x50;
pub const R626IE_572050_EBX: u32 = 0x4B;

// ---------------------------------------------------------------------------
// sub_55E170 @ 0x0055E170: 32 slots x 104 B at 9EDAF0, gate a4<=limit(+0x64).
// ---------------------------------------------------------------------------
pub const R626IE_55E170_INDEX_LIMIT: u32 = 32;
pub const R626IE_55E170_STRIDE: u32 = 104;
pub const R626IE_55E170_CS_OFFSET: u32 = 0x58;
pub const R626IE_55E170_LIMIT_OFFSET: u32 = 0x64;
pub const R626IE_55E170_DELAY_OFFSET: u32 = 0x54;
pub const R626IE_55E170_INIT_CALL: u32 = 0x0055_CEF0;
pub const R626IE_55E170_DELAY_CALL: u32 = 0x0054_69E0;
pub const R626IE_55E170_BASE_DUMP: [u32; 7] = [
    0x1BC3_0000,
    0x1BB6_0000,
    0x1BB6_0000,
    0x1BB7_0000,
    0x1BB5_0000,
    0x1BCB_0000,
    0x18FA_0000,
];
/// Per dump row 0: [present, critical-section ptr, limit(+0x64), delay(+0x54)].
pub const R626IE_55E170_ROW0_DUMP: [[u32; 4]; 7] = [
    [1, 11_799_904, 255, 3628],
    [1, 2_035_040, 255, 3472],
    [1, 2_035_040, 255, 3472],
    [1, 42_929_504, 255, 3472],
    [1, 2_035_040, 255, 3472],
    [0, 0, 0, 0],
    [1, 2_035_040, 255, 3500],
];
pub const R626IE_55E170_ROW4_DUMP: [[u32; 4]; 7] = [
    [1, 11_799_936, 255, 3608],
    [1, 2_035_072, 255, 3452],
    [1, 2_035_072, 255, 3452],
    [1, 42_929_536, 255, 3452],
    [1, 2_035_072, 255, 3452],
    [1, 11_013_504, 255, 3504],
    [1, 2_035_072, 255, 3480],
];

// ---------------------------------------------------------------------------
// Four AXPY variants (5682ED/57B471 even lanes, 568369/57B4ED odd lanes).
// ---------------------------------------------------------------------------
pub const R626IE_AXPY_BLOCK: usize = 4;
pub const R626IE_5682ED_V_OFFSET: u32 = 0;
pub const R626IE_568369_V_OFFSET: u32 = 4;
pub const R626IE_57B471_V_OFFSET: u32 = 0;
pub const R626IE_57B4ED_V_OFFSET: u32 = 4;

// ---------------------------------------------------------------------------
// sub_4F1480 @ 0x004F1480: count at +8, 8-byte records at +16, hi16 fields.
// ---------------------------------------------------------------------------
pub const R626IE_4F1480_COUNT_OFFSET: u32 = 8;
pub const R626IE_4F1480_RECORD_BASE: u32 = 16;
pub const R626IE_4F1480_RECORD_SIZE: u32 = 8;
pub const R626IE_4F1480_RECORD_OFFSET: u32 = 4;
pub const R626IE_4F1480_FIELD_A: u32 = 2;
pub const R626IE_4F1480_FIELD_B: u32 = 4;
pub const R626IE_4F1480_CALL_ARG_OFFSET: u32 = 0x13;
pub const R626IE_4F1480_CALL: u32 = 0x004F_1500;

// ---------------------------------------------------------------------------
// sub_462EB0 @ 0x00462EB0 / sub_47D240 @ 0x0047D240: four/three id allocations.
// ---------------------------------------------------------------------------
pub const R626IE_462EB0_IDS: [u32; 4] = [0x17D, 0x17C, 0x2FB, 0x2FC];
pub const R626IE_462EB0_GLOBALS: [u32; 4] = [0x0068_1DE0, 0x0068_1DE4, 0x0068_1DE8, 0x0068_1DEC];
pub const R626IE_462EB0_GLOBALS_DUMP: [[u32; 4]; 7] = [[0; 4]; 7];
pub const R626IE_462EB0_CALLBACK: u32 = 0x0046_2DA0;
pub const R626IE_462EB0_REGISTER: u32 = 0x0048_1A00;
pub const R626IE_47D240_IDS: [u32; 3] = [0x218, 0x32E, 0x2FD];
pub const R626IE_47D240_GLOBALS: [u32; 3] = [0x0068_C600, 0x0068_C60C, 0x0068_C610];
pub const R626IE_47D240_GLOBALS_DUMP: [[u32; 3]; 7] = [[0; 3]; 7];
pub const R626IE_47D240_STR_PTR: u32 = 0x007C_4B30;
pub const R626IE_47D240_STR_BYTES: &[u8] = b"River\0";
pub const R626IE_47D240_CALLBACK: u32 = 0x0047_C810;
pub const R626IE_47D240_REGISTER: u32 = 0x0048_20F0;

// ---------------------------------------------------------------------------
// sub_54E490 @ 0x0054E490: window-rect refresh, callback 5C5974 == 55AF80.
// ---------------------------------------------------------------------------
pub const R626IE_54E490_HWND_GLOBAL: u32 = 0x009E_DAA8;
pub const R626IE_54E490_HWND_DUMP: [u32; 7] = [
    0x0026_0594,
    0x00ED_0200,
    0x004F_068A,
    0x08F1_05FE,
    0x03AE_074C,
    0x027F_0CEE,
    0x0CEB_0750,
];
pub const R626IE_54E490_CALLBACK_PTR: u32 = 0x005C_5974;
pub const R626IE_54E490_CALLBACK_DUMP: [u32; 7] = [0x0055_AF80; 7];
pub const R626IE_54E490_BYTE_1121: u32 = 0x461;
pub const R626IE_54E490_HWND_FIELD: u32 = 0x458;
pub const R626IE_54E490_LEFT_FIELD: u32 = 0x468;
pub const R626IE_54E490_TOP_FIELD: u32 = 0x46C;

// ---------------------------------------------------------------------------
// sub_557C60 @ 0x00557C60: up to 10 decoded bytes, then byteswapped a3 word.
// ---------------------------------------------------------------------------
pub const R626IE_557C60_INIT_CALL: u32 = 0x0054_7C8C;
pub const R626IE_557C60_DECODE_CALL: u32 = 0x0057_04E0;
pub const R626IE_557C60_INIT_LEN: u32 = 0x14;
pub const R626IE_557C60_DIGITS: usize = 10;
pub const R626IE_557C60_MAX_BYTE: i32 = 0xFF;
pub const R626IE_557C60_TAG_OFFSET: u32 = 0xA;

// ---------------------------------------------------------------------------
// sub_5590F0 @ 0x005590F0: teardown; probe ids 9EC374 / 9EC358 (zero in dumps).
// ---------------------------------------------------------------------------
pub const R626IE_5590F0_ID_A: u32 = 0x009E_C374;
pub const R626IE_5590F0_ID_B: u32 = 0x009E_C358;
pub const R626IE_5590F0_ID_A_DUMP: [u32; 7] = [0; 7];
pub const R626IE_5590F0_ID_B_DUMP: [u32; 7] = [0; 7];
pub const R626IE_5590F0_FIELD19: u32 = 0x4C;
pub const R626IE_5590F0_FIELD10: u32 = 0x28;
pub const R626IE_5590F0_FIELD5: u32 = 0x14;
pub const R626IE_5590F0_SHUTDOWN_CALL: u32 = 0x0058_E83C;
pub const R626IE_5590F0_TICK_CALL: u32 = 0x0054_6790;
pub const R626IE_5590F0_CLOSE_CALL: u32 = 0x0058_E8EA;
pub const R626IE_5590F0_DETACH_CALL: u32 = 0x0056_DF30;
pub const R626IE_5590F0_PROBE_CALL: u32 = 0x0056_E120;
pub const R626IE_5590F0_RELEASE_CALL: u32 = 0x0054_5B30;

// ---------------------------------------------------------------------------
// sub_504720 @ 0x00504720: a4 in {0,1} writes 0x424D5144; always returns 1.
// ---------------------------------------------------------------------------
pub const R626IE_504720_FOURCC: u32 = 0x424D_5144;

// ---------------------------------------------------------------------------
// sub_506D70 @ 0x00506D70: 4-lane lerp, out = a1*(1-t) + a2*t (x87 f32).
// ---------------------------------------------------------------------------
pub const R626IE_506D70_LANES: usize = 4;
pub const R626IE_506D70_ONE_BITS: u32 = 0x3F80_0000;

// ---------------------------------------------------------------------------
// sub_575AC0 @ 0x00575AC0: modem status bit 0x80 under global critical section.
// ---------------------------------------------------------------------------
pub const R626IE_575AC0_LOCK_GLOBAL: u32 = 0x005C_79B0;
pub const R626IE_575AC0_TABLE: u32 = 0x00A1_1EB0;
pub const R626IE_575AC0_LOCK_DUMP: [u32; 7] = [0; 7];
pub const R626IE_575AC0_TABLE_DUMP: [[u32; 8]; 7] = [[0; 8]; 7];
pub const R626IE_575AC0_INIT_LOCK_CALL: u32 = 0x0055_5490;
pub const R626IE_575AC0_VALID_CALL: u32 = 0x0057_59B0;
pub const R626IE_575AC0_STATUS_MASK: u8 = 0x80;

#[cfg(test)]
mod tests {
    use super::*;

    fn model_4ebe00(
        a1: u32,
        a2: u32,
        disp: u32,
        lookup: impl FnOnce(u32, u32) -> i32,
        callback_at: impl FnOnce(u32) -> Option<u32>,
        call: impl FnOnce(u32, u32, u32) -> i32,
    ) -> i32 {
        let v6 = disp;
        let v5 = lookup(a1, v6);
        if v5 == -1 {
            return 0;
        }
        let entry = v6.wrapping_add(R626IE_4EBE00_ENTRY_STRIDE.wrapping_mul(v5 as u32));
        match callback_at(entry) {
            Some(cb) => call(entry, cb, a2),
            None => 0,
        }
    }

    fn model_57bd00(vals: &mut [f32; 16], out: &mut [u8; 16]) {
        let magic = R626IE_57BD00_MAGIC_F64;
        for i in 0..vals.len() {
            let sum = (vals[i] as f64 + magic) as f32;
            vals[i] = sum;
            let v = sum.to_bits() & R626IE_57BD00_MANTISSA_MASK;
            out[i] = if v > R626IE_57BD00_LOW_MAX && v < R626IE_57BD00_HIGH_MIN {
                if v >= R626IE_57BD00_SIGN_SPLIT {
                    0
                } else {
                    0xFF
                }
            } else {
                (((v >> 8) & 0xFF) + R626IE_57BD00_BIAS) as u8
            };
        }
    }

    fn model_4a3360(
        a1: u32,
        globals: &mut [u32; 3],
        find: &mut impl FnMut(u32, u32) -> u32,
        tag: &mut impl FnMut(u32, u32),
        scale: &mut impl FnMut(u32, u32),
        set_cb: &mut impl FnMut(u32, u32, u32),
        apply: &mut impl FnMut(u32),
        log: &mut Vec<&'static str>,
    ) -> u32 {
        globals[0] = globals[1];
        globals[1] = 0;
        globals[2] = 0;
        let z = find(a1, R626IE_4A3360_ZOOM_STR);
        log.push("tag");
        tag(z, R626IE_4A3360_ZOOM_TAG);
        log.push("scale");
        scale(z, 0);
        let g = find(a1, R626IE_4A3360_GLAM_STR);
        log.push("set_cb");
        set_cb(g, R626IE_4A3360_CALLBACK_OFFSET, R626IE_4A3360_CALLBACK);
        log.push("apply");
        apply(g);
        0
    }

    fn model_5155e0(
        a1: u32,
        checks: &mut impl FnMut(u32) -> bool,
        ticket: &mut impl FnMut() -> u32,
        find: &mut impl FnMut(u32, u32) -> u32,
        state: &mut impl FnMut() -> u32,
        early: &mut impl FnMut() -> i32,
        byte8: &mut u8,
    ) -> i32 {
        for k in R626IE_5155E0_CHECK_ARGS {
            if !checks(k) {
                return early();
            }
        }
        if ticket() == 0 {
            return 0;
        }
        let w = find(a1, R626IE_5155E0_JOIN_STR);
        if state() != 0 {
            *byte8 &= !1u8;
        } else {
            *byte8 |= 1u8;
        }
        0
    }

    fn model_572050(
        base: u32,
        entry: Option<u32>,
        field10: u32,
        bits: &mut u32,
        release: &mut impl FnMut(u32, u32, u32),
    ) -> i32 {
        if base == 0 {
            return 0;
        }
        let Some(e) = entry else {
            return 0;
        };
        let v4 = (e.wrapping_sub(base).wrapping_sub(R626IE_572050_ENTRY_BASE) as i32)
            / R626IE_572050_ENTRY_STRIDE as i32;
        release(field10, e, 0);
        *bits &= !(1u32 << ((v4 as u32) & 31));
        0
    }

    #[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
    struct LimitRow {
        present: u32,
        cs: u32,
        limit: u32,
        delay: u32,
    }

    fn model_55e170(
        index: i32,
        a3: u32,
        a4: u32,
        rows: &mut [LimitRow; 32],
        log: &mut Vec<String>,
        cb: &mut impl FnMut(u32, u32, u32) -> i32,
    ) -> i32 {
        if !(0..32).contains(&index) {
            return 0;
        }
        let idx = index as usize;
        if rows[idx].present == 0 {
            log.push(format!("init({index})"));
            rows[idx].present = 1;
        }
        log.push(format!("enter({:#x})", rows[idx].cs));
        let mut result = 0;
        if a4 <= rows[idx].limit {
            let old = rows[idx].limit;
            rows[idx].limit = a4;
            result = cb(old, a3, a4);
            rows[idx].limit = old;
            log.push(format!("delay({})", rows[idx].delay));
        }
        log.push(format!("leave({:#x})", rows[idx].cs));
        result
    }

    fn model_5682ed(v: f32, a3: &[f32; 20], a4: &mut [f32; 20], n: usize) {
        for i in 0..n {
            a4[2 * i] += a3[i] * v;
        }
    }

    fn model_57b471(v: f32, a3: &[f32; 20], a4: &mut [f32; 20], n: usize) {
        for i in 0..n {
            a4[2 * i] += a3[2 * i] * v;
        }
    }

    fn model_568369(v: f32, a3: &[f32; 20], a4: &mut [f32; 20], n: usize) {
        for i in 0..n {
            a4[2 * i + 1] += a3[i] * v;
        }
    }

    fn model_57b4ed(v: f32, a3: &[f32; 20], a4: &mut [f32; 20], n: usize) {
        for i in 0..n {
            a4[2 * i + 1] += a3[2 * i + 1] * v;
        }
    }

    fn rd_u32(buf: &[u8], off: usize) -> u32 {
        u32::from_le_bytes(buf[off..off + 4].try_into().unwrap())
    }

    fn rd_i32(buf: &[u8], off: usize) -> i32 {
        i32::from_le_bytes(buf[off..off + 4].try_into().unwrap())
    }

    fn wr_u32(buf: &mut [u8], off: usize, v: u32) {
        buf[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }

    fn model_4f1480(buf: &[u8], a2: u32, call: &mut impl FnMut(u32, u32, u32, u32)) -> i32 {
        let count = rd_u32(buf, R626IE_4F1480_COUNT_OFFSET as usize) as i32;
        let mut i = 0i32;
        while i < count {
            let rec = R626IE_4F1480_RECORD_BASE as usize
                + (i as usize) * R626IE_4F1480_RECORD_SIZE as usize;
            let off = rd_u32(buf, rec + R626IE_4F1480_RECORD_OFFSET as usize) as usize;
            let x = rd_i32(buf, off + R626IE_4F1480_FIELD_A as usize) >> 16;
            let y = rd_i32(buf, off + R626IE_4F1480_FIELD_B as usize) >> 16;
            call(
                (off + R626IE_4F1480_CALL_ARG_OFFSET as usize) as u32,
                a2,
                x as u32,
                x.wrapping_mul(y) as u32,
            );
            i += 1;
        }
        i
    }

    fn model_462eb0(
        globals: &mut [u32; 4],
        alloc: &mut impl FnMut(u32) -> u32,
        register: &mut impl FnMut(u32, u32, u32, u32, &[u32]),
    ) -> u32 {
        for i in 0..4 {
            globals[i] = alloc(R626IE_462EB0_IDS[i]);
        }
        register(
            2,
            R626IE_462EB0_GLOBALS[0],
            R626IE_462EB0_GLOBALS[2],
            2,
            &[0, 0, 0, R626IE_462EB0_CALLBACK],
        );
        0
    }

    fn model_47d240(
        globals: &mut [u32; 3],
        alloc: &mut impl FnMut(u32) -> u32,
        register: &mut impl FnMut(u32, u32, u32, u32, &[u32]),
    ) -> u32 {
        for i in 0..3 {
            globals[i] = alloc(R626IE_47D240_IDS[i]);
        }
        register(
            1,
            R626IE_47D240_GLOBALS[0],
            R626IE_47D240_GLOBALS[1],
            2,
            &[0, R626IE_47D240_STR_PTR, 10, 1, R626IE_47D240_CALLBACK, 1],
        );
        0
    }

    #[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
    struct Ui {
        flag1121: u8,
        hwnd: u32,
        left: i32,
        top: i32,
    }

    fn model_54e490(
        a1: u32,
        a2: u32,
        hwnd_global: u32,
        ui: &mut Ui,
        callback_present: bool,
        rect: &mut impl FnMut(u32) -> (i32, i32),
        c2s: &mut impl FnMut(u32, i32, i32) -> (i32, i32),
        callback: &mut impl FnMut(),
    ) -> u32 {
        if a1 == 0 || a2 != hwnd_global || ui.flag1121 != 0 {
            return 0;
        }
        let h = ui.hwnd;
        let (l, t) = rect(h);
        let (sl, st) = c2s(h, l, t);
        ui.left = sl;
        ui.top = st;
        if !callback_present {
            return 0;
        }
        callback();
        0
    }

    fn model_557c60(
        src: &[u8],
        a3: u32,
        decode: &mut impl FnMut(usize) -> (i32, usize),
        out: &mut [u8; 20],
    ) -> i32 {
        out.fill(0);
        let mut count = 0usize;
        let mut cursor = 0usize;
        if src.first().copied().unwrap_or(0) != 0 {
            loop {
                let (val, next) = decode(cursor);
                if next != cursor {
                    if val < 0 || val > R626IE_557C60_MAX_BYTE {
                        return 0;
                    }
                    out[count] = val as u8;
                }
                count += 1;
                cursor = next + 1;
                if count >= R626IE_557C60_DIGITS || src.get(cursor).copied().unwrap_or(0) == 0 {
                    break;
                }
            }
        }
        if count < R626IE_557C60_DIGITS {
            return 0;
        }
        let tag = (a3 as u16).swap_bytes();
        out[10..12].copy_from_slice(&tag.to_le_bytes());
        1
    }

    #[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
    struct Teardown {
        f19: u32,
        f10: u32,
        f5: u32,
        f5_head: u32,
    }

    fn model_5590f0(s: &mut Teardown, probe_a: bool, probe_b: bool, log: &mut Vec<String>) -> i32 {
        if probe_a {
            log.push(format!("shutdown({:#x},2)", s.f19));
            log.push("tick(1)".into());
            log.push(format!("closesocket({:#x})", s.f19));
            s.f19 = u32::MAX;
            s.f10 = 0;
            log.push(format!("detach({:#x})", R626IE_5590F0_ID_B));
        }
        if probe_b {
            if s.f5 != 0 && s.f5_head != 0 {
                log.push(format!("release({:#x})", s.f5));
                s.f5 = 0;
            }
            return 1;
        }
        0
    }

    fn model_504720(a4: u32, out: &mut u32) -> u32 {
        if a4 == 0 || a4 == 1 {
            *out = R626IE_504720_FOURCC;
        }
        1
    }

    fn model_506d70(a: &[f32; 4], b: &[f32; 4], t: f32) -> [f32; 4] {
        let v6 = 1.0f32 - t;
        let mut out = [0f32; 4];
        for i in 0..4 {
            out[i] = a[i] * v6 + b[i] * t;
        }
        out
    }

    fn model_575ac0(
        a1: u32,
        table: &[u32; 8],
        lock: &mut u32,
        valid: &mut impl FnMut(u32) -> bool,
        get: &mut impl FnMut(u32, &mut u32),
        log: &mut Vec<String>,
    ) -> bool {
        log.push("setlasterror(0)".into());
        if *lock == 0 {
            log.push("init_lock".into());
            *lock = 0x100;
        }
        log.push(format!("enter({:#x})", *lock));
        let mut result = false;
        if valid(a1) {
            let v6 = table[a1 as usize];
            let mut status = 0u32;
            get(v6 + 4, &mut status);
            result = (status as u8 & R626IE_575AC0_STATUS_MASK) != 0;
        }
        log.push(format!("leave({:#x})", *lock));
        result
    }

    #[test]
    fn r626ie_code_pins_for_all_26() {
        assert_eq!(R626IE_DUMPS.len(), 7);
        assert_eq!(R626IE_NAMES.len(), 26);
        let mut total = 0usize;
        for i in 0..26 {
            assert_eq!(
                R626IE_EAS[i],
                u32::from_str_radix(&R626IE_NAMES[i][4..], 16).unwrap()
            );
            assert_eq!(R626IE_CODE_SHA256[i].len(), 64);
            assert!(R626IE_CODE_SHA256[i]
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()));
            assert_ne!(R626IE_CODE_FNV64[i], 0);
            assert!(R626IE_CODE_SAME[i]);
            total += R626IE_SIZES[i] as usize;
        }
        assert_eq!(total, 3224);
        assert_eq!(R626IE_SIZES.iter().filter(|&&s| s == 121).count(), 3);
        assert_eq!(R626IE_SIZES.iter().filter(|&&s| s == 122).count(), 6);
        assert_eq!(R626IE_SIZES.iter().filter(|&&s| s == 123).count(), 3);
        assert_eq!(R626IE_SIZES.iter().filter(|&&s| s == 124).count(), 3);
        assert_eq!(R626IE_SIZES.iter().filter(|&&s| s == 125).count(), 2);
        assert_eq!(R626IE_SIZES.iter().filter(|&&s| s == 126).count(), 5);
        assert_eq!(R626IE_SIZES.iter().filter(|&&s| s == 127).count(), 4);
    }

    #[test]
    fn r626ie_47beb0_word_state_machine() {
        assert_eq!(R626IE_47BEB0_W174, 174);
        assert_eq!(R626IE_47BEB0_W172, 172);
        assert_eq!(R626IE_47BEB0_PRED, 0x0047_A2D0);

        fn model(pred: bool, w174: u16, w172: u16) -> i32 {
            if !pred {
                return 0;
            }
            if w174 == 4 {
                return 6;
            }
            if w174 == 3 {
                return 7;
            }
            if w172 == 4 {
                return 5;
            }
            if w172 == 3 {
                return 7;
            }
            0
        }

        let table: [(bool, u16, u16, i32); 11] = [
            (false, 4, 4, 0),
            (true, 4, 4, 6),
            (true, 4, 3, 6),
            (true, 3, 4, 7),
            (true, 3, 3, 7),
            (true, 5, 4, 5),
            (true, 2, 4, 5),
            (true, 5, 3, 7),
            (true, 2, 2, 0),
            (true, 0, 4, 5),
            (true, 0xFFFF, 3, 7),
        ];
        for &(pred, w174, w172, want) in &table {
            assert_eq!(model(pred, w174, w172), want, "{pred} {w174} {w172}");
        }
    }

    #[test]
    fn r626ie_4ebe00_vtable_slot_dispatch() {
        assert_eq!(R626IE_4EBE00_GETTER, 0x0049_17C0);
        assert_eq!(R626IE_4EBE00_STRUCT_DISP, 0x2C);
        assert_eq!(R626IE_4EBE00_LOOKUP, 0x004E_BB00);
        assert_eq!(R626IE_4EBE00_ENTRY_STRIDE, 28);
        assert_eq!(R626IE_4EBE00_ENTRY_CALLBACK, 24);

        // lookup == -1 -> 0 without touching a callback.
        let r = model_4ebe00(
            0x1111,
            0x2222,
            0x1000,
            |a1, disp| {
                assert_eq!((a1, disp), (0x1111, 0x1000));
                -1
            },
            |_| panic!("no entry for -1"),
            |_, _, _| panic!("no call for -1"),
        );
        assert_eq!(r, 0);

        // lookup == 2 -> entry at 0x1000 + 56; callback slot at +24.
        let mut lookup_seen = (0u32, 0u32);
        let r = model_4ebe00(
            0x1111,
            0x2222,
            0x1000,
            |a1, disp| {
                lookup_seen = (a1, disp);
                2
            },
            |entry| {
                assert_eq!(entry, 0x1000 + 56);
                Some(0x9999)
            },
            |entry, cb, a2| {
                assert_eq!((entry, cb, a2), (0x1000 + 56, 0x9999, 0x2222));
                0x55
            },
        );
        assert_eq!(r, 0x55);
        assert_eq!(lookup_seen, (0x1111, 0x1000));

        // Null callback slot -> 0.
        let r = model_4ebe00(
            1,
            2,
            0x1000,
            |_, _| 5,
            |entry| {
                assert_eq!(entry, 0x1000 + 5 * 28);
                None
            },
            |_, _, _| panic!("null callback must not be called"),
        );
        assert_eq!(r, 0);

        // entry stride 28 is what maps index 5 to entry.
        assert_eq!(0x1000u32 + 5 * 28, 0x1000 + 140);
    }

    #[test]
    fn r626ie_57bd00_float_magic_to_bytes() {
        assert_eq!(R626IE_57BD00_MAGIC_F64, 12_582_912.0);
        assert_eq!(R626IE_57BD00_MAGIC_BITS, 0x4168_0000_0000_0000);
        assert_eq!(R626IE_57BD00_MAGIC_F64.to_bits(), R626IE_57BD00_MAGIC_BITS);
        assert_eq!(R626IE_57BD00_MANTISSA_MASK, 0xFFFFF);
        assert_eq!(R626IE_57BD00_LOW_MAX, 0x7FFF);
        assert_eq!(R626IE_57BD00_HIGH_MIN, 0xF8000);
        assert_eq!(R626IE_57BD00_SIGN_SPLIT, 0x80000);
        assert_eq!(R626IE_57BD00_BIAS, 0x80);

        let mut vals: [f32; 16] = [
            0.0, 1.0, 256.0, 1000.0, 5000.0, 32767.0, 32768.0, 524287.0, 524288.0, -1.0, -257.0,
            -32768.0, -32769.0, 2.0, 0.5, 0.6,
        ];
        let mut out = [0u8; 16];
        model_57bd00(&mut vals, &mut out);
        assert_eq!(
            out,
            [
                0x80, 0x80, 0x81, 0x83, 0x93, 0xFF, 0xFF, 0xFF, 0x00, 0x7F, 0x7E, 0x00, 0x00, 0x80,
                0x80, 0x80
            ]
        );
        // Written-back floats carry the magic exponent and integer mantissa.
        assert_eq!(vals[0].to_bits(), 0x4B40_0000);
        assert_eq!(vals[1].to_bits(), 0x4B40_0001);
        assert_eq!(vals[9].to_bits(), 0x4B3F_FFFF);
        assert_eq!(vals[11].to_bits(), 0x4B3F_8000);
        assert_eq!(vals[12].to_bits(), 0x4B3F_7FFF);
        // 32767 is the last low-side value; 32768 and 524287 hit the special 0xFF
        // branch; 524288 and -32769 hit the special 0 branch; -32768 lands on
        // the high-side normal branch (byte 0x00).
        assert_eq!(out[5], 0xFF);
        assert_eq!(out[6], 0xFF);
        assert_eq!(out[7], 0xFF);
        assert_eq!(out[8], 0x00);
        assert_eq!(out[12], 0x00);
    }

    #[test]
    fn r626ie_445e90_445fc0_reset_slot_tables() {
        assert_eq!(R626IE_445E90_STATE, 0x0067_1184);
        assert_eq!(R626IE_445FC0_STATE, 0x0067_118C);
        assert_eq!(R626IE_445E90_FILL, 0xFF5F_5F9F);
        assert_eq!(R626IE_445E90_MARK, 0xFF1F_1F5F);
        assert_eq!(R626IE_445FC0_MARK, 0xFF2F_2F7F);
        assert_eq!(R626IE_445E90_SLOTS, 24);
        assert_eq!(R626IE_445FC0_MOD, 12);
        assert_eq!(R626IE_445E90_STATE_DUMP, [0; 7]);
        assert_eq!(R626IE_445FC0_STATE_DUMP, [0; 7]);
        assert_eq!(R626IE_445E90_FILL as i32, -10_526_817);
        assert_eq!(R626IE_445E90_MARK as i32, -14_737_569);
        assert_eq!(R626IE_445FC0_MARK as i32, -13_684_865);

        // Contiguous ring: 675FF0[25] then 676054[24]; 675FF4 == 675FF0+1.
        assert_eq!(R626IE_445_RING_BASE + 4 * 25, 0x0067_6054);
        assert_eq!(R626IE_445_RING_BASE + 4 * 1, 0x0067_5FF4);

        fn model_e90(arg: u32, state: &mut u32, buf: &mut [u32; 49]) -> u32 {
            let v1 = *state;
            if arg != 0 {
                *state = 0;
                return 1;
            }
            for i in 0..24 {
                buf[25 + i] = 0;
                buf[1 + i] = R626IE_445E90_FILL;
            }
            let v4 = v1 + 1;
            buf[v4 as usize] = R626IE_445E90_MARK;
            let v3 = v4 % 24;
            *state = v3;
            v3
        }

        fn model_f0(arg: u32, state: &mut u32, buf: &mut [u32; 49]) -> u32 {
            let v1 = *state;
            if arg != 0 {
                *state = 0;
                return 1;
            }
            for i in 0..24 {
                buf[25 + i] = 0;
            }
            buf[1 + v1 as usize] = R626IE_445FC0_MARK;
            buf[(24 - v1) as usize] = R626IE_445FC0_MARK;
            let v3 = (v1 + 1) % 12;
            *state = v3;
            v3
        }

        // Dumped state is 0 and the ring is all zero in 7/7.
        let mut buf = [0u32; 49];
        let mut state = 0u32;
        assert_eq!(model_e90(0, &mut state, &mut buf), 1);
        assert_eq!(state, 1);
        assert_eq!(buf[0], 0);
        assert_eq!(buf[1], R626IE_445E90_MARK);
        assert!(buf[2..25].iter().all(|&v| v == R626IE_445E90_FILL));
        assert!(buf[25..49].iter().all(|&v| v == 0));

        // Every starting state advances and marks its own slot.
        for start in 0..24u32 {
            let mut buf = [0u32; 49];
            let mut state = start;
            let ret = model_e90(0, &mut state, &mut buf);
            assert_eq!(ret, (start + 1) % 24);
            assert_eq!(state, ret);
            assert_eq!(buf[(start + 1) as usize], R626IE_445E90_MARK);
            assert_eq!(buf[0], 0);
        }
        // Non-zero arg only resets the state counter.
        let mut buf = [0x1111u32; 49];
        let mut state = 7u32;
        assert_eq!(model_e90(1, &mut state, &mut buf), 1);
        assert_eq!(state, 0);
        assert!(buf.iter().all(|&v| v == 0x1111));

        let mut buf = [0u32; 49];
        let mut state = 0u32;
        assert_eq!(model_f0(0, &mut state, &mut buf), 1);
        assert_eq!(state, 1);
        assert_eq!(buf[1], R626IE_445FC0_MARK);
        assert_eq!(buf[24], R626IE_445FC0_MARK);
        assert!(buf[25..49].iter().all(|&v| v == 0));
        assert_eq!(
            buf[2..24]
                .iter()
                .filter(|&&v| v == R626IE_445FC0_MARK)
                .count(),
            0
        );

        for start in 0..12u32 {
            let mut buf = [0u32; 49];
            let mut state = start;
            let ret = model_f0(0, &mut state, &mut buf);
            assert_eq!(ret, (start + 1) % 12);
            assert_eq!(state, ret);
            assert_eq!(buf[(1 + start) as usize], R626IE_445FC0_MARK);
            assert_eq!(buf[(24 - start) as usize], R626IE_445FC0_MARK);
        }
        let mut buf = [0x2222u32; 49];
        let mut state = 5u32;
        assert_eq!(model_f0(9, &mut state, &mut buf), 1);
        assert_eq!(state, 0);
        assert!(buf.iter().all(|&v| v == 0x2222));
    }

    #[test]
    fn r626ie_4923b0_scans_type3_entry() {
        assert_eq!(R626IE_4923B0_FLAG, 0x0072_93A0);
        assert_eq!(R626IE_4923B0_PTR, 0x0072_939C);
        assert_eq!(R626IE_4923B0_TABLE, 0x0068_DB34);
        assert_eq!(R626IE_4923B0_STRIDE, 280);
        assert_eq!(R626IE_4923B0_INDEX_OFF, 22);
        assert_eq!(R626IE_4923B0_RESULT_OFF, 0x58);
        assert_eq!(R626IE_4923B0_START_RAW >> 16, 41);
        assert_eq!(R626IE_4923B0_START_INDEX, 41);
        assert_eq!(R626IE_4923B0_ENTRY_WORD, 3);
        assert_eq!(R626IE_4923B0_RESULT, 52_530_401);
        assert_eq!(R626IE_4923B0_RESULT, 0x0321_8CE1);
        assert_eq!(R626IE_4923B0_FLAG_DUMP, [0, 0, 0, 0, 0, 0x68C870, 0]);
        assert_eq!(R626IE_4923B0_FLAG_DUMP[5], R626IE_4923B0_PTR_DUMP[5] - 0x60);
        assert_eq!(
            R626IE_4923B0_PTR_DUMP,
            [0x68C870, 0x68C870, 0x68C870, 0x68C870, 0x68C870, 0x68C8D0, 0x68C870]
        );

        fn model(flag: u32, start: usize, table: &[(u32, u32)]) -> u32 {
            if flag == 0 {
                return 0;
            }
            let mut i = start;
            loop {
                let (word, result) = table[i];
                if word == 0 {
                    return 0;
                }
                if word == R626IE_4923B0_ENTRY_WORD {
                    return result;
                }
                i += 1;
            }
        }

        // Dialog dump: 7293A0 != 0 and start 41 is a type-3 row.
        let mut table = vec![(1u32, 0u32); 64];
        table[41] = (3, R626IE_4923B0_RESULT);
        assert_eq!(
            model(
                R626IE_4923B0_FLAG_DUMP[5],
                R626IE_4923B0_START_INDEX,
                &table
            ),
            R626IE_4923B0_RESULT
        );
        // Other six dumps: 7293A0 == 0 -> 0.
        for d in 0..7 {
            if d != 5 {
                assert_eq!(R626IE_4923B0_FLAG_DUMP[d], 0);
                assert_eq!(
                    model(
                        R626IE_4923B0_FLAG_DUMP[d],
                        R626IE_4923B0_START_INDEX,
                        &table
                    ),
                    0
                );
            }
        }
        // Word 0 terminates; a later type-3 row is found only if reachable.
        table[41] = (0, 0);
        assert_eq!(model(1, R626IE_4923B0_START_INDEX, &table), 0);
        table[41] = (2, 0);
        table[42] = (3, 0x1234);
        assert_eq!(model(1, R626IE_4923B0_START_INDEX, &table), 0x1234);
        // Dialog result offset is 0x58 = 88 = 22 dwords into the 280-byte row.
        assert_eq!(R626IE_4923B0_RESULT_OFF, 22 * 4);
    }

    #[test]
    fn r626ie_4a3360_resets_and_creates_glam_widgets() {
        assert_eq!(R626IE_4A3360_72B980_DUMP, [0; 7]);
        assert_eq!(R626IE_4A3360_72B830_DUMP, [0; 7]);
        assert_eq!(R626IE_4A3360_72B82C_DUMP, [0; 7]);
        assert_eq!(R626IE_4A3360_ZOOM_STR, 0x0059_7D53);
        assert_eq!(R626IE_4A3360_ZOOM_BYTES, b"ZoomSlider\0");
        assert_eq!(R626IE_4A3360_GLAM_STR, 0x0059_7D5E);
        assert_eq!(R626IE_4A3360_GLAM_BYTES, b"GlamNext\0");
        assert_eq!(R626IE_4A3360_ZOOM_TAG, 0x004A_3150);
        assert_eq!(R626IE_4A3360_CALLBACK, 0x004A_32F0);
        assert_eq!(R626IE_4A3360_CALLBACK_OFFSET, 0x84);

        let mut globals = [5u32, 7, 9];
        let mut log: Vec<&'static str> = Vec::new();
        let mut find_calls = Vec::new();
        let mut tag_calls = Vec::new();
        let mut scale_calls = Vec::new();
        let mut set_cb_calls = Vec::new();
        let mut apply_calls = Vec::new();
        let r = model_4a3360(
            0x1234,
            &mut globals,
            &mut |a1, name| {
                find_calls.push((a1, name));
                if name == R626IE_4A3360_ZOOM_STR {
                    0x100
                } else {
                    0x200
                }
            },
            &mut |w, tag| tag_calls.push((w, tag)),
            &mut |w, v| scale_calls.push((w, v)),
            &mut |w, off, cb| set_cb_calls.push((w, off, cb)),
            &mut |w| apply_calls.push(w),
            &mut log,
        );
        assert_eq!(r, 0);
        assert_eq!(globals, [7, 0, 0]);
        assert_eq!(
            find_calls,
            vec![
                (0x1234, R626IE_4A3360_ZOOM_STR),
                (0x1234, R626IE_4A3360_GLAM_STR)
            ]
        );
        assert_eq!(tag_calls, vec![(0x100, R626IE_4A3360_ZOOM_TAG)]);
        assert_eq!(scale_calls, vec![(0x100, 0)]);
        assert_eq!(
            set_cb_calls,
            vec![(0x200, R626IE_4A3360_CALLBACK_OFFSET, R626IE_4A3360_CALLBACK)]
        );
        assert_eq!(apply_calls, vec![0x200]);
        assert_eq!(log, vec!["tag", "scale", "set_cb", "apply"]);
    }

    #[test]
    fn r626ie_4b67a0_status_word() {
        assert_eq!(R626IE_4B67A0_7C4D04_DUMP, [2; 7]);
        assert_eq!(R626IE_4B67A0_DWORD100, 100);
        assert_eq!(R626IE_4B67A0_WORD200, 200);
        assert_eq!(R626IE_4B67A0_BYTE260, 260);
        assert_eq!(R626IE_4B67A0_BYTE259, 259);
        assert_eq!(R626IE_4B67A0_BYTE208, 208);
        assert_eq!(R626IE_4B67A0_BYTE8, 8);
        assert_eq!(R626IE_4B67A0_BYTE8_MASK, 0x99);

        #[derive(Clone, Copy, Default)]
        struct S {
            dword100: u32,
            word200: u16,
            b260: u8,
            b259: u8,
            b208: u8,
            b8: u8,
        }
        fn model(s: &S, dword_7c4d04: u32) -> i32 {
            if s.dword100 != 0 || (s.word200 == 8 && dword_7c4d04 == 0) {
                return 0;
            }
            if s.b260 != 0 || s.b259 != 0 {
                return 2;
            }
            if s.b208 != 0 {
                return 6;
            }
            5
        }
        let base = S::default();
        assert_eq!(model(&base, 2), 5);
        assert_eq!(model(&base, 0), 5);
        let mut s = base;
        s.dword100 = 1;
        assert_eq!(model(&s, 2), 0);
        let mut s = base;
        s.word200 = 8;
        assert_eq!(model(&s, 2), 5);
        assert_eq!(model(&s, 0), 0);
        let mut s = base;
        s.b260 = 1;
        assert_eq!(model(&s, 2), 2);
        let mut s = base;
        s.b259 = 1;
        assert_eq!(model(&s, 2), 2);
        let mut s = base;
        s.b208 = 1;
        assert_eq!(model(&s, 2), 6);
        let mut s = base;
        s.b208 = 1;
        s.b259 = 1;
        assert_eq!(model(&s, 2), 2);
        let mut s = base;
        s.b8 = R626IE_4B67A0_BYTE8_MASK;
        assert_eq!(model(&s, 2), 5);
    }

    #[test]
    fn r626ie_5155e0_join_toggle() {
        assert_eq!(R626IE_5155E0_852758_DUMP, [0; 7]);
        assert_eq!(R626IE_5155E0_JOIN_STR, 0x0059_E714);
        assert_eq!(R626IE_5155E0_JOIN_BYTES, b"join\0");
        assert_eq!(R626IE_5155E0_CHECK_ARGS, [2, 3]);
        assert_eq!(R626IE_5155E0_BYTE8, 8);

        // check(2) false -> early path, check(3) not consulted.
        let mut seen = Vec::new();
        let mut checks = |k: u32| {
            seen.push(k);
            k != 2
        };
        let mut ticket = || panic!("early path must not query ticket");
        let mut find = |_: u32, _: u32| -> u32 { panic!("early path must not find widget") };
        let mut state = || 0u32;
        let mut early = || 55;
        let mut byte8 = 0u8;
        assert_eq!(
            model_5155e0(
                0x1111,
                &mut checks,
                &mut ticket,
                &mut find,
                &mut state,
                &mut early,
                &mut byte8
            ),
            55
        );
        assert_eq!(seen, vec![2]);
        assert_eq!(byte8, 0);

        // check(2) true, check(3) false -> early.
        let mut seen = Vec::new();
        let mut checks = |k: u32| {
            seen.push(k);
            k == 2
        };
        let mut ticket = || panic!("early path must not query ticket");
        let mut find = |_: u32, _: u32| -> u32 { panic!("early path must not find widget") };
        let mut state = || 0u32;
        let mut early = || 56;
        let mut byte8 = 0u8;
        assert_eq!(
            model_5155e0(
                0x1111,
                &mut checks,
                &mut ticket,
                &mut find,
                &mut state,
                &mut early,
                &mut byte8
            ),
            56
        );
        assert_eq!(seen, vec![2, 3]);
        assert_eq!(byte8, 0);

        // ticket 0 -> return 0 without finding the widget.
        let mut seen = Vec::new();
        let mut checks = |k: u32| {
            seen.push(k);
            true
        };
        let mut ticket = || 0u32;
        let mut find = |_: u32, _: u32| -> u32 { panic!("ticket 0 must not find widget") };
        let mut state = || 0u32;
        let mut early = || panic!("no early");
        let mut byte8 = 0u8;
        assert_eq!(
            model_5155e0(
                0x1111,
                &mut checks,
                &mut ticket,
                &mut find,
                &mut state,
                &mut early,
                &mut byte8
            ),
            0
        );
        assert_eq!(seen, vec![2, 3]);
        assert_eq!(byte8, 0);

        // ticket nonzero: state 0 -> set bit 0; state nonzero -> clear bit 0.
        for &(start, state_value, want) in &[
            (0u8, 0u32, 1u8),
            (0u8, 1, 0),
            (0xFE, 0, 0xFF),
            (0xFF, 1, 0xFE),
        ] {
            let mut seen = Vec::new();
            let mut checks = |k: u32| {
                seen.push(k);
                true
            };
            let mut ticket = || 0x852758u32;
            let mut find = |a1: u32, p: u32| {
                assert_eq!(a1, 0x2222);
                assert_eq!(p, R626IE_5155E0_JOIN_STR);
                0x300
            };
            let mut state = || state_value;
            let mut early = || panic!("no early");
            let mut byte8 = start;
            assert_eq!(
                model_5155e0(
                    0x2222,
                    &mut checks,
                    &mut ticket,
                    &mut find,
                    &mut state,
                    &mut early,
                    &mut byte8
                ),
                0
            );
            assert_eq!(seen, vec![2, 3]);
            assert_eq!(byte8, want);
        }
    }

    #[test]
    fn r626ie_52cd00_stream_open_result() {
        assert_eq!(R626IE_52CD00_FMT, 0x0059_F105);
        assert_eq!(
            R626IE_52CD00_FMT_BYTES,
            b"STREAM - unable to open file '%s'\n\0"
        );
        assert_eq!(R626IE_52CD00_NAME_OFFSET, 0x5C);
        assert_eq!(R626IE_52CD00_FIELD360, 0x168);
        assert_eq!(R626IE_52CD00_FIELD352, 0x160);
        assert_eq!(R626IE_52CD00_FIELD48, 0x30);

        // Success path: open(a1[0x168]) stored at a1[0x160], then init.
        let mut opened_with = Vec::new();
        let mut init_calls = Vec::new();
        let mut log_calls = Vec::new();
        let mut open = |v: u32| {
            opened_with.push(v);
            0xCAFEu32
        };
        let mut init = |h: u32, f: u32| init_calls.push((h, f));
        let mut log = |fmt: u32, name: u32| log_calls.push((fmt, name));
        let h = open(0x1234_5678);
        assert_eq!(h, 0xCAFE);
        init(h, 0x30);
        assert_eq!(opened_with, vec![0x1234_5678]);
        assert_eq!(init_calls, vec![(0xCAFE, 0x30)]);
        assert!(log_calls.is_empty());

        // Failure path: log(FMT, a1+0x5C), no init.
        let mut init_calls = Vec::new();
        let mut log_calls = Vec::new();
        let mut init = |h: u32, f: u32| init_calls.push((h, f));
        let mut log = |fmt: u32, name: u32| log_calls.push((fmt, name));
        let h = 0u32;
        if h == 0 {
            log(R626IE_52CD00_FMT, R626IE_52CD00_NAME_OFFSET);
        } else {
            init(h, 0x30);
        }
        assert!(init_calls.is_empty());
        assert_eq!(
            log_calls,
            vec![(R626IE_52CD00_FMT, R626IE_52CD00_NAME_OFFSET)]
        );
    }

    #[test]
    fn r626ie_5689d0_64bit_shift_table() {
        assert_eq!(R626IE_5689D0_SHIFT32, 32);

        fn model(lo: u32, hi: u32, n: u32) -> (u32, u32) {
            if n >= 32 {
                let s = n - 32;
                (((hi as i32) >> (s & 31)) as u32, 0)
            } else if n == 0 {
                (lo, hi)
            } else {
                ((hi << (32 - n)) | (lo >> n), hi >> n)
            }
        }

        let table: [(u32, u32, u32, u32, u32); 9] = [
            (0x89AB_CDEF, 0x0123_4567, 0, 0x89AB_CDEF, 0x0123_4567),
            (0x89AB_CDEF, 0x0123_4567, 1, 0xC4D5_E6F7, 0x0091_A2B3),
            (0x89AB_CDEF, 0x0123_4567, 8, 0x6789_ABCD, 0x0001_2345),
            (0x89AB_CDEF, 0x0123_4567, 16, 0x4567_89AB, 0x0000_0123),
            (0x89AB_CDEF, 0x0123_4567, 31, 0x0246_8ACF, 0x0000_0000),
            (0x89AB_CDEF, 0x0123_4567, 32, 0x0123_4567, 0),
            (0x89AB_CDEF, 0x0123_4567, 40, 0x0001_2345, 0),
            (0x89AB_CDEF, 0x0123_4567, 63, 0, 0),
            (0, 0x8000_0000, 40, 0xFF80_0000, 0),
        ];
        for &(lo, hi, n, want_lo, want_hi) in &table {
            assert_eq!(model(lo, hi, n), (want_lo, want_hi), "n={n}");
        }
        // Output order is [low at *a2, high at a2[1]]; a2 is also returned.
        let (lo, hi) = model(0x89AB_CDEF, 0x0123_4567, 8);
        let mut out = [0u32; 2];
        out[0] = lo;
        out[1] = hi;
        assert_eq!(out, [0x6789_ABCD, 0x0001_2345]);
        // n==0 copies both words unchanged; n>=32 zeroes the high word.
        assert_eq!(model(1, 2, 0), (1, 2));
        assert_eq!(model(1, 2, 32).1, 0);
        assert_eq!(model(1, 2, 32).0, 2);
    }

    #[test]
    fn r626ie_572050_release_entry_bit() {
        assert_eq!(R626IE_572050_FIELD28, 0x1C);
        assert_eq!(R626IE_572050_VTABLE, 0x0C);
        assert_eq!(R626IE_572050_ARG10, 0x10);
        assert_eq!(R626IE_572050_BITFIELD, 0x50);
        assert_eq!(R626IE_572050_ENTRY_BASE, 0x88);
        assert_eq!(R626IE_572050_ENTRY_STRIDE, 100);
        assert_eq!(R626IE_572050_VTABLE_SLOT, 0x50);
        assert_eq!(R626IE_572050_EBX, 0x4B);

        // base==0 -> early return 0, no lookup.
        let mut bits = 0xFFu32;
        let mut calls = Vec::new();
        assert_eq!(
            model_572050(0, Some(0), 0xABCD, &mut bits, &mut |a, b, c| calls
                .push((a, b, c))),
            0
        );
        assert_eq!(bits, 0xFF);
        assert!(calls.is_empty());

        // lookup failure -> return 0 without release.
        let mut bits = 0xFFu32;
        let mut calls = Vec::new();
        assert_eq!(
            model_572050(0x1000, None, 0xABCD, &mut bits, &mut |a, b, c| calls
                .push((a, b, c))),
            0
        );
        assert_eq!(bits, 0xFF);
        assert!(calls.is_empty());

        // entry = base + 136 + 3*100 -> v4 = 3 -> clears bit 3.
        let base = 0x1000u32;
        let entry = base + 136 + 3 * 100;
        let mut bits = 0xFFFFu32;
        let mut calls = Vec::new();
        assert_eq!(
            model_572050(base, Some(entry), 0xABCD, &mut bits, &mut |a, b, c| calls
                .push((a, b, c))),
            0
        );
        assert_eq!(bits, 0xFFF7);
        assert_eq!(calls, vec![(0xABCD, entry, 0)]);

        // entry at the base offset -> v4 = 0 -> clears bit 0.
        let mut bits = 0xFFFFu32;
        let mut calls = Vec::new();
        assert_eq!(
            model_572050(base, Some(base + 136), 0x1, &mut bits, &mut |a, b, c| calls
                .push((a, b, c))),
            0
        );
        assert_eq!(bits, 0xFFFE);
        assert_eq!(calls, vec![(0x1, base + 136, 0)]);

        // entry for v4 = 31 -> clears bit 31.
        let mut bits = 0xFFFF_FFFFu32;
        let mut calls = Vec::new();
        let e31 = base + 136 + 31 * 100;
        assert_eq!(
            model_572050(base, Some(e31), 0x2, &mut bits, &mut |a, b, c| calls
                .push((a, b, c))),
            0
        );
        assert_eq!(bits, 0x7FFF_FFFF);
        assert_eq!(calls, vec![(0x2, e31, 0)]);
    }

    #[test]
    fn r626ie_55e170_limit_window_under_lock() {
        assert_eq!(R626IE_55E170_INDEX_LIMIT, 32);
        assert_eq!(R626IE_55E170_STRIDE, 104);
        assert_eq!(R626IE_55E170_CS_OFFSET, 0x58);
        assert_eq!(R626IE_55E170_LIMIT_OFFSET, 0x64);
        assert_eq!(R626IE_55E170_DELAY_OFFSET, 0x54);
        assert_eq!(R626IE_55E170_ROW0_DUMP[5], [0, 0, 0, 0]);
        for d in 0..7 {
            assert_eq!(R626IE_55E170_ROW4_DUMP[d][0], 1);
            assert_eq!(R626IE_55E170_ROW4_DUMP[d][2], 255);
            assert_eq!(R626IE_55E170_ROW0_DUMP[d][2], if d == 5 { 0 } else { 255 });
        }

        for d in 0..7 {
            let mut rows = [LimitRow::default(); 32];
            for (idx, src) in [
                (0usize, R626IE_55E170_ROW0_DUMP[d]),
                (4usize, R626IE_55E170_ROW4_DUMP[d]),
            ] {
                rows[idx] = LimitRow {
                    present: src[0],
                    cs: src[1],
                    limit: src[2],
                    delay: src[3],
                };
            }
            let cs4 = rows[4].cs;
            let delay4 = rows[4].delay;
            let mut log = Vec::new();
            let mut cb_log = Vec::new();
            let r = model_55e170(4, 0x77, 10, &mut rows, &mut log, &mut |old, a3, a4| {
                cb_log.push((old, a3, a4));
                0x1234
            });
            assert_eq!(r, 0x1234);
            assert_eq!(cb_log, vec![(255, 0x77, 10)]);
            assert_eq!(rows[4].limit, 255);
            assert_eq!(rows[4].present, 1);
            assert_eq!(
                log,
                vec![
                    format!("enter({cs4:#x})"),
                    format!("delay({delay4})"),
                    format!("leave({cs4:#x})")
                ]
            );

            // a4 == limit passes; a4 > limit skips callback and delay.
            let mut log = Vec::new();
            let mut cb_log = Vec::new();
            let r = model_55e170(4, 1, 255, &mut rows, &mut log, &mut |old, a3, a4| {
                cb_log.push((old, a3, a4));
                7
            });
            assert_eq!(r, 7);
            assert_eq!(cb_log, vec![(255, 1, 255)]);
            let mut log = Vec::new();
            let mut cb_log = Vec::new();
            let r = model_55e170(4, 1, 256, &mut rows, &mut log, &mut |old, a3, a4| {
                cb_log.push((old, a3, a4));
                7
            });
            assert_eq!(r, 0);
            assert!(cb_log.is_empty());
            assert_eq!(
                log,
                vec![format!("enter({cs4:#x})"), format!("leave({cs4:#x})")]
            );

            // Row 0 is absent only in dialog; the init call is then logged.
            let mut log = Vec::new();
            let mut cb_log = Vec::new();
            let r = model_55e170(0, 2, 5, &mut rows, &mut log, &mut |old, a3, a4| {
                cb_log.push((old, a3, a4));
                9
            });
            assert_eq!(rows[0].present, 1);
            if d == 5 {
                assert_eq!(r, 0);
                assert!(cb_log.is_empty());
                assert_eq!(log, vec!["init(0)", "enter(0x0)", "leave(0x0)"]);
            } else {
                assert_eq!(r, 9);
                assert_eq!(cb_log, vec![(255, 2, 5)]);
                assert_eq!(log[0], format!("enter({:#x})", rows[0].cs));
            }
        }

        // Index out of range: signed jl/jg both bail.
        let mut rows = [LimitRow::default(); 32];
        let mut log = Vec::new();
        let mut cb = |_: u32, _: u32, _: u32| -> i32 { panic!("no callback out of range") };
        assert_eq!(model_55e170(-1, 0, 0, &mut rows, &mut log, &mut cb), 0);
        assert_eq!(model_55e170(32, 0, 0, &mut rows, &mut log, &mut cb), 0);
        assert!(log.is_empty());
        assert_eq!(R626IE_55E170_INDEX_LIMIT as i32, 32);
    }

    #[test]
    fn r626ie_5682ed_57b471_even_axpy() {
        assert_eq!(R626IE_5682ED_V_OFFSET, 0);
        assert_eq!(R626IE_57B471_V_OFFSET, 0);
        assert_eq!(R626IE_AXPY_BLOCK, 4);

        for n in 0..=9usize {
            let a3: [f32; 20] = core::array::from_fn(|i| (i + 1) as f32);
            let mut a4 = [0f32; 20];
            model_5682ed(2.0, &a3, &mut a4, n);
            for i in 0..n {
                assert_eq!(a4[2 * i], a3[i] * 2.0, "5682ED n={n} i={i}");
                assert_eq!(a4[2 * i + 1], 0.0, "5682ED odd lane n={n} i={i}");
            }
            for i in n..10 {
                assert_eq!(a4[2 * i], 0.0);
            }

            let mut a4 = [0f32; 20];
            model_57b471(2.0, &a3, &mut a4, n);
            for i in 0..n {
                assert_eq!(a4[2 * i], a3[2 * i] * 2.0, "57B471 n={n} i={i}");
                assert_eq!(a4[2 * i + 1], 0.0, "57B471 odd lane n={n} i={i}");
            }
            for i in n..10 {
                assert_eq!(a4[2 * i], 0.0);
            }
        }
        // Count 3 has no 4-wide block; count 4 is exactly one block; count 5
        // is one block plus one remainder item.
        let a3: [f32; 20] = core::array::from_fn(|i| (i + 1) as f32);
        let mut a4 = [0f32; 20];
        model_57b471(1.0, &a3, &mut a4, 5);
        assert_eq!(a4[0], a3[0]);
        assert_eq!(a4[2], a3[2]);
        assert_eq!(a4[4], a3[4]);
        assert_eq!(a4[6], a3[6]);
        assert_eq!(a4[8], a3[8]);
        assert_eq!(a4[10], 0.0);
    }

    #[test]
    fn r626ie_568369_57b4ed_odd_axpy() {
        assert_eq!(R626IE_568369_V_OFFSET, 4);
        assert_eq!(R626IE_57B4ED_V_OFFSET, 4);

        for n in 0..=9usize {
            let a3: [f32; 20] = core::array::from_fn(|i| (i + 1) as f32);
            let mut a4 = [0f32; 20];
            model_568369(3.0, &a3, &mut a4, n);
            for i in 0..n {
                assert_eq!(a4[2 * i + 1], a3[i] * 3.0, "568369 n={n} i={i}");
                assert_eq!(a4[2 * i], 0.0, "568369 even lane n={n} i={i}");
            }
            for i in n..10 {
                assert_eq!(a4[2 * i + 1], 0.0);
            }

            let mut a4 = [0f32; 20];
            model_57b4ed(3.0, &a3, &mut a4, n);
            for i in 0..n {
                assert_eq!(a4[2 * i + 1], a3[2 * i + 1] * 3.0, "57B4ED n={n} i={i}");
                assert_eq!(a4[2 * i], 0.0, "57B4ED even lane n={n} i={i}");
            }
            for i in n..10 {
                assert_eq!(a4[2 * i + 1], 0.0);
            }
        }
        let a3: [f32; 20] = core::array::from_fn(|i| (i + 1) as f32);
        let mut a4 = [0f32; 20];
        model_57b4ed(1.0, &a3, &mut a4, 5);
        assert_eq!(a4[1], a3[1]);
        assert_eq!(a4[3], a3[3]);
        assert_eq!(a4[5], a3[5]);
        assert_eq!(a4[7], a3[7]);
        assert_eq!(a4[9], a3[9]);
        assert_eq!(a4[11], 0.0);
    }

    #[test]
    fn r626ie_4f1480_record_loop() {
        assert_eq!(R626IE_4F1480_COUNT_OFFSET, 8);
        assert_eq!(R626IE_4F1480_RECORD_BASE, 16);
        assert_eq!(R626IE_4F1480_RECORD_SIZE, 8);
        assert_eq!(R626IE_4F1480_RECORD_OFFSET, 4);
        assert_eq!(R626IE_4F1480_FIELD_A, 2);
        assert_eq!(R626IE_4F1480_FIELD_B, 4);
        assert_eq!(R626IE_4F1480_CALL_ARG_OFFSET, 0x13);

        let mut buf = vec![0u8; 0x200];
        wr_u32(&mut buf, 8, 3);
        for &(rec, off) in &[(16usize, 0x80usize), (24, 0x90), (32, 0xA0)] {
            wr_u32(&mut buf, rec + 4, off as u32);
        }
        // The +2 read and the +4 read overlap: x is the low i16 and y the high
        // i16 of the dword at pointer+4.
        wr_u32(&mut buf, 0x80 + 4, (4u32 << 16) | 3);
        wr_u32(&mut buf, 0x90 + 4, (5u32 << 16) | 0xFFFE);
        wr_u32(&mut buf, 0xA0 + 4, (0xFFFFu32 << 16) | 7);

        let mut calls = Vec::new();
        let ret = model_4f1480(&buf, 0xDEAD_BEEF, &mut |eax, ebx, ecx, edx| {
            calls.push((eax, ebx, ecx, edx));
        });
        assert_eq!(ret, 3);
        assert_eq!(
            calls,
            vec![
                (0x80 + 0x13, 0xDEAD_BEEF, 3, 12),
                (0x90 + 0x13, 0xDEAD_BEEF, (-2i32) as u32, (-10i32) as u32),
                (0xA0 + 0x13, 0xDEAD_BEEF, 7, (-7i32) as u32),
            ]
        );

        // count 0 -> returns 0 and never calls.
        let mut empty = vec![0u8; 64];
        let mut calls = Vec::new();
        let ret = model_4f1480(&empty, 0, &mut |a, b, c, d| calls.push((a, b, c, d)));
        assert_eq!(ret, 0);
        assert!(calls.is_empty());
        empty[8] = 0;
        assert_eq!(ret, 0);
    }

    #[test]
    fn r626ie_462eb0_47d240_register_ids() {
        assert_eq!(R626IE_462EB0_IDS, [0x17D, 0x17C, 0x2FB, 0x2FC]);
        assert_eq!(R626IE_462EB0_GLOBALS_DUMP, [[0; 4]; 7]);
        assert_eq!(R626IE_47D240_IDS, [0x218, 0x32E, 0x2FD]);
        assert_eq!(R626IE_47D240_GLOBALS_DUMP, [[0; 3]; 7]);
        assert_eq!(R626IE_47D240_STR_PTR, 0x7C4B30);
        assert_eq!(R626IE_47D240_STR_BYTES, b"River\0");
        assert_eq!(R626IE_462EB0_CALLBACK, 0x0046_2DA0);
        assert_eq!(R626IE_47D240_CALLBACK, 0x0047_C810);

        let mut globals = [0u32; 4];
        let mut alloc_log = Vec::new();
        let mut reg = Vec::new();
        let r = model_462eb0(
            &mut globals,
            &mut |id| {
                alloc_log.push(id);
                0x5000_0000 + id
            },
            &mut |eax, edx, ecx, ebx, stack| reg.push((eax, edx, ecx, ebx, stack.to_vec())),
        );
        assert_eq!(r, 0);
        assert_eq!(alloc_log, R626IE_462EB0_IDS);
        assert_eq!(
            globals,
            [
                0x5000_0000 + 0x17D,
                0x5000_0000 + 0x17C,
                0x5000_0000 + 0x2FB,
                0x5000_0000 + 0x2FC
            ]
        );
        assert_eq!(
            reg,
            vec![(2, 0x0068_1DE0, 0x0068_1DE8, 2, vec![0, 0, 0, 0x0046_2DA0])]
        );

        let mut globals = [0u32; 3];
        let mut alloc_log = Vec::new();
        let mut reg = Vec::new();
        let r = model_47d240(
            &mut globals,
            &mut |id| {
                alloc_log.push(id);
                0x6000_0000 + id
            },
            &mut |eax, edx, ecx, ebx, stack| reg.push((eax, edx, ecx, ebx, stack.to_vec())),
        );
        assert_eq!(r, 0);
        assert_eq!(alloc_log, R626IE_47D240_IDS);
        assert_eq!(globals, [0x6000_0218, 0x6000_032E, 0x6000_02FD]);
        assert_eq!(
            reg,
            vec![(
                1,
                0x0068_C600,
                0x0068_C60C,
                2,
                vec![0, 0x007C_4B30, 10, 1, 0x0047_C810, 1]
            )]
        );
    }

    #[test]
    fn r626ie_54e490_client_rect_callback() {
        assert_eq!(R626IE_54E490_HWND_GLOBAL, 0x009E_DAA8);
        assert_eq!(R626IE_54E490_CALLBACK_PTR, 0x005C_5974);
        assert_eq!(R626IE_54E490_CALLBACK_DUMP, [0x0055_AF80; 7]);
        assert_eq!(R626IE_54E490_BYTE_1121, 0x461);
        assert_eq!(R626IE_54E490_HWND_FIELD, 0x458);
        assert_eq!(R626IE_54E490_LEFT_FIELD, 0x468);
        assert_eq!(R626IE_54E490_TOP_FIELD, 0x46C);

        for &h in &R626IE_54E490_HWND_DUMP {
            assert_ne!(h, 0);
            let mut ui = Ui {
                flag1121: 0,
                hwnd: 0x100,
                left: 0,
                top: 0,
            };
            let mut rect_calls = Vec::new();
            let mut c2s_calls = Vec::new();
            let mut cb_calls = 0usize;
            let r = model_54e490(
                1,
                h,
                h,
                &mut ui,
                true,
                &mut |hwnd| {
                    rect_calls.push(hwnd);
                    (10, 20)
                },
                &mut |hwnd, l, t| {
                    c2s_calls.push((hwnd, l, t));
                    (l + 100, t + 200)
                },
                &mut || cb_calls += 1,
            );
            assert_eq!(r, 0);
            assert_eq!(rect_calls, vec![0x100]);
            assert_eq!(c2s_calls, vec![(0x100, 10, 20)]);
            assert_eq!((ui.left, ui.top), (110, 220));
            assert_eq!(cb_calls, 1);

            // HWND mismatch -> no calls.
            let mut ui = Ui::default();
            let mut rect_calls = Vec::new();
            let mut cb_calls = 0usize;
            assert_eq!(
                model_54e490(
                    1,
                    h ^ 1,
                    h,
                    &mut ui,
                    true,
                    &mut |hwnd| {
                        rect_calls.push(hwnd);
                        (0, 0)
                    },
                    &mut |_, _, _| (0, 0),
                    &mut || cb_calls += 1,
                ),
                0
            );
            assert!(rect_calls.is_empty());
            assert_eq!(cb_calls, 0);

            // Null a1, flag 1121, and null callback branches.
            let mut ui = Ui::default();
            assert_eq!(
                model_54e490(
                    0,
                    h,
                    h,
                    &mut ui,
                    true,
                    &mut |_| panic!("a1==0 must not call GetClientRect"),
                    &mut |_, _, _| panic!("a1==0 must not call ClientToScreen"),
                    &mut || panic!("a1==0 must not callback"),
                ),
                0
            );
            let mut ui = Ui {
                flag1121: 1,
                ..Ui::default()
            };
            assert_eq!(
                model_54e490(
                    1,
                    h,
                    h,
                    &mut ui,
                    true,
                    &mut |_| panic!("flag must not call GetClientRect"),
                    &mut |_, _, _| panic!("flag must not call ClientToScreen"),
                    &mut || panic!("flag must not callback"),
                ),
                0
            );
            let mut ui = Ui::default();
            let mut rect_calls = Vec::new();
            let mut cb_calls = 0usize;
            assert_eq!(
                model_54e490(
                    1,
                    h,
                    h,
                    &mut ui,
                    false,
                    &mut |hwnd| {
                        rect_calls.push(hwnd);
                        (1, 2)
                    },
                    &mut |_, l, t| (l + 10, t + 20),
                    &mut || cb_calls += 1,
                ),
                0
            );
            assert_eq!(rect_calls, vec![0]);
            assert_eq!((ui.left, ui.top), (11, 22));
            assert_eq!(cb_calls, 0);
        }
    }

    #[test]
    fn r626ie_557c60_parse_ten_bytes() {
        assert_eq!(R626IE_557C60_INIT_LEN, 0x14);
        assert_eq!(R626IE_557C60_DIGITS, 10);
        assert_eq!(R626IE_557C60_MAX_BYTE, 0xFF);
        assert_eq!(R626IE_557C60_TAG_OFFSET, 0xA);

        // Tokens are single digits followed by a one-byte separator: the decode
        // call returns the pointer to the separator (end pointer) and the caller
        // resumes at end+1, mirroring sub_5704E0's (value, endptr) contract.
        let src = b"0,1,2,3,4,5,6,7,8,9\0";
        let mut out = [0u8; 20];
        let mut decode = |i: usize| (src[i] as i32, i + 1);
        let r = model_557c60(src, 0x1122_3344, &mut decode, &mut out);
        assert_eq!(r, 1);
        assert_eq!(&out[0..10], b"0123456789");
        assert_eq!(&out[10..12], &[0x33, 0x44]);
        assert_eq!(
            (0x1122_3344u32 as u16).swap_bytes().to_le_bytes(),
            [0x33, 0x44]
        );

        // Only 9 tokens -> returns 0 and does not write the tag.
        let src9 = b"0,1,2,3,4,5,6,7,8\0";
        let mut out = [0u8; 20];
        let mut decode = |i: usize| (src9[i] as i32, i + 1);
        assert_eq!(model_557c60(src9, 0x1122_3344, &mut decode, &mut out), 0);
        assert_eq!(&out[10..12], &[0, 0]);

        // Value outside 0..=0xFF aborts immediately.
        let mut out = [0u8; 20];
        let mut decode = |i: usize| {
            if i == 0 {
                (0x100, 1)
            } else {
                (src[i] as i32, i + 1)
            }
        };
        assert_eq!(model_557c60(src, 0, &mut decode, &mut out), 0);

        // Negative decoded value also aborts.
        let mut out = [0u8; 20];
        let mut decode = |i: usize| {
            if i == 0 {
                (-1, 1)
            } else {
                (src[i] as i32, i + 1)
            }
        };
        assert_eq!(model_557c60(src, 0, &mut decode, &mut out), 0);

        // A skipped pointer (next == cursor) consumes a slot but writes nothing.
        let src_skip = b"x1,2,3,4,5,6,7,8,9\0";
        let mut out = [0u8; 20];
        let mut decode = |i: usize| {
            if i == 0 {
                (0, 0)
            } else {
                (src_skip[i] as i32, i + 1)
            }
        };
        assert_eq!(
            model_557c60(src_skip, 0xAABB_CCDD, &mut decode, &mut out),
            1
        );
        assert_eq!(out[0], 0);
        assert_eq!(&out[1..10], b"123456789");
        assert_eq!(&out[10..12], &[0xCC, 0xDD]);

        // Leading zero -> loop never enters, count 0 -> 0.
        let src0 = b"\0";
        let mut out = [0u8; 20];
        let mut decode = |_: usize| panic!("zero lead must not decode");
        assert_eq!(model_557c60(src0, 0x1122_3344, &mut decode, &mut out), 0);

        // Exact boundary value 0xFF is accepted.
        let src_ff = [
            0xFFu8, b',', 1, b',', 2, b',', 3, b',', 4, b',', 5, b',', 6, b',', 7, b',', 8, b',',
            9, 0,
        ];
        let mut out = [0u8; 20];
        let mut decode = |i: usize| (src_ff[i] as i32, i + 1);
        assert_eq!(model_557c60(&src_ff, 0, &mut decode, &mut out), 1);
        assert_eq!(out[0], 0xFF);
        assert_eq!(&out[1..10], &[1, 2, 3, 4, 5, 6, 7, 8, 9]);
    }

    #[test]
    fn r626ie_5590f0_teardown_path() {
        assert_eq!(R626IE_5590F0_ID_A, 0x009E_C374);
        assert_eq!(R626IE_5590F0_ID_B, 0x009E_C358);
        assert_eq!(R626IE_5590F0_ID_A_DUMP, [0; 7]);
        assert_eq!(R626IE_5590F0_ID_B_DUMP, [0; 7]);
        assert_eq!(R626IE_5590F0_FIELD19, 0x4C);
        assert_eq!(R626IE_5590F0_FIELD10, 0x28);
        assert_eq!(R626IE_5590F0_FIELD5, 0x14);

        let mut s = Teardown {
            f19: 0x100,
            f10: 0x55,
            f5: 0x2000,
            f5_head: 1,
        };
        let mut log = Vec::new();
        assert_eq!(model_5590f0(&mut s, true, true, &mut log), 1);
        assert_eq!(
            log,
            vec![
                "shutdown(0x100,2)".to_string(),
                "tick(1)".to_string(),
                "closesocket(0x100)".to_string(),
                "detach(0x9ec358)".to_string(),
                "release(0x2000)".to_string(),
            ]
        );
        assert_eq!(s.f19, u32::MAX);
        assert_eq!(s.f10, 0);
        assert_eq!(s.f5, 0);

        // No probe -> 0, state untouched.
        let mut s = Teardown {
            f19: 0x100,
            f10: 0x55,
            f5: 0x2000,
            f5_head: 1,
        };
        let mut log = Vec::new();
        assert_eq!(model_5590f0(&mut s, false, false, &mut log), 0);
        assert!(log.is_empty());
        assert_eq!(s.f19, 0x100);
        assert_eq!(s.f10, 0x55);
        assert_eq!(s.f5, 0x2000);

        // Second probe true, first false, f5 null -> 1 without release.
        let mut s = Teardown {
            f19: 0x100,
            f10: 0x55,
            f5: 0,
            f5_head: 0,
        };
        let mut log = Vec::new();
        assert_eq!(model_5590f0(&mut s, false, true, &mut log), 1);
        assert!(log.is_empty());

        // First true, second false: teardown happens but returns 0.
        let mut s = Teardown {
            f19: 0x100,
            f10: 0x55,
            f5: 0x2000,
            f5_head: 1,
        };
        let mut log = Vec::new();
        assert_eq!(model_5590f0(&mut s, true, false, &mut log), 0);
        assert_eq!(log.len(), 4);
        assert_eq!(s.f19, u32::MAX);
        assert_eq!(s.f10, 0);
        assert_eq!(s.f5, 0x2000);

        // f5_head == 0 -> no release call, but returns 1.
        let mut s = Teardown {
            f19: 0,
            f10: 0,
            f5: 0x2000,
            f5_head: 0,
        };
        let mut log = Vec::new();
        assert_eq!(model_5590f0(&mut s, false, true, &mut log), 1);
        assert!(log.is_empty());
        assert_eq!(s.f5, 0x2000);
    }

    #[test]
    fn r626ie_504720_fourcc_reply() {
        assert_eq!(R626IE_504720_FOURCC, 0x424D_5144);
        assert_eq!(R626IE_504720_FOURCC, 1_112_363_332);
        assert_eq!(&R626IE_504720_FOURCC.to_le_bytes(), b"DQMB");

        for a4 in 0..=8u32 {
            let mut out = 0xDEAD_BEEFu32;
            let r = model_504720(a4, &mut out);
            assert_eq!(r, 1);
            if a4 == 0 || a4 == 1 {
                assert_eq!(out, R626IE_504720_FOURCC, "a4={a4}");
            } else {
                assert_eq!(out, 0xDEAD_BEEF, "a4={a4}");
            }
        }
        let mut out = 0xDEAD_BEEFu32;
        assert_eq!(model_504720(u32::MAX, &mut out), 1);
        assert_eq!(out, 0xDEAD_BEEF);
    }

    #[test]
    fn r626ie_506d70_lerp4() {
        assert_eq!(R626IE_506D70_LANES, 4);
        assert_eq!(R626IE_506D70_ONE_BITS, 1.0f32.to_bits());
        assert_eq!(R626IE_506D70_ONE_BITS, 0x3F80_0000);

        let a = [4.0f32, 8.0, 12.0, 16.0];
        let b = [8.0f32, 16.0, 24.0, 32.0];
        let table: [(f32, [f32; 4]); 4] = [
            (0.0, a),
            (0.25, [5.0, 10.0, 15.0, 20.0]),
            (0.5, [6.0, 12.0, 18.0, 24.0]),
            (1.0, b),
        ];
        for (t, want) in table {
            assert_eq!(model_506d70(&a, &b, t), want, "t={t}");
        }
        // Formula check: a[i]*(1-t) + b[i]*t with t=0.5.
        let v6 = 1.0f32 - 0.5f32;
        for i in 0..4 {
            assert_eq!(a[i] * v6 + b[i] * 0.5, model_506d70(&a, &b, 0.5)[i]);
        }
    }

    #[test]
    fn r626ie_575ac0_modem_status() {
        assert_eq!(R626IE_575AC0_LOCK_GLOBAL, 0x005C_79B0);
        assert_eq!(R626IE_575AC0_TABLE, 0x00A1_1EB0);
        assert_eq!(R626IE_575AC0_LOCK_DUMP, [0; 7]);
        assert_eq!(R626IE_575AC0_TABLE_DUMP, [[0; 8]; 7]);
        assert_eq!(R626IE_575AC0_STATUS_MASK, 0x80);

        // Dump state: lock 0 -> lazy init once, table all null.
        let mut lock = 0u32;
        let table = [0u32; 8];
        let mut log = Vec::new();
        let mut valid = |i: u32| i < 8;
        let mut get = |_: u32, _status: &mut u32| panic!("no status read for invalid port");
        let r = model_575ac0(8, &table, &mut lock, &mut valid, &mut get, &mut log);
        assert!(!r);
        assert_eq!(lock, 0x100);
        assert_eq!(
            log,
            vec![
                "setlasterror(0)".to_string(),
                "init_lock".to_string(),
                "enter(0x100)".to_string(),
                "leave(0x100)".to_string()
            ]
        );

        // Second call does not re-init.
        let mut log = Vec::new();
        let mut valid = |i: u32| i < 8;
        let mut get = |_: u32, _: &mut u32| panic!("no status read");
        let r = model_575ac0(8, &table, &mut lock, &mut valid, &mut get, &mut log);
        assert!(!r);
        assert_eq!(log[0], "setlasterror(0)");
        assert_eq!(log[1], "enter(0x100)");
        assert!(!log.iter().any(|s| s == "init_lock"));

        // Valid port -> table[a1] then handle at +4; bit 0x80 of status byte.
        for &(status, want) in &[
            (0x80u32, true),
            (0xFF, true),
            (0x7F, false),
            (0x00, false),
            (0x100, false),
        ] {
            let mut table = [0u32; 8];
            table[3] = 0x2000;
            let mut lock = 0x100u32;
            let mut log = Vec::new();
            let mut valid = |i: u32| i == 3;
            let mut get_args = Vec::new();
            let mut get = |handle: u32, out: &mut u32| {
                get_args.push(handle);
                *out = status;
            };
            let r = model_575ac0(3, &table, &mut lock, &mut valid, &mut get, &mut log);
            assert_eq!(r, want, "status={status:#x}");
            assert_eq!(get_args, vec![0x2004]);
            assert_eq!(lock, 0x100);
        }
    }
}
