//! Twenty-fourth small batch: float compare, viewport state and list lookups.

/// `sub_50FC00`: float comparison returning -1/0/1.
pub fn sub_50fc00(a1: f32, a2: f32) -> i32 {
    if a1 > a2 {
        -1
    } else if a1 < a2 {
        1
    } else {
        0
    }
}
/// `sub_560320`: set viewport-pair globals; return old dword_5C39CC.
#[allow(clippy::too_many_arguments)]
pub fn sub_560320(
    a1: u32,
    a2: u32,
    g39c8: u32,
    g39cc: u32,
    g39d0: &mut u32,
    g39d4: &mut u32,
    g39d8: &mut u32,
    g39dc: &mut u32,
) -> u32 {
    *g39d0 = a1;
    *g39d8 = g39c8.wrapping_add(a1);
    *g39d4 = a2;
    *g39dc = g39cc.wrapping_add(a2);
    g39cc
}
/// `sub_4A2860`: optionally set string pointer and resync two shadow globals.
pub fn sub_4a2860(
    d72b818: u32,
    ptr: u32,
    d72928c: &mut u32,
    d72b848: u32,
    d72b850: &mut u32,
    d72b84c: u32,
    d72b854: &mut u32,
) -> i32 {
    let mut v1 = 0;
    if d72b818 != 0 {
        *d72928c = ptr;
        v1 = 9;
    }
    if d72b848 != *d72b850 {
        *d72b850 = d72b848;
    }
    if d72b84c != *d72b854 {
        *d72b854 = d72b84c;
    }
    v1
}
/// `sub_4A4C50`: search count[a1] stride693 entries; return offset 44352*a1+2772*i.
pub fn sub_4a4c50(a1: usize, a2: u32, counts: &[u32], values: &[u32]) -> Option<usize> {
    for i in 0..counts[a1] as usize {
        if values[11088 * a1 + 693 * i] == a2 {
            return Some(44352 * a1 + 2772 * i);
        }
    }
    None
}
/// `sub_54F8C0`: return hWnd global.
pub fn sub_54f8c0(value: u32) -> u32 {
    value
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn float_compare_viewport_and_shadow_sync_match_decompile() {
        assert_eq!(sub_50fc00(2.0, 1.0), -1);
        assert_eq!(sub_50fc00(1.0, 2.0), 1);
        assert_eq!(sub_50fc00(1.0, 1.0), 0);
        let (mut d0, mut d4, mut d8, mut dc) = (0u32, 0u32, 0u32, 0u32);
        assert_eq!(
            sub_560320(11, 22, 100, 200, &mut d0, &mut d4, &mut d8, &mut dc),
            200
        );
        assert_eq!((d0, d4, d8, dc), (11, 22, 111, 222));
        let (mut p, mut a50, mut a54) = (0u32, 0u32, 0u32);
        assert_eq!(sub_4a2860(0, 0x1111, &mut p, 7, &mut a50, 8, &mut a54), 0);
        assert_eq!((p, a50, a54), (0, 7, 8));
        assert_eq!(sub_4a2860(1, 0x1111, &mut p, 9, &mut a50, 10, &mut a54), 9);
        assert_eq!((p, a50, a54), (0x1111, 9, 10));
    }

    #[test]
    fn list_offset_and_window_getter_match_decompile() {
        let counts = [2u32, 1];
        let mut values = vec![0u32; 11088 * 2 + 693 * 2];
        values[693] = 77;
        assert_eq!(sub_4a4c50(0, 77, &counts, &values), Some(2772));
        assert_eq!(sub_4a4c50(0, 78, &counts, &values), None);
        assert_eq!(sub_4a4c50(1, 0, &counts, &values), Some(44352));
        assert_eq!(sub_54f8c0(0x1234_5678), 0x1234_5678);
    }
}
