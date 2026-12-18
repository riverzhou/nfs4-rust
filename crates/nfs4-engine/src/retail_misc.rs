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
}
