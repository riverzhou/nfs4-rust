//! Ninety-ninth small batch: callback result post-processing and object rebind.

/// `sub_557970`: invokes nested callback; if result nonzero replace its low16
/// with word_5C57C0.
pub fn sub_557970(callback_result: u32, word_5c57c0: u16) -> u32 {
    if callback_result != 0 {
        (callback_result & 0xFFFF_0000) | u32::from(word_5c57c0)
    } else {
        0
    }
}
/// `sub_557AE0`: if a1!=0 set obj[76]=0,obj[80]=a2; call vtable56(a3,a1).
/// Records callback args and returns callback result parameter.
pub fn sub_557ae0(
    a1: u32,
    a2: u32,
    a3: u32,
    field76: &mut u32,
    field80: &mut u32,
    callback_result: i32,
    cb_args: &mut [u32; 2],
) -> i32 {
    if a1 != 0 {
        *field76 = 0;
        *field80 = a2;
    }
    cb_args[0] = a3;
    cb_args[1] = a1;
    callback_result
}
/// `sub_576AA0`: 64-bit callback result (low/high); compare low32 with
/// *(high+8)+4. Callback output and pointed memory are supplied by caller.
pub fn sub_576aa0(low: u32, high: u32, field8_at_high: u32) -> bool {
    let _ = high;
    low >= field8_at_high.wrapping_add(4)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn low_word_patch_and_rebind_callback_match_decompile() {
        assert_eq!(sub_557970(0x1234_5678, 0xABCD), 0x1234_ABCD);
        assert_eq!(sub_557970(0, 0xABCD), 0);
        let (mut f76, mut f80) = (9u32, 9u32);
        let mut args = [0u32; 2];
        assert_eq!(
            sub_557ae0(11, 22, 33, &mut f76, &mut f80, 77, &mut args),
            77
        );
        assert_eq!((f76, f80, args), (0, 22, [33, 11]));
        let (mut f76, mut f80) = (9u32, 9u32);
        let mut args = [0u32; 2];
        assert_eq!(sub_557ae0(0, 22, 33, &mut f76, &mut f80, 77, &mut args), 77);
        assert_eq!((f76, f80, args), (9, 9, [33, 0]));
        assert!(sub_576aa0(100, 5, 10));
        assert!(!sub_576aa0(10, 5, 10));
    }
}
