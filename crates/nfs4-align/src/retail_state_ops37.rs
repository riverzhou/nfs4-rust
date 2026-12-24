//! Thirty-seventh small batch: table selection, range scan, char state, word scan.

/// `sub_48E670`: search stride3 id table; if found copy 280-byte row to
/// dst[280*a1..] and return280 else return3*i.
pub fn sub_48e670(a1: usize, a2: u32, ids: &[u32], rows: &[u8], dst: &mut [u8]) -> i32 {
    let mut i = 0usize;
    while ids[3 * i] != 0 && ids[3 * i] != a2 {
        i += 1;
    }
    let result = (3 * i) as i32;
    if ids[3 * i] != 0 {
        dst[280 * a1..280 * a1 + 280].copy_from_slice(&rows[280 * i..280 * i + 280]);
        return 280;
    }
    result
}
fn scan_active_record(root_nonzero: bool, start: i32, kinds: &[u32], values: &[u32]) -> u32 {
    if !root_nonzero {
        return 0;
    }
    let mut i = start.max(0) as usize;
    while kinds[70 * i] != 0 {
        if kinds[70 * i] == 3 {
            return values[70 * i];
        }
        i += 1;
    }
    0
}
/// `sub_492330`: scan from high16 of dword7293A0+22 while kind!=0; kind3→value.
pub fn sub_492330(root_nonzero: bool, start: i32, kinds: &[u32], values: &[u32]) -> u32 {
    scan_active_record(root_nonzero, start, kinds, values)
}
/// `sub_4923B0`: same scan where start is taken from dword72939C+22.
pub fn sub_4923b0(root_nonzero: bool, start: i32, kinds: &[u32], values: &[u32]) -> u32 {
    scan_active_record(root_nonzero, start, kinds, values)
}
/// `sub_49FE20`: if text[*a2]==toupper(a1)+9 advance index and return1 when NUL;
/// else reset index to0. Otherwise returns0.
pub fn sub_49fe20(a1: u8, a2: &mut u32, text: &[u8]) -> i32 {
    let expected = a1.to_ascii_uppercase().wrapping_add(9);
    if text[*a2 as usize] == expected {
        *a2 += 1;
        if text[*a2 as usize] == 0 {
            return 1;
        }
    } else {
        *a2 = 0;
    }
    0
}
/// `sub_47F0E0`: clear words[result]; scan from start cyclic while zero; store/return.
pub fn sub_47f0e0(
    result_index: usize,
    words: &mut [u16; 19],
    start: &mut usize,
    d7c4bec: u32,
    word82650c: u16,
) -> usize {
    words[result_index] = 0;
    if d7c4bec <= 1 || word82650c != 0 {
        let mut i = *start;
        while words[i] == 0 {
            i = (i + 1) % 19;
        }
        *start = i;
        return i;
    }
    result_index
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_copy_and_active_record_scans_match_decompile() {
        let ids = [11u32, 0, 0, 22, 0, 0, 0];
        let mut rows = vec![0u8; 280 * 2];
        rows[280..].fill(0x7A);
        let mut dst = vec![0u8; 280 * 2];
        assert_eq!(sub_48e670(1, 22, &ids, &rows, &mut dst), 280);
        assert_eq!(&dst[280..320], &[0x7Au8; 40]);
        assert_eq!(sub_48e670(1, 33, &ids, &rows, &mut dst), 6);
        let mut kinds = vec![0u32; 70 * 4];
        let mut values = vec![0u32; 70 * 4];
        kinds[0] = 1;
        kinds[70] = 3;
        values[70] = 777;
        kinds[140] = 0;
        assert_eq!(sub_492330(true, 1, &kinds, &values), 777);
        assert_eq!(sub_4923b0(true, 1, &kinds, &values), 777);
        assert_eq!(sub_492330(true, 2, &kinds, &values), 0);
        assert_eq!(sub_4923b0(false, 1, &kinds, &values), 0);
    }

    #[test]
    fn char_progress_and_word_scan_match_decompile() {
        let mut idx = 0u32;
        // 'A' upper + 9 == 'J'
        assert_eq!(sub_49fe20(b'A', &mut idx, b"J\0"), 1);
        assert_eq!(idx, 1);
        let mut idx = 0u32;
        assert_eq!(sub_49fe20(b'A', &mut idx, b"Jx"), 0);
        assert_eq!(idx, 1);
        let mut idx = 0u32;
        assert_eq!(sub_49fe20(b'A', &mut idx, b"xJ"), 0);
        assert_eq!(idx, 0);
        let mut idx = 3u32;
        assert_eq!(sub_49fe20(b'a', &mut idx, b"xxxJx"), 0);
        assert_eq!(idx, 4);
        let mut words = [0u16; 19];
        words[3] = 7;
        words[8] = 9;
        let mut start = 0usize;
        assert_eq!(sub_47f0e0(1, &mut words, &mut start, 1, 0), 3);
        assert_eq!((start, words[1]), (3, 0));
        assert_eq!(sub_47f0e0(3, &mut words, &mut start, 1, 0), 8);
        assert_eq!(sub_47f0e0(2, &mut words, &mut start, 2, 0), 2);
        assert_eq!(sub_47f0e0(4, &mut words, &mut start, 2, 1), 8);
    }
}
