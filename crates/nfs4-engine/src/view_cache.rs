//! Retail 4.50 view-matrix cache builders `sub_546FE0` / `sub_43C1C0`.
//!
//! `sub_546FE0` transposes a 3x3 basis: output rows are `[s0,s3,s6]`,
//! `[s1,s4,s7]`, `[s2,s5,s8]` from the nine source floats.
//! `sub_43C1C0` lays out a 0x60-byte view cache:
//!   0..3   = camera position
//!   3..12  = right/up/forward basis rows
//!   12..15 = translation = -pos·right, -pos·up, -pos·forward (x87 double sum)
//!   15..24 = transpose of the basis (the three rows above become columns)
//!
//! The pairfinal dump at 0x66183C has all 24 float bits checked in tests.

pub fn transpose3_row_major(src: [f32; 9]) -> [f32; 9] {
    [
        src[0], src[3], src[6], src[1], src[4], src[7], src[2], src[5], src[8],
    ]
}

pub fn build_view_cache(
    position: [f32; 3],
    right: [f32; 3],
    up: [f32; 3],
    forward: [f32; 3],
) -> [f32; 24] {
    let mut out = [0.0f32; 24];
    out[..3].copy_from_slice(&position);
    out[3..12].copy_from_slice(&[
        right[0], right[1], right[2], up[0], up[1], up[2], forward[0], forward[1], forward[2],
    ]);
    let t = transpose3_row_major([
        right[0], right[1], right[2], up[0], up[1], up[2], forward[0], forward[1], forward[2],
    ]);
    out[15..24].copy_from_slice(&t);
    for j in 0..3 {
        // x87 computes the dot product in double before storing f32.
        let d = f64::from(-position[0]) * f64::from(t[j])
            + f64::from(-position[1]) * f64::from(t[3 + j])
            + f64::from(-position[2]) * f64::from(t[6 + j]);
        out[12 + j] = d as f32;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const POS: [f32; 3] = [-79.74755096435547, 8.628524780273438, 64.19690704345703];
    const RIGHT: [f32; 3] = [
        -0.5862345099449158,
        3.725290298461914e-7,
        -0.8100292682647705,
    ];
    const UP: [f32; 3] = [0.1021728515625, 0.991973876953125, -0.073944091796875];
    const FWD: [f32; 3] = [0.8035888671875, -0.12615966796875, -0.581573486328125];
    const EXPECTED_BITS: [u32; 24] = [
        0xC29F7EBF, 0x410A0E70, 0x428064D1, 0xBF161377, 0x34C80000, 0xBF4F5E14, 0x3DD14000,
        0x3F7DF200, 0xBD977000, 0x3F4DB800, 0xBE013000, 0xBF14E200, 0x40A804F3, 0x408ABE6D,
        0x42CD041D, 0xBF161377, 0x3DD14000, 0x3F4DB800, 0x34C80000, 0x3F7DF200, 0xBE013000,
        0xBF4F5E14, 0xBD977000, 0xBF14E200,
    ];

    #[test]
    fn transpose_matches_sub_546fe0_layout() {
        let src = [
            RIGHT[0], RIGHT[1], RIGHT[2], UP[0], UP[1], UP[2], FWD[0], FWD[1], FWD[2],
        ];
        assert_eq!(
            transpose3_row_major(src),
            [RIGHT[0], UP[0], FWD[0], RIGHT[1], UP[1], FWD[1], RIGHT[2], UP[2], FWD[2]]
        );
    }

    #[test]
    fn pairfinal_view_matrix_cache_matches_all_24_float_bits() {
        let view = build_view_cache(POS, RIGHT, UP, FWD);
        let bits: Vec<u32> = view.iter().map(|f| f.to_bits()).collect();
        assert_eq!(bits, EXPECTED_BITS);
    }
}
