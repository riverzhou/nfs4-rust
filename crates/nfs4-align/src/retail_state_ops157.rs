//! Hundred-and-fifty-seventh small batch: 7 capacity, optional-release and constructor wrappers.

/// `sub_49E800`: diskfree_result!=0→false; else true if u32 checked product
/// v5*v3 overflows, else v4*(v5*v3) overflows, else product>=a1.
pub fn sub_49e800(a1: u32, diskfree_result: i32, v3: u32, v4: u32, v5: u32) -> bool {
    if diskfree_result != 0 {
        return false;
    }
    let Some(first) = v5.checked_mul(v3) else {
        return true;
    };
    let Some(total) = v4.checked_mul(first) else {
        return true;
    };
    total >= a1
}
/// `sub_4010B0`: if slot nonzero: freed_result=nfree(0); slot=new_v1; return
/// freed_result. Else original return undefined, model0.
pub fn sub_4010b0(slot: &mut u32, freed_result: i32, new_v1: u32) -> i32 {
    if *slot != 0 {
        *slot = new_v1;
        freed_result
    } else {
        0
    }
}
/// `sub_4C6700`: if input result!=0 → free two plib blocks, dword7C3C00=v2,
/// return second_free_result (parameterized). Else return input unchanged.
pub fn sub_4c6700(
    result: i32,
    second_free_result: i32,
    v2: u32,
    dword_7c3c00: &mut u32,
    _a2: u32,
) -> i32 {
    if result != 0 {
        *dword_7c3c00 = v2;
        second_free_result
    } else {
        result
    }
}
/// `sub_504B70`: proc_ptr=sub_5668FC(...); nonzero→result(12,0) (supplied), else0.
pub fn sub_504b70(proc_ptr: u32, call_result: u32) -> u32 {
    if proc_ptr != 0 {
        call_result
    } else {
        0
    }
}
/// `sub_55A31D`: __ExcString constructor returns same object pointer, sets
/// field100 (offset +100) to vtable off_5AB9F4 supplied.
pub fn sub_55a31d(a1: u32, field100: &mut u32, vtable: u32) -> u32 {
    *field100 = vtable;
    a1
}
/// `sub_45E560`: result=plib_malloc(a2,0,a1); dword6816E8=edx side value v3;
/// returns result.
pub fn sub_45e560(result: u32, v3: u32, dword_6816e8: &mut u32) -> u32 {
    *dword_6816e8 = v3;
    result
}
/// `sub_4C0410`: if gate(dword741CC4!=-1): inner calls with (result,v1) set
/// dword_741D64/741D6C/741D60=v1, return result; else original result undefined,
/// model0.
pub fn sub_4c0410(
    gate: bool,
    result: i32,
    v1: u32,
    dword_741d64: &mut u32,
    dword_741d6c: &mut u32,
    dword_741d60: &mut u32,
) -> i32 {
    if gate {
        *dword_741d64 = v1;
        *dword_741d6c = v1;
        *dword_741d60 = v1;
        result
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capacity_and_constructor_wrappers_match_decompile() {
        assert!(!sub_49e800(100, 1, 2, 3, 4));
        assert!(sub_49e800(24, 0, 3, 2, 4));
        assert!(!sub_49e800(25, 0, 3, 2, 4));
        assert!(sub_49e800(u32::MAX, 0, 0x1_0000, 0x1_0000, 1));
        assert!(!sub_49e800(1, 0, 0x1_0000, 0x1_0000, 0));
        let mut slot = 9u32;
        assert_eq!(sub_4010b0(&mut slot, 77, 3), 77);
        assert_eq!(slot, 3);
        let mut slot = 0u32;
        assert_eq!(sub_4010b0(&mut slot, 77, 3), 0);
        assert_eq!(slot, 0);
        let mut g = 9u32;
        assert_eq!(sub_4c6700(1, 55, 77, &mut g, 5), 55);
        assert_eq!(g, 77);
        let mut g = 9u32;
        assert_eq!(sub_4c6700(0, 55, 77, &mut g, 5), 0);
        assert_eq!(g, 9);
        assert_eq!(sub_504b70(0, 88), 0);
        assert_eq!(sub_504b70(7, 88), 88);
        let mut f = 0u32;
        assert_eq!(sub_55a31d(123, &mut f, 0x5AB9F4), 123);
        assert_eq!(f, 0x5AB9F4);
        let mut g = 0u32;
        assert_eq!(sub_45e560(456, 77, &mut g), 456);
        assert_eq!(g, 77);
        let (mut a, mut b, mut c) = (0u32, 0u32, 0u32);
        assert_eq!(sub_4c0410(true, 333, 77, &mut a, &mut b, &mut c), 333);
        assert_eq!((a, b, c), (77, 77, 77));
        let (mut a, mut b, mut c) = (9u32, 9, 9);
        assert_eq!(sub_4c0410(false, 333, 77, &mut a, &mut b, &mut c), 0);
        assert_eq!((a, b, c), (9, 9, 9));
    }
}
