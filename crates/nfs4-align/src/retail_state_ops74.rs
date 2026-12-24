//! Seventy-fourth small batch: four affine inverse-transform variants and bounds.

/// Coefficient table for the affine inverse tests (globals 0x6813F4..).
pub struct AffineTables {
    pub m: [[f64; 3]; 3],
    pub c: [f64; 3],
}
fn transform(t: &AffineTables, a3: f64, a4: f64, a5: f64) -> [f64; 3] {
    [
        a3 * t.m[0][0] + a4 * t.m[0][1] + a5 * t.m[0][2] + t.c[0],
        a3 * t.m[1][0] + a4 * t.m[1][1] + a5 * t.m[1][2] + t.c[1],
        a3 * t.m[2][0] + a4 * t.m[2][1] + a5 * t.m[2][2] + t.c[2],
    ]
}
fn allowed(v: [f64; 3], bounds: &[f32]) -> bool {
    !(v[2] > f64::from(bounds[38])
        || -f64::from(bounds[38]) > v[2]
        || v[0] > f64::from(bounds[36])
        || -f64::from(bounds[36]) > v[0]
        || v[1] > f64::from(bounds[37])
        || -f64::from(bounds[37]) > v[1])
}
fn second(a: &[f32], a3: f64, a4: f64, a5: f64) -> [f32; 3] {
    let x = f64::from(a[13]) * f64::from(a[36]) * a4
        + f64::from(a[2])
        + f64::from(a[16]) * f64::from(a[37]) * a3
        + f64::from(a[19]) * f64::from(a[38]) * a5;
    let y = f64::from(a[14]) * f64::from(a[36]) * a4
        + f64::from(a[3])
        + f64::from(a[17]) * f64::from(a[37]) * a3
        + f64::from(a[20]) * f64::from(a[38]) * a5;
    let z = f64::from(a[15]) * f64::from(a[36]) * a4
        + f64::from(a[4])
        + f64::from(a[18]) * f64::from(a[37]) * a3
        + f64::from(a[21]) * f64::from(a[38]) * a5;
    [x as f32, y as f32, z as f32]
}
fn plain(a: &[f32], a3: f64, a4: f64, a5: f64) -> [f32; 3] {
    [
        (a4 * f64::from(a[13]) + a3 * f64::from(a[16]) + a5 * f64::from(a[19])) as f32,
        (a4 * f64::from(a[14]) + a3 * f64::from(a[17]) + a5 * f64::from(a[20])) as f32,
        (a4 * f64::from(a[15]) + a3 * f64::from(a[18]) + a5 * f64::from(a[21])) as f32,
    ]
}
/// `sub_459EE0`: bounds a1; pass→plain(a2)+second(a2), fail→None.
pub fn sub_459ee0(
    a1: &[f32],
    a2: &[f32],
    a3: i32,
    a4: i32,
    a5: i32,
    t: &AffineTables,
) -> Option<[f32; 6]> {
    let (x, y, z) = (f64::from(a3), f64::from(a4), f64::from(a5));
    let v = transform(t, x, y, z);
    if !allowed(v, a1) {
        return None;
    }
    let p = plain(a2, x, y, z);
    let s = second(a2, x, y, z);
    Some([p[0], p[1], p[2], s[0], s[1], s[2]])
}
/// `sub_45A210`: bounds a2; pass→−plain(a1)+second(a1), fail→None.
pub fn sub_45a210(
    a1: &[f32],
    a2: &[f32],
    a3: i32,
    a4: i32,
    a5: i32,
    t: &AffineTables,
) -> Option<[f32; 6]> {
    let (x, y, z) = (f64::from(a3), f64::from(a4), f64::from(a5));
    let v = transform(t, x, y, z);
    if !allowed(v, a2) {
        return None;
    }
    let p = plain(a1, x, y, z);
    let s = second(a1, x, y, z);
    Some([-p[0], -p[1], -p[2], s[0], s[1], s[2]])
}
/// `sub_45A550`: bounds a1; pass→second(a2) only.
pub fn sub_45a550(
    a1: &[f32],
    a2: &[f32],
    a3: i32,
    a4: i32,
    a5: i32,
    t: &AffineTables,
) -> Option<[f32; 3]> {
    let (x, y, z) = (f64::from(a3), f64::from(a4), f64::from(a5));
    let v = transform(t, x, y, z);
    if !allowed(v, a1) {
        return None;
    }
    Some(second(a2, x, y, z))
}
/// `sub_45A7E0`: bounds a2; pass→second(a1) only.
pub fn sub_45a7e0(
    a1: &[f32],
    a2: &[f32],
    a3: i32,
    a4: i32,
    a5: i32,
    t: &AffineTables,
) -> Option<[f32; 3]> {
    let (x, y, z) = (f64::from(a3), f64::from(a4), f64::from(a5));
    let v = transform(t, x, y, z);
    if !allowed(v, a2) {
        return None;
    }
    Some(second(a1, x, y, z))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arr() -> [f32; 39] {
        let mut a = [0f32; 39];
        a[2] = 10.0;
        a[3] = 20.0;
        a[4] = 30.0;
        for i in 0..9 {
            a[13 + i] = (i + 1) as f32;
        }
        a[36] = 20.0;
        a[37] = 20.0;
        a[38] = 20.0;
        a
    }

    #[test]
    fn affine_inverse_variants_match_decompile() {
        let t = AffineTables {
            m: [[2.0, 0.0, 0.0], [0.0, 3.0, 0.0], [0.0, 0.0, 4.0]],
            c: [1.0, 2.0, 3.0],
        };
        let a1 = arr();
        let a2 = arr();
        let out = sub_459ee0(&a1, &a2, 1, 2, 3, &t).unwrap();
        assert_eq!(out, [27.0, 33.0, 39.0, 550.0, 680.0, 810.0]);
        let out = sub_45a210(&a1, &a2, 1, 2, 3, &t).unwrap();
        assert_eq!(out, [-27.0, -33.0, -39.0, 550.0, 680.0, 810.0]);
        assert_eq!(
            sub_45a550(&a1, &a2, 1, 2, 3, &t),
            Some([550.0, 680.0, 810.0])
        );
        assert_eq!(
            sub_45a7e0(&a1, &a2, 1, 2, 3, &t),
            Some([550.0, 680.0, 810.0])
        );
    }

    #[test]
    fn affine_bounds_failures_match_decompile() {
        let t = AffineTables {
            m: [[2.0, 0.0, 0.0], [0.0, 3.0, 0.0], [0.0, 0.0, 4.0]],
            c: [1.0, 2.0, 3.0],
        };
        let a1 = arr();
        let mut a2 = arr();
        a2[36] = 2.5; // x coordinate 3 > 2.5 fails 45A210/45A7E0
        assert_eq!(sub_45a210(&a1, &a2, 1, 2, 3, &t), None);
        assert_eq!(sub_45a7e0(&a1, &a2, 1, 2, 3, &t), None);
        let mut bad1 = arr();
        bad1[38] = 14.0; // z 15 > 14 fails a1-bounded funcs
        assert_eq!(sub_459ee0(&bad1, &a2, 1, 2, 3, &t), None);
        assert_eq!(sub_45a550(&bad1, &a2, 1, 2, 3, &t), None);
        bad1[38] = -14.0; // -14 > 15 false? upper branch
        assert_eq!(sub_459ee0(&bad1, &a2, 1, 2, 3, &t), None);
    }
}
