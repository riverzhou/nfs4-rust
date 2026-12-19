//! Seventy-fifth small batch: predecessor-name lookup and velocity damping.

/// `sub_4318E0`: find successor whose name matches (case-insensitive); 0 if end.
pub fn sub_4318e0(needle: &str, start: u32, names: &[&str], next: &[u32]) -> u32 {
    let mut a2 = start;
    loop {
        let v4 = next[a2 as usize];
        if v4 == 0 || needle.eq_ignore_ascii_case(names[v4 as usize]) {
            return v4;
        }
        a2 = v4;
    }
}
/// `sub_4319C0`: return predecessor node whose successor matches or is null.
pub fn sub_4319c0(needle: &str, start: u32, names: &[&str], next: &[u32]) -> u32 {
    let mut a2 = start;
    loop {
        let v4 = a2;
        let nx = next[a2 as usize];
        if nx == 0 || needle.eq_ignore_ascii_case(names[nx as usize]) {
            return v4;
        }
        a2 = nx;
    }
}
/// `sub_502900`: damp field1084: below1.0 & byte1107=1 ×0.5; above1 ×factor
/// (0.9985 when field224∈{1,2}, else0.9995), only when byte1109 nonzero.
pub fn sub_502900(byte1109: u8, byte1107: u8, field224: u32, field1084: &mut f32) {
    if byte1109 != 0 {
        let a = field1084.abs();
        if a <= 1.0f32 {
            if a < 1.0f32 && byte1107 == 1 {
                *field1084 *= 0.5f32;
            }
        } else {
            let factor = if field224 == 1 || field224 == 2 {
                f32::from_bits(0x3f7f_9db2)
            } else {
                f32::from_bits(0x3f7f_df3b)
            };
            *field1084 *= factor;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn successor_and_predecessor_name_lookup_match_decompile() {
        let names = ["root", "alpha", "beta", "gamma"];
        let next = [1u32, 2, 3, 0];
        assert_eq!(sub_4318e0("alpha", 0, &names, &next), 1);
        assert_eq!(sub_4318e0("BETA", 0, &names, &next), 2);
        assert_eq!(sub_4318e0("gamma", 0, &names, &next), 3);
        assert_eq!(sub_4318e0("delta", 0, &names, &next), 0);
        assert_eq!(sub_4319c0("alpha", 0, &names, &next), 0);
        assert_eq!(sub_4319c0("beta", 0, &names, &next), 1);
        assert_eq!(sub_4319c0("gamma", 0, &names, &next), 2);
        assert_eq!(sub_4319c0("delta", 0, &names, &next), 3);
    }

    #[test]
    fn velocity_damping_match_decompile() {
        let mut v = 0.2f32;
        sub_502900(0, 1, 0, &mut v);
        assert_eq!(v, 0.2);
        let mut v = 0.5f32;
        sub_502900(1, 1, 0, &mut v);
        assert_eq!(v, 0.25);
        let mut v = -0.5f32;
        sub_502900(1, 1, 0, &mut v);
        assert_eq!(v, -0.25);
        let mut v = 0.5f32;
        sub_502900(1, 0, 0, &mut v);
        assert_eq!(v, 0.5);
        let mut v = 1.0f32;
        sub_502900(1, 1, 0, &mut v);
        assert_eq!(v, 1.0);
        let mut v = 2.0f32;
        sub_502900(1, 0, 1, &mut v);
        assert_eq!(v, 2.0 * f32::from_bits(0x3f7f_9db2));
        let mut v = -2.0f32;
        sub_502900(1, 0, 2, &mut v);
        assert_eq!(v, -2.0 * f32::from_bits(0x3f7f_9db2));
        let mut v = 2.0f32;
        sub_502900(1, 0, 3, &mut v);
        assert_eq!(v, 2.0 * f32::from_bits(0x3f7f_df3b));
    }
}
