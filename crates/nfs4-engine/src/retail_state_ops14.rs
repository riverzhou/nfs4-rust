//! Fourteenth small batch: overlap predicates, range offsets and a ratio gate.

/// `sub_4B9060`: x/y halfword overlap predicate.
pub fn sub_4b9060(f140: u32, f142: u32, f138: u32, f144: u32, d821b30: u32, d821b34: u32) -> bool {
    let a = (f140 >> 16) as i32;
    let b = (f142 >> 16) as i32;
    let c = (f138 >> 16) as i32;
    let d = (f144 >> 16) as i32;
    a < d821b30 as i32 && a + b > d821b30 as i32 && c < d821b34 as i32 && d + c > d821b34 as i32
}
/// `sub_4B9170`: three-way offset formula.
pub fn sub_4b9170(d729284: u32, word94: u16, f140: u32, f148: u32) -> i32 {
    if d729284 != 0 {
        (f140 >> 16) as i32 + 12
    } else if word94 == 1 {
        (f140 >> 16) as i32 + 29
    } else {
        (f148 >> 16) as i32 + 8
    }
}
/// `sub_4B91D0`: three-way span formula.
pub fn sub_4b91d0(d729284: u32, word94: u16, f140: u32, f142: u32, f148: u32, f150: u32) -> i32 {
    if d729284 != 0 {
        (f140 >> 16) as i32 + (f142 >> 16) as i32 - 29
    } else if word94 == 1 {
        (f140 >> 16) as i32 + (f142 >> 16) as i32 - 30
    } else {
        (f148 >> 16) as i32 + (f150 >> 16) as i32 - 7
    }
}
/// `sub_5017B0`: if |f1084|<=5.0 store0 else ratio; return a2.
pub fn sub_5017b0(f1084: f32, f1076: f32, a2: i32, field1280: &mut f32) -> i32 {
    if f1084.abs() <= 5.0 {
        *field1280 = 0.0;
    } else {
        *field1280 = f1076 / f1084;
    }
    a2
}
/// `sub_5217A0`: byte subtraction choosing one of two forms by global flags.
pub fn sub_5217a0(
    d82651c: u32,
    table0: u32,
    d8574d0: u32,
    byte_idx0: u8,
    byte_idx1: u8,
    d7c4d24: u32,
) -> i32 {
    if d82651c != 0 {
        i32::from(table0 as u8) - d8574d0 as i32
    } else if d7c4d24 == 0 {
        i32::from(byte_idx1) - i32::from(byte_idx0)
    } else {
        i32::from(byte_idx0) - i32::from(byte_idx1)
    }
}
/// `sub_4735D0`: if count-1>=a2, table[a2]+field1 else0.
pub fn sub_4735d0(count: u32, a2: u32, field1: u32, table_value: u32) -> u32 {
    if count.wrapping_sub(1) >= a2 {
        table_value.wrapping_add(field1)
    } else {
        0
    }
}
/// `sub_51DA00`: append src[1..a2] to global ring buffer; return a2-1.
pub fn sub_51da00(write_pos: &mut usize, buf: &mut Vec<u8>, src: &[u8], a2: u32) -> i32 {
    let n = (a2 - 1) as usize;
    buf.extend_from_slice(&src[1..1 + n]);
    *write_pos += n;
    n as i32
}
/// `sub_5455F0`: table[a1&0xF]+48 pointer dereference value supplied.
pub fn sub_5455f0(a1: u32, table: &[u32]) -> u32 {
    table[(a1 & 0xF) as usize]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlap_predicates_offsets_and_ratio_gate_match_decompile() {
        assert!(sub_4b9060(0x40000, 0x20000, 0x50000, 0x20000, 5, 6));
        assert!(!sub_4b9060(0x40000, 0x20000, 0x50000, 0x20000, 5, 0));
        assert_eq!(sub_4b9170(1, 0, 0x20000, 99), 14);
        assert_eq!(sub_4b9170(0, 1, 0x20000, 99), 31);
        assert_eq!(sub_4b9170(0, 0, 0, 0x30000), 11);
        assert_eq!(sub_4b91d0(1, 0, 0x20000, 0x40000, 0, 0), 6 - 29);
        assert_eq!(sub_4b91d0(0, 1, 0x20000, 0x40000, 0, 0), 6 - 30);
        assert_eq!(sub_4b91d0(0, 0, 0, 0, 0x30000, 0x50000), 8 - 7);
        let mut out = 9.0f32;
        assert_eq!(sub_5017b0(1.0, 5.0, 7, &mut out), 7);
        assert_eq!(out, 0.0);
        assert_eq!(sub_5017b0(10.0, 5.0, 8, &mut out), 8);
        assert_eq!(out, 0.5);
        assert_eq!(sub_5217a0(1, 0x1234, 10, 0, 0, 0), 0x34 - 10);
        assert_eq!(sub_5217a0(0, 0, 10, 0x10, 0x40, 0), 0x30);
        assert_eq!(sub_5217a0(0, 0, 10, 0x10, 0x40, 1), 0x10 - 0x40);
        assert_eq!(sub_4735d0(5, 4, 10, 100), 110);
        assert_eq!(sub_4735d0(5, 5, 10, 100), 0);
        let mut buf = Vec::new();
        let mut pos = 0usize;
        assert_eq!(sub_51da00(&mut pos, &mut buf, &[9, 1, 2, 3, 4], 4), 3);
        assert_eq!(buf, vec![1, 2, 3]);
        assert_eq!(pos, 3);
        assert_eq!(sub_5455f0(17, &[10, 20]), 20);
    }
}
