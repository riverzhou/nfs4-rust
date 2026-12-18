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
}
