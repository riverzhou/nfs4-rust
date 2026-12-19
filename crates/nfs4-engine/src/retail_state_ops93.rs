//! Ninety-third small batch: entry countdown and optional callback result.

/// `sub_5663E4`: entry = table[result]; entry.field20 -= a2; if entry field32
/// nonzero invoke callback(a3) and return its result, else return result.
/// Model entries as [field20, callback_present] and callback results by index.
pub fn sub_5663e4(
    result: u32,
    a2: u32,
    a3: i32,
    entries: &mut [[u32; 2]],
    callback_results: &[i32],
) -> i32 {
    let _ = a3;
    let e = &mut entries[result as usize];
    e[0] = e[0].wrapping_sub(a2);
    if e[1] != 0 {
        callback_results[result as usize]
    } else {
        result as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entry_countdown_and_optional_callback_match_decompile() {
        let mut entries = [[10u32, 0], [20, 1]];
        let cbs = [0i32, 77];
        assert_eq!(sub_5663e4(0, 5, 3, &mut entries, &cbs), 0);
        assert_eq!(entries[0][0], 5);
        assert_eq!(sub_5663e4(1, 5, 3, &mut entries, &cbs), 77);
        assert_eq!(entries[1][0], 15);
        assert_eq!(sub_5663e4(1, 30, 3, &mut entries, &cbs), 77);
        assert_eq!(entries[1][0], u32::MAX - 14);
    }
}
