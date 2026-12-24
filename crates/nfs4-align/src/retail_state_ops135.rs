//! Hundred-and-thirty-fifth small batch: two sentinel string comparisons.

/// `sub_4A19D0`: capstone shows strcmp(a1,"compare"), then strcmp(a1,"compare2");
/// if neither equals, store a1 (supplied as ptr value) to dword_72B828.
/// Returns normalized strcmp sign against the last compared sentinel.
pub fn sub_4a19d0(a1: &str, ptr: u32, dword_72b828: &mut u32) -> i32 {
    if a1 == "compare" {
        return 0;
    }
    if a1 == "compare2" {
        return 0;
    }
    *dword_72b828 = ptr;
    if a1.as_bytes() < b"compare2" {
        -1
    } else {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sentinel_string_comparisons_match_decompile() {
        let mut g = 9u32;
        assert_eq!(sub_4a19d0("compare", 1234, &mut g), 0);
        assert_eq!(g, 9);
        assert_eq!(sub_4a19d0("compare2", 1234, &mut g), 0);
        assert_eq!(g, 9);
        assert_eq!(sub_4a19d0("zzz", 1234, &mut g), 1);
        assert_eq!(g, 1234);
        assert_eq!(sub_4a19d0("abc", 1234, &mut g), -1);
        assert_eq!(g, 1234);
    }
}
