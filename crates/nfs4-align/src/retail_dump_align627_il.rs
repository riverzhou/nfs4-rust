//! Round 627 Batch IL -- dump-numeric alignment of 26 functions (200..217 B, T1).
//!
//! Evidence is limited to the decompiled bodies, the disassembly of the exact
//! pinned byte ranges, and the seven sparse, ranges-mapped dumps loaded through
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`,
//! never raw VA indexing). Every one of the 26 ranges is byte-identical in 7/7
//! dumps (total 5411 bytes). All targets have `callers=0`, so the models below
//! are driven by the dumped globals, branch tables and immediates and by
//! synthetic inputs; external callees are represented by closures.
//!
//! Groups:
//! * 2 x 200 B: `54C630`/`54C700` (sin/cos frame rotations over 9 floats).
//! * 2 x 201 B: `4866B0` (name load state), `54BC40` (matrix batch + offset).
//! * 2 x 202 B: `4A12B0` (allocation + registration), `4FF4B0` (frame setup).
//! * 3 x 205 B: `442690` (car-edit menu wiring), `53D3E0` (state switch),
//!   `558FF0` (non-blocking socket send).
//! * 1 x 206 B: `418020` (reset + 6-way state dispatch).
//! * 1 x 207 B: `576B30` (item teardown with 4-try loop).
//! * 2 x 208 B: `48F930` (assists menu), `532510` (0x7e pixel-format decode).
//! * 3 x 209 B: `54E580` (key event), `57A22C`/`57BDFC` (byte/float
//!   interpolators over the same 32-bit phase accumulator).
//! * 1 x 210 B: `52E460` (stream record lookup).
//! * 1 x 211 B: `559580` (hostname -> sockaddr).
//! * 3 x 212 B: `47D5D0` (menu init), `4A11D0` (setup choice), `55DA00` (slot
//!   completion from an 11-way status table).
//! * 1 x 213 B: `557870` (unregister entry + callback).
//! * 1 x 215 B: `53D300` (event-kind switch 0/1/2).
//! * 2 x 216 B: `48B550` (10xN "Cell(i,j)" cells), `514070` (select toggles).
//! * 1 x 217 B: `4A92F0` (text layout metrics).
//!
//! Verified against the dumps only: no reference image / similarity metric is
//! consulted anywhere in this module.

#![allow(dead_code)]

pub const R627IL_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R627IL_NAMES: [&str; 26] = [
    "sub_54C630",
    "sub_54C700",
    "sub_4866B0",
    "sub_54BC40",
    "sub_4A12B0",
    "sub_4FF4B0",
    "sub_442690",
    "sub_53D3E0",
    "sub_558FF0",
    "sub_418020",
    "sub_576B30",
    "sub_48F930",
    "sub_532510",
    "sub_54E580",
    "sub_57A22C",
    "sub_57BDFC",
    "sub_52E460",
    "sub_559580",
    "sub_47D5D0",
    "sub_4A11D0",
    "sub_55DA00",
    "sub_557870",
    "sub_53D300",
    "sub_48B550",
    "sub_514070",
    "sub_4A92F0",
];

pub const R627IL_EAS: [u32; 26] = [
    0x0054C630, 0x0054C700, 0x004866B0, 0x0054BC40, 0x004A12B0, 0x004FF4B0, 0x00442690, 0x0053D3E0,
    0x00558FF0, 0x00418020, 0x00576B30, 0x0048F930, 0x00532510, 0x0054E580, 0x0057A22C, 0x0057BDFC,
    0x0052E460, 0x00559580, 0x0047D5D0, 0x004A11D0, 0x0055DA00, 0x00557870, 0x0053D300, 0x0048B550,
    0x00514070, 0x004A92F0,
];

pub const R627IL_SIZES: [u16; 26] = [
    200, 200, 201, 201, 202, 202, 205, 205, 205, 206, 207, 208, 208, 209, 209, 209, 210, 211, 212,
    212, 212, 213, 215, 216, 216, 217,
];

pub const R627IL_CODE_SHA256: [&str; 26] = [
    "b1e283673f828674f2632aef531eab2591445a23e40258833ac8bdf1bf5808e5",
    "5a5dea48d9bf4bdfa2172511fec5b10baa815316ace8c75c1f8e165167b2f354",
    "6e572b89663b557386927a777e867445b912ed1c41ae244ded0428e522f0540c",
    "ad5590dd71242b9521c9d6c7afd5a72273786b819c9ca574187e3367eda02010",
    "0eb042be0147bd08bb7aa7c55178e8b642504c2216b150aae8caeecede1a4a94",
    "538f0b1259da45b89304f474d28e7edbabbd672b758c173e137d9a10f42f4fa6",
    "afa9cb1dcdb89e7ff8ee9ce90e0c92680bd11c5b9d33beab75c052d1fab15cd7",
    "75b9ef2303f03213db6addc61d018699df2a68b71cf19f7cd158a135ffcee5a4",
    "1699aee13f428a11289df9cb1d4e0bb8df7c9829db97d0f5c54bf73b3a208d39",
    "2d24a9c07f9abb5345c99eddbb4e3cf38f6c120a7c7ab51ecc9d82543c53cd92",
    "11c396b31ac65b274046a93fafaa8bc81e3c4367d8b424ef28593327d3b8f580",
    "73c56c6aa1b1865073ec31c7960613d505a4bfdce91feb05e16923333e2a44fe",
    "4751834a2da08486f913ef9ffa7de5baa2fa0c323ec94ddc3dd181fb1d1b417b",
    "d4b74a32e4939ff689bd640f1aea0c8e6248049c055ce0c21b032851a09f30e3",
    "35bcbd5443f8b4b350e6d7630f4ebc0bd6c4248e7271567d8fd531771b4073f3",
    "35a55b02e22d0854b178f40c9e648f5e9e3c6a2d2fd129d5a7b43a7dc1323b17",
    "e2d7d57c2f53b754f6c6ad36abec615e62d372ae2cb7b07b2d80edb7529b6fea",
    "a4ea5f0e6ae1f6f06c2e730f2fdce18581feea2fdfc4d99b274684f3a0f83158",
    "6feec56867c27058f69752e25c366f8d30ccbafaf877d19970d557930dbb5480",
    "36d9ce4774c3f1ab242ae2c6695a5937020c3b93d96dbc17693cde4db94e6744",
    "ba52ed4b7c0b710e4312590ab0e4bf808e413ce487e5a9a968453c26f5bc6478",
    "cfba473115c8a77e2a03df32a6c8a82162b53d79b24782334f24e0258c1346c3",
    "2e061cf0e8cc1534497d14c7e3cbf102bb3ae79c9080a2f6b5fbd694639b2268",
    "86ce610624d2cde62a607e06959fe9564c9c7b189e4f1959c3fc8fb28f28acb6",
    "3700f597231f3045fe07b8b39a8c2c3b2c407b46beb53919553fcddc6a308fe4",
    "9f61f257f64ece77502f4703cab378a5f541d253cfaff5582ca7dd81f103de55",
];

pub const R627IL_CODE_FNV64: [u64; 26] = [
    0xCE3791BA_6370AF0D,
    0x222F8B5E_BE153B6E,
    0x40F54D06_D631C29A,
    0x05A94974_CF1C3CD1,
    0xDE16310C_4DB46AF9,
    0xFE6B4C33_5C8B9726,
    0x0909E675_124D97B2,
    0x652DFE6E_9ECB3A63,
    0x2F19E0DA_B825B4F7,
    0xBD92379B_773A080F,
    0x154CC800_0092B7CB,
    0xE058D9A3_62C21DB3,
    0xB9A1AD82_9A56DF0D,
    0xBD5C3A15_61244B12,
    0x94718D05_74FEA6AA,
    0x060BC9BB_90463B82,
    0x22EB2359_09EC5E2F,
    0x04466085_EDCDDFAA,
    0x1E8823EE_2AADDFF2,
    0xFC692F98_4C05BDB9,
    0x21F8464B_AEA4DC38,
    0xA799CE36_CA2256D2,
    0xB40B1B24_A35DA225,
    0xBBE98326_A2BD45DF,
    0xEE17885F_36BFB1D1,
    0x2B1FA539_5D93BEB3,
];

/// `code_pin(ea, size)["same"]` for each of the 26 targets: all 7/7 identical.
pub const R627IL_CODE_SAME: [bool; 26] = [true; 26];

// ---------------------------------------------------------------------------
// sub_54C630 @ 0x0054C630: 9-float frame rotation, first column layout.
// ---------------------------------------------------------------------------
pub const R627IL_54C630_SINCOS_CALL: u32 = 0x0054_7200;
pub const R627IL_54C630_STACK_BYTES: u32 = 0x2C;
pub const R627IL_54C630_ALIAS_DWORDS: u32 = 9;

// ---------------------------------------------------------------------------
// sub_54C700 @ 0x0054C700: 9-float frame rotation, second column layout.
// ---------------------------------------------------------------------------
pub const R627IL_54C700_SINCOS_CALL: u32 = 0x0054_7200;
pub const R627IL_54C700_ALIAS_DWORDS: u32 = 9;

// ---------------------------------------------------------------------------
// sub_4866B0 @ 0x004866B0: name-load state machine (a1=1 start, a1=3 cancel).
// ---------------------------------------------------------------------------
pub const R627IL_4866B0_7274B8_DUMP: [u32; 7] = [0; 7];
pub const R627IL_4866B0_7274C0_DUMP: [u32; 7] = [0; 7];
pub const R627IL_4866B0_726EC8_DUMP: [u32; 7] = [0; 7];
pub const R627IL_4866B0_726ECC_DUMP: [u32; 7] = [0; 7];
pub const R627IL_4866B0_NAME_EA: u32 = 0x005B_7640;
pub const R627IL_4866B0_NAME_BYTES: [u8; 5] = *b"name\0";
pub const R627IL_4866B0_ALLOC_HIT: u32 = 0x024D;
pub const R627IL_4866B0_ALLOC_MISS: u32 = 0x024E;
pub const R627IL_4866B0_SET_FLAG: u32 = 2;
pub const R627IL_4866B0_SET_SIZE: u32 = 0x0100;
pub const R627IL_4866B0_CALL_STATE: u32 = 0x0048_19F0;
pub const R627IL_4866B0_CALL_CANCEL: u32 = 0x0048_6910;
pub const R627IL_4866B0_CALL_ALLOC: u32 = 0x0053_0080;
pub const R627IL_4866B0_CALL_SET: u32 = 0x0048_1E40;
pub const R627IL_4866B0_PROBE_FN: u32 = 0x005B_7640;
pub const R627IL_7274B8_SLOT: u32 = 0x0072_74B8;

// ---------------------------------------------------------------------------
// sub_54BC40 @ 0x0054BC40: count * (m*a2 + a3), output stride 3*a6 floats.
// ---------------------------------------------------------------------------
pub const R627IL_54BC40_LOOP_STRIDE: u32 = 3;

// ---------------------------------------------------------------------------
// sub_4A12B0 @ 0x004A12B0: alloc/register with 4 or 2 objects.
// ---------------------------------------------------------------------------
pub const R627IL_4A12B0_GLOBAL_DUMP: [[u32; 7]; 4] = [[0; 7]; 4];
pub const R627IL_4A12B0_ALLOC_A: [u32; 4] = [0x03E2, 0x03E3, 0x02FB, 0x02FC];
pub const R627IL_4A12B0_ALLOC_B: [u32; 2] = [0x03E4, 0x032E];
pub const R627IL_4A12B0_CALL_PROBE1: u32 = 0x004F_2F80;
pub const R627IL_4A12B0_CALL_PROBE2: u32 = 0x004F_3070;
pub const R627IL_4A12B0_CALL_ALLOC: u32 = 0x0053_0080;
pub const R627IL_4A12B0_CALL_REGISTER: u32 = 0x0048_1A00;
pub const R627IL_4A12B0_CB_A: u32 = 0x004A_11D0;
pub const R627IL_4A12B0_CB_B: u32 = 0x004A_1180;
pub const R627IL_4A12B0_REGS_A: [u32; 4] = [0x0072_B6D0, 0x0072_B6D4, 0x0072_B6DC, 0x0072_B6E0];
pub const R627IL_4A12B0_REGS_B: [u32; 2] = [0x0072_B6D0, 0x0072_B6DC];

// ---------------------------------------------------------------------------
// sub_4FF4B0 @ 0x004FF4B0: setup frame + stat clamp from [a1+0x474].
// ---------------------------------------------------------------------------
pub const R627IL_4FF4B0_CALL_GET: u32 = 0x0054_70C0;
pub const R627IL_4FF4B0_CALL_RINT: u32 = 0x0054_6C28;
pub const R627IL_4FF4B0_OFF_43C: u32 = 0x043C;
pub const R627IL_4FF4B0_OFF_453: u32 = 0x0453;
pub const R627IL_4FF4B0_OFF_474: u32 = 0x0474;
pub const R627IL_4FF4B0_OFF_174: u32 = 0x0174;
pub const R627IL_4FF4B0_OFF_178: u32 = 0x0178;
pub const R627IL_4FF4B0_OFF_478: u32 = 0x0478;
pub const R627IL_4FF4B0_OFF_4E0: u32 = 0x04E0;
pub const R627IL_4FF4B0_ZERO_OFFS: [u32; 4] = [0x04E4, 0x0500, 0x0510, 0x0514];

// ---------------------------------------------------------------------------
// sub_442690 @ 0x00442690: car-edit menu item wiring.
// ---------------------------------------------------------------------------
pub const R627IL_442690_7C4BEC_DUMP: [u32; 7] = [0; 7];
pub const R627IL_442690_7C4BF4_DUMP: [u32; 7] = [0; 7];
pub const R627IL_442690_7C4B94_DUMP: [u32; 7] = [0; 7];
pub const R627IL_442690_STR_EDIT: u32 = 0x0059_2C88;
pub const R627IL_442690_STR_COLOR: u32 = 0x0059_2C92;
pub const R627IL_442690_STR_SHOWCASE: u32 = 0x0059_2CAA;
pub const R627IL_442690_STR_SELECT: u32 = 0x0059_2CB3;
pub const R627IL_442690_CB_EDIT: u32 = 0x0044_2100;
pub const R627IL_442690_CB_COLOR: u32 = 0x0044_21E0;
pub const R627IL_442690_CB_SELECT: u32 = 0x0054_1530;
pub const R627IL_442690_FLAG_OFF: u32 = 0x08;
pub const R627IL_442690_FN_OFF: u32 = 0x84;
pub const R627IL_442690_FN0_OFF: u32 = 0x10C;
pub const R627IL_442690_CALL_47EE80: u32 = 0x0047_EE80;
pub const R627IL_442690_CALL_472A50: u32 = 0x0047_2A50;
pub const R627IL_442690_CALL_4481B0: u32 = 0x0044_81B0;

// ---------------------------------------------------------------------------
// sub_53D3E0 @ 0x0053D3E0: event-kind switch and send 4E5350.
// ---------------------------------------------------------------------------
pub const R627IL_53D3E0_852960_DUMP: [u32; 7] = [0; 7];
pub const R627IL_53D3E0_852EDC_DUMP: [u32; 7] = [0; 7];
pub const R627IL_53D3E0_852EE0_DUMP: [u32; 7] = [0; 7];
pub const R627IL_53D3E0_82650C_DUMP: [u32; 7] = [1; 7];
pub const R627IL_53D3E0_82650E_DUMP: [u32; 7] = [0; 7];
pub const R627IL_53D3E0_7C4D3C_DUMP: [u32; 7] = [0; 7];
pub const R627IL_53D3E0_8AF2D0_DUMP: [u32; 7] = [
    0x091F_B108,
    0x0686_B108,
    0x0691_B108,
    0x0688_B108,
    0x0686_B108,
    0x0686_B108,
    0x067E_B108,
];
pub const R627IL_53D3E0_CALL_PRED: u32 = 0x0051_7470;
pub const R627IL_53D3E0_PRED_ARG: u32 = 5;
pub const R627IL_53D3E0_CALL_SEND: u32 = 0x004E_5350;
pub const R627IL_53D3E0_CALL_DONE: u32 = 0x0053_D190;
pub const R627IL_53D3E0_SEND_EA: u32 = 0x008A_F2D0;
pub const R627IL_53D3E0_BIT_A: u32 = 0x100;
pub const R627IL_53D3E0_BIT_B: u32 = 0x200;

// ---------------------------------------------------------------------------
// sub_558FF0 @ 0x00558FF0: non-blocking send over slot=a1[5] (+0x14).
// ---------------------------------------------------------------------------
pub const R627IL_558FF0_5C3A24_DUMP: [u32; 7] = [
    0x00B4_0FE0,
    0x001F_0FE0,
    0x001F_0FE0,
    0x028F_0FE0,
    0x001F_0FE0,
    0x00A8_0FE0,
    0x001F_0FE0,
];
pub const R627IL_558FF0_CALL_MEMCPY: u32 = 0x0054_8660;
pub const R627IL_558FF0_CALL_SEND: u32 = 0x0058_E854;
pub const R627IL_558FF0_CALL_WSAGET: u32 = 0x0058_E85A;
pub const R627IL_558FF0_IAT_ENTER: u32 = 0x0058_F4F0;
pub const R627IL_558FF0_IAT_LEAVE: u32 = 0x0058_F5D0;
pub const R627IL_558FF0_ERR_WOULDBLOCK: u32 = 0x2747;
pub const R627IL_558FF0_ERR_INPROGRESS: u32 = 0x2733;
pub const R627IL_558FF0_LEN_MASK: u32 = 0x00FF_FFFF;
pub const R627IL_558FF0_SLOT_PTR_OFF: u32 = 0x14;
pub const R627IL_558FF0_SOCK_OFF: u32 = 0x4C;
pub const R627IL_558FF0_SEND_OFF: u32 = 0x08;
pub const R627IL_558FF0_LEN_OFF: u32 = 0x06;
pub const R627IL_558FF0_HDR_OFF: u32 = 0x0C;
pub const R627IL_558FF0_BUF_OFF: u32 = 0x0E;

// ---------------------------------------------------------------------------
// sub_418020 @ 0x00418020: field reset + 6-state dispatch jump table.
// ---------------------------------------------------------------------------
pub const R627IL_418020_853B58_DUMP: [u32; 7] = [1, 0, 0, 1, 1, 0, 0];
pub const R627IL_418020_JT: [u32; 6] = [
    0x0041_80E0,
    0x0041_80AE,
    0x0041_80C2,
    0x0041_80CC,
    0x0041_80D6,
    0x0041_80B8,
];
/// `callback(state)` for state 1..=6 (default is 0x417A10, as is state 0).
pub const R627IL_418020_DISPATCH: [u32; 6] = [
    0x0041_7A10,
    0x0041_7BC0,
    0x0041_7D60,
    0x0041_7B50,
    0x0041_7AE0,
    0x0041_7DC0,
];
pub const R627IL_418020_CALL_PRE: u32 = 0x0041_76E0;
pub const R627IL_418020_CALL_MEMSET: u32 = 0x0054_6C10;
pub const R627IL_418020_CALL_RESET: u32 = 0x0052_41C0;
pub const R627IL_418020_MEMSET_EA: u32 = 0x005C_B414;
pub const R627IL_418020_MEMSET_LEN: u32 = 0x14;
pub const R627IL_418020_MASK: u16 = 0xDF7F;
pub const R627IL_418020_OFF_510: u32 = 0x510;
pub const R627IL_418020_OFF_514: u32 = 0x514;
pub const R627IL_418020_OFF_5A8: u32 = 0x5A8;
pub const R627IL_418020_OFF_5EC: u32 = 0x5EC;
pub const R627IL_418020_OFF_778: u32 = 0x778;
pub const R627IL_418020_OFF_800: u32 = 0x800;

// ---------------------------------------------------------------------------
// sub_576B30 @ 0x00576B30: 4-try item teardown, two 56E120 queue checks.
// ---------------------------------------------------------------------------
pub const R627IL_576B30_9EC358_DUMP: [u32; 7] = [0; 7];
pub const R627IL_576B30_9EC374_DUMP: [u32; 7] = [0; 7];
pub const R627IL_576B30_CALL_CHECK: u32 = 0x0056_E120;
pub const R627IL_576B30_CALL_POLL: u32 = 0x0057_65F0;
pub const R627IL_576B30_CALL_IDLE: u32 = 0x0055_21E0;
pub const R627IL_576B30_CALL_DETACH: u32 = 0x0056_DF30;
pub const R627IL_576B30_CALL_UNLOCK: u32 = 0x0055_5510;
pub const R627IL_576B30_CALL_FREE: u32 = 0x0054_5B30;
pub const R627IL_576B30_TRIES: u32 = 4;
pub const R627IL_576B30_POLL_ARG: u32 = 0xFF;

// ---------------------------------------------------------------------------
// sub_48F930 @ 0x0048F930: assists menu wiring and pursuit-mode allocation.
// ---------------------------------------------------------------------------
pub const R627IL_48F930_7C4BF4_DUMP: [u32; 7] = [0; 7];
pub const R627IL_48F930_7C4CA4_DUMP: [u32; 7] = [0; 7];
pub const R627IL_48F930_5B8078_DUMP: [u32; 7] = [0x0069_0FB4; 7];
pub const R627IL_48F930_5B8078_PATH_DUMP: [u32; 7] = [
    0x0071_6B75,
    0x0071_6B75,
    0x0071_6B75,
    0x0071_6B75,
    0x0071_6B75,
    0,
    0x0071_6B75,
];
pub const R627IL_48F930_5B7FFE_U16: u16 = 0x0019;
/// u16 table at 0x5B8000 (the dword at 0x5B7FFE>>16 lookup for idx 0..3).
pub const R627IL_48F930_TABLE: [u16; 4] = [0x00DB, 0x00DC, 0x00DD, 0x0000];
pub const R627IL_48F930_STR_OPCARS: u32 = 0x0059_7027;
pub const R627IL_48F930_STR_ASSISTS_BUTTON: u32 = 0x0059_702E;
pub const R627IL_48F930_STR_ASSISTS: u32 = 0x0059_703D;
pub const R627IL_48F930_STR_PURSUIT_B: u32 = 0x0059_7045;
pub const R627IL_48F930_STR_PURSUIT_C: u32 = 0x0059_705C;
pub const R627IL_48F930_CALL_FIND: u32 = 0x0047_EE80;
pub const R627IL_48F930_CALL_LINK: u32 = 0x0048_FA30;
pub const R627IL_48F930_CALL_ALLOC: u32 = 0x0053_0080;

// ---------------------------------------------------------------------------
// sub_532510 @ 0x00532510: 0x7E header -> 0x6D, 16-bit pixel format decode.
// ---------------------------------------------------------------------------
pub const R627IL_532510_MAGIC: u32 = 0x7E;
pub const R627IL_532510_OUT_BYTE: u8 = 0x6D;
pub const R627IL_532510_DATA_OFF: u32 = 0x10;
pub const R627IL_532510_WORD_COUNT_OFF: u32 = 0x04;
pub const R627IL_532510_WORD_COUNT_OFF2: u32 = 0x06;

// ---------------------------------------------------------------------------
// sub_54E580 @ 0x0054E580: WM_KEYDOWN-like event -> 54DD30 dispatch.
// ---------------------------------------------------------------------------
pub const R627IL_54E580_9E94D0_DUMP: [u32; 7] = [32; 7];
pub const R627IL_54E580_9E94D4_DUMP: [u32; 7] = [0; 7];
pub const R627IL_54E580_9E94D8_DUMP: [u32; 7] = [0, 0, 0, 0, 17, 28, 1];
pub const R627IL_54E580_5C4358_DUMP: [u32; 7] = [0; 7];
pub const R627IL_54E580_5C3AD0_0_DUMP: [u8; 7] = [0, 0, 0, 1, 0, 0, 0];
pub const R627IL_54E580_9EDAA8_DUMP: [u32; 7] = [
    0x0026_0594,
    0x00ED_0200,
    0x004F_068A,
    0x08F1_05FE,
    0x03AE_074C,
    0x027F_0CEE,
    0x0CEB_0750,
];
pub const R627IL_54E580_CALL_KEY: u32 = 0x0054_DD30;
pub const R627IL_54E580_CALL_MAKE: u32 = 0x0054_DF20;
pub const R627IL_54E580_SEEN_EA: u32 = 0x005C_3AD0;
pub const R627IL_54E580_IDX_MASK: u32 = 0x7F;
pub const R627IL_54E580_COUNT_MASK: u32 = 0xFFFF;
pub const R627IL_54E580_FLAG_BIT: u32 = 0x0100_0000;

// ---------------------------------------------------------------------------
// sub_57A22C @ 0x0057A22C: byte-sample linear interpolation (32-bit phase).
// ---------------------------------------------------------------------------
pub const R627IL_57A22C_CALL_DECODE: u32 = 0x0058_2970;
pub const R627IL_57A22C_FLAG_OFF: u32 = 0x0F;
pub const R627IL_57A22C_PREV_OFF: u32 = 0x0D;
pub const R627IL_57A22C_NEXT_OFF: u32 = 0x10;
pub const R627IL_57A22C_ONE: u32 = 0xFFFF;

// ---------------------------------------------------------------------------
// sub_57BDFC @ 0x0057BDFC: float-sample linear interpolation (same phase).
// ---------------------------------------------------------------------------
pub const R627IL_57BDFC_CALL_DECODE: u32 = 0x0058_2C40;
pub const R627IL_57BDFC_FLAG_OFF: u32 = 0x15;
pub const R627IL_57BDFC_PREV_OFF: u32 = 0x10;
pub const R627IL_57BDFC_NEXT_OFF: u32 = 0x16;
pub const R627IL_57BDFC_SCALE_EA: u32 = 0x005A_B434;
pub const R627IL_57AB434_BITS: u64 = 0x3EEF_FF93_8D54_D68B;
pub const R627IL_57AB434_DUMP: [u64; 7] = [R627IL_57AB434_BITS; 7];

// ---------------------------------------------------------------------------
// sub_52E460 @ 0x0052E460: stream record lookup over a linked list.
// ---------------------------------------------------------------------------
pub const R627IL_52E460_STR_INVALID: u32 = 0x0059_F6D7;
pub const R627IL_52E460_CALL_LOOKUP: u32 = 0x0052_C700;
pub const R627IL_52E460_CALL_ERR: u32 = 0x0040_10E0;
pub const R627IL_52E460_CALL_PRED: u32 = 0x0052_C760;
pub const R627IL_52E460_CS_ENTER_IAT: u32 = 0x0058_F4F0;
pub const R627IL_52E460_CS_LEAVE_IAT: u32 = 0x0058_F5D0;
pub const R627IL_52E460_OFF_V5_8: u32 = 0x08;
pub const R627IL_52E460_OFF_V5_12: u32 = 0x0C;
pub const R627IL_52E460_OFF_V3_LOCK: u32 = 0x04;
pub const R627IL_52E460_OFF_V3_HEAD: u32 = 0x4C;
pub const R627IL_52E460_OFF_V3_INIT: u32 = 0x40;
pub const R627IL_52E460_OFF_NODE_NEXT: u32 = 0x0C;
pub const R627IL_52E460_OFF_NODE_TAG: u32 = 0x04;
pub const R627IL_52E460_OFF_NODE_VAL: u32 = 0x124;

// ---------------------------------------------------------------------------
// sub_559580 @ 0x00559580: hostname -> (AF_INET, port, addr) sockaddr.
// ---------------------------------------------------------------------------
pub const R627IL_559580_CALL_INET_ADDR: u32 = 0x0058_E82A;
pub const R627IL_559580_CALL_ZERO: u32 = 0x0054_7C8C;
pub const R627IL_559580_CALL_GETHOST: u32 = 0x0058_E824;
pub const R627IL_559580_CALL_MEMCPY: u32 = 0x0054_8660;
pub const R627IL_559580_CALL_HTONS: u32 = 0x0058_E88A;
pub const R627IL_559580_SOCKADDR_LEN: u32 = 0x14;
pub const R627IL_559580_AF_INET: u16 = 2;
pub const R627IL_559580_DOT: u8 = 0x2E;
pub const R627IL_559580_MAX_ADDR: u32 = 4;

// ---------------------------------------------------------------------------
// sub_47D5D0 @ 0x0047D5D0: player-name menu init.
// ---------------------------------------------------------------------------
pub const R627IL_47D5D0_7C4D40_DUMP: [u32; 7] = [0; 7];
pub const R627IL_47D5D0_7C4BF4_DUMP: [u32; 7] = [0; 7];
pub const R627IL_47D5D0_68C810_DUMP: [u32; 7] = [0; 7];
pub const R627IL_47D5D0_68C80C_DUMP: [u32; 7] = [0; 7];
pub const R627IL_47D5D0_82651C_DUMP: [u32; 7] = [0; 7];
/// dump 0x5B3860..+0x10 is eight u16 0x0001 in 7/7 (and word 0x5B3862 == 1).
pub const R627IL_47D5D0_5B3860_WORDS_DUMP: [u16; 8] = [1; 8];
pub const R627IL_47D5D0_5B3862_DUMP: [u16; 7] = [1; 7];
pub const R627IL_47D5D0_7C4B30_STR: &[u8; 5] = b"River";
pub const R627IL_47D5D0_7C4B30_U32: u32 = 0x6576_6952;
pub const R627IL_47D5D0_STR_PLAYER: u32 = 0x0059_4962;
pub const R627IL_47D5D0_STR_SHOWPLAYER: u32 = 0x0059_4972;
pub const R627IL_47D5D0_STR_ESCAPE: u32 = 0x0059_4983;
pub const R627IL_47D5D0_CB_PLAYER: u32 = 0x0048_F8D0;
pub const R627IL_47D5D0_CB_ESCAPE: u32 = 0x0047_D2F0;
pub const R627IL_47D5D0_CALL_FILL: u32 = 0x0054_6C10;
pub const R627IL_47D5D0_FILL_EA: u32 = 0x005B_3860;
pub const R627IL_47D5D0_FILL_BYTE: u32 = 1;
pub const R627IL_47D5D0_FILL_LEN: u32 = 0x10;
pub const R627IL_47D5D0_CALL_47D4C0: u32 = 0x0047_D4C0;
pub const R627IL_47D5D0_CALL_47D370: u32 = 0x0047_D370;
pub const R627IL_47D5D0_CALL_45F2B0: u32 = 0x0045_F2B0;
pub const R627IL_47D5D0_CALL_FIND: u32 = 0x0047_EE80;
pub const R627IL_47D5D0_OFF_FLAG: u32 = 0x08;
pub const R627IL_47D5D0_OFF_FN: u32 = 0x84;
pub const R627IL_47D5D0_OFF_SHOW: u32 = 0x58;

// ---------------------------------------------------------------------------
// sub_4A11D0 @ 0x004A11D0: a1 == 3 -> (1, 2); a1 == 1 -> "Setup"/"rnetlog".
// ---------------------------------------------------------------------------
pub const R627IL_4A11D0_825820_DUMP: [u32; 7] = [0; 7];
pub const R627IL_4A11D0_STR_SETUP: u32 = 0x0059_7AB8;
pub const R627IL_4A11D0_STR_RNETLOG: u32 = 0x0059_7ABE;
pub const R627IL_4A11D0_CALL_VERSION: u32 = 0x0048_19F0;
pub const R627IL_4A11D0_CALL_QS: u32 = 0x0049_2550;
pub const R627IL_4A11D0_CALL_CMP: u32 = 0x0054_7580;
pub const R627IL_4A11D0_MODE_SETUP: u32 = 1;
pub const R627IL_4A11D0_MODE_RNETLOG: u32 = 3;
pub const R627IL_4A11D0_MODE_OTHER: u32 = 2;
pub const R627IL_4A11D0_RET_AGAIN: u32 = 10;
pub const R627IL_4A11D0_RET_DONE: u32 = 2;
pub const R627IL_4A11D0_OFF_TOPIC: u32 = 0x14;

// ---------------------------------------------------------------------------
// sub_55DA00 @ 0x0055DA00: slot completion driven by record+8 status table.
// ---------------------------------------------------------------------------
pub const R627IL_55DA00_9EDAF0_DUMP: [u32; 7] = [
    0x1BC3_0000,
    0x1BB6_0000,
    0x1BB6_0000,
    0x1BB7_0000,
    0x1BB5_0000,
    0x1BCB_0000,
    0x18FA_0000,
];
pub const R627IL_55DA00_SLOT0_DUMP: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
pub const R627IL_55DA00_SLOT6_DUMP: [u32; 7] = [0; 7];
pub const R627IL_55DA00_SLOT8_DUMP: [u32; 7] = [3, 3, 3, 3, 3, 0, 3];
pub const R627IL_55DA00_SLOT15_DUMP: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
pub const R627IL_55DA00_STRIDE: u32 = 104;
pub const R627IL_55DA00_MASK: u32 = 0x1F;
pub const R627IL_55DA00_JT: [u32; 11] = [
    0x0055_DA58,
    0x0055_DA96,
    0x0055_DAAF,
    0x0055_DAAF,
    0x0055_DA58,
    0x0055_DA96,
    0x0055_DA58,
    0x0055_DA96,
    0x0055_DA58,
    0x0055_DA58,
    0x0055_DA96,
];
pub const R627IL_55DA00_LABEL6: u32 = 0x0055_DA58;
pub const R627IL_55DA00_GSKIP: u32 = 0x0055_DA96;
pub const R627IL_55DA00_GMATCH: u32 = 0x0055_DAAF;
pub const R627IL_55DA00_CALL_FIND: u32 = 0x0055_D240;
pub const R627IL_55DA00_CALL_LOCK: u32 = 0x0056_E610;
pub const R627IL_55DA00_CALL_UNLOCK: u32 = 0x0056_E630;
pub const R627IL_55DA00_CALL_CHECK: u32 = 0x0056_E120;
pub const R627IL_55DA00_CALL_REMOVE: u32 = 0x0056_DF30;
pub const R627IL_55DA00_CALL_EQUAL: u32 = 0x0056_7C00;
pub const R627IL_55DA00_FLAG2: u8 = 2;
pub const R627IL_55DA00_FLAG8: u8 = 8;

// ---------------------------------------------------------------------------
// sub_557870 @ 0x00557870: unregister table entry + callback.
// ---------------------------------------------------------------------------
pub const R627IL_557870_5C579C_DUMP: [u32; 7] = [0; 7];
pub const R627IL_557870_5C57A0_DUMP: [u32; 7] = [0; 7];
pub const R627IL_557870_TABLE_DUMP: [[u32; 7]; 4] = [[0; 7]; 4];
pub const R627IL_557870_CALL_MEMMOVE: u32 = 0x0054_8660;
pub const R627IL_557870_IAT_ENTER: u32 = 0x0058_F4F0;
pub const R627IL_557870_IAT_LEAVE: u32 = 0x0058_F5D0;
pub const R627IL_557870_OFF_LINK: u32 = 0x50;
pub const R627IL_557870_OFF_LIVE: u32 = 0x10;
pub const R627IL_557870_OFF_REFS: u32 = 0xB0;
pub const R627IL_557870_OFF_SLOT: u32 = 0x4C;
pub const R627IL_557870_OFF_VT: u32 = 0x0C;
pub const R627IL_557870_OFF_CB: u32 = 0x58;
pub const R627IL_557870_ENTRY_STRIDE: u32 = 0x20;
pub const R627IL_557870_TABLE_EA: u32 = 0x009E_C390;
pub const R627IL_557870_COUNT_EA: u32 = 0x005C_57A0;

// ---------------------------------------------------------------------------
// sub_53D300 @ 0x0053D300: cdecl args at [ebp+0x14] (a2) / [ebp+0x18] (a3).
// ---------------------------------------------------------------------------
pub const R627IL_53D300_852960_DUMP: [u32; 7] = [0; 7];
pub const R627IL_53D300_CALL_PRE: u32 = 0x0053_C8F0;
pub const R627IL_53D300_CALL_ZERO: u32 = 0x0054_7C8C;
pub const R627IL_53D300_CALL_COPY: u32 = 0x0054_8660;
pub const R627IL_53D300_CALL_DONE: u32 = 0x0053_D190;
pub const R627IL_53D300_CALL_R910: u32 = 0x0053_C910;
pub const R627IL_53D300_CALL_R360: u32 = 0x0051_7360;
pub const R627IL_53D300_CALL_RCA20: u32 = 0x0053_CA20;
pub const R627IL_53D300_CALL_RD060: u32 = 0x0053_D060;
pub const R627IL_53D300_CALL_RC960: u32 = 0x0053_C960;
pub const R627IL_53D300_ZERO_LEN: u32 = 0x78;
pub const R627IL_53D300_COPY_LEN: u32 = 0x68;
pub const R627IL_53D300_EVENT_ARG: u32 = 15;
pub const R627IL_53D300_OFF_64: u32 = 0x64;
pub const R627IL_53D300_OFF_SUB: u32 = 0x24;

// ---------------------------------------------------------------------------
// sub_48B550 @ 0x0048B550: 10 rows x N "Cell(i,j)" labels.
// ---------------------------------------------------------------------------
pub const R627IL_48B550_STR_CELL: u32 = 0x0059_6673;
pub const R627IL_48B550_STR_EMPTY: u32 = 0x0059_667F;
pub const R627IL_48B550_CALL_INIT: u32 = 0x0048_9690;
pub const R627IL_48B550_CALL_ROW: u32 = 0x0048_9410;
pub const R627IL_48B550_CALL_COUNT: u32 = 0x0048_7C70;
pub const R627IL_48B550_CALL_SPRINTF: u32 = 0x0054_5E80;
pub const R627IL_48B550_CALL_ALLOC: u32 = 0x0054_5990;
pub const R627IL_48B550_CALL_SET: u32 = 0x0048_9130;
pub const R627IL_48B550_ROWS: u32 = 10;
pub const R627IL_48B550_BUF_BYTES: u32 = 0x3C;

// ---------------------------------------------------------------------------
// sub_514070 @ 0x00514070: select/delete/create item toggles.
// ---------------------------------------------------------------------------
pub const R627IL_514070_8526B0_DUMP: [u32; 7] = [0; 7];
pub const R627IL_514070_STR_SELECT0: u32 = 0x0059_E5BF;
pub const R627IL_514070_STR_DELETE0: u32 = 0x0059_E5C6;
pub const R627IL_514070_STR_SELECT1: u32 = 0x0059_E5CD;
pub const R627IL_514070_STR_DELETE1: u32 = 0x0059_E5D4;
pub const R627IL_514070_STR_CREATE: u32 = 0x0059_E5DB;
pub const R627IL_514070_CALL_TEST: u32 = 0x004E_5560;
pub const R627IL_514070_CALL_COUNT: u32 = 0x004E_5530;
pub const R627IL_514070_CALL_FIND: u32 = 0x0047_EE80;
pub const R627IL_514070_CREATE_MIN: u32 = 9;
pub const R627IL_514070_FLAG_OFF: u32 = 0x08;

// ---------------------------------------------------------------------------
// sub_4A92F0 @ 0x004A92F0: text layout metric fields (+0x28,+0x26,+0x2c,+0x2a).
// ---------------------------------------------------------------------------
pub const R627IL_4A92F0_CALL_METRIC: u32 = 0x0049_F240;
pub const R627IL_4A92F0_CALL_SPRINTF: u32 = 0x0054_5E80;
pub const R627IL_4A92F0_FMT_INT: u32 = 0x0059_80B5;
pub const R627IL_4A92F0_OFF_FLAG5E: u32 = 0x5E;
pub const R627IL_4A92F0_OFF_FONT: u32 = 0x58;
pub const R627IL_4A92F0_OFF_0C: u32 = 0x0C;
pub const R627IL_4A92F0_OFF_0E: u32 = 0x0E;
pub const R627IL_4A92F0_OFF_28: u32 = 0x28;
pub const R627IL_4A92F0_OFF_26: u32 = 0x26;
pub const R627IL_4A92F0_OFF_2C: u32 = 0x2C;
pub const R627IL_4A92F0_OFF_2A: u32 = 0x2A;
pub const R627IL_4A92F0_OFF_TEXT: u32 = 0x6C;
pub const R627IL_4A92F0_OFF_BUF5C: u32 = 0x5C;
pub const R627IL_4A92F0_OFF_BUF74: u32 = 0x74;
pub const R627IL_4A92F0_CONST_10: i32 = 10;
pub const R627IL_4A92F0_CONST_14: u16 = 20;

mod tests {
    use super::*;

    fn put_u32(b: &mut [u8], o: usize, v: u32) {
        b[o..o + 4].copy_from_slice(&v.to_le_bytes());
    }
    fn get_u32(b: &[u8], o: usize) -> u32 {
        u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
    }
    fn put_f32(b: &mut [u8], o: usize, v: f32) {
        b[o..o + 4].copy_from_slice(&v.to_le_bytes());
    }
    fn get_f32(b: &[u8], o: usize) -> f32 {
        f32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
    }

    #[test]
    fn r627il_code_pins_for_all_26() {
        assert_eq!(R627IL_DUMPS.len(), 7);
        assert_eq!(R627IL_NAMES.len(), 26);
        let mut total = 0usize;
        for i in 0..26 {
            assert_eq!(
                R627IL_EAS[i],
                u32::from_str_radix(&R627IL_NAMES[i][4..], 16).unwrap()
            );
            assert_eq!(R627IL_CODE_SHA256[i].len(), 64);
            assert!(R627IL_CODE_SHA256[i].bytes().all(|b| b.is_ascii_hexdigit()));
            assert!(R627IL_CODE_SHA256[i]
                .bytes()
                .all(|b| !b.is_ascii_uppercase()));
            assert_ne!(R627IL_CODE_FNV64[i], 0);
            assert!(R627IL_CODE_SAME[i]);
            total += R627IL_SIZES[i] as usize;
        }
        assert_eq!(total, 5411);
        for (size, count) in [
            (200u16, 2usize),
            (201, 2),
            (202, 2),
            (205, 3),
            (206, 1),
            (207, 1),
            (208, 2),
            (209, 3),
            (210, 1),
            (211, 1),
            (212, 3),
            (213, 1),
            (215, 1),
            (216, 2),
            (217, 1),
        ] {
            assert_eq!(R627IL_SIZES.iter().filter(|&&s| s == size).count(), count);
        }
    }

    // -- 54C630 --------------------------------------------------------------
    #[test]
    fn r627il_54c630_rotation_alias() {
        fn model(a: &[f32; 9], c: f32, s: f32) -> [f32; 9] {
            [
                a[6] * s + a[0] * c,
                a[1] * c + a[7] * s,
                a[2] * c + a[8] * s,
                a[3],
                a[4],
                a[5],
                a[0] * s - a[6] * c,
                a[1] * s - a[7] * c,
                a[2] * s - a[8] * c,
            ]
        }
        let a = [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0];
        let got = model(&a, 0.8, 0.6);
        let want = [5.0f32, 6.4, 7.8, 4.0, 5.0, 6.0, -5.0, -5.2, -5.4];
        for i in 0..9 {
            assert!(
                (got[i] - want[i]).abs() < 1e-4,
                "i={i} got={} want={}",
                got[i],
                want[i]
            );
        }
        // c = 1, s = 0 is the identity; c = 0, s = 1 swaps the two triples.
        assert_eq!(
            model(&a, 1.0, 0.0),
            [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, -7.0, -8.0, -9.0]
        );
        assert_eq!(
            model(&a, 0.0, 1.0),
            [7.0, 8.0, 9.0, 4.0, 5.0, 6.0, 1.0, 2.0, 3.0]
        );
        // a1 == a3: the 9 dwords are copied to the stack temp before use.
        let mut buf = a;
        let tmp = buf;
        buf = model(&tmp, 0.8, 0.6);
        assert_eq!(buf, got);
        assert_eq!(R627IL_54C630_ALIAS_DWORDS, 9);
        assert_eq!(R627IL_54C630_STACK_BYTES, 0x2C);
        assert_eq!(R627IL_54C630_SINCOS_CALL, 0x0054_7200);
    }

    // -- 54C700 --------------------------------------------------------------
    #[test]
    fn r627il_54c700_rotation_alias() {
        fn model(a: &[f32; 9], c: f32, s: f32) -> [f32; 9] {
            [
                a[0] * c - a[3] * s,
                a[1] * c - a[4] * s,
                a[2] * c - a[5] * s,
                a[3] * c + a[0] * s,
                a[4] * c + a[1] * s,
                a[5] * c + a[2] * s,
                a[6],
                a[7],
                a[8],
            ]
        }
        let a = [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0];
        let got = model(&a, 0.8, 0.6);
        let want = [-1.6f32, -1.4, -1.2, 3.8, 5.2, 6.6, 7.0, 8.0, 9.0];
        for i in 0..9 {
            assert!(
                (got[i] - want[i]).abs() < 1e-4,
                "i={i} got={} want={}",
                got[i],
                want[i]
            );
        }
        assert_eq!(model(&a, 1.0, 0.0), a);
        assert_eq!(
            model(&a, 0.0, 1.0),
            [-4.0, -5.0, -6.0, 1.0, 2.0, 3.0, 7.0, 8.0, 9.0]
        );
        let mut buf = a;
        let tmp = buf;
        buf = model(&tmp, 0.8, 0.6);
        assert_eq!(buf, got);
        assert_eq!(R627IL_54C700_ALIAS_DWORDS, 9);
        assert_eq!(R627IL_54C700_SINCOS_CALL, 0x0054_7200);
    }

    // -- 4866B0 --------------------------------------------------------------
    #[test]
    fn r627il_4866b0_load_name() {
        assert_eq!(R627IL_4866B0_7274B8_DUMP, [0u32; 7]);
        assert_eq!(R627IL_4866B0_7274C0_DUMP, [0u32; 7]);
        assert_eq!(R627IL_4866B0_726EC8_DUMP, [0u32; 7]);
        assert_eq!(R627IL_4866B0_726ECC_DUMP, [0u32; 7]);
        assert_eq!(R627IL_4866B0_NAME_EA, 0x005B_7640);
        assert_eq!(&R627IL_4866B0_NAME_BYTES, b"name\0");
        assert_eq!(
            ((R627IL_7274B8_SLOT & 0xFFFF) as u16).to_le_bytes(),
            [0xB8, 0x74]
        );

        #[derive(Default)]
        struct M {
            cancel: u32,
            alloc: u32,
            set: Vec<(u32, u32)>,
            alloc_size: u32,
            g_c8: u32,
            g_cc: u32,
            buf: u8,
        }
        fn model(a1: i32, v8: i32, probe: u32, m: &mut M) -> i32 {
            m.buf = 0;
            if a1 == 3 {
                m.cancel += 1;
                m.buf = 0;
                return 0;
            }
            if a1 != 1 {
                return 0;
            }
            if v8 > 0 {
                if v8 != 1 {
                    return 0;
                }
                m.cancel += 1;
                m.buf = 0;
                return 0;
            }
            let sz = if probe != 0 {
                R627IL_4866B0_ALLOC_HIT
            } else {
                R627IL_4866B0_ALLOC_MISS
            };
            m.g_c8 = R627IL_4866B0_NAME_EA;
            m.alloc += 1;
            m.alloc_size = sz;
            m.g_cc = 0xA000_0000 | sz;
            m.set.push((R627IL_4866B0_SET_FLAG, R627IL_4866B0_SET_SIZE));
            m.buf = 0;
            0
        }
        // a1 == 3 -> 486910, *a2 = 0, 0.
        let mut m = M::default();
        assert_eq!(model(3, 0, 0, &mut m), 0);
        assert_eq!((m.cancel, m.alloc, m.buf), (1, 0, 0));
        // a1 == 1, v8 == 1 -> cancel path.
        let mut m = M::default();
        assert_eq!(model(1, 1, 0, &mut m), 0);
        assert_eq!((m.cancel, m.alloc, m.buf), (1, 0, 0));
        // a1 == 1, v8 > 1 -> return 0, no cancel.
        let mut m = M::default();
        assert_eq!(model(1, 2, 0, &mut m), 0);
        assert_eq!((m.cancel, m.alloc), (0, 0));
        // Other a1 -> return 0, nothing.
        let mut m = M::default();
        assert_eq!(model(2, 0, 1, &mut m), 0);
        assert_eq!((m.cancel, m.alloc, m.buf), (0, 0, 0));
        // a1 == 1, v8 == 0: probe hit / miss choose 0x24d / 0x24e.
        let mut m = M::default();
        assert_eq!(model(1, 0, 1, &mut m), 0);
        assert_eq!(m.alloc_size, 0x024D);
        assert_eq!(m.g_c8, 0x005B_7640);
        assert_eq!(m.g_cc & 0xFFFF, 0x024D);
        assert_eq!(m.set, vec![(2, 0x100)]);
        assert_eq!(m.buf, 0);
        let mut m = M::default();
        assert_eq!(model(1, 0, 0, &mut m), 0);
        assert_eq!(m.alloc_size, 0x024E);
        assert_eq!(m.alloc, 1);
    }

    // -- 54BC40 --------------------------------------------------------------
    #[test]
    fn r627il_54bc40_matrix_batch() {
        assert_eq!(R627IL_54BC40_LOOP_STRIDE, 3);
        fn model(n: i32, src: &[f32], m: &[f32; 9], t: &[f32; 3], a6: usize, dst: &mut [f32]) {
            let mut a2 = 0usize;
            let mut a5 = 0usize;
            let mut left = n;
            while left > 0 {
                dst[a5] = src[a2] * m[0] + src[a2 + 1] * m[3] + src[a2 + 2] * m[6] + t[0];
                dst[a5 + 1] = src[a2] * m[1] + src[a2 + 1] * m[4] + src[a2 + 2] * m[7] + t[1];
                dst[a5 + 2] = src[a2] * m[2] + src[a2 + 1] * m[5] + src[a2 + 2] * m[8] + t[2];
                a2 += 3;
                a5 += 3 * a6;
                left -= 1;
            }
        }
        let src = [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0];
        let m = [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0];
        let t = [0.5f32, 0.0, 0.0];
        let mut dst = [0.0f32; 12];
        model(2, &src, &m, &t, 2, &mut dst);
        assert_eq!(
            dst,
            [30.5, 36.0, 42.0, 0.0, 0.0, 0.0, 66.5, 81.0, 96.0, 0.0, 0.0, 0.0]
        );
        // Identity matrix, stride 1 writes contiguous triples.
        let id = [1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let mut dst = [0.0f32; 6];
        model(2, &src, &id, &t, 1, &mut dst);
        assert_eq!(dst, [1.5, 2.0, 3.0, 4.5, 5.0, 6.0]);
        // n <= 0 writes nothing.
        let mut dst = [7.0f32; 6];
        model(0, &src, &m, &t, 1, &mut dst);
        assert_eq!(dst, [7.0f32; 6]);
    }

    // -- 4A12B0 --------------------------------------------------------------
    #[test]
    fn r627il_4a12b0_alloc_register() {
        assert_eq!(R627IL_4A12B0_GLOBAL_DUMP, [[0u32; 7]; 4]);
        assert_eq!(R627IL_4A12B0_ALLOC_A, [0x3E2, 0x3E3, 0x2FB, 0x2FC]);
        assert_eq!(R627IL_4A12B0_ALLOC_B, [0x3E4, 0x32E]);
        assert_eq!(
            R627IL_4A12B0_REGS_A,
            [0x72B6D0, 0x72B6D4, 0x72B6DC, 0x72B6E0]
        );
        assert_eq!(R627IL_4A12B0_REGS_B, [0x72B6D0, 0x72B6DC]);
        struct M {
            allocs: Vec<u32>,
            reg: Vec<(u32, u32, u32, u32, u32)>,
            g: [u32; 4],
            next: u32,
        }
        fn model(p1: bool, p2: bool, m: &mut M) -> u32 {
            let mut alloc = |sz: u32, m: &mut M| {
                m.allocs.push(sz);
                m.next += 1;
                m.next
            };
            if p1 || p2 {
                for i in 0..4 {
                    let a = alloc(R627IL_4A12B0_ALLOC_A[i], m);
                    m.g[i] = a;
                }
                m.reg.push((
                    2,
                    2,
                    R627IL_4A12B0_REGS_A[0],
                    R627IL_4A12B0_REGS_A[2],
                    R627IL_4A12B0_CB_A,
                ));
            } else {
                let a = alloc(R627IL_4A12B0_ALLOC_B[0], m);
                m.g[0] = a;
                let b = alloc(R627IL_4A12B0_ALLOC_B[1], m);
                m.g[2] = b;
                m.reg.push((
                    1,
                    1,
                    R627IL_4A12B0_REGS_B[0],
                    R627IL_4A12B0_REGS_B[1],
                    R627IL_4A12B0_CB_B,
                ));
            }
            0
        }
        let mut m = M {
            allocs: vec![],
            reg: vec![],
            g: [0; 4],
            next: 0x1000,
        };
        assert_eq!(model(false, false, &mut m), 0);
        assert_eq!(m.allocs, vec![0x3E4, 0x32E]);
        assert_eq!(m.g, [0x1001, 0, 0x1002, 0]);
        assert_eq!(m.reg[0], (1, 1, 0x72B6D0, 0x72B6DC, 0x4A1180));
        let mut m = M {
            allocs: vec![],
            reg: vec![],
            g: [0; 4],
            next: 0x2000,
        };
        assert_eq!(model(true, false, &mut m), 0);
        assert_eq!(m.allocs, vec![0x3E2, 0x3E3, 0x2FB, 0x2FC]);
        assert_eq!(m.g, [0x2001, 0x2002, 0x2003, 0x2004]);
        assert_eq!(m.reg[0], (2, 2, 0x72B6D0, 0x72B6DC, 0x4A11D0));
        let mut m = M {
            allocs: vec![],
            reg: vec![],
            g: [0; 4],
            next: 0x3000,
        };
        assert_eq!(model(false, true, &mut m), 0);
        assert_eq!(m.allocs.len(), 4);
        assert_eq!(m.reg[0].4, 0x4A11D0);
    }

    // -- 4FF4B0 --------------------------------------------------------------
    #[test]
    fn r627il_4ff4b0_setup_and_clamped_stat() {
        assert_eq!(R627IL_4FF4B0_ZERO_OFFS, [0x4E4, 0x500, 0x510, 0x514]);
        fn put_sub_u32(b: &mut [u8], o: usize, v: i32) {
            b[o..o + 4].copy_from_slice(&v.to_le_bytes());
        }
        fn model(
            a: &mut [u8],
            sub: &[u8],
            byte453: u8,
            get_out: f32,
            rint: impl Fn(f64) -> i32,
        ) -> f32 {
            put_f32(a, 0x43C, get_out);
            if byte453 != 1 {
                let av = i32::from_le_bytes([sub[0x174], sub[0x175], sub[0x176], sub[0x177]]);
                let cv = i32::from_le_bytes([sub[0x178], sub[0x179], sub[0x17A], sub[0x17B]]);
                let scale = get_f32(a, 0x478 + 4 * byte453 as usize);
                let prod = get_out * scale * cv as f32;
                let m = (av as f32).max(prod);
                put_sub_u32(a, 0x4E0, rint(m as f64));
            }
            for o in R627IL_4FF4B0_ZERO_OFFS {
                put_u32(a, o as usize, 0);
            }
            get_out
        }
        let mut sub = vec![0u8; 0x200];
        put_sub_u32(&mut sub, 0x174, 10);
        put_sub_u32(&mut sub, 0x178, 3);
        let mut a = vec![0xAAu8; 0x520];
        put_u32(&mut a, 0x4E0, 0x1122_3344);
        put_f32(&mut a, 0x478 + 4 * 2, 1.5);
        let r = model(&mut a, &sub, 2, 2.5, |x| x.round() as i32);
        assert_eq!(r, 2.5);
        assert_eq!(get_f32(&a, 0x43C), 2.5);
        assert_eq!(get_u32(&a, 0x4E0), 11); // max(10, 2.5*1.5*3=11.25) -> 11
        for o in R627IL_4FF4B0_ZERO_OFFS {
            assert_eq!(get_u32(&a, o as usize), 0);
        }
        // small product -> the integer base wins (10).
        let mut a = vec![0xAAu8; 0x520];
        put_u32(&mut a, 0x4E0, 0x1122_3344);
        put_f32(&mut a, 0x478 + 4 * 2, 0.1);
        model(&mut a, &sub, 2, 2.5, |x| x.round() as i32);
        assert_eq!(get_u32(&a, 0x4E0), 10);
        // byte453 == 1 skips the stat branch entirely (field keeps its sentinel).
        let mut a = vec![0xAAu8; 0x520];
        put_u32(&mut a, 0x4E0, 0x1122_3344);
        put_f32(&mut a, 0x478 + 4, 1.5);
        model(&mut a, &sub, 1, 2.5, |x| x.round() as i32);
        assert_eq!(get_u32(&a, 0x4E0), 0x1122_3344);
        assert_eq!(get_u32(&a, 0x4E4), 0);
        assert_eq!(get_u32(&a, 0x514), 0);
        assert_eq!(R627IL_4FF4B0_OFF_453, 0x453);
        assert_eq!(R627IL_4FF4B0_OFF_4E0, 0x4E0);
    }

    // -- 442690 --------------------------------------------------------------
    #[test]
    fn r627il_442690_menu_wire() {
        assert_eq!(R627IL_442690_7C4BEC_DUMP, [0u32; 7]);
        assert_eq!(R627IL_442690_7C4BF4_DUMP, [0u32; 7]);
        assert_eq!(R627IL_442690_7C4B94_DUMP, [0u32; 7]);
        #[derive(Clone, Copy, Default, PartialEq, Debug)]
        struct Item {
            on: u8,
            f84: u32,
            f10c: u32,
        }
        fn model(items: &mut [Item; 4], bec: i32, bf4: i32, call_ret: u32, log: &mut Vec<String>) {
            // 0 CE_EDITP2, 1 CAR_COLOR_CHANGE_BUTTON, 2 showcase, 3 CAR_SELECT_OBJ3DP2
            log.push("47ee80(CE_EDITP2)".into());
            if bec > 1 || bf4 == 1 || bf4 == 2 {
                items[0].on |= 1;
            } else {
                items[0].f84 = R627IL_442690_CB_EDIT;
            }
            log.push("47ee80(CAR_COLOR_CHANGE_BUTTON)".into());
            items[1].f84 = R627IL_442690_CB_COLOR;
            log.push("47ee80(showcase)".into());
            items[2].on |= 1;
            log.push("call 472a50".into());
            if call_ret != 0 {
                items[2].on &= !1;
            }
            log.push("47ee80(CAR_SELECT_OBJ3DP2)".into());
            log.push("4481b0(eax=item, edx=1)".into());
            items[3].f10c = R627IL_442690_CB_SELECT;
        }
        let mut log = vec![];
        let mut items = [Item::default(); 4];
        // Captured dump values are all zero -> the else branch of the edit item.
        model(&mut items, 0, 0, 0, &mut log);
        assert_eq!(
            items[0],
            Item {
                on: 0,
                f84: 0x442100,
                f10c: 0
            }
        );
        assert_eq!(
            items[1],
            Item {
                on: 0,
                f84: 0x4421E0,
                f10c: 0
            }
        );
        assert_eq!(items[2].on, 1);
        assert_eq!(items[3].f10c, 0x541530);
        assert!(log.contains(&"4481b0(eax=item, edx=1)".to_string()));
        for (bec, bf4, on) in [(2, 0, 1u8), (0, 1, 1), (0, 2, 1), (1, 1, 1), (0, 0, 0)] {
            let mut it = [Item::default(); 4];
            model(&mut it, bec, bf4, 0, &mut vec![]);
            assert_eq!(it[0].on, on, "bec={bec} bf4={bf4}");
            if on == 1 {
                assert_eq!(it[0].f84, 0);
            } else {
                assert_eq!(it[0].f84, 0x442100);
            }
        }
        // 472A50 != 0 clears the showcase enable bit.
        let mut it = [Item::default(); 4];
        model(&mut it, 0, 0, 1, &mut vec![]);
        assert_eq!(it[2].on, 0);
        assert_eq!(R627IL_442690_STR_EDIT, 0x592C88);
        assert_eq!(R627IL_442690_FN_OFF, 0x84);
        assert_eq!(R627IL_442690_FN0_OFF, 0x10C);
        assert_eq!(R627IL_442690_CALL_4481B0, 0x4481B0);
    }

    // -- 53D3E0 --------------------------------------------------------------
    #[test]
    fn r627il_53d3e0_event_switch() {
        assert_eq!(R627IL_53D3E0_852960_DUMP, [0u32; 7]);
        assert_eq!(R627IL_53D3E0_852EDC_DUMP, [0u32; 7]);
        assert_eq!(R627IL_53D3E0_852EE0_DUMP, [0u32; 7]);
        assert_eq!(R627IL_53D3E0_82650C_DUMP, [1u32; 7]);
        assert_eq!(R627IL_53D3E0_82650E_DUMP, [0u32; 7]);
        assert_eq!(R627IL_53D3E0_7C4D3C_DUMP, [0u32; 7]);
        assert_ne!(R627IL_53D3E0_8AF2D0_DUMP[0], R627IL_53D3E0_8AF2D0_DUMP[1]);
        assert_eq!(
            R627IL_53D3E0_8AF2D0_DUMP
                .iter()
                .filter(|&&x| x == 0x0686_B108)
                .count(),
            3
        );
        #[derive(Clone, Copy, Debug)]
        struct S {
            g960: u32,
            edc: u32,
            ee0: u32,
            g50c: u16,
            g50e: u16,
            d3c: u32,
        }
        fn model(
            s: &mut S,
            a2: u32,
            a3: u32,
            pred5: bool,
            send_ret: u32,
            log: &mut Vec<String>,
        ) -> u32 {
            let start = s.g960;
            if s.g960 != a2 {
                return start;
            }
            let v7 = if a3 & R627IL_53D3E0_BIT_A != 0 {
                1
            } else {
                a2 ^ s.g960
            };
            s.ee0 = if a3 & R627IL_53D3E0_BIT_B != 0 { 1 } else { 0 };
            log.push(format!("517470({})={}", R627IL_53D3E0_PRED_ARG, pred5));
            if pred5 && s.g50c == 0 && v7 != 0 {
                s.g50e = 1;
            } else if v7 != 0 {
                s.g50c = 1;
                s.d3c = 0;
                s.edc = 1;
            } else {
                s.g50c = 0;
                s.edc = s.ee0;
                s.d3c = s.ee0;
            }
            log.push("4e5350".into());
            if send_ret != 0 {
                log.push("53d190".into());
                return 0x53D190;
            }
            send_ret
        }
        let dump_state = S {
            g960: 0,
            edc: 0,
            ee0: 0,
            g50c: 1,
            g50e: 0,
            d3c: 0,
        };
        // a3 bit 0x100, g50c already 1 from the dumps -> arm branch.
        let mut s = dump_state;
        let mut log = vec![];
        assert_eq!(model(&mut s, 0, 0x100, true, 0, &mut log), 0);
        assert_eq!((s.g50c, s.g50e, s.edc, s.d3c, s.ee0), (1, 0, 1, 0, 0));
        assert!(log.iter().any(|x| x == "517470(5)=true"));
        assert!(log.iter().any(|x| x == "4e5350"));
        assert!(!log.iter().any(|x| x == "53d190"));
        // no 0x100 bit and a2 == g960 -> clear branch propagates gEE0.
        let mut s = dump_state;
        model(&mut s, 0, 0, false, 0, &mut vec![]);
        assert_eq!((s.g50c, s.g50e, s.edc, s.d3c, s.ee0), (0, 0, 0, 0, 0));
        let mut s = S {
            g960: 0,
            edc: 7,
            ee0: 7,
            g50c: 1,
            g50e: 0,
            d3c: 7,
        };
        model(&mut s, 0, 0x200, false, 0, &mut vec![]);
        assert_eq!((s.g50c, s.edc, s.d3c, s.ee0), (0, 1, 1, 1));
        // Synthetic g50c == 0 with predicate 5 true -> the 50e latch branch.
        let mut s = S {
            g960: 0,
            edc: 0,
            ee0: 0,
            g50c: 0,
            g50e: 0,
            d3c: 0,
        };
        model(&mut s, 0, 0x100, true, 0, &mut vec![]);
        assert_eq!((s.g50c, s.g50e, s.edc), (0, 1, 0));
        // predicate false / g50c == 0 -> falls through to the arm branch.
        let mut s = S {
            g960: 0,
            edc: 0,
            ee0: 0,
            g50c: 0,
            g50e: 0,
            d3c: 0,
        };
        model(&mut s, 0, 0x100, false, 0, &mut vec![]);
        assert_eq!((s.g50c, s.g50e, s.edc), (1, 0, 1));
        // a2 mismatch -> untouched state, returns old g960.
        let mut s = S {
            g960: 9,
            edc: 3,
            ee0: 3,
            g50c: 1,
            g50e: 1,
            d3c: 3,
        };
        let before = s;
        assert_eq!(model(&mut s, 0, 0x100, true, 1, &mut vec![]), 9);
        assert_eq!(
            (s.edc, s.ee0, s.g50c, s.g50e, s.d3c),
            (before.edc, before.ee0, before.g50c, before.g50e, before.d3c)
        );
        // Send success -> 53D190 result returned.
        let mut log = vec![];
        assert_eq!(
            model(&mut dump_state.clone(), 0, 0x100, true, 1, &mut log),
            0x53D190
        );
        assert!(log.iter().any(|x| x == "53d190"));
    }

    // -- 558FF0 --------------------------------------------------------------
    #[test]
    fn r627il_558ff0_send_packet() {
        assert_eq!(
            R627IL_558FF0_5C3A24_DUMP,
            [0xB40FE0, 0x1F0FE0, 0x1F0FE0, 0x28F0FE0, 0x1F0FE0, 0xA80FE0, 0x1F0FE0]
        );
        fn slot_word(b: &[u8], o: usize) -> u16 {
            u16::from_le_bytes([b[o], b[o + 1]])
        }
        fn model(
            slot: &mut [u8],
            payload: &[u8],
            a3: u32,
            send_ret: i32,
            wsa: u32,
            log: &mut Vec<String>,
        ) -> i32 {
            if slot_word(slot, 6) != 0 {
                return 0;
            }
            log.push("enter".into());
            let x = a3 & R627IL_558FF0_LEN_MASK;
            let hdr = (x.swap_bytes() >> 16) as u16;
            slot[12..14].copy_from_slice(&hdr.to_le_bytes());
            let n = x as usize;
            slot[14..14 + n].copy_from_slice(payload);
            let ptr = 12u32;
            slot[8..12].copy_from_slice(&ptr.to_le_bytes());
            let total = ((a3 & 0xFFFF) + 2) as u16;
            slot[6..8].copy_from_slice(&total.to_le_bytes());
            if send_ret != -1 {
                if send_ret > 0 {
                    let p = get_u32(slot, 8).wrapping_add(send_ret as u32);
                    slot[8..12].copy_from_slice(&p.to_le_bytes());
                    let t = slot_word(slot, 6).wrapping_sub(send_ret as u16);
                    slot[6..8].copy_from_slice(&t.to_le_bytes());
                }
                log.push("leave".into());
                return 1;
            }
            log.push(format!("wsa={wsa:#x}"));
            if wsa != R627IL_558FF0_ERR_WOULDBLOCK && wsa != R627IL_558FF0_ERR_INPROGRESS {
                log.push("leave".into());
                return 1;
            }
            slot[6..8].copy_from_slice(&0u16.to_le_bytes());
            log.push("leave".into());
            0
        }
        // normal short write: total 7, send returns 3 -> ptr 15, len 4.
        let mut slot = vec![0u8; 64];
        let payload = [9u8, 8, 7, 6, 5];
        let mut log = vec![];
        assert_eq!(model(&mut slot, &payload, 5, 3, 0, &mut log), 1);
        assert_eq!(slot[12..14], [0, 5]); // big-endian low word of a3
        assert_eq!(slot[14..19], payload);
        assert_eq!(get_u32(&slot, 8), 15);
        assert_eq!(slot_word(&slot, 6), 4);
        assert_eq!(log.iter().filter(|x| *x == "enter").count(), 1);
        assert_eq!(log.iter().filter(|x| *x == "leave").count(), 1);
        // full send (returns 7) -> ptr 19, len 0.
        let mut slot = vec![0u8; 64];
        model(&mut slot, &payload, 5, 7, 0, &mut log);
        assert_eq!(get_u32(&slot, 8), 19);
        assert_eq!(slot_word(&slot, 6), 0);
        // send == 0 still returns 1 without touching the cursor.
        let mut slot = vec![0u8; 64];
        assert_eq!(model(&mut slot, &payload, 5, 0, 0, &mut vec![]), 1);
        assert_eq!(get_u32(&slot, 8), 12);
        assert_eq!(slot_word(&slot, 6), 7);
        // WSAEWOULDBLOCK / WSAEINPROGRESS clear the pending word and return 0.
        for err in [0x2733u32, 0x2747] {
            let mut slot = vec![0u8; 64];
            assert_eq!(model(&mut slot, &payload, 5, -1, err, &mut vec![]), 0);
            assert_eq!(slot_word(&slot, 6), 0);
        }
        // another error leaves the pending word intact and returns 1.
        let mut slot = vec![0u8; 64];
        assert_eq!(model(&mut slot, &payload, 5, -1, 1234, &mut vec![]), 1);
        assert_eq!(slot_word(&slot, 6), 7);
        // pending nonzero at entry -> immediate 0, no lock.
        let mut slot = vec![0u8; 64];
        slot[6..8].copy_from_slice(&5u16.to_le_bytes());
        let mut log = vec![];
        assert_eq!(model(&mut slot, &payload, 5, 3, 0, &mut log), 0);
        assert!(log.is_empty());
        // header is bswap(a3&0xffffff)>>16.
        let mut slot = vec![0u8; 0x30 + 0x010203];
        let payload = vec![7u8; 0x010203];
        model(&mut slot, &payload, 0x010203, 0, 0, &mut vec![]);
        assert_eq!(slot[12..14], [2, 3]);
        assert_eq!(slot[14], 7);
    }

    // -- 418020 --------------------------------------------------------------
    #[test]
    fn r627il_418020_reset_dispatch() {
        assert_eq!(R627IL_418020_853B58_DUMP, [1, 0, 0, 1, 1, 0, 0]);
        assert_eq!(
            R627IL_418020_JT,
            [0x4180E0, 0x4180AE, 0x4180C2, 0x4180CC, 0x4180D6, 0x4180B8]
        );
        assert_eq!(
            R627IL_418020_DISPATCH,
            [0x417A10, 0x417BC0, 0x417D60, 0x417B50, 0x417AE0, 0x417DC0]
        );
        assert_eq!(R627IL_418020_MEMSET_LEN, 0x14);
        fn model(a: &mut [u8], g853: u32, r5241: u32, log: &mut Vec<u32>) -> u32 {
            put_u32(a, 0x510, 0);
            put_u32(a, 0x514, 0);
            log.push(R627IL_418020_CALL_MEMSET);
            let w = u16::from_le_bytes([a[0x5A8], a[0x5A9]]) & R627IL_418020_MASK;
            a[0x5A8..0x5AA].copy_from_slice(&w.to_le_bytes());
            put_u32(a, 0x5EC, 0);
            log.push(R627IL_418020_CALL_RESET);
            if g853 == 0 {
                return r5241;
            }
            let mut ret = 0xA1A1_A1A1u32; // the a1 pointer value
            if get_u32(a, 0x778) != 0 {
                log.push(R627IL_418020_CALL_PRE);
                let state = get_u32(a, 0x800);
                let cb = if (1..=6).contains(&state) {
                    R627IL_418020_DISPATCH[(state - 1) as usize]
                } else {
                    0x0041_7A10
                };
                log.push(cb);
                ret = cb;
            }
            ret
        }
        let mut a = vec![0xFFu8; 0x820];
        put_u32(&mut a, 0x778, 0);
        put_u32(&mut a, 0x800, 2);
        let mut log = vec![];
        assert_eq!(model(&mut a, 0, 0x1234, &mut log), 0x1234);
        assert_eq!(log, vec![0x546C10, 0x5241C0]);
        assert_eq!(get_u32(&a, 0x510), 0);
        assert_eq!(get_u32(&a, 0x514), 0);
        assert_eq!(get_u32(&a, 0x5EC), 0);
        assert_eq!(u16::from_le_bytes([a[0x5A8], a[0x5A9]]), 0xDF7F);
        // g853B58 != 0, [778] == 0 -> returns a1 sentinel, no dispatch.
        let mut a = vec![0u8; 0x820];
        let mut log = vec![];
        assert_eq!(model(&mut a, 1, 0x1234, &mut log), 0xA1A1_A1A1);
        assert!(!log.contains(&0x4176E0));
        // g853B58 != 0 and [778] != 0 -> jump-table dispatch for every state.
        for state in 0u32..=8 {
            let mut a = vec![0u8; 0x820];
            put_u32(&mut a, 0x778, 1);
            put_u32(&mut a, 0x800, state);
            let mut log = vec![];
            let got = model(&mut a, 1, 0, &mut log);
            let want = if (1..=6).contains(&state) {
                R627IL_418020_DISPATCH[(state - 1) as usize]
            } else {
                0x417A10
            };
            assert_eq!(got, want, "state={state}");
            assert!(log.contains(&0x4176E0));
            assert_eq!(*log.last().unwrap(), want);
        }
        // jump-table stub addresses line up with the callback mapping.
        for i in 0..6 {
            let stub = R627IL_418020_JT[i];
            let cb = match i {
                0 => 0x417A10,
                1 => 0x417BC0,
                2 => 0x417D60,
                3 => 0x417B50,
                4 => 0x417AE0,
                _ => 0x417DC0,
            };
            assert_eq!(R627IL_418020_DISPATCH[i], cb);
            let _ = stub;
        }
    }

    // -- 576B30 --------------------------------------------------------------
    #[test]
    fn r627il_576b30_item_remove() {
        assert_eq!(R627IL_576B30_9EC358_DUMP, [0u32; 7]);
        assert_eq!(R627IL_576B30_9EC374_DUMP, [0u32; 7]);
        #[derive(Clone, Copy)]
        struct V2 {
            f4: u32,
            b12: u8,
            f16: u32,
        }
        #[derive(Clone, Copy)]
        struct It {
            v14: Option<usize>,
            f28: u32,
        }
        fn model(
            it: &mut It,
            v2s: &mut [V2],
            check1: bool,
            check2: bool,
            cb8_res: &[bool],
            poll_res: &[bool],
            log: &mut Vec<String>,
        ) -> i32 {
            if it.v14.is_none() {
                return 0;
            }
            let idx = it.v14.unwrap();
            log.push("56e120(9ec374)".into());
            if check1 {
                if it.f28 != 0 {
                    it.f28 = 0;
                    log.push("push ecx".into());
                    let mut ecx: i32 = R627IL_576B30_TRIES as i32;
                    let mut i8r = 0usize;
                    let mut ip = 0usize;
                    while ecx != -1 {
                        ecx -= 1;
                        if ecx == -1 {
                            break;
                        }
                        let r8 = cb8_res.get(i8r).copied().unwrap_or(false);
                        i8r += 1;
                        let k = i8r - 1;
                        log.push(format!("cb8[{k}]={r8}"));
                        if !r8 {
                            break;
                        }
                        let pr = poll_res.get(ip).copied().unwrap_or(false);
                        ip += 1;
                        log.push(format!("5765f0->{pr}"));
                        if pr {
                            ecx = 0;
                        } else {
                            log.push("5521e0(1)".into());
                        }
                    }
                    log.push("5521e0(3)".into());
                    log.push("cb4".into());
                }
                log.push("56df30(9ec358)".into());
            }
            log.push("56e120(9ec358)".into());
            if !check2 {
                return 0;
            }
            log.push(format!("555510({:#x})", v2s[idx].f16));
            if v2s[idx].b12 == 0 {
                return 1;
            }
            log.push("545b30".into());
            it.v14 = None;
            1
        }
        let v2s0 = [V2 {
            f4: 0x100,
            b12: 0,
            f16: 0x77,
        }];
        // null item / null v2 -> 0.
        let mut it = It { v14: None, f28: 0 };
        assert_eq!(
            model(
                &mut it,
                &mut [V2 {
                    f4: 0,
                    b12: 0,
                    f16: 0
                }],
                true,
                true,
                &[],
                &[],
                &mut vec![]
            ),
            0
        );
        // both queue checks fail -> 0 with both 56E120 probes logged.
        let mut v2s = v2s0;
        let mut log = vec![];
        let mut it = It {
            v14: Some(0),
            f28: 0,
        };
        assert_eq!(
            model(&mut it, &mut v2s, false, false, &[], &[], &mut log),
            0
        );
        assert_eq!(log.iter().filter(|x| *x == "56e120(9ec374)").count(), 1);
        assert_eq!(log.iter().filter(|x| *x == "56e120(9ec358)").count(), 1);
        // first check true, f28 == 0 -> no callback loop; second check true, b12 == 0
        // returns 1 and leaves v14 alone.
        let mut v2s = v2s0;
        let mut log = vec![];
        let mut it = It {
            v14: Some(0),
            f28: 0,
        };
        assert_eq!(model(&mut it, &mut v2s, true, true, &[], &[], &mut log), 1);
        assert!(it.v14.is_some());
        assert!(!log.iter().any(|x| x.contains("cb8")));
        assert!(log.contains(&"555510(0x77)".to_string()));
        assert!(!log.contains(&"545b30".to_string()));
        // 4 successful cb8 iterations, poll always false -> 4x 5521e0(1) then 5521e0(3).
        let mut v2s = v2s0;
        v2s[0].b12 = 1;
        let mut log = vec![];
        let mut it = It {
            v14: Some(0),
            f28: 1,
        };
        assert_eq!(
            model(
                &mut it,
                &mut v2s,
                true,
                true,
                &[true; 8],
                &[false; 8],
                &mut log
            ),
            1
        );
        assert_eq!(log.iter().filter(|x| x.starts_with("cb8[")).count(), 4);
        assert_eq!(log.iter().filter(|x| *x == "5521e0(1)").count(), 4);
        assert_eq!(log.iter().filter(|x| *x == "5521e0(3)").count(), 1);
        assert!(log.contains(&"cb4".to_string()));
        assert!(log.contains(&"545b30".to_string()));
        assert_eq!(it.v14, None);
        assert_eq!(it.f28, 0);
        // poll true on the first iteration -> ecx = 0 -> loop ends after one try.
        let mut v2s = v2s0;
        let mut log = vec![];
        let mut it = It {
            v14: Some(0),
            f28: 1,
        };
        model(
            &mut it, &mut v2s, true, false, &[true; 8], &[true; 8], &mut log,
        );
        assert_eq!(log.iter().filter(|x| x.starts_with("cb8[")).count(), 1);
        assert_eq!(log.iter().filter(|x| *x == "5521e0(1)").count(), 0);
        // cb8 false on the second try -> stops early.
        let mut v2s = v2s0;
        let mut log = vec![];
        let mut it = It {
            v14: Some(0),
            f28: 1,
        };
        model(
            &mut it,
            &mut v2s,
            true,
            false,
            &[true, false, true, true],
            &[false; 8],
            &mut log,
        );
        assert_eq!(log.iter().filter(|x| x.starts_with("cb8[")).count(), 2);
        assert_eq!(log.iter().filter(|x| *x == "5521e0(1)").count(), 1);
        assert_eq!(R627IL_576B30_POLL_ARG, 0xFF);
        assert_eq!(R627IL_576B30_TRIES, 4);
    }

    // -- 48F930 --------------------------------------------------------------
    #[test]
    fn r627il_48f930_assists_menu() {
        assert_eq!(R627IL_48F930_7C4BF4_DUMP, [0u32; 7]);
        assert_eq!(R627IL_48F930_7C4CA4_DUMP, [0u32; 7]);
        assert_eq!(R627IL_48F930_5B8078_DUMP, [0x0069_0FB4; 7]);
        assert_eq!(R627IL_48F930_5B8078_PATH_DUMP[0], 0x0071_6B75);
        assert_eq!(R627IL_48F930_5B8078_PATH_DUMP[5], 0);
        assert_eq!(R627IL_48F930_5B7FFE_U16, 0x19);
        assert_eq!(R627IL_48F930_TABLE, [0xDB, 0xDC, 0xDD, 0]);
        #[derive(Clone, Copy, Default, PartialEq, Debug)]
        struct It {
            found: bool,
            f14: u32,
        }
        #[derive(Clone, Default)]
        struct M {
            names: Vec<&'static str>,
            items: Vec<It>,
            allocs: Vec<u32>,
            log: Vec<String>,
        }
        impl M {
            fn find(&mut self, name: &str) -> Option<usize> {
                self.log.push(format!("47ee80({name})"));
                let i = self.names.iter().position(|n| *n == name)?;
                if self.items[i].found {
                    Some(i)
                } else {
                    None
                }
            }
            fn new() -> Self {
                let names = vec![
                    "ASSISTS_BUTTON",
                    "ASSISTS",
                    "PURSUIT_MODE_SELECTORb",
                    "PURSUIT_MODE_SELECTORc",
                ];
                M {
                    names,
                    items: vec![
                        It {
                            found: true,
                            f14: 0
                        };
                        4
                    ],
                    ..Default::default()
                }
            }
            fn model(&mut self, mode: u32, idx: u32, drop: Option<usize>) -> u32 {
                if let Some(d) = drop {
                    self.items[d].found = false;
                }
                let a = self.find("ASSISTS_BUTTON");
                let b = self.find("ASSISTS");
                if let (Some(a), Some(b)) = (a, b) {
                    self.log.push(format!(
                        "48fa30({},{})",
                        self.items[b].f14, self.items[a].f14
                    ));
                }
                for key in ["PURSUIT_MODE_SELECTORb", "PURSUIT_MODE_SELECTORc"] {
                    if let Some(i) = self.find(key) {
                        if mode == 3 {
                            let size =
                                R627IL_48F930_TABLE.get(idx as usize).copied().unwrap_or(0) as u32;
                            self.log.push(format!("530080({size})"));
                            self.items[i].f14 = size;
                        }
                    }
                }
                0
            }
        }
        // dump mode 0 / idx 0: no allocations, only find+link.
        let mut m = M::new();
        assert_eq!(m.model(0, 0, None), 0);
        assert_eq!(m.allocs.len(), 0);
        assert!(m.log.iter().any(|x| x.starts_with("48fa30(")));
        // mode 1/2 set the opcars pointer only (path local), no pursuit allocs.
        for mode in [1u32, 2] {
            let mut m = M::new();
            m.model(mode, 0, None);
            assert!(!m.log.iter().any(|x| x.starts_with("530080")));
        }
        // mode 3 allocates both pursuit items, size = table[idx].
        let mut m = M::new();
        m.model(3, 0, None);
        assert_eq!(m.items[2].f14, 0xDB);
        assert_eq!(m.items[3].f14, 0xDB);
        assert_eq!(m.log.iter().filter(|x| x.starts_with("530080")).count(), 2);
        for (idx, want) in [(0usize, 0xDBu32), (1, 0xDC), (2, 0xDD), (3, 0)] {
            let mut m = M::new();
            m.model(3, idx as u32, None);
            assert_eq!(m.items[2].f14, want, "idx={idx}");
        }
        // missing item -> find returns None and the allocation is skipped.
        let mut m = M::new();
        m.model(3, 0, Some(2));
        assert_eq!(m.items[2].f14, 0);
        assert_eq!(m.items[3].f14, 0xDB);
    }

    // -- 532510 --------------------------------------------------------------
    #[test]
    fn r627il_532510_decode_126() {
        assert_eq!(R627IL_532510_MAGIC, 0x7E);
        assert_eq!(R627IL_532510_OUT_BYTE, 0x6D);
        fn model(a: &mut [u8]) -> Result<(), u32> {
            let magic = a[0] as u32;
            if magic != 0x7E {
                return Err(magic);
            }
            let rows = (get_u32(a, 4) >> 16) as i32;
            let cols = (get_u32(a, 2) >> 16) as i32;
            let n = rows.wrapping_mul(cols);
            let data = 0x10usize;
            let mut i = 0i32;
            while i < n {
                let o = data + 2 * i as usize;
                let w = u16::from_le_bytes([a[o], a[o + 1]]);
                if w & 0x8000 == 0 {
                    a[o] = 0;
                    a[o + 1] = 0;
                } else {
                    let v3 = (((w as i32 + 0x400) >> 3) & 0xF00) | 0x8000;
                    let v = v3 | (((w as i32 + 0x20) >> 2) & 0xF0) | (((w as i32 + 1) >> 1) & 0xF);
                    a[o..o + 2].copy_from_slice(&(v as u16).to_le_bytes());
                }
                i += 1;
            }
            a[0] = 0;
            a[0] |= 0x6D;
            Ok(())
        }
        let words: [u16; 6] = [0x0000, 0x8000, 0xFFFF, 0xE000, 0x8001, 0x80F0];
        let mut a = vec![0u8; 0x10 + 2 * 6];
        a[0] = 0x7E;
        a[4..6].copy_from_slice(&2u16.to_le_bytes()); // rows
        a[6..8].copy_from_slice(&3u16.to_le_bytes()); // cols
        for (i, w) in words.iter().enumerate() {
            a[0x10 + 2 * i..0x10 + 2 * i + 2].copy_from_slice(&w.to_le_bytes());
        }
        assert_eq!(model(&mut a), Ok(()));
        assert_eq!(a[0], 0x6D);
        let got: Vec<u16> = (0..6)
            .map(|i| u16::from_le_bytes([a[0x10 + 2 * i], a[0x10 + 2 * i + 1]]))
            .collect();
        assert_eq!(got, vec![0x0000, 0x8000, 0x8000, 0x8C00, 0x8001, 0x8048]);
        // not the 0x7E magic -> returns the byte value, buffer untouched.
        let mut a = vec![0x12u8; 0x20];
        assert_eq!(model(&mut a), Err(0x12));
        assert!(a.iter().all(|&x| x == 0x12));
        // rows == 0 -> loop skipped, magic rewritten anyway.
        let mut a = vec![0u8; 0x10];
        a[0] = 0x7E;
        assert_eq!(model(&mut a), Ok(()));
        assert_eq!(a[0], 0x6D);
        assert_eq!(R627IL_532510_DATA_OFF, 0x10);
        assert_eq!(R627IL_532510_WORD_COUNT_OFF, 4);
        assert_eq!(R627IL_532510_WORD_COUNT_OFF2, 6);
    }

    // -- 54E580 --------------------------------------------------------------
    #[test]
    fn r627il_54e580_key_event() {
        assert_eq!(R627IL_54E580_9E94D0_DUMP, [32u32; 7]);
        assert_eq!(R627IL_54E580_9E94D4_DUMP, [0u32; 7]);
        assert_eq!(R627IL_54E580_9E94D8_DUMP, [0, 0, 0, 0, 17, 28, 1]);
        assert_eq!(R627IL_54E580_5C4358_DUMP, [0u32; 7]);
        assert_eq!(R627IL_54E580_5C3AD0_0_DUMP, [0, 0, 0, 1, 0, 0, 0]);
        assert_eq!(R627IL_54E580_9EDAA8_DUMP[0], 0x0026_0594);
        assert_eq!(R627IL_54E580_9EDAA8_DUMP[6], 0x0CEB_0750);
        #[allow(clippy::too_many_arguments)]
        fn model(
            a1: u32,
            a2: u32,
            hwnd: u32,
            a3: u32,
            a4: u32,
            a5: u32,
            cap: u32,
            gd4: u32,
            keymap: Option<&[u8; 128]>,
            make: impl FnOnce(u32, u32) -> u32,
            emit: &mut dyn FnMut(u32, u32, u8),
            seen: &mut [u8; 128],
            gd8: &mut u32,
        ) -> i32 {
            if a1 == 0 || a2 != hwnd {
                return 1;
            }
            let mut count = a5 & 0xFFFF;
            if count > cap {
                count = cap;
            }
            let mut idx = (a5 >> 16) & 0x7F;
            if let Some(km) = keymap {
                idx = km[idx as usize] as u32;
            }
            *gd8 = idx;
            let flag: u8 = u8::from(((a5 >> 24) & 1) != 0);
            seen[idx as usize] = 1;
            if gd4 != 0 {
                for _ in 0..count {
                    emit(0, idx, flag);
                }
            } else {
                let h = make(a3, a4);
                if h == 0 {
                    return 0;
                }
                for _ in 0..count {
                    emit(h, idx, flag);
                }
            }
            1
        }
        let mut seen = [0u8; 128];
        let mut gd8 = 0u32;
        let mut calls = vec![];
        let hwnd = 0x260594;
        // a1 == 0 / wrong hwnd -> 1, untouched.
        assert_eq!(
            model(
                0,
                hwnd,
                hwnd,
                0,
                0,
                0,
                32,
                0,
                None,
                |_, _| 0x77,
                &mut |_, _, _| {},
                &mut seen,
                &mut gd8
            ),
            1
        );
        assert!(seen.iter().all(|&x| x == 0));
        assert_eq!(
            model(
                1,
                0,
                hwnd,
                0,
                0,
                0,
                32,
                0,
                None,
                |_, _| 0x77,
                &mut |_, _, _| {},
                &mut seen,
                &mut gd8
            ),
            1
        );
        assert!(seen.iter().all(|&x| x == 0));
        // a5 = flag(0x01000000) | idx 5<<16 | count 3.
        let a5 = 0x0100_0000 | (5 << 16) | 3;
        let r = model(
            1,
            hwnd,
            hwnd,
            0xAA,
            0xBB,
            a5,
            32,
            0,
            None,
            |x, y| {
                assert_eq!((x, y), (0xAA, 0xBB));
                0x77
            },
            &mut |h, i, f| calls.push((h, i, f)),
            &mut seen,
            &mut gd8,
        );
        assert_eq!(r, 1);
        assert_eq!(gd8, 5);
        assert_eq!(seen[5], 1);
        assert_eq!(calls, vec![(0x77, 5, 1); 3]);
        // count clamped to 9E94D0 = 32 even if the low half says 1000.
        seen = [0u8; 128];
        calls.clear();
        let a5b = (7 << 16) | 1000;
        let r = model(
            1,
            hwnd,
            hwnd,
            0,
            0,
            a5b,
            32,
            0,
            None,
            |_, _| 0x55,
            &mut |h, i, f| calls.push((h, i, f)),
            &mut seen,
            &mut gd8,
        );
        assert_eq!(r, 1);
        assert_eq!(calls.len(), 32);
        assert!(calls.iter().all(|&(h, i, f)| h == 0x55 && i == 7 && f == 0));
        // count 0 -> no dispatch, seen still set.
        seen = [0u8; 128];
        calls.clear();
        let r = model(
            1,
            hwnd,
            hwnd,
            0,
            0,
            9 << 16,
            32,
            0,
            None,
            |_, _| 0x55,
            &mut |h, i, f| calls.push((h, i, f)),
            &mut seen,
            &mut gd8,
        );
        assert_eq!(r, 1);
        assert!(calls.is_empty());
        assert_eq!(seen[9], 1);
        // make == 0 -> return 0 before dispatching (seen already set).
        seen = [0u8; 128];
        calls.clear();
        let r = model(
            1,
            hwnd,
            hwnd,
            0,
            0,
            (2 << 16) | 3,
            32,
            0,
            None,
            |_, _| 0,
            &mut |_, _, _| calls.push((1, 1, 1)),
            &mut seen,
            &mut gd8,
        );
        assert_eq!(r, 0);
        assert!(calls.is_empty());
        assert_eq!(seen[2], 1);
        // gd4 != 0: dispatch uses handle 0 and skips 54DF20.
        seen = [0u8; 128];
        calls.clear();
        let r = model(
            1,
            hwnd,
            hwnd,
            0xAA,
            0xBB,
            0x0002_0000 | 2,
            32,
            1,
            None,
            |_, _| 0x77,
            &mut |h, i, f| calls.push((h, i, f)),
            &mut seen,
            &mut gd8,
        );
        assert_eq!(r, 1);
        assert_eq!(calls, vec![(0, 2, 0); 2]);
        // keymap translates idx 5 -> 9.
        let mut km = [0u8; 128];
        km[5] = 9;
        seen = [0u8; 128];
        calls.clear();
        let a5c = (5 << 16) | 1;
        let r = model(
            1,
            hwnd,
            hwnd,
            0,
            0,
            a5c,
            32,
            0,
            Some(&km),
            |_, _| 0x77,
            &mut |h, i, f| calls.push((h, i, f)),
            &mut seen,
            &mut gd8,
        );
        assert_eq!(r, 1);
        assert_eq!(gd8, 9);
        assert_eq!(seen[9], 1);
        assert_eq!(calls, vec![(0x77, 9, 0)]);
        assert_eq!(R627IL_54E580_SEEN_EA, 0x005C_3AD0);
        assert_eq!(R627IL_54E580_IDX_MASK, 0x7F);
        assert_eq!(R627IL_54E580_COUNT_MASK, 0xFFFF);
        assert_eq!(R627IL_54E580_FLAG_BIT, 0x0100_0000);
    }

    // -- 57A22C --------------------------------------------------------------
    #[test]
    fn r627il_57a22c_byte_interp() {
        #[derive(Clone, Copy, Debug)]
        struct S {
            idx: i32,
            frac: u32,
            step: u32,
            prev: u8,
            have: bool,
            next_idx: u8,
        }
        fn model(
            st: &mut S,
            n: i32,
            src: &mut [u8],
            dst: &mut [u8],
            decode: &mut dyn FnMut(&mut S),
        ) -> usize {
            let mut base = 1usize;
            if st.have {
                src[0] = st.prev;
                base = 0;
            }
            let last = (n - 1) as usize;
            let mut decoded = 0usize;
            if n - 1 > 0 {
                decode(st);
                decoded += 1;
                st.frac &= 0xFFFF;
            }
            let idx = st.idx as usize;
            let a = src[base + idx] as i8 as i32;
            let b = src[base + idx + 1] as i8 as i32;
            let w = 0xFFFFu32 - st.frac;
            let eax = ((a << 8) as u32).wrapping_mul(w) >> 16;
            let edx = ((b << 8) as u32).wrapping_mul(st.frac) >> 16;
            let v = (eax.wrapping_add(edx) as i32) >> 8;
            dst[last] = v as u8;
            st.prev = src[base + idx + 1];
            let sum = st.frac.wrapping_add(st.step);
            let _new_idx = st.idx.wrapping_add((sum >> 16) as i32);
            st.frac = sum & 0xFFFF;
            st.have = true;
            st.idx = st.next_idx as i8 as i32;
            decoded
        }
        let mut st = S {
            idx: 1,
            frac: 0x8000,
            step: 0x4000,
            prev: 0,
            have: false,
            next_idx: 0,
        };
        let mut src = vec![0u8; 1 + 5];
        src[1..].copy_from_slice(&[10, 20, 30, 40, 50]);
        let mut dst = vec![0u8; 2];
        let mut calls = 0usize;
        let d = model(&mut st, 2, &mut src, &mut dst, &mut |_| calls += 1);
        assert_eq!(d, 1);
        assert_eq!(calls, 1);
        assert_eq!(dst[1], 24); // ((20<<8)*0x7fff>>16 + (30<<8)*0x8000>>16)>>8
        assert_eq!(st.prev, 30);
        assert_eq!(st.frac, 0xC000);
        assert_eq!(st.idx, 0);
        assert!(st.have);
        // second call, n == 1: cached prev written at src[0], no decode call.
        let mut calls = 0usize;
        let mut dst2 = vec![0u8; 2];
        let d = model(&mut st, 1, &mut src, &mut dst2, &mut |_| calls += 1);
        assert_eq!(d, 0);
        assert_eq!(calls, 0);
        assert_eq!(src[0], 30);
        assert_eq!(dst2[0], 14);
        assert_eq!(st.prev, 10);
        assert_eq!(st.frac, 0);
        // decode sees the high 16 bits of frac cleared before interpolation.
        let mut st = S {
            idx: 1,
            frac: 0xFFFF_8000,
            step: 1,
            prev: 0,
            have: false,
            next_idx: 0,
        };
        let mut src = vec![0u8; 16];
        src[1..].copy_from_slice(&[10, 20, 30, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        let mut dst = vec![0u8; 4];
        model(&mut st, 2, &mut src, &mut dst, &mut |_| {});
        assert_eq!(st.frac, 0x8001); // 0x8000 + step 1
                                     // n == 1 with have == false: no src prefix write.
        let mut st = S {
            idx: 0,
            frac: 0,
            step: 0,
            prev: 0xAA,
            have: false,
            next_idx: 0,
        };
        let mut src = vec![0u8, 5, 7, 0];
        let mut dst = vec![0u8];
        model(&mut st, 1, &mut src, &mut dst, &mut |_| {});
        assert_eq!(src[0], 0);
        assert_eq!(dst[0], 4);
        assert_eq!(R627IL_57A22C_CALL_DECODE, 0x0058_2970);
        assert_eq!(R627IL_57A22C_ONE, 0xFFFF);
        assert_eq!(R627IL_57A22C_FLAG_OFF, 0x0F);
        assert_eq!(R627IL_57A22C_PREV_OFF, 0x0D);
        assert_eq!(R627IL_57A22C_NEXT_OFF, 0x10);
    }

    // -- 57BDFC --------------------------------------------------------------
    #[test]
    fn r627il_57bdfc_float_interp() {
        assert_eq!(R627IL_57AB434_DUMP, [R627IL_57AB434_BITS; 7]);
        assert_eq!(R627IL_57AB434_BITS, 0x3EEF_FF93_8D54_D68B);
        let scale = f64::from_bits(R627IL_57AB434_BITS);
        assert!((scale - 1.5258e-5).abs() < 1e-8);
        #[derive(Clone, Copy, Debug)]
        struct S {
            idx: i32,
            frac: u32,
            step: u32,
            prev: f32,
            have: bool,
            next_idx: u8,
        }
        fn model(
            st: &mut S,
            n: i32,
            src: &mut [f32],
            dst: &mut [f32],
            decode: &mut dyn FnMut(&mut S),
            scale: f64,
        ) -> usize {
            let mut base = 1usize;
            if st.have {
                src[0] = st.prev;
                base = 0;
            }
            let last = (n - 1) as usize;
            let mut decoded = 0usize;
            if n - 1 > 0 {
                decode(st);
                decoded += 1;
                st.frac &= 0xFFFF;
            }
            let w = (st.frac as f64) * scale;
            let a = src[base + st.idx as usize] as f64;
            let b = src[base + st.idx as usize + 1] as f64;
            dst[last] = (w * b + (1.0 - w) * a) as f32;
            st.prev = src[base + st.idx as usize + 1];
            let sum = st.frac.wrapping_add(st.step);
            st.frac = sum & 0xFFFF;
            st.have = true;
            st.idx = st.next_idx as i8 as i32;
            decoded
        }
        let mut st = S {
            idx: 1,
            frac: 0x8000,
            step: 0x4000,
            prev: 0.0,
            have: false,
            next_idx: 0,
        };
        let mut src = vec![0.0f32; 5];
        src[1..].copy_from_slice(&[1.0, 2.0, 4.0, 8.0]);
        let mut dst = vec![0.0f32; 2];
        let mut calls = 0usize;
        let d = model(&mut st, 2, &mut src, &mut dst, &mut |_| calls += 1, scale);
        assert_eq!(d, 1);
        assert_eq!(calls, 1);
        let w = 32768.0 * scale;
        let want = (w * 4.0 + (1.0 - w) * 2.0) as f32;
        assert!((dst[1] - want).abs() < 1e-5);
        assert!((dst[1] - 3.0).abs() < 0.01);
        assert_eq!(st.prev, 4.0);
        assert_eq!(st.frac, 0xC000);
        assert_eq!(st.idx, 0);
        assert!(st.have);
        // second call n == 1 uses the cached f32 from src[0].
        let mut dst2 = vec![0.0f32; 2];
        let d = model(&mut st, 1, &mut src, &mut dst2, &mut |_| calls += 1, scale);
        assert_eq!(d, 0);
        assert_eq!(src[0], 4.0);
        let w2 = 0xC000 as f64 * scale;
        let want2 = (w2 * 1.0 + (1.0 - w2) * 4.0) as f32;
        assert!((dst2[0] - want2).abs() < 1e-5);
        assert_eq!(st.prev, 1.0);
        assert_eq!(st.frac, 0);
        // frac is truncated to 16 bits after the decode helper (0x...8000).
        let mut st = S {
            idx: 1,
            frac: 0xFFFF_8000,
            step: 1,
            prev: 0.0,
            have: false,
            next_idx: 0,
        };
        let mut src = vec![0.0f32; 5];
        src[1..].copy_from_slice(&[1.0, 2.0, 4.0, 8.0]);
        let mut dst = vec![0.0f32; 2];
        model(&mut st, 2, &mut src, &mut dst, &mut |_| {}, scale);
        assert_eq!(st.frac, 0x8001);
        assert_eq!(R627IL_57BDFC_SCALE_EA, 0x005A_B434);
        assert_eq!(R627IL_57BDFC_FLAG_OFF, 0x15);
        assert_eq!(R627IL_57BDFC_PREV_OFF, 0x10);
        assert_eq!(R627IL_57BDFC_NEXT_OFF, 0x16);
    }

    // -- 52E460 --------------------------------------------------------------
    #[test]
    fn r627il_52e460_stream_lookup() {
        #[derive(Clone, Copy)]
        struct N {
            next: Option<usize>,
            tag4: u32,
            d124: u32,
            val: u32,
        }
        #[allow(clippy::too_many_arguments)]
        fn model(
            lookup_err: bool,
            v5_8: u32,
            v5_12: u32,
            nodes: &[N],
            head: usize,
            init_i: u32,
            pred: &mut dyn FnMut(u32, u32, u32) -> bool,
            log: &mut Vec<String>,
        ) -> u32 {
            log.push("52c700".into());
            if lookup_err {
                log.push(format!("4010e0({:#x})", R627IL_52E460_STR_INVALID));
                return 0;
            }
            if v5_8 == 0 {
                return 0;
            }
            log.push("enter".into());
            let v6 = v5_12;
            let mut i = init_i;
            let mut v4 = head;
            while let Some(v2) = nodes[v4].next {
                if nodes[v2].tag4 == 1 {
                    break;
                }
                let v8 = nodes[v2].d124;
                if pred(i, v8, v6) {
                    break;
                }
                i = v8;
                v4 = v2;
            }
            log.push("leave".into());
            nodes[v4].val
        }
        let nodes = [
            N {
                next: Some(1),
                tag4: 0,
                d124: 0x10,
                val: 111,
            },
            N {
                next: Some(2),
                tag4: 0,
                d124: 0x20,
                val: 222,
            },
            N {
                next: None,
                tag4: 0,
                d124: 0,
                val: 333,
            },
        ];
        let mut log = vec![];
        assert_eq!(
            model(true, 1, 9, &nodes, 0, 5, &mut |_, _, _| false, &mut log),
            0
        );
        assert!(log
            .iter()
            .any(|x| x == &format!("4010e0({:#x})", R627IL_52E460_STR_INVALID)));
        let mut log = vec![];
        assert_eq!(
            model(false, 0, 9, &nodes, 0, 5, &mut |_, _, _| false, &mut log),
            0
        );
        assert!(log == vec!["52c700".to_string()]);
        // head[0xc] -> node 1 with tag 1 -> break immediately, pred not consulted.
        let mut tagged = nodes;
        tagged[1].tag4 = 1;
        let mut seen = vec![];
        let mut log = vec![];
        let r = model(
            false,
            1,
            9,
            &tagged,
            0,
            5,
            &mut |a, b, c| {
                seen.push((a, b, c));
                false
            },
            &mut log,
        );
        assert_eq!(r, 111);
        assert!(seen.is_empty());
        assert!(log.contains(&"enter".to_string()));
        assert!(log.contains(&"leave".to_string()));
        // pred true on the first edge -> stops at the head.
        let mut seen = vec![];
        let r = model(
            false,
            1,
            9,
            &nodes,
            0,
            5,
            &mut |a, b, c| {
                seen.push((a, b, c));
                true
            },
            &mut vec![],
        );
        assert_eq!(r, 111);
        assert_eq!(seen, vec![(5, 0x20, 9)]);
        // pred false on the first edge, true on the second -> node 1's value.
        let mut seen = vec![];
        let mut n = 0;
        let r = model(
            false,
            1,
            9,
            &nodes,
            0,
            5,
            &mut |a, b, c| {
                seen.push((a, b, c));
                n += 1;
                n == 2
            },
            &mut vec![],
        );
        assert_eq!(r, 222);
        assert_eq!(seen, vec![(5, 0x20, 9), (0x20, 0, 9)]);
        // pred always false -> walks to the tail and returns its value.
        let r = model(false, 1, 9, &nodes, 0, 5, &mut |_, _, _| false, &mut vec![]);
        assert_eq!(r, 333);
        // Starting at node 1.
        let r = model(false, 1, 9, &nodes, 1, 5, &mut |_, _, _| false, &mut vec![]);
        assert_eq!(r, 333);
        assert_eq!(R627IL_52E460_CALL_PRED, 0x52C760);
        assert_eq!(R627IL_52E460_OFF_NODE_VAL, 0x124);
        assert_eq!(R627IL_52E460_OFF_NODE_TAG, 0x04);
    }

    // -- 559580 --------------------------------------------------------------
    #[test]
    fn r627il_559580_resolve_addr() {
        #[allow(clippy::too_many_arguments)]
        fn model(
            a1_port: u16,
            host: Option<&str>,
            inet: Option<u32>,
            hostent: Option<(&[u8], u16)>,
            a4: u32,
            buf: &mut [u8; 20],
            log: &mut Vec<String>,
        ) -> i32 {
            let Some(h) = host else { return 0 };
            if h.is_empty() || h.ends_with('.') {
                return 0;
            }
            log.push(format!("inet_addr({h})"));
            // 547C8C zeroes 0x14 bytes, then AF_INET is stored.
            *buf = [0u8; 20];
            buf[0..2].copy_from_slice(&2u16.to_le_bytes());
            if let Some(addr) = inet {
                buf[4..8].copy_from_slice(&addr.to_le_bytes());
            } else {
                log.push("gethostbyname".into());
                let Some((bytes, hlen)) = hostent else {
                    return 0;
                };
                let n = if hlen >= 4 { 4usize } else { hlen as usize };
                buf[4..4 + n].copy_from_slice(&bytes[..n]);
            }
            let port = if a4 != 0 { a4 as u16 } else { a1_port };
            buf[2..4].copy_from_slice(&port.swap_bytes().to_le_bytes());
            1
        }
        let mut buf = [0xAAu8; 20];
        let mut log = vec![];
        // invalid names return 0 before touching the sockaddr.
        for host in [None, Some(""), Some("example.")] {
            let mut b = [0xAAu8; 20];
            assert_eq!(model(80, host, Some(1), None, 0, &mut b, &mut log), 0);
            assert_eq!(b, [0xAAu8; 20]);
        }
        // numeric address path.
        assert_eq!(
            model(
                80,
                Some("127.0.0.1"),
                Some(0x0100_007F),
                None,
                0,
                &mut buf,
                &mut log
            ),
            1
        );
        assert_eq!(&buf[0..2], &[2, 0]);
        assert_eq!(&buf[2..4], &80u16.swap_bytes().to_le_bytes());
        assert_eq!(&buf[4..8], &[0x7F, 0, 0, 1]);
        assert!(log.iter().any(|x| x == "inet_addr(127.0.0.1)"));
        // a4 overrides the port.
        let mut buf = [0u8; 20];
        model(
            80,
            Some("1.2.3.4"),
            Some(0x0403_0201),
            None,
            8080,
            &mut buf,
            &mut vec![],
        );
        assert_eq!(&buf[2..4], &8080u16.swap_bytes().to_le_bytes());
        // hostname path: h_length is clamped to 4, copy from h_addr_list[0].
        let mut buf = [0u8; 20];
        assert_eq!(
            model(
                1234,
                Some("host"),
                None,
                Some((&[1, 2, 3, 4, 5], 16)),
                0,
                &mut buf,
                &mut log
            ),
            1
        );
        assert_eq!(&buf[4..8], &[1, 2, 3, 4]);
        assert_eq!(&buf[2..4], &1234u16.swap_bytes().to_le_bytes());
        // h_length 2 copies only two bytes.
        let mut buf = [0xFFu8; 20];
        model(
            1,
            Some("host"),
            None,
            Some((&[9, 8, 7, 6], 2)),
            0,
            &mut buf,
            &mut vec![],
        );
        assert_eq!(&buf[4..8], &[9, 8, 0, 0]);
        // gethostbyname failure -> 0 (AF_INET zeroing already happened).
        let mut buf = [0u8; 20];
        assert_eq!(
            model(80, Some("nohost"), None, None, 0, &mut buf, &mut log),
            0
        );
        assert_eq!(&buf[0..2], &[2, 0]);
        assert_eq!(R627IL_559580_SOCKADDR_LEN, 0x14);
        assert_eq!(R627IL_559580_AF_INET, 2);
        assert_eq!(R627IL_559580_DOT, b'.');
        assert_eq!(R627IL_559580_MAX_ADDR, 4);
    }

    // -- 47D5D0 --------------------------------------------------------------
    #[test]
    fn r627il_47d5d0_menu_init() {
        assert_eq!(R627IL_47D5D0_7C4D40_DUMP, [0u32; 7]);
        assert_eq!(R627IL_47D5D0_7C4BF4_DUMP, [0u32; 7]);
        assert_eq!(R627IL_47D5D0_68C810_DUMP, [0u32; 7]);
        assert_eq!(R627IL_47D5D0_68C80C_DUMP, [0u32; 7]);
        assert_eq!(R627IL_47D5D0_82651C_DUMP, [0u32; 7]);
        assert_eq!(R627IL_47D5D0_5B3860_WORDS_DUMP, [1u16; 8]);
        assert_eq!(R627IL_47D5D0_5B3862_DUMP, [1u16; 7]);
        assert_eq!(R627IL_47D5D0_7C4B30_STR, b"River");
        assert_eq!(R627IL_47D5D0_7C4B30_U32, u32::from_le_bytes(*b"Rive"));
        #[derive(Clone, Copy, Default, PartialEq, Debug)]
        struct It {
            on: u8,
            fn84: u32,
            show58: u32,
        }
        #[derive(Default)]
        struct G {
            g7c4d40: u32,
            g82651c: u32,
            g68c810: u32,
            g68c80c: u32,
            g7c4bf4: u32,
            w5b3862: u16,
            log: Vec<String>,
        }
        fn model(g: &mut G, items: &mut [It; 3]) -> i32 {
            g.log.push(format!(
                "fill({:#x},{},{:#x})",
                R627IL_47D5D0_FILL_EA, R627IL_47D5D0_FILL_BYTE, R627IL_47D5D0_FILL_LEN
            ));
            if g.g7c4d40 != 0 {
                g.w5b3862 = 0;
                if g.g7c4bf4 == 3 {
                    g.g68c810 = 0;
                    g.g7c4bf4 = 0;
                }
            }
            g.log.push("47d4c0".into());
            g.g68c80c = g.g68c810;
            g.log.push("47d370".into());
            g.log.push("47ee80(SetPlayername1)".into());
            if g.g82651c == 2 {
                items[0].on |= 1;
            }
            items[0].fn84 = R627IL_47D5D0_CB_PLAYER;
            g.log.push("47ee80(ShowPlayername)".into());
            items[1].show58 = 0x007C_4B30;
            g.log.push("47ee80(Escape)".into());
            items[2].fn84 = R627IL_47D5D0_CB_ESCAPE;
            g.log.push("45f2b0".into());
            0
        }
        // captured dump globals: all zero.
        let mut g = G::default();
        let mut it = [It::default(); 3];
        assert_eq!(model(&mut g, &mut it), 0);
        assert_eq!(g.w5b3862, 0);
        assert_eq!(g.g68c810, 0);
        assert_eq!(g.g68c80c, 0);
        assert_eq!(g.g7c4bf4, 0);
        assert_eq!(it[0].on, 0);
        assert_eq!(it[0].fn84, 0x48F8D0);
        assert_eq!(it[1].show58, 0x7C4B30);
        assert_eq!(it[2].fn84, 0x47D2F0);
        assert_eq!(g.log.iter().filter(|x| *x == "45f2b0").count(), 1);
        // 82651C == 2 enables the player item.
        let mut g = G {
            g82651c: 2,
            ..Default::default()
        };
        let mut it = [It::default(); 3];
        model(&mut g, &mut it);
        assert_eq!(it[0].on, 1);
        // g7c4d40 != 0 and mode == 3: word=0, 68C810=0, mode=0.
        let mut g = G {
            g7c4d40: 1,
            g7c4bf4: 3,
            g68c810: 42,
            g68c80c: 7,
            ..Default::default()
        };
        let mut it = [It::default(); 3];
        model(&mut g, &mut it);
        assert_eq!((g.w5b3862, g.g68c810, g.g7c4bf4, g.g68c80c), (0, 0, 0, 0));
        // g7c4d40 != 0, mode != 3: only the word is cleared.
        let mut g = G {
            g7c4d40: 1,
            g7c4bf4: 2,
            g68c810: 42,
            g68c80c: 7,
            ..Default::default()
        };
        let mut it = [It::default(); 3];
        model(&mut g, &mut it);
        assert_eq!((g.w5b3862, g.g68c810, g.g7c4bf4, g.g68c80c), (0, 42, 2, 42));
        // g7c4d40 == 0: word_5B3862 and mode untouched, 68C80C copies 68C810.
        let mut g = G {
            g7c4d40: 0,
            g7c4bf4: 3,
            g68c810: 0x55,
            g68c80c: 7,
            w5b3862: 0x77,
            ..Default::default()
        };
        let mut it = [It::default(); 3];
        model(&mut g, &mut it);
        assert_eq!(
            (g.w5b3862, g.g68c810, g.g7c4bf4, g.g68c80c),
            (0x77, 0x55, 3, 0x55)
        );
        assert_eq!(R627IL_47D5D0_CALL_FILL, 0x546C10);
        assert_eq!(R627IL_47D5D0_FILL_EA, 0x5B3860);
    }

    // -- 4A11D0 --------------------------------------------------------------
    #[test]
    fn r627il_4a11d0_setup_choice() {
        assert_eq!(R627IL_4A11D0_825820_DUMP, [0u32; 7]);
        fn model(
            a1: i32,
            v6: i32,
            cmp_setup: bool,
            cmp_rnetlog: bool,
            g: &mut u32,
            out: &mut u8,
            log: &mut Vec<String>,
        ) -> i32 {
            *out = 0;
            if a1 == 3 {
                *out = 1;
                return 2;
            }
            if a1 != 1 {
                return 2;
            }
            let _unused = if v6 < 0 || a1 >= v6 { 2 } else { 0x77 };
            *out = 1;
            if v6 == 1 {
                return 2;
            }
            log.push("492550".into());
            if cmp_setup {
                *g = 1;
            } else if cmp_rnetlog {
                *g = 3;
                return 10;
            } else {
                *g = 2;
            }
            10
        }
        let mut v = 0u8;
        let mut g = 0u32;
        // a1 == 3 -> out=1, return 2, g unchanged.
        assert_eq!(model(3, 0, false, false, &mut g, &mut v, &mut vec![]), 2);
        assert_eq!((v, g), (1, 0));
        // other a1 -> out=0, return 2.
        for a1 in [0i32, 2, 4, -1] {
            let mut v = 0xAAu8;
            assert_eq!(model(a1, 0, false, false, &mut g, &mut v, &mut vec![]), 2);
            assert_eq!(v, 0);
        }
        // a1 == 1, v6 == 1 -> out=1, return 2 without calling 492550.
        let mut v = 0u8;
        let mut log = vec![];
        assert_eq!(model(1, 1, true, true, &mut g, &mut v, &mut log), 2);
        assert_eq!(v, 1);
        assert!(log.is_empty());
        // a1 == 1, v6 != 1 -> Setup / rnetlog / other.
        for (setup, rnet, want_g) in [(true, false, 1u32), (false, true, 3), (false, false, 2)] {
            let mut g = 0u32;
            let mut v = 0u8;
            assert_eq!(model(1, 5, setup, rnet, &mut g, &mut v, &mut vec![]), 10);
            assert_eq!((v, g), (1, want_g));
        }
        // v6 == 0 still goes through 492550 (the v7=2 local is dead).
        let mut g = 0u32;
        let mut v = 0u8;
        assert_eq!(model(1, 0, true, false, &mut g, &mut v, &mut vec![]), 10);
        assert_eq!((v, g), (1, 1));
        // v6 < 0 too.
        let mut g = 0u32;
        let mut v = 0u8;
        assert_eq!(model(1, -3, false, false, &mut g, &mut v, &mut vec![]), 10);
        assert_eq!(g, 2);
        assert_eq!(R627IL_4A11D0_CALL_CMP, 0x547580);
        assert_eq!(R627IL_4A11D0_OFF_TOPIC, 0x14);
    }

    // -- 55DA00 --------------------------------------------------------------
    #[test]
    fn r627il_55da00_slot_finish() {
        assert_ne!(R627IL_55DA00_9EDAF0_DUMP[0], R627IL_55DA00_9EDAF0_DUMP[5]);
        assert_eq!(R627IL_55DA00_SLOT0_DUMP, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R627IL_55DA00_SLOT6_DUMP, [0u32; 7]);
        assert_eq!(R627IL_55DA00_SLOT8_DUMP, [3, 3, 3, 3, 3, 0, 3]);
        assert_eq!(R627IL_55DA00_SLOT15_DUMP, [1, 1, 1, 1, 1, 0, 1]);
        // dump the 11-way status jump table: 0,4,6,8,9 -> label6; 2,3 -> match;
        // 1,5,7,10 -> skip.
        for (st, &t) in R627IL_55DA00_JT.iter().enumerate() {
            let want = match st {
                0 | 4 | 6 | 8 | 9 => R627IL_55DA00_LABEL6,
                2 | 3 => R627IL_55DA00_GMATCH,
                1 | 5 | 7 | 10 => R627IL_55DA00_GSKIP,
                _ => panic!("status {st} out of table"),
            };
            assert_eq!(t, want, "status={st}");
        }
        assert_eq!(
            R627IL_55DA00_JT
                .iter()
                .filter(|&&x| x == R627IL_55DA00_LABEL6)
                .count(),
            5
        );
        assert_eq!(
            R627IL_55DA00_JT
                .iter()
                .filter(|&&x| x == R627IL_55DA00_GMATCH)
                .count(),
            2
        );
        #[derive(Clone, Default)]
        struct Rec {
            status: u32,
            flags: u8,
            f4: u32,
            f1c: u32,
            cb20: u32,
        }
        #[allow(clippy::too_many_arguments)]
        fn model(
            slot_active: bool,
            slot_f18: u32,
            rec_id: u32,
            mut rec: Option<&mut Rec>,
            v7_0: bool,
            e610_ret: u32,
            e120_ret: bool,
            log: &mut Vec<String>,
        ) -> (u32, bool, u32) {
            let mut v4 = 0u32;
            if slot_active {
                v4 = e610_ret;
                log.push("56e610".into());
            }
            let mut result = 0u32;
            if let Some(r) = rec.as_mut() {
                log.push("55d240".into());
                result = rec_id;
                if v7_0 {
                    let st = r.status;
                    let is_label6 = matches!(st, 0 | 2 | 3 | 4 | 6 | 8 | 9);
                    let is_match = matches!(st, 2 | 3);
                    let eq = rec_id == slot_f18;
                    if is_match && eq {
                        log.push("567c00".into());
                    }
                    if is_label6 {
                        r.flags |= R627IL_55DA00_FLAG2;
                        log.push("|=2".into());
                        if e120_ret {
                            log.push("56df30".into());
                            if r.cb20 != 0 {
                                r.flags |= R627IL_55DA00_FLAG8;
                                log.push(format!("cb20({:#x},{:#x})", r.f4, r.f1c));
                            }
                        }
                    }
                }
            } else {
                log.push("55d240->0".into());
            }
            if slot_active {
                log.push(format!("56e630(v4={v4})"));
                return (0xE630, true, v4);
            }
            (result, false, 0)
        }
        // table-driven over status 0..=12.
        for st in 0u32..=12 {
            let mut r = Rec {
                status: st,
                flags: 0,
                f4: 0x111,
                f1c: 0x222,
                cb20: 0x333,
            };
            let mut log = vec![];
            let (ret, _, _) = model(false, 0x6000, 0x6000, Some(&mut r), true, 0, true, &mut log);
            assert_eq!(ret, 0x6000, "st={st}");
            let label6 = matches!(st, 0 | 2 | 3 | 4 | 6 | 8 | 9);
            assert_eq!(r.flags & 2 != 0, label6, "st={st}");
            assert_eq!(log.iter().any(|x| x == "56df30"), label6, "st={st}");
            assert_eq!(
                log.iter().filter(|x| *x == "cb20(0x111,0x222)").count(),
                usize::from(label6),
                "st={st}"
            );
            assert_eq!(
                log.iter().any(|x| x == "567c00"),
                st == 2 || st == 3,
                "st={st}"
            );
        }
        // match branch calls 567c00 only when rec == slot[6].
        for (rec_id, want) in [(0x6000u32, true), (0x6001, false)] {
            let mut r = Rec {
                status: 2,
                ..Default::default()
            };
            let mut log = vec![];
            model(false, 0x6000, rec_id, Some(&mut r), true, 0, true, &mut log);
            assert_eq!(log.iter().any(|x| x == "567c00"), want, "rec_id={rec_id}");
        }
        // e120 == false -> only the |=2 flag, no 56df30/cb20.
        let mut r = Rec {
            status: 0,
            flags: 0,
            f4: 1,
            f1c: 2,
            cb20: 3,
        };
        let mut log = vec![];
        model(false, 0, 0x6000, Some(&mut r), true, 0, false, &mut log);
        assert_eq!(r.flags & 2, 2);
        assert!(!log.iter().any(|x| x == "56df30"));
        // cb20 == 0 -> no callback log.
        let mut r = Rec {
            status: 0,
            flags: 0,
            f4: 1,
            f1c: 2,
            cb20: 0,
        };
        let mut log = vec![];
        model(false, 0, 0x6000, Some(&mut r), true, 0, true, &mut log);
        assert_eq!(r.flags & 2, 2);
        assert!(log.iter().any(|x| x == "56df30"));
        assert!(!log.iter().any(|x| x.starts_with("cb20")));
        // v7[0] == 0 -> no status handling at all.
        let mut r = Rec {
            status: 0,
            ..Default::default()
        };
        let mut log = vec![];
        model(false, 0, 0x6000, Some(&mut r), false, 0, true, &mut log);
        assert_eq!(r.flags, 0);
        assert!(!log.iter().any(|x| x == "56df30"));
        // no record -> return 0 (and no unlock without slot).
        let (ret, e630, _) = model(false, 0, 0, None, true, 0, true, &mut vec![]);
        assert_eq!((ret, e630), (0, false));
        // active slot: e610 before, e630(v4) after; e630 gets the e610 result.
        let mut r = Rec {
            status: 0,
            ..Default::default()
        };
        let mut log = vec![];
        let (ret, e630, v4) = model(true, 7, 0x6000, Some(&mut r), true, 0xCAFE, true, &mut log);
        assert_eq!((ret, e630, v4), (0xE630, true, 0xCAFE));
        assert!(log.contains(&"56e610".to_string()));
        assert_eq!(log.last().unwrap(), &format!("56e630(v4={})", 0xCAFE));
        assert_eq!(R627IL_55DA00_STRIDE, 104);
        assert_eq!(R627IL_55DA00_MASK, 0x1F);
    }

    // -- 557870 --------------------------------------------------------------
    #[test]
    fn r627il_557870_unregister() {
        assert_eq!(R627IL_557870_5C579C_DUMP, [0u32; 7]);
        assert_eq!(R627IL_557870_5C57A0_DUMP, [0u32; 7]);
        assert_eq!(R627IL_557870_TABLE_DUMP, [[0u32; 7]; 4]);
        fn model(
            a1: u32,
            a2: u32,
            live: u32,
            refs: &mut u32,
            entries: &mut Vec<u32>,
            count: &mut u32,
            out4c: &mut u32,
            cbs: &mut Vec<(u32, u32, u32)>,
            log: &mut Vec<String>,
        ) -> i32 {
            if live == 0 || *refs == 0 {
                *out4c = 0;
                return 1;
            }
            log.push("enter".into());
            let mut idx = 0usize;
            if a1 != entries[0] {
                let mut eax = 0usize;
                let mut edx = 0usize;
                while eax < *count as usize * 0x20 {
                    // dword_9EC3B0[8*edx] is entry edx+1 (the table base is +0x20).
                    let v8 = entries[edx + 1];
                    eax += 0x20;
                    edx += 1;
                    if a1 == v8 {
                        break;
                    }
                }
                idx = edx;
            }
            *count -= 1;
            *refs -= 1;
            entries.remove(idx);
            *out4c = 0;
            log.push("leave".into());
            cbs.push((a1, a2, idx as u32));
            1
        }
        // early return: live==0 or refs==0 -> slot cleared, return 1, no lock.
        for (live, refs0) in [(0u32, 1u32), (1, 0)] {
            let mut refs = refs0;
            let mut entries = vec![1u32, 2, 3, 0];
            let mut count = 3u32;
            let mut out4c = 9u32;
            let mut cbs = vec![];
            let mut log = vec![];
            assert_eq!(
                model(
                    1,
                    42,
                    live,
                    &mut refs,
                    &mut entries,
                    &mut count,
                    &mut out4c,
                    &mut cbs,
                    &mut log
                ),
                1
            );
            assert_eq!((refs, count, out4c), (refs0, 3, 0));
            assert!(cbs.is_empty());
            assert!(log.is_empty());
        }
        // remove middle entry B (idx 1).
        let mut refs = 5u32;
        let mut entries = vec![0xA1, 0xB2, 0xC3, 0];
        let mut count = 3u32;
        let mut out4c = 9u32;
        let mut cbs = vec![];
        let mut log = vec![];
        assert_eq!(
            model(
                0xB2,
                42,
                1,
                &mut refs,
                &mut entries,
                &mut count,
                &mut out4c,
                &mut cbs,
                &mut log
            ),
            1
        );
        assert_eq!(entries, vec![0xA1, 0xC3, 0]);
        assert_eq!((count, refs, out4c), (2, 4, 0));
        assert_eq!(cbs, vec![(0xB2, 42, 1)]);
        assert_eq!(log, vec!["enter".to_string(), "leave".to_string()]);
        // remove head entry A -> idx 0.
        let mut refs = 3u32;
        let mut entries = vec![0xA1, 0xB2, 0xC3, 0];
        let mut count = 3u32;
        let mut out4c = 9u32;
        let mut cbs = vec![];
        model(
            0xA1,
            7,
            1,
            &mut refs,
            &mut entries,
            &mut count,
            &mut out4c,
            &mut cbs,
            &mut vec![],
        );
        assert_eq!(entries, vec![0xB2, 0xC3, 0]);
        assert_eq!(cbs, vec![(0xA1, 7, 0)]);
        // remove tail entry C -> idx 2.
        let mut refs = 3u32;
        let mut entries = vec![0xA1, 0xB2, 0xC3, 0];
        let mut count = 3u32;
        let mut out4c = 9u32;
        let mut cbs = vec![];
        model(
            0xC3,
            7,
            1,
            &mut refs,
            &mut entries,
            &mut count,
            &mut out4c,
            &mut cbs,
            &mut vec![],
        );
        assert_eq!(entries, vec![0xA1, 0xB2, 0]);
        assert_eq!(cbs, vec![(0xC3, 7, 2)]);
        // single-entry table.
        let mut refs = 1u32;
        let mut entries = vec![0x55, 0];
        let mut count = 1u32;
        let mut out4c = 9u32;
        let mut cbs = vec![];
        model(
            0x55,
            1,
            1,
            &mut refs,
            &mut entries,
            &mut count,
            &mut out4c,
            &mut cbs,
            &mut vec![],
        );
        assert_eq!((entries.len(), count, refs), (1, 0, 0));
        assert_eq!(entries, vec![0]);
        assert_eq!(cbs, vec![(0x55, 1, 0)]);
        assert_eq!(R627IL_557870_ENTRY_STRIDE, 0x20);
        assert_eq!(R627IL_557870_OFF_REFS, 0xB0);
        assert_eq!(R627IL_557870_OFF_LINK, 0x50);
        assert_eq!(R627IL_557870_OFF_SLOT, 0x4C);
    }

    // -- 53D300 --------------------------------------------------------------
    #[test]
    fn r627il_53d300_event_kind() {
        assert_eq!(R627IL_53D300_852960_DUMP, [0u32; 7]);
        #[allow(clippy::too_many_arguments)]
        fn model(
            a3: u32,
            a2_first: u32,
            a2_64: bool,
            g960: u32,
            r910: u32,
            rca20: u32,
            rc960: u32,
            p60: bool,
            log: &mut Vec<String>,
        ) -> u32 {
            if a2_64 {
                log.push("53c8f0".into());
            }
            if a3 == 0 {
                log.push(format!("547c8c({:#x})", R627IL_53D300_ZERO_LEN));
                log.push(format!("548660({:#x})", R627IL_53D300_COPY_LEN));
                if g960 == a2_first {
                    log.push("53d190".into());
                }
                log.push("53c910".into());
                return r910;
            }
            if a3 == 1 {
                if g960 == a2_first {
                    log.push(format!("517360({},0,0)", R627IL_53D300_EVENT_ARG));
                }
                log.push("53ca20".into());
                return rca20;
            }
            if a3 == 2 {
                if g960 == a2_first {
                    log.push("53d060".into());
                    if p60 {
                        log.push("53d190".into());
                    }
                }
                log.push("53c960".into());
                return rc960;
            }
            a3
        }
        // kind 0: zero 0x78, copy 0x68, conditional 53D190, then 53C910.
        let mut log = vec![];
        assert_eq!(model(0, 7, false, 7, 0x910, 0, 0, false, &mut log), 0x910);
        assert_eq!(
            log,
            vec!["547c8c(0x78)", "548660(0x68)", "53d190", "53c910"]
        );
        let mut log = vec![];
        assert_eq!(model(0, 7, false, 8, 0x910, 0, 0, false, &mut log), 0x910);
        assert!(!log.iter().any(|x| x == "53d190"));
        // kind 1: 517360(15,0,0) only when the first dword matches, then 53CA20.
        let mut log = vec![];
        assert_eq!(model(1, 7, false, 7, 0, 0xCA20, 0, false, &mut log), 0xCA20);
        assert!(log.contains(&"517360(15,0,0)".to_string()));
        assert!(log.contains(&"53ca20".to_string()));
        let mut log = vec![];
        assert_eq!(model(1, 7, false, 8, 0, 0xCA20, 0, false, &mut log), 0xCA20);
        assert!(!log.iter().any(|x| x.starts_with("517360")));
        assert!(log.contains(&"53ca20".to_string()));
        // kind 2: 53D060 on a2+0x24 when equal; 53D190 when that returns nonzero.
        let mut log = vec![];
        assert_eq!(model(2, 7, false, 7, 0, 0, 0xC960, false, &mut log), 0xC960);
        assert!(log.contains(&"53d060".to_string()));
        assert!(!log.iter().any(|x| x == "53d190"));
        let mut log = vec![];
        assert_eq!(model(2, 7, false, 7, 0, 0, 0xC960, true, &mut log), 0xC960);
        assert!(log.contains(&"53d060".to_string()));
        assert!(log.contains(&"53d190".to_string()));
        let mut log = vec![];
        assert_eq!(model(2, 7, false, 8, 0, 0, 0xC960, true, &mut log), 0xC960);
        assert!(!log.iter().any(|x| x.starts_with("53d0")));
        assert!(log.contains(&"53c960".to_string()));
        // kind >= 3: returns a3 unchanged; still calls 53C8F0 when a2[0x64] != 0.
        for a3 in [3u32, 4, 0x77, 0xFFFF_FFFF] {
            let mut log = vec![];
            assert_eq!(model(a3, 7, false, 7, 1, 1, 1, true, &mut log), a3);
            assert!(log.is_empty());
        }
        let mut log = vec![];
        assert_eq!(model(3, 7, true, 7, 0, 0, 0, false, &mut log), 3);
        assert_eq!(log, vec!["53c8f0".to_string()]);
        let mut log = vec![];
        model(0, 7, true, 7, 0, 0, 0, false, &mut log);
        assert_eq!(log[0], "53c8f0");
        assert_eq!(R627IL_53D300_OFF_64, 0x64);
        assert_eq!(R627IL_53D300_OFF_SUB, 0x24);
    }

    // -- 48B550 --------------------------------------------------------------
    #[test]
    fn r627il_48b550_cell_names() {
        #[allow(clippy::too_many_arguments)]
        fn model(
            counts: &[u32; 10],
            cells: &mut Vec<(u32, u32, String)>,
            allocs: &mut Vec<usize>,
            log: &mut Vec<String>,
        ) -> i32 {
            log.push("489690(1)".into());
            for i in 0..10usize {
                log.push(format!("489410({i})"));
                let mut j = 0u32;
                loop {
                    let n = counts[i];
                    if n <= j {
                        break;
                    }
                    let s = format!("Cell({i},{j})");
                    log.push(format!(
                        "sprintf({:#x},\"{}\")",
                        R627IL_48B550_STR_CELL, "Cell(%d,%d)"
                    ));
                    let len = s.len() + 1;
                    log.push(format!("545990({:#x},{len})", R627IL_48B550_STR_EMPTY));
                    allocs.push(len);
                    cells.push((i as u32, j, s));
                    log.push(format!("489130({i},{j},1)"));
                    j += 1;
                }
            }
            0
        }
        let counts = [1u32, 2, 0, 0, 0, 0, 0, 0, 0, 0];
        let mut cells = vec![];
        let mut allocs = vec![];
        let mut log = vec![];
        assert_eq!(model(&counts, &mut cells, &mut allocs, &mut log), 0);
        let names: Vec<String> = cells.iter().map(|c| c.2.clone()).collect();
        assert_eq!(names, vec!["Cell(0,0)", "Cell(1,0)", "Cell(1,1)"]);
        assert_eq!(
            cells.iter().map(|c| (c.0, c.1)).collect::<Vec<_>>(),
            vec![(0, 0), (1, 0), (1, 1)]
        );
        assert_eq!(allocs, vec![10, 10, 10]);
        assert!(log.contains(&"489130(1,1,1)".to_string()));
        assert!(log.contains(&"489130(0,0,1)".to_string()));
        assert_eq!(log.iter().filter(|x| x.starts_with("489410(")).count(), 10);
        // all-zero counts: only the 10 row probes.
        let zero = [0u32; 10];
        let mut cells = vec![];
        let mut allocs = vec![];
        let mut log = vec![];
        model(&zero, &mut cells, &mut allocs, &mut log);
        assert!(cells.is_empty());
        assert!(allocs.is_empty());
        assert_eq!(log.iter().filter(|x| *x == "489690(1)").count(), 1);
        // outer loop is bounded by 10 rows regardless of the per-row count.
        let mut many = [0u32; 10];
        many[9] = 3;
        let mut cells = vec![];
        let mut allocs = vec![];
        let mut log = vec![];
        model(&many, &mut cells, &mut allocs, &mut log);
        assert_eq!(cells.len(), 3);
        assert!(cells.iter().all(|c| c.0 == 9));
        assert_eq!(allocs, vec![10, 10, 10]);
        assert_eq!(R627IL_48B550_ROWS, 10);
        assert_eq!(R627IL_48B550_BUF_BYTES, 0x3C);
        assert_eq!(R627IL_48B550_CALL_ALLOC, 0x0054_5990);
    }

    // -- 514070 --------------------------------------------------------------
    #[test]
    fn r627il_514070_select_buttons() {
        assert_eq!(R627IL_514070_8526B0_DUMP, [0u32; 7]);
        #[derive(Clone, Copy, Default, PartialEq, Debug)]
        struct It {
            found: bool,
            on: u8,
        }
        fn model(test_ok: bool, v8: u32, it: &mut [It; 5], log: &mut Vec<String>) -> u32 {
            log.push("4e5560".into());
            if !test_ok {
                return 0;
            }
            log.push("4e5530".into());
            if v8 == 0 {
                for k in [0usize, 1] {
                    if it[k].found {
                        it[k].on |= 1;
                    }
                }
            } else {
                for k in [2usize, 3] {
                    if it[k].found {
                        it[k].on &= !1;
                    }
                }
            }
            if it[4].found {
                if v8 >= R627IL_514070_CREATE_MIN {
                    it[4].on |= 1;
                } else {
                    it[4].on &= !1;
                }
            }
            0
        }
        let all = |on: u8| [It { found: true, on }; 5];
        // test fails -> return 0, nothing touched, only 4E5560 logged.
        let mut it = all(0);
        let mut log = vec![];
        assert_eq!(model(false, 0, &mut it, &mut log), 0);
        assert!(it.iter().all(|x| x.on == 0));
        assert_eq!(log, vec!["4e5560".to_string()]);
        // v8 == 0 -> select/delete (branch 0) set on-bit; create cleared (<9).
        let mut it = all(0);
        assert_eq!(model(true, 0, &mut it, &mut vec![]), 0);
        assert_eq!(
            [it[0].on, it[1].on, it[2].on, it[3].on, it[4].on],
            [1, 1, 0, 0, 0]
        );
        // v8 != 0 -> select/delete (branch 1) clear the on-bit.
        let mut it = all(1);
        model(true, 5, &mut it, &mut vec![]);
        assert_eq!(
            [it[0].on, it[1].on, it[2].on, it[3].on, it[4].on],
            [1, 1, 0, 0, 0]
        );
        // create needs v8 >= 9.
        for (v8, want) in [(8u32, 0u8), (9, 1), (10, 1)] {
            let mut it = all(0);
            model(true, v8, &mut it, &mut vec![]);
            assert_eq!(it[4].on, want, "v8={v8}");
        }
        // missing item -> skipped without touching the other entries.
        let mut it = all(0);
        it[0].found = false;
        it[4].found = false;
        model(true, 0, &mut it, &mut vec![]);
        assert_eq!([it[0].on, it[1].on, it[4].on], [0, 1, 0]);
        assert_eq!(R627IL_514070_CREATE_MIN, 9);
        assert_eq!(R627IL_514070_FLAG_OFF, 8);
    }

    // -- 4A92F0 --------------------------------------------------------------
    #[test]
    fn r627il_4a92f0_text_layout() {
        fn get_u16(b: &[u8], o: usize) -> u16 {
            u16::from_le_bytes([b[o], b[o + 1]])
        }
        fn put_u16(b: &mut [u8], o: usize, v: u16) {
            b[o..o + 2].copy_from_slice(&v.to_le_bytes());
        }
        #[allow(clippy::too_many_arguments)]
        fn model(
            a: &mut [u8],
            font: u32,
            a2: u32,
            has_d6c: bool,
            text_byte: u8,
            metric: &mut dyn FnMut(u32, u32, &str) -> i32,
            log: &mut Vec<String>,
        ) -> i32 {
            let mut v11 = 0i32;
            if a[R627IL_4A92F0_OFF_FLAG5E as usize] != 0 {
                let r = metric(font, a2, "font") as i16 as i32;
                v11 = r + R627IL_4A92F0_CONST_10;
            }
            let wc = get_u16(a, R627IL_4A92F0_OFF_0C as usize) as i32;
            put_u16(
                a,
                R627IL_4A92F0_OFF_28 as usize,
                (wc.wrapping_add(v11)) as u16,
            );
            let we = get_u16(a, R627IL_4A92F0_OFF_0E as usize);
            put_u16(a, R627IL_4A92F0_OFF_26 as usize, we);
            put_u16(a, R627IL_4A92F0_OFF_2C as usize, R627IL_4A92F0_CONST_14);
            let v7 = metric(font, a2, "font") as i16 as i32;
            let mut v8 = 0i32;
            if has_d6c {
                let s = if get_u16(a, R627IL_4A92F0_OFF_BUF5C as usize) != 0 {
                    let start = R627IL_4A92F0_OFF_BUF74 as usize;
                    let end = a[start..]
                        .iter()
                        .position(|&c| c == 0)
                        .map(|n| start + n)
                        .unwrap_or(a.len());
                    log.push(format!(
                        "metric(buf74,\"{}\")",
                        String::from_utf8_lossy(&a[start..end])
                    ));
                    String::from_utf8_lossy(&a[start..end]).into_owned()
                } else {
                    log.push(format!("sprintf(\"{}\",{text_byte})", "%d"));
                    format!("{text_byte}")
                };
                v8 = metric(u32::MAX, a2, &s) as i16 as i32;
            }
            put_u16(
                a,
                R627IL_4A92F0_OFF_2A as usize,
                (v8.wrapping_add(v7)) as u16,
            );
            0
        }
        let mut a = vec![0u8; 0x80];
        put_u16(&mut a, 0x0C, 100);
        put_u16(&mut a, 0x0E, 30);
        a[0x5E] = 1;
        let mut calls = vec![];
        let mut log = vec![];
        let r = model(
            &mut a,
            0x0058_0000,
            0xEC,
            true,
            7,
            &mut |eax, ecx, s| {
                calls.push((eax, ecx, s.to_string()));
                if eax == 0x0058_0000 {
                    12
                } else {
                    9
                }
            },
            &mut log,
        );
        assert_eq!(r, 0);
        assert_eq!(get_u16(&a, 0x28), 122); // 100 + (12 + 10)
        assert_eq!(get_u16(&a, 0x26), 30);
        assert_eq!(get_u16(&a, 0x2C), 20);
        assert_eq!(get_u16(&a, 0x2A), 21); // 12 + 9
        assert_eq!(
            calls,
            vec![
                (0x0058_0000, 0xEC, "font".to_string()),
                (0x0058_0000, 0xEC, "font".to_string()),
                (u32::MAX, 0xEC, "7".to_string()),
            ]
        );
        assert!(log.contains(&"sprintf(\"%d\",7)".to_string()));
        // byte +0x5E == 0 and no +0x6C text: v11 = 0, v8 = 0.
        let mut a = vec![0u8; 0x80];
        put_u16(&mut a, 0x0C, 100);
        put_u16(&mut a, 0x0E, 30);
        let mut calls = 0;
        model(
            &mut a,
            1,
            2,
            false,
            0,
            &mut |_, _, _| {
                calls += 1;
                12
            },
            &mut vec![],
        );
        assert_eq!(get_u16(&a, 0x28), 100);
        assert_eq!(get_u16(&a, 0x2A), 12);
        assert_eq!(get_u16(&a, 0x2C), 20);
        assert_eq!(calls, 1);
        // +0x5C != 0 -> text from the inline buffer at +0x74.
        let mut a = vec![0u8; 0x80];
        put_u16(&mut a, 0x0C, 10);
        put_u16(&mut a, 0x0E, 20);
        a[0x5E] = 1;
        put_u16(&mut a, 0x5C, 1);
        a[0x74..0x77].copy_from_slice(b"12\0");
        let mut texts = vec![];
        model(
            &mut a,
            0x58,
            0xEC,
            true,
            0,
            &mut |eax, _ecx, s| {
                if eax == 0x58 {
                    5
                } else {
                    texts.push(s.to_string());
                    7
                }
            },
            &mut vec![],
        );
        assert_eq!(texts, vec!["12".to_string()]);
        assert_eq!(get_u16(&a, 0x28), 25); // 10 + (5 + 10)
        assert_eq!(get_u16(&a, 0x2A), 12); // 5 + 7
                                           // metric returns are cast to i16 before the adds (sign extension).
        let mut a = vec![0u8; 0x80];
        put_u16(&mut a, 0x0C, 1);
        a[0x5E] = 1;
        model(&mut a, 0, 0, false, 0, &mut |_, _, _| 0x1_0005, &mut vec![]);
        // 0x10005 as i16 = 5 -> v11 = 15, v7 = 5 -> word 0x28 = 16, 0x2A = 5.
        assert_eq!(get_u16(&a, 0x28), 16);
        assert_eq!(get_u16(&a, 0x2A), 5);
        let mut a = vec![0u8; 0x80];
        put_u16(&mut a, 0x0C, 1);
        a[0x5E] = 1;
        model(
            &mut a,
            0,
            0,
            false,
            0,
            &mut |_, _, _| 0x0000_8000,
            &mut vec![],
        );
        // -32768 as i16: v11 = -32758 -> 1 + -32758 = -32757 -> 0x800B as u16.
        assert_eq!(get_u16(&a, 0x28), 0x800B);
        assert_eq!(R627IL_4A92F0_CALL_METRIC, 0x49F240);
        assert_eq!(R627IL_4A92F0_OFF_FLAG5E, 0x5E);
        assert_eq!(R627IL_4A92F0_OFF_TEXT, 0x6C);
        assert_eq!(R627IL_4A92F0_OFF_BUF74, 0x74);
    }

    // R627IL_APPEND_ANCHOR
}
