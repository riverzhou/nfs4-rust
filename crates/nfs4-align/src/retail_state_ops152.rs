//! Hundred-and-fifty-second small batch: 7 composition, lookup and pointer-result wrappers.

/// `sub_4B9260`: return sub_4B91D0(...)−sub_4B9170(...).
pub fn sub_4b9260(d729284: u32, word94: u16, f140: u32, f142: u32, f148: u32, f150: u32) -> i32 {
    super::retail_state_ops14::sub_4b91d0(d729284, word94, f140, f142, f148, f150)
        - super::retail_state_ops14::sub_4b9170(d729284, word94, f140, f148)
}
/// `sub_552150`: old=dword5C445C; new=sub_552130(); dword=new; return new−old.
pub fn sub_552150(old_value: u32, new_value: u32, dword_5c445c: &mut u32) -> i32 {
    *dword_5c445c = new_value;
    new_value.wrapping_sub(old_value) as i32
}
/// `sub_549C60`: disassembly computes (44*a1+80)+sub_565E00(a2); sub_565E00 is
/// constant 0 via sub_57C5F0, so returns 44*a1+80.
pub fn sub_549c60(a1: u32) -> i32 {
    44i32.wrapping_mul(a1 as i32).wrapping_add(80)
}
/// `sub_474790`: v3=table[50*a2+a1]; nonzero→sub_473450(v3+796) result supplied else0.
pub fn sub_474790(a1: usize, a2: usize, table: &[u32], sub_result: i32) -> i32 {
    let v3 = table[50 * a2 + a1];
    if v3 != 0 {
        sub_result
    } else {
        0
    }
}
/// `sub_431180`: scan i<count: if entry byte4 nonzero→call sub_4F6850 (count calls);
/// returns a1.
pub fn sub_431180(a1: u32, count: usize, flags: &[u8], callback_count: &mut usize) -> u32 {
    for i in 0..count {
        if flags[i] != 0 {
            *callback_count += 1;
        }
    }
    a1
}
/// `sub_546760`: if a1==−1 thread=GetCurrentThread else thread=*a1; TerminateThread
/// then return CloseHandle result (supplied); handle selection recorded by chosen.
pub fn sub_546760(
    a1_is_minus1: bool,
    deref_handle: u32,
    getcurrent_handle: u32,
    close_result: i32,
    chosen: &mut u32,
) -> i32 {
    let current_thread = if a1_is_minus1 {
        getcurrent_handle
    } else {
        deref_handle
    };
    *chosen = current_thread;
    close_result
}
/// `sub_4D0040`: ptr=sub_4CEE80(a1) (address supplied); if a1==0 or global==1:
/// r=(*ptr==0); *ptr=r; return r (as pointer). Else return original ptr.
pub fn sub_4d0040(a1: u32, dword_7c4bec: i32, obj_ptr: u32, obj0: &mut u32) -> i32 {
    if a1 == 0 || dword_7c4bec == 1 {
        let r = u32::from(*obj0 == 0);
        *obj0 = r;
        r as i32
    } else {
        obj_ptr as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compositions_and_lookup_wrappers_match_decompile() {
        assert_eq!(
            sub_4b9260(1, 0, 0x0007_0000, 0x0003_0000, 0x0005_0000, 0x0002_0000),
            -38
        );
        assert_eq!(sub_4b9260(0, 1, 0x0007_0000, 0x0003_0000, 0, 0), -56);
        assert_eq!(sub_4b9260(0, 0, 0, 0, 0x0003_0000, 0x0005_0000), -10);
        let mut g = 9u32;
        assert_eq!(sub_552150(100, 105, &mut g), 5);
        assert_eq!(g, 105);
        assert_eq!(sub_552150(105, 100, &mut g), -5);
        assert_eq!(sub_549c60(0), 80);
        assert_eq!(sub_549c60(1), 124);
        let mut tab = vec![0u32; 100];
        tab[52] = 77;
        assert_eq!(sub_474790(2, 1, &tab, 999), 999);
        assert_eq!(sub_474790(1, 1, &tab, 999), 0);
        let mut calls = 0usize;
        assert_eq!(sub_431180(123, 4, &[1, 0, 1, 0], &mut calls), 123);
        assert_eq!(calls, 2);
    }

    #[test]
    fn thread_handle_selection_and_pointer_result_wrapper_match_decompile() {
        let mut chosen = 0u32;
        assert_eq!(sub_546760(true, 11, 22, 33, &mut chosen), 33);
        assert_eq!(chosen, 22);
        assert_eq!(sub_546760(false, 11, 22, 33, &mut chosen), 33);
        assert_eq!(chosen, 11);
        let mut obj0 = 0u32;
        assert_eq!(sub_4d0040(5, 1, 12345, &mut obj0), 1);
        assert_eq!(obj0, 1);
        let mut obj0 = 3u32;
        assert_eq!(sub_4d0040(0, 0, 12345, &mut obj0), 0);
        assert_eq!(obj0, 0);
        let mut obj0 = 3u32;
        assert_eq!(sub_4d0040(5, 0, 12345, &mut obj0), 12345);
        assert_eq!(obj0, 3);
    }
}
