//! Seventy-seventh small batch: graphics-option cache and gated 40-byte state copy.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings453e60 {
    pub d680f68: u32,
    pub d680f6c: u32,
    pub d680f70: u32,
    pub d680f74: u32,
    pub d680f88: u32,
    pub d680f8c: u32,
    pub d680f78: u32,
    pub d680f7c: u32,
    pub d680f80: u32,
    pub d680f84: u32,
    pub d680fa0: u32,
    pub d680f90: u32,
    pub d680f94: u32,
}
/// `sub_453E60`: store six params into two option groups, set1.0f at FA0,
/// zero every 8th dword of 70 slots; return69.
#[allow(clippy::too_many_arguments)]
pub fn sub_453e60(
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,
    out: &mut Settings453e60,
    slots: &mut [u32],
) -> i32 {
    out.d680f68 = a1;
    out.d680f6c = a3;
    out.d680f70 = a2;
    out.d680f74 = a4;
    out.d680f88 = a6;
    out.d680f8c = a5;
    out.d680f78 = a1;
    out.d680f7c = a3;
    out.d680f80 = a2;
    out.d680f84 = a4;
    out.d680fa0 = 1.0f32.to_bits();
    out.d680f90 = a6;
    out.d680f94 = a5;
    for i in 0..70usize {
        slots[8 * i] = 0;
    }
    69
}
/// `sub_4EAF00`: if gate word is zero copy 40 bytes from src to dst and set flag.
pub fn sub_4eaf00(gate_word: u16, src: &[u8; 40], dst: &mut [u8; 40], flag: &mut u16) {
    if gate_word == 0 {
        dst.copy_from_slice(src);
        *flag = 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zero_settings() -> Settings453e60 {
        Settings453e60 {
            d680f68: 0,
            d680f6c: 0,
            d680f70: 0,
            d680f74: 0,
            d680f88: 0,
            d680f8c: 0,
            d680f78: 0,
            d680f7c: 0,
            d680f80: 0,
            d680f84: 0,
            d680fa0: 0,
            d680f90: 0,
            d680f94: 0,
        }
    }

    #[test]
    fn settings_and_gated_copy_match_decompile() {
        let mut st = zero_settings();
        let mut slots = [9u32; 560];
        assert_eq!(sub_453e60(1, 2, 3, 4, 5, 6, &mut st, &mut slots), 69);
        assert_eq!(
            (st.d680f68, st.d680f6c, st.d680f70, st.d680f74),
            (1, 3, 2, 4)
        );
        assert_eq!(
            (st.d680f78, st.d680f7c, st.d680f80, st.d680f84),
            (1, 3, 2, 4)
        );
        assert_eq!(
            (st.d680f88, st.d680f8c, st.d680f90, st.d680f94),
            (6, 5, 6, 5)
        );
        assert_eq!(st.d680fa0, 1.0f32.to_bits());
        for i in 0..70 {
            assert_eq!(slots[8 * i], 0, "slot {i}");
            if i + 1 < 70 {
                assert_eq!(slots[8 * i + 1], 9);
            }
        }
        let src = [0xABu8; 40];
        let mut dst = [0x11u8; 40];
        let mut flag = 0u16;
        sub_4eaf00(1, &src, &mut dst, &mut flag);
        assert_eq!(dst, [0x11; 40]);
        assert_eq!(flag, 0);
        sub_4eaf00(0, &src, &mut dst, &mut flag);
        assert_eq!(dst, [0xAB; 40]);
        assert_eq!(flag, 1);
    }
}
