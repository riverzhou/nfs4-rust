//! Hundred-and-fifty-fifth small batch: 3 state-gated update, table-scan and freelist helpers.

/// `sub_46C9B0`: gated update of state flags. If gate passes and bc4!=0 return
/// stale_result unchanged. If gate passes and bc4==0: result=time&7; set bc4=(result==7),
/// keep bc0. If gate fails: clear bc0,bc4,bbc; return stale_result.
#[allow(clippy::too_many_arguments)]
pub fn sub_46c9b0(
    dword_8287c0: u32,
    dword_7c3d64: u32,
    dword_687bc0: &mut u32,
    dword_687bc4: &mut u32,
    dword_687bbc: &mut u32,
    dword_853b5c: u32,
    stale_result: i32,
) -> i32 {
    let v0 = *dword_687bc0;
    if (dword_8287c0 & 1) == 0 && dword_7c3d64 != 0 && v0 != 0 {
        if *dword_687bc4 != 0 {
            return stale_result;
        }
        let result = (dword_853b5c & 7) as i32;
        *dword_687bc0 = v0;
        *dword_687bc4 = u32::from(result == 7);
        result
    } else {
        *dword_687bbc = 0;
        *dword_687bc0 = 0;
        *dword_687bc4 = 0;
        stale_result
    }
}
/// `sub_492020`: i from signed16 start until ids[i]==0; find first rule j with
/// rule_ids[j]==ids[i]; if rule_present[j] then flags[i]&=~4; return35*i.
pub fn sub_492020(
    start: i16,
    ids: &[u32],
    rule_ids: &[u32],
    rule_present: &[bool],
    flags: &mut [u8],
) -> i32 {
    let mut i = i32::from(start);
    while ids[i as usize] != 0 {
        let id = ids[i as usize];
        if let Some(j) = rule_ids.iter().position(|&x| x == id) {
            if rule_present[j] {
                flags[i as usize] &= !4u8;
            }
        }
        i += 1;
    }
    35 * i
}

#[derive(Debug, Clone, Copy)]
pub struct FreeNode {
    pub next: Option<usize>,
    pub low: u32,
}
/// `sub_52C850`: pop freelist head if present. Else None. On pop:
/// dword898B18+=256 (if old==−256 set256); node.low=dword898B18|(node.low&0xFF);
/// head=node.next; return popped index. Critical section omitted.
pub fn sub_52c850(
    head: &mut Option<usize>,
    nodes: &mut [FreeNode],
    dword_898b18: &mut i32,
) -> Option<usize> {
    let current = (*head)?;
    let v1 = *dword_898b18;
    let node = &mut nodes[current];
    *head = node.next;
    *dword_898b18 = v1.wrapping_add(256);
    if v1 == -256 {
        *dword_898b18 = 256;
    }
    node.low = (*dword_898b18 as u32) | (node.low & 0xFF);
    Some(current)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gated_state_timer_flags_match_decompile() {
        let (mut bc0, mut bc4, mut bbc) = (5u32, 0u32, 9u32);
        assert_eq!(sub_46c9b0(0, 1, &mut bc0, &mut bc4, &mut bbc, 7, 99), 7);
        assert_eq!((bc0, bc4, bbc), (5, 1, 9));
        let (mut bc0, mut bc4, mut bbc) = (5u32, 0u32, 9u32);
        assert_eq!(sub_46c9b0(0, 1, &mut bc0, &mut bc4, &mut bbc, 3, 99), 3);
        assert_eq!((bc0, bc4, bbc), (5, 0, 9));
        let (mut bc0, mut bc4, mut bbc) = (5u32, 1u32, 9u32);
        assert_eq!(sub_46c9b0(0, 1, &mut bc0, &mut bc4, &mut bbc, 7, 99), 99);
        assert_eq!((bc0, bc4, bbc), (5, 1, 9));
        let (mut bc0, mut bc4, mut bbc) = (5u32, 1u32, 9u32);
        assert_eq!(sub_46c9b0(1, 1, &mut bc0, &mut bc4, &mut bbc, 7, 99), 99);
        assert_eq!((bc0, bc4, bbc), (0, 0, 0));
    }

    #[test]
    fn rule_scan_and_freelist_pop_match_decompile() {
        let ids = [0u32, 10, 20, 30, 0];
        let rules = [20u32, 30];
        let present = [true, false];
        let mut flags = [0xFFu8; 5];
        assert_eq!(sub_492020(1, &ids, &rules, &present, &mut flags), 140);
        assert_eq!(flags, [0xFF, 0xFF, 0xFB, 0xFF, 0xFF]);
        let mut nodes = [
            FreeNode {
                next: Some(1),
                low: 0x12,
            },
            FreeNode {
                next: None,
                low: 0x34,
            },
        ];
        let mut head = Some(0usize);
        let mut allocator = 0i32;
        assert_eq!(sub_52c850(&mut head, &mut nodes, &mut allocator), Some(0));
        assert_eq!((head, allocator, nodes[0].low), (Some(1), 256, 0x112));
        assert_eq!(sub_52c850(&mut head, &mut nodes, &mut allocator), Some(1));
        assert_eq!((head, allocator, nodes[1].low), (None, 512, 0x234));
        assert_eq!(sub_52c850(&mut head, &mut nodes, &mut allocator), None);
        assert_eq!(allocator, 512);
        let mut head = Some(0usize);
        let mut allocator = -256i32;
        let mut nodes = [FreeNode {
            next: None,
            low: 0x7F,
        }];
        assert_eq!(sub_52c850(&mut head, &mut nodes, &mut allocator), Some(0));
        assert_eq!((allocator, nodes[0].low), (256, 0x17F));
    }
}
