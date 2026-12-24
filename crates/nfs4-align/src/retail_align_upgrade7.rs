//! Complete retail models for partial ledger rows upgraded in
//! `build/recon/ledger_upgrades/p2-upgrade7.md`.
//!
//! Each item replaces an existing `partial` row of
//! `docs/FUNCTION_ALIGNMENT.md`.  The bodies were re-read from
//! `re/decompiled/all/*.c` and from the instruction stream of
//! `re/ida/bin/nfs4.exe` (image base `0x400000`).  The new tests pin the
//! recovered live-register arguments, real EAX return values, external
//! callback contracts and state-machine edges that the earlier helpers left
//! unresolved.

#![allow(dead_code)]

#[inline]
fn retail_abs_i32(value: i32) -> i32 {
    if value <= 0 {
        value.wrapping_neg()
    } else {
        value
    }
}

// ---------------------------------------------------------------------------
// 0x00417A10 - racer tick: every tail helper only receives EAX = racer.
// ---------------------------------------------------------------------------

/// Fields read and written by `sub_417A10`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub417a10UpgradeState {
    pub field_1992: i32,
    pub field_1912: i32,
    pub flags_1919: u8,
    pub field_1136: i32,
    pub raw_2042: i32,
}

/// Complete port of `sub_417A10` (`0x00417A10`).
///
/// The instruction stream sets EAX to the racer for every helper and never
/// writes any register argument for the five calls that Hex-Rays showed as
/// `sub_xxx(a1, vN)`.  The callbacks therefore receive only `(address,
/// racer)`; there are no extra live-register arguments.  The early reset
/// path returns `sub_417100`'s EAX, the `|raw >> 16| > 60` reset result is
/// discarded, and the last tail call supplies the return value.
pub fn sub_417a10_upgrade<Reset, Call>(
    state: &mut Sub417a10UpgradeState,
    mut reset: Reset,
    mut call: Call,
) -> i32
where
    Reset: FnMut(&mut Sub417a10UpgradeState) -> i32,
    Call: FnMut(u32, &mut Sub417a10UpgradeState) -> i32,
{
    if state.field_1992 != state.field_1912 {
        if state.flags_1919 & 8 != 0 && state.field_1136 == 0 {
            return reset(state);
        }
        state.field_1992 = state.field_1912;
    }
    let magnitude = retail_abs_i32(state.raw_2042 >> 16);
    if magnitude > 60 {
        let _ = reset(state);
    }
    const TAIL: [u32; 9] = [
        0x0041_AFD0,
        0x0041_68E0,
        0x0041_1FE0,
        0x0041_1E20,
        0x0041_1B30,
        0x0041_B020,
        0x0041_1890,
        0x0041_2150,
        0x0041_BB10,
    ];
    let mut eax = 0;
    for address in TAIL {
        eax = call(address, state);
    }
    eax
}

// ---------------------------------------------------------------------------
// 0x00452380 - lookup wrapper with a three-dword output scratch buffer.
// ---------------------------------------------------------------------------

/// Complete port of `sub_452380` (`0x00452380`).
///
/// `sub_4510C0` is called with EAX=&key, EDX=&value, ECX=&scratch[0] and
/// EBX=0.  On zero it copies the (possibly rewritten) key/value into
/// scratch[0..2] and calls `sub_451300` with EAX=&scratch and the ECX/EDX
/// left by the lookup.  The old port dropped the scratch buffer and both
/// live register arguments.
pub fn sub_452380_upgrade<Lookup, Append>(
    key: i32,
    value: i32,
    mut lookup: Lookup,
    mut append: Append,
) -> i32
where
    Lookup: FnMut(&mut i32, &mut i32, &mut [i32; 3]) -> (i32, i32, i32),
    Append: FnMut(&mut [i32; 3], i32, i32) -> i32,
{
    let mut key = key;
    let mut value = value;
    let mut scratch = [0i32; 3];
    let (found, ecx_after, edx_after) = lookup(&mut key, &mut value, &mut scratch);
    if found != 0 {
        return 1;
    }
    scratch[0] = key;
    scratch[1] = value;
    append(&mut scratch, ecx_after, edx_after)
}

// ---------------------------------------------------------------------------
// 0x004514A0 - parse wrapper with the 2220-dword scratch and stage-2 ECX.
// ---------------------------------------------------------------------------

/// Complete port of `sub_4514A0` (`0x004514A0`).
///
/// `sub_451060` receives EAX=&a1, EDX=&a2, ECX=&scratch[0] and EBX=0.  After
/// success `sub_4523D0` receives EAX=&scratch; its EAX is ignored but its ECX
/// remains live for `sub_451380(3, &a1, scratch, &a2)`.  The earlier model
/// passed neither the scratch buffer to stage 2 nor the recovered ECX to the
/// tail call.
pub fn sub_4514a0_upgrade<Parse, Stage2, Tail>(
    a1: i32,
    a2: i32,
    mut parse: Parse,
    mut stage2: Stage2,
    mut tail: Tail,
) -> i32
where
    Parse: FnMut(&mut i32, &mut i32, &mut [i32; 2220]) -> i32,
    Stage2: FnMut(&mut [i32; 2220]) -> i32,
    Tail: FnMut(i32, i32, i32, i32) -> i32,
{
    if a2 < 1 {
        return 0;
    }
    let mut first = a1;
    let mut second = a2;
    let mut scratch = [0i32; 2220];
    if parse(&mut first, &mut second, &mut scratch) == 0 {
        return 0;
    }
    let ecx_after_stage2 = stage2(&mut scratch);
    tail(3, first, second, ecx_after_stage2)
}

// ---------------------------------------------------------------------------
// 0x00534620 / 0x005346E0 - name lookup returning the full add result.
// ---------------------------------------------------------------------------

/// Complete port of `sub_534620` (`0x00534620`).
///
/// On a miss `sub_54CFA0` gets `(global_729290, name)`.  Only a non-zero
/// resolved handle reaches `sub_535060(resolved, 0)`.  The copy helper runs
/// when the low 16 bits of that result are non-zero, while the function
/// returns the full 32-bit result (so 0x0001_0000 is a successful add with
/// no copy, not zero).
#[allow(clippy::too_many_arguments)]
pub fn sub_534620_upgrade<Miss, Resolve, Add, CopyName>(
    items: &[String],
    name: &str,
    global_729290: i32,
    mut on_miss: Miss,
    mut resolve: Resolve,
    mut add: Add,
    mut copy_name: CopyName,
) -> i32
where
    Miss: FnMut(),
    Resolve: FnMut(i32, &str) -> i32,
    Add: FnMut(i32) -> i32,
    CopyName: FnMut(i16, &str, u32),
{
    for (index, item) in items.iter().enumerate() {
        if item.as_str() == name {
            return index as i32;
        }
    }
    on_miss();
    let resolved = resolve(global_729290, name);
    if resolved == 0 {
        return 0;
    }
    let add_result = add(resolved);
    if add_result as u16 != 0 {
        copy_name(add_result as i16, name, 4);
    }
    add_result
}

/// Complete port of `sub_5346E0` (`0x005346E0`).
///
/// The `out` pointer is written with `sub_54CFA0`'s result before
/// `sub_535060` runs and is *not* replaced by that result.  The copy hook is
/// conditioned on the add result's low word, and the full add result is
/// returned.
#[allow(clippy::too_many_arguments)]
pub fn sub_5346e0_upgrade<Miss, Resolve, Add, CopyName>(
    items: &[String],
    name: &str,
    out: Option<&mut i32>,
    global_729290: i32,
    mut on_miss: Miss,
    mut resolve: Resolve,
    mut add: Add,
    mut copy_name: CopyName,
) -> i32
where
    Miss: FnMut(),
    Resolve: FnMut(i32, &str) -> i32,
    Add: FnMut(i32) -> i32,
    CopyName: FnMut(i16, &str, u32),
{
    let Some(slot) = out else {
        return -1;
    };
    for (index, item) in items.iter().enumerate() {
        if item.as_str() == name {
            *slot = resolve(global_729290, name);
            return index as i32;
        }
    }
    on_miss();
    let resolved = resolve(global_729290, name);
    *slot = resolved;
    let add_result = add(resolved);
    if add_result as u16 != 0 {
        copy_name(add_result as i16, name, 4);
    }
    add_result
}

// ---------------------------------------------------------------------------
// 0x0052FE80 - text-file loader and the real source tag used on failure.
// ---------------------------------------------------------------------------

/// Complete port of `sub_52FE80` (`0x0052FE80`).
///
/// `sub_52FE50` is called with the entry ECX (`this_ecx`).  The name comes
/// from the global table entry `index`; the prefix is the result of
/// `sub_4FC9D0(9)`; `sub_548540` gets EAX=&path and EDX=0.  On a zero handle
/// `sub_4010E0("AMF=%d %s(%d) ", 7, source, 52)` receives the final component
/// of the *source-file literal* (`\nfs4\frontend\Textsys.c` -> `Textsys.c`),
/// not the final component of the constructed text path.
pub fn sub_52fe80_upgrade<Pre, Prefix, Load, Error>(
    index: usize,
    this_ecx: i32,
    names: &[String],
    source_file: &str,
    mut pre: Pre,
    mut prefix: Prefix,
    mut load: Load,
    mut error: Error,
) -> i32
where
    Pre: FnMut(i32),
    Prefix: FnMut() -> String,
    Load: FnMut(i32, &str) -> i32,
    Error: FnMut(i32, &str, i32),
{
    pre(this_ecx);
    let name = names.get(index).map(String::as_str).unwrap_or("");
    let path = format!("{}text.{}", prefix(), name);
    let handle = load(0, &path);
    if handle == 0 {
        let source = source_file.rsplit('\\').next().unwrap_or(source_file);
        error(7, source, 52);
    }
    handle
}

// ---------------------------------------------------------------------------
// 0x00546540 - one-time thread-id / duplicate-handle initialisation.
// ---------------------------------------------------------------------------

/// Globals touched by `sub_546540`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub546540UpgradeState {
    pub flag_9e6ca8: i32,
    pub tid_9e6ca4: u32,
    pub hthread_9e6ca0: i32,
    pub critical_5c3a24: i32,
}

/// Complete port of `sub_546540` (`0x00546540`).
///
/// The `DuplicateHandle` call is reconstructed with its full seven pieces:
/// source process from the first `GetCurrentProcess`, source handle from
/// `GetCurrentThread`, destination process from the second
/// `GetCurrentProcess`, `&hThread`, access 0, inherit false and options 2.
/// The initialisation flag is set before `sub_555490(this)` runs, and a
/// second call performs no work.
#[allow(clippy::too_many_arguments)]
pub fn sub_546540_upgrade<GetTid, GetProcess, GetThread, Duplicate, AllocateSection>(
    state: &mut Sub546540UpgradeState,
    this_ecx: u32,
    mut get_tid: GetTid,
    mut get_process: GetProcess,
    mut get_thread: GetThread,
    mut duplicate: Duplicate,
    mut allocate_section: AllocateSection,
) where
    GetTid: FnMut() -> u32,
    GetProcess: FnMut() -> u32,
    GetThread: FnMut() -> u32,
    Duplicate: FnMut(u32, u32, u32, &mut i32, u32, bool, u32) -> i32,
    AllocateSection: FnMut(u32) -> i32,
{
    if state.flag_9e6ca8 != 0 {
        return;
    }
    state.tid_9e6ca4 = get_tid();
    let source_process = get_process();
    let source_thread = get_thread();
    let target_process = get_process();
    let mut target_handle = state.hthread_9e6ca0;
    let _ = duplicate(
        source_process,
        source_thread,
        target_process,
        &mut target_handle,
        0,
        false,
        2,
    );
    state.hthread_9e6ca0 = target_handle;
    state.flag_9e6ca8 = 1;
    state.critical_5c3a24 = allocate_section(this_ecx);
}

// ---------------------------------------------------------------------------
// 0x0054F100 - restore display parameters, then walk the window chain in EDX.
// ---------------------------------------------------------------------------

/// Complete port of `sub_54F100` (`0x0054F100`).
///
/// `sub_54A790` returns the next HWND in EDX; the loop is therefore
/// `do { sub_546790(current); result = sub_54A790(current); } while (current
/// != hWnd)`, starting with `current = 0`.  The earlier model only performed
/// one iteration.  With no HWND the entry EAX is preserved unless the final
/// counter transition calls `UnregisterClassA`.
#[allow(clippy::too_many_arguments)]
pub fn sub_54f100_upgrade<Spi, Dc20, EachWindow, NextWindow, Unregister>(
    hwnd: i32,
    ui_param: u32,
    a_5c432c: u32,
    window_count: &mut i32,
    eax_in: i32,
    mut spi: Spi,
    mut dc20: Dc20,
    mut each_window: EachWindow,
    mut next_window: NextWindow,
    mut unregister: Unregister,
) -> i32
where
    Spi: FnMut(u32, u32),
    Dc20: FnMut(i32, i32, i32, i32) -> i32,
    EachWindow: FnMut(i32),
    NextWindow: FnMut(i32) -> (i32, i32),
    Unregister: FnMut() -> i32,
{
    let mut result = eax_in;
    if hwnd != 0 {
        if ui_param != 0 {
            spi(0x11, ui_param);
        }
        if a_5c432c != 0 {
            spi(0x56, a_5c432c);
        }
        result = dc20(0x466, 0, 0, 0);
        let mut current = 0i32;
        loop {
            each_window(current);
            let (next, next_result) = next_window(current);
            current = next;
            result = next_result;
            if current == hwnd {
                break;
            }
        }
    }
    let old_count = *window_count;
    if old_count != 0 {
        *window_count = old_count - 1;
        if old_count == 1 {
            return unregister();
        }
    }
    result
}

// ---------------------------------------------------------------------------
// 0x005465A0 - CreateThread parameter block, critical section and thread id.
// ---------------------------------------------------------------------------

/// The five dwords written into the caller's thread record by `sub_5465A0`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub5465a0UpgradeRecord {
    pub slots: [u32; 5],
}

/// Complete port of `sub_5465A0` (`0x005465A0`).
///
/// The critical section is entered before the lazy `sub_546540` call and left
/// on both exits.  `CreateThread` receives stack size `a2`, start address
/// `0x005464F0`, the four-dword parameter block `[0, &record, a1, 0]`,
/// creation flags 4 and the thread-id out pointer.  On failure only the lock
/// is released and 0 is returned; on success the record is
/// `[handle, a2, a3, 0, thread_id]`, `sub_5468E0(record, a2)` and
/// `ResumeThread(handle)` run, and `SleepEx(1, true)` is pumped while the
/// start routine is still alive.
#[allow(clippy::too_many_arguments)]
pub fn sub_5465a0_upgrade<
    EnterCs,
    InitThread,
    CreateThread,
    LeaveCs,
    SetupThread,
    Resume,
    StillAlive,
    SleepEx,
>(
    init_flag: &mut i32,
    a1: u32,
    a2: u32,
    a3: i32,
    record: &mut Sub5465a0UpgradeRecord,
    mut enter_cs: EnterCs,
    mut init_thread: InitThread,
    mut create_thread: CreateThread,
    mut leave_cs: LeaveCs,
    mut setup_thread: SetupThread,
    mut resume: Resume,
    mut still_alive: StillAlive,
    mut sleep_ex: SleepEx,
) -> u32
where
    EnterCs: FnMut(),
    InitThread: FnMut(),
    CreateThread: FnMut(u32, u32, [u32; 4], u32, &mut u32) -> u32,
    LeaveCs: FnMut(),
    SetupThread: FnMut(&mut Sub5465a0UpgradeRecord, u32),
    Resume: FnMut(u32),
    StillAlive: FnMut(u32) -> bool,
    SleepEx: FnMut(u32, bool),
{
    enter_cs();
    if *init_flag == 0 {
        init_thread();
        *init_flag = 1;
    }
    let record_ptr = record as *mut Sub5465a0UpgradeRecord as u32;
    let parameter = [0u32, record_ptr, a1, 0];
    let mut thread_id = 0u32;
    let handle = create_thread(a2, 0x0054_64F0, parameter, 4, &mut thread_id);
    if handle == 0 {
        leave_cs();
        return 0;
    }
    record.slots = [handle, a2, a3 as u32, 0, thread_id];
    setup_thread(record, a2);
    resume(handle);
    while still_alive(handle) {
        sleep_ex(1, true);
    }
    leave_cs();
    record.slots[0]
}

// ---------------------------------------------------------------------------
// 0x0046EA10 - selector dispatch and its real EAX return values.
// ---------------------------------------------------------------------------

/// State consumed by `sub_46EA10`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub46ea10UpgradeState {
    pub count: i32,
    pub slots: [u32; 16],
    pub flags: [u32; 16],
    pub table: Vec<i32>,
}

impl Sub46ea10UpgradeState {
    fn with_table() -> Self {
        Self {
            table: vec![0; 34 * 30],
            ..Self::default()
        }
    }
}

/// Complete port of `sub_46EA10` (`0x0046EA10`).
///
/// The exit EAX is path-dependent: selectors 16/19 ignore their recursive
/// results and return the final loop index (`count` when positive, otherwise
/// 0); a non-zero slot whose flag lacks bit 3 returns `17 * selector`; a
/// non-zero slot with bit 3 invokes the virtual method with object=slot and
/// argument 2, clears 30 table entries at stride 34 dwords, and returns 29.
/// Selectors outside the switch return the selector itself.
pub fn sub_46ea10_upgrade<Invoke>(
    state: &mut Sub46ea10UpgradeState,
    selector: u32,
    invoke: &mut Invoke,
) -> u32
where
    Invoke: FnMut(usize, u32, u32) -> u32,
{
    let signed = selector as i32;
    if selector == 16 || selector == 19 {
        let mut i = 0u32;
        loop {
            if i as i32 >= state.count {
                return i;
            }
            let _ = sub_46ea10_upgrade(state, i, invoke);
            i = i.wrapping_add(1);
        }
    }
    if signed < 16 {
        if signed < 0 {
            return selector;
        }
        let slot = state.slots[signed as usize];
        if slot == 0 {
            return selector;
        }
        if state.flags[signed as usize] & 8 != 0 {
            let _ = invoke(signed as usize, slot, 2);
            for j in 0..30 {
                state.table[34 * j] = 0;
            }
            return 29;
        }
        return selector.wrapping_mul(17);
    }
    selector
}

// ---------------------------------------------------------------------------
// 0x00421440 - CD audio start with the real sub_530080 ids and 481A00 bundle.
// ---------------------------------------------------------------------------

/// Globals written by `sub_421440`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub421440UpgradeState {
    pub flag_5cea5c: i32,
    pub flag_5cea60: i32,
    pub qword_low: i32,
    pub qword_high: i32,
    pub dword_5ceba0: i32,
    pub dword_5ceba4: i32,
}

/// Complete port of `sub_421440` (`0x00421440`).
///
/// `sub_530080` is called with ids `0xAB, 0xDE, 0xDF, 0x32E, 0x2FD` (the old
/// port passed no ids).  `sub_481E40` receives EAX=1, EDX=&initial_handle,
/// EBX=1000 and stack 0.  The 15-iteration loop calls `sub_5113E0(1)` in
/// multiplayer and `sub_492760()` otherwise.  The final `sub_481A00` bundle is
/// EAX=2, EBX=2, EDX=&qword_5CEB98, ECX=&dword_5CEBA0 and stack
/// `[0, 0, 0, sub_421130]`.
#[allow(clippy::too_many_arguments)]
pub fn sub_421440_upgrade<Init, GetHandle, Begin, StepA, StepB, Door, Notify, Finish>(
    state: &mut Sub421440UpgradeState,
    mode_729284: i32,
    mut init: Init,
    mut get_handle: GetHandle,
    mut begin: Begin,
    mut step_a: StepA,
    mut step_b: StepB,
    mut door: Door,
    mut notify: Notify,
    mut finish: Finish,
) -> i32
where
    Init: FnMut(),
    GetHandle: FnMut(i32) -> i32,
    Begin: FnMut(i32, i32, i32, i32),
    StepA: FnMut(i32),
    StepB: FnMut(),
    Door: FnMut() -> i32,
    Notify: FnMut(i32, i32),
    Finish: FnMut(&mut i32, &mut i32, i32, i32, [u32; 4]) -> i32,
{
    if state.flag_5cea5c == 0 {
        init();
    }
    state.flag_5cea60 = 1;
    let initial = get_handle(0xAB);
    begin(1, initial, 1000, 0);
    if mode_729284 != 0 {
        for _ in 0..15 {
            step_a(1);
        }
    } else {
        for _ in 0..15 {
            step_b();
        }
    }
    let door_result = door();
    notify(door_result, initial);
    state.qword_low = get_handle(0xDE);
    state.qword_high = get_handle(0xDF);
    state.dword_5ceba0 = get_handle(0x32E);
    state.dword_5ceba4 = get_handle(0x2FD);
    finish(
        &mut state.qword_low,
        &mut state.dword_5ceba0,
        2,
        2,
        [0, 0, 0, 0x0042_1130],
    )
}

// ---------------------------------------------------------------------------
// 0x00452C20 - two-phase record scan with the real 27/43-word buffers.
// ---------------------------------------------------------------------------

/// Complete port of `sub_452C20` (`0x00452C20`).
///
/// `sub_451120` gets EAX=&a2, EDX=0, ECX=&items[27]; `sub_451090` gets
/// EAX=&a1, EDX=&a2, ECX=&counts[43], EBX=0.  Each `sub_451150` reads
/// `items[i+13]` into an 84-dword scratch buffer; `counts[i+2] == -1` is an
/// error, a classify-true record must have count 0, otherwise the maximum
/// non-negative count is returned.
pub fn sub_452c20_upgrade<LoadItems, LoadCounts, Decode, Classify>(
    a1: i32,
    a2: i32,
    mut load_items: LoadItems,
    mut load_counts: LoadCounts,
    mut decode: Decode,
    mut classify: Classify,
) -> i32
where
    LoadItems: FnMut(&mut i32, &mut [i32; 27]) -> i32,
    LoadCounts: FnMut(&mut i32, &mut i32, &mut [i32; 43]) -> i32,
    Decode: FnMut(i32, &mut [i32; 84]) -> i32,
    Classify: FnMut(i32) -> bool,
{
    let mut first = a1;
    let mut second = a2;
    let mut items = [0i32; 27];
    let mut counts = [0i32; 43];
    if load_items(&mut second, &mut items) == 0 {
        return -1;
    }
    if load_counts(&mut first, &mut second, &mut counts) == 0 {
        return -1;
    }
    let count = items[12];
    let mut maximum = 0i32;
    if count > 0 {
        for i in 0..count as usize {
            let mut decoded = [0i32; 84];
            let _ = decode(items[i + 13], &mut decoded);
            let c = counts[i + 2];
            if c == -1 {
                return -1;
            }
            if classify(decoded[0]) {
                if c != 0 {
                    return -1;
                }
            } else if c > maximum {
                maximum = c;
            }
        }
    }
    maximum
}

// ---------------------------------------------------------------------------
// 0x00451380 - selection removal always inspects the base entry pointer.
// ---------------------------------------------------------------------------

/// Complete port of `sub_451380` (`0x00451380`).
///
/// The loop walks the presence predicate `sub_4536F0(kind, i)` but the entry
/// pointer (`off_5B07A0[kind]`) is never advanced: every iteration tests the
/// base two-dword entry.  After a match the first dword is zeroed,
/// `sub_453660(kind, i)` runs, kind 1 calls `sub_4500D0`, and a zero commit
/// result returns 0 immediately.  A non-zero commit continues the presence
/// scan and finally returns 1.
#[allow(clippy::too_many_arguments)]
pub fn sub_451380_upgrade<Present, Commit, ReleaseCtx, Fallback>(
    kind: usize,
    first_key: Option<u32>,
    second_key: Option<u32>,
    single_field_kind: bool,
    entry: &mut [u32; 2],
    mut present: Present,
    mut commit: Commit,
    mut release_ctx: ReleaseCtx,
    mut fallback: Fallback,
) -> i32
where
    Present: FnMut(usize, usize) -> bool,
    Commit: FnMut(usize, usize) -> i32,
    ReleaseCtx: FnMut(),
    Fallback: FnMut(usize) -> i32,
{
    if first_key.is_none() && second_key.is_none() {
        if kind == 1 {
            release_ctx();
        }
        return fallback(kind);
    }
    if single_field_kind && second_key.is_some() {
        return 0;
    }
    let mut i = 1usize;
    while present(kind, i) {
        if entry[0] != 0 {
            let first_matches = match first_key {
                Some(key) => entry[0] == key,
                None => true,
            };
            let second_matches = match second_key {
                Some(key) => entry[1] == key,
                None => true,
            };
            if first_matches && second_matches {
                entry[0] = 0;
                let commit_result = commit(kind, i);
                if kind == 1 {
                    release_ctx();
                }
                if commit_result == 0 {
                    return 0;
                }
            }
        }
        i += 1;
    }
    1
}

// ---------------------------------------------------------------------------
// 0x00474640 - standings accumulation: start 0, two delay hooks, five sorts.
// ---------------------------------------------------------------------------

/// Buckets used by `sub_474640`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub474640UpgradeState {
    pub counts: [u32; 9],
    pub by_class: Vec<Vec<i32>>,
    pub total: Vec<i32>,
}

impl Default for Sub474640UpgradeState {
    fn default() -> Self {
        Self {
            counts: [0; 9],
            by_class: vec![Vec::new(); 9],
            total: Vec::new(),
        }
    }
}

/// Complete port of `sub_474640` (`0x00474640`).
///
/// The instruction at `0x00474672` (`xor ecx, ecx`) makes the loop start at
/// 0, not at a caller value.  The two `sub_547C8C` hooks run with
/// `(0x68A5C0, 1000)` and `(0x68A9A8, 20)`.  Each accepted index calls
/// `sub_4734F0` twice (bucket value, then total value), and the five
/// `sub_5476A8` sorts cover the five 50-dword arrays at `0x68A5C0 + 200*k`
/// with counts `counts[k]` for `k = 0..4`.
#[allow(clippy::too_many_arguments)]
pub fn sub_474640_upgrade<Filter, ClassOf, ValueOf, Delay, Sort>(
    state: &mut Sub474640UpgradeState,
    now: i32,
    base: i32,
    mut filter: Filter,
    mut class_of: ClassOf,
    mut value_of: ValueOf,
    mut delay: Delay,
    mut sort: Sort,
) -> u32
where
    Filter: FnMut(i32) -> bool,
    ClassOf: FnMut(i32) -> u32,
    ValueOf: FnMut(i32) -> i32,
    Delay: FnMut(u32, i32),
    Sort: FnMut(u8, u32, u32, u32, u32),
{
    let end = now.wrapping_sub(base);
    delay(0x68_A5C0, 1000);
    delay(0x68_A9A8, 20);
    let mut i = 0i32;
    while i < end {
        if filter(i) {
            let bucket = class_of(i) as usize + 1;
            let bucket_value = value_of(i);
            let c = state.counts[bucket] as usize;
            state.counts[bucket] = state.counts[bucket].wrapping_add(1);
            if state.by_class[bucket].len() <= c {
                state.by_class[bucket].resize(c + 1, 0);
            }
            state.by_class[bucket][c] = bucket_value;
            let total_value = value_of(i);
            let total_index = state.counts[0] as usize + 1;
            if state.total.len() <= total_index {
                state.total.resize(total_index + 1, 0);
            }
            state.total[total_index] = total_value;
            state.counts[0] = total_index as u32;
        }
        i = i.wrapping_add(1);
    }
    let counts = state.counts;
    for k in 0..5u8 {
        sort(
            k,
            counts[k as usize],
            0x68_A5C0u32.wrapping_add(u32::from(k) * 200),
            4,
            0x0047_4500,
        );
    }
    state.counts[0]
}

// ---------------------------------------------------------------------------
// 0x0047C2C0 - label table rebuild: signed non-zero count and exact alloc args.
// ---------------------------------------------------------------------------

/// One 12-byte entry pointer written into the rebuilt label table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub47c2c0UpgradeEntry {
    pub ptr: usize,
    pub byte4: u8,
}

/// Globals and output table of `sub_47C2C0`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub47c2c0UpgradeState {
    pub count_field100: i32,
    pub ptr_field140: Option<usize>,
    pub deadline_68c634: i32,
    pub record_68c638: usize,
    pub entries: Vec<Sub47c2c0UpgradeEntry>,
    pub fallback_label: Option<u32>,
}

/// Complete port of `sub_47C2C0` (`0x0047C2C0`).
///
/// The first `sub_4EC880` receives EAX=1, ECX=0x47C270, EBX=1, EDX=0x7C4B30;
/// the second receives EAX=0.  `sub_4F17C0(0x180)` returns the label record
/// and the deadline is `now + 0x500`.  The count test is `count != 0`, not
/// `count > 0`: a negative count still takes the main allocation path, with
/// the 32-bit size `12 * (count + 1)`.  Allocation arguments are
/// `(0x59486C, size, 0)` for the main path and `(0x59486D, 24, 0)` for the
/// zero-count fallback, whose label id is `sub_530080(0x2F3)`.
#[allow(clippy::too_many_arguments)]
pub fn sub_47c2c0_upgrade<On4ec880, GetRecord, Free, Alloc, GetName, Finish>(
    state: &mut Sub47c2c0UpgradeState,
    owner: usize,
    count: i16,
    now_9e6d54: i32,
    mut on_4ec880: On4ec880,
    mut get_record: GetRecord,
    mut free: Free,
    mut alloc: Alloc,
    mut get_name: GetName,
    mut finish: Finish,
) -> i32
where
    On4ec880: FnMut(u8, u32, u32, u32, u32),
    GetRecord: FnMut(i32) -> usize,
    Free: FnMut(usize),
    Alloc: FnMut(u32, usize, u32) -> usize,
    GetName: FnMut(i32) -> u32,
    Finish: FnMut(usize) -> i32,
{
    on_4ec880(1, 1, 0x0047_C270, 1, 0x7C_4B30);
    let record = get_record(0x180);
    state.record_68c638 = record;
    on_4ec880(2, 0, 0, 0, 0);
    state.deadline_68c634 = now_9e6d54.wrapping_add(0x500);
    if let Some(old) = state.ptr_field140.take() {
        free(old);
    }
    state.entries.clear();
    state.fallback_label = None;
    if count != 0 {
        state.count_field100 = i32::from(count);
        let size = 12i32.wrapping_mul(i32::from(count).wrapping_add(1));
        let table = alloc(0x0059_486C, size as u32 as usize, 0);
        state.ptr_field140 = Some(table);
        if count > 0 {
            for i in 0..count as usize {
                state.entries.push(Sub47c2c0UpgradeEntry {
                    ptr: record + 4 + (i << 6),
                    byte4: 0,
                });
            }
        }
    } else {
        state.count_field100 = 1;
        let table = alloc(0x0059_486D, 24, 0);
        state.ptr_field140 = Some(table);
        state.fallback_label = Some(get_name(0x2F3));
    }
    finish(owner)
}

// ---------------------------------------------------------------------------
// 0x00523FA0 - broadcast packet: 178 bytes with header + 176-byte table row.
// ---------------------------------------------------------------------------

/// Complete port of `sub_523FA0` (`0x00523FA0`).
///
/// The phase helpers get EAX=90, EDX=34/35, EBX=0.  The fill helper is
/// `sub_548660(EAX=table[index]+0x21C, EDX=&payload, EBX=0xB0)`; the full
/// 178-byte packet has `[15, index]` in front of that payload.  The first
/// send is `sub_4FB400(EAX=0, EDX=&packet, EBX=0xB2)`.  Inside the optional
/// menu loop each present index rebuilds the same packet with header byte 1
/// set to `i`, calls `sub_54A790(0, &packet, 0xB2)` and then the send.
#[allow(clippy::too_many_arguments)]
pub fn sub_523fa0_upgrade<Phase, Fill, Send, Other>(
    active: bool,
    mode_7c4bec: i32,
    target: i32,
    menu_flag: bool,
    index_start: i32,
    index_end: i32,
    table: &[u32],
    mut phase: Phase,
    mut fill: Fill,
    mut send: Send,
    mut other: Other,
) where
    Phase: FnMut(i32, i32, i32),
    Fill: FnMut(u32, &mut [u8; 176], u32),
    Send: FnMut(u32, &mut [u8; 178], u32),
    Other: FnMut(u32, &mut [u8; 178], u32),
{
    if !active || mode_7c4bec <= 1 {
        return;
    }
    phase(90, 34, 0);
    let mut payload = [0u8; 176];
    let target_entry = table.get(target as usize).copied().unwrap_or(0);
    fill(target_entry.wrapping_add(0x21C), &mut payload, 0xB0);
    let mut packet = [0u8; 178];
    packet[0] = 15;
    packet[1] = target as u8;
    packet[2..].copy_from_slice(&payload);
    send(0, &mut packet, 0xB2);
    if menu_flag {
        let mut i = index_start;
        while i < index_end {
            let entry = table.get(i as usize).copied().unwrap_or(0);
            if entry != 0 {
                packet[1] = i as u8;
                fill(entry.wrapping_add(0x21C), &mut payload, 0xB0);
                packet[2..].copy_from_slice(&payload);
                other(0, &mut packet, 0xB2);
                send(0, &mut packet, 0xB2);
            }
            i = i.wrapping_add(1);
        }
    }
    phase(90, 35, 0);
}

// ---------------------------------------------------------------------------
// 0x00575B80 - serial slot close: lock lifecycle and slot wait loop.
// ---------------------------------------------------------------------------

/// State touched by `sub_575B80`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub575b80UpgradeState {
    pub lock_5c79b0: i32,
    pub other_5c79a8: i32,
    pub slots_a11eb0: Vec<i32>,
}

/// Complete port of `sub_575B80` (`0x00575B80`).
///
/// A missing lock is created by `sub_555490(this_ecx)`.  The critical
/// section is entered before the validity probe and left before any wait or
/// cleanup.  A valid slot captures `slots[index]`, marks state 4, leaves the
/// lock, and loops `sub_546790(1)` until the slot word becomes zero, then
/// frees the captured value.  The lock is destroyed (`sub_555510`) and its
/// global cleared only when `dword_5C79A8 == 0`.
#[allow(clippy::too_many_arguments)]
pub fn sub_575b80_upgrade<CreateLock, Enter, Leave, Valid, Mark, Wait, Free, Destroy>(
    state: &mut Sub575b80UpgradeState,
    index: usize,
    this_ecx: u32,
    mut create_lock: CreateLock,
    mut enter: Enter,
    mut leave: Leave,
    mut valid: Valid,
    mut mark: Mark,
    mut wait: Wait,
    mut free: Free,
    mut destroy: Destroy,
) -> i32
where
    CreateLock: FnMut(u32) -> i32,
    Enter: FnMut(i32),
    Leave: FnMut(i32),
    Valid: FnMut(usize) -> bool,
    Mark: FnMut(usize, i32),
    Wait: FnMut(i32) -> i32,
    Free: FnMut(i32) -> i32,
    Destroy: FnMut(i32) -> i32,
{
    if state.lock_5c79b0 == 0 {
        state.lock_5c79b0 = create_lock(this_ecx);
    }
    let lock = state.lock_5c79b0;
    enter(lock);
    if !valid(index) {
        leave(lock);
        if state.other_5c79a8 != 0 {
            return 0;
        }
        let result = destroy(lock);
        state.lock_5c79b0 = 0;
        return result;
    }
    let old_value = state.slots_a11eb0[index];
    mark(index, 4);
    leave(lock);
    while state.slots_a11eb0[index] != 0 {
        state.slots_a11eb0[index] = wait(1);
    }
    let free_result = free(old_value);
    if state.other_5c79a8 != 0 {
        return free_result;
    }
    let result = destroy(lock);
    state.lock_5c79b0 = 0;
    result
}

// ---------------------------------------------------------------------------
// 0x005265A0 - note number mapping with 64/id random calls and global store.
// ---------------------------------------------------------------------------

/// Complete port of `sub_5265A0` (`0x005265A0`).
///
/// `sub_5474D8` receives `(64, 1)` for channel 0x40/type 1 and `(64, 8)` for
/// channel 0x40/type 8; ECX (`a3` in Hex-Rays) is not read by the function.
/// `sub_42E290` receives EAX=`dword_5CF0B0`, EDX=computed note, ECX=127,
/// EBX=0 and stack argument 64; its EAX is written to `dword_87F334` and
/// returned.
pub fn sub_5265a0_upgrade<Random, Create>(
    a1: u32,
    a2: i32,
    global_5cf0b0: i32,
    mut random: Random,
    mut create: Create,
    out_87f334: &mut i32,
) -> i32
where
    Random: FnMut(i32, i32) -> i64,
    Create: FnMut(i32, i32, i32, u32) -> i32,
{
    let note = if a1 < 0x31 {
        a1 as i32
    } else if a1 == 0x31 {
        a2.wrapping_add(0x30)
    } else if a1 == 0x40 {
        if a2 == 1 {
            let value = random(64, 1) as u64;
            let low = value as u32;
            let high = (value >> 32) as u32;
            ((high & low) as i32).wrapping_add(64)
        } else if a2 == 8 {
            let bit = (random(64, 8) as u64 & 1) as i32;
            a2.wrapping_add(0x40).wrapping_add(bit)
        } else {
            a2.wrapping_add(0x40)
        }
    } else {
        a1 as i32
    };
    let result = create(global_5cf0b0, note, 0x7F, 0x40);
    *out_87f334 = result;
    result
}

// ---------------------------------------------------------------------------
// 0x00566998 - module path extension replacement with "ini\0".
// ---------------------------------------------------------------------------

/// Complete port of `sub_566998` (`0x00566998`).
///
/// `GetModuleFileNameA(nullptr, buffer, 0x104)` supplies the path.  The first
/// dot seen from the end is overwritten with the dword `0x00696E69`
/// (`b"ini\0"`), then `sub_566958(path)` gets EAX=&buffer and can accept it.
/// If it declines, the scan backs to a backslash and the fallback
/// `sub_566A7C` runs with ESI=`0x0059A704`.  Meeting a backslash ends the
/// search without writing anything.
pub fn sub_566998_upgrade<GetModuleFile, TryPath, Fallback>(
    mut get_module_file: GetModuleFile,
    mut try_path: TryPath,
    mut fallback: Fallback,
) -> Vec<u8>
where
    GetModuleFile: FnMut(usize) -> Vec<u8>,
    TryPath: FnMut(&[u8]) -> bool,
    Fallback: FnMut(u32),
{
    let mut path = get_module_file(0x104);
    if path.len() > 0x104 {
        path.truncate(0x104);
    }
    let mut i = path.len();
    while i > 0 {
        let previous = path[i - 1];
        if previous == b'.' {
            if path.len() < i + 4 {
                path.resize(i + 4, 0);
            }
            path[i..i + 4].copy_from_slice(b"ini\0");
            if try_path(&path) {
                return path;
            }
            while i > 0 && path[i - 1] != b'\\' {
                i -= 1;
            }
            break;
        }
        if previous == b'\\' {
            break;
        }
        i -= 1;
    }
    fallback(0x0059_A704);
    path
}

// ---------------------------------------------------------------------------
// 0x00558360 - network worker packet, critical section and spawn arguments.
// ---------------------------------------------------------------------------

/// Packet bytes built by `sub_558360` at the global worker prefix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub558360UpgradePacket {
    pub word_9ed3c2: u16,
    pub word_9ed3c4: u16,
    pub word_9ed402: u16,
    pub name: [u8; 48],
    pub values: [i32; 3],
}

impl Default for Sub558360UpgradePacket {
    fn default() -> Self {
        Self {
            word_9ed3c2: 0,
            word_9ed3c4: 0,
            word_9ed402: 0,
            name: [0; 48],
            values: [0; 3],
        }
    }
}

/// State of the network worker start.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub558360UpgradeState {
    pub result_9ed3a8: i32,
    pub flag_9ed3a4: i32,
    pub port_9ed3b0: i32,
    pub socket_9ed3ac: i32,
    pub packet: Sub558360UpgradePacket,
}

/// Complete port of `sub_558360` (`0x00558360`).
///
/// `sub_5580A0` receives EAX=&worker-block, ECX=`a1_ecx`, EDX=`edx_ebx` and
/// returns `(socket, ecx)`; a socket of -1 returns the current result.  The
/// three header words are byte-swapped 16-bit values `512`, `-16888`
/// (`0xBE08`) and `256`; 48 name bytes and three dwords are copied next.
/// `EnterCriticalSection(5C3A24)` wraps `sub_5465A0` with EAX=0x558190,
/// EDX=0, EBX=1, ECX=-1 and stack pointer 0x9ED390.  A non-zero spawn result
/// pumps `sub_546790(1)` while both worker flags are zero; the socket is
/// closed only when the flag is non-zero.
#[allow(clippy::too_many_arguments)]
pub fn sub_558360_upgrade<Open, Enter, Leave, Spawn, Pump, Close>(
    state: &mut Sub558360UpgradeState,
    a1_ecx: i32,
    edx_ebx: i32,
    values: [i32; 3],
    unknown_v5: i32,
    name_source: &str,
    critical_section_5c3a24: i32,
    mut open: Open,
    mut enter: Enter,
    mut leave: Leave,
    mut spawn: Spawn,
    mut pump: Pump,
    mut close: Close,
) -> i32
where
    Open: FnMut(i32, i32) -> (i32, i32),
    Enter: FnMut(i32),
    Leave: FnMut(i32),
    Spawn: FnMut(i32, i32, i32, i32, u32) -> i32,
    Pump: FnMut(&mut Sub558360UpgradeState),
    Close: FnMut(i32),
{
    if state.result_9ed3a8 != 0 {
        return state.result_9ed3a8;
    }
    let (socket, port_ecx) = open(a1_ecx, edx_ebx);
    if socket == -1 {
        return state.result_9ed3a8;
    }
    state.socket_9ed3ac = socket;
    state.port_9ed3b0 = if port_ecx == 0 { unknown_v5 } else { port_ecx };
    let mut name = [0u8; 48];
    let bytes = name_source.as_bytes();
    let copy_len = bytes.len().min(48);
    name[..copy_len].copy_from_slice(&bytes[..copy_len]);
    state.packet = Sub558360UpgradePacket {
        word_9ed3c2: 0x0200,
        word_9ed3c4: 0xBE08,
        word_9ed402: 0x0100,
        name,
        values,
    };
    state.flag_9ed3a4 = 0;
    enter(critical_section_5c3a24);
    let spawned = spawn(0x0055_8190, 0, 1, -1, 0x009E_D390);
    leave(critical_section_5c3a24);
    if spawned != 0 {
        while state.result_9ed3a8 == 0 && state.flag_9ed3a4 == 0 {
            pump(state);
        }
    }
    if state.flag_9ed3a4 == 0 {
        return state.result_9ed3a8;
    }
    close(socket);
    state.result_9ed3a8
}

// ---------------------------------------------------------------------------
// 0x0044AEA0 - wheel effect: 4497D0 contract, miss call args and return AL.
// ---------------------------------------------------------------------------

/// State written by `sub_44AEA0`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sub44aea0UpgradeState {
    pub mode_2508: u8,
    pub temperature_2560: u8,
    pub stored_2512: [i32; 3],
}

/// Result of `sub_44AEA0`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sub44aea0UpgradeOutcome {
    Present(u8),
    Missing(u8),
}

/// Complete port of `sub_44AEA0` (`0x0044AEA0`).
///
/// `sub_4497D0` receives EAX=owner, EDX=a2, EBX=&angle where the initial
/// angle is the literal `0x3E3851EC` (0.18000001); it returns the new angle
/// and stores a second scale.  The old port took the post-call angle as an
/// input.  `sub_539950` receives EAX=owner[0] and EDX=a2.  On the present
/// path `sub_539A70(0, v13, v12, a3, field748)` runs, the three fields
/// `+752/+756/+760` are copied to `+2512`, mode and temperature are stored,
/// and the temperature byte is returned in AL.  The missing path clears mode
/// and temperature and returns the low byte of `owner + a2` in AL.
#[allow(clippy::too_many_arguments)]
pub fn sub_44aea0_upgrade<Walk, Miss, Apply, Table>(
    state: &mut Sub44aea0UpgradeState,
    owner: usize,
    a2: usize,
    a3: i32,
    a4: f32,
    word_420: u16,
    field_472: i32,
    present_byte8: Option<u8>,
    field_224: i32,
    fields_752: [i32; 3],
    field_748: i32,
    owner_field0: i32,
    flt_59321d: f32,
    mut walk: Walk,
    mut miss: Miss,
    mut apply: Apply,
    mut table: Table,
) -> Sub44aea0UpgradeOutcome
where
    Walk: FnMut(usize, usize, f32, f32) -> (f32, f32),
    Miss: FnMut(i32, usize),
    Apply: FnMut(i32, f32, f32, i32, i32),
    Table: FnMut(usize) -> u8,
{
    let initial_angle = f32::from_bits(0x3E38_51EC);
    let (mut v12, mut v13) = walk(owner, a2, initial_angle, a4);
    let v4 = if word_420 != 0 || present_byte8.is_none() {
        field_472
    } else {
        i32::from(present_byte8.unwrap() & 0x1F)
    };
    if state.mode_2508 != 0 && state.mode_2508 != a3 as u8 {
        miss(owner_field0, a2);
    }
    if present_byte8.is_some() {
        if a3 == 2 {
            v12 *= flt_59321d;
            v13 = 1.0;
        }
        apply(0, v13, v12, a3, field_748);
        state.stored_2512 = fields_752;
        state.mode_2508 = a3 as u8;
        let index = 864usize
            .wrapping_mul(field_224 as usize)
            .wrapping_add(36usize.wrapping_mul(v4 as usize));
        let temperature = table(index);
        state.temperature_2560 = temperature;
        Sub44aea0UpgradeOutcome::Present(temperature)
    } else {
        miss(owner_field0, a2);
        state.mode_2508 = 0;
        state.temperature_2560 = 0;
        let low = (owner as u32).wrapping_add(a2 as u32) & 0xFF;
        Sub44aea0UpgradeOutcome::Missing(low as u8)
    }
}

// ---------------------------------------------------------------------------
// 0x00420C30 - CD poll timers plus the ready/mode MCI state machine.
// ---------------------------------------------------------------------------

/// Globals read or written by `sub_420C30`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub420c30UpgradeState {
    pub flag_5cea60: i32,
    pub retry_5ceb94: i32,
    pub last_tick_5cea54: i32,
    pub flag_5cea68: i32,
    pub flag_5cea6c: i32,
    pub flag_5cea70: i32,
    pub flag_5adcec: i32,
    pub current_5adcf0: i32,
}

/// Complete port of `sub_420C30` (`0x00420C30`).
///
/// Besides the tick and retry arithmetic, the function issues
/// `mciSendStringA("status cdaudio ready", buffer, 128, null)` and compares
/// the buffer with `"true"`; a mismatch in multiplayer sets `5CEA68` once and
/// returns the comparison result, while a mismatch in single player sets
/// `5CEA6C` once and returns `sub_4213C0()`.  The second query
/// `"status cdaudio mode"` compares with `"stopped"`; equality clears
/// `5CEA70`, sets `5ADCEC = 1` and returns `sub_4209D0(5ADCF0)`.
pub fn sub_420c30_upgrade<MciSend, Compare, On4213c0, On4209d0>(
    state: &mut Sub420c30UpgradeState,
    now_ms: u32,
    multiplayer: bool,
    mut mci_send: MciSend,
    mut compare: Compare,
    mut on_4213c0: On4213c0,
    mut on_4209d0: On4209d0,
) -> i32
where
    MciSend: FnMut(i32, &str, &mut [u8; 128]) -> i32,
    Compare: FnMut(&str, &[u8; 128]) -> i32,
    On4213c0: FnMut() -> i32,
    On4209d0: FnMut(i32) -> i32,
{
    let tick = (((u64::from(now_ms)) << 6) / 1000) as i32;
    if state.flag_5cea60 != 0 {
        return tick;
    }
    if multiplayer {
        if state.retry_5ceb94 != 0 {
            let next = state.retry_5ceb94.wrapping_add(1);
            let quotient = next / 128;
            state.retry_5ceb94 = next % 128;
            return quotient;
        }
        state.retry_5ceb94 = 1;
    } else {
        let result = state.last_tick_5cea54.wrapping_add(128);
        if result > tick {
            return result;
        }
        state.last_tick_5cea54 = tick;
    }
    let mut buffer = [0u8; 128];
    let _ = mci_send(0, "status cdaudio ready", &mut buffer);
    let ready_cmp = compare("true", &buffer);
    if ready_cmp != 0 {
        if state.flag_5cea68 == 0 && multiplayer {
            state.flag_5cea68 = 1;
            return ready_cmp;
        }
        if !multiplayer && state.flag_5cea6c == 0 {
            state.flag_5cea6c = 1;
            return on_4213c0();
        }
    } else if !multiplayer {
        state.flag_5cea6c = 0;
    }
    let _ = mci_send(1, "status cdaudio mode", &mut buffer);
    let mode_cmp = compare("stopped", &buffer);
    if mode_cmp == 0 {
        state.flag_5cea70 = 0;
        state.flag_5adcec = 1;
        return on_4209d0(state.current_5adcf0);
    }
    mode_cmp
}

// ---------------------------------------------------------------------------
// 0x00486500 - replay/saves scan with the real enumeration and tail calls.
// ---------------------------------------------------------------------------

/// Complete port of `sub_486500` (`0x00486500`).
///
/// The prior count (`sub_489520`) and the scan prefix come from the session
/// context.  `sub_4FC9D0` is called with EAX=1 once for `"rp4"` and once for
/// the extension argument; the replay branch runs only when the extension is
/// `"rp4"` and `sub_547DE0` accepts the path, in which case
/// `sub_530080(0x376)` supplies the copied replay name.  `sub_54AC30` opens
/// the `Saves\\*.ext` enumeration; after the first handle, `sub_54AB80`
/// supplies each next handle and the count stops after 200 accepted records.
/// The tail calls `sub_487C50` once, and on a non-zero result a second time;
/// if that second count is below the prior count it calls
/// `sub_489580(previous - 1)` and returns its result.
#[allow(clippy::too_many_arguments)]
pub fn sub_486500_upgrade<
    Prev,
    Begin,
    Prefix,
    Exists,
    ReplayName,
    OnReplay,
    ScanStart,
    ScanNext,
    OnItem,
    FinalCount,
    Refresh,
>(
    ext: &str,
    mut prev: Prev,
    mut begin: Begin,
    mut prefix: Prefix,
    mut exists: Exists,
    mut replay_name: ReplayName,
    mut on_replay: OnReplay,
    mut scan_start: ScanStart,
    mut scan_next: ScanNext,
    mut on_item: OnItem,
    mut final_count: FinalCount,
    mut refresh: Refresh,
) -> i32
where
    Prev: FnMut() -> i32,
    Begin: FnMut(),
    Prefix: FnMut(i32, &str) -> String,
    Exists: FnMut(&str) -> bool,
    ReplayName: FnMut(i32) -> String,
    OnReplay: FnMut(&str, &str),
    ScanStart: FnMut(&str) -> i32,
    ScanNext: FnMut() -> i32,
    OnItem: FnMut(i32, usize),
    FinalCount: FnMut() -> i32,
    Refresh: FnMut(i32) -> i32,
{
    let previous = prev();
    begin();
    let replay_prefix = prefix(1, "rp4");
    let replay_path = format!("{replay_prefix}replay.{ext}");
    if ext == "rp4" && exists(&replay_path) {
        let name = replay_name(0x376);
        on_replay(&replay_path, &name);
    }
    let saves_prefix = prefix(1, ext);
    let pattern = format!("{saves_prefix}Saves\\*.{ext}");
    let mut count = 0usize;
    let mut handle = scan_start(&pattern);
    while handle != 0 {
        on_item(handle, count);
        count += 1;
        if count >= 200 {
            break;
        }
        handle = scan_next();
    }
    let mut result = final_count();
    if result != 0 {
        result = final_count();
        if result < previous {
            return refresh(previous.wrapping_sub(1));
        }
    }
    result
}

// ---------------------------------------------------------------------------
// 0x00438610 - audio start with 438590/41E760 and the two 438C30 arg pairs.
// ---------------------------------------------------------------------------

/// State written by `sub_438610`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub438610UpgradeState {
    pub dword_655a48: i32,
    pub dword_82581c: i32,
    pub dword_7c4bec: i32,
    pub dword_7c4ce4: i32,
    pub dword_7c4cfc: i32,
    pub dword_7c4cf8: i32,
    pub dword_64f3c0: i32,
}

/// Complete port of `sub_438610` (`0x00438610`).
///
/// The old port passed 0 to the attach hook and omitted the mode-dependent
/// arguments of `sub_438C30`.  The real sequence is: `438B30()`;
/// `438590(EAX="<nonmirrored")` returning the value handed to `41E760`;
/// `438BD0()`; when `7C4BEC == 1` calls `438C30(1, 0x10)` and
/// `438C30(2, 0x20)`, otherwise `438C30(0, 0x10)` and `438C30(3, 0x10)`;
/// `437E80(0)`, `438250()`, `438B00()`; then the mode-derived `64F3C0`
/// value, `432F00()`, `43DB00()`, `439C10()`, and finally
/// `sub_4BFC50(EAX = 7C4CE4)`.
#[allow(clippy::too_many_arguments)]
pub fn sub_438610_upgrade<Start, MakeHandle, Attach, Call, Tail>(
    state: &mut Sub438610UpgradeState,
    mut start: Start,
    mut make_handle: MakeHandle,
    mut attach: Attach,
    mut call: Call,
    mut tail: Tail,
) -> i32
where
    Start: FnMut() -> i32,
    MakeHandle: FnMut(i32) -> i32,
    Attach: FnMut(i32) -> i32,
    Call: FnMut(&'static str, i32, i32) -> i32,
    Tail: FnMut(i32) -> i32,
{
    state.dword_655a48 = 0x1234;
    let mut result = start();
    if state.dword_82581c != 0 {
        return result;
    }
    let handle = make_handle(0x0059_28E3);
    result = attach(handle);
    if state.dword_82581c != 0 {
        return result;
    }
    let _ = call("438BD0", 0, 0);
    if state.dword_7c4bec == 1 {
        let _ = call("438C30", 1, 0x10);
        let _ = call("438C30", 2, 0x20);
    } else {
        let _ = call("438C30", 0, 0x10);
        let _ = call("438C30", 3, 0x10);
    }
    let _ = call("437E80", 0, 0);
    let _ = call("438250", 0, 0);
    let _ = call("438B00", 0, 0);
    let mode = state.dword_7c4ce4;
    state.dword_64f3c0 = if mode == 10 && (state.dword_7c4cfc != 0 || state.dword_7c4cf8 != 0) {
        0
    } else if matches!(mode, 4 | 12 | 16 | 9) {
        1
    } else {
        2
    };
    let _ = call("432F00", 0, 0);
    let _ = call("43DB00", 0, 0);
    let _ = call("439C10", 0, 0);
    tail(state.dword_7c4ce4)
}

// ---------------------------------------------------------------------------
// 0x0045F990 - pause/HUD handler: full call skeleton and global reads.
// ---------------------------------------------------------------------------

/// Raw globals read by `sub_45F990`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub45f990Env {
    pub mode_7c4bec: i32,
    pub is_multiplayer: bool,
    pub field10: i32,
    pub word_68172c: u16,
    pub d_681722: i32,
    pub d_681724: i32,
    pub d_681726: i32,
    pub d_681728: i32,
    pub d_68172a: i32,
    pub d_68172e: i32,
    pub d_681734: i32,
    pub d_681738: i32,
    pub d_68173e: i32,
    pub d_681742: i32,
    pub d_681748: i32,
    pub d_681752: i32,
}

/// One recovered call site of `sub_45F990`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub45f990Call {
    pub name: &'static str,
    pub eax: i32,
    pub edx: i32,
    pub ebx: i32,
    pub ecx: i32,
    pub stack: [i32; 2],
}

/// Result and side effects of `sub_45F990`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub45f990Outcome {
    pub result: i32,
    pub dword_681720: i32,
    pub events: Vec<Sub45f990Call>,
}

fn event45(name: &'static str, eax: i32, edx: i32, ebx: i32, ecx: i32) -> Sub45f990Call {
    Sub45f990Call {
        name,
        eax,
        edx,
        ebx,
        ecx,
        stack: [0, 0],
    }
}

fn event45_stack(
    name: &'static str,
    eax: i32,
    edx: i32,
    ebx: i32,
    ecx: i32,
    stack: [i32; 2],
) -> Sub45f990Call {
    Sub45f990Call {
        name,
        eax,
        edx,
        ebx,
        ecx,
        stack,
    }
}

fn quad45(d0: i32, d6: i32, y: i32) -> (i32, i32, i32) {
    let ea = d6 >> 16;
    let ed = i32::from((d0 as u16) as i16).wrapping_add(y);
    let eb = d0 >> 16;
    (ea, ed, eb)
}

/// Complete port of `sub_45F990` (`0x0045F990`).
///
/// The recovered call skeleton starts with `sub_49F990(0, -7104)` (registers
/// EAX=0x681898, EDX=0x21C, ECX=0, EBX=3).  After the mode check, multiplayer
/// calls `sub_492550` and compares the +0x14 string with `"Pause"`; a match
/// returns `sub_45FFA0`, anything else returns 0.  The single-player branch
/// stores `y = (field10 >> 16) - 200` to `681720`, calls `45E640` when
/// `word_68172C == 0`, emits the two `536A10` pairs and, for field10 >> 16
/// below 573, the four `5374F0` color calls and the `45FD10/45FC90/45FCC0/
/// 44F9B0/44FAA0/53AFD0` tail, then `4603D0(y)` and `45F440()` and returns 0.
#[allow(clippy::too_many_arguments)]
pub fn sub_45f990_upgrade<ComparePause, On45ffa0, On45e640, On4603d0, On45f440>(
    env: &Sub45f990Env,
    mut compare_pause: ComparePause,
    mut on_45ffa0: On45ffa0,
    mut on_45e640: On45e640,
    mut on_4603d0: On4603d0,
    mut on_45f440: On45f440,
) -> Sub45f990Outcome
where
    ComparePause: FnMut() -> bool,
    On45ffa0: FnMut() -> i32,
    On45e640: FnMut(),
    On4603d0: FnMut(i32),
    On45f440: FnMut(),
{
    let mut events = Vec::new();
    events.push(event45_stack("49F990", 0x681898, 0x21C, 3, 0, [0, -7104]));
    if env.mode_7c4bec < 2 {
        return Sub45f990Outcome {
            result: 0,
            dword_681720: 0,
            events,
        };
    }
    if env.is_multiplayer {
        events.push(event45("492550", 0, 0, 0, 0));
        if !compare_pause() {
            return Sub45f990Outcome {
                result: 0,
                dword_681720: 0,
                events,
            };
        }
        let result = on_45ffa0();
        return Sub45f990Outcome {
            result,
            dword_681720: 0,
            events,
        };
    }
    let y = (env.field10 >> 16).wrapping_sub(200);
    if env.word_68172c == 0 {
        events.push(event45("45E640", 0, 0, 0, 0));
        on_45e640();
    }
    let (ea, ed, eb) = quad45(env.d_681742, env.d_681748, y);
    events.push(event45("536A10", ea, ed, eb, 0));
    let (ea, ed, eb) = quad45(env.d_681738, env.d_68173e, y);
    events.push(event45("536A10", ea, ed, eb, 0));
    if env.field10 >> 16 < 0x23D {
        let (ea, ed, eb) = quad45(env.d_681724, env.d_68172a, y);
        events.push(event45("536A10", ea, ed, eb, 0));
        let (ea, ed, eb) = quad45(env.d_68172e, env.d_681734, y);
        events.push(event45("536A10", ea, ed, eb, 0));

        let v_e4 = env.d_681722 >> 16;
        let v_e8 = (env.d_681724 >> 16).wrapping_add(env.d_681728 >> 16);
        let v_ec = v_e4.wrapping_add(env.d_681726 >> 16);
        let mut v_f0 = (env.d_68172e >> 16).wrapping_sub(1);
        events.push(event45_stack(
            "5374F0",
            y.wrapping_add(v_e4),
            v_e8,
            v_ec,
            v_f0.wrapping_add(1),
            [-16_772_823, -16_772_823],
        ));
        let mut e4 = y.wrapping_add(v_ec).wrapping_sub(3);
        v_f0 = v_f0.wrapping_add(1);
        events.push(event45_stack(
            "5374F0",
            e4,
            v_e8,
            e4.wrapping_add(1),
            v_f0,
            [-16_773_029, -16_773_029],
        ));
        e4 = e4.wrapping_add(1);
        events.push(event45_stack(
            "5374F0",
            e4,
            v_e8,
            e4.wrapping_add(1),
            v_f0,
            [-16_777_208, -16_777_208],
        ));
        e4 = e4.wrapping_add(1);
        events.push(event45_stack(
            "5374F0",
            e4,
            v_e8,
            e4.wrapping_add(1),
            v_f0,
            [-16_764_581, -16_764_581],
        ));
        events.push(event45("45FD10", y.wrapping_add(0x113), 0x77, 0x153, 0x78));
        events.push(event45("45FD10", y.wrapping_add(0x113), 0x10E, 0x153, 0x78));
        events.push(event45("45FC90", y.wrapping_add(0x16C), 0x110, 0, 0));
        events.push(event45(
            "536A10",
            env.d_681752 >> 16,
            y.wrapping_add(0x10A),
            0x105,
            0,
        ));
        events.push(event45("45FCC0", 0, 0, 0, 0));
        events.push(event45("44F9B0", y.wrapping_add(0x113), 0x10E, 0x153, 0));
        events.push(event45("44FAA0", 0x681808, y.wrapping_add(0x113), 0x18A, 0));
        events.push(event45("53AFD0", y, 0, 0, 0));
    }
    events.push(event45("4603D0", y, 0, 0, 0));
    on_4603d0(y);
    events.push(event45("45F440", 0, 0, 0, 0));
    on_45f440();
    Sub45f990Outcome {
        result: 0,
        dword_681720: y,
        events,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[test]
    fn upgrade7_sub_417a10_tail_callbacks_only_get_racer() {
        let mut state = Sub417a10UpgradeState {
            field_1992: 7,
            field_1912: 7,
            flags_1919: 0,
            field_1136: 0,
            raw_2042: 61 << 16,
        };
        let log = RefCell::new(Vec::new());
        let reset_calls = Cell::new(0);
        let result = sub_417a10_upgrade(
            &mut state,
            |racer| {
                reset_calls.set(reset_calls.get() + 1);
                log.borrow_mut().push(format!("R:{}", racer.field_1992));
                999
            },
            |address, racer| {
                log.borrow_mut()
                    .push(format!("{address:08X}:{}", racer.field_1992));
                if address == 0x0041_BB10 {
                    88
                } else {
                    0
                }
            },
        );
        assert_eq!(result, 88);
        assert_eq!(reset_calls.get(), 1);
        assert_eq!(log.borrow()[0], "R:7");
        assert_eq!(log.borrow().len(), 10);
        assert_eq!(log.borrow()[9], "0041BB10:7");

        let mut early = Sub417a10UpgradeState {
            field_1992: 7,
            field_1912: 8,
            flags_1919: 8,
            field_1136: 0,
            raw_2042: 0,
        };
        let early_resets = Cell::new(0);
        let early_result = sub_417a10_upgrade(
            &mut early,
            |_| {
                early_resets.set(early_resets.get() + 1);
                90
            },
            |_, _| panic!("early return must not run the tail"),
        );
        assert_eq!(early_result, 90);
        assert_eq!(early_resets.get(), 1);
        assert_eq!(early.field_1992, 7);

        let mut below = Sub417a10UpgradeState {
            field_1992: 1,
            field_1912: 1,
            flags_1919: 0,
            field_1136: 3,
            raw_2042: 60 << 16,
        };
        let resets = Cell::new(0);
        let result = sub_417a10_upgrade(
            &mut below,
            |_| {
                resets.set(resets.get() + 1);
                0
            },
            |address, _| if address == 0x0041_BB10 { 17 } else { 0 },
        );
        assert_eq!(result, 17);
        assert_eq!(resets.get(), 0);

        below.raw_2042 = -61 << 16;
        let _ = sub_417a10_upgrade(
            &mut below,
            |_| {
                resets.set(resets.get() + 1);
                777
            },
            |_, _| 5,
        );
        assert_eq!(resets.get(), 1);
    }

    #[test]
    fn upgrade7_sub_452380_lookup_scratch_and_tail_registers() {
        let log = RefCell::new(Vec::new());
        let result = sub_452380_upgrade(
            3,
            4,
            |key, value, scratch| {
                scratch[2] = 7;
                *key += 10;
                *value += 20;
                (0, 0xCAFE, 0xBEEF)
            },
            |scratch, ecx, edx| {
                log.borrow_mut().push(format!(
                    "{},{},{},{:X},{:X}",
                    scratch[0], scratch[1], scratch[2], ecx, edx
                ));
                scratch[2]
            },
        );
        assert_eq!(result, 7);
        assert_eq!(log.borrow()[0], "13,24,7,CAFE,BEEF");

        let result = sub_452380_upgrade(
            3,
            4,
            |_, _, _| (1, 0, 0),
            |_, _, _| panic!("append must not run after a hit"),
        );
        assert_eq!(result, 1);
    }

    #[test]
    fn upgrade7_sub_4514a0_scratch_and_stage2_ecx() {
        let log = RefCell::new(Vec::new());
        let result = sub_4514a0_upgrade(
            10,
            20,
            |first, second, scratch| {
                scratch[0] = 55;
                *first = 100;
                *second = 200;
                1
            },
            |scratch| {
                assert_eq!(scratch[0], 55);
                scratch[2219] = 999;
                0xCAFE
            },
            |kind, first, second, ecx| {
                log.borrow_mut()
                    .push(format!("{kind},{first},{second},{ecx:X}"));
                55
            },
        );
        assert_eq!(result, 55);
        assert_eq!(log.borrow()[0], "3,100,200,CAFE");

        let result = sub_4514a0_upgrade(
            1,
            2,
            |_, _, _| 0,
            |_| panic!("stage2 must not run after parse failure"),
            |_, _, _, _| panic!("tail must not run after parse failure"),
        );
        assert_eq!(result, 0);

        let result = sub_4514a0_upgrade(
            1,
            0,
            |_, _, _| panic!("parse must not run for a2 < 1"),
            |_| panic!("stage2 must not run for a2 < 1"),
            |_, _, _, _| panic!("tail must not run for a2 < 1"),
        );
        assert_eq!(result, 0);
    }

    #[test]
    fn upgrade7_sub_534620_full_add_result_and_copy_condition() {
        let items = vec!["alpha".to_string(), "beta".to_string()];
        let miss_calls = Cell::new(0);
        let result = sub_534620_upgrade(
            &items,
            "gamma",
            0x100,
            || miss_calls.set(miss_calls.get() + 1),
            |base, name| {
                assert_eq!((base, name), (0x100, "gamma"));
                0x55
            },
            |resolved| {
                assert_eq!(resolved, 0x55);
                0x0001_0000
            },
            |_, _, _| panic!("low word zero must not copy"),
        );
        assert_eq!(result, 0x0001_0000);
        assert_eq!(miss_calls.get(), 1);

        let copied = RefCell::new(Vec::new());
        let result = sub_534620_upgrade(
            &items,
            "gamma",
            0x100,
            || {},
            |_, _| 0x55,
            |_| 7,
            |index, name, len| copied.borrow_mut().push((index, name.to_string(), len)),
        );
        assert_eq!(result, 7);
        assert_eq!(copied.borrow()[0], (7, "gamma".to_string(), 4));

        let result = sub_534620_upgrade(
            &items,
            "gamma",
            0x100,
            || {},
            |_, _| 0,
            |_| panic!("add must not run for a zero resolve result"),
            |_, _, _| panic!("copy must not run for a zero resolve result"),
        );
        assert_eq!(result, 0);

        let result = sub_534620_upgrade(
            &items,
            "beta",
            0x100,
            || panic!("hit must not call the miss hook"),
            |_, _| panic!("hit must not resolve"),
            |_| panic!("hit must not add"),
            |_, _, _| panic!("hit must not copy"),
        );
        assert_eq!(result, 1);
    }

    #[test]
    fn upgrade7_sub_5346e0_out_stays_lookup_and_high_word_return() {
        let items = vec!["alpha".to_string()];
        let mut slot = 123;
        let result = sub_5346e0_upgrade(
            &items,
            "gamma",
            Some(&mut slot),
            0x100,
            || {},
            |base, name| {
                assert_eq!((base, name), (0x100, "gamma"));
                0x99
            },
            |resolved| {
                assert_eq!(resolved, 0x99);
                0x0001_0000
            },
            |_, _, _| panic!("low word zero must not copy"),
        );
        assert_eq!(result, 0x0001_0000);
        assert_eq!(slot, 0x99, "the add result must not overwrite the out slot");

        let mut slot2 = 0;
        let copied = RefCell::new(Vec::new());
        let result = sub_5346e0_upgrade(
            &items,
            "gamma",
            Some(&mut slot2),
            0x100,
            || {},
            |_, _| 0x99,
            |_| 7,
            |index, name, len| copied.borrow_mut().push((index, name.to_string(), len)),
        );
        assert_eq!(result, 7);
        assert_eq!(slot2, 0x99);
        assert_eq!(copied.borrow()[0], (7, "gamma".to_string(), 4));

        let result =
            sub_5346e0_upgrade::<fn(), fn(i32, &str) -> i32, fn(i32) -> i32, fn(i16, &str, u32)>(
                &items,
                "gamma",
                None,
                0x100,
                || panic!("null out must return -1 before lookup"),
                |_, _| panic!("null out must return -1 before lookup"),
                |_| panic!("null out must return -1 before lookup"),
                |_, _, _| panic!("null out must return -1 before lookup"),
            );
        assert_eq!(result, -1);

        let mut slot3 = 0;
        let result = sub_5346e0_upgrade(
            &items,
            "alpha",
            Some(&mut slot3),
            0x100,
            || panic!("hit must not call miss"),
            |_, _| 0x44,
            |_| panic!("hit must not add"),
            |_, _, _| panic!("hit must not copy"),
        );
        assert_eq!(result, 0);
        assert_eq!(slot3, 0x44);
    }

    #[test]
    fn upgrade7_sub_52fe80_this_and_source_file_error() {
        let names = vec!["a".to_string(), "b".to_string()];
        let pre_args = Cell::new(0);
        let load_calls = RefCell::new(Vec::new());
        let errors = RefCell::new(Vec::new());
        let result = sub_52fe80_upgrade(
            1,
            0xCAFE,
            &names,
            "\\nfs4\\frontend\\Textsys.c",
            |this| pre_args.set(this),
            || "C:\\root\\".to_string(),
            |edx, path| {
                load_calls.borrow_mut().push((edx, path.to_string()));
                0
            },
            |code, source, line| {
                errors.borrow_mut().push((code, source.to_string(), line));
            },
        );
        assert_eq!(result, 0);
        assert_eq!(pre_args.get(), 0xCAFE);
        assert_eq!(load_calls.borrow()[0], (0, "C:\\root\\text.b".to_string()));
        assert_eq!(errors.borrow()[0], (7, "Textsys.c".to_string(), 52));
        assert_ne!(errors.borrow()[0].1, "text.b".to_string());

        let mut pre = 0;
        let result = sub_52fe80_upgrade(
            1,
            5,
            &names,
            "plain.c",
            |this| pre = this,
            || "C:\\root\\".to_string(),
            |_, _| 77,
            |_, _, _| panic!("nonzero handle must not log an error"),
        );
        assert_eq!(result, 77);
        assert_eq!(pre, 5);

        let result = sub_52fe80_upgrade(
            1,
            7,
            &names,
            "plain.c",
            |_| {},
            || "C:\\root\\".to_string(),
            |_, _| 0,
            |code, source, line| assert_eq!((code, source, line), (7, "plain.c", 52)),
        );
        assert_eq!(result, 0);
    }

    #[test]
    fn upgrade7_sub_546540_duplicate_handle_args_and_order() {
        let mut state = Sub546540UpgradeState::default();
        let log = RefCell::new(Vec::new());
        let process_calls = Cell::new(0);
        sub_546540_upgrade(
            &mut state,
            0x7777,
            || {
                log.borrow_mut().push("tid".to_string());
                123
            },
            || {
                process_calls.set(process_calls.get() + 1);
                log.borrow_mut().push("proc".to_string());
                if process_calls.get() == 1 {
                    0x1111
                } else {
                    0x2222
                }
            },
            || {
                log.borrow_mut().push("thread".to_string());
                0x3333
            },
            |source_process, source_thread, target_process, target, access, inherit, options| {
                log.borrow_mut().push("dup".to_string());
                assert_eq!(source_process, 0x1111);
                assert_eq!(source_thread, 0x3333);
                assert_eq!(target_process, 0x2222);
                assert_eq!((access, inherit, options), (0, false, 2));
                *target = 0x456;
                1
            },
            |this| {
                log.borrow_mut().push("alloc".to_string());
                assert_eq!(this, 0x7777);
                0x9000
            },
        );
        assert_eq!(state.tid_9e6ca4, 123);
        assert_eq!(state.hthread_9e6ca0, 0x456);
        assert_eq!(state.critical_5c3a24, 0x9000);
        assert_eq!(state.flag_9e6ca8, 1);
        assert_eq!(
            *log.borrow(),
            vec!["tid", "proc", "thread", "proc", "dup", "alloc"]
        );
        assert_eq!(process_calls.get(), 2);

        sub_546540_upgrade::<
            fn() -> u32,
            fn() -> u32,
            fn() -> u32,
            fn(u32, u32, u32, &mut i32, u32, bool, u32) -> i32,
            fn(u32) -> i32,
        >(
            &mut state,
            1,
            || panic!("second call must return before tid"),
            || panic!("second call must return before process"),
            || panic!("second call must return before thread"),
            |_, _, _, _, _, _, _| panic!("second call must return before dup"),
            |_| panic!("second call must return before alloc"),
        );
        assert_eq!(state.hthread_9e6ca0, 0x456);
    }

    #[test]
    fn upgrade7_sub_54f100_walks_window_chain_and_preserves_entry_eax() {
        let log = RefCell::new(Vec::new());
        let mut count = 2;
        let result = sub_54f100_upgrade(
            30,
            3,
            4,
            &mut count,
            0x55,
            |which, value| log.borrow_mut().push(format!("spi:{which}:{value}")),
            |arg, _, _, _| {
                log.borrow_mut().push(format!("dc:{arg}"));
                111
            },
            |handle| log.borrow_mut().push(format!("each:{handle}")),
            |current| match current {
                0 => (10, 222),
                10 => (30, 333),
                other => panic!("unexpected window {other}"),
            },
            || panic!("count 2 must not unregister"),
        );
        assert_eq!(result, 333);
        assert_eq!(count, 1);
        assert_eq!(
            *log.borrow(),
            vec!["spi:17:3", "spi:86:4", "dc:1126", "each:0", "each:10"]
        );

        let log2 = RefCell::new(Vec::new());
        let mut count = 1;
        let result = sub_54f100_upgrade(
            30,
            0,
            0,
            &mut count,
            0,
            |_, _| {},
            |_, _, _, _| 0,
            |_| {},
            |current| if current == 0 { (30, 444) } else { panic!() },
            || {
                log2.borrow_mut().push("unreg".to_string());
                555
            },
        );
        assert_eq!(result, 555);
        assert_eq!(count, 0);
        assert_eq!(*log2.borrow(), vec!["unreg"]);

        let mut count = 2;
        let result = sub_54f100_upgrade(
            0,
            0,
            0,
            &mut count,
            0x555,
            |_, _| panic!("no hwnd means no SPI"),
            |_, _, _, _| panic!("no hwnd means no dc"),
            |_| panic!("no hwnd means no window iteration"),
            |_| panic!("no hwnd means no next window"),
            || panic!("count 2 must not unregister"),
        );
        assert_eq!(result, 0x555);
        assert_eq!(count, 1);
    }

    #[test]
    fn upgrade7_sub_5465a0_create_thread_parameter_block_and_lock() {
        let mut init_flag = 0;
        let mut record = Sub5465a0UpgradeRecord::default();
        let record_ptr = &mut record as *mut Sub5465a0UpgradeRecord as u32;
        let log = RefCell::new(Vec::new());
        let alive_calls = Cell::new(0);
        let result = sub_5465a0_upgrade(
            &mut init_flag,
            0xAAAA,
            4096,
            1,
            &mut record,
            || log.borrow_mut().push("enter".to_string()),
            || log.borrow_mut().push("init".to_string()),
            |stack, start, param, flags, thread_id| {
                log.borrow_mut().push("create".to_string());
                assert_eq!(stack, 4096);
                assert_eq!(start, 0x0054_64F0);
                assert_eq!(param[0], 0);
                assert_eq!(param[1], record_ptr);
                assert_eq!(param[2], 0xAAAA);
                assert_eq!(param[3], 0);
                assert_eq!(flags, 4);
                *thread_id = 0x77;
                0x1234
            },
            || log.borrow_mut().push("leave".to_string()),
            |thread_record, a2| {
                log.borrow_mut().push("setup".to_string());
                assert_eq!(a2, 4096);
                assert_eq!(thread_record.slots[0], 0x1234);
            },
            |handle| {
                assert_eq!(handle, 0x1234);
                log.borrow_mut().push("resume".to_string());
            },
            |handle| {
                assert_eq!(handle, 0x1234);
                alive_calls.set(alive_calls.get() + 1);
                alive_calls.get() == 1
            },
            |millis, alertable| {
                assert_eq!((millis, alertable), (1, true));
                log.borrow_mut().push("sleep".to_string());
            },
        );
        assert_eq!(result, 0x1234);
        assert_eq!(init_flag, 1);
        assert_eq!(record.slots, [0x1234, 4096, 1, 0, 0x77]);
        assert_eq!(
            *log.borrow(),
            vec!["enter", "init", "create", "setup", "resume", "sleep", "leave"]
        );

        let mut flag = 1;
        let mut failed = Sub5465a0UpgradeRecord::default();
        let failed_log = RefCell::new(Vec::new());
        let result = sub_5465a0_upgrade(
            &mut flag,
            1,
            2,
            3,
            &mut failed,
            || failed_log.borrow_mut().push("enter".to_string()),
            || panic!("initialized flag must skip 546540"),
            |_, _, _, _, _| 0,
            || failed_log.borrow_mut().push("leave".to_string()),
            |_, _| panic!("failed create must not setup"),
            |_| panic!("failed create must not resume"),
            |_| panic!("failed create must not wait"),
            |_, _| panic!("failed create must not sleep"),
        );
        assert_eq!(result, 0);
        assert_eq!(failed.slots, [0; 5]);
        assert_eq!(*failed_log.borrow(), vec!["enter", "leave"]);
    }

    #[test]
    fn upgrade7_sub_46ea10_returns_count_17_selector_and_clears_stride() {
        let mut state = Sub46ea10UpgradeState::with_table();
        state.table.fill(7);
        state.table[1] = 9;
        state.count = 3;
        state.slots[0] = 0x1111;
        state.flags[0] = 8;
        let calls = RefCell::new(Vec::new());
        let mut invoke = |selector: usize, object: u32, argument: u32| {
            calls.borrow_mut().push((selector, object, argument));
            100
        };
        let result = sub_46ea10_upgrade(&mut state, 16, &mut invoke);
        assert_eq!(result, 3);
        assert_eq!(*calls.borrow(), vec![(0, 0x1111, 2)]);
        assert_eq!(state.table[0], 0);
        assert_eq!(state.table[34], 0);
        assert_eq!(state.table[34 * 29], 0);
        assert_eq!(state.table[1], 9);
        assert_eq!(state.table[2], 7);

        calls.borrow_mut().clear();
        assert_eq!(sub_46ea10_upgrade(&mut state, 3, &mut invoke), 3);
        assert!(calls.borrow().is_empty());
        state.slots[3] = 0xABC;
        state.flags[3] = 0;
        assert_eq!(sub_46ea10_upgrade(&mut state, 3, &mut invoke), 51);
        assert!(calls.borrow().is_empty());
        state.flags[3] = 8;
        state.table.fill(7);
        assert_eq!(sub_46ea10_upgrade(&mut state, 3, &mut invoke), 29);
        assert_eq!(*calls.borrow(), vec![(3, 0xABC, 2)]);
        assert_eq!(state.table[0], 0);
        assert_eq!(state.table[34 * 29], 0);
        assert_eq!(sub_46ea10_upgrade(&mut state, 17, &mut invoke), 17);

        let mut empty = Sub46ea10UpgradeState::with_table();
        empty.count = -2;
        let mut no_invoke = |_: usize, _: u32, _: u32| panic!("no slot invocations");
        assert_eq!(sub_46ea10_upgrade(&mut empty, 16, &mut no_invoke), 0);
    }

    #[test]
    fn upgrade7_sub_421440_handle_ids_and_finish_bundle() {
        let mut state = Sub421440UpgradeState::default();
        let log = RefCell::new(Vec::new());
        let ids = RefCell::new(Vec::new());
        let step_a_calls = Cell::new(0);
        let result = sub_421440_upgrade(
            &mut state,
            1,
            || log.borrow_mut().push("init".to_string()),
            |id| {
                ids.borrow_mut().push(id);
                match id {
                    0xAB => 11,
                    0xDE => 22,
                    0xDF => 33,
                    0x32E => 44,
                    0x2FD => 55,
                    other => panic!("unexpected handle id {other:#x}"),
                }
            },
            |eax, edx, ebx, stack| {
                log.borrow_mut()
                    .push(format!("begin:{eax}:{edx}:{ebx}:{stack}"));
            },
            |eax| {
                assert_eq!(eax, 1);
                step_a_calls.set(step_a_calls.get() + 1);
            },
            || panic!("mode 1 must not call 492760"),
            || {
                log.borrow_mut().push("door".to_string());
                0x99
            },
            |door, initial| {
                log.borrow_mut().push(format!("notify:{door}:{initial}"));
            },
            |low, second, eax, ebx, stack| {
                assert_eq!((*low, *second), (22, 44));
                assert_eq!((eax, ebx), (2, 2));
                assert_eq!(stack, [0, 0, 0, 0x0042_1130]);
                *low = 222;
                *second = 444;
                77
            },
        );
        assert_eq!(result, 77);
        assert_eq!(*ids.borrow(), vec![0xAB, 0xDE, 0xDF, 0x32E, 0x2FD]);
        assert_eq!(step_a_calls.get(), 15);
        assert_eq!(state.flag_5cea60, 1);
        assert_eq!(state.qword_low, 222);
        assert_eq!(state.qword_high, 33);
        assert_eq!(state.dword_5ceba0, 444);
        assert_eq!(state.dword_5ceba4, 55);
        assert_eq!(
            *log.borrow(),
            vec![
                "init".to_string(),
                "begin:1:11:1000:0".to_string(),
                "door".to_string(),
                "notify:153:11".to_string()
            ]
        );

        let mut state2 = Sub421440UpgradeState {
            flag_5cea5c: 1,
            ..Sub421440UpgradeState::default()
        };
        let step_b_calls = Cell::new(0);
        let result = sub_421440_upgrade(
            &mut state2,
            0,
            || panic!("flag 5cea5c != 0 must skip 4216e0"),
            |_| 1,
            |_, _, _, _| {},
            |_| panic!("mode 0 must not call 5113e0"),
            || step_b_calls.set(step_b_calls.get() + 1),
            || 0,
            |_, _| {},
            |_, _, _, _, _| 9,
        );
        assert_eq!(result, 9);
        assert_eq!(step_b_calls.get(), 15);
    }

    #[test]
    fn upgrade7_sub_452c20_buffers_and_classification_edges() {
        let elements = RefCell::new(Vec::new());
        let result = sub_452c20_upgrade(
            7,
            9,
            |second, items| {
                assert_eq!(*second, 9);
                items[12] = 2;
                items[13] = 10;
                items[14] = 20;
                1
            },
            |first, second, counts| {
                assert_eq!((*first, *second), (7, 9));
                counts[2] = 0;
                counts[3] = 7;
                1
            },
            |element, buffer| {
                elements.borrow_mut().push(element);
                buffer[0] = if element == 10 { 42 } else { 7 };
                element
            },
            |value| value == 42,
        );
        assert_eq!(result, 7);
        assert_eq!(*elements.borrow(), vec![10, 20]);

        let result = sub_452c20_upgrade(
            7,
            9,
            |_, items| {
                items[12] = 1;
                items[13] = 10;
                1
            },
            |_, _, counts| {
                counts[2] = -1;
                1
            },
            |_, buffer| {
                buffer[0] = 42;
                0
            },
            |value| value == 42,
        );
        assert_eq!(result, -1);

        let result = sub_452c20_upgrade(
            7,
            9,
            |_, items| {
                items[12] = 1;
                items[13] = 10;
                1
            },
            |_, _, counts| {
                counts[2] = 1;
                1
            },
            |_, buffer| {
                buffer[0] = 42;
                0
            },
            |value| value == 42,
        );
        assert_eq!(result, -1);

        let result = sub_452c20_upgrade(
            7,
            9,
            |_, _| 1,
            |_, _, _| 0,
            |_, _| panic!("decode must not run after load failure"),
            |_| panic!("classify must not run after load failure"),
        );
        assert_eq!(result, -1);
    }

    #[test]
    fn upgrade7_sub_451380_base_entry_and_release_after_commit() {
        let mut entry = [7u32, 8];
        let present_log = RefCell::new(Vec::new());
        let commit_log = RefCell::new(Vec::new());
        let releases = Cell::new(0);
        let result = sub_451380_upgrade(
            1,
            Some(7),
            Some(8),
            false,
            &mut entry,
            |kind, i| {
                assert_eq!(kind, 1);
                present_log.borrow_mut().push(i);
                i <= 3
            },
            |kind, i| {
                commit_log.borrow_mut().push((kind, i));
                1
            },
            || releases.set(releases.get() + 1),
            |_| panic!("keyed lookup must not use the fallback"),
        );
        assert_eq!(result, 1);
        assert_eq!(entry[0], 0);
        assert_eq!(*present_log.borrow(), vec![1, 2, 3, 4]);
        assert_eq!(*commit_log.borrow(), vec![(1, 1)]);
        assert_eq!(releases.get(), 1);

        let mut entry = [7u32, 8];
        let releases = Cell::new(0);
        let present_log = RefCell::new(Vec::new());
        let result = sub_451380_upgrade(
            1,
            Some(7),
            Some(8),
            false,
            &mut entry,
            |_, i| {
                present_log.borrow_mut().push(i);
                i == 1
            },
            |_, _| 0,
            || releases.set(releases.get() + 1),
            |_| panic!(),
        );
        assert_eq!(result, 0);
        assert_eq!(releases.get(), 1);
        assert_eq!(entry[0], 0);

        let mut entry = [7u32, 8];
        let releases = Cell::new(0);
        let result = sub_451380_upgrade(
            1,
            None,
            None,
            false,
            &mut entry,
            |_, _| panic!("no-key path must not scan"),
            |_, _| panic!("no-key path must not commit"),
            || releases.set(releases.get() + 1),
            |kind| {
                assert_eq!(kind, 1);
                0x77
            },
        );
        assert_eq!(result, 0x77);
        assert_eq!(releases.get(), 1);

        let mut entry = [7u32, 8];
        let result = sub_451380_upgrade(
            2,
            Some(7),
            Some(8),
            true,
            &mut entry,
            |_, _| panic!("single-field second key must return before scanning"),
            |_, _| panic!(),
            || panic!(),
            |_| panic!(),
        );
        assert_eq!(result, 0);
    }

    #[test]
    fn upgrade7_sub_474640_start_zero_delays_and_five_sorts() {
        let mut state = Sub474640UpgradeState::default();
        let visits = RefCell::new(Vec::new());
        let delays = RefCell::new(Vec::new());
        let sorts = RefCell::new(Vec::new());
        let sequence = [10, 11, 20, 21];
        let value_index = Cell::new(0);
        let result = sub_474640_upgrade(
            &mut state,
            103,
            100,
            |i| {
                visits.borrow_mut().push(i);
                i == 0 || i == 2
            },
            |_| 0,
            |_| {
                let value = sequence[value_index.get()];
                value_index.set(value_index.get() + 1);
                value
            },
            |address, count| delays.borrow_mut().push((address, count)),
            |bucket, count, base, size, comparator| {
                sorts
                    .borrow_mut()
                    .push((bucket, count, base, size, comparator));
            },
        );
        assert_eq!(result, 2);
        assert_eq!(*visits.borrow(), vec![0, 1, 2]);
        assert_eq!(*delays.borrow(), vec![(0x68_A5C0, 1000), (0x68_A9A8, 20)]);
        assert_eq!(state.counts[0], 2);
        assert_eq!(state.counts[1], 2);
        assert_eq!(state.by_class[1], vec![10, 20]);
        assert_eq!(state.total[1..3], [11, 21]);
        assert_eq!(
            *sorts.borrow(),
            vec![
                (0, 2, 0x68_A5C0, 4, 0x0047_4500),
                (1, 2, 0x68_A688, 4, 0x0047_4500),
                (2, 0, 0x68_A750, 4, 0x0047_4500),
                (3, 0, 0x68_A818, 4, 0x0047_4500),
                (4, 0, 0x68_A8E0, 4, 0x0047_4500),
            ]
        );

        let mut empty = Sub474640UpgradeState::default();
        let delays = Cell::new(0);
        let sorts = Cell::new(0);
        let result = sub_474640_upgrade(
            &mut empty,
            100,
            200,
            |_| panic!("non-positive span must not filter"),
            |_| panic!("non-positive span must not classify"),
            |_| panic!("non-positive span must not read values"),
            |_, _| delays.set(delays.get() + 1),
            |_, _, _, _, _| sorts.set(sorts.get() + 1),
        );
        assert_eq!(result, 0);
        assert_eq!(delays.get(), 2);
        assert_eq!(sorts.get(), 5);
    }

    #[test]
    fn upgrade7_sub_47c2c0_signed_count_and_alloc_arguments() {
        let mut state = Sub47c2c0UpgradeState {
            ptr_field140: Some(0x999),
            ..Sub47c2c0UpgradeState::default()
        };
        let calls = RefCell::new(Vec::new());
        let result = sub_47c2c0_upgrade(
            &mut state,
            0x2000,
            3,
            1000,
            |phase, eax, ecx, ebx, edx| {
                calls.borrow_mut().push((phase, eax, ecx, ebx, edx));
            },
            |arg| {
                assert_eq!(arg, 0x180);
                0x5000
            },
            |old| assert_eq!(old, 0x999),
            |eax, size, ebx| {
                assert_eq!((eax, size, ebx), (0x0059_486C, 48, 0));
                0x7000
            },
            |_| panic!("count 3 uses no fallback name"),
            |owner| {
                assert_eq!(owner, 0x2000);
                77
            },
        );
        assert_eq!(result, 77);
        assert_eq!(state.count_field100, 3);
        assert_eq!(state.deadline_68c634, 2280);
        assert_eq!(state.record_68c638, 0x5000);
        assert_eq!(state.ptr_field140, Some(0x7000));
        assert_eq!(
            state.entries,
            vec![
                Sub47c2c0UpgradeEntry {
                    ptr: 0x5004,
                    byte4: 0
                },
                Sub47c2c0UpgradeEntry {
                    ptr: 0x5044,
                    byte4: 0
                },
                Sub47c2c0UpgradeEntry {
                    ptr: 0x5084,
                    byte4: 0
                },
            ]
        );
        assert_eq!(
            *calls.borrow(),
            vec![(1, 1, 0x0047_C270, 1, 0x7C_4B30), (2, 0, 0, 0, 0)]
        );

        let mut fallback = Sub47c2c0UpgradeState::default();
        let result = sub_47c2c0_upgrade(
            &mut fallback,
            1,
            0,
            1000,
            |_, _, _, _, _| {},
            |_| 0x6000,
            |_| panic!("no old pointer to free"),
            |eax, size, ebx| {
                assert_eq!((eax, size, ebx), (0x0059_486D, 24, 0));
                0x8000
            },
            |id| {
                assert_eq!(id, 0x2F3);
                0xBEEF
            },
            |_| 5,
        );
        assert_eq!(result, 5);
        assert_eq!(fallback.count_field100, 1);
        assert_eq!(fallback.fallback_label, Some(0xBEEF));
        assert_eq!(fallback.ptr_field140, Some(0x8000));

        let mut negative = Sub47c2c0UpgradeState::default();
        let result = sub_47c2c0_upgrade(
            &mut negative,
            1,
            -1,
            1000,
            |_, _, _, _, _| {},
            |_| 0x6000,
            |_| panic!(),
            |eax, size, ebx| {
                assert_eq!((eax, size, ebx), (0x0059_486C, 0, 0));
                0x9000
            },
            |_| panic!("negative count is not the zero fallback"),
            |_| 3,
        );
        assert_eq!(result, 3);
        assert_eq!(negative.count_field100, -1);
        assert!(negative.entries.is_empty());
        assert_eq!(negative.fallback_label, None);
    }

    #[test]
    fn upgrade7_sub_523fa0_packet_header_payload_and_call_arguments() {
        let mut table = vec![0u32; 16];
        table[5] = 0x1000;
        table[7] = 0x2000;
        let log = RefCell::new(Vec::new());
        sub_523fa0_upgrade(
            true,
            2,
            5,
            true,
            5,
            9,
            &table,
            |eax, edx, ebx| {
                assert_eq!((eax, ebx), (90, 0));
                log.borrow_mut().push(format!("phase:{edx}"));
            },
            |src, payload, ebx| {
                assert_eq!(ebx, 0xB0);
                log.borrow_mut().push(format!("fill:{src:X}"));
                payload.fill(src as u8);
            },
            |eax, packet, ebx| {
                assert_eq!((eax, ebx), (0, 0xB2));
                assert_eq!(packet[0], 15);
                log.borrow_mut()
                    .push(format!("send:{}:{:X}", packet[1], packet[2]));
            },
            |eax, packet, ebx| {
                assert_eq!((eax, ebx), (0, 0xB2));
                assert_eq!(packet[0], 15);
                log.borrow_mut().push(format!("other:{}", packet[1]));
            },
        );
        assert_eq!(
            *log.borrow(),
            vec![
                "phase:34",
                "fill:121C",
                "send:5:1C",
                "fill:121C",
                "other:5",
                "send:5:1C",
                "fill:221C",
                "other:7",
                "send:7:1C",
                "phase:35",
            ]
        );
    }

    #[test]
    fn upgrade7_sub_575b80_lock_and_wait_loop() {
        let mut state = Sub575b80UpgradeState {
            lock_5c79b0: 0,
            other_5c79a8: 0,
            slots_a11eb0: vec![0x77],
        };
        let log = RefCell::new(Vec::new());
        let waits = Cell::new(0);
        let result = sub_575b80_upgrade(
            &mut state,
            0,
            0xCAFE,
            |this| {
                assert_eq!(this, 0xCAFE);
                log.borrow_mut().push("create".to_string());
                0x9000
            },
            |lock| {
                assert_eq!(lock, 0x9000);
                log.borrow_mut().push("enter".to_string());
            },
            |lock| {
                assert_eq!(lock, 0x9000);
                log.borrow_mut().push("leave".to_string());
            },
            |index| {
                assert_eq!(index, 0);
                true
            },
            |index, mode| {
                assert_eq!((index, mode), (0, 4));
                log.borrow_mut().push("mark".to_string());
            },
            |argument| {
                assert_eq!(argument, 1);
                waits.set(waits.get() + 1);
                log.borrow_mut().push("wait".to_string());
                if waits.get() == 1 {
                    0x77
                } else {
                    0
                }
            },
            |old| {
                assert_eq!(old, 0x77);
                log.borrow_mut().push("free".to_string());
                1
            },
            |lock| {
                assert_eq!(lock, 0x9000);
                log.borrow_mut().push("destroy".to_string());
                0x555
            },
        );
        assert_eq!(result, 0x555);
        assert_eq!(state.lock_5c79b0, 0);
        assert_eq!(
            *log.borrow(),
            vec!["create", "enter", "mark", "leave", "wait", "wait", "free", "destroy"]
        );

        let mut invalid = Sub575b80UpgradeState {
            lock_5c79b0: 0x9000,
            other_5c79a8: 1,
            slots_a11eb0: vec![0],
        };
        let invalid_log = RefCell::new(Vec::new());
        let result = sub_575b80_upgrade(
            &mut invalid,
            0,
            0,
            |_| panic!("existing lock must not be recreated"),
            |_| invalid_log.borrow_mut().push("enter".to_string()),
            |_| invalid_log.borrow_mut().push("leave".to_string()),
            |_| false,
            |_, _| panic!("invalid slot must not be marked"),
            |_| panic!(),
            |_| panic!(),
            |_| panic!("other users keep the lock alive"),
        );
        assert_eq!(result, 0);
        assert_eq!(invalid.lock_5c79b0, 0x9000);
        assert_eq!(*invalid_log.borrow(), vec!["enter", "leave"]);
    }

    #[test]
    fn upgrade7_sub_5265a0_random_uses_64_and_global_store() {
        let mut out = 0;
        let random_args = RefCell::new(Vec::new());
        let create_args = RefCell::new(Vec::new());
        let result = sub_5265a0_upgrade(
            0x40,
            1,
            0x1234,
            |eax, edx| {
                random_args.borrow_mut().push((eax, edx));
                0x0000_0002_0000_0007u64 as i64
            },
            |global, note, ecx, stack| {
                create_args.borrow_mut().push((global, note, ecx, stack));
                0x77
            },
            &mut out,
        );
        assert_eq!(result, 0x77);
        assert_eq!(out, 0x77);
        assert_eq!(*random_args.borrow(), vec![(64, 1)]);
        assert_eq!(*create_args.borrow(), vec![(0x1234, 66, 127, 64)]);

        let result = sub_5265a0_upgrade(
            0x40,
            8,
            0x1234,
            |eax, edx| {
                assert_eq!((eax, edx), (64, 8));
                3
            },
            |global, note, ecx, stack| {
                assert_eq!((global, note, ecx, stack), (0x1234, 73, 127, 64));
                5
            },
            &mut out,
        );
        assert_eq!(result, 5);
        assert_eq!(out, 5);

        let result = sub_5265a0_upgrade(
            0x31,
            5,
            0x10,
            |_, _| panic!("0x31 must not call the random helper"),
            |global, note, ecx, stack| {
                assert_eq!((global, note, ecx, stack), (0x10, 53, 127, 64));
                9
            },
            &mut out,
        );
        assert_eq!(result, 9);
        let _ = sub_5265a0_upgrade(
            0x20,
            0,
            0x10,
            |_, _| panic!(),
            |_, note, _, _| {
                assert_eq!(note, 32);
                0
            },
            &mut out,
        );
        let _ = sub_5265a0_upgrade(
            100,
            0,
            0x10,
            |_, _| panic!(),
            |_, note, _, _| {
                assert_eq!(note, 100);
                0
            },
            &mut out,
        );
    }

    #[test]
    fn upgrade7_sub_566998_writes_ini_bytes_and_fallback_esi() {
        let seen = RefCell::new(Vec::new());
        let path = sub_566998_upgrade(
            |max| {
                assert_eq!(max, 0x104);
                b"C:\\games\\nfs4.exe".to_vec()
            },
            |path| {
                seen.borrow_mut().push(path.to_vec());
                true
            },
            |_| panic!("accepted path must not call fallback"),
        );
        assert_eq!(path, b"C:\\games\\nfs4.ini\0".to_vec());
        assert_eq!(seen.borrow()[0], b"C:\\games\\nfs4.ini\0".to_vec());

        let fallback = RefCell::new(None);
        let path = sub_566998_upgrade(
            |_| b"C:\\games\\nfs4.exe".to_vec(),
            |_| false,
            |argument| {
                fallback.borrow_mut().replace(argument);
            },
        );
        assert_eq!(*fallback.borrow(), Some(0x0059_A704));
        assert_eq!(path, b"C:\\games\\nfs4.ini\0".to_vec());

        let fallback = RefCell::new(None);
        let path = sub_566998_upgrade(
            |_| b"C:\\games\\run".to_vec(),
            |_| panic!("no dot means no try"),
            |argument| {
                fallback.borrow_mut().replace(argument);
            },
        );
        assert_eq!(*fallback.borrow(), Some(0x0059_A704));
        assert_eq!(path, b"C:\\games\\run".to_vec());

        let fallback = RefCell::new(None);
        let path = sub_566998_upgrade(
            |_| b"C:\\a.b\\run".to_vec(),
            |_| panic!("backslash before dot means no try"),
            |argument| {
                fallback.borrow_mut().replace(argument);
            },
        );
        assert_eq!(*fallback.borrow(), Some(0x0059_A704));
        assert_eq!(path, b"C:\\a.b\\run".to_vec());
    }

    #[test]
    fn upgrade7_sub_558360_open_spawn_and_close_contract() {
        let mut state = Sub558360UpgradeState::default();
        let log = RefCell::new(Vec::new());
        let pump_calls = Cell::new(0);
        let result = sub_558360_upgrade(
            &mut state,
            0xAA,
            0xBB,
            [1, 2, 3],
            0xCC,
            "ServerName",
            0x9000,
            |a1, ebx| {
                assert_eq!((a1, ebx), (0xAA, 0xBB));
                log.borrow_mut().push("open".to_string());
                (77, 0xEE)
            },
            |lock| {
                assert_eq!(lock, 0x9000);
                log.borrow_mut().push("enter".to_string());
            },
            |lock| {
                assert_eq!(lock, 0x9000);
                log.borrow_mut().push("leave".to_string());
            },
            |eax, edx, ebx, ecx, stack| {
                assert_eq!(
                    (eax, edx, ebx, ecx, stack),
                    (0x0055_8190, 0, 1, -1, 0x009E_D390)
                );
                log.borrow_mut().push("spawn".to_string());
                1
            },
            |state| {
                log.borrow_mut().push("pump".to_string());
                pump_calls.set(pump_calls.get() + 1);
                if pump_calls.get() == 1 {
                    assert_eq!((state.result_9ed3a8, state.flag_9ed3a4), (0, 0));
                } else {
                    state.flag_9ed3a4 = 1;
                }
            },
            |socket| {
                assert_eq!(socket, 77);
                log.borrow_mut().push("close".to_string());
            },
        );
        assert_eq!(result, 0);
        assert_eq!(state.socket_9ed3ac, 77);
        assert_eq!(state.port_9ed3b0, 0xEE);
        assert_eq!(state.packet.word_9ed3c2, 0x0200);
        assert_eq!(state.packet.word_9ed3c4, 0xBE08);
        assert_eq!(state.packet.word_9ed402, 0x0100);
        assert_eq!(&state.packet.name[..10], b"ServerName");
        assert!(state.packet.name[10..].iter().all(|&byte| byte == 0));
        assert_eq!(state.packet.values, [1, 2, 3]);
        assert_eq!(
            *log.borrow(),
            vec!["open", "enter", "spawn", "leave", "pump", "pump", "close"]
        );

        let mut failed = Sub558360UpgradeState::default();
        let result = sub_558360_upgrade(
            &mut failed,
            0,
            0,
            [0; 3],
            0,
            "",
            0,
            |_, _| (-1, 0),
            |_| panic!(),
            |_| panic!(),
            |_, _, _, _, _| panic!(),
            |_| panic!(),
            |_| panic!(),
        );
        assert_eq!(result, 0);

        let mut already = Sub558360UpgradeState {
            result_9ed3a8: 0x33,
            ..Sub558360UpgradeState::default()
        };
        let result = sub_558360_upgrade(
            &mut already,
            0,
            0,
            [0; 3],
            0,
            "",
            0,
            |_, _| panic!("nonzero result returns before open"),
            |_| panic!(),
            |_| panic!(),
            |_, _, _, _, _| panic!(),
            |_| panic!(),
            |_| panic!(),
        );
        assert_eq!(result, 0x33);
    }

    #[test]
    fn upgrade7_sub_44aea0_walk_contract_and_missing_return() {
        let mut state = Sub44aea0UpgradeState {
            mode_2508: 1,
            ..Sub44aea0UpgradeState::default()
        };
        let miss_log = RefCell::new(Vec::new());
        let apply_log = RefCell::new(Vec::new());
        let outcome = sub_44aea0_upgrade(
            &mut state,
            0x1000,
            2,
            0,
            0.5,
            0,
            9,
            Some(0xE4),
            10,
            [10, 20, 30],
            99,
            0x777,
            2.0,
            |owner, a2, initial, a4| {
                assert_eq!((owner, a2), (0x1000, 2));
                assert_eq!(initial.to_bits(), 0x3E38_51EC);
                assert_eq!(a4, 0.5);
                (0.3, 0.7)
            },
            |field0, a2| miss_log.borrow_mut().push((field0, a2)),
            |zero, v13, v12, a3, field748| {
                apply_log.borrow_mut().push((zero, v13, v12, a3, field748));
            },
            |index| {
                assert_eq!(index, 8784);
                0x55
            },
        );
        assert_eq!(outcome, Sub44aea0UpgradeOutcome::Present(0x55));
        assert_eq!(*miss_log.borrow(), vec![(0x777, 2)]);
        let apply = apply_log.borrow()[0];
        assert_eq!(apply.0, 0);
        assert!((apply.1 - 0.7).abs() < 1e-6);
        assert!((apply.2 - 0.3).abs() < 1e-6);
        assert_eq!((apply.3, apply.4), (0, 99));
        assert_eq!(state.mode_2508, 0);
        assert_eq!(state.temperature_2560, 0x55);
        assert_eq!(state.stored_2512, [10, 20, 30]);

        let mut state2 = Sub44aea0UpgradeState::default();
        let apply2 = RefCell::new(None);
        let outcome = sub_44aea0_upgrade(
            &mut state2,
            0x1000,
            2,
            2,
            0.5,
            0,
            9,
            Some(0xFF),
            10,
            [1, 2, 3],
            99,
            0x777,
            2.0,
            |_, _, _, _| (0.1, 0.2),
            |_, _| panic!("mode 0 match must not call 539950"),
            |zero, v13, v12, a3, field748| {
                apply2.borrow_mut().replace((zero, v13, v12, a3, field748));
            },
            |_| 0x66,
        );
        assert_eq!(outcome, Sub44aea0UpgradeOutcome::Present(0x66));
        let apply = apply2.borrow().unwrap();
        assert_eq!(apply.0, 0);
        assert_eq!(apply.1, 1.0);
        assert!((apply.2 - 0.2).abs() < 1e-6);
        assert_eq!(apply.3, 2);
        assert_eq!(apply.4, 99);

        let mut state3 = Sub44aea0UpgradeState {
            mode_2508: 0,
            temperature_2560: 9,
            stored_2512: [0; 3],
        };
        let miss = RefCell::new(Vec::new());
        let outcome = sub_44aea0_upgrade(
            &mut state3,
            0x1005,
            2,
            0,
            0.5,
            0,
            9,
            None,
            10,
            [0; 3],
            0,
            0x777,
            2.0,
            |_, _, _, _| (0.1, 0.2),
            |field0, a2| miss.borrow_mut().push((field0, a2)),
            |_, _, _, _, _| panic!("missing path must not apply"),
            |_| panic!("missing path must not index the table"),
        );
        assert_eq!(
            outcome,
            Sub44aea0UpgradeOutcome::Missing(((0x1005u32 + 2) & 0xFF) as u8)
        );
        assert_eq!(*miss.borrow(), vec![(0x777, 2)]);
        assert_eq!(state3.mode_2508, 0);
        assert_eq!(state3.temperature_2560, 0);
    }

    #[test]
    fn upgrade7_sub_420c30_mci_ready_and_mode_state_machine() {
        let mut state = Sub420c30UpgradeState::default();
        let commands = RefCell::new(Vec::new());
        let result = sub_420c30_upgrade(
            &mut state,
            1000,
            true,
            |command, text, buffer| {
                commands.borrow_mut().push((command, text.to_string()));
                if command == 0 {
                    buffer[..5].copy_from_slice(b"false");
                }
                0
            },
            |expected, buffer| {
                assert_eq!(expected, "true");
                assert_eq!(&buffer[..5], b"false");
                7
            },
            || panic!(),
            |_| panic!(),
        );
        assert_eq!(result, 7);
        assert_eq!(
            *commands.borrow(),
            vec![(0, "status cdaudio ready".to_string())]
        );
        assert_eq!(state.retry_5ceb94, 1);
        assert_eq!(state.flag_5cea68, 1);
        let result = sub_420c30_upgrade(
            &mut state,
            1000,
            true,
            |_, _, _| panic!(),
            |_, _| panic!(),
            || panic!(),
            |_| panic!(),
        );
        assert_eq!(result, 0);
        assert_eq!(state.retry_5ceb94, 2);

        let mut single = Sub420c30UpgradeState {
            current_5adcf0: 0x1234,
            ..Sub420c30UpgradeState::default()
        };
        let commands = RefCell::new(Vec::new());
        let result = sub_420c30_upgrade(
            &mut single,
            3000,
            false,
            |command, text, buffer| {
                commands.borrow_mut().push((command, text.to_string()));
                match command {
                    0 => buffer[..5].copy_from_slice(b"true\0"),
                    1 => buffer[..8].copy_from_slice(b"stopped\0"),
                    _ => panic!(),
                }
                0
            },
            |expected, buffer| match expected {
                "true" => {
                    assert_eq!(&buffer[..5], b"true\0");
                    0
                }
                "stopped" => {
                    assert_eq!(&buffer[..8], b"stopped\0");
                    0
                }
                _ => panic!(),
            },
            || panic!(),
            |current| {
                assert_eq!(current, 0x1234);
                99
            },
        );
        assert_eq!(result, 99);
        assert_eq!(single.last_tick_5cea54, 192);
        assert_eq!(single.flag_5cea70, 0);
        assert_eq!(single.flag_5adcec, 1);
        assert_eq!(single.flag_5cea6c, 0);
        assert_eq!(
            *commands.borrow(),
            vec![
                (0, "status cdaudio ready".to_string()),
                (1, "status cdaudio mode".to_string())
            ]
        );

        let mut mismatch = Sub420c30UpgradeState::default();
        let result = sub_420c30_upgrade(
            &mut mismatch,
            3000,
            false,
            |command, _, buffer| {
                assert_eq!(command, 0);
                buffer[..3].copy_from_slice(b"bad");
                0
            },
            |expected, _| {
                assert_eq!(expected, "true");
                3
            },
            || 88,
            |_| panic!(),
        );
        assert_eq!(result, 88);
        assert_eq!(mismatch.flag_5cea6c, 1);

        let mut started = Sub420c30UpgradeState {
            flag_5cea60: 1,
            ..Sub420c30UpgradeState::default()
        };
        let result = sub_420c30_upgrade(
            &mut started,
            1000,
            false,
            |_, _, _| panic!(),
            |_, _| panic!(),
            || panic!(),
            |_| panic!(),
        );
        assert_eq!(result, 64);
    }

    #[test]
    fn upgrade7_sub_486500_replay_branch_scan_cap_and_refresh_tail() {
        let log = RefCell::new(Vec::new());
        let next_items = RefCell::new(vec![101i32, 0]);
        let final_calls = Cell::new(0);
        let result = sub_486500_upgrade(
            "rp4",
            || {
                log.borrow_mut().push("prev".to_string());
                5
            },
            || log.borrow_mut().push("begin".to_string()),
            |eax, argument| {
                assert_eq!(eax, 1);
                log.borrow_mut().push(format!("prefix:{argument}"));
                "C:\\root\\".to_string()
            },
            |path| {
                assert_eq!(path, "C:\\root\\replay.rp4");
                true
            },
            |id| {
                assert_eq!(id, 0x376);
                "ATARI".to_string()
            },
            |path, name| {
                assert_eq!((path, name), ("C:\\root\\replay.rp4", "ATARI"));
                log.borrow_mut().push("replay".to_string());
            },
            |pattern| {
                assert_eq!(pattern, "C:\\root\\Saves\\*.rp4");
                log.borrow_mut().push("scan".to_string());
                100
            },
            || {
                let mut items = next_items.borrow_mut();
                items.remove(0)
            },
            |handle, index| {
                log.borrow_mut().push(format!("item:{handle}:{index}"));
            },
            || {
                final_calls.set(final_calls.get() + 1);
                if final_calls.get() == 1 {
                    7
                } else {
                    4
                }
            },
            |argument| {
                assert_eq!(argument, 4);
                log.borrow_mut().push("refresh".to_string());
                88
            },
        );
        assert_eq!(result, 88);
        assert_eq!(
            *log.borrow(),
            vec![
                "prev",
                "begin",
                "prefix:rp4",
                "replay",
                "prefix:rp4",
                "scan",
                "item:100:0",
                "item:101:1",
                "refresh",
            ]
        );

        let seen = Cell::new(0usize);
        let next = Cell::new(1i32);
        let result = sub_486500_upgrade(
            "gst",
            || 0,
            || {},
            |_, _| "X\\".to_string(),
            |_| panic!("not rp4"),
            |_| panic!("not rp4"),
            |_, _| panic!("not rp4"),
            |pattern| {
                assert_eq!(pattern, "X\\Saves\\*.gst");
                1
            },
            || {
                next.set(next.get() + 1);
                next.get()
            },
            |_, index| {
                assert_eq!(index, seen.get());
                seen.set(seen.get() + 1);
            },
            || 0,
            |_| panic!("zero final count must not refresh"),
        );
        assert_eq!(result, 0);
        assert_eq!(seen.get(), 200);
    }

    #[test]
    fn upgrade7_sub_438610_make_handle_438c30_args_and_tail_mode() {
        let mut state = Sub438610UpgradeState {
            dword_7c4bec: 1,
            dword_7c4ce4: 4,
            ..Sub438610UpgradeState::default()
        };
        let log = RefCell::new(Vec::new());
        let result = sub_438610_upgrade(
            &mut state,
            || {
                log.borrow_mut().push("start".to_string());
                11
            },
            |eax| {
                assert_eq!(eax, 0x0059_28E3);
                log.borrow_mut().push("make".to_string());
                0x123
            },
            |handle| {
                assert_eq!(handle, 0x123);
                log.borrow_mut().push("attach".to_string());
                22
            },
            |name, eax, edx| {
                log.borrow_mut().push(format!("{name}:{eax}:{edx}"));
                0
            },
            |mode| {
                assert_eq!(mode, 4);
                log.borrow_mut().push("tail".to_string());
                99
            },
        );
        assert_eq!(result, 99);
        assert_eq!(state.dword_655a48, 0x1234);
        assert_eq!(state.dword_64f3c0, 1);
        assert_eq!(
            *log.borrow(),
            vec![
                "start",
                "make",
                "attach",
                "438BD0:0:0",
                "438C30:1:16",
                "438C30:2:32",
                "437E80:0:0",
                "438250:0:0",
                "438B00:0:0",
                "432F00:0:0",
                "43DB00:0:0",
                "439C10:0:0",
                "tail",
            ]
        );

        let mut state2 = Sub438610UpgradeState {
            dword_7c4bec: 0,
            dword_7c4ce4: 10,
            dword_7c4cfc: 1,
            ..Sub438610UpgradeState::default()
        };
        let calls = RefCell::new(Vec::new());
        let result = sub_438610_upgrade(
            &mut state2,
            || 1,
            |_| 2,
            |handle| {
                assert_eq!(handle, 2);
                3
            },
            |name, eax, edx| {
                calls.borrow_mut().push((name, eax, edx));
                0
            },
            |mode| {
                assert_eq!(mode, 10);
                0
            },
        );
        assert_eq!(result, 0);
        assert_eq!(state2.dword_64f3c0, 0);
        assert_eq!(calls.borrow()[1], ("438C30", 0, 0x10));
        assert_eq!(calls.borrow()[2], ("438C30", 3, 0x10));

        let mut early = Sub438610UpgradeState {
            dword_82581c: 1,
            ..Sub438610UpgradeState::default()
        };
        let result = sub_438610_upgrade(
            &mut early,
            || 11,
            |_| panic!("nonzero 82581c returns after start"),
            |_| panic!(),
            |_, _, _| panic!(),
            |_| panic!(),
        );
        assert_eq!(result, 11);
        assert_eq!(early.dword_655a48, 0x1234);
    }

    #[test]
    fn upgrade7_sub_45f990_full_call_skeleton_and_mode_branches() {
        let env = Sub45f990Env {
            mode_7c4bec: 2,
            is_multiplayer: false,
            field10: 572 << 16,
            word_68172c: 1,
            d_681722: 0x0002_0000,
            d_681724: 0x0005_0030,
            d_681726: 0x0001_0000,
            d_681728: 0x0007_0000,
            d_68172a: 0x000D_0000,
            d_68172e: 0x0006_0040,
            d_681734: 0x000E_0000,
            d_681738: 0x0004_0020,
            d_68173e: 0x000C_0000,
            d_681742: 0x0003_0010,
            d_681748: 0x000B_0000,
            d_681752: 0x0009_0000,
        };
        let called = RefCell::new(Vec::new());
        let outcome = sub_45f990_upgrade(
            &env,
            || panic!(),
            || panic!(),
            || called.borrow_mut().push("45e640".to_string()),
            |y| called.borrow_mut().push(format!("4603d0:{y}")),
            || called.borrow_mut().push("45f440".to_string()),
        );
        assert_eq!(outcome.result, 0);
        assert_eq!(outcome.dword_681720, 372);
        assert_eq!(
            *called.borrow(),
            vec!["4603d0:372".to_string(), "45f440".to_string()]
        );
        let events = &outcome.events;
        assert_eq!(events.len(), 19);
        assert_eq!(events[0].name, "49F990");
        assert_eq!(
            (events[0].eax, events[0].edx, events[0].ebx, events[0].ecx),
            (0x681898, 0x21C, 3, 0)
        );
        assert_eq!(events[0].stack, [0, -7104]);
        assert_eq!((events[1].eax, events[1].edx, events[1].ebx), (11, 388, 3));
        assert_eq!((events[2].eax, events[2].edx, events[2].ebx), (12, 404, 4));
        assert_eq!((events[3].eax, events[3].edx, events[3].ebx), (13, 420, 5));
        assert_eq!((events[4].eax, events[4].edx, events[4].ebx), (14, 436, 6));
        assert_eq!(
            (
                events[5].name,
                events[5].eax,
                events[5].edx,
                events[5].ebx,
                events[5].ecx,
                events[5].stack
            ),
            ("5374F0", 374, 12, 3, 6, [-16_772_823, -16_772_823])
        );
        assert_eq!(
            (
                events[6].eax,
                events[6].edx,
                events[6].ebx,
                events[6].ecx,
                events[6].stack
            ),
            (372, 12, 373, 6, [-16_773_029, -16_773_029])
        );
        assert_eq!(
            (
                events[7].eax,
                events[7].edx,
                events[7].ebx,
                events[7].ecx,
                events[7].stack
            ),
            (373, 12, 374, 6, [-16_777_208, -16_777_208])
        );
        assert_eq!(
            (
                events[8].eax,
                events[8].edx,
                events[8].ebx,
                events[8].ecx,
                events[8].stack
            ),
            (374, 12, 375, 6, [-16_764_581, -16_764_581])
        );
        assert_eq!(
            (
                events[9].name,
                events[9].eax,
                events[9].edx,
                events[9].ebx,
                events[9].ecx
            ),
            ("45FD10", 647, 119, 339, 120)
        );
        assert_eq!(
            (
                events[10].name,
                events[10].eax,
                events[10].edx,
                events[10].ebx,
                events[10].ecx
            ),
            ("45FD10", 647, 270, 339, 120)
        );
        assert_eq!(
            (events[11].name, events[11].eax, events[11].edx),
            ("45FC90", 736, 272)
        );
        assert_eq!(
            (
                events[12].name,
                events[12].eax,
                events[12].edx,
                events[12].ebx
            ),
            ("536A10", 9, 638, 261)
        );
        assert_eq!(events[13].name, "45FCC0");
        assert_eq!(
            (
                events[14].name,
                events[14].eax,
                events[14].edx,
                events[14].ebx
            ),
            ("44F9B0", 647, 270, 339)
        );
        assert_eq!(
            (
                events[15].name,
                events[15].eax,
                events[15].edx,
                events[15].ebx
            ),
            ("44FAA0", 0x681808, 647, 394)
        );
        assert_eq!((events[16].name, events[16].eax), ("53AFD0", 372));
        assert_eq!((events[17].name, events[17].eax), ("4603D0", 372));
        assert_eq!(events[18].name, "45F440");

        let low_env = Sub45f990Env {
            mode_7c4bec: 1,
            ..Sub45f990Env::default()
        };
        let low = sub_45f990_upgrade(
            &low_env,
            || panic!(),
            || panic!(),
            || panic!(),
            |_| panic!(),
            || panic!(),
        );
        assert_eq!(low.result, 0);
        assert_eq!(low.events.len(), 1);

        let no_word = Sub45f990Env {
            mode_7c4bec: 2,
            field10: 600 << 16,
            word_68172c: 0,
            ..Sub45f990Env::default()
        };
        let e640 = Cell::new(0);
        let cleared = sub_45f990_upgrade(
            &no_word,
            || panic!(),
            || panic!(),
            || e640.set(e640.get() + 1),
            |y| assert_eq!(y, 400),
            || {},
        );
        assert_eq!(cleared.result, 0);
        assert_eq!(cleared.dword_681720, 400);
        assert_eq!(e640.get(), 1);
        let names: Vec<&str> = cleared.events.iter().map(|event| event.name).collect();
        assert_eq!(
            names,
            vec!["49F990", "45E640", "536A10", "536A10", "4603D0", "45F440"]
        );

        let multi = Sub45f990Env {
            mode_7c4bec: 2,
            is_multiplayer: true,
            ..Sub45f990Env::default()
        };
        let paused = sub_45f990_upgrade(
            &multi,
            || true,
            || 55,
            || panic!(),
            |_| panic!(),
            || panic!(),
        );
        assert_eq!(paused.result, 55);
        assert_eq!(
            paused
                .events
                .iter()
                .map(|event| event.name)
                .collect::<Vec<_>>(),
            vec!["49F990", "492550"]
        );
        let not_paused = sub_45f990_upgrade(
            &multi,
            || false,
            || panic!(),
            || panic!(),
            |_| panic!(),
            || panic!(),
        );
        assert_eq!(not_paused.result, 0);
        assert_eq!(not_paused.events.len(), 2);
    }
}
