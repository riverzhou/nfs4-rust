//! Fifty-fifth small batch: timing predicates, color interpolation and path slash.

/// `sub_418FE0`: timing-window test: 2 - f68*f56 > v2 OR f72*f60 -2 < v2.
pub fn sub_418fe0(f68: i32, f56: f32, f72: i32, f60: f32, v2: f32) -> bool {
    let a = 2.0f64 - f64::from(f68) * f64::from(f56);
    let b = f64::from(f72) * f64::from(f60) + (-2.0f64);
    a > f64::from(v2) || b < f64::from(v2)
}
/// `sub_4041E0`: pacing window predicate over f68/f72 vs slots1476/1480/1484.
pub fn sub_4041e0(
    f68: i32,
    f72: i32,
    f1476: i32,
    f1480: i32,
    f1484: i32,
    byte5_gate: bool,
) -> bool {
    let lo = 6 - f68;
    let hi = f72 + 7;
    if lo > f1476 || hi < f1476 {
        return true;
    }
    if !byte5_gate {
        return false;
    }
    lo > f1480 || hi < f1480 || lo > f1484 || hi < f1484 || lo == f1476 || hi == f1476
}
/// `sub_401530`: state gate plus timer window and nonzero activity counters.
#[allow(clippy::too_many_arguments)]
pub fn sub_401530(
    byte504: u8,
    field684: i32,
    ptr_present: bool,
    v14: i32,
    v11: i32,
    v12: i32,
    v9: i32,
    now: i32,
) -> i32 {
    if byte504 & 1 != 0
        && field684 != 3
        && ((byte504 & 1) == 0 || field684 != 4)
        && ptr_present
        && now > v14
        && (v11 > 0x4000_0000 || v12 != 0 || v9 != 0)
    {
        return 1;
    }
    0
}
/// `sub_49DFC0`: interpolate three low bytes of 24-bit colors by a4.
pub fn sub_49dfc0(a1: u32, a2: u32, a4: f32) -> i32 {
    let a4 = f64::from(a4);
    let blue = (1.0 - a4) * f64::from(a1 & 0xFF) + f64::from(a2 & 0xFF) * a4;
    let green = (1.0 - a4) * f64::from((a1 >> 8) & 0xFF) + f64::from((a2 >> 8) & 0xFF) * a4;
    let red = (1.0 - a4) * f64::from((a1 >> 16) & 0xFF) + f64::from((a2 >> 16) & 0xFF) * a4;
    blue as i32 + ((red as i32) << 16) + ((green as i32) << 8)
}
/// `sub_4A0540`: ensure non-empty path ends with backslash; return0.
pub fn sub_4a0540(buf: &mut [u8]) -> i32 {
    let len = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    if len == 0 || buf[len - 1] != b'\\' {
        buf[len] = b'\\';
        buf[len + 1] = 0;
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timing_predicates_and_activity_gate_match_decompile() {
        assert!(sub_418fe0(0, 0.0, 0, 0.0, 1.0)); // 2>1
        assert!(!sub_418fe0(1, 1.0, 3, 1.0, 1.0)); // a=1,b=1, v2=1
        assert!(sub_418fe0(0, 0.0, 0, 0.0, 1.0));
        assert!(sub_418fe0(10, 1.0, 0, 0.0, 0.0)); // -8>0 false, -2<0 true
                                                   // f68=0/f72=0: lo=6 hi=7; slot1476=6 inside window.
        assert!(!sub_4041e0(0, 0, 6, 6, 6, false));
        assert!(sub_4041e0(0, 0, 6, 6, 6, true)); // equal boundary
        assert!(sub_4041e0(0, 0, 5, 5, 5, false)); // lo6>5
        assert!(!sub_4041e0(5, 0, 4, 4, 4, true));
        assert_eq!(sub_401530(1, 0, true, 100, 0x4000_0001, 0, 0, 101), 1);
        assert_eq!(sub_401530(1, 3, true, 100, 0x4000_0001, 0, 0, 101), 0);
        assert_eq!(sub_401530(0, 0, true, 100, 0x4000_0001, 0, 0, 101), 0);
        assert_eq!(sub_401530(1, 0, false, 100, 0x4000_0001, 0, 0, 101), 0);
        assert_eq!(sub_401530(1, 0, true, 100, 0, 0, 0, 101), 0);
        assert_eq!(sub_401530(1, 0, true, 100, 0, 1, 0, 101), 1);
    }

    #[test]
    fn color_interpolation_and_path_slash_match_decompile() {
        assert_eq!(sub_49dfc0(0x000000, 0x010203, 0.5), 0x000101);
        assert_eq!(sub_49dfc0(0x112233, 0x112233, 0.25), 0x112233);
        assert_eq!(sub_49dfc0(0x112233, 0x445566, 0.0), 0x112233);
        let mut buf = *b"abc\0\0\0\0";
        assert_eq!(sub_4a0540(&mut buf), 0);
        assert_eq!(&buf[..5], b"abc\\\0");
        let mut buf = *b"abc\\\0\0";
        sub_4a0540(&mut buf);
        assert_eq!(&buf[..5], b"abc\\\0");
        let mut buf = [0u8; 4];
        sub_4a0540(&mut buf);
        assert_eq!(buf[0], b'\\');
        assert_eq!(buf[1], 0);
    }
}
