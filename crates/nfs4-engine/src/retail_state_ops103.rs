//! Hundred-and-third small batch: two row-wise 16-bit table scans.

/// `sub_530360`: scan a2 rows × a3 entries of u16; return1 if any high byte
/// is nonnegative signed (bit15 clear), else0.
pub fn sub_530360(src: &[u16], a2: usize, a3: usize) -> i32 {
    for k in 0..a2 * a3 {
        if (src[k] >> 8) as u8 as i8 >= 0 {
            return 1;
        }
    }
    0
}
/// `sub_5303C0`: scan a2 rows × a3 u16 entries for 1984 or 2016; found→1 else0.
pub fn sub_5303c0(src: &[u16], a2: usize, a3: usize) -> i32 {
    for k in 0..a2 * a3 {
        if src[k] == 1984 || src[k] == 2016 {
            return 1;
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_wise_u16_scans_match_decompile() {
        let all_high = [0x8080u16, 0x80FF, 0xFFFF, 0x8000];
        assert_eq!(sub_530360(&all_high, 2, 2), 0);
        let mut one_low = all_high;
        one_low[3] = 0x7F00;
        assert_eq!(sub_530360(&one_low, 2, 2), 1);
        assert_eq!(sub_530360(&one_low, 1, 2), 0);
        let vals = [0u16, 100, 1984, 2016];
        assert_eq!(sub_5303c0(&vals, 2, 2), 1);
        assert_eq!(sub_5303c0(&vals, 1, 2), 0);
        assert_eq!(sub_5303c0(&[2016], 1, 1), 1);
        assert_eq!(sub_5303c0(&[0, 1985], 1, 2), 0);
    }
}
