//! Sixty-fourth small batch: timing gate/update and nearest checkpoint row.

/// `sub_410450`: choose field2052 value and XOR sign flag byte2055.
#[allow(clippy::too_many_arguments)]
pub fn sub_410450(
    out2052: &mut u32,
    byte2055: &mut u8,
    row68: i32,
    row72: i32,
    f1476: i32,
    byte1449: u8,
    flag7c4cf0: u32,
    field1364: u32,
) {
    if 6 - row68 == f1476 || row72 + 7 == f1476 || byte1449 & 1 != 0 {
        *out2052 = 0;
    } else {
        *out2052 = 1_093_664_768;
    }
    if flag7c4cf0 != 0 {
        *byte2055 ^= 0x80;
    }
    if field1364 != 0 {
        *byte2055 ^= 0x80;
    }
}
/// `sub_4175F0`: possibly latch now and pos; return1 if old latch+8 < now.
pub fn sub_4175f0(
    now: u32,
    field244: u32,
    field1716: &mut u32,
    field1720: &mut u32,
    high2042: i32,
    field2080: f32,
) -> i32 {
    let mut v1 = field1720.wrapping_sub(field244) as i32;
    if v1 <= 0 {
        v1 = v1.wrapping_neg();
    }
    let mut update = false;
    if v1 >= 2 {
        update = true;
    } else {
        let mut v2 = high2042;
        if v2 <= 0 {
            v2 = v2.wrapping_neg();
        }
        if v2 <= 2 || f64::from(field2080.abs()) >= 0.447_030_007_839_202_9 {
            update = true;
        }
    }
    if update {
        *field1716 = now;
        *field1720 = field244;
    }
    i32::from(field1716.wrapping_add(8) < now)
}
/// `sub_438F10`: nearest row (x at0,z at2) from row0 then stride4; returns index.
pub fn sub_438f10(point: [f32; 2], rows: &[[f32; 2]]) -> i32 {
    let dx = point[0] - rows[0][0];
    let dz = point[1] - rows[0][1];
    let mut v5 = 0i32;
    let mut v6 = dz * dz + dx * dx;
    let mut i = 4usize;
    while i < rows.len() {
        let ax = point[0] - rows[i][0];
        let az = point[1] - rows[i][1];
        let v7 = az * az + ax * ax;
        if f64::from(v7) < f64::from(v6) {
            v5 = i as i32;
            v6 = v7;
        }
        i += 4;
    }
    v5
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timing_field_gate_and_xor_flags_match_decompile() {
        let mut out = 7u32;
        let mut b = 0u8;
        sub_410450(&mut out, &mut b, 6, 0, 0, 0, 0, 0);
        assert_eq!((out, b), (0, 0));
        let mut out = 7u32;
        let mut b = 0u8;
        sub_410450(&mut out, &mut b, 0, 0, 5, 0, 1, 0);
        assert_eq!((out, b), (1_093_664_768, 0x80));
        let mut out = 7u32;
        let mut b = 0u8;
        sub_410450(&mut out, &mut b, 0, 0, 5, 0, 1, 1);
        assert_eq!((out, b), (1_093_664_768, 0));
        let mut out = 7u32;
        let mut b = 0u8;
        sub_410450(&mut out, &mut b, 0, 0, 7, 0, 0, 0);
        assert_eq!(out, 0);
        let mut out = 7u32;
        let mut b = 0u8;
        sub_410450(&mut out, &mut b, 0, 0, 5, 1, 0, 0);
        assert_eq!(out, 0);
    }

    #[test]
    fn latch_condition_and_return_window_match_decompile() {
        let (mut f1716, mut f1720) = (0u32, 10u32);
        assert_eq!(sub_4175f0(100, 9, &mut f1716, &mut f1720, 3, 0.1), 1);
        assert_eq!((f1716, f1720), (0, 10));
        let (mut f1716, mut f1720) = (0u32, 10u32);
        assert_eq!(sub_4175f0(100, 9, &mut f1716, &mut f1720, 1, 0.1), 0);
        assert_eq!((f1716, f1720), (100, 9));
        let (mut f1716, mut f1720) = (0u32, 10u32);
        assert_eq!(sub_4175f0(100, 9, &mut f1716, &mut f1720, 3, 0.5), 0);
        assert_eq!((f1716, f1720), (100, 9));
        let (mut f1716, mut f1720) = (0u32, 10u32);
        assert_eq!(sub_4175f0(100, 9, &mut f1716, &mut f1720, -3, -0.5), 0);
        assert_eq!((f1716, f1720), (100, 9));
        let (mut f1716, mut f1720) = (0u32, 10u32);
        assert_eq!(sub_4175f0(100, 8, &mut f1716, &mut f1720, 99, 0.0), 0);
        assert_eq!((f1716, f1720), (100, 8));
        let (mut f1716, mut f1720) = (200u32, 10u32);
        assert_eq!(sub_4175f0(100, 11, &mut f1716, &mut f1720, 99, 0.0), 0);
        assert_eq!((f1716, f1720), (200, 10));
    }

    #[test]
    fn nearest_checkpoint_row_matches_decompile() {
        let rows = [
            [1.0f32, 0.0],
            [2.0, 0.0],
            [3.0, 0.0],
            [4.0, 0.0],
            [2.0, 0.0],
            [6.0, 0.0],
            [7.0, 0.0],
            [8.0, 0.0],
        ];
        assert_eq!(sub_438f10([0.0, 0.0], &rows), 0);
        assert_eq!(sub_438f10([2.1, 0.0], &rows), 4);
        let small = [[1.0f32, 0.0], [0.0, 0.0], [0.0, 0.0], [0.0, 0.0]];
        assert_eq!(sub_438f10([0.0, 0.0], &small), 0);
    }
}
