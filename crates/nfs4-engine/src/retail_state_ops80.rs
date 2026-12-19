//! Eightieth small batch: sine-like table scale, bitfield swizzle, nibble unpack, packed0555.

/// `sub_567C80`: range reduction (-1200..1200) with scale, table sign handling.
pub fn sub_567c80(a1: i32, table: &[u8; 256]) -> i32 {
    let mut i = 4096i32;
    let mut x = a1;
    while x >= 1200 {
        x -= 1200;
        i = i.wrapping_mul(2);
    }
    while x <= -1200 {
        i >>= 1;
        x += 1200;
    }
    let mut v2 = (13981 * x) >> 16;
    if v2 < -255 {
        v2 = -255;
    }
    if v2 < 0 {
        let idx = (256 + v2) as usize;
        ((i32::from(table[idx]) + 256) * i) >> 9
    } else {
        ((i32::from(table[v2 as usize]) + 256) * i) >> 8
    }
}
/// `sub_568EC4`: swizzle 10-bit fields in dword pairs; leftover 16-bit word handled.
pub fn sub_568ec4(src: &[u16], out: &mut [u16], a4: usize) {
    let pairs = a4 / 2;
    for k in 0..pairs {
        let x = u32::from(src[2 * k]) | (u32::from(src[2 * k + 1]) << 16);
        let y = ((x & 0x001F_001F) << 10) | (x & 0x83E0_83E0) | ((x & 0x7C00_7C00) >> 10);
        out[2 * k] = y as u16;
        out[2 * k + 1] = (y >> 16) as u16;
    }
    if a4 % 2 == 1 {
        let w = u32::from(src[2 * pairs]);
        let y = ((w & 0x1F) << 10) | (w & 0x83E0) | ((w & 0x7C00) >> 10);
        out[2 * pairs] = y as u16;
    }
}
/// `sub_56B5E0`: unpack hex nibbles low-first from bytes into a3 output bytes.
pub fn sub_56b5e0(src: &[u8], dst: &mut [u8], a3: usize) -> usize {
    for i in 0..a3 {
        dst[i] = if i % 2 == 0 {
            src[i / 2] & 0x0F
        } else {
            src[i / 2] >> 4
        };
    }
    a3
}
/// `sub_56BBC0`: expand u16 entries to packed 0555-like format or sentinel→0.
pub fn sub_56bbc0(src: &[u16], dst: &mut [u32], sentinel: u32) -> i32 {
    let mut result = 0i32;
    for i in 0..src.len() {
        let x = src[i];
        if u32::from(x) == sentinel {
            dst[i] = 0;
            result = 0;
        } else {
            let v6 = 8 * (u32::from(x) & 0x1F);
            result = ((((u32::from(x) >> 5) & 0x3F) << 10)
                | (((i32::from(x as i16) >> 11) << 19) as u32)
                | 0xFF00_0000) as i32;
            dst[i] = (result as u32) | v6;
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sine_like_table_scale_matches_decompile() {
        let mut t = [0u8; 256];
        t[0] = 1;
        t[128] = 2;
        t[127] = 3;
        assert_eq!(sub_567c80(0, &t), 257 * 16);
        assert_eq!(sub_567c80(1200, &t), 257 * 32);
        assert_eq!(sub_567c80(-1200, &t), 257 * 8);
        assert_eq!(sub_567c80(602, &t), 258 * 16);
        assert_eq!(sub_567c80(-600, &t), (258 * 4096) >> 9);
    }

    #[test]
    fn bitfield_swizzle_nibble_and_packed0555_match_decompile() {
        let src = [0x5678u16, 0x1234];
        let mut out = [0u16; 2];
        sub_568ec4(&src, &mut out, 2);
        assert_eq!(out[0], 0x6275);
        assert_eq!(out[1], 0x5224);
        let mut out = [0xFFFFu16; 2];
        sub_568ec4(&[0x1234], &mut out, 1);
        assert_eq!(out[0], 0x5224);
        let mut d = [0u8; 4];
        assert_eq!(sub_56b5e0(&[0xAB, 0xCD], &mut d, 4), 4);
        assert_eq!(d, [0x0B, 0x0A, 0x0D, 0x0C]);
        assert_eq!(sub_56b5e0(&[0xAB, 0xCD], &mut d, 3), 3);
        assert_eq!(d, [0x0B, 0x0A, 0x0D, 0x0C]);
        let src = [0x1234u16, 0, 0xFFFF, 0x8000];
        let mut dst = [0xDEAD_BEEFu32; 4];
        sub_56bbc0(&src, &mut dst, 0);
        assert_eq!(dst, [0xFF10_44A0, 0, 0xFFF8_FCF8, 0xFF80_0000]);
    }
}
