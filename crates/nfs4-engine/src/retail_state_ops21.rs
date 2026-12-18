//! Twenty-first small batch: packet frame stores, byte interpolation and parsers.

/// `sub_47A070`: store three fields at stride28 keyed by byte index.
pub fn sub_47a070(
    idx: u8,
    f4: u32,
    f8: u32,
    f12: u32,
    d90: &mut [u32],
    d94: &mut [u32],
    d98: &mut [u32],
) -> u32 {
    let i = 28 * idx as usize;
    d90[i] = f4;
    d94[i] = f8;
    d98[i] = f12;
    f12
}
/// `sub_4BA960`: if byte89!=0 copy table words into field14/12 indexed by field90>>16.
pub fn sub_4ba960(
    byte89: u8,
    field90: u32,
    table926e: &[u16],
    table9258: &[u16],
    word14: &mut u16,
    word12: &mut u16,
) {
    if byte89 != 0 {
        let idx = (field90 >> 16) as usize;
        *word14 = table926e[idx];
        *word12 = table9258[idx];
    }
}
/// `sub_4C19C0`: copy 6 defaults, select by dword_8287B8 into dword_7C3C10.
pub fn sub_4c19c0(defaults: &[u32; 6], idx: usize, d7c3c10: &mut u32) -> u32 {
    let result = defaults[idx];
    *d7c3c10 = result;
    result
}
/// `sub_4E9740`: per-byte linear interpolation with factor a3 in 0..=0x10000.
pub fn sub_4e9740(a1: u32, a2: u32, a3: u32) -> u32 {
    let mut result = 0u32;
    for shift in [0u32, 8, 16, 24] {
        let av = (a1 >> shift) & 0xFF;
        let bv = (a2 >> shift) & 0xFF;
        let v = (av * a3 + (0x10000 - a3) * bv) >> 16;
        result |= (v as u8 as u32) << shift;
    }
    result
}
/// `sub_506D70`: lerp four f32 values by a3.
pub fn sub_506d70(a1: &[f32; 4], a2: &[f32; 4], a3: f32, a4: &mut [f32; 4]) {
    let v6 = 1.0 - a3;
    for i in 0..4 {
        a4[i] = a1[i] * v6 + a2[i] * a3;
    }
}
/// `sub_507F70`: normalize char: non-hyphen/alnum lower or high bytes minus32.
pub fn sub_507f70(mut result: u8) -> u8 {
    let upper_or_digit = (0x30..=0x39).contains(&result) || (0x41..=0x5A).contains(&result);
    let lower_or_high = (0x61..=0x7A).contains(&result) || result >= 0xE0;
    if result != 45 && !upper_or_digit && lower_or_high {
        result -= 32;
    }
    result
}
/// `sub_48E760`: parse " 0xHEX" first, else signed decimal; failure 0.
pub fn sub_48e760(s: &str) -> i32 {
    let trimmed = s.trim_start();
    if let Some(h) = trimmed
        .strip_prefix("0x")
        .or_else(|| trimmed.strip_prefix("0X"))
    {
        return i32::from_str_radix(h, 16).unwrap_or(0);
    }
    trimmed.parse::<i32>().unwrap_or(0)
}
/// `sub_48E7C0`: parse leading float literal; failure 0.0.
pub fn sub_48e7c0(s: &str) -> f32 {
    s.trim_start().parse::<f32>().unwrap_or(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_store_table_word_and_default_select_match_decompile() {
        let mut a = vec![0u32; 28 * 4];
        let mut b = vec![0u32; 28 * 4];
        let mut c = vec![0u32; 28 * 4];
        assert_eq!(sub_47a070(2, 11, 22, 33, &mut a, &mut b, &mut c), 33);
        assert_eq!((a[56], b[56], c[56]), (11, 22, 33));
        assert_eq!(a[0], 0);
        let table926e = [10u16, 20, 30];
        let table9258 = [40u16, 50, 60];
        let (mut w14, mut w12) = (0u16, 0u16);
        sub_4ba960(0, 2 << 16, &table926e, &table9258, &mut w14, &mut w12);
        assert_eq!((w14, w12), (0, 0));
        sub_4ba960(1, 2 << 16, &table926e, &table9258, &mut w14, &mut w12);
        assert_eq!((w14, w12), (30, 60));
        let defaults = [5u32, 6, 7, 8, 9, 10];
        let mut out = 0u32;
        assert_eq!(sub_4c19c0(&defaults, 3, &mut out), 8);
        assert_eq!(out, 8);
    }

    #[test]
    fn interpolation_char_normalize_and_string_parsers_match_decompile() {
        assert_eq!(sub_4e9740(0x11223344, 0xAABBCCDD, 0x10000), 0x11223344);
        assert_eq!(sub_4e9740(0x11223344, 0xAABBCCDD, 0), 0xAABBCCDD);
        assert_eq!(sub_4e9740(0x10203040, 0x20304050, 0x8000), 0x18283848);
        let a = [1.0f32, 2.0, 3.0, 4.0];
        let b = [5.0f32, 6.0, 7.0, 8.0];
        let mut out = [0.0f32; 4];
        sub_506d70(&a, &b, 0.25, &mut out);
        assert_eq!(out, [2.0, 3.0, 4.0, 5.0]);
        assert_eq!(sub_507f70(b'a'), b'A');
        assert_eq!(sub_507f70(0xE0), 0xC0);
        assert_eq!(sub_507f70(b'-'), b'-');
        assert_eq!(sub_507f70(b'9'), b'9');
        assert_eq!(sub_507f70(b'Z'), b'Z');
        assert_eq!(sub_507f70(b'z'), b'Z');
        assert_eq!(sub_507f70(0xC0), 0xC0);
        assert_eq!(sub_48e760(" 0x1F"), 31);
        assert_eq!(sub_48e760("  -42"), -42);
        assert_eq!(sub_48e760("nope"), 0);
        assert_eq!(sub_48e7c0(" 2.5"), 2.5);
        assert_eq!(sub_48e7c0("nope"), 0.0);
    }
}
