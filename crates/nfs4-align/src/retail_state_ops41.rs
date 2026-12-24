//! Forty-first small batch: nibble pack/unpack, packed color, strings and id scan.

/// `sub_542F50`: comparator state change or dirty → clear row bytes at stride12;
/// store state and return it.
pub fn sub_542f50(
    a1: usize,
    comparators: &[u32],
    dirty: &[u32],
    old: &mut [u32],
    count: usize,
    bytes: &mut [u8],
) -> i32 {
    let v4 = i32::from(comparators[a1] == 1);
    if old[a1] != v4 as u32 || dirty[a1] != 0 {
        for i in 0..count {
            bytes[9600 * a1 + 12 * i] = 0;
        }
    }
    old[a1] = v4 as u32;
    v4
}
/// `sub_556840`: 8 blocks of 8 dwords = value, blocks at stride a2 dwords.
pub fn sub_556840(out: &mut [u32], a2: usize, value: u32) {
    for i in 0..8 {
        for j in 0..8 {
            out[i * a2 + j] = value;
        }
    }
}
/// `sub_558030`: packet u16@0 must1 and u16@2 either2238 or65535.
pub fn sub_558030(packet: &[u8]) -> bool {
    let v1 = u16::from_le_bytes([packet[0], packet[1]]);
    let v2 = u16::from_le_bytes([packet[2], packet[3]]);
    v1 == 1 && (v2 == 2238 || v2 == 0xFFFF)
}
/// `sub_55B270`: unpack a3 nibbles via table to bytes.
pub fn sub_55b270(src: &[u8], a3: usize, table: &[u32; 16], out: &mut [u8]) -> u8 {
    let mut result = 0u8;
    for i in 0..a3 {
        let mut v5 = src[i >> 1];
        if i & 1 != 0 {
            v5 >>= 4;
        } else {
            v5 &= 0xF;
        }
        let t = table[v5 as usize];
        result = ((16 * (((t >> 24) & 0xFF) >> 4)) | (((t >> 8) & 0xFF) >> 4)) as u8;
        out[i] = result;
    }
    result
}
/// `sub_55B300`: pack a3 nibbles via table into u16 words.
pub fn sub_55b300(src: &[u8], a3: usize, table: &[u32; 16], out: &mut [u16]) -> i32 {
    for i in 0..a3 {
        let v5 = src[i >> 1];
        let v6 = if i & 1 != 0 { v5 >> 4 } else { v5 & 0xF };
        let t = table[v6 as usize];
        out[i] = (((t & 0xFF) >> 4)
            | (16 * (((t >> 8) & 0xFF) >> 4))
            | ((((t >> 16) & 0xFF) >> 4) << 8)
            | ((((t >> 24) & 0xFF) >> 4) << 12)) as u16;
    }
    a3 as i32
}
/// `sub_560982`: packed two-output color conversion per iteration.
pub fn sub_560982(src: &[u32], a3: usize, out: &mut [u32]) {
    for i in 0..a3 {
        let v3 = src[i];
        let v4 = (v3.wrapping_shl(8)) & 0x7F00_0000;
        let v5 = (0x007F_0000 & (src[i + 1] >> 8)) | v4 | (src[i + 1] & 0x7F7F);
        let sum = v3.wrapping_add(v5);
        out[2 * i] = (0x007F_0000 & (sum >> 9)) | (v3 & 0x7F00_7F7F);
        out[2 * i + 1] = v4 | (0x007F_7F7F & (sum >> 1));
    }
}
/// `sub_560A7C`: convert pairs of dwords via 2*x-(x>>2 & mask)+269488144.
pub fn sub_560a7c(src: &[u32], a3: usize, out: &mut [u32]) {
    let mut remaining = a3 as i32;
    let mut i = 0usize;
    loop {
        let convert = |x: u32| -> u32 {
            let v5 = 2u32
                .wrapping_mul(x)
                .wrapping_sub((x >> 2) & 0x1F1F_1F1F)
                .wrapping_add(269_488_144);
            (v5.wrapping_shl(24)) | ((v5 >> 24) & 0xFF) | (v5 & 0x00FF_FF00)
        };
        out[2 * i] = convert(src[2 * i]);
        out[2 * i + 1] = convert(src[2 * i + 1]);
        remaining -= 2;
        i += 1;
        if remaining <= 0 || a3 <= 2 {
            break;
        }
    }
}
/// `sub_561714`: scan bytes from start until NUL, limit, or result==limit.
pub fn sub_561714(bytes: &[u8], start: usize, limit: usize) -> i32 {
    let mut result = 0usize;
    loop {
        let v7 = bytes[start + result];
        if v7 == 0 || result == limit {
            break;
        }
        result += 1;
    }
    result as i32
}
/// `sub_561FBC`: in-place ASCII uppercase until NUL; return processed count.
pub fn sub_561fbc(buf: &mut [u8]) -> usize {
    let mut i = 0usize;
    while buf[i] != 0 {
        buf[i] = buf[i].to_ascii_uppercase();
        i += 1;
    }
    i
}
/// `sub_563D88`: find next free nonzero id among32 active slots; return id.
pub fn sub_563d88(start: u8, active: &[bool; 32], ids: &[u8; 32]) -> u8 {
    let mut v0 = start;
    loop {
        v0 = v0.wrapping_add(1);
        if v0 == 0 {
            v0 = 1;
        }
        let mut collision = false;
        for i in 0..32 {
            if active[i] && ids[i] == v0 {
                collision = true;
                break;
            }
        }
        if !collision {
            return v0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_flags_block_fill_and_packet_check_match_decompile() {
        let mut old = [0u32; 3];
        let comparators = [0u32, 1, 0];
        let dirty = [0u32; 3];
        let mut bytes = vec![9u8; 9600 * 2 + 12 * 4];
        assert_eq!(
            sub_542f50(1, &comparators, &dirty, &mut old, 3, &mut bytes),
            1
        );
        assert_eq!(old[1], 1);
        assert_eq!((bytes[9600], bytes[9600 + 24]), (0, 0));
        bytes[9600] = 9;
        assert_eq!(
            sub_542f50(1, &comparators, &dirty, &mut old, 3, &mut bytes),
            1
        );
        assert_eq!(bytes[9600], 9);
        let mut out = vec![0u32; 8 * 10 + 8];
        sub_556840(&mut out, 10, 0x1234);
        assert_eq!(
            (out[0], out[7], out[8], out[10], out[77]),
            (0x1234, 0x1234, 0, 0x1234, 0x1234)
        );
        let mut p = [0u8; 4];
        p[..2].copy_from_slice(&1u16.to_le_bytes());
        p[2..].copy_from_slice(&2238u16.to_le_bytes());
        assert!(sub_558030(&p));
        p[2..].copy_from_slice(&0xFFFFu16.to_le_bytes());
        assert!(sub_558030(&p));
        p[2..].copy_from_slice(&7u16.to_le_bytes());
        assert!(!sub_558030(&p));
    }

    #[test]
    fn nibble_and_color_conversions_match_decompile() {
        let mut table = [0u32; 16];
        table[1] = 0x1234_5678;
        table[2] = 0xABCD_EF12;
        let src = [0x21u8, 0x43];
        let mut out = [0u8; 4];
        assert_eq!(sub_55b270(&src, 4, &table, &mut out), 0);
        assert_eq!(&out[..4], &[0x15, 0xAE, 0, 0]);
        let mut words = [0u16; 4];
        assert_eq!(sub_55b300(&src, 4, &table, &mut words), 4);
        assert_eq!(&words[..4], &[0x1357, 0xACE1, 0, 0]);
        let src = [0x01020304u32, 0x05060708];
        let mut out = [0u32; 4];
        sub_560982(&src, 1, &mut out);
        assert_eq!(out, [0x01010304, 0x02030506, 0, 0]);
        let mut out = [0u32; 4];
        sub_560a7c(&src, 2, &mut out);
        assert_eq!(out, [0x17141612, 0x1E1B1D19, 0, 0]);
    }

    #[test]
    fn string_scans_and_id_scan_match_decompile() {
        assert_eq!(sub_561714(b"abc\0", 0, 10), 3);
        assert_eq!(sub_561714(b"abc\0", 0, 2), 2);
        assert_eq!(sub_561714(b"abc\0", 1, 10), 2);
        let mut buf = *b"aBc\0z";
        assert_eq!(sub_561fbc(&mut buf), 3);
        assert_eq!(&buf[..4], b"ABC\0");
        let active = [
            true, true, false, false, false, false, false, false, false, false, false, false,
            false, false, false, false, false, false, false, false, false, false, false, false,
            false, false, false, false, false, false, false, false,
        ];
        let mut ids = [0u8; 32];
        ids[0] = 1;
        ids[1] = 2;
        assert_eq!(sub_563d88(0, &active, &ids), 3);
        let mut active2 = [false; 32];
        active2[0] = true;
        let mut ids2 = [0u8; 32];
        ids2[0] = 255;
        assert_eq!(sub_563d88(254, &active2, &ids2), 1);
    }
}
