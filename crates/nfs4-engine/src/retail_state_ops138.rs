//! Hundred-and-thirty-eighth small batch: Windows hook install state wrapper.

/// `sub_54F340`: dword_5C4338=a1, dword_5C433C=a2. If thread handle
/// (dword_5C4330) is already nonzero return a1. Else install hook (API result
/// supplied): thread_handle=hook_result, installed(dword_5C4334)=1, return it.
pub fn sub_54f340(
    a1: u32,
    a2: u32,
    hook_result: u32,
    thread_handle: &mut u32,
    installed: &mut u32,
    dword_5c4338: &mut u32,
    dword_5c433c: &mut u32,
) -> u32 {
    *dword_5c433c = a2;
    *dword_5c4338 = a1;
    if *thread_handle != 0 {
        return a1;
    }
    *thread_handle = hook_result;
    *installed = 1;
    hook_result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hook_install_state_wrapper_matches_decompile() {
        let (mut th, mut inst, mut g38, mut g3c) = (0u32, 9u32, 0u32, 0u32);
        assert_eq!(
            sub_54f340(111, 222, 77, &mut th, &mut inst, &mut g38, &mut g3c),
            77
        );
        assert_eq!((th, inst, g38, g3c), (77, 1, 111, 222));
        let (mut th, mut inst, mut g38, mut g3c) = (5u32, 9u32, 0u32, 0u32);
        assert_eq!(
            sub_54f340(111, 222, 77, &mut th, &mut inst, &mut g38, &mut g3c),
            111
        );
        assert_eq!((th, inst, g38, g3c), (5, 9, 111, 222));
    }
}
