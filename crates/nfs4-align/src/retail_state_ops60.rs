//! Sixtieth small batch: min-depth class, occupancy, time/segment indexing, interning.

/// `sub_469940`: min of 4 floats at +8 → >9⇒0, ≤6⇒2, else1.
pub fn sub_469940(four: [f32; 4]) -> i32 {
    let v5 = four.into_iter().fold(f32::INFINITY, f32::min);
    if f64::from(v5) > 9.0 {
        return 0;
    }
    if f64::from(v5) <= 6.0 {
        return 2;
    }
    1
}
/// `sub_477590`: slot usage check (flag1 38 slots with limit; else 19 slots).
pub fn sub_477590(flag: u32, arr38: &[u32; 38], arr19: &[u32; 19], limit: u32) -> i32 {
    if flag == 1 {
        for i in 0..38 {
            if arr38[i] as u8 == 0 && (i as u32) < limit {
                return 0;
            }
        }
        return 1;
    }
    for j in 0..19 {
        if arr19[j] as u8 == 0 {
            return 0;
        }
    }
    1
}
/// `sub_489C70`: range and segment index ((a2−v6)/divisor).
pub fn sub_489c70(f12: u32, f88: u32, a2: i32, byte11: u8, v5_field4: i32, divisor: u32) -> i32 {
    let v2 = (f12 as i32) >> 16;
    if v2 > a2 {
        return -1;
    }
    if ((f88 as i32) >> 16) + v2 < a2 {
        return -1;
    }
    let mut v6 = v2;
    if byte11 & 2 == 0 {
        v6 += v5_field4;
    }
    if a2 - v6 >= 0 {
        (a2 - v6) / divisor as i32
    } else {
        -1
    }
}
/// `sub_489D20`: linked segment lookup over (length at +16), gap1, from low.
pub fn sub_489d20(low: i32, high: i32, a2: i32, lengths: &[i32]) -> i32 {
    if low <= a2 && high + low >= a2 {
        let mut v7 = low;
        for (k, &len) in lengths.iter().enumerate() {
            if a2 > v7 && v7 + len > a2 {
                return k as i32;
            }
            v7 += len + 1;
        }
    }
    -1
}
/// `sub_48E570`: append string+NUL to 64KiB pool if it fits; return start offset.
pub fn sub_48e570(s: &[u8], buf: &mut [u8], used: &mut usize) -> Option<usize> {
    if s.len() + 1 + *used >= 0x10000 {
        return None;
    }
    let start = *used;
    buf[start..start + s.len()].copy_from_slice(s);
    buf[start + s.len()] = 0;
    *used += s.len() + 1;
    Some(start)
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimerWrapState {
    pub byte11: u8,
    pub byte8: u8,
    pub count88: i32,
    pub counter: u32,
    pub rate: f32,
}
/// `sub_46F960`: accumulate time into counter mod count, optional wrap/pend flags.
pub fn sub_46f960(st: &mut TimerWrapState, a2: &mut f32) -> i32 {
    if (st.byte11 as i8) >= 0 && st.count88 != 0 {
        let v3 = st.counter;
        let step = 1.0f32 / st.rate;
        while *a2 > step {
            st.counter = st.counter.wrapping_add(1);
            *a2 -= step;
        }
        st.counter %= st.count88 as u32;
        if (v3 > st.counter || st.count88 - 1 == v3 as i32 && v3 != st.counter)
            && st.byte11 & 0x40 != 0
        {
            if st.byte11 & 0x20 != 0 {
                st.counter = (st.count88 - 1) as u32;
            } else {
                st.counter = 0;
            }
            if st.byte11 & 0x10 != 0 {
                st.byte8 |= 0x80;
            }
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn depth_class_and_occupancy_match_decompile() {
        assert_eq!(sub_469940([10.0, 8.0, 9.5, 7.0]), 1);
        assert_eq!(sub_469940([10.0, 9.5, 9.2, 9.1]), 0);
        assert_eq!(sub_469940([10.0, 8.0, 6.0, 7.0]), 2);
        assert_eq!(sub_469940([6.1, 7.0, 9.0, 8.0]), 1);
        let mut a38 = [1u32; 38];
        let a19 = [1u32; 19];
        a38[3] = 0x100; // low byte0
        assert_eq!(sub_477590(1, &a38, &a19, 5), 0);
        assert_eq!(sub_477590(1, &a38, &a19, 2), 1);
        let mut a19b = [1u32; 19];
        a19b[10] = 0x200;
        assert_eq!(sub_477590(0, &a38, &a19b, 5), 0);
        assert_eq!(sub_477590(0, &a38, &a19, 5), 1);
    }

    #[test]
    fn segment_lookup_and_string_interning_match_decompile() {
        assert_eq!(sub_489c70(2 << 16, 10 << 16, 8, 2, 1, 3), 2);
        assert_eq!(sub_489c70(2 << 16, 10 << 16, 8, 0, 1, 3), 1);
        assert_eq!(sub_489c70(2 << 16, 10 << 16, 1, 0, 1, 3), -1);
        assert_eq!(sub_489c70(2 << 16, 10 << 16, 13, 0, 1, 3), -1);
        assert_eq!(sub_489c70(2 << 16, 10 << 16, 8, 0, 20, 3), -1);
        let lens = [3, 4];
        assert_eq!(sub_489d20(2, 10, 4, &lens), 0);
        assert_eq!(sub_489d20(2, 10, 8, &lens), 1);
        assert_eq!(sub_489d20(2, 10, 5, &lens), -1);
        assert_eq!(sub_489d20(2, 3, 8, &lens), -1);
        let mut buf = vec![0u8; 0x10000];
        let mut used = 0usize;
        assert_eq!(sub_48e570(b"abc", &mut buf, &mut used), Some(0));
        assert_eq!((used, buf[0], buf[3]), (4, b'a', 0));
        assert_eq!(sub_48e570(b"z", &mut buf, &mut used), Some(4));
        assert_eq!((used, buf[4], buf[5]), (6, b'z', 0));
        let mut used = 65532usize;
        assert_eq!(sub_48e570(b"abc", &mut buf, &mut used), None);
        assert_eq!(used, 65532);
    }

    #[test]
    fn timer_accumulate_and_wrap_flags_match_decompile() {
        let mut st = TimerWrapState {
            byte11: 0,
            byte8: 0,
            count88: 5,
            counter: 0,
            rate: 2.0,
        };
        let mut a2 = 1.4f32;
        assert_eq!(sub_46f960(&mut st, &mut a2), 0);
        assert_eq!(st.counter, 2);
        assert!((a2 - 0.4).abs() < 1e-6);
        let mut st = TimerWrapState {
            byte11: 0x40,
            byte8: 0,
            count88: 5,
            counter: 4,
            rate: 2.0,
        };
        let mut a2 = 1.4f32;
        sub_46f960(&mut st, &mut a2);
        assert_eq!((st.counter, st.byte8), (0, 0));
        let mut st = TimerWrapState {
            byte11: 0x40 | 0x20 | 0x10,
            byte8: 0,
            count88: 5,
            counter: 4,
            rate: 2.0,
        };
        let mut a2 = 1.4f32;
        sub_46f960(&mut st, &mut a2);
        assert_eq!((st.counter, st.byte8), (4, 0x80));
        let mut st = TimerWrapState {
            byte11: 0x80,
            byte8: 0,
            count88: 5,
            counter: 0,
            rate: 2.0,
        };
        let mut a2 = 1.4f32;
        sub_46f960(&mut st, &mut a2);
        assert_eq!((st.counter, a2), (0, 1.4));
    }
}
