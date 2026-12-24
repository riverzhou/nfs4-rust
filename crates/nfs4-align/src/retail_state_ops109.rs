//! Hundred-and-ninth small batch: quadrant sine/cosine table lookup.

/// `sub_579CF0`: quadrant=(a1>>8)&3, idx=a1&0xFF; out0/out1 are signed swaps
/// of table[idx] and table[256-idx]; returns out1.
pub fn sub_579cf0(a1: u32, table: &[i32; 257]) -> (i32, i32) {
    let idx = (a1 & 0xFF) as usize;
    let k = (a1 >> 8) & 3;
    let a = table[idx];
    let b = table[256 - idx];
    match k {
        0 => (a, b),
        1 => (b, -a),
        2 => (-a, -b),
        _ => (-b, a),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quadrant_table_lookup_match_decompile() {
        let mut t = [0i32; 257];
        t[5] = 10;
        t[251] = 20;
        assert_eq!(sub_579cf0(5, &t), (10, 20));
        assert_eq!(sub_579cf0(0x105, &t), (20, -10));
        assert_eq!(sub_579cf0(0x205, &t), (-10, -20));
        assert_eq!(sub_579cf0(0x305, &t), (-20, 10));
        assert_eq!(sub_579cf0(0x300, &t), (0, 0));
    }
}
