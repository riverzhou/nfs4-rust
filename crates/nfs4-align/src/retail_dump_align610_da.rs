//! Round 610 Batch DA -- 28 tiny (1..16 B) functions from the seven dumps.
//!
//! Every code pin below hashes the same byte range in pairfinal, gstatecheck,
//! gstatecheck2, inputlive, inputlive2, dialog and pause (all seven match).
//! Globals are read through the sparse dump range map, never by indexing a VA.
//!
//! | EA | size | dump observation |
//! |---|---|---|
//! | 0x005646B0 | 1 | `ret` only (nullsub_5) |
//! | 0x00561FDC | 3 | xor eax,eax -> 0 |
//! | 0x00420DC0 | 4 | xor eax,eax; inc eax -> 1 |
//! | 0x0055B170 | 4 | and eax,4 -> a1 & 4 |
//! | 0x0054DCB0 | 6 | store eax to 0x5C4348 (7/7 = 0x548DD8) |
//! | 0x0054F8D0 | 6 | load 0x9EDAC0 (7/7 = 0) |
//! | 0x0054F8E0 | 6 | load 0x9ED650 (7/7 = 0) |
//! | 0x005646F0 | 6 | mov eax,0x3E8 -> 1000 |
//! | 0x005571B0 | 9 | ecx=[eax+8]; call [ecx+0x24] (original ecx is the argument) |
//! | 0x00557210 | 9 | ecx=[eax+8]; call [ecx+0x34] (original ecx is the argument) |
//! | 0x00517670 | 10 | load 0x8535E8 (7/7 = 0) |
//! | 0x0046CE60 | 11 | ++0x686378 (7/7 = 491,424,429,611,613,0,455) |
//! | 0x0054DA40 | 12 | IAT 0x58F540 = KERNEL32!GetCurrentProcessId |
//! | 0x00566934 | 12 | IAT 0x58F55C = KERNEL32!GetFileAttributesA (a1 in eax) |
//! | 0x005819D0 | 12 | call [0x5C5F4C]=0x560AFC; eax=[0x9EED3C]=0x19FE68; +0xC6 |
//! | 0x00546AA0 | 13 | ebx=-1; call sub_5464B0 (WaitForMultipleObjectsEx, timeout -1) |
//! | 0x0054C348 | 13 | a2<[a1+8] ? a1+[a1+0x14+8*a2] : 0 |
//! | 0x005552E0 | 13 | edx=1; call sub_5552A0(a1,1,a2) |
//! | 0x00566D30 | 13 | call sub_566C50; nonzero result -= 0x40 |
//! | 0x005704E0 | 13 | ecx=1; call sub_570380(a1,a2,1,a3) |
//! | 0x00442760 | 15 | [0x8287D4] (7/7=1) ? [0x7C3D30] (7/7=1) : 0 |
//! | 0x004A9FD0 | 15 | store 2 to 0x7419E4 (7/7 already 2) |
//! | 0x004A9FF0 | 15 | store 0 to 0x7419E4 |
//! | 0x004AB610 | 15 | store 0xFF to 0x7419F4 (7/7 = 319,319,311,319,311,471,503) |
//! | 0x005251B0 | 15 | store 0 to 0x87EE80 (7/7=0) |
//! | 0x00526220 | 15 | eax=[0x87F334]=0; call sub_54AFB0 (7/7 handle 0) |
//! | 0x0053B030 | 15 | sub_4E5530(&0x8AF090): head+28 = 0 in 7/7 dumps |
//! | 0x00570750 | 16 | [0x5C763C] = a1 + [0x9E6D50]; base 7/7 = 4067,3961,3963,4528,4528,2331,5713 |
#![allow(dead_code)]

/// Dump order for every seven-entry table below.
pub const R610DA_DUMPS: [&str; 7] = crate::common::DUMPS;

/// (EA, byte length, SHA-256 shared by all seven dumps) for the 28 targets.
pub const R610DA_CODE_PINS: [(u32, u32, &str); 28] = [
    (
        0x005646B0,
        1,
        "ae3f4619b0413d70d3004b9131c3752153074e45725be13b9a148978895e359e",
    ),
    (
        0x00561FDC,
        3,
        "251447ee91a9067dcd6ab96703133f617565974cd6c4819021760c4688c91abf",
    ),
    (
        0x00420DC0,
        4,
        "a77b2361d6c5c9d1bc38c5b202220fcb9229eb30c6306831c12aaba577937567",
    ),
    (
        0x0055B170,
        4,
        "75854d24626b44be0f12b2bfb665ac7cb7d55f8f67653d38741dcee4c9356747",
    ),
    (
        0x0054DCB0,
        6,
        "23953c40a198b86d9faa2ad9f7d0cc0284b6426b7136087a169cf9d0fe32e0af",
    ),
    (
        0x0054F8D0,
        6,
        "5b570c0656d44964f9a84168c651db31f53f2754c349e02597d15cc9789f0b9e",
    ),
    (
        0x0054F8E0,
        6,
        "dab6a0fe051f4345d231b635c00f664ab64f0b17d93c69939140a68a05966b61",
    ),
    (
        0x005646F0,
        6,
        "d6b62d9c267add611eed3d0030efe3311965e46abc02049708231a321b9dd0b4",
    ),
    (
        0x005571B0,
        9,
        "ba61ccb9cc04b6c84279f617c7b45b4f2144e6fad9c46cb5598b8f6984aeeea7",
    ),
    (
        0x00557210,
        9,
        "4b507067956de4f153af7b21ad479f16f42f380ebdf20e86f070e8d7f1b2615f",
    ),
    (
        0x00517670,
        10,
        "55b61b02c0839760c364f48c9c8daf20c866dc2bd98adf4b4f59c715c4f0623a",
    ),
    (
        0x0046CE60,
        11,
        "9b72840bb42046b684d7aecf73b9bb4370b040b7a8650b513bb29b84bddbaf7b",
    ),
    (
        0x0054DA40,
        12,
        "f6a1f61c81db90aca3a8031461102362a7b2c82358d8ecfb9a817d2263bb9de1",
    ),
    (
        0x00566934,
        12,
        "4181a7d406115d46151b5d99e131ed11f6f8608a711e7ff3e2799e665ca576e3",
    ),
    (
        0x005819D0,
        12,
        "76ab9cd820e1bddc74040b1bb68ff61a0ddb016ed58d60121e55e995de4229f1",
    ),
    (
        0x00546AA0,
        13,
        "bc5f18cee5d4afd923aedc1a0b248713862283c8994439e289c1e975dd672457",
    ),
    (
        0x0054C348,
        13,
        "949cb3ca6c4739e79fe6b5779271efecdd6e29315d815b7d0e17f48efe79827d",
    ),
    (
        0x005552E0,
        13,
        "6dc1d8e365b3a67f1a5c446c88348a37f8adc331ed7a1e7842d13c2b61f7a162",
    ),
    (
        0x00566D30,
        13,
        "a4da64d20c555ae095c8cef337f7470ff15af317ec715495087170c3f6995c38",
    ),
    (
        0x005704E0,
        13,
        "4f872f7e5fa36d9a843cb6d4e17abc00096d0043cc2a11ac8cdd0a71c883f02c",
    ),
    (
        0x00442760,
        15,
        "185f712cb1acaf225f9ebd17e1538de53c0ee4a178d0346595f1a1e8ee80f8cb",
    ),
    (
        0x004A9FD0,
        15,
        "f53a144832ed042d72f3023ac879811924de6d91bb36303277b5f68150248a41",
    ),
    (
        0x004A9FF0,
        15,
        "f552bf2b70b8307319441d8495c5df884b41ab037da18f71f9e4cffc60720dc1",
    ),
    (
        0x004AB610,
        15,
        "846de2d01ab76244a671dfea71a6b1c7a9653d31d28304cd0a98fd7a4d9c43db",
    ),
    (
        0x005251B0,
        15,
        "71f5ec0ef216ddd90c41940f4333ce431b778e9ab4395e31fde06c2d8b3be3ee",
    ),
    (
        0x00526220,
        15,
        "52771d0674042ea8a355c5f40cc4cf53e303fdfde1dee552bde5073be1dc6266",
    ),
    (
        0x0053B030,
        15,
        "9b5ad6324d7adeec7593ea29a2723cf5d04038e8acaaceeecfd144fdacdeacdc",
    ),
    (
        0x00570750,
        16,
        "1a7e30f418d17ff29d300676db42e36c187d5fe273d65305096470616516ec85",
    ),
];

// Dump globals (order = R610DA_DUMPS).
pub const R610DA_5C4348: [u32; 7] = [0x0054_8DD8; 7];
pub const R610DA_9EDAC0: [u32; 7] = [0; 7];
pub const R610DA_9ED650: [u32; 7] = [0; 7];
pub const R610DA_8535E8: [u32; 7] = [0; 7];
pub const R610DA_686378: [u32; 7] = [0x1EB, 0x1A8, 0x1AD, 0x263, 0x265, 0, 0x1C7];
pub const R610DA_IAT_58F540: [u32; 7] = [
    0x761A_3100,
    0x761A_3100,
    0x761A_3100,
    0x761A_3100,
    0x761A_3100,
    0x7673_3100,
    0x7673_3100,
];
pub const R610DA_IAT_58F55C: [u32; 7] = [
    0x761A_3580,
    0x761A_3580,
    0x761A_3580,
    0x761A_3580,
    0x761A_3580,
    0x7673_3580,
    0x7673_3580,
];
pub const R610DA_5C5F4C: u32 = 0x0056_0AFC;
pub const R610DA_9EED3C: [u32; 7] = [0x0019_FE68; 7];
pub const R610DA_8287D4: [u32; 7] = [1; 7];
pub const R610DA_7C3D30: [u32; 7] = [1; 7];
pub const R610DA_7419E4: [u32; 7] = [2; 7];
pub const R610DA_7419F4: [u32; 7] = [0x13F, 0x13F, 0x137, 0x13F, 0x137, 0x1D7, 0x1F7];
pub const R610DA_87EE80: [u32; 7] = [0; 7];
pub const R610DA_87F334: [u32; 7] = [0; 7];
pub const R610DA_8AF090_HEAD: [u32; 7] = [
    0x091F_B188,
    0x0686_B188,
    0x0691_B188,
    0x0688_B188,
    0x0686_B188,
    0x0686_B188,
    0x067E_B188,
];
pub const R610DA_8AF090_FIELD28: [u32; 7] = [0; 7];
pub const R610DA_9E6D50: [u32; 7] = [0xFE3, 0xF79, 0xF7B, 0x11B0, 0x11B0, 0x91B, 0x1651];
pub const R610DA_5C763C: [u32; 7] = [0; 7];
/// [0x823D48] and its vtable pointer [0x823D50] are both 0 in all seven dumps.
pub const R610DA_823D48_OBJECT: [u32; 7] = [0; 7];
pub const R610DA_823D50_VTABLE: [u32; 7] = [0; 7];
/// dword_64F9C8 (argument of the 0x54C348 callers) is 0 in all seven dumps.
pub const R610DA_64F9C8: [u32; 7] = [0; 7];

// ===========================================================================
// Trivial constants (1..6 B)
// ===========================================================================

/// 0x005646B0: `ret` only (nullsub_5).
pub fn r610da_nullsub_5() {}

/// 0x00561FDC: `xor eax,eax; ret` -> 0.
pub fn r610da_561fdc() -> i32 {
    0
}

/// 0x00420DC0: `xor eax,eax; inc eax; ret` -> 1.
pub fn r610da_420dc0() -> i32 {
    1
}

/// 0x0055B170: `and eax,4; ret` -> a1 & 4.
pub fn r610da_55b170(a1: u32) -> u32 {
    a1 & 4
}

/// 0x0054DCB0: `mov [0x5C4348],eax; ret` -> store and return the value.
pub fn r610da_54dcb0(slot: &mut u32, value: u32) -> u32 {
    *slot = value;
    value
}

/// 0x0054F8D0: `mov eax,[0x9EDAC0]; ret`.
pub fn r610da_54f8d0(load: impl FnOnce(u32) -> u32) -> u32 {
    load(0x009E_DAC0)
}

/// 0x0054F8E0: `mov eax,[0x9ED650]; ret`.
pub fn r610da_54f8e0(load: impl FnOnce(u32) -> u32) -> u32 {
    load(0x009E_D650)
}

/// 0x005646F0: `mov eax,0x3E8; ret` -> 1000.
pub const R610DA_5646F0_RETURN: u32 = 1000;
pub fn r610da_5646f0() -> u32 {
    R610DA_5646F0_RETURN
}

// ===========================================================================
// Getters / setters (6..16 B)
// ===========================================================================

/// 0x00517670: `mov eax,[0x8535E8]; ret`.
pub fn r610da_517670(load: impl FnOnce(u32) -> u32) -> u32 {
    load(0x0085_35E8)
}

/// 0x0046CE60: `inc dword ptr [0x686378]`.
pub fn r610da_46ce60(value: &mut u32) {
    *value = value.wrapping_add(1);
}

/// 0x0054DA40: thunk `call cs:[0x58F540]` = KERNEL32!GetCurrentProcessId.
pub const R610DA_54DA40_IAT: u32 = 0x0058_F540;
pub fn r610da_54da40(get_current_process_id: impl FnOnce() -> u32) -> u32 {
    get_current_process_id()
}

/// 0x00566934: thunk `call [0x58F55C]` = KERNEL32!GetFileAttributesA(name).
pub const R610DA_566934_IAT: u32 = 0x0058_F55C;
pub fn r610da_566934(name: &[u8], get_file_attributes: impl FnOnce(&[u8]) -> u32) -> u32 {
    get_file_attributes(name)
}

/// 0x005819D0: call [0x5C5F4C] (0x560AFC: eax=[0x9EED3C]); add 0xC6.
pub const R610DA_5819D0_FNPTR: u32 = 0x005C_5F4C;
pub const R610DA_5819D0_ADD: u32 = 0xC6;
pub fn r610da_5819d0(tls_value: u32) -> u32 {
    tls_value.wrapping_add(R610DA_5819D0_ADD)
}

/// 0x00442760: eax=[0x8287D4]; if nonzero eax=[0x7C3D30].
pub fn r610da_442760(g8287d4: u32, g7c3d30: u32) -> u32 {
    if g8287d4 != 0 {
        g7c3d30
    } else {
        g8287d4
    }
}

/// 0x004A9FD0: `mov dword ptr [0x7419E4],2`.
pub fn r610da_4a9fd0(g: &mut u32) {
    *g = 2;
}

/// 0x004A9FF0: `mov dword ptr [0x7419E4],0`.
pub fn r610da_4a9ff0(g: &mut u32) {
    *g = 0;
}

/// 0x004AB610: `mov dword ptr [0x7419F4],0xFF`.
pub fn r610da_4ab610(g: &mut u32) {
    *g = 0xFF;
}

/// 0x005251B0: `mov dword ptr [0x87EE80],0`.
pub fn r610da_5251b0(g: &mut u32) {
    *g = 0;
}

/// 0x00570750: `[0x5C763C] = a1 + [0x9E6D50]`.
pub fn r610da_570750(global: &mut u32, base: u32, a1: u32) -> u32 {
    let result = base.wrapping_add(a1);
    *global = result;
    result
}

// ===========================================================================
// Virtual dispatch helpers (9 B each)
// ===========================================================================

/// The called slot receives `this = [a1+8]` in ECX and the original ECX (`a2`)
/// as its single stack argument. The dump objects are zero, so the target slot
/// contents are not observable; only the dispatch contract is modelled.
pub trait R610DaVtable {
    fn slot_24(&self, arg: u32) -> i32;
    fn slot_34(&self, arg: u32) -> i32;
}

/// 0x005571B0: `ecx=[eax+8]; call [ecx+0x24]; ret` (a2 = original ecx).
pub fn r610da_5571b0(vtable: &dyn R610DaVtable, a2: u32) -> i32 {
    vtable.slot_24(a2)
}

/// 0x00557210: `ecx=[eax+8]; call [ecx+0x34]; ret` (a2 = original ecx).
pub fn r610da_557210(vtable: &dyn R610DaVtable, a2: u32) -> i32 {
    vtable.slot_34(a2)
}

// ---------------------------------------------------------------------------
// R646 Unicorn observed-state oracle for the two 9-byte vtable forwarders.
//
// `oracle_vt.py` (build/recon/round646/x4) runs the dump's own 9 code bytes on
// a lazy copy of each dump's memory.  The scratch object 0x10029000 has
// [obj+8] = vtable 0x10029100; every vtable slot except +0x24/+0x34 points to a
// trap stub.  The two live slots record ECX and the single stack argument and
// return the probe values below.  7 dumps x 5 args x 2 functions = 70 rows:
//   * exactly one slot call per row (0x24 for 5571B0, 0x34 for 557210)
//   * ECX recorded as [obj+8] = 0x10029100, stack arg = the caller's ECX
//   * EAX = slot return value; after `pop ecx` ECX is restored to the arg
//   * all other (trap) slots never reached
// ---------------------------------------------------------------------------
pub const R646_610DA_ORACLE_ARGS: [u32; 5] = [0, 1, 0x40, 0xDEAD_BEEF, 0x8000_0000];
pub const R646_610DA_ORACLE_SLOT24_RETS: [u32; 5] = [
    0x5A5A_0000,
    0x5A5A_0101,
    0x5A5A_4040,
    0xD636_ADEF,
    0xDA5A_0000,
];
pub const R646_610DA_ORACLE_SLOT34_RETS: [u32; 5] = [
    0xA5A5_0000,
    0xA5A5_0103,
    0xA5A5_40C0,
    0xEC6D_2BCD,
    0x25A5_0000,
];
/// ECX seen by the slot target in all 70 rows (= [scratch obj+8]).
pub const R646_610DA_ORACLE_THIS: u32 = 0x1002_9100;
/// Trap slots reached across all 70 rows (must be 0).
pub const R646_610DA_ORACLE_TRAPS: u32 = 0;
pub const R646_610DA_ORACLE_ROWS: usize = 70;

// ===========================================================================
// Constant-argument wrappers (13..15 B)
// ===========================================================================

/// 0x00546AA0: `ebx=-1; call 0x5464B0` -> WaitForMultipleObjectsEx(..., -1).
pub const R610DA_546AA0_TIMEOUT: u32 = u32::MAX;
pub fn r610da_546aa0(count: i32, handles: &[u32], wait_result: i32) -> Option<u32> {
    crate::retail_dump_align600_t::r600t_5464b0(count, handles, wait_result)
}

/// 0x0054C348: `a2 >= [a1+8] -> 0; else a1 + [a1+0x14+8*a2]`.
pub const R610DA_54C348_COUNT_OFF: u32 = 8;
pub const R610DA_54C348_FIRST_OFF: u32 = 0x14;
pub const R610DA_54C348_STRIDE: u32 = 8;
pub fn r610da_54c348(base: u32, count: u32, entry_offsets: &[u32], a2: u32) -> Option<u32> {
    if a2 >= count {
        return None;
    }
    entry_offsets
        .get(a2 as usize)
        .map(|off| base.wrapping_add(*off))
}

/// 0x005552E0: `edx=1; call 0x5552A0(a1,1,a2)`.
pub const R610DA_5552E0_MODE: i32 = 1;
pub fn r610da_5552e0(a1: i32, a2: i32, call: impl FnOnce(i32, i32, i32) -> i32) -> i32 {
    call(a1, R610DA_5552E0_MODE, a2)
}

/// 0x00566D30: `call 0x566C50; if (result) result -= 0x40; return result`.
pub const R610DA_566D30_BIAS: i32 = 0x40;
pub fn r610da_566d30(callee_result: i32) -> i32 {
    if callee_result != 0 {
        callee_result - R610DA_566D30_BIAS
    } else {
        0
    }
}

/// 0x005704E0: `ecx=1; call 0x570380(a1,a2,1,a3)` (a3 stays in ebx).
pub const R610DA_5704E0_MODE: i32 = 1;
pub fn r610da_5704e0(
    a1: u32,
    a2: u32,
    a3: i32,
    call: impl FnOnce(u32, u32, i32, i32) -> i32,
) -> i32 {
    call(a1, a2, R610DA_5704E0_MODE, a3)
}

/// 0x00526220: eax=[0x87F334] (0 in 7/7 dumps) then call 0x54AFB0.
pub const R610DA_526220_HANDLE_SRC: u32 = 0x0087_F334;
pub fn r610da_526220(
    enabled: u8,
    refcount: &mut u8,
    handles: &[u32; 32],
    valid: &[u8; 32],
    handle: u32,
) -> i32 {
    crate::retail_dump_align596_q::r596q_54afb0(enabled, refcount, handles, valid, handle as i32)
}

/// 0x0053B030: `eax=0x8AF090; call 0x4E5530` -> *(*(0x8AF090)+28), 0 if empty.
pub const R610DA_53B030_OBJ: u32 = 0x008A_F090;
pub fn r610da_53b030(head: u32, field28: u32) -> u32 {
    crate::retail_dump_align594_d::r594_4e5530(Some(R610DA_53B030_OBJ), |_| head, |_| field28)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn r610da_code_pins_cover_28_unique_targets() {
        assert_eq!(R610DA_DUMPS.len(), 7);
        assert_eq!(R610DA_CODE_PINS.len(), 28);
        for (i, (ea, len, sha)) in R610DA_CODE_PINS.iter().enumerate() {
            assert!((1..=16).contains(len), "pin {i} length {len}");
            assert_eq!(sha.len(), 64, "pin {i}");
            for (j, (ea2, _, _)) in R610DA_CODE_PINS.iter().enumerate().skip(i + 1) {
                assert_ne!(ea, ea2, "duplicate EA at {i}/{j}");
            }
        }
    }

    #[test]
    fn r610da_trivial_constants_match_code() {
        r610da_nullsub_5();
        assert_eq!(r610da_561fdc(), 0);
        assert_eq!(r610da_420dc0(), 1);
        assert_eq!(r610da_55b170(0), 0);
        assert_eq!(r610da_55b170(4), 4);
        assert_eq!(r610da_55b170(0xFF), 4);
        assert_eq!(r610da_55b170(0xFFFF_FFFB), 0);
        assert_eq!(r610da_5646f0(), 1000);
        assert_eq!(R610DA_5646F0_RETURN, 0x3E8);
    }

    #[test]
    fn r610da_globals_getters_and_setters_match_dump_tables() {
        assert_eq!(R610DA_5C4348, [0x0054_8DD8; 7]);
        for value in [0u32, 1, 0x0054_8DD8, u32::MAX] {
            let mut slot = 0xDEAD_BEEF;
            assert_eq!(r610da_54dcb0(&mut slot, value), value);
            assert_eq!(slot, value);
        }
        for i in 0..7 {
            assert_eq!(R610DA_9EDAC0[i], 0);
            assert_eq!(R610DA_9ED650[i], 0);
            assert_eq!(R610DA_8535E8[i], 0);
            assert_eq!(
                r610da_54f8d0(|ea| {
                    assert_eq!(ea, 0x009E_DAC0);
                    R610DA_9EDAC0[i]
                }),
                0
            );
            assert_eq!(
                r610da_54f8e0(|ea| {
                    assert_eq!(ea, 0x009E_D650);
                    R610DA_9ED650[i]
                }),
                0
            );
            assert_eq!(
                r610da_517670(|ea| {
                    assert_eq!(ea, 0x0085_35E8);
                    R610DA_8535E8[i]
                }),
                0
            );
        }
        for i in 0..7 {
            let mut v = R610DA_686378[i];
            r610da_46ce60(&mut v);
            assert_eq!(v, R610DA_686378[i] + 1, "dump {i}");
            let mut wrap = u32::MAX;
            r610da_46ce60(&mut wrap);
            assert_eq!(wrap, 0);
        }
        for i in 0..7 {
            let mut v = R610DA_7419E4[i];
            r610da_4a9fd0(&mut v);
            assert_eq!(v, 2, "dump {i}");
            r610da_4a9ff0(&mut v);
            assert_eq!(v, 0, "dump {i}");
            let mut v = R610DA_7419F4[i];
            r610da_4ab610(&mut v);
            assert_eq!(v, 0xFF, "dump {i}");
            let mut v = R610DA_87EE80[i];
            r610da_5251b0(&mut v);
            assert_eq!(v, 0, "dump {i}");
        }
        assert_eq!(R610DA_7419F4, [319, 319, 311, 319, 311, 471, 503]);
        assert_eq!(R610DA_7419E4, [2; 7]);
        for i in 0..7 {
            let mut g = R610DA_5C763C[i];
            let got = r610da_570750(&mut g, R610DA_9E6D50[i], 0x10);
            assert_eq!(got, R610DA_9E6D50[i] + 0x10, "dump {i}");
            assert_eq!(g, got);
        }
        assert_eq!(R610DA_9E6D50, [4067, 3961, 3963, 4528, 4528, 2331, 5713]);
        let mut g = 0;
        assert_eq!(r610da_570750(&mut g, u32::MAX, 2), 1);
        assert_eq!(g, 1);
    }

    #[test]
    fn r610da_442760_selects_second_global_when_first_nonzero() {
        assert_eq!(R610DA_8287D4, [1; 7]);
        assert_eq!(R610DA_7C3D30, [1; 7]);
        for i in 0..7 {
            assert_eq!(r610da_442760(R610DA_8287D4[i], R610DA_7C3D30[i]), 1);
        }
        assert_eq!(r610da_442760(0, 0x1234), 0);
        assert_eq!(r610da_442760(7, 0), 0);
        assert_eq!(r610da_442760(7, 0x1234), 0x1234);
    }

    #[test]
    fn r610da_iat_thunks_and_tls_add_match_dump() {
        assert_eq!(R610DA_54DA40_IAT, 0x0058_F540);
        assert_eq!(R610DA_566934_IAT, 0x0058_F55C);
        for i in 0..7 {
            let expect = if i < 5 { 0x761A_3100 } else { 0x7673_3100 };
            assert_eq!(R610DA_IAT_58F540[i], expect);
            let expect = if i < 5 { 0x761A_3580 } else { 0x7673_3580 };
            assert_eq!(R610DA_IAT_58F55C[i], expect);
        }
        let mut called = false;
        let pid = r610da_54da40(|| {
            called = true;
            0x1234_5678
        });
        assert!(called);
        assert_eq!(pid, 0x1234_5678);
        let name = b"C:\\NFS4\\SAVEDATA";
        let attrs = r610da_566934(name, |n| {
            assert_eq!(n, name);
            0x20
        });
        assert_eq!(attrs, 0x20);
        assert_eq!(R610DA_5C5F4C, 0x0056_0AFC);
        assert_eq!(R610DA_5819D0_ADD, 0xC6);
        for i in 0..7 {
            assert_eq!(R610DA_9EED3C[i], 0x0019_FE68);
            assert_eq!(r610da_5819d0(R610DA_9EED3C[i]), 0x0019_FF2E, "dump {i}");
        }
        assert_eq!(r610da_5819d0(u32::MAX), 0xC5);
    }

    #[test]
    fn r610da_virtual_dispatch_selects_0x24_and_0x34_slots() {
        struct MockVt {
            calls24: Cell<u32>,
            calls34: Cell<u32>,
        }
        impl R610DaVtable for MockVt {
            fn slot_24(&self, arg: u32) -> i32 {
                self.calls24.set(self.calls24.get() + 1);
                arg as i32 + 0x24
            }
            fn slot_34(&self, arg: u32) -> i32 {
                self.calls34.set(self.calls34.get() + 1);
                arg as i32 - 0x34
            }
        }
        let vt = MockVt {
            calls24: Cell::new(0),
            calls34: Cell::new(0),
        };
        assert_eq!(r610da_5571b0(&vt, 0), 0x24);
        assert_eq!(r610da_5571b0(&vt, 1), 0x25);
        assert_eq!(r610da_557210(&vt, 0x34), 0);
        assert_eq!(r610da_557210(&vt, 0x40), 0x0C);
        assert_eq!(vt.calls24.get(), 2);
        assert_eq!(vt.calls34.get(), 2);
        // 7/7 dumps: object at 0x823D48 and [0x823D50] are zero, so the live
        // vtable target is not observable; only the dispatch contract is tested.
        assert_eq!(R610DA_823D48_OBJECT, [0; 7]);
        assert_eq!(R610DA_823D50_VTABLE, [0; 7]);
    }

    #[test]
    fn r610da_constant_argument_wrappers_match_dump() {
        assert_eq!(R610DA_546AA0_TIMEOUT, 0xFFFF_FFFF);
        let handles = [0x10u32, 0x20, 0x30];
        assert_eq!(r610da_546aa0(3, &handles, 1), Some(0x20));
        assert_eq!(r610da_546aa0(3, &handles, 0), Some(0x10));
        assert_eq!(r610da_546aa0(3, &handles, 3), None);
        assert_eq!(r610da_546aa0(3, &handles, -1), None);
        assert_eq!(r610da_546aa0(0, &handles, 0), None);

        assert_eq!(R610DA_5552E0_MODE, 1);
        let got = r610da_5552e0(0x11, 0x22, |a, b, c| {
            assert_eq!((a, b, c), (0x11, 1, 0x22));
            0x33
        });
        assert_eq!(got, 0x33);

        assert_eq!(R610DA_566D30_BIAS, 0x40);
        assert_eq!(r610da_566d30(0), 0);
        assert_eq!(r610da_566d30(0x40), 0);
        assert_eq!(r610da_566d30(0x41), 1);
        assert_eq!(r610da_566d30(0x100), 0xC0);
        assert_eq!(r610da_566d30(-1), -65);

        assert_eq!(R610DA_5704E0_MODE, 1);
        let got = r610da_5704e0(0xDEAD, 0xBEEF, 0x77, |a, b, c, d| {
            assert_eq!((a, b, c, d), (0xDEAD, 0xBEEF, 1, 0x77));
            0x55
        });
        assert_eq!(got, 0x55);
    }

    #[test]
    fn r610da_table_lookup_and_8af090_chain_match_dump() {
        assert_eq!(R610DA_54C348_COUNT_OFF, 8);
        assert_eq!(R610DA_54C348_FIRST_OFF, 0x14);
        assert_eq!(R610DA_54C348_STRIDE, 8);
        let offsets = [0x20u32, 0x40, 0x60];
        assert_eq!(r610da_54c348(0x1000, 3, &offsets, 0), Some(0x1020));
        assert_eq!(r610da_54c348(0x1000, 3, &offsets, 2), Some(0x1060));
        assert_eq!(r610da_54c348(0x1000, 3, &offsets, 3), None);
        assert_eq!(r610da_54c348(0x1000, 3, &offsets, u32::MAX), None);
        assert_eq!(r610da_54c348(0x1000, 0, &offsets, 0), None);
        assert_eq!(r610da_54c348(0xFFFF_FF00u32, 1, &[0x200], 0), Some(0x100));
        assert_eq!(R610DA_64F9C8, [0; 7]); // no live table instance in 7/7 dumps

        assert_eq!(R610DA_53B030_OBJ, 0x008A_F090);
        for i in 0..7 {
            assert_eq!(R610DA_8AF090_FIELD28[i], 0);
            assert_eq!(
                r610da_53b030(R610DA_8AF090_HEAD[i], R610DA_8AF090_FIELD28[i]),
                0,
                "dump {i}"
            );
        }
        assert_eq!(r610da_53b030(0, 0x1234), 0);
        assert_eq!(r610da_53b030(0x1000, 0x1234), 0x1234);
    }

    #[test]
    fn r610da_526220_uses_zero_87f334_handle() {
        assert_eq!(R610DA_526220_HANDLE_SRC, 0x0087_F334);
        assert_eq!(R610DA_87F334, [0; 7]);
        let handles = crate::retail_dump_align596_q::R596Q_54AFB0_PAIRFINAL_HANDLES;
        let valid = crate::retail_dump_align596_q::R596Q_54AFB0_PAIRFINAL_VALID;
        let mut refcount = 0u8;
        assert_eq!(r610da_526220(1, &mut refcount, &handles, &valid, 0), 1);
        assert_eq!(refcount, 0);
        assert_eq!(r610da_526220(1, &mut refcount, &handles, &valid, 0x4A0), 0);
        assert_eq!(refcount, 0);
        assert_eq!(r610da_526220(0, &mut refcount, &handles, &valid, 0), -10);
        assert_eq!(refcount, 0);
    }

    /// R646: dump-code Unicorn oracle for both 9-byte vtable forwarders.
    #[test]
    fn r646_610da_dump_code_unicorn_oracle_selects_only_its_slot() {
        use std::cell::RefCell;
        struct OracleVt {
            slot: usize,
            args24: RefCell<Vec<u32>>,
            args34: RefCell<Vec<u32>>,
        }
        impl R610DaVtable for OracleVt {
            fn slot_24(&self, arg: u32) -> i32 {
                self.args24.borrow_mut().push(arg);
                R646_610DA_ORACLE_SLOT24_RETS[self.slot] as i32
            }
            fn slot_34(&self, arg: u32) -> i32 {
                self.args34.borrow_mut().push(arg);
                R646_610DA_ORACLE_SLOT34_RETS[self.slot] as i32
            }
        }
        let mut rows = 0usize;
        for i in 0..R646_610DA_ORACLE_ARGS.len() {
            let a = R646_610DA_ORACLE_ARGS[i];
            let vt = OracleVt {
                slot: i,
                args24: RefCell::new(Vec::new()),
                args34: RefCell::new(Vec::new()),
            };
            assert_eq!(
                r610da_5571b0(&vt, a) as u32,
                R646_610DA_ORACLE_SLOT24_RETS[i]
            );
            assert_eq!(
                r610da_557210(&vt, a) as u32,
                R646_610DA_ORACLE_SLOT34_RETS[i]
            );
            assert_eq!(*vt.args24.borrow(), vec![a]);
            assert_eq!(*vt.args34.borrow(), vec![a]);
            rows += 1;
        }
        assert_eq!(rows, 5);
        // 7 dumps x 5 args x 2 targets = 70 oracle rows, all single-slot.
        assert_eq!(R646_610DA_ORACLE_ROWS, 70);
        assert_eq!(R646_610DA_ORACLE_TRAPS, 0);
        assert_eq!(R646_610DA_ORACLE_THIS, 0x1002_9100);
        // 7/7 dump objects are still zero: the oracle is scratch-only evidence.
        assert_eq!(R610DA_823D48_OBJECT, [0; 7]);
        assert_eq!(R610DA_823D50_VTABLE, [0; 7]);
    }
}
