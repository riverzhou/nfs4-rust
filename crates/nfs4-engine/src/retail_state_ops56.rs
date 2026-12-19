//! Fifty-sixth small batch: bit-buffer refill, symmetric filter, resolution score.

/// `sub_58812C`: bit reader shift/refill: bits>>=a2; count-=a2; if count<8
/// bits|=(next_byte<<count), count+=8, ptr+=1.
pub fn sub_58812c(data: &[u8], ptr: &mut usize, bits: &mut u32, count: &mut i32, a2: u32) {
    *bits >>= a2;
    *count -= a2 as i32;
    if *count < 8 {
        let v3 = *count;
        *bits |= u32::from(data[*ptr]) << v3;
        *count = v3 + 8;
        *ptr += 1;
    }
}
/// `sub_58832C`: 54-taps in-place symmetric filter, step2, start center.
pub fn sub_58832c(buf: &mut [f32], center: usize) {
    const V4: f64 = 0.59738597;
    const V3: f64 = -0.11459156;
    const V2: f64 = 0.01803268;
    for i in 0..54usize {
        let c = center + 2 * i;
        let v5 = (f64::from(buf[c - 1]) + f64::from(buf[c + 1])) * V4
            + (f64::from(buf[c - 3]) + f64::from(buf[c + 3])) * V3
            + (f64::from(buf[c - 5]) + f64::from(buf[c + 5])) * V2;
        buf[c] = v5 as f32;
    }
}
/// `sub_54CBF0`: v0=(u8+7)&0xF8; score=v0*dx*dy/8+18; v0==8→+768.
pub fn sub_54cbf0(byte_5c448c: u8, dx: i32, dy: i32) -> i32 {
    let v0 = ((u16::from(byte_5c448c) + 7) & 0xF8) as i32;
    let mut result = v0.wrapping_mul(dx).wrapping_mul(dy) / 8 + 18;
    if v0 == 8 {
        result += 768;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bit_refill_filter_and_resolution_score_match_decompile() {
        let data = [0b1100_1010u8, 0x55];
        let (mut ptr, mut bits, mut count) = (0usize, 0b1011u32, 3i32);
        sub_58812c(&data, &mut ptr, &mut bits, &mut count, 2);
        assert_eq!((ptr, bits, count), (1, (0xCA << 1) | 0b10, 9));
        sub_58812c(&data, &mut ptr, &mut bits, &mut count, 4);
        assert_eq!(count, 13);
        assert_eq!(bits, (((0xCA << 1) | 2) >> 4) | (0x55 << 5));
        assert_eq!(ptr, 2);
        let center = 5usize;
        let mut buf = [1.0f32; 120];
        sub_58832c(&mut buf, center);
        assert!((buf[center] - 1.00165418).abs() < 1e-6);
        assert_eq!(buf[center + 1], 1.0);
        assert!((buf[center + 106] - 1.00165418).abs() < 1e-6);
        assert_eq!(sub_54cbf0(0, 10, 20), 18);
        assert_eq!(sub_54cbf0(1, 10, 20), 986);
        assert_eq!(sub_54cbf0(240, 10, 20), 6018);
    }
}
