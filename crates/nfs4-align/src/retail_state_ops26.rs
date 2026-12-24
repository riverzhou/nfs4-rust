//! Twenty-sixth small batch: lighting/angle field formulas and lookup selectors.

/// `sub_406FD0`: pick a base float from flag496/field324, add field724*0.00391.
pub fn sub_406fd0(flag496: u8, field324: u32, field724: i32, field684: &mut f32) {
    let bits = if flag496 & 4 == 0 || field324 != 0 {
        1_103_626_240
    } else {
        1_092_616_192
    };
    let base = f32::from_bits(bits);
    *field684 = (f64::from(field724) * 0.00391 + f64::from(base)) as f32;
}
/// `sub_407040`: threshold field672>=20.0 selects base; add field724*0.00391.
pub fn sub_407040(field672: f32, field724: i32, field684: &mut f32) {
    let bits = if field672 >= 20.0 {
        1_112_014_848
    } else {
        1_108_082_688
    };
    let base = f32::from_bits(bits);
    *field684 = (f64::from(field724) * 0.00391 + f64::from(base)) as f32;
}
/// `sub_4C19F0`: read signed high16 of 4 unaligned dwords indexed by four globals.
/// `table[idx+1]` as i16 is the shifted value.
pub fn sub_4c19f0(
    table: &[u16],
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
    out: &mut [i32; 4],
) -> i32 {
    for (k, idx) in [i0, i1, i2, i3].into_iter().enumerate() {
        out[k] = (table[idx + 1] as i16) as i32;
    }
    out[3]
}
/// `sub_40A500`: nested index lookup via 8-stride maps into two output arrays.
pub fn sub_40a500(
    nested_index: usize,
    map98: &[u32],
    map9c: &[u32],
    arr40: &[u32],
    arr60: &[u32],
) -> (u32, u32) {
    let i98 = map98[8 * nested_index] as usize;
    let i9c = map9c[8 * nested_index] as usize;
    (arr40[i98], arr60[i9c])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lighting_formula_gates_match_decompile() {
        let mut f = 0.0f32;
        sub_406fd0(0, 0, 0, &mut f);
        assert_eq!(f.to_bits(), 1_103_626_240);
        sub_406fd0(4, 0, 0, &mut f);
        assert_eq!(f.to_bits(), 1_092_616_192);
        sub_406fd0(4, 1, 0, &mut f);
        assert_eq!(f.to_bits(), 1_103_626_240);
        sub_406fd0(0, 0, 100, &mut f);
        let expected = (100.0f64 * 0.00391 + f64::from(f32::from_bits(1_103_626_240))) as f32;
        assert_eq!(f, expected);
        let mut f = 0.0f32;
        sub_407040(20.0, 0, &mut f);
        assert_eq!(f.to_bits(), 1_112_014_848);
        sub_407040(19.99, 0, &mut f);
        assert_eq!(f.to_bits(), 1_108_082_688);
        sub_407040(20.0, 100, &mut f);
        let expected = (100.0f64 * 0.00391 + f64::from(f32::from_bits(1_112_014_848))) as f32;
        assert_eq!(f, expected);
    }

    #[test]
    fn unaligned_word_and_nested_lookup_match_decompile() {
        let table = [0u16, 0xFFFE, 0x1234, 0xFFFF];
        let mut out = [0i32; 4];
        assert_eq!(sub_4c19f0(&table, 0, 1, 2, 1, &mut out), 0x1234);
        assert_eq!(out, [-2, 0x1234, -1, 0x1234]);
        let mut map98 = vec![0u32; 8];
        let mut map9c = vec![0u32; 8];
        map98[0] = 2;
        map9c[0] = 1;
        let arr40 = [0u32, 11, 22];
        let arr60 = [0u32, 33, 44];
        assert_eq!(sub_40a500(0, &map98, &map9c, &arr40, &arr60), (22, 33));
    }
}
