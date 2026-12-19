//! Fifty-eighth small batch: record lookups, strided pattern copy and tag walking.

/// `sub_54CF60` / `sub_54CFA0`: scan records backwards by key, return base+offset.
pub fn sub_54cf60(count: u32, keys: &[u32], offsets: &[u32], base_addr: u32, key: u32) -> u32 {
    for k in (0..count as usize).rev() {
        if keys[k] == key {
            return base_addr.wrapping_add(offsets[k]);
        }
    }
    0
}
pub fn sub_54cfa0(count: u32, keys: &[u32], offsets: &[u32], base_addr: u32, key: u32) -> u32 {
    sub_54cf60(count, keys, offsets, base_addr, key)
}
/// `sub_556950`: 8 rows × 8 bytes at stride8*a4, adding a5 and writing every
/// fourth byte into dst at offsets2+4k in each 32-byte block. Return64*a4.
pub fn sub_556950(src: &[u8], dst: &mut [u8], a4: usize, a5: u8) -> usize {
    let stride = 8 * a4;
    for r in 0..8usize {
        for k in 0..8usize {
            let v = a5.wrapping_add(src[r * stride + 4 * k]);
            dst[r * 32 + 2 + 4 * k] = v;
        }
    }
    64 * a4
}
/// `sub_54C3A0`: walk length-prefixed (u32>>8) nodes until low byte==111,
/// returning offset+8; null/zero length stops with None.
pub fn sub_54c3a0(buf: &[u8], mut off: usize) -> Option<usize> {
    loop {
        let d = u32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]]);
        if (d & 0xFF) as u8 == 111 {
            return Some(off + 8);
        }
        let next = (d >> 8) as usize;
        if next == 0 {
            return None;
        }
        off += next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn record_search_and_pattern_copy_match_decompile() {
        let keys = [10u32, 20, 30];
        let offs = [100u32, 200, 300];
        assert_eq!(sub_54cf60(3, &keys, &offs, 1000, 20), 1200);
        assert_eq!(sub_54cfa0(3, &keys, &offs, 1000, 30), 1300);
        assert_eq!(sub_54cf60(3, &keys, &offs, 1000, 99), 0);
        assert_eq!(sub_54cf60(0, &keys, &offs, 1000, 20), 0);
        let keys = [5u32, 5];
        let offs = [10u32, 20];
        assert_eq!(sub_54cf60(2, &keys, &offs, 1000, 5), 1020);
        let src: Vec<u8> = (0..100).map(|i| i as u8).collect();
        let mut dst = vec![0u8; 256];
        assert_eq!(sub_556950(&src, &mut dst, 1, 12), 64);
        assert_eq!((dst[2], dst[6], dst[30]), (12, 16, 40));
        assert_eq!((dst[34], dst[62]), (20, 48));
        assert_eq!(dst[0], 0);
    }

    #[test]
    fn tag_walk_matches_decompile() {
        let mut buf = vec![0u8; 64];
        buf[0..4].copy_from_slice(&0x0C41u32.to_le_bytes()); // low65, >>8=12
        buf[12..16].copy_from_slice(&111u32.to_le_bytes());
        assert_eq!(sub_54c3a0(&buf, 0), Some(20));
        let mut buf = vec![0u8; 64];
        buf[0..4].copy_from_slice(&111u32.to_le_bytes());
        assert_eq!(sub_54c3a0(&buf, 0), Some(8));
        let buf = vec![0u8; 16];
        assert_eq!(sub_54c3a0(&buf, 0), None);
    }
}
