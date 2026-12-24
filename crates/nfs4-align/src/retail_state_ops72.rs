//! Seventy-second small batch: view link setup and numeric-cache reset.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct State473710 {
    pub word4: u16,
    pub ptr8: usize,
    pub ptr12: usize,
}
/// `sub_473710`: link a2 view: ptr8=a2, word4=a2+958 word, ptr12=a2+960; return1.
pub fn sub_473710(a2_ptr: usize, word_at_958: u16) -> (State473710, i32) {
    let s = State473710 {
        word4: word_at_958,
        ptr8: a2_ptr,
        ptr12: a2_ptr.wrapping_add(960),
    };
    (s, 1)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct State525100 {
    pub arr_a: [u32; 2],
    pub arr_b: [u32; 4],
    pub arr_c: [u32; 2],
    pub arr_d: [u32; 2],
    pub d68: u32,
    pub d80: u32,
    pub d340: u32,
    pub d338: u32,
    pub d2b4: u32,
    pub d7c: u32,
}
/// `sub_525100`: clear two-entry arrays and scalar caches; d2b4=100000; return1.
pub fn sub_525100(state: &mut State525100) -> i32 {
    for i in 0..2 {
        state.arr_a[i] = 0;
        state.arr_b[2 * i] = 0;
        state.arr_c[i] = 0;
        state.arr_d[i] = 0;
    }
    state.d68 = 0;
    state.d80 = 0;
    state.d340 = 0;
    state.d338 = 0;
    state.d2b4 = 100_000;
    state.d7c = 0;
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn view_link_and_numeric_cache_reset_match_decompile() {
        let (s, r) = sub_473710(1000, 0xBEEF);
        assert_eq!(r, 1);
        assert_eq!((s.word4, s.ptr8, s.ptr12), (0xBEEF, 1000, 1960));
        let mut st = State525100 {
            arr_a: [9, 9],
            arr_b: [9, 9, 9, 9],
            arr_c: [9, 9],
            arr_d: [9, 9],
            d68: 9,
            d80: 9,
            d340: 9,
            d338: 9,
            d2b4: 9,
            d7c: 9,
        };
        assert_eq!(sub_525100(&mut st), 1);
        assert_eq!(st.arr_a, [0, 0]);
        assert_eq!(st.arr_b, [0, 9, 0, 9]);
        assert_eq!(st.arr_c, [0, 0]);
        assert_eq!(st.arr_d, [0, 0]);
        assert_eq!(
            (st.d68, st.d80, st.d340, st.d338, st.d2b4, st.d7c),
            (0, 0, 0, 0, 100_000, 0)
        );
    }
}
