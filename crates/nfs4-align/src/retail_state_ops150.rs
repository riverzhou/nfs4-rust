//! Hundred-and-fiftieth small batch: 11 dump-constant, weighted-select and state wrappers.

/// `sub_4704A0`: v=trunc(f64(float sub_4BC7E0)*127.0); enabled(dword729284!=0)
/// → dword5AEBFC=v else dword7C3D00=v.
pub fn sub_4704a0(enabled: bool, v3: f32, dword_5aebfc: &mut i32, dword_7c3d00: &mut i32) {
    let v = (f64::from(v3) * 127.0) as i32;
    if enabled {
        *dword_5aebfc = v;
    } else {
        *dword_7c3d00 = v;
    }
}
/// `sub_470500`: same with output dword5AEC00 / dword7C3D04.
pub fn sub_470500(enabled: bool, v3: f32, dword_5aec00: &mut i32, dword_7c3d04: &mut i32) {
    let v = (f64::from(v3) * 127.0) as i32;
    if enabled {
        *dword_5aec00 = v;
    } else {
        *dword_7c3d04 = v;
    }
}
/// `sub_4B0E40`: pred=sub_4B0E10; if pred: word12=388; word14=416 if flag&0x20 else45.
/// Returns original a1 pointer.
pub fn sub_4b0e40(a1: u32, pred: bool, flag_0x20: bool, word12: &mut u16, word14: &mut u16) -> u32 {
    if pred {
        *word12 = 388;
        *word14 = if flag_0x20 { 416 } else { 45 };
    }
    a1
}
/// `sub_4132E0`: sub_41D590 nonzero; a1!=0→true; else global nonzero→global<=2.
pub fn sub_4132e0(pred: bool, a1: i32, dword_7c3c10: u32) -> bool {
    if pred {
        if a1 != 0 {
            return true;
        }
        if dword_7c3c10 != 0 {
            return dword_7c3c10 <= 2;
        }
    }
    false
}
/// `sub_4F3C90`: next=(a1+1)%count; v4=x[next]−x[a1], v6=z[next]−z[a1];
/// calls sub_547250(v4,v6) (return ignored); returns trunc(v4*1024.0 double).
pub fn sub_4f3c90(a1: usize, count: usize, x: &[f32], z: &[f32]) -> i32 {
    let mut v1 = a1 + 1;
    if v1 >= count {
        v1 -= count;
    }
    let v4 = x[v1] - x[a1];
    let v6 = z[v1] - z[a1];
    // The x87 code multiplies the atan2(turns) return by dbl_59A485 (1024.0)
    // and converts it with `fistp` (round to nearest).  Round 591 dump check:
    // 8/8 racers of pairfinal (nodes 1065..1086) match round(turns*1024).
    let turns = super::retail_state_ops104::sub_547250(v4, v6);
    (turns * 1024.0).round_ties_even() as i32
}
/// `sub_56DEC0`: result[0..4]=0; result6=field24, result5=a4,
/// result4=a2 if nonzero else nullsub7 address (supplied). Returns result pointer (in-place).
pub fn sub_56dec0(result: &mut [u32; 7], a2: u32, a3_field24: u32, a4: u32, nullsub7_addr: u32) {
    result[0] = 0;
    result[1] = 0;
    result[2] = 0;
    result[3] = 0;
    result[6] = a3_field24;
    result[5] = a4;
    result[4] = if a2 != 0 { a2 } else { nullsub7_addr };
}
/// `sub_518C70`: a1==0→0; a1>1→1 if a1==3 else0; a1==1→if pred then set
/// *a2=0 and return2, else1.
pub fn sub_518c70(a1: u32, pred: bool, a2: Option<&mut u8>) -> i32 {
    if a1 == 0 {
        return 0;
    }
    if a1 > 1 {
        if a1 == 3 {
            return 1;
        }
        return 0;
    }
    if pred {
        if let Some(p) = a2 {
            *p = 0;
        }
        2
    } else {
        1
    }
}
/// `sub_4C2CC0`: weighted round-robin over row bytes from start%a2, then increment
/// chosen byte and return index. v5 is the descending threshold in the original loop.
pub fn sub_4c2cc0(start: i32, a2: i32, row: &mut [u8]) -> i32 {
    let mut v4 = start % a2;
    let mut v5 = 0u8;
    let v6 = v4;
    while row[v4 as usize] > v5 {
        v4 = (v4 + 1) % a2;
        if v4 == v6 {
            v5 += 1;
        }
    }
    row[v4 as usize] += 1;
    v4
}
/// `sub_569810`: Handle=CreateEventA result; null→++dword5C6CE8 and return it;
/// else return handle handle.
pub fn sub_569810(handle: u32, dword_5c6ce8: &mut u32) -> u32 {
    if handle == 0 {
        *dword_5c6ce8 += 1;
        *dword_5c6ce8
    } else {
        handle
    }
}
/// `sub_56977C`: callback returns index v0; if 0<v0<dword5C6CE4 clear
/// dword5C6CE0[v0]=0; callback side effects omitted.
pub fn sub_56977c(index: i32, dword_5c6ce4: i32, dword_5c6ce0: &mut [u32]) {
    if index > 0 && index < dword_5c6ce4 {
        dword_5c6ce0[index as usize] = 0;
    }
}
/// `sub_55CDE0`: GetKeyboardType(0)!=7→0; type1 outside3329..3332→0;
/// else set dword5C4358 pointer (constant supplied) and return1.
pub fn sub_55cde0(type0: i32, type1: i32, dword_5c4358: &mut u32, struct_addr: u32) -> i32 {
    if type0 != 7 {
        return 0;
    }
    if !(3329..=3332).contains(&type1) {
        return 0;
    }
    *dword_5c4358 = struct_addr;
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scaled_state_and_small_predicates_match_decompile() {
        let (mut a, mut b) = (9i32, 9i32);
        sub_4704a0(true, 2.5, &mut a, &mut b);
        assert_eq!((a, b), (317, 9));
        sub_4704a0(false, 2.5, &mut a, &mut b);
        assert_eq!((a, b), (317, 317));
        let (mut a, mut b) = (9i32, 9i32);
        sub_470500(true, 1.0, &mut a, &mut b);
        assert_eq!((a, b), (127, 9));
        sub_470500(false, 1.0, &mut a, &mut b);
        assert_eq!((a, b), (127, 127));
        let (mut w12, mut w14) = (9u16, 9u16);
        assert_eq!(sub_4b0e40(123, true, true, &mut w12, &mut w14), 123);
        assert_eq!((w12, w14), (388, 416));
        assert_eq!(sub_4b0e40(123, true, false, &mut w12, &mut w14), 123);
        assert_eq!((w12, w14), (388, 45));
        let (mut w12, mut w14) = (9u16, 9u16);
        assert_eq!(sub_4b0e40(123, false, true, &mut w12, &mut w14), 123);
        assert_eq!((w12, w14), (9, 9));
        assert!(sub_4132e0(true, 1, 0));
        assert!(sub_4132e0(true, 0, 2));
        assert!(!sub_4132e0(true, 0, 3));
        assert!(!sub_4132e0(true, 0, 0));
        assert!(!sub_4132e0(false, 1, 0));
        assert_eq!(sub_4f3c90(0, 3, &[0.0, 10.0, 10.0], &[0.0, 1.0, 0.0]), 240);
        assert_eq!(sub_4f3c90(2, 3, &[0.0, 10.0, 10.0], &[0.0, 1.0, 0.0]), -256);
    }

    #[test]
    fn weighted_selector_and_callback_state_match_decompile() {
        let mut r = [1u32, 2, 3, 4, 5, 6, 7];
        sub_56dec0(&mut r, 77, 88, 99, 123);
        assert_eq!(r, [0, 0, 0, 0, 77, 99, 88]);
        let mut r = [9u32; 7];
        sub_56dec0(&mut r, 0, 88, 99, 123);
        assert_eq!(r, [0, 0, 0, 0, 123, 99, 88]);
        let mut b = 9u8;
        assert_eq!(sub_518c70(1, true, Some(&mut b)), 2);
        assert_eq!(b, 0);
        b = 9;
        assert_eq!(sub_518c70(1, false, Some(&mut b)), 1);
        assert_eq!(b, 9);
        assert_eq!(sub_518c70(3, true, None), 1);
        assert_eq!(sub_518c70(0, true, None), 0);
        assert_eq!(sub_518c70(2, true, None), 0);
        assert_eq!(sub_518c70(4, true, None), 0);
        let mut row = [0u8, 2, 0];
        assert_eq!(sub_4c2cc0(1, 3, &mut row), 2);
        assert_eq!(row, [0, 2, 1]);
        let mut row = [1u8, 1, 1];
        assert_eq!(sub_4c2cc0(0, 3, &mut row), 0);
        assert_eq!(row, [2, 1, 1]);
        let mut ctr = 9u32;
        assert_eq!(sub_569810(0, &mut ctr), 10);
        assert_eq!(ctr, 10);
        assert_eq!(sub_569810(55, &mut ctr), 55);
        assert_eq!(ctr, 10);
        let mut arr = [9u32, 9, 9, 9];
        sub_56977c(2, 4, &mut arr);
        assert_eq!(arr, [9, 9, 0, 9]);
        let mut arr = [9u32; 4];
        sub_56977c(0, 4, &mut arr);
        sub_56977c(4, 4, &mut arr);
        assert_eq!(arr, [9; 4]);
        let mut ptr = 9u32;
        assert_eq!(sub_55cde0(7, 3330, &mut ptr, 0x5C5D2C), 1);
        assert_eq!(ptr, 0x5C5D2C);
        assert_eq!(sub_55cde0(6, 3330, &mut ptr, 0x11223344), 0);
        assert_eq!(ptr, 0x5C5D2C);
        assert_eq!(sub_55cde0(7, 3333, &mut ptr, 0x11223344), 0);
        assert_eq!(ptr, 0x5C5D2C);
    }
}
