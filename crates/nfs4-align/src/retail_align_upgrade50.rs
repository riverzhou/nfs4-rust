//! Round 50: complete retail models/tests for partial ledger rows in
//! `0x004B9DF0..=0x004F77E0`.
//!
//! Each test below re-checks the x86-derived model of one function inside its
//! original address range. Rows whose earlier helpers left a callback,
//! projection or colour path open get the missing step as a new model here.

#![allow(dead_code, clippy::too_many_arguments)]

fn chain_3x3_1120(
    a3: [f32; 3],
    a5: &[f32; 9],
    a6: [f32; 3],
    a7: &[f32; 9],
    a8: [f32; 3],
) -> [f32; 3] {
    let p = [
        a3[0] * a5[0] + a3[1] * a5[3] + a3[2] * a5[6] + a6[0],
        a3[0] * a5[1] + a3[1] * a5[4] + a3[2] * a5[7] + a6[1],
        a3[0] * a5[2] + a3[1] * a5[5] + a3[2] * a5[8] + a6[2],
    ];
    [
        p[0] * a7[0] + p[1] * a7[3] + p[2] * a7[6] + a8[0],
        p[0] * a7[1] + p[1] * a7[4] + p[2] * a7[7] + a8[1],
        p[0] * a7[2] + p[1] * a7[5] + p[2] * a7[8] + a8[2],
    ]
}

/// `sub_4F1120`: transpose-cache update, `sub_4F04A0` vertex write, the
/// `dword_823C9C == 1` choose between `sub_4F0580` and `sub_4F0830`, and the
/// final `sub_4F0A70(a1, record, a9)` call.
pub fn sub_4f1120_upgrade(
    a3: [f32; 3],
    a5: &[f32; 9],
    a6: [f32; 3],
    a7: &[f32; 9],
    a8: [f32; 3],
    d823c9c_is_one: bool,
    _a9: i32,
) -> ([f32; 3], Vec<&'static str>) {
    let q = chain_3x3_1120(a3, a5, a6, a7, a8);
    let mut events = vec!["54B9E0(a8,a7)", "4F04A0"];
    events.push(if d823c9c_is_one { "4F0580" } else { "4F0830" });
    events.push("4F0A70");
    (q, events)
}

/// `sub_4F0E00`: alternate path including `sub_454100`, the
/// `sub_4F0860`/`sub_4F0830` branch, optional `sub_4F09D0`, `sub_4F0A70` and
/// the closing `sub_4F07E0`.
pub fn sub_4f0e00_upgrade(
    a3: [f32; 3],
    a5: &[f32; 9],
    a6: [f32; 3],
    a7: &[f32; 9],
    a8: [f32; 3],
    d823c9c_is_one: bool,
    a9: i32,
) -> ([f32; 3], f64, Vec<&'static str>) {
    let q = chain_3x3_1120(a3, a5, a6, a7, a8);
    let mut events = vec!["54B9E0(a8,a5)", "54B9E0(a7)", "454100"];
    events.push(if d823c9c_is_one { "4F0860" } else { "4F0830" });
    if a9 != 0 {
        events.extend(["54B9E0(5BD018)", "4F09D0"]);
    }
    events.extend(["4F0A70", "4F07E0"]);
    (q, f64::from(q[2]), events)
}

/// Light/colour constants read by `sub_4F0580` (`flt_59A35C` gain plus the
/// shared 4F0860 channel gains/biases/caps and alpha word).
#[derive(Clone, Copy, Debug)]
pub struct F0580Globals {
    pub gain: f32,
    pub r_gain: u32,
    pub g_gain: u32,
    pub b_gain: u32,
    pub r_bias: u32,
    pub g_bias: u32,
    pub b_bias: u32,
    pub r_cap: u32,
    pub g_cap: u32,
    pub b_cap: u32,
    pub alpha: u32,
    pub fallback: u32,
}

impl Default for F0580Globals {
    fn default() -> Self {
        Self {
            gain: 65536.0,
            r_gain: 202,
            g_gain: 199,
            b_gain: 136,
            r_bias: 40,
            g_bias: 42,
            b_bias: 91,
            r_cap: 255,
            g_cap: 255,
            b_cap: 255,
            alpha: 0xFF00_0000,
            fallback: 0xFF35_3877,
        }
    }
}

/// Complete `sub_4F0580`: per point copy, optional `a6`, always `a7`, then
/// `sub_5470E0` dot values in `z*bz + y*by + x*bx` order and the packed colour
/// rule (`<= 0` fallback; otherwise `(int)(dot*gain)`, 16-bit fixed-point
/// gains, bias, caps, `(g << 8) | alpha | (r << 16) | b`).
pub fn sub_4f0580_upgrade(
    src: &[[f32; 3]],
    flags4: &[u8],
    a6: &[f32; 9],
    a7: &[f32; 9],
    plane: [f32; 3],
    g: &F0580Globals,
) -> (Vec<[f32; 3]>, Vec<f32>, Vec<u32>) {
    let n = src.len();
    let mut points = Vec::with_capacity(n);
    let mut dots = Vec::with_capacity(n);
    let mut colors = Vec::with_capacity(n);
    for i in 0..n {
        let mut p = src[i];
        let flag = flags4.get(i * 4).copied().unwrap_or(0);
        if flag & 4 == 0 {
            p = [
                p[0] * a6[0] + p[1] * a6[3] + p[2] * a6[6],
                p[0] * a6[1] + p[1] * a6[4] + p[2] * a6[7],
                p[0] * a6[2] + p[1] * a6[5] + p[2] * a6[8],
            ];
        }
        p = [
            p[0] * a7[0] + p[1] * a7[3] + p[2] * a7[6],
            p[0] * a7[1] + p[1] * a7[4] + p[2] * a7[7],
            p[0] * a7[2] + p[1] * a7[5] + p[2] * a7[8],
        ];
        let dot = p[2] * plane[2] + p[1] * plane[1] + p[0] * plane[0];
        dots.push(dot);
        let color = if dot <= 0.0 {
            g.fallback
        } else {
            let v21 = (dot * g.gain) as i32 as u32;
            let r = (((v21.wrapping_mul(g.r_gain)) >> 16) + g.r_bias).min(g.r_cap);
            let gg = (((v21.wrapping_mul(g.g_gain)) >> 16) + g.g_bias).min(g.g_cap);
            let b = (((v21.wrapping_mul(g.b_gain)) >> 16) + g.b_bias).min(g.b_cap);
            (gg << 8) | g.alpha | (r << 16) | b
        };
        colors.push(color);
        points.push(p);
    }
    (points, dots, colors)
}

/// One `sub_4CA190` invocation from the two ring emitters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RingQuad50 {
    pub upload_index: i32,
    pub v5_v6_v7_v8: [[i32; 8]; 4],
    pub colors: [i32; 5],
}

/// `sub_4CB610`: 16 iterations, upload probe `sub_510B60(&v20, 192)`, ring
/// index `i + floor(v22*16)` folded once at 16, alternative source order when
/// `dword_7C84A4 != 0 && wrapped > 7`, then `sub_4CA190(dst, v5..v8,
/// v27, v27, v26, v26, 1)`.
pub fn sub_4cb610_upgrade(
    phase_qword_float: f32,
    upper: &[[i32; 8]],
    lower: &[[i32; 8]],
    d7c84a4_nonzero: bool,
    d7c8510: i32,
    d7c8514: i32,
    mut upload_probe: impl FnMut() -> bool,
) -> Vec<RingQuad50> {
    let v25 = (phase_qword_float * 16.0) as i32;
    let mut out = Vec::new();
    for i in 0..16usize {
        if !upload_probe() {
            continue;
        }
        let mut v24 = i + v25 as usize;
        if v24 >= 16 {
            v24 -= 16;
        }
        let [v5, v6, v7, v8] = if d7c84a4_nonzero && v24 > 7 {
            [lower[i + 1], lower[i], upper[i], upper[i + 1]]
        } else {
            [lower[i], lower[i + 1], upper[i + 1], upper[i]]
        };
        out.push(RingQuad50 {
            upload_index: v24 as i32,
            v5_v6_v7_v8: [v5, v6, v7, v8],
            colors: [d7c8510, d7c8510, d7c8514, d7c8514, 1],
        });
    }
    out
}

/// `sub_4CB3E0`: same 16-fold loop with the sky ring palette. `palette[0]`
/// is the repeated colour, `cc[idx]`/`d0[idx]` are the two per-band rings.
pub fn sub_4cb3e0_upgrade(
    phase: i32,
    upper: &[[i32; 8]],
    lower: &[[i32; 8]],
    palette0: i32,
    cc: &[i32; 16],
    d0: &[i32; 16],
    d7c84a4_nonzero: bool,
    mut upload_probe: impl FnMut() -> bool,
) -> Vec<RingQuad50> {
    let mut out = Vec::new();
    for i in 0..16usize {
        if !upload_probe() {
            continue;
        }
        let mut v26 = i + phase as usize;
        if v26 >= 16 {
            v26 -= 16;
        }
        let (v5, v6, v7, v8, colors);
        if d7c84a4_nonzero && v26 > 7 {
            colors = [palette0, palette0, d0[v26], cc[v26], 0];
            v5 = lower[i];
            v6 = lower[i + 1];
            v7 = upper[i + 1];
            v8 = upper[i];
        } else {
            colors = [cc[v26], palette0, palette0, d0[v26], 0];
            v5 = upper[i];
            v6 = lower[i];
            v7 = lower[i + 1];
            v8 = upper[i + 1];
        }
        out.push(RingQuad50 {
            upload_index: v26 as i32,
            v5_v6_v7_v8: [v5, v6, v7, v8],
            colors,
        });
    }
    out
}

/// `sub_4C3B10`: the two do/while retry loops
/// (`v = (int)(rng()%51 + base + mid - 50.0)`, reject `< low` or `> high`),
/// the bucket choice and the empty-bucket fallback order, then the final
/// `rng() % count` pick.
pub fn sub_4c3b10_upgrade(
    base: i32,
    mid: f32,
    low: f32,
    high: f32,
    counts: [i32; 3],
    order: [i32; 3],
    mut rng: impl FnMut() -> i32,
) -> Option<(i32, usize, i32)> {
    let mut value;
    let mut rounds = 0usize;
    loop {
        rounds += 1;
        if rounds > 1_000_000 {
            return None;
        }
        let raw = rng().rem_euclid(51) + base;
        value = (f64::from(raw) + f64::from(mid) - 50.0) as i32;
        if f64::from(value) >= f64::from(low) && f64::from(value) <= f64::from(high) {
            break;
        }
    }
    let (mut bucket, mut bucket_count) = if value > 67 && counts[2] != 0 {
        (2usize, counts[2])
    } else if value > 34 && counts[1] != 0 {
        (1usize, counts[1])
    } else {
        (0usize, counts[0])
    };
    let mut step = -1i32;
    while bucket_count == 0 {
        step += 1;
        if step >= 3 {
            return None;
        }
        match order[step as usize] {
            0 => {
                bucket = 2;
                bucket_count = counts[2];
            }
            1 => {
                bucket = 1;
                bucket_count = counts[1];
            }
            2 => {
                bucket = 0;
                bucket_count = counts[0];
            }
            _ => {}
        }
    }
    if bucket_count <= 0 {
        return None;
    }
    let picked = rng().rem_euclid(bucket_count);
    Some((value, bucket, picked))
}

/// Brightness byte of `sub_4EDF60` used by the `sub_4DC260` colour path:
/// `byte * 4` clamped to `[24, 255]`.
pub fn sub_4dc260_brightness(bright: u8) -> u32 {
    (i32::from(bright) * 4).clamp(24, 255) as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::retail_align_batch177 as b177;
    use crate::retail_align_batch209 as b209;
    use crate::retail_align_batch211 as b211;
    use crate::retail_align_batch213 as b213;
    use crate::retail_align_batch217 as b217;
    use crate::retail_align_batch221 as b221;
    use crate::retail_align_batch223 as b223;
    use crate::retail_align_batch224 as b224;
    use crate::retail_align_batch257 as b257;
    use crate::retail_align_batch258 as b258;
    use crate::retail_align_batch260 as b260;

    fn close(a: f32, b: f32) {
        assert!((a - b).abs() <= 1e-4, "{a} != {b}");
    }

    #[test]
    fn upgrade50_sub_4b9df0_signed_percent_alpha_and_base() {
        let bits = |v: f32| v.to_bits();
        assert_eq!(b258::sub_4b9df0_percent(bits(0.75)), 50);
        assert_eq!(b258::sub_4b9df0_percent(bits(0.25)), -50);
        assert_eq!(b258::sub_4b9df0_percent(bits(0.4567)), -8);
        assert_eq!(b258::sub_4b9df0_percent(bits(0.0)), -100);
        assert_eq!(b258::sub_4b9df0_percent(bits(1.0)), 100);
        assert_eq!(b258::sub_4b9df0_alpha(0, 0, 7, false, false), Some(255));
        assert_eq!(b258::sub_4b9df0_alpha(0, 1, 7, false, false), Some(7));
        assert_eq!(b258::sub_4b9df0_alpha(1, 1, 100, true, false), Some(100));
        assert_eq!(b258::sub_4b9df0_alpha(1, 1, 100, true, true), Some(255));
        assert_eq!(b258::sub_4b9df0_alpha(1, 0, 100, false, false), None);
        assert_eq!(b258::sub_4b9df0_base_color(true, false, 0xAA), 0xAA90_8080);
        assert_eq!(b258::sub_4b9df0_base_color(false, true, 0xAA), 0xAAFF_FFFF);
        assert_eq!(
            b258::sub_4b9df0_base_color(false, false, 0xAA),
            (0xAAu32 << 24) + 3_471_829
        );
    }

    #[test]
    fn upgrade50_sub_4bc240_mode_table_and_thresholds() {
        let base = b221::Sub4bc240Inputs {
            alive_4ec810: false,
            word200: 5,
            mode_4b9110: 0,
            flags8: 0x30,
            hi198: 3,
            hi92: 0,
            limit_table: 100,
            threshold_821b30: 0,
            v12: 0,
            v13: 0,
            v14: 0,
            v15: 0,
        };
        let mut dead = base;
        let dead_out = b221::sub_4bc240_step(&mut dead);
        assert_eq!((dead_out.word200, dead_out.flags8), (-1, 0x10));
        assert_eq!(dead_out.adjusted, None);
        for (mode, v11, amount) in [(3, 0, 10), (4, 0, 0), (5, 1, 0), (6, 1, 10)] {
            let mut s = base;
            s.alive_4ec810 = true;
            s.word200 = -1;
            s.mode_4b9110 = mode;
            s.hi198 = 3;
            s.threshold_821b30 = 35;
            s.v12 = 20;
            s.v13 = 30;
            s.v14 = 10;
            s.v15 = 7;
            let o = b221::sub_4bc240_step(&mut s);
            assert_eq!(o.word200, mode);
            assert_eq!(o.flags8 & 0x20, 0x20);
            assert_eq!(o.adjusted, Some((amount, v11)), "mode {mode}");
        }
        let mut s = base;
        s.alive_4ec810 = true;
        s.word200 = 3;
        s.hi198 = 3;
        s.threshold_821b30 = 15;
        s.v12 = 20;
        s.v13 = 30;
        s.v14 = 10;
        s.v15 = 7;
        assert_eq!(b221::sub_4bc240_step(&mut s).adjusted, Some((0, 0)));
        let mut s = base;
        s.alive_4ec810 = true;
        s.word200 = 3;
        s.hi198 = 3;
        s.threshold_821b30 = 25;
        s.v12 = 20;
        s.v13 = 30;
        s.v14 = 10;
        s.v15 = 7;
        assert_eq!(b221::sub_4bc240_step(&mut s).adjusted, Some((5, 0)));
        let mut s = base;
        s.alive_4ec810 = true;
        s.word200 = 3;
        s.hi198 = 2;
        assert_eq!(b221::sub_4bc240_step(&mut s).adjusted, None);
        let mut s = base;
        s.alive_4ec810 = true;
        s.word200 = 3;
        s.hi198 = 3;
        s.limit_table = 3;
        assert_eq!(b221::sub_4bc240_step(&mut s).adjusted, None);
    }

    #[test]
    fn upgrade50_sub_4bd440_slide_animation_and_key_modes() {
        assert_eq!(b224::sub_4bd440_anim_step(2, 670, 100), (3, 680));
        assert_eq!(b224::sub_4bd440_anim_step(2, 600, 100), (2, 620));
        assert_eq!(b224::sub_4bd440_anim_step(1, 110, 100), (0, 100));
        assert_eq!(b224::sub_4bd440_anim_step(1, 150, 100), (1, 130));
        assert_eq!(b224::sub_4bd440_anim_step(0, 50, 100), (0, 50));
        assert_eq!(b224::sub_4bd440_key_event(0, 0, 0), (1, 0));
        assert_eq!(b224::sub_4bd440_key_event(2, 4, 1), (1, 0));
        assert_eq!(b224::sub_4bd440_key_event(1, 0, 0), (8, 0));
        assert_eq!(b224::sub_4bd440_key_event(3, 3, 2), (1, 6));
        assert_eq!(b224::sub_4bd440_key_event(3, 0, 2), (0, 1));
        assert_eq!(b224::sub_4bd440_key_event(3, 0, 1), (1, 2));
        assert_eq!(b224::sub_4bd440_key_event(3, 1, 2), (1, 2));
        assert_eq!(b224::sub_4bd440_key_event(4, 0, 0), (0, 0));
    }

    #[test]
    fn upgrade50_sub_4c29a0_all_preset_branches() {
        use b213::Sub4c29a0Table::*;
        assert_eq!(b213::sub_4c29a0_pick(true, 9, 9, 0, 0, 0, 0), A);
        assert_eq!(b213::sub_4c29a0_pick(false, 5, 0, 0, 0, 0, 0), None);
        assert_eq!(b213::sub_4c29a0_pick(false, 5, 1, 0, 0, 0, 0), B);
        assert_eq!(b213::sub_4c29a0_pick(false, 0, 0, 1, 0, 0, 0), C);
        assert_eq!(b213::sub_4c29a0_pick(false, 0, 0, 2, 2, 0, 0), D);
        assert_eq!(b213::sub_4c29a0_pick(false, 0, 0, 2, 0, 1, 0), E);
        assert_eq!(b213::sub_4c29a0_pick(false, 0, 0, 2, 0, 0, 0), F);
        assert_eq!(
            b213::sub_4c29a0_pick(false, 0, 0, 0, 0, 0, 4),
            DefaultSpecial
        );
        assert_eq!(b213::sub_4c29a0_pick(false, 0, 0, 0, 0, 0, 0), G);
    }

    #[test]
    fn upgrade50_sub_4c95a0_heightfield_normalize_and_blur() {
        let mut g = [128.0f32; b258::SUB_4C95A0_GRID * b258::SUB_4C95A0_GRID];
        b258::sub_4c95a0_normalize(&mut g);
        for &v in &g {
            close(v, 127.5);
        }
        let mut b = [128.0f32; 169];
        b[0] = 255.0;
        b258::sub_4c95a0_blur(&mut b, 255.0);
        close(b[1], 133.68288);
        close(b[0], 255.0);
        let mut g2 = [200.0f32; 169];
        b258::sub_4c95a0_normalize(&mut g2);
        close(g2[0], 223.125);
        let mut g3 = [64.0f32; 169];
        b258::sub_4c95a0_normalize(&mut g3);
        close(g3[0], 37.34388);
    }

    #[test]
    fn upgrade50_sub_4cb1b0_inline_vector_ops() {
        assert_eq!(
            b257::sub_4cb1b0_sub3([1.0, 2.0, 3.0], [4.0, 1.0, 2.0]),
            [-3.0, 1.0, 1.0]
        );
        assert_eq!(
            b257::sub_4cb1b0_add3([1.0, 2.0, 3.0], [4.0, 1.0, 2.0]),
            [5.0, 3.0, 5.0]
        );
        assert_eq!(
            b257::sub_4cb1b0_scale3([1.0, 2.0, 3.0], 0.5),
            [0.5, 1.0, 1.5]
        );
    }

    #[test]
    fn upgrade50_sub_4cb810_ring_wrap_visibility_and_source_order() {
        assert_eq!(b257::sub_4cb810_wrap16(15, 1), 0);
        assert_eq!(b257::sub_4cb810_wrap16(10, 7), 1);
        assert!(!b257::sub_4cb810_visible(1, 1, 1, 1));
        assert!(b257::sub_4cb810_visible(3, 1, 0, 1));
        assert!(b257::sub_4cb810_visible(16, 16, 16, 0));
        assert!(!b257::sub_4cb810_visible(16, 16, 16, 17));
        assert!(b257::sub_4cb810_swap_sources(8, true));
        assert!(!b257::sub_4cb810_swap_sources(7, true));
        assert!(!b257::sub_4cb810_swap_sources(8, false));
    }

    #[test]
    fn upgrade50_sub_4cbcf0_grid_level_alpha_and_argb_scale() {
        assert_eq!(b260::sub_4cbcf0_level(-3), 1);
        assert_eq!(b260::sub_4cbcf0_level(0), 1);
        assert_eq!(b260::sub_4cbcf0_level(12), 12);
        assert_eq!(b260::sub_4cbcf0_level(13), 12);
        assert_eq!(b260::sub_4cbcf0_alpha_factor(1.0), 255);
        assert_eq!(b260::sub_4cbcf0_alpha_factor(1.5), 255);
        assert_eq!(b260::sub_4cbcf0_alpha_factor(0.5), 128);
        assert_eq!(b260::sub_4cbcf0_alpha_factor(0.0), 0);
        assert_eq!(b260::sub_4cbcf0_scale_argb(0xFF80_FF80, 128), 0x0040_8040);
        assert_eq!(b260::sub_4cbcf0_scale_argb(0xFFFF_FFFF, 255), 0x00FE_01FE);
        close(b260::sub_4cbcf0_fade(60, 100), 0.4);
        close(b260::sub_4cbcf0_depth_alpha(3000.0, 1.0), 0.5);
        assert!(b260::sub_4cbcf0_depth_in_range(6000.0));
        assert!(!b260::sub_4cbcf0_depth_in_range(6000.1));
        assert_eq!(b260::sub_4cbcf0_grid_bytes(1), 192);
        assert_eq!(b260::sub_4cbcf0_grid_bytes(2), 768);
        assert_eq!(b260::sub_4cbcf0_grid_bytes(12), 27648);
    }

    #[test]
    fn upgrade50_sub_4d6080_percent_and_bar_colour_thresholds() {
        assert_eq!(b224::sub_4d6080_percent(0.5), 50);
        assert_eq!(b224::sub_4d6080_percent(0.999), 99);
        assert_eq!(b224::sub_4d6080_percent(1.0), 100);
        assert_eq!(b224::sub_4d6080_percent(1.5), 100);
        assert_eq!(b224::sub_4d6080_bar_color(32), -9_936_268);
        assert_eq!(b224::sub_4d6080_bar_color(33), -5_024_256);
        assert_eq!(b224::sub_4d6080_bar_color(66), -5_024_256);
        assert_eq!(b224::sub_4d6080_bar_color(67), -5_046_272);
    }

    #[test]
    fn upgrade50_sub_4d7770_label_colors_and_row_positions() {
        assert_eq!(b213::sub_4d7770_label(1, 5, "Cars"), "Cars");
        assert_eq!(b213::sub_4d7770_label(2, 5, "Cars"), "Cars");
        assert_eq!(b213::sub_4d7770_label(0, 1, "Cars"), "Cars");
        assert_eq!(b213::sub_4d7770_label(0, 5, "Cars"), "5 Cars");
        assert_eq!(b213::sub_4d7770_color(4), -4_144_960);
        assert_eq!(b213::sub_4d7770_color(5), -4_144_960);
        assert_eq!(b213::sub_4d7770_color(6), -1_610_941_952);
        assert_eq!(b213::sub_4d7770_color(7), -1_610_941_952);
        assert_eq!(b213::sub_4d7770_color(0), -11_513_776);
        assert_eq!(b213::sub_4d7770_row_ys(3.0, 0.5, 3), vec![3.0, 3.5, 4.0]);
    }

    #[test]
    fn upgrade50_sub_4d8050_projected_clip_code_boundaries() {
        let f = |v: f32| v.to_bits() as i32;
        let (mx, xx, my, xy) = (f(0.0), f(3840.0), f(120.0), f(2040.0));
        assert_eq!(
            b224::sub_4d8050_clip_flags(1920.0, 1020.0, 0.5, f(1.0), mx, xx, my, xy),
            0
        );
        assert_eq!(
            b224::sub_4d8050_clip_flags(1920.0, 1020.0, 1.0, f(1.0), mx, xx, my, xy),
            16
        );
        assert_eq!(
            b224::sub_4d8050_clip_flags(1920.0, 1020.0, -0.1, f(1.0), mx, xx, my, xy),
            16
        );
        assert_eq!(
            b224::sub_4d8050_clip_flags(-1.0, 1020.0, 0.5, f(1.0), mx, xx, my, xy),
            1
        );
        assert_eq!(
            b224::sub_4d8050_clip_flags(4000.0, 1020.0, 0.5, f(1.0), mx, xx, my, xy),
            2
        );
        assert_eq!(
            b224::sub_4d8050_clip_flags(1920.0, -1.0, 0.5, f(1.0), mx, xx, my, xy),
            8
        );
        assert_eq!(
            b224::sub_4d8050_clip_flags(1920.0, 3000.0, 0.5, f(1.0), mx, xx, my, xy),
            4
        );
        assert_eq!(
            b224::sub_4d8050_clip_flags(-1.0, -1.0, 0.5, f(1.0), mx, xx, my, xy),
            9
        );
    }

    #[test]
    fn upgrade50_sub_4d9cf0_half_floor_signed_bits() {
        assert_eq!(b224::sub_4d9cf0_half_floor(0x3EFF_FFFFu32 as i32), 0.5);
        assert_eq!(b224::sub_4d9cf0_half_floor(0x3F00_0000), 0.5);
        assert_eq!(b224::sub_4d9cf0_half_floor(0x3F80_0000), 1.0);
        assert_eq!(b224::sub_4d9cf0_half_floor(0xBF80_0000u32 as i32), 0.5);
        assert_eq!(b224::sub_4d9cf0_half_floor(0x4040_0000), 3.0);
    }

    #[test]
    fn upgrade50_sub_4dc260_clamp_center_normalize_and_pack() {
        assert_eq!(b211::sub_4dc260_clamp_bits(0x3E00_0000), 0x3F80_0000);
        assert_eq!(b211::sub_4dc260_clamp_bits(0x4040_0000), 0x4040_0000);
        assert_eq!(b211::sub_4dc260_clamp_bits(0x4100_0000), 0x4080_0000);
        let ring = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)];
        let (pts, cx, cy) = b211::sub_4dc260_normalize(&ring);
        assert_eq!(pts.len(), 5);
        close(cx, -5.0);
        close(cy, -5.0);
        close(pts[1].0, 0.1);
        close(pts[1].1, -0.1);
        close(pts[3].0, -0.1);
        close(pts[3].1, 0.1);
        assert_eq!(pts[4], pts[0]);
        let (empty, ex, ey) = b211::sub_4dc260_normalize(&[]);
        assert!(empty.is_empty());
        assert_eq!((ex, ey), (0.0, 0.0));
        assert_eq!(
            b211::sub_4dc260_pack_color(0x12, 0x34, 0x56, 3),
            0xFF12_3456
        );
        assert_eq!(b211::sub_4dc260_pack_color(0, 0, 0, 0), 0xFF00_0000);
        assert_eq!(sub_4dc260_brightness(255), 255);
        assert_eq!(sub_4dc260_brightness(1), 24);
        assert_eq!(sub_4dc260_brightness(10), 40);
    }

    #[test]
    fn upgrade50_sub_4dc790_heading_wraps_and_angle() {
        let (c, s) = b224::sub_4dc790_angle(0.25, false, false);
        close(c, 0.0);
        close(s, 1.0);
        let (c, s) = b224::sub_4dc790_angle(0.5, false, true);
        close(c, 1.0);
        close(s, 0.0);
        let (c, s) = b224::sub_4dc790_angle(0.75, true, true);
        close(c, 0.0);
        close(s, -1.0);
        let (c, s) = b224::sub_4dc790_angle(0.0, false, false);
        close(c, 1.0);
        close(s, 0.0);
        let (c2, s2) = b224::sub_4dc790_angle(0.6, false, false);
        close(c2, (0.6f32 * 6.283_185_5).cos());
        close(s2, (0.6f32 * 6.283_185_5).sin());
    }

    #[test]
    fn upgrade50_sub_4df9c0_cylindrical_cell_and_scale() {
        close(b213::sub_4df9c0_scale(16, 1.0), 0.0625);
        close(b213::sub_4df9c0_scale(16, 0.25), 0.0625);
        close(b213::sub_4df9c0_scale(256, 2.0), 2.0);
        let cell = b213::sub_4df9c0_cell(0, 0, 320.0, 256.0, 1.0).unwrap();
        close(cell[0][0], 320.0);
        close(cell[0][1], 256.0);
        close(cell[1][0], 336.0625);
        assert!(b213::sub_4df9c0_cell(1000, 0, 0.0, 0.0, 1.0).is_none());
    }

    #[test]
    fn upgrade50_sub_4e2960_entry_predicate_and_table_index() {
        let all = (1, 1, false, 2, 1, 0, 10);
        assert!(b223::sub_4e2960_accepts(
            all.0, all.1, all.2, all.3, all.4, all.5, all.6
        ));
        for i in 0..7 {
            let mut v = all;
            match i {
                0 => v.0 = 2,
                1 => v.1 = 0,
                2 => v.2 = true,
                3 => v.3 = 1,
                4 => v.4 = 0,
                5 => v.5 = 1,
                _ => v.6 = 11,
            }
            assert!(
                !b223::sub_4e2960_accepts(v.0, v.1, v.2, v.3, v.4, v.5, v.6),
                "case {i}"
            );
        }
        assert_eq!(b223::sub_4e2960_table_index(2, 0x25), 477);
        assert_eq!(b223::sub_4e2960_table_index(0, 0xFF), 279);
    }

    #[test]
    fn upgrade50_sub_4e3020_particle_projection_and_clip_flags() {
        let base = b209::ParticleProjInput {
            a1: [0.0; 26],
            a2: 0.0,
            a3: 0.0,
            a4: 0.0,
            a6: 1.0,
            a7_bits: 0,
            a8: 0.0,
        };
        let inp = b209::ParticleProjInput {
            a4: 0.0,
            a1: {
                let mut a = [0.0; 26];
                a[16] = 2.0;
                a
            },
            ..base
        };
        let p = b209::sub_4e3020(&inp).unwrap();
        close(p.x, 1920.0);
        close(p.y, 1020.0);
        close(p.w, 2.0);
        close(p.z, 0.5);
        assert_eq!(p.clip, 0);
        assert!(b209::sub_4e3020(&b209::ParticleProjInput { a6: 0.0, ..inp }).is_none());
        let mut wide = inp;
        wide.a1[14] = 3.0;
        let p = b209::sub_4e3020(&wide).unwrap();
        assert_eq!(p.clip & 2, 2);
        let mut low = inp;
        low.a1[15] = 4.0;
        let p = b209::sub_4e3020(&low).unwrap();
        assert_eq!(p.clip & 8, 8);
        let mut high = inp;
        high.a1[16] = 300.0;
        assert!(b209::sub_4e3020(&high).is_some());
        high.a1[16] = 300.1;
        assert!(b209::sub_4e3020(&high).is_none());
        let mut tiny = inp;
        tiny.a1[16] = 1.0;
        assert!(b209::sub_4e3020(&tiny).is_none());
    }

    #[test]
    fn upgrade50_sub_4e41b0_float_coordinate_clip_flags() {
        let f = |v: f32| v.to_bits() as i32;
        let (mx, xx, my, xy) = (f(0.0), f(3840.0), f(120.0), f(2040.0));
        assert_eq!(
            b224::sub_4e41b0_clip_flags(1920.0, 1020.0, f(1.0), mx, xx, my, xy),
            0
        );
        assert_eq!(
            b224::sub_4e41b0_clip_flags(1920.0, 1020.0, 1_065_352_960, mx, xx, my, xy),
            16
        );
        assert_eq!(
            b224::sub_4e41b0_clip_flags(-1.0, 1020.0, f(1.0), mx, xx, my, xy),
            1
        );
        assert_eq!(
            b224::sub_4e41b0_clip_flags(4000.0, 1020.0, f(1.0), mx, xx, my, xy),
            2
        );
        assert_eq!(
            b224::sub_4e41b0_clip_flags(1920.0, -1.0, f(1.0), mx, xx, my, xy),
            8
        );
        assert_eq!(
            b224::sub_4e41b0_clip_flags(1920.0, 3000.0, f(1.0), mx, xx, my, xy),
            4
        );
        assert_eq!(
            b224::sub_4e41b0_clip_flags(-1.0, -1.0, f(1.0), mx, xx, my, xy),
            9
        );
    }

    #[test]
    fn upgrade50_sub_4eb5d0_carp_text_and_car_viv_paths() {
        assert_eq!(
            b213::sub_4eb5d0_paths("C:\\CARS\\"),
            Some((
                "C:\\CARS\\carp.txt".to_string(),
                "C:\\CARS\\car.VIV".to_string()
            ))
        );
        assert_eq!(
            b213::sub_4eb5d0_paths("data/"),
            Some(("data/carp.txt".to_string(), "data/car.VIV".to_string()))
        );
        assert!(b213::sub_4eb5d0_paths("").is_none());
    }

    #[test]
    fn upgrade50_sub_4eb870_slot_bases_and_car_inclusion() {
        assert_eq!(
            b213::sub_4eb870_row_bases(3),
            (vec![15, 16, 17], vec![23, 24, 25])
        );
        assert_eq!(b213::sub_4eb870_row_bases(0), (vec![], vec![]));
        assert!(b213::sub_4eb870_include_car(0, 0, true));
        assert!(!b213::sub_4eb870_include_car(0xFFFF, 0xFFFF, true));
        assert!(!b213::sub_4eb870_include_car(4, 4, false));
        assert!(!b213::sub_4eb870_include_car(4, 5, true));
    }

    #[test]
    fn upgrade50_sub_4ef520_fce_descriptor_parser() {
        let mut data = vec![0u8; 256];
        data[16..20].copy_from_slice(&2u32.to_le_bytes());
        data[20..24].copy_from_slice(&80u32.to_le_bytes());
        data[24..28].copy_from_slice(&1u32.to_le_bytes());
        data[28..32].copy_from_slice(&120u32.to_le_bytes());
        data[80 + 4..80 + 6].copy_from_slice(&5u16.to_le_bytes());
        data[80 + 6..80 + 8].copy_from_slice(&7u16.to_le_bytes());
        data[120 + 4..120 + 6].copy_from_slice(&0u16.to_le_bytes());
        data[120 + 6..120 + 8].copy_from_slice(&3u16.to_le_bytes());
        let got = b213::sub_4ef520_descriptors(&data);
        assert_eq!(
            got,
            vec![
                Some(b213::Sub4ef520Descriptor {
                    pixel_offset: 99,
                    width: 5,
                    height: 7
                }),
                None
            ]
        );
    }

    #[test]
    fn upgrade50_sub_4ef730_fce_record_stride() {
        let mut data = vec![0u32; 12];
        data[0] = 2;
        data[1] = 3;
        data[10] = 3;
        data[11] = 1;
        let got = b213::sub_4ef730_records(&data, 3);
        assert_eq!(
            got,
            vec![
                Some(b213::Sub4ef730Record {
                    width: 2,
                    height: 3,
                    pixel_word_offset: 2
                }),
                None,
                Some(b213::Sub4ef730Record {
                    width: 3,
                    height: 1,
                    pixel_word_offset: 12
                })
            ]
        );
    }

    #[test]
    fn upgrade50_sub_4efb80_image_suffix_and_palette_index() {
        assert_eq!(b213::sub_4efb80_image_suffix(1, true, "img"), "img00.tga");
        assert_eq!(b213::sub_4efb80_image_suffix(2, true, "img"), "img.art");
        assert_eq!(b213::sub_4efb80_image_suffix(1, false, "img"), "img.art");
        let colors = [[1, 2, 3, 4], [5, 6, 7, 8], [9, 10, 11, 12]];
        assert_eq!(
            b213::sub_4efb80_palette_color(&colors, 4),
            Some([5, 6, 7, 8])
        );
        assert_eq!(
            b213::sub_4efb80_palette_color(&colors, 7),
            Some([5, 6, 7, 8])
        );
        assert_eq!(b213::sub_4efb80_palette_color(&colors, -1), None);
        assert_eq!(b213::sub_4efb80_palette_color(&[], 0), None);
    }

    #[test]
    fn upgrade50_sub_4f0580_full_transform_dot_and_colour() {
        let g = F0580Globals::default();
        let id = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let scale2 = [2.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 2.0];
        let src = [[1.0, 2.0, 3.0], [1.0, 2.0, 3.0]];
        let flags = [0u8, 0, 0, 0, 4, 0, 0, 0];
        let (pts, dots, colors) =
            sub_4f0580_upgrade(&src, &flags, &scale2, &id, [0.0, 0.0, 1.0], &g);
        assert_eq!(pts[0], [2.0, 4.0, 6.0]);
        assert_eq!(pts[1], [1.0, 2.0, 3.0]);
        close(dots[0], 6.0);
        close(dots[1], 3.0);
        assert_ne!(colors[0], g.fallback);
        assert_ne!(colors[1], g.fallback);
        let behind = [[0.0, 0.0, -1.0]];
        let flags = [0u8; 4];
        let (_, dots, colors) = sub_4f0580_upgrade(&behind, &flags, &id, &id, [0.0, 0.0, 1.0], &g);
        close(dots[0], -1.0);
        assert_eq!(colors[0], g.fallback);
        let bright = [[0.0, 0.0, 100.0]];
        let (_, _, colors) = sub_4f0580_upgrade(&bright, &flags, &id, &id, [0.0, 0.0, 1.0], &g);
        assert_eq!(colors[0], 0xFFFF_FFFF);
        let unit = [[0.0, 0.0, 1.0]];
        let (_, _, colors) = sub_4f0580_upgrade(&unit, &flags, &id, &id, [0.0, 0.0, 1.0], &g);
        let expect = (0xFFu32 << 24) | (242u32 << 16) | (241u32 << 8) | 227;
        assert_eq!(colors[0], expect);
        let mut old = src;
        let oflags = [0u8; 8];
        b177::sub_4f0580_transform_vertices(&mut old, &oflags, &scale2, &id);
        assert_eq!(old[0], [2.0, 4.0, 6.0]);
    }

    #[test]
    fn upgrade50_sub_4f0e00_and_4f1120_full_matrix_chain_and_callbacks() {
        let id = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let scale2 = [2.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 2.0];
        let p = chain_3x3_1120(
            [1.0, 2.0, 3.0],
            &id,
            [10.0, 20.0, 30.0],
            &id,
            [1.0, 1.0, 1.0],
        );
        assert_eq!(p, [12.0, 23.0, 34.0]);
        let q = chain_3x3_1120(
            [1.0, 2.0, 3.0],
            &scale2,
            [10.0, 20.0, 30.0],
            &scale2,
            [1.0, 1.0, 1.0],
        );
        assert_eq!(q, [25.0, 49.0, 73.0]);
        assert_eq!(
            b209::sub_4f1120(
                [1.0, 2.0, 3.0],
                &scale2,
                [10.0, 20.0, 30.0],
                &scale2,
                [1.0, 1.0, 1.0]
            ),
            q
        );
        assert_eq!(
            b209::sub_4f0e00(
                [1.0, 2.0, 3.0],
                &scale2,
                [10.0, 20.0, 30.0],
                &scale2,
                [1.0, 1.0, 1.0]
            ),
            q
        );
        let (q2, events) = sub_4f1120_upgrade(
            [1.0, 2.0, 3.0],
            &scale2,
            [10.0, 20.0, 30.0],
            &scale2,
            [1.0, 1.0, 1.0],
            true,
            4,
        );
        assert_eq!(q2, q);
        assert_eq!(events, vec!["54B9E0(a8,a7)", "4F04A0", "4F0580", "4F0A70"]);
        let (_, events) = sub_4f1120_upgrade([0.0; 3], &id, [0.0; 3], &id, [0.0; 3], false, 0);
        assert!(events.contains(&"4F0830"));
        let (q3, z, events) = sub_4f0e00_upgrade(
            [1.0, 2.0, 3.0],
            &scale2,
            [10.0, 20.0, 30.0],
            &scale2,
            [1.0, 1.0, 1.0],
            false,
            1,
        );
        assert_eq!(q3, q);
        close(z as f32, 73.0);
        assert_eq!(
            events,
            vec![
                "54B9E0(a8,a5)",
                "54B9E0(a7)",
                "454100",
                "4F0830",
                "54B9E0(5BD018)",
                "4F09D0",
                "4F0A70",
                "4F07E0"
            ]
        );
        let (_, _, events) = sub_4f0e00_upgrade([0.0; 3], &id, [0.0; 3], &id, [0.0; 3], true, 0);
        assert!(events.contains(&"4F0860"));
        assert!(!events.contains(&"4F09D0"));
        assert_eq!(
            b209::sub_4f0e00([4.0, 5.0, 6.0], &[0.0; 9], [0.0; 3], &[0.0; 9], [0.0; 3]),
            [0.0, 0.0, 0.0]
        );
    }

    #[test]
    fn upgrade50_sub_4f60a0_velocity_response_all_gates_and_friction() {
        let ident = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let base = b209::VelocityResponseInput {
            active: true,
            ptr1140_nonzero: true,
            flags504: 0,
            speed128: 1.0,
            field412: 20.0,
            drag1400: 0.0,
            ptr516: 2.0,
            v33: 0.225,
            flags505: 0,
            low_matrix: ident,
            basis: ident,
            word420: false,
            velocity: [0.0, 1.0, 0.0],
        };
        let out = b209::sub_4f60a0(&base);
        close(out.v29, 2.0);
        close(out.velocity[1], 0.55);
        close(out.v13, 0.55);
        let mut blocked = base;
        blocked.flags504 = 0x10;
        assert_eq!(b209::sub_4f60a0(&blocked).velocity, [0.0, 1.0, 0.0]);
        let mut slow = base;
        slow.speed128 = 0.75;
        assert_eq!(b209::sub_4f60a0(&slow).velocity, [0.0, 1.0, 0.0]);
        let mut field = base;
        field.field412 = 10.0;
        assert_eq!(b209::sub_4f60a0(&field).velocity, [0.0, 1.0, 0.0]);
        let mut dragged = base;
        dragged.drag1400 = 0.2;
        dragged.flags505 = 2;
        dragged.v33 = -1.0;
        let out = b209::sub_4f60a0(&dragged);
        close(out.v29, 2.0 * (1.0 - 0.2 * 0.2) * 2.0);
        close(out.velocity[1], 1.0);
        let mut friction = base;
        friction.speed128 = 0.1;
        friction.word420 = true;
        friction.velocity = [1.0, 0.0, 0.0];
        let out = b209::sub_4f60a0(&friction);
        close(out.velocity[0], 1.0 - 0.0040000002 * 0.03125);
        close(out.velocity[2], 0.0);
        let mut inactive = base;
        inactive.active = false;
        assert_eq!(b209::sub_4f60a0(&inactive).velocity, [0.0, 1.0, 0.0]);
        let mut no_ptr = base;
        no_ptr.ptr1140_nonzero = false;
        assert_eq!(b209::sub_4f60a0(&no_ptr).velocity, [0.0, 1.0, 0.0]);
    }

    #[test]
    fn upgrade50_sub_4f64e0_planar_distance_and_coast_velocity() {
        close(b213::sub_4f64e0_planar_distance(3.0, 4.0), 5.0);
        close(b213::sub_4f64e0_planar_distance(-3.0, -4.0), 5.0);
        close(b213::sub_4f64e0_planar_distance(1.0, 2.0), 5.0f32.sqrt());
        close(b213::sub_4f64e0_planar_distance(0.0, 0.0), 0.0);
        close(b213::sub_4f64e0_coast_velocity(1.0, true), 0.938_687_5);
        close(b213::sub_4f64e0_coast_velocity(1.0, false), 0.693_437_5);
        assert_eq!(
            b213::sub_4f64e0_coast_velocity(0.0, true),
            f32::from_bits(0xBD7B_22D1)
        );
        assert_eq!(
            b213::sub_4f64e0_coast_velocity(0.0, false),
            f32::from_bits(0xBE9C_F5C3)
        );
    }

    #[test]
    fn upgrade50_sub_4f77e0_timeline_flow_tree() {
        let base = b209::TimelineFlowInput {
            a1: 0,
            a2: 0,
            f73b0_nonzero: false,
            d7c4bec: 0,
            d7c4bf4: 0,
            in_b38: 0,
            in_b40: 0,
            in_b18: 0,
            w82650e: 0,
            d826518: 0,
        };
        let o = b209::sub_4f77e0(&base);
        assert_eq!(o.ret, 11);
        assert_eq!(o.out_b38, 2);
        assert!(o.events.contains(&"sub_4F7720:1"));
        assert!(!o.events.contains(&"sub_4A4B50"));
        let o = b209::sub_4f77e0(&b209::TimelineFlowInput { a1: 1, ..base });
        assert_eq!(o.ret, 12);
        assert_eq!(o.out_b38, 0);
        assert!(o.events.contains(&"sub_4A4B50"));
        let o = b209::sub_4f77e0(&b209::TimelineFlowInput {
            f73b0_nonzero: true,
            ..base
        });
        assert_eq!(o.ret, 11);
        let o = b209::sub_4f77e0(&b209::TimelineFlowInput {
            f73b0_nonzero: true,
            a1: 1,
            ..base
        });
        assert_eq!(o.ret, 12);
        let o = b209::sub_4f77e0(&b209::TimelineFlowInput {
            f73b0_nonzero: true,
            d7c4bec: 2,
            d826518: 1,
            a1: 1,
            ..base
        });
        assert_eq!(o.ret, 11);
        let o = b209::sub_4f77e0(&b209::TimelineFlowInput {
            f73b0_nonzero: true,
            a2: 1,
            a1: 1,
            ..base
        });
        assert!(o.events.contains(&"sub_4C2030"));
        let o = b209::sub_4f77e0(&b209::TimelineFlowInput {
            a1: 1,
            in_b18: 1,
            in_b40: 1,
            d7c4bf4: 4,
            ..base
        });
        assert_eq!(o.events.iter().filter(|e| **e == "sub_521060").count(), 1);
        assert!(o.events.contains(&"store_7C4BE4:=0"));
        assert!(o.events.contains(&"sub_4974D0"));
        assert_eq!(o.ret, 11);
        assert_eq!(o.out_b18, 0);
        assert!(!o.events.contains(&"sub_4A4B50"));
        let o = b209::sub_4f77e0(&b209::TimelineFlowInput {
            a1: 1,
            d7c4bec: 2,
            ..base
        });
        assert_eq!((o.out_b38, o.ret), (2, 11));
        assert!(o.events.contains(&"sub_4F7720:1"));
    }

    #[test]
    fn upgrade50_sub_4f1a30_open_connection_branches() {
        let base = b209::ConnectOpenInput {
            name: "abc".to_string(),
            d82651c: 1,
            d823e00_was_nonzero: true,
            has_entry: false,
            plugin_ok: true,
            sub_556fd0_ok: true,
            sub_557190_ok: true,
            lookup: |_| 0,
        };
        let o = b209::sub_4f1a30(&base);
        assert_eq!(o.ret, 1);
        assert_eq!(o.d826518, 3);
        assert_eq!(o.d8244d8, 0x0FFF_FFFF);
        assert_eq!(o.byte826544, 1);
        assert_eq!(o.d82656a, 0);
        assert_eq!(o.hiword_826566, 1);
        assert_eq!(o.name, "abc");
        assert_eq!(o.d823d44, 8);
        assert_eq!(o.d823e00, 1);
        assert_eq!(o.d8244d4, 1);
        assert_eq!(o.slot_words, [-1; 7]);
        assert!(o.events.contains(&"sub_557120"));
        assert!(o.events.contains(&"sub_556FD0:1030"));
        assert!(o.events.contains(&"sub_4FB9C0"));
        assert!(!o.events.contains(&"sub_557190"));
        let mut fail = base.clone();
        fail.sub_556fd0_ok = false;
        let o = b209::sub_4f1a30(&fail);
        assert_eq!(o.ret, 0);
        assert_eq!(o.d8244d4, 0);
        let mut entry = base.clone();
        entry.has_entry = true;
        entry.d82651c = 0;
        entry.d823e00_was_nonzero = false;
        let o = b209::sub_4f1a30(&entry);
        assert_eq!(o.d823d44, 2);
        assert_eq!(o.d823e00, 1);
        assert!(o.events.contains(&"sub_556FD0:0"));
        assert!(o.events.contains(&"sub_557190"));
        assert_eq!(o.ret, 1);
        let mut bad = entry.clone();
        bad.sub_557190_ok = false;
        let o = b209::sub_4f1a30(&bad);
        assert_eq!(o.ret, 0);
        assert!(o.events.contains(&"sub_557510"));
        assert!(o.events.contains(&"sub_4E9E00"));
    }

    #[test]
    fn upgrade50_sub_4f1c50_connect_init_and_wait_loops() {
        let base = b209::ConnectInitInput {
            has_entry: false,
            plugin_ready: true,
            accept_ready: true,
            abort: false,
            result_ok: true,
            byte823cb0_nonzero: false,
            ready_appended: true,
        };
        let o = b209::sub_4f1c50(&base);
        assert_eq!(o.ret, 1);
        assert_eq!(o.byte826544, 1);
        assert_eq!(o.word82650c, 0);
        assert_eq!(o.d826518, 3);
        assert_eq!(o.d82651c, 1);
        assert_eq!(o.d8244d8, -1);
        assert_eq!(o.word82650e, 0);
        assert!(o.events.contains(&"sub_4FC3F0!=0"));
        let o = b209::sub_4f1c50(&b209::ConnectInitInput {
            has_entry: true,
            plugin_ready: false,
            ..base
        });
        assert_eq!(o.ret, 0);
        assert!(o.events.contains(&"sub_481FF0"));
        assert!(!o.events.contains(&"sub_4FB9C0"));
        let o = b209::sub_4f1c50(&b209::ConnectInitInput {
            has_entry: true,
            abort: true,
            ..base
        });
        assert_eq!(o.ret, 0);
        assert!(o.events.contains(&"sub_4F23A0"));
        let o = b209::sub_4f1c50(&b209::ConnectInitInput {
            abort: true,
            ..base
        });
        assert_eq!((o.ret, o.word82650e, o.d8244d8), (0, 1, -1));
        assert!(o.events.contains(&"word82650E:=1"));
        let o = b209::sub_4f1c50(&b209::ConnectInitInput {
            ready_appended: false,
            ..base
        });
        assert_eq!((o.ret, o.word82650e, o.d8244d8), (0, 1, -1));
        let o = b209::sub_4f1c50(&b209::ConnectInitInput {
            result_ok: false,
            byte823cb0_nonzero: true,
            ..base
        });
        assert_eq!((o.ret, o.word82650e), (0, 1));
        assert!(o.events.contains(&"sub_47C450"));
        assert!(!o.events.contains(&"sub_481FF0"));
    }

    #[test]
    fn upgrade50_sub_4f5b20_gate_and_pitch_scale() {
        assert!(!b223::sub_4f5b20_first_gate(-0.1, true, 1, 0.9722222));
        assert!(b223::sub_4f5b20_first_gate(-0.1, true, 1, 0.9722223));
        assert!(!b223::sub_4f5b20_first_gate(0.0, true, 1, 1.0));
        assert!(!b223::sub_4f5b20_first_gate(-0.1, false, 1, 1.0));
        assert!(!b223::sub_4f5b20_first_gate(-0.1, true, 0, 1.0));
        close(b223::sub_4f5b20_pitch_scale(-2.0), 8.0);
        close(b223::sub_4f5b20_pitch_scale(0.5), 2.0);
        assert_eq!(b223::SUB_4F5B20_DBL_59A4ED.to_bits(), 0x3FEF_1C71_C71C_71C7);
    }

    #[test]
    fn upgrade50_sub_4cb610_and_4cb3e0_ring_emission() {
        let upper: Vec<[i32; 8]> = (0..17)
            .map(|i| [100 + i as i32, 1, 2, 3, 4, 5, 6, 7])
            .collect();
        let lower: Vec<[i32; 8]> = (0..17)
            .map(|i| [200 + i as i32, 8, 9, 10, 11, 12, 13, 14])
            .collect();
        let quads = sub_4cb610_upgrade(0.5, &upper, &lower, false, 0x11, 0x22, || true);
        assert_eq!(quads.len(), 16);
        assert_eq!(quads[0].upload_index, 8);
        assert_eq!(quads[0].v5_v6_v7_v8[0][0], 200);
        assert_eq!(quads[0].v5_v6_v7_v8[1][0], 201);
        assert_eq!(quads[0].v5_v6_v7_v8[2][0], 101);
        assert_eq!(quads[0].v5_v6_v7_v8[3][0], 100);
        assert_eq!(quads[0].colors, [0x11, 0x11, 0x22, 0x22, 1]);
        let quads = sub_4cb610_upgrade(0.5, &upper, &lower, true, 0x11, 0x22, || true);
        assert_eq!(quads[0].v5_v6_v7_v8[0][0], 201);
        assert_eq!(quads[0].v5_v6_v7_v8[1][0], 200);
        assert_eq!(quads[0].v5_v6_v7_v8[2][0], 100);
        assert_eq!(quads[0].v5_v6_v7_v8[3][0], 101);
        assert_eq!(quads[8].upload_index, 0);
        let mut calls = 0;
        let quads = sub_4cb610_upgrade(0.0, &upper, &lower, false, 0, 0, || {
            calls += 1;
            calls % 2 == 0
        });
        assert_eq!(calls, 16);
        assert_eq!(quads.len(), 8);
        assert_eq!(quads[0].upload_index, 1);
        let cc: [i32; 16] = std::array::from_fn(|i| 1000 + i as i32);
        let d0: [i32; 16] = std::array::from_fn(|i| 2000 + i as i32);
        let quads = sub_4cb3e0_upgrade(3, &upper, &lower, 77, &cc, &d0, false, || true);
        assert_eq!(quads.len(), 16);
        assert_eq!(quads[0].upload_index, 3);
        assert_eq!(quads[0].colors, [1003, 77, 77, 2003, 0]);
        assert_eq!(quads[13].upload_index, 0);
        assert_eq!(quads[13].colors, [1000, 77, 77, 2000, 0]);
        let quads = sub_4cb3e0_upgrade(3, &upper, &lower, 77, &cc, &d0, true, || true);
        assert_eq!(quads[5].upload_index, 8);
        assert_eq!(quads[5].colors, [77, 77, 2008, 1008, 0]);
        assert_eq!(quads[5].v5_v6_v7_v8[0][0], 205);
        assert_eq!(quads[5].v5_v6_v7_v8[1][0], 206);
        assert_eq!(quads[5].v5_v6_v7_v8[2][0], 106);
        assert_eq!(quads[5].v5_v6_v7_v8[3][0], 105);
    }

    #[test]
    fn upgrade50_sub_4c3b10_retry_loop_and_empty_bucket() {
        let mut draws = [30, 0, 5].into_iter();
        let r = sub_4c3b10_upgrade(20, 50.0, 10.0, 40.0, [1, 1, 1], [0, 1, 2], || {
            draws.next().unwrap_or(0)
        })
        .unwrap();
        assert_eq!((r.0, r.1, r.2), (20, 0, 0));
        let mut draws = [34, 0].into_iter();
        let r = sub_4c3b10_upgrade(20, 48.0, 0.0, 200.0, [1, 2, 3], [0, 1, 2], || {
            draws.next().unwrap_or(0)
        })
        .unwrap();
        assert_eq!((r.0, r.1), (52, 1));
        let mut draws = [50, 0].into_iter();
        let r = sub_4c3b10_upgrade(20, 50.0, 0.0, 200.0, [1, 2, 3], [0, 1, 2], || {
            draws.next().unwrap_or(0)
        })
        .unwrap();
        assert_eq!((r.0, r.1), (70, 2));
        let mut draws = [0, 0].into_iter();
        let r = sub_4c3b10_upgrade(20, 50.0, 0.0, 200.0, [0, 3, 0], [1, 1, 2], || {
            draws.next().unwrap_or(0)
        })
        .unwrap();
        assert_eq!(r.1, 1);
        let mut draws = [0, 0].into_iter();
        let r = sub_4c3b10_upgrade(20, 50.0, 0.0, 200.0, [0, 0, 3], [0, 1, 2], || {
            draws.next().unwrap_or(0)
        })
        .unwrap();
        assert_eq!(r.1, 2);
        let mut draws = [0, 0].into_iter();
        let r = sub_4c3b10_upgrade(20, 50.0, 0.0, 200.0, [0, 0, 3], [2, 1, 0], || {
            draws.next().unwrap_or(0)
        })
        .unwrap();
        assert_eq!(r.1, 2);
        assert_eq!(b217::sub_4c3b10_adjust(10, 50.0), 10.0);
        assert_eq!(b217::sub_4c3b10_adjust(10, 100.0), 60.0);
        assert_eq!(b217::sub_4c3b10_adjust(0, 0.0), -50.0);
        assert!(b217::sub_4c3b10_needs_reroll(-50.0, 0.0, 100.0));
        assert!(!b217::sub_4c3b10_needs_reroll(50.0, 0.0, 100.0));
        assert_eq!(b217::sub_4c3b10_bucket(68, [1, 1, 1]), 2);
        assert_eq!(b217::sub_4c3b10_bucket(35, [1, 0, 0]), 0);
        assert_eq!(b217::sub_4c3b10_bucket(67, [1, 1, 1]), 1);
        assert_eq!(b217::sub_4c3b10_bucket(34, [1, 1, 1]), 0);
    }
}
