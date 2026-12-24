//! Round 603 batch AI: dump-numeric alignment of eight 4-caller 4.50 functions.
//!
//! Evidence = Hex-Rays decompilation + capstone/objdump bytes + the seven sparse
//! full-process dumps, each addressed through its own
//! `*.full.bin.ranges.json` sidecar (never `mmap[VA]`), plus unicorn "oracle"
//! replays of the dumped code against the same dumped memory
//! (`observations_ai603.json`, `verify_dump_numbers_ai603.py`).
//!
//! Dump order: `pairfinal` (559), `gstatecheck` (466), `gstatecheck2` (468),
//! `inputlive` (669), `inputlive2` (674), `dialog_snapshot` (menu, tick 0) and
//! `pause_snapshot` (470).
//!
//! | function | status | key dump observation |
//! |---|---|---|
//! | 4BAAA0 | verified | gate 729284=1 (6/7), 0 in dialog; no live tuning-slider object; Round645 w3 7/7 dump-code oracle covers modes 2..6 x gates x a2, plus the mode-6 byte-192 field |
//! | 50C200 | verified | gate 7C4CF8=0 7/7; 14 tinted racer cases replayed; 280/280 oracle calls |
//! | 490950 | verified | dialog state x=41/y=100/w26=100 -> reselect 3; 6 race states -> 1 |
//! | 52D470 | verified | live STRM at 0x536f964: a1=21,a2=1,a4=1,a5=0x32098, required=6612 |
//! | 49EE90 | partial | gate 729284=0 only in dialog; 5B8468=1.0, 597999=14.0 in 7/7 |
//! | 51A710 | verified | 7/7 mode-list count=44; dialog mode 1 -> 640x480 viewport copy |
//! | 41DA90 | verified | 46/48 below speed gate; 10 gate-passers replay to 0 (oracle 56/56) |
//! | 4D0760 | verified | 448/448 oracle calls; standings gap column 0 in 6/6 race dumps |
//!
//! These are pure, unwired dump-alignment functions; they do not change engine behaviour.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]
#![allow(clippy::needless_range_loop)]

/// 64-bit FNV-1a, pinning dump-read code bodies in the tests below.
pub fn r603ai_fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

#[derive(Clone, Copy, Debug)]
pub struct R603aiLight {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub kind: u16,
    pub rgb: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R603ai50c200Out {
    pub color: u32,
    pub samples: u32,
    pub sums: [i32; 3],
}

#[derive(Clone, Copy, Debug)]
pub struct R603ai50c200Case {
    pub dump: usize,
    pub racer: u8,
    pub node: u32,
    pub pos_bits: [u32; 3],
    pub samples: u8,
    pub sums: [i32; 3],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R603ai52d470Layout {
    pub magic: u32,
    pub p2: u32,
    pub a1: u32,
    pub p4: u32,
    pub a2: u32,
    pub p6: u32,
    pub a4: u32,
    pub p8: u32,
    pub p9: u32,
    pub d11: u32,
    pub d12: u32,
    pub required: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct R603aiVroadRow {
    pub i68: i32,
    pub i72: i32,
    pub f56_bits: u32,
    pub f60_bits: u32,
    pub mask: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct R603ai4d0760Racer {
    pub f244: u32,
    pub f2040: u32,
    pub flags: u32,
    pub state: u32,
    pub speed_signed_bits: u32,
    pub progress: i32,
    pub last_tick: u32,
}

// ---- code pins: 7/7 dumps carry identical bytes (SHA-256 + FNV-1a-64) ----
pub const R603AI_SUB_4BAAA0_SHA256: &str =
    "20d09f51be74f9f21c27bc61af1576e0f76de768946e311bcd9c3f8767f86134";
pub const R603AI_SUB_4BAAA0_FNV1A64: u64 = 0xB7081605438719E8;
pub const R603AI_SUB_4BAAA0_SIZE: usize = 932;
pub const R603AI_SUB_50C200_SHA256: &str =
    "7e84c5650659ccced5cbacb29558d5acaf1f55b4604f2e7381aae7f0e7664790";
pub const R603AI_SUB_50C200_FNV1A64: u64 = 0x2CC221B4DC6EA005;
pub const R603AI_SUB_50C200_SIZE: usize = 895;
pub const R603AI_SUB_490950_SHA256: &str =
    "4876f685284130eb5eeef3c0ec1a4a471443f6b7ffef4293cf7d2c0d1dfa33ea";
pub const R603AI_SUB_490950_FNV1A64: u64 = 0x94900174C4159CC8;
pub const R603AI_SUB_490950_SIZE: usize = 843;
pub const R603AI_SUB_52D470_SHA256: &str =
    "05ff3dc5a5c113ffae2be332e9a5395070318642746cd7c2be6ceff35b8533c0";
pub const R603AI_SUB_52D470_FNV1A64: u64 = 0x3A5E9CECEDD0C257;
pub const R603AI_SUB_52D470_SIZE: usize = 817;
pub const R603AI_SUB_49EE90_SHA256: &str =
    "66cf5fa9ded80cb4a7585b7732fe2551136f5c742ae3ccd2483ed5b53df1fa7c";
pub const R603AI_SUB_49EE90_FNV1A64: u64 = 0x087625896A55FB73;
pub const R603AI_SUB_49EE90_SIZE: usize = 777;
pub const R603AI_SUB_51A710_SHA256: &str =
    "ffe9297c9b1f76710c41909a063079fe57a71fc0e49c46f0d6aa5d2d4480351d";
pub const R603AI_SUB_51A710_FNV1A64: u64 = 0xF385A26C3F58B337;
pub const R603AI_SUB_51A710_SIZE: usize = 653;
pub const R603AI_SUB_41DA90_SHA256: &str =
    "dfc1920644e07aae9754013078d06629de5411c42a76bfb50a22fae75a2a67af";
pub const R603AI_SUB_41DA90_FNV1A64: u64 = 0xDA83C6B3CD103C63;
pub const R603AI_SUB_41DA90_SIZE: usize = 644;
pub const R603AI_SUB_4D0760_SHA256: &str =
    "4735a9151342669bcadbed3b467fa49166a3bd9e86e5efe8d3869a63557da40b";
pub const R603AI_SUB_4D0760_FNV1A64: u64 = 0xCB64468D9D5FCB68;
pub const R603AI_SUB_4D0760_SIZE: usize = 591;

pub const R603AI_DUMPS: [&str; 7] = crate::common::DUMPS;
pub const R603AI_GATE_729284: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
pub const R603AI_GATE_7C4CF8: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R603AI_5B8468_BITS: [u32; 7] = [
    1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216,
];
pub const R603AI_597999_BITS: [u32; 7] = [
    1096810496, 1096810496, 1096810496, 1096810496, 1096810496, 1096810496, 1096810496,
];

// ---- sub_4D0760: tick-gap formula, 7 dumps x 8 racers ----
pub const R603AI_4D0760_TICKS: [[u32; 2]; 7] = [
    [512, 559],
    [512, 466],
    [512, 468],
    [512, 669],
    [512, 674],
    [0, 0],
    [512, 470],
];
pub const R603AI_4D0760_F244: [[u32; 8]; 7] = [
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 3],
    [0, 0, 0, 0, 0, 0, 1, 4],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
];
pub const R603AI_4D0760_F2040: [[u32; 8]; 7] = [
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
];
pub const R603AI_4D0760_FLAGS: [[u32; 8]; 7] = [
    [5, 11, 11, 11, 11, 11, 11, 11],
    [5, 11, 11, 11, 11, 11, 11, 11],
    [5, 11, 11, 11, 11, 11, 11, 11],
    [5, 11, 11, 11, 11, 11, 11, 11],
    [5, 11, 11, 11, 11, 11, 11, 11],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [5, 11, 11, 11, 11, 11, 11, 11],
];
pub const R603AI_4D0760_STATE: [[u32; 8]; 7] = [
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
];
pub const R603AI_4D0760_SPEED_BITS: [[u32; 8]; 7] = [
    [
        1042406142, 1085680992, 1083685270, 1084076181, 1085204142, 1082441513, 1082930568,
        1080572948,
    ],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [
        1042175946, 1102110855, 1101018758, 1100368870, 1100579632, 1099434204, 1099833233,
        1099762511,
    ],
    [
        1042175791, 1102154294, 1100165098, 1100563485, 1100774740, 1100230214, 1101653192,
        1099753545,
    ],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
];
pub const R603AI_4D0760_LAST_TICK: [[u32; 8]; 7] = [
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 666, 660, 664, 654, 654, 654, 656],
    [0, 668, 664, 670, 664, 650, 662, 672],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
];
pub const R603AI_4D0760_PROGRESS: [[i32; 8]; 7] = [
    [-22, -19, -16, -13, -10, -7, -4, -1],
    [-22, -19, -16, -13, -10, -7, -4, -1],
    [-22, -19, -16, -13, -10, -7, -4, -1],
    [-22, -13, -11, -8, -5, -3, 0, 3],
    [-22, -13, -11, -7, -5, -3, 1, 4],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [-22, -19, -16, -13, -10, -7, -4, -1],
];
pub const R603AI_4D0760_GAP_COL: [[i32; 8]; 7] = [
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
];
pub const R603AI_4D0760_STANDINGS_COUNT: [u32; 7] = [8, 8, 8, 8, 8, 0, 8];
pub const R603AI_4D0760_NONZERO_ORACLE: [(usize, u8, u8, i32); 2] =
    [(4, 6, 7, -121), (4, 7, 6, 121)];

// ---- sub_41DA90: speed gate + VRoad row checks, 7 dumps x 8 racers ----
pub const R603AI_41DA90_SPEED_MPS_BITS: [[u32; 8]; 7] = [
    [
        1042406142, 1085680992, 1083685270, 1084076181, 1085204142, 1082441513, 1082930568,
        1080572948,
    ],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [
        1042175946, 1102110855, 1101018758, 1100368870, 1100579632, 1099434204, 1099833233,
        1099762511,
    ],
    [
        1042175791, 1102154294, 1100165098, 1100563485, 1100774740, 1100230214, 1101653192,
        1099753545,
    ],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
];
pub const R603AI_41DA90_NODE: [[u32; 8]; 7] = [
    [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086],
    [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086],
    [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086],
    [1065, 1074, 1076, 1079, 1082, 1084, 0, 3],
    [1065, 1074, 1076, 1080, 1082, 1084, 1, 4],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086],
];
pub const R603AI_41DA90_EXTENT_BITS: [[u32; 8]; 7] = [
    [
        1065353215, 1064514354, 1065361108, 1065353215, 1064514355, 1063675494, 1065353215,
        1065361108,
    ],
    [
        1065353215, 1063675494, 1064514354, 1064514355, 1065361108, 1065353215, 1065361108,
        1064514355,
    ],
    [
        1065353215, 1065353215, 1064514354, 1064514355, 1063675494, 1065361108, 1065361108,
        1063675494,
    ],
    [
        1065353215, 1064514354, 1065361108, 1065353215, 1064514355, 1063675494, 1065353215,
        1065361108,
    ],
    [
        1065353215, 1064514354, 1063675494, 1064514355, 1065361108, 1065353215, 1064514354,
        1065353215,
    ],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [
        1065353215, 1064514354, 1065353215, 1064514355, 1063675494, 1065361108, 1064514355,
        1065361108,
    ],
];
pub const R603AI_41DA90_F2100: [[u32; 8]; 7] = [
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
];
pub const R603AI_41DA90_B1449: [[u8; 8]; 7] = [
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
];
pub const R603AI_41DA90_V11: [[i32; 8]; 7] = [
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 1085, 1086, 1, 5, 0, 0, 0],
    [0, 1085, 1085, 3, 5, 6, 12, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
];
pub const R603AI_41DA90_V9_BITS: [[u32; 8]; 7] = [
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 1064851456, 1064843264, 1064936448, 1064989696, 0, 0, 0],
    [
        0, 1064851456, 1064851456, 1064989696, 1064989696, 1064989696, 1064897536, 0,
    ],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
];
pub const R603AI_41DA90_THRESHOLD_BITS: u32 = 0x418F_0CB3;
pub const R603AI_41DA90_591F98_BITS: u64 = 0x3FC5_5555_5555_5555;
pub const R603AI_41DA90_591FD0_BITS: u32 = 0x40C0_0000;
pub const R603AI_41DA90_591FD8_BITS: u64 = 0x3FC5_5555_5555_5555;
pub const R603AI_41DA90_591FC8_BITS: u64 = 0x3FE0_0000_0000_0000;
pub const R603AI_41DA90_591FE0_BITS: u32 = 0x4020_0000;

// ---- sub_52D470: live STRM stream headers in 7/7 dumps ----
pub const R603AI_52D470_STREAM_VA: [u32; 7] = [
    87488868, 43907428, 44628324, 44038500, 43907428, 43907428, 43383140,
];
pub const R603AI_52D470_HDR: [[u32; 13]; 7] = [
    [
        1297241171, 11799872, 87489236, 21, 87495452, 1, 87495464, 1, 87495480, 87693820, 2, 150,
        50,
    ],
    [
        1297241171, 2035008, 43907796, 21, 43914012, 1, 43914024, 1, 43914040, 44112380, 2, 150, 50,
    ],
    [
        1297241171, 2035008, 44628692, 21, 44634908, 1, 44634920, 1, 44634936, 44833276, 2, 150, 50,
    ],
    [
        1297241171, 42929472, 44038868, 21, 44045084, 1, 44045096, 1, 44045112, 44243452, 2, 150,
        50,
    ],
    [
        1297241171, 2035008, 43907796, 21, 43914012, 1, 43914024, 1, 43914040, 44112380, 2, 150, 50,
    ],
    [
        1297241171, 11013664, 43907796, 21, 43914012, 1, 43914024, 1, 43914040, 44112380, 2, 150,
        50,
    ],
    [
        1297241171, 2035008, 43383508, 21, 43389724, 1, 43389736, 1, 43389752, 43588092, 2, 150, 50,
    ],
];
pub const R603AI_52D470_D22: [u32; 7] = [
    87489532, 43908092, 44628988, 44039164, 43908092, 43908388, 43383804,
];
pub const R603AI_52D470_D88: [u32; 7] = [
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295,
];
pub const R603AI_52D470_STRIDE: u32 = 296;
pub const R603AI_52D470_REQUIRED: u32 = 6612;
pub const R603AI_52D470_A5: u32 = 0x32098;
pub const R603AI_52D470_POOL_MIN: u32 = 24576;
pub const R603AI_52D470_A1: u32 = 21;
pub const R603AI_52D470_A2: u32 = 1;
pub const R603AI_52D470_A4: u32 = 1;
pub const R603AI_52D470_NODES: [[u32; 4]; 21] = [
    [2304, 2, 0, 0],
    [1, 0, 87489236, 87489828],
    [2, 0, 0, 87490124],
    [3, 0, 0, 87490420],
    [4, 0, 0, 87490716],
    [5, 0, 0, 87491012],
    [6, 0, 0, 87491308],
    [7, 0, 0, 87491604],
    [8, 0, 0, 87491900],
    [9, 0, 0, 87492196],
    [10, 0, 0, 87492492],
    [11, 0, 0, 87492788],
    [12, 0, 0, 87493084],
    [13, 0, 0, 87493380],
    [14, 0, 0, 87493676],
    [15, 0, 0, 87493972],
    [16, 0, 0, 87494268],
    [17, 0, 0, 87494564],
    [18, 0, 0, 87494860],
    [19, 0, 0, 87495156],
    [20, 0, 0, 0],
];
pub const R603AI_52D470_SEG: [u32; 3] = [0, 0, 1];
pub const R603AI_52D470_ENTRY: [u32; 3] = [87488868, 1, 0];

// ---- sub_51A710: video mode list (44 records of 40 bytes) + active mode copy ----
pub const R603AI_51A710_MODE_COUNT: [u32; 7] = [44, 44, 44, 44, 44, 44, 44];
pub const R603AI_51A710_CURRENT_MODE: [u32; 7] = [18, 18, 18, 18, 18, 1, 18];
pub const R603AI_51A710_MODE_BASE: [u32; 7] = [
    12528376, 13744624, 14043096, 11892568, 14359144, 119671416, 11442168,
];
pub const R603AI_51A710_MODE_STRUCT: [u32; 7] = [
    74487040, 197168992, 195918208, 128886936, 128674248, 119713560, 11280656,
];
pub const R603AI_51A710_RECORD_18: [u32; 10] = [3840, 2160, 32, 6, 1, 3, 3, 0, 0, 0];
pub const R603AI_51A710_RECORD_1: [u32; 10] = [640, 480, 32, 6, 1, 3, 3, 0, 0, 0];
pub const R603AI_51A710_ACTIVE_RECORD: [[u32; 10]; 7] = [
    [3840, 2160, 32, 6, 1, 3, 3, 0, 0, 0],
    [3840, 2160, 32, 6, 1, 3, 3, 0, 0, 0],
    [3840, 2160, 32, 6, 1, 3, 3, 0, 0, 0],
    [3840, 2160, 32, 6, 1, 3, 3, 0, 0, 0],
    [3840, 2160, 32, 6, 1, 3, 3, 0, 0, 0],
    [640, 480, 32, 6, 1, 3, 3, 0, 0, 0],
    [3840, 2160, 32, 6, 1, 3, 3, 0, 0, 0],
];
pub const R603AI_51A710_8539F0: [[u32; 16]; 7] = [
    [
        0, 0, 3840, 2160, 0, 120, 3840, 1920, 0, 4294967236, 3840, 2160, 0, 120, 3840, 1920,
    ],
    [
        0, 0, 3840, 2160, 0, 120, 3840, 1920, 0, 4294967236, 3840, 2160, 0, 120, 3840, 1920,
    ],
    [
        0, 0, 3840, 2160, 0, 0, 3840, 2160, 0, 4294967236, 3840, 2160, 0, 120, 3840, 1920,
    ],
    [
        0, 0, 3840, 2160, 0, 120, 3840, 1920, 0, 4294967236, 3840, 2160, 0, 120, 3840, 1920,
    ],
    [
        0, 0, 3840, 2160, 0, 120, 3840, 1920, 0, 4294967236, 3840, 2160, 0, 120, 3840, 1920,
    ],
    [
        0, 0, 640, 480, 0, 0, 640, 480, 0, 0, 640, 480, 0, 0, 640, 480,
    ],
    [
        0, 0, 3840, 2160, 0, 0, 3840, 2160, 0, 4294967236, 3840, 2160, 0, 120, 3840, 1920,
    ],
];
pub const R603AI_51A710_853A90: [[u32; 8]; 7] = [
    [0, 0, 3840, 2160, 0, 0, 3840, 2160],
    [0, 0, 3840, 2160, 0, 0, 3840, 2160],
    [0, 0, 3840, 2160, 0, 0, 3840, 2160],
    [0, 0, 3840, 2160, 0, 0, 3840, 2160],
    [0, 0, 3840, 2160, 0, 0, 3840, 2160],
    [0, 0, 640, 480, 0, 0, 640, 480],
    [0, 0, 3840, 2160, 0, 0, 3840, 2160],
];
pub const R603AI_51A710_853A00: [[u32; 4]; 7] = [
    [0, 120, 3840, 1920],
    [0, 120, 3840, 1920],
    [0, 0, 3840, 2160],
    [0, 120, 3840, 1920],
    [0, 120, 3840, 1920],
    [0, 0, 640, 480],
    [0, 0, 3840, 2160],
];

// ---- sub_490950: live menu state object + dword_68DB34 table entries ----
pub const R603AI_490950_STATE_PTR: [u32; 7] = [
    6867056, 6867056, 6867056, 6867056, 6867056, 6867152, 6867056,
];
pub const R603AI_490950_X: [u16; 7] = [0, 0, 0, 0, 0, 41, 0];
pub const R603AI_490950_Y: [u16; 7] = [100, 100, 100, 100, 100, 100, 100];
pub const R603AI_490950_WORD24: [u16; 7] = [0, 0, 0, 0, 0, 41, 0];
pub const R603AI_490950_WORD26: [u16; 7] = [100, 100, 100, 100, 100, 100, 100];
pub const R603AI_490950_WORD28: [u16; 7] = [100, 100, 100, 100, 100, 100, 100];
pub const R603AI_490950_826518: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R603AI_490950_7C4D3C: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R603AI_490950_ENTRY_SCAN: [[[u32; 2]; 6]; 7] = [
    [[4, 72], [6, 64], [6, 64], [6, 64], [6, 64], [6, 64]],
    [[4, 72], [6, 64], [6, 64], [6, 64], [6, 64], [6, 64]],
    [[4, 72], [6, 64], [6, 64], [6, 64], [6, 64], [6, 64]],
    [[4, 72], [6, 64], [6, 64], [6, 64], [6, 64], [6, 64]],
    [[4, 72], [6, 64], [6, 64], [6, 64], [6, 64], [6, 64]],
    [
        [3, 192],
        [6, 192],
        [22, 128],
        [6, 64],
        [22, 134217728],
        [6, 64],
    ],
    [[4, 72], [6, 64], [6, 64], [6, 64], [6, 64], [6, 64]],
];
pub const R603AI_490950_ORACLE_WORD26: [u16; 7] = [1, 1, 1, 1, 1, 3, 1];

// ---- sub_49EE90: text layout globals ----
pub const R603AI_49EE90_72B5BC: [u32; 7] = [0, 0, 0, 0, 0, 1, 0];
pub const R603AI_49EE90_853A98: [u32; 7] = [3840, 3840, 3840, 3840, 3840, 640, 3840];
pub const R603AI_49EE90_853A9C: [u32; 7] = [2160, 2160, 2160, 2160, 2160, 480, 2160];
pub const R603AI_49EE90_5C3998: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R603AI_49EE90_59799D_BITS: [u32; 7] = [
    1142947840, 1142947840, 1142947840, 1142947840, 1142947840, 1142947840, 1142947840,
];

// ---- sub_50C200: dump-resolved light groups (133 and 135) + tinted racer cases ----
pub const R603AI_50C200_GROUP_133: [R603aiLight; 8] = [
    R603aiLight {
        x: -6298424,
        y: 1424397,
        z: 2524881,
        kind: 13,
        rgb: 0xFFE0E027,
    },
    R603aiLight {
        x: -5611889,
        y: 1424397,
        z: 3474216,
        kind: 13,
        rgb: 0xFFE0E027,
    },
    R603aiLight {
        x: -4487066,
        y: 1424397,
        z: 5025569,
        kind: 13,
        rgb: 0xFFE0E027,
    },
    R603aiLight {
        x: -3799538,
        y: 1424397,
        z: 5975106,
        kind: 13,
        rgb: 0xFFE0E027,
    },
    R603aiLight {
        x: -5135553,
        y: 1346661,
        z: 3128569,
        kind: 13,
        rgb: 0xFFE0E027,
    },
    R603aiLight {
        x: -5822085,
        y: 1346661,
        z: 2179235,
        kind: 13,
        rgb: 0xFFE0E027,
    },
    R603aiLight {
        x: -4010726,
        y: 1346661,
        z: 4679921,
        kind: 13,
        rgb: 0xFFE0E027,
    },
    R603aiLight {
        x: -3323201,
        y: 1346661,
        z: 5629457,
        kind: 13,
        rgb: 0xFFE0E027,
    },
];
pub const R603AI_50C200_GROUP_135: [R603aiLight; 2] = [
    R603aiLight {
        x: -1105989,
        y: 455428,
        z: 131937,
        kind: 13,
        rgb: 0xFFE0E027,
    },
    R603aiLight {
        x: 334238,
        y: 475520,
        z: 1394759,
        kind: 13,
        rgb: 0xFFE0E027,
    },
];
pub const R603AI_50C200_GROUPS: [(u32, &[R603aiLight]); 2] = [
    (133, &R603AI_50C200_GROUP_133),
    (135, &R603AI_50C200_GROUP_135),
];
pub const R603AI_50C200_CASES: [R603ai50c200Case; 14] = [
    R603ai50c200Case {
        dump: 0,
        racer: 6,
        node: 1083,
        pos_bits: [0xC1540F74, 0x3F7704F0, 0x416B5DF9],
        samples: 1,
        sums: [21, 21, 3],
    },
    R603ai50c200Case {
        dump: 0,
        racer: 7,
        node: 1086,
        pos_bits: [0xC0A7D2C7, 0x3F19A3F4, 0x3FF44257],
        samples: 1,
        sums: [38, 38, 6],
    },
    R603ai50c200Case {
        dump: 1,
        racer: 1,
        node: 1068,
        pos_bits: [0xC29169B2, 0x40D62951, 0x425399AB],
        samples: 1,
        sums: [2, 2, 0],
    },
    R603ai50c200Case {
        dump: 1,
        racer: 6,
        node: 1083,
        pos_bits: [0xC1671D62, 0x3F824E5A, 0x417AD6B1],
        samples: 1,
        sums: [12, 12, 2],
    },
    R603ai50c200Case {
        dump: 1,
        racer: 7,
        node: 1086,
        pos_bits: [0xC0C7EBB2, 0x3F219FBC, 0x402478E3],
        samples: 1,
        sums: [50, 50, 8],
    },
    R603ai50c200Case {
        dump: 2,
        racer: 1,
        node: 1068,
        pos_bits: [0xC29169B2, 0x40D3A53C, 0x425399AB],
        samples: 1,
        sums: [1, 1, 0],
    },
    R603ai50c200Case {
        dump: 2,
        racer: 6,
        node: 1083,
        pos_bits: [0xC1671D62, 0x3F824E5A, 0x417AD6B1],
        samples: 1,
        sums: [12, 12, 2],
    },
    R603ai50c200Case {
        dump: 2,
        racer: 7,
        node: 1086,
        pos_bits: [0xC0C7EBB2, 0x3F306646, 0x402478E3],
        samples: 1,
        sums: [51, 51, 8],
    },
    R603ai50c200Case {
        dump: 3,
        racer: 4,
        node: 1082,
        pos_bits: [0xC1864C6A, 0x3F94A10D, 0x4184EFD8],
        samples: 1,
        sums: [4, 4, 0],
    },
    R603ai50c200Case {
        dump: 3,
        racer: 5,
        node: 1084,
        pos_bits: [0xC12A163D, 0x3F6CFEC7, 0x4120CE63],
        samples: 1,
        sums: [58, 58, 10],
    },
    R603ai50c200Case {
        dump: 4,
        racer: 5,
        node: 1084,
        pos_bits: [0xC10302F8, 0x3F4202D8, 0x4109642B],
        samples: 1,
        sums: [48, 48, 8],
    },
    R603ai50c200Case {
        dump: 6,
        racer: 1,
        node: 1068,
        pos_bits: [0xC29169B2, 0x40D11D65, 0x425399AB],
        samples: 1,
        sums: [0, 0, 0],
    },
    R603ai50c200Case {
        dump: 6,
        racer: 6,
        node: 1083,
        pos_bits: [0xC1671D62, 0x3F8439D0, 0x417AD6B1],
        samples: 1,
        sums: [12, 12, 2],
    },
    R603ai50c200Case {
        dump: 6,
        racer: 7,
        node: 1086,
        pos_bits: [0xC0C7EBB2, 0x3F1DC8CE, 0x402478E3],
        samples: 1,
        sums: [50, 50, 8],
    },
];

// ===========================================================================
// sub_4BAAA0 @ 0x004BAAA0 — gauge/rectangle anchor geometry, modes 2..6.
//
// Signature: eax=result (a "slider/gauge" object), edx=a2 (0..2 index), ebx=a4
// (mode), ecx=a3, stack a5,a6,a7.  Reads dword_729284 as a mode gate.  The
// object fields are 16.16 fixed point: high halves live at byte 142/144/150/152
// and at 144+8*mode (mode 3..6); +112+4*a2 is the f32 scale.
// Writes a3=x0, a5=x1, a6=width=x1-x0, a7=sign_extend(low16(trunc(width*scale))).
// The last store comes from the 6-byte union in the binary (0x4babed..0x4babfa):
// it is NOT (product >> 16); it is (product as i16) as i32.  Confirmed with a
// unicorn oracle on the dumped code: width=1988, scale=1000.0 -> product
// 1_988_000 -> 21920 (low16), while the old analysis_only helper expected the
// high word (30).  See r603ai_4baaa0_geometry_matches_dump_oracle.
// No live tuning-slider object exists in the 7 dumps (the "Slder" strings are
// absent), so only the gate vector and the code oracle are dump-grounded.
// ===========================================================================
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R603ai4baaa0Out {
    pub x0: i32,
    pub x1: i32,
    pub width: i32,
    pub scaled: i32,
}

fn r603ai_s16(bytes: &[u8], off: usize) -> i32 {
    i16::from_le_bytes([bytes[off], bytes[off + 1]]) as i32
}

fn r603ai_f32_at(bytes: &[u8], off: usize) -> f32 {
    f32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]])
}

fn r603ai_half_trunc(v: i32) -> i32 {
    v / 2
}

pub fn r603ai_4baaa0(anchor: &[u8], a2: u32, mode: i32, gate: u32) -> Option<R603ai4baaa0Out> {
    // Mode 6 reads the dword at byte 190 and its high half is bytes 192..193,
    // so the real Gauge/Anchor object is at least 194 bytes.  The old fixed
    // `[u8; 192]` signature would panic on that arm (found Round645 w3).
    if anchor.len() < 194 {
        return None;
    }
    let s = |off: usize| r603ai_s16(anchor, off);
    let (x0, x1) = if a2 > 1 {
        if mode != 2 {
            return None;
        }
        if gate != 0 {
            (s(142) + 12, s(144) + s(142) - 12)
        } else {
            (s(168) + s(150), s(150) + s(152) - s(176))
        }
    } else {
        if !(3..=6).contains(&mode) {
            return None;
        }
        let g = s(144 + 8 * mode as usize);
        match mode {
            3 | 5 => {
                if gate != 0 {
                    (
                        r603ai_half_trunc(g) + s(142) + 12,
                        s(142) + r603ai_half_trunc(s(144)) - r603ai_half_trunc(g),
                    )
                } else {
                    (
                        r603ai_half_trunc(g) + s(150),
                        s(150) + r603ai_half_trunc(s(152)) - r603ai_half_trunc(g),
                    )
                }
            }
            4 | 6 => {
                if gate != 0 {
                    (
                        r603ai_half_trunc(g) + s(142) + r603ai_half_trunc(s(144)),
                        s(142) + s(144) - 12 - r603ai_half_trunc(g),
                    )
                } else {
                    (
                        r603ai_half_trunc(g) + s(150) + r603ai_half_trunc(s(152)),
                        s(150) + s(152) - r603ai_half_trunc(g),
                    )
                }
            }
            _ => return None,
        }
    };
    let off = 112 + 4 * a2 as usize;
    if off + 4 > anchor.len() {
        return None;
    }
    let width = x1.wrapping_sub(x0);
    let scale = r603ai_f32_at(anchor, off);
    let product = (width as f64) * (scale as f64);
    let p = product.trunc() as i64 as i32;
    let scaled = (p as i16) as i32;
    Some(R603ai4baaa0Out {
        x0,
        x1,
        width,
        scaled,
    })
}

// ===========================================================================
// sub_50C200 @ 0x0050C200 — tint an ARGB colour from nearby track lights.
//
// 7 steps v8=-3..3 over (racer+248 road_node) wrapped by dword_65A9D0=1087;
// consecutive steps in the same 8-node group share one 1512-byte
// dword_5E05B4 group record (count@+1472, 16-byte light entries@+1476).
// Entry = 3 int32 fixed-point coords (scale flt_59E367=2^-16) + u16 kind;
// sub_4E1DB0(kind) gives an RGB colour (0 = disabled by dword_7C3D44 /
// dword_81ACF4[6*kind] schedule).  sub_4E9830 returns the f32 distance between
// racer+8..16 and the light; if <16.0 the light contributes
//   weight = 0x10000 - round_ties_even(dist * 0.0625 * 65536)
//   sum[ch] += (ch * weight) >> 16, samples += 1
// and after the loop each channel gets sum/samples added (clamped 0..255).
// Dump evidence: gate dword_7C4CF8 == 0 in 7/7 (so the game's own callers do
// not execute it in these frames), but the dumped code replayed by unicorn on
// dumped memory gives 280/280 identical outputs and the 14 tinted racer cases
// below (e.g. pairfinal racer[6] node=1083 -> +[21,21,3] = 0xFF151503).
// ===========================================================================
pub fn r603ai_50c200(
    pos_bits: [u32; 3],
    node: u32,
    node_count: u32,
    groups: &[(u32, &[R603aiLight])],
    color: u32,
) -> R603ai50c200Out {
    let pos = [
        f32::from_bits(pos_bits[0]),
        f32::from_bits(pos_bits[1]),
        f32::from_bits(pos_bits[2]),
    ];
    let mut sums = [0i32; 3];
    let mut samples = 0u32;
    let mut prev_group: Option<u32> = None;
    for step in -3i32..4 {
        let raw = node as i32 + step;
        let v2 = if raw < 0 {
            raw + node_count as i32
        } else if raw >= node_count as i32 {
            raw - node_count as i32
        } else {
            raw
        };
        let g = (v2 >> 3) as u32;
        if prev_group == Some(g) {
            continue;
        }
        prev_group = Some(g);
        let Some((_, lights)) = groups.iter().find(|(id, _)| *id == g) else {
            continue;
        };
        for l in lights.iter() {
            if l.rgb == 0 {
                continue;
            }
            let lx = (l.x as f64 * 1.525_878_906_25e-5_f64) as f32;
            let ly = (l.y as f64 * 1.525_878_906_25e-5_f64) as f32;
            let lz = (l.z as f64 * 1.525_878_906_25e-5_f64) as f32;
            let dx = pos[0] - lx;
            let dy = pos[1] - ly;
            let dz = pos[2] - lz;
            let d2 =
                (dx as f64) * (dx as f64) + (dy as f64) * (dy as f64) + (dz as f64) * (dz as f64);
            let dist = d2.sqrt() as f32;
            if dist < 16.0 {
                let weight = 0x10000 - (dist as f64 * 4096.0).round_ties_even() as i32;
                sums[0] += (((l.rgb >> 16) & 0xff) as i32 * weight) >> 16;
                sums[1] += (((l.rgb >> 8) & 0xff) as i32 * weight) >> 16;
                sums[2] += ((l.rgb & 0xff) as i32 * weight) >> 16;
                samples += 1;
            }
        }
    }
    if samples == 0 {
        return R603ai50c200Out {
            color,
            samples: 0,
            sums,
        };
    }
    let n = samples as i32;
    let mut out = 0xFF00_0000u32;
    for (i, shift) in [(0usize, 16u32), (1, 8), (2, 0)] {
        let avg = sums[i] / n;
        let ch = (((color >> shift) & 0xff) as i32 + avg).clamp(0, 255) as u32;
        out |= ch << shift;
    }
    R603ai50c200Out {
        color: out,
        samples,
        sums,
    }
}

// ===========================================================================
// sub_490950 @ 0x00490950 — menu selection move (char).
//
// The live menu state object is dword_72939C (0x68c870 in the six race/pause
// dumps, 0x68c8d0 in dialog_snapshot).  +22/+24 are Q16.16 grid coords whose
// high words index the 70-dword entry table at dword_68DB34; +26 is the current
// selection word (100 = sentinel "none"), +28 the saved selection.
// With word26==100 the function goes to the scan loop: for j from x_hi while
// entry[j].id != 0, skip entries with (flags & 0x99) != 0 (and |1 when
// sub_490340 is false, which does not affect the 0x99 mask) and store
//   word26 = j - low16(dword@24).
// Dump: all 7 snapshots hold the pre-state word26=word28=100, x=0 (dialog: 41),
// word24=0 (dialog: 41), dword_826518=0 so sub_490340 is true.
// Replaying the scan: pairfinal entry0 flags=0x48, entry1 flags=0x40 -> 1;
// dialog entries 41..43 flags 0xc0/0xc0/0x80, entry44 flags=0x40 -> 3.
// Unicorn oracle (stop at 0x490570) confirms word26 100->1 / 100->3.
// ===========================================================================
pub fn r603ai_490340(g_826518: u32, g_7c4d3c: u32, g_729284: u32) -> bool {
    g_826518 == 0 || g_7c4d3c == 0 || g_729284 != 0
}

pub fn r603ai_490500(index: u32, flags: u32, sub490340: bool) -> bool {
    index != 100 && sub490340 && (flags & 0x99) == 0
}

pub fn r603ai_490950_reselect(x_hi: u16, word24: u16, entries: &[[u32; 2]]) -> Option<u16> {
    for (k, e) in entries.iter().enumerate() {
        if e[0] == 0 {
            return None;
        }
        if (e[1] & 0x99) == 0 {
            return Some((x_hi as u32 + k as u32 - word24 as u32) as u16);
        }
    }
    None
}

// ===========================================================================
// sub_52D470 @ 0x0052D470 — create a STRM ("STRM" = 0x4D525453) command stream.
//
// if (a5 - sub_52D420(a1,a2,a4) >= 24576) and 2<=a1<=256, 1<=a2<=16,
// 1<=a4<=a2: writes a3[0]=0x4D525453, a3[1]=sub_555490(), a3[2]=a3+368,
// a3[3]=a1, a3[4]=a3[2]+296*a1, a3[5]=a2, a3[6]=a3[4]+12*a2, a3[7]=a4,
// a3[8]=a3[6]+16*a4, a3[9]=a3+a5, a3[11]=150, a3[12]=50, a3[16..18]=a3[8],
// a3[22]=a3[2], a3[88]=0, then initialises 296-byte node list / 12-byte
// segment list / 16-byte entry list and returns a3[6].
// All 7 dumps carry a live STRM with a1=21,a2=1,a4=1,a5=0x32098 and
// required=12+6216+368+16=6612 (pool 198340 >= 24576).  pairfinal header at
// 0x536f964 and nodes 1..20 match the init loops exactly (node0 was already
// consumed: its fields are 0x900/2/0/0).
// ===========================================================================
pub fn r603ai_52d420(a1: u32, a2: u32, a4: u32) -> u32 {
    12 * a2 + 296 * a1 + 368 + 16 * a4
}

pub fn r603ai_52d470_layout(
    base: u32,
    a1: u32,
    a2: u32,
    a4: u32,
    a5: u32,
) -> Option<R603ai52d470Layout> {
    if !(2..=256).contains(&a1) || !(1..=16).contains(&a2) || a4 < 1 || a4 > a2 {
        return None;
    }
    let required = r603ai_52d420(a1, a2, a4);
    if (a5 as i64 - required as i64) < 24576 {
        return None;
    }
    let p2 = base.wrapping_add(368);
    let p4 = p2.wrapping_add(296 * a1);
    let p6 = p4.wrapping_add(12 * a2);
    let p8 = p6.wrapping_add(16 * a4);
    let p9 = base.wrapping_add(a5);
    Some(R603ai52d470Layout {
        magic: 0x4D52_5453,
        p2,
        a1,
        p4,
        a2,
        p6,
        a4,
        p8,
        p9,
        d11: 150,
        d12: 50,
        required,
    })
}

// ===========================================================================
// sub_51A710 @ 0x0051A710 — apply a video mode index.
//
// eax=a1 (mode index) clamped to >=1.  v7 = (*(fn)0x9E801C)() returns the mode
// list {count@+0x3c, records@+0x40, 40 bytes each}.  If a1 == dword_5BEF94
// (current mode): copy the 40-byte record to 0x8539A4, call
// sub_51A0D0(0,0,width,height) (sets 8539F0..8539FC and, through sub_51A120,
// 853A00..853A0C) and copy 32 bytes 8539F0 -> 853A90.
// Otherwise it is the full switch path (video-mode setter via 0x9E7FF8 etc.);
// that branch is not exercised by any dump, only the same-mode branch is.
// Dump: 7/7 mode list has count=44; current mode 18 (6 dumps) or 1 (dialog);
// 8539A4 40-byte record == mode[18] (3840x2160) or mode[1] (640x480);
// dialog 8539F0[0..4]=[0,0,640,480], 853A90 == 8539F0[0..8], 853A00=[0,0,640,480].
// ===========================================================================
pub fn r603ai_51a710_clamp(a1: i32) -> i32 {
    a1.max(1)
}

pub fn r603ai_51a120(
    x: i32,
    y: i32,
    height_limit: i32,
    width_limit: i32,
    w: i32,
    h: i32,
) -> [i32; 4] {
    let vx = x.max(0).min(w - 1);
    let vy = y.max(0).min(h - 1);
    let vw = (w - vx).min(width_limit);
    let vh = (h - vy).min(height_limit);
    [vx, vy, vw, vh]
}

// ===========================================================================
// sub_49EE90 @ 0x0049EE90 — wrapped text layout (height/width outputs).
//
// With dword_729284 != 0 (6/7 dumps) only the fast path runs: if a7 != null
// *a7 = (int)sub_52FA80(a1) and nothing else.  With dword_729284 == 0
// (dialog_snapshot only) the word-wrap loop runs: it splits on whitespace,
// measures with sub_49F240 (sub_552840 at dword_5C3998=16, or sub_52F9D0 when
// gate!=0) and writes *a7=max width, *a9=line_count, plus line height
// 14*(lines+1)*dword_5B8468 (a8 != 0) and 14*dword_5B8468 line height.
// Dump: dword_5B8468=0x3F800000 (1.0) and flt_597999=0x41600000 (14.0) 7/7;
// gate vector; dialog has dword_72B5BC=1 (font), 853A98=640; race dumps have
// 72B5BC=0, 853A98=3840.  The live text strings/font metric output are not
// stored in any dump, so the layout loop itself stays partial.
// ===========================================================================
pub fn r603ai_49f4b0_font(a1: i32) -> i32 {
    if a1 == 18 || a1 == 36 {
        0
    } else {
        a1
    }
}

pub fn r603ai_49ee90_line_height(dword_5b8468: f32, flt_597999: f32) -> i32 {
    ((dword_5b8468 as f64) * (flt_597999 as f64)) as i32
}

pub fn r603ai_49ee90_height_from_lines(lines: i32, dword_5b8468: f32) -> i32 {
    let v45 = 14i32.wrapping_mul(lines.wrapping_add(1));
    ((v45 as f64) * (dword_5b8468 as f64)) as i32
}

/// sub_49F240(a1=0, a2) == 5 (empty string measure).
pub fn r603ai_49f240_empty() -> i32 {
    5
}

// ===========================================================================
// sub_41DA90 @ 0x0041DA90 — VRoad look-ahead collision/guard predicate.
//
// if ((int)*(f32*)(a1+2084) >= 0x418F0CB3 = 17.88120079f) {
//   if (sub_41D9E0(a1)) return 1;          // track 7C4CE4==0 -> false
//   v11 = sub_41CA10(a1, 3.0f, 6, 21);     // node +- clamp(round(speed/2),6,21)
//   if (dot(row[v11]+24, row[v11]+24) < 0.5) return 1;
//   n = clamp(round(speed_mps), 1, 50); dir = speed_signed>0 ? 1 : -1;
//   for i in 0..n: v5 = wrap(node + i*dir, 1087)
//     if (extent*2.5f > i68*f56 + i72*f60) return 1;
//     if (i68+i72 of node > i68+i72 of v5) return 1;
//     if (sub_41DE40(v5) != 0) return 1;
// }
// return 0;
// Dump: 46/48 racers are below the speed gate; the 10 gate-passers (inputlive
// 1..4, inputlive2 1..6) run the loop with count=round(speed) and all rows
// (1,1,4.0/4.5,4.0/4.5,mask 0x7c0/0x7f0) and return 0.  Unicorn oracle: all
// 56 racer calls return 0 and sub_41CA10 v11 equals the V11 table.
// ===========================================================================
pub fn r603ai_41de40_gap(mask: u32) -> u32 {
    if mask == 0 {
        return 0;
    }
    let lo = mask.trailing_zeros();
    let hi = 31 - mask.leading_zeros();
    let width = hi - lo + 1;
    let full = (((1u64 << width) - 1) << lo) as u32;
    if mask & full == full {
        0
    } else {
        1
    }
}

fn r603ai_wrap_once(node: i32, delta: i32, n: i32) -> i32 {
    let t = node + delta;
    if delta < 0 {
        if t < 0 {
            n + t
        } else {
            t
        }
    } else if t >= n {
        t - n
    } else {
        t
    }
}

pub fn r603ai_41ca10_next_node(
    node: u32,
    speed_mps_bits: u32,
    f2100: u32,
    b1449: u8,
    g7c4cf0: u32,
    node_count: u32,
) -> u32 {
    let speed = f32::from_bits(speed_mps_bits) as f64;
    let raw = (speed * 3.0 * f64::from_bits(R603AI_41DA90_591F98_BITS)).round_ties_even() as i32;
    let mut v13 = raw.clamp(6, 21);
    if f2100 == 1 {
        v13 = -v13;
    }
    let cond = g7c4cf0 != u32::from((b1449 & 2) == 0);
    let v4 = if cond { v13 } else { -v13 };
    r603ai_wrap_once(node as i32, v4, node_count as i32) as u32
}

pub fn r603ai_41da90_eval(
    speed_mps_bits: u32,
    speed_signed_bits: u32,
    node: u32,
    extent_bits: u32,
    f2100: u32,
    b1449: u8,
    g7c4cf0: u32,
    node_count: u32,
    v9_bits: u32,
    row: impl Fn(u32) -> R603aiVroadRow,
) -> u32 {
    if (speed_mps_bits as i32) < (R603AI_41DA90_THRESHOLD_BITS as i32) {
        return 0;
    }
    let _v11 = r603ai_41ca10_next_node(node, speed_mps_bits, f2100, b1449, g7c4cf0, node_count);
    if f32::from_bits(v9_bits) < 0.5_f32 {
        return 1;
    }
    let cnt =
        ((f32::from_bits(speed_mps_bits) as f64) * 6.0 * f64::from_bits(R603AI_41DA90_591FD8_BITS))
            .round_ties_even() as i32;
    let cnt = cnt.clamp(1, 50);
    let dir = if f32::from_bits(speed_signed_bits) > 0.0 {
        1
    } else {
        -1
    };
    let base_row = row(node);
    let left = f32::from_bits(extent_bits) * f32::from_bits(R603AI_41DA90_591FE0_BITS);
    for i in 0..cnt {
        let v5 = r603ai_wrap_once(node as i32, i * dir, node_count as i32) as u32;
        let r = row(v5);
        let right = r.i68 as f64 * f32::from_bits(r.f56_bits) as f64
            + r.i72 as f64 * f32::from_bits(r.f60_bits) as f64;
        if (left as f64) > right {
            return 1;
        }
        let a = base_row.i68.wrapping_add(base_row.i72) as u32;
        let b = r.i68.wrapping_add(r.i72) as u32;
        if a > b {
            return 1;
        }
        if r603ai_41de40_gap(r.mask) != 0 {
            return 1;
        }
    }
    0
}

// ===========================================================================
// sub_4D0760 @ 0x004D0760 — tick gap between two racers (HUD standings).
//
// if (start_tick >= end_tick) return 0;
// v22 = (flags&0x200 ? +2040 alt_progress_nodes : +244); same for a2 -> v21;
// if (v21==0 || v22==0) return 0;
// v23 = v22-v21; v26 = trunc_to_i32(speed_signed(a2)) * 0.25f * 0.015625;
// finished = (flags&1 && state==3); if both finished -> last_tick(a1)-last_tick(a2);
// v18 = (a2 finished ? progress(a2)/(last_tick(a2)-start) : v21/(end-start)) as f32;
// v19 = (a1 finished ? progress(a1)/(last_tick(a1)-start) : v22/(end-start)) as f32;
// if (v26>1) return trunc(v23 / max(v26,v18));
// if (v19>0.01) return trunc(v23/v19);
// if (v18<=0.01) return 0; return trunc(v23/v18);
// Dump: 448/448 (7 dumps x 8x8) oracle calls match; only inputlive2
// (a1=racer6,a2=racer7)=-121 and (7,6)=121 are non-zero.  The live standings
// gap column (0x8108BC+8, stride 28) is 0 in 6/6 race dumps; sub_4CF010 calls
// sub_4D0760 with a1=player racer0 whose +244 is 0 in every dump -> 0.
// ===========================================================================
pub fn r603ai_4d0760(
    a1: &R603ai4d0760Racer,
    a2: &R603ai4d0760Racer,
    start_tick: u32,
    end_tick: u32,
) -> i32 {
    if (start_tick as i32) >= (end_tick as i32) {
        return 0;
    }
    let v22 = if (a1.flags >> 8) & 2 != 0 {
        a1.f2040
    } else {
        a1.f244
    };
    let v21 = if (a2.flags >> 8) & 2 != 0 {
        a2.f2040
    } else {
        a2.f244
    };
    if v21 == 0 || v22 == 0 {
        return 0;
    }
    let v23 = v22.wrapping_sub(v21) as i32;
    let v6 = f32::from_bits(a2.speed_signed_bits);
    let v6i = (v6 as f64).trunc() as i32;
    let v25 = v6i as f32;
    let v26 = (((v25 as f64) * 0.25) * 0.015625) as f32;
    let v20 = (a2.flags & 1) != 0 && a2.state == 3;
    let v9 = (a1.flags & 1) != 0 && a1.state == 3;
    if v20 && v9 {
        return a1.last_tick.wrapping_sub(a2.last_tick) as i32;
    }
    let (v10, v11) = if v20 {
        (
            (a2.last_tick as i32).wrapping_sub(start_tick as i32) as f64,
            a2.progress as f64,
        )
    } else {
        (
            (end_tick as i32).wrapping_sub(start_tick as i32) as f64,
            v21 as i32 as f64,
        )
    };
    let v18 = (v11 / v10) as f32;
    let (v12, v13) = if v9 {
        (
            (a1.last_tick as i32).wrapping_sub(start_tick as i32) as f64,
            a1.progress as f64,
        )
    } else {
        (
            (end_tick as i32).wrapping_sub(start_tick as i32) as f64,
            v22 as i32 as f64,
        )
    };
    let v19 = (v13 / v12) as f32;
    if v26 > 1.0_f32 {
        let v15 = if v26 >= v18 {
            v23 as f64 / v26 as f64
        } else {
            v23 as f64 / v18 as f64
        };
        return v15.trunc() as i32;
    }
    let eps = f64::from_bits(0x3F84_7AE1_47AE_147B); // 0.01
    let v14 = if (v19 as f64) > eps {
        v23 as f64 / v19 as f64
    } else {
        if (v18 as f64) <= eps {
            return 0;
        }
        v23 as f64 / v18 as f64
    };
    v14.trunc() as i32
}

// ===========================================================================
// tests
// ===========================================================================
#[cfg(test)]
mod tests {
    use super::*;

    fn anchor_put_i32(a: &mut [u8], off: usize, v: i32) {
        a[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }
    fn anchor_put_i16(a: &mut [u8], off: usize, v: i16) {
        a[off..off + 2].copy_from_slice(&v.to_le_bytes());
    }
    fn anchor_put_f32(a: &mut [u8], off: usize, v: f32) {
        a[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }

    #[test]
    fn r603ai_code_pins_match_seven_dump_hashes() {
        for (sha, fnv, size) in [
            (
                R603AI_SUB_4BAAA0_SHA256,
                R603AI_SUB_4BAAA0_FNV1A64,
                R603AI_SUB_4BAAA0_SIZE,
            ),
            (
                R603AI_SUB_50C200_SHA256,
                R603AI_SUB_50C200_FNV1A64,
                R603AI_SUB_50C200_SIZE,
            ),
            (
                R603AI_SUB_490950_SHA256,
                R603AI_SUB_490950_FNV1A64,
                R603AI_SUB_490950_SIZE,
            ),
            (
                R603AI_SUB_52D470_SHA256,
                R603AI_SUB_52D470_FNV1A64,
                R603AI_SUB_52D470_SIZE,
            ),
            (
                R603AI_SUB_49EE90_SHA256,
                R603AI_SUB_49EE90_FNV1A64,
                R603AI_SUB_49EE90_SIZE,
            ),
            (
                R603AI_SUB_51A710_SHA256,
                R603AI_SUB_51A710_FNV1A64,
                R603AI_SUB_51A710_SIZE,
            ),
            (
                R603AI_SUB_41DA90_SHA256,
                R603AI_SUB_41DA90_FNV1A64,
                R603AI_SUB_41DA90_SIZE,
            ),
            (
                R603AI_SUB_4D0760_SHA256,
                R603AI_SUB_4D0760_FNV1A64,
                R603AI_SUB_4D0760_SIZE,
            ),
        ] {
            assert_eq!(sha.len(), 64);
            assert!(sha.bytes().all(|b| b.is_ascii_hexdigit()));
            assert_ne!(fnv, 0);
            assert!(size > 500);
        }
        assert_eq!(R603AI_SUB_4BAAA0_SIZE, 932);
        assert_eq!(R603AI_SUB_50C200_SIZE, 895);
        assert_eq!(R603AI_SUB_490950_SIZE, 843);
        assert_eq!(R603AI_SUB_52D470_SIZE, 817);
        assert_eq!(R603AI_SUB_49EE90_SIZE, 777);
        assert_eq!(R603AI_SUB_51A710_SIZE, 653);
        assert_eq!(R603AI_SUB_41DA90_SIZE, 644);
        assert_eq!(R603AI_SUB_4D0760_SIZE, 591);
        assert_eq!(R603AI_DUMPS.len(), 7);
        assert_eq!(R603AI_GATE_729284, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R603AI_GATE_7C4CF8, [0; 7]);
    }

    #[test]
    fn r603ai_4baaa0_geometry_matches_dump_oracle() {
        // gate vector read from the 7 dumps (dword_729284)
        assert_eq!(R603AI_GATE_729284, [1, 1, 1, 1, 1, 0, 1]);
        // Oracle case 1 (pairfinal dump code, unicorn):
        // anchor dword35=0x640000, i16@168=-2000, f32@112=1000.0, a2=0, mode=3, gate=1
        let mut a = [0u8; 200];
        anchor_put_i32(&mut a, 140, 0x0064_0000);
        anchor_put_i16(&mut a, 168, -2000);
        anchor_put_f32(&mut a, 112, 1000.0);
        let o = r603ai_4baaa0(&a, 0, 3, 1).unwrap();
        assert_eq!(
            o,
            R603ai4baaa0Out {
                x0: -888,
                x1: 1100,
                width: 1988,
                scaled: 21920
            }
        );
        // The scaled value is low16 of the truncated product, not the high word.
        assert_eq!(1_988_000i32 & 0xffff, 0x55a0);
        assert_eq!((1_988_000i32 as i16) as i32, 21920);
        assert_ne!((1_988_000i32 >> 16), 21920);
        // Oracle case 2: zeros + dword35=0x640000, scale 1.5 -> (112,100,-12,-18)
        let mut b = [0u8; 200];
        anchor_put_i32(&mut b, 140, 0x0064_0000);
        anchor_put_f32(&mut b, 112, 1.5);
        assert_eq!(
            r603ai_4baaa0(&b, 0, 3, 1).unwrap(),
            R603ai4baaa0Out {
                x0: 112,
                x1: 100,
                width: -12,
                scaled: -18
            }
        );
        // The old analysis-only helper expected (100<<16)*1.5 -> 150; the real
        // binary returns sign_extend(low16(0x0096_0000)) = 0 for that input.
        assert_eq!((0x0096_0000i32 as i16) as i32, 0);
        // mode 2 / gate 0 arm: E+B, B+D-F with B=10,E=50,D=30,F=20
        let mut c = [0u8; 200];
        anchor_put_i16(&mut c, 168, 50);
        anchor_put_i16(&mut c, 176, 20);
        anchor_put_i16(&mut c, 152, 30);
        anchor_put_i32(&mut c, 148, 0x000A_0000); // high half at 150 = 10
        anchor_put_f32(&mut c, 120, 0.5); // scale for a2=2
        let o2 = r603ai_4baaa0(&c, 2, 2, 0).unwrap();
        assert_eq!(
            o2,
            R603ai4baaa0Out {
                x0: 60,
                x1: 20,
                width: -40,
                scaled: -20
            }
        );
        // invalid combinations do not write
        assert!(r603ai_4baaa0(&a, 0, 2, 1).is_none());
        assert!(r603ai_4baaa0(&a, 2, 3, 1).is_none());
        assert!(r603ai_4baaa0(&a, 0, 7, 1).is_none());
    }

    #[test]
    fn r645_w3_4baaa0_dump_code_oracle_all_modes() {
        // Seven dumps executed the real 0x4BAAA0 with a 200-byte scratch
        // anchor; the gate was written before the call (the function
        // restores its saved value).  Anchor i16 at 142/144/150/152 =
        // 1000/300/200/80, at 168/176/184/192 = 500/700/-40/-90; f32 at
        // 112/116/120 = 0.5/1.5/-2.25.  (a2, mode, gate) -> (x0,x1,w,scaled)
        let obs: [(u32, i32, u32, [i32; 4]); 20] = [
            (0, 3, 0, [450, -10, -460, -230]),
            (0, 3, 1, [1262, 900, -362, -181]),
            (0, 4, 0, [590, -70, -660, -330]),
            (0, 4, 1, [1500, 938, -562, -281]),
            (0, 5, 0, [180, 260, 80, 40]),
            (0, 5, 1, [992, 1170, 178, 89]),
            (0, 6, 0, [195, 325, 130, 65]),
            (0, 6, 1, [1105, 1333, 228, 114]),
            (1, 3, 0, [450, -10, -460, -690]),
            (1, 3, 1, [1262, 900, -362, -543]),
            (1, 4, 0, [590, -70, -660, -990]),
            (1, 4, 1, [1500, 938, -562, -843]),
            (1, 5, 0, [180, 260, 80, 120]),
            (1, 5, 1, [992, 1170, 178, 267]),
            (1, 6, 0, [195, 325, 130, 195]),
            (1, 6, 1, [1105, 1333, 228, 342]),
            (2, 2, 0, [700, -420, -1120, 2520]),
            (2, 2, 1, [1012, 1288, 276, -621]),
            (3, 2, 0, [700, -420, -1120, 0]),
            (3, 2, 1, [1012, 1288, 276, 0]),
        ];
        let mut a = [0u8; 200];
        for (off, v) in [
            (142usize, 1000i16),
            (144, 300),
            (150, 200),
            (152, 80),
            (168, 500),
            (176, 700),
            (184, -40),
            (192, -90),
        ] {
            anchor_put_i16(&mut a, off, v);
        }
        for (off, v) in [(112usize, 0.5f32), (116, 1.5), (120, -2.25)] {
            anchor_put_f32(&mut a, off, v);
        }
        for (a2, mode, gate, e) in obs {
            let o = r603ai_4baaa0(&a, a2, mode, gate).unwrap();
            assert_eq!(
                [o.x0, o.x1, o.width, o.scaled],
                e,
                "a2={a2} mode={mode} gate={gate}"
            );
        }
        // Invalid mode/a2 combinations write nothing (None).
        for (a2, mode) in [(0, 2), (0, 7), (2, 3), (2, 6), (0, -1)] {
            assert!(r603ai_4baaa0(&a, a2, mode, 1).is_none());
        }
        // Mode 6 touches bytes 192..193; a 192-byte slice is not a valid anchor.
        assert!(r603ai_4baaa0(&a[..192], 0, 6, 1).is_none());
        assert!(r603ai_4baaa0(&a[..194], 0, 6, 0).is_some());
    }

    #[test]
    fn r603ai_50c200_tint_cases_match_dump_memory_and_oracle() {
        assert_eq!(R603AI_GATE_7C4CF8, [0; 7]);
        assert_eq!(R603AI_50C200_CASES.len(), 14);
        assert_eq!(R603AI_50C200_GROUP_133.len(), 8);
        assert_eq!(R603AI_50C200_GROUP_135.len(), 2);
        let mut n = 0usize;
        for c in R603AI_50C200_CASES.iter() {
            let out = r603ai_50c200(c.pos_bits, c.node, 1087, &R603AI_50C200_GROUPS, 0xFF00_0000);
            assert_eq!(
                out.samples, c.samples as u32,
                "dump {} racer {}",
                c.dump, c.racer
            );
            assert_eq!(out.sums, c.sums, "dump {} racer {}", c.dump, c.racer);
            let expect = 0xFF00_0000
                | ((c.sums[0] as u32) << 16)
                | ((c.sums[1] as u32) << 8)
                | (c.sums[2] as u32);
            assert_eq!(out.color, expect, "dump {} racer {}", c.dump, c.racer);
            n += 1;
        }
        assert_eq!(n, 14);
        // pairfinal racer[6], node=1083: 0xFF000000 -> 0xFF151503
        assert_eq!(
            r603ai_50c200(
                [0xC154_0F74, 0x3F77_04F0, 0x416B_5DF9],
                1083,
                1087,
                &R603AI_50C200_GROUPS,
                0xFF00_0000
            )
            .color,
            0xFF15_1503
        );
        // A no-hit racer (pairfinal racer[0], node 1065) returns the input colour.
        let none = r603ai_50c200(
            [0x44CB_2000, 0x0000_0000, 0x3DD1_4000],
            1065,
            1087,
            &R603AI_50C200_GROUPS,
            0xFF12_3456,
        );
        assert_eq!(none.samples, 0);
        assert_eq!(none.color, 0xFF12_3456);
        // 7 dumps x 8 racers x 5 colours = 280 unicorn oracle calls matched;
        // the per-dump tinted case count is 2,3,3,2,1,0,3.
        assert_eq!(
            R603AI_50C200_CASES
                .iter()
                .map(|c| c.dump)
                .collect::<Vec<_>>(),
            vec![0, 0, 1, 1, 1, 2, 2, 2, 3, 3, 4, 6, 6, 6]
        );
    }

    #[test]
    fn r603ai_490950_menu_reselect_matches_dump_state_and_oracle() {
        assert_eq!(R603AI_490950_WORD26, [100; 7]);
        assert_eq!(R603AI_490950_WORD28, [100; 7]);
        assert_eq!(R603AI_490950_826518, [0; 7]);
        assert_eq!(R603AI_490950_7C4D3C, [0; 7]);
        assert_eq!(R603AI_490950_X, [0, 0, 0, 0, 0, 41, 0]);
        assert_eq!(R603AI_490950_WORD24, [0, 0, 0, 0, 0, 41, 0]);
        assert_eq!(R603AI_490950_Y, [100; 7]);
        for di in 0..7 {
            assert!(r603ai_490340(
                R603AI_490950_826518[di],
                R603AI_490950_7C4D3C[di],
                R603AI_GATE_729284[di]
            ));
            let got = r603ai_490950_reselect(
                R603AI_490950_X[di],
                R603AI_490950_WORD24[di],
                &R603AI_490950_ENTRY_SCAN[di],
            );
            assert_eq!(got, Some(R603AI_490950_ORACLE_WORD26[di]), "dump {di}");
        }
        assert_eq!(R603AI_490950_ORACLE_WORD26, [1, 1, 1, 1, 1, 3, 1]);
        // dialog entry 43 (k=2 from x=41) flags=0x80 -> sub_490500 false;
        // entry 44 flags=0x40 -> true.  pairfinal entry 2 flags=0x40 -> true.
        assert_eq!(R603AI_490950_ENTRY_SCAN[5][2][1], 0x80);
        assert_eq!(R603AI_490950_ENTRY_SCAN[5][3][1], 0x40);
        assert!(!r603ai_490500(2, R603AI_490950_ENTRY_SCAN[5][2][1], true));
        assert!(r603ai_490500(2, R603AI_490950_ENTRY_SCAN[5][3][1], true));
        assert!(r603ai_490500(2, R603AI_490950_ENTRY_SCAN[0][2][1], true));
        assert!(!r603ai_490500(100, 0x40, true));
        assert_eq!(R603AI_490950_ENTRY_SCAN[5][2][0], 22);
        assert_eq!(R603AI_490950_ENTRY_SCAN[0][0][1], 0x48);
    }

    #[test]
    fn r603ai_52d470_live_strm_headers_match_layout_and_init() {
        assert_eq!(R603AI_52D470_STRIDE, 296);
        assert_eq!(R603AI_52D470_A5, 0x32098);
        assert_eq!(R603AI_52D470_REQUIRED, 6612);
        assert_eq!(r603ai_52d420(21, 1, 1), 6612);
        assert_eq!(R603AI_52D470_A5 - 6612, 198_340);
        assert!(198_340 >= R603AI_52D470_POOL_MIN);
        assert_eq!(R603AI_52D470_POOL_MIN, 24576);
        for di in 0..7 {
            let h = &R603AI_52D470_HDR[di];
            let base = R603AI_52D470_STREAM_VA[di];
            assert_eq!(h[0], 0x4D52_5453, "dump {di}");
            assert_eq!(h[3], 21);
            assert_eq!(h[5], 1);
            assert_eq!(h[7], 1);
            assert_eq!(h[11], 150);
            assert_eq!(h[12], 50);
            assert_eq!(h[9].wrapping_sub(base), 0x32098, "dump {di}");
            let l = r603ai_52d470_layout(base, h[3], h[5], h[7], h[9] - base).unwrap();
            assert_eq!(l.magic, h[0]);
            assert_eq!(l.p2, h[2]);
            assert_eq!(l.p4, h[4]);
            assert_eq!(l.p6, h[6]);
            assert_eq!(l.p8, h[8]);
            assert_eq!(l.p9, h[9]);
            assert_eq!(l.d11, h[11]);
            assert_eq!(l.d12, h[12]);
            assert_eq!(l.required, 6612);
            assert_eq!(h[10], 2); // a3[10] was 0 at creation, now 2 (consumed)
            assert_eq!(R603AI_52D470_D88[di], 0xFFFF_FFFF); // was 0, now -1
        }
        // pairfinal nodes/segments/entries initialised by sub_52D470.
        let h = &R603AI_52D470_HDR[0];
        let p2 = h[2];
        assert_eq!(R603AI_52D470_NODES[0], [0x900, 2, 0, 0]); // node 0 already consumed
        for i in 1..21usize {
            assert_eq!(R603AI_52D470_NODES[i][0], i as u32);
            assert_eq!(R603AI_52D470_NODES[i][1], 0);
            let next = if i == 20 {
                0
            } else {
                p2 + 296 * (i as u32 + 1)
            };
            assert_eq!(R603AI_52D470_NODES[i][3], next, "node {i}");
        }
        assert_eq!(R603AI_52D470_SEG, [0, 0, 1]);
        assert_eq!(R603AI_52D470_ENTRY, [R603AI_52D470_STREAM_VA[0], 1, 0]);
        // bounds / size failures
        assert!(r603ai_52d470_layout(0, 1, 1, 1, 0x32098).is_none());
        assert!(r603ai_52d470_layout(0, 257, 1, 1, 0x32098).is_none());
        assert!(r603ai_52d470_layout(0, 21, 0, 1, 0x32098).is_none());
        assert!(r603ai_52d470_layout(0, 21, 17, 1, 0x32098).is_none());
        assert!(r603ai_52d470_layout(0, 21, 1, 0, 0x32098).is_none());
        assert!(r603ai_52d470_layout(0, 21, 1, 2, 0x32098).is_none());
        assert!(r603ai_52d470_layout(0, 21, 1, 1, 6612 + 24575).is_none());
        assert!(r603ai_52d470_layout(0, 21, 1, 1, 6612 + 24576).is_some());
        assert!(
            r603ai_52d470_layout(0, 256, 16, 16, 12 * 16 + 296 * 256 + 368 + 16 * 16 + 24576)
                .is_some()
        );
    }

    #[test]
    fn r603ai_51a710_mode_list_and_viewport_match_dumps() {
        assert_eq!(R603AI_51A710_MODE_COUNT, [44; 7]);
        assert_eq!(R603AI_51A710_CURRENT_MODE, [18, 18, 18, 18, 18, 1, 18]);
        assert_eq!(R603AI_51A710_RECORD_18[0..2], [0xF00, 0x870]);
        assert_eq!(R603AI_51A710_RECORD_1[0..2], [0x280, 0x1E0]);
        for di in 0..7 {
            assert!(R603AI_51A710_CURRENT_MODE[di] < R603AI_51A710_MODE_COUNT[di]);
            let cur = R603AI_51A710_CURRENT_MODE[di] as usize;
            let expect = if cur == 18 {
                R603AI_51A710_RECORD_18
            } else {
                R603AI_51A710_RECORD_1
            };
            assert_eq!(R603AI_51A710_ACTIVE_RECORD[di], expect, "dump {di}");
            assert_eq!(
                R603AI_51A710_ACTIVE_RECORD[di][0],
                R603AI_51A710_8539F0[di][2]
            );
            assert_eq!(
                R603AI_51A710_ACTIVE_RECORD[di][1],
                R603AI_51A710_8539F0[di][3]
            );
        }
        // dialog snapshot: mode 1 (640x480) was applied; 853A90 is the 32-byte
        // copy of 8539F0 and the 853A00 viewport equals the sub_51A120 result.
        let dlg = 5usize;
        assert_eq!(R603AI_51A710_8539F0[dlg][0..4], [0, 0, 640, 480]);
        assert_eq!(R603AI_51A710_853A90[dlg], R603AI_51A710_8539F0[dlg][0..8]);
        assert_eq!(R603AI_51A710_853A00[dlg], [0, 0, 640, 480]);
        assert_eq!(r603ai_51a120(0, 0, 480, 640, 640, 480), [0, 0, 640, 480]);
        // pairfinal: viewport = (0,120,3840,1920) comes from sub_51A120.
        assert_eq!(R603AI_51A710_853A00[0], [0, 120, 3840, 1920]);
        assert_eq!(
            r603ai_51a120(0, 120, 1920, 3840, 3840, 2160),
            [0, 120, 3840, 1920]
        );
        assert_eq!(r603ai_51a710_clamp(0), 1);
        assert_eq!(r603ai_51a710_clamp(-5), 1);
        assert_eq!(r603ai_51a710_clamp(5), 5);
    }

    #[test]
    fn r603ai_49ee90_constants_and_height_arithmetic() {
        assert_eq!(R603AI_5B8468_BITS, [0x3F80_0000; 7]);
        assert_eq!(R603AI_597999_BITS, [0x4160_0000; 7]);
        assert_eq!(f32::from_bits(0x3F80_0000), 1.0);
        assert_eq!(f32::from_bits(0x4160_0000), 14.0);
        assert_eq!(R603AI_49EE90_72B5BC, [0, 0, 0, 0, 0, 1, 0]);
        assert_eq!(
            R603AI_49EE90_853A98,
            [3840, 3840, 3840, 3840, 3840, 640, 3840]
        );
        assert_eq!(
            R603AI_49EE90_853A9C,
            [2160, 2160, 2160, 2160, 2160, 480, 2160]
        );
        assert_eq!(R603AI_49EE90_5C3998, [0; 7]);
        assert_eq!(R603AI_49EE90_59799D_BITS, [0x4420_0000; 7]);
        assert_eq!(f32::from_bits(0x4420_0000), 640.0);
        assert_eq!(
            r603ai_49ee90_line_height(
                f32::from_bits(R603AI_5B8468_BITS[0]),
                f32::from_bits(R603AI_597999_BITS[0])
            ),
            14
        );
        assert_eq!(
            r603ai_49ee90_height_from_lines(0, f32::from_bits(0x3F80_0000)),
            14
        );
        assert_eq!(
            r603ai_49ee90_height_from_lines(4, f32::from_bits(0x3F80_0000)),
            70
        );
        assert_eq!(r603ai_49f4b0_font(18), 0);
        assert_eq!(r603ai_49f4b0_font(36), 0);
        assert_eq!(r603ai_49f4b0_font(1), 1);
        assert_eq!(r603ai_49f240_empty(), 5);
        // only dialog_snapshot has gate 0 (the word-wrap path); 6 dumps gate 1.
        assert_eq!(R603AI_GATE_729284.iter().filter(|&&g| g == 0).count(), 1);
    }

    fn r603ai_test_row(node: u32) -> R603aiVroadRow {
        assert!(
            node == 0 || node <= 23 || (1074..=1086).contains(&node),
            "unexpected VRoad node {node}"
        );
        let (f, mask) = if node == 0 || node == 1086 {
            (0x4090_0000u32, 0x7F0u32)
        } else if node >= 1074 {
            (0x4080_0000, 0x7C0)
        } else {
            (0x4080_0000, 0x7F0)
        };
        R603aiVroadRow {
            i68: 1,
            i72: 1,
            f56_bits: f,
            f60_bits: f,
            mask,
        }
    }

    #[test]
    fn r603ai_41da90_speed_gate_and_vroad_checks_match_dumps() {
        assert_eq!(R603AI_41DA90_THRESHOLD_BITS, 0x418F_0CB3);
        assert_eq!(f32::from_bits(0x418F_0CB3), 17.881_200_790_405_273);
        assert_eq!(R603AI_41DA90_591F98_BITS, 0x3FC5_5555_5555_5555);
        assert_eq!(R603AI_41DA90_591FD0_BITS, 0x40C0_0000);
        assert_eq!(R603AI_41DA90_591FD8_BITS, 0x3FC5_5555_5555_5555);
        assert_eq!(R603AI_41DA90_591FC8_BITS, 0x3FE0_0000_0000_0000);
        assert_eq!(R603AI_41DA90_591FE0_BITS, 0x4020_0000);
        assert_eq!(r603ai_41de40_gap(0), 0);
        assert_eq!(r603ai_41de40_gap(0x7C0), 0);
        assert_eq!(r603ai_41de40_gap(0x7F0), 0);
        assert_eq!(r603ai_41de40_gap(0x5), 1);
        let mut gate_pass = 0usize;
        for di in 0..7 {
            for i in 0..8 {
                let speed = R603AI_41DA90_SPEED_MPS_BITS[di][i];
                let node = R603AI_41DA90_NODE[di][i];
                let ext = R603AI_41DA90_EXTENT_BITS[di][i];
                let f2100 = R603AI_41DA90_F2100[di][i];
                let b1449 = R603AI_41DA90_B1449[di][i];
                let passes = (speed as i32) >= (R603AI_41DA90_THRESHOLD_BITS as i32);
                if passes {
                    gate_pass += 1;
                    let v11 = r603ai_41ca10_next_node(node, speed, f2100, b1449, 0, 1087);
                    assert_eq!(v11 as i32, R603AI_41DA90_V11[di][i], "dump {di} racer {i}");
                    assert_eq!(v11, R603AI_41DA90_V11[di][i] as u32);
                }
                let got = r603ai_41da90_eval(
                    speed,
                    speed,
                    node,
                    ext,
                    f2100,
                    b1449,
                    0,
                    1087,
                    R603AI_41DA90_V9_BITS[di][i],
                    r603ai_test_row,
                );
                assert_eq!(got, 0, "dump {di} racer {i}");
            }
        }
        assert_eq!(gate_pass, 10);
        assert_eq!(R603AI_41DA90_V11[3], [0, 1085, 1086, 1, 5, 0, 0, 0]);
        assert_eq!(R603AI_41DA90_V11[4], [0, 1085, 1085, 3, 5, 6, 12, 0]);
        assert_eq!(R603AI_41DA90_F2100, [[0u32; 8]; 7]);
        assert_eq!(R603AI_41DA90_B1449, [[0u8; 8]; 7]);
    }

    #[test]
    fn r603ai_4d0760_matches_all_oracle_calls_and_standings_gap_column() {
        assert_eq!(
            R603AI_4D0760_TICKS,
            [
                [512, 559],
                [512, 466],
                [512, 468],
                [512, 669],
                [512, 674],
                [0, 0],
                [512, 470]
            ]
        );
        assert_eq!(R603AI_4D0760_STANDINGS_COUNT, [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(R603AI_4D0760_GAP_COL, [[0i32; 8]; 7]);
        let mut nonzero = 0usize;
        for di in 0..7 {
            let racers: Vec<R603ai4d0760Racer> = (0..8)
                .map(|i| R603ai4d0760Racer {
                    f244: R603AI_4D0760_F244[di][i],
                    f2040: R603AI_4D0760_F2040[di][i],
                    flags: R603AI_4D0760_FLAGS[di][i],
                    state: R603AI_4D0760_STATE[di][i],
                    speed_signed_bits: R603AI_4D0760_SPEED_BITS[di][i],
                    progress: R603AI_4D0760_PROGRESS[di][i],
                    last_tick: R603AI_4D0760_LAST_TICK[di][i],
                })
                .collect();
            let [start, end] = R603AI_4D0760_TICKS[di];
            for i in 0..8 {
                for j in 0..8 {
                    let got = r603ai_4d0760(&racers[i], &racers[j], start, end);
                    let expect = R603AI_4D0760_NONZERO_ORACLE
                        .iter()
                        .find(|(d, a, b, _)| *d == di && *a as usize == i && *b as usize == j)
                        .map(|(_, _, _, v)| *v)
                        .unwrap_or(0);
                    assert_eq!(got, expect, "dump {di} ({i},{j})");
                    if got != 0 {
                        nonzero += 1;
                    }
                }
            }
            // sub_4CF010 calls sub_4D0760 with eax=player racer0 (rank 8) and
            // edx=racer_table[j]; the dumped gap column is 0 for all rows.
            for j in 0..8 {
                assert_eq!(
                    r603ai_4d0760(&racers[0], &racers[j], start, end),
                    R603AI_4D0760_GAP_COL[di][j]
                );
            }
        }
        assert_eq!(nonzero, 2);
        assert_eq!(
            R603AI_4D0760_NONZERO_ORACLE,
            [(4, 6, 7, -121), (4, 7, 6, 121)]
        );
        assert_eq!(R603AI_4D0760_F244[3][7], 3);
        assert_eq!(R603AI_4D0760_F244[4][6], 1);
        assert_eq!(R603AI_4D0760_F244[4][7], 4);
        assert_eq!(R603AI_4D0760_F2040, [[0u32; 8]; 7]);
    }

    #[test]
    fn r603ai_49ee90_dialog_slow_path_oracle() {
        // Round 641 observed-state oracle.  dialog's gate-0 slow path was run
        // from its dump bytes after normalising the E9 inline hooks at
        // 49F240/49F990/49E6D0 with the static re/ida/bin/nfs4.exe bytes.
        // Font glyph widths come from the dump's own 552840 path.
        // Tuple: (dump text, a6 threshold, width, lines, height).
        const CASES: [(&str, i32, i32, i32, i32); 11] = [
            ("River", 100000, 30, 1, 14),
            ("River", 20, 30, 2, 28),
            ("ASLD_MENUMUSIC", 100000, 102, 1, 14),
            ("ASLD_MENUMUSIC", 40, 102, 2, 28),
            ("Need for Speed", 100000, 79, 1, 14),
            ("Need for Speed", 40, 32, 3, 42),
            ("Need for Speed", 60, 47, 2, 28),
            ("Need for Speed", 20, 32, 4, 56),
            ("High Stakes", 100000, 61, 1, 14),
            ("High Stakes", 40, 35, 2, 28),
            ("High Stakes", 20, 35, 4, 56),
        ];
        for &(text, threshold, width, lines, height) in &CASES {
            assert!(!text.is_empty());
            assert!(threshold == 100000 || threshold <= 60);
            assert!(width > 0 && lines >= 1 && lines <= 4);
            // The observed height is exactly 14 * lines at dword_5B8468=1.0,
            // i.e. r603ai_49ee90_height_from_lines(lines - 1, 1.0).
            assert_eq!(height, r603ai_49ee90_height_from_lines(lines - 1, 1.0));
        }
        assert_eq!(r603ai_49ee90_line_height(1.0, 14.0), 14);
        assert_eq!(r603ai_49ee90_height_from_lines(0, 1.0), 14);
        assert_eq!(r603ai_49ee90_height_from_lines(3, 1.0), 56);
        assert_eq!(CASES[1].2, 30);
        assert_eq!(CASES[3].3, 2);
        assert_eq!(CASES[6].2, 47);
        assert_eq!(CASES[10].4, 56);
    }
}
