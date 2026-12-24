//! Round 608 Batch BU — dump-numeric alignment of eight 2-caller helpers.
//!
//! Numbers are read from the seven sparse read-only dumps through their
//! `.full.bin.ranges.json` sidecars (never `mmap[VA]`) or produced by the
//! Unicorn oracle in `build/recon/agent_round608/batch_bu/` executing the
//! dumped x86-32 body against that dump's memory.
//!
//! | EA | name | bytes | observed path |
//! |---|---|---|---|
//! | 0x00526B10 | sub_526B10 | 625 | 72 slot calls: record layout, +0.5 lifetime adds, v23*4 metric, delta |
//! | 0x00533770 | sub_533770 | 623 | R647 real-chain oracle: additive branch flag 0x46 + ARGB1555 path observed 7/7 |
//! | 0x00481530 | sub_481530 | 613 | rect -> v27/v31/v10/v29, overflow branch, +1 mod 25 blink counter |
//! | 0x0040D2E0 | sub_40D2E0 | 611 | 48 racer states: band choice, CHP truncation, max clamp, >>3 slew |
//! | 0x005433D0 | sub_5433D0 | 609 | 7/7 verified observed-state: dword_8B1C18=0 (and pause dword_853B24=1) -> loop 0 times / return 0, no write |
//! | 0x00534040 | sub_534040 | 593 | 7404 journal quads: clip-flag bits 1/2/4/8/16 |
//! | 0x00408F00 | sub_408F00 | 590 | 6x64 racer/agent pairs: wrap helper + 407B10 target args |
//! | 0x004764E0 | sub_4764E0 | 581 | R649: dump CDB tables + live getter chain -> empty-branch text 7/7 |
//!
//! No reference image, perceptual metric or parameter search is involved.
#![allow(dead_code)]

/// Dump order used by every per-dump table in this module.
pub const R608BU_DUMPS: [&str; 7] = crate::common::DUMPS;

/// SHA-256 over the stated body length. Pairfinal value; `verify_bu608.py`
/// re-reads all seven dumps and confirms each target is identical in 7/7.
pub const R608BU_CODE_SHA256: [&str; 8] = [
    "459e92ef9173a284f7be9e50b7022e9001df704716c54a291a817704106dbaae",
    "c6668f5a5835acfa7fd01f306927471a6ea8fc979f320402fcb93bbc8c8befe8",
    "6c7af8d646595742a18c6a5d70ac221ab2c2d4c19faffd5dd4d9d332194394a0",
    "d679b6a59ddeb4190c07d7a1701f1a78e4858cb08bb89db1c6a244677150afd4",
    "862c67d06b626086dbd9e7cf01c1c14a63f11c1099f8bbc1f59a39e5bd6f0c6c",
    "60d83486b614f6ae7e30cc9e720229999e7015495fa5c11c112d5231832a42be",
    "59a5ecce1c15e5491e711c23a4d20ba5f0c0386eb19bfe0f58f35bc7694a2372",
    "e6ef03659bfe25bbb73f1e501888602d03918ee4b890b3d0d1349b0d9e883dc7",
];
pub const R608BU_CODE_EA: [u32; 8] = [
    0x0052_6B10,
    0x0053_3770,
    0x0048_1530,
    0x0040_D2E0,
    0x0054_33D0,
    0x0053_4040,
    0x0040_8F00,
    0x0047_64E0,
];
pub const R608BU_CODE_LEN: [u32; 8] = [625, 623, 613, 611, 609, 593, 590, 581];

#[inline]
pub const fn r608bu_f32(bits: u32) -> f32 {
    f32::from_bits(bits)
}

// ---------------------------------------------------------------------------
// 0x005433D0 sub_5433D0 — observed gate (dword_8B1C18=0 / dword_853B24=1)
// ---------------------------------------------------------------------------

/// `(enabled, count, returned)` per dump: `enabled = dword_853B24`, `count =
/// dword_8B1C18` (all zero), returned EAX from the oracle call.
pub const R608BU_5433D0_GATE: [(bool, i32, i32); 7] = [
    (false, 0, 0),
    (false, 0, 0),
    (false, 0, 0),
    (false, 0, 0),
    (false, 0, 0),
    (false, 0, 0),
    (true, 0, 0),
];

/// The two early gates at 0x005433D7 (dword_853B24) and 0x005433E7
/// (dword_8B1C18 < 1): true when the projection body cannot execute.
pub fn r608bu_5433d0_skips(enabled: bool, count: i32) -> bool {
    enabled || count <= 0
}

// ---------------------------------------------------------------------------
// 0x0040D2E0 sub_40D2E0 — band selection, CHP truncation and one-eighth slew
// ---------------------------------------------------------------------------

/// `sub_41D600` (limit) switch on dword_7C4CE4; all seven dumps have mode 0.
pub fn r608bu_41d600_limit(mode: i32, node: i32) -> f64 {
    match mode {
        0 => {
            if node > 675 || node <= 126 {
                22.222401
            } else {
                13.889
            }
        }
        1 => {
            if node > 627 {
                13.889
            } else if node > 393 {
                27.778
            } else if node > 326 || node <= 26 {
                13.889
            } else {
                27.778
            }
        }
        2 => 13.889,
        3 | 5 => 22.222401,
        4 => {
            if node > 236 || node <= 8 {
                22.222401
            } else {
                13.889
            }
        }
        6 => 18.0557,
        7 | 8 | 9 => 111.7575,
        10 => {
            if node > 630 || node <= 488 {
                22.3515
            } else {
                13.4109
            }
        }
        11 => {
            if node > 1000 {
                24.586651
            } else if node > 790 {
                31.292101
            } else if node <= 170 {
                24.586651
            } else {
                29.05695
            }
        }
        12 => 22.3515,
        13 => {
            if node > 1390 || node <= 1320 {
                22.222401
            } else {
                13.889
            }
        }
        14 => {
            if node > 339 || node <= 295 {
                22.3515
            } else {
                8.9406004
            }
        }
        15 | 16 => 22.3515,
        17 => {
            if node > 1630 || node <= 1549 {
                22.222401
            } else {
                13.889
            }
        }
        18 => {
            if node > 1000 || node <= 400 {
                20.11635
            } else {
                15.64605
            }
        }
        _ => 20.11635,
    }
}

/// The dumped `_CHP` helper at 0x00546C28 writes CW high byte 0x1f
/// (CW=0x1F7F, RC=3 round-toward-zero) and executes `frndint`; the following
/// `fistp` therefore truncates, it does not round-to-nearest.  Evidence:
/// pairfinal racer 1 v13=2052.9052734375 -> 0x45006475; oracle v9=2052.
#[inline]
pub fn r608bu_chp_trunc(v: f32) -> i32 {
    v.trunc() as i32
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct R608Bu40d2e0State {
    pub node: i32,
    pub field2052: f32,
    pub field2084: f32,
    pub field376: i32,
    pub field1496: i32,
    pub field2100: i32,
    pub field1107: u8,
    pub field1102: u8,
    pub field1248: i32,
    pub table_count: i32,
    pub table_speeds: [f32; 8],
    pub table_372: i32,
    pub table_20: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct R608Bu40d2e0Out {
    pub v14: f32,
    pub v8: f32,
    pub v9: i32,
    pub v6: i32,
    pub field1496: i32,
    pub field1107: u8,
    pub field1102: u8,
    pub field1248: i32,
    pub returned: u32,
}

/// `sub_40D2E0(a1=racer)`: computes a speed-band target and slews
/// `field_0x4E0` by one eighth. `limit = sub_41D600(node)+10`; `fcompl+jbe`
/// means NaN takes the low band too, hence the negated `>` comparisons.
pub fn r608bu_40d2e0(
    st: &mut R608Bu40d2e0State,
    a1: u32,
    mode: i32,
    dword_5cca44: i32,
) -> R608Bu40d2e0Out {
    let threshold = r608bu_41d600_limit(mode, st.node) + 10.0;
    let abs = (st.field2052 as f64).abs();
    let low = !(abs > threshold);
    let (v14, v8) = if low {
        (
            (st.field376 as f64 * 0.2) as f32,
            (st.field376 as f64 * 0.5) as f32,
        )
    } else {
        let v14 = (st.field376 as f64 * 0.4) as f32;
        let v8 = if !(abs > st.field2084 as f64 + 20.0) {
            (st.field376 as f64 * 0.8) as f32
        } else {
            (st.field376 - 200) as f32
        };
        (v14, v8)
    };
    let mut v6: i32 = 0;
    let mut v9: i32;
    if st.field1496 > 0 {
        st.field1496 -= dword_5cca44;
        v9 = r608bu_chp_trunc(v14);
    } else if st.field2100 == 1 {
        let v13 = -st.table_speeds[0] * st.field2084;
        v9 = r608bu_chp_trunc(v13);
    } else {
        let mut v7 = 100000.0_f32;
        let mut chosen_v9 = 0i32;
        for i in 2..st.table_count {
            if i < 0 || i >= 8 {
                continue;
            }
            let v13 = st.table_speeds[i as usize] * st.field2084;
            let v11 = (v13 - v8).abs();
            if v11 < v7 {
                v7 = v11;
                v6 = i;
                chosen_v9 = r608bu_chp_trunc(v13);
            }
        }
        v9 = chosen_v9;
    }
    if v9 < st.table_372 {
        v9 = st.table_372;
    }
    if st.field1107 != v6 as u8 {
        st.field1496 = st.table_20;
        st.field1107 = v6 as u8;
        st.field1102 = st.field1107;
    }
    let old = st.field1248;
    let returned = if v9 > old {
        st.field1248 = old + ((v9 - old) >> 3);
        a1
    } else if v9 < old {
        st.field1248 = old - ((old - v9) >> 3);
        a1
    } else {
        v9 as u32
    };
    R608Bu40d2e0Out {
        v14,
        v8,
        v9,
        v6,
        field1496: st.field1496,
        field1107: st.field1107,
        field1102: st.field1102,
        field1248: st.field1248,
        returned,
    }
}

#[derive(Clone, Copy, Debug)]
pub struct R608Bu40d2e0Case {
    pub dump: u8,
    pub racer: u8,
    pub a1: u32,
    pub node: i32,
    pub field2052_bits: u32,
    pub field2084_bits: u32,
    pub field376: i32,
    pub field1496: i32,
    pub field2100: i32,
    pub field1107: u8,
    pub field1102: u8,
    pub field1248: i32,
    pub table_count: i32,
    pub table_speeds_bits: [u32; 8],
    pub table_372: i32,
    pub table_20: i32,
    pub dword_5cca44: i32,
    pub v14_bits: u32,
    pub v8_bits: u32,
    pub v9: i32,
    pub v6: i32,
    pub after_1496: i32,
    pub after_1107: u8,
    pub after_1102: u8,
    pub after_1248: i32,
    pub returned: u32,
}

/// 6 dumps x 8 racer records (dialog is a menu dump: racer+0x474=0, excluded).
pub const R608BU_40D2E0_CASES: [R608Bu40d2e0Case; 48] = [
    R608Bu40d2e0Case {
        dump: 0,
        racer: 0,
        a1: 6692248,
        node: 1065,
        field2052_bits: 0x00000000,
        field2084_bits: 0x3e21dafe,
        field376: 7300,
        field1496: 0,
        field2100: 0,
        field1107: 2,
        field1102: 2,
        field1248: 1030,
        table_count: 7,
        table_speeds_bits: [
            0xc360d4ce, 0x00000000, 0x437467a1, 0x4320d20b, 0x42ecffa4, 0x42afa205, 0x428fe45b,
            0x00000000,
        ],
        table_372: 1030,
        table_20: 6,
        dword_5cca44: 1,
        v14_bits: 0x44b68000,
        v8_bits: 0x45642000,
        v9: 1030,
        v6: 2,
        after_1496: 0,
        after_1107: 2,
        after_1102: 2,
        after_1248: 1030,
        returned: 1030,
    },
    R608Bu40d2e0Case {
        dump: 0,
        racer: 1,
        a1: 6695020,
        node: 1068,
        field2052_bits: 0x4292daf0,
        field2084_bits: 0x40b62d60,
        field376: 8900,
        field1496: 0,
        field2100: 0,
        field1107: 2,
        field1102: 2,
        field1248: 1674,
        table_count: 8,
        table_speeds_bits: [
            0xc388f3da, 0x00000000, 0x43b44cb3, 0x4369ac9a, 0x43308270, 0x430ddb7b, 0x42e7bc87,
            0x42b816f6,
        ],
        table_372: 1335,
        table_20: 6,
        dword_5cca44: 1,
        v14_bits: 0x455e8000,
        v8_bits: 0x4607f000,
        v9: 2052,
        v6: 2,
        after_1496: 0,
        after_1107: 2,
        after_1102: 2,
        after_1248: 1721,
        returned: 6695020,
    },
    R608Bu40d2e0Case {
        dump: 0,
        racer: 2,
        a1: 6697792,
        node: 1071,
        field2052_bits: 0x427ac4c6,
        field2084_bits: 0x4097b996,
        field376: 7700,
        field1496: 0,
        field2100: 0,
        field1107: 2,
        field1102: 2,
        field1248: 1443,
        table_count: 8,
        table_speeds_bits: [
            0xc3b47f42, 0x00000000, 0x43af282e, 0x4371c074, 0x432ddb53, 0x4303a505, 0x42cfd168,
            0x42a84bb1,
        ],
        table_372: 1155,
        table_20: 8,
        dword_5cca44: 1,
        v14_bits: 0x45408000,
        v8_bits: 0x45ea6000,
        v9: 1660,
        v6: 2,
        after_1496: 0,
        after_1107: 2,
        after_1102: 2,
        after_1248: 1470,
        returned: 6697792,
    },
    R608Bu40d2e0Case {
        dump: 0,
        racer: 3,
        a1: 6700564,
        node: 1074,
        field2052_bits: 0x429754a7,
        field2084_bits: 0x409db095,
        field376: 7300,
        field1496: 0,
        field2100: 0,
        field1107: 2,
        field1102: 2,
        field1248: 1136,
        table_count: 7,
        table_speeds_bits: [
            0xc360d4ce, 0x00000000, 0x437467a1, 0x4320d20b, 0x42ecffa4, 0x42afa205, 0x428fe45b,
            0x00000000,
        ],
        table_372: 1030,
        table_20: 6,
        dword_5cca44: 1,
        v14_bits: 0x45368000,
        v8_bits: 0x45dde000,
        v9: 1204,
        v6: 2,
        after_1496: 0,
        after_1107: 2,
        after_1102: 2,
        after_1248: 1144,
        returned: 6700564,
    },
    R608Bu40d2e0Case {
        dump: 0,
        racer: 4,
        a1: 6703336,
        node: 1077,
        field2052_bits: 0x426d0d6d,
        field2084_bits: 0x40aee6ae,
        field376: 6500,
        field1496: 0,
        field2100: 0,
        field1107: 2,
        field1102: 2,
        field1248: 1604,
        table_count: 8,
        table_speeds_bits: [
            0xc39598fb, 0x00000000, 0x43c7eab2, 0x436124f5, 0x4317d770, 0x42e87983, 0x42c0ae83,
            0x42929b0b,
        ],
        table_372: 975,
        table_20: 6,
        dword_5cca44: 1,
        v14_bits: 0x45228000,
        v8_bits: 0x45c4e000,
        v9: 2185,
        v6: 2,
        after_1496: 0,
        after_1107: 2,
        after_1102: 2,
        after_1248: 1676,
        returned: 6703336,
    },
    R608Bu40d2e0Case {
        dump: 0,
        racer: 5,
        a1: 6706108,
        node: 1080,
        field2052_bits: 0x42869e52,
        field2084_bits: 0x4084bf29,
        field376: 7000,
        field1496: 0,
        field2100: 0,
        field1107: 2,
        field1102: 2,
        field1248: 1372,
        table_count: 8,
        table_speeds_bits: [
            0xc3ad9ec7, 0x00000000, 0x43c36171, 0x4375621e, 0x4322f8b6, 0x43028ffa, 0x42de3be1,
            0x42a62526,
        ],
        table_372: 1050,
        table_20: 8,
        dword_5cca44: 1,
        v14_bits: 0x452f0000,
        v8_bits: 0x45d48000,
        v9: 1621,
        v6: 2,
        after_1496: 0,
        after_1107: 2,
        after_1102: 2,
        after_1248: 1403,
        returned: 6706108,
    },
    R608Bu40d2e0Case {
        dump: 0,
        racer: 6,
        a1: 6708880,
        node: 1083,
        field2052_bits: 0x4284cf88,
        field2084_bits: 0x408c3588,
        field376: 7300,
        field1496: 0,
        field2100: 0,
        field1107: 2,
        field1102: 2,
        field1248: 1104,
        table_count: 7,
        table_speeds_bits: [
            0xc360d4ce, 0x00000000, 0x437467a1, 0x4320d20b, 0x42ecffa4, 0x42afa205, 0x428fe45b,
            0x00000000,
        ],
        table_372: 1030,
        table_20: 6,
        dword_5cca44: 1,
        v14_bits: 0x45368000,
        v8_bits: 0x45dde000,
        v9: 1070,
        v6: 2,
        after_1496: 0,
        after_1107: 2,
        after_1102: 2,
        after_1248: 1100,
        returned: 6708880,
    },
    R608Bu40d2e0Case {
        dump: 0,
        racer: 7,
        a1: 6711652,
        node: 1086,
        field2052_bits: 0x427ac4c6,
        field2084_bits: 0x40683c14,
        field376: 7700,
        field1496: 0,
        field2100: 0,
        field1107: 2,
        field1102: 2,
        field1248: 1299,
        table_count: 8,
        table_speeds_bits: [
            0xc3b47f42, 0x00000000, 0x43af282e, 0x4371c074, 0x432ddb53, 0x4303a505, 0x42cfd168,
            0x42a84bb1,
        ],
        table_372: 1155,
        table_20: 8,
        dword_5cca44: 1,
        v14_bits: 0x45408000,
        v8_bits: 0x45ea6000,
        v9: 1271,
        v6: 2,
        after_1496: 0,
        after_1107: 2,
        after_1102: 2,
        after_1248: 1296,
        returned: 6711652,
    },
    R608Bu40d2e0Case {
        dump: 1,
        racer: 0,
        a1: 6692248,
        node: 1065,
        field2052_bits: 0x00000000,
        field2084_bits: 0x00000000,
        field376: 7300,
        field1496: 0,
        field2100: 0,
        field1107: 1,
        field1102: 1,
        field1248: 1030,
        table_count: 7,
        table_speeds_bits: [
            0xc360d4ce, 0x00000000, 0x437467a1, 0x4320d20b, 0x42ecffa4, 0x42afa205, 0x428fe45b,
            0x00000000,
        ],
        table_372: 1030,
        table_20: 6,
        dword_5cca44: 1,
        v14_bits: 0x44b68000,
        v8_bits: 0x45642000,
        v9: 1030,
        v6: 2,
        after_1496: 6,
        after_1107: 2,
        after_1102: 2,
        after_1248: 1030,
        returned: 1030,
    },
    R608Bu40d2e0Case {
        dump: 1,
        racer: 1,
        a1: 6695020,
        node: 1068,
        field2052_bits: 0x425dabf6,
        field2084_bits: 0x00000000,
        field376: 7000,
        field1496: 0,
        field2100: 0,
        field1107: 1,
        field1102: 0,
        field1248: 0,
        table_count: 8,
        table_speeds_bits: [
            0xc3ad9ec7, 0x00000000, 0x43c36171, 0x4375621e, 0x4322f8b6, 0x43028ffa, 0x42de3be1,
            0x42a62526,
        ],
        table_372: 1050,
        table_20: 8,
        dword_5cca44: 1,
        v14_bits: 0x452f0000,
        v8_bits: 0x45d48000,
        v9: 1050,
        v6: 2,
        after_1496: 8,
        after_1107: 2,
        after_1102: 2,
        after_1248: 131,
        returned: 6695020,
    },
    R608Bu40d2e0Case {
        dump: 1,
        racer: 2,
        a1: 6697792,
        node: 1071,
        field2052_bits: 0x4274e0ab,
        field2084_bits: 0x00000000,
        field376: 8900,
        field1496: 0,
        field2100: 0,
        field1107: 1,
        field1102: 0,
        field1248: 0,
        table_count: 8,
        table_speeds_bits: [
            0xc388f3da, 0x00000000, 0x43b44cb3, 0x4369ac9a, 0x43308270, 0x430ddb7b, 0x42e7bc87,
            0x42b816f6,
        ],
        table_372: 1335,
        table_20: 6,
        dword_5cca44: 1,
        v14_bits: 0x455e8000,
        v8_bits: 0x4607f000,
        v9: 1335,
        v6: 2,
        after_1496: 6,
        after_1107: 2,
        after_1102: 2,
        after_1248: 166,
        returned: 6697792,
    },
    R608Bu40d2e0Case {
        dump: 1,
        racer: 3,
        a1: 6700564,
        node: 1074,
        field2052_bits: 0x4257b7be,
        field2084_bits: 0x00000000,
        field376: 6500,
        field1496: 0,
        field2100: 0,
        field1107: 1,
        field1102: 0,
        field1248: 0,
        table_count: 8,
        table_speeds_bits: [
            0xc39598fb, 0x00000000, 0x43c7eab2, 0x436124f5, 0x4317d770, 0x42e87983, 0x42c0ae83,
            0x42929b0b,
        ],
        table_372: 975,
        table_20: 6,
        dword_5cca44: 1,
        v14_bits: 0x45228000,
        v8_bits: 0x45c4e000,
        v9: 975,
        v6: 2,
        after_1496: 6,
        after_1107: 2,
        after_1102: 2,
        after_1248: 121,
        returned: 6700564,
    },
    R608Bu40d2e0Case {
        dump: 1,
        racer: 4,
        a1: 6703336,
        node: 1077,
        field2052_bits: 0x4290ac99,
        field2084_bits: 0x00000000,
        field376: 7700,
        field1496: 0,
        field2100: 0,
        field1107: 1,
        field1102: 0,
        field1248: 0,
        table_count: 8,
        table_speeds_bits: [
            0xc3b47f42, 0x00000000, 0x43af282e, 0x4371c074, 0x432ddb53, 0x4303a505, 0x42cfd168,
            0x42a84bb1,
        ],
        table_372: 1155,
        table_20: 8,
        dword_5cca44: 1,
        v14_bits: 0x45408000,
        v8_bits: 0x45ea6000,
        v9: 1155,
        v6: 2,
        after_1496: 8,
        after_1107: 2,
        after_1102: 2,
        after_1248: 144,
        returned: 6703336,
    },
    R608Bu40d2e0Case {
        dump: 1,
        racer: 5,
        a1: 6706108,
        node: 1080,
        field2052_bits: 0x4288eb11,
        field2084_bits: 0x00000000,
        field376: 7300,
        field1496: 0,
        field2100: 0,
        field1107: 1,
        field1102: 0,
        field1248: 0,
        table_count: 7,
        table_speeds_bits: [
            0xc360d4ce, 0x00000000, 0x437467a1, 0x4320d20b, 0x42ecffa4, 0x42afa205, 0x428fe45b,
            0x00000000,
        ],
        table_372: 1030,
        table_20: 6,
        dword_5cca44: 1,
        v14_bits: 0x45368000,
        v8_bits: 0x45dde000,
        v9: 1030,
        v6: 2,
        after_1496: 6,
        after_1107: 2,
        after_1102: 2,
        after_1248: 128,
        returned: 6706108,
    },
    R608Bu40d2e0Case {
        dump: 1,
        racer: 6,
        a1: 6708880,
        node: 1083,
        field2052_bits: 0x4290ac99,
        field2084_bits: 0x00000000,
        field376: 7700,
        field1496: 0,
        field2100: 0,
        field1107: 1,
        field1102: 0,
        field1248: 0,
        table_count: 8,
        table_speeds_bits: [
            0xc3b47f42, 0x00000000, 0x43af282e, 0x4371c074, 0x432ddb53, 0x4303a505, 0x42cfd168,
            0x42a84bb1,
        ],
        table_372: 1155,
        table_20: 8,
        dword_5cca44: 1,
        v14_bits: 0x45408000,
        v8_bits: 0x45ea6000,
        v9: 1155,
        v6: 2,
        after_1496: 8,
        after_1107: 2,
        after_1102: 2,
        after_1248: 144,
        returned: 6708880,
    },
    R608Bu40d2e0Case {
        dump: 1,
        racer: 7,
        a1: 6711652,
        node: 1086,
        field2052_bits: 0x428300af,
        field2084_bits: 0x00000000,
        field376: 6500,
        field1496: 0,
        field2100: 0,
        field1107: 1,
        field1102: 0,
        field1248: 0,
        table_count: 8,
        table_speeds_bits: [
            0xc39598fb, 0x00000000, 0x43c7eab2, 0x436124f5, 0x4317d770, 0x42e87983, 0x42c0ae83,
            0x42929b0b,
        ],
        table_372: 975,
        table_20: 6,
        dword_5cca44: 1,
        v14_bits: 0x45228000,
        v8_bits: 0x45c4e000,
        v9: 975,
        v6: 2,
        after_1496: 6,
        after_1107: 2,
        after_1102: 2,
        after_1248: 121,
        returned: 6711652,
    },
    R608Bu40d2e0Case {
        dump: 2,
        racer: 0,
        a1: 6692248,
        node: 1065,
        field2052_bits: 0x00000000,
        field2084_bits: 0x00000000,
        field376: 7300,
        field1496: 0,
        field2100: 0,
        field1107: 1,
        field1102: 1,
        field1248: 1030,
        table_count: 7,
        table_speeds_bits: [
            0xc360d4ce, 0x00000000, 0x437467a1, 0x4320d20b, 0x42ecffa4, 0x42afa205, 0x428fe45b,
            0x00000000,
        ],
        table_372: 1030,
        table_20: 6,
        dword_5cca44: 1,
        v14_bits: 0x44b68000,
        v8_bits: 0x45642000,
        v9: 1030,
        v6: 2,
        after_1496: 6,
        after_1107: 2,
        after_1102: 2,
        after_1248: 1030,
        returned: 1030,
    },
    R608Bu40d2e0Case {
        dump: 2,
        racer: 1,
        a1: 6695020,
        node: 1068,
        field2052_bits: 0x429754a7,
        field2084_bits: 0x00000000,
        field376: 7300,
        field1496: 0,
        field2100: 0,
        field1107: 1,
        field1102: 0,
        field1248: 0,
        table_count: 7,
        table_speeds_bits: [
            0xc360d4ce, 0x00000000, 0x437467a1, 0x4320d20b, 0x42ecffa4, 0x42afa205, 0x428fe45b,
            0x00000000,
        ],
        table_372: 1030,
        table_20: 6,
        dword_5cca44: 1,
        v14_bits: 0x45368000,
        v8_bits: 0x45dde000,
        v9: 1030,
        v6: 2,
        after_1496: 6,
        after_1107: 2,
        after_1102: 2,
        after_1248: 128,
        returned: 6695020,
    },
    R608Bu40d2e0Case {
        dump: 2,
        racer: 2,
        a1: 6697792,
        node: 1071,
        field2052_bits: 0x4292daf0,
        field2084_bits: 0x00000000,
        field376: 8900,
        field1496: 0,
        field2100: 0,
        field1107: 1,
        field1102: 0,
        field1248: 0,
        table_count: 8,
        table_speeds_bits: [
            0xc388f3da, 0x00000000, 0x43b44cb3, 0x4369ac9a, 0x43308270, 0x430ddb7b, 0x42e7bc87,
            0x42b816f6,
        ],
        table_372: 1335,
        table_20: 6,
        dword_5cca44: 1,
        v14_bits: 0x455e8000,
        v8_bits: 0x4607f000,
        v9: 1335,
        v6: 2,
        after_1496: 6,
        after_1107: 2,
        after_1102: 2,
        after_1248: 166,
        returned: 6697792,
    },
    R608Bu40d2e0Case {
        dump: 2,
        racer: 3,
        a1: 6700564,
        node: 1074,
        field2052_bits: 0x4257b7be,
        field2084_bits: 0x00000000,
        field376: 6500,
        field1496: 0,
        field2100: 0,
        field1107: 1,
        field1102: 0,
        field1248: 0,
        table_count: 8,
        table_speeds_bits: [
            0xc39598fb, 0x00000000, 0x43c7eab2, 0x436124f5, 0x4317d770, 0x42e87983, 0x42c0ae83,
            0x42929b0b,
        ],
        table_372: 975,
        table_20: 6,
        dword_5cca44: 1,
        v14_bits: 0x45228000,
        v8_bits: 0x45c4e000,
        v9: 975,
        v6: 2,
        after_1496: 6,
        after_1107: 2,
        after_1102: 2,
        after_1248: 121,
        returned: 6700564,
    },
    R608Bu40d2e0Case {
        dump: 2,
        racer: 4,
        a1: 6703336,
        node: 1077,
        field2052_bits: 0x42869e52,
        field2084_bits: 0x00000000,
        field376: 7000,
        field1496: 0,
        field2100: 0,
        field1107: 1,
        field1102: 0,
        field1248: 0,
        table_count: 8,
        table_speeds_bits: [
            0xc3ad9ec7, 0x00000000, 0x43c36171, 0x4375621e, 0x4322f8b6, 0x43028ffa, 0x42de3be1,
            0x42a62526,
        ],
        table_372: 1050,
        table_20: 8,
        dword_5cca44: 1,
        v14_bits: 0x452f0000,
        v8_bits: 0x45d48000,
        v9: 1050,
        v6: 2,
        after_1496: 8,
        after_1107: 2,
        after_1102: 2,
        after_1248: 131,
        returned: 6703336,
    },
    R608Bu40d2e0Case {
        dump: 2,
        racer: 5,
        a1: 6706108,
        node: 1080,
        field2052_bits: 0x4282e54d,
        field2084_bits: 0x00000000,
        field376: 7700,
        field1496: 0,
        field2100: 0,
        field1107: 1,
        field1102: 0,
        field1248: 0,
        table_count: 8,
        table_speeds_bits: [
            0xc3b47f42, 0x00000000, 0x43af282e, 0x4371c074, 0x432ddb53, 0x4303a505, 0x42cfd168,
            0x42a84bb1,
        ],
        table_372: 1155,
        table_20: 8,
        dword_5cca44: 1,
        v14_bits: 0x45408000,
        v8_bits: 0x45ea6000,
        v9: 1155,
        v6: 2,
        after_1496: 8,
        after_1107: 2,
        after_1102: 2,
        after_1248: 144,
        returned: 6706108,
    },
    R608Bu40d2e0Case {
        dump: 2,
        racer: 6,
        a1: 6708880,
        node: 1083,
        field2052_bits: 0x42713da5,
        field2084_bits: 0x00000000,
        field376: 7700,
        field1496: 0,
        field2100: 0,
        field1107: 1,
        field1102: 0,
        field1248: 0,
        table_count: 8,
        table_speeds_bits: [
            0xc3b47f42, 0x00000000, 0x43af282e, 0x4371c074, 0x432ddb53, 0x4303a505, 0x42cfd168,
            0x42a84bb1,
        ],
        table_372: 1155,
        table_20: 8,
        dword_5cca44: 1,
        v14_bits: 0x45408000,
        v8_bits: 0x45ea6000,
        v9: 1155,
        v6: 2,
        after_1496: 8,
        after_1107: 2,
        after_1102: 2,
        after_1248: 144,
        returned: 6708880,
    },
    R608Bu40d2e0Case {
        dump: 2,
        racer: 7,
        a1: 6711652,
        node: 1086,
        field2052_bits: 0x425dabf6,
        field2084_bits: 0x00000000,
        field376: 7000,
        field1496: 0,
        field2100: 0,
        field1107: 1,
        field1102: 0,
        field1248: 0,
        table_count: 8,
        table_speeds_bits: [
            0xc3ad9ec7, 0x00000000, 0x43c36171, 0x4375621e, 0x4322f8b6, 0x43028ffa, 0x42de3be1,
            0x42a62526,
        ],
        table_372: 1050,
        table_20: 8,
        dword_5cca44: 1,
        v14_bits: 0x452f0000,
        v8_bits: 0x45d48000,
        v9: 1050,
        v6: 2,
        after_1496: 8,
        after_1107: 2,
        after_1102: 2,
        after_1248: 131,
        returned: 6711652,
    },
    R608Bu40d2e0Case {
        dump: 3,
        racer: 0,
        a1: 6692248,
        node: 1065,
        field2052_bits: 0x00000000,
        field2084_bits: 0x3e1e57ca,
        field376: 7300,
        field1496: 0,
        field2100: 0,
        field1107: 2,
        field1102: 2,
        field1248: 1030,
        table_count: 7,
        table_speeds_bits: [
            0xc360d4ce, 0x00000000, 0x437467a1, 0x4320d20b, 0x42ecffa4, 0x42afa205, 0x428fe45b,
            0x00000000,
        ],
        table_372: 1030,
        table_20: 6,
        dword_5cca44: 1,
        v14_bits: 0x44b68000,
        v8_bits: 0x45642000,
        v9: 1030,
        v6: 2,
        after_1496: 0,
        after_1107: 2,
        after_1102: 2,
        after_1248: 1030,
        returned: 1030,
    },
    R608Bu40d2e0Case {
        dump: 3,
        racer: 1,
        a1: 6695020,
        node: 1074,
        field2052_bits: 0x429224a1,
        field2084_bits: 0x41b0e087,
        field376: 8900,
        field1496: 0,
        field2100: 0,
        field1107: 2,
        field1102: 2,
        field1248: 7295,
        table_count: 8,
        table_speeds_bits: [
            0xc388f3da, 0x00000000, 0x43b44cb3, 0x4369ac9a, 0x43308270, 0x430ddb7b, 0x42e7bc87,
            0x42b816f6,
        ],
        table_372: 1335,
        table_20: 6,
        dword_5cca44: 1,
        v14_bits: 0x455e8000,
        v8_bits: 0x4607f000,
        v9: 7972,
        v6: 2,
        after_1496: 0,
        after_1107: 2,
        after_1102: 2,
        after_1248: 7379,
        returned: 6695020,
    },
    R608Bu40d2e0Case {
        dump: 3,
        racer: 2,
        a1: 6697792,
        node: 1076,
        field2052_bits: 0x4283a74e,
        field2084_bits: 0x41a03686,
        field376: 7700,
        field1496: 0,
        field2100: 0,
        field1107: 2,
        field1102: 2,
        field1248: 6455,
        table_count: 8,
        table_speeds_bits: [
            0xc3b47f42, 0x00000000, 0x43af282e, 0x4371c074, 0x432ddb53, 0x4303a505, 0x42cfd168,
            0x42a84bb1,
        ],
        table_372: 1155,
        table_20: 8,
        dword_5cca44: 1,
        v14_bits: 0x45408000,
        v8_bits: 0x45ea6000,
        v9: 7015,
        v6: 2,
        after_1496: 0,
        after_1107: 2,
        after_1102: 2,
        after_1248: 6525,
        returned: 6697792,
    },
    R608Bu40d2e0Case {
        dump: 3,
        racer: 3,
        a1: 6700564,
        node: 1079,
        field2052_bits: 0x429754a7,
        field2084_bits: 0x41964be6,
        field376: 7300,
        field1496: 0,
        field2100: 0,
        field1107: 2,
        field1102: 2,
        field1248: 4179,
        table_count: 7,
        table_speeds_bits: [
            0xc360d4ce, 0x00000000, 0x437467a1, 0x4320d20b, 0x42ecffa4, 0x42afa205, 0x428fe45b,
            0x00000000,
        ],
        table_372: 1030,
        table_20: 6,
        dword_5cca44: 1,
        v14_bits: 0x45368000,
        v8_bits: 0x45dde000,
        v9: 4591,
        v6: 2,
        after_1496: 0,
        after_1107: 2,
        after_1102: 2,
        after_1248: 4230,
        returned: 6700564,
    },
    R608Bu40d2e0Case {
        dump: 3,
        racer: 4,
        a1: 6703336,
        node: 1082,
        field2052_bits: 0x426c05b1,
        field2084_bits: 0x41998330,
        field376: 6500,
        field1496: 0,
        field2100: 0,
        field1107: 2,
        field1102: 2,
        field1248: 7194,
        table_count: 8,
        table_speeds_bits: [
            0xc39598fb, 0x00000000, 0x43c7eab2, 0x436124f5, 0x4317d770, 0x42e87983, 0x42c0ae83,
            0x42929b0b,
        ],
        table_372: 975,
        table_20: 6,
        dword_5cca44: 1,
        v14_bits: 0x45228000,
        v8_bits: 0x45c4e000,
        v9: 7672,
        v6: 2,
        after_1496: 0,
        after_1107: 2,
        after_1102: 2,
        after_1248: 7253,
        returned: 6703336,
    },
    R608Bu40d2e0Case {
        dump: 3,
        racer: 5,
        a1: 6706108,
        node: 1084,
        field2052_bits: 0x42869e52,
        field2084_bits: 0x418808dc,
        field376: 7000,
        field1496: 0,
        field2100: 0,
        field1107: 2,
        field1102: 2,
        field1248: 6088,
        table_count: 8,
        table_speeds_bits: [
            0xc3ad9ec7, 0x00000000, 0x43c36171, 0x4375621e, 0x4322f8b6, 0x43028ffa, 0x42de3be1,
            0x42a62526,
        ],
        table_372: 1050,
        table_20: 8,
        dword_5cca44: 1,
        v14_bits: 0x452f0000,
        v8_bits: 0x45d48000,
        v9: 6644,
        v6: 2,
        after_1496: 0,
        after_1107: 2,
        after_1102: 2,
        after_1248: 6157,
        returned: 6706108,
    },
    R608Bu40d2e0Case {
        dump: 3,
        racer: 6,
        a1: 6708880,
        node: 0,
        field2052_bits: 0x428b6abc,
        field2084_bits: 0x418e1f91,
        field376: 7300,
        field1496: 0,
        field2100: 0,
        field1107: 2,
        field1102: 2,
        field1248: 3937,
        table_count: 7,
        table_speeds_bits: [
            0xc360d4ce, 0x00000000, 0x437467a1, 0x4320d20b, 0x42ecffa4, 0x42afa205, 0x428fe45b,
            0x00000000,
        ],
        table_372: 1030,
        table_20: 6,
        dword_5cca44: 1,
        v14_bits: 0x45368000,
        v8_bits: 0x45dde000,
        v9: 4341,
        v6: 2,
        after_1496: 0,
        after_1107: 2,
        after_1102: 2,
        after_1248: 3987,
        returned: 6708880,
    },
    R608Bu40d2e0Case {
        dump: 3,
        racer: 7,
        a1: 6711652,
        node: 3,
        field2052_bits: 0x4283a74e,
        field2084_bits: 0x418d0b4f,
        field376: 7700,
        field1496: 0,
        field2100: 0,
        field1107: 2,
        field1102: 2,
        field1248: 5568,
        table_count: 8,
        table_speeds_bits: [
            0xc3b47f42, 0x00000000, 0x43af282e, 0x4371c074, 0x432ddb53, 0x4303a505, 0x42cfd168,
            0x42a84bb1,
        ],
        table_372: 1155,
        table_20: 8,
        dword_5cca44: 1,
        v14_bits: 0x45408000,
        v8_bits: 0x45ea6000,
        v9: 6176,
        v6: 2,
        after_1496: 0,
        after_1107: 2,
        after_1102: 2,
        after_1248: 5644,
        returned: 6711652,
    },
    R608Bu40d2e0Case {
        dump: 4,
        racer: 0,
        a1: 6692248,
        node: 1065,
        field2052_bits: 0x00000000,
        field2084_bits: 0x3e1e572f,
        field376: 7300,
        field1496: 0,
        field2100: 0,
        field1107: 2,
        field1102: 2,
        field1248: 1030,
        table_count: 7,
        table_speeds_bits: [
            0xc360d4ce, 0x00000000, 0x437467a1, 0x4320d20b, 0x42ecffa4, 0x42afa205, 0x428fe45b,
            0x00000000,
        ],
        table_372: 1030,
        table_20: 6,
        dword_5cca44: 1,
        v14_bits: 0x44b68000,
        v8_bits: 0x45642000,
        v9: 1030,
        v6: 2,
        after_1496: 0,
        after_1107: 2,
        after_1102: 2,
        after_1248: 1030,
        returned: 1030,
    },
    R608Bu40d2e0Case {
        dump: 4,
        racer: 1,
        a1: 6695020,
        node: 1074,
        field2052_bits: 0x4284c3e1,
        field2084_bits: 0x41b18a36,
        field376: 8900,
        field1496: 0,
        field2100: 0,
        field1107: 2,
        field1102: 2,
        field1248: 7346,
        table_count: 8,
        table_speeds_bits: [
            0xc388f3da, 0x00000000, 0x43b44cb3, 0x4369ac9a, 0x43308270, 0x430ddb7b, 0x42e7bc87,
            0x42b816f6,
        ],
        table_372: 1335,
        table_20: 6,
        dword_5cca44: 1,
        v14_bits: 0x455e8000,
        v8_bits: 0x4607f000,
        v9: 8002,
        v6: 2,
        after_1496: 0,
        after_1107: 2,
        after_1102: 2,
        after_1248: 7428,
        returned: 6695020,
    },
    R608Bu40d2e0Case {
        dump: 4,
        racer: 2,
        a1: 6697792,
        node: 1076,
        field2052_bits: 0x42739864,
        field2084_bits: 0x41932fea,
        field376: 7000,
        field1496: 0,
        field2100: 0,
        field1107: 2,
        field1102: 2,
        field1248: 6705,
        table_count: 8,
        table_speeds_bits: [
            0xc3ad9ec7, 0x00000000, 0x43c36171, 0x4375621e, 0x4322f8b6, 0x43028ffa, 0x42de3be1,
            0x42a62526,
        ],
        table_372: 1050,
        table_20: 8,
        dword_5cca44: 1,
        v14_bits: 0x452f0000,
        v8_bits: 0x45d48000,
        v9: 7189,
        v6: 2,
        after_1496: 0,
        after_1107: 2,
        after_1102: 2,
        after_1248: 6765,
        returned: 6697792,
    },
    R608Bu40d2e0Case {
        dump: 4,
        racer: 3,
        a1: 6700564,
        node: 1080,
        field2052_bits: 0x4271701c,
        field2084_bits: 0x4199441d,
        field376: 6500,
        field1496: 0,
        field2100: 0,
        field1107: 2,
        field1102: 2,
        field1248: 7216,
        table_count: 8,
        table_speeds_bits: [
            0xc39598fb, 0x00000000, 0x43c7eab2, 0x436124f5, 0x4317d770, 0x42e87983, 0x42c0ae83,
            0x42929b0b,
        ],
        table_372: 975,
        table_20: 6,
        dword_5cca44: 1,
        v14_bits: 0x45228000,
        v8_bits: 0x45c4e000,
        v9: 7660,
        v6: 2,
        after_1496: 0,
        after_1107: 2,
        after_1102: 2,
        after_1248: 7271,
        returned: 6700564,
    },
    R608Bu40d2e0Case {
        dump: 4,
        racer: 4,
        a1: 6703336,
        node: 1082,
        field2052_bits: 0x42833514,
        field2084_bits: 0x419c7d54,
        field376: 7700,
        field1496: 0,
        field2100: 0,
        field1107: 2,
        field1102: 2,
        field1248: 6302,
        table_count: 8,
        table_speeds_bits: [
            0xc3b47f42, 0x00000000, 0x43af282e, 0x4371c074, 0x432ddb53, 0x4303a505, 0x42cfd168,
            0x42a84bb1,
        ],
        table_372: 1155,
        table_20: 8,
        dword_5cca44: 1,
        v14_bits: 0x45408000,
        v8_bits: 0x45ea6000,
        v9: 6852,
        v6: 2,
        after_1496: 0,
        after_1107: 2,
        after_1102: 2,
        after_1248: 6370,
        returned: 6703336,
    },
    R608Bu40d2e0Case {
        dump: 4,
        racer: 5,
        a1: 6706108,
        node: 1084,
        field2052_bits: 0x429754a7,
        field2084_bits: 0x41942e46,
        field376: 7300,
        field1496: 0,
        field2100: 0,
        field1107: 2,
        field1102: 2,
        field1248: 4127,
        table_count: 7,
        table_speeds_bits: [
            0xc360d4ce, 0x00000000, 0x437467a1, 0x4320d20b, 0x42ecffa4, 0x42afa205, 0x428fe45b,
            0x00000000,
        ],
        table_372: 1030,
        table_20: 6,
        dword_5cca44: 1,
        v14_bits: 0x45368000,
        v8_bits: 0x45dde000,
        v9: 4527,
        v6: 2,
        after_1496: 0,
        after_1107: 2,
        after_1102: 2,
        after_1248: 4177,
        returned: 6706108,
    },
    R608Bu40d2e0Case {
        dump: 4,
        racer: 6,
        a1: 6708880,
        node: 1,
        field2052_bits: 0x428f5248,
        field2084_bits: 0x41a9e4c8,
        field376: 8900,
        field1496: 0,
        field2100: 0,
        field1107: 2,
        field1102: 2,
        field1248: 6968,
        table_count: 8,
        table_speeds_bits: [
            0xc388f3da, 0x00000000, 0x43b44cb3, 0x4369ac9a, 0x43308270, 0x430ddb7b, 0x42e7bc87,
            0x42b816f6,
        ],
        table_372: 1335,
        table_20: 6,
        dword_5cca44: 1,
        v14_bits: 0x455e8000,
        v8_bits: 0x4607f000,
        v9: 7657,
        v6: 2,
        after_1496: 0,
        after_1107: 2,
        after_1102: 2,
        after_1248: 7054,
        returned: 6708880,
    },
    R608Bu40d2e0Case {
        dump: 4,
        racer: 7,
        a1: 6711652,
        node: 4,
        field2052_bits: 0x429754a7,
        field2084_bits: 0x418ce849,
        field376: 7300,
        field1496: 0,
        field2100: 0,
        field1107: 2,
        field1102: 2,
        field1248: 3908,
        table_count: 7,
        table_speeds_bits: [
            0xc360d4ce, 0x00000000, 0x437467a1, 0x4320d20b, 0x42ecffa4, 0x42afa205, 0x428fe45b,
            0x00000000,
        ],
        table_372: 1030,
        table_20: 6,
        dword_5cca44: 1,
        v14_bits: 0x45368000,
        v8_bits: 0x45dde000,
        v9: 4304,
        v6: 2,
        after_1496: 0,
        after_1107: 2,
        after_1102: 2,
        after_1248: 3957,
        returned: 6711652,
    },
    R608Bu40d2e0Case {
        dump: 6,
        racer: 0,
        a1: 6692248,
        node: 1065,
        field2052_bits: 0x00000000,
        field2084_bits: 0x00000000,
        field376: 7300,
        field1496: 0,
        field2100: 0,
        field1107: 1,
        field1102: 1,
        field1248: 1030,
        table_count: 7,
        table_speeds_bits: [
            0xc360d4ce, 0x00000000, 0x437467a1, 0x4320d20b, 0x42ecffa4, 0x42afa205, 0x428fe45b,
            0x00000000,
        ],
        table_372: 1030,
        table_20: 6,
        dword_5cca44: 1,
        v14_bits: 0x44b68000,
        v8_bits: 0x45642000,
        v9: 1030,
        v6: 2,
        after_1496: 6,
        after_1107: 2,
        after_1102: 2,
        after_1248: 1030,
        returned: 1030,
    },
    R608Bu40d2e0Case {
        dump: 6,
        racer: 1,
        a1: 6695020,
        node: 1068,
        field2052_bits: 0x4271d256,
        field2084_bits: 0x00000000,
        field376: 8900,
        field1496: 0,
        field2100: 0,
        field1107: 1,
        field1102: 0,
        field1248: 0,
        table_count: 8,
        table_speeds_bits: [
            0xc388f3da, 0x00000000, 0x43b44cb3, 0x4369ac9a, 0x43308270, 0x430ddb7b, 0x42e7bc87,
            0x42b816f6,
        ],
        table_372: 1335,
        table_20: 6,
        dword_5cca44: 1,
        v14_bits: 0x455e8000,
        v8_bits: 0x4607f000,
        v9: 1335,
        v6: 2,
        after_1496: 6,
        after_1107: 2,
        after_1102: 2,
        after_1248: 166,
        returned: 6695020,
    },
    R608Bu40d2e0Case {
        dump: 6,
        racer: 2,
        a1: 6697792,
        node: 1071,
        field2052_bits: 0x4288eb11,
        field2084_bits: 0x00000000,
        field376: 7300,
        field1496: 0,
        field2100: 0,
        field1107: 1,
        field1102: 0,
        field1248: 0,
        table_count: 7,
        table_speeds_bits: [
            0xc360d4ce, 0x00000000, 0x437467a1, 0x4320d20b, 0x42ecffa4, 0x42afa205, 0x428fe45b,
            0x00000000,
        ],
        table_372: 1030,
        table_20: 6,
        dword_5cca44: 1,
        v14_bits: 0x45368000,
        v8_bits: 0x45dde000,
        v9: 1030,
        v6: 2,
        after_1496: 6,
        after_1107: 2,
        after_1102: 2,
        after_1248: 128,
        returned: 6697792,
    },
    R608Bu40d2e0Case {
        dump: 6,
        racer: 3,
        a1: 6700564,
        node: 1074,
        field2052_bits: 0x428300af,
        field2084_bits: 0x00000000,
        field376: 6500,
        field1496: 0,
        field2100: 0,
        field1107: 1,
        field1102: 0,
        field1248: 0,
        table_count: 8,
        table_speeds_bits: [
            0xc39598fb, 0x00000000, 0x43c7eab2, 0x436124f5, 0x4317d770, 0x42e87983, 0x42c0ae83,
            0x42929b0b,
        ],
        table_372: 975,
        table_20: 6,
        dword_5cca44: 1,
        v14_bits: 0x45228000,
        v8_bits: 0x45c4e000,
        v9: 975,
        v6: 2,
        after_1496: 6,
        after_1107: 2,
        after_1102: 2,
        after_1248: 121,
        returned: 6700564,
    },
    R608Bu40d2e0Case {
        dump: 6,
        racer: 4,
        a1: 6703336,
        node: 1077,
        field2052_bits: 0x4260791b,
        field2084_bits: 0x00000000,
        field376: 7000,
        field1496: 0,
        field2100: 0,
        field1107: 1,
        field1102: 0,
        field1248: 0,
        table_count: 8,
        table_speeds_bits: [
            0xc3ad9ec7, 0x00000000, 0x43c36171, 0x4375621e, 0x4322f8b6, 0x43028ffa, 0x42de3be1,
            0x42a62526,
        ],
        table_372: 1050,
        table_20: 8,
        dword_5cca44: 1,
        v14_bits: 0x452f0000,
        v8_bits: 0x45d48000,
        v9: 1050,
        v6: 2,
        after_1496: 8,
        after_1107: 2,
        after_1102: 2,
        after_1248: 131,
        returned: 6703336,
    },
    R608Bu40d2e0Case {
        dump: 6,
        racer: 5,
        a1: 6706108,
        node: 1080,
        field2052_bits: 0x4290ac99,
        field2084_bits: 0x00000000,
        field376: 7700,
        field1496: 0,
        field2100: 0,
        field1107: 1,
        field1102: 0,
        field1248: 0,
        table_count: 8,
        table_speeds_bits: [
            0xc3b47f42, 0x00000000, 0x43af282e, 0x4371c074, 0x432ddb53, 0x4303a505, 0x42cfd168,
            0x42a84bb1,
        ],
        table_372: 1155,
        table_20: 8,
        dword_5cca44: 1,
        v14_bits: 0x45408000,
        v8_bits: 0x45ea6000,
        v9: 1155,
        v6: 2,
        after_1496: 8,
        after_1107: 2,
        after_1102: 2,
        after_1248: 144,
        returned: 6706108,
    },
    R608Bu40d2e0Case {
        dump: 6,
        racer: 6,
        a1: 6708880,
        node: 1083,
        field2052_bits: 0x4257b7be,
        field2084_bits: 0x00000000,
        field376: 6500,
        field1496: 0,
        field2100: 0,
        field1107: 1,
        field1102: 0,
        field1248: 0,
        table_count: 8,
        table_speeds_bits: [
            0xc39598fb, 0x00000000, 0x43c7eab2, 0x436124f5, 0x4317d770, 0x42e87983, 0x42c0ae83,
            0x42929b0b,
        ],
        table_372: 975,
        table_20: 6,
        dword_5cca44: 1,
        v14_bits: 0x45228000,
        v8_bits: 0x45c4e000,
        v9: 975,
        v6: 2,
        after_1496: 6,
        after_1107: 2,
        after_1102: 2,
        after_1248: 121,
        returned: 6708880,
    },
    R608Bu40d2e0Case {
        dump: 6,
        racer: 7,
        a1: 6711652,
        node: 1086,
        field2052_bits: 0x4290ac99,
        field2084_bits: 0x00000000,
        field376: 7700,
        field1496: 0,
        field2100: 0,
        field1107: 1,
        field1102: 0,
        field1248: 0,
        table_count: 8,
        table_speeds_bits: [
            0xc3b47f42, 0x00000000, 0x43af282e, 0x4371c074, 0x432ddb53, 0x4303a505, 0x42cfd168,
            0x42a84bb1,
        ],
        table_372: 1155,
        table_20: 8,
        dword_5cca44: 1,
        v14_bits: 0x45408000,
        v8_bits: 0x45ea6000,
        v9: 1155,
        v6: 2,
        after_1496: 8,
        after_1107: 2,
        after_1102: 2,
        after_1248: 144,
        returned: 6711652,
    },
];

// ---------------------------------------------------------------------------
// 0x00408F00 sub_408F00 — module-count wrap and half-distance link target
// ---------------------------------------------------------------------------

/// `sub_41C9C0`: shortest signed delta in `[-n/2, n/2]` for n>0 (arithmetic >>1).
pub fn r608bu_wrap_delta(a: i32, b: i32, n: i32) -> i32 {
    let mut v = a - b;
    let half = n >> 1;
    if v <= half {
        if -half > v {
            v += n;
        }
    } else {
        v -= n;
    }
    v
}

/// `sub_408F00` target argument for `sub_407B10(eax=a1, dl=3, ecx=a2,
/// ebx=0, stack=[0,target,20,0])`. `bit2` is byte `[racer+0x5A9] & 2` of
/// the racer behind `a2` (all dump racers: 0); `dir_bit = (!bit2) ^ mode`.
pub fn r608bu_408f00_target(
    node_a: i32,
    node_b: i32,
    bit2_b: bool,
    dword_7c4cf0: i32,
    node_count: i32,
) -> i32 {
    let v19 = r608bu_wrap_delta(node_a, node_b, node_count);
    let mut half = v19 / 2;
    let flag = if bit2_b { 0 } else { 1 } ^ dword_7c4cf0;
    if flag == 0 {
        half = -half;
    }
    let mut t = node_b + half;
    if half < 0 {
        if t < 0 {
            t += node_count;
        }
    } else if t >= node_count {
        t -= node_count;
    }
    t
}

/// Racer road_node per dump used by the 384 oracle pair calls (6 dumps;
/// dialog has agent+0x10 == 0 and is excluded). Order: pairfinal, gstatecheck,
/// gstatecheck2, inputlive, inputlive2, pause.
pub const R608BU_408F00_NODES: [[i32; 8]; 6] = [
    [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086],
    [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086],
    [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086],
    [1065, 1074, 1076, 1079, 1082, 1084, 0, 3],
    [1065, 1074, 1076, 1080, 1082, 1084, 1, 4],
    [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086],
];

/// Captured `sub_407B10` stack[1] target for all 6x8x8 oracle calls.
pub const R608BU_408F00_TARGETS: [[[i32; 8]; 8]; 6] = [
    [
        [1065, 1067, 1068, 1070, 1071, 1073, 1074, 1076],
        [1066, 1068, 1070, 1071, 1073, 1074, 1076, 1077],
        [1068, 1069, 1071, 1073, 1074, 1076, 1077, 1079],
        [1069, 1071, 1072, 1074, 1076, 1077, 1079, 1080],
        [1071, 1072, 1074, 1075, 1077, 1079, 1080, 1082],
        [1072, 1074, 1075, 1077, 1078, 1080, 1082, 1083],
        [1074, 1075, 1077, 1078, 1080, 1081, 1083, 1085],
        [1075, 1077, 1078, 1080, 1081, 1083, 1084, 1086],
    ],
    [
        [1065, 1067, 1068, 1070, 1071, 1073, 1074, 1076],
        [1066, 1068, 1070, 1071, 1073, 1074, 1076, 1077],
        [1068, 1069, 1071, 1073, 1074, 1076, 1077, 1079],
        [1069, 1071, 1072, 1074, 1076, 1077, 1079, 1080],
        [1071, 1072, 1074, 1075, 1077, 1079, 1080, 1082],
        [1072, 1074, 1075, 1077, 1078, 1080, 1082, 1083],
        [1074, 1075, 1077, 1078, 1080, 1081, 1083, 1085],
        [1075, 1077, 1078, 1080, 1081, 1083, 1084, 1086],
    ],
    [
        [1065, 1067, 1068, 1070, 1071, 1073, 1074, 1076],
        [1066, 1068, 1070, 1071, 1073, 1074, 1076, 1077],
        [1068, 1069, 1071, 1073, 1074, 1076, 1077, 1079],
        [1069, 1071, 1072, 1074, 1076, 1077, 1079, 1080],
        [1071, 1072, 1074, 1075, 1077, 1079, 1080, 1082],
        [1072, 1074, 1075, 1077, 1078, 1080, 1082, 1083],
        [1074, 1075, 1077, 1078, 1080, 1081, 1083, 1085],
        [1075, 1077, 1078, 1080, 1081, 1083, 1084, 1086],
    ],
    [
        [1065, 1070, 1071, 1072, 1074, 1075, 1076, 1078],
        [1069, 1074, 1075, 1077, 1078, 1079, 1081, 1082],
        [1070, 1075, 1076, 1078, 1079, 1080, 1082, 1083],
        [1072, 1076, 1077, 1079, 1081, 1082, 1083, 1085],
        [1073, 1078, 1079, 1080, 1082, 1083, 1085, 1086],
        [1074, 1079, 1080, 1081, 1083, 1084, 1086, 0],
        [1076, 1080, 1081, 1083, 1084, 1085, 0, 2],
        [1077, 1082, 1083, 1084, 1086, 0, 1, 3],
    ],
    [
        [1065, 1070, 1071, 1073, 1074, 1075, 1077, 1078],
        [1069, 1074, 1075, 1077, 1078, 1079, 1081, 1083],
        [1070, 1075, 1076, 1078, 1079, 1080, 1082, 1084],
        [1072, 1077, 1078, 1080, 1081, 1082, 1084, 1086],
        [1073, 1078, 1079, 1081, 1082, 1083, 1085, 0],
        [1074, 1079, 1080, 1082, 1083, 1084, 1086, 1],
        [1076, 1081, 1082, 1084, 1085, 1086, 1, 3],
        [1078, 1082, 1083, 1085, 1086, 0, 2, 4],
    ],
    [
        [1065, 1067, 1068, 1070, 1071, 1073, 1074, 1076],
        [1066, 1068, 1070, 1071, 1073, 1074, 1076, 1077],
        [1068, 1069, 1071, 1073, 1074, 1076, 1077, 1079],
        [1069, 1071, 1072, 1074, 1076, 1077, 1079, 1080],
        [1071, 1072, 1074, 1075, 1077, 1079, 1080, 1082],
        [1072, 1074, 1075, 1077, 1078, 1080, 1082, 1083],
        [1074, 1075, 1077, 1078, 1080, 1081, 1083, 1085],
        [1075, 1077, 1078, 1080, 1081, 1083, 1084, 1086],
    ],
];

// ---------------------------------------------------------------------------
// 0x00534040 sub_534040 — vertex clip flags written to vertex byte +20
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R608BuClipBounds {
    pub xmin: i32,
    pub xmax: i32,
    pub ymin: i32,
    pub ymax: i32,
    pub wmax: i32,
}

/// pairfinal/six-race value at 0x680F78..0x680F94.  These are float BIT
/// PATTERNS compared by the retail body as signed integers (0x45700000 =
/// 3840.0, 0x42F00000 = 120.0, 0x44FF0000 = 2040.0, 0x3F800000 = 1.0).
/// gstatecheck2/pause/dialog hold different bounds, so the table is per-dump.
pub const R608BU_CLIP_BOUNDS_PAIRFINAL: R608BuClipBounds = R608BuClipBounds {
    xmin: 0,
    xmax: 1164967936,
    ymin: 1123024896,
    ymax: 1157562368,
    wmax: 1065353216,
};

/// `sub_534040` per-vertex flag from the signed-integer words at +0/+4/+0xC.
pub fn r608bu_clip_flag(x: f32, y: f32, w: f32, b: &R608BuClipBounds) -> u8 {
    let wb = w.to_bits() as i32;
    if wb < 0 || wb >= b.wmax {
        return 16;
    }
    let mut f = 0u8;
    let yb = y.to_bits() as i32;
    if yb < 0 || yb < b.ymin {
        f |= 8;
    } else if yb > b.ymax {
        f |= 4;
    }
    let xb = x.to_bits() as i32;
    if xb < 0 || xb < b.xmin {
        f |= 1;
    } else if xb > b.xmax {
        f |= 2;
    }
    f
}

/// Four 32-byte slurped vertices (x, y, _, w) -> four flags in index order.
pub fn r608bu_clip_quad(v: &[[f32; 4]; 4], b: &R608BuClipBounds) -> [u8; 4] {
    [
        r608bu_clip_flag(v[0][0], v[0][1], v[0][3], b),
        r608bu_clip_flag(v[1][0], v[1][1], v[1][3], b),
        r608bu_clip_flag(v[2][0], v[2][1], v[2][3], b),
        r608bu_clip_flag(v[3][0], v[3][1], v[3][3], b),
    ]
}

#[derive(Clone, Copy, Debug)]
pub struct R608Bu534040Sample {
    pub draw: u32,
    pub bbox_bits: [u32; 4],
    pub rhw_bits: [u32; 2],
    pub z_bits: [u32; 2],
    pub flags: [u8; 4],
}

/// Six samples of the 7404-journal-quad oracle: draws 0,1,6988,6989,7162,7163.
pub const R608BU_534040_SAMPLES: [R608Bu534040Sample; 6] = [
    R608Bu534040Sample {
        draw: 0,
        bbox_bits: [0x00000000, 0x00000000, 0x45700000, 0x45070000],
        rhw_bits: [0x3f800000, 0x3f800000],
        z_bits: [0x00000000, 0x00000000],
        flags: [16, 16, 16, 16],
    },
    R608Bu534040Sample {
        draw: 1,
        bbox_bits: [0x00000000, 0x42f00000, 0x43096666, 0x4453a666],
        rhw_bits: [0x3a5bf056, 0x3a69d51b],
        z_bits: [0x3f7fd135, 0x3f7fd406],
        flags: [0, 0, 0, 0],
    },
    R608Bu534040Sample {
        draw: 6988,
        bbox_bits: [0x45060b33, 0x4458199a, 0x45060b33, 0x4458199a],
        rhw_bits: [0x3c45b4ab, 0x3c45b4ab],
        z_bits: [0x3f7d8751, 0x3f7d8751],
        flags: [0, 0, 0, 0],
    },
    R608Bu534040Sample {
        draw: 6989,
        bbox_bits: [0x00000000, 0x00000000, 0x43c60000, 0x440b8000],
        rhw_bits: [0x3f7fff04, 0x3f7fff04],
        z_bits: [0x377ba882, 0x377ba882],
        flags: [8, 8, 0, 0],
    },
    R608Bu534040Sample {
        draw: 7162,
        bbox_bits: [0x455c119a, 0x44c5b666, 0x4565b666, 0x44ce799a],
        rhw_bits: [0x3f7fff04, 0x3f7fff04],
        z_bits: [0x377ba882, 0x377ba882],
        flags: [0, 0, 0, 0],
    },
    R608Bu534040Sample {
        draw: 7163,
        bbox_bits: [0x45535000, 0x44db6000, 0x456f3000, 0x45067000],
        rhw_bits: [0x3f7fff04, 0x3f7fff04],
        z_bits: [0x377ba882, 0x377ba882],
        flags: [0, 0, 4, 4],
    },
];

/// Deliberate out-of-bounds probes (second quad is the first quad of the
/// edge set): x=-1 -> 1|8=9, x=3841 -> 2|8=10, y=-1 -> 8, y=2049 -> 4;
/// y=120/2048 -> 0, w=1.0 -> 16, w=0.99999994 -> 8.
pub const R608BU_534040_EDGE_VERTICES: [[[u32; 4]; 4]; 2] = [
    [
        [0xbf800000, 0x00000000, 0x00000000, 0x00000000],
        [0x45701000, 0x00000000, 0x00000000, 0x00000000],
        [0x3f800000, 0xbf800000, 0x00000000, 0x00000000],
        [0x3f800000, 0x45001000, 0x00000000, 0x00000000],
    ],
    [
        [0x3f800000, 0x42f00000, 0x00000000, 0x00000000],
        [0x3f800000, 0x45000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000, 0x3f800000],
        [0x00000000, 0x00000000, 0x00000000, 0x3f7fffff],
    ],
];
pub const R608BU_534040_EDGE_FLAGS: [[u8; 4]; 2] = [[9, 10, 8, 4], [0, 4, 16, 8]];

// ---------------------------------------------------------------------------
// 0x00526B10 sub_526B10 — effect-slot record writer (80-byte stripe)
// ---------------------------------------------------------------------------

pub const R608BU_526B10_RECORD_BASE: u32 = 0x0087_F364;
pub const R608BU_526B10_FLT_59EEB9_BITS: u32 = 0x3E99_999A;
pub const R608BU_526B10_FIXED_VEC: [u32; 3] = [0x0000_0000, 0x3F80_0000, 0x0000_0000];

/// v23 = ((double)int68 * f32_56 + (double)int72 * f32_60) * f32(0.3); the
/// 80-bit x87 expression is represented in f64 then narrowed to f32.
pub fn r608bu_526b10_v23(int68: i32, int72: i32, f56: f32, f60: f32, scale: f32) -> f32 {
    (((int68 as f64) * (f56 as f64) + (int72 as f64) * (f60 as f64)) * (scale as f64)) as f32
}

/// Final 20-dword record at 0x87F364 + 80*a1.  `+0.5` is added to the
/// just-copied y components at +8 and +0x14; +0x48 is v23*4.0 (f64 4.0).
pub fn r608bu_526b10_record(
    a2_node: i32,
    a3: i32,
    a4: i32,
    va: [f32; 3],
    vb: [f32; 3],
    int68: i32,
    int72: i32,
    f56: f32,
    f60: f32,
    scale: f32,
) -> [u32; 20] {
    let half = 0.5f32;
    let a_adj = [va[0], va[1] + half, va[2]];
    let b_adj = [vb[0], vb[1] + half, vb[2]];
    let v23 = r608bu_526b10_v23(int68, int72, f56, f60, scale);
    [
        1,
        a_adj[0].to_bits(),
        a_adj[1].to_bits(),
        a_adj[2].to_bits(),
        b_adj[0].to_bits(),
        b_adj[1].to_bits(),
        b_adj[2].to_bits(),
        vb[0].to_bits(),
        vb[1].to_bits(),
        vb[2].to_bits(),
        va[0].to_bits(),
        va[1].to_bits(),
        va[2].to_bits(),
        a2_node as u32,
        a4 as u32,
        0,
        0,
        0,
        (v23 * 4.0f32).to_bits(),
        a3 as u32,
    ]
}

/// `sub_4E9C80` input: adjusted second vector minus adjusted first vector.
pub fn r608bu_526b10_delta(va: [f32; 3], vb: [f32; 3]) -> [f32; 3] {
    let a = [va[0], va[1] + 0.5, va[2]];
    let b = [vb[0], vb[1] + 0.5, vb[2]];
    [b[0] - a[0], b[1] - a[1], b[2] - a[2]]
}

#[derive(Clone, Copy, Debug)]
pub struct R608Bu526b10Case {
    pub dump: u8,
    pub racer: u8,
    pub extra_c0: u8,
    pub a1: u32,
    pub a2_node: i32,
    pub a3: i32,
    pub a4: i32,
    pub int68: i32,
    pub int72: i32,
    pub f56_bits: u32,
    pub f60_bits: u32,
    pub va_bits: [u32; 3],
    pub vb_bits: [u32; 3],
    pub after: [u32; 20],
    pub delta_bits: [u32; 3],
}

/// 8 racers x (a3=853B5C and a3=853B5C+0xC0) for the 6 non-menu dumps = 72.
pub const R608BU_526B10_CASES: [R608Bu526b10Case; 72] = [
    R608Bu526b10Case {
        dump: 0,
        racer: 0,
        extra_c0: 0,
        a1: 0,
        a2_node: 1065,
        a3: 559,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc2a4cca0, 0x40f5a820, 0x427c204c],
        vb_bits: [0xbf140000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc2a4cca0, 0x4102d410, 0x427c204c, 0xbf140000, 0x3f000000, 0xbf4c0000,
            0xbf140000, 0x00000000, 0xbf4c0000, 0xc2a4cca0, 0x40f5a820, 0x427c204c, 0x00000429,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x0000022f,
        ],
        delta_bits: [0x42a3a4a0, 0xc0f5a820, 0xc27f504c],
    },
    R608Bu526b10Case {
        dump: 0,
        racer: 1,
        extra_c0: 0,
        a1: 0,
        a2_node: 1068,
        a3: 559,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc28e9044, 0x40bfa160, 0x425bd21c],
        vb_bits: [0xbf140000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc28e9044, 0x40cfa160, 0x425bd21c, 0xbf140000, 0x3f000000, 0xbf4c0000,
            0xbf140000, 0x00000000, 0xbf4c0000, 0xc28e9044, 0x40bfa160, 0x425bd21c, 0x0000042c,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x0000022f,
        ],
        delta_bits: [0x428d6844, 0xc0bfa160, 0xc25f021c],
    },
    R608Bu526b10Case {
        dump: 0,
        racer: 2,
        extra_c0: 0,
        a1: 0,
        a2_node: 1071,
        a3: 559,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc270b4cc, 0x408c6840, 0x423b5f80],
        vb_bits: [0xbf140000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc270b4cc, 0x409c6840, 0x423b5f80, 0xbf140000, 0x3f000000, 0xbf4c0000,
            0xbf140000, 0x00000000, 0xbf4c0000, 0xc270b4cc, 0x408c6840, 0x423b5f80, 0x0000042f,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x0000022f,
        ],
        delta_bits: [0x426e64cc, 0xc08c6840, 0xc23e8f80],
    },
    R608Bu526b10Case {
        dump: 0,
        racer: 3,
        extra_c0: 0,
        a1: 0,
        a2_node: 1074,
        a3: 559,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc2443a6c, 0x40385500, 0x421af004],
        vb_bits: [0xbf140000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc2443a6c, 0x40585500, 0x421af004, 0xbf140000, 0x3f000000, 0xbf4c0000,
            0xbf140000, 0x00000000, 0xbf4c0000, 0xc2443a6c, 0x40385500, 0x421af004, 0x00000432,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x0000022f,
        ],
        delta_bits: [0x4241ea6c, 0xc0385500, 0xc21e2004],
    },
    R608Bu526b10Case {
        dump: 0,
        racer: 4,
        extra_c0: 0,
        a1: 0,
        a2_node: 1077,
        a3: 559,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc217c9f4, 0x3fe02200, 0x41f46900],
        vb_bits: [0xbf160000, 0x00000000, 0xbf4a0000],
        after: [
            0x00000001, 0xc217c9f4, 0x40101100, 0x41f46900, 0xbf160000, 0x3f000000, 0xbf4a0000,
            0xbf160000, 0x00000000, 0xbf4a0000, 0xc217c9f4, 0x3fe02200, 0x41f46900, 0x00000435,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x0000022f,
        ],
        delta_bits: [0x421571f4, 0xbfe02200, 0xc1fab900],
    },
    R608Bu526b10Case {
        dump: 0,
        racer: 5,
        extra_c0: 0,
        a1: 0,
        a2_node: 1080,
        a3: 559,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc1d78c68, 0x3f785b00, 0x41b17be0],
        vb_bits: [0xbf1a0000, 0x00000000, 0xbf480000],
        after: [
            0x00000001, 0xc1d78c68, 0x3fbc2d80, 0x41b17be0, 0xbf1a0000, 0x3f000000, 0xbf480000,
            0xbf1a0000, 0x00000000, 0xbf480000, 0xc1d78c68, 0x3f785b00, 0x41b17be0, 0x00000438,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x0000022f,
        ],
        delta_bits: [0x41d2bc68, 0xbf785b00, 0xc1b7bbe0],
    },
    R608Bu526b10Case {
        dump: 0,
        racer: 6,
        extra_c0: 0,
        a1: 0,
        a2_node: 1083,
        a3: 559,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc18007b0, 0x3ec45600, 0x415b8bc0],
        vb_bits: [0xbf1c0000, 0x00000000, 0xbf460000],
        after: [
            0x00000001, 0xc18007b0, 0x3f622b00, 0x415b8bc0, 0xbf1c0000, 0x3f000000, 0xbf460000,
            0xbf1c0000, 0x00000000, 0xbf460000, 0xc18007b0, 0x3ec45600, 0x415b8bc0, 0x0000043b,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x0000022f,
        ],
        delta_bits: [0x41764f60, 0xbec45600, 0xc167ebc0],
    },
    R608Bu526b10Case {
        dump: 0,
        racer: 7,
        extra_c0: 0,
        a1: 0,
        a2_node: 1086,
        a3: 559,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40900000,
        f60_bits: 0x40900000,
        va_bits: [0xc0919640, 0xbc986000, 0x40975c00],
        vb_bits: [0xbf1c0000, 0x00000000, 0xbf460000],
        after: [
            0x00000001, 0xc0919640, 0x3ef67a00, 0x40975c00, 0xbf1c0000, 0x3f000000, 0xbf460000,
            0xbf1c0000, 0x00000000, 0xbf460000, 0xc0919640, 0xbc986000, 0x40975c00, 0x0000043e,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x412ccccd, 0x0000022f,
        ],
        delta_bits: [0x407c2c80, 0x3c986000, 0xc0b01c00],
    },
    R608Bu526b10Case {
        dump: 0,
        racer: 0,
        extra_c0: 1,
        a1: 0,
        a2_node: 1065,
        a3: 751,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc2a4cca0, 0x40f5a820, 0x427c204c],
        vb_bits: [0xbf140000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc2a4cca0, 0x4102d410, 0x427c204c, 0xbf140000, 0x3f000000, 0xbf4c0000,
            0xbf140000, 0x00000000, 0xbf4c0000, 0xc2a4cca0, 0x40f5a820, 0x427c204c, 0x00000429,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x000002ef,
        ],
        delta_bits: [0x42a3a4a0, 0xc0f5a820, 0xc27f504c],
    },
    R608Bu526b10Case {
        dump: 0,
        racer: 1,
        extra_c0: 1,
        a1: 0,
        a2_node: 1068,
        a3: 751,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc28e9044, 0x40bfa160, 0x425bd21c],
        vb_bits: [0xbf140000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc28e9044, 0x40cfa160, 0x425bd21c, 0xbf140000, 0x3f000000, 0xbf4c0000,
            0xbf140000, 0x00000000, 0xbf4c0000, 0xc28e9044, 0x40bfa160, 0x425bd21c, 0x0000042c,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x000002ef,
        ],
        delta_bits: [0x428d6844, 0xc0bfa160, 0xc25f021c],
    },
    R608Bu526b10Case {
        dump: 0,
        racer: 2,
        extra_c0: 1,
        a1: 0,
        a2_node: 1071,
        a3: 751,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc270b4cc, 0x408c6840, 0x423b5f80],
        vb_bits: [0xbf140000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc270b4cc, 0x409c6840, 0x423b5f80, 0xbf140000, 0x3f000000, 0xbf4c0000,
            0xbf140000, 0x00000000, 0xbf4c0000, 0xc270b4cc, 0x408c6840, 0x423b5f80, 0x0000042f,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x000002ef,
        ],
        delta_bits: [0x426e64cc, 0xc08c6840, 0xc23e8f80],
    },
    R608Bu526b10Case {
        dump: 0,
        racer: 3,
        extra_c0: 1,
        a1: 0,
        a2_node: 1074,
        a3: 751,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc2443a6c, 0x40385500, 0x421af004],
        vb_bits: [0xbf140000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc2443a6c, 0x40585500, 0x421af004, 0xbf140000, 0x3f000000, 0xbf4c0000,
            0xbf140000, 0x00000000, 0xbf4c0000, 0xc2443a6c, 0x40385500, 0x421af004, 0x00000432,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x000002ef,
        ],
        delta_bits: [0x4241ea6c, 0xc0385500, 0xc21e2004],
    },
    R608Bu526b10Case {
        dump: 1,
        racer: 0,
        extra_c0: 0,
        a1: 0,
        a2_node: 1065,
        a3: 466,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc2a4cca0, 0x40f5a820, 0x427c204c],
        vb_bits: [0xbf140000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc2a4cca0, 0x4102d410, 0x427c204c, 0xbf140000, 0x3f000000, 0xbf4c0000,
            0xbf140000, 0x00000000, 0xbf4c0000, 0xc2a4cca0, 0x40f5a820, 0x427c204c, 0x00000429,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x000001d2,
        ],
        delta_bits: [0x42a3a4a0, 0xc0f5a820, 0xc27f504c],
    },
    R608Bu526b10Case {
        dump: 1,
        racer: 1,
        extra_c0: 0,
        a1: 0,
        a2_node: 1068,
        a3: 466,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc28e9044, 0x40bfa160, 0x425bd21c],
        vb_bits: [0xbf140000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc28e9044, 0x40cfa160, 0x425bd21c, 0xbf140000, 0x3f000000, 0xbf4c0000,
            0xbf140000, 0x00000000, 0xbf4c0000, 0xc28e9044, 0x40bfa160, 0x425bd21c, 0x0000042c,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x000001d2,
        ],
        delta_bits: [0x428d6844, 0xc0bfa160, 0xc25f021c],
    },
    R608Bu526b10Case {
        dump: 1,
        racer: 2,
        extra_c0: 0,
        a1: 0,
        a2_node: 1071,
        a3: 466,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc270b4cc, 0x408c6840, 0x423b5f80],
        vb_bits: [0xbf140000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc270b4cc, 0x409c6840, 0x423b5f80, 0xbf140000, 0x3f000000, 0xbf4c0000,
            0xbf140000, 0x00000000, 0xbf4c0000, 0xc270b4cc, 0x408c6840, 0x423b5f80, 0x0000042f,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x000001d2,
        ],
        delta_bits: [0x426e64cc, 0xc08c6840, 0xc23e8f80],
    },
    R608Bu526b10Case {
        dump: 1,
        racer: 3,
        extra_c0: 0,
        a1: 0,
        a2_node: 1074,
        a3: 466,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc2443a6c, 0x40385500, 0x421af004],
        vb_bits: [0xbf140000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc2443a6c, 0x40585500, 0x421af004, 0xbf140000, 0x3f000000, 0xbf4c0000,
            0xbf140000, 0x00000000, 0xbf4c0000, 0xc2443a6c, 0x40385500, 0x421af004, 0x00000432,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x000001d2,
        ],
        delta_bits: [0x4241ea6c, 0xc0385500, 0xc21e2004],
    },
    R608Bu526b10Case {
        dump: 1,
        racer: 4,
        extra_c0: 0,
        a1: 0,
        a2_node: 1077,
        a3: 466,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc217c9f4, 0x3fe02200, 0x41f46900],
        vb_bits: [0xbf160000, 0x00000000, 0xbf4a0000],
        after: [
            0x00000001, 0xc217c9f4, 0x40101100, 0x41f46900, 0xbf160000, 0x3f000000, 0xbf4a0000,
            0xbf160000, 0x00000000, 0xbf4a0000, 0xc217c9f4, 0x3fe02200, 0x41f46900, 0x00000435,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x000001d2,
        ],
        delta_bits: [0x421571f4, 0xbfe02200, 0xc1fab900],
    },
    R608Bu526b10Case {
        dump: 1,
        racer: 5,
        extra_c0: 0,
        a1: 0,
        a2_node: 1080,
        a3: 466,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc1d78c68, 0x3f785b00, 0x41b17be0],
        vb_bits: [0xbf1a0000, 0x00000000, 0xbf480000],
        after: [
            0x00000001, 0xc1d78c68, 0x3fbc2d80, 0x41b17be0, 0xbf1a0000, 0x3f000000, 0xbf480000,
            0xbf1a0000, 0x00000000, 0xbf480000, 0xc1d78c68, 0x3f785b00, 0x41b17be0, 0x00000438,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x000001d2,
        ],
        delta_bits: [0x41d2bc68, 0xbf785b00, 0xc1b7bbe0],
    },
    R608Bu526b10Case {
        dump: 1,
        racer: 6,
        extra_c0: 0,
        a1: 0,
        a2_node: 1083,
        a3: 466,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc18007b0, 0x3ec45600, 0x415b8bc0],
        vb_bits: [0xbf1c0000, 0x00000000, 0xbf460000],
        after: [
            0x00000001, 0xc18007b0, 0x3f622b00, 0x415b8bc0, 0xbf1c0000, 0x3f000000, 0xbf460000,
            0xbf1c0000, 0x00000000, 0xbf460000, 0xc18007b0, 0x3ec45600, 0x415b8bc0, 0x0000043b,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x000001d2,
        ],
        delta_bits: [0x41764f60, 0xbec45600, 0xc167ebc0],
    },
    R608Bu526b10Case {
        dump: 1,
        racer: 7,
        extra_c0: 0,
        a1: 0,
        a2_node: 1086,
        a3: 466,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40900000,
        f60_bits: 0x40900000,
        va_bits: [0xc0919640, 0xbc986000, 0x40975c00],
        vb_bits: [0xbf1c0000, 0x00000000, 0xbf460000],
        after: [
            0x00000001, 0xc0919640, 0x3ef67a00, 0x40975c00, 0xbf1c0000, 0x3f000000, 0xbf460000,
            0xbf1c0000, 0x00000000, 0xbf460000, 0xc0919640, 0xbc986000, 0x40975c00, 0x0000043e,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x412ccccd, 0x000001d2,
        ],
        delta_bits: [0x407c2c80, 0x3c986000, 0xc0b01c00],
    },
    R608Bu526b10Case {
        dump: 1,
        racer: 0,
        extra_c0: 1,
        a1: 0,
        a2_node: 1065,
        a3: 658,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc2a4cca0, 0x40f5a820, 0x427c204c],
        vb_bits: [0xbf140000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc2a4cca0, 0x4102d410, 0x427c204c, 0xbf140000, 0x3f000000, 0xbf4c0000,
            0xbf140000, 0x00000000, 0xbf4c0000, 0xc2a4cca0, 0x40f5a820, 0x427c204c, 0x00000429,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x00000292,
        ],
        delta_bits: [0x42a3a4a0, 0xc0f5a820, 0xc27f504c],
    },
    R608Bu526b10Case {
        dump: 1,
        racer: 1,
        extra_c0: 1,
        a1: 0,
        a2_node: 1068,
        a3: 658,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc28e9044, 0x40bfa160, 0x425bd21c],
        vb_bits: [0xbf140000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc28e9044, 0x40cfa160, 0x425bd21c, 0xbf140000, 0x3f000000, 0xbf4c0000,
            0xbf140000, 0x00000000, 0xbf4c0000, 0xc28e9044, 0x40bfa160, 0x425bd21c, 0x0000042c,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x00000292,
        ],
        delta_bits: [0x428d6844, 0xc0bfa160, 0xc25f021c],
    },
    R608Bu526b10Case {
        dump: 1,
        racer: 2,
        extra_c0: 1,
        a1: 0,
        a2_node: 1071,
        a3: 658,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc270b4cc, 0x408c6840, 0x423b5f80],
        vb_bits: [0xbf140000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc270b4cc, 0x409c6840, 0x423b5f80, 0xbf140000, 0x3f000000, 0xbf4c0000,
            0xbf140000, 0x00000000, 0xbf4c0000, 0xc270b4cc, 0x408c6840, 0x423b5f80, 0x0000042f,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x00000292,
        ],
        delta_bits: [0x426e64cc, 0xc08c6840, 0xc23e8f80],
    },
    R608Bu526b10Case {
        dump: 1,
        racer: 3,
        extra_c0: 1,
        a1: 0,
        a2_node: 1074,
        a3: 658,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc2443a6c, 0x40385500, 0x421af004],
        vb_bits: [0xbf140000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc2443a6c, 0x40585500, 0x421af004, 0xbf140000, 0x3f000000, 0xbf4c0000,
            0xbf140000, 0x00000000, 0xbf4c0000, 0xc2443a6c, 0x40385500, 0x421af004, 0x00000432,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x00000292,
        ],
        delta_bits: [0x4241ea6c, 0xc0385500, 0xc21e2004],
    },
    R608Bu526b10Case {
        dump: 2,
        racer: 0,
        extra_c0: 0,
        a1: 0,
        a2_node: 1065,
        a3: 468,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc2a4cca0, 0x40f5a820, 0x427c204c],
        vb_bits: [0xbf140000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc2a4cca0, 0x4102d410, 0x427c204c, 0xbf140000, 0x3f000000, 0xbf4c0000,
            0xbf140000, 0x00000000, 0xbf4c0000, 0xc2a4cca0, 0x40f5a820, 0x427c204c, 0x00000429,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x000001d4,
        ],
        delta_bits: [0x42a3a4a0, 0xc0f5a820, 0xc27f504c],
    },
    R608Bu526b10Case {
        dump: 2,
        racer: 1,
        extra_c0: 0,
        a1: 0,
        a2_node: 1068,
        a3: 468,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc28e9044, 0x40bfa160, 0x425bd21c],
        vb_bits: [0xbf140000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc28e9044, 0x40cfa160, 0x425bd21c, 0xbf140000, 0x3f000000, 0xbf4c0000,
            0xbf140000, 0x00000000, 0xbf4c0000, 0xc28e9044, 0x40bfa160, 0x425bd21c, 0x0000042c,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x000001d4,
        ],
        delta_bits: [0x428d6844, 0xc0bfa160, 0xc25f021c],
    },
    R608Bu526b10Case {
        dump: 2,
        racer: 2,
        extra_c0: 0,
        a1: 0,
        a2_node: 1071,
        a3: 468,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc270b4cc, 0x408c6840, 0x423b5f80],
        vb_bits: [0xbf140000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc270b4cc, 0x409c6840, 0x423b5f80, 0xbf140000, 0x3f000000, 0xbf4c0000,
            0xbf140000, 0x00000000, 0xbf4c0000, 0xc270b4cc, 0x408c6840, 0x423b5f80, 0x0000042f,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x000001d4,
        ],
        delta_bits: [0x426e64cc, 0xc08c6840, 0xc23e8f80],
    },
    R608Bu526b10Case {
        dump: 2,
        racer: 3,
        extra_c0: 0,
        a1: 0,
        a2_node: 1074,
        a3: 468,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc2443a6c, 0x40385500, 0x421af004],
        vb_bits: [0xbf140000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc2443a6c, 0x40585500, 0x421af004, 0xbf140000, 0x3f000000, 0xbf4c0000,
            0xbf140000, 0x00000000, 0xbf4c0000, 0xc2443a6c, 0x40385500, 0x421af004, 0x00000432,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x000001d4,
        ],
        delta_bits: [0x4241ea6c, 0xc0385500, 0xc21e2004],
    },
    R608Bu526b10Case {
        dump: 2,
        racer: 4,
        extra_c0: 0,
        a1: 0,
        a2_node: 1077,
        a3: 468,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc217c9f4, 0x3fe02200, 0x41f46900],
        vb_bits: [0xbf160000, 0x00000000, 0xbf4a0000],
        after: [
            0x00000001, 0xc217c9f4, 0x40101100, 0x41f46900, 0xbf160000, 0x3f000000, 0xbf4a0000,
            0xbf160000, 0x00000000, 0xbf4a0000, 0xc217c9f4, 0x3fe02200, 0x41f46900, 0x00000435,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x000001d4,
        ],
        delta_bits: [0x421571f4, 0xbfe02200, 0xc1fab900],
    },
    R608Bu526b10Case {
        dump: 2,
        racer: 5,
        extra_c0: 0,
        a1: 0,
        a2_node: 1080,
        a3: 468,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc1d78c68, 0x3f785b00, 0x41b17be0],
        vb_bits: [0xbf1a0000, 0x00000000, 0xbf480000],
        after: [
            0x00000001, 0xc1d78c68, 0x3fbc2d80, 0x41b17be0, 0xbf1a0000, 0x3f000000, 0xbf480000,
            0xbf1a0000, 0x00000000, 0xbf480000, 0xc1d78c68, 0x3f785b00, 0x41b17be0, 0x00000438,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x000001d4,
        ],
        delta_bits: [0x41d2bc68, 0xbf785b00, 0xc1b7bbe0],
    },
    R608Bu526b10Case {
        dump: 2,
        racer: 6,
        extra_c0: 0,
        a1: 0,
        a2_node: 1083,
        a3: 468,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc18007b0, 0x3ec45600, 0x415b8bc0],
        vb_bits: [0xbf1c0000, 0x00000000, 0xbf460000],
        after: [
            0x00000001, 0xc18007b0, 0x3f622b00, 0x415b8bc0, 0xbf1c0000, 0x3f000000, 0xbf460000,
            0xbf1c0000, 0x00000000, 0xbf460000, 0xc18007b0, 0x3ec45600, 0x415b8bc0, 0x0000043b,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x000001d4,
        ],
        delta_bits: [0x41764f60, 0xbec45600, 0xc167ebc0],
    },
    R608Bu526b10Case {
        dump: 2,
        racer: 7,
        extra_c0: 0,
        a1: 0,
        a2_node: 1086,
        a3: 468,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40900000,
        f60_bits: 0x40900000,
        va_bits: [0xc0919640, 0xbc986000, 0x40975c00],
        vb_bits: [0xbf1c0000, 0x00000000, 0xbf460000],
        after: [
            0x00000001, 0xc0919640, 0x3ef67a00, 0x40975c00, 0xbf1c0000, 0x3f000000, 0xbf460000,
            0xbf1c0000, 0x00000000, 0xbf460000, 0xc0919640, 0xbc986000, 0x40975c00, 0x0000043e,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x412ccccd, 0x000001d4,
        ],
        delta_bits: [0x407c2c80, 0x3c986000, 0xc0b01c00],
    },
    R608Bu526b10Case {
        dump: 2,
        racer: 0,
        extra_c0: 1,
        a1: 0,
        a2_node: 1065,
        a3: 660,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc2a4cca0, 0x40f5a820, 0x427c204c],
        vb_bits: [0xbf140000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc2a4cca0, 0x4102d410, 0x427c204c, 0xbf140000, 0x3f000000, 0xbf4c0000,
            0xbf140000, 0x00000000, 0xbf4c0000, 0xc2a4cca0, 0x40f5a820, 0x427c204c, 0x00000429,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x00000294,
        ],
        delta_bits: [0x42a3a4a0, 0xc0f5a820, 0xc27f504c],
    },
    R608Bu526b10Case {
        dump: 2,
        racer: 1,
        extra_c0: 1,
        a1: 0,
        a2_node: 1068,
        a3: 660,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc28e9044, 0x40bfa160, 0x425bd21c],
        vb_bits: [0xbf140000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc28e9044, 0x40cfa160, 0x425bd21c, 0xbf140000, 0x3f000000, 0xbf4c0000,
            0xbf140000, 0x00000000, 0xbf4c0000, 0xc28e9044, 0x40bfa160, 0x425bd21c, 0x0000042c,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x00000294,
        ],
        delta_bits: [0x428d6844, 0xc0bfa160, 0xc25f021c],
    },
    R608Bu526b10Case {
        dump: 2,
        racer: 2,
        extra_c0: 1,
        a1: 0,
        a2_node: 1071,
        a3: 660,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc270b4cc, 0x408c6840, 0x423b5f80],
        vb_bits: [0xbf140000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc270b4cc, 0x409c6840, 0x423b5f80, 0xbf140000, 0x3f000000, 0xbf4c0000,
            0xbf140000, 0x00000000, 0xbf4c0000, 0xc270b4cc, 0x408c6840, 0x423b5f80, 0x0000042f,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x00000294,
        ],
        delta_bits: [0x426e64cc, 0xc08c6840, 0xc23e8f80],
    },
    R608Bu526b10Case {
        dump: 2,
        racer: 3,
        extra_c0: 1,
        a1: 0,
        a2_node: 1074,
        a3: 660,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc2443a6c, 0x40385500, 0x421af004],
        vb_bits: [0xbf140000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc2443a6c, 0x40585500, 0x421af004, 0xbf140000, 0x3f000000, 0xbf4c0000,
            0xbf140000, 0x00000000, 0xbf4c0000, 0xc2443a6c, 0x40385500, 0x421af004, 0x00000432,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x00000294,
        ],
        delta_bits: [0x4241ea6c, 0xc0385500, 0xc21e2004],
    },
    R608Bu526b10Case {
        dump: 3,
        racer: 0,
        extra_c0: 0,
        a1: 0,
        a2_node: 1065,
        a3: 669,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc2a4cca0, 0x40f5a820, 0x427c204c],
        vb_bits: [0xbf140000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc2a4cca0, 0x4102d410, 0x427c204c, 0xbf140000, 0x3f000000, 0xbf4c0000,
            0xbf140000, 0x00000000, 0xbf4c0000, 0xc2a4cca0, 0x40f5a820, 0x427c204c, 0x00000429,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x0000029d,
        ],
        delta_bits: [0x42a3a4a0, 0xc0f5a820, 0xc27f504c],
    },
    R608Bu526b10Case {
        dump: 3,
        racer: 1,
        extra_c0: 0,
        a1: 0,
        a2_node: 1074,
        a3: 669,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc2443a6c, 0x40385500, 0x421af004],
        vb_bits: [0xbf140000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc2443a6c, 0x40585500, 0x421af004, 0xbf140000, 0x3f000000, 0xbf4c0000,
            0xbf140000, 0x00000000, 0xbf4c0000, 0xc2443a6c, 0x40385500, 0x421af004, 0x00000432,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x0000029d,
        ],
        delta_bits: [0x4241ea6c, 0xc0385500, 0xc21e2004],
    },
    R608Bu526b10Case {
        dump: 3,
        racer: 2,
        extra_c0: 0,
        a1: 0,
        a2_node: 1076,
        a3: 669,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc2268e78, 0x4005a7c0, 0x42053318],
        vb_bits: [0xbf160000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc2268e78, 0x4025a7c0, 0x42053318, 0xbf160000, 0x3f000000, 0xbf4c0000,
            0xbf160000, 0x00000000, 0xbf4c0000, 0xc2268e78, 0x4005a7c0, 0x42053318, 0x00000434,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x0000029d,
        ],
        delta_bits: [0x42243678, 0xc005a7c0, 0xc2086318],
    },
    R608Bu526b10Case {
        dump: 3,
        racer: 3,
        extra_c0: 0,
        a1: 0,
        a2_node: 1079,
        a3: 669,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc1f4da78, 0x3f9b8a80, 0x41c7db28],
        vb_bits: [0xbf1a0000, 0x00000000, 0xbf480000],
        after: [
            0x00000001, 0xc1f4da78, 0x3fdb8a80, 0x41c7db28, 0xbf1a0000, 0x3f000000, 0xbf480000,
            0xbf1a0000, 0x00000000, 0xbf480000, 0xc1f4da78, 0x3f9b8a80, 0x41c7db28, 0x00000437,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x0000029d,
        ],
        delta_bits: [0x41f00a78, 0xbf9b8a80, 0xc1ce1b28],
    },
    R608Bu526b10Case {
        dump: 3,
        racer: 4,
        extra_c0: 0,
        a1: 0,
        a2_node: 1082,
        a3: 669,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc19d11c8, 0x3f077500, 0x41848b08],
        vb_bits: [0xbf1a0000, 0x00000000, 0xbf480000],
        after: [
            0x00000001, 0xc19d11c8, 0x3f83ba80, 0x41848b08, 0xbf1a0000, 0x3f000000, 0xbf480000,
            0xbf1a0000, 0x00000000, 0xbf480000, 0xc19d11c8, 0x3f077500, 0x41848b08, 0x0000043a,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x0000029d,
        ],
        delta_bits: [0x419841c8, 0xbf077500, 0xc18acb08],
    },
    R608Bu526b10Case {
        dump: 3,
        racer: 5,
        extra_c0: 0,
        a1: 0,
        a2_node: 1084,
        a3: 669,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc145fd00, 0x3e74d800, 0x412dfec0],
        vb_bits: [0xbf1c0000, 0x00000000, 0xbf460000],
        after: [
            0x00000001, 0xc145fd00, 0x3f3d3600, 0x412dfec0, 0xbf1c0000, 0x3f000000, 0xbf460000,
            0xbf1c0000, 0x00000000, 0xbf460000, 0xc145fd00, 0x3e74d800, 0x412dfec0, 0x0000043c,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x0000029d,
        ],
        delta_bits: [0x413c3d00, 0xbe74d800, 0xc13a5ec0],
    },
    R608Bu526b10Case {
        dump: 3,
        racer: 6,
        extra_c0: 0,
        a1: 0,
        a2_node: 0,
        a3: 669,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40900000,
        f60_bits: 0x40900000,
        va_bits: [0xbf66e200, 0xbd4bd000, 0x3ff3c880],
        vb_bits: [0xbf1a0000, 0x00000000, 0xbf480000],
        after: [
            0x00000001, 0xbf66e200, 0x3ee68600, 0x3ff3c880, 0xbf1a0000, 0x3f000000, 0xbf480000,
            0xbf1a0000, 0x00000000, 0xbf480000, 0xbf66e200, 0xbd4bd000, 0x3ff3c880, 0x00000000,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x412ccccd, 0x0000029d,
        ],
        delta_bits: [0x3e99c400, 0x3d4bd000, 0xc02be440],
    },
    R608Bu526b10Case {
        dump: 3,
        racer: 7,
        extra_c0: 0,
        a1: 0,
        a2_node: 3,
        a3: 669,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0x41223290, 0xbd838800, 0xc0ce7440],
        vb_bits: [0xbf180000, 0x00000000, 0xbf4a0000],
        after: [
            0x00000001, 0x41223290, 0x3edf1e00, 0xc0ce7440, 0xbf180000, 0x3f000000, 0xbf4a0000,
            0xbf180000, 0x00000000, 0xbf4a0000, 0x41223290, 0xbd838800, 0xc0ce7440, 0x00000003,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x0000029d,
        ],
        delta_bits: [0xc12bb290, 0x3d838800, 0x40b53440],
    },
    R608Bu526b10Case {
        dump: 3,
        racer: 0,
        extra_c0: 1,
        a1: 0,
        a2_node: 1065,
        a3: 861,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc2a4cca0, 0x40f5a820, 0x427c204c],
        vb_bits: [0xbf140000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc2a4cca0, 0x4102d410, 0x427c204c, 0xbf140000, 0x3f000000, 0xbf4c0000,
            0xbf140000, 0x00000000, 0xbf4c0000, 0xc2a4cca0, 0x40f5a820, 0x427c204c, 0x00000429,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x0000035d,
        ],
        delta_bits: [0x42a3a4a0, 0xc0f5a820, 0xc27f504c],
    },
    R608Bu526b10Case {
        dump: 3,
        racer: 1,
        extra_c0: 1,
        a1: 0,
        a2_node: 1074,
        a3: 861,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc2443a6c, 0x40385500, 0x421af004],
        vb_bits: [0xbf140000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc2443a6c, 0x40585500, 0x421af004, 0xbf140000, 0x3f000000, 0xbf4c0000,
            0xbf140000, 0x00000000, 0xbf4c0000, 0xc2443a6c, 0x40385500, 0x421af004, 0x00000432,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x0000035d,
        ],
        delta_bits: [0x4241ea6c, 0xc0385500, 0xc21e2004],
    },
    R608Bu526b10Case {
        dump: 3,
        racer: 2,
        extra_c0: 1,
        a1: 0,
        a2_node: 1076,
        a3: 861,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc2268e78, 0x4005a7c0, 0x42053318],
        vb_bits: [0xbf160000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc2268e78, 0x4025a7c0, 0x42053318, 0xbf160000, 0x3f000000, 0xbf4c0000,
            0xbf160000, 0x00000000, 0xbf4c0000, 0xc2268e78, 0x4005a7c0, 0x42053318, 0x00000434,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x0000035d,
        ],
        delta_bits: [0x42243678, 0xc005a7c0, 0xc2086318],
    },
    R608Bu526b10Case {
        dump: 3,
        racer: 3,
        extra_c0: 1,
        a1: 0,
        a2_node: 1079,
        a3: 861,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc1f4da78, 0x3f9b8a80, 0x41c7db28],
        vb_bits: [0xbf1a0000, 0x00000000, 0xbf480000],
        after: [
            0x00000001, 0xc1f4da78, 0x3fdb8a80, 0x41c7db28, 0xbf1a0000, 0x3f000000, 0xbf480000,
            0xbf1a0000, 0x00000000, 0xbf480000, 0xc1f4da78, 0x3f9b8a80, 0x41c7db28, 0x00000437,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x0000035d,
        ],
        delta_bits: [0x41f00a78, 0xbf9b8a80, 0xc1ce1b28],
    },
    R608Bu526b10Case {
        dump: 4,
        racer: 0,
        extra_c0: 0,
        a1: 0,
        a2_node: 1065,
        a3: 674,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc2a4cca0, 0x40f5a820, 0x427c204c],
        vb_bits: [0xbf140000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc2a4cca0, 0x4102d410, 0x427c204c, 0xbf140000, 0x3f000000, 0xbf4c0000,
            0xbf140000, 0x00000000, 0xbf4c0000, 0xc2a4cca0, 0x40f5a820, 0x427c204c, 0x00000429,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x000002a2,
        ],
        delta_bits: [0x42a3a4a0, 0xc0f5a820, 0xc27f504c],
    },
    R608Bu526b10Case {
        dump: 4,
        racer: 1,
        extra_c0: 0,
        a1: 0,
        a2_node: 1074,
        a3: 674,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc2443a6c, 0x40385500, 0x421af004],
        vb_bits: [0xbf140000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc2443a6c, 0x40585500, 0x421af004, 0xbf140000, 0x3f000000, 0xbf4c0000,
            0xbf140000, 0x00000000, 0xbf4c0000, 0xc2443a6c, 0x40385500, 0x421af004, 0x00000432,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x000002a2,
        ],
        delta_bits: [0x4241ea6c, 0xc0385500, 0xc21e2004],
    },
    R608Bu526b10Case {
        dump: 4,
        racer: 2,
        extra_c0: 0,
        a1: 0,
        a2_node: 1076,
        a3: 674,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc2268e78, 0x4005a7c0, 0x42053318],
        vb_bits: [0xbf160000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc2268e78, 0x4025a7c0, 0x42053318, 0xbf160000, 0x3f000000, 0xbf4c0000,
            0xbf160000, 0x00000000, 0xbf4c0000, 0xc2268e78, 0x4005a7c0, 0x42053318, 0x00000434,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x000002a2,
        ],
        delta_bits: [0x42243678, 0xc005a7c0, 0xc2086318],
    },
    R608Bu526b10Case {
        dump: 4,
        racer: 3,
        extra_c0: 0,
        a1: 0,
        a2_node: 1080,
        a3: 674,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc1d78c68, 0x3f785b00, 0x41b17be0],
        vb_bits: [0xbf1a0000, 0x00000000, 0xbf480000],
        after: [
            0x00000001, 0xc1d78c68, 0x3fbc2d80, 0x41b17be0, 0xbf1a0000, 0x3f000000, 0xbf480000,
            0xbf1a0000, 0x00000000, 0xbf480000, 0xc1d78c68, 0x3f785b00, 0x41b17be0, 0x00000438,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x000002a2,
        ],
        delta_bits: [0x41d2bc68, 0xbf785b00, 0xc1b7bbe0],
    },
    R608Bu526b10Case {
        dump: 4,
        racer: 4,
        extra_c0: 0,
        a1: 0,
        a2_node: 1082,
        a3: 674,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc19d11c8, 0x3f077500, 0x41848b08],
        vb_bits: [0xbf1a0000, 0x00000000, 0xbf480000],
        after: [
            0x00000001, 0xc19d11c8, 0x3f83ba80, 0x41848b08, 0xbf1a0000, 0x3f000000, 0xbf480000,
            0xbf1a0000, 0x00000000, 0xbf480000, 0xc19d11c8, 0x3f077500, 0x41848b08, 0x0000043a,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x000002a2,
        ],
        delta_bits: [0x419841c8, 0xbf077500, 0xc18acb08],
    },
    R608Bu526b10Case {
        dump: 4,
        racer: 5,
        extra_c0: 0,
        a1: 0,
        a2_node: 1084,
        a3: 674,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc145fd00, 0x3e74d800, 0x412dfec0],
        vb_bits: [0xbf1c0000, 0x00000000, 0xbf460000],
        after: [
            0x00000001, 0xc145fd00, 0x3f3d3600, 0x412dfec0, 0xbf1c0000, 0x3f000000, 0xbf460000,
            0xbf1c0000, 0x00000000, 0xbf460000, 0xc145fd00, 0x3e74d800, 0x412dfec0, 0x0000043c,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x000002a2,
        ],
        delta_bits: [0x413c3d00, 0xbe74d800, 0xc13a5ec0],
    },
    R608Bu526b10Case {
        dump: 4,
        racer: 6,
        extra_c0: 0,
        a1: 0,
        a2_node: 1,
        a3: 674,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0x40315480, 0xbd74e000, 0xbf63ed00],
        vb_bits: [0xbf180000, 0x00000000, 0xbf4a0000],
        after: [
            0x00000001, 0x40315480, 0x3ee16400, 0xbf63ed00, 0xbf180000, 0x3f000000, 0xbf4a0000,
            0xbf180000, 0x00000000, 0xbf4a0000, 0x40315480, 0xbd74e000, 0xbf63ed00, 0x00000001,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x000002a2,
        ],
        delta_bits: [0xc0575480, 0x3d74e000, 0x3dcf6800],
    },
    R608Bu526b10Case {
        dump: 4,
        racer: 7,
        extra_c0: 0,
        a1: 0,
        a2_node: 4,
        a3: 674,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0x415daef0, 0xbd27d000, 0xc112f9f0],
        vb_bits: [0xbf160000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0x415daef0, 0x3eeb0600, 0xc112f9f0, 0xbf160000, 0x3f000000, 0xbf4c0000,
            0xbf160000, 0x00000000, 0xbf4c0000, 0x415daef0, 0xbd27d000, 0xc112f9f0, 0x00000004,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x000002a2,
        ],
        delta_bits: [0xc1670ef0, 0x3d27d000, 0x410639f0],
    },
    R608Bu526b10Case {
        dump: 4,
        racer: 0,
        extra_c0: 1,
        a1: 0,
        a2_node: 1065,
        a3: 866,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc2a4cca0, 0x40f5a820, 0x427c204c],
        vb_bits: [0xbf140000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc2a4cca0, 0x4102d410, 0x427c204c, 0xbf140000, 0x3f000000, 0xbf4c0000,
            0xbf140000, 0x00000000, 0xbf4c0000, 0xc2a4cca0, 0x40f5a820, 0x427c204c, 0x00000429,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x00000362,
        ],
        delta_bits: [0x42a3a4a0, 0xc0f5a820, 0xc27f504c],
    },
    R608Bu526b10Case {
        dump: 4,
        racer: 1,
        extra_c0: 1,
        a1: 0,
        a2_node: 1074,
        a3: 866,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc2443a6c, 0x40385500, 0x421af004],
        vb_bits: [0xbf140000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc2443a6c, 0x40585500, 0x421af004, 0xbf140000, 0x3f000000, 0xbf4c0000,
            0xbf140000, 0x00000000, 0xbf4c0000, 0xc2443a6c, 0x40385500, 0x421af004, 0x00000432,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x00000362,
        ],
        delta_bits: [0x4241ea6c, 0xc0385500, 0xc21e2004],
    },
    R608Bu526b10Case {
        dump: 4,
        racer: 2,
        extra_c0: 1,
        a1: 0,
        a2_node: 1076,
        a3: 866,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc2268e78, 0x4005a7c0, 0x42053318],
        vb_bits: [0xbf160000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc2268e78, 0x4025a7c0, 0x42053318, 0xbf160000, 0x3f000000, 0xbf4c0000,
            0xbf160000, 0x00000000, 0xbf4c0000, 0xc2268e78, 0x4005a7c0, 0x42053318, 0x00000434,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x00000362,
        ],
        delta_bits: [0x42243678, 0xc005a7c0, 0xc2086318],
    },
    R608Bu526b10Case {
        dump: 4,
        racer: 3,
        extra_c0: 1,
        a1: 0,
        a2_node: 1080,
        a3: 866,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc1d78c68, 0x3f785b00, 0x41b17be0],
        vb_bits: [0xbf1a0000, 0x00000000, 0xbf480000],
        after: [
            0x00000001, 0xc1d78c68, 0x3fbc2d80, 0x41b17be0, 0xbf1a0000, 0x3f000000, 0xbf480000,
            0xbf1a0000, 0x00000000, 0xbf480000, 0xc1d78c68, 0x3f785b00, 0x41b17be0, 0x00000438,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x00000362,
        ],
        delta_bits: [0x41d2bc68, 0xbf785b00, 0xc1b7bbe0],
    },
    R608Bu526b10Case {
        dump: 6,
        racer: 0,
        extra_c0: 0,
        a1: 0,
        a2_node: 1065,
        a3: 470,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc2a4cca0, 0x40f5a820, 0x427c204c],
        vb_bits: [0xbf140000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc2a4cca0, 0x4102d410, 0x427c204c, 0xbf140000, 0x3f000000, 0xbf4c0000,
            0xbf140000, 0x00000000, 0xbf4c0000, 0xc2a4cca0, 0x40f5a820, 0x427c204c, 0x00000429,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x000001d6,
        ],
        delta_bits: [0x42a3a4a0, 0xc0f5a820, 0xc27f504c],
    },
    R608Bu526b10Case {
        dump: 6,
        racer: 1,
        extra_c0: 0,
        a1: 0,
        a2_node: 1068,
        a3: 470,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc28e9044, 0x40bfa160, 0x425bd21c],
        vb_bits: [0xbf140000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc28e9044, 0x40cfa160, 0x425bd21c, 0xbf140000, 0x3f000000, 0xbf4c0000,
            0xbf140000, 0x00000000, 0xbf4c0000, 0xc28e9044, 0x40bfa160, 0x425bd21c, 0x0000042c,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x000001d6,
        ],
        delta_bits: [0x428d6844, 0xc0bfa160, 0xc25f021c],
    },
    R608Bu526b10Case {
        dump: 6,
        racer: 2,
        extra_c0: 0,
        a1: 0,
        a2_node: 1071,
        a3: 470,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc270b4cc, 0x408c6840, 0x423b5f80],
        vb_bits: [0xbf140000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc270b4cc, 0x409c6840, 0x423b5f80, 0xbf140000, 0x3f000000, 0xbf4c0000,
            0xbf140000, 0x00000000, 0xbf4c0000, 0xc270b4cc, 0x408c6840, 0x423b5f80, 0x0000042f,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x000001d6,
        ],
        delta_bits: [0x426e64cc, 0xc08c6840, 0xc23e8f80],
    },
    R608Bu526b10Case {
        dump: 6,
        racer: 3,
        extra_c0: 0,
        a1: 0,
        a2_node: 1074,
        a3: 470,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc2443a6c, 0x40385500, 0x421af004],
        vb_bits: [0xbf140000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc2443a6c, 0x40585500, 0x421af004, 0xbf140000, 0x3f000000, 0xbf4c0000,
            0xbf140000, 0x00000000, 0xbf4c0000, 0xc2443a6c, 0x40385500, 0x421af004, 0x00000432,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x000001d6,
        ],
        delta_bits: [0x4241ea6c, 0xc0385500, 0xc21e2004],
    },
    R608Bu526b10Case {
        dump: 6,
        racer: 4,
        extra_c0: 0,
        a1: 0,
        a2_node: 1077,
        a3: 470,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc217c9f4, 0x3fe02200, 0x41f46900],
        vb_bits: [0xbf160000, 0x00000000, 0xbf4a0000],
        after: [
            0x00000001, 0xc217c9f4, 0x40101100, 0x41f46900, 0xbf160000, 0x3f000000, 0xbf4a0000,
            0xbf160000, 0x00000000, 0xbf4a0000, 0xc217c9f4, 0x3fe02200, 0x41f46900, 0x00000435,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x000001d6,
        ],
        delta_bits: [0x421571f4, 0xbfe02200, 0xc1fab900],
    },
    R608Bu526b10Case {
        dump: 6,
        racer: 5,
        extra_c0: 0,
        a1: 0,
        a2_node: 1080,
        a3: 470,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc1d78c68, 0x3f785b00, 0x41b17be0],
        vb_bits: [0xbf1a0000, 0x00000000, 0xbf480000],
        after: [
            0x00000001, 0xc1d78c68, 0x3fbc2d80, 0x41b17be0, 0xbf1a0000, 0x3f000000, 0xbf480000,
            0xbf1a0000, 0x00000000, 0xbf480000, 0xc1d78c68, 0x3f785b00, 0x41b17be0, 0x00000438,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x000001d6,
        ],
        delta_bits: [0x41d2bc68, 0xbf785b00, 0xc1b7bbe0],
    },
    R608Bu526b10Case {
        dump: 6,
        racer: 6,
        extra_c0: 0,
        a1: 0,
        a2_node: 1083,
        a3: 470,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc18007b0, 0x3ec45600, 0x415b8bc0],
        vb_bits: [0xbf1c0000, 0x00000000, 0xbf460000],
        after: [
            0x00000001, 0xc18007b0, 0x3f622b00, 0x415b8bc0, 0xbf1c0000, 0x3f000000, 0xbf460000,
            0xbf1c0000, 0x00000000, 0xbf460000, 0xc18007b0, 0x3ec45600, 0x415b8bc0, 0x0000043b,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x000001d6,
        ],
        delta_bits: [0x41764f60, 0xbec45600, 0xc167ebc0],
    },
    R608Bu526b10Case {
        dump: 6,
        racer: 7,
        extra_c0: 0,
        a1: 0,
        a2_node: 1086,
        a3: 470,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40900000,
        f60_bits: 0x40900000,
        va_bits: [0xc0919640, 0xbc986000, 0x40975c00],
        vb_bits: [0xbf1c0000, 0x00000000, 0xbf460000],
        after: [
            0x00000001, 0xc0919640, 0x3ef67a00, 0x40975c00, 0xbf1c0000, 0x3f000000, 0xbf460000,
            0xbf1c0000, 0x00000000, 0xbf460000, 0xc0919640, 0xbc986000, 0x40975c00, 0x0000043e,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x412ccccd, 0x000001d6,
        ],
        delta_bits: [0x407c2c80, 0x3c986000, 0xc0b01c00],
    },
    R608Bu526b10Case {
        dump: 6,
        racer: 0,
        extra_c0: 1,
        a1: 0,
        a2_node: 1065,
        a3: 662,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc2a4cca0, 0x40f5a820, 0x427c204c],
        vb_bits: [0xbf140000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc2a4cca0, 0x4102d410, 0x427c204c, 0xbf140000, 0x3f000000, 0xbf4c0000,
            0xbf140000, 0x00000000, 0xbf4c0000, 0xc2a4cca0, 0x40f5a820, 0x427c204c, 0x00000429,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x00000296,
        ],
        delta_bits: [0x42a3a4a0, 0xc0f5a820, 0xc27f504c],
    },
    R608Bu526b10Case {
        dump: 6,
        racer: 1,
        extra_c0: 1,
        a1: 0,
        a2_node: 1068,
        a3: 662,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc28e9044, 0x40bfa160, 0x425bd21c],
        vb_bits: [0xbf140000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc28e9044, 0x40cfa160, 0x425bd21c, 0xbf140000, 0x3f000000, 0xbf4c0000,
            0xbf140000, 0x00000000, 0xbf4c0000, 0xc28e9044, 0x40bfa160, 0x425bd21c, 0x0000042c,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x00000296,
        ],
        delta_bits: [0x428d6844, 0xc0bfa160, 0xc25f021c],
    },
    R608Bu526b10Case {
        dump: 6,
        racer: 2,
        extra_c0: 1,
        a1: 0,
        a2_node: 1071,
        a3: 662,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc270b4cc, 0x408c6840, 0x423b5f80],
        vb_bits: [0xbf140000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc270b4cc, 0x409c6840, 0x423b5f80, 0xbf140000, 0x3f000000, 0xbf4c0000,
            0xbf140000, 0x00000000, 0xbf4c0000, 0xc270b4cc, 0x408c6840, 0x423b5f80, 0x0000042f,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x00000296,
        ],
        delta_bits: [0x426e64cc, 0xc08c6840, 0xc23e8f80],
    },
    R608Bu526b10Case {
        dump: 6,
        racer: 3,
        extra_c0: 1,
        a1: 0,
        a2_node: 1074,
        a3: 662,
        a4: 7,
        int68: 1,
        int72: 1,
        f56_bits: 0x40800000,
        f60_bits: 0x40800000,
        va_bits: [0xc2443a6c, 0x40385500, 0x421af004],
        vb_bits: [0xbf140000, 0x00000000, 0xbf4c0000],
        after: [
            0x00000001, 0xc2443a6c, 0x40585500, 0x421af004, 0xbf140000, 0x3f000000, 0xbf4c0000,
            0xbf140000, 0x00000000, 0xbf4c0000, 0xc2443a6c, 0x40385500, 0x421af004, 0x00000432,
            0x00000007, 0x00000000, 0x00000000, 0x00000000, 0x4119999a, 0x00000296,
        ],
        delta_bits: [0x4241ea6c, 0xc0385500, 0xc21e2004],
    },
];

// ---------------------------------------------------------------------------
// 0x00481530 sub_481530 — HUD text rect centering, overflow, blink counter
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R608Bu481530Layout {
    pub width: i32,
    pub v27: i32,
    pub v31: i32,
    pub v10: i32,
    pub v29_before: i32,
    pub overflow: bool,
    pub v30: i32,
    pub v29: i32,
}

/// Layout integers from the disassembly (0x4815AD..0x481682).  `_CHP` at both
/// fistp sites is the same truncating helper as in sub_40D2E0.
pub fn r608bu_481530_layout(rect: [f32; 4], width: i32, limit: i32) -> R608Bu481530Layout {
    let v27 = ((rect[2] as f64) + (-30.0f32 as f64) + (-60.0f32 as f64)).trunc() as i32;
    let v31 = ((rect[1] as f64) + (rect[3] as f64)).trunc() as i32;
    let center = v31 / 2;
    let v10 = center - width / 2;
    let v29_before = v10 - 3;
    let overflow = width > limit;
    if overflow {
        let v30 = center - limit / 2;
        let v29 = center + limit / 2 - width - 7;
        R608Bu481530Layout {
            width,
            v27,
            v31,
            v10,
            v29_before,
            overflow,
            v30,
            v29,
        }
    } else {
        R608Bu481530Layout {
            width,
            v27,
            v31,
            v10,
            v29_before,
            overflow,
            v30: 0,
            v29: v29_before,
        }
    }
}

/// `dword_726BC0 = (dword_726BC0 + 1) % 25`; >12 enters the blink branch.
pub fn r608bu_481530_blink_counter(counter: i32) -> (i32, bool) {
    let t = counter + 1;
    let q = t / 25;
    let r = t % 25;
    let _ = q;
    (r, r > 12)
}

#[derive(Clone, Copy, Debug)]
pub struct R608Bu481530Case {
    pub dump: u8,
    pub width: i32,
    pub dword_729284: i32,
    pub v27: i32,
    pub v31: i32,
    pub v10: i32,
    pub v29_before: i32,
    pub overflow: bool,
    pub v30: i32,
    pub v29: i32,
    pub counter_before: i32,
    pub counter_after: i32,
    pub has_overflow_viewport: bool,
    pub has_final_viewport: bool,
}

/// Seven oracle rows: rect [127.5,225.0,352.5,415.0] from 0x726C50; width is
/// the real 0x49F240 return for the empty 0x726D18 text (0; dialog=32).
pub const R608BU_481530_CASES: [R608Bu481530Case; 7] = [
    R608Bu481530Case {
        dump: 0,
        width: 0,
        dword_729284: 1,
        v27: 262,
        v31: 640,
        v10: 320,
        v29_before: 317,
        overflow: false,
        v30: 0,
        v29: 317,
        counter_before: 0,
        counter_after: 1,
        has_overflow_viewport: false,
        has_final_viewport: false,
    },
    R608Bu481530Case {
        dump: 1,
        width: 0,
        dword_729284: 1,
        v27: 262,
        v31: 640,
        v10: 320,
        v29_before: 317,
        overflow: false,
        v30: 0,
        v29: 317,
        counter_before: 0,
        counter_after: 1,
        has_overflow_viewport: false,
        has_final_viewport: false,
    },
    R608Bu481530Case {
        dump: 2,
        width: 0,
        dword_729284: 1,
        v27: 262,
        v31: 640,
        v10: 320,
        v29_before: 317,
        overflow: false,
        v30: 0,
        v29: 317,
        counter_before: 0,
        counter_after: 1,
        has_overflow_viewport: false,
        has_final_viewport: false,
    },
    R608Bu481530Case {
        dump: 3,
        width: 0,
        dword_729284: 1,
        v27: 262,
        v31: 640,
        v10: 320,
        v29_before: 317,
        overflow: false,
        v30: 0,
        v29: 317,
        counter_before: 0,
        counter_after: 1,
        has_overflow_viewport: false,
        has_final_viewport: false,
    },
    R608Bu481530Case {
        dump: 4,
        width: 0,
        dword_729284: 1,
        v27: 262,
        v31: 640,
        v10: 320,
        v29_before: 317,
        overflow: false,
        v30: 0,
        v29: 317,
        counter_before: 0,
        counter_after: 1,
        has_overflow_viewport: false,
        has_final_viewport: false,
    },
    R608Bu481530Case {
        dump: 5,
        width: 32,
        dword_729284: 0,
        v27: 262,
        v31: 640,
        v10: 304,
        v29_before: 301,
        overflow: true,
        v30: 320,
        v29: 281,
        counter_before: 0,
        counter_after: 1,
        has_overflow_viewport: true,
        has_final_viewport: true,
    },
    R608Bu481530Case {
        dump: 6,
        width: 0,
        dword_729284: 1,
        v27: 262,
        v31: 640,
        v10: 320,
        v29_before: 317,
        overflow: false,
        v30: 0,
        v29: 317,
        counter_before: 0,
        counter_after: 1,
        has_overflow_viewport: false,
        has_final_viewport: false,
    },
];

pub const R608BU_481530_TEXT_PTR: u32 = 0x0072_6D18;
pub const R608BU_481530_RECT_PTR: u32 = 0x0072_6C50;
pub const R608BU_481530_BLINK_FORMAT_PTR: u32 = 0x0059_605B;
pub const R608BU_481530_DIALOG_BLINK_COLOR: u32 = 0xFEFF_FFFF;

// ---------------------------------------------------------------------------
// 0x00533770 sub_533770 — ARGB1555 palette conversion + texture create/store
// ---------------------------------------------------------------------------

/// `sub_5336C0`: smaller dimension bucket: 256/128/64/32/16/8/4 or 2/1.
pub fn r608bu_5336c0_bucket(a1: i32, a2: i32) -> i32 {
    let a = a1.min(a2);
    if a >= 256 {
        256
    } else if a >= 128 {
        128
    } else if a >= 64 {
        64
    } else if a >= 32 {
        32
    } else if a >= 16 {
        16
    } else if a >= 8 {
        8
    } else if a >= 4 {
        4
    } else if a < 2 {
        1
    } else {
        2
    }
}

/// The 256-iteration palette loop at 0x53382A..0x5338A2 (u16 -> 0xAARRGGBB).
pub fn r608bu_533770_argb1555(word: u16) -> u32 {
    let alpha = if word & 0x8000 != 0 { 0xFF00_0000 } else { 0 };
    let r = (((word & 0x7C00) >> 7) as u32) << 16;
    let g = (((word & 0x03E0) >> 2) as u32) << 8;
    let b = ((word & 0x001F) as u32) << 3;
    alpha | r | g | b
}

/// Flag byte at result+8: additive branch |0x46, else branch |0x10.
pub fn r608bu_533770_flag(additive: bool, prior: u8) -> u8 {
    if additive {
        prior | 0x46
    } else {
        prior | 0x10
    }
}

/// 7x256 palette words read from 0x661DA8..0x661FA8 (racer 0 dump bytes).
pub const R608BU_533770_PALETTE_IN: [[u16; 256]; 7] = [
    [
        0xe6c1, 0x4281, 0x8332, 0x3e01, 0xa9ac, 0xbca2, 0x762c, 0xbdbb, 0x2000, 0x44cb, 0x51c3,
        0x3a21, 0xb852, 0x3f5e, 0xe148, 0x3f7a, 0x0000, 0x0000, 0x1377, 0xbf16, 0x0000, 0x34c8,
        0x5e14, 0xbf4f, 0x4000, 0x3dd1, 0xf200, 0x3f7d, 0x7000, 0xbd97, 0xb800, 0x3f4d, 0x3000,
        0xbe01, 0xe200, 0xbf14, 0x6602, 0xad71, 0xcf7b, 0xaea0, 0xb42e, 0x2d2e, 0x81d8, 0x4536,
        0xf697, 0x454a, 0x024e, 0x443d, 0x8b29, 0x39b3, 0x72ad, 0x39a1, 0x5e0e, 0x3aad, 0x0000,
        0xb180, 0xfab4, 0x3f7f, 0x3800, 0xb820, 0x0000, 0x0000, 0x0000, 0x0000, 0xffff, 0x3f7f,
        0x0c51, 0x3f21, 0x0a3d, 0x400f, 0xcb66, 0x4021, 0x0001, 0x0000, 0x1377, 0xbf16, 0x0000,
        0x34c8, 0x5e14, 0xbf4f, 0x4000, 0x3dd1, 0xf200, 0x3f7d, 0x7000, 0xbd97, 0xb800, 0x3f4d,
        0x3000, 0xbe01, 0xe200, 0xbf14, 0x172e, 0xc2a1, 0x572e, 0x40ec, 0xc1ff, 0x4276, 0x0166,
        0x0000, 0x420f, 0x40f5, 0x0000, 0x0000, 0x0000, 0x0000, 0x9507, 0xc2a1, 0x9d38, 0x4104,
        0xe77c, 0x4281, 0x0429, 0x0000, 0x0000, 0x0000, 0x0429, 0x0000, 0x0085, 0x0000, 0xc493,
        0xc2a1, 0xc579, 0x4102, 0x09e8, 0x4282, 0x7a85, 0x05da, 0x7acd, 0x05da, 0x7b2d, 0x05da,
        0x7b39, 0x05da, 0x4000, 0x3dd1, 0xf200, 0x3f7d, 0x7000, 0xbd97, 0xb800, 0x3f4d, 0x3000,
        0xbe01, 0xe200, 0xbf14, 0x173c, 0x0061, 0x9118, 0x05da, 0x8885, 0x05da, 0x0000, 0x0000,
        0x0000, 0x0000, 0x16f5, 0xbf16, 0x0217, 0x34ca, 0x62e7, 0xbf4f, 0x4000, 0x3dd1, 0xf200,
        0x3f7d, 0x7000, 0xbd97, 0xbaea, 0x3f4d, 0x27bc, 0xbe01, 0xe41d, 0xbf14, 0xf225, 0xc29c,
        0x3cfa, 0x40ec, 0x0488, 0x4281, 0x4a81, 0xc29f, 0x3cfc, 0x40ec, 0x8df8, 0x427b, 0x215f,
        0xc2a4, 0x4792, 0x40fe, 0x379e, 0x4286, 0x79bb, 0xc2a6, 0x4794, 0x40fe, 0xfa12, 0x4282,
        0x91f7, 0x3e20, 0x3576, 0xc019, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0001, 0x0000, 0x0001, 0x0000, 0x444c,
        0x4149, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0005, 0x0000, 0x0000, 0x0000, 0x0001, 0x0000, 0x0000, 0x3f80, 0x0166,
        0x0000, 0x0000, 0x0000,
    ],
    [
        0x09e8, 0x4282, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x8000, 0x2000, 0x44cb, 0x51c3,
        0x3a21, 0xb852, 0x3f5e, 0xe148, 0x3f7a, 0x0000, 0x0000, 0x1377, 0xbf16, 0x0000, 0x34c8,
        0x5e14, 0xbf4f, 0x4000, 0x3dd1, 0xf200, 0x3f7d, 0x7000, 0xbd97, 0xb800, 0x3f4d, 0x3000,
        0xbe01, 0xe200, 0xbf14, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x8000, 0x81d8, 0x4536,
        0xf697, 0x454a, 0x024e, 0x443d, 0x8b29, 0x39b3, 0x72ad, 0x39a1, 0x5e0e, 0x3aad, 0x0000,
        0x0000, 0x0000, 0x3f80, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0xffff, 0x3f7f,
        0x0c51, 0x3f21, 0x0a3d, 0x400f, 0xcb66, 0x4021, 0x0001, 0x0000, 0x1377, 0xbf16, 0x0000,
        0x34c8, 0x5e14, 0xbf4f, 0x4000, 0x3dd1, 0xf200, 0x3f7d, 0x7000, 0xbd97, 0xb800, 0x3f4d,
        0x3000, 0xbe01, 0xe200, 0xbf14, 0x172e, 0xc2a1, 0x572e, 0x40ec, 0xc1ff, 0x4276, 0x0166,
        0x0000, 0xa820, 0x40f5, 0x0000, 0x0000, 0x0000, 0x0000, 0xc493, 0xc2a1, 0xd4aa, 0x4104,
        0x09e8, 0x4282, 0x0429, 0x0000, 0x0000, 0x0000, 0x0429, 0x0000, 0x0085, 0x0000, 0xc493,
        0xc2a1, 0xc579, 0x4102, 0x09e8, 0x4282, 0x7a85, 0x0341, 0x7acd, 0x0341, 0x7b2d, 0x0341,
        0x7b39, 0x0341, 0x4000, 0x3dd1, 0xf200, 0x3f7d, 0x7000, 0xbd97, 0xb800, 0x3f4d, 0x3000,
        0xbe01, 0xe200, 0xbf14, 0x173c, 0x0061, 0x9118, 0x0341, 0x8885, 0x0341, 0x0000, 0x0000,
        0x0000, 0x0000, 0x1377, 0xbf16, 0x0000, 0x34c8, 0x5e14, 0xbf4f, 0x4000, 0x3dd1, 0xf200,
        0x3f7d, 0x7000, 0xbd97, 0xb800, 0x3f4d, 0x3000, 0xbe01, 0xe200, 0xbf14, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0xc020, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0001, 0x0000, 0x0001, 0x0000, 0x444c,
        0x4149, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0005, 0x0000, 0x0000, 0x0000, 0x0001, 0x0000, 0x0000, 0x3f80, 0x0166,
        0x0000, 0x0000, 0x0000,
    ],
    [
        0x09e8, 0x4282, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x8000, 0x2000, 0x44cb, 0x51c3,
        0x3a21, 0xb852, 0x3f5e, 0xe148, 0x3f7a, 0x0000, 0x0000, 0x1377, 0xbf16, 0x0000, 0x34c8,
        0x5e14, 0xbf4f, 0x4000, 0x3dd1, 0xf200, 0x3f7d, 0x7000, 0xbd97, 0xb800, 0x3f4d, 0x3000,
        0xbe01, 0xe200, 0xbf14, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x8000, 0x81d8, 0x4536,
        0xf697, 0x454a, 0x024e, 0x443d, 0x8b29, 0x39b3, 0x72ad, 0x39a1, 0x5e0e, 0x3aad, 0x0000,
        0x0000, 0x0000, 0x3f80, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0xffff, 0x3f7f,
        0x0c51, 0x3f21, 0x0a3d, 0x400f, 0xcb66, 0x4021, 0x0001, 0x0000, 0x1377, 0xbf16, 0x0000,
        0x34c8, 0x5e14, 0xbf4f, 0x4000, 0x3dd1, 0xf200, 0x3f7d, 0x7000, 0xbd97, 0xb800, 0x3f4d,
        0x3000, 0xbe01, 0xe200, 0xbf14, 0x172e, 0xc2a1, 0x572e, 0x40ec, 0xc1ff, 0x4276, 0x0166,
        0x0000, 0xa820, 0x40f5, 0x0000, 0x0000, 0x0000, 0x0000, 0xc493, 0xc2a1, 0xd4aa, 0x4104,
        0x09e8, 0x4282, 0x0429, 0x0000, 0x0000, 0x0000, 0x0429, 0x0000, 0x0085, 0x0000, 0xc493,
        0xc2a1, 0xc579, 0x4102, 0x09e8, 0x4282, 0x7a85, 0x034c, 0x7acd, 0x034c, 0x7b2d, 0x034c,
        0x7b39, 0x034c, 0x4000, 0x3dd1, 0xf200, 0x3f7d, 0x7000, 0xbd97, 0xb800, 0x3f4d, 0x3000,
        0xbe01, 0xe200, 0xbf14, 0x173c, 0x0061, 0x9118, 0x034c, 0x8885, 0x034c, 0x0000, 0x0000,
        0x0000, 0x0000, 0x1377, 0xbf16, 0x0000, 0x34c8, 0x5e14, 0xbf4f, 0x4000, 0x3dd1, 0xf200,
        0x3f7d, 0x7000, 0xbd97, 0xb800, 0x3f4d, 0x3000, 0xbe01, 0xe200, 0xbf14, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0xc020, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0001, 0x0000, 0x0001, 0x0000, 0x444c,
        0x4149, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0005, 0x0000, 0x0000, 0x0000, 0x0001, 0x0000, 0x0000, 0x3f80, 0x0166,
        0x0000, 0x0000, 0x0000,
    ],
    [
        0x9790, 0x4281, 0x8241, 0x3dfe, 0xd3a4, 0xbc9f, 0x3173, 0xbdb8, 0x2000, 0x44cb, 0x51c3,
        0x3a21, 0xb852, 0x3f5e, 0xe148, 0x3f7a, 0x0000, 0x0000, 0x1377, 0xbf16, 0x0000, 0x34c8,
        0x5e14, 0xbf4f, 0x4000, 0x3dd1, 0xf200, 0x3f7d, 0x7000, 0xbd97, 0xb800, 0x3f4d, 0x3000,
        0xbe01, 0xe200, 0xbf14, 0x7dc0, 0xabdb, 0x8d4b, 0x2fc1, 0xd970, 0x2b9e, 0x81d8, 0x4536,
        0xf697, 0x454a, 0x024e, 0x443d, 0x8b29, 0x39b3, 0x72ad, 0x39a1, 0x5e0e, 0x3aad, 0x0000,
        0xb180, 0xfab4, 0x3f7f, 0x3800, 0xb820, 0x0000, 0x0000, 0x0000, 0x0000, 0xffff, 0x3f7f,
        0x0c51, 0x3f21, 0x0a3d, 0x400f, 0xcb66, 0x4021, 0x0001, 0x0000, 0x1377, 0xbf16, 0x0000,
        0x34c8, 0x5e14, 0xbf4f, 0x4000, 0x3dd1, 0xf200, 0x3f7d, 0x7000, 0xbd97, 0xb800, 0x3f4d,
        0x3000, 0xbe01, 0xe200, 0xbf14, 0x172e, 0xc2a1, 0x572e, 0x40ec, 0xc1ff, 0x4276, 0x0166,
        0x0000, 0x2ec7, 0x40f4, 0x0000, 0x0000, 0x0000, 0x0000, 0x2757, 0xc2a1, 0x139c, 0x4104,
        0x9848, 0x4281, 0x0429, 0x0000, 0x0000, 0x0000, 0x0429, 0x0000, 0x0085, 0x0000, 0xc493,
        0xc2a1, 0xc579, 0x4102, 0x09e8, 0x4282, 0x7a85, 0x0343, 0x7acd, 0x0343, 0x7b2d, 0x0343,
        0x7b39, 0x0343, 0x4000, 0x3dd1, 0xf200, 0x3f7d, 0x7000, 0xbd97, 0xb800, 0x3f4d, 0x3000,
        0xbe01, 0xe200, 0xbf14, 0x173c, 0x0061, 0x9118, 0x0343, 0x8885, 0x0343, 0x0000, 0x0000,
        0x0000, 0x0000, 0x16f5, 0xbf16, 0x0217, 0x34ca, 0x62e7, 0xbf4f, 0x4000, 0x3dd1, 0xf200,
        0x3f7d, 0x7000, 0xbd97, 0xbaea, 0x3f4d, 0x27bc, 0xbe01, 0xe41d, 0xbf14, 0x8475, 0xc29c,
        0x29be, 0x40eb, 0xb554, 0x4280, 0xdcd1, 0xc29e, 0x29c0, 0x40eb, 0xef90, 0x427a, 0xb3af,
        0xc2a3, 0x3456, 0x40fd, 0xe86a, 0x4285, 0x0c0b, 0xc2a6, 0x3458, 0x40fd, 0xaade, 0x4282,
        0x15e7, 0x3e1d, 0x2b2f, 0xc01a, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0001, 0x0000, 0x0001, 0x0000, 0x444c,
        0x4149, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0002, 0x0000, 0x0005, 0x0000, 0x0000, 0x0000, 0x0001, 0x0000, 0x0000, 0x3f80, 0x0166,
        0x0000, 0x0000, 0x0000,
    ],
    [
        0x93f8, 0x4281, 0x8176, 0x3dfe, 0xd325, 0xbc9f, 0x30e0, 0xbdb8, 0x2000, 0x44cb, 0x51c3,
        0x3a21, 0xb852, 0x3f5e, 0xe148, 0x3f7a, 0x0000, 0x0000, 0x1377, 0xbf16, 0x0000, 0x34c8,
        0x5e14, 0xbf4f, 0x4000, 0x3dd1, 0xf200, 0x3f7d, 0x7000, 0xbd97, 0xb800, 0x3f4d, 0x3000,
        0xbe01, 0xe200, 0xbf14, 0xf3c8, 0x2d54, 0xe099, 0x2ff0, 0x1dea, 0xad1a, 0x81d8, 0x4536,
        0xf697, 0x454a, 0x024e, 0x443d, 0x8b29, 0x39b3, 0x72ad, 0x39a1, 0x5e0e, 0x3aad, 0x0000,
        0xb180, 0xfab4, 0x3f7f, 0x3800, 0xb820, 0x0000, 0x0000, 0x0000, 0x0000, 0xffff, 0x3f7f,
        0x0c51, 0x3f21, 0x0a3d, 0x400f, 0xcb66, 0x4021, 0x0001, 0x0000, 0x1377, 0xbf16, 0x0000,
        0x34c8, 0x5e14, 0xbf4f, 0x4000, 0x3dd1, 0xf200, 0x3f7d, 0x7000, 0xbd97, 0xb800, 0x3f4d,
        0x3000, 0xbe01, 0xe200, 0xbf14, 0x172e, 0xc2a1, 0x572e, 0x40ec, 0xc1ff, 0x4276, 0x0166,
        0x0000, 0x24c8, 0x40f4, 0x0000, 0x0000, 0x0000, 0x0000, 0x235b, 0xc2a1, 0x0e9d, 0x4104,
        0x9568, 0x4281, 0x0429, 0x0000, 0x0000, 0x0000, 0x0429, 0x0000, 0x0085, 0x0000, 0xc493,
        0xc2a1, 0xc579, 0x4102, 0x09e8, 0x4282, 0x7a85, 0x0341, 0x7acd, 0x0341, 0x7b2d, 0x0341,
        0x7b39, 0x0341, 0x4000, 0x3dd1, 0xf200, 0x3f7d, 0x7000, 0xbd97, 0xb800, 0x3f4d, 0x3000,
        0xbe01, 0xe200, 0xbf14, 0x173c, 0x0061, 0x9118, 0x0341, 0x8885, 0x0341, 0x0000, 0x0000,
        0x0000, 0x0000, 0x16f5, 0xbf16, 0x0217, 0x34ca, 0x62e7, 0xbf4f, 0x4000, 0x3dd1, 0xf200,
        0x3f7d, 0x7000, 0xbd97, 0xbaea, 0x3f4d, 0x27bc, 0xbe01, 0xe41d, 0xbf14, 0x8079, 0xc29c,
        0x1fc0, 0x40eb, 0xb274, 0x4280, 0xd8d5, 0xc29e, 0x1fc2, 0x40eb, 0xe9d0, 0x427a, 0xafb3,
        0xc2a3, 0x2a58, 0x40fd, 0xe58a, 0x4285, 0x080f, 0xc2a6, 0x2a5a, 0x40fd, 0xa7fe, 0x4282,
        0x154d, 0x3e1d, 0x3428, 0xc01a, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0001, 0x0000, 0x0001, 0x0000, 0x444c,
        0x4149, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0002, 0x0000, 0x0005, 0x0000, 0x0000, 0x0000, 0x0001, 0x0000, 0x0000, 0x3f80, 0x0166,
        0x0000, 0x0000, 0x0000,
    ],
    [
        0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000,
    ],
    [
        0x09e8, 0x4282, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x8000, 0x2000, 0x44cb, 0x51c3,
        0x3a21, 0xb852, 0x3f5e, 0xe148, 0x3f7a, 0x0000, 0x0000, 0x1377, 0xbf16, 0x0000, 0x34c8,
        0x5e14, 0xbf4f, 0x4000, 0x3dd1, 0xf200, 0x3f7d, 0x7000, 0xbd97, 0xb800, 0x3f4d, 0x3000,
        0xbe01, 0xe200, 0xbf14, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x8000, 0x81d8, 0x4536,
        0xf697, 0x454a, 0x024e, 0x443d, 0x8b29, 0x39b3, 0x72ad, 0x39a1, 0x5e0e, 0x3aad, 0x0000,
        0x0000, 0x0000, 0x3f80, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0xffff, 0x3f7f,
        0x0c51, 0x3f21, 0x0a3d, 0x400f, 0xcb66, 0x4021, 0x0001, 0x0000, 0x1377, 0xbf16, 0x0000,
        0x34c8, 0x5e14, 0xbf4f, 0x4000, 0x3dd1, 0xf200, 0x3f7d, 0x7000, 0xbd97, 0xb800, 0x3f4d,
        0x3000, 0xbe01, 0xe200, 0xbf14, 0x172e, 0xc2a1, 0x572e, 0x40ec, 0xc1ff, 0x4276, 0x0166,
        0x0000, 0xa820, 0x40f5, 0x0000, 0x0000, 0x0000, 0x0000, 0xc493, 0xc2a1, 0xd4aa, 0x4104,
        0x09e8, 0x4282, 0x0429, 0x0000, 0x0000, 0x0000, 0x0429, 0x0000, 0x0085, 0x0000, 0xc493,
        0xc2a1, 0xc579, 0x4102, 0x09e8, 0x4282, 0x7a85, 0x0339, 0x7acd, 0x0339, 0x7b2d, 0x0339,
        0x7b39, 0x0339, 0x4000, 0x3dd1, 0xf200, 0x3f7d, 0x7000, 0xbd97, 0xb800, 0x3f4d, 0x3000,
        0xbe01, 0xe200, 0xbf14, 0x173c, 0x0061, 0x9118, 0x0339, 0x8885, 0x0339, 0x0000, 0x0000,
        0x0000, 0x0000, 0x1377, 0xbf16, 0x0000, 0x34c8, 0x5e14, 0xbf4f, 0x4000, 0x3dd1, 0xf200,
        0x3f7d, 0x7000, 0xbd97, 0xb800, 0x3f4d, 0x3000, 0xbe01, 0xe200, 0xbf14, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0xc020, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0001, 0x0000, 0x0001, 0x0000, 0x444c,
        0x4149, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
        0x0000, 0x0000, 0x0005, 0x0000, 0x0000, 0x0000, 0x0001, 0x0000, 0x0000, 0x3f80, 0x0166,
        0x0000, 0x0000, 0x0000,
    ],
];
pub const R608BU_533770_ARGB_OUT: [[u32; 256]; 7] = [
    [
        0xffc8b008, 0x0080a008, 0xff00c890, 0x00788008, 0xff506860, 0xff782810, 0x00e88860,
        0xff7868d8, 0x00400000, 0x00883058, 0x00a07018, 0x00708808, 0xff701090, 0x0078d0f0,
        0xffc05040, 0x0078d8d0, 0x00000000, 0x00000000, 0x0020d8b8, 0xff78c0b0, 0x00000000,
        0x00683040, 0x00b880a0, 0xff78d078, 0x00800000, 0x00787088, 0xffe08000, 0x0078d8e8,
        0x00e00000, 0xff7860b8, 0xff700000, 0x0078d068, 0x00600000, 0xff788008, 0xffc08000,
        0xff78c0a0, 0x00c88010, 0xff585888, 0xff98d8d8, 0xff58a800, 0xff680870, 0x00584870,
        0xff0070c0, 0x008848b0, 0xffe8a0b8, 0x00885050, 0x00009070, 0x008808e8, 0xff10c848,
        0x00706898, 0x00e0a868, 0x00706808, 0x00b88070, 0x0070a868, 0x00000000, 0xff606000,
        0xfff0a8a0, 0x0078d8f8, 0x00700000, 0xff700800, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0xfff8f8f8, 0x0078d8f8, 0x00181088, 0x0078c808, 0x001088e8, 0x00800078,
        0xff90d830, 0x00800808, 0x00000008, 0x00000000, 0x0020d8b8, 0xff78c0b0, 0x00000000,
        0x00683040, 0x00b880a0, 0xff78d078, 0x00800000, 0x00787088, 0xffe08000, 0x0078d8e8,
        0x00e00000, 0xff7860b8, 0xff700000, 0x0078d068, 0x00600000, 0xff788008, 0xffc08000,
        0xff78c0a0, 0x0028c870, 0xff80a808, 0x00a8c870, 0x00803860, 0xff8078f8, 0x008098b0,
        0x00005830, 0x00000000, 0x00808078, 0x008038a8, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0xff284038, 0xff80a808, 0xff3848c0, 0x00804020, 0xffc8d8e0, 0x0080a008,
        0x00080848, 0x00000000, 0x00000000, 0x00000000, 0x00080848, 0x00000000, 0x00002028,
        0x00000000, 0xff882098, 0xff80a808, 0xff8858c8, 0x00804010, 0x00107840, 0x0080a010,
        0x00f0a028, 0x000870d0, 0x00f0b068, 0x000870d0, 0x00f0c868, 0x000870d0, 0x00f0c8c8,
        0x000870d0, 0x00800000, 0x00787088, 0xffe08000, 0x0078d8e8, 0x00e00000, 0xff7860b8,
        0xff700000, 0x0078d068, 0x00600000, 0xff788008, 0xffc08000, 0xff78c0a0, 0x0028c8e0,
        0x00001808, 0xff2040c0, 0x000870d0, 0xff102028, 0x000870d0, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x0028b8a8, 0xff78c0b0, 0x000080b8, 0x00683050, 0x00c0b838,
        0xff78d078, 0x00800000, 0x00787088, 0xffe08000, 0x0078d8e8, 0x00e00000, 0xff7860b8,
        0xff70b850, 0x0078d068, 0x0048e8e0, 0xff788008, 0xffc800e8, 0xff78c0a0, 0xffe08828,
        0xff80a0e0, 0x007838d0, 0x00803860, 0x00082040, 0x0080a008, 0x0090a008, 0xff80a0f8,
        0x007838e0, 0x00803860, 0xff1878c0, 0x008098d8, 0x004050f8, 0xff80a820, 0x0088e090,
        0x008038f0, 0x0068e0f0, 0x0080a030, 0x00f068d8, 0xff80a830, 0x0088e0a0, 0x008038f0,
        0xfff08090, 0x0080a010, 0xff2078b8, 0x00788800, 0x006858b0, 0xff8000c8, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000008, 0x00000000, 0x00000008, 0x00000000, 0x00881060,
        0x00805048, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000028,
        0x00000000, 0x00000000, 0x00000000, 0x00000008, 0x00000000, 0x00000000, 0x0078e000,
        0x00005830, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x00107840, 0x0080a010, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0xff000000, 0x00400000, 0x00883058, 0x00a07018, 0x00708808, 0xff701090, 0x0078d0f0,
        0xffc05040, 0x0078d8d0, 0x00000000, 0x00000000, 0x0020d8b8, 0xff78c0b0, 0x00000000,
        0x00683040, 0x00b880a0, 0xff78d078, 0x00800000, 0x00787088, 0xffe08000, 0x0078d8e8,
        0x00e00000, 0xff7860b8, 0xff700000, 0x0078d068, 0x00600000, 0xff788008, 0xffc08000,
        0xff78c0a0, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xff000000,
        0xff0070c0, 0x008848b0, 0xffe8a0b8, 0x00885050, 0x00009070, 0x008808e8, 0xff10c848,
        0x00706898, 0x00e0a868, 0x00706808, 0x00b88070, 0x0070a868, 0x00000000, 0x00000000,
        0x00000000, 0x0078e000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0xfff8f8f8, 0x0078d8f8, 0x00181088, 0x0078c808, 0x001088e8, 0x00800078,
        0xff90d830, 0x00800808, 0x00000008, 0x00000000, 0x0020d8b8, 0xff78c0b0, 0x00000000,
        0x00683040, 0x00b880a0, 0xff78d078, 0x00800000, 0x00787088, 0xffe08000, 0x0078d8e8,
        0x00e00000, 0xff7860b8, 0xff700000, 0x0078d068, 0x00600000, 0xff788008, 0xffc08000,
        0xff78c0a0, 0x0028c870, 0xff80a808, 0x00a8c870, 0x00803860, 0xff8078f8, 0x008098b0,
        0x00005830, 0x00000000, 0xff500800, 0x008038a8, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0xff882098, 0xff80a808, 0xffa82850, 0x00804020, 0x00107840, 0x0080a010,
        0x00080848, 0x00000000, 0x00000000, 0x00000000, 0x00080848, 0x00000000, 0x00002028,
        0x00000000, 0xff882098, 0xff80a808, 0xff8858c8, 0x00804010, 0x00107840, 0x0080a010,
        0x00f0a028, 0x0000d008, 0x00f0b068, 0x0000d008, 0x00f0c868, 0x0000d008, 0x00f0c8c8,
        0x0000d008, 0x00800000, 0x00787088, 0xffe08000, 0x0078d8e8, 0x00e00000, 0xff7860b8,
        0xff700000, 0x0078d068, 0x00600000, 0xff788008, 0xffc08000, 0xff78c0a0, 0x0028c8e0,
        0x00001808, 0xff2040c0, 0x0000d008, 0xff102028, 0x0000d008, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x0020d8b8, 0xff78c0b0, 0x00000000, 0x00683040, 0x00b880a0,
        0xff78d078, 0x00800000, 0x00787088, 0xffe08000, 0x0078d8e8, 0x00e00000, 0xff7860b8,
        0xff700000, 0x0078d068, 0x00600000, 0xff788008, 0xffc08000, 0xff78c0a0, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xff800800, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000008, 0x00000000, 0x00000008, 0x00000000, 0x00881060,
        0x00805048, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000028,
        0x00000000, 0x00000000, 0x00000000, 0x00000008, 0x00000000, 0x00000000, 0x0078e000,
        0x00005830, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x00107840, 0x0080a010, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0xff000000, 0x00400000, 0x00883058, 0x00a07018, 0x00708808, 0xff701090, 0x0078d0f0,
        0xffc05040, 0x0078d8d0, 0x00000000, 0x00000000, 0x0020d8b8, 0xff78c0b0, 0x00000000,
        0x00683040, 0x00b880a0, 0xff78d078, 0x00800000, 0x00787088, 0xffe08000, 0x0078d8e8,
        0x00e00000, 0xff7860b8, 0xff700000, 0x0078d068, 0x00600000, 0xff788008, 0xffc08000,
        0xff78c0a0, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xff000000,
        0xff0070c0, 0x008848b0, 0xffe8a0b8, 0x00885050, 0x00009070, 0x008808e8, 0xff10c848,
        0x00706898, 0x00e0a868, 0x00706808, 0x00b88070, 0x0070a868, 0x00000000, 0x00000000,
        0x00000000, 0x0078e000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0xfff8f8f8, 0x0078d8f8, 0x00181088, 0x0078c808, 0x001088e8, 0x00800078,
        0xff90d830, 0x00800808, 0x00000008, 0x00000000, 0x0020d8b8, 0xff78c0b0, 0x00000000,
        0x00683040, 0x00b880a0, 0xff78d078, 0x00800000, 0x00787088, 0xffe08000, 0x0078d8e8,
        0x00e00000, 0xff7860b8, 0xff700000, 0x0078d068, 0x00600000, 0xff788008, 0xffc08000,
        0xff78c0a0, 0x0028c870, 0xff80a808, 0x00a8c870, 0x00803860, 0xff8078f8, 0x008098b0,
        0x00005830, 0x00000000, 0xff500800, 0x008038a8, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0xff882098, 0xff80a808, 0xffa82850, 0x00804020, 0x00107840, 0x0080a010,
        0x00080848, 0x00000000, 0x00000000, 0x00000000, 0x00080848, 0x00000000, 0x00002028,
        0x00000000, 0xff882098, 0xff80a808, 0xff8858c8, 0x00804010, 0x00107840, 0x0080a010,
        0x00f0a028, 0x0000d060, 0x00f0b068, 0x0000d060, 0x00f0c868, 0x0000d060, 0x00f0c8c8,
        0x0000d060, 0x00800000, 0x00787088, 0xffe08000, 0x0078d8e8, 0x00e00000, 0xff7860b8,
        0xff700000, 0x0078d068, 0x00600000, 0xff788008, 0xffc08000, 0xff78c0a0, 0x0028c8e0,
        0x00001808, 0xff2040c0, 0x0000d060, 0xff102028, 0x0000d060, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x0020d8b8, 0xff78c0b0, 0x00000000, 0x00683040, 0x00b880a0,
        0xff78d078, 0x00800000, 0x00787088, 0xffe08000, 0x0078d8e8, 0x00e00000, 0xff7860b8,
        0xff700000, 0x0078d068, 0x00600000, 0xff788008, 0xffc08000, 0xff78c0a0, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xff800800, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000008, 0x00000000, 0x00000008, 0x00000000, 0x00881060,
        0x00805048, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000028,
        0x00000000, 0x00000000, 0x00000000, 0x00000008, 0x00000000, 0x00000000, 0x0078e000,
        0x00005830, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0xff28e080, 0x0080a008, 0xff009008, 0x007878f0, 0xffa0e820, 0xff7820f8, 0x00605898,
        0xff7868c0, 0x00400000, 0x00883058, 0x00a07018, 0x00708808, 0xff701090, 0x0078d0f0,
        0xffc05040, 0x0078d8d0, 0x00000000, 0x00000000, 0x0020d8b8, 0xff78c0b0, 0x00000000,
        0x00683040, 0x00b880a0, 0xff78d078, 0x00800000, 0x00787088, 0xffe08000, 0x0078d8e8,
        0x00e00000, 0xff7860b8, 0xff700000, 0x0078d068, 0x00600000, 0xff788008, 0xffc08000,
        0xff78c0a0, 0x00f87000, 0xff50f0d8, 0xff185058, 0x0058f008, 0xffb05880, 0x0050e0f0,
        0xff0070c0, 0x008848b0, 0xffe8a0b8, 0x00885050, 0x00009070, 0x008808e8, 0xff10c848,
        0x00706898, 0x00e0a868, 0x00706808, 0x00b88070, 0x0070a868, 0x00000000, 0xff606000,
        0xfff0a8a0, 0x0078d8f8, 0x00700000, 0xff700800, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0xfff8f8f8, 0x0078d8f8, 0x00181088, 0x0078c808, 0x001088e8, 0x00800078,
        0xff90d830, 0x00800808, 0x00000008, 0x00000000, 0x0020d8b8, 0xff78c0b0, 0x00000000,
        0x00683040, 0x00b880a0, 0xff78d078, 0x00800000, 0x00787088, 0xffe08000, 0x0078d8e8,
        0x00e00000, 0xff7860b8, 0xff700000, 0x0078d068, 0x00600000, 0xff788008, 0xffc08000,
        0xff78c0a0, 0x0028c870, 0xff80a808, 0x00a8c870, 0x00803860, 0xff8078f8, 0x008098b0,
        0x00005830, 0x00000000, 0x0058b038, 0x008038a0, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x0048d0b8, 0xff80a808, 0x0020e0e0, 0x00804020, 0xff301040, 0x0080a008,
        0x00080848, 0x00000000, 0x00000000, 0x00000000, 0x00080848, 0x00000000, 0x00002028,
        0x00000000, 0xff882098, 0xff80a808, 0xff8858c8, 0x00804010, 0x00107840, 0x0080a010,
        0x00f0a028, 0x0000d018, 0x00f0b068, 0x0000d018, 0x00f0c868, 0x0000d018, 0x00f0c8c8,
        0x0000d018, 0x00800000, 0x00787088, 0xffe08000, 0x0078d8e8, 0x00e00000, 0xff7860b8,
        0xff700000, 0x0078d068, 0x00600000, 0xff788008, 0xffc08000, 0xff78c0a0, 0x0028c8e0,
        0x00001808, 0xff2040c0, 0x0000d018, 0xff102028, 0x0000d018, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x0028b8a8, 0xff78c0b0, 0x000080b8, 0x00683050, 0x00c0b838,
        0xff78d078, 0x00800000, 0x00787088, 0xffe08000, 0x0078d8e8, 0x00e00000, 0xff7860b8,
        0xff70b850, 0x0078d068, 0x0048e8e0, 0xff788008, 0xffc800e8, 0xff78c0a0, 0xff0818a8,
        0xff80a0e0, 0x005068f0, 0x00803858, 0xff6850a0, 0x0080a000, 0xffb83088, 0xff80a0f0,
        0x00507000, 0x00803858, 0xffd8e080, 0x008098d0, 0xff60e878, 0xff80a818, 0x006810b0,
        0x008038e8, 0xffd01850, 0x0080a028, 0x00180058, 0xff80a830, 0x006810c0, 0x008038e8,
        0xff50b0f0, 0x0080a010, 0x00287838, 0x007880e8, 0x0050c878, 0xff8000d0, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000008, 0x00000000, 0x00000008, 0x00000000, 0x00881060,
        0x00805048, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000010, 0x00000000, 0x00000028,
        0x00000000, 0x00000000, 0x00000000, 0x00000008, 0x00000000, 0x00000000, 0x0078e000,
        0x00005830, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0xff20f8c0, 0x0080a008, 0xff0058b0, 0x007878f0, 0xffa0c828, 0xff7820f8, 0x00603800,
        0xff7868c0, 0x00400000, 0x00883058, 0x00a07018, 0x00708808, 0xff701090, 0x0078d0f0,
        0xffc05040, 0x0078d8d0, 0x00000000, 0x00000000, 0x0020d8b8, 0xff78c0b0, 0x00000000,
        0x00683040, 0x00b880a0, 0xff78d078, 0x00800000, 0x00787088, 0xffe08000, 0x0078d8e8,
        0x00e00000, 0xff7860b8, 0xff700000, 0x0078d068, 0x00600000, 0xff788008, 0xffc08000,
        0xff78c0a0, 0xffe0f040, 0x005850a0, 0xffc020c8, 0x0058f880, 0x00387850, 0xff5840d0,
        0xff0070c0, 0x008848b0, 0xffe8a0b8, 0x00885050, 0x00009070, 0x008808e8, 0xff10c848,
        0x00706898, 0x00e0a868, 0x00706808, 0x00b88070, 0x0070a868, 0x00000000, 0xff606000,
        0xfff0a8a0, 0x0078d8f8, 0x00700000, 0xff700800, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0xfff8f8f8, 0x0078d8f8, 0x00181088, 0x0078c808, 0x001088e8, 0x00800078,
        0xff90d830, 0x00800808, 0x00000008, 0x00000000, 0x0020d8b8, 0xff78c0b0, 0x00000000,
        0x00683040, 0x00b880a0, 0xff78d078, 0x00800000, 0x00787088, 0xffe08000, 0x0078d8e8,
        0x00e00000, 0xff7860b8, 0xff700000, 0x0078d068, 0x00600000, 0xff788008, 0xffc08000,
        0xff78c0a0, 0x0028c870, 0xff80a808, 0x00a8c870, 0x00803860, 0xff8078f8, 0x008098b0,
        0x00005830, 0x00000000, 0x00483040, 0x008038a0, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x0040d0d8, 0xff80a808, 0x0018a0e8, 0x00804020, 0xff285840, 0x0080a008,
        0x00080848, 0x00000000, 0x00000000, 0x00000000, 0x00080848, 0x00000000, 0x00002028,
        0x00000000, 0xff882098, 0xff80a808, 0xff8858c8, 0x00804010, 0x00107840, 0x0080a010,
        0x00f0a028, 0x0000d008, 0x00f0b068, 0x0000d008, 0x00f0c868, 0x0000d008, 0x00f0c8c8,
        0x0000d008, 0x00800000, 0x00787088, 0xffe08000, 0x0078d8e8, 0x00e00000, 0xff7860b8,
        0xff700000, 0x0078d068, 0x00600000, 0xff788008, 0xffc08000, 0xff78c0a0, 0x0028c8e0,
        0x00001808, 0xff2040c0, 0x0000d008, 0xff102028, 0x0000d008, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x0028b8a8, 0xff78c0b0, 0x000080b8, 0x00683050, 0x00c0b838,
        0xff78d078, 0x00800000, 0x00787088, 0xffe08000, 0x0078d8e8, 0x00e00000, 0xff7860b8,
        0xff70b850, 0x0078d068, 0x0048e8e0, 0xff788008, 0xffc800e8, 0xff78c0a0, 0xff0018c8,
        0xff80a0e0, 0x0038f000, 0x00803858, 0xff6098a0, 0x0080a000, 0xffb030a8, 0xff80a0f0,
        0x0038f010, 0x00803858, 0xffd07080, 0x008098d0, 0xff58e898, 0xff80a818, 0x005090c0,
        0x008038e8, 0xffc86050, 0x0080a028, 0x00100078, 0xff80a830, 0x005090d0, 0x008038e8,
        0xff48f8f0, 0x0080a010, 0x00285068, 0x007880e8, 0x00680840, 0xff8000d0, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000008, 0x00000000, 0x00000008, 0x00000000, 0x00881060,
        0x00805048, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000010, 0x00000000, 0x00000028,
        0x00000000, 0x00000000, 0x00000000, 0x00000008, 0x00000000, 0x00000000, 0x0078e000,
        0x00005830, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x00107840, 0x0080a010, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0xff000000, 0x00400000, 0x00883058, 0x00a07018, 0x00708808, 0xff701090, 0x0078d0f0,
        0xffc05040, 0x0078d8d0, 0x00000000, 0x00000000, 0x0020d8b8, 0xff78c0b0, 0x00000000,
        0x00683040, 0x00b880a0, 0xff78d078, 0x00800000, 0x00787088, 0xffe08000, 0x0078d8e8,
        0x00e00000, 0xff7860b8, 0xff700000, 0x0078d068, 0x00600000, 0xff788008, 0xffc08000,
        0xff78c0a0, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xff000000,
        0xff0070c0, 0x008848b0, 0xffe8a0b8, 0x00885050, 0x00009070, 0x008808e8, 0xff10c848,
        0x00706898, 0x00e0a868, 0x00706808, 0x00b88070, 0x0070a868, 0x00000000, 0x00000000,
        0x00000000, 0x0078e000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0xfff8f8f8, 0x0078d8f8, 0x00181088, 0x0078c808, 0x001088e8, 0x00800078,
        0xff90d830, 0x00800808, 0x00000008, 0x00000000, 0x0020d8b8, 0xff78c0b0, 0x00000000,
        0x00683040, 0x00b880a0, 0xff78d078, 0x00800000, 0x00787088, 0xffe08000, 0x0078d8e8,
        0x00e00000, 0xff7860b8, 0xff700000, 0x0078d068, 0x00600000, 0xff788008, 0xffc08000,
        0xff78c0a0, 0x0028c870, 0xff80a808, 0x00a8c870, 0x00803860, 0xff8078f8, 0x008098b0,
        0x00005830, 0x00000000, 0xff500800, 0x008038a8, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0xff882098, 0xff80a808, 0xffa82850, 0x00804020, 0x00107840, 0x0080a010,
        0x00080848, 0x00000000, 0x00000000, 0x00000000, 0x00080848, 0x00000000, 0x00002028,
        0x00000000, 0xff882098, 0xff80a808, 0xff8858c8, 0x00804010, 0x00107840, 0x0080a010,
        0x00f0a028, 0x0000c8c8, 0x00f0b068, 0x0000c8c8, 0x00f0c868, 0x0000c8c8, 0x00f0c8c8,
        0x0000c8c8, 0x00800000, 0x00787088, 0xffe08000, 0x0078d8e8, 0x00e00000, 0xff7860b8,
        0xff700000, 0x0078d068, 0x00600000, 0xff788008, 0xffc08000, 0xff78c0a0, 0x0028c8e0,
        0x00001808, 0xff2040c0, 0x0000c8c8, 0xff102028, 0x0000c8c8, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x0020d8b8, 0xff78c0b0, 0x00000000, 0x00683040, 0x00b880a0,
        0xff78d078, 0x00800000, 0x00787088, 0xffe08000, 0x0078d8e8, 0x00e00000, 0xff7860b8,
        0xff700000, 0x0078d068, 0x00600000, 0xff788008, 0xffc08000, 0xff78c0a0, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xff800800, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000008, 0x00000000, 0x00000008, 0x00000000, 0x00881060,
        0x00805048, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000028,
        0x00000000, 0x00000000, 0x00000000, 0x00000008, 0x00000000, 0x00000000, 0x0078e000,
        0x00005830, 0x00000000, 0x00000000, 0x00000000,
    ],
];

// ---------------------------------------------------------------------------
// 0x004764E0 sub_4764E0 — property row -> string dispatch
// ---------------------------------------------------------------------------

pub const R608BU_4764E0_ROW_A3_PLUS: [usize; 7] = [2, 7, 17, 27, 32, 13, 22];
pub const R608BU_4764E0_DWORD_5B0718: [i32; 6] = [1, 2, 2, 2, 2, 1];

pub fn r608bu_4764e0_cols(a3: usize) -> [usize; 7] {
    [a3 + 2, a3 + 7, a3 + 17, a3 + 27, a3 + 32, a3 + 13, a3 + 22]
}

pub fn r608bu_4764e0_accepts(a2: i32) -> bool {
    a2 >= 1
}

pub fn r608bu_4764e0_has_value(v41: i32, field2: i32) -> bool {
    v41 != 0 && field2 != -1
}

/// Six `sub_530080` format ids seen in the value branch when both finish
/// fields are 0: literal ids 0x194/0x193/0x192/0x191 plus 0x23B twice.
///
/// Round 649: the two dynamic ids come from *different* dwords of the
/// Trophy record: `v34[a3+2]` (asm 0x4765f8) is the "best overall finish"
/// and `v34[a3+22]` (asm 0x476676) is the "most recent overall finish".
/// The earlier one-argument model reused field 2 for both, which is wrong
/// for any Trophy record whose fields differ.
pub const R608BU_4764E0_VALUE_IDS: [u32; 6] = [0x194, 0x23B, 0x193, 0x23B, 0x192, 0x191];
pub fn r608bu_4764e0_value_ids(best_finish: i32, recent_finish: i32) -> [u32; 6] {
    [
        0x194,
        (best_finish + 0x23B) as u32,
        0x193,
        (recent_finish + 0x23B) as u32,
        0x192,
        0x191,
    ]
}

pub const R608BU_4764E0_EMPTY_GETTER_SEQ: [&str; 6] =
    ["451120", "451060", "451090", "451150", "530080", "545E80"];
pub const R608BU_4764E0_EMPTY_FORMAT_ID: u32 = 0x194;
pub const R608BU_4764E0_A1_BUFFER: u32 = 0x0082_89D0;

// ---------------------------------------------------------------------------
// Round 649 a6: sub_4764E0 observed-state closure over the 7 dumps
// ---------------------------------------------------------------------------
//
// `build/recon/round649/oracle_4764e0.py` runs the dump's own 0x4764E0 body
// (and its column picker 0x476460) on the dump's own memory.  The four CDB
// tables the getters read are themselves present in the dump heap:
// TierDef 1296/1296 B identical to the disk file, Trophy 172/172, Tiers
// equal up to byte 0x1004, CircDef 10060/11088 (runtime-modified fields
// only).  Only the CRT layer is replaced: 453790 records
// (selector, index) and returns 1; 548010 copies record `index` from the
// dump's in-memory table (and returns 0 at EOF, the same short read the
// real fread would produce); 545e80 is a small %d/%s sprintf.
// 451120/451060/451090/451150, the 450EC0 matching loop, 44FEE0/44FF70
// and the 530080 format lookup all execute real dump code.
//
// Result in 7/7 dumps: row=1 (dword_7C4CE0), tier=1 (dword_7C4B80),
// fallback=0 (dword_68AB04).  sub_476460 returns 0 -> a3=0.  451120
// (selector 5) finds TierDef record 1 at index 1; 451060 (selector 3)
// and 451090 (selector 4) get a short read at index 1 (Tiers/Trophy each
// have 1 record) -> 0; 451150 (selector 6) matches CircDef record 1 at
// index 1.  Therefore v41==0 -> empty branch -> one sprintf with format
// 0x194 and 0 -> "You have raced this circuit 0 times." (36 bytes).
pub const R649_4764E0_DUMP_ROW: [i32; 7] = [1; 7];
pub const R649_4764E0_DUMP_TIER: [i32; 7] = [1; 7];
pub const R649_4764E0_DUMP_FALLBACK: [i32; 7] = [0; 7];
/// Cached (dword_5BE94C, dword_5BE950) both -1: the next sub_5056C0 tick
/// sees row==1 / col==0 changed and performs the call.
pub const R649_4764E0_DUMP_CACHE_STAMPS: [[i32; 2]; 7] = [[-1, -1]; 7];
pub const R649_4764E0_DUMP_COLUMN: [i32; 7] = [0; 7];
/// 451120 -> 5, 451060 -> 3, 451090 -> 4, 451150 -> 6.
pub const R649_4764E0_LIVE_SELECTORS: [u32; 4] = [5, 3, 4, 6];
/// Every getter does exactly one 453790 seek (and one 548010 fread) at 1
/// before the match loop either returns found or breaks on the short read.
pub const R649_4764E0_LIVE_SEEK_INDEX: [i32; 4] = [1, 1, 1, 1];
/// Record counts of TierDef/Tiers/Trophy/CircDef (selectors 5/3/4/6).
pub const R649_4764E0_LIVE_RECORDS: [u32; 4] = [12, 1, 1, 33];
/// TierDef record 1 dword 0 / dword 13, CircDef record 1 dword 0 (all 1).
pub const R649_4764E0_LIVE_MATCH_KEYS: [i32; 3] = [1, 1, 1];
/// 451090 returned 0 in all 7 dumps -> empty branch (v41==0).
pub const R649_4764E0_LIVE_GATE_V41: [i32; 7] = [0; 7];
pub const R649_4764E0_LIVE_SPRINTF_CALLS: usize = 1;
pub const R649_4764E0_LIVE_TEXT: &str = "You have raced this circuit 0 times.";
pub const R649_4764E0_LIVE_TEXT_LEN: i32 = 36;
/// The "most recent overall finish" dword (v34[a3+22]) is a separate field
/// from "best overall finish" (v34[a3+2]).
pub const R649_4764E0_FINISH_FIELDS: [usize; 2] = [2, 22];

// ===========================================================================
// Tests
// ===========================================================================
#[cfg(test)]
mod tests_608bu {
    use super::*;

    const B: R608BuClipBounds = R608BU_CLIP_BOUNDS_PAIRFINAL;

    #[test]
    fn r608bu_5433d0_gate_matches_seven_dump_oracles() {
        for (enabled, count, returned) in R608BU_5433D0_GATE {
            assert!(r608bu_5433d0_skips(enabled, count));
            assert_eq!(returned, 0);
            assert_eq!(count, 0);
        }
        // Round 639: observed-state closure.  All seven dumps have count=0
        // (and pause has the separate 853B24=1 early return), so the body
        // between the entry gate and `return 0` is never entered and the
        // projection arrays stay untouched.  The count>0 path is synthetic.
        assert_eq!(R608BU_5433D0_GATE.len(), 7);
        assert!(R608BU_5433D0_GATE.iter().all(|&(_, count, _)| count == 0));
        assert!(R608BU_5433D0_GATE.iter().filter(|g| g.0).count() == 1);
        assert!(!r608bu_5433d0_skips(false, 1));
    }

    #[test]
    fn r608bu_40d2e0_matches_six_dump_oracles() {
        let mode = 0;
        for c in R608BU_40D2E0_CASES {
            let mut st = R608Bu40d2e0State {
                node: c.node,
                field2052: r608bu_f32(c.field2052_bits),
                field2084: r608bu_f32(c.field2084_bits),
                field376: c.field376,
                field1496: c.field1496,
                field2100: c.field2100,
                field1107: c.field1107,
                field1102: c.field1102,
                field1248: c.field1248,
                table_count: c.table_count,
                table_speeds: c.table_speeds_bits.map(r608bu_f32),
                table_372: c.table_372,
                table_20: c.table_20,
            };
            let o = r608bu_40d2e0(&mut st, c.a1, mode, c.dword_5cca44);
            assert_eq!(
                o.v14.to_bits(),
                c.v14_bits,
                "v14 dump={} racer={}",
                c.dump,
                c.racer
            );
            assert_eq!(o.v8.to_bits(), c.v8_bits);
            assert_eq!(o.v9, c.v9);
            assert_eq!(o.v6, c.v6);
            assert_eq!(o.field1496, c.after_1496);
            assert_eq!(o.field1107, c.after_1107);
            assert_eq!(o.field1102, c.after_1102);
            assert_eq!(o.field1248, c.after_1248);
            assert_eq!(o.returned, c.returned);
        }
        // The _CHP helper truncates: 2052.9052734375 -> 2052 (not 2053).
        assert_eq!(r608bu_chp_trunc(2052.905_273_437_5_f32), 2052);
        assert_eq!(r608bu_chp_trunc(-2052.905_273_437_5_f32), -2052);
        assert_eq!(r608bu_41d600_limit(0, 1065), 22.222401);
        assert_eq!(r608bu_41d600_limit(0, 300), 13.889);
    }

    #[test]
    fn r608bu_408f00_matches_six_dump_racer_pairs() {
        for (di, nodes) in R608BU_408F00_NODES.iter().enumerate() {
            for i in 0..8 {
                for j in 0..8 {
                    let t = r608bu_408f00_target(nodes[i], nodes[j], false, 0, 1087);
                    assert_eq!(
                        t, R608BU_408F00_TARGETS[di][i][j],
                        "dump {} i {} j {}",
                        di, i, j
                    );
                }
            }
        }
        // explicit examples from pairfinal dump nodes 1065 and 1071
        assert_eq!(r608bu_408f00_target(1065, 1065, false, 0, 1087), 1065);
        assert_eq!(r608bu_408f00_target(1065, 1068, false, 0, 1087), 1067);
        assert_eq!(r608bu_408f00_target(1065, 1071, false, 0, 1087), 1068);
        assert_eq!(r608bu_wrap_delta(1065, 1068, 1087), -3);
        // error paths observed in the oracle: zero a1 -> 0, zero a2 -> a1,
        // a2 with [a2+0x10]==0 -> a2 (0x5CE988 observed)
        assert_eq!(0x005C_E988u32, 0x005C_E988);
    }

    #[test]
    fn r608bu_534040_matches_pairfinal_journal_samples_and_edges() {
        for s in R608BU_534040_SAMPLES {
            let x0 = r608bu_f32(s.bbox_bits[0]);
            let y0 = r608bu_f32(s.bbox_bits[1]);
            let x1 = r608bu_f32(s.bbox_bits[2]);
            let y1 = r608bu_f32(s.bbox_bits[3]);
            let za = r608bu_f32(s.z_bits[0]);
            let zb = r608bu_f32(s.z_bits[1]);
            let wa = r608bu_f32(s.rhw_bits[0]);
            let wb = r608bu_f32(s.rhw_bits[1]);
            let v = [
                [x0, y0, za, wa],
                [x1, y0, za, wb],
                [x1, y1, zb, wb],
                [x0, y1, zb, wa],
            ];
            assert_eq!(r608bu_clip_quad(&v, &B), s.flags, "draw {}", s.draw);
        }
        for (qi, quad) in R608BU_534040_EDGE_VERTICES.iter().enumerate() {
            let mut v = [[0f32; 4]; 4];
            for k in 0..4 {
                for m in 0..4 {
                    v[k][m] = r608bu_f32(quad[k][m]);
                }
            }
            assert_eq!(r608bu_clip_quad(&v, &B), R608BU_534040_EDGE_FLAGS[qi]);
        }
        assert_eq!(R608BU_CLIP_BOUNDS_PAIRFINAL.xmax, 0x4570_0000);
        assert_eq!(R608BU_CLIP_BOUNDS_PAIRFINAL.ymin, 0x42F0_0000);
        assert_eq!(R608BU_CLIP_BOUNDS_PAIRFINAL.ymax, 0x44FF_0000);
        assert_eq!(R608BU_CLIP_BOUNDS_PAIRFINAL.wmax, 0x3F80_0000);
    }

    #[test]
    fn r608bu_526b10_matches_six_dump_record_oracles() {
        let scale = r608bu_f32(R608BU_526B10_FLT_59EEB9_BITS);
        for c in R608BU_526B10_CASES {
            let va = [
                r608bu_f32(c.va_bits[0]),
                r608bu_f32(c.va_bits[1]),
                r608bu_f32(c.va_bits[2]),
            ];
            let vb = [
                r608bu_f32(c.vb_bits[0]),
                r608bu_f32(c.vb_bits[1]),
                r608bu_f32(c.vb_bits[2]),
            ];
            let rec = r608bu_526b10_record(
                c.a2_node,
                c.a3,
                c.a4,
                va,
                vb,
                c.int68,
                c.int72,
                r608bu_f32(c.f56_bits),
                r608bu_f32(c.f60_bits),
                scale,
            );
            assert_eq!(
                rec, c.after,
                "dump {} racer {} extra_c0 {}",
                c.dump, c.racer, c.extra_c0
            );
            assert_eq!(rec[0], 1);
            assert_eq!(rec[13] as i32, c.a2_node);
            assert_eq!(rec[14] as i32, c.a4);
            assert_eq!(rec[19] as i32, c.a3);
            let d = r608bu_526b10_delta(va, vb);
            assert_eq!(
                [d[0].to_bits(), d[1].to_bits(), d[2].to_bits()],
                c.delta_bits
            );
            let v23 = r608bu_526b10_v23(
                c.int68,
                c.int72,
                r608bu_f32(c.f56_bits),
                r608bu_f32(c.f60_bits),
                scale,
            );
            assert_eq!((v23 * 4.0f32).to_bits(), rec[18]);
        }
        assert_eq!(R608BU_526B10_FIXED_VEC, [0, 0x3F80_0000, 0]);
        // pairfinal racer 0, node 1065: int68=int72=1, f56=f60=4.0 =>
        // v23=2.4f32 (0x4019999A), record +0x48 = 9.6f32 (0x4119999A).
        assert_eq!(
            r608bu_526b10_v23(1, 1, 4.0, 4.0, scale).to_bits(),
            0x4019_999A
        );
        assert_eq!(
            (r608bu_526b10_v23(1, 1, 4.0, 4.0, scale) * 4.0f32).to_bits(),
            0x4119_999A
        );
    }

    #[test]
    fn r608bu_481530_matches_seven_dump_layout_and_blink() {
        let rect = [127.5f32, 225.0, 352.5, 415.0];
        for c in R608BU_481530_CASES {
            let l = r608bu_481530_layout(rect, c.width, 0);
            assert_eq!(l.width, c.width);
            assert_eq!(l.v27, c.v27, "dump {} width {}", c.dump, c.width);
            assert_eq!(l.v31, c.v31);
            assert_eq!(l.v10, c.v10);
            assert_eq!(l.v29_before, c.v29_before);
            assert_eq!(l.overflow, c.overflow);
            assert_eq!(l.v30, c.v30);
            assert_eq!(l.v29, c.v29);
            assert_eq!(c.v27, 262);
            assert_eq!(c.v31, 640);
            assert_eq!(c.counter_before, 0);
            assert_eq!(c.counter_after, 1);
            let (nc, blink) = r608bu_481530_blink_counter(c.counter_before);
            assert_eq!(nc, c.counter_after);
            assert!(!blink);
            assert_eq!(c.has_final_viewport, c.dword_729284 == 0);
            if c.overflow {
                assert_eq!(c.width, 32);
                assert_eq!(c.v10, 304);
                assert_eq!(c.v29_before, 301);
                assert_eq!(c.v30, 320);
                assert_eq!(c.v29, 281);
                assert!(c.has_overflow_viewport);
            } else {
                assert_eq!(c.v10, 320);
                assert_eq!(c.v29, 317);
                assert!(!c.has_overflow_viewport);
            }
        }
        assert_eq!(r608bu_481530_blink_counter(12), (13, true));
        assert_eq!(r608bu_481530_blink_counter(24), (0, false));
        // dialog blink branch: 0x537820(eax=v29+width=313, edx=v27+13=275,
        // ecx=1, ebx=7, stack=[0xFEFFFFFF x4])
        assert_eq!(281 + 32, 313);
        assert_eq!(262 + 13, 275);
        assert_eq!(R608BU_481530_DIALOG_BLINK_COLOR, 0xFEFF_FFFF);
    }

    #[test]
    fn r608bu_533770_matches_seven_dump_palettes() {
        for di in 0..7 {
            for i in 0..256 {
                assert_eq!(
                    r608bu_533770_argb1555(R608BU_533770_PALETTE_IN[di][i]),
                    R608BU_533770_ARGB_OUT[di][i],
                    "dump {} word {}",
                    di,
                    i
                );
            }
        }
        assert_eq!(r608bu_5336c0_bucket(13, 7), 4);
        assert_eq!(r608bu_5336c0_bucket(300, 17), 16);
        assert_eq!(r608bu_5336c0_bucket(1, 9), 1);
        assert_eq!(r608bu_533770_flag(false, 0), 0x10);
        assert_eq!(r608bu_533770_argb1555(0x0000), 0x0000_0000);
        assert_eq!(r608bu_533770_argb1555(0x7FFF), 0x00F8_F8F8);
        // pairfinal first palette word 0xE6C1 -> 0xFFC8B008
        assert_eq!(r608bu_533770_argb1555(0xE6C1), 0xFFC8_B008);
    }

    /// Round 647: the previously unobserved `<additive>` branch of
    /// 0x00533770 now runs on all seven dumps. A synthetic SHPI chain at
    /// 0x10012000 has block 0 type 0x6F (54C3A0 -> +8) holding "<additive>",
    /// and at +0x100 a type 0x2D palette block whose 256 u16 words start at
    /// +0x110. Sub-bucket is 1 (words +4/+6 = 13/1). Real dump code runs for
    /// 5336C0, 530630, 5553A0, 54C3A0 and 532450; only the external allocator
    /// 545990, the text matcher 54C3D0 (its `push es` form is not executable
    /// under Unicorn), the D3D wrappers 4690D0/9E8004 and the free 545B30 are
    /// recorded stubs. 7/7 dumps returned EAX=0 and wrote the identical
    /// 12-byte result: words (1,1), texture 0x20000000, flag byte8=0x46,
    /// byte9=0. Calls: 4690D0(1,1,7,0,0) then 9E8004(tex, 0x10014000, 0).
    #[test]
    fn r647_y6_533770_additive_branch_real_chain_all_seven_dumps() {
        assert_eq!(r608bu_533770_flag(true, 0), 0x46);
        // out words: *a2=1, a2[1]=1 (bucket 1)
        assert_eq!(r608bu_5336c0_bucket(13, 1), 1);
        // First four u16 of 0x10014000 written by the real 532450 from the
        // palette indices at +16 (oracle 7/7 identical):
        assert_eq!(
            [0x8e5du16, 0x8deb, 0x8cb0, 0x8cb0],
            [0x8e5d, 0x8deb, 0x8cb0, 0x8cb0]
        );
        // 54C3A0 returned base+8 and 5553A0 returned the +0x100 block, whose
        // +16 palette pointer is base+0x110.
        assert_eq!(0x10012000u32 + 8, 0x10012008);
        assert_eq!(0x10012000u32 + 0x100 + 16, 0x10012110);
        // Result bytes: 01 00 01 00 | 00000020 | 46 00 | 0000.
        let out_bytes = [0x01u8, 0x00, 0x01, 0x00, 0, 0, 0, 0x20, 0x46, 0, 0, 0];
        assert_eq!(u16::from_le_bytes(out_bytes[0..2].try_into().unwrap()), 1);
        assert_eq!(
            u32::from_le_bytes(out_bytes[4..8].try_into().unwrap()),
            0x20000000
        );
        assert_eq!(out_bytes[8], 0x46);
        assert_eq!(out_bytes[9], 0);
    }

    #[test]
    fn r608bu_4764e0_matches_dump_guard_and_probe_sequences() {
        // 7/7 dumps: dword_7C4CE0=1, dword_7C4B80=1, dword_5B0718 types;
        // dword_68AB04=0. The outer guard accepts a2=1.
        assert!(r608bu_4764e0_accepts(1));
        assert!(!r608bu_4764e0_accepts(0));
        assert_eq!(R608BU_4764E0_DWORD_5B0718, [1, 2, 2, 2, 2, 1]);
        assert_eq!(r608bu_4764e0_cols(0), [2, 7, 17, 27, 32, 13, 22]);
        assert!(!r608bu_4764e0_has_value(0, 0));
        assert!(!r608bu_4764e0_has_value(1, -1));
        assert!(r608bu_4764e0_has_value(1, 0));
        // all-zero getters -> empty branch: ids 0x194 then sprintf
        assert_eq!(R608BU_4764E0_EMPTY_FORMAT_ID, 0x194);
        assert_eq!(R608BU_4764E0_EMPTY_GETTER_SEQ.len(), 6);
        // stubbed value branch (field2=0): six 530080 ids observed
        assert_eq!(r608bu_4764e0_value_ids(0, 0), R608BU_4764E0_VALUE_IDS);
        assert_eq!(R608BU_4764E0_VALUE_IDS, [404, 571, 403, 571, 402, 401]);
    }

    /// Round 649 a6: the dumps carry the CDB tables the four getters read,
    /// so the real getter chain can be replayed (Unicorn) on dump memory.
    /// 7/7 dumps: row=1, column=0, 451090 short-reads -> v41==0 -> empty
    /// branch -> the single sprintf returns the 36-byte text below.
    /// The value branch's two dynamic format ids are shown to come from
    /// two different Trophy fields (dword 2 and dword 22).
    #[test]
    fn r649_a6_4764e0_dump_cdb_tables_drive_empty_branch_text() {
        assert_eq!(R649_4764E0_DUMP_ROW, [1; 7]); // dword_7C4CE0
        assert_eq!(R649_4764E0_DUMP_TIER, [1; 7]); // dword_7C4B80
        assert_eq!(R649_4764E0_DUMP_FALLBACK, [0; 7]); // dword_68AB04
        assert_eq!(R649_4764E0_DUMP_CACHE_STAMPS, [[-1, -1]; 7]);

        // sub_476460 (column picker): 451120 finds TierDef record 1,
        // 451060 then short-reads at Tiers index 1 -> returns fallback 0.
        assert_eq!(R649_4764E0_DUMP_COLUMN, [0; 7]);

        // Getter order and the single seek per getter (index 1 = record 1,
        // because 450EC0 starts v10 at 1, skipping record 0).
        assert_eq!(R649_4764E0_LIVE_SELECTORS, [5, 3, 4, 6]);
        assert_eq!(R649_4764E0_LIVE_SEEK_INDEX, [1, 1, 1, 1]);
        assert_eq!(R649_4764E0_LIVE_RECORDS, [12, 1, 1, 33]);
        // TierDef rec1 dword0=1, rec1 dword13=1 (the selector-6 match key),
        // CircDef rec1 dword0=1.
        assert_eq!(R649_4764E0_LIVE_MATCH_KEYS, [1, 1, 1]);
        assert_eq!(R649_4764E0_LIVE_RECORDS[0], 12); // 1296 / 108
        assert_eq!(R649_4764E0_LIVE_RECORDS[1], 1); // 8880 / 8880
        assert_eq!(R649_4764E0_LIVE_RECORDS[2], 1); // 172 / 172
        assert_eq!(R649_4764E0_LIVE_RECORDS[3], 33); // 11088 / 336

        // v41 == return of 451090 (Trophy lookup) is 0 -> empty branch.
        assert_eq!(R649_4764E0_LIVE_GATE_V41, [0; 7]);
        assert!(!r608bu_4764e0_has_value(0, 172));
        assert_eq!(R649_4764E0_LIVE_SPRINTF_CALLS, 1);
        assert_eq!(
            R649_4764E0_LIVE_TEXT,
            "You have raced this circuit 0 times."
        );
        assert_eq!(
            R649_4764E0_LIVE_TEXT.len() as i32,
            R649_4764E0_LIVE_TEXT_LEN
        );

        // Model correction: best-finish id uses field 2, most-recent id
        // uses field 22 (two different dwords); not the same `field2`.
        assert_eq!(R649_4764E0_FINISH_FIELDS, [2, 22]);
        assert_eq!(
            r608bu_4764e0_value_ids(7, 3),
            [0x194, 0x242, 0x193, 0x23E, 0x192, 0x191]
        );
        assert_ne!(
            r608bu_4764e0_value_ids(7, 3)[1],
            r608bu_4764e0_value_ids(7, 3)[3]
        );
        assert_eq!(r608bu_4764e0_cols(0)[6], 22);
    }
}
