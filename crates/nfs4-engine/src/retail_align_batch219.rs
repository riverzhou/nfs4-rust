//! Retail 4.50 alignment batch 219 (`0x00480000..0x00500000`).
//!
//! Entries were selected from `docs/data/function_inventory.json` with
//! `status == "untouched"`, `decompiled_ok`, and neither library nor thunk.
//! Each helper follows the Hex-Rays body in `re/decompiled/all/`. Floating
//! constants were read from `build/rdc/pairfinal.full.bin` and are encoded by
//! bits where rounding matters. External drawers, file loaders, registry and
//! object callbacks remain outside the pure kernels; such rows are `partial`.

#![allow(dead_code)]

fn clamp_alpha(value: f32) -> u32 {
    let truncated = value as i32;
    if truncated >= 0 {
        if truncated <= 255 {
            truncated as u32
        } else {
            255
        }
    } else {
        0
    }
}

/// `sub_4B3D20` / `sub_4B4210`: each channel is scaled independently by `a6`.
fn scale_argb_channels(argb: u32, scale: u8) -> u32 {
    let mut out = 0u32;
    for shift in [0u32, 8, 16, 24] {
        let channel = (argb >> shift) & 0xFF;
        out |= (((channel * u32::from(scale)) >> 8) & 0xFF) << shift;
    }
    out
}

/// Shared by `sub_4B3D20` and `sub_4B4210`; both load ten identical constants
/// from `0x5987AA..` and `0x59881A..`.
fn radial_glow(v15: f32, a8: f32, a6: u8, a7: u32) -> Option<(f32, u32)> {
    let mut v32 = -v15;
    if v32 > f32::from_bits(0x3ecccccd) {
        v32 += f32::from_bits(0xbecccccd);
        v32 = ((v32 as f64) * f64::from_bits(0x3ffaaaaaaa7cda8b)) as f32;
        let v24 = if (v32 as f64) > f64::from_bits(0x3fd0000000000000) {
            1.0
        } else {
            (v32 as f64) * f64::from_bits(0x4010000000000000)
        };
        let v34 = v24 as f32;
        let v33 = if f64::from(f32::from_bits(0x3e800000)) <= (v32 as f64) {
            v32
        } else {
            0.25
        };
        let v27 = ((v33 as f64)
            * f64::from_bits(0x3fe999999999999a)
            * f64::from_bits(0x3fe6666666666666)
            * (a8 as f64)) as f32;
        let v29 =
            ((v34 as f64) * f64::from(128.0f32) * f64::from(f32::from_bits(0x3f4ccccd))) as f32;
        let alpha = clamp_alpha(v29);
        let word = (alpha << 24) | a7;
        return Some((v27, scale_argb_channels(word, a6)));
    }
    None
}

/// `sub_4B3D20`: softened glow. Returns `(half_width, argb)`; triangle
/// submission and the two output slots are outside this kernel.
pub fn sub_4b3d20_glow(v15: f32, a8: f32, a6: u8, a7: u32) -> Option<(f32, u32)> {
    radial_glow(v15, a8, a6, a7)
}

/// `sub_4B4210`: radial-glow clone whose constants at `0x59881A..0x598856`
/// match those at `0x5987AA..0x5987E6` bit for bit.
pub fn sub_4b4210_glow(v15: f32, a8: f32, a6: u8, a7: u32) -> Option<(f32, u32)> {
    radial_glow(v15, a8, a6, a7)
}

/// `sub_4B3AF0`: directional glow with signed bias and scale selected by the
/// sign from `sub_4EDAE0`; the rest is the saturated ramp.
pub fn sub_4b3af0_glow(
    v15: f32,
    positive_side: bool,
    a8: f32,
    a6: u8,
    a7: u32,
) -> Option<(u32, f32)> {
    let (bias, scale) = if positive_side {
        (0.2f32, 1.25f32)
    } else {
        (-0.2f32, 0.83333331f32)
    };
    let mut v33 = -v15;
    if (v33 as f64) > (bias as f64) {
        v33 -= bias;
        v33 = ((v33 as f64) * (scale as f64)) as f32;
        let v36 = if f64::from(f32::from_bits(0x3e800000)) <= (v33 as f64) {
            v33
        } else {
            0.25
        };
        let v35 = ((v36 as f64)
            * f64::from_bits(0x3fe999999999999a)
            * f64::from_bits(0x3fe6666666666666)
            * (a8 as f64)) as f32;
        let v24 = if (v33 as f64) > 0.25 {
            1.0
        } else {
            (v33 as f64) * 4.0
        };
        let v28 = v24 as f32;
        let v29 = ((v28 as f64) * 255.0 * f64::from(f32::from_bits(0x3f4ccccd))) as f32;
        let alpha = clamp_alpha(v29);
        let word = scale_argb_channels((alpha << 24) | a7, a6);
        return Some((word, v35));
    }
    None
}

/// `sub_4B3F30`: computes the travelling highlight band for the gauge or its
/// speed stripe. Returns `(alpha, width)` before channel scaling.
pub fn sub_4b3f30_band(
    phase_digit: u8,
    period_digit: u8,
    tick_ms: i32,
    oval_branch: bool,
    a8: f32,
) -> (u32, f32) {
    let phase = if phase_digit.is_ascii_digit() {
        i32::from(phase_digit - b'0')
    } else {
        0
    };
    let shift = if period_digit.is_ascii_digit() {
        i32::from(period_digit - b'0')
    } else {
        5
    };
    let period = 1 << shift;
    let residue = (3 * phase + (tick_ms >> 1)) % period;
    let mut v21 = ((residue as f64) / (period as f64)) as f32;
    v21 *= f32::from_bits(0x40000000);
    if v21 > 1.0 {
        v21 = f32::from_bits(0x40000000) - v21;
    }
    if oval_branch {
        let v12 = if f64::from(f32::from_bits(0x3e800000)) < (v21 as f64) {
            v21
        } else {
            0.25
        };
        let width = ((v12 as f64) * f64::from_bits(0x3ff8000000000000) * (a8 as f64)) as f32;
        let v26 = ((v21 as f64) * f64::from_bits(0x406fe00000000000)) as f32;
        (clamp_alpha(v26), width)
    } else {
        let v15 = 1.0f32 - v21;
        let v16 = if f64::from(f32::from_bits(0x3e800000)) < (v15 as f64) {
            v15
        } else {
            0.25
        };
        let width = ((v16 as f64) * f64::from_bits(0x3ff8000000000000) * (a8 as f64)) as f32;
        let v26 = ((v15 as f64) * f64::from_bits(0x406fe00000000000)) as f32;
        (clamp_alpha(v26), width)
    }
}

/// `sub_487180`: time-based progress of the startup fade, clamped to 800.
pub fn sub_487180_advance_progress(progress: &mut i32, last_tick: &mut i32, tick: i32) -> i32 {
    if *progress < 800 {
        let mut step = 6i32.wrapping_mul(tick - *last_tick);
        if step < 2 {
            step = 2;
        }
        if step > 15 {
            step = 15;
        }
        *last_tick = tick;
        *progress += step;
        if *progress > 800 {
            *progress = 800;
        }
    }
    *progress
}

/// `sub_487180`: rows populated during the first half (`glbN`).
pub fn sub_487180_row_indices(progress: i32) -> Vec<i32> {
    let rows = if progress >= 400 {
        14
    } else {
        15 * progress / 400
    };
    (0..rows)
        .map(|i| if i >= 7 { i + 1 } else { 7 - i })
        .collect()
}

/// `sub_487180`: second-half arrow index (`glNN`), if the interval is active.
pub fn sub_487180_selector(progress: i32) -> Option<i32> {
    if progress > 400 && progress < 800 {
        let value = 14 * (progress - 400) / 400;
        Some(if value >= 7 { value + 1 } else { 7 - value })
    } else {
        None
    }
}

/// `sub_4887E0`: two lazy-init gates. The callback stands for `sub_488760`;
/// on success the outer record gets +4 = 15 and the inner record +16 = 15.
pub fn sub_4887e0_ensure(
    outer_ready: bool,
    inner_ready: bool,
    init: &mut impl FnMut() -> bool,
) -> (bool, u8, u8) {
    let mut outer_mark = 0u8;
    let mut inner_mark = 0u8;
    if !outer_ready {
        if !init() {
            return (false, 0, 0);
        }
        outer_mark = 15;
    }
    if !inner_ready {
        if !init() {
            return (false, outer_mark, 0);
        }
        inner_mark = 15;
    }
    (true, outer_mark, inner_mark)
}

/// `sub_4893D0`: rejects `a2 > count - 1` before the lookup/apply pair.
pub fn sub_4893d0_index_allowed(count: i32, index: i32) -> bool {
    !(count - 1 < index)
}

/// `sub_491CB0`: `(GetTickCount() << 6) / 1000` with 32-bit shift wrap.
pub fn sub_491cb0_timestamp(tick_ms: u32) -> i32 {
    (tick_ms.wrapping_shl(6) / 1000) as i32
}

/// `sub_491CB0`: entering the next menu block clears bit 0 of the flags byte.
pub fn sub_491cb0_clear_flag(flags: u8) -> u8 {
    flags & !1
}

/// `sub_491CB0`: flag changes after the per-entry callback.
pub fn sub_491cb0_finish_flags(
    flags: u8,
    word16: u16,
    word17: u16,
    focus_mode: i32,
    host_match: bool,
) -> u8 {
    let mut out = flags;
    if word16 != 0 && focus_mode == 0 {
        out |= 0x81;
    }
    if word17 != 0 && focus_mode != 0 {
        out |= 0x81;
    }
    if host_match {
        out |= 1;
    }
    out
}

/// `sub_4972A0`: decompiled `__usercall` returns `a1` unchanged after the
/// side-effect call into `sub_4964F0` (that call is outside this kernel).
pub fn sub_4972a0_return_arg(a1: i32) -> i32 {
    a1
}

/// `sub_497AC0`: literal descriptor passed to the `sub_481A00` registrar.
pub fn sub_497ac0_registration_literals() -> (i32, i32, i32, i32, i32) {
    (1, 2, 0, 1, 0)
}

/// `sub_497E40`: selecting a forced slot (`1`) ignores `dword_7C4D24`.
pub fn sub_497e40_slot(a1: i32, dword_7c4d24: i32) -> i32 {
    if a1 == 1 {
        1
    } else {
        dword_7c4d24
    }
}

/// `sub_497E40`: mode-3 result when the CD gate is clear.
pub fn sub_497e40_mode3_result(cd_gate: i32, dword_74140c: i32) -> Option<i32> {
    if cd_gate != 0 {
        return None;
    }
    match dword_74140c {
        3 | 5 => Some(11),
        7 | 9 => Some(12),
        _ => None,
    }
}

/// `sub_49AB30`: the three-pass outer walk touches 19 rows per pass.
pub fn sub_49ab30_outer_order() -> Vec<(i32, i32)> {
    let mut out = Vec::with_capacity(57);
    for pass in 0..3 {
        for row in 0..19 {
            out.push((row, pass));
        }
    }
    out
}

/// `sub_4A40D0`: an unmatched racer state (not 2,3,4,5) raises `v13`.
pub fn sub_4a40d0_has_unpaced_state(states: &[i32]) -> bool {
    states.iter().any(|state| !(2..=5).contains(state))
}

/// `sub_4A40D0`: when `v13` is set the special racer's target becomes
/// `now - start + 2` ticks.
pub fn sub_4a40d0_special_goal(v13: bool, now_tick: i32, start_tick: i32, old_goal: i32) -> i32 {
    if v13 {
        now_tick - start_tick + 2
    } else {
        old_goal
    }
}

/// `sub_4A40D0`: mode-1 state pair `(special_state, opponent_state)` after the
/// limit-minus-start comparison against the special racer goal.
pub fn sub_4a40d0_mode1_states(limit_tick: i32, start_tick: i32, goal: i32) -> (i32, i32) {
    if limit_tick - start_tick >= goal {
        (4, 6)
    } else {
        (6, 7)
    }
}

/// `sub_4A4540`: marks a newly observed error bit and advances the rolling
/// return code from 240 to 241.
pub fn sub_4a4540_note_error(flags: &mut u32, bit: u32, error: &mut i32) -> bool {
    if (*flags & (1 << bit)) != 0 {
        return false;
    }
    *flags |= 1 << bit;
    *error = if *error != 0 { 241 } else { 240 };
    true
}

/// `sub_4AB490`: prefix decision on the first byte of the path block.
pub fn sub_4ab490_name(flag: u8, name: &str) -> String {
    if flag == 1 {
        format!(".\\fedata\\{name}")
    } else {
        name.to_string()
    }
}

/// `sub_4B64F0`: elapsed tick delta and lazy initialisation of the clock.
pub fn sub_4b64f0_tick_delta(prev_tick: &mut i32, tick: i32) -> f32 {
    if *prev_tick == 0 {
        *prev_tick = tick;
    }
    let delta = (tick - *prev_tick) as f32;
    *prev_tick = tick;
    delta
}

/// `sub_4B64F0`: angular velocity decays once per elapsed millisecond while
/// above `abs(rate * 0.00277777785)`.
pub fn sub_4b64f0_decay(value: &mut f32, rate: f32, dt_ms: i32) {
    let threshold = (rate * f32::from_bits(0x3b360b61)).abs();
    if threshold < value.abs() {
        for _ in 0..dt_ms.max(0) {
            *value *= f32::from_bits(0x3f7ae148);
        }
    }
}

/// `sub_4B64F0`: free-motion integration `position += dt * velocity / 128`.
pub fn sub_4b64f0_integrate(position: &mut [f32; 3], velocity: &[f32; 3], dt: f32) {
    for i in 0..3 {
        position[i] = ((dt as f64) * (velocity[i] as f64) * f64::from_bits(0x3f80000000000000)
            + f64::from(position[i])) as f32;
    }
}

/// `sub_4C1AE0`: fixed scalar block written by the race-HUD reset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub4c1ae0Defaults {
    pub dword_7c3ca0: i32,
    pub dword_7c3ca4: i32,
    pub dword_7c3c9c: i32,
    pub dword_7c4cf0: i32,
    pub dword_7c4d10: i32,
    pub dword_7c4cf8: i32,
    pub dword_7c4ce4: i32,
    pub dword_7c4c9c: i32,
    pub dword_7c4cec: i32,
    pub dword_7c4d04: i32,
    pub dword_7c4d00: i32,
    pub dword_7c4d0c: i32,
    pub dword_7c3cf0: i32,
    pub dword_7c3cfc: i32,
    pub dword_7c3d00: i32,
    pub dword_7c3d08: i32,
    pub dword_7c3d04: i32,
    pub dword_7c3ce0: i32,
    pub dword_7c3cd8: i32,
    pub dword_7c3d10: i32,
    pub dword_7c3d14: i32,
    pub dword_7c3d18: i32,
    pub dword_7c4d38: i32,
    pub dword_7c3d60: u32,
    pub dword_7274f4: u32,
    pub dword_7c3d24: i32,
    pub dword_7c3d28: i32,
    pub dword_7c4708: i32,
    pub dword_7c470c: i32,
    pub dword_7c4710: i32,
    pub dword_7c4714: i32,
    pub dword_7c4718: i32,
}

/// `sub_4C1AE0`: deterministic constants only; IAT-backed setters and
/// allocators stay outside the port.
pub fn sub_4c1ae0_reset_defaults() -> Sub4c1ae0Defaults {
    Sub4c1ae0Defaults {
        dword_7c3ca0: 5,
        dword_7c3ca4: 1,
        dword_7c3c9c: 3,
        dword_7c4cf0: 0,
        dword_7c4d10: 1,
        dword_7c4cf8: 0,
        dword_7c4ce4: 0,
        dword_7c4c9c: 0,
        dword_7c4cec: 2,
        dword_7c4d04: 2,
        dword_7c4d00: 7,
        dword_7c4d0c: 0,
        dword_7c3cf0: 100,
        dword_7c3cfc: 100,
        dword_7c3d00: 100,
        dword_7c3d08: 100,
        dword_7c3d04: 100,
        dword_7c3ce0: 1,
        dword_7c3cd8: 1,
        dword_7c3d10: 1,
        dword_7c3d14: 2,
        dword_7c3d18: 3,
        dword_7c4d38: 4,
        dword_7c3d60: 0x3f80_0000,
        dword_7274f4: 0x3f80_0000,
        dword_7c3d24: 640,
        dword_7c3d28: 16,
        dword_7c4708: 100,
        dword_7c470c: 100,
        dword_7c4710: 50,
        dword_7c4714: 0,
        dword_7c4718: 100,
    }
}

/// `sub_4CB610`: `v22 * 16.0` turned into the integer phase `v25`.
pub fn sub_4cb610_phase(field_float: f32) -> i32 {
    ((field_float as f64) * f64::from(f32::from_bits(0x41800000))) as i32
}

/// `sub_4CB610`: wraps once, as the decompiled `if (v24 >= 16) v24 -= 16`.
pub fn sub_4cb610_wrapped_index(index: i32, phase: i32) -> i32 {
    let mut result = index + phase;
    if result >= 16 {
        result -= 16;
    }
    result
}

/// `sub_4CB610`: swaps adjacent UV slots for the upper half when enabled.
pub fn sub_4cb610_swaps_tail(index: i32, phase: i32, upper_enabled: bool) -> bool {
    upper_enabled && sub_4cb610_wrapped_index(index, phase) > 7
}

/// `sub_4CD4A0`: distance factor `(1 - density) * distance * 0.01`.
pub fn sub_4cd4a0_far_distance(density: f32, distance: f32) -> i32 {
    (((1.0f64 - density as f64) * distance as f64) * f64::from_bits(0x3f847ae147ae147b)) as i32
}

/// `sub_4CEB30`: tick-derived speed display value `5 * v / 6`.
pub fn sub_4ceb30_scaled_speed(value: i32) -> i32 {
    value.wrapping_mul(5) / 6
}

/// `sub_4CEB30`: speed tiers 400..900 in steps of 50.
pub fn sub_4ceb30_label(scaled_speed: i32) -> u16 {
    if scaled_speed > 8750 {
        900
    } else if scaled_speed > 8250 {
        850
    } else if scaled_speed > 7750 {
        800
    } else if scaled_speed > 7250 {
        750
    } else if scaled_speed > 6750 {
        700
    } else if scaled_speed > 6250 {
        650
    } else if scaled_speed > 5750 {
        600
    } else if scaled_speed > 5250 {
        550
    } else if scaled_speed > 4750 {
        500
    } else if scaled_speed > 4250 {
        450
    } else {
        400
    }
}

/// `sub_4CF560`: the clock-ahead gate used before the lap-time warning.
pub fn sub_4cf560_race_clock_ahead(lap_tick: i32, start_tick: i32) -> bool {
    lap_tick > start_tick
}

/// `sub_4CF560`: both special-state exclusions for the clock action.
pub fn sub_4cf560_allows_clock_action(flags: u8, state: i32) -> bool {
    ((flags & 1) == 0 || state != 3) && ((flags & 1) == 0 || state != 4)
}

/// `sub_4CF750`: displayed elapsed race time, clamped to zero in the running
/// branch.
pub fn sub_4cf750_elapsed(lap_tick: i32, start_tick: i32, limit_tick: i32) -> i32 {
    if lap_tick >= start_tick {
        let value = limit_tick - lap_tick;
        if value < 0 {
            0
        } else {
            value
        }
    } else {
        limit_tick - start_tick
    }
}

/// `sub_4CF750`: blink in the first 640 ticks on three remainders out of 64.
pub fn sub_4cf750_should_blink(mode: i32, elapsed: i32) -> bool {
    mode != 0 && elapsed > 0 && elapsed < 640 && elapsed % 64 < 3
}

/// `sub_4CF750`: contender's `lap_start_tick + 1`, excluding state 4.
pub fn sub_4cf750_min_lap(current: i32, lap_start_tick: i32, state: i32) -> i32 {
    if state != 4 {
        let candidate = lap_start_tick + 1;
        if candidate < current {
            return candidate;
        }
    }
    current
}

/// `sub_4D0310`: layout index `40 * j + 8 * i` for five HUD groups and sixteen
/// rows each. The two offset arrays share the same first index.
pub fn sub_4d0310_slot_index(i: i32, j: i32) -> Option<usize> {
    if (0..5).contains(&i) && (0..16).contains(&j) {
        Some((40 * j + 8 * i) as usize)
    } else {
        None
    }
}

/// `sub_4D0310`: the two parsed offsets are added to the base arrays.
pub fn sub_4d0310_apply_offsets(
    base_c0: f32,
    base_bc: f32,
    offset_x: f32,
    offset_y: f32,
) -> (f32, f32) {
    (base_c0 + offset_x, base_bc + offset_y)
}

/// `sub_4D12C0`: clipped textured quad corners.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub4d12c0Quad {
    pub x_min: f32,
    pub y_min: f32,
    pub x_max: f32,
    pub y_max: f32,
    pub u_min: f32,
    pub u_max: f32,
    pub v_min: f32,
    pub v_max: f32,
}

/// `sub_4D12C0`: clamps `(x0,y0,x1,y1)` to `bounds` after subtracting one from
/// the right and bottom bounds, then maps corners into the UV rectangle.
/// `None` is the decompiler's `v16 == 1` early return.
pub fn sub_4d12c0_clip_quad(
    bounds: [f32; 4],
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    u0: f32,
    v0: f32,
    u1: f32,
    v1: f32,
) -> Option<Sub4d12c0Quad> {
    let x_min = if x0 <= bounds[0] { bounds[0] } else { x0 };
    let right_limit = bounds[2] + f32::from_bits(0xbf800000);
    let x_max = if right_limit <= x1 { right_limit } else { x1 };
    let y_min = if y0 <= bounds[1] { bounds[1] } else { y0 };
    let bottom_limit = bounds[3] + f32::from_bits(0xbf800000);
    let y_max = if bottom_limit <= y1 { bottom_limit } else { y1 };
    if x_min < x_max && y_min < y_max {
        let width = x1 - x0;
        let height = y1 - y0;
        let du = u1 - u0;
        let dv = v1 - v0;
        let u_min = (x_min - x0) * du / width + u0;
        let u_max = (x_max - x1) * du / width + u1;
        let v_min = (y_min - y0) * dv / height + v0;
        let v_max = (y_max - y1) * dv / height + v1;
        Some(Sub4d12c0Quad {
            x_min,
            y_min,
            x_max,
            y_max,
            u_min,
            u_max,
            v_min,
            v_max,
        })
    } else {
        None
    }
}

/// `sub_4D2960`: top and bottom insets; only the top uses 72 for `a6 != 0`.
pub fn sub_4d2960_vertical_insets(a6: i32) -> (f32, f32) {
    (if a6 != 0 { 72.0 } else { 27.0 }, 27.0)
}

/// `sub_4D2960`: primary rounded-edge coordinates from the first block.
pub fn sub_4d2960_edges(x: f32, y: f32, width: f32, height: f32, a6: i32) -> [f32; 4] {
    let (top, bottom) = sub_4d2960_vertical_insets(a6);
    [x, x + width, y + top, y - bottom + height]
}

/// `sub_4D3110`: final text origin `(x, y)` after subtracting the two measured
/// widths and the constants 18 and 13.5.
pub fn sub_4d3110_origin(rect: [f32; 4], width_first: f32, width_second: f32) -> (i32, i32) {
    let x = ((rect[0] as i32) as f64 - 4.5 * 3.0) as i32;
    let first_y = (rect[3] as f64 - width_first as f64 - 4.5 * 4.0) as i32;
    let y = (first_y as f64 - width_second as f64) as i32;
    (x, y)
}

/// `sub_4D7D40`: inclusive membership in the hit-test rectangles.
pub fn sub_4d7d40_hit_index(bounds: &[[f32; 4]], px: i32, py: i32) -> Option<usize> {
    bounds.iter().position(|b| {
        (px as f64) >= f64::from(b[0])
            && (py as f64) >= f64::from(b[1])
            && (px as f64) <= f64::from(b[2])
            && (py as f64) <= f64::from(b[3])
    })
}

/// `sub_4D7D40`: inner exclusion rectangle for the zoomed views.
pub fn sub_4d7d40_inner_bounds(center_x: i32, center_y: i32) -> [f64; 4] {
    [
        center_x as f64 * f64::from_bits(0x3fd4000000000000),
        center_x as f64 * f64::from_bits(0x3fe6000000000000),
        center_y as f64 * f64::from_bits(0x3fed1eb851eb851f),
        center_y as f64 * f64::from_bits(0x3fefeb851eb851ec),
    ]
}

/// `sub_4D7D40`: true if the view is wide or the point lies outside the zoom box.
pub fn sub_4d7d40_zoom_allows(mode: i32, center_x: i32, center_y: i32, px: i32, py: i32) -> bool {
    if mode < 2 {
        return true;
    }
    let b = sub_4d7d40_inner_bounds(center_x, center_y);
    (px as f64) < b[0] || (px as f64) > b[1] || (py as f64) < b[2] || (py as f64) > b[3]
}

/// `sub_4DEF50`: fallback acceleration lookup is the identity permutation.
pub fn sub_4def50_identity_lookup() -> [u8; 256] {
    let mut table = [0u8; 256];
    for (i, slot) in table.iter_mut().enumerate() {
        *slot = i as u8;
    }
    table
}

/// `sub_4E74B0`: HUD scale factors derived from the original screen size.
pub fn sub_4e74b0_scaled(width_px: i32, height_px: i32) -> (i32, i32) {
    let v9 = ((height_px as f64) * f64::from(f32::from_bits(0x3acccccd))) as f32;
    let v10 = ((width_px as f64) * f64::from(f32::from_bits(0x3b088889))) as f32;
    let v2 = (v10 as f64) * f64::from(430.0f32) + (v10 as f64) * f64::from(15.0f32);
    let v3 = (v9 as f64) * f64::from(8.0f32);
    (v2 as i32, v3 as i32)
}

/// `sub_4E7B80`: progress input; values at or above 93 use the 101 sentinel.
pub fn sub_4e7b80_progress(value: f32) -> f32 {
    let mut a = value;
    if a >= 93.0 {
        a = 101.0;
    }
    ((a as f64) * f64::from_bits(0x3f847ae147ae147b)) as f32
}

/// `sub_4E7B80`: second horizontal edge interpolated from `flt_81DD18` to
/// `flt_59A0E2` with the progress above.
pub fn sub_4e7b80_second_edge(value: f32) -> f32 {
    let progress = sub_4e7b80_progress(value);
    let start = f32::from_bits(0x438ae66f);
    let end = f32::from_bits(0x4419c000);
    (end - start) * progress + start
}

/// `sub_4E7FA0`: the two copies append `suffix` to `base`.
pub fn sub_4e7fa0_join_prefix(base: &str, suffix: &str) -> String {
    let mut out = String::with_capacity(base.len() + suffix.len());
    out.push_str(base);
    out.push_str(suffix);
    out
}

/// `sub_4ED0E0`: bit 0 of any of the three neighbour bytes selects the row.
pub fn sub_4ed0e0_neighbours_visible(neighbours: [u8; 3]) -> bool {
    ((neighbours[2] | (neighbours[1] | neighbours[0])) & 1) != 0
}

/// `sub_4ED0E0`: first-pass selected mask.
pub fn sub_4ed0e0_selected_mask(flag_word: u32, neighbours: [u8; 3]) -> u32 {
    if (flag_word & 0x3E0) != 0 && sub_4ed0e0_neighbours_visible(neighbours) {
        flag_word & 0x3C0
    } else {
        0
    }
}

/// `sub_4ED0E0`: second-pass distance contribution with `dbl_59A26C == 0.5`.
pub fn sub_4ed0e0_distance_mask(flag_word: u32, distance: f32) -> u32 {
    if (distance as f64) > f64::from_bits(0x3fe0000000000000) {
        flag_word & 0x3C0
    } else {
        0
    }
}

/// `sub_4ED0E0`: marks a visible vertex and initialises its six words.
pub fn sub_4ed0e0_mark_vertex(
    flags: &mut u8,
    words: &mut [u32; 6],
    selected: bool,
    hot: bool,
) -> u8 {
    let mut result = 0u8;
    if selected && (*flags & 0x10) == 0 {
        *flags |= 0x10;
        result |= 1;
        words[0] = 0;
        words[1] = 0;
        words[2] = 0;
        words[3] = 0x3f80_0000;
        words[4] = 0x3f80_0000;
        words[5] = 0x3f80_0000;
    }
    if hot && (*flags & 0x20) == 0 {
        *flags |= 0x20;
        result |= 4;
    }
    result
}

/// `sub_4EDD70`: loop bound `min(a4, 16)` for the per-channel copy.
pub fn sub_4edd70_copy_count(a4: i32) -> usize {
    if a4 <= 0 {
        0
    } else {
        a4.min(16) as usize
    }
}

/// `sub_4EDD70`: the archive path is the input stem plus `.viv`.
pub fn sub_4edd70_viv_name(stem: &str) -> String {
    format!("{stem}.viv")
}

/// `sub_4EF920`: allocation size `2 * a4 * a4 + 8`, checked.
pub fn sub_4ef920_allocation_bytes(a4: i32) -> Option<usize> {
    let n = 2i64
        .checked_mul(i64::from(a4))?
        .checked_mul(i64::from(a4))?
        .checked_add(8)?;
    if n < 0 || n > i64::from(i32::MAX) {
        None
    } else {
        usize::try_from(n).ok()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub4ef920Header {
    pub width: u16,
    pub height: u16,
    pub flag_10_set: bool,
    pub flag_20_clear: bool,
}

/// `sub_4EF920`: header values at offsets +12..+15 and the bit pair at +17.
pub fn sub_4ef920_parse_header(bytes: &[u8; 18]) -> Option<Sub4ef920Header> {
    let width = u16::from_le_bytes([bytes[12], bytes[13]]);
    let height = u16::from_le_bytes([bytes[14], bytes[15]]);
    if width == 0 || height == 0 {
        return None;
    }
    Some(Sub4ef920Header {
        width,
        height,
        flag_10_set: (bytes[17] & 0x10) != 0,
        flag_20_clear: (bytes[17] & 0x20) == 0,
    })
}

/// `sub_4F39C0`: nine dwords at +20 and +88 rotated by the view cache and the
/// orientation at +164 when the gate accepts.
#[derive(Clone, Debug, PartialEq)]
pub struct Sub4f39c0State {
    pub flag5: u8,
    pub vector_a: [f32; 3],
    pub angle: f32,
    pub vector_b: [f32; 3],
    pub basis: [f32; 9],
    pub gate_bits: i32,
    pub gate_word: u16,
}

fn transpose3(matrix: &[[f32; 3]; 3]) -> [[f32; 3]; 3] {
    let mut out = [[0.0f32; 3]; 3];
    for (r, row) in out.iter_mut().enumerate() {
        for (c, cell) in row.iter_mut().enumerate() {
            *cell = matrix[c][r];
        }
    }
    out
}

fn dot_column(v: [f32; 3], m: &[[f32; 3]; 3], column: usize) -> f32 {
    ((v[0] as f64) * (m[0][column] as f64)
        + (v[1] as f64) * (m[1][column] as f64)
        + (v[2] as f64) * (m[2][column] as f64)) as f32
}

fn mul_basis_columns(t: [f32; 3], basis: &[f32; 9]) -> [f32; 3] {
    [
        ((t[0] as f64) * (basis[0] as f64)
            + (t[1] as f64) * (basis[3] as f64)
            + (t[2] as f64) * (basis[6] as f64)) as f32,
        ((t[0] as f64) * (basis[1] as f64)
            + (t[1] as f64) * (basis[4] as f64)
            + (t[2] as f64) * (basis[7] as f64)) as f32,
        ((t[0] as f64) * (basis[2] as f64)
            + (t[1] as f64) * (basis[5] as f64)
            + (t[2] as f64) * (basis[8] as f64)) as f32,
    ]
}

/// `sub_4F39C0`: complete numeric body. Returns `false` when the integer gate
/// is above `0x3e4ccccd`, the +180 float is below 0.5, or +420 is non-zero.
pub fn sub_4f39c0_apply(state: &mut Sub4f39c0State, view: &[[f32; 3]; 3]) -> bool {
    if state.gate_bits > 1_045_220_557
        || (state.basis[4] as f64) < f64::from_bits(0x3fe0000000000000)
        || state.gate_word != 0
    {
        return false;
    }
    let m = transpose3(view);
    let mut v19 = ((state.angle as f64) * f64::from_bits(0x3fee666666666666)) as f32;
    let mut v16 = state.angle;
    if state.flag5 != 0 {
        v19 *= 0.5;
        v16 *= 0.5;
    }
    let a = state.vector_a;
    let mut t0 = dot_column(a, &m, 0);
    let t1 = dot_column(a, &m, 1);
    let mut t2 = dot_column(a, &m, 2);
    t0 = ((t0 as f64) * (v19 as f64)) as f32;
    t2 = ((t2 as f64) * (v19 as f64)) as f32;
    state.vector_a = mul_basis_columns([t0, t1, t2], &state.basis);

    let b = state.vector_b;
    let t0b = dot_column(b, &m, 0);
    let mut t1b = dot_column(b, &m, 1);
    let t2b = dot_column(b, &m, 2);
    t1b = ((t1b as f64) * (v16 as f64)) as f32;
    state.vector_b = mul_basis_columns([t0b, t1b, t2b], &state.basis);
    true
}

/// `sub_4F73B0`: the 13 fade-in cumulative inputs from `flt_5BCEFC`..`2C`.
pub fn sub_4f73b0_prefixes() -> [f32; 13] {
    let terms = [
        0.25f32, 0.25, 0.5, 1.0, 20.0, 1.0, 35.0, 1.0, 1.0, 2.0, 19.0, 10.0, 9.0,
    ];
    let mut out = [0.0f32; 13];
    let mut acc = terms[0];
    out[0] = acc;
    for i in 1..13 {
        acc += terms[i];
        out[i] = acc;
    }
    out
}

/// `sub_4F8040`: initial `(v5, v6, v7) = (11, 0, 0)` before the message loop.
pub fn sub_4f8040_initial_registers() -> (i32, i32, i32) {
    (11, 0, 0)
}

/// `sub_4F8040`: the default arm resets an unrecognised state to 11.
pub fn sub_4f8040_dispatch_or_retry(state: i32) -> i32 {
    match state {
        6 | 7 | 10 | 11 | 12 => state,
        _ => 11,
    }
}

/// `sub_4F8318`: `stricmp(a3, table_name) == 0`.
pub fn sub_4f8318_ci_equal(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

/// `sub_4F8318`: `sscanf("%d", &v15) == 1` accepts a signed decimal prefix.
pub fn sub_4f8318_parse_integer(text: &str) -> Option<i32> {
    let bytes = text.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() && bytes[i].is_ascii_whitespace() {
        i += 1;
    }
    let mut negative = false;
    if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
        negative = bytes[i] == b'-';
        i += 1;
    }
    let start = i;
    let mut value = 0i64;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        value = value
            .checked_mul(10)?
            .checked_add(i64::from(bytes[i] - b'0'))?;
        i += 1;
    }
    if i == start {
        return None;
    }
    let signed = if negative { -value } else { value };
    i32::try_from(signed).ok()
}

/// `sub_4FAF20`: the product override is only appended for a non-empty name.
pub fn sub_4faf20_has_product_override(a1: Option<&str>) -> bool {
    matches!(a1, Some(name) if !name.is_empty())
}

/// `sub_4FAF20`: registry subkey for a product override.
pub fn sub_4faf20_subkey(product: &str) -> String {
    format!("SOFTWARE\\Electronic Arts\\Network Play System\\System\\{product}")
}

/// `sub_4FAF20`: integer port slot layout (dword offsets +768, +772, +776).
pub fn sub_4faf20_port_slot(index: usize) -> Option<usize> {
    if index < 3 {
        Some(192 + index)
    } else {
        None
    }
}

/// `sub_4FBAE0`: guards the four-byte packet send before the cleanup calls.
pub fn sub_4fbae0_should_send(word_82650c: u16, mode: i32, host_check_nonzero: bool) -> bool {
    word_82650c != 0 && (mode != 2 || host_check_nonzero)
}

/// `sub_4FBAE0`: cleanup runs outside mode 2; the function then clears D40.
pub fn sub_4fbae0_cleanup_runs(mode: i32) -> bool {
    mode != 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retail_align_batch219_glow_clones_share_numeric_ramp() {
        let (width, argb) = sub_4b3d20_glow(-0.9, 1.0, 255, 0x00ff_eedd).unwrap();
        assert_eq!(argb >> 24, 101);
        assert_eq!((argb & 0x00ff_ffff), 0x00fe_eddc);
        assert_eq!(scale_argb_channels(argb, 255), 0x64fd_ecdb);
        assert!((width - 0.466_666_7).abs() < 1e-6);
        let (second_width, second_argb) = sub_4b4210_glow(-0.9, 1.0, 255, 0x00ff_eedd).unwrap();
        assert_eq!(
            (width.to_bits(), argb),
            (second_width.to_bits(), second_argb)
        );
        let early = sub_4b3d20_glow(-0.5, 1.0, 128, 0).unwrap();
        assert_eq!(early.1 >> 24, 34);
        assert!((early.0 - 0.14).abs() < 1e-6);
        assert!(sub_4b3d20_glow(-0.4, 1.0, 255, 0).is_none());
        assert!(sub_4b4210_glow(-0.1, 1.0, 255, 0).is_none());
        assert_eq!(scale_argb_channels(0xff80_4020, 128), 0x7f40_2010);
        assert_eq!(scale_argb_channels(0xff80_4020, 255), 0xfe7f_3f1f);
    }

    #[test]
    fn retail_align_batch219_directional_glow_uses_signed_bias() {
        let neg = sub_4b3af0_glow(-0.3, false, 1.0, 255, 0x0011_2233).unwrap();
        let pos = sub_4b3af0_glow(-0.3, true, 1.0, 255, 0x0011_2233).unwrap();
        assert!(neg.0 >> 24 > 0);
        assert!(pos.0 >> 24 > 0);
        assert_ne!(neg.1.to_bits(), pos.1.to_bits());
        assert!(sub_4b3af0_glow(0.2, false, 1.0, 255, 0).is_none());
        let small = sub_4b3af0_glow(-0.3, false, 1.0, 255, 0).unwrap();
        assert_eq!(small.0 >> 24, 203);
        assert!((small.1 - 0.233_333_3).abs() < 1e-6);
        assert_eq!((neg.0 & 0x00ff_ffff), 0x0010_2132);
    }

    #[test]
    fn retail_align_batch219_band_wraps_and_flips() {
        let (alpha, width) = sub_4b3f30_band(b'3', b'2', 2000, false, 1.0);
        assert_eq!(alpha, 127);
        assert!((width - 0.75).abs() < 1e-6);
        let oval = sub_4b3f30_band(b'3', b'2', 2000, true, 1.0);
        assert_eq!(oval.0, 127);
        assert!((oval.1 - 0.75).abs() < 1e-6);
        let edge = sub_4b3f30_band(b'3', b'2', 2004, false, 1.0);
        assert_eq!(edge.0, 127);
        assert!((edge.1 - 0.75).abs() < 1e-6);
        let peak = sub_4b3f30_band(b'3', b'2', 2002, false, 1.0);
        assert_eq!(peak.0, 0);
        assert!((peak.1 - 0.375).abs() < 1e-6);
        let peak_oval = sub_4b3f30_band(b'3', b'2', 2002, true, 1.0);
        assert_eq!(peak_oval.0, 255);
        assert!((peak_oval.1 - 1.5).abs() < 1e-6);
        let default_shift = sub_4b3f30_band(b'A', b'A', 2000, false, 1.0);
        let explicit_shift = sub_4b3f30_band(b'0', b'5', 2000, false, 1.0);
        assert_eq!(default_shift, explicit_shift);
    }

    #[test]
    fn retail_align_batch219_progress_animation_thresholds() {
        let mut progress = 0;
        let mut last = 4060;
        assert_eq!(
            sub_487180_advance_progress(&mut progress, &mut last, 4066),
            15
        );
        assert_eq!(last, 4066);
        assert_eq!(
            sub_487180_advance_progress(&mut progress, &mut last, 4067),
            21
        );
        assert_eq!(sub_487180_row_indices(100), vec![7, 6, 5]);
        assert_eq!(sub_487180_row_indices(0), Vec::<i32>::new());
        let all = sub_487180_row_indices(400);
        assert_eq!(all.len(), 14);
        assert_eq!(all[7], 8);
        assert_eq!(all[13], 14);
        assert_eq!(sub_487180_selector(400), None);
        assert_eq!(sub_487180_selector(401), Some(7));
        assert_eq!(sub_487180_selector(600), Some(8));
        assert_eq!(sub_487180_selector(799), Some(14));
        assert_eq!(sub_487180_selector(800), None);
        let mut capped = 799;
        let mut tick = 0;
        assert_eq!(
            sub_487180_advance_progress(&mut capped, &mut tick, 100),
            800
        );
        assert_eq!(
            sub_487180_advance_progress(&mut capped, &mut tick, 200),
            800
        );
    }

    #[test]
    fn retail_align_batch219_lazy_init_and_index_guard() {
        let mut calls = 0;
        let mut init = || {
            calls += 1;
            true
        };
        assert_eq!(sub_4887e0_ensure(false, false, &mut init), (true, 15, 15));
        assert_eq!(calls, 2);
        let mut one = || {
            calls += 1;
            true
        };
        assert_eq!(sub_4887e0_ensure(true, false, &mut one), (true, 0, 15));
        let mut fail = || false;
        assert_eq!(sub_4887e0_ensure(false, false, &mut fail), (false, 0, 0));
        assert!(sub_4893d0_index_allowed(5, 4));
        assert!(!sub_4893d0_index_allowed(5, 5));
        assert!(sub_4893d0_index_allowed(5, 0));
        assert!(!sub_4893d0_index_allowed(0, 0));
    }

    #[test]
    fn retail_align_batch219_menu_timestamp_and_flags() {
        assert_eq!(sub_491cb0_timestamp(1000), 64);
        assert_eq!(sub_491cb0_timestamp(4066), 260);
        assert_eq!(sub_491cb0_timestamp(0x03ff_ffff), 4_294_967);
        assert_eq!(sub_491cb0_clear_flag(0xff), 0xfe);
        assert_eq!(sub_491cb0_clear_flag(0xfe), 0xfe);
        assert_eq!(sub_491cb0_finish_flags(0, 1, 0, 0, false), 0x81);
        assert_eq!(sub_491cb0_finish_flags(0, 0, 1, 1, false), 0x81);
        assert_eq!(sub_491cb0_finish_flags(0, 1, 1, 1, true), 0x81);
        assert_eq!(sub_4972a0_return_arg(-17), -17);
        assert_eq!(sub_497ac0_registration_literals(), (1, 2, 0, 1, 0));
        assert_eq!(sub_497e40_slot(1, 9), 1);
        assert_eq!(sub_497e40_slot(0, 9), 9);
        assert_eq!(sub_497e40_mode3_result(0, 3), Some(11));
        assert_eq!(sub_497e40_mode3_result(0, 9), Some(12));
        assert_eq!(sub_497e40_mode3_result(1, 3), None);
        assert_eq!(sub_497e40_mode3_result(0, 4), None);
    }

    #[test]
    fn retail_align_batch219_outer_walk_and_pace_states() {
        let order = sub_49ab30_outer_order();
        assert_eq!(order.len(), 57);
        assert_eq!(order[0], (0, 0));
        assert_eq!(order[18], (18, 0));
        assert_eq!(order[19], (0, 1));
        assert_eq!(order[56], (18, 2));
        assert!(!sub_4a40d0_has_unpaced_state(&[2, 3, 4, 5]));
        assert!(sub_4a40d0_has_unpaced_state(&[2, 3, 6]));
        assert!(!sub_4a40d0_has_unpaced_state(&[]));
        assert_eq!(sub_4a40d0_special_goal(true, 559, 512, 0), 49);
        assert_eq!(sub_4a40d0_special_goal(false, 559, 512, 7), 7);
        assert_eq!(sub_4a40d0_mode1_states(0, 512, 49), (6, 7));
        assert_eq!(sub_4a40d0_mode1_states(600, 512, 49), (4, 6));
        let mut flags = 0;
        let mut error = 0;
        assert!(sub_4a4540_note_error(&mut flags, 0, &mut error));
        assert_eq!((flags, error), (1, 240));
        assert!(sub_4a4540_note_error(&mut flags, 1, &mut error));
        assert_eq!((flags, error), (3, 241));
        assert!(!sub_4a4540_note_error(&mut flags, 0, &mut error));
        assert_eq!(sub_4ab490_name(1, "car.sav"), ".\\fedata\\car.sav");
        assert_eq!(sub_4ab490_name(0, "car.sav"), "car.sav");
    }

    #[test]
    fn retail_align_batch219_physics_delta_decay_and_integration() {
        let mut prev = 0;
        assert_eq!(sub_4b64f0_tick_delta(&mut prev, 4066), 0.0);
        assert_eq!(prev, 4066);
        assert_eq!(sub_4b64f0_tick_delta(&mut prev, 4070), 4.0);
        let mut value = 1.0;
        sub_4b64f0_decay(&mut value, 100.0, 3);
        let mut expected = 1.0f32;
        for _ in 0..3 {
            expected *= f32::from_bits(0x3f7ae148);
        }
        assert_eq!(value.to_bits(), expected.to_bits());
        let mut untouched = 1.0f32;
        sub_4b64f0_decay(&mut untouched, 1200.0, 100);
        assert_eq!(untouched.to_bits(), 1.0f32.to_bits());
        let mut pos = [0.0f32; 3];
        sub_4b64f0_integrate(&mut pos, &[1.0, 2.0, 3.0], 128.0);
        assert_eq!(pos, [1.0, 2.0, 3.0]);
        sub_4b64f0_integrate(&mut pos, &[1.0, 2.0, 3.0], 1.0);
        assert_eq!(pos, [1.0 + 0.0078125, 2.0 + 0.015625, 3.0 + 0.0234375]);
    }

    #[test]
    fn retail_align_batch219_hud_defaults_and_uv_phase() {
        let defaults = sub_4c1ae0_reset_defaults();
        assert_eq!(
            (
                defaults.dword_7c3ca0,
                defaults.dword_7c3ca4,
                defaults.dword_7c3c9c
            ),
            (5, 1, 3)
        );
        assert_eq!(
            (
                defaults.dword_7c4cec,
                defaults.dword_7c4d04,
                defaults.dword_7c4d00
            ),
            (2, 2, 7)
        );
        assert_eq!(
            (
                defaults.dword_7c3cf0,
                defaults.dword_7c3cfc,
                defaults.dword_7c3d00
            ),
            (100, 100, 100)
        );
        assert_eq!(
            (
                defaults.dword_7c3d10,
                defaults.dword_7c3d14,
                defaults.dword_7c3d18,
                defaults.dword_7c4d38
            ),
            (1, 2, 3, 4)
        );
        assert_eq!(defaults.dword_7c3d24, 640);
        assert_eq!(defaults.dword_7c3d28, 16);
        assert_eq!(defaults.dword_7c3d60, 0x3f80_0000);
        assert_eq!(defaults.dword_7274f4, 0x3f80_0000);
        assert_eq!(defaults.dword_7c4710, 50);
        assert_eq!(sub_4cb610_phase(1.0), 16);
        assert_eq!(sub_4cb610_phase(0.5), 8);
        assert_eq!(sub_4cb610_wrapped_index(15, 3), 2);
        assert_eq!(sub_4cb610_wrapped_index(15, 0), 15);
        assert!(sub_4cb610_swaps_tail(0, 8, true));
        assert!(!sub_4cb610_swaps_tail(0, 7, true));
        assert!(!sub_4cb610_swaps_tail(15, 15, false));
    }

    #[test]
    fn retail_align_batch219_far_plane_and_speed_labels() {
        assert_eq!(sub_4cd4a0_far_distance(0.75, 1200.0), 3);
        assert_eq!(sub_4cd4a0_far_distance(0.0, 1200.0), 12);
        assert_eq!(sub_4cd4a0_far_distance(1.0, 1200.0), 0);
        assert_eq!(sub_4ceb30_scaled_speed(5100), 4250);
        assert_eq!(sub_4ceb30_scaled_speed(5101), 4250);
        assert_eq!(sub_4ceb30_scaled_speed(5102), 4251);
        assert_eq!(sub_4ceb30_label(4250), 400);
        assert_eq!(sub_4ceb30_label(4251), 450);
        assert_eq!(sub_4ceb30_label(5000), 500);
        assert_eq!(sub_4ceb30_label(8250), 800);
        assert_eq!(sub_4ceb30_label(8251), 850);
        assert_eq!(sub_4ceb30_label(8750), 850);
        assert_eq!(sub_4ceb30_label(8751), 900);
        assert_eq!(sub_4ceb30_label(9000), 900);
    }

    #[test]
    fn retail_align_batch219_lap_clock_rules() {
        assert!(sub_4cf560_race_clock_ahead(559, 512));
        assert!(!sub_4cf560_race_clock_ahead(512, 512));
        assert!(sub_4cf560_allows_clock_action(0, 3));
        assert!(!sub_4cf560_allows_clock_action(1, 3));
        assert!(!sub_4cf560_allows_clock_action(1, 4));
        assert!(sub_4cf560_allows_clock_action(1, 2));
        assert_eq!(sub_4cf750_elapsed(559, 512, 0), 0);
        assert_eq!(sub_4cf750_elapsed(600, 512, 1000), 400);
        assert_eq!(sub_4cf750_elapsed(100, 512, 1000), 488);
        assert_eq!(sub_4cf750_elapsed(1200, 512, 1000), 0);
        assert!(sub_4cf750_should_blink(1, 64));
        assert!(!sub_4cf750_should_blink(1, 67));
        assert!(!sub_4cf750_should_blink(0, 64));
        assert!(!sub_4cf750_should_blink(1, 640));
        assert_eq!(sub_4cf750_min_lap(2, 0, 0), 1);
        assert_eq!(sub_4cf750_min_lap(2, 0, 4), 2);
        assert_eq!(sub_4cf750_min_lap(2, 5, 0), 2);
    }

    #[test]
    fn retail_align_batch219_hud_slots_and_offsets() {
        assert_eq!(sub_4d0310_slot_index(0, 0), Some(0));
        assert_eq!(sub_4d0310_slot_index(4, 15), Some(632));
        assert_eq!(sub_4d0310_slot_index(1, 0), Some(8));
        assert_eq!(sub_4d0310_slot_index(5, 0), None);
        assert_eq!(sub_4d0310_slot_index(0, 16), None);
        assert_eq!(sub_4d0310_slot_index(-1, 0), None);
        let (c8, c4) = sub_4d0310_apply_offsets(0.099_608_995, 0.0, 0.100_391_005, 0.158_333_004);
        assert!((c8 - 0.2).abs() < 1e-6);
        assert!((c4 - 0.158_333_004).abs() < 1e-9);
    }

    #[test]
    fn retail_align_batch219_clipped_quad_interpolates_uv_edges() {
        let inside = sub_4d12c0_clip_quad(
            [0.0, 0.0, 640.0, 480.0],
            100.0,
            50.0,
            200.0,
            150.0,
            0.25,
            0.5,
            0.75,
            1.0,
        )
        .unwrap();
        assert_eq!(
            (inside.x_min, inside.y_min, inside.x_max, inside.y_max),
            (100.0, 50.0, 200.0, 150.0)
        );
        assert_eq!(
            (inside.u_min, inside.u_max, inside.v_min, inside.v_max),
            (0.25, 0.75, 0.5, 1.0)
        );
        let clipped = sub_4d12c0_clip_quad(
            [0.0, 0.0, 640.0, 480.0],
            -80.0,
            0.0,
            720.0,
            480.0,
            0.0,
            0.0,
            1.0,
            1.0,
        )
        .unwrap();
        assert_eq!(
            (clipped.x_min, clipped.y_min, clipped.x_max, clipped.y_max),
            (0.0, 0.0, 639.0, 479.0)
        );
        assert!((clipped.u_min - 0.1).abs() < 1e-7);
        assert!((clipped.u_max - 0.898_75).abs() < 1e-6);
        assert_eq!(clipped.v_min, 0.0);
        assert!((clipped.v_max - 479.0 / 480.0).abs() < 1e-7);
        assert!(sub_4d12c0_clip_quad(
            [0.0, 0.0, 640.0, 480.0],
            640.0,
            0.0,
            720.0,
            480.0,
            0.0,
            0.0,
            1.0,
            1.0,
        )
        .is_none());
        assert!(sub_4d12c0_clip_quad(
            [0.0, 0.0, 640.0, 480.0],
            0.0,
            480.0,
            640.0,
            500.0,
            0.0,
            0.0,
            1.0,
            1.0,
        )
        .is_none());
    }

    #[test]
    fn retail_align_batch219_rounded_panel_and_text_origin() {
        assert_eq!(sub_4d2960_vertical_insets(0), (27.0, 27.0));
        assert_eq!(sub_4d2960_vertical_insets(1), (72.0, 27.0));
        assert_eq!(
            sub_4d2960_edges(10.0, 20.0, 100.0, 200.0, 0),
            [10.0, 110.0, 47.0, 193.0]
        );
        assert_eq!(
            sub_4d2960_edges(10.0, 20.0, 100.0, 200.0, 1),
            [10.0, 110.0, 92.0, 193.0]
        );
        let (x, y) = sub_4d3110_origin([100.0, 20.0, 0.0, 50.0], 10.0, 5.0);
        assert_eq!((x, y), (86, 17));
        let (neg_x, neg_y) = sub_4d3110_origin([-100.75, 0.0, 0.0, 100.0], 0.0, 0.0);
        assert_eq!(neg_x, -113);
        assert_eq!(neg_y, 82);
    }

    #[test]
    fn retail_align_batch219_rounded_panel_edges_match_round596_dump_quad() {
        use crate::retail_dump_align596_o::{
            r596_4d2960_quads, R596_4D2960_DUMP_FILL_COLOR, R596_4D2960_DUMP_H, R596_4D2960_DUMP_W,
            R596_4D2960_DUMP_X0, R596_4D2960_DUMP_Y0, R596_4D2960_INSET_7CB080_BITS,
            R596_4D2960_INSET_7CB084_BITS, R596_4D2960_RAISED_7CB07C_BITS,
        };

        // Dumped call: (x0,y0,w,h,colour,raised=true) =
        // (0,1571,500,585,0x5F10063F,true).  The first quad's 4 vertices in
        // the dump are (0,1643),(500,1643),(500,2129),(0,2129).
        assert_eq!(sub_4d2960_vertical_insets(1), (72.0, 27.0));
        assert_eq!(
            sub_4d2960_edges(
                R596_4D2960_DUMP_X0,
                R596_4D2960_DUMP_Y0,
                R596_4D2960_DUMP_W,
                R596_4D2960_DUMP_H,
                1,
            ),
            [0.0, 500.0, 1643.0, 2129.0]
        );
        assert_eq!(R596_4D2960_DUMP_FILL_COLOR, 0x5F10_063F);
        let v = r596_4d2960_quads(
            R596_4D2960_DUMP_X0,
            R596_4D2960_DUMP_Y0,
            R596_4D2960_DUMP_W,
            R596_4D2960_DUMP_H,
            true,
            R596_4D2960_RAISED_7CB07C_BITS,
            R596_4D2960_INSET_7CB080_BITS,
            R596_4D2960_INSET_7CB084_BITS,
        );
        let edges = sub_4d2960_edges(
            R596_4D2960_DUMP_X0,
            R596_4D2960_DUMP_Y0,
            R596_4D2960_DUMP_W,
            R596_4D2960_DUMP_H,
            1,
        );
        assert_eq!(
            edges,
            [v[0][0], v[1][0], v[0][1], v[3][1]],
            "old helper is the first block quad's bounding rectangle"
        );
    }

    #[test]
    fn retail_align_batch219_hover_hit_test_and_zoom_gate() {
        let rects = [[100.0, 100.0, 500.0, 400.0], [0.0, 0.0, 10.0, 10.0]];
        assert_eq!(sub_4d7d40_hit_index(&rects, 200, 150), Some(0));
        assert_eq!(sub_4d7d40_hit_index(&rects, 100, 100), Some(0));
        assert_eq!(sub_4d7d40_hit_index(&rects, 500, 400), Some(0));
        assert_eq!(sub_4d7d40_hit_index(&rects, 5, 10), Some(1));
        assert_eq!(sub_4d7d40_hit_index(&rects, 200, 401), None);
        let b = sub_4d7d40_inner_bounds(3840, 2160);
        assert_eq!(&b[..2], [1200.0, 2640.0]);
        assert!((b[2] - 1965.6).abs() < 1e-9);
        assert!((b[3] - 2154.6).abs() < 1e-9);
        assert!(sub_4d7d40_zoom_allows(2, 3840, 2160, 500, 500));
        assert!(!sub_4d7d40_zoom_allows(2, 3840, 2160, 1500, 2000));
        assert!(sub_4d7d40_zoom_allows(1, 3840, 2160, 1500, 2000));
    }

    #[test]
    fn retail_align_batch219_identity_table_and_scale_ratios() {
        let table = sub_4def50_identity_lookup();
        assert_eq!(table.len(), 256);
        assert_eq!(
            [table[0], table[1], table[127], table[128], table[255]],
            [0, 1, 127, 128, 255]
        );
        assert_eq!(sub_4e74b0_scaled(1920, 1080), (1780, 13));
        assert_eq!(sub_4e74b0_scaled(3840, 2160), (3560, 27));
        assert_eq!(f32::from_bits(0x3acccccd).to_bits(), 0x3acccccd);
        assert_eq!(f32::from_bits(0x3b088889).to_bits(), 0x3b088889);
    }

    #[test]
    fn retail_align_batch219_fade_progress_and_path_join() {
        assert_eq!(sub_4e7b80_progress(50.0), 0.5);
        assert_eq!(sub_4e7b80_progress(100.0), 1.01);
        assert_eq!(sub_4e7b80_progress(93.0), 1.01);
        assert!((sub_4e7b80_progress(92.999) - 0.92999).abs() < 1e-6);
        assert!((sub_4e7b80_second_edge(0.0) - f32::from_bits(0x438ae66f)).abs() < 1e-5);
        let expected_edge = f32::from_bits(0x438ae66f)
            + (f32::from_bits(0x4419c000) - f32::from_bits(0x438ae66f)) * 0.5;
        assert!((sub_4e7b80_second_edge(50.0) - expected_edge).abs() < 1e-3);
        assert_eq!(sub_4e7b80_second_edge(100.0), sub_4e7b80_second_edge(93.0));
        assert!(sub_4e7b80_second_edge(100.0) > 600.0);
        assert_eq!(
            sub_4e7fa0_join_prefix("C:\\nfs4\\", "slides"),
            "C:\\nfs4\\slides"
        );
        assert_eq!(sub_4e7fa0_join_prefix("", "tail"), "tail");
    }

    #[test]
    fn retail_align_batch219_collision_vertex_marks_and_edge_masks() {
        assert!(sub_4ed0e0_neighbours_visible([1, 0, 0]));
        assert!(sub_4ed0e0_neighbours_visible([0, 0, 1]));
        assert!(!sub_4ed0e0_neighbours_visible([2, 4, 6]));
        assert_eq!(sub_4ed0e0_selected_mask(0x3e0, [1, 0, 0]), 0x3c0);
        assert_eq!(sub_4ed0e0_selected_mask(0x3e0, [0, 0, 0]), 0);
        assert_eq!(sub_4ed0e0_selected_mask(0x200, [0, 1, 0]), 0x200);
        assert_eq!(sub_4ed0e0_distance_mask(0x3e0, 0.5), 0);
        assert_eq!(sub_4ed0e0_distance_mask(0x3e0, 0.5001), 0x3c0);
        let mut flags = 0u8;
        let mut words = [9u32; 6];
        assert_eq!(
            sub_4ed0e0_mark_vertex(&mut flags, &mut words, true, false),
            1
        );
        assert_eq!(flags, 0x10);
        assert_eq!(words, [0, 0, 0, 0x3f80_0000, 0x3f80_0000, 0x3f80_0000]);
        assert_eq!(
            sub_4ed0e0_mark_vertex(&mut flags, &mut words, true, false),
            0
        );
        assert_eq!(
            sub_4ed0e0_mark_vertex(&mut flags, &mut words, true, true),
            4
        );
        assert_eq!(flags, 0x30);
    }

    #[test]
    fn retail_align_batch219_viv_name_and_header_fields() {
        assert_eq!(sub_4edd70_copy_count(-1), 0);
        assert_eq!(sub_4edd70_copy_count(3), 3);
        assert_eq!(sub_4edd70_copy_count(16), 16);
        assert_eq!(sub_4edd70_copy_count(20), 16);
        assert_eq!(sub_4edd70_viv_name("CARS"), "CARS.viv");
        assert_eq!(sub_4ef920_allocation_bytes(2), Some(16));
        assert_eq!(sub_4ef920_allocation_bytes(10), Some(208));
        assert_eq!(sub_4ef920_allocation_bytes(0), Some(8));
        assert_eq!(sub_4ef920_allocation_bytes(i32::MAX), None);
        let mut header = [0u8; 18];
        header[12] = 0x34;
        header[13] = 0x12;
        header[14] = 0x78;
        header[15] = 0x56;
        header[17] = 0x10;
        let parsed = sub_4ef920_parse_header(&header).unwrap();
        assert_eq!((parsed.width, parsed.height), (0x1234, 0x5678));
        assert!(parsed.flag_10_set);
        assert!(parsed.flag_20_clear);
        header[17] = 0x20;
        let parsed = sub_4ef920_parse_header(&header).unwrap();
        assert!(!parsed.flag_10_set);
        assert!(!parsed.flag_20_clear);
        header[12] = 0;
        header[13] = 0;
        assert!(sub_4ef920_parse_header(&header).is_none());
    }

    fn aligned_f39c0_state() -> Sub4f39c0State {
        Sub4f39c0State {
            flag5: 0,
            vector_a: [1.0, 2.0, 3.0],
            angle: 1.0,
            vector_b: [1.0, 2.0, 3.0],
            basis: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
            gate_bits: 1_045_220_557,
            gate_word: 0,
        }
    }

    #[test]
    fn retail_align_batch219_orientation_update_uses_view_and_gate() {
        let view = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let mut state = aligned_f39c0_state();
        assert!(sub_4f39c0_apply(&mut state, &view));
        assert!((state.vector_a[0] - 0.95).abs() < 1e-6);
        assert_eq!(state.vector_a[1], 2.0);
        assert!((state.vector_a[2] - 2.85).abs() < 1e-6);
        assert_eq!(state.vector_b, [1.0, 2.0, 3.0]);
        let mut halved = aligned_f39c0_state();
        halved.flag5 = 1;
        halved.vector_b = [1.0, 2.0, 3.0];
        assert!(sub_4f39c0_apply(&mut halved, &view));
        assert!((halved.vector_a[0] - 0.475).abs() < 1e-6);
        assert!((halved.vector_a[2] - 1.425).abs() < 1e-6);
        assert_eq!(halved.vector_b[0], 1.0);
        assert_eq!(halved.vector_b[1], 1.0);
        assert_eq!(halved.vector_b[2], 3.0);
        let mut rejected = aligned_f39c0_state();
        rejected.gate_bits += 1;
        assert!(!sub_4f39c0_apply(&mut rejected, &view));
        assert_eq!(rejected.vector_a, [1.0, 2.0, 3.0]);
        assert_eq!(rejected.vector_b, [1.0, 2.0, 3.0]);
        let mut low_basis = aligned_f39c0_state();
        low_basis.basis[4] = 0.4999;
        assert!(!sub_4f39c0_apply(&mut low_basis, &view));
        let mut blocked = aligned_f39c0_state();
        blocked.gate_word = 1;
        assert!(!sub_4f39c0_apply(&mut blocked, &view));
    }

    #[test]
    fn retail_align_batch219_orientation_update_transposes_view() {
        let view = [[1.0, 2.0, 3.0], [4.0, 5.0, 6.0], [7.0, 8.0, 9.0]];
        let mut state = aligned_f39c0_state();
        state.vector_a = [1.0, 0.0, 0.0];
        state.vector_b = [0.0, 0.0, 0.0];
        assert!(sub_4f39c0_apply(&mut state, &view));
        assert!((state.vector_a[0] - 0.95).abs() < 1e-6);
        assert_eq!(state.vector_a[1], 4.0);
        assert!((state.vector_a[2] - 6.65).abs() < 1e-5);
        assert_eq!(state.vector_b, [0.0, 0.0, 0.0]);
    }

    #[test]
    fn retail_align_batch219_fade_prefixes_and_dispatch_state() {
        let prefixes = sub_4f73b0_prefixes();
        assert_eq!(
            prefixes,
            [0.25, 0.5, 1.0, 2.0, 22.0, 23.0, 58.0, 59.0, 60.0, 62.0, 81.0, 91.0, 100.0]
        );
        assert_eq!(sub_4f8040_initial_registers(), (11, 0, 0));
        for state in [6, 7, 10, 11, 12] {
            assert_eq!(sub_4f8040_dispatch_or_retry(state), state);
        }
        assert_eq!(sub_4f8040_dispatch_or_retry(5), 11);
        assert_eq!(sub_4f8040_dispatch_or_retry(0), 11);
    }

    #[test]
    fn retail_align_batch219_cli_parser_and_registry_layout() {
        assert!(sub_4f8318_ci_equal("NFS4", "nfs4"));
        assert!(sub_4f8318_ci_equal("-Track", "-TRACK"));
        assert!(!sub_4f8318_ci_equal("track", "trak"));
        assert_eq!(sub_4f8318_parse_integer("42"), Some(42));
        assert_eq!(sub_4f8318_parse_integer("  -17xyz"), Some(-17));
        assert_eq!(sub_4f8318_parse_integer("+7"), Some(7));
        assert_eq!(sub_4f8318_parse_integer("12.5"), Some(12));
        assert_eq!(sub_4f8318_parse_integer("abc"), None);
        assert_eq!(sub_4f8318_parse_integer(""), None);
        assert!(sub_4faf20_has_product_override(Some("NPS")));
        assert!(!sub_4faf20_has_product_override(Some("")));
        assert!(!sub_4faf20_has_product_override(None));
        assert_eq!(
            sub_4faf20_subkey("NPS"),
            "SOFTWARE\\Electronic Arts\\Network Play System\\System\\NPS"
        );
        assert_eq!(sub_4faf20_port_slot(0), Some(192));
        assert_eq!(sub_4faf20_port_slot(2), Some(194));
        assert_eq!(sub_4faf20_port_slot(3), None);
    }

    #[test]
    fn retail_align_batch219_packet_guard_and_cleanup_mode() {
        assert!(sub_4fbae0_should_send(1, 0, false));
        assert!(!sub_4fbae0_should_send(1, 2, false));
        assert!(sub_4fbae0_should_send(1, 2, true));
        assert!(!sub_4fbae0_should_send(0, 0, true));
        assert!(sub_4fbae0_cleanup_runs(0));
        assert!(!sub_4fbae0_cleanup_runs(2));
    }
}
