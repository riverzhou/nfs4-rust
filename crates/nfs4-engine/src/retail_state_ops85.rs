//! Eighty-fifth small batch: guarded slot write and global mode-pointer swap.

/// `sub_5754D0`: if slot pointer exists write a2 through it (delay/critical
/// section omitted); returns whether a slot was written.
pub fn sub_5754d0(a1: usize, a2: u32, slots: &mut [Option<u32>]) -> bool {
    if let Some(v) = slots[a1].as_mut() {
        *v = a2;
        true
    } else {
        false
    }
}
/// `sub_580510`: set global=dword if a1!=0 else clear; returns a1 (0).
pub fn sub_580510(a1: u32, global: &mut u32) -> u32 {
    if a1 != 0 {
        *global = a1;
        a1
    } else {
        *global = 0;
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guarded_slot_write_and_global_swap_match_decompile() {
        let mut slots = [None, Some(5u32), None];
        assert!(!sub_5754d0(0, 77, &mut slots));
        assert_eq!(slots, [None, Some(5), None]);
        assert!(sub_5754d0(1, 77, &mut slots));
        assert_eq!(slots[1], Some(77));
        assert!(!sub_5754d0(2, 88, &mut slots));
        let mut g = 9u32;
        assert_eq!(sub_580510(123, &mut g), 123);
        assert_eq!(g, 123);
        assert_eq!(sub_580510(0, &mut g), 0);
        assert_eq!(g, 0);
    }
}
