//! Twenty-seventh small batch: pair arrays, linked-list tail, bit state and magic.

/// `sub_42C510`: set two stride-2 dword tables (39 entries) to -1; return 38.
pub fn sub_42c510(a: &mut [u32; 78], b: &mut [u32; 78]) -> i32 {
    for i in 0..39 {
        a[2 * i] = u32::MAX;
        b[2 * i] = u32::MAX;
    }
    38
}
/// `sub_431920`: follow `next[node]` until zero; return last node index.
pub fn sub_431920(next: &[u32], mut node: usize) -> usize {
    while next[node] != 0 {
        node = next[node] as usize;
    }
    node
}
/// `sub_43C610`: lane by 7C4BEC; if flag6!=0 return ptr4[lane] else fallback.
pub fn sub_43c610(
    a1: u8,
    d7c4bec: u32,
    has_lane: &[bool; 2],
    flag6: &[u8; 2],
    ptr4: &[u32; 2],
    fallback: u32,
) -> u32 {
    let lane = if d7c4bec == 1 { usize::from(a1 & 1) } else { 0 };
    if has_lane[lane] && flag6[lane] != 0 {
        ptr4[lane]
    } else {
        fallback
    }
}
/// `sub_4DF600`: OR bit into ring[prev] and ring[now]; return now&31.
pub fn sub_4df600(a1: u8, dword853b68: u32, ring: &mut [u32; 32]) -> u32 {
    let v1 = ((dword853b68 as u8).wrapping_sub(1) & 0x1F) as usize;
    let bit = 1u32 << a1;
    ring[v1] |= bit;
    let result = dword853b68 & 0x1F;
    ring[result as usize] |= bit;
    result
}
/// `sub_4DF6E0`: input latch/edge detection.
pub fn sub_4df6e0(a1: usize, a2: u32, keys: &mut [u8; 128], latched: &mut [u8; 128]) -> bool {
    if a1 >= 128 {
        return false;
    }
    latched[a1] &= keys[a1];
    if a2 == 0 {
        return keys[a1] != 0;
    }
    if keys[a1] == 0 || latched[a1] != 0 {
        return false;
    }
    latched[a1] = 0xFF;
    true
}
/// `sub_4E6BD0`: last i<240 where dword_81B00C[12*i]==0; return its offset or None.
pub fn sub_4e6bd0(values: &[u32]) -> Option<usize> {
    let mut v2 = None;
    for i in 0..240 {
        if values[12 * i] == 0 {
            v2 = Some(12 * i);
        }
    }
    v2
}
/// `sub_52C700`: validate header magic 1297241171; return0 and copy ptrs.
pub fn sub_52c700(a1: Option<u32>, magic: u32, a2_out: &mut u32, a3_out: &mut u32) -> i32 {
    let Some(ptr) = a1 else { return 1 };
    if magic != 1_297_241_171 {
        return 1;
    }
    *a3_out = ptr;
    *a2_out = ptr;
    0
}
/// `sub_4CEED0`: copy four dwords from slice offset40*a1+8*a2; return32*a2.
pub fn sub_4ceed0(a1: usize, a2: usize, src: &[u32], out: &mut [u32; 4]) -> u32 {
    let i = 40 * a1 + 8 * a2;
    out[0] = src[i];
    out[1] = src[i + 1];
    out[2] = src[i + 2];
    out[3] = src[i + 3];
    (32 * a2) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pair_arrays_chain_lane_and_bit_ring_match_decompile() {
        let (mut a, mut b) = ([0u32; 78], [0u32; 78]);
        assert_eq!(sub_42c510(&mut a, &mut b), 38);
        assert_eq!((a[0], a[76], b[76]), (u32::MAX, u32::MAX, u32::MAX));
        assert_eq!((a[1], b[1]), (0, 0));
        let next = [4u32, 0, 0, 0, 2];
        assert_eq!(sub_431920(&next, 0), 2);
        assert_eq!(sub_431920(&next, 4), 2);
        let has = [true, true];
        let flag = [0u8, 1];
        let ptr = [10u32, 20];
        assert_eq!(sub_43c610(3, 1, &has, &flag, &ptr, 99), 20);
        assert_eq!(sub_43c610(3, 0, &has, &flag, &ptr, 99), 99);
        assert_eq!(sub_43c610(0, 1, &has, &flag, &ptr, 99), 99);
        let mut ring = [0u32; 32];
        assert_eq!(sub_4df600(3, 5, &mut ring), 5);
        assert_eq!((ring[4], ring[5]), (8, 8));
        assert_eq!(sub_4df600(0, 0, &mut ring), 0);
        assert_eq!((ring[31], ring[0]), (1, 1));
    }

    #[test]
    fn input_latch_last_zero_magic_and_copy_match_decompile() {
        let mut keys = [0u8; 128];
        let mut latched = [0u8; 128];
        keys[3] = 1;
        latched[3] = 1;
        assert!(!sub_4df6e0(3, 1, &mut keys, &mut latched));
        keys[3] = 1;
        latched[3] = 0;
        assert!(sub_4df6e0(3, 1, &mut keys, &mut latched));
        assert_eq!(latched[3], 0xFF);
        assert!(!sub_4df6e0(3, 1, &mut keys, &mut latched));
        assert!(sub_4df6e0(3, 0, &mut keys, &mut latched));
        assert!(!sub_4df6e0(128, 0, &mut keys, &mut latched));
        let mut vals = vec![1u32; 12 * 240];
        vals[12 * 5] = 0;
        vals[12 * 200] = 0;
        assert_eq!(sub_4e6bd0(&vals), Some(12 * 200));
        vals[12 * 200] = 1;
        assert_eq!(sub_4e6bd0(&vals), Some(12 * 5));
        let mut o2 = 0;
        let mut o3 = 0;
        assert_eq!(sub_52c700(None, 1, &mut o2, &mut o3), 1);
        assert_eq!(sub_52c700(Some(7), 0, &mut o2, &mut o3), 1);
        assert_eq!(sub_52c700(Some(7), 1_297_241_171, &mut o2, &mut o3), 0);
        assert_eq!((o2, o3), (7, 7));
        let mut src = vec![0u32; 40 * 2 + 8 * 3 + 4];
        src[80 + 24] = 11;
        src[80 + 24 + 3] = 44;
        let mut out = [0u32; 4];
        assert_eq!(sub_4ceed0(2, 3, &src, &mut out), 96);
        assert_eq!(out, [11, 0, 0, 44]);
    }
}
