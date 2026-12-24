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

// ===========================================================================
// Round 640 group 5 — observed-state (dump-code oracle) check for 0x46E9D0.
// ===========================================================================
#[cfg(test)]
mod round640_r5_oracle {
    use super::*;

    /// Unicorn executed the dumped `sub_46E9D0` with the two negative words the
    /// dumps contain (7 dumps x 2 = 14 calls): EAX=0xFFFF -> 0xFFFFFFFF and
    /// EAX=0x8000 -> 0xFFFF8000 (movsx word).  0x68844C..+0x1000 stayed
    /// byte-identical (30x136B slot records were already zero); no vtable call.
    pub const R640_R5_46E9D0_ORACLE: [(u32, u32); 2] =
        [(0x0000_FFFF, 0xFFFF_FFFF), (0x0000_8000, 0xFFFF_8000)];
    pub const R640_R5_46E9D0_ORACLE_CALLS: usize = 14;
    pub const R640_R5_46E9D0_ORACLE_CHANGED: usize = 0;

    #[test]
    fn r640_r5_46e9d0_dump_code_oracle_negative_words() {
        assert_eq!(R640_R5_46E9D0_ORACLE_CALLS, 14);
        assert_eq!(R640_R5_46E9D0_ORACLE_CHANGED, 0);
        for &(index, want) in R640_R5_46E9D0_ORACLE.iter() {
            let mut slots = [0u32; 34 * 30];
            assert_eq!(sub_46e9d0(index as i32, &mut slots) as u32, want);
            assert!(slots.iter().all(|&x| x == 0));
        }
        // The positive branch would dereference 689488[v]=0 in every dump.
        assert_eq!(((0xFFFFu32) as i16) as i32, -1);
        assert_eq!(((0x8000u32) as i16) as i32, -32768);
    }
}
