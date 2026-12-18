//! Nineteenth small batch: weighted sums, lowercase loop, 4B2D60 state machine.

/// `sub_49C5F0`: outputs [8], [9], mean(sum0..3)*0.25, mean(sum4..7)*0.25.
pub fn sub_49c5f0(a1: &[f32; 10], a2: &mut f32, a3: &mut f32, a4: &mut f32, a5: &mut f32) {
    *a2 = a1[8];
    *a4 = a1[9];
    let v5 = 0.25f64;
    *a3 = ((a1[0] + a1[1] + a1[2] + a1[3]) as f64 * v5) as f32;
    let v6 = v5 * (a1[4] + a1[5] + a1[6] + a1[7]) as f64;
    *a5 = v6 as f32;
}
/// `sub_49DF30`: ASCII A-Z→lower, C0-DF→+32 until NUL; return index of NUL.
pub fn sub_49df30(bytes: &mut [u8]) -> usize {
    let mut i = 0usize;
    while bytes[i] != 0 {
        if (0x41..=0x5A).contains(&bytes[i]) || (0xC0..=0xDF).contains(&bytes[i]) {
            bytes[i] += 32;
        }
        i += 1;
    }
    i
}
/// `sub_49E880`: flag !=0 → two globals 2 else0.
pub fn sub_49e880(d7c3c10: u32, g3e20: &mut u32, g3dc0: &mut u32) {
    if d7c3c10 != 0 {
        *g3e20 = 2;
        *g3dc0 = 2;
    } else {
        *g3e20 = 0;
        *g3dc0 = 0;
    }
}
/// `sub_4B2D60`: four-way state selector from word90 and packed fields.
pub fn sub_4b2d60(word90: u16, f38: u32, f40: u32, f36: u32, f42: u32, a2: i32, a3: i32) -> i32 {
    if word90 == 1 {
        return 0;
    }
    if (f38 >> 16) as i32 + (f40 >> 16) as i32 - 30 > a2 {
        return 0;
    }
    let v4 = (f36 >> 16) as i32;
    if v4 + 25 > a3 {
        return 1;
    }
    if (f42 >> 16) as i32 + v4 - 25 <= a3 {
        return 3;
    }
    2
}
/// `sub_44E0D0`: periodic result[61] computation with signed result[128] gate.
pub fn sub_44e0d0(result: &mut [i32; 129], d7c4cf0: u32, d65a9d0: i32, period_out: &mut i32) {
    let v1 = d65a9d0;
    if result[128] <= 0 {
        let v2 = if d7c4cf0 != 0 {
            d65a9d0.wrapping_sub(result[62])
        } else {
            result[62]
        };
        result[61] = v2.wrapping_add(d65a9d0.wrapping_mul(result[127]));
    } else {
        result[61] = 0;
    }
    *period_out = v1;
}
/// `sub_40A4C0`: read dword at off_5ABC80 + 8*idx (u32 table index 2*idx).
pub fn sub_40a4c0(idx: usize, table: &[u32]) -> u32 {
    table[2 * idx]
}
/// `sub_40A4E0`: read dword_5ABC94[8*idx].
pub fn sub_40a4e0(idx: usize, table: &[u32]) -> u32 {
    table[8 * idx]
}
/// `sub_47D4C0`: period selection with globals 7C4BF4/7C4C9C and table.
pub fn sub_47d4c0(d7c4bf4: u32, d7c4c9c: u32, table: &[u32], g68c810: &mut u32) -> u32 {
    if d7c4bf4 != 0 && d7c4bf4 <= 2 {
        *g68c810 = d7c4c9c.wrapping_add(table[d7c4bf4 as usize]);
        d7c4c9c
    } else {
        *g68c810 = table[d7c4bf4 as usize];
        d7c4bf4
    }
}
/// `sub_47F180`: selector pointer lookup 0/none, 1/476a, 2/4792, else none.
pub fn sub_47f180(a1: u32, word476a: u32, word4792: u32) -> Option<u32> {
    match a1 {
        0 => None,
        1 => Some(word476a),
        2 => Some(word4792),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weighted_sum_lowercase_and_state_selector_match_decompile() {
        let a = [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
        let (mut o2, mut o3, mut o4, mut o5) = (0.0f32, 0.0, 0.0, 0.0);
        sub_49c5f0(&a, &mut o2, &mut o3, &mut o4, &mut o5);
        assert_eq!((o2, o4), (9.0, 10.0));
        assert_eq!(o3, 2.5);
        assert_eq!(o5, 6.5);
        let mut s = *b"ABC\xc0 9\0";
        assert_eq!(sub_49df30(&mut s), 6);
        assert_eq!(&s[..6], b"abc\xe0 9");
        let (mut g1, mut g2) = (7u32, 8u32);
        sub_49e880(1, &mut g1, &mut g2);
        assert_eq!((g1, g2), (2, 2));
        sub_49e880(0, &mut g1, &mut g2);
        assert_eq!((g1, g2), (0, 0));
        // word90=1 short-circuits.
        assert_eq!(sub_4b2d60(1, 0, 0, 0, 0, 0, 0), 0);
        // f38>>16=20, f40>>16=40 => 20+40-30=30; a2=30 passes.
        // f36>>16=10 =>10+25=35 > a3=30 =>1.
        assert_eq!(sub_4b2d60(0, 20 << 16, 40 << 16, 10 << 16, 0, 30, 30), 1);
        // a3=40: 35>40 false. f42>>16=70 =>70+10-25=55 >40 =>2.
        assert_eq!(
            sub_4b2d60(0, 20 << 16, 40 << 16, 10 << 16, 70 << 16, 30, 40),
            2
        );
        // a3=55: 55<=55 =>3.
        assert_eq!(
            sub_4b2d60(0, 20 << 16, 40 << 16, 10 << 16, 70 << 16, 30, 55),
            3
        );
        assert_eq!(
            sub_4b2d60(0, 20 << 16, 40 << 16, 10 << 16, 70 << 16, 29, 55),
            0
        );
    }

    #[test]
    fn periodic_table_and_pointer_selector_match_decompile() {
        let mut r = [0i32; 129];
        r[128] = -1;
        r[62] = 30;
        r[127] = 2;
        let mut p = 0;
        sub_44e0d0(&mut r, 1, 100, &mut p);
        assert_eq!(r[61], 270);
        assert_eq!(p, 100);
        let mut r = [0i32; 129];
        r[128] = 0;
        r[62] = 30;
        r[127] = 2;
        sub_44e0d0(&mut r, 0, 100, &mut p);
        assert_eq!(r[61], 230);
        let mut r = [0i32; 129];
        r[128] = 1;
        r[61] = 9;
        sub_44e0d0(&mut r, 0, 100, &mut p);
        assert_eq!(r[61], 0);
        let mut t = [0u32; 24];
        t[2] = 111;
        t[8] = 222;
        assert_eq!(sub_40a4c0(1, &t), 111);
        assert_eq!(sub_40a4e0(1, &t), 222);
        let table = [10u32, 20, 30, 40];
        let mut g = 0u32;
        assert_eq!(sub_47d4c0(0, 7, &table, &mut g), 0);
        assert_eq!(g, 10);
        assert_eq!(sub_47d4c0(2, 7, &table, &mut g), 7);
        assert_eq!(g, 37);
        assert_eq!(sub_47d4c0(3, 7, &table, &mut g), 3);
        assert_eq!(g, 40);
        assert_eq!(sub_47f180(0, 11, 22), None);
        assert_eq!(sub_47f180(1, 11, 22), Some(11));
        assert_eq!(sub_47f180(2, 11, 22), Some(22));
        assert_eq!(sub_47f180(3, 11, 22), None);
    }
}
