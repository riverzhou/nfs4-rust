//! Complete retail models for 30 partial ledger rows in `0x004D0000..0x00520000`.
//!
//! Each model was re-derived from the decompiled C listing and the x86
//! instruction stream of its retail function.  The models preserve branch
//! conditions, field offsets, literal constants, call order and arguments of
//! the original; every function has a fresh test below.

#![allow(dead_code, clippy::too_many_arguments)]

/// One external call in a model: retail target address plus integer/bit args.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ev {
    pub target: u32,
    pub args: Vec<i32>,
}

fn ev(target: u32, args: &[i32]) -> Ev {
    Ev {
        target,
        args: args.to_vec(),
    }
}

fn fb(value: f32) -> i32 {
    value.to_bits() as i32
}

// ---------------------------------------------------------------------------
// 0x00510890 - take the basename after the last backslash and dispatch it
// ---------------------------------------------------------------------------

/// `sub_510890`: `strrchr(a2, '\\')` selects the suffix (or the whole path);
/// `strncpy(buf, suffix, 29)` zero-pads the 29-byte scratch buffer and
/// `sub_5108F0(a1, buf, a3)` is called with the original `a1`/`a3`.
pub fn sub_510890_upgrade(
    a1: i32,
    path: &str,
    a3: i32,
    buf: &mut [u8; 29],
    mut dispatch: impl FnMut(i32, &str, i32) -> i32,
) -> i32 {
    let suffix = match path.rfind('\\') {
        Some(index) => &path[index + 1..],
        None => path,
    };
    buf.fill(0);
    let bytes = suffix.as_bytes();
    let count = bytes.len().min(29);
    buf[..count].copy_from_slice(&bytes[..count]);
    let end = buf.iter().position(|b| *b == 0).unwrap_or(29);
    let copied = std::str::from_utf8(&buf[..end]).unwrap_or("");
    dispatch(a1, copied, a3)
}

// ---------------------------------------------------------------------------
// 0x0050F4F0 / 0x0050F3C0 - timeout-gated handlers with the common tail
// ---------------------------------------------------------------------------

/// `flt_5BEC78` is indexed as a float array by `12 * key + 4 * selector`.
pub fn sub_50f4f0_threshold_index(key: i32, selector: i32) -> i32 {
    12 * key + 4 * selector
}

/// Shared tail for `sub_50F4F0` / `sub_50F3C0`: `sub_4EFE80`,
/// `sub_4F0080`, `sub_4F0190(dword_686370)`, state dispatch, `sub_4EFF00`,
/// conditional `sub_522F70(pair.x, pair.y)` and `sub_4EFEA0` with
/// `time_field - flt_86FA94`.
fn sub_50f4_tail(
    time_field: f32,
    flt_86fa94: f32,
    key: i32,
    global_8287c8: i32,
    collected: (i32, i32),
    lighting_flag: i32,
    events: &mut Vec<Ev>,
) {
    events.push(ev(0x4F0080, &[]));
    events.push(ev(0x4F0190, &[lighting_flag]));
    events.push(ev(0x4EFF00, &[]));
    if global_8287c8 == 0 {
        events.push(ev(0x522F70, &[collected.0, collected.1]));
    }
    events.push(ev(0x4EFEA0, &[key, fb(time_field - flt_86fa94)]));
}

#[derive(Clone, Debug, Default)]
pub struct Sub50f4f0State {
    /// `byte_ [a1 + 4]`.
    pub active: bool,
    /// `dword_ [a1 + 492]`.
    pub transition: i32,
    /// `flt_ [a1 + 496]`, always cleared before the timer query.
    pub time_field: f32,
}

/// `sub_50F4F0`: active gate, timer query, timeout compare, then the
/// `1 -> 0..=3` transition switch (`sub_522AD0`) and the shared tail.
/// Returns whether the body ran.
pub fn sub_50f4f0_upgrade(
    state: &mut Sub50f4f0State,
    state_index: i32,
    key: i32,
    selector: i32,
    timer: f64,
    threshold: f32,
    lighting_flag: i32,
    global_8287c8: i32,
    collected: (i32, i32),
    flt_86fa94: f32,
    events: &mut Vec<Ev>,
) -> bool {
    if !state.active {
        return false;
    }
    let _ = (state_index, selector);
    state.time_field = 0.0;
    events.push(ev(0x4E9830, &[key]));
    // fcomp + `ja` skips only when timer is strictly greater; unordered runs.
    if timer > f64::from(threshold) {
        return false;
    }
    state.transition = 1;
    events.push(ev(0x4EFE80, &[]));
    match state.transition {
        0..=3 => events.push(ev(0x522AD0, &[state.transition])),
        _ => {}
    }
    events.push(ev(0x4F0080, &[]));
    events.push(ev(0x4F0190, &[lighting_flag]));
    events.push(ev(0x4EFF00, &[]));
    if global_8287c8 == 0 {
        events.push(ev(0x522F70, &[collected.0, collected.1]));
    }
    events.push(ev(0x4EFEA0, &[key, fb(state.time_field - flt_86fa94)]));
    true
}

#[derive(Clone, Debug, Default)]
pub struct Sub50f3c0State {
    pub active: bool,
    /// `dword_ [a1 + 824]`, result of `sub_50EF80`.
    pub transition: i32,
    /// `flt_ [a1 + 828]`.
    pub time_field: f32,
}

/// `sub_50F3C0`: same gate as `sub_50F4F0`, but the transition comes from
/// `sub_50EF80(key, state, &time_field)`; results 0/1 call `sub_461B40`,
/// 2/3 call `sub_461B70`, others call neither.
pub fn sub_50f3c0_upgrade(
    state: &mut Sub50f3c0State,
    key: i32,
    selector: i32,
    timer: f64,
    threshold: f32,
    lighting_flag: i32,
    global_8287c8: i32,
    collected: (i32, i32),
    flt_86fa94: f32,
    mut probe: impl FnMut(i32, &mut f32) -> i32,
    events: &mut Vec<Ev>,
) -> bool {
    if !state.active {
        return false;
    }
    let _ = selector;
    state.time_field = 0.0;
    events.push(ev(0x4E9830, &[key]));
    if timer > f64::from(threshold) {
        return false;
    }
    state.transition = probe(key, &mut state.time_field);
    events.push(ev(0x4EFE80, &[]));
    match state.transition {
        0 | 1 => events.push(ev(0x461B40, &[state.transition])),
        2 | 3 => events.push(ev(0x461B70, &[state.transition])),
        _ => {}
    }
    sub_50f4_tail(
        state.time_field,
        flt_86fa94,
        key,
        global_8287c8,
        collected,
        lighting_flag,
        events,
    );
    true
}

// ---------------------------------------------------------------------------
// 0x005131B0 - render-state transition with early-exit probes
// ---------------------------------------------------------------------------

/// `sub_5131B0`: first `sub_511DF0(a1, a2)`.  A probe in the
/// `dword_661958[a1]` table takes precedence; otherwise `dword_661950[a1]`
/// is read.  Equal current state returns immediately.  Otherwise `a2 == 31`
/// sets state 31 through `sub_43DC80`, all other codes call
/// `sub_43DB90(a1, a2)` then `sub_43DC80(a1, 0)`.  `sub_4414E0(a2, a1)` is
/// always followed by `sub_43A740(a1)` when `a2 == 9` (its value is returned).
pub fn sub_5131b0_upgrade(
    a1: i32,
    a2: i32,
    first_table: Option<i32>,
    second_table: Option<i32>,
    transition_result: i32,
    after_mode9: i32,
    events: &mut Vec<Ev>,
) -> i32 {
    events.push(ev(0x511DF0, &[a1, a2]));
    let result = if let Some(current) = first_table {
        current
    } else if let Some(current) = second_table {
        if current == a2 {
            return current;
        }
        current
    } else {
        0
    };
    if result == a2 {
        return result;
    }
    if a2 == 31 {
        events.push(ev(0x43DC80, &[a1, 31]));
    } else {
        events.push(ev(0x43DB90, &[a1, a2]));
        events.push(ev(0x43DC80, &[a1, 0]));
    }
    events.push(ev(0x4414E0, &[a2, a1]));
    if a2 == 9 {
        events.push(ev(0x43A740, &[a1]));
        return after_mode9;
    }
    transition_result
}

// ---------------------------------------------------------------------------
// 0x00511270 - two-point threshold gate with deadline notification
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct Sub511270Globals {
    pub x_ref: i32,
    pub y_ref: i32,
    pub z_ref: i32,
    pub deadline: i32,
    pub clock: i32,
    pub clear_pending: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub511270Sample {
    pub v4: i32,
    pub v5: i32,
    pub v6: i32,
}

/// `sub_511270`: `|v4 - dword_829064| <= 1 && |v5 - dword_829068| <= 1 &&
/// dword_82906C == v6` selects the deadline branch (`dword_829060 != 0 &&
/// dword_9E6D54 >= dword_829060` calls `sub_511210`); every other sample calls
/// `sub_511240`.  A non-zero deadline clears `dword_8ADBF4` and its
/// `sub_46CFD0` return overrides the result.
pub fn sub_511270_upgrade(
    globals: &mut Sub511270Globals,
    sample: Sub511270Sample,
    clock_9e6d54: i32,
    call_511210_result: i32,
    call_511240_result: i32,
    call_46cfd0_result: i32,
    events: &mut Vec<Ev>,
) -> i32 {
    events.push(ev(0x51A360, &[]));
    events.push(ev(0x46D730, &[]));
    let dx = sample.v4.wrapping_sub(globals.x_ref).wrapping_abs();
    let dy = sample.v5.wrapping_sub(globals.y_ref).wrapping_abs();
    let mut result;
    if dx <= 1 && dy <= 1 && globals.z_ref == sample.v6 {
        result = globals.z_ref;
        if globals.deadline != 0 && clock_9e6d54 >= globals.deadline {
            events.push(ev(0x511210, &[]));
            result = call_511210_result;
        }
    } else {
        events.push(ev(0x511240, &[]));
        result = call_511240_result;
    }
    if globals.deadline != 0 {
        globals.clear_pending = 0;
        events.push(ev(0x46CFD0, &[]));
        result = call_46cfd0_result;
    }
    result
}

// ---------------------------------------------------------------------------
// 0x004F6DD0 - accumulate three rotation magnitudes and compose matrices
// ---------------------------------------------------------------------------

/// `0x37FBA882` bits = the smallest accepted magnitude (`~3.0000001e-5`).
pub const SUB_4F6DD0_EPS_BITS: u32 = 0x37FB_A882;

/// `sub_4F6DD0`: rejects when `|a2|+|a3|+|a4|` is bit-smaller than
/// `0x37FBA882` (without touching `accum` or `out`), otherwise adds the sum
/// to `*accum`.  The matrix is `Y⁻¹(a3)`; when `|a2|` is above the threshold
/// it is left-multiplied by `X⁻¹(a2)`; when `|a4|` is above the threshold the
/// result is right-multiplied by `Z⁻¹(a4)`.
pub fn sub_4f6dd0_upgrade(a2: f32, a3: f32, a4: f32, accum: &mut f32, out: &mut [f32; 9]) -> bool {
    let abs2 = a2.abs();
    let abs3 = a3.abs();
    let abs4 = a4.abs();
    let sum = abs2 + abs3 + abs4;
    if sum.to_bits() < SUB_4F6DD0_EPS_BITS {
        return false;
    }
    *accum += sum;
    let mut matrix = nfs4_engine::retail_math::retail_rotation_y_inverse(a3);
    if abs2.to_bits() > SUB_4F6DD0_EPS_BITS {
        matrix = nfs4_engine::retail_math::retail_mat3_mul(
            nfs4_engine::retail_math::retail_rotation_x_inverse(a2),
            matrix,
        );
    }
    if abs4.to_bits() > SUB_4F6DD0_EPS_BITS {
        matrix = nfs4_engine::retail_math::retail_mat3_mul(
            matrix,
            nfs4_engine::retail_math::retail_rotation_z_inverse(a4),
        );
    }
    *out = matrix;
    true
}

// ---------------------------------------------------------------------------
// 0x004F6EF0 - step a rotating matrix with size-dependent quantization
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct Sub4f6ef0State {
    pub active: bool,
    /// Matrix at `[a1 + 0x34]`.
    pub matrix: [f32; 9],
    /// Fields `[a1 + 0x58]`, `[a1 + 0x5c]`, `[a1 + 0x60]`.
    pub v22_24: [f32; 3],
    /// `flt_ [a1 + 0x8c]` accumulated magnitude.
    pub accum: f32,
    /// `byte_ [a1 + 0x88]` countdown.
    pub counter: u8,
}

/// `sub_4F6EF0`: requires `byte4 != 0 && dword_853B64 <= dword_853B5C`.
/// `size == 64` picks `1/64`, `size == 32` picks `1/32`; the other arm divides
/// `1.0` by the stale stack slot (passed as `stale_divisor`).
/// The scaled `(v22,v23,v24)` vector updates `accum` and the temporary
/// matrix; on success it is right-multiplied into the state matrix.  When
/// `accum > 0.03125` (double) or `--counter == 0`, the matrix is resampled
/// with `sub_5076B0(matrix, 10)`, `counter = size as u8`, `accum = 0`.
/// `sub_4F3640` is called at the end of every running path.
pub fn sub_4f6ef0_upgrade(
    state: &mut Sub4f6ef0State,
    size: i32,
    stale_divisor: f32,
    tick_start: i32,
    tick_end: i32,
    events: &mut Vec<Ev>,
) -> bool {
    if !state.active || tick_start > tick_end {
        return false;
    }
    let quantize = match size {
        64 => 0.015_625_f32,
        32 => 0.031_25_f32,
        _ => 1.0_f32 / stale_divisor,
    };
    let scaled = [
        state.v22_24[0] * quantize,
        state.v22_24[1] * quantize,
        state.v22_24[2] * quantize,
    ];
    let mut temporary = [0.0_f32; 9];
    events.push(ev(0x4F6DD0, &[fb(scaled[0]), fb(scaled[1]), fb(scaled[2])]));
    if sub_4f6dd0_upgrade(
        scaled[0],
        scaled[1],
        scaled[2],
        &mut state.accum,
        &mut temporary,
    ) {
        state.matrix = nfs4_engine::retail_math::retail_mat3_mul(state.matrix, temporary);
        events.push(ev(0x54B9E0, &[]));
        if state.accum > 0.031_25_f32 {
            events.push(ev(0x5076B0, &[10]));
            state.counter = size as u8;
            state.accum = 0.0;
        } else {
            state.counter = state.counter.wrapping_sub(1);
            if state.counter == 0 {
                events.push(ev(0x5076B0, &[10]));
                state.counter = size as u8;
                state.accum = 0.0;
            }
        }
    }
    events.push(ev(0x4F3640, &[]));
    true
}

// ---------------------------------------------------------------------------
// 0x004E9880 - three-axis spherical rotation of a direction vector
// ---------------------------------------------------------------------------

/// `sub_4E9880`: for each non-zero angle (raw bits ignoring the sign):
/// re-derive the polar angle with the retail `sub_547250` atan2 wrapper
/// (turns), add the angle and rebuild the pair through
/// `retail_sin_turns`/`retail_cos_turns`.
pub fn sub_4e9880_upgrade(v: &mut [f32; 3], a2: f32, a3: f32, a4: f32) {
    if a2.to_bits() & 0x7FFF_FFFF != 0 {
        let r =
            (f64::from(v[1]) * f64::from(v[1]) + f64::from(v[2]) * f64::from(v[2])).sqrt() as f32;
        let ang = (crate::retail_state_ops104::sub_547250(v[2], v[1]) + f64::from(a2)) as f32;
        v[2] = nfs4_engine::retail_math::retail_sin_turns(ang) as f32 * r;
        v[1] = nfs4_engine::retail_math::retail_cos_turns(ang) as f32 * r;
    }
    if a3.to_bits() & 0x7FFF_FFFF != 0 {
        let r =
            (f64::from(v[1]) * f64::from(v[1]) + f64::from(v[0]) * f64::from(v[0])).sqrt() as f32;
        let ang = (crate::retail_state_ops104::sub_547250(v[0], v[1]) + f64::from(a3)) as f32;
        v[0] = nfs4_engine::retail_math::retail_sin_turns(ang) as f32 * r;
        v[1] = nfs4_engine::retail_math::retail_cos_turns(ang) as f32 * r;
    }
    if a4.to_bits() & 0x7FFF_FFFF != 0 {
        let r =
            (f64::from(v[2]) * f64::from(v[2]) + f64::from(v[0]) * f64::from(v[0])).sqrt() as f32;
        let ang = (crate::retail_state_ops104::sub_547250(v[0], v[2]) + f64::from(a4)) as f32;
        v[0] = nfs4_engine::retail_math::retail_sin_turns(ang) as f32 * r;
        v[2] = nfs4_engine::retail_math::retail_cos_turns(ang) as f32 * r;
    }
}

// ---------------------------------------------------------------------------
// 0x005076B0 - resample transposed matrix with weighted accumulation
// ---------------------------------------------------------------------------

/// `sub_5076B0`: `n = max(a2, 10)`; `v12 = transpose3(m) * m`;
/// `v9 = v12 - I`; the loop `i = 1..n-1` accumulates
/// `v13 += (v10 * v9) * weight[i]` (with `v10 *= v9` each step), where `v13`
/// starts at the identity, and finally `m = m * v13`.  Returns `m`.
pub fn sub_5076b0_upgrade(m: [f32; 9], a2: i32, weights: &[f32]) -> [f32; 9] {
    let n = if a2 <= 10 { 10 } else { a2 };
    let transposed = nfs4_engine::view_cache::transpose3_row_major(m);
    let mut v12 = nfs4_engine::retail_math::retail_mat3_mul(transposed, m);
    let mut v9 = [0.0_f32; 9];
    for i in 0..9 {
        v9[i] = v12[i] - if i % 4 == 0 { 1.0 } else { 0.0 };
    }
    let mut v10 = [1.0_f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
    let mut v13 = v10;
    for i in 1..n {
        v10 = nfs4_engine::retail_math::retail_mat3_mul(v10, v9);
        let weight = weights.get(i as usize).copied().unwrap_or(0.0);
        v12 = v10.map(|value| value * weight);
        for j in 0..9 {
            v13[j] += v12[j];
        }
    }
    nfs4_engine::retail_math::retail_mat3_mul(m, v13)
}

// ---------------------------------------------------------------------------
// 0x004F51A0 - five dot products against the cached direction
// ---------------------------------------------------------------------------

/// `sub_4F51A0`: copies the 0x50-byte block at `a1+0xf8`, calls
/// `sub_45DC20` and `sub_54BB90(5, ..., a1+8, a1+0x34, &points)`.
/// Only when `flag16 != 0 && flag19 == 0` are the five results
/// `dot(points[i] - *origin_ptr, direction)` written; otherwise all five
/// outputs are cleared to zero.
pub fn sub_4f51a0_upgrade(
    flag16: u32,
    flag19: u32,
    origin: [f32; 3],
    direction: [f32; 3],
    points: &[[f32; 3]; 5],
    events: &mut Vec<Ev>,
) -> [f32; 5] {
    events.push(ev(0x45DC20, &[]));
    events.push(ev(0x54BB90, &[5]));
    let mut out = [0.0_f32; 5];
    if flag16 != 0 && flag19 == 0 {
        for i in 0..5 {
            let delta = [
                points[i][0] - origin[0],
                points[i][1] - origin[1],
                points[i][2] - origin[2],
            ];
            out[i] = nfs4_engine::retail_math::retail_dot3(delta, direction) as f32;
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 0x0050BA00 - vehicle light intensity gate with the negative -0.15 clamp
// ---------------------------------------------------------------------------

/// `flt_59E2C7` bits: `-0.15f32`.
pub const SUB_50BA00_DIM: f32 = f32::from_bits(0xBE19_999A);

/// `sub_50BA00`: reads `f32[a1 + 4*a2 + 2468]`; requires the slot at
/// `a1 + 80*a2 + 808` non-zero, its flags byte (`slot+8`) low five bits
/// non-zero and not 14.  When `word[a1+420] != 0` or the bits at `a1+128`
/// are below `1063675494` (`0.9`), the value is multiplied by `-0.15`.
/// The x87 three-value selection clamps into `[−0.15, 0.0]`:
/// below `-0.15` returns `-0.15`, above 0 returns 0, otherwise the value.
pub fn sub_50ba00_upgrade(
    value: f32,
    slot_nonzero: bool,
    flags_byte: u8,
    gate_word: u16,
    field_128_bits: i32,
) -> f32 {
    let low = flags_byte & 0x1F;
    if !(slot_nonzero && low != 0 && low != 14) {
        return 0.0;
    }
    let mut v = value;
    if gate_word != 0 || field_128_bits < 1_063_675_494 {
        v *= SUB_50BA00_DIM;
    }
    // fcom/fcom x87 chain over st = { v, -0.15, 0.0 }.
    if v < SUB_50BA00_DIM {
        SUB_50BA00_DIM
    } else if v <= 0.0 {
        v
    } else {
        0.0
    }
}

// ---------------------------------------------------------------------------
// 0x0051D380 - packet-kind dispatch on the connection state
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub51d380State {
    pub word_82650c: u16,
    pub word_8264ce: u16,
    pub word_8264ec: [u16; 8],
    pub dword_85545c: i32,
    pub dword_855454: i32,
    pub dword_855458: i32,
}

/// `sub_51D380`: switch on `*(a2+4)` in 0..=3; always returns the incoming
/// `a3`.  Kind 0: with `word_82650C != 0`, a missing `dword_85545C` is
/// produced by `sub_521740(a1,a2)`, stored at `a2+8` and sent through
/// `sub_4FB400(0, a2, 12)`; otherwise `dword_85545C = *(a2+8)`.  Kind 1:
/// `dword_855458 = 1` or `word_8264CE = 9`.  Kind 2: `word_8264CE = 10`.
/// Kind 3: `sub_4FBB50(a1)`, slot < 8 sets `word_8264EC[slot] = 11`, or
/// `word_8264CE = 11`; missing `word_82650C` sets the latter.
pub fn sub_51d380_upgrade(
    state: &mut Sub51d380State,
    a1: i32,
    kind: i32,
    a2_field8: i32,
    a3: i32,
    new_token: i32,
    slot: i16,
    events: &mut Vec<Ev>,
) -> i32 {
    match kind {
        0 => {
            if state.word_82650c != 0 {
                events.push(ev(0x521740, &[a1, a2_field8]));
                if state.dword_85545c == 0 {
                    state.dword_85545c = new_token;
                    events.push(ev(0x4FB400, &[0, new_token, 12]));
                }
            } else {
                state.dword_85545c = a2_field8;
            }
            state.dword_855454 = 1;
        }
        1 => {
            if state.word_82650c != 0 {
                state.dword_855458 = 1;
            } else {
                state.word_8264ce = 9;
            }
        }
        2 => state.word_8264ce = 10,
        3 => {
            if state.word_82650c != 0 {
                events.push(ev(0x4FBB50, &[a1]));
                if slot >= 0 && (slot as usize) < 8 {
                    state.word_8264ec[slot as usize] = 11;
                }
            } else {
                state.word_8264ce = 11;
            }
        }
        _ => {}
    }
    let _ = a3;
    a3
}

// ---------------------------------------------------------------------------
// 0x004FBBF0 - scan seven slots, rebuild tables, send 60-byte records
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct Sub4fbbf0State {
    /// High word of `dword_826566` / `dword_826568`.
    pub count: i32,
    /// `dword_826524[0..8]` pointers to the 112-byte records.
    pub slots: [i32; 8],
    /// `dword_826548[0..8]` session ids (first is the 64-bit `sub_517670`
    /// result; later slots inherit record field +56 when `dword_82651C == 2`).
    pub pair: [i32; 8],
    /// `word_8264FC[0..8]`, all cleared except field 0 cleared once.
    pub words_4fc: [u16; 8],
    /// `word_82656A` (at index 0) and the seven `sub_4FBB50` statuses.
    pub status: [i16; 8],
}

/// `sub_4FBBF0`: clears `word_82656A`, sets count 1, `byte_826544 = 1`,
/// `dword_82657C = dword_82651C`, calls `sub_517670` (low dword to
/// `dword_826548[0]`, high dword is the starting index).  Every active
/// record among indices `start..7` fills `dword_826524[count]` and, in slot-2
/// mode, `dword_826548[count] = record[56]`; count is incremented.  Then
/// `word_82656A = 0`, loop words 1..7 are cleared and each
/// `sub_4FBB50(record[i-1])` writes `word_82656C[i]`.  Under the critical
/// section, `sub_4FB400(dword_826524[i], local60, 0x3C)` runs for
/// `i = 1..count-1` with local word 19 set to `i`, then
/// `sub_4EA750()`'s result is returned.
pub fn sub_4fbbf0_upgrade(
    state: &mut Sub4fbbf0State,
    present: &[bool; 7],
    slot2_mode: bool,
    start_i: i16,
    low_token: i32,
    high_token: i32,
    extra_at_56: &[i32; 7],
    fbb50_results: &[i16; 7],
    handled_result: i32,
    events: &mut Vec<Ev>,
) -> i32 {
    state.count = 1;
    state.slots = [0; 8];
    state.pair = [0; 8];
    state.pair[0] = low_token;
    state.pair[1] = high_token;
    state.words_4fc = [0; 8];
    state.status = [0; 8];
    events.push(ev(0x517670, &[low_token, high_token]));
    let mut index = start_i as i32;
    while (index as i16) < 7 {
        if index >= 0 && index < 7 && present[index as usize] {
            let slot = state.count as usize;
            if slot < 8 {
                state.slots[slot] = 0x826140 + 112 * index;
                if slot2_mode {
                    state.pair[slot] = extra_at_56[index as usize];
                }
                state.count += 1;
            }
        }
        index += 1;
    }
    state.status[0] = 0;
    for i in 1..8usize {
        state.words_4fc[i] = 0;
        events.push(ev(0x4FBB50, &[(i - 1) as i32]));
        state.status[i] = fbb50_results[i - 1];
    }
    events.push(ev(0x58F4F0, &[0x826580]));
    for i in 1..state.count.max(1) {
        events.push(ev(0x4FB400, &[i, 0x3C]));
    }
    events.push(ev(0x58F5D0, &[0x826580]));
    events.push(ev(0x4EA750, &[]));
    handled_result
}

// ---------------------------------------------------------------------------
// 0x004D09B0 - gated HUD paper strips and the mode-dependent footer
// ---------------------------------------------------------------------------

/// `sub_4D09B0`: three window/selection gates plus
/// `tick + 32 > now`, `tick - 224 < now`, `byte_5AEBF0 <= 3`.  Computes the
/// 224x144 paper strips through `sub_4D0D20` at widths 224/272/320/368
/// (colors `0xFFFF0000`, `0xFFFF0000`, `0xFFFF0000`, `0xFF00FF00`), then
/// draws the 72-wide footer through `sub_4D0C10(72, 224 + mode_add - 12,
/// 144 - 8)`: mode 3 no add, mode 2 +48, mode 1 +96, mode 0 +144, with
/// footer color `0xA0FF0000` for modes 3/2/1 and `0xA000FF00` for mode 0.
pub fn sub_4d09b0_upgrade(
    mode_7c4bf4: i32,
    byte_7c4cb2: u8,
    mode_7c4be4: i32,
    dword_853b74: i32,
    timeout_51eda0: bool,
    tick_a: i32,
    tick_b: i32,
    flt_5aebf0: u8,
    scale_x: f32,
    scale_y: f32,
    dword_7cb094: i32,
    events: &mut Vec<Ev>,
) -> bool {
    if mode_7c4bf4 == 3 && byte_7c4cb2 == 0 {
        return false;
    }
    if mode_7c4be4 == 2 && dword_853b74 != 0 {
        events.push(ev(0x51EDA0, &[]));
        if !timeout_51eda0 {
            return false;
        }
    }
    if tick_a.wrapping_add(32) <= tick_b {
        return false;
    }
    if tick_a.wrapping_sub(224) >= tick_b {
        return false;
    }
    if flt_5aebf0 > 3 {
        return false;
    }
    let a = scale_x * 224.0;
    let c = scale_x * (192.0 + 224.0);
    let d = scale_y * (48.0 + 144.0);
    events.push(ev(0x469170, &[1, 0]));
    events.push(ev(0x9E7FEC, &[fb(a), fb(c), fb(c), fb(a)]));
    events.push(ev(0x469170, &[1, dword_7cb094]));
    for (width, color) in [
        (224.0_f32, 0xFFFF_0000u32),
        (272.0, 0xFFFF_0000),
        (320.0, 0xFFFF_0000),
        (368.0, 0xFF00_FF00),
    ] {
        events.push(ev(0x4D0D20, &[fb(width), fb(144.0), color as i32]));
    }
    let (mode_add, footer_color) = match flt_5aebf0 {
        3 => (0.0_f32, 0xA0FF_0000u32),
        2 => (48.0, 0xA0FF_0000),
        1 => (96.0, 0xA0FF_0000),
        0 => (144.0, 0xA000_FF00),
        _ => unreachable!(),
    };
    let footer_y = 224.0 + mode_add - 12.0;
    let footer_x = 144.0 - 8.0;
    events.push(ev(
        0x4D0C10,
        &[fb(72.0), fb(footer_y), fb(footer_x), footer_color as i32],
    ));
    true
}

// ---------------------------------------------------------------------------
// 0x004E74B0 - startup HUD banner formatting and placement
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct Sub4e74b0Output {
    pub text: String,
    pub x: i32,
    pub y: i32,
    pub scaled_w: f32,
    pub scaled_h: f32,
    pub color: u32,
}

/// `sub_4E74B0`: if `dword_81DD14 != 0`, calls `sub_519FA0`, scales the two
/// returned integers (`w * 0.0015625`, `h * 0.0020833334`), clears the flag,
/// calls `sub_469390`, `sub_52F950(flt_7CB074)`, sets color `0xFFB3B3B3`,
/// picks key `0x31F` when `dword_7C4BEC <= 1 || dword_7C4BE4 == 2` else
/// `0x346`, formats `" ... %s"`, rounds `x = rint(h*430 + h*15)` and
/// `y = rint(w*8)`, then calls `sub_52F670(text, x, y)`, `sub_52F810`,
/// `0x9E7FF0` and `0x9E7FE0`.
pub fn sub_4e74b0_upgrade(
    active: bool,
    w_int: i32,
    h_int: i32,
    mode_le1: bool,
    be4_is_two: bool,
    key_31f: &str,
    key_346: &str,
    flt_7cb074_bits: i32,
    events: &mut Vec<Ev>,
) -> Option<Sub4e74b0Output> {
    if !active {
        return None;
    }
    let scaled_w = w_int as f32 * 0.001_562_500_023_283_064_4_f32;
    let scaled_h = h_int as f32 * 0.002_083_333_441_987_633_7_f32;
    events.push(ev(0x519FA0, &[w_int, h_int]));
    events.push(ev(0x469390, &[]));
    events.push(ev(0x52F950, &[flt_7cb074_bits]));
    let (key, suffix) = if mode_le1 || be4_is_two {
        (0x31Fu32, key_31f)
    } else {
        (0x346, key_346)
    };
    events.push(ev(0x530080, &[key as i32]));
    let text = format!(" ... {}", suffix);
    let x = (scaled_h * 430.0 + scaled_h * 15.0).round_ties_even() as i32;
    let y = (scaled_w * 8.0).round_ties_even() as i32;
    events.push(ev(0x545E80, &[key as i32]));
    events.push(ev(0x52F670, &[x, y]));
    events.push(ev(0x52F810, &[]));
    events.push(ev(0x9E7FF0, &[]));
    events.push(ev(0x9E7FE0, &[]));
    Some(Sub4e74b0Output {
        text,
        x,
        y,
        scaled_w,
        scaled_h,
        color: 0xFFB3_B3B3,
    })
}

// ---------------------------------------------------------------------------
// 0x004DE9B0 - refresh 19/38 binding entries and compute three thresholds
// ---------------------------------------------------------------------------

/// `flt_5BEC78` selection formula: `((value == 0 ? 9 : value - 1) << 8) + 516`.
pub fn sub_4de9b0_threshold(value: i32) -> i32 {
    let index = if value != 0 { value - 1 } else { 9 };
    (index << 8) + 516
}

/// `sub_4DE9B0`: `sub_4E0330()`, then 19 calls to `sub_4DF780`, or 38 when
/// `dword_7C4BEC == 1`.  Finally writes the three thresholds for
/// `dword_7C3D10/14/18` to `dword_81AB40/44/48` and returns the last one.
pub fn sub_4de9b0_upgrade(mode_7c4bec: i32, values: [i32; 3], events: &mut Vec<Ev>) -> [i32; 3] {
    events.push(ev(0x4E0330, &[]));
    let calls = if mode_7c4bec == 1 { 38 } else { 19 };
    for _ in 0..calls {
        events.push(ev(0x4DF780, &[]));
    }
    let result = values.map(sub_4de9b0_threshold);
    for (i, value) in result.iter().enumerate() {
        events.push(ev(0x4DF780, &[-(i as i32) - 1, *value]));
    }
    result
}

// ---------------------------------------------------------------------------
// 0x00514C90 - race timer display formatting
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct Sub514c90Outcome {
    pub text: Option<String>,
    pub x: i32,
    pub color: i32,
    pub width: u8,
}

/// `sub_514C90`: returns `None` when `a2 >= 9`.  `width` is the byte at
/// `a7 + mode + 132`; the x origin is `a5 + width/2`.  The color is `-1`
/// when `(*(i32 *)(a7 + 150) >> 16) == a4`, otherwise `-13305387` when the
/// record's `+1292` flag is set, else `-8388608`.  Mode 0 draws the record
/// text at `+4`; mode 1 uses the `+44` time field, clamps a diff below 0.01
/// to 1.0, multiplies by 1/86400 and floors a result below 1.0 to 0; mode 2
/// uses `+48`, clamps below 0.01 to 0.01 and multiplies by 1/86400.  Modes
/// 1/2 format `"%.0f"` and call `sub_49F4F0` with `(text, x, 0, 5, color,
/// width)`.  Other modes do no draw.
pub fn sub_514c90_upgrade(
    a2: i32,
    mode: i32,
    record_text: &str,
    record_time_44: i32,
    record_time_48: i32,
    record_flag_1292: bool,
    a4: i32,
    a5: i32,
    a7_message_word: i32,
    width_bytes: &[u8; 3],
    now: i32,
    events: &mut Vec<Ev>,
) -> Option<Sub514c90Outcome> {
    if a2 >= 9 {
        return None;
    }
    let width = if (0..3).contains(&mode) {
        width_bytes[mode as usize]
    } else {
        0
    };
    let color = if (a7_message_word >> 16) == a4 {
        -1
    } else if record_flag_1292 {
        -13_305_387
    } else {
        -8_388_608
    };
    let x = a5 + i32::from(width) / 2;
    let mut outcome = Sub514c90Outcome {
        text: None,
        x,
        color,
        width,
    };
    match mode {
        0 => {
            outcome.text = Some(record_text.to_string());
            events.push(ev(0x49F4F0, &[x, color, i32::from(width), 5, 0]));
        }
        1 => {
            events.push(ev(0x555270, &[]));
            let mut diff = f64::from(now) - f64::from(record_time_44);
            if diff < 0.009_999_999_776_482_582_f64 {
                diff = 1.0;
            }
            let mut scaled = diff * 1.157_407_407_407_407_3e-5_f64;
            if scaled < 1.0 {
                scaled = 0.0;
            }
            outcome.text = Some(format!("{:.0}", scaled));
            events.push(ev(0x49F4F0, &[x, color, i32::from(width), 5, 0]));
        }
        2 => {
            events.push(ev(0x555270, &[]));
            let mut diff = f64::from(now) - f64::from(record_time_48);
            if diff < 0.009_999_999_776_482_582_f64 {
                diff = 0.01;
            }
            let scaled = diff * 1.157_407_407_407_407_3e-5_f64;
            outcome.text = Some(format!("{:.0}", scaled));
            events.push(ev(0x49F4F0, &[x, color, i32::from(width), 5, 0]));
        }
        _ => {}
    }
    Some(outcome)
}

// ---------------------------------------------------------------------------
// 0x004ED8A0 - blend two vertex-triple arrays and refresh visibilities
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct Sub4ed8a0State {
    pub a1_0: i32,
    pub count: i32,
    pub a1_71: i32,
    pub input_weight: Vec<f32>,
    pub out_weight: Vec<f32>,
    pub flags: Vec<u8>,
    pub v6: Vec<[f32; 3]>,
    pub v7: Vec<[f32; 3]>,
    pub v8: Vec<[f32; 3]>,
    pub v9: Vec<[f32; 3]>,
    pub v10: Vec<[f32; 3]>,
    pub v17: Vec<[f32; 3]>,
}

/// `sub_4ED8A0`: rejects unless `a2[0] == 0 && a2[1] == a1[0] &&
/// a2[2] == a1[3]`.  For each of `a1[3]` vertices: `out_weight = weight*a3`;
/// when its absolute value is non-zero, OR bit 0 of the per-vertex flags byte
/// and blend `v6 = (1-w)*v8 + w*v7`, `v9 = (1-w)*v10 + w*v17`.  Afterwards
/// `sub_4ED0E0(a1, i)` runs for `i = 0..a1[71]`, and the function returns 1.
pub fn sub_4ed8a0_upgrade(
    state: &mut Sub4ed8a0State,
    a2_0: i32,
    a2_1: i32,
    a2_2: i32,
    a3: f32,
    events: &mut Vec<Ev>,
) -> i32 {
    if a2_0 != 0 || a2_1 != state.a1_0 || a2_2 != state.count {
        return 0;
    }
    let count = state.count.max(0) as usize;
    state.out_weight.resize(count, 0.0);
    state.flags.resize(count, 0);
    for target in [
        &mut state.v6,
        &mut state.v7,
        &mut state.v8,
        &mut state.v9,
        &mut state.v10,
        &mut state.v17,
    ] {
        target.resize(count, [0.0; 3]);
    }
    for i in 0..count {
        let weight = state.input_weight.get(i).copied().unwrap_or(0.0) * a3;
        state.out_weight[i] = weight;
        if weight.abs() != 0.0 {
            state.flags[i] |= 1;
            let inverse = 1.0 - weight;
            for c in 0..3 {
                state.v6[i][c] = inverse * state.v8[i][c] + weight * state.v7[i][c];
                state.v9[i][c] = inverse * state.v10[i][c] + weight * state.v17[i][c];
            }
        }
    }
    for i in 0..state.a1_71.max(0) {
        events.push(ev(0x4ED0E0, &[i]));
    }
    1
}

// ---------------------------------------------------------------------------
// 0x004DC000 - target quad colour, size selection and inset UV rectangle
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct Sub4dc000Outcome {
    pub color: i32,
    pub width: f32,
    pub height: f32,
    pub y0: f32,
    pub x0: f32,
    pub y1: f32,
    pub x1: f32,
}

/// `sub_4DC000`: first/second/third slot matches and the third-slot
/// `time < limit` arm select sizes (84,84) / (132,132) / (84,84 with color
/// `0xFFFFFF00`), otherwise (54,54).  Base color `0xFF000000` for the first
/// slot else `0xFF3F3FFF`; blink flag `0x10` selects `0xFF0000F8` for odd
/// `(time >> 5) + phase_488` and `0xFFF80000` for even; otherwise route byte
/// 7 selects `0xFF00F800`.  The projected target is consumed by
/// `sub_4DBA60(a1, x, z, a4)`, and `sub_4D12C0` receives
/// `(y - h/2, x - w/2, y + h/2, x + w/2, 1/64, 1/64, 63/64, 63/64, color, 1)`.
pub fn sub_4dc000_upgrade(
    a1: i32,
    target_id: i32,
    first_is_target: bool,
    second_is_target: bool,
    third_is_target: bool,
    third_limit: i32,
    time: i32,
    flags_1732: u8,
    phase_488: i32,
    route_kind: u8,
    projected_center: [f32; 2],
    events: &mut Vec<Ev>,
) -> Sub4dc000Outcome {
    let _ = a1;
    let mut color = if first_is_target {
        -16_777_216
    } else {
        -12_632_065
    };
    if flags_1732 & 0x10 != 0 {
        color = if ((time >> 5).wrapping_add(phase_488)) % 2 != 0 {
            -16_776_968
        } else {
            -524_288
        };
    } else if route_kind == 7 {
        color = -16_713_728;
    }
    let (width, height) = if first_is_target {
        (84.0_f32, 84.0_f32)
    } else if second_is_target {
        (132.0_f32, 132.0_f32)
    } else if third_is_target && time < third_limit {
        color = -256;
        (84.0_f32, 84.0_f32)
    } else {
        (54.0_f32, 54.0_f32)
    };
    let (x, y) = (projected_center[0], projected_center[1]);
    events.push(ev(0x4DBA60, &[target_id, fb(x), fb(y)]));
    let x0 = x - width * 0.5;
    let y0 = y - height * 0.5;
    let x1 = x + width * 0.5;
    let y1 = y + height * 0.5;
    events.push(ev(
        0x4D12C0,
        &[
            fb(y0),
            fb(x0),
            fb(y1),
            fb(x1),
            color,
            fb(0.015_625),
            fb(0.015_625),
            fb(0.984_375),
            fb(0.984_375),
            1,
        ],
    ));
    Sub4dc000Outcome {
        color,
        width,
        height,
        y0,
        x0,
        y1,
        x1,
    }
}

// ---------------------------------------------------------------------------
// 0x004EB210 - open Data\Carp.txt and report the failing path
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub4eb210Outcome {
    pub fields: [i32; 5],
    pub path: Option<String>,
    pub report: Option<String>,
    pub result: i32,
}

/// `sub_4EB210`: zeroes field 0, writes `a3` to field 1 and 0 to field 3;
/// with `a2 != 0` also clears field 4, stores `a2` in field 2 and returns 0.
/// Otherwise takes the base from `sub_4FC9D0()` (argument 0), appends
/// `Data\Carp.txt` after `sub_4A0540`, opens it with `"wb"` through
/// `sub_546118` (field 4).  Success returns 0.  Failure logs
/// `"AMF=%d %s(%d) '%s'.\n"` with `50`, the basename after the last
/// backslash (or `\nfs4\frontend\MenuCom.c`), `1114` (0x45A) and the full
/// path, then returns -1.
pub fn sub_4eb210_upgrade(
    a2: i32,
    a3: i32,
    base_dir: &str,
    open_success: bool,
    events: &mut Vec<Ev>,
) -> Sub4eb210Outcome {
    let mut fields = [0, a3, 0, 0, 0];
    if a2 != 0 {
        fields[2] = a2;
        return Sub4eb210Outcome {
            fields,
            path: None,
            report: None,
            result: 0,
        };
    }
    events.push(ev(0x4FC9D0, &[0]));
    let path = format!("{}Data\\Carp.txt", base_dir);
    events.push(ev(0x4A0540, &[]));
    events.push(ev(0x546118, &[1]));
    if open_success {
        fields[4] = 1;
        return Sub4eb210Outcome {
            fields,
            path: Some(path),
            report: None,
            result: 0,
        };
    }
    events.push(ev(0x548520, &[0x5C]));
    let basename = match path.rfind('\\') {
        Some(index) => path[index + 1..].to_string(),
        None => "\\nfs4\\frontend\\MenuCom.c".to_string(),
    };
    let report = format!("AMF=50 {}(1114) '{}'.", basename, path);
    events.push(ev(0x4010E0, &[0x50, 0x45A]));
    Sub4eb210Outcome {
        fields,
        path: Some(path),
        report: Some(report),
        result: -1,
    }
}

// ---------------------------------------------------------------------------
// 0x004D00B0 - racer row tables and the two sprintf branches
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct Sub4d00b0Outcome {
    pub return_value: i32,
    pub v16: i32,
    pub scale: f32,
    pub text: Option<String>,
    pub rounded_speed: Option<i32>,
    pub key_string: i32,
}

/// `sub_4D00B0`: clamps slot `a2` at 7; with a null racer clears
/// `dword_810A7C[v16]` and returns `4*v16`.  Otherwise stores the racer
/// fields (`+536`, `+688`, color, pointer), picks the scale: 2.2369001 when
/// `dword_7C3DC0[24*a1]` is 0/1, or is 4 with `dword_7C3C10 == 0`; 3.6 in
/// every other case.  The string key is `0x386` for 2.2369001 and `0x387`
/// for 3.6.  Rounds `field_2084 * scale` with `round_ties_even`.  When the
/// agent pointer is non-null and `agent+0x2c > 2.0`, it first evaluates the
/// dead extra arguments `sub_530080(0x38E)`, one key lookup and the rounded
/// agent speed before the live `sprintf("%d %s", rounded_field_824,
/// sub_530080(key))`.
pub fn sub_4d00b0_upgrade(
    a1: i32,
    a2: i32,
    a3_present: bool,
    agent_speed: f32,
    agent_ptr_nonzero: bool,
    field_2084: f32,
    field_7c3dc0: i32,
    dword_7c3c10: i32,
    string_386: &str,
    string_387: &str,
    events: &mut Vec<Ev>,
) -> Sub4d00b0Outcome {
    let v16 = if a2 >= 8 { 7 } else { a2 };
    if !a3_present {
        return Sub4d00b0Outcome {
            return_value: 4 * v16,
            v16,
            scale: 0.0,
            text: None,
            rounded_speed: None,
            key_string: 0,
        };
    }
    let small_scale =
        field_7c3dc0 == 0 || field_7c3dc0 == 1 || (field_7c3dc0 == 4 && dword_7c3c10 == 0);
    let scale = if small_scale {
        2.236_900_1_f32
    } else {
        3.6_f32
    };
    let key_string = if small_scale { 0x386 } else { 0x387 };
    let named = if small_scale { string_386 } else { string_387 };
    let rounded_824 = (field_2084 * scale).round_ties_even() as i32;
    let mut rounded_speed = None;
    if agent_ptr_nonzero && agent_speed > 2.0 {
        events.push(ev(0x530080, &[0x38E]));
        events.push(ev(0x530080, &[key_string]));
        events.push(ev(0x546C28, &[]));
        rounded_speed = Some((agent_speed * scale).round_ties_even() as i32);
        events.push(ev(0x530080, &[key_string]));
        events.push(ev(0x546C28, &[]));
        events.push(ev(0x545E80, &[0x599717, rounded_824, key_string]));
    } else {
        events.push(ev(0x530080, &[key_string]));
        events.push(ev(0x546C28, &[]));
        events.push(ev(0x545E80, &[0x599728, rounded_824, key_string]));
    }
    let text = format!("{} {}", rounded_824, named);
    let return_value = text.len() as i32;
    let _ = a1;
    Sub4d00b0Outcome {
        return_value,
        v16,
        scale,
        text: Some(text),
        rounded_speed,
        key_string,
    }
}

// ---------------------------------------------------------------------------
// 0x004D3110 - three-line timer text origins
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub4d3110Outcome {
    pub x0: i32,
    pub y0: i32,
    pub y1: i32,
    pub x2: i32,
    pub y2: i32,
}

/// `sub_4D3110`: starting from the scaled rect, the first draw is at
/// `(round(rect[0]), round(scale_y*8 + rect[1]))` in `0xFF084AC6`; the
/// `"/%d"` measure is subtracted with `scale_y*4` for the second line at
/// `x0` in `0xFF808080`; the third line uses `rect[3] - width_slash - ...`
/// for the `"%d"` measure and `rect[2] - scale_x*3` for x in `0xFFC0C0C0`.
pub fn sub_4d3110_upgrade(
    a1: i32,
    a2: i32,
    rect: [f32; 4],
    scale_x: f32,
    scale_y: f32,
    width_slash: f32,
    width_num: f32,
    flt_7cb074: f32,
    flt_7cb06c: f32,
    events: &mut Vec<Ev>,
) -> Sub4d3110Outcome {
    let y0 = (scale_y * 8.0 + rect[1]).round_ties_even() as i32;
    let x0 = rect[0].round_ties_even() as i32;
    events.push(ev(0x52F950, &[fb(flt_7cb074)]));
    events.push(ev(0x530080, &[0x145]));
    events.push(ev(0x52F670, &[x0, y0]));
    events.push(ev(0x545E80, &[0x5998AB, a2]));
    let y1 = (rect[3] - width_slash - scale_y * 4.0).round_ties_even() as i32;
    events.push(ev(0x52FA80, &[fb(width_slash)]));
    events.push(ev(0x52F670, &[x0, y1]));
    events.push(ev(0x545E80, &[0x5998AF, a1]));
    events.push(ev(0x52F950, &[fb(flt_7cb06c)]));
    events.push(ev(0x52FA80, &[fb(width_num)]));
    let y2 = (y1 as f32 - width_num).round_ties_even() as i32;
    let x2 = (rect[2] - scale_x * 3.0).round_ties_even() as i32;
    events.push(ev(0x52F670, &[x2, y2]));
    Sub4d3110Outcome { x0, y0, y1, x2, y2 }
}

// ---------------------------------------------------------------------------
// 0x004E9B50 - derive [u, u x w, w] from three retail vector triples
// ---------------------------------------------------------------------------

/// The retail identity constant `unk_5C3A3C` (9 dwords).
pub const SUB_4E9B50_IDENTITY: [f32; 9] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];

/// `sub_4E9B50`: `u = a[0..3] - a[3..6]`, `w = a[6..9] - a[3..6]`,
/// `cross = u x w`.  If any of `|u|`, `|cross|`, `|w|` is exactly zero the
/// output is the 9-float identity at `unk_5C3A3C`; otherwise the output is
/// `[u, cross, w]`.
pub fn sub_4e9b50_upgrade(a1: [f32; 9], out: &mut [f32; 9]) {
    let u = [a1[0] - a1[3], a1[1] - a1[4], a1[2] - a1[5]];
    let w = [a1[6] - a1[3], a1[7] - a1[4], a1[8] - a1[5]];
    let cross = nfs4_engine::retail_math::retail_cross3(u, w);
    let zero = nfs4_engine::retail_math::retail_vec3_length(u) == 0.0
        || nfs4_engine::retail_math::retail_vec3_length(cross) == 0.0
        || nfs4_engine::retail_math::retail_vec3_length(w) == 0.0;
    if zero {
        *out = SUB_4E9B50_IDENTITY;
    } else {
        out[0..3].copy_from_slice(&u);
        out[3..6].copy_from_slice(&cross);
        out[6..9].copy_from_slice(&w);
    }
}

// ---------------------------------------------------------------------------
// 0x00505970 - four result labels with the split-screen key override
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub505970Outcome {
    pub result: i32,
    pub keys: Vec<i32>,
    pub texts: Vec<String>,
}

/// `sub_505970`: if `sub_4510F0(0, &dword_7C4CDC, ...)` is non-zero, draws
/// four rows.  Row 3 reads `v9[40]` and key `0x408`.  Otherwise row 0 uses
/// key `0x23a` in split-screen mode `sub_4C7040()==2`, all other rows use
/// key `0x23b + row`; row values are `v9[37 + row]`.  Each label is
/// `sprintf("%s: %d", sub_530080(key), value)` and is sent through
/// `sub_489200(a1, row, text, index)`.  Returns 0 when setup fails, else 4.
pub fn sub_505970_upgrade(
    a1: i32,
    init_ok: bool,
    split_screen_mode: i32,
    values: [i32; 4],
    mut lookup: impl FnMut(i32) -> String,
    events: &mut Vec<Ev>,
) -> Sub505970Outcome {
    events.push(ev(0x488FB0, &[a1]));
    events.push(ev(0x4510F0, &[]));
    if !init_ok {
        return Sub505970Outcome {
            result: 0,
            keys: Vec::new(),
            texts: Vec::new(),
        };
    }
    events.push(ev(0x489410, &[a1, 0]));
    let mut keys = Vec::new();
    let mut texts = Vec::new();
    for i in 0..4 {
        let key = if i == 3 {
            0x408
        } else if i == 0 && split_screen_mode == 2 {
            0x23a
        } else {
            0x23b + i
        };
        events.push(ev(0x530080, &[key]));
        let text = format!("{}: {}", lookup(key), values[i as usize]);
        events.push(ev(0x489200, &[a1, i]));
        keys.push(key);
        texts.push(text);
    }
    Sub505970Outcome {
        result: 4,
        keys,
        texts,
    }
}

// ---------------------------------------------------------------------------
// 0x00513070 - replay save preparation and the two rb+ branches
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct Sub513070State {
    pub gate_8290a0: i32,
    pub tick_82909c: i32,
    pub tick_now: i32,
    pub mode_7c3c00: i32,
    pub mode_7c4bf4: i32,
    pub snapshot: Vec<u8>,
    pub dword_82a5cc: i32,
    pub dword_82ae90: i32,
    pub dword_82ae94: i32,
    pub path: String,
}

/// `sub_513070`: `sub_513030()` must be non-zero; builds
/// `"%sreplay.rp4"` from `sub_4FC9D0(1)`, optionally latches `dword_853B5C`
/// into `dword_82909C` when `dword_8290A0 == 0`, copies 6308 bytes from
/// `dword_7C3C04`, sets `dword_82A5CC = 2`, writes
/// `dword_82AE90 = (dword_7C3C00 == 1 && dword_7C4BF4 != 4) ? 1 : 0`
/// and `dword_82AE94 = dword_82909C`.  Then calls `sub_4C6CC0(0x28EAC)`,
/// `sub_4C6F40`, `sub_551720`.  With `dword_7C4BF4 == 4`, opens `"rb+"`
/// and writes 167596 bytes through `sub_512F40`, else with
/// `dword_7C3C00 == 1` writes through `sub_4C66B0`; success paths close via
/// `sub_5462D0`.
pub fn sub_513070_upgrade(
    state: &mut Sub513070State,
    ready: bool,
    prefix: &str,
    snapshot_src: &[u8],
    open_ok: bool,
    tail_result: i32,
    close_result: i32,
    events: &mut Vec<Ev>,
) -> i32 {
    events.push(ev(0x513030, &[]));
    if !ready {
        return 0;
    }
    events.push(ev(0x4FC9D0, &[1]));
    state.path = format!("{}replay.rp4", prefix);
    if state.gate_8290a0 == 0 {
        state.tick_82909c = state.tick_now;
    }
    state.snapshot = vec![0; 6308];
    let len = snapshot_src.len().min(6308);
    state.snapshot[..len].copy_from_slice(&snapshot_src[..len]);
    state.dword_82a5cc = 2;
    state.dword_82ae90 = if state.mode_7c3c00 == 1 && state.mode_7c4bf4 != 4 {
        1
    } else {
        0
    };
    state.dword_82ae94 = state.tick_82909c;
    events.push(ev(0x4C6CC0, &[0x28EAC]));
    events.push(ev(0x4C6F40, &[]));
    events.push(ev(0x551720, &[]));
    if state.mode_7c4bf4 == 4 {
        events.push(ev(0x546118, &[1]));
        if open_ok {
            events.push(ev(0x512F40, &[0x28EAC]));
            events.push(ev(0x5462D0, &[]));
            return close_result;
        }
    } else if state.mode_7c3c00 == 1 {
        events.push(ev(0x546118, &[1]));
        if open_ok {
            events.push(ev(0x4C66B0, &[0x28EAC]));
            events.push(ev(0x5462D0, &[]));
            return close_result;
        }
    }
    tail_result
}

// ---------------------------------------------------------------------------
// 0x0051B750 - pick the next NfsHS screenshot filename and capture it
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct Sub51b750State {
    pub counter_853b80: i32,
}

/// `sub_51B750`: does nothing when `dword_7C4BEC >= 2`.  Copies the
/// `sub_504DD0` string; when non-empty, increments `dword_853B80` and formats
/// `"%s\NfsHS_%02d.tga"` until `sub_547DE0(name)` is zero.  In mode
/// `dword_7C4BE4 == 2` it temporarily clears the mode, calls
/// `sub_5113E0(0)`, `0x9E7FF0`, `0x9E7FE0` and restores mode 2.  Calls
/// `sub_551970(16, width, height)`; on a non-zero result it calls
/// `sub_54CA40`, `sub_551990(0)`, `0x9E7FDC(1)`, `0x9E7FC0(0,0,width,height,
/// result[8]+16)`, `sub_54CDF0(name)` and `sub_551E40(result)`.
pub fn sub_51b750_upgrade(
    state: &mut Sub51b750State,
    mode_7c4bec: i32,
    prefix: &str,
    mode_7c4be4: i32,
    width: i32,
    height: i32,
    alloc_ok: bool,
    alloc_field_32: i32,
    mut exists: impl FnMut(&str) -> bool,
    events: &mut Vec<Ev>,
) -> Option<String> {
    if mode_7c4bec >= 2 {
        return None;
    }
    events.push(ev(0x504DD0, &[]));
    if prefix.is_empty() {
        return None;
    }
    let mut filename;
    loop {
        state.counter_853b80 = state.counter_853b80.wrapping_add(1);
        filename = format!("{}\\NfsHS_{:02}.tga", prefix, state.counter_853b80);
        events.push(ev(0x547DE0, &[state.counter_853b80]));
        if !exists(&filename) {
            break;
        }
    }
    if mode_7c4be4 == 2 {
        events.push(ev(0x5113E0, &[0]));
        events.push(ev(0x9E7FF0, &[]));
        events.push(ev(0x9E7FE0, &[]));
    }
    events.push(ev(0x551970, &[16, width, height]));
    if alloc_ok {
        events.push(ev(0x54CA40, &[]));
        events.push(ev(0x551990, &[0]));
        events.push(ev(0x9E7FDC, &[1]));
        events.push(ev(0x9E7FC0, &[0, 0, width, height, alloc_field_32 + 16]));
        events.push(ev(0x54CDF0, &[]));
        events.push(ev(0x551E40, &[]));
    }
    Some(filename)
}

// ---------------------------------------------------------------------------
// 0x00505C00 - build a "Game: mode" header and fill the result list
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub505c00Outcome {
    pub result: i32,
    pub header: String,
    pub rows: Vec<(i32, i32)>,
}

/// `sub_505C00`: after `sub_488FB0(a1)` and `sub_451120`, a zero result
/// returns 0 immediately.  Otherwise calls `sub_451060`, `sub_476460`
/// (mode offset), builds `"%s: "` plus the `sub_477380` tail,
/// `sub_451150` produces `v8[3]` rows, and each row calls
/// `sub_489410(a1, &row, 0, 0)`, `sub_489310(a1, row, i, 0)`,
/// `sub_452D30(record, offset, 0, i)`; a non-negative id calls
/// `sub_489360(a1, row, id, 1)` else `sub_489130(a1, row, "-", 1, 0)`.
/// Returns the row count.
pub fn sub_505c00_upgrade(
    a1: i32,
    init_ok: bool,
    game_name: &str,
    tail_label: &str,
    row_count: i32,
    mut resolve: impl FnMut(i32) -> i32,
    events: &mut Vec<Ev>,
) -> Sub505c00Outcome {
    events.push(ev(0x488FB0, &[a1]));
    events.push(ev(0x451120, &[]));
    if !init_ok {
        return Sub505c00Outcome {
            result: 0,
            header: String::new(),
            rows: Vec::new(),
        };
    }
    events.push(ev(0x451060, &[]));
    events.push(ev(0x476460, &[]));
    events.push(ev(0x530080, &[]));
    events.push(ev(0x451150, &[]));
    events.push(ev(0x530080, &[]));
    let header = format!("{}: {}", game_name, tail_label);
    events.push(ev(0x545E80, &[0x59E084]));
    events.push(ev(0x477380, &[]));
    events.push(ev(0x545E80, &[0x59E089]));
    let mut rows = Vec::new();
    for i in 0..row_count.max(0) {
        events.push(ev(0x489410, &[a1, 0]));
        events.push(ev(0x489310, &[a1, i]));
        events.push(ev(0x452D30, &[i]));
        let id = resolve(i);
        if id >= 0 {
            events.push(ev(0x489360, &[a1, i, id]));
        } else {
            events.push(ev(0x489130, &[a1, i]));
        }
        rows.push((i, id));
    }
    Sub505c00Outcome {
        result: row_count.max(0),
        header,
        rows,
    }
}

// ---------------------------------------------------------------------------
// 0x0050FE20 - title-window registration record
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub50fe20State {
    pub title: String,
    pub version: i16,
    pub id: i32,
    pub item_count: i16,
    pub items: [i16; 13],
}

impl Default for Sub50fe20State {
    fn default() -> Self {
        Self {
            title: String::new(),
            version: 0,
            id: 0,
            item_count: 0,
            items: [0; 13],
        }
    }
}

/// `sub_50FE20`: clears the 0x8F0-byte local structure (`sub_546C10`),
/// copies `"NFS High Stakes"` into its title field, sets word 1, and when
/// `*a1 != 0` fills `id = *a1`, `item_count = 13`, `items = 1..=13` and calls
/// `dword_825EF4(record, sub_5104D0, 0)`.  Only a non-zero registration
/// result is forwarded to `sub_5104D0(result, record, 0)` (returning its
/// value); otherwise `*a1 == 0` returns the input pointer value.
pub fn sub_50fe20_upgrade(
    a1_ptr: i32,
    a1_value: i32,
    register_result: i32,
    final_result: i32,
    state: &mut Sub50fe20State,
    events: &mut Vec<Ev>,
) -> i32 {
    events.push(ev(0x546C10, &[0x8F0]));
    *state = Sub50fe20State::default();
    state.title.push_str("NFS High Stakes");
    state.version = 1;
    if a1_value == 0 {
        return a1_ptr;
    }
    state.id = a1_value;
    state.item_count = 13;
    for i in 0..13 {
        state.items[i] = (i + 1) as i16;
    }
    events.push(ev(0x825EF4, &[a1_value, register_result]));
    if register_result != 0 {
        events.push(ev(0x5104D0, &[register_result]));
        return final_result;
    }
    register_result
}

// ---------------------------------------------------------------------------
// 0x004F1F70 - connection poll, slot selection and notification commits
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct Sub4f1f70State {
    pub slots_present: [bool; 8],
    pub hiword_826566: i32,
    pub word_8264c2: u16,
    pub dword_8244d8: i32,
}

/// `sub_4F1F70`: returns 0 unless `dword_826518 == 3`; `word_82650C == 0`
/// forwards to `sub_4FBF40`.  In non-slot-2 mode, inactive slots with
/// `dword_826154[28*i] != 0` call `sub_4F2540` and set the return flag.
/// The loop breaks on non-zero `sub_4F2EA0`; a `sub_4E5420` result of zero
/// returns 0.  The first absent slot `i` is passed to `sub_4F24A0`,
/// `dword_8244D8` becomes `clock + 640`, and slot-2 mode or non-zero
/// `sub_557AE0(&unk_823D48, 250)` increments `HIWORD(dword_826566)`, sets
/// the flag and calls `sub_4FC3F0`, otherwise `sub_4F2CA0`.
/// `dword_8244D8` becomes `0xFFFFFFF`; finally `word_8264C2` is ORed into
/// the flag and a non-zero low word calls `sub_4FBBF0`.  Returns the low word.
pub fn sub_4f1f70_upgrade(
    state: &mut Sub4f1f70State,
    mode_826518: i32,
    word_82650c: u16,
    mode_82651c: i32,
    inactive_slots: &[bool; 7],
    clock: i32,
    fbf40_result: i32,
    mut f2ea0: impl FnMut() -> i32,
    mut e5420: impl FnMut() -> i32,
    mut poll_557ae0: impl FnMut() -> i32,
    events: &mut Vec<Ev>,
) -> i32 {
    if mode_826518 != 3 {
        return 0;
    }
    if word_82650c == 0 {
        events.push(ev(0x4FBF40, &[]));
        return fbf40_result;
    }
    let mut v7 = 0i32;
    if mode_82651c != 2 {
        for i in 0..7 {
            if !state.slots_present[i] && inactive_slots[i] {
                events.push(ev(0x4F2540, &[i as i32]));
                v7 = 1;
            }
        }
    }
    loop {
        let v1 = f2ea0();
        if v1 != 0 {
            break;
        }
        events.push(ev(0x4E5420, &[0]));
        if e5420() == 0 {
            return 0;
        }
        let mut i = 0usize;
        while i < 8 && state.slots_present[i] {
            i += 1;
        }
        state.dword_8244d8 = clock.wrapping_add(640);
        events.push(ev(0x4F24A0, &[i as i32]));
        let success = if mode_82651c == 2 {
            true
        } else {
            events.push(ev(0x557AE0, &[250]));
            poll_557ae0() != 0
        };
        if success {
            events.push(ev(0x4FC3F0, &[]));
            state.hiword_826566 = state.hiword_826566.wrapping_add(1);
            v7 = 1;
        } else {
            events.push(ev(0x4F2CA0, &[]));
        }
        state.dword_8244d8 = 0x0FFF_FFFF;
    }
    v7 |= i32::from(state.word_8264c2);
    if (v7 as i16) != 0 {
        events.push(ev(0x4FBBF0, &[]));
    }
    (v7 as i16) as i32
}

// ---------------------------------------------------------------------------
// 0x004EA5E0 - snapshot the current session into the 60-byte record
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub4ea5e0Record {
    pub kind: u8,
    pub slot: i16,
    pub byte_784: u8,
    pub word_786: u16,
    pub name: String,
    pub byte_793: u8,
    pub text_794: [u8; 30],
    pub byte_7b2: u8,
    pub bytes_7b3: [u8; 4],
    pub byte_7b7: u8,
}

/// `sub_4EA5E0`: writes `byte_82177C = 5`, queries `sub_4FBBA0` with the
/// shifted `dword_826568` high word and returns -1 when the low word is -1.
/// Otherwise stores mode byte, word, name, flag byte, 30-byte string, zeros
/// `byte_8217B2`, copies four bytes from `dword_7C4B50`, and computes
/// `byte_8217B7 = (((old & 0xFD) | ((flag_bit_378_10 as u8) << 1)) & 0xFE)
/// | (byte_7C4B48 & 1)`.  Calls `sub_548660(record, table + 60*slot, 60)`
/// and `sub_4FB400(0, &record, 60)`.
pub fn sub_4ea5e0_upgrade(
    slot: i16,
    count_arg: i32,
    byte_784: u8,
    word_786: u16,
    name: &str,
    byte_793: u8,
    text_30: &[u8],
    bytes_7b3: [u8; 4],
    old_byte_7b7: u8,
    flag_bit_378_10: bool,
    byte_7c4b48: u8,
    send_result: i32,
    events: &mut Vec<Ev>,
) -> (Option<Sub4ea5e0Record>, i32) {
    events.push(ev(0x4FBBA0, &[count_arg]));
    if slot == -1 {
        return (None, -1);
    }
    events.push(ev(0x472920, &[]));
    events.push(ev(0x473580, &[2]));
    events.push(ev(0x54D020, &[0x1E]));
    events.push(ev(0x4C1A50, &[]));
    events.push(ev(0x4734F0, &[]));
    let mut text_794 = [0u8; 30];
    let len = text_30.len().min(30);
    text_794[..len].copy_from_slice(&text_30[..len]);
    let mut byte_7b7 = old_byte_7b7 & 0xFD;
    if flag_bit_378_10 {
        byte_7b7 |= 2;
    }
    byte_7b7 &= 0xFE;
    byte_7b7 |= byte_7c4b48 & 1;
    events.push(ev(0x548660, &[i32::from(slot), 60]));
    events.push(ev(0x4FB400, &[0, 60]));
    let record = Sub4ea5e0Record {
        kind: 5,
        slot,
        byte_784,
        word_786,
        name: name.to_string(),
        byte_793,
        text_794,
        byte_7b2: 0,
        bytes_7b3,
        byte_7b7,
    };
    (Some(record), send_result)
}

// ---------------------------------------------------------------------------
// 0x00505A60 - result panel with header, three numbered rows and footer
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct Sub505a60Outcome {
    pub result: i32,
    pub header_value: i32,
    pub rows: Vec<(i32, i32, String)>,
    pub footer: f32,
}

/// `sub_505A60`: `sub_488FB0(a1)` then `sub_4510F0(0, &dword_7C4CDC, v13, 0)`;
/// zero returns immediately.  Otherwise `sub_473450`/`sub_472590` feed
/// `sub_4896D0`, `sub_489410`, then `sub_4891C0(..., 0x16E)` renders the
/// header and `sub_475E70` value through `sub_4892C0`.  The loop runs
/// `i = 1..3` (the asm keeps `ecx = 1` after the header call):
/// `sub_489410`, `sub_530080(0x1BE)`, `sprintf("%s %d")`, `sub_489200`;
/// when `limit_before < i` it writes `"-"` through `sub_489200(..., 1)`,
/// else it reads `sub_475E20(v14, i)` and writes the float via `sub_4892C0`.
/// Two more `sub_489410` calls, `sub_4891C0(..., 0x16C)`,
/// `sub_4520B0` and the final `sub_4892C0` update the footer; its result is
/// returned.
pub fn sub_505a60_upgrade(
    a1: i32,
    init_ok: bool,
    header_value: i32,
    limit_before: i32,
    values: [i32; 4],
    footer: f32,
    mut label: impl FnMut(i32) -> String,
    final_result: i32,
    events: &mut Vec<Ev>,
) -> Sub505a60Outcome {
    events.push(ev(0x488FB0, &[a1]));
    events.push(ev(0x4510F0, &[]));
    let mut outcome = Sub505a60Outcome {
        result: 0,
        header_value: 0,
        rows: Vec::new(),
        footer,
    };
    if !init_ok {
        return outcome;
    }
    events.push(ev(0x473450, &[]));
    events.push(ev(0x472590, &[]));
    events.push(ev(0x4896D0, &[a1]));
    events.push(ev(0x489410, &[a1, 0]));
    events.push(ev(0x4891C0, &[a1, 0x16E]));
    events.push(ev(0x475E70, &[]));
    outcome.header_value = header_value;
    events.push(ev(0x4892C0, &[a1, 1, fb(header_value as f32)]));
    for i in 1..4 {
        events.push(ev(0x489410, &[a1, 0]));
        events.push(ev(0x530080, &[0x1BE]));
        let text = format!("{} {}", label(0x1BE), i);
        events.push(ev(0x489200, &[a1, i, 0]));
        if limit_before < i {
            events.push(ev(0x489200, &[a1, 1, i]));
            outcome.rows.push((i, 0, text));
        } else {
            events.push(ev(0x475E20, &[i]));
            let value = values[i as usize];
            events.push(ev(0x4892C0, &[a1, 1, fb(value as f32)]));
            outcome.rows.push((i, value, text));
        }
    }
    events.push(ev(0x489410, &[a1, 0]));
    events.push(ev(0x489410, &[a1, 0]));
    events.push(ev(0x4891C0, &[a1, 0x16C]));
    events.push(ev(0x4520B0, &[]));
    events.push(ev(0x4892C0, &[a1, 1, fb(footer)]));
    outcome.footer = footer;
    outcome.result = final_result;
    outcome
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retail_align_upgrade40_sub_510890_basename() {
        let mut buf = [0u8; 29];
        let bs = char::from(92);
        let path = format!("C:{}dir{}file.bin", bs, bs);
        let ret = sub_510890_upgrade(7, &path, 9, &mut buf, |a, p, c| {
            assert_eq!((a, c), (7, 9));
            assert_eq!(p, "file.bin");
            42
        });
        assert_eq!(ret, 42);
        assert_eq!(&buf[..8], b"file.bin");
        assert!(buf[8..].iter().all(|b| *b == 0));
        let plain = "plain.txt";
        let mut seen = String::new();
        sub_510890_upgrade(1, plain, 2, &mut buf, |_, p, _| {
            seen = p.to_string();
            0
        });
        assert_eq!(seen, "plain.txt");
        let long = "y".repeat(40);
        let mut length = 0;
        sub_510890_upgrade(1, &long, 2, &mut buf, |_, p, _| {
            length = p.len();
            0
        });
        assert_eq!(length, 29);
        sub_510890_upgrade(1, "", 2, &mut buf, |_, p, _| {
            assert_eq!(p, "");
            0
        });
    }

    #[test]
    fn retail_align_upgrade40_sub_50f4f0_timeout_handler() {
        assert_eq!(sub_50f4f0_threshold_index(2, 1), 28);
        let mut state = Sub50f4f0State::default();
        let mut events = Vec::new();
        assert!(!sub_50f4f0_upgrade(
            &mut state,
            0,
            2,
            1,
            0.0,
            10.0,
            7,
            0,
            (1, 2),
            0.5,
            &mut events
        ));
        assert!(events.is_empty());
        state.active = true;
        let ran = sub_50f4f0_upgrade(
            &mut state,
            0,
            2,
            1,
            10.0,
            10.0,
            77,
            0,
            (3, 4),
            0.5,
            &mut events,
        );
        assert!(ran);
        assert_eq!(state.transition, 1);
        assert_eq!(state.time_field, 0.0);
        let targets: Vec<u32> = events.iter().map(|e| e.target).collect();
        assert_eq!(
            targets,
            [0x4E9830, 0x4EFE80, 0x522AD0, 0x4F0080, 0x4F0190, 0x4EFF00, 0x522F70, 0x4EFEA0]
        );
        assert_eq!(events[4].args, [77]);
        assert_eq!(events[6].args, [3, 4]);
        assert_eq!(events[7].args, [2, fb(0.0 - 0.5)]);
        let mut over = Sub50f4f0State {
            active: true,
            ..Default::default()
        };
        events.clear();
        assert!(!sub_50f4f0_upgrade(
            &mut over,
            0,
            2,
            1,
            10.1,
            10.0,
            0,
            0,
            (0, 0),
            0.5,
            &mut events
        ));
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].target, 0x4E9830);
        events.clear();
        assert!(sub_50f4f0_upgrade(
            &mut over,
            0,
            2,
            1,
            0.0,
            0.0,
            0,
            1,
            (5, 6),
            0.25,
            &mut events
        ));
        assert!(!events.iter().any(|e| e.target == 0x522F70));
        assert!(sub_50f4f0_upgrade(
            &mut over,
            0,
            2,
            1,
            f64::NAN,
            0.0,
            0,
            0,
            (5, 6),
            0.25,
            &mut events
        ));
    }

    #[test]
    fn retail_align_upgrade40_sub_50f3c0_probe_dispatch() {
        let mut state = Sub50f3c0State::default();
        let mut events = Vec::new();
        assert!(!sub_50f3c0_upgrade(
            &mut state,
            1,
            0,
            0.0,
            1.0,
            0,
            0,
            (0, 0),
            0.0,
            |_, _| 0,
            &mut events
        ));
        state.active = true;
        assert!(sub_50f3c0_upgrade(
            &mut state,
            1,
            0,
            0.5,
            1.0,
            5,
            0,
            (6, 7),
            0.1,
            |_, field| {
                *field = 0.25;
                2
            },
            &mut events
        ));
        assert_eq!(state.transition, 2);
        assert_eq!(state.time_field, 0.25);
        assert!(events.iter().any(|e| e.target == 0x461B70));
        assert_eq!(events.last().unwrap().args, [1, fb(0.15)]);
        events.clear();
        sub_50f3c0_upgrade(
            &mut state,
            2,
            0,
            0.0,
            1.0,
            0,
            0,
            (0, 0),
            0.0,
            |_, _| 1,
            &mut events,
        );
        assert!(events.iter().any(|e| e.target == 0x461B40));
        events.clear();
        sub_50f3c0_upgrade(
            &mut state,
            2,
            0,
            0.0,
            1.0,
            0,
            0,
            (0, 0),
            0.0,
            |_, _| 4,
            &mut events,
        );
        assert!(!events
            .iter()
            .any(|e| e.target == 0x461B40 || e.target == 0x461B70));
        events.clear();
        assert!(!sub_50f3c0_upgrade(
            &mut state,
            2,
            0,
            2.0,
            1.0,
            0,
            0,
            (0, 0),
            0.0,
            |_, _| 0,
            &mut events
        ));
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].target, 0x4E9830);
    }

    #[test]
    fn retail_align_upgrade40_sub_5131b0_transition_probe() {
        let mut events = Vec::new();
        assert_eq!(
            sub_5131b0_upgrade(3, 5, Some(5), None, 11, 22, &mut events),
            5
        );
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].target, 0x511DF0);
        events.clear();
        assert_eq!(
            sub_5131b0_upgrade(3, 7, None, Some(7), 11, 22, &mut events),
            7
        );
        assert_eq!(events.len(), 1);
        events.clear();
        assert_eq!(
            sub_5131b0_upgrade(3, 9, None, Some(7), 11, 22, &mut events),
            22
        );
        let targets: Vec<u32> = events.iter().map(|e| e.target).collect();
        assert_eq!(targets, [0x511DF0, 0x43DB90, 0x43DC80, 0x4414E0, 0x43A740]);
        events.clear();
        assert_eq!(
            sub_5131b0_upgrade(3, 31, Some(1), None, 11, 22, &mut events),
            11
        );
        assert_eq!(events[1].args, [3, 31]);
        assert_eq!(events[1].target, 0x43DC80);
        assert!(!events.iter().any(|e| e.target == 0x43DB90));
        events.clear();
        assert_eq!(
            sub_5131b0_upgrade(3, 3, None, None, 11, 22, &mut events),
            11
        );
        assert_eq!(events[1].args, [3, 3]);
        assert_eq!(events[2].args, [3, 0]);
    }

    #[test]
    fn retail_align_upgrade40_sub_511270_tolerance_and_deadline() {
        let mut globals = Sub511270Globals {
            x_ref: 100,
            y_ref: 200,
            z_ref: 300,
            deadline: 0,
            clock: 0,
            clear_pending: 1,
        };
        let mut events = Vec::new();
        let sample = Sub511270Sample {
            v4: 101,
            v5: 199,
            v6: 300,
        };
        assert_eq!(
            sub_511270_upgrade(&mut globals, sample, 0, 5, 6, 7, &mut events),
            300
        );
        assert_eq!(
            events.iter().map(|e| e.target).collect::<Vec<_>>(),
            [0x51A360, 0x46D730]
        );
        events.clear();
        let outside = Sub511270Sample {
            v4: 102,
            v5: 200,
            v6: 300,
        };
        assert_eq!(
            sub_511270_upgrade(&mut globals, outside, 0, 5, 6, 7, &mut events),
            6
        );
        assert_eq!(events[2].target, 0x511240);
        events.clear();
        let zmismatch = Sub511270Sample {
            v4: 100,
            v5: 200,
            v6: 299,
        };
        assert_eq!(
            sub_511270_upgrade(&mut globals, zmismatch, 0, 5, 6, 7, &mut events),
            6
        );
        globals.deadline = 1000;
        events.clear();
        let inside = Sub511270Sample {
            v4: 100,
            v5: 200,
            v6: 300,
        };
        assert_eq!(
            sub_511270_upgrade(&mut globals, inside, 999, 5, 6, 7, &mut events),
            7
        );
        assert!(!events.iter().any(|e| e.target == 0x511210));
        assert_eq!(events.last().unwrap().target, 0x46CFD0);
        events.clear();
        globals.clear_pending = 1;
        assert_eq!(
            sub_511270_upgrade(&mut globals, inside, 1000, 5, 6, 7, &mut events),
            7
        );
        assert_eq!(globals.clear_pending, 0);
        assert!(events.iter().any(|e| e.target == 0x511210));
        assert_eq!(events.last().unwrap().target, 0x46CFD0);
    }

    #[test]
    fn retail_align_upgrade40_sub_4f6dd0_rotation_accumulator() {
        let mut accum = 0.0f32;
        let mut out = [9.0f32; 9];
        let below = f32::from_bits(SUB_4F6DD0_EPS_BITS - 1);
        assert!(!sub_4f6dd0_upgrade(below, 0.0, 0.0, &mut accum, &mut out));
        assert_eq!(accum, 0.0);
        assert_eq!(out, [9.0; 9]);
        let exact = f32::from_bits(SUB_4F6DD0_EPS_BITS);
        assert!(sub_4f6dd0_upgrade(exact, 0.0, 0.0, &mut accum, &mut out));
        assert_eq!(accum, exact);
        assert_eq!(out[0], 1.0);
        assert_eq!(out[4], 1.0);
        let mut accum = 0.0f32;
        let mut out = [0.0f32; 9];
        assert!(sub_4f6dd0_upgrade(0.25, 0.5, 0.5, &mut accum, &mut out));
        assert_eq!(accum, 1.25);
        let expected = nfs4_engine::retail_math::retail_mat3_mul(
            nfs4_engine::retail_math::retail_mat3_mul(
                nfs4_engine::retail_math::retail_rotation_x_inverse(0.25),
                nfs4_engine::retail_math::retail_rotation_y_inverse(0.5),
            ),
            nfs4_engine::retail_math::retail_rotation_z_inverse(0.5),
        );
        assert_eq!(out, expected);
        let mut out2 = [0.0f32; 9];
        assert!(sub_4f6dd0_upgrade(0.0, 0.1, 0.0, &mut accum, &mut out2));
        assert_eq!(
            out2,
            nfs4_engine::retail_math::retail_rotation_y_inverse(0.1)
        );
    }

    #[test]
    fn retail_align_upgrade40_sub_4f6ef0_quantized_step() {
        let base = Sub4f6ef0State {
            active: true,
            matrix: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
            v22_24: [0.0, 0.0, 4.0],
            accum: 0.0,
            counter: 7,
        };
        let mut state = base.clone();
        let mut events = Vec::new();
        assert!(!sub_4f6ef0_upgrade(&mut state, 64, 0.0, 2, 1, &mut events));
        assert!(events.is_empty());
        let mut inactive = base.clone();
        inactive.active = false;
        assert!(!sub_4f6ef0_upgrade(
            &mut inactive,
            64,
            0.0,
            1,
            1,
            &mut events
        ));
        assert!(sub_4f6ef0_upgrade(&mut state, 64, 0.0, 1, 1, &mut events));
        assert_eq!(state.counter, 64);
        assert_eq!(state.accum, 0.0);
        assert_eq!(
            events.iter().map(|e| e.target).collect::<Vec<_>>(),
            [0x4F6DD0, 0x54B9E0, 0x5076B0, 0x4F3640]
        );
        let expected = nfs4_engine::retail_math::retail_mat3_mul(
            base.matrix,
            nfs4_engine::retail_math::retail_rotation_z_inverse(4.0 / 64.0),
        );
        assert_eq!(state.matrix, expected);
        events.clear();
        let mut state = base.clone();
        state.v22_24 = [0.0, 0.0, 1.0];
        state.counter = 1;
        assert!(sub_4f6ef0_upgrade(&mut state, 64, 0.0, 0, 0, &mut events));
        assert_eq!(state.counter, 64);
        assert!(events.iter().any(|e| e.target == 0x5076B0));
        events.clear();
        let mut state = base.clone();
        state.v22_24 = [0.0, 0.0, 16.0];
        assert!(sub_4f6ef0_upgrade(&mut state, 16, 4.0, 0, 0, &mut events));
        assert_eq!(state.counter, 16);
        assert!(events.iter().any(|e| e.target == 0x5076B0));
        events.clear();
        let mut state = base.clone();
        state.v22_24 = [0.0, 0.0, 0.0];
        assert!(sub_4f6ef0_upgrade(&mut state, 64, 0.0, 0, 0, &mut events));
        assert_eq!(
            events.iter().map(|e| e.target).collect::<Vec<_>>(),
            [0x4F6DD0, 0x4F3640]
        );
    }

    #[test]
    fn retail_align_upgrade40_sub_4e9880_spherical_rotation() {
        let v = [0.0f32, 0.0, 1.0];
        let mut a = v;
        sub_4e9880_upgrade(&mut a, 0.25, 0.0, 0.0);
        let ang1 = (crate::retail_state_ops104::sub_547250(v[2], v[1]) + 0.25) as f32;
        assert_eq!(
            a[2],
            nfs4_engine::retail_math::retail_sin_turns(ang1) as f32
        );
        assert_eq!(
            a[1],
            nfs4_engine::retail_math::retail_cos_turns(ang1) as f32
        );
        let mut b = [1.0f32, 0.0, 0.0];
        sub_4e9880_upgrade(&mut b, 0.0, 0.25, 0.0);
        assert_eq!(b[0], nfs4_engine::retail_math::retail_sin_turns(0.5) as f32);
        assert_eq!(b[1], nfs4_engine::retail_math::retail_cos_turns(0.5) as f32);
        let mut c = [1.0f32, 0.0, 0.0];
        sub_4e9880_upgrade(&mut c, 0.0, 0.0, 0.25);
        assert_eq!(c[0], nfs4_engine::retail_math::retail_sin_turns(0.5) as f32);
        assert_eq!(c[2], nfs4_engine::retail_math::retail_cos_turns(0.5) as f32);
        let mut same = [0.2f32, -0.3, 0.4];
        let copy = same;
        sub_4e9880_upgrade(&mut same, -0.0, 0.0, 0.0);
        assert_eq!(same, copy);
    }

    #[test]
    fn retail_align_upgrade40_sub_5076b0_resample_loop() {
        let m = [2.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let mut weights = [0.0f32; 16];
        weights[1] = 1.0;
        let out = sub_5076b0_upgrade(m, 5, &weights);
        assert_eq!(out[0], 8.0);
        assert_eq!(out[4], 1.0);
        assert_eq!(out[8], 1.0);
        weights[10] = 1.0;
        let clamped = sub_5076b0_upgrade(m, 5, &weights);
        assert_eq!(clamped, out);
        let extended = sub_5076b0_upgrade(m, 12, &weights);
        assert!(extended[0] > out[0]);
        assert_eq!(extended[4], 1.0);
        assert_eq!(extended[8], 1.0);
    }

    #[test]
    fn retail_align_upgrade40_sub_4f51a0_five_dots() {
        let origin = [0.0f32, 0.0, 0.0];
        let direction = [1.0f32, 2.0, 3.0];
        let points = [
            [1.0, 2.0, 3.0],
            [4.0, 5.0, 6.0],
            [-1.0, 0.0, 0.0],
            [0.5, -0.5, 1.0],
            [9.0, 1.0, 0.0],
        ];
        let mut events = Vec::new();
        let out = sub_4f51a0_upgrade(1, 0, origin, direction, &points, &mut events);
        let expected: Vec<f32> = points
            .iter()
            .map(|p| nfs4_engine::retail_math::retail_dot3(*p, direction) as f32)
            .collect();
        assert_eq!(out.to_vec(), expected);
        assert_eq!(events.len(), 2);
        assert_eq!(events[0].target, 0x45DC20);
        assert_eq!(events[1].args, [5]);
        assert_eq!(
            sub_4f51a0_upgrade(0, 0, origin, direction, &points, &mut events),
            [0.0; 5]
        );
        assert_eq!(
            sub_4f51a0_upgrade(1, 1, origin, direction, &points, &mut events),
            [0.0; 5]
        );
        assert_eq!(events.len(), 6);
    }

    #[test]
    fn retail_align_upgrade40_sub_50ba00_negative_clamp() {
        assert_eq!(sub_50ba00_upgrade(1.0, false, 1, 0, 0), 0.0);
        assert_eq!(sub_50ba00_upgrade(1.0, true, 0, 0, 0), 0.0);
        assert_eq!(sub_50ba00_upgrade(1.0, true, 14, 0, 0), 0.0);
        assert_eq!(sub_50ba00_upgrade(1.0, true, 0x0F, 0, 1_063_675_494), 0.0);
        assert_eq!(sub_50ba00_upgrade(-0.1, true, 1, 0, 1_063_675_494), -0.1);
        assert_eq!(
            sub_50ba00_upgrade(-1.0, true, 1, 0, 1_063_675_494),
            SUB_50BA00_DIM
        );
        assert_eq!(sub_50ba00_upgrade(1.0, true, 1, 0, 1_063_675_494), 0.0);
        assert_eq!(sub_50ba00_upgrade(1.0, true, 1, 1, 0), SUB_50BA00_DIM);
        assert_eq!(sub_50ba00_upgrade(-1.0, true, 1, 1, 0), 0.0);
        assert_eq!(sub_50ba00_upgrade(0.0, true, 0x1E, 0, 1_063_675_493), 0.0);
        assert_eq!(SUB_50BA00_DIM, -0.15f32);
    }

    #[test]
    fn retail_align_upgrade40_sub_51d380_dispatch_kinds() {
        let mut state = Sub51d380State::default();
        let mut events = Vec::new();
        assert_eq!(
            sub_51d380_upgrade(&mut state, 1, 0, 44, 9, 55, 0, &mut events),
            9
        );
        assert_eq!(state.dword_85545c, 44);
        assert_eq!(state.dword_855454, 1);
        assert!(events.is_empty());
        state.word_82650c = 1;
        state.dword_85545c = 0;
        assert_eq!(
            sub_51d380_upgrade(&mut state, 1, 0, 44, 9, 55, 0, &mut events),
            9
        );
        assert_eq!(state.dword_85545c, 55);
        assert_eq!(
            events.iter().map(|e| e.target).collect::<Vec<_>>(),
            [0x521740, 0x4FB400]
        );
        assert_eq!(events[1].args, [0, 55, 12]);
        events.clear();
        sub_51d380_upgrade(&mut state, 1, 0, 44, 9, 55, 0, &mut events);
        assert_eq!(
            events.iter().map(|e| e.target).collect::<Vec<_>>(),
            [0x521740]
        );
        events.clear();
        sub_51d380_upgrade(&mut state, 1, 1, 0, 0, 0, 0, &mut events);
        assert_eq!(state.dword_855458, 1);
        state.word_82650c = 0;
        sub_51d380_upgrade(&mut state, 1, 1, 0, 0, 0, 0, &mut events);
        assert_eq!(state.word_8264ce, 9);
        sub_51d380_upgrade(&mut state, 1, 2, 0, 0, 0, 0, &mut events);
        assert_eq!(state.word_8264ce, 10);
        sub_51d380_upgrade(&mut state, 1, 3, 0, 0, 0, 0, &mut events);
        assert_eq!(state.word_8264ce, 11);
        state.word_82650c = 1;
        events.clear();
        assert_eq!(
            sub_51d380_upgrade(&mut state, 1, 3, 0, 0, 0, 3, &mut events),
            0
        );
        assert_eq!(state.word_8264ec[3], 11);
        assert_eq!(events.last().unwrap().target, 0x4FBB50);
        sub_51d380_upgrade(&mut state, 1, 3, 0, 0, 0, 8, &mut events);
        assert_eq!(state.word_8264ec[0], 0);
        sub_51d380_upgrade(&mut state, 1, 9, 0, 0, 0, 0, &mut events);
        assert_eq!(state.word_8264ec[3], 11);
    }

    #[test]
    fn retail_align_upgrade40_sub_4fbbf0_slot_scan() {
        let present = [false, true, false, true, true, false, true];
        let extra = [10, 11, 12, 13, 14, 15, 16];
        let fbb = [1, 2, 3, 4, 5, 6, 7];
        let mut state = Sub4fbbf0State::default();
        let mut events = Vec::new();
        let result = sub_4fbbf0_upgrade(
            &mut state,
            &present,
            true,
            1,
            0x1111,
            0x2222,
            &extra,
            &fbb,
            77,
            &mut events,
        );
        assert_eq!(result, 77);
        assert_eq!(state.count, 5);
        assert_eq!(state.slots[1], 0x826140 + 112);
        assert_eq!(state.slots[2], 0x826140 + 112 * 3);
        assert_eq!(state.slots[3], 0x826140 + 112 * 4);
        assert_eq!(state.slots[4], 0x826140 + 112 * 6);
        assert_eq!(state.pair[0], 0x1111);
        assert_eq!(state.pair[1], 11);
        assert_eq!(state.pair[2], 13);
        assert_eq!(state.pair[3], 14);
        assert_eq!(state.pair[4], 16);
        assert_eq!(state.status, [0, 1, 2, 3, 4, 5, 6, 7]);
        assert_eq!(state.words_4fc, [0; 8]);
        assert_eq!(events.iter().filter(|e| e.target == 0x4FBB50).count(), 7);
        let sends: Vec<&Ev> = events.iter().filter(|e| e.target == 0x4FB400).collect();
        assert_eq!(sends.len(), 4);
        assert_eq!(sends[0].args, [1, 0x3C]);
        assert_eq!(sends[3].args, [4, 0x3C]);
        assert_eq!(events.last().unwrap().target, 0x4EA750);
        events.clear();
        let result = sub_4fbbf0_upgrade(
            &mut state,
            &present,
            false,
            7,
            1,
            2,
            &extra,
            &fbb,
            88,
            &mut events,
        );
        assert_eq!(result, 88);
        assert_eq!(state.count, 1);
        assert!(!events.iter().any(|e| e.target == 0x4FB400));
        assert_eq!(state.pair[1], 2);
        assert_eq!(state.pair[2], 0);
    }

    #[test]
    fn retail_align_upgrade40_sub_4d09b0_paper_gates_and_footer() {
        let mut events = Vec::new();
        assert!(!sub_4d09b0_upgrade(
            3,
            0,
            0,
            0,
            false,
            100,
            100,
            0,
            1.0,
            1.0,
            1,
            &mut events
        ));
        assert!(events.is_empty());
        assert!(!sub_4d09b0_upgrade(
            0,
            0,
            2,
            1,
            false,
            100,
            100,
            0,
            1.0,
            1.0,
            1,
            &mut events
        ));
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].target, 0x51EDA0);
        events.clear();
        assert!(!sub_4d09b0_upgrade(
            0,
            0,
            0,
            0,
            false,
            68,
            100,
            0,
            1.0,
            1.0,
            1,
            &mut events
        ));
        assert!(!sub_4d09b0_upgrade(
            0,
            0,
            0,
            0,
            false,
            324,
            100,
            0,
            1.0,
            1.0,
            1,
            &mut events
        ));
        assert!(!sub_4d09b0_upgrade(
            0,
            0,
            0,
            0,
            false,
            100,
            100,
            4,
            1.0,
            1.0,
            1,
            &mut events
        ));
        assert!(sub_4d09b0_upgrade(
            0,
            0,
            0,
            0,
            false,
            69,
            100,
            0,
            1.0,
            1.0,
            9,
            &mut events
        ));
        let targets: Vec<u32> = events.iter().map(|e| e.target).collect();
        assert_eq!(
            targets,
            [0x469170, 0x9E7FEC, 0x469170, 0x4D0D20, 0x4D0D20, 0x4D0D20, 0x4D0D20, 0x4D0C10]
        );
        assert_eq!(events[1].args, [fb(224.0), fb(416.0), fb(416.0), fb(224.0)]);
        assert_eq!(events[2].args, [1, 9]);
        assert_eq!(
            events[3].args,
            [fb(224.0), fb(144.0), 0xFFFF_0000u32 as i32]
        );
        assert_eq!(
            events[4].args,
            [fb(272.0), fb(144.0), 0xFFFF_0000u32 as i32]
        );
        assert_eq!(
            events[5].args,
            [fb(320.0), fb(144.0), 0xFFFF_0000u32 as i32]
        );
        assert_eq!(
            events[6].args,
            [fb(368.0), fb(144.0), 0xFF00_FF00u32 as i32]
        );
        assert_eq!(
            events[7].args,
            [fb(72.0), fb(356.0), fb(136.0), 0xA000_FF00u32 as i32]
        );
        for (mode, y, color) in [
            (3u8, 212.0f32, 0xA0FF_0000u32),
            (2, 260.0, 0xA0FF_0000),
            (1, 308.0, 0xA0FF_0000),
        ] {
            events.clear();
            assert!(sub_4d09b0_upgrade(
                0,
                0,
                0,
                0,
                false,
                100,
                100,
                mode,
                1.0,
                1.0,
                0,
                &mut events
            ));
            assert_eq!(
                events.last().unwrap().args,
                [fb(72.0), fb(y), fb(136.0), color as i32]
            );
        }
    }

    #[test]
    fn retail_align_upgrade40_sub_4e74b0_banner() {
        let mut events = Vec::new();
        assert!(
            sub_4e74b0_upgrade(false, 640, 480, true, false, "A", "B", 1, &mut events).is_none()
        );
        assert!(events.is_empty());
        let out = sub_4e74b0_upgrade(true, 640, 480, true, false, "A", "B", fb(7.5), &mut events)
            .unwrap();
        assert_eq!(out.text, " ... A");
        assert_eq!((out.x, out.y), (445, 8));
        assert_eq!(out.color, 0xFFB3_B3B3);
        assert_eq!(out.scaled_w, 1.0);
        assert_eq!(out.scaled_h, 1.0);
        let targets: Vec<u32> = events.iter().map(|e| e.target).collect();
        assert_eq!(
            targets,
            [
                0x519FA0, 0x469390, 0x52F950, 0x530080, 0x545E80, 0x52F670, 0x52F810, 0x9E7FF0,
                0x9E7FE0
            ]
        );
        assert_eq!(events[3].args, [0x31F]);
        assert_eq!(events[4].args, [0x31F]);
        assert_eq!(events[5].args, [445, 8]);
        events.clear();
        let out =
            sub_4e74b0_upgrade(true, 320, 240, false, false, "A", "B", 0, &mut events).unwrap();
        assert_eq!(out.text, " ... B");
        assert_eq!(events[3].args, [0x346]);
        events.clear();
        let out =
            sub_4e74b0_upgrade(true, 320, 240, false, true, "A", "B", 0, &mut events).unwrap();
        assert_eq!(out.text, " ... A");
        assert_eq!(out.x, 222);
        assert_eq!(out.y, 4);
    }

    #[test]
    fn retail_align_upgrade40_sub_4de9b0_thresholds() {
        assert_eq!(sub_4de9b0_threshold(0), 2820);
        assert_eq!(sub_4de9b0_threshold(1), 516);
        assert_eq!(sub_4de9b0_threshold(3), 1028);
        assert_eq!(sub_4de9b0_threshold(10), 2820);
        let mut events = Vec::new();
        let out = sub_4de9b0_upgrade(0, [0, 1, 10], &mut events);
        assert_eq!(out, [2820, 516, 2820]);
        assert_eq!(events[0].target, 0x4E0330);
        assert_eq!(events[1].target, 0x4DF780);
        assert_eq!(events.len(), 1 + 19 + 3);
        events.clear();
        let out = sub_4de9b0_upgrade(1, [3, 0, 2], &mut events);
        assert_eq!(out, [1028, 2820, 772]);
        assert_eq!(events.len(), 1 + 38 + 3);
    }

    #[test]
    fn retail_align_upgrade40_sub_514c90_timer_text() {
        let mut events = Vec::new();
        let widths = [10u8, 20, 30];
        assert!(
            sub_514c90_upgrade(9, 0, "x", 0, 0, false, 0, 0, 0, &widths, 0, &mut events).is_none()
        );
        assert!(events.is_empty());
        let out = sub_514c90_upgrade(
            3,
            0,
            "abc",
            0,
            0,
            false,
            1,
            100,
            0x0001_0000,
            &widths,
            0,
            &mut events,
        )
        .unwrap();
        assert_eq!(out.text.as_deref(), Some("abc"));
        assert_eq!(out.x, 105);
        assert_eq!(out.color, -1);
        assert_eq!(out.width, 10);
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].target, 0x49F4F0);
        assert_eq!(events[0].args, [105, -1, 10, 5, 0]);
        events.clear();
        let out = sub_514c90_upgrade(
            3,
            1,
            "abc",
            100_000,
            0,
            true,
            9,
            0,
            0x0002_0000,
            &widths,
            100_000,
            &mut events,
        )
        .unwrap();
        assert_eq!(out.color, -13_305_387);
        assert_eq!(out.width, 20);
        assert_eq!(out.x, 10);
        assert_eq!(out.text.as_deref(), Some("0"));
        assert_eq!(
            events.iter().map(|e| e.target).collect::<Vec<_>>(),
            [0x555270, 0x49F4F0]
        );
        events.clear();
        let out = sub_514c90_upgrade(
            3,
            1,
            "abc",
            0,
            0,
            false,
            3,
            0,
            0,
            &widths,
            86_400,
            &mut events,
        )
        .unwrap();
        assert_eq!(out.color, -8_388_608);
        assert_eq!(out.text.as_deref(), Some("1"));
        events.clear();
        let out = sub_514c90_upgrade(
            3,
            2,
            "abc",
            0,
            100_000,
            false,
            3,
            0,
            0,
            &widths,
            100_000,
            &mut events,
        )
        .unwrap();
        assert_eq!(out.text.as_deref(), Some("0"));
        assert_eq!(out.width, 30);
        events.clear();
        let out =
            sub_514c90_upgrade(3, 3, "abc", 0, 0, false, 3, 0, 0, &widths, 0, &mut events).unwrap();
        assert!(out.text.is_none());
        assert!(events.is_empty());
    }

    #[test]
    fn retail_align_upgrade40_sub_4ed8a0_blend_and_refresh() {
        let mut state = Sub4ed8a0State {
            a1_0: 11,
            count: 2,
            a1_71: 2,
            input_weight: vec![0.5, 0.0],
            v8: vec![[1.0, 2.0, 3.0], [9.0, 9.0, 9.0]],
            v7: vec![[5.0, 6.0, 7.0], [1.0, 1.0, 1.0]],
            v10: vec![[2.0, 2.0, 2.0], [4.0, 4.0, 4.0]],
            v17: vec![[6.0, 6.0, 6.0], [8.0, 8.0, 8.0]],
            ..Default::default()
        };
        let mut events = Vec::new();
        assert_eq!(
            sub_4ed8a0_upgrade(&mut state, 1, 11, 2, 0.5, &mut events),
            0
        );
        assert_eq!(
            sub_4ed8a0_upgrade(&mut state, 0, 12, 2, 0.5, &mut events),
            0
        );
        assert_eq!(
            sub_4ed8a0_upgrade(&mut state, 0, 11, 3, 0.5, &mut events),
            0
        );
        assert!(events.is_empty());
        assert_eq!(
            sub_4ed8a0_upgrade(&mut state, 0, 11, 2, 0.5, &mut events),
            1
        );
        assert_eq!(state.out_weight, [0.25, 0.0]);
        assert_eq!(state.flags, [1, 0]);
        assert_eq!(state.v6[0], [2.0, 3.0, 4.0]);
        assert_eq!(state.v6[1], [0.0, 0.0, 0.0]);
        assert_eq!(state.v9[0], [3.0, 3.0, 3.0]);
        assert_eq!(state.v9[1], [0.0, 0.0, 0.0]);
        assert_eq!(events, [ev(0x4ED0E0, &[0]), ev(0x4ED0E0, &[1])]);
    }

    #[test]
    fn retail_align_upgrade40_sub_4dc000_quad_style() {
        let mut events = Vec::new();
        let out = sub_4dc000_upgrade(
            0,
            42,
            true,
            false,
            false,
            0,
            0,
            0,
            0,
            0,
            [10.0, 20.0],
            &mut events,
        );
        assert_eq!(out.color, -16_777_216);
        assert_eq!((out.width, out.height), (84.0, 84.0));
        assert_eq!((out.x0, out.y0, out.x1, out.y1), (-32.0, -22.0, 52.0, 62.0));
        assert_eq!(events.len(), 2);
        assert_eq!(events[0].args, [42, fb(10.0), fb(20.0)]);
        assert_eq!(events[1].target, 0x4D12C0);
        assert_eq!(
            &events[1].args[..5],
            &[fb(-22.0), fb(-32.0), fb(62.0), fb(52.0), -16_777_216]
        );
        assert_eq!(
            &events[1].args[5..],
            &[
                fb(0.015_625),
                fb(0.015_625),
                fb(0.984_375),
                fb(0.984_375),
                1
            ]
        );
        let out = sub_4dc000_upgrade(
            0,
            42,
            false,
            true,
            false,
            0,
            0,
            0,
            0,
            0,
            [0.0, 0.0],
            &mut events,
        );
        assert_eq!(out.color, -12_632_065);
        assert_eq!((out.width, out.height), (132.0, 132.0));
        let out = sub_4dc000_upgrade(
            0,
            42,
            false,
            false,
            true,
            100,
            50,
            0,
            0,
            0,
            [0.0, 0.0],
            &mut events,
        );
        assert_eq!(out.color, -256);
        assert_eq!((out.width, out.height), (84.0, 84.0));
        let out = sub_4dc000_upgrade(
            0,
            42,
            false,
            false,
            true,
            100,
            100,
            0,
            0,
            0,
            [0.0, 0.0],
            &mut events,
        );
        assert_eq!(out.color, -12_632_065);
        assert_eq!((out.width, out.height), (54.0, 54.0));
        let out = sub_4dc000_upgrade(
            0,
            42,
            false,
            false,
            false,
            0,
            32,
            0x10,
            0,
            0,
            [0.0, 0.0],
            &mut events,
        );
        assert_eq!(out.color, -16_776_968);
        let out = sub_4dc000_upgrade(
            0,
            42,
            false,
            false,
            false,
            0,
            0,
            0x10,
            0,
            0,
            [0.0, 0.0],
            &mut events,
        );
        assert_eq!(out.color, -524_288);
        let out = sub_4dc000_upgrade(
            0,
            42,
            false,
            false,
            false,
            0,
            0,
            0,
            0,
            7,
            [0.0, 0.0],
            &mut events,
        );
        assert_eq!(out.color, -16_713_728);
        let out = sub_4dc000_upgrade(
            0,
            42,
            false,
            false,
            false,
            0,
            0,
            0x10,
            0,
            7,
            [0.0, 0.0],
            &mut events,
        );
        assert_eq!(out.color, -524_288);
    }

    #[test]
    fn retail_align_upgrade40_sub_4eb210_car_profile_path() {
        let mut events = Vec::new();
        let out = sub_4eb210_upgrade(77, 5, "", false, &mut events);
        assert_eq!(out.fields, [0, 5, 77, 0, 0]);
        assert_eq!(out.result, 0);
        assert!(out.path.is_none());
        assert!(events.is_empty());
        let bs = char::from(92);
        let base = format!("C:{}base{}", bs, bs);
        let expected = format!("C:{}base{}Data{}Carp.txt", bs, bs, bs);
        let out = sub_4eb210_upgrade(0, 5, &base, true, &mut events);
        assert_eq!(out.fields, [0, 5, 0, 0, 1]);
        assert_eq!(out.path.as_deref(), Some(expected.as_str()));
        assert_eq!(out.result, 0);
        assert_eq!(
            events.iter().map(|e| e.target).collect::<Vec<_>>(),
            [0x4FC9D0, 0x4A0540, 0x546118]
        );
        events.clear();
        let out = sub_4eb210_upgrade(0, 5, &base, false, &mut events);
        assert_eq!(out.result, -1);
        assert_eq!(out.fields[4], 0);
        let report = out.report.unwrap();
        assert!(report.contains("AMF=50 "));
        assert!(report.contains("Carp.txt"));
        assert!(report.contains("(1114)"));
        assert!(events.iter().any(|e| e.target == 0x548520));
        assert_eq!(events.last().unwrap().args, [0x50, 0x45A]);
    }

    #[test]
    fn retail_align_upgrade40_sub_4d00b0_rows() {
        let mut events = Vec::new();
        let out = sub_4d00b0_upgrade(
            0,
            9,
            false,
            0.0,
            false,
            0.0,
            0,
            0,
            "S386",
            "S387",
            &mut events,
        );
        assert_eq!(out.v16, 7);
        assert_eq!(out.return_value, 28);
        assert!(out.text.is_none());
        assert!(events.is_empty());
        let out = sub_4d00b0_upgrade(
            0,
            1,
            true,
            0.0,
            false,
            10.0,
            0,
            0,
            "S386",
            "S387",
            &mut events,
        );
        assert_eq!(out.scale, 2.236_900_1);
        assert_eq!(out.key_string, 0x386);
        assert_eq!(out.text.as_deref(), Some("22 S386"));
        assert_eq!(out.return_value, 7);
        assert_eq!(
            events.iter().map(|e| e.target).collect::<Vec<_>>(),
            [0x530080, 0x546C28, 0x545E80]
        );
        assert_eq!(events[0].args, [0x386]);
        assert_eq!(events[2].args, [0x599728, 22, 0x386]);
        events.clear();
        let out = sub_4d00b0_upgrade(
            0,
            1,
            true,
            3.0,
            true,
            10.0,
            2,
            0,
            "S386",
            "S387",
            &mut events,
        );
        assert_eq!(out.scale, 3.6);
        assert_eq!(out.key_string, 0x387);
        assert_eq!(out.rounded_speed, Some(11));
        assert_eq!(out.text.as_deref(), Some("36 S387"));
        assert_eq!(
            events.iter().map(|e| e.target).collect::<Vec<_>>(),
            [0x530080, 0x530080, 0x546C28, 0x530080, 0x546C28, 0x545E80]
        );
        assert_eq!(events[0].args, [0x38E]);
        assert_eq!(events[1].args, [0x387]);
        assert_eq!(events[5].args, [0x599717, 36, 0x387]);
        events.clear();
        let out = sub_4d00b0_upgrade(
            0,
            1,
            true,
            3.0,
            true,
            10.0,
            4,
            0,
            "S386",
            "S387",
            &mut events,
        );
        assert_eq!(out.scale, 2.236_900_1);
        let out = sub_4d00b0_upgrade(
            0,
            1,
            true,
            3.0,
            true,
            10.0,
            4,
            1,
            "S386",
            "S387",
            &mut events,
        );
        assert_eq!(out.scale, 3.6);
        let out = sub_4d00b0_upgrade(
            0,
            1,
            true,
            3.0,
            true,
            10.0,
            1,
            1,
            "S386",
            "S387",
            &mut events,
        );
        assert_eq!(out.scale, 2.236_900_1);
        let out = sub_4d00b0_upgrade(
            0,
            1,
            true,
            1.0,
            true,
            10.0,
            3,
            0,
            "S386",
            "S387",
            &mut events,
        );
        assert_eq!(out.scale, 3.6);
        assert!(out.rounded_speed.is_none());
    }

    #[test]
    fn retail_align_upgrade40_sub_4d3110_text_origins() {
        let mut events = Vec::new();
        let out = sub_4d3110_upgrade(
            7,
            3,
            [10.2, 20.3, 100.4, 60.6],
            1.0,
            1.0,
            25.0,
            14.0,
            3.0,
            4.0,
            &mut events,
        );
        assert_eq!(
            (out.x0, out.y0, out.y1, out.x2, out.y2),
            (10, 28, 32, 97, 18)
        );
        let targets: Vec<u32> = events.iter().map(|e| e.target).collect();
        assert_eq!(
            targets,
            [
                0x52F950, 0x530080, 0x52F670, 0x545E80, 0x52FA80, 0x52F670, 0x545E80, 0x52F950,
                0x52FA80, 0x52F670
            ]
        );
        assert_eq!(events[2].args, [10, 28]);
        assert_eq!(events[3].args, [0x5998AB, 3]);
        assert_eq!(events[5].args, [10, 32]);
        assert_eq!(events[6].args, [0x5998AF, 7]);
        assert_eq!(events[9].args, [97, 18]);
        events.clear();
        let out = sub_4d3110_upgrade(
            1,
            2,
            [0.0, 0.0, 0.0, 0.0],
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            &mut events,
        );
        assert_eq!((out.x0, out.y0, out.y1, out.x2, out.y2), (0, 0, 0, 0, 0));
    }

    #[test]
    fn retail_align_upgrade40_sub_4e9b50_basis_derivation() {
        let mut out = [7.0f32; 9];
        let a1 = [2.0, 3.0, 4.0, 1.0, 2.0, 3.0, 1.0, 3.0, 5.0];
        sub_4e9b50_upgrade(a1, &mut out);
        assert_eq!(&out[0..3], &[1.0, 1.0, 1.0]);
        assert_eq!(&out[3..6], &[1.0, -2.0, 1.0]);
        assert_eq!(&out[6..9], &[0.0, 1.0, 2.0]);
        let mut out = [7.0f32; 9];
        sub_4e9b50_upgrade([0.0; 9], &mut out);
        assert_eq!(out, SUB_4E9B50_IDENTITY);
        let mut out = [7.0f32; 9];
        sub_4e9b50_upgrade([1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0], &mut out);
        assert_eq!(out, SUB_4E9B50_IDENTITY);
        let mut out = [7.0f32; 9];
        let a1 = [2.0, 3.0, 4.0, 2.0, 3.0, 4.0, 1.0, 3.0, 5.0];
        sub_4e9b50_upgrade(a1, &mut out);
        assert_eq!(out, SUB_4E9B50_IDENTITY);
    }

    #[test]
    fn retail_align_upgrade40_sub_505970_labels() {
        let mut events = Vec::new();
        let out = sub_505970_upgrade(9, false, 0, [1, 2, 3, 4], |_| "x".to_string(), &mut events);
        assert_eq!(out.result, 0);
        assert_eq!(
            events.iter().map(|e| e.target).collect::<Vec<_>>(),
            [0x488FB0, 0x4510F0]
        );
        events.clear();
        let lookup = |key: i32| match key {
            0x23a => "A".to_string(),
            0x23b => "B".to_string(),
            0x23c => "C".to_string(),
            0x23d => "D".to_string(),
            0x408 => "E".to_string(),
            _ => "?".to_string(),
        };
        let out = sub_505970_upgrade(9, true, 2, [10, 20, 30, 40], lookup, &mut events);
        assert_eq!(out.result, 4);
        assert_eq!(out.keys, [0x23a, 0x23c, 0x23d, 0x408]);
        assert_eq!(out.texts, ["A: 10", "C: 20", "D: 30", "E: 40"]);
        assert_eq!(events.iter().filter(|e| e.target == 0x530080).count(), 4);
        assert_eq!(events.iter().filter(|e| e.target == 0x489200).count(), 4);
        let key_events: Vec<i32> = events
            .iter()
            .filter(|e| e.target == 0x530080)
            .map(|e| e.args[0])
            .collect();
        assert_eq!(key_events, [0x23a, 0x23c, 0x23d, 0x408]);
        events.clear();
        let out = sub_505970_upgrade(9, true, 0, [10, 20, 30, 40], lookup, &mut events);
        assert_eq!(out.keys, [0x23b, 0x23c, 0x23d, 0x408]);
        assert_eq!(out.texts[0], "B: 10");
    }

    #[test]
    fn retail_align_upgrade40_sub_513070_replay_save() {
        let mut state = Sub513070State::default();
        let mut events = Vec::new();
        assert_eq!(
            sub_513070_upgrade(&mut state, false, "P:", b"abc", true, 7, 9, &mut events),
            0
        );
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].target, 0x513030);
        events.clear();
        state.gate_8290a0 = 1;
        state.tick_82909c = 5;
        state.tick_now = 99;
        state.mode_7c3c00 = 1;
        state.mode_7c4bf4 = 2;
        assert_eq!(
            sub_513070_upgrade(&mut state, true, "P:", b"abc", false, 7, 9, &mut events),
            7
        );
        assert_eq!(state.path, "P:replay.rp4");
        assert_eq!(state.tick_82909c, 5);
        assert_eq!(state.dword_82a5cc, 2);
        assert_eq!(state.dword_82ae90, 1);
        assert_eq!(state.dword_82ae94, 5);
        assert_eq!(state.snapshot.len(), 6308);
        assert_eq!(&state.snapshot[..3], b"abc");
        assert!(state.snapshot[3..].iter().all(|b| *b == 0));
        assert_eq!(
            events.iter().map(|e| e.target).collect::<Vec<_>>(),
            [0x513030, 0x4FC9D0, 0x4C6CC0, 0x4C6F40, 0x551720, 0x546118]
        );
        assert_eq!(events[2].args, [0x28EAC]);
        events.clear();
        state.gate_8290a0 = 0;
        state.mode_7c4bf4 = 4;
        assert_eq!(
            sub_513070_upgrade(&mut state, true, "P:", &[], true, 7, 9, &mut events),
            9
        );
        assert_eq!(state.tick_82909c, 99);
        assert_eq!(state.dword_82ae90, 0);
        assert_eq!(state.dword_82ae94, 99);
        assert_eq!(
            events.iter().map(|e| e.target).collect::<Vec<_>>(),
            [0x513030, 0x4FC9D0, 0x4C6CC0, 0x4C6F40, 0x551720, 0x546118, 0x512F40, 0x5462D0]
        );
        assert_eq!(events[6].args, [0x28EAC]);
        events.clear();
        assert_eq!(
            sub_513070_upgrade(&mut state, true, "P:", &[], false, 7, 9, &mut events),
            7
        );
        assert_eq!(events.last().unwrap().target, 0x546118);
        events.clear();
        state.mode_7c4bf4 = 2;
        state.mode_7c3c00 = 1;
        assert_eq!(
            sub_513070_upgrade(&mut state, true, "P:", &[], true, 7, 8, &mut events),
            8
        );
        assert!(events.iter().any(|e| e.target == 0x4C66B0));
        assert_eq!(events.last().unwrap().target, 0x5462D0);
    }

    #[test]
    fn retail_align_upgrade40_sub_51b750_screenshot_name() {
        let bs = char::from(92);
        let prefix = format!("C:{}shots", bs);
        let expected = format!("C:{}shots{}NfsHS_10.tga", bs, bs);
        let mut state = Sub51b750State { counter_853b80: 7 };
        let mut events = Vec::new();
        let exists = std::cell::Cell::new(0i32);
        let out = sub_51b750_upgrade(
            &mut state,
            2,
            &prefix,
            2,
            1920,
            1080,
            true,
            56,
            |_| {
                exists.set(exists.get() + 1);
                true
            },
            &mut events,
        );
        assert!(out.is_none());
        assert!(events.is_empty());
        let exists = std::cell::Cell::new(0i32);
        let out = sub_51b750_upgrade(
            &mut state,
            1,
            &prefix,
            2,
            1920,
            1080,
            true,
            56,
            |name| {
                exists.set(exists.get() + 1);
                assert_eq!(
                    name,
                    format!("C:{}shots{}NfsHS_{:02}.tga", bs, bs, 7 + exists.get())
                );
                exists.get() <= 2
            },
            &mut events,
        );
        assert_eq!(out.as_deref(), Some(expected.as_str()));
        assert_eq!(state.counter_853b80, 10);
        assert_eq!(exists.get(), 3);
        let targets: Vec<u32> = events.iter().map(|e| e.target).collect();
        assert_eq!(
            targets,
            [
                0x504DD0, 0x547DE0, 0x547DE0, 0x547DE0, 0x5113E0, 0x9E7FF0, 0x9E7FE0, 0x551970,
                0x54CA40, 0x551990, 0x9E7FDC, 0x9E7FC0, 0x54CDF0, 0x551E40
            ]
        );
        assert_eq!(events[7].args, [16, 1920, 1080]);
        assert_eq!(events[11].args, [0, 0, 1920, 1080, 72]);
        events.clear();
        let mut state = Sub51b750State { counter_853b80: 7 };
        let out = sub_51b750_upgrade(
            &mut state,
            1,
            "",
            0,
            10,
            20,
            false,
            0,
            |_| false,
            &mut events,
        );
        assert!(out.is_none());
        assert_eq!(
            events.iter().map(|e| e.target).collect::<Vec<_>>(),
            [0x504DD0]
        );
        events.clear();
        let out = sub_51b750_upgrade(
            &mut state,
            1,
            "P",
            0,
            10,
            20,
            false,
            0,
            |_| false,
            &mut events,
        );
        assert!(out.is_some());
        assert_eq!(events.last().unwrap().target, 0x551970);
        assert!(!events.iter().any(|e| e.target == 0x54CA40));
        assert_eq!(state.counter_853b80, 8);
    }

    #[test]
    fn retail_align_upgrade40_sub_505c00_result_list() {
        let mut events = Vec::new();
        let out = sub_505c00_upgrade(3, false, "Game", "Sub", 2, |_| 0, &mut events);
        assert_eq!(out.result, 0);
        assert_eq!(out.header, "");
        assert_eq!(
            events.iter().map(|e| e.target).collect::<Vec<_>>(),
            [0x488FB0, 0x451120]
        );
        events.clear();
        let out = sub_505c00_upgrade(
            3,
            true,
            "Game",
            "Sub",
            3,
            |i| [5, -1, 7][i as usize],
            &mut events,
        );
        assert_eq!(out.result, 3);
        assert_eq!(out.header, "Game: Sub");
        assert_eq!(out.rows, [(0, 5), (1, -1), (2, 7)]);
        assert_eq!(events.iter().filter(|e| e.target == 0x489360).count(), 2);
        assert_eq!(events.iter().filter(|e| e.target == 0x489130).count(), 1);
        let ids: Vec<i32> = events
            .iter()
            .filter(|e| e.target == 0x489360)
            .map(|e| e.args[2])
            .collect();
        assert_eq!(ids, [5, 7]);
        assert_eq!(events[0].target, 0x488FB0);
        assert_eq!(events[1].target, 0x451120);
        assert!(events
            .iter()
            .any(|e| e.target == 0x545E80 && e.args == [0x59E084]));
        assert!(events
            .iter()
            .any(|e| e.target == 0x545E80 && e.args == [0x59E089]));
        events.clear();
        let out = sub_505c00_upgrade(3, true, "G", "T", 0, |_| 0, &mut events);
        assert_eq!(out.result, 0);
        assert_eq!(out.header, "G: T");
        assert!(!events.iter().any(|e| e.target == 0x452D30));
    }

    #[test]
    fn retail_align_upgrade40_sub_50fe20_title_record() {
        let mut state = Sub50fe20State::default();
        let mut events = Vec::new();
        let ret = sub_50fe20_upgrade(0x1234_0000, 0, 0, 0, &mut state, &mut events);
        assert_eq!(ret, 0x1234_0000);
        assert_eq!(state.title, "NFS High Stakes");
        assert_eq!(state.version, 1);
        assert_eq!(state.id, 0);
        assert_eq!(state.item_count, 0);
        assert_eq!(state.items, [0; 13]);
        assert_eq!(events, [ev(0x546C10, &[0x8F0])]);
        events.clear();
        let ret = sub_50fe20_upgrade(0x1234_0000, 77, 5, 9, &mut state, &mut events);
        assert_eq!(ret, 9);
        assert_eq!(state.id, 77);
        assert_eq!(state.item_count, 13);
        assert_eq!(state.items, [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13]);
        assert_eq!(
            events.iter().map(|e| e.target).collect::<Vec<_>>(),
            [0x546C10, 0x825EF4, 0x5104D0]
        );
        assert_eq!(events[1].args, [77, 5]);
        assert_eq!(events[2].args, [5]);
        events.clear();
        let ret = sub_50fe20_upgrade(0x1234_0000, 77, 0, 9, &mut state, &mut events);
        assert_eq!(ret, 0);
        assert_eq!(
            events.iter().map(|e| e.target).collect::<Vec<_>>(),
            [0x546C10, 0x825EF4]
        );
        assert_eq!(state.id, 77);
        assert_eq!(state.item_count, 13);
    }

    #[test]
    fn retail_align_upgrade40_sub_4f1f70_connection_poll() {
        let inactive = [false, true, false, false, false, false, false];
        let mut state = Sub4f1f70State::default();
        let mut events = Vec::new();
        assert_eq!(
            sub_4f1f70_upgrade(
                &mut state,
                2,
                1,
                0,
                &inactive,
                0,
                0,
                || 0,
                || 0,
                || 0,
                &mut events
            ),
            0
        );
        assert!(events.is_empty());
        assert_eq!(
            sub_4f1f70_upgrade(
                &mut state,
                3,
                0,
                0,
                &inactive,
                0,
                55,
                || 0,
                || 0,
                || 0,
                &mut events
            ),
            55
        );
        assert_eq!(events, [ev(0x4FBF40, &[])]);
        events.clear();
        let f2ea0 = std::cell::RefCell::new(vec![0, 0, 1]);
        let e5420 = std::cell::RefCell::new(vec![1, 1]);
        let poll = std::cell::RefCell::new(vec![1, 0]);
        state.slots_present = [true, false, false, false, false, false, false, false];
        state.hiword_826566 = 3;
        state.word_8264c2 = 0;
        let result = sub_4f1f70_upgrade(
            &mut state,
            3,
            1,
            0,
            &inactive,
            100,
            0,
            || f2ea0.borrow_mut().remove(0),
            || e5420.borrow_mut().remove(0),
            || poll.borrow_mut().remove(0),
            &mut events,
        );
        assert_eq!(result, 1);
        assert_eq!(state.hiword_826566, 4);
        assert_eq!(state.dword_8244d8, 0x0FFF_FFFF);
        assert_eq!(events.iter().filter(|e| e.target == 0x4F2540).count(), 1);
        assert_eq!(events.iter().filter(|e| e.target == 0x4E5420).count(), 2);
        assert_eq!(events.iter().filter(|e| e.target == 0x4F24A0).count(), 2);
        assert_eq!(events.iter().filter(|e| e.target == 0x557AE0).count(), 2);
        assert_eq!(events.iter().filter(|e| e.target == 0x4FC3F0).count(), 1);
        assert_eq!(events.iter().filter(|e| e.target == 0x4F2CA0).count(), 1);
        assert_eq!(events.iter().filter(|e| e.target == 0x4FBBF0).count(), 1);
        let free: Vec<i32> = events
            .iter()
            .filter(|e| e.target == 0x4F24A0)
            .map(|e| e.args[0])
            .collect();
        assert_eq!(free, [1, 1]);
        events.clear();
        let e5420 = std::cell::RefCell::new(vec![0]);
        let result = sub_4f1f70_upgrade(
            &mut state,
            3,
            1,
            0,
            &inactive,
            100,
            0,
            || 0,
            || e5420.borrow_mut().remove(0),
            || 0,
            &mut events,
        );
        assert_eq!(result, 0);
        assert!(!events.iter().any(|e| e.target == 0x4FBBF0));
        events.clear();
        state.slots_present = [true; 8];
        state.word_8264c2 = 1;
        assert_eq!(
            sub_4f1f70_upgrade(
                &mut state,
                3,
                1,
                2,
                &inactive,
                0,
                0,
                || 1,
                || 0,
                || 0,
                &mut events
            ),
            1
        );
        assert!(!events.iter().any(|e| e.target == 0x557AE0));
        assert_eq!(events.last().unwrap().target, 0x4FBBF0);
    }

    #[test]
    fn retail_align_upgrade40_sub_4ea5e0_session_record() {
        let mut events = Vec::new();
        let (record, result) =
            sub_4ea5e0_upgrade(-1, 2, 0, 0, "", 0, b"", [0; 4], 0, false, 0, 5, &mut events);
        assert!(record.is_none());
        assert_eq!(result, -1);
        assert_eq!(events, [ev(0x4FBBA0, &[2])]);
        events.clear();
        let (record, result) = sub_4ea5e0_upgrade(
            3,
            2,
            0x12,
            0x3456,
            "NFS",
            0x77,
            b"ABCDEFGHIJKLMNOPQRSTUVWXYZ012345",
            [1, 2, 3, 4],
            0xFF,
            true,
            0,
            77,
            &mut events,
        );
        let record = record.unwrap();
        assert_eq!(result, 77);
        assert_eq!(record.kind, 5);
        assert_eq!(record.slot, 3);
        assert_eq!(record.byte_784, 0x12);
        assert_eq!(record.word_786, 0x3456);
        assert_eq!(record.name, "NFS");
        assert_eq!(record.byte_793, 0x77);
        assert_eq!(&record.text_794[..30], b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123");
        assert_eq!(record.byte_7b2, 0);
        assert_eq!(record.bytes_7b3, [1, 2, 3, 4]);
        assert_eq!(record.byte_7b7, 0xFE);
        assert_eq!(
            events.iter().map(|e| e.target).collect::<Vec<_>>(),
            [0x4FBBA0, 0x472920, 0x473580, 0x54D020, 0x4C1A50, 0x4734F0, 0x548660, 0x4FB400]
        );
        assert_eq!(events[3].args, [0x1E]);
        assert_eq!(events[6].args, [3, 60]);
        assert_eq!(events[7].args, [0, 60]);
        events.clear();
        let (record, _) = sub_4ea5e0_upgrade(
            0,
            0,
            0,
            0,
            "",
            0,
            b"",
            [0; 4],
            0xFF,
            false,
            1,
            0,
            &mut events,
        );
        assert_eq!(record.unwrap().byte_7b7, 0xFD);
        events.clear();
        let (record, _) = sub_4ea5e0_upgrade(
            0,
            0,
            0,
            0,
            "",
            0,
            b"",
            [0; 4],
            0x00,
            false,
            0,
            0,
            &mut events,
        );
        assert_eq!(record.unwrap().byte_7b7, 0x00);
    }

    #[test]
    fn retail_align_upgrade40_sub_505a60_result_panel() {
        let mut events = Vec::new();
        let out = sub_505a60_upgrade(
            5,
            false,
            100,
            2,
            [0, 11, 22, 33],
            3.5,
            |_| "Row".to_string(),
            9,
            &mut events,
        );
        assert_eq!(out.result, 0);
        assert_eq!(events.len(), 2);
        events.clear();
        let out = sub_505a60_upgrade(
            5,
            true,
            100,
            2,
            [0, 11, 22, 33],
            3.5,
            |key| {
                assert_eq!(key, 0x1BE);
                "Row".to_string()
            },
            9,
            &mut events,
        );
        assert_eq!(out.result, 9);
        assert_eq!(out.header_value, 100);
        assert_eq!(out.footer, 3.5);
        assert_eq!(
            out.rows,
            [
                (1, 11, "Row 1".to_string()),
                (2, 22, "Row 2".to_string()),
                (3, 0, "Row 3".to_string())
            ]
        );
        assert_eq!(events.iter().filter(|e| e.target == 0x4892C0).count(), 4);
        assert_eq!(events.iter().filter(|e| e.target == 0x489200).count(), 4);
        assert_eq!(events.iter().filter(|e| e.target == 0x489410).count(), 6);
        assert_eq!(events.iter().filter(|e| e.target == 0x530080).count(), 3);
        assert_eq!(events.iter().filter(|e| e.target == 0x475E20).count(), 2);
        let widths: Vec<i32> = events
            .iter()
            .filter(|e| e.target == 0x4891C0)
            .map(|e| e.args[1])
            .collect();
        assert_eq!(widths, [0x16E, 0x16C]);
        assert_eq!(events.last().unwrap().args, [5, 1, fb(3.5)]);
    }
}
