//! Thirty-first small batch: packet write, scan, string compare, list pop, time adjust.

/// `sub_407AA0`: write fields into a 12-byte packet.
pub fn sub_407aa0(buf: &mut [u8; 12], a2: u8, a3: u16, a4: u32, a5: u16, a6: u8) {
    buf[0] = a2;
    buf[1] = 0;
    buf[2..4].copy_from_slice(&a3.to_le_bytes());
    buf[4..6].copy_from_slice(&a5.to_le_bytes());
    buf[6] = a6;
    buf[8..12].copy_from_slice(&a4.to_le_bytes());
}
/// `sub_409F60`: scan i from15 while active[8*i]==0; pick value==a2 and
/// names not equal (case-insensitive); write i into out; return count.
pub fn sub_409f60(
    a2: u32,
    a3: &str,
    a4: &str,
    active: &[u32],
    values: &[u32],
    out: &mut [u32],
) -> i32 {
    let mut v7 = 0usize;
    let mut i = 15usize;
    while active[8 * i] == 0 {
        if values[8 * i] == a2 && !a3.eq_ignore_ascii_case(a4) {
            out[v7] = i as u32;
            v7 += 1;
        }
        i += 1;
    }
    v7 as i32
}
/// `sub_474500`: strcmp(a1, *a2+16) sign.
pub fn sub_474500(a1: &str, a2: &str) -> i32 {
    match a1.cmp(a2) {
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Greater => 1,
    }
}
/// `sub_471F20`: pop head via first dword next-index; return new head or 0.
pub fn sub_471f20(head: &mut u32, next: &[u32]) -> u32 {
    if *head == 0 {
        return 0;
    }
    *head = next[*head as usize];
    *head
}
/// `sub_4D1240`: if float field equals integer global, set it to (global-1) as f32.
pub fn sub_4d1240(field8: &mut f32, field12: &mut f32, d853a98: i32, d853a9c: i32) {
    if f64::from(*field12) == f64::from(d853a98) {
        *field12 = (d853a98 - 1) as f32;
    }
    if f64::from(*field8) == f64::from(d853a9c) {
        *field8 = (d853a9c - 1) as f32;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packet_write_scan_and_strcmp_match_decompile() {
        let mut b = [0u8; 12];
        sub_407aa0(&mut b, 0x11, 0x2233, 0x44556677, 0x8899, 0xAA);
        assert_eq!(&b[..2], &[0x11, 0]);
        assert_eq!(u16::from_le_bytes([b[2], b[3]]), 0x2233);
        assert_eq!(u16::from_le_bytes([b[4], b[5]]), 0x8899);
        assert_eq!(b[6], 0xAA);
        assert_eq!(b[7], 0);
        assert_eq!(u32::from_le_bytes([b[8], b[9], b[10], b[11]]), 0x44556677);
        let mut active = vec![1u32; 8 * 20];
        let mut values = vec![0u32; 8 * 20];
        active[8 * 15] = 0;
        active[8 * 16] = 0;
        active[8 * 17] = 1;
        values[8 * 15] = 7;
        values[8 * 16] = 7;
        let mut out = [0u32; 4];
        assert_eq!(
            sub_409f60(7, "alpha", "beta", &active, &values, &mut out),
            2
        );
        assert_eq!(out[..2], [15, 16]);
        assert_eq!(
            sub_409f60(7, "alpha", "ALPHA", &active, &values, &mut out),
            0
        );
        assert_eq!(sub_474500("abc", "abc"), 0);
        assert_eq!(sub_474500("abc", "abd"), -1);
        assert_eq!(sub_474500("abd", "abc"), 1);
    }

    #[test]
    fn list_pop_and_time_adjust_match_decompile() {
        let next = [0u32, 2, 3, 0];
        let mut head = 1u32;
        assert_eq!(sub_471f20(&mut head, &next), 2);
        assert_eq!(sub_471f20(&mut head, &next), 3);
        assert_eq!(sub_471f20(&mut head, &next), 0);
        assert_eq!(sub_471f20(&mut head, &next), 0);
        let (mut f8, mut f12) = (5.0f32, 10.0f32);
        sub_4d1240(&mut f8, &mut f12, 10, 5);
        assert_eq!((f8, f12), (4.0, 9.0));
        sub_4d1240(&mut f8, &mut f12, 10, 5);
        assert_eq!((f8, f12), (4.0, 9.0));
    }
}
