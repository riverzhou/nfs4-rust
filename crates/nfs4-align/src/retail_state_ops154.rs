//! Hundred-and-fifty-fourth small batch: 3 pure allocation-scan, atoi and field-clear helpers.

/// `sub_527350`: scan600 blocks of128B: first block with field0==0→return index;
/// else track block with minimum field0 (<=), return its index. If none tracked
/// return0 (base). Table is always600 entries here.
pub fn sub_527350(fields: &[u32; 600]) -> usize {
    let mut best: Option<usize> = None;
    for i in 0..600 {
        if fields[i] == 0 {
            return i;
        }
        if best.is_none() || fields[i] <= fields[best.unwrap()] {
            best = Some(i);
        }
    }
    best.unwrap_or(0)
}
/// `sub_55A520`: C atoi with caller-supplied IsTable whitespace/digit predicates.
pub fn sub_55a520(s: &[u8], is_space: impl Fn(u8) -> bool, is_digit: impl Fn(u8) -> bool) -> i32 {
    let mut i = 0usize;
    while i < s.len() && is_space(s[i]) {
        i += 1;
    }
    let mut sign = 0u8;
    if i < s.len() && (s[i] == b'+' || s[i] == b'-') {
        sign = s[i];
        i += 1;
    }
    let mut v2 = 0i32;
    while i < s.len() && is_digit(s[i]) {
        v2 = i32::from(s[i]) + 10 * v2 - 48;
        i += 1;
    }
    if sign == b'-' {
        -v2
    } else {
        v2
    }
}
/// `sub_52C0C0`: walk object pointers: if field155 or156 nonzero and <704→0;
/// if field157 nonzero and <1600→0; if field158 nonzero and <1152→0.
pub fn sub_52c0c0(objects: &mut [[i32; 4]]) -> i32 {
    for f in objects.iter_mut() {
        if f[0] != 0 && f[0] < 704 {
            f[0] = 0;
        }
        if f[1] != 0 && f[1] < 704 {
            f[1] = 0;
        }
        if f[2] != 0 && f[2] < 1600 {
            f[2] = 0;
        }
        if f[3] != 0 && f[3] < 1152 {
            f[3] = 0;
        }
    }
    objects.len() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allocation_scan_and_atoi_helpers_match_decompile() {
        let mut f = [7u32; 600];
        f[3] = 0;
        assert_eq!(sub_527350(&f), 3);
        let mut f = [7u32; 600];
        f[2] = 5;
        f[3] = 4;
        f[9] = 4;
        assert_eq!(sub_527350(&f), 9);
        let f = [9u32; 600];
        assert_eq!(sub_527350(&f), 599);
        let sp = |b: u8| matches!(b, b' ' | b'\t' | b'\n' | b'\r');
        let dg = |b: u8| b.is_ascii_digit();
        assert_eq!(sub_55a520(b"  -42xyz", sp, dg), -42);
        assert_eq!(sub_55a520(b"+17", sp, dg), 17);
        assert_eq!(sub_55a520(b"abc", sp, dg), 0);
    }

    #[test]
    fn field_threshold_clears_match_decompile() {
        let mut objs = [[703i32, 704, 1599, 1151]];
        assert_eq!(sub_52c0c0(&mut objs), 1);
        assert_eq!(objs[0], [0, 704, 0, 0]);
        let mut objs = [[-1i32, 0, 1600, 1152]];
        assert_eq!(sub_52c0c0(&mut objs), 1);
        assert_eq!(objs[0], [0, 0, 1600, 1152]);
        let mut objs = [[1i32, 703, 1599, 1151]];
        assert_eq!(sub_52c0c0(&mut objs), 1);
        assert_eq!(objs[0], [0, 0, 0, 0]);
    }
}
