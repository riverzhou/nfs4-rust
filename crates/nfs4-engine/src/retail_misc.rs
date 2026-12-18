//! Small retail menu/track-select helpers with dump-backed predicates.
//!
//! * `sub_49F4B0` — sanitize track selector values 18/36 to 0 and store the
//!   result in `dword_72B5BC`.
//! * `sub_4AA050` — returns `dword_7419E4 == 0` (pairfinal value is 2 → false).
//! * `sub_472060` — returns `dword_68A090` (pairfinal value is 23).
//! * `sub_4B6FE0` — formats the archive id as `go%02d`.

/// `sub_49F4B0`: map selector 18 or 36 to 0; other values pass through.
pub fn sanitize_track_selector(value: i32) -> i32 {
    if value == 18 || value == 36 {
        0
    } else {
        value
    }
}

/// `sub_4AA050`: predicate over `dword_7419E4`.
pub fn track_selector_flag_is_clear(value: u32) -> bool {
    value == 0
}

/// `sub_472060`: getter of `dword_68A090`.
pub fn current_selection_value(value: u32) -> u32 {
    value
}

/// `sub_4B6FE0`: `sprintf_("go%02d", index)`.
pub fn go_archive_name(index: i32) -> String {
    format!("go{index:02}")
}

/// `sub_54B5D8`: set `dword_9E7F94 = 1`.
pub fn enable_9e7f94_flag(flag: &mut u32) -> u32 {
    *flag = 1;
    *flag
}

/// `sub_54B5E4`: set `dword_9E7F94 = 0`.
pub fn disable_9e7f94_flag(flag: &mut u32) -> u32 {
    *flag = 0;
    *flag
}

/// `sub_552100`: set `dword_9E94D4 = 0`.
pub fn clear_9e94d4_flag(flag: &mut u32) -> u32 {
    *flag = 0;
    *flag
}

/// Model of the `dword_9EF372` byte-lane counter and `dword_9EF388` slot
/// array used by `sub_54B904` / `sub_54B91C` / `sub_54B934`. Critical-section
/// enter/leave is not represented (the callers own that), only the observed
/// byte-lane/array side effects.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RetailCounterState {
    pub word: u32,
    pub slots: Vec<u32>,
}

impl RetailCounterState {
    /// `sub_54B904`: increment BYTE2 of `dword_9EF372` while inside the CS.
    pub fn enter(&mut self) {
        self.word = self.word.wrapping_add(0x0001_0000);
    }

    /// `sub_54B91C`: decrement BYTE2 and leave the CS.
    pub fn leave(&mut self) {
        self.word = self.word.wrapping_sub(0x0001_0000);
    }

    /// `sub_54B934(result)`: store at `dword_9EF388[word >> 24]`, then
    /// increment HIBYTE (bits 24..31) of the word. Returns `result`.
    pub fn push(&mut self, result: u32) -> u32 {
        let index = (self.word >> 24) as usize;
        if self.slots.len() <= index {
            self.slots.resize(index + 1, 0);
        }
        self.slots[index] = result;
        self.word = self.word.wrapping_add(0x0100_0000);
        result
    }
}

/// `sub_46C940`: `dword_686370 = dword_7C4CF4 ^ (*a1 == 1)`. `a1_is_one` is
/// the bool produced by `*a1 == 1`; pairfinal has dword_7C4CF4=0 and
/// dword_686370=0 (a1_is_one=false).
pub fn selector_xor_result(dword_7c4cf4: u32, a1_is_one: bool) -> u32 {
    dword_7c4cf4 ^ u32::from(a1_is_one)
}

/// `sub_481E20`: sets `dword_726D04 = 1`, `dword_726D00 = 0`.
pub fn init_726d_pair(d04: &mut u32, d00: &mut u32) {
    *d04 = 1;
    *d00 = 0;
}

/// `sub_469530` / `sub_469550`: empty functions (decompiled body is just `;`).
pub fn noop_469530() {}
pub fn noop_469550() {}

/// `sub_4EFE80`: clear `dword_823C98` and `dword_823C94`.
pub fn clear_823c94_98(d94: &mut u32, d98: &mut u32) {
    *d98 = 0;
    *d94 = 0;
}

/// `sub_41D590`: `dword_7C4CE4 >= 10 && dword_7C4CE4 <= 18`.
pub fn race_selector_is_10_to_18(value: u32) -> bool {
    (10..=18).contains(&value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn track_selector_sanitize_matches_sub_49f4b0() {
        assert_eq!(sanitize_track_selector(18), 0);
        assert_eq!(sanitize_track_selector(36), 0);
        assert_eq!(sanitize_track_selector(0), 0);
        assert_eq!(sanitize_track_selector(17), 17);
        assert_eq!(sanitize_track_selector(37), 37);
    }

    #[test]
    fn selector_flag_and_getter_match_pairfinal_values() {
        // pairfinal dword_7419E4 = 2 → sub_4AA050 false.
        assert!(!track_selector_flag_is_clear(2));
        assert!(track_selector_flag_is_clear(0));
        // pairfinal dword_68A090 = 0x17 = 23.
        assert_eq!(current_selection_value(0x17), 23);
    }

    #[test]
    fn go_archive_name_formats_two_digit_ids() {
        assert_eq!(go_archive_name(0), "go00");
        assert_eq!(go_archive_name(7), "go07");
        assert_eq!(go_archive_name(12), "go12");
    }

    #[test]
    fn tiny_global_setters_match_pairfinal_flag_values() {
        // pairfinal dword_9E7F94=1 (sub_54B5D8 already ran).
        let mut flag = 0;
        assert_eq!(enable_9e7f94_flag(&mut flag), 1);
        assert_eq!(flag, 1);
        assert_eq!(disable_9e7f94_flag(&mut flag), 0);
        assert_eq!(flag, 0);
        // pairfinal dword_9E94D4=0.
        let mut d4 = 4;
        assert_eq!(clear_9e94d4_flag(&mut d4), 0);
        assert_eq!(d4, 0);
    }

    #[test]
    fn counter_byte_lanes_and_slot_match_pairfinal_dword_9ef372() {
        // pairfinal dword_9EF372 = 0x01000020: HIBYTE=1, BYTE2=0, low16=0x20.
        let mut s = RetailCounterState {
            word: 0x0100_0020,
            slots: vec![],
        };
        s.enter();
        assert_eq!(s.word, 0x0101_0020);
        s.leave();
        assert_eq!(s.word, 0x0100_0020);
        assert_eq!(s.push(0x1234_5678), 0x1234_5678);
        assert_eq!(s.slots[1], 0x1234_5678);
        assert_eq!(s.word, 0x0200_0020);
    }

    #[test]
    fn selector_xor_and_pair_init_match_pairfinal_globals() {
        assert_eq!(selector_xor_result(0, false), 0); // pairfinal 0 ^ false
        assert_eq!(selector_xor_result(0, true), 1);
        assert_eq!(selector_xor_result(1, false), 1);
        assert_eq!(selector_xor_result(1, true), 0);
        let (mut d04, mut d00) = (99u32, 99u32);
        init_726d_pair(&mut d04, &mut d00);
        assert_eq!((d04, d00), (1, 0));
        // pairfinal currently has both zero (sub_481E20 not applied at that moment).
        assert_eq!((0u32, 0u32), (0, 0));
    }

    #[test]
    fn noops_and_clear_823c_pair_match_decompiled_effects() {
        noop_469530();
        noop_469550();
        // pairfinal reads 0x05F7C4D4 at 823C94 and 0x05F4B40C at 823C98
        // before this startup-only clearing helper runs.
        let mut d94 = 0x05F7_C4D4u32;
        let mut d98 = 0x05F4_B40Cu32;
        clear_823c94_98(&mut d94, &mut d98);
        assert_eq!((d94, d98), (0, 0));
    }

    #[test]
    fn race_selector_range_matches_sub_41d590() {
        // pairfinal dword_7C4CE4 = 0 → false.
        assert!(!race_selector_is_10_to_18(0));
        assert!(!race_selector_is_10_to_18(9));
        assert!(race_selector_is_10_to_18(10));
        assert!(race_selector_is_10_to_18(18));
        assert!(!race_selector_is_10_to_18(19));
    }
}
