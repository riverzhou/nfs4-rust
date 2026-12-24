//! Hundred-and-tenth small batch: quadrant rotation plus small-angle linear correction.

/// `sub_579DA0`: (v7,v8)=sub_579CF0(a1>>6,table); v5=(411774*(a1&0x3F))>>9;
/// out0=v7+(((v8>>2)*v5)>>21); out1=v8-(((v7>>2)*v5)>>21).
/// Returns (out0,out1); original return value is out1.
pub fn sub_579da0(a1: u32, table: &[i32; 257]) -> (i32, i32) {
    let (v7, v8) = super::retail_state_ops109::sub_579cf0(a1 >> 6, table);
    let v5 = 411774i32.wrapping_mul((a1 & 0x3F) as i32) >> 9;
    let out0 = v7.wrapping_add((v8 >> 2).wrapping_mul(v5) >> 21);
    let out1 = v8.wrapping_sub((v7 >> 2).wrapping_mul(v5) >> 21);
    (out0, out1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quadrant_rotation_with_correction_matches_decompile() {
        let mut t = [0i32; 257];
        t[5] = 1000;
        t[251] = 2000;
        assert_eq!(sub_579da0(0x150, &t), (1003, 1999));
        assert_eq!(sub_579da0((0x105 << 6) + 32, &t), (1996, -1006));
        assert_eq!(sub_579da0(0, &t), (0, 0));
    }
}
