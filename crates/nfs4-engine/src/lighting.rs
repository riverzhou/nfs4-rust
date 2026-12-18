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

/// `sub_4F0240`: write the lighting flag value to its destination global.
pub const fn copy_lighting_flag(value: u32) -> u32 {
    value
}

/// `sub_4F0260`: copy the three dwords of a sun-direction vector verbatim.
pub const fn copy_sun_vector_bits(src: [u32; 3]) -> [u32; 3] {
    src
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
}
