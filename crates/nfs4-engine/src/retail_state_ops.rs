//! Small retail global-state mutators aligned from 4.50 decompilation.

/// `sub_410420`: if byte(a1+1449)&1, clear dword(a1+2052).
pub fn sub_410420(flags1449: u8, field2052: &mut u32) {
    if flags1449 & 1 != 0 {
        *field2052 = 0;
    }
}

/// `sub_411890`: clear dword_5CCE98/9C/A0.
pub fn sub_411890(g98: &mut u32, g9c: &mut u32, ga0: &mut u32) {
    *g9c = 0;
    *ga0 = 0;
    *g98 = 0;
}

/// `sub_411AC0`: clear each CCE value when its matching flag and value are
/// both non-zero.
pub fn sub_411ac0(g98: &mut u32, g9c: &mut u32, ga0: &mut u32, f04: u32, f08: u32, f0c: u32) {
    if f04 != 0 && *g98 != 0 {
        *g98 = 0;
    }
    if f08 != 0 && *g9c != 0 {
        *g9c = 0;
    }
    if f0c != 0 && *ga0 != 0 {
        *ga0 = 0;
    }
}

/// `sub_418F10`: multiply the three dword_5CCE74 entries by 10.
pub fn sub_418f10(values: &mut [u32; 3]) {
    for v in values {
        *v = v.wrapping_mul(10);
    }
}

/// `sub_4194E0`: clear dword_5CCA3C.
pub fn sub_4194e0(value: &mut u32) {
    *value = 0;
}

/// `sub_41AB40`: two independent conditional decrement-by-4 global updates.
pub fn sub_41ab40(e2c0: u32, e38_0: u32, e80_0: &mut u32, e34: u32, e40: u32, e88: &mut u32) {
    if e2c0 != 0 && e38_0 < 2 {
        *e80_0 = e80_0.wrapping_sub(4);
    }
    if e34 != 0 && e40 < 2 {
        *e88 = e88.wrapping_sub(4);
    }
}

/// Arrays accessed at stride 24 bytes (6 dwords) by sub_41EAD0/41EB40.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RetailSlotTable {
    pub active: Vec<u32>,   // dword_5CD0BC
    pub field_c0: Vec<u32>, // dword_5CD0C0
    pub field_c4: Vec<u32>, // dword_5CD0C4
    pub field_c8: Vec<u32>, // dword_5CD0C8
    pub field_cc: Vec<u32>, // dword_5CD0CC
    pub field_d0: Vec<u32>, // dword_5CD0D0
}

impl RetailSlotTable {
    pub fn new(slots: usize) -> Self {
        let n = slots * 6;
        Self {
            active: vec![0; n],
            field_c0: vec![0; n],
            field_c4: vec![0; n],
            field_c8: vec![0; n],
            field_cc: vec![0; n],
            field_d0: vec![0; n],
        }
    }

    /// `sub_41EAD0`: at index 6*a1 write (a2,a4,a3) to c8/cc/d0, return a3.
    pub fn sub_41ead0(&mut self, a1: usize, a2: u32, a3: u32, a4: u32) -> u32 {
        let i = 6 * a1;
        self.field_c8[i] = a2;
        self.field_cc[i] = a4;
        self.field_d0[i] = a3;
        a3
    }

    /// `sub_41EB40`: if the active slot is zero return -1; otherwise clear
    /// active and c4, set c0=-1, return 1.
    pub fn sub_41eb40(&mut self, a1: usize) -> i32 {
        let i = 6 * a1;
        if self.active[i] == 0 {
            return -1;
        }
        self.active[i] = 0;
        self.field_c0[i] = u32::MAX;
        self.field_c4[i] = 0;
        1
    }
}

/// `sub_401600`: if field1744 < 8, increment it (unsigned).
pub fn sub_401600(field1744: &mut u32) {
    if *field1744 < 8 {
        *field1744 += 1;
    }
}

/// `sub_4017A0`: returns its second argument unchanged.
pub fn sub_4017a0(a2: u32) -> u32 {
    a2
}

/// `sub_401FD0`: clear dword fields +2352 and +2356.
pub fn sub_401fd0(field2352: &mut u32, field2356: &mut u32) {
    *field2352 = 0;
    *field2356 = 0;
}

/// `sub_4031B0`: invert bit 1 of byte(a1+1449), then set bit 4.
pub fn sub_4031b0(flags1449: &mut u8) {
    if *flags1449 & 2 != 0 {
        *flags1449 &= !2;
    } else {
        *flags1449 |= 2;
    }
    *flags1449 |= 0x10;
}

/// `sub_4031F0`: field1728 = field1724; field1724 = 3.
pub fn sub_4031f0(field1724: &mut u32, field1728: &mut u32) {
    *field1728 = *field1724;
    *field1724 = 3;
}

/// `sub_4038C0`: returns `a1 != 0`.
pub fn sub_4038c0(a1: u32) -> bool {
    a1 != 0
}

/// Empty retail functions (decompiled bodies are just `;`).
pub fn sub_415390() {}
pub fn sub_4153b0() {}
pub fn sub_415e00() {}
pub fn sub_415e20() {}
pub fn sub_4217a0() {}
pub fn sub_4298f0() {}
pub fn sub_4410a0() {}

/// `sub_415360/415E40/4164F0/416520`: return their second `__fastcall` argument.
pub fn second_arg_identity(a2: u32) -> u32 {
    a2
}

/// Constant-zero return functions.
pub fn sub_45ee30() -> i32 {
    0
}
pub fn sub_462810() -> i32 {
    0
}
pub fn sub_463b80() -> i32 {
    0
}
pub fn sub_4652a0() -> i32 {
    0
}
pub fn sub_4652c0() -> i32 {
    0
}
pub fn sub_465c80() -> i32 {
    0
}
pub fn sub_465cb0() -> i32 {
    0
}

/// `sub_4528C0`: dword_676170=1, dword_676174=a1, dword_676178=a2; return a2.
pub fn sub_4528c0(a1: u32, a2: u32, flag676170: &mut u32, f174: &mut u32, f178: &mut u32) -> u32 {
    *flag676170 = 1;
    *f174 = a1;
    *f178 = a2;
    a2
}

/// `sub_452910`: dword_676170=1, dword_67617C=a1, dword_676180=a2; return a2.
pub fn sub_452910(a1: u32, a2: u32, flag676170: &mut u32, f17c: &mut u32, f180: &mut u32) -> u32 {
    *flag676170 = 1;
    *f17c = a1;
    *f180 = a2;
    a2
}

/// `sub_452940`: dword_676170=1, dword_67618C=result; return result.
pub fn sub_452940(result: u32, flag676170: &mut u32, f18c: &mut u32) -> u32 {
    *flag676170 = 1;
    *f18c = result;
    result
}

/// `sub_452960`: dword_676170=1, dword_676188=result; return result.
pub fn sub_452960(result: u32, flag676170: &mut u32, f188: &mut u32) -> u32 {
    *flag676170 = 1;
    *f188 = result;
    result
}

/// Retail object/table-installer helpers: set field+44 to a constant pointer
/// (or the current value of a global pointer) and return 0.
pub fn sub_463500(field44: &mut u32) -> i32 {
    *field44 = 0x0069_F564; // pairfinal dword_5B2190 = 0x69F564
    0
}
pub fn sub_4641d0(field44: &mut u32) -> i32 {
    *field44 = 0x005B_2490; // &unk_5B2490
    0
}
pub fn sub_464820(field44: &mut u32) -> i32 {
    *field44 = 0x005B_25A8; // &unk_5B25A8
    0
}
pub fn sub_465180(field44: &mut u32) -> i32 {
    *field44 = 0x005B_2708; // &unk_5B2708
    0
}
pub fn sub_465530(field44: &mut u32) -> i32 {
    *field44 = 0x0069_A244; // pairfinal dword_5B27B0 = 0x69A244
    0
}
pub fn sub_466700(field44: &mut u32) -> i32 {
    *field44 = 0x005B_2974; // &unk_5B2974
    0
}

/// `sub_45D680`: dword_6816D4 = 0.
pub fn sub_45d680(g6816d4: &mut u32) {
    *g6816d4 = 0;
}

/// `sub_4667B0`: dword_68BFD4 = dword_7C4B40; return 0.
pub fn sub_4667b0(g68bfd4: &mut u32, g7c4b40: u32) -> i32 {
    *g68bfd4 = g7c4b40;
    0
}

/// Constant-zero and empty stubs in the 0x466D30..0x46FAA0 range.
pub fn sub_466d30() -> i32 {
    0
}
pub fn sub_46f8c0() -> i32 {
    0
}
pub fn sub_46f900() -> i32 {
    0
}
pub fn sub_46faa0() -> i32 {
    0
}
pub fn sub_46fa60() {}
pub fn sub_46fa80() {}

/// `sub_46CE60`: ++dword_686378.
pub fn sub_46ce60(g686378: &mut u32) {
    *g686378 = g686378.wrapping_add(1);
}

/// `sub_46CF00` / `sub_46CF20`: clear the same three globals.
pub fn clear_687bc4_bbc_bc0(bc4: &mut u32, bbc: &mut u32, bc0: &mut u32) {
    *bc4 = 0;
    *bbc = 0;
    *bc0 = 0;
}

/// `sub_46F190`: true only for a1==0 or a1==1.
pub fn sub_46f190(a1: u32) -> bool {
    a1 == 0 || a1 == 1
}

/// `sub_46F780`: field120=a2, return a2.
pub fn sub_46f780(field120: &mut u32, a2: u32) -> u32 {
    *field120 = a2;
    a2
}

/// `sub_46F910`: field116=0.
pub fn sub_46f910(field116: &mut u32) {
    *field116 = 0;
}

/// `sub_46F940`: byte field+8 |= 1.
pub fn sub_46f940(field8: &mut u8) {
    *field8 |= 1;
}

/// `sub_46FCF0`: dword_7C3D10=689DC4, 7C3D18=689DC8, 7C3D14=689DCC; return 3.
pub fn sub_46fcf0(
    d3d10: &mut u32,
    d3d18: &mut u32,
    d3d14: &mut u32,
    d9dc4: u32,
    d9dc8: u32,
    d9dcc: u32,
) -> i32 {
    *d3d10 = d9dc4;
    *d3d18 = d9dc8;
    *d3d14 = d9dcc;
    3
}

/// `sub_46FD50`: reverse copy 7C3D10/18/14 into 689DC4/8/C; return 0.
pub fn sub_46fd50(
    d9dc4: &mut u32,
    d9dc8: &mut u32,
    d9dcc: &mut u32,
    d3d10: u32,
    d3d18: u32,
    d3d14: u32,
) -> i32 {
    *d9dc4 = d3d10;
    *d9dc8 = d3d18;
    *d9dcc = d3d14;
    0
}

/// Pointer-installer helpers returning 0.
pub fn sub_46fd30(field44: &mut u32) -> i32 {
    *field44 = 0x006C_9C9C; // &dword_5B2C4C
    0
}
pub fn sub_4702b0(field44: &mut u32) -> i32 {
    *field44 = 0x0068_ECB4; // &unk_5B2D2C
    0
}
pub fn sub_476190(field44: &mut u32) -> i32 {
    *field44 = 0x0069_04C4; // pairfinal dword_5B3640
    0
}

/// `sub_473410`: dword_68A15C[a1] for signed 0<=a1<=49 else -1.
pub fn sub_473410(a1: i32, table: &[u32]) -> i32 {
    if !(0..=49).contains(&a1) {
        return -1;
    }
    table.get(a1 as usize).copied().unwrap_or(0) as i32
}

/// `sub_473450`: same lookup with the index loaded from *a1.
pub fn sub_473450(a1: i32, table: &[u32]) -> i32 {
    sub_473410(a1, table)
}

/// `sub_477830`: (char)a1 != 1 || (word at table[a1>>28] & 4) != 0.
pub fn sub_477830(a1: u32, table_slot: u32) -> bool {
    (a1 as u8) != 1 || table_slot & 4 != 0
}

/// `sub_47F0B0`: word_4742[a1]=1; word_471A[a1]=a1+301; return a1+301.
pub fn sub_47f0b0(a1: usize, words4742: &mut [u16], words471a: &mut [u16]) -> i32 {
    words4742[a1] = 1;
    let v = a1 as i32 + 301;
    words471a[a1] = v as u16;
    v
}

/// `sub_47F150`: word_476A[a1]=a2(i16); word_4792[a1]=a3; return a3.
pub fn sub_47f150(
    a1: usize,
    a2: i16,
    a3: i32,
    words476a: &mut [u16],
    words4792: &mut [u16],
) -> i32 {
    words476a[a1] = a2 as u16;
    words4792[a1] = a3 as u16;
    a3
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conditional_field_clear_and_three_global_clears() {
        let mut f = 7;
        sub_410420(0, &mut f);
        assert_eq!(f, 7);
        sub_410420(1, &mut f);
        assert_eq!(f, 0);
        sub_410420(0xFE, &mut f);
        assert_eq!(f, 0);

        let (mut a, mut b, mut c) = (11, 22, 33);
        sub_411890(&mut a, &mut b, &mut c);
        assert_eq!((a, b, c), (0, 0, 0));
        let (mut a, mut b, mut c) = (11, 22, 33);
        sub_411ac0(&mut a, &mut b, &mut c, 0, 1, 1);
        assert_eq!((a, b, c), (11, 0, 0));
        sub_411ac0(&mut a, &mut b, &mut c, 1, 0, 0);
        assert_eq!((a, b, c), (0, 0, 0));
    }

    #[test]
    fn tenfold_multiply_zero_and_conditional_decrements() {
        let mut v = [1u32, 2, 3];
        sub_418f10(&mut v);
        assert_eq!(v, [10, 20, 30]);
        let mut z = 99;
        sub_4194e0(&mut z);
        assert_eq!(z, 0);
        let (mut x, mut y) = (20u32, 20u32);
        sub_41ab40(1, 1, &mut x, 1, 1, &mut y);
        assert_eq!((x, y), (16, 16));
        sub_41ab40(0, 0, &mut x, 0, 0, &mut y);
        assert_eq!((x, y), (16, 16));
        sub_41ab40(1, 2, &mut x, 1, 2, &mut y);
        assert_eq!((x, y), (16, 16));
    }

    #[test]
    fn slot_table_write_activate_and_clear_match_retail_layout() {
        let mut t = RetailSlotTable::new(3);
        assert_eq!(t.sub_41eb40(1), -1); // active slot 1 is zero -> -1
        assert_eq!(t.sub_41ead0(1, 0xAAAA, 0xCCCC, 0xBBBB), 0xCCCC);
        assert_eq!(t.field_c8[6], 0xAAAA);
        assert_eq!(t.field_cc[6], 0xBBBB);
        assert_eq!(t.field_d0[6], 0xCCCC);
        // Only slot 1's stride-24 entries change.
        assert_eq!(t.field_c8[0], 0);
        t.active[6] = 1;
        t.field_c4[6] = 44;
        assert_eq!(t.sub_41eb40(1), 1);
        assert_eq!(t.active[6], 0);
        assert_eq!(t.field_c0[6], u32::MAX);
        assert_eq!(t.field_c4[6], 0);
        assert_eq!(t.sub_41eb40(1), -1);
    }

    #[test]
    fn increment_and_flag_toggle_helpers_match_decompiled_ops() {
        let mut v = 7;
        sub_401600(&mut v);
        assert_eq!(v, 8);
        sub_401600(&mut v);
        assert_eq!(v, 8);
        let mut v = 0;
        sub_401600(&mut v);
        assert_eq!(v, 1);
        assert_eq!(sub_4017a0(0xDEAD_BEEF), 0xDEAD_BEEF);
        let (mut a, mut b) = (9, 8);
        sub_401fd0(&mut a, &mut b);
        assert_eq!((a, b), (0, 0));

        let mut f = 0u8;
        sub_4031b0(&mut f);
        assert_eq!(f, 0x12);
        sub_4031b0(&mut f);
        assert_eq!(f, 0x10);
        let mut f = 0xFEu8;
        sub_4031b0(&mut f);
        assert_eq!(f, 0xFC);

        let (mut cur, mut prev) = (17u32, 0u32);
        sub_4031f0(&mut cur, &mut prev);
        assert_eq!((cur, prev), (3, 17));
        assert!(sub_4038c0(1));
        assert!(!sub_4038c0(0));
    }

    #[test]
    fn empty_functions_and_second_arg_identities_match_decompiled_bodies() {
        sub_415390();
        sub_4153b0();
        sub_415e00();
        sub_415e20();
        sub_4217a0();
        sub_4298f0();
        sub_4410a0();
        assert_eq!(second_arg_identity(0x1234_5678), 0x1234_5678);
        assert_eq!(second_arg_identity(0), 0);
    }

    #[test]
    fn zero_returns_and_4528_mode_setters_match_decompiled_state() {
        assert_eq!(sub_45ee30(), 0);
        assert_eq!(sub_462810(), 0);
        assert_eq!(sub_463b80(), 0);
        assert_eq!(sub_4652a0(), 0);
        assert_eq!(sub_4652c0(), 0);
        assert_eq!(sub_465c80(), 0);
        assert_eq!(sub_465cb0(), 0);
        let (mut flag, mut a, mut b) = (0u32, 0u32, 0u32);
        assert_eq!(sub_4528c0(11, 22, &mut flag, &mut a, &mut b), 22);
        assert_eq!((flag, a, b), (1, 11, 22));
        let (mut flag, mut a, mut b) = (0u32, 0u32, 0u32);
        assert_eq!(sub_452910(33, 44, &mut flag, &mut a, &mut b), 44);
        assert_eq!((flag, a, b), (1, 33, 44));
        let (mut flag, mut v) = (0u32, 0u32);
        assert_eq!(sub_452940(55, &mut flag, &mut v), 55);
        assert_eq!((flag, v), (1, 55));
        let (mut flag, mut v) = (0u32, 0u32);
        assert_eq!(sub_452960(66, &mut flag, &mut v), 66);
        assert_eq!((flag, v), (1, 66));
    }

    #[test]
    fn object_installers_and_pointer_copy_match_pairfinal_values() {
        let mut f = 0u32;
        assert_eq!(sub_463500(&mut f), 0);
        assert_eq!(f, 0x0069_F564);
        assert_eq!(sub_4641d0(&mut f), 0);
        assert_eq!(f, 0x005B_2490);
        assert_eq!(sub_464820(&mut f), 0);
        assert_eq!(f, 0x005B_25A8);
        assert_eq!(sub_465180(&mut f), 0);
        assert_eq!(f, 0x005B_2708);
        assert_eq!(sub_465530(&mut f), 0);
        assert_eq!(f, 0x0069_A244);
        assert_eq!(sub_466700(&mut f), 0);
        assert_eq!(f, 0x005B_2974);
        let mut g = 8u32;
        sub_45d680(&mut g);
        assert_eq!(g, 0);
        let mut dst = 0u32;
        assert_eq!(sub_4667b0(&mut dst, 10), 0); // pairfinal 7C4B40=0xA
        assert_eq!(dst, 10);
    }

    #[test]
    fn zero_stubs_clears_increment_and_low_field_ops_match_decompiled_code() {
        assert_eq!(sub_466d30(), 0);
        assert_eq!(sub_46f8c0(), 0);
        assert_eq!(sub_46f900(), 0);
        assert_eq!(sub_46faa0(), 0);
        sub_46fa60();
        sub_46fa80();
        let mut n = 0xFFFF_FFFFu32;
        sub_46ce60(&mut n);
        assert_eq!(n, 0);
        let (mut a, mut b, mut c) = (1, 2, 3);
        clear_687bc4_bbc_bc0(&mut a, &mut b, &mut c);
        assert_eq!((a, b, c), (0, 0, 0));
        assert!(sub_46f190(0));
        assert!(sub_46f190(1));
        assert!(!sub_46f190(2));
        assert!(!sub_46f190(u32::MAX));
        let mut field = 0u32;
        assert_eq!(sub_46f780(&mut field, 0x1234_5678), 0x1234_5678);
        assert_eq!(field, 0x1234_5678);
        sub_46f910(&mut field);
        assert_eq!(field, 0);
        let mut flags = 0x80u8;
        sub_46f940(&mut flags);
        assert_eq!(flags, 0x81);
    }

    #[test]
    fn globals_copy_installers_table_lookup_and_word_slots_match_decompile() {
        let (mut f10, mut f18, mut f14) = (0u32, 0u32, 0u32);
        assert_eq!(sub_46fcf0(&mut f10, &mut f18, &mut f14, 11, 22, 33), 3);
        assert_eq!((f10, f18, f14), (11, 22, 33));
        let (mut d4, mut d8, mut dc) = (0u32, 0u32, 0u32);
        assert_eq!(sub_46fd50(&mut d4, &mut d8, &mut dc, 1, 3, 2), 0);
        assert_eq!((d4, d8, dc), (1, 3, 2));
        let mut f = 0u32;
        assert_eq!(sub_46fd30(&mut f), 0);
        assert_eq!(f, 0x006C_9C9C);
        assert_eq!(sub_4702b0(&mut f), 0);
        assert_eq!(f, 0x0068_ECB4);
        assert_eq!(sub_476190(&mut f), 0);
        assert_eq!(f, 0x0069_04C4);
        let table = [10u32, 20, 30];
        assert_eq!(sub_473410(2, &table), 30);
        assert_eq!(sub_473410(-1, &table), -1);
        assert_eq!(sub_473410(50, &table), -1);
        assert_eq!(sub_473450(1, &table), 20);
        assert!(sub_477830(2, 0)); // (char)2 != 1
        assert!(!sub_477830(1, 0));
        assert!(sub_477830(1, 4));
        let mut a = [0u16; 4];
        let mut b = [0u16; 4];
        assert_eq!(sub_47f0b0(2, &mut a, &mut b), 303);
        assert_eq!((a[2], b[2]), (1, 303));
        let mut c = [0u16; 4];
        assert_eq!(sub_47f150(1, -5, 0x1234, &mut a, &mut c), 0x1234);
        assert_eq!((a[1], c[1]), (0xFFFB, 0x1234));
    }
}
