//! Round 624 Batch HP -- dump-numeric alignment of 14 functions (222-228 B).
//!
//! Evidence: every code pin and global value below was read through
//! `tools/research/dump_align_kit.py` (ranges-mapped sparse dumps; never raw VA
//! indexing). All 14 bodies are byte-identical in 7/7 dumps except `sub_51C5F0`:
//! in the `pause` dump its first 6 bytes are an entry hook (`e9 0f 6a d1 0b 90`)
//! while the remaining 216 bytes match all 7 dumps. Dump globals quoted by the
//! tests were read through the same kit; the table data of the angle function is
//! embedded verbatim.

#![allow(dead_code)]

pub const R624HP_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R624HP_NAMES: [&str; 14] = [
    "sub_478DE0",
    "sub_51C5F0",
    "sub_54B680",
    "sub_452A60",
    "sub_492E50",
    "sub_51B530",
    "sub_4102F0",
    "sub_5580A0",
    "sub_46D3B0",
    "sub_54C260",
    "sub_576020",
    "sub_489B80",
    "sub_52F310",
    "sub_557F00",
];

pub const R624HP_EAS: [u32; 14] = [
    0x0047_8DE0,
    0x0051_C5F0,
    0x0054_B680,
    0x0045_2A60,
    0x0049_2E50,
    0x0051_B530,
    0x0041_02F0,
    0x0055_80A0,
    0x0046_D3B0,
    0x0054_C260,
    0x0057_6020,
    0x0048_9B80,
    0x0052_F310,
    0x0055_7F00,
];

pub const R624HP_SIZES: [u16; 14] = [
    222, 222, 223, 224, 224, 224, 226, 226, 227, 227, 227, 228, 228, 228,
];

pub const R624HP_CODE_SHA256: [&str; 14] = [
    "a025cfec8fdfc7733fa3ed7f6f7f4624b52ea19288d03e4d02d9ff4467cd95ef",
    "83d16868958047ce4563ce6f75ade5275e6e6a0a7656d0677e0f17745a47d6d6",
    "84f4eecf80786d0a53d828ad748e3c3da3c0c2cb636ec0197a754b72d2871644",
    "1c62344b4632a8a27bd21e56688833c04810548a20946740183cb39f43e96f52",
    "15868aaf6e103fc8f3709d48e72d1064e2d26bff3a77f2c14899d69d0e6c80ef",
    "72bdb0185ea37558a89f9862e7249b137235239495a243436f9dce2a3b3e4c30",
    "37dd0343f7c4fa97b904d28cef9d1b987babcf08c415d2ec15e4c175346d9968",
    "83dcfbe402100011520c976218c567f6c2394fd2bac8d7df5508afc9625ec697",
    "298c2adbc72f2a44a695c0712a09c64a06a27e2a64784e61e9706108530774c5",
    "7ae7bb1d39c7549a6ca8c1edc49326e8677428e11b3cc1682696faa4f4fec654",
    "0f73b64896a3cc40ba91bce3e25d6a1b95b2cfb82d297d4fd840ec556aa645b5",
    "620398ac0bc9d36e84e0ccb442fb6282d04da805f71cae3d90a01b378387dcc2",
    "e341af60227026e3aee35d7d7bfac615b34b0e850e4b2cb9a9b674551a43b957",
    "aa5250e5be34726308bd139e9b2287bc1fd6b965fd754d844b4e553c73fe6d6d",
];

pub const R624HP_CODE_FNV64: [u64; 14] = [
    0x67F0_22F7_ED5D_6D4A,
    0xD1E2_32C3_E0FE_EB64,
    0x65FF_C0B2_4F12_B301,
    0x3393_5734_3D93_5433,
    0xBD90_AAB7_CC29_C3C8,
    0x16D7_20B2_E2E7_101A,
    0x38AD_45A2_1086_6E59,
    0x80BB_C5B9_3792_CD72,
    0xE2E5_E84E_F136_48EF,
    0xFA66_69B9_57C7_7D0E,
    0x4B92_147C_D19F_A209,
    0xF8A5_65A4_2F12_AF7E,
    0xD398_7C83_7333_CE4E,
    0x1613_704F_9EE6_C61C,
];

/// 7/7 same except `pause`, which starts with a 6-byte entry hook.
pub const R624HP_CODE_SAME: [bool; 14] = [
    true, false, true, true, true, true, true, true, true, true, true, true, true, true,
];

/// `sub_51C5F0` bytes +6..222 are identical in all 7 dumps.
pub const R624HP_51C5F0_TAIL_SHA256: &str =
    "83a1825f3ff8116ba7c5a5e1948f5a483f0b89d0c6c20b8904d19d7538b5bbc9";
pub const R624HP_51C5F0_TAIL_FNV64: u64 = 0x0DF0_729D_9B14_4CB0;
pub const R624HP_51C5F0_PAUSE_HOOK: [u8; 6] = [0xE9, 0x0F, 0x6A, 0xD1, 0x0B, 0x90];

// ---------------------------------------------------------------------------
// sub_478DE0: key event -> packed value ((keycode << 24) | (state << 8) | 4).
// ---------------------------------------------------------------------------
pub const R624HP_478DE0_STATE_DUMP: [u32; 7] = [28, 28, 28, 28, 28, 0, 0];
pub const R624HP_478DE0_OVERRIDE_DUMP: [u32; 7] = [0; 7];
pub const R624HP_478DE0_EXCLUDED: [i32; 22] = [
    74, 78, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68,
];
pub const R624HP_478DE0_EXCLUDED_NEG1: i32 = -1;
pub const R624HP_478DE0_ISTABLE_SHA256: &str =
    "ba040829641230469743cddec88fc2f3010e8a1ab51fc40e71d1164976855dbd";
pub const R624HP_478DE0_ISTABLE_32: u8 = 0x01;
pub const R624HP_478DE0_ISTABLE_33: u8 = 0x0A;
pub const R624HP_478DE0_ISTABLE_34: u8 = 0x0C;
pub const R624HP_478DE0_ISTABLE_48: u8 = 0x0C;
/// Indices where `IsTable[index] & 0x20 != 0`; a1 = index - 1 is rejected.
pub const R624HP_478DE0_ISTABLE_BLOCK_FIRST: u8 = 49;
pub const R624HP_478DE0_ISTABLE_BLOCK_LAST: u8 = 58;

// ---------------------------------------------------------------------------
// sub_51C5F0: frame-loop gate + trigger block at 0x853B5C (dump state).
// ---------------------------------------------------------------------------
pub const R624HP_51C5F0_853B18: [u32; 7] = [0; 7];
pub const R624HP_51C5F0_853B5C: [u32; 7] = [559, 466, 468, 669, 674, 0, 470];
pub const R624HP_51C5F0_853B64: [u32; 7] = [512, 512, 512, 512, 512, 0, 512];
pub const R624HP_51C5F0_7C4BE4: [u32; 7] = [0; 7];
pub const R624HP_51C5F0_5CEA68: [u32; 7] = [0; 7];
pub const R624HP_51C5F0_7C4BF4: [u32; 7] = [0; 7];
pub const R624HP_51C5F0_7C4CA0: [u32; 7] = [0; 7];
pub const R624HP_51C5F0_853B3C: [u32; 7] = [0; 7];
pub const R624HP_51C5F0_853B60: [u32; 7] = [0; 7];
pub const R624HP_51C5F0_TRIGGER_THRESHOLD: i32 = 192;

// ---------------------------------------------------------------------------
// sub_54B680: 32-entry link state table at 0x9EF3B8 (stride 100 bytes).
// ---------------------------------------------------------------------------
pub const R624HP_54B680_STRIDE: usize = 100;
pub const R624HP_54B680_ENTRIES: usize = 32;
pub const R624HP_54B680_ENABLED_DUMP: [u8; 7] = [1; 7];
pub const R624HP_54B680_TAG_NONZERO_COUNTS: [u8; 7] = [0; 7];
pub const R624HP_54B680_STATE1_COUNTS: [u8; 7] = [10, 9, 9, 8, 8, 2, 2];
pub const R624HP_54B680_ID: [i32; 32] = [
    1184, 1057, 98, 1091, 1124, 1157, 1222, 1255, 1288, 1321, 1354, 1387, 1420, 1453, 1486, 1519,
    1552, 1585, 626, 659, 692, 725, 758, 791, 824, 857, 890, 923, 956, 989, 1022, 1055,
];
pub const R624HP_54B680_STATE: [u8; 32] = [
    1, 1, 0, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1,
];
pub const R624HP_54B680_WORD60: u16 = 4096;
pub const R624HP_54B680_WORD62: [u16; 32] = [
    5328, 2208, 4096, 2144, 2304, 2840, 2968, 4096, 4088, 4128, 4024, 4208, 4096, 4144, 4096, 4096,
    4096, 4864, 4096, 4096, 4096, 4096, 4096, 4096, 4096, 4096, 4096, 4096, 4096, 4096, 4096, 2208,
];
pub const R624HP_54B680_TABLE_SHA256_PAIRFINAL: &str =
    "4dbcbb2c2052313d8f61ffcdf0f6667ae801f470c9120d3d6a8191b70469ecd8";
pub const R624HP_54B680_ACTIVE_IDS: [u8; 10] = [0, 1, 3, 4, 5, 6, 7, 16, 30, 31];

// ---------------------------------------------------------------------------
// sub_452A60: 4-column row lookup using 43/27/84-dword stack callbacks.
// ---------------------------------------------------------------------------
pub const R624HP_452A60_V7_LEN: usize = 43;
pub const R624HP_452A60_V8_LEN: usize = 27;
pub const R624HP_452A60_V6_LEN: usize = 84;
pub const R624HP_452A60_SLOT_A5: usize = 2;
pub const R624HP_452A60_SLOT_A3: usize = 7;
pub const R624HP_452A60_SLOT_V8: usize = 13;
pub const R624HP_452A60_INVALID: i32 = -1;

// ---------------------------------------------------------------------------
// sub_492E50: reset 20 message rows and choose mspause/pause/ad rows.
// ---------------------------------------------------------------------------
pub const R624HP_492E50_729430: [u32; 7] = [0; 7];
pub const R624HP_492E50_729290: [u32; 7] = [0, 0, 0, 0, 0, 52_549_440, 0];
pub const R624HP_492E50_7293A0_PAIRFINAL: [u32; 20] = [0; 20];
pub const R624HP_492E50_7293A0_FIRST_DIALOG: u32 = 6_867_056;
pub const R624HP_492E50_729398: [u32; 7] = [5; 7];
pub const R624HP_492E50_825D6C: [u32; 7] = [0; 7];
pub const R624HP_492E50_661A88: [u32; 7] = [
    6_692_248, 6_692_248, 6_692_248, 6_692_248, 6_692_248, 0, 6_692_248,
];
pub const R624HP_492E50_7C3C10: [u32; 7] = [0; 7];
pub const R624HP_492E50_72939C: [u32; 7] = [
    6_867_056, 6_867_056, 6_867_056, 6_867_056, 6_867_056, 6_867_152, 6_867_056,
];
pub const R624HP_492E50_8ADA84: [u32; 7] = [1; 7];
pub const R624HP_492E50_MSG_68C870: u32 = 0x0068_C870;

// ---------------------------------------------------------------------------
// sub_51B530: recompute 0x82616E/0x826170/0x826172 from 0x5C397C.
// ---------------------------------------------------------------------------
pub const R624HP_51B530_5C397C: [i32; 7] = [128; 7];
pub const R624HP_51B530_826518: [u32; 7] = [0; 7];
pub const R624HP_51B530_82650C: [u16; 7] = [1; 7];
pub const R624HP_51B530_7C3C48: [u32; 7] = [0; 7];
pub const R624HP_51B530_7C3C50_BYTE: u8 = 0;
pub const R624HP_51B530_826568_BEFORE: [u16; 7] = [1; 7];
pub const R624HP_51B530_826568_AFTER: u16 = 2;
pub const R624HP_51B530_INIT_826190: u32 = 3;
pub const R624HP_51B530_INIT_826184: u32 = 9;

// ---------------------------------------------------------------------------
// sub_4102F0: distance scan of the mirror list at racer+0x5B4.
// ---------------------------------------------------------------------------
pub const R624HP_4102F0_853B5C: [u32; 7] = [559, 466, 468, 669, 674, 0, 470];
pub const R624HP_4102F0_PTR_5B4: [u32; 7] = [
    0x005C_B588,
    0x005C_B588,
    0x005C_B588,
    0x005C_B588,
    0x005C_B588,
    0,
    0x005C_B588,
];
pub const R624HP_4102F0_RACER_1F8: [u32; 7] = [5, 5, 5, 5, 5, 0, 5];
pub const R624HP_4102F0_RACER_F8: [u32; 7] = [0x429, 0x429, 0x429, 0x429, 0x429, 0, 0x429];
pub const R624HP_4102F0_V9_FIRST: [u32; 7] = [0; 7];
pub const R624HP_4102F0_V9_COUNT: [u32; 7] = [0; 7];
pub const R624HP_4102F0_V9_WORD4: [u32; 7] = [
    6_692_248, 6_692_248, 6_692_248, 6_692_248, 6_692_248, 0, 6_692_248,
];
pub const R624HP_4102F0_V9_WORD14: [u32; 7] = [640, 640, 640, 640, 640, 0, 640];
pub const R624HP_4102F0_DIST_LIMIT: i32 = 13;
pub const R624HP_4102F0_ADD_853B5C: u32 = 320;

// ---------------------------------------------------------------------------
// sub_5580A0: IPX socket creation (protocol 1000, port 0x452).
// ---------------------------------------------------------------------------
pub const R624HP_5580A0_AF: i32 = 6;
pub const R624HP_5580A0_TYPE: i32 = 2;
pub const R624HP_5580A0_PROTO: i32 = 1000;
pub const R624HP_5580A0_PORT: u16 = 0x0452;
pub const R624HP_5580A0_SOCKADDR_LEN: i32 = 14;
pub const R624HP_5580A0_SOL_SOCKET: i32 = 0xFFFF;
pub const R624HP_5580A0_SO_OPT1: i32 = 0x20;
pub const R624HP_5580A0_SO_OPT2: i32 = 0x400F;

// ---------------------------------------------------------------------------
// sub_46D3B0: shutdown of display objects (dump pointers + per-dump handles).
// ---------------------------------------------------------------------------
pub const R624HP_46D3B0_68943C: [u32; 7] = [
    232_167_532,
    403_561_612,
    403_631_356,
    403_580_428,
    403_471_340,
    403_679_540,
    401_654_668,
];
pub const R624HP_46D3B0_689440: [u32; 7] = [
    232_302_268,
    404_441_140,
    404_339_420,
    404_394_324,
    404_287_092,
    404_398_324,
    402_346_964,
];
pub const R624HP_46D3B0_689524: [u32; 7] = [2996, 2840, 2840, 2840, 2840, 2784, 2792];
pub const R624HP_46D3B0_689444: [u32; 7] = [0; 7];
pub const R624HP_46D3B0_689448_0: [u32; 7] = [
    230_258_276,
    404_369_180,
    404_302_252,
    404_348_044,
    404_249_924,
    117_365_732,
    402_347_284,
];
pub const R624HP_46D3B0_689DAC: [u32; 7] = [1; 7];
pub const R624HP_46D3B0_SLOTS: usize = 16;

// ---------------------------------------------------------------------------
// sub_54C260: fixed-point atan2(y=a1, x=a2), 0x10000 == 360 degrees.
// Interpolation tables at 0x5C6454 / 0x5C6458 (256 u32 each, 7/7 identical).
// ---------------------------------------------------------------------------
pub const R624HP_ATAN_T1_SHA256: &str =
    "6f8fb8518424a32253ce460262d7c78e675d775d05f7a4aad84944b64b89f44e";
pub const R624HP_ATAN_T2_SHA256: &str =
    "4405a367f20b11b8dcc2ff5beaf12f03be1de6a35166919a5538e97af7d81cae";
pub const R624HP_ATAN_T1_0: u32 = 0x0000;
pub const R624HP_ATAN_T1_255: u32 = 0x1FEC;
pub const R624HP_ATAN_T2_0: u32 = 0x0029;
pub const R624HP_ATAN_T2_255: u32 = 0x2000;
pub const R624HP_ATAN_T1_65: u32 = 0x0A22;
pub const R624HP_ATAN_T1_69: u32 = 0x0ABA;
pub const R624HP_ATAN_T1_85: u32 = 0x0D10;
pub const R624HP_ATAN_T1_128: u32 = 0x12E4;
pub const R624HP_ATAN_T1_170: u32 = 0x17E2;
pub const R624HP_ATAN_T1_199: u32 = 0x1AEC;
pub const R624HP_ATAN_T2_65: u32 = 0x0A48;
pub const R624HP_ATAN_T2_69: u32 = 0x0AE0;
pub const R624HP_ATAN_T2_85: u32 = 0x0D34;
pub const R624HP_ATAN_T2_128: u32 = 0x1305;
pub const R624HP_ATAN_T2_170: u32 = 0x17FE;
pub const R624HP_ATAN_T2_199: u32 = 0x1B05;

pub const R624HP_ATAN_T1: [u32; 256] = [
    0x0000, 0x0029, 0x0051, 0x007A, 0x00A3, 0x00CC, 0x00F4, 0x011D, 0x0146, 0x016F, 0x0197, 0x01C0,
    0x01E9, 0x0211, 0x023A, 0x0262, 0x028B, 0x02B4, 0x02DC, 0x0305, 0x032D, 0x0356, 0x037E, 0x03A7,
    0x03CF, 0x03F7, 0x0420, 0x0448, 0x0470, 0x0499, 0x04C1, 0x04E9, 0x0511, 0x0539, 0x0561, 0x0589,
    0x05B1, 0x05D9, 0x0601, 0x0629, 0x0651, 0x0678, 0x06A0, 0x06C8, 0x06EF, 0x0717, 0x073E, 0x0766,
    0x078D, 0x07B5, 0x07DC, 0x0803, 0x082A, 0x0851, 0x0878, 0x089F, 0x08C6, 0x08ED, 0x0914, 0x093B,
    0x0961, 0x0988, 0x09AE, 0x09D5, 0x09FB, 0x0A22, 0x0A48, 0x0A6E, 0x0A94, 0x0ABA, 0x0AE0, 0x0B06,
    0x0B2C, 0x0B51, 0x0B77, 0x0B9D, 0x0BC2, 0x0BE7, 0x0C0D, 0x0C32, 0x0C57, 0x0C7C, 0x0CA1, 0x0CC6,
    0x0CEB, 0x0D10, 0x0D34, 0x0D59, 0x0D7D, 0x0DA2, 0x0DC6, 0x0DEA, 0x0E0F, 0x0E33, 0x0E56, 0x0E7A,
    0x0E9E, 0x0EC2, 0x0EE5, 0x0F09, 0x0F2C, 0x0F50, 0x0F73, 0x0F96, 0x0FB9, 0x0FDC, 0x0FFF, 0x1021,
    0x1044, 0x1067, 0x1089, 0x10AB, 0x10CE, 0x10F0, 0x1112, 0x1134, 0x1156, 0x1177, 0x1199, 0x11BB,
    0x11DC, 0x11FD, 0x121F, 0x1240, 0x1261, 0x1282, 0x12A3, 0x12C3, 0x12E4, 0x1305, 0x1325, 0x1345,
    0x1366, 0x1386, 0x13A6, 0x13C6, 0x13E6, 0x1405, 0x1425, 0x1444, 0x1464, 0x1483, 0x14A2, 0x14C1,
    0x14E0, 0x14FF, 0x151E, 0x153D, 0x155B, 0x157A, 0x1598, 0x15B7, 0x15D5, 0x15F3, 0x1611, 0x162F,
    0x164C, 0x166A, 0x1688, 0x16A5, 0x16C2, 0x16E0, 0x16FD, 0x171A, 0x1737, 0x1754, 0x1770, 0x178D,
    0x17AA, 0x17C6, 0x17E2, 0x17FE, 0x181B, 0x1837, 0x1853, 0x186E, 0x188A, 0x18A6, 0x18C1, 0x18DD,
    0x18F8, 0x1913, 0x192E, 0x1949, 0x1964, 0x197F, 0x199A, 0x19B4, 0x19CF, 0x19E9, 0x1A04, 0x1A1E,
    0x1A38, 0x1A52, 0x1A6C, 0x1A86, 0x1A9F, 0x1AB9, 0x1AD3, 0x1AEC, 0x1B05, 0x1B1F, 0x1B38, 0x1B51,
    0x1B6A, 0x1B83, 0x1B9C, 0x1BB4, 0x1BCD, 0x1BE5, 0x1BFE, 0x1C16, 0x1C2E, 0x1C46, 0x1C5E, 0x1C76,
    0x1C8E, 0x1CA6, 0x1CBE, 0x1CD5, 0x1CED, 0x1D04, 0x1D1B, 0x1D33, 0x1D4A, 0x1D61, 0x1D78, 0x1D8E,
    0x1DA5, 0x1DBC, 0x1DD3, 0x1DE9, 0x1DFF, 0x1E16, 0x1E2C, 0x1E42, 0x1E58, 0x1E6E, 0x1E84, 0x1E9A,
    0x1EB0, 0x1EC5, 0x1EDB, 0x1EF0, 0x1F06, 0x1F1B, 0x1F30, 0x1F45, 0x1F5A, 0x1F6F, 0x1F84, 0x1F99,
    0x1FAE, 0x1FC3, 0x1FD7, 0x1FEC,
];

pub const R624HP_ATAN_T2: [u32; 256] = [
    0x0029, 0x0051, 0x007A, 0x00A3, 0x00CC, 0x00F4, 0x011D, 0x0146, 0x016F, 0x0197, 0x01C0, 0x01E9,
    0x0211, 0x023A, 0x0262, 0x028B, 0x02B4, 0x02DC, 0x0305, 0x032D, 0x0356, 0x037E, 0x03A7, 0x03CF,
    0x03F7, 0x0420, 0x0448, 0x0470, 0x0499, 0x04C1, 0x04E9, 0x0511, 0x0539, 0x0561, 0x0589, 0x05B1,
    0x05D9, 0x0601, 0x0629, 0x0651, 0x0678, 0x06A0, 0x06C8, 0x06EF, 0x0717, 0x073E, 0x0766, 0x078D,
    0x07B5, 0x07DC, 0x0803, 0x082A, 0x0851, 0x0878, 0x089F, 0x08C6, 0x08ED, 0x0914, 0x093B, 0x0961,
    0x0988, 0x09AE, 0x09D5, 0x09FB, 0x0A22, 0x0A48, 0x0A6E, 0x0A94, 0x0ABA, 0x0AE0, 0x0B06, 0x0B2C,
    0x0B51, 0x0B77, 0x0B9D, 0x0BC2, 0x0BE7, 0x0C0D, 0x0C32, 0x0C57, 0x0C7C, 0x0CA1, 0x0CC6, 0x0CEB,
    0x0D10, 0x0D34, 0x0D59, 0x0D7D, 0x0DA2, 0x0DC6, 0x0DEA, 0x0E0F, 0x0E33, 0x0E56, 0x0E7A, 0x0E9E,
    0x0EC2, 0x0EE5, 0x0F09, 0x0F2C, 0x0F50, 0x0F73, 0x0F96, 0x0FB9, 0x0FDC, 0x0FFF, 0x1021, 0x1044,
    0x1067, 0x1089, 0x10AB, 0x10CE, 0x10F0, 0x1112, 0x1134, 0x1156, 0x1177, 0x1199, 0x11BB, 0x11DC,
    0x11FD, 0x121F, 0x1240, 0x1261, 0x1282, 0x12A3, 0x12C3, 0x12E4, 0x1305, 0x1325, 0x1345, 0x1366,
    0x1386, 0x13A6, 0x13C6, 0x13E6, 0x1405, 0x1425, 0x1444, 0x1464, 0x1483, 0x14A2, 0x14C1, 0x14E0,
    0x14FF, 0x151E, 0x153D, 0x155B, 0x157A, 0x1598, 0x15B7, 0x15D5, 0x15F3, 0x1611, 0x162F, 0x164C,
    0x166A, 0x1688, 0x16A5, 0x16C2, 0x16E0, 0x16FD, 0x171A, 0x1737, 0x1754, 0x1770, 0x178D, 0x17AA,
    0x17C6, 0x17E2, 0x17FE, 0x181B, 0x1837, 0x1853, 0x186E, 0x188A, 0x18A6, 0x18C1, 0x18DD, 0x18F8,
    0x1913, 0x192E, 0x1949, 0x1964, 0x197F, 0x199A, 0x19B4, 0x19CF, 0x19E9, 0x1A04, 0x1A1E, 0x1A38,
    0x1A52, 0x1A6C, 0x1A86, 0x1A9F, 0x1AB9, 0x1AD3, 0x1AEC, 0x1B05, 0x1B1F, 0x1B38, 0x1B51, 0x1B6A,
    0x1B83, 0x1B9C, 0x1BB4, 0x1BCD, 0x1BE5, 0x1BFE, 0x1C16, 0x1C2E, 0x1C46, 0x1C5E, 0x1C76, 0x1C8E,
    0x1CA6, 0x1CBE, 0x1CD5, 0x1CED, 0x1D04, 0x1D1B, 0x1D33, 0x1D4A, 0x1D61, 0x1D78, 0x1D8E, 0x1DA5,
    0x1DBC, 0x1DD3, 0x1DE9, 0x1DFF, 0x1E16, 0x1E2C, 0x1E42, 0x1E58, 0x1E6E, 0x1E84, 0x1E9A, 0x1EB0,
    0x1EC5, 0x1EDB, 0x1EF0, 0x1F06, 0x1F1B, 0x1F30, 0x1F45, 0x1F5A, 0x1F6F, 0x1F84, 0x1F99, 0x1FAE,
    0x1FC3, 0x1FD7, 0x1FEC, 0x2000,
];

// ---------------------------------------------------------------------------
// sub_576020: serial port SetCommState (baud index table at 0x5C79B4).
// ---------------------------------------------------------------------------
pub const R624HP_576020_5C79B0_DUMP: [u32; 7] = [0; 7];
pub const R624HP_576020_BAUD: [u32; 17] = [
    300, 600, 1200, 1800, 2000, 2400, 3600, 4800, 7200, 9600, 14400, 19200, 28800, 57600, 115200,
    230400, 1,
];
pub const R624HP_576020_A11EB0_DUMP: [u32; 16] = [0; 16];
pub const R624HP_576020_FLAGS_MASK: u32 = 0xFFFF_B0FD;
pub const R624HP_576020_BYTE_SIZE_ADD: u8 = 5;
pub const R624HP_576020_BAUD_LIMIT: i32 = 16;

// ---------------------------------------------------------------------------
// sub_489B80: build index list and optionally sort/apply the ordering.
// ---------------------------------------------------------------------------
pub const R624HP_489B80_728B0C: [u32; 7] = [0; 7];
pub const R624HP_489B80_OFF_8C: usize = 0x8C;
pub const R624HP_489B80_OFF_E0: usize = 0xE0;
pub const R624HP_489B80_SKIP_SORT: i32 = -2;
pub const R624HP_489B80_CMP: u32 = 0x0048_9980;

// ---------------------------------------------------------------------------
// sub_52F310: text-row layout metrics from the string-index array.
// ---------------------------------------------------------------------------
pub const R624HP_52F310_ADD_WIDTH: u16 = 11;
pub const R624HP_52F310_ROW_MIN: u16 = 20;
pub const R624HP_52F310_HEIGHT_START: u16 = 40;
pub const R624HP_52F310_METRIC_ADD: i32 = 20;

// ---------------------------------------------------------------------------
// sub_557F00: scan 64-byte records for magic 0x08BE and a 48-byte name.
// ---------------------------------------------------------------------------
pub const R624HP_557F00_OFF_5C5814: [u32; 7] = [0x0057_01E0; 7];
pub const R624HP_557F00_PORT: u16 = 0x0452;
pub const R624HP_557F00_VERSION: u32 = 2;
pub const R624HP_557F00_RECORD_MAGIC: u16 = 0x08BE;
pub const R624HP_557F00_RECORD_STRIDE: usize = 64;
pub const R624HP_557F00_NAME_LEN: usize = 48;
pub const R624HP_557F00_NAME_OFF: usize = 0x3C;

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_pin(i: usize) {
        assert_eq!(R624HP_CODE_SHA256[i].len(), 64);
        assert_ne!(R624HP_CODE_FNV64[i], 0);
        assert!(R624HP_EAS[i] >= 0x0040_0000);
        assert_eq!(R624HP_CODE_SAME[i], i != 1);
    }

    #[test]
    fn r624hp_478de0_key_event_pack_and_override() {
        assert_pin(0);
        assert_eq!(R624HP_EAS[0], 0x0047_8DE0);
        assert_eq!(R624HP_SIZES[0], 222);
        assert_eq!(R624HP_478DE0_STATE_DUMP, [28, 28, 28, 28, 28, 0, 0]);
        assert_eq!(R624HP_478DE0_OVERRIDE_DUMP, [0u32; 7]);
        assert_eq!(R624HP_478DE0_ISTABLE_32, 0x01);
        assert_eq!(R624HP_478DE0_ISTABLE_33, 0x0A);
        assert_eq!(R624HP_478DE0_ISTABLE_34, 0x0C);
        assert_eq!(R624HP_478DE0_ISTABLE_48, 0x0C);
        assert_eq!(R624HP_478DE0_ISTABLE_SHA256.len(), 64);

        fn key_551620(a: i32) -> i32 {
            if (0x61..=0x7A).contains(&a) {
                a - 0x20
            } else {
                a
            }
        }
        fn key_478db0(a: i32) -> i32 {
            if a >= 0xE0 {
                a - 0x20
            } else {
                key_551620(a)
            }
        }
        fn blocked(idx: u8) -> bool {
            (R624HP_478DE0_ISTABLE_BLOCK_FIRST..=R624HP_478DE0_ISTABLE_BLOCK_LAST).contains(&idx)
        }
        fn model(
            state: &mut i32,
            override_: &mut i32,
            a1: i32,
            log: &mut Vec<&'static str>,
        ) -> i32 {
            let s = *state;
            let mut v4: i32 = 0;
            let excluded = R624HP_478DE0_EXCLUDED.contains(&s) || s == R624HP_478DE0_EXCLUDED_NEG1;
            if !excluded && a1 >= 32 {
                let idx = (a1.wrapping_add(1) & 0xFF) as u8;
                let bit_set = blocked(idx)
                    || (idx == 33 && (R624HP_478DE0_ISTABLE_33 & 0x20) != 0)
                    || (idx == 32 && (R624HP_478DE0_ISTABLE_32 & 0x20) != 0)
                    || (idx == 34 && (R624HP_478DE0_ISTABLE_34 & 0x20) != 0)
                    || (idx == 48 && R624HP_478DE0_ISTABLE_48 & 0x20 != 0);
                if !bit_set {
                    let key = key_478db0(a1) as u32;
                    v4 = ((key << 24).wrapping_add((s as u32) << 8).wrapping_add(4)) as i32;
                }
            }
            if (*override_ as i8) != 0 {
                v4 = *override_;
                *override_ = 0;
            }
            if (v4 as i8) != 0 {
                log.push("42e0f0:37,127");
                log.push("479b80");
            }
            v4
        }

        let mut log = Vec::new();
        let mut st = 28;
        let mut ov = 0;
        let v = model(&mut st, &mut ov, 32, &mut log);
        assert_eq!(v, (32 << 24) + (28 << 8) + 4);
        assert_eq!(st, 28);
        assert_eq!(ov, 0);
        assert_eq!(log, vec!["42e0f0:37,127", "479b80"]);

        let mut log = Vec::new();
        let mut st = 0;
        let mut ov = 0;
        assert_eq!(model(&mut st, &mut ov, 32, &mut log), (32 << 24) + 4);

        for &bad in R624HP_478DE0_EXCLUDED.iter().chain([-1].iter()) {
            let mut st = bad;
            let mut ov = 0;
            let mut log = Vec::new();
            assert_eq!(model(&mut st, &mut ov, 32, &mut log), 0, "state {bad}");
            assert!(log.is_empty());
        }
        for &ok in [0i32, 1, 12, 28, 58, 69].iter() {
            let mut st = ok;
            let mut ov = 0;
            let mut log = Vec::new();
            assert_eq!(
                model(&mut st, &mut ov, 32, &mut log),
                ok.wrapping_shl(8) + (32 << 24) + 4
            );
        }

        let mut log = Vec::new();
        let mut st = 28;
        let mut ov = 0;
        assert_eq!(model(&mut st, &mut ov, 31, &mut log), 0);
        assert!(log.is_empty());
        let mut log = Vec::new();
        let mut st = 28;
        let mut ov = 0;
        assert_eq!(model(&mut st, &mut ov, 48, &mut log), 0);
        assert!(log.is_empty());
        let mut log = Vec::new();
        let mut st = 28;
        let mut ov = 0;
        assert_eq!(
            model(&mut st, &mut ov, 47, &mut log),
            (47 << 24) + (28 << 8) + 4
        );

        let mut log = Vec::new();
        let mut st = 28;
        let mut ov = 0;
        assert_eq!(
            model(&mut st, &mut ov, 97, &mut log),
            (65 << 24) + (28 << 8) + 4
        );
        assert_eq!(key_478db0(97), 65);
        assert_eq!(key_478db0(224), 192);
        assert_eq!(key_478db0(223), 223);
        assert_eq!(key_478db0(122), 90);
        assert_eq!(key_478db0(123), 123);

        let mut log = Vec::new();
        let mut st = 28;
        let mut ov = 0x1234_5678;
        assert_eq!(model(&mut st, &mut ov, 32, &mut log), 0x1234_5678);
        assert_eq!(ov, 0);
        assert_eq!(st, 28);
        assert_eq!(log.len(), 2);
        let mut log = Vec::new();
        let mut st = 28;
        let mut ov = 0x100;
        assert_eq!(
            model(&mut st, &mut ov, 32, &mut log),
            (32 << 24) + (28 << 8) + 4
        );
        assert_eq!(ov, 0x100);
        assert_eq!(log.len(), 2);
        let mut log = Vec::new();
        let mut st = 28;
        let mut ov = 0x101;
        assert_eq!(model(&mut st, &mut ov, 32, &mut log), 0x101);
        assert_eq!(ov, 0);
        assert_eq!(log.len(), 2);
    }

    #[test]
    fn r624hp_51c5f0_guard_and_trigger_stages() {
        assert_pin(1);
        assert_eq!(R624HP_EAS[1], 0x0051_C5F0);
        assert_eq!(R624HP_SIZES[1], 222);
        assert_eq!(R624HP_51C5F0_TAIL_SHA256.len(), 64);
        assert_eq!(R624HP_51C5F0_TAIL_FNV64, 0x0DF0_729D_9B14_4CB0);
        assert_eq!(
            R624HP_51C5F0_PAUSE_HOOK,
            [0xE9, 0x0F, 0x6A, 0xD1, 0x0B, 0x90]
        );
        assert_eq!(R624HP_51C5F0_853B18, [0; 7]);
        assert_eq!(R624HP_51C5F0_853B5C, [559, 466, 468, 669, 674, 0, 470]);
        assert_eq!(R624HP_51C5F0_853B64, [512, 512, 512, 512, 512, 0, 512]);
        assert_eq!(R624HP_51C5F0_7C4BE4, [0; 7]);
        assert_eq!(R624HP_51C5F0_5CEA68, [0; 7]);
        assert_eq!(R624HP_51C5F0_7C4BF4, [0; 7]);
        assert_eq!(R624HP_51C5F0_7C4CA0, [0; 7]);
        assert_eq!(R624HP_51C5F0_853B3C, [0; 7]);
        assert_eq!(R624HP_51C5F0_853B60, [0; 7]);
        assert_eq!(R624HP_51C5F0_TRIGGER_THRESHOLD, 192);

        #[derive(Clone)]
        struct S {
            b18: i32,
            b5c: i32,
            b64: i32,
            be4: i32,
            c68: i32,
            bf4: i32,
            ca0: i32,
            b3c: i32,
            b60: i32,
        }
        fn model(
            s: &mut S,
            a1: i32,
            ret_4df590: i32,
            ret_51cce0: i32,
            log: &mut Vec<String>,
        ) -> i32 {
            if s.b18 != 0
                || s.b5c < 32
                || (s.b64 - R624HP_51C5F0_TRIGGER_THRESHOLD > s.b5c && s.be4 == 0)
            {
                return 0;
            }
            let mut a1 = a1;
            if a1 != 0 {
                log.push("4df590(1,1)".into());
                a1 = ret_4df590;
            }
            if s.c68 != 0 {
                log.push("4213c0".into());
                s.c68 = 0;
                a1 = 1;
            }
            if s.bf4 == 3 && s.ca0 == 1 && s.be4 == 0 && s.b3c == 0 && s.b60 == s.b5c {
                log.push("495970".into());
                s.b3c = 1;
                log.push("42e1a0".into());
                a1 = 1;
            }
            log.push(format!("51cce0({a1})"));
            if ret_51cce0 != 0 {
                log.push("51c4f0".into());
                return 1;
            }
            0
        }

        // Dump scalars: six captures fail the guard; pause (b64-192=320 <= 470) passes.
        let dumps = [559, 466, 468, 669, 674, 0, 470];
        for (i, &b5c) in dumps.iter().enumerate() {
            let mut s = S {
                b18: R624HP_51C5F0_853B18[i] as i32,
                b5c: b5c as i32,
                b64: R624HP_51C5F0_853B64[i] as i32,
                be4: R624HP_51C5F0_7C4BE4[i] as i32,
                c68: R624HP_51C5F0_5CEA68[i] as i32,
                bf4: R624HP_51C5F0_7C4BF4[i] as i32,
                ca0: R624HP_51C5F0_7C4CA0[i] as i32,
                b3c: R624HP_51C5F0_853B3C[i] as i32,
                b60: R624HP_51C5F0_853B60[i] as i32,
            };
            let mut log = Vec::new();
            assert_eq!(model(&mut s, 0, 0, 0, &mut log), 0);
            if i == 5 {
                assert!(
                    log.is_empty(),
                    "dialog capture (b5c=0 < 32) must be rejected"
                );
            } else {
                assert_eq!(log, vec!["51cce0(0)"], "capture {i}");
            }
        }

        let mk = || S {
            b18: 0,
            b5c: 100,
            b64: 292,
            be4: 0,
            c68: 1,
            bf4: 3,
            ca0: 1,
            b3c: 0,
            b60: 100,
        };
        let mut s = mk();
        let mut log = Vec::new();
        assert_eq!(model(&mut s, 5, 9, 7, &mut log), 1);
        assert_eq!(
            log,
            vec![
                "4df590(1,1)",
                "4213c0",
                "495970",
                "42e1a0",
                "51cce0(1)",
                "51c4f0"
            ]
        );
        assert_eq!(s.c68, 0);
        assert_eq!(s.b3c, 1);
        assert_eq!(s.b5c, 100);

        let mut s = mk();
        let mut log = Vec::new();
        assert_eq!(model(&mut s, 5, 9, 0, &mut log), 0);
        assert_eq!(log.last().map(String::as_str), Some("51cce0(1)"));

        // Boundary: b64-192 == b5c passes; be4!=0 also bypasses the second guard.
        let mut s = mk();
        s.b64 = 292;
        s.b5c = 100;
        s.c68 = 0;
        s.bf4 = 0;
        let mut log = Vec::new();
        assert_eq!(model(&mut s, 0, 0, 0, &mut log), 0);
        assert_eq!(log, vec!["51cce0(0)"]);
        let mut s = mk();
        s.b64 = 400;
        s.be4 = 1;
        s.c68 = 0;
        s.bf4 = 0;
        let mut log = Vec::new();
        assert_eq!(model(&mut s, 0, 0, 0, &mut log), 0);
        assert_eq!(log, vec!["51cce0(0)"]);
        let mut s = mk();
        s.b18 = 1;
        let mut log = Vec::new();
        assert_eq!(model(&mut s, 5, 9, 7, &mut log), 0);
        assert!(log.is_empty());
        let mut s = mk();
        s.b3c = 1;
        s.c68 = 0;
        let mut log = Vec::new();
        assert_eq!(model(&mut s, 0, 0, 0, &mut log), 0);
        assert_eq!(log, vec!["51cce0(0)"]);
        let mut s = mk();
        s.b60 = 99;
        s.c68 = 0;
        let mut log = Vec::new();
        assert_eq!(model(&mut s, 0, 0, 0, &mut log), 0);
        assert_eq!(log, vec!["51cce0(0)"]);
    }

    #[test]
    fn r624hp_54b680_link_table_update_paths() {
        assert_pin(2);
        assert_eq!(R624HP_EAS[2], 0x0054_B680);
        assert_eq!(R624HP_SIZES[2], 223);
        assert_eq!(R624HP_54B680_STRIDE, 100);
        assert_eq!(R624HP_54B680_ENTRIES, 32);
        assert_eq!(R624HP_54B680_ENABLED_DUMP, [1; 7]);
        assert_eq!(R624HP_54B680_TAG_NONZERO_COUNTS, [0; 7]);
        assert_eq!(R624HP_54B680_STATE1_COUNTS, [10, 9, 9, 8, 8, 2, 2]);
        assert_eq!(R624HP_54B680_WORD60, 4096);
        assert_eq!(R624HP_54B680_TABLE_SHA256_PAIRFINAL.len(), 64);
        assert_eq!(R624HP_54B680_STATE.iter().filter(|&&s| s == 1).count(), 10);
        assert_eq!(R624HP_54B680_ID[0], 1184);
        assert_eq!(R624HP_54B680_ID[31], 1055);
        assert_eq!(R624HP_54B680_ID[16], 1552);
        assert_eq!(R624HP_54B680_WORD62[0], 5328);
        assert_eq!(R624HP_54B680_WORD62[31], 2208);

        #[derive(Clone, Copy)]
        struct Slot {
            id: i32,
            state: u8,
            tag: u8,
            word60: u16,
            word62: u16,
        }
        fn real_table() -> [Slot; 32] {
            let mut t = [Slot {
                id: 0,
                state: 0,
                tag: 0,
                word60: 0,
                word62: 0,
            }; 32];
            for i in 0..32 {
                t[i] = Slot {
                    id: R624HP_54B680_ID[i],
                    state: R624HP_54B680_STATE[i],
                    tag: 0,
                    word60: R624HP_54B680_WORD60,
                    word62: R624HP_54B680_WORD62[i],
                };
            }
            t
        }
        fn model(
            enabled: u8,
            table: &mut [Slot; 32],
            lookup: i32,
            a2: u16,
            log: &mut Vec<String>,
        ) -> i32 {
            if enabled == 0 {
                return -10;
            }
            log.push("54b904".into());
            if lookup < 0 {
                log.push("54b91c".into());
                return -8;
            }
            let idx = lookup as usize;
            let v7 = table[idx].tag;
            if v7 != 0 {
                for i in 0..32 {
                    if table[i].tag == v7 && table[i].state == 1 && table[i].id >= 0 {
                        if table[i].word60 != a2 {
                            table[i].word60 = a2;
                            log.push(format!("567cfc({i})"));
                            log.push(format!("567da0({i},{})", table[i].word62));
                        }
                    }
                }
                log.push("54b91c".into());
                return 0;
            }
            if table[idx].word60 == a2 {
                log.push("54b91c".into());
                return 0;
            }
            table[idx].word60 = a2;
            log.push(format!("567cfc({idx})"));
            log.push(format!("567da0({idx},{})", table[idx].word62));
            log.push("54b91c".into());
            0
        }

        let mut t = real_table();
        let mut log = Vec::new();
        assert_eq!(model(1, &mut t, 0, 0x100, &mut log), 0);
        assert_eq!(t[0].word60, 0x100);
        assert_eq!(log, vec!["54b904", "567cfc(0)", "567da0(0,5328)", "54b91c"]);
        let mut log = Vec::new();
        assert_eq!(model(1, &mut t, 0, 0x100, &mut log), 0);
        assert_eq!(log, vec!["54b904", "54b91c"]);
        assert_eq!(t[0].word60, 0x100);

        let mut log = Vec::new();
        let mut t = real_table();
        assert_eq!(model(0, &mut t, 0, 1, &mut log), -10);
        assert!(log.is_empty());
        let mut log = Vec::new();
        assert_eq!(model(1, &mut t, -1, 1, &mut log), -8);
        assert_eq!(log, vec!["54b904", "54b91c"]);

        // Non-zero tag: only same-tag entries with state==1 and id>=0 are updated.
        let mut t = real_table();
        t[2] = Slot {
            tag: 7,
            state: 1,
            ..t[2]
        };
        t[5] = Slot {
            tag: 7,
            state: 1,
            ..t[5]
        };
        t[9] = Slot {
            tag: 7,
            state: 0,
            ..t[9]
        };
        t[12] = Slot {
            tag: 7,
            state: 1,
            id: -1,
            ..t[12]
        };
        t[30] = Slot {
            tag: 9,
            state: 1,
            ..t[30]
        };
        let mut log = Vec::new();
        assert_eq!(model(1, &mut t, 2, 0x200, &mut log), 0);
        assert_eq!(t[2].word60, 0x200);
        assert_eq!(t[5].word60, 0x200);
        assert_eq!(t[2].word62, 4096);
        assert_eq!(t[5].word62, 2840);
        assert_eq!(
            log,
            vec![
                "54b904",
                "567cfc(2)",
                "567da0(2,4096)",
                "567cfc(5)",
                "567da0(5,2840)",
                "54b91c"
            ]
        );
        assert_eq!(t[9].word60, 4096);
        assert_eq!(t[12].word60, 4096);
        assert_eq!(t[30].word60, 4096);
        let mut log = Vec::new();
        assert_eq!(model(1, &mut t, 2, 0x200, &mut log), 0);
        assert_eq!(log, vec!["54b904", "54b91c"]);
        assert_eq!(t[5].word60, 0x200);
    }

    #[test]
    fn r624hp_452a60_row_slots_and_final_flag() {
        assert_pin(3);
        assert_eq!(R624HP_EAS[3], 0x0045_2A60);
        assert_eq!(R624HP_SIZES[3], 224);
        assert_eq!(R624HP_452A60_V7_LEN, 43);
        assert_eq!(R624HP_452A60_V8_LEN, 27);
        assert_eq!(R624HP_452A60_V6_LEN, 84);
        assert_eq!(R624HP_452A60_SLOT_A5, 2);
        assert_eq!(R624HP_452A60_SLOT_A3, 7);
        assert_eq!(R624HP_452A60_SLOT_V8, 13);
        assert_eq!(R624HP_452A60_INVALID, -1);

        #[derive(Clone)]
        struct Stack {
            v7: [i32; 43],
            v8: [i32; 27],
            v6: [i32; 84],
        }
        fn model(
            rc1: i32,
            v7_2: i32,
            v7_7: i32,
            rc3: i32,
            a4: usize,
            log: &mut Vec<&'static str>,
        ) -> (bool, i32, i32, i32) {
            let mut st = Stack {
                v7: [0; 43],
                v8: [0; 27],
                v6: [0; 84],
            };
            let mut out3 = -1;
            let mut out5 = -1;
            if rc1 == 0 || v7_2 == -1 {
                return (false, out3, out5, -99);
            }
            st.v7[a4 + R624HP_452A60_SLOT_A5] = v7_2;
            st.v7[a4 + R624HP_452A60_SLOT_A3] = v7_7;
            out5 = st.v7[a4 + R624HP_452A60_SLOT_A5];
            out3 = st.v7[a4 + R624HP_452A60_SLOT_A3];
            // 451120 fills v8; 451150 is called with &v8[a4+13].
            st.v8[a4 + R624HP_452A60_SLOT_V8] = 0x77;
            log.push("451120");
            log.push("451150");
            let v6_0 = (st.v8[a4 + R624HP_452A60_SLOT_V8] as i32) * 2;
            st.v6[0] = v6_0;
            if rc3 == 0 {
                return (true, out3, out5, None.unwrap_or(v6_0));
            }
            (out5 == 0, out3, out5, v6_0)
        }

        let mut log = Vec::new();
        let (r, a3, a5, v6) = model(0, 42, 77, 0, 3, &mut log);
        assert!(!r);
        assert_eq!((a3, a5), (-1, -1));
        assert_eq!(v6, -99);
        assert!(log.is_empty());

        let mut log = Vec::new();
        let (r, a3, a5, _) = model(1, -1, 77, 0, 3, &mut log);
        assert!(!r);
        assert_eq!((a3, a5), (-1, -1));
        assert!(log.is_empty());

        let mut log = Vec::new();
        let (r, a3, a5, v6) = model(1, 42, 77, 0, 3, &mut log);
        assert!(r);
        assert_eq!((a3, a5), (77, 42));
        assert_eq!(log, vec!["451120", "451150"]);
        assert_eq!(v6, 0xEE);

        let mut log = Vec::new();
        let (r, a3, a5, _) = model(1, 42, 77, 1, 3, &mut log);
        assert!(!r);
        assert_eq!((a3, a5), (77, 42));
        let mut log = Vec::new();
        let (r, a3, a5, _) = model(1, 0, 77, 1, 13, &mut log);
        assert!(r);
        assert_eq!((a3, a5), (77, 0));
        // Last valid column: v8[13+13] = v8[26] is the final dword.
        assert_eq!(13 + R624HP_452A60_SLOT_V8, R624HP_452A60_V8_LEN - 1);
        assert_eq!(13 + R624HP_452A60_SLOT_A3, 20);
    }

    #[test]
    fn r624hp_492e50_reset_and_message_row_selection() {
        assert_pin(4);
        assert_eq!(R624HP_EAS[4], 0x0049_2E50);
        assert_eq!(R624HP_SIZES[4], 224);
        assert_eq!(R624HP_492E50_729430, [0; 7]);
        assert_eq!(R624HP_492E50_729290, [0, 0, 0, 0, 0, 52_549_440, 0]);
        assert_eq!(R624HP_492E50_7293A0_PAIRFINAL, [0; 20]);
        assert_eq!(R624HP_492E50_7293A0_FIRST_DIALOG, 6_867_056);
        assert_eq!(R624HP_492E50_729398, [5; 7]);
        assert_eq!(R624HP_492E50_825D6C, [0; 7]);
        assert_eq!(
            R624HP_492E50_661A88,
            [6_692_248, 6_692_248, 6_692_248, 6_692_248, 6_692_248, 0, 6_692_248]
        );
        assert_eq!(R624HP_492E50_7C3C10, [0; 7]);
        assert_eq!(
            R624HP_492E50_72939C,
            [6_867_056, 6_867_056, 6_867_056, 6_867_056, 6_867_056, 6_867_152, 6_867_056]
        );
        assert_eq!(R624HP_492E50_8ADA84, [1; 7]);
        assert_eq!(R624HP_492E50_MSG_68C870, 0x0068_C870);

        #[derive(Clone)]
        struct S {
            d729430: u32,
            d729290: u32,
            rows: [u32; 20],
            d729398: u32,
            d825d6c: u32,
            d72939c: u32,
            d8ada84: u32,
        }
        fn model(
            s: &mut S,
            flag_1f8: u8,
            type_2ac: u32,
            ret_4920f0: i32,
            ecx_after_4920f0: u32,
            log: &mut Vec<&'static str>,
        ) -> i32 {
            s.d729430 = 0;
            s.d729290 = 0;
            log.push("52fe80");
            for r in s.rows.iter_mut() {
                *r = 0;
            }
            s.d729398 = 5;
            if s.d825d6c != 0 && (flag_1f8 & 1) != 0 && (type_2ac == 3 || type_2ac == 4) {
                log.push("48f190:mspause,1,5,1");
            } else {
                log.push("48f190:pause,1,5,1");
                if s.d825d6c != 0 {
                    log.push("48f190:ad,0,5,1");
                }
            }
            s.d72939c = R624HP_492E50_MSG_68C870;
            log.push("4920f0");
            s.d8ada84 = ecx_after_4920f0;
            ret_4920f0
        }

        let dumps_825 = [0u32, 0, 0, 0, 0, 0, 0];
        let rets = [0i32, 1, 0, 1, 0, 0, 1];
        for i in 0..7 {
            let mut s = S {
                d729430: R624HP_492E50_729430[i],
                d729290: R624HP_492E50_729290[i],
                rows: if i == 5 {
                    let mut r = [0u32; 20];
                    r[0] = R624HP_492E50_7293A0_FIRST_DIALOG;
                    r
                } else {
                    [0u32; 20]
                },
                d729398: 5,
                d825d6c: dumps_825[i],
                d72939c: 0x1234,
                d8ada84: 0,
            };
            let mut log = Vec::new();
            assert_eq!(
                model(&mut s, 1, 3, rets[i], R624HP_492E50_8ADA84[i], &mut log),
                rets[i]
            );
            assert_eq!(s.d729430, 0);
            assert_eq!(s.d729290, 0);
            assert!(s.rows.iter().all(|&r| r == 0));
            assert_eq!(s.d729398, 5);
            assert_eq!(s.d72939c, 0x0068_C870);
            assert_eq!(s.d8ada84, 1);
            assert_eq!(log, vec!["52fe80", "48f190:pause,1,5,1", "4920f0"]);
        }

        let mk = || S {
            d729430: 7,
            d729290: 9,
            rows: [123; 20],
            d729398: 0,
            d825d6c: 1,
            d72939c: 0,
            d8ada84: 0,
        };
        for &(flag, typ, want) in &[
            (1u8, 3u32, true),
            (1u8, 4u32, true),
            (1u8, 5u32, false),
            (0u8, 3u32, false),
            (3u8, 4u32, true),
        ] {
            let mut s = mk();
            let mut log = Vec::new();
            model(&mut s, flag, typ, 0, 1, &mut log);
            if want {
                assert_eq!(log, vec!["52fe80", "48f190:mspause,1,5,1", "4920f0"]);
            } else {
                assert_eq!(
                    log,
                    vec!["52fe80", "48f190:pause,1,5,1", "48f190:ad,0,5,1", "4920f0"]
                );
            }
            assert!(s.rows.iter().all(|&r| r == 0));
            assert_eq!(s.d729290, 0);
        }
        let mut s = mk();
        s.d825d6c = 0;
        let mut log = Vec::new();
        model(&mut s, 1, 3, 0, 1, &mut log);
        assert_eq!(log, vec!["52fe80", "48f190:pause,1,5,1", "4920f0"]);
        let mut s = mk();
        let mut log = Vec::new();
        assert_eq!(model(&mut s, 1, 3, -5, 77, &mut log), -5);
        assert_eq!(s.d8ada84, 77);
    }

    #[test]
    fn r624hp_51b530_screen_metric_update_and_truncation() {
        assert_pin(5);
        assert_eq!(R624HP_EAS[5], 0x0051_B530);
        assert_eq!(R624HP_SIZES[5], 224);
        assert_eq!(R624HP_51B530_5C397C, [128; 7]);
        assert_eq!(R624HP_51B530_826518, [0; 7]);
        assert_eq!(R624HP_51B530_82650C, [1; 7]);
        assert_eq!(R624HP_51B530_7C3C48, [0; 7]);
        assert_eq!(R624HP_51B530_7C3C50_BYTE, 0);
        assert_eq!(R624HP_51B530_826568_BEFORE, [1; 7]);
        assert_eq!(R624HP_51B530_826568_AFTER, 2);
        assert_eq!(R624HP_51B530_INIT_826190, 3);
        assert_eq!(R624HP_51B530_INIT_826184, 9);

        #[derive(Clone)]
        struct S {
            d5c397c: i32,
            w826568: u16,
            d826518: u32,
            d826180: u32,
            d8261a8: u32,
            d8261ac: u32,
            w82650c: u16,
            d82617c: u32,
            d7c3c48: u32,
            w82616e: u16,
            w826170: u16,
            w826172: u16,
            d826188: u32,
            d82618c: u32,
            d826190: u32,
            d826184: u32,
        }
        fn model(s: &mut S, a1: i32) -> i32 {
            let v2 = s.d5c397c;
            s.w826568 = 2;
            if s.d826518 == 1 {
                s.d826180 = a1 as u32;
                s.d8261a8 = 0;
                s.d8261ac = 0;
                if s.w82650c == 0 {
                    s.d8261ac = 0x007C_3C50;
                }
            } else {
                s.d82617c = s.d7c3c48;
            }
            s.w82616e = (v2 / 16) as i16 as u16;
            let v3 = if s.d826518 == 1 { 5 } else { 10 };
            let q = v2 / v3;
            s.w826170 = q as i16 as u16;
            s.w826172 = q as i16 as u16;
            s.d826188 = 0;
            s.d82618c = 0;
            s.d826190 = 3;
            s.d826184 = 9;
            q
        }

        let mk = || S {
            d5c397c: 128,
            w826568: 1,
            d826518: 0,
            d826180: 0,
            d8261a8: 0,
            d8261ac: 0,
            w82650c: 1,
            d82617c: 0,
            d7c3c48: R624HP_51B530_7C3C48[0],
            w82616e: 0,
            w826170: 0,
            w826172: 0,
            d826188: 7,
            d82618c: 7,
            d826190: 0,
            d826184: 0,
        };
        let mut s = mk();
        assert_eq!(model(&mut s, 42), 12);
        assert_eq!(s.w826568, 2);
        assert_eq!(s.d826180, 0);
        assert_eq!(s.d8261a8, 0);
        assert_eq!(s.d8261ac, 0);
        assert_eq!(s.d82617c, 0);
        assert_eq!(s.w82616e, 8);
        assert_eq!(s.w826170, 12);
        assert_eq!(s.w826172, 12);
        assert_eq!(s.d826188, 0);
        assert_eq!(s.d82618c, 0);
        assert_eq!(s.d826190, 3);
        assert_eq!(s.d826184, 9);
        assert_eq!(s.d5c397c, 128);

        let mut s = mk();
        s.d826518 = 1;
        s.w82650c = 0;
        assert_eq!(model(&mut s, 42), 25);
        assert_eq!(s.d826180, 42);
        assert_eq!(s.d8261a8, 0);
        assert_eq!(s.d8261ac, 0x007C_3C50);
        assert_eq!(s.d82617c, 0);
        assert_eq!(s.w82616e, 8);
        assert_eq!(s.w826170, 25);
        assert_eq!(s.w826172, 25);

        let mut s = mk();
        s.d826518 = 1;
        s.w82650c = 1;
        s.d5c397c = -17;
        assert_eq!(model(&mut s, 7), -3);
        assert_eq!(s.w82616e, (-1i16) as u16);
        assert_eq!(s.w826170, (-3i16) as u16);
        assert_eq!(s.w826172, (-3i16) as u16);
        assert_eq!(s.d826180, 7);
        assert_eq!(s.d8261ac, 0);

        let mut s = mk();
        s.d826518 = 2;
        s.d7c3c48 = 0xDEAD_BEEF;
        s.d5c397c = 1000;
        assert_eq!(model(&mut s, 7), 100);
        assert_eq!(s.d82617c, 0xDEAD_BEEF);
        assert_eq!(s.d826180, 0);
        assert_eq!(s.w82616e, 62);
        assert_eq!(s.w826170, 100);
    }

    #[test]
    fn r624hp_4102f0_mirror_distance_threshold() {
        assert_pin(6);
        assert_eq!(R624HP_EAS[6], 0x0041_02F0);
        assert_eq!(R624HP_SIZES[6], 226);
        assert_eq!(R624HP_4102F0_853B5C, [559, 466, 468, 669, 674, 0, 470]);
        assert_eq!(
            R624HP_4102F0_PTR_5B4,
            [
                0x005C_B588,
                0x005C_B588,
                0x005C_B588,
                0x005C_B588,
                0x005C_B588,
                0,
                0x005C_B588
            ]
        );
        assert_eq!(R624HP_4102F0_RACER_1F8, [5, 5, 5, 5, 5, 0, 5]);
        assert_eq!(
            R624HP_4102F0_RACER_F8,
            [0x429, 0x429, 0x429, 0x429, 0x429, 0, 0x429]
        );
        assert_eq!(R624HP_4102F0_V9_FIRST, [0; 7]);
        assert_eq!(R624HP_4102F0_V9_COUNT, [0; 7]);
        assert_eq!(
            R624HP_4102F0_V9_WORD4,
            [6_692_248, 6_692_248, 6_692_248, 6_692_248, 6_692_248, 0, 6_692_248]
        );
        assert_eq!(R624HP_4102F0_V9_WORD14, [640, 640, 640, 640, 640, 0, 640]);
        assert_eq!(R624HP_4102F0_DIST_LIMIT, 13);
        assert_eq!(R624HP_4102F0_ADD_853B5C, 320);

        fn model(
            ptr_5b4: Option<usize>,
            first: &mut u32,
            word2: &mut u32,
            racer_flags_1f8: u8,
            racer_f8: u32,
            entries: &[u32],
            d853b5c: u32,
            dist: impl Fn(u32, u32) -> i32,
            calls: &mut Vec<(u32, u32)>,
        ) {
            if ptr_5b4.is_none() || *first == 0 || (racer_flags_1f8 & 0x20) != 0 {
                return;
            }
            for &e in entries {
                let d = dist(racer_f8, e);
                calls.push((racer_f8, e));
                let d2 = dist(racer_f8, e);
                calls.push((racer_f8, e));
                let v6 = if d > 0 { d2 } else { d2.wrapping_neg() };
                if v6 < R624HP_4102F0_DIST_LIMIT {
                    *first = 2;
                    *word2 = d853b5c.wrapping_add(R624HP_4102F0_ADD_853B5C);
                    return;
                }
            }
        }

        let mut first = 1u32;
        let mut word2 = 0u32;
        let mut calls = Vec::new();
        let entries = [20u32, 12u32];
        model(
            Some(0x5CB588),
            &mut first,
            &mut word2,
            5,
            0x429,
            &entries,
            559,
            |_, e| e as i32,
            &mut calls,
        );
        assert_eq!(first, 2);
        assert_eq!(word2, 559 + 320);
        assert_eq!(
            calls,
            vec![(0x429, 20), (0x429, 20), (0x429, 12), (0x429, 12)]
        );

        for &boundary in &[13i32] {
            let mut first = 1u32;
            let mut word2 = 0u32;
            let mut calls = Vec::new();
            model(
                Some(0x5CB588),
                &mut first,
                &mut word2,
                5,
                0x429,
                &[boundary as u32, boundary as u32],
                559,
                |_, e| e as i32,
                &mut calls,
            );
            assert_eq!(first, 1);
            assert_eq!(word2, 0);
            assert_eq!(calls.len(), 4);
        }

        let mut first = 1u32;
        let mut word2 = 0u32;
        let mut calls = Vec::new();
        model(
            Some(0x5CB588),
            &mut first,
            &mut word2,
            5,
            0x429,
            &[-12i32 as u32],
            559,
            |_, e| (e as i32).wrapping_neg(),
            &mut calls,
        );
        assert_eq!(first, 2);
        assert_eq!(word2, 879);
        assert_eq!(calls.len(), 2);

        let mut first = 0u32;
        let mut word2 = 0u32;
        let mut calls = Vec::new();
        model(
            Some(0x5CB588),
            &mut first,
            &mut word2,
            5,
            0x429,
            &[1],
            559,
            |_, _| 0,
            &mut calls,
        );
        assert_eq!(first, 0);
        assert!(calls.is_empty());

        let mut first = 1u32;
        let mut word2 = 0u32;
        let mut calls = Vec::new();
        model(
            Some(0x5CB588),
            &mut first,
            &mut word2,
            0x25,
            0x429,
            &[1],
            559,
            |_, _| 0,
            &mut calls,
        );
        assert_eq!(first, 1);
        assert!(calls.is_empty());
        let mut calls = Vec::new();
        model(
            None,
            &mut first,
            &mut word2,
            5,
            0x429,
            &[1],
            559,
            |_, _| 0,
            &mut calls,
        );
        assert!(calls.is_empty());

        let mut first = 1u32;
        let mut word2 = 0u32;
        let mut calls = Vec::new();
        model(
            Some(0x5CB588),
            &mut first,
            &mut word2,
            5,
            0x429,
            &[0],
            559,
            |_, _| 0,
            &mut calls,
        );
        assert_eq!(first, 2);
        assert_eq!(word2, 879);
        assert_eq!(calls, vec![(0x429, 0), (0x429, 0)]);
    }

    #[test]
    fn r624hp_5580a0_ipx_socket_bind_lifecycle() {
        assert_pin(7);
        assert_eq!(R624HP_EAS[7], 0x0055_80A0);
        assert_eq!(R624HP_SIZES[7], 226);
        assert_eq!(R624HP_5580A0_AF, 6);
        assert_eq!(R624HP_5580A0_TYPE, 2);
        assert_eq!(R624HP_5580A0_PROTO, 1000);
        assert_eq!(R624HP_5580A0_PORT, 0x0452);
        assert_eq!(R624HP_5580A0_SOCKADDR_LEN, 14);
        assert_eq!(R624HP_5580A0_SOL_SOCKET, 0xFFFF);
        assert_eq!(R624HP_5580A0_SO_OPT1, 0x20);
        assert_eq!(R624HP_5580A0_SO_OPT2, 0x400F);
        assert_eq!(R624HP_5580A0_PORT.to_be(), 0x5204);

        fn model(
            socket_ret: i32,
            bind_ret: i32,
            getname_ret: i32,
            getname_len_out: u32,
            log: &mut Vec<String>,
        ) -> i32 {
            let fd = socket_ret;
            log.push(format!(
                "socket({},{},{})->{}",
                R624HP_5580A0_AF, R624HP_5580A0_TYPE, R624HP_5580A0_PROTO, fd
            ));
            if fd == -1 {
                return -1;
            }
            log.push(format!(
                "setsockopt({fd},{}, {},1,4)",
                R624HP_5580A0_SOL_SOCKET, R624HP_5580A0_SO_OPT1
            ));
            log.push(format!(
                "setsockopt({fd},{}, {},1,4)",
                R624HP_5580A0_SOL_SOCKET, R624HP_5580A0_SO_OPT2
            ));
            log.push(format!(
                "setsockopt({fd},{}, {},1,4)",
                R624HP_5580A0_PROTO, R624HP_5580A0_SO_OPT2
            ));
            let mut buf = [0xAAu8; 14];
            log.push("547c8c(14)".into());
            buf[..2].copy_from_slice(&6u16.to_le_bytes());
            buf[12..14].copy_from_slice(&R624HP_5580A0_PORT.to_be_bytes());
            log.push(format!("bind({fd},buf,14)->{bind_ret}"));
            if bind_ret == 0 {
                let len = 14u32;
                let _ = len;
                log.push(format!(
                    "getsockname({fd},buf)->{getname_ret},len={getname_len_out}"
                ));
                if getname_ret == 0 && getname_len_out == 14 {
                    return fd;
                }
            }
            log.push(format!("closesocket({fd})"));
            -1
        }

        let mut log = Vec::new();
        assert_eq!(model(-1, 0, 0, 14, &mut log), -1);
        assert_eq!(log, vec!["socket(6,2,1000)->-1"]);

        let mut log = Vec::new();
        assert_eq!(model(55, 1, 0, 14, &mut log), -1);
        assert_eq!(log.len(), 7);
        assert_eq!(log[0], "socket(6,2,1000)->55");
        assert_eq!(log[1], "setsockopt(55,65535, 32,1,4)");
        assert_eq!(log[2], "setsockopt(55,65535, 16399,1,4)");
        assert_eq!(log[3], "setsockopt(55,1000, 16399,1,4)");
        assert_eq!(log[4], "547c8c(14)");
        assert_eq!(log[5], "bind(55,buf,14)->1");
        assert_eq!(log[6], "closesocket(55)");

        let mut log = Vec::new();
        assert_eq!(model(55, 0, 1, 14, &mut log), -1);
        assert_eq!(log.last().unwrap(), "closesocket(55)");
        assert_eq!(log[6], "getsockname(55,buf)->1,len=14");

        let mut log = Vec::new();
        assert_eq!(model(55, 0, 0, 16, &mut log), -1);
        assert_eq!(log.last().unwrap(), "closesocket(55)");

        let mut log = Vec::new();
        assert_eq!(model(77, 0, 0, 14, &mut log), 77);
        assert_eq!(log.len(), 7);
        assert_eq!(log[5], "bind(77,buf,14)->0");
        assert_eq!(log[6], "getsockname(77,buf)->0,len=14");
        assert!(!log.iter().any(|s| s.starts_with("closesocket")));
    }

    #[test]
    fn r624hp_46d3b0_display_object_shutdown_order() {
        assert_pin(8);
        assert_eq!(R624HP_EAS[8], 0x0046_D3B0);
        assert_eq!(R624HP_SIZES[8], 227);
        assert_eq!(
            R624HP_46D3B0_68943C,
            [
                232_167_532,
                403_561_612,
                403_631_356,
                403_580_428,
                403_471_340,
                403_679_540,
                401_654_668
            ]
        );
        assert_eq!(
            R624HP_46D3B0_689440,
            [
                232_302_268,
                404_441_140,
                404_339_420,
                404_394_324,
                404_287_092,
                404_398_324,
                402_346_964
            ]
        );
        assert_eq!(
            R624HP_46D3B0_689524,
            [2996, 2840, 2840, 2840, 2840, 2784, 2792]
        );
        assert_eq!(R624HP_46D3B0_689444, [0; 7]);
        assert_eq!(
            R624HP_46D3B0_689448_0,
            [
                230_258_276,
                404_369_180,
                404_302_252,
                404_348_044,
                404_249_924,
                117_365_732,
                402_347_284
            ]
        );
        assert_eq!(R624HP_46D3B0_689DAC, [1; 7]);
        assert_eq!(R624HP_46D3B0_SLOTS, 16);

        #[derive(Clone)]
        struct Obj {
            name: &'static str,
            slot20: i32,
            slot08: i32,
        }
        #[derive(Clone)]
        struct G {
            p43c: Option<usize>,
            p440: Option<usize>,
            h524: u32,
            p444: Option<usize>,
            arr: [Option<usize>; 16],
            dac: u32,
        }
        fn call(log: &mut Vec<String>, objs: &[Obj], idx: usize, slot: i32) {
            let name = objs[idx].name;
            log.push(format!("{name}:+{slot:x}"));
        }
        fn model(g: &mut G, objs: &[Obj], log: &mut Vec<String>) -> Option<i32> {
            let mut last: Option<i32> = None;
            if g.p43c.is_some() {
                if let Some(o) = g.p440 {
                    if g.h524 != 0 {
                        log.push(format!("close:{}", g.h524));
                    }
                    call(log, objs, o, 0x20);
                    last = Some(objs[o].slot20);
                    call(log, objs, o, 0x08);
                    last = Some(objs[o].slot08);
                    g.p440 = None;
                }
                if let Some(o) = g.p444 {
                    call(log, objs, o, 0x20);
                    last = Some(objs[o].slot20);
                    call(log, objs, o, 0x08);
                    last = Some(objs[o].slot08);
                    g.p444 = None;
                }
                for i in 0..16 {
                    if let Some(o) = g.arr[i] {
                        call(log, objs, o, 0x20);
                        last = Some(objs[o].slot20);
                        call(log, objs, o, 0x08);
                        last = Some(objs[o].slot08);
                        g.arr[i] = None;
                    }
                }
                let o = g.p43c.unwrap();
                call(log, objs, o, 0x08);
                last = Some(objs[o].slot08);
                g.p43c = None;
            }
            g.dac = 0;
            last
        }

        let objs = vec![
            Obj {
                name: "root",
                slot20: 20,
                slot08: 8,
            },
            Obj {
                name: "fswap",
                slot20: 120,
                slot08: 108,
            },
            Obj {
                name: "slot0",
                slot20: 220,
                slot08: 208,
            },
            Obj {
                name: "single",
                slot20: 320,
                slot08: 308,
            },
        ];
        let mut g = G {
            p43c: Some(0),
            p440: Some(1),
            h524: 2996,
            p444: None,
            arr: [None; 16],
            dac: 1,
        };
        g.arr[0] = Some(2);
        let mut log = Vec::new();
        assert_eq!(model(&mut g, &objs, &mut log), Some(8));
        assert_eq!(
            log,
            vec![
                "close:2996",
                "fswap:+20",
                "fswap:+8",
                "slot0:+20",
                "slot0:+8",
                "root:+8"
            ]
        );
        assert_eq!(g.dac, 0);
        assert!(g.p43c.is_none() && g.p440.is_none() && g.p444.is_none());
        assert!(g.arr.iter().all(Option::is_none));

        let mut log = Vec::new();
        assert_eq!(model(&mut g, &objs, &mut log), None);
        assert!(log.is_empty());
        assert_eq!(g.dac, 0);

        let mut g = G {
            p43c: Some(0),
            p440: Some(1),
            h524: 0,
            p444: Some(3),
            arr: [None; 16],
            dac: 1,
        };
        g.arr[2] = Some(2);
        g.arr[15] = Some(3);
        let mut log = Vec::new();
        assert_eq!(model(&mut g, &objs, &mut log), Some(8));
        assert_eq!(
            log,
            vec![
                "fswap:+20",
                "fswap:+8",
                "single:+20",
                "single:+8",
                "slot0:+20",
                "slot0:+8",
                "single:+20",
                "single:+8",
                "root:+8"
            ]
        );
        assert!(g.arr.iter().all(Option::is_none));
        assert_eq!(g.p444, None);

        let mut g = G {
            p43c: None,
            p440: Some(1),
            h524: 2996,
            p444: Some(3),
            arr: [None; 16],
            dac: 1,
        };
        g.arr[0] = Some(2);
        let mut log = Vec::new();
        assert_eq!(model(&mut g, &objs, &mut log), None);
        assert!(log.is_empty());
        assert_eq!(g.dac, 0);
        assert_eq!(g.p440, Some(1));
        assert_eq!(g.h524, 2996);
        assert_eq!(g.arr[0], Some(2));

        let mut g = G {
            p43c: Some(0),
            p440: None,
            h524: 2996,
            p444: None,
            arr: [None; 16],
            dac: 1,
        };
        let mut log = Vec::new();
        assert_eq!(model(&mut g, &objs, &mut log), Some(8));
        assert_eq!(log, vec!["root:+8"]);
    }

    #[test]
    fn r624hp_54c260_fixed_atan2_lookup_and_quadrants() {
        assert_pin(9);
        assert_eq!(R624HP_EAS[9], 0x0054_C260);
        assert_eq!(R624HP_SIZES[9], 227);
        assert_eq!(R624HP_ATAN_T1_SHA256.len(), 64);
        assert_eq!(R624HP_ATAN_T2_SHA256.len(), 64);
        assert_eq!(R624HP_ATAN_T1[0], R624HP_ATAN_T1_0);
        assert_eq!(R624HP_ATAN_T1[255], R624HP_ATAN_T1_255);
        assert_eq!(R624HP_ATAN_T2[0], R624HP_ATAN_T2_0);
        assert_eq!(R624HP_ATAN_T2[255], R624HP_ATAN_T2_255);
        assert_eq!(R624HP_ATAN_T1[65], R624HP_ATAN_T1_65);
        assert_eq!(R624HP_ATAN_T1[69], R624HP_ATAN_T1_69);
        assert_eq!(R624HP_ATAN_T1[85], R624HP_ATAN_T1_85);
        assert_eq!(R624HP_ATAN_T1[128], R624HP_ATAN_T1_128);
        assert_eq!(R624HP_ATAN_T1[170], R624HP_ATAN_T1_170);
        assert_eq!(R624HP_ATAN_T1[199], R624HP_ATAN_T1_199);
        assert_eq!(R624HP_ATAN_T2[65], R624HP_ATAN_T2_65);
        assert_eq!(R624HP_ATAN_T2[69], R624HP_ATAN_T2_69);
        assert_eq!(R624HP_ATAN_T2[85], R624HP_ATAN_T2_85);
        assert_eq!(R624HP_ATAN_T2[128], R624HP_ATAN_T2_128);
        assert_eq!(R624HP_ATAN_T2[170], R624HP_ATAN_T2_170);
        assert_eq!(R624HP_ATAN_T2[199], R624HP_ATAN_T2_199);
        assert_eq!(R624HP_ATAN_T2[128], R624HP_ATAN_T1[129]);
        assert!(R624HP_ATAN_T1.windows(2).all(|w| w[0] <= w[1]));
        assert!(R624HP_ATAN_T2.windows(2).all(|w| w[0] <= w[1]));

        fn atan2_q16(a1: i32, a2: i32) -> u32 {
            let mut flags: u32 = 0;
            let mut a1 = a1;
            let mut a2 = a2;
            if a2 < 0 {
                flags = 2;
                a2 = a2.wrapping_neg();
            }
            if a1 < 0 {
                a1 = a1.wrapping_neg();
                flags |= 4;
            }
            let apply = |flags: u32, r: u32| -> u32 {
                match flags & 7 {
                    1 => r.wrapping_neg().wrapping_add(0x4000),
                    2 => 0x8000u32.wrapping_sub(r),
                    3 => r.wrapping_add(0x4000),
                    4 => r.wrapping_neg(),
                    5 => r.wrapping_sub(0x4000),
                    6 => r.wrapping_sub(0x8000),
                    7 => r.wrapping_neg().wrapping_sub(0x4000),
                    _ => r,
                }
            };
            if a1 == a2 {
                return apply(flags, 0x2000);
            }
            if a2 < a1 {
                flags |= 1;
                std::mem::swap(&mut a1, &mut a2);
            }
            let ratio = ((a1 as u32 as u64) << 32) / (a2 as u32 as u64);
            let ratio = ratio as u32;
            let idx = (ratio >> 24) as usize;
            let frac = ((ratio >> 8) & 0xFFFF) as u64;
            let lo = R624HP_ATAN_T1[idx] as u64;
            let hi = R624HP_ATAN_T2[idx] as u64;
            let v = (lo + (((hi - lo) * frac) >> 16)) as u32;
            apply(flags, v)
        }

        assert_eq!(atan2_q16(0, 0), 0x2000);
        assert_eq!(atan2_q16(1, 1), 0x2000);
        assert_eq!(atan2_q16(1, 0), 0x4000);
        assert_eq!(atan2_q16(0, 1), 0);
        assert_eq!(atan2_q16(-1, 0), 0xFFFF_C000);
        assert_eq!(atan2_q16(0, -1), 0x8000);
        assert_eq!(atan2_q16(-1, -1), 0xFFFF_A000);
        assert_eq!(atan2_q16(1, -1), 0x6000);
        assert_eq!(atan2_q16(-1, 1), 0xFFFF_E000);
        assert_eq!(atan2_q16(1, 2), 0x12E4);
        assert_eq!(atan2_q16(2, 1), 0x4000 - 0x12E4);
        assert_eq!(atan2_q16(1, 3), 0x0D1B);
        assert_eq!(atan2_q16(2, 3), 0x17F4);
        assert_eq!(atan2_q16(1, 1000), 0x000A);
        assert_eq!(atan2_q16(123, 456), 0x0ABB);
        assert_eq!(atan2_q16(7, 9), 0x1AEE);
        assert_eq!(atan2_q16(-123, 456), 0x0ABBu32.wrapping_neg());
        assert_eq!(atan2_q16(123, -456), 0x8000u32.wrapping_sub(0x0ABB));
        assert_eq!(atan2_q16(-123, -456), 0x0ABBu32.wrapping_sub(0x8000));

        // Sample-array sanity: full tables are 256 entries and shifted by one.
        let mut shifted = 0usize;
        for i in 0..255 {
            if R624HP_ATAN_T2[i] == R624HP_ATAN_T1[i + 1] {
                shifted += 1;
            }
        }
        assert_eq!(shifted, 255);
    }

    #[test]
    fn r624hp_576020_serial_dcb_field_rules() {
        assert_pin(10);
        assert_eq!(R624HP_EAS[10], 0x0057_6020);
        assert_eq!(R624HP_SIZES[10], 227);
        assert_eq!(R624HP_576020_5C79B0_DUMP, [0; 7]);
        assert_eq!(
            R624HP_576020_BAUD,
            [
                300, 600, 1200, 1800, 2000, 2400, 3600, 4800, 7200, 9600, 14400, 19200, 28800,
                57600, 115200, 230400, 1
            ]
        );
        assert_eq!(R624HP_576020_A11EB0_DUMP, [0; 16]);
        assert_eq!(R624HP_576020_FLAGS_MASK, 0xFFFF_B0FD);
        assert_eq!(R624HP_576020_BYTE_SIZE_ADD, 5);
        assert_eq!(R624HP_576020_BAUD_LIMIT, 16);

        #[derive(Clone, Copy, PartialEq, Debug)]
        struct Dcb {
            flags: u32,
            baud: u32,
            byte_size: u8,
            parity: u8,
            stop_bits: u8,
        }
        fn model(
            cs: &mut u32,
            dcb: &mut Dcb,
            valid: bool,
            get_ok: bool,
            a2: i32,
            a3: i32,
            a4: u32,
            a5: u8,
            log: &mut Vec<&'static str>,
        ) {
            log.push("setlasterror(0)");
            if *cs == 0 {
                log.push("555490");
                *cs = 0x1111;
            }
            log.push("entercs");
            if valid {
                log.push("getcommstate");
                if get_ok {
                    dcb.flags |= 1;
                    dcb.flags &= R624HP_576020_FLAGS_MASK;
                    let baud = if a2 <= R624HP_576020_BAUD_LIMIT {
                        R624HP_576020_BAUD[a2 as usize]
                    } else {
                        a2 as u32
                    };
                    dcb.baud = baud;
                    dcb.byte_size = a5.wrapping_add(R624HP_576020_BYTE_SIZE_ADD);
                    dcb.stop_bits = if a3 == 1 { 2 } else { 0 };
                    dcb.parity = match a4 {
                        1 => 1,
                        3 => 2,
                        _ => 0,
                    };
                    log.push("setcommstate");
                }
            }
            log.push("leavecs");
        }

        let base = Dcb {
            flags: 0,
            baud: 0,
            byte_size: 0,
            parity: 0,
            stop_bits: 0,
        };
        let mut cs = 0;
        let mut dcb = base;
        let mut log = Vec::new();
        model(&mut cs, &mut dcb, false, false, 3, 1, 1, 3, &mut log);
        assert_eq!(cs, 0x1111);
        assert_eq!(dcb, base);
        assert_eq!(log, vec!["setlasterror(0)", "555490", "entercs", "leavecs"]);

        let mut log = Vec::new();
        model(&mut cs, &mut dcb, true, false, 3, 1, 1, 3, &mut log);
        assert_eq!(dcb, base);
        assert_eq!(
            log,
            vec!["setlasterror(0)", "entercs", "getcommstate", "leavecs"]
        );

        let mut dcb = Dcb {
            flags: 0x4002,
            baud: 0,
            byte_size: 0,
            parity: 0,
            stop_bits: 0,
        };
        let mut log = Vec::new();
        model(&mut cs, &mut dcb, true, true, 3, 1, 1, 3, &mut log);
        assert_eq!(
            dcb,
            Dcb {
                flags: 1,
                baud: 1800,
                byte_size: 8,
                parity: 1,
                stop_bits: 2
            }
        );
        assert_eq!(
            log,
            vec![
                "setlasterror(0)",
                "entercs",
                "getcommstate",
                "setcommstate",
                "leavecs"
            ]
        );

        let cases = [
            (0i32, 0i32, 0u32, 0u8, 300u32, 0u8, 0u8, 5u8),
            (16, 0, 0, 0, 1, 0, 0, 5),
            (15, 0, 0, 0, 230400, 0, 0, 5),
            (17, 1, 3, 2, 17, 2, 2, 7),
        ];
        for &(a2, a3, a4, a5, baud, stop, par, byte) in cases.iter() {
            let mut dcb = Dcb {
                flags: 0,
                baud: 0,
                byte_size: 0,
                parity: 0,
                stop_bits: 0,
            };
            let mut log = Vec::new();
            model(&mut cs, &mut dcb, true, true, a2, a3, a4, a5, &mut log);
            assert_eq!(dcb.baud, baud);
            assert_eq!(dcb.stop_bits, stop);
            assert_eq!(dcb.parity, par);
            assert_eq!(dcb.byte_size, byte);
            assert_eq!(dcb.flags, 1);
        }
        for &(a4, want) in &[(0u32, 0u8), (1, 1), (2, 0), (3, 2), (4, 0)] {
            let mut dcb = base;
            let mut log = Vec::new();
            model(&mut cs, &mut dcb, true, true, 0, 0, a4, 0, &mut log);
            assert_eq!(dcb.parity, want, "a4={a4}");
        }
        let mut dcb = Dcb {
            flags: 0xFFFF_FFFF,
            baud: 0,
            byte_size: 0,
            parity: 0,
            stop_bits: 0,
        };
        let mut log = Vec::new();
        model(&mut cs, &mut dcb, true, true, 0, 0, 0, 0, &mut log);
        assert_eq!(dcb.flags, 0xFFFF_B0FD);
        let mut dcb = base;
        let mut log = Vec::new();
        model(&mut cs, &mut dcb, true, true, 0, 0, 0, 251, &mut log);
        assert_eq!(dcb.byte_size, 0);
    }

    #[test]
    fn r624hp_489b80_index_fill_and_optional_sort_chain() {
        assert_pin(11);
        assert_eq!(R624HP_EAS[11], 0x0048_9B80);
        assert_eq!(R624HP_SIZES[11], 228);
        assert_eq!(R624HP_489B80_728B0C, [0; 7]);
        assert_eq!(R624HP_489B80_OFF_8C, 0x8C);
        assert_eq!(R624HP_489B80_OFF_E0, 0xE0);
        assert_eq!(R624HP_489B80_SKIP_SORT, -2);
        assert_eq!(R624HP_489B80_CMP, 0x0048_9980);

        fn model(
            field_8c: i32,
            n: i32,
            init: &[u32],
            log: &mut Vec<String>,
        ) -> (Vec<u32>, i32, bool) {
            let mut arr = init.to_vec();
            let mut global_set = false;
            log.push("489520".into());
            log.push("488450".into());
            log.push("488490".into());
            let mut i: i32 = 0;
            loop {
                log.push("487c50".into());
                if !(n > i) {
                    break;
                }
                arr[i as usize] = i as u32;
                i += 1;
            }
            if field_8c != R624HP_489B80_SKIP_SORT {
                global_set = true;
                log.push("728b0c=a1".into());
                log.push(format!("qsort(count={},width=4,cmp=0x489980)", i));
                log.push("488390".into());
                log.push("4883e0".into());
                log.push("489550".into());
                log.push("489580".into());
            }
            1;
            (arr, 1, global_set)
        }

        let mut log = Vec::new();
        let (arr, rc, g) = model(-2, 3, &[9, 9, 9, 9], &mut log);
        assert_eq!(rc, 1);
        assert_eq!(arr, vec![0, 1, 2, 9]);
        assert!(!g);
        assert_eq!(log.iter().filter(|s| s.as_str() == "487c50").count(), 4);
        assert!(!log.iter().any(|s| s.starts_with("qsort")));
        assert_eq!(
            log,
            vec!["489520", "488450", "488490", "487c50", "487c50", "487c50", "487c50"]
        );

        let mut log = Vec::new();
        let (arr, rc, g) = model(0, 4, &[7, 7, 7, 7], &mut log);
        assert_eq!(rc, 1);
        assert_eq!(arr, vec![0, 1, 2, 3]);
        assert!(g);
        assert_eq!(log.len(), 14);
        assert_eq!(log[4], "487c50");
        assert_eq!(log[8], "728b0c=a1");
        assert_eq!(log[9], "qsort(count=4,width=4,cmp=0x489980)");
        assert_eq!(
            &log[10..],
            &[
                "488390".to_string(),
                "4883e0".to_string(),
                "489550".to_string(),
                "489580".to_string()
            ]
        );

        let mut log = Vec::new();
        let (arr, _, g) = model(0, 0, &[5, 5], &mut log);
        assert_eq!(arr, vec![5, 5]);
        assert!(g);
        assert_eq!(log.iter().filter(|s| s.as_str() == "487c50").count(), 1);
        assert_eq!(log[5], "qsort(count=0,width=4,cmp=0x489980)");

        let mut log = Vec::new();
        let (arr, _, _) = model(0, 2, &[5, 5, 5, 5], &mut log);
        assert_eq!(arr, vec![0, 1, 5, 5]);
    }

    #[test]
    fn r624hp_52f310_text_layout_row_heights() {
        assert_pin(12);
        assert_eq!(R624HP_EAS[12], 0x0052_F310);
        assert_eq!(R624HP_SIZES[12], 228);
        assert_eq!(R624HP_52F310_ADD_WIDTH, 11);
        assert_eq!(R624HP_52F310_ROW_MIN, 20);
        assert_eq!(R624HP_52F310_HEIGHT_START, 40);
        assert_eq!(R624HP_52F310_METRIC_ADD, 20);

        #[derive(Clone)]
        struct S {
            w0c: u16,
            w0e: u16,
            w62: u16,
            d1c: u32,
            d60: i32,
            w28: u16,
            w26: u16,
            w2a: u16,
            w2c: u16,
            w64: u16,
        }
        fn model(
            s: &mut S,
            a2: i32,
            list: &[u16],
            mut metric: impl FnMut(i16) -> i32,
            log: &mut Vec<String>,
        ) -> i32 {
            s.w28 = s.w0c.wrapping_add(R624HP_52F310_ADD_WIDTH);
            s.w26 = s.w0e;
            s.w2a = s.w62;
            s.w2c = R624HP_52F310_ROW_MIN;
            log.push(format!("47f320(0x{:x},a2={a2})", s.d1c));
            s.w64 = R624HP_52F310_HEIGHT_START;
            let mut i = 0usize;
            while list[i] != 0 {
                let code = list[i] as i16;
                let v4 = metric(code);
                let v11 = v4.wrapping_add(R624HP_52F310_METRIC_ADD);
                if (v11 as i16) > (s.w64 as i16) {
                    s.w64 = v11 as u16;
                    log.push(format!("max={v11}"));
                }
                i += 1;
            }
            if i > 0 {
                s.w64 = ((s.d60 >> 16) / (i as i32)) as u16;
            }
            0
        }

        let base = S {
            w0c: 100,
            w0e: 101,
            w62: 102,
            d1c: 0x1234,
            d60: 5 << 16,
            w28: 0,
            w26: 0,
            w2a: 0,
            w2c: 0,
            w64: 0,
        };
        let mut s = base.clone();
        let mut log = Vec::new();
        assert_eq!(
            model(&mut s, 7, &[10, 20, 0], |code| code as i32 * 10, &mut log),
            0
        );
        assert_eq!(s.w28, 111);
        assert_eq!(s.w26, 101);
        assert_eq!(s.w2a, 102);
        assert_eq!(s.w2c, 20);
        assert_eq!(s.w64, 2);
        assert_eq!(log, vec!["47f320(0x1234,a2=7)", "max=120", "max=220"]);

        let mut s = base.clone();
        let mut log = Vec::new();
        model(&mut s, 7, &[0], |_| 0, &mut log);
        assert_eq!(s.w64, 40);
        assert_eq!(log, vec!["47f320(0x1234,a2=7)"]);

        let mut s = base.clone();
        let mut log = Vec::new();
        model(&mut s, 7, &[10, 0], |_| 40000, &mut log);
        assert_eq!(s.w64, 5);
        assert_eq!(log.len(), 1);
        assert_eq!(s.w28, 111);

        let mut s = base.clone();
        s.w0c = 0xFFF8;
        s.d60 = -3 << 16;
        let mut log = Vec::new();
        model(&mut s, 0, &[1, 1, 0], |_| 0, &mut log);
        assert_eq!(s.w28, 3);
        assert_eq!(s.w64, 0xFFFF);

        let mut seen = Vec::new();
        let mut s = base;
        let mut log = Vec::new();
        model(
            &mut s,
            0,
            &[0x8000, 0],
            |c| {
                seen.push(c);
                c as i32
            },
            &mut log,
        );
        assert_eq!(seen, vec![-32768]);
        assert_eq!(s.w64, 5);
    }

    #[test]
    fn r624hp_557f00_packet_scan_and_callback() {
        assert_pin(13);
        assert_eq!(R624HP_EAS[13], 0x0055_7F00);
        assert_eq!(R624HP_SIZES[13], 228);
        assert_eq!(R624HP_557F00_OFF_5C5814, [0x0057_01E0; 7]);
        assert_eq!(R624HP_557F00_PORT, 0x0452);
        assert_eq!(R624HP_557F00_PORT.to_be(), 0x5204);
        assert_eq!(R624HP_557F00_VERSION, 2);
        assert_eq!(R624HP_557F00_RECORD_MAGIC, 0x08BE);
        assert_eq!(R624HP_557F00_RECORD_STRIDE, 64);
        assert_eq!(R624HP_557F00_NAME_LEN, 48);
        assert_eq!(R624HP_557F00_NAME_OFF, 0x3C);

        fn model(
            port_word: u16,
            buf: &[u8],
            a3: usize,
            name48: &[u8; 48],
            log: &mut Vec<String>,
        ) -> i32 {
            if port_word != R624HP_557F00_PORT.to_be() {
                return 0;
            }
            let head = u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]);
            if (head.swap_bytes() >> 16) != R624HP_557F00_VERSION {
                return 0;
            }
            let count = a3.wrapping_sub(2) >> 6;
            for k in 0..count as usize {
                let cur = 2 + 64 * k;
                let s = 4 + 64 * k;
                let other = 0x34 + 64 * k;
                let magic = ((buf[cur] as u16) << 8) | buf[cur + 1] as u16;
                if magic == R624HP_557F00_RECORD_MAGIC && buf[s..s + 48] == name48[..] {
                    let mut len = 0usize;
                    while buf[s + len] != 0 {
                        len += 1;
                    }
                    log.push(format!(
                        "cb(eax=a1,edx=buf+{other},ecx=buf+{s},len={})",
                        len + 1
                    ));
                }
            }
            1
        }

        let name = *b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijkl";
        assert_eq!(name.len(), 48);
        let mut buf = [0u8; 256];
        buf[1] = 2; // big-endian u16 at offset 0 == 2
        let mut log = Vec::new();
        assert_eq!(model(0x5204, &buf, 2, &name, &mut log), 1);
        assert!(log.is_empty());

        assert_eq!(model(0x5205, &buf, 2, &name, &mut log), 0);
        assert_eq!(model(0x5204, &buf, 2, &name, &mut log), 1);
        buf[1] = 3;
        assert_eq!(model(0x5204, &buf, 2, &name, &mut log), 0);
        buf[1] = 2;

        // a3=65 -> (63>>6)==0 records, a3=66 -> one record.
        let mut log = Vec::new();
        assert_eq!(model(0x5204, &buf, 65, &name, &mut log), 1);
        assert!(log.is_empty());

        // Record 0: non-matching magic; record 1: matching magic/name at +64.
        buf[2] = 0x12;
        buf[3] = 0x34;
        let r1 = 2 + 64;
        buf[r1] = 0x08;
        buf[r1 + 1] = 0xBE;
        let s1 = 4 + 64;
        buf[s1..s1 + 48].copy_from_slice(&name);
        buf[s1 + 48..s1 + 52].copy_from_slice(b"XYZ\0");
        let mut log = Vec::new();
        assert_eq!(model(0x5204, &buf, 2 + 128, &name, &mut log), 1);
        assert_eq!(
            log,
            vec![format!(
                "cb(eax=a1,edx=buf+{},ecx=buf+{},len=52)",
                0x34 + 64,
                s1
            )]
        );

        // Matching record 0 with a different 48-byte prefix -> no callback.
        buf[2] = 0x08;
        buf[3] = 0xBE;
        buf[4..52].copy_from_slice(&name);
        buf[4] = b'!';
        let mut log = Vec::new();
        model(0x5204, &buf, 2 + 64, &name, &mut log);
        assert!(log.is_empty());

        // First record matching: callback uses header-local other pointer and strlen+1.
        buf[4..52].copy_from_slice(&name);
        buf[52..55].copy_from_slice(b"ABC");
        buf[55] = 0;
        let mut log = Vec::new();
        assert_eq!(model(0x5204, &buf, 2 + 64, &name, &mut log), 1);
        assert_eq!(
            log,
            vec!["cb(eax=a1,edx=buf+52,ecx=buf+4,len=52)".to_string()]
        );
    }
}
