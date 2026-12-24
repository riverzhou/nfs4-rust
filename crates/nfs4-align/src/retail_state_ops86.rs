//! Eighty-sixth small batch: five callback/handler state initializers.

fn wr32(buf: &mut [u8], off: usize, v: u32) {
    buf[off..off + 4].copy_from_slice(&v.to_le_bytes());
}
/// `sub_57A8AC`: zero header/padding, store a2/a3/a4, set callback 0x57A808.
pub fn sub_57a8ac(buf: &mut [u8; 36], a2: u32, a3: u32, a4: u32, cb: &mut u32) -> i32 {
    wr32(buf, 0, 0);
    wr32(buf, 4, 0);
    buf[16] = 0;
    buf[17] = 0;
    buf[18] = 0;
    wr32(buf, 20, a2);
    wr32(buf, 24, a3);
    wr32(buf, 28, a4);
    *cb = 0x0057_A808;
    0
}
/// `sub_57B064`: zero fields, store a2/a3/a4 at24/28/32, callback 0x57AFC0.
pub fn sub_57b064(buf: &mut [u8; 36], a2: u32, a3: u32, a4: u32, cb: &mut u32) -> i32 {
    wr32(buf, 0, 0);
    wr32(buf, 4, 0);
    buf[20] = 0;
    buf[21] = 0;
    buf[22] = 0;
    wr32(buf, 24, a2);
    wr32(buf, 28, a3);
    wr32(buf, 32, a4);
    *cb = 0x0057_AFC0;
    0
}
/// `sub_57BCC0`: zero fields, store a2/a3/a4 at32/36/40, callback 0x57BC1C.
pub fn sub_57bcc0(buf: &mut [u8; 44], a2: u32, a3: u32, a4: u32, cb: &mut u32) -> i32 {
    wr32(buf, 0, 0);
    wr32(buf, 4, 0);
    buf[28] = 0;
    buf[29] = 0;
    buf[30] = 0;
    wr32(buf, 32, a2);
    wr32(buf, 36, a3);
    wr32(buf, 40, a4);
    *cb = 0x0057_BC1C;
    0
}
/// `sub_57B680`: zero slots0/3, store callback cell pointers 4/5/6 and
/// callback addresses 57B6C0/57B6D5/57B71B.
#[allow(clippy::too_many_arguments)]
pub fn sub_57b680(
    a1: &mut [u32; 7],
    a2_addr: u32,
    a3_addr: u32,
    a4_addr: u32,
    a2: &mut u32,
    a3: &mut u32,
    a4: &mut u32,
) -> i32 {
    a1[0] = 0;
    a1[3] = 0;
    *a2 = 0x0057_B6C0;
    a1[4] = a2_addr;
    *a3 = 0x0057_B6D5;
    a1[5] = a3_addr;
    *a4 = 0x0057_B71B;
    a1[6] = a4_addr;
    0
}
/// `sub_57B7D0`: zero slots0/4, store callback cell pointers 5/6/7 and
/// addresses 57B810/57B825/57B86B.
#[allow(clippy::too_many_arguments)]
pub fn sub_57b7d0(
    a1: &mut [u32; 8],
    a2_addr: u32,
    a3_addr: u32,
    a4_addr: u32,
    a2: &mut u32,
    a3: &mut u32,
    a4: &mut u32,
) -> i32 {
    a1[0] = 0;
    a1[4] = 0;
    *a2 = 0x0057_B810;
    a1[5] = a2_addr;
    *a3 = 0x0057_B825;
    a1[6] = a3_addr;
    *a4 = 0x0057_B86B;
    a1[7] = a4_addr;
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn five_handler_initializers_match_decompile() {
        let mut b36 = [9u8; 36];
        let mut cb = 0u32;
        assert_eq!(sub_57a8ac(&mut b36, 100, 200, 300, &mut cb), 0);
        assert_eq!((&b36[0..8], &b36[16..19]), (&[0u8; 8][..], &[0u8; 3][..]));
        assert_eq!(u32::from_le_bytes(b36[20..24].try_into().unwrap()), 100);
        assert_eq!(u32::from_le_bytes(b36[24..28].try_into().unwrap()), 200);
        assert_eq!(u32::from_le_bytes(b36[28..32].try_into().unwrap()), 300);
        assert_eq!(cb, 0x57A808);
        let mut b36 = [9u8; 36];
        let mut cb = 0u32;
        assert_eq!(sub_57b064(&mut b36, 100, 200, 300, &mut cb), 0);
        assert_eq!((&b36[0..8], &b36[20..23]), (&[0u8; 8][..], &[0u8; 3][..]));
        assert_eq!(u32::from_le_bytes(b36[24..28].try_into().unwrap()), 100);
        assert_eq!(u32::from_le_bytes(b36[28..32].try_into().unwrap()), 200);
        assert_eq!(u32::from_le_bytes(b36[32..36].try_into().unwrap()), 300);
        assert_eq!(cb, 0x57AFC0);
        let mut b44 = [9u8; 44];
        let mut cb = 0u32;
        assert_eq!(sub_57bcc0(&mut b44, 100, 200, 300, &mut cb), 0);
        assert_eq!((&b44[0..8], &b44[28..31]), (&[0u8; 8][..], &[0u8; 3][..]));
        assert_eq!(u32::from_le_bytes(b44[32..36].try_into().unwrap()), 100);
        assert_eq!(u32::from_le_bytes(b44[36..40].try_into().unwrap()), 200);
        assert_eq!(u32::from_le_bytes(b44[40..44].try_into().unwrap()), 300);
        assert_eq!(cb, 0x57BC1C);
        let mut a1 = [9u32; 7];
        let (mut a2, mut a3, mut a4) = (0u32, 0u32, 0u32);
        assert_eq!(
            sub_57b680(&mut a1, 100, 200, 300, &mut a2, &mut a3, &mut a4),
            0
        );
        assert_eq!(a1, [0, 9, 9, 0, 100, 200, 300]);
        assert_eq!((a2, a3, a4), (0x57B6C0, 0x57B6D5, 0x57B71B));
        let mut a1 = [9u32; 8];
        let (mut a2, mut a3, mut a4) = (0u32, 0u32, 0u32);
        assert_eq!(
            sub_57b7d0(&mut a1, 100, 200, 300, &mut a2, &mut a3, &mut a4),
            0
        );
        assert_eq!(a1, [0, 9, 9, 9, 0, 100, 200, 300]);
        assert_eq!((a2, a3, a4), (0x57B810, 0x57B825, 0x57B86B));
    }
}
