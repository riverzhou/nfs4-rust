//! Hundred-and-eighteenth small batch: cursor callback gate and opcode dispatcher.

/// `sub_46F240`: if callback nonnull call it with six args (record flag), then
/// SetCursor(nullptr), ShowCursor(false) (side effects omitted), return1.
pub fn sub_46f240(callback_present: bool, callback_called: &mut bool) -> i32 {
    if callback_present {
        *callback_called = true;
    }
    1
}
/// `sub_4FB880`: v3=*a2; if flag_word==0 and v3<22 dispatch
/// table[v3](a1, a2, 4*v3); always return1. Records dispatch args.
pub fn sub_4fb880(
    flag_word: u16,
    a1: u32,
    a2_addr: u32,
    code: u8,
    dispatched: &mut Option<[u32; 3]>,
) -> i32 {
    if flag_word == 0 && code < 22 {
        *dispatched = Some([a1, a2_addr, 4 * u32::from(code)]);
    } else {
        *dispatched = None;
    }
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cursor_callback_gate_and_opcode_dispatch_match_decompile() {
        let mut called = false;
        assert_eq!(sub_46f240(false, &mut called), 1);
        assert!(!called);
        assert_eq!(sub_46f240(true, &mut called), 1);
        assert!(called);
        let mut d = Some([9u32; 3]);
        assert_eq!(sub_4fb880(0, 100, 200, 3, &mut d), 1);
        assert_eq!(d, Some([100, 200, 12]));
        assert_eq!(sub_4fb880(1, 100, 200, 3, &mut d), 1);
        assert_eq!(d, None);
        assert_eq!(sub_4fb880(0, 100, 200, 22, &mut d), 1);
        assert_eq!(d, None);
    }
}
