//! Hundred-and-seventeenth small batch: signed-index callback dispatch and slot clear.

/// `sub_46E9D0`: v=(i16)index; v>=0 → call vtable+32(obj) (side effect omitted),
/// clear dword_6884CC[34*v]=0, return17*v; negative→return v.
pub fn sub_46e9d0(index: i32, slots: &mut [u32]) -> i32 {
    let v = (index as i16) as i32;
    if v >= 0 {
        slots[34 * v as usize] = 0;
        17 * v
    } else {
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signed_index_callback_and_slot_clear_match_decompile() {
        let mut slots = [9u32; 120];
        assert_eq!(sub_46e9d0(2, &mut slots), 34);
        assert_eq!(slots[68], 0);
        assert_eq!(slots[67], 9);
        let mut slots = [9u32; 120];
        assert_eq!(sub_46e9d0(-1, &mut slots), -1);
        assert!(slots.iter().all(|&x| x == 9));
        assert_eq!(sub_46e9d0(0, &mut slots), 0);
        assert_eq!(slots[0], 0);
        assert_eq!(sub_46e9d0(0x8000, &mut slots), -32768);
        assert_eq!(slots[0], 0);
    }
}
