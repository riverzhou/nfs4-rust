//! Round 626 Batch IF -- dump-numeric alignment of 26 functions (128..139 B).
//!
//! Evidence is limited to the decompiled bodies, the disassembly of the exact
//! pinned byte ranges, and the seven sparse, ranges-mapped dumps loaded through
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`,
//! never raw VA indexing). Every one of the 26 code ranges is byte-identical in
//! 7/7 dumps (total 3458 bytes). All targets have `callers=0`, so the models
//! below are driven by the dumped globals/immediates and by synthetic inputs;
//! external callees are represented by closures.
//!
//! Groups:
//! * 3 x 128 B: `47D0C0` (four init objects + registration), `497380`
//!   (0.1 s countdown accumulator mod 16), `556160` (worker teardown loop).
//! * 1 x 129 B: `56FCD0` (two-queue drain with callback).
//! * 3 x 130 B: `486D70`/`486E00` (timer handlers over `5B76C4`/`5B76E0`),
//!   `48E350` (toggle state machine).
//! * 4 x 132 B: `4A8D50` (word copy + two probes), `51A230` (interval overlap
//!   split), `55D950` (per-slot lock/probe), `560010` (streaming callback pump).
//! * 3 x 133 B: `4EBE80` (context callback dispatch), `4F2B90` (bounded print
//!   format), `5683E6` (x87 weighted accumulate, scale on first lane).
//! * 3 x 134 B: `5509F0` (256-entry BGRA palette expand), `56846B` (x87
//!   weighted accumulate, scale on second lane), `579F47` (MMX fixed-point
//!   accumulate with 16-bit saturation).
//! * 4 x 135 B: `453988` (exception filter saving `except.txt`), `485FD0`
//!   (10-row colour ramp), `56ABB0` (open/query/create/release), `57B56C`
//!   (x87 alternating-weight accumulate over 2*count floats, even index scaled).
//! * 2 x 136 B + 1: `55F430` (device/stream init sequence), `56BC40` (nibble
//!   replication), `57B5F3` (x87 strided weighted accumulate, scale on second).
//! * 2 x 139 B: `443D40` (guarded registration), `55B270` (LUT nibble unpack).

#![allow(dead_code)]

pub const R626IF_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R626IF_NAMES: [&str; 26] = [
    "sub_47D0C0",
    "sub_497380",
    "sub_556160",
    "sub_56FCD0",
    "sub_486D70",
    "sub_486E00",
    "sub_48E350",
    "sub_4A8D50",
    "sub_51A230",
    "sub_55D950",
    "sub_560010",
    "sub_4EBE80",
    "sub_4F2B90",
    "sub_5683E6",
    "sub_5509F0",
    "sub_56846B",
    "sub_579F47",
    "sub_453988",
    "sub_485FD0",
    "sub_56ABB0",
    "sub_57B56C",
    "sub_55F430",
    "sub_56BC40",
    "sub_57B5F3",
    "sub_443D40",
    "sub_55B270",
];

pub const R626IF_EAS: [u32; 26] = [
    0x0047D0C0, 0x00497380, 0x00556160, 0x0056FCD0, 0x00486D70, 0x00486E00, 0x0048E350, 0x004A8D50,
    0x0051A230, 0x0055D950, 0x00560010, 0x004EBE80, 0x004F2B90, 0x005683E6, 0x005509F0, 0x0056846B,
    0x00579F47, 0x00453988, 0x00485FD0, 0x0056ABB0, 0x0057B56C, 0x0055F430, 0x0056BC40, 0x0057B5F3,
    0x00443D40, 0x0055B270,
];

pub const R626IF_SIZES: [u16; 26] = [
    128, 128, 128, 129, 130, 130, 130, 132, 132, 132, 132, 133, 133, 133, 134, 134, 134, 135, 135,
    135, 135, 136, 136, 136, 139, 139,
];

pub const R626IF_CODE_SHA256: [&str; 26] = [
    "b335119797387f67c747ac585b6b17c9bf3b3d5598b078e90108bca472821fe3",
    "af02780836247a66ac83cc9718a734e03a7fe6595b4ad0b98931c051eddc6f0a",
    "cf8ef5fb2535d4c3517851de8f94d0894009e83076d2456f5c434852ce40b40f",
    "07cd69e9397ab43f0ae89a47e89f0f4217c28f5961e908c2a9a5440c1255177b",
    "7817358da6f59b8e099418e65618e172fa222b791caa6dbd3f22a77b85328c0d",
    "89b71ccc0e5cb11f508c24688f08e2be0c766d591424cd4e5025dd0a9af11a6b",
    "42b14390169b20aa01247e135b14a4f629ff68cbf2aee7a5df740c61f06a0c13",
    "568f7ed56358458a58b3bd79dd30d8c878a3a87c712ecf984d73981fb3dd6da2",
    "1e9db2b9ac1f04d49ad3154034188bd5e7cfbbb1c1a36a3797716da6a976adc5",
    "a9544b81106062eba2585d8b660be33924858314c038dc6ed3f98eb752795b85",
    "e3c6a960714c10c3a7041026d5969267addd222edfd10d92cafd41bddde3494b",
    "371c05812faaa852b6b712eaa5b07f3dedefce4a29a101fe0354ef7a8c0f25a8",
    "621d45cea511a087fc9db453b4bb8d3f956f5d2ba41ab9d480a692602a843e68",
    "a41a4380ddd8fbead278ab8354a87faa48760c6b5a522e25236ba7df232ed57e",
    "4b1150a262fdef0beb1e490a06bdbabfdbe79ada614415a793c7feebdd7702ea",
    "a7b6f0aaa998bc21db367806ef233829131df3b6023f6c34a6de61c406980129",
    "235c0be677f922c3bbda85860da3609961c1846691b42b41d8e441669595f577",
    "1f1e1c3fb32ec314d6f2b4a10075f7234992253c71667dc4b49a15b7609e6247",
    "ab3060a209fc9eb80f279651f6b4235743cd6e983db5a83cb1393f0cf1c81c11",
    "912c395ca25c985acd6fd9a641d5fe45e932aad1177863cfb642ccc9d01ae74a",
    "a1796549987c922c3680125027ac88878f760cbfd9130af88cf5f44093f316e7",
    "43bff5b4e139a8209894779e5c8e47bf4451710486a157e03ed81e346181baf0",
    "2a9acacba9c98d88a03f59414b9933aeb17481a769b2ab65fab9ffd1f01cda1b",
    "c7d88aca20a9da859b9e9d160e069d745f73c55e6200da9c404f41b8d7b4bb26",
    "d57cc2c78f8865878c967053bc75886ace59fed749de761da744ef66ae1aec89",
    "73e9fb30d9042b520c8aec5e0b8bc8fb8426a3409cec07dc99c3c82910bd26f2",
];

pub const R626IF_CODE_FNV64: [u64; 26] = [
    0xCF0B_4BE5_D712_7788,
    0xCC35_23E3_F021_4738,
    0x9BFB_56EA_C458_58D0,
    0x19B7_AF13_E8EE_907E,
    0xE09F_330E_4CB9_412A,
    0x1304_8C35_D3F0_E8EB,
    0x397D_1369_235C_F9B6,
    0xDF7E_7C9C_C96B_F329,
    0x89FE_53BC_97B5_3C1E,
    0x20F7_5641_5818_AE71,
    0x5CDA_5686_12C4_B997,
    0x5C22_2AB8_8C9F_3628,
    0x00BD_F8AC_5F88_6D05,
    0x42DE_A07E_5A23_AF60,
    0xD6A3_82EB_442A_2177,
    0x1AA0_8D14_58D0_1E13,
    0x0F1D_8F19_6517_4BD9,
    0x11DC_5FBE_024D_3FFF,
    0x4F98_BB65_754C_20CB,
    0x9CE4_966F_AB7F_B785,
    0xC7C1_113B_379B_9734,
    0x5E95_43C4_6EC2_2819,
    0xA988_95E0_CA79_9292,
    0x6A5F_84D9_12E4_1E83,
    0xA5FF_9749_12B3_9FF1,
    0x638C_8B09_8236_51BD,
];

/// All 26 bodies are identical in 7/7 dumps (`kit.code_pin(...).same`).
pub const R626IF_CODE_SAME: [bool; 26] = [true; 26];

// ---------------------------------------------------------------------------
// Shared dumped globals (byte order = R626IF_DUMPS).
// ---------------------------------------------------------------------------

/// `dword_5B76C4` in the seven dumps: 0x00694CF4 in 6 captures, 0x006C94F4 in
/// the `dialog` capture (index 5).
pub const R626IF_5B76C4_DUMP: [u32; 7] = [
    0x0069_4CF4,
    0x0069_4CF4,
    0x0069_4CF4,
    0x0069_4CF4,
    0x0069_4CF4,
    0x006C_94F4,
    0x0069_4CF4,
];

/// `dword_5B76E0`: 0x00694E0C in 6 captures, 0x006C960C in `dialog` (index 5).
pub const R626IF_5B76E0_DUMP: [u32; 7] = [
    0x0069_4E0C,
    0x0069_4E0C,
    0x0069_4E0C,
    0x0069_4E0C,
    0x0069_4E0C,
    0x006C_960C,
    0x0069_4E0C,
];

/// `dword_9EDAF0` base pointer in the seven dumps (all seven differ).
pub const R626IF_9EDAF0_DUMP: [u32; 7] = [
    0x1BC3_0000,
    0x1BB6_0000,
    0x1BB6_0000,
    0x1BB7_0000,
    0x1BB5_0000,
    0x1BCB_0000,
    0x18FA_0000,
];

/// Number of the 32 104-byte slots whose first dword is non-zero, per dump.
pub const R626IF_9EDAF0_NONZERO_SLOTS: [u8; 7] = [2, 2, 2, 2, 2, 1, 2];

/// The 16-entry, 4-byte-per-record LUT at 0xA1133C bytes (normal captures).
pub const R626IF_A1133C_NORMAL: [[u8; 4]; 16] = [
    [0x00, 0x00, 0x00, 0x00],
    [0x00, 0x00, 0x00, 0x1F],
    [0x00, 0x00, 0x00, 0x3F],
    [0x00, 0x00, 0x00, 0x5F],
    [0x00, 0x00, 0x00, 0x7F],
    [0x00, 0x00, 0x00, 0x9F],
    [0x00, 0x00, 0x00, 0xBF],
    [0x00, 0x00, 0x00, 0xDF],
    [0x00, 0x00, 0x00, 0xFF],
    [0x24, 0x24, 0x24, 0xFF],
    [0x48, 0x48, 0x48, 0xFF],
    [0x6D, 0x6D, 0x6D, 0xFF],
    [0x91, 0x91, 0x91, 0xFF],
    [0xB6, 0xB6, 0xB6, 0xFF],
    [0xDA, 0xDA, 0xDA, 0xFF],
    [0xFF, 0xFF, 0xFF, 0xFF],
];

/// Same LUT in the `dialog` capture (index 5): RGB=0xFF, alpha ramp.
pub const R626IF_A1133C_DIALOG: [[u8; 4]; 16] = [
    [0xFF, 0xFF, 0xFF, 0x00],
    [0xFF, 0xFF, 0xFF, 0x11],
    [0xFF, 0xFF, 0xFF, 0x22],
    [0xFF, 0xFF, 0xFF, 0x33],
    [0xFF, 0xFF, 0xFF, 0x44],
    [0xFF, 0xFF, 0xFF, 0x55],
    [0xFF, 0xFF, 0xFF, 0x66],
    [0xFF, 0xFF, 0xFF, 0x77],
    [0xFF, 0xFF, 0xFF, 0x88],
    [0xFF, 0xFF, 0xFF, 0x99],
    [0xFF, 0xFF, 0xFF, 0xAA],
    [0xFF, 0xFF, 0xFF, 0xBB],
    [0xFF, 0xFF, 0xFF, 0xCC],
    [0xFF, 0xFF, 0xFF, 0xDD],
    [0xFF, 0xFF, 0xFF, 0xEE],
    [0xFF, 0xFF, 0xFF, 0xFF],
];

// ---------------------------------------------------------------------------
// sub_47D0C0 @ 0x0047D0C0: allocate three objects (0x21b, 0x222, 0x2fd) and one
// sub_47C7E0 result into 0x68C5E8..0x68C5F4, then register callback 0x47CB90.
// ---------------------------------------------------------------------------
pub const R626IF_47D0C0_GLOBALS: [u32; 4] = [0x0068_C5E8, 0x0068_C5EC, 0x0068_C5F0, 0x0068_C5F4];
pub const R626IF_47D0C0_GLOBAL_DUMP: [[u32; 7]; 4] = [[0; 7]; 4];
pub const R626IF_47D0C0_ALLOC_SIZES: [u32; 3] = [0x21B, 0x222, 0x2FD];
pub const R626IF_47D0C0_ALLOC_CALL: u32 = 0x0053_0080;
pub const R626IF_47D0C0_MAKE_CALL: u32 = 0x0047_C7E0;
pub const R626IF_47D0C0_REGISTER_CALL: u32 = 0x0048_1A00;
pub const R626IF_47D0C0_CALLBACK: u32 = 0x0047_CB90;

// ---------------------------------------------------------------------------
// sub_497380 @ 0x00497380: while (*a2 > 0.1) { ++g; *a2 += -0.1f; } g %= 16.
// ---------------------------------------------------------------------------
pub const R626IF_72ADF4_DUMP: [i32; 7] = [0; 7];
pub const R626IF_49763C_BITS: u64 = 0x3FB9_9999_9999_999A;
pub const R626IF_497644_BITS: u32 = 0xBDCC_CCCD;
pub const R626IF_497380_MODULUS: i32 = 16;
pub const R626IF_497380_FLAG_OFFSET: u32 = 0x0B;
pub const R626IF_497380_FLAG_MASK: u8 = 0x80;

// ---------------------------------------------------------------------------
// sub_556160 @ 0x00556160: worker teardown.
// ---------------------------------------------------------------------------
pub const R626IF_556160_5C4880_DUMP: [u32; 7] = [0; 7];
pub const R626IF_556160_5C487C_DUMP: [u32; 7] = [0; 7];
pub const R626IF_556160_9EA9E4_DUMP: [u32; 7] = [0; 7];
pub const R626IF_556160_9EA9B0_DUMP: [[u32; 8]; 7] = [[0; 8]; 7];
pub const R626IF_556160_SLOT_COUNT: usize = 8;
pub const R626IF_556160_SLOT_BYTES: u32 = 0x20;
pub const R626IF_556160_CALL_ALLOC: u32 = 0x0054_69B0;
pub const R626IF_556160_CALL_TICK: u32 = 0x0054_6A20;
pub const R626IF_556160_CALL_FREE: u32 = 0x0054_6AB0;
pub const R626IF_556160_ENTER_CS_IAT: u32 = 0x0058_F4F0;
pub const R626IF_556160_LEAVE_CS_IAT: u32 = 0x0058_F5D0;

// ---------------------------------------------------------------------------
// sub_56FCD0 @ 0x0056FCD0: drain queue +0x70 (fallback +0xa8) with predicate
// 56FBB0 and optional callback at +0x20; busy flag +0x29 cleared on exit.
// ---------------------------------------------------------------------------
pub const R626IF_56FCD0_FLAG_OFFSET: u32 = 0x28;
pub const R626IF_56FCD0_BUSY_OFFSET: u32 = 0x29;
pub const R626IF_56FCD0_QUEUE_A: u32 = 0x70;
pub const R626IF_56FCD0_QUEUE_B: u32 = 0xA8;
pub const R626IF_56FCD0_CB_OFFSET: u32 = 0x20;
pub const R626IF_56FCD0_CB_ARG_OFFSET: u32 = 0x04;
pub const R626IF_56FCD0_POP_A: u32 = 0x0056_DFD0;
pub const R626IF_56FCD0_POP_B: u32 = 0x0056_E030;
pub const R626IF_56FCD0_REMOVE: u32 = 0x0056_DF30;
pub const R626IF_56FCD0_PREDICATE: u32 = 0x0056_FBB0;

// ---------------------------------------------------------------------------
// sub_486D70 / sub_486E00 @ 0x00486D70 / 0x00486E00: rint(speed*100.0), clear
// callback slots (+0x88) of 5B76C4/5B76E0, store 7C4714 or 7C4718, then chain
// the two handlers.
// ---------------------------------------------------------------------------
pub const R626IF_5963EC_BITS_DUMP: u32 = 0x42C8_0000;
pub const R626IF_5963F0_BITS_DUMP: u32 = 0x42C8_0000;
pub const R626IF_7C4714_DUMP: [u32; 7] = [0; 7];
pub const R626IF_7C4718_DUMP: [u32; 7] = [100; 7];
pub const R626IF_486_CB_OFFSET: u32 = 136;
pub const R626IF_486_CALL_GET: u32 = 0x004B_C7E0;
pub const R626IF_486_CALL_RINT: u32 = 0x0054_6C28;
pub const R626IF_486_CALL_SLOT: u32 = 0x004B_C840;
pub const R626IF_486_CALL_LEVEL: u32 = 0x004B_C770;
pub const R626IF_486D70_EA: u32 = 0x0048_6D70;
pub const R626IF_486E00_EA: u32 = 0x0048_6E00;

// ---------------------------------------------------------------------------
// sub_48E350 @ 0x0048E350: toggle 0x728CD8 between 1 and "not 1".
// ---------------------------------------------------------------------------
pub const R626IF_48E350_728CD8_DUMP: [u32; 7] = [0; 7];
pub const R626IF_48E350_728CD4_DUMP: [u32; 7] = [0; 7];
pub const R626IF_48E350_728CE4_DUMP: [u32; 7] = [0; 7];
pub const R626IF_48E350_7C3C10_DUMP: [u32; 7] = [0; 7];
pub const R626IF_48E350_ARG: u32 = 0x33;
pub const R626IF_48E350_CALL_52AD90: u32 = 0x0052_AD90;
pub const R626IF_48E350_CALL_526130: u32 = 0x0052_6130;
pub const R626IF_48E350_CALL_540AC0: u32 = 0x0054_0AC0;
pub const R626IF_48E350_CALL_540E30: u32 = 0x0054_0E30;
pub const R626IF_48E350_CALL_526230: u32 = 0x0052_6230;

// ---------------------------------------------------------------------------
// sub_4A8D50 @ 0x004A8D50: copy two words, set 29, probe two optional objects.
// ---------------------------------------------------------------------------
pub const R626IF_4A8D50_COPY: [(u32, u32); 2] = [(0x0C, 0x28), (0x0E, 0x26)];
pub const R626IF_4A8D50_CONST_OFFSET: u32 = 0x2C;
pub const R626IF_4A8D50_CONST_WORD: u16 = 29;
pub const R626IF_4A8D50_PROBE_OFFSETS: [u32; 2] = [0x58, 0x60];
pub const R626IF_4A8D50_SUM_OFFSET: u32 = 0x2A;
pub const R626IF_4A8D50_CALL: u32 = 0x0049_F240;

// ---------------------------------------------------------------------------
// sub_51A230 @ 0x0051A230: v = max(0, a2[+0x14]+a2[+0x1c]-a1[+0x14]); split.
// ---------------------------------------------------------------------------
pub const R626IF_51A230_CALL_FIRST: u32 = 0x0053_9E60;
pub const R626IF_51A230_CALL_SECOND: u32 = 0x0051_A120;

// ---------------------------------------------------------------------------
// sub_55D950 @ 0x0055D950: slot = 9EDAF0 + 104*(a1 & 31); probe then lock.
// ---------------------------------------------------------------------------
pub const R626IF_55D950_SLOT_STRIDE: u32 = 104;
pub const R626IF_55D950_SLOT_MASK: u32 = 0x1F;
pub const R626IF_55D950_LOCK_OFFSET: u32 = 0x1C;
pub const R626IF_55D950_CALL_PROBE: u32 = 0x0055_D240;
pub const R626IF_55D950_CALL_ENTER: u32 = 0x0056_E610;
pub const R626IF_55D950_CALL_LEAVE: u32 = 0x0056_E630;

// ---------------------------------------------------------------------------
// sub_560010 @ 0x00560010: streaming callback pump (dword fields at +0..+0x20).
// ---------------------------------------------------------------------------
pub const R626IF_560010_CALL_PROGRESS: u32 = 0x0055_DB00;
pub const R626IF_560010_CALL_RESULT: u32 = 0x0055_DDB0;
pub const R626IF_560010_CAP: u32 = 0x2000;
pub const R626IF_560010_OFF: [u32; 9] = [0, 4, 8, 0x0C, 0x10, 0x14, 0x18, 0x1C, 0x20];
pub const R626IF_560010_EA: u32 = 0x0056_0010;

// ---------------------------------------------------------------------------
// sub_4EBE80 @ 0x004EBE80: ctx+0x2c table, stride 28, callback at +0xc.
// ---------------------------------------------------------------------------
pub const R626IF_4EBE80_CALL_CTX: u32 = 0x0049_17C0;
pub const R626IF_4EBE80_CALL_FIND: u32 = 0x004E_BB00;
pub const R626IF_4EBE80_TABLE_OFFSET: u32 = 0x2C;
pub const R626IF_4EBE80_STRIDE: u32 = 28;
pub const R626IF_4EBE80_CB_OFFSET: u32 = 0x0C;
pub const R626IF_4EBE80_FOUND_OFFSET: u32 = 0x04;
pub const R626IF_4EBE80_NOT_FOUND: i32 = -1;

// ---------------------------------------------------------------------------
// sub_4F2B90 @ 0x004F2B90: gated `sprintf(buf, "P %d", ...)`.
// ---------------------------------------------------------------------------
pub const R626IF_4F2B90_8244D4_DUMP: [u32; 7] = [0; 7];
pub const R626IF_4F2B90_826566_DUMP: [u32; 7] = [0x0001_0000; 7];
pub const R626IF_4F2B90_824444_DUMP: [[u32; 8]; 7] = [[0; 8]; 7];
pub const R626IF_4F2B90_SHIFT: u32 = 16;
pub const R626IF_4F2B90_LIMIT: i32 = 8;
pub const R626IF_4F2B90_BASE: u32 = 0x0082_4444;
pub const R626IF_4F2B90_FMT_PTR: u32 = 0x0059_A3D9;
pub const R626IF_4F2B90_FMT: &[u8] = b"P %d\0";
pub const R626IF_4F2B90_CALL_GET: u32 = 0x004E_5530;
pub const R626IF_4F2B90_CALL_PROBE: u32 = 0x004F_2D50;
pub const R626IF_4F2B90_CALL_SPRINTF: u32 = 0x0054_5E80;
pub const R626IF_4F2B90_CALL_APPLY: u32 = 0x004F_2F10;

// ---------------------------------------------------------------------------
// sub_5683E6 / sub_56846B / sub_57B56C / sub_57B5F3: x87 weighted accumulate.
// 5683E6: count src floats -> 2*count dst floats; dst[2k] += s*src[k] and
//   dst[2k+1] += src[k] with s = a1[0].
// 56846B: same layout with dst[2k] += src[k], dst[2k+1] += s*src[k], s = a1[1].
// 57B56C: 2*count src floats -> 2*count dst floats elementwise; dst[j] +=
//   (j even ? s*src[j] : src[j]) with s = a1[0] (2-element unroll, src+=4 floats).
// 57B5F3: same with dst[j] += (j even ? src[j] : s*src[j]), s = a1[1].
// ---------------------------------------------------------------------------
pub const R626IF_5683E6_EA: u32 = 0x0056_83E6;
pub const R626IF_56846B_EA: u32 = 0x0056_846B;
pub const R626IF_57B56C_EA: u32 = 0x0057_B56C;
pub const R626IF_57B5F3_EA: u32 = 0x0057_B5F3;

// ---------------------------------------------------------------------------
// sub_5509F0 @ 0x005509F0: 256 BGRA dwords from a 1024-byte palette; fallback
// when [this+0x24]==0.
// ---------------------------------------------------------------------------
pub const R626IF_5509F0_DEFAULT_THIS: u32 = 0x009E_D650;
pub const R626IF_5509F0_VT_OFFSET: u32 = 0x24;
pub const R626IF_5509F0_VT_METHOD: u32 = 0x10;
pub const R626IF_5509F0_COUNT: usize = 256;
pub const R626IF_5509F0_FALLBACK_LEN: u32 = 0x400;
pub const R626IF_5509F0_CALL_FALLBACK: u32 = 0x0054_7C8C;
pub const R626IF_5509F0_9ED650_24_DUMP: [u32; 7] = [0; 7];
pub const R626IF_5509F0_ALPHA: u32 = 0xFF00_0000;

// ---------------------------------------------------------------------------
// sub_579F47 @ 0x00579F47: MMX fixed-point accumulate, 4 pixels per block,
// tail 1 pixel per 2 source bytes.  weights = 4 x i16 at [a1].
// ---------------------------------------------------------------------------
pub const R626IF_579F47_EA: u32 = 0x0057_9F47;
pub const R626IF_579F47_BLOCK: usize = 4;

// ---------------------------------------------------------------------------
// sub_453988 @ 0x00453988: exception filter; saves buffer to except.txt.
// ---------------------------------------------------------------------------
pub const R626IF_453988_5C39A0_DUMP: [u32; 7] = [1; 7];
pub const R626IF_453988_EXCEPTION_CODE: u32 = 0x8000_0003;
pub const R626IF_453988_NAME_PTR: u32 = 0x0059_357C;
pub const R626IF_453988_NAME: &[u8] = b"except.txt";
pub const R626IF_453988_MODE_PTR: u32 = 0x0059_3578;
pub const R626IF_453988_MODE: &[u8] = b"wt";
pub const R626IF_453988_BUF_PTR: u32 = 0x0067_EC20;
pub const R626IF_453988_FMT_PTR: u32 = 0x0059_3588;
pub const R626IF_453988_FMT: &[u8] = b"Exception caught!\n%s";
pub const R626IF_453988_CALL_HANDLER: u32 = 0x0045_3C90;
pub const R626IF_453988_CALL_54D4BD: u32 = 0x0054_D4BD;
pub const R626IF_453988_CALL_FOPEN: u32 = 0x0054_6118;
pub const R626IF_453988_CALL_FPUTS: u32 = 0x0054_6230;
pub const R626IF_453988_CALL_FFLUSH: u32 = 0x0054_D560;
pub const R626IF_453988_CALL_FCLOSE: u32 = 0x0054_62D0;
pub const R626IF_453988_CALL_PRINTF: u32 = 0x0040_10E0;

// ---------------------------------------------------------------------------
// sub_485FD0 @ 0x00485FD0: 10-row colour ramp; flag at 726EF0 + 120*i.
// ---------------------------------------------------------------------------
pub const R626IF_485FD0_TABLE: u32 = 0x0072_6EF0;
pub const R626IF_485FD0_STRIDE: u32 = 120;
pub const R626IF_485FD0_ENTRIES: usize = 10;
pub const R626IF_485FD0_STEP: i32 = 20;
pub const R626IF_485FD0_COLOR: u32 = 0xFF34_F9D5;
pub const R626IF_485FD0_PUSH_ARG: u32 = 3;
pub const R626IF_485FD0_A_OFFSET: u32 = 0x0A;
pub const R626IF_485FD0_B_OFFSET: u32 = 0x0C;
pub const R626IF_485FD0_A_BIAS: i32 = 0x46;
pub const R626IF_485FD0_CALL: u32 = 0x0049_F990;
/// Every byte of the 10 x 120-byte table is 0 in all seven dumps.
pub const R626IF_485FD0_FLAGS_DUMP: [[u8; 10]; 7] = [[0; 10]; 7];

// ---------------------------------------------------------------------------
// sub_56ABB0 @ 0x0056ABB0: open -> query -> create -> (release on failure).
// ---------------------------------------------------------------------------
pub const R626IF_56ABB0_DEFAULT_THIS: u32 = 0x009E_D650;
pub const R626IF_56ABB0_CALL_OPEN: u32 = 0x0055_0E30;
pub const R626IF_56ABB0_CALL_QUERY: u32 = 0x0055_1130;
pub const R626IF_56ABB0_CALL_MAKE: u32 = 0x0056_A9E0;
pub const R626IF_56ABB0_CALL_RELEASE: u32 = 0x0055_1040;
pub const R626IF_56ABB0_9ED650_DUMP: [[u32; 16]; 7] = [
    [0, 0, 0, 0, 0, 0x280, 0x1E0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0x280, 0x1E0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0x280, 0x1E0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0x280, 0x1E0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0x280, 0x1E0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0x280, 0x1E0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0x280, 0x1E0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
];

// ---------------------------------------------------------------------------
// sub_55F430 @ 0x0055F430: device/stream init sequence.
// ---------------------------------------------------------------------------
pub const R626IF_55F430_9EEC8C_DUMP: [u32; 7] = [0; 7];
pub const R626IF_55F430_5C39FC_DUMP: [u32; 7] = [0; 7];
pub const R626IF_55F430_STATE_OFFSET: u32 = 0x38;
pub const R626IF_55F430_HANDLE_OFFSET: u32 = 0x3C;
pub const R626IF_55F430_PARAM_OFFSETS: [u32; 4] = [0x44, 0x48, 0x4C, 0x50];
pub const R626IF_55F430_CALL_575DD0: u32 = 0x0057_5DD0;
pub const R626IF_55F430_CALL_5759B0: u32 = 0x0057_59B0;
pub const R626IF_55F430_CALL_576020: u32 = 0x0057_6020;
pub const R626IF_55F430_CALL_575B40: u32 = 0x0057_5B40;
pub const R626IF_55F430_CALL_575B60: u32 = 0x0057_5B60;
pub const R626IF_55F430_CALL_5752E0: u32 = 0x0057_52E0;
pub const R626IF_55F430_CALL_575B80: u32 = 0x0057_5B80;

// ---------------------------------------------------------------------------
// sub_56BC40 @ 0x0056BC40: expand each u16 nibble to the repeated byte.
// ---------------------------------------------------------------------------
pub const R626IF_56BC40_EA: u32 = 0x0056_BC40;
pub const R626IF_56BC40_REPLICATE: u32 = 0x11;

// ---------------------------------------------------------------------------
// sub_443D40 @ 0x00443D40: guarded registration when (i16)a4 == 13.
// ---------------------------------------------------------------------------
pub const R626IF_443D40_WORD_MATCH: i16 = 13;
pub const R626IF_443D40_ALLOC_SIZES: [u32; 3] = [0x40C, 0x2FB, 0x2FC];
pub const R626IF_443D40_GLOBALS: [u32; 3] = [0x0066_1A4C, 0x0066_1A50, 0x0066_1A54];
pub const R626IF_443D40_GLOBAL_DUMP: [[u32; 7]; 3] = [[0; 7]; 3];
pub const R626IF_443D40_CALLBACK: u32 = 0x0044_3A90;
pub const R626IF_443D40_REGISTER_CALL: u32 = 0x0048_1A00;
pub const R626IF_443D40_RETURN: i32 = 2;

// ---------------------------------------------------------------------------
// sub_55B270 @ 0x0055B270: unpack nibbles through the 16-record LUT at A1133C.
// ---------------------------------------------------------------------------
pub const R626IF_55B270_TABLE: u32 = 0x00A1_133C;
pub const R626IF_55B270_EA: u32 = 0x0055_B270;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r626if_code_pins_for_all_26() {
        assert_eq!(R626IF_DUMPS.len(), 7);
        assert_eq!(R626IF_NAMES.len(), 26);
        let mut total = 0usize;
        for i in 0..26 {
            assert_eq!(
                R626IF_EAS[i],
                u32::from_str_radix(&R626IF_NAMES[i][4..], 16).unwrap()
            );
            assert_eq!(R626IF_CODE_SHA256[i].len(), 64);
            assert!(R626IF_CODE_SHA256[i].bytes().all(|b| b.is_ascii_hexdigit()));
            assert!(R626IF_CODE_SHA256[i]
                .bytes()
                .all(|b| !b.is_ascii_uppercase()));
            assert_ne!(R626IF_CODE_FNV64[i], 0);
            assert!(R626IF_CODE_SAME[i]);
            total += R626IF_SIZES[i] as usize;
        }
        assert_eq!(total, 3458);
        for (size, count) in [
            (128, 3),
            (129, 1),
            (130, 3),
            (132, 4),
            (133, 3),
            (134, 3),
            (135, 4),
            (136, 3),
            (139, 2),
        ] {
            assert_eq!(R626IF_SIZES.iter().filter(|&&s| s == size).count(), count);
        }
        // Shared dump tables keep all seven captures in R626IF_DUMPS order.
        assert_eq!(R626IF_5B76C4_DUMP[5], 0x006C_94F4);
        assert_eq!(
            R626IF_5B76C4_DUMP
                .iter()
                .filter(|&&x| x == 0x0069_4CF4)
                .count(),
            6
        );
        assert_eq!(R626IF_5B76E0_DUMP[5], 0x006C_960C);
        assert_eq!(R626IF_9EDAF0_DUMP.len(), 7);
        assert!(R626IF_9EDAF0_DUMP.windows(2).any(|w| w[0] != w[1]));
        assert_eq!(R626IF_9EDAF0_NONZERO_SLOTS[5], 1);
        assert_eq!(
            R626IF_9EDAF0_NONZERO_SLOTS
                .iter()
                .filter(|&&x| x == 2)
                .count(),
            6
        );
    }

    #[test]
    fn r626if_47d0c0_builds_four_objects_and_registers() {
        assert_eq!(R626IF_47D0C0_GLOBAL_DUMP, [[0u32; 7]; 4]);
        assert_eq!(R626IF_47D0C0_GLOBALS.len(), 4);
        assert_eq!(R626IF_47D0C0_ALLOC_SIZES, [0x21B, 0x222, 0x2FD]);
        for g in 0..4 {
            for d in 0..7 {
                assert_eq!(R626IF_47D0C0_GLOBAL_DUMP[g][d], 0);
            }
        }

        let mut sizes = Vec::new();
        let mut log = Vec::new();
        let mut g = [0u32; 4];
        g[0] = 0xA000_0001; // alloc(0x21b)
        sizes.push(0x21B);
        g[1] = 0xA000_0002; // alloc(0x222)
        sizes.push(0x222);
        g[2] = 0xB000_0003; // sub_47C7E0()
        g[3] = 0xA000_0004; // alloc(0x2fd)
        sizes.push(0x2FD);
        log.push((
            1u32,
            3u32,
            R626IF_47D0C0_GLOBALS[1],
            R626IF_47D0C0_GLOBALS[0],
            [0u32, 0, 1, R626IF_47D0C0_CALLBACK],
        ));
        assert_eq!(sizes, R626IF_47D0C0_ALLOC_SIZES);
        assert_eq!(
            log,
            vec![(1, 3, 0x0068_C5EC, 0x0068_C5E8, [0, 0, 1, 0x0047_CB90])]
        );
        assert_eq!(g, [0xA000_0001, 0xA000_0002, 0xB000_0003, 0xA000_0004]);
        assert_eq!(R626IF_47D0C0_CALLBACK, 0x0047_CB90);
    }

    #[test]
    fn r626if_497380_tick_countdown_mod16() {
        assert_eq!(R626IF_72ADF4_DUMP, [0; 7]);
        assert_eq!(R626IF_49763C_BITS, 0x3FB9_9999_9999_999A);
        assert_eq!(R626IF_497644_BITS, 0xBDCC_CCCD);
        assert_eq!(f64::from_bits(R626IF_49763C_BITS), 0.1f64);
        assert_eq!(f32::from_bits(R626IF_497644_BITS), -0.1f32);
        assert_eq!(R626IF_497380_MODULUS, 16);
        let step = f32::from_bits(R626IF_497644_BITS);
        let limit = f64::from_bits(R626IF_49763C_BITS);

        fn model(start: i32, flag: u8, val: &mut f32, step: f32, limit: f64) -> i32 {
            let mut c = start;
            if flag & R626IF_497380_FLAG_MASK == 0 {
                while (*val as f64) > limit {
                    c = c.wrapping_add(1);
                    *val += step;
                }
                c %= R626IF_497380_MODULUS;
            }
            c
        }

        // dump g=0 x7: start from the captured state.
        for d in 0..7 {
            let mut v = 0.0f32;
            assert_eq!(model(R626IF_72ADF4_DUMP[d], 0, &mut v, step, limit), 0);
            assert_eq!(v, 0.0);
        }
        let mut v = 0.35f32;
        assert_eq!(model(0, 0, &mut v, step, limit), 3);
        assert!((v as f64) <= limit && v > 0.0);
        // f32 0.1 is slightly larger than the f64 limit -> one tick.
        let mut v = 0.1f32;
        assert_eq!(model(0, 0, &mut v, step, limit), 1);
        assert!((v as f64) <= limit);
        // 15 + 2 = 17 -> 1; the high bit of byte +0xb skips the countdown.
        let mut v = 0.25f32;
        assert_eq!(model(15, 0, &mut v, step, limit), 1);
        let mut v = 0.25f32;
        assert_eq!(model(15, 0x80, &mut v, step, limit), 15);
        assert_eq!(v, 0.25f32);
        let mut v = 0.25f32;
        assert_eq!(model(7, 0xFF, &mut v, step, limit), 7);
        assert_eq!(v, 0.25f32);
        assert_eq!(R626IF_497380_FLAG_OFFSET, 0x0B);
    }

    #[test]
    fn r626if_556160_teardown_drains_callbacks() {
        assert_eq!(R626IF_556160_5C4880_DUMP, [0; 7]);
        assert_eq!(R626IF_556160_5C487C_DUMP, [0; 7]);
        assert_eq!(R626IF_556160_9EA9E4_DUMP, [0; 7]);
        assert_eq!(R626IF_556160_9EA9B0_DUMP, [[0u32; 8]; 7]);
        assert_eq!(R626IF_556160_SLOT_COUNT, 8);
        assert_eq!(
            R626IF_556160_SLOT_COUNT * 4,
            R626IF_556160_SLOT_BYTES as usize
        );

        fn model(
            g4880: &mut u32,
            g487c: &mut u32,
            slots: &[u32; 8],
            token: u32,
            log: &mut Vec<String>,
            mut wait: impl FnMut(&mut u32, &mut Vec<String>),
        ) -> i32 {
            log.push("5469b0".to_string());
            *g4880 = token;
            while *g487c == 0 {
                log.push("546a20".to_string());
                log.push("enter".to_string());
                for i in 0..R626IF_556160_SLOT_COUNT {
                    if slots[i] == 0 {
                        break;
                    }
                    log.push(format!("call {:#x}", slots[i]));
                }
                log.push("leave".to_string());
                wait(g487c, log);
            }
            log.push(format!("546ab0({:#x})", *g4880));
            *g4880 = 0;
            0
        }

        // Captured state: flag 0 -> the loop runs; the slot table is all zero.
        let mut g4880 = 0u32;
        let mut g487c = 0u32;
        let zero = [0u32; 8];
        let mut log = Vec::new();
        let mut waits = 0;
        let r = model(
            &mut g4880,
            &mut g487c,
            &zero,
            0x1234_5678,
            &mut log,
            |flag, l| {
                waits += 1;
                assert_eq!(*flag, 0);
                l.push("wait".to_string());
                *flag = 1;
            },
        );
        assert_eq!(r, 0);
        assert_eq!(waits, 1);
        assert_eq!(g4880, 0);
        assert_eq!(g487c, 1);
        assert_eq!(
            log,
            vec![
                "5469b0",
                "546a20",
                "enter",
                "leave",
                "wait",
                "546ab0(0x12345678)"
            ]
        );

        // Only the non-zero prefix of the 8 slots is invoked; zero ends the scan.
        let slots = [0x1111u32, 0x2222, 0, 0x3333, 0, 0, 0, 0];
        let mut log = Vec::new();
        let mut g487c = 0u32;
        let mut calls_on_second = 0u8;
        model(&mut g4880, &mut g487c, &slots, 0x55, &mut log, |flag, _| {
            calls_on_second += 1;
            if calls_on_second == 2 {
                *flag = 1;
            }
        });
        assert_eq!(calls_on_second, 2);
        assert_eq!(log.iter().filter(|s| s.as_str() == "546a20").count(), 2);
        assert_eq!(
            log.iter().filter(|s| s.as_str() == "call 0x1111").count(),
            2
        );
        assert_eq!(
            log.iter().filter(|s| s.as_str() == "call 0x2222").count(),
            2
        );
        assert_eq!(
            log.iter().filter(|s| s.as_str() == "call 0x3333").count(),
            0
        );
        assert_eq!(g4880, 0);
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    struct Fx56 {
        flag28: bool,
        busy29: bool,
        q70: Vec<u32>,
        qa8: Vec<u32>,
        cb_base: u32,
        cb: Option<u32>,
        clear_on_cb: Option<u32>,
    }

    fn model_56fcd0(o: &mut Fx56, mut keeps: impl FnMut(u32) -> bool, log: &mut Vec<String>) {
        o.busy29 = true;
        while o.flag28 {
            let item = if let Some(x) = o.q70.pop() {
                log.push(format!("56dfd0->{x:#x}"));
                x
            } else if let Some(x) = o.qa8.pop() {
                log.push(format!("56e030->{x:#x}"));
                x
            } else {
                break;
            };
            if keeps(item) {
                log.push(format!("56df30(a8,{item:#x})"));
                if let Some(cb) = o.cb {
                    log.push(format!("cb[{cb:#x}]({:#x},{:#x})", o.cb_base, item + 4));
                }
                if o.clear_on_cb == Some(item) {
                    o.flag28 = false;
                }
            } else {
                log.push(format!("56df30(70,{item:#x})"));
            }
        }
        o.busy29 = false;
    }

    #[test]
    fn r626if_56fcd0_drains_two_queues_with_callback() {
        assert_eq!(R626IF_56FCD0_FLAG_OFFSET, 0x28);
        assert_eq!(R626IF_56FCD0_BUSY_OFFSET, 0x29);
        assert_eq!(R626IF_56FCD0_QUEUE_A, 0x70);
        assert_eq!(R626IF_56FCD0_QUEUE_B, 0xA8);
        assert_eq!(R626IF_56FCD0_CB_OFFSET, 0x20);
        assert_eq!(R626IF_56FCD0_CB_ARG_OFFSET, 0x04);

        // flag +0x28 == 0: busy is still set to 1 then cleared, no calls.
        let mut o = Fx56 {
            flag28: false,
            busy29: false,
            q70: vec![0x11],
            qa8: vec![],
            cb_base: 0,
            cb: None,
            clear_on_cb: None,
        };
        let mut log = Vec::new();
        model_56fcd0(&mut o, |_| true, &mut log);
        assert!(log.is_empty());
        assert!(!o.busy29);
        assert_eq!(o.q70, vec![0x11]);

        // Predicate false: items are taken from +0x70 and removed from +0x70.
        let mut o = Fx56 {
            flag28: true,
            busy29: false,
            q70: vec![0x11, 0x12],
            qa8: vec![],
            cb_base: 0x30,
            cb: Some(0x900),
            clear_on_cb: None,
        };
        let mut log = Vec::new();
        model_56fcd0(&mut o, |_| false, &mut log);
        assert_eq!(
            log,
            vec![
                "56dfd0->0x12".to_string(),
                "56df30(70,0x12)".to_string(),
                "56dfd0->0x11".to_string(),
                "56df30(70,0x11)".to_string()
            ]
        );
        assert!(!o.busy29 && o.flag28);
        assert!(o.q70.is_empty());

        // Queue +0x70 is drained first; a predicate hit removes from +0xa8 and
        // calls the +0x20 callback with ([+4], item+4).
        let mut o = Fx56 {
            flag28: true,
            busy29: false,
            q70: vec![0xA1],
            qa8: vec![0xB2],
            cb_base: 0x20,
            cb: Some(0x900),
            clear_on_cb: Some(0xB2),
        };
        let mut log = Vec::new();
        model_56fcd0(&mut o, |item| item == 0xB2, &mut log);
        assert_eq!(
            log,
            vec![
                "56dfd0->0xa1".to_string(),
                "56df30(70,0xa1)".to_string(),
                "56e030->0xb2".to_string(),
                "56df30(a8,0xb2)".to_string(),
                "cb[0x900](0x20,0xb6)".to_string()
            ]
        );
        assert!(!o.busy29 && !o.flag28);
        assert!(o.q70.is_empty() && o.qa8.is_empty());
    }

    fn timer_model(
        which: usize,
        speed: f32,
        slots: &mut [u32; 2],
        timers: &mut [u32; 2],
        log: &mut Vec<String>,
    ) -> i32 {
        // which 0 = sub_486D70 (5963EC, writes 7C4714), which 1 = sub_486E00.
        let mult = if which == 0 {
            f32::from_bits(R626IF_5963EC_BITS_DUMP)
        } else {
            f32::from_bits(R626IF_5963F0_BITS_DUMP)
        };
        let v1 = ((speed as f64) * (mult as f64)).round_ties_even() as i32;
        log.push("4bc840(c4,0)".to_string());
        log.push("4bc840(e0,0)".to_string());
        slots[0] = 0;
        slots[1] = 0;
        if v1 != 0 {
            if which == 0 {
                timers[0] = v1 as u32;
                timers[1] = 0;
                log.push("4bc770(e0,0.0,0)".to_string());
            } else {
                timers[1] = v1 as u32;
                timers[0] = 0;
                log.push("4bc770(c4,0.0,0)".to_string());
            }
        }
        slots[1] = R626IF_486E00_EA;
        slots[0] = R626IF_486D70_EA;
        log.push("4bc840(e0,486e00)".to_string());
        log.push("4bc840(c4,486d70)".to_string());
        v1
    }

    #[test]
    fn r626if_486d70_486e00_timer_handlers() {
        assert_eq!(R626IF_5963EC_BITS_DUMP, 0x42C8_0000);
        assert_eq!(R626IF_5963F0_BITS_DUMP, 0x42C8_0000);
        assert_eq!(f32::from_bits(R626IF_5963EC_BITS_DUMP), 100.0);
        assert_eq!(R626IF_7C4714_DUMP, [0; 7]);
        assert_eq!(R626IF_7C4718_DUMP, [100; 7]);
        assert_eq!(R626IF_486_CB_OFFSET, 136);
        assert_eq!(R626IF_486_CB_OFFSET / 4, 34);

        // dump: 7C4714=0, 7C4718=100 x7 -> the 100 matches 1.0 s * 100.
        let mut slots = [0xAAAA_AAAAu32, 0xBBBB_BBBB];
        let mut timers = [R626IF_7C4714_DUMP[0], R626IF_7C4718_DUMP[0]];
        let mut log = Vec::new();
        let v = timer_model(0, 1.0, &mut slots, &mut timers, &mut log);
        assert_eq!(v, 100);
        assert_eq!(timers, [100, 0]);
        assert_eq!(slots, [R626IF_486D70_EA, R626IF_486E00_EA]);
        assert_eq!(
            log,
            vec![
                "4bc840(c4,0)",
                "4bc840(e0,0)",
                "4bc770(e0,0.0,0)",
                "4bc840(e0,486e00)",
                "4bc840(c4,486d70)"
            ]
        );

        let mut log = Vec::new();
        let v = timer_model(1, 0.5, &mut slots, &mut timers, &mut log);
        assert_eq!(v, 50);
        assert_eq!(timers, [0, 50]);
        assert_eq!(log[2], "4bc770(c4,0.0,0)");

        // Non-zero test skips the store and the level call; handlers still chain.
        let mut log = Vec::new();
        assert_eq!(timer_model(0, 0.0, &mut slots, &mut timers, &mut log), 0);
        assert_eq!(timers, [0, 50]);
        assert_eq!(log.len(), 4);
        assert_eq!(slots, [R626IF_486D70_EA, R626IF_486E00_EA]);
        let mut log = Vec::new();
        assert_eq!(timer_model(1, 0.0, &mut slots, &mut timers, &mut log), 0);
        assert_eq!(timers, [0, 50]);
    }

    #[test]
    fn r626if_48e350_toggles_state() {
        assert_eq!(R626IF_48E350_728CD8_DUMP, [0; 7]);
        assert_eq!(R626IF_48E350_728CD4_DUMP, [0; 7]);
        assert_eq!(R626IF_48E350_728CE4_DUMP, [0; 7]);
        assert_eq!(R626IF_48E350_7C3C10_DUMP, [0; 7]);
        assert_eq!(R626IF_48E350_ARG, 0x33);

        fn model(
            active: &mut u32,
            cd4: &mut u32,
            ce4: &mut u32,
            g3c10: u32,
            log: &mut Vec<String>,
        ) -> i32 {
            *cd4 = 0;
            if *active == 1 {
                *active = 0;
                log.push("52ad90".to_string());
                log.push("526130".to_string());
                log.push("540ac0".to_string());
            } else {
                *active = 1;
                *ce4 = 0;
                log.push(format!("540e30(eax=0,edx={:#x})", R626IF_48E350_ARG));
                log.push(format!("526230(eax={:#x},ebx={:#x})", *cd4, g3c10));
            }
            0
        }

        // dump active = 0 -> else branch sets active 1, ce4 0, calls two sites.
        for d in 0..7 {
            let mut active = R626IF_48E350_728CD8_DUMP[d];
            let mut cd4 = 0xDEADu32;
            let mut ce4 = 0xBEEFu32;
            let mut log = Vec::new();
            assert_eq!(
                model(
                    &mut active,
                    &mut cd4,
                    &mut ce4,
                    R626IF_48E350_7C3C10_DUMP[d],
                    &mut log
                ),
                0
            );
            assert_eq!(active, 1);
            assert_eq!((cd4, ce4), (0, 0));
            assert_eq!(
                log,
                vec!["540e30(eax=0,edx=0x33)", "526230(eax=0x0,ebx=0x0)"]
            );
        }

        // active == 1 -> reset to 0 and run the three teardown calls.
        let mut active = 1u32;
        let mut cd4 = 9u32;
        let mut ce4 = 9u32;
        let mut log = Vec::new();
        model(&mut active, &mut cd4, &mut ce4, 0x1234, &mut log);
        assert_eq!(active, 0);
        assert_eq!(cd4, 0);
        assert_eq!(ce4, 9);
        assert_eq!(log, vec!["52ad90", "526130", "540ac0"]);

        // only ==1 takes the teardown branch; any other value takes the else.
        let mut active = 2u32;
        let mut cd4 = 0u32;
        let mut ce4 = 5u32;
        let mut log = Vec::new();
        model(&mut active, &mut cd4, &mut ce4, 0x77, &mut log);
        assert_eq!(active, 1);
        assert_eq!(ce4, 0);
        assert_eq!(log[1], "526230(eax=0x0,ebx=0x77)");
    }

    #[derive(Clone)]
    struct Obj4A {
        words: [u16; 48],
        p58: u32,
        p60: u32,
    }

    fn model_4a8d50(a: &mut Obj4A, mut probe: impl FnMut(u32) -> i16, log: &mut Vec<u32>) -> i32 {
        a.words[0x28 / 2] = a.words[0x0C / 2];
        a.words[0x26 / 2] = a.words[0x0E / 2];
        a.words[0x2C / 2] = 29;
        let v3: i32 = if a.p58 != 0 {
            log.push(a.p58);
            probe(a.p58) as i32
        } else {
            0
        };
        let v4: i32 = if a.p60 != 0 {
            log.push(a.p60);
            probe(a.p60) as i32
        } else {
            0
        };
        a.words[0x2A / 2] = (v3 + v4) as u16;
        0
    }

    #[test]
    fn r626if_4a8d50_copies_words_and_sums_probes() {
        assert_eq!(R626IF_4A8D50_COPY, [(0x0C, 0x28), (0x0E, 0x26)]);
        assert_eq!(R626IF_4A8D50_CONST_WORD, 29);
        assert_eq!(R626IF_4A8D50_CONST_OFFSET, 0x2C);
        assert_eq!(R626IF_4A8D50_SUM_OFFSET, 0x2A);
        assert_eq!(R626IF_4A8D50_PROBE_OFFSETS, [0x58, 0x60]);

        let mut a = Obj4A {
            words: [0xEEEE; 48],
            p58: 0x0000_00AA,
            p60: 0x0000_00BB,
        };
        a.words[0x0C / 2] = 0x1234;
        a.words[0x0E / 2] = 0x5678;
        let mut log = Vec::new();
        let r = model_4a8d50(
            &mut a,
            |p| match p {
                0xAA => 10,
                0xBB => 7,
                _ => panic!("unexpected probe"),
            },
            &mut log,
        );
        assert_eq!(r, 0);
        assert_eq!(log, vec![0xAA, 0xBB]);
        assert_eq!(a.words[0x28 / 2], 0x1234);
        assert_eq!(a.words[0x26 / 2], 0x5678);
        assert_eq!(a.words[0x2C / 2], 29);
        assert_eq!(a.words[0x2A / 2], 17);
        assert_eq!(a.p58, 0xAA);

        // No optional object -> zero contribution and no probe.
        let mut a = Obj4A {
            words: [0; 48],
            p58: 0,
            p60: 0,
        };
        let mut log = Vec::new();
        model_4a8d50(&mut a, |_| panic!("must not probe"), &mut log);
        assert!(log.is_empty());
        assert_eq!(a.words[0x2A / 2], 0);
        assert_eq!(a.words[0x2C / 2], 29);

        // Signed i16 truncation: -5 + 0 stored as 0xFFFB in the u16.
        let mut a = Obj4A {
            words: [0; 48],
            p58: 1,
            p60: 0,
        };
        let mut log = Vec::new();
        model_4a8d50(&mut a, |_| -5i16, &mut log);
        assert_eq!(a.words[0x2A / 2], (-5i16) as u16);
        assert_eq!(log, vec![1]);
    }
    fn model_51a230(
        a1: &[u32; 8],
        a2: &[u32; 8],
        a3: u32,
        a4: u32,
        first: &mut Vec<u32>,
        second: &mut Vec<u32>,
        ret_v: u32,
    ) -> u32 {
        let mut v6 = (a2[5] as i32)
            .wrapping_add(a2[7] as i32)
            .wrapping_sub(a1[5] as i32);
        if v6 < 0 {
            v6 = 0;
        }
        // 0x539E60: eax=a1[0], edx=a1[1], ecx=a1[3], ebx=a1[2], stack=[a4,a3].
        first.extend_from_slice(&[a1[0], a1[1], a1[3], a1[2], a4, a3]);
        // 0x51A120: eax=a1[4], edx=a1[5]+v6, ecx=a1[7]-v6, ebx=a1[6].
        second.extend_from_slice(&[
            a1[4],
            (a1[5] as i32).wrapping_add(v6) as u32,
            (a1[7] as i32).wrapping_sub(v6) as u32,
            a1[6],
        ]);
        ret_v
    }

    #[test]
    fn r626if_51a230_splits_interval() {
        assert_eq!(R626IF_51A230_CALL_FIRST, 0x0053_9E60);
        assert_eq!(R626IF_51A230_CALL_SECOND, 0x0051_A120);
        let a1 = [0x10u32, 0x20, 0x30, 0x40, 0x50, 0x60, 0x70, 0x80];
        let mut a2 = [0u32; 8];
        a2[5] = 100;
        a2[7] = 50;
        let mut first = Vec::new();
        let mut second = Vec::new();
        // 100 + 50 - 0x60 = 54; split: edx=0x60+54=150, ecx=0x80-54=74.
        let r = model_51a230(&a1, &a2, 0x1111, 0x2222, &mut first, &mut second, 0x3333);
        assert_eq!(r, 0x3333);
        assert_eq!(first, vec![0x10, 0x20, 0x40, 0x30, 0x2222, 0x1111]);
        assert_eq!(second, vec![0x50, 150, 74, 0x70]);

        // Negative difference is clamped to 0: edx=a1[5], ecx=a1[7].
        a2[5] = 10;
        a2[7] = 10;
        let mut first = Vec::new();
        let mut second = Vec::new();
        model_51a230(&a1, &a2, 0, 0, &mut first, &mut second, 0);
        assert_eq!(second, vec![0x50, 0x60, 0x80, 0x70]);

        // Zero difference keeps the full span.
        a2[5] = 0x30;
        a2[7] = 0x30;
        let mut first = Vec::new();
        let mut second = Vec::new();
        model_51a230(&a1, &a2, 0, 0, &mut first, &mut second, 0);
        assert_eq!(second, vec![0x50, 0x60, 0x80, 0x70]);
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct Slot55 {
        head: u32,
        locked: u32,
    }

    fn model_55d950(
        slots: &mut [Slot55; 32],
        a1: u32,
        probe: &mut dyn FnMut(&mut Slot55, u32) -> u32,
        log: &mut Vec<String>,
    ) -> u32 {
        assert_eq!(R626IF_55D950_SLOT_STRIDE, 13 * 8);
        let idx = (a1 & R626IF_55D950_SLOT_MASK) as usize;
        let slot = &mut slots[idx];
        if slot.head != 0 {
            log.push(format!("56e610(slot+0x1c,{:#x})", slot.locked));
            slot.locked += 1;
        }
        let r55 = probe(slot, a1);
        let r = if r55 != 0 { idx as u32 } else { 0 };
        if slot.head == 0 {
            return r;
        }
        log.push("56e630(slot+0x1c)".to_string());
        slot.locked -= 1;
        r
    }

    #[test]
    fn r626if_55d950_slot_probe_and_lock() {
        assert_eq!(R626IF_55D950_SLOT_STRIDE, 104);
        assert_eq!(R626IF_55D950_SLOT_MASK, 0x1F);
        assert_eq!(R626IF_55D950_LOCK_OFFSET, 0x1C);
        assert_eq!(R626IF_55D950_CALL_PROBE, 0x0055_D240);
        assert_eq!(R626IF_55D950_CALL_ENTER, 0x0056_E610);
        assert_eq!(R626IF_55D950_CALL_LEAVE, 0x0056_E630);
        // Dump bases differ across all seven captures; slot count 0 and 4 in
        // six captures (dialog: only slot 4) is non-zero.
        assert_eq!(R626IF_9EDAF0_DUMP[0], 0x1BC3_0000);
        assert_eq!(R626IF_9EDAF0_DUMP[5], 0x1BCB_0000);
        assert_eq!(R626IF_9EDAF0_DUMP[6], 0x18FA_0000);
        assert_eq!(R626IF_9EDAF0_NONZERO_SLOTS, [2, 2, 2, 2, 2, 1, 2]);

        let mut slots = [Slot55 { head: 0, locked: 0 }; 32];
        slots[0].head = 1;
        slots[4].head = 1;
        let mut log = Vec::new();
        let mut probe_calls = Vec::new();
        let r = model_55d950(
            &mut slots,
            0x20,
            &mut |_s, a1| {
                probe_calls.push(a1);
                1
            },
            &mut log,
        );
        assert_eq!(r, 0); // idx = 0 is returned on probe success
        assert_eq!(probe_calls, vec![0x20]);
        assert_eq!(log, vec!["56e610(slot+0x1c,0x0)", "56e630(slot+0x1c)"]);
        assert_eq!(slots[0], Slot55 { head: 1, locked: 0 });

        // Fail probe -> 0; the lock is still taken and released when head != 0.
        let mut log = Vec::new();
        let r = model_55d950(
            &mut slots,
            4 | 0x40,
            &mut |_s, a1| {
                assert_eq!(a1, 4 | 0x40);
                0
            },
            &mut log,
        );
        assert_eq!(r, 0);
        assert_eq!(log, vec!["56e610(slot+0x1c,0x0)", "56e630(slot+0x1c)"]);

        // Empty slot: no lock calls, success returns the slot index.
        let mut log = Vec::new();
        let r = model_55d950(&mut slots, 0x05, &mut |_s, _| 7, &mut log);
        assert_eq!(r, 5);
        assert!(log.is_empty());
        let mut log = Vec::new();
        let r = model_55d950(&mut slots, 0x1F, &mut |_s, _| 0, &mut log);
        assert_eq!(r, 0);
        assert!(log.is_empty());

        // A non-zero probe result with an empty head returns idx without lock.
        let mut log = Vec::new();
        let r = model_55d950(&mut slots, 0x24, &mut |_s, _| 1, &mut log);
        assert_eq!(r, 4);
        assert_eq!(log, vec!["56e610(slot+0x1c,0x0)", "56e630(slot+0x1c)"]);
        assert_eq!(slots[4], Slot55 { head: 1, locked: 0 });
    }

    fn model_560010(
        s: &mut [u32; 9],
        initial: u32,
        edx: u32,
        cb: impl FnOnce(&[u32; 5]) -> u32,
        log: &mut Vec<String>,
    ) -> (u32, Option<[u32; 5]>) {
        s[8] = 0;
        if edx == 1 {
            s[2] = s[2].wrapping_add(initial);
            s[4] = s[4].wrapping_add(initial);
            s[6] = s[6].wrapping_add(initial);
            if (initial as i32) < (s[5] as i32) {
                s[3] = 0;
            } else {
                s[3] = s[3].wrapping_sub(initial);
            }
            if (s[3] as i32) > 0 {
                let len = if (s[3] as i32) > R626IF_560010_CAP as i32 {
                    R626IF_560010_CAP
                } else {
                    s[3]
                };
                s[5] = len;
                // eax=s[1], edx=s[2], ecx=len, ebx=s[6], stack0=s[0].
                let args = [s[1], s[2], len, s[6], s[0]];
                let ret = cb(&args);
                s[8] = ret;
                if ret != 0 {
                    log.push(format!("55ddb0({ret:#x},{:#x})", R626IF_560010_EA));
                    return (ret, Some(args));
                }
                s[3] = 0;
                return (0, Some(args));
            }
        } else {
            s[3] = 0;
        }
        (initial, None)
    }

    #[test]
    fn r626if_560010_pump_fields() {
        assert_eq!(R626IF_560010_CAP, 0x2000);
        assert_eq!(
            R626IF_560010_OFF,
            [0, 4, 8, 0x0C, 0x10, 0x14, 0x18, 0x1C, 0x20]
        );
        assert_eq!(R626IF_560010_EA, 0x0056_0010);

        let start = [0xAAu32, 0x10, 0x20, 0x8000, 0x40, 0x100, 0x50, 0x1C, 0x777];

        // Success callback: counters grow, backlog capped at 0x2000, ret 0.
        let mut s = start;
        let mut log = Vec::new();
        let (ret, args) = model_560010(&mut s, 0x300, 1, |_| 0, &mut log);
        assert_eq!(ret, 0);
        assert_eq!(args, Some([0x10, 0x320, 0x2000, 0x350, 0xAA]));
        assert_eq!(
            &s[..9],
            &[0xAA, 0x10, 0x320, 0, 0x340, 0x2000, 0x350, 0x1C, 0]
        );
        assert!(log.is_empty());

        // Non-zero callback result is stored at +0x20 and reported via 55DDB0.
        let mut s = start;
        let mut log = Vec::new();
        let (ret, args) = model_560010(&mut s, 0x300, 1, |_| 5, &mut log);
        assert_eq!(ret, 5);
        assert_eq!(args.unwrap()[2], 0x2000);
        assert_eq!(s[8], 5);
        assert_eq!(log, vec!["55ddb0(0x5,0x560010)"]);

        // initial < block size -> backlog cleared, no callback, initial returned.
        let mut s = start;
        let mut log = Vec::new();
        let (ret, args) = model_560010(&mut s, 0x50, 1, |_| panic!("no callback"), &mut log);
        assert_eq!(ret, 0x50);
        assert_eq!(args, None);
        assert_eq!(s[3], 0);
        assert_eq!(s[5], 0x100);
        // initial == block size -> subtract path -> callback (0x8000-0x100>0).
        let mut s = start;
        let mut log = Vec::new();
        let (_, args) = model_560010(&mut s, 0x100, 1, |_| 0, &mut log);
        assert_eq!(args.unwrap()[2], 0x2000);
        assert_eq!(start[3] - 0x100, 0x7F00);

        // edx != 1: clear +0xc, return the initial eax, no callback.
        let mut s = start;
        let mut log = Vec::new();
        let (ret, args) = model_560010(&mut s, 0x99, 0, |_| panic!("no callback"), &mut log);
        assert_eq!((ret, args), (0x99, None));
        assert_eq!(s[3], 0);
        assert_eq!(s[8], 0);
        assert_eq!(s[5], 0x100);
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct Entry28 {
        id: u32,
        present: u32,
        cb: u32,
        pad: [u32; 4],
    }

    fn model_4ebe80(table: &[Entry28], a1: u32, a2: u32, a3: u32, log: &mut Vec<[u32; 3]>) -> u32 {
        let mut found = -1i32;
        for (i, e) in table.iter().enumerate() {
            if e.present == 0 {
                break;
            }
            if e.id == a1 {
                found = i as i32;
                break;
            }
        }
        if found == -1 {
            return 0;
        }
        let e = &table[found as usize];
        if e.cb == 0 {
            return 0;
        }
        log.push([a1, a2, a3]);
        e.cb
    }

    #[test]
    fn r626if_4ebe80_dispatches_ctx_callback() {
        assert_eq!(R626IF_4EBE80_STRIDE, 28);
        assert_eq!(core::mem::size_of::<Entry28>() as u32, R626IF_4EBE80_STRIDE);
        assert_eq!(R626IF_4EBE80_TABLE_OFFSET, 0x2C);
        assert_eq!(R626IF_4EBE80_CB_OFFSET, 0x0C);
        assert_eq!(R626IF_4EBE80_FOUND_OFFSET, 0x04);
        assert_eq!(R626IF_4EBE80_NOT_FOUND, -1);
        let e = |id, present, cb| Entry28 {
            id,
            present,
            cb,
            pad: [0; 4],
        };
        // 0x4EBB00 stops at the first present == 0 entry and returns -1.
        let table = [e(5, 1, 0x9000), e(7, 1, 0xA000), e(9, 0, 0xB000)];
        let mut log = Vec::new();
        assert_eq!(model_4ebe80(&table, 7, 0x22, 0x33, &mut log), 0xA000);
        assert_eq!(log, vec![[7, 0x22, 0x33]]);
        let mut log = Vec::new();
        assert_eq!(model_4ebe80(&table, 11, 1, 2, &mut log), 0);
        assert!(log.is_empty());

        // Present but callback slot zero -> return 0, no call.
        let table = [e(5, 1, 0), e(7, 1, 0xA000)];
        let mut log = Vec::new();
        assert_eq!(model_4ebe80(&table, 5, 1, 2, &mut log), 0);
        assert!(log.is_empty());
        assert_eq!(model_4ebe80(&table, 7, 4, 5, &mut log), 0xA000);
        assert_eq!(log, vec![[7, 4, 5]]);

        // A zero-present first row ends the search before the matching row.
        let table = [e(5, 0, 0x9000), e(7, 1, 0xA000)];
        let mut log = Vec::new();
        assert_eq!(model_4ebe80(&table, 7, 1, 2, &mut log), 0);
        assert!(log.is_empty());
    }

    fn model_4f2b90(
        g_d4: u32,
        g_6566: u32,
        mut count: impl FnMut() -> u32,
        mut probe: impl FnMut() -> bool,
        out: &mut Vec<String>,
    ) -> u32 {
        if g_d4 == 0 {
            return 0;
        }
        let shift = (g_6566 as i32) >> R626IF_4F2B90_SHIFT;
        let n = (count() as i32).wrapping_add(shift);
        if n >= R626IF_4F2B90_LIMIT {
            return 0;
        }
        if !probe() {
            return 1;
        }
        let n2 = (count() as i32).wrapping_add(shift);
        out.push(format!("P {n2}"));
        out.push("4f2f10".to_string());
        1
    }

    #[test]
    fn r626if_4f2b90_gated_print() {
        assert_eq!(R626IF_4F2B90_8244D4_DUMP, [0; 7]);
        assert_eq!(R626IF_4F2B90_826566_DUMP, [0x0001_0000; 7]);
        assert_eq!(R626IF_4F2B90_824444_DUMP, [[0u32; 8]; 7]);
        assert_eq!(R626IF_4F2B90_SHIFT, 16);
        assert_eq!(R626IF_4F2B90_LIMIT, 8);
        assert_eq!(R626IF_4F2B90_FMT, b"P %d\0");
        assert_eq!(R626IF_4F2B90_FMT_PTR, 0x0059_A3D9);
        assert_eq!((0x10000 >> 16) + 0, 1);

        // Captured state: gate 8244D4 == 0 -> immediate 0 for all seven dumps.
        for d in 0..7 {
            let mut out = Vec::new();
            let r = model_4f2b90(
                R626IF_4F2B90_8244D4_DUMP[d],
                R626IF_4F2B90_826566_DUMP[d],
                || panic!("gate 0 must not call 4E5530"),
                || panic!("gate 0 must not call 4F2D50"),
                &mut out,
            );
            assert_eq!(r, 0);
            assert!(out.is_empty());
        }

        // gate open, index 7+1=8 -> rejected at the limit.
        let mut out = Vec::new();
        let r = model_4f2b90(
            1,
            0x10000,
            || 7,
            || panic!("limit must precede probe"),
            &mut out,
        );
        assert_eq!(r, 0);
        assert!(out.is_empty());
        // index 6+1=7 < 8, probe false -> 1 without formatting.
        assert_eq!(model_4f2b90(1, 0x10000, || 6, || false, &mut out), 1);
        assert!(out.is_empty());
        // probe true -> "P 7" then 4F2F10.
        let mut out = Vec::new();
        assert_eq!(model_4f2b90(1, 0x10000, || 6, || true, &mut out), 1);
        assert_eq!(out, vec!["P 7".to_string(), "4f2f10".to_string()]);
        // arithmetic shift of the high 16 bits: 0xFFFF0000 -> -1 -> 6-1=5.
        let mut out = Vec::new();
        assert_eq!(model_4f2b90(1, 0xFFFF_0000, || 6, || true, &mut out), 1);
        assert_eq!(out[0], "P 5");
    }
    // sub_5683E6: count source floats -> 2*count dst floats; weights (s,1).
    fn model_5683e6(scale: f32, count: usize, src: &[f32], dst: &mut [f32]) {
        for k in 0..count {
            dst[2 * k] += scale * src[k];
            dst[2 * k + 1] += src[k];
        }
    }

    #[test]
    fn r626if_5683e6_x87_weighted_accum_scale_first() {
        assert_eq!(R626IF_5683E6_EA, 0x0056_83E6);
        for count in 0..=9usize {
            let src: Vec<f32> = (0..count).map(|k| k as f32 + 1.0).collect();
            let mut dst = vec![10.0f32; 2 * count + 4];
            model_5683e6(2.0, count, &src, &mut dst);
            for k in 0..count {
                assert_eq!(dst[2 * k], 10.0 + 2.0 * (k as f32 + 1.0));
                assert_eq!(dst[2 * k + 1], 10.0 + (k as f32 + 1.0));
            }
            // odd counts take the scalar tail; nothing is written past 2*count.
            for j in 2 * count..2 * count + 4 {
                assert_eq!(dst[j], 10.0);
            }
        }
        // count == 0 leaves the destination untouched.
        let mut dst = [3.0f32; 4];
        model_5683e6(2.0, 0, &[], &mut dst);
        assert_eq!(dst, [3.0; 4]);
        // negative scale and odd count (pair loop + tail).
        let src = [1.0f32, 2.0, 3.0];
        let mut dst = [0.0f32; 6];
        model_5683e6(-1.5, 3, &src, &mut dst);
        assert_eq!(dst, [-1.5, 1.0, -3.0, 2.0, -4.5, 3.0]);
    }

    // sub_56846B: count source floats -> 2*count dst floats; weights (1,s) at
    // a1[1].  (The disassembly loads `fld dword ptr [esi+4]`.)
    fn model_56846b(scale: f32, count: usize, src: &[f32], dst: &mut [f32]) {
        for k in 0..count {
            dst[2 * k] += src[k];
            dst[2 * k + 1] += scale * src[k];
        }
    }

    #[test]
    fn r626if_56846b_x87_weighted_accum_scale_second() {
        assert_eq!(R626IF_56846B_EA, 0x0056_846B);
        for count in 0..=9usize {
            let src: Vec<f32> = (0..count).map(|k| k as f32 + 1.0).collect();
            let mut dst = vec![10.0f32; 2 * count + 4];
            model_56846b(2.0, count, &src, &mut dst);
            for k in 0..count {
                assert_eq!(dst[2 * k], 10.0 + (k as f32 + 1.0));
                assert_eq!(dst[2 * k + 1], 10.0 + 2.0 * (k as f32 + 1.0));
            }
            for j in 2 * count..2 * count + 4 {
                assert_eq!(dst[j], 10.0);
            }
        }
        let mut dst = [3.0f32; 4];
        model_56846b(2.0, 0, &[], &mut dst);
        assert_eq!(dst, [3.0; 4]);
        let src = [1.0f32, 2.0, 3.0];
        let mut dst = [0.0f32; 6];
        model_56846b(-1.5, 3, &src, &mut dst);
        assert_eq!(dst, [1.0, -1.5, 2.0, -3.0, 3.0, -4.5]);
    }

    // sub_57B56C: 2*count source floats scaled element-wise by (s,1, s,1, ...).
    fn model_57b56c(scale: f32, count: usize, src: &[f32], dst: &mut [f32]) {
        for j in 0..2 * count {
            dst[j] += if j % 2 == 0 { scale * src[j] } else { src[j] };
        }
    }

    #[test]
    fn r626if_57b56c_x87_alt_weight_accum_even_scaled() {
        assert_eq!(R626IF_57B56C_EA, 0x0057_B56C);
        for count in 0..=9usize {
            let src: Vec<f32> = (0..2 * count).map(|k| k as f32 + 1.0).collect();
            let mut dst = vec![10.0f32; 2 * count + 2];
            model_57b56c(2.5, count, &src, &mut dst);
            for j in 0..2 * count {
                let v = j as f32 + 1.0;
                let expect = if j % 2 == 0 { 10.0 + 2.5 * v } else { 10.0 + v };
                assert_eq!(dst[j], expect);
            }
            for j in 2 * count..2 * count + 2 {
                assert_eq!(dst[j], 10.0);
            }
        }
        let mut dst = [3.0f32; 4];
        model_57b56c(2.5, 0, &[], &mut dst);
        assert_eq!(dst, [3.0; 4]);
        // lone odd element (tail): dst0 += s*src0, dst1 += src1.
        let src = [1.0f32, 2.0];
        let mut dst = [0.0f32; 2];
        model_57b56c(-0.5, 1, &src, &mut dst);
        assert_eq!(dst, [-0.5, 2.0]);
    }

    // sub_57B5F3: 2*count source floats scaled element-wise by (1,s, 1,s, ...)
    // with s read from a1[1] (`fld dword ptr [esi+4]`).
    fn model_57b5f3(scale: f32, count: usize, src: &[f32], dst: &mut [f32]) {
        for j in 0..2 * count {
            dst[j] += if j % 2 == 0 { src[j] } else { scale * src[j] };
        }
    }

    #[test]
    fn r626if_57b5f3_x87_alt_weight_accum_odd_scaled() {
        assert_eq!(R626IF_57B5F3_EA, 0x0057_B5F3);
        for count in 0..=9usize {
            let src: Vec<f32> = (0..2 * count).map(|k| k as f32 + 1.0).collect();
            let mut dst = vec![10.0f32; 2 * count + 2];
            model_57b5f3(2.5, count, &src, &mut dst);
            for j in 0..2 * count {
                let v = j as f32 + 1.0;
                let expect = if j % 2 == 0 { 10.0 + v } else { 10.0 + 2.5 * v };
                assert_eq!(dst[j], expect);
            }
            for j in 2 * count..2 * count + 2 {
                assert_eq!(dst[j], 10.0);
            }
        }
        let mut dst = [3.0f32; 4];
        model_57b5f3(2.5, 0, &[], &mut dst);
        assert_eq!(dst, [3.0; 4]);
        let src = [1.0f32, 2.0];
        let mut dst = [0.0f32; 2];
        model_57b5f3(-0.5, 1, &src, &mut dst);
        assert_eq!(dst, [1.0, -1.0]);
    }
    fn model_5509f0(
        this: u32,
        has_vtable: bool,
        bytes: &[u8; 1024],
        fallback_ret: u32,
        out: &mut [u32; 256],
    ) -> u32 {
        assert_ne!(this, 0);
        if !has_vtable {
            return fallback_ret;
        }
        for i in 0..R626IF_5509F0_COUNT {
            let b0 = bytes[4 * i] as u32;
            let b1 = bytes[4 * i + 1] as u32;
            let b2 = bytes[4 * i + 2] as u32;
            out[i] = (b0 << 16) | (b1 << 8) | b2 | R626IF_5509F0_ALPHA;
        }
        256
    }

    #[test]
    fn r626if_5509f0_palette_expand() {
        assert_eq!(R626IF_5509F0_DEFAULT_THIS, 0x009E_D650);
        assert_eq!(R626IF_5509F0_9ED650_24_DUMP, [0; 7]);
        assert_eq!(R626IF_5509F0_VT_OFFSET, 0x24);
        assert_eq!(R626IF_5509F0_VT_METHOD, 0x10);
        assert_eq!(R626IF_5509F0_COUNT, 256);
        assert_eq!(R626IF_5509F0_FALLBACK_LEN, 0x400);
        assert_eq!(R626IF_5509F0_ALPHA, 0xFF00_0000);
        assert_eq!(R626IF_5509F0_COUNT * 4, R626IF_5509F0_FALLBACK_LEN as usize);

        let mut bytes = [0u8; 1024];
        bytes[0..4].copy_from_slice(&[0x00, 0x11, 0x22, 0x33]);
        bytes[4..8].copy_from_slice(&[0xAB, 0xCD, 0xEF, 0x99]);
        bytes[1020..1024].copy_from_slice(&[0x7F, 0x80, 0x81, 0x82]);
        let mut out = [0u32; 256];
        // dump: [0x9ED650+0x24] == 0 x7 -> with null a1 the fallback site is used.
        for d in 0..7 {
            assert_eq!(R626IF_5509F0_9ED650_24_DUMP[d], 0);
            let mut o = [0xDEAD_BEEFu32; 256];
            let r = model_5509f0(
                R626IF_5509F0_DEFAULT_THIS,
                R626IF_5509F0_9ED650_24_DUMP[d] != 0,
                &bytes,
                0x400,
                &mut o,
            );
            assert_eq!(r, 0x400);
            assert!(o.iter().all(|&x| x == 0xDEAD_BEEF));
        }

        let r = model_5509f0(R626IF_5509F0_DEFAULT_THIS, true, &bytes, 0x400, &mut out);
        assert_eq!(r, 256);
        assert_eq!(out[0], 0xFF00_1122);
        assert_eq!(out[1], 0xFFAB_CDEF);
        assert_eq!(out[255], 0xFF7F_8081);
        assert_eq!(out.iter().filter(|&&x| x >> 24 == 0xFF).count(), 256);
        // The 4th source byte is ignored.
        bytes[3] = 0xEE;
        let mut again = [0u32; 256];
        model_5509f0(R626IF_5509F0_DEFAULT_THIS, true, &bytes, 0, &mut again);
        assert_eq!(again[0], 0xFF00_1122);
    }

    fn pack4(v: [u16; 4]) -> u64 {
        (v[0] as u64) | ((v[1] as u64) << 16) | ((v[2] as u64) << 32) | ((v[3] as u64) << 48)
    }
    fn punpcklbw(a: u64, b: u64) -> u64 {
        let ab = a.to_le_bytes();
        let bb = b.to_le_bytes();
        let mut out = [0u8; 8];
        for i in 0..4 {
            out[2 * i] = ab[i];
            out[2 * i + 1] = bb[i];
        }
        u64::from_le_bytes(out)
    }
    fn punpckhbw(a: u64, b: u64) -> u64 {
        let ab = a.to_le_bytes();
        let bb = b.to_le_bytes();
        let mut out = [0u8; 8];
        for i in 0..4 {
            out[2 * i] = ab[4 + i];
            out[2 * i + 1] = bb[4 + i];
        }
        u64::from_le_bytes(out)
    }
    fn pmulhw(a: u64, b: u64) -> u64 {
        let mut out = 0u64;
        for i in 0..4 {
            let x = ((a >> (16 * i)) & 0xFFFF) as u16 as i16 as i32;
            let y = ((b >> (16 * i)) & 0xFFFF) as u16 as i16 as i32;
            let p = (x * y) >> 16;
            out |= (p as u16 as u64) << (16 * i);
        }
        out
    }
    fn paddsw(a: u64, b: u64) -> u64 {
        let mut out = 0u64;
        for i in 0..4 {
            let x = ((a >> (16 * i)) & 0xFFFF) as u16 as i16 as i32;
            let y = ((b >> (16 * i)) & 0xFFFF) as u16 as i16 as i32;
            let s = (x + y).clamp(i16::MIN as i32, i16::MAX as i32) as i16 as u16 as u64;
            out |= s << (16 * i);
        }
        out
    }
    fn load_words4(dst: &[i16], at: usize) -> u64 {
        pack4([
            dst[at] as u16,
            dst[at + 1] as u16,
            dst[at + 2] as u16,
            dst[at + 3] as u16,
        ])
    }
    fn store_words4(dst: &mut [i16], at: usize, v: u64) {
        for i in 0..4 {
            dst[at + i] = ((v >> (16 * i)) & 0xFFFF) as u16 as i16;
        }
    }

    fn model_579f47(
        mm4_in: u64,
        mm5_in: u64,
        weights: [i16; 4],
        count: usize,
        src: &[u8],
        dst: &mut [i16],
    ) {
        let w = pack4([
            weights[0] as u16,
            weights[1] as u16,
            weights[2] as u16,
            weights[3] as u16,
        ]);
        let blocks = count / 4;
        let tail = count % 4;
        for blk in 0..blocks {
            let mut b = [0u8; 8];
            b.copy_from_slice(&src[blk * 8..blk * 8 + 8]);
            let mm3 = u64::from_le_bytes(b);
            let lo = punpcklbw(mm4_in, mm3);
            let hi = punpckhbw(mm5_in, mm3);
            let r1 = paddsw(pmulhw(w, lo), load_words4(dst, blk * 8));
            let r2 = paddsw(pmulhw(w, hi), load_words4(dst, blk * 8 + 4));
            store_words4(dst, blk * 8, r1);
            store_words4(dst, blk * 8 + 4, r2);
        }
        let base = blocks * 8;
        for k in 0..tail {
            let b0 = src[base + 2 * k] as u64;
            let b1 = src[base + 2 * k + 1] as u64;
            let mm1 = (b0 << 8) | (b1 << 24);
            let d =
                (dst[base + 2 * k] as u16 as u64) | ((dst[base + 2 * k + 1] as u16 as u64) << 16);
            let r = paddsw(pmulhw(w, mm1) & 0xFFFF_FFFF, d);
            dst[base + 2 * k] = (r & 0xFFFF) as u16 as i16;
            dst[base + 2 * k + 1] = ((r >> 16) & 0xFFFF) as u16 as i16;
        }
    }

    #[test]
    fn r626if_579f47_mmx_fixed_point_accumulate() {
        assert_eq!(R626IF_579F47_EA, 0x0057_9F47);
        assert_eq!(R626IF_579F47_BLOCK, 4);
        // helper sanity: pmulhw/paddsw are signed 16-bit lane ops.
        assert_eq!(
            pmulhw(pack4([0x0100, 0, 0, 0]), pack4([10 << 8, 0, 0, 0])),
            10
        );
        assert_eq!(
            paddsw(pack4([i16::MAX as u16, 0, 0, 0]), pack4([5, 0, 0, 0])),
            i16::MAX as u64
        );
        assert_eq!(
            paddsw(
                pack4([i16::MIN as u16, 0, 0, 0]),
                pack4([(-5i16) as u16, 0, 0, 0])
            ),
            i16::MIN as u16 as u64
        );

        // count 4 = one block, mm4=mm5=0.  Weights [0x100,0x40,0x20,0x10].
        let weights = [0x0100i16, 0x0040, 0x0020, 0x0010];
        let src = [10u8, 20, 30, 40, 50, 60, 70, 80];
        let mut dst = [0i16; 8];
        model_579f47(0, 0, weights, 4, &src, &mut dst);
        assert_eq!(dst, [10, 5, 3, 2, 50, 15, 8, 5]);

        // count 8 = two blocks: weights repeat every 4 source bytes.
        let mut src16 = [0u8; 16];
        src16[..8].copy_from_slice(&src);
        src16[8..].copy_from_slice(&[10, 20, 30, 40, 50, 60, 70, 80]);
        let mut dst16 = [0i16; 16];
        model_579f47(0, 0, weights, 8, &src16, &mut dst16);
        assert_eq!(&dst16[..8], &[10, 5, 3, 2, 50, 15, 8, 5]);
        assert_eq!(&dst16[8..], &[10, 5, 3, 2, 50, 15, 8, 5]);

        // count 5 = one block + one tail pixel (source bytes 8, 9).
        let mut src10 = [0u8; 10];
        src10[..8].copy_from_slice(&src);
        src10[8] = 21;
        src10[9] = 12;
        let mut dst10 = [0i16; 10];
        model_579f47(0, 0, weights, 5, &src10, &mut dst10);
        assert_eq!(&dst10[..8], &[10, 5, 3, 2, 50, 15, 8, 5]);
        // tail: word0 = w0*(21<<8)>>16 = 21; word1 = w1*(12<<8)>>16 = 3.
        assert_eq!(&dst10[8..], &[21, 3]);
        // count 3: no block, three tail pixels.
        let mut src6 = [0u8; 6];
        src6.copy_from_slice(&[1, 2, 3, 4, 5, 6]);
        let mut dst6 = [0i16; 6];
        model_579f47(0, 0, weights, 3, &src6, &mut dst6);
        assert_eq!(dst6, [1, 0, 3, 1, 5, 1]);

        // paddsw saturation on the block path (weight 0x7FFF, src 127).
        let mut s = [0u8; 8];
        s[0] = 127;
        let mut d = [20000i16, 0, 0, 0, 0, 0, 0, 0];
        model_579f47(0, 0, [0x7FFF, 0, 0, 0], 4, &s, &mut d);
        assert_eq!(d[0], i16::MAX);
        let mut d = [-20000i16, 0, 0, 0, 0, 0, 0, 0];
        model_579f47(0, 0, [i16::MIN, 0, 0, 0], 4, &s, &mut d);
        assert_eq!(d[0], i16::MIN);
    }

    #[test]
    fn r626if_453988_exception_filter() {
        assert_eq!(R626IF_453988_5C39A0_DUMP, [1; 7]);
        assert_eq!(R626IF_453988_EXCEPTION_CODE, 0x8000_0003);
        assert_eq!(R626IF_453988_NAME, b"except.txt");
        assert_eq!(R626IF_453988_MODE, b"wt");
        assert_eq!(R626IF_453988_FMT, b"Exception caught!\n%s");
        assert_eq!(R626IF_453988_NAME.len(), 10);
        assert_eq!(R626IF_453988_MODE.len(), 2);
        assert_eq!(R626IF_453988_FMT.len(), 20);

        fn model(code: u32, file_ok: bool, log: &mut Vec<&'static str>) -> [u32; 2] {
            let flag = if code == R626IF_453988_EXCEPTION_CODE {
                1u32
            } else {
                0u32
            };
            log.push("58f66c");
            log.push("453c90");
            log.push("54d4bd");
            log.push("546118");
            if file_ok {
                log.push("546230");
                log.push("54d560");
                log.push("5462d0");
            }
            log.push("4010e0");
            [flag, 0]
        }

        let mut log = Vec::new();
        let r = model(0x8000_0003, true, &mut log);
        assert_eq!(r[0], 1);
        assert_eq!(r[1], 0);
        assert_eq!(
            log,
            vec!["58f66c", "453c90", "54d4bd", "546118", "546230", "54d560", "5462d0", "4010e0"]
        );
        // other exception codes clear the flag (ebx=0) but still take the path.
        let mut log = Vec::new();
        let r = model(0xC000_0005, false, &mut log);
        assert_eq!(r, [0, 0]);
        assert_eq!(log, vec!["58f66c", "453c90", "54d4bd", "546118", "4010e0"]);
        // 0x5C39A0 is overwritten from its dumped value 1 to 0 on every capture.
        for d in 0..7 {
            assert_ne!(R626IF_453988_5C39A0_DUMP[d], 0);
            assert_eq!(model(0, false, &mut Vec::new())[1], 0);
        }
    }
    fn model_485fd0(flags: &[u8; 10], a: i32, b: i32, log: &mut Vec<(i32, i32)>) -> i32 {
        let v3 = a.wrapping_add(R626IF_485FD0_A_BIAS);
        let mut i = 0usize;
        while i < R626IF_485FD0_ENTRIES {
            if flags[i] != 0 {
                log.push((v3, b.wrapping_add(R626IF_485FD0_STEP * i as i32)));
            }
            i += 1;
        }
        9
    }

    #[test]
    fn r626if_485fd0_ten_row_colour_ramp() {
        assert_eq!(R626IF_485FD0_TABLE, 0x0072_6EF0);
        assert_eq!(R626IF_485FD0_STRIDE, 120);
        assert_eq!(R626IF_485FD0_ENTRIES, 10);
        assert_eq!(R626IF_485FD0_STEP, 20);
        assert_eq!(R626IF_485FD0_COLOR, 0xFF34_F9D5);
        assert_eq!(R626IF_485FD0_COLOR as i32, -13_305_387);
        assert_eq!(R626IF_485FD0_A_OFFSET, 0x0A);
        assert_eq!(R626IF_485FD0_B_OFFSET, 0x0C);
        assert_eq!(R626IF_485FD0_A_BIAS, 0x46);
        assert_eq!(R626IF_485FD0_FLAGS_DUMP, [[0u8; 10]; 7]);
        assert_eq!(9 * R626IF_485FD0_STEP, 180);

        // Captured flags: every one of the 10 rows has byte 0 == 0 -> no calls;
        // returns the last loop index 9.
        for d in 0..7 {
            let mut log = Vec::new();
            assert_eq!(
                model_485fd0(&R626IF_485FD0_FLAGS_DUMP[d], 0x1234, 0x40, &mut log),
                9
            );
            assert!(log.is_empty());
        }

        let mut flags = [0u8; 10];
        flags[2] = 1;
        flags[6] = 7;
        let mut log = Vec::new();
        assert_eq!(model_485fd0(&flags, 0x100, 0x40, &mut log), 9);
        // v3 is constant (+0x46 bias); v4 starts at +0x40 and steps by 20.
        assert_eq!(log, vec![(0x146, 0x40 + 40), (0x146, 0x40 + 120)]);
    }

    fn model_56abb0(
        a3: u32,
        handle: u32,
        fields: [u32; 5],
        make: impl FnOnce(&[u32; 7]) -> u32,
        log: &mut Vec<String>,
    ) -> u32 {
        if handle == 0 {
            return 0;
        }
        let args = [
            fields[0], fields[1], fields[2], fields[3], a3, fields[4], handle,
        ];
        let r = make(&args);
        if r != 0 {
            return r;
        }
        log.push(format!("551040({handle:#x})"));
        0
    }

    #[test]
    fn r626if_56abb0_open_query_make_release() {
        assert_eq!(R626IF_56ABB0_DEFAULT_THIS, 0x009E_D650);
        assert_eq!(R626IF_56ABB0_CALL_OPEN, 0x0055_0E30);
        assert_eq!(R626IF_56ABB0_CALL_QUERY, 0x0055_1130);
        assert_eq!(R626IF_56ABB0_CALL_MAKE, 0x0056_A9E0);
        assert_eq!(R626IF_56ABB0_CALL_RELEASE, 0x0055_1040);
        for d in 0..7 {
            assert_eq!(R626IF_56ABB0_9ED650_DUMP[d][5], 0x280);
            assert_eq!(R626IF_56ABB0_9ED650_DUMP[d][6], 0x1E0);
            assert_eq!(R626IF_56ABB0_9ED650_DUMP[d][0x24 / 4], 0);
        }

        // open returns 0 -> no query/make/release, null result.
        let r = model_56abb0(
            7,
            0,
            [1, 2, 3, 4, 5],
            |_| panic!("must not make"),
            &mut Vec::new(),
        );
        assert_eq!(r, 0);

        // query fields [v11,v12,v13[0],v10,v9] + a3 + handle in argument order.
        let fields = [0x11u32, 0x12, 0x13, 0x14, 0x15];
        let mut seen = Vec::new();
        let mut log = Vec::new();
        let r = model_56abb0(
            0x33,
            0x5555,
            fields,
            |args| {
                seen = args.to_vec();
                0x900
            },
            &mut log,
        );
        assert_eq!(r, 0x900);
        assert_eq!(seen, vec![0x11, 0x12, 0x13, 0x14, 0x33, 0x15, 0x5555]);
        assert!(log.is_empty());

        // make returns null -> 551040(default this, handle) releases and null.
        let mut log = Vec::new();
        let r = model_56abb0(0x33, 0x7777, fields, |_| 0, &mut log);
        assert_eq!(r, 0);
        assert_eq!(log, vec!["551040(0x7777)"]);
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    struct F55 {
        state: u32,
        handle: u32,
        p: [u32; 4],
    }

    fn model_55f430(
        o: &mut F55,
        mut ready1: impl FnMut(u32) -> bool,
        mut final_ok: impl FnMut(u32) -> bool,
        log: &mut Vec<String>,
    ) -> u32 {
        o.state = 0;
        log.push(format!("575dd0({:#x})", o.handle));
        log.push("5c39fc=0".to_string());
        if !ready1(o.handle) {
            return o.state;
        }
        log.push(format!(
            "576020(eax={:#x},edx={:#x},ecx={:#x},ebx={:#x},stack={:#x})",
            o.handle, o.p[0], o.p[2], o.p[1], o.p[3]
        ));
        log.push(format!("575b40({:#x})", o.handle));
        log.push(format!("575b60({:#x})", o.handle));
        if final_ok(o.handle) {
            log.push(format!("575b80({:#x})", o.handle));
            return 0;
        }
        o.state = 1;
        o.state
    }

    #[test]
    fn r626if_55f430_init_sequence() {
        assert_eq!(R626IF_55F430_9EEC8C_DUMP, [0; 7]);
        assert_eq!(R626IF_55F430_5C39FC_DUMP, [0; 7]);
        assert_eq!(R626IF_55F430_STATE_OFFSET, 0x38);
        assert_eq!(R626IF_55F430_HANDLE_OFFSET, 0x3C);
        assert_eq!(R626IF_55F430_PARAM_OFFSETS, [0x44, 0x48, 0x4C, 0x50]);

        let base = F55 {
            state: 0xFFFF,
            handle: 0x1234,
            p: [0xA1, 0xA2, 0xA3, 0xA4],
        };

        // 5759B0 == 0: state cleared to 0, returns it, no later calls.
        let mut o = base.clone();
        let mut log = Vec::new();
        let r = model_55f430(&mut o, |_| false, |_| panic!("stop early"), &mut log);
        assert_eq!(r, 0);
        assert_eq!(o.state, 0);
        assert_eq!(log, vec!["575dd0(0x1234)", "5c39fc=0"]);

        // 5752E0 != 0 -> 575B80 and return 0; state stays 0.
        let mut o = base.clone();
        let mut log = Vec::new();
        let r = model_55f430(
            &mut o,
            |h| {
                assert_eq!(h, 0x1234);
                true
            },
            |_| true,
            &mut log,
        );
        assert_eq!(r, 0);
        assert_eq!(o.state, 0);
        assert_eq!(
            log,
            vec![
                "575dd0(0x1234)",
                "5c39fc=0",
                "576020(eax=0x1234,edx=0xa1,ecx=0xa3,ebx=0xa2,stack=0xa4)",
                "575b40(0x1234)",
                "575b60(0x1234)",
                "575b80(0x1234)"
            ]
        );

        // 5752E0 == 0 -> state = 1 and return 1, no 575B80.
        let mut o = base.clone();
        let mut log = Vec::new();
        let r = model_55f430(&mut o, |_| true, |_| false, &mut log);
        assert_eq!(r, 1);
        assert_eq!(o.state, 1);
        assert_eq!(log.len(), 5);
        assert!(!log.iter().any(|s| s.starts_with("575b80")));
    }

    #[test]
    fn r626if_56bc40_nibble_replicate() {
        assert_eq!(R626IF_56BC40_EA, 0x0056_BC40);
        assert_eq!(R626IF_56BC40_REPLICATE, 0x11);
        fn expand(src: &[u16], count: usize) -> Vec<u32> {
            let mut out = Vec::new();
            for i in 0..count {
                let v = src[i] as u32;
                let mut w = 0u32;
                for n in 0..4 {
                    let nib = (v >> (4 * n)) & 0xF;
                    w |= (nib * R626IF_56BC40_REPLICATE) << (8 * n);
                }
                out.push(w);
            }
            out
        }
        assert_eq!(expand(&[0x1234], 1), vec![0x1122_3344]);
        assert_eq!(expand(&[0x8421], 1), vec![0x8844_2211]);
        assert_eq!(
            expand(&[0xA000, 0x0000, 0xFFFF], 3),
            vec![0xAA00_0000, 0x0000_0000, 0xFFFF_FFFF]
        );
        // count 0 writes nothing; each nibble maps to nib*0x11 in its byte.
        assert!(expand(&[0x1234], 0).is_empty());
        for n in 0..16u32 {
            let v = (n | (n << 4) | (n << 8) | (n << 12)) as u16;
            let mut w = 0u32;
            for b in 0..4 {
                w |= (n * 0x11) << (8 * b);
            }
            assert_eq!(expand(&[v], 1), vec![w]);
        }
        assert_eq!(R626IF_56BC40_REPLICATE * 0xF, 0xFF);
    }

    fn model_443d40(
        a4: i16,
        a1: u32,
        a2: u32,
        alloc: &mut dyn FnMut(u32) -> u32,
        log: &mut Vec<String>,
    ) -> i32 {
        if a4 == R626IF_443D40_WORD_MATCH && a1 != 0 && a2 != 0 {
            for size in R626IF_443D40_ALLOC_SIZES {
                let p = alloc(size);
                log.push(format!("530080({size:#x})->{p:#x}"));
            }
            log.push(format!(
                "481a00(eax=1,ebx=2,ecx={:#x},edx={:#x},stack=[0,1,0,{:#x}])",
                R626IF_443D40_GLOBALS[1], R626IF_443D40_GLOBALS[0], R626IF_443D40_CALLBACK
            ));
            return R626IF_443D40_RETURN;
        }
        0
    }

    #[test]
    fn r626if_443d40_guarded_registration() {
        assert_eq!(R626IF_443D40_WORD_MATCH, 13);
        assert_eq!(R626IF_443D40_ALLOC_SIZES, [0x40C, 0x2FB, 0x2FC]);
        assert_eq!(
            R626IF_443D40_GLOBALS,
            [0x0066_1A4C, 0x0066_1A50, 0x0066_1A54]
        );
        assert_eq!(R626IF_443D40_GLOBAL_DUMP, [[0u32; 7]; 3]);
        assert_eq!(
            R626IF_443D40_GLOBAL_DUMP
                .iter()
                .flatten()
                .filter(|&&x| x != 0)
                .count(),
            0
        );
        assert_eq!(R626IF_443D40_CALLBACK, 0x0044_3A90);

        let mut log = Vec::new();
        let mut n = 0u32;
        let r = model_443d40(
            13,
            1,
            1,
            &mut |_| {
                n += 1;
                0x500 + n
            },
            &mut log,
        );
        assert_eq!(r, 2);
        assert_eq!(
            log,
            vec![
                "530080(0x40c)->0x501",
                "530080(0x2fb)->0x502",
                "530080(0x2fc)->0x503",
                "481a00(eax=1,ebx=2,ecx=0x661a50,edx=0x661a4c,stack=[0,1,0,0x443a90])"
            ]
        );

        // Each guard fails independently: wrong word, null a1, null a2.
        for (w, a1, a2) in [(12i16, 1u32, 1u32), (14, 1, 1), (13, 0, 1), (13, 1, 0)] {
            let mut log = Vec::new();
            let r = model_443d40(w, a1, a2, &mut |_| panic!("must not allocate"), &mut log);
            assert_eq!(r, 0);
            assert!(log.is_empty());
        }
    }

    fn model_55b270(src: &[u8], count: usize, table: &[[u8; 4]; 16]) -> Vec<u8> {
        let mut out = Vec::new();
        for i in 0..count {
            let byte = src[i >> 1];
            let nib = if i & 1 == 0 { byte & 0x0F } else { byte >> 4 };
            let rec = table[nib as usize];
            out.push((rec[3] & 0xF0) | (rec[1] >> 4));
        }
        out
    }

    #[test]
    fn r626if_55b270_lut_nibble_unpack() {
        assert_eq!(R626IF_55B270_TABLE, 0x00A1_133C);
        assert_eq!(R626IF_55B270_EA, 0x0055_B270);
        let src = [0x10u8, 0x32, 0x54, 0x76, 0x98, 0xBA, 0xDC, 0xFE];

        // normal captures: 6/7 dumps hold the RGB ramp LUT.
        let expect_normal = vec![
            0x00u8, 0x10, 0x30, 0x50, 0x70, 0x90, 0xB0, 0xD0, 0xF0, 0xF2, 0xF4, 0xF6, 0xF9, 0xFB,
            0xFD, 0xFF,
        ];
        assert_eq!(expect_normal.len(), 16);
        assert_eq!(model_55b270(&src, 16, &R626IF_A1133C_NORMAL), expect_normal);
        assert_eq!(
            model_55b270(&src, 5, &R626IF_A1133C_NORMAL)[..5],
            expect_normal[..5]
        );

        // dialog capture: RGB=0xFF, alpha ramp. Output swaps to (alpha hi | 0x0F).
        let expect_dialog: Vec<u8> = (0..16u8).map(|n| (n << 4) | 0x0F).collect();
        assert_eq!(expect_dialog[0], 0x0F);
        assert_eq!(expect_dialog[15], 0xFF);
        assert_eq!(model_55b270(&src, 16, &R626IF_A1133C_DIALOG), expect_dialog);
        assert_ne!(
            model_55b270(&src, 16, &R626IF_A1133C_NORMAL),
            model_55b270(&src, 16, &R626IF_A1133C_DIALOG)
        );
        // Only byte 1 (>>4) and byte 3 (&0xF0) of each LUT record are used.
        assert_eq!(R626IF_A1133C_NORMAL[10], [0x48, 0x48, 0x48, 0xFF]);
        assert_eq!(R626IF_A1133C_DIALOG[9], [0xFF, 0xFF, 0xFF, 0x99]);
        // nibble order: even output index = low nibble, odd = high nibble.
        assert_eq!(
            model_55b270(&[0x10], 2, &R626IF_A1133C_NORMAL),
            vec![0x00, 0x10]
        );
        assert_eq!(model_55b270(&[0x10], 1, &R626IF_A1133C_NORMAL), vec![0x00]);
    }
}
