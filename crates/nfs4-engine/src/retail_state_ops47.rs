//! Forty-seventh small batch: period/budget formula variants and range index.

/// Period/budget family helper: same math as sub_57A1B0 with distinct packed fields.
fn period_formula(x: u32, y: u32, a2: i32, hi_byte: u8, flag: u8) -> (u32, u8) {
    super::retail_state_ops45::sub_57a1b0(x, y, a2, hi_byte, flag)
}
pub fn sub_57a500(x: u32, y: u32, a2: i32, hi: u8, flag: u8) -> (u32, u8) {
    period_formula(x, y, a2, hi, flag)
}
pub fn sub_57a8f0(x: u32, y: u32, a2: i32, hi: u8, flag: u8) -> (u32, u8) {
    period_formula(x, y, a2, hi, flag)
}
pub fn sub_57ac70(x: u32, y: u32, a2: i32, hi: u8, flag: u8) -> (u32, u8) {
    period_formula(x, y, a2, hi, flag)
}
pub fn sub_57b950(x: u32, y: u32, a2: i32, hi: u8, flag: u8) -> (u32, u8) {
    period_formula(x, y, a2, hi, flag)
}
pub fn sub_57bd80(x: u32, y: u32, a2: i32, hi: u8, flag: u8) -> (u32, u8) {
    period_formula(x, y, a2, hi, flag)
}
/// `sub_49AA50`: range gate then 804*value + base +4.
pub fn sub_49aa50(a1: usize, flag72b3e4: u32, words: &[i16], limit: i32, base_addr: u32) -> u32 {
    if flag72b3e4 == 0 || a1 > 10 {
        return 0;
    }
    let v = i32::from(words[a1 + 2]);
    if v >= 0 && v <= limit {
        804 * v as u32 + base_addr + 4
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn period_formula_variants_match_decompile() {
        assert_eq!(sub_57a500(0, 0x10000, 2, 0, 1), (2, 0));
        assert_eq!(sub_57a8f0(0, 0x10000, 2, 0, 1), (2, 0));
        assert_eq!(sub_57ac70(0, 0x10000, 2, 0, 1), (2, 0));
        assert_eq!(sub_57b950(0, 0x10000, 2, 0, 1), (2, 0));
        assert_eq!(sub_57bd80(0, 0x10000, 2, 0, 1), (2, 0));
        assert_eq!(sub_57a500(0, 0x8000, 3, 0xFD, 1), (0xFFFF_FFFF, 255));
        assert_eq!(sub_57ac70(0, 0x8000, 3, 0xFD, 1), (0xFFFF_FFFF, 255));
        assert_eq!(sub_57b950(0, 0x8000, 3, 0xFD, 1), (0xFFFF_FFFF, 255));
    }

    #[test]
    fn range_index_matches_decompile() {
        let mut words = vec![0i16; 20];
        words[4] = 3;
        assert_eq!(sub_49aa50(2, 1, &words, 5, 1000), 3416);
        assert_eq!(sub_49aa50(2, 0, &words, 5, 1000), 0);
        assert_eq!(sub_49aa50(11, 1, &words, 5, 1000), 0);
        assert_eq!(sub_49aa50(2, 1, &words, 2, 1000), 0);
        words[4] = -1;
        assert_eq!(sub_49aa50(2, 1, &words, 5, 1000), 0);
    }
}
