//! Fifty-seventh small batch: slot clear/search, byte filters, RGB555 and matrix.

/// `sub_54A740`: find a1 in 16 stride4 dwords; clear match and return16*i,
/// else return256.
pub fn sub_54a740(a1: u32, table: &mut [u32; 64]) -> i32 {
    for i in 0..16 {
        if a1 == table[4 * i] {
            table[4 * i] = 0;
            return (16 * i) as i32;
        }
    }
    256
}
/// `sub_551C40`: byte filter skipping 0xFF; copies other bytes, returns consumed.
pub fn sub_551c40(src: &[u8], dst: &mut [u8], mut n: usize) -> usize {
    let mut si = 0usize;
    let mut di = 0usize;
    loop {
        while src[si] == 0xFF {
            si += 1;
            di += 1;
            n -= 1;
            if n == 0 {
                return si;
            }
        }
        dst[di] = src[si];
        si += 1;
        di += 1;
        n -= 1;
        if n == 0 {
            break;
        }
    }
    si
}
/// `sub_551C90`: 3-byte block filter dropping all-zero blocks; output stride stays3.
pub fn sub_551c90(src: &[u8], dst: &mut [u8], count: usize) -> i32 {
    let mut si = 0usize;
    let mut di = 0usize;
    let mut last = 0i32;
    for _ in 0..count {
        last = i32::from(src[si]) | (i32::from(src[si + 1]) << 8) | (i32::from(src[si + 2]) << 16);
        if last != 0 {
            dst[di] = src[si];
            dst[di + 1] = src[si + 1];
            dst[di + 2] = src[si + 2];
        }
        si += 3;
        di += 3;
    }
    last
}
/// `sub_554FF0`: RGB888→RGB555 with rounding and alpha preservation.
pub fn sub_554ff0(src: &[u32], a3: usize, out: &mut [u32]) -> u32 {
    let mut result = 0u32;
    for i in 0..a3 {
        let v = src[i];
        let r = (63 * ((v >> 8) & 0xFF) + 128) / 255;
        let g = (31 * ((v >> 16) & 0xFF) + 128) / 255;
        let b = (31 * (v & 0xFF) + 128) / 255;
        result = (32 * r) | (g << 11) | (v & 0xFF00_0000) | b;
        out[i] = result;
    }
    result
}
/// `sub_563A90`: count nonzero stride3 entries; 0→0, none→−9.
pub fn sub_563a90(table: &[u32; 192]) -> i32 {
    if table[0] == 0 {
        return 0;
    }
    for i in 1..64 {
        if table[3 * i] == 0 {
            return i as i32;
        }
    }
    -9
}
/// `sub_565298`: mode selection by bits 8,2,4,1; sets value + word.
pub fn sub_565298(
    a1: u8,
    value: &mut u32,
    word: &mut u16,
    v410: u32,
    v408: u32,
    v40c: u32,
    v404: u32,
) -> i32 {
    if a1 & 8 != 0 {
        *value = v410;
        *word = 1024;
    } else if a1 & 2 != 0 {
        *value = v408;
        *word = 512;
    } else if a1 & 4 != 0 {
        *value = v40c;
        *word = 512;
    } else if a1 & 1 != 0 {
        *value = v404;
        *word = 256;
    }
    0
}
/// `sub_5665D0`: bit-depth/format scale of two u16 header words.
pub fn sub_5665d0(a1: &[u16; 2], mut a2: i32) -> i32 {
    let v2 = i32::from(a1[1] & 3) * i32::from(a1[0]);
    let v3 = a1[1] & 0xFFFC;
    if v3 == 12 {
        a2 = 136;
        return (a2 * v2) >> 8;
    }
    if v3 == 16 {
        a2 = 51;
        return (a2 * v2) >> 8;
    }
    if v3 != 8 {
        if v3 == 0 {
            a2 = 512;
        }
        return (a2 * v2) >> 8;
    }
    (v2 << 8) >> 8
}
/// `sub_54BB10`: transform a1 xyz rows by 3×3 matrix a4; returns3*a1.
pub fn sub_54bb10(a1: usize, src: &[f32], a4: &[f32; 9], out: &mut [f32]) -> usize {
    for i in 0..a1 {
        let x = src[3 * i];
        let y = src[3 * i + 1];
        let z = src[3 * i + 2];
        out[3 * i] = x * a4[0] + y * a4[3] + z * a4[6];
        out[3 * i + 1] = x * a4[1] + y * a4[4] + z * a4[7];
        out[3 * i + 2] = x * a4[2] + y * a4[5] + z * a4[8];
    }
    3 * a1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slot_search_and_byte_filters_match_decompile() {
        let mut t = [0u32; 64];
        t[8] = 77;
        assert_eq!(sub_54a740(77, &mut t), 32);
        assert_eq!(t[8], 0);
        assert_eq!(sub_54a740(77, &mut t), 256);
        let mut dst = [9u8; 8];
        assert_eq!(sub_551c40(&[0xFF, 5, 0xFF, 6], &mut dst, 4), 4);
        assert_eq!(dst, [9, 5, 9, 6, 9, 9, 9, 9]);
        let src = [0u8, 0, 0, 1, 2, 3, 0, 0, 0, 4, 5, 6];
        let mut dst = [9u8; 12];
        assert_eq!(sub_551c90(&src, &mut dst, 4), 0x060504);
        assert_eq!(dst, [9, 9, 9, 1, 2, 3, 9, 9, 9, 4, 5, 6]);
    }

    #[test]
    fn rgb555_mode_and_format_scale_match_decompile() {
        let mut out = [0u32; 2];
        assert_eq!(
            sub_554ff0(&[0xFFFF_FFFF, 0xFF00_0000], 2, &mut out),
            0xFF00_0000
        );
        assert_eq!(out[0], 0xFF00_FFFF);
        assert_eq!(out[1], 0xFF00_0000);
        let mut t = [1u32; 192];
        assert_eq!(sub_563a90(&t), -9);
        t[3] = 0;
        assert_eq!(sub_563a90(&t), 1);
        t[0] = 0;
        assert_eq!(sub_563a90(&t), 0);
        let (mut v, mut w) = (7u32, 7u16);
        assert_eq!(sub_565298(0, &mut v, &mut w, 10, 20, 30, 40), 0);
        assert_eq!((v, w), (7, 7));
        sub_565298(8, &mut v, &mut w, 10, 20, 30, 40);
        assert_eq!((v, w), (10, 1024));
        sub_565298(2, &mut v, &mut w, 10, 20, 30, 40);
        assert_eq!((v, w), (20, 512));
        sub_565298(4, &mut v, &mut w, 10, 20, 30, 40);
        assert_eq!((v, w), (30, 512));
        sub_565298(1, &mut v, &mut w, 10, 20, 30, 40);
        assert_eq!((v, w), (40, 256));
        sub_565298(10, &mut v, &mut w, 10, 20, 30, 40);
        assert_eq!((v, w), (10, 1024));
        let a = [200u16, 9];
        assert_eq!(sub_5665d0(&a, 999), 200);
        let a = [200u16, 13];
        assert_eq!(sub_5665d0(&a, 999), 106);
        let a = [100u16, 17];
        assert_eq!(sub_5665d0(&a, 999), 19);
        let a = [100u16, 2];
        assert_eq!(sub_5665d0(&a, 999), 400);
        let a = [100u16, 21];
        assert_eq!(sub_5665d0(&a, 100), 39);
    }

    #[test]
    fn matrix_transform_matches_decompile() {
        let src = [1.0f32, 2.0, 3.0];
        let m = [1.0f32, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 3.0];
        let mut out = [0.0f32; 3];
        assert_eq!(sub_54bb10(1, &src, &m, &mut out), 3);
        assert_eq!(out, [1.0, 4.0, 9.0]);
    }
}
