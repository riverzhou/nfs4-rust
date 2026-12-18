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
}
