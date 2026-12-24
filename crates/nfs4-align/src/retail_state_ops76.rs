//! Seventy-sixth small batch: fractional wrap rounding and velocity gate.

/// `sub_4E99D0`: canonical NaN→0; |x|≥1→fractional part in [0,1); negative
/// |x|<1 also mapped via ceil(abs(x))+x; positive <1 unchanged.
pub fn sub_4e99d0(v: &mut f32) {
    let bits = v.to_bits();
    if bits | 0x8000_0000 == 0xFFC0_0000 {
        *v = 0.0;
        return;
    }
    let v3 = *v;
    if (bits as i32) <= 1_065_353_216 {
        if v3 >= 0.0 {
            return;
        }
        let v2 = v3.abs().ceil();
        *v = v2 + v3;
    } else {
        let floor = v3.floor();
        *v = v3 - floor;
    }
}
/// `sub_4FE020`: gated velocity increment; returns true when field1404 updated.
#[allow(clippy::too_many_arguments)]
pub fn sub_4fe020(
    mode: i32,
    a2: f32,
    byte504: u8,
    now: u32,
    last: u32,
    field684: i32,
    byte1107: u8,
    field1248: i32,
    field376: i32,
    field1404: &mut f32,
) -> bool {
    if (mode == 0 || mode == 2)
        && a2.abs() != 0.0
        && byte504 & 0x20 == 0
        && last < now
        && (byte504 & 1 == 0 || field684 != 3)
        && (byte504 & 1 == 0 || field684 != 4)
        && byte1107 != 1
    {
        let v3 = 95 * field376 / 100;
        if field1248 > v3 {
            let v4 = f64::from(field1248) / f64::from(v3);
            *field1404 = (f64::from(a2) * v4 * 0.03125 + f64::from(*field1404)) as f32;
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fractional_wrap_rounding_matches_decompile() {
        let mut v = f32::NAN;
        sub_4e99d0(&mut v);
        assert_eq!(v.to_bits(), 0);
        let mut v = -f32::NAN;
        sub_4e99d0(&mut v);
        assert_eq!(v.to_bits(), 0);
        let mut v = 1.2f32;
        sub_4e99d0(&mut v);
        assert!((v - 0.2).abs() < 1e-6);
        let mut v = 2.9f32;
        sub_4e99d0(&mut v);
        assert!((v - 0.9).abs() < 1e-6);
        let mut v = -1.2f32;
        sub_4e99d0(&mut v);
        assert!((v - 0.8).abs() < 1e-6);
        let mut v = -0.2f32;
        sub_4e99d0(&mut v);
        assert!((v - 0.8).abs() < 1e-6);
        let mut v = -2.5f32;
        sub_4e99d0(&mut v);
        assert_eq!(v, 0.5);
        let mut v = 0.5f32;
        sub_4e99d0(&mut v);
        assert_eq!(v, 0.5);
        let mut v = 1.0f32;
        sub_4e99d0(&mut v);
        assert_eq!(v, 1.0);
    }

    #[test]
    fn velocity_gate_update_matches_decompile() {
        let mut f = 1.0f32;
        assert!(sub_4fe020(0, 2.0, 0, 100, 50, 0, 0, 100, 100, &mut f));
        assert!((f - (1.0 + 2.0 * (100.0 / 95.0) * 0.03125)).abs() < 1e-5);
        for (mode, a2, b504, now, last, f684, b1107, f1248, f376) in [
            (1, 2.0, 0, 100, 50, 0, 0, 100, 100),
            (0, 0.0, 0, 100, 50, 0, 0, 100, 100),
            (0, 2.0, 0x20, 100, 50, 0, 0, 100, 100),
            (0, 2.0, 0, 100, 100, 0, 0, 100, 100),
            (0, 2.0, 1, 100, 50, 3, 0, 100, 100),
            (0, 2.0, 1, 100, 50, 4, 0, 100, 100),
            (0, 2.0, 0, 100, 50, 0, 1, 100, 100),
            (0, 2.0, 0, 100, 50, 0, 0, 95, 100),
        ] {
            let mut v = 1.0f32;
            assert!(!sub_4fe020(
                mode, a2, b504, now, last, f684, b1107, f1248, f376, &mut v
            ));
            assert_eq!(v, 1.0);
        }
        let mut v = 1.0f32;
        assert!(sub_4fe020(2, -2.0, 1, 101, 100, 5, 0, 100, 100, &mut v));
        assert!(v < 1.0);
    }
}
