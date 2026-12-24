//! Retail 4.50 alignment batch 218 (`0x00401000..0x00480000`).
//!
//! Every entry started as an `untouched`, non-library, non-thunk,
//! `decompiled_ok` inventory function.  The bodies live in
//! `re/decompiled/all/*.c`; numeric constants quoted below were read from
//! `build/rdc/pairfinal.full.bin`.  The helpers keep deterministic arithmetic,
//! word layouts and state transitions separate from audio, physics, rendering
//! and game-state callbacks.  Rows with a substantial unmodelled path are
//! `partial` in the ledger; tests only compare integer words, records and
//! IEEE-754 bit patterns.

#![allow(dead_code)]

fn f32_bits(value: f32) -> u32 {
    value.to_bits()
}

// ---------------------------------------------------------------------------
// 0x00479030 -- slot comparison table
// ---------------------------------------------------------------------------

/// `sub_479030`: maps a candidate index to the comparison slot used by the
/// low (index < 19) and high (index >= 19) global banks.
pub fn sub_479030_slot(index: i32) -> Option<usize> {
    match index {
        0 | 1 | 19 | 20 => Some(0),
        2 | 21 => Some(1),
        3 | 22 => Some(2),
        _ => None,
    }
}

/// `sub_479030`: returns `None` when the switch falls through untouched.
/// Otherwise reports whether the rolled id equals the bank's expected word.
pub fn sub_479030_check(index: i32, rolled: u32, low: [u32; 3], high: [u32; 3]) -> Option<bool> {
    let slot = sub_479030_slot(index)?;
    let expected = if index >= 19 { high[slot] } else { low[slot] };
    Some(rolled == expected)
}

// ---------------------------------------------------------------------------
// 0x00429FF0 -- score / position voice selection
// ---------------------------------------------------------------------------

/// `sub_429FF0` mode 1 (`dword_7C4BEC == 1`): 50 is the inclusive roll limit.
pub fn sub_429ff0_mode1(a1: u32, current: u32, roll_100: u32) -> u32 {
    if a1 == 1 {
        if roll_100 <= 0x32 {
            33
        } else {
            32
        }
    } else if current == a1 {
        if roll_100 <= 0x32 {
            a1 + 32
        } else {
            41
        }
    } else {
        a1 + 32
    }
}

/// `sub_429FF0`: current score 2 selects 18 for first place and 28 otherwise.
pub fn sub_429ff0_current_two(a1: u32) -> u32 {
    if a1 == 1 {
        18
    } else {
        28
    }
}

/// `sub_429FF0`: non-mode-1 default table.
pub fn sub_429ff0_base(a1: u32, roll_3: u32, roll_bit: u32) -> u32 {
    if a1 < 2 {
        if a1 == 1 {
            roll_3 % 3 + 16
        } else {
            a1 + 19
        }
    } else if a1 <= 2 {
        (roll_bit & 1) + 19
    } else if a1 == 3 {
        (roll_bit & 1) + 21
    } else {
        a1 + 19
    }
}

/// `sub_429FF0`: when the current score equals `a1`, a roll above 50 in
/// classic mode forces 28; otherwise the positional id is rebuilt.
pub fn sub_429ff0_current_confirm(a1: u32, roll_100: u32, mode: u32) -> u32 {
    if roll_100 > 0x32 && mode < 1 {
        return 28;
    }
    if a1 < 2 {
        a1 + 19
    } else if a1 <= 2 {
        19
    } else if a1 == 3 {
        21
    } else {
        a1 + 19
    }
}

// ---------------------------------------------------------------------------
// 0x0043AEE0 -- ellipsoid contact response
// ---------------------------------------------------------------------------

/// `sub_43AEE0`: tests the transposed normal against the extents padded by
/// `flt_592A05` (`0x40000000` = 2.0 in pairfinal).
pub fn sub_43aee0_inside(normal: [f32; 3], extents: [f32; 3]) -> bool {
    let lx = f64::from(extents[0]) + 2.0;
    let ly = f64::from(extents[1]) + 2.0;
    let lz = f64::from(extents[2]) + 2.0;
    f64::from(normal[0]).abs() < lx
        && f64::from(normal[1]).abs() < ly
        && f64::from(normal[2]).abs() < lz
}

/// `sub_43AEE0`: vertical solution `sqrt(ly^2 * (1 - nz^2/lz^2 - nx^2/lx^2))`.
pub fn sub_43aee0_vertical_solution(normal: [f32; 3], extents: [f32; 3]) -> Option<f64> {
    if !sub_43aee0_inside(normal, extents) {
        return None;
    }
    let lx = f64::from(extents[0]) + 2.0;
    let ly = f64::from(extents[1]) + 2.0;
    let lz = f64::from(extents[2]) + 2.0;
    let nx = f64::from(normal[0]);
    let nz = f64::from(normal[2]);
    let residual = 1.0 - (nz * nz / (lz * lz) + nx * nx / (lx * lx));
    if residual >= 0.0 {
        Some((ly * ly * residual).sqrt())
    } else {
        None
    }
}

/// `sub_43AEE0`: response direction from the signed y component.
pub fn sub_43aee0_direction(normal_y: f32) -> f64 {
    if normal_y <= 0.0 {
        -1.0
    } else {
        1.0
    }
}

// ---------------------------------------------------------------------------
// 0x00423630 -- engine sound trigger groups
// ---------------------------------------------------------------------------

/// `sub_423630`: first bank, 8000 roll with threshold 0x1E78.
pub fn sub_423630_bank_a(t: i32, roll: u32) -> bool {
    ((235..=485).contains(&t) || (580..=850).contains(&t)) && roll % 0x1F40 > 0x1E78
}

/// `sub_423630`: second bank (`65 < t < 85`, 5000 roll, threshold 0x137E).
pub fn sub_423630_bank_b(t: i32, roll: u32) -> bool {
    t > 65 && t < 85 && roll % 0x1388 > 0x137E
}

/// `sub_423630`: third bank (`935 < t < 940`, laps > 10, threshold 0x1374).
pub fn sub_423630_bank_c(t: i32, roll: u32, laps: i32) -> bool {
    t > 935 && t < 940 && laps > 10 && roll % 0x1388 > 0x1374
}

/// `sub_423630`: symbol low seven bits and the 28..127 duration formula.
pub fn sub_423630_symbol(roll: u32) -> u8 {
    (roll & 0x7F) as u8
}

pub fn sub_423630_duration(roll: u32) -> u32 {
    roll % 0x64 + 28
}

// ---------------------------------------------------------------------------
// 0x004118C0 -- follow-up flag update
// ---------------------------------------------------------------------------

/// `sub_4118C0`: `v4 = dword_5CCE68 - laps + 1`.
pub fn sub_4118c0_v4(frame: i32, laps: i32) -> i32 {
    frame.wrapping_sub(laps).wrapping_add(1)
}

/// `sub_4118C0`: all outer guards that permit setting bit 0x80.
pub fn sub_4118c0_gate_clear(
    dword_7c4d10: u32,
    blocker_zero: bool,
    byte_1449: u8,
    sum_nonzero: i32,
) -> bool {
    dword_7c4d10 != 0 && blocker_zero && (byte_1449 & 2) == 0 && sum_nonzero == 0
}

/// `sub_4118C0`: comparison against `*(float*)(a1+2072)` and `v4`.
pub fn sub_4118c0_should_mark(measured: f32, target: f32, v4: i32) -> bool {
    let m = f64::from(measured);
    let t = f64::from(target);
    (m <= t && v4 != 2) || (m >= t && v4 != 0)
}

// ---------------------------------------------------------------------------
// 0x00423AF0 -- road-event sound slots
// ---------------------------------------------------------------------------

/// `sub_423AF0`: the road-position window `920..=1066`.
pub fn sub_423af0_range(t: i32) -> bool {
    (920..=1066).contains(&t)
}

/// `sub_423AF0`: active slot timer tick.  Returns true exactly when the slot
/// empties, after reloading the timer and decrementing the repeat count.
pub fn sub_423af0_tick(active: &mut i32, timer: &mut u16, reload: u16) -> bool {
    if *active == 0 {
        return false;
    }
    *timer = timer.wrapping_sub(1);
    if *timer != 0 {
        return false;
    }
    *active -= 1;
    *timer = reload;
    true
}

/// `sub_423AF0`: new repeat count `roll % 7 + 1`.
pub fn sub_423af0_new_count(roll: u32) -> i32 {
    (roll % 7) as i32 + 1
}

/// `sub_423AF0`: reload `8 * (roll % 5) + (roll2 & 0xF) + 8`.
pub fn sub_423af0_new_reload(roll: u32, roll2: u32) -> u16 {
    (8 * (roll % 5) + (roll2 & 0xF) + 8) as u16
}

/// `sub_423AF0`: emitted symbol `(roll & 0x3F) + 64`, fallback `+ 58`.
pub fn sub_423af0_symbol(roll: u32) -> u8 {
    (roll & 0x3F) as u8 + 64
}

pub fn sub_423af0_fallback_symbol(roll: u32) -> u8 {
    (roll & 0x3F) as u8 + 58
}

/// `sub_423AF0`: bank word in demo mode, otherwise `roll % 0xFFFF`.
pub fn sub_423af0_bank(mode_one: bool, a3: bool, roll: u32) -> u32 {
    if mode_one {
        if a3 {
            49152
        } else {
            0x3FFF
        }
    } else {
        roll % 0xFFFF
    }
}

// ---------------------------------------------------------------------------
// 0x0040D6B0 -- heading/vector damping
// ---------------------------------------------------------------------------

/// `sub_40D6B0`: row-vector times matrix (the decompiled code builds the
/// transpose first, then sums `row[0]*t[0][j] + row[1]*t[1][j] + row[2]*t[2][j]`
/// in x87 double precision and stores f32).
pub fn sub_40d6b0_row_matrix(row: [f32; 3], m: [[f32; 3]; 3]) -> [f32; 3] {
    let mut out = [0.0f32; 3];
    for (j, slot) in out.iter_mut().enumerate() {
        *slot = (f64::from(row[0]) * f64::from(m[0][j])
            + f64::from(row[1]) * f64::from(m[1][j])
            + f64::from(row[2]) * f64::from(m[2][j])) as f32;
    }
    out
}

/// `sub_40D6B0`: `|value| > limit ? value * 0.958f : value`.
pub fn sub_40d6b0_clamp_scale(value: f32, limit: f32, factor: f32) -> f32 {
    if f64::from(value).abs() > f64::from(limit) {
        (f64::from(value) * f64::from(factor)) as f32
    } else {
        value
    }
}

/// `sub_40D6B0`: integer bit gate against 1091505331 (`0x410F0CB3`, 8.9406f).
pub fn sub_40d6b0_gate(bits: u32) -> bool {
    bits <= 1_091_505_331
}

// ---------------------------------------------------------------------------
// 0x00424B40 -- engine sound trigger groups
// ---------------------------------------------------------------------------

pub fn sub_424b40_range_a(t: i32) -> bool {
    (980..=1115).contains(&t)
}

pub fn sub_424b40_range_b(t: i32) -> bool {
    t > 1218 || t < 73 || (t > 126 && t < 177)
}

pub fn sub_424b40_first_symbol(roll: u32) -> Option<u8> {
    if roll % 0x1F40 > 0x1F27 {
        Some((roll & 0x7F) as u8)
    } else {
        None
    }
}

pub fn sub_424b40_second_symbol(roll: u32) -> Option<u8> {
    if roll % 0x1F40 > 0x1EDC {
        Some(((roll & 0x1F) + 64) as u8)
    } else {
        None
    }
}

pub fn sub_424b40_outer_symbol(roll: u32) -> Option<u8> {
    if roll % 0x1F40 > 0x1E14 {
        Some(((roll & 0x1F) + 64) as u8)
    } else {
        None
    }
}

pub fn sub_424b40_outer_terminal(roll: u32) -> bool {
    roll % 0x1F40 > 0x1F2C
}

// ---------------------------------------------------------------------------
// 0x00429650 -- nearest four contact candidates
// ---------------------------------------------------------------------------

pub const SUB_429650_INITIAL_DISTANCE: i32 = 100_000;

/// `sub_429650`: candidate filter (flags bit 2, state bit 0, alive byte).
pub fn sub_429650_eligible(
    flag_504: u8,
    is_local: bool,
    two_player: bool,
    flag_1448: u8,
    alive: u8,
) -> bool {
    let first = (flag_504 & 4) == 0 || (two_player && !is_local);
    first && (flag_1448 & 1) == 0 && alive != 0
}

/// `sub_429650`: stable insertion into the four-slot `(candidate, distance)`
/// table, rejecting distances >= 75 and keeping initial 100000 sentinels.
pub fn sub_429650_insert(slots: &mut [(u32, i32); 4], candidate: u32, distance: i32) -> bool {
    if distance >= 75 {
        return false;
    }
    for j in 0..4 {
        if distance < slots[j].1 {
            let mut k = 3;
            while k > j {
                slots[k] = slots[k - 1];
                k -= 1;
            }
            slots[j] = (candidate, distance);
            return true;
        }
    }
    false
}

/// `sub_429650`: `slot[2] = distance * distance`.
pub fn sub_429650_squared(distance: i32) -> i32 {
    distance * distance
}

// ---------------------------------------------------------------------------
// 0x004311F0 -- particle activation / coalescing cleanup
// ---------------------------------------------------------------------------

/// `sub_4311F0`: activation when the metric is strictly below the sum of the
/// particle's radius and the other radius.
pub fn sub_4311f0_activation_gate(metric: f32, base_radius: f32, other_radius: f32) -> bool {
    f64::from(metric) < f64::from(base_radius) + f64::from(other_radius)
}

/// `sub_4311F0`: cleanup predicate at the end of the scan.
pub fn sub_4311f0_cleanup_candidate(
    active: bool,
    word_420: u16,
    int_412: i32,
    x_88: f32,
    y_92: f32,
    z_96: f32,
) -> bool {
    active
        && word_420 == 0
        && int_412 < 1_041_865_114
        && f64::from(y_92).abs() < 0.05
        && f64::from(x_88).abs() < 0.02
        && f64::from(z_96).abs() < 0.02
}

/// `sub_4311F0`: the periodic cleanup gate `(dword_853B5C & 7) != 0`.
pub fn sub_4311f0_periodic(tick: u32) -> bool {
    (tick & 7) != 0
}

// ---------------------------------------------------------------------------
// 0x004043A0 -- wrapped node offset and follow band
// ---------------------------------------------------------------------------

/// `sub_4043A0`: `base + sign * 4 * index` wrapped once into `[0, wrap)`.
pub fn sub_4043a0_wrap_offset(base: i32, index: i32, reverse: bool, wrap: i32) -> i32 {
    let sign = if reverse { -1 } else { 1 };
    let raw = base + 4 * index * sign;
    if raw < 0 {
        raw + wrap
    } else if raw >= wrap {
        raw - wrap
    } else {
        raw
    }
}

/// `sub_4043A0`: final `|d| in (175,270)` gate and node window.
pub fn sub_4043a0_band(abs_value: i32, position: i32, low: i32, high: i32) -> bool {
    abs_value > 175 && abs_value < 270 && 7 - low <= position && high + 6 >= position
}

// ---------------------------------------------------------------------------
// 0x00411470 -- velocity approach / gap weight
// ---------------------------------------------------------------------------

/// `sub_411470`: class radius mapping (0->32, 1->24, 2->20, 3..5->12).
pub fn sub_411470_class_radius(class: i32) -> f32 {
    match class {
        0 => 32.0,
        1 => 24.0,
        2 => 20.0,
        3..=5 => 12.0,
        _ => 20.0,
    }
}

/// `sub_411470`: outer target gate (valid pointer, bit 5 clear, no self/locked
/// alias, identical sign of offset 2080).
pub fn sub_411470_early_gate(
    valid_target: bool,
    target_flag_504: u8,
    a1_1680: u32,
    a1_1456: u32,
    self_2080_negative: bool,
    target_2080_negative: bool,
) -> bool {
    valid_target
        && (target_flag_504 & 0x20) == 0
        && (a1_1680 == 0 || a1_1456 == 0 || a1_1456 != 0)
        && self_2080_negative == target_2080_negative
}

/// `sub_411470`: `max(1, (int)((speed_a + speed_b) * 0.21666666666666667))`.
pub fn sub_411470_distance_frame(speed_a: f32, speed_b: f32) -> i32 {
    let v2 = (f64::from(speed_a) + f64::from(speed_b)) * 0.21666666666666667;
    let t = v2 as i32;
    if t <= 1 {
        1
    } else {
        t
    }
}

/// `sub_411470`: approach weight, or `None` when the whole gap is consumed.
pub fn sub_411470_weight(gap: f32, margin_frames: i32, kind: u8) -> Option<f32> {
    let v11 = f64::from(margin_frames) * 6.0;
    let v13 = f64::from(gap) + 20.0;
    if v11 <= v13 {
        let mut v16 = 1.0 - v11 / v13;
        if kind == 1 {
            v16 *= 0.75;
        }
        if kind == 0 {
            v16 *= 8.00000187754631;
        }
        Some(v16 as f32)
    } else {
        None
    }
}

/// `sub_411470`: own speed approaches zero symmetrically around zero.
pub fn sub_411470_apply(current: f32, gap: f32, weight: f32) -> f32 {
    let delta = f64::from(gap) * f64::from(weight);
    if f64::from(current) > 0.0 {
        (f64::from(current) - delta) as f32
    } else {
        (f64::from(current) + delta) as f32
    }
}

// ---------------------------------------------------------------------------
// 0x004266B0 -- engine sound trigger groups
// ---------------------------------------------------------------------------

pub fn sub_4266b0_local_cue(t: i32, laps: i32, word_320: u16) -> bool {
    (t == 25 || t == 26) && (1..=3).contains(&laps) && word_320 != 0
}

pub fn sub_4266b0_band(t: i32) -> bool {
    (120..=145).contains(&t)
        || (455..=500).contains(&t)
        || (570..=615).contains(&t)
        || (670..=705).contains(&t)
        || (810..=920).contains(&t)
}

pub fn sub_4266b0_should_emit(roll: u32, blocker: u32) -> bool {
    blocker == 0 && roll % 0x1F40 > 0x1F22
}

pub fn sub_4266b0_duration(roll: u32) -> u32 {
    roll % 0x46 + 28
}

pub fn sub_4266b0_flush_value(mode_one: bool, a3: bool, roll: u32) -> u32 {
    if mode_one {
        if a3 {
            49152
        } else {
            0x3FFF
        }
    } else {
        roll % 0xFFFF
    }
}

// ---------------------------------------------------------------------------
// 0x00423830 -- engine sound trigger groups
// ---------------------------------------------------------------------------

pub fn sub_423830_one_off(t: i32, jump: i32, word_320: u16) -> bool {
    (t == 166 || t == 167) && jump == 10 && word_320 != 0
}

pub fn sub_423830_short_symbol(t: i32, roll: u32) -> Option<u8> {
    if (1033..=1100).contains(&t) && roll % 0xFA0 > 0xF96 {
        Some(((roll & 0x1F) + 64) as u8)
    } else {
        None
    }
}

pub fn sub_423830_mid(t: i32, roll: u32) -> bool {
    t > 200 && t < 315 && roll % 0x1388 > 0x1356
}

pub fn sub_423830_outer(t: i32, roll: u32) -> bool {
    (t > 360 && t < 445 || t > 853 && t < 950) && roll % 0x1388 > 0x137E
}

pub fn sub_423830_low_symbol(t: i32, laps: i32, roll: u32) -> Option<u8> {
    if (t == 11 || t == 12) && laps <= 4 && roll % 0x1388 > 0x1324 {
        Some((roll % 0x50) as u8)
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// 0x0040EBA0 -- vehicle phase clamp and turn sine
// ---------------------------------------------------------------------------

#[allow(clippy::approx_constant)]
pub const SUB_40EBA0_TURN: f64 = 6.2831853;

/// `sub_40EBA0`: clamp into the symmetric `[-limit, limit]` double interval.
pub fn sub_40eba0_clamp(value: f64, limit: f64) -> f32 {
    let l = limit.abs();
    value.clamp(-l, l) as f32
}

/// `sub_40EBA0`: x87 sine selection: negative/zero phase uses sin(p*turn),
/// positive phase uses `-sin((p+1)*turn)`.
pub fn sub_40eba0_phase_sine(phase: f32) -> f64 {
    let p = f64::from(phase);
    if p > 0.0 {
        -((p + 1.0) * SUB_40EBA0_TURN).sin()
    } else {
        (p * SUB_40EBA0_TURN).sin()
    }
}

/// `sub_40EBA0`: f32 clamp against an absolute f32 limit.
pub fn sub_40eba0_clamp_abs(value: f32, limit: f32) -> f32 {
    if f64::from(value).abs() > f64::from(limit) {
        if value < 0.0 {
            -limit
        } else {
            limit
        }
    } else {
        value
    }
}

// ---------------------------------------------------------------------------
// 0x00425B60 -- engine sound trigger groups
// ---------------------------------------------------------------------------

pub fn sub_425b60_range_a(t: i32) -> bool {
    (510..=560).contains(&t)
}

pub fn sub_425b60_range_b(t: i32) -> bool {
    t <= 0xFA || (300..=500).contains(&t)
}

pub fn sub_425b60_narrow_low(t: i32, laps: i32, roll: u32) -> bool {
    (682..=700).contains(&t) && laps <= 5 && roll % 0x7D0 > 0x7C6
}

pub fn sub_425b60_narrow_high(t: i32, laps: i32, roll: u32) -> bool {
    (643..=649).contains(&t) && laps >= 8 && roll % 0x7D0 > 0x7C6
}

pub fn sub_425b60_duration(roll: u32) -> u32 {
    roll % 0x3C + 28
}

pub fn sub_425b60_symbol(roll: u32) -> u8 {
    (roll & 0x7F) as u8
}

// ---------------------------------------------------------------------------
// 0x00426960 -- engine sound trigger groups
// ---------------------------------------------------------------------------

pub fn sub_426960_first_threshold(t: i32) -> Option<u32> {
    if (811..=831).contains(&t) || (0..16).contains(&t) {
        Some(0x1EAA)
    } else if (280..=296).contains(&t) || (477..=488).contains(&t) {
        Some(0x1EC3)
    } else {
        None
    }
}

pub fn sub_426960_roll_passes(roll: u32, threshold: u32) -> bool {
    roll % 0x1F40 > threshold
}

pub fn sub_426960_extra_emit(roll: u32, blocker: u32) -> bool {
    blocker == 0 && roll % 0x1F40 > 0x1F0E
}

pub fn sub_426960_duration(roll: u32) -> u32 {
    roll % 0x64 + 28
}

// ---------------------------------------------------------------------------
// 0x00424750 -- engine sound slots
// ---------------------------------------------------------------------------

pub fn sub_424750_range(t: i32) -> bool {
    (752..=990).contains(&t)
}

pub fn sub_424750_ambient_range(t: i32, blocker: u32) -> bool {
    blocker == 0 && ((t > 223 && t < 317) || (t > 355 && t < 420) || (t > 785 && t < 850))
}

pub fn sub_424750_new_count(roll_3: u32, roll_5: u32) -> i32 {
    if roll_3 % 3 == 2 {
        1
    } else {
        (roll_5 % 5) as i32 + 3
    }
}

pub fn sub_424750_symbol_from_kind(roll_3: u32) -> u8 {
    (roll_3 % 3) as u8 + 17
}

pub fn sub_424750_reload(roll: u32) -> u16 {
    (roll & 0xF) as u16 + 16
}

pub fn sub_424750_volume(roll: u32) -> u8 {
    (roll & 0x3F) as u8 + 64
}

pub fn sub_424750_bank(mode_one: bool, a3: bool, reverse_7c4cf4: bool, roll: u32) -> u32 {
    if mode_one {
        if a3 {
            49152
        } else {
            0x3FFF
        }
    } else if reverse_7c4cf4 {
        (roll & 0x3FFF) + 49152
    } else {
        (roll & 0x3FFF) + 0x2000
    }
}

pub fn sub_424750_ambient_emit(roll: u32) -> bool {
    roll % 0xC8 > 0xBE
}

pub fn sub_424750_ambient_symbol(roll: u32) -> u8 {
    (roll & 0x7F) as u8
}

/// `sub_424750`: decrement timer, report expiry, reload it and decrement the
/// active repeat count.
pub fn sub_424750_tick(active: &mut i32, timer: &mut u16, reload: u16) -> bool {
    if *active == 0 {
        return false;
    }
    *timer = timer.wrapping_sub(1);
    if *timer != 0 {
        return false;
    }
    *timer = reload;
    *active -= 1;
    true
}

// ---------------------------------------------------------------------------
// 0x00426390 -- engine sound trigger groups
// ---------------------------------------------------------------------------

pub fn sub_426390_range1(t: i32) -> bool {
    (90..=150).contains(&t) || (190..=220).contains(&t) || (260..=290).contains(&t)
}

pub fn sub_426390_range2(t: i32) -> bool {
    (90..=290).contains(&t)
}

pub fn sub_426390_range3(t: i32) -> bool {
    t <= 0x5A || (350..=425).contains(&t) || (600..=850).contains(&t)
}

pub fn sub_426390_range4(t: i32) -> bool {
    (475..=555).contains(&t)
}

pub fn sub_426390_symbol(roll: u32) -> u8 {
    (roll & 0x7F) as u8
}

pub fn sub_426390_duration(roll: u32, modulus: u32) -> u32 {
    roll % modulus + 28
}

pub fn sub_426390_passes(roll: u32, threshold: u32) -> bool {
    roll % 0x1F40 > threshold
}

// ---------------------------------------------------------------------------
// 0x00426FE0 -- engine sound trigger groups
// ---------------------------------------------------------------------------

pub fn sub_426fe0_threshold(t: i32) -> Option<u32> {
    if (930..=951).contains(&t) || t < 0x24 || (371..=381).contains(&t) {
        Some(0x1EAA)
    } else if (601..=605).contains(&t) || (882..=893).contains(&t) || (745..=757).contains(&t) {
        Some(0x1EC3)
    } else {
        None
    }
}

pub fn sub_426fe0_extra_emit(roll: u32, blocker: u32) -> bool {
    blocker == 0 && roll % 0x1F40 > 0x1F0E
}

pub fn sub_426fe0_duration(roll: u32) -> u32 {
    roll % 0x64 + 28
}

// ---------------------------------------------------------------------------
// 0x0040AE70 -- camera target scoring
// ---------------------------------------------------------------------------

pub fn sub_40ae70_force_mode(byte_504: u8, f2352: u32, f2356: u32) -> bool {
    (byte_504 & 1) != 0 && f2352 != 0 && f2356 != 0
}

pub fn sub_40ae70_vertical_delta(world_853b5c: u32, odd: bool, f2360: u32) -> f64 {
    if odd {
        if (world_853b5c & 0x20) != 0 {
            -2.0
        } else {
            2.0
        }
    } else if f2360 != 0 {
        2.0
    } else {
        -2.0
    }
}

pub fn sub_40ae70_base_score(distance: f32) -> i32 {
    (100.0 - f64::from(distance)) as i32
}

pub fn sub_40ae70_target_ok(is_self: bool, alive: u8) -> bool {
    !is_self && alive != 0
}

// ---------------------------------------------------------------------------
// 0x00426C70 -- engine sound trigger groups
// ---------------------------------------------------------------------------

pub fn sub_426c70_threshold(t: i32) -> Option<u32> {
    if (49..=63).contains(&t) || (578..=598).contains(&t) {
        Some(0x1EC3)
    } else if (864..=879).contains(&t)
        || t <= 14
        || (387..=406).contains(&t)
        || (763..=766).contains(&t)
        || (778..=782).contains(&t)
    {
        Some(0x1EAA)
    } else {
        None
    }
}

pub fn sub_426c70_second_emit(roll: u32, blocker: u32) -> bool {
    blocker == 0 && roll % 0x1F40 > 0x1F0E
}

pub fn sub_426c70_duration(roll: u32) -> u32 {
    roll % 0x64 + 28
}

// ---------------------------------------------------------------------------
// 0x0045AE10 -- velocity reflection damping
// ---------------------------------------------------------------------------

/// `sub_45AE10`: row vector times the transposed basis laid out as `t[r][c]`.
pub fn sub_45ae10_row_apply(row: [f32; 3], t: [[f32; 3]; 3]) -> [f32; 3] {
    let mut out = [0.0f32; 3];
    for (j, slot) in out.iter_mut().enumerate() {
        *slot = (f64::from(row[0]) * f64::from(t[0][j])
            + f64::from(row[1]) * f64::from(t[1][j])
            + f64::from(row[2]) * f64::from(t[2][j])) as f32;
    }
    out
}

fn sub_45ae10_scale_one(value: f32, limit: f32, scale: f32) -> f32 {
    if f64::from(value).abs() > f64::from(limit) {
        (f64::from(value) * f64::from(scale)) as f32
    } else {
        value
    }
}

/// `sub_45AE10`: clamp each component above 22.0 to `value * 0.958`, with
/// 0.975 used for the third component in the second branch.
pub fn sub_45ae10_damp(v: [f32; 3], limit: f32, scale: f32, last_scale: f32) -> [f32; 3] {
    [
        sub_45ae10_scale_one(v[0], limit, scale),
        sub_45ae10_scale_one(v[1], limit, scale),
        sub_45ae10_scale_one(v[2], limit, last_scale),
    ]
}

pub fn sub_45ae10_reflect_add(v: [f32; 3], normal_scaled: [f32; 3]) -> [f32; 3] {
    [
        (f64::from(v[0]) + f64::from(normal_scaled[0])) as f32,
        (f64::from(v[1]) + f64::from(normal_scaled[1])) as f32,
        (f64::from(v[2]) + f64::from(normal_scaled[2])) as f32,
    ]
}

// ---------------------------------------------------------------------------
// 0x0042C6F0 -- voice id selection and anti-repeat
// ---------------------------------------------------------------------------

fn sub_42c6f0_branch_score(a1: i32) -> u32 {
    if a1 <= 80 {
        if a1 <= 22 {
            if a1 <= 16 {
                29
            } else {
                32
            }
        } else {
            34
        }
    } else {
        33
    }
}

fn sub_42c6f0_default_score(a1: i32) -> u32 {
    if a1 <= 65 {
        if a1 <= 45 {
            if a1 <= 30 {
                if a1 <= 15 {
                    30
                } else {
                    34
                }
            } else {
                37
            }
        } else {
            32
        }
    } else {
        33
    }
}

/// `sub_42C6F0`: initial choice before the anti-repeat pass.
pub fn sub_42c6f0_base_choice(a2: i32, a4: i32, a1: i32, roll: u32) -> u32 {
    if a2 == 5 {
        match a4 {
            12 => roll % 3 + 49,
            13 => 48,
            18 => 30,
            19 => 29,
            8 => {
                if a1 <= 85 {
                    if (roll & 1) != 0 {
                        30
                    } else {
                        32
                    }
                } else {
                    33
                }
            }
            20 => match roll & 3 {
                1 => 34,
                2 => 32,
                3 => 37,
                _ => 36,
            },
            21 => match roll & 3 {
                1 => 29,
                3 => 30,
                _ => 54,
            },
            9 => (roll & 1) + 24,
            10 => 29,
            11 => 99,
            1 | 7 => sub_42c6f0_branch_score(a1),
            _ => sub_42c6f0_default_score(a1),
        }
    } else if a2 == 15 {
        2
    } else if a2 == 6 && a4 == 22 {
        18
    } else if a2 == 6 && a4 == 1 {
        31
    } else {
        sub_42c6f0_default_score(a1)
    }
}

/// `sub_42C6F0`: anti-repeat for the `(5,1|7)` score branch.
pub fn sub_42c6f0_branch_repeat(chosen: u32, last: u32, roll: u32) -> u32 {
    if chosen != last || chosen == 33 {
        return chosen;
    }
    let odd = (roll & 1) != 0;
    if chosen < 32 {
        if odd {
            34
        } else {
            32
        }
    } else if chosen <= 32 {
        if odd {
            29
        } else {
            34
        }
    } else if odd {
        29
    } else {
        32
    }
}

/// `sub_42C6F0`: anti-repeat switch for the default score branch.
pub fn sub_42c6f0_default_repeat(chosen: u32, last: u32, roll: u32) -> u32 {
    if chosen != last || chosen == 33 {
        return chosen;
    }
    let odd = (roll & 1) != 0;
    match chosen {
        30 => 34,
        32 => {
            if odd {
                37
            } else {
                34
            }
        }
        34 => {
            if odd {
                30
            } else {
                37
            }
        }
        37 => {
            if odd {
                30
            } else {
                34
            }
        }
        _ => chosen,
    }
}

/// `sub_42C6F0`: writes `dword_5AE970` unless the choice is 2 (engine off).
pub fn sub_42c6f0_commit(last: &mut u32, chosen: u32) -> u32 {
    if chosen != 2 {
        *last = chosen;
    }
    chosen
}

// ---------------------------------------------------------------------------
// 0x00448870 -- node proximity contact rejection
// ---------------------------------------------------------------------------

pub fn sub_448870_lap_adjacent(a: i32, b: i32) -> bool {
    b == a || b - 1 == a || b + 1 == a
}

pub fn sub_448870_node_conflict(node: i32, other: i32, wrap: i32) -> bool {
    if node == other {
        return true;
    }
    let prev = if other - 1 < 0 {
        other - 1 + wrap
    } else {
        other - 1
    };
    let next = if other + 1 >= wrap {
        other + 1 - wrap
    } else {
        other + 1
    };
    node == prev || node == next
}

pub fn sub_448870_final_accept(attr: u8, distance: f64, threshold: f64) -> bool {
    (attr & 0xC0) == 0 && (attr & 0x1F) != 0 && (attr & 0x1F) != 0xE && distance >= threshold
}

pub fn sub_448870_point(
    center: [f32; 3],
    axis_a: [f32; 3],
    axis_b: [f32; 3],
    a3: f32,
    a5: f32,
) -> [f32; 3] {
    let mut out = [0.0f32; 3];
    for i in 0..3 {
        out[i] = (f64::from(center[i])
            + f64::from(axis_a[i]) * f64::from(a3)
            + f64::from(axis_b[i]) * f64::from(a5)) as f32;
    }
    out
}

// ---------------------------------------------------------------------------
// 0x00425770 -- engine sound trigger groups
// ---------------------------------------------------------------------------

pub fn sub_425770_band_125(t: i32) -> bool {
    (125..=135).contains(&t)
}

pub fn sub_425770_band_157(t: i32) -> bool {
    (157..=165).contains(&t)
}

pub fn sub_425770_band_500(t: i32) -> bool {
    (500..=510).contains(&t)
}

pub fn sub_425770_band_broad(t: i32) -> bool {
    t < 0x24 || (205..=972).contains(&t)
}

pub fn sub_425770_band_laps(t: i32) -> bool {
    (73..=75).contains(&t) || (121..=124).contains(&t) || (146..=148).contains(&t)
}

pub fn sub_425770_second_emit(roll: u32) -> bool {
    roll % 0x64 > 0x32
}

pub fn sub_425770_bank(mode_one: bool, a3: bool, roll: u32) -> u32 {
    if mode_one {
        if a3 {
            49152
        } else {
            0x3FFF
        }
    } else {
        roll % 0xFFFF
    }
}

pub fn sub_425770_duration(roll: u32, modulus: u32) -> u32 {
    roll % modulus + 28
}

// ---------------------------------------------------------------------------
// 0x0043E7D0 -- particle/velocity integration
// ---------------------------------------------------------------------------

pub fn sub_43e7d0_speed_gate(bits: u32) -> bool {
    bits < 1_060_437_492
}

/// `sub_43E7D0`: state 0 -> 3 and records whether racer word 642 is positive;
/// otherwise decrements the state and keeps the stored value.
pub fn sub_43e7d0_state_step(state: i32, stored: i32, racer_642: i32) -> (i32, i32) {
    if state == 0 {
        (3, i32::from(racer_642 > 0))
    } else {
        (state - 1, stored)
    }
}

/// `sub_43E7D0`: the per-mode main velocity transform (case 1 negates z,
/// case 2 zeroes z, case 3 moves z into x and zeroes z).
pub fn sub_43e7d0_mode_position(mode: u32, v: [f32; 3]) -> [f32; 3] {
    match mode {
        1 => [v[0], v[1], -v[2]],
        2 => [v[0], v[1], 0.0],
        3 => [v[2], v[1], 0.0],
        _ => v,
    }
}

/// `sub_43E7D0`: `var_30 += max(9.0, racer_278) + racer_94 * 0.5`.
pub fn sub_43e7d0_vertical_step(base: f32, limit: f32, accel: f32) -> f32 {
    let lift = f64::from(limit).max(9.0);
    (f64::from(base) + lift + 0.5 * f64::from(accel)) as f32
}

/// `sub_43E7D0`: `var_2C -= racer_98 * 0.5`.
pub fn sub_43e7d0_horizontal_step(base: f32, side: f32) -> f32 {
    (f64::from(base) - 0.5 * f64::from(side)) as f32
}

// ---------------------------------------------------------------------------
// 0x00423D30 -- road-event sound slots
// ---------------------------------------------------------------------------

pub fn sub_423d30_range(t: i32) -> bool {
    (652..=945).contains(&t)
}

pub fn sub_423d30_zone(t: i32) -> bool {
    (20..=400).contains(&t) || (1400..=1480).contains(&t)
}

pub fn sub_423d30_voice_range(t: i32) -> bool {
    (857..=904).contains(&t)
}

pub fn sub_423d30_special_range(t: i32) -> bool {
    (1320..=1372).contains(&t)
}

pub fn sub_423d30_loss_pre_emit(roll: u32) -> bool {
    roll % 0xFA0 > 0xF96
}

pub fn sub_423d30_loss_symbol(roll: u32) -> u8 {
    (roll & 0x3F) as u8 + 64
}

pub fn sub_423d30_new_count(roll: u32) -> i32 {
    (roll % 3) as i32 + 3
}

pub fn sub_423d30_new_timer(roll: u32) -> u16 {
    (roll & 0xF) as u16 + 16
}

pub fn sub_423d30_advance_bank(bank: u32, mode_one: bool, override_value: u32) -> u32 {
    if mode_one {
        override_value
    } else {
        bank.wrapping_add(4000) & 0xFFFF
    }
}

pub fn sub_423d30_loss_duration(roll: u32) -> u32 {
    roll % 0x2D + 80
}

pub fn sub_423d30_zone_emit(roll: u32) -> bool {
    roll % 0x1388 > 0x136F
}

pub fn sub_423d30_voice_emit(roll: u32) -> bool {
    roll % 0x1388 > 0x1356
}

// ---------------------------------------------------------------------------
// 0x0043EE70 -- vehicle velocity drag and damping
// ---------------------------------------------------------------------------

pub fn sub_43ee70_override_velocity(v: [f32; 3], heavy: bool) -> [f32; 3] {
    if heavy {
        [0.0, 1.0, -3.25]
    } else {
        v
    }
}

pub fn sub_43ee70_speed_gate(bits: u32) -> bool {
    bits < 1_060_437_492
}

pub fn sub_43ee70_drag_radius(dx: f32, dy: f32) -> f32 {
    let x = f64::from(dx);
    let y = f64::from(dy);
    ((x * x + y * y).sqrt() * 0.05000000074505806) as f32
}

pub fn sub_43ee70_vertical_step(base: f32, accel: f32) -> f32 {
    (f64::from(base) + 0.5 * f64::from(accel)) as f32
}

pub fn sub_43ee70_horizontal_step(base: f32, side: f32) -> f32 {
    (f64::from(base) - 0.5 * f64::from(side)) as f32
}

pub fn sub_43ee70_clamp_vertical(v: f32) -> f32 {
    if f64::from(v) > 1_086_324_736.0 {
        6.0
    } else {
        v
    }
}

// ---------------------------------------------------------------------------
// 0x0045C320 -- normal axis selection
// ---------------------------------------------------------------------------

pub fn sub_45c320_adjust(v: f32, bias: f32) -> f32 {
    let x = f64::from(v);
    let b = f64::from(bias);
    (if b >= 0.0 { x - b } else { x + b }) as f32
}

pub fn sub_45c320_nearest_axis(adjusted: [f32; 3]) -> usize {
    let a = f64::from(adjusted[0]);
    let b = f64::from(adjusted[1]);
    let c = f64::from(adjusted[2]);
    if a >= b || a >= c {
        0
    } else if b >= c {
        1
    } else {
        2
    }
}

pub fn sub_45c320_negate_for_direction(v: [f32; 3], bias: f32, forward: bool) -> [f32; 3] {
    let cond = if forward { bias > 0.0 } else { bias < 0.0 };
    if cond {
        [-v[0], -v[1], -v[2]]
    } else {
        v
    }
}

pub fn sub_45c320_use_direct(dx: f32, dy: f32, dz: f32) -> bool {
    let m = f64::from(dx)
        .abs()
        .max(f64::from(dy).abs().max(f64::from(dz).abs()));
    m <= 15.0
}

// ---------------------------------------------------------------------------
// 0x00408730 -- three lane probe positions
// ---------------------------------------------------------------------------

pub fn sub_408730_lane_index(base: i32, forward: bool, i: i32, wrap: i32) -> i32 {
    let sign = if forward { 1 } else { -1 };
    let raw = base + sign * (2 * i + 3);
    if raw < 0 {
        raw + wrap
    } else if raw < wrap {
        raw
    } else {
        raw - wrap
    }
}

pub fn sub_408730_weight(i: i32) -> f32 {
    (f64::from(i) * 0.8 * 0.5 + 0.1) as f32
}

pub fn sub_408730_lane_point(
    center: [f32; 3],
    axis: [f32; 3],
    count: i32,
    scalar: f32,
    weight: f32,
) -> [f32; 3] {
    let scale = f64::from(count) * f64::from(scalar) * f64::from(weight);
    let mut out = [0.0f32; 3];
    for i in 0..3 {
        out[i] = (f64::from(center[i]) + f64::from(axis[i]) * scale) as f32;
    }
    out
}

// ---------------------------------------------------------------------------
// 0x004252B0 -- engine sound trigger groups
// ---------------------------------------------------------------------------

pub fn sub_4252b0_range_550(t: i32) -> bool {
    (550..=575).contains(&t)
}

pub fn sub_4252b0_range_30(t: i32) -> bool {
    (30..=50).contains(&t)
}

pub fn sub_4252b0_range_3(t: i32, laps: i32) -> bool {
    (3..=10).contains(&t) && laps <= 5
}

pub fn sub_4252b0_range_890(t: i32) -> bool {
    (890..=893).contains(&t)
}

pub fn sub_4252b0_range_broad(t: i32) -> bool {
    (60..=150).contains(&t)
        || (350..=535).contains(&t)
        || (580..=670).contains(&t)
        || (760..=870).contains(&t)
        || (915..=1070).contains(&t)
}

pub fn sub_4252b0_roll_passes(roll: u32, threshold: u32) -> bool {
    roll % 0x1F40 > threshold
}

pub fn sub_4252b0_duration(roll: u32, modulus: u32, base: u32) -> u32 {
    roll % modulus + base
}

// ---------------------------------------------------------------------------
// 0x00425E60 -- engine sound trigger groups
// ---------------------------------------------------------------------------

pub fn sub_425e60_range_near(t: i32) -> bool {
    (t > 840 && t < 1020) || (t > 60 && t < 232) || (t >= 260 && t < 320)
}

pub fn sub_425e60_range_wide(t: i32) -> bool {
    (1040..=1074).contains(&t) || t <= 0x15
}

pub fn sub_425e60_range_mid(t: i32) -> bool {
    (630..=805).contains(&t) || (335..=570).contains(&t)
}

pub fn sub_425e60_duration_base(t: i32) -> u32 {
    if (t <= 145 || t >= 156) && (t <= 168 || t >= 194) {
        40
    } else {
        16
    }
}

pub fn sub_425e60_near_emit(roll: u32) -> bool {
    roll % 0xC8 > 0xC3
}

pub fn sub_425e60_special_emit(roll: u32) -> bool {
    roll % 0xC8 > 0xBE
}

pub fn sub_425e60_short_emit(roll: u32) -> bool {
    roll % 0x7D0 > 0x7CB
}

// ---------------------------------------------------------------------------
// 0x00457EF0 -- polygon near-plane clip helper
// ---------------------------------------------------------------------------

/// `sub_457EF0`: clip one edge at screen depth `z` (pairfinal `680F8C` = 1.0).
pub fn sub_457ef0_interpolate(near: [f32; 3], far: [f32; 3], z: f32) -> [f32; 3] {
    let n2 = f64::from(near[2]);
    let f2 = f64::from(far[2]);
    let inv = 1.0 / (n2 - f2);
    let t = (n2 - f64::from(z)) * inv;
    [
        (f64::from(near[0]) - (f64::from(near[0]) - f64::from(far[0])) * t) as f32,
        (f64::from(near[1]) - (f64::from(near[1]) - f64::from(far[1])) * t) as f32,
        z,
    ]
}

/// `sub_457EF0`: screen bounds from pairfinal (`0..3840`, `120..2040`).
pub fn sub_457ef0_clip_flags(x: f32, y: f32) -> u8 {
    let mut flags = 0u8;
    if x >= 0.0 {
        if x > 3840.0 {
            flags |= 2;
        }
    } else {
        flags |= 1;
    }
    if y >= 120.0 {
        if y > 2040.0 {
            flags |= 4;
        }
    } else {
        flags |= 8;
    }
    flags
}

pub fn sub_457ef0_enough_vertices(count: i32) -> bool {
    count >= 3
}

// ---------------------------------------------------------------------------
// 0x00435080 -- body roll/pitch probe
// ---------------------------------------------------------------------------

pub fn sub_435080_needs_fix(count: u32) -> bool {
    count <= 1
}

pub fn sub_435080_entry_index(racer: u32) -> usize {
    378 * racer as usize + 45
}

// ---------------------------------------------------------------------------
// 0x004408D0 -- AI follow-up state
// ---------------------------------------------------------------------------

pub fn sub_4408d0_should_update(ai_enabled: bool, own_flag: bool, other_flag: bool) -> bool {
    ai_enabled && (own_flag || other_flag)
}

pub fn sub_4408d0_field81(laps: i32) -> i32 {
    i32::from(laps >= 7)
}

pub fn sub_4408d0_vector_changed(prev: [f32; 3], next: [f32; 3]) -> bool {
    prev[0] != next[0] || prev[1] != next[1] || prev[2] != next[2]
}

// ---------------------------------------------------------------------------
// 0x004438E0 -- engine tuning table validation
// ---------------------------------------------------------------------------

pub const SUB_4438E0_PARAM_NAMES: [&str; 7] = [
    "ce_enginetune_2",
    "ce_brakebal_2",
    "ce_steeringspd_2",
    "ce_bgrrats_2",
    "ce_suspension_2",
    "ce_aerodyn_2",
    "ce_tires_2",
];

/// `sub_4438E0`: counts failed table lookups (each one resets through
/// `sub_4BC840`); the function always returns zero.
pub fn sub_4438e0_failed_lookups(results: [u32; 7]) -> usize {
    results.iter().filter(|&&value| value != 0).count()
}

pub fn sub_4438e0_result() -> i32 {
    0
}

// ---------------------------------------------------------------------------
// 0x00452170 -- record submit handshake
// ---------------------------------------------------------------------------

/// `sub_452170`: post-increment the source counter, returning its old value.
pub fn sub_452170_id_step(counter: &mut u32) -> u32 {
    let old = *counter;
    *counter = counter.wrapping_add(1);
    old
}

/// `sub_452170`: ordering of the written record after a successful submit:
/// `[source, sequence, tag]`.
pub fn sub_452170_record(source: u32, counter: &mut u32, tag: i32) -> [u32; 3] {
    let seq = sub_452170_id_step(counter);
    [source, seq, tag as u32]
}

pub fn sub_452170_success(stage_one: bool, stage_two: bool, submit: bool) -> bool {
    stage_one && stage_two && submit
}

// ---------------------------------------------------------------------------
// 0x00453988 -- unhandled exception log tail
// ---------------------------------------------------------------------------

pub const SUB_453988_MESSAGE: &str = "Exception caught!\n%s";
pub const SUB_453988_FILE_MODE: &str = "wt";

/// `sub_453988`: file creation mode, message format and the cleared global.
pub fn sub_453988_clear_flag(flag: &mut u32) -> u32 {
    *flag = 0;
    *flag
}

pub fn sub_453988_return_word(word: u32) -> u32 {
    word
}

// ---------------------------------------------------------------------------
// 0x00424DA0 -- engine sound trigger groups
// ---------------------------------------------------------------------------

pub fn sub_424da0_high_range(t: i32, laps: i32) -> bool {
    (328..=335).contains(&t) && laps >= 8
}

pub fn sub_424da0_rare_track(t: i32, laps: i32) -> bool {
    (t == 2 || t == 10 || (1082..=1084).contains(&t)) && laps <= 3
}

pub fn sub_424da0_wide(t: i32) -> bool {
    (20..=220).contains(&t) || (410..=630).contains(&t)
}

pub fn sub_424da0_mid(t: i32) -> bool {
    (240..=300).contains(&t)
}

pub fn sub_424da0_low(t: i32) -> bool {
    (110..=130).contains(&t)
}

pub fn sub_424da0_roll_passes(roll: u32, threshold: u32) -> bool {
    roll % 0x1F40 > threshold
}

pub fn sub_424da0_symbol(roll: u32) -> u8 {
    (roll & 0x7F) as u8
}

pub fn sub_424da0_duration(roll: u32, modulus: u32, base: u32) -> u32 {
    roll % modulus + base
}

// ---------------------------------------------------------------------------
// 0x00407180 -- AI node path step
// ---------------------------------------------------------------------------

/// `sub_407180`: `sqrt(x^2 + y^2) * 0.01`, plus 3.0 when the flag is zero.
pub fn sub_407180_distance(x: f32, y: f32, add_three: bool) -> f32 {
    let x = f64::from(x);
    let y = f64::from(y);
    let mut v = (x * x + y * y).sqrt() * 0.01;
    if add_three {
        v += 3.0;
    }
    v as f32
}

/// `sub_407180`: `(int)(distance * 26.8218 * 0.16666666666666666)`.
pub fn sub_407180_span(distance: f32) -> i32 {
    (f64::from(distance) * 26.8218 * 0.16666666666666666) as i32
}

/// `sub_407180`: half-span signed offsets, then one node wrap.
pub fn sub_407180_node_offset(node: i32, span: i32, reverse: bool, wrap: i32) -> i32 {
    let half = span / 2;
    let shift = if reverse { half } else { -(span / 2) };
    let raw = node + shift;
    if raw < 0 {
        raw + wrap
    } else if raw >= wrap {
        raw - wrap
    } else {
        raw
    }
}

// ---------------------------------------------------------------------------
// 0x00434690 -- textured triangle batch build
// ---------------------------------------------------------------------------

pub fn sub_434690_vertex_offset(index: u16, base: i32) -> i32 {
    32 * i32::from(index) + base
}

pub fn sub_434690_uv_base(tex_field: u16) -> usize {
    ((tex_field & 0x1FC) as usize) * 2
}

pub fn sub_434690_tile_flags(tex_field: u16, marker: u8, extra: u16) -> u16 {
    let v23 = tex_field & 0x1FC;
    let mut flags = 4u16;
    if v23 >= 64 {
        flags |= 0x40;
    }
    if (marker & 0x40) != 0 {
        flags |= 8;
    }
    flags | extra
}

pub fn sub_434690_alpha_fade(sum_z: f32) -> bool {
    f64::from(sum_z) * 0.25 < 20.0
}

pub fn sub_434690_scroll_delta(tick: u32) -> f32 {
    ((f64::from(tick & 0x3FF)) * 0.0009765625 * 15.0) as f32
}

// ---------------------------------------------------------------------------
// 0x0040D910 -- traction/slip speed gate
// ---------------------------------------------------------------------------

/// `sub_40D910`: first clears byte 1105.
pub fn sub_40d910_clear_byte() -> u8 {
    0
}

/// `sub_40D910`: table factor `gear_ratio * 1.05` (`flt_591568`).
pub fn sub_40d910_gear_gain(gear_ratio: f32) -> f32 {
    (f64::from(gear_ratio) * 1.0499999523162842) as f32
}

/// `sub_40D910`: `1.0 - factor * 0.46000000834465027` engine-brake scale.
pub fn sub_40d910_brake_factor(factor: f32) -> f32 {
    (1.0 - f64::from(factor) * 0.46000000834465027) as f32
}

/// `sub_40D910`: `f824 >= var_2C` early return branch.
pub fn sub_40d910_grip_reached(f824: f32, limit: f32) -> bool {
    f64::from(f824) >= f64::from(limit)
}

/// `sub_40D910`: `var_2C * f81C < f824` wheel-speed return branch.
pub fn sub_40d910_wheel_below(slip: f32, ratio: f32, threshold: f32) -> bool {
    f64::from(slip) * f64::from(ratio) < f64::from(threshold)
}

// ---------------------------------------------------------------------------
// 0x00428640 -- engine gain ramps
// ---------------------------------------------------------------------------

/// `sub_428640`: `127 * level / (table + 2000)`.
pub fn sub_428640_gain(level: i32, table: i32) -> i32 {
    127 * level / (table + 2000)
}

/// `sub_428640`: first branch's post-sum current clamp (`sum < 1000 -> 0`,
/// otherwise `-100`).
pub fn sub_428640_first_current(sum: i32) -> i32 {
    if sum < 1000 {
        0
    } else {
        -100
    }
}

/// `sub_428640`: second branch's current adjustments.
pub fn sub_428640_second_current(current: i32, sum: i32, ceiling: i32) -> i32 {
    let mut c = current;
    if sum > ceiling && c > 0 {
        c = -100;
    }
    if sum < 1000 && c <= 0 {
        c = 0;
    }
    c
}

/// `sub_428640`: random floor refill `roll % 300 + 200`.
pub fn sub_428640_floor_refill(roll: u32) -> i32 {
    (roll % 300) as i32 + 200
}

/// `sub_428640`: random new ceiling `roll % 3000 + table - 2000`.
pub fn sub_428640_new_ceiling(roll: u32, table: i32) -> i32 {
    (roll % 0xBB8) as i32 + table - 2000
}

pub fn sub_428640_floor_clamp(floor: i32, ceiling: i32) -> i32 {
    if floor > ceiling {
        ceiling - 1000
    } else {
        floor
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sub_479030_slots_and_comparison_banks() {
        assert_eq!(sub_479030_slot(0), Some(0));
        assert_eq!(sub_479030_slot(1), Some(0));
        assert_eq!(sub_479030_slot(2), Some(1));
        assert_eq!(sub_479030_slot(3), Some(2));
        assert_eq!(sub_479030_slot(4), None);
        assert_eq!(sub_479030_slot(19), Some(0));
        assert_eq!(sub_479030_slot(20), Some(0));
        assert_eq!(sub_479030_slot(21), Some(1));
        assert_eq!(sub_479030_slot(22), Some(2));
        assert_eq!(sub_479030_slot(23), None);
        let low = [11, 12, 13];
        let high = [21, 22, 23];
        assert_eq!(sub_479030_check(0, 11, low, high), Some(true));
        assert_eq!(sub_479030_check(2, 11, low, high), Some(false));
        assert_eq!(sub_479030_check(22, 23, low, high), Some(true));
        assert_eq!(sub_479030_check(4, 11, low, high), None);
    }

    #[test]
    fn sub_429ff0_mode_branches() {
        assert_eq!(sub_429ff0_mode1(1, 9, 50), 33);
        assert_eq!(sub_429ff0_mode1(1, 9, 51), 32);
        assert_eq!(sub_429ff0_mode1(2, 2, 50), 34);
        assert_eq!(sub_429ff0_mode1(2, 2, 51), 41);
        assert_eq!(sub_429ff0_mode1(2, 3, 51), 34);
        assert_eq!(sub_429ff0_current_two(1), 18);
        assert_eq!(sub_429ff0_current_two(2), 28);
        assert_eq!(sub_429ff0_base(0, 0, 0), 19);
        assert_eq!(sub_429ff0_base(1, 0, 0), 16);
        assert_eq!(sub_429ff0_base(1, 2, 0), 18);
        assert_eq!(sub_429ff0_base(2, 0, 1), 20);
        assert_eq!(sub_429ff0_base(2, 0, 2), 19);
        assert_eq!(sub_429ff0_base(3, 0, 3), 22);
        assert_eq!(sub_429ff0_base(3, 0, 4), 21);
        assert_eq!(sub_429ff0_base(4, 0, 0), 23);
        assert_eq!(sub_429ff0_current_confirm(1, 51, 0), 28);
        assert_eq!(sub_429ff0_current_confirm(1, 50, 0), 20);
        assert_eq!(sub_429ff0_current_confirm(2, 50, 0), 19);
        assert_eq!(sub_429ff0_current_confirm(3, 50, 0), 21);
        assert_eq!(sub_429ff0_current_confirm(4, 50, 0), 23);
        assert_eq!(sub_429ff0_current_confirm(1, 51, 1), 20);
    }

    #[test]
    fn sub_43aee0_ellipsoid_math() {
        let extents = [4.0, 4.0, 4.0];
        assert!(sub_43aee0_inside([1.0, 2.0, 3.0], extents));
        assert!(!sub_43aee0_inside([6.0, 0.0, 0.0], extents));
        let solution = sub_43aee0_vertical_solution([1.0, 2.0, 3.0], extents).unwrap();
        let expected = (36.0f64 * (1.0 - (9.0 / 36.0 + 1.0 / 36.0))).sqrt();
        assert!((solution - expected).abs() < 1e-12);
        assert!(solution > 2.0);
        assert!(sub_43aee0_vertical_solution([0.0, 0.0, 6.0001], extents).is_none());
        assert_eq!(sub_43aee0_direction(0.0).to_bits(), (-1.0f64).to_bits());
        assert_eq!(sub_43aee0_direction(0.1).to_bits(), 1.0f64.to_bits());
    }

    #[test]
    fn sub_423630_thresholds_and_limits() {
        assert!(sub_423630_bank_a(235, 7801));
        assert!(!sub_423630_bank_a(235, 7800));
        assert!(!sub_423630_bank_a(486, 7900));
        assert!(sub_423630_bank_a(580, 7801));
        assert!(sub_423630_bank_b(66, 4991));
        assert!(!sub_423630_bank_b(66, 4990));
        assert!(!sub_423630_bank_b(65, 4999));
        assert!(!sub_423630_bank_b(85, 4999));
        assert!(sub_423630_bank_c(936, 4981, 11));
        assert!(!sub_423630_bank_c(936, 4980, 11));
        assert!(!sub_423630_bank_c(940, 4999, 11));
        assert!(!sub_423630_bank_c(936, 4999, 10));
        assert_eq!(sub_423630_symbol(0x1234), 0x34);
        assert_eq!(sub_423630_duration(0), 28);
        assert_eq!(sub_423630_duration(99), 127);
        assert_eq!(sub_423630_duration(100), 28);
    }

    #[test]
    fn sub_4118c0_gate_and_band() {
        assert_eq!(sub_4118c0_v4(6, 1), 6);
        assert_eq!(sub_4118c0_v4(10, 3), 8);
        assert!(sub_4118c0_gate_clear(1, true, 0, 0));
        assert!(!sub_4118c0_gate_clear(0, true, 0, 0));
        assert!(!sub_4118c0_gate_clear(1, false, 0, 0));
        assert!(!sub_4118c0_gate_clear(1, true, 2, 0));
        assert!(!sub_4118c0_gate_clear(1, true, 0, 1));
        assert!(sub_4118c0_should_mark(4.0, 5.0, 1));
        assert!(!sub_4118c0_should_mark(4.0, 5.0, 2));
        assert!(!sub_4118c0_should_mark(6.0, 5.0, 0));
        assert!(sub_4118c0_should_mark(6.0, 5.0, 1));
        assert!(sub_4118c0_should_mark(6.0, 5.0, 2));
    }

    #[test]
    fn sub_423af0_slot_timers_and_banks() {
        assert!(sub_423af0_range(920));
        assert!(sub_423af0_range(1066));
        assert!(!sub_423af0_range(919));
        assert!(!sub_423af0_range(1067));
        let mut count = 1;
        let mut timer = 1u16;
        assert!(sub_423af0_tick(&mut count, &mut timer, 9));
        assert_eq!(count, 0);
        assert_eq!(timer, 9);
        assert!(!sub_423af0_tick(&mut count, &mut timer, 9));
        let mut count2 = 2;
        let mut timer2 = 2u16;
        assert!(!sub_423af0_tick(&mut count2, &mut timer2, 7));
        assert_eq!(timer2, 1);
        assert_eq!(sub_423af0_new_count(0), 1);
        assert_eq!(sub_423af0_new_count(6), 7);
        assert_eq!(sub_423af0_new_count(7), 1);
        assert_eq!(sub_423af0_new_reload(0, 0), 8);
        assert_eq!(sub_423af0_new_reload(4, 15), 55);
        assert_eq!(sub_423af0_symbol(0), 64);
        assert_eq!(sub_423af0_symbol(63), 127);
        assert_eq!(sub_423af0_fallback_symbol(0), 58);
        assert_eq!(sub_423af0_bank(true, true, 0), 49152);
        assert_eq!(sub_423af0_bank(true, false, 0), 0x3FFF);
        assert_eq!(sub_423af0_bank(false, false, 0xFFFF), 0);
    }

    #[test]
    fn sub_40d6b0_matrix_and_damping() {
        let identity = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        assert_eq!(
            sub_40d6b0_row_matrix([1.0, 2.0, 3.0], identity),
            [1.0, 2.0, 3.0]
        );
        let swap = [[0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]];
        assert_eq!(
            sub_40d6b0_row_matrix([2.0, 3.0, 4.0], swap),
            [3.0, 2.0, 4.0]
        );
        let scaled = sub_40d6b0_clamp_scale(2.0, 1.0, 0.958);
        assert!((scaled - 1.916).abs() < 1e-6);
        assert_eq!(sub_40d6b0_clamp_scale(0.5, 1.0, 0.958), 0.5);
        assert!(sub_40d6b0_gate(0x410F0CB3));
        assert!(!sub_40d6b0_gate(0x410F0CB4));
    }

    #[test]
    fn sub_424b40_ranges_and_rolls() {
        assert!(sub_424b40_range_a(980));
        assert!(sub_424b40_range_a(1115));
        assert!(!sub_424b40_range_a(979));
        assert!(sub_424b40_range_b(72));
        assert!(sub_424b40_range_b(127));
        assert!(!sub_424b40_range_b(126));
        assert!(!sub_424b40_range_b(177));
        assert_eq!(sub_424b40_first_symbol(7976), Some((7976u32 & 0x7F) as u8));
        assert_eq!(sub_424b40_first_symbol(7975), None);
        assert_eq!(
            sub_424b40_second_symbol(8000 + 7901),
            Some(((8000 + 7901) & 0x1F) as u8 + 64)
        );
        assert_eq!(sub_424b40_second_symbol(7900), None);
        assert_eq!(
            sub_424b40_outer_symbol(7701),
            Some((7701 & 0x1F) as u8 + 64)
        );
        assert_eq!(sub_424b40_outer_symbol(7700), None);
        assert!(sub_424b40_outer_terminal(7981));
        assert!(!sub_424b40_outer_terminal(7980));
    }

    #[test]
    fn sub_429650_candidate_insertion() {
        assert!(sub_429650_eligible(0, false, false, 0, 1));
        assert!(!sub_429650_eligible(4, true, false, 0, 1));
        assert!(!sub_429650_eligible(4, true, true, 0, 1));
        assert!(sub_429650_eligible(4, false, true, 0, 1));
        assert!(!sub_429650_eligible(0, false, false, 1, 1));
        assert!(!sub_429650_eligible(0, false, false, 0, 0));
        let mut slots = [(0u32, SUB_429650_INITIAL_DISTANCE); 4];
        assert!(sub_429650_insert(&mut slots, 1, 20));
        assert!(sub_429650_insert(&mut slots, 2, 10));
        assert!(sub_429650_insert(&mut slots, 3, 5));
        assert!(sub_429650_insert(&mut slots, 4, 30));
        assert!(sub_429650_insert(&mut slots, 5, 7));
        assert!(sub_429650_insert(&mut slots, 6, 3));
        assert_eq!(slots, [(6, 3), (3, 5), (5, 7), (2, 10)]);
        assert!(!sub_429650_insert(&mut slots, 7, 74));
        assert!(!sub_429650_insert(&mut slots, 7, 75));
        assert_eq!(sub_429650_squared(74), 5476);
    }

    #[test]
    fn sub_4311f0_particle_gates() {
        assert!(sub_4311f0_activation_gate(9.0, 5.0, 5.0));
        assert!(!sub_4311f0_activation_gate(10.0, 5.0, 5.0));
        assert!(sub_4311f0_cleanup_candidate(
            true,
            0,
            0x3E19_9999,
            0.01,
            -0.02,
            0.019
        ));
        assert!(!sub_4311f0_cleanup_candidate(false, 0, 0, 0.0, 0.0, 0.0));
        assert!(!sub_4311f0_cleanup_candidate(true, 1, 0, 0.0, 0.0, 0.0));
        assert!(!sub_4311f0_cleanup_candidate(
            true,
            0,
            0x3E19_999A,
            0.0,
            0.0,
            0.0
        ));
        assert!(!sub_4311f0_cleanup_candidate(true, 0, 0, 0.0, 0.05, 0.0));
        assert!(sub_4311f0_periodic(559));
        assert!(!sub_4311f0_periodic(560));
    }

    #[test]
    fn sub_4043a0_wrap_and_band() {
        assert_eq!(sub_4043a0_wrap_offset(1000, 10, false, 1087), 1040);
        assert_eq!(sub_4043a0_wrap_offset(1000, 30, false, 1087), 33);
        assert_eq!(sub_4043a0_wrap_offset(5, 2, true, 1087), 1084);
        assert_eq!(sub_4043a0_wrap_offset(1060, 10, false, 1087), 13);
        assert!(!sub_4043a0_band(175, 10, 0, 20));
        assert!(sub_4043a0_band(176, 7, 0, 20));
        assert!(!sub_4043a0_band(176, 6, 0, 20));
        assert!(sub_4043a0_band(269, 20, 0, 20));
        assert!(sub_4043a0_band(269, 26, 0, 20));
        assert!(!sub_4043a0_band(269, 27, 0, 20));
        assert!(!sub_4043a0_band(270, 10, 0, 20));
    }

    #[test]
    fn sub_411470_weights_and_approach() {
        assert_eq!(sub_411470_class_radius(0), 32.0);
        assert_eq!(sub_411470_class_radius(1), 24.0);
        assert_eq!(sub_411470_class_radius(2), 20.0);
        assert_eq!(sub_411470_class_radius(3), 12.0);
        assert_eq!(sub_411470_class_radius(5), 12.0);
        assert_eq!(sub_411470_class_radius(9), 20.0);
        assert!(sub_411470_early_gate(true, 0, 1, 0, false, false));
        assert!(!sub_411470_early_gate(true, 0x20, 1, 0, false, false));
        assert!(!sub_411470_early_gate(false, 0, 1, 0, false, false));
        assert!(!sub_411470_early_gate(true, 0, 1, 0, true, false));
        assert_eq!(sub_411470_distance_frame(10.0, 10.0), 4);
        assert_eq!(sub_411470_distance_frame(0.0, 0.0), 1);
        let w = sub_411470_weight(40.0, 6, 2).unwrap();
        assert!((w - 0.4).abs() < 1e-6);
        let w1 = sub_411470_weight(40.0, 6, 1).unwrap();
        assert!((w1 - 0.3).abs() < 1e-6);
        let w0 = sub_411470_weight(40.0, 6, 0).unwrap();
        assert!((w0 - 3.2000008).abs() < 1e-5);
        assert!(sub_411470_weight(0.0, 6, 2).is_none());
        assert_eq!(sub_411470_apply(1.0, 2.0, 0.5), 0.0);
        assert_eq!(sub_411470_apply(-1.0, 2.0, 0.5), 0.0);
        assert_eq!(sub_411470_apply(2.0, 2.0, 0.5), 1.0);
        assert_eq!(sub_411470_apply(-2.0, 2.0, 0.5), -1.0);
    }

    #[test]
    fn sub_4266b0_trigger_groups() {
        assert!(sub_4266b0_local_cue(25, 1, 1));
        assert!(sub_4266b0_local_cue(26, 3, 1));
        assert!(!sub_4266b0_local_cue(25, 0, 1));
        assert!(!sub_4266b0_local_cue(25, 4, 1));
        assert!(!sub_4266b0_local_cue(25, 1, 0));
        assert!(sub_4266b0_band(120));
        assert!(sub_4266b0_band(145));
        assert!(!sub_4266b0_band(146));
        assert!(sub_4266b0_band(455));
        assert!(sub_4266b0_band(920));
        assert!(!sub_4266b0_band(921));
        assert!(sub_4266b0_should_emit(7971, 0));
        assert!(!sub_4266b0_should_emit(7970, 0));
        assert!(!sub_4266b0_should_emit(7971, 1));
        assert_eq!(sub_4266b0_duration(0), 28);
        assert_eq!(sub_4266b0_duration(69), 97);
        assert_eq!(sub_4266b0_duration(70), 28);
        assert_eq!(sub_4266b0_flush_value(true, true, 0), 49152);
        assert_eq!(sub_4266b0_flush_value(true, false, 0), 0x3FFF);
        assert_eq!(sub_4266b0_flush_value(false, false, 0x12345), 0x2346);
    }

    #[test]
    fn sub_423830_trigger_groups() {
        assert!(sub_423830_one_off(166, 10, 1));
        assert!(sub_423830_one_off(167, 10, 1));
        assert!(!sub_423830_one_off(167, 9, 1));
        assert!(!sub_423830_one_off(167, 10, 0));
        assert_eq!(sub_423830_short_symbol(1033, 3990), None);
        assert!(sub_423830_short_symbol(1033, 3991).is_some());
        assert_eq!(
            sub_423830_short_symbol(1100, 3991),
            Some(((3991u32) & 0x1F) as u8 + 64)
        );
        assert_eq!(sub_423830_short_symbol(1101, 3991), None);
        assert!(sub_423830_mid(201, 4951));
        assert!(!sub_423830_mid(201, 4950));
        assert!(!sub_423830_mid(315, 4999));
        assert!(sub_423830_outer(361, 4991));
        assert!(!sub_423830_outer(361, 4990));
        assert!(!sub_423830_outer(852, 4999));
        assert!(sub_423830_outer(854, 4991));
        assert!(sub_423830_low_symbol(11, 4, 4901).is_some());
        assert_eq!(sub_423830_low_symbol(11, 5, 4901), None);
        assert_eq!(sub_423830_low_symbol(12, 4, 4900), None);
        assert_eq!(
            sub_423830_low_symbol(11, 4, 4901),
            Some((4901 % 0x50) as u8)
        );
    }

    #[test]
    fn sub_40eba0_clamp_and_turn_sine() {
        assert_eq!(sub_40eba0_clamp(3.0, 2.0), 2.0);
        assert_eq!(sub_40eba0_clamp(-3.0, 2.0), -2.0);
        assert_eq!(sub_40eba0_clamp(1.0, 2.0), 1.0);
        assert_eq!(sub_40eba0_clamp(3.0, -2.0), 2.0);
        assert!(sub_40eba0_phase_sine(0.0).abs() < 1e-15);
        assert!((sub_40eba0_phase_sine(0.25) + 1.0).abs() < 1e-6);
        assert!((sub_40eba0_phase_sine(-0.25) + 1.0).abs() < 1e-6);
        assert!((sub_40eba0_phase_sine(0.75) - 1.0).abs() < 1e-6);
        assert!(sub_40eba0_phase_sine(0.5).abs() < 1e-6);
        assert_eq!(sub_40eba0_clamp_abs(3.0, 2.0), 2.0);
        assert_eq!(sub_40eba0_clamp_abs(-3.0, 2.0), -2.0);
        assert_eq!(sub_40eba0_clamp_abs(1.0, 2.0), 1.0);
    }

    #[test]
    fn sub_425b60_ranges_and_thresholds() {
        assert!(sub_425b60_range_a(510));
        assert!(sub_425b60_range_a(560));
        assert!(!sub_425b60_range_a(509));
        assert!(sub_425b60_range_b(250));
        assert!(!sub_425b60_range_b(251));
        assert!(sub_425b60_range_b(300));
        assert!(sub_425b60_range_b(500));
        assert!(!sub_425b60_range_b(501));
        assert!(sub_425b60_narrow_low(682, 5, 1991));
        assert!(!sub_425b60_narrow_low(682, 6, 1991));
        assert!(!sub_425b60_narrow_low(682, 5, 1990));
        assert!(sub_425b60_narrow_high(643, 8, 1991));
        assert!(!sub_425b60_narrow_high(643, 7, 1991));
        assert!(!sub_425b60_narrow_high(649, 8, 1990));
        assert_eq!(sub_425b60_duration(0), 28);
        assert_eq!(sub_425b60_duration(59), 87);
        assert_eq!(sub_425b60_duration(60), 28);
        assert_eq!(sub_425b60_symbol(0x1234), 0x34);
    }

    #[test]
    fn sub_426960_threshold_table() {
        assert_eq!(sub_426960_first_threshold(0), Some(0x1EAA));
        assert_eq!(sub_426960_first_threshold(15), Some(0x1EAA));
        assert_eq!(sub_426960_first_threshold(16), None);
        assert_eq!(sub_426960_first_threshold(811), Some(0x1EAA));
        assert_eq!(sub_426960_first_threshold(831), Some(0x1EAA));
        assert_eq!(sub_426960_first_threshold(832), None);
        assert_eq!(sub_426960_first_threshold(280), Some(0x1EC3));
        assert_eq!(sub_426960_first_threshold(296), Some(0x1EC3));
        assert_eq!(sub_426960_first_threshold(297), None);
        assert_eq!(sub_426960_first_threshold(477), Some(0x1EC3));
        assert_eq!(sub_426960_first_threshold(488), Some(0x1EC3));
        assert_eq!(sub_426960_first_threshold(489), None);
        assert!(sub_426960_roll_passes(7851, 0x1EAA));
        assert!(!sub_426960_roll_passes(7850, 0x1EAA));
        assert!(sub_426960_extra_emit(7951, 0));
        assert!(!sub_426960_extra_emit(7950, 0));
        assert!(!sub_426960_extra_emit(7951, 1));
        assert_eq!(sub_426960_duration(0), 28);
        assert_eq!(sub_426960_duration(99), 127);
    }

    #[test]
    fn sub_424750_slot_and_ambient_groups() {
        assert!(sub_424750_range(752));
        assert!(sub_424750_range(990));
        assert!(!sub_424750_range(991));
        assert!(sub_424750_ambient_range(224, 0));
        assert!(!sub_424750_ambient_range(224, 1));
        assert!(!sub_424750_ambient_range(223, 0));
        assert!(sub_424750_ambient_range(316, 0));
        assert!(!sub_424750_ambient_range(317, 0));
        assert!(sub_424750_ambient_range(356, 0));
        assert!(sub_424750_ambient_range(786, 0));
        assert!(!sub_424750_ambient_range(850, 0));
        assert_eq!(sub_424750_new_count(2, 0), 1);
        assert_eq!(sub_424750_new_count(0, 0), 3);
        assert_eq!(sub_424750_new_count(0, 4), 7);
        assert_eq!(sub_424750_symbol_from_kind(0), 17);
        assert_eq!(sub_424750_symbol_from_kind(2), 19);
        assert_eq!(sub_424750_reload(0), 16);
        assert_eq!(sub_424750_reload(15), 31);
        assert_eq!(sub_424750_volume(0), 64);
        assert_eq!(sub_424750_volume(63), 127);
        assert_eq!(sub_424750_bank(true, true, false, 0), 49152);
        assert_eq!(sub_424750_bank(true, false, false, 0), 0x3FFF);
        assert_eq!(sub_424750_bank(false, false, true, 0x4001), 49153);
        assert_eq!(sub_424750_bank(false, false, false, 0x4001), 0x2001);
        assert!(sub_424750_ambient_emit(191));
        assert!(!sub_424750_ambient_emit(190));
        assert_eq!(sub_424750_ambient_symbol(0x1234), 0x34);
        let mut count = 1;
        let mut timer = 1u16;
        assert!(sub_424750_tick(&mut count, &mut timer, 16));
        assert_eq!((count, timer), (0, 16));
    }

    #[test]
    fn sub_426390_trigger_ranges() {
        assert!(sub_426390_range1(90));
        assert!(sub_426390_range1(150));
        assert!(!sub_426390_range1(151));
        assert!(sub_426390_range1(190));
        assert!(sub_426390_range1(220));
        assert!(!sub_426390_range1(221));
        assert!(sub_426390_range1(260));
        assert!(sub_426390_range1(290));
        assert!(!sub_426390_range1(291));
        assert!(sub_426390_range2(90));
        assert!(sub_426390_range2(290));
        assert!(!sub_426390_range2(291));
        assert!(sub_426390_range3(90));
        assert!(sub_426390_range3(350));
        assert!(!sub_426390_range3(349));
        assert!(sub_426390_range3(600));
        assert!(sub_426390_range3(850));
        assert!(!sub_426390_range3(851));
        assert!(sub_426390_range4(475));
        assert!(sub_426390_range4(555));
        assert!(!sub_426390_range4(556));
        assert_eq!(sub_426390_symbol(0x1234), 0x34);
        assert_eq!(sub_426390_duration(0, 0x64), 28);
        assert_eq!(sub_426390_duration(99, 0x64), 127);
        assert_eq!(sub_426390_duration(1, 0x64), 29);
        assert!(sub_426390_passes(7951, 0x1F0E));
        assert!(!sub_426390_passes(7950, 0x1F0E));
    }

    #[test]
    fn sub_426fe0_threshold_map() {
        assert_eq!(sub_426fe0_threshold(0), Some(0x1EAA));
        assert_eq!(sub_426fe0_threshold(35), Some(0x1EAA));
        assert_eq!(sub_426fe0_threshold(36), None);
        assert_eq!(sub_426fe0_threshold(20), Some(0x1EAA));
        assert_eq!(sub_426fe0_threshold(371), Some(0x1EAA));
        assert_eq!(sub_426fe0_threshold(381), Some(0x1EAA));
        assert_eq!(sub_426fe0_threshold(382), None);
        assert_eq!(sub_426fe0_threshold(930), Some(0x1EAA));
        assert_eq!(sub_426fe0_threshold(951), Some(0x1EAA));
        assert_eq!(sub_426fe0_threshold(952), None);
        assert_eq!(sub_426fe0_threshold(601), Some(0x1EC3));
        assert_eq!(sub_426fe0_threshold(605), Some(0x1EC3));
        assert_eq!(sub_426fe0_threshold(606), None);
        assert_eq!(sub_426fe0_threshold(745), Some(0x1EC3));
        assert_eq!(sub_426fe0_threshold(757), Some(0x1EC3));
        assert_eq!(sub_426fe0_threshold(758), None);
        assert_eq!(sub_426fe0_threshold(882), Some(0x1EC3));
        assert_eq!(sub_426fe0_threshold(893), Some(0x1EC3));
        assert_eq!(sub_426fe0_threshold(894), None);
        assert!(sub_426fe0_extra_emit(7951, 0));
        assert!(!sub_426fe0_extra_emit(7950, 0));
        assert!(!sub_426fe0_extra_emit(7951, 1));
        assert_eq!(sub_426fe0_duration(100), 28);
    }

    #[test]
    fn sub_40ae70_target_scoring() {
        assert!(sub_40ae70_force_mode(1, 1, 1));
        assert!(!sub_40ae70_force_mode(1, 0, 1));
        assert!(!sub_40ae70_force_mode(2, 1, 1));
        assert_eq!(sub_40ae70_vertical_delta(0, true, 0), 2.0);
        assert_eq!(sub_40ae70_vertical_delta(0x20, true, 0), -2.0);
        assert_eq!(sub_40ae70_vertical_delta(0, false, 1), 2.0);
        assert_eq!(sub_40ae70_vertical_delta(0, false, 0), -2.0);
        assert_eq!(sub_40ae70_base_score(12.5), 87);
        assert_eq!(sub_40ae70_base_score(100.0), 0);
        assert_eq!(sub_40ae70_base_score(150.0), -50);
        assert_eq!(sub_40ae70_base_score(99.9), 0);
        assert!(sub_40ae70_target_ok(false, 1));
        assert!(!sub_40ae70_target_ok(true, 1));
        assert!(!sub_40ae70_target_ok(false, 0));
    }

    #[test]
    fn sub_426c70_threshold_map() {
        assert_eq!(sub_426c70_threshold(48), None);
        assert_eq!(sub_426c70_threshold(49), Some(0x1EC3));
        assert_eq!(sub_426c70_threshold(63), Some(0x1EC3));
        assert_eq!(sub_426c70_threshold(64), None);
        assert_eq!(sub_426c70_threshold(578), Some(0x1EC3));
        assert_eq!(sub_426c70_threshold(598), Some(0x1EC3));
        assert_eq!(sub_426c70_threshold(599), None);
        assert_eq!(sub_426c70_threshold(14), Some(0x1EAA));
        assert_eq!(sub_426c70_threshold(15), None);
        assert_eq!(sub_426c70_threshold(387), Some(0x1EAA));
        assert_eq!(sub_426c70_threshold(406), Some(0x1EAA));
        assert_eq!(sub_426c70_threshold(407), None);
        assert_eq!(sub_426c70_threshold(763), Some(0x1EAA));
        assert_eq!(sub_426c70_threshold(766), Some(0x1EAA));
        assert_eq!(sub_426c70_threshold(767), None);
        assert_eq!(sub_426c70_threshold(778), Some(0x1EAA));
        assert_eq!(sub_426c70_threshold(782), Some(0x1EAA));
        assert_eq!(sub_426c70_threshold(783), None);
        assert_eq!(sub_426c70_threshold(864), Some(0x1EAA));
        assert_eq!(sub_426c70_threshold(879), Some(0x1EAA));
        assert_eq!(sub_426c70_threshold(880), None);
        assert!(sub_426c70_second_emit(7951, 0));
        assert!(!sub_426c70_second_emit(7950, 0));
        assert!(!sub_426c70_second_emit(7951, 1));
        assert_eq!(sub_426c70_duration(0), 28);
    }

    #[test]
    fn sub_45ae10_reflection_math() {
        let identity = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        assert_eq!(
            sub_45ae10_row_apply([1.0, 2.0, 3.0], identity),
            [1.0, 2.0, 3.0]
        );
        let swap = [[0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]];
        assert_eq!(sub_45ae10_row_apply([2.0, 3.0, 4.0], swap), [3.0, 2.0, 4.0]);
        let damp = sub_45ae10_damp([2.0, 0.5, -3.0], 1.0, 0.958, 0.975);
        assert!((damp[0] - 1.916).abs() < 1e-6);
        assert_eq!(damp[1], 0.5);
        assert!((damp[2] + 2.925).abs() < 1e-6);
        assert_eq!(
            sub_45ae10_reflect_add([1.0, 2.0, 3.0], [0.5, -1.0, 2.0]),
            [1.5, 1.0, 5.0]
        );
    }

    #[test]
    fn sub_42c6f0_choice_tables() {
        assert_eq!(sub_42c6f0_base_choice(5, 12, 0, 0), 49);
        assert_eq!(sub_42c6f0_base_choice(5, 12, 0, 2), 51);
        assert_eq!(sub_42c6f0_base_choice(5, 12, 0, 3), 49);
        assert_eq!(sub_42c6f0_base_choice(5, 13, 0, 0), 48);
        assert_eq!(sub_42c6f0_base_choice(15, 99, 0, 0), 2);
        assert_eq!(sub_42c6f0_base_choice(6, 22, 0, 0), 18);
        assert_eq!(sub_42c6f0_base_choice(6, 1, 0, 0), 31);
        assert_eq!(sub_42c6f0_base_choice(5, 18, 0, 0), 30);
        assert_eq!(sub_42c6f0_base_choice(5, 19, 0, 0), 29);
        assert_eq!(sub_42c6f0_base_choice(5, 10, 0, 0), 29);
        assert_eq!(sub_42c6f0_base_choice(5, 11, 0, 0), 99);
        assert_eq!(sub_42c6f0_base_choice(5, 8, 50, 1), 30);
        assert_eq!(sub_42c6f0_base_choice(5, 8, 50, 0), 32);
        assert_eq!(sub_42c6f0_base_choice(5, 8, 86, 0), 33);
        assert_eq!(sub_42c6f0_base_choice(5, 20, 0, 0), 36);
        assert_eq!(sub_42c6f0_base_choice(5, 20, 0, 1), 34);
        assert_eq!(sub_42c6f0_base_choice(5, 20, 0, 2), 32);
        assert_eq!(sub_42c6f0_base_choice(5, 20, 0, 3), 37);
        assert_eq!(sub_42c6f0_base_choice(5, 21, 0, 0), 54);
        assert_eq!(sub_42c6f0_base_choice(5, 21, 0, 1), 29);
        assert_eq!(sub_42c6f0_base_choice(5, 21, 0, 3), 30);
        assert_eq!(sub_42c6f0_base_choice(5, 9, 0, 0), 24);
        assert_eq!(sub_42c6f0_base_choice(5, 9, 0, 1), 25);
        assert_eq!(sub_42c6f0_base_choice(5, 1, 10, 0), 29);
        assert_eq!(sub_42c6f0_base_choice(5, 1, 16, 0), 29);
        assert_eq!(sub_42c6f0_base_choice(5, 1, 17, 0), 32);
        assert_eq!(sub_42c6f0_base_choice(5, 1, 22, 0), 32);
        assert_eq!(sub_42c6f0_base_choice(5, 1, 23, 0), 34);
        assert_eq!(sub_42c6f0_base_choice(5, 1, 80, 0), 34);
        assert_eq!(sub_42c6f0_base_choice(5, 1, 81, 0), 33);
        assert_eq!(sub_42c6f0_base_choice(5, 7, 10, 0), 29);
        assert_eq!(sub_42c6f0_base_choice(9, 0, 10, 0), 30);
        assert_eq!(sub_42c6f0_base_choice(9, 0, 15, 0), 30);
        assert_eq!(sub_42c6f0_base_choice(9, 0, 16, 0), 34);
        assert_eq!(sub_42c6f0_base_choice(9, 0, 30, 0), 34);
        assert_eq!(sub_42c6f0_base_choice(9, 0, 31, 0), 37);
        assert_eq!(sub_42c6f0_base_choice(9, 0, 45, 0), 37);
        assert_eq!(sub_42c6f0_base_choice(9, 0, 46, 0), 32);
        assert_eq!(sub_42c6f0_base_choice(9, 0, 65, 0), 32);
        assert_eq!(sub_42c6f0_base_choice(9, 0, 66, 0), 33);
        assert_eq!(sub_42c6f0_branch_repeat(29, 29, 1), 34);
        assert_eq!(sub_42c6f0_branch_repeat(29, 29, 0), 32);
        assert_eq!(sub_42c6f0_branch_repeat(32, 32, 1), 29);
        assert_eq!(sub_42c6f0_branch_repeat(32, 32, 0), 34);
        assert_eq!(sub_42c6f0_branch_repeat(34, 34, 1), 29);
        assert_eq!(sub_42c6f0_branch_repeat(34, 34, 0), 32);
        assert_eq!(sub_42c6f0_branch_repeat(33, 33, 1), 33);
        assert_eq!(sub_42c6f0_default_repeat(30, 30, 0), 34);
        assert_eq!(sub_42c6f0_default_repeat(32, 32, 1), 37);
        assert_eq!(sub_42c6f0_default_repeat(32, 32, 0), 34);
        assert_eq!(sub_42c6f0_default_repeat(34, 34, 1), 30);
        assert_eq!(sub_42c6f0_default_repeat(34, 34, 0), 37);
        assert_eq!(sub_42c6f0_default_repeat(37, 37, 1), 30);
        assert_eq!(sub_42c6f0_default_repeat(37, 37, 0), 34);
        assert_eq!(sub_42c6f0_default_repeat(33, 33, 1), 33);
        let mut last = 99;
        assert_eq!(sub_42c6f0_commit(&mut last, 30), 30);
        assert_eq!(last, 30);
        assert_eq!(sub_42c6f0_commit(&mut last, 2), 2);
        assert_eq!(last, 30);
    }

    #[test]
    fn sub_448870_proximity_checks() {
        assert!(sub_448870_lap_adjacent(3, 3));
        assert!(sub_448870_lap_adjacent(3, 2));
        assert!(sub_448870_lap_adjacent(3, 4));
        assert!(!sub_448870_lap_adjacent(3, 1));
        assert!(sub_448870_node_conflict(0, 0, 1087));
        assert!(sub_448870_node_conflict(0, 1086, 1087));
        assert!(sub_448870_node_conflict(0, 1, 1087));
        assert!(sub_448870_node_conflict(1086, 0, 1087));
        assert!(!sub_448870_node_conflict(0, 2, 1087));
        assert!(sub_448870_final_accept(0x02, 0.8, 0.8));
        assert!(!sub_448870_final_accept(0x02, 0.799, 0.8));
        assert!(!sub_448870_final_accept(0x40, 1.0, 0.8));
        assert!(!sub_448870_final_accept(0x00, 1.0, 0.8));
        assert!(!sub_448870_final_accept(0x0E, 1.0, 0.8));
        assert!(sub_448870_final_accept(0x1F, 1.0, 0.8));
        let p = sub_448870_point([1.0, 2.0, 3.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 2.0, 4.0);
        assert_eq!(p, [3.0, 6.0, 3.0]);
    }

    #[test]
    fn sub_425770_trigger_ranges() {
        assert!(sub_425770_band_125(125));
        assert!(sub_425770_band_125(135));
        assert!(!sub_425770_band_125(136));
        assert!(sub_425770_band_157(157));
        assert!(sub_425770_band_157(165));
        assert!(!sub_425770_band_157(166));
        assert!(sub_425770_band_500(500));
        assert!(sub_425770_band_500(510));
        assert!(!sub_425770_band_500(511));
        assert!(sub_425770_band_broad(35));
        assert!(!sub_425770_band_broad(36));
        assert!(!sub_425770_band_broad(204));
        assert!(sub_425770_band_broad(205));
        assert!(sub_425770_band_broad(972));
        assert!(!sub_425770_band_broad(973));
        assert!(sub_425770_band_laps(73));
        assert!(!sub_425770_band_laps(76));
        assert!(sub_425770_band_laps(121));
        assert!(sub_425770_band_laps(124));
        assert!(!sub_425770_band_laps(125));
        assert!(sub_425770_band_laps(146));
        assert!(!sub_425770_band_laps(149));
        assert!(!sub_425770_second_emit(50));
        assert!(sub_425770_second_emit(51));
        assert!(!sub_425770_second_emit(100));
        assert_eq!(sub_425770_bank(true, true, 0), 49152);
        assert_eq!(sub_425770_bank(true, false, 0), 0x3FFF);
        assert_eq!(sub_425770_bank(false, false, 0x10001), 2);
        assert_eq!(sub_425770_duration(0, 0x50), 28);
        assert_eq!(sub_425770_duration(1, 0x50), 29);
    }

    #[test]
    fn sub_43e7d0_integration_helpers() {
        assert!(sub_43e7d0_speed_gate(0x3F34FDF3));
        assert!(!sub_43e7d0_speed_gate(0x3F34FDF4));
        assert_eq!(sub_43e7d0_state_step(0, 9, -5), (3, 0));
        assert_eq!(sub_43e7d0_state_step(0, 9, 7), (3, 1));
        assert_eq!(sub_43e7d0_state_step(1, 5, 0), (0, 5));
        assert_eq!(sub_43e7d0_state_step(3, 0, 0), (2, 0));
        assert_eq!(
            sub_43e7d0_mode_position(1, [1.0, 2.0, 3.0]),
            [1.0, 2.0, -3.0]
        );
        assert_eq!(
            sub_43e7d0_mode_position(2, [1.0, 2.0, 3.0]),
            [1.0, 2.0, 0.0]
        );
        assert_eq!(
            sub_43e7d0_mode_position(3, [1.0, 2.0, 3.0]),
            [3.0, 2.0, 0.0]
        );
        assert_eq!(
            sub_43e7d0_mode_position(4, [1.0, 2.0, 3.0]),
            [1.0, 2.0, 3.0]
        );
        assert_eq!(sub_43e7d0_vertical_step(0.0, 2.0, 10.0), 14.0);
        assert_eq!(sub_43e7d0_vertical_step(1.0, 12.0, 4.0), 15.0);
        assert_eq!(sub_43e7d0_horizontal_step(3.0, 2.0), 2.0);
    }

    #[test]
    fn sub_423d30_slots_and_groups() {
        assert!(sub_423d30_range(652));
        assert!(sub_423d30_range(945));
        assert!(!sub_423d30_range(651));
        assert!(!sub_423d30_range(946));
        assert!(sub_423d30_zone(20));
        assert!(sub_423d30_zone(400));
        assert!(!sub_423d30_zone(401));
        assert!(sub_423d30_zone(1400));
        assert!(sub_423d30_zone(1480));
        assert!(!sub_423d30_zone(1481));
        assert!(sub_423d30_voice_range(857));
        assert!(sub_423d30_voice_range(904));
        assert!(!sub_423d30_voice_range(905));
        assert!(sub_423d30_special_range(1320));
        assert!(sub_423d30_special_range(1372));
        assert!(!sub_423d30_special_range(1373));
        assert!(sub_423d30_loss_pre_emit(3991));
        assert!(!sub_423d30_loss_pre_emit(3990));
        assert_eq!(sub_423d30_loss_symbol(0), 64);
        assert_eq!(sub_423d30_loss_symbol(63), 127);
        assert_eq!(sub_423d30_new_count(0), 3);
        assert_eq!(sub_423d30_new_count(2), 5);
        assert_eq!(sub_423d30_new_count(3), 3);
        assert_eq!(sub_423d30_new_timer(0), 16);
        assert_eq!(sub_423d30_new_timer(15), 31);
        assert_eq!(sub_423d30_advance_bank(1000, false, 123), 5000);
        assert_eq!(sub_423d30_advance_bank(123, true, 456), 456);
        assert_eq!(sub_423d30_advance_bank(0xFFF0, false, 0), 3984);
        assert_eq!(sub_423d30_loss_duration(0), 80);
        assert_eq!(sub_423d30_loss_duration(44), 124);
        assert_eq!(sub_423d30_loss_duration(45), 80);
        assert!(sub_423d30_zone_emit(4976));
        assert!(!sub_423d30_zone_emit(4975));
        assert!(sub_423d30_voice_emit(4951));
        assert!(!sub_423d30_voice_emit(4950));
    }

    #[test]
    fn sub_43ee70_drag_and_limits() {
        assert_eq!(
            sub_43ee70_override_velocity([9.0, 8.0, 7.0], false),
            [9.0, 8.0, 7.0]
        );
        let heavy = sub_43ee70_override_velocity([9.0, 8.0, 7.0], true);
        assert_eq!(heavy, [0.0, 1.0, -3.25]);
        assert_eq!(f32_bits(heavy[2]), 0xC050_0000);
        assert!(sub_43ee70_speed_gate(0x3F34FDF3));
        assert!(!sub_43ee70_speed_gate(0x3F34FDF4));
        let r = sub_43ee70_drag_radius(3.0, 4.0);
        assert!((r - 0.25).abs() < 1e-6);
        assert_eq!(sub_43ee70_vertical_step(1.0, 4.0), 3.0);
        assert_eq!(sub_43ee70_horizontal_step(1.0, 4.0), -1.0);
        assert_eq!(sub_43ee70_clamp_vertical(2.0e9), 6.0);
        assert_eq!(sub_43ee70_clamp_vertical(1.0e9), 1.0e9);
    }

    #[test]
    fn sub_45c320_axis_selection() {
        assert_eq!(sub_45c320_adjust(10.0, 3.0), 7.0);
        assert_eq!(sub_45c320_adjust(10.0, -3.0), 7.0);
        assert_eq!(sub_45c320_adjust(10.0, 0.0), 10.0);
        assert_eq!(sub_45c320_nearest_axis([1.0, 2.0, 3.0]), 2);
        assert_eq!(sub_45c320_nearest_axis([3.0, 2.0, 1.0]), 0);
        assert_eq!(sub_45c320_nearest_axis([1.0, 2.0, 2.0]), 1);
        assert_eq!(
            sub_45c320_negate_for_direction([1.0, 2.0, 3.0], 2.0, true),
            [-1.0, -2.0, -3.0]
        );
        assert_eq!(
            sub_45c320_negate_for_direction([1.0, 2.0, 3.0], -2.0, false),
            [-1.0, -2.0, -3.0]
        );
        assert_eq!(
            sub_45c320_negate_for_direction([1.0, 2.0, 3.0], 0.0, true),
            [1.0, 2.0, 3.0]
        );
        assert!(sub_45c320_use_direct(15.0, -15.0, 1.0));
        assert!(!sub_45c320_use_direct(15.0, 16.0, 1.0));
    }

    #[test]
    fn sub_408730_lane_probes() {
        assert_eq!(sub_408730_lane_index(1086, true, 0, 1087), 2);
        assert_eq!(sub_408730_lane_index(0, false, 0, 1087), 1084);
        assert_eq!(sub_408730_lane_index(0, true, 0, 1087), 3);
        assert_eq!(sub_408730_lane_index(3, false, 1, 1087), 1085);
        assert_eq!(sub_408730_lane_index(1086, true, 1, 1087), 4);
        assert!((sub_408730_weight(0) - 0.1).abs() < 1e-7);
        assert_eq!(sub_408730_weight(1), 0.5);
        assert!((sub_408730_weight(2) - 0.9).abs() < 1e-6);
        let p = sub_408730_lane_point([10.0, 20.0, 30.0], [1.0, 2.0, 3.0], 10, 0.5, 0.1);
        assert!((p[0] - 10.5).abs() < 1e-5);
        assert!((p[1] - 21.0).abs() < 1e-5);
        assert!((p[2] - 31.5).abs() < 1e-5);
    }

    #[test]
    fn sub_4252b0_ranges_and_rolls() {
        assert!(sub_4252b0_range_550(550));
        assert!(sub_4252b0_range_550(575));
        assert!(!sub_4252b0_range_550(576));
        assert!(sub_4252b0_range_30(30));
        assert!(sub_4252b0_range_30(50));
        assert!(!sub_4252b0_range_30(51));
        assert!(sub_4252b0_range_3(3, 5));
        assert!(!sub_4252b0_range_3(3, 6));
        assert!(sub_4252b0_range_3(10, 5));
        assert!(!sub_4252b0_range_3(11, 5));
        assert!(sub_4252b0_range_890(890));
        assert!(sub_4252b0_range_890(893));
        assert!(!sub_4252b0_range_890(894));
        assert!(sub_4252b0_range_broad(60));
        assert!(sub_4252b0_range_broad(150));
        assert!(!sub_4252b0_range_broad(151));
        assert!(sub_4252b0_range_broad(350));
        assert!(sub_4252b0_range_broad(1070));
        assert!(!sub_4252b0_range_broad(1071));
        assert!(sub_4252b0_roll_passes(7951, 0x1F0E));
        assert!(!sub_4252b0_roll_passes(7950, 0x1F0E));
        assert_eq!(sub_4252b0_duration(0, 0x28, 35), 35);
        assert_eq!(sub_4252b0_duration(39, 0x28, 35), 74);
        assert_eq!(sub_4252b0_duration(40, 0x28, 35), 35);
    }

    #[test]
    fn sub_425e60_ranges_and_durations() {
        assert!(!sub_425e60_range_near(840));
        assert!(sub_425e60_range_near(841));
        assert!(sub_425e60_range_near(1019));
        assert!(!sub_425e60_range_near(1020));
        assert!(!sub_425e60_range_near(60));
        assert!(sub_425e60_range_near(61));
        assert!(sub_425e60_range_near(231));
        assert!(!sub_425e60_range_near(232));
        assert!(sub_425e60_range_near(260));
        assert!(sub_425e60_range_near(319));
        assert!(!sub_425e60_range_near(320));
        assert!(sub_425e60_range_wide(21));
        assert!(!sub_425e60_range_wide(22));
        assert!(sub_425e60_range_wide(1040));
        assert!(sub_425e60_range_wide(1074));
        assert!(!sub_425e60_range_wide(1075));
        assert!(sub_425e60_range_mid(630));
        assert!(sub_425e60_range_mid(805));
        assert!(!sub_425e60_range_mid(629));
        assert!(sub_425e60_range_mid(335));
        assert!(sub_425e60_range_mid(570));
        assert!(!sub_425e60_range_mid(571));
        assert_eq!(sub_425e60_duration_base(140), 40);
        assert_eq!(sub_425e60_duration_base(150), 16);
        assert_eq!(sub_425e60_duration_base(160), 40);
        assert_eq!(sub_425e60_duration_base(170), 16);
        assert_eq!(sub_425e60_duration_base(200), 40);
        assert_eq!(sub_425e60_duration_base(20), 40);
        assert!(!sub_425e60_near_emit(195));
        assert!(sub_425e60_near_emit(196));
        assert!(!sub_425e60_special_emit(190));
        assert!(sub_425e60_special_emit(191));
        assert!(!sub_425e60_short_emit(1995));
        assert!(sub_425e60_short_emit(1996));
    }

    #[test]
    fn sub_457ef0_clip_helpers() {
        assert_eq!(
            sub_457ef0_interpolate([1.0, 2.0, 10.0], [5.0, 6.0, 2.0], 6.0),
            [3.0, 4.0, 6.0]
        );
        assert_eq!(
            sub_457ef0_interpolate([1.0, 2.0, 10.0], [5.0, 6.0, 2.0], 10.0),
            [1.0, 2.0, 10.0]
        );
        assert_eq!(
            sub_457ef0_interpolate([1.0, 2.0, 10.0], [5.0, 6.0, 2.0], 2.0),
            [5.0, 6.0, 2.0]
        );
        assert_eq!(sub_457ef0_clip_flags(10.0, 200.0), 0);
        assert_eq!(sub_457ef0_clip_flags(-1.0, 200.0), 1);
        assert_eq!(sub_457ef0_clip_flags(3841.0, 200.0), 2);
        assert_eq!(sub_457ef0_clip_flags(3840.0, 200.0), 0);
        assert_eq!(sub_457ef0_clip_flags(10.0, 119.0), 8);
        assert_eq!(sub_457ef0_clip_flags(10.0, 2041.0), 4);
        assert_eq!(sub_457ef0_clip_flags(10.0, 120.0), 0);
        assert_eq!(sub_457ef0_clip_flags(-5.0, 3000.0), 5);
        assert!(sub_457ef0_enough_vertices(3));
        assert!(!sub_457ef0_enough_vertices(2));
    }

    #[test]
    fn sub_435080_and_sub_4408d0_gates() {
        assert!(sub_435080_needs_fix(0));
        assert!(sub_435080_needs_fix(1));
        assert!(!sub_435080_needs_fix(2));
        assert_eq!(sub_435080_entry_index(0), 45);
        assert_eq!(sub_435080_entry_index(1), 423);
        assert_eq!(sub_435080_entry_index(4), 1557);
        assert!(sub_4408d0_should_update(true, true, false));
        assert!(sub_4408d0_should_update(true, false, true));
        assert!(!sub_4408d0_should_update(false, true, true));
        assert_eq!(sub_4408d0_field81(6), 0);
        assert_eq!(sub_4408d0_field81(7), 1);
        assert!(!sub_4408d0_vector_changed([1.0, 2.0, 3.0], [1.0, 2.0, 3.0]));
        assert!(sub_4408d0_vector_changed([1.0, 2.0, 3.0], [1.0, 2.0, 3.5]));
    }

    #[test]
    fn sub_4438e0_and_sub_452170_helpers() {
        assert_eq!(SUB_4438E0_PARAM_NAMES.len(), 7);
        assert_eq!(SUB_4438E0_PARAM_NAMES[0], "ce_enginetune_2");
        assert_eq!(SUB_4438E0_PARAM_NAMES[6], "ce_tires_2");
        let mut seen = std::collections::BTreeSet::new();
        for name in SUB_4438E0_PARAM_NAMES {
            assert!(seen.insert(name));
        }
        assert_eq!(sub_4438e0_failed_lookups([0, 0, 0, 0, 0, 0, 0]), 0);
        assert_eq!(sub_4438e0_failed_lookups([0, 1, 0, 2, 0, 0, 3]), 3);
        assert_eq!(sub_4438e0_result(), 0);
        let mut counter = 5u32;
        assert_eq!(sub_452170_id_step(&mut counter), 5);
        assert_eq!(counter, 6);
        let mut counter = u32::MAX;
        assert_eq!(sub_452170_id_step(&mut counter), u32::MAX);
        assert_eq!(counter, 0);
        let mut counter = 7u32;
        assert_eq!(
            sub_452170_record(0x1234, &mut counter, -2),
            [0x1234, 7, 0xFFFF_FFFE]
        );
        assert_eq!(counter, 8);
        assert!(sub_452170_success(true, true, true));
        assert!(!sub_452170_success(true, false, true));
    }

    #[test]
    fn sub_453988_exception_tail() {
        assert_eq!(SUB_453988_MESSAGE.len(), 20);
        assert_eq!(SUB_453988_FILE_MODE, "wt");
        let mut flag = 7u32;
        assert_eq!(sub_453988_clear_flag(&mut flag), 0);
        assert_eq!(flag, 0);
        assert_eq!(sub_453988_return_word(0xDEAD_BEEF), 0xDEAD_BEEF);
    }

    #[test]
    fn sub_424da0_trigger_groups() {
        assert!(sub_424da0_high_range(328, 8));
        assert!(sub_424da0_high_range(335, 8));
        assert!(!sub_424da0_high_range(335, 7));
        assert!(!sub_424da0_high_range(336, 8));
        assert!(sub_424da0_rare_track(2, 3));
        assert!(sub_424da0_rare_track(10, 3));
        assert!(sub_424da0_rare_track(1082, 3));
        assert!(sub_424da0_rare_track(1084, 3));
        assert!(!sub_424da0_rare_track(11, 3));
        assert!(!sub_424da0_rare_track(2, 4));
        assert!(sub_424da0_wide(20));
        assert!(sub_424da0_wide(220));
        assert!(!sub_424da0_wide(221));
        assert!(sub_424da0_wide(410));
        assert!(sub_424da0_wide(630));
        assert!(!sub_424da0_wide(631));
        assert!(sub_424da0_mid(240));
        assert!(sub_424da0_mid(300));
        assert!(!sub_424da0_mid(301));
        assert!(sub_424da0_low(110));
        assert!(sub_424da0_low(130));
        assert!(!sub_424da0_low(131));
        assert!(sub_424da0_roll_passes(7901, 0x1EDC));
        assert!(!sub_424da0_roll_passes(7900, 0x1EDC));
        assert_eq!(sub_424da0_symbol(0x1234), 0x34);
        assert_eq!(sub_424da0_duration(0, 0x5A, 28), 28);
        assert_eq!(sub_424da0_duration(1, 0x5A, 28), 29);
    }

    #[test]
    fn sub_407180_and_sub_434690_helpers() {
        assert!((sub_407180_distance(3.0, 4.0, false) - 0.05).abs() < 1e-6);
        assert!((sub_407180_distance(3.0, 4.0, true) - 3.05).abs() < 1e-5);
        assert_eq!(sub_407180_span(10.0), 44);
        assert_eq!(sub_407180_node_offset(100, 44, true, 1087), 122);
        assert_eq!(sub_407180_node_offset(100, 44, false, 1087), 78);
        assert_eq!(sub_407180_node_offset(5, 44, false, 1087), 1070);
        assert_eq!(sub_407180_node_offset(1086, 44, true, 1087), 21);
        assert_eq!(sub_434690_vertex_offset(3, 0x1000), 0x1060);
        assert_eq!(sub_434690_uv_base(0), 0);
        assert_eq!(sub_434690_uv_base(0xABCD), 920);
        assert_eq!(sub_434690_tile_flags(0, 0, 0), 4);
        assert_eq!(sub_434690_tile_flags(0x40, 0x40, 1), 0x4D);
        assert!(sub_434690_alpha_fade(79.0));
        assert!(!sub_434690_alpha_fade(80.0));
        assert_eq!(sub_434690_scroll_delta(1024 + 10), 0.146484375);
    }

    #[test]
    fn sub_40d910_and_sub_428640_helpers() {
        assert_eq!(sub_40d910_clear_byte(), 0);
        assert_eq!(sub_40d910_gear_gain(2.0), 2.0999999046325684);
        let factor = sub_40d910_brake_factor(0.5);
        assert!((factor - 0.77).abs() < 1e-6);
        assert!(sub_40d910_grip_reached(5.0, 5.0));
        assert!(!sub_40d910_grip_reached(4.9, 5.0));
        assert!(sub_40d910_wheel_below(10.0, 0.5, 6.0));
        assert!(!sub_40d910_wheel_below(5.0, 1.0, 5.0));
        assert_eq!(sub_428640_gain(1000, 2000), 31);
        assert_eq!(sub_428640_gain(0, 2000), 0);
        assert_eq!(sub_428640_first_current(999), 0);
        assert_eq!(sub_428640_first_current(1000), -100);
        assert_eq!(sub_428640_second_current(5, 1200, 1000), -100);
        assert_eq!(sub_428640_second_current(0, 999, 1000), 0);
        assert_eq!(sub_428640_second_current(5, 999, 1000), 5);
        assert_eq!(sub_428640_floor_refill(0), 200);
        assert_eq!(sub_428640_floor_refill(299), 499);
        assert_eq!(sub_428640_floor_refill(300), 200);
        assert_eq!(sub_428640_new_ceiling(0, 2000), 0);
        assert_eq!(sub_428640_new_ceiling(2999, 2000), 2999);
        assert_eq!(sub_428640_floor_clamp(5000, 4000), 3000);
        assert_eq!(sub_428640_floor_clamp(3000, 4000), 3000);
    }
}
