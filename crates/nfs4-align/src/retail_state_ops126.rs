//! Hundred-and-twenty-sixth small batch: flag-bit callback trigger and clear.

/// `sub_48F150`: result=-1 if flags bit1 set else0. If set: optional callback,
/// clear bit1 (flags&=~2), return object pointer base_addr; else return0.
pub fn sub_48f150(
    flags: &mut u16,
    callback_present: bool,
    callback_called: &mut bool,
    base_addr: i32,
) -> i32 {
    if *flags & 2 != 0 {
        if callback_present {
            *callback_called = true;
        }
        *flags &= !2;
        base_addr
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flag_bit_callback_trigger_and_clear_match_decompile() {
        let mut f = 0u16;
        let mut called = false;
        assert_eq!(sub_48f150(&mut f, true, &mut called, 1000), 0);
        assert!(!called);
        assert_eq!(f, 0);
        let mut f = 3u16;
        assert_eq!(sub_48f150(&mut f, true, &mut called, 1000), 1000);
        assert!(called);
        assert_eq!(f, 1);
        let mut f = 2u16;
        let mut called = false;
        assert_eq!(sub_48f150(&mut f, false, &mut called, 1000), 1000);
        assert!(!called);
        assert_eq!(f, 0);
    }
}
