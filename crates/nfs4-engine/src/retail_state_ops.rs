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

/// `sub_47FC10`: strict rectangle predicate `(a1,a2)` inside `(a3,a4)..(a5,a6)`.
pub fn sub_47fc10(a1: i32, a2: i32, a3: f32, a4: f32, a5: f32, a6: f32) -> bool {
    f64::from(a1) > f64::from(a4)
        && f64::from(a1) < f64::from(a6)
        && f64::from(a2) > f64::from(a3)
        && f64::from(a2) < f64::from(a5)
}

/// `sub_47FC70`: inclusive 32..=255 range predicate.
pub fn sub_47fc70(a1: i32) -> bool {
    (32..=255).contains(&a1)
}

/// `sub_480100`: table[a1] = (a2 == 0) as BOOL, return that value.
pub fn sub_480100(a1: usize, a2: u32, table: &mut [u32]) -> u32 {
    let result = u32::from(a2 == 0);
    table[a1] = result;
    result
}

/// `sub_480130`: table[a1] == 0.
pub fn sub_480130(a1: usize, table: &[u32]) -> bool {
    table[a1] == 0
}

/// `sub_4801B0`: dword_726C9C = (u8)result; return that u8.
pub fn sub_4801b0(value: u8) -> u8 {
    value
}

/// `sub_480B70` / `sub_480B90`: packed colour from dword_726C9C byte.
pub fn sub_480b70(byte: u8) -> u32 {
    (u32::from(byte) << 24) | 0x00FF_FFFF
}
pub fn sub_480b90(byte: u8) -> u32 {
    (u32::from(byte) << 24) | 0x0034_F9D5
}

/// `sub_483200`: dword_726EA8 = 255. `sub_484B70`: dword_726C9C[0] = 255.
pub fn sub_483200(value: &mut u32) {
    *value = 255;
}
pub fn sub_484b70(table: &mut [u32]) {
    table[0] = 255;
}

/// `sub_487160`: dword_7274E0 >= 800.
pub fn sub_487160(value: u32) -> bool {
    value >= 800
}

/// `sub_4875A0`: set bit7, then clear it when dword_7C3C10 == 1.
pub fn sub_4875a0(flags8: &mut u8, d7c3c10: u32) -> i32 {
    *flags8 |= 0x80;
    if d7c3c10 == 1 {
        *flags8 &= !0x80;
    }
    0
}

/// `sub_4875D0` / `sub_4875F0`: set bit0/bit7 when dword_8287C0&1 != 0.
pub fn sub_4875d0(flags8: &mut u8, g8287c0: u32) -> i32 {
    if g8287c0 & 1 != 0 {
        *flags8 |= 1;
    }
    0
}
pub fn sub_4875f0(flags8: &mut u8, g8287c0: u32) -> i32 {
    if g8287c0 & 1 != 0 {
        *flags8 |= 0x80;
    }
    0
}

/// `sub_487630` / `sub_487650`: set bit0/bit7 when dword_8287C0&1 == 0.
pub fn sub_487630(flags8: &mut u8, g8287c0: u32) -> i32 {
    if g8287c0 & 1 == 0 {
        *flags8 |= 1;
    }
    0
}
pub fn sub_487650(flags8: &mut u8, g8287c0: u32) -> i32 {
    if g8287c0 & 1 == 0 {
        *flags8 |= 0x80;
    }
    0
}

/// `sub_48E0F0`: clear bit0; set it if selector is 1, 2 or 4.
pub fn sub_48e0f0(flags8: &mut u8, selector: u32) -> i32 {
    *flags8 &= !1;
    if matches!(selector, 1 | 2 | 4) {
        *flags8 |= 1;
    }
    0
}

/// `sub_48F850`: clear bits 0 and 7 (mask 0x7E).
pub fn sub_48f850(flags8: &mut u8) -> i32 {
    *flags8 &= 0x7E;
    0
}

/// `sub_48F870`: clear bit0; set if selector is 1 or 2.
pub fn sub_48f870(flags8: &mut u8, selector: u32) -> i32 {
    *flags8 &= !1;
    if matches!(selector, 1 | 2) {
        *flags8 |= 1;
    }
    0
}

/// `sub_48F8A0`: clear bits 0/7 (0x7E); for selector 1/2 set both 0x81.
pub fn sub_48f8a0(flags8: &mut u8, selector: u32) -> i32 {
    *flags8 &= 0x7E;
    if matches!(selector, 1 | 2) {
        *flags8 |= 0x81;
    }
    0
}

/// `sub_4902F0` / `sub_490310` clear, `sub_490320` tests `==1`.
pub fn sub_4902f0(value: &mut u32) {
    *value = 0;
}
pub fn sub_490310(value: &mut u32) {
    *value = 0;
}
pub fn sub_490320(value: u32) -> bool {
    value == 1
}

/// `sub_487C70` getter; `sub_488190` store returns a2; `sub_489620` swap and
/// return the previous field+180.
pub fn sub_487c70(field136: u32) -> u32 {
    field136
}
pub fn sub_488190(field176: &mut u32, a2: u32) -> u32 {
    *field176 = a2;
    a2
}
pub fn sub_489620(field180: &mut u32, a2: u32) -> u32 {
    let old = *field180;
    *field180 = a2;
    old
}

/// Constant-zero 0x490..0x4A3 functions.
pub fn sub_4900e0() -> i32 {
    0
}
pub fn sub_4945b0() -> i32 {
    0
}
pub fn sub_496060() -> i32 {
    0
}
pub fn sub_4960c0() -> i32 {
    0
}
pub fn sub_4964b0() -> i32 {
    0
}
pub fn sub_4964d0() -> i32 {
    0
}
pub fn sub_497240() -> i32 {
    0
}
pub fn sub_497280() -> i32 {
    0
}
pub fn sub_4a2650() -> i32 {
    0
}
pub fn sub_4a28d0() -> i32 {
    0
}
pub fn sub_4a31c0() -> i32 {
    0
}
pub fn sub_4a31e0() -> i32 {
    0
}
pub fn sub_4a8000() -> i32 {
    -3
}

/// Empty functions in this range.
pub fn sub_494e30() {}
pub fn sub_494e80() {}
pub fn sub_497400() {}
pub fn sub_497420() {}
pub fn sub_4a19b0() {}
pub fn sub_4a3080() {}
pub fn sub_4a61e0() {}
pub fn sub_4a6260() {}
pub fn sub_4a75d0() {}
pub fn sub_4a7b00() {}
pub fn sub_4a8080() {}
pub fn sub_4a80a0() {}

/// `sub_496780`: field116=a2; return 1.
pub fn sub_496780(field116: &mut u32, a2: u32) -> i32 {
    *field116 = a2;
    1
}
/// `sub_497480`: dword_5B82F8=-1 and dword_5B82F4=-1.
pub fn sub_497480(f8: &mut u32, f4: &mut u32) {
    *f8 = u32::MAX;
    *f4 = u32::MAX;
}
/// `sub_497C40`: constant 10.
pub fn sub_497c40() -> i32 {
    10
}
/// `sub_49D4B0`: field44=&unk_5B8328; return 0.
pub fn sub_49d4b0(field44: &mut u32) -> i32 {
    *field44 = 0x005B_8328;
    0
}
/// `sub_49EA20/49EA30`: store 0/1 into dword_72B5D4.
pub fn sub_49ea20(g: &mut u32) {
    *g = 0;
}
pub fn sub_49ea30(g: &mut u32) {
    *g = 1;
}
/// `sub_4A06B0`: if dword_7C3C18 != 0 set bit0 of byte+8.
pub fn sub_4a06b0(flags8: &mut u8, g7c3c18: u32) -> i32 {
    if g7c3c18 != 0 {
        *flags8 |= 1;
    }
    0
}
/// `sub_4A1F30`: field44=&dword_5B876C; return 0.
pub fn sub_4a1f30(field44: &mut u32) -> i32 {
    *field44 = 0x005B_876C;
    0
}
/// `sub_4A2110`: ++dword_5B874C; return 9.
pub fn sub_4a2110(g: &mut u32) -> i32 {
    *g = g.wrapping_add(1);
    9
}
/// `sub_4A3330`: copy dword_72B980 into 72B82C and 72B830; return 0.
pub fn sub_4a3330(g82c: &mut u32, g830: &mut u32, value: u32) -> i32 {
    *g82c = value;
    *g830 = value;
    0
}

/// Eight setters that clear word field+92 and return the object pointer.
pub fn clear_word92(word92: &mut u16) {
    *word92 = 0;
}

/// Selector global dword_7419E4 setters and predicates.
pub fn sub_4a9fd0(g: &mut u32) {
    *g = 2;
}
pub fn sub_4a9fe0(g: &mut u32) {
    *g = 1;
}
pub fn sub_4a9ff0(g: &mut u32) {
    *g = 0;
}
pub fn sub_4aa000(g: &mut u32) {
    *g = 3;
}
pub fn sub_4aa010(v: u32) -> bool {
    v == 2
}
pub fn sub_4aa030(v: u32) -> bool {
    v == 1
}
pub fn sub_4aa070(v: u32) -> bool {
    v == 3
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

    #[test]
    fn rectangle_range_pack_and_flag_ops_match_decompiled_code() {
        assert!(sub_47fc10(5, 5, 0.0, 0.0, 10.0, 10.0));
        assert!(!sub_47fc10(0, 5, 0.0, 0.0, 10.0, 10.0)); // strict boundary
        assert!(!sub_47fc10(11, 5, 0.0, 0.0, 10.0, 10.0));
        assert!(sub_47fc70(32));
        assert!(sub_47fc70(255));
        assert!(!sub_47fc70(31));
        assert!(!sub_47fc70(256));
        let mut table = [0u32; 4];
        assert_eq!(sub_480100(2, 0, &mut table), 1);
        assert_eq!(table[2], 1);
        assert!(!sub_480130(2, &table));
        assert_eq!(sub_480100(2, 9, &mut table), 0);
        assert!(sub_480130(2, &table));
        assert_eq!(sub_4801b0(0x34), 0x34);
        assert_eq!(sub_480b70(0xAB), 0xABFF_FFFF);
        assert_eq!(sub_480b90(0xAB), 0xAB34_F9D5);
        let mut v = 1u32;
        sub_483200(&mut v);
        assert_eq!(v, 255);
        let mut arr = [1u32, 2];
        sub_484b70(&mut arr);
        assert_eq!(arr[0], 255);
        assert!(!sub_487160(799));
        assert!(sub_487160(800));

        let mut f = 0u8;
        assert_eq!(sub_4875a0(&mut f, 0), 0);
        assert_eq!(f, 0x80);
        assert_eq!(sub_4875a0(&mut f, 1), 0);
        assert_eq!(f, 0);
        for d in [0u32, 1, 2] {
            let mut f = 0u8;
            sub_4875d0(&mut f, d);
            assert_eq!(f, if d & 1 != 0 { 1 } else { 0 });
            let mut f = 0u8;
            sub_4875f0(&mut f, d);
            assert_eq!(f, if d & 1 != 0 { 0x80 } else { 0 });
            let mut f = 0u8;
            sub_487630(&mut f, d);
            assert_eq!(f, if d & 1 == 0 { 1 } else { 0 });
            let mut f = 0u8;
            sub_487650(&mut f, d);
            assert_eq!(f, if d & 1 == 0 { 0x80 } else { 0 });
        }
        for s in 0..6u32 {
            let mut f = 0u8;
            sub_48e0f0(&mut f, s);
            assert_eq!(f, if matches!(s, 1 | 2 | 4) { 1 } else { 0 });
            let mut f = 0xFFu8;
            sub_48f850(&mut f);
            assert_eq!(f, 0x7E);
            let mut f = 0xFFu8;
            sub_48f870(&mut f, s);
            assert_eq!(f, if matches!(s, 1 | 2) { 0xFF } else { 0xFE });
            let mut f = 0xFFu8;
            sub_48f8a0(&mut f, s);
            assert_eq!(f, if matches!(s, 1 | 2) { 0xFF } else { 0x7E });
        }
        let mut v = 5u32;
        sub_4902f0(&mut v);
        assert_eq!(v, 0);
        v = 1;
        assert!(sub_490320(v));
        sub_490310(&mut v);
        assert_eq!(v, 0);
        assert!(!sub_490320(v));
        assert_eq!(sub_487c70(0x1234_5678), 0x1234_5678);
        let mut f = 0u32;
        assert_eq!(sub_488190(&mut f, 7), 7);
        assert_eq!(f, 7);
        assert_eq!(sub_489620(&mut f, 9), 7);
        assert_eq!(f, 9);
    }

    #[test]
    fn zero_and_empty_stubs_in_490_4a3_range_match_decompilation() {
        assert_eq!(sub_4900e0(), 0);
        assert_eq!(sub_4945b0(), 0);
        assert_eq!(sub_496060(), 0);
        assert_eq!(sub_4960c0(), 0);
        assert_eq!(sub_4964b0(), 0);
        assert_eq!(sub_4964d0(), 0);
        assert_eq!(sub_497240(), 0);
        assert_eq!(sub_497280(), 0);
        assert_eq!(sub_4a2650(), 0);
        assert_eq!(sub_4a28d0(), 0);
        assert_eq!(sub_4a31c0(), 0);
        assert_eq!(sub_4a31e0(), 0);
        assert_eq!(sub_4a8000(), -3);
        sub_494e30();
        sub_494e80();
        sub_497400();
        sub_497420();
        sub_4a19b0();
        sub_4a3080();
        sub_4a61e0();
        sub_4a6260();
        sub_4a75d0();
        sub_4a7b00();
        sub_4a8080();
        sub_4a80a0();
        let mut v = 0u32;
        assert_eq!(sub_496780(&mut v, 0x1234), 1);
        assert_eq!(v, 0x1234);
        let (mut a, mut b) = (0u32, 0u32);
        sub_497480(&mut a, &mut b);
        assert_eq!((a, b), (u32::MAX, u32::MAX));
        assert_eq!(sub_497c40(), 10);
        let mut f = 0u32;
        assert_eq!(sub_49d4b0(&mut f), 0);
        assert_eq!(f, 0x005B_8328);
        sub_49ea30(&mut f);
        assert_eq!(f, 1);
        sub_49ea20(&mut f);
        assert_eq!(f, 0);
        let mut flags = 0u8;
        assert_eq!(sub_4a06b0(&mut flags, 0), 0);
        assert_eq!(flags, 0);
        assert_eq!(sub_4a06b0(&mut flags, 1), 0);
        assert_eq!(flags, 1);
        assert_eq!(sub_4a1f30(&mut f), 0);
        assert_eq!(f, 0x005B_876C);
        let mut n = 0xFFFF_FFFFu32;
        assert_eq!(sub_4a2110(&mut n), 9);
        assert_eq!(n, 0);
        let (mut a, mut b) = (0u32, 0u32);
        assert_eq!(sub_4a3330(&mut a, &mut b, 0x1234), 0);
        assert_eq!((a, b), (0x1234, 0x1234));
        let mut w = 0xFFFFu16;
        clear_word92(&mut w);
        assert_eq!(w, 0);

        let mut sel = 99u32;
        sub_4a9fd0(&mut sel);
        assert_eq!(sel, 2);
        assert!(sub_4aa010(sel));
        sub_4a9fe0(&mut sel);
        assert_eq!(sel, 1);
        assert!(sub_4aa030(sel));
        sub_4a9ff0(&mut sel);
        assert_eq!(sel, 0);
        assert!(!sub_4aa010(sel) && !sub_4aa030(sel) && !sub_4aa070(sel));
        sub_4aa000(&mut sel);
        assert_eq!(sel, 3);
        assert!(sub_4aa070(sel));
    }
}
