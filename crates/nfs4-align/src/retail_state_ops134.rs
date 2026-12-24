//! Hundred-and-thirty-fourth small batch: bounded retry polling (API results supplied).

/// `sub_469100`: do at most 9 calls to dword_9E7FB8; stop at first nonzero
/// result and return it; if all zero return last zero.
pub fn sub_469100(results: &[i32]) -> i32 {
    for &v in results.iter().take(9) {
        if v != 0 {
            return v;
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounded_retry_poll_matches_decompile() {
        assert_eq!(sub_469100(&[0, 0, 5, 9]), 5);
        assert_eq!(sub_469100(&[0; 9]), 0);
        assert_eq!(sub_469100(&[7]), 7);
    }
}
