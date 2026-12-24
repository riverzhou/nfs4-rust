//! Tenth bulk batch of stubs/layout helpers/predicates (0x476..0x487).

// Constant-zero returns.
pub fn sub_4762b0() -> i32 {
    0
}
pub fn sub_4762d0() -> i32 {
    0
}
pub fn sub_476370() -> i32 {
    0
}
pub fn sub_476390() -> i32 {
    0
}
pub fn sub_4763c0() -> i32 {
    0
}
pub fn sub_476400() -> i32 {
    0
}
pub fn sub_476420() -> i32 {
    0
}
pub fn sub_47d5b0() -> i32 {
    0
}
pub fn sub_47d6b0() -> i32 {
    0
}
pub fn sub_47d6d0() -> i32 {
    0
}
pub fn sub_47d6e0() -> i32 {
    0
}
pub fn sub_47da00() -> i32 {
    0
}
pub fn sub_47db60() -> i32 {
    0
}
pub fn sub_4864e0() -> i32 {
    0
}
pub fn sub_4879c0() -> i32 {
    0
}

// Empty functions.
pub fn sub_4762f0() {}
pub fn sub_476310() {}
pub fn sub_476330() {}
pub fn sub_476350() {}
pub fn sub_4795e0() {}
pub fn sub_47bf80() {}
pub fn sub_47c1e0() {}

/// `sub_476EA0`: compare bytes at +2 -> -1 / 0 / 1.
pub fn sub_476ea0(a: u8, b: u8) -> i32 {
    if a >= b {
        i32::from(a != b)
    } else {
        -1
    }
}

/// `sub_478DB0`: a1<224 -> toupper(a1); else a1-32.
pub fn sub_478db0(a1: i32) -> i32 {
    if a1 < 224 {
        (a1 as u8 as char).to_ascii_uppercase() as i32
    } else {
        a1 - 32
    }
}

/// `sub_479580`: copy fields 6/7 to 20/19, 22=19*g, 21=423 or 273.
pub fn sub_479580(a1: &mut [u32; 23], g5b37e8: u32, d7c4bec: u32) -> i32 {
    a1[20] = a1[6];
    a1[19] = a1[7];
    a1[22] = g5b37e8.wrapping_mul(19);
    a1[21] = if d7c4bec == 1 { 423 } else { 273 };
    0
}

/// `sub_47BF30`: copy fields 6/7 to 20/19, 45/44 to 22/21.
pub fn sub_47bf30(a1: &mut [u32; 46]) -> i32 {
    a1[20] = a1[6];
    a1[19] = a1[7];
    a1[22] = a1[45];
    a1[21] = a1[44];
    0
}

/// `sub_47C1F0`: dword_5B3850 = &dword_82651C.
pub fn sub_47c1f0(g: &mut u32) {
    *g = 0x0082_651C;
}

/// `sub_47D8E0`: clear dword_7C4D40/7C4BF4; return 3.
pub fn sub_47d8e0(a: &mut u32, b: &mut u32) -> i32 {
    *a = 0;
    *b = 0;
    3
}

/// `sub_4820C0`: dword_726C18=result; return result (0 stays 0).
pub fn sub_4820c0(result: u32, g: &mut u32) -> u32 {
    *g = result;
    result
}

/// `sub_4820E0` / `sub_484600`: return byte_726D18.
pub fn sub_4820e0(byte: u8) -> u8 {
    byte
}
pub fn sub_484600(byte: u8) -> u8 {
    byte
}

/// `sub_483210`: triangular alpha ramp with dword_726EA8.
pub fn sub_483210(a1: u32, d726ea8: u32) -> u32 {
    let v2 = if d726ea8 < 256 {
        d726ea8
    } else {
        511 - d726ea8
    };
    ((a1.wrapping_mul(v2) / 255) << 24).wrapping_add(0x00FF_FFFF)
}

/// `sub_486E90`: if dword_729284==0 set byte result+89=1.
pub fn sub_486e90(d729284: u32, byte89: &mut u8) {
    if d729284 == 0 {
        *byte89 = 1;
    }
}

/// `sub_487030`: field44=&dword_5B7654, return 0.
pub fn sub_487030(field44: &mut u32) -> i32 {
    *field44 = 0x005B_7654;
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stubs_and_tenth_zero_batch_match_decompile() {
        assert_eq!(sub_4762b0(), 0);
        assert_eq!(sub_4762d0(), 0);
        assert_eq!(sub_476370(), 0);
        assert_eq!(sub_476390(), 0);
        assert_eq!(sub_4763c0(), 0);
        assert_eq!(sub_476400(), 0);
        assert_eq!(sub_476420(), 0);
        assert_eq!(sub_47d5b0(), 0);
        assert_eq!(sub_47d6b0(), 0);
        assert_eq!(sub_47d6d0(), 0);
        assert_eq!(sub_47d6e0(), 0);
        assert_eq!(sub_47da00(), 0);
        assert_eq!(sub_47db60(), 0);
        assert_eq!(sub_4864e0(), 0);
        assert_eq!(sub_4879c0(), 0);
        sub_4762f0();
        sub_476310();
        sub_476330();
        sub_476350();
        sub_4795e0();
        sub_47bf80();
        sub_47c1e0();
    }

    #[test]
    fn byte_compare_case_layout_fixups_and_alpha_match_decompile() {
        assert_eq!(sub_476ea0(2, 3), -1);
        assert_eq!(sub_476ea0(3, 3), 0);
        assert_eq!(sub_476ea0(4, 3), 1);
        assert_eq!(sub_478db0(97), 65);
        assert_eq!(sub_478db0(224), 192);
        let mut a = [0u32; 23];
        a[6] = 5;
        a[7] = 6;
        assert_eq!(sub_479580(&mut a, 10, 1), 0);
        assert_eq!((a[20], a[19], a[22], a[21]), (5, 6, 190, 423));
        assert_eq!(sub_479580(&mut a, 10, 0), 0);
        assert_eq!(a[21], 273);
        let mut a46 = [0u32; 46];
        a46[6] = 8;
        a46[7] = 9;
        a46[44] = 10;
        a46[45] = 11;
        assert_eq!(sub_47bf30(&mut a46), 0);
        assert_eq!((a46[20], a46[19], a46[22], a46[21]), (8, 9, 11, 10));
        let mut g = 0u32;
        sub_47c1f0(&mut g);
        assert_eq!(g, 0x0082_651C);
        let (mut x, mut y) = (1u32, 2u32);
        assert_eq!(sub_47d8e0(&mut x, &mut y), 3);
        assert_eq!((x, y), (0, 0));
        assert_eq!(sub_4820c0(0, &mut g), 0);
        assert_eq!(g, 0);
        assert_eq!(sub_4820c0(7, &mut g), 7);
        assert_eq!(g, 7);
        assert_eq!(sub_4820e0(0x5A), 0x5A);
        assert_eq!(sub_484600(0x5B), 0x5B);
        assert_eq!(sub_483210(255, 255), 0xFFFF_FFFF);
        assert_eq!(sub_483210(255, 300), 0xD3FF_FFFF);
        let mut b = 0u8;
        sub_486e90(1, &mut b);
        assert_eq!(b, 0);
        sub_486e90(0, &mut b);
        assert_eq!(b, 1);
        let mut f = 0u32;
        assert_eq!(sub_487030(&mut f), 0);
        assert_eq!(f, 0x005B_7654);
    }
}
