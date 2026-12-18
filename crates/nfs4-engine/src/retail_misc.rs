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
}
