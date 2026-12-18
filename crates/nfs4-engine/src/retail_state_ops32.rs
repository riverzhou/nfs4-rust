//! Thirty-second small batch: linked-list head setup, hypot sign and table scan.

/// `sub_510A70`: if a1 non-null clear *a1; then a2[0]=a2[1]=a1; return a2.
pub fn sub_510a70(a1_ptr: u32, zero_target: Option<&mut u32>, a2: &mut [u32; 2]) {
    if let Some(z) = zero_target {
        *z = 0;
    }
    a2[0] = a1_ptr;
    a2[1] = a1_ptr;
}
/// `sub_501800`: field1268=sign(f1084)*hypot(f1084,f1076).
pub fn sub_501800(f1084: f32, f1076: f32, field1268: &mut f32) {
    let magnitude = (f1084 * f1084 + f1076 * f1076).sqrt();
    *field1268 = if f1084 < 0.0 { -magnitude } else { magnitude };
}
/// `sub_503100`: scan present-file rows until null pointer; if word==67 return i.
pub fn sub_503100(present: &[bool], words: &[u16]) -> i32 {
    let mut i = 0usize;
    while present[i] {
        if words[i] == 67 {
            return i as i32;
        }
        i += 1;
    }
    -1
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct State52f950 {
    pub d898b34: u32,
    pub flt898b28: f32,
}
/// `sub_52F950`: return old f32 from d898b34 bits; set d=a1; flag→scale time by
/// 0.0023437500931322575 (f32 result) else store a1 bits in flt898b28.
pub fn sub_52f950(a1: u32, flag898b2c: u32, d853a98: i32, st: &mut State52f950) -> f32 {
    let v2 = f32::from_bits(st.d898b34);
    st.d898b34 = a1;
    if flag898b2c != 0 {
        st.flt898b28 = (f64::from(d853a98) * 0.00234375) as f32;
    } else {
        st.flt898b28 = f32::from_bits(a1);
    }
    v2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_head_hypot_and_scan_match_decompile() {
        let mut a2 = [9u32; 2];
        let mut z = 5u32;
        sub_510a70(0x1234, Some(&mut z), &mut a2);
        assert_eq!((z, a2), (0, [0x1234, 0x1234]));
        let z = 5u32;
        sub_510a70(0x1234, None, &mut a2);
        assert_eq!(z, 5);
        let mut f = 0.0f32;
        sub_501800(3.0, 4.0, &mut f);
        assert_eq!(f, 5.0);
        sub_501800(-3.0, 4.0, &mut f);
        assert_eq!(f, -5.0);
        let present = [true, true, false];
        let words = [10u16, 67, 0];
        assert_eq!(sub_503100(&present, &words), 1);
        let present = [true, false];
        assert_eq!(sub_503100(&present, &[1u16, 67]), -1);
    }

    #[test]
    fn time_scale_and_old_bits_match_decompile() {
        let mut st = State52f950 {
            d898b34: 2.5f32.to_bits(),
            flt898b28: 0.0,
        };
        assert_eq!(sub_52f950(1.0f32.to_bits(), 1, 100, &mut st), 2.5);
        assert_eq!(st.d898b34, 1.0f32.to_bits());
        assert_eq!(st.flt898b28, 0.234375);
        let mut st = State52f950 {
            d898b34: 0,
            flt898b28: 0.0,
        };
        assert_eq!(sub_52f950(2.0f32.to_bits(), 0, 100, &mut st), 0.0);
        assert_eq!(st.flt898b28, 2.0);
    }
}
