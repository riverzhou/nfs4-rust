//! Forty-fourth small batch: unsigned division, table map, list walk, filter.

/// `sub_5687A0`: 32-step restoring division of 64-bit (a2:a1) by a3 → quotient.
pub fn sub_5687a0(mut a1: u32, mut a2: u32, a3: u32) -> i32 {
    let mut v6: i32 = 0;
    for _ in 0..32 {
        v6 = v6.wrapping_mul(2);
        a2 = (a1 >> 31).wrapping_add(a2.wrapping_mul(2));
        a1 = a1.wrapping_mul(2);
        if a2 >= a3 {
            v6 = v6.wrapping_add(1);
            a2 = a2.wrapping_sub(a3);
        }
    }
    v6
}
/// `sub_568DAE`: do-while maps a3 bytes via table to dwords; at least one.
pub fn sub_568dae(src: &[u8], a3: i32, table: &[u32], out: &mut [u32]) -> usize {
    let n = if a3 <= 1 { 1 } else { a3 as usize };
    for i in 0..n {
        out[i] = table[src[i] as usize];
    }
    n
}
/// `sub_56DDB0`: follow linked list, decrement a2 each node, break at −1.
pub fn sub_56ddb0(head: u32, mut a2: i32, next: &[u32]) -> u32 {
    let mut result = head;
    while result != 0 {
        a2 -= 1;
        if a2 == -1 {
            break;
        }
        result = next[result as usize];
    }
    result
}
/// `sub_57C5C0`: fill table[u8(r)] = (int)(r*256.0) for r=-128..=127; return128.
pub fn sub_57c5c0(table: &mut [i32; 256]) -> i32 {
    let mut r = -128i32;
    loop {
        let v2 = (f64::from(r) * 256.0) as i32;
        let v3 = r as i8 as u8 as usize;
        table[v3] = v2;
        r += 1;
        if r > 127 {
            break;
        }
    }
    r
}
/// `sub_551C60`: byte filter: copy nonzero bytes, skip zeros advancing destination.
/// Returns final source index consumed.
pub fn sub_551c60(src: &[u8], dst: &mut [u8], mut n: usize) -> usize {
    let mut si = 0usize;
    let mut di = 0usize;
    loop {
        while src[si] == 0 {
            si += 1;
            di += 1;
            n -= 1;
            if n == 0 {
                return si;
            }
        }
        dst[di] = src[si];
        si += 1;
        di += 1;
        n -= 1;
        if n == 0 {
            break;
        }
    }
    si
}
/// `sub_551CE0`: dword filter: copy only entries with nonzero high byte.
pub fn sub_551ce0(src: &[u32], dst: &mut [u32], mut n: usize) -> usize {
    let mut si = 0usize;
    let mut di = 0usize;
    loop {
        while (src[si] >> 24) == 0 {
            si += 1;
            di += 1;
            n -= 1;
            if n == 0 {
                return si;
            }
        }
        dst[di] = src[si];
        si += 1;
        di += 1;
        n -= 1;
        if n == 0 {
            break;
        }
    }
    si
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn division_table_map_and_list_walk_match_decompile() {
        assert_eq!(sub_5687a0(100, 0, 7), 14);
        assert_eq!(sub_5687a0(0xFFFF_FFFF, 1, 2), -1); // 0xFFFFFFFF quotient as i32
        assert_eq!(sub_5687a0(50, 0, 100), 0);
        let table: Vec<u32> = (0u32..256).map(|x| x * 3).collect();
        let mut out = [0u32; 4];
        assert_eq!(sub_568dae(&[1, 2, 3], 3, &table, &mut out), 3);
        assert_eq!(&out[..3], &[3, 6, 9]);
        let mut out = [0u32; 4];
        assert_eq!(sub_568dae(&[4], 0, &table, &mut out), 1);
        assert_eq!(out[0], 12);
        let next = [0u32, 2, 3, 0];
        assert_eq!(sub_56ddb0(1, 0, &next), 1);
        assert_eq!(sub_56ddb0(1, 1, &next), 2);
        assert_eq!(sub_56ddb0(1, 2, &next), 3);
        assert_eq!(sub_56ddb0(1, 3, &next), 0);
    }

    #[test]
    fn signed_table_and_filters_match_decompile() {
        let mut t = [0i32; 256];
        assert_eq!(sub_57c5c0(&mut t), 128);
        assert_eq!(t[0], 0);
        assert_eq!(t[128], -32768);
        assert_eq!(t[255], -256);
        assert_eq!(t[127], 32512);
        let mut dst = [9u8; 8];
        assert_eq!(sub_551c60(&[0, 5, 0, 6], &mut dst, 4), 4);
        assert_eq!(dst, [9, 5, 9, 6, 9, 9, 9, 9]);
        let mut dst = [9u32; 8];
        // src dwords: high-byte nonzero filter, count4
        assert_eq!(
            sub_551ce0(&[0, 0x0100_0022, 0, 0x0200_0033], &mut dst, 4),
            4
        );
        assert_eq!(dst, [9, 0x0100_0022, 9, 0x0200_0033, 9, 9, 9, 9]);
        let mut dst = [9u32; 8];
        assert_eq!(sub_551ce0(&[0, 0x0100_0022], &mut dst, 2), 2);
        assert_eq!(dst[0], 9);
    }
}
