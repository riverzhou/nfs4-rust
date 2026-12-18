//! Thirty-third small batch: string lookups, linked list walks, bit predicates.

/// `sub_47F1C0`: stride5 name table (empty=null); return value or0. a1 must nonzero.
pub fn sub_47f1c0(a1: u32, a2: &str, names: &[&str], values: &[u32]) -> u32 {
    if a1 == 0 {
        return 0;
    }
    let mut v3 = 0usize;
    while !names[5 * v3].is_empty() && a2 != names[5 * v3] {
        v3 += 1;
    }
    if !names[5 * v3].is_empty() {
        values[5 * v3]
    } else {
        0
    }
}
/// `sub_47F250`: stride5 name table lookup returns name (None when absent).
pub fn sub_47f250<'a>(a1: u32, a2: &str, names: &[&'a str]) -> Option<&'a str> {
    if a1 == 0 {
        return None;
    }
    let mut v3 = 0usize;
    while !names[5 * v3].is_empty() && a2 != names[5 * v3] {
        v3 += 1;
    }
    if !names[5 * v3].is_empty() {
        Some(names[5 * v3])
    } else {
        None
    }
}
/// `sub_47F320`: lookup name; if found out=a[3c], return a[30]; else0.
pub fn sub_47f320(
    a1: u32,
    a3: &str,
    names: &[&str],
    a30: &[u32],
    a3c: &[u32],
    out: &mut u32,
) -> u32 {
    if a1 == 0 {
        return 0;
    }
    let mut v5 = 0usize;
    while !names[5 * v5].is_empty() && a3 != names[5 * v5] {
        v5 += 1;
    }
    if names[5 * v5].is_empty() {
        return 0;
    }
    *out = a3c[5 * v5];
    a30[5 * v5]
}
/// `sub_488490`: walk next-map a2 times from head; null stops early.
pub fn sub_488490(head: u32, a2: usize, next: &[u32]) -> u32 {
    if head == 0 {
        return 0;
    }
    let mut v3 = head;
    let mut v4 = 0usize;
    while v4 != a2 && v3 != 0 {
        v3 = next[v3 as usize];
        v4 += 1;
    }
    v3
}
/// `sub_4884E0`: same walk gated by field216 nonzero.
pub fn sub_4884e0(field216: u32, a2: usize, next: &[u32]) -> u32 {
    if field216 == 0 {
        return 0;
    }
    sub_488490(field216, a2, next)
}
/// `sub_488A90`: walk head=next-map entry; stops when i==a2 or cur==0; only exact a2 returns cur.
pub fn sub_488a90(head: u32, a2: usize, next: &[u32]) -> u32 {
    if head == 0 {
        return 0;
    }
    let mut v3 = head;
    let mut i = 0usize;
    while i != a2 && v3 != 0 {
        v3 = next[v3 as usize];
        i += 1;
    }
    if i == a2 {
        v3
    } else {
        0
    }
}
fn bit_gate(a1: u8, a2: u32, ring: &[u32; 32], dword853b68: u32) -> bool {
    let bit = 1u32 << a1;
    let now = ring[(dword853b68 & 0x1F) as usize];
    let prev = ring[((dword853b68 as u8).wrapping_sub(1) & 0x1F) as usize];
    if a2 != 0 {
        (!prev & bit & now) != 0
    } else {
        (bit & now) != 0
    }
}
/// `sub_4DF520`: ~prev & bit & now when a2!=0 else bit&now.
pub fn sub_4df520(a1: u8, a2: u32, ring: &[u32; 32], dword853b68: u32) -> bool {
    bit_gate(a1, a2, ring, dword853b68)
}
/// `sub_4DF590`: same predicate over the other ring.
pub fn sub_4df590(a1: u8, a2: u32, ring: &[u32; 32], dword853b68: u32) -> bool {
    bit_gate(a1, a2, ring, dword853b68)
}
/// `sub_4E6B70`: if record present copy fields and compute 510*first/div capped255.
pub fn sub_4e6b70(
    record: Option<&[u32; 7]>,
    divisor: u32,
    out: &mut [u32; 3],
    scale_out: &mut u32,
) -> u32 {
    let Some(r) = record else { return 0 };
    out[0] = r[4];
    out[1] = r[5];
    out[2] = r[6];
    let mut v3 = 510 * r[0] / divisor;
    if v3 >= 255 {
        v3 = 255;
    }
    *scale_out = v3;
    1
}
/// `sub_4EAD30`: count 8 slots satisfying all three per-slot predicates.
pub fn sub_4ead30(high_nonneg: &[bool; 8], diag: &[u32], flags: &[u8]) -> i32 {
    let mut v1 = 0;
    for i in 0..8 {
        if high_nonneg[i] && diag[15 * i] == i as u32 && flags[5 * i * 12] & 2 != 0 {
            v1 += 1;
        }
    }
    v1
}
/// `sub_4EC990`: rectangle overlap predicate from two raw dwords.
pub fn sub_4ec990(a1: &[u32; 2], d30: i32, d34: i32) -> bool {
    let v1 = (a1[0] >> 16) as i32;
    let w_hi = ((((a1[0] >> 16) & 0xFFFF) | ((a1[1] & 0xFFFF) << 16)) as i32) >> 16;
    if v1 < d30 && w_hi + v1 > d30 {
        let v2 = (a1[0] & 0xFFFF) as i16 as i32;
        let h_hi = (a1[1] >> 16) as i32;
        if v2 < d34 && h_hi + v2 > d34 {
            return true;
        }
    }
    false
}
/// `sub_4F0830`: a1 times at stride32 set dword offset16=a3; return last pointer.
pub fn sub_4f0830(a1: usize, buf: &mut [u32], a3: u32) -> usize {
    let count = if a1 == 0 { 1 } else { a1 };
    for i in 0..count {
        buf[8 * i + 4] = a3;
    }
    8 * (count - 1)
}
/// `sub_4F6850`: if enabled, field8 += f20*(1/64), field12 += f24*(1/64), field16 += f28*(1/64).
pub fn sub_4f6850(
    flag4: u8,
    f8: &mut f32,
    f12: &mut f32,
    f16: &mut f32,
    f20: f32,
    f24: f32,
    f28: f32,
) {
    if flag4 != 0 {
        let v1 = 1.0 / 64.0f64;
        *f8 += (f64::from(f20) * v1) as f32;
        *f12 += (f64::from(f24) * v1) as f32;
        *f16 += (v1 * f64::from(f28)) as f32;
    }
}
/// `sub_4FBB50`: search values[1..count] for a1; return index or −1.
pub fn sub_4fbb50(a1: u32, count: i32, values: &[u32]) -> i32 {
    if a1 != 0 {
        let mut i = 1i32;
        while i < count {
            if values[i as usize] == a1 {
                return i;
            }
            i += 1;
        }
    }
    -1
}
/// `sub_504720`: a4==0 or1 → *out=1112363332; always return1.
pub fn sub_504720(a4: u32, out: &mut u32) -> i32 {
    if a4 != 0 {
        if a4 == 1 {
            *out = 1_112_363_332;
            return 1;
        }
    } else {
        *out = 1_112_363_332;
    }
    1
}
/// `sub_507490`: 9-float subtract.
pub fn sub_507490(a1: &[f32; 9], a2: &[f32; 9], a3: &mut [f32; 9]) {
    for i in 0..9 {
        a3[i] = a1[i] - a2[i];
    }
}
/// `sub_507550`: 9-float add.
pub fn sub_507550(a1: &[f32; 9], a2: &[f32; 9], a3: &mut [f32; 9]) {
    for i in 0..9 {
        a3[i] = a1[i] + a2[i];
    }
}
/// `sub_507610`: 9-float scalar multiply.
pub fn sub_507610(a1: &[f32; 9], a2: f32, a3: &mut [f32; 9]) {
    for i in 0..9 {
        a3[i] = a1[i] * a2;
    }
}
/// `sub_508590`: choose two packed color constants from fields 20/16.
pub fn sub_508590(field20: u32, field16: u32, out667: &mut i32, out668: &mut i32) -> i32 {
    let mut v4 = -32640i32;
    if field20 <= 0x31 && field16 >= 0xC && (field16 <= 0xC || field16 == 22) {
        v4 = -8_355_585;
    }
    *out667 = -8_355_585;
    *out668 = v4;
    v4
}
/// `sub_510570`: count loop scatter dest[idx+1]=vals[i]; return count.
pub fn sub_510570(count: usize, idxs: &[u32], vals: &[u32], dest: &mut [u32]) -> usize {
    for i in 0..count {
        dest[idxs[i] as usize + 1] = vals[i];
    }
    count
}
/// `sub_511DF0`: store elapsed and 160/320 bucketed by a2; return144*a1.
pub fn sub_511df0(a1: usize, a2: u32, elapsed: u32, times: &mut [u32], values: &mut [u32]) -> u32 {
    times[36 * a1] = elapsed;
    values[36 * a1] = if a2 == 0x12 || a2 == 31 { 160 } else { 320 };
    (144 * a1) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_tables_and_list_walks_match_decompile() {
        let mut names: Vec<&str> = vec![""; 15];
        names[0] = "alpha";
        names[5] = "beta";
        names[10] = "";
        let mut vals = [0u32; 15];
        vals[0] = 10;
        vals[5] = 20;
        assert_eq!(sub_47f1c0(1, "beta", &names, &vals), 20);
        assert_eq!(sub_47f1c0(1, "gamma", &names, &vals), 0);
        assert_eq!(sub_47f1c0(0, "beta", &names, &vals), 0);
        assert_eq!(sub_47f250(1, "beta", &names), Some("beta"));
        assert_eq!(sub_47f250(1, "gamma", &names), None);
        let mut a30 = [0u32; 15];
        let mut a3c = [0u32; 15];
        a30[5] = 77;
        a3c[5] = 88;
        let mut out = 0u32;
        assert_eq!(sub_47f320(1, "beta", &names, &a30, &a3c, &mut out), 77);
        assert_eq!(out, 88);
        let next = [0u32, 2, 3, 0];
        assert_eq!(sub_488490(1, 0, &next), 1);
        assert_eq!(sub_488490(1, 1, &next), 2);
        assert_eq!(sub_488490(1, 5, &next), 0);
        assert_eq!(sub_488490(0, 1, &next), 0);
        assert_eq!(sub_4884e0(0, 1, &next), 0);
        assert_eq!(sub_4884e0(1, 1, &next), 2);
        assert_eq!(sub_488a90(1, 2, &next), 3);
        assert_eq!(sub_488a90(1, 3, &next), 0);
        assert_eq!(sub_488a90(1, 1, &next), 2);
    }

    #[test]
    fn bit_gates_and_record_stats_match_decompile() {
        let mut ring = [0u32; 32];
        ring[5] = 0b1010;
        ring[4] = 0b0010;
        assert!(sub_4df520(1, 0, &ring, 5)); // bit1 now
        assert!(!sub_4df520(0, 0, &ring, 5));
        // a2!=0: ~prev & bit & now. bit1 prev has bit1 so none; bit3 now but prev not -> true.
        assert!(!sub_4df520(1, 1, &ring, 5));
        assert!(sub_4df520(3, 1, &ring, 5));
        assert!(sub_4df590(1, 0, &ring, 5));
        let rec = [100u32, 0, 0, 0, 11, 22, 33];
        let mut out = [0u32; 3];
        let mut scale = 0u32;
        assert_eq!(sub_4e6b70(Some(&rec), 100, &mut out, &mut scale), 1);
        assert_eq!(out, [11, 22, 33]);
        assert_eq!(scale, 255);
        assert_eq!(sub_4e6b70(None, 100, &mut out, &mut scale), 0);
        let rec = [10u32, 0, 0, 0, 11, 22, 33];
        sub_4e6b70(Some(&rec), 100, &mut out, &mut scale);
        assert_eq!(scale, 51);
        let mut high = [true; 8];
        let mut diag = [0u32; 120];
        for i in 0..8 {
            diag[15 * i] = i as u32;
        }
        let mut flags = [0u8; 480];
        flags[5 * 2 * 12] = 2;
        flags[5 * 5 * 12] = 2;
        high[5] = false;
        assert_eq!(sub_4ead30(&high, &diag, &flags), 1);
    }

    #[test]
    fn rect_scale_vector_and_constants_match_decompile() {
        let a = [(5u32 << 16) | 5, (2u32 << 16) | 2];
        assert!(sub_4ec990(&a, 6, 6));
        assert!(!sub_4ec990(&a, 5, 6));
        assert!(!sub_4ec990(&a, 6, 5));
        let mut buf = [0u32; 16];
        assert_eq!(sub_4f0830(2, &mut buf, 0x1234), 8);
        assert_eq!((buf[4], buf[12]), (0x1234, 0x1234));
        let (mut f8, mut f12, mut f16) = (1.0f32, 2.0f32, 3.0f32);
        sub_4f6850(1, &mut f8, &mut f12, &mut f16, 64.0, 128.0, 192.0);
        assert_eq!((f8, f12, f16), (2.0, 4.0, 6.0));
        let (mut f8, mut f12, mut f16) = (1.0f32, 2.0f32, 3.0f32);
        sub_4f6850(0, &mut f8, &mut f12, &mut f16, 64.0, 128.0, 192.0);
        assert_eq!((f8, f12, f16), (1.0, 2.0, 3.0));
        assert_eq!(sub_4fbb50(33, 3, &[0, 11, 33]), 2);
        assert_eq!(sub_4fbb50(0, 3, &[0, 11, 33]), -1);
        assert_eq!(sub_4fbb50(55, 3, &[0, 11, 33]), -1);
        let mut out = 9;
        assert_eq!(sub_504720(0, &mut out), 1);
        assert_eq!(out, 1_112_363_332);
        let mut out = 9;
        assert_eq!(sub_504720(1, &mut out), 1);
        assert_eq!(out, 1_112_363_332);
        let mut out = 9;
        assert_eq!(sub_504720(2, &mut out), 1);
        assert_eq!(out, 9);
        let a = [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0];
        let b = [9.0f32, 8.0, 7.0, 6.0, 5.0, 4.0, 3.0, 2.0, 1.0];
        let mut o = [0.0f32; 9];
        sub_507490(&a, &b, &mut o);
        assert_eq!(o, [-8.0, -6.0, -4.0, -2.0, 0.0, 2.0, 4.0, 6.0, 8.0]);
        sub_507550(&a, &b, &mut o);
        assert!(o.iter().all(|&x| x == 10.0));
        sub_507610(&a, 2.0, &mut o);
        assert_eq!(o[8], 18.0);
        let (mut o667, mut o668) = (0i32, 0i32);
        assert_eq!(sub_508590(10, 12, &mut o667, &mut o668), -8_355_585);
        assert_eq!((o667, o668), (-8_355_585, -8_355_585));
        assert_eq!(sub_508590(50, 12, &mut o667, &mut o668), -32640);
        assert_eq!(sub_508590(10, 13, &mut o667, &mut o668), -32640);
        assert_eq!(sub_508590(10, 22, &mut o667, &mut o668), -8_355_585);
        let mut dest = [0u32; 5];
        assert_eq!(sub_510570(2, &[0, 3], &[11, 22], &mut dest), 2);
        assert_eq!((dest[1], dest[4]), (11, 22));
        let mut times = [0u32; 72];
        let mut vals = [0u32; 72];
        assert_eq!(sub_511df0(1, 0x12, 1234, &mut times, &mut vals), 144);
        assert_eq!((times[36], vals[36]), (1234, 160));
        sub_511df0(1, 31, 0, &mut times, &mut vals);
        assert_eq!(vals[36], 160);
        sub_511df0(1, 30, 0, &mut times, &mut vals);
        assert_eq!(vals[36], 320);
    }
}
