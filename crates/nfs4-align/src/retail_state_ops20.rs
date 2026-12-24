//! Twentieth small batch: table searches, bit state, rotation and tiny math.

pub fn sub_488c00(field12: u32, byte11: u8, ptr16: i32) -> i32 {
    let mut v2 = (field12 >> 16) as i32;
    if byte11 & 2 == 0 {
        v2 += ptr16 - 1;
    }
    v2
}
/// `sub_4895E0`: returns field8&0x10000000, clears bit4, sets it when a2==0.
pub fn sub_4895e0(field8: u32, byte11: &mut u8, a2: u32) -> u32 {
    let v3 = field8 & 0x1000_0000;
    *byte11 &= !0x10;
    if a2 == 0 {
        *byte11 |= 0x10;
    }
    v3
}
/// `sub_4974A0`: dword5B82F4=a[0], dword5B82F8=a[1]; return a[1].
pub fn sub_4974a0(a0: u32, a1: u32, g82f4: &mut u32, g82f8: &mut u32) -> u32 {
    *g82f4 = a0;
    *g82f8 = a1;
    a1
}
/// `sub_4AB280`: word102=0; if flag!=9 word100=1.
pub fn sub_4ab280(flag: u32, word100: &mut u16, word102: &mut u16) {
    *word102 = 0;
    if flag != 9 {
        *word100 = 1;
    }
}
/// `sub_4B67A0`: return 0/2/6/5 based on field checks.
pub fn sub_4b67a0(
    field100: u32,
    word200: u16,
    d7c4d04: u32,
    byte260: u8,
    byte259: u8,
    byte208: u8,
) -> i32 {
    if field100 != 0 || (word200 == 8 && d7c4d04 == 0) {
        return 0;
    }
    if byte260 != 0 || byte259 != 0 {
        return 2;
    }
    if byte208 != 0 {
        return 6;
    }
    5
}
/// `sub_4BC7E0`: word94==2 ? a(4*a2+112) : a(112).
pub fn sub_4bc7e0(word94: u16, a2: u32, field112: f32, indexed: f32) -> f32 {
    if word94 == 2 {
        let _ = a2;
        indexed
    } else {
        field112
    }
}
/// `sub_4C65E0`: (count-1>a1?a1:count-2) element stride18.
pub fn sub_4c65e0(a1: u32, count: u32, base: usize) -> usize {
    let v1 = if count.wrapping_sub(1) > a1 {
        a1
    } else {
        count.wrapping_sub(2)
    };
    base + 18 * v1 as usize
}
/// `sub_4E9C30`: rotate (a1,a2) by a3*6.2831853 double, f32 outputs.
pub fn sub_4e9c30(a1: f32, a2: f32, a3: f32, a4: &mut f32, a5: &mut f32) {
    let two_pi_59a15b = f64::from_bits(0x4019_21fb_53c8_d4f1);
    let ang = f64::from(a3) * two_pi_59a15b;
    let s = ang.sin();
    let c = ang.cos();
    *a4 = (c * f64::from(a1) - s * f64::from(a2)) as f32;
    *a5 = (s * f64::from(a1) + c * f64::from(a2)) as f32;
}
/// `sub_4EBB00`: find i in stride28 table (terminator table[28*i+4]==0) with field==a1.
pub fn sub_4ebb00(a1: u32, table: &[u32]) -> i32 {
    let mut i = 0usize;
    while table[28 * i + 4] != 0 {
        if table[28 * i] == a1 {
            return i as i32;
        }
        i += 1;
    }
    -1
}
/// `sub_4F2830`: find i<count in stride11 table equal a1; else -1.
pub fn sub_4f2830(a1: u32, count: usize, table: &[u32]) -> i32 {
    for i in 0..count {
        if table[11 * i] == a1 {
            return i as i32;
        }
    }
    -1
}
/// `sub_4FBBA0`: check words[1..=8] for a1, return index or -1.
pub fn sub_4fbba0(a1: u16, words: &[u16]) -> i32 {
    for i in 0..8 {
        if words[i + 1] == a1 {
            return i as i32;
        }
    }
    -1
}
/// `sub_4F3350`: all listed handles/pointers non-null.
pub fn sub_4f3350(h_lib: bool, ptrs: [bool; 5], last: bool) -> bool {
    h_lib && ptrs.iter().all(|&p| p) && last
}
/// `sub_5060D0`: toggle word_8288C4 0<->1; dword_8288C0=1; return old==0.
pub fn sub_5060d0(word: &mut u16, dword: &mut u32) -> bool {
    let result = *word == 0;
    *word = u16::from(*word == 0);
    *dword = 1;
    result
}
/// `sub_5105D0`: (a1[8]+a1[2])/(a1[9]+a1[3]) if denominator>=1 else0.
pub fn sub_5105d0(a1: &[i32; 10]) -> i32 {
    let v2 = a1[9] + a1[3];
    if v2 >= 1 {
        (a1[8] + a1[2]) / v2
    } else {
        0
    }
}
/// `sub_5217F0`: max-update byte global; return result.
pub fn sub_5217f0(global: &mut u8, a1: u8) -> u8 {
    let mut result = *global;
    if result < a1 {
        result = a1;
    }
    *global = result;
    result
}
/// `sub_524620`: a1[0]*w6 + a1[1]*w7 + a1[2]*w8 in f32.
pub fn sub_524620(a0: f32, a1: f32, a2: f32, w6: f32, w7: f32, w8: f32) -> f32 {
    a2 * w8 + (a1 * w7 + a0 * w6)
}
/// `sub_526D90`: table[20*a1]=0; return 80*a1.
pub fn sub_526d90(table: &mut [u32], a1: usize) -> usize {
    let result = 20 * a1;
    table[result] = 0;
    result * 4
}
/// `sub_52A400`: for i<10 clear [58*i] of dword table and [232*i] of byte table.
pub fn sub_52a400(dwords: &mut [u32; 580], bytes: &mut [u8; 2320]) {
    for i in 0..10 {
        dwords[58 * i] = 0;
        bytes[232 * i] = 0;
    }
}
/// `sub_52C680`: 2→0, 4→1, else2.
pub fn sub_52c680(a1: u32) -> i32 {
    if a1 == 2 {
        0
    } else if a1 == 4 {
        1
    } else {
        2
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_tables_and_pointer_checks_match_decompile() {
        assert_eq!(sub_488c00(0x20000, 2, 999), 2);
        assert_eq!(sub_488c00(0x20000, 0, 10), 11);
        let mut b = 0xFFu8;
        assert_eq!(sub_4895e0(0x1000_0000, &mut b, 1), 0x1000_0000);
        assert_eq!(b, 0xEF);
        let mut b = 0u8;
        assert_eq!(sub_4895e0(0, &mut b, 0), 0);
        assert_eq!(b, 0x10);
        let (mut g4, mut g8) = (0u32, 0u32);
        assert_eq!(sub_4974a0(11, 22, &mut g4, &mut g8), 22);
        assert_eq!((g4, g8), (11, 22));
        let (mut w100, mut w102) = (0u16, 9u16);
        sub_4ab280(9, &mut w100, &mut w102);
        assert_eq!((w100, w102), (0, 0));
        let (mut w100, mut w102) = (0u16, 9u16);
        sub_4ab280(3, &mut w100, &mut w102);
        assert_eq!((w100, w102), (1, 0));
        assert_eq!(sub_4b67a0(1, 0, 0, 0, 0, 0), 0);
        assert_eq!(sub_4b67a0(0, 8, 0, 0, 0, 0), 0);
        assert_eq!(sub_4b67a0(0, 0, 0, 1, 0, 0), 2);
        assert_eq!(sub_4b67a0(0, 0, 0, 0, 1, 0), 2);
        assert_eq!(sub_4b67a0(0, 0, 0, 0, 0, 1), 6);
        assert_eq!(sub_4b67a0(0, 0, 0, 0, 0, 0), 5);
        assert_eq!(sub_4bc7e0(2, 3, 1.0, 2.5), 2.5);
        assert_eq!(sub_4bc7e0(1, 3, 1.0, 2.5), 1.0);
        assert_eq!(sub_4c65e0(0, 5, 1000), 1000);
        assert_eq!(sub_4c65e0(4, 5, 1000), 1000 + 18 * 3);
        let (mut px, mut py) = (0.0f32, 0.0f32);
        sub_4e9c30(1.0, 0.0, 0.0, &mut px, &mut py);
        assert!((px - 1.0).abs() < 1e-6 && py.abs() < 1e-6);
        sub_4e9c30(0.0, 1.0, 0.25, &mut px, &mut py);
        assert!((px + 1.0).abs() < 1e-5 && py.abs() < 1e-5);
        let mut t = vec![0u32; 28 * 3];
        t[4] = 1;
        t[28 + 4] = 1;
        t[28] = 77;
        t[56 + 4] = 0;
        assert_eq!(sub_4ebb00(77, &t), 1);
        assert_eq!(sub_4ebb00(78, &t), -1);
        let mut t11 = vec![0u32; 11 * 4];
        t11[22] = 55;
        assert_eq!(sub_4f2830(55, 4, &t11), 2);
        assert_eq!(sub_4f2830(66, 4, &t11), -1);
        let mut words = [0u16; 10];
        words[3] = 0x1234;
        assert_eq!(sub_4fbba0(0x1234, &words), 2);
        assert_eq!(sub_4fbba0(0x9999, &words), -1);
        assert!(sub_4f3350(true, [true; 5], true));
        assert!(!sub_4f3350(true, [true, false, true, true, true], true));
    }

    #[test]
    fn toggle_ratio_max_dot_index_and_bulk_clear_match_decompile() {
        let mut w = 0u16;
        let mut d = 0u32;
        assert!(sub_5060d0(&mut w, &mut d));
        assert_eq!((w, d), (1, 1));
        assert!(!sub_5060d0(&mut w, &mut d));
        assert_eq!(w, 0);
        let mut a = [0i32; 10];
        a[9] = 2;
        a[3] = 2;
        a[8] = 5;
        a[2] = 3;
        assert_eq!(sub_5105d0(&a), 2);
        a[9] = 0;
        a[3] = 0;
        assert_eq!(sub_5105d0(&a), 0);
        let mut b = 100u8;
        assert_eq!(sub_5217f0(&mut b, 50), 100);
        assert_eq!(b, 100);
        assert_eq!(sub_5217f0(&mut b, 200), 200);
        assert_eq!(b, 200);
        assert_eq!(sub_524620(1.0, 2.0, 3.0, 4.0, 5.0, 6.0), 32.0);
        let mut table = [9u32; 41];
        assert_eq!(sub_526d90(&mut table, 2), 160);
        assert_eq!(table[40], 0);
        let mut dw = [9u32; 580];
        let mut bs = [9u8; 2320];
        sub_52a400(&mut dw, &mut bs);
        assert_eq!((dw[0], dw[58], dw[522]), (0, 0, 0));
        assert_eq!((bs[0], bs[232], bs[2088]), (0, 0, 0));
        assert_eq!((dw[1], bs[1]), (9, 9));
        assert_eq!(sub_52c680(2), 0);
        assert_eq!(sub_52c680(4), 1);
        assert_eq!(sub_52c680(5), 2);
    }
}
