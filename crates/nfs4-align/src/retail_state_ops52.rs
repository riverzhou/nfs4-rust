//! Fifty-second small batch: struct initialisation, interpolation and key mapping.

/// `sub_549C20`: initialize 20-byte record fields; return0.
pub fn sub_549c20(r: &mut [u8; 20]) -> i32 {
    r[0..4].copy_from_slice(&u32::MAX.to_le_bytes());
    r[4] = 0xFF;
    r[5] = 60;
    r[6] = 127;
    r[7] = 64;
    r[8] = 127;
    r[9] = 64;
    r[10] = 127;
    r[11] = 0;
    r[12..14].copy_from_slice(&4096u16.to_le_bytes());
    r[16..18].copy_from_slice(&0u16.to_le_bytes());
    r[18..20].copy_from_slice(&0u16.to_le_bytes());
    0
}
/// `sub_54B360`: for a1 values: result=(in>>16)+i16(low); out=(float)result;
/// return last result.
pub fn sub_54b360(a1: usize, src: &[u32], initial: i32, out: &mut [f32]) -> i32 {
    let mut result = initial;
    for i in 0..a1 {
        result = (src[i] >> 16) as i32 + (src[i] as u16 as i16) as i32;
        out[i] = result as f32;
    }
    result
}
/// `sub_54E660`: key event handling gated by a1 and matching window; mapping table.
pub fn sub_54e660(
    a1: u32,
    a2_matches: bool,
    a5: u32,
    map: Option<&[u8; 128]>,
    keys: &mut [u8; 128],
    a: &mut u8,
    b: &mut u8,
) -> i32 {
    if a1 == 0 || !a2_matches {
        return 0;
    }
    let mut v6 = ((a5 >> 16) & 0x7F) as usize;
    if let Some(m) = map {
        v6 = m[v6] as usize;
    }
    if v6 != 42 && v6 != 54 {
        keys[v6] = 0;
        return 0;
    }
    *a = 0;
    *b = 0;
    0
}
/// `sub_54753E`: six absolute constants derived from a1; returns last.
pub fn sub_54753e(a1: u32, out: &mut [u32; 6]) -> u32 {
    out[0] = a1.wrapping_sub(231_928_234);
    let base = a1.wrapping_sub(2_010_044_695);
    out[1] = base;
    out[2] = base.wrapping_add(1_039_382_086);
    out[3] = base.wrapping_add(2_127_666_611);
    out[4] = base.wrapping_add(369_367_188);
    out[5] = a1.wrapping_add(1_876_900_708);
    out[5]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn struct_init_interpolation_and_key_map_match_decompile() {
        let mut r = [9u8; 20];
        assert_eq!(sub_549c20(&mut r), 0);
        assert_eq!(&r[0..4], &[0xFF; 4]);
        assert_eq!(&r[4..14], &[0xFF, 60, 127, 64, 127, 64, 127, 0, 0x00, 0x10]);
        assert_eq!(&r[16..20], &[0, 0, 0, 0]);
        assert_eq!(r[14..16], [9, 9]);
        let src = [0x0001_0002u32, 0x0002_0004];
        let mut out = [0.0f32; 2];
        assert_eq!(sub_54b360(2, &src, 0, &mut out), 6);
        assert_eq!(out, [3.0, 6.0]);
        let mut keys = [9u8; 128];
        let (mut a, mut b) = (5u8, 5u8);
        assert_eq!(
            sub_54e660(1, true, 5 << 16, None, &mut keys, &mut a, &mut b),
            0
        );
        assert_eq!((keys[5], a, b), (0, 5, 5));
        let mut keys = [9u8; 128];
        let (mut a, mut b) = (5u8, 5u8);
        sub_54e660(1, true, 42 << 16, None, &mut keys, &mut a, &mut b);
        assert_eq!((a, b), (0, 0));
        let mut keys = [9u8; 128];
        let (mut a, mut b) = (5u8, 5u8);
        sub_54e660(1, false, 5 << 16, None, &mut keys, &mut a, &mut b);
        assert_eq!((keys[5], a, b), (9, 5, 5));
        let mut map = [7u8; 128];
        map[3] = 42;
        let mut keys = [9u8; 128];
        sub_54e660(1, true, 3 << 16, Some(&map), &mut keys, &mut a, &mut b);
        assert_eq!((a, b), (0, 0));
    }

    #[test]
    fn constant_derivations_match_decompile() {
        let mut out = [0u32; 6];
        let ret = sub_54753e(1_000_000_000, &mut out);
        assert_eq!(out[0], 1_000_000_000u32.wrapping_sub(231_928_234));
        let base = 1_000_000_000u32.wrapping_sub(2_010_044_695);
        assert_eq!(out[1], base);
        assert_eq!(out[2], base.wrapping_add(1_039_382_086));
        assert_eq!(out[3], base.wrapping_add(2_127_666_611));
        assert_eq!(out[4], base.wrapping_add(369_367_188));
        assert_eq!(out[5], 1_000_000_000u32.wrapping_add(1_876_900_708));
        assert_eq!(ret, out[5]);
    }
}
