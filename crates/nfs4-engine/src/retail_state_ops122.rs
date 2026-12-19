//! Hundred-and-twenty-second small batch: OS result wrappers with supplied status.

/// `sub_549068`: if module handle present unload it and clear; return0.
pub fn sub_549068(h_module: &mut Option<u32>) -> i32 {
    if h_module.is_some() {
        *h_module = None;
    }
    0
}
/// `sub_54CE60`: CreateDirectoryA success→0 else errno value (supplied).
pub fn sub_54ce60(api_success: bool, errno_value: i32) -> i32 {
    if api_success {
        0
    } else {
        errno_value
    }
}
/// `sub_551600`: RemoveDirectoryA success→0 else errno value.
pub fn sub_551600(api_success: bool, errno_value: i32) -> i32 {
    if api_success {
        0
    } else {
        errno_value
    }
}
/// `sub_551790`: DeleteFileA success→0 else errno value.
pub fn sub_551790(api_success: bool, errno_value: i32) -> i32 {
    if api_success {
        0
    } else {
        errno_value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supplied_status_os_wrappers_match_decompile() {
        let mut h = Some(9u32);
        assert_eq!(sub_549068(&mut h), 0);
        assert_eq!(h, None);
        for r in [
            sub_54ce60(true, 5),
            sub_551600(true, 5),
            sub_551790(true, 5),
        ] {
            assert_eq!(r, 0);
        }
        for r in [
            sub_54ce60(false, 5),
            sub_551600(false, 5),
            sub_551790(false, 5),
        ] {
            assert_eq!(r, 5);
        }
    }
}
