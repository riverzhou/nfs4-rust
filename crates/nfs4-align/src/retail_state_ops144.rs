//! Hundred-and-forty-fourth small batch: negative counter decrement/reset plus callback result gate.

/// `sub_557A60`: if field76<0: when >=-4 decrement it; else invoke first
/// callback (result supplied, record first_called) and if nonzero field76=-1.
/// Then always invoke final callback: nonzero→return a3, else0.
pub fn sub_557a60(
    field76: &mut i32,
    first_callback_result: i32,
    final_callback_result: i32,
    a3: i32,
    first_called: &mut bool,
) -> i32 {
    if *field76 < 0 {
        if *field76 >= -4 {
            *field76 -= 1;
        } else {
            *first_called = true;
            if first_callback_result != 0 {
                *field76 = -1;
            }
        }
    }
    if final_callback_result != 0 {
        a3
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn negative_counter_and_callback_result_gate_match_decompile() {
        let (mut f, mut called) = (0i32, false);
        assert_eq!(sub_557a60(&mut f, 5, 7, 33, &mut called), 33);
        assert_eq!((f, called), (0, false));
        let (mut f, mut called) = (-1i32, false);
        assert_eq!(sub_557a60(&mut f, 5, 0, 33, &mut called), 0);
        assert_eq!((f, called), (-2, false));
        let (mut f, mut called) = (-4i32, false);
        assert_eq!(sub_557a60(&mut f, 5, 1, 33, &mut called), 33);
        assert_eq!((f, called), (-5, false));
        let (mut f, mut called) = (-5i32, false);
        assert_eq!(sub_557a60(&mut f, 1, 1, 33, &mut called), 33);
        assert_eq!((f, called), (-1, true));
        let (mut f, mut called) = (-6i32, false);
        assert_eq!(sub_557a60(&mut f, 0, 0, 33, &mut called), 0);
        assert_eq!((f, called), (-6, true));
    }
}
