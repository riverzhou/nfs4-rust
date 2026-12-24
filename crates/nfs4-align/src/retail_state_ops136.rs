//! Hundred-and-thirty-sixth small batch: CD status refresh and stop wrapper.

/// `sub_420B90`: clear dword_5CEA70=0; if (dword_7C3CF8==0 && dword_7C3CEC==0)
/// query status and store atoi result to dword_5ADCEC; return MCI stop result.
pub fn sub_420b90(
    dword_7c3cf8: u32,
    dword_7c3cec: i32,
    atoi_result: i32,
    stop_result: i32,
    dword_5cea70: &mut u32,
    dword_5adcec: &mut i32,
) -> i32 {
    *dword_5cea70 = 0;
    if dword_7c3cf8 == 0 && dword_7c3cec == 0 {
        *dword_5adcec = atoi_result;
    }
    stop_result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cd_status_refresh_and_stop_wrapper_matches_decompile() {
        let (mut flag, mut cur) = (9u32, 9i32);
        assert_eq!(sub_420b90(0, 0, 42, 7, &mut flag, &mut cur), 7);
        assert_eq!((flag, cur), (0, 42));
        let (mut flag, mut cur) = (9u32, 9i32);
        assert_eq!(sub_420b90(1, 0, 42, 7, &mut flag, &mut cur), 7);
        assert_eq!((flag, cur), (0, 9));
        let (mut flag, mut cur) = (9u32, 9i32);
        assert_eq!(sub_420b90(0, 2, 42, 7, &mut flag, &mut cur), 7);
        assert_eq!((flag, cur), (0, 9));
    }
}
