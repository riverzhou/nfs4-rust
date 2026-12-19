//! Fiftieth small batch: flag toggles, packed bounds, vectors and pool helpers.

/// `sub_487AA0`: conditional flag byte toggles for two globals; return0.
pub fn sub_487aa0(b0: &mut u8, b1: &mut u8, d8287cc: u32, d7c3d48: u32) -> i32 {
    *b0 |= 1;
    if d8287cc != 0 && d7c3d48 != 0 {
        *b0 &= !1;
    }
    *b1 |= 0x81;
    if d8287cc != 0 && d7c3d48 != 0 {
        *b1 &= 0x7E;
    }
    0
}
fn rd_u16(buf: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([buf[off], buf[off + 1]])
}
fn wr_u16(buf: &mut [u8], off: usize, v: u16) {
    buf[off..off + 2].copy_from_slice(&v.to_le_bytes());
}
/// `sub_48A830`: signed-word bounds update (other direction vs 48A8A0).
pub fn sub_48a830(buf: &mut [u8; 104]) -> i32 {
    if rd_u16(buf, 100) < rd_u16(buf, 98) {
        let v = rd_u16(buf, 100);
        wr_u16(buf, 98, v);
    }
    let result = i32::from(rd_u16(buf, 96) as i16) + i32::from(rd_u16(buf, 98) as i16) - 1;
    if i32::from(rd_u16(buf, 100) as i16) > result {
        let x = i32::from(rd_u16(buf, 100));
        let y = i32::from(rd_u16(buf, 96));
        let v = x.wrapping_sub(y).wrapping_add(1);
        wr_u16(buf, 98, v as u16);
        return v;
    }
    result
}
/// `sub_439F10`: cross-product sign test returns 8 when left<right else2.
pub fn sub_439f10(a1x: f32, a1z: f32, a2f0: f32, a2f8: f32, b0: f32, b8: f32) -> i32 {
    if (a2f8 - b8) * (a1x - b0) < (a1z - b8) * (a2f0 - b0) {
        8
    } else {
        2
    }
}
/// `sub_41B0A0`: target pos - self pos into out; also field2088=target2072.
pub fn sub_41b0a0(
    self_pos: &[f32; 3],
    target_pos: &[f32; 3],
    target_f2072: f32,
    out: &mut [f32; 3],
    f2088: &mut f32,
) {
    for i in 0..3 {
        out[i] = target_pos[i] - self_pos[i];
    }
    *f2088 = target_f2072;
}
/// `sub_41B1D0` / `sub_41B250`: row pos - self field8/12/16 into out.
pub fn sub_41b1d0(row: &[f32; 3], self_f: &[f32; 3], out: &mut [f32; 3]) {
    for i in 0..3 {
        out[i] = row[i] - self_f[i];
    }
}
pub fn sub_41b250(row: &[f32; 3], self_f: &[f32; 3], out: &mut [f32; 3]) {
    for i in 0..3 {
        out[i] = row[i] - self_f[i];
    }
}
/// `sub_407B10`: write a 20-byte event packet.
#[allow(clippy::too_many_arguments)]
pub fn sub_407b10(buf: &mut [u8; 20], a2: u8, a3: u32, a4: u32, a5: u32, a6: u16, a7: u16, a8: u8) {
    buf[0] = a2;
    buf[1] = 0;
    buf[2..4].copy_from_slice(&a6.to_le_bytes());
    buf[4..6].copy_from_slice(&a7.to_le_bytes());
    buf[6] = a8;
    buf[8..12].copy_from_slice(&a4.to_le_bytes());
    buf[12..16].copy_from_slice(&a3.to_le_bytes());
    buf[16..20].copy_from_slice(&a5.to_le_bytes());
}
/// `sub_4721B0`: same pair selector as 510AB0.
pub fn sub_4721b0(out: &mut [u32; 2], a2: u32, a3: &mut u32, a4: u32, a5: u32) {
    if a2 != 0 {
        if a4 != 0 {
            *a3 = a4;
            out[0] = a2;
            out[1] = a5;
        } else {
            out[0] = a2;
            out[1] = *a3;
        }
    } else {
        out[0] = a4;
        out[1] = a5;
    }
}
/// `sub_471F90`: pop head's next pointer; reset list when it was last.
pub fn sub_471f90(head: &mut u32, next: &[u32]) -> u32 {
    let h = *head;
    if h == 0 {
        return 0;
    }
    let n = next[h as usize];
    if n == 0 {
        *head = 0;
        return 0;
    }
    *head = n;
    n
}
/// `sub_407F30`: 3-step LCG position table; updates time index and state.
pub fn sub_407f30(seed: u32, state: &mut u32, time: u32, last_v1: &mut u32, out: &mut [u32; 115]) {
    let mut v1 = 0u32;
    for i in 0..3 {
        v1 = seed.wrapping_mul(*state);
        *state = (v1 as u16) as u32;
        out[39 * i + 12] = ((30 * ((v1 & 0xFFFF00) >> 8)) >> 16 << 6)
            .wrapping_add(320)
            .wrapping_add(time);
    }
    out[0] = 2;
    *last_v1 = v1;
}
/// `sub_409FE0`: pop node at position a1 (1-based) from next map; return old head.
pub fn sub_409fe0(head: &mut u32, next: &mut [u32], mut a1: u32) -> u32 {
    let v2 = *head;
    let mut v3 = v2;
    while a1 > 1 {
        v3 = next[v3 as usize];
        a1 -= 1;
        if v3 == 0 {
            return 0;
        }
    }
    *head = next[v3 as usize];
    next[v3 as usize] = 0;
    v2
}
/// `sub_40A0C0`: pop head of fixed pool; return1 or0; recycle via free_head.
pub fn sub_40a0c0(
    head: &mut u32,
    free_head: &mut u32,
    nodes: &mut [[u32; 3]],
    a2: &mut u32,
    a3: &mut u32,
) -> i32 {
    let idx = *head;
    if idx != 0 {
        *a2 = nodes[idx as usize][0];
        *a3 = nodes[idx as usize][1];
        *head = nodes[idx as usize][2];
        nodes[idx as usize][2] = *free_head;
        *free_head = idx;
        1
    } else {
        *a2 = 0;
        *a3 = 0;
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_bounds_and_cross_product_match_decompile() {
        let (mut b0, mut b1) = (0x10u8, 0x20u8);
        assert_eq!(sub_487aa0(&mut b0, &mut b1, 0, 0), 0);
        assert_eq!((b0, b1), (0x11, 0xA1));
        let (mut b0, mut b1) = (0x10u8, 0x20u8);
        sub_487aa0(&mut b0, &mut b1, 1, 1);
        assert_eq!((b0, b1), (0x10, 0x20));
        let mut buf = [0u8; 104];
        wr_u16(&mut buf, 100, 10);
        wr_u16(&mut buf, 98, 5);
        wr_u16(&mut buf, 96, 3);
        assert_eq!(sub_48a830(&mut buf), 8);
        assert_eq!(rd_u16(&buf, 98), 8);
        let mut buf = [0u8; 104];
        wr_u16(&mut buf, 100, 5);
        wr_u16(&mut buf, 98, 5);
        wr_u16(&mut buf, 96, 10);
        assert_eq!(sub_48a830(&mut buf), 14);
        assert_eq!(rd_u16(&buf, 98), 5);
        assert_eq!(sub_439f10(5.0, 10.0, 10.0, 10.0, 0.0, 5.0), 8);
        assert_eq!(sub_439f10(5.0, 6.0, 10.0, 10.0, 0.0, 5.0), 2);
    }

    #[test]
    fn vectors_packet_and_selector_match_decompile() {
        let self_pos = [1.0f32, 2.0, 3.0];
        let target = [4.0f32, 6.0, 9.0];
        let mut out = [0.0f32; 3];
        let mut f = 0.0f32;
        sub_41b0a0(&self_pos, &target, 55.0, &mut out, &mut f);
        assert_eq!(out, [3.0, 4.0, 6.0]);
        assert_eq!(f, 55.0);
        let mut out = [0.0f32; 3];
        sub_41b1d0(&target, &self_pos, &mut out);
        assert_eq!(out, [3.0, 4.0, 6.0]);
        sub_41b250(&target, &self_pos, &mut out);
        assert_eq!(out, [3.0, 4.0, 6.0]);
        let mut p = [0u8; 20];
        sub_407b10(
            &mut p, 0x11, 0x22334455, 0x55667788, 0xAABBCCDD, 0x1234, 0x5678, 0x99,
        );
        assert_eq!(&p[..7], &[0x11, 0, 0x34, 0x12, 0x78, 0x56, 0x99]);
        assert_eq!(u32::from_le_bytes([p[8], p[9], p[10], p[11]]), 0x55667788);
        assert_eq!(u32::from_le_bytes([p[12], p[13], p[14], p[15]]), 0x22334455);
        assert_eq!(u32::from_le_bytes([p[16], p[17], p[18], p[19]]), 0xAABBCCDD);
        let mut o = [0u32; 2];
        let mut a3 = 7u32;
        sub_4721b0(&mut o, 1, &mut a3, 2, 3);
        assert_eq!((o, a3), ([1, 3], 2));
        sub_4721b0(&mut o, 1, &mut a3, 0, 3);
        assert_eq!(o, [1, 2]);
    }

    #[test]
    fn list_pop_pool_table_and_index_pop_match_decompile() {
        let next = [0u32, 2, 0];
        let mut head = 1u32;
        assert_eq!(sub_471f90(&mut head, &next), 2);
        assert_eq!(head, 2);
        assert_eq!(sub_471f90(&mut head, &next), 0);
        assert_eq!(head, 0);
        let mut state = 5u32;
        let mut last = 0u32;
        let mut out = [0u32; 115];
        sub_407f30(3, &mut state, 1000, &mut last, &mut out);
        assert_eq!((state, last, out[0]), (135, 135, 2));
        assert_eq!((out[12], out[51], out[90]), (1320, 1320, 1320));
        let mut next = vec![0u32; 4];
        next[1] = 2;
        next[2] = 3;
        next[3] = 0;
        let mut head = 1u32;
        assert_eq!(sub_409fe0(&mut head, &mut next, 2), 1);
        assert_eq!((head, next[2]), (3, 0));
        let mut next = vec![0u32; 4];
        next[1] = 2;
        next[2] = 3;
        next[3] = 0;
        let mut head = 1u32;
        assert_eq!(sub_409fe0(&mut head, &mut next, 5), 0);
        assert_eq!(head, 1);
        let mut nodes = vec![[0u32; 3]; 3];
        nodes[1] = [11, 22, 0];
        let (mut head, mut free) = (1u32, 0u32);
        let (mut o2, mut o3) = (0u32, 0u32);
        assert_eq!(
            sub_40a0c0(&mut head, &mut free, &mut nodes, &mut o2, &mut o3),
            1
        );
        assert_eq!((o2, o3, head, free), (11, 22, 0, 1));
        assert_eq!(
            sub_40a0c0(&mut head, &mut free, &mut nodes, &mut o2, &mut o3),
            0
        );
        assert_eq!((o2, o3), (0, 0));
    }
}
