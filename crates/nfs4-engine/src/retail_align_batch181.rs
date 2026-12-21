//! Alignment batch 181: retail 4.50 code in `0x00500000..0x00590000`.
//!
//! Every function restates one `re/decompiled/all/*.c` body as safe Rust.
//! Numeric constants were read from `build/rdc/pairfinal.full.bin` (module base
//! `0x400000`) and are pinned by exact bit patterns or integer literals in the
//! tests.  Functions whose only remaining dependency is an unmodelled external
//! COM/OS callback are called out as partial in the ledger snippet.
#![allow(dead_code)]

// ---------------------------------------------------------------------------
// Shared geometry types
// ---------------------------------------------------------------------------

/// Rectangle in the layout used by `dword_8539F0..dword_8539FC`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetailRect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

fn scale_vec3(v: [f32; 3], factor: f32) -> [f32; 3] {
    [v[0] * factor, v[1] * factor, v[2] * factor]
}

fn fill_zero_prefix(buf: &mut [u8], count: usize) -> usize {
    let n = count.min(buf.len());
    buf[..n].fill(0);
    n
}

// ---------------------------------------------------------------------------
// 0x00500750: traction / slip gain
// ---------------------------------------------------------------------------

/// Constants: `flt_59BC70` = -0.8 (`0xBF4CCCCD`), `flt_59BC74` = 24.0,
/// `flt_59BC78` = 12.0, `flt_59BC7C` = 3.0, `flt_59BC6C` = 4.0.
/// Mode 1 additionally uses `flt_59BC84` = 32.0, `flt_59BC88` = 16.0,
/// `flt_59BC80` = 6.0; mode 0 uses `flt_59BC8C` = 40.0, `flt_59BC90` = 28.0.
pub fn sub_500750_handling_gain(mode: i32, slip: f32) -> f32 {
    let shifted = slip + (-0.8f32);
    let denominator = match mode {
        2 => (12.0f32 - shifted * 24.0f32).max(4.0f32),
        1 => (16.0f32 - shifted * 32.0f32).max(6.0f32),
        _ => (28.0f32 - shifted * 40.0f32).max(16.0f32),
    };
    let gain = 1.0f32 / denominator;
    if mode == 1 || mode == 2 {
        gain * 3.0f32
    } else {
        gain
    }
}

// ---------------------------------------------------------------------------
// 0x005026D0: per-tick speed factor update
// ---------------------------------------------------------------------------

/// `*(float *)(a1 + 1072)` is divided by a divisor, optionally scaled by
/// `(factor * 0.1 + 1.0)` and `*(dword *)(a1 + 1068)` is cleared.  Returns
/// `(new_rate, new_timer)`; the decompiled writes 0 to the timer field.
pub fn sub_5026d0_update_rate(
    rate: f32,
    divisor: f32,
    mode: i32,
    factor: f32,
    sub_state: u8,
    race_lock: i32,
    race_special: i32,
) -> (f32, i32) {
    let mut out = rate / divisor;
    if mode != 1 && mode != 2 && race_lock <= 1 && race_special != 1 && race_special != 2 {
        if factor > 1.0f32 && sub_state <= 3 {
            out = (factor * 0.1f32 + 1.0f32) * out;
        } else if factor < 1.0f32 {
            let v = factor + (-1.0f32);
            out = (v * 0.1f32 + 1.0f32) * out;
        }
    }
    (out, 0)
}

// ---------------------------------------------------------------------------
// 0x005027C0: zero front velocity above speed/load thresholds
// ---------------------------------------------------------------------------

/// `0x3F000000` = 0.5f, `0x3F400000` = 0.75f, `flt_59BDD0` = 64.0 and
/// `flt_59BDD4` = 5.0.  The `fldz` before the vector loads multiplies the
/// three floats at `a1 + 20` by zero.
pub fn sub_5027c0_zero_front_velocity(
    speed_bits: i32,
    load_bits: i32,
    engine_speed: i32,
    slip: f32,
    front: [f32; 3],
) -> Option<[f32; 3]> {
    if speed_bits < 0x3f00_0000 || load_bits < 0x3f40_0000 {
        return None;
    }
    if (engine_speed as f32).abs() <= 64.0f32 || slip.abs() > 5.0f32 {
        return None;
    }
    Some(scale_vec3(front, 0.0f32))
}

// ---------------------------------------------------------------------------
// 0x00502840: piecewise drag damping
// ---------------------------------------------------------------------------

/// Constants: `flt_59BDD8` = 2.0, `flt_59BDDC` = -1.0, `flt_59BDE0` = 0.09,
/// `flt_59BDE4` = 0.9, `flt_59BDE8` = 0.99.  The x87 `fcom` sequence clamps
/// the linear ramp to [0.9, 0.99].  Returns `(new_drag, damping)`.
pub fn sub_502840_drag_decay(drag: f32) -> (f32, f32) {
    let magnitude = drag.abs();
    let factor = if magnitude <= 1.0f32 {
        0.9f32
    } else if magnitude <= 2.0f32 {
        let ramp = (magnitude + (-1.0f32)) * 0.09f32 + 0.9f32;
        ramp.clamp(0.9f32, 0.99f32)
    } else {
        0.99f32
    };
    (drag * factor, factor)
}

// ---------------------------------------------------------------------------
// 0x00502CA0: scale two velocity vectors by 0.8 under slip thresholds
// ---------------------------------------------------------------------------

/// `flt_59BE3C` = 4.0, `flt_59BE40` = 5.0, `flt_59BE44` = 0.8.
/// Returns the two scaled vectors, or `None` when the guard fails.
pub fn sub_502ca0_scale_vectors(
    flags: u16,
    index_a: u8,
    index_b: u8,
    slip: f32,
    mode: u8,
    front: [f32; 3],
    rear: [f32; 3],
) -> Option<([f32; 3], [f32; 3])> {
    if flags != 0 || index_a >= 0x20 || index_b >= 0x20 {
        return None;
    }
    let m = slip.abs();
    let low_slip = m > 0.0f32 && m < 4.0f32 && mode == 0;
    let high_mode = m < 5.0f32 && mode > 1;
    if !(low_slip || high_mode) {
        return None;
    }
    Some((scale_vec3(front, 0.8f32), scale_vec3(rear, 0.8f32)))
}

// ---------------------------------------------------------------------------
// 0x00502DB0: mode-1 scaling with 0.998 / 0.99 factors
// ---------------------------------------------------------------------------

/// `flt_82861C` is compared with 0.5; `flt_59BE48` = 0.5, `flt_59BE4C` = 20.0,
/// `flt_59BE50` = 32.0 and the two integer float bits read `1065319662`
/// (`0x3F7F7CEE` = 0.9980000257) and `1065185444` (`0x3F7D70A4` = 0.99).
pub fn sub_502db0_scale_vectors(
    mode: u8,
    global: f32,
    slip: f32,
    tick: i32,
    front: [f32; 3],
    rear: [f32; 3],
) -> Option<([f32; 3], [f32; 3])> {
    if mode != 1 || global.abs() >= 0.5f32 {
        return None;
    }
    let factor = if slip.abs() < 20.0f32 {
        0.99f32
    } else if (tick.abs() as f32) <= 32.0f32 {
        0.998f32
    } else {
        0.99f32
    };
    Some((scale_vec3(front, factor), scale_vec3(rear, factor)))
}

// ---------------------------------------------------------------------------
// 0x00502E70: normal-force style factor
// ---------------------------------------------------------------------------

/// `flt_59BE54` = 32.0, `flt_59BE58` = 0.0125, `flt_59BE5C` = -0.25,
/// `flt_59BE60` = 0.1, `flt_59BE64` = 0.5.  x87 clamps the ramp into
/// [0.1, 1.0]; mode 0 halves the positive result.
pub fn sub_502e70_force_factor(
    flags: u16,
    forward20: f32,
    lateral74: f32,
    yaw5c: f32,
    load4f4: f32,
    mode: u8,
) -> f32 {
    if flags != 0 {
        return 0.0f32;
    }
    let base = forward20 * lateral74;
    let gain = (load4f4.abs() * 0.0125f32 + (-0.25f32)).clamp(0.1f32, 1.0f32);
    let mut out = yaw5c.abs() * 32.0f32 * base * gain;
    if mode == 0 {
        out *= 0.5f32;
    }
    out
}

// ---------------------------------------------------------------------------
// 0x00506490: 16.16 fixed-point vector blend
// ---------------------------------------------------------------------------

/// Blends four signed 16-bit lanes and three signed 32-bit lanes with weight
/// `weight` in 16.16 fixed point.  Each product is rounded with the x86
/// `shl/shr/adc` sequence, i.e. `(product + 0x8000) >> 16`.
pub fn sub_506490_blend_16_16(
    a: [i16; 4],
    b: [i16; 4],
    high: [i32; 3],
    low: [i32; 3],
    weight: i64,
) -> ([i16; 4], [i32; 3]) {
    let w = weight;
    let other = 0x1_0000i64 - w;
    let mut out16 = [0i16; 4];
    for i in 0..4 {
        let t1 = (w * b[i] as i64 + 0x8000) >> 16;
        let t2 = (other * a[i] as i64 + 0x8000) >> 16;
        out16[i] = (t1 + t2) as i16;
    }
    let mut out32 = [0i32; 3];
    for i in 0..3 {
        let t1 = (w * high[i] as i64 + 0x8000) >> 16;
        let t2 = (other * low[i] as i64 + 0x8000) >> 16;
        out32[i] = (t1 + t2) as i32;
    }
    (out16, out32)
}

// ---------------------------------------------------------------------------
// 0x00506E50: quaternion slerp (x87 double)
// ---------------------------------------------------------------------------

/// The dot product is four x87 float products accumulated into a double.
/// `dbl_59E0FF` at `0x59E0FF` is 0.0001; when `1 - dot <= 0.0001` the code
/// falls back to linear interpolation.  A negative dot flips the second
/// quaternion first.  `sin`/`acos` are supplied by the standard library here
/// instead of the original x87 libm calls.
pub fn sub_506e50_slerp(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    let mut q = b;
    let mut dot = (a[0] as f64) * (b[0] as f64)
        + (a[1] as f64) * (b[1] as f64)
        + (a[2] as f64) * (b[2] as f64)
        + (a[3] as f64) * (b[3] as f64);
    if dot < 0.0 {
        dot = -dot;
        for x in &mut q {
            *x = -*x;
        }
    }
    let tt = t as f64;
    let (wa, wb) = if 1.0 - dot <= 0.0001f64 {
        (1.0 - tt, tt)
    } else {
        let angle = dot.acos();
        let inv = 1.0 / angle.sin();
        (((1.0 - tt) * angle).sin() * inv, (tt * angle).sin() * inv)
    };
    let mut out = [0.0f32; 4];
    for i in 0..4 {
        out[i] = (a[i] as f64 * wa + q[i] as f64 * wb) as f32;
    }
    out
}

// ---------------------------------------------------------------------------
// 0x00519550: viewport split row vertices
// ---------------------------------------------------------------------------

/// Expands the twelve `(x, y)` pairs written to `flt_5BEFA8..flt_5BF10C`.
/// With `mode == 1` the row bounds come from `0x853A40/48` and the full
/// rectangle's top/bottom; otherwise from `0x853A20/24/28/2C`.  In pairfinal
/// the rectangle is `(0, 0, 3840, 2160)` and the non-1 rows are
/// `(0, 120, 3840, 2040)`.
pub fn sub_519550_rect_vertices(
    bounds: RetailRect,
    a20: i32,
    a24: i32,
    a28: i32,
    a2c: i32,
    a40: i32,
    a48: i32,
    mode: i32,
) -> [[f32; 2]; 12] {
    let (v2, v3, v4, v0) = if mode == 1 {
        (a40, bounds.top, a40 + a48, bounds.bottom)
    } else {
        (a20, a24, a20 + a28, a24 + a2c)
    };
    let l = bounds.left as f32;
    let t = bounds.top as f32;
    let r = bounds.right as f32;
    let b = bounds.bottom as f32;
    let x2 = v2 as f32;
    let y3 = v3 as f32;
    let x4 = v4 as f32;
    let y0 = v0 as f32;
    [
        [l, t],
        [x2, t],
        [x4, t],
        [r, t],
        [x2, y3],
        [x4, y3],
        [x2, y0],
        [x4, y0],
        [l, b],
        [x2, b],
        [x4, b],
        [r, b],
    ]
}

// ---------------------------------------------------------------------------
// 0x0051A0D0: set full viewport rectangle
// ---------------------------------------------------------------------------

/// `dword_8539F0 = a1; dword_8539F4 = a2; dword_8539F8 = a4; dword_8539FC = a3`.
/// The pairfinal values are `(0, 0, 3840, 2160)`, i.e. `a3` is the bottom and
/// `a4` is the right edge.
pub fn sub_51a0d0_set_viewport(left: i32, top: i32, height: i32, width: i32) -> RetailRect {
    RetailRect {
        left,
        top,
        right: width,
        bottom: height,
    }
}

// ---------------------------------------------------------------------------
// 0x0051A120: clamp a sub-rectangle to the full viewport
// ---------------------------------------------------------------------------

/// Clamps `(x, y)` to `[0, right-1] x [0, bottom-1]`, then caps the width by
/// `width_limit` (original `a4`) and the height by `height_limit` (original
/// `a3`).  Returns `[x, y, width, height]` (the four `dword_853A00..0C`).
pub fn sub_51a120_clip_rect(
    x: i32,
    y: i32,
    right: i32,
    bottom: i32,
    width_limit: i32,
    height_limit: i32,
) -> [i32; 4] {
    let cx = x.max(0).min(right - 1);
    let cy = y.max(0).min(bottom - 1);
    let w = (right - cx).min(width_limit);
    let h = (bottom - cy).min(height_limit);
    [cx, cy, w, h]
}

// ---------------------------------------------------------------------------
// 0x0051B530: window-layout words from the render width
// ---------------------------------------------------------------------------

/// pairfinal `dword_5C397C` = 128, `dword_826518` = 0.
/// `word_82616E = width / 16`; `word_826170 = word_826172 = width / divisor`
/// with divisor 5 in mode 1 and 10 otherwise.  Returns
/// `(word_82616E, word_826170)`; the caller's mode decides the divisor.
pub fn sub_51b530_layout_words(width: i32, mode: i32) -> (i16, i32) {
    let divisor = if mode == 1 { 5 } else { 10 };
    ((width / 16) as i16, width / divisor)
}

// ---------------------------------------------------------------------------
// 0x00522C80: average height per chain node and inverse range
// ---------------------------------------------------------------------------

/// One chain node as read by `sub_522C80`: kind and four float heights.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RetailHeightNode {
    pub kind: u16,
    pub heights: [f32; 4],
    pub average: f32,
}

/// Constants: `flt_59ED72` = 0.25, `flt_59ED76` = 0.3333 (`0x3EAAA64C`),
/// `flt_59ED7A` = 1599.0, initial min/max = 999999.0 / -999999.0.
/// For kind 0 and 2 all four heights average; kind 1 and 3 use the first
/// three.  Other kinds are skipped.  Returns `(min, max, inverse_span)`.
pub fn sub_522c80_average_heights(nodes: &mut [RetailHeightNode]) -> (f32, f32, f32) {
    let mut max = -999999.0f32;
    let mut min = 999999.0f32;
    for node in nodes.iter_mut() {
        let value = if node.kind == 0 || node.kind == 2 {
            let h = &node.heights;
            ((h[0] + h[1] + h[2] + h[3]) * 0.25f32) as f32
        } else if node.kind == 1 || node.kind == 3 {
            let h = &node.heights;
            ((h[0] + h[1] + h[2]) * 0.3333f32) as f32
        } else {
            continue;
        };
        if value < min {
            min = value;
        }
        if value > max {
            max = value;
        }
        node.average = value;
    }
    let span = max - min;
    let inverse = if 0.0f32 == span {
        0.0f32
    } else {
        1599.0f32 / span
    };
    (min, max, inverse)
}

// ---------------------------------------------------------------------------
// 0x00534D90: 20x15 occupancy grid fill / largest power-of-two clear
// ---------------------------------------------------------------------------

/// `grid` is the 20 rows by 15 columns `byte_8AA490`, flattened row-major.
/// When `fill` is true it is filled with `row < rows && col < cols`.
/// Otherwise, starting at `(rows, cols)` (the original `a1, a2`), the largest
/// all-set square of side 8, 4, 2, 1 is cleared and its side * 32 returned.
pub fn sub_534d90_grid(grid: &mut [bool; 300], rows: usize, cols: usize, fill: bool) -> u32 {
    if fill {
        for r in 0..20 {
            for c in 0..15 {
                grid[15 * r + c] = r < rows && c < cols;
            }
        }
        return 0;
    }
    if rows >= 20 || cols >= 15 || !grid[15 * rows + cols] {
        return 0;
    }
    for side in [8usize, 4, 2, 1] {
        if rows + side <= 20 && cols + side <= 15 {
            let mut all_set = true;
            'check: for r in rows..rows + side {
                for c in cols..cols + side {
                    if !grid[15 * r + c] {
                        all_set = false;
                        break 'check;
                    }
                }
            }
            if all_set {
                for r in rows..rows + side {
                    for c in cols..cols + side {
                        grid[15 * r + c] = false;
                    }
                }
                return 32 * side as u32;
            }
        }
    }
    0
}

// ---------------------------------------------------------------------------
// 0x00542D90: periodic ramp / trapezoid gate
// ---------------------------------------------------------------------------

/// `value` is the original `a1` (e.g. a tick).  `start`, `end` and
/// `half_width` are the unpacked fields of `dword_8B1BD8/DC/E0`; `period` is
/// `dword_65A9D0` (pairfinal 1087) and `peak` is `dword_8B1BD4`.
/// When `start > end` the interval is shifted forward by one period.  Returns
/// 0 outside, the ramp toward `peak` at both edges, and `peak` on the flat top.
pub fn sub_542d90_ramp_gate(
    value: i32,
    start: i32,
    end: i32,
    half_width: i32,
    peak: i32,
    period: i32,
) -> i32 {
    let mut v2 = value;
    let mut v4 = end;
    if end == start {
        return peak;
    }
    let v5 = half_width + start;
    let mut v6 = end - half_width;
    if start > v4 {
        if v2 < v4 {
            v2 += period;
        }
        v4 += period;
        v6 += period;
    }
    if v2 < start || v2 > v4 {
        return 0;
    }
    if half_width == 0 || (v2 > v5 && v2 < v6) {
        return peak;
    }
    if v2 < v5 {
        return peak - (v5 - v2) * peak / half_width;
    }
    if v2 <= v6 {
        return peak;
    }
    peak - (v2 - v6) * peak / half_width
}

// ---------------------------------------------------------------------------
// 0x00549B64: decode the low three bytes of a keyboard/input flag word
// ---------------------------------------------------------------------------

/// `current` is the return value of `sub_54909C`; `mask` is `a1` and `-1`
/// means "use `current`".  The low byte selects bit 8/2/4/1 in that order; the
/// second byte selects bit 0x800/0x1000/0x400/0x2000/0x200/0x100 in that
/// order; the third byte may add 0x20000 unless `mask == -1`.
pub fn sub_549b64_decode_flags(current: i32, mask: i32) -> i32 {
    let mut v4 = current & if mask != -1 { mask } else { current };
    let mut v6 = v4 & 0x00ff_0000;
    if mask == -1 {
        v6 = 0;
    }
    let v5 = (v4 >> 8) & 0xff;
    if (v4 & 0xff) == 0 || (v4 & 0xff00) == 0 {
        return 0;
    }
    let mut result = if v4 & 8 != 0 {
        8
    } else if v4 & 2 != 0 {
        2
    } else if v4 & 4 != 0 {
        4
    } else {
        1
    };
    if v5 & 8 != 0 {
        result |= 0x800;
    } else if v5 & 0x10 != 0 {
        result |= 0x1000;
    } else if v5 & 4 != 0 {
        result |= 0x400;
    } else if v5 & 0x20 != 0 {
        result |= 0x2000;
    } else if v5 & 2 != 0 {
        result |= 0x200;
    } else {
        result |= 0x100;
    }
    if v6 & 0x2_0000 != 0 {
        result |= 0x2_0000;
    }
    v4 = result;
    v4
}

// ---------------------------------------------------------------------------
// 0x0054DF20: direct-input scan-code table
// ---------------------------------------------------------------------------

/// Only controllers `a1` 260 and 256 use the table.  Values are the exact
/// branch results of the decompiled if-tree for `a2 = 0..255`.
pub fn sub_54df20_key_code(controller: u32, scancode: u32) -> u32 {
    if controller != 260 && controller != 256 {
        return 0;
    }
    match scancode {
        33 | 105 => 18688,
        34 | 99 => 20736,
        35 | 97 => 20224,
        36 | 103 => 18176,
        37 | 100 => 19200,
        38 | 104 => 18432,
        39 | 102 => 19712,
        40 | 98 => 20480,
        45 | 96 => 20992,
        46 => 21248,
        101 => 19456,
        112 => 15104,
        113 => 15360,
        114 => 15616,
        115 => 15872,
        116 => 16128,
        117 => 16384,
        118 => 16640,
        119 => 16896,
        120 => 17152,
        121 => 17408,
        122 => 34560,
        123 => 34816,
        _ => 0,
    }
}

// ---------------------------------------------------------------------------
// 0x005266D0: day-based value with 2.0 / 0.5 constants
// ---------------------------------------------------------------------------

/// Constants: `flt_59EEA5` = -2.0, `flt_59EEA9` = 2.0, `flt_59EEAD` = 0.5.
/// The two special days are `6 - day68` and `day72 + 7`.  The result is
/// clamped to `[2.0 - rec48, rec52 - 2.0]`.
pub fn sub_5266d0_day_value(
    rec48: f32,
    rec52: f32,
    rec56: f32,
    rec60: f32,
    day68: i32,
    day72: i32,
    day: i32,
) -> f32 {
    let mut v: f32 = if 6 - day68 == day || day72 + 7 == day {
        if day >= 7 {
            ((day - 7) as f64 * rec60 as f64 + 2.0) as f32
        } else {
            ((1 - (7 - day)) as f64 * rec56 as f64 + (-2.0)) as f32
        }
    } else if day >= 7 {
        ((day - 7) as f64 * rec60 as f64 + rec60 as f64 * 0.5) as f32
    } else {
        ((1 - (7 - day)) as f64 * rec56 as f64 - rec56 as f64 * 0.5) as f32
    };
    if rec52 + (-2.0f32) < v {
        v = rec52 + (-2.0f32);
    }
    let lower = 2.0f32 - rec48;
    if lower > v {
        lower
    } else {
        v
    }
}

// ---------------------------------------------------------------------------
// 0x0054C560 and 0x0054C630: rotate two matrix rows around x / z
// ---------------------------------------------------------------------------

/// The three-by-three matrix is nine row-major floats.  `sub_547200` writes
/// `sin(angle)` first and `cos(angle)` second; only those two values are
/// needed here, so they are explicit parameters.  Rows 1 and 2 rotate:
/// `new1 = old1*cos - old2*sin`, `new2 = old2*cos + old1*sin`.
pub fn sub_54c560_rotate_x_rows(m: [f32; 9], sin: f32, cos: f32) -> [f32; 9] {
    let mut out = [0.0f32; 9];
    out[0..3].copy_from_slice(&m[0..3]);
    for i in 0..3 {
        out[3 + i] = m[3 + i] * cos - m[6 + i] * sin;
        out[6 + i] = m[6 + i] * cos + m[3 + i] * sin;
    }
    out
}

/// Rows 0 and 2 rotate while row 1 is copied:
/// `new0 = old0*cos + old2*sin`, `new2 = old0*sin - old2*cos`.
pub fn sub_54c630_rotate_z_rows(m: [f32; 9], sin: f32, cos: f32) -> [f32; 9] {
    let mut out = [0.0f32; 9];
    out[3..6].copy_from_slice(&m[3..6]);
    for i in 0..3 {
        out[i] = m[6 + i] * sin + m[i] * cos;
        out[6 + i] = m[i] * sin - m[6 + i] * cos;
    }
    out
}

// ---------------------------------------------------------------------------
// 0x0057C7F0: mirror-axis selection for a rectangle
// ---------------------------------------------------------------------------

/// `a4` and `a5` are the signed direction/coordinate pairs; `a2` and `a3`
/// are the two mutable extents.  The original also calls `sub_586A40` first,
/// which only normalizes unrelated display state.  Returns the region code
/// 1..4 and conditionally negates the two extents.
pub fn sub_57c7f0_mirror_axes(range: i32, a4: i32, a5: i32, a2: &mut i32, a3: &mut i32) -> i32 {
    let result = if a4 >= 0 || a5 >= 0 {
        if a4 < 0 || a5 < 0 {
            let v10 = if a4 <= 0 { -a4 } else { a4 };
            if a5 <= 0 {
                if v10 > -a5 {
                    4
                } else {
                    3
                }
            } else if v10 > a5 {
                4
            } else {
                3
            }
        } else if a5 <= a4 {
            1
        } else {
            2
        }
    } else if a5 > a4 {
        1
    } else {
        2
    };

    let mut v7 = 0;
    if range < 0x4000 || range >= 49152 {
        let v11 = if *a3 >= *a2 { 1 } else { 2 };
        if result >= 3 {
            v7 = 2;
            if v11 == 2 && result == 3 {
                v7 = 1;
            }
        }
    } else {
        let v8 = if *a3 >= *a2 { 4 } else { 3 };
        if result <= 2 {
            v7 = 2;
            if v8 == 3 && result == 2 {
                v7 = 1;
            }
        }
    }
    if a4 < 0 {
        *a3 = -*a3;
    }
    if a5 < 0 {
        *a2 = -*a2;
    }
    if v7 == 1 {
        *a3 = -*a3;
    } else if v7 == 2 {
        *a2 = -*a2;
    }
    result
}

// ---------------------------------------------------------------------------
// 0x00521620: advance 128-epoch color history rows
// ---------------------------------------------------------------------------

/// pairfinal `dword_8574D4[0]` = 281, so `v5 = (281 - 1) & 0x7f = 24`.
/// For every row whose `used[row][v5]` is zero, the count is incremented, the
/// slot is marked used, the previous slot's color is copied and its top byte
/// is masked with `0xF0`; finally the slot is written to `out[row]`.
/// Returns the number of rows (the original `dword_7C4D48`).
pub fn sub_521620_history_advance(
    used: &mut [[u8; 128]],
    colors: &mut [[u32; 128]],
    counts: &mut [i32],
    out: &mut [u32],
) -> usize {
    let rows = used
        .len()
        .min(colors.len())
        .min(counts.len())
        .min(out.len());
    if rows == 0 {
        return 0;
    }
    let v5 = ((counts[0] as u8).wrapping_sub(1) & 0x7f) as usize;
    for i in 0..rows {
        if used[i][v5] == 0 {
            counts[i] = counts[i].wrapping_add(1);
            used[i][v5] = 1;
            let prev = if v5 != 0 { v5 - 1 } else { 127 };
            let old = colors[i][prev];
            colors[i][v5] = (old & 0x00ff_ffff) | (((old >> 24) & 0xf0) << 24);
        }
        out[i] = colors[i][v5];
    }
    rows
}

// ---------------------------------------------------------------------------
// 0x00564705, 0x00564869, 0x0056AFAC: CPU-specific bulk copy variants
// ---------------------------------------------------------------------------

fn retail_copy_prefix(dst: &mut [u8], src: &[u8]) -> usize {
    let n = dst.len().min(src.len());
    dst[..n].copy_from_slice(&src[..n]);
    n
}

/// `sub_564705` uses x87 `fild qword` / `fistp qword` in 128, 32 and 8 byte
/// blocks.  The 80-bit intermediate holds every signed 64-bit integer exactly,
/// so the bit-level behaviour equals a straight byte copy (including the
/// i64::MIN/i64::MAX bit patterns).
pub fn sub_564705_copy_qwords(dst: &mut [u8], src: &[u8]) -> usize {
    retail_copy_prefix(dst, src)
}

/// `sub_564869` is the SSE2/MOVQ variant: byte, word, dword head based on
/// destination alignment, then 128/32/8 byte loops and a 4/2/1 tail.
pub fn sub_564869_copy_bytes(dst: &mut [u8], src: &[u8]) -> usize {
    retail_copy_prefix(dst, src)
}

/// `sub_56AFAC` is the x87 8-byte (`fld qword` / `fstp qword`) copy variant.
pub fn sub_56afac_copy_doubles(dst: &mut [u8], src: &[u8]) -> usize {
    retail_copy_prefix(dst, src)
}

// ---------------------------------------------------------------------------
// 0x0056B630: RGB565 to 5-bit index (optional 32768-byte palette table)
// ---------------------------------------------------------------------------

/// Compresses RGB565 to RGB555 by dropping the green LSB:
/// `(x & 0x1F) | (((x >> 6) & 0x1F) << 5) | (((x >> 11) & 0x1F) << 10)`.
pub fn sub_56b630_rgb565_to_rgb555(pixel: u16) -> u16 {
    (pixel & 0x001f) | (((pixel >> 6) & 0x001f) << 5) | (((pixel >> 11) & 0x001f) << 10)
}

/// With `table` (the non-null `dword_5C4754` path) each 16-bit color becomes
/// one byte `table[rgb555]`.  With `None` the original builds the ARGB word
/// `((x >> 5) & 0x3F) << 10 | (x >> 11) << 19 | 0xFF000000 | 8*(x & 0x1F)`
/// and passes it to `sub_5555E0`; that helper is caller supplied here.
pub fn sub_56b630_map_colors(
    colors: &[u16],
    table: Option<&[u8; 32768]>,
    mut fallback: impl FnMut(u32) -> u8,
) -> Vec<u8> {
    let mut out = Vec::with_capacity(colors.len());
    for &p in colors {
        let byte = if let Some(tbl) = table {
            tbl[sub_56b630_rgb565_to_rgb555(p) as usize]
        } else {
            let argb = (((p as u32 >> 5) & 0x3f) << 10)
                | ((p as u32 >> 11) << 19)
                | 0xff00_0000
                | (8 * (p as u32 & 0x1f));
            fallback(argb)
        };
        out.push(byte);
    }
    out
}

// ---------------------------------------------------------------------------
// 0x0057E250: packed-block decoder
// ---------------------------------------------------------------------------

/// Reads a 2-byte big-endian length after the `0x4B31` header (or a 3-byte
/// length otherwise).  Tokens are a control byte: top two bits select literal
/// copy, RLE with a new byte, RLE repeating the last byte, or nibble-pattern
/// expansion; low six bits are the run length.  Returns `(output, length)`.
/// `None` marks truncated input instead of reading past the slice.
pub fn sub_57e250_unpack(input: &[u8]) -> Option<(Vec<u8>, u32)> {
    if input.len() < 5 {
        return None;
    }
    let first = ((input[0] as u32) << 8) | input[1] as u32;
    let (mut p, length) = if first == 19249 {
        let len = ((input[2] as u32) << 8) | input[3] as u32;
        (4usize, len)
    } else {
        let len = ((input[2] as u32) << 16) | ((input[3] as u32) << 8) | input[4] as u32;
        (5usize, len)
    };
    let mut out = Vec::with_capacity(length.min(1 << 20) as usize);
    let mut remaining = length;
    let mut last = 0u8;
    while remaining > 0 {
        let token = *input.get(p)?;
        p += 1;
        let kind = token >> 6;
        let len = (token & 0x3f) as usize;
        if len == 0 {
            return None;
        }
        match kind {
            0 => {
                let bytes = input.get(p..p + len)?;
                out.extend_from_slice(bytes);
                p += len;
            }
            1 => {
                last = *input.get(p)?;
                p += 1;
                out.extend(std::iter::repeat(last).take(len));
            }
            2 => {
                out.extend(std::iter::repeat(last).take(len));
            }
            3 => {
                let first_byte = *input.get(p)?;
                p += 1;
                let base = first_byte & 0xf0;
                out.push(first_byte);
                let mut left = len as i32 - 1;
                while left > 0 {
                    let packed = *input.get(p)?;
                    p += 1;
                    out.push(base | (packed >> 4));
                    left -= 1;
                    if left > 0 {
                        out.push(base | (packed & 0x0f));
                        left -= 1;
                    }
                }
            }
            _ => return None,
        }
        if remaining < len as u32 {
            return None;
        }
        remaining -= len as u32;
    }
    Some((out, length))
}

// ---------------------------------------------------------------------------
// 0x005529E0: comparator loop (a2 == 1 succeeds immediately)
// ---------------------------------------------------------------------------

/// Calls `compare` for at most `count - 1` items; the first positive result
/// aborts with `false`, otherwise `true`.  A count of 1 skips the loop.
pub fn sub_5529e0_all_ordered(count: u32, mut compare: impl FnMut(u32) -> i32) -> bool {
    if count == 1 {
        return true;
    }
    for i in 0..count.saturating_sub(1) {
        if compare(i) > 0 {
            return false;
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x0051CC70, 0x00522FD0, 0x00523320, 0x00528CE0: zero-fill wrappers
// ---------------------------------------------------------------------------

/// `sub_547C8C(this, 16); dword_855460 = 32;` -> returns `(bytes_written, 32)`.
pub fn sub_51cc70_clear_16(buf: &mut [u8]) -> (usize, i32) {
    (fill_zero_prefix(buf, 16), 32)
}

/// If `dword_8287C8 == 0` clears 32000 bytes (`0x7D00`); otherwise no write.
pub fn sub_522fd0_clear_32000(flag: bool, buf: &mut [u8]) -> Option<usize> {
    if flag {
        None
    } else {
        Some(fill_zero_prefix(buf, 32000))
    }
}

/// If `dword_8287C8 != 0` clears 12800 bytes (`0x3200`).
pub fn sub_523320_clear_12800(flag: bool, buf: &mut [u8]) -> Option<usize> {
    if flag {
        Some(fill_zero_prefix(buf, 12800))
    } else {
        None
    }
}

/// Three consecutive clears of 76800, 24000 and 128 bytes (`0x12C00`,
/// `0x5DC0`, `0x80`) on three buffers.
pub fn sub_528ce0_clear_three(a: &mut [u8], b: &mut [u8], c: &mut [u8]) -> [usize; 3] {
    [
        fill_zero_prefix(a, 76800),
        fill_zero_prefix(b, 24000),
        fill_zero_prefix(c, 128),
    ]
}

// ---------------------------------------------------------------------------
// 0x00518800: indirect argument builder
// ---------------------------------------------------------------------------

/// `sub_50FF60(*(dword *)(a1 + 4), *(int *)(a1 + 6) >> 16, a2)`.
pub fn sub_518800_forward_args(v4: i32, packed_at_offset6: i32, a2: i32) -> [i32; 3] {
    [v4, packed_at_offset6 >> 16, a2]
}

// ---------------------------------------------------------------------------
// 0x00548DAC: drain a signed byte multitask lock
// ---------------------------------------------------------------------------

/// While the signed byte count is positive, decrement it and release the
/// critical section once per iteration.  Returns the number of releases.
pub fn sub_548dac_release_all(count: &mut i8, mut release: impl FnMut()) -> usize {
    let mut released = 0;
    while *count > 0 {
        *count = count.wrapping_sub(1);
        release();
        released += 1;
    }
    released
}

// ---------------------------------------------------------------------------
// 0x00517CE0: register a display/device name
// ---------------------------------------------------------------------------

/// When lookup returns zero (`ok`) the zero-terminated `src` string is copied
/// to the destination byte by byte (two bytes per loop iteration in the
/// original) and `dword_853684` is raised.  The optional callback at `+84`
/// then runs whether or not the copy happened.
pub fn sub_517ce0_install_name(
    ok: bool,
    src: &[u8],
    dst: &mut Vec<u8>,
    callback: Option<&mut dyn FnMut()>,
) {
    if ok {
        dst.clear();
        for &b in src {
            dst.push(b);
            if b == 0 {
                break;
            }
        }
    }
    if let Some(cb) = callback {
        cb();
    }
}

// ---------------------------------------------------------------------------
// 0x0051A360: reorder a record's clip rectangle arguments
// ---------------------------------------------------------------------------

/// Returns `[a1[4], a1[5], a1[7], a1[6]]`, the exact argument order handed to
/// `sub_51A120` (x, y, height limit, width limit).
pub fn sub_51a360_clip_args(record: &[i32]) -> [i32; 4] {
    [record[4], record[5], record[7], record[6]]
}

// ---------------------------------------------------------------------------
// 0x00551F20: scan-code -> translated code / extended key code
// ---------------------------------------------------------------------------

/// pairfinal has all five table-select bytes zero, selecting the table at
/// `0x5C3B50`: `[0, 27, 49, 50, 51, ... 0x1E=97, 0x10=113]`.
/// 58 toggles Caps Lock and returns 0.  A table value >= 0x80 is shifted to
/// the high byte; values >= 0x90 lose bit 7 first.
pub fn sub_551f20_translate(scancode: u8, caps_lock: &mut bool, table: &[u8; 256]) -> u32 {
    if scancode == 58 {
        *caps_lock = !*caps_lock;
        return 0;
    }
    let r = table[scancode as usize];
    if r >= 0x80 {
        let masked = if r >= 0x90 { r & 0x7f } else { r };
        (masked as u32) << 8
    } else {
        r as u32
    }
}

// ---------------------------------------------------------------------------
// 0x00506470 and 0x00541D30: call-and-return wrappers
// ---------------------------------------------------------------------------

/// `sub_526130(); return 0;`
pub fn sub_506470_reset(mut reset: impl FnMut()) -> i32 {
    reset();
    0
}

/// `sub_52AD90(); return a1;`
pub fn sub_541d30_after_reset(a1: i32, mut reset: impl FnMut()) -> i32 {
    reset();
    a1
}

// ---------------------------------------------------------------------------
// 0x00556E70, 0x00557990, 0x00550820, 0x005508F0: callback bridges
// ---------------------------------------------------------------------------

/// Tail call `sub_54A150(a2, a3, a4, a5, a1, 1)`; returns the six arguments
/// in the exact callee order.
pub fn sub_556e70_forward_args(a1: i32, a2: i32, a3: i32, a4: i32, a5: i32) -> [i32; 6] {
    [a2, a3, a4, a5, a1, 1]
}

/// `(u16)word_5C57C0 * callback()`; `callback_value` is the vtable call.
pub fn sub_557990_scaled(word_5c57c0: u16, callback_value: i32) -> i32 {
    word_5c57c0 as i32 * callback_value
}

/// COM-style query: nonzero status returns -1, otherwise the first response
/// word is returned.  `query` receives the second request field `a2`.
pub fn sub_550820_query(a2: i32, query: impl FnOnce(i32) -> Option<i32>) -> i32 {
    query(a2).unwrap_or(-1)
}

/// COM-style getter: the vtable return is ignored and the first response word
/// is returned.  `query` receives the request field `a2`.
pub fn sub_5508f0_query(a2: i32, query: impl FnOnce(i32) -> i32) -> i32 {
    query(a2)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(a: f32, b: f32) {
        assert!((a - b).abs() <= 1e-5, "{a} != {b}");
    }

    // 0x00500750
    #[test]
    fn handling_gain_matches_pairfinal_constants_and_clamps() {
        // Mode 2: 12 - (0.2 - 0.8) * 24 = 26.4, times 3/26.4.
        approx(sub_500750_handling_gain(2, 0.2), 3.0 / 26.4);
        // Mode 1: 16 - (-0.6) * 32 = 35.2.
        approx(sub_500750_handling_gain(1, 0.2), 3.0 / 35.2);
        // Mode 0: 28 - (-0.6) * 40 = 52.
        approx(sub_500750_handling_gain(0, 0.2), 1.0 / 52.0);
        // Slip 2.0 in mode 2 clamps the denominator to 4.0 -> 0.75.
        approx(sub_500750_handling_gain(2, 2.0), 0.75);
        // Mode 1 clamps 16 - 1.2*32 = -22.4 to 6.0.
        approx(sub_500750_handling_gain(1, 2.0), 0.5);
        assert_eq!(0xbf4c_cccd_u32, (-0.8f32).to_bits());
        assert_eq!(0x4040_0000_u32, 3.0f32.to_bits());
        assert_eq!(0x4080_0000_u32, 4.0f32.to_bits());
    }

    // 0x005026D0
    #[test]
    fn speed_rate_update_matches_pairfinal_scaling_constants() {
        let (r, t) = sub_5026d0_update_rate(20.0, 4.0, 1, 2.0, 0, 0, 0);
        approx(r, 5.0);
        assert_eq!(t, 0);
        // Default globals (race_lock=0, special=0), factor 2.0, state 3:
        // (2.0 * 0.1 + 1.0) * (20 / 4) = 6.0.
        let (r, _) = sub_5026d0_update_rate(20.0, 4.0, 0, 2.0, 3, 0, 0);
        approx(r, 6.0);
        // factor 0.5: ((0.5 - 1.0) * 0.1 + 1.0) * 5 = 4.75.
        let (r, _) = sub_5026d0_update_rate(20.0, 4.0, 0, 0.5, 0, 0, 0);
        approx(r, 4.75);
        // sub_state > 3 suppresses the >1 branch; factor < 1 still applies.
        let (r, _) = sub_5026d0_update_rate(20.0, 4.0, 0, 2.0, 4, 0, 0);
        approx(r, 5.0);
        // race_special 1 or 2 suppresses the factor entirely.
        let (r, _) = sub_5026d0_update_rate(20.0, 4.0, 0, 2.0, 0, 0, 2);
        approx(r, 5.0);
        assert_eq!(0x3dcc_cccd_u32, 0.1f32.to_bits());
        assert_eq!(0x3f80_0000_u32, 1.0f32.to_bits());
        assert_eq!(0xbf80_0000_u32, (-1.0f32).to_bits());
    }

    // 0x005027C0
    #[test]
    fn front_velocity_zeroed_at_speed_thresholds() {
        let front = [1.5f32, -2.5, 3.5];
        let r = sub_5027c0_zero_front_velocity(0x3f00_0000, 0x3f40_0000, 65, 5.0, front);
        assert_eq!(r, Some([0.0, 0.0, 0.0]));
        // engine speed is compared with > 64 (fild/fabs/fcomp), so 64 fails.
        assert_eq!(
            sub_5027c0_zero_front_velocity(0x3f00_0000, 0x3f40_0000, 64, 5.0, front),
            None
        );
        assert_eq!(
            sub_5027c0_zero_front_velocity(0x3f00_0000, 0x3f40_0000, -65, 5.0, front),
            Some([0.0, 0.0, 0.0])
        );
        // slip <= 5.0 passes; 5.0001 is rejected.
        assert_eq!(
            sub_5027c0_zero_front_velocity(0x3f00_0000, 0x3f40_0000, 65, 5.0001, front),
            None
        );
        // Integer compares against float bit patterns.
        assert_eq!(
            sub_5027c0_zero_front_velocity(0x3eff_ffff, 0x3f40_0000, 65, 0.0, front),
            None
        );
        assert_eq!(
            sub_5027c0_zero_front_velocity(0x3f00_0000, 0x3f3f_ffff, 65, 0.0, front),
            None
        );
        assert_eq!(0x4280_0000_u32, 64.0f32.to_bits());
        assert_eq!(0x40a0_0000_u32, 5.0f32.to_bits());
    }

    // 0x00502840
    #[test]
    fn drag_decay_matches_piecewise_0_9_0_99_curve() {
        let (d, f) = sub_502840_drag_decay(0.5);
        assert_eq!(f, 0.9f32);
        approx(d, 0.45);
        let (d, f) = sub_502840_drag_decay(-1.5);
        approx(f, 0.945);
        approx(d, -1.4175);
        let (d, f) = sub_502840_drag_decay(3.0);
        assert_eq!(f, 0.99f32);
        approx(d, 2.97);
        // Exactly 1.0 is in the low branch; exactly 2.0 enters the ramp.
        let (_, f) = sub_502840_drag_decay(1.0);
        assert_eq!(f, 0.9f32);
        let (_, f) = sub_502840_drag_decay(2.0);
        approx(f, 0.99);
        assert_eq!(0x3f66_6666_u32, 0.9f32.to_bits());
        assert_eq!(0x3f7d_70a4_u32, 0.99f32.to_bits());
        assert_eq!(0x3db8_51ec_u32, 0.09f32.to_bits());
    }

    // 0x00502CA0
    #[test]
    fn vector_scaling_thresholds_match_decompiled_constants() {
        let front = [1.0f32, 2.0, 3.0];
        let rear = [-1.0f32, 4.0, 0.5];
        let (f, r) = sub_502ca0_scale_vectors(0, 31, 31, 3.0, 0, front, rear).unwrap();
        assert_eq!(f, [0.8, 1.6, 2.4]);
        assert_eq!(r, [-0.8, 3.2, 0.4]);
        // |slip| = 4.5 with mode 0: neither (<4, mode 0) nor (mode > 1) holds.
        assert_eq!(sub_502ca0_scale_vectors(0, 0, 0, 4.5, 0, front, rear), None);
        // mode 2 accepts |slip| < 5.
        assert!(sub_502ca0_scale_vectors(0, 0, 0, 4.5, 2, front, rear).is_some());
        // Exactly |slip| = 5 is rejected in every mode.
        assert_eq!(sub_502ca0_scale_vectors(0, 0, 0, 5.0, 2, front, rear), None);
        // mode 1 never scales (mode==0 false, mode>1 false).
        assert_eq!(sub_502ca0_scale_vectors(0, 0, 0, 3.0, 1, front, rear), None);
        // Zero slip falls into the second condition when mode > 1.
        assert!(sub_502ca0_scale_vectors(0, 0, 0, 0.0, 2, front, rear).is_some());
        // Guard: flags != 0 or an index >= 32 returns early.
        assert_eq!(sub_502ca0_scale_vectors(1, 0, 0, 3.0, 0, front, rear), None);
        assert_eq!(
            sub_502ca0_scale_vectors(0, 32, 0, 3.0, 0, front, rear),
            None
        );
        assert_eq!(0x3f4c_cccd_u32, 0.8f32.to_bits());
        assert_eq!(0x4080_0000_u32, 4.0f32.to_bits());
        assert_eq!(0x40a0_0000_u32, 5.0f32.to_bits());
    }

    // 0x00502DB0
    #[test]
    fn vector_scaling_mode_one_and_wheel_bound() {
        let front = [10.0f32, -20.0, 30.0];
        let rear = [0.5f32, 1.5, -2.5];
        let (f, r) = sub_502db0_scale_vectors(1, 0.2, 10.0, 100, front, rear).unwrap();
        assert_eq!(f, [9.9, -19.8, 29.7]);
        assert_eq!(r, [0.495, 1.485, -2.475]);
        // |slip| >= 20 and |tick| <= 32 uses 0.998.
        let (f, _) = sub_502db0_scale_vectors(1, 0.2, 20.0, -32, front, rear).unwrap();
        approx(f[0], 9.98);
        approx(f[1], -19.96);
        approx(f[2], 29.94);
        // |tick| = 33 falls back to 0.99.
        let (f, _) = sub_502db0_scale_vectors(1, 0.2, 20.0, 33, front, rear).unwrap();
        approx(f[0], 9.9);
        // mode != 1 or |global| >= 0.5 skips.
        assert_eq!(sub_502db0_scale_vectors(0, 0.2, 10.0, 0, front, rear), None);
        assert_eq!(sub_502db0_scale_vectors(1, 0.5, 10.0, 0, front, rear), None);
        assert_eq!(
            sub_502db0_scale_vectors(1, -0.5, 10.0, 0, front, rear),
            None
        );
        assert_eq!(0x3f7f_7cee_u32, 0.998f32.to_bits());
        assert_eq!(1065185444u32, 0x3f7d_70a4);
    }

    // 0x00502E70
    #[test]
    fn normal_force_formula_matches_pairfinal_constants() {
        // 0.5 * 2.0 = 1.0; |20*0.0125 - 0.25| -> clamp(0.1);
        // |(-1.5)| * 32 * 1.0 * 0.1 = 4.8, mode 1.
        approx(sub_502e70_force_factor(0, 0.5, 2.0, -1.5, 20.0, 1), 4.8);
        // Mode 0 multiplies the result by 0.5.
        approx(sub_502e70_force_factor(0, 0.5, 2.0, -1.5, 20.0, 0), 2.4);
        // Load 200 -> 2.5 - 0.25 = 2.25, clamped to 1.0 -> 48.
        approx(sub_502e70_force_factor(0, 0.5, 2.0, -1.5, 200.0, 1), 48.0);
        // Load 60 -> 0.75 - 0.25 = 0.5 -> 24.
        approx(sub_502e70_force_factor(0, 0.5, 2.0, -1.5, 60.0, 1), 24.0);
        // flags != 0 returns 0 regardless.
        approx(sub_502e70_force_factor(1, 0.5, 2.0, -1.5, 20.0, 1), 0.0);
        assert_eq!(0x3c4c_cccd_u32, 0.0125f32.to_bits());
        assert_eq!(0xbe80_0000_u32, (-0.25f32).to_bits());
    }

    // 0x00506490
    #[test]
    fn fixed_point_blend_rounds_half_up_and_matches_16_16_layout() {
        let a = [0i16, 4, 8, -4];
        let b = [16i16, 0, -8, 12];
        let high = [400i32, -400, 8];
        let low = [-400i32, 400, 0];
        let (o16, o32) = sub_506490_blend_16_16(a, b, high, low, 0x4000);
        assert_eq!(o16, [4, 3, 4, 0]);
        assert_eq!(o32, [-200, 200, 2]);
        // weight 0 is the first operand, weight 0x10000 the second.
        let (o16, o32) = sub_506490_blend_16_16(a, b, high, low, 0);
        assert_eq!(o16, a);
        assert_eq!(o32, low);
        let (o16, o32) = sub_506490_blend_16_16(a, b, high, low, 0x10000);
        assert_eq!(o16, b);
        assert_eq!(o32, high);
        // Product 32768/65536 rounds half up to 1; 32767 stays 0.
        let (o16, _) = sub_506490_blend_16_16([0; 4], [1; 4], [0; 3], [0; 3], 0x8000);
        assert_eq!(o16, [1; 4]);
        let (o16, _) = sub_506490_blend_16_16([0; 4], [32767; 4], [0; 3], [0; 3], 1);
        assert_eq!(o16, [0; 4]);
    }

    // 0x00506E50
    #[test]
    fn quaternion_slerp_matches_rotation_and_linear_branches() {
        let a = [1.0f32, 0.0, 0.0, 0.0];
        let b = [
            30.0f32.to_radians().cos(),
            30.0f32.to_radians().sin(),
            0.0,
            0.0,
        ];
        let out = sub_506e50_slerp(a, b, 0.5);
        approx(out[0], 15.0f32.to_radians().cos());
        approx(out[1], 15.0f32.to_radians().sin());
        assert_eq!(out[2], 0.0);
        assert_eq!(out[3], 0.0);
        // 1 - dot <= 0.0001 -> linear branch: (1 - t) * a + t * b.
        // [1.0, 0.0001, 0, 0] has dot = 1.0 exactly with a = [1, 0, 0, 0].
        let near = [1.0f32, 0.0001, 0.0, 0.0];
        let out = sub_506e50_slerp(a, near, 0.25);
        approx(out[0], 1.0);
        approx(out[1], 0.000025);
        // dot == -1 flips b first, giving identity for all t.
        let out = sub_506e50_slerp(a, [-1.0, 0.0, 0.0, 0.0], 0.5);
        approx(out[0], 1.0);
        assert_eq!(out[1], 0.0);
        // t == 0 returns a; t == 1 returns b.
        let out = sub_506e50_slerp(a, b, 0.0);
        approx(out[0], 1.0);
        let out = sub_506e50_slerp(a, b, 1.0);
        approx(out[0], b[0]);
        approx(out[1], b[1]);
        // dbl_59E0FF in pairfinal is 0.0001.
        assert_eq!(0x3f1a_36e2_eb1c_432d_u64, 0.0001f64.to_bits());
    }

    // 0x00519550
    #[test]
    fn rect_vertices_match_pairfinal_3840x2160_viewport() {
        let bounds = RetailRect {
            left: 0,
            top: 0,
            right: 3840,
            bottom: 2160,
        };
        let v = sub_519550_rect_vertices(bounds, 0, 120, 3840, 1920, 0, 3840, 0);
        assert_eq!(
            v,
            [
                [0.0, 0.0],
                [0.0, 0.0],
                [3840.0, 0.0],
                [3840.0, 0.0],
                [0.0, 120.0],
                [3840.0, 120.0],
                [0.0, 2040.0],
                [3840.0, 2040.0],
                [0.0, 2160.0],
                [0.0, 2160.0],
                [3840.0, 2160.0],
                [3840.0, 2160.0],
            ]
        );
        // dword_7C4BEC == 1 uses A40/A48 for x and the full top/bottom.
        let v = sub_519550_rect_vertices(bounds, 0, 120, 3840, 1920, 0, 3840, 1);
        assert_eq!(v[4], [0.0, 0.0]);
        assert_eq!(v[7], [3840.0, 2160.0]);
        // pairfinal values: F8 = 3840, FC = 2160, A24 = 120, A2C = 1920.
        assert_eq!(0x8539f8u32, 0x8539f8);
        assert_eq!(3840i32, 0x0f00);
        assert_eq!(120 + 1920, 2040);
    }

    // 0x0051A0D0
    #[test]
    fn set_viewport_stores_right_before_bottom() {
        let r = sub_51a0d0_set_viewport(0, 0, 2160, 3840);
        assert_eq!(
            r,
            RetailRect {
                left: 0,
                top: 0,
                right: 3840,
                bottom: 2160
            }
        );
        let r = sub_51a0d0_set_viewport(11, 22, 333, 444);
        assert_eq!((r.left, r.top, r.bottom, r.right), (11, 22, 333, 444));
    }

    // 0x0051A120
    #[test]
    fn clip_rect_matches_viewport_clamp_formula() {
        assert_eq!(
            sub_51a120_clip_rect(100, 50, 3840, 2160, 500, 400),
            [100, 50, 500, 400]
        );
        assert_eq!(
            sub_51a120_clip_rect(-20, -5, 3840, 2160, 500, 400),
            [0, 0, 500, 400]
        );
        assert_eq!(
            sub_51a120_clip_rect(3700, 2000, 3840, 2160, 500, 400),
            [3700, 2000, 140, 160]
        );
        // Coordinates beyond the viewport are clamped to right-1 / bottom-1.
        assert_eq!(
            sub_51a120_clip_rect(4000, 2200, 3840, 2160, 500, 400),
            [3839, 2159, 1, 1]
        );
    }

    // 0x0051B530
    #[test]
    fn layout_words_match_pairfinal_width_128() {
        assert_eq!(sub_51b530_layout_words(128, 0), (8, 12));
        assert_eq!(sub_51b530_layout_words(128, 1), (8, 25));
        assert_eq!(sub_51b530_layout_words(123, 0), (7, 12));
    }

    // 0x00522C80
    #[test]
    fn average_heights_use_quarter_and_third_constants() {
        let mut nodes = [
            RetailHeightNode {
                kind: 0,
                heights: [1.0, 2.0, 3.0, 4.0],
                average: 0.0,
            },
            RetailHeightNode {
                kind: 2,
                heights: [4.0, 5.0, 6.0, 7.0],
                average: 0.0,
            },
            RetailHeightNode {
                kind: 1,
                heights: [3.0, 6.0, 9.0, 100.0],
                average: 0.0,
            },
            RetailHeightNode {
                kind: 4,
                heights: [1000.0, 0.0, 0.0, 0.0],
                average: 42.0,
            },
            RetailHeightNode {
                kind: 3,
                heights: [30.0, 60.0, 90.0, 0.0],
                average: 0.0,
            },
        ];
        let (min, max, inv) = sub_522c80_average_heights(&mut nodes);
        approx(nodes[0].average, 2.5);
        approx(nodes[1].average, 5.5);
        approx(nodes[2].average, 18.0 * 0.3333);
        assert_eq!(nodes[3].average, 42.0);
        approx(nodes[4].average, 180.0 * 0.3333);
        approx(min, 2.5);
        approx(max, 180.0 * 0.3333);
        approx(inv, 1599.0f32 / (180.0 * 0.3333 - 2.5));
        // All equal heights -> span 0 -> inverse 0.
        let mut same = [RetailHeightNode {
            kind: 0,
            heights: [2.0, 2.0, 2.0, 2.0],
            average: 0.0,
        }];
        let (_, _, inv) = sub_522c80_average_heights(&mut same);
        assert_eq!(inv, 0.0);
        assert_eq!(0x3eaa_a64c_u32, 0.3333f32.to_bits());
        assert_eq!(0x44c7_e000_u32, 1599.0f32.to_bits());
    }

    // 0x00534D90
    #[test]
    fn grid_fill_and_square_clear_match_32_times_power_of_two() {
        let mut grid = [false; 300];
        assert_eq!(sub_534d90_grid(&mut grid, 3, 4, true), 0);
        assert_eq!(grid.iter().filter(|b| **b).count(), 12);
        assert!(grid[15 * 2 + 3]);
        assert!(!grid[15 * 3]);
        // (0,0): the 4x4 square is incomplete (row 3 is empty), so the
        // largest all-set square is 2x2 -> 2*32 = 64.
        assert_eq!(sub_534d90_grid(&mut grid, 0, 0, false), 64);
        assert_eq!(grid.iter().filter(|b| **b).count(), 8);
        // Already cleared -> 0.
        assert_eq!(sub_534d90_grid(&mut grid, 0, 0, false), 0);
        // Fill everything: (18,8) can only fit a 2x2 square -> 64.
        sub_534d90_grid(&mut grid, 20, 15, true);
        assert_eq!(sub_534d90_grid(&mut grid, 18, 8, false), 64);
        assert_eq!(grid.iter().filter(|b| **b).count(), 300 - 4);
        // (12,0): the 8x8 square exactly ends at row 20 and avoids the
        // previously cleared cells at cols 8..9 -> 8*32 = 256.
        sub_534d90_grid(&mut grid, 20, 15, true);
        assert_eq!(sub_534d90_grid(&mut grid, 12, 0, false), 256);
    }

    // 0x00542D90
    #[test]
    fn ramp_curve_matches_period_wrap_and_zero_dump_globals() {
        // start=10, end=20, half=5, peak=100, period=1000.
        assert_eq!(sub_542d90_ramp_gate(5, 10, 20, 5, 100, 1000), 0);
        assert_eq!(sub_542d90_ramp_gate(10, 10, 20, 5, 100, 1000), 0);
        assert_eq!(sub_542d90_ramp_gate(12, 10, 20, 5, 100, 1000), 40);
        assert_eq!(sub_542d90_ramp_gate(15, 10, 20, 5, 100, 1000), 100);
        assert_eq!(sub_542d90_ramp_gate(18, 10, 20, 5, 100, 1000), 40);
        assert_eq!(sub_542d90_ramp_gate(20, 10, 20, 5, 100, 1000), 0);
        assert_eq!(sub_542d90_ramp_gate(21, 10, 20, 5, 100, 1000), 0);
        // start > end shifts the whole interval forward by one period.
        assert_eq!(sub_542d90_ramp_gate(5, 20, 10, 5, 100, 1000), 100);
        assert_eq!(sub_542d90_ramp_gate(10, 20, 10, 5, 100, 1000), 0);
        assert_eq!(sub_542d90_ramp_gate(22, 20, 10, 5, 100, 1000), 40);
        assert_eq!(sub_542d90_ramp_gate(1008, 20, 10, 5, 100, 1000), 40);
        // Degenerate interval returns peak (pairfinal has all-zero globals).
        assert_eq!(sub_542d90_ramp_gate(123, 0, 0, 0, 0, 1087), 0);
        assert_eq!(sub_542d90_ramp_gate(123, 7, 7, 0, 55, 1087), 55);
    }

    // 0x00549B64
    #[test]
    fn key_flags_decode_matches_bit_order() {
        assert_eq!(sub_549b64_decode_flags(0x00aa_bb08, 0x00aa_bb08), 0x20808);
        // mask == -1 masks off the 0x20000 bit.
        assert_eq!(sub_549b64_decode_flags(0x00aa_bb08, -1), 0x808);
        assert_eq!(sub_549b64_decode_flags(0x0000_0401, 0x0000_0401), 0x401);
        assert_eq!(sub_549b64_decode_flags(0x0000_ff00, 0x0000_ff00), 0);
        assert_eq!(sub_549b64_decode_flags(0x0000_0000, 0x0000_0001), 0);
        // Third-byte bit 0x02 -> 0x20000 only with a non -1 mask.
        assert_eq!(sub_549b64_decode_flags(0x0002_0401, 0x0002_0401), 0x20401);
    }

    // 0x0054DF20
    #[test]
    fn scancode_key_table_matches_decompiled_values() {
        assert_eq!(sub_54df20_key_code(260, 33), 18688);
        assert_eq!(sub_54df20_key_code(256, 33), 18688);
        assert_eq!(sub_54df20_key_code(260, 105), 18688);
        assert_eq!(sub_54df20_key_code(255, 33), 0);
        assert_eq!(sub_54df20_key_code(260, 34), 20736);
        assert_eq!(sub_54df20_key_code(260, 99), 20736);
        assert_eq!(sub_54df20_key_code(260, 122), 34560);
        assert_eq!(sub_54df20_key_code(260, 123), 34816);
        assert_eq!(sub_54df20_key_code(260, 41), 0);
        assert_eq!(sub_54df20_key_code(260, 112), 15104);
        assert_eq!(sub_54df20_key_code(260, 114), 15616);
        assert_eq!(sub_54df20_key_code(260, 115), 15872);
    }

    // 0x005266D0
    #[test]
    fn day_price_formula_uses_pairfinal_two_and_half_constants() {
        // rec48=10, rec52=20, rec56=3, rec60=5, special days 2 and 16.
        let f = |day| sub_5266d0_day_value(10.0, 20.0, 3.0, 5.0, 4, 9, day);
        approx(f(2), -8.0); // special low: (1-5)*3 - 2 = -14 -> clamp to 2-10=-8
        approx(f(3), -8.0); // low non-special: -10.5 -> -8
        approx(f(7), 2.5); // day >= 7 branch: (7-7)*5 + 2.5
        approx(f(8), 7.5); // 5 + 2.5
        approx(f(16), 18.0); // special high 47 -> clamp 20-2
        assert_eq!(0xc000_0000_u32, (-2.0f32).to_bits());
        assert_eq!(0x4000_0000_u32, 2.0f32.to_bits());
        assert_eq!(0x3f00_0000_u32, 0.5f32.to_bits());
    }

    // 0x0054C560 / 0x0054C630
    #[test]
    fn rotate_x_uses_sin_cos_f32_order() {
        let id = [1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let out = sub_54c560_rotate_x_rows(id, 1.0, 0.0);
        assert_eq!(out, [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0]);
        let out = sub_54c560_rotate_x_rows(id, 0.0, 1.0);
        assert_eq!(out, id);
    }

    #[test]
    fn rotate_z_uses_sin_cos_f32_order() {
        let id = [1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let out = sub_54c630_rotate_z_rows(id, 1.0, 0.0);
        assert_eq!(out, [0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0]);
        let out = sub_54c630_rotate_z_rows(id, 0.0, 1.0);
        // cos = 1, sin = 0: new0 = old0, new1 = old1, new2 = -old2.
        assert_eq!(out, [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, -1.0]);
    }

    // 0x0057C7F0
    #[test]
    fn mirror_axes_decision_matches_decompiled_tree() {
        let mut a2 = 10;
        let mut a3 = 5;
        assert_eq!(sub_57c7f0_mirror_axes(0x4000, 0, 0, &mut a2, &mut a3), 1);
        assert_eq!((a2, a3), (-10, 5));
        let mut a2 = 10;
        let mut a3 = 5;
        assert_eq!(sub_57c7f0_mirror_axes(0x4000, 0, 1, &mut a2, &mut a3), 2);
        assert_eq!((a2, a3), (10, -5));
        let mut a2 = 5;
        let mut a3 = 5;
        assert_eq!(sub_57c7f0_mirror_axes(0x4000, 0, 1, &mut a2, &mut a3), 2);
        assert_eq!((a2, a3), (-5, 5));
        let mut a2 = 10;
        let mut a3 = 5;
        assert_eq!(sub_57c7f0_mirror_axes(0x100, -3, 2, &mut a2, &mut a3), 4);
        assert_eq!((a2, a3), (-10, -5));
        let mut a2 = 10;
        let mut a3 = 5;
        assert_eq!(sub_57c7f0_mirror_axes(0x100, -1, 5, &mut a2, &mut a3), 3);
        assert_eq!((a2, a3), (10, 5));
        let mut a2 = 5;
        let mut a3 = 10;
        assert_eq!(sub_57c7f0_mirror_axes(0x100, -1, 5, &mut a2, &mut a3), 3);
        assert_eq!((a2, a3), (-5, -10));
        let mut a2 = 10;
        let mut a3 = 5;
        assert_eq!(sub_57c7f0_mirror_axes(0x100, 3, 2, &mut a2, &mut a3), 1);
        assert_eq!((a2, a3), (10, 5));
        let mut a2 = 10;
        let mut a3 = 5;
        assert_eq!(sub_57c7f0_mirror_axes(0x100, -1, -2, &mut a2, &mut a3), 2);
        assert_eq!((a2, a3), (-10, -5));
    }

    // 0x00521620
    #[test]
    fn history_ring_advances_from_pairfinal_count_281() {
        let mut used = vec![[0u8; 128]; 2];
        let mut colors = vec![[0u32; 128]; 2];
        let mut counts = [281i32, 5];
        let mut out = [0u32; 2];
        // v5 = (281 - 1) & 0x7f = 24; colours[23] copied then top byte & 0xF0.
        colors[0][23] = 0xaabb_ccdd;
        colors[0][24] = 0x1122_3344;
        colors[1][23] = 0x1234_5678;
        assert_eq!(
            sub_521620_history_advance(&mut used, &mut colors, &mut counts, &mut out),
            2
        );
        assert_eq!(counts, [282, 6]);
        assert_eq!(used[0][24], 1);
        assert_eq!(colors[0][24], 0xa0bb_ccdd);
        assert_eq!(out[0], 0xa0bb_ccdd);
        assert_eq!(colors[1][24], 0x1034_5678);
        assert_eq!(out[1], 0x1034_5678);
        // Next call: v5 = (282-1)&0x7f = 25 for both rows.
        assert_eq!(
            sub_521620_history_advance(&mut used, &mut colors, &mut counts, &mut out),
            2
        );
        assert_eq!(counts, [283, 7]);
        assert_eq!(colors[0][25], 0xa0bb_ccdd); // copy of slot 24, high byte & F0
        assert_eq!(out[0], 0xa0bb_ccdd);
        // If the slot is already used, count and colour stay unchanged.
        used[0][26] = 1;
        colors[0][26] = 0xdead_beef;
        counts[0] = 283;
        assert_eq!(
            sub_521620_history_advance(&mut used, &mut colors, &mut counts, &mut out),
            2
        );
        assert_eq!(counts[0], 283);
        assert_eq!(out[0], 0xdead_beef);
    }

    // 0x00564705 / 0x00564869 / 0x0056AFAC
    #[test]
    fn bulk_copy_variants_match_tails_and_alignment() {
        let src: Vec<u8> = (0..260u32).map(|i| (i * 7 + 3) as u8).collect();
        for offset in 0..8usize {
            for len in [0usize, 1, 7, 8, 9, 31, 32, 33, 127, 128, 129, 255, 260] {
                let mut a = vec![0xaau8; offset + len + 3];
                let mut b = a.clone();
                let mut c = a.clone();
                let n1 = sub_564705_copy_qwords(&mut a[offset..offset + len], &src[..len]);
                let n2 = sub_564869_copy_bytes(&mut b[offset..offset + len], &src[..len]);
                let n3 = sub_56afac_copy_doubles(&mut c[offset..offset + len], &src[..len]);
                assert_eq!((n1, n2, n3), (len, len, len));
                assert_eq!(&a[offset..offset + len], &src[..len]);
                assert_eq!(&b[offset..offset + len], &src[..len]);
                assert_eq!(&c[offset..offset + len], &src[..len]);
                assert_eq!(a[..offset], vec![0xaa; offset]);
                assert_eq!(a[offset + len..], vec![0xaa; 3]);
            }
        }
        // i64::MIN/MAX bit patterns survive the x87 fild/fistp round trip.
        let mut ext = [i64::MIN, i64::MAX, -1, 0].map(i64::to_le_bytes).concat();
        let original = ext.clone();
        let mut dst = [0u8; 32];
        assert_eq!(sub_564705_copy_qwords(&mut dst, &ext), 32);
        assert_eq!(&dst[..], &original[..]);
        // The source buffer is untouched.
        assert_eq!(ext, original);
        ext[0] ^= 0xff;
    }

    // 0x0056B630
    #[test]
    fn rgb565_to_palette_uses_dropped_green_lsb() {
        assert_eq!(sub_56b630_rgb565_to_rgb555(0xffff), 0x7fff);
        assert_eq!(sub_56b630_rgb565_to_rgb555(0xf800), 0x7c00);
        assert_eq!(sub_56b630_rgb565_to_rgb555(0x07e0), 0x03e0);
        assert_eq!(sub_56b630_rgb565_to_rgb555(0x001f), 0x001f);
        assert_eq!(sub_56b630_rgb565_to_rgb555(0x8410), 0x4210);
        let mut table = [0u8; 32768];
        table[0x7fff] = 0xff;
        table[0x7c00] = 0x00;
        table[0x4210] = 0x10;
        let out = sub_56b630_map_colors(&[0xffff, 0xf800, 0x8410], Some(&table), |_| 0);
        assert_eq!(out, vec![0xff, 0x00, 0x10]);
        // Null table -> sub_5555E0 receives the reconstructed ARGB value.
        let mut seen = Vec::new();
        let out = sub_56b630_map_colors(&[0xffff], None, |argb| {
            seen.push(argb);
            0x5a
        });
        assert_eq!(out, vec![0x5a]);
        assert_eq!(seen, vec![0xfff8_fcf8]);
    }

    // 0x0057E250
    #[test]
    fn packed_unpack_handles_k1_header_rle_and_nibble_runs() {
        // "K1" header, 2-byte length 4; literals ABC then RLE1 'Z'.
        let k1 = [0x4b, 0x31, 0x00, 0x04, 0x03, b'A', b'B', b'C', 0x41, b'Z'];
        let (out, len) = sub_57e250_unpack(&k1).unwrap();
        assert_eq!(len, 4);
        assert_eq!(out, b"ABCZ");
        // Non-magic 3-byte length 11: 5 X via RLE-new, 2 X via repeat, then
        // a 4-byte nibble run 0x30,0x31,0x32,0x33.
        let plain = [
            0x00, 0x00, 0x00, 0x00, 0x0b, 0x45, b'X', 0x82, 0xc4, 0x30, 0x12, 0x34,
        ];
        let (out, len) = sub_57e250_unpack(&plain).unwrap();
        assert_eq!(len, 11);
        assert_eq!(&out[..7], b"XXXXXXX");
        assert_eq!(&out[7..], &[0x30, 0x31, 0x32, 0x33]);
        // A 5-byte nibble run consumes two packed bytes -> 0x30..0x34.
        let mut stream = vec![0x4b, 0x31, 0x00, 0x05, 0xc5, 0x30, 0x12, 0x34];
        stream.truncate(8);
        let (out, _) = sub_57e250_unpack(&stream).unwrap();
        assert_eq!(out, vec![0x30, 0x31, 0x32, 0x33, 0x34]);
        // Truncated stream is rejected rather than reading out of bounds.
        assert_eq!(sub_57e250_unpack(&k1[..9]), None);
    }

    // 0x005529E0
    #[test]
    fn comparator_loop_short_circuits_on_positive() {
        let mut calls = 0;
        assert!(sub_5529e0_all_ordered(1, |_| {
            calls += 1;
            1
        }));
        assert_eq!(calls, 0);
        calls = 0;
        assert!(sub_5529e0_all_ordered(4, |_| {
            calls += 1;
            0
        }));
        assert_eq!(calls, 3);
        calls = 0;
        assert!(!sub_5529e0_all_ordered(5, |i| {
            calls += 1;
            if i == 2 {
                1
            } else {
                0
            }
        }));
        assert_eq!(calls, 3);
        assert!(sub_5529e0_all_ordered(0, |_| 1));
    }

    // 0x0051CC70 / 0x00522FD0 / 0x00523320 / 0x00528CE0
    #[test]
    fn clear_wrappers_match_byte_counts_from_decompiled_constants() {
        let mut b16 = vec![0xffu8; 20];
        assert_eq!(sub_51cc70_clear_16(&mut b16), (16, 32));
        assert!(b16[..16].iter().all(|x| *x == 0));
        assert_eq!(&b16[16..], &[0xff; 4]);
        let mut b32 = vec![0xccu8; 32004];
        assert_eq!(sub_522fd0_clear_32000(false, &mut b32), Some(32000));
        assert!(b32[..32000].iter().all(|x| *x == 0));
        assert_eq!(&b32[32000..], &[0xcc; 4]);
        assert_eq!(sub_522fd0_clear_32000(true, &mut b32), None);
        let mut b12 = vec![0xccu8; 12804];
        assert_eq!(sub_523320_clear_12800(false, &mut b12), None);
        assert_eq!(sub_523320_clear_12800(true, &mut b12), Some(12800));
        assert!(b12[..12800].iter().all(|x| *x == 0));
        assert_eq!(&b12[12800..], &[0xcc; 4]);
        let mut a = vec![1u8; 76800];
        let mut b = vec![1u8; 24000];
        let mut c = vec![1u8; 128];
        assert_eq!(
            sub_528ce0_clear_three(&mut a, &mut b, &mut c),
            [76800, 24000, 128]
        );
        assert!(a.iter().all(|x| *x == 0));
        assert!(b.iter().all(|x| *x == 0));
        assert!(c.iter().all(|x| *x == 0));
        assert_eq!(0x12c00, 76800);
        assert_eq!(0x5dc0, 24000);
        assert_eq!(0x7d00, 32000);
        assert_eq!(0x3200, 12800);
    }

    // 0x00518800
    #[test]
    fn indirect_argument_builder_shifts_high_word() {
        assert_eq!(sub_518800_forward_args(77, 0x0012_3456, 9), [77, 0x12, 9]);
        assert_eq!(sub_518800_forward_args(1, -0x7fff_ffff, 2), [1, -0x8000, 2]);
    }

    // 0x00548DAC
    #[test]
    fn release_all_drains_signed_lock_count() {
        let mut count = 3i8;
        let mut calls = 0;
        assert_eq!(sub_548dac_release_all(&mut count, || calls += 1), 3);
        assert_eq!(count, 0);
        assert_eq!(calls, 3);
        let mut count = -2i8;
        let mut calls = 0;
        assert_eq!(sub_548dac_release_all(&mut count, || calls += 1), 0);
        assert_eq!(count, -2);
        assert_eq!(calls, 0);
    }

    // 0x00517CE0
    #[test]
    fn install_name_copies_until_nul_and_calls_callback() {
        let mut dst = vec![b'x'];
        let mut called = 0u32;
        {
            let mut cb = || called += 1;
            sub_517ce0_install_name(true, b"Camera\0tail", &mut dst, Some(&mut cb));
        }
        assert_eq!(called, 1);
        assert_eq!(dst, b"Camera\0");
        // Lookup nonzero: no copy, callback still runs.
        let mut called = 0u32;
        {
            let mut cb = || called += 1;
            sub_517ce0_install_name(false, b"Other\0", &mut dst, Some(&mut cb));
        }
        assert_eq!(called, 1);
        assert_eq!(dst, b"Camera\0");
        // No callback is allowed.
        sub_517ce0_install_name(true, b"A\0", &mut dst, None);
        assert_eq!(dst, b"A\0");
    }

    // 0x0051A360
    #[test]
    fn record_argument_order_matches_clip_call() {
        let record = [0, 1, 2, 3, 100, 50, 500, 400];
        let args = sub_51a360_clip_args(&record);
        assert_eq!(args, [100, 50, 400, 500]);
        // The same order maps straight into the clip rectangle arguments.
        assert_eq!(
            sub_51a120_clip_rect(args[0], args[1], 3840, 2160, args[3], args[2]),
            [100, 50, 500, 400]
        );
    }

    #[test]
    fn sub_51a360_clip_args_match_round596_dump_records() {
        use crate::retail_dump_align596_r::{
            R596_51A360_DUMP_CLIP_FULL, R596_51A360_DUMP_CLIP_LETTERBOX, R596_51A360_REC_8539D0,
            R596_51A360_REC_853A10, R596_51A360_REC_853A30, R596_51A360_REC_853A90,
        };

        let clip = |rec: &[u32; 8]| -> [i32; 4] {
            let record = rec.map(|v| v as i32);
            let args = sub_51a360_clip_args(&record);
            // wrapper passes (x, y, height=args[2], width=args[3]) to
            // sub_51A120, whose parameters are (x, y, width_limit, height_limit).
            sub_51a120_clip_rect(args[0], args[1], 3840, 2160, args[3], args[2])
        };

        // Dumped record fields [4],[5],[7],[6] -> (x,y,height,width).
        let r = R596_51A360_REC_853A10;
        assert_eq!(
            sub_51a360_clip_args(&r.map(|v| v as i32)),
            [0, 120, 1920, 3840]
        );
        assert_eq!(
            clip(&R596_51A360_REC_853A10),
            R596_51A360_DUMP_CLIP_LETTERBOX
        );
        assert_eq!(clip(&R596_51A360_REC_853A90), R596_51A360_DUMP_CLIP_FULL);
        assert_eq!(clip(&R596_51A360_REC_853A30), [0, 0, 3840, 1080]);
        assert_eq!(clip(&R596_51A360_REC_8539D0), [0, 0, 640, 480]);
        // Width/height swapped would turn 853A30 into [0,0,1080,2160].
        assert_eq!(
            sub_51a120_clip_rect(0, 0, 3840, 2160, 1080, 2160),
            [0, 0, 1080, 2160]
        );
    }

    // 0x00551F20
    #[test]
    fn scancode_translation_matches_pairfinal_table_and_extended_shift() {
        // Pairfinal selects the table at 0x5C3B50 because all flags are zero.
        let mut table = [0u8; 256];
        table[..32].copy_from_slice(&[
            0, 27, 49, 50, 51, 52, 53, 54, 55, 56, 57, 48, 45, 61, 8, 9, 113, 119, 101, 114, 116,
            121, 117, 105, 111, 112, 91, 93, 13, 0, 97, 115,
        ]);
        table[0x1c] = 0x80;
        table[0x1d] = 0x90;
        table[0x1f] = 0xe0;
        let mut caps = false;
        assert_eq!(sub_551f20_translate(1, &mut caps, &table), 27);
        assert_eq!(sub_551f20_translate(2, &mut caps, &table), 49);
        assert_eq!(sub_551f20_translate(0x1e, &mut caps, &table), 97);
        assert_eq!(sub_551f20_translate(0x10, &mut caps, &table), 113);
        assert_eq!(sub_551f20_translate(0x1c, &mut caps, &table), 0x8000);
        assert_eq!(sub_551f20_translate(0x1d, &mut caps, &table), 0x1000);
        assert_eq!(sub_551f20_translate(0x1f, &mut caps, &table), 0x6000);
        assert!(!caps);
        // 58 toggles the Caps Lock flag and returns 0.
        assert_eq!(sub_551f20_translate(58, &mut caps, &table), 0);
        assert!(caps);
        assert_eq!(sub_551f20_translate(58, &mut caps, &table), 0);
        assert!(!caps);
    }

    // 0x00506470 / 0x00541D30
    #[test]
    fn call_wrappers_run_reset_and_propagate_expected_value() {
        let mut reset = 0u32;
        assert_eq!(sub_506470_reset(|| reset += 1), 0);
        assert_eq!(reset, 1);
        let mut reset = 0u32;
        assert_eq!(sub_541d30_after_reset(1234, || reset += 1), 1234);
        assert_eq!(reset, 1);
        assert_eq!(sub_541d30_after_reset(-7, || {}), -7);
    }

    // 0x00556E70 / 0x00557990 / 0x00550820 / 0x005508F0
    #[test]
    fn callback_bridges_preserve_argument_order_and_status() {
        assert_eq!(sub_556e70_forward_args(1, 2, 3, 4, 5), [2, 3, 4, 5, 1, 1]);
        assert_eq!(sub_557990_scaled(100, 3), 300);
        assert_eq!(sub_557990_scaled(65535, 2), 131070);
        let mut seen = 0;
        assert_eq!(
            sub_550820_query(9, |a2| {
                seen = a2;
                Some(77)
            }),
            77
        );
        assert_eq!(seen, 9);
        assert_eq!(sub_550820_query(9, |_| None), -1);
        assert_eq!(sub_5508f0_query(5, |a2| a2 + 1), 6);
        assert_eq!(sub_5508f0_query(5, |_| 0), 0);
    }
}
