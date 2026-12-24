//! Round 607 Batch BP -- dump-numeric alignment of eight 2-caller helpers.
//!
//! Every number below is read from the seven sparse read-only dumps through
//! their `.full.bin.ranges.json` sidecars (pairfinal, gstatecheck,
//! gstatecheck2, inputlive, inputlive2, dialog, pause) or produced by the
//! Unicorn oracle (`build/recon/agent_round607/batch_bp/`) executing the
//! dumped x86-32 body against that same dump's memory.  Sparse VAs are never
//! indexed as `mmap[VA]`.
//!
//! | EA | function | dump observation |
//! |---|---|---|
//! | 0x00542610 | `sub_542610` | 7/7 0x8B1BA8=0 -> idiv remainder 0, clears 92/19200/800 B, returns 0 |
//! | 0x004D3250 | `sub_4D3250` | racer[0] 0x661D98; table kinds [4,1,1]; rect 0x7CB0CC [0,382,342,751]; quad (27,422.5,315,710.5); 3840x2160 |
//! | 0x00408730 | `sub_408730` | 8 racers road_node 1065..1086; node table 0x64F1A4; 3 look-ahead points x 8 racers x 2 dumps |
//! | 0x0051F800 | `sub_51F800` | 7/7 a1=0x855478 dwords zero and 0x741404=0 -> 4 line calls (2.7f, 0xFF00FFFF, 0,0,0,1), returns 0 |
//! | 0x004FDBF0 | `sub_4FDBF0` | 6/6 initialised dumps (racer 0x661D98) return 0; gear 2/1, engine 7300, 7 gears |
//! | 0x0054ECD0 | `sub_54ECD0` | 7/7 counter 5C4340=1, 5C4344=1, hwnd!=0, 9EDAB1=1; ++counter=2; a3 outlier -> 1, else -> Continue; cold-init persisted 9ED664=0x280 / 9ED668=0x1E0 / 9ED64C=1 and 29-entry message table (27 init registrations) |
//! | 0x004CFBE0 | `sub_4CFBE0` | 6/6 HUD dumps, racer 0/1/2 -> sub_4D4E80(eax=racer, edx=tick-512, ecx=1, ebx=0xFFC0C0C0, 5964/6006, 0xFF808080) |
//! | 0x005732E4 | `sub_5732E4` | 7/7 5C8E50=1, aBat=".bat", aComspec="COMSPEC"; host-process branch not executed in dump |
//!
//! No reference image, perceptual metric or parameter search is involved.
#![allow(dead_code)]

// ---------------------------------------------------------------------------
// Retail code pins: all eight bodies have the same SHA-256 in all seven dumps.
// verify_bp607.py re-reads each sparse dump and checks these pins.
// ---------------------------------------------------------------------------

pub const R607BP_CODE_SHA256: [&str; 8] = [
    "5a2215b046155f7cecd87f85e97997dfa63bb491e441853be3926b96b0a9a733",
    "69aba59bcdd1eeb5688f6912a28703717984c8adbce938db3345c961774693bf",
    "bed75e02189b601e4fcc31eb00f557ba31ad55969a76d50c83de38635bc780d9",
    "9606b9bcc7f8047bf20aa8034a4e796499df53be1a0d2649fdfc1dcc06e94df0",
    "5b0c76dee1b9eb01b5d89c88a9465e3650d684da457387ee2483cb063a9a0d60",
    "1082ff21d5801609206ffced2e146aef7660429a34aa83afd4f53603c4a46467",
    "e2507f25681f4301b32557c305c004808d135db172494c80994a9898529baec9",
    "627a04a6069189500cb3b120ff998f25645ce958a0dac902fd1e5c9ad54e6493",
];
pub const R607BP_CODE_EA: [u32; 8] = [
    0x0054_2610,
    0x004D_3250,
    0x0040_8730,
    0x0051_F800,
    0x004F_DBF0,
    0x0054_ECD0,
    0x004C_FBE0,
    0x0057_32E4,
];
pub const R607BP_CODE_LEN: [u32; 8] = [1183, 1149, 1138, 1097, 1069, 1069, 1061, 1052];

/// Dump order used by every per-dump table in this module.
pub const R607BP_DUMPS: [&str; 7] = crate::common::DUMPS;

#[inline]
fn r607bp_f32(bits: u32) -> f32 {
    f32::from_bits(bits)
}

// ===========================================================================
// 0x00542610 sub_542610 -- track table setup; observed selector dword_8B1BA8=0
// ===========================================================================

/// `(address, length)` of the three `sub_547C8C` zero-fills at 0x0054261B..0x00542643.
pub const R607BP_542610_CLEAR_RANGES: [(u32, u32); 3] =
    [(0x8B1BCC, 0x5C), (0x8B1C48, 0x4B00), (0x8C1648, 0x320)];

/// `dword_8B1BA8` in the seven dumps (all zero: the 92/19200/800-byte buffers
/// are already zero and the `dword_8B1BCC != 0` setup body is skipped).
pub const R607BP_542610_SELECTOR_ALL7: [i32; 7] = [0, 0, 0, 0, 0, 0, 0];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R607Bp542610Outcome {
    /// eax: signed quotient `dword_8B1BA8 / 3` (result).
    pub result: i32,
    /// remainder stored to `dword_8B1BCC`; nonzero gates the setup body.
    pub remainder: i32,
    /// `dword_8B1BA0` is zeroed unconditionally, then `dword_8B1BA4`.
    pub header_zeroed: bool,
}

/// Pure model of the observed path: `result = selector / 3` (x86 `idiv`
/// truncates toward zero, same as Rust `/`), `remainder = selector % 3`.
/// `header_zeroed` is always true: 0x00542648/4A store 0 to 0x8B1BA0/A4.
pub fn r607bp_542610(selector: i32) -> R607Bp542610Outcome {
    R607Bp542610Outcome {
        result: selector / 3,
        remainder: selector % 3,
        header_zeroed: true,
    }
}

// ===========================================================================
// 0x004FDBF0 sub_4FDBF0 -- gear-based HUD state selector (pure, no calls)
// ===========================================================================

/// Fields of racer[0] (`sub_43C660(0)` -> 0x661D98) and of its pointer at
/// `+1140` (0x66CAD8) that 0x004FDBF0 reads.  Every value comes from a dump.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct R607BpShiftState {
    /// u8 at racer+0x453 (`gear_1107`).
    pub gear_1107: u8,
    /// u8 at racer+0x46F; nonzero short-circuits to 2.
    pub flag_1135: u8,
    /// f32 at racer+0x4F4 (`factor_1268`).
    pub factor_1268: f32,
    /// f32 at racer+0x500 (`abs_1280`, passed through fabs).
    pub abs_1280: f32,
    /// i32 at racer+0x550 (`field_1360`, compared with 0.9f bits).
    pub field_1360: i32,
    /// f32 at racer+0x490 + 4*gear_count_12 (`speed_at_max_gear_1168[7]`).
    pub speed_at_max_gear_1168: f32,
    /// i32 at pointer+0x178 (7300 in all dumps).
    pub engine_limit_376: i32,
    /// i32 at pointer+0x0C (7 in all dumps).
    pub gear_count_12: i32,
    /// f32 at pointer+0x17C (93.055557 in all dumps).
    pub limit_380: f32,
    /// f32[8] at pointer+0x98 (ratios).
    pub ratios_152: [f32; 8],
}

/// Intermediate integers of the observed path, kept so tests can assert the
/// real dump-derived thresholds (v16 = 6084, v13 = 6388, v20 = 48/47/0).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R607BpShiftTerms {
    pub v16: i32,
    pub v13: i32,
    pub v20: i32,
    pub v21: i32,
    pub v22: i32,
    pub v23: i32,
    pub v24: i32,
    pub v14: i32,
    pub v12: i32,
}

pub fn r607bp_4fdbf0_terms(s: &R607BpShiftState) -> R607BpShiftTerms {
    let e = s.engine_limit_376;
    let gear = i32::from(s.gear_1107);
    let v16 = e - e / 6;
    // All dump operands are positive (7300), so the CFSHL sign-correction
    // idiom collapses to e - e/8; negative engine limits are not modelled.
    let v13 = e - e / 8;
    let v12 = (f64::from(e) * f64::from(s.speed_at_max_gear_1168) > f64::from(s.limit_380)) as i32;
    let v14 = if gear >= s.gear_count_12 - 1 - v12 {
        gear
    } else {
        gear + 1
    };
    let v23 = if gear <= 2 { gear } else { gear - 1 };
    let v24 = if gear <= 3 { gear } else { gear - 2 };
    let v20 = (s.factor_1268 * s.ratios_152[gear as usize]) as i32;
    let v21 = (s.factor_1268 * s.ratios_152[v23 as usize]) as i32;
    let v22 = (s.factor_1268 * s.ratios_152[v24 as usize]) as i32;
    R607BpShiftTerms {
        v16,
        v13,
        v20,
        v21,
        v22,
        v23,
        v24,
        v14,
        v12,
    }
}

/// Faithful port of 0x004FDBF0 for non-negative engine limits.  Returns are
/// the same ints the retail function returns: 0 (no change), 2 (short-circuit)
/// or the suggested gear v14/v23/v24.
pub fn r607bp_4fdbf0(s: &R607BpShiftState) -> i32 {
    let t = r607bp_4fdbf0_terms(s);
    let gear = i32::from(s.gear_1107);
    let e = s.engine_limit_376;
    let v17 = s.abs_1280.abs();
    let v15 = 0i32;
    if s.gear_1107 < 2 {
        return 0;
    }
    if s.flag_1135 != 0 {
        return 2;
    }
    if s.field_1360 <= 1_063_675_494 {
        let v18 = e as f32;
        if f64::from(t.v20).abs() <= f64::from(v18) {
            let v11 = e;
            let half = (v11 - (v11 >> 31)) >> 1;
            if half <= t.v21 || t.v23 != 2 {
                if t.v21 >= t.v16 {
                    return v15;
                }
                if t.v23 <= 2 {
                    return 0;
                }
                if (v17.to_bits() as i32) >= 1_036_831_949 {
                    return 0;
                }
            }
            if gear != t.v23 {
                return t.v23;
            }
            return v15;
        }
    }
    if t.v20 > t.v13 && gear < s.gear_count_12 - 1 - t.v12 {
        if gear != t.v14 {
            return t.v14;
        }
        return v15;
    }
    let half = (e - (e >> 31)) >> 1;
    let small = (v17.to_bits() as i32) < 1_028_443_341;
    if ((half > t.v22 && t.v24 == 2 && small) || (t.v22 < t.v16 && t.v24 > 2 && small))
        && gear != t.v24
    {
        return t.v24;
    }
    if half <= t.v21 || t.v23 != 2 || f64::from(v17) >= 0.05 {
        if t.v21 < t.v16 {
            if t.v23 <= 2 {
                return 0;
            }
            if (v17.to_bits() as i32) >= 1_028_443_341 {
                return 0;
            }
            return if gear == t.v23 { 0 } else { t.v23 };
        }
        return v15;
    }
    if gear == t.v23 {
        0
    } else {
        t.v23
    }
}

/// The six initialised races: gear and factor bits per dump (dialog has no
/// racer[0]; its +1140 pointer is 0 and the function is not callable there).
/// Order: pairfinal, gstatecheck, gstatecheck2, inputlive, inputlive2, pause.
pub const R607BP_4FDBF0_GEAR: [u8; 6] = [2, 1, 1, 2, 2, 1];
pub const R607BP_4FDBF0_FACTOR_BITS: [u32; 6] = [
    0x3e49_7306,
    0x0000_0000,
    0x0000_0000,
    0x3e45_efde,
    0x3e45_ef42,
    0x0000_0000,
];
/// Oracle return values (all zero) for those six dumps.
pub const R607BP_4FDBF0_RETURN: [i32; 6] = [0, 0, 0, 0, 0, 0];
/// Oracle terms v20 for the six dump states: 48, 0, 0, 47, 47, 0.
pub const R607BP_4FDBF0_V20: [i32; 6] = [48, 0, 0, 47, 47, 0];
pub const R607BP_4FDBF0_GEAR_COUNT: i32 = 7;
pub const R607BP_4FDBF0_ENGINE_LIMIT: i32 = 7300;
/// 0x42BA1C72 (93.055557f) for both pointer+0x17C and pointer+0x180.
pub const R607BP_4FDBF0_LIMIT_BITS: u32 = 0x42ba_1c72;
/// f32[8] at pointer+0x98 (pairfinal/gstatecheck/... identical).
pub const R607BP_4FDBF0_RATIO_BITS: [u32; 8] = [
    0xc360_d4ce,
    0x0000_0000,
    0x4374_67a1,
    0x4320_d20b,
    0x42ec_ffa4,
    0x42af_a205,
    0x428f_e45b,
    0x0000_0000,
];
/// f32[8] at racer+0x490; index 7 (pointer+0x0C) is 0x3C3A922C.
pub const R607BP_4FDBF0_W1168_BITS: [u32; 8] = [
    0x3c21_7974,
    0x0000_0000,
    0xbb91_beaf,
    0x3c23_d70a,
    0x3b86_1299,
    0x3bcb_c151,
    0x3c0a_432e,
    0x3c3a_922c,
];

fn r607bp_shift_state(gear: u8, factor_bits: u32) -> R607BpShiftState {
    let mut ratios = [0.0f32; 8];
    for (dst, bits) in ratios.iter_mut().zip(R607BP_4FDBF0_RATIO_BITS) {
        *dst = r607bp_f32(bits);
    }
    R607BpShiftState {
        gear_1107: gear,
        flag_1135: 0,
        factor_1268: r607bp_f32(factor_bits),
        abs_1280: 0.0,
        field_1360: 0,
        speed_at_max_gear_1168: r607bp_f32(R607BP_4FDBF0_W1168_BITS[7]),
        engine_limit_376: R607BP_4FDBF0_ENGINE_LIMIT,
        gear_count_12: R607BP_4FDBF0_GEAR_COUNT,
        limit_380: r607bp_f32(R607BP_4FDBF0_LIMIT_BITS),
        ratios_152: ratios,
    }
}

// ===========================================================================
// 0x004CFBE0 sub_4CFBE0 -- countdown / HUD timer branch -> sub_4D4E80 args
// ===========================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R607BpHudState {
    /// dword_853B5C (global tick).
    pub tick_853b5c: i32,
    /// dword_853B64 (lap/race start tick).
    pub lap_853b64: i32,
    /// dword_853B60 (race end tick; only read by the unobserved 7C4BF4==3 path).
    pub race_853b60: i32,
    /// dword_7C4B28 (5964 in races, 6006 in dialog/pause).
    pub dword_7c4b28: i32,
    /// dword_7C4BF4 (0 in all dumps; 3 selects a reset path not modelled).
    pub dword_7c4bf4: i32,
    pub dword_7c4ca0: i32,
    /// dword_7C4CF0 (0 -> direction -1 in 0x00408730).
    pub dword_7c4cf0: i32,
    /// dword_7C4BEC (0 in all dumps, selects extra timing table).
    pub dword_7c4bec: i32,
    /// racer[0]+0x1F8 flags (5 in all dumps).
    pub a2_flags_504: u32,
    /// racer[0]+0x2AC (0 in all dumps; 3 gates the special case).
    pub a2_684: i32,
    /// racer[0]+0x22C (lap split count; 0 in all dumps).
    pub a2_556: i32,
    /// racer[0]+0x230 (512 in all dumps).
    pub a2_560: i32,
    /// racer[0]+0x234.
    pub a2_564: i32,
    /// racer[0]+0x238, first four lap-split ticks (all zero in dumps).
    pub a2_times_568: [i32; 4],
    /// racer[0]+0x2A4.
    pub a2_676: i32,
}

/// Register + stack arguments the retail body passes to `sub_4D4E80`:
/// `eax`, `edx`, `ecx`, `ebx`, then stack `a5` and `a6`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R607Bp4d4e80Args {
    pub eax: i32,
    pub edx: i32,
    pub ecx: i32,
    pub ebx: u32,
    pub a5: i32,
    pub a6: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R607Bp4cfbe0Out {
    pub v12: i32,
    pub v13: i32,
    pub v14: i32,
    pub v15: i32,
    pub args: R607Bp4d4e80Args,
}

/// Port of the dump-observed `switch (*(u32*)(0x7C3D68+96*i+0x54)) == 2`
/// arm (all three configured rows have dword[21]=2; rows 3..8 are zeroed
/// and have dword[21]=0, which calls sub_4D0760 and is not modelled here).
/// Returns `None` for any other kind or when the unobserved tick-reset path
/// is selected (`7C4BF4==3`).
pub fn r607bp_4cfbe0(racer: i32, kind_dword21: i32, h: &R607BpHudState) -> Option<R607Bp4cfbe0Out> {
    if kind_dword21 != 2 {
        return None;
    }
    let tick = h.tick_853b5c;
    let mut v12 = if tick >= h.lap_853b64 {
        if (h.a2_flags_504 & 1) != 0 && h.a2_684 == 3 {
            h.a2_times_568[h.a2_556 as usize] // 564 + 4*(a2+556); same buffer as 568
        } else {
            tick - h.a2_560
        }
    } else {
        0
    };
    if h.dword_7c4bf4 == 3 && h.dword_7c4ca0 == 1 {
        v12 = tick - h.lap_853b64;
    }

    let mut v14: i32 = 0xff80_8080u32 as i32; // -8355712
    let mut v15 = 0i32;
    let mut v16 = i32::MAX;

    // case 2
    if ((h.a2_556 != 0 && tick - h.a2_560 < 192) || ((h.a2_flags_504 & 1) != 0 && h.a2_684 == 3))
        && v12 <= h.dword_7c4b28
    {
        v15 = 1;
    }
    for m in 0..h.a2_556 {
        let t = h.a2_times_568[m as usize];
        if t < v16 {
            v16 = t;
        }
    }
    let mut v13 = 0i32;
    if h.dword_7c4b28 != 0 {
        if h.a2_556 != 0 {
            v13 = if h.dword_7c4b28 >= v16 {
                v16
            } else {
                h.dword_7c4b28
            };
        } else {
            v13 = h.dword_7c4b28;
        }
    } else if h.a2_556 != 0 {
        v13 = v16;
    }
    if v13 < 2 {
        v13 = 0;
    }
    if h.dword_7c4bf4 == 3 {
        return None;
    }
    let args = if v15 != 0 && (tick & 0x10) != 0 {
        R607Bp4d4e80Args {
            eax: racer,
            edx: v12,
            ecx: 0,
            ebx: 0xffc0_c0c0,
            a5: 0,
            a6: 0,
        }
    } else {
        R607Bp4d4e80Args {
            eax: racer,
            edx: v12,
            ecx: 1,
            ebx: 0xffc0_c0c0,
            a5: v13,
            a6: v14,
        }
    };
    Some(R607Bp4cfbe0Out {
        v12,
        v13,
        v14,
        v15,
        args,
    })
}

/// Per-dump `(tick, dword_7C4B28, v12, v13)` for the six initialised HUD
/// snapshots.  `v12` is the tick delta and `v13/a5` is 5964 except pause.
pub const R607BP_4CFBE0_CASES: [(i32, i32, i32, i32); 6] = [
    (559, 5964, 47, 5964),
    (466, 5964, 0, 5964),
    (468, 5964, 0, 5964),
    (669, 5964, 157, 5964),
    (674, 5964, 162, 5964),
    (470, 6006, 0, 6006),
];
/// Variables in the table at 0x7C3D68 whose dword[21] is the switch selector.
pub const R607BP_4CFBE0_TABLE_KIND_ROW_0_TO_2: [i32; 3] = [2, 2, 2];
/// Table dword[22] (the one 0x004D3250 tests for 4): [4,1,1].
pub const R607BP_4D3250_TABLE_KIND_ROW_0_TO_2: [i32; 3] = [4, 1, 1];

// ===========================================================================
// 0x004D3250 sub_4D3250 -- HUD glyph/quad branch; observed racer rows 1 and 2
// ===========================================================================

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct R607Bp4d3250Input {
    /// table dword[22] of the selected 96-byte 0x7C3D68 row.
    pub kind_88: i32,
    /// table dword[1].
    pub table_a_4: i32,
    /// table dword[2].
    pub table_b_8: i32,
    /// dword_7C4BEC.
    pub dword_7c4bec: i32,
    /// f32 at racer[0]+0x43C (local_velocity_forward).
    pub racer_abs_1084_bits: u32,
    /// f32 at [racer[0]+0x474]+0x180 (93.055557f).
    pub limit_384_bits: u32,
    /// dword_853A98 (3840).
    pub screen_w: i32,
    /// dword_853A9C (2160).
    pub screen_h: i32,
    /// `sub_4CEED0(0, table_a_4, &rect)`: four raw dword bits at 0x7CB0CC.
    pub rect_bits: [u32; 4],
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct R607Bp4d3250Out {
    pub v35_bits: u32,
    pub v46_bits: u32,
    pub v47_bits: u32,
    pub v43_bits: u32,
    pub v44_bits: u32,
    pub left_bits: u32,
    pub top_bits: u32,
    pub right_bits: u32,
    pub bottom_bits: u32,
    /// [5BAEFC, 5BAF00, 5BAF1C, 5BAF20, 5BAF3C, 5BAF40, 5BAF5C, 5BAF60]
    /// for the v34==false style branch (0x3B000000 / 0x3E7A0000 swaps).
    pub style_bits: [u32; 8],
}

/// Dump constants flt_5998C3/C7/CB/CF/D3 and the observed rect/bounds.
pub const R607BP_4D3250_C3_BITS: u32 = 0x3f00_0000; // 0.5
pub const R607BP_4D3250_C7_BITS: u32 = 0x4200_0000; // 32.0
pub const R607BP_4D3250_CB_BITS: u32 = 0x3a99_999a; // 0.001171875
pub const R607BP_4D3250_CF_BITS: u32 = 0x3b08_8889; // 0.0020833334
pub const R607BP_4D3250_D3_BITS: u32 = 0x4280_0000; // 64.0
pub const R607BP_4D3250_RECT_BITS: [u32; 4] = [0x0000_0000, 0x43bf_0000, 0x43ab_0000, 0x443b_c000];
/// `globals_5baee0` first word after the call in every HUD dump (5BAEE4..48):
/// [top, left, bottom, left, bottom, right, top, right].
pub const R607BP_4D3250_QUAD_GLOBAL_BITS: [u32; 8] = [
    0x43d3_4000,
    0x41d7_fffc,
    0x4431_a000,
    0x41d7_fffc,
    0x4431_a000,
    0x439d_8000,
    0x43d3_4000,
    0x439d_8000,
];
/// The eight style words written on the v34==false branch, in address order
/// 5BAEFC,5BAF00,5BAF1C,5BAF20,5BAF3C,5BAF40,5BAF5C,5BAF60.
pub const R607BP_4D3250_STYLE_V34_FALSE: [u32; 8] = [
    0x3b00_0000,
    0x3b00_0000,
    0x3e7a_0000,
    0x3b00_0000,
    0x3e7a_0000,
    0x3e7a_0000,
    0x3b00_0000,
    0x3e7a_0000,
];
/// 4D2960 stack args captured at entry: v26, v25, v47, v46, 0xFF100020, 0.
pub const R607BP_4D3250_4D2960_STACK: [u32; 6] = [
    0x43bf_0000,
    0x0000_0000,
    0x43b8_8000,
    0x43ab_0000,
    0xff10_0020,
    0x0000_0000,
];
/// v35 (the value forwarded to 4D36D0 as a stack f32) for the six HUD dumps.
pub const R607BP_4D3250_V35_BITS: [u32; 6] = [
    0x3e21_28d2,
    0x0000_0000,
    0x0000_0000,
    0x3e1e_597f,
    0x3e1e_5901,
    0x0000_0000,
];

/// Port of the observed `(kind_88==1, table_a_4==0, table_b_8!=0)` branch,
/// i.e. racer rows 1 and 2.  Returns `None` for row 0 (kind 4 -> sub_4D3950)
/// and for the else-path (v33==false) which is not exercised by any dump.
pub fn r607bp_4d3250(inp: &R607Bp4d3250Input) -> Option<R607Bp4d3250Out> {
    if inp.kind_88 == 4 || inp.table_b_8 == 0 || inp.table_a_4 == 1 {
        return None;
    }
    let v33 = inp.kind_88 == 3 || inp.kind_88 == 1;
    let v34 = inp.kind_88 == 3 || inp.kind_88 == 2;
    if !v33 || v34 {
        return None;
    }
    let racer_abs = r607bp_f32(inp.racer_abs_1084_bits);
    let limit = r607bp_f32(inp.limit_384_bits);
    let v35 = if racer_abs.abs() >= limit {
        limit
    } else {
        racer_abs.abs()
    };

    let rect: [f32; 4] = [
        r607bp_f32(inp.rect_bits[0]),
        r607bp_f32(inp.rect_bits[1]),
        r607bp_f32(inp.rect_bits[2]),
        r607bp_f32(inp.rect_bits[3]),
    ];
    let v46 = (rect[2] - rect[0]) as f32;
    let v47 = (rect[3] - rect[1]) as f32;
    let c3 = r607bp_f32(R607BP_4D3250_C3_BITS);
    let c7 = r607bp_f32(R607BP_4D3250_C7_BITS);
    let cb = r607bp_f32(R607BP_4D3250_CB_BITS);
    let cf = r607bp_f32(R607BP_4D3250_CF_BITS);
    let d3 = r607bp_f32(R607BP_4D3250_D3_BITS);
    let sw = inp.screen_w;
    let sh = inp.screen_h;
    // x87 carries 80-bit intermediates; f64 is the closest stable Rust model
    // and rounds to the same f32 bit patterns for all six dump cases.
    let v43 =
        (f64::from(v47) * f64::from(c3) - f64::from(sw) * f64::from(c7) * f64::from(cb)) as f32;
    let v44 =
        (f64::from(c3) * f64::from(v46) - f64::from(c7) * f64::from(sh) * f64::from(cf)) as f32;
    let left = (f64::from(rect[0]) + f64::from(v44)) as f32;
    let top = (f64::from(rect[1]) + f64::from(v43)) as f32;
    let right = (f64::from(cb) * (f64::from(sw) * f64::from(d3)) + f64::from(left)) as f32;
    let bottom = (f64::from(cf) * (f64::from(d3) * f64::from(sh)) + f64::from(top)) as f32;
    Some(R607Bp4d3250Out {
        v35_bits: v35.to_bits(),
        v46_bits: v46.to_bits(),
        v47_bits: v47.to_bits(),
        v43_bits: v43.to_bits(),
        v44_bits: v44.to_bits(),
        left_bits: left.to_bits(),
        top_bits: top.to_bits(),
        right_bits: right.to_bits(),
        bottom_bits: bottom.to_bits(),
        style_bits: R607BP_4D3250_STYLE_V34_FALSE,
    })
}

// ===========================================================================
// 0x00408730 sub_408730 -- 3 look-ahead samples + second 3-node pass
// ===========================================================================

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct R607BpTrackNode {
    pub xyz_bits: [u32; 3],
    /// Node+0x24..0x2C basis vector.
    pub off_bits: [u32; 3],
    /// Node+0x3C f32 (4.0 or 4.5).
    pub scale_60_bits: u32,
    /// Node+0x48 i32 (1 for all sampled nodes).
    pub mult_72: i32,
}

impl Default for R607BpTrackNode {
    fn default() -> Self {
        Self {
            xyz_bits: [0; 3],
            off_bits: [0; 3],
            scale_60_bits: 0,
            mult_72: 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct R607Bp408730Out {
    /// sub_4302A0 stack arg 4 for the three look-ahead samples (wrap result).
    pub sample_nodes: [i32; 3],
    /// f32 x/y/z passed on the stack to sub_4302A0.
    pub samples: [[u32; 3]; 3],
    /// sub_522620 node index (edx) for the three second-pass calls.
    pub init_nodes: [i32; 3],
    /// sub_522620 `ebx` vector: [scale, 0.0, 0.0] as f32 bits.
    pub init_vec: [[u32; 3]; 3],
    /// `a1+0x200`: incremented only when sub_5225D0 returned non-null.
    pub count: i32,
    /// Return value left in eax after the second loop (2).
    pub ret: i32,
}

/// The 28 track nodes sampled by the pairfinal/inputlive oracles, read from
/// `[0x64F1A4]+84*i` (validated identical in both dumps, i in 0,1058..1085).
pub const R607BP_408730_NODES: [(i32, [u32; 3], [u32; 3], u32, i32); 28] = [
    (
        0,
        [0xbf66e200, 0xbd4bd000, 0x3ff3c880],
        [0xbf1a0000, 0x00000000, 0xbf480000],
        0x40900000,
        1,
    ),
    (
        1058,
        [0xc2d9a4b4, 0x413dbf60, 0x42a243f2],
        [0xbf060000, 0xbc800000, 0xbf560000],
        0x40800000,
        1,
    ),
    (
        1060,
        [0xc2ca4d80, 0x412a0520, 0x42984c66],
        [0xbf0a0000, 0x00000000, 0xbf540000],
        0x40800000,
        1,
    ),
    (
        1061,
        [0xc2c2bb38, 0x41208ac0, 0x429327ac],
        [0xbf0e0000, 0x00000000, 0xbf520000],
        0x40800000,
        1,
    ),
    (
        1062,
        [0xc2bb3642, 0x41170d20, 0x428def62],
        [0xbf100000, 0x00000000, 0xbf500000],
        0x40800000,
        1,
    ),
    (
        1063,
        [0xc2b3b14a, 0x410d8f80, 0x4288b716],
        [0xbf100000, 0x00000000, 0xbf500000],
        0x40800000,
        1,
    ),
    (
        1064,
        [0xc2ac3870, 0x41042690, 0x42836d20],
        [0xbf120000, 0x00000000, 0xbf4e0000],
        0x40800000,
        1,
    ),
    (
        1065,
        [0xc2a4cca0, 0x40f5a820, 0x427c204c],
        [0xbf140000, 0x00000000, 0xbf4c0000],
        0x40800000,
        1,
    ),
    (
        1066,
        [0xc29d61ba, 0x40e30620, 0x427163ac],
        [0xbf140000, 0x00000000, 0xbf4c0000],
        0x40800000,
        1,
    ),
    (
        1067,
        [0xc295f81a, 0x40d0f000, 0x42669ff4],
        [0xbf140000, 0x00000000, 0xbf4c0000],
        0x40800000,
        1,
    ),
    (
        1068,
        [0xc28e9044, 0x40bfa160, 0x425bd21c],
        [0xbf140000, 0x00000000, 0xbf4c0000],
        0x40800000,
        1,
    ),
    (
        1069,
        [0xc28728fa, 0x40ae8e60, 0x4251013c],
        [0xbf140000, 0x00000000, 0xbf4c0000],
        0x40800000,
        1,
    ),
    (
        1070,
        [0xc27f8360, 0x409d7b40, 0x42463060],
        [0xbf140000, 0x00000000, 0xbf4c0000],
        0x40800000,
        1,
    ),
    (
        1071,
        [0xc270b4cc, 0x408c6840, 0x423b5f80],
        [0xbf140000, 0x00000000, 0xbf4c0000],
        0x40800000,
        1,
    ),
    (
        1072,
        [0xc261e638, 0x4076aa80, 0x42308ea0],
        [0xbf140000, 0x00000000, 0xbf4c0000],
        0x40800000,
        1,
    ),
    (
        1073,
        [0xc2531480, 0x4055cc00, 0x4225be6c],
        [0xbf140000, 0x00000000, 0xbf4c0000],
        0x40800000,
        1,
    ),
    (
        1074,
        [0xc2443a6c, 0x40385500, 0x421af004],
        [0xbf140000, 0x00000000, 0xbf4c0000],
        0x40800000,
        1,
    ),
    (
        1075,
        [0xc2355dcc, 0x401d9100, 0x42101dcc],
        [0xbf140000, 0x00000000, 0xbf4c0000],
        0x40800000,
        1,
    ),
    (
        1076,
        [0xc2268e78, 0x4005a7c0, 0x42053318],
        [0xbf160000, 0x00000000, 0xbf4c0000],
        0x40800000,
        1,
    ),
    (
        1077,
        [0xc217c9f4, 0x3fe02200, 0x41f46900],
        [0xbf160000, 0x00000000, 0xbf4a0000],
        0x40800000,
        1,
    ),
    (
        1078,
        [0xc2091448, 0x3fbae780, 0x41de3a68],
        [0xbf180000, 0x00000000, 0xbf4a0000],
        0x40800000,
        1,
    ),
    (
        1079,
        [0xc1f4da78, 0x3f9b8a80, 0x41c7db28],
        [0xbf1a0000, 0x00000000, 0xbf480000],
        0x40800000,
        1,
    ),
    (
        1080,
        [0xc1d78c68, 0x3f785b00, 0x41b17be0],
        [0xbf1a0000, 0x00000000, 0xbf480000],
        0x40800000,
        1,
    ),
    (
        1081,
        [0xc1ba3e50, 0x3f39a100, 0x419b1c98],
        [0xbf1a0000, 0x00000000, 0xbf480000],
        0x40800000,
        1,
    ),
    (
        1082,
        [0xc19d11c8, 0x3f077500, 0x41848b08],
        [0xbf1a0000, 0x00000000, 0xbf480000],
        0x40800000,
        1,
    ),
    (
        1083,
        [0xc18007b0, 0x3ec45600, 0x415b8bc0],
        [0xbf1c0000, 0x00000000, 0xbf460000],
        0x40800000,
        1,
    ),
    (
        1084,
        [0xc145fd00, 0x3e74d800, 0x412dfec0],
        [0xbf1c0000, 0x00000000, 0xbf460000],
        0x40800000,
        1,
    ),
    (
        1085,
        [0xc1075d20, 0x3db2a000, 0x40f9bf40],
        [0xbf1c0000, 0x00000000, 0xbf460000],
        0x40800000,
        1,
    ),
];

pub const R607BP_408730_NODE_COUNT: i32 = 1087;

/// Single-wrap index helper used by both loops (code at 0x408748..0x408876
/// and 0x4089BB..0x408ACB): add `dir*step`, then add count once if negative
/// or subtract it once if >= count.
pub fn r607bp_408730_wrap(base: i32, dir_positive: bool, step: i32, count: i32) -> i32 {
    let dir = if dir_positive { 1 } else { -1 };
    let v = base + dir * step;
    if v < 0 {
        v + count
    } else if v >= count {
        v - count
    } else {
        v
    }
}

/// Port of the two dump-observed passes.
/// * loop 1: i=0..3, step=2i+3, factor=0.1+0.4i, sample=xyz+off*(mult*scale*factor)
/// * loop 2: i=0..3, step=i+1, factor=0.2+0.3i, vec=[mult*scale*factor,0,0],
///   count increments once per available free handle (0 in the raw dumps).
pub fn r607bp_408730(
    base: i32,
    dir_positive: bool,
    node_count: i32,
    node_at: &dyn Fn(i32) -> R607BpTrackNode,
    free_handles: i32,
) -> R607Bp408730Out {
    let mut out = R607Bp408730Out {
        sample_nodes: [0; 3],
        samples: [[0; 3]; 3],
        init_nodes: [0; 3],
        init_vec: [[0; 3]; 3],
        count: 0,
        ret: 2,
    };
    for i in 0..3i32 {
        let idx = r607bp_408730_wrap(base, dir_positive, 2 * i + 3, node_count);
        let node = node_at(idx);
        let factor = (i as f32 * 0.8f32) * 0.5f32 + 0.1f32;
        let scale = (node.mult_72 as f32) * f32::from_bits(node.scale_60_bits) * factor;
        let mut bits = [0u32; 3];
        for k in 0..3 {
            let xyz = f32::from_bits(node.xyz_bits[k]);
            let off = f32::from_bits(node.off_bits[k]);
            bits[k] = (xyz + off * scale).to_bits();
        }
        out.sample_nodes[i as usize] = idx;
        out.samples[i as usize] = bits;
    }
    for i in 0..3i32 {
        let idx = r607bp_408730_wrap(base, dir_positive, i + 1, node_count);
        let node = node_at(idx);
        let factor = (i as f32 * 0.6f32) * 0.5f32 + 0.2f32;
        let scale = (node.mult_72 as f32) * f32::from_bits(node.scale_60_bits) * factor;
        out.init_nodes[i as usize] = idx;
        out.init_vec[i as usize] = [scale.to_bits(), 0, 0];
        if i < free_handles {
            out.count += 1;
        }
    }
    out
}

/// Dump road_node (`racer+0xF8`) of all eight racers in pairfinal & inputlive.
pub const R607BP_408730_ROAD_NODE_PAIRFINAL: [i32; 8] =
    [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086];
pub const R607BP_408730_ROAD_NODE_INPUTLIVE: [i32; 8] = [1065, 1074, 1076, 1079, 1082, 1084, 0, 3];

/// Unicorn oracle `sub_4302A0` stack x/y/z for pairfinal racers 0..7 (f32 bits).
pub const R607BP_408730_SAMPLES_PAIRFINAL: [[[u32; 3]; 3]; 8] = [
    [
        [0xc2bba975, 0x41170d20, 0x428d48fc],
        [0xc2cc7580, 0x412a0520, 0x4294fc66],
        [0xc2dd6981, 0x413cd8fa, 0x429c3f25],
    ],
    [
        [0xc2a54306, 0x40f5a820, 0x427ad9e6],
        [0xc2b5f14a, 0x410d8f80, 0x42857716],
        [0xc2c6b99e, 0x41208ac0, 0x428d3fac],
    ],
    [
        [0xc28f06aa, 0x40bfa160, 0x425a8bb6],
        [0xc29fb1ba, 0x40e30620, 0x426b03ac],
        [0xc2b053a3, 0x41042690, 0x427b43da],
    ],
    [
        [0xc271a199, 0x408c6840, 0x423a191a],
        [0xc28978fa, 0x40ae8e60, 0x424aa13c],
        [0xc29a21b4, 0x40d0f000, 0x425b265a],
    ],
    [
        [0xc2452739, 0x40385500, 0x4219a99e],
        [0xc2668638, 0x4076aa80, 0x422a2ea0],
        [0xc283eb4a, 0x409d7b40, 0x423ab6c6],
    ],
    [
        [0xc218b9f4, 0x3fe02200, 0x41f1e29a],
        [0xc239fdcc, 0x401d9100, 0x4209bdcc],
        [0xc25b67b3, 0x4055cc00, 0x421a44d2],
    ],
    [
        [0xc1d97935, 0x3f785b00, 0x41aefbe0],
        [0xc20dd448, 0x3fbae780, 0x41d19a68],
        [0xc22efe78, 0x4005a7c0, 0x41f372fd],
    ],
    [
        [0xc181fae3, 0x3ec45600, 0x4156988d],
        [0xc1c3de50, 0x3f39a100, 0x418e9c98],
        [0xc20316d6, 0x3f9b8a80, 0x41b15b28],
    ],
];
pub const R607BP_408730_SAMPLES_INPUTLIVE: [[[u32; 3]; 3]; 8] = [
    [
        [0xc2bba975, 0x41170d20, 0x428d48fc],
        [0xc2cc7580, 0x412a0520, 0x4294fc66],
        [0xc2dd6981, 0x413cd8fa, 0x429c3f25],
    ],
    [
        [0xc271a199, 0x408c6840, 0x423a191a],
        [0xc28978fa, 0x40ae8e60, 0x424aa13c],
        [0xc29a21b4, 0x40d0f000, 0x425b265a],
    ],
    [
        [0xc254014d, 0x4055cc00, 0x42247806],
        [0xc27554cc, 0x408c6840, 0x4234ff80],
        [0xc28b5294, 0x40ae8e60, 0x424587a2],
    ],
    [
        [0xc2277e78, 0x4005a7c0, 0x4203ecb2],
        [0xc248da6c, 0x40385500, 0x42149004],
        [0xc26a396b, 0x4076aa80, 0x42251506],
    ],
    [
        [0xc1f6c745, 0x3f9b8a80, 0x41c55b28],
        [0xc21c79f4, 0x3fe02200, 0x41e7c900],
        [0xc23db0ff, 0x401d9100, 0x4204a432],
    ],
    [
        [0xc1bc2b1d, 0x3f39a100, 0x41989c98],
        [0xc1fe7a78, 0x3f9b8a80, 0x41bb5b28],
        [0xc22039f4, 0x3fe02200, 0x41ddaf66],
    ],
    [
        [0xc149e366, 0x3e74d800, 0x41290b8d],
        [0xc1a6b1c8, 0x3f077500, 0x41701610],
        [0xc1e8df9b, 0x3f785b00, 0x419afbe0],
    ],
    [
        [0xbf961766, 0xbd4bd000, 0x3fc6c880],
        [0xc11add20, 0x3db2a000, 0x40c83f40],
        [0xc191947d, 0x3ec45600, 0x412efef3],
    ],
];
/// Oracle node indices = wrap(base, -1, 3/5/7, 1087).  Racer 7 of inputlive
/// starts at road_node 3 and wraps through 0, exposing the single-wrap rule.
pub const R607BP_408730_SAMPLE_NODES: [[i32; 3]; 8] = [
    [1062, 1060, 1058],
    [1065, 1063, 1061],
    [1068, 1066, 1064],
    [1071, 1069, 1067],
    [1074, 1072, 1070],
    [1077, 1075, 1073],
    [1080, 1078, 1076],
    [1083, 1081, 1079],
];
pub const R607BP_408730_SAMPLE_NODES_INPUTLIVE: [[i32; 3]; 8] = [
    [1062, 1060, 1058],
    [1071, 1069, 1067],
    [1073, 1071, 1069],
    [1076, 1074, 1072],
    [1079, 1077, 1075],
    [1081, 1079, 1077],
    [1084, 1082, 1080],
    [0, 1085, 1083],
];
/// Loop-2 oracle (emulator seeded with 3 free handles): node idx and vec bits.
pub const R607BP_408730_INIT_SEEDED: [([i32; 3], [[u32; 3]; 3]); 4] = [
    (
        [1064, 1063, 1062],
        [[0x3f4ccccd, 0, 0], [0x40000000, 0, 0], [0x404ccccd, 0, 0]],
    ),
    (
        [1067, 1066, 1065],
        [[0x3f4ccccd, 0, 0], [0x40000000, 0, 0], [0x404ccccd, 0, 0]],
    ),
    (
        [1064, 1063, 1062],
        [[0x3f4ccccd, 0, 0], [0x40000000, 0, 0], [0x404ccccd, 0, 0]],
    ),
    (
        [1073, 1072, 1071],
        [[0x3f4ccccd, 0, 0], [0x40000000, 0, 0], [0x404ccccd, 0, 0]],
    ),
];

// ===========================================================================
// 0x0051F800 sub_51F800 -- four line separators on the 0x855478 control block
// ===========================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R607Bp51f800Draw {
    pub a2_bits: u32,
    pub color: u32,
    pub a4: i32,
    pub a5: i32,
    pub a6: i32,
    pub a7: i32,
}

/// All 7 dumps: the 10 dwords at 0x855478 are zero, dword_741404=0, so only
/// the four unconditional `sub_520E40` calls run and the result is 0.
pub const R607BP_51F800_A1_DWORDS_ALL7: [i32; 10] = [0; 10];
pub const R607BP_51F800_LOOP_COUNT_ALL7: [u32; 7] = [0; 7];
pub const R607BP_51F800_STRING_IDS: [i32; 4] = [0x317, 0x2FA, 0x232, 0x38F];
pub const R607BP_51F800_COLOR: u32 = 0xFF00_FFFF;
pub const R607BP_51F800_RETURN: i32 = 0;
/// flt_7CB074 per dump: 2.7f in the six race snapshots, 0 in dialog.
pub const R607BP_51F800_FLT_7CB074_BITS: [u32; 7] = [
    0x402c_cccd,
    0x402c_cccd,
    0x402c_cccd,
    0x402c_cccd,
    0x402c_cccd,
    0x0000_0000,
    0x402c_cccd,
];

/// The four unconditional separator draws:
/// (a1[0],a1[1],a1[8]), (a1[1],a1[3],a1[8]), (a1[3],a1[4],a1[8]),
/// (a1[4],a1[5],a1[8]), each with color 0xFF00FFFF and flag 1.
pub fn r607bp_51f800_draws(a1: &[i32; 10], a2_bits: u32) -> [R607Bp51f800Draw; 4] {
    let pairs = [
        (a1[0], a1[1]),
        (a1[1], a1[3]),
        (a1[3], a1[4]),
        (a1[4], a1[5]),
    ];
    let mut out = [R607Bp51f800Draw {
        a2_bits,
        color: R607BP_51F800_COLOR,
        a4: 0,
        a5: 0,
        a6: 0,
        a7: 1,
    }; 4];
    for (i, (x0, x1)) in pairs.into_iter().enumerate() {
        out[i].a4 = x0;
        out[i].a5 = x1;
        out[i].a6 = a1[8];
    }
    out
}

// ===========================================================================
// 0x0054ECD0 sub_54ECD0 -- window class registration / message loop gate
// ===========================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum R607Bp54ecd0Gate {
    /// `a3 != byte_9EDAB1` (with hWnd non-null): call sub_54F290 then return 1.
    Return1,
    /// `a3 == byte_9EDAB1`: store 9ED664/9ED668/9ED64C, call sub_5465A0, etc.
    Continue,
}

/// Dump values for the already-initialised gate (7/7).
pub const R607BP_54ECD0_COUNTER_ALL7: [u32; 7] = [1; 7];
pub const R607BP_54ECD0_INITIALIZED_ALL7: [u32; 7] = [1; 7];
pub const R607BP_54ECD0_BYTE_9EDAB1_ALL7: [u8; 7] = [1; 7];
pub const R607BP_54ECD0_COUNTER_AFTER: u32 = 2;
/// Oracle with eax=0x280, edx=0x1E0: 54F290 receives eax=640, edx=480.
pub const R607BP_54ECD0_54F290_ARGS: [i32; 2] = [0x280, 0x1E0];
/// Oracle: 5465A0(eax=0x54EAD0, edx=0, ecx=0xFFFFFFFF, ebx=1, stack=[ptr]).
pub const R607BP_54ECD0_5465A0_REGS: [u32; 4] = [0x54EA_D0, 0, 0xFFFF_FFFF, 1];

/// The 27 nonzero-handler `sub_54DB30(msg, handler)` registrations executed by
/// the cold-init branch of `sub_54ECD0` (27 direct calls at 0x54ED35..0x54EEA8;
/// the earlier ledger note "24" was a miscount).  Order is decompiled call order.
pub const R607BP_54ECD0_INIT_MSG_HANDLERS: [(u32, u32); 27] = [
    (28, 0x0054_E200),
    (6, 0x0054_E220),
    (5, 0x0054_E490),
    (3, 0x0054_E490),
    (16, 0x0054_E360),
    (2, 0x0054_E210),
    (15, 0x0054_E780),
    (20, 0x0054_E830),
    (26, 0x0054_E400),
    (274, 0x0054_E3C0),
    (1126, 0x0054_E390),
    (258, 0x0054_E510),
    (256, 0x0054_E580),
    (260, 0x0054_E580),
    (257, 0x0054_E660),
    (261, 0x0054_E660),
    (513, 0x0054_E6C0),
    (519, 0x0054_E6C0),
    (516, 0x0054_E6C0),
    (515, 0x0054_E6C0),
    (521, 0x0054_E6C0),
    (518, 0x0054_E6C0),
    (514, 0x0054_E720),
    (520, 0x0054_E720),
    (517, 0x0054_E720),
    (512, 0x0054_E720),
    (536, 0x0054_E880),
];

/// The live 0x9E90B0 message table read from all seven dumps (dword_5C431C=29
/// entries, ascending message id).  It is the cold-init table plus the later
/// registrations `32 -> sub_46F240`, `536 -> sub_504720` (overwrites the
/// cold-init handler for 536) and `33280 -> sub_549118`.
pub const R607BP_54ECD0_LIVE_MSG_TABLE: [(u32, u32); 29] = [
    (2, 0x0054_E210),
    (3, 0x0054_E490),
    (5, 0x0054_E490),
    (6, 0x0054_E220),
    (15, 0x0054_E780),
    (16, 0x0054_E360),
    (20, 0x0054_E830),
    (26, 0x0054_E400),
    (28, 0x0054_E200),
    (32, 0x0046_F240),
    (256, 0x0054_E580),
    (257, 0x0054_E660),
    (258, 0x0054_E510),
    (260, 0x0054_E580),
    (261, 0x0054_E660),
    (274, 0x0054_E3C0),
    (512, 0x0054_E720),
    (513, 0x0054_E6C0),
    (514, 0x0054_E720),
    (515, 0x0054_E6C0),
    (516, 0x0054_E6C0),
    (517, 0x0054_E720),
    (518, 0x0054_E6C0),
    (519, 0x0054_E6C0),
    (520, 0x0054_E720),
    (521, 0x0054_E6C0),
    (536, 0x0050_4720),
    (1126, 0x0054_E390),
    (33280, 0x0054_9118),
];

/// Seven-dump live table counts (`dword_5C431C`).
pub const R607BP_54ECD0_LIVE_MSG_COUNT_ALL7: [u32; 7] = [29; 7];
/// Seven-dump persistent output `dword_9ED664 = a1 = 0x280` (the first-call
/// Continue branch writes a1/a2/a3 after the cold message-table setup).
pub const R607BP_54ECD0_9ED664_ALL7: [u32; 7] = [0x280; 7];
/// Seven-dump persistent output `dword_9ED668 = a2 = 0x1E0`.
pub const R607BP_54ECD0_9ED668_ALL7: [u32; 7] = [0x1E0; 7];
/// Seven-dump persistent output `dword_9ED64C = 1`.
pub const R607BP_54ECD0_9ED64C_ALL7: [u32; 7] = [1; 7];
/// Seven-dump persistent `dword_5C4320 = 0` (message loop exit state).
pub const R607BP_54ECD0_5C4320_ALL7: [u32; 7] = [0; 7];
/// Seven-dump persistent `dword_5C432C = 0` (SystemParametersInfoA sink reset).
pub const R607BP_54ECD0_5C432C_ALL7: [u32; 7] = [0; 7];
/// Seven-dump persistent `dword_9E94D0 = 32` and non-null `9E94C8`, both set by
/// the cold-init branch via sub_555490 before the 27 message registrations.
pub const R607BP_54ECD0_9E94D0_ALL7: [u32; 7] = [32; 7];
pub const R607BP_54ECD0_9E94C8_NONZERO_ALL7: [bool; 7] = [true; 7];

/// Nonzero-handler path of `sub_54DB30`: update an existing message id or
/// insert one and keep the array sorted by ascending message id (the retail
/// bsearch + qsort_ behaviour).  Returns true when a handler was registered.
/// The 0x80 entry cap and the handler==0 removal path are not needed here.
pub fn r607bp_54ecd0_register_message(table: &mut Vec<(u32, u32)>, msg: u32, handler: u32) -> bool {
    match table.iter_mut().find(|entry| entry.0 == msg) {
        Some(entry) => entry.1 = handler,
        None => {
            table.push((msg, handler));
            table.sort_by_key(|entry| entry.0);
        }
    }
    true
}

/// Model of the entry gate.  Returns `None` for the cold-init path
/// (`++counter == 1` or `5C4344 == 0`; its persisted message-table and output
/// evidence is checked by the cold-init test below) and for `5C4350 == null`.
/// `counter` is mutated like dword_5C4340.  With the dump state (counter=1,
/// initialized=1, hwnd non-null) a3=0 selects Return1 and a3=1 Continue.
pub fn r607bp_54ecd0_gate(
    counter: &mut u32,
    initialized: u32,
    hwnd_nonzero: bool,
    a3: u8,
    ab1: u8,
) -> Option<R607Bp54ecd0Gate> {
    *counter = counter.wrapping_add(1);
    if *counter == 1 || initialized == 0 {
        return None;
    }
    if hwnd_nonzero && a3 != ab1 {
        Some(R607Bp54ecd0Gate::Return1)
    } else {
        Some(R607Bp54ecd0Gate::Continue)
    }
}

// ===========================================================================
// 0x005732E4 sub_5732E4 -- CRT spawn helper; host-process path not observed
// ===========================================================================

pub const R607BP_5732E4_5C8E50_ALL7: [u32; 7] = [1; 7];
/// Bytes at aBat (0x5AAC78): ".bat\0"; at aComspec (0x5AAC90): "COMSPEC\0".
pub const R607BP_5732E4_ABAT: [u8; 5] = [0x2E, 0x62, 0x61, 0x74, 0];
pub const R607BP_5732E4_ACOMSPEC: [u8; 8] = [0x43, 0x4F, 0x4D, 0x53, 0x50, 0x45, 0x43, 0];
pub const R607BP_5732E4_DOSPAWN_ARG_CHAIN: [u8; 4] = [0x2E, 0x62, 0x61, 0x74];

/// `if (dword_5C8E50 != 0)` selects the POSIX-handle path at 0x573319.
pub fn r607bp_5732e4_uses_posix_handle_path(dword_5c8e50: u32) -> bool {
    dword_5c8e50 != 0
}

/// `stricmp_(tail, aBat) == 0` at 0x573?..: case-insensitive ".bat" suffix.
pub fn r607bp_5732e4_is_bat_tail(tail: &[u8]) -> bool {
    tail.eq_ignore_ascii_case(b".bat")
}

// ---------------------------------------------------------------------------
// Round 649: dump-code observed-state oracle for sub_5732E4 (7 dumps x 7 scenes)
// ---------------------------------------------------------------------------
//
// `build/recon/round649/oracle_5732e4.py` executes each dump's own 0x5732E4
// bytes on that dump's own memory; every CRT/OS boundary (chkstk,
// _FormPosixHandleStr_, nmalloc/nfree, memcpy_, _cenvarg_, strlen_,
// stackavail_, _set_errno_/_set_doserrno_, stricmp_, sub_5732D0, _dospawn,
// strcpy_, _ccmdline_, getenv_, spawnl_, sub_57FD40) is a recording stub.
// Caller-side inputs (mode, path, argv array, environ array) are injected on a
// scratch stack; dword_5C8E50 and the ".bat"/"COMSPEC"/"COMMAND" literals come
// from the dump.  All seven dumps produce the same result for all seven scenes.
pub const R607BP_649_5732E4_ORACLE_SCENES: [&str; 7] = [
    "bat_mode1",
    "exe_mode1",
    "exe_mode0",
    "bat_missing",
    "mode2",
    "cenvarg_fail",
    "form_null",
];
/// Scene returns (dospawn stub 0x1234, spawnl stub 0x2222, 57FD40 stub 0x3333).
pub const R607BP_649_5732E4_ORACLE_RET: [u32; 7] =
    [0x2222, 0x2222, 0x2222, 0x1234, 0x3333, 0xFFFF_FFFF, 0x2222];
/// _dospawn call count per scene (exe/flost-null retry chain = 3,
/// bat_missing = 2, the other three = 0).
pub const R607BP_649_5732E4_ORACLE_DOSPAWN_COUNTS: [u8; 7] = [0, 3, 3, 2, 0, 0, 3];
/// _dospawn path sequence of the exe_mode1 / exe_mode0 scenes.
pub const R607BP_649_5732E4_EXE_DOSPAWN_PATHS: [&str; 3] =
    ["C:/x/y.exe", "C:/x/y.exe.com", "C:/x/y.exe.exe"];
/// bat_missing: 5732D0(".bat") == 0, then ".bat.com" and ".bat.exe" are tried.
pub const R607BP_649_5732E4_BAT_DOSPAWN_PATHS: [&str; 2] = ["C:/x/y.bat.com", "C:/x/y.bat.exe"];
/// spawnl_ arguments beyond (mode, getenv("COMSPEC")).
pub const R607BP_649_5732E4_SPAWNL_CMD: [u8; 8] = *b"COMMAND\0";
pub const R607BP_649_5732E4_SPAWNL_SLASH_C: [u8; 3] = *b"/c\0";

// ===========================================================================
// Tests -- all expected values come from observations_bp607.json (dump reads
// or Unicorn oracle of the dumped code on that dump's own memory).
// ===========================================================================

// ---- Round 648 z0: live auto-patch state machine / spawn argument buffers ----

/// Round 648: `dword_825820` (the 4F82A0 switch) is 0 in 7/7 dumps.  It is
/// only ever set to 1/2/3 (4A11D0) or 4 (4673B0); nothing resets it to 0,
/// so the auto-patch state machine and its spawnl_ branch never ran.
pub const R607BP_648_AUTOPATCH_STATE_825820: [u32; 7] = [0; 7];
/// Round 648: 0x686068/0x686168 (the two 256-byte buffers filled by
/// 466D50 for spawnl_) have 0 non-zero bytes in every dump.
pub const R607BP_648_ARG_BUFFERS_NONZERO: [[u32; 2]; 7] = [[0, 0]; 7];
/// Round 648: whole-memory occurrence counts of the four auto-patch
/// literals: exactly one each, always the static .rdata sprintf format.
pub const R607BP_648_FORMAT_LITERAL_COUNTS: [[u32; 4]; 7] = [[1; 4]; 7];
pub const R607BP_648_FORMAT_LITERAL_VAS: [u32; 4] =
    [0x0059_4020, 0x0059_4032, 0x0059_403E, 0x0059_4048];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r607bp_code_pins_match_seven_dumps() {
        assert_eq!(R607BP_CODE_EA[0], 0x0054_2610);
        assert_eq!(
            R607BP_CODE_LEN,
            [1183, 1149, 1138, 1097, 1069, 1069, 1061, 1052]
        );
        assert_eq!(R607BP_DUMPS.len(), 7);
        assert_eq!(
            R607BP_CODE_SHA256[0],
            "5a2215b046155f7cecd87f85e97997dfa63bb491e441853be3926b96b0a9a733"
        );
        assert_eq!(
            R607BP_CODE_SHA256[7],
            "627a04a6069189500cb3b120ff998f25645ce958a0dac902fd1e5c9ad54e6493"
        );
        assert!(R607BP_CODE_SHA256.iter().all(|s| s.len() == 64));
    }

    #[test]
    fn r607bp_542610_selector_zero_all_seven_dumps_returns_zero() {
        // Every dump has dword_8B1BA8 = 0; result 0, remainder 0, extra setup skipped.
        for &selector in &R607BP_542610_SELECTOR_ALL7 {
            let o = r607bp_542610(selector);
            assert_eq!((o.result, o.remainder, o.header_zeroed), (0, 0, true));
        }
        // The three sub_547C8C zero-fills are 92 / 19200 / 800 bytes.
        assert_eq!(R607BP_542610_CLEAR_RANGES[0].1, 92);
        assert_eq!(R607BP_542610_CLEAR_RANGES[1].1, 19200);
        assert_eq!(R607BP_542610_CLEAR_RANGES[2].1, 800);
        let total: u32 = R607BP_542610_CLEAR_RANGES.iter().map(|r| r.1).sum();
        assert_eq!(total, 20092);
        // sanity: truncation-toward-zero on negative selectors like x86 idiv
        assert_eq!(
            r607bp_542610(-1),
            R607Bp542610Outcome {
                result: 0,
                remainder: -1,
                header_zeroed: true
            }
        );
    }

    #[test]
    fn r607bp_4fdbf0_matches_six_dump_oracles() {
        for i in 0..6 {
            let s = r607bp_shift_state(R607BP_4FDBF0_GEAR[i], R607BP_4FDBF0_FACTOR_BITS[i]);
            assert_eq!(r607bp_4fdbf0(&s), R607BP_4FDBF0_RETURN[i], "dump case {i}");
            let t = r607bp_4fdbf0_terms(&s);
            assert_eq!(t.v16, 6084);
            assert_eq!(t.v13, 6388);
            assert_eq!(t.v20, R607BP_4FDBF0_V20[i]);
            assert_eq!(t.v21, R607BP_4FDBF0_V20[i]);
            assert_eq!(t.v12, 0);
        }
        // pairfinal: gear 2, factor 0.1967278, ratio[2]=244.4048 -> int 48
        let s = r607bp_shift_state(2, 0x3e49_7306);
        let t = r607bp_4fdbf0_terms(&s);
        assert_eq!((t.v23, t.v24, t.v14), (2, 2, 3));
        // inputlive: gear 2, factor 0x3e45efde -> 47
        let s = r607bp_shift_state(2, 0x3e45_efde);
        assert_eq!(r607bp_4fdbf0_terms(&s).v20, 47);
        // engine/limit dump bits
        assert_eq!(R607BP_4FDBF0_LIMIT_BITS, 0x42ba_1c72);
        assert_eq!(R607BP_4FDBF0_RATIO_BITS[2], 0x4374_67a1);
    }

    fn r607bp_hud_state(tick: i32, word_7c4b28: i32) -> R607BpHudState {
        R607BpHudState {
            tick_853b5c: tick,
            lap_853b64: 512,
            race_853b60: 0,
            dword_7c4b28: word_7c4b28,
            dword_7c4bf4: 0,
            dword_7c4ca0: 0,
            dword_7c4cf0: 0,
            dword_7c4bec: 0,
            a2_flags_504: 5,
            a2_684: 0,
            a2_556: 0,
            a2_560: 512,
            a2_564: 0,
            a2_times_568: [0; 4],
            a2_676: 8,
        }
    }

    #[test]
    fn r607bp_4cfbe0_matches_six_dump_oracles() {
        assert_eq!(R607BP_4CFBE0_TABLE_KIND_ROW_0_TO_2, [2, 2, 2]);
        for (i, &(tick, w28, v12, v13)) in R607BP_4CFBE0_CASES.iter().enumerate() {
            let h = r607bp_hud_state(tick, w28);
            for racer in 0..3 {
                let o = r607bp_4cfbe0(racer, 2, &h).expect("case 2 must be modelled");
                assert_eq!(
                    (o.v12, o.v13, o.v15),
                    (v12, v13, 0),
                    "dump {i} racer {racer}"
                );
                assert_eq!(
                    o.args,
                    R607Bp4d4e80Args {
                        eax: racer,
                        edx: v12,
                        ecx: 1,
                        ebx: 0xffc0_c0c0,
                        a5: v13,
                        a6: 0xff80_8080u32 as i32,
                    }
                );
            }
            assert_eq!(r607bp_4cfbe0(0, 0, &h), None);
        }
        // pairfinal 559: tick-512=47, a5=5964, eax=racer.
        let h = r607bp_hud_state(559, 5964);
        let o = r607bp_4cfbe0(1, 2, &h).unwrap();
        assert_eq!((o.args.edx, o.args.a5), (47, 5964));
        assert_eq!(o.args.a6, -8355712);
        // pause 470<512: v12=0, a5=6006.
        let h = r607bp_hud_state(470, 6006);
        let o = r607bp_4cfbe0(2, 2, &h).unwrap();
        assert_eq!((o.args.edx, o.args.a5), (0, 6006));
    }

    fn r607bp_4d3250_input(abs_bits: u32) -> R607Bp4d3250Input {
        R607Bp4d3250Input {
            kind_88: 1,
            table_a_4: 0,
            table_b_8: 1,
            dword_7c4bec: 0,
            racer_abs_1084_bits: abs_bits,
            limit_384_bits: 0x42ba_1c72,
            screen_w: 3840,
            screen_h: 2160,
            rect_bits: [0, 0x43bf_0000, 0x43ab_0000, 0x443b_c000],
        }
    }

    #[test]
    fn r607bp_4d3250_matches_six_dump_oracles() {
        assert_eq!(R607BP_4D3250_TABLE_KIND_ROW_0_TO_2, [4, 1, 1]);
        for &abs_bits in &R607BP_4D3250_V35_BITS {
            let inp = r607bp_4d3250_input(abs_bits);
            let o = r607bp_4d3250(&inp).expect("kind 1 branch must be modelled");
            assert_eq!(o.v35_bits, abs_bits); // < 93.055557 so min is the abs
            assert_eq!(o.v46_bits, 0x43ab_0000); // 342.0
            assert_eq!(o.v47_bits, 0x43b8_8000); // 369.0
            assert_eq!(
                [o.left_bits, o.top_bits, o.right_bits, o.bottom_bits],
                [0x41d7_fffc, 0x43d3_4000, 0x439d_8000, 0x4431_a000]
            );
            assert_eq!(o.v43_bits, 0x4221_fffe);
            assert_eq!(o.v44_bits, 0x41d7_fffc);
            assert_eq!(o.style_bits, R607BP_4D3250_STYLE_V34_FALSE);
        }
        // observed 4D2960 stack = [v26=382, v25=0, v47=369, v46=342, 0xFF100020, 0]
        let o = r607bp_4d3250(&r607bp_4d3250_input(0x3e21_28d2)).unwrap();
        // stack[0] is the original rect lower y (v26=382.0), not the new top.
        assert_eq!(R607BP_4D3250_RECT_BITS[1], R607BP_4D3250_4D2960_STACK[0]);
        assert_eq!(R607BP_4D3250_RECT_BITS[2], R607BP_4D3250_4D2960_STACK[3]);
        assert_eq!(o.v47_bits, 0x43b8_8000);
        assert_eq!(o.top_bits, R607BP_4D3250_QUAD_GLOBAL_BITS[0]);
        assert_eq!(o.v47_bits, R607BP_4D3250_4D2960_STACK[2]);
        assert_eq!(o.v46_bits, R607BP_4D3250_4D2960_STACK[3]);
        assert_eq!(R607BP_4D3250_4D2960_STACK[4], 0xff10_0020);
        // row 0 kind 4 -> sub_4D3950 alternative branch, not this model.
        let mut inp = r607bp_4d3250_input(0x3e21_28d2);
        inp.kind_88 = 4;
        inp.table_a_4 = 1;
        inp.table_b_8 = 0;
        assert_eq!(r607bp_4d3250(&inp), None);
    }

    fn r607bp_dump_nodes() -> Vec<R607BpTrackNode> {
        let mut nodes = vec![R607BpTrackNode::default(); R607BP_408730_NODE_COUNT as usize];
        for &(idx, xyz, off, scale, mult) in &R607BP_408730_NODES {
            nodes[idx as usize] = R607BpTrackNode {
                xyz_bits: xyz,
                off_bits: off,
                scale_60_bits: scale,
                mult_72: mult,
            };
        }
        nodes
    }

    #[test]
    fn r607bp_408730_matches_pairfinal_and_inputlive_dump_oracles() {
        let nodes = r607bp_dump_nodes();
        let get = |i: i32| nodes[i as usize];
        for (name, bases, expected_samples, expected_nodes) in [
            (
                "pairfinal",
                R607BP_408730_ROAD_NODE_PAIRFINAL,
                &R607BP_408730_SAMPLES_PAIRFINAL,
                &R607BP_408730_SAMPLE_NODES,
            ),
            (
                "inputlive",
                R607BP_408730_ROAD_NODE_INPUTLIVE,
                &R607BP_408730_SAMPLES_INPUTLIVE,
                &R607BP_408730_SAMPLE_NODES_INPUTLIVE,
            ),
        ] {
            for racer in 0..8 {
                let o = r607bp_408730(bases[racer], false, R607BP_408730_NODE_COUNT, &get, 0);
                assert_eq!(
                    o.sample_nodes, expected_nodes[racer],
                    "{name} racer {racer} nodes"
                );
                assert_eq!(
                    o.samples, expected_samples[racer],
                    "{name} racer {racer} xyz bits"
                );
                assert_eq!(o.count, 0, "dump 0x86FA88=0 -> no handles");
                assert_eq!(o.ret, 2);
            }
        }
        // single-wrap boundary from inputlive racer 7 (road_node 3):
        assert_eq!(r607bp_408730_wrap(3, false, 3, 1087), 0);
        assert_eq!(r607bp_408730_wrap(3, false, 5, 1087), 1085);
        assert_eq!(r607bp_408730_wrap(1086, false, 7, 1087), 1079);
        // loop-2 oracle with 3 seeded handles: nodes + [scale,0,0] bits.
        let pairs = [
            (1065, R607BP_408730_ROAD_NODE_PAIRFINAL[0], 0usize),
            (1068, R607BP_408730_ROAD_NODE_PAIRFINAL[1], 1usize),
            (1065, R607BP_408730_ROAD_NODE_INPUTLIVE[0], 2usize),
            (1074, R607BP_408730_ROAD_NODE_INPUTLIVE[1], 3usize),
        ];
        for (base, _b, k) in pairs {
            let o = r607bp_408730(base, false, R607BP_408730_NODE_COUNT, &get, 3);
            assert_eq!((o.init_nodes, o.init_vec), R607BP_408730_INIT_SEEDED[k]);
            assert_eq!(o.count, 3);
        }
    }

    #[test]
    fn r607bp_51f800_matches_seven_dump_oracles() {
        for i in 0..7 {
            assert_eq!(
                R607BP_51F800_FLT_7CB074_BITS[i] & 0xffff_ffff,
                R607BP_51F800_FLT_7CB074_BITS[i]
            );
            assert_eq!(R607BP_51F800_A1_DWORDS_ALL7, [0i32; 10]);
            let a1 = R607BP_51F800_A1_DWORDS_ALL7;
            let draws = r607bp_51f800_draws(&a1, R607BP_51F800_FLT_7CB074_BITS[i]);
            for d in draws {
                assert_eq!(d.a2_bits, R607BP_51F800_FLT_7CB074_BITS[i]);
                assert_eq!(d.color, 0xff00_ffff);
                assert_eq!((d.a4, d.a5, d.a6, d.a7), (0, 0, 0, 1));
            }
            assert_eq!(R607BP_51F800_LOOP_COUNT_ALL7[i], 0);
        }
        assert_eq!(R607BP_51F800_FLT_7CB074_BITS[0], 0x402c_cccd); // 2.7f
        assert_eq!(R607BP_51F800_FLT_7CB074_BITS[5], 0); // dialog snapshot
        assert_eq!(R607BP_51F800_STRING_IDS, [0x317, 0x2fa, 0x232, 0x38f]);
        assert_eq!(R607BP_51F800_RETURN, 0);
    }

    #[test]
    fn r607bp_54ecd0_gate_matches_seven_dump_oracles() {
        for i in 0..7 {
            assert_eq!(R607BP_54ECD0_COUNTER_ALL7[i], 1);
            assert_eq!(R607BP_54ECD0_COUNTER_ALL7[i].wrapping_add(1), 2);
            assert_eq!(R607BP_54ECD0_INITIALIZED_ALL7[i], 1);
            assert_eq!(R607BP_54ECD0_BYTE_9EDAB1_ALL7[i], 1);
        }
        for i in 0..7 {
            let mut c = R607BP_54ECD0_COUNTER_ALL7[i];
            assert_eq!(
                r607bp_54ecd0_gate(&mut c, R607BP_54ECD0_INITIALIZED_ALL7[i], true, 0, 1),
                Some(R607Bp54ecd0Gate::Return1)
            );
            assert_eq!(c, R607BP_54ECD0_COUNTER_AFTER);
            let mut c = R607BP_54ECD0_COUNTER_ALL7[i];
            assert_eq!(
                r607bp_54ecd0_gate(&mut c, R607BP_54ECD0_INITIALIZED_ALL7[i], true, 1, 1),
                Some(R607Bp54ecd0Gate::Continue)
            );
            assert_eq!(c, 2);
            // hwnd == null also falls through to Continue, like hWnd==0 in dump
            assert_eq!(
                r607bp_54ecd0_gate(&mut c, 1, false, 0, 1),
                Some(R607Bp54ecd0Gate::Continue)
            );
        }
        assert_eq!(R607BP_54ECD0_54F290_ARGS, [640, 480]);
        assert_eq!(R607BP_54ECD0_5465A0_REGS, [0x54ea_d0, 0, 0xffff_ffff, 1]);
    }

    #[test]
    fn r607bp_54ecd0_cold_init_message_table_and_persisted_outputs_match_live_dumps() {
        assert_eq!(R607BP_54ECD0_INIT_MSG_HANDLERS.len(), 27);
        let mut table: Vec<(u32, u32)> = Vec::new();
        for &(msg, handler) in &R607BP_54ECD0_INIT_MSG_HANDLERS {
            assert!(r607bp_54ecd0_register_message(&mut table, msg, handler));
        }
        assert_eq!(table.len(), 27);
        // 26 of the 27 cold-init handlers survive; 536 is overwritten later.
        let surviving = R607BP_54ECD0_INIT_MSG_HANDLERS
            .iter()
            .filter(|entry| R607BP_54ECD0_LIVE_MSG_TABLE.contains(*entry))
            .count();
        assert_eq!(surviving, 26);
        assert!(!R607BP_54ECD0_LIVE_MSG_TABLE.contains(&(536, 0x0054_E880)));
        // The three later nonzero registrations seen in the live table.
        assert!(r607bp_54ecd0_register_message(&mut table, 32, 0x0046_F240));
        assert!(r607bp_54ecd0_register_message(&mut table, 536, 0x0050_4720));
        assert!(r607bp_54ecd0_register_message(
            &mut table,
            33280,
            0x0054_9118
        ));
        assert_eq!(table.len(), 29);
        assert_eq!(table.as_slice(), R607BP_54ECD0_LIVE_MSG_TABLE.as_slice());
        assert_eq!(R607BP_54ECD0_LIVE_MSG_COUNT_ALL7, [29; 7]);
        // First-call Continue writes and the cold-init side effects persisted
        // in every dump; these also identify the real first arguments
        // (a1=0x280, a2=0x1E0, a3=1) that were previously oracle-only inputs.
        assert_eq!(R607BP_54ECD0_9ED664_ALL7, [0x280; 7]);
        assert_eq!(R607BP_54ECD0_9ED668_ALL7, [0x1E0; 7]);
        assert_eq!(R607BP_54ECD0_9ED64C_ALL7, [1; 7]);
        assert_eq!(R607BP_54ECD0_5C4320_ALL7, [0; 7]);
        assert_eq!(R607BP_54ECD0_5C432C_ALL7, [0; 7]);
        assert_eq!(R607BP_54ECD0_9E94D0_ALL7, [32; 7]);
        assert!(R607BP_54ECD0_9E94C8_NONZERO_ALL7.iter().all(|&v| v));
    }

    #[test]
    fn r607bp_5732e4_dump_strings_and_globals() {
        for i in 0..7 {
            assert_eq!(R607BP_5732E4_5C8E50_ALL7[i], 1);
            assert!(r607bp_5732e4_uses_posix_handle_path(
                R607BP_5732E4_5C8E50_ALL7[i]
            ));
        }
        assert_eq!(&R607BP_5732E4_ABAT, b".bat\0");
        assert_eq!(&R607BP_5732E4_ACOMSPEC, b"COMSPEC\0");
        assert!(r607bp_5732e4_is_bat_tail(&R607BP_5732E4_ABAT[..4]));
        assert!(r607bp_5732e4_is_bat_tail(b".BAT"));
        assert!(!r607bp_5732e4_is_bat_tail(b"x.BAT"));
        assert!(!r607bp_5732e4_is_bat_tail(b".cmd"));
        assert_eq!(R607BP_5732E4_DOSPAWN_ARG_CHAIN, *b".bat");
    }

    #[test]
    fn r648_z0_5732e4_autopatch_state_and_arg_buffers_are_dormant() {
        for di in 0..7 {
            assert_eq!(R607BP_648_AUTOPATCH_STATE_825820[di], 0);
            assert_eq!(R607BP_648_ARG_BUFFERS_NONZERO[di], [0, 0]);
            assert_eq!(R607BP_648_FORMAT_LITERAL_COUNTS[di], [1, 1, 1, 1]);
        }
        assert_eq!(
            R607BP_648_FORMAT_LITERAL_VAS,
            [0x0059_4020, 0x0059_4032, 0x0059_403E, 0x0059_4048]
        );
        assert_eq!(R607BP_5732E4_5C8E50_ALL7, [1; 7]);
        assert!(r607bp_5732e4_is_bat_tail(b".bat"));
    }

    // ---------------------------------------------------------------------
    // Round 649: dump-code observed-state oracle for sub_5732E4
    // ---------------------------------------------------------------------
    #[test]
    fn r649_5732e4_dump_code_observed_state_oracle() {
        assert_eq!(R607BP_649_5732E4_ORACLE_SCENES.len(), 7);
        assert_eq!(
            R607BP_649_5732E4_ORACLE_RET,
            [0x2222, 0x2222, 0x2222, 0x1234, 0x3333, 0xFFFF_FFFF, 0x2222]
        );
        assert_eq!(
            R607BP_649_5732E4_ORACLE_DOSPAWN_COUNTS,
            [0, 3, 3, 2, 0, 0, 3]
        );
        assert_eq!(
            R607BP_649_5732E4_EXE_DOSPAWN_PATHS,
            ["C:/x/y.exe", "C:/x/y.exe.com", "C:/x/y.exe.exe"]
        );
        assert_eq!(
            R607BP_649_5732E4_BAT_DOSPAWN_PATHS,
            ["C:/x/y.bat.com", "C:/x/y.bat.exe"]
        );
        assert_eq!(&R607BP_649_5732E4_SPAWNL_CMD, b"COMMAND\0");
        assert_eq!(&R607BP_649_5732E4_SPAWNL_SLASH_C, b"/c\0");
        // The .bat branch goes straight to spawnl_ after 5732D0 succeeds.
        assert_eq!(R607BP_649_5732E4_ORACLE_DOSPAWN_COUNTS[0], 0);
        // mode 2 delegates to 57FD40 and returns its value unchanged.
        assert_eq!(R607BP_649_5732E4_ORACLE_RET[4], 0x3333);
        // a failing _cenvarg_ returns -1 after cleaning up.
        assert_eq!(R607BP_649_5732E4_ORACLE_RET[5], 0xFFFF_FFFF);
        assert_eq!(R607BP_649_5732E4_ORACLE_DOSPAWN_COUNTS[5], 0);
        // a NULL _FormPosixHandleStr_ runs the same retry chain without memcpy.
        assert_eq!(R607BP_649_5732E4_ORACLE_DOSPAWN_COUNTS[6], 3);
        assert_eq!(R607BP_5732E4_5C8E50_ALL7, [1; 7]);
    }
}
