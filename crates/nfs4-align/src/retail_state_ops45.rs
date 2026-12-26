//! Forty-fifth small batch: 64-bit product, matrix negate/copy, mini state ops.

/// `sub_5686B0`: 64-bit product of two u32, low/high.
pub fn sub_5686b0(a1: u32, a2: u32) -> (u32, u32) {
    let p = (a1 as u64) * (a2 as u64);
    (p as u32, (p >> 32) as u32)
}
/// `sub_57A1B0`: v2=(x+y*(a2-1))>>16 +1; result=sign(hi)+v2(+1 if flag0);
/// byte16 = ((x+a2*y)>>16)-v2. Returns (result, byte16).
pub fn sub_57a1b0(x: u32, y: u32, a2: i32, hi_byte: u8, flag15: u8) -> (u32, u8) {
    let v2 = (x.wrapping_add(y.wrapping_mul(a2.wrapping_sub(1) as u32)) >> 16).wrapping_add(1);
    let signed = (hi_byte as i8) as i32 as u32;
    let mut result = signed.wrapping_add(v2);
    if flag15 == 0 {
        result = result.wrapping_add(1);
    }
    let b16 = ((x.wrapping_add(y.wrapping_mul(a2 as u32)) >> 16).wrapping_sub(v2)) as u8;
    (result, b16)
}
/// `sub_4F43F0`: a2!=0 → result[13..22]=±result[41..50], return13; else copy, return0.
pub fn sub_4f43f0(v: &mut [f32; 51], a2: u32) -> usize {
    for i in 0..9 {
        let src = v[41 + i];
        v[13 + i] = if a2 != 0 && !(3..6).contains(&i) {
            -src
        } else {
            src
        };
    }
    if a2 != 0 {
        13
    } else {
        0
    }
}
/// `sub_4F44C0`: same source to result[82..91]; a2!=0 return82 else0.
pub fn sub_4f44c0(v: &mut [f32; 91], a2: u32) -> usize {
    for i in 0..9 {
        let src = v[41 + i];
        v[82 + i] = if a2 != 0 && !(3..6).contains(&i) {
            -src
        } else {
            src
        };
    }
    if a2 != 0 {
        82
    } else {
        0
    }
}
/// `sub_4B30D0`: packed word update with callback indicator.
#[allow(clippy::too_many_arguments)]
pub fn sub_4b30d0(
    word94: i16,
    field36: i32,
    a3: i32,
    denom: i32,
    word104: i32,
    word92: &mut i16,
    has_cb: bool,
) -> i32 {
    let v5 = (i32::from(word94) + (a3 - (field36 >> 16)) / denom) as i16 as i32;
    if word104 > v5 {
        *word92 = v5 as i16;
        if has_cb {
            return 1;
        }
    }
    0
}
/// `sub_4A4E40`: read signed words at words[idx+17] and words[idx+33].
pub fn sub_4a4e40(present: bool, idx: usize, words: &[i16], a2: &mut i32, a3: &mut i32) {
    if present {
        *a2 = i32::from(words[idx + 17]);
        *a3 = i32::from(words[idx + 33]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn product_and_period_formula_match_decompile() {
        assert_eq!(
            sub_5686b0(0x1234_5678, 0x9ABC_DEF0),
            (0x242D_2080, 0x0B00_EA4E)
        );
        assert_eq!(sub_5686b0(0xFFFF_FFFF, 0xFFFF_FFFF), (1, 0xFFFF_FFFE));
        let (r, b) = sub_57a1b0(0, 0x10000, 2, 0, 1);
        assert_eq!((r, b), (2, 0));
        let (r, b) = sub_57a1b0(0, 0x10000, 2, 0, 0);
        assert_eq!((r, b), (3, 0));
        let (r, b) = sub_57a1b0(0, 0x10000, 2, 0xFD, 1);
        assert_eq!((r, b), (0xFFFF_FFFF, 0));
        assert_eq!(sub_57a1b0(0, 0x8000, 3, 0, 1), (2, 255));
    }

    #[test]
    fn matrix_negate_copy_and_word_bounds_match_decompile() {
        let mut v = [0.0f32; 51];
        for i in 0..9 {
            v[41 + i] = i as f32 + 1.0;
        }
        assert_eq!(sub_4f43f0(&mut v, 1), 13);
        assert_eq!(
            &v[13..22],
            &[-1.0, -2.0, -3.0, 4.0, 5.0, 6.0, -7.0, -8.0, -9.0]
        );
        v[13] = 99.0;
        assert_eq!(sub_4f43f0(&mut v, 0), 0);
        assert_eq!([v[13], v[19], v[21]], [1.0, 7.0, 9.0]);
        let mut w = [0.0f32; 91];
        for i in 0..9 {
            w[41 + i] = i as f32 + 1.0;
        }
        assert_eq!(sub_4f44c0(&mut w, 1), 82);
        assert_eq!(
            &w[82..91],
            &[-1.0, -2.0, -3.0, 4.0, 5.0, 6.0, -7.0, -8.0, -9.0]
        );
        w[82] = 0.0;
        assert_eq!(sub_4f44c0(&mut w, 0), 0);
        assert_eq!(w[82], 1.0);
        let mut w92 = 7i16;
        assert_eq!(sub_4b30d0(1, 64 << 16, 164, 25, 10, &mut w92, false), 0);
        assert_eq!(w92, 5);
        let mut w92 = 7i16;
        assert_eq!(sub_4b30d0(1, 64 << 16, 164, 25, 10, &mut w92, true), 1);
        let mut w92 = 7i16;
        assert_eq!(sub_4b30d0(1, 64 << 16, 164, 25, 5, &mut w92, true), 0);
        assert_eq!(w92, 7);
        let mut w = vec![0i16; 100];
        w[22] = -7;
        w[38] = 9;
        let (mut o2, mut o3) = (0i32, 0i32);
        sub_4a4e40(true, 5, &w, &mut o2, &mut o3);
        assert_eq!((o2, o3), (-7, 9));
    }
}
