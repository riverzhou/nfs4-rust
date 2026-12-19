//! Hundred-and-sixteenth small batch: two signed-index vtable dispatch wrappers.

fn dispatch(index: i32, callback_result: i32, method_kind: i32) -> i32 {
    let _ = method_kind;
    let v = (index as i16) as i32;
    if v >= 0 {
        callback_result
    } else {
        v
    }
}
/// `sub_46EAC0`: if (i16)index>=0 call vtable+40(obj) and return its result;
/// negative index returns sign-extended index.
pub fn sub_46eac0(index: i32, callback_result: i32) -> i32 {
    dispatch(index, callback_result, 40)
}
/// `sub_46EAF0`: same for vtable+44.
pub fn sub_46eaf0(index: i32, callback_result: i32) -> i32 {
    dispatch(index, callback_result, 44)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signed_index_vtable_wrappers_match_decompile() {
        assert_eq!(sub_46eac0(5, 77), 77);
        assert_eq!(sub_46eaf0(5, 77), 77);
        assert_eq!(sub_46eac0(-1, 77), -1);
        assert_eq!(sub_46eaf0(-2, 77), -2);
        assert_eq!(sub_46eac0(0x8000, 77), -32768);
    }
}
