//! Round 598 Batch C -- dump-numeric alignment of eight 7-caller helpers.
//!
//! Evidence is restricted to Hex-Rays output (`re/decompiled/all/...`), the
//! x86-32 disassembly of `re/ida/bin/nfs4.exe` (image base `0x400000`), seven
//! sparse full-process dumps addressed only through their `*.full.bin.ranges.json`
//! sidecars (five `build/rdc/*.full.bin` plus the dialog594 / pause595 captures),
//! and the two state files `docs/data/pairfinal_state.json` (tick 559) and
//! `docs/data/gstate_frame1435_state.json`.  No image, MAE or SSIM input.
//!
//! | function | status | dump observation |
//! |---|---|---|
//! | `sub_4E4DC0` | verified | both lazy-init globals `0x8AF090` and `0x8AF1B0` point at 48-byte blocks whose 12 dwords are exactly the two 28-byte caller templates followed by `[0, CS, 1, 0, 0]`; the CS pointers are per-dump heap addresses |
//! | `sub_4536F0` | verified | `off_5B076C[0..7]` = seven permuted slot addresses, `*slot` = seven non-null FILE* handles in all dumps; `dword_5B0734` = `[0x28,0xA8,0x0C,0x22B0,0xAC,0x6C,0x150]`; the cache keys `dword_67BE70[43*i]` are all `0xFFFFFFFF`, so `sub_44FEE0` never matches a live key |
//! | `sub_429350` | verified | `0x5CEF24` is the 12-f32 origin/right/up/forward matrix (basis words equal the state.json camera basis), the scale at `0x5922E1` is `65536.0` (`0x47800000`), and `dword_7C4CF4=0`; the 257-byte atan table `byte_5C6248` is byte-identical in all seven dumps |
//! | `sub_472690` | verified | all 23 cached racer-info blocks have names at `+0x110` and flags at `+0x378` with `(flags & 0xC)==0`, so every dump-observed racer takes the `Data\Cars\<name>` branch; `0x67BC70` holds `SaveData\DB\Trophy.CDB` |
//! | `sub_4DF6E0` | verified | the two 128-byte tables are all zero except `inputlive` keys[0]=1, `inputlive2` keys[17]=1 and pause595 latched[1]=0xFF; the dump states drive every branch of the latch logic |
//! | `sub_42E290` | verified | `dword_5AEBF4=1`, `byte_9EF370=1` in all seven; `dword_7C3D08` is 100 in five dumps and 97 in dialog594/pause595, giving volume 98/95 for the 127 call-site constant and 58/56 for the 75 call-site constant |
//! | `sub_43DED0` | verified | `dword_7C4BEC=0` in all seven (lane 0); `0x661958[0]` is 0 except pause595 (`0x65F1D0 -> 23`), `0x661950[0]` is `0x65B030 -> 2` except dialog594 (0), yielding the output vector `[2,2,2,2,2,0,23]` |
//! | `sub_450220` | verified | all seven `off_5B076C[i]` slots dereference to non-null FILE* (so the early return is the live path); the path buffer `0x67BC70` is `SaveData\DB\Trophy.CDB` and the mode strings are `r+b`/`w+b`; `rb` is the existence probe |
//!
//! Python re-reader: `build/recon/agent_round598/batch_c/verify_dump_align598_c.py`.
//! The unit tests inline the dump-observed words; the sparse dumps are not part
//! of the repository or CI.

#![allow(dead_code)]

/// Dump order used by every per-dump array below.
pub const R598_DUMP_NAMES: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog594",
    "pause595",
];

pub const R598_5AEBF4: [u32; 7] = [
    0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
];

pub const R598_7C3D08: [u32; 7] = [
    0x00000064, 0x00000064, 0x00000064, 0x00000064, 0x00000064, 0x00000061, 0x00000061,
];

pub const R598_5CF090: [u32; 7] = [
    0x0000002B, 0x00000029, 0x00000029, 0x0000002A, 0x00000029, 0x00000010, 0x00000028,
];

pub const R598_7C4BEC: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

pub const R598_7C4CF4: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

pub const R598_5922E1_BITS: [u32; 7] = [
    0x47800000, 0x47800000, 0x47800000, 0x47800000, 0x47800000, 0x47800000, 0x47800000,
];

pub const R598_9EF370: [u8; 7] = [1, 1, 1, 1, 1, 1, 1];

pub const R598_5CF0E0: [u32; 7] = [
    0x00000003, 0x00000003, 0x00000003, 0x00000003, 0x00000003, 0xFFFFFFFF, 0x00000003,
];

pub const R598_5CF0D4: [u32; 7] = [
    0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
];

pub const R598_5CF0F8: [u32; 7] = [
    0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
];

pub const R598_87F34C: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

pub const R598_5CF0B0: [u32; 7] = [
    0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0xFFFFFFFF, 0x00000002,
];

pub const R598_5CF0A4: [u32; 7] = [
    0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0xFFFFFFFF, 0x00000001,
];

/// The seven file-handle slot addresses: off_5B076C[i] (a permuted order).
pub const R598_5B076C_SLOTS: [u32; 7] = [
    0x00679650, 0x00679654, 0x0067965C, 0x00679660, 0x00679658, 0x00679664, 0x00679668,
];

/// *off_5B076C[i] in all seven dumps (a distinct non-null FILE* per index).
pub const R598_5B076C_HANDLES: [u32; 7] = [
    0x005C45BE, 0x005C45D8, 0x005C45F2, 0x005C460C, 0x005C4626, 0x005C45A4, 0x005C458A,
];

/// dword_5B0734[i]: record stride in bytes.
pub const R598_5B0734_RECORD_BYTES: [u32; 7] = [
    0x00000028, 0x000000A8, 0x0000000C, 0x000022B0, 0x000000AC, 0x0000006C, 0x00000150,
];

pub const R598_67BE70_KEYS: [u32; 60] = [
    0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
    0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
    0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
    0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
    0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
    0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
    0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
    0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
];

pub const R598_661958_LO: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x0065F1D0,
];

pub const R598_661958_HI: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

pub const R598_661950_LO: [u32; 7] = [
    0x0065B030, 0x0065B030, 0x0065B030, 0x0065B030, 0x0065B030, 0x00000000, 0x0065B030,
];

pub const R598_661950_HI: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

/// `*(u32*)0x65B030` in the six dumps whose 0x661950[0] is that pointer.
pub const R598_65B030_VALUE: u32 = 2;
/// `*(u32*)0x65F1D0` in pause595's 0x661958[0].
pub const R598_65F1D0_VALUE: u32 = 23;
/// The effective return value of sub_43DED0 for each dump (flag 0x7C4BEC=0).
pub const R598_43DED0_RESULT: [u32; 7] = [
    0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000000, 0x00000017,
];

/// The 128-byte input mask table byte_5C3AD0 per dump.
pub const R598_INPUT_KEYS: [[u8; 128]; 7] = [
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0,
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0,
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0,
    ],
    [
        1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0,
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0,
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0,
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0,
    ],
];
/// The 128-byte latch table byte_81AC40 per dump.
pub const R598_INPUT_LATCHED: [[u8; 128]; 7] = [
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0,
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0,
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0,
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0,
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0,
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0,
    ],
    [
        0, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0,
    ],
];

/// sub_4E4DC0: the two initialised pointers dword_8AF090 / dword_8AF1B0.
pub const R598_4E4DC0_GLOBALS: [u32; 2] = [0x008A_F090, 0x008A_F1B0];
/// The 6 other caller globals that are still zero in all seven dumps.
pub const R598_4E4DC0_UNINIT_GLOBALS: [u32; 6] = [
    0x00676158, 0x00824444, 0x008526B0, 0x008526B8, 0x00852758, 0x008535E0,
];

pub const R598_4E4DC0_BLOCK_PTRS_A: [u32; 7] = [
    0x091FB188, 0x0686B188, 0x0691B188, 0x0688B188, 0x0686B188, 0x0686B188, 0x067EB188,
];

pub const R598_4E4DC0_BLOCK_PTRS_B: [u32; 7] = [
    0x091FB148, 0x0686B148, 0x0691B148, 0x0688B148, 0x0686B148, 0x0686B148, 0x067EB148,
];

pub const R598_4E4DC0_CS_A: [u32; 7] = [
    0x00B40E00, 0x001F0E00, 0x001F0E00, 0x028F0E00, 0x001F0E00, 0x00A80E00, 0x001F0E00,
];

pub const R598_4E4DC0_CS_B: [u32; 7] = [
    0x00B40DE0, 0x001F0DE0, 0x001F0DE0, 0x028F0DE0, 0x001F0DE0, 0x00A80DE0, 0x001F0DE0,
];

/// The 28-byte templates built on the stack by sub_53A280 at 0x53A30B / 0x53A336.
pub const R598_4E4DC0_TEMPLATE_A: [u32; 7] =
    [0x0053_BEA0, 0x0053_BE20, 0x0053_BFA0, 0, 0x0000_0078, 0, 1];
pub const R598_4E4DC0_TEMPLATE_B: [u32; 7] =
    [0x0053_C630, 0x0053_BE20, 0x0053_C6A0, 0, 0x0000_0078, 0, 1];

/// The 23 live racer-info names read via sub_472720 (+0x110) / sub_4734F0 cache.
pub const R598_RACER_NAMES: [&str; 23] = [
    "BMW5", "BZ3R", "BCAM", "B911", "CCAM", "CCOR", "FM50", "FF50", "JXKR", "ELNI", "LDIA", "MCF1",
    "MCLK", "MSLK", "PFIR", "P911", "PBMW", "PCAM", "PCOR", "PDIA", "PELN", "PP91", "KNOC",
];
/// The +0x378 flag dword of those 23 racer-info blocks (all & 0xC == 0).
pub const R598_RACER_FLAGS_378: [u32; 23] = [
    0x00003802, 0x00003902, 0x0000C103, 0x0000C003, 0x00003902, 0x00003902, 0x000038A2, 0x00003AA2,
    0x00003902, 0x00004001, 0x00003802, 0x00007802, 0x00007822, 0x00003922, 0x00003902, 0x00002802,
    0x00004012, 0x00004013, 0x00004012, 0x00004013, 0x00004011, 0x00004012, 0x00004020,
];

/// byte_5C6248[0..257], the atan2 approximation table used by sub_54AF00.
pub const R598_ATAN_TABLE: [u8; 257] = [
    0, 1, 1, 2, 3, 3, 4, 4, 5, 6, 6, 7, 8, 8, 9, 10, 10, 11, 11, 12, 13, 13, 14, 15, 15, 16, 16,
    17, 18, 18, 19, 20, 20, 21, 22, 22, 23, 23, 24, 25, 25, 26, 27, 27, 28, 28, 29, 30, 30, 31, 31,
    32, 33, 33, 34, 34, 35, 36, 36, 37, 38, 38, 39, 39, 40, 41, 41, 42, 42, 43, 44, 44, 45, 45, 46,
    46, 47, 48, 48, 49, 49, 50, 51, 51, 52, 52, 53, 53, 54, 55, 55, 56, 56, 57, 57, 58, 58, 59, 60,
    60, 61, 61, 62, 62, 63, 63, 64, 65, 65, 66, 66, 67, 67, 68, 68, 69, 69, 70, 70, 71, 71, 72, 72,
    73, 74, 74, 75, 75, 76, 76, 77, 77, 78, 78, 79, 79, 80, 80, 81, 81, 82, 82, 83, 83, 84, 84, 84,
    85, 85, 86, 86, 87, 87, 88, 88, 89, 89, 90, 90, 91, 91, 91, 92, 92, 93, 93, 94, 94, 95, 95, 96,
    96, 96, 97, 97, 98, 98, 99, 99, 99, 100, 100, 101, 101, 102, 102, 102, 103, 103, 104, 104, 104,
    105, 105, 106, 106, 106, 107, 107, 108, 108, 108, 109, 109, 110, 110, 110, 111, 111, 112, 112,
    112, 113, 113, 113, 114, 114, 115, 115, 115, 116, 116, 116, 117, 117, 118, 118, 118, 119, 119,
    119, 120, 120, 120, 121, 121, 121, 122, 122, 122, 123, 123, 123, 124, 124, 124, 125, 125, 125,
    126, 126, 126, 127, 127, 127, 128, 128,
];

/// f32 bit patterns at 0x5CEF24: origin[3], right[3], up[3], forward[3].
pub const R598_5CEF24_WORDS: [u32; 12] = [
    0xC29F7FC3, 0x410A0FB5, 0x4280658D, 0xBF161377, 0x34C80000, 0xBF4F5E14, 0x3DD14000, 0x3F7DF200,
    0xBD977000, 0x3F4DB800, 0xBE013000, 0xBF14E200,
];

/// f32 bit patterns of the 8 racer positions from pairfinal_state.json (tick 559).
pub const R598_RACER_POSITION_WORDS: [u32; 24] = [
    0xC2A19404, 0x41049BF5, 0x4281E6C1, 0xC28E250D, 0x40CA6F5E, 0x424F348E, 0xC2659A62, 0x409AE14F,
    0x423F8271, 0xC2442CB7, 0x40571A0F, 0x420ED820, 0xC20BE6BD, 0x4011496F, 0x41FB3BBD, 0xC1DA7B90,
    0x3FCE13D7, 0x419AF0D3, 0xC1540F74, 0x3F7704F0, 0x416B5DF9, 0xC0A7D2C7, 0x3F19A3F4, 0x3FF44257,
];

/// sub_429350(0x5CEF24, racer_position, flag=0) for the 8 state.json racers.
pub const R598_429350_PAIRFINAL_RESULTS: [u16; 8] = [
    0x8000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
];

/// sub_549C20's 20-byte template before sub_42E290 overwrites fields.
pub const R598_549C20_DEFAULT: [u8; 20] = [
    0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 60, 127, 64, 127, 64, 127, 0, 0, 0x10, 0, 0, 0, 0, 0, 0,
];
pub const R598_42E290_VOLUME_127: [u8; 7] = [98, 98, 98, 98, 98, 95, 95];

pub const R598_42E290_VOLUME_75: [u8; 7] = [58, 58, 58, 58, 58, 56, 56];

// ===========================================================================
// Shared cross-checks
// ===========================================================================

/// `sub_42E290` volume byte: `((a3 * 127 * scale) >> 14) as u8`, with 32-bit
/// wrapping multiply (x86 `shl/sub/imul` then `sar 14`, low byte stored).
pub fn r598_volume_byte(a3: u32, scale: u32) -> u8 {
    let product = a3.wrapping_mul(127).wrapping_mul(scale) as i32;
    (product >> 14) as u8
}

// ===========================================================================
// sub_4E4DC0 @ 0x004E4DC0 -- lazy 48-byte block initialiser
// ===========================================================================
//
// Disassembly (164 bytes):
//   if (*a1 == 0) {
//       v = sub_545990(eax="", edx=48, ebx=0x10);   // ebx=0x10, ecx is NOT read
//       if (v == 0) return 0;
//       sub_548660(eax=a2, edx=v, ebx=0x1c);         // copy 28 template bytes
//       v[7] = 0; v[10] = 0; v[11] = 0;
//       v[8] = (*(u32*)(a2 + 0x18) != 0) ? sub_555490() : 0;
//       v[9] = 1;
//       *a1 = v;
//   }
//   return 1;
//
// The decompiler's `a3@ecx` does not exist: the body ignores `ecx` and the
// allocator selector is the immediate 0x10 in `ebx`.
//
// Snapshot proof: `dword_8AF090` and `dword_8AF1B0` have been initialised by the
// two consecutive `sub_4E4DC0` calls in `sub_53A280` (0x53A30B / 0x53A336).
// Their blocks are exactly template + `[0, CS, 1, 0, 0]`.  The six other caller
// globals (`0x676158,0x824444,0x8526B0,0x8526B8,0x852758,0x8535E0`) are still
// zero, i.e. their lazy-init has not run.

/// Pure model of `sub_4E4DC0`.
///
/// `template` is the 28-byte caller template as seven dwords (the `f0..f6`
/// fields copied by `sub_548660`).  `cs_alloc` is the value `sub_555490()`
/// would return; `alloc_ok=false` models `sub_545990` returning NULL.
/// Returns the EAX return value (1 on success / already-initialised, 0 on
/// allocation failure).
pub fn r598_4e4dc0(
    block: &mut Option<[u32; 12]>,
    template: &[u32; 7],
    cs_alloc: u32,
    alloc_ok: bool,
) -> bool {
    if block.is_some() {
        return true;
    }
    if !alloc_ok {
        return false;
    }
    let mut b = [0u32; 12];
    b[..7].copy_from_slice(template);
    b[7] = 0;
    b[8] = if template[6] != 0 { cs_alloc } else { 0 };
    b[9] = 1;
    b[10] = 0;
    b[11] = 0;
    *block = Some(b);
    true
}

// ===========================================================================
// sub_4536F0 @ 0x004536F0 -- cached-or-fread record reader
// ===========================================================================
//
// Disassembly (159 bytes):
//   if (sub_44FEE0(a1, a2, a3) != 0) return 1;            // EAX=a1 EDX=a2 EBX=a3
//   h = (*off_5B076C[a1] != 0) ? *off_5B076C[a1] : sub_450220(a1);
//   if (h == 0) return 0;
//   if (sub_453790(a1, a2) == 0) return 0;                // fseek(h, size[a1]*a2)
//   if (fread_(a3, dword_5B0734[a1], h, 1) != 1) return 0;
//   return 1;
//
// `sub_44FEE0(a1=1, a2, a3)` is the Car.CDB warm cache: it compares the 60
// `dword_67BE70[43*i]` keys with a2 and would copy 0xA8 bytes from key+1 on a
// hit.  All 60 keys are 0xFFFFFFFF in every dump and dword_7C4B80==dword_67BE74==1,
// so no non-negative record index ever hits the cache in these snapshots and the
// file path is taken.
//
// `sub_453790` computes `dword_5B0734[a1] * a2` as the fseek offset.  With the
// observed Car record size 0xA8, record 0 is at 0 and record 1 at 0xA8 (the
// 168-byte Car.CDB read from E:/NFS4 is exactly one record long).

/// `sub_44FEE0` cache lookup model: only file index 1 has the 60-entry table.
pub fn r598_44fee0_lookup(a1: u32, a2: u32, keys: &[u32; 60]) -> Option<u32> {
    if a1 == 1 {
        for (i, k) in keys.iter().enumerate() {
            if *k == a2 {
                return Some(i as u32);
            }
        }
    }
    None
}

/// `sub_453790` seek offset: `record_bytes * record`, unsigned.
pub fn r598_453790_offset(record: u32, record_bytes: u32) -> u64 {
    record as u64 * record_bytes as u64
}

/// Pure model of `sub_4536F0`.
///
/// `pre` is the `sub_44FEE0` result, `slot_handle`/`opened` the two ways to get
/// the FILE*, `seek_ok` the `sub_453790` result and `fread_ret` the value
/// returned by the one-element `fread_`.
pub fn r598_4536f0(pre: bool, slot_handle: u32, opened: u32, seek_ok: bool, fread_ret: u32) -> u32 {
    if pre {
        return 1;
    }
    let handle = if slot_handle != 0 {
        slot_handle
    } else {
        opened
    };
    if handle == 0 {
        return 0;
    }
    if !seek_ok {
        return 0;
    }
    if fread_ret != 1 {
        return 0;
    }
    1
}

// ===========================================================================
// sub_429350 @ 0x00429350 -- 16-bit BAM bearing from a world delta / basis
// ===========================================================================
//
// Disassembly (156 bytes):
//   d[0..3] = a2[0..3] - a1[0..3] (fsub, rounded to f32);
//   t0 = dot(d, a1+0x0C);  v0 = (int)fistp(t0 * 65536.0);     // a1+I = right
//   t1 = dot(d, a1+0x24);  v1 = (int)fistp(t1 * 65536.0);     // a1+9 = forward
//   if (dword_7C4CF4 != 0) v0 = -v0;
//   ang = sub_54AF00(v0 >> 8, v1 >> 8);
//   return (u16)((ang << 6) & 0xffff);
//
// `sub_5470C0` is just the FPU dot product (a1[2]*a2[2]+a1[1]*a2[1]+a1[0]*a2[0],
// computed as (t0+t1)+t2).  The decompiler's `a3@ecx` is not read either.
//
// `sub_54AF00` is a table-driven atan2 approximation (table byte_5C6248[0..257])
// returning a 512-unit binary angle; the 16-bit return is `ang << 6`, so
// 0x4000 = 90 degrees.  The jump-table octants are decoded from the x86 table
// at 0x54AF49 (the decompiler only spelled out two of the eight cases).

/// Pure model of the table-driven `sub_54AF00(a1=eax, a2=edx)`.
///
/// Both arguments are signed 32-bit; the octant adjustment uses the eight-entry
/// jump table at 0x54AF49.  `table` is `byte_5C6248[0..257]` from the dump.
pub fn r598_54af00(a1: i32, a2: i32, table: &[u8; 257]) -> i32 {
    let mut flags: u32 = 0;
    let mut ecx = a2 as i64;
    let mut edx = a1 as i64;
    if ecx < 0 {
        flags |= 8;
        ecx = -ecx;
    }
    if edx < 0 {
        flags |= 16;
        edx = -edx;
    }
    let mut result: i32;
    if edx == ecx {
        result = 0x80;
    } else {
        if edx > ecx {
            core::mem::swap(&mut ecx, &mut edx);
            flags |= 4;
        }
        let quotient = (edx as u64) / (ecx as u64);
        let index = ((quotient >> 24) + ((quotient >> 23) & 1)) as usize;
        result = table[index] as i32;
    }
    match flags >> 2 {
        0 => result,
        1 => -result + 0x100,
        2 => -result + 0x200,
        3 => result + 0x100,
        4 => -result,
        5 => result - 0x100,
        6 => result - 0x200,
        7 => -result - 0x100,
        _ => unreachable!(),
    }
}

/// Pure model of `sub_429350`.
///
/// `a1` is the 12-f32 matrix `[origin(3), right(3), up(3), forward(3)]` at
/// 0x5CEF24, `a2` the 3-f32 point.  The x87 accumulation is f64-exact for the
/// products of f32 inputs; the integer conversion is `fistp` round-to-nearest-
/// even, then the arithmetic `sar 8`.
pub fn r598_429350(a1: &[f32; 12], a2: &[f32; 3], flag_7c4cf4: u32, table: &[u8; 257]) -> u16 {
    let mut d = [0f32; 3];
    for k in 0..3 {
        d[k] = (a2[k] as f64 - a1[k] as f64) as f32;
    }
    let dot = |v: &[f32; 3]| -> f64 {
        let t0 = d[0] as f64 * v[0] as f64;
        let t1 = d[1] as f64 * v[1] as f64;
        let t2 = d[2] as f64 * v[2] as f64;
        (t0 + t1) + t2
    };
    let mut v0 = (dot(&[a1[3], a1[4], a1[5]]) * 65536.0).round_ties_even() as i32;
    let v1 = (dot(&[a1[9], a1[10], a1[11]]) * 65536.0).round_ties_even() as i32;
    if flag_7c4cf4 != 0 {
        v0 = v0.wrapping_neg();
    }
    let angle = r598_54af00(v0 >> 8, v1 >> 8, table);
    ((angle as u32).wrapping_shl(6) & 0xFFFF) as u16
}

// ===========================================================================
// sub_472690 @ 0x00472690 -- car directory path builder
// ===========================================================================
//
// Disassembly (138 bytes):
//   *a2 = 0;
//   v9 = sub_4734F0(a1);        if (v9 == 0) return -1;
//   if (sub_472D40(a1) != 0 || (*(u8*)(v9 + 0x378) & 8) != 0)
//       sprintf_(a2, "%sCars\\%s", sub_4FC9D0(1), sub_472720(a1));
//   else
//       sprintf_(a2, "%s%s",       sub_4FC9D0(4), sub_472720(a1));
//   return 0;
//
// `sub_472D40(a1)` == `*(u32*)(sub_4734F0(a1)+0x378) & 4`, so the branch is
// exactly `(flags_378 & 0x0c) != 0`.  `sub_4FC9D0(1)` is "SaveData\\" and
// `sub_4FC9D0(4)` is "Data\\Cars\\" (string pointers in off_5BD2DC, read from
// the dump).  `sub_472720(a1)` returns `v9 + 0x110` (the car name).
//
// In all seven dumps the racer cache dword_68A094[0..50] holds 23 non-zero
// entries; each has a name ("BMW5", ...) at +0x110 and a flags dword at +0x378
// with `(flags & 0x0c) == 0`, so all 23 observed racers take the data path.

/// Pure model of `sub_472690`.  `None` mirrors `sub_4734F0(a1)==0`.
pub fn r598_472690(racer_name: Option<&str>, flags_378: u32) -> Result<String, i32> {
    let name = match racer_name {
        Some(n) => n,
        None => return Err(-1),
    };
    if (flags_378 & 0x0C) != 0 {
        Ok(format!("SaveData\\Cars\\{name}"))
    } else {
        Ok(format!("Data\\Cars\\{name}"))
    }
}

// ===========================================================================
// sub_4DF6E0 @ 0x004DF6E0 -- input edge latch (keys & latched)
// ===========================================================================
//
// Disassembly (121 bytes):
//   if (a1 >= 128) return false;                       // signed `jge`
//   byte_81AC40[a1] &= byte_5C3AD0[a1];
//   if (a2 == 0) return byte_5C3AD0[a1] != 0;
//   if (byte_5C3AD0[a1] == 0 || byte_81AC40[a1] != 0) return false;
//   byte_81AC40[a1] = 0xFF;
//   return true;
//
// a2==0 is the "refresh/consume" query: it masks the latch with the current
// key mask and reports whether the key mask is non-zero.  a2!=0 is the first
// press detector: it only reports true if the key is present and the freshly
// masked latch is still zero, then arms it to 0xFF.

/// Pure model of `sub_4DF6E0` (the `a1 >= 128` guard matches the signed compare;
/// negative indices are also rejected here even though the original would read
/// out of bounds).
pub fn r598_4df6e0(a1: i32, a2: u32, keys: &mut [u8; 128], latched: &mut [u8; 128]) -> bool {
    if !(0..128).contains(&a1) {
        return false;
    }
    let i = a1 as usize;
    latched[i] &= keys[i];
    if a2 == 0 {
        return keys[i] != 0;
    }
    if keys[i] == 0 || latched[i] != 0 {
        return false;
    }
    latched[i] = 0xFF;
    true
}

// ===========================================================================
// sub_42E290 @ 0x0042E290 -- build the 20-byte sound-request and enqueue
// ===========================================================================
//
// Disassembly (120 bytes):
//   if (dword_5AEBF4 == 0) return -1;
//   sub_549C20(&local);                     // 20-byte default template
//   local[0..4] = a2 (edx); local[4] = a1 (al);
//   local[8] = (ecx * 127 * dword_7C3D08) >> 14;       // low byte, ECX input
//   local[9] = a4 (stack [ebp+8]);
//   local[11] = 1;
//   local[0x10..0x12] = (u16)ebx;           // EBX input (0 at most call sites)
//   eax = &local; call sub_54B2D0;          // enqueue; returns its eax
//   ++dword_5CF090;
//   return eax;
//
// The decompiler made `sub_54B2D0(a2, a1, v5)` look like three arguments; the
// call actually passes `&local` in EAX.  Its "HIBYTE(v5)=a4" is a separate
// byte field at +9; `ebx` is the +0x10 word (not part of v5).  The decompiler's
// `a3@ecx` is the volume scale input; EBX is a fourth, unnamed register input.

/// `sub_549C20` default 20-byte request template.
pub fn r598_549c20_init() -> [u8; 20] {
    R598_549C20_DEFAULT
}

/// Build the 20-byte request exactly as `sub_42E290` does after `sub_549C20`.
/// `ecx` drives the volume byte at +8; `ebx` is stored as the +0x10 word.
pub fn r598_42e290_build(a1: u8, a2: i32, ecx: u32, ebx: u32, a4: u8, scale: u32) -> [u8; 20] {
    let mut s = R598_549C20_DEFAULT;
    s[0..4].copy_from_slice(&a2.to_le_bytes());
    s[4] = a1;
    s[8] = r598_volume_byte(ecx, scale);
    s[9] = a4;
    s[11] = 1;
    s[16..18].copy_from_slice(&(ebx as u16).to_le_bytes());
    s
}

/// Pure model of the gated entry: `None` is the `-1` return at `gate == 0`.
/// On success the `dword_5CF090` counter is bumped and the built request is
/// returned (the real EAX is `sub_54B2D0`'s return value, see `r598_54b2d0`).
pub fn r598_42e290(
    gate: u32,
    a1: u8,
    a2: i32,
    ecx: u32,
    ebx: u32,
    a4: u8,
    scale: u32,
    counter: &mut u32,
) -> Option<[u8; 20]> {
    if gate == 0 {
        return None;
    }
    let request = r598_42e290_build(a1, a2, ecx, ebx, a4, scale);
    *counter = counter.wrapping_add(1);
    Some(request)
}

/// `sub_54B2D0`/`sub_54B2EC` gate: `byte_9EF370 != 0` is required, otherwise
/// `sub_54B2D0` returns -10 immediately.
pub fn r598_54b2d0_gate(byte_9ef370: u8) -> Option<i32> {
    if byte_9ef370 != 0 {
        Some(0)
    } else {
        Some(-10)
    }
}

// ===========================================================================
// sub_43DED0 @ 0x0043DED0 -- lane-indexed pointer-table getter
// ===========================================================================
//
// Disassembly (118 bytes):
//   lane = (dword_7C4BEC == 1) ? (a1 & 1) : 0;
//   if (dword_661958[lane] != 0) return *(u32*)dword_661958[lane];
//   if (dword_661950[lane] != 0) return *(u32*)dword_661950[lane];
//   return 0;
//
// All seven dumps have dword_7C4BEC == 0, so lane 0 is used.  `0x661958[0]` is
// NULL in six dumps (pause595: 0x65F1D0 -> 23); `0x661950[0]` is 0x65B030 -> 2
// in six dumps (dialog594: NULL).  Effective results: five dumps 2, dialog 0,
// pause 23.

/// Pure model of `sub_43DED0`; `primary`/`secondary` hold the already
/// dereferenced values of `dword_661958[lane]` / `dword_661950[lane]`
/// (`None` for a NULL pointer).
pub fn r598_43ded0(
    flag_7c4bec: u32,
    a1: u32,
    primary: &[Option<u32>; 2],
    secondary: &[Option<u32>; 2],
) -> u32 {
    let lane = if flag_7c4bec == 1 {
        (a1 & 1) as usize
    } else {
        0
    };
    if let Some(v) = primary[lane] {
        return v;
    }
    if let Some(v) = secondary[lane] {
        return v;
    }
    0
}

// ===========================================================================
// sub_450220 @ 0x00450220 -- lazy file-open (DB name -> FILE*)
// ===========================================================================
//
// Disassembly (117 bytes):
//   if (*off_5B076C[a1] != 0) return *off_5B076C[a1];
//   sub_450120(a1, &unk_67BC70);                 // build "%sDB\%s.%s" etc.
//   mode = sub_4501E0(&unk_67BC70) ? "r+b" : "w+b";   // probe via "rb"
//   h = fopen_(&unk_67BC70, mode);               // 0x546118
//   *off_5B076C[a1] = h;
//   return h;
//
// `sub_450120(index)`: for index 5/6 `"%s%s.%s"` with sub_4FC9D0(9)
// ("Data\\Text\\"); otherwise `"%sDB\\%s.%s"` with sub_4FC9D0(1) ("SaveData\\").
// Names (off_5B07BC): Players, Car, Unlocked, Tiers, Trophy, TierDef, CircDef.
// `sub_4501E0` probes with "rb" and closes on success (returns 1 if it exists).
// In all seven dumps every `*off_5B076C[i]` is already non-null, so the live
// path is the early return; `0x67BC70` still holds the last built path
// "SaveData\\DB\\Trophy.CDB", proving `sub_450120(4)`.

/// `off_5B07BC[i]` file names.
pub const R598_FILE_NAMES: [&str; 7] = [
    "Players", "Car", "Unlocked", "Tiers", "Trophy", "TierDef", "CircDef",
];
/// `sub_4FC9D0(1)`.
pub const R598_SAVE_ROOT: &str = "SaveData\\";
/// `sub_4FC9D0(4)`.
pub const R598_CARS_ROOT: &str = "Data\\Cars\\";
/// `sub_4FC9D0(9)`.
pub const R598_TEXT_ROOT: &str = "Data\\Text\\";
/// `unk_5B06B4`.
pub const R598_CDB_EXT: &str = "CDB";
/// The format strings at 0x5934A3 / 0x59349B.
pub const R598_FMT_SAVE_DB: &str = "%sDB\\%s.%s";
pub const R598_FMT_TEXT: &str = "%s%s.%s";
/// The two path formats in `sub_472690` (0x5944C9 / 0x5944D3), and the cars roots.
pub const R598_FMT_SAVE_CARS: &str = "%sCars\\%s";
pub const R598_FMT_DATA: &str = "%s%s";
/// The open-mode strings at 0x5934B9 / 0x5934BD, and the probe string 0x5934B6.
pub const R598_MODE_RWB: &str = "r+b";
pub const R598_MODE_WWB: &str = "w+b";
pub const R598_MODE_PROBE_RB: &str = "rb";
/// `unk_67BC70` at the snapshot (all seven dumps).
pub const R598_67BC70_PATH: &str = "SaveData\\DB\\Trophy.CDB";

/// Pure model of `sub_450120`: build the path for index 0..6.
pub fn r598_450120(index: usize) -> Option<String> {
    if index >= 7 {
        return None;
    }
    if index == 5 || index == 6 {
        Some(format!(
            "{}{}.{}",
            R598_TEXT_ROOT, R598_FILE_NAMES[index], R598_CDB_EXT
        ))
    } else {
        Some(format!(
            "{}DB\\{}.{}",
            R598_SAVE_ROOT, R598_FILE_NAMES[index], R598_CDB_EXT
        ))
    }
}

/// `sub_4501E0` maps "file exists" to the fopen mode in `sub_450220`.
pub fn r598_450220_mode(probe_exists: bool) -> &'static str {
    if probe_exists {
        R598_MODE_RWB
    } else {
        R598_MODE_WWB
    }
}

/// Pure model of `sub_450220`.  Returns `(handle, path, mode)`; `path`/`mode`
/// are `None` on the already-open early return.  `opened_handle` is what
/// `fopen_` would return for the new path.
pub fn r598_450220(
    slot_handle: u32,
    index: usize,
    probe_exists: bool,
    opened_handle: u32,
) -> (u32, Option<String>, Option<&'static str>) {
    if slot_handle != 0 {
        return (slot_handle, None, None);
    }
    (
        opened_handle,
        r598_450120(index),
        Some(r598_450220_mode(probe_exists)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r598_4e4dc0_rebuilds_both_dump_blocks_from_28byte_templates() {
        assert_eq!(R598_4E4DC0_TEMPLATE_A[6], 1);
        assert_eq!(R598_4E4DC0_TEMPLATE_B[6], 1);
        for d in 0..7 {
            for (tpl, cs) in [
                (&R598_4E4DC0_TEMPLATE_A, R598_4E4DC0_CS_A[d]),
                (&R598_4E4DC0_TEMPLATE_B, R598_4E4DC0_CS_B[d]),
            ] {
                let mut block = None;
                assert!(r598_4e4dc0(&mut block, tpl, cs, true));
                let mut want = [0u32; 12];
                want[..7].copy_from_slice(tpl);
                want[8] = cs;
                want[9] = 1;
                assert_eq!(block, Some(want));
                assert_ne!(block.unwrap()[8], 0);
                // already initialised: return 1 and do not touch the block
                let mut again = Some(block.unwrap());
                let other = [9u32; 7];
                assert!(r598_4e4dc0(&mut again, &other, 0xDEAD, true));
                assert_eq!(again, block);
            }
            assert_eq!(R598_4E4DC0_UNINIT_GLOBALS.len(), 6);
        }
        // allocator failure: return 0, block stays None
        let mut none: Option<[u32; 12]> = None;
        assert!(!r598_4e4dc0(&mut none, &R598_4E4DC0_TEMPLATE_A, 1, false));
        assert!(none.is_none());
        // template flag +0x18 == 0: no critical section allocation
        let mut bare = R598_4E4DC0_TEMPLATE_A;
        bare[6] = 0;
        let mut b2 = None;
        assert!(r598_4e4dc0(&mut b2, &bare, 0x1234, true));
        assert_eq!(b2.unwrap()[8], 0);
        assert_eq!(&b2.unwrap()[..7], &bare);
    }

    #[test]
    fn r598_4536f0_dump_slots_and_car_record_stride() {
        assert_eq!(R598_5B076C_SLOTS[0], 0x0067_9650);
        assert_eq!(R598_5B076C_SLOTS[2], 0x0067_965C);
        assert!(R598_5B076C_SLOTS.iter().all(|&s| s != 0));
        assert!(R598_5B076C_HANDLES.iter().all(|&h| h != 0));
        assert_eq!(
            R598_5B0734_RECORD_BYTES,
            [0x28, 0xA8, 0x0C, 0x22B0, 0xAC, 0x6C, 0x150]
        );
        // cache: loaded flag agrees, all 60 keys are the empty sentinel
        assert_eq!(R598_5B0734_RECORD_BYTES[1] as usize, 43 * 4 - 4);
        assert!(R598_67BE70_KEYS.iter().all(|&k| k == u32::MAX));
        assert_eq!(r598_44fee0_lookup(1, 0, &R598_67BE70_KEYS), None);
        assert_eq!(
            r598_44fee0_lookup(1, 0xFFFF_FFFF, &R598_67BE70_KEYS),
            Some(0)
        );
        assert_eq!(r598_44fee0_lookup(0, 0xFFFF_FFFF, &R598_67BE70_KEYS), None);
        // record 0 of every table is at offset 0; Car record 1 is at 0xA8
        for i in 0..7 {
            assert_eq!(r598_453790_offset(0, R598_5B0734_RECORD_BYTES[i]), 0);
        }
        assert_eq!(r598_453790_offset(1, R598_5B0734_RECORD_BYTES[1]), 0xA8);
        // All seven live handles take the file path: pre=false, slot handle
        // non-null => a successful one-element read gives 1.
        for d in 0..7 {
            assert_eq!(r598_4536f0(false, R598_5B076C_HANDLES[d], 0, true, 1), 1);
        }
        // pre (cache hit) short-circuits to 1 even with no handle
        assert_eq!(r598_4536f0(true, 0, 0, false, 0), 1);
        // failure paths
        assert_eq!(r598_4536f0(false, 0, 0, true, 1), 0);
        assert_eq!(r598_4536f0(false, 0, 0x1234, true, 1), 1);
        assert_eq!(r598_4536f0(false, 0x1234, 0, false, 1), 0);
        assert_eq!(r598_4536f0(false, 0x1234, 0, true, 0), 0);
    }

    fn cam_pairfinal() -> [f32; 12] {
        let mut c = [0f32; 12];
        for (i, w) in R598_5CEF24_WORDS.iter().enumerate() {
            c[i] = f32::from_bits(*w);
        }
        c
    }

    #[test]
    fn r598_429350_dump_camera_basis_and_racer_positions() {
        let cam = cam_pairfinal();
        // 0x5CEF24 words 3..6 / 9..12 are the state.json right / forward basis.
        assert_eq!(R598_5CEF24_WORDS[3], 0xBF16_1377);
        assert_eq!(R598_5CEF24_WORDS[4], 0x34C8_0000);
        assert_eq!(R598_5CEF24_WORDS[5], 0xBF4F_5E14);
        assert_eq!(R598_5CEF24_WORDS[9], 0x3F4D_B800);
        assert_eq!(R598_5CEF24_WORDS[10], 0xBE01_3000);
        assert_eq!(R598_5CEF24_WORDS[11], 0xBF14_E200);
        assert_eq!(R598_5922E1_BITS[0], 0x4780_0000);
        assert_eq!(f32::from_bits(R598_5922E1_BITS[0]), 65536.0);
        assert!(R598_7C4CF4.iter().all(|&f| f == 0));
        for d in 0..8 {
            let p = [
                f32::from_bits(R598_RACER_POSITION_WORDS[3 * d]),
                f32::from_bits(R598_RACER_POSITION_WORDS[3 * d + 1]),
                f32::from_bits(R598_RACER_POSITION_WORDS[3 * d + 2]),
            ];
            assert_eq!(
                r598_429350(&cam, &p, R598_7C4CF4[0], &R598_ATAN_TABLE),
                R598_429350_PAIRFINAL_RESULTS[d]
            );
        }
        // Zero delta lands on the diagonal: 128 << 6 = 0x2000.
        assert_eq!(
            r598_429350(&cam, &[cam[0], cam[1], cam[2]], 0, &R598_ATAN_TABLE),
            0x2000
        );
        // Table octaxes (512-unit binary angle).
        let t = &R598_ATAN_TABLE;
        assert_eq!(r598_54af00(1, 0, t), 256);
        assert_eq!(r598_54af00(0, 1, t), 0);
        assert_eq!(r598_54af00(-1, 0, t), -256);
        assert_eq!(r598_54af00(0, -1, t), 512);
        assert_eq!(r598_54af00(1, 1, t), 128);
        assert_eq!(r598_54af00(0, 0, t), 128);
        assert_eq!(((r598_54af00(1, 0, t) as u32) << 6) & 0xFFFF, 0x4000);
        assert_eq!(((r598_54af00(0, -1, t) as u32) << 6) & 0xFFFF, 0x8000);
        assert_eq!(((r598_54af00(-1, 0, t) as u32) << 6) & 0xFFFF, 0xC000);
    }

    #[test]
    fn r598_472690_dump_racers_all_take_the_data_cars_path() {
        for i in 0..23 {
            assert_eq!(R598_RACER_FLAGS_378[i] & 0x0C, 0, "racer {} flags", i);
            let got = r598_472690(Some(R598_RACER_NAMES[i]), R598_RACER_FLAGS_378[i]).unwrap();
            assert_eq!(got, format!("Data\\Cars\\{}", R598_RACER_NAMES[i]));
        }
        assert_eq!(R598_RACER_NAMES[0], "BMW5");
        assert_eq!(R598_RACER_FLAGS_378[0], 0x3802);
        assert_eq!(R598_RACER_NAMES[22], "KNOC");
        assert_eq!(R598_RACER_FLAGS_378[22], 0x4020);
        assert_eq!(r598_472690(None, 0), Err(-1));
        // The branch predicate is flags & 0xC (sub_472D40 returns &4, the other
        // test is &8): bit2 or bit3 selects the SaveData\Cars\ form.
        assert_eq!(r598_472690(Some("X"), 4).unwrap(), "SaveData\\Cars\\X");
        assert_eq!(r598_472690(Some("X"), 8).unwrap(), "SaveData\\Cars\\X");
        assert_eq!(r598_472690(Some("X"), 0x10).unwrap(), "Data\\Cars\\X");
    }

    #[test]
    fn r598_4df6e0_dump_input_masks_and_latches() {
        for d in 0..7 {
            for i in 0..128usize {
                let mut keys = R598_INPUT_KEYS[d];
                let mut latch = R598_INPUT_LATCHED[d];
                let expect_a2_zero = keys[i] != 0;
                assert_eq!(
                    r598_4df6e0(i as i32, 0, &mut keys, &mut latch),
                    expect_a2_zero,
                    "d={d} i={i} a2=0"
                );
                assert_eq!(latch[i], R598_INPUT_LATCHED[d][i] & R598_INPUT_KEYS[d][i]);
                let mut keys = R598_INPUT_KEYS[d];
                let mut latch = R598_INPUT_LATCHED[d];
                let masked = R598_INPUT_LATCHED[d][i] & R598_INPUT_KEYS[d][i];
                let expect_a2_nonzero = keys[i] != 0 && masked == 0;
                assert_eq!(
                    r598_4df6e0(i as i32, 1, &mut keys, &mut latch),
                    expect_a2_nonzero,
                    "d={d} i={i} a2=1"
                );
                assert_eq!(latch[i], if expect_a2_nonzero { 0xFF } else { masked });
            }
        }
        // explicit live witnesses
        assert_eq!(R598_INPUT_KEYS[3][0], 1); // inputlive
        let mut k = R598_INPUT_KEYS[3];
        let mut l = R598_INPUT_LATCHED[3];
        assert!(r598_4df6e0(0, 0, &mut k, &mut l));
        assert_eq!(l[0], 0);
        assert!(r598_4df6e0(0, 1, &mut k, &mut l));
        assert_eq!(l[0], 0xFF);
        assert!(!r598_4df6e0(0, 1, &mut k, &mut l));
        assert_eq!(R598_INPUT_KEYS[4][17], 1); // inputlive2
        assert_eq!(R598_INPUT_LATCHED[6][1], 0xFF); // pause595, keys[1]==0
        let mut k = R598_INPUT_KEYS[6];
        let mut l = R598_INPUT_LATCHED[6];
        assert!(!r598_4df6e0(1, 0, &mut k, &mut l));
        assert_eq!(l[1], 0);
        // out-of-range index returns false without touching the arrays
        let mut k = [0u8; 128];
        let mut l = [0u8; 128];
        assert!(!r598_4df6e0(128, 0, &mut k, &mut l));
        assert!(!r598_4df6e0(-1, 0, &mut k, &mut l));
    }

    #[test]
    fn r598_42e290_dump_volume_scale_100_and_97() {
        assert!(R598_5AEBF4.iter().all(|&g| g == 1));
        assert!(R598_9EF370.iter().all(|&g| g == 1));
        assert_eq!(R598_7C3D08, [100, 100, 100, 100, 100, 97, 97]);
        for d in 0..7 {
            assert_eq!(
                r598_volume_byte(127, R598_7C3D08[d]),
                R598_42E290_VOLUME_127[d]
            );
            assert_eq!(
                r598_volume_byte(75, R598_7C3D08[d]),
                R598_42E290_VOLUME_75[d]
            );
        }
        assert_eq!(R598_42E290_VOLUME_127, [98, 98, 98, 98, 98, 95, 95]);
        assert_eq!(R598_42E290_VOLUME_75, [58, 58, 58, 58, 58, 56, 56]);
        // Call site 0x51BC8D: EAX=[0x5CF0E0], EDX=3, ECX=0x7F, EBX=0, push 0x40.
        let a1_pairfinal = (R598_5CF0E0[0] & 0xFF) as u8;
        assert_eq!(a1_pairfinal, 3);
        let mut counter = R598_5CF090[0];
        let s = r598_42e290(
            R598_5AEBF4[0],
            a1_pairfinal,
            3,
            0x7F,
            0,
            0x40,
            R598_7C3D08[0],
            &mut counter,
        )
        .unwrap();
        assert_eq!(counter, R598_5CF090[0] + 1);
        assert_eq!(
            s,
            [3, 0, 0, 0, 3, 60, 127, 64, 98, 64, 127, 1, 0, 16, 0, 0, 0, 0, 0, 0]
        );
        // dialog594 has dword_7C3D08=97 and [0x5CF0E0]=0xFFFFFFFF -> a1 byte 0xFF,
        // volume 95; the gate is still open.
        let s97 = r598_42e290(
            R598_5AEBF4[5],
            (R598_5CF0E0[5] & 0xFF) as u8,
            3,
            0x7F,
            0,
            0x40,
            R598_7C3D08[5],
            &mut counter,
        )
        .unwrap();
        assert_eq!(s97[4], 0xFF);
        assert_eq!(s97[8], 95);
        assert_eq!(&s97[..4], &[3, 0, 0, 0]);
        // Call site 0x5252EB: ECX=0x4B (75), EAX=[0x5CF0D4]=0xFFFFFFFF;
        // EBX there is a struct field, so only the ECX-driven volume is asserted.
        let s75 = r598_42e290_build(0xFF, 0x51, 0x4B, 0x1234, 0x40, 100);
        assert_eq!(s75[8], 58);
        assert_eq!(&s75[..4], &[0x51, 0, 0, 0]);
        assert_eq!(u16::from_le_bytes([s75[16], s75[17]]), 0x1234);
        assert_eq!(u16::from_le_bytes([s[16], s[17]]), 0);
        // closed gate: None, counter unchanged, no enqueue
        let mut c2 = 7u32;
        assert!(r598_42e290(0, 3, 3, 0x7F, 0, 0x40, 100, &mut c2).is_none());
        assert_eq!(c2, 7);
        assert_eq!(r598_54b2d0_gate(1), Some(0));
        assert_eq!(r598_54b2d0_gate(0), Some(-10));
        assert_eq!(r598_549c20_init(), R598_549C20_DEFAULT);
    }

    #[test]
    fn r598_43ded0_dump_pointer_tables_return_2_0_23() {
        for d in 0..7 {
            assert_eq!(R598_7C4BEC[d], 0);
            let p = match R598_661958_LO[d] {
                0 => None,
                0x0065_F1D0 => Some(R598_65F1D0_VALUE),
                other => panic!("unexpected primary ptr {other:#x}"),
            };
            let s = match R598_661950_LO[d] {
                0 => None,
                0x0065_B030 => Some(R598_65B030_VALUE),
                other => panic!("unexpected secondary ptr {other:#x}"),
            };
            assert_eq!(R598_661958_HI[d], 0);
            assert_eq!(R598_661950_HI[d], 0);
            assert_eq!(
                r598_43ded0(R598_7C4BEC[d], 0, &[p, None], &[s, None]),
                R598_43DED0_RESULT[d]
            );
        }
        assert_eq!(R598_43DED0_RESULT, [2, 2, 2, 2, 2, 0, 23]);
        assert_eq!(R598_65B030_VALUE, 2);
        assert_eq!(R598_65F1D0_VALUE, 23);
        // lane selection only when dword_7C4BEC==1
        assert_eq!(
            r598_43ded0(1, 1, &[Some(7), Some(9)], &[Some(8), Some(11)]),
            9
        );
        assert_eq!(
            r598_43ded0(1, 2, &[Some(7), Some(9)], &[Some(8), Some(11)]),
            7
        );
        assert_eq!(r598_43ded0(0, 1, &[None, Some(9)], &[Some(8), None]), 8);
        // an existing primary returning 0 must not fall through
        assert_eq!(r598_43ded0(0, 0, &[Some(0), None], &[Some(8), None]), 0);
    }

    #[test]
    fn r598_450220_dump_handles_and_trophy_cdb_path() {
        for d in 0..7 {
            for i in 0..7 {
                let (h, path, mode) = r598_450220(R598_5B076C_HANDLES[i], i, true, 0xDEAD_BEEF);
                assert_eq!(h, R598_5B076C_HANDLES[i], "dump {d} index {i}");
                assert!(path.is_none());
                assert!(mode.is_none());
            }
        }
        assert_eq!(r598_450120(4).as_deref(), Some(R598_67BC70_PATH));
        assert_eq!(r598_450120(4).as_deref(), Some("SaveData\\DB\\Trophy.CDB"));
        assert_eq!(r598_450120(0).as_deref(), Some("SaveData\\DB\\Players.CDB"));
        assert_eq!(r598_450120(1).as_deref(), Some("SaveData\\DB\\Car.CDB"));
        assert_eq!(
            r598_450120(2).as_deref(),
            Some("SaveData\\DB\\Unlocked.CDB")
        );
        assert_eq!(r598_450120(3).as_deref(), Some("SaveData\\DB\\Tiers.CDB"));
        assert_eq!(r598_450120(5).as_deref(), Some("Data\\Text\\TierDef.CDB"));
        assert_eq!(r598_450120(6).as_deref(), Some("Data\\Text\\CircDef.CDB"));
        assert_eq!(r598_450120(7), None);
        assert_eq!(
            r598_450120(4).unwrap().as_bytes(),
            &R598_67BC70_PATH.as_bytes()[..]
        );
        assert_eq!(R598_FMT_SAVE_DB, "%sDB\\%s.%s");
        assert_eq!(R598_FMT_TEXT, "%s%s.%s");
        assert_eq!(R598_FMT_SAVE_CARS, "%sCars\\%s");
        assert_eq!(R598_FMT_DATA, "%s%s");
        assert_eq!(R598_MODE_PROBE_RB, "rb");
        assert_eq!(R598_MODE_RWB, "r+b");
        assert_eq!(R598_MODE_WWB, "w+b");
        // hypothetical zero slot: build the path, probe true -> "r+b"
        let (h, path, mode) = r598_450220(0, 4, true, 0x1234);
        assert_eq!(h, 0x1234);
        assert_eq!(path.as_deref(), Some(R598_67BC70_PATH));
        assert_eq!(mode, Some("r+b"));
        assert_eq!(r598_450220_mode(true), "r+b");
        assert_eq!(r598_450220_mode(false), "w+b");
        let (_, path, mode) = r598_450220(0, 0, false, 0x5678);
        assert_eq!(path.as_deref(), Some("SaveData\\DB\\Players.CDB"));
        assert_eq!(mode, Some("w+b"));
    }
}
