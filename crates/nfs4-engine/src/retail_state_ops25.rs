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
/// `sub_43C660`: choose lanes by 7C4BEC; if flag6!=0 return ptr8 else fallback.
pub fn sub_43c660(
    a1: u8,
    d7c4bec: u32,
    has_lane: &[bool; 2],
    flag6: &[u8; 2],
    ptr8: &[u32; 2],
    fallback: u32,
) -> u32 {
    let lane = if d7c4bec == 1 { usize::from(a1 & 1) } else { 0 };
    if has_lane[lane] && flag6[lane] != 0 {
        ptr8[lane]
    } else {
        fallback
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
        let has = [true, true];
        let flag = [0u8, 1];
        let ptr = [10u32, 20];
        assert_eq!(sub_43c660(3, 1, &has, &flag, &ptr, 99), 20);
        assert_eq!(sub_43c660(3, 0, &has, &flag, &ptr, 99), 99);
        assert_eq!(sub_43c660(0, 1, &has, &flag, &ptr, 99), 99);
        let values = [11u32, 22, 33];
        let mut sel = 0usize;
        let mut out = 0u32;
        assert_eq!(sub_477540(22, &values, 3, &mut sel, &mut out), 22);
        assert_eq!((sel, out), (1, 22));
        assert_eq!(sub_477540(44, &values, 3, &mut sel, &mut out), 22);
        assert_eq!((sel, out), (1, 22));
    }
}
