//! Thirty-fourth small batch: byte swap, lane pointers, range lanes, color output.

pub fn sub_4317d0(a: &mut u32) -> u32 {
    let result = a.swap_bytes();
    *a = result;
    result
}
/// `sub_43DED0`: lane by 7C4BEC; primary pointer first, else secondary, else0.
pub fn sub_43ded0(
    a1: u8,
    d7c4bec: u32,
    primary: &[Option<u32>; 2],
    secondary: &[Option<u32>; 2],
) -> u32 {
    let lane = if d7c4bec == 1 { usize::from(a1 & 1) } else { 0 };
    if let Some(v) = primary[lane] {
        v
    } else {
        secondary[lane].unwrap_or_default()
    }
}
/// `sub_43E1D0`: selected lane field248 in stride17 [lo,hi] ranges → i else−1.
pub fn sub_43e1d0(
    a1: u8,
    d7c4bec: u32,
    fields: &[u32; 2],
    count: usize,
    lo: &[u32],
    hi: &[u32],
) -> i32 {
    let lane = if d7c4bec == 1 { usize::from(a1 & 1) } else { 0 };
    let v3 = fields[lane];
    for i in 0..count {
        if v3 >= lo[17 * i] && v3 <= hi[17 * i] {
            return i as i32;
        }
    }
    -1
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lane418b30 {
    pub active: bool,
    pub age: u32,
    pub flag504: u8,
    pub f1772: u32,
    pub counter: i32,
}
/// `sub_418B30`: for each qualifying lane halve field2052 and counter−=7.
pub fn sub_418b30(lanes: &mut [Lane418b30; 3], field2052: &mut f32) -> i32 {
    for i in 0..3 {
        let lane = &mut lanes[i];
        if lane.active && lane.age <= 7 && lane.flag504 & 0x20 != 0 && lane.f1772 == 1 {
            *field2052 *= 0.5f32;
            lane.counter -= 7;
        }
    }
    2
}
/// `sub_444820`: output pair from two arrays; flag toggles sign bit of float.
pub fn sub_444820(
    index: usize,
    d7c3c00: u32,
    ints: &[u32],
    floats: &[f32],
    out_int: &mut u32,
    out: &mut [u32; 3],
) {
    *out_int = ints[2 * index];
    out[0] = floats[2 * index].to_bits();
    out[1] = 1_056_964_608;
    out[2] = 0;
    if d7c3c00 == 1 {
        out[0] ^= 0x8000_0000;
    }
}
/// `sub_453DB0`: 256-entry reciprocal bit-mangled table; return last entry.
pub fn sub_453db0(table: &mut [u32; 256]) -> u32 {
    let mut result = 0u32;
    for i in 0..256 {
        let bits = ((i as u32) << 15) | 0x3F80_4000;
        let v2 = 1.0f32 / f32::from_bits(bits);
        result = (v2.to_bits() & 0x007F_FFFF) | 0x7E80_0000;
        table[i] = result;
    }
    result
}
/// `sub_469050`: nth (a1) row with kind[70*i]==7 returns high[70*i], else0.
pub fn sub_469050(a1: u32, count: usize, kinds: &[u32], high: &[u32]) -> u32 {
    let mut v3 = 0u32;
    for i in 0..count {
        if kinds[70 * i] == 7 {
            if a1 == v3 {
                return high[70 * i];
            }
            v3 += 1;
        }
    }
    0
}
/// `sub_5037C0`: clear stride10 words while name row present; return5*rows.
pub fn sub_5037c0(present: &[bool], words: &mut [u16]) -> u32 {
    let mut i = 0usize;
    loop {
        if !present[i] {
            break;
        }
        words[10 * i] = 0;
        i += 1;
    }
    (5 * i) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn byteswap_lane_pointer_and_range_match_decompile() {
        let mut v = 0x1122_3344u32;
        assert_eq!(sub_4317d0(&mut v), 0x4433_2211);
        assert_eq!(v, 0x4433_2211);
        let primary = [Some(10), None];
        let secondary = [Some(99), Some(20)];
        assert_eq!(sub_43ded0(3, 1, &primary, &secondary), 20);
        assert_eq!(sub_43ded0(3, 0, &primary, &secondary), 10);
        let primary = [Some(0), None];
        assert_eq!(sub_43ded0(3, 0, &primary, &secondary), 0);
        assert_eq!(sub_43ded0(3, 1, &primary, &secondary), 20);
        let fields = [5u32, 800];
        let mut lo = vec![0u32; 34];
        let mut hi = vec![0u32; 34];
        lo[17] = 700;
        hi[17] = 900;
        assert_eq!(sub_43e1d0(3, 1, &fields, 2, &lo, &hi), 1);
        assert_eq!(sub_43e1d0(3, 0, &fields, 2, &lo, &hi), -1);
    }

    #[test]
    fn lane_decay_color_table_and_row_stats_match_decompile() {
        let mut lanes = [
            Lane418b30 {
                active: true,
                age: 7,
                flag504: 0x20,
                f1772: 1,
                counter: 10,
            },
            Lane418b30 {
                active: false,
                age: 0,
                flag504: 0x20,
                f1772: 1,
                counter: 10,
            },
            Lane418b30 {
                active: true,
                age: 8,
                flag504: 0x20,
                f1772: 1,
                counter: 10,
            },
        ];
        let mut f = 4.0f32;
        assert_eq!(sub_418b30(&mut lanes, &mut f), 2);
        assert_eq!(f, 2.0);
        assert_eq!(lanes[0].counter, 3);
        assert_eq!(lanes[1].counter, 10);
        let ints = [0u32, 11, 77, 33];
        let floats = [0.0f32, 1.0, 2.5, 3.0];
        let mut out_int = 0u32;
        let mut out = [0u32; 3];
        sub_444820(1, 0, &ints, &floats, &mut out_int, &mut out);
        assert_eq!(out_int, 77);
        assert_eq!(out, [2.5f32.to_bits(), 1_056_964_608, 0]);
        sub_444820(1, 1, &ints, &floats, &mut out_int, &mut out);
        assert_eq!(out[0], 2.5f32.to_bits() ^ 0x8000_0000);
        let mut table = [0u32; 256];
        let last = sub_453db0(&mut table);
        assert_eq!(last, table[255]);
        assert!(last >= 0x7E80_0000);
        let mut kinds = vec![0u32; 70 * 3];
        let mut high = vec![0u32; 70 * 3];
        kinds[70] = 7;
        kinds[140] = 7;
        high[70] = 100;
        high[140] = 200;
        assert_eq!(sub_469050(1, 3, &kinds, &high), 200);
        assert_eq!(sub_469050(2, 3, &kinds, &high), 0);
        let mut words = [9u16; 30];
        let present = [true, true, false];
        assert_eq!(sub_5037c0(&present, &mut words), 10);
        assert_eq!((words[0], words[10], words[20]), (0, 0, 9));
    }
}
