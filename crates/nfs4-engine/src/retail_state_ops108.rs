//! Hundred-and-eighth small batch: two COM property set/unset wrappers.

fn call_prop(
    a2: u32,
    initial_result: i32,
    object_present: bool,
    method_kind: u32,
    method_result: i32,
    trace: &mut [u32; 3],
) -> i32 {
    trace[2] = a2;
    if !object_present {
        trace[0] = 0;
        trace[1] = 0;
        return initial_result;
    }
    trace[0] = method_kind;
    trace[1] = 1;
    method_result
}
/// `sub_551220`: query property; if object returned call vtable+148(obj,0)
/// then vtable+8(obj) and return latter; else return query result.
pub fn sub_551220(
    a2: u32,
    initial_result: i32,
    object_present: bool,
    method_result: i32,
    trace: &mut [u32; 3],
) -> i32 {
    call_prop(
        a2,
        initial_result,
        object_present,
        148,
        method_result,
        trace,
    )
}
/// `sub_551260`: same but vtable+152 before vtable+8.
pub fn sub_551260(
    a2: u32,
    initial_result: i32,
    object_present: bool,
    method_result: i32,
    trace: &mut [u32; 3],
) -> i32 {
    call_prop(
        a2,
        initial_result,
        object_present,
        152,
        method_result,
        trace,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn com_property_wrappers_match_decompile() {
        let mut t = [9u32; 3];
        assert_eq!(sub_551220(55, 12, true, 77, &mut t), 77);
        assert_eq!(t, [148, 1, 55]);
        assert_eq!(sub_551220(55, 12, false, 77, &mut t), 12);
        assert_eq!(t, [0, 0, 55]);
        let mut t = [9u32; 3];
        assert_eq!(sub_551260(55, 12, true, 77, &mut t), 77);
        assert_eq!(t, [152, 1, 55]);
    }
}
