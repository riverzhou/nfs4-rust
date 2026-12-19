//! Hundred-and-fifty-third small batch: 9 pure bit-summary, angle-wrap and table helpers.

/// `sub_56DAF0`: expand sign+7 bits of a1 into 8 bytes of a2; return a3+8 (index8).
pub fn sub_56daf0(a1: u8, a2: u8, a3: &mut [u8; 8]) -> usize {
    if (a1 as i8) < 0 {
        a3[0] = a2;
    }
    for bit in 0..7 {
        if a1 & (0x40 >> bit) != 0 {
            a3[bit + 1] = a2;
        }
    }
    8
}
/// `sub_4E9D20`: signed angle difference in [-512,512] with special branches.
pub fn sub_4e9d20(a1: i32, a2: i32) -> i32 {
    if a1 >= 0 {
        if a2 < 0 {
            let mut v4 = a1 - a2;
            if v4 > 512 {
                v4 -= 1024;
            }
            return v4;
        }
        a1 - a2
    } else if a2 < 0 {
        a1 - a2
    } else if a2 - a1 > 512 {
        1024 - (a2 - a1)
    } else {
        a1 - a2
    }
}
/// `sub_4EEBA0`: floor-to-power-of-two bucket with early return a2 when a1>a2.
pub fn sub_4eeba0(a1: i32, a2: i32) -> i32 {
    if a1 > a2 {
        return a2;
    }
    if a1 >= 256 {
        256
    } else if a1 >= 128 {
        128
    } else if a1 >= 64 {
        64
    } else if a1 >= 32 {
        32
    } else if a1 >= 16 {
        16
    } else if a1 >= 8 {
        8
    } else if a1 >= 4 {
        4
    } else if a1 < 2 {
        1
    } else {
        2
    }
}
/// `sub_5336C0`: clamp a1=min(a1,a2), then floor-to-power-of-two bucket.
pub fn sub_5336c0(mut a1: i32, a2: i32) -> i32 {
    if a1 > a2 {
        a1 = a2;
    }
    if a1 >= 256 {
        256
    } else if a1 >= 128 {
        128
    } else if a1 >= 64 {
        64
    } else if a1 >= 32 {
        32
    } else if a1 >= 16 {
        16
    } else if a1 >= 8 {
        8
    } else if a1 >= 4 {
        4
    } else if a1 < 2 {
        1
    } else {
        2
    }
}
/// `sub_42CA90`: class/type code mapping table with default44.
pub fn sub_42ca90(a1: i32, a2: i32) -> i32 {
    let mut v3 = 44;
    if a1 == 6 && a2 == 1 {
        v3 = 42;
    }
    if a1 == 6 && a2 == 2 {
        v3 = 47;
    }
    if a1 == 6 && a2 == 3 {
        v3 = 45;
    }
    if a1 == 6 && a2 == 4 {
        v3 = 46;
    }
    if a1 == 6 && a2 == 16 {
        v3 = 43;
    }
    if a1 == 6 && a2 == 17 {
        v3 = 44;
    }
    if a1 == 5 && (a2 == 1 || a2 == 7 || a2 == 16) {
        v3 = 40;
    }
    if a1 == 6 && a2 == 7 {
        v3 = 41;
    }
    if a1 == 5 && a2 == 17 {
        return 44;
    }
    v3
}
/// `sub_46FAC0`: ensure three slots in0..9 are pairwise distinct; return slot2.
pub fn sub_46fac0(slots: &mut [i32; 3]) -> i32 {
    while slots[0] == slots[1] || slots[0] == slots[2] {
        slots[0] += 1;
        if slots[0] > 9 {
            slots[0] = 0;
        }
    }
    while slots[1] == slots[0] || slots[1] == slots[2] {
        slots[1] += 1;
        if slots[1] > 9 {
            slots[1] = 0;
        }
    }
    loop {
        let result = slots[2];
        if slots[2] != slots[0] && slots[2] != slots[1] {
            return result;
        }
        slots[2] += 1;
        if slots[2] > 9 {
            slots[2] = 0;
        }
    }
}
/// `sub_567C00`: pool live slot's byte2 query-and-clear; invalid/dead/zero→0.
pub fn sub_567c00(a1: u32, pool: &mut [u8], capacity: i32) -> u32 {
    if pool.is_empty() {
        return 0;
    }
    let v1 = (!a1) as i32;
    if v1 < 0 || v1 >= capacity {
        return 0;
    }
    let base = 32 * v1 as usize;
    if pool[base] == 0 {
        return 0;
    }
    let v3 = u32::from(pool[base + 2]);
    if v3 != 0 {
        pool[base + 2] = 0;
    }
    v3
}
/// `sub_559660`: copy inet_ntoa NUL string pairwise into out (same bytes);
/// if a2 present store swapped u16 port; return1.
pub fn sub_559660(src: &[u8], out: &mut [u8], port: Option<&mut u16>, port_value: u16) -> i32 {
    let mut i = 0usize;
    loop {
        let v6 = src[i];
        out[i] = v6;
        if v6 == 0 {
            break;
        }
        let v7 = src[i + 1];
        out[i + 1] = v7;
        i += 2;
        if v7 == 0 {
            break;
        }
    }
    if let Some(p) = port {
        *p = port_value.swap_bytes();
    }
    1
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry5193 {
    pub word0: u32,
    pub a: u32,
    pub b: u32,
    pub word3: u32,
}
/// `sub_5193E0`: if present&&count!=0: find first entry with a==a2,b==a3,
/// shift following entries left 16B; write sentinel32766 to word0 at old
/// entries[count]; decrement count. Return value is original result pointer (unchanged).
pub fn sub_5193e0(
    result_present: bool,
    count: &mut i32,
    entries: &mut [Entry5193],
    a2: u32,
    a3: u32,
) {
    if !result_present || *count == 0 {
        return;
    }
    let n = *count as usize;
    if let Some(i) = (0..n).find(|&i| entries[i].a == a2 && entries[i].b == a3) {
        for j in i..n - 1 {
            entries[j] = entries[j + 1];
        }
    }
    entries[n].word0 = 32766;
    *count -= 1;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bit_expansion_angle_and_bucket_helpers_match_decompile() {
        let mut out = [0u8; 8];
        assert_eq!(sub_56daf0(0x80, 7, &mut out), 8);
        assert_eq!(out, [7, 0, 0, 0, 0, 0, 0, 0]);
        let mut out = [0u8; 8];
        sub_56daf0(0x41, 9, &mut out);
        assert_eq!(out, [0, 9, 0, 0, 0, 0, 0, 9]);
        let mut out = [0u8; 8];
        sub_56daf0(0xFF, 3, &mut out);
        assert_eq!(out, [3; 8]);
        assert_eq!(sub_4e9d20(100, 20), 80);
        assert_eq!(sub_4e9d20(100, -50), 150);
        assert_eq!(sub_4e9d20(600, -100), -324);
        assert_eq!(sub_4e9d20(-100, -200), 100);
        assert_eq!(sub_4e9d20(-100, 200), -300);
        assert_eq!(sub_4e9d20(-100, 600), 324);
        assert_eq!(sub_4eeba0(5, 10), 4);
        assert_eq!(sub_4eeba0(7, 6), 6);
        assert_eq!(sub_4eeba0(0, 10), 1);
        assert_eq!(sub_4eeba0(3, 10), 2);
        assert_eq!(sub_4eeba0(257, 1000), 256);
        assert_eq!(sub_5336c0(5, 10), 4);
        assert_eq!(sub_5336c0(7, 6), 4);
        assert_eq!(sub_5336c0(300, 100), 64);
        assert_eq!(sub_5336c0(0, 10), 1);
    }

    #[test]
    fn code_mapping_distinct_slots_pool_and_list_helpers_match_decompile() {
        assert_eq!(sub_42ca90(6, 1), 42);
        assert_eq!(sub_42ca90(6, 2), 47);
        assert_eq!(sub_42ca90(6, 3), 45);
        assert_eq!(sub_42ca90(6, 4), 46);
        assert_eq!(sub_42ca90(6, 16), 43);
        assert_eq!(sub_42ca90(6, 17), 44);
        assert_eq!(sub_42ca90(5, 1), 40);
        assert_eq!(sub_42ca90(5, 7), 40);
        assert_eq!(sub_42ca90(5, 16), 40);
        assert_eq!(sub_42ca90(6, 7), 41);
        assert_eq!(sub_42ca90(5, 17), 44);
        assert_eq!(sub_42ca90(9, 9), 44);
        let mut s = [0, 0, 0];
        assert_eq!(sub_46fac0(&mut s), 0);
        assert_eq!(s, [1, 2, 0]);
        let mut s = [9, 9, 9];
        assert_eq!(sub_46fac0(&mut s), 9);
        assert_eq!(s, [0, 1, 9]);
        let mut s = [3, 4, 5];
        assert_eq!(sub_46fac0(&mut s), 5);
        assert_eq!(s, [3, 4, 5]);
        let mut pool = vec![0u8; 96];
        pool[32] = 1;
        pool[34] = 7;
        let live = !1u32;
        assert_eq!(sub_567c00(live, &mut pool, 3), 7);
        assert_eq!(pool[34], 0);
        assert_eq!(sub_567c00(live, &mut pool, 3), 0);
        assert_eq!(sub_567c00(0, &mut pool, 3), 0);
        let src = b"1.2.3.4\0";
        let mut out = [0u8; 10];
        let mut port = 0u16;
        assert_eq!(sub_559660(src, &mut out, Some(&mut port), 0x1234), 1);
        assert_eq!(&out[..8], src);
        assert_eq!(port, 0x3412);
        let e1 = Entry5193 {
            word0: 1,
            a: 5,
            b: 6,
            word3: 7,
        };
        let e2 = Entry5193 {
            word0: 8,
            a: 9,
            b: 10,
            word3: 11,
        };
        let spare = Entry5193 {
            word0: 0,
            a: 0,
            b: 0,
            word3: 0,
        };
        let mut entries = [e1, e2, spare];
        let mut count = 2i32;
        sub_5193e0(true, &mut count, &mut entries, 5, 6);
        assert_eq!(count, 1);
        assert_eq!(entries[0], e2);
        assert_eq!(entries[2].word0, 32766);
        let mut entries = [e1, e2, spare];
        let mut count = 2i32;
        sub_5193e0(true, &mut count, &mut entries, 99, 99);
        assert_eq!(count, 1);
        assert_eq!(entries[0], e1);
        assert_eq!(entries[2].word0, 32766);
        let mut entries = [e1, e2, spare];
        let mut count = 2i32;
        sub_5193e0(false, &mut count, &mut entries, 5, 6);
        assert_eq!(count, 2);
        assert_eq!(entries[0], e1);
    }
}
