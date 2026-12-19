//! Hundred-and-twenty-third small batch: DirectDraw handle wrapper, file probe, cursor coords.

/// `sub_54F3C0`: lpDD[1]=a1, lpDD[0]=0, DirectDrawCreate result fills lpDD[0],
/// increment counter, return lpDD[0].
pub fn sub_54f3c0(a1: u32, api_handle: Option<u32>, counter: &mut u32, out: &mut [u32; 2]) -> i32 {
    out[1] = a1;
    out[0] = 0;
    out[0] = api_handle.unwrap_or(0);
    *counter += 1;
    out[0] as i32
}
/// `sub_4501E0`: fopen probe succeeds→close and return1; fails→0.
pub fn sub_4501e0(file_open_succeeded: bool) -> i32 {
    i32::from(file_open_succeeded)
}
/// `sub_54DCE0`: X=(a2,a3); if ClientToScreen succeeds add offset, else keep
/// original coords; returns final screen coordinates (SetCursor return omitted).
pub fn sub_54dce0(a2: i32, a3: i32, convert_success: bool, offset: (i32, i32)) -> (i32, i32) {
    if convert_success {
        (a2.wrapping_add(offset.0), a3.wrapping_add(offset.1))
    } else {
        (a2, a3)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn directdraw_probe_and_cursor_coords_match_decompile() {
        let mut out = [9u32; 2];
        let mut count = 9u32;
        assert_eq!(sub_54f3c0(55, Some(77), &mut count, &mut out), 77);
        assert_eq!((out, count), ([77, 55], 10));
        assert_eq!(sub_54f3c0(55, None, &mut count, &mut out), 0);
        assert_eq!((out, count), ([0, 55], 11));
        assert_eq!(sub_4501e0(true), 1);
        assert_eq!(sub_4501e0(false), 0);
        assert_eq!(sub_54dce0(10, 20, true, (-5, 7)), (5, 27));
        assert_eq!(sub_54dce0(10, 20, false, (-5, 7)), (10, 20));
    }
}
