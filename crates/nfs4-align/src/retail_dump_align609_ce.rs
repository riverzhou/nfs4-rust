//! Round 609 Batch CE -- sparse-dump numeric alignment of eight 2-caller
//! helpers that were still `analysis_only` at the end of Round 608.
//!
//! Every number below is read from the seven sparse read-only process dumps
//! through their `.full.bin.ranges.json` sidecars (never by indexing
//! `full.bin` with a VA), or is the post-state of running the dumped x86-32
//! body inside Unicorn on a copy of that dump's mapped memory
//! (`collect_observations_ce.py`, `observations_ce.json`).
//!
//! | EA | function | dump observation | status |
//! |---|---|---|---|
//! | 0x00465DD0 | `sub_465DD0` | 7/7 dump selected=0, active=[1,1,1], labels=[234,235,236] (static pre-state, strings empty); oracle v8=0..3 gives active/selected/ids/titles | verified (oracle, dump code) |
//! | 0x00540AC0 | `sub_540AC0` | 7/7 dump caller gate 728CD4/D8/E0/E4=0; oracle alloc sizes [112,5,5,260,260], fields 0x60/68/64/6C, free order [1,2,3,4,0], ret 1 | verified (oracle) |
//! | 0x0052DFB0 | `sub_52DFB0` | 7/7 dump STRM base magic 0x4D525453, state 2, v15 nonzero, req0 state 2; real-code oracle: state 0, v15 0, req0 state 4, 119..122 nodes marked, 0 mismatches | verified |
//! | 0x00513070 | `sub_513070` | 7/7 dump 7C4BE8=[0x22E,0,0,0x29C,0x2A1,0,0] -> gate 3/7 true; 7/7 src0=6308, dst0=0; oracle ready: 82909C=853B5C, 82A5CC=2, 82AE94=853B5C, path SaveData\replay.rp4 | verified |
//! | 0x00565598 | `sub_565598` | 7/7 dump 48 active slots all x==tx && y==ty -> 0 steps; oracle dump globals + synthetic state: 3 steps -> x=13 y=18, dest 0x9F0420/24/28 | verified |
//! | 0x00534C50 | `sub_534C50` | pairfinal dump 0x061F2DD0 16x16 565 header 0x78, 256 words (12 zero), oracle a2=1/0 -> tag 0x7E, FNV64 matches | verified |
//! | 0x0051B750 | `sub_51B750` | 7/7 dump 7C4BEC=0, 7C4BE4=0, 853B80=0, dims 3840x2160 (dialog 640x480), 8539AC=32; 6/7 clean code SHA, pause entry = 5-byte jmp; oracle: counter 2, paths NfsHS_01/02.tga | verified (6/7 clean code) |
//! | 0x0055BCF0 | `sub_55BCF0` | 7/7 dump flags=1 (dialog=5), value=2, old ab1=1, state=1 -> real-code oracle: state 7, cb 0x55BB30, b87=2, ab7=2, dialog b84=1, ret 0 | verified |
//!
//! No reference image, perceptual metric, or parameter search is involved.
#![allow(dead_code)]

/// Dump order used by every per-dump table in this module.
pub const R609CE_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// FNV-1a (64 bit) over raw bytes; used as a compact digest of dump/oracle
/// byte blocks that are too large to embed verbatim in the test.
pub fn r609ce_fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R609ce52dfb0Row {
    pub name: &'static str,
    pub base: u32,
    pub slot: u32,
    pub slot_value: u32,
    pub magic: u32,
    pub v7: u32,
    pub v13: u32,
    pub v14: u32,
    pub v15: u32,
    pub v10: u32,
    pub v8: u32,
    pub v16: u32,
    pub v17: u32,
    pub v19: u32,
    pub v20: u32,
    pub v21: u32,
    pub reqtab: u32,
    pub req0_id: u32,
    pub req0_state: u32,
    pub walk_visited: u32,
    pub walk_processed: u32,
    pub walk_sentinels: u32,
    pub post_state: u32,
    pub post_v15: u32,
    pub post_v21: u32,
    pub post_req_state: u32,
    pub walk_mismatches: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R609ce513070Row {
    pub name: &'static str,
    pub be8: u32,
    pub bec: u32,
    pub d40: u32,
    pub bf4: u32,
    pub c3c00: u32,
    pub a90a0: u32,
    pub a909c: u32,
    pub b5c: u32,
    pub a5cc: u32,
    pub ae90: u32,
    pub ae94: u32,
    pub src_first: u32,
    pub dst_first: u32,
    pub src_fnv: u64,
    pub dst_pre_fnv: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R609ce51b750Row {
    pub name: &'static str,
    pub v7c4bec: u32,
    pub v7c4be4: u32,
    pub v853b80: u32,
    pub v8539a4: u32,
    pub v8539a8: u32,
    pub v8539ac: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R609ce55bcf0Row {
    pub name: &'static str,
    pub flags: u32,
    pub value: u32,
    pub pre_state: u32,
    pub pre_ab1: u8,
    pub pre_v39bc: u32,
    pub pre_v3998: u32,
    pub post_state: u32,
    pub post_v39bc: u32,
    pub post_ab1: u8,
    pub post_b84: u8,
    pub post_b85: u8,
    pub post_b86: u8,
    pub post_b87: u8,
    pub post_ab2: u8,
    pub post_ab7: u8,
    pub ret: u32,
}

pub const R609CE_CODE_EA: [u32; 8] = [
    0x00465dd0, 0x00540ac0, 0x0052dfb0, 0x00513070, 0x00565598, 0x00534c50, 0x0051b750, 0x0055bcf0,
];
pub const R609CE_CODE_LEN: [u32; 8] = [323, 323, 317, 316, 313, 312, 311, 309];
pub const R609CE_CODE_SHA256: [&str; 8] = [
    "214e6cfe2875cc4b3d3943cefbc992160b21dc183587246139321de6a2183a63",
    "2617831f0f649ddadd7ee676a9ea4eb2eea51b61ebcd8e6b2f0b708a6f3033f5",
    "8f19e07a3c82b78331bb4808ca023fdee046c3a1c7637fff4a0f771281a8ca75",
    "2a090fee4ca02d828815860c62e8d3120c17aa4ffab136154f34bbae9a7727ef",
    "6f00d45a7ff344f5b170047d71113bbb47ec99db02aac6f31fbd44ebef81fc79",
    "78d4ac29ac9e020de24940626374e94d50b173db3ca7f3043424ee47a69d47fc",
    "d5494dded264a1a21fd0f278052bba19f3c5cbaf73744664c5c0aee32dab2770",
    "b19d69d68bf55c6a8838cf28f71c9cd8b292763b866ece4209b177d91926619d",
];
pub const R609CE_51B750_CLEAN_SHA256: &str =
    "d5494dded264a1a21fd0f278052bba19f3c5cbaf73744664c5c0aee32dab2770";
pub const R609CE_51B750_PAUSE_SHA256: &str =
    "e8ee6fb9048ff61219b904bf4f74624b008e07675a8fd7f636e447964fac2063";
pub const R609CE_51B750_PAUSE_ENTRY_HEX: &str = "e9af82d10b";

pub const R609CE_465DD0_DUMP_SELECTED: [u32; 7] = [0; 7];
pub const R609CE_465DD0_DUMP_LABELS: [[u16; 3]; 7] = [[234, 235, 236]; 7];
pub const R609CE_465DD0_DUMP_ACTIVE: [[u16; 3]; 7] = [[1, 1, 1]; 7];
pub const R609CE_465DD0_ORACLE_ACTIVE: [[u16; 3]; 4] = [[1, 1, 1], [0, 1, 1], [0, 0, 1], [0, 0, 0]];
pub const R609CE_465DD0_ORACLE_SELECTED: [u32; 4] = [0, 1, 2, 2];
pub const R609CE_465DD0_ORACLE_LABELS: [u16; 3] = [2633, 2634, 2635];
pub const R609CE_465DD0_ORACLE_IDS: [[u32; 6]; 4] = [
    [352, 343, 351, 343, 351, 343],
    [350, 343, 352, 343, 351, 343],
    [350, 343, 350, 343, 352, 343],
    [350, 343, 350, 343, 350, 343],
];
pub const R609CE_465DD0_ORACLE_STRINGS: [[&str; 3]; 4] = [
    ["T343 1 (T352)", "T343 2 (T351)", "T343 3 (T351)"],
    ["T343 1 (T350)", "T343 2 (T352)", "T343 3 (T351)"],
    ["T343 1 (T350)", "T343 2 (T350)", "T343 3 (T352)"],
    ["T343 1 (T350)", "T343 2 (T350)", "T343 3 (T350)"],
];
pub const R609CE_465DD0_STRING_ADDRS: [u32; 3] = [0x0068_2528, 0x0068_25a8, 0x0068_2628];

pub const R609CE_540AC0_DUMP_GATE: [[u32; 4]; 7] = [[0, 0, 0, 0]; 7];
pub const R609CE_540AC0_ALLOC_SIZES: [u32; 5] = [112, 5, 5, 260, 260];
pub const R609CE_540AC0_ALLOC_FLAGS: u32 = 16;
pub const R609CE_540AC0_FIELD_OFFSETS: [u32; 4] = [0x60, 0x68, 0x64, 0x6c];
pub const R609CE_540AC0_FIELD_ALLOC: [usize; 4] = [1, 2, 3, 4];
pub const R609CE_540AC0_FREE_ORDER: [usize; 5] = [1, 2, 3, 4, 0];

pub const R609CE_52DFB0_ROWS: [R609ce52dfb0Row; 7] = [
    R609ce52dfb0Row {
        name: "pairfinal",
        base: 0x0536f964,
        slot: 0x05371328,
        slot_value: 0x0536f964,
        magic: 0x4d525453,
        v7: 0x00000001,
        v13: 0x00000000,
        v14: 0x00000000,
        v15: 0x0002f24c,
        v10: 0x00000002,
        v8: 0x05371338,
        v16: 0x05375e08,
        v17: 0x05375190,
        v19: 0x0536fad4,
        v20: 0x0536fad4,
        v21: 0x0536fad4,
        reqtab: 0x0536fad4,
        req0_id: 0x00000900,
        req0_state: 0x00000002,
        walk_visited: 122,
        walk_processed: 121,
        walk_sentinels: 1,
        post_state: 0,
        post_v15: 0x00000000,
        post_v21: 0x0536fad4,
        post_req_state: 4,
        walk_mismatches: 0,
    },
    R609ce52dfb0Row {
        name: "gstatecheck",
        base: 0x029df964,
        slot: 0x029e1328,
        slot_value: 0x029df964,
        magic: 0x4d525453,
        v7: 0x00000001,
        v13: 0x00000000,
        v14: 0x00000000,
        v15: 0x0002f24c,
        v10: 0x00000002,
        v8: 0x029e1338,
        v16: 0x029e1fb0,
        v17: 0x029e1338,
        v19: 0x029dfad4,
        v20: 0x029dfad4,
        v21: 0x029dfad4,
        reqtab: 0x029dfad4,
        req0_id: 0x00000900,
        req0_state: 0x00000002,
        walk_visited: 122,
        walk_processed: 121,
        walk_sentinels: 1,
        post_state: 0,
        post_v15: 0x00000000,
        post_v21: 0x029dfad4,
        post_req_state: 4,
        walk_mismatches: 0,
    },
    R609ce52dfb0Row {
        name: "gstatecheck2",
        base: 0x02a8f964,
        slot: 0x02a91328,
        slot_value: 0x02a8f964,
        magic: 0x4d525453,
        v7: 0x00000001,
        v13: 0x00000000,
        v14: 0x00000000,
        v15: 0x0002f24c,
        v10: 0x00000002,
        v8: 0x02a91338,
        v16: 0x02a91fb0,
        v17: 0x02a91338,
        v19: 0x02a8fad4,
        v20: 0x02a8fad4,
        v21: 0x02a8fad4,
        reqtab: 0x02a8fad4,
        req0_id: 0x00000900,
        req0_state: 0x00000002,
        walk_visited: 122,
        walk_processed: 121,
        walk_sentinels: 1,
        post_state: 0,
        post_v15: 0x00000000,
        post_v21: 0x02a8fad4,
        post_req_state: 4,
        walk_mismatches: 0,
    },
    R609ce52dfb0Row {
        name: "inputlive",
        base: 0x029ff964,
        slot: 0x02a01328,
        slot_value: 0x029ff964,
        magic: 0x4d525453,
        v7: 0x00000001,
        v13: 0x00000000,
        v14: 0x00000000,
        v15: 0x0002f898,
        v10: 0x00000002,
        v8: 0x02a01338,
        v16: 0x02a1bb28,
        v17: 0x02a1b4fc,
        v19: 0x029ffad4,
        v20: 0x029ffad4,
        v21: 0x029ffad4,
        reqtab: 0x029ffad4,
        req0_id: 0x00000900,
        req0_state: 0x00000002,
        walk_visited: 123,
        walk_processed: 122,
        walk_sentinels: 1,
        post_state: 0,
        post_v15: 0x00000000,
        post_v21: 0x029ffad4,
        post_req_state: 4,
        walk_mismatches: 0,
    },
    R609ce52dfb0Row {
        name: "inputlive2",
        base: 0x029df964,
        slot: 0x029e1328,
        slot_value: 0x029df964,
        magic: 0x4d525453,
        v7: 0x00000001,
        v13: 0x00000000,
        v14: 0x00000000,
        v15: 0x0002f898,
        v10: 0x00000002,
        v8: 0x029e1338,
        v16: 0x029fbb28,
        v17: 0x029fb4fc,
        v19: 0x029dfad4,
        v20: 0x029dfad4,
        v21: 0x029dfad4,
        reqtab: 0x029dfad4,
        req0_id: 0x00000900,
        req0_state: 0x00000002,
        walk_visited: 123,
        walk_processed: 122,
        walk_sentinels: 1,
        post_state: 0,
        post_v15: 0x00000000,
        post_v21: 0x029dfad4,
        post_req_state: 4,
        walk_mismatches: 0,
    },
    R609ce52dfb0Row {
        name: "dialog",
        base: 0x029df964,
        slot: 0x029e1328,
        slot_value: 0x029df964,
        magic: 0x4d525453,
        v7: 0x00000001,
        v13: 0x00000000,
        v14: 0x00000000,
        v15: 0x0002e5f4,
        v10: 0x00000002,
        v8: 0x029e1338,
        v16: 0x02a0ec94,
        v17: 0x02a0d3c4,
        v19: 0x029dfad4,
        v20: 0x029dfad4,
        v21: 0x029dfbfc,
        reqtab: 0x029dfad4,
        req0_id: 0x00000100,
        req0_state: 0x00000002,
        walk_visited: 120,
        walk_processed: 119,
        walk_sentinels: 1,
        post_state: 0,
        post_v15: 0x00000000,
        post_v21: 0x029dfad4,
        post_req_state: 4,
        walk_mismatches: 0,
    },
    R609ce52dfb0Row {
        name: "pause",
        base: 0x0295f964,
        slot: 0x02961328,
        slot_value: 0x0295f964,
        magic: 0x4d525453,
        v7: 0x00000001,
        v13: 0x00000000,
        v14: 0x00000000,
        v15: 0x0002ec20,
        v10: 0x00000002,
        v8: 0x02961338,
        v16: 0x02968370,
        v17: 0x029670cc,
        v19: 0x0295fad4,
        v20: 0x0295fad4,
        v21: 0x0295fad4,
        reqtab: 0x0295fad4,
        req0_id: 0x00000900,
        req0_state: 0x00000002,
        walk_visited: 121,
        walk_processed: 120,
        walk_sentinels: 1,
        post_state: 0,
        post_v15: 0x00000000,
        post_v21: 0x0295fad4,
        post_req_state: 4,
        walk_mismatches: 0,
    },
];
pub const R609CE_52DFB0_WALK_VISITED: [u32; 7] = [122, 122, 122, 123, 123, 120, 121];
pub const R609CE_52DFB0_WALK_PROCESSED: [u32; 7] = [121, 121, 121, 122, 122, 119, 120];
pub const R609CE_52DFB0_V15: [u32; 7] = [
    0x0002f24c, 0x0002f24c, 0x0002f24c, 0x0002f898, 0x0002f898, 0x0002e5f4, 0x0002ec20,
];
pub const R609CE_52DFB0_PAIRFINAL_CHAIN: [R609ce52dfb0Node; 122] = [
    R609ce52dfb0Node {
        addr: 0x05375e08,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x05376434,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x05376a80,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x053770ac,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x053776f8,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x05377d24,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x05378370,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x0537899c,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x05378fe8,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x05379614,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x05379c60,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x0537a28c,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x0537a8d8,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x0537af04,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x0537b550,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x0537bb7c,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x0537c1c8,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x0537c7f4,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x0537ce40,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x0537d46c,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x0537dab8,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x0537e0e4,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x0537e730,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x0537ed5c,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x0537f3a8,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x0537f9d4,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x05380020,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x0538064c,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x05380c98,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x053812c4,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x05381910,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x05381f3c,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x05382588,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x05382bb4,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x05383200,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x0538382c,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x05383e78,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x053844a4,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x05384af0,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x0538511c,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x05385768,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x05385d94,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x053863e0,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x05386a0c,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x05387058,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x05387684,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x05387cd0,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x053882fc,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x05388948,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x05388f74,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x053895c0,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x05389bec,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x0538a238,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x0538a864,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x0538aeb0,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x0538b4dc,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x0538bb28,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x0538c154,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x0538c7a0,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x0538cdcc,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x0538d418,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x0538da44,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x0538e090,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x0538e6bc,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x0538ed08,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x0538f334,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x0538f980,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x0538ffac,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x053905f8,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x05390c24,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x05391270,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x0539189c,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x05391ee8,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x05392514,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x05392b60,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x0539318c,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x053937d8,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x05393e04,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x05394450,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x05394a7c,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x053950c8,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x053956f4,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x05395d40,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x0539636c,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x053969b8,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x05396fe4,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x05397630,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x05397c5c,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x053982a8,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x053988d4,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x05398f20,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x0539954c,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x05399b98,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x0539a1c4,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x0539a810,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x0539ae3c,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x0539b488,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x0539bab4,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x0539c100,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x0539c72c,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x0539cd78,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x0539d3a4,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x0539d9f0,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x0539e01c,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x0539e668,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x0539ec94,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x0539f2e0,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x0539f90c,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x0539ff58,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x053a0584,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x053a0bd0,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x053a11fc,
        first: 0xffffffff,
        second: 0x00000008,
    },
    R609ce52dfb0Node {
        addr: 0x05371338,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x05371984,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x05371fb0,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x053725fc,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x05372c28,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x05373274,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x053738a0,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x05373eec,
        first: 0x00000100,
        second: 0x0000062c,
    },
    R609ce52dfb0Node {
        addr: 0x05374518,
        first: 0x00000100,
        second: 0x0000064c,
    },
    R609ce52dfb0Node {
        addr: 0x05374b64,
        first: 0x00000100,
        second: 0x0000062c,
    },
];

pub const R609CE_513070_ROWS: [R609ce513070Row; 7] = [
    R609ce513070Row {
        name: "pairfinal",
        be8: 0x0000022e,
        bec: 0x00000000,
        d40: 0x00000000,
        bf4: 0x00000000,
        c3c00: 0x00000000,
        a90a0: 0x00000000,
        a909c: 0x00000000,
        b5c: 0x0000022f,
        a5cc: 0x00000000,
        ae90: 0x00000000,
        ae94: 0x00000000,
        src_first: 6308,
        dst_first: 0,
        src_fnv: 0xdd175812990943a9,
        dst_pre_fnv: 0x52a01c06c0609875,
    },
    R609ce513070Row {
        name: "gstatecheck",
        be8: 0x00000000,
        bec: 0x00000000,
        d40: 0x00000000,
        bf4: 0x00000000,
        c3c00: 0x00000000,
        a90a0: 0x00000000,
        a909c: 0x00000000,
        b5c: 0x000001d2,
        a5cc: 0x00000000,
        ae90: 0x00000000,
        ae94: 0x00000000,
        src_first: 6308,
        dst_first: 0,
        src_fnv: 0x07d04929d44ffa77,
        dst_pre_fnv: 0x52a01c06c0609875,
    },
    R609ce513070Row {
        name: "gstatecheck2",
        be8: 0x00000000,
        bec: 0x00000000,
        d40: 0x00000000,
        bf4: 0x00000000,
        c3c00: 0x00000000,
        a90a0: 0x00000000,
        a909c: 0x00000000,
        b5c: 0x000001d4,
        a5cc: 0x00000000,
        ae90: 0x00000000,
        ae94: 0x00000000,
        src_first: 6308,
        dst_first: 0,
        src_fnv: 0xef2449dae9c06619,
        dst_pre_fnv: 0x52a01c06c0609875,
    },
    R609ce513070Row {
        name: "inputlive",
        be8: 0x0000029c,
        bec: 0x00000000,
        d40: 0x00000000,
        bf4: 0x00000000,
        c3c00: 0x00000000,
        a90a0: 0x00000000,
        a909c: 0x00000000,
        b5c: 0x0000029d,
        a5cc: 0x00000000,
        ae90: 0x00000000,
        ae94: 0x00000000,
        src_first: 6308,
        dst_first: 0,
        src_fnv: 0x0fb9c65434d130ff,
        dst_pre_fnv: 0x52a01c06c0609875,
    },
    R609ce513070Row {
        name: "inputlive2",
        be8: 0x000002a1,
        bec: 0x00000000,
        d40: 0x00000000,
        bf4: 0x00000000,
        c3c00: 0x00000000,
        a90a0: 0x00000000,
        a909c: 0x00000000,
        b5c: 0x000002a2,
        a5cc: 0x00000000,
        ae90: 0x00000000,
        ae94: 0x00000000,
        src_first: 6308,
        dst_first: 0,
        src_fnv: 0xbfa65f8e96026c7e,
        dst_pre_fnv: 0x52a01c06c0609875,
    },
    R609ce513070Row {
        name: "dialog",
        be8: 0x00000000,
        bec: 0x00000000,
        d40: 0x00000000,
        bf4: 0x00000000,
        c3c00: 0x00000000,
        a90a0: 0x00000000,
        a909c: 0x00000000,
        b5c: 0x00000000,
        a5cc: 0x00000000,
        ae90: 0x00000000,
        ae94: 0x00000000,
        src_first: 6308,
        dst_first: 0,
        src_fnv: 0xaa1be964761ebc09,
        dst_pre_fnv: 0x52a01c06c0609875,
    },
    R609ce513070Row {
        name: "pause",
        be8: 0x00000000,
        bec: 0x00000000,
        d40: 0x00000000,
        bf4: 0x00000000,
        c3c00: 0x00000000,
        a90a0: 0x00000000,
        a909c: 0x00000000,
        b5c: 0x000001d6,
        a5cc: 0x00000000,
        ae90: 0x00000000,
        ae94: 0x00000000,
        src_first: 6308,
        dst_first: 0,
        src_fnv: 0x71f356cfad5858a4,
        dst_pre_fnv: 0x52a01c06c0609875,
    },
];
pub const R609CE_513070_GATE_EXPECTED: [bool; 7] = [true, false, false, true, true, false, false];
pub const R609CE_513070_ORACLE_RET: [u32; 7] = [
    0x00001234, 0x00000000, 0x00000000, 0x00001234, 0x00001234, 0x00000000, 0x00000000,
];
pub const R609CE_513070_ORACLE_909C: [u32; 7] = [
    0x0000022f, 0x00000000, 0x00000000, 0x0000029d, 0x000002a2, 0x00000000, 0x00000000,
];
pub const R609CE_513070_ORACLE_A5CC: [u32; 7] = [2, 0, 0, 2, 2, 0, 0];
pub const R609CE_513070_ORACLE_AE90: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R609CE_513070_ORACLE_AE94: [u32; 7] = [
    0x0000022f, 0x00000000, 0x00000000, 0x0000029d, 0x000002a2, 0x00000000, 0x00000000,
];
pub const R609CE_513070_SNAPSHOT_POST_FNV: [u64; 7] = [
    0xb7a6a83e5feba26f,
    0x52a01c06c0609875,
    0x52a01c06c0609875,
    0x0bac718bd8c58971,
    0x46fa52adf93c1d4c,
    0x52a01c06c0609875,
    0x52a01c06c0609875,
];
pub const R609CE_513070_SNAPSHOT_MATCHES: [bool; 7] =
    [true, false, false, true, true, false, false];
pub const R609CE_513070_PATH: &str = "SaveData\\replay.rp4";

pub const R609CE_565598_ACTIVE_COUNTS: [u32; 7] = [10, 9, 9, 8, 8, 2, 2];
pub const R609CE_565598_ACTIVE_ROWS: [[u8; 7]; 48] = [
    [0, 7, 7, 7, 7, 255, 255],
    [1, 13, 14, 13, 14, 255, 255],
    [3, 8, 11, 8, 11, 255, 255],
    [4, 7, 8, 7, 8, 255, 255],
    [5, 12, 12, 12, 12, 255, 255],
    [6, 3, 3, 3, 3, 255, 255],
    [7, 78, 78, 78, 78, 255, 255],
    [16, 98, 98, 98, 98, 255, 255],
    [30, 0, 0, 0, 0, 255, 255],
    [31, 10, 21, 10, 21, 255, 255],
    [0, 7, 7, 7, 7, 255, 255],
    [2, 20, 21, 20, 21, 255, 255],
    [3, 14, 19, 14, 19, 255, 255],
    [4, 8, 9, 8, 9, 255, 255],
    [5, 12, 12, 12, 12, 255, 255],
    [6, 3, 3, 3, 3, 1, 1],
    [7, 78, 78, 78, 78, 255, 255],
    [30, 0, 0, 0, 0, 255, 255],
    [31, 14, 31, 14, 31, 255, 255],
    [0, 12, 12, 12, 12, 255, 255],
    [2, 35, 36, 35, 36, 255, 255],
    [3, 31, 40, 31, 40, 255, 255],
    [4, 10, 11, 10, 11, 255, 255],
    [6, 7, 7, 7, 7, 255, 255],
    [7, 3, 3, 3, 3, 1, 1],
    [8, 78, 78, 78, 78, 255, 255],
    [30, 0, 0, 0, 0, 255, 255],
    [31, 18, 39, 18, 39, 255, 255],
    [0, 7, 7, 7, 7, 255, 255],
    [1, 21, 22, 21, 22, 255, 255],
    [3, 8, 9, 8, 9, 255, 255],
    [5, 12, 12, 12, 12, 255, 255],
    [6, 3, 3, 3, 3, 255, 255],
    [7, 78, 78, 78, 78, 255, 255],
    [30, 0, 0, 0, 0, 255, 255],
    [31, 27, 30, 27, 30, 255, 255],
    [0, 7, 7, 7, 7, 255, 255],
    [1, 23, 24, 23, 24, 255, 255],
    [3, 8, 9, 8, 9, 255, 255],
    [5, 12, 12, 12, 12, 255, 255],
    [6, 3, 3, 3, 3, 255, 255],
    [7, 78, 78, 78, 78, 255, 255],
    [30, 0, 0, 0, 0, 255, 255],
    [31, 27, 30, 27, 30, 255, 255],
    [1, 75, 75, 75, 75, 0, 0],
    [16, 37, 37, 37, 37, 0, 0],
    [0, 0, 0, 0, 0, 255, 255],
    [13, 0, 0, 0, 0, 255, 255],
];
pub const R609CE_565598_GLOBALS: [[u32; 5]; 7] = [
    [0x009f0c28, 0x009f4d90, 0x009f0420, 0x00040000, 0x0054b4ac],
    [0x009f0c28, 0x009f4d90, 0x009f0420, 0x00040000, 0x0054b4ac],
    [0x009f0c28, 0x009f4d90, 0x009f0420, 0x00040000, 0x0054b4ac],
    [0x009f0c28, 0x009f4d90, 0x009f0420, 0x00040000, 0x0054b4ac],
    [0x009f0c28, 0x009f4d90, 0x009f0420, 0x00040000, 0x0054b4ac],
    [0x009f0c28, 0x009f4d90, 0x009f0420, 0x00040000, 0x00000000],
    [0x009f0c28, 0x009f4d90, 0x009f0420, 0x00040000, 0x0054b4ac],
];
pub const R609CE_565598_9F55A4: u32 = 0x009f_0c28;
pub const R609CE_565598_9F55A8: u32 = 0x009f_4d90;
pub const R609CE_565598_9F55A0: u32 = 0x009f_0420;
pub const R609CE_565598_9F034F: u32 = 0x0004_0000;
pub const R609CE_565598_SHIFT: u32 = R609CE_565598_9F034F >> 24;
pub const R609CE_565598_9F035C: [u32; 7] = [
    0x0054b4ac, 0x0054b4ac, 0x0054b4ac, 0x0054b4ac, 0x0054b4ac, 0x00000000, 0x0054b4ac,
];

pub const R609CE_534C50_PAIRFINAL_VA: u32 = 0x061f_2dd0;
pub const R609CE_534C50_TAG: u8 = 0x78;
pub const R609CE_534C50_W: u16 = 16;
pub const R609CE_534C50_H: u16 = 16;
pub const R609CE_534C50_ZERO_WORDS: u32 = 12;
pub const R609CE_534C50_WORDS: [u16; 256] = [
    0x0256, 0x0256, 0x0256, 0x0256, 0x0256, 0x0256, 0x0216, 0x0215, 0x0215, 0x01d2, 0x014d, 0x0000,
    0x0000, 0x0000, 0x0000, 0x0000, 0x0a56, 0x0256, 0x0256, 0x0256, 0x0256, 0x01d2, 0x0192, 0x0192,
    0x0191, 0x0192, 0x0151, 0x09d4, 0x010b, 0x0000, 0x0000, 0x0000, 0x0256, 0x0256, 0x0256, 0x01d3,
    0x0151, 0x014e, 0x014e, 0x014f, 0x0192, 0x014e, 0x014e, 0x0950, 0x09d2, 0x0190, 0x0000, 0x0000,
    0x0a56, 0x0a56, 0x01d2, 0x0150, 0x014e, 0x014e, 0x014e, 0x01d2, 0x0214, 0x018f, 0x014e, 0x014e,
    0x0150, 0x01d2, 0x014e, 0x0000, 0x0a56, 0x0255, 0x0151, 0x014e, 0x014e, 0x014e, 0x014f, 0x0215,
    0x0296, 0x01d2, 0x014f, 0x014e, 0x0190, 0x0950, 0x0a14, 0x0000, 0x0a56, 0x01d2, 0x014f, 0x014e,
    0x014e, 0x014e, 0x01d2, 0x0296, 0x0296, 0x0215, 0x014f, 0x0190, 0x0191, 0x0191, 0x0150, 0x0190,
    0x0a56, 0x0152, 0x014f, 0x014e, 0x014e, 0x014f, 0x0215, 0x0296, 0x0296, 0x0296, 0x01d2, 0x0191,
    0x0991, 0x0991, 0x0950, 0x0213, 0x0a56, 0x0192, 0x014e, 0x014e, 0x014e, 0x01d2, 0x0256, 0x0296,
    0x0296, 0x0296, 0x0215, 0x0191, 0x0991, 0x0991, 0x0190, 0x0a55, 0x0a56, 0x0192, 0x014f, 0x014e,
    0x014f, 0x0215, 0x0296, 0x0296, 0x0296, 0x0296, 0x0296, 0x01d2, 0x0992, 0x0991, 0x0991, 0x0a55,
    0x0a56, 0x0150, 0x014e, 0x014e, 0x0192, 0x0256, 0x0296, 0x0296, 0x0296, 0x0296, 0x0296, 0x0255,
    0x0991, 0x0992, 0x0990, 0x0a95, 0x0a56, 0x0192, 0x014f, 0x014e, 0x01d3, 0x0214, 0x0215, 0x0214,
    0x0255, 0x0214, 0x0255, 0x0214, 0x09d2, 0x0992, 0x11d1, 0x0a95, 0x0a56, 0x0255, 0x0150, 0x014e,
    0x014e, 0x0190, 0x0190, 0x0191, 0x0991, 0x0991, 0x0991, 0x0992, 0x09d2, 0x1191, 0x09d2, 0x0a96,
    0x0a56, 0x0a56, 0x0192, 0x014e, 0x0190, 0x0191, 0x0991, 0x0991, 0x0991, 0x0991, 0x0992, 0x09d2,
    0x0991, 0x1191, 0x1296, 0x0a96, 0x0a56, 0x0a56, 0x0a56, 0x0192, 0x014f, 0x0191, 0x0991, 0x0991,
    0x0991, 0x0992, 0x09d2, 0x1191, 0x1191, 0x0a96, 0x0a96, 0x0a96, 0x0a56, 0x0a56, 0x0a56, 0x0a96,
    0x0214, 0x0991, 0x0950, 0x0991, 0x0991, 0x094f, 0x1191, 0x0a13, 0x0a96, 0x0a96, 0x0a96, 0x0a96,
    0x0256, 0x0256, 0x0256, 0x0256, 0x0256, 0x0256, 0x0256, 0x0256, 0x0256, 0x0256, 0x0256, 0x0256,
    0x0256, 0x0256, 0x0256, 0x0256,
];
pub const R609CE_534C50_ORACLE_FNV: [u64; 2] = [0x3f8893983cd28116, 0xc457de0f290a8116];
pub const R609CE_534C50_ORACLE_FIRST8: [[u16; 8]; 2] = [
    [
        0x8136, 0x8136, 0x8136, 0x8136, 0x8136, 0x8136, 0x8116, 0x8115,
    ],
    [
        0x8136, 0x8136, 0x8136, 0x8136, 0x8136, 0x8136, 0x8116, 0x8115,
    ],
];
pub const R609CE_534C50_ORACLE_ZERO_WORDS: [u32; 2] = [12, 0];

pub const R609CE_51B750_ROWS: [R609ce51b750Row; 7] = [
    R609ce51b750Row {
        name: "pairfinal",
        v7c4bec: 0,
        v7c4be4: 0,
        v853b80: 0,
        v8539a4: 3840,
        v8539a8: 2160,
        v8539ac: 32,
    },
    R609ce51b750Row {
        name: "gstatecheck",
        v7c4bec: 0,
        v7c4be4: 0,
        v853b80: 0,
        v8539a4: 3840,
        v8539a8: 2160,
        v8539ac: 32,
    },
    R609ce51b750Row {
        name: "gstatecheck2",
        v7c4bec: 0,
        v7c4be4: 0,
        v853b80: 0,
        v8539a4: 3840,
        v8539a8: 2160,
        v8539ac: 32,
    },
    R609ce51b750Row {
        name: "inputlive",
        v7c4bec: 0,
        v7c4be4: 0,
        v853b80: 0,
        v8539a4: 3840,
        v8539a8: 2160,
        v8539ac: 32,
    },
    R609ce51b750Row {
        name: "inputlive2",
        v7c4bec: 0,
        v7c4be4: 0,
        v853b80: 0,
        v8539a4: 3840,
        v8539a8: 2160,
        v8539ac: 32,
    },
    R609ce51b750Row {
        name: "dialog",
        v7c4bec: 0,
        v7c4be4: 0,
        v853b80: 0,
        v8539a4: 640,
        v8539a8: 480,
        v8539ac: 32,
    },
    R609ce51b750Row {
        name: "pause",
        v7c4bec: 0,
        v7c4be4: 0,
        v853b80: 0,
        v8539a4: 3840,
        v8539a8: 2160,
        v8539ac: 32,
    },
];
pub const R609CE_51B750_PREFIX: &str = "SaveData";
pub const R609CE_51B750_ORACLE_PATHS: [&str; 2] =
    ["SaveData\\NfsHS_01.tga", "SaveData\\NfsHS_02.tga"];
pub const R609CE_51B750_ORACLE_CALLS: [&str; 10] = [
    "504dd0", "547de0", "547de0", "551970", "54ca40", "551990", "9e7fdc", "9e7fc0", "54cdf0",
    "551e40",
];
pub const R609CE_51B750_ORACLE_COUNTER: u32 = 2;
pub const R609CE_51B750_ORACLE_551970: [u32; 4] = [3840, 2160, 32, 16];
pub const R609CE_51B750_ORACLE_9E7FC0: [u32; 5] = [0, 0, 3840, 2160, 4676];
pub const R609CE_51B750_ORACLE_9E7FDC: u32 = 1;

pub const R609CE_55BCF0_ROWS: [R609ce55bcf0Row; 7] = [
    R609ce55bcf0Row {
        name: "pairfinal",
        flags: 1,
        value: 2,
        pre_state: 1,
        pre_ab1: 1,
        pre_v39bc: 0x00573d80,
        pre_v3998: 0,
        post_state: 7,
        post_v39bc: 0x0055bb30,
        post_ab1: 1,
        post_b84: 0,
        post_b85: 0,
        post_b86: 0,
        post_b87: 2,
        post_ab2: 0,
        post_ab7: 2,
        ret: 0,
    },
    R609ce55bcf0Row {
        name: "gstatecheck",
        flags: 1,
        value: 2,
        pre_state: 1,
        pre_ab1: 1,
        pre_v39bc: 0x00573d80,
        pre_v3998: 0,
        post_state: 7,
        post_v39bc: 0x0055bb30,
        post_ab1: 1,
        post_b84: 0,
        post_b85: 0,
        post_b86: 0,
        post_b87: 2,
        post_ab2: 0,
        post_ab7: 2,
        ret: 0,
    },
    R609ce55bcf0Row {
        name: "gstatecheck2",
        flags: 1,
        value: 2,
        pre_state: 1,
        pre_ab1: 1,
        pre_v39bc: 0x00573d80,
        pre_v3998: 0,
        post_state: 7,
        post_v39bc: 0x0055bb30,
        post_ab1: 1,
        post_b84: 0,
        post_b85: 0,
        post_b86: 0,
        post_b87: 2,
        post_ab2: 0,
        post_ab7: 2,
        ret: 0,
    },
    R609ce55bcf0Row {
        name: "inputlive",
        flags: 1,
        value: 2,
        pre_state: 1,
        pre_ab1: 1,
        pre_v39bc: 0x00573d80,
        pre_v3998: 0,
        post_state: 7,
        post_v39bc: 0x0055bb30,
        post_ab1: 1,
        post_b84: 0,
        post_b85: 0,
        post_b86: 0,
        post_b87: 2,
        post_ab2: 0,
        post_ab7: 2,
        ret: 0,
    },
    R609ce55bcf0Row {
        name: "inputlive2",
        flags: 1,
        value: 2,
        pre_state: 1,
        pre_ab1: 1,
        pre_v39bc: 0x00573d80,
        pre_v3998: 0,
        post_state: 7,
        post_v39bc: 0x0055bb30,
        post_ab1: 1,
        post_b84: 0,
        post_b85: 0,
        post_b86: 0,
        post_b87: 2,
        post_ab2: 0,
        post_ab7: 2,
        ret: 0,
    },
    R609ce55bcf0Row {
        name: "dialog",
        flags: 5,
        value: 2,
        pre_state: 1,
        pre_ab1: 1,
        pre_v39bc: 0x00573d80,
        pre_v3998: 0,
        post_state: 7,
        post_v39bc: 0x0055bb30,
        post_ab1: 1,
        post_b84: 1,
        post_b85: 0,
        post_b86: 0,
        post_b87: 2,
        post_ab2: 0,
        post_ab7: 2,
        ret: 0,
    },
    R609ce55bcf0Row {
        name: "pause",
        flags: 1,
        value: 2,
        pre_state: 1,
        pre_ab1: 1,
        pre_v39bc: 0x00573d80,
        pre_v3998: 0,
        post_state: 7,
        post_v39bc: 0x0055bb30,
        post_ab1: 1,
        post_b84: 0,
        post_b85: 0,
        post_b86: 0,
        post_b87: 2,
        post_ab2: 0,
        post_ab7: 2,
        ret: 0,
    },
];
pub const R609CE_55BCF0_FLAGS: [u32; 7] = [1, 1, 1, 1, 1, 5, 1];
pub const R609CE_55BCF0_VALUE: u32 = 2;
pub const R609CE_55BCF0_PRE_AB1: u8 = 1;
pub const R609CE_55BCF0_STATE_AFTER: u32 = 7;
pub const R609CE_55BCF0_CALLBACK_AFTER: u32 = 0x0055_bb30;
pub const R609CE_55BCF0_ATEXIT_ARG: u32 = 0x0055_c010;

// ---------------------------------------------------------------------------
// sub_465DD0 @ 0x00465DD0
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R609ce465dd0Plan {
    pub active: [u16; 3],
    pub labels: [u16; 3],
    pub selected: u32,
    /// Per row: `[title_string_id, 0x157]` in call order (v12 then 343).
    pub ids: [u32; 6],
}

/// Pure model of the three-row branch/selection in `sub_465DD0`.
/// `v8` is `cfg[3]` (the `[cfg+0xC]` word returned by `sub_4510F0`).
pub fn r609ce_465dd0_plan(v8: i32) -> R609ce465dd0Plan {
    let mut active = [0u16; 3];
    let mut ids = [0u32; 6];
    for i in 0..3usize {
        let n = i as i32 + 1;
        let v12: u32 = if n == v8 + 1 {
            active[i] = 1;
            352
        } else if n <= v8 {
            active[i] = 0;
            350
        } else {
            active[i] = 1;
            351
        };
        ids[i * 2] = v12;
        ids[i * 2 + 1] = 0x157;
    }
    let selected = if active[0] != 0 {
        0
    } else if active[1] != 0 {
        1
    } else {
        2
    };
    R609ce465dd0Plan {
        active,
        labels: R609CE_465DD0_ORACLE_LABELS,
        selected,
        ids,
    }
}

/// `sprintf(dest, "%s %d (%s)", str(0x157), i+1, str(v12))` with the
/// oracle's `str(id) = "T<id>"` test strings.
pub fn r609ce_465dd0_title(ids: &[u32; 6], idx: usize) -> String {
    format!("T{} {} (T{})", ids[idx * 2 + 1], idx + 1, ids[idx * 2])
}

// ---------------------------------------------------------------------------
// sub_540AC0 @ 0x00540AC0
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R609ce540ac0Plan {
    pub field_values: [u32; 4],
    pub post_fields: [u32; 4],
    pub free_args: [u32; 5],
}

/// Pure model of the allocation/field-store/free ordering in `sub_540AC0`.
/// `alloc_ptrs[0]` is the menu object, `alloc_ptrs[1..5]` the four buffers.
pub fn r609ce_540ac0_plan(alloc_ptrs: &[u32; 5]) -> R609ce540ac0Plan {
    let mut field_values = [0u32; 4];
    for i in 0..4 {
        field_values[i] = alloc_ptrs[R609CE_540AC0_FIELD_ALLOC[i]];
    }
    let mut free_args = [0u32; 5];
    for i in 0..5 {
        free_args[i] = alloc_ptrs[R609CE_540AC0_FREE_ORDER[i]];
    }
    R609ce540ac0Plan {
        field_values,
        post_fields: [0; 4],
        free_args,
    }
}

// ---------------------------------------------------------------------------
// sub_52DFB0 @ 0x0052DFB0
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R609ce52dfb0Node {
    pub addr: u32,
    pub first: u32,
    pub second: u32,
}

/// `sub_52C700` accepts the stream only when `*(u32*)*a1 == "STRM"`.
pub fn r609ce_52dfb0_magic_ok(magic: u32) -> bool {
    magic == 0x4d52_5453
}

/// The queue-head drain loop accepts head states 1 or 2.
pub fn r609ce_52dfb0_queue_active(state: u32) -> bool {
    state == 1 || state == 2
}

/// `sub_52C7B0(v2, v2[15])`: `v2[15]` becomes 0 and the `v2[14] = 1`
/// flag is only set when `0 < v2[13]` (all seven dumps have v2[13] = 0).
pub fn r609ce_52dfb0_sub_52c7b0(v15: u32, v13: u32) -> (u32, bool) {
    let set_flag = v15 >= v13 && v15.wrapping_sub(v15) < v13;
    (0, set_flag)
}

/// Final `if (v2[10] == 2) v2[10] = 0;` in `sub_52DFB0`.
pub fn r609ce_52dfb0_state_after(state: u32) -> u32 {
    if state == 2 {
        0
    } else {
        state
    }
}

/// Walk the record chain from `v2[16]` to `v2[17]`: a `-1` first word
/// jumps to `v2[8]` without touching the node; every other node gets
/// `first = -2`, `second &= 0xFFFFFF`, then advances by `second`.
/// Returns the number of marked (non-sentinel) nodes.
pub fn r609ce_52dfb0_mark_chain(nodes: &mut [R609ce52dfb0Node], end: u32, jump: u32) -> u32 {
    let mut idx = 0usize;
    let mut processed = 0u32;
    while nodes[idx].addr != end {
        if nodes[idx].first == 0xffff_ffff {
            idx = nodes
                .iter()
                .position(|n| n.addr == jump)
                .expect("jump node in dump chain");
            continue;
        }
        let len = nodes[idx].second & 0x00ff_ffff;
        nodes[idx].first = 0xffff_fffe;
        nodes[idx].second = len;
        let next = nodes[idx].addr.wrapping_add(len);
        processed += 1;
        if next == end {
            break;
        }
        idx = nodes
            .iter()
            .position(|n| n.addr == next)
            .expect("next node in dump chain");
    }
    processed
}

// ---------------------------------------------------------------------------
// sub_513070 @ 0x00513070
// ---------------------------------------------------------------------------

/// `sub_513030`: ready gate in front of the replay save preparation.
pub fn r609ce_513070_gate(v7c4be8: u32, v7c4bec: u32, v7c4d40: u32, sub52c4a0: u32) -> bool {
    v7c4be8 != 0 && (v7c4bec <= 1 || v7c4d40 == 0) && sub52c4a0 == 0
}

/// Side effects after the gate: returns `(82909C, 82AE90, 82AE94)`.
pub fn r609ce_513070_after(
    v8290a0: u32,
    v853b5c: u32,
    old_82909c: u32,
    v7c3c00: u32,
    v7c4bf4: u32,
) -> (u32, u32, u32) {
    let new_82909c = if v8290a0 == 0 { v853b5c } else { old_82909c };
    let new_82ae90 = if v7c3c00 == 1 && v7c4bf4 != 4 {
        v7c3c00
    } else {
        0
    };
    (new_82909c, new_82ae90, new_82909c)
}

pub fn r609ce_513070_path(prefix: &str) -> String {
    format!("{}replay.rp4", prefix)
}

// ---------------------------------------------------------------------------
// sub_565598 @ 0x00565598
// ---------------------------------------------------------------------------

/// Two-byte axis walk (`x`/`y` vs `tx`/`ty`, step `dx`/`dy`), up to
/// `budget` iterations; `positive_calls` is how many advance callbacks
/// return > 0 before the first <= 0 stop. Returns `(x, y, completed)`.
pub fn r609ce_565598_run(
    mut x: u8,
    mut y: u8,
    tx: u8,
    ty: u8,
    dx: u8,
    dy: u8,
    mut budget: u32,
    positive_calls: u32,
) -> (u8, u8, u32) {
    let mut completed = 0u32;
    while (x != tx || y != ty) && budget != 0 {
        budget -= 1;
        if x != tx {
            x = x.wrapping_add(dx);
        }
        if y != ty {
            y = y.wrapping_add(dy);
        }
        if completed >= positive_calls {
            break;
        }
        completed += 1;
    }
    (x, y, completed)
}

/// `dword_9F55A0 + 4 * (i << shift)`; `shift = (dword_9F034F >> 24) = 0`.
pub fn r609ce_565598_dest(i: u32, base: u32, shift: u32) -> u32 {
    base.wrapping_add((i << shift).wrapping_mul(4))
}

// ---------------------------------------------------------------------------
// sub_534C50 @ 0x00534C50
// ---------------------------------------------------------------------------

/// RGB565 -> ARGB1555 word conversion. `a2_nonzero` selects the `a2 != 0`
/// path, where a zero base colour stays 0; the `a2 == 0` path always sets
/// the alpha bit (`| 0x8000`).
pub fn r609ce_534c50_convert_word(word: u16, a2_nonzero: bool) -> u16 {
    let base = ((word >> 11) << 10) | ((((word >> 5) & 0x3f) >> 1) << 5) | (word & 0x1f);
    if a2_nonzero {
        if base != 0 {
            base | 0x8000
        } else {
            0
        }
    } else {
        base | 0x8000
    }
}

pub fn r609ce_534c50_convert_words(words: &[u16], out: &mut [u16], a2_nonzero: bool) {
    for (i, &word) in words.iter().enumerate() {
        out[i] = r609ce_534c50_convert_word(word, a2_nonzero);
    }
}

// ---------------------------------------------------------------------------
// sub_51B750 @ 0x0051B750
// ---------------------------------------------------------------------------

/// `cmp dword_7C4BEC, 2; jge return`.
pub fn r609ce_51b750_gate(v7c4bec: u32) -> bool {
    v7c4bec < 2
}

/// `sprintf("%s\\NfsHS_%02d.tga", prefix, counter)`.
pub fn r609ce_51b750_name(prefix: &str, counter: u32) -> String {
    format!("{}\\NfsHS_{:02}.tga", prefix, counter)
}

/// Arguments of the `0x9E7FC0` indirect call:
/// `(0, 0, w, h, *(v7+0x20) + 0x10)`.
pub fn r609ce_51b750_capture_args(w: u32, h: u32, obj_plus_32: u32) -> [u32; 5] {
    [0, 0, w, h, obj_plus_32 + 0x10]
}

// ---------------------------------------------------------------------------
// sub_55BCF0 @ 0x0055BCF0
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R609ce55bcf0Bytes {
    pub b84: u8,
    pub b85: u8,
    pub b86: u8,
    pub b87: u8,
    pub ab2: u8,
    pub ab7: u8,
    pub ab1: u8,
}

/// Pure model of the flag-byte mapping in `sub_55BCF0`.
/// Returns the seven bytes and whether `byte_9EDAB1` changed.
pub fn r609ce_55bcf0_apply(flags: u32, value: u32, old_ab1: u8) -> (R609ce55bcf0Bytes, bool) {
    let ab1 = u8::from((flags & 1) != 0);
    let (b84, b85, b86, b87, ab2, ab7) = if (flags & 0x10) != 0 {
        (0, 0, 0, 2, 1, 2)
    } else {
        let b86 = u8::from((flags & 8) != 0);
        let b85 = u8::from((flags & 2) != 0);
        let b84 = u8::from((flags & 4) != 0);
        let b87 = value as u8;
        let ab7 = if (flags & 0x40) != 0 || b86 != 0 {
            1
        } else {
            b87
        };
        (b84, b85, b86, b87, 0, ab7)
    };
    (
        R609ce55bcf0Bytes {
            b84,
            b85,
            b86,
            b87,
            ab2,
            ab7,
            ab1,
        },
        ab1 != old_ab1,
    )
}

pub fn r609ce_55bcf0_state_after(old_state: u32) -> u32 {
    if old_state == 7 {
        old_state
    } else {
        7
    }
}

pub fn r609ce_55bcf0_callback_after(old_state: u32, old_cb: u32) -> u32 {
    if old_state == 7 {
        old_cb
    } else {
        R609CE_55BCF0_CALLBACK_AFTER
    }
}

// ---------------------------------------------------------------------------
// tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn u16_bytes(words: &[u16]) -> Vec<u8> {
        words.iter().flat_map(|w| w.to_le_bytes()).collect()
    }

    #[test]
    fn r609ce_code_pins_cover_eight_functions_and_51b750_pause_hook() {
        assert_eq!(R609CE_CODE_EA.len(), 8);
        assert_eq!(R609CE_CODE_SHA256.len(), 8);
        for (i, h) in R609CE_CODE_SHA256.iter().enumerate() {
            assert_eq!(h.len(), 64, "sha {i}");
        }
        assert_eq!(R609CE_CODE_EA[0], 0x0046_5dd0);
        assert_eq!(R609CE_CODE_EA[1], 0x0054_0ac0);
        assert_eq!(R609CE_CODE_EA[2], 0x0052_dfb0);
        assert_eq!(R609CE_CODE_EA[3], 0x0051_3070);
        assert_eq!(R609CE_CODE_EA[4], 0x0056_5598);
        assert_eq!(R609CE_CODE_EA[5], 0x0053_4c50);
        assert_eq!(R609CE_CODE_EA[6], 0x0051_b750);
        assert_eq!(R609CE_CODE_EA[7], 0x0055_bcf0);
        assert_eq!(R609CE_CODE_LEN, [323, 323, 317, 316, 313, 312, 311, 309]);
        assert_eq!(R609CE_CODE_SHA256[6], R609CE_51B750_CLEAN_SHA256);
        assert_ne!(R609CE_51B750_CLEAN_SHA256, R609CE_51B750_PAUSE_SHA256);
        assert_eq!(R609CE_51B750_PAUSE_ENTRY_HEX, "e9af82d10b");
    }

    #[test]
    fn r609ce_465dd0_dump_rows_and_oracle_v8_0_to_3() {
        for i in 0..7 {
            assert_eq!(R609CE_465DD0_DUMP_SELECTED[i], 0, "{}", R609CE_DUMPS[i]);
            assert_eq!(
                R609CE_465DD0_DUMP_LABELS[i],
                [234, 235, 236],
                "{}",
                R609CE_DUMPS[i]
            );
            assert_eq!(
                R609CE_465DD0_DUMP_ACTIVE[i],
                [1, 1, 1],
                "{}",
                R609CE_DUMPS[i]
            );
        }
        // The dump's 0x682528.. 3*128-byte buffers are empty, and the
        // dump's label words are the static 234..236 (not the 2633.. the
        // oracle writes): 465DD0 has no live call trace in these captures.
        assert_eq!(R609CE_465DD0_ORACLE_LABELS, [2633, 2634, 2635]);
        assert_eq!(
            R609CE_465DD0_STRING_ADDRS[1] - R609CE_465DD0_STRING_ADDRS[0],
            0x80
        );
        assert_eq!(
            R609CE_465DD0_STRING_ADDRS[2] - R609CE_465DD0_STRING_ADDRS[1],
            0x80
        );
        for v8 in 0..4usize {
            let p = r609ce_465dd0_plan(v8 as i32);
            assert_eq!(p.active, R609CE_465DD0_ORACLE_ACTIVE[v8], "v8 {v8} active");
            assert_eq!(p.labels, R609CE_465DD0_ORACLE_LABELS);
            assert_eq!(p.selected, R609CE_465DD0_ORACLE_SELECTED[v8], "v8 {v8} sel");
            assert_eq!(p.ids, R609CE_465DD0_ORACLE_IDS[v8], "v8 {v8} ids");
            for i in 0..3 {
                assert_eq!(
                    r609ce_465dd0_title(&p.ids, i),
                    R609CE_465DD0_ORACLE_STRINGS[v8][i],
                    "v8 {v8} title {i}"
                );
            }
        }
    }

    #[test]
    fn r609ce_540ac0_oracle_alloc_fields_and_free_order() {
        for row in R609CE_540AC0_DUMP_GATE {
            assert_eq!(row, [0, 0, 0, 0]);
        }
        assert_eq!(R609CE_540AC0_ALLOC_SIZES, [112, 5, 5, 260, 260]);
        assert_eq!(R609CE_540AC0_ALLOC_FLAGS, 16);
        assert_eq!(R609CE_540AC0_FIELD_OFFSETS, [0x60, 0x68, 0x64, 0x6c]);
        assert_eq!(R609CE_540AC0_FIELD_ALLOC, [1, 2, 3, 4]);
        assert_eq!(R609CE_540AC0_FREE_ORDER, [1, 2, 3, 4, 0]);
        let ptrs = [
            0x1003_2000u32,
            0x1003_2100,
            0x1003_2200,
            0x1003_2300,
            0x1003_2400,
        ];
        let plan = r609ce_540ac0_plan(&ptrs);
        assert_eq!(
            plan.field_values,
            [0x1003_2100, 0x1003_2200, 0x1003_2300, 0x1003_2400]
        );
        assert_eq!(plan.post_fields, [0, 0, 0, 0]);
        assert_eq!(
            plan.free_args,
            [
                0x1003_2100,
                0x1003_2200,
                0x1003_2300,
                0x1003_2400,
                0x1003_2000
            ]
        );
    }

    #[test]
    fn r609ce_52dfb0_dump_rows_and_chain_walk() {
        assert_eq!(
            R609CE_52DFB0_WALK_VISITED,
            [122, 122, 122, 123, 123, 120, 121]
        );
        assert_eq!(
            R609CE_52DFB0_WALK_PROCESSED,
            [121, 121, 121, 122, 122, 119, 120]
        );
        assert_eq!(
            R609CE_52DFB0_V15,
            [0x2f24c, 0x2f24c, 0x2f24c, 0x2f898, 0x2f898, 0x2e5f4, 0x2ec20]
        );
        for (i, row) in R609CE_52DFB0_ROWS.iter().enumerate() {
            assert_eq!(row.name, R609CE_DUMPS[i]);
            assert!(r609ce_52dfb0_magic_ok(row.magic), "{}", row.name);
            assert_eq!(row.slot_value, row.base);
            assert_eq!(row.v7, 1);
            assert_eq!(row.v13, 0);
            assert_eq!(row.v14, 0);
            assert_eq!(row.v10, 2);
            assert!(r609ce_52dfb0_queue_active(row.req0_state));
            assert_eq!(row.req0_state, 2);
            assert_eq!(row.walk_sentinels, 1);
            assert_eq!(row.walk_visited, R609CE_52DFB0_WALK_VISITED[i]);
            assert_eq!(row.walk_processed, R609CE_52DFB0_WALK_PROCESSED[i]);
            assert_eq!(row.walk_mismatches, 0);
            assert_eq!(row.post_state, r609ce_52dfb0_state_after(row.v10));
            assert_eq!(row.post_state, 0);
            assert_eq!(r609ce_52dfb0_sub_52c7b0(row.v15, row.v13), (0, false));
            assert_eq!(row.post_v15, 0);
            assert_eq!(row.post_req_state, 4);
            assert_eq!(row.post_v21, row.reqtab);
        }
        // Full pairfinal chain (122 nodes, 1 -1 sentinel) from the dump:
        // re-run the pure marking model and compare every node.
        let orig = R609CE_52DFB0_PAIRFINAL_CHAIN;
        let mut nodes = orig;
        let row = &R609CE_52DFB0_ROWS[0];
        let processed = r609ce_52dfb0_mark_chain(&mut nodes, row.v17, row.v8);
        assert_eq!(processed, 121);
        assert_eq!(processed, row.walk_processed);
        assert_eq!(orig.len(), 122);
        assert_eq!(nodes[0].first, 0xffff_fffe);
        assert_eq!(nodes[0].second, 0x0000_062c);
        for i in 0..orig.len() {
            if orig[i].first == 0xffff_ffff {
                assert_eq!(nodes[i], orig[i], "sentinel {i} untouched");
            } else {
                assert_eq!(nodes[i].first, 0xffff_fffe, "node {i} marked");
                assert_eq!(
                    nodes[i].second,
                    orig[i].second & 0x00ff_ffff,
                    "node {i} length masked"
                );
                assert_eq!(nodes[i].addr, orig[i].addr);
            }
        }
        assert!(orig.iter().all(|n| n.addr != row.v17));
    }

    #[test]
    fn r609ce_513070_gate_and_oracle_state() {
        let mut ready = 0;
        for (i, row) in R609CE_513070_ROWS.iter().enumerate() {
            let gate = r609ce_513070_gate(row.be8, row.bec, row.d40, 0);
            assert_eq!(gate, R609CE_513070_GATE_EXPECTED[i], "{}", row.name);
            assert_eq!(row.bec, 0);
            assert_eq!(row.d40, 0);
            assert_eq!(row.bf4, 0);
            assert_eq!(row.c3c00, 0);
            assert_eq!(row.a90a0, 0);
            assert_eq!(row.src_first, 6308);
            assert_eq!(row.dst_first, 0);
            assert_eq!(row.dst_pre_fnv, 0x52a0_1c06_c060_9875);
            assert_eq!(row.a909c, 0);
            assert_eq!(row.a5cc, 0);
            assert_eq!(row.ae90, 0);
            assert_eq!(row.ae94, 0);
            assert!(row.src_fnv & 0xffff_ffff_0000_0000 != 0);
            if gate {
                ready += 1;
                let (n909c, nae90, nae94) =
                    r609ce_513070_after(row.a90a0, row.b5c, row.a909c, row.c3c00, row.bf4);
                assert_eq!(n909c, row.b5c);
                assert_eq!(nae90, 0);
                assert_eq!(nae94, row.b5c);
                assert_eq!(R609CE_513070_ORACLE_909C[i], row.b5c);
                assert_eq!(R609CE_513070_ORACLE_A5CC[i], 2);
                assert_eq!(R609CE_513070_ORACLE_AE90[i], 0);
                assert_eq!(R609CE_513070_ORACLE_AE94[i], row.b5c);
                assert_eq!(R609CE_513070_ORACLE_RET[i], 0x1234);
                assert!(R609CE_513070_SNAPSHOT_MATCHES[i]);
            } else {
                assert_eq!(R609CE_513070_ORACLE_909C[i], 0);
                assert_eq!(R609CE_513070_ORACLE_A5CC[i], 0);
                assert_eq!(R609CE_513070_ORACLE_AE90[i], 0);
                assert_eq!(R609CE_513070_ORACLE_AE94[i], 0);
                assert_eq!(R609CE_513070_ORACLE_RET[i], 0);
                assert!(!R609CE_513070_SNAPSHOT_MATCHES[i]);
            }
        }
        assert_eq!(ready, 3);
        assert_eq!(r609ce_513070_path("SaveData\\"), R609CE_513070_PATH);
        assert_eq!(R609CE_513070_PATH, "SaveData\\replay.rp4");
        // rep movsd ecx=0x629 dwords = 6308 bytes; the 82A5CC=2 write lands
        // inside the copied snapshot at offset 0xFE0, and 82AE90 is exactly
        // one byte past the 6308-byte block.
        assert_eq!(0x82a5ccu32 - 0x8295ecu32, 0xfe0);
        assert_eq!(0x82ae90u32 - 0x8295ecu32, 6308);
        assert_eq!(6308u32, 0x629 * 4);
    }

    #[test]
    fn r609ce_565598_dump_early_exit_and_oracle_steps() {
        assert_eq!(R609CE_565598_ACTIVE_COUNTS, [10, 9, 9, 8, 8, 2, 2]);
        let mut total = 0usize;
        for row in R609CE_565598_ACTIVE_ROWS {
            let [slot, x, y, tx, ty, dx, dy] = row;
            assert!(slot < 32);
            assert_eq!(x, tx, "slot {slot}");
            assert_eq!(y, ty, "slot {slot}");
            assert_eq!(
                r609ce_565598_run(x, y, tx, ty, dx, dy, 256, u32::MAX),
                (x, y, 0)
            );
            total += 1;
        }
        assert_eq!(total, 48);
        assert_eq!(
            total as u32,
            R609CE_565598_ACTIVE_COUNTS.iter().sum::<u32>()
        );
        for (i, g) in R609CE_565598_GLOBALS.iter().enumerate() {
            assert_eq!(g[0], R609CE_565598_9F55A4, "{}", R609CE_DUMPS[i]);
            assert_eq!(g[1], R609CE_565598_9F55A8, "{}", R609CE_DUMPS[i]);
            assert_eq!(g[2], R609CE_565598_9F55A0, "{}", R609CE_DUMPS[i]);
            assert_eq!(g[3], R609CE_565598_9F034F, "{}", R609CE_DUMPS[i]);
            assert_eq!(g[4], R609CE_565598_9F035C[i], "{}", R609CE_DUMPS[i]);
        }
        assert_eq!(R609CE_565598_9F035C[5], 0);
        assert_eq!(R609CE_565598_SHIFT, 0);
        assert_eq!(
            [
                r609ce_565598_dest(0, R609CE_565598_9F55A0, R609CE_565598_SHIFT),
                r609ce_565598_dest(1, R609CE_565598_9F55A0, R609CE_565598_SHIFT),
                r609ce_565598_dest(2, R609CE_565598_9F55A0, R609CE_565598_SHIFT),
            ],
            [0x009f_0420, 0x009f_0424, 0x009f_0428]
        );
        // Oracle on the dumped 0x565598 body with dump globals and a
        // controlled state: x=10,y=20 -> tx=13,ty=18, dx=1,dy=0xFF.
        assert_eq!(
            r609ce_565598_run(10, 20, 13, 18, 1, 0xff, 256, u32::MAX),
            (13, 18, 3)
        );
        assert_eq!(
            r609ce_565598_run(10, 20, 13, 18, 1, 0xff, 1, u32::MAX),
            (11, 19, 1)
        );
        assert_eq!(
            r609ce_565598_run(10, 20, 13, 18, 1, 0xff, 256, 0),
            (11, 19, 0)
        );
        assert_eq!(
            r609ce_565598_run(10, 20, 13, 18, 1, 0xff, 0, u32::MAX),
            (10, 20, 0)
        );
    }

    #[test]
    fn r609ce_534c50_dump_565_buffer_oracle() {
        assert_eq!(R609CE_534C50_PAIRFINAL_VA, 0x061f_2dd0);
        assert_eq!(R609CE_534C50_TAG, 0x78);
        assert_eq!((R609CE_534C50_W, R609CE_534C50_H), (16, 16));
        assert_eq!(R609CE_534C50_ZERO_WORDS, 12);
        assert_eq!(
            &R609CE_534C50_WORDS[..8],
            &[0x0256, 0x0256, 0x0256, 0x0256, 0x0256, 0x0256, 0x0216, 0x0215]
        );
        assert_eq!(R609CE_534C50_WORDS.iter().filter(|&&w| w == 0).count(), 12);
        assert_eq!(r609ce_534c50_convert_word(0x0256, true), 0x8136);
        assert_eq!(r609ce_534c50_convert_word(0x0000, true), 0);
        assert_eq!(r609ce_534c50_convert_word(0x0000, false), 0x8000);
        assert_eq!(r609ce_534c50_convert_word(0x1234, true), 0x8914);
        assert_eq!(r609ce_534c50_convert_word(0xffff, true), 0xffff);

        let mut out = [0u16; 256];
        for (k, &a2_nonzero) in [true, false].iter().enumerate() {
            r609ce_534c50_convert_words(&R609CE_534C50_WORDS, &mut out, a2_nonzero);
            assert_eq!(&out[..8], &R609CE_534C50_ORACLE_FIRST8[k]);
            assert_eq!(
                r609ce_fnv1a64(&u16_bytes(&out)),
                R609CE_534C50_ORACLE_FNV[k],
                "a2_nonzero={a2_nonzero}"
            );
            assert_eq!(
                out.iter().filter(|&&w| w == 0).count() as u32,
                R609CE_534C50_ORACLE_ZERO_WORDS[k]
            );
        }
    }

    #[test]
    fn r609ce_51b750_dump_rows_and_oracle_names() {
        for (i, row) in R609CE_51B750_ROWS.iter().enumerate() {
            assert_eq!(row.name, R609CE_DUMPS[i]);
            assert_eq!(row.v7c4bec, 0);
            assert_eq!(row.v7c4be4, 0);
            assert_eq!(row.v853b80, 0);
            assert_eq!(row.v8539ac, 0x20);
            assert!(r609ce_51b750_gate(row.v7c4bec));
            if row.name == "dialog" {
                assert_eq!((row.v8539a4, row.v8539a8), (640, 480));
            } else {
                assert_eq!((row.v8539a4, row.v8539a8), (3840, 2160));
            }
        }
        assert_eq!(
            r609ce_51b750_name(R609CE_51B750_PREFIX, 1),
            R609CE_51B750_ORACLE_PATHS[0]
        );
        assert_eq!(
            r609ce_51b750_name(R609CE_51B750_PREFIX, 2),
            R609CE_51B750_ORACLE_PATHS[1]
        );
        assert_eq!(
            r609ce_51b750_capture_args(3840, 2160, 0x1234),
            R609CE_51B750_ORACLE_9E7FC0
        );
        assert_eq!(
            r609ce_51b750_capture_args(640, 480, 0x1234),
            [0, 0, 640, 480, 0x1244]
        );
        assert_eq!(R609CE_51B750_ORACLE_551970, [3840, 2160, 32, 16]);
        assert_eq!(R609CE_51B750_ORACLE_COUNTER, 2);
        assert_eq!(R609CE_51B750_ORACLE_CALLS.len(), 10);
        assert_eq!(R609CE_51B750_ORACLE_CALLS[0], "504dd0");
        assert_eq!(R609CE_51B750_ORACLE_CALLS[9], "551e40");
        assert_eq!(R609CE_51B750_ORACLE_9E7FDC, 1);
    }

    #[test]
    fn r609ce_55bcf0_dump_oracle_bytes_and_state() {
        assert_eq!(R609CE_55BCF0_FLAGS, [1, 1, 1, 1, 1, 5, 1]);
        assert_eq!(R609CE_55BCF0_VALUE, 2);
        assert_eq!(R609CE_55BCF0_PRE_AB1, 1);
        assert_eq!(R609CE_55BCF0_STATE_AFTER, 7);
        assert_eq!(R609CE_55BCF0_CALLBACK_AFTER, 0x0055_bb30);
        assert_eq!(R609CE_55BCF0_ATEXIT_ARG, 0x0055_c010);
        for (i, row) in R609CE_55BCF0_ROWS.iter().enumerate() {
            assert_eq!(row.name, R609CE_DUMPS[i]);
            assert_eq!(row.flags, R609CE_55BCF0_FLAGS[i]);
            assert_eq!(row.value, 2);
            assert_eq!(row.pre_state, 1);
            assert_eq!(row.pre_ab1, 1);
            assert_eq!(row.pre_v39bc, 0x0057_3d80);
            assert_eq!(row.pre_v3998, 0);
            let (bytes, changed) = r609ce_55bcf0_apply(row.flags, row.value, row.pre_ab1);
            assert_eq!(bytes.b84, row.post_b84, "{}", row.name);
            assert_eq!(bytes.b85, row.post_b85, "{}", row.name);
            assert_eq!(bytes.b86, row.post_b86, "{}", row.name);
            assert_eq!(bytes.b87, row.post_b87, "{}", row.name);
            assert_eq!(bytes.ab2, row.post_ab2, "{}", row.name);
            assert_eq!(bytes.ab7, row.post_ab7, "{}", row.name);
            assert_eq!(bytes.ab1, row.post_ab1, "{}", row.name);
            assert!(!changed);
            assert_eq!(r609ce_55bcf0_state_after(row.pre_state), row.post_state);
            assert_eq!(row.post_state, 7);
            assert_eq!(
                r609ce_55bcf0_callback_after(row.pre_state, row.pre_v39bc),
                row.post_v39bc
            );
            assert_eq!(row.post_v39bc, 0x0055_bb30);
            assert_eq!(row.ret, 0);
            assert_eq!(row.post_b87, 2);
            assert_eq!(row.post_ab7, 2);
            assert_eq!(row.post_ab2, 0);
            assert_eq!(row.post_b85, 0);
            assert_eq!(row.post_b86, 0);
        }
        assert_eq!(
            R609CE_55BCF0_ROWS
                .iter()
                .map(|r| r.post_b84)
                .collect::<Vec<_>>(),
            vec![0, 0, 0, 0, 0, 1, 0]
        );
        // branch coverage of the pure flag model (bit4 mode and bit6 -> ab7=1)
        let (b, changed) = r609ce_55bcf0_apply(0x11, 2, 1);
        assert_eq!(
            (b.b84, b.b85, b.b86, b.b87, b.ab2, b.ab7, b.ab1, changed),
            (0, 0, 0, 2, 1, 2, 1, false)
        );
        let (b, changed) = r609ce_55bcf0_apply(0x40, 7, 0);
        assert_eq!((b.b87, b.ab7, b.ab1, changed), (7, 1, 0, false));
        let (b, changed) = r609ce_55bcf0_apply(0, 7, 1);
        assert_eq!(
            (b.b84, b.b85, b.b86, b.b87, b.ab2, b.ab7, b.ab1, changed),
            (0, 0, 0, 7, 0, 7, 0, true)
        );
    }
}
