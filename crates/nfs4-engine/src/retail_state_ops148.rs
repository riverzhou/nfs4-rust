//! Hundred-and-forty-eighth small batch: 14 selection, state-update and OS-result wrappers.

/// `sub_48DF30`: v=double(sub_4BC7E0); store f32 bits of v*3.0+1.0 to
/// dword_7C3E70; return address unk_7C3E28.
pub fn sub_48df30(v: f64, dword_7c3e70: &mut u32) -> u32 {
    *dword_7c3e70 = ((v * 3.0 + 1.0) as f32).to_bits();
    0x7C3E28
}
/// `sub_4CA2F0`: after sub_51A080 writes globals, add dword7C54BC to 7C54C0
/// and 7C54B4 to 7C54B8; return a1.
pub fn sub_4ca2f0(
    a1: u32,
    dword_7c54c0: &mut u32,
    dword_7c54bc: u32,
    dword_7c54b8: &mut u32,
    dword_7c54b4: u32,
) -> u32 {
    *dword_7c54c0 = dword_7c54c0.wrapping_add(dword_7c54bc);
    *dword_7c54b8 = dword_7c54b8.wrapping_add(dword_7c54b4);
    a1
}
/// `sub_4DC200`: field18==1.0f and predicate true→slot=0 else slot=1;
/// returns a1.
pub fn sub_4dc200(field18: f32, predicate: bool, a1: usize, slots: &mut [u32]) -> usize {
    slots[a1] = if field18 == 1.0f32 && predicate { 0 } else { 1 };
    a1
}
/// `sub_4BCB70`: word94==2→calls sub_4BC640, else sub_4BA960(a1). Record branch
/// as [1,0] or [2,a1].
pub fn sub_4bcb70(word94: u16, a1: u32, call: &mut [u32; 2]) {
    if word94 == 2 {
        call[0] = 1;
        call[1] = 0;
    } else {
        call[0] = 2;
        call[1] = a1;
    }
}
/// `sub_48AEF0`: v2=sub_4917C0(a2), then sub_48AE90(a1,v2); return0.
/// Record [a1,v2].
pub fn sub_48aef0(a1: u32, calc_result: i32, record: &mut [u32; 2]) -> i32 {
    record[0] = a1;
    record[1] = calc_result as u32;
    0
}
/// `sub_467340`: valid only flag==0 and a1 in {13,27}; then call sub_484B80(a2)
/// and dword_826074(0); always return0.
pub fn sub_467340(
    a1: u32,
    dword_686268: u32,
    a2: u32,
    reset_called: &mut bool,
    dword_826074_arg: &mut Option<u32>,
) -> i32 {
    let _ = a2;
    if dword_686268 == 0 && (a1 == 13 || a1 == 27) {
        *reset_called = true;
        *dword_826074_arg = Some(0);
    }
    0
}
/// `sub_546A20`: sub_5464B0(1,[a1],0xFFFFFFFF) always returns0.
pub fn sub_546a20(_a1: u32) -> u32 {
    0
}
/// `sub_546B10`: same as sub_546A20.
pub fn sub_546b10(_a1: u32) -> u32 {
    0
}
/// `sub_5469F0`: sub_5464B0(1,[handle],0)==handle always true.
pub fn sub_5469f0(_handle: u32) -> bool {
    true
}
/// `sub_4B9110`: count derived from word table; scan i=count-1..0 first
/// sub_4B9060 true→i else−1.
pub fn sub_4b9110(count: i32, matches: &[bool]) -> i32 {
    let mut i = count - 1;
    while i >= 0 {
        if matches[i as usize] {
            return i;
        }
        i -= 1;
    }
    -1
}
/// `sub_559700`: v4[0]=20,v4[1]=a3; return getsockname(...v4)!=-1 (API result supplied).
pub fn sub_559700(api_result: i32, a3: u32, v4: &mut [u32; 3]) -> bool {
    v4[1] = a3;
    v4[0] = 20;
    api_result != -1
}
/// `sub_5563D0`: if dword_5C4880 nonzero return delay(ptr) (result supplied);
/// else original return undefined, model0.
pub fn sub_5563d0(present: bool, delay_result: i32) -> i32 {
    if present {
        delay_result
    } else {
        0
    }
}
/// `sub_578CB0`: MoveFileA success→0 else errno value (OS result supplied).
pub fn sub_578cb0(success: bool, errno_value: i32) -> i32 {
    if success {
        0
    } else {
        errno_value
    }
}
/// `sub_5668E0`: GetModuleHandleA result if nonnull, else LoadLibraryA result.
pub fn sub_5668e0(already_loaded: Option<u32>, load_result: u32) -> u32 {
    already_loaded.unwrap_or(load_result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_updates_and_branch_selection_match_decompile() {
        let mut bits = 0u32;
        assert_eq!(sub_48df30(1.0, &mut bits), 0x7C3E28);
        assert_eq!(bits, 4.0f32.to_bits());
        let (mut c0, mut b8) = (10u32, 100u32);
        assert_eq!(sub_4ca2f0(123, &mut c0, 5, &mut b8, 7), 123);
        assert_eq!((c0, b8), (15, 107));
        let mut slots = [9u32; 3];
        assert_eq!(sub_4dc200(1.0, true, 1, &mut slots), 1);
        assert_eq!(slots[1], 0);
        assert_eq!(sub_4dc200(1.0, false, 2, &mut slots), 2);
        assert_eq!(slots[2], 1);
        let mut call = [9u32; 2];
        sub_4bcb70(2, 55, &mut call);
        assert_eq!(call, [1, 0]);
        sub_4bcb70(1, 55, &mut call);
        assert_eq!(call, [2, 55]);
        let mut rec = [0u32; 2];
        assert_eq!(sub_48aef0(5, 7, &mut rec), 0);
        assert_eq!(rec, [5, 7]);
        assert_eq!(sub_4b9110(3, &[true, false, true]), 2);
        assert_eq!(sub_4b9110(3, &[false; 3]), -1);
        assert_eq!(sub_4b9110(0, &[]), -1);
        let mut v = [9u32; 3];
        assert!(sub_559700(0, 77, &mut v));
        assert_eq!(v, [20, 77, 9]);
        assert!(!sub_559700(-1, 77, &mut v));
    }

    #[test]
    fn gates_handles_and_os_results_match_decompile() {
        let (mut reset, mut arg) = (false, None);
        assert_eq!(sub_467340(13, 0, 999, &mut reset, &mut arg), 0);
        assert!(reset);
        assert_eq!(arg, Some(0));
        let (mut reset, mut arg) = (false, None);
        assert_eq!(sub_467340(27, 0, 999, &mut reset, &mut arg), 0);
        assert!(reset);
        let (mut reset, mut arg) = (false, None);
        assert_eq!(sub_467340(13, 1, 999, &mut reset, &mut arg), 0);
        assert!(!reset);
        assert_eq!(arg, None);
        assert_eq!(sub_546a20(5), 0);
        assert_eq!(sub_546b10(5), 0);
        assert!(sub_5469f0(0));
        assert_eq!(sub_5563d0(true, 33), 33);
        assert_eq!(sub_5563d0(false, 33), 0);
        assert_eq!(sub_578cb0(true, 5), 0);
        assert_eq!(sub_578cb0(false, 5), 5);
        assert_eq!(sub_5668e0(Some(123), 456), 123);
        assert_eq!(sub_5668e0(None, 456), 456);
    }
}
