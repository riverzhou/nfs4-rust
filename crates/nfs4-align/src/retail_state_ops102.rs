//! Hundred-and-second small batch: race object timer reset.

/// `sub_52C1B0`: v2=dword_661AC8[0]; set v2[684]=4 and
/// v2[700]=dword_853B60-dword_853B64+2; return v2.
pub fn sub_52c1b0(
    v2: u32,
    dword_853b64: i32,
    dword_853b60: i32,
    field684: &mut i32,
    field700: &mut i32,
) -> u32 {
    *field684 = 4;
    *field700 = dword_853b60.wrapping_sub(dword_853b64).wrapping_add(2);
    v2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn race_timer_reset_matches_decompile() {
        let (mut f684, mut f700) = (0i32, 0i32);
        assert_eq!(sub_52c1b0(12345, 100, 200, &mut f684, &mut f700), 12345);
        assert_eq!((f684, f700), (4, 102));
        let (mut f684, mut f700) = (0i32, 0i32);
        assert_eq!(sub_52c1b0(77, 200, 100, &mut f684, &mut f700), 77);
        assert_eq!((f684, f700), (4, -98));
    }
}
