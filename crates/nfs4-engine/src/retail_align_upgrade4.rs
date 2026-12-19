//! Complete retail models for partial ledger rows upgraded in
//! `build/recon/ledger_upgrades/p2-upgrade4.md`.
//!
//! Every item completes an existing partial row from
//! `docs/FUNCTION_ALIGNMENT.md`.  The evidence comes from the Hex-Rays body in
//! `re/decompiled/all/*.c` and, where the decompiler dropped register
//! arguments, return values or flags, from the instruction stream in
//! `re/ida/bin/nfs4.exe` (image base `0x400000`).  The tests pin the recovered
//! call arguments, the exact constants, the branch conditions and the real
//! return conventions.

#![allow(dead_code)]

// ---------------------------------------------------------------------------
// 0x005601C0 / 0x005601F0 / 0x00560290
// ---------------------------------------------------------------------------

/// Complete port of `sub_5601C0` (`0x005601C0`).
///
/// `005601C4` calls `sub_55DF40` with `EAX=a1`, `EBX=0`.  On success
/// `005601D6` releases the handle (`EAX=handle`); `sub_55DC50` pushes and
/// restores `EDX`, so `005601DB` (`mov eax,edx`) reloads the handle before
/// `005601DD` calls `sub_55DB00`.  That callee receives the low byte of the
/// handle in `AL` (the format type) and `a2` in `ESI`.  The partial helper
/// passed `0` as the type.
pub fn sub_5601c0_upgrade(
    acquire: impl FnOnce(i32, i32) -> Option<u32>,
    release: impl FnOnce(u32),
    format: impl FnOnce(i32, i32) -> i32,
    a1: i32,
    a2: i32,
) -> i32 {
    match acquire(a1, 0) {
        None => 0,
        Some(handle) => {
            release(handle);
            format((handle & 0xFF) as i32, a2)
        }
    }
}

/// Complete port of `sub_5601F0` (`0x005601F0`).
///
/// `005601F4` calls `sub_55E000` with `EAX=a1`, `EDX=a2`, `ECX=a3`,
/// `EBX=0`; the return again flows through the EDX-preserving
/// `sub_55DC50` into `sub_55DB00` with the handle low byte in `AL` and `a4`
/// in `ESI` (`0056020B..00560218`).
pub fn sub_5601f0_upgrade(
    acquire: impl FnOnce(i32, i32, i32, i32) -> Option<u32>,
    release: impl FnOnce(u32),
    format: impl FnOnce(i32, i32) -> i32,
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
) -> i32 {
    match acquire(a1, a2, a3, 0) {
        None => 0,
        Some(handle) => {
            release(handle);
            format((handle & 0xFF) as i32, a4)
        }
    }
}

/// Complete port of `sub_560290` (`0x00560290`).
///
/// `00560294` calls `sub_55E120` with `EDX=a1`, `ECX=a2`, `EBX=0`; the
/// successful handle is released and then passed to `sub_55DB00` as the
/// format type (`AL = handle & 0xFF`), with `a3` kept in `ESI`
/// (`005602AB..005602B8`).
pub fn sub_560290_upgrade(
    acquire: impl FnOnce(i32, i32, i32) -> Option<u32>,
    release: impl FnOnce(u32),
    format: impl FnOnce(i32, i32) -> i32,
    a1: i32,
    a2: i32,
    a3: i32,
) -> i32 {
    match acquire(a1, a2, 0) {
        None => 0,
        Some(handle) => {
            release(handle);
            format((handle & 0xFF) as i32, a3)
        }
    }
}

// ---------------------------------------------------------------------------
// 0x0055B040
// ---------------------------------------------------------------------------

/// Complete port of `sub_55B040` (`0x0055B040`).
///
/// The two zero tests at `0055B040` and `0055B04D` jump to the shared
/// failure tail at `0055AFA8`, which is `xor eax,eax; ret`.  The success path
/// at `0055B060` returns `mov eax,1; ret`.  Thus the real API is an `i32`
/// 0/1 result, not an unmodelled `None`.
pub fn sub_55b040_upgrade(global_9ed64c: u32, window_9edaa8: u32) -> i32 {
    if global_9ed64c == 0 || window_9edaa8 == 0 {
        0
    } else {
        1
    }
}

// ---------------------------------------------------------------------------
// 0x0053C8F0
// ---------------------------------------------------------------------------

/// Complete port of `sub_53C8F0` (`0x0053C8F0`).
///
/// Both calls load their first argument with `mov eax, ...` (`0x8AF2D0`,
/// then `0x8AF090`) and never reload `ECX`.  `sub_4E4F10` begins with
/// `push ecx` and ends at `004E4FAF` with `pop ecx`, so the second call
/// receives the same live `ECX` (`this`) as the first one.  The partial
/// helper allowed a second unrelated argument.
pub fn sub_53c8f0_upgrade(
    global_a: i32,
    global_b: i32,
    live_ecx: i32,
    mut dispatch: impl FnMut(i32, i32),
) {
    dispatch(global_a, live_ecx);
    dispatch(global_b, live_ecx);
}

// ---------------------------------------------------------------------------
// 0x0041C4C0
// ---------------------------------------------------------------------------

/// The two format-name candidates loaded at `0041C4D0` / `0041C4D7`.
pub const SUB_41C4C0_NAME_7C4CF0_SET: u32 = 0x0059_1F7F;
pub const SUB_41C4C0_NAME_7C4CF0_CLEAR: u32 = 0x0059_1F89;

/// Complete port of `sub_41C4C0` (`0x0041C4C0`).
///
/// `0041C4C7..0041C4DC` selects `0x591F7F` when `dword_7C4CF0 != 0`,
/// otherwise `0x591F89`, in `EAX`, and calls `sub_4385D0`.  The result is
/// passed in `EAX` to `sub_41C360` together with the incoming x87 `a1`.
/// `0041C4E7` clears `ECX`; `sub_41C360` also pushes and restores `ECX`
/// (`0041C4B5 pop ecx`), so `0041C4EE` stores the constant `0` into
/// `dword_5CCF3C` on every path.  The partial helper left `dword_5CCF3C`
/// unmodelled and accepted an arbitrary resolver result.
pub fn sub_41c4c0_upgrade(
    a1: f64,
    dword_7c4cf0: i32,
    mut resolve_4385d0: impl FnMut(u32) -> i32,
    mut update_41c360: impl FnMut(i32, f64),
    dword_5ccf3c: &mut i32,
) {
    let name = if dword_7c4cf0 != 0 {
        SUB_41C4C0_NAME_7C4CF0_SET
    } else {
        SUB_41C4C0_NAME_7C4CF0_CLEAR
    };
    let v2 = resolve_4385d0(name);
    update_41c360(v2, a1);
    *dword_5ccf3c = 0;
}

// ---------------------------------------------------------------------------
// 0x00510A50
// ---------------------------------------------------------------------------

/// Complete port of `sub_510A50` (`0x00510A50`).
///
/// `00510A54` loads the global into `EAX`, `00510A59` clears `EDX`, then
/// `00510A5B` calls `sub_503F30`.  `sub_503F30` and the `sub_545B30` it tail
/// calls both preserve `EDX` (`push edx` / `pop edx`), so `00510A60`
/// unconditionally stores `0` back into `dword_828FD0`.  The return value is
/// `0` for a zero input and the `sub_545B30` result (1) otherwise.
pub fn sub_510a50_upgrade(global_828fd0: &mut i32, release_545b30: impl FnOnce(i32) -> i32) -> i32 {
    let old = *global_828fd0;
    let result = if old == 0 { 0 } else { release_545b30(old) };
    *global_828fd0 = 0;
    result
}

// ---------------------------------------------------------------------------
// 0x005162C0
// ---------------------------------------------------------------------------

/// Probe numbers hard-coded at `005162D2`, `005162E0`, `005162EE`.
pub const SUB_5162C0_PROBES: [i32; 3] = [4, 2, 3];

/// Complete port of `sub_5162C0` (`0x005162C0`).
///
/// The entry saves `a1` and `005162CA..005162CD` calls `sub_517070` with
/// that value (`EAX=a1`); `sub_517070` also takes its second argument in
/// `ECX`, which the wrapper never reloads before the call.  After the call
/// the wrapper probes `sub_517470` with the fixed values 4, 2 and 3
/// (`005162D2`, `005162E0`, `005162EE`), short-circuiting on zero into
/// `xor eax,eax; call sub_516340`.  If all three pass, it compares
/// `dword_85282C` with `dword_7C4CE4` and on mismatch executes
/// `xor eax,eax; call sub_516B90`; both exits return `0`.
pub fn sub_5162c0_upgrade<L, P, F, W>(
    a1: i32,
    live_ecx: i32,
    mut lookup_517470: L,
    prepare_517070: P,
    fallback_516340: F,
    mismatch_516b90: W,
    dword_85282c: i32,
    dword_7c4ce4: i32,
) -> i32
where
    L: FnMut(i32) -> bool,
    P: FnOnce(i32, i32),
    F: FnOnce(i32) -> i32,
    W: FnOnce(i32),
{
    prepare_517070(a1, live_ecx);
    for probe in SUB_5162C0_PROBES {
        if !lookup_517470(probe) {
            return fallback_516340(0);
        }
    }
    if dword_85282c != dword_7c4ce4 {
        mismatch_516b90(0);
    }
    0
}

// ---------------------------------------------------------------------------
// 0x00515690 / 0x00514230 / 0x005150F0
// ---------------------------------------------------------------------------

/// Complete port of `sub_515690` (`0x00515690`).
///
/// `0051569B` loads the fixed probe number 3 (`mov eax,3`) and calls
/// `sub_517470`; `sub_517470` does not touch `ECX`.  On success the wrapper
/// loads the fixed command 12 (`005156A9`), clears `EBX` and `EDX`, and
/// calls `sub_517360(12, 0, live_ecx, 0)`.  It then always calls
/// `sub_4E4E70(&dword_852758, live_ecx)` (`005156B7..005156BC`) and returns
/// hard-coded 3.  The `sub_517470` argument is not `a1` and the command is
/// not `ctx`.
pub fn sub_515690_upgrade<L, R, N>(
    live_ecx: i32,
    lookup_517470: L,
    register_517360: R,
    notify_4e4e70: N,
) -> i32
where
    L: FnOnce(i32) -> bool,
    R: FnOnce(i32, i32, i32, i32),
    N: FnOnce(i32, i32),
{
    if lookup_517470(3) {
        register_517360(12, 0, live_ecx, 0);
    }
    notify_4e4e70(0x0085_2758, live_ecx);
    3
}

/// Complete port of `sub_514230` (`0x00514230`).
///
/// Fixed probe (`0051423B mov eax,1`), fixed command 7 and cleared `EDX` /
/// `EBX` (`00514249..00514252`), then `sub_4E4E70(&dword_8526B0,
/// live_ecx)` and `sub_4FBAE0(live_ecx)`.  Both helpers preserve `ECX`
/// (`sub_4E4E70` ends with `pop ecx`, `sub_4FBAE0` takes `this` in `ECX`).
/// The function still returns hard-coded 3.
pub fn sub_514230_upgrade<L, R, N, T>(
    live_ecx: i32,
    lookup_517470: L,
    register_517360: R,
    notify_4e4e70: N,
    tail_4fbae0: T,
) -> i32
where
    L: FnOnce(i32) -> bool,
    R: FnOnce(i32, i32, i32, i32),
    N: FnOnce(i32, i32),
    T: FnOnce(i32) -> i32,
{
    if lookup_517470(1) {
        register_517360(7, 0, live_ecx, 0);
    }
    notify_4e4e70(0x0085_26B0, live_ecx);
    let _ = tail_4fbae0(live_ecx);
    3
}

/// Complete port of `sub_5150F0` (`0x005150F0`).
///
/// First calls `sub_4E4E70(&dword_8526B8, live_ecx)`; then probes fixed
/// number 2 (`00515105 mov eax,2`), and on success calls
/// `sub_517360(9, 0, live_ecx, 0)` (`EAX=9`, `EBX=0`, `EDX=0`).  Finally
/// clears `dword_7C4BEC` and `dword_82651C` and returns 3.
pub fn sub_5150f0_upgrade<L, N, R>(
    live_ecx: i32,
    globals: &mut [i32; 2],
    lookup_517470: L,
    notify_4e4e70: N,
    register_517360: R,
) -> i32
where
    L: FnOnce(i32) -> bool,
    N: FnOnce(i32, i32),
    R: FnOnce(i32, i32, i32, i32),
{
    notify_4e4e70(0x0085_26B8, live_ecx);
    if lookup_517470(2) {
        register_517360(9, 0, live_ecx, 0);
    }
    globals[0] = 0;
    globals[1] = 0;
    3
}

// ---------------------------------------------------------------------------
// 0x005759E0 / 0x00575A50
// ---------------------------------------------------------------------------

/// Shared shape of the two serial escape wrappers.
fn serial_escape_upgrade<S, C, E, X, L>(
    lock_5c79b0: &mut Option<u32>,
    index: u32,
    devices_a11eb0: &[Option<u32>],
    command: u32,
    mut set_last_error: S,
    mut create_lock: C,
    mut enter: E,
    mut escape: X,
    mut leave: L,
) where
    S: FnMut(u32),
    C: FnMut() -> u32,
    E: FnMut(u32),
    X: FnMut(u32, u32),
    L: FnMut(u32),
{
    set_last_error(0);
    if lock_5c79b0.is_none() {
        *lock_5c79b0 = Some(create_lock());
    }
    let lock = match *lock_5c79b0 {
        Some(lock) => lock,
        None => return,
    };
    enter(lock);
    if index < 16 {
        if let Some(handle) = devices_a11eb0.get(index as usize).copied().flatten() {
            escape(handle, command);
        }
    }
    leave(lock);
}

/// Complete port of `sub_5759E0` (`0x005759E0`).
///
/// The disassembly calls `SetLastError(0)`, lazily creates
/// `dword_5C79B0` through `sub_555490`, enters the critical section, tests
/// `sub_5759B0(index)` (`index < 16 && dword_A11EB0[index] != 0`), then
/// reads the handle at `[device + 4]` and calls
/// `EscapeCommFunction(handle, 5)` (`00575A28`/`00575A2F`); the critical
/// section is left on both branches.  The partial helper only modelled the
/// slice lookup.
pub fn sub_5759e0_upgrade<S, C, E, X, L>(
    lock_5c79b0: &mut Option<u32>,
    index: u32,
    devices_a11eb0: &[Option<u32>],
    set_last_error: S,
    create_lock: C,
    enter: E,
    escape: X,
    leave: L,
) where
    S: FnMut(u32),
    C: FnMut() -> u32,
    E: FnMut(u32),
    X: FnMut(u32, u32),
    L: FnMut(u32),
{
    serial_escape_upgrade(
        lock_5c79b0,
        index,
        devices_a11eb0,
        5,
        set_last_error,
        create_lock,
        enter,
        escape,
        leave,
    );
}

/// Complete port of `sub_575A50` (`0x00575A50`).
///
/// Same lock/guard lifecycle as `sub_5759E0`; the escape command at
/// `00575A9F` is the fixed value 6.
pub fn sub_575a50_upgrade<S, C, E, X, L>(
    lock_5c79b0: &mut Option<u32>,
    index: u32,
    devices_a11eb0: &[Option<u32>],
    set_last_error: S,
    create_lock: C,
    enter: E,
    escape: X,
    leave: L,
) where
    S: FnMut(u32),
    C: FnMut() -> u32,
    E: FnMut(u32),
    X: FnMut(u32, u32),
    L: FnMut(u32),
{
    serial_escape_upgrade(
        lock_5c79b0,
        index,
        devices_a11eb0,
        6,
        set_last_error,
        create_lock,
        enter,
        escape,
        leave,
    );
}

// ---------------------------------------------------------------------------
// 0x00545950
// ---------------------------------------------------------------------------

/// Complete port of `sub_545950` (`0x00545950`).
///
/// `00545953` copies `EAX` (`a1`) to `EDX`; `sub_5455F0` only touches
/// `EAX` and returns the table addend, so `00545970 add edx,[ebx+4]` adds
/// the header dword to the original pointer `a1` (not an arbitrary lost
/// register), and `00545973 add eax,edx` adds the decode result.  The test
/// pins `a1` as the middle addend.
pub fn sub_545950_upgrade(header: &[u8], a1: i32, decode_5455f0: impl FnOnce(u16) -> i32) -> i32 {
    if header.len() < 8 {
        return 0;
    }
    let v2 = u16::from_le_bytes([header[2], header[3]]);
    if v2 & 0x100 == 0 {
        return 0;
    }
    let addend = i32::from_le_bytes([header[4], header[5], header[6], header[7]]);
    addend.wrapping_add(a1).wrapping_add(decode_5455f0(v2))
}

// ---------------------------------------------------------------------------
// 0x005898C0
// ---------------------------------------------------------------------------

/// Complete port of `sub_5898C0` (`0x005898C0`).
///
/// `005898C1` saves `EAX` into `EDX` and calls `_ismbclegal_`.  On failure
/// `005898EB..005898FE` takes `AL = DL` (the low byte of `a1`), increments
/// it, masks with `0xFF`, and indexes `IsTable` at `0x5C4180`; the result is
/// `IsTable[byte + 1] & 0x80`.  On success the original `a1` in `EDX` is
/// compared with the range `0x8281..=0x829A`.  The partial helper accepted
/// a table byte directly instead of the table lookup.
pub fn sub_5898c0_upgrade(a1: u32, legal: bool, is_table: &[u8; 256]) -> bool {
    if !legal {
        let index = (a1 as u8).wrapping_add(1) as usize;
        return (is_table[index] & 0x80) != 0;
    }
    (0x8281..=0x829A).contains(&a1)
}

// ---------------------------------------------------------------------------
// 0x00463CC0
// ---------------------------------------------------------------------------

/// The buffer cleared by `sub_463CC0` and its byte length.
pub const SUB_463CC0_BUFFER: u32 = 0x0068_210C;
pub const SUB_463CC0_LENGTH: u32 = 0x78;

/// Complete port of `sub_463CC0` (`0x00463CC0`).
///
/// After `call sub_526630` (`00463CC5`) the instructions at `00463CCA`
/// load `EBX=0x78`, `EAX=0x68210C`, `EDX=0`, and call `memset_` at
/// `00463CD6`; the destination remains in `EAX` on return
/// (`00546C25 pop eax`), so the function returns that pointer.  The partial
/// helper cleared an arbitrary slice and discarded the return value.
pub fn sub_463cc0_upgrade(
    setup_526630: impl FnOnce(),
    memset_546c10: impl FnOnce(u32, u8, u32) -> i32,
) -> i32 {
    setup_526630();
    memset_546c10(SUB_463CC0_BUFFER, 0, SUB_463CC0_LENGTH)
}

// ---------------------------------------------------------------------------
// 0x00439D20
// ---------------------------------------------------------------------------

/// Complete port of `sub_439D20` (`0x00439D20`).
///
/// When `dword_65A9CC` is nonzero, `00439D2F` loads it into `EAX`, clears
/// `ECX`, and calls `sub_545B30`.  That helper and the wrapper preserve
/// `ECX`, so `00439D38` stores the constant `0`; the function returns the
/// `sub_545B30` result.  On the zero branch `EAX` is never set, so the
/// decompiler's undefined return is represented by `None`.  The partial
/// helper invented a nonzero replacement.
pub fn sub_439d20_upgrade(
    global_65a9cc: &mut i32,
    release_545b30: impl FnOnce(i32) -> i32,
) -> Option<i32> {
    if *global_65a9cc == 0 {
        None
    } else {
        let old = *global_65a9cc;
        let result = release_545b30(old);
        *global_65a9cc = 0;
        Some(result)
    }
}

// ---------------------------------------------------------------------------
// 0x005765F0
// ---------------------------------------------------------------------------

/// Complete port of `sub_5765F0` (`0x005765F0`).
///
/// `005765FB..00576604` loads `object=[a1]`, `vtable=[a1+4]`, clears `EDX`
/// and calls `vtable[0xC](object, 0)`.  If the result is below 4,
/// `0057660C` returns `EDX` unchanged.  Otherwise the stack buffer is
/// `[0xFE, a2, 0, 0]`, `sub_576510(buffer, 4)` fills the two CRC bytes, and
/// `00576633..00576637` calls `vtable[0x18](object, &buffer)`; the result
/// is 1 exactly when that call returns 4, else 0.
pub fn sub_5765f0_upgrade<A, C, S>(
    object: u32,
    vtable: u32,
    a2: u8,
    available: A,
    crc_576510: C,
    send: S,
) -> i32
where
    A: FnOnce(u32, u32) -> (u32, i32),
    C: FnOnce(&mut [u8; 4], i32),
    S: FnOnce(u32, u32, &[u8; 4]) -> u32,
{
    let (available_bytes, early_edx) = available(object, 0);
    if available_bytes < 4 {
        return early_edx;
    }
    let mut buffer = [0u8; 4];
    buffer[0] = 0xFE;
    buffer[1] = a2;
    crc_576510(&mut buffer, 4);
    if send(object, vtable, &buffer) == 4 {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x0053C8A0
// ---------------------------------------------------------------------------

/// Address of `dword_85356C` passed as the second argument of
/// `sub_517360` at `0053C8D1`.
pub const SUB_53C8A0_GLOBAL: i32 = 0x0085_356C;
/// The callback address loaded at `0053C8CC`.
pub const SUB_53C8A0_CALLBACK: i32 = 0x0053_C590;

/// Complete port of `sub_53C8A0` (`0x0053C8A0`).
///
/// Stores `*(u32*)(a1+4)` into `dword_85356C`, probes fixed number 2
/// (`0053C8BE`), then loads `EBX=0x53C590`, `EDX=0x85356C`,
/// `EAX=0x1F` and calls `sub_517360(31, &global, live_ecx, callback)`
/// (`0053C8CC..0053C8DB`).  `sub_517470` does not modify `ECX`, so the
/// third argument is the live incoming `ECX`.  Always returns 1.
pub fn sub_53c8a0_upgrade<L, R>(
    value_at_4: i32,
    live_ecx: i32,
    stored_85356c: &mut i32,
    lookup_517470: L,
    register_517360: R,
) -> i32
where
    L: FnOnce(i32) -> bool,
    R: FnOnce(i32, i32, i32, i32),
{
    *stored_85356c = value_at_4;
    if lookup_517470(2) {
        register_517360(31, SUB_53C8A0_GLOBAL, live_ecx, SUB_53C8A0_CALLBACK);
    }
    1
}

// ---------------------------------------------------------------------------
// 0x00504B00
// ---------------------------------------------------------------------------

/// Control word address loaded after `finit` at `00504B09`.
pub const SUB_504B00_CW_ADDRESS: u32 = 0x0082_1564;
/// The one fixed call argument loaded at `00504B1F`.
pub const SUB_504B00_FIXED_ARG: i32 = 0x0082_87A4;

/// Complete port of `sub_504B00` (`0x00504B00`).
///
/// The prologue at `00504B05..00504B0F` executes `fninit` followed by
/// `fldcw word ptr [0x821564]`.  Then eight fixed calls happen in order:
/// `49A5F0`, `4205E0`, `41FD10`, `546760` (with `EAX=0x8287A4`),
/// `54F300`, `4C1740`, `46D3B0`, `4BFCB0`; `00504B3D` calls the pointer
/// at `dword_9E7FD4` and returns its result.  Event ids 0..=7 identify the
/// calls above; only id 3 has an argument.  The partial model ignored both
/// the control word load and the fixed argument.
pub fn sub_504b00_upgrade<F, C, L, R>(
    fpu_init: F,
    mut load_control_word: C,
    mut fixed_call: L,
    last_9e7fd4: R,
) -> i32
where
    F: FnOnce(),
    C: FnMut(u32),
    L: FnMut(i32, Option<i32>),
    R: FnOnce() -> i32,
{
    fpu_init();
    load_control_word(SUB_504B00_CW_ADDRESS);
    for id in 0..8 {
        let arg = if id == 3 {
            Some(SUB_504B00_FIXED_ARG)
        } else {
            None
        };
        fixed_call(id, arg);
    }
    last_9e7fd4()
}

// ---------------------------------------------------------------------------
// 0x0054ADF0
// ---------------------------------------------------------------------------

/// Complete port of `sub_54ADF0` (`0x0054ADF0`).
///
/// `0054ADF1` saves `EAX` in `ECX`; after the enabled check the wrapper
/// restores it with `0054AE08 mov eax,ecx` and calls `sub_54AD30`, which is
/// `__fastcall` and therefore receives `a1` in `ECX` and the untouched live
/// incoming `EDX` as its second argument (`0054AD33 mov esi,edx`).  The
/// result is moved to `EDX` before `sub_54B91C`; since that helper pushes
/// and restores `EDX` (`0054B91D push edx`, `0054B932 pop edx`),
/// `0054AE16 mov eax,edx` returns the saved action result, not an
/// undefined register.  The partial helper never forwarded either argument.
pub fn sub_54adf0_upgrade<L, A, U>(
    enabled: bool,
    a1: i32,
    live_edx: i32,
    lock_54b904: L,
    action_54ad30: A,
    unlock_54b91c: U,
) -> i32
where
    L: FnOnce(),
    A: FnOnce(i32, i32) -> i32,
    U: FnOnce(),
{
    if !enabled {
        return -10;
    }
    lock_54b904();
    let result = action_54ad30(a1, live_edx);
    unlock_54b91c();
    result
}

// ---------------------------------------------------------------------------
// 0x005552A0
// ---------------------------------------------------------------------------

/// Complete port of `sub_5552A0` (`0x005552A0`).
///
/// `005552A5..005552B2` prepares the output slots and calls
/// `sub_54D790(a1, &size, &first, &extra, a2)`: `EDX` points to the
/// `[esp]` slot, `ECX` to `[esp+8]`, `EBX` to `[esp+4]`, and `a2` is the
/// pushed fifth argument (it is not a third register input).  If the size
/// slot is nonzero, `005552CA` calls `sub_54D940(size)`; the return value
/// is always the `[esp+8]` slot.  The partial helper passed a fabricated
/// third input to the filler and did not identify the real output slots.
pub fn sub_5552a0_upgrade<F, A>(a1: i32, a2: i32, fill_54d790: F, allocate_54d940: A) -> i32
where
    F: FnOnce(i32, i32) -> (i32, i32),
    A: FnOnce(i32),
{
    let (size, first) = fill_54d790(a1, a2);
    if size != 0 {
        allocate_54d940(size);
    }
    first
}

// ---------------------------------------------------------------------------
// 0x005057C0
// ---------------------------------------------------------------------------

/// Literal address loaded at `005057C6`.
pub const SUB_5057C0_STRING: u32 = 0x0059_E059;
/// Fixed second argument preserved in `EDX` (`005057D9`).
pub const SUB_5057C0_SECOND_ARG: i32 = 2;
/// Byte offset of the word written by `005057F0`.
pub const SUB_5057C0_WORD_OFFSET: usize = 0x76;

/// Complete port of `sub_5057C0` (`0x005057C0`).
///
/// The disassembly loads `EAX=0x59E059` and `EDX=2` (`005057C6`,
/// `005057D9`) and calls `sub_492490`.  That helper uses `EAX` as the
/// string pointer and preserves `EDX` via `push edx` / `pop edx`, so
/// `sub_505530` receives `(return_value, 2)` at `005057E3`; the wrapper's
/// `this` register is never read.  `005057E8..005057F0` then loads
/// `off_5BEB50[14]`, writes `u16` 2 at offset `0x76` of the pointed object
/// and returns that object pointer.
pub fn sub_5057c0_upgrade<R, D>(
    words_5be938_93a: &mut [u16; 2],
    resolve_492490: R,
    dispatch_505530: D,
    object_5beb50_slot14: &mut [u8; SUB_5057C0_WORD_OFFSET + 2],
    object_pointer: i32,
) -> i32
where
    R: FnOnce(u32) -> i32,
    D: FnOnce(i32, i32),
{
    words_5be938_93a[0] = 0;
    words_5be938_93a[1] = 0;
    let v1 = resolve_492490(SUB_5057C0_STRING);
    dispatch_505530(v1, SUB_5057C0_SECOND_ARG);
    object_5beb50_slot14[SUB_5057C0_WORD_OFFSET..SUB_5057C0_WORD_OFFSET + 2]
        .copy_from_slice(&2u16.to_le_bytes());
    object_pointer
}

// ---------------------------------------------------------------------------
// 0x0055FF60
// ---------------------------------------------------------------------------

/// Number of dwords copied by `sub_55C850` at `0055FF70`.
pub const SUB_55FF60_WORDS: usize = 256;

/// Complete port of `sub_55FF60` (`0x0055FF60`).
///
/// `0055FF69` calls `sub_55FE60`, which releases `dword_5C4754` when it is
/// nonzero and clears it.  The 0x400-byte stack buffer is then filled by
/// `sub_55C850(0, 0x100, buffer)` (`0055FF6E..0055FF77`), copied from
/// `dword_A1133C`; `0055FF7C..0055FF80` calls `sub_55FE80(buffer, 0)` with
/// `ECX=0`, stores the result into `dword_5C4754`, and at
/// `0055FF8A..0055FF93` returns 1 iff that result is nonzero.  The partial
/// helper used an arbitrary filler and an arbitrary failure return.
pub fn sub_55ff60_upgrade<F, B>(
    global_5c4754: &mut u32,
    release_old_55fe60: F,
    source_a1133c: &[u32; SUB_55FF60_WORDS],
    build_55fe80: B,
) -> i32
where
    F: FnOnce(u32),
    B: FnOnce(&[u32; SUB_55FF60_WORDS], i32) -> u32,
{
    if *global_5c4754 != 0 {
        let old = *global_5c4754;
        release_old_55fe60(old);
        *global_5c4754 = 0;
    }
    let mut buffer = [0u32; SUB_55FF60_WORDS];
    buffer.copy_from_slice(source_a1133c);
    let value = build_55fe80(&buffer, 0);
    *global_5c4754 = value;
    if value != 0 {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x0054C0C0
// ---------------------------------------------------------------------------

/// Stack scratch sentinel passed as the fifth argument at `0054C0D6`.
pub const SUB_54C0C0_SENTINEL: u32 = 0x009E_7F98;

/// Complete port of `sub_54C0C0` (`0x0054C0C0`).
///
/// `0054C0C4..0054C0C6` clears the local output word; if `a2` (`EDX`) is
/// null the function immediately returns that zero.  Otherwise
/// `0054C0D6..0054C0E1` pushes `0x9E7F98`, sets `ECX` to the local output
/// slot, clears `EBX`, and calls `sub_54C0B0` with `EAX=a1`, `EDX=a2`,
/// `ECX=&output`, `EBX=0`, stack=`&unk_9E7F98`.  The wrapper returns the
/// local output word only; the incoming `ECX` seed mentioned by
/// decompiler is overwritten before the call and is not observable.
pub fn sub_54c0c0_upgrade<P>(a1: u32, a2: Option<u32>, mut parse_54c0b0: P) -> u32
where
    P: FnMut(u32, u32, u32, u32) -> u32,
{
    let Some(a2) = a2 else {
        return 0;
    };
    parse_54c0b0(a1, a2, 0, SUB_54C0C0_SENTINEL)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn upgrade4_sub_5601c0_passes_handle_low_byte_to_format() {
        let mut released = Vec::new();
        let mut formatted = None;
        let result = sub_5601c0_upgrade(
            |a1, a2| {
                assert_eq!((a1, a2), (0x11, 0));
                Some(0x1A3)
            },
            |handle| released.push(handle),
            |kind, a2| {
                formatted = Some((kind, a2));
                77
            },
            0x11,
            7,
        );
        assert_eq!(result, 77);
        assert_eq!(released, vec![0x1A3]);
        assert_eq!(formatted, Some((0xA3, 7)));
        assert_eq!(
            sub_5601c0_upgrade(
                |_, _| None,
                |_| panic!("release on empty result"),
                |_, _| panic!("format on empty result"),
                0,
                0
            ),
            0
        );
    }

    #[test]
    fn upgrade4_sub_5601f0_passes_all_acquire_args_and_handle() {
        let mut released = Vec::new();
        let mut formatted = None;
        let result = sub_5601f0_upgrade(
            |a1, a2, a3, a4| {
                assert_eq!((a1, a2, a3, a4), (1, 2, 3, 0));
                Some(0x2FF)
            },
            |handle| released.push(handle),
            |kind, a4| {
                formatted = Some((kind, a4));
                0x99
            },
            1,
            2,
            3,
            0xA4,
        );
        assert_eq!(result, 0x99);
        assert_eq!(released, vec![0x2FF]);
        assert_eq!(formatted, Some((0xFF, 0xA4)));
        assert_eq!(
            sub_5601f0_upgrade(
                |_, _, _, _| None,
                |_| panic!("release on empty result"),
                |_, _| panic!("format on empty result"),
                0,
                0,
                0,
                0
            ),
            0
        );
    }

    #[test]
    fn upgrade4_sub_560290_passes_handle_to_format_and_a3() {
        let mut released = Vec::new();
        let mut formatted = None;
        let result = sub_560290_upgrade(
            |a1, a2, a3| {
                assert_eq!((a1, a2, a3), (4, 5, 0));
                Some(0x3B7)
            },
            |handle| released.push(handle),
            |kind, a3| {
                formatted = Some((kind, a3));
                0x21
            },
            4,
            5,
            6,
        );
        assert_eq!(result, 0x21);
        assert_eq!(released, vec![0x3B7]);
        assert_eq!(formatted, Some((0xB7, 6)));
        assert_eq!(
            sub_560290_upgrade(
                |_, _, _| None,
                |_| panic!("release on empty result"),
                |_, _| panic!("format on empty result"),
                0,
                0,
                0
            ),
            0
        );
    }

    #[test]
    fn upgrade4_sub_55b040_failure_path_returns_zero() {
        assert_eq!(sub_55b040_upgrade(0, 0), 0);
        assert_eq!(sub_55b040_upgrade(0, 1), 0);
        assert_eq!(sub_55b040_upgrade(1, 0), 0);
        assert_eq!(sub_55b040_upgrade(1, 1), 1);
        assert_eq!(sub_55b040_upgrade(0xFFFF_FFFF, 0x8000_0000), 1);
    }

    #[test]
    fn upgrade4_sub_53c8f0_forwards_same_live_ecx_to_both_calls() {
        let log = RefCell::new(Vec::new());
        sub_53c8f0_upgrade(0x008A_F2D0, 0x008A_F090, 0x1234, |a, b| {
            log.borrow_mut().push((a, b));
        });
        assert_eq!(
            *log.borrow(),
            vec![(0x008A_F2D0, 0x1234), (0x008A_F090, 0x1234)]
        );

        let log = RefCell::new(Vec::new());
        sub_53c8f0_upgrade(1, 2, -7, |a, b| log.borrow_mut().push((a, b)));
        assert_eq!(*log.borrow(), vec![(1, -7), (2, -7)]);
    }

    #[test]
    fn upgrade4_sub_41c4c0_selects_name_and_stores_zero() {
        let log = RefCell::new(Vec::new());
        let mut stored = 0xDEAD;
        sub_41c4c0_upgrade(
            1.25,
            1,
            |name| {
                log.borrow_mut().push(format!("resolve:{name:#x}"));
                88
            },
            |v2, a1| {
                log.borrow_mut().push(format!("update:{v2}:{a1}"));
            },
            &mut stored,
        );
        assert_eq!(stored, 0);
        assert_eq!(
            *log.borrow(),
            vec!["resolve:0x591f7f".to_string(), "update:88:1.25".to_string()]
        );

        let log = RefCell::new(Vec::new());
        let mut stored = 0xBEEF;
        sub_41c4c0_upgrade(
            -0.5,
            0,
            |name| {
                log.borrow_mut().push(format!("resolve:{name:#x}"));
                77
            },
            |v2, a1| {
                log.borrow_mut().push(format!("update:{v2}:{a1}"));
            },
            &mut stored,
        );
        assert_eq!(stored, 0);
        assert_eq!(
            *log.borrow(),
            vec!["resolve:0x591f89".to_string(), "update:77:-0.5".to_string()]
        );
    }

    #[test]
    fn upgrade4_sub_510a50_clears_global_and_returns_cleanup_result() {
        let mut global = 0;
        assert_eq!(
            sub_510a50_upgrade(&mut global, |_| panic!("free on null global")),
            0
        );
        assert_eq!(global, 0);

        let mut global = 0x1234;
        let mut freed = None;
        let result = sub_510a50_upgrade(&mut global, |value| {
            freed = Some(value);
            1
        });
        assert_eq!(freed, Some(0x1234));
        assert_eq!(result, 1);
        assert_eq!(global, 0);
    }

    #[test]
    fn upgrade4_sub_5162c0_fixed_probe_order_and_arguments() {
        let log = RefCell::new(Vec::new());
        let result = sub_5162c0_upgrade(
            0x77,
            0x99,
            |probe| {
                log.borrow_mut().push(format!("lookup:{probe}"));
                false
            },
            |a1, live_ecx| {
                log.borrow_mut().push(format!("prepare:{a1}:{live_ecx}"));
            },
            |arg| {
                log.borrow_mut().push(format!("fallback:{arg}"));
                0x66
            },
            |_| panic!("mismatch must not run on probe failure"),
            1,
            2,
        );
        assert_eq!(result, 0x66);
        assert_eq!(
            *log.borrow(),
            vec![
                "prepare:119:153".to_string(),
                "lookup:4".to_string(),
                "fallback:0".to_string()
            ]
        );

        let log = RefCell::new(Vec::new());
        let result = sub_5162c0_upgrade(
            0x77,
            0x99,
            |probe| {
                log.borrow_mut().push(format!("lookup:{probe}"));
                true
            },
            |_, _| log.borrow_mut().push("prepare".to_string()),
            |_| panic!("fallback must not run when all probes pass"),
            |arg| log.borrow_mut().push(format!("mismatch:{arg}")),
            0x55,
            0x55,
        );
        assert_eq!(result, 0);
        assert_eq!(
            *log.borrow(),
            vec![
                "prepare".to_string(),
                "lookup:4".to_string(),
                "lookup:2".to_string(),
                "lookup:3".to_string()
            ]
        );

        let log = RefCell::new(Vec::new());
        let result = sub_5162c0_upgrade(
            0,
            0,
            |_| true,
            |_, _| {},
            |_| panic!("fallback must not run when all probes pass"),
            |arg| log.borrow_mut().push(format!("mismatch:{arg}")),
            1,
            2,
        );
        assert_eq!(result, 0);
        assert_eq!(*log.borrow(), vec!["mismatch:0".to_string()]);
    }

    #[test]
    fn upgrade4_sub_515690_uses_fixed_probe_and_live_ecx() {
        let log = RefCell::new(Vec::new());
        let result = sub_515690_upgrade(
            0x1234,
            |probe| {
                log.borrow_mut().push(format!("lookup:{probe}"));
                true
            },
            |code, a2, a3, a4| {
                log.borrow_mut()
                    .push(format!("register:{code}:{a2}:{a3}:{a4}"));
            },
            |ptr, ctx| {
                log.borrow_mut().push(format!("notify:{ptr:#x}:{ctx}"));
            },
        );
        assert_eq!(result, 3);
        assert_eq!(
            *log.borrow(),
            vec![
                "lookup:3".to_string(),
                "register:12:0:4660:0".to_string(),
                "notify:0x852758:4660".to_string()
            ]
        );

        let log = RefCell::new(Vec::new());
        let result = sub_515690_upgrade(
            0x55,
            |probe| {
                log.borrow_mut().push(format!("lookup:{probe}"));
                false
            },
            |_, _, _, _| panic!("register must not run on failed probe"),
            |ptr, ctx| {
                log.borrow_mut().push(format!("notify:{ptr:#x}:{ctx}"));
            },
        );
        assert_eq!(result, 3);
        assert_eq!(
            *log.borrow(),
            vec!["lookup:3".to_string(), "notify:0x852758:85".to_string()]
        );
    }

    #[test]
    fn upgrade4_sub_514230_fixed_probe_teardown_and_tail_ecx() {
        let log = RefCell::new(Vec::new());
        let result = sub_514230_upgrade(
            0x2222,
            |probe| {
                log.borrow_mut().push(format!("lookup:{probe}"));
                true
            },
            |code, a2, a3, a4| {
                log.borrow_mut()
                    .push(format!("register:{code}:{a2}:{a3}:{a4}"));
            },
            |ptr, ctx| {
                log.borrow_mut().push(format!("notify:{ptr:#x}:{ctx}"));
            },
            |ctx| {
                log.borrow_mut().push(format!("tail:{ctx}"));
                0x77
            },
        );
        assert_eq!(result, 3);
        assert_eq!(
            *log.borrow(),
            vec![
                "lookup:1".to_string(),
                "register:7:0:8738:0".to_string(),
                "notify:0x8526b0:8738".to_string(),
                "tail:8738".to_string()
            ]
        );

        let log = RefCell::new(Vec::new());
        let result = sub_514230_upgrade(
            0x33,
            |_| false,
            |_, _, _, _| panic!("register must not run on failed probe"),
            |ptr, ctx| {
                log.borrow_mut().push(format!("notify:{ptr:#x}:{ctx}"));
            },
            |ctx| {
                log.borrow_mut().push(format!("tail:{ctx}"));
                0
            },
        );
        assert_eq!(result, 3);
        assert_eq!(
            *log.borrow(),
            vec!["notify:0x8526b0:51".to_string(), "tail:51".to_string()]
        );
    }

    #[test]
    fn upgrade4_sub_5150f0_notifies_with_live_ecx_and_resets_pair() {
        let log = RefCell::new(Vec::new());
        let mut globals = [0xAAAA, 0xBBBB];
        let result = sub_5150f0_upgrade(
            0x77,
            &mut globals,
            |probe| {
                log.borrow_mut().push(format!("lookup:{probe}"));
                true
            },
            |ptr, ctx| {
                log.borrow_mut().push(format!("notify:{ptr:#x}:{ctx}"));
            },
            |code, a2, a3, a4| {
                log.borrow_mut()
                    .push(format!("register:{code}:{a2}:{a3}:{a4}"));
            },
        );
        assert_eq!(result, 3);
        assert_eq!(globals, [0, 0]);
        assert_eq!(
            *log.borrow(),
            vec![
                "notify:0x8526b8:119".to_string(),
                "lookup:2".to_string(),
                "register:9:0:119:0".to_string()
            ]
        );

        let log = RefCell::new(Vec::new());
        let mut globals = [9, 9];
        let result = sub_5150f0_upgrade(
            0x11,
            &mut globals,
            |probe| {
                log.borrow_mut().push(format!("lookup:{probe}"));
                false
            },
            |ptr, ctx| {
                log.borrow_mut().push(format!("notify:{ptr:#x}:{ctx}"));
            },
            |_, _, _, _| panic!("register must not run on failed probe"),
        );
        assert_eq!(result, 3);
        assert_eq!(globals, [0, 0]);
        assert_eq!(
            *log.borrow(),
            vec!["notify:0x8526b8:17".to_string(), "lookup:2".to_string()]
        );
    }

    #[test]
    fn upgrade4_sub_5759e0_locks_creates_and_escapes_with_five() {
        let mut devices = vec![None; 18];
        devices[2] = Some(0x100);
        devices[17] = Some(0x200);
        let mut lock = None;
        let log = RefCell::new(Vec::new());
        sub_5759e0_upgrade(
            &mut lock,
            2,
            &devices,
            |err| log.borrow_mut().push(format!("error:{err}")),
            || {
                log.borrow_mut().push("create".to_string());
                0xAA
            },
            |h| log.borrow_mut().push(format!("enter:{h}")),
            |h, cmd| log.borrow_mut().push(format!("escape:{h}:{cmd}")),
            |h| log.borrow_mut().push(format!("leave:{h}")),
        );
        assert_eq!(lock, Some(0xAA));
        assert_eq!(
            *log.borrow(),
            vec![
                "error:0".to_string(),
                "create".to_string(),
                "enter:170".to_string(),
                "escape:256:5".to_string(),
                "leave:170".to_string()
            ]
        );

        let log = RefCell::new(Vec::new());
        sub_5759e0_upgrade(
            &mut lock,
            16,
            &devices,
            |err| log.borrow_mut().push(format!("error:{err}")),
            || panic!("lock already exists"),
            |h| log.borrow_mut().push(format!("enter:{h}")),
            |_, _| panic!("index 16 must not escape"),
            |h| log.borrow_mut().push(format!("leave:{h}")),
        );
        assert_eq!(
            *log.borrow(),
            vec![
                "error:0".to_string(),
                "enter:170".to_string(),
                "leave:170".to_string()
            ]
        );
    }

    #[test]
    fn upgrade4_sub_575a50_locks_and_uses_fixed_six() {
        let mut devices = vec![None; 18];
        devices[2] = Some(0x200);
        devices[17] = Some(0x400);
        let mut lock = Some(0xBB);
        let log = RefCell::new(Vec::new());
        sub_575a50_upgrade(
            &mut lock,
            2,
            &devices,
            |err| log.borrow_mut().push(format!("error:{err}")),
            || panic!("lock already exists"),
            |h| log.borrow_mut().push(format!("enter:{h}")),
            |h, cmd| log.borrow_mut().push(format!("escape:{h}:{cmd}")),
            |h| log.borrow_mut().push(format!("leave:{h}")),
        );
        assert_eq!(lock, Some(0xBB));
        assert_eq!(
            *log.borrow(),
            vec![
                "error:0".to_string(),
                "enter:187".to_string(),
                "escape:512:6".to_string(),
                "leave:187".to_string()
            ]
        );

        let log = RefCell::new(Vec::new());
        sub_575a50_upgrade(
            &mut lock,
            17,
            &devices,
            |err| log.borrow_mut().push(format!("error:{err}")),
            || panic!("lock already exists"),
            |h| log.borrow_mut().push(format!("enter:{h}")),
            |_, _| panic!("index 17 must not escape"),
            |h| log.borrow_mut().push(format!("leave:{h}")),
        );
        assert_eq!(
            *log.borrow(),
            vec![
                "error:0".to_string(),
                "enter:187".to_string(),
                "leave:187".to_string()
            ]
        );

        let mut lock = None;
        let mut devices2 = vec![None; 3];
        devices2[1] = Some(0x300);
        let log = RefCell::new(Vec::new());
        sub_575a50_upgrade(
            &mut lock,
            1,
            &devices2,
            |err| log.borrow_mut().push(format!("error:{err}")),
            || {
                log.borrow_mut().push("create".to_string());
                0xCC
            },
            |h| log.borrow_mut().push(format!("enter:{h}")),
            |h, cmd| log.borrow_mut().push(format!("escape:{h}:{cmd}")),
            |h| log.borrow_mut().push(format!("leave:{h}")),
        );
        assert_eq!(lock, Some(0xCC));
        assert_eq!(
            *log.borrow(),
            vec![
                "error:0".to_string(),
                "create".to_string(),
                "enter:204".to_string(),
                "escape:768:6".to_string(),
                "leave:204".to_string()
            ]
        );
    }

    #[test]
    fn upgrade4_sub_545950_uses_pointer_value_as_addend() {
        let mut header = [0u8; 8];
        header[2..4].copy_from_slice(&0x0103u16.to_le_bytes());
        header[4..8].copy_from_slice(&40i32.to_le_bytes());
        let mut seen = None;
        let result = sub_545950_upgrade(&header, 0x1000, |v2| {
            seen = Some(v2);
            5
        });
        assert_eq!(seen, Some(0x103));
        assert_eq!(result, 0x1000 + 40 + 5);

        header[2..4].copy_from_slice(&3u16.to_le_bytes());
        assert_eq!(
            sub_545950_upgrade(&header, 0x1000, |_| panic!("decode must not run")),
            0
        );
        assert_eq!(
            sub_545950_upgrade(&[0u8; 4], 0x1000, |_| panic!("decode must not run")),
            0
        );
    }

    #[test]
    fn upgrade4_sub_5898c0_indexes_table_by_low_byte_plus_one() {
        let mut table = [0u8; 256];
        table[0x35] = 0x80;
        assert!(sub_5898c0_upgrade(0x1234, false, &table));
        assert!(!sub_5898c0_upgrade(0x1235, false, &table));
        assert!(!sub_5898c0_upgrade(0x1234, false, &[0x7F; 256]));

        table[0] = 0x80;
        assert!(sub_5898c0_upgrade(0x12FF, false, &table));
        assert!(!sub_5898c0_upgrade(0x12FE, false, &table));

        assert!(sub_5898c0_upgrade(0x8281, true, &table));
        assert!(sub_5898c0_upgrade(0x829A, true, &table));
        assert!(!sub_5898c0_upgrade(0x8280, true, &[0xFF; 256]));
        assert!(!sub_5898c0_upgrade(0x829B, true, &[0xFF; 256]));
    }

    #[test]
    fn upgrade4_sub_463cc0_calls_memset_with_retail_constant() {
        let log = RefCell::new(Vec::new());
        let result = sub_463cc0_upgrade(
            || log.borrow_mut().push("setup".to_string()),
            |ptr, value, len| {
                log.borrow_mut()
                    .push(format!("memset:{ptr:#x}:{value}:{len}"));
                ptr as i32
            },
        );
        assert_eq!(result, 0x0068_210C);
        assert_eq!(
            *log.borrow(),
            vec!["setup".to_string(), "memset:0x68210c:0:120".to_string()]
        );

        let result = sub_463cc0_upgrade(|| {}, |_, _, _| 0);
        assert_eq!(result, 0);
    }

    #[test]
    fn upgrade4_sub_439d20_active_releases_old_global_and_clears_it() {
        let mut global = 0x1234;
        let mut freed = None;
        let result = sub_439d20_upgrade(&mut global, |value| {
            freed = Some(value);
            1
        });
        assert_eq!(freed, Some(0x1234));
        assert_eq!(result, Some(1));
        assert_eq!(global, 0);

        let mut global = 0;
        assert_eq!(
            sub_439d20_upgrade(&mut global, |_| panic!("release on inactive global")),
            None
        );
        assert_eq!(global, 0);
    }

    #[test]
    fn upgrade4_sub_5765f0_checks_crc_send_and_live_edx_early_return() {
        let result = sub_5765f0_upgrade(
            0x1000,
            0x2000,
            0x42,
            |object, arg| {
                assert_eq!((object, arg), (0x1000, 0));
                (3, 0x77)
            },
            |_, _| panic!("crc must not run when fewer than four bytes exist"),
            |_, _, _| panic!("send must not run when fewer than four bytes exist"),
        );
        assert_eq!(result, 0x77);

        let mut crc_seen = None;
        let mut send_seen = None;
        let result = sub_5765f0_upgrade(
            0x1000,
            0x2000,
            0x42,
            |object, arg| {
                assert_eq!((object, arg), (0x1000, 0));
                (4, 0)
            },
            |buffer, len| {
                assert_eq!(*buffer, [0xFE, 0x42, 0, 0]);
                assert_eq!(len, 4);
                crc_seen = Some(*buffer);
                buffer[2] = 0x12;
                buffer[3] = 0x34;
            },
            |object, vtable, buffer| {
                assert_eq!((object, vtable), (0x1000, 0x2000));
                send_seen = Some(*buffer);
                4
            },
        );
        assert_eq!(result, 1);
        assert_eq!(crc_seen, Some([0xFE, 0x42, 0, 0]));
        assert_eq!(send_seen, Some([0xFE, 0x42, 0x12, 0x34]));

        let result = sub_5765f0_upgrade(
            0x1000,
            0x2000,
            0x42,
            |_, _| (4, 0),
            |buffer, _| {
                buffer[2] = 0x12;
                buffer[3] = 0x34;
            },
            |_, _, _| 3,
        );
        assert_eq!(result, 0);
    }

    #[test]
    fn upgrade4_sub_53c8a0_registers_fixed_command_and_live_ecx() {
        let mut stored = 0;
        let mut registered = None;
        let result = sub_53c8a0_upgrade(
            0xDEAD_BEEFu32 as i32,
            0x1234,
            &mut stored,
            |probe| {
                assert_eq!(probe, 2);
                true
            },
            |code, ptr, ctx, callback| {
                registered = Some((code, ptr, ctx, callback));
            },
        );
        assert_eq!(result, 1);
        assert_eq!(stored, 0xDEAD_BEEFu32 as i32);
        assert_eq!(registered, Some((31, 0x0085_356C, 0x1234, 0x0053_C590)));

        let mut stored = 0;
        assert_eq!(
            sub_53c8a0_upgrade(
                -5,
                7,
                &mut stored,
                |_| false,
                |_, _, _, _| panic!("register must not run on failed probe")
            ),
            1
        );
        assert_eq!(stored, -5);
    }

    #[test]
    fn upgrade4_sub_504b00_records_fpu_control_word_and_fixed_arg() {
        let log = RefCell::new(Vec::new());
        let result = sub_504b00_upgrade(
            || log.borrow_mut().push("finit".to_string()),
            |cw| log.borrow_mut().push(format!("fldcw:{cw:#x}")),
            |id, arg| {
                log.borrow_mut().push(format!("call:{id}:{arg:?}"));
            },
            || {
                log.borrow_mut().push("last".to_string());
                0x456
            },
        );
        assert_eq!(result, 0x456);
        assert_eq!(
            *log.borrow(),
            vec![
                "finit".to_string(),
                "fldcw:0x821564".to_string(),
                "call:0:None".to_string(),
                "call:1:None".to_string(),
                "call:2:None".to_string(),
                "call:3:Some(8554404)".to_string(),
                "call:4:None".to_string(),
                "call:5:None".to_string(),
                "call:6:None".to_string(),
                "call:7:None".to_string(),
                "last".to_string()
            ]
        );
    }

    #[test]
    fn upgrade4_sub_54adf0_passes_this_and_live_edx_returns_saved() {
        assert_eq!(
            sub_54adf0_upgrade(
                false,
                0xDEAD,
                0x33,
                || panic!("lock must not run when disabled"),
                |_, _| panic!("action must not run when disabled"),
                || panic!("unlock must not run when disabled")
            ),
            -10
        );

        let log = RefCell::new(Vec::new());
        let result = sub_54adf0_upgrade(
            true,
            0xDEAD,
            0x33,
            || log.borrow_mut().push("lock".to_string()),
            |this, live_edx| {
                log.borrow_mut().push(format!("action:{this}:{live_edx}"));
                0x55
            },
            || log.borrow_mut().push("unlock".to_string()),
        );
        assert_eq!(result, 0x55);
        assert_eq!(
            *log.borrow(),
            vec![
                "lock".to_string(),
                "action:57005:51".to_string(),
                "unlock".to_string()
            ]
        );
    }

    #[test]
    fn upgrade4_sub_5552a0_forwards_two_args_and_allocates_size() {
        let mut seen_fill = None;
        let mut allocated = Vec::new();
        let result = sub_5552a0_upgrade(
            0x11,
            0x22,
            |a1, a2| {
                seen_fill = Some((a1, a2));
                (16, 77)
            },
            |size| allocated.push(size),
        );
        assert_eq!(seen_fill, Some((0x11, 0x22)));
        assert_eq!(allocated, vec![16]);
        assert_eq!(result, 77);

        let mut allocated = Vec::new();
        let result = sub_5552a0_upgrade(0x11, 0x22, |_, _| (0, 0x66), |size| allocated.push(size));
        assert!(allocated.is_empty());
        assert_eq!(result, 0x66);
    }

    #[test]
    fn upgrade4_sub_5057c0_uses_fixed_string_two_and_writes_target() {
        let mut words = [9u16, 9u16];
        let mut dispatched = None;
        let mut object = [0u8; SUB_5057C0_WORD_OFFSET + 2];
        object[SUB_5057C0_WORD_OFFSET..SUB_5057C0_WORD_OFFSET + 2]
            .copy_from_slice(&0x7777u16.to_le_bytes());
        let object_word = |object: &[u8; SUB_5057C0_WORD_OFFSET + 2]| {
            u16::from_le_bytes([
                object[SUB_5057C0_WORD_OFFSET],
                object[SUB_5057C0_WORD_OFFSET + 1],
            ])
        };
        let result = sub_5057c0_upgrade(
            &mut words,
            |name| {
                assert_eq!(name, 0x0059_E059);
                0x77
            },
            |v1, v2| dispatched = Some((v1, v2)),
            &mut object,
            0x0102_0304,
        );
        assert_eq!(words, [0, 0]);
        assert_eq!(dispatched, Some((0x77, 2)));
        assert_eq!(object_word(&object), 2);
        assert_eq!(result, 0x0102_0304);

        let mut words = [1u16, 2];
        let mut dispatched = None;
        let mut object = [0u8; SUB_5057C0_WORD_OFFSET + 2];
        assert_eq!(
            sub_5057c0_upgrade(
                &mut words,
                |name| {
                    assert_eq!(name, 0x0059_E059);
                    0
                },
                |v1, v2| dispatched = Some((v1, v2)),
                &mut object,
                -1
            ),
            -1
        );
        assert_eq!(words, [0, 0]);
        assert_eq!(dispatched, Some((0, 2)));
        assert_eq!(object_word(&object), 2);
    }

    #[test]
    fn upgrade4_sub_55ff60_releases_copies_table_and_publishes() {
        let mut source = [0u32; SUB_55FF60_WORDS];
        for (i, value) in source.iter_mut().enumerate() {
            *value = (i as u32).wrapping_mul(3).wrapping_add(7);
        }
        let log = RefCell::new(Vec::new());
        let mut global = 0xDEADu32;
        let result = sub_55ff60_upgrade(
            &mut global,
            |old| {
                assert_eq!(old, 0xDEAD);
                log.borrow_mut().push("release".to_string());
            },
            &source,
            |buffer, ecx| {
                assert_eq!(buffer, &source);
                assert_eq!(ecx, 0);
                log.borrow_mut().push("build".to_string());
                0x5555
            },
        );
        assert_eq!(result, 1);
        assert_eq!(global, 0x5555);
        assert_eq!(
            *log.borrow(),
            vec!["release".to_string(), "build".to_string()]
        );

        let mut global = 0u32;
        let log = RefCell::new(Vec::new());
        let result = sub_55ff60_upgrade(
            &mut global,
            |_| panic!("release must not run for null global"),
            &source,
            |buffer, ecx| {
                assert_eq!(buffer, &source);
                assert_eq!(ecx, 0);
                log.borrow_mut().push("build".to_string());
                0
            },
        );
        assert_eq!(result, 0);
        assert_eq!(global, 0);
        assert_eq!(*log.borrow(), vec!["build".to_string()]);
    }

    #[test]
    fn upgrade4_sub_54c0c0_passes_five_call_args_and_returns_local() {
        assert_eq!(
            sub_54c0c0_upgrade(0x55, None, |_, _, _, _| panic!("parse must not run")),
            0
        );

        let mut seen = None;
        let result = sub_54c0c0_upgrade(0x55, Some(0x1234), |a1, a2, a3, a5| {
            seen = Some((a1, a2, a3, a5));
            0xABCD
        });
        assert_eq!(seen, Some((0x55, 0x1234, 0, 0x009E_7F98)));
        assert_eq!(result, 0xABCD);
    }
}
