//! Fifty-first small batch: packed coordinate rows, record init, lerp and colors.

/// `sub_4C6480`: result word[0]=a6, [1]=a5; [2..4]=(delta*65536)>>8 per axis.
pub fn sub_4c6480(point: &[f32; 3], row: &[f32; 3], a5: i32, a6: i16, out: &mut [u16; 5]) {
    out[0] = a6 as u16;
    out[1] = a5 as u16;
    for i in 0..3 {
        out[2 + i] = ((((point[i] - row[i]) * 65536.0f32) as i32) >> 8) as u16;
    }
}
/// `sub_4CE520`: initialize 24-dword record for lane a1.
pub fn sub_4ce520(a1: usize, dword_flag: u32, out: &mut [u32; 24]) {
    let _ = a1;
    out[0] = 1;
    out[1] = 0;
    out[19] = 1;
    out[18] = 1_065_353_216;
    for i in 0..16 {
        out[i + 2] = 1;
    }
    out[6] = 0;
    out[21] = 2;
    out[23] = 0;
    out[22] = if dword_flag != 0 { 3 } else { 1 };
    out[20] = 1;
}
/// `sub_4FF580`: reset object state fields (bytes1102/1107=2,1103=0; listed dwords0).
pub fn sub_4ff580(buf: &mut [u8]) {
    buf[1102] = 2;
    buf[1107] = 2;
    buf[1103] = 0;
    for off in [
        720usize, 724, 728, 732, 736, 740, 1076, 1080, 1084, 1088, 1092, 1096, 1252, 1280, 1296,
        1300, 716,
    ] {
        buf[off..off + 4].fill(0);
    }
}
/// `sub_506CA0`: lerp first four-vector into a6; separate three-vector into a7.
pub fn sub_506ca0(
    a1: &[f32; 4],
    a2: &[f32; 4],
    a3: &[f32; 3],
    a4: &[f32; 3],
    a5: f32,
    a6: &mut [f32; 4],
    a7: &mut [f32; 3],
) {
    let v8 = 1.0 - a5;
    for i in 0..4 {
        a6[i] = a1[i] * v8 + a2[i] * a5;
    }
    for i in 0..3 {
        a7[i] = a4[i] * v8 + a3[i] * a5;
    }
}
/// `sub_518CD0`: copy NUL-terminated label into dst; store a4 and flag1.
pub fn sub_518cd0(s: &[u8], a4: u32, dst: &mut [u8], stored: &mut u32, flag: &mut u32) -> u32 {
    let mut i = 0usize;
    loop {
        dst[i] = s[i];
        if s[i] == 0 {
            break;
        }
        i += 1;
    }
    *stored = a4;
    *flag = 1;
    a4
}
fn u16le(b: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([b[off], b[off + 1]])
}
/// `sub_524B90`: packed six-byte RGB→three f32 with sign bits at bytes0,1,2.
pub fn sub_524b90(src: &[u8; 6], out: &mut [f32; 3]) {
    let w0 = u32::from(u16le(src, 0));
    let w1 = u32::from(u16le(src, 2));
    let w2 = u32::from(u16le(src, 4));
    let mut v0 = ((w0 & 0x7F) << 16 | ((w1 >> 8) & 0xFF) << 8) as f32 / 65536.0;
    let mut v1 = ((((w0 * 2) as u16 >> 9) as u32) << 16 | (w2 & 0xFF) << 8) as f32 / 65536.0;
    let mut v2 = ((w1 & 0x7F) << 16 | ((w2 >> 8) & 0xFF) << 8) as f32 / 65536.0;
    if src[0] & 0x80 != 0 {
        v0 = -v0;
    }
    if src[1] & 0x80 != 0 {
        v1 = -v1;
    }
    if src[2] & 0x80 != 0 {
        v2 = -v2;
    }
    out[0] = v0;
    out[1] = v1;
    out[2] = v2;
}
/// `sub_5381F0`: scale RGB bytes by a2 (256 identity;64 special shifts; else /256).
pub fn sub_5381f0(result: u32, a2: i32) -> u32 {
    if a2 == 256 {
        return result;
    }
    if a2 == 64 {
        let v3 = (result & 0xFC) >> 2;
        let v2 = ((result & 0xFC00) >> 2) + ((result & 0xFC_0000) >> 2) + (result & 0xFF00_0000);
        return v3 + v2;
    }
    let scale = |b: u32| -> u32 {
        let p = a2 * (b as i32);
        (p / 256) as u32
    };
    let b0 = scale(result & 0xFF);
    let b1 = scale((result >> 8) & 0xFF);
    let b2 = scale((result >> 16) & 0xFF);
    (result & 0xFF00_0000)
        .wrapping_add(b0)
        .wrapping_add(b1 << 8)
        .wrapping_add(b2 << 16)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coordinate_row_record_init_and_lerp_match_decompile() {
        let point = [4.0f32, 6.0, 8.0];
        let row = [1.0f32, 2.0, 4.0];
        let mut out = [0u16; 5];
        sub_4c6480(&point, &row, 7, -2, &mut out);
        assert_eq!(out[0], 0xFFFE);
        assert_eq!(out[1], 7);
        assert_eq!(&out[2..5], &[768, 1024, 1024]);
        let mut rec = [0u32; 24];
        sub_4ce520(1, 1, &mut rec);
        assert_eq!((rec[0], rec[1], rec[18], rec[19]), (1, 0, 1_065_353_216, 1));
        assert_eq!((rec[2], rec[5], rec[6], rec[7], rec[17]), (1, 1, 0, 1, 1));
        assert_eq!((rec[20], rec[21], rec[22], rec[23]), (1, 2, 3, 0));
        sub_4ce520(0, 0, &mut rec);
        assert_eq!(rec[22], 1);
        let mut buf = vec![9u8; 1308];
        sub_4ff580(&mut buf);
        assert_eq!((buf[1102], buf[1107], buf[1103]), (2, 2, 0));
        assert!(buf[720..724].iter().all(|&b| b == 0));
        assert!(buf[1296..1300].iter().all(|&b| b == 0));
        assert_eq!(buf[1304..1308], [9, 9, 9, 9]);
        let a1 = [1.0f32, 2.0, 3.0, 4.0];
        let a2 = [5.0f32, 6.0, 7.0, 8.0];
        let a3 = [10.0f32, 20.0, 30.0];
        let a4 = [14.0f32, 24.0, 34.0];
        let mut a6 = [0.0f32; 4];
        let mut a7 = [0.0f32; 3];
        sub_506ca0(&a1, &a2, &a3, &a4, 0.25, &mut a6, &mut a7);
        assert_eq!(a6, [2.0, 3.0, 4.0, 5.0]);
        assert_eq!(a7, [13.0, 23.0, 33.0]);
    }

    #[test]
    fn label_copy_packed_color_and_scale_match_decompile() {
        let mut dst = [0u8; 8];
        let (mut stored, mut flag) = (0u32, 0u32);
        assert_eq!(sub_518cd0(b"abc\0", 7, &mut dst, &mut stored, &mut flag), 7);
        assert_eq!(&dst[..4], b"abc\0");
        assert_eq!((stored, flag), (7, 1));
        let src = [0x81u8, 0, 0, 0x02, 0x03, 0x04];
        let mut out = [0.0f32; 3];
        sub_524b90(&src, &mut out);
        assert_eq!(out, [-1.0078125, 0.01171875, 0.015625]);
        let src = [1u8, 0, 0, 2, 3, 4];
        sub_524b90(&src, &mut out);
        assert_eq!(out, [1.0078125, 0.01171875, 0.015625]);
        assert_eq!(sub_5381f0(0x8040_60A0, 256), 0x8040_60A0);
        assert_eq!(sub_5381f0(0x8040_60A0, 128), 0x8020_3050);
        assert_eq!(sub_5381f0(0x8040_60A0, 64), 0x8010_1828);
    }
}
