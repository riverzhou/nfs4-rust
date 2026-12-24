//! Hundred-and-fortieth small batch: signed-index callback outcome to slot flag.

/// `sub_46E960`: v=(i16)index. If v>=0 call vtable+28(obj,1,0) (result supplied):
/// result!=0→slot[34v]=0 else slot[34v]=1; return17v. Negative→return v unchanged.
pub fn sub_46e960(index: i32, callback_result: i32, slots: &mut [u32]) -> i32 {
    let v = (index as i16) as i32;
    if v < 0 {
        return v;
    }
    slots[34 * v as usize] = u32::from(callback_result == 0);
    17 * v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signed_index_callback_outcome_slot_flag_matches_decompile() {
        let mut slots = [9u32; 120];
        assert_eq!(sub_46e960(2, 0, &mut slots), 34);
        assert_eq!(slots[68], 1);
        assert_eq!(sub_46e960(2, 5, &mut slots), 34);
        assert_eq!(slots[68], 0);
        assert_eq!(slots[67], 9);
        let mut slots = [9u32; 120];
        assert_eq!(sub_46e960(-1, 0, &mut slots), -1);
        assert!(slots.iter().all(|&x| x == 9));
        assert_eq!(sub_46e960(0x8000, 0, &mut slots), -32768);
    }
}
