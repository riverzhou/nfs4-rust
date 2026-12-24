//! Hundredth small batch: live pool-slot lock/unlock predicates (lock calls omitted).

fn live_slot(a1: u32, pool: &[u8], capacity: i32) -> bool {
    if pool.is_empty() {
        return false;
    }
    let v1 = (!a1) as i32;
    if v1 < 0 || v1 >= capacity {
        return false;
    }
    pool[32 * v1 as usize] != 0
}
/// `sub_5679C0`: validate live pool slot then EnterCriticalSection(index byte1),
/// return1; any invalid slot→0 (lock side effect omitted).
pub fn sub_5679c0(a1: u32, pool: &[u8], capacity: i32) -> i32 {
    i32::from(live_slot(a1, pool, capacity))
}
/// `sub_567A10`: same validity but LeaveCriticalSection; return1 if valid else0.
pub fn sub_567a10(a1: u32, pool: &[u8], capacity: i32) -> i32 {
    i32::from(live_slot(a1, pool, capacity))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pool_lock_and_unlock_predicates_match_decompile() {
        let mut pool = vec![0u8; 96];
        pool[32] = 1;
        pool[33] = 2; // lock index in low byte+1
        let live = !1u32;
        assert_eq!(sub_5679c0(live, &pool, 3), 1);
        assert_eq!(sub_567a10(live, &pool, 3), 1);
        assert_eq!(sub_5679c0(0, &pool, 3), 0);
        assert_eq!(sub_567a10(0, &pool, 3), 0);
        assert_eq!(sub_5679c0(!2u32, &pool, 3), 0);
        assert_eq!(sub_567a10(!2u32, &pool, 3), 0);
        assert_eq!(sub_5679c0(!3u32, &pool, 3), 0);
        assert_eq!(sub_567a10(live, &[], 3), 0);
    }
}
