//! Hundred-and-forty-fifth small batch: 22 verified-callee wrappers/predicates/accessors.

/// `sub_488450`: if count-1 >= a2 return values[a2], else -1.
pub fn sub_488450(count: i32, values: &[i32], a2: i32) -> i32 {
    if count.wrapping_sub(1) >= a2 {
        values[a2 as usize]
    } else {
        -1
    }
}
/// `sub_489520`: if count via sub_487C50 nonzero return field98>>16, else -1.
pub fn sub_489520(nonzero: i32, field98: i32) -> i32 {
    if nonzero != 0 {
        field98 >> 16
    } else {
        -1
    }
}
/// `sub_489550`: if nonzero via sub_487C70 return field100>>16, else -1.
pub fn sub_489550(nonzero: i32, field100: i32) -> i32 {
    if nonzero != 0 {
        field100 >> 16
    } else {
        -1
    }
}
/// `sub_4DE8F0`: found object with field8!=0 and field19<=1 (unsigned).
pub fn sub_4de8f0(found: bool, field8: u32, field19: u32) -> bool {
    found && field8 != 0 && field19 <= 1
}
/// `sub_553C20`: a2==field4 ->1, otherwise return sub_553C30 result (supplied).
pub fn sub_553c20(field4: u32, a2: u32, fallback: i32) -> i32 {
    if a2 == field4 {
        1
    } else {
        fallback
    }
}
/// `sub_565E00`: sub_57C5F0 returns i64 v2; return high32(v2)+low32(v2) mod 2^32.
pub fn sub_565e00(v2: i64) -> i32 {
    ((v2 >> 32) as i32).wrapping_add(v2 as i32)
}
/// `sub_49DDF0`: after sub_51A080 yields v3; return v3*a1/480.
pub fn sub_49ddf0(v3: i32, a1: i32) -> i32 {
    v3.wrapping_mul(a1) / 480
}
/// `sub_49DE90`: return 480*a1/v3.
pub fn sub_49de90(v3: i32, a1: i32) -> i32 {
    480i32.wrapping_mul(a1) / v3
}
/// `sub_49DDA0`: return v3*a1/640.
pub fn sub_49dda0(v3: i32, a1: i32) -> i32 {
    v3.wrapping_mul(a1) / 640
}
/// `sub_49DE40`: return 640*a1/v3.
pub fn sub_49de40(v3: i32, a1: i32) -> i32 {
    640i32.wrapping_mul(a1) / v3
}
/// `sub_475A80`: found→field796=*a1(value); returns found (original pointer).
pub fn sub_475a80(found: bool, field796: &mut u32, value: u32) -> bool {
    if found {
        *field796 = value;
    }
    found
}
/// `sub_475B80`: found→byte888|=8; returns found.
pub fn sub_475b80(found: bool, byte888: &mut u8) -> bool {
    if found {
        *byte888 |= 8;
    }
    found
}
/// `sub_47FD20`: flag=sub_47FC70(a1); if flag then ASCII space/alnum predicate.
pub fn sub_47fd20(flag: bool, a1: u32) -> bool {
    flag && (a1 == 32 || (65..=90).contains(&a1) || (97..=122).contains(&a1))
}
/// `sub_497210`: result=sub_4EC990(); nonzero→7 else0.
pub fn sub_497210(result: i32) -> i32 {
    if result != 0 {
        7
    } else {
        0
    }
}
/// `sub_4A1180`: valid only a1==1 or3; writes *a2=1 if present, returns2 else0.
pub fn sub_4a1180(a1: u32, a2: Option<&mut u8>) -> i32 {
    if a1 == 0 || (a1 > 1 && a1 != 3) {
        return 0;
    }
    if let Some(p) = a2 {
        *p = 1;
    }
    2
}
/// `sub_4A1480`: clear 7C4BF4/7C4BEC; if flag nonzero 7C4BF4=3; tail side
/// effect sub_4E95F0 omitted; return0.
pub fn sub_4a1480(dword_825d6c: u32, dword_7c4bf4: &mut u32, dword_7c4bec: &mut u32) -> i32 {
    *dword_7c4bf4 = 0;
    *dword_7c4bec = 0;
    if dword_825d6c != 0 {
        *dword_7c4bf4 = 3;
    }
    0
}
/// `sub_4E8E00`: result=sub_49EA40(1); nonzero→dword_821554=1; return result.
pub fn sub_4e8e00(result: i32, dword_821554: &mut u32) -> i32 {
    if result != 0 {
        *dword_821554 = 1;
    }
    result
}
/// `sub_52ADF0`: zero count entries of dword_898AD4, clear dword_898B14,
/// return sub_52AF70() result (supplied).
pub fn sub_52adf0(
    count: usize,
    dword_898ad4: &mut [u32],
    dword_898b14: &mut u32,
    tail: i32,
) -> i32 {
    for i in 0..count {
        dword_898ad4[i] = 0;
    }
    *dword_898b14 = 0;
    tail
}
/// `sub_47F2E0`: length of NUL-terminated u16 array from sub_47F320 pointer.
pub fn sub_47f2e0(words: &[u16]) -> i32 {
    let mut i = 0;
    while words[i] != 0 {
        i += 1;
    }
    i as i32
}
/// `sub_489850`: sub_4884E0 found object→field5=a3, return1; else0.
pub fn sub_489850(found: bool, fields: &mut [u32; 6], a3: u32) -> i32 {
    if !found {
        return 0;
    }
    fields[5] = a3;
    1
}
/// `sub_4898D0`: same but writes field3.
pub fn sub_4898d0(found: bool, fields: &mut [u32; 6], a3: u32) -> i32 {
    if !found {
        return 0;
    }
    fields[3] = a3;
    1
}
/// `sub_53C630`: mode0→sub_53CF80 result; mode1→sub_53CFC0 result; else0.
pub fn sub_53c630(mode: u32, result0: i32, result1: i32) -> i32 {
    match mode {
        0 => result0,
        1 => result1,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_accessors_and_predicates_match_decompile() {
        let vals = [10, 20, 30];
        assert_eq!(sub_488450(3, &vals, 2), 30);
        assert_eq!(sub_488450(3, &vals, 3), -1);
        assert_eq!(sub_488450(0, &vals, 0), -1);
        assert_eq!(sub_489520(2, 0x0012_3456), 0x12);
        assert_eq!(sub_489520(0, 0x0012_3456), -1);
        assert_eq!(sub_489550(2, 0x0034_5678), 0x34);
        assert_eq!(sub_489550(0, 0x0034_5678), -1);
        assert!(sub_4de8f0(true, 5, 1));
        assert!(!sub_4de8f0(true, 0, 1));
        assert!(!sub_4de8f0(true, 5, 2));
        assert!(!sub_4de8f0(false, 5, 0));
        assert_eq!(sub_553c20(9, 9, -5), 1);
        assert_eq!(sub_553c20(9, 8, -5), -5);
        assert_eq!(sub_565e00(0x0000_0003_0000_0004), 7);
        assert_eq!(sub_565e00(0x0000_0002_FFFF_FFFE), 0);
        assert_eq!(sub_49ddf0(480, 2), 2);
        assert_eq!(sub_49ddf0(240, 3), 1);
        assert_eq!(sub_49de90(240, 2), 4);
        assert_eq!(sub_49dda0(640, 3), 3);
        assert_eq!(sub_49dda0(320, 2), 1);
        assert_eq!(sub_49de40(320, 2), 4);
        assert_eq!(sub_497210(3), 7);
        assert_eq!(sub_497210(0), 0);
    }

    #[test]
    fn gated_state_updates_and_dispatch_match_decompile() {
        let mut f = 0u32;
        assert!(sub_475a80(true, &mut f, 77));
        assert_eq!(f, 77);
        assert!(!sub_475a80(false, &mut f, 88));
        assert_eq!(f, 77);
        let mut b = 1u8;
        assert!(sub_475b80(true, &mut b));
        assert_eq!(b, 9);
        assert!(!sub_475b80(false, &mut b));
        assert_eq!(b, 9);
        assert!(sub_47fd20(true, b'Z' as u32));
        assert!(sub_47fd20(true, 32));
        assert!(!sub_47fd20(true, b'[' as u32));
        assert!(!sub_47fd20(false, b'Z' as u32));
        let (mut p1, mut p2) = (9u8, 9u8);
        assert_eq!(sub_4a1180(1, Some(&mut p1)), 2);
        assert_eq!(p1, 1);
        assert_eq!(sub_4a1180(3, Some(&mut p2)), 2);
        assert_eq!(p2, 1);
        assert_eq!(sub_4a1180(2, None), 0);
        assert_eq!(sub_4a1180(0, None), 0);
        assert_eq!(sub_4a1180(4, None), 0);
        let (mut bf4, mut bec) = (9u32, 9u32);
        assert_eq!(sub_4a1480(0, &mut bf4, &mut bec), 0);
        assert_eq!((bf4, bec), (0, 0));
        let (mut bf4, mut bec) = (9u32, 9u32);
        assert_eq!(sub_4a1480(1, &mut bf4, &mut bec), 0);
        assert_eq!((bf4, bec), (3, 0));
        let mut flag = 9u32;
        assert_eq!(sub_4e8e00(5, &mut flag), 5);
        assert_eq!(flag, 1);
        flag = 9;
        assert_eq!(sub_4e8e00(0, &mut flag), 0);
        assert_eq!(flag, 9);
        let mut arr = [1u32, 2, 3];
        let mut b14 = 9u32;
        assert_eq!(sub_52adf0(2, &mut arr, &mut b14, 7), 7);
        assert_eq!((arr, b14), ([0, 0, 3], 0));
        assert_eq!(sub_47f2e0(&[65, 66, 0]), 2);
        assert_eq!(sub_47f2e0(&[0]), 0);
        let mut fld = [9u32; 6];
        assert_eq!(sub_489850(false, &mut fld, 55), 0);
        assert_eq!(sub_489850(true, &mut fld, 55), 1);
        assert_eq!(fld[5], 55);
        assert_eq!(sub_4898d0(true, &mut fld, 66), 1);
        assert_eq!(fld[3], 66);
        assert_eq!(sub_53c630(0, 11, 22), 11);
        assert_eq!(sub_53c630(1, 11, 22), 22);
        assert_eq!(sub_53c630(2, 11, 22), 0);
    }
}
