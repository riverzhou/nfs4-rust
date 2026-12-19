//! Hundred-and-forty-ninth small batch: 15 string-predicate, composition and gated state helpers.

/// `sub_47FCC0`: null/empty→0; every non-NUL byte passes sub_47FC70→1 else0.
pub fn sub_47fcc0(s: &[u8]) -> u8 {
    if s.is_empty() || s[0] == 0 {
        return 0;
    }
    for &b in s {
        if b == 0 {
            break;
        }
        if !super::retail_state_ops::sub_47fc70(i32::from(b)) {
            return 0;
        }
    }
    1
}
/// `sub_47FD70`: null/empty→0; every non-NUL byte passes sub_47FD20→1 else0.
pub fn sub_47fd70(s: &[u8]) -> u8 {
    if s.is_empty() || s[0] == 0 {
        return 0;
    }
    for &b in s {
        if b == 0 {
            break;
        }
        let flag = super::retail_state_ops::sub_47fc70(i32::from(b));
        if !super::retail_state_ops145::sub_47fd20(flag, u32::from(b)) {
            return 0;
        }
    }
    1
}
/// `sub_47FE70`: null/empty→0; every non-NUL byte passes sub_47FE40≠0→1 else0.
pub fn sub_47fe70(s: &[u8]) -> u8 {
    if s.is_empty() || s[0] == 0 {
        return 0;
    }
    for &b in s {
        if b == 0 {
            break;
        }
        if super::retail_state_ops69::sub_47fe40(i32::from(b)) == 0 {
            return 0;
        }
    }
    1
}
/// `sub_49AEF0`: mode_ok=(7C4BF4!=3), ptr_present; if both, pred1&&pred2
/// clear bit0 of flags else set bit0. Return0.
pub fn sub_49aef0(
    mode_ok: bool,
    ptr_present: bool,
    pred1: bool,
    pred2: bool,
    flags: &mut u8,
) -> i32 {
    if mode_ok && ptr_present {
        if pred1 && pred2 {
            *flags &= !1u8;
        } else {
            *flags |= 1u8;
        }
    }
    0
}
/// `sub_490430`: if first_pred true→true; else index!=-1 and flag bit0x20 and
/// type in {22,30,23,24}.
pub fn sub_490430(first_pred: bool, index: i32, table_flag: &[u8], table_type: &[u32]) -> bool {
    if first_pred {
        return true;
    }
    if index == -1 {
        return false;
    }
    let i = index as usize;
    (table_flag[i] & 0x20) != 0 && matches!(table_type[i], 22 | 30 | 23 | 24)
}
/// `sub_500EB0`: if field1116<=0 return1.0; v3=f32(field/384.0);
/// return f32(sub_500E60(v3)*0.75f32) widened to f64.
pub fn sub_500eb0(field1116: i32) -> f64 {
    if field1116 <= 0 {
        return 1.0;
    }
    let v3 = (f64::from(field1116) / 384.0) as f32;
    let v4 = super::retail_state_ops73::sub_500e60(v3);
    f64::from(v4 * f32::from_bits(0x3F40_0000))
}
/// `sub_4A3150`: v2=float(sub_4BC7E0); call sub_4B1980(v2) which sets global=v2+1.0.
/// Original return value is undefined after void call.
pub fn sub_4a3150(v2: f32, global_5b9304: &mut f32) {
    super::retail_state_ops9::sub_4b1980(global_5b9304, v2);
}
/// `sub_5668FC`: module=sub_5668E0(a1); if nonnull return GetProcAddress result else0.
pub fn sub_5668fc(already_loaded: Option<u32>, load_result: u32, proc_result: u32) -> u32 {
    let module = super::retail_state_ops148::sub_5668e0(already_loaded, load_result);
    if module != 0 {
        proc_result
    } else {
        0
    }
}
/// `sub_575B40`: if sub_5759B0(a1,table) then sub_5754D0(a1,2,slots).
pub fn sub_575b40(a1: u32, table: &[u32], slots: &mut [Option<u32>]) {
    if super::retail_state_ops5::sub_5759b0(a1, table) {
        let _ = super::retail_state_ops85::sub_5754d0(a1 as usize, 2, slots);
    }
}
/// `sub_575B60`: same with value3.
pub fn sub_575b60(a1: u32, table: &[u32], slots: &mut [Option<u32>]) {
    if super::retail_state_ops5::sub_5759b0(a1, table) {
        let _ = super::retail_state_ops85::sub_5754d0(a1 as usize, 3, slots);
    }
}
/// `sub_546A40`: v3=100 if dword5C397C==0 else it; wait=1000*a2/v3;
/// v4=sub_5464B0(1,[a1,a3],wait); return v4==a1.
pub fn sub_546a40(a1: u32, a2: i32, a3: u32, dword_5c397c: i32) -> bool {
    let v3 = if dword_5c397c == 0 { 100 } else { dword_5c397c };
    let wait = 1000i32.wrapping_mul(a2) / v3;
    let v4 = super::retail_state_ops147::sub_5464b0(1, &[a1, a3], wait);
    v4 == a1
}
/// `sub_5590C0`: nested field word nonzero→sub_5590E0 result else Unlock result.
pub fn sub_5590c0(word_nonzero: bool, sub_result: i32, unlock_result: i32) -> i32 {
    if word_nonzero {
        sub_result
    } else {
        unlock_result
    }
}
/// `sub_56631C`: disabled byte9EF370==0→−10; else index=(u64)sub_57C5F0>>32=0,
/// array[0]=0; return0.
pub fn sub_56631c(enabled: bool, array: &mut [u32]) -> i32 {
    if !enabled {
        return -10;
    }
    array[0] = 0;
    0
}
/// `sub_552C90`: if flag nonzero result=cbc(0) (supplied), flag=new_v1; always
/// dword_5C4460=0. When flag0 original result undefined, model0.
pub fn sub_552c90(
    flag_5c4464: &mut u32,
    callback_result: i32,
    callback_ecx: u32,
    dword_5c4460: &mut u32,
) -> i32 {
    let result = if *flag_5c4464 != 0 {
        *flag_5c4464 = callback_ecx;
        callback_result
    } else {
        0
    };
    *dword_5c4460 = 0;
    result
}
/// `sub_431790`: calls GetModuleHandleA/ShellExecuteA and unconditionally returns1.
pub fn sub_431790() -> i32 {
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn string_predicates_and_flag_helpers_match_decompile() {
        assert_eq!(sub_47fcc0(b"ABC"), 1);
        assert_eq!(sub_47fcc0(b"A\x01"), 0);
        assert_eq!(sub_47fcc0(b""), 0);
        assert_eq!(sub_47fcc0(&[0]), 0);
        assert_eq!(sub_47fd70(b"Ab "), 1);
        assert_eq!(sub_47fd70(b"A1"), 0);
        assert_eq!(sub_47fd70(b""), 0);
        assert_eq!(sub_47fe70(b"123.4"), 1);
        assert_eq!(sub_47fe70(b"abc"), 0);
        assert_eq!(sub_47fe70(b""), 0);
        let mut f = 0xAAu8;
        assert_eq!(sub_49aef0(true, true, true, true, &mut f), 0);
        assert_eq!(f, 0xAA);
        assert_eq!(sub_49aef0(true, true, true, false, &mut f), 0);
        assert_eq!(f, 0xAB);
        f = 0;
        sub_49aef0(false, true, true, true, &mut f);
        assert_eq!(f, 0);
        let flag = [0x20u8, 0, 0x20];
        let typ = [22u32, 22, 25];
        assert!(sub_490430(true, -1, &[], &[]));
        assert!(!sub_490430(false, -1, &[], &[]));
        assert!(sub_490430(false, 0, &flag, &typ));
        assert!(!sub_490430(false, 2, &flag, &typ));
        assert!(!sub_490430(false, 1, &flag, &typ));
    }

    #[test]
    fn composed_guards_and_result_wrappers_match_decompile() {
        assert_eq!(sub_500eb0(0), 1.0);
        assert_eq!(sub_500eb0(-5), 1.0);
        assert!((sub_500eb0(384) - 0.15111838281154633).abs() < 1e-7);
        let mut g = 9f32;
        sub_4a3150(2.5, &mut g);
        assert_eq!(g, 3.5);
        assert_eq!(sub_5668fc(Some(123), 456, 789), 789);
        assert_eq!(sub_5668fc(None, 0, 789), 0);
        let table = [0u32, 1, 0];
        let mut slots = [None, Some(9), Some(8)];
        sub_575b40(1, &table, &mut slots);
        assert_eq!(slots[1], Some(2));
        sub_575b60(1, &table, &mut slots);
        assert_eq!(slots[1], Some(3));
        sub_575b40(2, &table, &mut slots);
        assert_eq!(slots[2], Some(8));
        assert!(sub_546a40(5, 0, 7, 100));
        assert!(!sub_546a40(5, 1000, 7, 100));
        assert_eq!(sub_5590c0(true, 11, 22), 11);
        assert_eq!(sub_5590c0(false, 11, 22), 22);
        let mut arr = [9u32, 8, 7];
        assert_eq!(sub_56631c(false, &mut arr), -10);
        assert_eq!(arr[0], 9);
        assert_eq!(sub_56631c(true, &mut arr), 0);
        assert_eq!(arr[0], 0);
        let (mut flag, mut g2) = (9u32, 9u32);
        assert_eq!(sub_552c90(&mut flag, 77, 111, &mut g2), 77);
        assert_eq!((flag, g2), (111, 0));
        let (mut flag, mut g2) = (0u32, 9u32);
        assert_eq!(sub_552c90(&mut flag, 77, 111, &mut g2), 0);
        assert_eq!((flag, g2), (0, 0));
        assert_eq!(sub_431790(), 1);
    }
}
