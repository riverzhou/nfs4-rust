//! Seventy-ninth small batch: 64-bit shifts and timer-entry remaining value.

/// `sub_568A50`: arithmetic 64-bit right shift by a4; returns [low,high] i32.
pub fn sub_568a50(a2: u32, a3: i32, a4: u32) -> [i32; 2] {
    let value = ((a3 as i64) << 32) | i64::from(a2);
    let shifted = value >> a4;
    [shifted as i32, (shifted >> 32) as i32]
}
/// `sub_568B40`: 32-bit source left-shifted into 64-bit pair (source signed).
pub fn sub_568b40(a1: i32, a2: u32) -> [i32; 2] {
    if a2 >= 32 {
        [0, a1.wrapping_shl(a2 - 32)]
    } else if a2 != 0 {
        [a1.wrapping_shl(a2), a1 >> (32 - a2)]
    } else {
        let v = i64::from(a1);
        [v as i32, (v >> 32) as i32]
    }
}
/// `sub_566170`: gate then signed16(+8) − signed16(+14) −1; else −10.
pub fn sub_566170(gate: bool, entry: &[u8]) -> i32 {
    if gate {
        let a = i16::from_le_bytes([entry[8], entry[9]]);
        let b = i16::from_le_bytes([entry[14], entry[15]]);
        i32::from(a) - i32::from(b) - 1
    } else {
        -10
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sixty_four_bit_shifts_match_decompile() {
        assert_eq!(sub_568a50(0, 1, 4), [0x1000_0000, 0]);
        assert_eq!(sub_568a50(0, 1, 32), [1, 0]);
        assert_eq!(sub_568a50(0, 1, 36), [0, 0]);
        assert_eq!(sub_568a50(0, -1, 31), [-2, -1]);
        assert_eq!(sub_568a50(0, -1, 32), [-1, -1]);
        assert_eq!(
            sub_568a50(0x1234_5678, 0x9ABC_DEF0u32 as i32, 0),
            [0x1234_5678, 0x9ABC_DEF0u32 as i32]
        );
        assert_eq!(sub_568b40(1, 4), [16, 0]);
        assert_eq!(sub_568b40(1, 32), [0, 1]);
        assert_eq!(sub_568b40(-1, 1), [-2, -1]);
        assert_eq!(sub_568b40(0x1234_5678, 0), [0x1234_5678, 0]);
    }

    #[test]
    fn timer_entry_remaining_match_decompile() {
        assert_eq!(sub_566170(false, &[0u8; 16]), -10);
        let mut e = [0u8; 16];
        e[8..10].copy_from_slice(&10i16.to_le_bytes());
        e[14..16].copy_from_slice(&3i16.to_le_bytes());
        assert_eq!(sub_566170(true, &e), 6);
        e[14..16].copy_from_slice(&(-3i16).to_le_bytes());
        assert_eq!(sub_566170(true, &e), 12);
    }
}
