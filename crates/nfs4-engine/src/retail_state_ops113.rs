//! Hundred-and-thirteenth small batch: signed field1292 damping multipliers.

/// `sub_502600`: nonnegative field1292: if >0 and field1252==1 ×0.5; then if
/// field224∈{1,2} ×0.9. Negative: ×0.75, then if field224∈{1,2} ×1.1.
pub fn sub_502600(field1292: &mut f32, field1252: u32, field224: u32) {
    let v = *field1292;
    if v >= 0.0 {
        if v > 0.0 {
            if field1252 == 1 {
                *field1292 *= f32::from_bits(0x3F00_0000); // 0.5
            }
            if field224 == 1 || field224 == 2 {
                *field1292 *= f32::from_bits(0x3F66_6666); // 0.9
            }
        }
    } else {
        *field1292 *= f32::from_bits(0x3F40_0000); // 0.75
        if field224 == 1 || field224 == 2 {
            *field1292 *= f32::from_bits(0x3F8C_CCCD); // 1.1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signed_field_damping_matches_decompile() {
        let mut v = 2.0f32;
        sub_502600(&mut v, 1, 1);
        assert!((v - 0.9).abs() < 1e-6);
        let mut v = 2.0f32;
        sub_502600(&mut v, 0, 1);
        assert!((v - 1.8).abs() < 1e-6);
        let mut v = 2.0f32;
        sub_502600(&mut v, 1, 0);
        assert_eq!(v, 1.0);
        let mut v = 0.0f32;
        sub_502600(&mut v, 1, 1);
        assert_eq!(v, 0.0);
        let mut v = -2.0f32;
        sub_502600(&mut v, 0, 0);
        assert_eq!(v, -1.5);
        let mut v = -2.0f32;
        sub_502600(&mut v, 0, 2);
        assert!((v - (-1.65)).abs() < 1e-6);
    }
}
