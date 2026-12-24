//! Ninth bulk batch: remaining tiny stubs/getters/state ops (0x487..0x4B30).

// Pointer-installer helpers returning 0.
pub fn sub_4879e0(field44: &mut u32) -> i32 {
    *field44 = 0x005B_781C;
    0
}
pub fn sub_487b00(field44: &mut u32) -> i32 {
    *field44 = 0x005B_788C;
    0
}
pub fn sub_48b650(field44: &mut u32) -> i32 {
    *field44 = 0x005B_7B2C;
    0
}
pub fn sub_48e290(field44: &mut u32) -> i32 {
    *field44 = 0x005B_7E74;
    0
}
pub fn sub_48fa00(field44: &mut u32) -> i32 {
    *field44 = 0x005B_8008;
    0
}

// Constant-zero returns.
pub fn sub_487c30() -> i32 {
    0
}
pub fn sub_48b050() -> i32 {
    0
}
pub fn sub_48b630() -> i32 {
    0
}
pub fn sub_48b680() -> i32 {
    0
}
pub fn sub_48b700() -> i32 {
    0
}
pub fn sub_48fdf0() -> i32 {
    0
}
pub fn sub_4aabf0() -> i32 {
    0
}
pub fn sub_4af780() -> i32 {
    0
}

// Empty functions.
pub fn sub_4aac20() {}
pub fn sub_4aac40() {}
pub fn sub_4ab260() {}
pub fn sub_4ab470() {}
pub fn sub_4ad3c0() {}
pub fn sub_4ae760() {}
pub fn sub_4af190() {}
pub fn sub_4af2f0() {}
pub fn sub_4af3d0() {}

/// `sub_48AE90`: copy four fields inside a 46-dword object and return a2.
pub fn sub_48ae90(a1: &mut [u32; 46], a2: u32) -> u32 {
    a1[20] = a1[6];
    a1[19] = a1[7];
    a1[21] = a1[44];
    a1[22] = a1[45];
    a2
}
/// `sub_48B1C0`: byte field+11 ^= 0x40; return 0.
pub fn sub_48b1c0(byte11: &mut u8) -> i32 {
    *byte11 ^= 0x40;
    0
}
/// `sub_48B1F0`: byte field+11 ^= 1; return 0.
pub fn sub_48b1f0(byte11: &mut u8) -> i32 {
    *byte11 ^= 1;
    0
}
/// `sub_48B2C0`: field180 = (field180+1)%3; return 0.
pub fn sub_48b2c0(field180: &mut u32) -> i32 {
    *field180 = field180.wrapping_add(1) % 3;
    0
}
/// `sub_4966E0` / `sub_496720`: clamp f32 to 0..1 and store.
pub fn sub_4966e0(field88: &mut f32, a2: f32) -> i32 {
    *field88 = a2.clamp(0.0, 1.0);
    1
}
pub fn sub_496720(field92: &mut f32, a2: f32) -> i32 {
    *field92 = a2.clamp(0.0, 1.0);
    1
}
/// `sub_4967A0`: a1[20]=a2, a1[19]=a4, a1[21]=a3, a1[22]=a5; return a5.
pub fn sub_4967a0(a1: &mut [u32; 23], a2: u32, a3: u32, a4: u32, a5: u32) -> u32 {
    a1[20] = a2;
    a1[19] = a4;
    a1[21] = a3;
    a1[22] = a5;
    a5
}
/// `sub_49A5D0`: dword_72B3E4 != 0.
pub fn sub_49a5d0(d72b3e4: u32) -> bool {
    d72b3e4 != 0
}
/// `sub_49A680`: recompute 72B3E8/72B3EC from a1,a2,g3E4; return 532*a1.
pub fn sub_49a680(a1: u32, a2: u32, g3e4: u32, g3e8: &mut u32, g3ec: &mut u32) -> u32 {
    let base = a1.wrapping_mul(532);
    *g3e8 = a1
        .wrapping_mul(8044)
        .wrapping_add(152_836u32.wrapping_mul(a2 % 3))
        .wrapping_add(g3e4)
        .wrapping_add(10112);
    *g3ec = base.wrapping_add(g3e4).wrapping_add(4);
    base
}
/// `sub_49ADD0`: clear *72B3E8 and *72B3EC.
pub fn sub_49add0(g3e8: &mut u32, g3ec: &mut u32) {
    *g3e8 = 0;
    *g3ec = 0;
}
/// `sub_49DD70`: conditionally store result and return it.
pub fn sub_49dd70(d729284: u32, result: u32, g5c09a4: &mut u32, g72b5c0: &mut u32) -> u32 {
    if d729284 != 0 {
        *g5c09a4 = result;
    } else {
        *g72b5c0 = result;
    }
    result
}
/// `sub_4AB610`: dword_7419F4=255.
pub fn sub_4ab610(value: &mut u32) {
    *value = 255;
}
/// `sub_4AB620`: triangular alpha ramp formula.
pub fn sub_4ab620(a1: u32, d7419f4: u32) -> u32 {
    let v2 = if d7419f4 < 256 {
        d7419f4
    } else {
        511 - d7419f4
    };
    ((a1.wrapping_mul(v2) / 255) << 24).wrapping_add(0x00FF_FFFF)
}
/// `sub_4ACA30`: dword_7419F0!=0 ? 7 : 0.
pub fn sub_4aca30(d7419f0: u32) -> i32 {
    if d7419f0 != 0 {
        7
    } else {
        0
    }
}
/// `sub_4B1980`: float global = a1+1.0.
pub fn sub_4b1980(g: &mut f32, a1: f32) {
    *g = a1 + 1.0;
}
/// `sub_4B2600`: copy layout fields with 320x192 constants; return 0.
pub fn sub_4b2600(a1: &mut [u32; 23]) -> i32 {
    a1[20] = a1[6];
    a1[19] = a1[7];
    a1[21] = 320;
    a1[22] = 192;
    0
}
/// `sub_4B2FA0`: copy fields; a1[21]=a1[44]; a1[22]=(g+5)*a1[45].
pub fn sub_4b2fa0(a1: &mut [u32; 46], d741a58: u32) -> i32 {
    a1[20] = a1[6];
    a1[19] = a1[7];
    a1[21] = a1[44];
    a1[22] = d741a58.wrapping_add(5).wrapping_mul(a1[45]);
    0
}
/// `sub_4B3040`: zero [46..47], default [45]=3, [44]=280 if zero.
pub fn sub_4b3040(result: &mut [u32; 48]) {
    result[46] = 0;
    result[47] = 0;
    if result[45] == 0 {
        result[45] = 3;
    }
    if result[44] == 0 {
        result[44] = 280;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pointers_zeroes_empty_and_bit_toggle_batch_match_decompile() {
        let mut f = 0u32;
        assert_eq!(sub_4879e0(&mut f), 0);
        assert_eq!(f, 0x005B_781C);
        assert_eq!(sub_487b00(&mut f), 0);
        assert_eq!(f, 0x005B_788C);
        assert_eq!(sub_48b650(&mut f), 0);
        assert_eq!(f, 0x005B_7B2C);
        assert_eq!(sub_48e290(&mut f), 0);
        assert_eq!(f, 0x005B_7E74);
        assert_eq!(sub_48fa00(&mut f), 0);
        assert_eq!(f, 0x005B_8008);
        assert_eq!(sub_487c30(), 0);
        assert_eq!(sub_48b050(), 0);
        assert_eq!(sub_48b630(), 0);
        assert_eq!(sub_48b680(), 0);
        assert_eq!(sub_48b700(), 0);
        assert_eq!(sub_48fdf0(), 0);
        assert_eq!(sub_4aabf0(), 0);
        assert_eq!(sub_4af780(), 0);
        sub_4aac20();
        sub_4aac40();
        sub_4ab260();
        sub_4ab470();
        sub_4ad3c0();
        sub_4ae760();
        sub_4af190();
        sub_4af2f0();
        sub_4af3d0();
        let mut b = 0u8;
        assert_eq!(sub_48b1c0(&mut b), 0);
        assert_eq!(b, 0x40);
        assert_eq!(sub_48b1f0(&mut b), 0);
        assert_eq!(b, 0x41);
        let mut n = 2u32;
        assert_eq!(sub_48b2c0(&mut n), 0);
        assert_eq!(n, 0);
        assert_eq!(sub_48b2c0(&mut n), 0);
        assert_eq!(n, 1);
    }

    #[test]
    fn copies_clamps_formulas_and_layout_defaults_match_decompile() {
        let mut a = [0u32; 46];
        a[6] = 11;
        a[7] = 22;
        a[44] = 33;
        a[45] = 44;
        assert_eq!(sub_48ae90(&mut a, 7), 7);
        assert_eq!((a[20], a[19], a[21], a[22]), (11, 22, 33, 44));
        let mut f = 9.0f32;
        assert_eq!(sub_4966e0(&mut f, 2.0), 1);
        assert_eq!(f, 1.0);
        assert_eq!(sub_4966e0(&mut f, -1.0), 1);
        assert_eq!(f, 0.0);
        assert_eq!(sub_4966e0(&mut f, 0.5), 1);
        assert_eq!(f, 0.5);
        assert_eq!(sub_496720(&mut f, 2.0), 1);
        assert_eq!(f, 1.0);
        let mut a23 = [0u32; 23];
        assert_eq!(sub_4967a0(&mut a23, 1, 2, 3, 4), 4);
        assert_eq!((a23[20], a23[19], a23[21], a23[22]), (1, 3, 2, 4));
        assert!(sub_49a5d0(1));
        assert!(!sub_49a5d0(0));
        let (mut e8, mut ec) = (0u32, 0u32);
        assert_eq!(sub_49a680(5, 4, 100, &mut e8, &mut ec), 2660);
        assert_eq!(ec, 532 * 5 + 100 + 4);
        assert_eq!(e8, 8044 * 5 + 152836 + 100 + 10112);
        sub_49add0(&mut e8, &mut ec);
        assert_eq!((e8, ec), (0, 0));
        let (mut g1, mut g2) = (0u32, 0u32);
        assert_eq!(sub_49dd70(1, 7, &mut g1, &mut g2), 7);
        assert_eq!((g1, g2), (7, 0));
        assert_eq!(sub_49dd70(0, 9, &mut g1, &mut g2), 9);
        assert_eq!((g1, g2), (7, 9));
        sub_4ab610(&mut g1);
        assert_eq!(g1, 255);
        assert_eq!(sub_4ab620(255, 255), 0xFFFF_FFFF);
        assert_eq!(sub_4ab620(255, 300), 0xD3FF_FFFF);
        assert_eq!(sub_4aca30(0), 0);
        assert_eq!(sub_4aca30(1), 7);
        let mut ff = 0.0f32;
        sub_4b1980(&mut ff, 2.5);
        assert_eq!(ff, 3.5);
        let mut a23 = [0u32; 23];
        a23[6] = 5;
        a23[7] = 6;
        assert_eq!(sub_4b2600(&mut a23), 0);
        assert_eq!((a23[20], a23[19], a23[21], a23[22]), (5, 6, 320, 192));
        let mut a46 = [0u32; 46];
        a46[6] = 8;
        a46[7] = 9;
        a46[44] = 10;
        a46[45] = 11;
        assert_eq!(sub_4b2fa0(&mut a46, 4), 0);
        assert_eq!((a46[20], a46[19], a46[21], a46[22]), (8, 9, 10, 99));
        let mut r = [1u32; 48];
        r[44] = 0;
        r[45] = 0;
        sub_4b3040(&mut r);
        assert_eq!((r[44], r[45], r[46], r[47]), (280, 3, 0, 0));
    }
}
