//! Fifty-third small batch: font-global constants, slack update and 3-byte stepping.

/// `sub_445380`: UTF/font globals constant initializer (16 dwords at 0x676108).
pub fn sub_445380(out: &mut [u32; 16]) -> u32 {
    out[0] = 1_065_353_216;
    out[1] = (-1_121_724_662i32) as u32;
    out[2] = 1_041_865_114;
    out[3] = (-1_150_812_328i32) as u32;
    out[4] = 1.0f32.to_bits();
    out[5] = 1_077_936_128;
    out[6] = 700;
    out[7] = 175;
    out[8] = 0;
    out[9] = 1_069_547_520;
    out[10] = 1_065_017_672;
    out[11] = 1_063_172_178;
    out[12] = 1_056_964_608;
    out[13] = 1_006_260_133;
    out[14] = 1_011_666_125;
    out[15] = 1_092_616_192;
    1_063_172_178
}
/// `sub_56190C`: if flags allow, recompute slack field36 when leftover >0.
#[allow(clippy::too_many_arguments)]
pub fn sub_56190c(
    flag30: u8,
    byte22: u8,
    field4: i32,
    field32: i32,
    v1: i32,
    v2: i32,
    v3: i32,
    v4: i32,
    field36: &mut i32,
) -> i32 {
    if flag30 & 8 == 0 && byte22 == 48 {
        let left = field4 - field32 - *field36 - v1 - v2 - v3 - v4;
        if left > 0 {
            *field36 = field4 - field32 - v1 - v2 - v3 - v4;
        }
    }
    *field36
}
/// `sub_5605D0`: 4-byte unaligned windows stepped3; reads bytes p..p+2 and
/// writes them back (identity), returning last high word. Buffer starts p.
pub fn sub_5605d0(buf: &mut [u8], start: usize, a2: usize) -> u32 {
    let mut p = start;
    let mut result = 0u32;
    for _ in 0..a2 {
        let v = u32::from_le_bytes([buf[p - 1], buf[p], buf[p + 1], buf[p + 2]]);
        let v2 = v >> 8;
        buf[p] = v2 as u8;
        buf[p + 1] = (v2 >> 8) as u8;
        result = v2 >> 16;
        buf[p + 2] = result as u8;
        p += 3;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn font_constants_and_slack_update_match_decompile() {
        let mut out = [0u32; 16];
        assert_eq!(sub_445380(&mut out), 1_063_172_178);
        assert_eq!(out[0], 1_065_353_216);
        assert_eq!(out[1], (-1_121_724_662i32) as u32);
        assert_eq!(out[4], 1.0f32.to_bits());
        assert_eq!((out[6], out[7], out[8]), (700, 175, 0));
        assert_eq!(out[11], 1_063_172_178);
        assert_eq!(out[15], 1_092_616_192);
        let mut f36 = 20i32;
        assert_eq!(sub_56190c(0, 48, 100, 10, 5, 5, 5, 5, &mut f36), 70);
        let mut f36 = 20i32;
        sub_56190c(8, 48, 100, 10, 5, 5, 5, 5, &mut f36);
        assert_eq!(f36, 20);
        let mut f36 = 20i32;
        sub_56190c(0, 49, 100, 10, 5, 5, 5, 5, &mut f36);
        assert_eq!(f36, 20);
        let mut f36 = 80i32;
        sub_56190c(0, 48, 100, 10, 5, 5, 5, 5, &mut f36);
        assert_eq!(f36, 80);
    }

    #[test]
    fn three_byte_stepping_helper_matches_decompile() {
        let mut buf = [0xAAu8, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77];
        let before = buf;
        assert_eq!(sub_5605d0(&mut buf, 1, 2), 0x66);
        assert_eq!(buf, before);
        let mut buf = [0u8, 1, 2, 3, 4, 5, 6];
        assert_eq!(sub_5605d0(&mut buf, 1, 2), 0x06);
        assert_eq!(buf, [0, 1, 2, 3, 4, 5, 6]);
    }
}
