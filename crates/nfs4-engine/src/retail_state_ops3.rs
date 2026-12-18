//! Third batch of small retail predicates/stubs/state ops (0x4D..0x53).

/// `sub_4D0010`: with gates, toggle dword_7C3D80 as a BOOL (0<->1).
pub fn sub_4d0010(d7c3d80: &mut u32, d7c4bec: u32, d7c4be4: u32) {
    if d7c4bec != 1 && d7c4be4 == 0 {
        *d7c3d80 = u32::from(*d7c3d80 == 0);
    }
}
/// `sub_4EC6F0`: global |= result; return result.
pub fn sub_4ec6f0(global: &mut u32, result: u32) -> u32 {
    *global |= result;
    result
}
/// `sub_4ECFD0` / `sub_4ED0C0`: store result and return it.
pub fn sub_4ecfd0(result: u32, g: &mut u32) -> u32 {
    *g = result;
    result
}
pub fn sub_4ed0c0(result: u32, g: &mut u32) -> u32 {
    *g = result;
    result
}
/// `sub_4F2490`: return dword_8244D8.
pub fn sub_4f2490(value: u32) -> u32 {
    value
}
/// `dword_828798 == n` predicates.
pub fn sub_505320(v: u32) -> bool {
    v == 0
}
pub fn sub_505340(v: u32) -> bool {
    v == 1
}
pub fn sub_505360(v: u32) -> bool {
    v == 2
}
pub fn sub_505380(v: u32) -> bool {
    v == 4
}
pub fn sub_5053a0(v: u32) -> bool {
    v == 5
}
pub fn sub_5053c0(v: u32) -> bool {
    v == 6
}
pub fn sub_5053e0(v: u32) -> bool {
    v == 7
}
/// `sub_505460`: constant 0. `sub_506380`, `sub_506450`, `sub_513AE0`,
/// `sub_513AF0`, `sub_516330`, `sub_52EC10` are also constant 0.
pub fn sub_505460() -> i32 {
    0
}
pub fn sub_506380() -> i32 {
    0
}
pub fn sub_506450() -> i32 {
    0
}
pub fn sub_513ae0() -> i32 {
    0
}
pub fn sub_513af0() -> i32 {
    0
}
pub fn sub_516330() -> i32 {
    0
}
pub fn sub_52ec10() -> i32 {
    0
}
/// `sub_5057A0`: three dwords = 0xFFFFFFFF.
pub fn sub_5057a0(a: &mut u32, b: &mut u32, c: &mut u32) {
    *a = u32::MAX;
    *b = u32::MAX;
    *c = u32::MAX;
}
/// getters.
pub fn sub_505fa0(value: u32) -> u32 {
    value
}
pub fn sub_5060a0(value: u32) -> bool {
    value == 0
}
pub fn sub_517490(value: u32) -> u32 {
    value
}
pub fn sub_517670(value: u32) -> u32 {
    value
}
/// `sub_508B80`: dword_828F58 = dword_853B5C; return it.
pub fn sub_508b80(g: &mut u32, value: u32) -> u32 {
    *g = value;
    value
}
/// `sub_510A00`: dword_828FD8 = dword_828FD0; return it.
pub fn sub_510a00(dst: &mut u32, src: u32) -> u32 {
    *dst = src;
    src
}
/// `sub_510B00`: clear two dwords.
pub fn sub_510b00(a: &mut u32, b: &mut u32) {
    *a = 0;
    *b = 0;
}
/// `sub_511730`: if dword_8290A0>=2 && dword_7C4BEC>=2 clear 7C4BEC; then clear 8290A0.
pub fn sub_511730(d7c4bec: &mut u32, d8290a0: &mut u32) {
    if *d8290a0 >= 2 && *d7c4bec >= 2 {
        *d7c4bec = 0;
    }
    *d8290a0 = 0;
}
/// `sub_5121A0`: constant 1.
pub fn sub_5121a0() -> i32 {
    1
}
/// `sub_512980`: if result > table[a2], table[a2]=result; return result.
pub fn sub_512980(result: u32, table: &mut [u32], a2: usize) -> u32 {
    if result > table[a2] {
        table[a2] = result;
    }
    result
}
/// `sub_514BF0`: *a1 == *(a2+56).
pub fn sub_514bf0(value: u32, field56: u32) -> bool {
    value == field56
}
/// `sub_515DE0`: strcmp(a1,a2)==0.
pub fn sub_515de0(a1: &str, a2: &str) -> bool {
    a1 == a2
}
/// `sub_515E10`: *a1 == *(a2+36).
pub fn sub_515e10(value: u32, field36: u32) -> bool {
    value == field36
}
/// `sub_5191E0`: `(a2 + dword_853B5C/2) % (32/a1) != 0`.
pub fn sub_5191e0(a1: u32, a2: u32, d853b5c: u32) -> bool {
    !(a2.wrapping_add(d853b5c / 2)).is_multiple_of(32 / a1)
}
/// `sub_5251B0`: dword_87EE80=0.
pub fn sub_5251b0(value: &mut u32) {
    *value = 0;
}
/// `sub_52A990`: dword_8981C4[58*a1] == 0.
pub fn sub_52a990(slot_value: u32) -> bool {
    slot_value == 0
}
/// `sub_52B0A0` getter; `sub_52B0C0` getter.
pub fn sub_52b0a0(field676: u32) -> u32 {
    field676
}
pub fn sub_52b0c0(value: u32) -> u32 {
    value
}
/// `sub_52D420`: 12*a2 + 296*a1 + 368 + 16*a3.
pub fn sub_52d420(a1: u32, a2: u32, a3: u32) -> u32 {
    a2.wrapping_mul(12)
        .wrapping_add(a1.wrapping_mul(296))
        .wrapping_add(368)
        .wrapping_add(a3.wrapping_mul(16))
}
/// `sub_52EC20`: empty.
pub fn sub_52ec20() {}
/// `sub_52F9A0`: dword_898B30=dword_898B34; return it.
pub fn sub_52f9a0(dst: &mut u32, src: u32) -> u32 {
    *dst = src;
    src
}
/// `sub_534570`: if dword_8ADA88!=0 clear it.
pub fn sub_534570(g: &mut u32) {
    if *g != 0 {
        *g = 0;
    }
}
/// `sub_53B000`: if result<=2 store result in *cell; return result.
pub fn sub_53b000(result: u32, cell: &mut u32) -> u32 {
    if result <= 2 {
        *cell = result;
    }
    result
}
/// `sub_53BE20`: *a1 == *(a2+4).
pub fn sub_53be20(value: u32, field4: u32) -> bool {
    value == field4
}
/// `sub_53CA50`: copy 104 bytes from a1 to a2+4; return 104.
pub fn sub_53ca50(dst: &mut [u8; 104], src: &[u8; 104]) -> i32 {
    dst.copy_from_slice(src);
    104
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggle_or_store_getters_and_equal_predicates_match_decompile() {
        let mut g = 0u32;
        sub_4d0010(&mut g, 1, 0);
        assert_eq!(g, 0);
        sub_4d0010(&mut g, 0, 0);
        assert_eq!(g, 1);
        sub_4d0010(&mut g, 0, 1);
        assert_eq!(g, 1);
        let mut or = 0x10u32;
        assert_eq!(sub_4ec6f0(&mut or, 0x05), 0x05);
        assert_eq!(or, 0x15);
        let mut s = 0u32;
        assert_eq!(sub_4ecfd0(0xAA, &mut s), 0xAA);
        assert_eq!(s, 0xAA);
        assert_eq!(sub_4ed0c0(0xBB, &mut s), 0xBB);
        assert_eq!(s, 0xBB);
        assert_eq!(sub_4f2490(0x1234_5678), 0x1234_5678);
        assert!(sub_505320(0) && !sub_505320(1));
        assert!(sub_505340(1) && !sub_505340(2));
        assert!(sub_505360(2) && !sub_505360(1));
        assert!(sub_505380(4) && !sub_505380(5));
        assert!(sub_5053a0(5) && !sub_5053a0(6));
        assert!(sub_5053c0(6) && !sub_5053c0(7));
        assert!(sub_5053e0(7) && !sub_5053e0(6));
        assert_eq!(sub_505460(), 0);
        assert_eq!(sub_506380(), 0);
        assert_eq!(sub_506450(), 0);
        assert_eq!(sub_513ae0(), 0);
        assert_eq!(sub_513af0(), 0);
        assert_eq!(sub_516330(), 0);
        assert_eq!(sub_52ec10(), 0);
        assert_eq!(sub_505fa0(9), 9);
        assert!(sub_5060a0(0));
        assert!(!sub_5060a0(1));
        assert_eq!(sub_517490(9), 9);
        assert_eq!(sub_517670(10), 10);
        assert_eq!(sub_5121a0(), 1);
        assert!(sub_514bf0(5, 5));
        assert!(!sub_514bf0(5, 6));
        assert!(sub_515de0("abc", "abc"));
        assert!(!sub_515de0("abc", "abd"));
        assert!(sub_515e10(7, 7));
        assert!(!sub_515e10(7, 8));
        assert!(sub_52a990(0));
        assert!(!sub_52a990(1));
        assert_eq!(sub_52b0a0(11), 11);
        assert_eq!(sub_52b0c0(12), 12);
        assert_eq!(sub_52d420(1, 2, 3), 12 * 2 + 296 + 368 + 48);
        assert!(sub_53be20(4, 4) && !sub_53be20(4, 5));
    }

    #[test]
    fn clears_copies_threshold_and_offsets_match_decompile() {
        let (mut a, mut b, mut c) = (1u32, 2u32, 3u32);
        sub_5057a0(&mut a, &mut b, &mut c);
        assert_eq!((a, b, c), (u32::MAX, u32::MAX, u32::MAX));
        let mut g = 0u32;
        assert_eq!(sub_508b80(&mut g, 0x1234), 0x1234);
        assert_eq!(g, 0x1234);
        let mut dst = 0u32;
        assert_eq!(sub_510a00(&mut dst, 0x99), 0x99);
        assert_eq!(dst, 0x99);
        let (mut x, mut y) = (1u32, 2u32);
        sub_510b00(&mut x, &mut y);
        assert_eq!((x, y), (0, 0));
        let (mut bec, mut a0) = (2u32, 2u32);
        sub_511730(&mut bec, &mut a0);
        assert_eq!((bec, a0), (0, 0));
        let (mut bec, mut a0) = (1u32, 2u32);
        sub_511730(&mut bec, &mut a0);
        assert_eq!((bec, a0), (1, 0));
        let mut table = [1u32, 5, 2];
        assert_eq!(sub_512980(4, &mut table, 1), 4);
        assert_eq!(table[1], 5);
        assert_eq!(sub_512980(9, &mut table, 1), 9);
        assert_eq!(table[1], 9);
        assert!(!sub_5191e0(1, 0, 0)); // 0 % 32 == 0
        assert!(sub_5191e0(1, 1, 0)); // 1 % 32 != 0
        assert!(sub_5191e0(4, 7, 0)); // 7 % 8 != 0
        assert!(!sub_5191e0(4, 8, 0)); // 8 % 8 == 0
        assert!(sub_5191e0(2, 0, 62)); // (0+31)%16=15 != 0
        let mut z = 7u32;
        sub_5251b0(&mut z);
        assert_eq!(z, 0);
        let mut d = 0u32;
        assert_eq!(sub_52f9a0(&mut d, 0x77), 0x77);
        assert_eq!(d, 0x77);
        let mut c = 5u32;
        sub_534570(&mut c);
        assert_eq!(c, 0);
        let mut cell = 9u32;
        assert_eq!(sub_53b000(2, &mut cell), 2);
        assert_eq!(cell, 2);
        assert_eq!(sub_53b000(3, &mut cell), 3);
        assert_eq!(cell, 2);
        let src = [0x5Au8; 104];
        let mut dst = [0u8; 104];
        assert_eq!(sub_53ca50(&mut dst, &src), 104);
        assert!(dst.iter().all(|&b| b == 0x5A));
        sub_52ec20();
    }
}
