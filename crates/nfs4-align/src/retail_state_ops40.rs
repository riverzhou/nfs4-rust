//! Fortieth small batch: bulk copy, tables, power-of-two rounding and state adds.

/// `sub_53DCD0`: copy 50 records of 36 bytes; return49.
pub fn sub_53dcd0(dst: &mut [u8; 1800], src: &[u8; 1800]) -> i32 {
    dst.copy_from_slice(src);
    49
}
/// `sub_542EF0`: denom!=0 && a1!=0 →100*a1/denom into table[a2], return it;
/// else table[a2]=0 and return a2.
pub fn sub_542ef0(a1: i32, denom: i32, a2: usize, table: &mut [u32]) -> i32 {
    if denom != 0 && a1 != 0 {
        let result = 100 * a1 / denom;
        table[a2] = result as u32;
        result
    } else {
        table[a2] = 0;
        a2 as i32
    }
}
/// `sub_54A130`: count nonzero among 32 dwords.
pub fn sub_54a130(vals: &[u32; 32]) -> i32 {
    vals.iter().filter(|&&v| v != 0).count() as i32
}
/// `sub_54D5C0`: find a1 in 8-dword table; zero first match and return4*i,
/// no match returns32.
pub fn sub_54d5c0(a1: u32, table: &mut [u32; 8]) -> i32 {
    for i in 0..8 {
        if a1 == table[i] {
            table[i] = 0;
            return (i * 4) as i32;
        }
    }
    32
}
/// `sub_5529A0`: compare two 2×u16 pairs; if high equal compare low else high.
pub fn sub_5529a0(a1: &[u16; 2], a2: &[u16; 2]) -> i32 {
    if a1[1] == a2[1] {
        i32::from(a1[0]) - i32::from(a2[0])
    } else {
        i32::from(a1[1]) - i32::from(a2[1])
    }
}
/// `sub_55B130`: smallest power of two ≥max(a1,a2), min32; cap256.
pub fn sub_55b130(a1: usize, a2: usize) -> usize {
    let v2 = a1.max(a2);
    if v2 >= 256 {
        return 256;
    }
    let mut i = 5;
    while (1usize << i) < v2 {
        i += 1;
    }
    1usize << i
}
/// `sub_55C850`: copy a2 dwords starting at src[a1] into out; return a2.
pub fn sub_55c850(a1: usize, a2: usize, src: &[u32], out: &mut [u32]) -> i32 {
    out[..a2].copy_from_slice(&src[a1..a1 + a2]);
    a2 as i32
}
/// `sub_55FE30`: result=a2³; writes result copies of -1 to out; returns0.
pub fn sub_55fe30(a2: i32, out: &mut [i32]) -> i32 {
    let mut result = a2 * a2 * a2;
    let mut i = 0usize;
    while result > 0 {
        result -= 1;
        out[i] = -1;
        i += 1;
    }
    result
}
/// `sub_563BD0`: a1>=64→−8；active[3a1]==0→−8；flags[12a1]≠0→−18；else0。
pub fn sub_563bd0(a1: usize, active: &[u32], flags: &[u8]) -> i32 {
    if a1 >= 0x40 {
        return -8;
    }
    let v1 = 3 * a1;
    if active[v1] == 0 {
        return -8;
    }
    if flags[v1 * 4] != 0 {
        return -18;
    }
    0
}
/// `sub_563D2C`: add fields 18,21,23,29,32 always; field25 only if old!=0.
pub fn sub_563d2c(a: &mut [u32; 33], b: &[u32; 33]) {
    a[18] = a[18].wrapping_add(b[18]);
    a[21] = a[21].wrapping_add(b[21]);
    a[23] = a[23].wrapping_add(b[23]);
    a[29] = a[29].wrapping_add(b[29]);
    let v2 = a[25];
    a[32] = a[32].wrapping_add(b[32]);
    if v2 != 0 {
        a[25] = v2.wrapping_add(b[25]);
    }
}
/// `sub_564AF0`: scan count bytes at bytes[4+i] for a1 →1 else0.
pub fn sub_564af0(a1: u8, count: i32, bytes: &[u8]) -> i32 {
    if count <= 0 {
        return 0;
    }
    for i in 0..count as usize {
        if bytes[4 + i] == a1 {
            return 1;
        }
    }
    0
}
/// `sub_564F18`: a1<0→−8；idx=a1&31；active[100idx+12]!=0且id匹配→idx否则−8。
pub fn sub_564f18(a1: i32, ids: &[u32], active: &[u8]) -> i32 {
    if a1 < 0 {
        return -8;
    }
    let idx = (a1 & 0x1F) as usize;
    if active[100 * idx + 12] != 0 && a1 == ids[25 * idx] as i32 {
        idx as i32
    } else {
        -8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bulk_copy_percent_table_and_count_match_decompile() {
        let mut src = [0u8; 1800];
        for (i, b) in src.iter_mut().enumerate() {
            *b = i as u8;
        }
        let mut dst = [0u8; 1800];
        assert_eq!(sub_53dcd0(&mut dst, &src), 49);
        assert_eq!(&dst[..], &src[..]);
        let mut table = [0u32; 5];
        assert_eq!(sub_542ef0(5, 10, 1, &mut table), 50);
        assert_eq!(table[1], 50);
        assert_eq!(sub_542ef0(5, 0, 2, &mut table), 2);
        assert_eq!(table[2], 0);
        assert_eq!(sub_542ef0(0, 10, 3, &mut table), 3);
        let mut vals = [0u32; 32];
        vals[0] = 1;
        vals[5] = 2;
        vals[31] = 3;
        assert_eq!(sub_54a130(&vals), 3);
        let mut tab = [0u32; 8];
        tab[3] = 77;
        assert_eq!(sub_54d5c0(77, &mut tab), 12);
        assert_eq!(tab[3], 0);
        assert_eq!(sub_54d5c0(77, &mut tab), 32);
    }

    #[test]
    fn pair_compare_rounding_copy_and_cube_match_decompile() {
        assert_eq!(sub_5529a0(&[5, 2], &[3, 2]), 2);
        assert_eq!(sub_5529a0(&[5, 9], &[3, 2]), 7);
        assert_eq!(sub_55b130(0, 0), 32);
        assert_eq!(sub_55b130(1, 100), 128);
        assert_eq!(sub_55b130(100, 50), 128);
        assert_eq!(sub_55b130(256, 1), 256);
        assert_eq!(sub_55b130(300, 1), 256);
        let src = [10u32, 20, 30, 40];
        let mut out = [0u32; 3];
        assert_eq!(sub_55c850(1, 2, &src, &mut out), 2);
        assert_eq!(&out[..2], &[20, 30]);
        let mut vals = [9i32; 9];
        assert_eq!(sub_55fe30(2, &mut vals), 0);
        assert!(vals[..8].iter().all(|&v| v == -1));
        assert_eq!(vals[8], 9);
    }

    #[test]
    fn status_flags_state_add_and_id_lookup_match_decompile() {
        let mut active = vec![0u32; 3 * 3];
        let mut flags = vec![0u8; 12 * 3];
        active[3] = 1;
        assert_eq!(sub_563bd0(1, &active, &flags), 0);
        flags[12] = 1;
        assert_eq!(sub_563bd0(1, &active, &flags), -18);
        assert_eq!(sub_563bd0(2, &active, &flags), -8);
        assert_eq!(sub_563bd0(64, &active, &flags), -8);
        let mut a = [1u32; 33];
        let mut b = [2u32; 33];
        a[25] = 0;
        b[25] = 5;
        sub_563d2c(&mut a, &b);
        assert_eq!((a[18], a[21], a[23], a[25]), (3, 3, 3, 0));
        assert_eq!((a[29], a[32]), (3, 3));
        let mut a = [1u32; 33];
        a[25] = 1;
        sub_563d2c(&mut a, &b);
        assert_eq!(a[25], 6);
        let bytes = [0u8, 0, 0, 0, 0x11, 0x22, 0x33];
        assert_eq!(sub_564af0(0x22, 3, &bytes), 1);
        assert_eq!(sub_564af0(0x44, 3, &bytes), 0);
        assert_eq!(sub_564af0(0x11, 0, &bytes), 0);
        let mut ids = vec![0u32; 25 * 4];
        ids[25 * 2] = 2;
        let mut active = vec![0u8; 100 * 4];
        active[100 * 2 + 12] = 1;
        assert_eq!(sub_564f18(2, &ids, &active), 2);
        assert_eq!(sub_564f18(3, &ids, &active), -8);
        assert_eq!(sub_564f18(-1, &ids, &active), -8);
    }
}
