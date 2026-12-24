//! Forty-second small batch: bounded strings, 64-bit arithmetic, color packing.

/// `sub_566400`: init 12-byte record: dword0=-1; word4=0; byte6=0; byte7=127,8=64,9..11=0.
pub fn sub_566400(r: &mut [u8; 12]) -> i32 {
    r[0..4].copy_from_slice(&u32::MAX.to_le_bytes());
    r[4..6].fill(0);
    r[6] = 0;
    r[7] = 127;
    r[8] = 64;
    r[9..12].fill(0);
    0
}
/// `sub_566A8C`: copy at most a1 bytes or through NUL; return copied count.
pub fn sub_566a8c(a1: usize, src: &[u8], dst: &mut [u8]) -> usize {
    let mut n = 0usize;
    let mut remaining = a1;
    while remaining != 0 {
        let v3 = src[n];
        dst[n] = v3;
        n += 1;
        if v3 == 0 {
            break;
        }
        remaining -= 1;
    }
    n
}
/// `sub_566AAC`: lowercase ASCII in place until NUL; return processed length.
pub fn sub_566aac(a: &mut [u8]) -> usize {
    let mut i = 0usize;
    loop {
        a[i] = a[i].to_ascii_lowercase();
        if a[i] == 0 {
            return i;
        }
        i += 1;
    }
}
/// `sub_566AC0`: uppercase ASCII in place until NUL; return processed length.
pub fn sub_566ac0(a: &mut [u8]) -> usize {
    let mut i = 0usize;
    loop {
        a[i] = a[i].to_ascii_uppercase();
        if a[i] == 0 {
            return i;
        }
        i += 1;
    }
}
/// `sub_568110`: a1 pairs summed as f32 into dest; return byte count4*a1.
pub fn sub_568110(a1: usize, a2: &[f32], dest: &mut [f32]) -> usize {
    for i in 0..a1 {
        dest[i] = a2[2 * i] + a2[2 * i + 1];
    }
    4 * a1
}
/// `sub_568900`: 64-bit add two low/high pairs →(lo,hi).
pub fn sub_568900(lo1: u32, hi1: u32, lo2: u32, hi2: u32) -> (u32, u32) {
    let sum = ((hi1 as u64) << 32 | lo1 as u64).wrapping_add((hi2 as u64) << 32 | lo2 as u64);
    (sum as u32, (sum >> 32) as u32)
}
/// `sub_568AE0`: two's-complement negate of 64-bit low/high.
pub fn sub_568ae0(a2: u32, a3: u32) -> (u32, u32) {
    let v = (a3 as u64) << 32 | a2 as u64;
    let r = v.wrapping_neg();
    (r as u32, (r >> 32) as u32)
}
/// `sub_56A870`: ASCII hex →0..15, invalid→16.
pub fn sub_56a870(a1: u8) -> i32 {
    if (48..=57).contains(&a1) {
        return i32::from(a1) - 48;
    }
    let v2 = a1.to_ascii_lowercase() as i32;
    if !(97..=102).contains(&v2) {
        16
    } else {
        v2 - 87
    }
}
/// `sub_56B7D0`: copy a3 u16 words src→out; return a3 (advanced pointer cadence).
pub fn sub_56b7d0(src: &[u16], a3: usize, out: &mut [u16]) -> usize {
    out[..a3].copy_from_slice(&src[..a3]);
    a3
}
/// `sub_56B8C0`: four dword rows → one u16 each via nibble shifts.
pub fn sub_56b8c0(src: &[u32], a3: usize, out: &mut [u16]) {
    for i in 0..a3 {
        let v5 = (src[4 * i] as i32 >> 4) as u32;
        let v4 = (16 * (src[4 * i + 1] as i32 >> 4)) as u32
            | ((src[4 * i + 3] as i32 >> 4) as u32) << 12
            | ((src[4 * i + 2] as i32 >> 4) as u32) << 8;
        out[i] = (v4 | v5) as u16;
    }
}
/// `sub_570190`: copy five dwords from src offset8 (passed as slice) to out; return1.
pub fn sub_570190(src: &[u32], out: &mut [u32; 5]) -> i32 {
    out.copy_from_slice(&src[..5]);
    1
}
/// `sub_574A60`: table CRC update starting0xFBE2 over data.
pub fn sub_574a60(data: &[u8], table: &[u16; 256]) -> u32 {
    let mut i: u32 = 64_490;
    for &b in data {
        i = u32::from(table[(b as u32 ^ (i & 0xFF)) as usize]) ^ (i >> 8);
    }
    i
}
/// `sub_576C00`: (a2 | (a1&0x80)); if result<a1 add128.
pub fn sub_576c00(a1: u32, a2: u32) -> u32 {
    let v2 = a1;
    let mut result = a2 | (a1 & 0x80);
    if result < v2 {
        result = result.wrapping_add(128);
    }
    result
}
/// `sub_579E24`: repeated two-color fills: out0,1=a2 packed; out2,3=a3 packed.
pub fn sub_579e24(a2: u32, a3: u32, out: &mut [u32; 4]) {
    let v3 = (a2 << 24) | ((a2 & 0xFFFF) << 8);
    let v4 = (a3 << 24) | ((a3 & 0xFFFF) << 8);
    out[0] = v3;
    out[1] = v3;
    out[2] = v4;
    out[3] = v4;
}
/// `sub_579F24`: out0,1 = (a3<<24)|((a2&0xFFFF)<<8).
pub fn sub_579f24(a2: u32, a3: u32, out: &mut [u32; 2]) {
    let v3 = (a3 << 24) | ((a2 & 0xFFFF) << 8);
    out[0] = v3;
    out[1] = v3;
}
/// `sub_579FF4`: same as sub_579E24.
pub fn sub_579ff4(a2: u32, a3: u32, out: &mut [u32; 4]) {
    sub_579e24(a2, a3, out);
}
/// `sub_57A0F4`: same as sub_579F24.
pub fn sub_57a0f4(a2: u32, a3: u32, out: &mut [u32; 2]) {
    sub_579f24(a2, a3, out);
}
/// `sub_57C7C0`: split scale a2 when result<64 or >64; 64→identity.
pub fn sub_57c7c0(result: i32, a2: i32, a3: &mut i32, a4: &mut i32) -> i32 {
    *a4 = a2;
    *a3 = a2;
    if result != 64 {
        if result >= 64 {
            let r = (a2 * (127 - result)) >> 6;
            *a4 = r;
            return r;
        } else {
            let r = (a2 * result) >> 6;
            *a3 = r;
            return r;
        }
    }
    result
}
/// `sub_586458`: copy a3 f32 values from src to out; return a3.
pub fn sub_586458(src: &[f32], a3: usize, out: &mut [f32]) -> i32 {
    out[..a3].copy_from_slice(&src[..a3]);
    a3 as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strings_and_record_init_match_decompile() {
        let mut r = [9u8; 12];
        assert_eq!(sub_566400(&mut r), 0);
        assert_eq!(&r[..], &[0xFF, 0xFF, 0xFF, 0xFF, 0, 0, 0, 127, 64, 0, 0, 0]);
        let mut dst = [0u8; 8];
        assert_eq!(sub_566a8c(5, b"ab\0xx", &mut dst), 3);
        assert_eq!(&dst[..3], b"ab\0");
        let mut dst = [0u8; 8];
        assert_eq!(sub_566a8c(2, b"abc", &mut dst), 2);
        assert_eq!(&dst[..2], b"ab");
        let mut a = *b"AbC\0";
        assert_eq!(sub_566aac(&mut a), 3);
        assert_eq!(&a[..4], b"abc\0");
        let mut a = *b"aBc\0";
        assert_eq!(sub_566ac0(&mut a), 3);
        assert_eq!(&a[..4], b"ABC\0");
        assert_eq!(sub_56a870(b'9'), 9);
        assert_eq!(sub_56a870(b'A'), 10);
        assert_eq!(sub_56a870(b'f'), 15);
        assert_eq!(sub_56a870(b'g'), 16);
    }

    #[test]
    fn row_sum_64bit_and_words_match_decompile() {
        let src = [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0];
        let mut dst = [0.0f32; 3];
        assert_eq!(sub_568110(3, &src, &mut dst), 12);
        assert_eq!(dst, [3.0, 7.0, 11.0]);
        assert_eq!(sub_568900(0xFFFF_FFFF, 0, 1, 0), (0, 1));
        assert_eq!(
            sub_568900(0x1234_5678, 9, 0x1111_1111, 8),
            (0x2345_6789, 17)
        );
        assert_eq!(sub_568ae0(1, 0), (0xFFFF_FFFF, 0xFFFF_FFFF));
        assert_eq!(sub_568ae0(0, 0), (0, 0));
        let mut out = [0u16; 3];
        assert_eq!(sub_56b7d0(&[10, 20, 30], 3, &mut out), 3);
        assert_eq!(out, [10, 20, 30]);
        let src = [0x10u32, 0x20, 0x30, 0x40];
        let mut out = [0u16; 1];
        sub_56b8c0(&src, 1, &mut out);
        assert_eq!(out[0], 0x4321);
        let mut out5 = [0u32; 5];
        let src5 = [1u32, 2, 3, 4, 5, 6];
        assert_eq!(sub_570190(&src5, &mut out5), 1);
        assert_eq!(out5, [1, 2, 3, 4, 5]);
    }

    #[test]
    fn crc_wrap_colors_scale_and_float_copy_match_decompile() {
        let table = [0u16; 256];
        assert_eq!(sub_574a60(&[], &table), 64_490);
        assert_eq!(sub_574a60(&[0], &table), 0xFB);
        assert_eq!(sub_576c00(0x80, 0x7F), 0xFF);
        assert_eq!(sub_576c00(0x100, 0), 128);
        let mut out = [0u32; 4];
        sub_579e24(0x12, 0x34, &mut out);
        assert_eq!(out, [0x1200_1200, 0x1200_1200, 0x3400_3400, 0x3400_3400]);
        let mut out2 = [0u32; 2];
        sub_579f24(0x12, 0x34, &mut out2);
        assert_eq!(out2, [0x3400_1200, 0x3400_1200]);
        let mut o = [0u32; 4];
        sub_579ff4(0x12, 0x34, &mut o);
        assert_eq!(o, [0x1200_1200, 0x1200_1200, 0x3400_3400, 0x3400_3400]);
        let mut o2 = [0u32; 2];
        sub_57a0f4(0x12, 0x34, &mut o2);
        assert_eq!(o2, [0x3400_1200, 0x3400_1200]);
        let (mut a3, mut a4) = (0i32, 0i32);
        assert_eq!(sub_57c7c0(64, 100, &mut a3, &mut a4), 64);
        assert_eq!((a3, a4), (100, 100));
        assert_eq!(sub_57c7c0(100, 64, &mut a3, &mut a4), 27);
        assert_eq!((a3, a4), (64, 27));
        assert_eq!(sub_57c7c0(32, 64, &mut a3, &mut a4), 32);
        assert_eq!((a3, a4), (32, 64));
        let src = [1.0f32, 2.0, 3.0];
        let mut out = [0.0f32; 3];
        assert_eq!(sub_586458(&src, 3, &mut out), 3);
        assert_eq!(out, src);
    }
}
