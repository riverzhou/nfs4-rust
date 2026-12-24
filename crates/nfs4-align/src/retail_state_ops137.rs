//! Hundred-and-thirty-seventh small batch: gated reset of 16 word globals plus one dword.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Globals4F7b90 {
    pub d_5b31d4: u32,
    pub w_5b44fe: u16,
    pub w_5b4502: u16,
    pub w_5b44e6: u16,
    pub w_5b4546: u16,
    pub w_5b4748: u16,
    pub w_5b4728: u16,
    pub w_5b45a0: u16,
    pub w_5b45a2: u16,
    pub w_5b45a4: u16,
    pub w_5b4568: u16,
    pub w_5b456a: u16,
    pub w_5b456c: u16,
    pub w_5b44e4: u16,
    pub w_5b4500: u16,
    pub w_5b4504: u16,
    pub w_5b4544: u16,
}
/// `sub_4F7B90`: if dword_825D6C!=0 (enabled), memset(this,0) omitted and reset
/// all listed globals; return1. If disabled original return is undefined; model 0.
pub fn sub_4f7b90(enabled: bool, g: &mut Globals4F7b90) -> i32 {
    if !enabled {
        return 0;
    }
    g.d_5b31d4 = 0;
    g.w_5b44fe = 0;
    g.w_5b4502 = 0;
    g.w_5b44e6 = 0;
    g.w_5b4546 = 0;
    g.w_5b4748 = 1;
    g.w_5b4728 = 0;
    g.w_5b45a0 = 1;
    g.w_5b45a2 = 1;
    g.w_5b45a4 = 0;
    g.w_5b4568 = 0;
    g.w_5b456a = 0;
    g.w_5b456c = 1;
    g.w_5b44e4 = 1;
    g.w_5b4500 = 0;
    g.w_5b4504 = 1;
    g.w_5b4544 = 1;
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gated_global_word_reset_matches_decompile() {
        let mut g = Globals4F7b90 {
            d_5b31d4: 9,
            w_5b44fe: 9,
            w_5b4502: 9,
            w_5b44e6: 9,
            w_5b4546: 9,
            w_5b4748: 9,
            w_5b4728: 9,
            w_5b45a0: 9,
            w_5b45a2: 9,
            w_5b45a4: 9,
            w_5b4568: 9,
            w_5b456a: 9,
            w_5b456c: 9,
            w_5b44e4: 9,
            w_5b4500: 9,
            w_5b4504: 9,
            w_5b4544: 9,
        };
        assert_eq!(sub_4f7b90(false, &mut g), 0);
        assert_eq!(g.d_5b31d4, 9);
        assert_eq!(g.w_5b4748, 9);
        assert_eq!(sub_4f7b90(true, &mut g), 1);
        assert_eq!(g.d_5b31d4, 0);
        for v in [
            g.w_5b44fe, g.w_5b4502, g.w_5b44e6, g.w_5b4546, g.w_5b4728, g.w_5b45a4, g.w_5b4568,
            g.w_5b456a, g.w_5b4500,
        ] {
            assert_eq!(v, 0);
        }
        for v in [
            g.w_5b4748, g.w_5b45a0, g.w_5b45a2, g.w_5b456c, g.w_5b44e4, g.w_5b4504, g.w_5b4544,
        ] {
            assert_eq!(v, 1);
        }
    }
}
