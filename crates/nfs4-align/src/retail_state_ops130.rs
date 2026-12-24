//! Hundred-and-thirtieth small batch: active-entry scan with optional callback.

/// `sub_491DC0`: scan i starting at signed16 start until active[i]==false;
/// for active entries invoke cb_present[i] with v2=a1; return 35*i at first
/// inactive entry.
pub fn sub_491dc0(start: i16, active: &[bool], cb_present: &[bool], called: &mut Vec<i32>) -> i32 {
    let mut i = i32::from(start);
    loop {
        if !active[i as usize] {
            return 35 * i;
        }
        if cb_present[i as usize] {
            called.push(i);
        }
        i += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_entry_scan_and_callbacks_match_decompile() {
        let active = [true, true, false];
        let cb = [true, false, true];
        let mut called = Vec::new();
        assert_eq!(sub_491dc0(1, &active, &cb, &mut called), 70);
        assert!(called.is_empty());
        let mut called = Vec::new();
        assert_eq!(sub_491dc0(0, &active, &cb, &mut called), 70);
        assert_eq!(called, [0]);
        let active = [false];
        let mut called = Vec::new();
        assert_eq!(sub_491dc0(0, &active, &[true], &mut called), 0);
        assert!(called.is_empty());
    }
}
