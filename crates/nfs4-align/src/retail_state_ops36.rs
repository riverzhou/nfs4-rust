//! Thirty-sixth small batch: 3D delta/prev update, packed screen mapping, atom init.

/// `sub_427320`: flag 2/3 → delta=(new-prev)*32, update prev, return true;
/// else table[49*a1]+20 into other and return false.
pub fn sub_427320(
    a1: usize,
    flag: u32,
    new: [f32; 3],
    prev: &mut [f32],
    delta: &mut [f32; 3],
    table: &[u32],
    other: &mut u32,
) -> bool {
    if flag == 2 || flag == 3 {
        for j in 0..3 {
            delta[j] = (new[j] - prev[3 * a1 + j]) * 32.0;
            prev[3 * a1 + j] = new[j];
        }
        true
    } else {
        *other = table[49 * a1].wrapping_add(20);
        false
    }
}
fn rd_u16(buf: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([buf[off], buf[off + 1]])
}
/// `sub_4C6380`: unpack three words from a byte packet and map to screen-space
/// coordinates using stride-21 f32 row per high-word index.
pub fn sub_4c6380(packet: &[u8; 12], table: &[f32], out: &mut [i32; 3]) {
    let idx = (u32::from_le_bytes([packet[0], packet[1], packet[2], packet[3]]) >> 16) as usize;
    let x = rd_u16(packet, 4) as i16 as i32;
    let y = rd_u16(packet, 6) as i16 as i32;
    let z = rd_u16(packet, 8) as i16 as i32;
    out[0] = (x << 8) + (table[21 * idx] * 65536.0) as i32;
    out[1] = (y << 8) + (table[21 * idx + 1] * 65536.0) as i32;
    out[2] = (z << 8) + (table[21 * idx + 2] * 65536.0) as i32;
}
#[derive(Debug, Default, PartialEq, Eq)]
pub struct State4df7d0 {
    pub d3c: u32,
    pub d54: u32,
    pub d58: u32,
    pub d74: u32,
    pub d78: u32,
    pub d70: u32,
    pub d5c: u32,
    pub d68: u32,
    pub d6c: u32,
    pub d64: u32,
    pub d8c: u32,
    pub d80: u32,
    pub d88: u32,
    pub d38: u32,
}
/// `sub_4DF7D0`: assign 14 constants; return17156.
pub fn sub_4df7d0(s: &mut State4df7d0) -> u32 {
    s.d3c = 260;
    s.d54 = 22532;
    s.d58 = 22276;
    s.d74 = 19972;
    s.d78 = 18948;
    s.d70 = 3844;
    s.d5c = 15620;
    s.d68 = 16132;
    s.d6c = 16388;
    s.d64 = 16644;
    s.d8c = 16900;
    s.d80 = 17156;
    s.d88 = 17412;
    s.d38 = 0;
    17156
}
/// `sub_472200`: walk next-map to the node whose next is0; return (head,last).
pub fn sub_472200(head: u32, next: &[u32]) -> (u32, u32) {
    let mut i = head;
    loop {
        if next[i as usize] == 0 {
            return (head, i);
        }
        i = next[i as usize];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delta_prev_and_packed_screen_mapping_match_decompile() {
        let mut prev = vec![1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0];
        let mut delta = [0.0f32; 3];
        let mut other = 0u32;
        let table = [0u32; 100];
        assert!(sub_427320(
            1,
            2,
            [5.0, 6.0, 8.0],
            &mut prev,
            &mut delta,
            &table,
            &mut other
        ));
        assert_eq!(delta, [32.0, 32.0, 64.0]);
        assert_eq!(&prev[3..6], &[5.0, 6.0, 8.0]);
        assert!(!sub_427320(
            1, 0, [0.0; 3], &mut prev, &mut delta, &table, &mut other
        ));
        assert_eq!(other, 20);
        let mut table = vec![0.0f32; 21 * 2];
        table[21] = 0.5;
        table[22] = 0.5;
        table[23] = 0.5;
        let mut packet = [0u8; 12];
        packet[2] = 1; // high word index=1
        packet[4] = 3;
        packet[6] = 4;
        packet[8] = 5;
        let mut out = [0i32; 3];
        sub_4c6380(&packet, &table, &mut out);
        assert_eq!(out, [3 * 256 + 32768, 4 * 256 + 32768, 5 * 256 + 32768]);
    }

    #[test]
    fn atom_state_init_and_list_tail_match_decompile() {
        let mut s = State4df7d0::default();
        assert_eq!(sub_4df7d0(&mut s), 17156);
        assert_eq!(s.d3c, 260);
        assert_eq!(s.d54, 22532);
        assert_eq!(s.d58, 22276);
        assert_eq!(s.d74, 19972);
        assert_eq!(s.d78, 18948);
        assert_eq!(s.d70, 3844);
        assert_eq!(s.d5c, 15620);
        assert_eq!(s.d68, 16132);
        assert_eq!(s.d6c, 16388);
        assert_eq!(s.d64, 16644);
        assert_eq!(s.d8c, 16900);
        assert_eq!(s.d80, 17156);
        assert_eq!(s.d88, 17412);
        assert_eq!(s.d38, 0);
        let next = [0u32, 2, 3, 0];
        assert_eq!(sub_472200(1, &next), (1, 3));
        assert_eq!(sub_472200(2, &next), (2, 3));
    }
}
