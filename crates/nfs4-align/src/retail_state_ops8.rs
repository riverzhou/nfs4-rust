//! Eighth batch: spline-weight scale wrappers plus a few lookup/pointer helpers.

/// Nine `sub_451B30..sub_451D30` wrappers all multiply a float table value by
/// the double 0.01, cast to f32 and promote back to double.
pub fn curve_weight_scale(value: f32) -> f64 {
    f64::from((f64::from(value) * 0.01) as f32)
}
pub fn sub_451b30(value: f32) -> f64 {
    curve_weight_scale(value)
}
pub fn sub_451b70(value: f32) -> f64 {
    curve_weight_scale(value)
}
pub fn sub_451bb0(value: f32) -> f64 {
    curve_weight_scale(value)
}
pub fn sub_451bf0(value: f32) -> f64 {
    curve_weight_scale(value)
}
pub fn sub_451c30(value: f32) -> f64 {
    curve_weight_scale(value)
}
pub fn sub_451c70(value: f32) -> f64 {
    curve_weight_scale(value)
}
pub fn sub_451cb0(value: f32) -> f64 {
    curve_weight_scale(value)
}
pub fn sub_451cf0(value: f32) -> f64 {
    curve_weight_scale(value)
}
pub fn sub_451d30(value: f32) -> f64 {
    curve_weight_scale(value)
}

/// `sub_41CC00`: (1<<(15-v)) & word at table[a1].feat76, with v=clamp(a2+1,0..15).
pub fn sub_41cc00(a2: i32, word76: u32) -> u32 {
    let mut v = 8 - (7 - a2);
    if v < 0 {
        v = 0;
    }
    if v >= 16 {
        v = 15;
    }
    (1u32 << (15 - v)) & word76
}

/// `sub_452030`: case-insensitive linear string-table lookup, -1 if absent.
pub fn sub_452030(needle: &str, table: &[String]) -> i32 {
    for (i, row) in table.iter().enumerate() {
        if needle.eq_ignore_ascii_case(row) {
            return i as i32;
        }
    }
    -1
}

/// `sub_45E600`: base + *(u32*)(base+4*a2).
pub fn sub_45e600(base: u32, slot_value: u32) -> u32 {
    base.wrapping_add(slot_value)
}

/// `sub_460940`: arithmetic `>>16` of the unaligned int at dword_681710+2.
pub fn sub_460940(unaligned_word: u32) -> i32 {
    (unaligned_word as i32) >> 16
}

/// `sub_46F1F0`: if a1<0 or flags[34*a1]==0 ->0, else vals[34*a1].
pub fn sub_46f1f0(a1: i32, flags: &[u32], vals: &[u32]) -> u32 {
    if a1 < 0 {
        return 0;
    }
    let i = 34 * a1 as usize;
    if flags.get(i).copied().unwrap_or(0) != 0 {
        vals.get(i).copied().unwrap_or(0)
    } else {
        0
    }
}

/// `sub_471EE0`: *a1=dword_68A224; return it (0 when null).
pub fn sub_471ee0(value: u32, out: &mut u32) -> u32 {
    *out = value;
    if value != 0 {
        value
    } else {
        0
    }
}

/// `sub_471F70`: return dword_68A224 (0 if null) and copy it to dword_68A4B4.
pub fn sub_471f70(value: u32, out: &mut u32) -> u32 {
    let result = if value != 0 { value } else { 0 };
    *out = value;
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nine_curve_scale_wrappers_match_001_constant() {
        let scale = |v: f32| f64::from((f64::from(v) * 0.01) as f32);
        for v in [0.0f32, 1.0, -3.5, 123.456] {
            assert_eq!(sub_451b30(v), scale(v));
            assert_eq!(sub_451b70(v), scale(v));
            assert_eq!(sub_451bb0(v), scale(v));
            assert_eq!(sub_451bf0(v), scale(v));
            assert_eq!(sub_451c30(v), scale(v));
            assert_eq!(sub_451c70(v), scale(v));
            assert_eq!(sub_451cb0(v), scale(v));
            assert_eq!(sub_451cf0(v), scale(v));
            assert_eq!(sub_451d30(v), scale(v));
        }
        assert_eq!(sub_451b30(1.0), 0.01f32 as f64);
    }

    #[test]
    fn bitmask_strcmp_pointer_and_table_helpers_match_decompile() {
        assert_eq!(sub_41cc00(0, 0xFFFF_FFFF), 0x4000);
        assert_eq!(sub_41cc00(-1, 0xFFFF_FFFF), 0x8000);
        assert_eq!(sub_41cc00(20, 0xFFFF_FFFF), 1);
        assert_eq!(sub_41cc00(0, 0), 0);
        let table = vec!["alpha".to_string(), "beta".to_string(), "gamma".to_string()];
        assert_eq!(sub_452030("beta", &table), 1);
        assert_eq!(sub_452030("BETA", &table), 1);
        assert_eq!(sub_452030("delta", &table), -1);
        assert_eq!(sub_45e600(1000, 24), 1024);
        assert_eq!(sub_460940(0x8000_1234), -32768);
        assert_eq!(sub_460940(0x7FFF_1234), 32767);
        let mut flags = vec![0u32; 68];
        let mut vals = vec![0u32; 68];
        flags[34] = 1;
        vals[34] = 0x1234;
        assert_eq!(sub_46f1f0(1, &flags, &vals), 0x1234);
        assert_eq!(sub_46f1f0(0, &flags, &vals), 0);
        assert_eq!(sub_46f1f0(-1, &flags, &vals), 0);
        let mut out = 0u32;
        assert_eq!(sub_471ee0(0x55, &mut out), 0x55);
        assert_eq!(out, 0x55);
        assert_eq!(sub_471ee0(0, &mut out), 0);
        let mut out = 0u32;
        assert_eq!(sub_471f70(0x66, &mut out), 0x66);
        assert_eq!(out, 0x66);
    }
}
