//! Ninety-sixth small batch: two global allocation-release helpers (lock-free model).

/// `sub_560DE0`: if dword_9EED34 nonnull release it and clear; then same for
/// dword_9EED38; return last nfree result (passed in as freed_result).
/// If both were null the original result is indeterminate; model returns 0.
pub fn sub_560de0(
    dword_9eed34: &mut Option<u32>,
    dword_9eed38: &mut Option<u32>,
    freed_result: u32,
) -> u32 {
    let mut had = false;
    let mut result = 0u32;
    if dword_9eed34.is_some() {
        *dword_9eed34 = None;
        had = true;
        result = freed_result;
    }
    if dword_9eed38.is_some() {
        *dword_9eed38 = None;
        had = true;
        result = freed_result;
    }
    if had {
        result
    } else {
        0
    }
}
/// `sub_56983C`: if dword_5C6CE0 nonnull release it and clear; return nfree
/// result. If null the original return is indeterminate; model returns 0.
pub fn sub_56983c(ptr: &mut Option<u32>, freed_result: u32) -> u32 {
    if ptr.is_some() {
        *ptr = None;
        freed_result
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allocation_release_helpers_match_decompile() {
        let (mut a, mut b) = (Some(11u32), Some(22u32));
        assert_eq!(sub_560de0(&mut a, &mut b, 7), 7);
        assert_eq!((a, b), (None, None));
        let (mut a, mut b) = (Some(11u32), None);
        assert_eq!(sub_560de0(&mut a, &mut b, 7), 7);
        assert_eq!((a, b), (None, None));
        let (mut a, mut b) = (None, Some(22u32));
        assert_eq!(sub_560de0(&mut a, &mut b, 7), 7);
        assert_eq!((a, b), (None, None));
        let mut p = Some(99u32);
        assert_eq!(sub_56983c(&mut p, 7), 7);
        assert_eq!(p, None);
        let mut p = None;
        assert_eq!(sub_56983c(&mut p, 7), 0);
        assert_eq!(p, None);
    }
}
