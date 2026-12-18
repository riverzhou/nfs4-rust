//! `sub_5474D8` six-limb accumulating counter and `sub_54B9B0` timer wrapper.
//!
//! Memory order from high to low is
//!   `dword_5C3A68(F), 6C(E), 70(D), 74(C), 78(B), 7C(A)`.
//! One call adds `A..E` upward with carries, then increments A through E with
//! short-circuit carry into `F`, and returns the low 32 bits of F.
//! `sub_54B9B0` returns `(u16)result * flt_5AA0F4` as double, where the
//! pairfinal constant is 0x37800000 = 1/65536.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetailCounter {
    pub f68: u32,
    pub e6c: u32,
    pub d70: u32,
    pub c74: u32,
    pub b78: u32,
    pub a7c: u32,
}

impl RetailCounter {
    /// Values read from pairfinal.full.bin at 0x5C3A68..0x5C3A7C.
    pub const PAIRFINAL: Self = Self {
        f68: 0xA3A2_6D33,
        e6c: 0x769B_4B7A,
        d70: 0x2ABC_21F6,
        c74: 0x87A7_7371,
        b78: 0x65BC_AE5A,
        a7c: 0x74BE_D075,
    };

    /// `sub_5474D8`: one counter step, returning low 32 bits of the new f68.
    pub fn step(&mut self) -> u32 {
        let mut s = u64::from(self.b78) + u64::from(self.a7c);
        self.b78 = s as u32;
        let mut carry = s >> 32;
        s = u64::from(self.c74) + u64::from(self.b78) + carry;
        self.c74 = s as u32;
        carry = s >> 32;
        s = u64::from(self.d70) + u64::from(self.c74) + carry;
        self.d70 = s as u32;
        carry = s >> 32;
        s = u64::from(self.e6c) + u64::from(self.d70) + carry;
        self.e6c = s as u32;
        carry = s >> 32;
        s = u64::from(self.f68) + u64::from(self.e6c) + carry;
        self.f68 = s as u32;

        // ++a7c, and only on wrap continue incrementing upward.
        self.a7c = self.a7c.wrapping_add(1);
        if self.a7c == 0 {
            self.b78 = self.b78.wrapping_add(1);
            if self.b78 == 0 {
                self.c74 = self.c74.wrapping_add(1);
                if self.c74 == 0 {
                    self.d70 = self.d70.wrapping_add(1);
                    if self.d70 == 0 {
                        self.e6c = self.e6c.wrapping_add(1);
                        if self.e6c == 0 {
                            self.f68 = self.f68.wrapping_add(1);
                        }
                    }
                }
            }
        }
        self.f68
    }

    /// `sub_54B9B0`: advance the counter and return its low 16 bits scaled by
    /// the pairfinal constant 1/65536 as double.
    pub fn timer(&mut self) -> f64 {
        let r = self.step() as u16;
        f64::from(r) * f64::from(f32::from_bits(0x3780_0000))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sub_5474d8_step_matches_pairfinal_snapshot_arithmetic() {
        let mut c = RetailCounter::PAIRFINAL;
        assert_eq!(c.step(), 0xA71C_CCE5);
        assert_eq!(c.a7c, 0x74BE_D076);
        assert_eq!(c.b78, 0xDA7B_7ECF);
        assert_eq!(c.c74, 0x6222_F240);
        assert_eq!(c.d70, 0x8CDF_1437);
        assert_eq!(c.e6c, 0x037A_5FB1);
        assert_eq!(c.f68, 0xA71C_CCE5);
    }

    #[test]
    fn sub_54b9b0_timer_matches_pairfinal_scale() {
        let mut c = RetailCounter::PAIRFINAL;
        assert_eq!(f32::from_bits(0x3780_0000), 1.0 / 65536.0);
        assert_eq!(c.timer(), 52453.0 / 65536.0);
        assert_eq!(c.f68, 0xA71C_CCE5);
    }
}
