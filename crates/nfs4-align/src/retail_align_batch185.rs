//! Retail 4.50 alignment batch 185 (`0x00401000..0x00480000`).
//!
//! Every item below mirrors a decompiled function in `re/decompiled/all/`.
//! Tuning constants were read from the process-memory dump
//! (`build/rdc/pairfinal.full.bin`); the doc comments give the original
//! virtual address and the dump bit pattern. Tests use numeric assertions
//! only (no image comparisons).

use std::io::{Read, Seek, SeekFrom, Write};

use nfs4_engine::retail_math::retail_sin_turns;

fn wrap_negative_turn(turn: f32) -> f32 {
    if turn < 0.0 {
        turn + 1.0
    } else {
        turn
    }
}

// ---------------------------------------------------------------------------
// 0x0040CD20: retail tuning table initialisation (51 dwords)
// ---------------------------------------------------------------------------

/// Number of consecutive dwords starting at `0x005CCA40`.
pub const SUB_40CD20_DWORD_COUNT: usize = 59;

/// The assignments in `sub_40CD20`, stored as `(index, bits)` relative to
/// `0x005CCA40`.  `pairfinal` keeps 49 of the 51 values unchanged; slots 0
/// and 1 were later replaced by runtime values (`0x3d000000`, `1`).
pub const SUB_40CD20_DWORDS: [(usize, u32); 51] = [
    (0, 0x0000_0000),
    (1, 0x0000_0000),
    (2, 0x4040_0000),
    (3, 0x40A0_0000),
    (4, 0x4200_0000),
    (5, 0x4218_0000),
    (6, 0x4080_0000),
    (7, 0x4020_0000),
    (8, 0x3F4C_CCCD),
    (9, 0x3F4C_CCCD),
    (10, 0x40A0_0000),
    (11, 0x41B2_CFDF),
    (12, 0x3E04_1893),
    (13, 0x3C44_9BA6),
    (15, 0x4200_0000),
    (16, 0x4370_0000),
    (17, 0x41E0_0000),
    (18, 0x4080_0000),
    (19, 0x40C0_0000),
    (20, 0x4000_0000),
    (21, 0x40A0_0000),
    (23, 0x3E19_999A),
    (24, 0x3DA3_D70A),
    (26, 0x4180_0000),
    (27, 0x4218_0000),
    (28, 0x4040_0000),
    (29, 0x4020_0000),
    (30, 0x3FCC_CCCD),
    (31, 0x3F4C_CCCD),
    (32, 0x4120_0000),
    (34, 0x3C23_D70A),
    (35, 0x3CA3_D70A),
    (37, 0x4200_0000),
    (38, 0x4220_0000),
    (39, 0x40C0_0000),
    (40, 0x4040_0000),
    (41, 0x4040_0000),
    (42, 0x3F80_0000),
    (43, 0x4120_0000),
    (45, 0x3E4C_CCCD),
    (46, 0x3D23_D70A),
    (48, 0x4200_0000),
    (49, 0x4120_0000),
    (50, 0x40A0_0000),
    (51, 0x4040_0000),
    (52, 0x4040_0000),
    (53, 0x3E4C_CCCD),
    (54, 0x3F80_0000),
    (56, 0x3E4C_CCCD),
    (57, 0x3D23_D70A),
    (58, 0x0000_0000),
];

/// `sub_40CD20`: write the 51 hard-coded dwords into the tuning block whose
/// base is `0x005CCA40`.  Unassigned slots stay untouched, like the original.
pub fn sub_40cd20_apply(out: &mut [u32; SUB_40CD20_DWORD_COUNT]) {
    for (index, bits) in SUB_40CD20_DWORDS {
        out[index] = bits;
    }
}

// ---------------------------------------------------------------------------
// 0x004107B0: AI driver skill multiplier
// ---------------------------------------------------------------------------

/// pairfinal `flt_5917B4` (0.95), the ordinary rank-1 multiplier.
pub const SUB_4107B0_RANK1: f32 = 0.95;
/// pairfinal `flt_5917BC` (0.91).
pub const SUB_4107B0_RANK0: f32 = f32::from_bits(0x3F68_F5C3);
/// pairfinal `flt_5917C0` (1.05).
pub const SUB_4107B0_RANK2: f32 = f32::from_bits(0x3F86_6666);
/// pairfinal `flt_5917B8` (1.1).
pub const SUB_4107B0_RANK2_TWO_PLAYER: f32 = f32::from_bits(0x3F8C_CCCD);

/// `sub_4107B0`: multiply the base rank factor by the time-band and AI-style
/// modifiers.  `class_a_zero` is `dword_5ABC8C[car_class] == 0`, while
/// `class_b_style` is the value of `dword_5ABC90[car_class]`.
pub fn sub_4107b0_skill_factor(
    rank: i32,
    two_player: bool,
    time_band: u32,
    class_a_zero: bool,
    class_b_style: i32,
) -> f32 {
    let mut factor = if two_player {
        if rank == 0 {
            SUB_4107B0_RANK1
        } else if rank > 1 {
            SUB_4107B0_RANK2_TWO_PLAYER
        } else {
            1.0
        }
    } else if rank == 0 {
        SUB_4107B0_RANK0
    } else if rank > 1 {
        SUB_4107B0_RANK2
    } else {
        SUB_4107B0_RANK1
    };
    if class_a_zero {
        if time_band == 1 {
            factor = (f64::from(factor) * f64::from_bits(0x3FF0_CCCC_CCCC_CCCD)) as f32;
        }
        if time_band == 3 {
            factor = (f64::from(factor) * f64::from_bits(0x3FEE_6666_6666_6666)) as f32;
        }
    }
    match class_b_style {
        0 => (f64::from(factor) * 0.95) as f32,
        1 => (f64::from(factor) * f64::from_bits(0x3FEF_0A3D_70A3_D70A)) as f32,
        _ => factor,
    }
}

// ---------------------------------------------------------------------------
// 0x004068F0 / 0x004062D0 / 0x00406D70 / 0x00406ED0: AI proximity helpers
// ---------------------------------------------------------------------------

/// pairfinal `flt_591197` = 200.0, the far-distance cut-off.
pub const SUB_4068F0_DISTANCE_LIMIT: f32 = 200.0;
/// pairfinal `flt_59119B` = -0.25, the near-distance cut-off.
pub const SUB_4068F0_NEAR_LIMIT: f32 = -0.25;

/// `sub_4068F0`: maintain flag bit 0 (`a1+496`).  The helper `sub_4E9C80`
/// result arrives as `v6`; this function only owns the range comparisons.
pub fn sub_4068f0_update_flags(
    target_exists: bool,
    cf8_or_cfc: bool,
    self_xz: [f32; 2],
    target_xz: [f32; 2],
    v6: f32,
    mut flags: u8,
) -> u8 {
    if !target_exists {
        return flags;
    }
    if cf8_or_cfc {
        flags |= 1;
    }
    let dx = f64::from(self_xz[0]) - f64::from(target_xz[0]);
    let dz = f64::from(self_xz[1]) - f64::from(target_xz[1]);
    if (dx * dx + dz * dz).sqrt() > f64::from(SUB_4068F0_DISTANCE_LIMIT) {
        flags &= !1;
    }
    if f64::from(v6) > f64::from(SUB_4068F0_NEAR_LIMIT) {
        flags &= !1;
    }
    flags
}

/// `sub_4062D0`: initial proximity radius = 190, scaled by 0.7 when
/// `dword_7C4CFC` and by 0.5 when `dword_7C4CF8`.
pub fn sub_4062d0_threshold(cfc: bool, cf8: bool) -> f32 {
    let mut radius = 190.0_f32;
    if cfc {
        radius = (f64::from(radius) * f64::from_bits(0x3FE6_6666_6666_6666)) as f32;
    }
    if cf8 {
        radius = (f64::from(radius) * f64::from_bits(0x3FE0_0000_0000_0000)) as f32;
    }
    radius
}

/// One vehicle iteration of `sub_4062D0`.  The threshold is shared by the
/// loop and is reset to 190 whenever a candidate has a non-zero `+1524`.
pub fn sub_4062d0_vehicle_enabled(
    threshold: &mut f32,
    is_player_target: bool,
    team_enabled: bool,
    has_1524: bool,
    distance: f32,
) -> bool {
    if is_player_target {
        return true;
    }
    if !team_enabled {
        return false;
    }
    if has_1524 {
        *threshold = 190.0;
    }
    f64::from(distance) < f64::from(*threshold)
}

const SUB_406D70_STEER_LIMIT: f64 = 17.8812; // pairfinal dbl_5911A7
const SUB_406D70_STEP_SCALE: f64 = 3.0; // pairfinal dbl_5911AF
const SUB_406D70_STEP_DIVISOR: f64 = 0.166_666_666_666_666_66; // dbl_5911B7
const SUB_547250_TURNS: f64 = 0.159_154_958; // pairfinal dbl_5A9E78

/// `sub_406D70`: steering-based look-ahead target and heading in turns.
/// `node_pos` returns the `(x, z)` of a track node.
pub fn sub_406d70_steer_heading<F: Fn(i32) -> [f32; 2]>(
    steer_412: f32,
    flag_324_nonzero: bool,
    node: i32,
    track_len: i32,
    self_xz: [f32; 2],
    node_pos: F,
) -> Option<f32> {
    if track_len <= 0 {
        return None;
    }
    let abs_steer = f64::from(steer_412.abs());
    if !flag_324_nonzero && abs_steer < SUB_406D70_STEER_LIMIT {
        return None;
    }
    let steps = (abs_steer * SUB_406D70_STEP_SCALE * SUB_406D70_STEP_DIVISOR) as i32;
    let target_node = if steps < 0 {
        if steps + node >= 0 {
            steps + node
        } else {
            track_len + steps + node
        }
    } else if steps + node < track_len {
        steps + node
    } else {
        steps + node - track_len
    };
    let pos = node_pos(target_node);
    let dx = f64::from(pos[0]) - f64::from(self_xz[0]);
    let dz = f64::from(pos[1]) - f64::from(self_xz[1]);
    let heading = dz.atan2(dx) * SUB_547250_TURNS;
    Some(wrap_negative_turn(heading as f32))
}

/// `sub_406ED0`: use the cached heading when a target exists and the cached
/// corner index is above -108, otherwise run the provided fallback.
pub fn sub_406ed0_heading<F: FnOnce() -> Option<f32>>(
    target_exists: bool,
    corner_5cbc40: i32,
    cached_heading: f64,
    fallback: F,
) -> Option<f32> {
    if target_exists && corner_5cbc40 > -108 {
        Some(wrap_negative_turn(cached_heading as f32))
    } else {
        fallback()
    }
}

// ---------------------------------------------------------------------------
// 0x00412150 / 0x00411FE0 / 0x00419090 / 0x00418130: AI steering helpers
// ---------------------------------------------------------------------------

/// The three "nearby car" slots used by the AI scoring helpers.
pub type NearbySlots = [Option<(f32, i32, i32)>; 3];

/// `sub_412150`: clear the target field and optionally copy racer id (+248)
/// from the last qualifying nearby car.
pub fn sub_412150_select(speed_2084: f32, gate_ok: bool, slots: &NearbySlots) -> i32 {
    let mut target = 0;
    if f64::from(speed_2084) < 10.0 && gate_ok {
        for slot in slots.iter().flatten() {
            let (speed_2080, rank_5cce38, racer_id_248) = *slot;
            if f64::from(speed_2080) < 5.0 && rank_5cce38 > 0 && rank_5cce38 < 6 {
                target = racer_id_248;
            }
        }
    }
    target
}

const SUB_411FE0_ONE_SIXTH: f64 = 0.166_666_666_666_666_66; // dbl_591860
const SUB_411FE0_HALF: f64 = -0.5; // dbl_591868
const SUB_411FE0_TENTH: f64 = -0.1; // dbl_591870
const SUB_411FE0_NEAR_HALF: f64 = -0.5; // the second dword of dbl_591878 (+4 bytes)
const SUB_411FE0_NEAR_THIRTEEN_TENTHS: f64 = -1.3; // dbl_591878 in the ranked branch

/// `sub_411FE0`: score deltas per nearby car.  `speed_2084` is divided by 6
/// (truncated) and compared against each car's rank at `dword_5CCE38[i]`.
pub fn sub_411fe0_penalties(
    speed_2084: f32,
    speed_2080: f32,
    speed_2052: f32,
    gate_ok: bool,
    class_le_2: bool,
    slots: &NearbySlots,
) -> [i32; 3] {
    let mut deltas = [0_i32; 3];
    if !gate_ok || !class_le_2 {
        return deltas;
    }
    let rank_limit = (f64::from(speed_2084) * SUB_411FE0_ONE_SIXTH) as i32;
    for (i, slot) in slots.iter().enumerate() {
        let Some((entry_speed, rank, _)) = slot else {
            continue;
        };
        let v5 = f64::from(speed_2080) - f64::from(*entry_speed);
        let v9 = f64::from(speed_2052) - f64::from(*entry_speed);
        if v5 > 0.0 {
            deltas[i] += (v5 * SUB_411FE0_HALF) as i32;
        }
        if v9 > 0.0 {
            deltas[i] += (v9 * SUB_411FE0_TENTH) as i32;
        }
        if *rank < rank_limit {
            if v5 > 0.0 {
                deltas[i] += (v5 * SUB_411FE0_NEAR_THIRTEEN_TENTHS) as i32;
            }
            if v9 > 0.0 {
                deltas[i] += (v9 * SUB_411FE0_NEAR_HALF) as i32;
            }
        }
    }
    deltas
}

const SUB_419090_SCALE_TWO: f64 = 2.0; // flt_591EA0
const SUB_419090_ONE_SIXTH: f64 = 0.166_666_666_666_666_66; // dbl_591EA8
const SUB_419090_HALF: f64 = -0.5; // dbl_591EB0
const SUB_419090_TENTH: f64 = -0.1; // dbl_591EB8
const SUB_419090_THIRTEEN_TENTHS: f64 = -1.3; // dbl_591EC0

/// `sub_419090`: same score structure as `sub_411FE0`, using `a1[521] * 2/6`
/// for the rank cut-off and `a1[520]`/`a1[513]` as the two speeds.
pub fn sub_419090_penalties(
    speed_521: f32,
    speed_520: f32,
    speed_513: f32,
    gate_ok: bool,
    slots: &NearbySlots,
) -> [i32; 3] {
    let mut deltas = [0_i32; 3];
    if !gate_ok {
        return deltas;
    }
    let rank_limit = (f64::from(speed_521) * SUB_419090_SCALE_TWO * SUB_419090_ONE_SIXTH) as i32;
    for (i, slot) in slots.iter().enumerate() {
        let Some((entry_speed, rank, _)) = slot else {
            continue;
        };
        let v3 = f64::from(speed_520) - f64::from(*entry_speed);
        let v8 = f64::from(speed_513) - f64::from(*entry_speed);
        if v3 > 0.0 {
            deltas[i] += (v3 * SUB_419090_HALF) as i32;
        }
        if v8 > 0.0 {
            deltas[i] += (v8 * SUB_419090_TENTH) as i32;
        }
        if *rank < rank_limit {
            if v3 > 0.0 {
                deltas[i] += (v3 * SUB_419090_THIRTEEN_TENTHS) as i32;
            }
            if v8 > 0.0 {
                deltas[i] += (v8 * SUB_419090_HALF) as i32;
            }
        }
    }
    deltas
}

/// Target car fields used by `sub_418130`.
#[derive(Debug, Clone, Copy)]
pub struct Sub418130Target {
    pub speed_2080: f32,
    pub speed_abs_2084: f32,
    pub field_152: f32,
}

/// `sub_418130`: steering assist that snaps towards a faster nearby car.
/// Returns the updated `a1[513]` field (unchanged if no branch fires).
pub fn sub_418130_steer_snap(
    steer_513: f32,
    own_520: f32,
    own_38: f32,
    target: Option<Sub418130Target>,
    dword_5cce3c: i32,
) -> f32 {
    let Some(t) = target else {
        return steer_513;
    };
    if (own_520 < 0.0) != (t.speed_2080 < 0.0) {
        return (f64::from(steer_513) * f64::from_bits(0x3FD9_9999_9999_999A)) as f32;
    }
    let v11 = steer_513.abs() - t.speed_abs_2084;
    let v3 =
        (f64::from(own_38) + f64::from(t.field_152) + 5.0) * f64::from_bits(0x3FCB_BBBB_BBBBB_BBC);
    if dword_5cce3c <= v3 as i32 {
        return (f64::from(t.speed_2080) * 0.899_999_976_158_142_1) as f32;
    }
    if v11 > 0.0 {
        let raw = (f64::from(t.speed_2080) * f64::from_bits(0x3FE2_8A3B_EBD4_18EB)
            + f64::from_bits(0xBFE0_0000_0000_0000)) as i32;
        let v7 = raw.abs().max(4);
        if dword_5cce3c <= v7 && f64::from(t.speed_abs_2084) >= 3.0 {
            let v8 = ((v7 - dword_5cce3c) as f64 * 10.0 / f64::from(v7)) as f32;
            return if steer_513 > 0.0 {
                t.speed_2080 - v8
            } else {
                t.speed_2080 + v8
            };
        }
    }
    steer_513
}

// ---------------------------------------------------------------------------
// 0x00427520 / 0x00430ED0 / 0x004391B0: steering, damping and delta helpers
// ---------------------------------------------------------------------------

/// `sub_427520`: turn the two lane-centering dot products into a 16.16 factor.
/// `dot_positive` corresponds to `a2 != 0`, `dot_negative` to `a3 != 0`.
pub fn sub_427520_steer_factor(dot_positive: Option<f64>, dot_negative: Option<f64>) -> i32 {
    let mut v9 = 0.0;
    if let Some(d) = dot_positive {
        v9 = d + 0.0;
    }
    if let Some(d) = dot_negative {
        v9 -= d;
    }
    let v8 = 220.0 / (v9 + 220.0);
    (v8 * 65_536.0) as i32
}

/// `sub_430ED0`: for an enabled vehicle in mode 2 with cleared word 420,
/// scale the two velocity slots 22 and 24 by the pairfinal constant 0.8.
pub fn sub_430ed0_damped_velocity(
    v22: f32,
    v24: f32,
    enabled: bool,
    word_420_zero: bool,
    mode_40: i32,
) -> (f32, f32) {
    if enabled && word_420_zero && mode_40 == 2 {
        let scale = f64::from_bits(0x3FE9_9999_9999_999A);
        (
            (f64::from(v22) * scale) as f32,
            (f64::from(v24) * scale) as f32,
        )
    } else {
        (v22, v24)
    }
}

/// `sub_4391B0`: the per-frame velocity delta `(now - previous) * 64`.
pub fn sub_4391b0_delta(previous: f32, current: f32) -> f32 {
    ((f64::from(current) - f64::from(previous)) * 64.0) as f32
}

// ---------------------------------------------------------------------------
// 0x004493F0 / 0x004494B0: pitch and smoke factors
// ---------------------------------------------------------------------------

/// pairfinal `flt_593139` = 0.015625 and `dbl_59313D` = 0.5.
pub const SUB_4493F0_ANGLE_SCALE: f32 = 0.015625;

/// `sub_4493F0`: multiply the table value by `sin(0.5 * clamp(speed/64))`,
/// where the angle is in retail turns and clamped to `[0, 1]`.
pub fn sub_4493f0_pitch_factor(table_value: f32, speed_412: f32) -> f32 {
    let clamped = (f64::from(speed_412) * f64::from(SUB_4493F0_ANGLE_SCALE)).clamp(0.0, 1.0);
    let angle = (clamped * 0.5) as f32;
    let sine = retail_sin_turns(angle) as f32;
    table_value * sine
}

/// Result of the speed-gated `sub_4494B0` update.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sub4494b0Result {
    pub active: bool,
    pub speed_factor: f32,
    pub factor_2332: f32,
    pub factor_2340: f32,
    pub flag_2335: u8,
    pub flag_2343: u8,
}

/// `sub_4494B0`: at speeds of at least 5 produce two smoke factors using
/// `0.75`, `1/45` and the clamp `[0, 1.5]`; each `rand() % 256 > 128` flips
/// the sign bit of one of the two output flags.  `rng` supplies the two
/// `rand()` values in call order.
pub fn sub_4494b0_update(
    global_67613c: f32,
    global_676140: f32,
    velocity_588: f32,
    speed_428: f32,
    mut rng: impl FnMut() -> i32,
) -> Sub4494b0Result {
    let mut result = Sub4494b0Result {
        active: false,
        speed_factor: 0.0,
        factor_2332: 0.0,
        factor_2340: 0.0,
        flag_2335: 0,
        flag_2343: 0,
    };
    if speed_428 < f32::from_bits(0x40A0_0000) {
        return result;
    }
    let v12 = global_67613c * velocity_588 * 0.75_f32;
    let v11 = 0.75_f32 * (global_676140 * velocity_588);
    let scaled = speed_428 * f32::from_bits(0x3CB6_0B61); // 0.02222222276031971
    let v10 = scaled.clamp(0.0, f32::from_bits(0x3FC0_0000));
    result.active = true;
    result.speed_factor = v10;
    result.factor_2332 = v10 * v12;
    result.factor_2340 = v10 * v11;
    if rng() % 256 > 128 {
        result.flag_2335 ^= 0x80;
    }
    if rng() % 256 > 128 {
        result.flag_2343 ^= 0x80;
    }
    result
}

// ---------------------------------------------------------------------------
// 0x00454CD0 / 0x00461ED0 / 0x00462030: collision and physics helpers
// ---------------------------------------------------------------------------

/// pairfinal `flt_5B0830` = 0.8 and `flt_5B0834` = 0.2.
pub const SUB_454CD0_SCALE: f32 = f32::from_bits(0x3F4C_CCCD);
pub const SUB_454CD0_BIAS: f32 = f32::from_bits(0x3E4C_CCCD);

/// `sub_454CD0`: the three-byte "breakpoint" mask check.  The low byte is
/// `b & a`, the high byte is `b & a & c`; non-zero flag bytes defer to
/// `sub_456C00` and are not modelled here.
pub fn sub_454cd0_masks(a: u8, b: u8, c: u8) -> (u8, u8) {
    (a & b, a & b & c)
}

/// One object's `alpha = 0.8 * (1 - value) + 0.2` blend when its sign bit is
/// clear and the float bits are <= 1.0; otherwise the blend contributes 0.
pub fn sub_454cd0_blend_value(value_bits: u32, sign_ok: bool) -> f32 {
    let base = if sign_ok && value_bits <= 0x3F80_0000 {
        (1.0_f64 - f64::from(f32::from_bits(value_bits))) as f32
    } else {
        0.0
    };
    SUB_454CD0_SCALE * base + SUB_454CD0_BIAS
}

/// State updated by `sub_461ED0` (fields at +744/+748/+88/+92/+96).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sub461ed0State {
    pub yaw_744: f32,
    pub pitch_748: f32,
    pub velocity_88: f32,
    pub velocity_92: f32,
    pub velocity_96: f32,
    pub speed_220_bits: i32,
    pub count_720: i32,
}

/// `sub_461ED0`: decel/steer physics.  The external `sub_4E9D20` result is
/// passed as `turn_delta`.  `v11` is 0.95 above the 0.6f threshold and 0.8
/// below it; the threshold is compared as raw dword bits like the original.
pub fn sub_461ed0_update(state: &mut Sub461ed0State, turn_delta: i32) -> f32 {
    let v11 = if state.speed_220_bits >= 0x3F19_999A {
        if (turn_delta as i64).abs() > 5 {
            let step = f64::from(f32::from_bits(0x3F23_D70A)) * 0.5; // 0.64 * 0.5
            if turn_delta <= 0 {
                state.yaw_744 = (f64::from(state.yaw_744) - 0.64) as f32;
                state.pitch_748 = (step + f64::from(state.pitch_748)) as f32;
            } else {
                state.yaw_744 = (0.64 + f64::from(state.yaw_744)) as f32;
                state.pitch_748 = (f64::from(state.pitch_748) - step) as f32;
            }
        }
        state.yaw_744 = (f64::from(state.count_720) * 0.0 + f64::from(state.yaw_744)) as f32;
        f32::from_bits(0x3F73_3333) // dword_5B216C = 0.95
    } else {
        0.8_f32
    };
    state.velocity_88 *= v11;
    state.velocity_92 *= v11;
    state.velocity_96 *= v11;
    v11
}

/// State updated by `sub_462030`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sub462030State {
    pub flag_816: i32,
    pub state_704: i32,
    pub angle_24: f32,
    pub accum_780: f32,
    pub cos_arg_812: f32,
    pub speed_220_bits: i32,
    pub yaw_748: f32,
    pub pitch_740: f32,
    pub index_716: i32,
    pub index_712: i32,
    pub value_800: f32,
    pub value_804: f32,
    pub value_788: f32,
    pub value_796: f32,
    pub value_776: f32,
    pub value_784: f32,
    pub value_20: f32,
    pub value_28: f32,
}

/// `sub_462030`: angle-target snap and drag update.  `before_high` stands in
/// for the two calls made before the high-speed physics block.
pub fn sub_462030_update(
    state: &mut Sub462030State,
    mut before_high: impl FnMut(&mut Sub462030State),
) {
    if state.flag_816 != 0 {
        let mut v10 = match state.state_704 {
            -2 => 8.0_f32 - state.angle_24,
            -1 => 3.0_f32 - state.angle_24,
            0 => -state.angle_24,
            1 => -2.0_f32 - state.angle_24,
            2 => -7.0_f32 - state.angle_24,
            _ => 0.0,
        };
        if v10 <= f32::from_bits(0x40E0_0000) {
            if -f32::from_bits(0x40F9_999A) > v10 {
                v10 = -f32::from_bits(0x40F9_999A);
            }
        } else {
            v10 = f32::from_bits(0x40E0_0000);
        }
        let v11 = v10 + f32::from_bits(0x411C_F5C3); // 9.81
        let v1 = state.accum_780 + v11;
        state.accum_780 = v1;
        let _ = state.cos_arg_812;
        let v14 = v1;
        if f64::from(v14) > f64::from_bits(0x3FE3_3333_3333_3333) {
            state.accum_780 = ((1.0_f64 - f64::from(v14)) / f64::from(v14) * f64::from(v11)
                + f64::from(state.accum_780)) as f32;
        }
    }
    if state.speed_220_bits >= 0x3F19_999A {
        before_high(state);
        before_high(state);
        state.yaw_748 = (f64::from(state.index_716) * 0.0 + f64::from(state.yaw_748)) as f32;
        state.pitch_740 = (0.0 * f64::from(state.index_712) + f64::from(state.pitch_740)) as f32;
        state.pitch_740 = (f64::from(state.pitch_740)
            - f64::from(f32::from_bits(0x3F33_3333)) * f64::from(state.value_800))
            as f32;
        state.yaw_748 = (f64::from(state.yaw_748)
            - f64::from(f32::from_bits(0x3F33_3333)) * f64::from(state.value_804))
            as f32;
        let v12 = f32::from_bits(0x3D23_D70A) * state.value_788;
        state.value_776 =
            (f64::from(state.value_776) - f64::from(state.value_788.abs()) * f64::from(v12)) as f32;
        let v13 = f32::from_bits(0x3A83_126F) * state.value_796;
        state.value_784 =
            (f64::from(state.value_784) - f64::from(state.value_796.abs()) * f64::from(v13)) as f32;
    } else {
        state.value_20 *= f32::from_bits(0x3F66_6666);
        state.value_28 *= f32::from_bits(0x3F66_6666);
    }
}

// ---------------------------------------------------------------------------
// 0x00476B80 / 0x00476C20 / 0x0047F6A0 / 0x0047F560: menu slider helpers
// ---------------------------------------------------------------------------

/// pairfinal `flt_594682`/`flt_594686` bits `0x76453719` (about 9.99e32).
pub const SUB_476B80_MAX: f32 = f32::from_bits(0x7645_3719);

/// `sub_476B80`: add `delta` to the current slider value.  A negative sum
/// returns -1 (no write); otherwise clamp to `[0, SUB_476B80_MAX]` and return 1.
pub fn sub_476b80_add(current: f32, delta: f32) -> Option<f32> {
    let sum = f64::from(current) + f64::from(delta);
    if sum < 0.0 {
        return None;
    }
    Some(if sum > f64::from(SUB_476B80_MAX) {
        SUB_476B80_MAX
    } else {
        sum as f32
    })
}

/// `sub_476C20`: set an absolute slider value; negative returns -1, otherwise
/// clamp against the same `0x76453719` maximum and return 1.
pub fn sub_476c20_set(value: f32) -> Option<f32> {
    if value < 0.0 {
        return None;
    }
    Some(if value > SUB_476B80_MAX {
        SUB_476B80_MAX
    } else {
        value
    })
}

/// `sub_47F6A0`: `1 - table[index] * 2^-16` using `flt_595F9A`.
pub fn sub_47f6a0_slider_value(table_value: f32) -> f32 {
    (1.0 - f64::from(table_value) * f64::from_bits(0x3EF0_0000_0000_0000)) as f32
}

/// One pair of slider values and the previously committed pair.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sub47f560Values {
    pub first: f32,
    pub second: f32,
    pub saved_first: f32,
    pub saved_second: f32,
}

/// Result of the `sub_47F560` rebalance branch.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sub47f560Adjustment {
    pub active: bool,
    pub modified: Option<(bool, f32)>,
}

/// `sub_47F560`: when `1 - first < second` or `|1 - first - second| < 0.1`
/// the larger slider is moved to `1 - other - 0.1`.  `saved_*` are the
/// `flt_7266E8/EC` table values read before the edit.
pub fn sub_47f560_rebalance(values: Sub47f560Values) -> Sub47f560Adjustment {
    let v10 = (1.0_f32 - values.first - values.second).abs();
    if !(1.0_f32 - values.first < values.second || v10 < f32::from_bits(0x3DCC_CCCD)) {
        return Sub47f560Adjustment {
            active: false,
            modified: None,
        };
    }
    let epsilon = f32::from_bits(0xBDCC_CCCD); // -0.1
    if values.first == values.saved_first {
        if values.second == values.saved_second {
            Sub47f560Adjustment {
                active: true,
                modified: None,
            }
        } else {
            Sub47f560Adjustment {
                active: true,
                modified: Some((true, 1.0_f32 - values.first + epsilon)),
            }
        }
    } else {
        Sub47f560Adjustment {
            active: true,
            modified: Some((false, 1.0_f32 - values.second + epsilon)),
        }
    }
}

// ---------------------------------------------------------------------------
// 0x004122A0 / 0x0041D3C0 / 0x0043DDE0: timing, harmonic table, successor ring
// ---------------------------------------------------------------------------

/// Action selected by `sub_4122A0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sub4122a0Action {
    None,
    UpdateLapBest,
    CallTimeout,
}

/// State touched by `sub_4122A0`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sub4122a0State {
    pub dword_244: i32,
    pub dword_1720: i32,
    pub dword_1716: i32,
    pub float_2084: f32,
    pub dword_1460_60: i32,
}

/// `sub_4122A0`: lap-best / timeout update.  Modes `(3, 1)` are disabled.
pub fn sub_4122a0_step(
    state: &mut Sub4122a0State,
    mode_7c4bf4: i32,
    ca0_7c4ca0: i32,
    timer_5c: i32,
    timer_64: i32,
) -> Sub4122a0Action {
    if mode_7c4bf4 == 3 && ca0_7c4ca0 == 1 {
        return Sub4122a0Action::None;
    }
    if state.dword_244 > state.dword_1720
        || state.dword_1460_60 != 0
        || f64::from(state.float_2084) >= 3.0
        || timer_64.wrapping_add(640) >= timer_5c
    {
        if state.dword_244 > state.dword_1720 {
            state.dword_1720 = state.dword_244;
            state.dword_1716 = timer_5c;
            return Sub4122a0Action::UpdateLapBest;
        }
    } else if state.dword_1716.wrapping_add(640) < timer_5c {
        state.dword_1716 = timer_5c;
        return Sub4122a0Action::CallTimeout;
    }
    Sub4122a0Action::None
}

/// pairfinal `flt_591FC0` = 0.25; the harmonic table is `1 / (i * 0.25)`.
pub const SUB_41D3C0_DIVISOR: f32 = 0.25;

/// `sub_41D3C0`: build the 80-entry harmonic table written to
/// `dword_5CCF50[0..80]`; entry 0 stays zero.
pub fn sub_41d3c0_harmonic_table() -> [f32; 80] {
    let mut table = [0.0_f32; 80];
    for (i, slot) in table.iter_mut().enumerate().skip(1) {
        *slot = (1.0 / (i as f64 * f64::from(SUB_41D3C0_DIVISOR))) as f32;
    }
    table
}

/// `sub_43DDE0`: seed all 32 slots with `start` (`sub_43DD90(1)`, or 2 when
/// it returns 0), then follow `next()` and write `slot[current] = next`
/// until `next()` returns 0.  Out-of-range indices are ignored (the C code
/// would write past the array); tests only use valid indices.
pub fn sub_43dde0_build_successor(mut next: impl FnMut(bool) -> i32) -> ([i32; 32], i32) {
    let mut start = next(true);
    if start == 0 {
        start = 2;
    }
    let mut table = [start; 32];
    let mut current = start;
    loop {
        let v3 = current;
        let candidate = next(false);
        if candidate == 0 {
            return (table, 0);
        }
        if (0..32).contains(&v3) {
            table[v3 as usize] = candidate;
        }
        current = candidate;
    }
}

// ---------------------------------------------------------------------------
// 0x00442E50 / 0x00443A90 / 0x00443D40 / 0x0044B3E0: menu/effect helpers
// ---------------------------------------------------------------------------

/// pairfinal `flt_5BA268..5BA280`: seven floats copied by `sub_442E50` and
/// `sub_443A90`.
pub const SUB_442E50_DEFAULT: [f32; 7] = [1.0, 0.0, 1.0, 1.0, 1.0, 1.0, 1.0];

/// `sub_442E50` source selection.  `widget_ok` means `sub_472920(a1)` was
/// non-zero; `main_slot` means `dword_661A0C` points at either main dialog.
pub fn sub_442e50_copy<'a>(
    widget_ok: bool,
    main_slot: bool,
    widget: Option<&'a [f32; 7]>,
    default: &'a [f32; 7],
) -> &'a [f32; 7] {
    if widget_ok && main_slot {
        if let Some(w) = widget {
            return w;
        }
    }
    default
}

/// `sub_443A90` outcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub443a90Result {
    pub return_value: i32,
    pub selected: bool,
    pub reset_applied: bool,
}

/// `sub_443A90`: for key 1 with `sub_4819F0(1) == 0`, reset the seven-float
/// block to the defaults and fire `sub_443370`.  `a2` is set when non-null.
pub fn sub_443a90_reset(
    a1: i32,
    reset_gate_zero: bool,
    state: &mut [f32; 7],
    mut on_apply: impl FnMut(),
) -> Sub443a90Result {
    if a1 != 1 {
        return Sub443a90Result {
            return_value: 0,
            selected: false,
            reset_applied: false,
        };
    }
    let mut applied = false;
    if reset_gate_zero {
        *state = SUB_442E50_DEFAULT;
        on_apply();
        applied = true;
    }
    Sub443a90Result {
        return_value: 2,
        selected: true,
        reset_applied: applied,
    }
}

/// `sub_443D40`: register the default-dialog callback only for key 13 with
/// both object arguments non-null; returns 2 when registered, 0 otherwise.
pub fn sub_443d40_register(
    keycode: i32,
    a1_nonzero: bool,
    a2_nonzero: bool,
    mut register: impl FnMut(i32, i32, i32),
) -> i32 {
    if keycode == 13 && a1_nonzero && a2_nonzero {
        register(0, 1, 0);
        2
    } else {
        0
    }
}

/// Callback counters produced by `sub_44B3E0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Sub44b3e0Calls {
    pub score_calls: u32,
    pub effect_calls: u32,
}

/// `sub_44B3E0`: speed-triggered score callbacks at >5, >20 and >10; the
/// last one also computes `speed * 0.5` for the effect callback.
pub fn sub_44b3e0_trigger(
    bit_index: u32,
    mask_2572: u32,
    word_420_zero: bool,
    speed_128: f32,
    speed_412: f32,
    mut on_score: impl FnMut(u32),
    mut on_effect: impl FnMut(f32),
) -> Sub44b3e0Calls {
    let mut calls = Sub44b3e0Calls::default();
    if bit_index >= 32 || (mask_2572 & (1u32 << bit_index)) == 0 {
        return calls;
    }
    if !word_420_zero || f64::from(speed_128) < 0.9 {
        return calls;
    }
    if speed_412 > 5.0 {
        on_score(bit_index);
        calls.score_calls += 1;
    }
    if speed_412 > 20.0 {
        on_score(bit_index);
        calls.score_calls += 1;
    }
    if speed_412 > 10.0 {
        on_effect(speed_412 * 0.5);
        calls.effect_calls += 1;
    }
    calls
}

// ---------------------------------------------------------------------------
// 0x00451510 / 0x00451570..0x004516B0: FixedFile operation wrappers
// ---------------------------------------------------------------------------

/// `sub_451510`: issue operations 0, 1, 4, 3, 2 on the same value and
/// return 1.  The callback stands in for `sub_451380`.
pub fn sub_451510_apply(value: i32, mut call: impl FnMut(i32, i32)) -> i32 {
    for opcode in [0, 1, 4, 3, 2] {
        call(opcode, value);
    }
    1
}

/// Shared body of the seven `sub_4515A0`..`sub_4516B0` wrappers.
/// It stores the initial cursor value 1 and passes the wrapper's opcode to
/// the caller-supplied `sub_4516E0` equivalent.
pub fn sub_451570_query(
    opcode: i32,
    cursor: &mut i32,
    a3: i32,
    a4: i32,
    step: impl FnOnce(i32, i32, i32) -> i32,
) -> i32 {
    *cursor = 1;
    step(opcode, a3, a4)
}

macro_rules! fixedfile_wrapper {
    ($fn_name:ident, $doc:literal, $opcode:expr) => {
        #[doc = $doc]
        pub fn $fn_name(
            cursor: &mut i32,
            a2: i32,
            a3: i32,
            step: impl FnOnce(i32, i32, i32) -> i32,
        ) -> i32 {
            sub_451570_query($opcode, cursor, a3, a2, step)
        }
    };
}

fixedfile_wrapper!(sub_4515a0_open, "`sub_4515A0`: opcode 0.", 0);
fixedfile_wrapper!(sub_4515c0_close, "`sub_4515C0`: opcode 5.", 5);
fixedfile_wrapper!(sub_4515f0_read, "`sub_4515F0`: opcode 6.", 6);
fixedfile_wrapper!(sub_451620_write, "`sub_451620`: opcode 3.", 3);
fixedfile_wrapper!(sub_451650_seek, "`sub_451650`: opcode 2.", 2);
fixedfile_wrapper!(sub_451680_stat, "`sub_451680`: opcode 4.", 4);
fixedfile_wrapper!(sub_4516b0_other, "`sub_4516B0`: opcode 1.", 1);

// ---------------------------------------------------------------------------
// 0x0046FBA0 / 0x0046FC20 / 0x0046FCA0: camera-ring fallbacks
// ---------------------------------------------------------------------------

/// Shared fallback loop for one slot of the three-entry camera ring at
/// `dword_7C3D10/14/18`.  `poll` reads the current ring; while the selected
/// slot equals either other slot, `get` and then `draw` run.  The stabilised
/// slot value is returned.
fn camera_ring_fallback<S: Copy + Into<usize>>(
    index: S,
    mut poll: impl FnMut() -> [i32; 3],
    mut get: impl FnMut() -> i32,
    mut draw: impl FnMut(i32),
) -> i32 {
    let i = index.into();
    loop {
        let ring = poll();
        let selected = ring[i];
        if selected != ring[(i + 1) % 3] && selected != ring[(i + 2) % 3] {
            return selected;
        }
        let fetched = get();
        draw(fetched);
    }
}

/// `sub_46FBA0`: fallback loop for slot 0 (`dword_7C3D10`).
pub fn sub_46fba0_fallback(
    poll: impl FnMut() -> [i32; 3],
    get: impl FnMut() -> i32,
    draw: impl FnMut(i32),
) -> i32 {
    camera_ring_fallback(0usize, poll, get, draw)
}

/// `sub_46FC20`: fallback loop for slot 1 (`dword_7C3D14`).
pub fn sub_46fc20_fallback(
    poll: impl FnMut() -> [i32; 3],
    get: impl FnMut() -> i32,
    draw: impl FnMut(i32),
) -> i32 {
    camera_ring_fallback(1usize, poll, get, draw)
}

/// `sub_46FCA0`: fallback loop for slot 2 (`dword_7C3D18`).
pub fn sub_46fca0_fallback(
    poll: impl FnMut() -> [i32; 3],
    get: impl FnMut() -> i32,
    draw: impl FnMut(i32),
) -> i32 {
    camera_ring_fallback(2usize, poll, get, draw)
}

// ---------------------------------------------------------------------------
// 0x0047A020 / 0x0047C450 / 0x00441C40 / 0x00441CA0: packet and names
// ---------------------------------------------------------------------------

/// `sub_47A020`: build the 16-byte packet passed to `sub_4FB400`:
/// byte 0 is `0x0c`, byte 1 the flag, bytes 2..4 are padding, and the three
/// dwords live at offsets 4, 8 and 12.
pub fn sub_47a020_packet(flag: u8, values: [u32; 3]) -> [u8; 16] {
    // The decompiled function writes a 16-byte stack record: byte 0 is the
    // opcode, byte 1 the flag, bytes 2..4 are never written, and the three
    // dwords sit at offsets 4, 8 and 12.  The untouched padding is fixed to
    // zero in Rust so the output is deterministic.
    let mut packet = [0_u8; 16];
    packet[0] = 12;
    packet[1] = flag;
    packet[4..8].copy_from_slice(&values[0].to_le_bytes());
    packet[8..12].copy_from_slice(&values[1].to_le_bytes());
    packet[12..16].copy_from_slice(&values[2].to_le_bytes());
    packet
}

/// Result of `sub_47C450`: the three NUL-terminated strings copied or
/// formatted into the version-dialog block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sub47c450Banner {
    pub heading: String,
    pub local: String,
    pub host: String,
}

fn c_string_at(bytes: &[u8], offset: usize) -> &str {
    let tail = bytes.get(offset..).unwrap_or(&[]);
    let end = tail.iter().position(|&b| b == 0).unwrap_or(tail.len());
    std::str::from_utf8(&tail[..end]).unwrap_or("")
}

/// `sub_47C450`: copy "Game Versions Differ:" and format the local/host
/// version strings (`a1` is a fixed block with the host string at +50).
pub fn sub_47c450_banner(version_block: &[u8]) -> Sub47c450Banner {
    Sub47c450Banner {
        heading: "Game Versions Differ:".to_owned(),
        local: format!("Local = {}", c_string_at(version_block, 0)),
        host: format!("Host  = {}", c_string_at(version_block, 50)),
    }
}

/// `sub_441C40`: `"c:\\%02d\\%04d.tga"` with the shared screenshot counter.
pub fn sub_441c40_path(folder: i32, offset: i32, counter: i32) -> (String, i32) {
    (
        format!("c:\\{folder:02}\\{:04}.tga", counter + offset),
        counter.wrapping_add(1),
    )
}

/// `sub_441CA0`: time-trial variant `"c:\\T%02d\\%04d.tga"`.
pub fn sub_441ca0_path(folder: i32, offset: i32, counter: i32) -> (String, i32) {
    (
        format!("c:\\T{folder:02}\\{:04}.tga", counter + offset),
        counter.wrapping_add(1),
    )
}

// ---------------------------------------------------------------------------
// 0x00475590 / 0x00475630 / 0x004754E0: 20-byte record header
// ---------------------------------------------------------------------------

/// Four fixed-width fields read by `sub_475590`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub475590Header {
    pub first: u32,
    pub second: u32,
    pub wide: u64,
    pub last: u32,
}

/// `sub_475590`: read the 4/4/8/4-byte record header.  The decompiled code
/// only tests the first field's read count; we report any short read as 1.
pub fn sub_475590_read_header<R: Read>(reader: &mut R) -> Result<Sub475590Header, u8> {
    let mut first = [0_u8; 4];
    reader.read_exact(&mut first).map_err(|_| 1_u8)?;
    let mut second = [0_u8; 4];
    let mut wide = [0_u8; 8];
    let mut last = [0_u8; 4];
    reader.read_exact(&mut second).map_err(|_| 1_u8)?;
    reader.read_exact(&mut wide).map_err(|_| 1_u8)?;
    reader.read_exact(&mut last).map_err(|_| 1_u8)?;
    Ok(Sub475590Header {
        first: u32::from_le_bytes(first),
        second: u32::from_le_bytes(second),
        wide: u64::from_le_bytes(wide),
        last: u32::from_le_bytes(last),
    })
}

/// `sub_475630`: the record version must be 2, then `sub_475590` runs from
/// offset 0 again.  Success is 0, any version/format error is -1.
pub fn sub_475630_read_versioned<R: Read + Seek>(reader: &mut R) -> Result<(), i32> {
    reader.seek(SeekFrom::Start(0)).map_err(|_| -1_i32)?;
    let mut version = [0_u8; 4];
    reader.read_exact(&mut version).map_err(|_| -1_i32)?;
    if u32::from_le_bytes(version) != 2 {
        return Err(-1);
    }
    reader.seek(SeekFrom::Start(0)).map_err(|_| -1_i32)?;
    sub_475590_read_header(reader).map(|_| ()).map_err(|_| -1)
}

/// `sub_4754E0`: write the 4/4/8/4 record header; returns 0 on success and
/// 1 on an I/O failure (the decompiled fopen-failure shape).
pub fn sub_4754e0_write_header<W: Write>(
    writer: &mut W,
    first: u32,
    second: u32,
    wide: u64,
    last: u32,
) -> u8 {
    let mut ok = true;
    ok &= writer.write_all(&first.to_le_bytes()).is_ok();
    ok &= writer.write_all(&second.to_le_bytes()).is_ok();
    ok &= writer.write_all(&wide.to_le_bytes()).is_ok();
    ok &= writer.write_all(&last.to_le_bytes()).is_ok();
    if ok {
        0
    } else {
        1
    }
}

// ---------------------------------------------------------------------------
// 0x00442960 / 0x0043DB00: visibility bits and camera count cap
// ---------------------------------------------------------------------------

/// Visibility produced by `sub_442960`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub442960Visibility {
    pub showcase_enabled: bool,
    pub compare_enabled: bool,
}

/// `sub_442960`: both menu items start enabled.  `compare` is disabled from
/// level 5; `showcase` is disabled from level 5 only when `sub_472A50() != 0`.
pub fn sub_442960_visibility(level_7c4d04: i32, sub_472a50_nonzero: bool) -> Sub442960Visibility {
    Sub442960Visibility {
        showcase_enabled: !(level_7c4d04 >= 5 && sub_472a50_nonzero),
        compare_enabled: level_7c4d04 < 5,
    }
}

/// `sub_43DB00`: the camera count is cleared, then loaded from the array's
/// first dword and capped at 32.
pub fn sub_43db00_camera_count(raw: Option<i32>) -> i32 {
    match raw {
        Some(value) if value > 32 => 32,
        Some(value) => value,
        None => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::io::Cursor;

    #[test]
    fn sub_40cd20_constants_match_pairfinal_dump() {
        assert_eq!(SUB_40CD20_DWORDS.len(), 51);
        let mut out = [0xDEAD_BEEF_u32; SUB_40CD20_DWORD_COUNT];
        sub_40cd20_apply(&mut out);
        assert_eq!(out[2], 0x4040_0000); // 3.0
        assert_eq!(out[3], 0x40A0_0000); // 5.0
        assert_eq!(out[8], 0x3F4C_CCCD); // 0.8
        assert_eq!(out[11], 0x41B2_CFDF); // 22.3515
        assert_eq!(out[12], 0x3E04_1893); // 0.129
        assert_eq!(out[13], 0x3C44_9BA6); // 0.012
        assert_eq!(out[16], 0x4370_0000); // 240.0
        assert_eq!(out[17], 0x41E0_0000); // 28.0
        assert_eq!(out[20], 0x4000_0000); // 2.0
        assert_eq!(out[30], 0x3FCC_CCCD); // 1.6
        assert_eq!(out[32], 0x4120_0000); // 10.0
        assert_eq!(out[46], 0x3D23_D70A); // 0.04
        assert_eq!(out[48], 0x4200_0000); // 32.0
        assert_eq!(out[58], 0);
        // Unassigned indices keep the sentinel; pairfinal also leaves them 0.
        assert_eq!(out[14], 0xDEAD_BEEF);
        assert_eq!(out[22], 0xDEAD_BEEF);
        // The pairfinal dump stores `0x3d000000`/`1` in slots 0/1 because
        // they are rewritten after this initialiser; 49 other slots equal
        // the decompiled constants bit-for-bit.
        assert_eq!(SUB_40CD20_DWORDS[0], (0, 0));
        assert_eq!(SUB_40CD20_DWORDS[1], (1, 0));
    }

    #[test]
    fn sub_4107b0_skill_factor_uses_all_dumped_multipliers() {
        assert_eq!(sub_4107b0_skill_factor(0, false, 0, false, 2), 0.91);
        assert_eq!(sub_4107b0_skill_factor(1, false, 0, false, 2), 0.95);
        assert_eq!(sub_4107b0_skill_factor(2, false, 0, false, 2), 1.05);
        assert_eq!(sub_4107b0_skill_factor(2, true, 0, false, 2), 1.1);
        assert_eq!(sub_4107b0_skill_factor(0, true, 0, false, 2), 0.95);
        assert_eq!(sub_4107b0_skill_factor(1, true, 0, false, 2), 1.0);
        let f = sub_4107b0_skill_factor(2, false, 1, true, 0);
        assert!((f - 1.05 * 1.05 * 0.95).abs() < 1e-6, "factor={f}");
        let f = sub_4107b0_skill_factor(1, false, 3, true, 1);
        assert!((f - 0.95 * 0.95 * 0.97).abs() < 1e-6, "factor={f}");
        // Time band only matters when the class-A flag is clear.
        assert_eq!(sub_4107b0_skill_factor(1, false, 1, false, 2), 0.95);
    }

    #[test]
    fn sub_4068f0_los_and_4062d0_thresholds_match_dump_constants() {
        let origin = [0.0_f32; 2];
        assert_eq!(
            sub_4068f0_update_flags(true, true, origin, [0.0, 0.0], -0.25, 0),
            1
        );
        assert_eq!(
            sub_4068f0_update_flags(true, true, origin, [200.0, 0.0], -0.25, 0),
            1
        );
        assert_eq!(
            sub_4068f0_update_flags(true, true, origin, [200.001, 0.0], -0.25, 0),
            0
        );
        assert_eq!(
            sub_4068f0_update_flags(true, true, origin, [0.0, 0.0], -0.25, 0),
            1
        );
        assert_eq!(
            sub_4068f0_update_flags(true, true, origin, [0.0, 0.0], -0.24, 0),
            0
        );
        assert_eq!(
            sub_4068f0_update_flags(true, true, origin, [0.0, 0.0], 0.0, 0),
            0
        );
        assert_eq!(
            sub_4068f0_update_flags(false, true, origin, [0.0, 0.0], 0.0, 0xA5),
            0xA5
        );

        assert_eq!(sub_4062d0_threshold(false, false).to_bits(), 0x433E_0000);
        assert_eq!(sub_4062d0_threshold(true, false).to_bits(), 0x4305_0000);
        assert_eq!(sub_4062d0_threshold(false, true).to_bits(), 0x42BE_0000);
        assert_eq!(sub_4062d0_threshold(true, true).to_bits(), 0x4285_0000);
        let mut threshold = sub_4062d0_threshold(false, true); // 95
        assert!(!sub_4062d0_vehicle_enabled(
            &mut threshold,
            false,
            false,
            false,
            1.0
        ));
        assert!(sub_4062d0_vehicle_enabled(
            &mut threshold,
            false,
            true,
            false,
            94.9
        ));
        assert!(!sub_4062d0_vehicle_enabled(
            &mut threshold,
            false,
            true,
            false,
            95.0
        ));
        assert!(sub_4062d0_vehicle_enabled(
            &mut threshold,
            false,
            true,
            true,
            150.0
        ));
        assert_eq!(threshold, 190.0); // +1524 resets the shared radius
        assert!(sub_4062d0_vehicle_enabled(
            &mut threshold,
            true,
            false,
            false,
            1e9
        ));
    }

    #[test]
    fn sub_406d70_and_406ed0_heading_paths_match_dump_angles() {
        let self_xz = [0.0_f32, 0.0];
        let at_node = |node: i32| -> [f32; 2] {
            match node {
                0 => [1.0, 1.0],
                1 => [1.0, 0.0],
                2 => [0.0, 1.0],
                3 => [-1.0, 0.0],
                _ => [1.0, 1.0],
            }
        };
        let h = sub_406d70_steer_heading(0.0, true, 0, 8, self_xz, at_node).unwrap();
        assert!((h - 0.125).abs() < 1e-5, "h={h}");
        assert_eq!(
            sub_406d70_steer_heading(17.8, false, 0, 8, self_xz, at_node),
            None
        );
        assert!(sub_406d70_steer_heading(17.8812, false, 0, 8, self_xz, at_node).is_some());
        // 20.0 * 3.0 / 6.0 = 10 steps; wraps node 3 -> 5 -> ... -> 1.
        let h = sub_406d70_steer_heading(20.0, true, 3, 8, self_xz, |n| at_node(n % 4)).unwrap();
        assert!((h - 0.0).abs() < 1e-5);
        let h = sub_406d70_steer_heading(-20.0, true, 0, 8, self_xz, |n| at_node(n.rem_euclid(4)))
            .unwrap();
        assert!((h - 0.25).abs() < 1e-5);

        assert_eq!(sub_406ed0_heading(true, -107, -0.25, || None), Some(0.75));
        assert_eq!(sub_406ed0_heading(true, -108, -0.25, || None), None);
        assert_eq!(sub_406ed0_heading(false, 0, 0.25, || None), None);
        assert_eq!(
            sub_406ed0_heading(true, -107, 0.25, || Some(9.0)),
            Some(0.25)
        );
    }

    #[test]
    fn sub_412150_and_411fe0_selection_and_penalties_match_dump_constants() {
        let slots = [Some((4.9, 3, 77)), Some((4.9, 0, 88)), Some((4.9, 6, 99))];
        assert_eq!(sub_412150_select(9.9, true, &slots), 77);
        let good = [None, None, Some((1.0, 2, 42))];
        assert_eq!(sub_412150_select(9.9, true, &good), 42);
        assert_eq!(sub_412150_select(10.0, true, &good), 0);
        assert_eq!(sub_412150_select(0.0, false, &good), 0);
        let later = [Some((1.0, 2, 10)), Some((0.0, 1, 20)), None];
        assert_eq!(sub_412150_select(0.0, true, &later), 20);

        let entries = [Some((0.0, 1, 0)), Some((0.0, 5, 0)), None];
        assert_eq!(
            sub_411fe0_penalties(12.0, 12.0, 12.0, true, true, &entries),
            [-28, -7, 0]
        );
        assert_eq!(
            sub_411fe0_penalties(12.0, 12.0, 12.0, false, true, &entries),
            [0, 0, 0]
        );
        assert_eq!(
            sub_411fe0_penalties(12.0, 12.0, 12.0, true, false, &entries),
            [0, 0, 0]
        );
    }

    #[test]
    fn sub_419090_and_418130_speed_snap_math_matches_dump_constants() {
        let entries = [Some((0.0, 1, 0)), Some((0.0, 5, 0)), None];
        assert_eq!(
            sub_419090_penalties(12.0, 12.0, 12.0, true, &entries),
            [-28, -7, 0]
        );
        assert_eq!(
            sub_419090_penalties(12.0, 12.0, 12.0, false, &entries),
            [0, 0, 0]
        );

        let target = Sub418130Target {
            speed_2080: 5.0,
            speed_abs_2084: 3.0,
            field_152: 0.0,
        };
        // Opposite sign: steer *= 0.4.
        assert_eq!(sub_418130_steer_snap(10.0, -1.0, 0.0, Some(target), 0), 4.0);
        // The int((own38 + t152 + 5) * 13/60) threshold gates the 0.9 snap.
        assert_eq!(sub_418130_steer_snap(0.0, 1.0, 0.0, Some(target), 0), 4.5);
        // Late branch: 5*0.579...-0.5 truncates to 2, max(4)=4; v8=10.
        assert_eq!(
            sub_418130_steer_snap(5.0, 1.0, -20.0, Some(target), 0),
            -5.0
        );
        assert_eq!(
            sub_418130_steer_snap(
                -5.0,
                1.0,
                -20.0,
                Some(Sub418130Target {
                    speed_2080: 6.0,
                    ..target
                }),
                0
            ),
            16.0
        );
        assert_eq!(sub_418130_steer_snap(7.0, 1.0, 0.0, None, 0), 7.0);
    }

    #[test]
    fn sub_427520_430ed0_4391b0_formulas_match_dump_constants() {
        assert_eq!(sub_427520_steer_factor(None, None), 65536);
        assert_eq!(sub_427520_steer_factor(Some(110.0), None), 43690);
        assert_eq!(sub_427520_steer_factor(Some(110.0), Some(110.0)), 65536);
        assert_eq!(sub_427520_steer_factor(Some(110.0), Some(220.0)), 131072);

        assert_eq!(
            sub_430ed0_damped_velocity(10.0, 5.0, true, true, 2),
            (8.0, 4.0)
        );
        assert_eq!(
            sub_430ed0_damped_velocity(10.0, 5.0, false, true, 2),
            (10.0, 5.0)
        );
        assert_eq!(
            sub_430ed0_damped_velocity(10.0, 5.0, true, false, 2),
            (10.0, 5.0)
        );
        assert_eq!(
            sub_430ed0_damped_velocity(10.0, 5.0, true, true, 1),
            (10.0, 5.0)
        );

        assert_eq!(sub_4391b0_delta(1.5, 3.5), 128.0);
        assert_eq!(sub_4391b0_delta(2.0, 1.0), -64.0);
        assert_eq!(sub_4391b0_delta(0.5, 0.5), 0.0);
    }

    #[test]
    fn sub_4493f0_and_4494b0_pitch_smoke_match_dump_constants() {
        assert_eq!(sub_4493f0_pitch_factor(2.5, 0.0), 0.0);
        assert_eq!(sub_4493f0_pitch_factor(2.5, 100.0).abs() < 1e-6, true);
        let value = sub_4493f0_pitch_factor(2.0, 16.0);
        assert!(
            (value - std::f32::consts::SQRT_2).abs() < 1e-5,
            "value={value}"
        );
        let value = sub_4493f0_pitch_factor(2.5, 32.0);
        assert!((value - 2.5).abs() < 1e-4, "value={value}");
        assert_eq!(sub_4493f0_pitch_factor(2.5, -10.0), 0.0);

        let mut calls = 0;
        let r = sub_4494b0_update(2.0, 4.0, 1.0, 10.0, || {
            calls += 1;
            if calls == 1 {
                200
            } else {
                10
            }
        });
        assert!(r.active);
        assert_eq!(calls, 2);
        assert!((r.factor_2332 - 0.333_333_34).abs() < 1e-5, "r={r:?}");
        assert!((r.factor_2340 - 0.666_666_7).abs() < 1e-5, "r={r:?}");
        assert_eq!(r.flag_2335, 0x80);
        assert_eq!(r.flag_2343, 0x00);
        let mut no_rng = || {
            panic!("rng must not run below speed 5");
        };
        let r = sub_4494b0_update(2.0, 4.0, 1.0, 4.9, &mut no_rng);
        assert!(!r.active);
        let r = sub_4494b0_update(1.0, 1.0, 1.0, 100.0, || 0);
        assert_eq!(r.speed_factor, 1.5); // clamp upper bound
    }

    #[test]
    fn sub_454cd0_461ed0_462030_match_dump_constants() {
        assert_eq!(sub_454cd0_masks(0x0f, 0x33, 0x01), (0x03, 0x01));
        assert_eq!(sub_454cd0_masks(0x0f, 0x30, 0x01), (0x00, 0x00));
        assert_eq!(sub_454cd0_blend_value(0.0_f32.to_bits(), true), 1.0);
        assert_eq!(sub_454cd0_blend_value(1.0_f32.to_bits(), true), 0.2);
        assert!((sub_454cd0_blend_value(0.5_f32.to_bits(), true) - 0.6).abs() < 1e-6);
        assert_eq!(sub_454cd0_blend_value(0.0_f32.to_bits(), false), 0.2);
        assert_eq!(sub_454cd0_blend_value(2.0_f32.to_bits(), true), 0.2);

        let mut state = Sub461ed0State {
            yaw_744: 1.0,
            pitch_748: 2.0,
            velocity_88: 10.0,
            velocity_92: 20.0,
            velocity_96: 3.0,
            speed_220_bits: 0x3F19_999A,
            count_720: 9,
        };
        assert_eq!(sub_461ed0_update(&mut state, 6), 0.95);
        assert!((state.yaw_744 - 1.64).abs() < 1e-5, "state={state:?}");
        assert!((state.pitch_748 - 1.68).abs() < 1e-5, "state={state:?}");
        assert!((state.velocity_88 - 9.5).abs() < 1e-5);
        assert!((state.velocity_92 - 19.0).abs() < 1e-4);
        let mut state = Sub461ed0State {
            speed_220_bits: 0x3F19_999A,
            ..state
        };
        sub_461ed0_update(&mut state, -6);
        assert!((state.yaw_744 - 1.0).abs() < 1e-5);
        let mut low = Sub461ed0State {
            speed_220_bits: 0x3F19_9999,
            ..state
        };
        let before = (low.velocity_88, low.velocity_92, low.velocity_96);
        assert_eq!(sub_461ed0_update(&mut low, 99), 0.8);
        assert_eq!(
            (low.velocity_88, low.velocity_92, low.velocity_96),
            (before.0 * 0.8, before.1 * 0.8, before.2 * 0.8)
        );

        let base = Sub462030State {
            flag_816: 0,
            state_704: 0,
            angle_24: 0.0,
            accum_780: 0.0,
            cos_arg_812: 0.0,
            speed_220_bits: 0,
            yaw_748: 0.0,
            pitch_740: 0.0,
            index_716: 0,
            index_712: 0,
            value_800: 0.0,
            value_804: 0.0,
            value_788: 0.0,
            value_796: 0.0,
            value_776: 0.0,
            value_784: 0.0,
            value_20: 1.0,
            value_28: 1.0,
        };
        let mut low = base;
        low.value_20 = 1.0;
        low.value_28 = 0.5;
        sub_462030_update(&mut low, |_| {});
        assert!((low.value_20 - 0.9).abs() < 1e-6);
        assert!((low.value_28 - 0.45).abs() < 1e-6);

        let mut snap = base;
        snap.flag_816 = 1;
        snap.angle_24 = 1.0;
        snap.accum_780 = 0.5;
        sub_462030_update(&mut snap, |_| {});
        assert!(
            (snap.accum_780 - 1.446_348).abs() < 1e-3,
            "accum={}",
            snap.accum_780
        );

        let mut clamp = base;
        clamp.flag_816 = 1;
        clamp.state_704 = 2;
        sub_462030_update(&mut clamp, |_| {});
        assert!(
            (clamp.accum_780 - 1.0).abs() < 1e-4,
            "accum={}",
            clamp.accum_780
        );
        let mut high = base;
        high.speed_220_bits = 0x3F19_999A;
        high.yaw_748 = 10.0;
        high.pitch_740 = 10.0;
        high.value_800 = 1.0;
        high.value_804 = 2.0;
        high.value_776 = 1.0;
        high.value_788 = 2.0;
        high.value_784 = 1.0;
        high.value_796 = 3.0;
        let mut callbacks = 0;
        sub_462030_update(&mut high, |_| callbacks += 1);
        assert_eq!(callbacks, 2);
        assert!((high.yaw_748 - 8.6).abs() < 1e-4);
        assert!((high.pitch_740 - 9.3).abs() < 1e-4);
        assert!((high.value_776 - 0.84).abs() < 1e-5);
        assert!((high.value_784 - 0.991).abs() < 1e-5);
    }

    #[test]
    fn sub_476b80_476c20_47f6a0_47f560_slider_math_matches_dump_constants() {
        assert_eq!(sub_476b80_add(0.2, 0.3), Some(0.5));
        assert_eq!(sub_476b80_add(0.2, -0.3), None);
        assert_eq!(sub_476b80_add(0.2, -0.2), Some(0.0));
        assert_eq!(sub_476c20_set(0.25), Some(0.25));
        assert_eq!(sub_476c20_set(-0.01), None);
        assert_eq!(SUB_476B80_MAX.to_bits(), 0x7645_3719);
        assert_eq!(sub_476c20_set(SUB_476B80_MAX), Some(SUB_476B80_MAX));

        assert_eq!(sub_47f6a0_slider_value(0.0), 1.0);
        assert_eq!(sub_47f6a0_slider_value(65_536.0), 0.0);
        assert_eq!(sub_47f6a0_slider_value(32_768.0), 0.5);

        let ok = sub_47f560_rebalance(Sub47f560Values {
            first: 0.2,
            second: 0.3,
            saved_first: 0.2,
            saved_second: 0.3,
        });
        assert!(!ok.active);
        let adjust_second = sub_47f560_rebalance(Sub47f560Values {
            first: 0.6,
            second: 0.5,
            saved_first: 0.6,
            saved_second: 0.4,
        });
        assert!(adjust_second.active);
        let (which, value) = adjust_second.modified.unwrap();
        assert!(which);
        assert!((value - 0.3).abs() < 1e-7, "value={value}");
        let adjust_first = sub_47f560_rebalance(Sub47f560Values {
            first: 0.5,
            second: 0.45,
            saved_first: 0.4,
            saved_second: 0.45,
        });
        let (which, value) = adjust_first.modified.unwrap();
        assert!(!which);
        assert!((value - 0.45).abs() < 1e-7, "value={value}");
        let stable = sub_47f560_rebalance(Sub47f560Values {
            first: 0.6,
            second: 0.5,
            saved_first: 0.6,
            saved_second: 0.5,
        });
        assert!(stable.active && stable.modified.is_none());
    }

    #[test]
    fn sub_4122a0_41d3c0_43dde0_timing_and_ring_match_decompiled_math() {
        let mut state = Sub4122a0State {
            dword_244: 10,
            dword_1720: 5,
            dword_1716: 0,
            float_2084: 2.0,
            dword_1460_60: 0,
        };
        assert_eq!(
            sub_4122a0_step(&mut state, 3, 1, 100, 0),
            Sub4122a0Action::None
        );
        assert_eq!(state.dword_1720, 5);
        assert_eq!(
            sub_4122a0_step(&mut state, 0, 0, 2000, 0),
            Sub4122a0Action::UpdateLapBest
        );
        assert_eq!(state.dword_1720, 10);
        assert_eq!(state.dword_1716, 2000);
        let mut state = Sub4122a0State {
            dword_244: 4,
            dword_1720: 5,
            dword_1716: 1000,
            float_2084: 2.0,
            dword_1460_60: 0,
        };
        assert_eq!(
            sub_4122a0_step(&mut state, 0, 0, 2000, 1000),
            Sub4122a0Action::CallTimeout
        );
        assert_eq!(state.dword_1716, 2000);
        let mut state = Sub4122a0State {
            dword_1716: 1400,
            ..state
        };
        assert_eq!(
            sub_4122a0_step(&mut state, 0, 0, 2000, 1000),
            Sub4122a0Action::None
        );

        let table = sub_41d3c0_harmonic_table();
        assert_eq!(table[0], 0.0);
        assert_eq!(table[1], 4.0);
        assert_eq!(table[2], 2.0);
        assert_eq!(table[4], 1.0);
        assert_eq!(table[10].to_bits(), 0.4_f32.to_bits());
        assert_eq!(table[79].to_bits(), (1.0_f32 / 19.75_f32).to_bits());

        let mut calls = 0;
        let (table, result) = sub_43dde0_build_successor(|first| {
            calls += 1;
            if first {
                4
            } else {
                match calls {
                    2 => 9,
                    3 => 22,
                    _ => 0,
                }
            }
        });
        assert_eq!(result, 0);
        assert!(table[..4].iter().all(|&x| x == 4));
        assert_eq!(table[4], 9);
        assert_eq!(table[9], 22);
        let (table, result) = sub_43dde0_build_successor(|first| if first { 0 } else { 0 });
        assert_eq!(result, 0);
        assert_eq!(table, [2; 32]);
    }

    #[test]
    fn sub_442e50_443a90_443d40_44b3e0_menu_helpers() {
        let widget = [7.0_f32; 7];
        assert_eq!(
            sub_442e50_copy(true, true, Some(&widget), &SUB_442E50_DEFAULT),
            &widget
        );
        assert_eq!(
            sub_442e50_copy(true, false, Some(&widget), &SUB_442E50_DEFAULT),
            &SUB_442E50_DEFAULT
        );
        assert_eq!(
            sub_442e50_copy(true, true, None, &SUB_442E50_DEFAULT),
            &SUB_442E50_DEFAULT
        );

        let mut state = [9.0_f32; 7];
        let mut applied = 0;
        let r = sub_443a90_reset(1, true, &mut state, || applied += 1);
        assert_eq!(r.return_value, 2);
        assert!(r.selected && r.reset_applied);
        assert_eq!(applied, 1);
        assert_eq!(state, SUB_442E50_DEFAULT);
        let mut untouched = [9.0_f32; 7];
        let r = sub_443a90_reset(1, false, &mut untouched, || applied += 1);
        assert_eq!(r.return_value, 2);
        assert!(!r.reset_applied);
        assert_eq!(untouched, [9.0; 7]);
        let r = sub_443a90_reset(0, true, &mut untouched, || applied += 1);
        assert_eq!(r.return_value, 0);
        assert!(!r.selected);

        let mut registered = None;
        assert_eq!(
            sub_443d40_register(13, true, true, |a, b, c| registered = Some((a, b, c))),
            2
        );
        assert_eq!(registered, Some((0, 1, 0)));
        registered = None;
        assert_eq!(
            sub_443d40_register(12, true, true, |a, b, c| registered = Some((a, b, c))),
            0
        );
        assert_eq!(
            sub_443d40_register(13, false, true, |a, b, c| registered = Some((a, b, c))),
            0
        );
        assert!(registered.is_none());

        let mut scores = Vec::new();
        let mut effects = Vec::new();
        let calls = sub_44b3e0_trigger(
            2,
            1 << 2,
            true,
            0.91,
            21.0,
            |i| scores.push(i),
            |v| effects.push(v),
        );
        assert_eq!(calls.score_calls, 2);
        assert_eq!(calls.effect_calls, 1);
        assert_eq!(scores, [2, 2]);
        assert_eq!(effects, [10.5]);
        assert_eq!(
            sub_44b3e0_trigger(3, 1 << 2, true, 0.91, 21.0, |_| {}, |_| {}),
            Sub44b3e0Calls::default()
        );
        assert_eq!(
            sub_44b3e0_trigger(2, 1 << 2, false, 0.91, 21.0, |_| {}, |_| {}),
            Sub44b3e0Calls::default()
        );
        assert_eq!(
            sub_44b3e0_trigger(2, 1 << 2, true, 0.89, 21.0, |_| {}, |_| {}),
            Sub44b3e0Calls::default()
        );
        let calls = sub_44b3e0_trigger(1, 0b10, true, 1.0, 6.0, |_| {}, |_| {});
        assert_eq!(calls.score_calls, 1);
        assert_eq!(calls.effect_calls, 0);
    }

    #[test]
    fn sub_451510_451570_and_wrappers_dispatch_dumped_opcodes() {
        let mut seen = Vec::new();
        assert_eq!(sub_451510_apply(0x1234, |op, v| seen.push((op, v))), 1);
        assert_eq!(
            seen,
            [
                (0, 0x1234),
                (1, 0x1234),
                (4, 0x1234),
                (3, 0x1234),
                (2, 0x1234)
            ]
        );

        macro_rules! check_wrapper {
            ($wrapper:path, $expected:expr) => {{
                let mut cursor = 0x55;
                let mut seen_op = -1;
                let result = $wrapper(&mut cursor, 77, 99, |op, a3, a4| {
                    seen_op = op;
                    assert_eq!((a3, a4), (99, 77));
                    op + 100
                });
                assert_eq!(cursor, 1, "opcode {}", $expected);
                assert_eq!(seen_op, $expected);
                assert_eq!(result, $expected + 100);
            }};
        }
        check_wrapper!(sub_4515a0_open, 0);
        check_wrapper!(sub_4515c0_close, 5);
        check_wrapper!(sub_4515f0_read, 6);
        check_wrapper!(sub_451620_write, 3);
        check_wrapper!(sub_451650_seek, 2);
        check_wrapper!(sub_451680_stat, 4);
        check_wrapper!(sub_4516b0_other, 1);
    }

    #[test]
    fn sub_46fba0_fc20_fca0_fallback_loops_terminate_on_stable_ring() {
        let ring = Cell::new([1_i32, 1, 2]);
        let ticks = Cell::new(0);
        let drawn = Cell::new(0_i32);
        let result = sub_46fba0_fallback(
            || ring.get(),
            || {
                ticks.set(ticks.get() + 1);
                10
            },
            |v| {
                drawn.set(v);
                ring.set([7, 1, 2]);
            },
        );
        assert_eq!(result, 7);
        assert_eq!(ticks.get(), 1);
        assert_eq!(drawn.get(), 10);

        let ring = Cell::new([2_i32, 1, 1]);
        let got = sub_46fc20_fallback(|| ring.get(), || 11, |_| ring.set([2, 3, 1]));
        assert_eq!(got, 3);

        let ring = Cell::new([2_i32, 1, 1]);
        let got = sub_46fca0_fallback(|| ring.get(), || 12, |_| ring.set([2, 1, 5]));
        assert_eq!(got, 5);

        let ring = Cell::new([4_i32, 5, 9]);
        let result = sub_46fba0_fallback(
            || ring.get(),
            || panic!("already stable; no draw expected"),
            |_| panic!("already stable; no draw expected"),
        );
        assert_eq!(result, 4);
    }

    #[test]
    fn sub_47a020_47c450_441c40_441ca0_packets_and_names() {
        assert_eq!(
            sub_47a020_packet(0x7E, [0x1122_3344, 0x5566_7788, 0x99AA_BBCC]),
            [
                12, 0x7E, 0, 0, 0x44, 0x33, 0x22, 0x11, 0x88, 0x77, 0x66, 0x55, 0xCC, 0xBB, 0xAA,
                0x99
            ]
        );
        let mut block = vec![0_u8; 100];
        block[..8].copy_from_slice(b"4.1.0.0\0");
        block[50..58].copy_from_slice(b"4.2.0.0\0");
        let banner = sub_47c450_banner(&block);
        assert_eq!(banner.heading, "Game Versions Differ:");
        assert_eq!(banner.local, "Local = 4.1.0.0");
        assert_eq!(banner.host, "Host  = 4.2.0.0");

        assert_eq!(sub_441c40_path(1, 2, 7), ("c:\\01\\0009.tga".to_owned(), 8));
        assert_eq!(
            sub_441ca0_path(3, 0, 123),
            ("c:\\T03\\0123.tga".to_owned(), 124)
        );
    }

    #[test]
    fn sub_475590_475630_4754e0_record_io_layout() {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&0x1111_2222_u32.to_le_bytes());
        bytes.extend_from_slice(&0x3333_4444_u32.to_le_bytes());
        bytes.extend_from_slice(&0x5555_6666_7777_8888_u64.to_le_bytes());
        bytes.extend_from_slice(&0x9999_AAAA_u32.to_le_bytes());
        let mut cursor = Cursor::new(bytes.clone());
        let header = sub_475590_read_header(&mut cursor).unwrap();
        assert_eq!(
            header,
            Sub475590Header {
                first: 0x1111_2222,
                second: 0x3333_4444,
                wide: 0x5555_6666_7777_8888,
                last: 0x9999_AAAA
            }
        );
        let mut short = Cursor::new(&bytes[..3]);
        assert_eq!(sub_475590_read_header(&mut short), Err(1));

        let mut good = Vec::new();
        sub_4754e0_write_header(
            &mut good,
            0x1111_2222,
            0x3333_4444,
            0x5555_6666_7777_8888,
            0x9999_AAAA,
        );
        assert_eq!(good.len(), 20);
        assert_eq!(good, bytes);
        let mut versioned = good.clone();
        versioned[0..4].copy_from_slice(&2_u32.to_le_bytes());
        let mut cursor = Cursor::new(versioned.clone());
        assert_eq!(sub_475630_read_versioned(&mut cursor), Ok(()));
        versioned[0..4].copy_from_slice(&1_u32.to_le_bytes());
        let mut cursor = Cursor::new(versioned);
        assert_eq!(sub_475630_read_versioned(&mut cursor), Err(-1));
        let mut short = Cursor::new(good[..10].to_vec());
        assert_eq!(sub_475630_read_versioned(&mut short), Err(-1));

        struct FailingWriter;
        impl Write for FailingWriter {
            fn write(&mut self, _buf: &[u8]) -> std::io::Result<usize> {
                Err(std::io::Error::new(std::io::ErrorKind::Other, "full"))
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        assert_eq!(sub_4754e0_write_header(&mut FailingWriter, 0, 0, 0, 0), 1);
    }

    #[test]
    fn sub_442960_visibility_and_43db00_cap() {
        assert_eq!(
            sub_442960_visibility(4, true),
            Sub442960Visibility {
                showcase_enabled: true,
                compare_enabled: true
            }
        );
        assert_eq!(
            sub_442960_visibility(5, true),
            Sub442960Visibility {
                showcase_enabled: false,
                compare_enabled: false
            }
        );
        assert_eq!(
            sub_442960_visibility(5, false),
            Sub442960Visibility {
                showcase_enabled: true,
                compare_enabled: false
            }
        );
        assert_eq!(
            sub_442960_visibility(6, false),
            Sub442960Visibility {
                showcase_enabled: true,
                compare_enabled: false
            }
        );
        assert_eq!(sub_43db00_camera_count(None), 0);
        assert_eq!(sub_43db00_camera_count(Some(0)), 0);
        assert_eq!(sub_43db00_camera_count(Some(32)), 32);
        assert_eq!(sub_43db00_camera_count(Some(33)), 32);
        assert_eq!(sub_43db00_camera_count(Some(100)), 32);
        assert_eq!(sub_43db00_camera_count(Some(-1)), -1);
    }
}
