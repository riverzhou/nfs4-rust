//! Twelfth small batch: conditional getters, layout copies and table predicates.

pub fn sub_41c500(a1: u32, flag: u32, table: &[u8]) -> f64 {
    if flag != 0 {
        64.0
    } else {
        f64::from(table[(a1 / 2) as usize])
    }
}
pub fn sub_41c550(a1: u32, flag: u32, table: &[u8]) -> i32 {
    if flag != 0 {
        7
    } else {
        i32::from(table[a1 as usize] >> 4)
    }
}
pub fn sub_41c590(a1: usize, flag: u32, table: &[f32]) -> f64 {
    if flag != 0 {
        0.0
    } else {
        f64::from(table[a1])
    }
}
/// `sub_497DF0`: table[2*a1+a2]=1; return 4*a2.
pub fn sub_497df0(table: &mut [u32], a1: usize, a2: usize) -> u32 {
    table[2 * a1 + a2] = 1;
    (4 * a2) as u32
}
pub fn sub_4a1460(field44: &mut u32) -> i32 {
    *field44 = 0x005B_866C;
    0
}
/// `sub_4A33E0`: a1 present && flag504&4 && d7C4BEC>1 && table[field488]!=0.
pub fn sub_4a33e0(a1_present: bool, flag504: u8, d7c4bec: u32, field488_value: u32) -> bool {
    a1_present && flag504 & 4 != 0 && d7c4bec > 1 && field488_value != 0
}
/// `sub_4AB420`: layout copy 6/7→20/19, 21=50,22=50; return 0.
pub fn sub_4ab420(a1: &mut [u32; 23]) -> i32 {
    a1[20] = a1[6];
    a1[19] = a1[7];
    a1[22] = 50;
    a1[21] = 50;
    0
}
/// `sub_4AD630`: 20=6-10,19=7,22=27,21=30; return 0-style helper.
pub fn sub_4ad630(a1: &mut [u32; 23]) {
    a1[20] = a1[6].wrapping_sub(10);
    a1[19] = a1[7];
    a1[22] = 27;
    a1[21] = 30;
}
/// `sub_4B2700`: store both floats and return a1 bits.
pub fn sub_4b2700(a1: f32, a2: f32, g50: &mut f32, g54: &mut f32) -> u32 {
    *g54 = a2;
    *g50 = a1;
    a1.to_bits()
}
/// `sub_4C14E0`: five-part predicate.
pub fn sub_4c14e0(dcc8: u32, a1: u32, dcc4: i32, d7c4be4: u32, table_value: u32) -> bool {
    dcc8 != 0 && dcc8 == a1 && dcc4 != -1 && d7c4be4 == 0 && table_value != 0
}
/// `sub_4C1530`: set 4 globals; return result.
pub fn sub_4c1530(
    result: u32,
    dcc8: &mut u32,
    d1d68: &mut u32,
    dccc: &mut u32,
    dcd0_0: &mut u32,
) -> u32 {
    *dcc8 = result;
    *d1d68 = 1;
    *dccc = 0;
    *dcd0_0 = 0;
    result
}
pub fn sub_4c27b0() {}
pub fn sub_4c6bf0(a1: usize, table: &[u32]) -> u32 {
    table[a1]
}
pub fn sub_4c7080(a1: usize, table: &[u32]) -> u32 {
    table[a1]
}
/// `sub_4D1C40`: v0 not in {18,39,49,2}.
pub fn sub_4d1c40(v0: i32) -> bool {
    v0 != 18 && v0 != 39 && v0 != 49 && v0 != 2
}
/// `sub_4E5530`: if pointer chain valid return field28 else0.
pub fn sub_4e5530(a1: u32, pointee: u32, field28: u32) -> u32 {
    if a1 != 0 && pointee != 0 {
        field28
    } else {
        0
    }
}
/// `sub_4E55E0`: valid chain -> field36=1 and 1; invalid ->0.
pub fn sub_4e55e0(a1: u32, pointee: u32, field36: &mut u32) -> i32 {
    if a1 == 0 || pointee == 0 {
        return 0;
    }
    *field36 = 1;
    1
}
/// `sub_4E6320`: layout copy: 20=6,19=7-16,22=74+16,21=73.
pub fn sub_4e6320(a1: &mut [u32; 75]) {
    a1[20] = a1[6];
    a1[19] = a1[7].wrapping_sub(16);
    a1[22] = a1[74].wrapping_add(16);
    a1[21] = a1[73];
}
/// `sub_4EA5B0`: table[a1]=(table[a1]==0); return it.
pub fn sub_4ea5b0(table: &mut [u32], a1: usize) -> u32 {
    let result = u32::from(table[a1] == 0);
    table[a1] = result;
    result
}
/// `sub_5135E0`: digit, '-' or '+' ASCII.
pub fn sub_5135e0(a1: u32) -> bool {
    (0x30..=0x39).contains(&a1) || a1 == 45 || a1 == 43
}
/// `sub_517470`: dword_853680[a1].
pub fn sub_517470(table: &[u32], a1: usize) -> u32 {
    table[a1]
}
/// `sub_519F60`: write four words; return a5.
pub fn sub_519f60(a1: &mut [u32; 4], a2: u32, a3: u32, a4: u32, a5: u32) -> u32 {
    a1[0] = a2;
    a1[1] = a4;
    a1[2] = a3;
    a1[3] = a5;
    a5
}
/// `sub_519FF0`: write four words at +4..+7; return a5.
pub fn sub_519ff0(a1: &mut [u32; 8], a2: u32, a3: u32, a4: u32, a5: u32) -> u32 {
    a1[4] = a2;
    a1[5] = a4;
    a1[6] = a3;
    a1[7] = a5;
    a5
}
/// `sub_51A080`: copy four globals into four outputs; return a3.
#[allow(clippy::too_many_arguments)]
pub fn sub_51a080(
    a1_out: &mut u32,
    a2_out: &mut u32,
    a4_out: &mut u32,
    a3_out: &mut u32,
    g00: u32,
    g04: u32,
    g08: u32,
    g0c: u32,
) -> u32 {
    *a1_out = g00;
    *a2_out = g04;
    *a4_out = g08;
    *a3_out = g0c;
    g0c
}
/// `sub_51B1C0`: same layout copy as 47BF30.
pub fn sub_51b1c0(a1: &mut [u32; 46]) -> i32 {
    a1[20] = a1[6];
    a1[19] = a1[7];
    a1[22] = a1[45];
    a1[21] = a1[44];
    0
}
/// `sub_51B460`: if word8264D4==0 copy 20 bytes and set flag=1.
pub fn sub_51b460(word: &mut u16, dst: &mut [u8; 20], src: &[u8; 20]) {
    if *word == 0 {
        *dst = *src;
        *word = 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conditional_getters_and_table_predicates_match_decompile() {
        assert_eq!(sub_41c500(4, 1, &[9, 8]), 64.0);
        assert_eq!(sub_41c500(5, 0, &[9, 8, 7]), 7.0);
        assert_eq!(sub_41c550(2, 1, &[0, 0, 0]), 7);
        assert_eq!(sub_41c550(2, 0, &[0, 0, 0xA5]), 10);
        assert_eq!(sub_41c590(1, 1, &[1.5, 2.5]), 0.0);
        assert_eq!(sub_41c590(1, 0, &[1.5, 2.5]), 2.5);
        let mut t = [0u32; 8];
        assert_eq!(sub_497df0(&mut t, 1, 2), 8);
        assert_eq!(t[4], 1);
        let mut f = 0u32;
        assert_eq!(sub_4a1460(&mut f), 0);
        assert_eq!(f, 0x005B_866C);
        assert!(sub_4a33e0(true, 4, 2, 1));
        assert!(!sub_4a33e0(false, 4, 2, 1));
        assert!(!sub_4a33e0(true, 0, 2, 1));
        assert!(!sub_4a33e0(true, 4, 1, 1));
        assert!(!sub_4a33e0(true, 4, 2, 0));
        assert!(sub_4d1c40(0));
        assert!(!sub_4d1c40(18));
        assert!(!sub_4d1c40(39));
        assert!(!sub_4d1c40(49));
        assert!(!sub_4d1c40(2));
        assert_eq!(sub_4e5530(0, 1, 7), 0);
        assert_eq!(sub_4e5530(1, 0, 7), 0);
        assert_eq!(sub_4e5530(1, 1, 7), 7);
        let mut field = 0u32;
        assert_eq!(sub_4e55e0(0, 1, &mut field), 0);
        assert_eq!(sub_4e55e0(1, 1, &mut field), 1);
        assert_eq!(field, 1);
        let mut t32 = [5u32, 0, 2];
        assert_eq!(sub_4ea5b0(&mut t32, 1), 1);
        assert_eq!(t32[1], 1);
        assert_eq!(sub_4ea5b0(&mut t32, 1), 0);
        assert_eq!(t32[1], 0);
        assert!(sub_5135e0(0x30));
        assert!(sub_5135e0(0x39));
        assert!(sub_5135e0(45));
        assert!(sub_5135e0(43));
        assert!(!sub_5135e0(0x3A));
        assert_eq!(sub_517470(&[4, 5, 6], 2), 6);
        assert_eq!(sub_4c6bf0(1, &[8, 9]), 9);
        assert_eq!(sub_4c7080(0, &[8, 9]), 8);
    }

    #[test]
    fn layouts_cycles_and_state_copy_helpers_match_decompile() {
        let mut a = [0u32; 23];
        a[6] = 11;
        a[7] = 12;
        assert_eq!(sub_4ab420(&mut a), 0);
        assert_eq!((a[20], a[19], a[22], a[21]), (11, 12, 50, 50));
        sub_4ad630(&mut a);
        assert_eq!((a[20], a[19], a[22], a[21]), (1, 12, 27, 30));
        let (mut g50, mut g54) = (0.0f32, 0.0f32);
        assert_eq!(sub_4b2700(1.5, 2.5, &mut g50, &mut g54), 1.5f32.to_bits());
        assert_eq!((g50, g54), (1.5, 2.5));
        assert!(sub_4c14e0(7, 7, 0, 0, 1));
        assert!(!sub_4c14e0(0, 7, 0, 0, 1));
        assert!(!sub_4c14e0(7, 7, -1, 0, 1));
        let (mut a, mut b, mut c, mut d) = (0u32, 0u32, 0u32, 0u32);
        assert_eq!(sub_4c1530(7, &mut a, &mut b, &mut c, &mut d), 7);
        assert_eq!((a, b, c, d), (7, 1, 0, 0));
        let mut a75 = [0u32; 75];
        a75[6] = 30;
        a75[7] = 20;
        a75[73] = 73;
        a75[74] = 5;
        sub_4e6320(&mut a75);
        assert_eq!((a75[20], a75[19], a75[22], a75[21]), (30, 4, 21, 73));
        let mut a4 = [0u32; 4];
        assert_eq!(sub_519f60(&mut a4, 1, 2, 3, 4), 4);
        assert_eq!(a4, [1, 3, 2, 4]);
        let mut a8 = [0u32; 8];
        assert_eq!(sub_519ff0(&mut a8, 1, 2, 3, 4), 4);
        assert_eq!(&a8[4..], &[1, 3, 2, 4]);
        let (mut o1, mut o2, mut o4, mut o3) = (0u32, 0u32, 0u32, 0u32);
        assert_eq!(
            sub_51a080(&mut o1, &mut o2, &mut o4, &mut o3, 11, 22, 33, 44),
            44
        );
        assert_eq!((o1, o2, o4, o3), (11, 22, 33, 44));
        let mut a46 = [0u32; 46];
        a46[6] = 1;
        a46[7] = 2;
        a46[44] = 3;
        a46[45] = 4;
        assert_eq!(sub_51b1c0(&mut a46), 0);
        assert_eq!((a46[20], a46[19], a46[22], a46[21]), (1, 2, 4, 3));
        let mut word = 0u16;
        let mut dst = [0u8; 20];
        let src = [0x5Au8; 20];
        sub_51b460(&mut word, &mut dst, &src);
        assert_eq!((word, dst), (1, src));
        let mut dst2 = [0u8; 20];
        sub_51b460(&mut word, &mut dst2, &[0u8; 20]);
        assert_eq!(dst2, [0u8; 20]);
    }
}
