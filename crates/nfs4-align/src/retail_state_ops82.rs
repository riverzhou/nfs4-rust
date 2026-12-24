//! Eighty-second small batch: hex digit parser, slot allocator, big-endian varint.

/// `sub_5704F0`: weird hex-ish digit mapping: 0-9→0-9, a-z→10-35, else37.
pub fn sub_5704f0(a1: u8) -> i32 {
    if (0x30..=0x39).contains(&a1) {
        return i32::from(a1 - 48);
    }
    let v2 = a1.to_ascii_lowercase();
    if (0x61..=0x69).contains(&v2) || (0x6a..=0x72).contains(&v2) || (0x73..=0x7a).contains(&v2) {
        return i32::from(v2) - 87;
    }
    37
}
fn rd32(buf: &[u8], off: usize) -> u32 {
    u32::from_le_bytes(buf[off..off + 4].try_into().unwrap())
}
fn wr32(buf: &mut [u8], off: usize, v: u32) {
    buf[off..off + 4].copy_from_slice(&v.to_le_bytes());
}
/// `sub_570A40`: allocate first free bit<field132−1; set bit, copy92B payload
/// to 100*slot+base+136, store stamp global and slot index, return slot (0 if none).
pub fn sub_570a40(base: &mut [u8], a2: &[u8; 92], stamp: u32) -> u32 {
    let count = rd32(base, 132);
    let mask = rd32(base, 80);
    for r in 0..count.saturating_sub(1) {
        if mask & (1u32 << r) == 0 {
            wr32(base, 80, mask | (1u32 << r));
            let v6 = 100 * r as usize;
            base[v6 + 136..v6 + 228].copy_from_slice(a2);
            wr32(base, v6 + 228, stamp);
            wr32(base, v6 + 232, r);
            return r;
        }
    }
    0
}
/// `sub_582910`: big-endian signed variable-length integer (1/2/3 sign extend).
pub fn sub_582910(src: &[u8], a2: usize) -> i32 {
    let mut i = 0i32;
    for k in 0..a2 {
        i = i.wrapping_shl(8).wrapping_add(i32::from(src[k]));
    }
    if a2 == 1 && i > 127 {
        return i - 256;
    }
    if a2 == 2 && i > 0x7FFF {
        return i - 0x1_0000;
    }
    if a2 == 3 && i > 0x7F_FFFF {
        return i - 0x100_0000;
    }
    i
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_digit_and_varint_match_decompile() {
        assert_eq!(sub_5704f0(b'0'), 0);
        assert_eq!(sub_5704f0(b'9'), 9);
        assert_eq!(sub_5704f0(b'a'), 10);
        assert_eq!(sub_5704f0(b'f'), 15);
        assert_eq!(sub_5704f0(b'i'), 18);
        assert_eq!(sub_5704f0(b'j'), 19);
        assert_eq!(sub_5704f0(b'z'), 35);
        assert_eq!(sub_5704f0(b'A'), 10);
        assert_eq!(sub_5704f0(b'G'), 16);
        assert_eq!(sub_5704f0(b'@'), 37);
        assert_eq!(sub_582910(&[0xFF], 1), -1);
        assert_eq!(sub_582910(&[0x7F], 1), 127);
        assert_eq!(sub_582910(&[0x80, 0x00], 2), -32768);
        assert_eq!(sub_582910(&[0x7F, 0xFF], 2), 32767);
        assert_eq!(sub_582910(&[0x80, 0x00, 0x00], 3), -8_388_608);
        assert_eq!(sub_582910(&[0xFF, 0xFF, 0xFF, 0xFF], 4), -1);
    }

    #[test]
    fn slot_allocator_copy_and_stamp_match_decompile() {
        let mut base = vec![0u8; 600];
        wr32(&mut base, 132, 4);
        wr32(&mut base, 80, 1);
        let payload: [u8; 92] = std::array::from_fn(|i| (i * 3) as u8);
        assert_eq!(sub_570a40(&mut base, &payload, 0x1234_5678), 1);
        assert_eq!(rd32(&base, 80), 3);
        assert_eq!(&base[236..328], &payload[..]);
        assert_eq!(rd32(&base, 328), 0x1234_5678);
        assert_eq!(rd32(&base, 332), 1);
        assert_eq!(sub_570a40(&mut base, &payload, 0xAAAA_5555), 2);
        assert_eq!(rd32(&base, 80), 7);
        assert_eq!(rd32(&base, 428), 0xAAAA_5555);
        assert_eq!(rd32(&base, 432), 2);
        wr32(&mut base, 80, 0xF);
        let before = rd32(&base, 80);
        assert_eq!(sub_570a40(&mut base, &payload, 0), 0);
        assert_eq!(rd32(&base, 80), before);
    }
}
