//! Eighty-seventh small batch: optional callback call and pool slot queries.

/// `sub_4676A0`: if callback present invoke it (its result is supplied),
/// else return0.
pub fn sub_4676a0(callback_present: bool, callback_result: i32) -> i32 {
    if callback_present {
        callback_result
    } else {
        0
    }
}
fn pool_index(a1: u32, pool: &[u8], capacity: i32) -> Option<usize> {
    let v1 = (!a1) as i32;
    if v1 < 0 || v1 >= capacity {
        return None;
    }
    let v1 = v1 as usize;
    if pool[32 * v1] == 0 {
        None
    } else {
        Some(32 * v1)
    }
}
/// `_plib_free__0_0`: valid live pool slot → dword at +20, else0.
pub fn plib_free_query(a1: u32, pool: &[u8], capacity: i32) -> u32 {
    match pool_index(a1, pool, capacity) {
        Some(off) => u32::from_le_bytes(pool[off + 20..off + 24].try_into().unwrap()),
        None => 0,
    }
}
/// `_plib_malloc__0_0`: valid live pool slot → byte at +1, else0.
pub fn plib_malloc_query(a1: u32, pool: &[u8], capacity: i32) -> i32 {
    match pool_index(a1, pool, capacity) {
        Some(off) => i32::from(pool[off + 1]),
        None => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn optional_callback_and_pool_queries_match_decompile() {
        assert_eq!(sub_4676a0(true, 42), 42);
        assert_eq!(sub_4676a0(false, 42), 0);
        let mut pool = vec![0u8; 96];
        pool[32] = 1;
        pool[33] = 7;
        pool[32 + 20..32 + 24].copy_from_slice(&0x1234_5678u32.to_le_bytes());
        let a1 = !1u32;
        assert_eq!(plib_free_query(a1, &pool, 3), 0x1234_5678);
        assert_eq!(plib_malloc_query(a1, &pool, 3), 7);
        assert_eq!(plib_free_query(0, &pool, 3), 0);
        assert_eq!(plib_malloc_query(0, &pool, 3), 0);
        let a1_two = !2u32; // slot2 is not live
        assert_eq!(plib_free_query(a1_two, &pool, 3), 0);
        assert_eq!(plib_free_query(!3u32, &pool, 3), 0);
    }
}
