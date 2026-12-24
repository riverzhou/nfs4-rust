//! Complete retail models for partial ledger rows upgraded in
//! `build/recon/ledger_upgrades/p2-upgrade3.md`.
//!
//! Every item completes an existing partial row from
//! `docs/FUNCTION_ALIGNMENT.md`.  The evidence comes from the Hex-Rays body in
//! `re/decompiled/all/*.c` and, for the registers and stack arguments that
//! Hex-Rays dropped, from the instruction stream in `re/ida/bin/nfs4.exe`
//! (image base `0x400000`).  Tests pin the recovered call arguments, the
//! register conventions of the callees and the exact branch conditions.

use std::cell::Cell;

// ---------------------------------------------------------------------------
// 0x004757B0
// ---------------------------------------------------------------------------

/// Complete port of `sub_4757B0` (`0x004757B0`).
///
/// The disassembly at `004757C0..004757D5` stores the return value of
/// `sub_4734F0(a1)` in `ebx->edx`; then `004757D7..004757E1` fills a 300-byte
/// stack record with `EAX=a1, EDX=&record`; finally `004757E3..004757E8`
/// loads that value into `EDX`, the record address into `EAX` and calls
/// `sub_4754E0(EAX=&record, EDX=resolved)`.  The previous partial helper
/// dropped the `resolved` argument.  A non-zero validator result returns -1,
/// otherwise 0.
pub fn sub_4757b0_upgrade<R, C, V>(a1: i32, mut resolve: R, mut capture: C, mut validate: V) -> i32
where
    R: FnMut(i32) -> i32,
    C: FnMut(i32, &mut [u8; 300]),
    V: FnMut(&[u8; 300], i32) -> i32,
{
    let resolved = resolve(a1);
    let mut record = [0u8; 300];
    capture(a1, &mut record);
    if validate(&record, resolved) != 0 {
        -1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x00476B20
// ---------------------------------------------------------------------------

/// The table address loaded at `00476B2A` (`mov eax,ds:dword_7C4B80`).
pub const SUB_476B20_TABLE: u32 = 0x007C_4B80;
/// The name index loaded at `00476B4D` (`mov eax,4Ch`).
pub const SUB_476B20_NAME_INDEX: i32 = 0x4C;
/// `fld [ebp-18h]` after the 44-byte record fill reads record dword 5.
pub const SUB_476B20_VALUE_OFFSET: usize = 20;
/// Destination handed to the number formatter `sub_49F820`.
pub const SUB_476B20_NUMBER_BUFFER: u32 = 0x0068_BFA0;

/// Complete port of `sub_476B20` (`0x00476B20`).
///
/// `00476B2A..00476B38` calls `sub_451890` with `EAX=dword_7C4B80`,
/// `EDX=&record`, `ECX=this`.  The record is 44 bytes and its dword 5 is a
/// float; `00476B3B` loads that float and calls `sub_49F820` with the
/// destination `byte_68BFA0` in EAX.  Next `00476B4D` asks `sub_530080` for
/// index `0x4C`, and the `"%s: %s"` `sprintf_` writes into `aBlarg` and
/// returns the character count.  The partial helper neither passed the table
/// address nor used the float field or the destination buffer.
pub fn sub_476b20_upgrade<Q, M, N>(
    this: i32,
    live_ecx: i32,
    mut query: Q,
    mut format_number: M,
    mut name: N,
) -> (i32, String)
where
    Q: FnMut(u32, i32, &mut [u8; 44]) -> i32,
    M: FnMut(u32, f32, &mut String) -> i32,
    N: FnMut(i32, i32) -> String,
{
    let mut record = [0u8; 44];
    let _found = query(SUB_476B20_TABLE, this, &mut record);
    let value = f32::from_le_bytes([
        record[SUB_476B20_VALUE_OFFSET],
        record[SUB_476B20_VALUE_OFFSET + 1],
        record[SUB_476B20_VALUE_OFFSET + 2],
        record[SUB_476B20_VALUE_OFFSET + 3],
    ]);
    let mut number_text = String::new();
    let _number_len = format_number(SUB_476B20_NUMBER_BUFFER, value, &mut number_text);
    let label = name(SUB_476B20_NAME_INDEX, live_ecx);
    let summary = format!("{label}: {number_text}");
    (summary.len() as i32, summary)
}

// ---------------------------------------------------------------------------
// 0x00566A34
// ---------------------------------------------------------------------------

/// Which caller register supplies the source string of `sub_566A8C`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub566a34Source {
    /// `EBP` (the application-name argument of `sub_5669F0`/`sub_566A14`).
    Ebp,
    /// `EBX` (the key-name argument of `sub_5669F0`/`sub_566A14`).
    Ebx,
}

/// Complete port of `sub_566A34` (`0x00566A34`).
///
/// The body fills a 256-byte stack buffer in three stages.  First
/// `ECX=256, EDI=buffer, ESI=EBP` calls `sub_566A8C`; that helper copies a
/// byte, stops at the zero terminator and rewinds `EDI` one byte so the next
/// store overwrites the terminator.  Then `stosb` writes `'_'` (95) and
/// `dec ecx` precedes the second copy from `ESI=EBX`.  `sub_566AC0` uppercases
/// the complete C string in place, and `getenv` receives the buffer.
/// The previous partial helper dropped both source registers, the rewound
/// terminator, the capacity decrement and the uppercase pass.
pub fn sub_566a34_upgrade<F, U, L>(mut copy_source: F, mut uppercase: U, lookup: L) -> Option<i32>
where
    F: FnMut(Sub566a34Source, &mut [u8; 256], &mut usize, &mut usize),
    U: FnMut(&mut [u8; 256]),
    L: FnOnce(&[u8; 256]) -> Option<i32>,
{
    let mut buffer = [0u8; 256];
    let mut cursor = 0usize;
    let mut remaining = 256usize;
    copy_source(
        Sub566a34Source::Ebp,
        &mut buffer,
        &mut cursor,
        &mut remaining,
    );
    buffer[cursor] = 95;
    cursor += 1;
    remaining -= 1;
    copy_source(
        Sub566a34Source::Ebx,
        &mut buffer,
        &mut cursor,
        &mut remaining,
    );
    uppercase(&mut buffer);
    lookup(&buffer)
}

// ---------------------------------------------------------------------------
// 0x00513BF0
// ---------------------------------------------------------------------------

/// `0xFFFFFF9D` = -99, the EAX argument of the fallback `sub_517680`.
pub const SUB_513BF0_FALLBACK_EAX: i32 = -99;
/// `mov eax,offset sub_513E80` before `sub_4820C0`.
pub const SUB_513BF0_CALLBACK: u32 = 0x0051_3E80;
/// `mov edx,1640h` before `sub_547C8C`.
pub const SUB_513BF0_ZERO_LEN: usize = 0x1640;
/// The frame is 1424 dwords; word 0 is 2 and word 1414 is cleared.
pub const SUB_513BF0_WORD0: i32 = 2;
pub const SUB_513BF0_WORD1414: usize = 1414;

/// Complete port of `sub_513BF0` (`0x00513BF0`).
///
/// When `sub_5179C0()` is zero, `00513C05` sets `EAX=-99` and tail-calls
/// `sub_517680`.  Otherwise `00513C0F..00513C18` zero the 5696-byte
/// (`0x1640`) frame with `EAX=&frame, EDX=0x1640`; the frame word 0 becomes
/// 2 and word 1414 (byte offset `0x1638`) becomes 0.  `00513C2B` registers
/// the callback `0x513E80` in EAX, then `00513C35` dispatches the frame in
/// EAX and the preserved ECX.  Both tail calls return their EAX unchanged.
pub fn sub_513bf0_upgrade<P, F, Z, R, D>(
    probe: P,
    fallback: F,
    zero: Z,
    register: R,
    dispatch: D,
    live_ecx: i32,
) -> i32
where
    P: FnOnce() -> i32,
    F: FnOnce(i32) -> i32,
    Z: FnOnce(&mut [u8; 5696], usize),
    R: FnOnce(u32),
    D: FnOnce(&[u8; 5696], i32) -> i32,
{
    if probe() == 0 {
        return fallback(SUB_513BF0_FALLBACK_EAX);
    }
    let mut frame = [0u8; 5696];
    zero(&mut frame, SUB_513BF0_ZERO_LEN);
    frame[0..4].copy_from_slice(&SUB_513BF0_WORD0.to_le_bytes());
    let word1414 = SUB_513BF0_WORD1414 * 4;
    frame[word1414..word1414 + 4].copy_from_slice(&0i32.to_le_bytes());
    register(SUB_513BF0_CALLBACK);
    dispatch(&frame, live_ecx)
}

// ---------------------------------------------------------------------------
// 0x0055FE80
// ---------------------------------------------------------------------------

/// The allocation pool global read into EBX at `0055FE99`/`0055FEB7`.
pub const SUB_55FE80_POOL_GLOBAL: u32 = 0x005C_3998;

/// Complete port of `sub_55FE80` (`0x0055FE80`).
///
/// Both `sub_545990` calls take `EAX=name`, `EDX=size`, `EBX=dword_5C3998`.
/// The first keeps the pointer both in `EDI` and `ECX`; the second failure
/// returns `ECX ^ EDI` (the live ECX after the second allocation).  On at
/// least one success, `0055FEE9` pushes the live ECX as the fifth argument,
/// sets `EBX=5, EDX=a1, ECX=temp, EAX=256` and calls `sub_55F630`; after the
/// build, `0055FEF8` frees the temporary in EAX and returns the first pointer
/// from EDI.
#[allow(clippy::too_many_arguments)]
pub fn sub_55fe80_upgrade<A, B, F>(
    a1: i32,
    ecx_after_second_alloc: i32,
    pool: i32,
    mut alloc: A,
    mut build: B,
    mut free: F,
) -> i32
where
    A: FnMut(&'static str, usize, i32) -> Option<usize>,
    B: FnMut(i32, i32, usize, i32, i32) -> i32,
    F: FnMut(usize),
{
    let first = match alloc("inversetbl", 0x8000, pool) {
        Some(pointer) => pointer,
        None => return 0,
    };
    let temporary = match alloc("inversetmp", 0x20000, pool) {
        Some(pointer) => pointer,
        None => return (first as i32) ^ ecx_after_second_alloc,
    };
    build(256, a1, temporary, 5, ecx_after_second_alloc);
    free(temporary);
    first as i32
}

// ---------------------------------------------------------------------------
// 0x00566DA0
// ---------------------------------------------------------------------------

/// The three globals maintained by `sub_566DA0`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub566da0State {
    pub lock: Option<usize>,
    pub handle: usize,
    pub limit: i32,
}

/// Complete port of `sub_566DA0` (`0x00566DA0`).
///
/// The disassembly expands the decompiler's two opaque `sub_547C8C` calls:
/// after `EnterCriticalSection`, the limit defaults to 64, `limit << 5` is
/// stored in a stack word and its address is passed in EAX to `sub_56EE10`;
/// the resulting handle and limit are written to `dword_5C6244` /
/// `dword_5C6240`.  On success the job buffer is cleared for `limit << 5`
/// bytes and `dword_A112B0` for 0x80 bytes, then the critical section is
/// left.  There are no "signal" calls in the retail body; the previous
/// partial helper modelled two of them.
pub fn sub_566da0_upgrade<L, R, E, V, C, Z>(
    state: &mut Sub566da0State,
    a1: i32,
    create_lock: L,
    release_old: R,
    mut enter: E,
    mut leave: V,
    mut create_job: C,
    mut zero: Z,
) where
    L: FnOnce() -> usize,
    R: FnOnce(),
    E: FnMut(usize),
    V: FnMut(usize),
    C: FnMut(i32) -> usize,
    Z: FnMut(usize, usize),
{
    if state.lock.is_none() {
        state.lock = Some(create_lock());
    }
    let lock = state.lock.unwrap_or(0);
    if state.handle != 0 {
        release_old();
    }
    enter(lock);
    let limit = if a1 == 0 { 64 } else { a1 };
    let words = limit.wrapping_shl(5);
    let handle = create_job(words);
    state.handle = handle;
    state.limit = limit;
    if handle != 0 {
        zero(handle, words as usize);
        zero(0x00A1_12B0, 0x80);
    }
    leave(lock);
}

// ---------------------------------------------------------------------------
// 0x0055E7F0
// ---------------------------------------------------------------------------

/// Complete port of `sub_55E7F0` (`0x0055E7F0`).
///
/// The disassembly recovers the value the decompiler reports as an unknown
/// register: `0055E82A mov edx,eax` saves the first `sub_55E890` result, and
/// the early-success block at `0055E86A` runs `sub_55E6C0` and returns that
/// EDX, not an arbitrary v6.  The second style check reuses the ECX style
/// value loaded at `0055E823`; `0055E84D` puts `a1` in EDX.  All failed
/// probes clean up with `sub_55E6C0` and return 10, including the final
/// `sub_55EB10()==0` path (`0055E862 -> 0055E806`).  A window flag of -1
/// returns 10 before reading any window state.
pub fn sub_55e7f0_upgrade<S, W, C, E>(
    state: &mut i32,
    window_flag: i32,
    a1: i32,
    style_in_ecx: i32,
    read_style: S,
    mut style_check: W,
    mut probe: C,
    mut event: E,
) -> i32
where
    S: FnOnce() -> i32,
    W: FnMut(i32, i32) -> i32,
    C: FnMut() -> i32,
    E: FnMut(&'static str, i32),
{
    *state = 0;
    if window_flag == -1 {
        return 10;
    }
    let style = read_style();
    let first = style_check(style, 1);
    if first != 0 {
        event("55E6C0", 0);
        return first;
    }
    if probe() == 0 {
        event("55E6C0", 0);
        return 10;
    }
    event("55EBE0", 0);
    event("55E6C0", 0);
    event("546790", 500);
    if style_check(style_in_ecx, a1) == 10 {
        event("55E6C0", 0);
        return 10;
    }
    if probe() == 0 {
        event("55E6C0", 0);
        return 10;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x00420470
// ---------------------------------------------------------------------------

/// The globals read by `sub_420470`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub420470State {
    pub mode: i32,
    pub cross_a: i32,
    pub cross_b: i32,
    pub flag_5cea5c: i32,
    pub handle_5ceb90: i32,
    pub live_ecx: i32,
}

/// Externally visible calls made by `sub_420470`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub420470Call {
    CrossMismatch,
    FlagEvent,
    Start {
        eax: i32,
        edx: i32,
        ebx: i32,
        ecx: i32,
    },
    Tick(i32),
    Drain(i32),
    PollHook,
    Resolve(i32, i32),
}

/// Complete port of `sub_420470` (`0x00420470`).
///
/// The body is void.  In mode 3 only the mismatch between `dword_7C3CF8` and
/// `dword_7C3CEC` calls `sub_420B90` and returns.  Otherwise the flag event
/// `sub_421720` is optional, and `004204B4..004204CB` loads `EDX=1000`,
/// `EAX=[0x5CEB90]`, `EBX=0` before `sub_5499C0`.  The drain loop calls
/// `sub_54A650` and, while positive, calls `sub_54A790` with `EAX=0`.
/// `sub_54A4C8` receives the handle in EAX, `sub_4205E0` returns the EAX
/// forwarded to `sub_41FD40`, and `dword_5CEA70` is cleared to zero.
pub fn sub_420470_upgrade<P, Q, H>(
    state: &mut Sub420470State,
    mut emit: P,
    mut pending: Q,
    mut poll_hook: H,
) where
    P: FnMut(Sub420470Call),
    Q: FnMut() -> i32,
    H: FnMut() -> i32,
{
    if state.mode == 3 {
        if state.cross_a != state.cross_b {
            emit(Sub420470Call::CrossMismatch);
        }
        return;
    }
    if state.flag_5cea5c != 0 {
        emit(Sub420470Call::FlagEvent);
    }
    emit(Sub420470Call::Start {
        eax: state.handle_5ceb90,
        edx: 1000,
        ebx: 0,
        ecx: state.live_ecx,
    });
    while pending() > 0 {
        emit(Sub420470Call::Tick(0));
    }
    emit(Sub420470Call::Drain(state.handle_5ceb90));
    emit(Sub420470Call::PollHook);
    let previous = poll_hook();
    emit(Sub420470Call::Resolve(previous, state.live_ecx));
    state.mode = 0;
}

// ---------------------------------------------------------------------------
// 0x0052ACF0
// ---------------------------------------------------------------------------

/// The queue fields read by `sub_52ACF0`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub52acf0State {
    pub active: i32,
    pub frame_count: i32,
    pub field20: i32,
    pub field2c: i32,
}

/// Complete port of `sub_52ACF0` (`0x0052ACF0`).
///
/// The decompiled dead loop is kept exactly: after `sub_52A200` the reloaded
/// bound is `state.frame_count`, so the guard can never be entered.  The
/// post-loop calls recover their addresses from the disassembly: field
/// `+0x20` is passed in EAX to `sub_52D8C0`, field `+0x2C` in EAX to
/// `sub_545B30`, and the state pointer in EAX to `sub_52A0A0`; its result is
/// the return value.  Inactive queues return the original state pointer in
/// EAX without touching any callback.
pub fn sub_52acf0_upgrade<R, L, W, T, D, F, G>(
    state: &mut Sub52acf0State,
    state_address: i32,
    mut reset: R,
    mut log: L,
    mut remove: W,
    mut tick: T,
    mut destroy: D,
    mut release: F,
    mut finish: G,
) -> i32
where
    R: FnMut(&mut Sub52acf0State) -> i32,
    L: FnMut(i32, i32, i32),
    W: FnMut(i32),
    T: FnMut(i32),
    D: FnMut(i32),
    F: FnMut(i32),
    G: FnMut(&mut Sub52acf0State) -> i32,
{
    if state.active == 0 {
        return state_address;
    }
    state.active = 0;
    let _ = reset(state);
    let mut i = state.frame_count;
    loop {
        if i >= state.frame_count {
            break;
        }
        log(14, 1, i);
        remove(i);
        tick(0);
        i = reset(state);
    }
    destroy(state.field20);
    release(state.field2c);
    finish(state)
}

// ---------------------------------------------------------------------------
// 0x00415FE0
// ---------------------------------------------------------------------------

/// Sub-object reached through `[a1+0x29C]` by `sub_415FE0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub415fe0Sub {
    pub field_1e8: i32,
}

/// Input object of `sub_415FE0`; `pointer` is the value passed as EDX to
/// `sub_413420`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub415fe0Object {
    pub pointer: i32,
    pub field_29c: Sub415fe0Sub,
}

/// Complete port of `sub_415FE0` (`0x00415FE0`).
///
/// Registers recovered from the disassembly: the random draw is called with
/// `EAX=0, EDX=0` and the divisor `EBX=100` (`div ebx`), not with an
/// arbitrary argument pair; `sub_413420` receives `EAX=87, EDX=a1`;
/// `sub_413A80` receives `EAX=0, EDX=2, ECX=0, EBX=135` and the dword at
/// `[[a1+0x29C]+0x1E8]` on the stack; the snapshot `sub_41D060` receives
/// `EAX=a2`, and `sub_413F90` receives `EAX=2, EDX=&snapshot, EBX=a2`.
/// Both `sub_413330` sites keep the live ECX supplied by the caller.  The
/// final EAX is the unchanged `a2`.
pub fn sub_415fe0_upgrade<D, R, S, E>(
    global_87ee74: i32,
    object: Sub415fe0Object,
    a2: i32,
    ecx_first: i32,
    ecx_second: i32,
    mut decide: D,
    mut roll: R,
    mut snapshot: S,
    mut event: E,
) -> i32
where
    D: FnMut(i32) -> bool,
    R: FnMut(i32, i32) -> u32,
    S: FnMut(i32) -> i32,
    E: FnMut(&'static str, &[i32]),
{
    if global_87ee74 + 3 < 14 {
        let chosen = decide(1) || (roll(0, 0) % 100) > 0x32;
        if chosen {
            event("413420", &[87, object.pointer]);
        } else {
            event("413A80", &[0, 2, 0, 135, object.field_29c.field_1e8]);
        }
        let snapshot_value = snapshot(a2);
        event("413F90", &[2, snapshot_value, a2]);
        event("413330", &[0, 2, ecx_first, 0]);
        event("413DA0", &[0, 1]);
        event("413330", &[0, 0, ecx_second, 0]);
    }
    a2
}

// ---------------------------------------------------------------------------
// 0x0047C810
// ---------------------------------------------------------------------------

/// Complete port of `sub_47C810` (`0x0047C810`).
///
/// `sub_4819F0` is a no-argument `__cdecl` that returns `dword_5B7614`; the
/// `(1)` shown by Hex-Rays is the live `EDX` mode value, not an argument.
/// The disassembly (`0047C83E..0047C849`) compares that status with EDX:
/// zero enters the name-check branch and calls `sub_47C4F0(EAX=0,ECX=live)`;
/// one sets the flag; all other values do nothing.  Mode 3 sets the flag
/// after the mode-1 block.  The flag byte is cleared unconditionally first.
pub fn sub_47c810_upgrade<S, N, C, R>(
    mode: i32,
    mut status: S,
    mut current_name: N,
    mut name_check: C,
    mut reset: R,
    live_ecx: i32,
) -> bool
where
    S: FnMut() -> u32,
    N: FnMut() -> i32,
    C: FnMut(i32) -> i32,
    R: FnMut(i32, i32),
{
    let mut flag = false;
    if mode == 1 {
        let value = status();
        if value == 0 {
            let name = current_name();
            if name_check(name) != 0 {
                reset(0, live_ecx);
            }
        } else if value == 1 {
            flag = true;
        }
    }
    if mode == 3 {
        flag = true;
    }
    flag
}

// ---------------------------------------------------------------------------
// 0x0047C980
// ---------------------------------------------------------------------------

/// `lea eax,[byte_7C4B30]` before the `sub_4F1E40` gate.
pub const SUB_47C980_GATE_ARGUMENT: u32 = 0x007C_4B30;

/// Complete port of `sub_47C980` (`0x0047C980`).
///
/// The gate is `sub_4F1E40(EAX=&byte_7C4B30)`; a zero result sets the flag
/// and returns, before any mode check.  In mode 1 `sub_4819F0()` (no
/// arguments) is compared **unsigned** with EDX=mode (`jb`/`jbe` at
/// `0047C9B5`/`0047C9B7`): only zero triggers `sub_47C4F0(EAX=mode,ECX=live)`,
/// equality triggers `sub_47C6B0`, and the value 2 sets the flag.  Mode 3
/// sets the flag; every path returns 0 in EAX (the flag is an out-param).
pub fn sub_47c980_upgrade<G, S, Z, O>(
    mode: i32,
    mut gate: G,
    mut status: S,
    mut on_zero: Z,
    mut on_one: O,
    live_ecx: i32,
) -> bool
where
    G: FnMut(u32) -> i32,
    S: FnMut() -> u32,
    Z: FnMut(i32, i32),
    O: FnMut(),
{
    let mut flag = false;
    if gate(SUB_47C980_GATE_ARGUMENT) == 0 {
        return true;
    }
    if mode == 1 {
        let value = status();
        let threshold = mode as u32;
        if value < threshold {
            if value == 0 {
                on_zero(mode, live_ecx);
            }
        } else if value <= threshold {
            on_one();
        } else if value == 2 {
            flag = true;
        }
    } else if mode == 3 {
        flag = true;
    }
    flag
}

// ---------------------------------------------------------------------------
// 0x00516AD0
// ---------------------------------------------------------------------------

/// Reset arguments of `sub_517920` used by `sub_516AD0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub516ad0Reset {
    pub eax: i32,
    pub text: &'static str,
    pub ebx: u32,
}

/// Dispatch arguments of `sub_517360` used by `sub_516AD0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub516ad0Dispatch {
    pub eax: i32,
    pub edx: i32,
    pub ebx: i32,
}

/// Complete port of `sub_516AD0` (`0x00516AD0`).
///
/// `sub_517470` always receives EAX=5; `sub_517360` receives the exact codes
/// 0x17 (closing), 0x16 (connecting) and 0x17 (tail), with EDX=0 and EBX=0.
/// `sub_517920` receives EAX=1, the literal message pointers
/// `"Closing old game connection."` and `"Connecting to game server."`, and
/// only the second reset carries EBX=`0x517A70`.  The first loop pumps
/// (`sub_517890`) while pending and returns 0 as soon as a pump reports
/// work.  The second loop returns 1 if pending reappears, returns 0 if the
/// stop word `dword_853568` is non-zero, and dispatches 0x17 after either
/// `word_82650E == 1` or a pump result; its EAX is 0.
pub fn sub_516ad0_upgrade<P, R, D, Q>(
    mut pending: P,
    mut reset: R,
    mut dispatch: D,
    mut pump: Q,
    stop_word: i32,
    word_82650e_is_one: bool,
) -> i32
where
    P: FnMut(i32) -> bool,
    R: FnMut(Sub516ad0Reset),
    D: FnMut(Sub516ad0Dispatch),
    Q: FnMut() -> bool,
{
    if pending(5) {
        reset(Sub516ad0Reset {
            eax: 1,
            text: "Closing old game connection.",
            ebx: 0,
        });
        dispatch(Sub516ad0Dispatch {
            eax: 0x17,
            edx: 0,
            ebx: 0,
        });
        loop {
            if !pending(5) {
                break;
            }
            if pump() {
                return 0;
            }
        }
    }
    reset(Sub516ad0Reset {
        eax: 1,
        text: "Connecting to game server.",
        ebx: 0x0051_7A70,
    });
    dispatch(Sub516ad0Dispatch {
        eax: 0x16,
        edx: 0,
        ebx: 0,
    });
    loop {
        if pending(5) {
            return 1;
        }
        if stop_word != 0 {
            return 0;
        }
        if word_82650e_is_one || pump() {
            dispatch(Sub516ad0Dispatch {
                eax: 0x17,
                edx: 0,
                ebx: 0,
            });
            return 0;
        }
    }
}

// ---------------------------------------------------------------------------
// 0x005047F8
// ---------------------------------------------------------------------------

/// Global written by the second lookup of `sub_5047F8`.
pub const SUB_5047F8_STORED_GLOBAL: u32 = 0x0082_5D54;

/// Complete port of `sub_5047F8` (`0x005047F8`).
///
/// The function is a `pusha`/`popa` wrapper, so its visible state is the
/// register inputs: `EBP="NFS4"`, `EBX="SingleProcAffinity"`, `EDX=0` for
/// the first `sub_5669F0`; then `sub_5668FC` receives
/// `EAX="KERNEL32.DLL"` and `EDX="SetProcessAffinityMask"`, `GetCurrentProcess`
/// produces the first callback argument and the callback gets `(handle, 1)`.
/// The second lookup uses `EBX="NoMovies"` with the same `EBP="NFS4"` and
/// `EDX=0`, and its result becomes both `dword_825D54` and the return EAX.
pub fn sub_5047f8_upgrade<L, G, P, C>(
    mut lookup: L,
    mut get_proc: G,
    mut current_process: P,
    mut call: C,
) -> i32
where
    L: FnMut(&'static str, &'static str, i32) -> i32,
    G: FnMut(&'static str, &'static str) -> Option<u32>,
    P: FnMut() -> usize,
    C: FnMut(u32, usize, i32),
{
    if lookup("NFS4", "SingleProcAffinity", 0) != 0 {
        if let Some(callback) = get_proc("KERNEL32.DLL", "SetProcessAffinityMask") {
            let handle = current_process();
            call(callback, handle, 1);
        }
    }
    lookup("NFS4", "NoMovies", 0)
}

// ---------------------------------------------------------------------------
// 0x005239F0
// ---------------------------------------------------------------------------

/// Mutable globals used by `sub_5239F0`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub5239f0State {
    pub lock: Option<usize>,
    pub flag_85356c: i32,
    pub word_853570: u16,
}

/// Register bundle of `sub_517360` calls emitted by `sub_5239F0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub5239f0Dispatch {
    pub eax: i32,
    pub edx: u32,
    pub ecx: i32,
    pub ebx: i32,
}

/// Complete port of `sub_5239F0` (`0x005239F0`).
///
/// `sub_555490` fills `dword_87E3B4` only when it is null.  When
/// `dword_82651C == 2`, the exact OR-chain from the body is evaluated:
/// `7C4BF4 != 2 || word_7C4BF8 == 0 || 7C4BF4 != 1 || word_7C4C3A == 0`.
/// When it holds, `dword_85356C=0`, `word_853570=0` and
/// `sub_517360(EAX=0x1A, EDX=&dword_85356C, ECX=0, EBX=0)` is called.  The
/// final dispatch is always `EAX=0x22, EDX=&dword_85356C, ECX=2, EBX=0`
/// with `dword_85356C=1`.  The function returns void.
pub fn sub_5239f0_upgrade<L, D>(
    state: &mut Sub5239f0State,
    state_is_two: bool,
    field_7c4bf4: i32,
    word_7c4bf8: u16,
    word_7c4c3a: u16,
    mut create_lock: L,
    mut dispatch: D,
) where
    L: FnMut() -> usize,
    D: FnMut(Sub5239f0Dispatch),
{
    if state.lock.is_none() {
        state.lock = Some(create_lock());
    }
    if state_is_two {
        if field_7c4bf4 != 2 || word_7c4bf8 == 0 || field_7c4bf4 != 1 || word_7c4c3a == 0 {
            state.flag_85356c = 0;
            state.word_853570 = 0;
            dispatch(Sub5239f0Dispatch {
                eax: 0x1A,
                edx: 0x0085_356C,
                ecx: 0,
                ebx: 0,
            });
        }
        state.flag_85356c = 1;
        dispatch(Sub5239f0Dispatch {
            eax: 0x22,
            edx: 0x0085_356C,
            ecx: 2,
            ebx: 0,
        });
    }
}

// ---------------------------------------------------------------------------
// 0x00516340
// ---------------------------------------------------------------------------

/// Globals cleared by `sub_516340`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub516340State {
    pub dword_7c4d3c: i32,
    pub word_82650c: u16,
    pub dword_852ee0: i32,
    pub dword_8535ac: i32,
}

/// Complete port of `sub_516340` (`0x00516340`).
///
/// The disassembly supplies the EAX arguments Hex-Rays dropped:
/// both `sub_517470` probes use EAX=5 for the closing block and EAX=4 for
/// the connecting block and its wait loop; `sub_517360` is called with
/// `(EAX=0x17, EDX=0, EBX=0)` then `(EAX=0x0F, EDX=0, EBX=0)`.  The body
/// clears `dword_7C4D3C`, `word_82650C`, `dword_852EE0` and `dword_8535AC`,
/// sleeps 100 ms while the EAX=4 query stays true, formats
/// `Leaving -> "<name>"`, hands the buffer in EAX to `sub_44F750`, calls
/// `sub_517980` with EAX=1 and returns 3.
pub fn sub_516340_upgrade<P, K, S, L, F>(
    state: &mut Sub516340State,
    mut pending: P,
    mut kick: K,
    mut sleep: S,
    name: &str,
    mut log: L,
    mut finalize: F,
) -> i32
where
    P: FnMut(i32) -> bool,
    K: FnMut(i32, i32, i32),
    S: FnMut(i32),
    L: FnMut(&str),
    F: FnMut(i32),
{
    state.dword_7c4d3c = 0;
    state.word_82650c = 0;
    state.dword_852ee0 = 0;
    state.dword_8535ac = 0;
    if pending(5) {
        kick(0x17, 0, 0);
    }
    if pending(4) {
        kick(0x0F, 0, 0);
    }
    while pending(4) {
        sleep(100);
    }
    log(&format!("Leaving -> \"{name}\""));
    finalize(1);
    3
}

// ---------------------------------------------------------------------------
// 0x00465F20
// ---------------------------------------------------------------------------

/// Constant name indices used by `sub_465F20`.
pub const SUB_465F20_SUMMARY_INDEX: i32 = 0x4D;
pub const SUB_465F20_FERRARI_INDEX: i32 = 0x2D;
pub const SUB_465F20_SELECTION_BASE: i32 = 0x15B;

/// Result of the two `sprintf_` calls in `sub_465F20`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub465f20Outcome {
    pub summary_len: i32,
    pub selection_len: i32,
    pub summary: String,
    pub selection: String,
    pub matched: bool,
    pub selected_index: i32,
}

/// Complete port of `sub_465F20` (`0x00465F20`).
///
/// The disassembly recovers the lost indices and the two branch addresses:
/// `sub_49F820` formats the float from `sub_465D60` with `EAX=&buffer`,
/// `sub_530080` is asked for index `0x4D` with that buffer, and the
/// `"%s: %s"` result goes to `unk_682B28`.  The comparison only runs when
/// `dword_682520 + 1 == 3` (i.e. mode 2); then `sub_473580` is called with
/// `EAX=dword_7C4B40, EDX=0` and its result is compared case-insensitively
/// with `"ferrari"` (`stricmp`).  A hit selects index `0x2D`; every miss,
/// including mode 2 misses, selects `0x15B + dword_682520`.  The second
/// `"%s"` `sprintf_` into `unk_682728` is the returned length.
pub fn sub_465f20_upgrade<N, F, A>(
    mode: i32,
    value: f32,
    mut label: N,
    mut format_number: F,
    mut alternate: A,
) -> Sub465f20Outcome
where
    N: FnMut(i32, &str) -> String,
    F: FnMut(f32) -> String,
    A: FnMut() -> String,
{
    let number_text = format_number(value);
    let summary_label = label(SUB_465F20_SUMMARY_INDEX, &number_text);
    let summary = format!("{summary_label}: {number_text}");
    let mut matched = false;
    let selected_index;
    let selection;
    if mode == 2 {
        let other = alternate();
        if "ferrari".eq_ignore_ascii_case(&other) {
            matched = true;
            selected_index = SUB_465F20_FERRARI_INDEX;
            selection = label(SUB_465F20_FERRARI_INDEX, "");
        } else {
            selected_index = SUB_465F20_SELECTION_BASE + mode;
            selection = label(selected_index, "");
        }
    } else {
        selected_index = SUB_465F20_SELECTION_BASE + mode;
        selection = label(selected_index, "");
    }
    Sub465f20Outcome {
        summary_len: summary.len() as i32,
        selection_len: selection.len() as i32,
        summary,
        selection,
        matched,
        selected_index,
    }
}

// ---------------------------------------------------------------------------
// 0x00475370
// ---------------------------------------------------------------------------

/// Complete port of `sub_475370` (`0x00475370`).
///
/// `EAX` starts as `a1+0x31C` (796) and `EDX` is a 300-byte stack buffer
/// for `sub_473450`.  The returned id stays in EAX while the same buffer is
/// in EDX for `sub_472690`.  Finally `sub_471E10` receives the buffer in EAX
/// and `a2` (still in EDX) as its second argument.  The function returns 0.
pub fn sub_475370_upgrade<R, F, B>(
    object_plus_796: i32,
    a2: i32,
    mut resolve: R,
    mut fill: F,
    mut build: B,
) -> i32
where
    R: FnMut(i32, &mut [u8; 300]) -> i32,
    F: FnMut(i32, &mut [u8; 300]),
    B: FnMut(&[u8; 300], i32),
{
    let mut buffer = [0u8; 300];
    let id = resolve(object_plus_796, &mut buffer);
    fill(id, &mut buffer);
    build(&buffer, a2);
    0
}

// ---------------------------------------------------------------------------
// 0x00472620
// ---------------------------------------------------------------------------

/// The prefix index passed to `sub_4FC9D0` by `sub_472620`.
pub const SUB_472620_PREFIX_INDEX: i32 = 0x0C;

/// Complete port of `sub_472620` (`0x00472620`).
///
/// `a2` is first cleared (`*a2 = 0`).  `sub_4734F0(EAX=a1)` returning zero
/// yields -1.  Otherwise `sub_472D40(EAX=a1)` selects between
/// `sub_472690(EAX=a1, EDX=a2)` and `sprintf_(a2, "%sArt", sub_4FC9D0(0x0C))`.
/// The returned value is 0.  The previous partial helper hid the `EAX`/`EDX`
/// arguments and the index `0x0C`.
pub fn sub_472620_upgrade<R, H, F, P>(
    a1: i32,
    out: &mut String,
    mut resolve: R,
    mut has_art: H,
    mut fill: F,
    mut prefix: P,
) -> i32
where
    R: FnMut(i32) -> bool,
    H: FnMut(i32) -> bool,
    F: FnMut(i32, &mut String),
    P: FnMut(i32) -> String,
{
    out.clear();
    if !resolve(a1) {
        return -1;
    }
    if has_art(a1) {
        fill(a1, out);
    } else {
        let head = prefix(SUB_472620_PREFIX_INDEX);
        *out = format!("{head}Art");
    }
    0
}

// ---------------------------------------------------------------------------
// 0x004522C0
// ---------------------------------------------------------------------------

/// Iterator cursor state of the `sub_4515C0`/`sub_451770` loop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub4522c0Cursor {
    pub field_a0: i32,
    pub field_74: i32,
}

/// Complete port of `sub_4522C0` (`0x004522C0`).
///
/// The decompiler's `v8++` is recovered by the disassembly:
/// `mov eax,[var_30]; mov edx,[var_C]; mov [edx],eax; inc [var_30]` stores
/// the old next-id through the output pointer and only then increments it;
/// the previous partial helper never wrote the output.  The iterator is a
/// two-part `(var_4, var_A0)` state.  `sub_4512A0` is called with EAX=the
/// output pointer, and every non-zero item field `[var_74]` calls
/// `sub_452380(EAX=*out_id, EDX=[var_A0])`.  A zero `sub_4536F0` guard returns
/// 0; after `sub_453660` returns 0 the function returns 0; otherwise the
/// loop ends with EAX=1.
pub fn sub_4522c0_upgrade<F, B, I, N, H>(
    a2: i32,
    out_id: &mut i32,
    next_id: &mut i32,
    mut found: F,
    mut begin: B,
    mut init_iter: I,
    mut next: N,
    mut handle: H,
) -> i32
where
    F: FnMut(i32) -> bool,
    B: FnMut() -> bool,
    I: FnMut(&mut i32) -> bool,
    N: FnMut(&mut Sub4522c0Cursor) -> bool,
    H: FnMut(i32, i32),
{
    if !found(a2) {
        return 0;
    }
    *out_id = *next_id;
    *next_id = next_id.wrapping_add(1);
    if !begin() {
        return 0;
    }
    let _ = init_iter(out_id);
    let mut cursor = Sub4522c0Cursor::default();
    while next(&mut cursor) {
        if cursor.field_74 != 0 {
            handle(*out_id, cursor.field_a0);
        }
    }
    1
}

// ---------------------------------------------------------------------------
// 0x0041E4E0
// ---------------------------------------------------------------------------

/// Global pointer to the 84-byte-stride vector-pair table (`dword_64F1A4`).
pub const SUB_41E4E0_TABLE_POINTER: u32 = 0x0064_F1A4;
/// Byte distance between consecutive table rows (`imul`-free `5*4...` chain).
pub const SUB_41E4E0_ROW_STRIDE: usize = 84;
/// Byte offset of the second three-float vector inside one row.
pub const SUB_41E4E0_SECOND_VECTOR_OFFSET: usize = 0x24;

/// The two vectors copied from one 84-byte row by `sub_41E4E0`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub41e4e0Row {
    pub first: [f32; 3],
    pub second: [f32; 3],
}

/// Read one row with the exact `84 * index` stride and `+0x24` second vector.
pub fn sub_41e4e0_row_at(table: &[u8], index: usize) -> Option<Sub41e4e0Row> {
    let start = index.checked_mul(SUB_41E4E0_ROW_STRIDE)?;
    let end = start + SUB_41E4E0_SECOND_VECTOR_OFFSET + 12;
    if end > table.len() {
        return None;
    }
    let read = |offset: usize| -> f32 {
        f32::from_le_bytes([
            table[offset],
            table[offset + 1],
            table[offset + 2],
            table[offset + 3],
        ])
    };
    let first = [read(start), read(start + 4), read(start + 8)];
    let second_start = start + SUB_41E4E0_SECOND_VECTOR_OFFSET;
    let second = [
        read(second_start),
        read(second_start + 4),
        read(second_start + 8),
    ];
    Some(Sub41e4e0Row { first, second })
}

/// Complete port of `sub_41E4E0` (`0x0041E4E0`).
///
/// The disassembly restores the arguments Hex-Rays dropped:
/// `LEA ESI,[dword_64F1A4 + 84*a2]` copies the first three-float vector to
/// `[ebp-0x30]`; the second copy at `+0x24` goes to `[ebp-0x24]`.  Then
/// `ECX=&[ebp-0x18]`, `EBX=&[ebp-0x30]`, `EDX=a1`, `EAX=1` call
/// `sub_546ED0` (one vector subtraction `source - row.first`), and
/// `EAX=&[ebp-0x24]`, `EDX=&[ebp-0x18]` call `sub_5470C0` (the dot product
/// in reversed component order).  The float is finally passed on the stack
/// to `sub_41CCE0` with `EAX=a2`, and its EAX is returned.
pub fn sub_41e4e0_upgrade<F>(index: i32, source: [f32; 3], row: &Sub41e4e0Row, mut finish: F) -> i32
where
    F: FnMut(i32, f32) -> i32,
{
    let delta = [
        source[0] - row.first[0],
        source[1] - row.first[1],
        source[2] - row.first[2],
    ];
    let dot = row.second[2] * delta[2] + row.second[1] * delta[1] + row.second[0] * delta[0];
    finish(index, dot)
}

// ---------------------------------------------------------------------------
// 0x00556160
// ---------------------------------------------------------------------------

/// Byte stride of the `dword_9EA9B0` callback table (`add edx,4`).
pub const SUB_556160_SLOT_BYTES: usize = 4;
/// Exclusive byte bound in the loop (`cmp edx,20h`).
pub const SUB_556160_TABLE_BYTES: usize = 0x20;
/// Maximum number of four-byte callback slots in one pass.
pub const SUB_556160_SLOT_COUNT: usize = SUB_556160_TABLE_BYTES / SUB_556160_SLOT_BYTES;

/// Complete port of `sub_556160` (`0x00556160`).
///
/// The missing "slot step" is `add edx,4` at `005561A7`; the loop bound is
/// `cmp edx,20h` (byte offset 32), so one pass calls at most eight four-byte
/// slots, not 32.  `sub_5469B0` makes the event handle, which is passed in
/// EAX to `sub_546A20` and later to `delay__0`; the global handle is cleared
/// at the end.  Each pass takes the critical section `dword_9EA9E4`, calls
/// `dword_9EA9B0[offset]` for successive offsets while the next slot is
/// non-zero, then leaves the critical section.  The return value is zero.
pub fn sub_556160_upgrade<O, T, E, L, I, D>(
    stop: &Cell<i32>,
    lock: usize,
    table: &[u32],
    mut open: O,
    mut tick: T,
    mut enter: E,
    mut leave: L,
    mut invoke: I,
    mut delay: D,
) -> i32
where
    O: FnMut() -> usize,
    T: FnMut(usize),
    E: FnMut(usize),
    L: FnMut(usize),
    I: FnMut(u32),
    D: FnMut(usize),
{
    let handle = open();
    while stop.get() == 0 {
        tick(handle);
        enter(lock);
        if table.first().copied().unwrap_or(0) != 0 {
            let mut offset = 0usize;
            loop {
                let address = table
                    .get(offset / SUB_556160_SLOT_BYTES)
                    .copied()
                    .unwrap_or(0);
                if address == 0 {
                    break;
                }
                invoke(address);
                offset += SUB_556160_SLOT_BYTES;
                if offset >= SUB_556160_TABLE_BYTES {
                    break;
                }
                if table
                    .get(offset / SUB_556160_SLOT_BYTES)
                    .copied()
                    .unwrap_or(0)
                    == 0
                {
                    break;
                }
            }
        }
        leave(lock);
    }
    delay(handle);
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::collections::VecDeque;

    #[test]
    fn upgrade3_sub_4757b0_forwards_resolved_value_to_validator() {
        let trace = RefCell::new(Vec::<String>::new());
        let result = sub_4757b0_upgrade(
            0x1234,
            |a1| {
                trace.borrow_mut().push(format!("resolve:{a1}"));
                0x55
            },
            |a1, buffer| {
                trace.borrow_mut().push(format!("capture:{a1}"));
                buffer[0] = 0xAB;
                buffer[299] = 0xCD;
            },
            |buffer, resolved| {
                trace.borrow_mut().push(format!("validate:{resolved}"));
                assert_eq!(buffer[0], 0xAB);
                assert_eq!(buffer[299], 0xCD);
                1
            },
        );
        assert_eq!(result, -1);
        assert_eq!(
            *trace.borrow(),
            vec![
                "resolve:4660".to_string(),
                "capture:4660".to_string(),
                "validate:85".to_string()
            ]
        );
        assert_eq!(
            sub_4757b0_upgrade(
                0,
                |_| 0,
                |_, _| {},
                |_, resolved| {
                    assert_eq!(resolved, 0);
                    0
                }
            ),
            0
        );
    }

    #[test]
    fn upgrade3_sub_476b20_uses_table_name_index_and_field5_float() {
        let (length, summary) = sub_476b20_upgrade(
            0x9999,
            0x77,
            |table, ecx, record| {
                assert_eq!(table, SUB_476B20_TABLE);
                assert_eq!(ecx, 0x9999);
                record[SUB_476B20_VALUE_OFFSET..SUB_476B20_VALUE_OFFSET + 4]
                    .copy_from_slice(&12.5f32.to_le_bytes());
                1
            },
            |destination, value, out| {
                assert_eq!(destination, SUB_476B20_NUMBER_BUFFER);
                assert_eq!(value, 12.5);
                out.push_str("12");
                2
            },
            |index, ecx| {
                assert_eq!(index, SUB_476B20_NAME_INDEX);
                assert_eq!(ecx, 0x77);
                "Oil".to_string()
            },
        );
        assert_eq!(summary, "Oil: 12");
        assert_eq!(length, 7);
    }

    #[test]
    fn upgrade3_sub_566a34_builds_app_key_with_uppercase_and_capacity() {
        let calls = RefCell::new(Vec::new());
        let outcome = sub_566a34_upgrade(
            |source, buffer, cursor, remaining| {
                calls.borrow_mut().push((source, *remaining));
                let text: &[u8] = match source {
                    Sub566a34Source::Ebp => b"NFS4",
                    Sub566a34Source::Ebx => b"SingleProcAffinity",
                };
                for &byte in text {
                    buffer[*cursor] = byte;
                    *cursor += 1;
                    *remaining -= 1;
                }
                buffer[*cursor] = 0;
            },
            |buffer| {
                let mut i = 0;
                while i < buffer.len() && buffer[i] != 0 {
                    buffer[i] = buffer[i].to_ascii_uppercase();
                    i += 1;
                }
            },
            |buffer| {
                assert_eq!(&buffer[..23], b"NFS4_SINGLEPROCAFFINITY");
                Some(42)
            },
        );
        assert_eq!(outcome, Some(42));
        assert_eq!(
            *calls.borrow(),
            vec![(Sub566a34Source::Ebp, 256), (Sub566a34Source::Ebx, 251)]
        );
    }

    #[test]
    fn upgrade3_sub_513bf0_fallback_ea_and_frame_words() {
        let saw_fallback = Cell::new(None);
        let result = sub_513bf0_upgrade(
            || 0,
            |eax| {
                saw_fallback.set(Some(eax));
                77
            },
            |_, _| panic!("zero must not run"),
            |_| panic!("register must not run"),
            |_, _| panic!("dispatch must not run"),
            0,
        );
        assert_eq!(result, 77);
        assert_eq!(saw_fallback.get(), Some(SUB_513BF0_FALLBACK_EAX));

        let zero_len = RefCell::new(0usize);
        let registered = RefCell::new(0u32);
        let result = sub_513bf0_upgrade(
            || 1,
            |_| panic!("fallback must not run"),
            |frame, len| {
                *zero_len.borrow_mut() = len;
                frame.fill(0xAA);
            },
            |callback| *registered.borrow_mut() = callback,
            |frame, ecx| {
                assert_eq!(i32::from_le_bytes(frame[0..4].try_into().unwrap()), 2);
                let at = SUB_513BF0_WORD1414 * 4;
                assert_eq!(i32::from_le_bytes(frame[at..at + 4].try_into().unwrap()), 0);
                assert_eq!(frame[4], 0xAA);
                assert_eq!(ecx, 0x33);
                42
            },
            0x33,
        );
        assert_eq!(result, 42);
        assert_eq!(*zero_len.borrow(), SUB_513BF0_ZERO_LEN);
        assert_eq!(*registered.borrow(), SUB_513BF0_CALLBACK);
    }

    #[test]
    fn upgrade3_sub_55fe80_names_pool_sizes_and_xor_failure() {
        let calls = RefCell::new(Vec::<(String, usize, i32)>::new());
        let built = RefCell::new(Vec::new());
        let freed = RefCell::new(Vec::new());
        let mut allocations = VecDeque::from([Some(0x2000usize), Some(0x18000usize)]);
        let result = sub_55fe80_upgrade(
            0x77,
            0xCAFE,
            0x10,
            |name, size, pool| {
                calls.borrow_mut().push((name.to_string(), size, pool));
                allocations.pop_front().flatten()
            },
            |count, a1, temp, five, ecx| {
                built.borrow_mut().push((count, a1, temp, five, ecx));
                0
            },
            |pointer| freed.borrow_mut().push(pointer),
        );
        assert_eq!(result, 0x2000);
        assert_eq!(
            *calls.borrow(),
            vec![
                ("inversetbl".to_string(), 0x8000, 0x10),
                ("inversetmp".to_string(), 0x20000, 0x10)
            ]
        );
        assert_eq!(*built.borrow(), vec![(256, 0x77, 0x18000, 5, 0xCAFE)]);
        assert_eq!(*freed.borrow(), vec![0x18000]);

        let mut failure_allocs = VecDeque::from([Some(0x2000usize), None]);
        assert_eq!(
            sub_55fe80_upgrade(
                0,
                0x1234,
                0,
                |_, _, _| failure_allocs.pop_front().flatten(),
                |_, _, _, _, _| panic!("build must not run"),
                |_| panic!("free must not run"),
            ),
            0x2000 ^ 0x1234
        );
        assert_eq!(
            sub_55fe80_upgrade(
                0,
                0,
                0,
                |_, _, _| None,
                |_, _, _, _, _| panic!(),
                |_| panic!()
            ),
            0
        );
    }

    #[test]
    fn upgrade3_sub_566da0_clears_job_and_global_without_signals() {
        let trace = RefCell::new(Vec::<String>::new());
        let mut state = Sub566da0State {
            lock: None,
            handle: 0x99,
            limit: 0,
        };
        sub_566da0_upgrade(
            &mut state,
            0,
            || {
                trace.borrow_mut().push("create_lock".to_string());
                0x111
            },
            || trace.borrow_mut().push("release_old".to_string()),
            |lock| trace.borrow_mut().push(format!("enter:{lock}")),
            |lock| trace.borrow_mut().push(format!("leave:{lock}")),
            |words| {
                trace.borrow_mut().push(format!("create_job:{words}"));
                0x222
            },
            |pointer, length| {
                trace.borrow_mut().push(format!("zero:{pointer}:{length}"));
            },
        );
        assert_eq!(state.handle, 0x222);
        assert_eq!(state.limit, 64);
        assert_eq!(state.lock, Some(0x111));
        assert_eq!(
            *trace.borrow(),
            vec![
                "create_lock".to_string(),
                "release_old".to_string(),
                "enter:273".to_string(),
                "create_job:2048".to_string(),
                "zero:546:2048".to_string(),
                "zero:10556080:128".to_string(),
                "leave:273".to_string()
            ]
        );

        let mut empty = Sub566da0State {
            lock: Some(0x333),
            handle: 0,
            limit: 0,
        };
        let mut job_words = 0;
        sub_566da0_upgrade(
            &mut empty,
            5,
            || panic!("lock already exists"),
            || panic!("no old handle"),
            |_| {},
            |_| {},
            |words| {
                job_words = words;
                0
            },
            |_, _| panic!("failed job must not be cleared"),
        );
        assert_eq!(job_words, 5 << 5);
        assert_eq!(empty.limit, 5);
        assert_eq!(empty.handle, 0);
    }

    #[test]
    fn upgrade3_sub_55e7f0_early_return_is_style_check_result() {
        let mut state = 5;
        assert_eq!(
            sub_55e7f0_upgrade(
                &mut state,
                -1,
                0,
                0,
                || panic!("flag -1 must not read style"),
                |_, _| panic!(),
                || panic!(),
                |_, _| panic!(),
            ),
            10
        );
        assert_eq!(state, 0);

        let events = RefCell::new(Vec::<(String, i32)>::new());
        let result = sub_55e7f0_upgrade(
            &mut state,
            0,
            0x11,
            0x22,
            || 0x1234,
            |style, arg| {
                assert_eq!(style, 0x1234);
                assert_eq!(arg, 1);
                7
            },
            || panic!("probe must not run"),
            |tag, value| events.borrow_mut().push((tag.to_string(), value)),
        );
        assert_eq!(result, 7);
        assert_eq!(*events.borrow(), vec![("55E6C0".to_string(), 0)]);

        let checks = RefCell::new(Vec::new());
        let mut first_probe = true;
        let result = sub_55e7f0_upgrade(
            &mut state,
            0,
            0x11,
            0x22,
            || 0x1234,
            |style, arg| {
                checks.borrow_mut().push((style, arg));
                if checks.borrow().len() == 1 {
                    0
                } else {
                    3
                }
            },
            || {
                if first_probe {
                    first_probe = false;
                    1
                } else {
                    0
                }
            },
            |_, _| {},
        );
        assert_eq!(result, 10);
        assert_eq!(*checks.borrow(), vec![(0x1234, 1), (0x22, 0x11)]);
        let mut second_check = false;
        assert_eq!(
            sub_55e7f0_upgrade(
                &mut state,
                0,
                0x11,
                0x22,
                || 0x1234,
                |_, _| {
                    if second_check {
                        3
                    } else {
                        second_check = true;
                        0
                    }
                },
                || 1,
                |_, _| {},
            ),
            0
        );
    }

    #[test]
    fn upgrade3_sub_420470_recovers_register_bundle_and_void_return() {
        let mut state = Sub420470State {
            mode: 3,
            cross_a: 4,
            cross_b: 4,
            flag_5cea5c: 0,
            handle_5ceb90: 0,
            live_ecx: 0,
        };
        let calls = RefCell::new(Vec::new());
        sub_420470_upgrade(&mut state, |c| calls.borrow_mut().push(c), || 0, || 0);
        assert!(calls.borrow().is_empty());
        assert_eq!(state.mode, 3);

        state.cross_b = 5;
        sub_420470_upgrade(&mut state, |c| calls.borrow_mut().push(c), || 0, || 0);
        assert_eq!(*calls.borrow(), vec![Sub420470Call::CrossMismatch]);

        let mut state = Sub420470State {
            mode: 1,
            cross_a: 0,
            cross_b: 0,
            flag_5cea5c: 1,
            handle_5ceb90: 0x5555,
            live_ecx: 0x77,
        };
        let calls = RefCell::new(Vec::new());
        let mut pending = VecDeque::from([2, 1, 0]);
        sub_420470_upgrade(
            &mut state,
            |c| calls.borrow_mut().push(c),
            || pending.pop_front().unwrap_or(0),
            || 9,
        );
        assert_eq!(state.mode, 0);
        assert_eq!(
            *calls.borrow(),
            vec![
                Sub420470Call::FlagEvent,
                Sub420470Call::Start {
                    eax: 0x5555,
                    edx: 1000,
                    ebx: 0,
                    ecx: 0x77
                },
                Sub420470Call::Tick(0),
                Sub420470Call::Tick(0),
                Sub420470Call::Drain(0x5555),
                Sub420470Call::PollHook,
                Sub420470Call::Resolve(9, 0x77),
            ]
        );
    }

    #[test]
    fn upgrade3_sub_52acf0_inactive_returns_same_pointer_and_active_uses_fields() {
        let mut inactive = Sub52acf0State::default();
        let result = sub_52acf0_upgrade(
            &mut inactive,
            0x1234,
            |_| panic!(),
            |_, _, _| panic!(),
            |_| panic!(),
            |_| panic!(),
            |_| panic!(),
            |_| panic!(),
            |_| panic!(),
        );
        assert_eq!(result, 0x1234);

        let mut state = Sub52acf0State {
            active: 1,
            frame_count: 3,
            field20: 0x20,
            field2c: 0x2c,
        };
        let trace = RefCell::new(Vec::<String>::new());
        let result = sub_52acf0_upgrade(
            &mut state,
            0x9999,
            |s| {
                trace.borrow_mut().push("reset".to_string());
                assert_eq!(s.frame_count, 3);
                0x777
            },
            |_, _, _| panic!("dead loop must not log"),
            |_| panic!("dead loop must not remove"),
            |_| panic!("dead loop must not tick"),
            |value| trace.borrow_mut().push(format!("destroy:{value}")),
            |value| trace.borrow_mut().push(format!("release:{value}")),
            |s| {
                trace.borrow_mut().push("finish".to_string());
                assert_eq!(s.field20, 0x20);
                44
            },
        );
        assert_eq!(result, 44);
        assert_eq!(state.active, 0);
        assert_eq!(
            *trace.borrow(),
            vec![
                "reset".to_string(),
                "destroy:32".to_string(),
                "release:44".to_string(),
                "finish".to_string()
            ]
        );
    }

    #[test]
    fn upgrade3_sub_415fe0_recovered_roll_snapshot_and_event_args() {
        let object = Sub415fe0Object {
            pointer: 0x2222,
            field_29c: Sub415fe0Sub { field_1e8: 0xABCD },
        };
        let events = RefCell::new(Vec::<(String, Vec<i32>)>::new());
        let result = sub_415fe0_upgrade(
            10,
            object,
            0x99,
            0x11,
            0x22,
            |arg| {
                assert_eq!(arg, 1);
                true
            },
            |_, _| panic!("roll must not run when decide is true"),
            |arg| {
                assert_eq!(arg, 0x99);
                555
            },
            |tag, args| {
                events.borrow_mut().push((tag.to_string(), args.to_vec()));
            },
        );
        assert_eq!(result, 0x99);
        assert_eq!(
            *events.borrow(),
            vec![
                ("413420".to_string(), vec![87, 0x2222]),
                ("413F90".to_string(), vec![2, 555, 0x99]),
                ("413330".to_string(), vec![0, 2, 0x11, 0]),
                ("413DA0".to_string(), vec![0, 1]),
                ("413330".to_string(), vec![0, 0, 0x22, 0])
            ]
        );

        let events = RefCell::new(Vec::<(String, Vec<i32>)>::new());
        let result = sub_415fe0_upgrade(
            10,
            object,
            0x99,
            0x11,
            0x22,
            |_| false,
            |eax, edx| {
                assert_eq!((eax, edx), (0, 0));
                50
            },
            |_| 1,
            |tag, args| {
                events.borrow_mut().push((tag.to_string(), args.to_vec()));
            },
        );
        assert_eq!(result, 0x99);
        assert_eq!(
            events.borrow()[0],
            ("413A80".to_string(), vec![0, 2, 0, 135, 0xABCD])
        );

        let events = RefCell::new(Vec::<(String, Vec<i32>)>::new());
        assert_eq!(
            sub_415fe0_upgrade(
                11,
                object,
                0x99,
                0x11,
                0x22,
                |_| panic!(),
                |_, _| panic!(),
                |_| panic!(),
                |tag, args| {
                    events.borrow_mut().push((tag.to_string(), args.to_vec()));
                },
            ),
            0x99
        );
        assert!(events.borrow().is_empty());
    }

    #[test]
    fn upgrade3_sub_47c810_status_is_zero_or_one_only_and_mode3_wins() {
        let resets = RefCell::new(Vec::new());
        let flag = sub_47c810_upgrade(
            1,
            || 0,
            || 0x1234,
            |name| {
                assert_eq!(name, 0x1234);
                1
            },
            |eax, ecx| resets.borrow_mut().push((eax, ecx)),
            0x77,
        );
        assert!(!flag);
        assert_eq!(*resets.borrow(), vec![(0, 0x77)]);

        let mut status_calls = 0;
        let flag = sub_47c810_upgrade(
            1,
            || {
                status_calls += 1;
                1
            },
            || panic!("name lookup must not run"),
            |_| panic!("check must not run"),
            |_, _| panic!("reset must not run"),
            0,
        );
        assert!(flag);
        assert_eq!(status_calls, 1);
        assert!(!sub_47c810_upgrade(
            1,
            || 2,
            || panic!(),
            |_| panic!(),
            |_, _| panic!(),
            0
        ));
        assert!(sub_47c810_upgrade(
            3,
            || panic!(),
            || panic!(),
            |_| panic!(),
            |_, _| panic!(),
            0
        ));
        assert!(!sub_47c810_upgrade(
            2,
            || panic!(),
            || panic!(),
            |_| panic!(),
            |_, _| panic!(),
            0
        ));
    }

    #[test]
    fn upgrade3_sub_47c980_unsigned_compare_and_gate_argument() {
        let mut gate_args = Vec::new();
        let flag = sub_47c980_upgrade(
            2,
            |arg| {
                gate_args.push(arg);
                0
            },
            || panic!("status must not run when gate is closed"),
            |_, _| panic!(),
            || panic!(),
            0,
        );
        assert!(flag);
        assert_eq!(gate_args, vec![SUB_47C980_GATE_ARGUMENT]);

        let zero_calls = RefCell::new(Vec::new());
        assert!(!sub_47c980_upgrade(
            1,
            |_| 1,
            || 0,
            |eax, ecx| zero_calls.borrow_mut().push((eax, ecx)),
            || panic!(),
            0x88
        ));
        assert_eq!(*zero_calls.borrow(), vec![(1, 0x88)]);
        assert!(!sub_47c980_upgrade(
            1,
            |_| 1,
            || 1,
            |_, _| panic!(),
            || {},
            0
        ));
        assert!(sub_47c980_upgrade(
            1,
            |_| 1,
            || 2,
            |_, _| panic!(),
            || panic!(),
            0
        ));
        assert!(!sub_47c980_upgrade(
            1,
            |_| 1,
            || 3,
            |_, _| panic!(),
            || panic!(),
            0
        ));
        assert!(!sub_47c980_upgrade(
            1,
            |_| 1,
            || u32::MAX,
            |_, _| panic!(),
            || panic!(),
            0
        ));
        assert!(sub_47c980_upgrade(
            3,
            |_| 1,
            || panic!(),
            |_, _| panic!(),
            || panic!(),
            0
        ));
        assert!(!sub_47c980_upgrade(
            2,
            |_| 1,
            || panic!(),
            |_, _| panic!(),
            || panic!(),
            0
        ));
    }

    #[test]
    fn upgrade3_sub_516ad0_closing_connecting_dispatch_codes() {
        let resets = RefCell::new(Vec::<Sub516ad0Reset>::new());
        let dispatches = RefCell::new(Vec::<Sub516ad0Dispatch>::new());
        let mut pending = VecDeque::from([true, true, true]);
        let mut pumps = VecDeque::from([false, true]);
        let result = sub_516ad0_upgrade(
            |arg| {
                assert_eq!(arg, 5);
                pending.pop_front().unwrap_or(false)
            },
            |reset| resets.borrow_mut().push(reset),
            |dispatch| dispatches.borrow_mut().push(dispatch),
            || pumps.pop_front().unwrap_or(false),
            0,
            false,
        );
        assert_eq!(result, 0);
        assert_eq!(resets.borrow().len(), 1);
        assert_eq!(
            resets.borrow()[0],
            Sub516ad0Reset {
                eax: 1,
                text: "Closing old game connection.",
                ebx: 0
            }
        );
        assert_eq!(
            *dispatches.borrow(),
            vec![Sub516ad0Dispatch {
                eax: 0x17,
                edx: 0,
                ebx: 0
            }]
        );

        let resets = RefCell::new(Vec::<Sub516ad0Reset>::new());
        let dispatches = RefCell::new(Vec::<Sub516ad0Dispatch>::new());
        let result = sub_516ad0_upgrade(
            |_| false,
            |reset| resets.borrow_mut().push(reset),
            |dispatch| dispatches.borrow_mut().push(dispatch),
            || panic!("pump must not run when word_82650E is one"),
            0,
            true,
        );
        assert_eq!(result, 0);
        assert_eq!(
            resets.borrow()[0],
            Sub516ad0Reset {
                eax: 1,
                text: "Connecting to game server.",
                ebx: 0x0051_7A70
            }
        );
        assert_eq!(
            *dispatches.borrow(),
            vec![
                Sub516ad0Dispatch {
                    eax: 0x16,
                    edx: 0,
                    ebx: 0
                },
                Sub516ad0Dispatch {
                    eax: 0x17,
                    edx: 0,
                    ebx: 0
                }
            ]
        );

        let mut first = true;
        let result = sub_516ad0_upgrade(
            |_| {
                if first {
                    first = false;
                    false
                } else {
                    true
                }
            },
            |_| {},
            |_| {},
            || panic!(),
            0,
            false,
        );
        assert_eq!(result, 1);

        let result = sub_516ad0_upgrade(|_| false, |_| {}, |_| {}, || panic!(), 1, false);
        assert_eq!(result, 0);
    }

    #[test]
    fn upgrade3_sub_5047f8_lookup_strings_and_affinity_callback() {
        let trace = RefCell::new(Vec::<String>::new());
        let result = sub_5047f8_upgrade(
            |app, key, edx| {
                trace.borrow_mut().push(format!("lookup:{app}:{key}:{edx}"));
                if key == "SingleProcAffinity" {
                    1
                } else {
                    77
                }
            },
            |module, export| {
                trace.borrow_mut().push(format!("proc:{module}:{export}"));
                Some(0x5000_1000)
            },
            || {
                trace.borrow_mut().push("current_process".to_string());
                0xABCD
            },
            |callback, handle, value| {
                trace
                    .borrow_mut()
                    .push(format!("call:{callback:x}:{handle:x}:{value}"));
            },
        );
        assert_eq!(result, 77);
        assert_eq!(
            *trace.borrow(),
            vec![
                "lookup:NFS4:SingleProcAffinity:0".to_string(),
                "proc:KERNEL32.DLL:SetProcessAffinityMask".to_string(),
                "current_process".to_string(),
                "call:50001000:abcd:1".to_string(),
                "lookup:NFS4:NoMovies:0".to_string()
            ]
        );
        let skipped = sub_5047f8_upgrade(
            |_, key, _| {
                if key == "NoMovies" {
                    5
                } else {
                    0
                }
            },
            |_, _| panic!("export lookup must not run"),
            || panic!("process handle must not run"),
            |_, _, _| panic!("callback must not run"),
        );
        assert_eq!(skipped, 5);
    }

    #[test]
    fn upgrade3_sub_5239f0_state_two_dispatch_bundle() {
        let mut state = Sub5239f0State::default();
        let dispatches = RefCell::new(Vec::new());
        sub_5239f0_upgrade(
            &mut state,
            true,
            2,
            1,
            1,
            || 0x4444,
            |call| dispatches.borrow_mut().push(call),
        );
        assert_eq!(state.lock, Some(0x4444));
        assert_eq!(state.flag_85356c, 1);
        assert_eq!(state.word_853570, 0);
        assert_eq!(
            *dispatches.borrow(),
            vec![
                Sub5239f0Dispatch {
                    eax: 0x1A,
                    edx: 0x0085_356C,
                    ecx: 0,
                    ebx: 0
                },
                Sub5239f0Dispatch {
                    eax: 0x22,
                    edx: 0x0085_356C,
                    ecx: 2,
                    ebx: 0
                }
            ]
        );

        let mut state = Sub5239f0State {
            lock: Some(0x4444),
            flag_85356c: 5,
            word_853570: 9,
        };
        sub_5239f0_upgrade(
            &mut state,
            false,
            2,
            1,
            1,
            || panic!("lock already exists"),
            |_| panic!("no dispatch for other states"),
        );
        assert_eq!(state.flag_85356c, 5);
        assert_eq!(state.word_853570, 9);

        let mut state = Sub5239f0State::default();
        let dispatches = RefCell::new(Vec::new());
        sub_5239f0_upgrade(
            &mut state,
            true,
            7,
            0,
            0,
            || 1,
            |call| dispatches.borrow_mut().push(call),
        );
        assert_eq!(dispatches.borrow().len(), 2);
    }

    #[test]
    fn upgrade3_sub_516340_clears_globals_and_forwards_eax_arguments() {
        let mut state = Sub516340State {
            dword_7c4d3c: 1,
            word_82650c: 2,
            dword_852ee0: 3,
            dword_8535ac: 4,
        };
        let pending_args = RefCell::new(Vec::new());
        let mut answers = VecDeque::from([true, true, true, false]);
        let kicks = RefCell::new(Vec::new());
        let sleeps = RefCell::new(Vec::new());
        let logs = RefCell::new(Vec::new());
        let finalizes = RefCell::new(Vec::new());
        let result = sub_516340_upgrade(
            &mut state,
            |arg| {
                pending_args.borrow_mut().push(arg);
                answers.pop_front().unwrap_or(false)
            },
            |eax, edx, ebx| kicks.borrow_mut().push((eax, edx, ebx)),
            |ms| sleeps.borrow_mut().push(ms),
            "UK",
            |text| logs.borrow_mut().push(text.to_string()),
            |arg| finalizes.borrow_mut().push(arg),
        );
        assert_eq!(result, 3);
        assert_eq!(state, Sub516340State::default());
        assert_eq!(*pending_args.borrow(), vec![5, 4, 4, 4]);
        assert_eq!(*kicks.borrow(), vec![(0x17, 0, 0), (0x0F, 0, 0)]);
        assert_eq!(*sleeps.borrow(), vec![100]);
        assert_eq!(*logs.borrow(), vec!["Leaving -> \"UK\"".to_string()]);
        assert_eq!(*finalizes.borrow(), vec![1]);
    }

    #[test]
    fn upgrade3_sub_465f20_indices_and_ferrari_comparison() {
        let labels = RefCell::new(Vec::<(i32, String)>::new());
        let outcome = sub_465f20_upgrade(
            0,
            12.5,
            |index, text| {
                labels.borrow_mut().push((index, text.to_string()));
                if index == SUB_465F20_SUMMARY_INDEX {
                    "Money".to_string()
                } else {
                    "Buy".to_string()
                }
            },
            |value| {
                assert_eq!(value, 12.5);
                "12".to_string()
            },
            || panic!("alternate must not run outside mode 2"),
        );
        assert_eq!(outcome.summary, "Money: 12");
        assert_eq!(outcome.selection, "Buy");
        assert_eq!(outcome.selected_index, SUB_465F20_SELECTION_BASE);
        assert!(!outcome.matched);
        assert_eq!(outcome.summary_len, 9);
        assert_eq!(outcome.selection_len, 3);
        assert_eq!(
            *labels.borrow(),
            vec![
                (SUB_465F20_SUMMARY_INDEX, "12".to_string()),
                (SUB_465F20_SELECTION_BASE, String::new())
            ]
        );

        let outcome = sub_465f20_upgrade(
            2,
            1.0,
            |index, _| format!("label{index}"),
            |_| "1".to_string(),
            || "FERRARI".to_string(),
        );
        assert!(outcome.matched);
        assert_eq!(outcome.selected_index, SUB_465F20_FERRARI_INDEX);
        assert_eq!(outcome.selection, "label45");

        let outcome = sub_465f20_upgrade(
            2,
            1.0,
            |index, _| format!("label{index}"),
            |_| "1".to_string(),
            || "mclaren".to_string(),
        );
        assert!(!outcome.matched);
        assert_eq!(outcome.selected_index, SUB_465F20_SELECTION_BASE + 2);
    }

    #[test]
    fn upgrade3_sub_475370_same_buffer_flows_from_resolve_to_fill_to_build() {
        let result = sub_475370_upgrade(
            0x31C,
            0x99,
            |plus_796, buffer| {
                assert_eq!(plus_796, 0x31C);
                buffer[0] = b'i';
                buffer[1] = b'd';
                0x55
            },
            |id, buffer| {
                assert_eq!(id, 0x55);
                assert_eq!(&buffer[..2], b"id");
                buffer[2] = b'f';
                buffer[3] = b'i';
                buffer[4] = b'l';
                buffer[5] = b'l';
            },
            |buffer, a2| {
                assert_eq!(a2, 0x99);
                assert_eq!(&buffer[..6], b"idfill");
            },
        );
        assert_eq!(result, 0);
    }

    #[test]
    fn upgrade3_sub_472620_clears_buffer_and_uses_prefix_index_0c() {
        let mut out = "junk".to_string();
        let result = sub_472620_upgrade(
            1,
            &mut out,
            |_| false,
            |_| panic!(),
            |_, _| panic!(),
            |_| panic!(),
        );
        assert_eq!(result, -1);
        assert!(out.is_empty());

        let mut out = "junk".to_string();
        let result = sub_472620_upgrade(
            5,
            &mut out,
            |a1| {
                assert_eq!(a1, 5);
                true
            },
            |a1| {
                assert_eq!(a1, 5);
                true
            },
            |a1, text| {
                assert_eq!(a1, 5);
                *text = "art".to_string();
            },
            |_| panic!(),
        );
        assert_eq!(result, 0);
        assert_eq!(out, "art");

        let mut out = "junk".to_string();
        let result = sub_472620_upgrade(
            5,
            &mut out,
            |_| true,
            |_| false,
            |_, _| panic!(),
            |index| {
                assert_eq!(index, SUB_472620_PREFIX_INDEX);
                "foo".to_string()
            },
        );
        assert_eq!(result, 0);
        assert_eq!(out, "fooArt");
    }

    #[test]
    fn upgrade3_sub_4522c0_writes_old_next_id_and_reports_items() {
        let mut out_id = 0;
        let mut next_id = 7;
        let handled = RefCell::new(Vec::new());
        let mut cursors = VecDeque::from([(1, 0x1234), (0, 0x5678)]);
        let result = sub_4522c0_upgrade(
            0x22,
            &mut out_id,
            &mut next_id,
            |a2| {
                assert_eq!(a2, 0x22);
                true
            },
            || true,
            |ptr| {
                assert_eq!(*ptr, 7);
                true
            },
            |cursor| {
                if let Some((flag, value)) = cursors.pop_front() {
                    cursor.field_74 = flag;
                    cursor.field_a0 = value;
                    true
                } else {
                    false
                }
            },
            |id, value| handled.borrow_mut().push((id, value)),
        );
        assert_eq!(result, 1);
        assert_eq!(out_id, 7);
        assert_eq!(next_id, 8);
        assert_eq!(*handled.borrow(), vec![(7, 0x1234)]);

        let mut out_id = 0;
        let mut next_id = 7;
        assert_eq!(
            sub_4522c0_upgrade(
                0,
                &mut out_id,
                &mut next_id,
                |_| false,
                || panic!(),
                |_| panic!(),
                |_| panic!(),
                |_, _| panic!(),
            ),
            0
        );
        assert_eq!((out_id, next_id), (0, 7));

        let mut out_id = 0;
        let mut next_id = 7;
        assert_eq!(
            sub_4522c0_upgrade(
                0,
                &mut out_id,
                &mut next_id,
                |_| true,
                || false,
                |_| panic!(),
                |_| panic!(),
                |_, _| panic!(),
            ),
            0
        );
        assert_eq!((out_id, next_id), (7, 8));
    }

    #[test]
    fn upgrade3_sub_41e4e0_stride_row_and_delta_dot() {
        let mut table = vec![0u8; SUB_41E4E0_ROW_STRIDE * 2];
        let first = [1.0f32, 2.0, 3.0];
        let second = [0.5f32, -1.0, 2.0];
        let base = SUB_41E4E0_ROW_STRIDE;
        for (i, value) in first.iter().enumerate() {
            table[base + i * 4..base + i * 4 + 4].copy_from_slice(&value.to_le_bytes());
        }
        for (i, value) in second.iter().enumerate() {
            let at = base + SUB_41E4E0_SECOND_VECTOR_OFFSET + i * 4;
            table[at..at + 4].copy_from_slice(&value.to_le_bytes());
        }
        let row = sub_41e4e0_row_at(&table, 1).unwrap();
        assert_eq!(row.first, first);
        assert_eq!(row.second, second);
        assert_eq!(sub_41e4e0_row_at(&table, 0).unwrap().first, [0.0; 3]);
        assert!(sub_41e4e0_row_at(&table, 2).is_none());

        let recorded = RefCell::new(None);
        let result = sub_41e4e0_upgrade(7, [10.0, 20.0, 30.0], &row, |index, value| {
            *recorded.borrow_mut() = Some((index, value));
            99
        });
        assert_eq!(result, 99);
        let (index, value) = recorded.into_inner().unwrap();
        assert_eq!(index, 7);
        assert!((value - 40.5).abs() < 1e-4, "{value}");
    }

    #[test]
    fn upgrade3_sub_556160_walks_eight_four_byte_slots() {
        let stop = Cell::new(0);
        let trace = RefCell::new(Vec::<String>::new());
        let table = [0x111u32, 0x222, 0, 0x444, 0x555];
        let result = sub_556160_upgrade(
            &stop,
            0x9999,
            &table,
            || {
                trace.borrow_mut().push("open".to_string());
                0xAAAA
            },
            |handle| {
                trace.borrow_mut().push(format!("tick:{handle}"));
            },
            |lock| trace.borrow_mut().push(format!("enter:{lock}")),
            |lock| {
                trace.borrow_mut().push(format!("leave:{lock}"));
                stop.set(1);
            },
            |address| {
                trace.borrow_mut().push(format!("invoke:{address}"));
            },
            |handle| {
                trace.borrow_mut().push(format!("delay:{handle}"));
            },
        );
        assert_eq!(result, 0);
        assert_eq!(
            *trace.borrow(),
            vec![
                "open".to_string(),
                "tick:43690".to_string(),
                "enter:39321".to_string(),
                "invoke:273".to_string(),
                "invoke:546".to_string(),
                "leave:39321".to_string(),
                "delay:43690".to_string()
            ]
        );

        let stop = Cell::new(0);
        let invoked = RefCell::new(Vec::new());
        let eight = [1u32, 2, 3, 4, 5, 6, 7, 8, 9, 10];
        let result = sub_556160_upgrade(
            &stop,
            1,
            &eight,
            || 1,
            |_| {},
            |_| {},
            |_| {
                if invoked.borrow().len() == SUB_556160_SLOT_COUNT {
                    stop.set(1);
                }
            },
            |address| invoked.borrow_mut().push(address),
            |_| {},
        );
        assert_eq!(result, 0);
        assert_eq!(*invoked.borrow(), vec![1, 2, 3, 4, 5, 6, 7, 8]);

        let stop = Cell::new(0);
        let result = sub_556160_upgrade(
            &stop,
            1,
            &[0u32, 0x99],
            || 1,
            |_| stop.set(1),
            |_| {},
            |_| {},
            |_| panic!("zero first slot must stop the scan"),
            |_| {},
        );
        assert_eq!(result, 0);
    }
}
