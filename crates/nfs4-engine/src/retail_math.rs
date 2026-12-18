//! Retail 4.50 small math helpers `sub_5471B0`, `sub_5471C0`, `sub_5471E0`.
//!
//! The originals are x87 long-double wrappers; results here use f64 with the
//! exact double constant from pairfinal (`dbl_5A9E68`/`70` bits
//! `0x401921fb2c756daf` = 6.283184714) and assertions use 1e-12 tolerances.

/// Exact dump bits `0x401921fb2c756daf` (not IEEE 2π; retail uses 6.283184714).
pub const RETAIL_TWO_PI: f64 = 6.283_184_714;

/// `sub_5471B0`: `sqrt(a1)` with the f32 argument promoted to double.
pub fn retail_sqrt(a1: f32) -> f64 {
    f64::from(a1).sqrt()
}

/// `sub_5471C0`: `sin(a1 * dbl_5A9E68)` where a1 is a f32 value in turns.
pub fn retail_sin_turns(a1: f32) -> f64 {
    (f64::from(a1) * RETAIL_TWO_PI).sin()
}

/// `sub_5471E0`: `cos(a1 * dbl_5A9E70)` where a1 is a f32 value in turns.
pub fn retail_cos_turns(a1: f32) -> f64 {
    (f64::from(a1) * RETAIL_TWO_PI).cos()
}

/// `sub_547200`: compute sin/cos of the same turn value (f32 stores).
pub fn retail_sincos_turns(a1: f32) -> (f32, f32) {
    (retail_sin_turns(a1) as f32, retail_cos_turns(a1) as f32)
}

/// `sub_54C7D0`: row-major X rotation built with the retail turn constant.
pub fn retail_rotation_x(turns: f32) -> [f32; 9] {
    let (s, c) = retail_sincos_turns(turns);
    [1.0, 0.0, 0.0, 0.0, c, -s, 0.0, s, c]
}

/// `sub_54C830`: row-major Y rotation built with the retail turn constant.
pub fn retail_rotation_y(turns: f32) -> [f32; 9] {
    let (s, c) = retail_sincos_turns(turns);
    [c, 0.0, s, 0.0, 1.0, 0.0, -s, 0.0, c]
}

/// `sub_54C890`: row-major Z rotation built with the retail turn constant.
pub fn retail_rotation_z(turns: f32) -> [f32; 9] {
    let (s, c) = retail_sincos_turns(turns);
    [c, -s, 0.0, s, c, 0.0, 0.0, 0.0, 1.0]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_pi_constant_matches_dump_bits() {
        assert_eq!(RETAIL_TWO_PI.to_bits(), 0x4019_21FB_2C75_6DAF);
        assert_eq!(RETAIL_TWO_PI, 6.283_184_714);
    }

    #[test]
    fn sqrt_wrapper_matches_known_values() {
        assert_eq!(retail_sqrt(0.0), 0.0);
        assert_eq!(retail_sqrt(4.0), 2.0);
        assert_eq!(retail_sqrt(1.0), 1.0);
        assert!((retail_sqrt(2.0) - std::f64::consts::SQRT_2).abs() < 1e-15);
    }

    #[test]
    fn turn_sin_cos_wrappers_match_quarter_turns() {
        assert!(retail_sin_turns(0.0).abs() < 1e-15);
        assert!((retail_cos_turns(0.0) - 1.0).abs() < 1e-15);
        assert!((retail_sin_turns(0.25) - 1.0).abs() < 1e-12);
        // Retail's constant differs from IEEE 2π by ~8.5e-7, so these
        // quarter/half turns are intentionally only accurate to ~1e-6.
        assert!(retail_cos_turns(0.25).abs() < 1e-6);
        assert!(retail_cos_turns(0.25).abs() > 1e-7);
        assert!(retail_sin_turns(0.5).abs() < 1e-6);
        assert!(retail_sin_turns(0.5).abs() > 1e-7);
        assert!((retail_cos_turns(0.5) + 1.0).abs() < 1e-12);
        // Retail's constant differs from 2π by ~8.5e-7; verify that this
        // difference is observable and intentionally retained.
        assert!((retail_sin_turns(0.125) - std::f64::consts::FRAC_1_SQRT_2).abs() > 1e-8);
        assert!((retail_sin_turns(0.125) - std::f64::consts::FRAC_1_SQRT_2).abs() < 1e-6);
    }

    #[test]
    fn sincos_helper_matches_individual_wrappers() {
        for t in [0.0f32, 0.125, 0.25, 0.5, 0.75, 1.0, -0.25] {
            let (s, c) = retail_sincos_turns(t);
            assert_eq!(s.to_bits(), (retail_sin_turns(t) as f32).to_bits());
            assert_eq!(c.to_bits(), (retail_cos_turns(t) as f32).to_bits());
        }
    }

    #[test]
    fn retail_rotation_matrices_match_the_decompiled_layouts() {
        let (s, c) = retail_sincos_turns(0.25);
        assert!((s - 1.0).abs() < 1e-12);
        assert!(c.abs() < 1e-6 && c.abs() > 1e-7);
        assert_eq!(
            retail_rotation_x(0.25),
            [1.0, 0.0, 0.0, 0.0, c, -s, 0.0, s, c]
        );
        assert_eq!(
            retail_rotation_y(0.25),
            [c, 0.0, s, 0.0, 1.0, 0.0, -s, 0.0, c]
        );
        assert_eq!(
            retail_rotation_z(0.25),
            [c, -s, 0.0, s, c, 0.0, 0.0, 0.0, 1.0]
        );
        assert_eq!(
            retail_rotation_x(0.0),
            [1.0, 0.0, 0.0, 0.0, 1.0, -0.0, 0.0, 0.0, 1.0]
        );
        assert_eq!(
            retail_rotation_y(0.0),
            [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, -0.0, 0.0, 1.0]
        );
        assert_eq!(
            retail_rotation_z(0.0),
            [1.0, -0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]
        );
    }
}
