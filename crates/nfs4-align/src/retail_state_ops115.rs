//! Hundred-and-fifteenth small batch: strided record scan and callback invocation.

#[derive(Debug, Clone, Copy)]
pub struct ScanEntry {
    pub f0: u32,
    pub f4: u32,
    pub callback_present: bool,
}
/// `sub_4EBB60`: if field44==0 return original result. Else v1=field44; scan
/// i=0.. until entry[i].field4==0, calling callback for entries with f0!=0 and
/// callback_present. Returns address of terminator (base_addr+28*i).
pub fn sub_4ebb60(
    enabled: bool,
    original_result: i32,
    base_addr: i32,
    entries: &[ScanEntry],
    called: &mut Vec<usize>,
) -> i32 {
    if !enabled {
        return original_result;
    }
    let mut i = 0usize;
    loop {
        let e = entries[i];
        if e.f4 == 0 {
            return base_addr.wrapping_add((28 * i) as i32);
        }
        if e.f0 != 0 && e.callback_present {
            called.push(i);
        }
        i += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strided_record_scan_and_callbacks_match_decompile() {
        let entries = [
            ScanEntry {
                f0: 1,
                f4: 1,
                callback_present: true,
            },
            ScanEntry {
                f0: 0,
                f4: 1,
                callback_present: true,
            },
            ScanEntry {
                f0: 1,
                f4: 0,
                callback_present: false,
            },
        ];
        let mut called = Vec::new();
        assert_eq!(sub_4ebb60(false, 99, 1000, &entries, &mut called), 99);
        assert!(called.is_empty());
        assert_eq!(sub_4ebb60(true, 99, 1000, &entries, &mut called), 1056);
        assert_eq!(called, [0]);
    }
}
