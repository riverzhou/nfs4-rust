//! Eighteenth small batch: angle wrap, scalar distance, slot flags and lit table.

/// `sub_406D20`: field676 = (double)field212 * 0.00097656, wrap negative +1.
pub fn sub_406d20(field212: i32, field676: &mut f32) {
    let mut v = (field212 as f64 * 0.00097656) as f32;
    if v < 0.0 {
        v += 1.0;
    }
    *field676 = v;
}
/// `sub_439EA0`: (x - 0.5*(a354+a357))² + (z - 0.5*(a356+a359))² as f32→double.
pub fn sub_439ea0(a1x: f32, a1z: f32, a354: f32, a357: f32, a356: f32, a359: f32) -> f64 {
    let v5 = a1x - (a354 + a357) * 0.5;
    let v3 = a1z - 0.5 * (a356 + a359);
    f64::from(v5 * v5 + v3 * v3)
}
/// `sub_43C6B0`: write field4 of selected lane; mark dirty on change; return a2.
pub fn sub_43c6b0(
    a1: u8,
    a2: u32,
    d7c4bec: u32,
    fields: &mut [u32; 2],
    dirty: &mut [u8; 2],
) -> u32 {
    let v3 = if d7c4bec == 1 { usize::from(a1 & 1) } else { 0 };
    if fields[v3] != a2 {
        dirty[v3] = 1;
    }
    fields[v3] = a2;
    a2
}
/// `sub_43C710`: same for the alternate field lane.
pub fn sub_43c710(
    a1: u8,
    a2: u32,
    d7c4bec: u32,
    fields: &mut [u32; 2],
    dirty: &mut [u8; 2],
) -> u32 {
    let v3 = if d7c4bec == 1 { usize::from(a1 & 1) } else { 0 };
    if fields[v3] != a2 {
        dirty[v3] = 1;
    }
    fields[v3] = a2;
    a2
}
/// `sub_43DD90`: pop first nonzero among table[idx..4]; idx=d66194C (reset when a1!=0).
pub fn sub_43dd90(a1: u32, idx: &mut usize, table: &[u32; 4]) -> u32 {
    let mut v1 = if a1 != 0 { 0 } else { *idx };
    let mut v3 = 0;
    while v1 < 4 && table[v1] == 0 {
        v1 += 1;
    }
    if v1 < 4 {
        v3 = table[v1];
        v1 += 1;
    }
    *idx = v1;
    v3
}
/// `sub_4500D0`: clear table to -1, then set stride43 slot0=value for 60 rows; return59.
pub fn sub_4500d0(slots: &mut [u32; 2580], d7c4b80: u32) -> i32 {
    slots.fill(u32::MAX);
    for i in 0..60 {
        slots[43 * i] = d7c4b80;
    }
    59
}
/// `sub_451A10`: trunc(field32)-1 →0/1 index; field32==9→39 else0.
pub fn sub_451a10(field32: f32, table: &[u32; 2]) -> i32 {
    let v2 = field32 as i32;
    let v4 = v2 - 1;
    if v4 < 0 {
        return 0;
    }
    if v2 == 9 {
        return 39;
    }
    if v4 <= 1 {
        return table[v4 as usize] as i32;
    }
    0
}
/// `sub_4609B0`: update flags/92 of selected object: a2 clears bit0 else sets;
/// a4 clears bit7 else sets; a3!=0 updates field92.
pub fn sub_4609b0(flags8: &mut u8, field92: &mut u32, a2: u32, a3: u32, a4: u32) {
    if a3 != 0 {
        *field92 = a3;
    }
    if a2 != 0 {
        *flags8 &= !1;
    } else {
        *flags8 |= 1;
    }
    if a4 != 0 {
        *flags8 &= !0x80;
    } else {
        *flags8 |= 0x80;
    }
}
/// `sub_47F4A0`: equality chain over 8 globals; first→0, i(1..7)→i, no match→0.
pub fn sub_47f4a0(a1: u32, table: &[u32; 8]) -> i32 {
    for i in 0..8 {
        if a1 == table[i] {
            return if i == 0 { 0 } else { i as i32 };
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn angle_distance_wrap_and_slot_setters_match_decompile() {
        let mut f = 9.0f32;
        sub_406d20(1000, &mut f);
        assert_eq!(f, (1000.0f64 * 0.00097656) as f32);
        sub_406d20(-1, &mut f);
        assert!((f - ((-0.00097656f32) + 1.0)).abs() < 1e-6);
        assert_eq!(sub_439ea0(10.0, 20.0, 2.0, 2.0, 4.0, 6.0), 289.0);
        assert_eq!(sub_439ea0(0.0, 0.0, 0.0, 4.0, 0.0, 4.0), 8.0);
        let (mut fields, mut dirty) = ([0u32, 0], [0u8, 0]);
        assert_eq!(sub_43c6b0(3, 7, 1, &mut fields, &mut dirty), 7);
        assert_eq!((fields[1], dirty[1]), (7, 1));
        assert_eq!(sub_43c6b0(3, 7, 1, &mut fields, &mut dirty), 7);
        assert_eq!(dirty, [0, 1]);
        assert_eq!(sub_43c6b0(3, 8, 0, &mut fields, &mut dirty), 8);
        assert_eq!(fields[0], 8);
        assert_eq!(sub_43c710(1, 9, 1, &mut fields, &mut dirty), 9);
        assert_eq!((fields[1], dirty[1]), (9, 1));
        let mut idx = 0usize;
        let table = [0u32, 0, 0x55, 0x66];
        assert_eq!(sub_43dd90(0, &mut idx, &table), 0x55);
        assert_eq!(idx, 3);
        assert_eq!(sub_43dd90(0, &mut idx, &table), 0x66);
        assert_eq!(idx, 4);
        assert_eq!(sub_43dd90(1, &mut idx, &table), 0x55);
        assert_eq!(idx, 3);
        let mut slots = [0u32; 2580];
        assert_eq!(sub_4500d0(&mut slots, 0x1234), 59);
        assert_eq!(slots[0], 0x1234);
        assert_eq!(slots[43], 0x1234);
        assert_eq!(slots[2], u32::MAX);
    }

    #[test]
    fn hour_mapping_flag_ops_and_eq_chain_match_decompile() {
        let t = [10u32, 20];
        assert_eq!(sub_451a10(0.5, &t), 0);
        assert_eq!(sub_451a10(1.0, &t), 10);
        assert_eq!(sub_451a10(2.5, &t), 20);
        assert_eq!(sub_451a10(9.0, &t), 39);
        assert_eq!(sub_451a10(10.0, &t), 0);
        let mut flags = 0u8;
        let mut f92 = 0u32;
        sub_4609b0(&mut flags, &mut f92, 1, 7, 1);
        assert_eq!((flags, f92), (0, 7));
        sub_4609b0(&mut flags, &mut f92, 0, 0, 0);
        assert_eq!((flags, f92), (0x81, 7));
        sub_4609b0(&mut flags, &mut f92, 1, 9, 0);
        assert_eq!((flags, f92), (0x80, 9));
        let g = [10u32, 20, 30, 40, 50, 60, 70, 80];
        assert_eq!(sub_47f4a0(10, &g), 0);
        assert_eq!(sub_47f4a0(20, &g), 1);
        assert_eq!(sub_47f4a0(80, &g), 7);
        assert_eq!(sub_47f4a0(99, &g), 0);
    }
}
