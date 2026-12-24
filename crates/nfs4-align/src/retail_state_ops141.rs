//! Hundred-and-forty-first small batch: chained fwrite success predicate.

/// `sub_453170`: seek0 then return first5 fwrite results all ==1 and
/// (a2==0 or sixth result==1). Individual I/O results are supplied.
pub fn sub_453170(a2: u32, write_ok: &[bool; 6]) -> i32 {
    i32::from(
        write_ok[0]
            && write_ok[1]
            && write_ok[2]
            && write_ok[3]
            && write_ok[4]
            && (a2 == 0 || write_ok[5]),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chained_fwrite_success_predicate_matches_decompile() {
        assert_eq!(sub_453170(0, &[true, true, true, true, true, false]), 1);
        assert_eq!(sub_453170(5, &[true, true, true, true, true, true]), 1);
        assert_eq!(sub_453170(5, &[true, true, true, true, true, false]), 0);
        assert_eq!(sub_453170(0, &[true, false, true, true, true, true]), 0);
    }
}
