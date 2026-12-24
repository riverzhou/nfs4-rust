//! Eighty-ninth small batch: three callback-table variant selectors.

/// `sub_57C240`: selects 8 codec callbacks by dword_5C3958 (after sub_57C5C0).
pub fn sub_57c240(flag: u32, out: &mut [u32; 8]) -> i32 {
    let v: [u32; 8] = if flag != 0 {
        [
            0x0058_2D30,
            0x0058_2D50,
            0x0058_2D80,
            0x0058_2DA0,
            0x0058_2DC0,
            0x0058_2DE0,
            0x0058_2E10,
            0x0058_2E30,
        ]
    } else {
        [
            0x0058_2E50,
            0x0058_2E70,
            0x0058_2EA0,
            0x0058_2EC0,
            0x0058_2EE0,
            0x0058_2F00,
            0x0058_2F30,
            0x0058_2F50,
        ]
    };
    *out = v;
    0
}
/// `sub_57C320`: selects 8 callbacks by dword_5C3958.
pub fn sub_57c320(flag: u32, out: &mut [u32; 8]) -> i32 {
    let v: [u32; 8] = if flag != 0 {
        [
            0x0058_2F70,
            0x0058_2F90,
            0x0058_2FC0,
            0x0058_2FE0,
            0x0058_3000,
            0x0058_3020,
            0x0058_3050,
            0x0058_3070,
        ]
    } else {
        [
            0x0058_3090,
            0x0058_30C0,
            0x0058_30F0,
            0x0058_3110,
            0x0058_3130,
            0x0058_3160,
            0x0058_3190,
            0x0058_31B0,
        ]
    };
    *out = v;
    0
}
/// `sub_57C560`: selects 3 callbacks by dword_5C3958 (globals C4,CC,D0).
pub fn sub_57c560(flag: u32, out: &mut [u32; 3]) -> i32 {
    let v: [u32; 3] = if flag != 0 {
        [0x0058_6010, 0x0058_61F0, 0x0058_63F0]
    } else {
        [0x0058_65A8, 0x0058_67B0, 0x0058_69E0]
    };
    *out = v;
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_callback_selectors_match_decompile() {
        let mut out8 = [0u32; 8];
        assert_eq!(sub_57c240(1, &mut out8), 0);
        assert_eq!(out8[0], 0x582D30);
        assert_eq!(out8[7], 0x582E30);
        assert_eq!(sub_57c240(0, &mut out8), 0);
        assert_eq!(out8[0], 0x582E50);
        assert_eq!(out8[7], 0x582F50);
        let mut out8 = [0u32; 8];
        assert_eq!(sub_57c320(1, &mut out8), 0);
        assert_eq!((out8[0], out8[7]), (0x582F70, 0x583070));
        assert_eq!(sub_57c320(0, &mut out8), 0);
        assert_eq!((out8[0], out8[7]), (0x583090, 0x5831B0));
        let mut out3 = [0u32; 3];
        assert_eq!(sub_57c560(1, &mut out3), 0);
        assert_eq!(out3, [0x586010, 0x5861F0, 0x5863F0]);
        assert_eq!(sub_57c560(0, &mut out3), 0);
        assert_eq!(out3, [0x5865A8, 0x5867B0, 0x5869E0]);
    }
}
