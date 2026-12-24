//! Retail alignment batch 250 (`p2-r91`).
//!
//! Every function in this module was selected from the inventory's untouched
//! set after excluding every name that already appears in the first column of
//! `docs/FUNCTION_ALIGNMENT.md`, in an earlier ledger snippet, or as a Rust
//! `fn`.  The bodies were read from `re/decompiled/all`; the retail addresses
//! are recorded on each item below.
//!
//! Pure numeric ports carry fixed-point/bit-exact assertions.  Control-flow
//! ports whose decompiled bodies call engine subsystems take those calls as
//! closures and only claim `partial` in the ledger.

fn round_shift16(value: i64) -> i32 {
    ((value + 0x8000) >> 16) as i32
}

fn round_mul_fixed(value: i32, multiplier: i32) -> i32 {
    round_shift16(value as i64 * multiplier as i64)
}

// ---------------------------------------------------------------------------
// sub_454100 (0x00454100): affine transform, reciprocal-Z projection and the
// 3D clip flag byte.  flt_5B0950/flt_5B0954 are the real projection scales
// 1446.825927734375 / -1446.825927734375 in the pairfinal dump (not 1.0); the
// viewport offsets and bounds live in dword_680F68..dword_680F94 and are
// passed in explicitly here.
// ---------------------------------------------------------------------------

/// `flt_5B0950` @ 0x005B0950: horizontal projection scale (bits `0x44B4DA6E`,
/// 1446.825927734375), read by `sub_454100` lines 49/92.
const SUB454100_PROJ_H: f32 = f32::from_bits(0x44B4_DA6E);
/// `flt_5B0954` @ 0x005B0954: vertical projection scale (bits `0xC4B4DA6E`,
/// -1446.825927734375), read by `sub_454100` lines 50/93.
const SUB454100_PROJ_V: f32 = f32::from_bits(0xC4B4_DA6E);

/// Projected output written by `sub_454100`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sub454100Vertex {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub rhw: f32,
    /// Bits 0/1 = left/right, 2/3 = bottom/top, 4 = outside the depth range.
    pub flags: u8,
}

/// Viewport window used by `sub_454100` (`dword_680F68..0x680F94`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sub454100Clip {
    pub x_min: f32,
    pub x_max: f32,
    pub y_min: f32,
    pub y_max: f32,
    pub z_max: f32,
}

/// Port of `sub_454100` (`0x00454100`).
///
/// `points[i]` is transformed with the row-major 3x3 matrix in `matrix` plus
/// `translation`, divided by Z, scaled by `flt_5B0950/flt_5B0954`
/// (`SUB454100_PROJ_H` / `SUB454100_PROJ_V`), shifted by `offsets` (the two
/// `flt_680F98/flt_680F9C` globals), and classified against `clip`.
pub fn sub_454100_transform(
    points: &[[f32; 3]],
    translation: [f32; 3],
    matrix: &[f32; 9],
    clip: Sub454100Clip,
    offsets: [f32; 2],
    out: &mut [Sub454100Vertex],
) -> usize {
    let count = points.len().min(out.len());
    for (i, p) in points[..count].iter().enumerate() {
        let x = (p[0] as f64 * matrix[0] as f64
            + p[1] as f64 * matrix[3] as f64
            + p[2] as f64 * matrix[6] as f64
            + translation[0] as f64) as f32;
        let y = (p[0] as f64 * matrix[1] as f64
            + p[1] as f64 * matrix[4] as f64
            + p[2] as f64 * matrix[7] as f64
            + translation[1] as f64) as f32;
        let mut z = (p[0] as f64 * matrix[2] as f64
            + p[1] as f64 * matrix[5] as f64
            + p[2] as f64 * matrix[8] as f64
            + translation[2] as f64) as f32;
        if z.to_bits() == 0x3F80_0000 {
            // 1065353216 (1.0f) is replaced by 931135616.
            z = f32::from_bits(931_135_616);
        }
        let rhw = 1.0f32 / z;
        let sx = SUB454100_PROJ_H * rhw * x + offsets[0];
        let sy = SUB454100_PROJ_V * rhw * y + offsets[1];

        let mut flags = 0u8;
        if rhw < 0.0 || rhw >= clip.z_max {
            flags = 16;
        } else {
            if sy < 0.0 || sy < clip.y_min {
                flags = 8;
            } else if sy > clip.y_max {
                flags = 4;
            }
            if sx < 0.0 || sx < clip.x_min {
                flags |= 1;
            } else if sx > clip.x_max {
                flags |= 2;
            }
        }
        out[i] = Sub454100Vertex {
            x: sx,
            y: sy,
            z,
            rhw,
            flags,
        };
    }
    count
}

// ---------------------------------------------------------------------------
// sub_4F4D90 (0x004F4D90): build eight camera-space corner points from the
// packed 128-byte descriptor.  Field 32 is compared as raw i32 against
// 0x3F4CCCCD.  The eight destination slots start at float index 91.
// ---------------------------------------------------------------------------

/// Port of `sub_4F4D90` (`0x004F4D90`).
///
/// Modifies `data[91..103]` in place: four pairs of corner points built from
/// the centre `A` and the two scaled axes `B = data[88..91]*data[38]`,
/// `C = data[82..85]*data[36]`.
pub fn sub_4f4d90_frustum_corners(data: &mut [f32; 104]) {
    let b_scale = data[38];
    let b = [data[88] * b_scale, data[89] * b_scale, data[90] * b_scale];
    let c_scale = data[36];
    let c = [data[82] * c_scale, data[83] * c_scale, data[84] * c_scale];
    let a = if data[32].to_bits() <= 0x3F4C_CCCD {
        [data[2], data[54], data[4]]
    } else {
        let s = -data[37] - data[55];
        [
            data[2] + data[44] * s,
            data[3] + data[45] * s,
            data[4] + data[46] * s,
        ]
    };
    let plus = [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
    let minus = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    for k in 0..3 {
        data[91 + k] = plus[k] - c[k];
        data[94 + k] = plus[k] + c[k];
        data[97 + k] = minus[k] - c[k];
        data[100 + k] = minus[k] + c[k];
    }
}

// Square-root reciprocal table used by the 16.16 fixed-point helper in
// `sub_5069C0`: dword_5C5E3C (base) and off_5C5DB8 (multiplier).
const SUB5069C0_SQRT_BASE: [u32; 32] = [
    152, 215, 304, 430, 608, 860, 1217, 1721, 2433, 3441, 4867, 6883, 9734, 13765, 19467, 27531,
    38934, 55061, 77868, 110122, 155736, 220244, 311472, 440488, 622945, 880977, 1245890, 1761954,
    2491779, 3523908, 4983558, 7047816,
];
const SUB5069C0_SQRT_MUL: [u32; 32] = [
    6949350, 4913933, 3474675, 2456966, 1737338, 1228483, 868669, 614242, 434334, 307121, 217167,
    153560, 108584, 76780, 54292, 38390, 27146, 19195, 13573, 9598, 6786, 4799, 3393, 2399, 1697,
    1200, 848, 600, 424, 300, 212, 150,
];

fn sub_5069c0_isqrt(value: u32) -> u32 {
    if value == 0 {
        return 0;
    }
    let bit = 31 - value.leading_zeros();
    SUB5069C0_SQRT_BASE[bit as usize]
        .wrapping_add((SUB5069C0_SQRT_MUL[bit as usize] as u64 * value as u64 >> 16) as u32)
}

fn sub_5069c0_qmul(scale: u32, delta: i32) -> i32 {
    let product = scale as i32 as i64 * delta as i64;
    round_shift16(product)
}

/// Port of `sub_5069C0` (`0x005069C0`).
///
/// Converts a symmetric 3x3 Q16.16 matrix (`a1`, 9 dwords) into the 2-bit
/// signed fixed-point quadruple written to `a2` (4 `i16`s).  The largest
/// diagonal element selects the branch when the trace is not positive.
pub fn sub_5069c0_symmetric_matrix_to_quad(a1: &[i32; 9], a2: &mut [i16; 4]) -> i32 {
    let trace = a1[0].wrapping_add(a1[4]).wrapping_add(a1[8]);
    let mut out = [0i32; 4];
    if trace > 0 {
        let sqrt = sub_5069c0_isqrt(trace.wrapping_add(0x10000) as u32);
        let scale = if sqrt != 0 { 0x8000_0000u32 / sqrt } else { 0 };
        out[0] = sub_5069c0_qmul(scale, a1[5].wrapping_sub(a1[7]));
        out[1] = sub_5069c0_qmul(scale, a1[6].wrapping_sub(a1[2]));
        out[2] = sub_5069c0_qmul(scale, a1[1].wrapping_sub(a1[3]));
        out[3] = (sqrt >> 1) as i32;
    } else {
        let mut major = 0usize;
        if a1[4] > a1[0] {
            major = 1;
        }
        if a1[8] > a1[major * 3 + major] {
            major = 2;
        }
        const NEXT: [usize; 3] = [1, 2, 0];
        let first = NEXT[major];
        let second = NEXT[first];
        let diag = |k: usize| a1[k * 3 + k];
        let value = diag(major)
            .wrapping_sub(diag(first))
            .wrapping_sub(diag(second))
            .wrapping_add(0x10000);
        let sqrt = sub_5069c0_isqrt(value as u32);
        out[major] = (sqrt >> 1) as i32;
        let scale = if sqrt != 0 { 0x8000_0000u32 / sqrt } else { 0 };
        let m = |r: usize, c: usize| a1[r * 3 + c];
        out[3] = sub_5069c0_qmul(scale, m(first, second).wrapping_sub(m(second, first)));
        out[first] = sub_5069c0_qmul(scale, m(major, first).wrapping_add(m(first, major)));
        out[second] = sub_5069c0_qmul(scale, m(major, second).wrapping_add(m(second, major)));
    }
    let return_value = out[3] >> 2;
    for (slot, value) in a2.iter_mut().zip(out.iter()) {
        *slot = (*value >> 2) as i16;
    }
    return_value
}

// ---------------------------------------------------------------------------
// sub_52B7C0 (0x0052B7C0): advance the per-racer stage timer/cost budget.
// Field offsets are 540/544/560/568+4i/636+4i/668/688/700.
// ---------------------------------------------------------------------------

/// Globals read by `sub_52B7C0`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub52b7c0Globals {
    /// dword_65A9D0
    pub clock: i32,
    /// dword_853B64
    pub now: i32,
    /// dword_7C4BF4
    pub mode: i32,
    /// dword_7C4CAC
    pub cap_limit: i32,
    /// dword_5B2C48 (LCG multiplier)
    pub lcg_mul: i32,
}

/// Mutable state touched by `sub_52B7C0`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub52b7c0State {
    /// offset 540
    pub total: i32,
    /// offset 544
    pub deadline: i32,
    /// offset 560
    pub base: i32,
    /// offset 568 + 4*i
    pub stage_costs: Vec<i32>,
    /// offset 636 + 4*i (floats stored in the original)
    pub stage_times: Vec<f32>,
    /// offset 668
    pub max_time: f32,
    /// offset 688
    pub cap: i32,
    /// offset 700
    pub saved_total: i32,
    /// dword_5B2C44
    pub lcg_state: i32,
    /// dword_689DBC
    pub previous_product: i32,
}

/// Port of `sub_52B7C0` (`0x0052B7C0`).
pub fn sub_52b7c0_advance(state: &mut Sub52b7c0State, globals: Sub52b7c0Globals) {
    let n = state.stage_costs.len().min(state.stage_times.len());
    let n_i32 = n as i32;
    let v11 = if state.total > 0 && globals.now < state.deadline {
        globals
            .clock
            .wrapping_mul(state.deadline.wrapping_sub(globals.now))
            .wrapping_mul(n_i32)
            / state.total
    } else {
        2_764_800
    };
    state.base = v11;
    let mut remaining = v11;
    let mut zero_count = 0i32;
    for cost in &state.stage_costs[..n] {
        remaining = remaining.wrapping_sub(*cost);
        if *cost == 0 {
            zero_count += 1;
        }
    }
    if zero_count != 0 && remaining > 0 {
        let share = remaining / zero_count;
        let bonus_unit = remaining / (20 * zero_count);
        for i in 0..n {
            if state.stage_costs[i] == 0 {
                let product = globals.lcg_mul.wrapping_mul(state.lcg_state);
                let masked = (product as u32) & 0x00FF_FF00;
                state.lcg_state = (product as u32 & 0xFFFF) as i32;
                state.previous_product = product;
                let bonus = (((masked >> 8) as u64 * bonus_unit as u64) >> 16) as i32;
                state.base = state.base.wrapping_add(bonus);
                state.stage_costs[i] = share.wrapping_add(bonus);
            }
        }
    } else {
        // The original also refreshes the saved LCG product inside the loop
        // only; outside it dword_689DBC keeps its previous value.
    }

    let factor = globals.clock as f64 * 6.0;
    state.max_time = match state.stage_times.first() {
        Some(value) => *value,
        None => 0.0,
    };
    for j in 0..n {
        if state.stage_times[j].to_bits() & 0x7FFF_FFFF == 0 && state.stage_costs[j] != 0 {
            state.stage_times[j] = (factor * 64.0 / state.stage_costs[j] as f64) as f32;
        }
        if (state.max_time as f64) < state.stage_times[j] as f64 {
            state.max_time = state.stage_times[j];
        }
    }
    if globals.mode == 3 {
        let extra =
            (zero_count as i64 * state.cap as i64 / (n_i32 as i64 + 1 - zero_count as i64)) as i32;
        for _ in 0..extra.max(0) {
            let product = globals.lcg_mul.wrapping_mul(state.lcg_state);
            let bonus = (3 * (((product as u32) & 0x00FF_FF00) >> 8)) >> 16;
            state.lcg_state = (product as u32 & 0xFFFF) as i32;
            state.previous_product = product;
            if bonus == 0 && globals.cap_limit - 1 > state.cap {
                state.cap += 1;
            }
        }
        state.saved_total = state.base;
    }
    if zero_count == 0 || remaining <= 0 {
        // nothing else; kept for symmetry with the decompiled guard
    }
}

// The 257-entry quarter-sine table at dword_5C6884 (Q16 sine of i*pi/512).
const SUB560350_SINE_Q16: [i32; 257] = [
    0, 402, 804, 1206, 1608, 2010, 2412, 2814, 3215, 3617, 4018, 4420, 4821, 5222, 5622, 6023,
    6423, 6823, 7223, 7623, 8022, 8421, 8819, 9218, 9616, 10013, 10410, 10807, 11204, 11600, 11995,
    12390, 12785, 13179, 13573, 13966, 14359, 14751, 15142, 15533, 15923, 16313, 16702, 17091,
    17479, 17866, 18253, 18638, 19024, 19408, 19792, 20175, 20557, 20938, 21319, 21699, 22078,
    22456, 22833, 23210, 23586, 23960, 24334, 24707, 25079, 25450, 25820, 26189, 26557, 26925,
    27291, 27656, 28020, 28383, 28745, 29105, 29465, 29824, 30181, 30538, 30893, 31247, 31600,
    31952, 32302, 32651, 32999, 33346, 33692, 34036, 34379, 34721, 35061, 35400, 35738, 36074,
    36409, 36743, 37075, 37406, 37736, 38064, 38390, 38716, 39039, 39361, 39682, 40002, 40319,
    40636, 40950, 41263, 41575, 41885, 42194, 42501, 42806, 43110, 43412, 43712, 44011, 44308,
    44603, 44897, 45189, 45480, 45768, 46055, 46340, 46624, 46906, 47186, 47464, 47740, 48015,
    48288, 48558, 48828, 49095, 49360, 49624, 49886, 50145, 50403, 50659, 50914, 51166, 51416,
    51665, 51911, 52155, 52398, 52639, 52877, 53114, 53348, 53581, 53811, 54040, 54266, 54491,
    54713, 54933, 55152, 55368, 55582, 55794, 56004, 56212, 56417, 56621, 56822, 57022, 57219,
    57414, 57606, 57797, 57986, 58172, 58356, 58538, 58718, 58895, 59070, 59243, 59414, 59583,
    59749, 59913, 60075, 60235, 60392, 60547, 60700, 60850, 60998, 61144, 61288, 61429, 61568,
    61705, 61839, 61971, 62100, 62228, 62353, 62475, 62596, 62714, 62829, 62942, 63053, 63162,
    63268, 63371, 63473, 63571, 63668, 63762, 63854, 63943, 64030, 64114, 64197, 64276, 64353,
    64428, 64501, 64571, 64638, 64703, 64766, 64826, 64884, 64939, 64992, 65043, 65091, 65136,
    65179, 65220, 65258, 65294, 65327, 65358, 65386, 65412, 65436, 65457, 65475, 65491, 65505,
    65516, 65524, 65531, 65534, 65536,
];

fn sub_560350_quadrant_lookup(angle: i32) -> i32 {
    let low = (angle & 0xFF) as usize;
    let bit8 = (angle >> 8) & 1 != 0;
    let bit9 = (angle >> 9) & 1 != 0;
    let index = if bit8 { 256 - low } else { low };
    let value = SUB560350_SINE_Q16[index];
    if bit9 {
        -value
    } else {
        value
    }
}

/// Globals written by `sub_560350` (`0x00560350`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sub560350Globals {
    pub f0: i32,
    pub d0: i32,
    pub d4: i32,
    pub d8: i32,
    pub c8: i32,
    pub cc: i32,
    pub dc: i32,
    pub e0: i32,
    pub e4: i32,
    pub f4: i32,
}

/// Port of `sub_560350` (`0x00560350`): reconstruct screen-space rotation
/// coefficients from two 10-bit turn angles.  When `a2 == 0` the fallback
/// `sub_54AF00(negative_product, a3/2)` is invoked through `fallback`.
pub fn sub_560350_set_angles<F>(
    g: &mut Sub560350Globals,
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    fallback: F,
) -> i32
where
    F: FnOnce(i32, i32) -> i32,
{
    g.f0 = a2;
    let half_w = a4 >> 1;
    let half_h = a3 >> 1;
    g.d8 = half_w + g.d0;
    g.c8 = half_w;
    g.cc = half_h;
    g.dc = half_h + g.d4;
    g.f0 = a2;
    let cos1 = sub_560350_quadrant_lookup(a1 + 0x100);
    let sin1 = sub_560350_quadrant_lookup(a1);
    let v8 = (cos1 as i64 * half_w as i64) as i32;
    let v10 = if sin1 != 0 {
        (v8 as i64 / sin1 as i64) as i32
    } else {
        0
    };
    g.e0 = v10;
    if a2 != 0 {
        let cos2 = sub_560350_quadrant_lookup(a2 + 0x100);
        let sin2 = sub_560350_quadrant_lookup(a2);
        let v13 = cos2.wrapping_mul(g.cc);
        g.e4 = if sin2 != 0 {
            (-(v13 as i64) / sin2 as i64) as i32
        } else {
            0
        };
        return g.e4;
    }
    let product = round_shift16(v10 as i64 * g.f4 as i64);
    g.e4 = -product;
    let result = fallback(-product, g.cc);
    g.f0 = result;
    result
}

// ---------------------------------------------------------------------------
// sub_438250 (0x00438250): steering/curve interpolation tables.  The large
// multiply/round sequences are all (x * c + 0x8000) >> 16 of a signed 64-bit
// product.  Records are 80-byte blocks (20 dwords) with integer inputs in
// slots 0/1/2/6/7 and float outputs in slots 3/4/5/8/9.
// ---------------------------------------------------------------------------

const SUB438250_TABLE_A: [i32; 3] = [0xC000, 0x68F5, 0x4CCC];
const SUB438250_TABLE_B: [i32; 3] = [0x10000, 0x8CCC, 0x6666];

/// The six scalar globals updated by `sub_438250`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub438250Scalars {
    pub c8: i32,
    pub d8: i32,
    pub adc: i32,
    pub a78: i32,
    pub a88: i32,
    pub a8c: i32,
}

/// Port of `sub_438250` (`0x00438250`).
///
/// `frame_index` is `dword_7C3D3C`, `mode` is `dword_7C4BEC` and
/// `variant_nonzero` selects the A/B coefficient table (`dword_7C4CF8`).
/// `records` holds 10-dword records in the original 80-byte layout.
pub fn sub_438250_update(
    frame_index: i32,
    mode: i32,
    variant_nonzero: bool,
    records: &mut [[u32; 10]],
    scalars: &mut Sub438250Scalars,
) {
    let raw = (frame_index - 1).max(0) as usize;
    let table = if variant_nonzero {
        &SUB438250_TABLE_A
    } else {
        &SUB438250_TABLE_B
    };
    let x = table[raw.min(table.len() - 1)];
    if mode == 1 {
        scalars.c8 = round_mul_fixed(x, 0x1B8_0000);
        scalars.a78 = scalars.c8;
        scalars.d8 = round_mul_fixed(x, 0x3C0_000);
        scalars.a88 = scalars.d8;
        scalars.adc = round_mul_fixed(x, 0x5C0_000);
        scalars.a8c = scalars.adc;
    } else {
        scalars.a78 = round_mul_fixed(x, 0x1F4_0000);
        scalars.a88 = round_mul_fixed(x, 0x6E0_000);
        scalars.a8c = round_mul_fixed(x, 0x960_000);
    }
    if frame_index == 0 {
        scalars.a8c = scalars.a78;
        scalars.a88 = scalars.a78;
        if mode == 1 {
            scalars.adc = scalars.c8;
            scalars.d8 = scalars.c8;
        }
    }
    const INV_65536: f64 = 1.0 / 65536.0;
    for record in records.iter_mut() {
        record[3] = ((record[0] as i32 as f64 * INV_65536) as f32).to_bits();
        record[4] = ((record[1] as i32 as f64 * INV_65536) as f32).to_bits();
        record[5] = ((record[2] as i32 as f64 * INV_65536) as f32).to_bits();
        record[8] = ((record[6] as i32 as f64 * INV_65536) as f32).to_bits();
        record[9] = ((record[7] as i32 as f64 * INV_65536) as f32).to_bits();
    }
}

// ---------------------------------------------------------------------------
// sub_449160 (0x00449160): per-racer timer/state tick.  The two direct
// exits call sub_448E60(a1); that call is the `reset` closure.
// ---------------------------------------------------------------------------

/// Mutable fields read/written by `sub_449160` (byte offsets in comments).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub449160State {
    /// +2304
    pub countdown: i32,
    /// +312 pointer presence
    pub obj312_present: bool,
    /// byte at *(pointer+316)+8
    pub obj316_byte8: u8,
    /// +128 float threshold
    pub field128: f32,
    /// +504
    pub flags504: u8,
    /// +220 float threshold
    pub field220: f32,
    /// +420 word
    pub word420: u16,
    /// +88/+92/+96 floats
    pub velocity: [f32; 3],
    /// +24 float
    pub field24: f32,
    /// +412 float
    pub field412: f32,
    /// +1100 byte
    pub field1100: u8,
    /// +505
    pub flags505: u8,
    /// +2048
    pub field2048: i32,
    /// +1448
    pub flags1448: u8,
    /// +472
    pub field472: i32,
}

/// Constants read from dword_676120 / dword_676124 / dword_7C4CCC.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub449160Config {
    pub dword_676120: i32,
    pub dword_676124: i32,
    pub dword_7c4ccc: i32,
}

/// Port of `sub_449160` (`0x00449160`).
///
/// Returns `Some(reset_result)` when the decompiled body tail-calls
/// `sub_448E60`; otherwise returns `None` (the original returns the racer
/// pointer in those paths).
pub fn sub_449160_tick<R>(
    state: &mut Sub449160State,
    cfg: Sub449160Config,
    mut reset: R,
) -> Option<i32>
where
    R: FnMut(&mut Sub449160State) -> i32,
{
    if state.countdown > 0 {
        let piece = if state.obj312_present {
            state.obj316_byte8
        } else {
            1
        };
        if state.field128 < 0.1f32 || (state.flags504 & 4) == 0 {
            state.countdown -= 1;
        }
        if !state.obj312_present || (piece & 0x1F) == 0 || (piece & 0x1F) == 0x0E {
            state.countdown -= 2;
        }
        if state.field220 < 5.0f32 && state.word420 == 0 && state.field128 < 0.5f32 {
            state.velocity[0] = state.velocity[0] - state.velocity[0] * 0.015625f32;
            state.velocity[1] = state.velocity[1] - state.velocity[1] * 0.015625f32;
            state.velocity[2] = state.velocity[2] - state.velocity[2] * 0.015625f32;
        }
        if state.field24.abs() + state.field412 < 1.0f32 && state.word420 == 0 {
            state.countdown -= 8;
        }
        if (state.flags504 & 4) != 0 && state.field1100 > 0xC8 && state.field128 < 0.1f32 {
            state.countdown -= 1;
        }
        if (state.flags505 & 2) != 0 && state.field2048 == 1 {
            state.countdown = 0;
        } else if state.countdown > 0 {
            return sub_449160_tail(state, cfg);
        }
        state.countdown = 0;
        if (state.flags504 & 0x10) == 0 {
            if (state.flags504 & 2) == 0 {
                return Some(reset(state));
            }
            if (state.flags1448 & 1) == 0 {
                return Some(reset(state));
            }
            return None;
        }
    }
    sub_449160_tail(state, cfg)
}

fn sub_449160_tail(state: &mut Sub449160State, cfg: Sub449160Config) -> Option<i32> {
    if state.field128 >= 0.75f32 && state.field472 != 0 && state.field472 != 14 {
        if state.word420 == 0 && state.field128 > 0.9f32 {
            state.countdown = 0;
        }
    } else if state.countdown <= 0 {
        state.countdown = cfg.dword_676120;
        if (state.flags504 & 4) != 0 && cfg.dword_7c4ccc != 0 {
            state.countdown = cfg.dword_676124;
        }
    }
    None
}

// ---------------------------------------------------------------------------
// sub_4395F0 (0x004395F0): copy a road/VROAD frame into nine floats plus a
// three-dword key, optionally deriving the first three floats via sub_547030.
// ---------------------------------------------------------------------------

/// State read by `sub_4395F0`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub4395f0Input {
    pub field64: u32,
    pub field76: u32,
    pub field36_56: [f32; 6],
    pub triplet: [u32; 3],
}

/// Port of `sub_4395F0` (`0x004395F0`).
pub fn sub_4395f0_pack_road_frame<F>(
    input: &Sub4395f0Input,
    road_row: &[f32; 21],
    rotate: F,
) -> ([f32; 9], [u32; 3])
where
    F: FnOnce([f32; 3]) -> [f32; 3],
{
    let mut out = [0.0f32; 9];
    let triplet;
    if input.field64 == 0 || input.field76 != 0 {
        out[0] = road_row[9];
        out[1] = road_row[10];
        out[2] = road_row[11];
        for i in 0..6 {
            out[3 + i] = road_row[3 + i];
        }
        triplet = [
            road_row[0].to_bits(),
            road_row[1].to_bits(),
            road_row[2].to_bits(),
        ];
    } else {
        for i in 0..6 {
            out[3 + i] = input.field36_56[i];
        }
        let rotated = rotate([out[6], out[7], out[8]]);
        out[0..3].copy_from_slice(&rotated);
        triplet = input.triplet;
    }
    (out, triplet)
}

// ---------------------------------------------------------------------------
// sub_418740 (0x00418740): pitch impulse from the current road row, LCG
// cosine table lookup, then sub_418630/sub_419780 callbacks.
// ---------------------------------------------------------------------------

/// Globals updated/read by `sub_418740`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub418740Rng {
    /// dword_689DBC
    pub previous_product: i32,
    /// dword_5B2C44
    pub state: i32,
}

/// Racer fields used by `sub_418740`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sub418740State {
    pub flags_1449: u8,
    pub mode_flag: i32,
    pub speed_flag: i32,
    pub field2056: f32,
    pub field1504: f32,
    pub field2052: f32,
    pub field2080: f32,
    pub field2084: f32,
}

/// The two road-row fields used by `sub_418740` (84-byte VRoad stride).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sub418740RoadRow {
    pub f56: f32,
    pub f60: f32,
    pub i68: i32,
    pub i72: i32,
}

/// Port of `sub_418740` (`0x00418740`).
#[allow(clippy::too_many_arguments)]
pub fn sub_418740_update<P, M, Q>(
    state: &mut Sub418740State,
    row: &Sub418740RoadRow,
    cosine_table: &[f32],
    rng: &mut Sub418740Rng,
    lcg_mul: i32,
    on_444880: P,
    on_418630: M,
    on_419780: Q,
) -> i32
where
    P: FnOnce(),
    M: FnOnce(&mut Sub418740State),
    Q: FnOnce(&Sub418740State) -> i32,
{
    on_444880();
    let bit = (state.flags_1449 & 2) != 0;
    let cond = (state.mode_flag != (!bit) as i32 && state.speed_flag == 1)
        || (state.mode_flag != bit as i32 && state.speed_flag == -1);
    let impulse = if cond {
        (row.i72 as f64 * row.f60 as f64 - row.f60 as f64 * 0.5) as f32
    } else {
        (-(row.i68 as f64) * row.f56 as f64 + row.f56 as f64 * 0.5) as f32
    };
    state.field2056 = impulse;
    let product = lcg_mul.wrapping_mul(rng.state);
    rng.previous_product = product;
    rng.state = (product as u32 & 0xFFFF) as i32;
    let index = (4 * (((product as u32) & 0x00FF_FF00) >> 8)) >> 16;
    let sampled = match cosine_table.get(index as usize) {
        Some(value) => *value,
        None => 0.0,
    };
    state.field1504 = sampled;
    state.field2056 = state.field1504 + state.field2056;
    on_418630(state);
    state.field2080 = state.field2052;
    state.field2084 = state.field2080.abs();
    on_419780(state)
}

// ---------------------------------------------------------------------------
// sub_43E5D0 (0x0043E5D0): position update from three basis vectors plus a
// steering offset; mode 1/2/3 dispatch to three rotation helpers and mode 0
// copies the 9-float basis.
// ---------------------------------------------------------------------------

/// Source values read through the style/racer descriptor.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sub43e5d0Source {
    pub pos_x: f32,
    pub pos_y: f32,
    pub base16: f32,
    pub axis0: [f32; 3],
    pub axis1: [f32; 3],
    pub axis2: [f32; 3],
    pub at128: f32,
    pub at144: f32,
    pub at152: f32,
}

/// Destination racer fields used by `sub_43E5D0`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sub43e5d0State {
    pub accum: f32,
    pub seq: usize,
    pub pos: [f32; 3],
    pub basis: [[f32; 3]; 3],
}

/// Port of `sub_43E5D0` (`0x0043E5D0`).
pub fn sub_43e5d0_update<F>(
    source: &Sub43e5d0Source,
    modes: &[i32],
    state: &mut Sub43e5d0State,
    transform: F,
) where
    F: FnOnce(i32, [f32; 3], &mut [[f32; 3]; 3], &Sub43e5d0Source),
{
    let mode = modes.get(state.seq).copied().unwrap_or(0);
    let v8 = state.accum * source.at128;
    let v9 = source.at152 as f64 * 0.85f64;
    let v1 = source.at152 as f64 + (-1.0f64);
    let chosen = if v9 > v1 { v1 } else { v9 };
    let mut v10 = chosen as f32;
    let mut v7 = 0.0f32;
    if mode == 1 {
        v10 = -v10;
    }
    if mode == 3 {
        v7 = source.at144 * 0.5f32;
    }
    if mode == 2 {
        v7 = -(source.at144 * 0.5f32);
    }
    let v11 = v7 * source.axis0[0] + v8 * source.axis1[0] + v10 * source.axis2[0];
    let v12 = v7 * source.axis0[1] + v8 * source.axis1[1] + v10 * source.axis2[1];
    let v13 = v7 * source.axis0[2] + v8 * source.axis1[2] + v10 * source.axis2[2];
    state.pos = [source.pos_x + v11, source.pos_y + v12, source.base16 + v13];
    if mode == 1 || mode == 2 || mode == 3 {
        transform(mode, state.pos, &mut state.basis, source);
    } else {
        state.basis = [source.axis0, source.axis1, source.axis2];
    }
}

// ---------------------------------------------------------------------------
// sub_455C30 (0x00455C30): per-vertex flag OR/AND across quads, then either
// depth-sorted quad emitting (sub_454E60) or alpha ramp + sub_9E7FD0 flush.
// ---------------------------------------------------------------------------

/// Port of `sub_455C30` (`0x00455C30`).
///
/// `vertices` are 32-byte records: alpha float at +8, depth float at +12 and
/// the flag byte at +20.  `quads` is the `a3` array, one four-index row per
/// emitted quad (`a1` is its row count).
pub fn sub_455c30_classify_vertices<B, F>(
    vertices: &mut [[u8; 32]],
    quads: &[[u32; 4]],
    mut on_blend: B,
    mut on_flush: F,
) -> i32
where
    B: FnMut([u32; 4]),
    F: FnMut() -> i32,
{
    if quads.is_empty() {
        return 0;
    }
    let mut any = 0u8;
    let mut all = 0xFFu8;
    for quad in quads {
        for &index in quad {
            let flag = vertices[index as usize][20];
            any |= flag;
            all &= flag;
        }
    }
    if all == 0 {
        if any != 0 {
            for quad in quads {
                on_blend([quad[0], quad[1], quad[3], quad[2]]);
            }
        } else {
            for quad in quads {
                for &index in quad {
                    let vertex = &mut vertices[index as usize];
                    let depth_bits =
                        u32::from_le_bytes([vertex[12], vertex[13], vertex[14], vertex[15]]);
                    let depth = f32::from_bits(depth_bits);
                    let alpha = if (vertex[15] as i8) >= 0 && depth_bits <= 0x3F80_0000 {
                        1.0f32 - depth
                    } else {
                        0.0f32
                    };
                    let value = 0.75f32 * alpha + 0.25f32;
                    vertex[8..12].copy_from_slice(&value.to_le_bytes());
                }
            }
            return on_flush();
        }
    }
    quads.len() as i32
}

// ---------------------------------------------------------------------------
// Control-flow helpers (ledger status partial: the subsystem calls are taken
// as closures, the guards and arithmetic are by the decompiled body).
// ---------------------------------------------------------------------------

/// State used by `sub_46EA10` (`0x0046EA10`): per-selector slots/flags and
/// the 30-entry by 34-dword table that is cleared when a slot is active.
#[derive(Clone, Debug)]
pub struct Sub46ea10State {
    pub count: u32,
    pub slots: [i32; 16],
    pub flags: [i32; 16],
    pub table: Vec<i32>,
}

/// Port of `sub_46EA10` (`0x0046EA10`).
///
/// Selectors 16 and 19 recurse over `0..count`; otherwise a non-empty slot
/// with bit 3 of its flag invokes the virtual callback with argument 2 and
/// clears 30 dwords spaced 34 apart.
pub fn sub_46ea10_select<F>(state: &mut Sub46ea10State, selector: u32, invoke: &mut F) -> u32
where
    F: FnMut(usize, u32) -> u32,
{
    let mut result = selector;
    if selector == 16 || selector == 19 {
        let count = state.count;
        for i in 0..count {
            result = sub_46ea10_select(state, i, invoke);
        }
    } else if selector < 16 && state.slots[selector as usize] != 0 {
        if state.flags[selector as usize] & 8 != 0 {
            result = invoke(selector as usize, 2);
            for j in 0..30 {
                state.table[34 * j] = 0;
            }
        }
    }
    result
}

/// Port of `sub_431820` (`0x00431820`).
pub fn sub_431820_alloc<A, Z>(this: u64, mut alloc: A, mut zero: Z) -> Option<i32>
where
    A: FnMut(u64, i32) -> Option<i32>,
    Z: FnMut(i32),
{
    let handle = alloc(this, 48)?;
    zero(handle);
    Some(handle)
}

/// Fields touched by `sub_431860` (`0x00431860`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub431860State {
    pub byte0: u8,
    pub field32: u32,
    pub field36: u32,
}

/// Port of `sub_431860` (`0x00431860`).
pub fn sub_431860_reset<R>(state: &mut Sub431860State, mut release: R) -> i32
where
    R: FnMut(u32) -> i32,
{
    state.byte0 = 0;
    state.field32 = 0;
    if state.field36 != 0 {
        release(state.field36);
        state.field36 = 0;
    }
    release(0)
}

/// Port of `sub_443CD0` (`0x00443CD0`).
#[allow(clippy::too_many_arguments)]
pub fn sub_443cd0_validate<A, B, C, D, E>(
    a1: i32,
    a2: i32,
    a3: i32,
    monitor: &std::cell::Cell<i32>,
    inner: A,
    predicate: B,
    on_true: C,
    on_change: D,
    on_event: E,
) -> i32
where
    A: FnOnce(i32, i32, i32) -> i32,
    B: FnOnce(i32) -> bool,
    C: FnOnce(i32),
    D: FnOnce(i32),
    E: FnOnce(i32),
{
    let old = monitor.get();
    let result = inner(a3, a2, a1);
    if old != monitor.get() {
        if predicate(a2) {
            on_true(old);
        }
        on_change(monitor.get());
        on_event(a2);
    }
    result
}

/// Port of `sub_450220` (`0x00450220`): lazily opens a table slot.
pub fn sub_450220_open<B, P, O>(
    index: usize,
    table: &mut [i32],
    build: B,
    exists: P,
    open: O,
) -> i32
where
    B: FnOnce(usize) -> String,
    P: FnOnce(&str) -> bool,
    O: FnOnce(usize, &str, &str) -> i32,
{
    if table[index] != 0 {
        return table[index];
    }
    let path = build(index);
    let mode = if exists(&path) { "rb" } else { "wb" };
    let handle = open(index, &path, mode);
    table[index] = handle;
    handle
}

/// Port of `sub_4514A0` (`0x004514A0`).
pub fn sub_4514a0_run<P, S, T>(a1: i32, a2: i32, mut parse: P, mut stage2: S, mut tail: T) -> i32
where
    P: FnMut(&mut i32, &mut i32) -> i32,
    S: FnMut() -> i32,
    T: FnMut(i32, i32, i32) -> i32,
{
    if a2 < 1 {
        return 0;
    }
    let mut first = a1;
    let mut second = a2;
    if parse(&mut first, &mut second) == 0 {
        return 0;
    }
    let _ = stage2();
    tail(3, first, second)
}

/// Port of `sub_4518E0` (`0x004518E0`): case-insensitive name lookup.
pub fn sub_4518e0_lookup(items: &[String], target: &str) -> i32 {
    for item in items {
        if item.eq_ignore_ascii_case(target) {
            return 1;
        }
    }
    0
}

/// Port of `sub_451930` (`0x00451930`): name match plus zero predicate.
pub fn sub_451930_lookup<P>(items: &[String], target: &str, mut predicate: P) -> i32
where
    P: FnMut(&str) -> i32,
{
    for item in items {
        if item.eq_ignore_ascii_case(target) && predicate(item) == 0 {
            return 1;
        }
    }
    0
}

/// Port of `sub_452380` (`0x00452380`).
pub fn sub_452380_lookup_append<P, A>(key: i32, value: i32, mut lookup: P, mut append: A) -> i32
where
    P: FnMut(&mut i32, &mut i32) -> bool,
    A: FnMut(i32, i32) -> i32,
{
    let mut key = key;
    let mut value = value;
    if lookup(&mut key, &mut value) {
        return 1;
    }
    append(key, value)
}

/// Port of `sub_460F40` (`0x00460F40`).
pub fn sub_460f40_init<A, B, C, D, E>(
    source_value: i32,
    mut get_id: A,
    mut alloc: B,
    mut init: C,
    mut extra: D,
    mut write_back: E,
) -> i32
where
    A: FnMut() -> i32,
    B: FnMut(i32) -> i32,
    C: FnMut(i32),
    D: FnMut(),
    E: FnMut(i32, i32),
{
    let id = get_id();
    let handle = alloc(id);
    init(handle);
    extra();
    write_back(handle, source_value);
    handle
}

/// Port of `sub_460FC0` (`0x00460FC0`).
pub fn sub_460fc0_init<A, B, C, D, E, F>(
    mut get_id: A,
    mut alloc: B,
    mut init: C,
    mut extra: D,
    mut finish: E,
    mut tail: F,
) -> i32
where
    A: FnMut() -> i32,
    B: FnMut(i32) -> i32,
    C: FnMut(i32),
    D: FnMut(),
    E: FnMut(),
    F: FnMut(i32, i32, i32),
{
    let id = get_id();
    let handle = alloc(id);
    init(handle);
    extra();
    let _ = get_id();
    finish();
    tail(0, 1, 0);
    handle
}

/// Port of `sub_463CC0` (`0x00463CC0`).
pub fn sub_463cc0_reset<A, Z>(mut first: A, zero: Z) -> i32
where
    A: FnMut(),
    Z: FnOnce() -> i32,
{
    first();
    zero()
}

fn sub_4323x_walk<R, P>(count: i32, mut release: R, mut pair: P) -> i32
where
    R: FnMut(i32),
    P: FnMut(usize, i32, i32),
{
    release(-1);
    for i in 0..=count {
        let base = 1000 + i * 100;
        release(base + 345);
        release(base + 347);
        release(base + 349);
        pair(i as usize, 22, 29);
    }
    count
}

/// Port of `sub_4323F0` (`0x004323F0`): release global and per-row objects.
pub fn sub_4323f0_release<R, P>(count: i32, release: R, pair: P) -> i32
where
    R: FnMut(i32),
    P: FnMut(usize, i32, i32),
{
    sub_4323x_walk(count, release, pair)
}

/// Port of `sub_432560` (`0x00432560`): the partner destructor walk.
pub fn sub_432560_release<R, P>(count: i32, release: R, pair: P) -> i32
where
    R: FnMut(i32),
    P: FnMut(usize, i32, i32),
{
    sub_4323x_walk(count, release, pair)
}

/// One racer record inspected by `sub_5133E0` (`0x005133E0`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub5133e0Entry {
    pub word420: u16,
    pub dword2348: i32,
    pub selector: u8,
    pub dword684: i32,
    pub byte504: u8,
}

/// Mutable state for `sub_5133E0`.
#[derive(Clone, Debug, Default)]
pub struct Sub5133e0State {
    pub g_853b5c: i32,
    pub g_853b64: i32,
    pub g_8290a0: i32,
    pub entries: Vec<Sub5133e0Entry>,
    pub captured: Vec<i32>,
    /// Flattened 16-entry score rows for 299 buckets.
    pub scores: Vec<i32>,
}

/// Port of `sub_5133E0` (`0x005133E0`).
///
/// `predicate` models `sub_43E1D0(entry.selector & 1)`.
pub fn sub_5133e0_scan<P>(state: &mut Sub5133e0State, mut predicate: P) -> i32
where
    P: FnMut(u8) -> i32,
{
    let mut result = state.g_853b5c;
    let mut elapsed = state.g_8290a0;
    if state.g_8290a0 == 0 {
        let delta = state.g_853b5c - state.g_853b64;
        if delta >= 0 {
            elapsed = delta;
        }
        result = elapsed / 120;
        let bucket = result;
        if bucket < 299 {
            for i in 0..state.entries.len() {
                let entry = state.entries[i];
                let mut v5 = 13;
                let mut v6 = 0;
                v5 -= 1;
                while v5 != 0 && v6 == 0 {
                    match v5 {
                        6 => {
                            if entry.word420 as u32 > 0x20 {
                                v6 = 5;
                            }
                        }
                        7 => {
                            if entry.dword2348 != 0 {
                                v6 = 7;
                            }
                        }
                        8 => v6 = 8,
                        9 => {
                            if predicate(entry.selector & 1) != -1 {
                                v6 = 9;
                            }
                        }
                        10 => {
                            if state.captured[i] != 0 {
                                v6 = state.captured[i];
                                state.captured[i] = 0;
                            }
                        }
                        11 => {
                            if (entry.byte504 & 1) != 0 && entry.dword684 == 3 {
                                v6 = 11;
                            }
                        }
                        _ => {}
                    }
                    v5 -= 1;
                }
                let offset = bucket as usize * 16 + i;
                if offset < state.scores.len() && v6 > state.scores[offset] {
                    state.scores[offset] = v6;
                }
            }
        }
    }
    result
}

fn sub_41ec50_fixed(raw: i32) -> f32 {
    // `4 * (i16)word * flt_592024`, with flt_592024 == 1/65536.
    (4.0f64 * raw as i16 as f64 / 65536.0) as f32
}

/// Port of `sub_41EC50` (`0x0041EC50`).
#[allow(clippy::too_many_arguments)]
pub fn sub_41ec50_segment<F, G>(
    transition_count: u16,
    frame_size: u16,
    mode: i32,
    frame: i32,
    a3: i32,
    frames: &[[i32; 5]],
    mut on_506ca0: F,
    mut on_5072d0: G,
) -> i32
where
    F: FnMut(f32, &[f32; 14], i32),
    G: FnMut(f32, f32),
{
    let stride = if frame_size != 0 && frame_size <= 400 {
        frame_size as i32
    } else {
        6
    };
    let mut segment = frame / stride;
    let span = transition_count as i32 - 1;
    if mode == 2 && span <= segment {
        return 0;
    }
    if span <= 0 {
        return 0;
    }
    segment %= span;
    let frac = ((frame % stride) as f64 / stride as f64) as f32;
    let Some(current) = frames.get(segment as usize) else {
        return 0;
    };
    let Some(next) = frames.get(segment as usize + 1) else {
        return 0;
    };
    const INV_65536: f64 = 1.0 / 65536.0;
    let current15 = current[3];
    let next15 = next[3];
    let next16 = next[4];
    let v9 = (4.0 * (current15 as i16) as f64 * INV_65536) as f32;
    let v10 = (4.0 * ((current15 >> 16) as i16) as f64 * INV_65536) as f32;
    let mut values = [0.0f32; 14];
    values[4] = sub_41ec50_fixed(next15 & 0xFFFF);
    values[5] = sub_41ec50_fixed(next15 >> 16);
    values[6] = sub_41ec50_fixed(next16 & 0xFFFF);
    values[7] = sub_41ec50_fixed(next16 >> 16);
    for i in 0..3 {
        values[8 + i] = (current[i] as f64 * INV_65536) as f32;
        values[11 + i] = (next[i] as f64 * INV_65536) as f32;
    }
    on_506ca0(frac, &values, a3);
    on_5072d0(v9, v10);
    1
}

/// Racer/style state inspected by `sub_43B390`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sub43b390State {
    pub index: i32,
    pub field184: bool,
    pub byte188: u8,
    pub field196: i32,
    pub row_f4: f32,
}

/// Port of `sub_43B390` (`0x0043B390`).
pub fn sub_43b390_update<P, N>(
    state: &Sub43b390State,
    a2: &mut [f32; 2],
    table: &[f32],
    dword_7c4d60: i32,
    on_439ab0: P,
    normal_from_geometry: N,
) -> f32
where
    P: FnOnce() -> bool,
    N: FnOnce() -> f32,
{
    let v12 = state.index;
    let piece = if state.field184 { state.byte188 } else { 1 };
    let v7 = piece & 0x1F;
    let v11 = if on_439ab0() {
        table.get(v12 as usize).copied().unwrap_or(0.0)
    } else if dword_7c4d60 <= 0 {
        25.0
    } else {
        125.0
    };
    let v4 = if !state.field184 || state.field196 != 0 || v7 == 0 || v7 == 14 {
        state.row_f4
    } else {
        normal_from_geometry()
    };
    let v13 = v4 + v11;
    if a2[1] >= v13 {
        a2[1] = v13;
    }
    a2[1]
}

/// Port of `sub_43B940` (`0x0043B940`).
pub fn sub_43b940_update<M, V>(
    has_184: bool,
    byte188: u8,
    a2: &mut [f32; 2],
    mut call_4e9b50: M,
    mut value_4e9a50: V,
) -> f32
where
    M: FnMut(),
    V: FnMut() -> f32,
{
    let piece = if has_184 { byte188 } else { 1 };
    if has_184 && (piece & 0x1F) != 0 && (piece & 0x1F) != 0x0E {
        call_4e9b50();
    }
    let v7 = value_4e9a50();
    if a2[1] <= v7 {
        a2[1] = v7;
    }
    a2[1]
}

/// Port of `sub_518FF0` (`0x00518FF0`).
pub fn sub_518ff0_launch<O, Q, E>(
    executable: Option<&str>,
    suffix_leave: &str,
    suffix_join: &str,
    suffix_create: &str,
    reg_open: O,
    reg_query: Q,
    mut win_exec: E,
) -> i32
where
    O: FnOnce() -> i32,
    Q: FnOnce() -> Result<String, i32>,
    E: FnMut(&str, u32) -> i32,
{
    let open_result = reg_open();
    if open_result != 0 {
        return open_result;
    }
    let mut data = match reg_query() {
        Ok(value) => value,
        Err(code) => return code,
    };
    data.push_str(suffix_leave);
    if let Some(program) = executable {
        data.push_str(suffix_join);
        data.push_str(program);
    } else {
        data.push_str(suffix_create);
    }
    win_exec(&data, 4)
}

/// Port of `sub_5265A0` (`0x005265A0`).
pub fn sub_5265a0_note<R, C>(a1: u32, a2: i32, a3: i32, mut random: R, mut create: C) -> i32
where
    R: FnMut(i32, i32) -> u64,
    C: FnMut(i32) -> i32,
{
    if a1 < 0x31 {
        return create(a1 as i32);
    }
    if a1 == 0x31 {
        return create(a2 + 48);
    }
    if a1 != 64 {
        return create(a1 as i32);
    }
    let note = if a2 == 1 {
        let value = random(a3, 1);
        (((value >> 32) as u32) & (value as u32)) as i32 + 64
    } else if a2 == 8 {
        (random(a3, 8) as u32 & 1) as i32 + 72
    } else {
        a2 + 64
    };
    create(note)
}

/// Fields of the object passed as `a1` to `sub_557390`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub557390Object {
    pub w46: u16,
    pub w48: u16,
    pub w50: u16,
    pub f24: i32,
    pub f28: i32,
    pub f32: i32,
    pub f36: i32,
    pub f8: i32,
    pub f52: i32,
}

/// Mutable global state for `sub_557390`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub557390State {
    pub inited: bool,
    pub count: i32,
}

/// Port of `sub_557390` (`0x00557390`).
#[allow(clippy::too_many_arguments)]
pub fn sub_557390_dispatch<I, N, X, C>(
    global: &mut Sub557390State,
    mut object: Option<&mut Sub557390Object>,
    a2_id: i32,
    a2_has_16: bool,
    a3: i32,
    a4: i32,
    init: I,
    on_inc: N,
    on_dec: X,
    mut call: C,
) -> i32
where
    I: FnOnce(),
    N: FnOnce(),
    X: FnOnce(),
    C: FnMut(i32, i32) -> i32,
{
    if !global.inited {
        init();
        global.inited = true;
    }
    let mut has_object = false;
    if let Some(obj) = object.as_deref_mut() {
        has_object = true;
        if obj.w46 == 0 {
            obj.w46 = 2;
        }
        if obj.w48 == 0 {
            obj.w48 = 4;
        }
        if obj.w50 == 0 {
            obj.w50 = 6;
        }
        if obj.f24 == 0 {
            obj.f24 = 0x557310;
        }
        if obj.f32 == 0 {
            obj.f32 = 0x557310;
        }
        if obj.f28 == 0 {
            obj.f28 = 0x557310;
        }
        if obj.f36 == 0 {
            obj.f36 = 0x557310;
        }
        obj.f8 = a2_id;
    }
    if has_object && a2_has_16 {
        if global.count == 0 {
            on_inc();
        }
        global.count += 1;
    }
    if let Some(obj) = object.as_deref_mut() {
        obj.f52 = 0;
    }
    let result = call(a4, a3);
    if has_object && a2_has_16 && result == 0 {
        global.count -= 1;
        if global.count == 0 {
            on_dec();
        }
    }
    result
}

/// State for `sub_546540` (`0x00546540`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub546540State {
    pub initialized: bool,
    pub thread_id: u32,
    pub duplicated_handle: i32,
    pub critical_section: i32,
}

/// Port of `sub_546540` (`0x00546540`): one-time thread handle setup.
pub fn sub_546540_init<T, D, S>(
    state: &mut Sub546540State,
    this: u64,
    mut thread_id: T,
    mut duplicate: D,
    allocate_section: S,
) where
    T: FnMut() -> u32,
    D: FnMut(u32) -> i32,
    S: FnOnce(u64) -> i32,
{
    if !state.initialized {
        state.thread_id = thread_id();
        state.duplicated_handle = duplicate(state.thread_id);
        state.initialized = true;
        state.critical_section = allocate_section(this);
    }
}

/// Port of `sub_551D10` (`0x00551D10`): flush one palette slot from the
/// 128-entry type table and run the 16-bit fallback hook for code 8.
pub fn sub_551d10_flush<F, G, H>(
    a1: u32,
    type_table: &[u8; 128],
    palette: &mut [i32; 256],
    sixteen_bit: bool,
    mut on_56c0d0: F,
    mut on_56b140: G,
    mut on_56c7d0: H,
) -> i32
where
    F: FnMut(i32) -> (i32, i32),
    G: FnMut(i32),
    H: FnMut(),
{
    let code = type_table[(a1 & 0x7F) as usize];
    let slot = if code == 4 { 0usize } else { 255usize };
    let saved = palette[slot];
    palette[slot] = 0;
    let mut v5_0 = 0;
    let mut set_callback = false;
    if code == 8 && sixteen_bit {
        let (v5, out) = on_56c0d0(123);
        v5_0 = v5;
        let _ = out;
        set_callback = true;
    }
    on_56b140(v5_0);
    if set_callback {
        on_56c7d0();
    }
    palette[slot] = saved;
    saved
}

/// Port of `sub_534620` (`0x00534620`): search a packed name list, otherwise
/// call the reload hook and try the lookup/add path.
pub fn sub_534620_find<M, L, A>(
    items: &[String],
    name: &str,
    mut on_miss: M,
    mut lookup: L,
    mut on_add: A,
) -> i32
where
    M: FnMut(),
    L: FnMut(&str) -> bool,
    A: FnMut() -> i32,
{
    for (i, item) in items.iter().enumerate() {
        if item.as_str() == name {
            return i as i32;
        }
    }
    on_miss();
    if lookup(name) {
        let v4 = on_add();
        if (v4 as u16) != 0 {
            return v4;
        }
    }
    0
}

/// Port of `sub_5346E0` (`0x005346E0`).
pub fn sub_5346e0_find<M, L, A>(
    items: &[String],
    name: &str,
    out: Option<&mut i32>,
    mut lookup: L,
    mut on_miss: M,
    mut on_add: A,
) -> i32
where
    M: FnMut(),
    L: FnMut(&str) -> i32,
    A: FnMut() -> i32,
{
    let Some(slot) = out else {
        return -1;
    };
    for (i, item) in items.iter().enumerate() {
        if item.as_str() == name {
            *slot = lookup(name);
            return i as i32;
        }
    }
    on_miss();
    *slot = lookup(name);
    let added = on_add();
    if (added as u16) != 0 {
        *slot = added;
    }
    added
}

/// Mutable state for `sub_525800` (`0x00525800`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub525800State {
    pub used: Vec<bool>,
    pub owner: Vec<i32>,
    pub channel: Vec<i32>,
    pub last: i32,
}

/// Port of `sub_525800` (`0x00525800`).
#[allow(clippy::too_many_arguments)]
pub fn sub_525800_register<R, F, A>(
    state: &mut Sub525800State,
    a1: i32,
    a2: i32,
    a3: i32,
    a4: usize,
    range: u32,
    mut random: R,
    mut create: F,
    mut on_54adf0: A,
    hook_5c4448: bool,
    hook_5c444c: bool,
) -> i32
where
    R: FnMut(i32, i32) -> u64,
    F: FnMut(i32, i32, i32) -> i32,
    A: FnMut(i32, i32),
{
    if state.used.get(a4).copied().unwrap_or(true) {
        return a4 as i32;
    }
    let range = range.max(1);
    let mut candidate = (random(10, 0) % range as u64) as i32;
    let mut attempts = 0;
    while candidate == state.last && attempts < 1024 {
        candidate = (random(10, 0) % range as u64) as i32;
        attempts += 1;
    }
    state.used[a4] = true;
    state.owner[a4] = a1;
    let mut v14 = (a3.wrapping_mul(64)) >> 16;
    if v14 > 127 {
        v14 = 127;
    }
    if a4 == 0 && hook_5c4448 {
        on_54adf0(5625, 0);
    }
    if a4 == 0 && hook_5c444c {
        on_54adf0(5625, 0);
    }
    let channel = create(candidate, 127 * (5625 - a2) / 5625, v14);
    state.channel[a4] = channel;
    state.last = candidate;
    candidate
}

/// Port of `sub_453D30` (`0x00453D30`).
pub fn sub_453d30_setup<A, B, F>(mut mark: A, mut set_error_mode: B, read_byte: F) -> u8
where
    A: FnMut(),
    B: FnMut(u32),
    F: FnOnce() -> u8,
{
    mark();
    set_error_mode(2);
    read_byte()
}

/// Port of `sub_439D20` (`0x00439D20`).
///
/// The original assigns a register value to dword_65A9CC after the release;
/// the closure returns the replacement global value so this can be modeled.
pub fn sub_439d20_release<R>(global: &mut i32, mut release: R) -> i32
where
    R: FnMut(i32) -> (i32, i32),
{
    if *global != 0 {
        let (result, replacement) = release(0);
        *global = replacement;
        return result;
    }
    0
}

/// Port of `sub_54F100` (`0x0054F100`): restore display parameters and tear
/// down one window class.  The window iteration is modeled for its first
/// entry in `sub_546790`; the counter/unregister tail is exact.
#[allow(clippy::too_many_arguments)]
pub fn sub_54f100_restore<A, B, C, D, E>(
    hwnd: Option<i32>,
    ui_param: u32,
    a_5c432c: u32,
    window_count: &mut i32,
    mut system_parameters_info: A,
    sub_54dc20: B,
    mut sub_546790: C,
    mut sub_54a790: D,
    mut unregister: E,
) -> i32
where
    A: FnMut(u32, u32),
    B: FnOnce(i32, i32, i32, i32) -> i32,
    C: FnMut(i32),
    D: FnMut() -> i32,
    E: FnMut() -> i32,
{
    let mut result = 0;
    if hwnd.is_some() {
        if ui_param != 0 {
            system_parameters_info(0x11, ui_param);
        }
        if a_5c432c != 0 {
            system_parameters_info(0x56, a_5c432c);
        }
        result = sub_54dc20(0x466, 0, 0, 0);
        if hwnd.is_some() {
            sub_546790(0);
            result = sub_54a790();
        }
    }
    let old = *window_count;
    if old != 0 {
        *window_count -= 1;
        if old == 1 {
            return unregister();
        }
    }
    result
}

/// Port of `sub_52FE80` (`0x0052FE80`): build `<prefix>text.<name>` and load
/// it; on zero handle, log only the final path component.
pub fn sub_52fe80_load<A, B, C>(
    index: usize,
    names: &[String],
    prefix: &str,
    mut on_pre: A,
    load: B,
    mut on_error: C,
) -> i32
where
    A: FnMut(),
    B: FnOnce(&str) -> i32,
    C: FnMut(&str),
{
    on_pre();
    let name = names.get(index).map(String::as_str).unwrap_or("");
    let path = format!("{prefix}text.{name}");
    let handle = load(&path);
    if handle == 0 {
        let base = path.rsplit('\\').next().unwrap_or(path.as_str());
        on_error(base);
    }
    handle
}

/// Mutable state for `sub_54A2E0` (`0x0054A2E0`).
#[derive(Clone, Debug, PartialEq)]
pub struct Sub54a2e0State {
    pub enabled: u8,
    pub found: bool,
    pub max_entries: u8,
    pub next_index: u8,
    pub cursor: i32,
    pub slots: Vec<[i32; 11]>,
}

/// Port of `sub_54A2E0` (`0x0054A2E0`): append one 44-byte descriptor row.
#[allow(clippy::too_many_arguments)]
pub fn sub_54a2e0_add<C0, C1, L, U>(
    state: &mut Sub54a2e0State,
    a1: u32,
    a2: i16,
    a3: i32,
    context: i32,
    kind: i32,
    mut create_zero: C0,
    mut create_one: C1,
    mut lock: L,
    mut unlock: U,
) -> i32
where
    C0: FnMut(i32, i32) -> i32,
    C1: FnMut(i32) -> i32,
    L: FnMut(),
    U: FnMut(),
{
    if state.enabled == 0 {
        return -10;
    }
    if !state.found {
        return -8;
    }
    lock();
    if state.next_index >= state.max_entries {
        unlock();
        return -13;
    }
    let index = state.next_index as usize;
    let value = match kind {
        0 => create_zero(context, a3),
        1 => create_one(context),
        _ => a3,
    };
    if index >= state.slots.len() {
        unlock();
        return -1;
    }
    state.slots[index][0] = value;
    if value == 0 {
        unlock();
        return -1;
    }
    state.cursor += 256;
    if state.cursor < 0 {
        state.cursor = 0;
    }
    let result = (a1 as i32) | state.cursor;
    let slot = &mut state.slots[index];
    slot[1] = result;
    slot[10] = a2 as i32;
    state.next_index += 1;
    slot[2] = -1;
    slot[3] = -1;
    slot[4] = 0;
    slot[5] = 0;
    slot[7] = 0;
    slot[8] = 0;
    slot[9] = 0;
    unlock();
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[test]
    fn sub_454100_transform_matches_decompiled_formula() {
        let identity = [1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        // Same guard band and inverse-z limit as pairfinal.full.bin
        // (dword_680F78..dword_680F94).
        let clip = Sub454100Clip {
            x_min: 0.0,
            x_max: 3840.0,
            y_min: 120.0,
            y_max: 2040.0,
            z_max: 1.0,
        };
        let offsets = [1920.0f32, 1020.0];
        let points = [
            [0.0f32, 0.0, 2.0], // centre at rhw 0.5: in bounds
            [3.0, 0.0, 2.0],    // x > 3840 -> 2
            [-3.0, 0.0, 2.0],   // x < 0 -> 1
            [0.0, -2.0, 2.0],   // y > 2040 -> 4
            [0.0, 2.0, 2.0],    // y < 0 -> 8
            [0.0, 0.0, -1.0],   // rhw < 0 -> 16
            [0.0, 0.0, 1.0],    // z == 1.0 -> 0x37800080
        ];
        let mut out = [Sub454100Vertex::default(); 7];
        let n = sub_454100_transform(&points, [0.0; 3], &identity, clip, offsets, &mut out);
        assert_eq!(n, 7);
        assert_eq!(
            out[0],
            Sub454100Vertex {
                x: 1920.0,
                y: 1020.0,
                z: 2.0,
                rhw: 0.5,
                flags: 0
            }
        );
        // The decompiled product order is (proj_h * rhw) * x + offset.
        assert_eq!(
            out[1].x,
            SUB454100_PROJ_H * 0.5 * 3.0 + offsets[0],
            "projection multiplier must be flt_5B0950, not 1.0"
        );
        assert_eq!(out[1].flags, 2);
        assert_eq!(out[1].y, 1020.0);
        assert_eq!(out[2].x, SUB454100_PROJ_H * 0.5 * -3.0 + offsets[0]);
        assert_eq!(out[2].flags, 1);
        assert_eq!(out[3].y, SUB454100_PROJ_V * 0.5 * -2.0 + offsets[1]);
        assert_eq!(out[3].flags, 4);
        assert_eq!(out[4].y, SUB454100_PROJ_V * 0.5 * 2.0 + offsets[1]);
        assert_eq!(out[4].flags, 8);
        assert_eq!(out[5].flags, 16);
        assert_eq!(out[6].z.to_bits(), 931_135_616);
        let expected_rhw = 1.0f32 / out[6].z;
        assert_eq!(out[6].rhw.to_bits(), expected_rhw.to_bits());
        assert_eq!(
            out[6].x.to_bits(),
            (SUB454100_PROJ_H * expected_rhw * 0.0 + offsets[0]).to_bits()
        );
        assert_eq!(out[6].flags, 16);
    }

    #[test]
    fn sub_454100_transform_matches_pairfinal_block133_projection() {
        use crate::retail_dump_align592_a::{
            R592_PAIRFINAL_VIEW_MATRIX, R592_PAIRFINAL_VIEW_TRANSLATION, R592_PROJ_H, R592_PROJ_V,
        };
        assert_eq!(SUB454100_PROJ_H.to_bits(), R592_PROJ_H.to_bits());
        assert_eq!(SUB454100_PROJ_V.to_bits(), R592_PROJ_V.to_bits());

        // Block 133 `ptBounding` at 0x005E05B4 + 1512*133 + 132 (pairfinal
        // tick 559).  This is the same dump observation pinned by
        // retail_dump_align592_a::r592_sub_454100_projects_dump_block_bbox_corners.
        let points = [
            [-32.252288818359375, 6.0, 174.83041381835938],
            [-157.12921142578125, 6.0, 1.7822723388671875],
            [-102.3028564453125, 6.0, -37.7821044921875],
            [22.57403564453125, 6.0, 135.26602172851562],
        ];
        let clip = Sub454100Clip {
            x_min: 0.0,
            x_max: 3840.0,
            y_min: 120.0,
            y_max: 2040.0,
            z_max: 1.0,
        };
        let mut out = [Sub454100Vertex::default(); 4];
        let n = sub_454100_transform(
            &points,
            R592_PAIRFINAL_VIEW_TRANSLATION,
            &R592_PAIRFINAL_VIEW_MATRIX,
            clip,
            [1920.0, 1020.0],
            &mut out,
        );
        assert_eq!(n, 4);
        let want = [
            (8495.9482421875f32, 687.7086181640625f32),
            (-3511.18505859375, 686.017822265625),
            (5259.7177734375, 928.3847045898438),
            (-2205.68505859375, 929.0326538085938),
        ];
        let mut and = 0xFFu8;
        for (i, v) in out.iter().enumerate() {
            assert!(
                (v.x - want[i].0).abs() < 0.01,
                "corner {i} sx {} vs {}",
                v.x,
                want[i].0
            );
            assert!(
                (v.y - want[i].1).abs() < 0.01,
                "corner {i} sy {} vs {}",
                v.y,
                want[i].1
            );
            and &= v.flags;
        }
        // Two corners are behind the camera (clip bit 16), the two in front
        // are outside opposite x guard bounds (codes 2/1).  Their AND is zero,
        // matching the tick 450/559 block gate capture.
        assert_eq!(out[0].flags, 16);
        assert_eq!(out[1].flags, 16);
        assert_eq!(out[2].flags, 2);
        assert_eq!(out[3].flags, 1);
        assert_eq!(and, 0);
    }

    #[test]
    fn sub_4f4d90_frustum_corners_match_formulas() {
        let mut data = [0.0f32; 104];
        data[2] = 1.0;
        data[4] = 3.0;
        data[54] = 5.0;
        data[38] = 2.0;
        data[88] = 1.0;
        data[36] = 4.0;
        data[83] = 1.0;
        sub_4f4d90_frustum_corners(&mut data);
        assert_eq!(&data[91..94], &[3.0, 1.0, 3.0]);
        assert_eq!(&data[94..97], &[3.0, 9.0, 3.0]);
        assert_eq!(&data[97..100], &[-1.0, 1.0, 3.0]);
        assert_eq!(&data[100..103], &[-1.0, 9.0, 3.0]);

        let mut data2 = [0.0f32; 104];
        data2[32] = 1.0;
        data2[2] = 1.0;
        data2[3] = 3.0;
        data2[4] = 7.0;
        data2[37] = 2.0;
        data2[55] = -0.5;
        data2[44] = 1.0;
        data2[45] = 2.0;
        data2[46] = 3.0;
        data2[54] = 99.0;
        sub_4f4d90_frustum_corners(&mut data2);
        assert_eq!(&data2[91..94], &[-0.5, 0.0, 2.5]);
        assert_eq!(&data2[100..103], &[-0.5, 0.0, 2.5]);
    }

    #[test]
    fn sub_5069c0_matches_symmetric_matrix_cases() {
        let mut out = [0i16; 4];
        let identity = [65536, 0, 0, 0, 65536, 0, 0, 0, 65536];
        assert_eq!(
            sub_5069c0_symmetric_matrix_to_quad(&identity, &mut out),
            16520
        );
        assert_eq!(out, [0, 0, 0, 16520]);

        let asymmetric = [65536, 1000, 2000, 1000, 40000, 5000, 2000, 3000, 20000];
        sub_5069c0_symmetric_matrix_to_quad(&asymmetric, &mut out);
        assert_eq!(out, [147, 0, 0, 13878]);

        let negative_trace = [0, 1000, 2000, 3000, 0, 4000, 5000, 6000, 0];
        sub_5069c0_symmetric_matrix_to_quad(&negative_trace, &mut out);
        assert_eq!(out, [8260, 496, 867, -248]);
    }

    #[test]
    fn sub_52b7c0_advance_matches_timing_state() {
        let mut state = Sub52b7c0State {
            total: 100,
            deadline: 50,
            base: 0,
            stage_costs: vec![10, 0],
            stage_times: vec![0.0, 0.0],
            max_time: 0.0,
            cap: 3,
            saved_total: 0,
            lcg_state: 12345,
            previous_product: 0,
        };
        let globals = Sub52b7c0Globals {
            clock: 1000,
            now: 20,
            mode: 3,
            cap_limit: 10,
            lcg_mul: 1103515245,
        };
        sub_52b7c0_advance(&mut state, globals);
        assert_eq!(state.base, 624);
        assert_eq!(state.stage_costs, vec![10, 614]);
        assert_eq!(state.stage_times[0], 38400.0);
        assert!((state.stage_times[1] - 625.4071655f32).abs() < 0.001);
        assert_eq!(state.max_time, 38400.0);
        assert_eq!(state.cap, 3);
        assert_eq!(state.saved_total, 624);
        assert_eq!(state.lcg_state, 4449);

        let mut state2 = Sub52b7c0State {
            total: 0,
            deadline: 0,
            base: 0,
            stage_costs: vec![0, 7, 0],
            stage_times: vec![0.0, 2.0, 0.0],
            max_time: 0.0,
            cap: 5,
            saved_total: 0,
            lcg_state: 12345,
            previous_product: 0,
        };
        sub_52b7c0_advance(
            &mut state2,
            Sub52b7c0Globals {
                clock: 1000,
                now: 20,
                mode: 0,
                cap_limit: 10,
                lcg_mul: 1103515245,
            },
        );
        assert_eq!(state2.base, 2887098);
        assert_eq!(state2.stage_costs, vec![1441767, 7, 1445323]);
        assert!((state2.stage_times[0] - 0.26633984f32).abs() < 1e-7);
        assert_eq!(state2.stage_times[1], 2.0);
        assert!((state2.stage_times[2] - 0.26568455f32).abs() < 1e-7);
        assert_eq!(state2.max_time, 2.0);
        assert_eq!(state2.saved_total, 0);
        assert_eq!(state2.lcg_state, 4449);
    }

    #[test]
    fn sub_560350_angles_match_quadrant_table() {
        let mut globals = Sub560350Globals {
            d0: 10,
            d4: 20,
            f4: 1000,
            ..Default::default()
        };
        let called = Cell::new(false);
        let result = sub_560350_set_angles(&mut globals, 0x80, 0x80, 60, 200, |_, _| {
            called.set(true);
            0
        });
        assert!(!called.get());
        assert_eq!(result, -30);
        assert_eq!(globals.d8, 110);
        assert_eq!(globals.c8, 100);
        assert_eq!(globals.cc, 30);
        assert_eq!(globals.dc, 50);
        assert_eq!(globals.e0, 100);
        assert_eq!(globals.e4, -30);
        assert_eq!(globals.f0, 0x80);

        let mut globals2 = Sub560350Globals {
            d0: 10,
            d4: 20,
            f4: 1000,
            ..Default::default()
        };
        let args = Cell::new((0i32, 0i32));
        let result2 = sub_560350_set_angles(&mut globals2, 0x80, 0, 60, 200, |a, b| {
            args.set((a, b));
            77
        });
        assert_eq!(args.get(), (-2, 30));
        assert_eq!(result2, 77);
        assert_eq!(globals2.f0, 77);
        assert_eq!(globals2.e4, -2);
        assert_eq!(globals2.e0, 100);
    }

    #[test]
    fn sub_438250_curve_tables_match_fixed_point() {
        let mut scalars = Sub438250Scalars::default();
        let mut records = [[65536u32, 0, 0, 0, 0, 0, 32768, 0, 0, 0]];
        records[0][2] = (-65536i32) as u32;
        records[0][7] = (-32768i32) as u32;
        sub_438250_update(1, 1, true, &mut records, &mut scalars);
        assert_eq!(scalars.c8, 21_626_880);
        assert_eq!(scalars.a78, 21_626_880);
        assert_eq!(scalars.d8, 2_949_120);
        assert_eq!(scalars.a88, 2_949_120);
        assert_eq!(scalars.adc, 4_521_984);
        assert_eq!(scalars.a8c, 4_521_984);
        assert_eq!(f32::from_bits(records[0][3]), 1.0);
        assert_eq!(f32::from_bits(records[0][4]), 0.0);
        assert_eq!(f32::from_bits(records[0][5]), -1.0);
        assert_eq!(f32::from_bits(records[0][8]), 0.5);
        assert_eq!(f32::from_bits(records[0][9]), -0.5);

        let mut zero_scalars = Sub438250Scalars::default();
        let mut no_records: [[u32; 10]; 0] = [];
        sub_438250_update(0, 1, true, &mut no_records, &mut zero_scalars);
        let c8 = 21_626_880;
        assert_eq!(zero_scalars.c8, c8);
        assert_eq!(zero_scalars.a78, c8);
        assert_eq!(zero_scalars.a88, c8);
        assert_eq!(zero_scalars.a8c, c8);
        assert_eq!(zero_scalars.d8, c8);
        assert_eq!(zero_scalars.adc, c8);

        let mut other = Sub438250Scalars::default();
        let mut none: [[u32; 10]; 0] = [];
        sub_438250_update(2, 0, false, &mut none, &mut other);
        assert_eq!(other.a78, 500 * 36_044);
        assert_eq!(other.a88, 110 * 36_044);
        assert_eq!(other.a8c, 150 * 36_044);
    }

    #[test]
    fn sub_449160_ticks_match_decompiled_guards() {
        let cfg = Sub449160Config {
            dword_676120: 100,
            dword_676124: 200,
            dword_7c4ccc: 1,
        };
        let mut state = Sub449160State {
            countdown: 100,
            field128: 0.0,
            velocity: [1.0, 2.0, 3.0],
            ..Default::default()
        };
        let resets = Cell::new(0);
        let out = sub_449160_tick(&mut state, cfg, |_| {
            resets.set(resets.get() + 1);
            55
        });
        assert_eq!(out, None);
        assert_eq!(resets.get(), 0);
        assert_eq!(state.countdown, 89);
        assert_eq!(state.velocity, [0.984375, 1.96875, 2.953125]);

        let mut reset_state = Sub449160State {
            countdown: 1,
            ..Default::default()
        };
        let out = sub_449160_tick(&mut reset_state, cfg, |_| {
            resets.set(resets.get() + 1);
            55
        });
        assert_eq!(out, Some(55));
        assert_eq!(reset_state.countdown, 0);
        assert_eq!(resets.get(), 1);

        let mut armed = Sub449160State {
            countdown: 0,
            field128: 0.1,
            ..Default::default()
        };
        assert_eq!(sub_449160_tick(&mut armed, cfg, |_| 0), None);
        assert_eq!(armed.countdown, 100);

        let mut alternate = Sub449160State {
            countdown: 0,
            field128: 0.1,
            flags504: 4,
            ..Default::default()
        };
        assert_eq!(sub_449160_tick(&mut alternate, cfg, |_| 0), None);
        assert_eq!(alternate.countdown, 200);
    }

    #[test]
    fn sub_4395f0_packs_road_frame_both_branches() {
        let mut row = [0.0f32; 21];
        for (i, value) in row.iter_mut().enumerate() {
            *value = i as f32;
        }
        let input = Sub4395f0Input {
            field64: 0,
            field76: 0,
            field36_56: [1.0; 6],
            triplet: [11, 12, 13],
        };
        let (out, triplet) = sub_4395f0_pack_road_frame(&input, &row, |_| panic!("no rotate"));
        assert_eq!(&out[0..3], &[9.0, 10.0, 11.0]);
        assert_eq!(&out[3..9], &[3.0, 4.0, 5.0, 6.0, 7.0, 8.0]);
        assert_eq!(triplet, [0, 0x3F80_0000, 0x4000_0000]);

        let input2 = Sub4395f0Input {
            field64: 1,
            field76: 0,
            field36_56: [1.0, 2.0, 3.0, 4.0, 5.0, 6.0],
            triplet: [11, 12, 13],
        };
        let seen = Cell::new([0.0f32; 3]);
        let (out2, triplet2) = sub_4395f0_pack_road_frame(&input2, &row, |v| {
            seen.set(v);
            [7.0, 8.0, 9.0]
        });
        assert_eq!(seen.get(), [4.0, 5.0, 6.0]);
        assert_eq!(&out2[0..3], &[7.0, 8.0, 9.0]);
        assert_eq!(&out2[3..9], &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        assert_eq!(triplet2, [11, 12, 13]);
    }

    #[test]
    fn sub_418740_update_matches_impulse_and_rng() {
        let order = RefCell::new(Vec::new());
        let mut state = Sub418740State {
            flags_1449: 0,
            mode_flag: 0,
            speed_flag: 1,
            ..Default::default()
        };
        let row = Sub418740RoadRow {
            f56: 1.0,
            f60: 2.0,
            i68: 9,
            i72: 10,
        };
        let table = [10.0f32, 20.0, 30.0, 40.5];
        let mut rng = Sub418740Rng {
            previous_product: 0,
            state: 12345,
        };
        let result = sub_418740_update(
            &mut state,
            &row,
            &table,
            &mut rng,
            1103515245,
            || order.borrow_mut().push(0u8),
            |s| {
                order.borrow_mut().push(1);
                s.field2052 = 7.5;
            },
            |s| {
                order.borrow_mut().push(2);
                assert_eq!(s.field2056, 59.5);
                55
            },
        );
        assert_eq!(result, 55);
        assert_eq!(*order.borrow(), vec![0, 1, 2]);
        assert_eq!(state.field2056, 59.5);
        assert_eq!(state.field1504, 40.5);
        assert_eq!(state.field2080, 7.5);
        assert_eq!(state.field2084, 7.5);
        assert_eq!(rng.previous_product, 3554403909u32 as i32);
        assert_eq!(rng.state, 0xE645);

        let mut second = Sub418740State {
            flags_1449: 0,
            mode_flag: 1,
            speed_flag: 1,
            ..Default::default()
        };
        let mut rng2 = Sub418740Rng {
            previous_product: 0,
            state: 12345,
        };
        sub_418740_update(
            &mut second,
            &row,
            &table,
            &mut rng2,
            1103515245,
            || {},
            |_| {},
            |_| 0,
        );
        assert_eq!(second.field2056, 32.0);
    }

    #[test]
    fn sub_43e5d0_position_update_matches_modes() {
        let source = Sub43e5d0Source {
            pos_x: 1.0,
            pos_y: 2.0,
            base16: 3.0,
            axis0: [10.0, 20.0, 30.0],
            axis1: [1.0, 2.0, 3.0],
            axis2: [4.0, 5.0, 6.0],
            at128: 0.5,
            at144: 2.0,
            at152: 0.8,
        };
        let mut state = Sub43e5d0State {
            accum: 2.0,
            seq: 0,
            ..Default::default()
        };
        let touched = Cell::new(false);
        sub_43e5d0_update(&source, &[0], &mut state, |_, _, _, _| touched.set(true));
        assert!(!touched.get());
        assert!((state.pos[0] - 1.2).abs() < 1e-6);
        assert!((state.pos[1] - 3.0).abs() < 1e-6);
        assert!((state.pos[2] - 4.8).abs() < 1e-6);
        assert_eq!(state.basis, [source.axis0, source.axis1, source.axis2]);

        let mut state2 = Sub43e5d0State {
            accum: 2.0,
            seq: 0,
            ..Default::default()
        };
        let mode_seen = Cell::new(0);
        sub_43e5d0_update(&source, &[1], &mut state2, |mode, pos, basis, _| {
            mode_seen.set(mode);
            assert!((pos[0] - 2.8).abs() < 1e-6);
            assert!((pos[1] - 5.0).abs() < 1e-6);
            assert!((pos[2] - 7.2).abs() < 1e-6);
            *basis = [[7.0; 3]; 3];
        });
        assert_eq!(mode_seen.get(), 1);
        assert_eq!(state2.basis, [[7.0; 3]; 3]);
    }

    fn vertex_with_depth(depth: f32, flag: u8) -> [u8; 32] {
        let mut v = [0u8; 32];
        v[8..12].copy_from_slice(&0.0f32.to_le_bytes());
        v[12..16].copy_from_slice(&depth.to_le_bytes());
        v[20] = flag;
        v
    }

    fn vertex_alpha(v: &[u8; 32]) -> f32 {
        f32::from_le_bytes([v[8], v[9], v[10], v[11]])
    }

    #[test]
    fn sub_455c30_classify_vertices_matches_branches() {
        let mut all_one = [
            vertex_with_depth(0.0, 1),
            vertex_with_depth(0.0, 1),
            vertex_with_depth(0.0, 1),
            vertex_with_depth(0.0, 1),
        ];
        let touched = Cell::new(0);
        let result = sub_455c30_classify_vertices(
            &mut all_one,
            &[[0, 1, 2, 3]],
            |_| touched.set(touched.get() + 1),
            || {
                touched.set(touched.get() + 100);
                0
            },
        );
        assert_eq!(result, 1);
        assert_eq!(touched.get(), 0);

        let mut mixed = [
            vertex_with_depth(0.0, 1),
            vertex_with_depth(0.0, 2),
            vertex_with_depth(0.0, 1),
            vertex_with_depth(0.0, 0),
        ];
        let order = RefCell::new(Vec::new());
        let result = sub_455c30_classify_vertices(
            &mut mixed,
            &[[0, 1, 2, 3]],
            |q| order.borrow_mut().push(q),
            || 0,
        );
        assert_eq!(result, 1);
        assert_eq!(*order.borrow(), vec![[0, 1, 3, 2]]);

        let mut ramp = [
            vertex_with_depth(0.5, 0),
            vertex_with_depth(1.5, 0),
            vertex_with_depth(-1.0, 0),
            vertex_with_depth(0.0, 0),
        ];
        let result =
            sub_455c30_classify_vertices(&mut ramp, &[[0, 1, 2, 3]], |_| panic!("no blend"), || 77);
        assert_eq!(result, 77);
        assert_eq!(vertex_alpha(&ramp[0]), 0.625);
        assert_eq!(vertex_alpha(&ramp[1]), 0.25);
        assert_eq!(vertex_alpha(&ramp[2]), 0.25);
        assert_eq!(vertex_alpha(&ramp[3]), 1.0);
    }
}

#[cfg(test)]
mod partial_tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[test]
    fn sub_46ea10_select_matches_slots() {
        let mut state = Sub46ea10State {
            count: 2,
            slots: [0; 16],
            flags: [0; 16],
            table: vec![5; 34 * 30],
        };
        state.slots[0] = 7;
        state.slots[1] = 8;
        state.flags[0] = 8;
        let calls = RefCell::new(Vec::new());
        let mut invoke = |i: usize, arg: u32| {
            calls.borrow_mut().push((i, arg));
            77
        };
        assert_eq!(sub_46ea10_select(&mut state, 16, &mut invoke), 1);
        assert_eq!(*calls.borrow(), vec![(0, 2)]);
        for j in 0..30 {
            assert_eq!(state.table[34 * j], 0);
        }
        state.slots[3] = 1;
        state.flags[3] = 8;
        assert_eq!(sub_46ea10_select(&mut state, 3, &mut invoke), 77);
        assert_eq!(calls.borrow().len(), 2);
    }

    #[test]
    fn sub_431820_allocation_helper() {
        let log = RefCell::new(Vec::new());
        let result = sub_431820_alloc(
            7,
            |this, size| {
                log.borrow_mut().push(format!("a:{this}:{size}"));
                Some(99)
            },
            |handle| log.borrow_mut().push(format!("z:{handle}")),
        );
        assert_eq!(result, Some(99));
        assert_eq!(
            *log.borrow(),
            vec!["a:7:48".to_string(), "z:99".to_string()]
        );
        let failed = sub_431820_alloc(1, |_, _| None, |_| panic!("must not zero"));
        assert_eq!(failed, None);
    }

    #[test]
    fn sub_431860_reset_helper() {
        let mut state = Sub431860State {
            byte0: 7,
            field32: 9,
            field36: 5,
        };
        let calls = RefCell::new(Vec::new());
        let result = sub_431860_reset(&mut state, |handle| {
            calls.borrow_mut().push(handle);
            if handle == 5 {
                111
            } else {
                222
            }
        });
        assert_eq!(result, 222);
        assert_eq!(state, Sub431860State::default());
        assert_eq!(*calls.borrow(), vec![5, 0]);

        let mut empty = Sub431860State::default();
        let calls2 = RefCell::new(Vec::new());
        sub_431860_reset(&mut empty, |handle| {
            calls2.borrow_mut().push(handle);
            1
        });
        assert_eq!(*calls2.borrow(), vec![0]);
    }

    #[test]
    fn sub_443cd0_validate_monitor() {
        let monitor = Cell::new(1);
        let log = RefCell::new(Vec::new());
        let result = sub_443cd0_validate(
            10,
            20,
            30,
            &monitor,
            |a, b, c| {
                log.borrow_mut().push("inner");
                assert_eq!((a, b, c), (30, 20, 10));
                monitor.set(2);
                7
            },
            |v| {
                log.borrow_mut().push("pred");
                v == 20
            },
            |v| {
                log.borrow_mut().push("true");
                assert_eq!(v, 1);
            },
            |v| {
                log.borrow_mut().push("change");
                assert_eq!(v, 2);
            },
            |v| {
                log.borrow_mut().push("event");
                assert_eq!(v, 20);
            },
        );
        assert_eq!(result, 7);
        assert_eq!(
            *log.borrow(),
            vec!["inner", "pred", "true", "change", "event"]
        );

        let unchanged = Cell::new(4);
        let log2 = RefCell::new(Vec::new());
        let result2 = sub_443cd0_validate(
            1,
            2,
            3,
            &unchanged,
            |_, _, _| {
                log2.borrow_mut().push("inner");
                5
            },
            |_| {
                log2.borrow_mut().push("pred");
                true
            },
            |_| log2.borrow_mut().push("true"),
            |_| log2.borrow_mut().push("change"),
            |_| log2.borrow_mut().push("event"),
        );
        assert_eq!(result2, 5);
        assert_eq!(*log2.borrow(), vec!["inner"]);
    }

    #[test]
    fn sub_450220_lazy_open() {
        let mut table = [0i32; 4];
        let log = RefCell::new(Vec::new());
        let handle = sub_450220_open(
            2,
            &mut table,
            |i| format!("f{i}.dat"),
            |path| {
                log.borrow_mut().push(format!("exists:{path}"));
                true
            },
            |i, path, mode| {
                log.borrow_mut().push(format!("open:{i}:{path}:{mode}"));
                44
            },
        );
        assert_eq!(handle, 44);
        assert_eq!(table[2], 44);
        assert_eq!(
            *log.borrow(),
            vec!["exists:f2.dat".to_string(), "open:2:f2.dat:rb".to_string()]
        );
        let cached = sub_450220_open(
            2,
            &mut table,
            |_| panic!("cached build"),
            |_| panic!("cached exists"),
            |_, _, _| panic!("cached open"),
        );
        assert_eq!(cached, 44);
        let other = sub_450220_open(
            1,
            &mut table,
            |_| "new.dat".to_string(),
            |_| false,
            |_, _, mode| {
                assert_eq!(mode, "wb");
                9
            },
        );
        assert_eq!(other, 9);
        assert_eq!(table[1], 9);
    }

    #[test]
    fn sub_4514a0_parse_wrapper() {
        let log = RefCell::new(Vec::new());
        let result = sub_4514a0_run(
            10,
            20,
            |a, b| {
                log.borrow_mut().push("parse");
                *a = 100;
                *b = 200;
                1
            },
            || {
                log.borrow_mut().push("stage2");
                5
            },
            |a, b, c| {
                log.borrow_mut().push("tail");
                assert_eq!((a, b, c), (3, 100, 200));
                88
            },
        );
        assert_eq!(result, 88);
        assert_eq!(*log.borrow(), vec!["parse", "stage2", "tail"]);
        assert_eq!(
            sub_4514a0_run(
                1,
                0,
                |_, _| panic!("empty parse"),
                || panic!("empty stage2"),
                |_, _, _| panic!("empty tail"),
            ),
            0
        );
    }

    #[test]
    fn sub_4518e0_case_lookup() {
        let items = vec!["Alpha".to_string(), "Beta".to_string()];
        assert_eq!(sub_4518e0_lookup(&items, "beta"), 1);
        assert_eq!(sub_4518e0_lookup(&items, "gamma"), 0);
        assert_eq!(sub_4518e0_lookup(&[], "alpha"), 0);
    }

    #[test]
    fn sub_451930_lookup_predicate() {
        let items = vec!["Alpha".to_string(), "Beta".to_string()];
        let calls = Cell::new(0);
        assert_eq!(
            sub_451930_lookup(&items, "ALPHA", |item| {
                calls.set(calls.get() + 1);
                if item == "Alpha" {
                    0
                } else {
                    1
                }
            }),
            1
        );
        assert_eq!(calls.get(), 1);
        assert_eq!(
            sub_451930_lookup(&items, "missing", |_| panic!("no predicate")),
            0
        );
    }

    #[test]
    fn sub_452380_append_wrapper() {
        let log = RefCell::new(Vec::new());
        let result = sub_452380_lookup_append(
            3,
            4,
            |key, value| {
                log.borrow_mut().push("lookup");
                *key = 30;
                *value = 40;
                false
            },
            |key, value| {
                log.borrow_mut().push("append");
                assert_eq!((key, value), (30, 40));
                9
            },
        );
        assert_eq!(result, 9);
        assert_eq!(*log.borrow(), vec!["lookup", "append"]);
        assert_eq!(
            sub_452380_lookup_append(3, 4, |_, _| true, |_, _| panic!("no append")),
            1
        );
    }

    #[test]
    fn sub_460f40_constructor_sequence() {
        let log = RefCell::new(Vec::new());
        let result = sub_460f40_init(
            1234,
            || {
                log.borrow_mut().push("id");
                7
            },
            |id| {
                log.borrow_mut().push("alloc");
                assert_eq!(id, 7);
                20
            },
            |handle| {
                log.borrow_mut().push("init");
                assert_eq!(handle, 20);
            },
            || log.borrow_mut().push("extra"),
            |handle, value| {
                log.borrow_mut().push("write");
                assert_eq!((handle, value), (20, 1234));
            },
        );
        assert_eq!(result, 20);
        assert_eq!(*log.borrow(), vec!["id", "alloc", "init", "extra", "write"]);
    }

    #[test]
    fn sub_460fc0_constructor_sequence() {
        let log = RefCell::new(Vec::new());
        let result = sub_460fc0_init(
            || {
                log.borrow_mut().push("id");
                7
            },
            |id| {
                log.borrow_mut().push("alloc");
                assert_eq!(id, 7);
                20
            },
            |handle| {
                log.borrow_mut().push("init");
                assert_eq!(handle, 20);
            },
            || log.borrow_mut().push("extra"),
            || log.borrow_mut().push("finish"),
            |a, b, c| {
                log.borrow_mut().push("tail");
                assert_eq!((a, b, c), (0, 1, 0));
            },
        );
        assert_eq!(result, 20);
        assert_eq!(
            *log.borrow(),
            vec!["id", "alloc", "init", "extra", "id", "finish", "tail"]
        );
    }

    #[test]
    fn sub_463cc0_reset_sequence() {
        let log = RefCell::new(Vec::new());
        let result = sub_463cc0_reset(
            || log.borrow_mut().push("first"),
            || {
                log.borrow_mut().push("zero");
                9
            },
        );
        assert_eq!(result, 9);
        assert_eq!(*log.borrow(), vec!["first", "zero"]);
    }
}

#[cfg(test)]
mod partial_tests2 {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[test]
    fn sub_4323f0_and_432560_walks() {
        let releases = RefCell::new(Vec::new());
        let pairs = RefCell::new(Vec::new());
        let result = sub_4323f0_release(
            1,
            |handle| releases.borrow_mut().push(handle),
            |i, a, b| pairs.borrow_mut().push((i, a, b)),
        );
        assert_eq!(result, 1);
        assert_eq!(
            *releases.borrow(),
            vec![-1, 1345, 1347, 1349, 1445, 1447, 1449]
        );
        assert_eq!(*pairs.borrow(), vec![(0, 22, 29), (1, 22, 29)]);

        let releases2 = RefCell::new(Vec::new());
        let pairs2 = RefCell::new(Vec::new());
        let result = sub_432560_release(
            0,
            |handle| releases2.borrow_mut().push(handle),
            |i, a, b| pairs2.borrow_mut().push((i, a, b)),
        );
        assert_eq!(result, 0);
        assert_eq!(*releases2.borrow(), vec![-1, 1345, 1347, 1349]);
        assert_eq!(*pairs2.borrow(), vec![(0, 22, 29)]);
    }

    #[test]
    fn sub_5133e0_bucket_scan() {
        let entry = Sub5133e0Entry {
            word420: 0x21,
            dword2348: 0,
            selector: 0,
            dword684: 0,
            byte504: 0,
        };
        let mut state = Sub5133e0State {
            g_853b5c: 10000,
            g_853b64: 0,
            g_8290a0: 0,
            entries: vec![entry],
            captured: vec![0],
            scores: vec![0; 16 * 299],
        };
        assert_eq!(sub_5133e0_scan(&mut state, |_| 0), 83);
        assert_eq!(state.scores[83 * 16], 9);

        let mut state2 = Sub5133e0State {
            g_853b5c: 10000,
            g_853b64: 0,
            g_8290a0: 0,
            entries: vec![entry],
            captured: vec![0],
            scores: vec![0; 16 * 299],
        };
        sub_5133e0_scan(&mut state2, |_| -1);
        assert_eq!(state2.scores[83 * 16], 8);

        let mut state3 = Sub5133e0State {
            g_853b5c: 10000,
            g_853b64: 0,
            g_8290a0: 0,
            entries: vec![entry],
            captured: vec![5],
            scores: vec![0; 16 * 299],
        };
        sub_5133e0_scan(&mut state3, |_| -1);
        assert_eq!(state3.captured[0], 0);
        assert_eq!(state3.scores[83 * 16], 5);
    }

    #[test]
    fn sub_41ec50_segment_interpolation() {
        let frames = [
            [1, 2, 3, 4 | (5 << 16), 6 | (7 << 16)],
            [8, 9, 10, 11 | (12 << 16), 13 | (14 << 16)],
        ];
        let seen = RefCell::new(Vec::new());
        let mut cb1 = |frac: f32, values: &[f32; 14], a3: i32| {
            seen.borrow_mut().push(format!("a:{frac}:{a3}"));
            assert_eq!(values[4].to_bits(), (44.0f32 / 65536.0).to_bits());
            assert_eq!(values[5].to_bits(), (48.0f32 / 65536.0).to_bits());
            assert_eq!(values[6].to_bits(), (52.0f32 / 65536.0).to_bits());
            assert_eq!(values[8], 1.0 / 65536.0);
            assert_eq!(values[11], 8.0 / 65536.0);
        };
        let mut cb2 = |v9: f32, v10: f32| {
            seen.borrow_mut()
                .push(format!("b:{}:{}", v9.to_bits(), v10.to_bits()));
        };
        let result = sub_41ec50_segment(2, 2, 0, 1, 77, &frames, &mut cb1, &mut cb2);
        assert_eq!(result, 1);
        let lines = seen.borrow();
        assert_eq!(lines[0], "a:0.5:77");
        assert_eq!(
            lines[1],
            format!(
                "b:{}:{}",
                (16.0f32 / 65536.0).to_bits(),
                (20.0f32 / 65536.0).to_bits()
            )
        );
        drop(lines);
        assert_eq!(
            sub_41ec50_segment(
                2,
                2,
                2,
                2,
                0,
                &frames,
                |_, _, _| panic!("out of range"),
                |_, _| panic!("out of range"),
            ),
            0
        );
    }

    #[test]
    fn sub_43b390_time_clamp() {
        let state = Sub43b390State {
            index: 1,
            field184: true,
            byte188: 2,
            field196: 1,
            row_f4: 2.0,
        };
        let mut a2 = [0.0f32, 10.0];
        let called = Cell::new(false);
        let result = sub_43b390_update(
            &state,
            &mut a2,
            &[0.0, 3.0],
            0,
            || true,
            || panic!("not used"),
        );
        assert_eq!(result, 5.0);
        assert_eq!(a2[1], 5.0);
        let mut a2b = [0.0, 10.0];
        let result = sub_43b390_update(
            &state,
            &mut a2b,
            &[0.0, 3.0],
            0,
            || false,
            || {
                called.set(true);
                4.0
            },
        );
        assert!(!called.get());
        assert_eq!(result, 10.0);

        let normal_state = Sub43b390State {
            field196: 0,
            ..state
        };
        let mut a2c = [0.0, 100.0];
        let result = sub_43b390_update(&normal_state, &mut a2c, &[0.0, 3.0], 0, || false, || 4.0);
        assert_eq!(result, 29.0);
    }

    #[test]
    fn sub_43b940_position_max() {
        let mut a2 = [0.0f32, 1.0];
        let called = Cell::new(false);
        let result = sub_43b940_update(true, 2, &mut a2, || called.set(true), || 4.0);
        assert!(called.get());
        assert_eq!(result, 4.0);
        let mut a2b = [0.0f32, 5.0];
        let called2 = Cell::new(false);
        let result = sub_43b940_update(true, 0, &mut a2b, || called2.set(true), || 1.5);
        assert!(!called2.get());
        assert_eq!(result, 5.0);
    }

    #[test]
    fn sub_518ff0_registry_launch() {
        assert_eq!(
            sub_518ff0_launch(
                None,
                "L",
                "J",
                "C",
                || 5,
                || panic!("no query"),
                |_, _| panic!("no exec")
            ),
            5
        );
        assert_eq!(
            sub_518ff0_launch(
                None,
                "L",
                "J",
                "C",
                || 0,
                || Err(9),
                |_, _| panic!("no exec")
            ),
            9
        );
        let logged = RefCell::new(Vec::new());
        let result = sub_518ff0_launch(
            None,
            "\\Leave",
            "\\Join",
            "\\Create",
            || 0,
            || Ok("DATA".to_string()),
            |cmd, flags| {
                logged.borrow_mut().push(format!("{cmd}:{flags}"));
                33
            },
        );
        assert_eq!(result, 33);
        assert_eq!(*logged.borrow(), vec!["DATA\\Leave\\Create:4"]);
        let result2 = sub_518ff0_launch(
            Some("app"),
            "\\Leave",
            "\\Join",
            "\\Create",
            || 0,
            || Ok("DATA".to_string()),
            |cmd, flags| {
                logged.borrow_mut().push(format!("{cmd}:{flags}"));
                44
            },
        );
        assert_eq!(result2, 44);
        assert_eq!(logged.borrow()[1], "DATA\\Leave\\Joinapp:4");
    }

    #[test]
    fn sub_5265a0_note_dispatch() {
        let note = Cell::new(0);
        let result = sub_5265a0_note(
            0x31,
            5,
            0,
            |_, _| panic!("no random"),
            |n| {
                note.set(n);
                88
            },
        );
        assert_eq!(result, 88);
        assert_eq!(note.get(), 53);

        let note = Cell::new(0);
        sub_5265a0_note(
            64,
            1,
            9,
            |a, b| {
                assert_eq!((a, b), (9, 1));
                0x0000_0001_0000_0007
            },
            |n| {
                note.set(n);
                0
            },
        );
        assert_eq!(note.get(), 65);
        let note = Cell::new(0);
        sub_5265a0_note(
            64,
            8,
            9,
            |a, b| {
                assert_eq!((a, b), (9, 8));
                3
            },
            |n| {
                note.set(n);
                0
            },
        );
        assert_eq!(note.get(), 73);
        let note = Cell::new(0);
        sub_5265a0_note(
            100,
            7,
            0,
            |_, _| panic!("no random"),
            |n| {
                note.set(n);
                0
            },
        );
        assert_eq!(note.get(), 100);
    }

    #[test]
    fn sub_557390_thread_dispatch() {
        let mut global = Sub557390State::default();
        let mut object = Sub557390Object::default();
        let log = RefCell::new(Vec::new());
        let result = sub_557390_dispatch(
            &mut global,
            Some(&mut object),
            42,
            true,
            7,
            8,
            || log.borrow_mut().push("init"),
            || log.borrow_mut().push("inc"),
            || log.borrow_mut().push("dec"),
            |a, b| {
                log.borrow_mut().push("call");
                assert_eq!((a, b), (8, 7));
                0
            },
        );
        assert_eq!(result, 0);
        assert_eq!(*log.borrow(), vec!["init", "inc", "call", "dec"]);
        assert!(global.inited);
        assert_eq!(global.count, 0);
        assert_eq!(object.w46, 2);
        assert_eq!(object.w48, 4);
        assert_eq!(object.w50, 6);
        assert_eq!(object.f24, 0x557310);
        assert_eq!(object.f8, 42);
        assert_eq!(object.f52, 0);
        let result = sub_557390_dispatch(
            &mut global,
            None,
            1,
            false,
            2,
            3,
            || panic!("no re-init"),
            || panic!("no inc"),
            || panic!("no dec"),
            |_, _| {
                log.borrow_mut().push("call2");
                1
            },
        );
        assert_eq!(result, 1);
    }

    #[test]
    fn sub_546540_one_time_init() {
        let mut state = Sub546540State::default();
        let log = RefCell::new(Vec::new());
        sub_546540_init(
            &mut state,
            77,
            || {
                log.borrow_mut().push("tid");
                123
            },
            |tid| {
                log.borrow_mut().push("dup");
                assert_eq!(tid, 123);
                456
            },
            |this| {
                log.borrow_mut().push("sec");
                assert_eq!(this, 77);
                9
            },
        );
        assert_eq!(state.thread_id, 123);
        assert_eq!(state.duplicated_handle, 456);
        assert_eq!(state.critical_section, 9);
        assert!(state.initialized);
        assert_eq!(*log.borrow(), vec!["tid", "dup", "sec"]);
        let snapshot = state;
        sub_546540_init(
            &mut state,
            1,
            || panic!("no tid"),
            |_| panic!("no dup"),
            |_| panic!("no sec"),
        );
        assert_eq!(state, snapshot);
    }

    #[test]
    fn sub_551d10_palette_flush() {
        let mut table = [0u8; 128];
        table[5] = 4;
        let mut palette = [7i32; 256];
        palette[0] = 99;
        let log = RefCell::new(Vec::new());
        let result = sub_551d10_flush(
            5,
            &table,
            &mut palette,
            false,
            |_| panic!("no 16-bit hook"),
            |v| log.borrow_mut().push(format!("b{v}")),
            || panic!("no callback"),
        );
        assert_eq!(result, 99);
        assert_eq!(palette[0], 99);
        assert_eq!(*log.borrow(), vec!["b0"]);

        table[6] = 8;
        palette[255] = 55;
        let log2 = RefCell::new(Vec::new());
        let result = sub_551d10_flush(
            6,
            &table,
            &mut palette,
            true,
            |arg| {
                log2.borrow_mut().push(format!("f{arg}"));
                (7, 0)
            },
            |v| log2.borrow_mut().push(format!("b{v}")),
            || log2.borrow_mut().push("cb".to_string()),
        );
        assert_eq!(result, 55);
        assert_eq!(palette[255], 55);
        assert_eq!(*log2.borrow(), vec!["f123", "b7", "cb"]);
    }

    #[test]
    fn sub_534620_and_5346e0_lookup_lists() {
        let items = vec!["Alpha".to_string(), "Beta".to_string()];
        assert_eq!(
            sub_534620_find(
                &items,
                "Beta",
                || panic!("hit miss"),
                |_| panic!("hit lookup"),
                || panic!("hit add"),
            ),
            1
        );
        let log = RefCell::new(Vec::new());
        let result = sub_534620_find(
            &items,
            "Gamma",
            || log.borrow_mut().push("miss"),
            |name| {
                log.borrow_mut().push("lookup");
                name == "Gamma"
            },
            || {
                log.borrow_mut().push("add");
                7
            },
        );
        assert_eq!(result, 7);
        assert_eq!(*log.borrow(), vec!["miss", "lookup", "add"]);

        let mut out = -1;
        assert_eq!(
            sub_5346e0_find(
                &items,
                "Beta",
                Some(&mut out),
                |_| 9,
                || panic!("hit miss"),
                || panic!("hit add"),
            ),
            1
        );
        assert_eq!(out, 9);
        assert_eq!(
            sub_5346e0_find(
                &items,
                "x",
                None,
                |_| 0,
                || panic!("null out"),
                || panic!("null add"),
            ),
            -1
        );
        let mut out2 = 0;
        let log2 = RefCell::new(Vec::new());
        let result = sub_5346e0_find(
            &items,
            "Gamma",
            Some(&mut out2),
            |_| 5,
            || log2.borrow_mut().push("miss"),
            || {
                log2.borrow_mut().push("add");
                12
            },
        );
        assert_eq!(result, 12);
        assert_eq!(out2, 12);
        assert_eq!(*log2.borrow(), vec!["miss", "add"]);
    }

    #[test]
    fn sub_525800_voice_register() {
        let mut state = Sub525800State {
            used: vec![false; 2],
            owner: vec![0; 2],
            channel: vec![0; 2],
            last: -1,
        };
        let log = RefCell::new(Vec::new());
        let result = sub_525800_register(
            &mut state,
            7,
            100,
            4096,
            0,
            10,
            |which, arg| {
                log.borrow_mut().push(format!("r{which}:{arg}"));
                15
            },
            |channel, pan, volume| {
                log.borrow_mut().push(format!("c{channel}:{pan}:{volume}"));
                500 + channel
            },
            |a, b| log.borrow_mut().push(format!("h{a}:{b}")),
            true,
            false,
        );
        assert_eq!(result, 5);
        assert!(state.used[0]);
        assert_eq!(state.owner[0], 7);
        assert_eq!(state.channel[0], 505);
        assert_eq!(state.last, 5);
        assert_eq!(
            *log.borrow(),
            vec![
                "r10:0".to_string(),
                "h5625:0".to_string(),
                "c5:124:4".to_string()
            ]
        );
        assert_eq!(
            sub_525800_register(
                &mut state,
                7,
                100,
                4096,
                0,
                10,
                |_, _| panic!("used"),
                |_, _, _| panic!("used"),
                |_, _| panic!("used"),
                true,
                true,
            ),
            0
        );
    }

    #[test]
    fn sub_453d30_error_mode() {
        let log = RefCell::new(Vec::new());
        let result = sub_453d30_setup(
            || log.borrow_mut().push("mark"),
            |mode| {
                log.borrow_mut().push("mode");
                assert_eq!(mode, 2);
            },
            || {
                log.borrow_mut().push("read");
                9
            },
        );
        assert_eq!(result, 9);
        assert_eq!(*log.borrow(), vec!["mark", "mode", "read"]);
    }

    #[test]
    fn sub_439d20_release_helper() {
        let mut global = 9;
        let log = RefCell::new(Vec::new());
        let result = sub_439d20_release(&mut global, |handle| {
            log.borrow_mut().push(handle);
            (44, 0)
        });
        assert_eq!(result, 44);
        assert_eq!(global, 0);
        assert_eq!(*log.borrow(), vec![0]);
        let mut global2 = 0;
        assert_eq!(
            sub_439d20_release(&mut global2, |_| panic!("already released")),
            0
        );
    }

    #[test]
    fn sub_54f100_restore_tail() {
        let mut count = 2;
        let result = sub_54f100_restore(
            None,
            0,
            0,
            &mut count,
            |_, _| panic!("no spi"),
            |_, _, _, _| panic!("no dc"),
            |_| panic!("no window"),
            || panic!("no a790"),
            || panic!("no unregister"),
        );
        assert_eq!(result, 0);
        assert_eq!(count, 1);

        let log = RefCell::new(Vec::new());
        let mut count = 1;
        let result = sub_54f100_restore(
            Some(10),
            3,
            4,
            &mut count,
            |which, value| log.borrow_mut().push(format!("spi{which}:{value}")),
            |arg, _, _, _| {
                log.borrow_mut().push(format!("dc{arg}"));
                66
            },
            |handle| log.borrow_mut().push(format!("wm{handle}")),
            || {
                log.borrow_mut().push("a790".to_string());
                77
            },
            || {
                log.borrow_mut().push("unreg".to_string());
                88
            },
        );
        assert_eq!(result, 88);
        assert_eq!(count, 0);
        assert_eq!(
            *log.borrow(),
            vec!["spi17:3", "spi86:4", "dc1126", "wm0", "a790", "unreg"]
        );
    }

    #[test]
    fn sub_52fe80_text_path_load() {
        let names = vec!["a".to_string(), "b".to_string()];
        let log = RefCell::new(Vec::new());
        let result = sub_52fe80_load(
            1,
            &names,
            "C:\\root\\",
            || log.borrow_mut().push("pre".to_string()),
            |path| {
                log.borrow_mut().push(format!("load:{path}"));
                77
            },
            |message| log.borrow_mut().push(format!("err:{message}")),
        );
        assert_eq!(result, 77);
        assert_eq!(*log.borrow(), vec!["pre", "load:C:\\root\\text.b"]);

        let log2 = RefCell::new(Vec::new());
        let result = sub_52fe80_load(
            1,
            &names,
            "C:\\root\\",
            || log2.borrow_mut().push("pre".to_string()),
            |_| 0,
            |message| log2.borrow_mut().push(format!("err:{message}")),
        );
        assert_eq!(result, 0);
        assert_eq!(*log2.borrow(), vec!["pre", "err:text.b"]);
    }
}

#[cfg(test)]
mod extra_tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn sub_54a2e0_descriptor_add() {
        let mut state = Sub54a2e0State {
            enabled: 1,
            found: true,
            max_entries: 2,
            next_index: 0,
            cursor: -100,
            slots: vec![[0; 11]; 2],
        };
        let log = RefCell::new(Vec::new());
        let result = sub_54a2e0_add(
            &mut state,
            5,
            7,
            9,
            44,
            2,
            |_, _| panic!("no zero creator"),
            |_| panic!("no one creator"),
            || log.borrow_mut().push("lock"),
            || log.borrow_mut().push("unlock"),
        );
        assert_eq!(result, 157);
        assert_eq!(*log.borrow(), vec!["lock", "unlock"]);
        assert_eq!(state.slots[0], [9, 157, -1, -1, 0, 0, 0, 0, 0, 0, 7]);
        assert_eq!(state.next_index, 1);
        assert_eq!(state.cursor, 156);

        let mut state2 = Sub54a2e0State {
            enabled: 1,
            found: true,
            max_entries: 1,
            next_index: 0,
            cursor: 0,
            slots: vec![[0; 11]],
        };
        let seen = RefCell::new(Vec::new());
        let result = sub_54a2e0_add(
            &mut state2,
            5,
            7,
            9,
            44,
            0,
            |context, a3| {
                seen.borrow_mut().push((context, a3));
                42
            },
            |_| panic!("no one creator"),
            || {},
            || {},
        );
        assert_eq!(result, 5 | 256);
        assert_eq!(state2.slots[0][0], 42);
        assert_eq!(*seen.borrow(), vec![(44, 9)]);

        let mut disabled = Sub54a2e0State {
            enabled: 0,
            found: true,
            max_entries: 1,
            next_index: 0,
            cursor: 0,
            slots: vec![[0; 11]],
        };
        assert_eq!(
            sub_54a2e0_add(
                &mut disabled,
                1,
                1,
                1,
                0,
                2,
                |_, _| 0,
                |_| 0,
                || panic!("no lock"),
                || panic!("no unlock"),
            ),
            -10
        );
        disabled.enabled = 1;
        disabled.found = false;
        assert_eq!(
            sub_54a2e0_add(
                &mut disabled,
                1,
                1,
                1,
                0,
                2,
                |_, _| 0,
                |_| 0,
                || panic!("no lock"),
                || panic!("no unlock"),
            ),
            -8
        );
        let mut full = Sub54a2e0State {
            enabled: 1,
            found: true,
            max_entries: 0,
            next_index: 0,
            cursor: 0,
            slots: vec![[0; 11]],
        };
        let unlocked = RefCell::new(0);
        assert_eq!(
            sub_54a2e0_add(
                &mut full,
                1,
                1,
                1,
                0,
                2,
                |_, _| 0,
                |_| 0,
                || {},
                || *unlocked.borrow_mut() += 1,
            ),
            -13
        );
        assert_eq!(*unlocked.borrow(), 1);
    }
}
