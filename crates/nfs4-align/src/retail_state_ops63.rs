//! Sixty-third small batch: timed mode cycling, wrap ranges, selector and ratio.

/// `sub_41BB30`: set flag bit8/deadline now+64 and cycle mode 0→1→2→0.
pub fn sub_41bb30(flag1448: &mut u8, deadline: &mut u32, mode: &mut u32, now: u32) -> u32 {
    *flag1448 |= 8;
    *deadline = now + 64;
    let v1 = *mode;
    *mode = if v1 == 0 {
        1
    } else if v1 <= 1 {
        2
    } else {
        0
    };
    *mode
}
/// `sub_41BBC0`: when flag bit8 set and now>deadline, clear flag and step mode
/// back (0→0; 1→0; 2→1).
pub fn sub_41bbc0(flag1448: &mut u8, deadline: u32, mode: &mut u32, now: u32) {
    if *flag1448 & 8 != 0 && now > deadline {
        *flag1448 &= !8;
        if *mode == 1 {
            *mode = 0;
        } else if *mode == 2 {
            *mode = 1;
        }
    }
}
/// `sub_41D960`: cyclic inclusive range predicate.
pub fn sub_41d960(a1: i32, a2: i32, a3: i32, period: i32) -> i32 {
    let v3 = a3 + a2;
    let mut v4 = v3;
    if a3 < 0 {
        if v3 < 0 {
            v4 += period;
        }
    } else if v3 >= period {
        v4 -= period;
    }
    if v4 >= a2 {
        i32::from(a1 >= a2 && a1 <= v4)
    } else {
        i32::from(a1 >= a2 || a1 <= v4)
    }
}
/// `sub_42C5E0`: selector/color cache with 7-bit ramp cap; 8/9 bypass cache.
pub fn sub_42c5e0(a1: usize, a2: u32, a3: i32, cache: &mut [u8], mirror: &[u32]) -> i32 {
    if a1 == 8 || a1 == 9 {
        let v = 127 * a3 / 655360;
        return if v <= 127 { v } else { 127 };
    }
    let v4 = mirror[a1];
    if v4 == a2 {
        return i32::from(cache[a1]);
    }
    let v = 127 * a3 / 655360;
    let v5 = if v <= 127 { v } else { 127 };
    cache[a1] = v5 as u8;
    v5
}
/// `sub_42E5A0`: select row byte82/83 by selector/range/time ladder.
pub fn sub_42e5a0(selector: u32, f248: i32, f1476: i32, row82: u8, row83: u8) -> u8 {
    if selector == 12 && (652..=696).contains(&f248) {
        return if f1476 > 7 { row83 } else { row82 };
    }
    if (selector == 12 && (1229..=1264).contains(&f248))
        || (selector == 16 && (1339..=1371).contains(&f248))
    {
        return if f1476 > 5 { row83 } else { row82 };
    }
    row82.max(row83)
}
/// `sub_43C150`: ratio from lane object field84; 0→1.0; zero magnitude→1.0.
pub fn sub_43c150(
    first: u32,
    lane: u32,
    primary: &[Option<f32>; 2],
    secondary: &[Option<f32>; 2],
) -> f64 {
    if first != 0 {
        return 1.0;
    }
    let idx = lane as usize;
    let value = primary[idx].or(secondary[idx]).unwrap_or(0.0);
    if value.to_bits() & 0x7FFF_FFFF == 0 {
        1.0
    } else {
        f64::from(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mode_cycle_wrap_range_and_ramp_match_decompile() {
        let (mut flag, mut deadline, mut mode) = (0u8, 0u32, 0u32);
        assert_eq!(sub_41bb30(&mut flag, &mut deadline, &mut mode, 100), 1);
        assert_eq!((flag, deadline, mode), (8, 164, 1));
        assert_eq!(sub_41bb30(&mut flag, &mut deadline, &mut mode, 200), 2);
        assert_eq!(sub_41bb30(&mut flag, &mut deadline, &mut mode, 300), 0);
        let (mut flag, mut mode) = (8u8, 2u32);
        sub_41bbc0(&mut flag, 100, &mut mode, 100);
        assert_eq!((flag, mode), (8, 2));
        sub_41bbc0(&mut flag, 100, &mut mode, 101);
        assert_eq!((flag, mode), (0, 1));
        let (mut flag, mut mode) = (8u8, 1u32);
        sub_41bbc0(&mut flag, 100, &mut mode, 102);
        assert_eq!((flag, mode), (0, 0));
        assert_eq!(sub_41d960(95, 90, 20, 100), 1);
        assert_eq!(sub_41d960(5, 90, 20, 100), 1);
        assert_eq!(sub_41d960(50, 90, 20, 100), 0);
        assert_eq!(sub_41d960(15, 10, 20, 100), 1);
        assert_eq!(sub_41d960(5, 10, 20, 100), 0);
        assert_eq!(sub_41d960(95, 10, -20, 100), 0);
        assert_eq!(sub_41d960(50, 10, -20, 100), 1);
        let mut cache = [0u8; 4];
        let mirror = [0u32, 7, 0, 0];
        cache[1] = 55;
        assert_eq!(sub_42c5e0(1, 7, 12345, &mut cache, &mirror), 55);
        assert_eq!(sub_42c5e0(1, 8, 65536, &mut cache, &mirror), 12);
        assert_eq!(cache[1], 12);
        assert_eq!(sub_42c5e0(8, 0, 1310720, &mut cache, &mirror), 127);
        assert_eq!(sub_42c5e0(1, 8, 1310720, &mut cache, &mirror), 127);
    }

    #[test]
    fn selector_and_lane_ratio_match_decompile() {
        assert_eq!(sub_42e5a0(12, 652, 8, 10, 20), 20);
        assert_eq!(sub_42e5a0(12, 652, 7, 10, 20), 10);
        assert_eq!(sub_42e5a0(12, 1229, 6, 10, 20), 20);
        assert_eq!(sub_42e5a0(12, 1264, 5, 10, 20), 10);
        assert_eq!(sub_42e5a0(16, 1339, 6, 10, 20), 20);
        assert_eq!(sub_42e5a0(16, 1371, 5, 10, 20), 10);
        assert_eq!(sub_42e5a0(1, 0, 0, 10, 20), 20);
        assert_eq!(sub_42e5a0(12, 652, 0, 30, 10), 30);
        let primary = [Some(2.5f32), None];
        let secondary = [Some(99.0), Some(3.5)];
        assert_eq!(sub_43c150(1, 1, &primary, &secondary), 1.0);
        assert_eq!(sub_43c150(0, 1, &primary, &secondary), 3.5);
        assert_eq!(sub_43c150(0, 0, &primary, &secondary), 2.5);
        let zero = [Some(0.0f32), Some(-0.0)];
        assert_eq!(sub_43c150(0, 1, &zero, &secondary), 1.0);
        let negative = [Some(-2.5f32), None];
        assert_eq!(sub_43c150(0, 0, &negative, &secondary), -2.5);
    }
}
