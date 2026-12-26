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

/// `sub_546C50`: row-major X rotation with the opposite sign of
/// `retail_rotation_x` (the transpose/inverse convention used by the camera
/// composition caller).
pub fn retail_rotation_x_inverse(turns: f32) -> [f32; 9] {
    let (s, c) = retail_sincos_turns(turns);
    [1.0, 0.0, 0.0, 0.0, c, s, 0.0, -s, c]
}

/// `sub_546CB0`: row-major Y rotation with the opposite sign of
/// `retail_rotation_y`.
pub fn retail_rotation_y_inverse(turns: f32) -> [f32; 9] {
    let (s, c) = retail_sincos_turns(turns);
    [c, 0.0, -s, 0.0, 1.0, 0.0, s, 0.0, c]
}

/// `sub_546D10`: row-major Z rotation with opposite sign
/// (`[c,s,0; -s,c,0; 0,0,1]`), the transpose/inverse of `retail_rotation_z`.
pub fn retail_rotation_z_inverse(turns: f32) -> [f32; 9] {
    let (s, c) = retail_sincos_turns(turns);
    [c, s, 0.0, -s, c, 0.0, 0.0, 0.0, 1.0]
}

/// `sub_54B9E0`: row-major 3×3 matrix multiply. The original handles
/// destination aliasing via stack copies; taking inputs by value preserves
/// that behavior. Operation order follows the decompiled expression
/// `a[1]*b[3] + a[0]*b[0] + a[2]*b[6]`.
///
/// Round 709: the disassembly (0x54b9e0) accumulates all three products in
/// x87 and stores f32 once per element (`fld/fmul/faddp/.../fstp`).  The old
/// f32 Rust expression rounded after the second product and left a handful of
/// slot-206 normal-matrix elements 1 ULP off (0–5 per rival on tick451),
/// which moved the 206 UVs by 1–3 ULP.  x87 precision control is 53-bit
/// (Round413/414), so accumulating in f64 rounds exactly like the original
/// before the single f32 store.  With this multiply, the `sub_54BB10` normal
/// dot and the `sub_4F09D0` parabola all using the x87 order, the 5415
/// tick451 P328 oracle UVs match bit-for-bit (0 mismatches, was 321/834 on
/// the owner-397 draw).
#[inline]
fn x87_dot3(a0: f32, b0: f32, a1: f32, b1: f32, a2: f32, b2: f32) -> f32 {
    let lo = f64::from(a0) * f64::from(b0) + f64::from(a1) * f64::from(b1);
    (lo + f64::from(a2) * f64::from(b2)) as f32
}

pub fn retail_mat3_mul(a: [f32; 9], b: [f32; 9]) -> [f32; 9] {
    [
        x87_dot3(a[1], b[3], a[0], b[0], a[2], b[6]),
        x87_dot3(a[1], b[4], a[0], b[1], a[2], b[7]),
        x87_dot3(a[1], b[5], a[0], b[2], a[2], b[8]),
        x87_dot3(a[4], b[3], a[3], b[0], a[5], b[6]),
        x87_dot3(a[3], b[1], a[4], b[4], a[5], b[7]),
        x87_dot3(a[3], b[2], a[4], b[5], a[5], b[8]),
        x87_dot3(a[7], b[3], a[6], b[0], a[8], b[6]),
        x87_dot3(a[6], b[1], a[7], b[4], a[8], b[7]),
        x87_dot3(a[6], b[2], a[7], b[5], a[8], b[8]),
    ]
}

/// `sub_54C700`: left-multiply an existing row-major 3×3 matrix by the retail
/// Z rotation. The original copies the source when source/dest alias; taking
/// the source as an array value preserves that behavior.
pub fn retail_rotate_z_matrix(src: [f32; 9], turns: f32) -> [f32; 9] {
    let (s, c) = retail_sincos_turns(turns);
    [
        src[0] * c - src[3] * s,
        src[1] * c - src[4] * s,
        src[2] * c - src[5] * s,
        src[3] * c + src[0] * s,
        src[4] * c + src[1] * s,
        src[5] * c + src[2] * s,
        src[6],
        src[7],
        src[8],
    ]
}

/// `sub_5470C0`: 3D dot product, summing in the decompiled order
/// `z*z + y*y + x*x`.
pub fn retail_dot3(a: [f32; 3], b: [f32; 3]) -> f64 {
    f64::from(a[2]) * f64::from(b[2])
        + f64::from(a[1]) * f64::from(b[1])
        + f64::from(a[0]) * f64::from(b[0])
}

/// `sub_5470E0`: for each vector in `vectors`, write dot(vector, fixed) in the
/// original z/y/x order. `count <= 0` produces no output.
pub fn retail_dot3_many(vectors: &[[f32; 3]], fixed: [f32; 3]) -> Vec<f64> {
    vectors.iter().map(|&v| retail_dot3(v, fixed)).collect()
}

/// `sub_546E80`: add one fixed vector to every vector in the array.
pub fn retail_add3_many(vectors: &[[f32; 3]], delta: [f32; 3]) -> Vec<[f32; 3]> {
    vectors
        .iter()
        .map(|v| {
            [
                (f64::from(v[0]) + f64::from(delta[0])) as f32,
                (f64::from(v[1]) + f64::from(delta[1])) as f32,
                (f64::from(v[2]) + f64::from(delta[2])) as f32,
            ]
        })
        .collect()
}

/// `sub_546ED0`: subtract one fixed vector from every vector in the array.
pub fn retail_sub3_many(vectors: &[[f32; 3]], base: [f32; 3]) -> Vec<[f32; 3]> {
    vectors
        .iter()
        .map(|v| {
            [
                (f64::from(v[0]) - f64::from(base[0])) as f32,
                (f64::from(v[1]) - f64::from(base[1])) as f32,
                (f64::from(v[2]) - f64::from(base[2])) as f32,
            ]
        })
        .collect()
}

/// `sub_546F20`: scale every vector in the array by one scalar.
pub fn retail_scale3_many(vectors: &[[f32; 3]], scale: f32) -> Vec<[f32; 3]> {
    vectors
        .iter()
        .map(|v| {
            [
                (f64::from(v[0]) * f64::from(scale)) as f32,
                (f64::from(v[1]) * f64::from(scale)) as f32,
                (f64::from(v[2]) * f64::from(scale)) as f32,
            ]
        })
        .collect()
}

/// `sub_547030`: 3D cross product `a × b` in the decompiled operand order:
/// `x=a1*b2-a2*b1`, `y=a2*b0-a0*b2`, `z=a0*b1-a1*b0`.
pub fn retail_cross3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        (f64::from(a[1]) * f64::from(b[2]) - f64::from(a[2]) * f64::from(b[1])) as f32,
        (f64::from(a[2]) * f64::from(b[0]) - f64::from(a[0]) * f64::from(b[2])) as f32,
        (f64::from(a[0]) * f64::from(b[1]) - f64::from(a[1]) * f64::from(b[0])) as f32,
    ]
}

/// `sub_547190`: divide two f32 arguments with double result (`a1 / a2`).
pub fn retail_float_div(a1: f32, a2: f32) -> f64 {
    f64::from(a1) / f64::from(a2)
}

/// `sub_547600`: length of a 3-vector, summed in the decompiled order
/// `y*y + x*x + z*z` and returned as double.
pub fn retail_vec3_length(v: [f32; 3]) -> f64 {
    let x = f64::from(v[0]);
    let y = f64::from(v[1]);
    let z = f64::from(v[2]);
    (y * y + x * x + z * z).sqrt()
}

/// `sub_547090`: multiply all three components by `1 / length(v)`.
pub fn retail_normalize3(v: [f32; 3]) -> [f32; 3] {
    let inv = 1.0 / retail_vec3_length(v);
    [
        (f64::from(v[0]) * inv) as f32,
        (f64::from(v[1]) * inv) as f32,
        (f64::from(v[2]) * inv) as f32,
    ]
}

/// `sub_547070`: cross(a,b) followed by normalization.
pub fn retail_normalize_cross3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    retail_normalize3(retail_cross3(a, b))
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

    #[test]
    fn mat3_mul_matches_identity_and_retail_rotation_products() {
        let identity = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let m = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0];
        assert_eq!(retail_mat3_mul(m, identity), m);
        assert_eq!(retail_mat3_mul(identity, m), m);
        let z = retail_rotation_z(0.25);
        let x = retail_rotation_x(0.25);
        let zx = retail_mat3_mul(z, x);
        let zx_again = retail_mat3_mul(z, x);
        assert_eq!(zx, zx_again);
        // First row of z*x = z row0 * x columns; sin(z)≈1, cos(z)≈c.
        let (s, c) = retail_sincos_turns(0.25);
        assert!((zx[0] - c).abs() < 1e-6);
        assert!((zx[1] + s * c).abs() < 1e-6);
        assert!((zx[2] - s * s).abs() < 1e-6);
    }

    /// Round 709: tick451 P911 (rival index 3) captured basis * G.  The
    /// x87 accumulation gives element [4]=0x3f7cf4c5 ([8]=0xbe8fe96c etc.);
    /// the old f32 expression rounded after two products and produced
    /// 0x3f7cf4c6 / 0xbe8fe96b for those two elements, moving the slot-206
    /// UVs by 1–3 ULP.  Bits below come from the oracle UV chain (x87 model).
    #[test]
    fn mat3_mul_uses_x87_accumulation_for_206_normal_matrix() {
        let basis = [
            -0.5971968770027161f32,
            -0.0004462823271751404,
            -0.8019706010818481,
            0.0582275390625,
            0.997283935546875,
            -0.043914794921875,
            0.799896240234375,
            -0.07293701171875,
            -0.595611572265625,
        ];
        let g = [
            -0.590039074420929f32,
            -0.09308695793151855,
            -0.8019904494285583,
            0.0,
            0.9933311939239502,
            -0.11529586464166641,
            0.8073746562004089,
            -0.06802906841039658,
            -0.5861042141914368,
        ];
        let want = [
            3197573666u32,
            1038134565,
            1064498182,
            3180263861,
            1065155253,
            3188405345,
            3212045847,
            3185173465,
            3197200813,
        ];
        let got = retail_mat3_mul(basis, g).map(f32::to_bits);
        for i in 0..9 {
            assert_eq!(got[i], want[i], "M[{i}]");
        }
    }

    #[test]
    fn inverse_x_y_rotations_match_transposes_of_normal_rotations() {
        for turn in [0.0f32, 0.125, 0.25, 0.5, 0.75, -0.25] {
            let x = retail_rotation_x(turn);
            let xi = retail_rotation_x_inverse(turn);
            assert_eq!(xi, [x[0], x[3], x[6], x[1], x[4], x[7], x[2], x[5], x[8]]);
            let y = retail_rotation_y(turn);
            let yi = retail_rotation_y_inverse(turn);
            assert_eq!(yi, [y[0], y[3], y[6], y[1], y[4], y[7], y[2], y[5], y[8]]);
            let z = retail_rotation_z(turn);
            let zi = retail_rotation_z_inverse(turn);
            assert_eq!(zi, [z[0], z[3], z[6], z[1], z[4], z[7], z[2], z[5], z[8]]);
        }
    }

    #[test]
    fn rotate_z_matrix_matches_z_left_multiplication() {
        let m = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0];
        let z = retail_rotation_z(0.25);
        let product = retail_mat3_mul(z, m);
        let direct = retail_rotate_z_matrix(m, 0.25);
        for i in 0..9 {
            // The decompiled expression reorders the two products per element,
            // so compare numerically rather than requiring identical rounding.
            assert!((product[i] - direct[i]).abs() < 1e-6, "index {i}");
        }
        assert_eq!(&direct[6..9], &m[6..9]);
        assert_eq!(retail_rotate_z_matrix(m, 0.0), m);
    }

    #[test]
    fn dot3_matches_pairfinal_orthonormal_camera_basis() {
        let right = [
            -0.5862345099449158f32,
            3.725290298461914e-7,
            -0.8100292682647705,
        ];
        let up = [0.1021728515625, 0.991973876953125, -0.073944091796875];
        let forward = [0.8035888671875, -0.12615966796875, -0.581573486328125];
        // Pairfinal's stored f32 basis has ~1e-4 length/orthogonality error.
        assert!(retail_dot3(right, up).abs() < 1e-4);
        assert!(retail_dot3(up, forward).abs() < 1e-4);
        assert!(retail_dot3(right, forward).abs() < 1e-4);
        assert!((retail_dot3(right, right) - 1.0).abs() < 1e-3);
        assert_eq!(retail_dot3([1.0, 2.0, 3.0], [4.0, 5.0, 6.0]), 32.0);
    }

    #[test]
    fn dot3_many_matches_individual_dot_products() {
        let fixed = [0.25f32, -0.5, 2.0];
        let vectors = [[1.0f32, 2.0, 3.0], [4.0, -1.0, 0.5], [0.0, 0.0, 0.0]];
        let out = retail_dot3_many(&vectors, fixed);
        assert_eq!(out.len(), vectors.len());
        for i in 0..vectors.len() {
            assert_eq!(out[i], retail_dot3(vectors[i], fixed));
        }
        assert!(retail_dot3_many(&[], fixed).is_empty());
    }

    #[test]
    fn vector_add_sub_scale_helpers_match_per_element_math() {
        let v = [[1.0f32, 2.0, 3.0], [-4.0, 5.5, 0.0]];
        let f = [4.0f32, 5.0, 6.0];
        assert_eq!(
            retail_add3_many(&v, f),
            vec![[5.0, 7.0, 9.0], [0.0, 10.5, 6.0]]
        );
        assert_eq!(
            retail_sub3_many(&v, f),
            vec![[-3.0, -3.0, -3.0], [-8.0, 0.5, -6.0]]
        );
        assert_eq!(
            retail_scale3_many(&v, 2.0),
            vec![[2.0, 4.0, 6.0], [-8.0, 11.0, 0.0]]
        );
        assert!(retail_add3_many(&[], f).is_empty());
        assert!(retail_sub3_many(&[], f).is_empty());
        assert!(retail_scale3_many(&[], 2.0).is_empty());
    }

    #[test]
    fn cross3_matches_axes_and_pairfinal_right_times_up() {
        assert_eq!(
            retail_cross3([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
            [0.0, 0.0, 1.0]
        );
        let right = [
            -0.5862345099449158f32,
            3.725290298461914e-7,
            -0.8100292682647705,
        ];
        let up = [0.1021728515625, 0.991973876953125, -0.073944091796875];
        let forward = [0.8035888671875, -0.12615966796875, -0.581573486328125];
        let cross = retail_cross3(right, up);
        for i in 0..3 {
            assert!(
                (cross[i] - forward[i]).abs() < 1e-3,
                "index {i}: {cross:?} vs {forward:?}"
            );
        }
    }

    #[test]
    fn float_div_wrapper_matches_dump_style_values() {
        assert_eq!(retail_float_div(3.0, 2.0), 1.5);
        assert_eq!(retail_float_div(-1.0, 4.0), -0.25);
        assert_eq!(retail_float_div(0.5, 0.5), 1.0);
        assert!(retail_float_div(1.0, 0.0).is_infinite());
    }

    #[test]
    fn vec3_length_and_normalize_match_known_vectors() {
        assert_eq!(retail_vec3_length([3.0, 4.0, 0.0]), 5.0);
        assert_eq!(retail_vec3_length([1.0, 2.0, 2.0]), 3.0);
        assert_eq!(retail_vec3_length([0.0, 0.0, 0.0]), 0.0);
        assert_eq!(retail_normalize3([3.0, 4.0, 0.0]), [0.6, 0.8, 0.0]);
        assert_eq!(retail_normalize3([0.0, 2.0, 0.0]), [0.0, 1.0, 0.0]);
    }

    #[test]
    fn normalize_cross_matches_axis_basis() {
        let z = retail_normalize_cross3([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        assert_eq!(z, [0.0, 0.0, 1.0]);
        let x = retail_normalize_cross3([0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
        assert_eq!(x, [1.0, 0.0, 0.0]);
    }
}
