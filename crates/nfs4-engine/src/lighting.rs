//! Retail 4.50 lighting-global copies (`sub_4F0240`, `sub_4F0260`).
//!
//! `sub_4F0240(arg)` stores `arg` into `dword_823C9C` (pairfinal source
//! `dword_7C3D34=1` and target `0x823C9C=1`). `sub_4F0260(src)` copies three
//! dwords to `0x5BCFCC/D0/D4`; pairfinal source `light.sun_x/y/z` and target
//! bits are both `[0xbf15495a, 0x3f4f1bbd, 0x3d96dfa9]` (float representation
//! of -0.5831505, 0.8090170, 0.07366879). The helpers keep the copy semantics
//! explicit and assert the exact pairfinal bit patterns in tests.

pub const PAIRFINAL_LIGHTING_FLAG: u32 = 1;
pub const PAIRFINAL_SUN_BITS: [u32; 3] = [0xBF15_495A, 0x3F4F_1BBD, 0x3D96_DFA9];
pub const PAIRFINAL_LIGHT_MATRIX_BITS: [u32; 9] = [
    0xBF26_5A3F,
    0xBD9D_8E43,
    0xBF41_95A3,
    0x0000_0000,
    0x3F7E_AF75,
    0xBDCF_48EB,
    0x3F42_9571,
    0xBD86_B25B,
    0xBF25_7F8E,
];

/// `sub_4F0240`: write the lighting flag value to its destination global.
pub const fn copy_lighting_flag(value: u32) -> u32 {
    value
}

/// `sub_4F0260`: copy the three dwords of a sun-direction vector verbatim.
pub const fn copy_sun_vector_bits(src: [u32; 3]) -> [u32; 3] {
    src
}

/// Lighting globals touched by the small setter functions below. Initial
/// values are arbitrary caller state; tests seed the pairfinal pre-call low24
/// bytes so the documented target globals are reproduced.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LightingGlobals {
    pub flag_a: u32,      // dword_823C88
    pub value_b: u32,     // dword_823CAC
    pub color0: u32,      // dword_5BD000
    pub color1: u32,      // dword_5BD004
    pub color3: u32,      // dword_5BD00C
    pub alpha_word: u32,  // dword_5BD010
    pub matrix: [u32; 9], // dword_5BD018 .. +0x20
    pub value_c: u32,     // dword_5BCFFC
    pub value_d: u32,     // dword_5BD008
}

/// `sub_4F0190`: store `(a1 != 0)` as a BOOL.
pub fn set_nonzero_flag(state: &mut LightingGlobals, a1: u32) -> u32 {
    let result = u32::from(a1 != 0);
    state.flag_a = result;
    result
}

/// `sub_4F01C0`: store one dword.
pub fn set_value_b(state: &mut LightingGlobals, value: u32) -> u32 {
    state.value_b = value;
    value
}

/// `sub_4F01E0`: set `(a1 << 24)` into color0/color1 **low-24-preserving**
/// words, place it fully in color3, and `(a2 << 24)` in the alpha word.
pub fn set_color_alpha(state: &mut LightingGlobals, a1: u8, a2: u8) -> u32 {
    let v2 = u32::from(a1) << 24;
    state.alpha_word = u32::from(a2) << 24;
    state.color0 = (state.color0 & 0x00FF_FFFF) | v2;
    state.color1 = (state.color1 & 0x00FF_FFFF) | v2;
    state.color3 = v2;
    state.color1
}

/// `sub_4F0280`: copy 0x24 bytes (9 dwords) to `dword_5BD018`.
pub fn copy_light_matrix(state: &mut LightingGlobals, src: [u32; 9]) -> [u32; 9] {
    state.matrix = src;
    src
}

/// `sub_4F0350`: store two dwords into `dword_5BCFFC` / `dword_5BD008`.
pub fn set_value_pair(state: &mut LightingGlobals, a1: u32, a2: u32) -> u32 {
    state.value_c = a1;
    state.value_d = a2;
    a2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairfinal_lighting_flag_copy_matches_dump() {
        assert_eq!(copy_lighting_flag(PAIRFINAL_LIGHTING_FLAG), 1);
        // dump: dword_7C3D34 = 1, dword_823C9C = 1
        assert_eq!(copy_lighting_flag(1), 1);
    }

    #[test]
    fn pairfinal_sun_vector_copy_matches_dump_bits() {
        assert_eq!(copy_sun_vector_bits(PAIRFINAL_SUN_BITS), PAIRFINAL_SUN_BITS);
        assert!((f32::from_bits(PAIRFINAL_SUN_BITS[0]) + 0.5831505).abs() < 1e-6);
        assert!((f32::from_bits(PAIRFINAL_SUN_BITS[1]) - 0.809017).abs() < 1e-6);
        assert!((f32::from_bits(PAIRFINAL_SUN_BITS[2]) - 0.07366879).abs() < 1e-6);
    }

    #[test]
    fn small_lighting_setters_reproduce_pairfinal_target_globals() {
        let mut g = LightingGlobals::default();
        assert_eq!(set_nonzero_flag(&mut g, 0), 0);
        assert_eq!(g.flag_a, 0);
        assert_eq!(set_value_b(&mut g, 0x1033), 0x1033);
        assert_eq!(g.value_b, 0x1033);
        g.color0 = 0x00A0_A9EF;
        g.color1 = 0x0035_3877;
        g.value_d = 0xDDC7_C7DD;
        assert_eq!(set_color_alpha(&mut g, 0xFF, 0x3F), 0xFF35_3877);
        assert_eq!(g.color0, 0xFFA0_A9EF);
        assert_eq!(g.color1, 0xFF35_3877);
        assert_eq!(g.color3, 0xFF00_0000);
        assert_eq!(g.alpha_word, 0x3F00_0000);
        assert_eq!(g.value_d, 0xDDC7_C7DD); // 4F01E0 leaves 5BD008 untouched
        assert_eq!(
            copy_light_matrix(&mut g, PAIRFINAL_LIGHT_MATRIX_BITS),
            PAIRFINAL_LIGHT_MATRIX_BITS
        );
        assert_eq!(g.matrix, PAIRFINAL_LIGHT_MATRIX_BITS);
        assert_eq!(
            set_value_pair(&mut g, 0xC3B4_B4C3, 0xDDC7_C7DD),
            0xDDC7_C7DD
        );
        assert_eq!(g.value_c, 0xC3B4_B4C3);
        assert_eq!(g.value_d, 0xDDC7_C7DD);
    }
}
