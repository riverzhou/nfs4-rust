//! Seventy-first small batch: quad rotate, field initializer, direction sign flips.

fn set32(buf: &mut [u8], off: usize, v: u32) {
    buf[off..off + 4].copy_from_slice(&v.to_le_bytes());
}
/// `sub_4F1500`: rotate each 4-byte group; a3!=0 left by1 else right by1.
pub fn sub_4f1500(buf: &mut [u8], a2: usize, a3: bool) -> i32 {
    for i in 0..a2 {
        let p = 4 * i;
        let v6 = buf[p];
        if a3 {
            buf[p] = buf[p + 1];
            buf[p + 1] = buf[p + 2];
            buf[p + 2] = buf[p + 3];
            buf[p + 3] = v6;
        } else {
            buf[p] = buf[p + 3];
            buf[p + 3] = buf[p + 2];
            buf[p + 2] = buf[p + 1];
            buf[p + 1] = v6;
        }
    }
    a2 as i32
}
/// `sub_4F48D0`: initialize fields (zeros, 1.0f at128,1 at468/472, bytes etc).
pub fn sub_4f48d0(buf: &mut [u8]) -> &mut [u8] {
    for off in [20usize, 24, 28, 88, 92, 96, 124] {
        set32(buf, off, 0);
    }
    set32(buf, 128, 1_065_353_216);
    set32(buf, 132, 0);
    buf[420..422].copy_from_slice(&0u16.to_le_bytes());
    buf[422] = 0;
    set32(buf, 468, 1);
    set32(buf, 472, 1);
    set32(buf, 220, 0);
    set32(buf, 416, 0);
    set32(buf, 428, 0);
    set32(buf, 432, 0.0f32.to_bits());
    set32(buf, 436, 0);
    set32(buf, 440, 0.0f32.to_bits());
    for off in [424usize, 456, 460, 464] {
        set32(buf, off, 0);
    }
    buf[136] = 0;
    buf[4] = 1;
    buf[5] = 0;
    set32(buf, 140, 0);
    buf
}
/// `sub_506890`: four signed16 lane direction test; flip a2 if difference energy
/// is larger. Returns None when flipped (pointer semantics), else Some(lhs).
pub fn sub_506890(a1: &[i16; 4], a2: &mut [i16; 4]) -> Option<i32> {
    let diffs = [
        i32::from(a1[0]) - i32::from(a2[0]),
        i32::from(a1[1]) - i32::from(a2[1]),
        i32::from(a1[2]) - i32::from(a2[2]),
        i32::from(a1[3]) - i32::from(a2[3]),
    ];
    let sums = [
        i32::from(a1[0]) + i32::from(a2[0]),
        i32::from(a1[1]) + i32::from(a2[1]),
        i32::from(a1[2]) + i32::from(a2[2]),
        i32::from(a1[3]) + i32::from(a2[3]),
    ];
    let mut dl = 0i32;
    let mut sl = 0i32;
    for i in 0..4 {
        dl = dl.wrapping_add(diffs[i].wrapping_mul(diffs[i]));
        sl = sl.wrapping_add(sums[i].wrapping_mul(sums[i]));
    }
    let lhs = dl >> 14;
    let rhs = sl >> 14;
    if lhs > rhs {
        for v in a2.iter_mut() {
            *v = v.wrapping_neg();
        }
        None
    } else {
        Some(lhs)
    }
}
/// `sub_506FB0`: same direction test for four f32 lanes; flip sign bits of a2.
pub fn sub_506fb0(a1: &[f32; 4], a2: &mut [f32; 4]) {
    let mut diff = 0.0f32;
    let mut sum = 0.0f32;
    for i in 0..4 {
        let d = a1[i] - a2[i];
        let s = a1[i] + a2[i];
        diff += d * d;
        sum += s * s;
    }
    if diff > sum {
        for v in a2.iter_mut() {
            *v = f32::from_bits(v.to_bits() ^ 0x8000_0000);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotate_initializer_and_float_flip_match_decompile() {
        let mut b = [1u8, 2, 3, 4];
        assert_eq!(sub_4f1500(&mut b, 1, true), 1);
        assert_eq!(b, [2, 3, 4, 1]);
        let mut b = [1u8, 2, 3, 4];
        assert_eq!(sub_4f1500(&mut b, 1, false), 1);
        assert_eq!(b, [4, 1, 2, 3]);
        let mut buf = vec![9u8; 480];
        let ptr = buf.as_ptr();
        let r = sub_4f48d0(&mut buf);
        assert_eq!(r.as_ptr(), ptr);
        assert_eq!(buf[0], 9);
        for off in [
            20usize, 24, 28, 88, 92, 96, 124, 132, 220, 416, 424, 428, 456, 460, 464,
        ] {
            assert_eq!(&buf[off..off + 4], &[0, 0, 0, 0], "off {off}");
        }
        assert_eq!(
            u32::from_le_bytes(buf[128..132].try_into().unwrap()),
            1_065_353_216
        );
        assert_eq!(&buf[420..423], &[0, 0, 0]);
        assert_eq!(u32::from_le_bytes(buf[468..472].try_into().unwrap()), 1);
        assert_eq!(u32::from_le_bytes(buf[472..476].try_into().unwrap()), 1);
        assert_eq!((buf[136], buf[4], buf[5]), (0, 1, 0));
        assert_eq!(&buf[432..444], &[0u8; 12]);
        assert_eq!(&buf[140..144], &[0u8; 4]);
        let a1 = [1.0f32, 2.0, 3.0, 4.0];
        let mut a2 = [-1.0f32, -1.0, -1.0, -1.0];
        sub_506fb0(&a1, &mut a2);
        assert_eq!(a2, [1.0, 1.0, 1.0, 1.0]);
        let mut a2 = [0.0f32; 4];
        sub_506fb0(&a1, &mut a2);
        assert_eq!(a2, [0.0; 4]);
    }

    #[test]
    fn signed16_direction_flip_matches_decompile() {
        let a1 = [100i16, 200, 300, 400];
        let mut a2 = [-100i16, -200, -300, -400];
        assert_eq!(sub_506890(&a1, &mut a2), None);
        assert_eq!(a2, [100, 200, 300, 400]);
        let a1 = [1i16, 2, 3, 4];
        let mut a2 = [0i16; 4];
        let r = sub_506890(&a1, &mut a2);
        assert_eq!(r, Some((1 + 4 + 9 + 16) >> 14));
        assert_eq!(a2, [0; 4]);
        let a1 = [1000i16, 0, 0, 0];
        let mut a2 = [-500i16, 0, 0, 0];
        assert_eq!(sub_506890(&a1, &mut a2), None);
        assert_eq!(a2[0], 500);
    }
}
