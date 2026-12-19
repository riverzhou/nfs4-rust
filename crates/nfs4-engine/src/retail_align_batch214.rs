//! Retail 4.50 alignment batch 214 (`0x00401000..0x0047FFFF`).
//!
//! Every item starts from an inventory entry that was `untouched`, non-library,
//! non-thunk and `decompiled_ok` in this batch.  Bodies come from
//! `re/decompiled/all/*.c`.  The helpers isolate deterministic arithmetic,
//! state transitions and word layouts; OS / audio / render callbacks that are
//! outside an engine-only unit are recorded as `partial` in the batch ledger.
//!
//! Float constants and initial values called out below were read from the
//! `build/rdc/pairfinal.full.bin` process snapshot or from the decompiler
//! literals.  Tests compare packed words, integer arithmetic and IEEE-754 bit
//! patterns only.

#![allow(dead_code)]

// ---------------------------------------------------------------------------
// 0x004189F0 -- race RNG step, field flag and rival candidate filter
// ---------------------------------------------------------------------------

/// One LCG-like step used by `sub_4189F0`: `product = multiplier * low_word`,
/// the accumulator keeps the low 16 bits and the product is stored separately.
/// Returns `((product & 0x00FF_FF00) >> 8)`.
pub fn sub_4189f0_rng_step(multiplier: u32, low_word: &mut u16, stored_product: &mut u32) -> u32 {
    let product = multiplier.wrapping_mul(u32::from(*low_word));
    *stored_product = product;
    *low_word = product as u16;
    (product & 0x00FF_FF00) >> 8
}

/// `(100 * v1) >> 16 > 0x45 || dword_5CCF34 != 0` clears bit 1 of the driver
/// flag byte, otherwise the bit is set.
pub fn sub_4189f0_driver_flag(v1: u32, forced: u32, prior_flags: u8) -> u8 {
    if ((100u32.wrapping_mul(v1)) >> 16) > 0x45 || forced != 0 {
        prior_flags & !0x02
    } else {
        prior_flags | 0x02
    }
}

/// The loop skips a rival when `flags & 1` is set and its state is 3 or 4.
pub fn sub_4189f0_rival_eligible(flags: u8, state: u32) -> bool {
    (flags & 1) == 0 || (state != 3 && state != 4)
}

/// Returns the last eligible rival index, starting from slot 0 like the
/// `dword_661B88[0]` initialiser in the decompiled loop.
pub fn sub_4189f0_select_last_eligible(flags_and_states: &[(u8, u32)]) -> usize {
    let mut chosen = 0;
    for (index, &(flags, state)) in flags_and_states.iter().enumerate() {
        if sub_4189f0_rival_eligible(flags, state) {
            chosen = index;
        }
    }
    chosen
}

// ---------------------------------------------------------------------------
// 0x00407CD0 -- window width, RNG slot offset and seven-byte tag copy
// ---------------------------------------------------------------------------

/// `dword_65A9D0 / (dword_661A7C + 1)`.
pub fn sub_407cd0_window(lap_nodes: u32, racers: u32) -> u32 {
    lap_nodes / (racers.wrapping_add(1))
}

/// `((v1 * (window / 2)) >> 16) + window * slot`.
pub fn sub_407cd0_offset(v1: u32, window: u32, slot: u32) -> u32 {
    ((v1.wrapping_mul(window / 2)) >> 16).wrapping_add(window.wrapping_mul(slot))
}

/// The `v13 = 2 * (dword_65A9D0 / (dword_661A7C + 1)) / 3` head-room value.
pub fn sub_407cd0_head_room(window: u32) -> i32 {
    (2u32.wrapping_mul(window) / 3) as i32
}

/// Else branch of `sub_407CD0` (`dword_7C4CA0 != 1`).  The first RNG step was
/// already taken into `v1`; this returns `(v10, switch_nonzero)`.
pub fn sub_407cd0_else_step(
    multiplier: u32,
    low_word: &mut u16,
    stored_product: &mut u32,
    v1: u32,
    window: u32,
    slot: u32,
) -> (u32, bool) {
    let v15 = slot.wrapping_add(1);
    let v10 = ((v1.wrapping_mul(window / 2)) >> 16).wrapping_add(window.wrapping_mul(v15));
    let inner = multiplier.wrapping_mul(u32::from(*low_word));
    let product = multiplier.wrapping_mul((inner as u16) as u32);
    *low_word = product as u16;
    *stored_product = product;
    let nonzero = ((5u32.wrapping_mul((product & 0x00FF_FF00) >> 8)) >> 16) != 0;
    (v10, nonzero)
}

/// Copies the tag exactly as `*v16 = *v17; *(u16*)(v16+2)=...; ...; v16[6]=...`.
pub fn sub_407cd0_copy_tag(dst: &mut [u8; 7], src: &[u8; 7]) {
    dst[0] = src[0];
    dst[2] = src[2];
    dst[3] = src[3];
    dst[4] = src[4];
    dst[5] = src[5];
    dst[6] = src[6];
}

// ---------------------------------------------------------------------------
// 0x0046CA20 -- average four sampled pixels for 16/15/32-bit formats
// ---------------------------------------------------------------------------

/// Returns the packed `0xRRGGBB` value written to `dword_687BBC`.
/// `format == 16` and `15` read the four pixels packed in `pixels[0]` and
/// `pixels[1]`; `format == 32` reads the four 32-bit pixels directly.
pub fn sub_46ca20_average(format: u32, pixels: &[u32; 4]) -> Option<u32> {
    let (r, g, b) = match format {
        16 => {
            let mut r = 0u32;
            let mut g = 0u32;
            let mut b = 0u32;
            for &word in &pixels[..2] {
                let lo = word & 0xFFFF;
                let hi = word >> 16;
                r += ((lo >> 11) & 0x1F) + ((hi >> 11) & 0x1F);
                g += ((lo >> 7) & 0x1F) + ((hi >> 7) & 0x1F);
                b += (lo & 0x1F) + (hi & 0x1F);
            }
            (r * 2, g * 2, b * 2)
        }
        15 => {
            let mut r = 0u32;
            let mut g = 0u32;
            let mut b = 0u32;
            for &word in &pixels[..2] {
                let lo = word & 0xFFFF;
                let hi = word >> 16;
                r += ((lo >> 10) & 0x1F) + ((hi >> 10) & 0x1F);
                g += ((lo >> 5) & 0x1F) + ((hi >> 5) & 0x1F);
                b += (lo & 0x1F) + (hi & 0x1F);
            }
            (r * 2, g * 2, b * 2)
        }
        32 => {
            let r: u32 = pixels.iter().map(|p| (p >> 16) & 0xFF).sum();
            let g: u32 = pixels.iter().map(|p| (p >> 8) & 0xFF).sum();
            let b: u32 = pixels.iter().map(|p| p & 0xFF).sum();
            (r >> 2, g >> 2, b >> 2)
        }
        _ => return None,
    };
    Some(((r & 0xFF) << 16) | ((g & 0xFF) << 8) | (b & 0xFF))
}

// ---------------------------------------------------------------------------
// 0x004307C0 -- particle / debris step with the dumped constants
// ---------------------------------------------------------------------------

/// Default gravity vector from `unk_5AEF24..2C` in the pairfinal snapshot:
/// `(0.0, -0.3125, 0.0)`.
pub const SUB_4307C0_GRAVITY: [f32; 3] = [0.0, -0.3125, 0.0];
pub const SUB_4307C0_DT: f32 = 0.015625;
pub const SUB_4307C0_BOUNCE: f32 = 0.5;
pub const SUB_4307C0_DAMP: f32 = 0.98;
pub const SUB_4307C0_FLOOR_PUSH: f32 = 0.2;
pub const SUB_4307C0_X_LIMIT: f32 = 0.02;

/// One active `v10` particle from the 4 x 3 wheel slots.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Batch214Particle {
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    pub floor_y: f32,
}

/// Advances one particle.  Returns `true` when `x + x + x < 0.02` expires the
/// slot (the decompiled code then calls `sub_439830`, adds 0.2 to y, stores the
/// new floor and clears the active flag).
pub fn sub_4307c0_step_with_gravity(p: &mut Batch214Particle, gravity: [f32; 3]) -> bool {
    p.pos[0] = p.vel[0] * SUB_4307C0_DT + p.pos[0];
    p.pos[1] = p.vel[1] * SUB_4307C0_DT + p.pos[1];
    p.pos[2] = p.vel[2] * SUB_4307C0_DT + p.pos[2];
    p.vel[0] = p.vel[0] + gravity[0];
    p.vel[1] = p.vel[1] + gravity[1];
    p.vel[2] = p.vel[2] + gravity[2];
    if p.pos[1] < p.floor_y {
        p.vel[1] = -(p.vel[1] * SUB_4307C0_BOUNCE);
    }
    p.vel[0] = p.vel[0] * SUB_4307C0_DAMP;
    p.vel[2] = p.vel[2] * SUB_4307C0_DAMP;
    if p.vel[0] + p.vel[0] + p.vel[0] < SUB_4307C0_X_LIMIT {
        p.pos[1] = p.pos[1] + SUB_4307C0_FLOOR_PUSH;
        p.floor_y = p.pos[1];
        return true;
    }
    false
}

/// Step with the pairfinal default gravity.
pub fn sub_4307c0_step(p: &mut Batch214Particle) -> bool {
    sub_4307c0_step_with_gravity(p, SUB_4307C0_GRAVITY)
}

// ---------------------------------------------------------------------------
// 0x00411230 -- speed limit and power cap arithmetic
// ---------------------------------------------------------------------------

pub const SUB_411230_TWO_PLAYER_SCALE: f32 = 1.0499999523162842;
pub const SUB_411230_TWO_PLAYER_POWER_CAP: f32 = 1.100000023841858;
pub const SUB_411230_SPECIAL_SPEED: f32 = 84.0;
pub const SUB_411230_OVERSPEED_START: f64 = 67.0545;
pub const SUB_411230_OVERSPEED_SLOPE: f64 = -67.0545;
pub const SUB_411230_POWER_CAP: f32 = 1.0;

/// The non-2P and 2P speed-limit path of `sub_411230`, including the
/// `v7 > 1.0` extrapolation above 67.0545 and the final `limit * v12` clamp.
pub fn sub_411230_speed(
    v12: f32,
    two_player: bool,
    special: bool,
    raw_speed: f32,
    v7: f32,
    accel_limit: f32,
) -> f32 {
    let v12 = if two_player {
        v12 * SUB_411230_TWO_PLAYER_SCALE
    } else {
        v12
    };
    let mut speed = if special {
        SUB_411230_SPECIAL_SPEED
    } else {
        let raw = raw_speed as f64;
        let adjusted = if raw > SUB_411230_OVERSPEED_START && (v7 as f64) > 1.0 {
            (raw + SUB_411230_OVERSPEED_SLOPE) * v7 as f64 + SUB_411230_OVERSPEED_START
        } else {
            raw
        };
        adjusted as f32
    };
    let v9 = accel_limit * v12;
    if speed > v9 {
        speed = v9;
    }
    if two_player {
        speed = speed * SUB_411230_TWO_PLAYER_SCALE;
    }
    speed
}

/// `v8 * v8 * v12 * v10`, then the 2P / non-2P cap and optional forced 1.0.
pub fn sub_411230_power(v8: f32, v12: f32, v10: f32, two_player: bool, forced_one: bool) -> f32 {
    let mut power = v8 * v8 * v12 * v10;
    let cap;
    if two_player {
        power = power * SUB_411230_TWO_PLAYER_SCALE;
        cap = SUB_411230_TWO_PLAYER_POWER_CAP;
    } else {
        cap = SUB_411230_POWER_CAP;
    }
    if power > cap {
        power = cap;
    }
    if forced_one {
        power = 1.0;
    }
    power
}

/// The sign-bit toggling at the end of `sub_411230`: global first, then the
/// per-racer special bit.  Both toggles cancel when both are set.
pub fn sub_411230_flip_sign(flags_byte: u8, global_7c4cf0: u32, special: bool) -> u8 {
    let mut value = flags_byte;
    if global_7c4cf0 != 0 {
        value ^= 0x80;
    }
    if special {
        value ^= 0x80;
    }
    value
}

// ---------------------------------------------------------------------------
// 0x0040A680 -- start-light proximity and random incident switch
// ---------------------------------------------------------------------------

pub const SUB_40A680_FINISH_MARGIN: u32 = 3;

/// First gate: both flags zero, clock strictly inside `(1152, 1216)` and the
/// per-racer byte at +1109 is non-zero.
pub fn sub_40a680_entry_gate(flag_a: u32, flag_b: u32, clock: u32, racer_flag: bool) -> bool {
    flag_a == 0 && flag_b == 0 && clock > 1152 && clock < 1216 && racer_flag
}

/// `dword_65A9D0 - 3 < node && node < dword_65A9D0`.
pub fn sub_40a680_near_finish(lap_nodes: u32, node: u32) -> bool {
    lap_nodes.wrapping_sub(SUB_40A680_FINISH_MARGIN) < node && node < lap_nodes
}

/// `(clock & 0xC0) == 0`.
pub fn sub_40a680_clock_window(clock: u32) -> bool {
    (clock & 0xC0) == 0
}

/// Switch index `(((20 * v4) >> 16) & 3) + dword_5ABC90[8 * state]`, where the
/// caller has already extracted `v4 = (product & 0x00FF_FF00) >> 8`.
pub fn sub_40a680_switch_index(product: u32, table_value: u32) -> u32 {
    let v4 = (product & 0x00FF_FF00) >> 8;
    (((20u32.wrapping_mul(v4)) >> 16) & 3).wrapping_add(table_value)
}

/// Cases 5..=8 run `sub_40AC30` + `sub_40A560`; all other cases return.
pub fn sub_40a680_handled_case(index: u32) -> bool {
    (5..=8).contains(&index)
}

// ---------------------------------------------------------------------------
// 0x0046A370 -- quad mask tree and screen-space projection
// ---------------------------------------------------------------------------

pub const SUB_46A370_CX: f32 = 1920.0;
pub const SUB_46A370_CY: f32 = 1020.0;
pub const SUB_46A370_HALF_WIDTH: f32 = 1446.825927734375;
pub const SUB_46A370_NEG_HALF_WIDTH: f32 = -1446.825927734375;
/// `mov [ebp+var], 37800080h` in the retail function; not 1/65536 exactly.
pub const SUB_46A370_ZERO_W: f32 = f32::from_bits(0x3780_0080);

/// `v4 = a4.mask & a2.mask & a1.mask`, then `a3.mask & v4`.
pub fn sub_46a370_shared_mask(mask_a1: u8, mask_a2: u8, mask_a4: u8) -> u8 {
    mask_a1 & mask_a2 & mask_a4
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Batch214QuadPath {
    /// `(a3.mask & shared) != 0`: return a3.mask without drawing.
    MaskedOut,
    /// `sub_469940` succeeded: project the four vertices, call `sub_4699E0`.
    Projected,
    /// Any vertex mask has 0x10: `sub_455750`.
    MaskedShader,
    /// Any vertex mask has 0x01: `dword_9E800C(706, 1)`, `dword_9E7FEC`, `(706, 0)`.
    ColorMaskedRender,
    /// `dword_9E7FEC` directly.
    PlainRender,
}

/// Full branch order of `sub_46A370` after the shared-mask intersection.
pub fn sub_46a370_dispatch(
    shared_mask: u8,
    a3_mask: u8,
    geometry_ok: bool,
    any_mask_0x10: bool,
    any_mask_0x01: bool,
) -> Batch214QuadPath {
    if (a3_mask & shared_mask) != 0 {
        return Batch214QuadPath::MaskedOut;
    }
    if geometry_ok {
        return Batch214QuadPath::Projected;
    }
    if any_mask_0x10 {
        return Batch214QuadPath::MaskedShader;
    }
    if any_mask_0x01 {
        return Batch214QuadPath::ColorMaskedRender;
    }
    Batch214QuadPath::PlainRender
}

/// Perspective division used for each of the four vertices.  A zero `w` is
/// replaced with the decompiler literal `0x37800080`.
pub fn sub_46a370_project(x: f32, y: f32, w: f32) -> [f32; 3] {
    let w = if w.abs() == 0.0 { SUB_46A370_ZERO_W } else { w };
    [
        (x - SUB_46A370_CX) / (w * SUB_46A370_HALF_WIDTH),
        (y - SUB_46A370_CY) / (w * SUB_46A370_NEG_HALF_WIDTH),
        1.0 / w,
    ]
}

// ---------------------------------------------------------------------------
// 0x0040C310 -- distance / timer predicates
// ---------------------------------------------------------------------------

pub const SUB_40C310_CLOSE_DISTANCE: f64 = 15.0;
pub const SUB_40C310_SLOW_DISTANCE: f64 = 7.0;
pub const SUB_40C310_SLOW_SPEED: f64 = 20.116350173950195;
pub const SUB_40C310_ENTRY_FIELD_MIN: f32 = 0.5;
pub const SUB_40C310_ARM_DELAY: u32 = 24;
pub const SUB_40C310_TRIGGER_DELAY: u32 = 640;

pub fn sub_40c310_close_enough(distance: f64) -> bool {
    distance < SUB_40C310_CLOSE_DISTANCE
}

pub fn sub_40c310_slow_enough(distance: f64, speed: f32) -> bool {
    distance < SUB_40C310_SLOW_DISTANCE && (speed as f64) <= SUB_40C310_SLOW_SPEED
}

pub fn sub_40c310_entry_fields(word_420: u16, field_128: f32) -> bool {
    word_420 == 0 && field_128 > SUB_40C310_ENTRY_FIELD_MIN
}

pub fn sub_40c310_timer_due(now: u32, deadline: u32) -> bool {
    now > deadline
}

pub fn sub_40c310_arm_delay(now: u32) -> u32 {
    now.wrapping_add(SUB_40C310_ARM_DELAY)
}

pub fn sub_40c310_trigger_deadline(now: u32) -> u32 {
    now.wrapping_add(SUB_40C310_TRIGGER_DELAY)
}

// ---------------------------------------------------------------------------
// 0x004063D0 -- lap-segment ribbon half width and wrap arithmetic
// ---------------------------------------------------------------------------

pub const SUB_4063D0_RADIUS_SCALE: f64 = 0.01;
pub const SUB_4063D0_WIDTH_SCALE: f64 = 1.2;
pub const SUB_4063D0_SPEED_SCALE: f64 = 1.0 / 6.0;
pub const SUB_4063D0_MIN_WIDTH: u16 = 20;

/// `2 * (int)(speed * (sqrt(dz^2 + dx^2) * 0.01 * 1.2) / 6)`, clamped to 20.
pub fn sub_4063d0_half_width(dx: f32, dz: f32, speed: f32) -> u16 {
    let sum = dz * dz + dx * dx;
    let v12 = (sum as f64).sqrt() * SUB_4063D0_RADIUS_SCALE;
    let v13 = v12 * SUB_4063D0_WIDTH_SCALE;
    let width = 2 * (speed as f64 * v13 * SUB_4063D0_SPEED_SCALE) as i32;
    if width < i32::from(SUB_4063D0_MIN_WIDTH) {
        SUB_4063D0_MIN_WIDTH
    } else {
        width as u16
    }
}

/// The centre shift in `sub_4063D0`.  `half_word` is the signed high 16 bits
/// of the packed width field (`*(int*)(v3 + 2) >> 16`).
pub fn sub_4063d0_center_shift(
    half_word: i32,
    pos: i32,
    track_len: i32,
    negative_half: bool,
) -> i32 {
    let v4 = if negative_half {
        -(half_word) / 2
    } else {
        -(half_word) / -2
    };
    if v4 < 0 {
        let next = pos + v4;
        if next >= 0 {
            next
        } else {
            track_len + next
        }
    } else {
        let next = pos + v4;
        if next < track_len {
            next
        } else {
            next - track_len
        }
    }
}

// ---------------------------------------------------------------------------
// 0x0040BDF0 -- driver swap state mapping
// ---------------------------------------------------------------------------

/// Maps the old driver's `+1672` seat state to the new `+1724` timer state.
pub fn sub_40bdf0_seat_to_timer_state(seat_state: u32) -> u32 {
    match seat_state {
        2 => 1,
        3 => 6,
        4 => 8,
        _ => 0,
    }
}

/// Maps the incoming driver's existing `+1724` timer state back to `+1672`.
pub fn sub_40bdf0_timer_to_seat_state(timer_state: u32) -> u32 {
    match timer_state {
        6 => 3,
        8 => 4,
        _ => 0,
    }
}

/// `flags = (flags & 0xF9) | bits` used twice for the 504 byte.
pub fn sub_40bdf0_merge_flags(flags: u8, bits: u8) -> u8 {
    (flags & 0xF9) | (bits & !0xF9)
}

/// Replaces every `from` in the id list with `to` (the three swap loops).
pub fn sub_40bdf0_replace_ids(ids: &mut [i32], from: i32, to: i32) -> usize {
    let mut replaced = 0;
    for id in ids.iter_mut() {
        if *id == from {
            *id = to;
            replaced += 1;
        }
    }
    replaced
}

// ---------------------------------------------------------------------------
// 0x0046AC50 / 0x0046B400 / 0x0046AFA0 / 0x0046B750
// 0x0046A9A0 / 0x0046A640 -- quad-list batch loops
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Batch214BatchState {
    pub flag104: u32,
    pub flag21: u32,
    pub flag106: u32,
    pub flag13: u32,
    pub flag1: u32,
}

/// The four release/toggle blocks shared by `sub_46AC50`, `sub_46B400`,
/// `sub_46AFA0` and `sub_46B750`.  Returns emitted `(command, value)` pairs.
pub fn sub_46ac50_batch_toggles(
    bits: u16,
    external21: u32,
    counter106: u32,
    state: &mut Batch214BatchState,
) -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    let bit104 = u32::from((bits & 1) != 0);
    if state.flag104 != bit104 {
        state.flag104 = bit104;
        out.push((104, bit104));
    }
    if (bits & 8) != 0 {
        if state.flag21 != 0 {
            state.flag21 = 0;
            out.push((21, 0));
        }
    } else if external21 != state.flag21 {
        state.flag21 = external21;
        out.push((21, external21));
    }
    if (bits & 0x80) != 0 {
        if state.flag106 != 0 && counter106 > 0 {
            state.flag106 = 0;
            out.push((106, 0));
        }
    } else if state.flag106 != 1 && counter106 > 0 {
        state.flag106 = 1;
        out.push((106, 1));
    }
    if (bits & 0x40) != 0 {
        if state.flag13 != 1 {
            state.flag13 = 1;
            out.push((13, 1));
        }
    } else if state.flag13 != 0 {
        state.flag13 = 0;
        out.push((13, 0));
    }
    out
}

/// The `node[6]` blend-mode block: copies from `node_ptr[1]` when present,
/// otherwise clears the global when it was non-zero.
pub fn sub_46ac50_node_blend(
    node_blend: Option<u32>,
    state: &mut Batch214BatchState,
) -> Option<(u32, u32)> {
    match node_blend {
        Some(value) => {
            if state.flag1 != value {
                state.flag1 = value;
                Some((1, value))
            } else {
                None
            }
        }
        None => {
            if state.flag1 != 0 {
                state.flag1 = 0;
                Some((1, 0))
            } else {
                None
            }
        }
    }
}

pub const SUB_46AC50_DEFAULT_UV3: [[f32; 2]; 3] = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0]];
pub const SUB_46AFA0_DEFAULT_UV4: [[f32; 2]; 4] = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];

/// The 3-vertex UV branch.  `None` means the node has no state block and the
/// retail loop writes no UV fields at all.
pub fn sub_46ac50_uv3(
    has_state: bool,
    bits: u16,
    source: Option<[[f32; 2]; 3]>,
) -> Option<[[f32; 2]; 3]> {
    if !has_state {
        return None;
    }
    if (bits & 4) != 0 {
        return Some(source.unwrap_or([[0.0, 0.0]; 3]));
    }
    if (bits & 2) != 0 {
        return Some([[0.0, 0.0]; 3]);
    }
    Some(SUB_46AC50_DEFAULT_UV3)
}

/// The 4-vertex UV branch used by `sub_46AFA0` and `sub_46B750`.
pub fn sub_46afa0_uv4(
    has_state: bool,
    bits: u16,
    source: Option<[[f32; 2]; 4]>,
) -> Option<[[f32; 2]; 4]> {
    if !has_state {
        return None;
    }
    if (bits & 4) != 0 {
        return Some(source.unwrap_or([[0.0, 0.0]; 4]));
    }
    if (bits & 2) != 0 {
        return Some([[0.0, 0.0]; 4]);
    }
    Some(SUB_46AFA0_DEFAULT_UV4)
}

/// `0.8 * (1.0 - alpha) + 0.2` in the exact decompiled evaluation order.
pub fn sub_46ac50_blend_alpha(alpha: f32) -> f32 {
    let t = 1.0f32 - alpha;
    let t = 0.8f32 * t;
    0.2f32 + t
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Batch214Quad3Path {
    Sub455870,
    Sub454CD0,
    AlphaBlendThen9E8014,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Batch214Quad4Path {
    Sub456000,
    Sub454E60,
    AlphaBlendThen9E7FEC,
}

fn any_vertex_flag(flags: [u8; 4], mask: u8) -> bool {
    flags.iter().any(|flag| (flag & mask) != 0)
}

/// Draw path of `sub_46AC50` / `sub_46B400`.
pub fn sub_46ac50_draw_path(bits: u16, vertex_flags: [u8; 4]) -> Batch214Quad3Path {
    if (bits & 0x20) != 0 {
        Batch214Quad3Path::Sub455870
    } else if any_vertex_flag(vertex_flags, 0xFF) {
        Batch214Quad3Path::Sub454CD0
    } else {
        Batch214Quad3Path::AlphaBlendThen9E8014
    }
}

/// Draw path of `sub_46AFA0` / `sub_46B750`.
pub fn sub_46afa0_draw_path(bits: u16, vertex_flags: [u8; 4]) -> Batch214Quad4Path {
    if (bits & 0x20) != 0 {
        Batch214Quad4Path::Sub456000
    } else if any_vertex_flag(vertex_flags, 0xFF) {
        Batch214Quad4Path::Sub454E60
    } else {
        Batch214Quad4Path::AlphaBlendThen9E7FEC
    }
}

pub fn sub_46ac50_chain_continues(node_kind: u16, node_group: u16, expected_group: u16) -> bool {
    node_kind == 1 && node_group == expected_group
}

pub fn sub_46afa0_chain_continues(node_kind: u16, node_group: u16, expected_group: u16) -> bool {
    node_kind == 0 && node_group == expected_group
}

/// `sub_46A9A0` has the reduced flag set (bit 0 only), always calls
/// `sub_454CD0`, and only calls `sub_469840` when the node state byte 8 has
/// bit 3 set.  This returns that call's argument (`vertex[2]`, at +16).
pub fn sub_46a9a0_skin_arg(node_state_byte8: Option<u8>, vertex_word4: u32) -> Option<u32> {
    match node_state_byte8 {
        Some(byte) if (byte & 8) != 0 => Some(vertex_word4),
        _ => None,
    }
}

pub fn sub_46a9a0_chain_continues(node_kind: u16) -> bool {
    node_kind == 1
}

/// Tail of `sub_46A9A0`: clears the 104 flag once after the loop.
pub fn sub_46a9a0_tail_reset(flag104: &mut u32) -> Option<(u32, u32)> {
    if *flag104 != 0 {
        *flag104 = 0;
        Some((104, 0))
    } else {
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Batch214Quad4SkinPath {
    Sub46A370,
    Sub455750,
    Sub9E7FECColorMasked,
    Sub9E7FEC,
    Sub455600,
}

/// Draw path of `sub_46A640`, including the node-state `byte8 & 0x10` branch.
pub fn sub_46a640_draw_path(
    bits: u16,
    node_state_byte8: Option<u8>,
    any_mask_0x10: bool,
    any_mask_0x01: bool,
) -> Batch214Quad4SkinPath {
    if (bits & 0x10) != 0 {
        return Batch214Quad4SkinPath::Sub46A370;
    }
    if node_state_byte8.is_some_and(|byte| (byte & 0x10) != 0) {
        if any_mask_0x10 {
            Batch214Quad4SkinPath::Sub455750
        } else if any_mask_0x01 {
            Batch214Quad4SkinPath::Sub9E7FECColorMasked
        } else {
            Batch214Quad4SkinPath::Sub9E7FEC
        }
    } else {
        Batch214Quad4SkinPath::Sub455600
    }
}

pub fn sub_46a640_chain_continues(node_kind: u16) -> bool {
    node_kind == 0
}

// ---------------------------------------------------------------------------
// 0x00414370 -- 16 race slots, selector table and rotated 8-entry ring
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Batch214RaceSlots {
    pub first: [i32; 16],
    pub pair_left: [[i32; 4]; 16],
    pub pair_right: [[i32; 4]; 16],
}

/// Initialises the 16 blocks of `dword_5CCB98[9*i]`: first word -1, four
/// `(left = -1, right = 0)` pairs.
pub fn sub_414370_init_slots() -> Batch214RaceSlots {
    Batch214RaceSlots {
        first: [-1; 16],
        pair_left: [[-1; 4]; 16],
        pair_right: [[0; 4]; 16],
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Batch214RaceTable {
    A,
    B,
    C,
}

/// Selector switch returning `(dword_5ACE24, dword_5CCE24, table)`.
/// `default_flag` is the caller-supplied random result already reduced to
/// `(draw % limit) <= 0x32`.
pub fn sub_414370_mode(
    selector: u32,
    flag_7c3c10: bool,
    default_flag: i32,
) -> (i32, i32, Batch214RaceTable) {
    match selector {
        0 | 2 | 3 | 6 => (2, 0, Batch214RaceTable::A),
        10 | 11 | 13 | 14 | 15 | 17 => (
            2,
            0,
            if flag_7c3c10 {
                Batch214RaceTable::B
            } else {
                Batch214RaceTable::A
            },
        ),
        _ => (default_flag, 1, Batch214RaceTable::C),
    }
}

/// `(unsigned int)draw_mod <= 0x32`.
pub fn sub_414370_default_flag(draw_mod: u32) -> i32 {
    i32::from(draw_mod <= 0x32)
}

/// `dword_5CCDFC = ((100 * v2) >> 16) & 3`, then copies `count` table entries
/// starting at that rotation (`dword_5CCDD8[k] = table[(start + k) % 8]`).
pub fn sub_414370_rotation(table: &[i32; 8], product: u32, count: usize) -> Vec<i32> {
    let v2 = (product & 0x00FF_FF00) >> 8;
    let start = (((100u32.wrapping_mul(v2)) >> 16) & 3) as usize;
    (0..count).map(|k| table[(start + k) % 8]).collect()
}

/// `sub_41D590` mirrored at the tail of `sub_414370`: selectors 10..=18 pick
/// the `unk_5AC5F0` table rather than `unk_5AC940`.
pub fn sub_414370_uses_fast_table(selector: u32) -> bool {
    (10..=18).contains(&selector)
}

// ---------------------------------------------------------------------------
// 0x00408C40 -- RNG pass check and 3-step wrap
// ---------------------------------------------------------------------------

/// One RNG step plus the gate `(scale * v1) >> 16 == 0`.
pub fn sub_408c40_roll(
    multiplier: u32,
    low_word: &mut u16,
    stored_product: &mut u32,
    scale: u32,
) -> (u32, bool) {
    let product = multiplier.wrapping_mul(u32::from(*low_word));
    *stored_product = product;
    *low_word = product as u16;
    let v1 = (product & 0x00FF_FF00) >> 8;
    (v1, (scale.wrapping_mul(v1) >> 16) == 0)
}

/// `dword_7C4CF0 != ((flags_1449 & 2) == 0)`.
pub fn sub_408c40_parity(flag_7c4cf0: u32, flags_bit2: bool) -> bool {
    flag_7c4cf0 != u32::from(!flags_bit2)
}

/// The forward/backward 3-node wrap with the signed short-circuit branches of
/// `sub_408C40`.
pub fn sub_408c40_shift(pos: i32, track_len: i32, forward: bool) -> i32 {
    if forward {
        let next = pos + 3;
        if next < track_len {
            next
        } else {
            next - track_len
        }
    } else {
        let next = pos - 3;
        if next >= 0 {
            next
        } else {
            track_len + next
        }
    }
}

// ---------------------------------------------------------------------------
// 0x00406020 -- camera colour block constants
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Batch214ColorBlock {
    pub color: [u32; 4],
    pub field_616: u32,
    pub field_628: u32,
    pub field_632: u32,
}

/// `sub_406020` writes these four dwords at +600..+612, then 0 at +616, 1 at
/// +628 and 6.0f (`0x40C00000`) at +632.
pub fn sub_406020_color_block(special: bool) -> Batch214ColorBlock {
    Batch214ColorBlock {
        color: [
            0x3F80_0000,
            0x42C8_0000,
            0x4348_0000,
            if special { 0xE0DB_E0F0 } else { 0xFFEF_EFFF },
        ],
        field_616: 0,
        field_628: 1,
        field_632: 0x40C0_0000,
    }
}

/// The target-missing fallback pair: angle 0.0 and 0.23999999 (`0x3E75C28F`).
pub fn sub_406020_fallback_angle() -> (f32, f32) {
    (0.0, f32::from_bits(0x3E75_C28F))
}

// ---------------------------------------------------------------------------
// 0x004199F0 -- gap extent, scan direction and lap window
// ---------------------------------------------------------------------------

pub const SUB_4199F0_SPEED_SCALE: f64 = 2.0;
pub const SUB_4199F0_SPEED_SECOND: f64 = 0.21666666666666667;

/// `max(10, (int)(speed * 2.0 * 0.21666666666666667))`.
pub fn sub_4199f0_extent(speed: f32) -> i32 {
    let v2 = (speed as f64) * SUB_4199F0_SPEED_SCALE * SUB_4199F0_SPEED_SECOND;
    let mut extent = v2 as i32;
    if extent < 10 {
        extent = 10;
    }
    extent
}

/// `dword_7C4CF0 != ((flags & 2) == 0) ? 1 : -1`.
pub fn sub_4199f0_direction(flag_7c4cf0: u32, flags_bit2: bool) -> i32 {
    if flag_7c4cf0 != u32::from(!flags_bit2) {
        1
    } else {
        -1
    }
}

/// The per-rival filter `abs(progress * direction) <= extent`.
pub fn sub_4199f0_within(progress: i32, extent: i32) -> bool {
    progress.saturating_abs() <= extent
}

/// Returns `(loop_start, current_lap, loop_end)` relative to `self_lap`.
pub fn sub_4199f0_lap_window(
    self_lap: u32,
    start_lap: u32,
    end_lap: u32,
    current_lap: u32,
) -> (i32, i32, i32) {
    let current = current_lap as i32 - self_lap as i32 + 1;
    if start_lap == end_lap {
        (current, current, current)
    } else {
        (
            start_lap as i32 - self_lap as i32 + 1,
            current,
            end_lap as i32 - self_lap as i32 + 1,
        )
    }
}

// ---------------------------------------------------------------------------
// 0x00428290 -- insertion sort of the two best collision candidates
// ---------------------------------------------------------------------------

pub const SUB_428290_TOP_COUNT: usize = 2;
pub const SUB_428290_EMPTY_SCORE: i32 = 100_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Batch214RankCandidate {
    pub id: usize,
    pub score: i32,
}

/// Inserts a candidate into the two sorted slots when the caller threshold is
/// strictly greater than its score and the score is below the 100000 sentinel.
/// Ties keep the earlier candidate first; returns whether it was inserted.
pub fn sub_428290_insert_top(
    slots: &mut Vec<Batch214RankCandidate>,
    id: usize,
    score: i32,
    threshold: i32,
) -> bool {
    if threshold <= score || score >= SUB_428290_EMPTY_SCORE {
        return false;
    }
    if slots.len() >= SUB_428290_TOP_COUNT && score >= slots[SUB_428290_TOP_COUNT - 1].score {
        return false;
    }
    slots.push(Batch214RankCandidate { id, score });
    slots.sort_by_key(|candidate| candidate.score);
    slots.truncate(SUB_428290_TOP_COUNT);
    true
}

/// `v25[3] = v24[2] * v24[2]` (32-bit wrapping for very large scores).
pub fn sub_428290_score_square(score: i32) -> i32 {
    score.wrapping_mul(score)
}

/// `v25[4] = i` for the written slot.
pub fn sub_428290_slot_index(slot: usize) -> usize {
    slot
}

// ---------------------------------------------------------------------------
// 0x0047CF40 -- name lookup and fallback state
// ---------------------------------------------------------------------------

pub const SUB_47CF40_LOOP_TICKS: u32 = 15;

pub fn sub_47cf40_field_offset(index: u32) -> usize {
    ((index as usize) << 6) + 48
}

pub fn sub_47cf40_name_equal(a: &str, b: &str) -> bool {
    a == b
}

/// Equal names return 0 immediately; a successful final callback returns 5;
/// every other path returns 0.
pub fn sub_47cf40_result(name_equal: bool, final_callback_ok: bool) -> i32 {
    if name_equal {
        0
    } else if final_callback_ok {
        5
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x004753B0 -- sweep of the flagged linked-list entries
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Batch214ListItem {
    pub flags: u8,
    pub payload: u32,
}

/// Removes every entry with `flags & 8`, writes its payload to the optional
/// per-entry target or the fallback global, and returns the removal count.
pub fn sub_4753b0_sweep(
    items: &mut Vec<Batch214ListItem>,
    mut target: Option<&mut u32>,
    fallback_global: &mut u32,
) -> usize {
    let mut removed = 0;
    let mut index = 0;
    while index < items.len() {
        if (items[index].flags & 8) != 0 {
            let payload = items[index].payload;
            if let Some(slot) = target.as_mut() {
                **slot = payload;
            } else {
                *fallback_global = payload;
            }
            items.remove(index);
            removed += 1;
        } else {
            index += 1;
        }
    }
    removed
}

pub fn sub_4753b0_should_remove(flags: u8) -> bool {
    (flags & 8) != 0
}

/// The two unconditional tail calls after the sweep.
pub const SUB_4753B0_TAIL_CALLS: [u32; 2] = [0x0047_5C10, 0x0047_3D20];

// ---------------------------------------------------------------------------
// 0x0047C870 / 0x0047CC50 -- pairwise string copies and result states
// ---------------------------------------------------------------------------

/// Copies two bytes per iteration and stops once either byte is NUL, matching
/// the shared loop in `sub_47C870`, `sub_47CC50`, `sub_44F530` and `479CF0`.
/// The safe model terminates with a NUL if the input has none.
pub fn batch214_pairwise_cstring(src: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(src.len() + 1);
    let mut index = 0;
    loop {
        let Some(&first) = src.get(index) else {
            out.push(0);
            break;
        };
        out.push(first);
        if first == 0 {
            break;
        }
        let Some(&second) = src.get(index + 1) else {
            out.push(0);
            break;
        };
        out.push(second);
        if second == 0 {
            break;
        }
        index += 2;
    }
    out
}

pub const SUB_47C870_LOOP_TICKS: u32 = 15;

/// Result state of `sub_47C870`: the first branch confirms when the stored
/// handle equals `a1`, the copy branch always confirms on a successful copy
/// and returns 5 only when the final check succeeds.
pub fn sub_47c870_confirm(
    a1: u32,
    existing_handle: u32,
    copied_ok: bool,
    final_check_ok: bool,
) -> (bool, i32) {
    match a1 {
        1 => {
            if existing_handle != 0 {
                (existing_handle == a1, 0)
            } else if copied_ok {
                (true, if final_check_ok { 5 } else { 0 })
            } else {
                (false, 0)
            }
        }
        3 => (true, 0),
        _ => (false, 0),
    }
}

pub const SUB_47CC50_RESUME_MODE: u32 = 2;
pub const SUB_47CC50_WORD_82650C: u16 = 0;

/// `sub_47CC50` after the pairwise copy: an empty copy stays unset, otherwise
/// it confirms, sets `dword_7C4BEC = 2` and returns 5 only when the following
/// check succeeds.
pub fn sub_47cc50_commit(copy_nonempty: bool, following_check: bool) -> (bool, i32) {
    if copy_nonempty {
        (true, if following_check { 5 } else { 0 })
    } else {
        (false, 0)
    }
}

pub fn sub_47cc50_escape() -> (bool, i32) {
    (true, 0)
}

// ---------------------------------------------------------------------------
// 0x00479CF0 -- scancode / virtual-key switch to menu message ids
// ---------------------------------------------------------------------------

/// Maps `v9 = (a1 >> 8) & 0xFFFF` to the string id, or `None` for the
/// `sub_478DB0(HIBYTE(a1))` character fallback.
pub fn sub_479cf0_message_id(v: u32) -> Option<u32> {
    match (v >> 8) & 0xFFFF {
        0x39 => Some(611),
        0x1C => Some(612),
        0x52 => Some(613),
        0x53 => Some(614),
        0x47 => Some(615),
        0x4F => Some(616),
        0x49 => Some(617),
        0x51 => Some(618),
        0x48 => Some(619),
        0x50 => Some(620),
        0x4B => Some(621),
        0x4D => Some(622),
        0x0E => Some(623),
        0x0F => Some(624),
        0x4C => Some(591),
        _ => None,
    }
}

/// `HIBYTE(a1)` passed to the fallback character mapper.
pub fn sub_479cf0_fallback_byte(v: u32) -> u8 {
    (v >> 24) as u8
}

// ---------------------------------------------------------------------------
// 0x00418310 -- target direction, 151-node probe and track wrap
// ---------------------------------------------------------------------------

pub const SUB_418310_PROBE_STEP: i32 = 151;
pub const SUB_418310_PROBE_GROWTH: i32 = 20;

/// Full direction decision including the missing-target default of 1.
pub fn sub_418310_direction(
    target_present: bool,
    target_1364: u32,
    target_flags_bit2: bool,
    speed: f32,
    threshold: f64,
) -> i32 {
    if !target_present {
        return 1;
    }
    if target_1364 != 0 {
        if target_flags_bit2 {
            if (speed as f64) <= threshold {
                1
            } else {
                -1
            }
        } else {
            -1
        }
    } else if target_flags_bit2 {
        1
    } else if (speed as f64) <= threshold {
        -1
    } else {
        1
    }
}

pub fn sub_418310_initial_step(direction: i32) -> i32 {
    SUB_418310_PROBE_STEP * direction
}

pub fn sub_418310_next_step(step: i32, direction: i32) -> i32 {
    step + SUB_418310_PROBE_GROWTH * direction
}

/// `delta = parity ? step : -step`.
pub fn sub_418310_delta(step: i32, parity: bool) -> i32 {
    if parity {
        step
    } else {
        -step
    }
}

/// Adds `delta` and wraps once into `[0, track_len)`.
pub fn sub_418310_wrap(pos: i32, delta: i32, track_len: i32) -> i32 {
    if delta < 0 {
        let next = pos + delta;
        if next >= 0 {
            next
        } else {
            track_len + next
        }
    } else {
        let next = pos + delta;
        if next < track_len {
            next
        } else {
            next - track_len
        }
    }
}

// ---------------------------------------------------------------------------
// 0x00401940 -- sync object header, counter increments and return code
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Batch214SyncHeader {
    pub first: u32,
    pub start: u32,
    pub mask: u32,
    pub list_count: u32,
    pub field_25: u32,
}

pub const SUB_401940_LIST_COUNT_SLOT: usize = 15;
pub const SUB_401940_FIELD_10_SLOT: usize = 10;
pub const SUB_401940_FLAG_OFFSET: usize = 1732;
pub const SUB_401940_FIELD_1772: u32 = 1;
pub const SUB_401940_FLAG_BIT: u8 = 0x10;

/// Fresh header written when `*v13 == 0`.
pub fn sub_401940_new_header(now: u32) -> Batch214SyncHeader {
    Batch214SyncHeader {
        first: 1,
        start: now,
        mask: 0x00FF_FFFF,
        list_count: 0,
        field_25: 0,
    }
}

/// Increments `v13[a1 + 6]`; `a1 == 1` additionally increments slot 12
/// (`a1 == 0` jumps over the `a1 <= 1` block in the decompiled code).
pub fn sub_401940_counters(a1: usize, slots: &mut [u32]) -> bool {
    let Some(slot) = slots.get_mut(a1 + 6) else {
        return false;
    };
    *slot = slot.wrapping_add(1);
    if a1 == 1 {
        if let Some(extra) = slots.get_mut(12) {
            *extra = extra.wrapping_add(1);
        }
    }
    true
}

/// `list_count != 1` returns 6; otherwise `field_10 != 0` selects 5 else 4.
pub fn sub_401940_select_code(list_count: u32, field_10: u32) -> u32 {
    if list_count != 1 {
        6
    } else if field_10 != 0 {
        5
    } else {
        4
    }
}

pub fn sub_401940_set_flag(flags: u8) -> u8 {
    flags | SUB_401940_FLAG_BIT
}

// ---------------------------------------------------------------------------
// 0x00442130 / 0x004421E0 -- selection gate and slot-262 flag
// ---------------------------------------------------------------------------

pub const SUB_442130_RETURN: i32 = 2;
pub const SUB_442130_SLOT_OFFSET: usize = 262;

pub fn sub_442130_gate(selector_result: i32, count: i32) -> bool {
    selector_result >= 0 && count > 0
}

pub fn sub_442130_mark_found(gate: bool, entry_found: bool) -> u8 {
    u8::from(gate && entry_found)
}

/// `sub_4421E0` writes the flag without checking the lookup pointer.
pub fn sub_4421e0_mark(gate: bool) -> u8 {
    u8::from(gate)
}

// ---------------------------------------------------------------------------
// 0x0045E4C0 -- eleven-byte header acceptance
// ---------------------------------------------------------------------------

pub const SUB_45E4C0_HEADER_LENGTH: u32 = 11;

pub fn sub_45e4c0_accept(freed_nonzero: bool, header_equal: bool, header_length: u32) -> bool {
    freed_nonzero && header_equal && header_length == SUB_45E4C0_HEADER_LENGTH
}

pub fn sub_45e4c0_saved_value(value: u32, accept: bool) -> u32 {
    if accept {
        value
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x0047F990 -- control binding initialisation
// ---------------------------------------------------------------------------

pub const SUB_47F990_DEAD_CANCEL_CALLBACK: u32 = 0x0047_F3C0;
pub const SUB_47F990_CLEAR_BYTES: usize = 236;
pub const SUB_47F990_FLAG_726BB4: u32 = 1;
pub const SUB_47F990_SLIDER_GLOBALS: [u32; 8] = [
    0x0072_66C8,
    0x0072_66CC,
    0x0072_66D0,
    0x0072_66D4,
    0x0072_66D8,
    0x0072_66DC,
    0x0072_66E0,
    0x0072_66E4,
];

pub fn sub_47f990_joystick_callback(modern: bool) -> u32 {
    if modern {
        0x0047_F940
    } else {
        0x0047_F8F0
    }
}

// ---------------------------------------------------------------------------
// 0x004648B0 -- high-bit visibility selection
// ---------------------------------------------------------------------------

/// Returns the final state of the three `+8` flag bytes: the first two are
/// complementary on `dword_8287C0 & 1`, the third follows `dword_682310 == 0`.
pub fn sub_4648b0_visibility(policy_bit0: bool, hide_third: bool) -> [bool; 3] {
    [policy_bit0, !policy_bit0, !hide_third]
}

pub fn sub_4648b0_set_flag_bit(byte: u8, set: bool) -> u8 {
    if set {
        byte | 0x80
    } else {
        byte & !0x80
    }
}

pub const SUB_4648B0_CALLBACKS: [u32; 3] = [0x0046_4670, 0x0054_1270, 0x0046_4550];

// ---------------------------------------------------------------------------
// 0x00464480 -- negative time argument and seek sentinel
// ---------------------------------------------------------------------------

pub fn sub_464480_time_arg(now: u32) -> f64 {
    -(now as f64)
}

pub fn sub_464480_status(seek_result: i64) -> u8 {
    u8::from(seek_result != -1)
}

// ---------------------------------------------------------------------------
// 0x004610E0 -- 1288-byte copter slot initialisation
// ---------------------------------------------------------------------------

pub const SUB_4610E0_STRIDE: usize = 1288;
pub const SUB_4610E0_INDEX_OFFSET: usize = 488;
pub const SUB_4610E0_ENTITY_COLOR: u32 = 0x44FA_0000;

/// Returns `(byte offset from base, index field value)` for each slot.
pub fn sub_4610e0_slot_offsets(count: usize) -> Vec<(usize, usize)> {
    (0..count)
        .map(|index| (index * SUB_4610E0_STRIDE, index))
        .collect()
}

/// Bytes at +7 and +6 after the initialisation loop.
pub fn sub_4610e0_init_flags() -> (u8, u8) {
    (1, 0)
}

// ---------------------------------------------------------------------------
// 0x00452750 -- per-slot best / last / total update
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Batch214StatSlot {
    pub best: i32,
    pub best_value: f32,
    pub last: i32,
    pub last_value: f32,
    pub total: f32,
}

impl Batch214StatSlot {
    pub fn new() -> Self {
        Self {
            best: -1,
            best_value: 0.0,
            last: 0,
            last_value: 0.0,
            total: 0.0,
        }
    }
}

pub fn sub_452750_update(slot: &mut Batch214StatSlot, value: i32, value_f: f32, add: f32) {
    if slot.best == -1 || slot.best >= value {
        slot.best = value;
        slot.best_value = value_f;
    }
    slot.last = value;
    slot.last_value = value_f;
    slot.total = slot.total + add;
}

pub fn sub_452750_success(final_result: i32) -> bool {
    final_result != 0
}

// ---------------------------------------------------------------------------
// 0x00429AC0 -- race entry copy and stride-5 weight sum
// ---------------------------------------------------------------------------

pub const SUB_429AC0_STRIDE: usize = 49;

pub fn sub_429ac0_slot_base(index: usize) -> usize {
    index * SUB_429AC0_STRIDE
}

/// Sums `words[base + 5*k]` for `k in 0..count`, wrapping like the 32-bit
/// `dword_5CEF90 += ...` loop.  Returns `None` if any index is out of bounds.
pub fn sub_429ac0_sum_stride5(words: &[i32], base: usize, count: usize) -> Option<i32> {
    let mut total = 0i32;
    for k in 0..count {
        let value = *words.get(base + 5 * k)?;
        total = total.wrapping_add(value);
    }
    Some(total)
}

/// `dword_5CEE58[49 * a1] = dword_661D08[a1]`.
pub fn sub_429ac0_copy_entry(values: &[i32], index: usize) -> Option<i32> {
    values.get(index).copied()
}

// ---------------------------------------------------------------------------
// 0x00468BD0 -- menu cursor movement, text editing and Enter actions
// ---------------------------------------------------------------------------

/// Moves one slot in `direction` (+1 / -1), wraps, and skips `kind == 4`
/// entries up to `count` steps.
pub fn sub_468bd0_move(slot: i32, count: i32, kinds: &[u8], direction: i32) -> (i32, u32) {
    if count <= 0 {
        return (slot, 0);
    }
    let mut current = slot;
    let mut steps = 0u32;
    loop {
        current += direction;
        steps += 1;
        if current < 0 {
            current = count - 1;
        } else if current >= count {
            current = 0;
        }
        let kind = kinds.get(current as usize).copied().unwrap_or(0);
        if !(kind == 4 && steps < count as u32) {
            break;
        }
    }
    (current, steps)
}

/// `dword_684A48 == 1 ? 31 : 7`.
pub fn sub_468bd0_text_limit(slot: i32) -> usize {
    if slot == 1 {
        31
    } else {
        7
    }
}

pub fn sub_468bd0_backspace(len: usize) -> Option<usize> {
    len.checked_sub(1)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Batch214EnterAction {
    SetSlot(i32),
    ToggleWord46,
    Activate(i32),
    Ignore,
}

/// Enter (`0x0D`) on the currently highlighted slot.
pub fn sub_468bd0_enter(selected: i32, kind: u8, word57_nonzero: bool) -> Batch214EnterAction {
    if selected < 0 {
        return Batch214EnterAction::SetSlot(selected);
    }
    match kind {
        7 => Batch214EnterAction::ToggleWord46,
        14 => Batch214EnterAction::SetSlot(selected),
        6 => Batch214EnterAction::Activate(if word57_nonzero { 1 } else { 3 }),
        _ => Batch214EnterAction::Ignore,
    }
}

/// When Enter selects a different text slot, the text length is refreshed.
pub fn sub_468bd0_reselect_len(selected: i32, current: i32, current_len: usize) -> Option<usize> {
    if selected != current {
        Some(current_len)
    } else {
        None
    }
}

/// Character input on a kind-14 slot.  Returns `(new_len, write_index)`.
/// When the reset flag is set the old text is cleared and the index is 0.
pub fn sub_468bd0_char_input(
    kind: u8,
    slot: i32,
    len: usize,
    allowed: bool,
    reset_flag: bool,
) -> Option<(usize, usize)> {
    if kind != 14 {
        return None;
    }
    let limit = sub_468bd0_text_limit(slot);
    if len >= limit || !allowed {
        return None;
    }
    if reset_flag {
        Some((1, 0))
    } else {
        Some((len + 1, len))
    }
}

/// `0x5300` clears a kind-14 text buffer and resets the length.
pub fn sub_468bd0_clear_text(kind: u8) -> Option<usize> {
    if kind == 14 {
        Some(0)
    } else {
        None
    }
}

pub fn sub_468bd0_escape() -> i32 {
    -1
}

// ---------------------------------------------------------------------------
// 0x004209D0 -- CD audio play command planner
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Batch214PlayPlan {
    From(i32),
    Range(i32, i32),
}

/// Applies the request / current / computed / resume branch tree and updates
/// the resume position for `-2`.
pub fn sub_4209d0_plan(
    request: i32,
    v3: i32,
    computed_start: i32,
    current: i32,
    last_current: i32,
    resume: &mut i32,
) -> Batch214PlayPlan {
    if request == -2 {
        if current != last_current || *resume > v3 {
            *resume = 1;
        }
        Batch214PlayPlan::From(*resume)
    } else if request == -1 {
        if computed_start == v3 {
            Batch214PlayPlan::From(computed_start)
        } else {
            Batch214PlayPlan::Range(computed_start, computed_start + 1)
        }
    } else if request <= v3 {
        if request == v3 {
            Batch214PlayPlan::From(request)
        } else {
            Batch214PlayPlan::Range(request, request + 1)
        }
    } else {
        Batch214PlayPlan::From(1)
    }
}

pub fn sub_4209d0_format(plan: &Batch214PlayPlan) -> String {
    match *plan {
        Batch214PlayPlan::From(track) => format!("play cdaudio from {track}"),
        Batch214PlayPlan::Range(first, last) => {
            format!("play cdaudio from {first} to {last}")
        }
    }
}

// ---------------------------------------------------------------------------
// 0x0041FFA0 -- game music archive selection
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Batch214AudioMode {
    NoAction,
    FastPath3,
    ChooseGame,
}

/// Full gate of `sub_41FFA0`: mode 3 is the fast path; otherwise mode non-zero,
/// `dword_5AEBF8 != 0`, `dword_5CEA80 < 1` and `dword_7C3CFC != 0` pick a game.
pub fn sub_41ffa0_select(
    mode: u32,
    track_flag: u32,
    volume: i32,
    track_len: u32,
) -> Batch214AudioMode {
    if mode == 0 {
        Batch214AudioMode::NoAction
    } else if mode == 3 {
        Batch214AudioMode::FastPath3
    } else if track_flag != 0 && volume < 1 && track_len != 0 {
        Batch214AudioMode::ChooseGame
    } else {
        Batch214AudioMode::NoAction
    }
}

/// Configured game number wins; otherwise `(rng & 0xF) + 1`.
pub fn sub_41ffa0_game_number(configured: u32, rng: u32) -> u32 {
    if configured != 0 {
        configured
    } else {
        (rng & 0xF) + 1
    }
}

pub fn sub_41ffa0_file_name(prefix: &str, number: u32) -> String {
    format!("{prefix}game{number}.asf")
}

// ---------------------------------------------------------------------------
// Tests -- integer / packed-word / IEEE-754 bit assertions only
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batch214_sub_4189f0_rng_flag_and_rival_filter_match_constants() {
        let mut low = 0xB597u16;
        let mut product = 0u32;
        let v1 = sub_4189f0_rng_step(0x04DF_7493, &mut low, &mut product);
        assert_eq!(product, 0xDD39_B1B5);
        assert_eq!(low, 0xB1B5);
        assert_eq!(v1, 0x39B1);
        assert_eq!((100 * v1) >> 16, 22);

        assert_eq!(sub_4189f0_driver_flag(0x39B1, 0, 0), 0x02);
        assert_eq!(sub_4189f0_driver_flag(0x39B1, 0, 0x03), 0x03);
        assert_eq!(sub_4189f0_driver_flag(0x39B1, 1, 0x03), 0x01);
        // Boundary: (100 * v1) >> 16 == 0x45 keeps the bit, 0x46 clears it.
        let at_limit = (0x45u32 << 16).div_ceil(100);
        let over_limit = (0x46u32 << 16).div_ceil(100);
        assert_eq!((100 * at_limit) >> 16, 0x45);
        assert_eq!((100 * over_limit) >> 16, 0x46);
        assert_eq!(sub_4189f0_driver_flag(at_limit, 0, 0), 0x02);
        assert_eq!(sub_4189f0_driver_flag(over_limit, 0, 0x02), 0x00);

        assert!(sub_4189f0_rival_eligible(0, 3));
        assert!(sub_4189f0_rival_eligible(1, 2));
        assert!(!sub_4189f0_rival_eligible(1, 3));
        assert!(!sub_4189f0_rival_eligible(1, 4));
        let flags = [(1, 3), (0, 4), (1, 4), (0, 0)];
        assert_eq!(sub_4189f0_select_last_eligible(&flags), 3);
        assert_eq!(sub_4189f0_select_last_eligible(&[(1, 3), (1, 4)]), 0);
    }

    #[test]
    fn batch214_sub_407cd0_window_offsets_and_tag_copy_match_dump() {
        // pairfinal: dword_65A9D0=1087, dword_661A7C=0.
        let window = sub_407cd0_window(1087, 0);
        assert_eq!(window, 1087);
        assert_eq!(window / 2, 543);
        let mut low = 0xB597u16;
        let mut product = 0u32;
        let v1 = sub_4189f0_rng_step(0x04DF_7493, &mut low, &mut product);
        assert_eq!(v1, 0x39B1);
        assert_eq!(sub_407cd0_offset(v1, window, 3), 3383);
        assert_eq!(sub_407cd0_head_room(window), 724);
        assert_eq!(sub_407cd0_head_room(3), 2);

        let mut low2 = 0xB597u16;
        let mut product2 = 0u32;
        let (v10, nonzero) =
            sub_407cd0_else_step(0x04DF_7493, &mut low2, &mut product2, v1, window, 3);
        assert_eq!(v10, 4470);
        assert_eq!(product2, 0xF197_0EEF);
        assert_eq!(low2, 0x0EEF);
        assert!(nonzero);

        let mut dst = [0u8; 7];
        let src = [0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77];
        sub_407cd0_copy_tag(&mut dst, &src);
        // The first C assignment copies only byte 0; byte 1 is not written.
        assert_eq!(dst, [0x11, 0x00, 0x33, 0x44, 0x55, 0x66, 0x77]);
    }

    #[test]
    fn batch214_sub_46ca20_sample_averages_match_format_shifts() {
        let all_white = [0x7FFF_7FFF; 4];
        // Format 16 shifts red by 11 (0x7FFF >> 11 == 15), so red doubles to 120.
        assert_eq!(sub_46ca20_average(16, &all_white), Some(0x0078_F8F8));
        assert_eq!(sub_46ca20_average(16, &[0xFFFF_FFFF; 4]), Some(0x00F8_F8F8));
        assert_eq!(sub_46ca20_average(15, &all_white), Some(0x00F8_F8F8));
        let pixels32 = [0x0011_2233, 0x0044_5566, 0x0077_8899, 0x00AA_BBCC];
        assert_eq!(sub_46ca20_average(32, &pixels32), Some(0x005D_6E7F));
        assert_eq!(sub_46ca20_average(24, &pixels32), None);
        assert_eq!(sub_46ca20_average(8, &pixels32), None);
        assert_eq!(sub_46ca20_average(32, &[0; 4]), Some(0));
    }

    #[test]
    fn batch214_sub_4307c0_particle_step_uses_dumped_bits() {
        assert_eq!(SUB_4307C0_GRAVITY[1].to_bits(), 0xBEA0_0000);
        assert_eq!(SUB_4307C0_DT.to_bits(), 0x3C80_0000);
        assert_eq!(SUB_4307C0_DAMP.to_bits(), 0x3F7A_E148);
        assert_eq!(SUB_4307C0_FLOOR_PUSH.to_bits(), 0x3E4C_CCCD);

        let mut p = Batch214Particle {
            pos: [0.0, 1.0, 0.0],
            vel: [1.0, 2.0, 3.0],
            floor_y: 0.0,
        };
        assert!(!sub_4307c0_step(&mut p));
        assert_eq!(p.pos[0].to_bits(), 0x3C80_0000);
        assert_eq!(p.pos[1].to_bits(), 0x3F84_0000);
        assert_eq!(p.pos[2].to_bits(), 0x3D40_0000);
        assert_eq!(p.vel[0].to_bits(), 0x3F7A_E148);
        assert_eq!(p.vel[1].to_bits(), 0x3FD8_0000);
        assert_eq!(p.vel[2].to_bits(), 0x403C_28F6);

        let mut bounce = Batch214Particle {
            pos: [0.0, 0.0, 0.0],
            vel: [1.0, -1.0, 0.0],
            floor_y: 0.0,
        };
        assert!(!sub_4307c0_step(&mut bounce));
        assert_eq!(bounce.pos[1].to_bits(), 0xBC80_0000);
        assert_eq!(bounce.vel[1].to_bits(), 0x3F28_0000);

        let mut expire = Batch214Particle {
            pos: [0.0, 0.0, 0.0],
            vel: [0.001, 0.0, 0.0],
            floor_y: 0.0,
        };
        assert!(sub_4307c0_step(&mut expire));
        assert_eq!(expire.pos[1].to_bits(), 0x3E4C_CCCD);
        assert_eq!(expire.floor_y.to_bits(), 0x3E4C_CCCD);
        assert!(expire.vel[0] + expire.vel[0] + expire.vel[0] < 0.02);
    }

    #[test]
    fn batch214_sub_411230_speed_power_and_sign_bits() {
        assert_eq!(SUB_411230_TWO_PLAYER_SCALE.to_bits(), 0x3F86_6666);
        assert_eq!(SUB_411230_TWO_PLAYER_POWER_CAP.to_bits(), 0x3F8C_CCCD);
        assert_eq!(SUB_411230_SPECIAL_SPEED.to_bits(), 0x42A8_0000);

        assert_eq!(
            sub_411230_speed(1.0, false, true, 10.0, 1.0, 100.0).to_bits(),
            84.0f32.to_bits()
        );
        assert_eq!(sub_411230_speed(1.0, false, false, 200.0, 1.0, 50.0), 50.0);
        // v7 > 1 extrapolates: (100 - 67.0545) * 2 + 67.0545 = 132.9455.
        let extrapolated = sub_411230_speed(1.0, false, false, 100.0, 2.0, 1000.0);
        assert!((extrapolated - 132.9455).abs() < 1e-3);
        assert_eq!(sub_411230_speed(1.0, false, false, 50.0, 2.0, 1000.0), 50.0);
        let two_p = sub_411230_speed(1.0, true, false, 50.0, 1.0, 1000.0);
        assert!((two_p - 52.5).abs() < 1e-4);
        assert_eq!(sub_411230_speed(1.0, true, false, 0.0, 1.0, 1000.0), 0.0);

        assert_eq!(sub_411230_power(2.0, 1.0, 0.2, false, false), 0.8f32);
        assert_eq!(sub_411230_power(2.0, 1.0, 1.0, false, false), 1.0f32);
        assert_eq!(
            sub_411230_power(3.0, 1.0, 0.12, true, false).to_bits(),
            SUB_411230_TWO_PLAYER_POWER_CAP.to_bits()
        );
        assert_eq!(
            sub_411230_power(3.0, 1.0, 0.12, true, true).to_bits(),
            1.0f32.to_bits()
        );
        assert_eq!(sub_411230_power(0.5, 1.0, 0.5, false, true), 1.0);

        assert_eq!(sub_411230_flip_sign(0x10, 1, false), 0x90);
        assert_eq!(sub_411230_flip_sign(0x10, 1, true), 0x10);
        assert_eq!(sub_411230_flip_sign(0x90, 0, true), 0x10);
        assert_eq!(sub_411230_flip_sign(0x10, 0, false), 0x10);
    }

    #[test]
    fn batch214_sub_40a680_gates_and_random_switch_match_retail_words() {
        assert!(sub_40a680_entry_gate(0, 0, 1153, true));
        assert!(sub_40a680_entry_gate(0, 0, 1215, true));
        assert!(!sub_40a680_entry_gate(0, 0, 1152, true));
        assert!(!sub_40a680_entry_gate(0, 0, 1216, true));
        assert!(!sub_40a680_entry_gate(1, 0, 1200, true));
        assert!(!sub_40a680_entry_gate(0, 1, 1200, true));
        assert!(!sub_40a680_entry_gate(0, 0, 1200, false));

        assert!(sub_40a680_near_finish(1087, 1085));
        assert!(sub_40a680_near_finish(1087, 1086));
        assert!(!sub_40a680_near_finish(1087, 1084));
        assert!(!sub_40a680_near_finish(1087, 1087));

        // pairfinal dword_853B5C=559 -> 559 & 0xC0 = 0; 576 has 0x40 set.
        assert_eq!(559u32 & 0xC0, 0);
        assert!(sub_40a680_clock_window(559));
        assert!(!sub_40a680_clock_window(576));

        // pairfinal dword_5ABC90[0] = 2.
        let table_value = 2;
        assert_eq!(sub_40a680_switch_index(0, table_value), 2);
        assert_eq!(sub_40a680_switch_index(0x00FF_0000, table_value), 5);
        assert!(!sub_40a680_handled_case(2));
        assert!(!sub_40a680_handled_case(4));
        for index in 5..=8 {
            assert!(sub_40a680_handled_case(index));
        }
        assert!(!sub_40a680_handled_case(9));
        let product = 0x00FF_0000u32;
        let v4 = (product & 0x00FF_FF00) >> 8;
        assert_eq!(v4, 0xFF00);
        assert_eq!(((20 * v4) >> 16) & 3, 3);
    }

    #[test]
    fn batch214_sub_46a370_masks_dispatch_and_projection() {
        assert_eq!(sub_46a370_shared_mask(0x07, 0x06, 0x04), 0x04);
        assert_eq!(SUB_46A370_CX.to_bits(), 0x44F0_0000);
        assert_eq!(SUB_46A370_CY.to_bits(), 0x447F_0000);
        assert_eq!(SUB_46A370_HALF_WIDTH.to_bits(), 0x44B4_DA6E);
        assert_eq!(SUB_46A370_NEG_HALF_WIDTH.to_bits(), 0xC4B4_DA6E);
        assert_eq!(SUB_46A370_ZERO_W.to_bits(), 0x3780_0080);

        assert_eq!(
            sub_46a370_dispatch(0x01, 0x01, true, false, false),
            Batch214QuadPath::MaskedOut
        );
        assert_eq!(
            sub_46a370_dispatch(0x00, 0x00, true, true, true),
            Batch214QuadPath::Projected
        );
        assert_eq!(
            sub_46a370_dispatch(0x00, 0x00, false, true, true),
            Batch214QuadPath::MaskedShader
        );
        assert_eq!(
            sub_46a370_dispatch(0x00, 0x00, false, false, true),
            Batch214QuadPath::ColorMaskedRender
        );
        assert_eq!(
            sub_46a370_dispatch(0x00, 0x00, false, false, false),
            Batch214QuadPath::PlainRender
        );

        let center = sub_46a370_project(1920.0, 1020.0, 2.0);
        assert_eq!(center[0], 0.0);
        assert_eq!(center[1], 0.0);
        assert_eq!(center[2].to_bits(), 0.5f32.to_bits());
        let zero = sub_46a370_project(1920.0, 1020.0, 0.0);
        assert_eq!(zero[0], 0.0);
        assert_eq!(zero[1], 0.0);
        assert_eq!(zero[2], 1.0 / SUB_46A370_ZERO_W);
        let corner = sub_46a370_project(0.0, 0.0, 1.0);
        assert!((corner[0] - (-1920.0f32 / SUB_46A370_HALF_WIDTH)).abs() < 1e-6);
        assert!((corner[1] - (-1020.0f32 / SUB_46A370_NEG_HALF_WIDTH)).abs() < 1e-6);
    }

    #[test]
    fn batch214_sub_40c310_distance_timer_constants() {
        assert!(sub_40c310_close_enough(14.999));
        assert!(!sub_40c310_close_enough(15.0));
        assert!(sub_40c310_slow_enough(6.999, 20.11635));
        assert!(!sub_40c310_slow_enough(7.0, 10.0));
        assert!(!sub_40c310_slow_enough(1.0, 20.11636));
        assert_eq!(SUB_40C310_SLOW_SPEED, 20.116350173950195);
        assert!(sub_40c310_entry_fields(0, 0.5000001));
        assert!(!sub_40c310_entry_fields(0, 0.5));
        assert!(!sub_40c310_entry_fields(1, 1.0));
        assert!(sub_40c310_timer_due(101, 100));
        assert!(!sub_40c310_timer_due(100, 100));
        assert_eq!(sub_40c310_arm_delay(1000), 1024);
        assert_eq!(sub_40c310_trigger_deadline(1000), 1640);
        assert_eq!(sub_40c310_trigger_deadline(u32::MAX), 639);
    }

    #[test]
    fn batch214_sub_4063d0_width_and_center_wrap() {
        assert_eq!(sub_4063d0_half_width(0.0, 0.0, 100.0), 20);
        assert_eq!(sub_4063d0_half_width(10.0, 0.0, 100.0), 20);
        assert_eq!(sub_4063d0_half_width(0.0, 240.0, 300.0), 288);
        assert_eq!(sub_4063d0_half_width(240.0, 0.0, 300.0), 288);
        assert_eq!(SUB_4063D0_MIN_WIDTH, 20);

        // half_word=9 -> negative branch shift -4; positive branch shift +4.
        assert_eq!(sub_4063d0_center_shift(9, 5, 1087, true), 1);
        assert_eq!(sub_4063d0_center_shift(9, 2, 1087, true), 1085);
        assert_eq!(sub_4063d0_center_shift(9, 1085, 1087, false), 2);
        assert_eq!(sub_4063d0_center_shift(9, 1080, 1087, false), 1084);
        assert_eq!(sub_4063d0_center_shift(9, 5, 1087, false), 9);
    }

    #[test]
    fn batch214_sub_40bdf0_swap_maps_and_flag_merge() {
        let seats: Vec<u32> = (0..10).map(sub_40bdf0_seat_to_timer_state).collect();
        assert_eq!(seats, vec![0, 0, 1, 6, 8, 0, 0, 0, 0, 0]);
        let timers: Vec<u32> = (0..10).map(sub_40bdf0_timer_to_seat_state).collect();
        assert_eq!(timers, vec![0, 0, 0, 0, 0, 0, 3, 0, 4, 0]);

        assert_eq!(sub_40bdf0_merge_flags(0xFF, 0x02), 0xFB);
        assert_eq!(sub_40bdf0_merge_flags(0x07, 0x04), 0x05);
        assert_eq!(sub_40bdf0_merge_flags(0x00, 0x02), 0x02);

        let mut ids = [0x10, 0x20, 0x10, 0x30];
        assert_eq!(sub_40bdf0_replace_ids(&mut ids, 0x10, 0x20), 2);
        assert_eq!(ids, [0x20, 0x20, 0x20, 0x30]);
    }

    #[test]
    fn batch214_quad_batch_flags_uv_and_paths() {
        let mut state = Batch214BatchState::default();
        assert_eq!(
            sub_46ac50_batch_toggles(0x0001, 0, 0, &mut state),
            vec![(104, 1)]
        );
        assert_eq!(state.flag104, 1);
        assert_eq!(
            sub_46ac50_batch_toggles(0x0000, 0, 0, &mut state),
            vec![(104, 0)]
        );
        assert_eq!(
            sub_46ac50_batch_toggles(0x0008, 77, 0, &mut state),
            Vec::<(u32, u32)>::new()
        );
        state.flag21 = 77;
        assert_eq!(
            sub_46ac50_batch_toggles(0x0008, 77, 0, &mut state),
            vec![(21, 0)]
        );
        assert_eq!(
            sub_46ac50_batch_toggles(0x0000, 33, 5, &mut state),
            vec![(21, 33), (106, 1)]
        );
        assert_eq!(
            sub_46ac50_batch_toggles(0x0080, 33, 5, &mut state),
            vec![(106, 0)]
        );
        assert_eq!(
            sub_46ac50_batch_toggles(0x0040, 33, 0, &mut state),
            vec![(13, 1)]
        );
        assert_eq!(
            sub_46ac50_batch_toggles(0x0040, 33, 0, &mut state),
            Vec::new()
        );
        assert_eq!(
            sub_46ac50_batch_toggles(0x0000, 33, 0, &mut state),
            vec![(13, 0)]
        );

        let mut blend = Batch214BatchState::default();
        assert_eq!(sub_46ac50_node_blend(Some(9), &mut blend), Some((1, 9)));
        assert_eq!(sub_46ac50_node_blend(Some(9), &mut blend), None);
        assert_eq!(sub_46ac50_node_blend(None, &mut blend), Some((1, 0)));
        assert_eq!(sub_46ac50_node_blend(None, &mut blend), None);

        let src3 = [[0.1, 0.2], [0.3, 0.4], [0.5, 0.6]];
        assert_eq!(sub_46ac50_uv3(false, 4, Some(src3)), None);
        assert_eq!(sub_46ac50_uv3(true, 4, Some(src3)), Some(src3));
        assert_eq!(sub_46ac50_uv3(true, 2, Some(src3)), Some([[0.0, 0.0]; 3]));
        assert_eq!(sub_46ac50_uv3(true, 0, None), Some(SUB_46AC50_DEFAULT_UV3));
        assert_eq!(sub_46ac50_uv3(true, 4, None), Some([[0.0, 0.0]; 3]));

        let src4 = [[0.1, 0.2], [0.3, 0.4], [0.5, 0.6], [0.7, 0.8]];
        assert_eq!(sub_46afa0_uv4(false, 4, Some(src4)), None);
        assert_eq!(sub_46afa0_uv4(true, 4, Some(src4)), Some(src4));
        assert_eq!(sub_46afa0_uv4(true, 2, Some(src4)), Some([[0.0, 0.0]; 4]));
        assert_eq!(sub_46afa0_uv4(true, 0, None), Some(SUB_46AFA0_DEFAULT_UV4));

        assert_eq!(sub_46ac50_blend_alpha(0.0), 1.0);
        assert_eq!(sub_46ac50_blend_alpha(0.5).to_bits(), 0x3F19_999A);
        assert_eq!(sub_46ac50_blend_alpha(1.0).to_bits(), 0x3E4C_CCCD);
        assert_eq!(sub_46ac50_blend_alpha(0.25).to_bits(), 0x3F4C_CCCD);
        assert_eq!(sub_46ac50_blend_alpha(0.0).to_bits(), 0x3F80_0000);
        assert_eq!(sub_46ac50_blend_alpha(1.0).to_bits(), 0x3E4C_CCCD);

        assert_eq!(
            sub_46ac50_draw_path(0x20, [0; 4]),
            Batch214Quad3Path::Sub455870
        );
        assert_eq!(
            sub_46ac50_draw_path(0, [0, 0, 1, 0]),
            Batch214Quad3Path::Sub454CD0
        );
        assert_eq!(
            sub_46ac50_draw_path(0, [0; 4]),
            Batch214Quad3Path::AlphaBlendThen9E8014
        );
        assert_eq!(
            sub_46afa0_draw_path(0x20, [0; 4]),
            Batch214Quad4Path::Sub456000
        );
        assert_eq!(
            sub_46afa0_draw_path(0, [1, 0, 0, 0]),
            Batch214Quad4Path::Sub454E60
        );
        assert_eq!(
            sub_46afa0_draw_path(0, [0; 4]),
            Batch214Quad4Path::AlphaBlendThen9E7FEC
        );

        assert!(sub_46ac50_chain_continues(1, 0x22, 0x22));
        assert!(!sub_46ac50_chain_continues(1, 0x22, 0x23));
        assert!(!sub_46ac50_chain_continues(0, 0x22, 0x22));
        assert!(sub_46afa0_chain_continues(0, 0x22, 0x22));
        assert!(!sub_46afa0_chain_continues(1, 0x22, 0x22));

        assert_eq!(sub_46a9a0_skin_arg(Some(8), 0x1234), Some(0x1234));
        assert_eq!(sub_46a9a0_skin_arg(Some(4), 0x1234), None);
        assert_eq!(sub_46a9a0_skin_arg(None, 0x1234), None);
        assert!(sub_46a9a0_chain_continues(1));
        assert!(!sub_46a9a0_chain_continues(0));
        let mut flag = 1u32;
        assert_eq!(sub_46a9a0_tail_reset(&mut flag), Some((104, 0)));
        assert_eq!(flag, 0);
        assert_eq!(sub_46a9a0_tail_reset(&mut flag), None);

        assert_eq!(
            sub_46a640_draw_path(0x10, None, false, false),
            Batch214Quad4SkinPath::Sub46A370
        );
        assert_eq!(
            sub_46a640_draw_path(0, Some(0x10), true, true),
            Batch214Quad4SkinPath::Sub455750
        );
        assert_eq!(
            sub_46a640_draw_path(0, Some(0x10), false, true),
            Batch214Quad4SkinPath::Sub9E7FECColorMasked
        );
        assert_eq!(
            sub_46a640_draw_path(0, Some(0x10), false, false),
            Batch214Quad4SkinPath::Sub9E7FEC
        );
        assert_eq!(
            sub_46a640_draw_path(0, Some(0), false, false),
            Batch214Quad4SkinPath::Sub455600
        );
        assert_eq!(
            sub_46a640_draw_path(0, None, false, false),
            Batch214Quad4SkinPath::Sub455600
        );
        assert!(sub_46a640_chain_continues(0));
        assert!(!sub_46a640_chain_continues(1));
    }

    #[test]
    fn batch214_sub_414370_slots_mode_and_rotated_ring() {
        let slots = sub_414370_init_slots();
        assert_eq!(slots.first, [-1; 16]);
        for index in 0..16 {
            assert_eq!(slots.pair_left[index], [-1; 4]);
            assert_eq!(slots.pair_right[index], [0; 4]);
        }
        assert_eq!(sub_414370_mode(0, false, 0), (2, 0, Batch214RaceTable::A));
        assert_eq!(sub_414370_mode(6, false, 0), (2, 0, Batch214RaceTable::A));
        assert_eq!(sub_414370_mode(10, true, 0), (2, 0, Batch214RaceTable::B));
        assert_eq!(sub_414370_mode(17, false, 0), (2, 0, Batch214RaceTable::A));
        assert_eq!(sub_414370_mode(7, false, 1), (1, 1, Batch214RaceTable::C));
        assert_eq!(sub_414370_default_flag(0x32), 1);
        assert_eq!(sub_414370_default_flag(0x33), 0);

        let table = [0, 1, 2, 3, 4, 5, 6, 7];
        assert_eq!(sub_414370_rotation(&table, 0, 8), table.to_vec());
        assert_eq!(
            sub_414370_rotation(&table, 0x00FF_0000, 6),
            vec![3, 4, 5, 6, 7, 0]
        );
        assert_eq!(
            sub_414370_rotation(&table, 0x00FF_0000, 0),
            Vec::<i32>::new()
        );
        assert_eq!(sub_414370_rotation(&table, 0x0000_FFFF, 8), table.to_vec());
        assert!(!sub_414370_uses_fast_table(9));
        assert!(sub_414370_uses_fast_table(10));
        assert!(sub_414370_uses_fast_table(18));
        assert!(!sub_414370_uses_fast_table(19));
    }

    #[test]
    fn batch214_sub_408c40_roll_parity_and_wrap() {
        let mut low = 0xB597u16;
        let mut stored = 0u32;
        let (v1, pass) = sub_408c40_roll(0x04DF_7493, &mut low, &mut stored, 2);
        assert_eq!(v1, 0x39B1);
        assert_eq!(stored, 0xDD39_B1B5);
        assert_eq!(low, 0xB1B5);
        assert!(pass);
        let (_, fail) = sub_408c40_roll(1, &mut low, &mut stored, 0xFFFF);
        assert!(!fail);

        assert!(!sub_408c40_parity(0, true));
        assert!(sub_408c40_parity(0, false));
        assert!(sub_408c40_parity(1, true));
        assert!(!sub_408c40_parity(1, false));

        assert_eq!(sub_408c40_shift(8, 10, true), 1);
        assert_eq!(sub_408c40_shift(0, 10, true), 3);
        assert_eq!(sub_408c40_shift(6, 10, true), 9);
        assert_eq!(sub_408c40_shift(1, 10, false), 8);
        assert_eq!(sub_408c40_shift(2, 10, false), 9);
        assert_eq!(sub_408c40_shift(7, 10, false), 4);
    }

    #[test]
    fn batch214_sub_406020_color_block_bits() {
        let normal = sub_406020_color_block(false);
        assert_eq!(
            normal.color,
            [0x3F80_0000, 0x42C8_0000, 0x4348_0000, 0xFFEF_EFFF]
        );
        assert_eq!(normal.field_616, 0);
        assert_eq!(normal.field_628, 1);
        assert_eq!(normal.field_632, 0x40C0_0000);
        assert_eq!(normal.field_632, 6.0f32.to_bits());
        let special = sub_406020_color_block(true);
        assert_eq!(special.color[3], 0xE0DB_E0F0);
        assert_eq!(special.color[..3], normal.color[..3]);
        let fallback = sub_406020_fallback_angle();
        assert_eq!(fallback.0, 0.0);
        assert_eq!(fallback.1.to_bits(), 0x3E75_C28F);
        assert!((fallback.1 - 0.24).abs() < 1e-6);
        // pairfinal snapshot: dword_7C3D4C=0, dword_8287C8=1 -> normal branch.
        assert_eq!(0u32 == 1, false);
        assert_ne!(1u32, 0);
    }

    #[test]
    fn batch214_sub_4199f0_extent_direction_and_lap_window() {
        assert_eq!(sub_4199f0_extent(100.0), 43);
        assert_eq!(sub_4199f0_extent(30.0), 13);
        assert_eq!(sub_4199f0_extent(0.0), 10);
        assert_eq!(sub_4199f0_extent(20.0), 10);

        assert_eq!(sub_4199f0_direction(0, true), -1);
        assert_eq!(sub_4199f0_direction(0, false), 1);
        assert_eq!(sub_4199f0_direction(1, true), 1);
        assert_eq!(sub_4199f0_direction(1, false), -1);

        assert!(sub_4199f0_within(-43, 43));
        assert!(sub_4199f0_within(43, 43));
        assert!(!sub_4199f0_within(-44, 43));
        assert!(sub_4199f0_within(0, 0));

        assert_eq!(sub_4199f0_lap_window(5, 4, 4, 5), (1, 1, 1));
        assert_eq!(sub_4199f0_lap_window(5, 6, 4, 5), (2, 1, 0));
        assert_eq!(sub_4199f0_lap_window(0, 0, 0, 0), (1, 1, 1));
    }

    #[test]
    fn batch214_sub_428290_top_two_insertion_and_square() {
        let mut slots = Vec::new();
        assert!(sub_428290_insert_top(&mut slots, 1, 50, 100));
        assert!(sub_428290_insert_top(&mut slots, 2, 10, 100));
        assert_eq!(
            slots,
            vec![
                Batch214RankCandidate { id: 2, score: 10 },
                Batch214RankCandidate { id: 1, score: 50 },
            ]
        );
        assert!(!sub_428290_insert_top(&mut slots, 3, 70, 100));
        assert!(sub_428290_insert_top(&mut slots, 4, 5, 100));
        assert_eq!(slots.iter().map(|c| c.id).collect::<Vec<_>>(), vec![4, 2]);
        assert!(sub_428290_insert_top(&mut slots, 5, 5, 100));
        assert_eq!(slots.iter().map(|c| c.id).collect::<Vec<_>>(), vec![4, 5]);
        assert!(sub_428290_insert_top(&mut slots, 6, 1, 100));
        assert_eq!(slots.iter().map(|c| c.id).collect::<Vec<_>>(), vec![6, 4]);
        assert!(!sub_428290_insert_top(&mut slots, 7, 5, 100));

        let mut ties = Vec::new();
        assert!(sub_428290_insert_top(&mut ties, 1, 5, 100));
        assert!(sub_428290_insert_top(&mut ties, 2, 5, 100));
        assert!(sub_428290_insert_top(&mut ties, 3, 1, 100));
        assert_eq!(ties.iter().map(|c| c.id).collect::<Vec<_>>(), vec![3, 1]);

        assert!(!sub_428290_insert_top(&mut Vec::new(), 7, 100_000, 100_001));
        assert!(!sub_428290_insert_top(&mut Vec::new(), 8, 5, 5));
        assert_eq!(sub_428290_score_square(7), 49);
        assert_eq!(sub_428290_score_square(100_000), 1_410_065_408);
        assert_eq!(sub_428290_slot_index(0), 0);
        assert_eq!(sub_428290_slot_index(1), 1);
    }

    #[test]
    fn batch214_sub_47cf40_name_and_offset_helpers() {
        assert_eq!(sub_47cf40_field_offset(0), 48);
        assert_eq!(sub_47cf40_field_offset(1), 112);
        assert_eq!(sub_47cf40_field_offset(3), 240);
        assert_eq!(sub_47cf40_field_offset(0x10), 1072);
        assert!(sub_47cf40_name_equal("nfs4", "nfs4"));
        assert!(!sub_47cf40_name_equal("nfs4", "NFS4"));
        assert_eq!(sub_47cf40_result(true, true), 0);
        assert_eq!(sub_47cf40_result(false, true), 5);
        assert_eq!(sub_47cf40_result(false, false), 0);
        assert_eq!(SUB_47CF40_LOOP_TICKS, 15);
    }

    #[test]
    fn batch214_sub_4753b0_sweep_removes_flagged_and_writes_last_payload() {
        let mut items = vec![
            Batch214ListItem {
                flags: 0,
                payload: 1,
            },
            Batch214ListItem {
                flags: 8,
                payload: 2,
            },
            Batch214ListItem {
                flags: 7,
                payload: 3,
            },
            Batch214ListItem {
                flags: 0x18,
                payload: 4,
            },
            Batch214ListItem {
                flags: 4,
                payload: 5,
            },
        ];
        let mut global = 99;
        let mut target = 0;
        let removed = sub_4753b0_sweep(&mut items, Some(&mut target), &mut global);
        assert_eq!(removed, 2);
        assert_eq!(target, 4);
        assert_eq!(global, 99);
        assert_eq!(
            items,
            vec![
                Batch214ListItem {
                    flags: 0,
                    payload: 1
                },
                Batch214ListItem {
                    flags: 7,
                    payload: 3
                },
                Batch214ListItem {
                    flags: 4,
                    payload: 5
                },
            ]
        );
        assert!(sub_4753b0_should_remove(8));
        assert!(sub_4753b0_should_remove(0xFF));
        assert!(!sub_4753b0_should_remove(7));
        assert_eq!(SUB_4753B0_TAIL_CALLS, [0x0047_5C10, 0x0047_3D20]);

        let mut items2 = vec![Batch214ListItem {
            flags: 8,
            payload: 0xAB,
        }];
        let mut global2 = 0;
        assert_eq!(sub_4753b0_sweep(&mut items2, None, &mut global2), 1);
        assert_eq!(global2, 0xAB);
        assert!(items2.is_empty());
    }

    #[test]
    fn batch214_sub_47c870_and_47cc50_pairwise_copy_and_states() {
        assert_eq!(
            batch214_pairwise_cstring(b"abc\0tail"),
            vec![b'a', b'b', b'c', 0]
        );
        assert_eq!(batch214_pairwise_cstring(b"A\0B"), vec![b'A', 0]);
        assert_eq!(batch214_pairwise_cstring(b"\0"), vec![0]);
        assert_eq!(batch214_pairwise_cstring(b"AB"), vec![b'A', b'B', 0]);
        assert_eq!(batch214_pairwise_cstring(b"ABCD\0"), b"ABCD\0".to_vec());
        assert_eq!(batch214_pairwise_cstring(b"ABCDE\0"), b"ABCDE\0".to_vec());

        assert_eq!(sub_47c870_confirm(1, 1, false, false), (true, 0));
        assert_eq!(sub_47c870_confirm(1, 2, false, false), (false, 0));
        assert_eq!(sub_47c870_confirm(1, 0, true, true), (true, 5));
        assert_eq!(sub_47c870_confirm(1, 0, true, false), (true, 0));
        assert_eq!(sub_47c870_confirm(1, 0, false, true), (false, 0));
        assert_eq!(sub_47c870_confirm(3, 0, false, false), (true, 0));
        assert_eq!(sub_47c870_confirm(2, 0, true, true), (false, 0));
        assert_eq!(SUB_47C870_LOOP_TICKS, 15);

        assert_eq!(sub_47cc50_commit(false, true), (false, 0));
        assert_eq!(sub_47cc50_commit(true, true), (true, 5));
        assert_eq!(sub_47cc50_commit(true, false), (true, 0));
        assert_eq!(sub_47cc50_escape(), (true, 0));
        assert_eq!(SUB_47CC50_RESUME_MODE, 2);
        assert_eq!(SUB_47CC50_WORD_82650C, 0);
    }

    #[test]
    fn batch214_sub_479cf0_message_ids_and_fallback_byte() {
        let table = [
            (0x39, 611),
            (0x1C, 612),
            (0x52, 613),
            (0x53, 614),
            (0x47, 615),
            (0x4F, 616),
            (0x49, 617),
            (0x51, 618),
            (0x48, 619),
            (0x50, 620),
            (0x4B, 621),
            (0x4D, 622),
            (0x0E, 623),
            (0x0F, 624),
            (0x4C, 591),
        ];
        for (code, id) in table {
            let v = (0xABu32 << 24) | (code << 8) | 0xCD;
            assert_eq!(sub_479cf0_message_id(v), Some(id));
        }
        assert_eq!(sub_479cf0_message_id(0), None);
        assert_eq!(sub_479cf0_message_id(0x0039_AB00), None);
        assert_eq!(sub_479cf0_fallback_byte(0x4100_0000), b'A');
        assert_eq!(sub_479cf0_fallback_byte(0x0041_0000), 0);
        assert_eq!(sub_479cf0_fallback_byte(0xFF00_0000), 0xFF);
        assert_eq!(batch214_pairwise_cstring(b"menu\0"), b"menu\0".to_vec());
    }

    #[test]
    fn batch214_sub_418310_direction_and_wrap_arithmetic() {
        let threshold = 13.4109;
        assert_eq!(sub_418310_direction(false, 0, false, 0.0, threshold), 1);
        assert_eq!(sub_418310_direction(false, 1, true, 99.0, threshold), 1);
        assert_eq!(sub_418310_direction(true, 1, true, 13.4, threshold), 1);
        assert_eq!(sub_418310_direction(true, 1, true, 13.5, threshold), -1);
        assert_eq!(sub_418310_direction(true, 1, false, 1.0, threshold), -1);
        assert_eq!(sub_418310_direction(true, 0, true, 99.0, threshold), 1);
        assert_eq!(sub_418310_direction(true, 0, false, 13.4, threshold), -1);
        assert_eq!(sub_418310_direction(true, 0, false, 13.5, threshold), 1);

        assert_eq!(sub_418310_initial_step(1), 151);
        assert_eq!(sub_418310_initial_step(-1), -151);
        assert_eq!(sub_418310_next_step(151, 1), 171);
        assert_eq!(sub_418310_next_step(-151, -1), -171);
        assert_eq!(sub_418310_delta(151, true), 151);
        assert_eq!(sub_418310_delta(151, false), -151);

        assert_eq!(sub_418310_wrap(1085, 151, 1087), 149);
        assert_eq!(sub_418310_wrap(10, -151, 1087), 946);
        assert_eq!(sub_418310_wrap(10, -20, 1087), 1077);
        assert_eq!(sub_418310_wrap(0, 0, 1087), 0);
    }

    #[test]
    fn batch214_sub_401940_header_counters_and_codes() {
        let header = sub_401940_new_header(0x1234);
        assert_eq!(header.first, 1);
        assert_eq!(header.start, 0x1234);
        assert_eq!(header.mask, 0x00FF_FFFF);
        assert_eq!(header.list_count, 0);
        assert_eq!(header.field_25, 0);

        let mut slots = [0u32; 30];
        assert!(sub_401940_counters(0, &mut slots));
        assert_eq!(slots[6], 1);
        assert_eq!(slots[12], 0);
        assert!(sub_401940_counters(1, &mut slots));
        assert_eq!(slots[7], 1);
        assert_eq!(slots[12], 1);
        assert!(sub_401940_counters(3, &mut slots));
        assert_eq!(slots[9], 1);
        assert_eq!(slots[12], 1);
        assert!(!sub_401940_counters(30, &mut slots));

        assert_eq!(sub_401940_select_code(0, 0), 6);
        assert_eq!(sub_401940_select_code(2, 1), 6);
        assert_eq!(sub_401940_select_code(1, 0), 4);
        assert_eq!(sub_401940_select_code(1, 1), 5);
        assert_eq!(sub_401940_set_flag(0x80), 0x90);
        assert_eq!(SUB_401940_LIST_COUNT_SLOT, 15);
        assert_eq!(SUB_401940_FIELD_10_SLOT, 10);
        assert_eq!(SUB_401940_FIELD_1772, 1);
    }

    #[test]
    fn batch214_sub_442130_and_4421e0_gates_and_slot_flag() {
        assert!(!sub_442130_gate(-1, 1));
        assert!(!sub_442130_gate(0, 0));
        assert!(sub_442130_gate(0, 1));
        assert!(sub_442130_gate(5, 2));
        assert_eq!(sub_442130_mark_found(true, true), 1);
        assert_eq!(sub_442130_mark_found(true, false), 0);
        assert_eq!(sub_442130_mark_found(false, true), 0);
        assert_eq!(sub_4421e0_mark(true), 1);
        assert_eq!(sub_4421e0_mark(false), 0);
        assert_eq!(SUB_442130_RETURN, 2);
        assert_eq!(SUB_442130_SLOT_OFFSET, 262);
    }

    #[test]
    fn batch214_sub_45e4c0_accepts_eleven_byte_header() {
        assert!(sub_45e4c0_accept(true, true, 11));
        assert!(!sub_45e4c0_accept(true, true, 10));
        assert!(!sub_45e4c0_accept(true, true, 12));
        assert!(!sub_45e4c0_accept(false, true, 11));
        assert!(!sub_45e4c0_accept(true, false, 11));
        assert_eq!(sub_45e4c0_saved_value(0x1234, true), 0x1234);
        assert_eq!(sub_45e4c0_saved_value(0x1234, false), 0);
        assert_eq!(SUB_45E4C0_HEADER_LENGTH, 11);
    }

    #[test]
    fn batch214_sub_47f990_binding_constants_and_callbacks() {
        assert_eq!(SUB_47F990_DEAD_CANCEL_CALLBACK, 0x0047_F3C0);
        assert_eq!(SUB_47F990_CLEAR_BYTES, 236);
        assert_eq!(SUB_47F990_FLAG_726BB4, 1);
        assert_eq!(sub_47f990_joystick_callback(true), 0x0047_F940);
        assert_eq!(sub_47f990_joystick_callback(false), 0x0047_F8F0);
        for (index, va) in SUB_47F990_SLIDER_GLOBALS.iter().enumerate() {
            assert_eq!(*va, 0x0072_66C8 + index as u32 * 4);
        }
        assert_eq!(SUB_47F990_SLIDER_GLOBALS[7], 0x0072_66E4);
    }

    #[test]
    fn batch214_sub_4648b0_visibility_and_flag_bit() {
        assert_eq!(sub_4648b0_visibility(false, false), [false, true, true]);
        assert_eq!(sub_4648b0_visibility(false, true), [false, true, false]);
        assert_eq!(sub_4648b0_visibility(true, false), [true, false, true]);
        assert_eq!(sub_4648b0_visibility(true, true), [true, false, false]);
        assert_eq!(sub_4648b0_set_flag_bit(0x00, true), 0x80);
        assert_eq!(sub_4648b0_set_flag_bit(0x80, false), 0x00);
        assert_eq!(sub_4648b0_set_flag_bit(0x7F, true), 0xFF);
        assert_eq!(sub_4648b0_set_flag_bit(0xFF, false), 0x7F);
        assert_eq!(
            SUB_4648B0_CALLBACKS,
            [0x0046_4670, 0x0054_1270, 0x0046_4550]
        );
    }

    #[test]
    fn batch214_sub_464480_negative_time_and_seek_sentinel() {
        assert_eq!(sub_464480_time_arg(1234), -1234.0);
        assert_eq!(sub_464480_time_arg(0), -0.0);
        assert!(sub_464480_time_arg(0).is_sign_negative());
        assert!(sub_464480_time_arg(5).is_sign_negative());
        assert_eq!(sub_464480_status(-1), 0);
        assert_eq!(sub_464480_status(0), 1);
        assert_eq!(sub_464480_status(5), 1);
        assert_eq!(sub_464480_status(i64::MIN), 1);
    }

    #[test]
    fn batch214_sub_4610e0_slot_offsets_and_init_constants() {
        assert_eq!(
            sub_4610e0_slot_offsets(3),
            vec![(0, 0), (1288, 1), (2576, 2)]
        );
        assert_eq!(SUB_4610E0_STRIDE, 1288);
        assert_eq!(SUB_4610E0_INDEX_OFFSET, 488);
        assert_eq!(SUB_4610E0_ENTITY_COLOR, 0x44FA_0000);
        assert_eq!(SUB_4610E0_ENTITY_COLOR, 2000.0f32.to_bits());
        assert_eq!(sub_4610e0_init_flags(), (1, 0));
        assert!(sub_4610e0_slot_offsets(0).is_empty());
    }

    #[test]
    fn batch214_sub_452750_stat_update_keeps_best_last_and_total() {
        let mut slot = Batch214StatSlot::new();
        assert_eq!(slot.best, -1);
        sub_452750_update(&mut slot, 10, 1.5, 0.25);
        assert_eq!(slot.best, 10);
        assert_eq!(slot.best_value, 1.5);
        assert_eq!(slot.last, 10);
        assert_eq!(slot.last_value, 1.5);
        assert_eq!(slot.total, 0.25);

        sub_452750_update(&mut slot, 15, 2.0, 0.5);
        assert_eq!(slot.best, 10);
        assert_eq!(slot.best_value, 1.5);
        assert_eq!(slot.last, 15);
        assert_eq!(slot.last_value, 2.0);
        assert_eq!(slot.total, 0.75);

        sub_452750_update(&mut slot, 10, 3.0, 0.25);
        assert_eq!(slot.best, 10);
        assert_eq!(slot.best_value, 3.0);
        assert_eq!(slot.last_value, 3.0);
        assert_eq!(slot.total, 1.0);

        sub_452750_update(&mut slot, 5, 4.0, 0.25);
        assert_eq!(slot.best, 5);
        assert_eq!(slot.best_value, 4.0);
        assert_eq!(slot.total, 1.25);
        assert!(sub_452750_success(1));
        assert!(!sub_452750_success(0));
    }

    #[test]
    fn batch214_sub_429ac0_slot_stride_and_weight_sum() {
        assert_eq!(sub_429ac0_slot_base(0), 0);
        assert_eq!(sub_429ac0_slot_base(1), 49);
        assert_eq!(sub_429ac0_slot_base(3), 147);
        let mut words = vec![0i32; 300];
        let base = sub_429ac0_slot_base(1);
        words[base] = 3;
        words[base + 5] = 7;
        words[base + 10] = 11;
        words[base + 15] = 99;
        assert_eq!(sub_429ac0_sum_stride5(&words, base, 3), Some(21));
        assert_eq!(sub_429ac0_sum_stride5(&words, base, 0), Some(0));
        assert_eq!(sub_429ac0_sum_stride5(&words, base, 4), Some(120));
        assert_eq!(sub_429ac0_sum_stride5(&words, base, 61), None);
        assert_eq!(sub_429ac0_copy_entry(&[9, 8, 7], 2), Some(7));
        assert_eq!(sub_429ac0_copy_entry(&[9, 8, 7], 3), None);
        let mut wrapping = vec![0i32; 10];
        wrapping[0] = i32::MAX;
        wrapping[5] = 2;
        assert_eq!(sub_429ac0_sum_stride5(&wrapping, 0, 2), Some(i32::MIN + 1));
    }

    #[test]
    fn batch214_sub_468bd0_cursor_text_and_enter_actions() {
        let kinds = [0u8, 4, 4, 6, 0];
        assert_eq!(sub_468bd0_move(0, 5, &kinds, 1), (3, 3));
        assert_eq!(sub_468bd0_move(3, 5, &kinds, 1), (4, 1));
        assert_eq!(sub_468bd0_move(0, 5, &kinds, -1), (4, 1));
        assert_eq!(sub_468bd0_move(0, 2, &[4, 4], 1), (0, 2));
        assert_eq!(sub_468bd0_move(3, 0, &kinds, 1), (3, 0));

        assert_eq!(sub_468bd0_text_limit(0), 7);
        assert_eq!(sub_468bd0_text_limit(1), 31);
        assert_eq!(sub_468bd0_text_limit(2), 7);
        assert_eq!(sub_468bd0_backspace(5), Some(4));
        assert_eq!(sub_468bd0_backspace(0), None);

        assert_eq!(
            sub_468bd0_enter(-1, 14, false),
            Batch214EnterAction::SetSlot(-1)
        );
        assert_eq!(
            sub_468bd0_enter(2, 7, false),
            Batch214EnterAction::ToggleWord46
        );
        assert_eq!(
            sub_468bd0_enter(2, 14, false),
            Batch214EnterAction::SetSlot(2)
        );
        assert_eq!(
            sub_468bd0_enter(2, 6, true),
            Batch214EnterAction::Activate(1)
        );
        assert_eq!(
            sub_468bd0_enter(2, 6, false),
            Batch214EnterAction::Activate(3)
        );
        assert_eq!(sub_468bd0_enter(2, 0, true), Batch214EnterAction::Ignore);
        assert_eq!(sub_468bd0_reselect_len(2, 2, 9), None);
        assert_eq!(sub_468bd0_reselect_len(2, 3, 9), Some(9));

        assert_eq!(sub_468bd0_char_input(14, 0, 6, true, false), Some((7, 6)));
        assert_eq!(sub_468bd0_char_input(14, 0, 7, true, false), None);
        assert_eq!(
            sub_468bd0_char_input(14, 1, 30, true, false),
            Some((31, 30))
        );
        assert_eq!(sub_468bd0_char_input(14, 1, 31, true, false), None);
        assert_eq!(sub_468bd0_char_input(14, 0, 3, false, false), None);
        assert_eq!(sub_468bd0_char_input(0, 0, 0, true, false), None);
        assert_eq!(sub_468bd0_char_input(14, 0, 3, true, true), Some((1, 0)));
        assert_eq!(sub_468bd0_clear_text(14), Some(0));
        assert_eq!(sub_468bd0_clear_text(6), None);
        assert_eq!(sub_468bd0_escape(), -1);
    }

    #[test]
    fn batch214_sub_4209d0_play_commands_and_plan_branches() {
        let mut resume = 0;
        assert_eq!(
            sub_4209d0_plan(-2, 0, 0, 3, 3, &mut resume),
            Batch214PlayPlan::From(0)
        );
        assert_eq!(resume, 0);
        assert_eq!(
            sub_4209d0_plan(-2, 0, 0, 4, 3, &mut resume),
            Batch214PlayPlan::From(1)
        );
        assert_eq!(resume, 1);
        resume = 5;
        assert_eq!(
            sub_4209d0_plan(-2, 2, 0, 3, 3, &mut resume),
            Batch214PlayPlan::From(1)
        );
        assert_eq!(resume, 1);

        assert_eq!(
            sub_4209d0_plan(-1, 5, 5, 0, 0, &mut resume),
            Batch214PlayPlan::From(5)
        );
        assert_eq!(
            sub_4209d0_plan(-1, 5, 4, 0, 0, &mut resume),
            Batch214PlayPlan::Range(4, 5)
        );
        assert_eq!(
            sub_4209d0_plan(2, 5, 0, 0, 0, &mut resume),
            Batch214PlayPlan::Range(2, 3)
        );
        assert_eq!(
            sub_4209d0_plan(3, 5, 0, 0, 0, &mut resume),
            Batch214PlayPlan::Range(3, 4)
        );
        assert_eq!(
            sub_4209d0_plan(5, 5, 0, 0, 0, &mut resume),
            Batch214PlayPlan::From(5)
        );
        assert_eq!(
            sub_4209d0_plan(6, 5, 0, 0, 0, &mut resume),
            Batch214PlayPlan::From(1)
        );

        assert_eq!(
            sub_4209d0_format(&Batch214PlayPlan::From(5)),
            "play cdaudio from 5"
        );
        assert_eq!(
            sub_4209d0_format(&Batch214PlayPlan::Range(5, 6)),
            "play cdaudio from 5 to 6"
        );
    }

    #[test]
    fn batch214_sub_41ffa0_audio_mode_and_file_name() {
        assert_eq!(sub_41ffa0_select(0, 1, 0, 10), Batch214AudioMode::NoAction);
        assert_eq!(sub_41ffa0_select(3, 0, 0, 10), Batch214AudioMode::FastPath3);
        assert_eq!(
            sub_41ffa0_select(1, 1, 0, 10),
            Batch214AudioMode::ChooseGame
        );
        assert_eq!(sub_41ffa0_select(1, 0, 0, 10), Batch214AudioMode::NoAction);
        assert_eq!(sub_41ffa0_select(1, 1, 1, 10), Batch214AudioMode::NoAction);
        assert_eq!(sub_41ffa0_select(1, 1, 0, 0), Batch214AudioMode::NoAction);
        assert_eq!(
            sub_41ffa0_select(2, 1, 0, 10),
            Batch214AudioMode::ChooseGame
        );

        assert_eq!(sub_41ffa0_game_number(7, 0), 7);
        assert_eq!(sub_41ffa0_game_number(0, 0), 1);
        assert_eq!(sub_41ffa0_game_number(0, 0xF), 16);
        assert_eq!(sub_41ffa0_game_number(0, 0x1234), 5);
        assert_eq!(sub_41ffa0_file_name("C:/data/", 5), "C:/data/game5.asf");
        assert_eq!(sub_41ffa0_file_name("", 1), "game1.asf");
    }
}
