//! Sixty-ninth small batch: token-char class, singly-linked remove, table flag.

/// `sub_47FE40`: true for space,#,(),*,comma,-,.,digits.
pub fn sub_47fe40(a1: i32) -> u8 {
    let c = a1 as u8;
    if c == b' '
        || c == b'#'
        || c == b'('
        || c == b')'
        || c == b'*'
        || c == b','
        || c == b'-'
        || c == b'.'
        || c.is_ascii_digit()
    {
        1
    } else {
        0
    }
}
/// `sub_4720B0`: remove node from singly linked list (head index in head;
/// next pointer stored in next[node]). Returns predecessor or node/0.
pub fn sub_4720b0(node: u32, head: &mut u32, next: &mut [u32]) -> u32 {
    if *head == node {
        *head = next[node as usize];
        return node;
    }
    let mut v3 = *head;
    while v3 != 0 {
        if next[v3 as usize] == node {
            next[v3 as usize] = next[node as usize];
            return v3;
        }
        v3 = next[v3 as usize];
    }
    0
}
/// `sub_47F060`: case-insensitive config name lookup returning flag bit2.
pub fn sub_47f060(needle: &str, entries: &[(&str, u8)]) -> bool {
    for (name, flags) in entries {
        if needle.eq_ignore_ascii_case(name) {
            return flags & 2 != 0;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_class_and_list_remove_match_decompile() {
        for &c in b" #()*,-.0123456789" {
            assert_eq!(sub_47fe40(i32::from(c)), 1);
        }
        for &c in b"abc/:_+" {
            assert_eq!(sub_47fe40(i32::from(c)), 0);
        }
        let mut next = vec![0u32; 8];
        next[1] = 2;
        next[2] = 3;
        next[3] = 0;
        let mut head = 1u32;
        assert_eq!(sub_4720b0(2, &mut head, &mut next), 1);
        assert_eq!((head, next[1]), (1, 3));
        assert_eq!(sub_4720b0(1, &mut head, &mut next), 1);
        assert_eq!((head, next[1]), (3, 3));
        assert_eq!(sub_4720b0(5, &mut head, &mut next), 0);
        assert_eq!(head, 3);
        let mut next = vec![0u32; 4];
        next[1] = 2;
        next[2] = 0;
        let mut head = 1u32;
        assert_eq!(sub_4720b0(2, &mut head, &mut next), 1);
        assert_eq!((head, next[1]), (1, 0));
        let entries = [("alpha", 2u8), ("beta", 1u8)];
        assert!(sub_47f060("ALPHA", &entries));
        assert!(!sub_47f060("beta", &entries));
        assert!(!sub_47f060("gamma", &entries));
    }
}
