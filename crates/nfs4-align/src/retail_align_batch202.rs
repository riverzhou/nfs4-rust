//! Retail 4.50 alignment batch 202 (`0x00500000..0x00590000`).
//!
//! Each item restates one Hex-Rays body from `re/decompiled/all/*.c` for an
//! entry that was still `untouched`, non-library, non-thunk and
//! `decompiled_ok` in `docs/data/function_inventory.json`.  External callees
//! are closures so the argument order, constants, table indices and masked
//! writes can be checked from the decompiled body without running retail
//! code.  Every test is an integer or bit-level assertion; no screenshot,
//! MAE or SSIM signal is involved.

#![allow(dead_code)]

/// `LINE_E_UNEXPECTED` returned by the TAPI lazy-binding wrappers in
/// `0x0058A000..0x0058B500`: `0x80000049` as a signed dword.
pub const LINE_E_UNEXPECTED: i32 = -2_147_483_575;
/// `0x80000049` as the unsigned return type used by the decompiler.
pub const LINE_E_UNEXPECTED_U32: u32 = 0x8000_0049;

/// `sub_548BEC` (0x00548BEC): forward `(this, a3)` to `sub_564F70`.
/// `a2` and `a4` are not read in the body.
pub fn sub_548bec(this: i32, a3: i32, call: impl FnOnce(i32, i32) -> i32) -> i32 {
    call(this, a3)
}

/// `sub_548C14` (0x00548C14): `printf_(a1, &a2)` then return `fflush_(0)`.
pub fn sub_548c14(
    a1: i32,
    a2: u8,
    printf: impl FnOnce(i32, u8),
    fflush: impl FnOnce(i32) -> i32,
) -> i32 {
    printf(a1, a2);
    fflush(0)
}

/// `sub_548C44` (0x00548C44): `return fflush_(this)`.
pub fn sub_548c44(this: i32, fflush: impl FnOnce(i32) -> i32) -> i32 {
    fflush(this)
}

/// `sub_54A830` (0x0054A830): `limit = dword_9E6D54 + a1`; while the global
/// is still below `limit` and the last `sub_54A790()` result is zero, call
/// `sub_54A790()` again.  Return the last result.
pub fn sub_54a830(counter: &mut i32, a1: i32, mut step: impl FnMut(&mut i32) -> i32) -> i32 {
    let limit = counter.wrapping_add(a1);
    let mut i = 0;
    while *counter < limit && i == 0 {
        i = step(counter);
    }
    i
}

/// `sub_54C0F0` (0x0054C0F0): call `sub_54C0B0(a1, nullptr, out, a2,
/// &unk_9E7F98)`; on a non-null result return `a1 + out[0]`, otherwise null.
/// `Some` models a non-null pointer, so the closure's `true` is that pointer.
pub fn sub_54c0f0(
    a1: i32,
    a2: i32,
    call: impl FnOnce(i32, i32, &mut [u32; 4], i32, i32) -> bool,
) -> Option<i32> {
    let mut out = [0u32; 4];
    if call(a1, a2, &mut out, 0, 0x009E_7F98) {
        Some(a1.wrapping_add(out[0] as i32))
    } else {
        None
    }
}

/// `sub_54CA20` (0x0054CA20): return `sub_54CA40()`.
pub fn sub_54ca20(call: impl FnOnce() -> i32) -> i32 {
    call()
}

/// `sub_54D4E7` (0x0054D4E7): `RtlUnwind(a1, &loc_54D4FC, nullptr, nullptr)`.
pub fn sub_54d4e7(a1: i32, unwind: impl FnOnce(i32, i32, i32, i32)) {
    unwind(a1, 0x0054_D4FC, 0, 0);
}

/// `sub_54D630` (0x0054D630): return `sub_566DA0()`.
pub fn sub_54d630(call: impl FnOnce() -> i32) -> i32 {
    call()
}

/// `sub_54D790` (0x0054D790): save `dword_5C39B0`, install `a5`, call
/// `sub_54D640(a1, a2, a3, a4)`, restore the saved global and return the
/// helper result.  A `Cell` models the global so the callee can observe the
/// temporarily installed value without aliasing a `&mut`.
pub fn sub_54d790(
    global: &std::cell::Cell<i32>,
    a5: i32,
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    call: impl FnOnce(i32, i32, i32, i32) -> i32,
) -> i32 {
    let saved = global.get();
    global.set(a5);
    let result = call(a1, a2, a3, a4);
    global.set(saved);
    result
}

/// `sub_54DC20` (0x0054DC20): with a null `hWnd` return false.  With
/// `a3 != 0` call `SendNotifyMessageA(hWnd, a1, a4, a2)` and return
/// `result == 0`; otherwise call `PostMessageA(hWnd, a1, a4, a2)` and return
/// true on success, else `return GetLastError() == 0`.
pub fn sub_54dc20(
    hwnd: i32,
    a1: u32,
    a2: usize,
    a3: i32,
    a4: usize,
    mut send_notify: impl FnMut(i32, u32, usize, usize) -> u32,
    mut post: impl FnMut(i32, u32, usize, usize) -> bool,
    mut get_last_error: impl FnMut() -> u32,
) -> bool {
    if hwnd == 0 {
        return false;
    }
    let last = if a3 != 0 {
        send_notify(hwnd, a1, a4, a2)
    } else if post(hwnd, a1, a4, a2) {
        // v5 is still zero on the PostMessageA success path.
        return true;
    } else {
        get_last_error()
    };
    last == 0
}

/// `sub_54F2D0` (0x0054F2D0): `height = GetSystemMetrics(1)`,
/// `width = GetSystemMetrics(0)`, return `sub_54F1C0(0, 0, height, width)`.
pub fn sub_54f2d0(
    mut get_system_metrics: impl FnMut(i32) -> i32,
    apply: impl FnOnce(i32, i32, i32, i32) -> i32,
) -> i32 {
    let height = get_system_metrics(1);
    let width = get_system_metrics(0);
    apply(0, 0, height, width)
}

/// `sub_54F930` (0x0054F930): `return DirectDrawEnumerateA(Callback, a1)`.
/// `Callback` is `re/decompiled/all/00551490_Callback.c` at `0x00551490`.
pub fn sub_54f930(a1: i32, enumerate: impl FnOnce(i32, i32) -> i32) -> i32 {
    enumerate(0x0055_1490, a1)
}

/// `sub_551B90` (0x00551B90): return `sub_551B00(this)`.
pub fn sub_551b90(this: i32, call: impl FnOnce(i32) -> i32) -> i32 {
    call(this)
}

/// `sub_551DC0` (0x00551DC0): return `sub_551D10(a1)`.
pub fn sub_551dc0(a1: i32, call: impl FnOnce(i32) -> i32) -> i32 {
    call(a1)
}

/// `sub_5520C0` (0x005520C0): lazily create `dword_5C4350` with
/// `sub_555490()`, set `dword_9E94D4 = 1`, then return `sub_547C8C()`.
pub fn sub_5520c0(
    lazy_lock: &mut i32,
    flag: &mut i32,
    mut create_lock: impl FnMut() -> i32,
    tail: impl FnOnce() -> i32,
) -> i32 {
    if *lazy_lock == 0 {
        *lazy_lock = create_lock();
    }
    *flag = 1;
    tail()
}

/// `sub_555210` (0x00555210): `sub_545990(aSoftfont, a1, dword_5C3998)`.
pub fn sub_555210(
    a1: i32,
    a_softfont: i32,
    dword_5c3998: i32,
    call: impl FnOnce(i32, i32, i32) -> i32,
) -> i32 {
    call(a_softfont, a1, dword_5c3998)
}

/// `sub_557C10` (0x00557C10): return `sub_558360(this)`.
pub fn sub_557c10(this: i32, call: impl FnOnce(i32) -> i32) -> i32 {
    call(this)
}

/// `sub_557FF0` (0x00557FF0): enter the critical section, send `66` bytes
/// from `buf` on socket `s` to `a1` with length `14`, then leave.
pub fn sub_557ff0(
    a1: i32,
    s: i32,
    buf: i32,
    critical_section: i32,
    enter: impl FnOnce(i32),
    sendto: impl FnOnce(i32, i32, i32, i32, i32, i32) -> i32,
    leave: impl FnOnce(i32),
) {
    enter(critical_section);
    let _ = sendto(s, buf, 66, 0, a1, 14);
    leave(critical_section);
}

/// `sub_5592D0` (0x005592D0): when `a2 != 0` write word `1` at `a2+44`, then
/// return `sub_557390(a2, &unk_5C582C, 0, a1)`.
pub fn sub_5592d0(
    a1: i32,
    a2: i32,
    state_word: Option<&mut u16>,
    call: impl FnOnce(i32, i32, i32, i32) -> i32,
) -> i32 {
    if let Some(word) = state_word {
        if a2 != 0 {
            *word = 1;
        }
    }
    call(a2, 0x005C_582C, 0, a1)
}

/// `sub_55B070` (0x0055B070): `a1[0] = GetSystemMetrics(0)`,
/// `a1[1] = GetSystemMetrics(1)`, `a1[2] = 0`; returns the height.
pub fn sub_55b070(out: &mut [i32; 3], mut get_system_metrics: impl FnMut(i32) -> i32) -> i32 {
    out[0] = get_system_metrics(0);
    let height = get_system_metrics(1);
    out[1] = height;
    out[2] = 0;
    height
}

/// `sub_55B820` (0x0055B820): `sub_545990(aThrashfont, a1, dword_5C3998)`.
pub fn sub_55b820(
    a1: i32,
    a_thrashfont: i32,
    dword_5c3998: i32,
    call: impl FnOnce(i32, i32, i32) -> i32,
) -> i32 {
    call(a_thrashfont, a1, dword_5c3998)
}

/// `sub_55F2B0` (0x0055F2B0): return `sub_576180()`.
pub fn sub_55f2b0(call: impl FnOnce() -> i32) -> i32 {
    call()
}

/// `sub_55F300` (0x0055F300): return `sub_5761E0()`.
pub fn sub_55f300(call: impl FnOnce() -> i32) -> i32 {
    call()
}

/// `sub_55F510` (0x0055F510): return `sub_5761E0()`.
pub fn sub_55f510(call: impl FnOnce() -> i32) -> i32 {
    call()
}

/// `sub_55F520` (0x0055F520): return `sub_576180()`.
pub fn sub_55f520(call: impl FnOnce() -> i32) -> i32 {
    call()
}

/// `sub_55F560` (0x0055F560): return `sub_575E40(this)`.
pub fn sub_55f560(this: i32, call: impl FnOnce(i32) -> i32) -> i32 {
    call(this)
}

/// `sub_560AFC` (0x00560AFC): return `nullsub_3()`.
pub fn sub_560afc(call: impl FnOnce() -> i32) -> i32 {
    call()
}

/// `sub_566D40` (0x00566D40): `SetLastError(0)`, then return
/// `SetCurrentDirectoryA(a1)`.
pub fn sub_566d40(
    a1: i32,
    set_last_error: impl FnOnce(u32),
    set_current_directory: impl FnOnce(i32) -> bool,
) -> bool {
    set_last_error(0);
    set_current_directory(a1)
}

/// `sub_566D60` (0x00566D60): `SetLastError(0)`, then return
/// `GetCurrentDirectoryA(0x1FF, a1)`.
pub fn sub_566d60(
    a1: i32,
    set_last_error: impl FnOnce(u32),
    get_current_directory: impl FnOnce(u32, i32) -> u32,
) -> u32 {
    set_last_error(0);
    get_current_directory(0x1FF, a1)
}

/// `sub_566F70` (0x00566F70): `SetLastError(0)`, then return `DeleteFileA(a1)`.
pub fn sub_566f70(
    a1: i32,
    set_last_error: impl FnOnce(u32),
    delete_file: impl FnOnce(i32) -> bool,
) -> bool {
    set_last_error(0);
    delete_file(a1)
}

/// `sub_569020` (0x00569020): clear `dword_5C39B0`, call
/// `sub_54CA40(a1, 0)` returning `(result, v3)`, store `v3` into
/// `dword_5C39B0`, copy `0x38` bytes from `a1 + 14` to `unk_5C44A8` and
/// return `result`.
pub fn sub_569020(
    source: &[u8; 70],
    global: &mut i32,
    copied: &mut [u8; 56],
    call: impl FnOnce(&[u8; 70], i32, i32) -> (i32, i32),
) -> i32 {
    *global = 0;
    let (result, v3) = call(source, 0, *global);
    *global = v3;
    copied.copy_from_slice(&source[14..70]);
    result
}

/// `sub_56AC40` (0x0056AC40): reject a pattern containing `*` or `?` with
/// `-1`; otherwise `FindFirstFileA` and return its `dwFileAttributes`, or
/// `-1` when the lookup fails.  The string stops at its NUL terminator.
pub fn sub_56ac40(pattern: &[u8], find_first_file: impl FnOnce(&[u8]) -> Option<i32>) -> i32 {
    let len = pattern
        .iter()
        .position(|&byte| byte == 0)
        .unwrap_or(pattern.len());
    let name = &pattern[..len];
    if name.contains(&b'*') || name.contains(&b'?') {
        return -1;
    }
    find_first_file(name).unwrap_or(-1)
}

/// `sub_56B110` (0x0056B110): call `dword_A11338(a1, &v2)` with a
/// `0x1908`-byte stack buffer and return `dword_A11334()`.
pub fn sub_56b110(
    a1: i32,
    mut prepare: impl FnMut(i32, &mut [u8; 0x1908]),
    tail: impl FnOnce() -> i32,
) -> i32 {
    let mut buffer = [0u8; 0x1908];
    prepare(a1, &mut buffer);
    tail()
}

/// `sub_56E5E0` (0x0056E5E0): enter the critical section at `*(a1 + 24)`,
/// call `sub_56E540(a1, a2)`, leave it and return the result.
pub fn sub_56e5e0(
    a1: i32,
    a2: i32,
    lock: i32,
    enter: impl FnOnce(i32),
    call: impl FnOnce(i32, i32) -> i32,
    leave: impl FnOnce(i32),
) -> i32 {
    enter(lock);
    let result = call(a1, a2);
    leave(lock);
    result
}

/// `sub_56EE80` (0x0056EE80): return `VirtualFree(a1, 0, 0x8000)`.
pub fn sub_56ee80(a1: i32, virtual_free: impl FnOnce(i32, usize, u32) -> bool) -> bool {
    virtual_free(a1, 0, 0x8000)
}

/// `sub_571590` (0x00571590):
/// `sub_56E540(&unk_9EC33C, sub_571430)`.
pub fn sub_571590(call: impl FnOnce(i32, i32) -> i32) -> i32 {
    call(0x009E_C33C, 0x0057_1430)
}

/// `sub_572998` (0x00572998):
/// `_wcpp_4_fatal_runtime_error__(v1, 1, a1)` (declared noreturn).
pub fn sub_572998(a1: i32, v1: i32, fatal: impl FnOnce(i32, i32, i32)) {
    fatal(v1, 1, a1);
}

/// `sub_578C90` (0x00578C90): return `off_5C5F4C() + 4`.
pub fn sub_578c90(get_off: impl FnOnce() -> i32) -> i32 {
    get_off().wrapping_add(4)
}

/// `sub_5804B0` (0x005804B0): return `sub_54A790()`.
pub fn sub_5804b0(call: impl FnOnce() -> i32) -> i32 {
    call()
}

/// `sub_5819D0` (0x005819D0): return `off_5C5F4C() + 198`.
pub fn sub_5819d0(get_off: impl FnOnce() -> i32) -> i32 {
    get_off().wrapping_add(198)
}

/// Shared body of the TAPI lazy-binding wrappers:
/// `if (slot != 0 || (result = resolve(slot)) == 0) { result = 0x80000049;
/// if (slot != -1) return invoke(slot); } else slot = -1; return result;`
fn tapi_lazy_bind(
    slot: &mut i32,
    mut resolve: impl FnMut(&mut i32) -> i32,
    mut invoke: impl FnMut(i32) -> i32,
) -> i32 {
    let mut result = 0;
    let available = *slot != 0 || {
        result = resolve(slot);
        result == 0
    };
    if available {
        result = LINE_E_UNEXPECTED;
        if *slot != -1 {
            return invoke(*slot);
        }
    } else {
        *slot = -1;
    }
    result
}

/// `sub_58A203` (0x0058A203): six-argument TAPI lazy wrapper for
/// `dword_5CAB8C` / `aLineconfigdial`.
pub fn sub_58a203(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    slot: &mut i32,
    resolve: impl FnMut(&mut i32) -> i32,
    mut call: impl FnMut(i32, i32, i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    tapi_lazy_bind(slot, resolve, |target| call(target, a1, a2, a3, a4, a5, a6))
}

/// `sub_58A258` (0x0058A258): six-argument TAPI lazy wrapper for
/// `dword_5CAB90` / `aLineconfigdial_0`.
pub fn sub_58a258(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    slot: &mut i32,
    resolve: impl FnMut(&mut i32) -> i32,
    mut call: impl FnMut(i32, i32, i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    tapi_lazy_bind(slot, resolve, |target| call(target, a1, a2, a3, a4, a5, a6))
}

/// `sub_58A2AD` (0x0058A2AD): six-argument TAPI lazy wrapper for
/// `dword_5CAB94` / `aLineconfigdial_1`.
pub fn sub_58a2ad(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    slot: &mut i32,
    resolve: impl FnMut(&mut i32) -> i32,
    mut call: impl FnMut(i32, i32, i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    tapi_lazy_bind(slot, resolve, |target| call(target, a1, a2, a3, a4, a5, a6))
}

/// `sub_58A349` (0x0058A349): one-argument TAPI lazy wrapper for
/// `dword_5CAB9C` / `aLinedeallocate`.
pub fn sub_58a349(
    a1: i32,
    slot: &mut i32,
    resolve: impl FnMut(&mut i32) -> i32,
    mut call: impl FnMut(i32, i32) -> i32,
) -> i32 {
    tapi_lazy_bind(slot, resolve, |target| call(target, a1))
}

/// `sub_58A769` (0x0058A769): four-argument TAPI lazy wrapper for
/// `dword_5CABD0` / `aLinegeneratedi`.
pub fn sub_58a769(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    slot: &mut i32,
    resolve: impl FnMut(&mut i32) -> i32,
    mut call: impl FnMut(i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    tapi_lazy_bind(slot, resolve, |target| call(target, a1, a2, a3, a4))
}

/// `sub_58B2FE` (0x0058B2FE): four-argument TAPI lazy wrapper for
/// `dword_5CAC68` / `aLinegetnewcall`.
pub fn sub_58b2fe(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    slot: &mut i32,
    resolve: impl FnMut(&mut i32) -> i32,
    mut call: impl FnMut(i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    tapi_lazy_bind(slot, resolve, |target| call(target, a1, a2, a3, a4))
}

/// `sub_58B483` (0x0058B483): six-argument TAPI lazy wrapper for
/// `dword_5CAC7C` / `aLinegetida`.
pub fn sub_58b483(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    slot: &mut i32,
    resolve: impl FnMut(&mut i32) -> i32,
    mut call: impl FnMut(i32, i32, i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    tapi_lazy_bind(slot, resolve, |target| call(target, a1, a2, a3, a4, a5, a6))
}

/// `sub_58B4D8` (0x0058B4D8): six-argument TAPI lazy wrapper for
/// `dword_5CAC80` / `aLinegetidw`.
pub fn sub_58b4d8(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    slot: &mut i32,
    resolve: impl FnMut(&mut i32) -> i32,
    mut call: impl FnMut(i32, i32, i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    tapi_lazy_bind(slot, resolve, |target| call(target, a1, a2, a3, a4, a5, a6))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn sub_548bec_forwards_this_and_third_argument() {
        let result = sub_548bec(0x100, 0x30, |this, a3| {
            assert_eq!((this, a3), (0x100, 0x30));
            0x55
        });
        assert_eq!(result, 0x55);
    }

    #[test]
    fn sub_548c14_prints_one_byte_then_flushes_stdout() {
        let mut seen = None;
        let result = sub_548c14(
            0x1234,
            0x41,
            |a1, a2| seen = Some((a1, a2)),
            |handle| {
                assert_eq!(handle, 0);
                0x77
            },
        );
        assert_eq!(seen, Some((0x1234, 0x41)));
        assert_eq!(result, 0x77);
    }

    #[test]
    fn sub_548c44_flushes_its_argument() {
        assert_eq!(sub_548c44(0x901, |handle| handle + 1), 0x902);
    }

    #[test]
    fn sub_54a830_stops_on_deadline_or_nonzero_step() {
        let mut counter = 10;
        let mut calls = 0;
        let result = sub_54a830(&mut counter, 3, |counter| {
            calls += 1;
            *counter += 1;
            0
        });
        assert_eq!((counter, calls, result), (13, 3, 0));

        let mut counter = 10;
        let result = sub_54a830(&mut counter, 5, |counter| {
            *counter += 2;
            9
        });
        assert_eq!((counter, result), (12, 9));

        let mut counter = 10;
        let result = sub_54a830(&mut counter, 0, |_| panic!("must not step"));
        assert_eq!((counter, result), (10, 0));
    }

    #[test]
    fn sub_54c0f0_returns_a1_plus_out_offset_or_null() {
        let result = sub_54c0f0(0x1000, 7, |a1, a2, out, zero, tag| {
            assert_eq!((a1, a2, zero, tag), (0x1000, 7, 0, 0x009E_7F98));
            out[0] = 0x20;
            true
        });
        assert_eq!(result, Some(0x1020));

        let result = sub_54c0f0(0x1000, 7, |_, _, _, _, _| false);
        assert_eq!(result, None);
    }

    #[test]
    fn sub_54ca20_and_sub_54d630_return_their_tail_calls() {
        assert_eq!(sub_54ca20(|| 0x111), 0x111);
        assert_eq!(sub_54d630(|| 0x222), 0x222);
    }

    #[test]
    fn sub_54d4e7_unwinds_to_the_fixed_target_ip() {
        let mut seen = None;
        sub_54d4e7(0x3000, |frame, target, record, value| {
            seen = Some((frame, target, record, value));
        });
        assert_eq!(seen, Some((0x3000, 0x0054_D4FC, 0, 0)));
    }

    #[test]
    fn sub_54d790_installs_and_restores_dword_5c39b0() {
        let global = std::cell::Cell::new(0x11);
        let result = sub_54d790(&global, 0x22, 1, 2, 3, 4, |a1, a2, a3, a4| {
            assert_eq!(global.get(), 0x22);
            assert_eq!((a1, a2, a3, a4), (1, 2, 3, 4));
            0x33
        });
        assert_eq!(result, 0x33);
        assert_eq!(global.get(), 0x11);
    }

    #[test]
    fn sub_54dc20_dispatches_send_notify_or_post_message() {
        let mut sent = None;
        let result = sub_54dc20(
            0x10,
            0x20,
            0x30,
            1,
            0x40,
            |hwnd, msg, wparam, lparam| {
                sent = Some((hwnd, msg, wparam, lparam));
                0
            },
            |_, _, _, _| panic!("post must not run"),
            || panic!("last error must not be read"),
        );
        assert!(result);
        assert_eq!(sent, Some((0x10, 0x20, 0x40, 0x30)));

        let result = sub_54dc20(
            0x10,
            0x20,
            0x30,
            1,
            0x40,
            |_, _, _, _| 5,
            |_, _, _, _| panic!("post must not run"),
            || panic!("last error must not be read"),
        );
        assert!(!result);

        let mut posted = None;
        let result = sub_54dc20(
            0x10,
            0x20,
            0x30,
            0,
            0x40,
            |_, _, _, _| panic!("send must not run"),
            |hwnd, msg, wparam, lparam| {
                posted = Some((hwnd, msg, wparam, lparam));
                true
            },
            || panic!("last error must not be read after success"),
        );
        assert!(result);
        assert_eq!(posted, Some((0x10, 0x20, 0x40, 0x30)));

        let result = sub_54dc20(
            0x10,
            0x20,
            0x30,
            0,
            0x40,
            |_, _, _, _| panic!("send must not run"),
            |_, _, _, _| false,
            || 0,
        );
        assert!(result);

        let result = sub_54dc20(
            0x10,
            0x20,
            0x30,
            0,
            0x40,
            |_, _, _, _| panic!("send must not run"),
            |_, _, _, _| false,
            || 3,
        );
        assert!(!result);

        let result = sub_54dc20(
            0,
            0x20,
            0x30,
            0,
            0x40,
            |_, _, _, _| panic!("send must not run"),
            |_, _, _, _| panic!("post must not run"),
            || panic!("last error must not be read"),
        );
        assert!(!result);
    }

    #[test]
    fn sub_54f2d0_reads_height_then_width_and_builds_rect() {
        let mut order = Vec::new();
        let result = sub_54f2d0(
            |index| {
                order.push(index);
                if index == 1 {
                    1080
                } else {
                    1920
                }
            },
            |x, y, height, width| {
                assert_eq!((x, y, height, width), (0, 0, 1080, 1920));
                0x77
            },
        );
        assert_eq!(order, [1, 0]);
        assert_eq!(result, 0x77);
    }

    #[test]
    fn sub_54f930_passes_the_callback_address_and_argument() {
        let result = sub_54f930(0x44, |callback, a1| {
            assert_eq!((callback, a1), (0x0055_1490, 0x44));
            0
        });
        assert_eq!(result, 0);
    }

    #[test]
    fn simple_forwarders_pass_the_original_argument() {
        assert_eq!(sub_551b90(0x77, |x| x + 1), 0x78);
        assert_eq!(sub_551dc0(0x77, |x| x + 2), 0x79);
        assert_eq!(sub_557c10(0x77, |x| x + 3), 0x7a);
        assert_eq!(sub_55f560(0x77, |x| x + 4), 0x7b);
        assert_eq!(sub_55f2b0(|| 0x101), 0x101);
        assert_eq!(sub_55f300(|| 0x102), 0x102);
        assert_eq!(sub_55f510(|| 0x103), 0x103);
        assert_eq!(sub_55f520(|| 0x104), 0x104);
        assert_eq!(sub_560afc(|| 0x105), 0x105);
        assert_eq!(sub_5804b0(|| 0x106), 0x106);
    }

    #[test]
    fn sub_5520c0_creates_the_lock_once_and_sets_flag() {
        let mut lock = 0;
        let mut flag = 0;
        let mut created = 0;
        let result = sub_5520c0(
            &mut lock,
            &mut flag,
            || {
                created += 1;
                0xABC
            },
            || 5,
        );
        assert_eq!((result, lock, flag, created), (5, 0xABC, 1, 1));

        let result = sub_5520c0(&mut lock, &mut flag, || panic!("lock already exists"), || 6);
        assert_eq!((result, lock, flag, created), (6, 0xABC, 1, 1));
    }

    #[test]
    fn sub_555210_and_sub_55b820_forward_their_font_label() {
        let result = sub_555210(0xA1, 0x5F0F, 0x33, |label, a1, g| {
            assert_eq!((label, a1, g), (0x5F0F, 0xA1, 0x33));
            0x71
        });
        assert_eq!(result, 0x71);

        let result = sub_55b820(0xA1, 0x7F0F, 0x44, |label, a1, g| {
            assert_eq!((label, a1, g), (0x7F0F, 0xA1, 0x44));
            0x72
        });
        assert_eq!(result, 0x72);
    }

    #[test]
    fn sub_557ff0_sends_66_bytes_with_fourteen_byte_address() {
        let events: RefCell<Vec<(i32, [i32; 6])>> = RefCell::new(Vec::new());
        sub_557ff0(
            0xAA,
            0x11,
            0x22,
            0x1234,
            |cs| events.borrow_mut().push((1, [cs, 0, 0, 0, 0, 0])),
            |s, buf, len, flags, addr, addrlen| {
                events
                    .borrow_mut()
                    .push((2, [s, buf, len, flags, addr, addrlen]));
                66
            },
            |cs| events.borrow_mut().push((3, [cs, 0, 0, 0, 0, 0])),
        );
        assert_eq!(
            *events.borrow(),
            vec![
                (1, [0x1234, 0, 0, 0, 0, 0]),
                (2, [0x11, 0x22, 66, 0, 0xAA, 14]),
                (3, [0x1234, 0, 0, 0, 0, 0]),
            ]
        );
    }

    #[test]
    fn sub_5592d0_sets_state_one_and_forwards_four_arguments() {
        let mut word = 0u16;
        let result = sub_5592d0(0x9, 0x77, Some(&mut word), |a2, table, zero, a1| {
            assert_eq!((a2, table, zero, a1), (0x77, 0x005C_582C, 0, 0x9));
            0x333
        });
        assert_eq!((result, word), (0x333, 1));

        let mut word = 0xDEADu16;
        let result = sub_5592d0(0x9, 0, Some(&mut word), |a2, table, zero, a1| {
            assert_eq!((a2, table, zero, a1), (0, 0x005C_582C, 0, 0x9));
            0
        });
        assert_eq!((result, word), (0, 0xDEAD));
    }

    #[test]
    fn sub_55b070_writes_width_height_and_zero() {
        let mut out = [-1, -1, -1];
        let mut order = Vec::new();
        let height = sub_55b070(&mut out, |index| {
            order.push(index);
            if index == 0 {
                1920
            } else {
                1080
            }
        });
        assert_eq!(height, 1080);
        assert_eq!(out, [1920, 1080, 0]);
        assert_eq!(order, [0, 1]);
    }

    #[test]
    fn sub_566d40_sets_last_error_before_chdir() {
        let events = RefCell::new(Vec::new());
        let ok = sub_566d40(
            0x55,
            |err| events.borrow_mut().push((1, err as i32)),
            |path| {
                events.borrow_mut().push((2, path));
                true
            },
        );
        assert!(ok);
        assert_eq!(*events.borrow(), vec![(1, 0), (2, 0x55)]);
    }

    #[test]
    fn sub_566d60_sets_last_error_and_passes_0x1ff() {
        let events = RefCell::new(Vec::new());
        let n = sub_566d60(
            0x55,
            |err| events.borrow_mut().push((1, err as i32)),
            |cap, path| {
                events.borrow_mut().push((2, cap as i32));
                events.borrow_mut().push((3, path));
                0x123
            },
        );
        assert_eq!(n, 0x123);
        assert_eq!(*events.borrow(), vec![(1, 0), (2, 0x1FF), (3, 0x55)]);
    }

    #[test]
    fn sub_566f70_sets_last_error_before_delete() {
        let events = RefCell::new(Vec::new());
        let ok = sub_566f70(
            0x55,
            |err| events.borrow_mut().push((1, err as i32)),
            |path| {
                events.borrow_mut().push((2, path));
                false
            },
        );
        assert!(!ok);
        assert_eq!(*events.borrow(), vec![(1, 0), (2, 0x55)]);
    }

    #[test]
    fn sub_569020_clears_global_copies_56_bytes_and_restores_result() {
        let mut source = [0u8; 70];
        for (i, byte) in source.iter_mut().enumerate() {
            *byte = i as u8;
        }
        let mut global = 99;
        let mut copied = [0u8; 56];
        let result = sub_569020(&source, &mut global, &mut copied, |src, arg, current| {
            assert_eq!(arg, 0);
            assert_eq!(current, 0);
            assert_eq!(src[0], 0);
            (0x77, 0x88)
        });
        assert_eq!(result, 0x77);
        assert_eq!(global, 0x88);
        for (i, byte) in copied.iter().enumerate() {
            assert_eq!(*byte, (i + 14) as u8);
        }
    }

    #[test]
    fn sub_56ac40_rejects_wildcards_and_returns_file_attributes() {
        let mut called = false;
        let result = sub_56ac40(b"track*.frd", |_| {
            called = true;
            panic!("must not search wildcard")
        });
        assert_eq!(result, -1);
        assert!(!called);

        let result = sub_56ac40(b"track?.frd", |_| panic!("must not search wildcard"));
        assert_eq!(result, -1);

        let result = sub_56ac40(b"track01.frd\0junk", |name| {
            assert_eq!(name, b"track01.frd");
            Some(0x20)
        });
        assert_eq!(result, 0x20);

        let result = sub_56ac40(b"missing.frd", |_| None);
        assert_eq!(result, -1);
    }

    #[test]
    fn sub_56b110_prepares_a_0x1908_byte_buffer_then_tails() {
        let mut seen = None;
        let result = sub_56b110(
            0x77,
            |a1, buffer| {
                assert_eq!(buffer.len(), 0x1908);
                seen = Some(a1);
            },
            || 0x4242,
        );
        assert_eq!(seen, Some(0x77));
        assert_eq!(result, 0x4242);
    }

    #[test]
    fn sub_56e5e0_locks_calls_helper_and_unlocks() {
        let events = RefCell::new(Vec::new());
        let result = sub_56e5e0(
            0x100,
            0x200,
            0x2030,
            |lock| events.borrow_mut().push((1, lock)),
            |a1, a2| {
                events.borrow_mut().push((2, a1));
                events.borrow_mut().push((2, a2));
                0x55
            },
            |lock| events.borrow_mut().push((3, lock)),
        );
        assert_eq!(result, 0x55);
        assert_eq!(
            *events.borrow(),
            vec![(1, 0x2030), (2, 0x100), (2, 0x200), (3, 0x2030)]
        );
    }

    #[test]
    fn sub_56ee80_frees_with_mem_release_flag() {
        let result = sub_56ee80(0x7788, |addr, size, kind| {
            assert_eq!((addr, size, kind), (0x7788, 0, 0x8000));
            true
        });
        assert!(result);
    }

    #[test]
    fn sub_571590_registers_the_fixed_handler_address() {
        let result = sub_571590(|object, handler| {
            assert_eq!((object, handler), (0x009E_C33C, 0x0057_1430));
            0x66
        });
        assert_eq!(result, 0x66);
    }

    #[test]
    fn sub_572998_raises_fatal_runtime_error_with_one() {
        let mut seen = None;
        sub_572998(0x42, 0x77, |v1, one, a1| {
            seen = Some((v1, one, a1));
        });
        assert_eq!(seen, Some((0x77, 1, 0x42)));
    }

    #[test]
    fn sub_578c90_and_sub_5819d0_add_fixed_offsets() {
        assert_eq!(sub_578c90(|| 0x100), 0x104);
        assert_eq!(sub_5819d0(|| 0x100), 0x1C6);
    }

    #[test]
    fn lazy_binding_wrappers_match_slots_error_and_arities() {
        let mut slot = 0;
        let result = sub_58a203(
            1,
            2,
            3,
            4,
            5,
            6,
            &mut slot,
            |cache| {
                *cache = 0x9001;
                0
            },
            |target, a1, a2, a3, a4, a5, a6| {
                assert_eq!((target, a1, a2, a3, a4, a5, a6), (0x9001, 1, 2, 3, 4, 5, 6));
                0x111
            },
        );
        assert_eq!((result, slot), (0x111, 0x9001));

        let mut slot = 0x9002;
        let result = sub_58a258(
            1,
            2,
            3,
            4,
            5,
            6,
            &mut slot,
            |_| panic!("cached slot"),
            |target, a1, a2, a3, a4, a5, a6| {
                assert_eq!((target, a1, a2, a3, a4, a5, a6), (0x9002, 1, 2, 3, 4, 5, 6));
                0x112
            },
        );
        assert_eq!((result, slot), (0x112, 0x9002));

        let mut slot = 0x9003;
        let result = sub_58a2ad(
            1,
            2,
            3,
            4,
            5,
            6,
            &mut slot,
            |_| panic!("cached slot"),
            |target, a1, a2, a3, a4, a5, a6| {
                assert_eq!((target, a1, a2, a3, a4, a5, a6), (0x9003, 1, 2, 3, 4, 5, 6));
                0x113
            },
        );
        assert_eq!((result, slot), (0x113, 0x9003));

        let mut slot = 0;
        let result = sub_58a349(
            0x45,
            &mut slot,
            |cache| {
                *cache = 0x9004;
                0
            },
            |target, a1| {
                assert_eq!((target, a1), (0x9004, 0x45));
                0x114
            },
        );
        assert_eq!((result, slot), (0x114, 0x9004));

        let mut slot = 0x9005;
        let result = sub_58a769(
            1,
            2,
            3,
            4,
            &mut slot,
            |_| panic!("cached slot"),
            |target, a1, a2, a3, a4| {
                assert_eq!((target, a1, a2, a3, a4), (0x9005, 1, 2, 3, 4));
                0x115
            },
        );
        assert_eq!((result, slot), (0x115, 0x9005));

        let mut slot = 0x9006;
        let result = sub_58b2fe(
            1,
            2,
            3,
            4,
            &mut slot,
            |_| panic!("cached slot"),
            |target, a1, a2, a3, a4| {
                assert_eq!((target, a1, a2, a3, a4), (0x9006, 1, 2, 3, 4));
                0x116
            },
        );
        assert_eq!((result, slot), (0x116, 0x9006));

        let mut slot = 0x9007;
        let result = sub_58b483(
            1,
            2,
            3,
            4,
            5,
            6,
            &mut slot,
            |_| panic!("cached slot"),
            |target, a1, a2, a3, a4, a5, a6| {
                assert_eq!((target, a1, a2, a3, a4, a5, a6), (0x9007, 1, 2, 3, 4, 5, 6));
                0x117
            },
        );
        assert_eq!((result, slot), (0x117, 0x9007));

        let mut slot = 0x9008;
        let result = sub_58b4d8(
            1,
            2,
            3,
            4,
            5,
            6,
            &mut slot,
            |_| panic!("cached slot"),
            |target, a1, a2, a3, a4, a5, a6| {
                assert_eq!((target, a1, a2, a3, a4, a5, a6), (0x9008, 1, 2, 3, 4, 5, 6));
                0x118
            },
        );
        assert_eq!((result, slot), (0x118, 0x9008));

        // A failed resolver is reported as 0x80000049 and leaves -1 cached.
        let mut slot = 0;
        let result = sub_58a349(
            0x45,
            &mut slot,
            |_| LINE_E_UNEXPECTED,
            |_, _| -> i32 { panic!("resolver failed") },
        );
        assert_eq!(result, LINE_E_UNEXPECTED);
        assert_eq!(slot, -1);

        // A cached -1 sentinel never calls through the slot.
        let mut slot = -1;
        let result = sub_58b2fe(
            1,
            2,
            3,
            4,
            &mut slot,
            |_| -> i32 { panic!("sentinel is cached") },
            |_, _, _, _, _| -> i32 { panic!("sentinel is unavailable") },
        );
        assert_eq!(result, LINE_E_UNEXPECTED);
        assert_eq!(result as u32, LINE_E_UNEXPECTED_U32);
        assert_eq!(slot, -1);
    }
}
