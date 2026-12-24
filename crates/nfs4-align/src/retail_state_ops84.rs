//! Eighty-fourth small batch: ring decoder initializer structs and cursor getter.

/// `sub_587650`: return dword at state+4 (ring cursor).
pub fn sub_587650(a1: &[u32; 4]) -> u32 {
    a1[1]
}
/// `sub_587700`: 16-byte block-reader initializer; callbacks 0x587654/0x587650.
pub fn sub_587700(a1: &mut [u32; 4], a2: u32, a3: i32, a4: u32, a5: &mut u32, a6: &mut u32) -> u32 {
    a1[1] = 0;
    a1[0] = a2;
    a1[2] = a4;
    a1[3] = (a3 >> 1) as u32;
    *a5 = 0x0058_7654;
    *a6 = 0x0058_7650;
    16
}
/// `sub_5877A8`: 20-byte block-writer initializer; callback 0x587730.
pub fn sub_5877a8(a1: &mut [u32; 5], a2: u32, a3: u32, a4: u32, a5: u32, a6: &mut u32) -> u32 {
    a1[1] = 0;
    a1[0] = a2;
    a1[2] = a4;
    a1[3] = a3;
    a1[4] = a5 >> 1;
    *a6 = 0x0058_7730;
    20
}
/// `sub_5878D4`: 16-byte stream-reader initializer; callback 0x5877E0.
pub fn sub_5878d4(a1: &mut [u32; 4], a2: i32, a3: &mut u32) -> u32 {
    a1[0] = 1;
    a1[1] = 0;
    a1[2] = 0;
    a1[3] = (a2 >> 1) as u32;
    *a3 = 0x0058_77e0;
    16
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring_initializers_and_cursor_getter_match_decompile() {
        assert_eq!(sub_587650(&[100, 7, 50, 5]), 7);
        let mut a1 = [9u32; 4];
        let (mut a5, mut a6) = (0u32, 0u32);
        assert_eq!(sub_587700(&mut a1, 100, 10, 50, &mut a5, &mut a6), 16);
        assert_eq!(a1, [100, 0, 50, 5]);
        assert_eq!((a5, a6), (0x587654, 0x587650));
        let mut a1 = [9u32; 5];
        let mut a6 = 0u32;
        assert_eq!(sub_5877a8(&mut a1, 100, 60, 50, 12, &mut a6), 20);
        assert_eq!(a1, [100, 0, 50, 60, 6]);
        assert_eq!(a6, 0x587730);
        let mut a1 = [9u32; 4];
        let mut a3 = 0u32;
        assert_eq!(sub_5878d4(&mut a1, 14, &mut a3), 16);
        assert_eq!(a1, [1, 0, 0, 7]);
        assert_eq!(a3, 0x5877e0);
    }
}
