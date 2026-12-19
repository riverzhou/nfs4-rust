//! Hundred-and-thirty-ninth small batch: mode to flag-bit mapper.

/// `sub_4A44D0`: a1==1→240,flags|=8; a1==2→240,flags|=0x10;
/// a1==3→240,flags|=0x20; other values return0 without flag change.
pub fn sub_4a44d0(a1: u32, dword_7c480c: &mut u32) -> i32 {
    match a1 {
        1 => {
            *dword_7c480c |= 8;
            240
        }
        2 => {
            *dword_7c480c |= 0x10;
            240
        }
        3 => {
            *dword_7c480c |= 0x20;
            240
        }
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mode_to_flag_bit_mapper_matches_decompile() {
        let mut f = 0x1234_5600u32;
        assert_eq!(sub_4a44d0(1, &mut f), 240);
        assert_eq!(f, 0x1234_5608);
        assert_eq!(sub_4a44d0(2, &mut f), 240);
        assert_eq!(f, 0x1234_5618);
        assert_eq!(sub_4a44d0(3, &mut f), 240);
        assert_eq!(f, 0x1234_5638);
        let mut f = 0x1234_5600u32;
        assert_eq!(sub_4a44d0(0, &mut f), 0);
        assert_eq!(f, 0x1234_5600);
        assert_eq!(sub_4a44d0(4, &mut f), 0);
        assert_eq!(f, 0x1234_5600);
    }
}
