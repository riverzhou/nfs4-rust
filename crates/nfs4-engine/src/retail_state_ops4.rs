//! Fourth batch of small retail predicates/stubs/getters (0x534..0x55AF).

// Nullsub stubs.
pub fn nullsub_1() {}
pub fn nullsub_2() {}
pub fn nullsub_12() {}
pub fn nullsub_13() {}
pub fn nullsub_14() {}
pub fn sub_53de20() {}
pub fn sub_53de40() {}
pub fn sub_541900() {}
pub fn sub_541d10() {}
pub fn sub_5450c7() {}

// Constant returns.
pub fn sub_5450a6() -> i32 {
    1
}
pub fn sub_5490e0() -> i32 {
    0
}
pub fn sub_54ab60() -> i32 {
    0
}
pub fn sub_54dcd4() -> i32 {
    0
}
pub fn sub_54e210() -> i32 {
    0
}
pub fn sub_54e880() -> i32 {
    1_112_363_332
}
pub fn sub_553c30() -> i32 {
    0
}
pub fn sub_557310() -> i32 {
    0
}
pub fn sub_5590e0() -> i32 {
    0
}
pub fn sub_5592f0() -> i32 {
    0
}

/// `sub_548950`: ++dword_5C3A8C.
pub fn sub_548950(g: &mut u32) {
    *g = g.wrapping_add(1);
}
/// `sub_5490E4`: set high 16 bits of dword_9E6D70, keep low 16; return 0.
pub fn sub_5490e4(g: &mut u32, a1: u16) -> i32 {
    *g = (*g & 0xFFFF) | (u32::from(a1) << 16);
    0
}
/// `sub_5495FF`: !a1.
pub fn sub_5495ff(a1: u32) -> bool {
    a1 == 0
}
/// `sub_5499B0`: set low byte of dword_9EF372; return 0.
pub fn sub_5499b0(g: &mut u32, a1: u8) -> i32 {
    *g = (*g & 0xFFFF_FF00) | u32::from(a1);
    0
}
/// `sub_54C344`: return dword field+8.
pub fn sub_54c344(field8: u32) -> u32 {
    field8
}
/// `sub_54DAB0`: return *(i32*)a1 - *(i32*)a2.
pub fn sub_54dab0(a1: u32, a2: u32) -> i32 {
    (a1 as i32).wrapping_sub(a2 as i32)
}
/// `sub_54DCB0`: dword_5C4348=result; return result.
pub fn sub_54dcb0(result: u32, global: &mut u32) -> u32 {
    *global = result;
    result
}
/// `sub_552000`: off_5C4454=result; return result.
pub fn sub_552000(result: u32, global: &mut u32) -> u32 {
    *global = result;
    result
}
/// `sub_552130`: return dword_9E6D54.
pub fn sub_552130(value: u32) -> u32 {
    value
}
/// `sub_552980`: field80=a3, field76=a2.
pub fn sub_552980(field76: &mut u32, field80: &mut u32, a2: u32, a3: u32) {
    *field80 = a3;
    *field76 = a2;
}
/// `sub_553930`: 5C4468=1,5C446C=0. `sub_553950`: 5C4468=0.
pub fn sub_553930(g68: &mut u32, g6c: &mut u32) {
    *g68 = 1;
    *g6c = 0;
}
pub fn sub_553950(g68: &mut u32) {
    *g68 = 0;
}
/// getters.
pub fn sub_553a70(value: u32) -> u32 {
    value
}
pub fn sub_553aa0(value: u32) -> u32 {
    value
}
/// `sub_553A80`: 5C70A8=a2, 5C70A4=result, return result.
pub fn sub_553a80(result: u32, a2: u32, ga4: &mut u32, ga8: &mut u32) -> u32 {
    *ga8 = a2;
    *ga4 = result;
    result
}
/// `sub_555140`: dword_5C451C=a1; return 1.
pub fn sub_555140(g: &mut u32, a1: u32) -> i32 {
    *g = a1;
    1
}
/// `sub_557C00`: return field+56.
pub fn sub_557c00(field56: u32) -> u32 {
    field56
}
/// `sub_557C50`: byte field+60=0; return 1.
pub fn sub_557c50(field60: &mut u8) -> i32 {
    *field60 = 0;
    1
}
/// `sub_557D50`: memcmp(a1+4,a2+4,8)==0.
pub fn sub_557d50(a: &[u8; 8], b: &[u8; 8]) -> bool {
    a == b
}
/// `sub_559570`: return *(u32*)a1.
pub fn sub_559570(value: u32) -> u32 {
    value
}
/// `sub_5596D0`: memcmp(a1,a2,16)==0.
pub fn sub_5596d0(a: &[u8; 16], b: &[u8; 16]) -> bool {
    a == b
}
/// `sub_559740`: field68=a2; return 1.
pub fn sub_559740(field68: &mut u32, a2: u32) -> i32 {
    *field68 = a2;
    1
}
/// `sub_55A4F4`: byte_9E6CB4 |= 2.
pub fn sub_55a4f4(byte: &mut u8) {
    *byte |= 2;
}
/// `sub_55AF80`: ++dword_5C596C.
pub fn sub_55af80(g: &mut u32) {
    *g = g.wrapping_add(1);
}
/// `sub_55AF90`: dword_9EDA8C != 0 || dword_5C5970 != 0.
pub fn sub_55af90(d8c: u32, d70: u32) -> bool {
    d8c != 0 || d70 != 0
}
/// `sub_55AFB0`: return (u8)byte_9EDAB3.
pub fn sub_55afb0(byte: u8) -> u8 {
    byte
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stubs_constant_returns_and_predicates_match_decompile() {
        nullsub_1();
        nullsub_2();
        nullsub_12();
        nullsub_13();
        nullsub_14();
        sub_53de20();
        sub_53de40();
        sub_541900();
        sub_541d10();
        sub_5450c7();
        assert_eq!(sub_5450a6(), 1);
        assert_eq!(sub_5490e0(), 0);
        assert_eq!(sub_54ab60(), 0);
        assert_eq!(sub_54dcd4(), 0);
        assert_eq!(sub_54e210(), 0);
        assert_eq!(sub_54e880(), 1_112_363_332);
        assert_eq!(sub_553c30(), 0);
        assert_eq!(sub_557310(), 0);
        assert_eq!(sub_5590e0(), 0);
        assert_eq!(sub_5592f0(), 0);
        assert!(sub_5495ff(0));
        assert!(!sub_5495ff(1));
        assert!(sub_55af90(1, 0));
        assert!(sub_55af90(0, 1));
        assert!(!sub_55af90(0, 0));
        assert_eq!(sub_55afb0(0x34), 0x34);
        assert_eq!(sub_54dab0(5, 7), -2);
        assert_eq!(sub_54dab0(7, 5), 2);
        assert_eq!(sub_54c344(0x1234_5678), 0x1234_5678);
        assert_eq!(sub_552130(0x55), 0x55);
        assert_eq!(sub_553a70(0x66), 0x66);
        assert_eq!(sub_553aa0(0x77), 0x77);
        assert_eq!(sub_557c00(0x88), 0x88);
        assert_eq!(sub_559570(0x99), 0x99);
    }

    #[test]
    fn field_gates_copies_masks_and_byte_helpers_match_decompile() {
        let mut g = 0xFFFF_FFFEu32;
        sub_5490e4(&mut g, 0x1234);
        assert_eq!(g, 0x1234_FFFE);
        let mut g = 0x1234_5678u32;
        sub_5499b0(&mut g, 0xAB);
        assert_eq!(g, 0x1234_56AB);
        let mut g = 0u32;
        assert_eq!(sub_54dcb0(0xAA, &mut g), 0xAA);
        assert_eq!(g, 0xAA);
        assert_eq!(sub_552000(0xBB, &mut g), 0xBB);
        assert_eq!(g, 0xBB);
        let (mut f76, mut f80) = (0u32, 0u32);
        sub_552980(&mut f76, &mut f80, 7, 9);
        assert_eq!((f76, f80), (7, 9));
        let (mut a, mut b) = (0u32, 9u32);
        sub_553930(&mut a, &mut b);
        assert_eq!((a, b), (1, 0));
        sub_553950(&mut a);
        assert_eq!(a, 0);
        let (mut a4, mut a8) = (0u32, 0u32);
        assert_eq!(sub_553a80(3, 4, &mut a4, &mut a8), 3);
        assert_eq!((a4, a8), (3, 4));
        assert_eq!(sub_555140(&mut g, 0x55), 1);
        assert_eq!(g, 0x55);
        let mut byte = 0xFFu8;
        assert_eq!(sub_557c50(&mut byte), 1);
        assert_eq!(byte, 0);
        let x = [1u8; 8];
        let mut y = [1u8; 8];
        assert!(sub_557d50(&x, &y));
        y[7] = 2;
        assert!(!sub_557d50(&x, &y));
        let a = [3u8; 16];
        let mut b = [3u8; 16];
        assert!(sub_5596d0(&a, &b));
        b[15] = 4;
        assert!(!sub_5596d0(&a, &b));
        let mut f68 = 0u32;
        assert_eq!(sub_559740(&mut f68, 0x1234), 1);
        assert_eq!(f68, 0x1234);
        let mut byte = 0u8;
        sub_55a4f4(&mut byte);
        assert_eq!(byte, 2);
        let mut n = 0xFFFF_FFFFu32;
        sub_55af80(&mut n);
        assert_eq!(n, 0);
        let mut m = 0u32;
        sub_548950(&mut m);
        assert_eq!(m, 1);
    }
}
