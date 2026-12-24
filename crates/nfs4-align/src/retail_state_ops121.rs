//! Hundred-and-twenty-first small batch: mutex handle wrappers (OS result supplied).

/// `sub_4F7A20`: result=CreateMutexA(...); hObject=result; return result.
pub fn sub_4f7a20(create_handle: Option<u32>, h_object: &mut Option<u32>) -> Option<u32> {
    *h_object = create_handle;
    create_handle
}
/// `sub_4F7A38`: OpenMutex result nonzero→close and return1; null→return0.
pub fn sub_4f7a38(mutex_opened: bool) -> i32 {
    i32::from(mutex_opened)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mutex_handle_wrappers_match_decompile() {
        let mut h = None;
        assert_eq!(sub_4f7a20(Some(123), &mut h), Some(123));
        assert_eq!(h, Some(123));
        assert_eq!(sub_4f7a20(None, &mut h), None);
        assert_eq!(h, None);
        assert_eq!(sub_4f7a38(true), 1);
        assert_eq!(sub_4f7a38(false), 0);
    }
}
