//! Hundred-and-thirty-second small batch: gated random timer refresh.

/// `sub_4495E0`: if float field128 (promoted to f64) <= dbl_593155 (-0.9) and
/// word420==0: field2332=998803593, field2336=r1%12+24; if r2%256>128 toggle
/// byte2335^=0x80; field2340=998803593, field2344=r3%12+24; if r4%256>128
/// toggle byte2343^=0x80. Random outputs supplied by caller.
#[allow(clippy::too_many_arguments)]
pub fn sub_4495e0(
    field128: f32,
    word420: u16,
    r1: i32,
    r2: i32,
    r3: i32,
    r4: i32,
    field2332: &mut u32,
    field2336: &mut i32,
    byte2335: &mut u8,
    field2340: &mut u32,
    field2344: &mut i32,
    byte2343: &mut u8,
) {
    if f64::from(field128) <= f64::from_bits(0xBFEC_CCCC_CCCC_CCCD) && word420 == 0 {
        *field2332 = 998_803_593;
        *field2336 = r1 % 12 + 24;
        if r2 % 256 > 128 {
            *byte2335 ^= 0x80;
        }
        *field2340 = 998_803_593;
        *field2344 = r3 % 12 + 24;
        if r4 % 256 > 128 {
            *byte2343 ^= 0x80;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gated_random_timer_refresh_matches_decompile() {
        let (mut f32v, mut f36, mut b35, mut f40, mut f44, mut b43) =
            (0u32, 0i32, 0u8, 0u32, 0i32, 0x80u8);
        sub_4495e0(
            -1.0, 0, 25, 129, 37, 128, &mut f32v, &mut f36, &mut b35, &mut f40, &mut f44, &mut b43,
        );
        assert_eq!((f32v, f36, b35), (998_803_593, 25, 0x80));
        assert_eq!((f40, f44, b43), (998_803_593, 25, 0x80));
        let (mut f32v, mut f36, mut b35, mut f40, mut f44, mut b43) =
            (9u32, 9i32, 9u8, 9u32, 9i32, 9u8);
        sub_4495e0(
            0.0, 0, 25, 129, 37, 200, &mut f32v, &mut f36, &mut b35, &mut f40, &mut f44, &mut b43,
        );
        assert_eq!((f32v, f36, b35, f40, f44, b43), (9, 9, 9, 9, 9, 9));
        sub_4495e0(
            -1.0, 1, 25, 129, 37, 200, &mut f32v, &mut f36, &mut b35, &mut f40, &mut f44, &mut b43,
        );
        assert_eq!((f32v, f36, b35, f40, f44, b43), (9, 9, 9, 9, 9, 9));
    }
}
