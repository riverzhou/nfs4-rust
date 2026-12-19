//! Hundred-and-twenty-ninth small batch: 76-byte state block copy and gated copies.

/// `sub_470230`: rep movsd 0x13 copies 76 bytes src→dst. If enabled (dword729284
/// nonzero): tmp_a=val_a,tmp_b=val_b; if flag (byte5AEBF2) nonzero:
/// out_a=tmp_a,out_b=tmp_b. Return3.
#[allow(clippy::too_many_arguments)]
pub fn sub_470230(
    dst: &mut [u8; 76],
    src: &[u8; 76],
    enabled: bool,
    flag: bool,
    val_a: u32,
    val_b: u32,
    tmp_a: &mut u32,
    tmp_b: &mut u32,
    out_a: &mut u32,
    out_b: &mut u32,
) -> i32 {
    dst.copy_from_slice(src);
    if enabled {
        *tmp_a = val_a;
        *tmp_b = val_b;
        if flag {
            *out_a = *tmp_a;
            *out_b = *tmp_b;
        }
    }
    3
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocked_state_copy_and_gated_outputs_match_decompile() {
        let src: [u8; 76] = std::array::from_fn(|i| (i * 3 + 1) as u8);
        let mut dst = [0u8; 76];
        let (mut ta, mut tb, mut oa, mut ob) = (9u32, 9u32, 9u32, 9u32);
        assert_eq!(
            sub_470230(&mut dst, &src, false, true, 11, 22, &mut ta, &mut tb, &mut oa, &mut ob),
            3
        );
        assert_eq!(dst, src);
        assert_eq!((ta, tb, oa, ob), (9, 9, 9, 9));
        let mut dst = [0u8; 76];
        let (mut ta, mut tb, mut oa, mut ob) = (9u32, 9u32, 9u32, 9u32);
        assert_eq!(
            sub_470230(&mut dst, &src, true, true, 11, 22, &mut ta, &mut tb, &mut oa, &mut ob),
            3
        );
        assert_eq!((ta, tb, oa, ob), (11, 22, 11, 22));
        let mut dst = [0u8; 76];
        let (mut ta, mut tb, mut oa, mut ob) = (9u32, 9u32, 9u32, 9u32);
        sub_470230(
            &mut dst, &src, true, false, 11, 22, &mut ta, &mut tb, &mut oa, &mut ob,
        );
        assert_eq!((ta, tb, oa, ob), (11, 22, 9, 9));
    }
}
