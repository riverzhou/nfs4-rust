//! Eighty-first small batch: arena header setup and occupancy scan.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct State56af80 {
    pub d5c6cf4: i32,
    pub d5c6cf8: usize,
    pub da11330: usize,
}
/// `sub_56AF80`: store size/pointer globals, zero result[1], set result[0]=a2-2,
/// and da11330=base+a2*4; returns original pointer.
pub fn sub_56af80(a2: i32, result: &mut [i32], state: &mut State56af80, base_addr: usize) -> usize {
    state.d5c6cf4 = a2;
    state.d5c6cf8 = base_addr;
    result[1] = 0;
    state.da11330 = base_addr.wrapping_add((a2 as usize).wrapping_mul(4));
    result[0] = a2 - 2;
    base_addr
}
/// `sub_5695D0`: count compare then scan first a_count dwords until zero.
pub fn sub_5695d0(a_count: u32, b_count: u32, arr: &[u32]) -> i32 {
    if a_count < b_count {
        return 0;
    }
    if a_count == 0 {
        return 1;
    }
    for i in 0..a_count as usize {
        if arr[i] == 0 {
            return 0;
        }
    }
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arena_header_and_occupancy_scan_match_decompile() {
        let mut result = [9i32; 5];
        let mut st = State56af80 {
            d5c6cf4: 0,
            d5c6cf8: 0,
            da11330: 0,
        };
        assert_eq!(sub_56af80(4, &mut result, &mut st, 1000), 1000);
        assert_eq!((result[0], result[1]), (2, 0));
        assert_eq!((st.d5c6cf4, st.d5c6cf8, st.da11330), (4, 1000, 1016));
        assert_eq!(sub_5695d0(2, 3, &[1, 2]), 0);
        assert_eq!(sub_5695d0(0, 0, &[]), 1);
        assert_eq!(sub_5695d0(3, 2, &[1, 2, 0, 4]), 0);
        assert_eq!(sub_5695d0(3, 2, &[1, 2, 3, 4]), 1);
        assert_eq!(sub_5695d0(3, 2, &[0, 2, 3]), 0);
    }
}
