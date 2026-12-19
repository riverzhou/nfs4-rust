//! Eighty-third small batch: block ring read/write and masked bit extraction.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RingRead {
    pub pos: u32,
    pub limit: u32,
    pub shift: u8,
}
/// `sub_587654`: block read from pos; wrap tail zero-fills. Returns −1 if pos≥limit.
pub fn sub_587654(st: &mut RingRead, src: &[u8], a2: u32, dst: &mut [u8]) -> i32 {
    if st.pos >= st.limit {
        return -1;
    }
    let v4 = st.pos;
    let v5 = st.limit;
    st.pos = v4 + a2;
    let sh = st.shift as usize;
    if v4 + a2 < v5 {
        let n = (a2 as usize) << sh;
        let s = (v4 as usize) << sh;
        dst[..n].copy_from_slice(&src[s..s + n]);
    } else {
        let n1 = ((v5 - v4) as usize) << sh;
        let s = (v4 as usize) << sh;
        dst[..n1].copy_from_slice(&src[s..s + n1]);
        let total = (a2 as usize) << sh;
        dst[n1..total].fill(0);
    }
    1
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RingWrite {
    pub pos: u32,
    pub start: u32,
    pub end: u32,
    pub shift: u8,
}
/// `sub_587730`: write a2 units from ring blocks to dst; wrap to start after end.
pub fn sub_587730(src: &[u8], st: &mut RingWrite, mut remaining: u32, dst: &mut [u8]) -> i32 {
    let sh = st.shift as usize;
    let mut out = 0usize;
    while remaining > 0 {
        let mut v4 = st.end - st.pos + 1;
        if remaining < v4 {
            v4 = remaining;
        }
        remaining -= v4;
        let s = (st.pos as usize) << sh;
        let n = (v4 as usize) << sh;
        dst[out..out + n].copy_from_slice(&src[s..s + n]);
        out += n;
        let v5 = v4 + st.pos;
        st.pos = if v5 > st.end { st.start } else { v5 };
    }
    1
}
/// `sub_5880D0`: extract low a2 bits, shift buffer right, refill a byte if count<8.
pub fn sub_5880d0(data: &[u8], ptr: &mut usize, bits: &mut u32, count: &mut i32, a2: u32) -> u32 {
    let v2 = *bits;
    let v3 = v2 & ((1u32 << a2) - 1);
    let v4 = *count - a2 as i32;
    *count = v4;
    *bits = v2 >> a2;
    if v4 < 8 {
        let v6 = u32::from(data[*ptr]);
        let v7 = v4 as u32;
        *ptr += 1;
        *bits |= v6.wrapping_shl(v7);
        *count = v4 + 8;
    }
    v3
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring_read_write_match_decompile() {
        let src: Vec<u8> = (0..32).collect();
        let mut st = RingRead {
            pos: 1,
            limit: 3,
            shift: 1,
        };
        let mut dst = [0xEEu8; 4];
        assert_eq!(sub_587654(&mut st, &src, 1, &mut dst), 1);
        assert_eq!((st.pos, &dst[..2]), (2, &[2u8, 3][..]));
        let mut st = RingRead {
            pos: 2,
            limit: 3,
            shift: 1,
        };
        let mut dst = [0xEEu8; 4];
        assert_eq!(sub_587654(&mut st, &src, 2, &mut dst), 1);
        assert_eq!(st.pos, 4);
        assert_eq!(dst, [4, 5, 0, 0]);
        let mut st = RingRead {
            pos: 3,
            limit: 3,
            shift: 0,
        };
        assert_eq!(sub_587654(&mut st, &src, 1, &mut dst), -1);
        let mut wst = RingWrite {
            pos: 1,
            start: 1,
            end: 3,
            shift: 1,
        };
        let mut out = [0u8; 8];
        assert_eq!(sub_587730(&src, &mut wst, 4, &mut out), 1);
        assert_eq!(wst.pos, 2);
        assert_eq!(out, [2, 3, 4, 5, 6, 7, 2, 3]);
    }

    #[test]
    fn masked_bit_extract_matches_decompile() {
        let data = [0xABu8, 0xCD];
        let (mut ptr, mut bits, mut count) = (0usize, 0x1234u32, 12i32);
        assert_eq!(sub_5880d0(&data, &mut ptr, &mut bits, &mut count, 4), 4);
        assert_eq!((ptr, bits, count), (0, 0x123, 8));
        assert_eq!(sub_5880d0(&data, &mut ptr, &mut bits, &mut count, 4), 3);
        assert_eq!((ptr, bits, count), (1, 0xAB2, 12));
        assert_eq!(sub_5880d0(&data, &mut ptr, &mut bits, &mut count, 4), 2);
        assert_eq!(bits, 0xAB);
    }
}
