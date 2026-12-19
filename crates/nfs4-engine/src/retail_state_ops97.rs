//! Ninety-seventh small batch: three optional-callback wrappers/selectors.

/// `sub_552010`: if off_5C4454 nonnull return its callback result else0.
pub fn sub_552010(callback_present: bool, callback_result: i32) -> i32 {
    if callback_present {
        callback_result
    } else {
        0
    }
}
/// `sub_5572B0`: v1=*(a1+12); if *(v1+56)!=0 return its callback result else0.
pub fn sub_5572b0(field12_present: bool, callback_present: bool, callback_result: i32) -> i32 {
    if field12_present && callback_present {
        callback_result
    } else {
        0
    }
}
/// `sub_57CB00`: if byte_9E6DC0[16*a1+5]==3 call dword_9E6DB0(a1,a3), else
/// sub_586AB0(a2); return0. Record (kind,args...) in call_out.
pub fn sub_57cb00(a1: u32, a2: u32, a3: u32, mode_is_3: bool, call_out: &mut [u32; 3]) -> i32 {
    if mode_is_3 {
        call_out[0] = 1;
        call_out[1] = a1;
        call_out[2] = a3;
    } else {
        call_out[0] = 2;
        call_out[1] = a2;
        call_out[2] = 0;
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn optional_callbacks_and_mode_dispatch_match_decompile() {
        assert_eq!(sub_552010(true, 42), 42);
        assert_eq!(sub_552010(false, 42), 0);
        assert_eq!(sub_5572b0(true, true, 55), 55);
        assert_eq!(sub_5572b0(true, false, 55), 0);
        assert_eq!(sub_5572b0(false, true, 55), 0);
        let mut c = [9u32; 3];
        assert_eq!(sub_57cb00(5, 7, 9, true, &mut c), 0);
        assert_eq!(c, [1, 5, 9]);
        assert_eq!(sub_57cb00(5, 7, 9, false, &mut c), 0);
        assert_eq!(c, [2, 7, 0]);
    }
}
