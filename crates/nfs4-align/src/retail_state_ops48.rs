//! Forty-eighth small batch: period result variants, channel scalers and adds.

/// `sub_570750`: result=base+a1; store and return.
pub fn sub_570750(a1: u32, base: u32, store: &mut u32) -> u32 {
    let result = base.wrapping_add(a1);
    *store = result;
    result
}
/// `sub_570790`: popcount loop.
pub fn sub_570790(a1: u32) -> i32 {
    a1.count_ones() as i32
}
/// `sub_571B00`: if pointer present copy 0x34 bytes from src to dst and return1;
/// else return0.
pub fn sub_571b00(present: bool, src: &[u8; 52], dst: &mut [u8]) -> i32 {
    if !present {
        return 0;
    }
    dst[..52].copy_from_slice(src);
    1
}
/// `sub_577970`: 6-bit→8-bit channel expansion `(255*b+32)/63` per triple.
pub fn sub_577970(a1: usize, src: &[u8], dst: &mut [u8]) -> u8 {
    let mut last = 0u8;
    for i in 0..a1 {
        for k in 0..3 {
            last = ((255 * u32::from(src[3 * i + k]) + 32) / 63) as u8;
            dst[3 * i + k] = last;
        }
    }
    last
}
/// `sub_577A70`: 8-bit→6-bit channel quantize `(63*b+128)/255` per triple.
pub fn sub_577a70(a1: usize, src: &[u8], dst: &mut [u8]) -> u8 {
    let mut last = 0u8;
    for i in 0..a1 {
        for k in 0..3 {
            last = ((63 * u32::from(src[3 * i + k]) + 128) / 255) as u8;
            dst[3 * i + k] = last;
        }
    }
    last
}
/// `sub_577B30`: 4-byte BGRA→RGB6 quantize in reversed channel order.
pub fn sub_577b30(a1: usize, src: &[u8], dst: &mut [u8]) -> u8 {
    let mut last = 0u8;
    for i in 0..a1 {
        dst[3 * i] = ((63 * u32::from(src[4 * i + 2]) + 128) / 255) as u8;
        dst[3 * i + 1] = ((63 * u32::from(src[4 * i + 1]) + 128) / 255) as u8;
        last = ((63 * u32::from(src[4 * i]) + 128) / 255) as u8;
        dst[3 * i + 2] = last;
    }
    last
}
fn period_result(x: u32, y: u32, a2: i32, flag: u8, hi_byte: u8) -> u32 {
    let mut v2 = (x.wrapping_add(y.wrapping_mul(a2.wrapping_sub(1) as u32)) >> 16).wrapping_add(1);
    if flag == 0 {
        v2 = (x.wrapping_add(y.wrapping_mul(a2.wrapping_sub(1) as u32)) >> 16).wrapping_add(2);
    }
    v2.wrapping_sub((hi_byte as i8) as i32 as u32)
}
pub fn sub_57a200(x: u32, y: u32, a2: i32, flag15: u8, hi11: u8) -> u32 {
    period_result(x, y, a2, flag15, hi11)
}
pub fn sub_57a550(x: u32, y: u32, a2: i32, flag17: u8, hi13: u8) -> u32 {
    period_result(x, y, a2, flag17, hi13)
}
pub fn sub_57a940(x: u32, y: u32, a2: i32, flag17: u8, hi13: u8) -> u32 {
    period_result(x, y, a2, flag17, hi13)
}
pub fn sub_57acc0(x: u32, y: u32, a2: i32, flag21: u8, hi17: u8) -> u32 {
    period_result(x, y, a2, flag21, hi17)
}
pub fn sub_57b9a0(x: u32, y: u32, a2: i32, flag29: u8, hi25: u8) -> u32 {
    period_result(x, y, a2, flag29, hi25)
}
pub fn sub_57bdd0(x: u32, y: u32, a2: i32, flag21: u8, hi17: u8) -> u32 {
    period_result(x, y, a2, flag21, hi17)
}
fn scaled_budget(x: u32, y: u32, a2: i32, sub: u32) -> u32 {
    let yi = y as i32;
    if yi < 0x10000 {
        ((x.wrapping_add((a2.wrapping_sub(1) as u32).wrapping_mul(y))) >> 16)
            .wrapping_add(1)
            .wrapping_sub(sub)
    } else if yi > 0x10000 {
        ((x.wrapping_add((a2 as u32).wrapping_mul(y))) >> 16).wrapping_sub(sub)
    } else {
        a2 as u32
    }
}
/// `sub_57B6D5`: piecewise budget using a1[3] subtraction.
pub fn sub_57b6d5(x: u32, y: u32, a2: i32, sub: u32) -> u32 {
    scaled_budget(x, y, a2, sub)
}
/// `sub_57B825`: same piecewise budget using a1[4] subtraction.
pub fn sub_57b825(x: u32, y: u32, a2: i32, sub: u32) -> u32 {
    scaled_budget(x, y, a2, sub)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_popcount_copy_and_period_results_match_decompile() {
        let mut g = 0u32;
        assert_eq!(sub_570750(5, 100, &mut g), 105);
        assert_eq!(g, 105);
        assert_eq!(sub_570790(0), 0);
        assert_eq!(sub_570790(0xF0F0), 8);
        let src = [0x5Au8; 52];
        let mut dst = [0u8; 60];
        assert_eq!(sub_571b00(true, &src, &mut dst), 1);
        assert!(dst[..52].iter().all(|&b| b == 0x5A));
        assert_eq!(sub_571b00(false, &src, &mut dst), 0);
        assert_eq!(sub_57a200(0, 0x10000, 2, 1, 0), 2);
        assert_eq!(sub_57a200(0, 0x10000, 2, 0, 0), 3);
        assert_eq!(sub_57a200(0, 0x10000, 2, 1, 0xFE), 4);
        assert_eq!(sub_57a550(0, 0x10000, 2, 1, 0), 2);
        assert_eq!(sub_57a940(0, 0x10000, 2, 1, 0), 2);
        assert_eq!(sub_57acc0(0, 0x10000, 2, 1, 0), 2);
        assert_eq!(sub_57b9a0(0, 0x10000, 2, 1, 0), 2);
        assert_eq!(sub_57bdd0(0, 0x10000, 2, 1, 0), 2);
        assert_eq!(sub_57b6d5(0, 0x10000, 2, 0), 2);
        assert_eq!(sub_57b6d5(0, 0x8000, 2, 0), 1);
        assert_eq!(sub_57b6d5(0, 0x20000, 2, 1), 3);
        assert_eq!(sub_57b825(0, 0x20000, 2, 1), 3);
        assert_eq!(sub_57b825(0, 0x8000, 2, 0), 1);
    }

    #[test]
    fn channel_scalers_match_decompile() {
        let src = [0u8, 63, 32, 63, 63, 63];
        let mut out = [0u8; 6];
        assert_eq!(sub_577970(2, &src, &mut out), 255);
        assert_eq!(out, [0, 255, 130, 255, 255, 255]);
        let src = [0u8, 255, 128];
        let mut out = [0u8; 3];
        assert_eq!(sub_577a70(1, &src, &mut out), 32); // 63*128+128=8192/255=32
        assert_eq!(out, [0, 63, 32]);
        let src = [10u8, 20, 30, 40];
        let mut out = [0u8; 3];
        assert_eq!(sub_577b30(1, &src, &mut out), 2); // 63*10+128=758/255=2
        assert_eq!(out, [7, 5, 2]);
    }
}
