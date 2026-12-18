//! Thirty-fifth small batch: large table initialisers and packed bounds helpers.

/// `sub_4EC200`: init header and 4096 stride8 entries; return4095.
pub fn sub_4ec200(a1: &mut [u32], a2: u32) -> i32 {
    a1[1] = 4095;
    a1[2] = 0;
    a1[3] = 0;
    a1[0] = a2;
    for i in 0..4096 {
        a1[8 * i + 6] = 931_135_616;
        a1[8 * i + 7] = 1_065_352_960;
        a1[8 * i + 9] = 0;
    }
    4095
}
/// `sub_4EC610`: init header, index table at +8193 and 1024 stride8 entries; return1023.
pub fn sub_4ec610(a1: &mut [u32]) -> i32 {
    a1[0] = 0;
    for i in 0..1024 {
        a1[i + 8193] = i as u32;
        a1[8 * i + 3] = 931_135_616;
        a1[8 * i + 4] = 1_065_352_960;
        a1[8 * i + 6] = 0;
    }
    1023
}
fn rd_u16(buf: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([buf[off], buf[off + 1]])
}
fn wr_u16(buf: &mut [u8], off: usize, v: u16) {
    buf[off..off + 2].copy_from_slice(&v.to_le_bytes());
}
/// `sub_48A8A0`: packed-word bound update. Returns (value, took_pointer_branch).
pub fn sub_48a8a0(buf: &mut [u8; 104]) -> (i32, bool) {
    if rd_u16(buf, 100) < rd_u16(buf, 98) {
        let v = rd_u16(buf, 98);
        wr_u16(buf, 100, v);
    }
    let w96 = rd_u16(buf, 96) as i16 as i32;
    let w98 = rd_u16(buf, 98) as i16 as i32;
    let result = w96 + w98 - 1;
    if rd_u16(buf, 100) as i16 as i32 > result {
        let v = rd_u16(buf, 96)
            .wrapping_add(rd_u16(buf, 98))
            .wrapping_sub(1);
        wr_u16(buf, 100, v);
        return (result, true);
    }
    (result, false)
}
fn wr_u32(buf: &mut [u8], off: usize, v: u32) {
    buf[off..off + 4].copy_from_slice(&v.to_le_bytes());
}
/// `sub_4F24A0`: init 112-byte record: three words=quotient/4; copy 20 bytes;
/// optionally set dword+40=1 when flag==2. Return byte offset 112*a2.
pub fn sub_4f24a0(
    buf: &mut [u8],
    a1: &[u8; 20],
    dword5c397c: i32,
    dword82651c: u32,
    a2: usize,
) -> usize {
    let off = 112 * a2;
    let q = dword5c397c / 4;
    wr_u16(buf, off + 46, q as u16);
    wr_u16(buf, off + 48, q as u16);
    wr_u16(buf, off + 50, q as u16);
    buf[off + 56..off + 76].copy_from_slice(a1);
    if dword82651c == 2 {
        wr_u32(buf, off + 40, 1);
    }
    off
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rd_i32(buf: &[u8], off: usize) -> i32 {
        i32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]])
    }

    #[test]
    fn large_table_initialisers_match_decompile() {
        let mut a = vec![9u32; 32770];
        assert_eq!(sub_4ec200(&mut a, 0x1234), 4095);
        assert_eq!((a[0], a[1], a[2], a[3]), (0x1234, 4095, 0, 0));
        assert_eq!((a[6], a[7], a[8], a[9]), (931_135_616, 1_065_352_960, 9, 0));
        assert_eq!((a[8 * 4095 + 6], a[8 * 4095 + 9]), (931_135_616, 0));
        let mut a = vec![9u32; 9217];
        assert_eq!(sub_4ec610(&mut a), 1023);
        assert_eq!(a[0], 0);
        assert_eq!(a[8193], 0);
        assert_eq!(a[8193 + 1023], 1023);
        assert_eq!((a[3], a[4], a[6]), (931_135_616, 1_065_352_960, 0));
        assert_eq!((a[8 * 1023 + 3], a[8 * 1023 + 6]), (931_135_616, 0));
    }

    #[test]
    fn packed_bounds_and_record_init_match_decompile() {
        let mut b = [0u8; 104];
        // no fields => result=-1, read_i32(98)>>16=0 > -1 => pointer branch, word100=0xFFFF
        let (result, ptr_branch) = sub_48a8a0(&mut b);
        assert_eq!(result, -1);
        assert!(ptr_branch);
        assert_eq!(rd_u16(&b, 100), 0xFFFF);
        // word98=5 > word100=0 => first clamp copies5. 94>>16=3,96>>16=4 => result=6.
        // read_i32(98)>>16 = word at 100<<16|word98 =5<<16 not >6, so value branch.
        let mut b = [0u8; 104];
        wr_u16(&mut b, 96, 3);
        wr_u16(&mut b, 98, 5);
        // word100=0 <5 gets clamped to5; result=3+5-1=7; 5>7 false.
        let (result, ptr_branch) = sub_48a8a0(&mut b);
        assert_eq!(result, 7);
        assert!(!ptr_branch);
        assert_eq!(rd_u16(&b, 100), 5);
        let mut buf = vec![0u8; 112 * 3 + 80];
        let src = [0x5Au8; 20];
        assert_eq!(sub_4f24a0(&mut buf, &src, 100, 0, 2), 224);
        assert_eq!(rd_u16(&buf, 224 + 46), 25);
        assert_eq!(rd_u16(&buf, 224 + 48), 25);
        assert_eq!(rd_u16(&buf, 224 + 50), 25);
        assert_eq!(&buf[224 + 56..224 + 76], &src[..]);
        assert_eq!(rd_i32(&buf, 224 + 40), 0);
        let mut buf = vec![0u8; 112 * 2 + 80];
        sub_4f24a0(&mut buf, &src, -3, 2, 1);
        assert_eq!(rd_u16(&buf, 112 + 46), 0); // -3/4 truncates to0
        assert_eq!(rd_i32(&buf, 112 + 40), 1);
    }
}
