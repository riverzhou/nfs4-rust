//! Hundred-and-first small batch: one-shot callback reset and hook unhook state.

/// `sub_552B90`: if obj84!=0 call callback(a2), then obj84=0,obj188=1 and
/// return callback result; otherwise return original object pointer.
pub fn sub_552b90(
    obj84: &mut u32,
    obj188: &mut u8,
    a2: u32,
    callback_result: i32,
    base_addr: i32,
) -> i32 {
    let _ = a2;
    if *obj84 != 0 {
        *obj84 = 0;
        *obj188 = 1;
        callback_result
    } else {
        base_addr
    }
}
/// `sub_54F300`: if flag!=0 and thread handle nonnull unhook it, clear handle
/// and installed flag, return unhook result; else return0 (undefined original).
pub fn sub_54f300(
    flag: &mut u8,
    thread_handle: &mut Option<u32>,
    hook_installed: &mut u32,
    unhook_result: i32,
) -> i32 {
    if *flag == 0 || thread_handle.is_none() {
        return 0;
    }
    *thread_handle = None;
    *hook_installed = 0;
    unhook_result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_shot_callback_and_hook_teardown_match_decompile() {
        let (mut obj84, mut obj188) = (5u32, 0u8);
        assert_eq!(sub_552b90(&mut obj84, &mut obj188, 33, 77, 1000), 77);
        assert_eq!((obj84, obj188), (0, 1));
        let (mut obj84, mut obj188) = (0u32, 0u8);
        assert_eq!(sub_552b90(&mut obj84, &mut obj188, 33, 77, 1000), 1000);
        assert_eq!((obj84, obj188), (0, 0));
        let (mut flag, mut th, mut inst) = (1u8, Some(5u32), 1u32);
        assert_eq!(sub_54f300(&mut flag, &mut th, &mut inst, 77), 77);
        assert_eq!((flag, th, inst), (1, None, 0));
        let (mut flag, mut th, mut inst) = (0u8, Some(5u32), 1u32);
        assert_eq!(sub_54f300(&mut flag, &mut th, &mut inst, 77), 0);
        assert_eq!((th, inst), (Some(5), 1));
        let (mut flag, mut th, mut inst) = (1u8, None, 1u32);
        assert_eq!(sub_54f300(&mut flag, &mut th, &mut inst, 77), 0);
        assert_eq!((th, inst), (None, 1));
    }
}
