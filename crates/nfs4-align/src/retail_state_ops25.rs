//! Twenty-fifth small batch: state-range predicates, slot search and list select.

/// `sub_418D60`: count entries with flag1448&4==0 and field1668==4.
pub fn sub_418d60(entries: &[(u8, u32)]) -> i32 {
    let mut v2 = 0;
    for &(flag1448, field1668) in entries {
        if flag1448 & 4 == 0 && field1668 == 4 {
            v2 += 1;
        }
    }
    v2
}
/// `sub_418DC0`: when 7C4CD4 is 0 or 2, check 10 packed dword thresholds.
pub fn sub_418dc0(
    d7c4cd4: u32,
    vals1384: &[i32; 4],
    vals1368: &[i32; 4],
    f1404: i32,
    f1400: i32,
) -> i32 {
    if d7c4cd4 != 0 && d7c4cd4 != 2 {
        return 0;
    }
    let mut v2 = 0;
    for i in 0..4 {
        if vals1384[i] > 1_053_609_165 {
            v2 = 1;
        }
        if vals1368[i] > 1_053_609_165 {
            v2 = 1;
        }
    }
    if f1404 > 1_056_964_608 {
        v2 = 1;
    }
    if f1400 > 1_056_964_608 {
        return 1;
    }
    v2
}
/// `sub_41D9E0`: selector-specific field248 ranges.
pub fn sub_41d9e0(d7c4ce4: u32, field248: i32) -> bool {
    (d7c4ce4 == 15 && (1100..=1485).contains(&field248))
        || (d7c4ce4 == 12 && ((800..=905).contains(&field248) || (219..=338).contains(&field248)))
        || (d7c4ce4 == 16 && (280..=380).contains(&field248))
}
/// `sub_43C660` (`0x0043C660`): choose the local player/control lane object.
/// `lane = dword_7C4BEC == 1 ? a1 & 1 : 0`; `lane_ptr = dword_661950[lane]`;
/// `inner = *(u32*)(lane_ptr + 8)`; if `*(u8*)(inner + 6) != 0` return inner,
/// else return `dword_661A88[0]`.  Retail has no null guard: `None` marks the
/// missing-lane-pointer precondition rather than inventing a fallback branch.
pub fn sub_43c660(
    a1: u8,
    d7c4bec: u32,
    slot_ptrs: &[u32; 2],
    inner_ptrs: &[u32; 2],
    inner_flag6: &[u8; 2],
    fallback: u32,
) -> Option<u32> {
    let lane = if d7c4bec == 1 { usize::from(a1 & 1) } else { 0 };
    if slot_ptrs[lane] == 0 || inner_ptrs[lane] == 0 {
        return None;
    }
    if inner_flag6[lane] != 0 {
        Some(inner_ptrs[lane])
    } else {
        Some(fallback)
    }
}
/// `sub_477540`: search values[0..count] for a1, remember index in selected and
/// return/copy values[selected].
pub fn sub_477540(
    a1: u32,
    values: &[u32],
    count: usize,
    selected: &mut usize,
    output: &mut u32,
) -> u32 {
    for i in 0..count {
        if a1 == values[i] {
            *selected = i;
            break;
        }
    }
    let result = values[*selected];
    *output = result;
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn range_predicates_and_counters_match_decompile() {
        let entries = [(0u8, 4), (4, 4), (0, 5), (0, 4)];
        assert_eq!(sub_418d60(&entries), 2);
        let z = [0i32; 4];
        assert_eq!(sub_418dc0(1, &z, &z, 0, 0), 0);
        assert_eq!(sub_418dc0(1, &z, &z, 0, 0), 0);
        assert_eq!(sub_418dc0(0, &z, &z, 0, 0), 0);
        let mut a = [0i32; 4];
        a[2] = 1_053_609_166;
        assert_eq!(sub_418dc0(0, &a, &z, 0, 0), 1);
        let mut b = [0i32; 4];
        b[0] = 1_053_609_166;
        assert_eq!(sub_418dc0(2, &z, &b, 0, 0), 1);
        assert_eq!(sub_418dc0(0, &z, &z, 1_056_964_609, 0), 1);
        assert_eq!(sub_418dc0(0, &z, &z, 0, 1_056_964_609), 1);
        assert!(!sub_41d9e0(15, 1099));
        assert!(sub_41d9e0(15, 1100));
        assert!(sub_41d9e0(15, 1485));
        assert!(!sub_41d9e0(15, 1486));
        assert!(sub_41d9e0(12, 800));
        assert!(sub_41d9e0(12, 338));
        assert!(!sub_41d9e0(12, 700));
        assert!(sub_41d9e0(16, 280));
        assert!(sub_41d9e0(16, 380));
        assert!(!sub_41d9e0(16, 381));
    }

    #[test]
    fn lane_select_and_list_search_match_decompile() {
        let slots = [1u32, 2];
        let inner = [10u32, 20];
        let flag = [0u8, 1];
        assert_eq!(sub_43c660(3, 1, &slots, &inner, &flag, 99), Some(20));
        assert_eq!(sub_43c660(3, 0, &slots, &inner, &flag, 99), Some(99));
        assert_eq!(sub_43c660(0, 1, &slots, &inner, &flag, 99), Some(99));
        // Retail dereferences dword_661950[1] without a guard; a null lane
        // slot is an unrepresentable precondition (None), not a fallback.
        let missing = [1u32, 0];
        assert_eq!(sub_43c660(1, 1, &missing, &inner, &flag, 99), None);
        // lane1 with flag6 set returns its inner pointer.
        let both = [0u8, 1];
        assert_eq!(sub_43c660(1, 1, &slots, &inner, &both, 99), Some(20));
        // Round596 dump: 7C4BEC=0, 661950=[0x65B030,0], inner0=0x661D98,
        // flag6[0]=1 (0x661D98+6 byte = 1) -> inner0 for all a1.
        let dumped_slots = crate::retail_dump_align596_q::R596Q_43C660_661950;
        let dumped_inner = crate::retail_dump_align596_q::R596Q_43C660_INNER;
        let dumped_flag = crate::retail_dump_align596_q::R596Q_43C660_FLAG6;
        let fallback = crate::retail_dump_align596_q::R596Q_43C660_FALLBACK;
        assert_eq!(dumped_slots, [0x0065_B030, 0]);
        assert_eq!(dumped_inner[0], 0x0066_1D98);
        assert_eq!(dumped_flag[0], 1);
        assert_eq!(fallback, 0x0066_1D98);
        for a1 in [0u8, 1, 0xFF] {
            assert_eq!(
                sub_43c660(
                    a1,
                    crate::retail_dump_align596_q::R596Q_43C660_7C4BEC,
                    &dumped_slots,
                    &dumped_inner,
                    &dumped_flag,
                    fallback
                ),
                Some(0x0066_1D98)
            );
        }
        let values = [11u32, 22, 33];
        let mut sel = 0usize;
        let mut out = 0u32;
        assert_eq!(sub_477540(22, &values, 3, &mut sel, &mut out), 22);
        assert_eq!((sel, out), (1, 22));
        assert_eq!(sub_477540(44, &values, 3, &mut sel, &mut out), 22);
        assert_eq!((sel, out), (1, 22));
    }
}
