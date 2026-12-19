//! Hundred-and-sixth small batch: optional reset callback and resource resolve link.

/// `sub_553900`: if result!=0 call off_5B9A48[6](a2) (void), then call it
/// again for the return value; else return result. Record first call + result.
pub fn sub_553900(result: i32, a2: u32, first_call_made: &mut bool, second_result: i32) -> i32 {
    let _ = a2;
    if result != 0 {
        *first_call_made = true;
        second_result
    } else {
        result
    }
}
/// `sub_574000`: resolve a3 (result pointer or null). Non-null: copy its dword0/1
/// to a1+32/+40, set global= a1, return1; null→return0. a2 open hook ignored.
pub fn sub_574000(
    a1: u32,
    resolve_result: Option<(u32, u32)>,
    global_dword_5c8e7c: &mut u32,
    field32: &mut u32,
    field40: &mut u32,
) -> i32 {
    if let Some((d0, d1)) = resolve_result {
        *field32 = d0;
        *field40 = d1;
        *global_dword_5c8e7c = a1;
        1
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn optional_reset_callback_and_resource_link_match_decompile() {
        let mut called = false;
        assert_eq!(sub_553900(0, 9, &mut called, 42), 0);
        assert!(!called);
        assert_eq!(sub_553900(1, 9, &mut called, 42), 42);
        assert!(called);
        let (mut f32v, mut f40v, mut g) = (0u32, 0u32, 9u32);
        assert_eq!(
            sub_574000(123, Some((11, 22)), &mut g, &mut f32v, &mut f40v),
            1
        );
        assert_eq!((f32v, f40v, g), (11, 22, 123));
        let (mut f32v, mut f40v, mut g) = (5u32, 6u32, 9u32);
        assert_eq!(sub_574000(123, None, &mut g, &mut f32v, &mut f40v), 0);
        assert_eq!((f32v, f40v, g), (5, 6, 9));
    }
}
