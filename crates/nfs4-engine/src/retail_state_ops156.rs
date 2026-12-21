//! Hundred-and-fifty-sixth small batch: 7 OS/result and control-flow wrappers.

/// `sub_50FF10`: API result nonzero→dword_852E70=0, return result; zero→
/// dword_852E70=v2 and return v2. API result/v2 supplied.
pub fn sub_50ff10(api_result: i32, v2: i32, dword_852e70: &mut i32) -> i32 {
    if api_result != 0 {
        *dword_852e70 = 0;
        api_result
    } else {
        *dword_852e70 = v2;
        v2
    }
}
/// `sub_566CE0`: GetDiskFreeSpaceA result nonzero→bytes*sectors*free (u32),
/// zero→0.
pub fn sub_566ce0(api_result: u32, sectors: u32, bytes: u32, free: u32) -> u32 {
    if api_result != 0 {
        bytes.wrapping_mul(sectors).wrapping_mul(free)
    } else {
        api_result
    }
}
/// `sub_56EE10`: if cached page_size==0 load system_page; v3=page_size*ceil(size/page);
/// write *size=v3; return VirtualAlloc result (supplied).
pub fn sub_56ee10(size: &mut i32, page_size: &mut i32, system_page: i32, alloc_result: u32) -> u32 {
    if *page_size == 0 {
        *page_size = system_page;
    }
    let ps = *page_size;
    let v3 = ps.wrapping_mul((ps + *size - 1) / ps);
    *size = v3;
    alloc_result
}
/// `sub_566914`: proc_ptr from sub_5668FC; nonzero→call(a1) result, else0.
pub fn sub_566914(proc_ptr: u32, call_result: u32) -> u32 {
    if proc_ptr != 0 {
        call_result
    } else {
        0
    }
}
/// `sub_54AFB0`: gate on `byte_9EF370` (enabled != 0); disabled -> -10.
/// On the enabled path the critical section/refcount wrappers run
/// (`sub_54B904` / `sub_54B91C`, net zero) and `handle_lookup_result` is
/// `sub_564F18(handle)`: a non-negative slot index returns 0 (valid), any
/// negative result (-8) returns 1 (invalid).  Hex-Rays' `return v1` is an
/// uninitialised artifact; the disassembly at 0x54AFC8..0x54AFE6 explicitly
/// sets EDX to 1 when the lookup failed and to 0 on success before returning
/// EAX=EDX.
pub fn sub_54afb0(enabled: bool, handle_lookup_result: i32) -> i32 {
    if !enabled {
        -10
    } else if handle_lookup_result < 0 {
        1
    } else {
        0
    }
}
/// `sub_493F60`: if word88!=1 or (byte8&1)==0: call sub48F150, then return
/// sub491DC0 result (supplied; called flag records both path). Else return a1.
pub fn sub_493f60(
    word88: u16,
    byte8: u8,
    a1: i32,
    down_call_result: i32,
    called: &mut bool,
) -> i32 {
    if word88 != 1 || (byte8 & 1) == 0 {
        *called = true;
        down_call_result
    } else {
        a1
    }
}
/// `sub_46CE70`: result=sub_438230(dword_7C3D3C); v1 side value copied to
/// 687BC0/687BBC/687BC4; return result.
pub fn sub_46ce70(
    func_result: i32,
    v1: u32,
    dword_687bc0: &mut u32,
    dword_687bbc: &mut u32,
    dword_687bc4: &mut u32,
) -> i32 {
    *dword_687bc0 = v1;
    *dword_687bbc = v1;
    *dword_687bc4 = v1;
    func_result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn os_result_and_control_wrappers_match_decompile() {
        let mut g = 9i32;
        assert_eq!(sub_50ff10(5, 7, &mut g), 5);
        assert_eq!(g, 0);
        let mut g = 9i32;
        assert_eq!(sub_50ff10(0, 7, &mut g), 7);
        assert_eq!(g, 7);
        assert_eq!(sub_566ce0(0, 2, 512, 3), 0);
        assert_eq!(sub_566ce0(1, 2, 512, 3), 3072);
        let (mut size, mut page) = (1i32, 0i32);
        assert_eq!(sub_56ee10(&mut size, &mut page, 4096, 0xAA), 0xAA);
        assert_eq!((size, page), (4096, 4096));
        let mut size = 4097i32;
        let mut page = 4096i32;
        assert_eq!(sub_56ee10(&mut size, &mut page, 9999, 0xBB), 0xBB);
        assert_eq!((size, page), (8192, 4096));
        assert_eq!(sub_566914(0, 77), 0);
        assert_eq!(sub_566914(12, 77), 77);
        assert_eq!(sub_54afb0(false, 8), -10);
        assert_eq!(sub_54afb0(true, 8), 0);
        assert_eq!(sub_54afb0(true, -8), 1);
        let mut called = false;
        assert_eq!(sub_493f60(1, 1, 1234, 77, &mut called), 1234);
        assert!(!called);
        assert_eq!(sub_493f60(1, 0, 1234, 77, &mut called), 77);
        assert!(called);
        called = false;
        assert_eq!(sub_493f60(2, 1, 1234, 77, &mut called), 77);
        assert!(called);
        let (mut a, mut b, mut c) = (0u32, 0u32, 0u32);
        assert_eq!(sub_46ce70(55, 77, &mut a, &mut b, &mut c), 55);
        assert_eq!((a, b, c), (77, 77, 77));
    }

    #[test]
    fn sub_54afb0_uses_round596_dump_handle_table() {
        use crate::retail_dump_align596_q::{
            r596q_564f18, R596Q_54AFB0_PAIRFINAL_HANDLES, R596Q_54AFB0_PAIRFINAL_VALID,
        };

        let handles = &R596Q_54AFB0_PAIRFINAL_HANDLES;
        let valid = &R596Q_54AFB0_PAIRFINAL_VALID;
        let mut active = 0;
        for slot in 0..32 {
            // sub_564F18 returns the 0..31 slot index, or -8 when invalid.
            let lookup = r596q_564f18(handles[slot] as i32, handles, valid);
            if valid[slot] != 0 {
                assert_eq!(lookup, slot as i32);
                assert_eq!(sub_54afb0(true, lookup), 0, "active slot {slot}");
                active += 1;
            } else {
                assert_eq!(lookup, -8);
                assert_eq!(sub_54afb0(true, lookup), 1, "inactive slot {slot}");
            }
        }
        // pairfinal dump: 10 active of 32.
        assert_eq!(active, 10);
        // The disabled gate must not consult the lookup result.
        assert_eq!(sub_54afb0(false, 0), -10);
        assert_eq!(sub_54afb0(false, -8), -10);
    }
}
