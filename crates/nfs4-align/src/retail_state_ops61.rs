//! Sixty-first small batch: matrix add, tint clamp, and two color-slot resets.

/// `sub_4406C0`: v(3) × matrix(3×3) + p0 → out(3).
pub fn sub_4406c0(v: &[f32; 9], m: &[f32; 9], p0: &[f32; 3], out: &mut [f32; 3]) {
    let v6 = v[0] * m[0] + v[1] * m[3] + v[2] * m[6];
    let v7 = v[0] * m[1] + v[1] * m[4] + v[2] * m[7];
    let v8 = v[0] * m[2] + v[1] * m[5] + v[2] * m[8];
    out[0] = p0[0] + v6;
    out[1] = p0[1] + v7;
    out[2] = p0[2] + v8;
}
/// `sub_47A650`: tint intensity math with integer rounding/clamp.
pub fn sub_47a650(a1: i32, a2: i32, a3: i32, a4: i32, a5: &mut i32, a6: &mut i32) -> i32 {
    *a6 = a2 * (255 - a3) / 255;
    let v6 = a1 / 2;
    let v8 = v6 * a3 / 255 + v6;
    *a5 = (a1 / 2 * a3 / 255 - a1 / 2 * a3 / -255) * (255 - a4) / 255 + a1 / 2 - a1 / 2 * a3 / 255;
    if *a5 >= v6 - v6 * a3 / 255 {
        if *a5 > v8 {
            *a5 = v8;
            return v6 * a3 / 255 + v6;
        }
        *a5
    } else {
        let result = v6 - v6 * a3 / 255;
        *a5 = result;
        result
    }
}
/// `sub_445E90`: reset 24 zero slots + 24 colors to -10526817, set next color,
/// advance cursor mod24. flag!=0→cursor0, return1.
pub fn sub_445e90(
    a1: u32,
    cursor: &mut i32,
    zeros: &mut [u32; 24],
    colors_a: &mut [u32; 24],
    colors_b: &mut [u32; 25],
) -> i32 {
    let v3;
    let result;
    if a1 != 0 {
        v3 = 0;
        result = 1;
    } else {
        for i in 0..24 {
            zeros[i] = 0;
            colors_a[i] = (-10_526_817i32) as u32;
        }
        let v4 = *cursor + 1;
        colors_b[v4 as usize] = (-14_737_569i32) as u32;
        v3 = v4 % 24;
        result = v3;
    }
    *cursor = v3;
    result
}
/// `sub_445FC0`: reset zero slots, mark symmetric colors at cursor and24−cursor,
/// cursor=(cursor+1)%12. flag!=0→cursor0, return1.
pub fn sub_445fc0(
    a1: u32,
    cursor: &mut i32,
    zeros: &mut [u32; 24],
    colors_a: &mut [u32; 24],
    colors_b: &mut [u32; 25],
) -> i32 {
    let v3;
    let result;
    if a1 != 0 {
        v3 = 0;
        result = 1;
    } else {
        zeros.fill(0);
        colors_a[*cursor as usize] = (-13_684_865i32) as u32;
        colors_b[(24 - *cursor) as usize] = (-13_684_865i32) as u32;
        v3 = (*cursor + 1) % 12;
        result = v3;
    }
    *cursor = v3;
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matrix_add_and_tint_clamp_match_decompile() {
        let v = [1.0f32, 2.0, 3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        let m = [1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let p = [10.0f32, 20.0, 30.0];
        let mut out = [0.0f32; 3];
        sub_4406c0(&v, &m, &p, &mut out);
        assert_eq!(out, [11.0, 22.0, 33.0]);
        let cases = [
            ((100, 50, 100, 100), (54, 30)),
            ((100, 50, 0, 100), (50, 50)),
            ((100, 50, 255, 100), (60, 0)),
            ((100, 50, 100, 0), (69, 30)),
            ((101, 50, 64, 128), (49, 37)),
        ];
        for ((a1, a2, a3, a4), (want5, want6)) in cases {
            let (mut a5, mut a6) = (0i32, 0i32);
            let r = sub_47a650(a1, a2, a3, a4, &mut a5, &mut a6);
            assert_eq!((a5, a6), (want5, want6));
            assert_eq!(r, want5);
        }
    }

    #[test]
    fn color_slot_resets_match_decompile() {
        let mut cursor = 0i32;
        let (mut zeros, mut ca) = ([9u32; 24], [9u32; 24]);
        let mut cb = [9u32; 25];
        assert_eq!(sub_445e90(0, &mut cursor, &mut zeros, &mut ca, &mut cb), 1);
        assert_eq!(cursor, 1);
        assert!(zeros.iter().all(|&v| v == 0));
        assert!(ca.iter().all(|&v| v == (-10_526_817i32) as u32));
        assert_eq!(cb[1], (-14_737_569i32) as u32);
        let mut cursor = 7i32;
        let (mut zeros, mut ca) = ([9u32; 24], [9u32; 24]);
        let mut cb = [9u32; 25];
        assert_eq!(sub_445e90(1, &mut cursor, &mut zeros, &mut ca, &mut cb), 1);
        assert_eq!(cursor, 0);
        assert_eq!((zeros[0], ca[0], cb[7]), (9, 9, 9));
        let mut cursor = 3i32;
        let (mut zeros, mut ca) = ([9u32; 24], [9u32; 24]);
        let mut cb = [9u32; 25];
        assert_eq!(sub_445fc0(0, &mut cursor, &mut zeros, &mut ca, &mut cb), 4);
        assert_eq!(cursor, 4);
        assert!(zeros.iter().all(|&v| v == 0));
        let c = (-13_684_865i32) as u32;
        assert_eq!(ca[3], c);
        assert_eq!(cb[21], c);
        let mut cursor = 3i32;
        assert_eq!(sub_445fc0(1, &mut cursor, &mut zeros, &mut ca, &mut cb), 1);
        assert_eq!(cursor, 0);
    }
}
