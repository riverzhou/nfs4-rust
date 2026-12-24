//! Fifty-fourth small batch: stats copy, insert sort, ring push, alpha scale, bitset.

/// `sub_510350`: copy stats fields; percent=100*numsum/denomsum or byte37=100.
#[allow(clippy::too_many_arguments)]
pub fn sub_510350(
    out: &mut [u8; 56],
    g70: u32,
    g6c: u32,
    g48: u32,
    g3c: u32,
    g54: u32,
    denom: [u32; 3],
    num: [u32; 3],
) -> u32 {
    out[40..44].copy_from_slice(&g70.to_le_bytes());
    out[36] = g6c as u8;
    out[52..56].copy_from_slice(&g48.to_le_bytes());
    out[48..52].copy_from_slice(&g3c.to_le_bytes());
    out[44..48].copy_from_slice(&g54.to_le_bytes());
    let v2 = denom[0].wrapping_add(denom[1]).wrapping_add(denom[2]);
    let numerator = 100 * num[0].wrapping_add(num[1]).wrapping_add(num[2]);
    if let Some(result) = numerator.checked_div(v2) {
        out[37] = result as u8;
        result
    } else {
        out[37] = 100;
        0
    }
}
/// `sub_519300`: insertion sort into state records (count at dword1; record
/// starts at dword2+4*i: [priority, second, third, unused]). Return a4.
pub fn sub_519300(state: &mut [u32], a2: u32, a3: u32, a4: u32) -> u32 {
    state[1] += 1;
    let count = state[1] as usize;
    let mut v7 = 0usize;
    for i in 0..count {
        v7 = i;
        if a3 < state[2 + 4 * i] {
            let mut j = count - 1;
            while j > i {
                let src = 2 + 4 * (j - 1);
                let dst = 2 + 4 * j;
                for k in 0..4 {
                    state[dst + k] = state[src + k];
                }
                j -= 1;
            }
            break;
        }
    }
    let base = 2 + 4 * v7;
    state[base] = a3;
    state[base + 1] = a2;
    state[base + 2] = a4;
    a4
}
/// `sub_54DD30`: write packed input ring entry, advance write; if catches read
/// advance read too.
pub fn sub_54dd30(a1: u16, a2: u8, a3: u8, ring: &mut [u32], read: &mut usize, write: &mut usize) {
    let cap = ring.len();
    let v4 = *write;
    ring[v4] = ((a1 as u32) << 16) | ((a2 as u32) << 8) | (a3 as u32);
    *write = (v4 + 1) % cap;
    if *read == *write {
        *read = (*read + 1) % cap;
    }
}
/// `sub_554F50`: multiply RGB by alpha/255 with rounding; keep alpha byte.
pub fn sub_554f50(src: &[u32], a3: usize, out: &mut [u32]) -> u32 {
    let mut result = 0u32;
    for i in 0..a3 {
        let v = src[i];
        let alpha = (v >> 24) & 0xFF;
        let scale = |c: u32| -> u32 { (alpha * c + 128) / 255 };
        let mut v7 =
            (scale((v >> 8) & 0xFF) << 8) | (scale((v >> 16) & 0xFF) << 16) | (alpha << 24);
        result = scale(v & 0xFF);
        v7 |= result;
        out[i] = v7;
    }
    result
}
/// `sub_56A048`: clear 32-byte bitset and set bit for every byte until NUL/']'.
/// Return index of terminator (after ']').
pub fn sub_56a048(src: &[u8], bits: &mut [u8; 32]) -> usize {
    const MASK: [u8; 8] = [1, 2, 4, 8, 16, 32, 64, 128];
    bits.fill(0);
    let mut v4 = src[0];
    let mut pos = 1usize;
    if v4 != 0 {
        loop {
            bits[(v4 >> 3) as usize] |= MASK[(v4 & 7) as usize];
            v4 = src[pos];
            if v4 == 0 {
                break;
            }
            pos += 1;
            if v4 == 93 {
                break;
            }
        }
    }
    pos
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_percent_and_insert_order_match_decompile() {
        let mut out = [0u8; 56];
        assert_eq!(
            sub_510350(
                &mut out,
                100,
                0x1234,
                55,
                66,
                77,
                [10, 20, 30],
                [20, 30, 40]
            ),
            150
        );
        assert_eq!(out[40], 100);
        assert_eq!(out[36], 0x34);
        assert_eq!(out[37], 150u8);
        assert_eq!(u32::from_le_bytes(out[44..48].try_into().unwrap()), 77);
        assert_eq!(u32::from_le_bytes(out[48..52].try_into().unwrap()), 66);
        assert_eq!(u32::from_le_bytes(out[52..56].try_into().unwrap()), 55);
        let mut out = [0u8; 56];
        assert_eq!(
            sub_510350(&mut out, 0, 0, 0, 0, 0, [0, 0, 0], [99, 0, 0]),
            0
        );
        assert_eq!(out[37], 100);
        let mut st = vec![0u32; 18];
        assert_eq!(sub_519300(&mut st, 100, 30, 7), 7);
        assert_eq!((st[1], st[2], st[3], st[4]), (1, 30, 100, 7));
        assert_eq!(sub_519300(&mut st, 200, 20, 8), 8);
        assert_eq!((st[1], st[2], st[3], st[4]), (2, 20, 200, 8));
        assert_eq!((st[6], st[7], st[8]), (30, 100, 7));
        assert_eq!(sub_519300(&mut st, 300, 40, 9), 9);
        assert_eq!((st[6], st[7], st[8]), (30, 100, 7));
        assert_eq!((st[10], st[11], st[12]), (40, 300, 9));
    }

    #[test]
    fn ring_alpha_and_bitset_match_decompile() {
        let mut ring = [0u32; 4];
        let (mut read, mut write) = (0usize, 3usize);
        sub_54dd30(0x1234, 0xAB, 0xCD, &mut ring, &mut read, &mut write);
        assert_eq!(ring[3], 0x1234_ABCD);
        assert_eq!((read, write), (1, 0));
        sub_54dd30(0x1111, 0x22, 0x33, &mut ring, &mut read, &mut write);
        assert_eq!(ring[0], 0x1111_2233);
        assert_eq!((read, write), (2, 1));
        let src = [0x8040_8040u32, 0xFF00_0000];
        let mut out = [0u32; 2];
        assert_eq!(sub_554f50(&src, 2, &mut out), 0);
        assert_eq!(out[0], 0x8020_4020);
        assert_eq!(out[1], 0xFF00_0000);
        let src = [0x8040_8040u32];
        let mut out = [0u32; 1];
        assert_eq!(sub_554f50(&src, 1, &mut out), 32);
        assert_eq!(out[0], 0x8020_4020);
        let mut bits = [0xFFu8; 32];
        assert_eq!(sub_56a048(b"AB]\0", &mut bits), 3);
        assert_eq!(bits[8], 0b110);
        assert_eq!(bits[0], 0);
        let mut bits = [0u8; 32];
        assert_eq!(sub_56a048(b"Z\0", &mut bits), 1);
        assert_eq!(bits[11], 0x04);
    }
}
