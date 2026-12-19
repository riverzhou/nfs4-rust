//! Hundred-and-fourteenth small batch: case-insensitive property-name lookup and byte swap.

/// `sub_5108F0`: scan variable-length records [(name,d0,d1)], compare
/// stricmp(needle,name); match→out0=bswap32(d0), out1=bswap32(d1), true;
/// none→both0,false.
pub fn sub_5108f0(
    needle: &str,
    records: &[(&str, u32, u32)],
    out0: &mut u32,
    out1: &mut u32,
) -> bool {
    for (name, d0, d1) in records {
        if needle.eq_ignore_ascii_case(name) {
            *out0 = d0.swap_bytes();
            *out1 = d1.swap_bytes();
            return true;
        }
    }
    *out0 = 0;
    *out1 = 0;
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn property_lookup_and_byte_swap_match_decompile() {
        let recs = [("alpha", 0x1122_3344u32, 0x5566_7788u32), ("beta", 1, 2)];
        let (mut o0, mut o1) = (9u32, 9u32);
        assert!(sub_5108f0("ALPHA", &recs, &mut o0, &mut o1));
        assert_eq!((o0, o1), (0x4433_2211, 0x8877_6655));
        assert!(!sub_5108f0("gamma", &recs, &mut o0, &mut o1));
        assert_eq!((o0, o1), (0, 0));
    }
}
