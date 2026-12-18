//! Fifteenth small batch: race-state predicates, intervals, loops and negations.

/// `sub_40B1E0`: compare two globals and initialise six state dwords.
/// `rest` order: 5CCA20,24,28,2C,18,14 (all cleared to zero).
pub fn sub_40b1e0(d7c4d4c: u32, d7c4d54: u32, g1c: &mut u32, rest: &mut [u32; 6]) {
    *g1c = if d7c4d4c >= d7c4d54 {
        1_093_849_055
    } else {
        1_101_065_801
    };
    rest.fill(0);
}
/// `sub_40B640`: race comparator -> 1 or -1.
pub fn sub_40b640(a: u32, b: u32, d7c4cf0: u32) -> i32 {
    if a <= b {
        if d7c4cf0 != 0 {
            return 1;
        }
    } else if d7c4cf0 == 0 {
        return 1;
    }
    -1
}
/// `sub_40C9E0`: distance-squared on x/z <= 490000.0.
pub fn sub_40c9e0(a2_present: bool, a1x: f32, a1z: f32, a2x: f32, a2z: f32) -> bool {
    if !a2_present {
        return false;
    }
    let dz = a1z - a2z;
    let dx = a1x - a2x;
    (dz * dz + dx * dx) as f64 <= 490_000.0
}
/// `sub_41C620`: selector inclusive set {10,11,12,14,15,16,18} ->0, else1.
pub fn sub_41c620(selector: u32) -> i32 {
    if matches!(selector, 10 | 11 | 12 | 14 | 15 | 16 | 18) {
        0
    } else {
        1
    }
}
/// `sub_41C9C0`: wrap difference into circular half-range.
pub fn sub_41c9c0(a1: i32, a2: i32, period: i32) -> i32 {
    let half = period >> 1;
    let mut v3 = a1 - a2;
    if v3 <= half {
        if -half > v3 {
            v3 += period;
        }
    } else {
        v3 -= period;
    }
    v3
}
/// `sub_41D1F0`: fuel/race factor by selector and flag.
pub fn sub_41d1f0(selector: u32, d7c4cf0: u32) -> f32 {
    let mut v1 = 1.0f32;
    match selector {
        12 | 16 => v1 = 1.03,
        15 => v1 = 1.0599999,
        18 if d7c4cf0 == 0 => v1 = 1.0700001,
        _ => {}
    }
    v1
}
/// `sub_41DD20`: compare field244+18*field500 with a2+threshold.
pub fn sub_41dd20(field244: u32, field500: u32, a2: u32, d661a74: u32, d7c4cf0: u32) -> bool {
    let mut v3 = 520i32;
    if d661a74 < 5 {
        v3 = 260;
    }
    if d661a74 < 2 {
        v3 = 65;
    }
    if d7c4cf0 != 0 {
        v3 -= 33;
    }
    (field244 as i32 + 18 * field500 as i32) <= a2 as i32 + v3
}
/// `sub_41E6F0`: reset active/c0/c4 at every stride-6 index for 256 slots.
pub fn sub_41e6f0(active: &mut [u32; 1536], c0: &mut [u32; 1536], c4: &mut [u32; 1536]) -> i32 {
    for i in 0..256 {
        active[6 * i] = 0;
        c0[6 * i] = u32::MAX;
        c4[6 * i] = 0;
    }
    255
}
/// `sub_427D90`: for 39 bytes, value1 ->2.
pub fn sub_427d90(bytes: &mut [u8; 39]) -> i32 {
    for i in 0..39 {
        if bytes[i] == 1 {
            bytes[i] = 2;
        }
    }
    38
}
/// `sub_438B30`: initialise 512 stride-3 triples to (-1,0,0).
pub fn sub_438b30(bytes: &mut [u8; 1536]) -> i32 {
    for i in 0..512 {
        bytes[3 * i] = 0xFF;
        bytes[3 * i + 1] = 0;
        bytes[3 * i + 2] = 0;
    }
    511
}
/// `sub_438BD0`: dword655A50=0; dword655A4C=4660; 4 stride-20 entries=-1.
pub fn sub_438bd0(g50: &mut u32, g4c: &mut u32, table: &mut [u32; 80]) -> i32 {
    *g50 = 0;
    *g4c = 4660;
    for i in 0..4 {
        table[20 * i] = u32::MAX;
    }
    3
}
/// `sub_43A8A0`: negate indices 0,1,2,6,7,8 of a 9-float vector.
pub fn sub_43a8a0(input: &[f32; 9], output: &mut [f32; 9]) -> usize {
    *output = *input;
    for i in [0, 1, 2, 6, 7, 8] {
        output[i] = -input[i];
    }
    output.as_ptr() as usize
}
/// `sub_43DE60`: membership of a1 in 32-entry dword table.
pub fn sub_43de60(a1: u32, table: &[u32; 32]) -> i32 {
    let mut v3 = 0;
    for i in 0..32 {
        if a1 == table[i] {
            v3 = 1;
        }
    }
    v3
}
/// `sub_43E2A0`: iterative bit-difference property.
pub fn sub_43e2a0(a1: u16) -> i32 {
    let mut v2 = a1;
    let mut v4 = (a1.wrapping_sub(1)) & a1;
    let mut v3 = a1.wrapping_sub(v4);
    while v2 != 0 {
        if v2.wrapping_sub(v4) != v3 {
            return 1;
        }
        v2 = v4;
        v4 &= v4.wrapping_sub(1);
        v3 = v3.wrapping_mul(2);
    }
    0
}
/// `sub_442650` / `sub_442920`: copy base to 72B848; 72B84C = d>=5?d-5:base.
pub fn sub_442650(base: u32, d7c4d04: u32, g848: &mut u32, g84c: &mut u32) -> i32 {
    *g848 = base;
    *g84c = if d7c4d04 >= 5 { d7c4d04 - 5 } else { base };
    0
}
pub fn sub_442920(base: u32, d7c4d04: u32, g848: &mut u32, g84c: &mut u32) -> i32 {
    *g848 = base;
    *g84c = if d7c4d04 >= 5 { d7c4d04 - 5 } else { base };
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn race_predicates_intervals_and_factors_match_decompile() {
        let mut g1c = 0u32;
        let mut rest = [9u32; 6];
        sub_40b1e0(1, 1, &mut g1c, &mut rest);
        assert_eq!((g1c, rest), (1_093_849_055, [0; 6]));
        sub_40b1e0(0, 1, &mut g1c, &mut rest);
        assert_eq!(g1c, 1_101_065_801);
        assert_eq!(sub_40b640(1, 2, 1), 1);
        assert_eq!(sub_40b640(1, 2, 0), -1);
        assert_eq!(sub_40b640(2, 1, 0), 1);
        assert_eq!(sub_40b640(2, 1, 1), -1);
        assert!(!sub_40c9e0(false, 0.0, 0.0, 0.0, 0.0));
        assert!(sub_40c9e0(true, 700.0, 0.0, 0.0, 0.0));
        assert!(!sub_40c9e0(true, 700.1, 0.0, 0.0, 0.0));
        for s in [10, 11, 12, 14, 15, 16, 18] {
            assert_eq!(sub_41c620(s), 0);
        }
        assert_eq!(sub_41c620(0), 1);
        // period 1000 half=500: 100 wrap -> -900; -100 -> 900.
        assert_eq!(sub_41c9c0(600, 100, 1000), 500);
        assert_eq!(sub_41c9c0(0, 100, 1000), -100);
        assert_eq!(sub_41c9c0(300, 100, 1000), 200);
        assert_eq!(sub_41c9c0(-401, 100, 1000), 499);
        assert_eq!(sub_41d1f0(10, 0), 1.0);
        assert_eq!(sub_41d1f0(12, 0), 1.03);
        assert_eq!(sub_41d1f0(15, 0), 1.0599999);
        assert_eq!(sub_41d1f0(18, 0), 1.0700001);
        assert_eq!(sub_41d1f0(18, 1), 1.0);
        assert!(sub_41dd20(0, 0, 0, 5, 0)); // 520
        assert!(!sub_41dd20(521, 0, 0, 5, 0));
        assert!(sub_41dd20(0, 0, 0, 2, 0)); // 260
        assert!(sub_41dd20(0, 0, 0, 0, 1)); // 65-33=32
    }

    #[test]
    fn loop_initialisers_negation_and_bit_property_match_decompile() {
        let mut active = [9u32; 1536];
        let mut c0 = [0u32; 1536];
        let mut c4 = [9u32; 1536];
        assert_eq!(sub_41e6f0(&mut active, &mut c0, &mut c4), 255);
        assert_eq!((active[0], c0[0], c4[0]), (0, u32::MAX, 0));
        assert_eq!((active[1530], c0[1530], c4[1530]), (0, u32::MAX, 0));
        assert_eq!(active[1], 9); // only stride-6 slots touched
        let mut b = [1u8; 39];
        b[0] = 3;
        assert_eq!(sub_427d90(&mut b), 38);
        assert_eq!(b[0], 3);
        assert!(b[1..].iter().all(|&x| x == 2));
        let mut bs = [9u8; 1536];
        assert_eq!(sub_438b30(&mut bs), 511);
        assert_eq!((bs[0], bs[1], bs[2]), (0xFF, 0, 0));
        assert_eq!(bs[3], 0xFF);
        let (mut g50, mut g4c) = (9u32, 0u32);
        let mut table = [9u32; 80];
        assert_eq!(sub_438bd0(&mut g50, &mut g4c, &mut table), 3);
        assert_eq!((g50, g4c), (0, 4660));
        for i in 0..4 {
            assert_eq!(table[20 * i], u32::MAX);
        }
        let input = [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0];
        let mut out = [0.0f32; 9];
        sub_43a8a0(&input, &mut out);
        assert_eq!(out, [-1.0, -2.0, -3.0, 4.0, 5.0, 6.0, -7.0, -8.0, -9.0]);
        let mut t = [0u32; 32];
        t[5] = 77;
        assert_eq!(sub_43de60(77, &t), 1);
        assert_eq!(sub_43de60(78, &t), 0);
        assert_eq!(sub_43e2a0(1), 0);
        assert_eq!(sub_43e2a0(2), 0);
        assert_eq!(sub_43e2a0(3), 0);
        assert_eq!(sub_43e2a0(5), 1);
        let (mut g848, mut g84c) = (0u32, 0u32);
        assert_eq!(sub_442650(10, 7, &mut g848, &mut g84c), 0);
        assert_eq!((g848, g84c), (10, 2));
        assert_eq!(sub_442920(11, 4, &mut g848, &mut g84c), 0);
        assert_eq!((g848, g84c), (11, 11));
    }
}
