//! Eighty-eighth small batch: five more callback-cell link initializers.

fn wr32(buf: &mut [u8], off: usize, v: u32) {
    buf[off..off + 4].copy_from_slice(&v.to_le_bytes());
}
/// `sub_579E00`: store cells at +16/+20, set *a2=0x579E5D,*a3=0x579E24.
/// The decompiled return v4 is an unrelated uninitialized local (not modeled).
pub fn sub_579e00(buf: &mut [u8; 24], a2: u32, a3: u32, cb2: &mut u32, cb3: &mut u32) {
    wr32(buf, 16, a2);
    *cb2 = 0x0057_9E5D;
    wr32(buf, 20, a3);
    *cb3 = 0x0057_9E24;
}
/// `sub_579F00`: store cells at +8/+12, set *a2=0x579F47,*a3=0x579F24.
pub fn sub_579f00(buf: &mut [u8; 24], a2: u32, a3: u32, cb2: &mut u32, cb3: &mut u32) {
    wr32(buf, 8, a2);
    *cb2 = 0x0057_9F47;
    wr32(buf, 12, a3);
    *cb3 = 0x0057_9F24;
}
/// `sub_579FD0`: store cells at +16/+20, set *a2=0x57A02D,*a3=0x579FF4.
pub fn sub_579fd0(buf: &mut [u8; 24], a2: u32, a3: u32, cb2: &mut u32, cb3: &mut u32) {
    wr32(buf, 16, a2);
    *cb2 = 0x0057_A02D;
    wr32(buf, 20, a3);
    *cb3 = 0x0057_9FF4;
}
/// `sub_57A0D0`: store cells at +8/+12, set *a2=0x57A117,*a3=0x57A0F4.
pub fn sub_57a0d0(buf: &mut [u8; 24], a2: u32, a3: u32, cb2: &mut u32, cb3: &mut u32) {
    wr32(buf, 8, a2);
    *cb2 = 0x0057_A117;
    wr32(buf, 12, a3);
    *cb3 = 0x0057_A0F4;
}
/// `sub_57B2C0`: store plain a2 at +8 and pointer a3 at +12; *a3=0x57B2DE.
pub fn sub_57b2c0(buf: &mut [u8; 24], a2: u32, a3: u32, cb3: &mut u32) {
    wr32(buf, 8, a2);
    wr32(buf, 12, a3);
    *cb3 = 0x0057_B2DE;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn callback_link_initializers_match_decompile() {
        macro_rules! check4 {
            ($f:ident, $o1:expr, $o2:expr, $c1:expr, $c2:expr) => {{
                let mut b = [9u8; 24];
                let (mut c1, mut c2) = (0u32, 0u32);
                $f(&mut b, 100, 200, &mut c1, &mut c2);
                assert_eq!(u32::from_le_bytes(b[$o1..$o1 + 4].try_into().unwrap()), 100);
                assert_eq!(u32::from_le_bytes(b[$o2..$o2 + 4].try_into().unwrap()), 200);
                assert_eq!((c1, c2), ($c1 as u32, $c2 as u32));
            }};
        }
        check4!(sub_579e00, 16, 20, 0x579E5D, 0x579E24);
        check4!(sub_579f00, 8, 12, 0x579F47, 0x579F24);
        check4!(sub_579fd0, 16, 20, 0x57A02D, 0x579FF4);
        check4!(sub_57a0d0, 8, 12, 0x57A117, 0x57A0F4);
        let mut b = [9u8; 24];
        let mut c3 = 0u32;
        sub_57b2c0(&mut b, 100, 200, &mut c3);
        assert_eq!(u32::from_le_bytes(b[8..12].try_into().unwrap()), 100);
        assert_eq!(u32::from_le_bytes(b[12..16].try_into().unwrap()), 200);
        assert_eq!(c3, 0x57B2DE);
        assert_eq!(&b[16..24], &[9u8; 8]);
    }
}
