//! Hundred-and-forty-sixth small batch: 19 verified-callee state wrappers and predicates.

/// `sub_48B270`: toggle = (dword_728B04==0); store it; pass to sub_4895E0
/// (recorded out_arg); return0.
pub fn sub_48b270(old_728b04: u32, dword_728b04: &mut u32, sub4895e0_arg: &mut u32) -> i32 {
    let v0 = u32::from(old_728b04 == 0);
    *dword_728b04 = v0;
    *sub4895e0_arg = v0;
    0
}
/// `sub_468620`: scan first `count` sub_4EC990 results; first nonzero→index else−1.
pub fn sub_468620(count: usize, results: &[bool]) -> i32 {
    for i in 0..count {
        if results[i] {
            return i as i32;
        }
    }
    -1
}
/// `sub_53D5D0`: for i<50 first sub_53D4F0(a1,i)==0→i; else−1.
pub fn sub_53d5d0(nonzero: &[bool; 50]) -> i32 {
    for i in 0..50 {
        if !nonzero[i] {
            return i as i32;
        }
    }
    -1
}
/// `sub_471FC0`: walk nodes from sub_471F70/sub_471F90, return first index with *p==a1.
pub fn sub_471fc0(nodes: &[u32], a1: u32) -> Option<usize> {
    nodes.iter().position(|&x| x == a1)
}
/// `sub_49EC60`: clear vKey,72B5D0, set72B5BC=−1; result=sub_505380();
/// if nonzero dword_5B846C=24; return result.
pub fn sub_49ec60(
    result: i32,
    vkey: &mut u32,
    dword_72b5d0: &mut u32,
    dword_72b5bc: &mut i32,
    dword_5b846c: &mut u32,
) -> i32 {
    *vkey = 0;
    *dword_72b5d0 = 0;
    *dword_72b5bc = -1;
    if result != 0 {
        *dword_5b846c = 24;
    }
    result
}
/// `sub_459EB0`: if flag nonzero clear it and return tail result; else original
/// return undefined, model0.
pub fn sub_459eb0(flag: &mut u32, tail_result: i32) -> i32 {
    if *flag != 0 {
        *flag = 0;
        tail_result
    } else {
        0
    }
}
/// `sub_43DEA0`: if sub_43DE60(a2) nonzero store a2 to slots[a1], return a2; else0.
pub fn sub_43dea0(found: bool, a1: usize, a2: i32, slots: &mut [u32]) -> i32 {
    if found {
        slots[a1] = a2 as u32;
        a2
    } else {
        0
    }
}
/// `sub_484B80`: clear four globals and call sub_484B70 (record called).
pub fn sub_484b80(
    dword_726bf4: &mut u32,
    dword_726c18: &mut u32,
    byte_726c10: &mut u8,
    dword_726c14: &mut u32,
    sub484b70_called: &mut bool,
) {
    *dword_726bf4 = 0;
    *dword_726c18 = 0;
    *byte_726c10 = 0;
    *dword_726c14 = 0;
    *sub484b70_called = true;
}
/// `sub_4AA110`: after sub_4A9FD0 yields start, fill word[i]=40*i+450 for start..11.
pub fn sub_4aa110(start: usize, word_5b926e: &mut [u16; 11]) {
    for i in start..11 {
        word_5b926e[i] = (40 * i + 450) as u16;
    }
}
/// `sub_4C1890`: if flag nonzero call sub_46E9D0(index,slots); clear flag; return result.
pub fn sub_4c1890(flag: &mut u32, index: i32, slots: &mut [u32]) -> i32 {
    let result = if *flag != 0 {
        super::retail_state_ops117::sub_46e9d0(index, slots)
    } else {
        0
    };
    *flag = 0;
    result
}
/// `sub_4C1850`: same but also clears 741D58/741D5C.
pub fn sub_4c1850(
    flag: &mut u32,
    index: i32,
    slots: &mut [u32],
    dword_741d58: &mut u32,
    dword_741d5c: &mut u32,
) -> i32 {
    let result = if *flag != 0 {
        super::retail_state_ops117::sub_46e9d0(index, slots)
    } else {
        0
    };
    *dword_741d58 = 0;
    *dword_741d5c = 0;
    *flag = 0;
    result
}
/// `sub_475AF0`: sub_475A70 found→field896=a1 and return a1; else0.
pub fn sub_475af0(found: bool, field896: &mut i32, a1: i32) -> i32 {
    if found {
        *field896 = a1;
        a1
    } else {
        0
    }
}
/// `sub_475B50`: found→field888=a1 and return a1; else0.
pub fn sub_475b50(found: bool, field888: &mut i32, a1: i32) -> i32 {
    if found {
        *field888 = a1;
        a1
    } else {
        0
    }
}
/// `sub_475B20`: found→byte953=a1 and return low-byte a1; else0.
pub fn sub_475b20(found: bool, byte953: &mut u8, a1: u8) -> u8 {
    if found {
        *byte953 = a1;
        a1
    } else {
        0
    }
}
/// `sub_488390`: scan count entries from sub_487C50, compare sub_488490 values with a2;
/// first match index else−1.
pub fn sub_488390(count: i32, values: &[i32], a2: i32) -> i32 {
    let mut v6 = 0;
    while v6 < count {
        if values[v6 as usize] == a2 {
            return v6;
        }
        v6 += 1;
    }
    -1
}
/// `sub_489580`: bounds checks via sub_487C50/sub_487C70; valid → word100=a2,
/// word102=a3, call sub_48A830 (recorded), return1; else0.
pub fn sub_489580(
    count1: i32,
    count2: i32,
    a2: i32,
    a3: i32,
    word100: &mut u16,
    word102: &mut u16,
    sub48a830_called: &mut bool,
) -> i32 {
    if count1 - 1 < a2 {
        return 0;
    }
    if count2 - 1 < a3 {
        return 0;
    }
    *word100 = a2 as i16 as u16;
    *word102 = a3 as i16 as u16;
    *sub48a830_called = true;
    1
}
/// `sub_54BE00`: v1 from sub_54BDA0; 0→0; v1<=1→(bswap(d2)>>16)+4;
/// v1==2→bswap(d12); else0.
pub fn sub_54be00(v1: u32, d2: u32, d12: u32) -> u32 {
    if v1 == 0 {
        0
    } else if v1 <= 1 {
        (d2.swap_bytes() >> 16).wrapping_add(4)
    } else if v1 == 2 {
        d12.swap_bytes()
    } else {
        0
    }
}
/// `sub_54C190`: v1 from sub_54BDA0; 0→0; v1<=1→bswap(d4)>>16; v1==2→bswap(d8); else0.
pub fn sub_54c190(v1: u32, d4: u32, d8: u32) -> u32 {
    if v1 == 0 {
        0
    } else if v1 <= 1 {
        d4.swap_bytes() >> 16
    } else if v1 == 2 {
        d8.swap_bytes()
    } else {
        0
    }
}
/// `sub_41E570`: v4=B.x−A.x, v3=B.z−A.z (records stride84 at offsets0,8);
/// returns sub_547250(v4,v3) (atan2(v4,v3)*scale).
pub fn sub_41e570(ax: f32, az: f32, bx: f32, bz: f32) -> f64 {
    let v4 = bx - ax;
    let v3 = bz - az;
    super::retail_state_ops104::sub_547250(v4, v3)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scan_selection_and_byte_accessors_match_decompile() {
        let (mut d, mut arg) = (0u32, 0u32);
        assert_eq!(sub_48b270(0, &mut d, &mut arg), 0);
        assert_eq!((d, arg), (1, 1));
        assert_eq!(sub_48b270(1, &mut d, &mut arg), 0);
        assert_eq!((d, arg), (0, 0));
        assert_eq!(sub_468620(3, &[false, true, true]), 1);
        assert_eq!(sub_468620(3, &[false, false, false]), -1);
        let mut nz = [true; 50];
        nz[17] = false;
        assert_eq!(sub_53d5d0(&nz), 17);
        let all = [true; 50];
        assert_eq!(sub_53d5d0(&all), -1);
        assert_eq!(sub_471fc0(&[5, 7, 9], 7), Some(1));
        assert_eq!(sub_471fc0(&[5, 7, 9], 8), None);
        let mut slots = [0u32; 3];
        assert_eq!(sub_43dea0(true, 1, 77, &mut slots), 77);
        assert_eq!(slots[1], 77);
        assert_eq!(sub_43dea0(false, 1, 88, &mut slots), 0);
        assert_eq!(slots[1], 77);
        let mut words = [9u16; 11];
        sub_4aa110(2, &mut words);
        assert_eq!(&words[..4], &[9, 9, 530, 570]);
        assert_eq!(words[10], 850);
        assert_eq!(sub_488390(3, &[5, 7, 9], 7), 1);
        assert_eq!(sub_488390(3, &[5, 7, 9], 8), -1);
        let (mut w100, mut w102) = (9u16, 9u16);
        let mut called = false;
        assert_eq!(sub_489580(3, 3, 2, 1, &mut w100, &mut w102, &mut called), 1);
        assert_eq!((w100, w102, called), (2, 1, true));
        called = false;
        assert_eq!(sub_489580(3, 3, 3, 1, &mut w100, &mut w102, &mut called), 0);
        assert!(!called);
        assert_eq!(sub_54be00(0, 0x11223344, 0x55667788), 0);
        assert_eq!(sub_54be00(1, 0x11223344, 0), 0x4437);
        assert_eq!(sub_54be00(2, 0, 0x11223344), 0x44332211);
        assert_eq!(sub_54c190(1, 0x11223344, 0), 0x4433);
        assert_eq!(sub_54c190(2, 0, 0x11223344), 0x44332211);
        assert_eq!(sub_54c190(3, 0, 0), 0);
    }

    #[test]
    fn state_resets_callback_chain_and_angle_wrapper_match_decompile() {
        let (mut key, mut d0, mut dm1, mut d24) = (9u32, 9u32, 9i32, 9u32);
        assert_eq!(sub_49ec60(5, &mut key, &mut d0, &mut dm1, &mut d24), 5);
        assert_eq!((key, d0, dm1, d24), (0, 0, -1, 24));
        let (mut key, mut d0, mut dm1, mut d24) = (9u32, 9u32, 9i32, 9u32);
        assert_eq!(sub_49ec60(0, &mut key, &mut d0, &mut dm1, &mut d24), 0);
        assert_eq!((key, d0, dm1, d24), (0, 0, -1, 9));
        let mut flag = 1u32;
        assert_eq!(sub_459eb0(&mut flag, 33), 33);
        assert_eq!(flag, 0);
        let mut flag = 0u32;
        assert_eq!(sub_459eb0(&mut flag, 33), 0);
        let (mut f4, mut f18, mut b10, mut f14, mut called) = (9u32, 9u32, 9u8, 9u32, false);
        sub_484b80(&mut f4, &mut f18, &mut b10, &mut f14, &mut called);
        assert_eq!((f4, f18, b10, f14, called), (0, 0, 0, 0, true));
        let mut f54 = 1u32;
        let mut slots = [9u32; 120];
        assert_eq!(sub_4c1890(&mut f54, 2, &mut slots), 34);
        assert_eq!((f54, slots[68]), (0, 0));
        let mut f54 = 0u32;
        let mut slots = [9u32; 120];
        assert_eq!(sub_4c1890(&mut f54, 2, &mut slots), 0);
        assert_eq!(slots[68], 9);
        let (mut f54, mut s58, mut s5c) = (1u32, 9u32, 9u32);
        let mut slots = [9u32; 120];
        assert_eq!(sub_4c1850(&mut f54, 2, &mut slots, &mut s58, &mut s5c), 34);
        assert_eq!((f54, s58, s5c, slots[68]), (0, 0, 0, 0));
        let (mut f896, mut f888) = (9i32, 9i32);
        assert_eq!(sub_475af0(true, &mut f896, 77), 77);
        assert_eq!(f896, 77);
        assert_eq!(sub_475af0(false, &mut f896, 88), 0);
        assert_eq!(f896, 77);
        assert_eq!(sub_475b50(true, &mut f888, 66), 66);
        assert_eq!(f888, 66);
        let mut b953 = 9u8;
        assert_eq!(sub_475b20(true, &mut b953, 42), 42);
        assert_eq!(b953, 42);
        assert_eq!(sub_475b20(false, &mut b953, 43), 0);
        assert_eq!(b953, 42);
        let got = sub_41e570(0.0, 0.0, 1.0, 1.0);
        assert!((got - 0.12500001170879804).abs() < 1e-9);
        let got = sub_41e570(0.0, 0.0, 0.0, -1.0);
        assert!((got - 0.5000000468351922).abs() < 1e-9);
    }
}
