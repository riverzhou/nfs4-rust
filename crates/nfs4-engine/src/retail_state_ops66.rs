//! Sixty-sixth small batch: flag toggles, fade speed, velocity-relative target and index.

/// `sub_40BB50`: enabled flag toggles 1732 bit0x10 once per 1448 arm; disabled clears.
pub fn sub_40bb50(byte1110: u8, byte1448: &mut u8, byte1732: &mut u8, field1772: &mut u32) {
    if byte1110 != 0 {
        if *byte1448 & 0x10 == 0 {
            if *byte1732 & 0x10 != 0 {
                *byte1732 &= !0x10;
                *field1772 = 0;
            } else {
                *byte1732 |= 0x10;
                *field1772 = 1;
            }
            *byte1448 |= 0x10;
        }
    } else {
        *byte1448 &= !0x10;
    }
}
/// `sub_40D550`: fade speed with flags, clamping and byte1105 marker updates.
#[allow(clippy::too_many_arguments)]
pub fn sub_40d550(
    byte1105: &mut u8,
    f2052bits: u32,
    a2: f32,
    v396: f32,
    byte504: u8,
    f1084: f32,
    byte505: u8,
    f2084bits: u32,
) -> f64 {
    if *byte1105 != 0xFF || f2052bits & 0x7FFF_FFFF != 0 || f64::from(a2.abs()) >= 0.5 {
        *byte1105 = 0xFF;
        let mut v3 = v396;
        if byte504 & 0x20 != 0 {
            v3 *= 2.0;
        }
        if f1084 < 0.0 {
            v3 *= 2.0;
        }
        if byte505 & 2 != 0 {
            return f64::from(v3 * 3.0);
        } else if f2084bits & 0x7FFF_FFFF != 0 {
            if f64::from(a2) <= -5.0 {
                return f64::from(v3);
            }
            *byte1105 = 0;
        }
        return f64::from(v3);
    }
    0.0
}
/// `sub_41B110`: target pos8 + 0.4*target vec20 − self pos8 → out;
/// field2088=target2072.
pub fn sub_41b110(
    target_vec20: &[f32; 3],
    target_pos8: &[f32; 3],
    self_pos8: &[f32; 3],
    target2072: f32,
    out: &mut [f32; 3],
    f2088: &mut f32,
) {
    for i in 0..3 {
        out[i] = target_pos8[i] + target_vec20[i] * 0.4f32 - self_pos8[i];
    }
    *f2088 = target2072;
}
/// `sub_41CCE0`: signed a2 side chooses row56/60, scaled index table and clamp0..13.
pub fn sub_41cce0(a1: usize, a2: f32, row56: f32, row60: f32, table: &[i32]) -> i32 {
    let _ = a1;
    let (v6, v4, v2) = if a2 >= 0.0 {
        (7, row60, a2 - row60 * 0.5f32)
    } else {
        (6, row56, row56 * 0.5f32 + a2)
    };
    let index = (v4 * 4.0f32) as i32 as usize;
    let v5 = v2 * table[index] as f32;
    let result = (v5 as i32) + v6;
    result.clamp(0, 13)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggle_and_fade_speed_match_decompile() {
        let (mut b1448, mut b1732, mut f1772) = (0u8, 0u8, 9u32);
        sub_40bb50(1, &mut b1448, &mut b1732, &mut f1772);
        assert_eq!((b1448, b1732, f1772), (0x10, 0x10, 1));
        sub_40bb50(1, &mut b1448, &mut b1732, &mut f1772);
        assert_eq!((b1448, b1732, f1772), (0x10, 0x10, 1));
        b1448 = 0;
        sub_40bb50(1, &mut b1448, &mut b1732, &mut f1772);
        assert_eq!((b1448, b1732, f1772), (0x10, 0, 0));
        let (mut b1448, mut b1732, mut f1772) = (0x10u8, 0x10u8, 1u32);
        sub_40bb50(0, &mut b1448, &mut b1732, &mut f1772);
        assert_eq!((b1448, b1732, f1772), (0, 0x10, 1));
        let mut b1105 = 0xFFu8;
        assert_eq!(sub_40d550(&mut b1105, 0, 0.1, 10.0, 0, 1.0, 0, 0), 0.0);
        assert_eq!(b1105, 0xFF);
        let mut b1105 = 0u8;
        assert_eq!(sub_40d550(&mut b1105, 0, 1.0, 10.0, 0, 1.0, 0, 1), 10.0);
        assert_eq!(b1105, 0);
        let mut b1105 = 0u8;
        assert_eq!(
            sub_40d550(&mut b1105, 0, 1.0, 10.0, 0x20, -1.0, 2, 1),
            120.0
        );
        let mut b1105 = 0xFFu8;
        assert_eq!(sub_40d550(&mut b1105, 0, -6.0, 10.0, 0, 1.0, 0, 1), 10.0);
        assert_eq!(b1105, 0xFF);
    }

    #[test]
    fn velocity_relative_vector_and_table_index_match_decompile() {
        let tv = [1.0f32, 2.0, 3.0];
        let tp = [10.0f32, 20.0, 30.0];
        let sp = [1.0f32, 2.0, 3.0];
        let mut out = [0.0f32; 3];
        let mut f = 0.0f32;
        sub_41b110(&tv, &tp, &sp, 77.0, &mut out, &mut f);
        assert!((out[0] - 9.4).abs() < 1e-5);
        assert!((out[1] - 18.8).abs() < 1e-5);
        assert!((out[2] - 28.2).abs() < 1e-5);
        assert_eq!(f, 77.0);
        let mut table = [0i32; 16];
        table[4] = 1;
        table[8] = 2;
        assert_eq!(sub_41cce0(0, 10.0, 1.0, 2.0, &table), 13);
        assert_eq!(sub_41cce0(0, 3.0, 1.0, 1.0, &table), 9);
        assert_eq!(sub_41cce0(0, -3.5, 1.0, 2.0, &table), 3);
        assert_eq!(sub_41cce0(0, -20.0, 1.0, 2.0, &table), 0);
    }
}
