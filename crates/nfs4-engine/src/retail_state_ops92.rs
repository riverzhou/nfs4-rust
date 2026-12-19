//! Ninety-second small batch: two more 16-bit palette expansion kernels.

/// `sub_56BB50`: expand XRGB1555-like word: sentinel→0 else
/// 8*(x&1F) | ((x>>5)&1F)<<11 | ((x>>10)&1F)<<19 | 0xFF000000.
pub fn sub_56bb50(src: &[u16], dst: &mut [u32], sentinel: u32) -> i32 {
    let mut result = 0i32;
    for i in 0..src.len() {
        let x = src[i];
        if u32::from(x) == sentinel {
            dst[i] = 0;
            result = 0;
        } else {
            let v7 = (((u32::from(x) >> 10) & 0x1F) << 19) | 0xFF00_0000;
            result =
                ((8 * (u32::from(x) & 0x1F)) | v7 | (((u32::from(x) >> 5) & 0x1F) << 11)) as i32;
            dst[i] = result as u32;
        }
    }
    result
}
/// `sub_56BC40`: duplicate each 4-bit nibble of each u16 into its output byte.
pub fn sub_56bc40(src: &[u16], dst: &mut [u32], a3: usize) -> usize {
    for k in 0..a3 {
        let v5 = u32::from(src[k]);
        let mut y = 0u32;
        for n in 0..4 {
            let nib = (v5 >> (4 * n)) & 0xF;
            y |= ((16 * nib) | nib) << (8 * n);
        }
        dst[k] = y;
    }
    a3
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed1555_and_nibble_duplication_match_decompile() {
        let src = [0x1234u16, 0, 0x7FFF];
        let mut dst = [0xDEADBEEFu32; 3];
        assert_eq!(sub_56bb50(&src, &mut dst, 0), -460_552);
        assert_eq!(dst[0], 0xFF20_88A0);
        assert_eq!(dst[1], 0);
        assert_eq!(dst[2], 0xFFF8_F8F8);
        let src = [0x1234u16, 0xABCD];
        let mut dst = [0u32; 2];
        assert_eq!(sub_56bc40(&src, &mut dst, 2), 2);
        assert_eq!(dst, [0x1122_3344, 0xAABB_CCDD]);
    }
}
