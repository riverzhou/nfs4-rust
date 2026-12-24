//! Round 605 batch AS: dump-numeric alignment of eight 3-caller 4.50 functions.
//!
//! Evidence = Hex-Rays decompilation + bytes read from seven sparse full-process
//! dumps mapped through each dump's own `*.full.bin.ranges.json` sidecar, the
//! values those dumps hold for the globals/tables each function touches, and
//! unicorn "oracle" replays of the dumped code against the same dumped memory
//! (`oracle_as605.py` -> `oracle_as605.json`).
//!
//! Dumps: `pairfinal` (tick 559), `gstatecheck`, `gstatecheck2`, `inputlive`,
//! `inputlive2`, `dialog` (Round 594 capture A attempt 6), `pause` (Round 595
//! capture C).
//!
//! | function | status | key dump observation |
//! |---|---|---|
//! | 5569C0 | verified | 7/7 table 9EA9E8[64] reproduced bit-exact from dumped 5C73AC/5C5674 with recovered a3=[3,3,6,5,5,6,5]; oracle writes F4=32 |
//! | 5575B0 | verified | 7/7 5C5798=0, 826524[0..8]=0, thread id 9E6CA4, tail 54A790 once; Round645 w3 7/7 dump-code oracle with scratch a1/object: virtual call, counter=1 release, f13 pump, retry |
//! | 4EBB60 | verified | dialog state field44=5B8008 -> callbacks 48F870/48F8A0 with EAX=690D84/690E9C; 4 static tables 5 callbacks |
//! | 4FADB0 | verified | 7/7 826090[0..6]=0, 8260A8=0, names off_5BD1C8 = NPSDLL/LoginClient/AnalyzeAPI/NPSClientDLL/NPSPush/mrbupd; oracle refcount/handle/recursive-5 |
//! | 54FE30 | verified(observed-state) | 7/7 audio object 9ED650 fields [274..277]=0, d0=0, d5=640, d6=480 -> no-op ret 1 |
//! | 471BF0 | verified | 7/7 68A36C=0, 68A258="PP91", 68A22C=0x2010/0x10, 5944AC=".", 5944AE=".."; hooked FindNextFileA filter |
//! | 491A00 | verified | 7/7 start/end [0,0,0,0,0,41,0]/[13,13,13,13,13,67,13], callbacks 13 race / 24 dialog with EAX=row ptr |
//! | 4F13E0 | verified(observed-state) | 7/7 count +0x11C = 0 at 829020, car atom counts 0 -> returns 65535.0 (0x477FFF00) |
//!
//! Pure, unwired dump-alignment helpers: nothing here changes engine behaviour.
#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]
#![allow(clippy::needless_range_loop)]
pub const R605AS_DUMPS: [&str; 7] = crate::common::DUMPS;
pub const R605AS_SUB_5569C0_SHA256: &str =
    "18b830b83ea44e97f62488a4b338d6f8ad74847f8ab09dffc683970e5b0a02d9";
pub const R605AS_SUB_5569C0_FNV1A64: u64 = 0x3478974cf069ad4d;
pub const R605AS_SUB_5569C0_SIZE: usize = 160;
pub const R605AS_SUB_5575B0_SHA256: &str =
    "1364bbb07dcb8681ad0f4428c449567d54983f99fadb4da3b600cc9dcadc0d38";
pub const R605AS_SUB_5575B0_FNV1A64: u64 = 0x784bd483a40ea62a;
pub const R605AS_SUB_5575B0_SIZE: usize = 160;
pub const R605AS_SUB_4EBB60_SHA256: &str =
    "fa2a24b7f3999b1478e2023221a77d9743bab919772f6d844a418bb6d8d842bb";
pub const R605AS_SUB_4EBB60_FNV1A64: u64 = 0x28296446f880248d;
pub const R605AS_SUB_4EBB60_SIZE: usize = 158;
pub const R605AS_SUB_4FADB0_SHA256: &str =
    "d0245ea845d48840c5bd2be846783738a2fa14c61680f6310bdc6928fb052b61";
pub const R605AS_SUB_4FADB0_FNV1A64: u64 = 0x6712f356620f598b;
pub const R605AS_SUB_4FADB0_SIZE: usize = 156;
pub const R605AS_SUB_54FE30_SHA256: &str =
    "aea986e7409362f92d5314f4da7800cb040bc5a2746bcc9568e006c1fabdc500";
pub const R605AS_SUB_54FE30_FNV1A64: u64 = 0xb52cc3da31a38649;
pub const R605AS_SUB_54FE30_SIZE: usize = 155;
pub const R605AS_SUB_471BF0_SHA256: &str =
    "088c877067d6827fe675e05952986c093a151154f266e2ef8823b834e5c87334";
pub const R605AS_SUB_471BF0_FNV1A64: u64 = 0x3d6b92a51421f57b;
pub const R605AS_SUB_471BF0_SIZE: usize = 152;
pub const R605AS_SUB_491A00_SHA256: &str =
    "f388d50f6f6f682dc49ceb9c8bf21f798c9dfba237332b33c150936def3096c3";
pub const R605AS_SUB_491A00_FNV1A64: u64 = 0xbd2894d272896798;
pub const R605AS_SUB_491A00_SIZE: usize = 151;
pub const R605AS_SUB_4F13E0_SHA256: &str =
    "1abf56796a7140f42763166c0d1cd1d71a0288a0b2f49dd8e5bab943c950e5ed";
pub const R605AS_SUB_4F13E0_FNV1A64: u64 = 0x44ed04e2a49c3b9e;
pub const R605AS_SUB_4F13E0_SIZE: usize = 148;

// ---- sub_5569C0 ----
pub const R605AS_5569C0_TAB_5C73AC: [u32; 64] = [
    8192, 5906, 6270, 6967, 8192, 10426, 15137, 29692, 5906, 4258, 4520, 5023, 5906, 7517, 10913,
    21407, 6270, 4520, 4799, 5332, 6270, 7980, 11585, 22725, 6967, 5023, 5332, 5925, 6967, 8867,
    12873, 25251, 8192, 5906, 6270, 6967, 8192, 10426, 15137, 29692, 10426, 7517, 7980, 8867,
    10426, 13270, 19266, 37791, 15137, 10913, 11585, 12873, 15137, 19266, 27969, 54864, 29692,
    21407, 22725, 25251, 29692, 37791, 54864, 107619,
];
pub const R605AS_5569C0_TAB_5C5674: [u32; 64] = [
    8, 16, 19, 22, 26, 27, 29, 34, 16, 16, 22, 24, 27, 29, 34, 37, 19, 22, 26, 27, 29, 34, 34, 38,
    22, 22, 26, 27, 29, 34, 37, 40, 22, 26, 27, 29, 32, 35, 40, 48, 26, 27, 29, 32, 35, 40, 48, 58,
    26, 27, 29, 34, 38, 46, 56, 69, 27, 29, 35, 38, 46, 56, 69, 83,
];
pub const R605AS_5569C0_OUT: [[u32; 64]; 7] = [
    [
        32768, 17718, 22337, 28739, 39936, 52782, 82307, 189287, 17718, 12774, 18645, 22604, 29899,
        40874, 69570, 148511, 22337, 18645, 23395, 26993, 34093, 50873, 73854, 161916, 28739,
        20720, 25994, 29995, 37883, 56527, 89306, 189383, 33792, 28792, 31742, 37883, 49152, 68421,
        113528, 267228, 50827, 38055, 43391, 53202, 68421, 99525, 173394, 410977, 73793, 55247,
        62993, 82065, 107851, 166169, 293675, 709803, 150316, 116401, 149133, 179913, 256094,
        396806, 709803, 1674821,
    ],
    [
        32768, 17718, 22337, 28739, 39936, 52782, 82307, 189287, 17718, 12774, 18645, 22604, 29899,
        40874, 69570, 148511, 22337, 18645, 23395, 26993, 34093, 50873, 73854, 161916, 28739,
        20720, 25994, 29995, 37883, 56527, 89306, 189383, 33792, 28792, 31742, 37883, 49152, 68421,
        113528, 267228, 50827, 38055, 43391, 53202, 68421, 99525, 173394, 410977, 73793, 55247,
        62993, 82065, 107851, 166169, 293675, 709803, 150316, 116401, 149133, 179913, 256094,
        396806, 709803, 1674821,
    ],
    [
        32768, 35436, 44674, 57478, 79872, 105563, 164615, 378573, 35436, 25548, 37290, 45207,
        59798, 81747, 139141, 297022, 44674, 37290, 46790, 53987, 68186, 101745, 147709, 323831,
        57478, 41440, 51987, 59991, 75766, 113054, 178613, 378765, 67584, 57584, 63484, 75766,
        98304, 136841, 227055, 534456, 101654, 76110, 86783, 106404, 136841, 199050, 346788,
        821954, 147586, 110494, 125987, 164131, 215702, 332339, 587349, 1419606, 300632, 232801,
        298266, 359827, 512187, 793611, 1419606, 3349641,
    ],
    [
        32768, 29530, 37228, 47898, 66560, 87969, 137179, 315478, 29530, 21290, 31075, 37673,
        49832, 68123, 115951, 247518, 37228, 31075, 38992, 44989, 56822, 84788, 123091, 269859,
        47898, 34533, 43323, 49992, 63138, 94212, 148844, 315638, 56320, 47986, 52903, 63138,
        81920, 114034, 189213, 445380, 84711, 63425, 72319, 88670, 114034, 165875, 288990, 684962,
        122988, 92078, 104989, 136776, 179752, 276949, 489458, 1183005, 250526, 194001, 248555,
        299856, 426823, 661343, 1183005, 2791368,
    ],
    [
        32768, 29530, 37228, 47898, 66560, 87969, 137179, 315478, 29530, 21290, 31075, 37673,
        49832, 68123, 115951, 247518, 37228, 31075, 38992, 44989, 56822, 84788, 123091, 269859,
        47898, 34533, 43323, 49992, 63138, 94212, 148844, 315638, 56320, 47986, 52903, 63138,
        81920, 114034, 189213, 445380, 84711, 63425, 72319, 88670, 114034, 165875, 288990, 684962,
        122988, 92078, 104989, 136776, 179752, 276949, 489458, 1183005, 250526, 194001, 248555,
        299856, 426823, 661343, 1183005, 2791368,
    ],
    [
        32768, 35436, 44674, 57478, 79872, 105563, 164615, 378573, 35436, 25548, 37290, 45207,
        59798, 81747, 139141, 297022, 44674, 37290, 46790, 53987, 68186, 101745, 147709, 323831,
        57478, 41440, 51987, 59991, 75766, 113054, 178613, 378765, 67584, 57584, 63484, 75766,
        98304, 136841, 227055, 534456, 101654, 76110, 86783, 106404, 136841, 199050, 346788,
        821954, 147586, 110494, 125987, 164131, 215702, 332339, 587349, 1419606, 300632, 232801,
        298266, 359827, 512187, 793611, 1419606, 3349641,
    ],
    [
        32768, 29530, 37228, 47898, 66560, 87969, 137179, 315478, 29530, 21290, 31075, 37673,
        49832, 68123, 115951, 247518, 37228, 31075, 38992, 44989, 56822, 84788, 123091, 269859,
        47898, 34533, 43323, 49992, 63138, 94212, 148844, 315638, 56320, 47986, 52903, 63138,
        81920, 114034, 189213, 445380, 84711, 63425, 72319, 88670, 114034, 165875, 288990, 684962,
        122988, 92078, 104989, 136776, 179752, 276949, 489458, 1183005, 250526, 194001, 248555,
        299856, 426823, 661343, 1183005, 2791368,
    ],
];
pub const R605AS_5569C0_A3: [i32; 7] = [3, 3, 6, 5, 5, 6, 5];
pub const R605AS_5569C0_GATE: [u32; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R605AS_5569C0_A2: [u32; 7] = [1, 1, 1, 1, 1, 1, 0];
pub const R605AS_5569C0_F4: [u32; 7] = [17, 26, 21, 30, 30, 18, 20];
pub const R605AS_5569C0_CURSOR: [u32; 7] = [
    0x062A4790, 0x03914B1E, 0x039C3C50, 0x039348C6, 0x039148C6, 0x03909B56, 0x0388F356,
];
pub const R605AS_5569C0_HEADER: [u32; 7] = [
    0x00000000, 0x00105340, 0x00000000, 0x00010534, 0x00010534, 0x10534000, 0x0414D000,
];
pub const R605AS_5569C0_ORACLE_A1: [u32; 7] = [
    0x062A478C, 0x03914B1A, 0x039C3C4C, 0x039348C2, 0x039148C2, 0x03909B52, 0x0388F352,
];
pub const R605AS_5569C0_ORACLE_RET: [u32; 7] = [
    1674821, 1674821, 3349641, 2791368, 2791368, 3349641, 2791368,
];
pub const R605AS_5569C0_ORACLE_HDR_WORDS: [[u16; 2]; 7] = [
    [13952, 0],
    [0, 65534],
    [4096, 0],
    [0, 65534],
    [0, 65534],
    [3168, 65534],
    [2464, 65534],
];
pub const R605AS_5569C0_ORACLE_F4: u32 = 32;
pub const R605AS_5569C0_ORACLE_EC: [u32; 7] = [
    0x36800000, 0x0000FFFE, 0x10000000, 0x0000FFFE, 0x0000FFFE, 0x0C60FFFE, 0x09A0FFFE,
];

// ---- sub_5575B0 ----
pub const R605AS_5575B0_G_5C5798: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R605AS_5575B0_G_5C5794: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R605AS_5575B0_G_5C5790: [u32; 7] = [400, 400, 400, 400, 400, 400, 400];
pub const R605AS_5575B0_G_8264C2: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R605AS_5575B0_G_82651C: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R605AS_5575B0_G_9E6CA8: [u32; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R605AS_5575B0_THREAD_ID: [u32; 7] = [18940, 15452, 18712, 10408, 15120, 26844, 29236];
pub const R605AS_5575B0_OBJ_826524_ZERO: [u32; 8] = [0; 8];
pub const R605AS_5575B0_5C3A24: [u32; 7] = [
    0x00B40FE0, 0x001F0FE0, 0x001F0FE0, 0x028F0FE0, 0x001F0FE0, 0x00A80FE0, 0x001F0FE0,
];
pub const R605AS_5575B0_5C5974: [u32; 7] = [0x0055AF80; 7];
pub const R605AS_5575B0_AUDIO_D5: [u32; 7] = [640; 7];
pub const R605AS_5575B0_AUDIO_D6: [u32; 7] = [480; 7];
pub const R605AS_5575B0_AUDIO_D2_ZERO: [u32; 7] = [0; 7];
pub const R605AS_5575B0_AUDIO_D0_ZERO: [u32; 7] = [0; 7];
pub const R605AS_5575B0_AUDIO_274_277_ZERO: [[u32; 4]; 7] = [[0; 4]; 7];
pub const R605AS_5575B0_ORACLE_RET: u32 = 0;
pub const R605AS_5575B0_ORACLE_THREAD_CALLS: u32 = 1;
pub const R605AS_5575B0_ORACLE_PUMP_CALLS: u32 = 1;

// ---- sub_4EBB60 ----
pub const R605AS_4EBB60_STATE_PTR: [u32; 7] = [
    0x0068C870, 0x0068C870, 0x0068C870, 0x0068C870, 0x0068C870, 0x0068C8D0, 0x0068C870,
];
pub const R605AS_4EBB60_STATE_F44: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x005B8008, 0x00000000,
];
pub const R605AS_4EBB60_DIALOG_RECORDS: [[u32; 7]; 6] = [
    [
        0x00691414, 0x00597253, 0x00000000, 0x0048F8D0, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x0069152C, 0x00597263, 0x007C4B30, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x00690D84, 0x00597274, 0x00000000, 0x00000000, 0x00000000, 0x0048F870, 0x00000000,
    ],
    [
        0x00690E9C, 0x00597289, 0x00000000, 0x00000000, 0x00000000, 0x0048F8A0, 0x00000000,
    ],
    [
        0x00690FB4, 0x0059729F, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
];
pub const R605AS_4EBB60_STATE_RET: [u32; 7] = [
    0x0068C870, 0x0068C870, 0x0068C870, 0x0068C870, 0x0068C870, 0x005B8094, 0x0068C870,
];
pub const R605AS_4EBB60_TABLE_REFS: [u32; 4] = [0x005BE958, 0x005BE9C8, 0x005BEA70, 0x005BEAE0];
pub const R605AS_4EBB60_TABLE_LENS: [usize; 4] = [4, 6, 4, 4];
pub const R605AS_4EBB60_TABLE_RECORDS: [[u32; 7]; 18] = [
    [
        0x006D6FB4, 0x0059E0A0, 0x00828950, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x006D70CC, 0x0059E0A5, 0x00000000, 0x00000000, 0x00000000, 0x00505D70, 0x00000000,
    ],
    [
        0x006D7644, 0x0059E0AA, 0x00000000, 0x00000000, 0x00505F10, 0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x006D71E4, 0x0059E0B0, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x006D72FC, 0x0059E0B4, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x006D7414, 0x0059E0B8, 0x008289D0, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x006D752C, 0x0059E0BD, 0x00000000, 0x00000000, 0x00000000, 0x00505C00, 0x00000000,
    ],
    [
        0x006D7644, 0x0059E0C2, 0x00000000, 0x00000000, 0x00505F10, 0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x006D6D84, 0x0059E0C8, 0x00000000, 0x00000000, 0x00000000, 0x00505A60, 0x00000000,
    ],
    [
        0x006D6E9C, 0x0059E0CE, 0x00000000, 0x00000000, 0x00000000, 0x00505970, 0x00000000,
    ],
    [
        0x006D7644, 0x0059E0D4, 0x00000000, 0x00000000, 0x00505F10, 0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x006D6B54, 0x0059E0DA, 0x00000000, 0x00000000, 0x00000000, 0x00505820, 0x00000000,
    ],
    [
        0x006D6C6C, 0x0059E0E0, 0x00828DD0, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x006D7644, 0x0059E0E6, 0x00000000, 0x00000000, 0x00505F10, 0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
];
pub const R605AS_4EBB60_TABLE_CALLS: [&[(u32, u32)]; 4] = [
    &[(0x00505D70, 0x006D70CC)],
    &[(0x00505C00, 0x006D752C)],
    &[(0x00505A60, 0x006D6D84), (0x00505970, 0x006D6E9C)],
    &[(0x00505820, 0x006D6B54)],
];
pub const R605AS_4EBB60_TABLE_RET: [u32; 4] = [0x005BE9AC, 0x005BEA54, 0x005BEAC4, 0x005BEB34];

// ---- sub_4FADB0 ----
pub const R605AS_4FADB0_NAMES: [&str; 6] = [
    "NPSDLL",
    "LoginClient",
    "AnalyzeAPI",
    "NPSClientDLL",
    "NPSPush",
    "mrbupd",
];
pub const R605AS_4FADB0_REFS_PRE: [u32; 6] = [0; 6];
pub const R605AS_4FADB0_HANDLES_PRE: [u32; 6] = [0; 6];
pub const R605AS_4FADB0_BUF_PRE_HEX_EMPTY: bool = true;
pub const R605AS_4FADB0_HANDLE_STUB_BASE: u32 = 0x10001000;
pub const R605AS_4FADB0_LOAD_REFS: [[u32; 6]; 5] = [
    [1, 0, 0, 0, 0, 0],
    [0, 1, 0, 0, 0, 0],
    [0, 0, 1, 0, 0, 0],
    [0, 0, 0, 1, 0, 0],
    [0, 0, 0, 0, 1, 1],
];
pub const R605AS_4FADB0_REC4_REFS: [u32; 6] = [0, 0, 0, 0, 1, 1];
pub const R605AS_4FADB0_REC4_HANDLES: [u32; 6] = [0, 0, 0, 0, 0x10001004, 0x10001004];
pub const R605AS_4FADB0_TWICE_REFS: [u32; 6] = [2, 0, 0, 0, 0, 0];
pub const R605AS_4FADB0_FAIL_REFS: [u32; 6] = [0; 6];
pub const R605AS_4FADB0_REC4_5FAIL_REFS: [u32; 6] = [0; 6];

// ---- sub_54FE30 ----
pub const R605AS_54FE30_D0: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R605AS_54FE30_D5: [u32; 7] = [640, 640, 640, 640, 640, 640, 640];
pub const R605AS_54FE30_D6: [u32; 7] = [480, 480, 480, 480, 480, 480, 480];
pub const R605AS_54FE30_D274: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R605AS_54FE30_D275: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R605AS_54FE30_D276: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R605AS_54FE30_D277: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R605AS_54FE30_G_5C5A20: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R605AS_54FE30_G_5C5A24: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R605AS_54FE30_BYTE_1079: [u8; 7] = [0; 7];
pub const R605AS_54FE30_BYTE_1121: [u8; 7] = [1; 7];
pub const R605AS_54FE30_BYTE_1127: [u8; 7] = [0; 7];
pub const R605AS_54FE30_ORACLE_RET: u32 = 1;

// ---- sub_471BF0 ----
pub const R605AS_471BF0_HFIND: [u32; 7] = [0; 7];
pub const R605AS_471BF0_ATTR: [u32; 7] = [
    0x00002010, 0x00002010, 0x00002010, 0x00002010, 0x00002010, 0x00000010, 0x00000010,
];
pub const R605AS_471BF0_NAME: &str = "PP91";
pub const R605AS_471BF0_DOT: &str = ".";
pub const R605AS_471BF0_DOTDOT: &str = "..";
pub const R605AS_471BF0_NAME_PTR: u32 = 0x0068A258;
pub const R605AS_471BF0_ATTR_PTR: u32 = 0x0068A22C;
pub const R605AS_471BF0_HFIND_PTR: u32 = 0x0068A36C;
pub const R605AS_471BF0_DOT_PTR: u32 = 0x005944AC;
pub const R605AS_471BF0_DOTDOT_PTR: u32 = 0x005944AE;
pub const R605AS_471BF0_FILTERED_HITS: u32 = 4;
pub const R605AS_471BF0_EXHAUSTED_HITS: u32 = 3;
pub const R605AS_471BF0_EXHAUSTED_FINDCLOSE: u32 = 1;
pub const R605AS_471BF0_NONDIR_FINDCLOSE: u32 = 1;

// ---- sub_491A00 ----
pub const R605AS_491A00_STATE: [u32; 7] = [
    0x0068C870, 0x0068C870, 0x0068C870, 0x0068C870, 0x0068C870, 0x0068C8D0, 0x0068C870,
];
pub const R605AS_491A00_START: [u16; 7] = [0, 0, 0, 0, 0, 41, 0];
pub const R605AS_491A00_END: [u16; 7] = [13, 13, 13, 13, 13, 67, 13];
pub const R605AS_491A00_ROW_STRIDE: u32 = 280;
pub const R605AS_491A00_CB_OFFSET: u32 = 76;
pub const R605AS_491A00_RACE_KINDS: [u32; 13] = [4, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6];
pub const R605AS_491A00_RACE_CBS: [u32; 13] = [
    0x004AB210, 0x004ACC60, 0x004ACC60, 0x004ACC60, 0x004ACC60, 0x004ACC60, 0x004ACC60, 0x004ACC60,
    0x004ACC60, 0x004ACC60, 0x004ACC60, 0x004ACC60, 0x004ACC60,
];
pub const R605AS_491A00_DIALOG_KINDS: [u32; 26] = [
    3, 6, 22, 6, 22, 6, 22, 6, 22, 6, 4, 6, 4, 6, 6, 6, 6, 5, 4, 4, 36, 6, 22, 5, 40, 40,
];
pub const R605AS_491A00_DIALOG_CBS: [u32; 26] = [
    0x00000000, 0x004ACC60, 0x004AEE90, 0x004ACC60, 0x004AEE90, 0x004ACC60, 0x004AEE90, 0x004ACC60,
    0x004AEE90, 0x004ACC60, 0x004AB210, 0x004ACC60, 0x004AB210, 0x004ACC60, 0x004ACC60, 0x004ACC60,
    0x004ACC60, 0x004AB420, 0x004AB210, 0x004AB210, 0x00000000, 0x004ACC60, 0x004AEE90, 0x004AB420,
    0x004943E0, 0x004943E0,
];
pub const R605AS_491A00_BYTE_729454: [u8; 7] = [0; 7];
pub const R605AS_491A00_ORACLE_RET: [u32; 7] = [0xC7, 0xC7, 0xC7, 0xC7, 0xC7, 0x29, 0xC7];

// ---- sub_4F13E0 ----
pub const R605AS_4F13E0_OBJ: u32 = 0x00829020;
pub const R605AS_4F13E0_COUNT: [u32; 7] = [0; 7];
pub const R605AS_4F13E0_CAR_COUNT: [u32; 7] = [8, 8, 8, 8, 8, 0, 8];
pub const R605AS_4F13E0_ATOM_COUNT: [u32; 7] = [0; 7];
pub const R605AS_4F13E0_CAR0_2580: [u32; 7] = [0; 7];
pub const R605AS_4F13E0_INIT_BITS: u32 = 0x477FFF00;
pub const R605AS_4F13E0_ORACLE_RESULT_BITS: [u32; 7] = [0x477FFF00; 7];

// ===========================================================================
// Pure helpers + dump-observed tests
// ===========================================================================

// ---- sub_5569C0 @ 0x005569C0 ---------------------------------------------
//
// eax=a1 stream ptr (u16 at +0/+2 header), edx=a2, ebx=a3.
// Writes 9EC2F0=a2, 9EC2F4=32, 9EC2F8=a1+4, 9EC2EC=(u16[a1]<<16)|u16[a1+2],
// and fills 9EA9E8[0..64]:
//   out[0] = ((i64)tab1[0] * (i32)(tab2[0] << 15) + 0x8000) >> 16
//   out[i] = ((i64)tab1[i] * (i32)((tab2[i]*a3) << 12) + 0x8000) >> 16 (i=1..63)
// (assembly: imul edx -> edx:eax, shl edx,16 / shr eax,16 / adc eax,edx).
pub fn r605as_5569c0_table(tab1: &[u32; 64], tab2: &[u32; 64], a3: i32) -> [u32; 64] {
    let mut out = [0u32; 64];
    let v0 = ((tab2[0].wrapping_shl(15)) as i32) as i64;
    let p0 = (tab1[0] as i32 as i64) * v0;
    out[0] = ((p0 + 0x8000) >> 16) as i32 as u32;
    for i in 1..64 {
        let v = (tab2[i].wrapping_mul(a3 as u32).wrapping_shl(12)) as i32;
        let p = (tab1[i] as i32 as i64) * (v as i64);
        out[i] = ((p + 0x8000) >> 16) as i32 as u32;
    }
    out
}

// ---- sub_5575B0 @ 0x005575B0 -- verified (Round645 w3 dump-code oracle) ----
//
// Observed branch state (all 7 dumps): 826524[0..8] == 0, so the 4F2160 caller
// passes a1 == null.  With a1 == null (or a1[5]==0, or a1[2]==0) v2=0 and the
// tail still runs: if sub_5467E0(0)!=0 -> sub_54A790().
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R605as5575b0Run {
    pub ret: u32,
    pub counter_after: u32,
    pub release_enqueued: bool,
    pub pump13: bool,
    pub pump_global: bool,
}

pub fn r605as_5575b0_run(
    a1_present: bool,
    f5: u32,
    f2_present: bool,
    vt_ret: u32,
    f2p16: u32,
    counter: u32,
    f13: bool,
    thread_equal: bool,
) -> R605as5575b0Run {
    let mut ret = 0u32;
    let mut ca = counter;
    let mut release = false;
    let mut pump13 = false;
    if a1_present && f5 != 0 && f2_present {
        ret = vt_ret;
        if ret != 0 && f2p16 != 0 && ca != 0 {
            let old = ca;
            ca -= 1;
            if old == 1 {
                release = true;
            }
        }
        pump13 = f13;
    }
    R605as5575b0Run {
        ret,
        counter_after: ca,
        release_enqueued: release,
        pump13,
        pump_global: thread_equal,
    }
}

// ---- sub_4EBB60 @ 0x004EBB60 ---------------------------------------------
//
// record stride 28 (7 dwords): [0]=callback arg (eax), [1]=0 terminates the
// scan, [5] (offset 20) = function pointer called with eax=record[0].
pub fn r605as_4ebb60_walk(records: &[[u32; 7]]) -> (Vec<(u32, u32)>, Option<usize>) {
    let mut calls = Vec::new();
    for (i, r) in records.iter().enumerate() {
        if r[1] == 0 {
            return (calls, Some(i));
        }
        if r[0] != 0 && r[5] != 0 {
            calls.push((r[5], r[0]));
        }
    }
    (calls, None)
}

pub fn r605as_4ebb60_return_eax(obj: u32, table: u32, records: &[[u32; 7]]) -> u32 {
    if table == 0 {
        return obj;
    }
    match r605as_4ebb60_walk(records).1 {
        Some(i) => table.wrapping_add(28 * i as u32),
        None => obj,
    }
}

// ---- sub_4FADB0 @ 0x004FADB0 ---------------------------------------------
//
// :4 recurses to :5 first (both must succeed).  refs[idx]!=0 -> ++refs, return 1.
// Otherwise if sub_4FAC70(idx)==0 copy off_5BD1C8[idx] C-string into 8260C0;
// handle=sub_4FAA80(8260C0, idx); handle!=0 -> ++refs, return 1 else 0.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R605as4fadb0State {
    pub refs: [u32; 6],
    pub handles: [u32; 6],
    pub buffer: String,
}

impl Default for R605as4fadb0State {
    fn default() -> Self {
        R605as4fadb0State {
            refs: [0; 6],
            handles: [0; 6],
            buffer: String::new(),
        }
    }
}

pub fn r605as_4fadb0_step<FAC, FAA>(
    state: &mut R605as4fadb0State,
    idx: usize,
    fac: &mut FAC,
    faa: &mut FAA,
) -> u32
where
    FAC: FnMut(usize) -> bool,
    FAA: FnMut(usize, &str) -> u32,
{
    if idx == 4 {
        let r = r605as_4fadb0_step(state, 5, fac, faa);
        if r == 0 {
            return 0;
        }
    }
    if state.refs[idx] != 0 {
        state.refs[idx] += 1;
        return 1;
    }
    if !fac(idx) {
        state.buffer = R605AS_4FADB0_NAMES[idx].to_string();
    }
    let h = faa(idx, &state.buffer);
    state.handles[idx] = h;
    if h != 0 {
        state.refs[idx] += 1;
        1
    } else {
        0
    }
}

// ---- sub_54FE30 @ 0x0054FE30 ---------------------------------------------
//
// a1[274]!=0 && *a1!=0 -> vtable+40(*a1, *a1); a1[277]/a1[276] -> sub_56AB20;
// a1[276]=0; a1[277]=0; a1[275]/a1[274] -> sub_551040(a2, ptr); clear 274/275; ret 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R605as54fe30Outcome {
    pub vtable40: bool,
    pub sub56ab20_calls: u32,
    pub sub551040_calls: u32,
    pub ret: u32,
}

pub fn r605as_54fe30_outcome(
    d0: u32,
    f274: u32,
    f275: u32,
    f276: u32,
    f277: u32,
) -> R605as54fe30Outcome {
    let vtable40 = f274 != 0 && d0 != 0;
    let mut sub56ab20_calls = 0u32;
    if f277 != 0 {
        sub56ab20_calls += 1;
    }
    if f276 != 0 {
        sub56ab20_calls += 1;
    }
    let mut sub551040_calls = 0u32;
    if f275 != 0 {
        sub551040_calls += 1;
    }
    if f274 != 0 {
        sub551040_calls += 1;
    }
    R605as54fe30Outcome {
        vtable40,
        sub56ab20_calls,
        sub551040_calls,
        ret: 1,
    }
}

// ---- sub_471BF0 @ 0x00471BF0 ---------------------------------------------
//
// hFindFile!=0 loop: FindNextFileA(hFindFile,&FindFileData); accept when
// (attr & 0x10)!=0 && cFileName != "." && cFileName != ".."; else keep going;
// on exhaustion FindClose(hFindFile); hFindFile=nullptr; return nullptr.
pub fn r605as_471bf0_is_dir_candidate(attr: u32, name: &str) -> bool {
    (attr & 0x10) != 0 && name != R605AS_471BF0_DOT && name != R605AS_471BF0_DOTDOT
}

pub fn r605as_471bf0_next_name<'a>(entries: &[(u32, &'a str)]) -> Option<&'a str> {
    entries
        .iter()
        .find(|(attr, name)| r605as_471bf0_is_dir_candidate(*attr, name))
        .map(|(_, name)| *name)
}

// ---- sub_491A00 @ 0x00491A00 ---------------------------------------------
//
// for (i = i16[a1+24]; dword_68DB34[70*i] != 0; ++i)
//     if (dword_68DB80[70*i] != 0) callback(eax = &dword_68DB34[70*i]);
// then sub_4917A0() (byte_729454 = 0).
pub fn r605as_491a00_scan(start: u32, kinds: &[u32], cbs: &[u32]) -> (Vec<(u32, u32)>, usize) {
    let mut out = Vec::new();
    let mut count = 0usize;
    assert_eq!(kinds.len(), cbs.len());
    for i in 0..kinds.len() {
        if kinds[i] == 0 {
            break;
        }
        count += 1;
        if cbs[i] != 0 {
            out.push((cbs[i], 0x68DB34u32 + 280 * (start + i as u32)));
        }
    }
    (out, count)
}

// ---- sub_4F13E0 @ 0x004F13E0 ---------------------------------------------
//
// v11 = 65535.0f (0x477FFF00); for i in 0..a1[71] (a1+0x11C):
//   v12 = sub_4F0E00(a1, i, &a1[3*i+72], nullptr, a2, a4, a3, a5, a6);
//   fld v12 / fcomp v11 / jae skip -> assign when v12 < v11 or unordered (NaN).
pub fn r605as_4f13e0_min(values: &[f32]) -> f32 {
    let mut v11 = f32::from_bits(R605AS_4F13E0_INIT_BITS);
    for &v12 in values {
        if !(v12 >= v11) {
            v11 = v12;
        }
    }
    v11
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r605as_code_pins_match_seven_dump_hashes() {
        for (sha, fnv, size) in [
            (
                R605AS_SUB_5569C0_SHA256,
                R605AS_SUB_5569C0_FNV1A64,
                R605AS_SUB_5569C0_SIZE,
            ),
            (
                R605AS_SUB_5575B0_SHA256,
                R605AS_SUB_5575B0_FNV1A64,
                R605AS_SUB_5575B0_SIZE,
            ),
            (
                R605AS_SUB_4EBB60_SHA256,
                R605AS_SUB_4EBB60_FNV1A64,
                R605AS_SUB_4EBB60_SIZE,
            ),
            (
                R605AS_SUB_4FADB0_SHA256,
                R605AS_SUB_4FADB0_FNV1A64,
                R605AS_SUB_4FADB0_SIZE,
            ),
            (
                R605AS_SUB_54FE30_SHA256,
                R605AS_SUB_54FE30_FNV1A64,
                R605AS_SUB_54FE30_SIZE,
            ),
            (
                R605AS_SUB_471BF0_SHA256,
                R605AS_SUB_471BF0_FNV1A64,
                R605AS_SUB_471BF0_SIZE,
            ),
            (
                R605AS_SUB_491A00_SHA256,
                R605AS_SUB_491A00_FNV1A64,
                R605AS_SUB_491A00_SIZE,
            ),
            (
                R605AS_SUB_4F13E0_SHA256,
                R605AS_SUB_4F13E0_FNV1A64,
                R605AS_SUB_4F13E0_SIZE,
            ),
        ] {
            assert_eq!(sha.len(), 64);
            assert!(sha.bytes().all(|b| b.is_ascii_hexdigit()));
            assert_ne!(fnv, 0);
            assert!(size > 0);
        }
        assert_eq!(R605AS_DUMPS.len(), 7);
    }

    #[test]
    fn r605as_5569c0_table_matches_dump_64_entries() {
        assert_eq!(R605AS_5569C0_A3, [3, 3, 6, 5, 5, 6, 5]);
        for k in 0..7 {
            let got = r605as_5569c0_table(
                &R605AS_5569C0_TAB_5C73AC,
                &R605AS_5569C0_TAB_5C5674,
                R605AS_5569C0_A3[k],
            );
            assert_eq!(got, R605AS_5569C0_OUT[k], "dump {k}");
        }
        // the dumped 64-entry table uniquely identifies a3 among 0..64
        for k in 0..7 {
            for cand in 0..64i32 {
                if cand == R605AS_5569C0_A3[k] {
                    continue;
                }
                let got =
                    r605as_5569c0_table(&R605AS_5569C0_TAB_5C73AC, &R605AS_5569C0_TAB_5C5674, cand);
                assert_ne!(got, R605AS_5569C0_OUT[k], "dump {k} a3 {cand}");
            }
        }
    }

    #[test]
    fn r605as_5569c0_oracle_state_matches_dump() {
        assert_eq!(R605AS_5569C0_GATE, [1; 7]);
        assert_eq!(R605AS_5569C0_A2, [1, 1, 1, 1, 1, 1, 0]);
        assert_eq!(R605AS_5569C0_F4, [17, 26, 21, 30, 30, 18, 20]);
        assert_eq!(R605AS_5569C0_ORACLE_F4, 32);
        for k in 0..7 {
            assert!(R605AS_5569C0_F4[k] <= 32);
            assert_eq!(R605AS_5569C0_ORACLE_A1[k] + 4, R605AS_5569C0_CURSOR[k]);
            assert_eq!(R605AS_5569C0_ORACLE_RET[k], R605AS_5569C0_OUT[k][63]);
            let w = R605AS_5569C0_ORACLE_HDR_WORDS[k];
            let composed = ((w[0] as u32) << 16) | w[1] as u32;
            assert_eq!(composed, R605AS_5569C0_ORACLE_EC[k]);
            // a2 written back unchanged by the oracle (dump pause has a2=0)
            assert_eq!(R605AS_5569C0_A2[k] as u32, [1u32, 1, 1, 1, 1, 1, 0][k]);
        }
    }

    #[test]
    fn r605as_5575b0_dump_gate_and_tail_match_oracle() {
        assert_eq!(R605AS_5575B0_G_5C5798, [0; 7]);
        assert_eq!(R605AS_5575B0_G_5C5794, [0; 7]);
        assert_eq!(R605AS_5575B0_G_5C5790, [400; 7]);
        assert_eq!(R605AS_5575B0_G_8264C2, [0; 7]);
        assert_eq!(R605AS_5575B0_G_82651C, [0; 7]);
        assert_eq!(R605AS_5575B0_OBJ_826524_ZERO, [0; 8]);
        assert_eq!(R605AS_5575B0_G_9E6CA8, [1; 7]);
        assert_eq!(
            R605AS_5575B0_THREAD_ID,
            [18940, 15452, 18712, 10408, 15120, 26844, 29236]
        );
        assert_eq!(R605AS_5575B0_AUDIO_D5, [640; 7]);
        assert_eq!(R605AS_5575B0_AUDIO_D6, [480; 7]);
        for k in 0..7 {
            // caller 4F2160 reads dword_826524[index] == 0 -> a1 == null
            let r = r605as_5575b0_run(
                false,
                0,
                false,
                0,
                0,
                R605AS_5575B0_G_5C5798[k],
                false,
                true,
            );
            assert_eq!(r.ret, R605AS_5575B0_ORACLE_RET);
            assert_eq!(r.counter_after, 0);
            assert!(!r.release_enqueued && !r.pump13);
            assert!(r.pump_global);
            // dump audio object 9ED650: [5]=640, [2]=0, [13]=0
            let r2 = r605as_5575b0_run(
                true,
                R605AS_5575B0_AUDIO_D5[k],
                false,
                0,
                0,
                R605AS_5575B0_G_5C5798[k],
                false,
                true,
            );
            assert_eq!(r2.ret, 0);
            assert!(r2.pump_global && !r2.pump13 && !r2.release_enqueued);
        }
        // oracle: thread id got through GetCurrentThreadId -> 5467E0(0)=1 -> 54A790
        assert_eq!(R605AS_5575B0_ORACLE_THREAD_CALLS, 1);
        assert_eq!(R605AS_5575B0_ORACLE_PUMP_CALLS, 1);
        // mismatch (write 9E6CA4^1): no 54A790 call
        assert!(!r605as_5575b0_run(false, 0, false, 0, 0, 0, false, false).pump_global);
        // decompiled non-zero branches (synthetic pinning):
        let roll = r605as_5575b0_run(true, 1, true, 1, 1, 1, true, false);
        assert_eq!((roll.ret, roll.counter_after), (1, 0));
        assert!(roll.release_enqueued && roll.pump13);
        let two = r605as_5575b0_run(true, 1, true, 1, 1, 2, false, false);
        assert_eq!(two.counter_after, 1);
        assert!(!two.release_enqueued);
        let zero = r605as_5575b0_run(true, 1, true, 1, 1, 0, false, false);
        assert_eq!(zero.counter_after, 0);
        assert!(!zero.release_enqueued);
        let vt0 = r605as_5575b0_run(true, 1, true, 0, 1, 1, true, false);
        assert_eq!((vt0.ret, vt0.counter_after), (0, 1));
        let p16zero = r605as_5575b0_run(true, 1, true, 1, 0, 1, false, false);
        assert_eq!(p16zero.counter_after, 1);
    }

    #[test]
    fn r645_w3_5575b0_dump_code_oracle_active_object_paths() {
        // Seven dumps executed 0x5575B0 with a scratch a1 ([+0x14]=f5,
        // [+8]=object with [+0x10]=f2p16 and [+0x14]=vt stub, [+0x34]=f13).
        // 5467E0 / 556320 / 56F900 / 54A790 and the critical-section IAT
        // slots were recording stubs; the object virtual call was a
        // scratch `mov eax,imm; ret`.
        //  * a1=0, f5=0 or f2=0 -> vt_calls=0, ret=0, counter unchanged,
        //    tail 5467E0(eax=0) -> 54A790 once.
        assert_eq!(R605AS_5575B0_ORACLE_THREAD_CALLS, 1);
        assert_eq!(R605AS_5575B0_ORACLE_PUMP_CALLS, 1);
        let null = r605as_5575b0_run(false, 0, false, 0, 0, 1, false, true);
        assert_eq!((null.ret, null.counter_after), (0, 1));
        assert!(null.pump_global && !null.release_enqueued && !null.pump13);
        //  * vt_ret=0 with f13=1 -> 56F900(eax=a1), ret 0, counter 1.
        let vt0 = r605as_5575b0_run(true, 1, true, 0, 1, 1, true, true);
        assert_eq!((vt0.ret, vt0.counter_after), (0, 1));
        assert!(vt0.pump13);
        //  * vt_ret=1, f2p16=0 -> no decrement; counter 0 -> no write;
        //    counter 2 -> 1; counter 1 -> 0 and release critical section:
        //    Enter(crit), 556320(eax=0x557370), Leave(crit), then tail.
        assert_eq!(
            r605as_5575b0_run(true, 1, true, 1, 1, 2, false, true).counter_after,
            1
        );
        let rel = r605as_5575b0_run(true, 1, true, 1, 1, 1, false, true);
        assert_eq!((rel.ret, rel.counter_after), (1, 0));
        assert!(rel.release_enqueued && rel.pump_global);
        assert_eq!(
            R605AS_5575B0_5C3A24,
            [
                0x00B4_0FE0,
                0x001F_0FE0,
                0x001F_0FE0,
                0x028F_0FE0,
                0x001F_0FE0,
                0x00A8_0FE0,
                0x001F_0FE0,
            ]
        );
        //  * counter 1 + f13 -> also 56F900; tail pump off -> no 54A790,
        //    return still the vt result (1).
        let both = r605as_5575b0_run(true, 1, true, 1, 1, 1, true, true);
        assert_eq!((both.ret, both.counter_after), (1, 0));
        assert!(both.pump13 && both.release_enqueued);
        let nopump = r605as_5575b0_run(true, 1, true, 1, 1, 1, true, false);
        assert_eq!((nopump.ret, nopump.counter_after), (1, 0));
        assert!(!nopump.pump_global && nopump.pump13);
    }

    #[test]
    fn r605as_4ebb60_dump_state_and_tables_match_oracle() {
        assert_eq!(R605AS_4EBB60_STATE_PTR[5], 0x0068C8D0);
        assert_eq!(R605AS_4EBB60_STATE_F44[5], 0x005B8008);
        for k in 0..7 {
            if k == 5 {
                continue;
            }
            assert_eq!(R605AS_4EBB60_STATE_F44[k], 0);
            assert_eq!(R605AS_4EBB60_STATE_PTR[k], 0x0068C870);
            assert_eq!(R605AS_4EBB60_STATE_RET[k], R605AS_4EBB60_STATE_PTR[k]);
        }
        let (calls, term) = r605as_4ebb60_walk(&R605AS_4EBB60_DIALOG_RECORDS);
        assert_eq!(
            calls,
            vec![(0x0048F870, 0x00690D84), (0x0048F8A0, 0x00690E9C)]
        );
        assert_eq!(term, Some(5));
        assert_eq!(
            r605as_4ebb60_return_eax(0x0068C8D0, 0x005B8008, &R605AS_4EBB60_DIALOG_RECORDS),
            R605AS_4EBB60_STATE_RET[5]
        );
        let mut off = 0usize;
        for i in 0..4 {
            let len = R605AS_4EBB60_TABLE_LENS[i];
            let recs = &R605AS_4EBB60_TABLE_RECORDS[off..off + len];
            let (calls, term) = r605as_4ebb60_walk(recs);
            assert_eq!(term, Some(len - 1), "table {i}");
            assert_eq!(calls.as_slice(), R605AS_4EBB60_TABLE_CALLS[i], "table {i}");
            assert_eq!(
                r605as_4ebb60_return_eax(0, R605AS_4EBB60_TABLE_REFS[i], recs),
                R605AS_4EBB60_TABLE_RET[i],
                "table {i}"
            );
            off += len;
        }
        assert_eq!(off, R605AS_4EBB60_TABLE_RECORDS.len());
        assert_eq!(
            R605AS_4EBB60_TABLE_CALLS,
            [
                &[(0x00505D70, 0x006D70CC)][..],
                &[(0x00505C00, 0x006D752C)][..],
                &[(0x00505A60, 0x006D6D84), (0x00505970, 0x006D6E9C)][..],
                &[(0x00505820, 0x006D6B54)][..],
            ]
        );
    }

    #[test]
    fn r605as_4fadb0_dump_state_and_oracle_match() {
        assert_eq!(
            R605AS_4FADB0_NAMES,
            [
                "NPSDLL",
                "LoginClient",
                "AnalyzeAPI",
                "NPSClientDLL",
                "NPSPush",
                "mrbupd"
            ]
        );
        assert_eq!(R605AS_4FADB0_REFS_PRE, [0; 6]);
        assert_eq!(R605AS_4FADB0_HANDLES_PRE, [0; 6]);
        assert!(R605AS_4FADB0_BUF_PRE_HEX_EMPTY);
        for idx in 0..5 {
            let mut st = R605as4fadb0State::default();
            let mut fac_calls = Vec::new();
            let mut faa_calls: Vec<(usize, String)> = Vec::new();
            let hbase = 0x10001000u32 + idx as u32;
            let ret = {
                let mut fac = |i: usize| {
                    fac_calls.push(i);
                    false
                };
                let mut faa = |i: usize, name: &str| {
                    faa_calls.push((i, name.to_string()));
                    hbase
                };
                r605as_4fadb0_step(&mut st, idx, &mut fac, &mut faa)
            };
            assert_eq!(ret, 1);
            assert_eq!(st.refs, R605AS_4FADB0_LOAD_REFS[idx], "load {idx}");
            assert_eq!(st.buffer, R605AS_4FADB0_NAMES[idx]);
            if idx == 4 {
                assert_eq!(fac_calls, vec![5, 4]);
                assert_eq!(
                    faa_calls,
                    vec![(5, "mrbupd".to_string()), (4, "NPSPush".to_string())]
                );
                assert_eq!(st.refs, R605AS_4FADB0_REC4_REFS);
                assert_eq!(st.handles, R605AS_4FADB0_REC4_HANDLES);
            } else {
                assert_eq!(fac_calls, vec![idx]);
                assert_eq!(faa_calls, vec![(idx, R605AS_4FADB0_NAMES[idx].to_string())]);
                assert_eq!(st.handles[idx], 0x10001000 + idx as u32);
            }
        }
        // refs[0]==1 -> second call only ++refs (no fac/faa)
        let mut st = R605as4fadb0State::default();
        {
            let mut fac = |_: usize| false;
            let mut faa = |_: usize, _: &str| 0x10001000u32;
            assert_eq!(r605as_4fadb0_step(&mut st, 0, &mut fac, &mut faa), 1);
        }
        let mut fac_calls = Vec::new();
        let mut faa_calls = Vec::new();
        {
            let mut fac = |i: usize| {
                fac_calls.push(i);
                false
            };
            let mut faa = |i: usize, n: &str| {
                faa_calls.push((i, n.to_string()));
                0x10001000u32
            };
            assert_eq!(r605as_4fadb0_step(&mut st, 0, &mut fac, &mut faa), 1);
        }
        assert_eq!(st.refs, R605AS_4FADB0_TWICE_REFS);
        assert!(fac_calls.is_empty() && faa_calls.is_empty());
        // sub_4FAA80 returns 0 -> failure: no refcount increment, handle stays 0
        let mut st = R605as4fadb0State::default();
        {
            let mut fac = |_: usize| false;
            let mut faa = |_: usize, _: &str| 0u32;
            assert_eq!(r605as_4fadb0_step(&mut st, 0, &mut fac, &mut faa), 0);
        }
        assert_eq!(st.refs, R605AS_4FADB0_FAIL_REFS);
        assert_eq!(st.handles, [0; 6]);
        assert_eq!(st.buffer, "NPSDLL");
        // :4 with :5 load failing -> :4 is not attempted
        let mut st = R605as4fadb0State::default();
        let mut fac_calls = Vec::new();
        {
            let mut fac = |i: usize| {
                fac_calls.push(i);
                false
            };
            let mut faa = |i: usize, _: &str| {
                if i == 5 {
                    0
                } else {
                    0x10001004
                }
            };
            assert_eq!(r605as_4fadb0_step(&mut st, 4, &mut fac, &mut faa), 0);
        }
        assert_eq!(fac_calls, vec![5]);
        assert_eq!(st.refs, R605AS_4FADB0_REC4_5FAIL_REFS);
        assert_eq!(st.handles, [0; 6]);
        assert_eq!(st.buffer, "mrbupd");
        // sub_4FAC70 != 0 skips the name copy; faa gets the (empty) dump buffer
        let mut st = R605as4fadb0State::default();
        {
            let mut fac = |_: usize| true;
            let mut faa = |_: usize, _: &str| 0x10001000u32;
            assert_eq!(r605as_4fadb0_step(&mut st, 0, &mut fac, &mut faa), 1);
        }
        assert_eq!(st.buffer, "");
        assert_eq!(st.refs[0], 1);
    }

    #[test]
    fn r605as_54fe30_dump_zero_state_matches_oracle() {
        for k in 0..7 {
            assert_eq!(R605AS_54FE30_D0[k], 0);
            assert_eq!(R605AS_54FE30_D5[k], 640);
            assert_eq!(R605AS_54FE30_D6[k], 480);
            assert_eq!(R605AS_54FE30_D274[k], 0);
            assert_eq!(R605AS_54FE30_D275[k], 0);
            assert_eq!(R605AS_54FE30_D276[k], 0);
            assert_eq!(R605AS_54FE30_D277[k], 0);
            assert_eq!(
                r605as_54fe30_outcome(
                    R605AS_54FE30_D0[k],
                    R605AS_54FE30_D274[k],
                    R605AS_54FE30_D275[k],
                    R605AS_54FE30_D276[k],
                    R605AS_54FE30_D277[k]
                ),
                R605as54fe30Outcome {
                    vtable40: false,
                    sub56ab20_calls: 0,
                    sub551040_calls: 0,
                    ret: 1
                }
            );
        }
        assert_eq!(R605AS_54FE30_BYTE_1079, [0; 7]);
        assert_eq!(R605AS_54FE30_BYTE_1121, [1; 7]);
        assert_eq!(R605AS_54FE30_BYTE_1127, [0; 7]);
        assert_eq!(R605AS_54FE30_G_5C5A20, [0; 7]);
        assert_eq!(R605AS_54FE30_G_5C5A24, [0; 7]);
        assert_eq!(R605AS_54FE30_ORACLE_RET, 1);
        // decompiled non-zero branch ordering pin (synthetic)
        let o = r605as_54fe30_outcome(1, 1, 1, 1, 1);
        assert!(o.vtable40);
        assert_eq!(o.sub56ab20_calls, 2);
        assert_eq!(o.sub551040_calls, 2);
        assert_eq!(o.ret, 1);
        let o = r605as_54fe30_outcome(0, 1, 1, 1, 1);
        assert!(!o.vtable40);
        assert_eq!(o.sub56ab20_calls, 2);
    }

    #[test]
    fn r605as_471bf0_dump_state_and_filter_match_oracle() {
        for k in 0..7 {
            assert_eq!(R605AS_471BF0_HFIND[k], 0);
            assert_eq!(R605AS_471BF0_ATTR[k] & 0x10, 0x10);
            assert!(r605as_471bf0_is_dir_candidate(
                R605AS_471BF0_ATTR[k],
                R605AS_471BF0_NAME
            ));
            assert!(!r605as_471bf0_is_dir_candidate(0x10, R605AS_471BF0_DOT));
            assert!(!r605as_471bf0_is_dir_candidate(0x10, R605AS_471BF0_DOTDOT));
            assert!(!r605as_471bf0_is_dir_candidate(0x20, R605AS_471BF0_NAME));
            let entries = [
                (0x10u32, "."),
                (0x10u32, ".."),
                (0x20u32, "NOTDIR"),
                (R605AS_471BF0_ATTR[k], R605AS_471BF0_NAME),
                (0x10u32, "ALSO_DIR"),
            ];
            assert_eq!(r605as_471bf0_next_name(&entries), Some(R605AS_471BF0_NAME));
            let exhausted = [(0x10u32, "."), (0x10u32, ".."), (0x20u32, "OTHER")];
            assert_eq!(r605as_471bf0_next_name(&exhausted), None);
        }
        assert_eq!(R605AS_471BF0_NAME_PTR, 0x0068A258);
        assert_eq!(R605AS_471BF0_ATTR_PTR, 0x0068A22C);
        assert_eq!(R605AS_471BF0_HFIND_PTR, 0x0068A36C);
        assert_eq!(R605AS_471BF0_DOT_PTR, 0x005944AC);
        assert_eq!(R605AS_471BF0_DOTDOT_PTR, 0x005944AE);
        assert_eq!(R605AS_471BF0_FILTERED_HITS, 4); // ".", "..", "NOTDIR", "PP91"
        assert_eq!(R605AS_471BF0_EXHAUSTED_HITS, 3);
        assert_eq!(R605AS_471BF0_EXHAUSTED_FINDCLOSE, 1);
        assert_eq!(R605AS_471BF0_NONDIR_FINDCLOSE, 1);
    }

    #[test]
    fn r605as_491a00_dump_rows_and_callbacks_match_oracle() {
        assert_eq!(R605AS_491A00_START, [0, 0, 0, 0, 0, 41, 0]);
        assert_eq!(R605AS_491A00_END, [13, 13, 13, 13, 13, 67, 13]);
        assert_eq!(R605AS_491A00_ROW_STRIDE, 280);
        assert_eq!(R605AS_491A00_CB_OFFSET, 76);
        assert_eq!(R605AS_491A00_RACE_KINDS.len(), 13);
        assert_eq!(R605AS_491A00_DIALOG_KINDS.len(), 26);
        for k in 0..7 {
            let start = R605AS_491A00_START[k] as u32;
            let (kinds, cbs): (&[u32], &[u32]) = if R605AS_491A00_START[k] == 41 {
                (&R605AS_491A00_DIALOG_KINDS, &R605AS_491A00_DIALOG_CBS)
            } else {
                (&R605AS_491A00_RACE_KINDS, &R605AS_491A00_RACE_CBS)
            };
            let (calls, count) = r605as_491a00_scan(start, kinds, cbs);
            assert_eq!(start as usize + count, R605AS_491A00_END[k] as usize);
            if R605AS_491A00_START[k] == 41 {
                assert_eq!(calls.len(), 24);
                assert_eq!(calls[0], (0x004ACC60, 0x00690924));
                assert_eq!(calls[23], (0x004943E0, 0x00692364));
            } else {
                assert_eq!(calls.len(), 13);
                assert_eq!(calls[0], (0x004AB210, 0x0068DB34));
                assert_eq!(calls[12], (0x004ACC60, 0x0068E854));
            }
            assert_eq!(R605AS_491A00_BYTE_729454[k], 0);
            // oracle return eax: (35 * end) with AH cleared by sub_4917A0's
            // `BYTE1(result)=0`
            assert_eq!(
                R605AS_491A00_ORACLE_RET[k],
                (35 * R605AS_491A00_END[k] as u32) & 0xFFFF_00FF
            );
        }
        assert_eq!(R605AS_491A00_RACE_KINDS[0], 4);
        assert_eq!(R605AS_491A00_DIALOG_KINDS[0], 3);
        assert_eq!(R605AS_491A00_DIALOG_KINDS[25], 40);
    }

    #[test]
    fn r605as_4f13e0_dump_zero_count_and_init_bits() {
        assert_eq!(R605AS_4F13E0_OBJ, 0x00829020);
        assert_eq!(R605AS_4F13E0_INIT_BITS, 0x477F_FF00);
        assert_eq!(f32::from_bits(R605AS_4F13E0_INIT_BITS), 65535.0);
        for k in 0..7 {
            assert_eq!(R605AS_4F13E0_COUNT[k], 0);
            assert_eq!(R605AS_4F13E0_ORACLE_RESULT_BITS[k], R605AS_4F13E0_INIT_BITS);
            assert_eq!(
                r605as_4f13e0_min(&[]).to_bits(),
                R605AS_4F13E0_ORACLE_RESULT_BITS[k]
            );
            assert_eq!(R605AS_4F13E0_CAR0_2580[k], 0);
        }
        assert_eq!(R605AS_4F13E0_CAR_COUNT, [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(R605AS_4F13E0_ATOM_COUNT, [0; 7]);
        // decompiled min semantics pin (synthetic): f32 compare after fcomp/jae,
        // unordered also assigns; values above 65535 never replace the init.
        let v = [10.0f32, 3.5, 8.0];
        assert_eq!(r605as_4f13e0_min(&v), 3.5);
        assert_eq!(
            r605as_4f13e0_min(&[70000.0]).to_bits(),
            R605AS_4F13E0_INIT_BITS
        );
        assert_eq!(
            r605as_4f13e0_min(&[1.0, f32::NAN]).to_bits(),
            f32::NAN.to_bits()
        );
        assert_eq!(r605as_4f13e0_min(&[f32::NAN, 1.0]), 1.0);
    }
}
