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
    pub flag_b: u32,      // dword_823C9C
    pub split_r: u32,     // dword_823CA0
    pub split_g: u32,     // dword_823CA4
    pub split_b: u32,     // dword_823CA8
    pub value_b: u32,     // dword_823CAC
    pub color0: u32,      // dword_5BD000
    pub color1: u32,      // dword_5BD004
    pub color3: u32,      // dword_5BD00C
    pub alpha_word: u32,  // dword_5BD010
    pub value_e: u32,     // dword_5BD014
    pub sky0: u32,        // dword_5BCFD8
    pub sky1: u32,        // dword_5BCFDC
    pub sky2: u32,        // dword_5BCFE0
    pub level0: u32,      // dword_5BCFE4
    pub level1: u32,      // dword_5BCFE8
    pub level2: u32,      // dword_5BCFEC
    pub level3: u32,      // dword_5BCFF0
    pub level4: u32,      // dword_5BCFF4
    pub level5: u32,      // dword_5BCFF8
    pub dir_x: u32,       // dword_5BCFCC
    pub dir_y: u32,       // dword_5BCFD0
    pub dir_z: u32,       // dword_5BCFD4
    pub matrix: [u32; 9], // dword_5BD018 .. +0x20
    pub value_c: u32,     // dword_5BCFFC
    pub value_d: u32,     // dword_5BD008
}

/// `sub_4F0080`: initialize the whole lighting global block to its retail
/// defaults and return `-1082130432` (0xBF800000, f32 -1.0 bits).
pub fn retail_init_lighting(state: &mut LightingGlobals) -> i32 {
    state.sky0 = 127;
    state.sky1 = 127;
    state.sky2 = 127;
    state.split_r = 0;
    state.split_g = 0;
    state.split_b = 0;
    state.color1 = 0xFF00_0000;
    state.value_c = 0x7F7F_7F7F;
    state.color3 = 0xFF00_0000;
    state.alpha_word = 0x3F00_0000;
    state.level0 = 255;
    state.level1 = 255;
    state.level2 = 255;
    state.level3 = 255;
    state.level4 = 255;
    state.level5 = 255;
    state.value_d = 0xFFFF_FFFF;
    state.matrix = [0x3F80_0000, 0, 0, 0, 0x3F80_0000, 0, 0, 0, 0x3F80_0000];
    state.flag_b = 0;
    state.dir_x = 0;
    state.dir_y = 0xBF80_0000;
    state.dir_z = 0;
    state.color0 = 0xFF7F_7F7F;
    state.value_e = 1;
    state.flag_a = 0;
    -1_082_130_432
}

/// `sub_4F0370`: derive the lighting colours/tiers from a packed RGB value
/// `a1 = R<<16 | G<<8 | B` (the high byte of color0/color1 is preserved).
/// Returns `split_b` (the original returns dword_823CA8).
pub fn retail_color_from_packed_rgb(state: &mut LightingGlobals, a1: u32) -> u32 {
    let v1 = (a1 >> 16) & 0xFF;
    let v2 = (a1 >> 8) & 0xFF;
    let v3 = a1 & 0xFF;
    state.split_r = v1 / 3;
    state.split_g = v2 / 3;
    state.split_b = v3 >> 1;
    state.level0 = (2 * v1).min(255);
    state.level1 = (2 * v2).min(255);
    state.level2 = (2 * v3).min(255);
    state.level3 = state.level0 - state.split_r;
    state.level4 = state.level1 - state.split_g;
    state.level5 = state.level2 - state.split_b;
    state.color0 = (state.color0 & 0xFF00_0000) | v3 | (v1 << 16) | (v2 << 8);
    state.color1 =
        (state.color1 & 0xFF00_0000) | state.split_b | (state.split_r << 16) | (state.split_g << 8);
    state.sky0 = v1;
    state.sky1 = v2;
    state.sky2 = v3;
    state.split_b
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

    #[test]
    fn sub_4f0080_retail_init_sets_all_lighting_defaults() {
        let mut g = LightingGlobals::default();
        assert_eq!(retail_init_lighting(&mut g), -1_082_130_432);
        assert_eq!((g.sky0, g.sky1, g.sky2), (127, 127, 127));
        assert_eq!((g.split_r, g.split_g, g.split_b), (0, 0, 0));
        assert_eq!(g.color1, 0xFF00_0000);
        assert_eq!(g.value_c, 0x7F7F_7F7F);
        assert_eq!(g.color3, 0xFF00_0000);
        assert_eq!(g.alpha_word, 0x3F00_0000);
        assert_eq!(
            (g.level0, g.level1, g.level2, g.level3, g.level4, g.level5),
            (255, 255, 255, 255, 255, 255)
        );
        assert_eq!(g.value_d, 0xFFFF_FFFF);
        assert_eq!(
            g.matrix,
            [0x3F80_0000, 0, 0, 0, 0x3F80_0000, 0, 0, 0, 0x3F80_0000]
        );
        assert_eq!(g.flag_b, 0);
        assert_eq!((g.dir_x, g.dir_y, g.dir_z), (0, 0xBF80_0000, 0));
        assert_eq!(g.color0, 0xFF7F_7F7F);
        assert_eq!(g.value_e, 1);
        assert_eq!(g.flag_a, 0);
        // These three init values are still visible unchanged in pairfinal dump.
        assert_eq!(g.flag_a, 0);
        assert_eq!(g.color3, 0xFF00_0000);
        assert_eq!(g.alpha_word, 0x3F00_0000);
    }

    #[test]
    fn sub_4f0370_packed_rgb_matches_pairfinal_derived_globals() {
        // pairfinal sky0/1/2 = 0xA0/0xA9/0xEF => a1=0x00A0A9EF.
        let mut g = LightingGlobals {
            color0: 0xFF00_0000,
            color1: 0xFF00_0000,
            ..Default::default()
        };
        assert_eq!(retail_color_from_packed_rgb(&mut g, 0x00A0_A9EF), 119);
        assert_eq!((g.sky0, g.sky1, g.sky2), (0xA0, 0xA9, 0xEF));
        assert_eq!((g.split_r, g.split_g, g.split_b), (53, 56, 119));
        assert_eq!(
            (g.level0, g.level1, g.level2, g.level3, g.level4, g.level5),
            (255, 255, 255, 202, 199, 136)
        );
        assert_eq!(g.color0, 0xFFA0_A9EF);
        assert_eq!(g.color1, 0xFF35_3877);
        // pairfinal's target globals match these 11 derived values; the
        // 823CA0/A4/A8 split words are later overwritten by another function.
        assert_eq!(g.color1, 0xFF35_3877);
    }
}
