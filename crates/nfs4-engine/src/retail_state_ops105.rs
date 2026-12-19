//! Hundred-and-fifth small batch: per-record decoder dispatch with size clamp.

/// `sub_57C9B0`: rec=base+3556*a1; callback=rec+876*4; arg0=rec+857*4;
/// arg1=min(a2,0x80000); returns callback result (supplied by caller).
pub fn sub_57c9b0(
    a1: u32,
    a2: u32,
    base_addr: u32,
    callback_result: i32,
    call: &mut [u32; 3],
) -> i32 {
    let rec = base_addr.wrapping_add(3556u32.wrapping_mul(a1));
    let v2 = a2.min(0x80000);
    call[0] = rec.wrapping_add(876 * 4);
    call[1] = rec.wrapping_add(857 * 4);
    call[2] = v2;
    callback_result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn record_dispatch_and_clamp_match_decompile() {
        let mut c = [0u32; 3];
        assert_eq!(sub_57c9b0(2, 0x90000, 1000, 77, &mut c), 77);
        assert_eq!(c, [11616, 11540, 0x80000]);
        assert_eq!(sub_57c9b0(0, 5, 1000, 55, &mut c), 55);
        assert_eq!(c, [4504, 4428, 5]);
    }
}
