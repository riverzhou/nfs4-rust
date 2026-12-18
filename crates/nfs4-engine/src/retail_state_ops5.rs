//! Fifth batch of small retail stubs/getters/state ops (0x55AF..0x5899).

// Empty functions.
pub fn nullsub_3() {}
pub fn nullsub_4() {}
pub fn nullsub_5() {}
pub fn nullsub_6() {}
pub fn nullsub_7() {}
pub fn nullsub_8() {}
pub fn nullsub_9() {}
pub fn nullsub_10() {}
pub fn nullsub_15() {}
pub fn nullsub_17() {}

// Constant zero returns.
pub fn sub_5611a0() -> i32 {
    0
}
pub fn sub_561fdc() -> i32 {
    0
}
pub fn sub_564700() -> i32 {
    0
}
pub fn sub_568570() -> i32 {
    0
}
pub fn sub_570780() -> i32 {
    0
}
pub fn sub_57c5f0() -> i32 {
    0
}
pub fn sub_589904() -> i32 {
    0
}
/// Constant returns.
pub fn sub_5646f0() -> i32 {
    1000
}
pub fn sub_573d40() -> i32 {
    8
}

// Getters (values supplied by caller from the loaded globals/fields).
pub fn sub_55aff0(byte: u8) -> u8 {
    byte
}
pub fn sub_564680(value: u32) -> u32 {
    value
}
pub fn sub_573d30(value: u32) -> u32 {
    value
}
pub fn sub_5771c0(value: u32) -> u32 {
    value
}
pub fn sub_5831d0(value: u32) -> u32 {
    value
}
pub fn sub_583c80(value: u32) -> u32 {
    value
}
pub fn sub_5847f0(value: u32) -> u32 {
    value
}
pub fn sub_5852d0(value: u32) -> u32 {
    value
}
pub fn sub_585e90(value: u32) -> u32 {
    value
}
pub fn sub_586450(value: u32) -> u32 {
    value
}
pub fn sub_587650(value: u32) -> u32 {
    value
}
pub fn sub_587a50(value: u32) -> u32 {
    value
}

/// `sub_55B170`: a1 & 4.
pub fn sub_55b170(a1: u32) -> u32 {
    a1 & 4
}
/// `sub_55C9E0`: ++dword_9EDAE0; `sub_55C9F0`: --dword_9EDAE0.
pub fn sub_55c9e0(g: &mut u32) {
    *g = g.wrapping_add(1);
}
pub fn sub_55c9f0(g: &mut u32) {
    *g = g.wrapping_sub(1);
}
/// `sub_55CEC0`: ((field4 >> 5) & 0xFFFFFF) | ((u8)byte17 << 24).
pub fn sub_55cec0(field4: u32, byte17: u8) -> u32 {
    ((field4 >> 5) & 0x00FF_FFFF) | (u32::from(byte17) << 24)
}
/// `sub_55CEE0`: a2 == *(u32*)(a1+4).
pub fn sub_55cee0(a2: u32, field4: u32) -> bool {
    a2 == field4
}
/// `sub_564580`: dword_9F0348=result; return result.
pub fn sub_564580(result: u32, global: &mut u32) -> u32 {
    *global = result;
    result
}
/// `sub_565DBF`: a1 == 2.
pub fn sub_565dbf(a1: u32) -> bool {
    a1 == 2
}
/// `sub_565DF0`: 12*a1 + 52.
pub fn sub_565df0(a1: u32) -> u32 {
    a1.wrapping_mul(12).wrapping_add(52)
}
/// `sub_56CA30` / `sub_56CA40`: mask 2 / 4 of dword at (a1+44)+12.
pub fn sub_56ca30(value: u32) -> u32 {
    value & 2
}
pub fn sub_56ca40(value: u32) -> u32 {
    value & 4
}
/// `sub_570370`: field36=a2; return 1.
pub fn sub_570370(field36: &mut u32, a2: u32) -> i32 {
    *field36 = a2;
    1
}
/// `sub_5759B0`: a1<16 && table[a1]!=0.
pub fn sub_5759b0(a1: u32, table: &[u32]) -> bool {
    a1 < 16 && table.get(a1 as usize).copied().unwrap_or(0) != 0
}
/// `sub_57B6C0` / `sub_57B810`: field4=a2; return 0.
pub fn sub_57b6c0(field4: &mut u32, a2: u32) -> i32 {
    *field4 = a2;
    0
}
pub fn sub_57b810(field4: &mut u32, a2: u32) -> i32 {
    *field4 = a2;
    0
}
/// `sub_56C9D0`: for 32..=127 return word_5C6F8C[result], else result.
pub fn sub_56c9d0(result: u16, table: &[u16]) -> u16 {
    if (32..=127).contains(&result) {
        table[result as usize]
    } else {
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stubs_constant_returns_and_getter_batch_match_decompile() {
        nullsub_3();
        nullsub_4();
        nullsub_5();
        nullsub_6();
        nullsub_7();
        nullsub_8();
        nullsub_9();
        nullsub_10();
        nullsub_15();
        nullsub_17();
        assert_eq!(sub_5611a0(), 0);
        assert_eq!(sub_561fdc(), 0);
        assert_eq!(sub_564700(), 0);
        assert_eq!(sub_568570(), 0);
        assert_eq!(sub_570780(), 0);
        assert_eq!(sub_57c5f0(), 0);
        assert_eq!(sub_589904(), 0);
        assert_eq!(sub_5646f0(), 1000);
        assert_eq!(sub_573d40(), 8);
        assert_eq!(sub_55aff0(0x34), 0x34);
        assert_eq!(sub_564680(0x1111), 0x1111);
        assert_eq!(sub_573d30(0x2222), 0x2222);
        assert_eq!(sub_5771c0(0x3333), 0x3333);
        assert_eq!(sub_5831d0(0x4444), 0x4444);
        assert_eq!(sub_583c80(0x5555), 0x5555);
        assert_eq!(sub_5847f0(0x6666), 0x6666);
        assert_eq!(sub_5852d0(0x7777), 0x7777);
        assert_eq!(sub_585e90(0x8888), 0x8888);
        assert_eq!(sub_586450(0x9999), 0x9999);
        assert_eq!(sub_587650(0xAAAA), 0xAAAA);
        assert_eq!(sub_587a50(0xBBBB), 0xBBBB);
    }

    #[test]
    fn masks_arithmetic_tables_and_counters_match_decompile() {
        assert_eq!(sub_55b170(0xF), 4);
        assert_eq!(sub_55b170(0x2), 0);
        let mut n = 0xFFFF_FFFFu32;
        sub_55c9e0(&mut n);
        assert_eq!(n, 0);
        sub_55c9f0(&mut n);
        assert_eq!(n, 0xFFFF_FFFF);
        assert_eq!(sub_55cec0(0x1234_5678, 0xAB), 0xAB91_A2B3);
        assert!(sub_55cee0(5, 5));
        assert!(!sub_55cee0(5, 6));
        let mut g = 0u32;
        assert_eq!(sub_564580(0xCC, &mut g), 0xCC);
        assert_eq!(g, 0xCC);
        assert!(sub_565dbf(2));
        assert!(!sub_565dbf(1));
        assert_eq!(sub_565df0(0), 52);
        assert_eq!(sub_565df0(3), 88);
        assert_eq!(sub_56ca30(0xFFFF_FFFF), 2);
        assert_eq!(sub_56ca40(0xFFFF_FFFF), 4);
        let mut f = 0u32;
        assert_eq!(sub_570370(&mut f, 0x1234), 1);
        assert_eq!(f, 0x1234);
        assert!(sub_5759b0(0, &[1, 0]));
        assert!(!sub_5759b0(1, &[1, 0]));
        assert!(!sub_5759b0(16, &[1; 16]));
        assert_eq!(sub_57b6c0(&mut f, 7), 0);
        assert_eq!(f, 7);
        assert_eq!(sub_57b810(&mut f, 8), 0);
        assert_eq!(f, 8);
        let table: Vec<u16> = (0..128).map(|i| i as u16 + 1000).collect();
        assert_eq!(sub_56c9d0(32, &table), 1032);
        assert_eq!(sub_56c9d0(127, &table), 1127);
        assert_eq!(sub_56c9d0(31, &table), 31);
        assert_eq!(sub_56c9d0(128, &table), 128);
    }
}
