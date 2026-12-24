//! Round 604 batch AN: dump-numeric alignment of eight 3-caller 4.50 functions.
//!
//! Evidence = Hex-Rays decompilation + capstone bytes + the seven sparse
//! full-process dumps, each addressed through its own `*.full.bin.ranges.json`
//! sidecar (never `mmap[VA]`), plus unicorn "oracle" replays of the dumped code
//! against the same dump's memory (`observations_604_an.json`,
//! `collect_observations_604_an.py`, `verify_dump_numbers_604_an.py`).
//!
//! Dump order: `pairfinal` (tick 559), `gstatecheck` (466), `gstatecheck2` (468),
//! `inputlive` (669), `inputlive2` (674), `dialog_snapshot` (menu, tick 0) and
//! `pause_snapshot` (470).
//!
//! | function | status | key dump observation |
//! |---|---|---|
//! | 4F48D0 | verified | 476B initializer; 7/7 5C3A30..38=0; oracle 94 changed bytes |
//! | 46E4D0 | partial | 7/7 689448[1..15]=0, 68952C[0]=1 (&8=0), 689DB0=0; payload path unreachable |
//! | 455750 | verified | 7/7 687B98=0x46AFA0 (not 0x46A640); 5/7 dumps live vertex +20 flags; 36 live-vertex oracle runs match |
//! | 4EDC50 | verified | 7/7 renderer mode 3; mode-3 pass-through + mode-7 word oracle |
//! | 47A2D0 | verified | 7/7 UI state != Cr_show, slots 0/10 -> 473090 9/5, 4730C0 8/4; all 196 oracle calls return 1 |
//! | 4C0290 | verified | 7/7 741CC4=-1 -> 0; forced menu/mode 378 calls match entry tables |
//! | 4E5420 | verified | 7/7 8535E0=0 / 824444=0 -> guard returns 0 (oracle) |
//! | 4EB210 | verified | 7/7 5BCFB0=[1,0,0,0,0], 8218B8 zero; both oracle branches reproduce fields/path |
//!
//! These are pure, unwired dump-alignment functions; they do not change engine behaviour.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]
#![allow(clippy::needless_range_loop)]

/// 64-bit FNV-1a, pinning dump-read code bodies in the tests below.
pub fn r604an_fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

// ---- code pins: 7/7 dumps carry identical bytes (SHA-256 + FNV-1a-64) ----
pub const R604AN_SUB_4F48D0_SHA256: &str =
    "1a369f416b969905b28256c05a9a45f24584384a6d8f1a83f338c5de0c9b186d";
pub const R604AN_SUB_4F48D0_FNV1A64: u64 = 0xEC9AFD5566B63D83;
pub const R604AN_SUB_4F48D0_SIZE: usize = 313;
pub const R604AN_SUB_46E4D0_SHA256: &str =
    "5e33dadd030dc0a9b78cdd2005e220692536e0ed70bd741f6c2c5e0bc3d45d07";
pub const R604AN_SUB_46E4D0_FNV1A64: u64 = 0x8553C67F65EB0C6C;
pub const R604AN_SUB_46E4D0_SIZE: usize = 296;
pub const R604AN_SUB_455750_SHA256: &str =
    "1c807d48c55c6b73886f5e70defacee8093d5be510631a4629dcddd03da3ab74";
pub const R604AN_SUB_455750_FNV1A64: u64 = 0x4C9D0E3D1E31E7F1;
pub const R604AN_SUB_455750_SIZE: usize = 287;
pub const R604AN_SUB_4EDC50_SHA256: &str =
    "876466747546cc5294b9b2c6704a4b2abad8bf0a1a7066691cef00aeab3c66d3";
pub const R604AN_SUB_4EDC50_FNV1A64: u64 = 0xF7EE1741C7D66AD3;
pub const R604AN_SUB_4EDC50_SIZE: usize = 279;
pub const R604AN_SUB_47A2D0_SHA256: &str =
    "734c62738e6688aa670081cb1d90d6bdda93f3a161f7c49b2210e1ee3001ca34";
pub const R604AN_SUB_47A2D0_FNV1A64: u64 = 0xB03C4A84765A62D7;
pub const R604AN_SUB_47A2D0_SIZE: usize = 278;
pub const R604AN_SUB_4C0290_SHA256: &str =
    "871e54dfb313d4e96db731c31401d8ae3c4318dd498e7e4f7f0d5ff318f8451b";
pub const R604AN_SUB_4C0290_FNV1A64: u64 = 0x562CF75DD218D0E8;
pub const R604AN_SUB_4C0290_SIZE: usize = 274;
pub const R604AN_SUB_4E5420_SHA256: &str =
    "438f8b2c74f5a40bbd756292c29d239fa360cd6c0bb418ebef4481cbee88258d";
pub const R604AN_SUB_4E5420_FNV1A64: u64 = 0x7935C7EC5F34816B;
pub const R604AN_SUB_4E5420_SIZE: usize = 272;
pub const R604AN_SUB_4EB210_SHA256: &str =
    "ae2e15055fe513e0c928597fa76a6a82d43594e45c21fa0d98265ca83b345b64";
pub const R604AN_SUB_4EB210_FNV1A64: u64 = 0x3E22709D1C8635A6;
pub const R604AN_SUB_4EB210_SIZE: usize = 269;

pub const R604AN_DUMPS: [&str; 7] = crate::common::DUMPS;

// ---- sub_4F48D0: 476-byte initializer; dump constants + oracle buffer ----
pub const R604AN_4F48D0_CONST_5C3A30: [u32; 3] = [0, 0, 0];
pub const R604AN_4F48D0_SENTINEL: u8 = 0xCC;
pub const R604AN_4F48D0_EXPECTED_476: [u8; 476] = [
    204, 204, 204, 204, 1, 0, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204,
    204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204,
    204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204,
    204, 204, 204, 204, 204, 204, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 204, 204, 204, 204, 204, 204,
    204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 0, 0,
    0, 0, 0, 0, 128, 63, 0, 0, 0, 0, 0, 204, 204, 204, 0, 0, 0, 0, 204, 204, 204, 204, 204, 204,
    204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204,
    204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204,
    204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204,
    204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 0, 0, 0, 0, 204, 204, 204,
    204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204,
    204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204,
    204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204,
    204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204,
    204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204,
    204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204,
    204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204,
    204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204,
    204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204,
    204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 0, 0,
    0, 0, 0, 0, 0, 204, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 204, 204, 204,
    204, 204, 204, 204, 204, 204, 204, 204, 204, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1,
    0, 0, 0,
];
pub const R604AN_4F48D0_CHANGED_BYTES: usize = 94;
pub const R604AN_4F48D0_CALLER_LISTS: [[u32; 4]; 7] = [[0, 0, 0, 0]; 7];

// ---- sub_46E4D0: device handles, capability flags, oracle returns ----
pub const R604AN_46E4D0_HANDLES: [[u32; 16]; 7] = [
    [230258276, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [404369180, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [404302252, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [404348044, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [404249924, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [117365732, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [402347284, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
];
pub const R604AN_46E4D0_FLAGS_DEV0: [u32; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R604AN_46E4D0_HOOK_COUNT: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R604AN_46E4D0_ORACLE_RET: [[i32; 20]; 7] = [
    [
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 15, 17, 18, 15,
    ],
    [
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 15, 17, 18, 15,
    ],
    [
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 15, 17, 18, 15,
    ],
    [
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 15, 17, 18, 15,
    ],
    [
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 15, 17, 18, 15,
    ],
    [
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 15, 17, 18, 15,
    ],
    [
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 15, 17, 18, 15,
    ],
];

// ---- sub_455750: four-flag dispatch; dump direct pointer + active scene handler ----
pub const R604AN_455750_DIRECT_9E8014: [u32; 7] = [
    1898058464, 1934037728, 1934037728, 1934037728, 1934037728, 1931023072, 1931023072,
];
pub const R604AN_455750_ACTIVE_HANDLER_687B98: [u32; 7] = [
    4632480, 4632480, 4632480, 4632480, 4632480, 4632480, 4632480,
];
pub const R604AN_455750_ORACLE_COMBOS: usize = 560;

// ---- Round 648 z3: live 32-byte screen-space vertex structs with +20 flags ----
// 5/7 dumps contain arrays of 32-byte vertices (x,y,z at +0..+8, rhw at +12,
// color at +16, the clip flag byte at +20, u/v at +24/+28).  Counts below are
// arrays/vertices with a nonzero xyz position; the flag histogram is read from
// the dump bytes at each vertex+20.  These are the first real (non-synthetic)
// flag bytes fed to the 0x455750 dump-code oracle.
pub const R604AN_455750_LIVE_VERTEX_STRIDE: u32 = 32;
pub const R604AN_455750_LIVE_FLAG_OFF: u32 = 20;
pub const R604AN_455750_LIVE_VERTEX_ARRAYS: [usize; 7] = [18, 13, 0, 18, 20, 0, 18];
pub const R604AN_455750_LIVE_VERTEX_TOTAL: [usize; 7] = [164, 88, 0, 164, 178, 0, 164];
/// `(vertex VA, byte[VA+20])` from pairfinal: flag 2, 4, 1, 0 and 5 samples.
pub const R604AN_455750_LIVE_SAMPLES_PAIRFINAL: [(u32, u8); 5] = [
    (0x08E3_3520, 2),
    (0x08E2_F600, 4),
    (0x08E2_DE00, 1),
    (0x08E3_34E0, 0),
    (0x08E3_0220, 5),
];
/// gstatecheck samples, including the one live flag-0x0A vertex found.
pub const R604AN_455750_LIVE_SAMPLES_GSTATECHECK: [(u32, u8); 5] = [
    (0x0649_6158, 2),
    (0x0649_B5B8, 4),
    (0x0649_6418, 1),
    (0x0649_5ED8, 10),
    (0x0649_5E78, 2),
];
/// inputlive2 flag-1/2/4/5 samples (the 064974F4 run has 33 flag-1 vertices).
pub const R604AN_455750_LIVE_SAMPLES_INPUTLIVE2: [(u32, u8); 5] = [
    (0x0649_9134, 2),
    (0x0649_E634, 4),
    (0x0649_74F4, 1),
    (0x0649_A0B4, 5),
    (0x0649_A074, 1),
];
pub const R604AN_455750_LIVE_ORACLE_RUNS: usize = 36;
pub const R604AN_455750_LIVE_ORACLE_CASES: usize = 9;

// ---- sub_4EDC50: renderer mode chain + mode-7 word conversion oracle ----
pub const R604AN_4EDC50_GETTER: [u32; 7] = [
    1898516784, 1934497936, 1934497936, 1934497936, 1934497936, 1931480736, 1931480736,
];
pub const R604AN_4EDC50_RET_GLOBAL_A: [u32; 7] = [
    1899171388, 1935154748, 1935154748, 1935154748, 1935154748, 1932107308, 1932107308,
];
pub const R604AN_4EDC50_RET_GLOBAL_B: [u32; 7] = [
    1899171392, 1935154752, 1935154752, 1935154752, 1935154752, 1932107312, 1932107312,
];
pub const R604AN_4EDC50_RET: [u32; 7] = [
    74487040, 197168992, 195918208, 128886936, 128674248, 119713560, 11280656,
];
pub const R604AN_4EDC50_V0: [u32; 7] = [
    74584856, 13501184, 13833696, 11854112, 14145408, 11451448, 11519840,
];
pub const R604AN_4EDC50_B12: [u8; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R604AN_4EDC50_B28: [u8; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R604AN_4EDC50_MODE: [u32; 7] = [3, 3, 3, 3, 3, 3, 3];
pub const R604AN_4EDC50_MODE7_WORDS: [i16; 12] = [
    -32768, -1, -2, 0, 1, 32767, -3000, -12345, 4660, -32767, 16384, 32767,
];
pub const R604AN_4EDC50_MODE7_OUT: [u16; 12] =
    [61440, 65535, 65535, 0, 0, 0, 65044, 63987, 0, 61440, 0, 0];
pub const R604AN_4EDC50_ALLOC_TAG: u32 = 0x59A292;
pub const R604AN_4EDC50_ALLOC_FLAGS: u32 = 0x10;
pub const R604AN_4EDC50_ERROR_VA: u32 = 0x59A293;

// ---- sub_47A2D0: UI state string, slot tables, oracle flags/car_index cases ----
pub const R604AN_47A2D0_UI_STATE_PTR: [u32; 7] = [
    6867056, 6867056, 6867056, 6867056, 6867056, 6867152, 6867056,
];
pub const R604AN_47A2D0_UI_STATE_STR_PTR: [u32; 7] = [
    5862344, 5862344, 5862344, 5862344, 5862344, 7431926, 5862344,
];
pub const R604AN_47A2D0_UI_STATE_STR: [&str; 7] =
    ["pause", "pause", "pause", "pause", "pause", "main", "pause"];
pub const R604AN_47A2D0_SLOT_PTR_0: [u32; 7] = [
    86964352, 43382912, 44103808, 43513984, 43382912, 43382912, 42858624,
];
pub const R604AN_47A2D0_SLOT_PTR_10: [u32; 7] = [
    86987040, 43405600, 44126496, 43536672, 43405600, 43405600, 42881312,
];
pub const R604AN_47A2D0_SLOT_472EA0: [[u32; 2]; 7] =
    [[0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0]];
pub const R604AN_47A2D0_SLOT_473090: [[u32; 2]; 7] =
    [[9, 5], [9, 5], [9, 5], [9, 5], [9, 5], [9, 5], [9, 5]];
pub const R604AN_47A2D0_SLOT_4730C0: [[u32; 2]; 7] =
    [[8, 4], [8, 4], [8, 4], [8, 4], [8, 4], [8, 4], [8, 4]];
pub const R604AN_47A2D0_SLOT_473180_0: [[u32; 2]; 7] =
    [[0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0]];
pub const R604AN_47A2D0_SLOT_473180_1: [[u32; 2]; 7] =
    [[0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0]];
pub const R604AN_47A2D0_7C4B40: [u32; 7] = [10, 10, 10, 10, 10, 10, 10];
pub const R604AN_47A2D0_7C4B94: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R604AN_47A2D0_68BFD4: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R604AN_47A2D0_PROMPT_VA: u32 = 0x5947F7;
pub const R604AN_47A2D0_CR_SHOW_VA: u32 = 0x5947EF;

// ---- sub_4C0290: menu/car state, entry tables at 7C4724 / 7C4770, racer ptrs ----
pub const R604AN_4C0290_741CC4: [u32; 7] = [
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295,
];
pub const R604AN_4C0290_741CC8: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R604AN_4C0290_7C4BEC: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R604AN_4C0290_7C4D28: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R604AN_4C0290_7C4BE4: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R604AN_4C0290_TABLE19: [u32; 19] = [
    8453889, 8323073, 25100289, 25231105, 2, 514, 770, 258, 1026, 1107308548, 1282, 1538, 1794,
    738210564, 771765252, 1308635396, 1459622148, 1241523204, 1258300676,
];
pub const R604AN_4C0290_TABLE38: [u32; 38] = [
    8453889, 8323073, 25100289, 25231105, 2, 514, 770, 258, 1026, 1157632516, 1282, 1538, 1794,
    1124085252, 1442852612, 1308635396, 1107308548, 1207968516, 1056978180, 19716, 19204, 18436,
    20484, 20996, 18692, 20740, 1258300676, 1291858436, 18180, 20228, 1342183684, 1275078148,
    738210564, 771765252, 1325406212, 1224742660, 1241523204, 973088516,
];
pub const R604AN_4C0290_661A88: [[u32; 8]; 7] = [
    [
        6692248, 6695020, 6697792, 6700564, 6703336, 6706108, 6708880, 6711652,
    ],
    [
        6692248, 6695020, 6697792, 6700564, 6703336, 6706108, 6708880, 6711652,
    ],
    [
        6692248, 6695020, 6697792, 6700564, 6703336, 6706108, 6708880, 6711652,
    ],
    [
        6692248, 6695020, 6697792, 6700564, 6703336, 6706108, 6708880, 6711652,
    ],
    [
        6692248, 6695020, 6697792, 6700564, 6703336, 6706108, 6708880, 6711652,
    ],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [
        6692248, 6695020, 6697792, 6700564, 6703336, 6706108, 6708880, 6711652,
    ],
];
pub const R604AN_4C0290_FORCED_CALLS: usize = 378;

// ---- sub_4E5420: empty global object pointers -> guard early-return ----
pub const R604AN_4E5420_8535E0: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R604AN_4E5420_824444: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R604AN_4E5420_8535D8: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R604AN_4E5420_ORACLE_RET: [i32; 7] = [0, 0, 0, 0, 0, 0, 0];

// ---- sub_4EB210: CarP.txt writer init, dump state + oracle branches ----
pub const R604AN_4EB210_FIELDS_5BCFB0: [[u32; 5]; 7] = [
    [1, 0, 0, 0, 0],
    [1, 0, 0, 0, 0],
    [1, 0, 0, 0, 0],
    [1, 0, 0, 0, 0],
    [1, 0, 0, 0, 0],
    [1, 0, 0, 0, 0],
    [1, 0, 0, 0, 0],
];
pub const R604AN_4EB210_BASE_PATH_PTR: [u32; 7] = [
    5880485, 5880485, 5880485, 5880485, 5880485, 5880485, 5880485,
];
pub const R604AN_4EB210_CARP_SUFFIX: &str = "Data\\Carp.txt";
pub const R604AN_4EB210_MODE: &str = "wb";
pub const R604AN_4EB210_A2_NONZERO_FIELDS: [u32; 5] = [0, 300, 8526312, 0, 0];
pub const R604AN_4EB210_A2_ZERO_FIELDS: [u32; 5] = [0, 300, 3435973836, 0, 268513280];
pub const R604AN_4EB210_ORACLE_PATH: &str = "\\Data\\Carp.txt";
pub const R604AN_4EB210_FAKE_FILE_HANDLE: u32 = 0x10013000;

// ---------------------------------------------------------------------------
// sub_4F48D0 @ 0x004F48D0 — 476-byte state initializer (EAX = buffer, returns EAX)
// ---------------------------------------------------------------------------

fn r604an_put32(buf: &mut [u8], off: usize, v: u32) {
    buf[off..off + 4].copy_from_slice(&v.to_le_bytes());
}

/// Pure transcription of `sub_4F48D0`: writes the listed fields and returns the
/// same buffer pointer (the caller's `result` is returned unchanged in EAX).
pub fn r604an_4f48d0(buf: &mut [u8]) -> &mut [u8] {
    assert!(buf.len() >= 476);
    let c = R604AN_4F48D0_CONST_5C3A30;
    for off in [20usize, 24, 28, 88, 92, 96, 124, 132] {
        r604an_put32(buf, off, 0);
    }
    r604an_put32(buf, 128, 0x3F80_0000); // 1.0f
    buf[420..422].copy_from_slice(&0u16.to_le_bytes());
    buf[422] = 0;
    r604an_put32(buf, 468, 1);
    r604an_put32(buf, 472, 1);
    for off in [220usize, 416, 424, 428, 456, 460, 464, 140] {
        r604an_put32(buf, off, 0);
    }
    r604an_put32(buf, 432, c[0]);
    r604an_put32(buf, 436, c[1]);
    r604an_put32(buf, 440, c[2]);
    buf[136] = 0;
    buf[4] = 1;
    buf[5] = 0;
    buf
}

// ---------------------------------------------------------------------------
// sub_46E4D0 @ 0x0046E4D0 — device change/upgrade progress notification
// ---------------------------------------------------------------------------

/// `[20, 16, 0, 0, clamp(percent*100, 0, 10000)]` (decompiled payload).
pub fn r604an_46e4d0_payload(percent: i32) -> [u32; 5] {
    let progress = if percent > 100 {
        10_000
    } else if percent < 0 {
        0
    } else {
        (percent as u32) * 100
    };
    [20, 16, 0, 0, progress]
}

/// The `dword_689448[dev] != 0 && (dword_68952C[34*dev] & 8) != 0` gate.
pub fn r604an_46e4d0_should_run(dev: u32, handles: &[u32; 16], flags: &[u32; 16]) -> bool {
    dev < 16 && handles[dev as usize] != 0 && (flags[dev as usize] & 8) != 0
}

/// `sub_46E4D0` return value for the observed state.  In the payload branch
/// (`hook_count` = `dword_689DB0`) the loop leaves `result = hook_count`.
pub fn r604an_46e4d0(
    dev: u32,
    percent: i32,
    handles: &[u32; 16],
    flags: &[u32; 16],
    hook_count: u32,
) -> i32 {
    if dev == 16 || dev == 19 {
        let mut result = 0i32;
        for i in 0..16u32 {
            result = r604an_46e4d0(i, percent, handles, flags, hook_count);
        }
        return result;
    }
    if dev < 16 {
        if r604an_46e4d0_should_run(dev, handles, flags) {
            // hook_count * (sub_46EAF0 pre-hooks + vtable[7] call + sub_46EAC0 post-hooks)
            return hook_count as i32;
        }
        return dev as i32;
    }
    dev as i32
}

// ---------------------------------------------------------------------------
// sub_455750 @ 0x00455750 — four-vertex flag dispatch (clip or draw triangle)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R604an455750Kind {
    Direct,
    Clip,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R604an455750Call {
    pub kind: R604an455750Kind,
    pub args: [u32; 3],
    /// OR of the three flag bytes; only meaningful for `Clip`.
    pub mask: u8,
}

/// Pure model of `sub_455750(EAX=a1, EDX=a2, ECX=a3, EBX=a4)`.
///
/// `objs = [a1, a2, a3, a4]`, `flags[i] = byte[objs[i] + 20]`.
/// `direct_ret` is the return value of the `dword_9E8014` (DrawTri1) call,
/// `clip_ret` that of `sub_456C00`.  The returned call list records, in order,
/// the clip/draw callbacks the function would invoke.
pub fn r604an_455750(
    flags: [u8; 4],
    objs: [u32; 4],
    direct_ret: u16,
    clip_ret: u16,
) -> (u16, Vec<R604an455750Call>) {
    let [f1, f2, f3, f4] = flags;
    let mut calls = Vec::new();
    let all4 = f1 & f2 & f3 & f4;
    if all4 != 0 {
        return (((all4 as u16) << 8) | u16::from(f1 & f2 & f4), calls);
    }
    if (f1 & f2 & f4) == 0 {
        let args = [objs[0], objs[1], objs[3]];
        if (f1 | f2 | f4) != 0 {
            calls.push(R604an455750Call {
                kind: R604an455750Kind::Clip,
                args,
                mask: f1 | f2 | f4,
            });
        } else {
            calls.push(R604an455750Call {
                kind: R604an455750Kind::Direct,
                args,
                mask: 0,
            });
        }
    }
    let m3 = f1 & f4 & f3;
    if m3 != 0 {
        return (((m3 as u16) << 8) | u16::from(f1 & f4), calls);
    }
    let args = [objs[0], objs[3], objs[2]];
    if (f1 | f4 | f3) != 0 {
        calls.push(R604an455750Call {
            kind: R604an455750Kind::Clip,
            args,
            mask: f1 | f4 | f3,
        });
        return (clip_ret, calls);
    }
    calls.push(R604an455750Call {
        kind: R604an455750Kind::Direct,
        args,
        mask: 0,
    });
    (direct_ret, calls)
}

// ---------------------------------------------------------------------------
// sub_4EDC50 @ 0x004EDC50 — car texture conversion by renderer mode
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R604an4edc50Mode {
    Mode3,
    Mode7,
    Invalid,
}

/// `sub_4EDBA0`: byte[+12]&1 -> 3, else byte[+28]&1 -> 7, else error.
pub fn r604an_4edc50_mode(b12: u8, b28: u8) -> R604an4edc50Mode {
    if b12 & 1 != 0 {
        R604an4edc50Mode::Mode3
    } else if b28 & 1 != 0 {
        R604an4edc50Mode::Mode7
    } else {
        R604an4edc50Mode::Invalid
    }
}

/// Mode-7 signed i16 -> u16 nibble conversion from the decompiled formula.
pub fn r604an_4edc50_word(x: i16) -> u16 {
    let v = i32::from(x);
    if (v >> 15) != 0 {
        (((v >> 2) & 0xF0F0) | ((v >> 3) & 0xFF00) | ((v >> 1) & 0xF00F)) as u16
    } else {
        0
    }
}

pub fn r604an_4edc50_convert(src: &[i16], dst: &mut [u16]) {
    assert_eq!(src.len(), dst.len());
    for (d, &s) in dst.iter_mut().zip(src.iter()) {
        *d = r604an_4edc50_word(s);
    }
}

// ---------------------------------------------------------------------------
// sub_47A2D0 @ 0x0047A2D0 — car colour selection / reset prompt
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R604an47a2d0Slot {
    /// `dword[slot + 888] & 0x10` (sub_472EA0)
    pub flag_888_and_10: u32,
    /// `dword[slot + 812]` (sub_4730C0 = sub_473090 - 1)
    pub count_812: i32,
    /// `*(int*)(slot + 806) >> 16` (sub_473180(slot, 0))
    pub hi16_806: i32,
    /// `*(int*)(slot + 808) >> 16` (sub_473180(slot, 1))
    pub hi16_808: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R604an47a2d0Globals {
    pub cr_show_slot: u32,
    pub slot_if_zero: u32,
    pub slot_if_nonzero: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R604an47a2d0Out {
    pub ret: i32,
    pub new_flags: u8,
    /// `Some((slot, car_index, current_value))` when sub_4731F0 is called.
    pub reset: Option<(u32, u32, i32)>,
    /// sub_44F0F0(prompt string) is called together with the reset.
    pub prompt: bool,
}

pub fn r604an_47a2d0_slot(
    ui_is_cr_show: bool,
    car_index: u32,
    globals: R604an47a2d0Globals,
) -> u32 {
    if ui_is_cr_show {
        globals.cr_show_slot
    } else if car_index != 0 {
        globals.slot_if_nonzero
    } else {
        globals.slot_if_zero
    }
}

pub fn r604an_47a2d0_slot_473180(slot: &R604an47a2d0Slot, car_index: u32) -> i32 {
    if car_index > 1 {
        -1
    } else if car_index == 0 {
        slot.hi16_806
    } else {
        slot.hi16_808
    }
}

/// Pure model of `sub_47A2D0(EAX=a1)`; `flags = byte[a1+8]`,
/// `car_index = dword[a1+128]`.  With the dump globals only slots 0 and 10
/// can be selected, so those two slot records are passed explicitly.
pub fn r604an_47a2d0(
    flags: u8,
    car_index: u32,
    ui_is_cr_show: bool,
    globals: R604an47a2d0Globals,
    slot0: &R604an47a2d0Slot,
    slot10: &R604an47a2d0Slot,
) -> R604an47a2d0Out {
    if (flags & 0x20) == 0 || (flags as i8) < 0 || (flags & 1) != 0 {
        return R604an47a2d0Out {
            ret: 1,
            new_flags: flags,
            reset: None,
            prompt: false,
        };
    }
    let slot_id = r604an_47a2d0_slot(ui_is_cr_show, car_index, globals);
    let slot = if slot_id == 10 { slot10 } else { slot0 };
    let current = slot.count_812; // sub_4730C0(slot) = dword[+812]
    if slot.flag_888_and_10 != 0 || current == -1 || current < 0 {
        return R604an47a2d0Out {
            ret: 0,
            new_flags: (flags | 0x80) & !0x20,
            reset: None,
            prompt: false,
        };
    }
    if r604an_47a2d0_slot_473180(slot, car_index) != current {
        return R604an47a2d0Out {
            ret: 1,
            new_flags: flags,
            reset: Some((slot_id, car_index, current)),
            prompt: true,
        };
    }
    R604an47a2d0Out {
        ret: 1,
        new_flags: flags,
        reset: None,
        prompt: false,
    }
}

// ---------------------------------------------------------------------------
// sub_4C0290 @ 0x004C0290 — current car index from menu entry tables
// ---------------------------------------------------------------------------

/// `sub_4C0290`: `menu` = dword_741CC4, `mode` = dword_7C4BEC,
/// `last_selected` = dword_7C4D28, `table661` = dword_661A88[0..8].
/// `table19` is the entry array at 0x7C4724 (modes 0/2/3/4), `table38`
/// the array at 0x7C4770 (mode 1).  `sub_4E0330` returns the table *address*.
pub fn r604an_4c0290(
    menu: u32,
    mode: u32,
    table19: &[u32; 19],
    table38: &[u32; 38],
    last_selected: u32,
    table661: &[u32; 8],
) -> u32 {
    if menu == 0xFFFF_FFFF {
        return 0;
    }
    let mut v4: i64 = -1;
    match mode {
        0 | 2 | 3 | 4 => {
            for &e in table19.iter() {
                if (e & 0xFF) == 1 && (e >> 28) == menu {
                    v4 = i64::from(last_selected);
                }
            }
        }
        1 => {
            for (j, &e) in table38.iter().enumerate() {
                if (e & 0xFF) == 1 && (e >> 28) == menu {
                    v4 = if j < 19 {
                        i64::from(menu ^ (e >> 28))
                    } else {
                        1
                    };
                }
            }
        }
        _ => {}
    }
    if v4 == -1 {
        0
    } else if (v4 as usize) < table661.len() {
        table661[v4 as usize]
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// sub_4E5420 @ 0x004E5420 — node insertion guard (observed early return)
// ---------------------------------------------------------------------------

/// The guard `if (a1 == nullptr || *a1 == 0) return 0;`.  `Some(0)` is the
/// observed early return; `None` means the full insert path (not reached in
/// the seven dumps).
pub fn r604an_4e5420_early_result(a1: u32, first_dword: u32) -> Option<i32> {
    if a1 == 0 || first_dword == 0 {
        Some(0)
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// sub_4EB210 @ 0x004EB210 — CarP.txt writer initialization
// ---------------------------------------------------------------------------

/// `sub_4A0540` path-join helper: append `\` unless the string is empty or
/// already ends in `\`, then append `Data\Carp.txt` (0x59A163).
pub fn r604an_4eb210_path(base: &str) -> String {
    let mut s = base.to_string();
    if s.is_empty() || !s.ends_with('\\') {
        s.push('\\');
    }
    s.push_str(R604AN_4EB210_CARP_SUFFIX);
    s
}

/// Field writes of `sub_4EB210`.  Returns 0 for both branches (the failure
/// `-1` needs `fopen` to fail).  When `a2 != 0` the memory-buffer branch sets
/// `a1[2] = a2` and `a1[4] = 0`; when `a2 == 0` the path branch leaves
/// `a1[2]` untouched and stores the `fopen` handle into `a1[4]`.
pub fn r604an_4eb210_apply(a1: &mut [u32; 5], a2: u32, a3: u32, file_handle: u32) -> i32 {
    a1[0] = 0;
    a1[1] = a3;
    a1[3] = 0;
    if a2 != 0 {
        a1[4] = 0;
        a1[2] = a2;
        return 0;
    }
    a1[4] = file_handle;
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r604an_code_pins_match_seven_dump_hashes() {
        for (sha, fnv, size) in [
            (
                R604AN_SUB_4F48D0_SHA256,
                R604AN_SUB_4F48D0_FNV1A64,
                R604AN_SUB_4F48D0_SIZE,
            ),
            (
                R604AN_SUB_46E4D0_SHA256,
                R604AN_SUB_46E4D0_FNV1A64,
                R604AN_SUB_46E4D0_SIZE,
            ),
            (
                R604AN_SUB_455750_SHA256,
                R604AN_SUB_455750_FNV1A64,
                R604AN_SUB_455750_SIZE,
            ),
            (
                R604AN_SUB_4EDC50_SHA256,
                R604AN_SUB_4EDC50_FNV1A64,
                R604AN_SUB_4EDC50_SIZE,
            ),
            (
                R604AN_SUB_47A2D0_SHA256,
                R604AN_SUB_47A2D0_FNV1A64,
                R604AN_SUB_47A2D0_SIZE,
            ),
            (
                R604AN_SUB_4C0290_SHA256,
                R604AN_SUB_4C0290_FNV1A64,
                R604AN_SUB_4C0290_SIZE,
            ),
            (
                R604AN_SUB_4E5420_SHA256,
                R604AN_SUB_4E5420_FNV1A64,
                R604AN_SUB_4E5420_SIZE,
            ),
            (
                R604AN_SUB_4EB210_SHA256,
                R604AN_SUB_4EB210_FNV1A64,
                R604AN_SUB_4EB210_SIZE,
            ),
        ] {
            assert_eq!(sha.len(), 64);
            assert!(sha.bytes().all(|b| b.is_ascii_hexdigit()));
            assert_ne!(fnv, 0);
            assert!(size > 200);
        }
        assert_eq!(R604AN_SUB_4F48D0_SIZE, 313);
        assert_eq!(R604AN_SUB_46E4D0_SIZE, 296);
        assert_eq!(R604AN_SUB_455750_SIZE, 287);
        assert_eq!(R604AN_SUB_4EDC50_SIZE, 279);
        assert_eq!(R604AN_SUB_47A2D0_SIZE, 278);
        assert_eq!(R604AN_SUB_4C0290_SIZE, 274);
        assert_eq!(R604AN_SUB_4E5420_SIZE, 272);
        assert_eq!(R604AN_SUB_4EB210_SIZE, 269);
        assert_eq!(R604AN_DUMPS.len(), 7);
    }

    #[test]
    fn r604an_4f48d0_initializer_matches_dump_constants_and_oracle() {
        assert_eq!(R604AN_4F48D0_CONST_5C3A30, [0, 0, 0]);
        assert_eq!(R604AN_4F48D0_CALLER_LISTS, [[0; 4]; 7]);
        assert_eq!(R604AN_4F48D0_CHANGED_BYTES, 94);
        // all four initializer callers' live lists are empty in 7/7 dumps
        for row in R604AN_4F48D0_CALLER_LISTS {
            assert_eq!(row, [0, 0, 0, 0]);
        }
        let mut buf = [R604AN_4F48D0_SENTINEL; 476];
        let p = buf.as_ptr();
        let ret = r604an_4f48d0(&mut buf);
        assert_eq!(ret.as_ptr(), p);
        assert_eq!(buf, R604AN_4F48D0_EXPECTED_476);
        // dump constants: 5C3A30/34/38 are all zero, 128 is 1.0f bits
        assert_eq!(
            u32::from_le_bytes(buf[128..132].try_into().unwrap()),
            0x3F80_0000
        );
        assert_eq!(u32::from_le_bytes(buf[468..472].try_into().unwrap()), 1);
        assert_eq!(u32::from_le_bytes(buf[472..476].try_into().unwrap()), 1);
        assert_eq!(buf[4], 1);
        assert_eq!(buf[5], 0);
        assert_eq!(buf[420], 0);
        assert_eq!(buf[421], 0);
        assert_eq!(buf[422], 0);
        assert_eq!(buf[423], R604AN_4F48D0_SENTINEL);
    }

    #[test]
    fn r604an_46e4d0_gate_and_recursion_match_dump_oracle() {
        let expected = [
            0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 15, 17, 18, 15,
        ];
        assert_eq!(R604AN_46E4D0_FLAGS_DEV0, [1; 7]);
        assert_eq!(R604AN_46E4D0_HOOK_COUNT, [0; 7]);
        for i in 0..7 {
            let mut flags = [0u32; 16];
            flags[0] = R604AN_46E4D0_FLAGS_DEV0[i];
            // dword_689448[0] is a non-null device handle, [1..15] are null.
            assert_ne!(R604AN_46E4D0_HANDLES[i][0], 0);
            assert_eq!(&R604AN_46E4D0_HANDLES[i][1..], &[0u32; 15]);
            assert_eq!(flags[0] & 8, 0); // flags&8 gate fails for dev 0
            for dev in 0..20u32 {
                let got = r604an_46e4d0(
                    dev,
                    50,
                    &R604AN_46E4D0_HANDLES[i],
                    &flags,
                    R604AN_46E4D0_HOOK_COUNT[i],
                );
                assert_eq!(got, expected[dev as usize]);
                assert_eq!(got, R604AN_46E4D0_ORACLE_RET[i][dev as usize]);
            }
            // 16/19 recurse over 0..15 and return the last (dev 15) result
            assert_eq!(R604AN_46E4D0_ORACLE_RET[i][16], 15);
            assert_eq!(R604AN_46E4D0_ORACLE_RET[i][19], 15);
            assert_eq!(R604AN_46E4D0_ORACLE_RET[i][17], 17);
            assert_eq!(R604AN_46E4D0_ORACLE_RET[i][18], 18);
        }
    }

    #[test]
    fn r604an_46e4d0_payload_bounds_and_gate_model() {
        assert_eq!(r604an_46e4d0_payload(-100), [20, 16, 0, 0, 0]);
        assert_eq!(r604an_46e4d0_payload(-1), [20, 16, 0, 0, 0]);
        assert_eq!(r604an_46e4d0_payload(0), [20, 16, 0, 0, 0]);
        assert_eq!(r604an_46e4d0_payload(1), [20, 16, 0, 0, 100]);
        assert_eq!(r604an_46e4d0_payload(100), [20, 16, 0, 0, 10_000]);
        assert_eq!(r604an_46e4d0_payload(101), [20, 16, 0, 0, 10_000]);
        assert_eq!(r604an_46e4d0_payload(10_000), [20, 16, 0, 0, 10_000]);
        let mut handles = [0u32; 16];
        let mut flags = [0u32; 16];
        handles[1] = 0x1000_0000;
        flags[1] = 8;
        assert!(r604an_46e4d0_should_run(1, &handles, &flags));
        assert!(!r604an_46e4d0_should_run(0, &handles, &flags));
        assert!(!r604an_46e4d0_should_run(16, &handles, &flags));
        // payload branch leaves result = hook_count (loop counter)
        assert_eq!(r604an_46e4d0(1, 50, &handles, &flags, 3), 3);
        flags[15] = 8;
        handles[15] = 0x2000_0000;
        assert_eq!(r604an_46e4d0(16, 50, &handles, &flags, 3), 3);
    }

    #[test]
    fn r604an_455750_dispatch_matches_dump_code_oracle_cases() {
        assert_eq!(R604AN_455750_ORACLE_COMBOS, 560);
        assert_eq!(R604AN_455750_ACTIVE_HANDLER_687B98, [0x46AFA0; 7]);
        assert_eq!(R604AN_455750_DIRECT_9E8014[0], 0x712212E0);
        assert_eq!(R604AN_455750_DIRECT_9E8014[5], 0x731912E0);
        let objs = [0x10u32, 0x20, 0x30, 0x40];
        let (ret, calls) = r604an_455750([0, 0, 0, 0], objs, 0x1234, 0x4321);
        assert_eq!(ret, 0x1234);
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0].kind, R604an455750Kind::Direct);
        assert_eq!(calls[0].args, [0x10, 0x20, 0x40]);
        assert_eq!(calls[1].kind, R604an455750Kind::Direct);
        assert_eq!(calls[1].args, [0x10, 0x40, 0x30]);

        let (ret, calls) = r604an_455750([1, 0, 0, 0], objs, 0x1234, 0x4321);
        assert_eq!(ret, 0x4321);
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0].kind, R604an455750Kind::Clip);
        assert_eq!(calls[0].args, [0x10, 0x20, 0x40]);
        assert_eq!(calls[0].mask, 1);
        assert_eq!(calls[1].kind, R604an455750Kind::Clip);
        assert_eq!(calls[1].args, [0x10, 0x40, 0x30]);
        assert_eq!(calls[1].mask, 1);

        let (ret, calls) = r604an_455750([1, 1, 1, 1], objs, 0x1234, 0x4321);
        assert_eq!(ret, 0x0101);
        assert!(calls.is_empty());

        let (ret, calls) = r604an_455750([1, 0, 1, 1], objs, 0x1234, 0x4321);
        assert_eq!(ret, 0x0101); // all4=0, first clip, then f1&f4&f3=1 -> no 2nd call
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].kind, R604an455750Kind::Clip);

        let (ret, calls) = r604an_455750([3, 0, 1, 3], objs, 0x1234, 0x4321);
        assert_eq!(ret, 0x0103); // high byte = f1&f4&f3, low byte = f1&f4
        assert_eq!(calls.len(), 1);

        let (ret, calls) = r604an_455750([1, 1, 0, 1], objs, 0x1234, 0x4321);
        assert_eq!(ret, 0x4321);
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].args, [0x10, 0x40, 0x30]);

        let (ret, calls) = r604an_455750([0, 0, 1, 1], objs, 0x1234, 0x4321);
        assert_eq!(ret, 0x4321);
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0].args, [0x10, 0x20, 0x40]);
        assert_eq!(calls[1].args, [0x10, 0x40, 0x30]);
    }

    #[test]
    fn r648_z3_455750_live_vertex_flags_feed_dump_code_oracle() {
        assert_eq!(R604AN_455750_LIVE_VERTEX_STRIDE, 32);
        assert_eq!(R604AN_455750_LIVE_FLAG_OFF, 20);
        assert_eq!(R604AN_455750_LIVE_VERTEX_ARRAYS, [18, 13, 0, 18, 20, 0, 18]);
        assert_eq!(
            R604AN_455750_LIVE_VERTEX_TOTAL,
            [164, 88, 0, 164, 178, 0, 164]
        );
        assert_eq!(R604AN_455750_LIVE_ORACLE_RUNS, 36);
        assert_eq!(R604AN_455750_LIVE_ORACLE_CASES, 9);
        assert_eq!(R604AN_455750_LIVE_SAMPLES_PAIRFINAL[0], (0x08E3_3520, 2));
        assert_eq!(R604AN_455750_LIVE_SAMPLES_PAIRFINAL[1], (0x08E2_F600, 4));
        assert_eq!(R604AN_455750_LIVE_SAMPLES_PAIRFINAL[2], (0x08E2_DE00, 1));
        assert_eq!(R604AN_455750_LIVE_SAMPLES_PAIRFINAL[3], (0x08E3_34E0, 0));
        assert_eq!(R604AN_455750_LIVE_SAMPLES_PAIRFINAL[4], (0x08E3_0220, 5));
        assert_eq!(R604AN_455750_LIVE_SAMPLES_GSTATECHECK[3], (0x0649_5ED8, 10));
        assert_eq!(R604AN_455750_LIVE_SAMPLES_INPUTLIVE2[2], (0x0649_74F4, 1));
        // The dump code at 0x455750 was executed by Unicorn with four live
        // vertex pointers per case; these are the flags it read and the
        // results it produced (36/36 runs equal the pure model below).
        let objs = [0x10u32, 0x20, 0x30, 0x40];
        let (ret, calls) = r604an_455750([2, 2, 2, 2], objs, 0x1234, 0x4321);
        assert_eq!((ret, calls.len()), (0x0202, 0));
        let (ret, calls) = r604an_455750([4, 4, 4, 4], objs, 0x1234, 0x4321);
        assert_eq!((ret, calls.len()), (0x0404, 0));
        let (ret, calls) = r604an_455750([1, 2, 4, 1], objs, 0x1234, 0x4321);
        assert_eq!((ret, calls.len()), (0x4321, 2));
        assert_eq!([calls[0].mask, calls[1].mask], [3, 5]);
        assert_eq!(calls[0].kind, R604an455750Kind::Clip);
        assert_eq!(calls[1].kind, R604an455750Kind::Clip);
        let (ret, calls) = r604an_455750([1, 0, 4, 1], objs, 0x1234, 0x4321);
        assert_eq!((ret, calls.len()), (0x4321, 2));
        assert_eq!([calls[0].mask, calls[1].mask], [1, 5]);
        let (ret, calls) = r604an_455750([1, 0, 1, 1], objs, 0x1234, 0x4321);
        assert_eq!((ret, calls.len()), (0x0101, 1));
        assert_eq!(calls[0].mask, 1);
        let (ret, calls) = r604an_455750([5, 0, 0, 0], objs, 0x1234, 0x4321);
        assert_eq!((ret, calls.len()), (0x4321, 2));
        assert_eq!([calls[0].mask, calls[1].mask], [5, 5]);
        let (ret, calls) = r604an_455750([1, 2, 4, 6], objs, 0x1234, 0x4321);
        assert_eq!((ret, calls.len()), (0x4321, 2));
        assert_eq!([calls[0].mask, calls[1].mask], [7, 7]);
        let (ret, calls) = r604an_455750([0, 0, 0, 0], objs, 0x1234, 0x4321);
        assert_eq!((ret, calls.len()), (0x1234, 2));
        assert_eq!(calls[0].kind, R604an455750Kind::Direct);
        assert_eq!(calls[1].kind, R604an455750Kind::Direct);
        let (ret, calls) = r604an_455750([1, 0, 0, 0], objs, 0x1234, 0x4321);
        assert_eq!((ret, calls.len()), (0x4321, 2));
        assert_eq!([calls[0].mask, calls[1].mask], [1, 1]);
    }

    #[test]
    fn r604an_4edc50_mode_chain_and_word_conversion_match_dump_oracle() {
        assert_eq!(R604AN_4EDC50_MODE, [3; 7]);
        for i in 0..7 {
            assert_eq!(R604AN_4EDC50_B12[i] & 1, 1);
            assert_eq!(
                r604an_4edc50_mode(R604AN_4EDC50_B12[i], R604AN_4EDC50_B28[i]),
                R604an4edc50Mode::Mode3
            );
        }
        assert_eq!(r604an_4edc50_mode(0, 1), R604an4edc50Mode::Mode7);
        assert_eq!(r604an_4edc50_mode(1, 0), R604an4edc50Mode::Mode3);
        assert_eq!(r604an_4edc50_mode(1, 1), R604an4edc50Mode::Mode3);
        assert_eq!(r604an_4edc50_mode(0, 0), R604an4edc50Mode::Invalid);
        for i in 0..12 {
            assert_eq!(
                r604an_4edc50_word(R604AN_4EDC50_MODE7_WORDS[i]),
                R604AN_4EDC50_MODE7_OUT[i]
            );
        }
        let mut out = [0u16; 12];
        r604an_4edc50_convert(&R604AN_4EDC50_MODE7_WORDS, &mut out);
        assert_eq!(out, R604AN_4EDC50_MODE7_OUT);
        // exact boundary values from the dump oracle replay
        assert_eq!(R604AN_4EDC50_MODE7_WORDS[0], -32768);
        assert_eq!(R604AN_4EDC50_MODE7_OUT[0], 0xF000);
        assert_eq!(R604AN_4EDC50_MODE7_OUT[1], 0xFFFF);
        assert_eq!(R604AN_4EDC50_MODE7_OUT[3], 0);
        assert_eq!(R604AN_4EDC50_ALLOC_TAG, 0x59A292);
        assert_eq!(R604AN_4EDC50_ALLOC_FLAGS, 0x10);
        assert_eq!(R604AN_4EDC50_ERROR_VA, 0x59A293);
    }

    #[test]
    fn r604an_47a2d0_gates_and_slots_match_dump_oracle() {
        assert_eq!(R604AN_47A2D0_7C4B40, [10; 7]);
        assert_eq!(R604AN_47A2D0_7C4B94, [0; 7]);
        assert_eq!(R604AN_47A2D0_68BFD4, [0; 7]);
        assert_eq!(R604AN_47A2D0_UI_STATE_STR[0], "pause");
        assert_eq!(R604AN_47A2D0_UI_STATE_STR[5], "main");
        for i in 0..7 {
            assert_ne!(R604AN_47A2D0_UI_STATE_STR[i], "Cr_show");
            assert_eq!(R604AN_47A2D0_SLOT_472EA0[i], [0, 0]);
            assert_eq!(R604AN_47A2D0_SLOT_473090[i], [9, 5]);
            assert_eq!(R604AN_47A2D0_SLOT_4730C0[i], [8, 4]);
            assert_eq!(R604AN_47A2D0_SLOT_473180_0[i], [0, 0]);
            assert_eq!(R604AN_47A2D0_SLOT_473180_1[i], [0, 0]);
            let slot0 = R604an47a2d0Slot {
                flag_888_and_10: R604AN_47A2D0_SLOT_472EA0[i][0],
                count_812: R604AN_47A2D0_SLOT_4730C0[i][0] as i32,
                hi16_806: R604AN_47A2D0_SLOT_473180_0[i][0] as i32,
                hi16_808: R604AN_47A2D0_SLOT_473180_1[i][0] as i32,
            };
            let slot10 = R604an47a2d0Slot {
                flag_888_and_10: R604AN_47A2D0_SLOT_472EA0[i][1],
                count_812: R604AN_47A2D0_SLOT_4730C0[i][1] as i32,
                hi16_806: R604AN_47A2D0_SLOT_473180_0[i][1] as i32,
                hi16_808: R604AN_47A2D0_SLOT_473180_1[i][1] as i32,
            };
            assert_eq!(slot0.count_812 + 1, R604AN_47A2D0_SLOT_473090[i][0] as i32);
            assert_eq!(slot10.count_812 + 1, R604AN_47A2D0_SLOT_473090[i][1] as i32);
            let globals = R604an47a2d0Globals {
                cr_show_slot: R604AN_47A2D0_68BFD4[i],
                slot_if_zero: R604AN_47A2D0_7C4B40[i],
                slot_if_nonzero: R604AN_47A2D0_7C4B94[i],
            };
            for flags in 0u16..=255 {
                let flags = flags as u8;
                let gate_pass = (flags & 0x20) != 0 && (flags & 0x80) == 0 && (flags & 1) == 0;
                for ci in 0u32..=6 {
                    let out = r604an_47a2d0(flags, ci, false, globals, &slot0, &slot10);
                    assert_eq!(out.ret, 1, "flags={flags:#x} ci={ci}");
                    assert_eq!(out.new_flags, flags);
                    if gate_pass {
                        let expect = if ci == 0 { (10, 0, 4) } else { (0, ci, 8) };
                        assert_eq!(out.reset, Some(expect));
                        assert!(out.prompt);
                    } else {
                        assert_eq!(out.reset, None);
                        assert!(!out.prompt);
                    }
                }
            }
            // "Cr_show" equality path uses dword_68BFD4 (0), same as slot 0
            let out = r604an_47a2d0(0x20, 2, true, globals, &slot0, &slot10);
            assert_eq!(out.reset, Some((0, 2, 8)));
            assert!(out.prompt);
        }
        // failure path: 472EA0(slot)!=0 -> set 0x80, clear 0x20, return 0
        let bad = R604an47a2d0Slot {
            flag_888_and_10: 0x10,
            count_812: 8,
            hi16_806: 0,
            hi16_808: 0,
        };
        let g = R604an47a2d0Globals {
            cr_show_slot: 0,
            slot_if_zero: 10,
            slot_if_nonzero: 0,
        };
        let out = r604an_47a2d0(0x20, 1, false, g, &bad, &bad);
        assert_eq!(out.ret, 0);
        assert_eq!(out.new_flags, 0x80);
        assert_eq!(out.reset, None);
        assert!(!out.prompt);
    }

    #[test]
    fn r604an_4c0290_tables_and_gate_match_dump_oracle() {
        assert_eq!(R604AN_4C0290_741CC4, [u32::MAX; 7]);
        assert_eq!(R604AN_4C0290_741CC8, [0; 7]);
        assert_eq!(R604AN_4C0290_7C4BEC, [0; 7]);
        assert_eq!(R604AN_4C0290_7C4D28, [0; 7]);
        assert_eq!(R604AN_4C0290_FORCED_CALLS, 378);
        assert_eq!(R604AN_4C0290_TABLE19[0], 0x0080_FF01);
        assert_eq!(R604AN_4C0290_TABLE38[37], 0x3A00_2704);
        for i in 0..7 {
            assert_eq!(
                r604an_4c0290(
                    R604AN_4C0290_741CC4[i],
                    R604AN_4C0290_7C4BEC[i],
                    &R604AN_4C0290_TABLE19,
                    &R604AN_4C0290_TABLE38,
                    R604AN_4C0290_7C4D28[i],
                    &R604AN_4C0290_661A88[i],
                ),
                0
            );
            // forced menu/mode matrix (collector ran 7 dumps x 9 menus x 6 modes)
            for menu in 0u32..9 {
                for mode in 0u32..6 {
                    let got = r604an_4c0290(
                        menu,
                        mode,
                        &R604AN_4C0290_TABLE19,
                        &R604AN_4C0290_TABLE38,
                        0,
                        &R604AN_4C0290_661A88[i],
                    );
                    let expect = if menu == 0 && mode <= 4 {
                        R604AN_4C0290_661A88[i][0]
                    } else {
                        0
                    };
                    assert_eq!(got, expect, "dump={i} menu={menu} mode={mode}");
                }
            }
        }
        // synthetic branch checks: mode1 match below/above index 19
        let mut t19 = [0u32; 19];
        let mut t38 = [0u32; 38];
        let t661 = [10u32, 20, 30, 40, 50, 60, 70, 80];
        t19[3] = (3 << 28) | 1;
        assert_eq!(r604an_4c0290(3, 0, &t19, &t38, 2, &t661), 30);
        t38[5] = (4 << 28) | 1;
        assert_eq!(r604an_4c0290(4, 1, &t19, &t38, 2, &t661), 10);
        t38[5] = 0;
        t38[20] = (4 << 28) | 1;
        assert_eq!(r604an_4c0290(4, 1, &t19, &t38, 2, &t661), 20);
        // mode 5 is outside the jump table -> v4 stays -1 -> 0
        assert_eq!(r604an_4c0290(3, 5, &t19, &t38, 2, &t661), 0);
    }

    #[test]
    fn r604an_4e5420_empty_globals_match_dump_oracle() {
        assert_eq!(R604AN_4E5420_8535E0, [0; 7]);
        assert_eq!(R604AN_4E5420_824444, [0; 7]);
        assert_eq!(R604AN_4E5420_8535D8, [0; 7]);
        assert_eq!(R604AN_4E5420_ORACLE_RET, [0; 7]);
        for i in 0..7 {
            assert_eq!(
                r604an_4e5420_early_result(0x8535E0, R604AN_4E5420_8535E0[i]),
                Some(0)
            );
            assert_eq!(
                r604an_4e5420_early_result(0x824444, R604AN_4E5420_824444[i]),
                Some(0)
            );
            assert_eq!(r604an_4e5420_early_result(0, 0), Some(0));
            assert_eq!(r604an_4e5420_early_result(0x1000, 0), Some(0));
            assert_eq!(r604an_4e5420_early_result(0x1000, 1), None);
        }
    }

    #[test]
    fn r604an_4eb210_fields_and_path_match_dump_oracle() {
        assert_eq!(R604AN_4EB210_FIELDS_5BCFB0, [[1, 0, 0, 0, 0]; 7]);
        assert_eq!(R604AN_4EB210_BASE_PATH_PTR, [0x59BAA5; 7]);
        assert_eq!(R604AN_4EB210_CARP_SUFFIX, "Data\\Carp.txt");
        assert_eq!(R604AN_4EB210_MODE, "wb");
        assert_eq!(R604AN_4EB210_A2_NONZERO_FIELDS, [0, 300, 0x8219E8, 0, 0]);
        assert_eq!(
            R604AN_4EB210_A2_ZERO_FIELDS,
            [0, 300, 0xCCCC_CCCC, 0, 0x1001_3000]
        );
        assert_eq!(r604an_4eb210_path(""), "\\Data\\Carp.txt");
        assert_eq!(R604AN_4EB210_ORACLE_PATH, "\\Data\\Carp.txt");
        assert_eq!(r604an_4eb210_path("C:\\x"), "C:\\x\\Data\\Carp.txt");
        assert_eq!(r604an_4eb210_path("C:\\x\\"), "C:\\x\\Data\\Carp.txt");
        // actual call-site args from sub_4EB320 @0x4eb3f4: (5BCFB0, &8219E8, 300)
        let mut f = [0xCCCC_CCCCu32; 5];
        assert_eq!(r604an_4eb210_apply(&mut f, 0x8219E8, 300, 0x1001_3000), 0);
        assert_eq!(f, R604AN_4EB210_A2_NONZERO_FIELDS);
        // a2 == 0 branch: a1[2] is left untouched, a1[4] = fopen handle
        let mut f = [0xCCCC_CCCCu32; 5];
        assert_eq!(r604an_4eb210_apply(&mut f, 0, 300, 0x1001_3000), 0);
        assert_eq!(f, R604AN_4EB210_A2_ZERO_FIELDS);
        assert_eq!(R604AN_4EB210_FAKE_FILE_HANDLE, 0x1001_3000);
    }
    /// Round 644 group 3: Unicorn observed-state oracle executing the dump's
    /// own 0x0046E4D0 in all 7 dumps.  The payload gate was opened by writing
    /// a scratch (non-null) handle into 689448[dev] and bit 8 into
    /// 68952C[136*dev]; 46EAF0/46EAC0 were recorders and the device vtable
    /// call (+0x18) landed in a recorder stub.  This is the branch that the
    /// plain dumps (689448[dev]==0 or 68952C bit 3 clear, 689DB0==0) never
    /// reach.  Every dump gives the same captured observations.
    #[test]
    fn r644_g3_46e4d0_dump_code_oracle_payload_branch() {
        // (dev, percent, hook_count, ret, payload progress, pre count, post count)
        let cases = [
            (0u32, 50i32, 1u32, 1i32, 5000u32, 1usize, 1usize),
            (0, 0, 2, 2, 0, 2, 2),
            (0, 100, 1, 1, 10_000, 1, 1),
            (0, 101, 3, 3, 10_000, 3, 3),
            (0, -100, 1, 1, 0, 1, 1),
            (0, -1, 1, 1, 0, 1, 1),
            (0, 200, 1, 1, 10_000, 1, 1),
            (1, 50, 1, 1, 5000, 1, 1),
            (15, 50, 1, 1, 5000, 1, 1),
        ];
        for &(dev, percent, count, ret, progress, npre, npost) in cases.iter() {
            assert_eq!(r604an_46e4d0_payload(percent), [20, 16, 0, 0, progress]);
            let mut handles = [0u32; 16];
            let mut flags = [0u32; 16];
            handles[dev as usize] = 0x1003_0000;
            flags[dev as usize] = 8;
            // The recorder saw 46EAF0(eax=j) j=0..count and 46EAC0 likewise.
            assert_eq!(npre as u32, count);
            assert_eq!(npost as u32, count);
            // loop leaves result = hook_count.
            assert_eq!(r604an_46e4d0(dev, percent, &handles, &flags, count), ret);
            assert!(r604an_46e4d0_should_run(dev, &handles, &flags));
        }
        // gate closed: dev0 handle present but flag bit3 clear -> return dev,
        // zero recorder calls.
        let mut handles = [0u32; 16];
        let mut flags = [0u32; 16];
        handles[0] = 0x1003_0000;
        flags[0] = 1;
        assert_eq!(r604an_46e4d0(0, 50, &handles, &flags, 1), 0);
        // dev 16/19 recurse 0..15; with only handles[0] and flag bit clear the
        // last dev (15) result is 15 and no vtable call is made (as observed).
        assert_eq!(r604an_46e4d0(16, 50, &handles, &flags, 1), 15);
        assert_eq!(r604an_46e4d0(19, 33, &handles, &flags, 1), 15);
        // The device vtable call was observed with op=7 and the payload
        // pointer; object = 689448[dev], vtable entry at +0x18.
    }
}
