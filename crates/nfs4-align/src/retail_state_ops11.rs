//! Eleventh small batch: predicates, math helpers, getters and globals (0x4E..0x54).

/// `sub_4E8980`: equal -> xor(==0), otherwise table[2*g4c].
pub fn sub_4e8980(g4c: u32, g48: u32, table: &[u32]) -> u32 {
    if g4c == g48 {
        g48 ^ g4c
    } else {
        table[2 * g4c as usize]
    }
}
/// `sub_4E95F0`: dword_821558 = value; return value.
pub fn sub_4e95f0(g: &mut u32, value: u32) -> u32 {
    *g = value;
    value
}
/// `sub_4EC950`: (d - a1 - 1)/a2 when d>=a1, else -1.
pub fn sub_4ec950(d821b34: u32, a1: u32, a2: u32) -> i32 {
    if d821b34 >= a1 {
        ((d821b34 - a1 - 1) / a2) as i32
    } else {
        -1
    }
}
/// `sub_4ECA00`: four-term overlap predicate.
pub fn sub_4eca00(d34: u32, d30: u32, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
    d34 > a2 && a3.wrapping_add(a2) > d34 && d30 > a1 && a4.wrapping_add(a1) > d30
}
/// `sub_4ECA60`: point-inside rectangle predicate.
pub fn sub_4eca60(d34: u32, d30: u32, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
    d34 > a2 && d34 < a4 && d30 > a1 && d30 < a3
}
/// `sub_4EF040`: init four globals.
pub fn sub_4ef040(g9c: &mut u32, ga0: &mut u32, ga4: &mut u32, g50: &mut u32) {
    *g9c = 0x4000_0000;
    *ga0 = 1_069_547_520;
    *ga4 = 1_084_227_584;
    *g50 = 1_052_692;
}
/// `sub_4F2270`: copy 16 bytes from a2+2 into word_8264FC; return 16.
pub fn sub_4f2270(dst: &mut [u8; 16], src: &[u8; 16]) -> i32 {
    *dst = *src;
    16
}
/// `sub_4F2EC0`: memcmp(a1, a2+11, 20)==0.
pub fn sub_4f2ec0(a: &[u8; 20], b: &[u8; 20]) -> bool {
    a == b
}
/// `sub_4FD550`: empty.
pub fn sub_4fd550() {}
/// `sub_500860`: conditional clamp field to1; return 12 - field*4 in f32.
pub fn sub_500860(field: &mut f32, d7c4bec: u32, d7c4bf4: u32) -> f32 {
    if d7c4bec > 1 || d7c4bf4 == 1 || d7c4bf4 == 2 {
        *field = 1.0;
    }
    12.0 - *field * 4.0
}
/// `sub_504B50`: return dword_8287E4.
pub fn sub_504b50(value: u32) -> u32 {
    value
}
/// `sub_5060C0`: unaligned int arithmetic >>16.
pub fn sub_5060c0(unaligned: u32) -> i32 {
    (unaligned as i32) >> 16
}
/// `sub_511D90`: d853B5C - d853B64 - d8294D0[36a1] > d8294D8[36a1].
pub fn sub_511d90(
    d853b5c: u32,
    d853b64: u32,
    a1: usize,
    table_d0: &[u32],
    table_d8: &[u32],
) -> bool {
    let i = 36 * a1;
    d853b5c.wrapping_sub(d853b64).wrapping_sub(table_d0[i]) > table_d8[i]
}
/// `sub_517A70`: dword_853568=result; return.
pub fn sub_517a70(g: &mut u32, result: u32) -> u32 {
    *g = result;
    result
}
/// `sub_517A90`: dword_853690=0.
pub fn sub_517a90(g: &mut u32) {
    *g = 0;
}
pub fn sub_518b30() {}
pub fn sub_518b40() {}
/// `sub_51A9A0`: field172=0.
pub fn sub_51a9a0(field172: &mut u32) {
    *field172 = 0;
}
pub fn sub_51a9c0() {}
pub fn sub_51ace0() {}
/// `sub_5215E0`: *a2=dword_8554B0[a1]; return 4.
pub fn sub_5215e0(table: &[u32], a1: usize, a2: &mut u32) -> i32 {
    *a2 = table[a1];
    4
}
/// `sub_521780` / `sub_521790`: dword_8574D0 / dword_8574D4[0].
pub fn sub_521780(value: u32) -> u32 {
    value
}
pub fn sub_521790(value: u32) -> u32 {
    value
}
/// `sub_52A0E0`: if field228==field224 ->0 else field[8*field228+72].
pub fn sub_52a0e0(field224: u32, field228: u32, values: &[u32]) -> u32 {
    if field228 == field224 {
        0
    } else {
        values[(8 * field228 + 72) as usize]
    }
}
/// `sub_52E5A0`: same division as 4EC950 but on dword_821B30.
pub fn sub_52e5a0(d821b30: u32, a1: u32, a2: u32) -> i32 {
    if d821b30 >= a1 {
        ((d821b30 - a1 - 1) / a2) as i32
    } else {
        -1
    }
}
/// `sub_5425F0`: d7C4CFC!=0 ? d8B1BCC : 0.
pub fn sub_5425f0(d7c4cfc: u32, d8b1bcc: u32) -> u32 {
    if d7c4cfc != 0 {
        d8b1bcc
    } else {
        0
    }
}
/// getters.
pub fn sub_545050(value: u32) -> u32 {
    value
}
pub fn sub_545940(value: u32) -> u32 {
    value
}
pub fn sub_545980(value: u16) -> u16 {
    value
}
pub fn sub_54f8d0(value: u32) -> u32 {
    value
}
pub fn sub_54f8e0(value: u32) -> u32 {
    value
}
/// `sub_548280`: byte_9EF370!=0 ? loaded value : -10.
pub fn sub_548280(byte9ef370: u8, value: u32) -> i32 {
    if byte9ef370 != 0 {
        value as i32
    } else {
        -10
    }
}
/// `sub_549CC4`: a1<0x20 ? dword_9E6FC4[a1] : 0.
pub fn sub_549cc4(table: &[u32], a1: u32) -> u32 {
    if a1 >= 0x20 {
        0
    } else {
        table[a1 as usize]
    }
}
/// `sub_54CB20` / `sub_54CB30`: constant buffer addresses.
pub fn sub_54cb20() -> usize {
    0x005C_44A8
}
pub fn sub_54cb30() -> usize {
    0x005C_44E0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn predicates_divisions_and_global_helpers_match_decompile() {
        assert_eq!(sub_4e8980(2, 2, &[0, 0, 0, 0, 0]), 0);
        assert_eq!(sub_4e8980(2, 1, &[0, 0, 0, 0, 0xAB]), 0xAB);
        let mut g = 0u32;
        assert_eq!(sub_4e95f0(&mut g, 0x55), 0x55);
        assert_eq!(g, 0x55);
        assert_eq!(sub_4ec950(50, 10, 3), 13);
        assert_eq!(sub_4ec950(5, 10, 3), -1);
        assert!(sub_4eca00(50, 100, 40, 10, 60, 70));
        assert!(!sub_4eca00(50, 100, 40, 10, 60, 50));
        assert!(!sub_4eca60(50, 100, 40, 10, 70, 60));
        assert!(sub_4eca60(50, 100, 40, 10, 120, 60));
        let (mut a, mut b, mut c, mut d) = (0u32, 0u32, 0u32, 0u32);
        sub_4ef040(&mut a, &mut b, &mut c, &mut d);
        assert_eq!(
            (a, b, c, d),
            (0x4000_0000, 1_069_547_520, 1_084_227_584, 1_052_692)
        );
        let mut dst = [0u8; 16];
        let src = [0x5Au8; 16];
        assert_eq!(sub_4f2270(&mut dst, &src), 16);
        assert_eq!(dst, src);
        let a = [3u8; 20];
        let mut b = [3u8; 20];
        assert!(sub_4f2ec0(&a, &b));
        b[19] = 4;
        assert!(!sub_4f2ec0(&a, &b));
        sub_4fd550();
        let mut field = 5.0f32;
        assert_eq!(sub_500860(&mut field, 2, 0), 8.0);
        assert_eq!(field, 1.0);
        let mut field = 0.5f32;
        assert_eq!(sub_500860(&mut field, 1, 0), 10.0);
        assert_eq!(field, 0.5);
        assert_eq!(sub_504b50(9), 9);
        assert_eq!(sub_5060c0(0x8000_1234), -32768);
        assert_eq!(sub_5060c0(0x7FFF_1234), 32767);
        let mut t0 = vec![0u32; 36 * 2];
        let mut t8 = vec![0u32; 36 * 2];
        t0[36] = 5;
        t8[36] = 9;
        assert!(sub_511d90(100, 20, 1, &t0, &t8));
        assert!(!sub_511d90(100, 86, 1, &t0, &t8));
        let mut gg = 0u32;
        assert_eq!(sub_517a70(&mut gg, 7), 7);
        assert_eq!(gg, 7);
        sub_517a90(&mut gg);
        assert_eq!(gg, 0);
        sub_518b30();
        sub_518b40();
        let mut f172 = 9u32;
        sub_51a9a0(&mut f172);
        assert_eq!(f172, 0);
        sub_51a9c0();
        sub_51ace0();
        let mut out = 0u32;
        assert_eq!(sub_5215e0(&[4, 5, 6], 1, &mut out), 4);
        assert_eq!(out, 5);
        assert_eq!(sub_521780(0x22), 0x22);
        assert_eq!(sub_521790(0x33), 0x33);
        let mut vals = vec![0u32; 8 * 3 + 73];
        vals[80] = 0x77;
        assert_eq!(sub_52a0e0(1, 1, &vals), 0);
        assert_eq!(sub_52a0e0(0, 1, &vals), 0x77);
        assert_eq!(sub_52e5a0(60, 0, 4), 14);
        assert_eq!(sub_52e5a0(5, 10, 4), -1);
        assert_eq!(sub_5425f0(0, 9), 0);
        assert_eq!(sub_5425f0(1, 9), 9);
        assert_eq!(sub_545050(0x1234), 0x1234);
        assert_eq!(sub_545940(0x1234_5678), 0x1234_5678);
        assert_eq!(sub_545980(0x5678), 0x5678);
        assert_eq!(sub_54f8d0(0x11), 0x11);
        assert_eq!(sub_54f8e0(0x22), 0x22);
        assert_eq!(sub_548280(0, 0x1234), -10);
        assert_eq!(sub_548280(1, 0x1234), 0x1234);
        assert_eq!(sub_549cc4(&[10, 20, 30], 1), 20);
        assert_eq!(sub_549cc4(&[10, 20, 30], 32), 0);
        assert_eq!(sub_54cb20(), 0x005C_44A8);
        assert_eq!(sub_54cb30(), 0x005C_44E0);
    }
}
