//! Ninety-first small batch: sign normalization of two int pointers.

/// `sub_57C980`: calls sub_586A40 (result passed as initial_result), then
/// normalizes negative *a2 and/or *a1 to positive. Returns the positive value
/// of the last normalized argument, else initial_result.
pub fn sub_57c980(initial_result: i32, a1: &mut i32, a2: &mut i32) -> i32 {
    let v4 = *a2;
    if v4 < 0 {
        let result = -v4;
        *a2 = result;
        let v5 = *a1;
        if v5 >= 0 {
            return result;
        }
        *a1 = -v5;
        return -v5;
    }
    let v5 = *a1;
    if v5 < 0 {
        *a1 = -v5;
        return -v5;
    }
    initial_result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signed_normalization_matches_decompile() {
        let (mut a1, mut a2) = (5i32, 3i32);
        assert_eq!(sub_57c980(7, &mut a1, &mut a2), 7);
        assert_eq!((a1, a2), (5, 3));
        let (mut a1, mut a2) = (-5i32, 3i32);
        assert_eq!(sub_57c980(7, &mut a1, &mut a2), 5);
        assert_eq!((a1, a2), (5, 3));
        let (mut a1, mut a2) = (5i32, -3i32);
        assert_eq!(sub_57c980(7, &mut a1, &mut a2), 3);
        assert_eq!((a1, a2), (5, 3));
        let (mut a1, mut a2) = (-5i32, -3i32);
        assert_eq!(sub_57c980(7, &mut a1, &mut a2), 5);
        assert_eq!((a1, a2), (5, 3));
    }
}
