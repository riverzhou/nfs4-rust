//! Hundred-and-fifty-eighth small batch: two pointer/index tree and callback-chain search helpers.

#[derive(Debug, Clone, Copy)]
pub struct TreeNode158 {
    pub tag: u16,
    pub key: i32,
    pub left: usize,
    pub right: usize,
}
/// `sub_545440`: start from root child selected by a3 (right if nonzero, left
/// otherwise), descend until a2 <= node.key; tag16979 sentinel returns None.
pub fn sub_545440(
    a2: i32,
    use_right: bool,
    root: &TreeNode158,
    nodes: &[TreeNode158],
) -> Option<usize> {
    let mut cur = if use_right { root.right } else { root.left };
    while a2 > nodes[cur].key {
        cur = if use_right {
            nodes[cur].right
        } else {
            nodes[cur].left
        };
    }
    if nodes[cur].tag == 16979 {
        None
    } else {
        Some(cur)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ChainNode158 {
    pub next: Option<usize>,
    pub callback_result: i32,
}
/// `sub_4E5880`: if object missing or field7 zero→None; if no explicit callback
/// and field1 zero→None; else walk chain from head, return first index whose
/// callback result ==1; exhausted→None.
pub fn sub_4e5880(
    object_present: bool,
    field7_nonzero: bool,
    explicit_callback: bool,
    field1_nonzero: bool,
    head: Option<usize>,
    nodes: &[ChainNode158],
) -> Option<usize> {
    if !object_present || !field7_nonzero {
        return None;
    }
    if !explicit_callback && !field1_nonzero {
        return None;
    }
    let mut cur = head;
    while let Some(i) = cur {
        if nodes[i].callback_result == 1 {
            return Some(i);
        }
        cur = nodes[i].next;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tree_descent_and_callback_chain_match_decompile() {
        let nodes = [
            TreeNode158 {
                tag: 0,
                key: 0,
                left: 0,
                right: 0,
            },
            TreeNode158 {
                tag: 1,
                key: 50,
                left: 2,
                right: 3,
            },
            TreeNode158 {
                tag: 2,
                key: 100,
                left: 0,
                right: 0,
            },
            TreeNode158 {
                tag: 3,
                key: 20,
                left: 0,
                right: 0,
            },
        ];
        let root = TreeNode158 {
            tag: 0,
            key: 0,
            left: 1,
            right: 1,
        };
        assert_eq!(sub_545440(30, false, &root, &nodes), Some(1));
        assert_eq!(sub_545440(90, false, &root, &nodes), Some(2));
        let mut sentinel = nodes;
        sentinel[1].tag = 16979;
        assert_eq!(sub_545440(30, false, &root, &sentinel), None);
        let chain = [
            ChainNode158 {
                next: Some(1),
                callback_result: 0,
            },
            ChainNode158 {
                next: Some(2),
                callback_result: 1,
            },
            ChainNode158 {
                next: None,
                callback_result: 1,
            },
        ];
        assert_eq!(
            sub_4e5880(true, true, true, false, Some(0), &chain),
            Some(1)
        );
        assert_eq!(
            sub_4e5880(true, true, false, true, Some(2), &chain),
            Some(2)
        );
        assert_eq!(sub_4e5880(true, true, false, false, Some(0), &chain), None);
        assert_eq!(sub_4e5880(false, true, true, true, Some(0), &chain), None);
        assert_eq!(sub_4e5880(true, false, true, true, Some(0), &chain), None);
        assert_eq!(sub_4e5880(true, true, true, true, None, &chain), None);
    }
}
