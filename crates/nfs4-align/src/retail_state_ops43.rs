//! Forty-third small batch: XRGB/565/nibble/packed color conversion helpers.

/// `sub_56B700`: high-bit-gated 565 conversion with +0x8000 alpha marker.
pub fn sub_56b700(src: &[u32], a3: usize, out: &mut [u16]) -> u32 {
    let mut result = 0u32;
    for i in 0..a3 {
        let v7 = src[i];
        result = 0;
        if v7 >= 0x4000_0000 {
            if v7 != 0 {
                result = ((v7 as u8) >> 3) as u32
                    + ((v7 & 0x00F8_0000) >> 9)
                    + ((v7 & 0x0000_F800) >> 6)
                    + 0x8000;
            }
            let _ = result;
        } else {
            result = 0;
        }
        out[i] = result as u16;
    }
    result
}
/// `sub_56B760`: same 565 formula without the high-bit gate.
pub fn sub_56b760(src: &[u32], a3: usize, out: &mut [u16]) {
    for i in 0..a3 {
        let mut v7 = src[i];
        if v7 != 0 {
            v7 = ((v7 as u8) >> 3) as u32
                + ((v7 & 0x00F8_0000) >> 9)
                + ((v7 & 0x0000_F800) >> 6)
                + 0x8000;
        }
        out[i] = v7 as u16;
    }
}
/// `sub_56B800`: high-gated alternate 565 with zero→1 quirk.
pub fn sub_56b800(src: &[u32], a3: usize, out: &mut [u16]) -> u32 {
    let mut result = 0u32;
    for i in 0..a3 {
        result = 0;
        if src[i] >= 0x4000_0000 {
            result = ((src[i] & 0xFC00) >> 5)
                + ((src[i] as u8) >> 3) as u32
                + ((src[i] & 0x00F8_0000) >> 8);
            if result as u16 == 0 {
                result = 1;
            }
        }
        out[i] = result as u16;
    }
    result
}
/// `sub_56B860`: ungated alternate 565, returns last blue intermediate.
pub fn sub_56b860(src: &[u32], a3: usize, out: &mut [u16]) -> u32 {
    let mut result = 0u32;
    for i in 0..a3 {
        result = (src[i] >> 3) & 0x1F;
        let v7 = ((src[i] & 0xFC00) >> 5) + result + ((src[i] & 0x00F8_0000) >> 8);
        out[i] = v7 as u16;
    }
    result
}
/// `sub_56B9B0`: alternate 565 into low16 preserving top alpha byte.
pub fn sub_56b9b0(src: &[u32], a3: usize, out: &mut [u32]) -> u32 {
    let mut result = 0u32;
    for i in 0..a3 {
        let v6 = src[i];
        result = (v6 as u8 >> 3) as u32;
        let gray = (((v6 & 0xFC00) as u16) >> 5) as u32 + result + ((v6 & 0x00F8_0000) >> 8);
        out[i] = gray | (v6 & 0xFF00_0000);
    }
    result
}
/// `sub_56BA60`: 16-bit RGB555 → three 8-bit channels (5→8 shift-left).
pub fn sub_56ba60(src: &[u16], a3: usize, out: &mut [u8]) -> u8 {
    let mut last = 0u8;
    for i in 0..a3 {
        let v6 = src[i];
        out[3 * i] = (8 * (v6 & 0x1F)) as u8;
        out[3 * i + 1] = (4 * ((v6 >> 5) & 0x3F)) as u8;
        last = (8 * (v6 >> 11)) as u8;
        out[3 * i + 2] = last;
    }
    last
}
/// `sub_56BAF0`: drop byte3 from each 4-byte group (copy first3).
pub fn sub_56baf0(src: &[u8], a3: usize, out: &mut [u8]) {
    for i in 0..a3 {
        out[3 * i] = src[4 * i];
        out[3 * i + 1] = src[4 * i + 1];
        out[3 * i + 2] = src[4 * i + 2];
    }
}
/// `sub_56BCD0`: RGB555 word + byte3 alpha → XRGB packed.
pub fn sub_56bcd0(src: &[u8], a3: usize, out: &mut [u32]) {
    for i in 0..a3 {
        let v7 = u32::from(u16::from_le_bytes([src[4 * i], src[4 * i + 1]]));
        let v6 = src[4 * i + 3] as u32;
        out[i] = (8 * (v7 & 0x1F))
            | (v6 << 24)
            | (((v7 >> 10) & 0x1F) << 19)
            | (((v7 >> 5) & 0x1F) << 11);
    }
}
/// `sub_56BD50`: RGB565-like word + byte3 alpha → XRGB packed.
pub fn sub_56bd50(src: &[u8], a3: usize, out: &mut [u32]) {
    for i in 0..a3 {
        let v6 = u32::from(u16::from_le_bytes([src[4 * i], src[4 * i + 1]]));
        let v9 = (v6 >> 5) & 0x3F;
        let v7 = 8 * (v6 & 0x1F);
        let v8 = ((src[4 * i + 3] as u32) << 24) | ((v6 >> 11) << 19);
        out[i] = v7 | (v9 << 10) | v8;
    }
}
/// `sub_56BDD0`: 24-bit RGB triplet → 0xFFRRGGBB dword.
pub fn sub_56bdd0(src: &[u8], a3: usize, out: &mut [u32]) {
    for i in 0..a3 {
        out[i] = (src[3 * i] as u32)
            | ((src[3 * i + 1] as u32) << 8)
            | ((src[3 * i + 2] as u32) << 16)
            | 0xFF00_0000;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn five_bit_conversions_match_decompile() {
        let src = [0xFFFF_FFFFu32];
        let mut out = [0u16; 1];
        assert_eq!(sub_56b700(&src, 1, &mut out), 0xFFFF);
        assert_eq!(out[0], 0xFFFF);
        let mut out = [0u16; 1];
        assert_eq!(sub_56b700(&[0x00FF_FFFF], 1, &mut out), 0);
        assert_eq!(out[0], 0);
        let mut out = [0u16; 1];
        sub_56b700(&[0x4000_0000], 1, &mut out);
        assert_eq!(out[0], 0x8000);
        let mut out = [0u16; 2];
        sub_56b760(&[0x00FF_FFFF, 0], 2, &mut out);
        assert_eq!(out, [0xFFFF, 0]);
        let mut out = [0u16; 2];
        assert_eq!(sub_56b800(&[0x4000_0000, 0xFFFF_FFFF], 2, &mut out), 0xFFFF);
        assert_eq!(out, [1, 0xFFFF]);
        let mut out = [0u16; 2];
        assert_eq!(sub_56b860(&[0xFFFF_FFFF, 0], 2, &mut out), 0);
        assert_eq!(out, [0xFFFF, 0]);
        assert_eq!(sub_56b860(&[0xFFFF_FFFF], 1, &mut out), 31);
        let mut out = [0u32; 2];
        assert_eq!(sub_56b9b0(&[0xFFFF_FFFF, 0xFF00_0000], 2, &mut out), 0);
        assert_eq!(out, [0xFF00_FFFF, 0xFF00_0000]);
    }

    #[test]
    fn byte_channel_conversions_match_decompile() {
        let mut out = [0u8; 3];
        assert_eq!(sub_56ba60(&[0xFFFF], 1, &mut out), 0xF8);
        assert_eq!(out, [0xF8, 0xFC, 0xF8]);
        let src = [1u8, 2, 3, 4, 5, 6, 7, 8];
        let mut out = [0u8; 6];
        sub_56baf0(&src, 2, &mut out);
        assert_eq!(out, [1, 2, 3, 5, 6, 7]);
        let mut p = [0u8; 4];
        p[..2].copy_from_slice(&0x0C41u16.to_le_bytes());
        p[3] = 0xAB;
        let mut out = [0u32; 1];
        sub_56bcd0(&p, 1, &mut out);
        assert_eq!(out[0], 0xAB18_1008);
        let mut p = [0u8; 4];
        p[..2].copy_from_slice(&0x1841u16.to_le_bytes());
        p[3] = 0xAB;
        sub_56bd50(&p, 1, &mut out);
        assert_eq!(out[0], 0xAB18_0808);
        sub_56bdd0(&[0x11, 0x22, 0x33], 1, &mut out);
        assert_eq!(out[0], 0xFF33_2211);
    }
}
