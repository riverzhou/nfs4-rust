//! Twenty-eighth small batch: input repeat latch, threshold adjust, scaled reads.

/// `sub_4DF660`: input repeat latch over ring[dword_853B68]; counter state.
pub fn sub_4df660(a1: u8, a2: u32, ring: &[u32; 32], dword853b68: u32, counter: &mut u32) -> i32 {
    let now_idx = (dword853b68 & 0x1F) as usize;
    let prev_idx = (((dword853b68 as u8).wrapping_sub(1)) & 0x1F) as usize;
    let now = ring[now_idx];
    let prev = ring[prev_idx];
    let bit = 1u32 << a1;
    let mut v2 = *counter;
    let cond1 = now & bit == 0;
    let result;
    if cond1 {
        result = 0;
    } else if now == prev && *counter <= a2 {
        v2 = *counter + 1;
        result = 0;
    } else {
        result = 1;
        v2 = 0;
    }
    *counter = v2;
    result
}
/// `sub_497380`: when signed byte11>=0, subtract 0.1 from *a2 while >0.1;
/// increment counter, mod16 and store. Returns 0.
pub fn sub_497380(byte11: i8, value: &mut f32, counter: &mut u32) -> i32 {
    let mut v2 = *counter;
    if byte11 >= 0 {
        while f64::from(*value) > 0.1 {
            v2 = v2.wrapping_add(1);
            *value += -0.1f32;
        }
        v2 %= 16;
    }
    *counter = v2;
    0
}
/// `sub_4C18C0`: pick field412 or1084 by d661A70<=d7C4D24, take abs, *2.24.
pub fn sub_4c18c0(d661a70: u32, d7c4d24: u32, f412: f32, f1084: f32) -> f64 {
    let v1 = if d661a70 <= d7c4d24 { f412 } else { f1084 };
    let v3 = v1.abs();
    f64::from(v3 * 2.24f32)
}
/// `sub_494860`: first i<32 with values[17*i]==0 -> offset17*i else None.
pub fn sub_494860(values: &[u32]) -> Option<usize> {
    for i in 0..32 {
        if values[17 * i] == 0 {
            return Some(17 * i);
        }
    }
    None
}
/// `sub_492560`: copy 19 dwords a4→a0; select old a0[0] or default when null.
/// Returns (loop result=18, selected pointer value).
pub fn sub_492560(a0: &mut [u32; 19], a4: &[u32; 19], default_ptr: u32) -> (i32, u32) {
    let old0 = a0[0];
    a0.copy_from_slice(a4);
    let selected = if old0 == 0 { default_ptr } else { old0 };
    (18, selected)
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct State47dc20 {
    pub g840: u32,
    pub g83c: u32,
    pub g84c: u32,
    pub g854: u32,
    pub g82c: u32,
    pub g838: u32,
    pub g848: u32,
    pub g850: u32,
    pub g860: u32,
}
/// `sub_47DC20`: initialise the 47DC20 state block; return5.
pub fn sub_47dc20(a1_nonzero: bool, st: &mut State47dc20) -> i32 {
    if a1_nonzero {
        st.g840 = 0;
        st.g83c = 0;
    }
    st.g84c = 0;
    st.g854 = 0;
    st.g82c = 0;
    st.g838 = 1;
    st.g848 = 5;
    st.g850 = 1;
    st.g860 = u32::MAX;
    5
}
/// `sub_431B20`: count nodes in the chain starting at next[start].
pub fn sub_431b20(next: &[u32], start: usize) -> i32 {
    let mut v3 = next[start];
    let mut v2 = 0;
    while v3 != 0 {
        v2 += 1;
        v3 = next[v3 as usize];
    }
    v2
}
/// `sub_4CEE80`: selector address: a1==2→0x7C3E28, else 0x7C3D68+96*v2.
pub fn sub_4cee80(a1: usize, d7c4bec: u32) -> usize {
    if a1 == 2 {
        return 0x007C_3E28;
    }
    let v2 = if d7c4bec == 1 { a1 + 1 } else { a1 };
    0x007C_3D68 + 96 * v2
}
/// `sub_4C30E0`: true except a1==7, a1==8, or a1==9.
pub fn sub_4c30e0(a1: u32) -> bool {
    if a1 < 8 {
        a1 != 7
    } else if a1 <= 8 {
        false
    } else {
        a1 != 9
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeat_latch_threshold_and_scaled_read_match_decompile() {
        let mut ring = [0u32; 32];
        ring[5] = 4;
        ring[4] = 0;
        let mut counter = 0u32;
        // bit 2 present; now != prev -> result1, counter0.
        assert_eq!(sub_4df660(2, 10, &ring, 5, &mut counter), 1);
        assert_eq!(counter, 0);
        ring[4] = 4;
        assert_eq!(sub_4df660(2, 10, &ring, 5, &mut counter), 0);
        assert_eq!(counter, 1);
        assert_eq!(sub_4df660(2, 0, &ring, 5, &mut counter), 1); // counter1>a2, cond2 false
        assert_eq!(counter, 0);
        ring[5] = 1;
        assert_eq!(sub_4df660(3, 10, &ring, 5, &mut counter), 0);
        assert_eq!(counter, 0);
        let mut value = 0.35f32;
        let mut c = 0u32;
        assert_eq!(sub_497380(0, &mut value, &mut c), 0);
        assert_eq!(c, 3);
        assert!((value - 0.05).abs() < 1e-6);
        let mut value = 0.35f32;
        let mut c = 15u32;
        sub_497380(0, &mut value, &mut c);
        assert_eq!(c, 2); // 15+3=18 mod16
        let mut value = 0.35f32;
        let mut c = 7u32;
        sub_497380(-1, &mut value, &mut c);
        assert_eq!((value, c), (0.35, 7));
        assert_eq!(sub_4c18c0(0, 0, -2.0, 3.0), f64::from(2.0f32 * 2.24f32));
        assert_eq!(sub_4c18c0(1, 0, -2.0, -3.0), f64::from(3.0f32 * 2.24f32));
    }

    #[test]
    fn slot_copy_state_init_chain_and_address_select_match_decompile() {
        let mut values = vec![1u32; 17 * 32];
        values[17 * 5] = 0;
        assert_eq!(sub_494860(&values), Some(85));
        let values = vec![1u32; 17 * 32];
        assert_eq!(sub_494860(&values), None);
        let mut a0 = [0u32; 19];
        a0[0] = 55;
        let a4 = [7u32; 19];
        assert_eq!(sub_492560(&mut a0, &a4, 0xCAFE), (18, 55));
        assert_eq!(a0, a4);
        let mut a0 = [0u32; 19];
        assert_eq!(sub_492560(&mut a0, &a4, 0xCAFE), (18, 0xCAFE));
        let mut st = State47dc20 {
            g840: 9,
            g83c: 9,
            g84c: 9,
            g854: 9,
            g82c: 9,
            g838: 0,
            g848: 0,
            g850: 0,
            g860: 0,
        };
        assert_eq!(sub_47dc20(true, &mut st), 5);
        assert_eq!(
            (st.g840, st.g83c, st.g84c, st.g854, st.g82c, st.g838, st.g848, st.g850, st.g860),
            (0, 0, 0, 0, 0, 1, 5, 1, u32::MAX)
        );
        let next = [1u32, 2, 0, 0];
        assert_eq!(sub_431b20(&next, 0), 2);
        assert_eq!(sub_431b20(&next, 2), 0);
        assert_eq!(sub_4cee80(2, 0), 0x007C_3E28);
        assert_eq!(sub_4cee80(0, 1), 0x007C_3D68 + 96);
        assert_eq!(sub_4cee80(0, 0), 0x007C_3D68);
        assert!(sub_4c30e0(0));
        assert!(!sub_4c30e0(7));
        assert!(!sub_4c30e0(8));
        assert!(!sub_4c30e0(9));
        assert!(sub_4c30e0(10));
    }
}
