//! Hundred-and-twenty-eighth small batch: fixed 0x48-byte global clear.

/// `sub_4194B0`: capstone confirms memset(0x5cce2c,0,0x48) then
/// dword_5CCA3C=0. Returns memset destination.
pub fn sub_4194b0(buf: &mut [u8; 0x48], dword_5cca3c: &mut u32) -> u32 {
    buf.fill(0);
    *dword_5cca3c = 0;
    0x5CCE2C
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_global_clear_matches_decompile() {
        let mut b = [0x7Au8; 0x48];
        let mut d = 9u32;
        assert_eq!(sub_4194b0(&mut b, &mut d), 0x5CCE2C);
        assert!(b.iter().all(|&x| x == 0));
        assert_eq!(d, 0);
    }
}
