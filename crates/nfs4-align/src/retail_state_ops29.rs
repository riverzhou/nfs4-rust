//! Twenty-ninth small batch: range-reward counters and modulo helpers.

/// `sub_403C50` / `sub_418F60`: in-range check rewards 100 to A0 (f>=7) or 98;
/// outside range rewards 100 to 9C.
pub fn sub_403c50(a68: i32, a72: i32, f1476: i32, g9c: &mut u32, g98: &mut u32, ga0: &mut u32) {
    if 6 - a68 <= f1476 && a72 + 7 >= f1476 {
        if f1476 >= 7 {
            *ga0 = ga0.wrapping_add(100);
        } else {
            *g98 = g98.wrapping_add(100);
        }
    } else {
        *g9c = g9c.wrapping_add(100);
    }
}
pub fn sub_418f60(a68: i32, a72: i32, f1476: i32, g9c: &mut u32, g98: &mut u32, ga0: &mut u32) {
    sub_403c50(a68, a72, f1476, g9c, g98, ga0);
}
/// `sub_410510`: equality boundaries reward 150 to 9C; else 150 to A0/98.
pub fn sub_410510(a68: i32, a72: i32, f1476: i32, g9c: &mut u32, g98: &mut u32, ga0: &mut u32) {
    if f1476 == 6 - a68 || f1476 == a72 + 7 {
        *g9c = g9c.wrapping_add(150);
    } else if f1476 >= 7 {
        *ga0 = ga0.wrapping_add(150);
    } else {
        *g98 = g98.wrapping_add(150);
    }
}
/// `sub_41EBC0`: v7=word6 if 0<w<=400 else6; v6=a3/v7；
/// if a2==2 && word4-1<=v6→-1 else v6%(word4-1).
pub fn sub_41ebc0(word6: u16, word4: u16, a2: i32, a3: i32) -> i32 {
    let v7 = if word6 != 0 && word6 <= 400 {
        i32::from(word6)
    } else {
        6
    };
    let v6 = a3 / v7;
    if a2 == 2 && i32::from(word4) - 1 <= v6 {
        -1
    } else {
        v6 % (i32::from(word4) - 1)
    }
}
/// `sub_41F010`: elapsed/v7 % (word4-1) written to outs; returns 0 if a3 ptr.
pub fn sub_41f010(
    word6: u16,
    word4: u16,
    elapsed: i32,
    out_mod: &mut i32,
    out_den: &mut i32,
) -> usize {
    let v5 = if word6 != 0 && word6 <= 400 {
        i32::from(word6)
    } else {
        6
    };
    let den = i32::from(word4) - 1;
    *out_mod = (elapsed / v5) % den;
    *out_den = den;
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn range_reward_counters_match_decompile() {
        let (mut g9c, mut g98, mut ga0) = (0u32, 0u32, 0u32);
        // a68=1 => lower=5; a72=20 => upper=27; f=10 in range, >=7 => ga0+100.
        sub_403c50(1, 20, 10, &mut g9c, &mut g98, &mut ga0);
        assert_eq!((g9c, g98, ga0), (0, 0, 100));
        sub_403c50(1, 20, 5, &mut g9c, &mut g98, &mut ga0);
        assert_eq!((g9c, g98, ga0), (0, 100, 100));
        sub_403c50(1, 20, 28, &mut g9c, &mut g98, &mut ga0);
        assert_eq!((g9c, g98, ga0), (100, 100, 100));
        sub_418f60(1, 20, 27, &mut g9c, &mut g98, &mut ga0);
        assert_eq!(ga0, 200);
        let (mut g9c, mut g98, mut ga0) = (0u32, 0u32, 0u32);
        sub_410510(1, 20, 5, &mut g9c, &mut g98, &mut ga0);
        assert_eq!((g9c, g98, ga0), (150, 0, 0));
        sub_410510(1, 20, 27, &mut g9c, &mut g98, &mut ga0);
        assert_eq!(g9c, 300);
        sub_410510(1, 20, 10, &mut g9c, &mut g98, &mut ga0);
        assert_eq!(ga0, 150);
        sub_410510(1, 20, 6, &mut g9c, &mut g98, &mut ga0);
        assert_eq!(g98, 150);
    }

    #[test]
    fn modulo_and_elapsed_helpers_match_decompile() {
        assert_eq!(sub_41ebc0(5, 10, 0, 12), 2);
        assert_eq!(sub_41ebc0(0, 10, 0, 12), 2); // default v7=6: 12/6=2 %9=2
        assert_eq!(sub_41ebc0(500, 10, 1, 12), 2); // >400 default6
        assert_eq!(sub_41ebc0(5, 10, 2, 12), 2); // v6=2, word4-1=9<=2 false ->2
        assert_eq!(sub_41ebc0(5, 10, 2, 45), -1); // v6=9,9<=9=>-1
        let (mut m, mut d) = (0i32, 0i32);
        assert_eq!(sub_41f010(5, 10, 12, &mut m, &mut d), 0);
        assert_eq!((m, d), (2, 9));
        assert_eq!(sub_41f010(0, 10, 12, &mut m, &mut d), 0);
        assert_eq!((m, d), (2, 9));
    }
}
