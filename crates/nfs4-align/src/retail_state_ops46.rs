//! Forty-sixth small batch: pointer choice, table scan, limit check and palette map.

/// `sub_4AB680`: if byte118!=0xFF return a2 else return result pointer value.
pub fn sub_4ab680(byte118: u8, a2: u32, result: u32) -> u32 {
    if byte118 != 0xFF {
        a2
    } else {
        result
    }
}
/// `sub_4FC9D0`: read pointer table entry at off_5BD2DC+a1.
pub fn sub_4fc9d0(a1: usize, table: &[u32]) -> u32 {
    table[a1]
}
/// `sub_5225D0`: first slot with flag byte==0; return its object value or None.
pub fn sub_5225d0(count: usize, flags: &[u8], objects: &[u32]) -> Option<u32> {
    for i in 0..count {
        if flags[i] == 0 {
            return Some(objects[i]);
        }
    }
    None
}
/// `sub_4FE7A0`: if field376*1184>1084 and 1107>4 → 1107=4,1106=3;
/// always return a2.
pub fn sub_4fe7a0(
    field376: i32,
    f1184: f32,
    f1084: f32,
    b1107: &mut u8,
    b1106: &mut u8,
    a2: i32,
) -> i32 {
    if (field376 as f64) * f64::from(f1184) > f64::from(f1084) && *b1107 > 4 {
        *b1107 = 4;
        *b1106 = 3;
    }
    a2
}
/// `sub_56BA10`: map each input byte through palette byte triple; return last byte0.
pub fn sub_56ba10(src: &[u8], a3: usize, palette: &[u8], out: &mut [u8]) -> u8 {
    let mut last = 0u8;
    for i in 0..a3 {
        let idx = src[i] as usize;
        out[3 * i] = palette[4 * idx];
        out[3 * i + 1] = palette[4 * idx + 1];
        out[3 * i + 2] = palette[4 * idx + 2];
        last = palette[4 * idx];
    }
    last
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pointer_choice_table_scan_and_limit_match_decompile() {
        assert_eq!(sub_4ab680(0xFE, 11, 22), 11);
        assert_eq!(sub_4ab680(0xFF, 11, 22), 22);
        let t = [100u32, 200, 300];
        assert_eq!(sub_4fc9d0(1, &t), 200);
        let flags = [1u8, 0, 1];
        let objs = [100u32, 200, 300];
        assert_eq!(sub_5225d0(3, &flags, &objs), Some(200));
        assert_eq!(sub_5225d0(1, &flags, &objs), None);
        let (mut b7, mut b6) = (9u8, 9u8);
        assert_eq!(sub_4fe7a0(10, 2.0, 15.0, &mut b7, &mut b6, 77), 77);
        assert_eq!((b7, b6), (4, 3));
        let (mut b7, mut b6) = (4u8, 9u8);
        assert_eq!(sub_4fe7a0(10, 2.0, 15.0, &mut b7, &mut b6, 77), 77);
        assert_eq!((b7, b6), (4, 9));
        let (mut b7, mut b6) = (9u8, 9u8);
        sub_4fe7a0(10, 2.0, 20.0, &mut b7, &mut b6, 77);
        assert_eq!((b7, b6), (9, 9));
    }

    #[test]
    fn palette_byte_triple_map_matches_decompile() {
        let mut pal = [0u8; 4 * 256];
        pal[4] = 0x11;
        pal[5] = 0x22;
        pal[6] = 0x33;
        pal[4 * 2] = 0x44;
        pal[4 * 2 + 1] = 0x55;
        pal[4 * 2 + 2] = 0x66;
        let mut out = [0u8; 6];
        assert_eq!(sub_56ba10(&[1, 2], 2, &pal, &mut out), 0x44);
        assert_eq!(out, [0x11, 0x22, 0x33, 0x44, 0x55, 0x66]);
        let mut out = [0u8; 3];
        assert_eq!(sub_56ba10(&[1], 1, &pal, &mut out), 0x11);
    }
}
