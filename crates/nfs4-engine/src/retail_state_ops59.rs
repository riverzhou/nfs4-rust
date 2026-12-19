//! Fifty-ninth small batch: palette triple copy, 16-bit bit refill, flag predicate.

/// `sub_55C800`: copy a2 palette records from index a1 as [b2,b1,b0] triples.
pub fn sub_55c800(a1: usize, a2: usize, table: &[u8], out: &mut [u8]) -> usize {
    for k in 0..a2 {
        let off = 4 * (a1 + k);
        out[3 * k] = table[off + 2];
        out[3 * k + 1] = table[off + 1];
        out[3 * k + 2] = table[off];
    }
    a2
}
/// `sub_5567B0`: consume bits from 16-bit refill buffer; refill when leftover<16.
/// `ptr` is a u16 index; returns new ptr when refilled, else consume count.
pub fn sub_5567b0(
    consume: u32,
    data: &[u16],
    ptr: &mut usize,
    bits: &mut u32,
    count: &mut u32,
) -> u32 {
    let v1 = count.wrapping_sub(consume);
    let v2 = bits.wrapping_shl(consume);
    if v1 < 16 {
        let v3 = u32::from(data[*ptr]);
        *ptr += 1;
        *bits = v3.wrapping_shl(16 - v1) | v2;
        *count = v1 + 16;
        *ptr as u32
    } else {
        *bits = v2;
        *count = v1;
        consume
    }
}
/// `sub_4A5140`: flag predicate returns0 on mismatch, 0 if bit5 and equal,
/// else1.
pub fn sub_4a5140(a2: u8, byte504: u8, field684: i32, a3: i32) -> i32 {
    if (a2 & 4 != 0 && byte504 & 2 == 0)
        || (a2 & 8 != 0 && byte504 & 4 == 0)
        || (a2 & 1 != 0 && byte504 & 2 != 0)
        || (a2 & 2 != 0 && byte504 & 4 != 0)
        || (a2 & 0x10 != 0 && field684 != a3)
    {
        return 0;
    }
    if a2 & 0x20 != 0 && field684 == a3 {
        return a3 ^ field684;
    }
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_triple_and_bit_refill_match_decompile() {
        let mut table = [0u8; 32];
        table[4] = 0xAA;
        table[5] = 0xBB;
        table[6] = 0xCC;
        table[8] = 0x11;
        table[9] = 0x22;
        table[10] = 0x33;
        let mut out = [0u8; 6];
        assert_eq!(sub_55c800(1, 2, &table, &mut out), 2);
        assert_eq!(out, [0xCC, 0xBB, 0xAA, 0x33, 0x22, 0x11]);
        let data = [0xABCDu16, 0x1234, 0x5678];
        let (mut ptr, mut bits, mut count) = (0usize, 0u32, 0u32);
        assert_eq!(sub_5567b0(0, &data, &mut ptr, &mut bits, &mut count), 1);
        assert_eq!((ptr, count), (1, 16));
        assert_eq!(bits, 0xABCD << 16);
        assert_eq!(sub_5567b0(8, &data, &mut ptr, &mut bits, &mut count), 2);
        assert_eq!((ptr, count), (2, 24));
        assert_eq!(
            bits,
            (0x1234u32 << 8) | ((0xABCDu16 as u32) << 24)
        );
    }

    #[test]
    fn flag_predicate_matches_decompile() {
        assert_eq!(sub_4a5140(0, 0, 3, 4), 1);
        assert_eq!(sub_4a5140(4, 0, 3, 4), 0);
        assert_eq!(sub_4a5140(4, 2, 3, 4), 1);
        assert_eq!(sub_4a5140(8, 0, 3, 4), 0);
        assert_eq!(sub_4a5140(8, 4, 3, 4), 1);
        assert_eq!(sub_4a5140(1, 2, 3, 4), 0);
        assert_eq!(sub_4a5140(2, 4, 3, 4), 0);
        assert_eq!(sub_4a5140(0x10, 0, 4, 4), 1);
        assert_eq!(sub_4a5140(0x10, 0, 3, 4), 0);
        assert_eq!(sub_4a5140(0x20, 0, 4, 4), 0);
        assert_eq!(sub_4a5140(0x20, 0, 3, 4), 1);
    }
}
