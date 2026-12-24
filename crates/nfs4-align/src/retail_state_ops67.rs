//! Sixty-seventh small batch: shadow swap, string-chain cost, group nearest row.

/// `sub_42E820`: toggle shadow copies; returns shadow_b (both branches).
pub fn sub_42e820(
    flag: &mut u8,
    mirror_a: &mut u32,
    mirror_b: &mut u32,
    shadow_a: &mut u32,
    shadow_b: &mut u32,
) -> u32 {
    let result;
    if *flag != 0 {
        *shadow_a = *mirror_a;
        result = *mirror_b;
        *mirror_a = 0;
        *shadow_b = *mirror_b;
        *mirror_b = 0;
        *flag = 0;
    } else {
        *mirror_a = *shadow_a;
        result = *shadow_b;
        *flag = 1;
        *mirror_b = *shadow_b;
    }
    result
}
/// `sub_431D40`: magic check then 16 + sum(len(name)+9) over chain names.
pub fn sub_431d40(magic: u32, names: &[&str]) -> i32 {
    if magic != 1_112_098_630 {
        return 0;
    }
    let mut v4 = 16i32;
    for s in names {
        v4 += s.len() as i32 + 9;
    }
    v4
}
/// `sub_431DA0`: sum next-node sizes; any zero size →0.
pub fn sub_431da0(sizes: &[u32]) -> i32 {
    let mut v4 = 0u32;
    for &sz in sizes {
        if sz == 0 {
            return 0;
        }
        v4 = v4.wrapping_add(sz);
    }
    v4 as i32
}
/// `sub_439D60`: nearest row index within [start, start+count), counting from1.
pub fn sub_439d60(point: [f32; 2], rows: &[[f32; 2]], start: usize, count: usize) -> i32 {
    let mut v6 = start as i32;
    let dx = point[0] - rows[start][0];
    let dz = point[1] - rows[start][1];
    let mut v8 = dz * dz + dx * dx;
    for i in 1..count {
        let v5 = start + i;
        let ax = point[0] - rows[v5][0];
        let az = point[1] - rows[v5][1];
        let d = az * az + ax * ax;
        if f64::from(d) < f64::from(v8) {
            v6 = v5 as i32;
            v8 = d;
        }
    }
    v6
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shadow_toggle_and_chain_cost_match_decompile() {
        let (mut flag, mut ma, mut mb, mut sa, mut sb) = (1u8, 10u32, 20u32, 0u32, 0u32);
        assert_eq!(
            sub_42e820(&mut flag, &mut ma, &mut mb, &mut sa, &mut sb),
            20
        );
        assert_eq!((flag, ma, mb, sa, sb), (0, 0, 0, 10, 20));
        assert_eq!(
            sub_42e820(&mut flag, &mut ma, &mut mb, &mut sa, &mut sb),
            20
        );
        assert_eq!((flag, ma, mb), (1, 10, 20));
        assert_eq!(sub_431d40(1_112_098_630, &["ab", "cde"]), 16 + 11 + 12);
        assert_eq!(sub_431d40(1, &["ab"]), 0);
        assert_eq!(sub_431d40(1_112_098_630, &[]), 16);
        assert_eq!(sub_431da0(&[10, 20]), 30);
        assert_eq!(sub_431da0(&[10, 0, 5]), 0);
        assert_eq!(sub_431da0(&[]), 0);
    }

    #[test]
    fn group_nearest_row_matches_decompile() {
        let rows = [
            [1.0f32, 0.0],
            [2.0, 0.0],
            [3.0, 0.0],
            [4.0, 0.0],
            [5.0, 0.0],
            [6.0, 0.0],
            [7.0, 0.0],
            [8.0, 0.0],
        ];
        assert_eq!(sub_439d60([2.1, 0.0], &rows, 0, 3), 1);
        assert_eq!(sub_439d60([0.0, 0.0], &rows, 0, 3), 0);
        assert_eq!(sub_439d60([5.1, 0.0], &rows, 3, 3), 4);
        assert_eq!(sub_439d60([9.0, 0.0], &rows, 0, 1), 0);
    }
}
