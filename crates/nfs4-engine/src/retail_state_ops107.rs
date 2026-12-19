//! Hundred-and-seventh small batch: restore 6308-byte state snapshot keeping three live spans.

/// `sub_512690`: save three live spans (offset 0xC len3868, 0xFF4 len66,
/// 0x1036 len98) from globals, copy 6308-byte backup over globals, restore the
/// three saved spans; set five scalar fields; return1.
#[allow(clippy::too_many_arguments)]
pub fn sub_512690(
    globals: &mut [u8; 6308],
    backup: &[u8; 6308],
    source_82ae94: u32,
    d_82909c: &mut u32,
    d_829078: &mut u32,
    d_7c4be4: &mut u32,
    d_8290a0: &mut u32,
    d_853b6c: &mut u32,
) -> i32 {
    let s1 = globals[0x0C..0x0F28].to_vec();
    let s2 = globals[0x1036..0x1098].to_vec();
    let s3 = globals[0x0FF4..0x1036].to_vec();
    globals.copy_from_slice(backup);
    globals[0x0C..0x0F28].copy_from_slice(&s1);
    globals[0x1036..0x1098].copy_from_slice(&s2);
    globals[0x0FF4..0x1036].copy_from_slice(&s3);
    *d_82909c = source_82ae94;
    *d_829078 = 0;
    *d_7c4be4 = 2;
    *d_8290a0 = 2;
    *d_853b6c = 0;
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_restore_with_live_spans_matches_decompile() {
        let original: Vec<u8> = (0..6308).map(|i| (i * 7 + 3) as u8).collect();
        let other: Vec<u8> = (0..6308).map(|i| (i * 11 + 5) as u8).collect();
        let mut g = [0u8; 6308];
        let mut b = [0u8; 6308];
        g.copy_from_slice(&original);
        b.copy_from_slice(&other);
        let (mut a, mut c, mut d, mut e, mut f) = (9u32, 9, 9, 9, 9);
        assert_eq!(
            sub_512690(&mut g, &b, 1234, &mut a, &mut c, &mut d, &mut e, &mut f),
            1
        );
        assert_eq!((a, c, d, e, f), (1234, 0, 2, 2, 0));
        assert_eq!(g[0], other[0]);
        assert_eq!(&g[0x0C..0x0F28], &original[0x0C..0x0F28]);
        assert_eq!(g[0x0F28], other[0x0F28]);
        assert_eq!(&g[0x0FF4..0x1098], &original[0x0FF4..0x1098]);
        assert_eq!(g[0x1098], other[0x1098]);
    }
}
