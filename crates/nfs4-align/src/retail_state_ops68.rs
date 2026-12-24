//! Sixty-eighth small batch: timer cache field, member removal, and counter windows.

/// `sub_406F40`: field672 = object2084 / 1.0 / object2084+20 / 0 by flags.
pub fn sub_406f40(ptr_present: bool, byte496: u8, target2084: f32, global5cbc40: i32) -> f32 {
    if ptr_present {
        if byte496 & 4 != 0 {
            target2084
        } else if global5cbc40 > 5 {
            1.0
        } else {
            target2084 + 20.0
        }
    } else {
        0.0
    }
}
/// `sub_401AA0`: remove first member==a1 by shifting following left; decrement
/// count and zero last slot. If not found, only drops last slot. Returns new count.
pub fn sub_401aa0(a1: u32, count: &mut u32, items: &mut [u32]) -> i32 {
    let mut found = false;
    let n = *count as usize;
    for i in 0..n {
        if !found {
            if items[i] == a1 {
                found = true;
            }
        } else {
            items[i - 1] = items[i];
        }
    }
    *count -= 1;
    items[*count as usize] = 0;
    *count as i32
}
/// `sub_41A180`: special counter decrement or window-based +40 to one of two counters.
#[allow(clippy::too_many_arguments)]
pub fn sub_41a180(
    byte504: u8,
    flag7c4cf0: u32,
    mode7c4ce4: u32,
    f248: i32,
    f1476: i32,
    row_a68: i32,
    row_a72: i32,
    row_s68: i32,
    row_s72: i32,
    counter8c: &mut i32,
    counter94: &mut i32,
) {
    if byte504 & 1 != 0 && flag7c4cf0 == 0 && mode7c4ce4 == 16 && f248 > 294 && f248 < 361 {
        *counter8c -= 40;
    } else if (7 - row_a68 > f1476 || row_a72 + 6 < f1476)
        && 7 - row_s68 <= f1476
        && row_s72 + 6 >= f1476
    {
        if f1476 >= 7 {
            *counter8c += 40;
        } else {
            *counter94 += 40;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cached_field_and_member_removal_match_decompile() {
        assert_eq!(sub_406f40(false, 0, 5.0, 6), 0.0);
        assert_eq!(sub_406f40(true, 4, 5.0, 6), 5.0);
        assert_eq!(sub_406f40(true, 0, 5.0, 6), 1.0);
        assert_eq!(sub_406f40(true, 0, 5.0, 5), 25.0);
        let mut items = [5u32, 7, 9, 4];
        let mut count = 4u32;
        assert_eq!(sub_401aa0(7, &mut count, &mut items), 3);
        assert_eq!((count, items), (3, [5, 9, 4, 0]));
        let mut items = [5u32, 7, 9, 4];
        let mut count = 4u32;
        assert_eq!(sub_401aa0(99, &mut count, &mut items), 3);
        assert_eq!((count, items), (3, [5, 7, 9, 0]));
        let mut items = [5u32, 7];
        let mut count = 2u32;
        assert_eq!(sub_401aa0(5, &mut count, &mut items), 1);
        assert_eq!((count, items), (1, [7, 0]));
    }

    #[test]
    fn counter_windows_match_decompile() {
        let (mut c8, mut c94) = (100i32, 50i32);
        sub_41a180(1, 0, 16, 300, 7, 0, 0, 0, 0, &mut c8, &mut c94);
        assert_eq!((c8, c94), (60, 50));
        let (mut c8, mut c94) = (100i32, 50i32);
        sub_41a180(0, 0, 0, 0, 7, 0, 0, 0, 1, &mut c8, &mut c94);
        assert_eq!((c8, c94), (140, 50));
        let (mut c8, mut c94) = (100i32, 50i32);
        sub_41a180(0, 0, 0, 0, 5, 0, 0, 2, 0, &mut c8, &mut c94);
        assert_eq!((c8, c94), (100, 90));
        let (mut c8, mut c94) = (100i32, 50i32);
        sub_41a180(0, 0, 0, 0, 5, 3, 0, 2, 0, &mut c8, &mut c94);
        assert_eq!((c8, c94), (100, 50));
        let (mut c8, mut c94) = (100i32, 50i32);
        sub_41a180(0, 0, 0, 0, 9, 0, 0, 0, 0, &mut c8, &mut c94);
        assert_eq!((c8, c94), (100, 50));
        let (mut c8, mut c94) = (100i32, 50i32);
        sub_41a180(1, 1, 16, 300, 7, 0, 0, 0, 0, &mut c8, &mut c94);
        assert_eq!((c8, c94), (100, 50));
    }
}
