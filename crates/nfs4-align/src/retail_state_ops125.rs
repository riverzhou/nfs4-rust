//! Hundred-and-twenty-fifth small batch: flag clear and optional global release.

/// `sub_4917A0`: clears byte_729454. Decompiled return rax is only partially
/// initialized; model as no return value.
pub fn sub_4917a0(byte_729454: &mut u8) {
    *byte_729454 = 0;
}
/// `sub_451EE0`: if dword_67EC0C nonnull release it; clear to 0; return1.
pub fn sub_451ee0(dword_67ec0c: &mut Option<u32>) -> i32 {
    if dword_67ec0c.is_some() {
        *dword_67ec0c = None;
    }
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flag_clear_and_optional_global_release_match_decompile() {
        let mut flag = 7u8;
        sub_4917a0(&mut flag);
        assert_eq!(flag, 0);
        let mut g = Some(11u32);
        assert_eq!(sub_451ee0(&mut g), 1);
        assert_eq!(g, None);
        let mut g = None;
        assert_eq!(sub_451ee0(&mut g), 1);
        assert_eq!(g, None);
    }
}
