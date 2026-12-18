//! Tiny pure getters/predicates from the retail 4.50 binary.
//!
//! The originals read one global or one caller-provided struct field; the Rust
//! helpers take that loaded value so tests can pin the pairfinal dump numbers.

/// `sub_41D820`: returns the f32 global `flt_5CCF48` widened to double.
pub fn sub_41d820(bits: u32) -> f64 {
    f64::from(f32::from_bits(bits))
}

/// `sub_41D840`: returns `dword_5CCF44`.
pub fn sub_41d840(value: u32) -> u32 {
    value
}

/// `sub_41D850`: returns `dword_5CCF40`.
pub fn sub_41d850(value: u32) -> u32 {
    value
}

/// `sub_41E610`: returns `dword_5CCF4C`.
pub fn sub_41e610(value: u32) -> u32 {
    value
}

/// `sub_460950`: returns `dword_681718`.
pub fn sub_460950(value: u32) -> u32 {
    value
}

/// `sub_460990`: `dword_6817F8 - dword_6817F0` (32-bit wraparound).
pub fn sub_460990(f8: u32, f0: u32) -> u32 {
    f8.wrapping_sub(f0)
}

/// `sub_4318B0`: `*(u32*)(a1+40) == 0`.
pub fn sub_4318b0(field40: u32) -> bool {
    field40 == 0
}

/// `sub_452260`: returns `*(u32*)(a1+24) & 2`.
pub fn sub_452260(field24: u32) -> u32 {
    field24 & 2
}

/// `sub_4522A0`: returns `*(u32*)(a1+24) & 1`.
pub fn sub_4522a0(field24: u32) -> u32 {
    field24 & 1
}

/// `sub_412210`: `(byte(a1+1692) & 1) != 0 || (byte & 2) != 0`.
pub fn sub_412210(byte1692: u8) -> bool {
    byte1692 & 0b11 != 0
}

/// `sub_472DE0`: signed `*a1 < 50`.
pub fn sub_472de0(value: i32) -> bool {
    value < 50
}

/// `sub_475A70`: returns `dword_68A228` (pairfinal 0x052FB840).
pub fn sub_475a70(value: u32) -> u32 {
    value
}

/// `sub_480190`: returns byte `byte_726C10` (pairfinal 0).
pub fn sub_480190(value: u8) -> u8 {
    value
}

/// `sub_4819F0`: returns `dword_5B7614` (pairfinal 0).
pub fn sub_4819f0(value: u32) -> u32 {
    value
}

/// `sub_4826E0`: returns `dword_5B761C` (pairfinal 0xFFFFFFFF).
pub fn sub_4826e0(value: u32) -> u32 {
    value
}

/// `sub_492550`: returns `dword_72939C` (pairfinal 0x68C870 = 6867056).
pub fn sub_492550(value: u32) -> u32 {
    value
}

/// `sub_487C50`: returns `*(u32*)(a1+132)`.
pub fn sub_487c50(field132: u32) -> u32 {
    field132
}

/// `sub_488370`: returns `*(u32*)(a1+180)`.
pub fn sub_488370(field180: u32) -> u32 {
    field180
}

/// `sub_488C40`: `(a>>16) + (b>>16)` using arithmetic shift on ints.
pub fn sub_488c40(a: u32, b: u32) -> i32 {
    ((a as i32) >> 16).wrapping_add((b as i32) >> 16)
}

/// `sub_48E720`: bracketed string (`*s == '[' && s[len-1] == ']'`).
pub fn sub_48e720(s: &str) -> bool {
    matches!(
        (s.as_bytes().first(), s.as_bytes().last()),
        (Some(b'['), Some(b']'))
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairfinal_global_getters_match_dump_bits() {
        // dump 0x5CCF48 bits 0x3F6147AE = 0.8799999952316284f32
        assert_eq!(sub_41d820(0x3F61_47AE), 0.879_999_995_231_628_4);
        assert_eq!(sub_41d840(50), 50); // dump 0x5CCF44=0x32
        assert_eq!(sub_41d850(7), 7); // dump 0x5CCF40=7
        assert_eq!(sub_41e610(0), 0); // dump 0x5CCF4C=0
        assert_eq!(sub_460950(0), 0); // dump 0x681718=0
        assert_eq!(sub_460990(0, 0), 0); // dump 0x6817F8/6817F0=0/0
    }

    #[test]
    fn field_mask_getters_match_operator_bits() {
        assert!(sub_4318b0(0));
        assert!(!sub_4318b0(1));
        assert_eq!(sub_452260(0), 0);
        assert_eq!(sub_452260(2), 2);
        assert_eq!(sub_452260(0xFFFF_FFFD), 0);
        assert_eq!(sub_452260(0xFFFF_FFFF), 2);
        assert_eq!(sub_4522a0(0), 0);
        assert_eq!(sub_4522a0(1), 1);
        assert_eq!(sub_4522a0(2), 0);
        assert_eq!(sub_4522a0(0xFFFF_FFFF), 1);
    }

    #[test]
    fn byte1692_low_two_bits_match_sub_412210() {
        assert!(!sub_412210(0));
        assert!(sub_412210(1));
        assert!(sub_412210(2));
        assert!(sub_412210(3));
        assert!(!sub_412210(0xFC));
        assert!(sub_412210(0xFD));
        assert!(sub_412210(0xFE));
        assert!(sub_412210(0xFF));
    }

    #[test]
    fn more_pairfinal_global_getters_match_dump_values() {
        assert!(sub_472de0(49));
        assert!(!sub_472de0(50));
        assert!(sub_472de0(-1));
        assert_eq!(sub_475a70(0x052F_B840), 87_013_440);
        assert_eq!(sub_480190(0), 0);
        assert_eq!(sub_4819f0(0), 0);
        assert_eq!(sub_4826e0(0xFFFF_FFFF), 0xFFFF_FFFF);
        assert_eq!(sub_492550(0x68C870), 6_867_056);
        assert_eq!(sub_487c50(0x1234_5678), 0x1234_5678);
        assert_eq!(sub_488370(0x89AB_CDEF), 0x89AB_CDEF);
    }

    #[test]
    fn signed_hi16_sum_and_bracket_string_predicate() {
        assert_eq!(sub_488c40(0x0001_0000, 0x0002_0000), 3);
        assert_eq!(sub_488c40(0xFFFF_0000, 0x0001_0000), 0);
        assert_eq!(sub_488c40(0xFFFF_0000, 0x0000_0000), -1);
        assert!(sub_48e720("[abc]"));
        assert!(sub_48e720("[]"));
        assert!(!sub_48e720("[abc"));
        assert!(!sub_48e720("abc]"));
        assert!(!sub_48e720(""));
    }
}
