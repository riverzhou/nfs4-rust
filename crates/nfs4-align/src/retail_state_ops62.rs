//! Sixty-second small batch: case-insensitive table lookup and keyed insertion.

/// `sub_492490`: case-insensitive name table lookup; returns 48*i offset.
pub fn sub_492490(needle: &str, names: &[&str], count: usize) -> Option<usize> {
    for i in 0..count {
        if needle.eq_ignore_ascii_case(names[12 * i]) {
            return Some(48 * i);
        }
    }
    None
}
/// `sub_4E89B0`: insertion of a1 into 1-based keys/vals sorted ascending.
/// v5 is vals[count+1] before shifting; returns v5. Count increments.
pub fn sub_4e89b0(a1: u32, count: &mut u32, keys: &mut [u32], vals: &mut [u32]) -> u32 {
    let v1 = *count as usize;
    let v5 = vals[v1 + 1];
    let mut i = v1;
    while i > 0 && a1 <= keys[i] {
        keys[i + 1] = keys[i];
        vals[i + 1] = vals[i];
        i -= 1;
    }
    keys[i + 1] = a1;
    vals[i + 1] = v5;
    *count = v1 as u32 + 1;
    v5
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_table_lookup_matches_decompile() {
        let mut names = vec![""; 36];
        names[0] = "alpha";
        names[12] = "beta";
        names[24] = "gamma";
        assert_eq!(sub_492490("beta", &names, 3), Some(48));
        assert_eq!(sub_492490("BETA", &names, 3), Some(48));
        assert_eq!(sub_492490("alpha", &names, 3), Some(0));
        assert_eq!(sub_492490("alpha", &names, 0), None);
        assert_eq!(sub_492490("delta", &names, 3), None);
    }

    #[test]
    fn keyed_insertion_matches_decompile() {
        let mut keys = [0u32; 8];
        let mut vals = [0u32; 8];
        let mut count = 0u32;
        vals[1] = 100; // slot count+1 sentinel for first insertion
        assert_eq!(sub_4e89b0(5, &mut count, &mut keys, &mut vals), 100);
        assert_eq!((count, keys[1], vals[1]), (1, 5, 100));
        vals[2] = 0;
        assert_eq!(sub_4e89b0(3, &mut count, &mut keys, &mut vals), 0);
        assert_eq!(
            (count, keys[1], vals[1], keys[2], vals[2]),
            (2, 3, 0, 5, 100)
        );
        vals[3] = 7;
        assert_eq!(sub_4e89b0(4, &mut count, &mut keys, &mut vals), 7);
        assert_eq!((keys[1], keys[2], keys[3]), (3, 4, 5));
        assert_eq!((vals[1], vals[2], vals[3]), (0, 7, 100));
    }
}
