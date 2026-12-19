//! Hundred-and-twenty-seventh small batch: CD audio MCI wrappers (API status supplied).

/// `sub_4216E0`: mci "open" result; if result==0 set flag=1; return result.
pub fn sub_4216e0(result: i32, flag: &mut u32) -> i32 {
    if result == 0 {
        *flag = 1;
    }
    result
}
/// `sub_421720`: mci "close" result; if result==0 set flag=0; return result.
pub fn sub_421720(result: i32, flag: &mut u32) -> i32 {
    if result == 0 {
        *flag = 0;
    }
    result
}
/// `sub_4208C0`: query MCI status string then atoi → dword_5CEA78; return it.
/// The atoi result is supplied by caller.
pub fn sub_4208c0(atoi_result: i32, dword_5cea78: &mut i32) -> i32 {
    *dword_5cea78 = atoi_result;
    atoi_result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mci_status_wrappers_match_decompile() {
        let mut flag = 0u32;
        assert_eq!(sub_4216e0(0, &mut flag), 0);
        assert_eq!(flag, 1);
        assert_eq!(sub_4216e0(5, &mut flag), 5);
        assert_eq!(flag, 1);
        assert_eq!(sub_421720(0, &mut flag), 0);
        assert_eq!(flag, 0);
        flag = 1;
        assert_eq!(sub_421720(7, &mut flag), 7);
        assert_eq!(flag, 1);
        let mut g = 9i32;
        assert_eq!(sub_4208c0(-5, &mut g), -5);
        assert_eq!(g, -5);
    }
}
