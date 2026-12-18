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

/// `sub_41C5D0`: selector 0 or 5 -> -1, otherwise 1.
pub fn sub_41c5d0(selector: u32) -> i32 {
    if selector != 5 && selector != 0 {
        1
    } else {
        -1
    }
}

/// `sub_41DF30` and `sub_420DC0`: constant-1 predicates.
pub fn sub_41df30() -> i32 {
    1
}
pub fn sub_420dc0() -> i32 {
    1
}

/// `sub_429D20`: returns `dword_7C4B28` (pairfinal 0x174C).
pub fn sub_429d20(value: u32) -> u32 {
    value
}

/// `sub_41F360`: `dword_5CD0BC[6*a1] != 0`.
pub fn sub_41f360(table_slot: u32) -> bool {
    table_slot != 0
}

/// `sub_42E310`: nibble/pitch scaling formula with signed a2 gate.
pub fn sub_42e310(mut a1: i32, a2: i32) -> i32 {
    if a2 <= 0 {
        a1 = 127 - a1 + 128;
    }
    let t = a1.wrapping_shl(8);
    let x = t.wrapping_sub(16382);
    x.wrapping_add(if x < 0 { 0x1_0000 } else { 0 })
}

/// `sub_41D8D0`: dot product of two 84-byte records at +24/+32, returned as
/// double after f32 accumulation.
pub fn sub_41d8d0(a24: f32, a32: f32, b24: f32, b32: f32) -> f64 {
    f64::from(a24 * b24 + a32 * b32)
}

/// `sub_42E880`: clear dword_5CF338 and dword_5CF334.
pub fn sub_42e880(g338: &mut u32, g334: &mut u32) {
    *g338 = 0;
    *g334 = 0;
}

/// `sub_438230`: store `result` in dword_7C3D3C and return it.
pub fn sub_438230(result: u32, d3c: &mut u32) -> u32 {
    *d3c = result;
    result
}

/// `sub_439090`: writes dword_828FD8 to *a1 and tests the signed window.
pub fn sub_439090(out: &mut u32, a2: i32, d828fd8: i32, d828fd0: i32, d828fd4: i32) -> bool {
    *out = d828fd8 as u32;
    a2.wrapping_add(d828fd8).wrapping_sub(d828fd0) <= d828fd4
}

/// `sub_401630`: conditional float field +1764 vs double constant 26.8218.
pub fn sub_401630(field1644: u32, dword7c4cf8: u32, field1764_bits: u32) -> f64 {
    if field1644 != 0 || dword7c4cf8 == 0 {
        f64::from(f32::from_bits(field1764_bits))
    } else {
        26.8218
    }
}

/// `sub_4180F0`: same gate selects double constant 37.997551 or 17.881201.
pub fn sub_4180f0(field1644: u32, dword7c4cf8: u32) -> f64 {
    if field1644 != 0 || dword7c4cf8 == 0 {
        37.997551
    } else {
        17.881201
    }
}

/// `sub_43E270`: if field+4 != 0, scale a2 by f32 0x3E8A60DD and promote to
/// double; otherwise promote a2 unchanged.
pub fn sub_43e270(field4: u32, a2: f32) -> f64 {
    if field4 != 0 {
        f64::from(a2 * f32::from_bits(0x3E8A_60DD))
    } else {
        f64::from(a2)
    }
}

/// `sub_44E330`: f32((dword_853B5C % 32) * dbl_5933B5) widened to double.
pub fn sub_44e330(value: i32, scale: f64) -> f64 {
    f64::from(((i64::from(value) % 32) as f64 * scale) as f32)
}

/// Simple argument passthroughs used by variadic print wrappers.
pub fn sub_44f0f0(a1: u32) -> u32 {
    a1
}
pub fn sub_44f140(a3: u32) -> u32 {
    a3
}
pub fn sub_44f170(a5: u32) -> u32 {
    a5
}

/// `sub_45E3A0`: squared Euclidean distance of two integer 3-vectors.
pub fn sub_45e3a0(a1: i32, a2: i32, a3: i32, a4: i32, a5: i32, a6: i32) -> i32 {
    let x = a4.wrapping_sub(a6);
    let y = a2.wrapping_sub(a5);
    let z = a1.wrapping_sub(a3);
    x.wrapping_mul(x)
        .wrapping_add(y.wrapping_mul(y))
        .wrapping_add(z.wrapping_mul(z))
}

/// `sub_452080`: table[index] if `count-1 >= index` else 0.
pub fn sub_452080(index: u32, count: u32, table: &[u32]) -> u32 {
    if count.wrapping_sub(1) >= index {
        *table.get(index as usize).unwrap_or(&0)
    } else {
        0
    }
}

/// `sub_4520B0`: f32 field+164 widened to double.
pub fn sub_4520b0(field164_bits: u32) -> f64 {
    f64::from(f32::from_bits(field164_bits))
}

/// `sub_453090`: returns dword field+4.
pub fn sub_453090(field4: u32) -> u32 {
    field4
}

/// `sub_4534E0`: constant 25000.
pub fn sub_4534e0() -> i32 {
    25000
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

    #[test]
    fn selector_and_scaling_helpers_match_decompiled_formulas() {
        // pairfinal dword_7C4CE4=0 -> sub_41C5D0 returns -1.
        assert_eq!(sub_41c5d0(0), -1);
        assert_eq!(sub_41c5d0(5), -1);
        assert_eq!(sub_41c5d0(1), 1);
        assert_eq!(sub_41df30(), 1);
        assert_eq!(sub_420dc0(), 1);
        assert_eq!(sub_429d20(0x174C), 5964); // pairfinal dword_7C4B28
        assert!(!sub_41f360(0));
        assert!(sub_41f360(1));
        assert_eq!(sub_42e310(0, 1), 49154);
        assert_eq!(sub_42e310(127, 1), 16130);
        assert_eq!(sub_42e310(0, 0), 48898);
        assert_eq!(sub_42e310(255, 0), 49154);
    }

    #[test]
    fn dot_clear_set_and_window_helpers_match_decompiled_formulas() {
        assert_eq!(sub_41d8d0(2.0, 5.0, 4.0, 3.0), 23.0);
        assert_eq!(sub_41d8d0(1.5, -2.0, 4.0, 3.0), 0.0);
        let (mut x, mut y) = (9u32, 8u32);
        sub_42e880(&mut x, &mut y);
        assert_eq!((x, y), (0, 0));
        let mut slot = 0xAAu32;
        assert_eq!(sub_438230(0x1234, &mut slot), 0x1234);
        assert_eq!(slot, 0x1234);
        // pairfinal globals: 828FD8=0x053DDCA0, 828FD0=0x053A1A10,
        // 828FD4=0x007FFF9C. Difference=246416.
        let (mut out, d8, d0, d4) = (0u32, 0x053D_DCA0i32, 0x053A_1A10i32, 0x007F_FF9Ci32);
        assert!(sub_439090(&mut out, 0, d8, d0, d4));
        assert_eq!(out, d8 as u32);
        assert!(sub_439090(&mut out, d4 - (d8 - d0), d8, d0, d4));
        assert!(!sub_439090(&mut out, d4 - (d8 - d0) + 1, d8, d0, d4));
    }

    #[test]
    fn conditional_constants_and_scale_gate_match_decompiled_formulas() {
        // 0x3F800000 = 1.0f at a1+1764.
        assert_eq!(sub_401630(1, 0, 0x3F80_0000), 1.0);
        assert_eq!(sub_401630(0, 0, 0x3F80_0000), 1.0);
        assert_eq!(sub_401630(0, 1, 0x3F80_0000), 26.8218);
        assert_eq!(sub_4180f0(1, 0), 37.997551);
        assert_eq!(sub_4180f0(0, 0), 37.997551);
        assert_eq!(sub_4180f0(0, 1), 17.881201);
        let scale = f32::from_bits(0x3E8A_60DD);
        assert_eq!(scale, 0.2702702581882477);
        assert_eq!(sub_43e270(0, 10.0), 10.0);
        assert_eq!(sub_43e270(1, 10.0), f64::from(10.0f32 * scale));
    }

    #[test]
    fn timer_modulo_distance_squared_and_table_getters_match_formulas() {
        // pairfinal dword_853B5C=559 -> 559%32=15; dbl_5933B5=0.03125.
        assert_eq!(sub_44e330(559, 0.03125), 0.46875);
        assert_eq!(sub_44e330(32, 0.03125), 0.0);
        assert_eq!(sub_44e330(-1, 0.03125), -0.03125);
        assert_eq!(sub_44f0f0(0xAAAA_BBBB), 0xAAAA_BBBB);
        assert_eq!(sub_44f140(0x1111_2222), 0x1111_2222);
        assert_eq!(sub_44f170(0x3333_4444), 0x3333_4444);
        // a=(1,2,3), b=(4,5,6): (a4-a6)^2+(a2-a5)^2+(a1-a3)^2 = 4+9+4=17.
        assert_eq!(sub_45e3a0(1, 2, 3, 4, 5, 6), 17);
        // (a1,a2,a4)=(1,2,3) equals (a3,a5,a6)=(1,2,3) -> 0.
        assert_eq!(sub_45e3a0(1, 2, 1, 3, 2, 3), 0);
        let table = [101u32, 202, 303];
        assert_eq!(sub_452080(0, 3, &table), 101);
        assert_eq!(sub_452080(2, 3, &table), 303);
        assert_eq!(sub_452080(3, 3, &table), 0);
        // unsigned count-1: count=0 wraps to u32::MAX, so index 0 passes.
        assert_eq!(sub_452080(0, 0, &table), 101);
        assert_eq!(sub_4520b0(0x3F80_0000), 1.0);
        assert_eq!(sub_453090(0x1234_5678), 0x1234_5678);
        assert_eq!(sub_4534e0(), 25000);
    }
}
