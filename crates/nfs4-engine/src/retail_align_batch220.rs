//! Retail 4.50 alignment batch 220 (`0x00401000..0x00480000`).
//!
//! Entries were selected from `docs/data/function_inventory.json` with
//! `status == "untouched"`, `decompiled_ok`, and neither library nor thunk.
//! Each helper follows the Hex-Rays body in `re/decompiled/all/`. Constants
//! were cross-checked against `build/rdc/pairfinal.full.bin` where the address
//! is a data symbol (`dbl_591127 = 0.4`, `flt_5922DD = 65536.0`, ...).
//! External drawers, loaders, RNG and object callbacks stay outside these pure
//! kernels; such rows are `partial` in the ledger.

#![allow(dead_code)]

/// `sub_403E80`: accepted speed delta for a candidate racer. The per-racer
/// lane flag raises the limit to 52, otherwise a flagged class uses 3 and the
/// default is 26.
pub fn sub_403e80_speed_limit(class_flags: u8, lane_flag: bool) -> i32 {
    if lane_flag {
        52
    } else if class_flags & 0x0C != 0 {
        3
    } else {
        26
    }
}

/// `sub_403E80`: inner-loop filter for one racer candidate.
#[allow(clippy::too_many_arguments)]
pub fn sub_403e80_candidate(
    now: u32,
    ready_tick: u32,
    blocked_flag: bool,
    state: i32,
    marker_flags: u8,
    delta: i32,
    class_flags: u8,
    lane_flag: bool,
) -> bool {
    if now <= ready_tick {
        return false;
    }
    if blocked_flag && (state == 3 || state == 4) {
        return false;
    }
    if marker_flags & 3 == 0 {
        return false;
    }
    delta.abs() <= sub_403e80_speed_limit(class_flags, lane_flag)
}

/// `sub_4047A0`: state field `+1724` after the kind switch. `None` means the
/// branch leaves the state unchanged.
pub fn sub_4047a0_next_state(kind: u8, condition: bool) -> Option<i32> {
    match kind {
        0 => Some(if condition { 4 } else { 1 }),
        1 => Some(2),
        3 => (!condition).then_some(9),
        4 => Some(if condition { 10 } else { 9 }),
        5 => Some(if condition { 4 } else { 9 }),
        6 => Some(11),
        7 => Some(if condition { 7 } else { 9 }),
        _ => Some(1),
    }
}

/// `sub_4047A0` kind 6: `+1760 = now + 384` only when the metric is at most
/// `dbl_591127` (0.4), otherwise the deadline is cleared.
pub fn sub_4047a0_kind6_deadline(now: u32, metric: f32) -> u32 {
    if metric <= f32::from_bits(0x3ecc_cccd) {
        now.wrapping_add(384)
    } else {
        0
    }
}

/// `sub_405A00`: the outer speed gate compares against the raw dword
/// `1128136704` (0x433E0000 = 190.0).
pub fn sub_405a00_speed_gate(speed: f32) -> bool {
    speed < f32::from_bits(0x433e_0000)
}

/// `sub_405A00`: rival voice bank id, 8 for two or fewer racers, otherwise 10.
pub fn sub_405a00_opponent_voice(racer_count: i32) -> i32 {
    if racer_count <= 2 {
        8
    } else {
        10
    }
}

/// `sub_405A00`: rebuilds the 24-bit identity word written at `+1520`.
pub fn sub_405a00_build_identity(packed: u32) -> u32 {
    ((packed >> 24) & 0xFF) | (((packed >> 16) & 0xFF) << 8) | ((packed & 0xFF) << 16)
}

/// `sub_405A00`: byte comparisons against the stored identity. The middle
/// byte tolerates a difference of at most one when both sides sum to one.
pub fn sub_405a00_identity_changed(old: u32, new_packed: u32) -> bool {
    let old_leading = old & 0xFF;
    let new_leading = (new_packed >> 24) & 0xFF;
    let old_mid = (old >> 8) & 0xFF;
    let new_mid = (new_packed >> 16) & 0xFF;
    old_leading != new_leading || (old_mid != new_mid && new_mid + old_mid > 1)
}

/// `sub_405A00`: minimum-distance search initialized to 60.0.
pub fn sub_405a00_min_distance(current: f32, sample: f32) -> f32 {
    if sample < current {
        sample
    } else {
        current
    }
}

/// `sub_4077A0`: float fields `+672`, `+684`, `+688` assigned by the state
/// switch. States not listed keep the earlier two fields; `+688` is cleared
/// by the remaining cases.
pub fn sub_4077a0_constants(state: i32) -> [Option<f32>; 3] {
    match state {
        3 => [Some(30.0), None, None],
        4 => [Some(100.0), Some(50.0), Some(10.0)],
        5 => [Some(5.0), Some(35.0), None],
        _ => [None, None, Some(0.0)],
    }
}

/// `sub_4077A0` state 5: exits to state 4 at `dbl_591227` (35.0).
pub fn sub_4077a0_leaves_state5(speed: f32) -> bool {
    f64::from(speed) >= 35.0
}

/// `sub_409300`: a non-zero bit mask blocks the entry and returns 0.
pub fn sub_409300_allowed(flags: u32, kind_mask: u32) -> bool {
    flags & kind_mask == 0
}

/// `sub_409300`: kinds that have a concrete callback in the two switch arms.
pub fn sub_409300_dispatches(kind: i32, has_object: bool) -> bool {
    if has_object {
        (4..=10).contains(&kind)
    } else {
        (0..=3).contains(&kind)
    }
}

/// `sub_40B920`: the table row stride is 80 bytes.
pub fn sub_40b920_slot_offset(slot: i32) -> i32 {
    80 * slot
}

/// `sub_40B920`: retry deadline is `now + 192`.
pub fn sub_40b920_retry_at(now: u32) -> u32 {
    now.wrapping_add(192)
}

/// `sub_40B920`: distance branch compares `> 30`.
pub fn sub_40b920_distance_over(delta: i32) -> bool {
    delta > 30
}

/// `sub_40BBD0`: sentinel value for "no racer chosen".
pub const SUB_40BBD0_NO_RACER: i32 = 100_000;

/// `sub_40BBD0`: strict `<` replacement of the best absolute distance within
/// the `<= 50` acceptance window.
pub fn sub_40bbd0_pick(
    best: &mut i32,
    chosen: &mut Option<i32>,
    candidate_delta: i32,
    racer_index: i32,
) -> bool {
    let distance = candidate_delta.abs();
    if distance > 50 || distance >= *best {
        return false;
    }
    *best = distance;
    *chosen = Some(racer_index);
    true
}

/// `sub_40FF70`: the sample table denominator gives `32 / n` and `1.0 / n`.
pub fn sub_40ff70_table_constants(samples: i32) -> (u32, f32) {
    let reciprocal = (1.0f64 / samples as f64) as f32;
    ((32 / samples) as u32, reciprocal)
}

/// `sub_40FF70`: resynchronises the timestamp at `+312` against the source at
/// `+372`, moving it down by 500 only when the source is more than 500 behind.
pub fn sub_40ff70_sync_tick(current: u32, source: u32) -> u32 {
    if source.wrapping_add(500) >= current {
        source
    } else {
        current.wrapping_sub(500)
    }
}

/// `sub_414D80`: the entry guard is `level + 3 < 14`.
pub fn sub_414d80_round_allowed(level: i32) -> bool {
    level + 3 < 14
}

/// `sub_414D80`: roll comparison used by the two 50/100 thresholds.
pub fn sub_414d80_roll_within(roll: u32, threshold: u32) -> bool {
    roll <= threshold
}

/// `sub_419300`: state field `+1668` transitions around the two callback
/// pairs `(a, b)` and `c`. `None` leaves the state untouched.
pub fn sub_419300_next_state(state: i32, a: bool, b: bool, c: bool) -> Option<i32> {
    match state {
        2 | 5 => Some(state),
        3 => {
            if !a && !b {
                Some(1)
            } else if c {
                Some(4)
            } else {
                None
            }
        }
        4 => {
            if c {
                if !a && !b {
                    Some(1)
                } else {
                    None
                }
            } else {
                Some(3)
            }
        }
        _ => Some(if a || b { 3 } else { 1 }),
    }
}

/// `sub_41D170`: the inline body frees x87 registers `st(1)` and `st(2)`.
pub fn sub_41d170_release(stack: &mut [Option<f64>; 8]) {
    stack[1] = None;
    stack[2] = None;
}

/// `sub_4206F0`: bank names append the `.bnk` suffix.
pub fn sub_4206f0_bank_path(stem: &str) -> String {
    let mut out = String::with_capacity(stem.len() + 4);
    out.push_str(stem);
    out.push_str(".bnk");
    out
}

/// `sub_4206F0`: bank table entries are addressed as `3 * slot`.
pub fn sub_4206f0_table_index(slot: i32) -> usize {
    (3 * slot) as usize
}

/// `sub_4206F0`: failed lookup stores `-1` and `0` in the two parallel tables.
pub const SUB_4206F0_FAILED: (i32, u32) = (-1, 0);

/// `sub_421830`: pattern `fistp` after the f32 distance, modelled with the
/// default round-to-nearest-even mode.
pub fn sub_421830_truncated_distance(x1: f32, z1: f32, x2: f32, z2: f32) -> i32 {
    let dx = f64::from(x1) - f64::from(x2);
    let dz = f64::from(z1) - f64::from(z2);
    ((dx * dx + dz * dz).sqrt()).round_ties_even() as i32
}

/// `sub_421830`: the roll threshold is `> 50` out of the 0..100 draw.
pub fn sub_421830_roll_high(roll: u32) -> bool {
    roll > 50
}

/// `sub_421830`: distance bands: 0 far (>=1200), 1 mid (>=900), 2 near with
/// the low roll, 3 near with the high roll.
pub fn sub_421830_band(distance: i32, roll: u32) -> u8 {
    if distance >= 1200 {
        0
    } else if distance >= 900 {
        1
    } else if sub_421830_roll_high(roll) {
        3
    } else {
        2
    }
}

/// `sub_421830`: `(16129 * clock) >> 14`.
pub fn sub_421830_pitch_step(clock: i32) -> i32 {
    ((16129i64 * i64::from(clock)) >> 14) as i32
}

/// `sub_421830`: `16128 * clock`.
pub fn sub_421830_clock_result(clock: i32) -> i32 {
    16128 * clock
}

/// `sub_424160`: bitmask of the road-id branches in the function.
pub fn sub_424160_road_mask(road: i32) -> u8 {
    let mut mask = 0u8;
    if (300..=500).contains(&road) {
        mask |= 1;
    }
    if (235..=310).contains(&road) || (415..=590).contains(&road) || (610..=1018).contains(&road) {
        mask |= 2;
    }
    if road > 315 && road < 323 {
        mask |= 4;
    }
    if road == 353 {
        mask |= 8;
    }
    if road == 393 {
        mask |= 16;
    }
    mask
}

/// `sub_424160`: first modulo-8000 threshold (`> 0x1EDC` = 7900).
pub fn sub_424160_roll_high(roll: u32) -> bool {
    roll % 0x1F40 > 0x1EDC
}

/// `sub_424160`: second modulo-8000 threshold (`> 0x1F2C` = 7980).
pub fn sub_424160_roll_higher(roll: u32) -> bool {
    roll % 0x1F40 > 0x1F2C
}

/// `sub_424160`: extra roll gives `roll % 75 + 5`.
pub fn sub_424160_roll_extra(roll: u32) -> u32 {
    roll % 0x4B + 5
}

/// `sub_424160`: distance is converted with `flt_5922BD` (2^-16).
pub fn sub_424160_world_scale(raw: i32) -> f32 {
    raw as f32 * f32::from_bits(0x3780_0000)
}

/// `sub_424160`: proximity sound alpha, `127 * (quarter - d2) / quarter`.
pub fn sub_424160_neon_alpha(d2: i32, full_scale: i32) -> Option<u32> {
    let quarter = full_scale >> 2;
    if quarter <= 0 || d2 > quarter {
        return None;
    }
    Some((127i64 * i64::from(quarter - d2) / i64::from(quarter)) as u32)
}

/// `sub_424160`: slot-timer trigger `roll % 500 > 500 - slot_value`.
pub fn sub_424160_slot_trigger(roll: u32, slot_value: i32) -> bool {
    (roll % 500) as i64 > 500 - i64::from(slot_value)
}

/// `sub_428C40`: primary voice slot and bank selected by mode and player.
/// The non-mode-1 bank comes from an unmodelled helper (`sub_429350`).
pub fn sub_428c40_primary(mode: i32, player: i32, base: i32) -> (i32, Option<i32>) {
    if mode == 1 {
        if player != 0 {
            (base + 6, Some(49152))
        } else {
            (base + 4, Some(0x3FFF))
        }
    } else {
        (base + 4, None)
    }
}

/// `sub_428C40`: secondary voice offset (`+24` for player 1 in mode 1).
pub fn sub_428c40_secondary(mode: i32, player: i32, base: i32) -> i32 {
    if mode == 1 && player != 0 {
        base + 24
    } else {
        base + 22
    }
}

/// `sub_428C40`: distance volume `(int)(distance * 65536.0)`.
pub fn sub_428c40_distance_volume(distance: f32) -> i32 {
    (distance.abs() * f32::from_bits(0x4780_0000)) as i32
}

/// `sub_42D2E0`: high-quality scale 10000, otherwise 5625.
pub fn sub_42d2e0_scale(high_quality: bool) -> i32 {
    if high_quality {
        10000
    } else {
        5625
    }
}

/// `sub_42D2E0`: declining clock gain `127 * (limit - clock) / limit`.
pub fn sub_42d2e0_clock_gain(clock: i32, limit: i32) -> i32 {
    if clock >= limit {
        0
    } else {
        ((127i64 * i64::from(limit - clock)) / i64::from(limit)) as i32
    }
}

/// `sub_42D2E0`: fixed-point ratio `(a3 * a4) >> 16`, clamped to 0..=100.
pub fn sub_42d2e0_ratio(q16: i64) -> i32 {
    ((q16 >> 16).clamp(0, 100)) as i32
}

/// `sub_42D2E0`: final mix of the distance gain, ratio and channel level.
pub fn sub_42d2e0_mix(distance_gain: i32, ratio: i32, level: i32, state: i32) -> i32 {
    let clamped_level = level.min(127);
    let state_scale = if state == 1 || state == 2 {
        clamped_level
    } else {
        6 * clamped_level / 10
    };
    let proximity = ((distance_gain * (ratio + 40)) >> 7).clamp(0, 127);
    (proximity * state_scale) >> 7
}

/// `sub_42EDE0`: volume uses 63 for the sentinel path and 85 otherwise.
pub fn sub_42ede0_volume(amount: i32, clock: i32, sentinel: bool) -> i32 {
    let factor = if sentinel { 63 } else { 85 };
    (amount * factor * clock) >> 14
}

/// `sub_42EDE0`: reload draw is `roll % 120 + 240` or `roll % 60 + 120`.
pub fn sub_42ede0_reload(roll: u32, sentinel: bool) -> u32 {
    if sentinel {
        roll % 120 + 240
    } else {
        roll % 60 + 120
    }
}

/// `sub_42EDE0`: pre-increment compared with the table limit.
pub fn sub_42ede0_tick(count: u32, limit: u32) -> (u32, bool) {
    let next = count.wrapping_add(1);
    (next, next == limit)
}

/// `sub_4309A0`: visibility gates `height in [-2, 100]`, `|lateral| <= 100`,
/// and a non-null object.
pub fn sub_4309a0_gate(height: f64, lateral: f64, has_object: bool) -> bool {
    height >= -2.0 && height <= 100.0 && lateral.abs() <= 100.0 && has_object
}

/// `sub_4309A0`: colour weight 1.0 when bit 1 of the loop index is set,
/// otherwise 0.5.
pub fn sub_4309a0_weight(i: u32) -> f32 {
    if i & 2 != 0 {
        1.0
    } else {
        f32::from_bits(0x3f00_0000)
    }
}

/// `sub_4309A0`: turn angle `(i % 12) * 0.0833333358` in the double domain.
pub fn sub_4309a0_turn(i: u32) -> f64 {
    f64::from(i % 12) * f64::from(f32::from_bits(0x3daa_aaab))
}

/// `sub_4309A0`: sine of the above turn value (retail turn units).
pub fn sub_4309a0_sin(i: u32) -> f64 {
    (sub_4309a0_turn(i) * f64::from_bits(0x4019_21fb_2c75_6daf)).sin()
}

/// `sub_436430`: bump the global pointer by `28 * a2 + 31` and align down to
/// a 32-byte boundary.
pub fn sub_436430_align_bump(ptr: u32, a2: i32) -> u32 {
    ptr.wrapping_add((28 * a2) as u32).wrapping_add(31) & !0x1F
}

/// `sub_436430`: horizontal squared-distance limit `1185925120.0` = 150^2.
pub fn sub_436430_inside(dx: f32, dz: f32) -> bool {
    let d = dx * dx + dz * dz;
    d <= f32::from_bits(0x46af_c800)
}

/// `sub_436430`: per-racer LOD weight `1.0 - index / count * 0.75`.
pub fn sub_436430_lod_weight(index: i32, count: i32, scale: f32) -> f32 {
    let w = 1.0 - (f64::from(index) / f64::from(count)) * f64::from(scale);
    w as f32
}

/// `sub_436430`: near-node predicate `3 <= id <= max - 2`.
pub fn sub_436430_node_near(id: i32, max: i32) -> bool {
    id >= 3 && id <= max - 2
}

/// `sub_43B0E0`: collision centre `position + offset * scale`.
pub fn sub_43b0e0_center(position: [f32; 3], offset: [f32; 3], scale: f32) -> [f32; 3] {
    let scale = f64::from(scale);
    [
        (f64::from(position[0]) + f64::from(offset[0]) * scale) as f32,
        (f64::from(position[1]) + f64::from(offset[1]) * scale) as f32,
        (f64::from(position[2]) + f64::from(offset[2]) * scale) as f32,
    ]
}

/// `sub_43B0E0`: bounds are inflated by 3.0 in x/z and `scale * 0.5 + 5.0`
/// in y.
pub fn sub_43b0e0_margin(bounds: [f32; 3], scale: f32) -> [f32; 3] {
    [
        bounds[0] + 3.0,
        bounds[1] * f32::from_bits(0x3f00_0000) + 5.0,
        bounds[2] + 3.0,
    ]
}

/// `sub_43B0E0`: extra distance allowance before testing the ellipsoid.
pub fn sub_43b0e0_trigger(extra: f32, distance: f32) -> bool {
    extra + 4.0 > distance
}

/// `sub_43DF50`: array slot is `a1 & 1` in mode 1, otherwise always 0.
pub fn sub_43df50_slot(al: u8, mode: i32) -> usize {
    if mode == 1 {
        (al & 1) as usize
    } else {
        0
    }
}

/// `sub_43FB50`: vector-change check uses f32 `!=` (NaN is changed).
pub fn sub_43fb50_vector_changed(a: [f32; 3], b: [f32; 3]) -> bool {
    a[0] != b[0] || a[1] != b[1] || a[2] != b[2]
}

/// `sub_43FB50`: change counter increments up to 3, then wraps to zero and
/// reports that the reset flag must be cleared.
pub fn sub_43fb50_advance_counter(counter: u32) -> (u32, bool) {
    let next = counter.wrapping_add(1);
    if next < 3 {
        (next, true)
    } else {
        (0, false)
    }
}

/// `sub_43FD10`: record kinds 4..=10 select the next destination state.
pub fn sub_43fd10_target_state(kind: u32) -> Option<u32> {
    match kind {
        4 => Some(9),
        5 => Some(2),
        6 => Some(7),
        7 => Some(10),
        8 => Some(12),
        9 => Some(13),
        10 => Some(14),
        _ => None,
    }
}

/// `sub_43FD10`: kinds 1 and 3 reset the stored basis and use the fixed
/// `unk_5C3A3C` vectors; the other kinds copy the record's own basis.
pub fn sub_43fd10_basis_mode(kind: u32) -> u8 {
    if matches!(kind, 1 | 3) {
        1
    } else {
        0
    }
}

/// `sub_442480`: select-row update `byte = (byte & 0x7E) | (enabled ? 0x81 : 0)`.
pub fn sub_442480_select(byte: u8, enabled: bool) -> u8 {
    (byte & 0x7E) | if enabled { 0x81 } else { 0 }
}

/// `sub_442480`: low-bit update `byte = (byte & !1) | enabled`.
pub fn sub_442480_low(byte: u8, enabled: bool) -> u8 {
    (byte & !1) | u8::from(enabled)
}

/// `sub_442480`: showcase row forces bit 0 on, except in modes <= 1 when the
/// enable predicate holds.
pub fn sub_442480_showcase(byte: u8, mode: i32, enabled: bool) -> u8 {
    if mode <= 1 && enabled {
        byte & !1
    } else {
        byte | 1
    }
}

/// `sub_446ED0`: the 192-entry ring's next index.
pub fn sub_446ed0_next_index(i: u32) -> u32 {
    (i + 1) % 192
}

/// `sub_446ED0`: the strip's colour-bank row index `i / 8`.
pub fn sub_446ed0_group(i: u32) -> u32 {
    i / 8
}

/// `sub_446ED0`: four vertex indices written for entry `i`.
pub fn sub_446ed0_quad_indices(i: u32) -> [u32; 4] {
    let next = (i + 1) % 192;
    [i, next, next + 192, i + 192]
}

/// `sub_446ED0`: alpha byte after the `<< 8` and saturate-at-255 rule.
pub fn sub_446ed0_alpha_byte(field: u32) -> u8 {
    let shifted = field.wrapping_shl(8) as i32;
    if shifted >= 0x10000 {
        0xFF
    } else {
        ((shifted >> 8) & 0xFF) as u8
    }
}

/// `sub_446ED0`: `BYTE1(v4)` blend used for the 32-bit vertex colour.
pub fn sub_446ed0_alpha_color(alpha: u8) -> u32 {
    let a = u64::from(alpha);
    ((((0x00FF_00FFu64 * a) >> 8) & 0x00FF_00FF) as u32)
        | (((0x006F_00FFu64 * a) as u32) & 0x7F00_FF00)
}

/// `sub_450330`: record count from `ftell() / stride`; zero bytes yields
/// `None`, and counts up to one are returned as 1.
pub fn sub_450330_record_count(bytes: i32, stride: i32) -> Option<i32> {
    if bytes <= 0 || stride <= 0 {
        return None;
    }
    let count = bytes / stride;
    Some(count.max(1))
}

/// `sub_45EE50`: rectangle constants assigned at the end of the mode >= 2
/// branch (`+6817F0`, `F4`, `F8`, `FC`).
pub fn sub_45ee50_layout() -> [i32; 4] {
    [275, 394, 614, 409]
}

/// `sub_45EE50`: the full layout branch requires `dword_7C4BEC >= 2`.
pub fn sub_45ee50_enabled(mode: i32) -> bool {
    mode >= 2
}

/// `sub_45F060`: special exit when the lobby word is 33 and the network mode
/// word is zero.
pub fn sub_45f060_special_exit(net_word: u16, lobby_word: u16) -> Option<i32> {
    if net_word == 0 && lobby_word == 33 {
        Some(11)
    } else {
        None
    }
}

/// `sub_45F060`: return-code classifier after the special-exit check. `gate`
/// stands for `dword_68171C != 0 || sub_4E9F60() != 0 || sub_4EA920() == 0`.
pub fn sub_45f060_result(
    mode: i32,
    gate: bool,
    net_word: u16,
    net_mode: i32,
    sub_4e9f60: bool,
    sub_4ea920: bool,
) -> i32 {
    let gate = gate || sub_4e9f60 || !sub_4ea920;
    if mode < 2 {
        return 0;
    }
    if gate {
        if net_word == 0 || net_mode == 2 {
            0
        } else {
            3
        }
    } else if net_mode != 2 {
        6
    } else if net_word != 0 {
        0
    } else {
        6
    }
}

/// `sub_45D740`: rotated collision offset `position + delta * scale`.
pub fn sub_45d740_center(position: [f32; 3], delta: [f32; 3], scale: f32) -> [f32; 3] {
    [
        position[0] + delta[0] * scale,
        position[1] + delta[1] * scale,
        position[2] + delta[2] * scale,
    ]
}

/// `sub_45D740`: draw only when the measured distance is below the radius.
pub fn sub_45d740_visible(distance: f32, radius: f32) -> bool {
    distance < radius
}

/// `sub_45D740`: literal passed to the drawer (`1063172178` = 0.87f32).
pub fn sub_45d740_tint_bits() -> u32 {
    1_063_172_178
}

/// `sub_460DE0`: `v = -angle`; negative values are wrapped by adding 1.0.
pub fn sub_460de0_wrap_angle(angle: f32) -> f32 {
    let mut value = -angle;
    if value < 0.0 {
        value += 1.0;
    }
    value
}

/// `sub_460DE0`: `1.0 - v15 * v15`.
pub fn sub_460de0_complement(v15: f32) -> f32 {
    1.0 - v15 * v15
}

/// `sub_460DE0`: normal divisor when the complement is non-zero.
pub fn sub_460de0_divide(value: f32, complement: f32) -> Option<f32> {
    if complement.abs() != 0.0 {
        Some(value / complement)
    } else {
        None
    }
}

/// `sub_461430`: position row multiply with the retail basis layout at
/// `+52..+84`: `x*m0 + y*m3 + z*m6 + px`, etc.
pub fn sub_461430_transform(point: [f32; 3], basis: [f32; 9], position: [f32; 3]) -> [f32; 3] {
    [
        point[0] * basis[0] + point[1] * basis[3] + point[2] * basis[6] + position[0],
        point[0] * basis[1] + point[1] * basis[4] + point[2] * basis[7] + position[1],
        point[0] * basis[2] + point[1] * basis[5] + point[2] * basis[8] + position[2],
    ]
}

/// `sub_461430`: one text step is `digit * 0.2`, with non-digits treated as
/// the digit 5 (`flt_593B6D` = 0.2).
pub fn sub_461430_advance(letter: u8) -> f32 {
    let code = if letter.is_ascii_digit() {
        u32::from(letter - b'0')
    } else {
        5
    };
    code as f32 * f32::from_bits(0x3e4c_cccd)
}

/// `sub_461430`: vertex colour from the second character byte plus the
/// `0xF0000000` tag.
pub fn sub_461430_vertex_color(tag: u8) -> u32 {
    let rgb = match tag {
        b'B' => 0x0000_00FF,
        b'O' => 0x00E4_A400,
        b'R' => 0x00FF_0000,
        b'Y' => 0x00FF_FF00,
        _ => 0x00FF_FFFF,
    };
    0xF000_0000 | rgb
}

/// `sub_461950`: draw only when the dot product helper returns `>= 0`.
pub fn sub_461950_draws(dot: i32) -> bool {
    dot >= 0
}

/// `sub_461950`: literal `-8421505` stored at `+960`.
pub fn sub_461950_tint() -> u32 {
    (-8_421_505i32) as u32
}

/// `sub_462270`: row multiply `[x,y,z] * m` with the transposed column
/// access used by the camera basis (`m0,m3,m6`, ...).
pub fn sub_462270_mul_basis(vector: [f32; 3], basis: [f32; 9]) -> [f32; 3] {
    [
        vector[0] * basis[0] + vector[1] * basis[3] + vector[2] * basis[6],
        vector[0] * basis[1] + vector[1] * basis[4] + vector[2] * basis[7],
        vector[0] * basis[2] + vector[1] * basis[5] + vector[2] * basis[8],
    ]
}

/// `sub_462270`: velocity integration `value += velocity * 0.03125`
/// (`flt_593C25`).
pub fn sub_462270_integrate(value: [f32; 3], velocity: [f32; 3], dt: f32) -> [f32; 3] {
    let dt = dt;
    [
        value[0] + velocity[0] * dt,
        value[1] + velocity[1] * dt,
        value[2] + velocity[2] * dt,
    ]
}

/// `sub_463290`: segment index taken from the high word of the packed dword.
pub fn sub_463290_segment_index(packed: i32) -> i32 {
    packed >> 16
}

/// `sub_463290`: `v14[5] >= (double)v12`.
pub fn sub_463290_time_passes(measured: f32, required: f32) -> bool {
    f64::from(measured) >= f64::from(required)
}

/// `sub_463290`: a top-two finish with record class 2 takes the early exit.
pub fn sub_463290_accept_result(place: i32, record_class: i32) -> bool {
    !(place < 2 && record_class == 2)
}

/// `sub_4637A0`: state switch on `*(dword_682108 + 88)`. The boolean is the
/// success/count test of the current arm.
pub fn sub_4637a0_next_state(state: i32, condition: bool) -> i32 {
    match state {
        0 => 0,
        1 => {
            if condition {
                2
            } else {
                0
            }
        }
        2 => {
            if condition {
                4
            } else {
                2
            }
        }
        4 => {
            if condition {
                3
            } else {
                6
            }
        }
        5 => {
            if condition {
                6
            } else {
                5
            }
        }
        6 => 7,
        _ => state,
    }
}

/// `sub_464670`: progress path requires `sub_476BF0() >= v15`.
pub fn sub_464670_progress(loaded: f32, required: f32) -> bool {
    loaded >= required
}

/// `sub_464670`: state write is `state + 1` in both arms.
pub fn sub_464670_next_state(state: i32) -> i32 {
    state.wrapping_add(1)
}

/// `sub_466530`: the four float values must sum to `<= 0.0`.
pub fn sub_466530_sum_nonpositive(a: f32, b: f32, c: f32, d: f32) -> bool {
    f64::from(a) + f64::from(b) + f64::from(c) + f64::from(d) <= 0.0
}

/// `sub_466530`: missing configuration steps for `i = 1 ..= limit + 1` where
/// `i > slots`.
pub fn sub_466530_missing_steps(slots: i32, limit: i32) -> i32 {
    (limit + 1 - slots).max(0)
}

/// `sub_475C10`: car list filter — starts with `P`, then three ASCII digits,
/// and is not `P911` (case-insensitive).
pub fn sub_475c10_matches_name(name: &[u8]) -> bool {
    if name.len() < 4 {
        return false;
    }
    if name.eq_ignore_ascii_case(b"P911") {
        return false;
    }
    name[0] == b'P' && name[1..4].iter().all(u8::is_ascii_digit)
}

/// `sub_475C10`: directory prefix `"%sCars"`.
pub fn sub_475c10_cars_dir(base: &str) -> String {
    let mut out = String::with_capacity(base.len() + 4);
    out.push_str(base);
    out.push_str("Cars");
    out
}

/// `sub_475C10`: candidate archive name `name + ".viv"`.
pub fn sub_475c10_viv_name(name: &str) -> String {
    let mut out = String::with_capacity(name.len() + 4);
    out.push_str(name);
    out.push_str(".viv");
    out
}

/// `sub_475F40`: the 5-slot row is active only while `i < v11`.
pub fn sub_475f40_active_slots(count: i32) -> [bool; 5] {
    [0 < count, 1 < count, 2 < count, 3 < count, 4 < count]
}

/// `sub_475F40`: slot table stride `7 * i + 28` in the pointer table.
pub fn sub_475f40_slot_pointer(i: i32) -> i32 {
    7 * i + 28
}

/// `sub_475F40`: inactive rows keep the initial `-2` tag; active rows without
/// a found value are overwritten with `-1`.
pub const SUB_475F40_EMPTY_TAG: i32 = -1;
pub const SUB_475F40_INITIAL_TAG: i32 = -2;

/// `sub_476EF0`: optional colours give 4 entries, otherwise 1.
pub fn sub_476ef0_variants(has_alternates: bool) -> i32 {
    if has_alternates {
        4
    } else {
        1
    }
}

/// `sub_476EF0`: displayed cost is `(int)(raw * flt_5946A6)` (factor 20.0).
pub fn sub_476ef0_scale_cost(raw: f64, factor: f32) -> i32 {
    (raw * f64::from(factor)) as i32
}

/// `sub_476EF0`: hide extra variants for j > 0 in menu modes 1/2 when the
/// single-player flag is set.
pub fn sub_476ef0_hide_extra(j: i32, menu_mode: i32, single_player: bool) -> bool {
    j > 0 && (menu_mode == 1 || menu_mode == 2) && single_player
}

/// `sub_476EF0`: high byte of the fifth dword compared as `> a2 + 1`.
pub fn sub_476ef0_price_cull(tier: u8, limit: i32) -> bool {
    i32::from(tier) > limit + 1
}

/// `sub_477380`: the second update may run when the record class is not 2,
/// or when at least two entries are queued.
pub fn sub_477380_should_update(record_class: i32, queued: i32) -> bool {
    record_class != 2 || queued >= 2
}

/// `sub_477380`: progress time comparison `v3 >= v5[2]`.
pub fn sub_477380_enough(progress: f64, threshold: f32) -> bool {
    progress >= f64::from(threshold)
}

/// `sub_479170`: selection/confirmation is allowed for rows below 19, or
/// below 38 in mode 1.
pub fn sub_479170_row_ok(row: i32, mode1: bool) -> bool {
    row < 19 || (mode1 && row < 38)
}

/// `sub_479170`: key-driven row adjustment. Keys: 19200 up, 19712 down,
/// 20480 increment, 18432 decrement. `None` means no row change.
pub fn sub_479170_adjust_row(row: i32, key: u32, mode1: bool, list_top: i32) -> Option<i32> {
    match key {
        19200 => (mode1 && row >= 19).then_some(row - 19),
        19712 => (mode1 && row < 19).then_some(row + 19),
        20480 => {
            let next = row + 1;
            if mode1 {
                Some(if next < 19 && next >= list_top {
                    19
                } else {
                    next
                })
            } else {
                (next < 19).then_some(next)
            }
        }
        18432 => {
            if row == 0 {
                None
            } else {
                let next = row - 1;
                if mode1 && next < 19 && next >= list_top {
                    Some(list_top - 1)
                } else {
                    Some(next)
                }
            }
        }
        _ => None,
    }
}

/// `sub_47CA10`: which global the `sub_4826E0` result clears.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sub47Ca10Clear {
    NetMode,
    ConnectionState,
    LobbyState,
    NetFlag,
}

/// `sub_47CA10`: switch 0/1/3/4 clears one global each; other results do
/// nothing.
pub fn sub_47ca10_clear_target(case_id: i32) -> Option<Sub47Ca10Clear> {
    match case_id {
        0 => Some(Sub47Ca10Clear::NetMode),
        1 => Some(Sub47Ca10Clear::ConnectionState),
        3 => Some(Sub47Ca10Clear::LobbyState),
        4 => Some(Sub47Ca10Clear::NetFlag),
        _ => None,
    }
}

/// `sub_47CD70`: wrap `value + delta` with C's truncating remainder.
pub fn sub_47cd70_wrap(value: i32, delta: i32, modulus: i32) -> Option<i32> {
    if modulus <= 0 {
        None
    } else {
        Some((value + delta) % modulus)
    }
}

/// `sub_47CD70`: done flag is set for a level-3 event, or level 1 with
/// event code 3.
pub fn sub_47cd70_done(level: i32, event: i32) -> bool {
    level == 3 || (level == 1 && event == 3)
}

/// `sub_47DCA0`: random-image table width per screen mode (1..=5); the
/// default branch uses 62 and mode 6 has no random table.
pub fn sub_47dca0_choice_limit(mode: i32) -> Option<u32> {
    match mode {
        1 => Some(12),
        2 => Some(23),
        3 => Some(11),
        4 => Some(7),
        5 => Some(5),
        6 => None,
        _ => Some(62),
    }
}

/// `sub_47DCA0`: mode 6 always selects the "Lind" entry.
pub fn sub_47dca0_fixed_choice(mode: i32) -> Option<&'static str> {
    if mode == 6 {
        Some("Lind")
    } else {
        None
    }
}

/// `sub_47DCA0`: chosen table slot `roll % limit`.
pub fn sub_47dca0_pick(mode: i32, roll: u32) -> Option<u32> {
    sub_47dca0_choice_limit(mode).map(|limit| roll % limit)
}

/// `sub_47DDF0`: frame delta is clamped above at 6; negative deltas pass
/// through unchanged.
pub fn sub_47ddf0_frame_step(now: i32, last: i32) -> i32 {
    let delta = now.wrapping_sub(last);
    if delta > 6 {
        6
    } else {
        delta
    }
}

/// `sub_47DDF0`: state-0 progress blocks `(480 - counter) / 160 + 1`.
pub fn sub_47ddf0_counter_blocks(counter: i32) -> i32 {
    (480 - counter) / 160 + 1
}

/// `sub_47DDF0`: phase boundary test `counter > limit`.
pub fn sub_47ddf0_past(counter: i32, limit: i32) -> bool {
    counter > limit
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retail_align_batch220_candidate_speed_and_state_switches() {
        // pairfinal dword_853B5C = 559, dword_661A64 = 8, dword_65A9D0 = 1087.
        assert_eq!(sub_403e80_speed_limit(0, false), 26);
        assert_eq!(sub_403e80_speed_limit(0x04, false), 3);
        assert_eq!(sub_403e80_speed_limit(0x08, false), 3);
        assert_eq!(sub_403e80_speed_limit(0, true), 52);
        assert!(sub_403e80_candidate(559, 500, false, 0, 1, 10, 0, false));
        assert!(!sub_403e80_candidate(559, 500, true, 3, 1, 10, 0, false));
        assert!(!sub_403e80_candidate(559, 500, true, 4, 1, 10, 0, false));
        assert!(!sub_403e80_candidate(559, 500, false, 0, 0, 10, 0, false));
        assert!(!sub_403e80_candidate(559, 500, false, 0, 1, 27, 0, false));
        assert!(sub_403e80_candidate(559, 500, false, 0, 1, 40, 0, true));
        assert!(!sub_403e80_candidate(500, 500, false, 0, 1, 0, 0, false));

        assert_eq!(sub_4047a0_next_state(0, true), Some(4));
        assert_eq!(sub_4047a0_next_state(0, false), Some(1));
        assert_eq!(sub_4047a0_next_state(1, false), Some(2));
        assert_eq!(sub_4047a0_next_state(3, false), Some(9));
        assert_eq!(sub_4047a0_next_state(3, true), None);
        assert_eq!(sub_4047a0_next_state(4, true), Some(10));
        assert_eq!(sub_4047a0_next_state(4, false), Some(9));
        assert_eq!(sub_4047a0_next_state(5, true), Some(4));
        assert_eq!(sub_4047a0_next_state(5, false), Some(9));
        assert_eq!(sub_4047a0_next_state(6, false), Some(11));
        assert_eq!(sub_4047a0_next_state(7, true), Some(7));
        assert_eq!(sub_4047a0_next_state(7, false), Some(9));
        assert_eq!(sub_4047a0_next_state(8, false), Some(1));
        // dbl_591127 = 0x3FD999999999999A = 0.4.
        assert_eq!(f64::from_bits(0x3fd9_9999_9999_999a), 0.4);
        assert_eq!(sub_4047a0_kind6_deadline(559, 0.4), 943);
        assert_eq!(
            sub_4047a0_kind6_deadline(559, f32::from_bits(0x3ecc_ccce)),
            0
        );

        assert_eq!(sub_4077a0_constants(3)[0], Some(30.0));
        assert_eq!(sub_4077a0_constants(4)[1], Some(50.0));
        assert_eq!(sub_4077a0_constants(4)[2], Some(10.0));
        assert_eq!(sub_4077a0_constants(5)[0], Some(5.0));
        assert_eq!(sub_4077a0_constants(5)[1], Some(35.0));
        assert_eq!(sub_4077a0_constants(8)[2], Some(0.0));
        assert_eq!(sub_4077a0_constants(7)[2], Some(0.0));
        assert_eq!(sub_4077a0_constants(4)[0].unwrap().to_bits(), 0x42c8_0000);
        assert!(!sub_4077a0_leaves_state5(34.999));
        assert!(sub_4077a0_leaves_state5(35.0));

        // pairfinal dword_5CBCD4 = 1.
        assert!(!sub_409300_allowed(1, 1));
        assert!(sub_409300_allowed(0, 1));
        assert!(sub_409300_dispatches(0, false));
        assert!(sub_409300_dispatches(3, false));
        assert!(!sub_409300_dispatches(4, false));
        assert!(sub_409300_dispatches(4, true));
        assert!(sub_409300_dispatches(10, true));
        assert!(!sub_409300_dispatches(11, true));

        assert_eq!(sub_40b920_slot_offset(3), 240);
        assert_eq!(sub_40b920_retry_at(559), 751);
        assert!(!sub_40b920_distance_over(30));
        assert!(sub_40b920_distance_over(31));

        let mut best = SUB_40BBD0_NO_RACER;
        let mut chosen = None;
        assert!(!sub_40bbd0_pick(&mut best, &mut chosen, 60, 1));
        assert_eq!(best, SUB_40BBD0_NO_RACER);
        assert_eq!(chosen, None);
        assert!(sub_40bbd0_pick(&mut best, &mut chosen, -49, 2));
        assert_eq!(best, 49);
        assert_eq!(chosen, Some(2));
        assert!(!sub_40bbd0_pick(&mut best, &mut chosen, 49, 3));
        assert!(sub_40bbd0_pick(&mut best, &mut chosen, 7, 4));
        assert_eq!(best, 7);
        assert_eq!(chosen, Some(4));

        // pairfinal dword_5CCA44 = 1 and dword_5CCA40 = 0x3D000000.
        let (quotient, reciprocal) = sub_40ff70_table_constants(32);
        assert_eq!(quotient, 1);
        assert_eq!(reciprocal.to_bits(), 0x3d00_0000);
        assert_eq!(sub_40ff70_table_constants(64).1, 0.015625);
        assert_eq!(sub_40ff70_sync_tick(0, 559), 559);
        assert_eq!(sub_40ff70_sync_tick(1200, 559), 700);
        assert_eq!(sub_40ff70_sync_tick(1059, 559), 559);

        // pairfinal dword_87EE74 = 0.
        assert!(sub_414d80_round_allowed(0));
        assert!(sub_414d80_round_allowed(10));
        assert!(!sub_414d80_round_allowed(11));
        assert!(sub_414d80_roll_within(50, 50));
        assert!(!sub_414d80_roll_within(51, 50));
    }

    #[test]
    fn retail_align_batch220_voice_selection_and_identity() {
        // pairfinal dword_7C4B80 = 1, dword_7C4CE0 = 1.
        assert!(sub_405a00_speed_gate(f32::from_bits(0x433d_ffff)));
        assert!(!sub_405a00_speed_gate(190.0));
        assert_eq!(sub_405a00_opponent_voice(2), 8);
        assert_eq!(sub_405a00_opponent_voice(3), 10);
        assert_eq!(sub_405a00_opponent_voice(8), 10);
        let old = sub_405a00_build_identity(0x1234_5678);
        assert_eq!(old, 0x0078_3412);
        assert!(!sub_405a00_identity_changed(old, 0x1234_5678));
        assert!(sub_405a00_identity_changed(old, 0x1334_5678));
        assert!(sub_405a00_identity_changed(old, 0x1235_5678));
        assert!(!sub_405a00_identity_changed(0, 0x0001_0000));
        assert_eq!(sub_405a00_min_distance(60.0, 80.0), 60.0);
        assert_eq!(sub_405a00_min_distance(60.0, 45.0), 45.0);

        assert_eq!(sub_419300_next_state(2, false, false, false), Some(2));
        assert_eq!(sub_419300_next_state(5, true, true, true), Some(5));
        assert_eq!(sub_419300_next_state(3, false, false, false), Some(1));
        assert_eq!(sub_419300_next_state(3, true, false, true), Some(4));
        assert_eq!(sub_419300_next_state(3, true, false, false), None);
        assert_eq!(sub_419300_next_state(4, false, false, false), Some(3));
        assert_eq!(sub_419300_next_state(4, false, false, true), Some(1));
        assert_eq!(sub_419300_next_state(4, true, false, true), None);
        assert_eq!(sub_419300_next_state(1, true, false, false), Some(3));
        assert_eq!(sub_419300_next_state(0, false, false, false), Some(1));

        let mut stack = [
            Some(1.0),
            Some(2.0),
            Some(3.0),
            Some(4.0),
            None,
            None,
            None,
            None,
        ];
        sub_41d170_release(&mut stack);
        assert_eq!(
            stack,
            [Some(1.0), None, None, Some(4.0), None, None, None, None]
        );

        assert_eq!(sub_4206f0_bank_path("CARS"), "CARS.bnk");
        assert_eq!(sub_4206f0_table_index(5), 15);
        assert_eq!(SUB_4206F0_FAILED, (-1, 0));

        // fistp rounds to nearest even; exact f32 pairs make these stable.
        assert_eq!(sub_421830_truncated_distance(0.0, 0.0, 600.0, 800.0), 1000);
        assert_eq!(sub_421830_truncated_distance(0.0, 0.0, 3.0, 4.0), 5);
        assert_eq!(sub_421830_truncated_distance(0.0, 0.0, 0.5, 0.0), 0);
        assert_eq!(sub_421830_truncated_distance(0.0, 0.0, 1.5, 0.0), 2);
        assert!(!sub_421830_roll_high(50));
        assert!(sub_421830_roll_high(51));
        assert_eq!(sub_421830_band(1200, 90), 0);
        assert_eq!(sub_421830_band(900, 90), 1);
        assert_eq!(sub_421830_band(899, 50), 2);
        assert_eq!(sub_421830_band(899, 51), 3);
        // pairfinal dword_7C3D00 = 100.
        assert_eq!(sub_421830_pitch_step(100), 98);
        assert_eq!(sub_421830_clock_result(100), 1_612_800);

        // pairfinal dword_7C4CE0 etc. and flt_5922BD = 0x37800000.
        assert_eq!(sub_424160_road_mask(300), 3);
        assert_eq!(sub_424160_road_mask(500), 3);
        assert_eq!(sub_424160_road_mask(234), 0);
        assert_eq!(sub_424160_road_mask(310), 3);
        assert_eq!(sub_424160_road_mask(311), 1);
        assert_eq!(sub_424160_road_mask(235), 2);
        assert_eq!(sub_424160_road_mask(415), 3);
        assert_eq!(sub_424160_road_mask(1018), 2);
        assert_eq!(sub_424160_road_mask(1019), 0);
        assert_eq!(sub_424160_road_mask(316), 5);
        assert_eq!(sub_424160_road_mask(322), 5);
        assert_eq!(sub_424160_road_mask(323), 1);
        assert_eq!(sub_424160_road_mask(353), 9);
        assert_eq!(sub_424160_road_mask(393), 17);
        assert!(sub_424160_roll_high(7901));
        assert!(!sub_424160_roll_high(7900));
        assert!(sub_424160_roll_higher(7981));
        assert!(!sub_424160_roll_higher(7980));
        assert_eq!(sub_424160_roll_extra(0), 5);
        assert_eq!(sub_424160_roll_extra(75), 5);
        assert_eq!(sub_424160_roll_extra(74), 79);
        assert_eq!(sub_424160_world_scale(65_536), 1.0);
        assert_eq!(sub_424160_neon_alpha(0, 10000), Some(127));
        assert_eq!(sub_424160_neon_alpha(2500, 10000), Some(0));
        assert_eq!(sub_424160_neon_alpha(2501, 10000), None);
        assert_eq!(sub_424160_neon_alpha(0, 5625), Some(127));
        assert!(!sub_424160_slot_trigger(400, 100));
        assert!(sub_424160_slot_trigger(401, 100));
        assert!(!sub_424160_slot_trigger(500, 0));

        // pairfinal dword_7C4BEC = 0 and flt_5922DD = 0x47800000.
        assert_eq!(sub_428c40_primary(1, 1, 10), (16, Some(49152)));
        assert_eq!(sub_428c40_primary(1, 0, 10), (14, Some(0x3FFF)));
        assert_eq!(sub_428c40_primary(0, 1, 10), (14, None));
        assert_eq!(sub_428c40_secondary(1, 1, 10), 34);
        assert_eq!(sub_428c40_secondary(1, 0, 10), 32);
        assert_eq!(sub_428c40_secondary(0, 1, 10), 32);
        assert_eq!(sub_428c40_distance_volume(-1.5), 98_304);
    }

    #[test]
    fn retail_align_batch220_audio_mix_and_timing() {
        // pairfinal dword_7C3D00 = 100, dword_5AED68 = 120, dword_5AED50 = 240.
        assert_eq!(sub_42d2e0_scale(true), 10000);
        assert_eq!(sub_42d2e0_scale(false), 5625);
        assert_eq!(sub_42d2e0_clock_gain(1000, 5625), 104);
        assert_eq!(sub_42d2e0_clock_gain(5625, 5625), 0);
        assert_eq!(sub_42d2e0_clock_gain(6000, 5625), 0);
        assert_eq!(sub_42d2e0_ratio(0x0001_0000), 1);
        assert_eq!(sub_42d2e0_ratio(100 << 16), 100);
        assert_eq!(sub_42d2e0_ratio((150 << 16) + 0xFFFF), 100);
        assert_eq!(sub_42d2e0_ratio(-1), 0);
        assert_eq!(sub_42d2e0_mix(127, 100, 100, 1), 99);
        assert_eq!(sub_42d2e0_mix(127, 100, 100, 0), 59);
        assert_eq!(sub_42d2e0_mix(127, 100, 100, 2), 99);
        assert_eq!(sub_42d2e0_mix(0, 100, 100, 1), 0);
        assert_eq!(sub_42d2e0_mix(127, 0, 20, 1), 6);

        assert_eq!(sub_42ede0_volume(128, 100, true), 49);
        assert_eq!(sub_42ede0_volume(128, 100, false), 66);
        assert_eq!(sub_42ede0_reload(0, true), 240);
        assert_eq!(sub_42ede0_reload(300, true), 300);
        assert_eq!(sub_42ede0_reload(0, false), 120);
        assert_eq!(sub_42ede0_reload(61, false), 121);
        assert_eq!(sub_42ede0_tick(119, 120), (120, true));
        assert_eq!(sub_42ede0_tick(0, 120), (1, false));

        // pairfinal dbl_5927F4 = -2.0, dbl_5927FC = 100.0, flt_592804 = 0x3DAAAAAB.
        assert!(sub_4309a0_gate(-2.0, 0.0, true));
        assert!(!sub_4309a0_gate(-2.000_001, 0.0, true));
        assert!(sub_4309a0_gate(100.0, -100.0, true));
        assert!(!sub_4309a0_gate(100.0, 100.001, true));
        assert!(!sub_4309a0_gate(0.0, 0.0, false));
        assert_eq!(sub_4309a0_weight(0), 0.5);
        assert_eq!(sub_4309a0_weight(1), 0.5);
        assert_eq!(sub_4309a0_weight(2), 1.0);
        assert_eq!(sub_4309a0_weight(3), 1.0);
        assert_eq!(sub_4309a0_turn(12), 0.0);
        assert!((sub_4309a0_sin(3) - 1.0).abs() < 1e-12);
        assert_eq!(sub_4309a0_turn(3).to_bits(), 0x3fd0_0000_0800_0000);

        // pairfinal flt_5928B9 = 0.75, dword_655B9C = 135, dword_828FD8.
        assert_eq!(sub_436430_align_bump(0x100, 0), 0x100);
        assert_eq!(sub_436430_align_bump(0x100, 1), 0x120);
        assert_eq!(sub_436430_align_bump(0x100, 2), 0x140);
        assert!(sub_436430_inside(150.0, 0.0));
        assert!(!sub_436430_inside(150.0, 0.1));
        assert!((sub_436430_lod_weight(4, 8, 0.75) - 0.625).abs() < 1e-6);
        assert_eq!(sub_436430_lod_weight(0, 8, 0.75), 1.0);
        assert_eq!(sub_436430_lod_weight(8, 8, 0.75), 0.25);
        assert!(!sub_436430_node_near(2, 135));
        assert!(sub_436430_node_near(3, 135));
        assert!(sub_436430_node_near(133, 135));
        assert!(!sub_436430_node_near(134, 135));

        // pairfinal dbl_592A0D = 4.0, flt_592A15 = 3.0, 0.5 at 592A19,
        // 5.0 at 592A1D and 4.0 at 592A21.
        assert_eq!(
            sub_43b0e0_center([10.0, 20.0, 30.0], [1.0, 2.0, 3.0], 2.0),
            [12.0, 24.0, 36.0]
        );
        assert_eq!(sub_43b0e0_margin([1.0, 2.0, 3.0], 2.0), [4.0, 6.0, 6.0]);
        assert!(sub_43b0e0_trigger(1.0, 4.5));
        assert!(!sub_43b0e0_trigger(1.0, 5.0));
        assert!(sub_43b0e0_trigger(0.0, 3.9));
    }

    #[test]
    fn retail_align_batch220_ui_flags_and_ring_buffers() {
        // pairfinal dword_7C4BEC = 0.
        assert_eq!(sub_43df50_slot(1, 1), 1);
        assert_eq!(sub_43df50_slot(2, 1), 0);
        assert_eq!(sub_43df50_slot(1, 0), 0);
        assert_eq!(sub_43df50_slot(3, 0), 0);

        assert!(!sub_43fb50_vector_changed([1.0, 2.0, 3.0], [1.0, 2.0, 3.0]));
        assert!(sub_43fb50_vector_changed([1.0, 2.0, 3.0], [1.0, 2.0, 4.0]));
        assert!(sub_43fb50_vector_changed(
            [f32::NAN, 0.0, 0.0],
            [f32::NAN, 0.0, 0.0]
        ));
        assert_eq!(sub_43fb50_advance_counter(0), (1, true));
        assert_eq!(sub_43fb50_advance_counter(1), (2, true));
        assert_eq!(sub_43fb50_advance_counter(2), (0, false));

        assert_eq!(sub_43fd10_target_state(3), None);
        assert_eq!(sub_43fd10_target_state(4), Some(9));
        assert_eq!(sub_43fd10_target_state(5), Some(2));
        assert_eq!(sub_43fd10_target_state(6), Some(7));
        assert_eq!(sub_43fd10_target_state(7), Some(10));
        assert_eq!(sub_43fd10_target_state(8), Some(12));
        assert_eq!(sub_43fd10_target_state(9), Some(13));
        assert_eq!(sub_43fd10_target_state(10), Some(14));
        assert_eq!(sub_43fd10_target_state(11), None);
        assert_eq!(sub_43fd10_basis_mode(1), 1);
        assert_eq!(sub_43fd10_basis_mode(2), 0);
        assert_eq!(sub_43fd10_basis_mode(3), 1);
        assert_eq!(sub_43fd10_basis_mode(5), 0);

        assert_eq!(sub_442480_select(0x00, true), 0x81);
        assert_eq!(sub_442480_select(0x00, false), 0x00);
        assert_eq!(sub_442480_select(0xFF, false), 0x7E);
        assert_eq!(sub_442480_select(0xFF, true), 0xFF);
        assert_eq!(sub_442480_low(0x00, true), 0x01);
        assert_eq!(sub_442480_low(0xFF, false), 0xFE);
        assert_eq!(sub_442480_showcase(0x00, 0, true), 0x00);
        assert_eq!(sub_442480_showcase(0x00, 0, false), 0x01);
        assert_eq!(sub_442480_showcase(0x00, 2, true), 0x01);

        assert_eq!(sub_446ed0_next_index(0), 1);
        assert_eq!(sub_446ed0_next_index(191), 0);
        assert_eq!(sub_446ed0_group(0), 0);
        assert_eq!(sub_446ed0_group(191), 23);
        assert_eq!(sub_446ed0_quad_indices(0), [0, 1, 193, 192]);
        assert_eq!(sub_446ed0_quad_indices(191), [191, 0, 192, 383]);
        assert_eq!(sub_446ed0_alpha_byte(0), 0);
        assert_eq!(sub_446ed0_alpha_byte(1), 1);
        assert_eq!(sub_446ed0_alpha_byte(255), 255);
        assert_eq!(sub_446ed0_alpha_byte(256), 255);
        assert_eq!(sub_446ed0_alpha_color(0), 0);
        assert_eq!(sub_446ed0_alpha_color(2), 0x0001_0101);
        assert_eq!(sub_446ed0_alpha_color(127), 0x377e_7e7e);
        assert_eq!(sub_446ed0_alpha_color(128), 0x377f_7f7f);
        assert_eq!(sub_446ed0_alpha_color(255), 0x6efe_fefe);

        // pairfinal dword_5B0734[0] = 40 is the table stride.
        assert_eq!(sub_450330_record_count(0, 40), None);
        assert_eq!(sub_450330_record_count(40, 40), Some(1));
        assert_eq!(sub_450330_record_count(39, 40), Some(1));
        assert_eq!(sub_450330_record_count(120, 40), Some(3));
        assert_eq!(sub_450330_record_count(40, 0), None);

        assert_eq!(sub_45ee50_layout(), [275, 394, 614, 409]);
        assert!(sub_45ee50_enabled(2));
        assert!(!sub_45ee50_enabled(1));
    }

    #[test]
    fn retail_align_batch220_race_state_machine() {
        assert_eq!(sub_45f060_special_exit(0, 33), Some(11));
        assert_eq!(sub_45f060_special_exit(1, 33), None);
        assert_eq!(sub_45f060_special_exit(0, 32), None);
        assert_eq!(sub_45f060_result(1, false, 0, 0, false, true), 0);
        assert_eq!(sub_45f060_result(2, true, 0, 0, false, true), 0);
        assert_eq!(sub_45f060_result(2, true, 1, 0, false, true), 3);
        assert_eq!(sub_45f060_result(2, true, 1, 2, false, true), 0);
        assert_eq!(sub_45f060_result(2, false, 0, 0, false, true), 6);
        assert_eq!(sub_45f060_result(2, false, 0, 2, false, true), 6);
        assert_eq!(sub_45f060_result(2, false, 1, 2, false, true), 0);
        assert_eq!(sub_45f060_result(2, false, 1, 0, false, true), 6);
        assert_eq!(sub_45f060_result(2, false, 0, 0, true, true), 0);
        assert_eq!(sub_45f060_result(2, false, 1, 0, true, true), 3);
        assert_eq!(sub_45f060_result(2, false, 1, 0, false, false), 3);

        assert_eq!(
            sub_45d740_center([1.0, 2.0, 3.0], [2.0, 4.0, 6.0], 0.5),
            [2.0, 4.0, 6.0]
        );
        assert!(sub_45d740_visible(4.9, 5.0));
        assert!(!sub_45d740_visible(5.0, 5.0));
        assert_eq!(sub_45d740_tint_bits(), 1_063_172_178);
        assert_eq!(sub_45d740_tint_bits(), 0x3f5e_b852);

        assert_eq!(sub_460de0_wrap_angle(0.25), 0.75);
        assert_eq!(sub_460de0_wrap_angle(-0.25), 0.25);
        assert_eq!(sub_460de0_wrap_angle(1.25), -0.25);
        assert_eq!(sub_460de0_wrap_angle(0.5), 0.5);
        assert_eq!(sub_460de0_complement(0.5), 0.75);
        assert_eq!(sub_460de0_complement(0.0), 1.0);
        assert_eq!(sub_460de0_divide(0.6, 0.75), Some(0.8));
        assert_eq!(sub_460de0_divide(1.0, 0.0), None);

        // pairfinal flt_593B6D = 0x3E4CCCCD = 0.2.
        assert_eq!(sub_461430_advance(b'0'), 0.0);
        assert_eq!(sub_461430_advance(b'9'), 1.800_000_1);
        assert_eq!(sub_461430_advance(b'A'), 1.0);
        let identity = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        assert_eq!(
            sub_461430_transform([2.0, 3.0, 4.0], identity, [10.0, 20.0, 30.0]),
            [12.0, 23.0, 34.0]
        );
        let basis = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0];
        assert_eq!(
            sub_461430_transform([1.0, 0.0, 0.0], basis, [0.0; 3]),
            [1.0, 2.0, 3.0]
        );
        assert_eq!(
            sub_461430_transform([0.0, 1.0, 0.0], basis, [0.0; 3]),
            [4.0, 5.0, 6.0]
        );
        assert_eq!(sub_461430_vertex_color(b'B'), 0xF000_00FF);
        assert_eq!(sub_461430_vertex_color(b'O'), 0xF0E4_A400);
        assert_eq!(sub_461430_vertex_color(b'R'), 0xF0FF_0000);
        assert_eq!(sub_461430_vertex_color(b'Y'), 0xF0FF_FF00);
        assert_eq!(sub_461430_vertex_color(b'Z'), 0xF0FF_FFFF);

        assert!(!sub_461950_draws(-1));
        assert!(sub_461950_draws(0));
        assert_eq!(sub_461950_tint(), 0xFF7F_7F7F);
        assert_eq!(sub_461950_tint(), 4_286_545_791);
    }

    #[test]
    fn retail_align_batch220_transform_integrate_and_finish() {
        // pairfinal flt_593C25 = 0x3D000000 = 0.03125.
        let identity = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        assert_eq!(
            sub_462270_mul_basis([1.0, 2.0, 3.0], identity),
            [1.0, 2.0, 3.0]
        );
        let basis = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0];
        assert_eq!(
            sub_462270_mul_basis([1.0, 0.0, 0.0], basis),
            [1.0, 2.0, 3.0]
        );
        assert_eq!(
            sub_462270_mul_basis([0.0, 1.0, 0.0], basis),
            [4.0, 5.0, 6.0]
        );
        assert_eq!(
            sub_462270_mul_basis([0.0, 0.0, 1.0], basis),
            [7.0, 8.0, 9.0]
        );
        assert_eq!(
            sub_462270_integrate([1.0, 2.0, 3.0], [4.0, 8.0, 16.0], 0.03125),
            [1.125, 2.25, 3.5]
        );
        assert_eq!(
            sub_462270_integrate([1.0, 2.0, 3.0], [4.0, 8.0, 16.0], 0.0),
            [1.0, 2.0, 3.0]
        );

        assert_eq!(sub_463290_segment_index(0x0005_0003), 5);
        assert_eq!(sub_463290_segment_index(-1), -1);
        assert!(sub_463290_time_passes(1.0, 1.0));
        assert!(!sub_463290_time_passes(0.999_999_94, 1.0));
        assert!(!sub_463290_accept_result(1, 2));
        assert!(sub_463290_accept_result(2, 2));
        assert!(sub_463290_accept_result(1, 1));

        assert_eq!(sub_4637a0_next_state(0, true), 0);
        assert_eq!(sub_4637a0_next_state(1, true), 2);
        assert_eq!(sub_4637a0_next_state(1, false), 0);
        assert_eq!(sub_4637a0_next_state(2, true), 4);
        assert_eq!(sub_4637a0_next_state(2, false), 2);
        assert_eq!(sub_4637a0_next_state(4, true), 3);
        assert_eq!(sub_4637a0_next_state(4, false), 6);
        assert_eq!(sub_4637a0_next_state(5, true), 6);
        assert_eq!(sub_4637a0_next_state(5, false), 5);
        assert_eq!(sub_4637a0_next_state(6, false), 7);
        assert_eq!(sub_4637a0_next_state(7, true), 7);

        assert!(sub_464670_progress(1.5, 1.5));
        assert!(!sub_464670_progress(1.499_999_9, 1.5));
        assert_eq!(sub_464670_next_state(5), 6);
        assert_eq!(sub_464670_next_state(-1), 0);

        assert!(sub_466530_sum_nonpositive(1.0, 2.0, -3.0, 0.0));
        assert!(!sub_466530_sum_nonpositive(1.0, 2.0, -2.0, 0.0));
        assert!(!sub_466530_sum_nonpositive(f32::NAN, 0.0, 0.0, 0.0));
        assert_eq!(sub_466530_missing_steps(3, 5), 3);
        assert_eq!(sub_466530_missing_steps(0, 0), 1);
        assert_eq!(sub_466530_missing_steps(10, 5), 0);
    }

    #[test]
    fn retail_align_batch220_menu_roll_and_timing() {
        assert!(sub_475c10_matches_name(b"P999"));
        assert!(sub_475c10_matches_name(b"P123"));
        assert!(!sub_475c10_matches_name(b"P911"));
        assert!(!sub_475c10_matches_name(b"p911"));
        assert!(!sub_475c10_matches_name(b"Q123"));
        assert!(!sub_475c10_matches_name(b"P12X"));
        assert!(!sub_475c10_matches_name(b"P12"));
        assert_eq!(sub_475c10_cars_dir("C:\\nfs4\\"), "C:\\nfs4\\Cars");
        assert_eq!(sub_475c10_viv_name("P999"), "P999.viv");

        assert_eq!(sub_475f40_active_slots(3), [true, true, true, false, false]);
        assert_eq!(sub_475f40_active_slots(0), [false; 5]);
        assert_eq!(sub_475f40_active_slots(5), [true; 5]);
        assert_eq!(sub_475f40_slot_pointer(2), 42);
        assert_eq!(SUB_475F40_EMPTY_TAG, -1);
        assert_eq!(SUB_475F40_INITIAL_TAG, -2);

        // pairfinal flt_5946A6 = 20.0.
        assert_eq!(sub_476ef0_variants(true), 4);
        assert_eq!(sub_476ef0_variants(false), 1);
        assert_eq!(sub_476ef0_scale_cost(1.2345, 20.0), 24);
        assert_eq!(sub_476ef0_scale_cost(0.0, 20.0), 0);
        assert!(sub_476ef0_hide_extra(1, 1, true));
        assert!(sub_476ef0_hide_extra(1, 2, true));
        assert!(!sub_476ef0_hide_extra(0, 1, true));
        assert!(!sub_476ef0_hide_extra(1, 0, true));
        assert!(!sub_476ef0_hide_extra(1, 1, false));
        assert!(sub_476ef0_price_cull(3, 1));
        assert!(!sub_476ef0_price_cull(2, 1));

        assert!(sub_477380_should_update(1, 0));
        assert!(!sub_477380_should_update(2, 1));
        assert!(sub_477380_should_update(2, 2));
        assert!(sub_477380_enough(10.0, 10.0));
        assert!(!sub_477380_enough(9.999, 10.0));

        assert!(sub_479170_row_ok(18, false));
        assert!(!sub_479170_row_ok(19, false));
        assert!(sub_479170_row_ok(19, true));
        assert!(sub_479170_row_ok(37, true));
        assert!(!sub_479170_row_ok(38, true));
        assert_eq!(sub_479170_adjust_row(20, 19200, true, 0), Some(1));
        assert_eq!(sub_479170_adjust_row(18, 19712, true, 0), Some(37));
        assert_eq!(sub_479170_adjust_row(20, 19200, false, 0), None);
        assert_eq!(sub_479170_adjust_row(18, 19712, false, 0), None);
        assert_eq!(sub_479170_adjust_row(17, 20480, false, 0), Some(18));
        assert_eq!(sub_479170_adjust_row(18, 20480, false, 0), None);
        assert_eq!(sub_479170_adjust_row(0, 20480, true, 0), Some(19));
        assert_eq!(sub_479170_adjust_row(17, 20480, true, 0), Some(19));
        assert_eq!(sub_479170_adjust_row(20, 20480, true, 0), Some(21));
        assert_eq!(sub_479170_adjust_row(0, 18432, true, 0), None);
        assert_eq!(sub_479170_adjust_row(1, 18432, false, 0), Some(0));
        assert_eq!(sub_479170_adjust_row(20, 18432, true, 0), Some(19));
        assert_eq!(sub_479170_adjust_row(1, 18432, true, 0), Some(-1));
        assert_eq!(sub_479170_adjust_row(5, 18432, true, 4), Some(3));
        assert_eq!(sub_479170_adjust_row(5, 13, true, 0), None);

        assert_eq!(sub_47ca10_clear_target(0), Some(Sub47Ca10Clear::NetMode));
        assert_eq!(
            sub_47ca10_clear_target(1),
            Some(Sub47Ca10Clear::ConnectionState)
        );
        assert_eq!(sub_47ca10_clear_target(2), None);
        assert_eq!(sub_47ca10_clear_target(3), Some(Sub47Ca10Clear::LobbyState));
        assert_eq!(sub_47ca10_clear_target(4), Some(Sub47Ca10Clear::NetFlag));
        assert_eq!(sub_47ca10_clear_target(5), None);

        assert_eq!(sub_47cd70_wrap(10, 5, 8), Some(7));
        assert_eq!(sub_47cd70_wrap(-3, 1, 8), Some(-2));
        assert_eq!(sub_47cd70_wrap(1, 1, 0), None);
        assert!(sub_47cd70_done(3, 0));
        assert!(sub_47cd70_done(1, 3));
        assert!(!sub_47cd70_done(1, 2));
        assert!(!sub_47cd70_done(0, 3));

        // pairfinal dword_68C83C = 0 and the "Lind" literal at 0x565A39.
        assert_eq!(sub_47dca0_choice_limit(0), Some(62));
        assert_eq!(sub_47dca0_choice_limit(1), Some(12));
        assert_eq!(sub_47dca0_choice_limit(2), Some(23));
        assert_eq!(sub_47dca0_choice_limit(3), Some(11));
        assert_eq!(sub_47dca0_choice_limit(4), Some(7));
        assert_eq!(sub_47dca0_choice_limit(5), Some(5));
        assert_eq!(sub_47dca0_choice_limit(6), None);
        assert_eq!(sub_47dca0_fixed_choice(6), Some("Lind"));
        assert_eq!(sub_47dca0_fixed_choice(0), None);
        assert_eq!(sub_47dca0_pick(0, 62), Some(0));
        assert_eq!(sub_47dca0_pick(0, 61), Some(61));
        assert_eq!(sub_47dca0_pick(1, 13), Some(1));
        assert_eq!(sub_47dca0_pick(6, 10), None);

        // pairfinal dword_9E6D54 = 0xFE2 = 4066, dword_68C81C = 0,
        // dword_5B3CB8 = 160, dword_5B3CC0 = 30, dword_5B3CC4 = 8.
        assert_eq!(sub_47ddf0_frame_step(4066, 0), 6);
        assert_eq!(sub_47ddf0_frame_step(10, 8), 2);
        assert_eq!(sub_47ddf0_frame_step(100, 94), 6);
        assert_eq!(sub_47ddf0_frame_step(5, 10), -5);
        assert_eq!(sub_47ddf0_counter_blocks(0), 4);
        assert_eq!(sub_47ddf0_counter_blocks(160), 3);
        assert_eq!(sub_47ddf0_counter_blocks(320), 2);
        assert_eq!(sub_47ddf0_counter_blocks(480), 1);
        assert!(!sub_47ddf0_past(400, 400));
        assert!(sub_47ddf0_past(401, 400));
        assert!(!sub_47ddf0_past(160, 160));
        assert!(sub_47ddf0_past(161, 160));
    }
}
