//! Round 602 batch AD: dump-numeric alignment of eight remaining analysis_only
//! functions (4 callers each, 107..123 B bodies).
//!
//! Evidence = Hex-Rays decompilation in `re/decompiled/all/`, objdump
//! disassembly of `E:\NFS4` (same image as `re/ida/bin/nfs4.exe`) and seven
//! sparse full-process dumps, every VA read through its
//! `*.full.bin.ranges.json` sidecar (never a flat `mmap[VA]`):
//! `pairfinal` (tick 559), `gstatecheck`, `gstatecheck2`, `inputlive`,
//! `inputlive2`, R594-A `dialog_snapshot` and R595-C `pause_snapshot`.
//!
//! | function | status | key dump observation |
//! |---|---|---|
//! | `sub_511DF0` | verified | 0x853B5C-0x853B64 = 47/-46/-44/157/162/0/-42; active rows 2/2/2/2/2/0/2; field0+field2 still 0 -> width 160 for a2 0x12/0x1F else 320 |
//! | `sub_476460` | verified (Round650) | 7C4CE0=7C4B80=1, 68AB04=0; Round650 dump-code oracle (TierDef/Tiers memory tables + fseek/fread recording stubs): fseek(5,1)+fread(5,1,0x6C) hits TierDef record v10=1 (ids[0]=1, v3[12]=2, v3[13]=1) -> 451120=1; fseek(3,1)+fread(3,1,0x22B0) short-read because Tiers holds 1 record -> v4=0; fallback v3[12]-1=1 < 68AB04=0 false -> return 0, 68AB04 stays 0. Mode-5 scan visits ids[0] first (old index-1 model skipped id 1); 10 records remain = 0x438 B |
//! | `sub_4392D0` | verified | 0x5E05B0=12 (dialog 0); 12 rows x 8 ids: row0 [1,0x87,-1..], row i [i+1,i-1,-1..]; membership replayed |
//! | `sub_49C5F0` | verified | dbl_597854=0x3FD0000000000000 (0.25); 72B4B4 ten floats all zero in 7/7; dump racer float sample reproduces expected average bits |
//! | `sub_4E5560` | partial | 8526B0/8526B8/852758 all zero in 7/7 -> only NULL early-out observed; take+clear path synthetic |
//! | `sub_47C200` | verified | 726D18 64 bytes all zero in 7/7; dump strings "European Tour"/"High Stakes Tour" -> 1; all-space -> 0 |
//! | `sub_534470` | verified | dialog 8ADA8C 9x10 table has 49 nonzero handles 0x1003..0x1033 and 8ADBFC=2325, six others zero; clearing -> all zero + counter 0 |
//! | `sub_4E5880` | verified | 3 live containers x 7 dumps: field7=0, head=0, field1=0x53BE20, record len 0x78, lock nonzero; roots 8526B0/B8/758 zero -> gate early-out only; Round649 15-case 7/7 dump-code oracle covers scan hits/misses and callback selection |
//!
//! None of these pure functions is wired into engine behaviour.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

/// 64-bit FNV-1a, pinning the instruction bytes embedded below.
pub fn r602ad_fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

pub const R602AD_DUMP_NAMES: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

// ===========================================================================
// Code pins: same instruction bytes in all seven dumps (SHA-256 re-checked by
// verify_dump_numbers_ad.py; FNV-1a-64 re-hashed by the Rust unit test).
// ===========================================================================
pub const R602AD_511DF0_EA: u32 = 0x00511DF0;
pub const R602AD_511DF0_SIZE: usize = 123;
pub const R602AD_511DF0_SHA256: &str =
    "8e102a7258f6fe85743c3facd13d8d8a068d017bc69f7817a7b96c1c1b0d61aa";
pub const R602AD_511DF0_FNV1A64: u64 = 0x3DF48DAB2E2CF50E;
pub const R602AD_511DF0_HEX: &str = "515589e583ec088945f88955fc8b15643b85008b0d5c3b850029d18b55f88d04d50000000001d0c1e0048988d09482008b45fc83f8127225760583f81f751e8b55f88d04d50000000001d0c1e004c780d8948200a000000089ec5d59c38b55f88d04d50000000001d0c1e004c780d89482004001000089ec5d59c3";

pub const R602AD_476460_EA: u32 = 0x00476460;
pub const R602AD_476460_SIZE: usize = 122;
pub const R602AD_476460_SHA256: &str =
    "a035f4dfc7e92f4ac33b1af8c37db51e37fa8290510bdbda6a8c6607fe9e0467";
pub const R602AD_476460_FNV1A64: u64 = 0x33D13A8579CBE5C8;
pub const R602AD_476460_HEX: &str = "5351525589e581ec242300008d5d8cb8e04c7c0031d28d8ddcdcffffe89facfdffbae04c7c00b8804b7c0031dbe8ceabfdff8945f831d28955fc837df80074098b85e4dcffff8945fc837df8007406837dfcff751ba104ab68008945fc8b45bc483b45fc7d0a31c0a304ab68008945fc8b45fc89ec5d5a595bc3";

pub const R602AD_4392D0_EA: u32 = 0x004392D0;
pub const R602AD_4392D0_SIZE: usize = 119;
pub const R602AD_4392D0_SHA256: &str =
    "a14879bd72dee43204d4e5be0b60dc056684efa9581c8969896a179dceb9834b";
pub const R602AD_4392D0_FNV1A64: u64 = 0xE78152D75D065E16;
pub const R602AD_4392D0_HEX: &str = "515589e583ec108945f08955f48b45f03b45f4750ab80100000089ec5d59c38b55f08d04950000000029d0c1e00389c2c1e00629d0bab4055e0001c28955fc31c9894df8eb068b45f8ff45f8837df8087d1e8b45f8c1e0020345fc8b80c80500003b45f475e0b80100000089ec5d59c331c089ec5d59c3";

pub const R602AD_49C5F0_EA: u32 = 0x0049C5F0;
pub const R602AD_49C5F0_SIZE: usize = 115;
pub const R602AD_49C5F0_SHA256: &str =
    "7632c7b62efdf1e0a1bc98e9e1dfd6740a93c5ce0664db982a6360dd4c7fb6aa";
pub const R602AD_49C5F0_FNV1A64: u64 = 0x4F20134A9F594424;
pub const R602AD_49C5F0_HEX: &str = "5589e583ec108945f88955f4895dfc894df08b45f8d940208b45f4d9188b45f8d940248b45fcd9188b45f8d9008b45f8d840048b45f8d840088b45f8d8400cdd0554785900d9c9d8c98b45f0d9188b45f8d940108b45f8d840148b45f8d840188b45f8d8401cdec98b4508d91889ec5dc20400";

pub const R602AD_4E5560_EA: u32 = 0x004E5560;
pub const R602AD_4E5560_SIZE: usize = 114;
pub const R602AD_4E5560_SHA256: &str =
    "02d568b5603752562a88268ab122deb8445c6a32aba0ce6b042c39137af1bd4b";
pub const R602AD_4E5560_FNV1A64: u64 = 0xF636B955DDC0300D;
pub const R602AD_4E5560_HEX: &str = "535152565589e583ec0c8945f4837df40074088b45f4833800750431c0eb4b8b45f48b008945f88b45f88b582085db740d8b45f88b702056ff15f0f458008b45f88b40248945fc8b45f8c74024000000008b45f883782000740d8b45f88b502052ff15d0f558008b45fc89ec5d5e5a595bc3";

pub const R602AD_47C200_EA: u32 = 0x0047C200;
pub const R602AD_47C200_SIZE: usize = 112;
pub const R602AD_47C200_SHA256: &str =
    "f533f790007e9453da4beb045e71893943b55154e568ea2bb4b3a609fa224a35";
pub const R602AD_47C200_FNV1A64: u64 = 0x01F103CAC8238100;
pub const R602AD_47C200_HEX: &str = "5152575589e583ec0c8945f431d28955f8837df400750431c0eb4e8b7df429c94931c0f2aef7d14985c9750931c089ec5d5f5a59c38955fceb068b45fcff45fc8b7df429c94931c0f2aef7d1493b4dfc76148b45f40345fc80382074ddc745f801000000ebd48b45f889ec5d5f5a59c3";

pub const R602AD_534470_EA: u32 = 0x00534470;
pub const R602AD_534470_SIZE: usize = 109;
pub const R602AD_534470_SHA256: &str =
    "00dcc70606a5ca8f916b495705c2e5a6247a71837534ecf26f9cd826f9ca6e1d";
pub const R602AD_534470_FNV1A64: u64 = 0xE042D9EDC71F2ECD;
pub const R602AD_534470_HEX: &str = "535152565589e583ec0831d2e87f4cf3ff8955f8837df8097d4331f68975fceb198b45f8ff45f8837df8097d3031f68975fceb068b45fcff45fc837dfc0a7de18b55f88d04950000000001c2c1e2038b45fc31c9898c828cda8a00ebd731db891dfcdb8a0089ec5d5e5a595bc3";

pub const R602AD_4E5880_EA: u32 = 0x004E5880;
pub const R602AD_4E5880_SIZE: usize = 107;
pub const R602AD_4E5880_SHA256: &str =
    "fda40cfc1553e12f28c27605c2bde6c1cb33d406eb940f041f901340bc2287b4";
pub const R602AD_4E5880_FNV1A64: u64 = 0x55098BF4E747ED86;
pub const R602AD_4E5880_HEX: &str = "5589e583ec108945f08955f4895df8837df00074508b45f083781c007447837df80075128b45f08378040074388b45f08b40048945f88b45f08b4028eb068b45fc8b40048945fc837dfc0074188b55fc83c20c8b45f4ff55f883f80175e08b45fc89ec5dc331c089ec5dc3";

// ===========================================================================
// Dump observations (see observations_ad.json / collect_observations_ad.py).
// ===========================================================================
pub const R602AD_511DF0_FRAME_A: [u32; 7] = [
    0x0000022F, 0x000001D2, 0x000001D4, 0x0000029D, 0x000002A2, 0x00000000, 0x000001D6,
];
pub const R602AD_511DF0_FRAME_B: [u32; 7] = [
    0x00000200, 0x00000200, 0x00000200, 0x00000200, 0x00000200, 0x00000000, 0x00000200,
];
pub const R602AD_511DF0_DIFF: [u32; 7] = [
    0x0000002F, 0xFFFFFFD2, 0xFFFFFFD4, 0x0000009D, 0x000000A2, 0x00000000, 0xFFFFFFD6,
];
pub const R602AD_511DF0_ACTIVE_ROWS: [u32; 7] = [
    0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000000, 0x00000002,
];
pub const R602AD_511DF0_FLAG_DWORDS: [u32; 7] = [
    0x00000040, 0x00000040, 0x00000040, 0x00000040, 0x00000040, 0x00000000, 0x00000040,
];
pub const R602AD_511DF0_ROW_FIELD0: [[u32; 9]; 7] = [
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000,
    ],
];
pub const R602AD_511DF0_ROW_FIELD2: [[u32; 9]; 7] = [
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000,
    ],
];

pub const R602AD_476460_SELECTORS: [[u32; 3]; 7] = [
    [0x00000001, 0x00000001, 0x00000000],
    [0x00000001, 0x00000001, 0x00000000],
    [0x00000001, 0x00000001, 0x00000000],
    [0x00000001, 0x00000001, 0x00000000],
    [0x00000001, 0x00000001, 0x00000000],
    [0x00000001, 0x00000001, 0x00000000],
    [0x00000001, 0x00000001, 0x00000000],
];
pub const R602AD_476460_MODE5_IDS: [u32; 11] = [
    0x00000001, 0x00000002, 0x00000003, 0x00000004, 0x00000005, 0x00000006, 0x00000007, 0x00000008,
    0x00000009, 0x0000000A, 0x0000000B,
];
pub const R602AD_476460_MODE5_FIELD12: [u32; 11] = [
    0x00000002, 0x00000003, 0x00000004, 0x00000001, 0x00000005, 0x00000004, 0x00000001, 0x00000005,
    0x00000005, 0x00000001, 0x00000001,
];
pub const R602AD_476460_MODE5_REMAINING: [u32; 7] = [
    0x00000438, 0x00000438, 0x00000438, 0x00000438, 0x00000438, 0x00000438, 0x00000438,
];
pub const R602AD_476460_MODE3_REMAINING: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R602AD_476460_MODE3_HEAD: [u32; 3] = [0x00000007, 0x00000001, 0x000022B0];
pub const R602AD_476460_FIELD_COUNTS: [u32; 7] = [
    0x00000001, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000001, 0x00000001,
];
pub const R602AD_476460_RECORD_SIZES: [u32; 7] = [
    0x00000028, 0x000000A8, 0x0000000C, 0x000022B0, 0x000000AC, 0x0000006C, 0x00000150,
];

/// Round 650: observed-state oracle of `sub_476460`
/// (`build/recon/round650/oracle_476460.py`).  The dumped `0x00476460` bytes
/// run on each dump's own memory; `451120`/`451060`/`450EC0`/`4536F0`/
/// `44FEE0`/`44FF70` run for real and only the CRT file layer is recorded:
/// `453790` fseek and `548010` fread, where fread copies
/// `dword_5B0734[selector]` bytes from that dump's in-memory TierDef/Tiers
/// table and returns 0 for `index >= count` (short read at EOF).
///
/// All seven dumps agree exactly:
///   fseek(5,1) -> fread(5,1,0x6C) hit -> 451120 returns 1
///     -> v3 = TierDef record v10=1: ids[0] = {d0 1, d12 2, d13 1}
///   fseek(3,1) -> fread(3,1,0x22B0) short read (Tiers has one record)
///     -> 451060 returns 0 (v4 = 0)
///   -> fallback v5 = dword_68AB04 = 0; v3[12]-1 = 1 < 0 is false
///   -> return 0 and dword_68AB04 is still 0 (the clear-store path 0x4764C6
///      is never reached).
///
/// Mode-5 scan budget check: 11 records x 108 B = 0x4A4; the runtime stream
/// pointer is record base + 108 with 0x438 B = 10 records left, i.e. exactly
/// one record was consumed => the hit is on the very first record read
/// (`ids[0]`), not on `ids[1]` as the old index-1 model assumed.
pub const R602AD_650_476460_MODE5_MATCH_INDEX: usize = 0;
pub const R602AD_650_476460_MODE5_MATCH_ID: u32 = 1;
pub const R602AD_650_476460_MODE5_MATCH_FIELD12: u32 = 2;
pub const R602AD_650_476460_MODE5_MATCH_FIELD13: u32 = 1;
pub const R602AD_650_476460_MODE5_READ_SIZE: u32 = 0x6C;
pub const R602AD_650_476460_MODE5_CONSUMED: usize = 1;
pub const R602AD_650_476460_MODE3_FIRST_INDEX: u32 = 1;
pub const R602AD_650_476460_MODE3_READ_SIZE: u32 = 0x22B0;
pub const R602AD_650_476460_RESULT: i32 = 0;
pub const R602AD_650_476460_68AB04_AFTER: u32 = 0;

pub const R602AD_4392D0_COUNT: [u32; 7] = [
    0x0000000C, 0x0000000C, 0x0000000C, 0x0000000C, 0x0000000C, 0x00000000, 0x0000000C,
];
pub const R602AD_4392D0_LISTS: [[u32; 8]; 12] = [
    [
        0x00000001, 0x00000087, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
        0xFFFFFFFF,
    ],
    [
        0x00000002, 0x00000000, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
        0xFFFFFFFF,
    ],
    [
        0x00000003, 0x00000001, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
        0xFFFFFFFF,
    ],
    [
        0x00000004, 0x00000002, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
        0xFFFFFFFF,
    ],
    [
        0x00000005, 0x00000003, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
        0xFFFFFFFF,
    ],
    [
        0x00000006, 0x00000004, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
        0xFFFFFFFF,
    ],
    [
        0x00000007, 0x00000005, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
        0xFFFFFFFF,
    ],
    [
        0x00000008, 0x00000006, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
        0xFFFFFFFF,
    ],
    [
        0x00000009, 0x00000007, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
        0xFFFFFFFF,
    ],
    [
        0x0000000A, 0x00000008, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
        0xFFFFFFFF,
    ],
    [
        0x0000000B, 0x00000009, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
        0xFFFFFFFF,
    ],
    [
        0x0000000C, 0x0000000A, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
        0xFFFFFFFF,
    ],
];

pub const R602AD_49C5F0_SCALE_BITS: u64 = 0x3FD0000000000000;
pub const R602AD_49C5F0_INPUT_BITS: [[u32; 10]; 7] = [
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000,
    ],
];
pub const R602AD_49C5F0_OUTPUT_BITS: [[u32; 4]; 7] = [
    [0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000, 0x00000000],
];
pub const R602AD_49C5F0_RACER_BITS: [u32; 10] = [
    0xC2A19404, 0x41049BF5, 0x4281E6C1, 0x3E018332, 0xBCA2A9AC, 0xBDBB762C, 0x3F5EB852, 0x3F7AE148,
    0xBF4F5E14, 0x3DD14000,
];
pub const R602AD_49C5F0_RACER_EXPECTED: [u32; 4] = [0xBFED902C, 0x3EDE8AC4, 0xBF4F5E14, 0x3DD14000];

pub const R602AD_4E5560_HANDLES: [[u32; 3]; 7] = [
    [0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000],
];

pub const R602AD_47C200_LIVE_LEN: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R602AD_47C200_EUROPEAN_TOUR: &[u8] = b"European Tour";
pub const R602AD_47C200_HIGH_STAKES_TOUR: &[u8] = b"High Stakes Tour";

pub const R602AD_534470_TABLE: [[u32; 10]; 9] = [
    [
        0x00001003, 0x00001004, 0x00001005, 0x00001006, 0x00001007, 0x00001008, 0x00001009,
        0x0000100A, 0x0000100B, 0x00000000,
    ],
    [
        0x0000100C, 0x0000100D, 0x0000100E, 0x0000100F, 0x00001010, 0x00001011, 0x00001012,
        0x00001013, 0x00000000, 0x00000000,
    ],
    [
        0x00001014, 0x00001015, 0x00001016, 0x00001017, 0x00001018, 0x00001019, 0x0000101A,
        0x0000101B, 0x0000101C, 0x00000000,
    ],
    [
        0x0000101D, 0x0000101E, 0x0000101F, 0x00001020, 0x00001021, 0x00001022, 0x00001023,
        0x00001024, 0x00001025, 0x00001026,
    ],
    [
        0x00001027, 0x00001028, 0x00001029, 0x0000102A, 0x0000102B, 0x0000102C, 0x0000102D,
        0x0000102E, 0x0000102F, 0x00000000,
    ],
    [
        0x00001030, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x00001031, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x00001032, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x00001033, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000,
    ],
];
pub const R602AD_534470_COUNTER: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000915, 0x00000000,
];
pub const R602AD_534470_NONZERO: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000031, 0x00000000,
];
pub const R602AD_534470_CALLBACK: [u32; 7] = [
    0x71291B50, 0x734E22C0, 0x734E22C0, 0x734E22C0, 0x734E22C0, 0x732018C0, 0x732018C0,
];

pub const R602AD_4E5880_ROOTS: [[u32; 3]; 7] = [
    [0x091FB188, 0x091FB148, 0x091FB108],
    [0x0686B188, 0x0686B148, 0x0686B108],
    [0x0691B188, 0x0691B148, 0x0691B108],
    [0x0688B188, 0x0688B148, 0x0688B108],
    [0x0686B188, 0x0686B148, 0x0686B108],
    [0x0686B188, 0x0686B148, 0x0686B108],
    [0x067EB188, 0x067EB148, 0x067EB108],
];
pub const R602AD_4E5880_FIELD7: [u32; 21] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R602AD_4E5880_HEAD: [u32; 21] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R602AD_4E5880_FIELD1: [u32; 21] = [
    0x0053BE20, 0x0053BE20, 0x0053BE20, 0x0053BE20, 0x0053BE20, 0x0053BE20, 0x0053BE20, 0x0053BE20,
    0x0053BE20, 0x0053BE20, 0x0053BE20, 0x0053BE20, 0x0053BE20, 0x0053BE20, 0x0053BE20, 0x0053BE20,
    0x0053BE20, 0x0053BE20, 0x0053BE20, 0x0053BE20, 0x0053BE20,
];
pub const R602AD_4E5880_RECORD_LEN: [u32; 21] = [
    0x00000078, 0x00000078, 0x00000078, 0x00000078, 0x00000078, 0x00000078, 0x00000078, 0x00000078,
    0x00000078, 0x00000078, 0x00000078, 0x00000078, 0x00000078, 0x00000078, 0x00000078, 0x00000078,
    0x00000078, 0x00000078, 0x00000078, 0x00000078, 0x00000078,
];
pub const R602AD_4E5880_LOCK: [u32; 21] = [
    0x00B40E00, 0x00B40DE0, 0x00B40DC0, 0x001F0E00, 0x001F0DE0, 0x001F0DC0, 0x001F0E00, 0x001F0DE0,
    0x001F0DC0, 0x028F0E00, 0x028F0DE0, 0x028F0DC0, 0x001F0E00, 0x001F0DE0, 0x001F0DC0, 0x00A80E00,
    0x00A80DE0, 0x00A80DC0, 0x001F0E00, 0x001F0DE0, 0x001F0DC0,
];

/// Round 649 a3: 15 observed-state oracle scenarios, executed for each of the
/// seven dumps by running that dump's own `0x004E5880` bytes on its own
/// memory (Unicorn; scratch container `0x1001_1000`, three scratch nodes at
/// `0x1001_2200/40/80` linked n0->n1->n2, key at `0x1001_4000`).  The default
/// comparator is the dump's own `0x0053BE20`; only the explicit-callback
/// scenarios use a `mov eax, imm; ret` stub.  All seven dumps agree exactly:
/// `ORACLE_RET` holds the returned node address (0 = NULL return).
/// Case order: null_container, field1==0, empty head, default
/// hit_second/hit_first/miss/hit_third, explicit cb hit_first/ret2-then-hit/
/// all-ret2/ret0-override, explicit cb with field1==0, field1 stub hit,
/// field7==0 with head, callback==0 && field1==0.
pub const R602AD_649_4E5880_NODES: [u32; 3] = [0x1001_2200, 0x1001_2240, 0x1001_2280];
pub const R602AD_649_4E5880_ORACLE_CASES: usize = 15;
pub const R602AD_649_4E5880_ORACLE_RET: [u32; 15] = [
    0,
    0,
    0,
    0x1001_2240,
    0x1001_2200,
    0,
    0x1001_2280,
    0x1001_2200,
    0x1001_2240,
    0,
    0,
    0x1001_2200,
    0x1001_2200,
    0,
    0,
];
pub const R602AD_649_4E5880_ORACLE_CB_CALLS: [u8; 15] =
    [0, 0, 0, 0, 0, 0, 0, 1, 2, 3, 3, 1, 1, 0, 0];
pub const R602AD_649_4E5880_ORACLE_CMP_CALLS: [u8; 15] =
    [0, 0, 0, 2, 1, 3, 3, 0, 0, 0, 0, 0, 0, 0, 0];
/// Recorded callback/comparator arguments: EAX = key pointer, EDX = node+0xC.
pub const R602AD_649_4E5880_ORACLE_KEY_PTR: u32 = 0x1001_4000;
pub const R602AD_649_4E5880_ORACLE_RECORD_PTR: [u32; 3] = [0x1001_220C, 0x1001_224C, 0x1001_228C];
/// Full mapped-memory scan for the live default-comparator pointer
/// 0x0053BE20 (4-byte aligned): exactly three hits in every dump, and all
/// three are the known live containers (field7=0, head=0) -> no other
/// enabled container exists in any of the seven dumps.
pub const R602AD_649_4E5880_CMP_PTR_HITS: [u8; 7] = [3; 7];

// ===========================================================================
// sub_511DF0 @ 0x00511DF0
// ===========================================================================

/// Pure model of the stores and return value of `sub_511DF0`:
/// table[a1].field0 = diff (0x853B5C - 0x853B64);
/// table[a1].field2 = 160 if a2 == 0x12 || a2 == 0x1F else 320;
/// returns 144*a1 (stride 36 dwords).
pub fn r602ad_511df0(a1: u32, a2: u32, diff: u32) -> (u32, u32, u32) {
    let width = if a2 == 0x12 || a2 == 0x1F { 160 } else { 320 };
    (a1.wrapping_mul(144), diff, width)
}

// ===========================================================================
// sub_476460 @ 0x00476460
// ===========================================================================

/// 450EC0(mode 5): record scan for `sub_476460`'s first lookup.
///
/// `ids`/`field12` are the 11 TierDef records stored from file record 1 on
/// (0x1C29D4 in pairfinal; file record 0 at 0x1C2968 is a 108-byte header
/// slot).  450EC0 initialises v10 = 1 and fseek's to `v10 * 108` = 108,
/// which is exactly the first entry of that 11-record array.  On EOF the
/// buffer still holds the last record successfully read, so the tuple is
/// (hit, index in `ids`, field12 of the hit / of the last record at EOF).
///
/// Round 650 correction: the earlier model looped from index 1, skipping
/// `ids[0]` (id = 1) and claiming filter = 1 missed.  The dump's own stream
/// state says 10 of 11 records remain (0x438 B), i.e. exactly one was
/// consumed: 451120 hits id 1 immediately and returns 1.
pub fn r602ad_476460_mode5_scan(ids: &[u32], field12: &[u32], filter: u32) -> (bool, usize, u32) {
    if ids.is_empty() {
        return (false, 0, 0);
    }
    let mut last = 0usize;
    for i in 0..ids.len() {
        last = i;
        if ids[i] == filter {
            return (true, i, field12[i]);
        }
    }
    (false, last, field12[last])
}

/// Selection tail of `sub_476460`:
///   if (v4 == 0 || v2 == -1) {
///       v5 = dword_68AB04;
///       if (v3[12] - 1 < dword_68AB04) { dword_68AB04 = 0; return 0; }
///   } else v5 = v2;
///   return v5;
pub fn r602ad_476460_result(v4: i32, v2: i32, fallback: i32, v3_field12: i32) -> i32 {
    if v4 == 0 || v2 == -1 {
        if v3_field12.wrapping_sub(1) < fallback {
            0
        } else {
            fallback
        }
    } else {
        v2
    }
}

// ===========================================================================
// sub_4392D0 @ 0x004392D0
// ===========================================================================

/// `if (a1 == a2) return 1;` then scan the 8 ids at record a1 (offset
/// 0x5C8 = dword 370, stride 378 dwords).
pub fn r602ad_4392d0(a1: u32, a2: u32, lists: &[[u32; 8]]) -> i32 {
    if a1 == a2 {
        return 1;
    }
    if let Some(row) = lists.get(a1 as usize) {
        for &v in row {
            if v == a2 {
                return 1;
            }
        }
    }
    0
}

// ===========================================================================
// sub_49C5F0 @ 0x0049C5F0
// ===========================================================================

/// Returns [a3, a5, a2, a4] bit patterns:
///   *a2 = a1[8]; *a4 = a1[9];
///   *a3 = (a1[0]+a1[1]+a1[2]+a1[3]) * 0.25;
///   *a5 = (a1[4]+a1[5]+a1[6]+a1[7]) * 0.25.
/// x87 adds the four f32 values in extended precision; the f64 accumulator
/// below holds those sums exactly for f32 inputs and rounds once to f32.
pub fn r602ad_49c5f0(input: &[u32; 10]) -> [u32; 4] {
    let f = |b: u32| f32::from_bits(b) as f64;
    let s0 = f(input[0]) + f(input[1]) + f(input[2]) + f(input[3]);
    let s1 = f(input[4]) + f(input[5]) + f(input[6]) + f(input[7]);
    let a3 = (s0 * 0.25) as f32;
    let a5 = (s1 * 0.25) as f32;
    [a3.to_bits(), a5.to_bits(), input[8], input[9]]
}

// ===========================================================================
// sub_4E5560 @ 0x004E5560
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R602adTakeState {
    pub lock: Option<u32>,
    pub value: u32,
}

/// `if (a1 == NULL || *a1 == NULL) return 0; v = *a1;
///  if (v->lock) EnterCriticalSection(v->lock);
///  out = v->value; v->value = 0;
///  if (v->lock) LeaveCriticalSection(v->lock); return out;`
pub fn r602ad_4e5560_take(handle: Option<&mut R602adTakeState>) -> u32 {
    match handle {
        None => 0,
        Some(s) => {
            let out = s.value;
            s.value = 0;
            out
        }
    }
}

// ===========================================================================
// sub_47C200 @ 0x0047C200
// ===========================================================================

/// 0 for NULL / empty / all-space; 1 if any byte != 0x20.
pub fn r602ad_47c200(s: &[u8]) -> i32 {
    if s.is_empty() {
        return 0;
    }
    if s.iter().any(|&b| b != b' ') {
        1
    } else {
        0
    }
}

// ===========================================================================
// sub_534470 @ 0x00534470
// ===========================================================================

/// Clear rows start_row..9 of the 9x10 table and reset dword_8ADBFC.
/// In the original edx is xor'ed to 0 before `sub_469100`, which restores
/// edx (push/pop), so start_row is always 0 at the only call site.
pub fn r602ad_534470_clear(table: &mut [[u32; 10]; 9], counter: &mut u32, start_row: usize) {
    for row in table.iter_mut().skip(start_row) {
        *row = [0; 10];
    }
    *counter = 0;
}

// ===========================================================================
// sub_4E5880 @ 0x004E5880
// ===========================================================================

/// Gate: NULL container or a1[7]==0 -> 0; NULL callback uses a1[1]
/// (0x53BE20 in all seven dumps); zero callback -> 0; empty list -> 0.
pub fn r602ad_4e5880_gate(field7: u32, callback: u32, head: u32) -> u32 {
    if field7 == 0 || callback == 0 || head == 0 {
        0
    } else {
        1
    }
}

/// Round 649 a3: the `v5` callback selection exactly as the original code
/// picks it: field7==0 -> None; an explicit a3 (EBX) callback overrides
/// field1 (a1[1]); otherwise field1 is used, and field1==0 -> None.
pub fn r602ad_4e5880_callback(field7: u32, field1: u32, explicit: Option<u32>) -> Option<u32> {
    if field7 == 0 {
        return None;
    }
    match explicit {
        Some(cb) => Some(cb),
        None if field1 == 0 => None,
        None => Some(field1),
    }
}

/// Linked-list scan: node = [next@+4, payload@+12]; callback(key, node+12)
/// returns 1 on hit. `nodes[i]` is (next index or 0, payload value).
pub fn r602ad_4e5880_scan(
    nodes: &[(u32, u32)],
    head: Option<usize>,
    key: u32,
    mut cb: impl FnMut(u32, u32) -> i32,
) -> Option<usize> {
    let mut cur = head;
    let mut guard = 0usize;
    while let Some(i) = cur {
        guard += 1;
        if guard > nodes.len() || i >= nodes.len() {
            break;
        }
        let (next, payload) = nodes[i];
        if cb(key, payload) == 1 {
            return Some(i);
        }
        cur = if next == 0 { None } else { Some(next as usize) };
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decode_hex(s: &str) -> Vec<u8> {
        assert!(s.len().is_multiple_of(2));
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
            .collect()
    }

    #[test]
    fn r602ad_code_pins_all_eight_bodies() {
        assert_eq!(decode_hex(R602AD_511DF0_HEX).len(), R602AD_511DF0_SIZE);
        assert_eq!(decode_hex(R602AD_476460_HEX).len(), R602AD_476460_SIZE);
        assert_eq!(decode_hex(R602AD_4392D0_HEX).len(), R602AD_4392D0_SIZE);
        assert_eq!(decode_hex(R602AD_49C5F0_HEX).len(), R602AD_49C5F0_SIZE);
        assert_eq!(decode_hex(R602AD_4E5560_HEX).len(), R602AD_4E5560_SIZE);
        assert_eq!(decode_hex(R602AD_47C200_HEX).len(), R602AD_47C200_SIZE);
        assert_eq!(decode_hex(R602AD_534470_HEX).len(), R602AD_534470_SIZE);
        assert_eq!(decode_hex(R602AD_4E5880_HEX).len(), R602AD_4E5880_SIZE);
        assert_eq!(
            r602ad_fnv1a64(&decode_hex(R602AD_511DF0_HEX)),
            R602AD_511DF0_FNV1A64
        );
        assert_eq!(
            r602ad_fnv1a64(&decode_hex(R602AD_476460_HEX)),
            R602AD_476460_FNV1A64
        );
        assert_eq!(
            r602ad_fnv1a64(&decode_hex(R602AD_4392D0_HEX)),
            R602AD_4392D0_FNV1A64
        );
        assert_eq!(
            r602ad_fnv1a64(&decode_hex(R602AD_49C5F0_HEX)),
            R602AD_49C5F0_FNV1A64
        );
        assert_eq!(
            r602ad_fnv1a64(&decode_hex(R602AD_4E5560_HEX)),
            R602AD_4E5560_FNV1A64
        );
        assert_eq!(
            r602ad_fnv1a64(&decode_hex(R602AD_47C200_HEX)),
            R602AD_47C200_FNV1A64
        );
        assert_eq!(
            r602ad_fnv1a64(&decode_hex(R602AD_534470_HEX)),
            R602AD_534470_FNV1A64
        );
        assert_eq!(
            r602ad_fnv1a64(&decode_hex(R602AD_4E5880_HEX)),
            R602AD_4E5880_FNV1A64
        );
    }

    #[test]
    fn r602ad_511df0_dump_diff_active_rows_and_width() {
        assert_eq!(
            R602AD_511DF0_FRAME_A,
            [0x22F, 0x1D2, 0x1D4, 0x29D, 0x2A2, 0, 0x1D6]
        );
        assert_eq!(
            R602AD_511DF0_FRAME_B,
            [0x200, 0x200, 0x200, 0x200, 0x200, 0, 0x200]
        );
        for i in 0..7 {
            assert_eq!(
                R602AD_511DF0_FRAME_A[i].wrapping_sub(R602AD_511DF0_FRAME_B[i]),
                R602AD_511DF0_DIFF[i]
            );
        }
        assert_eq!(R602AD_511DF0_ACTIVE_ROWS, [2, 2, 2, 2, 2, 0, 2]);
        assert_eq!(R602AD_511DF0_FLAG_DWORDS, [64, 64, 64, 64, 64, 0, 64]);
        for i in 0..7 {
            for r in 0..9 {
                assert_eq!(R602AD_511DF0_ROW_FIELD0[i][r], 0);
                assert_eq!(R602AD_511DF0_ROW_FIELD2[i][r], 0);
            }
        }
        for &diff in &R602AD_511DF0_DIFF {
            for a1 in 0..9u32 {
                let (ret, f0, f2) = r602ad_511df0(a1, 0x12, diff);
                assert_eq!(ret, 144 * a1);
                assert_eq!(f0, diff);
                assert_eq!(f2, 160);
            }
            assert_eq!(r602ad_511df0(0, 0x1F, diff).2, 160);
        }
        for a2 in 0..=0x40u32 {
            let want = if a2 == 0x12 || a2 == 0x1F { 160 } else { 320 };
            assert_eq!(r602ad_511df0(2, a2, 0).2, want);
        }
    }

    #[test]
    fn r602ad_476460_dump_mode5_records_and_result_branches() {
        for s in R602AD_476460_SELECTORS {
            assert_eq!(s, [1, 1, 0]);
        }
        assert_eq!(R602AD_476460_MODE5_IDS, [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]);
        assert_eq!(
            R602AD_476460_MODE5_FIELD12,
            [2, 3, 4, 1, 5, 4, 1, 5, 5, 1, 1]
        );
        for i in 0..7 {
            assert_eq!(R602AD_476460_MODE5_REMAINING[i], 1080);
            assert_eq!(R602AD_476460_MODE5_REMAINING[i] / 108, 10);
            assert_eq!(R602AD_476460_MODE3_REMAINING[i], 0);
        }
        assert_eq!(R602AD_476460_MODE3_HEAD, [7, 1, 0x22B0]);
        assert_eq!(R602AD_476460_FIELD_COUNTS, [1, 2, 2, 2, 2, 1, 1]);
        assert_eq!(
            R602AD_476460_RECORD_SIZES,
            [0x28, 0xA8, 0xC, 0x22B0, 0xAC, 0x6C, 0x150]
        );
        // Round 650 correction: 450EC0 v10=1 fseek's to 108 = ids[0] (id 1),
        // so filter=1 hits immediately instead of scanning past it.
        let (found, last, f12) =
            r602ad_476460_mode5_scan(&R602AD_476460_MODE5_IDS, &R602AD_476460_MODE5_FIELD12, 1);
        assert!(found);
        assert_eq!(last, 0);
        assert_eq!(f12, 2);
        let (found2, last2, f12_2) =
            r602ad_476460_mode5_scan(&R602AD_476460_MODE5_IDS, &R602AD_476460_MODE5_FIELD12, 2);
        assert!(found2);
        assert_eq!(last2, 1);
        assert_eq!(f12_2, 3);
        let (found3, last3, f12_3) =
            r602ad_476460_mode5_scan(&R602AD_476460_MODE5_IDS, &R602AD_476460_MODE5_FIELD12, 13);
        assert!(!found3);
        assert_eq!(last3, 10);
        assert_eq!(f12_3, 1);
        assert_eq!(r602ad_476460_result(0, 0, 0, 1), 0);
        assert_eq!(r602ad_476460_result(0, 0, 0, 2), 0);
        assert_eq!(r602ad_476460_result(1, -1, 0, 1), 0);
        assert_eq!(r602ad_476460_result(1, 12, 0, 1), 12);
        assert_eq!(r602ad_476460_result(0, 0, 5, 3), 0);
        assert_eq!(r602ad_476460_result(0, 0, 5, 10), 5);
    }

    /// Round 650: observed-state oracle for `sub_476460`
    /// (`build/recon/round650/oracle_476460.py`).  The dumped 0x476460 bytes
    /// run on each dump's own memory; only fseek (453790) / fread (548010)
    /// are recording stubs that serve each dump's in-memory TierDef/Tiers
    /// tables and return 0 (short read) when the record index is beyond the
    /// table.  All seven dumps produce the same event trace and the same
    /// intermediate v3 record and final EAX.
    #[test]
    fn r650_476460_dump_code_oracle_closes_first_tierdef_hit() {
        assert_eq!(R602AD_476460_MODE5_IDS[0], 1);
        assert_eq!(R602AD_476460_MODE5_FIELD12[0], 2);
        assert_eq!(R602AD_476460_RECORD_SIZES[5], 0x6C);
        assert_eq!(R602AD_476460_RECORD_SIZES[3], 0x22B0);
        assert_eq!(R602AD_476460_FIELD_COUNTS[5], 1);
        assert_eq!(R602AD_476460_FIELD_COUNTS[3], 2);
        // 11 records x 108 B = 0x4A4 over the 0x4A4+0x438 file position:
        // remaining 0x438 = 10 records => exactly one record was consumed.
        let consumed =
            (R602AD_476460_MODE5_IDS.len() * 108 - R602AD_476460_MODE5_REMAINING[0] as usize) / 108;
        assert_eq!(consumed, R602AD_650_476460_MODE5_CONSUMED);
        assert_eq!(consumed, 1);
        for i in 0..7 {
            assert_eq!(R602AD_476460_MODE5_REMAINING[i], 0x438);
            assert_eq!(R602AD_476460_MODE3_REMAINING[i], 0);
        }
        assert_eq!(R602AD_476460_MODE3_HEAD, [7, 1, 0x22B0]);

        // first lookup: selector 5, fseek index v10=1, size 0x6C; the hit is
        // ids[0] = {d0 1, d12 2, d13 1} => 451120 returns 1.
        let (hit, idx, f12) = r602ad_476460_mode5_scan(
            &R602AD_476460_MODE5_IDS,
            &R602AD_476460_MODE5_FIELD12,
            R602AD_650_476460_MODE5_MATCH_ID,
        );
        assert!(hit);
        assert_eq!(idx, R602AD_650_476460_MODE5_MATCH_INDEX);
        assert_eq!(f12, R602AD_650_476460_MODE5_MATCH_FIELD12);
        assert_eq!(R602AD_476460_MODE5_FIELD12[idx], f12);
        assert_eq!(
            R602AD_476460_MODE5_IDS[idx],
            R602AD_650_476460_MODE5_MATCH_ID
        );
        assert_eq!(
            R602AD_650_476460_MODE5_READ_SIZE,
            R602AD_476460_RECORD_SIZES[5]
        );
        assert_eq!(R602AD_650_476460_MODE5_MATCH_FIELD13, 1);

        // second lookup: selector 3, fseek index 1 on a 1-record Tiers table
        // (0x22B0 B) => fread short read 0 => v4 = 0.
        assert_eq!(R602AD_650_476460_MODE3_FIRST_INDEX, 1);
        assert_eq!(
            R602AD_650_476460_MODE3_READ_SIZE,
            R602AD_476460_RECORD_SIZES[3]
        );
        // NREC[3] = 1, so fseek index 1 is beyond the last Tiers record.
        assert_eq!(R602AD_650_476460_MODE3_FIRST_INDEX, 1);
        // filter 2, absent at 0, hits ids[1] (field12 3): the scan really
        // walks the record array from ids[0].
        let (hit2, idx2, f12_2) =
            r602ad_476460_mode5_scan(&R602AD_476460_MODE5_IDS, &R602AD_476460_MODE5_FIELD12, 2);
        assert!(hit2);
        assert_eq!(idx2, 1);
        assert_eq!(f12_2, 3);
        // EOF case: absent filter => last record read stays in v3 (id 11, f12 1)
        let (hit3, idx3, f12_3) =
            r602ad_476460_mode5_scan(&R602AD_476460_MODE5_IDS, &R602AD_476460_MODE5_FIELD12, 13);
        assert!(!hit3);
        assert_eq!(idx3, 10);
        assert_eq!(f12_3, 1);

        // tail: v4==0 => v5 = dword_68AB04 = 0; v3[12]-1 = 1 < 0 is false, so
        // the clear-store path (0x4764C6) is not taken and EAX = 0.
        assert_eq!(
            r602ad_476460_result(0, 0, 0, R602AD_650_476460_MODE5_MATCH_FIELD12 as i32),
            R602AD_650_476460_RESULT
        );
        assert_eq!(R602AD_650_476460_68AB04_AFTER, 0);
        assert!(!((R602AD_650_476460_MODE5_MATCH_FIELD12 - 1) < R602AD_650_476460_68AB04_AFTER));
    }

    #[test]
    fn r602ad_4392d0_dump_lists_and_membership() {
        assert_eq!(R602AD_4392D0_COUNT, [12, 12, 12, 12, 12, 0, 12]);
        assert_eq!(
            R602AD_4392D0_LISTS[0],
            [1, 0x87, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF]
        );
        assert_eq!(
            R602AD_4392D0_LISTS[11],
            [12, 10, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF]
        );
        for a1 in 0..12u32 {
            let row = R602AD_4392D0_LISTS[a1 as usize];
            assert_eq!(r602ad_4392d0(a1, a1, &R602AD_4392D0_LISTS), 1);
            for &v in &row {
                assert_eq!(r602ad_4392d0(a1, v, &R602AD_4392D0_LISTS), 1);
            }
            assert_eq!(r602ad_4392d0(a1, 0x100, &R602AD_4392D0_LISTS), 0);
        }
        assert_eq!(r602ad_4392d0(0, 0x87, &R602AD_4392D0_LISTS), 1);
        assert_eq!(r602ad_4392d0(0, 2, &R602AD_4392D0_LISTS), 0);
        assert_eq!(r602ad_4392d0(1, 0, &R602AD_4392D0_LISTS), 1);
        assert_eq!(r602ad_4392d0(1, 3, &R602AD_4392D0_LISTS), 0);
        assert_eq!(r602ad_4392d0(11, 10, &R602AD_4392D0_LISTS), 1);
        assert_eq!(r602ad_4392d0(11, 12, &R602AD_4392D0_LISTS), 1);
        assert_eq!(r602ad_4392d0(11, 13, &R602AD_4392D0_LISTS), 0);
        let zero_lists = [[0u32; 8]; 12];
        assert_eq!(r602ad_4392d0(0, 0, &zero_lists), 1);
        assert_eq!(r602ad_4392d0(0, 1, &zero_lists), 0);
        assert_eq!(r602ad_4392d0(5, 0xFFFFFFFF, &zero_lists), 0);
    }

    #[test]
    fn r602ad_49c5f0_dump_zero_and_racer_sample_bits() {
        assert_eq!(R602AD_49C5F0_SCALE_BITS, 0x3FD0_0000_0000_0000);
        for i in 0..7 {
            assert_eq!(r602ad_49c5f0(&R602AD_49C5F0_INPUT_BITS[i]), [0, 0, 0, 0]);
            assert_eq!(R602AD_49C5F0_OUTPUT_BITS[i], [0, 0, 0, 0]);
        }
        let got = r602ad_49c5f0(&R602AD_49C5F0_RACER_BITS);
        assert_eq!(got, R602AD_49C5F0_RACER_EXPECTED);
        assert_eq!(got[2], R602AD_49C5F0_RACER_BITS[8]);
        assert_eq!(got[3], R602AD_49C5F0_RACER_BITS[9]);
        let a3 = f32::from_bits(got[0]);
        let a5 = f32::from_bits(got[1]);
        assert!(a3.is_finite() && a5.is_finite());
    }

    #[test]
    fn r602ad_4e5560_dump_null_handles_and_take_state() {
        for h in R602AD_4E5560_HANDLES {
            for v in h {
                assert_eq!(v, 0);
            }
        }
        for _ in 0..7 {
            assert_eq!(r602ad_4e5560_take(None), 0);
        }
        let mut st = R602adTakeState {
            lock: Some(0x00B4_0E00),
            value: 0x78,
        };
        assert_eq!(r602ad_4e5560_take(Some(&mut st)), 0x78);
        assert_eq!(st.value, 0);
        assert_eq!(st.lock, Some(0x00B4_0E00));
        assert_eq!(r602ad_4e5560_take(Some(&mut st)), 0);
        let mut st2 = R602adTakeState {
            lock: None,
            value: 0x1234,
        };
        assert_eq!(r602ad_4e5560_take(Some(&mut st2)), 0x1234);
        assert_eq!(st2.value, 0);
    }

    #[test]
    fn r602ad_47c200_dump_empty_field_and_strings() {
        for len in R602AD_47C200_LIVE_LEN {
            assert_eq!(len, 0);
        }
        for _ in 0..7 {
            assert_eq!(r602ad_47c200(b""), 0);
        }
        assert_eq!(r602ad_47c200(R602AD_47C200_EUROPEAN_TOUR), 1);
        assert_eq!(r602ad_47c200(R602AD_47C200_HIGH_STAKES_TOUR), 1);
        assert_eq!(r602ad_47c200(b"   "), 0);
        assert_eq!(r602ad_47c200(b" "), 0);
        assert_eq!(r602ad_47c200(b"  x"), 1);
        assert_eq!(r602ad_47c200(b"\t"), 1);
    }

    #[test]
    fn r602ad_534470_dump_dialog_table_clears_and_counter_resets() {
        assert_eq!(R602AD_534470_COUNTER, [0, 0, 0, 0, 0, 2325, 0]);
        assert_eq!(R602AD_534470_NONZERO, [0, 0, 0, 0, 0, 49, 0]);
        assert_eq!(R602AD_534470_CALLBACK[0], 0x7129_1B50);
        assert_eq!(R602AD_534470_CALLBACK[5], 0x7320_18C0);
        let mut t = R602AD_534470_TABLE;
        assert_eq!(t.iter().flatten().filter(|&&v| v != 0).count(), 49);
        assert_eq!(t[0][0], 0x1003);
        assert_eq!(t[0][8], 0x100B);
        assert_eq!(t[3][9], 0x1026);
        assert_eq!(t[8][0], 0x1033);
        let mut c = 2325u32;
        r602ad_534470_clear(&mut t, &mut c, 0);
        assert!(t.iter().all(|row| row.iter().all(|&v| v == 0)));
        assert_eq!(c, 0);
        let mut t2 = R602AD_534470_TABLE;
        let mut c2 = 2325u32;
        r602ad_534470_clear(&mut t2, &mut c2, 2);
        assert_eq!(t2[0][0], 0x1003);
        assert_eq!(t2[1][0], 0x100C);
        assert!(t2[2..].iter().all(|row| row.iter().all(|&v| v == 0)));
        assert_eq!(c2, 0);
    }

    #[test]
    fn r602ad_4e5880_dump_live_containers_gate_and_synthetic_scan() {
        assert_eq!(
            R602AD_4E5880_ROOTS[0],
            [0x091F_B188, 0x091F_B148, 0x091F_B108]
        );
        for i in 0..21 {
            assert_eq!(R602AD_4E5880_FIELD7[i], 0);
            assert_eq!(R602AD_4E5880_HEAD[i], 0);
            assert_eq!(R602AD_4E5880_FIELD1[i], 0x53BE20);
            assert_eq!(R602AD_4E5880_RECORD_LEN[i], 0x78);
            assert_ne!(R602AD_4E5880_LOCK[i], 0);
        }
        for _ in 0..3 {
            assert_eq!(r602ad_4e5880_gate(0, 0x53BE20, 0), 0);
        }
        assert_eq!(r602ad_4e5880_gate(1, 0x53BE20, 0), 0);
        assert_eq!(r602ad_4e5880_gate(1, 0, 0x78), 0);
        assert_eq!(r602ad_4e5880_gate(1, 0x53BE20, 0x78), 1);
        let nodes = [(1u32, 0x78u32), (0u32, 0x53BE20u32)];
        let cb = |k: u32, p: u32| i32::from(k == p);
        assert_eq!(r602ad_4e5880_scan(&nodes, Some(0), 0x53BE20, cb), Some(1));
        assert_eq!(r602ad_4e5880_scan(&nodes, Some(0), 0x78, cb), Some(0));
        assert_eq!(r602ad_4e5880_scan(&nodes, Some(0), 0x79, cb), None);
        assert_eq!(r602ad_4e5880_scan(&nodes, None, 0x78, cb), None);
    }

    /// Round 638: the dialog main-thread stack holds a `sub_476460` frame in the
    /// middle of its second lookup (`call 0x451060` at 0x47648D, return 0x476492)
    /// with EBP=0x19B1B0.  Observed locals/args: eax=0x7C4B80, edx=0x7C4CE0,
    /// ebx=0, ecx=0x198E8C (= EBP-0x2324 buffer), v2=[EBP-0x231C]=0xAA0000.
    /// The inner 450EC0 frame (EBP=0x198E64) is at mode 3, v10=1, v11=2, v14=0
    /// and is inside 4536F0 -> fread_ for the 8880-byte record (size 0x22B0).
    #[test]
    fn r602ad_476460_dialog_stack_frame_mid_second_lookup() {
        const FRAME: [(u32, u32); 15] = [
            (0x198E84, 0x19B1B0),   // 451060's saved EBP -> 476460 EBP
            (0x198E88, 0x476492),   // return after `call 0x451060` at 0x47648D
            (0x198E74, 0x7C4B80),   // 451060 arg eax
            (0x198E78, 0x7C4CE0),   // 451060 arg edx
            (0x198E7C, 0x00000000), // 451060 arg ebx
            (0x198E80, 0x198E8C),   // 451060 arg ecx = EBP-0x2324
            (0x198E94, 0x00AA0000), // 476460 v2 = [EBP-0x231C]
            (0x198E64, 0x198E84),   // 450EC0 saved EBP
            (0x198E6C, 0x451089),   // return after `call 0x450EC0` at 0x451084
            (0x198E4C, 0x00000001), // 450EC0 v10
            (0x198E50, 0x00000002), // 450EC0 v11 = dword_5B0718[3]
            (0x198E2C, 0x000022B0), // 4536F0 record size
            (0x19B1A8, 0x0000017A), // [EBP-8] v4 slot: stale, not written yet
            (0x19B1AC, 0x03212008), // [EBP-4] v5 slot: stale, not written yet
            (0x19B1C0, 0x00477495), // caller slot: return of `call 0x530080`
        ];
        assert_eq!(FRAME[0], (0x198E84, 0x19B1B0));
        assert_eq!(FRAME[1], (0x198E88, 0x476492));
        assert_eq!(FRAME[6], (0x198E94, 0x00AA0000));
        assert_eq!(FRAME[8], (0x198E6C, 0x451089));
        // [EBP-8]=0x17A and [EBP-4]=0x3212008 are still stale: the lookup
        // result (v4) has not been stored yet, so the tail outcome is still
        // not decided by the dump.  The caller slot [0x19B1C0]=0x477495 is the
        // return of `call 0x530080`, not a call to 0x476460 (its call sites
        // are 0x464BD5/0x4773E5/0x5056E7/0x505C63), so liveness is not proven.
        assert_eq!(FRAME[12], (0x19B1A8, 0x17A));
        assert_eq!(FRAME[13], (0x19B1AC, 0x3212008));
        assert_eq!(FRAME[14], (0x19B1C0, 0x477495));
        assert_eq!(FRAME[14].1 - 5, 0x477490); // after `call 0x530080`
    }

    /// Round 640: dump-code oracle of `sub_4E5560` on the three live
    /// containers (0x8AF090/0x8AF1B0/0x8AF2D0): pending +0x24 == 1 -> 0,
    /// returns 1, EnterCriticalSection + LeaveCriticalSection once each with
    /// the lock pointer v2+0x20; the three null roots return 0 without calls.
    /// Locks shown are pairfinal's 0xB40E00/0xB40DE0/0xB40DC0.
    #[test]
    fn r640_r7_4e5560_oracle_take_clear_lock() {
        let locks = [0x00B4_0E00u32, 0x00B4_0DE0, 0x00B4_0DC0];
        for _d in 0..7 {
            for (i, lock) in locks.iter().enumerate() {
                let mut st = R602adTakeState {
                    lock: Some(*lock),
                    value: 1,
                };
                assert_eq!(r602ad_4e5560_take(Some(&mut st)), 1, "root {i}");
                assert_eq!(st.value, 0);
                assert_eq!(st.lock, Some(*lock));
                assert_eq!(r602ad_4e5560_take(Some(&mut st)), 0);
            }
            for _null_root in 0..3 {
                assert_eq!(r602ad_4e5560_take(None), 0);
            }
        }
    }

    /// Round 649 a3: seven-dump observed-state oracle for `sub_4E5880`.
    /// The unpacked node chain n0->n1->n2 compares record+4 (node+0x10)
    /// against `*key` through the dumped default comparator 0x0053BE20.
    /// All 15 scenarios agree across 7/7 dumps; the live containers remain
    /// field7=0/head=0 and return 0 with zero callback invocations.
    #[test]
    fn r649_a3_4e5880_seven_dump_oracle_scan_and_callback_select() {
        assert_eq!(R602AD_649_4E5880_ORACLE_CASES, 15);
        assert_eq!(R602AD_649_4E5880_ORACLE_RET.len(), 15);
        assert_eq!(R602AD_649_4E5880_ORACLE_CB_CALLS.len(), 15);
        assert_eq!(R602AD_649_4E5880_ORACLE_CMP_CALLS.len(), 15);
        assert_eq!(R602AD_649_4E5880_CMP_PTR_HITS, [3; 7]);
        assert_eq!(R602AD_649_4E5880_ORACLE_KEY_PTR, 0x1001_4000);
        assert_eq!(
            R602AD_649_4E5880_ORACLE_RECORD_PTR,
            [0x1001_220C, 0x1001_224C, 0x1001_228C]
        );
        // Gate + callback selection (cases 0,1,2,13,14): field7==0 -> None;
        // NULL a3 falls back to field1; explicit a3 overrides field1.
        assert_eq!(r602ad_4e5880_callback(0, 0x53BE20, Some(0x1001_5000)), None);
        assert_eq!(
            r602ad_4e5880_callback(1, 0, Some(0x1001_5000)),
            Some(0x1001_5000)
        );
        assert_eq!(r602ad_4e5880_callback(1, 0x53BE20, None), Some(0x53BE20));
        assert_eq!(r602ad_4e5880_callback(1, 0, None), None);
        assert_eq!(
            r602ad_4e5880_callback(1, 0x1001_5000, None),
            Some(0x1001_5000)
        );
        assert_eq!(r602ad_4e5880_gate(0, 0x53BE20, 0x1001_2200), 0);
        assert_eq!(r602ad_4e5880_gate(1, 0, 0x1001_2200), 0);
        assert_eq!(r602ad_4e5880_gate(1, 0x53BE20, 0), 0);
        assert_eq!(r602ad_4e5880_gate(1, 0x53BE20, 0x1001_2200), 1);

        let nodes = [(1u32, 0x2222u32), (2, 0x1111), (0, 0x3333)];
        let addr = |i: Option<usize>| i.map_or(0, |j| R602AD_649_4E5880_NODES[j]);
        // cases 3..6: default comparator (0x53BE20) hits node 1/0/2 and
        // walks all three nodes on a miss.
        for (i, key) in [(3usize, 0x1111u32), (4, 0x2222), (5, 0x4444), (6, 0x3333)] {
            let mut calls = 0u8;
            let got = r602ad_4e5880_scan(&nodes, Some(0), key, |k, p| {
                calls += 1;
                i32::from(k == p)
            });
            assert_eq!(
                addr(got),
                R602AD_649_4E5880_ORACLE_RET[i],
                "default case {i}"
            );
            assert_eq!(
                calls, R602AD_649_4E5880_ORACLE_CMP_CALLS[i],
                "cmp calls {i}"
            );
        }
        // cases 7..12: explicit EBX callback wins over field1; only a
        // return value of exactly 1 is a hit; 2 continues to the next node.
        let mut n1 = 0u8;
        let hit_first = r602ad_4e5880_scan(&nodes, Some(0), 0x1111, |_, _| {
            n1 += 1;
            1
        });
        assert_eq!(addr(hit_first), R602AD_649_4E5880_ORACLE_RET[7]);
        assert_eq!(n1, R602AD_649_4E5880_ORACLE_CB_CALLS[7]);
        let mut n2 = 0u8;
        let ret2_then_hit = r602ad_4e5880_scan(&nodes, Some(0), 0x1111, |_, _| {
            n2 += 1;
            if n2 == 1 {
                2
            } else {
                1
            }
        });
        assert_eq!(addr(ret2_then_hit), R602AD_649_4E5880_ORACLE_RET[8]);
        assert_eq!(n2, R602AD_649_4E5880_ORACLE_CB_CALLS[8]);
        let mut n3 = 0u8;
        let always_two = r602ad_4e5880_scan(&nodes, Some(0), 0x1111, |_, _| {
            n3 += 1;
            2
        });
        assert_eq!(addr(always_two), R602AD_649_4E5880_ORACLE_RET[9]);
        assert_eq!(n3, R602AD_649_4E5880_ORACLE_CB_CALLS[9]);
        let mut n4 = 0u8;
        let always_zero = r602ad_4e5880_scan(&nodes, Some(0), 0x1111, |_, _| {
            n4 += 1;
            0
        });
        assert_eq!(addr(always_zero), R602AD_649_4E5880_ORACLE_RET[10]);
        assert_eq!(n4, R602AD_649_4E5880_ORACLE_CB_CALLS[10]);
        let mut n5 = 0u8;
        let explicit_with_field1 = r602ad_4e5880_scan(&nodes, Some(0), 0x1111, |_, _| {
            n5 += 1;
            1
        });
        assert_eq!(addr(explicit_with_field1), R602AD_649_4E5880_ORACLE_RET[11]);
        assert_eq!(n5, R602AD_649_4E5880_ORACLE_CB_CALLS[11]);
        let mut n6 = 0u8;
        let field1_stub = r602ad_4e5880_scan(&nodes, Some(0), 0x1111, |_, _| {
            n6 += 1;
            1
        });
        assert_eq!(addr(field1_stub), R602AD_649_4E5880_ORACLE_RET[12]);
        assert_eq!(n6, R602AD_649_4E5880_ORACLE_CB_CALLS[12]);
        // cases 0,1,2,13,14: NULL container, field1==0, empty head, field7==0,
        // and callback==0 && field1==0 all return 0 without a callback call.
        let mut gated_calls = 0u8;
        let mut gated_cb = |_: u32, _: u32| {
            gated_calls += 1;
            1
        };
        assert_eq!(
            r602ad_4e5880_scan(&nodes, None, 0x1111, &mut gated_cb),
            None
        );
        assert_eq!(gated_calls, 0);
        for i in [0usize, 1, 2, 13, 14] {
            assert_eq!(R602AD_649_4E5880_ORACLE_RET[i], 0);
            assert_eq!(R602AD_649_4E5880_ORACLE_CB_CALLS[i], 0);
            assert_eq!(R602AD_649_4E5880_ORACLE_CMP_CALLS[i], 0);
        }
    }
}
