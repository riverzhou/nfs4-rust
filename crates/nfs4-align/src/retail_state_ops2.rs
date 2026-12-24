//! Second batch of small retail predicates/stubs/getters (0x4B..0x4D).

/// `sub_4B0E10`: signed char at field+11 is negative.
pub fn sub_4b0e10(byte11: u8) -> bool {
    (byte11 as i8) < 0
}

/// `sub_4B25C0`: precedence selector 6 / 5 / -3.
pub fn sub_4b25c0(d741a40: u32, d741a4c: u32) -> i32 {
    if d741a40 != 0 {
        6
    } else if d741a4c != 0 {
        5
    } else {
        -3
    }
}

// Empty functions.
pub fn sub_4b2650() {}
pub fn sub_4b2670() {}
pub fn sub_4b3000() {}
pub fn sub_4b3020() {}
pub fn sub_4b68e0() {}
pub fn sub_4b6cf0() {}
pub fn sub_4bc640() {}
pub fn sub_4bcb30() {}
pub fn sub_4bcb50() {}
pub fn sub_4be200() {}
pub fn sub_4be3a0() {}
pub fn sub_4bf2e0() {}
pub fn sub_4bf400() {}
pub fn sub_4c1970() {}
pub fn sub_4c6760() {}
pub fn sub_4cafa0() {}
pub fn sub_4e5980() {}
pub fn sub_4e5990() {}
pub fn sub_4e5b90() {}

// Constant-zero returns.
pub fn sub_4b6760() -> i32 {
    0
}
pub fn sub_4b7b20() -> i32 {
    0
}
pub fn sub_4beb00() -> i32 {
    0
}
pub fn sub_4beb20() -> i32 {
    0
}
pub fn sub_4bfaa0() -> i32 {
    0
}
/// Constant one return.
pub fn sub_4b68b0() -> i32 {
    1
}

/// `sub_4B3520`: clear dword_741BB0/BBC/BAC/BA8.
pub fn sub_4b3520(bb0: &mut u32, bbc: &mut u32, bac: &mut u32, ba8: &mut u32) {
    *bb0 = 0;
    *bbc = 0;
    *bac = 0;
    *ba8 = 0;
}

/// `sub_4BC840`: field136=a2; return a2.
pub fn sub_4bc840(field136: &mut u32, a2: u32) -> u32 {
    *field136 = a2;
    a2
}
/// `sub_4BCBE0`: byte91=a2; byte90=a3; return a3.
pub fn sub_4bcbe0(byte91: &mut u8, byte90: &mut u8, a2: u8, a3: u8) -> u8 {
    *byte91 = a2;
    *byte90 = a3;
    a3
}
/// `sub_4BFAC0`: return dword_741CB0.
pub fn sub_4bfac0(value: u32) -> u32 {
    value
}
/// `sub_4BFC90`: store `result` in off_5B9A48 and return it.
pub fn sub_4bfc90(result: u32, global: &mut u32) -> u32 {
    *global = result;
    result
}
/// `sub_4C1920`: non-null string with 1..=10 bytes (strlen <= 0xA).
pub fn sub_4c1920(s: Option<&str>) -> bool {
    matches!(s, Some(v) if !v.is_empty() && v.len() <= 10)
}
/// `sub_4C2D50`: idx=a2+(a1<<8); ++table[idx]; return idx.
pub fn sub_4c2d50(a1: u32, a2: u32, table: &mut [u8]) -> u32 {
    let idx = a2 + (a1 << 8);
    table[idx as usize] = table[idx as usize].wrapping_add(1);
    idx
}
/// `sub_4C61F0`: table[(a1+offset)%256].
pub fn sub_4c61f0(a1: u32, offset: u32, table: &[u8; 256]) -> u8 {
    table[((a1.wrapping_add(offset)) % 256) as usize]
}
/// `sub_4C65A0`: base+18*i for i<14400 else null.
pub fn sub_4c65a0(a1: u32, base: usize) -> Option<usize> {
    if a1 < 14400 {
        Some(base + 18 * a1 as usize)
    } else {
        None
    }
}
/// `sub_4C6830`: dword_7C3C00=0; return 0.
pub fn sub_4c6830(global: &mut u32) -> i32 {
    *global = 0;
    0
}
/// `sub_4C7040`: return dword_7C3C10.
pub fn sub_4c7040(value: u32) -> u32 {
    value
}
/// `sub_4CEF10` / `sub_4CEF40`: float array element addresses.
pub fn sub_4cef10(a1: usize, a2: usize) -> usize {
    40 * a1 + 4 + 8 * a2
}
pub fn sub_4cef40(a1: usize, a2: usize) -> usize {
    40 * a1 + 8 * a2
}
/// `sub_4D0080`: returns (v+1)/3, stores (v+1)%3.
pub fn sub_4d0080(v: &mut u32) -> u32 {
    let result = (v.wrapping_add(1)) / 3;
    *v = (v.wrapping_add(1)) % 3;
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signed_byte_precedence_and_stub_batch_match_decompiled_code() {
        assert!(sub_4b0e10(0x80));
        assert!(!sub_4b0e10(0x7F));
        assert_eq!(sub_4b25c0(1, 1), 6);
        assert_eq!(sub_4b25c0(0, 1), 5);
        assert_eq!(sub_4b25c0(0, 0), -3);
        assert_eq!(sub_4b6760(), 0);
        assert_eq!(sub_4b7b20(), 0);
        assert_eq!(sub_4beb00(), 0);
        assert_eq!(sub_4beb20(), 0);
        assert_eq!(sub_4bfaa0(), 0);
        assert_eq!(sub_4b68b0(), 1);
        sub_4b2650();
        sub_4b2670();
        sub_4b3000();
        sub_4b3020();
        sub_4b68e0();
        sub_4b6cf0();
        sub_4bc640();
        sub_4bcb30();
        sub_4bcb50();
        sub_4be200();
        sub_4be3a0();
        sub_4bf2e0();
        sub_4bf400();
        sub_4c1970();
        sub_4c6760();
        sub_4cafa0();
        sub_4e5980();
        sub_4e5990();
        sub_4e5b90();
    }

    #[test]
    fn setter_field_getter_string_and_table_batch_match_decompiled_code() {
        let (mut a, mut b, mut c, mut d) = (1u32, 2u32, 3u32, 4u32);
        sub_4b3520(&mut a, &mut b, &mut c, &mut d);
        assert_eq!((a, b, c, d), (0, 0, 0, 0));
        let mut field = 0u32;
        assert_eq!(sub_4bc840(&mut field, 0x1234), 0x1234);
        assert_eq!(field, 0x1234);
        let (mut b91, mut b90) = (0u8, 0u8);
        assert_eq!(sub_4bcbe0(&mut b91, &mut b90, 1, 2), 2);
        assert_eq!((b90, b91), (2, 1));
        assert_eq!(sub_4bfac0(0x1234_5678), 0x1234_5678);
        let mut g = 0u32;
        assert_eq!(sub_4bfc90(0xAA, &mut g), 0xAA);
        assert_eq!(g, 0xAA);
        assert!(!sub_4c1920(None));
        assert!(!sub_4c1920(Some("")));
        assert!(sub_4c1920(Some("x")));
        assert!(sub_4c1920(Some("0123456789")));
        assert!(!sub_4c1920(Some("0123456789A")));
        let mut t = vec![0u8; 0x300];
        assert_eq!(sub_4c2d50(1, 2, &mut t), 0x102);
        assert_eq!(t[0x102], 1);
        assert_eq!(sub_4c2d50(1, 2, &mut t), 0x102);
        assert_eq!(t[0x102], 2);
        let mut tab = [0u8; 256];
        tab[5] = 0x77;
        assert_eq!(sub_4c61f0(1, 4, &tab), 0x77);
        assert_eq!(sub_4c61f0(0xFFFF_FFFF, 6, &tab), 0x77); // (-1+6)%256=5
        assert_eq!(sub_4c65a0(0, 1000), Some(1000));
        assert_eq!(sub_4c65a0(14399, 1000), Some(260182));
        assert_eq!(sub_4c65a0(14400, 1000), None);
        let mut z = 5u32;
        assert_eq!(sub_4c6830(&mut z), 0);
        assert_eq!(z, 0);
        assert_eq!(sub_4c7040(9), 9);
        assert_eq!(sub_4cef10(2, 3), 40 * 2 + 4 + 8 * 3);
        assert_eq!(sub_4cef40(2, 3), 40 * 2 + 8 * 3);
        for v0 in 0..7u32 {
            let mut v = v0;
            let q = sub_4d0080(&mut v);
            assert_eq!(q, (v0 + 1) / 3);
            assert_eq!(v, (v0 + 1) % 3);
        }
    }
}
