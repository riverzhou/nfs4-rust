//! Thirty-ninth small batch: vector normalize, tuple selection, scans and comparisons.

pub fn sub_4e9c80(a: &mut [f32; 3]) -> f64 {
    let v2 = a[1] * a[1] + a[0] * a[0] + a[2] * a[2];
    let v4 = v2.sqrt();
    if v4.abs() != 0.0 {
        let v3 = 1.0 / v4;
        a[0] *= v3;
        a[1] *= v3;
        a[2] *= v3;
        f64::from(v4)
    } else {
        0.0
    }
}
/// `sub_510AB0`: select pair (a2,a3)/(a2,a5)/(a4,a5); maybe writes *a3=a4.
pub fn sub_510ab0(out: &mut [u32; 2], a2: u32, a3: &mut u32, a4: u32, a5: u32) {
    if a2 != 0 {
        if a4 != 0 {
            *a3 = a4;
            out[0] = a2;
            out[1] = a5;
        } else {
            out[0] = a2;
            out[1] = *a3;
        }
    } else {
        out[0] = a4;
        out[1] = a5;
    }
}
/// `sub_511F40`: max of table[16*a2+a1] while a2<600 && count>0.
pub fn sub_511f40(a1: usize, mut a2: usize, mut a3: i32, table: &[u32]) -> u32 {
    let mut v6 = 0u32;
    while a2 < 600 && a3 > 0 {
        let v = table[16 * a2 + a1];
        if v > v6 {
            v6 = v;
        }
        a2 += 1;
        a3 -= 1;
    }
    v6
}
/// `sub_518B50`: 8 records of 112B; match dword@56 to a1, then field@40!=0→index.
pub fn sub_518b50(a1: u32, recs: &[[u8; 112]]) -> Option<usize> {
    let key = a1.to_le_bytes();
    for i in 0..8 {
        if recs[i][56..60] == key {
            let field40 = u32::from_le_bytes([recs[i][40], recs[i][41], recs[i][42], recs[i][43]]);
            if field40 != 0 {
                return Some(i);
            }
            return None;
        }
    }
    None
}
/// `sub_518FA0`: state flags clearing by a3 (0→690;1→690,68c;2→688;other no-op).
pub fn sub_518fa0(a3: u32, g690: &mut u32, g68c: &mut u32, g688: &mut u32) -> u32 {
    if a3 != 0 {
        if a3 <= 1 {
            *g690 = 0;
            *g68c = 0;
        } else if a3 == 2 {
            *g688 = 0;
        }
    } else {
        *g690 = 0;
    }
    a3
}
/// `sub_519740`: zero a2/a4; valid a1<=count copies entry stride10 else 640x480.
pub fn sub_519740(
    a1: i32,
    a2: &mut u32,
    a3: &mut u32,
    a4: &mut u32,
    a5: &mut u32,
    max_count: i32,
    entries: &[u32],
) {
    *a2 = 0;
    *a4 = 0;
    if a1 > max_count {
        *a3 = 640;
        *a5 = 480;
    } else {
        *a3 = entries[10 * a1 as usize];
        *a5 = entries[10 * a1 as usize + 1];
    }
}
/// `sub_519FA0`: a1[0..4] → a2,a4,a3,a5; return a5's value.
pub fn sub_519fa0(a1: &[u32; 8], a2: &mut u32, a3: &mut u32, a4: &mut u32) -> u32 {
    *a2 = a1[0];
    *a4 = a1[1];
    *a3 = a1[2];
    a1[3]
}
/// `sub_51A030`: a1[4..7] → a2,a4,a3,a5; return value a1[7].
pub fn sub_51a030(a1: &[u32; 8], a2: &mut u32, a3: &mut u32, a4: &mut u32) -> u32 {
    *a2 = a1[4];
    *a4 = a1[5];
    *a3 = a1[6];
    a1[7]
}
/// `sub_522370`: for i<count+1 clear dword+12 and+16 at stride13844; return count+1.
pub fn sub_522370(rows: &mut [u8], count: usize) -> i32 {
    for i in 0..count + 1 {
        let off = 13844 * i;
        rows[off + 12..off + 20].fill(0);
    }
    (count + 1) as i32
}
/// `sub_52B360`: result[150]=now; result[151..=158]=0; result[168]=0.
pub fn sub_52b360(result: &mut [u32; 169], now: u32) {
    result[150] = now;
    for v in &mut result[151..=158] {
        *v = 0;
    }
    result[168] = 0;
}
/// `sub_52C4A0`: flag>1 && any field[28*i]!=0 →1 else0.
pub fn sub_52c4a0(flag: u32, count: usize, fields: &[u32]) -> i32 {
    if flag > 1 {
        for i in 0..count {
            if fields[28 * i] != 0 {
                return 1;
            }
        }
    }
    0
}
/// `sub_52C760`: cyclic/inclusive interval membership.
pub fn sub_52c760(a1: u32, a2: u32, a3: u32) -> i32 {
    if a1 <= a2 {
        if a3 < a1 || a3 >= a2 {
            return 0;
        }
    } else if a3 < a1 && a3 >= a2 {
        return 0;
    }
    1
}
/// `sub_52C980`: select 296-byte record by u8 index; check identity and field1.
pub fn sub_52c980(a2: i32, field12: i32, base_addr: u32, records: &[u32]) -> u32 {
    let idx = (a2 as u8) as i32;
    if idx >= field12 {
        return 0;
    }
    let off = 74 * idx as usize;
    if a2 != records[off] as i32 {
        return 0;
    }
    if records[off + 1] != 0 {
        296 * idx as u32 + base_addr
    } else {
        0
    }
}
/// `sub_52CAA0`: stride3 dword search where (v0&mask)==v1 → return v2 else−2.
pub fn sub_52caa0(mask: u32, count: usize, table: &[u32]) -> i32 {
    for i in 0..count {
        let v3 = &table[3 * i..3 * i + 3];
        if (v3[0] & mask) == v3[1] {
            return v3[2] as i32;
        }
    }
    -2
}
/// `sub_535480`: for `a1 >= 0`, read the two independent u16 fields of the
/// 20-byte entry `a1` at `0x8ACEC8`: `*a2 = u16@+0`, `*a3 = u16@+2`;
/// `a1 < 0` writes (0, 0).  The second store is a WORD load at +2
/// (`mov ax,[..8ACECA]`), not the dword `dword_8ACECA[5*a1]` the Hex-Rays
/// expression suggests; the old u32 model also swallowed the next two bytes.
pub fn sub_535480(a1: i32, a2: &mut u16, a3: &mut u16, entries: &[(u16, u16)]) {
    if a1 >= 0 {
        let (w0, w2) = entries[a1 as usize];
        *a2 = w0;
        *a3 = w2;
    } else {
        *a2 = 0;
        *a3 = 0;
    }
}
/// `sub_539E10`: 75 for flag==1 else90; +15 when second flag nonzero.
pub fn sub_539e10(d7c3d50: u32, d7c3d5c: u32) -> i32 {
    let mut v1 = if d7c3d50 == 1 { 75 } else { 90 };
    if d7c3d5c != 0 {
        v1 += 15;
    }
    v1
}
/// `sub_53D000`: lex compare four bytes with reversed sign.
pub fn sub_53d000(a1: &[u8; 4], a2: &[u8; 4]) -> i32 {
    for i in 0..4 {
        if a1[i] > a2[i] {
            return -1;
        }
        if a1[i] < a2[i] {
            return 1;
        }
    }
    0
}
/// `sub_53D570`: bank select (offset450 dwords for a1==1); stride9 dword1 match → i else−1.
pub fn sub_53d570(a1: u32, value: u32, banks: &[u32]) -> i32 {
    let base = if a1 == 1 { 450 } else { 0 };
    for i in 0..50 {
        if banks[base + 9 * i + 1] == value {
            return i as i32;
        }
    }
    -1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_tuple_selection_max_and_records_match_decompile() {
        let mut a = [3.0f32, 0.0, 4.0];
        let len = sub_4e9c80(&mut a);
        assert_eq!(len, 5.0);
        assert!((a[0] - 0.6).abs() < 1e-6 && (a[2] - 0.8).abs() < 1e-6);
        let mut z = [0.0f32; 3];
        assert_eq!(sub_4e9c80(&mut z), 0.0);
        let mut out = [0u32; 2];
        let mut a3 = 7u32;
        sub_510ab0(&mut out, 1, &mut a3, 2, 3);
        assert_eq!((out, a3), ([1, 3], 2));
        let mut a3 = 7u32;
        sub_510ab0(&mut out, 1, &mut a3, 0, 3);
        assert_eq!((out, a3), ([1, 7], 7));
        let mut a3 = 7u32;
        sub_510ab0(&mut out, 0, &mut a3, 2, 3);
        assert_eq!((out, a3), ([2, 3], 7));
        let mut t = vec![0u32; 16 * 600];
        t[16 * 599 + 2] = 44;
        t[16 * 598 + 2] = 55;
        assert_eq!(sub_511f40(2, 598, 5, &t), 55);
        assert_eq!(sub_511f40(2, 599, 9, &t), 44);
        assert_eq!(sub_511f40(2, 600, 9, &t), 0);
        let mut recs = vec![[0u8; 112]; 8];
        recs[3][56..60].copy_from_slice(&0x1234u32.to_le_bytes());
        recs[3][40] = 1;
        assert_eq!(sub_518b50(0x1234, &recs), Some(3));
        recs[3][40] = 0;
        assert_eq!(sub_518b50(0x1234, &recs), None);
        assert_eq!(sub_518b50(0x9999, &recs), None);
    }

    #[test]
    fn flags_rectangle_copy_sparse_and_interval_match_decompile() {
        let (mut g90, mut g8c, mut g88) = (9u32, 9, 9);
        assert_eq!(sub_518fa0(0, &mut g90, &mut g8c, &mut g88), 0);
        assert_eq!((g90, g8c, g88), (0, 9, 9));
        let (mut g90, mut g8c, mut g88) = (9u32, 9, 9);
        sub_518fa0(1, &mut g90, &mut g8c, &mut g88);
        assert_eq!((g90, g8c, g88), (0, 0, 9));
        let (mut g90, mut g8c, mut g88) = (9u32, 9, 9);
        sub_518fa0(2, &mut g90, &mut g8c, &mut g88);
        assert_eq!((g90, g8c, g88), (9, 9, 0));
        let (mut g90, mut g8c, mut g88) = (9u32, 9, 9);
        sub_518fa0(3, &mut g90, &mut g8c, &mut g88);
        assert_eq!((g90, g8c, g88), (9, 9, 9));
        let mut entries = vec![0u32; 30];
        entries[10] = 11;
        entries[11] = 22;
        let (mut a2, mut a3, mut a4, mut a5) = (9u32, 0, 9, 0);
        sub_519740(1, &mut a2, &mut a3, &mut a4, &mut a5, 2, &entries);
        assert_eq!((a2, a3, a4, a5), (0, 11, 0, 22));
        sub_519740(3, &mut a2, &mut a3, &mut a4, &mut a5, 2, &entries);
        assert_eq!((a3, a5), (640, 480));
        let a = [10u32, 20, 30, 40, 50, 60, 70, 80];
        let (mut o2, mut o3, mut o4) = (0u32, 0, 0);
        assert_eq!(sub_519fa0(&a, &mut o2, &mut o3, &mut o4), 40);
        assert_eq!((o2, o3, o4), (10, 30, 20));
        let (mut o2, mut o3, mut o4) = (0u32, 0, 0);
        assert_eq!(sub_51a030(&a, &mut o2, &mut o3, &mut o4), 80);
        assert_eq!((o2, o3, o4), (50, 70, 60));
        let mut rows = vec![9u8; 13844 * 2];
        assert_eq!(sub_522370(&mut rows, 1), 2);
        assert_eq!((rows[12], rows[19], rows[20]), (0, 0, 9));
        assert_eq!((rows[13844 + 12], rows[13844 + 19]), (0, 0));
        let mut rec = [9u32; 169];
        sub_52b360(&mut rec, 0x1234);
        assert_eq!(rec[150], 0x1234);
        assert!(rec[151..=158].iter().all(|&v| v == 0));
        assert_eq!(rec[168], 0);
        assert_eq!(rec[149], 9);
        let mut fields = vec![0u32; 28 * 3];
        fields[28 * 2] = 1;
        assert_eq!(sub_52c4a0(1, 3, &fields), 0);
        assert_eq!(sub_52c4a0(2, 2, &fields), 0);
        assert_eq!(sub_52c4a0(2, 3, &fields), 1);
        assert_eq!(sub_52c760(1, 5, 1), 1);
        assert_eq!(sub_52c760(1, 5, 4), 1);
        assert_eq!(sub_52c760(1, 5, 5), 0);
        assert_eq!(sub_52c760(5, 2, 1), 1);
        assert_eq!(sub_52c760(5, 2, 4), 0);
        assert_eq!(sub_52c760(5, 2, 3), 0);
    }

    #[test]
    fn records_tables_compare_bank_and_misc_match_decompile() {
        let mut records = vec![0u32; 74 * 4];
        records[74 * 2] = 2;
        records[74 * 2 + 1] = 1;
        assert_eq!(sub_52c980(2, 3, 1000, &records), 1592);
        records[74 * 2 + 1] = 0;
        assert_eq!(sub_52c980(2, 3, 1000, &records), 0);
        assert_eq!(sub_52c980(3, 1, 1000, &records), 0);
        let table = [0b1100u32, 0b0100, 77, 0, 0, 0];
        assert_eq!(sub_52caa0(0b0110, 2, &table), 77);
        assert_eq!(sub_52caa0(0b0011, 1, &table), -2);
        let mut w = 0u16;
        let mut w2 = 0u16;
        let entries = [(0u16, 0u16), (7, 9), (11, 12)];
        sub_535480(1, &mut w, &mut w2, &entries);
        assert_eq!((w, w2), (7, 9));
        sub_535480(-1, &mut w, &mut w2, &entries);
        assert_eq!((w, w2), (0, 0));
        // Round596 dump: all 43 entries of 0x8ACEC8 are (u16@+0, u16@+2).
        let dumped = crate::retail_dump_align596_n::R596_8ACEC8_XY;
        assert_eq!(dumped.len(), 43);
        assert_eq!(dumped[1], (116, 53));
        assert_eq!(dumped[30], (640, 480));
        assert_eq!(dumped[42], (160, 160));
        for (i, &(expect0, expect2)) in dumped.iter().enumerate() {
            sub_535480(i as i32, &mut w, &mut w2, &dumped);
            assert_eq!((w, w2), (expect0, expect2), "entry {i}");
        }
        sub_535480(-1, &mut w, &mut w2, &dumped);
        assert_eq!((w, w2), (0, 0));
        assert_eq!(sub_539e10(0, 0), 90);
        assert_eq!(sub_539e10(1, 0), 75);
        assert_eq!(sub_539e10(2, 0), 90);
        assert_eq!(sub_539e10(0, 1), 105);
        assert_eq!(sub_539e10(1, 1), 90);
        assert_eq!(sub_53d000(b"abcd", b"abcd"), 0);
        assert_eq!(sub_53d000(b"abce", b"abcd"), -1);
        assert_eq!(sub_53d000(b"abcc", b"abcd"), 1);
        let mut banks = vec![0u32; 900];
        banks[450 + 9 * 2 + 1] = 0x1234;
        assert_eq!(sub_53d570(1, 0x1234, &banks), 2);
        assert_eq!(sub_53d570(0, 0x1234, &banks), -1);
    }
}
