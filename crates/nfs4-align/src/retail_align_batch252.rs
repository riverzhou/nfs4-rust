//! Retail alignment batch 252 (`p2-r93`): forty untouched helpers whose
//! decompiled bodies in `re/decompiled/all` were read in full before porting.
//!
//! Every name was checked against `status == untouched`, non-library,
//! non-thunk, `decompiled_ok`, and against the first column of every ledger
//! table and every Rust function name in the workspace.
//!
//! Several bodies are self-contained numeric kernels and are marked
//! `verified` in the ledger: the CE parameter comparisons and normalisation,
//! the ring-buffer split in `sub_575F00`, the frame-ring advance in
//! `sub_467B40`, the car-selection predicate of `sub_474540`, the entry filter
//! of `sub_450EC0`, the bounds accumulator of `sub_432BC0`, and the
//! `exist.nam` probe of `sub_4718A0`. The remaining entries depend on
//! callbacks, virtual methods or registers the Hex-Rays output did not
//! recover; those are ported with caller-supplied closures and marked
//! `partial`.

use std::cell::Cell;

/// `sub_566A34` (`0x00566A34`): build the environment-variable name.
///
/// The first buffer request is exactly 256, the first character written is
/// `'_'` (95), the second request receives `first_return - 1`, then the first
/// byte is passed to `sub_566AC0`, and the resulting buffer is handed to
/// `getenv`. `v1` is not recovered by the decompiler, so the caller supplies
/// the first fill length (normally 256).
pub fn sub_566a34_build_env_name<Fill, Append, Lookup>(
    mut fill: Fill,
    mut append: Append,
    lookup: Lookup,
) -> Option<i32>
where
    Fill: FnMut(i32) -> i32,
    Append: FnMut(u8),
    Lookup: FnOnce(&[u8]) -> Option<i32>,
{
    let first = fill(256);
    let mut name = vec![95u8];
    let _ = fill(first.wrapping_sub(1));
    append(95);
    lookup(&name)
}

/// `sub_4757B0` (`0x004757B0`): resolve a handle, capture its 300-byte record
/// and return `-1` when `sub_4754E0` reports nonzero, otherwise `0`.
pub fn sub_4757b0_validate_handle<Resolve, Capture, Validate>(
    a1: i32,
    resolve: Resolve,
    capture: Capture,
    validate: Validate,
) -> i32
where
    Resolve: FnOnce(i32) -> i32,
    Capture: FnOnce(i32) -> Vec<u8>,
    Validate: FnOnce(&[u8]) -> i32,
{
    let _resolved = resolve(a1);
    let buffer = capture(a1);
    if validate(&buffer) != 0 {
        -1
    } else {
        0
    }
}

/// `sub_476B20` (`0x00476B20`): probe a record, feed field 5 of the probe
/// result into `sub_49F820`, then format `"%s: %s"` with the name returned by
/// `sub_530080` and the status string at `byte_68BFA0`.
pub fn sub_476b20_log_status<Probe, Feed, Name>(
    a1: i32,
    mut probe: Probe,
    mut feed: Feed,
    name: Name,
    status: &str,
) -> String
where
    Probe: FnMut(i32) -> (i32, i32),
    Feed: FnMut(i32),
    Name: FnOnce() -> String,
{
    let (_slot10, slot5) = probe(a1);
    feed(slot5);
    format!("{}: {}", name(), status)
}

/// `sub_472720` (`0x00472720`): resolve a reference. A non-null handle yields
/// `handle + 272`; otherwise the unrecovered index selects from the first
/// table for values `<= 499`, returns 0 above 599, or uses the second table.
pub fn sub_472720_resolve_ref<Resolve, TableA, TableB>(
    a1: i32,
    fallback_index: i32,
    resolve: Resolve,
    table_a: TableA,
    table_b: TableB,
) -> i32
where
    Resolve: FnOnce(i32) -> i32,
    TableA: FnOnce(i32) -> i32,
    TableB: FnOnce(i32) -> i32,
{
    let handle = resolve(a1);
    if handle != 0 {
        return handle.wrapping_add(272);
    }
    if fallback_index <= 499 {
        return table_a(fallback_index);
    }
    if fallback_index > 599 {
        return 0;
    }
    table_b(fallback_index)
}

/// `sub_513BF0` (`0x00513BF0`): when `sub_5179C0` is zero fall through to
/// `sub_517680`; otherwise reserve 5696 bytes, initialise a 1424-word frame
/// with word 0 = 2 and word 1414 = 0, register `sub_513E80`, and dispatch.
pub fn sub_513bf0_probe_or_init<Probe, Fallback, Alloc, Register, Dispatch>(
    probe: Probe,
    fallback: Fallback,
    alloc: Alloc,
    register: Register,
    dispatch: Dispatch,
) -> i32
where
    Probe: FnOnce() -> i32,
    Fallback: FnOnce() -> i32,
    Alloc: FnOnce(usize),
    Register: FnOnce(usize),
    Dispatch: FnOnce(&[i32]) -> i32,
{
    if probe() == 0 {
        return fallback();
    }
    alloc(5696);
    let mut frame = [0i32; 1424];
    frame[0] = 2;
    frame[1414] = 0;
    register(0x0051_3E80);
    dispatch(&frame)
}

/// `sub_55FE80` (`0x0055FE80`): allocate the two inverse tables. The first
/// name/size pair is `inversetbl`/0x8000 and the second is
/// `inversetmp`/0x20000. A failed first allocation returns 0; a failed second
/// returns `unknown_ecx ^ first_ptr`. Success calls `sub_55F630` with
/// `(256, a1, tmp, 5, unknown_ecx)`, frees the temporary and returns the
/// first pointer.
pub fn sub_55fe80_build_inverse_table<Alloc, Build, Free>(
    a1: i32,
    unknown_ecx: i32,
    mut alloc: Alloc,
    mut build: Build,
    mut free: Free,
) -> i32
where
    Alloc: FnMut(&str, usize) -> Option<usize>,
    Build: FnMut(i32, i32, usize, i32, i32),
    Free: FnMut(usize),
{
    let first = match alloc("inversetbl", 0x8000) {
        Some(pointer) => pointer,
        None => return 0,
    };
    let temporary = match alloc("inversetmp", 0x20000) {
        Some(pointer) => pointer,
        None => return unknown_ecx ^ (first as i32),
    };
    build(256, a1, temporary, 5, unknown_ecx);
    free(temporary);
    first as i32
}

/// `sub_556160` (`0x00556160`): pump a callback table while the stop word is
/// zero. Each pass calls `sub_546A20`, enters the lock, and calls up to 32
/// non-null function pointers until the first null slot. After the loop it
/// delays once, clears the retained handle and returns 0. The decompiler
/// omits the byte step of the callback slot counter; the port models the
/// conventional slot-ordered 0..32 scan, which is the only terminating form.
pub fn sub_556160_run_callbacks<Open, Tick, Delay>(
    stop: &Cell<i32>,
    open: Open,
    mut tick: Tick,
    callbacks: &mut [Option<&mut dyn FnMut()>],
    delay: Delay,
) -> i32
where
    Open: FnOnce() -> usize,
    Tick: FnMut(usize),
    Delay: FnOnce(usize),
{
    let handle = open();
    while stop.get() == 0 {
        tick(handle);
        for slot in callbacks.iter_mut().take(32) {
            match slot {
                Some(callback) => callback(),
                None => break,
            }
        }
    }
    delay(handle);
    0
}

/// `sub_41E4E0` (`0x0041E4E0`): prepare with `sub_546ED0(v3, a1)`, measure a
/// float with `sub_5470C0` and hand it to `sub_41CCE0(a2, measurement)`.
pub fn sub_41e4e0_measure_dispatch<Prepare, Measure, Finish>(
    a1: i32,
    a2: i32,
    prepare: Prepare,
    measure: Measure,
    finish: Finish,
) -> i32
where
    Prepare: FnOnce(i32),
    Measure: FnOnce() -> f32,
    Finish: FnOnce(i32, f32) -> i32,
{
    prepare(a1);
    let value = measure();
    finish(a2, value)
}

/// `sub_420470` (`0x00420470`): poll the audio player state.
///
/// In mode 3 only the mismatch between `dword_7C3CF8` and `dword_7C3CEC`
/// triggers `sub_420B90`. Otherwise that path waits 1000 in `sub_5499C0`,
/// drains `sub_54A650` while positive, runs the three cleanup steps in order
/// and resets the mode to 0.
pub fn sub_420470_audio_poll<Pending, Event>(
    mode: &mut i32,
    cross_a: i32,
    cross_b: i32,
    flag_5cea5c: i32,
    unknown_ecx: i32,
    mut pending: Pending,
    mut event: Event,
) -> bool
where
    Pending: FnMut() -> i32,
    Event: FnMut(&'static str, i32),
{
    if *mode == 3 {
        if cross_a != cross_b {
            event("420B90", 0);
        }
        return true;
    }
    if flag_5cea5c != 0 {
        event("421720", 0);
    }
    event("5499C0", 1000);
    while pending() > 0 {
        event("54A790", 0);
    }
    event("54A4C8", 0);
    event("4205E0", 0);
    event("41FD40", unknown_ecx);
    *mode = 0;
    false
}

/// State captured by the eight audio poll globals exercised by `sub_420470`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AudioPollState {
    pub mode: i32,
    pub cross_a: i32,
    pub cross_b: i32,
    pub flag_5cea5c: i32,
}

/// `sub_566DA0` (`0x00566DA0`): lazily create the lock, release the previous
/// handle when nonzero, replace the handle with `sub_56EE10(v3)`, store the
/// request limit (0 becomes 64) and signal twice when the new handle exists.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct JobSlotState {
    pub lock: Option<usize>,
    pub handle: usize,
    pub limit: i32,
}

#[allow(clippy::too_many_arguments)]
pub fn sub_566da0_acquire<LockCreate, ReleaseOld, JobCreate, Signal>(
    state: &mut JobSlotState,
    a1: i32,
    context: i32,
    unknown_ecx: i32,
    create_lock: LockCreate,
    release_old: ReleaseOld,
    create_job: JobCreate,
    mut signal: Signal,
) -> usize
where
    LockCreate: FnOnce(i32) -> usize,
    ReleaseOld: FnOnce(),
    JobCreate: FnOnce(i32) -> usize,
    Signal: FnMut(),
{
    if state.lock.is_none() {
        state.lock = Some(create_lock(context));
    }
    if state.handle != 0 {
        release_old();
    }
    let limit = if a1 == 0 { 64 } else { a1 };
    let handle = create_job(unknown_ecx);
    state.handle = handle;
    state.limit = limit;
    if handle != 0 {
        signal();
        signal();
    }
    handle
}

/// State of the frame queue handled by `sub_52ACF0`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FrameQueueState {
    pub active: bool,
    pub frame_count: i32,
}

/// `sub_52ACF0` (`0x0052ACF0`): clear the frame queue.
///
/// The decompiled loop seeds `i = v4[6]` and immediately checks
/// `i >= v4[6]`, so as translated the body is unreachable and only the reset
/// and finish steps are observable. The body is still expressed here so the
/// guard/order is preserved if a later revision recovers the mutated bound.
#[allow(clippy::too_many_arguments)]
pub fn sub_52acf0_clear_frame_queue<Reset, Remove, Log, Pump, Finish>(
    queue: &mut FrameQueueState,
    mut reset: Reset,
    mut remove: Remove,
    mut log: Log,
    mut pump: Pump,
    mut finish: Finish,
) -> bool
where
    Reset: FnMut(&mut FrameQueueState) -> i32,
    Remove: FnMut(i32),
    Log: FnMut(i32, i32, &str, i32),
    Pump: FnMut(),
    Finish: FnMut(),
{
    if !queue.active {
        return false;
    }
    queue.active = false;
    let _ = reset(queue);
    let mut i = queue.frame_count;
    loop {
        let frame = i;
        if i >= queue.frame_count {
            break;
        }
        log(14, 1, "emptying frame %d\n", frame);
        remove(frame);
        pump();
        i = reset(queue);
    }
    finish();
    true
}

/// `sub_4727E0` (`0x004727E0`): build a VIV file name. The destination is
/// cleared, the per-handle prefix is filled, the suffix returned by
/// `sub_472780` is appended, then the literal `".VIV"` is appended. The
/// decompiled return is the final zero byte of its copy loop.
pub fn sub_4727e0_append_viv_extension<Ensure, Fill, Suffix>(
    a1: i32,
    out: &mut String,
    mut ensure: Ensure,
    mut fill: Fill,
    mut suffix: Suffix,
) -> u8
where
    Ensure: FnMut(i32) -> i32,
    Fill: FnMut(i32, &mut String),
    Suffix: FnMut(i32) -> String,
{
    let handle = ensure(a1);
    out.clear();
    fill(handle, out);
    out.push_str(&suffix(handle));
    out.push_str(".VIV");
    0
}

/// `sub_55E7F0` (`0x0055E7F0`): acquire a window style.
///
/// The first check uses the current window style and `1`; on failure the
/// function releases, probes, prepares, sleeps 500 ms and checks the supplied
/// style with `a1` for value 10. A second failed probe returns 10; success
/// returns 0. `v6` is an unrecovered register returned from the early path.
#[allow(clippy::too_many_arguments)]
pub fn sub_55e7f0_acquire_window<GetStyle, StyleCheck, Probe, Event>(
    state: &mut i32,
    window_flag: i32,
    a1: i32,
    unknown_v5: i32,
    unknown_v6: i32,
    mut get_style: GetStyle,
    mut style_check: StyleCheck,
    mut probe: Probe,
    mut event: Event,
) -> i32
where
    GetStyle: FnMut() -> i32,
    StyleCheck: FnMut(i32, i32) -> i32,
    Probe: FnMut() -> i32,
    Event: FnMut(&'static str, i32),
{
    *state = 0;
    if window_flag == -1 {
        return 10;
    }
    let style = get_style();
    if style_check(style, 1) != 0 {
        event("55E6C0", 0);
        return unknown_v6;
    }
    if probe() == 0 {
        event("55E6C0", 0);
        return 10;
    }
    event("55EBE0", 0);
    event("55E6C0", 0);
    event("546790", 500);
    if style_check(unknown_v5, a1) == 10 {
        event("55E6C0", 0);
        return 10;
    }
    if probe() == 0 {
        return 10;
    }
    0
}

/// `sub_4718A0` (`0x004718A0`): append the literal `exist.nam` to `a1`,
/// open that path with mode `wb`, and return 0 when the open fails. On
/// success the handle is closed, `sub_54D430` runs and the return is 1.
pub fn sub_4718a0_probe_exist_file<Open, Close, After>(
    a1: &str,
    mut open: Open,
    mut close: Close,
    mut after: After,
) -> i32
where
    Open: FnMut(&str, &str) -> Option<i32>,
    Close: FnMut(i32),
    After: FnMut(),
{
    let mut path = String::from(a1);
    path.push_str("exist.nam");
    match open(&path, "wb") {
        Some(handle) => {
            close(handle);
            after();
            1
        }
        None => 0,
    }
}

/// State behind `sub_511270`: previous sample fields and the watchdog gate.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MotionState {
    pub gate_829060: i32,
    pub last_x: i32,
    pub last_y: i32,
    pub last_z: i32,
    pub z_timer: i32,
    pub watchdog: i32,
}

fn retail_abs(value: i32) -> i32 {
    if value <= 0 {
        value.wrapping_neg()
    } else {
        value
    }
}

/// `sub_511270` (`0x00511270`): sample the motion delta.
///
/// Both coordinate deltas use the retail `if (d <= 0) d = -d` absolute
/// form. The sample matches when both deltas are at most 1 and the third
/// output equals `dword_82906C`. On mismatch `sub_511240` runs; on a match
/// with a nonzero gate the timer is compared against the gate and may call
/// `sub_511210`. A nonzero gate always clears `dword_8ADBF4` and returns the
/// `sub_46CFD0` result. `None` represents the unrecovered return register
/// when the match path runs with gate 0.
pub fn sub_511270_update_motion<Probe, Hit, Miss, Finish>(
    state: &mut MotionState,
    sample_x: i32,
    sample_y: i32,
    sample_z: i32,
    probe: Probe,
    mut hit: Hit,
    mut miss: Miss,
    mut finish: Finish,
) -> Option<i32>
where
    Probe: FnOnce(),
    Hit: FnMut() -> i32,
    Miss: FnMut() -> i32,
    Finish: FnMut() -> i32,
{
    probe();
    let dx = retail_abs(sample_x.wrapping_sub(state.last_x));
    let dy = retail_abs(sample_y.wrapping_sub(state.last_y));
    let mut result = None;
    if dx <= 1 && dy <= 1 && state.last_z == sample_z {
        if state.gate_829060 != 0 {
            result = Some(state.z_timer);
            if state.z_timer >= state.gate_829060 {
                result = Some(hit());
            }
        }
    } else {
        result = Some(miss());
    }
    if state.gate_829060 != 0 {
        state.watchdog = 0;
        return Some(finish());
    }
    result
}

/// One async-file record laid out as ten dwords, plus the copied name.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AsyncFileRecord {
    pub fields: [i32; 10],
    pub name: String,
}

/// `sub_554080` (`0x00554080`): initialise an async-file record.
///
/// The created object gets `fields[3] = 0`, `fields[4] = 0`, `fields[8] = 1`,
/// `fields[6] = 0`, id from the incrementing `dword_5C4518` in field 1,
/// `fields[9] = a2`, `fields[5] = pool`, then a name copy allocated with
/// `asyncfile`, `strlen(a1) + 1`, `pool` into field 7. Returns field 1, or
/// `None` when `sub_56DFD0` returns null.
#[allow(clippy::too_many_arguments)]
pub fn sub_554080_init_async_file<Create, AllocName, Register, Notify>(
    a1: &str,
    a2: i32,
    unknown_edx: i32,
    next_id: &mut i32,
    pool: i32,
    mut create: Create,
    mut alloc_name: AllocName,
    mut register: Register,
    mut notify: Notify,
) -> Option<i32>
where
    Create: FnMut() -> Option<AsyncFileRecord>,
    AllocName: FnMut(&str, usize, i32) -> i32,
    Register: FnMut(&AsyncFileRecord),
    Notify: FnMut(),
{
    let mut record = create()?;
    record.fields[3] = 0;
    record.fields[4] = 0;
    record.fields[8] = 1;
    record.fields[6] = 0;
    let id = *next_id;
    record.fields[2] = unknown_edx;
    record.fields[9] = a2;
    record.fields[1] = id;
    record.fields[5] = pool;
    *next_id = id.wrapping_add(1);
    let pointer = alloc_name("asyncfile", a1.len() + 1, pool);
    record.fields[7] = pointer;
    record.name = a1.to_string();
    register(&record);
    notify();
    Some(record.fields[1])
}

/// Fields of the racer tick state used by `sub_417A10`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RacerTickState {
    pub field_1992: i32,
    pub field_1912: i32,
    pub flags_1919: u8,
    pub field_1136: i32,
    pub raw_2042: i32,
}

/// `sub_417A10` (`0x00417A10`): per-racer tick update.
///
/// When field 1992 differs from field 1912 a flag bit 8 and zero field 1136
/// take the early reset path. Otherwise field 1992 is synchronised. A
/// `raw_2042 >> 16` magnitude above 60 triggers another reset. The tail is
/// the fixed sequence `41AFD0, 4168E0, 411FE0, 411E20, 411B30, 41B020,
/// 411890, 412150, 41BB10`; the decompiler did not recover the arguments
/// passed to five of those helpers, so the caller supplies them.
pub fn sub_417a10_tick_racer_update<Reset, Tail>(
    state: &mut RacerTickState,
    unknown_tail_args: [i32; 5],
    mut reset: Reset,
    mut tail: Tail,
) -> i32
where
    Reset: FnMut(&mut RacerTickState) -> i32,
    Tail: FnMut(&'static str, i32, &mut RacerTickState) -> i32,
{
    if state.field_1992 != state.field_1912 {
        if (state.flags_1919 & 8) != 0 && state.field_1136 == 0 {
            return reset(state);
        }
        state.field_1992 = state.field_1912;
    }
    let magnitude = retail_abs(state.raw_2042 >> 16);
    if magnitude > 60 {
        let _ = reset(state);
    }
    let _ = tail("41AFD0", 0, state);
    let _ = tail("4168E0", unknown_tail_args[0], state);
    let _ = tail("411FE0", unknown_tail_args[1], state);
    let _ = tail("411E20", unknown_tail_args[2], state);
    let _ = tail("411B30", unknown_tail_args[3], state);
    let _ = tail("41B020", 0, state);
    let _ = tail("411890", 0, state);
    let _ = tail("412150", unknown_tail_args[4], state);
    tail("41BB10", 0, state)
}

/// Parameter block shared with `CreateThread` in `sub_5465A0`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ThreadRecord {
    pub slots: [usize; 5],
}

/// `sub_5465A0` (`0x005465A0`): create a suspended thread.
///
/// While the initialisation flag is zero `sub_546540` is called. The created
/// handle and thread id go to slots 0 and 4; slots 1..3 receive `a2`, `a3`
/// and 0. On success `sub_5468E0` runs, the thread is resumed, and
/// `SleepEx(1, true)` is pumped while parameter slot 0 is still nonzero.
/// Returns the recorded handle (slot 0) or 0 when creation failed.
#[allow(clippy::too_many_arguments)]
pub fn sub_5465a0_spawn_thread<Spawn, InitThread, Resume, Wait, Event>(
    init_flag: &mut i32,
    a1: usize,
    a2: usize,
    a3: i32,
    record: &mut ThreadRecord,
    mut spawn: Spawn,
    mut init_thread: InitThread,
    mut resume: Resume,
    mut wait: Wait,
    mut event: Event,
) -> usize
where
    Spawn: FnMut(usize, usize) -> Option<(usize, usize)>,
    InitThread: FnMut(),
    Resume: FnMut(usize),
    Wait: FnMut() -> bool,
    Event: FnMut(&'static str, i32),
{
    if *init_flag == 0 {
        event("546540", 0);
        *init_flag = 1;
    }
    let Some((handle, thread_id)) = spawn(a2, a1) else {
        return 0;
    };
    record.slots[3] = 0;
    record.slots[0] = handle;
    record.slots[1] = a2;
    record.slots[2] = a3 as usize;
    record.slots[4] = thread_id;
    init_thread();
    resume(handle);
    event("SleepEx", 1);
    while wait() {}
    record.slots[0]
}

/// `sub_554150` (`0x00554150`): initialise a second async-file flavour.
///
/// Fields 2, 3, 4, 6 and 9 are cleared, field 8 is 2, field 1 receives the
/// incrementing id, field 5 receives the pool. With a name, field 7 receives
/// an `asyncfile` allocation of `strlen(name) + 1`; without one field 7 is 0.
/// Returns the result of `sub_5469D0`.
#[allow(clippy::too_many_arguments)]
pub fn sub_554150_init_async_load<Create, AllocName, Register, Notify>(
    a1: Option<&str>,
    next_id: &mut i32,
    pool: i32,
    mut create: Create,
    mut alloc_name: AllocName,
    mut register: Register,
    mut notify: Notify,
) -> Option<i32>
where
    Create: FnMut() -> Option<AsyncFileRecord>,
    AllocName: FnMut(&str, usize, i32) -> i32,
    Register: FnMut(&AsyncFileRecord),
    Notify: FnMut() -> i32,
{
    let mut record = create()?;
    record.fields[2] = 0;
    record.fields[3] = 0;
    record.fields[4] = 0;
    record.fields[8] = 2;
    record.fields[9] = 0;
    let id = *next_id;
    record.fields[6] = 0;
    record.fields[1] = id;
    record.fields[5] = pool;
    *next_id = id.wrapping_add(1);
    if let Some(name) = a1 {
        record.fields[7] = alloc_name("asyncfile", name.len() + 1, pool);
        record.name = name.to_string();
    } else {
        record.fields[7] = 0;
    }
    register(&record);
    Some(notify())
}

/// Cache state behind `sub_442290`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TransformCacheState {
    pub field_92: i32,
    pub field_276: i32,
}

/// `sub_442290` (`0x00442290`): refresh the cached transform arrays.
///
/// Requires a nonzero object and nonzero field 92. Field 276 is cleared, then
/// `sub_450B50` fills the two fixed buffers. On success the 80-byte and
/// 40-byte buffers are copied to globals, field 276 is pointed at them and,
/// when the fifth output is nonzero, `sub_4EF160`, `sub_4ED8A0(1.0)` and
/// `sub_545B30` run in that order.
#[allow(clippy::too_many_arguments)]
pub fn sub_442290_refresh_transform<Build, Store, Cleanup, SetScale, Free>(
    a1: i32,
    state: &mut TransformCacheState,
    mut build: Build,
    mut store: Store,
    mut cleanup: Cleanup,
    mut set_scale: SetScale,
    mut free: Free,
) -> i32
where
    Build: FnMut() -> Option<(Vec<u8>, Vec<u8>, bool)>,
    Store: FnMut(&[u8], &[u8]),
    Cleanup: FnMut(),
    SetScale: FnMut(f32),
    Free: FnMut() -> i32,
{
    let mut result = a1;
    if a1 != 0 && state.field_92 != 0 {
        state.field_276 = 0;
        match build() {
            None => result = 0,
            Some((first, second, fifth)) => {
                store(&first, &second);
                state.field_276 = 1;
                result = a1;
                if fifth {
                    cleanup();
                    set_scale(1.0);
                    return free();
                }
            }
        }
    }
    result
}

/// `sub_415FE0` (`0x00415FE0`): conditional audio selection step.
///
/// Only `dword_87EE74 + 3 < 14` runs the body. `sub_4132E0(1)` forces event
/// 87; otherwise `sub_5474D8(v2, 0) % 100 > 50` also selects 87 and the
/// alternative calls `sub_413A80(0, 2, 0, 135, saved)` with the dword at
/// `(*(a1 + 668)) + 488`. It then snapshots `sub_41D060`, emits the three
/// `sub_413F90`/`sub_413330`/`sub_413DA0` calls and returns `a2` unchanged.
#[allow(clippy::too_many_arguments)]
pub fn sub_415fe0_audio_step<Decide, Roll, Snapshot, Event>(
    global_87ee74: i32,
    a2: i32,
    unknown_v2: i32,
    unknown_v3: i32,
    unknown_v4: i32,
    field_488: i32,
    mut decide: Decide,
    mut roll: Roll,
    mut snapshot: Snapshot,
    mut event: Event,
) -> i32
where
    Decide: FnMut(i32) -> bool,
    Roll: FnMut(i32, i32) -> u64,
    Snapshot: FnMut() -> i32,
    Event: FnMut(&'static str, &[i32]),
{
    if global_87ee74 + 3 < 14 {
        let forced = decide(1);
        let selected = forced || (roll(unknown_v2, 0) % 100) > 0x32;
        if selected {
            event("413420", &[87]);
        } else {
            event("413A80", &[0, 2, 0, 135, field_488]);
        }
        let snapshot_value = snapshot();
        event("413F90", &[2, snapshot_value, a2]);
        event("413330", &[0, 2, unknown_v3, 0]);
        event("413DA0", &[0, 1]);
        event("413330", &[0, 0, unknown_v4, 0]);
    }
    a2
}

/// One slot polled by `sub_55DC50`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PollSlot {
    pub present: bool,
    pub handle: usize,
}

/// `sub_55DC50` (`0x0055DC50`): poll a 104-byte slot selected by `a1 & 0x1F`.
///
/// `a1 == 0` or a missing slot returns -3. Each loop pass captures a token
/// with `sub_56E610`, runs `sub_55D240`, releases with `sub_56E630` when the
/// slot is still present, and either pumps the clock (true) or blocks/delays
/// on the handle (false). The loop repeats while the combined poll flag is
/// true and ends with `sub_55D810(a1, slot)`.
#[allow(clippy::too_many_arguments)]
pub fn sub_55dc50_poll_slot<
    Acquire,
    Check,
    Release,
    Clock,
    Pump,
    SleepTick,
    BlockIo,
    Delay,
    Finish,
>(
    slots: &mut [PollSlot],
    a1: i32,
    mut acquire: Acquire,
    mut check: Check,
    mut release: Release,
    mut clock: Clock,
    mut pump: Pump,
    mut sleep_tick: SleepTick,
    mut block_io: BlockIo,
    mut delay: Delay,
    mut finish: Finish,
) -> i32
where
    Acquire: FnMut(usize) -> usize,
    Check: FnMut(&PollSlot, i32) -> (i32, bool),
    Release: FnMut(usize, usize),
    Clock: FnMut() -> bool,
    Pump: FnMut(),
    SleepTick: FnMut(i32),
    BlockIo: FnMut(usize),
    Delay: FnMut(usize),
    Finish: FnMut(i32, usize) -> i32,
{
    let index = (a1 & 0x1F) as usize;
    if a1 == 0 || index >= slots.len() || !slots[index].present {
        return -3;
    }
    loop {
        let token = if slots[index].present {
            acquire(index)
        } else {
            0
        };
        let (status, poll_flag) = check(&slots[index], a1);
        let keep_going = status != 0 && poll_flag;
        if slots[index].present {
            release(index, token);
        }
        if keep_going {
            if clock() {
                pump();
                sleep_tick(1);
            } else {
                let handle = slots[index].handle;
                block_io(handle);
                delay(handle);
            }
        }
        if !keep_going {
            break;
        }
    }
    finish(a1, index)
}

/// `sub_450EC0` (`0x00450EC0`): filter enumerated entries.
///
/// The table value is `dword_5B0718[a1]`. Starting at index 1, each
/// `sub_4536F0(null, index)` result with a nonzero first dword is compared:
/// `a2` (when present) must equal that dword, and when the table value is
/// greater than 1 and `a4` is present, `a5[1]` must equal `a4`. A match emits
/// `sub_44FF70(a1, index, a5)` after the optional `a1 == 1` special call;
/// after `a3` prior matches the function returns 1. Exhaustion returns 0.
#[allow(clippy::too_many_arguments)]
pub fn sub_450ec0_filter_entries<Iter, Special, Emit>(
    a1: i32,
    table_value: i32,
    a2: Option<i32>,
    a3: i32,
    a4: Option<i32>,
    io_flag: bool,
    mut iter: Iter,
    mut special: Special,
    mut emit: Emit,
) -> i32
where
    Iter: FnMut(i32) -> Option<[i32; 2]>,
    Special: FnMut(i32),
    Emit: FnMut(i32, i32, i32),
{
    let mut index = 1i32;
    let mut matched = 0i32;
    loop {
        let Some(entry) = iter(index) else {
            return 0;
        };
        if entry[0] != 0 {
            let first_matches = match a2 {
                Some(expected) => entry[0] == expected,
                None => true,
            };
            let second_matches = if table_value > 1 {
                match a4 {
                    Some(expected) => entry[1] == expected,
                    None => true,
                }
            } else {
                true
            };
            if first_matches && second_matches {
                if a1 == 1 && io_flag {
                    special(index);
                }
                emit(a1, index, entry[0]);
                if matched == a3 {
                    return 1;
                }
                matched += 1;
            }
        }
        index = index.wrapping_add(1);
    }
}

/// Stream fields touched by `sub_52E200`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StreamState {
    pub lo: u32,
    pub hi: u32,
    pub field_40: i32,
    pub field_56: i32,
    pub field_44: u32,
    pub field_48: u32,
}

/// `sub_52E200` (`0x0052E200`): release a block back to its stream.
///
/// An invalid handle or an address outside `[lo, hi - 8]` reports the
/// corresponding stream error string. When `*a2 == -2` only the ownership
/// error is reported. Otherwise `*a2` is set to -2, `sub_52C7B0(stream,
/// a2[1])` runs, the locked field 40 is read and 2 is downgraded to 1, and a
/// previous value of 2 runs `sub_52D150` with field 48 (if field 56 is
/// nonzero) or field 44.
#[allow(clippy::too_many_arguments)]
pub fn sub_52e200_release_block<Lookup, Detach, Critical, Finish, Error>(
    streams: &mut [StreamState],
    block: &mut [u32; 2],
    lookup: Lookup,
    mut detach: Detach,
    mut critical: Critical,
    mut finish: Finish,
    mut error: Error,
) where
    Lookup: FnOnce() -> Option<usize>,
    Detach: FnMut(usize, u32),
    Critical: FnMut(bool),
    Finish: FnMut(usize, u32),
    Error: FnMut(&str),
{
    let Some(index) = lookup() else {
        error("STREAM_release - invalid stream handle\n");
        return;
    };
    if index >= streams.len() {
        error("STREAM_release - invalid stream handle\n");
        return;
    }
    let stream = &mut streams[index];
    let address = block[0];
    if !(address >= stream.lo && stream.hi.wrapping_sub(8) >= address) {
        error("STREAM_release - chunk does not belong to specified stream\n");
        return;
    }
    if block[0] == u32::MAX - 1 {
        error("STREAM_release - chunk does not belong to specified stream\n");
        return;
    }
    block[0] = u32::MAX - 1;
    detach(index, block[1]);
    critical(true);
    let previous = stream.field_40;
    if previous == 2 {
        stream.field_40 = 1;
    }
    critical(false);
    if previous == 2 {
        let chosen = if stream.field_56 != 0 {
            stream.field_48
        } else {
            stream.field_44
        };
        finish(index, chosen);
    }
}

/// Inputs to the selection predicate `sub_474540`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CarSelectionInputs {
    pub a1: i32,
    pub v3: i32,
    pub v4: i32,
    pub v5: i32,
    pub v6: i32,
    pub mode_7c4bf4: i32,
    pub gate_4729a0: i32,
    pub gate_472ea0: i32,
    pub gate_472c80: i32,
    pub mode_7c4bec: i32,
    pub id_7c4b40: i32,
    pub id_7c4b94: i32,
}

/// `sub_474540` (`0x00474540`): decide whether the candidate is eligible.
///
/// Rejects mode 3 with `sub_4729A0 != 0`, any nonzero `sub_472EA0`, and any
/// true `sub_472C80`. It accepts `(v3 == 0 && v4 != 0 && v5 == 0 && v6 == 0)`.
/// Otherwise mode 0 accepts that same shape or id `7C4B40`, mode 1 also
/// accepts id `7C4B94`, and any other mode rejects.
pub fn sub_474540_should_select(input: &CarSelectionInputs) -> bool {
    if input.mode_7c4bf4 == 3 && input.gate_4729a0 != 0 {
        return false;
    }
    if input.gate_472ea0 != 0 {
        return false;
    }
    if input.gate_472c80 != 0 {
        return false;
    }
    let shape = input.v3 == 0 && input.v4 != 0 && input.v5 == 0 && input.v6 == 0;
    if shape {
        return true;
    }
    if input.mode_7c4bec == 0 {
        return shape || input.id_7c4b40 == input.a1;
    }
    if input.mode_7c4bec != 1 {
        return false;
    }
    shape || input.id_7c4b40 == input.a1 || input.id_7c4b94 == input.a1
}

/// State of the 16-entry text ring in `sub_467B40`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RingCounterState {
    pub frame_time: i32,
    pub index: i32,
    pub threshold: i32,
    pub mode: i32,
}

/// `sub_467B40` (`0x00467B40`): advance the 16-entry text ring.
///
/// Two `sub_536A10` calls receive `width_base - (half / 2) - 7` and
/// `width_base - (slot_width / 2) - 8`. Then only when `mode == 0` does the
/// timestamp advance: `threshold + 16` arms the next slot; if it is below the
/// current frame time the index wraps modulo 16, threshold becomes frame
/// time, and wrapping to index 0 adds 256 to threshold.
pub fn sub_467b40_advance_ring<Emit>(
    state: &mut RingCounterState,
    width_base: i32,
    static_half: i32,
    slot_width: i32,
    mut emit: Emit,
) -> i32
where
    Emit: FnMut(i32) -> i32,
{
    let _ = emit(width_base.wrapping_sub(static_half >> 1).wrapping_sub(7));
    let mut result = emit(width_base.wrapping_sub(slot_width >> 1).wrapping_sub(8));
    if state.mode == 0 {
        result = state.threshold.wrapping_add(16);
        if state.threshold.wrapping_add(16) < state.frame_time {
            state.index = (state.index + 1) % 16;
            result = state.frame_time;
            state.threshold = state.frame_time;
            if state.index == 0 {
                state.threshold = state.frame_time.wrapping_add(256);
                return state.frame_time.wrapping_add(256);
            }
        }
    }
    result
}

/// `sub_48E800` (`0x0048E800`): find the requested comma-separated token.
///
/// Tokens are split on commas (empty tokens skipped, matching `strtok`).
/// Only token number `a2` is examined. A `"kEnum%d"` token returns the parsed
/// integer; otherwise the decompiled `strstr`/2363-entry table scan is
/// represented by `table_lookup` and returns its index. Missing tokens return
/// -1. The `strstr` arguments were not recovered, so that branch stays
/// callback-driven.
pub fn sub_48e800_parse_enum_index<TableLookup>(
    a2: usize,
    a3: &str,
    mut table_lookup: TableLookup,
) -> i32
where
    TableLookup: FnMut(&str) -> Option<i32>,
{
    for (index, token) in a3.split(',').filter(|token| !token.is_empty()).enumerate() {
        if index == a2 {
            if let Some(rest) = token.strip_prefix("kEnum") {
                if let Ok(value) = rest.parse::<i32>() {
                    return value;
                }
            }
            if let Some(value) = table_lookup(token) {
                return value;
            }
        }
    }
    -1
}

/// Numeric snapshot emitted by `sub_421440`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CdAudioInitResult {
    pub flag_5cea60: i32,
    pub qword_low: i32,
    pub qword_high: i32,
    pub dword_5ceba0: i32,
    pub dword_5ceba4: i32,
}

/// `sub_421440` (`0x00421440`): start CD audio playback.
///
/// Initialises `sub_4216E0` when flag `5CEA5C` is zero, sets `5CEA60 = 1`,
/// takes an initial handle with `sub_530080`, calls `sub_481E40(0)`, runs 15
/// iterations of `sub_5113E0` (when `dword_729284` is nonzero) or
/// `sub_492760`, sends `"set cdaudio door open"` to `mciSendStringA`, reports
/// it through `sub_481E20(result, initial_handle)`, stores four more
/// `sub_530080` results and ends with `sub_481A00(0, 0, 0, sub_421130)`.
#[allow(clippy::too_many_arguments)]
pub fn sub_421440_start_cd_audio<Init, GetHandle, Begin, StepA, StepB, SetDoor, Notify, Finish>(
    flag_5cea5c: &mut i32,
    mode_729284: i32,
    mut init: Init,
    mut get_handle: GetHandle,
    mut begin: Begin,
    mut step_a: StepA,
    mut step_b: StepB,
    mut set_door: SetDoor,
    mut notify: Notify,
    mut finish: Finish,
) -> (CdAudioInitResult, i32)
where
    Init: FnMut(),
    GetHandle: FnMut() -> i32,
    Begin: FnMut(),
    StepA: FnMut(),
    StepB: FnMut(),
    SetDoor: FnMut(&str) -> i32,
    Notify: FnMut(i32, i32),
    Finish: FnMut() -> i32,
{
    if *flag_5cea5c == 0 {
        init();
    }
    let initial = get_handle();
    begin();
    if mode_729284 != 0 {
        for _ in 0..15 {
            step_a();
        }
    } else {
        for _ in 0..15 {
            step_b();
        }
    }
    let door_result = set_door("set cdaudio door open");
    notify(door_result, initial);
    let low = get_handle();
    let high = get_handle();
    let a0 = get_handle();
    let a4 = get_handle();
    let finish_result = finish();
    (
        CdAudioInitResult {
            flag_5cea60: 1,
            qword_low: low,
            qword_high: high,
            dword_5ceba0: a0,
            dword_5ceba4: a4,
        },
        finish_result,
    )
}

/// `sub_452C20` (`0x00452C20`): scan parsed record counts.
///
/// `sub_451120` and `sub_451090` must both succeed. For each of
/// `v5[12]` entries, `sub_451150` decodes a value, count `v4[i + 2]` of -1 is
/// an error, `sub_453090(decoded) != 0` requires count 0, and otherwise the
/// maximum count is returned.
pub fn sub_452c20_scan_records<LoadItems, LoadCounts, Decode, Classify>(
    a1: i32,
    a2: i32,
    mut load_items: LoadItems,
    mut load_counts: LoadCounts,
    mut decode: Decode,
    mut classify: Classify,
) -> i32
where
    LoadItems: FnMut(&mut i32) -> Option<Vec<i32>>,
    LoadCounts: FnMut(&mut i32, &mut i32) -> Option<Vec<i32>>,
    Decode: FnMut(i32) -> Option<i32>,
    Classify: FnMut(i32) -> bool,
{
    let mut first = a1;
    let mut second = a2;
    let Some(items) = load_items(&mut second) else {
        return -1;
    };
    let Some(counts) = load_counts(&mut first, &mut second) else {
        return -1;
    };
    let mut maximum = 0i32;
    for (index, item) in items.iter().enumerate() {
        let Some(decoded) = decode(*item) else {
            return -1;
        };
        let Some(count) = counts.get(index).copied() else {
            return -1;
        };
        if count == -1 {
            return -1;
        }
        if classify(decoded) {
            if count != 0 {
                return -1;
            }
        } else if count > maximum {
            maximum = count;
        }
    }
    maximum
}

/// State fields of a racer record read by `sub_47A3F0`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CarStateRecord {
    pub state_pointer: i32,
    pub field_96: i32,
    pub field_128: i32,
}

/// `sub_47A3F0` (`0x0047A3F0`): resolve and attach the car state.
///
/// The selected id is `dword_68BFD4[0]` when the name comparison matches,
/// otherwise `dword_7C4B94` if field 128 is nonzero and `dword_7C4B40` if it
/// is zero. `sub_473360` receives `(id, field_128, v11[4], v11[0], v11[8],
/// 128)`. For field 128 == 0 `sub_492550(field_96)` runs and
/// `sub_47EE80` is looked up; for field 128 == 1 only the lookup result is
/// retained. Any looked-up non-null object gets byte 262 marked and becomes
/// the return value; otherwise the original pointer (field-128 == 0) or 0
/// (field-128 == 1) is returned.
#[allow(clippy::too_many_arguments)]
pub fn sub_47a3f0_resolve_car_state<Prepare, Apply, Tick, Lookup, Mark>(
    state: &CarStateRecord,
    name_matches: bool,
    dword_68bfd4_0: i32,
    dword_7c4b94: i32,
    dword_7c4b40: i32,
    mut prepare: Prepare,
    mut apply: Apply,
    mut tick: Tick,
    mut lookup: Lookup,
    mut mark: Mark,
) -> i32
where
    Prepare: FnMut() -> [i32; 9],
    Apply: FnMut(i32, i32, i32, i32, i32, i32),
    Tick: FnMut(i32),
    Lookup: FnMut() -> Option<i32>,
    Mark: FnMut(i32),
{
    let selected = if name_matches {
        dword_68bfd4_0
    } else if state.field_128 != 0 {
        dword_7c4b94
    } else {
        dword_7c4b40
    };
    let fields = prepare();
    apply(
        selected,
        state.field_128,
        fields[4],
        fields[0],
        fields[8],
        128,
    );
    let mut looked_up = None;
    let mut result = state.state_pointer;
    if state.field_128 == 0 {
        tick(state.field_96);
        looked_up = lookup();
        if let Some(pointer) = looked_up {
            result = pointer;
        }
    }
    if state.field_128 == 1 {
        tick(state.field_96);
        looked_up = lookup();
        result = looked_up.unwrap_or(0);
    }
    if let Some(pointer) = looked_up {
        mark(pointer);
    }
    result
}

/// Datagram fields written by `sub_558360`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkerPacket {
    pub word_9ed3b4: u16,
    pub word_9ed3c4: i32,
    pub word_9ed402: u16,
    pub name: [u8; 48],
    pub values: [i32; 3],
}

/// State behind the network worker start in `sub_558360`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NetworkWorkerState {
    pub result_9ed3a8: i32,
    pub flag_9ed3a4: i32,
    pub port_9ed3b0: i32,
}

fn copy_fixed_name(source: &str) -> [u8; 48] {
    let mut out = [0u8; 48];
    let bytes = source.as_bytes();
    let length = bytes.len().min(48);
    out[..length].copy_from_slice(&bytes[..length]);
    out
}

/// `sub_558360` (`0x00558360`): start the network worker.
///
/// Returns `result_9ED3A8` immediately when nonzero. Otherwise opens a
/// socket with `sub_5580A0`, returns on -1, stores the unrecovered port
/// value, fills the 512/0xFFFF_DE08/256 header words and 48-byte name from
/// `sub_5580C0`, copies the three dwords from `a2`, starts the worker with
/// `sub_5465A0(sub_558190, 0, 1, dword_9ED390)`, and while both result and
/// flag are zero pumps `sub_546790(1)`. When the flag stayed zero it returns
/// the result; otherwise it closes the socket and returns the result.
#[allow(clippy::too_many_arguments)]
pub fn sub_558360_start_network_worker<Open, Setup, Spawn, Pump, Close>(
    state: &mut NetworkWorkerState,
    a1: i32,
    a2: [i32; 3],
    unknown_v5: i32,
    name_source: &str,
    mut open: Open,
    mut setup: Setup,
    mut spawn: Spawn,
    mut pump: Pump,
    mut close: Close,
) -> i32
where
    Open: FnOnce(i32) -> i32,
    Setup: FnMut(&WorkerPacket),
    Spawn: FnOnce() -> bool,
    Pump: FnMut(&mut NetworkWorkerState),
    Close: FnOnce(i32),
{
    if state.result_9ed3a8 != 0 {
        return state.result_9ed3a8;
    }
    let socket = open(a1);
    if socket == -1 {
        return state.result_9ed3a8;
    }
    state.port_9ed3b0 = unknown_v5;
    let packet = WorkerPacket {
        word_9ed3b4: 512,
        word_9ed3c4: -16888,
        word_9ed402: 256,
        name: copy_fixed_name(name_source),
        values: a2,
    };
    setup(&packet);
    state.flag_9ed3a4 = 0;
    if spawn() {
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

/// State fields touched by `sub_438610`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AudioStartState {
    pub dword_655a48: i32,
    pub dword_82581c: i32,
    pub dword_7c4ce4: i32,
    pub dword_7c4cfc: i32,
    pub dword_7c4cf8: i32,
    pub dword_64f3c0: i32,
}

/// `sub_438610` (`0x00438610`): start audio subsystem.
///
/// Sets `dword_655A48 = 4660` and calls `sub_438B30`. When flag `82581C` is
/// zero it calls `sub_438590("")`, attaches with `sub_41E760`, and if still
/// zero runs the fixed call sequence (`438BD0`, `438C30` twice, `437E80(0)`,
/// `438250`, `438B00`), chooses flag `64F3C0` from mode `7C4CE4` (10 with
/// nonzero 7C4CFC/7C4CF8 gives 0; 4/12/16/9 give 1; otherwise 2), then runs
/// `432F00`, `43DB00`, `439C10` and returns `sub_4BFC50`.
#[allow(clippy::too_many_arguments)]
pub fn sub_438610_init_audio_state<Start, Attach, Steps, Tail>(
    state: &mut AudioStartState,
    mut start: Start,
    mut attach: Attach,
    mut steps: Steps,
    mut tail: Tail,
) -> i32
where
    Start: FnMut() -> i32,
    Attach: FnMut(i32) -> i32,
    Steps: FnMut(&'static str),
    Tail: FnMut() -> i32,
{
    state.dword_655a48 = 4660;
    let mut result = start();
    if state.dword_82581c == 0 {
        result = attach(0);
        if state.dword_82581c == 0 {
            for step in ["438BD0", "438C30", "438C30", "437E80", "438250", "438B00"] {
                steps(step);
            }
            let mode = state.dword_7c4ce4;
            state.dword_64f3c0 =
                if mode == 10 && (state.dword_7c4cfc != 0 || state.dword_7c4cf8 != 0) {
                    0
                } else if matches!(mode, 4 | 12 | 16 | 9) {
                    1
                } else {
                    2
                };
            for step in ["432F00", "43DB00", "439C10"] {
                steps(step);
            }
            return tail();
        }
    }
    result
}

/// Global runtime fields reset by `sub_51BA30`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RuntimeResetState {
    pub dword_853b14: i32,
    pub dword_853b24: i32,
    pub dword_853b2c: i32,
    pub dword_853b30: i32,
    pub dword_853b34: i32,
    pub dword_853b28: i32,
    pub dword_853b58: i32,
    pub dword_853b5c: i32,
    pub dword_7c4d24: i32,
    pub dword_7c4d28: i32,
    pub dword_7c4d2c: i32,
    pub dword_853b1c: i32,
    pub dword_7c4be4: i32,
    pub dword_7c4be8: i32,
    pub dword_7c4bf0: i32,
    pub dword_853b68: i32,
    pub dword_81a9b8: i32,
}

/// Fixed tail call order of `sub_51BA30` (26 calls, including the five
/// `__wcpp_1_unwind_leave__*` helpers).
pub const SUB_51BA30_TAIL: [&str; 26] = [
    "46F5E0",
    "508B80",
    "44EFE0",
    "460CA0",
    "5223F0",
    "431730",
    "_wcpp_1_unwind_leave__17",
    "_wcpp_1_unwind_leave__0",
    "4194B0",
    "_wcpp_1_unwind_leave__15",
    "4013B0",
    "405630",
    "410270",
    "40B1E0",
    "40A1A0",
    "408400",
    "414590",
    "_wcpp_1_unwind_leave__14",
    "40CD20",
    "4392C0",
    "_wcpp_1_unwind_leave__37",
    "526AF0",
    "5115C0",
    "52ADF0",
    "4275D0",
    "4C0170",
];

/// `sub_51BA30` (`0x0051BA30`): reset runtime state and run the fixed tail.
///
/// When `dword_853B14` is nonzero `sub_4DE980` runs and its unrecovered
/// return replaces the flag. Seven globals are cleared, `7C4D28` copies
/// `7C4D24`, `7C4D2C` becomes 1, `853B1C` and (only when `7C4BE4 == 0`)
/// `7C4BE8` become 0. The 26 helpers then run in the recovered order with
/// `7C4BF0` passed to the first, and finally `853B68` copies `81A9B8` which
/// is also returned.
pub fn sub_51ba30_reset_runtime<Pre, Call>(
    state: &mut RuntimeResetState,
    unknown_args: [i32; 5],
    mut pre: Pre,
    mut call: Call,
) -> i32
where
    Pre: FnMut() -> i32,
    Call: FnMut(&'static str, i32),
{
    if state.dword_853b14 != 0 {
        state.dword_853b14 = pre();
    }
    state.dword_853b24 = 0;
    state.dword_853b2c = 0;
    state.dword_853b30 = 0;
    state.dword_853b34 = 0;
    state.dword_853b28 = 0;
    state.dword_853b58 = 0;
    state.dword_853b5c = 0;
    state.dword_7c4d28 = state.dword_7c4d24;
    state.dword_7c4d2c = 1;
    state.dword_853b1c = 0;
    if state.dword_7c4be4 == 0 {
        state.dword_7c4be8 = 0;
    }
    let args = [
        0,
        0,
        0,
        unknown_args[0],
        unknown_args[1],
        unknown_args[2],
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        unknown_args[3],
        0,
        unknown_args[4],
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ];
    let first_arg = state.dword_7c4bf0;
    for (index, name) in SUB_51BA30_TAIL.iter().enumerate() {
        let argument = if index == 0 { first_arg } else { args[index] };
        call(name, argument);
    }
    state.dword_853b68 = state.dword_81a9b8;
    state.dword_81a9b8
}

/// `sub_5548A0` (`0x005548A0`): decode a 64-pixel palette strip into a
/// transposed 256-by-64 byte plane.
///
/// The 256 palette dwords are unpacked in BGR byte order (`BYTE2`, `BYTE1`,
/// byte 0). For each of 256 outer slots and each of 64 pixels, an alpha of 0
/// stores the outer index; otherwise the red channel is
/// `clamp(pixel[2] + (255 - alpha) * palette_blue / 255)` (computed by the
/// original but only the green path is passed onward) and the mapped value is
/// `clamp((255 - alpha) * palette_red / 255 + pixel[0])`, handed to
/// `sub_5555E0(pixel, value)`. Output index is `i | (pixel_index << 8)`.
pub fn sub_5548a0_decode_palette<Map>(
    pixels: &[[u8; 4]; 64],
    palette: &[u32; 256],
    mut map_color: Map,
) -> [u8; 16384]
where
    Map: FnMut(&[u8; 4], i32) -> u8,
{
    let mut table = [[0u8; 3]; 256];
    for (index, word) in palette.iter().enumerate() {
        table[index] = [(*word >> 16) as u8, (*word >> 8) as u8, *word as u8];
    }
    let mut output = [0u8; 16384];
    for outer in 0..256usize {
        let third = table[outer][0] as i32;
        let first = table[outer][2] as i32;
        for (pixel_index, pixel) in pixels.iter().enumerate() {
            let alpha = pixel[3] as i32;
            let mapped = if alpha != 0 {
                let weight = 255 - alpha;
                let channel_third = (pixel[2] as i32 + weight * third / 255).min(255);
                let _ = channel_third;
                let channel_first = (weight * first / 255 + pixel[0] as i32).min(255);
                map_color(pixel, channel_first)
            } else {
                outer as u8
            };
            output[outer | (pixel_index << 8)] = mapped;
        }
    }
    output
}

/// `sub_512770` (`0x00512770`): open/load a replay file.
///
/// With `a1 == null` the path is `format!("{}replay.rp4", prefix)` where the
/// prefix comes from `sub_4FC9D0(1)`; otherwise the supplied path is copied
/// verbatim to the global buffer. The open result must be nonzero. Then the
/// old buffer is freed, `sub_4C6700` runs when `dword_82AE90 != 0`,
/// `plib_malloc` runs, a zero `sub_4C6D80` clears the result flag, and a zero
/// `sub_4C6E30` returns 0 instead of the flag (initially 1).
#[allow(clippy::too_many_arguments)]
pub fn sub_512770_load_replay_file<Open, Free, Attach, Alloc, CheckA, CheckB>(
    a1: Option<&str>,
    default_prefix: &str,
    out_path: &mut String,
    flag_82ae90: i32,
    mut open: Open,
    mut free: Free,
    mut attach: Attach,
    mut alloc: Alloc,
    mut check_a: CheckA,
    mut check_b: CheckB,
) -> i32
where
    Open: FnMut(&str) -> Option<i32>,
    Free: FnMut(),
    Attach: FnMut(i32),
    Alloc: FnMut(),
    CheckA: FnMut() -> bool,
    CheckB: FnMut() -> bool,
{
    let path = match a1 {
        Some(path) => path.to_string(),
        None => format!("{}replay.rp4", default_prefix),
    };
    *out_path = path.clone();
    let Some(handle) = open(&path) else {
        return 0;
    };
    free();
    if flag_82ae90 != 0 {
        attach(handle);
    }
    alloc();
    let mut result = 1;
    if !check_a() {
        result = 0;
    }
    if !check_b() {
        return 0;
    }
    result
}

/// State of the block ring read by `sub_575F00`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BlockRing {
    pub count: i32,
    pub offset: i32,
}

/// `sub_575F00` (`0x00575F00`): copy up to `a2` bytes out of a 512-byte
/// block ring.
///
/// After the validity check: `a2` is clamped to `512 - count`; the start is
/// `(count + offset) & 0x1FF`; when start + a2 exceeds 512 the copy splits
/// into `head = 512 - start` bytes at the ring start and the remainder wraps
/// to ring offset 0. The count increases by the number of bytes copied, the
/// touch callback runs, and the copied total is returned. An invalid slot
/// copies nothing and returns 0.
pub fn sub_575f00_read_ring<Copy, Touch>(
    valid: bool,
    ring: &mut BlockRing,
    mut a2: i32,
    mut copy: Copy,
    mut touch: Touch,
) -> i32
where
    Copy: FnMut(i32, i32, i32),
    Touch: FnMut(),
{
    if !valid {
        return 0;
    }
    if a2 + ring.count > 512 {
        a2 = 512 - ring.count;
    }
    if a2 < 0 {
        a2 = 0;
    }
    let start = (ring.count + ring.offset) & 0x1FF;
    let mut head = a2;
    let mut tail = 0;
    if start + a2 > 512 {
        head = 512 - start;
        tail = a2 - (512 - start);
    }
    if head != 0 {
        copy(0, start, head);
    }
    if tail != 0 {
        copy(head, 0, tail);
    }
    ring.count += head + tail;
    touch();
    head + tail
}

/// Timing globals used by `sub_550CD0`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UploadTimer {
    pub last_5c4388: i32,
    pub delta_5c437c: i32,
    pub max_5c4380: i32,
}

/// Upload slot fields touched by `sub_550CD0`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UploadState {
    pub handle_1084: Option<usize>,
    pub value_1088: u32,
    pub ready_1092: bool,
}

/// Result of the poll callback `sub_54F4E0` in `sub_550CD0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UploadPoll {
    Busy,
    Done(u32),
}

/// `sub_550CD0` (`0x00550CD0`): poll an in-flight upload.
///
/// With no handle it returns 1. Otherwise it calls the vtable slot 128 with
/// `(handle, value_1088)`, computes the elapsed tick delta from
/// `dword_5C4388`, keeps its maximum in `dword_5C4380`, re-reads the clock,
/// and polls `sub_54F4E0`. A successful poll whose output matches
/// `value_1088` keeps the handle, clears the ready byte and returns 1. Any
/// other outcome calls vtable slot 128 with the new value when present,
/// clears the slot and timer delta, runs `sub_54CA40(dword_5C3994)` and
/// returns 0.
pub fn sub_550cd0_poll_upload<Now, Vtable, Critical, Poll, Cleanup>(
    state: &mut UploadState,
    timer: &mut UploadTimer,
    mut now: Now,
    mut vtable: Vtable,
    mut critical: Critical,
    mut poll: Poll,
    mut cleanup: Cleanup,
) -> i32
where
    Now: FnMut() -> i32,
    Vtable: FnMut(usize, u32),
    Critical: FnMut(bool),
    Poll: FnMut(usize) -> UploadPoll,
    Cleanup: FnMut(),
{
    let Some(handle) = state.handle_1084 else {
        return 1;
    };
    vtable(handle, state.value_1088);
    let elapsed = now().wrapping_sub(timer.last_5c4388);
    timer.delta_5c437c = elapsed;
    if elapsed > timer.max_5c4380 {
        timer.max_5c4380 = elapsed;
    }
    critical(false);
    critical(true);
    timer.last_5c4388 = now();
    match poll(handle) {
        UploadPoll::Done(value) => {
            if value == state.value_1088 {
                state.handle_1084 = Some(handle);
                state.ready_1092 = false;
                return 1;
            }
            vtable(handle, value);
        }
        UploadPoll::Busy => {}
    }
    state.ready_1092 = false;
    state.value_1088 = 0;
    state.handle_1084 = None;
    timer.delta_5c437c = 0;
    critical(false);
    cleanup();
    0
}

/// Literal names compared by `sub_443720` and normalised by `sub_443370`.
pub const CE_TUNING_NAMES: [&str; 7] = [
    "CE_ENGINETUNE",
    "CE_BRAKEBAL",
    "CE_STEERINGSPD",
    "CE_BGRRATS",
    "CE_SUSPENSION",
    "CE_AERODYN",
    "CE_TIRES",
];

/// `sub_443720` (`0x00443720`): compare the CE tuning variant.
///
/// The result starts true. For each of the seven names, a successful
/// `sub_47EE80` lookup replaces the result with `read != expected`; as long
/// as the result is false the next block runs, while a true result stops the
/// cascade. Returning true therefore means a missing first parameter, a
/// mismatch, or a value that was never checked; false means every present
/// checked value matched the expected constant.
pub fn sub_443720_ce_mismatch<Lookup>(
    enabled: bool,
    present: [bool; 7],
    values: [f32; 7],
    expected: [f32; 7],
    mut lookup: Lookup,
) -> bool
where
    Lookup: FnMut(&str) -> bool,
{
    let mut result = true;
    if enabled {
        for index in 0..7 {
            if lookup(CE_TUNING_NAMES[index]) {
                result = values[index] != expected[index];
            }
            if !result {
                continue;
            }
            return result;
        }
    }
    result
}

/// `sub_443370` (`0x00443370`): normalise present CE tuning values.
///
/// For each present parameter, the value becomes `(value - low) / (high -
/// low)` and is written through `sub_4BC770(value, 0)`. Absent parameters
/// are untouched. Returns the number of values written.
pub fn sub_443370_normalize_ce<Lookup, Write>(
    enabled: bool,
    present: [bool; 7],
    values: &mut [f32; 7],
    low: [f32; 7],
    high: [f32; 7],
    mut lookup: Lookup,
    mut write: Write,
) -> usize
where
    Lookup: FnMut(&str) -> bool,
    Write: FnMut(f32, i32),
{
    let mut written = 0;
    if !enabled {
        return 0;
    }
    for index in 0..7 {
        if lookup(CE_TUNING_NAMES[index]) {
            let normalised = (values[index] - low[index]) / (high[index] - low[index]);
            values[index] = normalised;
            write(normalised, 0);
            written += 1;
        }
    }
    written
}

/// A car object interpreted by `sub_432BC0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BoundsObject {
    pub kind: i32,
    pub point_count: i32,
    pub link: Option<usize>,
    pub points: Vec<[f32; 3]>,
}

/// One 96-byte record built by `sub_432BC0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BoundsRecord {
    pub flag_48: i32,
    pub old_link: Option<usize>,
    pub extent: [f32; 3],
}

/// `sub_432BC0` (`0x00432BC0`): build the half-extents of bounds objects.
///
/// For each object with nonzero point count and kind 3: kind becomes 5,
/// record field 48 is `mode == 3`, the old link moves to record offset 92,
/// the object link points at the new record, and the minimum/maximum over
/// all `point_count` points yields extents `(max - min) * 0.5` on each axis
/// (the literal double at `0x592859` is 0.5).
pub fn sub_432bc0_compute_bounds(objects: &mut [BoundsObject], mode: i32) -> Vec<BoundsRecord> {
    let mut records = vec![BoundsRecord::default(); objects.len()];
    for (index, object) in objects.iter_mut().enumerate() {
        if object.point_count == 0 || object.kind != 3 {
            continue;
        }
        object.kind = 5;
        records[index].flag_48 = i32::from(mode == 3);
        records[index].old_link = object.link;
        object.link = Some(index);
        let count = (object.point_count as usize).min(object.points.len());
        if count == 0 {
            continue;
        }
        let mut minimum = object.points[0];
        let mut maximum = object.points[0];
        for point in object.points.iter().take(count).skip(1) {
            for axis in 0..3 {
                if point[axis] < minimum[axis] {
                    minimum[axis] = point[axis];
                }
                if point[axis] > maximum[axis] {
                    maximum[axis] = point[axis];
                }
            }
        }
        for axis in 0..3 {
            records[index].extent[axis] = (maximum[axis] - minimum[axis]) * 0.5;
        }
    }
    records
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn env_name_helpers_match_sub_566a34() {
        let events = RefCell::new(Vec::new());
        let fill_calls = RefCell::new(Vec::new());
        let result = sub_566a34_build_env_name(
            |size| {
                fill_calls.borrow_mut().push(size);
                if size == 256 {
                    0x1000
                } else {
                    size
                }
            },
            |byte| events.borrow_mut().push(format!("append:{byte}")),
            |name| {
                events.borrow_mut().push(format!("lookup:{:?}", name));
                Some(77)
            },
        );
        assert_eq!(result, Some(77));
        assert_eq!(*fill_calls.borrow(), vec![256, 0x0FFF]);
        assert_eq!(
            *events.borrow(),
            vec!["append:95".to_string(), "lookup:[95]".to_string()]
        );
    }

    #[test]
    fn handle_validation_matches_sub_4757b0() {
        let events = RefCell::new(Vec::new());
        let result = sub_4757b0_validate_handle(
            9,
            |a1| {
                events.borrow_mut().push(format!("resolve:{a1}"));
                5
            },
            |a1| {
                events.borrow_mut().push(format!("capture:{a1}"));
                vec![1, 2, 3]
            },
            |bytes| {
                events.borrow_mut().push(format!("validate:{bytes:?}"));
                2
            },
        );
        assert_eq!(result, -1);
        assert_eq!(
            *events.borrow(),
            vec![
                "resolve:9".to_string(),
                "capture:9".to_string(),
                "validate:[1, 2, 3]".to_string()
            ]
        );
        let zero = sub_4757b0_validate_handle(9, |_| 0, |_| vec![], |_| 0);
        assert_eq!(zero, 0);
    }

    #[test]
    fn status_format_matches_sub_476b20() {
        let feed_calls = RefCell::new(Vec::new());
        let probe_calls = RefCell::new(Vec::new());
        let text = sub_476b20_log_status(
            11,
            |a1| {
                probe_calls.borrow_mut().push(a1);
                (99, 1234)
            },
            |value| feed_calls.borrow_mut().push(value),
            || "Blarg".to_string(),
            "ready",
        );
        assert_eq!(*probe_calls.borrow(), vec![11]);
        assert_eq!(*feed_calls.borrow(), vec![1234]);
        assert_eq!(text, "Blarg: ready");
    }

    #[test]
    fn reference_lookup_matches_sub_472720() {
        assert_eq!(
            sub_472720_resolve_ref(5, 0, |_| 0x100, |_| -1, |_| -2),
            0x210
        );
        assert_eq!(
            sub_472720_resolve_ref(5, 499, |_| 0, |index| index + 10, |_| -2),
            509
        );
        assert_eq!(
            sub_472720_resolve_ref(5, 500, |_| 0, |_| -1, |index| index + 1000),
            1500
        );
        assert_eq!(
            sub_472720_resolve_ref(5, 599, |_| 0, |_| -1, |index| index + 1000),
            1599
        );
        assert_eq!(sub_472720_resolve_ref(5, 600, |_| 0, |_| -1, |_| -2), 0);
    }

    #[test]
    fn init_frame_matches_sub_513bf0() {
        let allocs = RefCell::new(Vec::new());
        let registers = RefCell::new(Vec::new());
        let result = sub_513bf0_probe_or_init(
            || 0,
            || 77,
            |size| allocs.borrow_mut().push(size),
            |callback| registers.borrow_mut().push(callback),
            |_| 0,
        );
        assert_eq!(result, 77);
        assert!(allocs.borrow().is_empty());
        assert!(registers.borrow().is_empty());

        let captured = RefCell::new(Vec::new());
        let result = sub_513bf0_probe_or_init(
            || 1,
            || 77,
            |size| allocs.borrow_mut().push(size),
            |callback| registers.borrow_mut().push(callback),
            |frame| {
                captured.borrow_mut().extend_from_slice(frame);
                42
            },
        );
        assert_eq!(result, 42);
        assert_eq!(*allocs.borrow(), vec![5696]);
        assert_eq!(*registers.borrow(), vec![0x0051_3E80]);
        let frame = captured.borrow();
        assert_eq!(frame.len(), 1424);
        assert_eq!(frame[0], 2);
        assert_eq!(frame[1414], 0);
    }

    #[test]
    fn inverse_table_matches_sub_55fe80() {
        let allocations = RefCell::new(Vec::new());
        let builds = RefCell::new(Vec::new());
        let frees = RefCell::new(Vec::new());
        let result = sub_55fe80_build_inverse_table(
            7,
            9,
            |name, size| {
                allocations.borrow_mut().push((name.to_string(), size));
                match allocations.borrow().len() {
                    1 => Some(0x1000),
                    _ => Some(0x2000),
                }
            },
            |a, b, c, d, e| builds.borrow_mut().push((a, b, c, d, e)),
            |pointer| frees.borrow_mut().push(pointer),
        );
        assert_eq!(result, 0x1000);
        assert_eq!(
            *allocations.borrow(),
            vec![
                ("inversetbl".to_string(), 0x8000),
                ("inversetmp".to_string(), 0x20000)
            ]
        );
        assert_eq!(*builds.borrow(), vec![(256, 7, 0x2000, 5, 9)]);
        assert_eq!(*frees.borrow(), vec![0x2000]);

        let first_fail =
            sub_55fe80_build_inverse_table(7, 9, |_, _| None, |_, _, _, _, _| {}, |_| {});
        assert_eq!(first_fail, 0);

        let mut count = 0;
        let second_fail = sub_55fe80_build_inverse_table(
            7,
            9,
            |_, _| {
                count += 1;
                if count == 1 {
                    Some(0x1000)
                } else {
                    None
                }
            },
            |_, _, _, _, _| {},
            |_| {},
        );
        assert_eq!(second_fail, 9 ^ 0x1000);
    }

    #[test]
    fn callback_loop_matches_sub_556160() {
        let stop = Cell::new(0);
        let events = RefCell::new(Vec::new());
        let mut first = || events.borrow_mut().push("cb1".to_string());
        let mut second = || {
            events.borrow_mut().push("cb2".to_string());
            stop.set(1);
        };
        let mut slots: [Option<&mut dyn FnMut()>; 3] = [Some(&mut first), Some(&mut second), None];
        let result = sub_556160_run_callbacks(
            &stop,
            || {
                events.borrow_mut().push("open".to_string());
                0x55
            },
            |handle| {
                events.borrow_mut().push(format!("tick:{handle:?}"));
            },
            &mut slots,
            |handle| {
                events.borrow_mut().push(format!("delay:{handle:?}"));
            },
        );
        assert_eq!(result, 0);
        assert_eq!(
            *events.borrow(),
            vec!["open", "tick:85", "cb1", "cb2", "delay:85"]
        );
    }

    #[test]
    fn measure_dispatch_matches_sub_41e4e0() {
        let events = RefCell::new(Vec::new());
        let result = sub_41e4e0_measure_dispatch(
            3,
            4,
            |a1| events.borrow_mut().push(format!("prepare:{a1}")),
            || {
                events.borrow_mut().push("measure".to_string());
                0.25
            },
            |a2, value| {
                events
                    .borrow_mut()
                    .push(format!("finish:{a2}:{:08x}", value.to_bits()));
                (value * 4.0) as i32
            },
        );
        assert_eq!(result, 1);
        assert_eq!(
            *events.borrow(),
            vec![
                "prepare:3".to_string(),
                "measure".to_string(),
                "finish:4:3e800000".to_string()
            ]
        );
    }

    #[test]
    fn audio_poll_matches_sub_420470() {
        let mut mode = 3;
        let events = RefCell::new(Vec::new());
        let pending_calls = RefCell::new(0);
        let handled = sub_420470_audio_poll(
            &mut mode,
            1,
            2,
            0,
            9,
            || {
                *pending_calls.borrow_mut() += 1;
                0
            },
            |name, arg| events.borrow_mut().push(format!("{name}:{arg}")),
        );
        assert!(handled);
        assert_eq!(mode, 3);
        assert_eq!(*events.borrow(), vec!["420B90:0".to_string()]);
        assert_eq!(*pending_calls.borrow(), 0);

        let mut mode = 3;
        events.borrow_mut().clear();
        let handled = sub_420470_audio_poll(
            &mut mode,
            5,
            5,
            0,
            9,
            || 0,
            |name, arg| events.borrow_mut().push(format!("{name}:{arg}")),
        );
        assert!(handled);
        assert!(events.borrow().is_empty());

        let mut mode = 1;
        let pending_values = RefCell::new(vec![2, 1, 0].into_iter());
        let mut poll_state = AudioPollState {
            mode,
            cross_a: 0,
            cross_b: 0,
            flag_5cea5c: 1,
        };
        let handled = sub_420470_audio_poll(
            &mut poll_state.mode,
            poll_state.cross_a,
            poll_state.cross_b,
            poll_state.flag_5cea5c,
            9,
            || pending_values.borrow_mut().next().unwrap_or(0),
            |name, arg| events.borrow_mut().push(format!("{name}:{arg}")),
        );
        assert!(!handled);
        assert_eq!(poll_state.mode, 0);
        assert_eq!(
            *events.borrow(),
            vec![
                "421720:0".to_string(),
                "5499C0:1000".to_string(),
                "54A790:0".to_string(),
                "54A790:0".to_string(),
                "54A4C8:0".to_string(),
                "4205E0:0".to_string(),
                "41FD40:9".to_string(),
            ]
        );
        mode = 0;
        assert_eq!(mode, 0);
    }

    #[test]
    fn job_slot_matches_sub_566da0() {
        let mut state = JobSlotState {
            lock: None,
            handle: 5,
            limit: 0,
        };
        let events = RefCell::new(Vec::new());
        let handle = sub_566da0_acquire(
            &mut state,
            0,
            33,
            11,
            |context| {
                events.borrow_mut().push(format!("lock:{context}"));
                77
            },
            || events.borrow_mut().push("release".to_string()),
            |ecx| {
                events.borrow_mut().push(format!("job:{ecx}"));
                88
            },
            || events.borrow_mut().push("signal".to_string()),
        );
        assert_eq!(handle, 88);
        assert_eq!(
            state,
            JobSlotState {
                lock: Some(77),
                handle: 88,
                limit: 64
            }
        );
        assert_eq!(
            *events.borrow(),
            vec![
                "lock:33".to_string(),
                "release".to_string(),
                "job:11".to_string(),
                "signal".to_string(),
                "signal".to_string(),
            ]
        );

        let mut empty = JobSlotState {
            lock: Some(3),
            handle: 0,
            limit: 5,
        };
        events.borrow_mut().clear();
        let handle = sub_566da0_acquire(
            &mut empty,
            9,
            33,
            11,
            |_| 0,
            || events.borrow_mut().push("release".to_string()),
            |_| {
                events.borrow_mut().push("job".to_string());
                0
            },
            || events.borrow_mut().push("signal".to_string()),
        );
        assert_eq!(handle, 0);
        assert_eq!(empty.limit, 9);
        assert_eq!(*events.borrow(), vec!["job".to_string()]);
    }

    #[test]
    fn frame_queue_matches_sub_52acf0() {
        let mut inactive = FrameQueueState {
            active: false,
            frame_count: 3,
        };
        let calls = RefCell::new(Vec::new());
        let changed = sub_52acf0_clear_frame_queue(
            &mut inactive,
            |_| {
                calls.borrow_mut().push("reset");
                0
            },
            |_| calls.borrow_mut().push("remove"),
            |_, _, _, _| calls.borrow_mut().push("log"),
            || calls.borrow_mut().push("pump"),
            || calls.borrow_mut().push("finish"),
        );
        assert!(!changed);
        assert!(calls.borrow().is_empty());

        let mut active = FrameQueueState {
            active: true,
            frame_count: 2,
        };
        let changed = sub_52acf0_clear_frame_queue(
            &mut active,
            |_| {
                calls.borrow_mut().push("reset");
                0
            },
            |_| calls.borrow_mut().push("remove"),
            |_, _, _, _| calls.borrow_mut().push("log"),
            || calls.borrow_mut().push("pump"),
            || calls.borrow_mut().push("finish"),
        );
        assert!(changed);
        assert!(!active.active);
        assert_eq!(
            *calls.borrow(),
            vec!["reset".to_string(), "finish".to_string()]
        );
    }

    #[test]
    fn viv_extension_matches_sub_4727e0() {
        let calls = RefCell::new(Vec::new());
        let mut out = String::from("stale");
        let result = sub_4727e0_append_viv_extension(
            5,
            &mut out,
            |a1| {
                calls.borrow_mut().push(format!("ensure:{a1}"));
                9
            },
            |handle, buffer| {
                calls.borrow_mut().push(format!("fill:{handle}"));
                buffer.push_str("item");
            },
            |handle| {
                calls.borrow_mut().push(format!("suffix:{handle}"));
                "Model".to_string()
            },
        );
        assert_eq!(out, "itemModel.VIV");
        assert_eq!(result, 0);
        assert_eq!(
            *calls.borrow(),
            vec![
                "ensure:5".to_string(),
                "fill:9".to_string(),
                "suffix:9".to_string()
            ]
        );
    }

    #[test]
    fn acquire_window_matches_sub_55e7f0() {
        let mut state = 1;
        let events = RefCell::new(Vec::new());
        let result = sub_55e7f0_acquire_window(
            &mut state,
            -1,
            0,
            0,
            0,
            || 0,
            |_, _| 0,
            || 0,
            |name, arg| events.borrow_mut().push(format!("{name}:{arg}")),
        );
        assert_eq!(result, 10);
        assert_eq!(state, 0);
        assert!(events.borrow().is_empty());

        let result = sub_55e7f0_acquire_window(
            &mut state,
            5,
            3,
            7,
            55,
            || 77,
            |style, mode| {
                events.borrow_mut().push(format!("style:{style}:{mode}"));
                1
            },
            || 0,
            |name, arg| events.borrow_mut().push(format!("{name}:{arg}")),
        );
        assert_eq!(result, 55);
        assert_eq!(
            *events.borrow(),
            vec!["style:77:1".to_string(), "55E6C0:0".to_string()]
        );

        events.borrow_mut().clear();
        let probe_values = Cell::new(1);
        let result = sub_55e7f0_acquire_window(
            &mut state,
            5,
            3,
            7,
            55,
            || 77,
            |style, mode| {
                events.borrow_mut().push(format!("style:{style}:{mode}"));
                if mode == 1 {
                    0
                } else {
                    10
                }
            },
            || probe_values.get(),
            |name, arg| events.borrow_mut().push(format!("{name}:{arg}")),
        );
        assert_eq!(result, 10);
        assert_eq!(
            *events.borrow(),
            vec![
                "style:77:1".to_string(),
                "55EBE0:0".to_string(),
                "55E6C0:0".to_string(),
                "546790:500".to_string(),
                "style:7:3".to_string(),
                "55E6C0:0".to_string(),
            ]
        );

        events.borrow_mut().clear();
        let probe_values = RefCell::new(vec![1, 1].into_iter());
        let result = sub_55e7f0_acquire_window(
            &mut state,
            5,
            3,
            7,
            55,
            || 77,
            |style, mode| {
                events.borrow_mut().push(format!("style:{style}:{mode}"));
                0
            },
            || probe_values.borrow_mut().next().unwrap_or(0),
            |name, arg| events.borrow_mut().push(format!("{name}:{arg}")),
        );
        assert_eq!(result, 0);
        assert_eq!(
            *events.borrow(),
            vec![
                "style:77:1".to_string(),
                "55EBE0:0".to_string(),
                "55E6C0:0".to_string(),
                "546790:500".to_string(),
                "style:7:3".to_string(),
            ]
        );
    }

    #[test]
    fn exist_file_probe_matches_sub_4718a0() {
        let opened = RefCell::new(Vec::new());
        let closed = RefCell::new(Vec::new());
        let after_calls = Cell::new(0);
        let result = sub_4718a0_probe_exist_file(
            "car",
            |path, mode| {
                opened.borrow_mut().push(format!("{path}:{mode}"));
                Some(41)
            },
            |handle| closed.borrow_mut().push(handle),
            || after_calls.set(after_calls.get() + 1),
        );
        assert_eq!(result, 1);
        assert_eq!(*opened.borrow(), vec!["carexist.nam:wb".to_string()]);
        assert_eq!(*closed.borrow(), vec![41]);
        assert_eq!(after_calls.get(), 1);

        let opened = RefCell::new(Vec::new());
        let result = sub_4718a0_probe_exist_file(
            "track",
            |path, mode| {
                opened.borrow_mut().push(format!("{path}:{mode}"));
                None
            },
            |_| panic!("close must not run"),
            || panic!("after must not run"),
        );
        assert_eq!(result, 0);
        assert_eq!(*opened.borrow(), vec!["trackexist.nam:wb".to_string()]);
    }

    #[test]
    fn motion_sample_matches_sub_511270() {
        let mut state = MotionState {
            gate_829060: 5,
            last_x: 10,
            last_y: 20,
            last_z: 30,
            z_timer: 3,
            watchdog: 9,
        };
        let events = RefCell::new(Vec::new());
        let result = sub_511270_update_motion(
            &mut state,
            11,
            19,
            30,
            || events.borrow_mut().push("probe".to_string()),
            || {
                events.borrow_mut().push("hit".to_string());
                1
            },
            || {
                events.borrow_mut().push("miss".to_string());
                2
            },
            || {
                events.borrow_mut().push("finish".to_string());
                77
            },
        );
        assert_eq!(result, Some(77));
        assert_eq!(
            *events.borrow(),
            vec!["probe".to_string(), "finish".to_string()]
        );
        assert_eq!(state.watchdog, 0);

        let mut state = MotionState {
            gate_829060: 0,
            last_x: 10,
            last_y: 20,
            last_z: 30,
            z_timer: 3,
            watchdog: 0,
        };
        let result = sub_511270_update_motion(&mut state, 10, 20, 30, || {}, || 1, || 2, || 0);
        assert_eq!(result, None);

        let mut state = MotionState {
            gate_829060: 0,
            last_x: 10,
            last_y: 20,
            last_z: 30,
            z_timer: 3,
            watchdog: 0,
        };
        let result = sub_511270_update_motion(&mut state, 12, 20, 30, || {}, || 1, || 44, || 0);
        assert_eq!(result, Some(44));
    }

    #[test]
    fn async_file_init_matches_sub_554080() {
        let mut next_id = 5;
        let allocs = RefCell::new(Vec::new());
        let registered = RefCell::new(Vec::new());
        let notified = Cell::new(0);
        let result = sub_554080_init_async_file(
            "foo",
            17,
            18,
            &mut next_id,
            123,
            || Some(AsyncFileRecord::default()),
            |name, size, pool| {
                allocs.borrow_mut().push((name.to_string(), size, pool));
                900
            },
            |record| registered.borrow_mut().push(record.clone()),
            || notified.set(notified.get() + 1),
        );
        assert_eq!(result, Some(5));
        assert_eq!(next_id, 6);
        assert_eq!(*allocs.borrow(), vec![("asyncfile".to_string(), 4, 123)]);
        assert_eq!(notified.get(), 1);
        let record = registered.borrow()[0].clone();
        assert_eq!(record.name, "foo");
        assert_eq!(record.fields[0], 0);
        assert_eq!(record.fields[1], 5);
        assert_eq!(record.fields[2], 18);
        assert_eq!(record.fields[5], 123);
        assert_eq!(record.fields[7], 900);
        assert_eq!(record.fields[8], 1);
        assert_eq!(record.fields[9], 17);

        let mut next_id = 5;
        let result = sub_554080_init_async_file(
            "foo",
            17,
            18,
            &mut next_id,
            123,
            || None,
            |_, _, _| panic!("alloc must not run"),
            |_| panic!("register must not run"),
            || panic!("notify must not run"),
        );
        assert_eq!(result, None);
        assert_eq!(next_id, 5);
    }

    #[test]
    fn racer_tick_matches_sub_417a10() {
        let mut state = RacerTickState {
            field_1992: 7,
            field_1912: 7,
            flags_1919: 0,
            field_1136: 0,
            raw_2042: 61 << 16,
        };
        let events = RefCell::new(Vec::new());
        let result = sub_417a10_tick_racer_update(
            &mut state,
            [3, 4, 5, 6, 7],
            |_| {
                events.borrow_mut().push("reset".to_string());
                99
            },
            |name, arg, _| {
                events.borrow_mut().push(format!("{name}:{arg}"));
                if name == "41BB10" {
                    88
                } else {
                    0
                }
            },
        );
        assert_eq!(result, 88);
        assert_eq!(
            *events.borrow(),
            vec![
                "reset".to_string(),
                "41AFD0:0".to_string(),
                "4168E0:3".to_string(),
                "411FE0:4".to_string(),
                "411E20:5".to_string(),
                "411B30:6".to_string(),
                "41B020:0".to_string(),
                "411890:0".to_string(),
                "412150:7".to_string(),
                "41BB10:0".to_string(),
            ]
        );

        let mut state = RacerTickState {
            field_1992: 7,
            field_1912: 8,
            flags_1919: 8,
            field_1136: 0,
            raw_2042: 0,
        };
        events.borrow_mut().clear();
        let result = sub_417a10_tick_racer_update(
            &mut state,
            [0; 5],
            |_| {
                events.borrow_mut().push("reset".to_string());
                90
            },
            |name, _, _| {
                events.borrow_mut().push(format!("{name}"));
                0
            },
        );
        assert_eq!(result, 90);
        assert_eq!(*events.borrow(), vec!["reset".to_string()]);
        assert_eq!(state.field_1992, 7);

        let mut state = RacerTickState {
            field_1992: 7,
            field_1912: 8,
            flags_1919: 8,
            field_1136: 5,
            raw_2042: 60 << 16,
        };
        events.borrow_mut().clear();
        let result = sub_417a10_tick_racer_update(
            &mut state,
            [0; 5],
            |_| {
                events.borrow_mut().push("reset".to_string());
                0
            },
            |name, _, _| {
                events.borrow_mut().push(name.to_string());
                11
            },
        );
        assert_eq!(result, 11);
        assert_eq!(state.field_1992, 8);
        assert_eq!(events.borrow()[0], "41AFD0");
        assert_eq!(events.borrow().len(), 9);

        let mut state = RacerTickState {
            field_1992: 1,
            field_1912: 1,
            flags_1919: 0,
            field_1136: 0,
            raw_2042: -(60 << 16),
        };
        events.borrow_mut().clear();
        let _ = sub_417a10_tick_racer_update(
            &mut state,
            [0; 5],
            |_| {
                events.borrow_mut().push("reset".to_string());
                0
            },
            |_, _, _| 0,
        );
        assert!(!events.borrow().contains(&"reset".to_string()));
    }

    #[test]
    fn thread_spawn_matches_sub_5465a0() {
        let mut init_flag = 0;
        let mut record = ThreadRecord::default();
        let events = RefCell::new(Vec::new());
        let waits = Cell::new(0);
        let handle = sub_5465a0_spawn_thread(
            &mut init_flag,
            5,
            4096,
            1,
            &mut record,
            |stack, argument| {
                events
                    .borrow_mut()
                    .push(format!("spawn:{stack}:{argument}"));
                Some((0x1234, 77))
            },
            || events.borrow_mut().push("init".to_string()),
            |handle| events.borrow_mut().push(format!("resume:{handle}")),
            || {
                waits.set(waits.get() + 1);
                waits.get() < 2
            },
            |name, arg| events.borrow_mut().push(format!("{name}:{arg}")),
        );
        assert_eq!(handle, 0x1234);
        assert_eq!(init_flag, 1);
        assert_eq!(record.slots, [0x1234, 4096, 1, 0, 77]);
        assert_eq!(
            *events.borrow(),
            vec![
                "546540:0".to_string(),
                "spawn:4096:5".to_string(),
                "init".to_string(),
                "resume:4660".to_string(),
                "SleepEx:1".to_string(),
            ]
        );
        assert_eq!(waits.get(), 2);

        let mut record = ThreadRecord::default();
        let handle = sub_5465a0_spawn_thread(
            &mut init_flag,
            5,
            4096,
            1,
            &mut record,
            |_, _| None,
            || panic!("init must not run"),
            |_| panic!("resume must not run"),
            || panic!("wait must not run"),
            |_, _| panic!("event must not run"),
        );
        assert_eq!(handle, 0);
        assert_eq!(record.slots, [0; 5]);
    }

    #[test]
    fn async_load_matches_sub_554150() {
        let mut next_id = 9;
        let allocs = RefCell::new(Vec::new());
        let registered = RefCell::new(None);
        let result = sub_554150_init_async_load(
            Some("abc"),
            &mut next_id,
            123,
            || Some(AsyncFileRecord::default()),
            |name, size, pool| {
                allocs.borrow_mut().push((name.to_string(), size, pool));
                555
            },
            |record| *registered.borrow_mut() = Some(record.clone()),
            || 33,
        );
        assert_eq!(result, Some(33));
        assert_eq!(next_id, 10);
        assert_eq!(*allocs.borrow(), vec![("asyncfile".to_string(), 4, 123)]);
        let record = registered.borrow().clone().unwrap();
        assert_eq!(record.name, "abc");
        assert_eq!(record.fields[1], 9);
        assert_eq!(record.fields[5], 123);
        assert_eq!(record.fields[7], 555);
        assert_eq!(record.fields[8], 2);
        assert_eq!(record.fields[2], 0);
        assert_eq!(record.fields[9], 0);

        allocs.borrow_mut().clear();
        let mut next_id = 9;
        let result = sub_554150_init_async_load(
            None,
            &mut next_id,
            123,
            || Some(AsyncFileRecord::default()),
            |_, _, _| {
                allocs.borrow_mut().push(("called".to_string(), 0, 0));
                1
            },
            |record| assert_eq!(record.fields[7], 0),
            || 44,
        );
        assert_eq!(result, Some(44));
        assert!(allocs.borrow().is_empty());
    }

    #[test]
    fn transform_cache_matches_sub_442290() {
        let mut state = TransformCacheState {
            field_92: 1,
            field_276: 9,
        };
        let events = RefCell::new(Vec::new());
        let result = sub_442290_refresh_transform(
            5,
            &mut state,
            || {
                events.borrow_mut().push("build".to_string());
                Some((vec![1; 80], vec![2; 40], false))
            },
            |first, second| {
                events
                    .borrow_mut()
                    .push(format!("store:{}:{}", first.len(), second.len()));
            },
            || events.borrow_mut().push("cleanup".to_string()),
            |scale| events.borrow_mut().push(format!("scale:{scale}")),
            || {
                events.borrow_mut().push("free".to_string());
                99
            },
        );
        assert_eq!(result, 5);
        assert_eq!(state.field_276, 1);
        assert_eq!(
            *events.borrow(),
            vec!["build".to_string(), "store:80:40".to_string()]
        );

        events.borrow_mut().clear();
        let mut state = TransformCacheState {
            field_92: 1,
            field_276: 9,
        };
        let result = sub_442290_refresh_transform(
            5,
            &mut state,
            || Some((vec![1; 80], vec![2; 40], true)),
            |_, _| {},
            || events.borrow_mut().push("cleanup".to_string()),
            |scale| events.borrow_mut().push(format!("scale:{scale}")),
            || {
                events.borrow_mut().push("free".to_string());
                99
            },
        );
        assert_eq!(result, 99);
        assert_eq!(state.field_276, 1);
        assert_eq!(
            *events.borrow(),
            vec![
                "cleanup".to_string(),
                "scale:1".to_string(),
                "free".to_string()
            ]
        );

        let mut state = TransformCacheState {
            field_92: 0,
            field_276: 9,
        };
        let result = sub_442290_refresh_transform(
            5,
            &mut state,
            || panic!("build must not run"),
            |_, _| panic!("store must not run"),
            || panic!("cleanup must not run"),
            |_| panic!("scale must not run"),
            || panic!("free must not run"),
        );
        assert_eq!(result, 5);
        assert_eq!(state.field_276, 9);

        let mut state = TransformCacheState {
            field_92: 1,
            field_276: 9,
        };
        let result = sub_442290_refresh_transform(
            5,
            &mut state,
            || None,
            |_, _| panic!("store must not run"),
            || panic!("cleanup must not run"),
            |_| panic!("scale must not run"),
            || panic!("free must not run"),
        );
        assert_eq!(result, 0);
        assert_eq!(state.field_276, 0);
    }

    #[test]
    fn audio_step_matches_sub_415fe0() {
        let events = RefCell::new(Vec::new());
        let rolled = Cell::new(0);
        let result = sub_415fe0_audio_step(
            10,
            77,
            3,
            4,
            5,
            66,
            |mode| {
                events.borrow_mut().push(format!("decide:{mode}"));
                true
            },
            |a, b| {
                rolled.set(rolled.get() + 1);
                events.borrow_mut().push(format!("roll:{a}:{b}"));
                0
            },
            || {
                events.borrow_mut().push("snapshot".to_string());
                555
            },
            |name, args| events.borrow_mut().push(format!("{name}:{args:?}")),
        );
        assert_eq!(result, 77);
        assert_eq!(rolled.get(), 0);
        assert_eq!(
            *events.borrow(),
            vec![
                "decide:1".to_string(),
                "413420:[87]".to_string(),
                "snapshot".to_string(),
                "413F90:[2, 555, 77]".to_string(),
                "413330:[0, 2, 4, 0]".to_string(),
                "413DA0:[0, 1]".to_string(),
                "413330:[0, 0, 5, 0]".to_string(),
            ]
        );

        events.borrow_mut().clear();
        let result = sub_415fe0_audio_step(
            10,
            77,
            3,
            4,
            5,
            66,
            |_| {
                events.borrow_mut().push("decide".to_string());
                false
            },
            |a, b| {
                events.borrow_mut().push(format!("roll:{a}:{b}"));
                50
            },
            || 555,
            |name, args| events.borrow_mut().push(format!("{name}:{args:?}")),
        );
        assert_eq!(result, 77);
        assert_eq!(
            *events.borrow(),
            vec![
                "decide".to_string(),
                "roll:3:0".to_string(),
                "413A80:[0, 2, 0, 135, 66]".to_string(),
                "413F90:[2, 555, 77]".to_string(),
                "413330:[0, 2, 4, 0]".to_string(),
                "413DA0:[0, 1]".to_string(),
                "413330:[0, 0, 5, 0]".to_string(),
            ]
        );

        events.borrow_mut().clear();
        let result = sub_415fe0_audio_step(
            11,
            77,
            3,
            4,
            5,
            66,
            |_| panic!("decide must not run"),
            |_, _| panic!("roll must not run"),
            || panic!("snapshot must not run"),
            |_, _| panic!("event must not run"),
        );
        assert_eq!(result, 77);
        assert!(events.borrow().is_empty());
    }

    #[test]
    fn poll_slot_matches_sub_55dc50() {
        let mut slots = vec![PollSlot::default(); 32];
        let result = sub_55dc50_poll_slot(
            &mut slots,
            0,
            |_| 0,
            |_, _| (0, false),
            |_, _| {},
            || false,
            || {},
            |_| {},
            |_| {},
            |_| {},
            |_, _| 0,
        );
        assert_eq!(result, -3);

        let mut slots = vec![PollSlot::default(); 32];
        slots[3] = PollSlot {
            present: true,
            handle: 70,
        };
        let events = RefCell::new(Vec::new());
        let checks = Cell::new(0);
        let result = sub_55dc50_poll_slot(
            &mut slots,
            3,
            |index| {
                events.borrow_mut().push(format!("acquire:{index}"));
                77
            },
            |_, a1| {
                checks.set(checks.get() + 1);
                events.borrow_mut().push(format!("check:{a1}"));
                if checks.get() == 1 {
                    (1, true)
                } else {
                    (1, false)
                }
            },
            |index, token| events.borrow_mut().push(format!("release:{index}:{token}")),
            || {
                events.borrow_mut().push("clock".to_string());
                true
            },
            || events.borrow_mut().push("pump".to_string()),
            |ticks| events.borrow_mut().push(format!("sleep:{ticks}")),
            |handle| events.borrow_mut().push(format!("block:{handle}")),
            |handle| events.borrow_mut().push(format!("delay:{handle}")),
            |a1, index| {
                events.borrow_mut().push(format!("finish:{a1}:{index}"));
                99
            },
        );
        assert_eq!(result, 99);
        assert_eq!(
            *events.borrow(),
            vec![
                "acquire:3".to_string(),
                "check:3".to_string(),
                "release:3:77".to_string(),
                "clock".to_string(),
                "pump".to_string(),
                "sleep:1".to_string(),
                "acquire:3".to_string(),
                "check:3".to_string(),
                "release:3:77".to_string(),
                "finish:3:3".to_string(),
            ]
        );

        events.borrow_mut().clear();
        let mut slots = vec![PollSlot::default(); 32];
        slots[5] = PollSlot {
            present: true,
            handle: 80,
        };
        let checks2 = Cell::new(0);
        let result = sub_55dc50_poll_slot(
            &mut slots,
            5,
            |_| 1,
            |_, _| {
                checks2.set(checks2.get() + 1);
                if checks2.get() == 1 {
                    (1, true)
                } else {
                    (1, false)
                }
            },
            |_, _| {},
            || false,
            || panic!("pump must not run"),
            |_| panic!("sleep must not run"),
            |handle| events.borrow_mut().push(format!("block:{handle}")),
            |handle| events.borrow_mut().push(format!("delay:{handle}")),
            |a1, index| {
                events.borrow_mut().push(format!("finish:{a1}:{index}"));
                66
            },
        );
        assert_eq!(result, 66);
        assert_eq!(
            *events.borrow(),
            vec![
                "block:80".to_string(),
                "delay:80".to_string(),
                "finish:5:5".to_string()
            ]
        );
    }

    #[test]
    fn entry_filter_matches_sub_450ec0() {
        let items = [[5, 7], [5, 9], [6, 7], [5, 7], [0, 0]];
        let emitted = RefCell::new(Vec::new());
        let special = RefCell::new(Vec::new());
        let result = sub_450ec0_filter_entries(
            1,
            2,
            Some(5),
            1,
            Some(7),
            true,
            |index| {
                let item = items.get((index - 1) as usize).copied().unwrap_or([0, 0]);
                if item[0] == 0 && index > 4 {
                    None
                } else if item[0] == 0 && index == 5 {
                    None
                } else {
                    Some(item)
                }
            },
            |index| special.borrow_mut().push(index),
            |a1, index, value| emitted.borrow_mut().push((a1, index, value)),
        );
        assert_eq!(result, 1);
        assert_eq!(*emitted.borrow(), vec![(1, 1, 5), (1, 4, 5)]);
        assert_eq!(*special.borrow(), vec![1, 4]);

        let mut no_match = 0;
        let result = sub_450ec0_filter_entries(
            0,
            1,
            None,
            0,
            None,
            false,
            |index| {
                if index <= 2 {
                    Some([9, 0])
                } else {
                    None
                }
            },
            |_| {},
            |_, _, _| no_match += 1,
        );
        assert_eq!(result, 1);
        assert_eq!(no_match, 1);

        let result = sub_450ec0_filter_entries(
            0,
            1,
            Some(99),
            0,
            None,
            false,
            |index| if index <= 2 { Some([1, 0]) } else { None },
            |_| {},
            |_, _, _| panic!("emit must not run"),
        );
        assert_eq!(result, 0);
    }

    #[test]
    fn stream_release_matches_sub_52e200() {
        let mut streams = vec![StreamState {
            lo: 100,
            hi: 200,
            field_40: 2,
            field_56: 0,
            field_44: 33,
            field_48: 44,
        }];
        let mut block = [150u32, 77];
        let events = RefCell::new(Vec::new());
        sub_52e200_release_block(
            &mut streams,
            &mut block,
            || Some(0),
            |index, value| events.borrow_mut().push(format!("detach:{index}:{value}")),
            |enter| events.borrow_mut().push(format!("critical:{enter}")),
            |index, value| events.borrow_mut().push(format!("finish:{index}:{value}")),
            |message| events.borrow_mut().push(format!("error:{message}")),
        );
        assert_eq!(block[0], u32::MAX - 1);
        assert_eq!(streams[0].field_40, 1);
        assert_eq!(
            *events.borrow(),
            vec![
                "detach:0:77".to_string(),
                "critical:true".to_string(),
                "critical:false".to_string(),
                "finish:0:33".to_string(),
            ]
        );

        events.borrow_mut().clear();
        let mut block = [150u32, 77];
        let mut streams = vec![StreamState {
            lo: 100,
            hi: 200,
            field_40: 1,
            field_56: 1,
            field_44: 33,
            field_48: 44,
        }];
        sub_52e200_release_block(
            &mut streams,
            &mut block,
            || Some(0),
            |_, _| events.borrow_mut().push("detach".to_string()),
            |enter| events.borrow_mut().push(format!("critical:{enter}")),
            |_, _| events.borrow_mut().push("finish".to_string()),
            |message| events.borrow_mut().push(format!("error:{message}")),
        );
        assert_eq!(block[0], u32::MAX - 1);
        assert!(!events.borrow().iter().any(|entry| entry == "finish"));

        events.borrow_mut().clear();
        let mut streams = vec![StreamState {
            lo: 0,
            hi: 6,
            ..StreamState::default()
        }];
        let mut block = [u32::MAX - 1, 0];
        sub_52e200_release_block(
            &mut streams,
            &mut block,
            || Some(0),
            |_, _| events.borrow_mut().push("detach".to_string()),
            |enter| events.borrow_mut().push(format!("critical:{enter}")),
            |_, _| events.borrow_mut().push("finish".to_string()),
            |message| events.borrow_mut().push(format!("error:{message}")),
        );
        assert_eq!(block[0], u32::MAX - 1);
        assert_eq!(
            *events.borrow(),
            vec!["error:STREAM_release - chunk does not belong to specified stream\n".to_string()]
        );

        events.borrow_mut().clear();
        let mut block = [150u32, 0];
        sub_52e200_release_block(
            &mut streams,
            &mut block,
            || None,
            |_, _| panic!("detach must not run"),
            |_| panic!("critical must not run"),
            |_, _| panic!("finish must not run"),
            |message| events.borrow_mut().push(format!("error:{message}")),
        );
        assert_eq!(
            *events.borrow(),
            vec!["error:STREAM_release - invalid stream handle\n".to_string()]
        );

        events.borrow_mut().clear();
        let mut streams = vec![StreamState {
            lo: 100,
            hi: 200,
            ..StreamState::default()
        }];
        let mut block = [99u32, 0];
        sub_52e200_release_block(
            &mut streams,
            &mut block,
            || Some(0),
            |_, _| events.borrow_mut().push("detach".to_string()),
            |_| events.borrow_mut().push("critical".to_string()),
            |_, _| events.borrow_mut().push("finish".to_string()),
            |message| events.borrow_mut().push(format!("error:{message}")),
        );
        assert_eq!(
            *events.borrow(),
            vec!["error:STREAM_release - chunk does not belong to specified stream\n".to_string()]
        );
        assert_eq!(block[0], 99);
    }

    #[test]
    fn selection_predicate_matches_sub_474540() {
        let base = CarSelectionInputs {
            a1: 5,
            v3: 0,
            v4: 1,
            v5: 0,
            v6: 0,
            mode_7c4bf4: 0,
            gate_4729a0: 0,
            gate_472ea0: 0,
            gate_472c80: 0,
            mode_7c4bec: 0,
            id_7c4b40: 0,
            id_7c4b94: 0,
        };
        assert!(sub_474540_should_select(&base));
        assert!(!sub_474540_should_select(&CarSelectionInputs {
            gate_472ea0: 1,
            ..base
        }));
        assert!(!sub_474540_should_select(&CarSelectionInputs {
            gate_472c80: 1,
            ..base
        }));
        assert!(!sub_474540_should_select(&CarSelectionInputs {
            mode_7c4bf4: 3,
            gate_4729a0: 1,
            ..base
        }));
        assert!(sub_474540_should_select(&CarSelectionInputs {
            mode_7c4bf4: 3,
            ..base
        }));

        let shaped = CarSelectionInputs {
            v3: 1,
            v4: 1,
            v5: 0,
            v6: 1,
            ..base
        };
        assert!(!sub_474540_should_select(&shaped));
        assert!(sub_474540_should_select(&CarSelectionInputs {
            id_7c4b40: 5,
            ..shaped
        }));
        assert!(!sub_474540_should_select(&CarSelectionInputs {
            mode_7c4bec: 1,
            ..shaped
        }));
        assert!(sub_474540_should_select(&CarSelectionInputs {
            mode_7c4bec: 1,
            id_7c4b94: 5,
            ..shaped
        }));
        assert!(!sub_474540_should_select(&CarSelectionInputs {
            mode_7c4bec: 2,
            ..shaped
        }));
        assert!(sub_474540_should_select(&CarSelectionInputs {
            v3: 0,
            v6: 0,
            ..shaped
        }));
    }

    #[test]
    fn text_ring_matches_sub_467b40() {
        let emitted = RefCell::new(Vec::new());
        let mut state = RingCounterState {
            frame_time: 100,
            index: 15,
            threshold: 10,
            mode: 0,
        };
        let result = sub_467b40_advance_ring(&mut state, 1000, 40, 50, |value| {
            emitted.borrow_mut().push(value);
            value
        });
        assert_eq!(result, 356);
        assert_eq!(*emitted.borrow(), vec![973, 967]);
        assert_eq!(state.index, 0);
        assert_eq!(state.threshold, 356);

        emitted.borrow_mut().clear();
        let mut state = RingCounterState {
            frame_time: 100,
            index: 3,
            threshold: 10,
            mode: 0,
        };
        let result = sub_467b40_advance_ring(&mut state, 1000, 40, 50, |value| {
            emitted.borrow_mut().push(value);
            value
        });
        assert_eq!(result, 100);
        assert_eq!(state.index, 4);
        assert_eq!(state.threshold, 100);

        let mut state = RingCounterState {
            frame_time: 100,
            index: 3,
            threshold: 90,
            mode: 0,
        };
        let result = sub_467b40_advance_ring(&mut state, 1000, 40, 50, |_| 0);
        assert_eq!(result, 106);
        assert_eq!(state.index, 3);
        assert_eq!(state.threshold, 90);

        let mut state = RingCounterState {
            frame_time: 100,
            index: 3,
            threshold: 10,
            mode: 1,
        };
        let result = sub_467b40_advance_ring(&mut state, 1000, 40, 50, |value| value + 5);
        assert_eq!(result, 972);
        assert_eq!(state.index, 3);
        assert_eq!(state.threshold, 10);
    }

    #[test]
    fn enum_token_matches_sub_48e800() {
        assert_eq!(
            sub_48e800_parse_enum_index(1, "foo,kEnum42,bar", |_| {
                panic!("table lookup must not run")
            }),
            42
        );
        assert_eq!(
            sub_48e800_parse_enum_index(1, "foo,bar,baz", |token| {
                if token == "bar" {
                    Some(123)
                } else {
                    None
                }
            }),
            123
        );
        assert_eq!(sub_48e800_parse_enum_index(5, "foo,bar", |_| Some(1)), -1);
        assert_eq!(sub_48e800_parse_enum_index(0, "kEnum-7", |_| None), -7);
        assert_eq!(sub_48e800_parse_enum_index(1, ",foo,,kEnum9", |_| None), 9);
    }

    #[test]
    fn cd_audio_start_matches_sub_421440() {
        let mut flag = 0;
        let events = RefCell::new(Vec::new());
        let handles = RefCell::new(vec![11, 22, 33, 44, 55].into_iter());
        let (result, tail) = sub_421440_start_cd_audio(
            &mut flag,
            1,
            || events.borrow_mut().push("init".to_string()),
            || handles.borrow_mut().next().unwrap_or(-1),
            || events.borrow_mut().push("begin".to_string()),
            || events.borrow_mut().push("step_a".to_string()),
            || events.borrow_mut().push("step_b".to_string()),
            |command| {
                events.borrow_mut().push(format!("door:{command}"));
                0
            },
            |code, handle| events.borrow_mut().push(format!("notify:{code}:{handle}")),
            || {
                events.borrow_mut().push("finish".to_string());
                88
            },
        );
        assert_eq!(tail, 88);
        assert_eq!(
            result,
            CdAudioInitResult {
                flag_5cea60: 1,
                qword_low: 22,
                qword_high: 33,
                dword_5ceba0: 44,
                dword_5ceba4: 55,
            }
        );
        let log = events.borrow();
        assert_eq!(log[0], "init");
        assert_eq!(log[1], "begin");
        assert_eq!(log.iter().filter(|entry| *entry == "step_a").count(), 15);
        assert_eq!(log.iter().filter(|entry| *entry == "step_b").count(), 0);
        assert_eq!(log.last().map(String::as_str), Some("finish"));
        drop(log);

        events.borrow_mut().clear();
        let handles = RefCell::new(vec![1, 2, 3, 4, 5].into_iter());
        let mut flag = 1;
        let (result, _) = sub_421440_start_cd_audio(
            &mut flag,
            0,
            || events.borrow_mut().push("init".to_string()),
            || handles.borrow_mut().next().unwrap_or(-1),
            || events.borrow_mut().push("begin".to_string()),
            || events.borrow_mut().push("step_a".to_string()),
            || events.borrow_mut().push("step_b".to_string()),
            |_| 5,
            |_, _| {},
            || 0,
        );
        assert_eq!(result.qword_low, 2);
        assert_eq!(result.dword_5ceba4, 5);
        assert!(!events.borrow().contains(&"init".to_string()));
        assert_eq!(
            events
                .borrow()
                .iter()
                .filter(|entry| *entry == "step_b")
                .count(),
            15
        );
        assert_eq!(
            events
                .borrow()
                .iter()
                .filter(|entry| *entry == "step_a")
                .count(),
            0
        );
    }

    #[test]
    fn record_scan_matches_sub_452c20() {
        let result = sub_452c20_scan_records(
            1,
            2,
            |_| Some(vec![10, 20, 30]),
            |_, _| Some(vec![0, 5, 7]),
            |item| Some(item),
            |item| item == 10,
        );
        assert_eq!(result, 7);

        assert_eq!(
            sub_452c20_scan_records(1, 2, |_| None, |_, _| Some(vec![]), |x| Some(x), |_| false),
            -1
        );
        assert_eq!(
            sub_452c20_scan_records(
                1,
                2,
                |_| Some(vec![10, 20, 30]),
                |_, _| None,
                |x| Some(x),
                |_| false
            ),
            -1
        );
        assert_eq!(
            sub_452c20_scan_records(
                1,
                2,
                |_| Some(vec![10, 20]),
                |_, _| Some(vec![0, -1]),
                |x| Some(x),
                |_| false
            ),
            -1
        );
        assert_eq!(
            sub_452c20_scan_records(
                1,
                2,
                |_| Some(vec![10, 20]),
                |_, _| Some(vec![0, 5]),
                |x| Some(x),
                |item| item == 20
            ),
            -1
        );
        assert_eq!(
            sub_452c20_scan_records(
                1,
                2,
                |_| Some(vec![10, 20]),
                |_, _| Some(vec![0, 5]),
                |item| if item == 20 { None } else { Some(item) },
                |_| false
            ),
            -1
        );
        let seen = RefCell::new(Vec::new());
        let result = sub_452c20_scan_records(
            1,
            2,
            |second| {
                *second = 22;
                seen.borrow_mut().push(format!("items2:{second}"));
                Some(vec![1])
            },
            |first, second| {
                seen.borrow_mut().push(format!("counts:{first}:{second}"));
                Some(vec![0])
            },
            |value| Some(value + 1),
            |_| false,
        );
        assert_eq!(result, 0);
        assert_eq!(
            *seen.borrow(),
            vec!["items2:22".to_string(), "counts:1:22".to_string()]
        );
    }

    #[test]
    fn car_state_resolution_matches_sub_47a3f0() {
        let state = CarStateRecord {
            state_pointer: 777,
            field_96: 55,
            field_128: 0,
        };
        let events = RefCell::new(Vec::new());
        let result = sub_47a3f0_resolve_car_state(
            &state,
            false,
            11,
            22,
            33,
            || {
                events.borrow_mut().push("prepare".to_string());
                [1, 0, 0, 0, 2, 0, 0, 0, 3]
            },
            |id, field, a, b, c, size| {
                events
                    .borrow_mut()
                    .push(format!("apply:{id}:{field}:{a}:{b}:{c}:{size}"));
            },
            |value| events.borrow_mut().push(format!("tick:{value}")),
            || {
                events.borrow_mut().push("lookup".to_string());
                Some(500)
            },
            |pointer| events.borrow_mut().push(format!("mark:{pointer}")),
        );
        assert_eq!(result, 500);
        assert_eq!(
            *events.borrow(),
            vec![
                "prepare".to_string(),
                "apply:33:0:2:1:3:128".to_string(),
                "tick:55".to_string(),
                "lookup".to_string(),
                "mark:500".to_string(),
            ]
        );

        let shaped = CarStateRecord {
            state_pointer: 777,
            field_96: 55,
            field_128: 1,
        };
        events.borrow_mut().clear();
        let result = sub_47a3f0_resolve_car_state(
            &shaped,
            true,
            11,
            22,
            33,
            || [0; 9],
            |id, field, _, _, _, size| {
                events
                    .borrow_mut()
                    .push(format!("apply:{id}:{field}:{size}"));
            },
            |value| events.borrow_mut().push(format!("tick:{value}")),
            || {
                events.borrow_mut().push("lookup".to_string());
                None
            },
            |pointer| events.borrow_mut().push(format!("mark:{pointer}")),
        );
        assert_eq!(result, 0);
        assert_eq!(
            *events.borrow(),
            vec![
                "apply:11:1:128".to_string(),
                "tick:55".to_string(),
                "lookup".to_string(),
            ]
        );

        events.borrow_mut().clear();
        let other = CarStateRecord {
            state_pointer: 777,
            field_96: 55,
            field_128: 2,
        };
        let result = sub_47a3f0_resolve_car_state(
            &other,
            false,
            11,
            22,
            33,
            || [4, 0, 0, 0, 5, 0, 0, 0, 6],
            |id, field, a, b, c, size| {
                events
                    .borrow_mut()
                    .push(format!("apply:{id}:{field}:{a}:{b}:{c}:{size}"));
            },
            |_| panic!("tick must not run"),
            || {
                events.borrow_mut().push("lookup".to_string());
                Some(1)
            },
            |_| panic!("mark must not run"),
        );
        assert_eq!(result, 777);
        assert_eq!(*events.borrow(), vec!["apply:22:2:5:4:6:128".to_string()]);
    }

    #[test]
    fn network_worker_matches_sub_558360() {
        let mut state = NetworkWorkerState::default();
        let packets = RefCell::new(Vec::new());
        let pumps = Cell::new(0);
        let closes = RefCell::new(Vec::new());
        let result = sub_558360_start_network_worker(
            &mut state,
            12,
            [1, 2, 3],
            99,
            "server",
            |socket| {
                assert_eq!(socket, 12);
                77
            },
            |packet| packets.borrow_mut().push(packet.clone()),
            || true,
            |state| {
                pumps.set(pumps.get() + 1);
                if pumps.get() == 2 {
                    state.result_9ed3a8 = 0x55;
                    state.flag_9ed3a4 = 1;
                }
            },
            |socket| closes.borrow_mut().push(socket),
        );
        assert_eq!(result, 0x55);
        assert_eq!(state.port_9ed3b0, 99);
        assert_eq!(pumps.get(), 2);
        assert_eq!(*closes.borrow(), vec![77]);
        let packet = &packets.borrow()[0];
        assert_eq!(packet.word_9ed3b4, 512);
        assert_eq!(packet.word_9ed3c4, -16888);
        assert_eq!(packet.word_9ed402, 256);
        assert_eq!(packet.values, [1, 2, 3]);
        assert_eq!(&packet.name[..6], b"server");
        assert_eq!(packet.name[6], 0);

        let mut state = NetworkWorkerState {
            result_9ed3a8: 5,
            ..NetworkWorkerState::default()
        };
        let result = sub_558360_start_network_worker(
            &mut state,
            12,
            [1, 2, 3],
            99,
            "server",
            |_| panic!("open must not run"),
            |_| panic!("setup must not run"),
            || panic!("spawn must not run"),
            |_| panic!("pump must not run"),
            |_| panic!("close must not run"),
        );
        assert_eq!(result, 5);

        let mut state = NetworkWorkerState::default();
        let result = sub_558360_start_network_worker(
            &mut state,
            12,
            [1, 2, 3],
            99,
            "server",
            |_| -1,
            |_| panic!("setup must not run"),
            || panic!("spawn must not run"),
            |_| panic!("pump must not run"),
            |_| panic!("close must not run"),
        );
        assert_eq!(result, 0);
    }

    #[test]
    fn audio_start_matches_sub_438610() {
        let mut state = AudioStartState::default();
        let steps = RefCell::new(Vec::new());
        let result = sub_438610_init_audio_state(
            &mut state,
            || 5,
            |arg| {
                assert_eq!(arg, 0);
                7
            },
            |step| steps.borrow_mut().push(step),
            || 88,
        );
        assert_eq!(result, 88);
        assert_eq!(state.dword_655a48, 4660);
        assert_eq!(state.dword_64f3c0, 2);
        assert_eq!(
            *steps.borrow(),
            vec![
                "438BD0", "438C30", "438C30", "437E80", "438250", "438B00", "432F00", "43DB00",
                "439C10"
            ]
        );

        for (mode, cf, cfcf, expected) in [
            (10, 0, 0, 2),
            (10, 1, 0, 0),
            (10, 0, 1, 0),
            (4, 0, 0, 1),
            (12, 0, 0, 1),
            (16, 0, 0, 1),
            (9, 0, 0, 1),
            (3, 0, 0, 2),
        ] {
            let mut state = AudioStartState {
                dword_7c4ce4: mode,
                dword_7c4cfc: cf,
                dword_7c4cf8: cfcf,
                ..AudioStartState::default()
            };
            let _ = sub_438610_init_audio_state(&mut state, || 0, |_| 0, |_| {}, || 0);
            assert_eq!(state.dword_64f3c0, expected, "mode {mode}/{cf}/{cfcf}");
        }

        let mut state = AudioStartState {
            dword_82581c: 1,
            ..AudioStartState::default()
        };
        let result = sub_438610_init_audio_state(
            &mut state,
            || 5,
            |_| panic!("attach must not run"),
            |_| panic!("steps must not run"),
            || panic!("tail must not run"),
        );
        assert_eq!(result, 5);
    }

    #[test]
    fn runtime_reset_matches_sub_51ba30() {
        let mut state = RuntimeResetState {
            dword_853b14: 5,
            dword_853b24: 1,
            dword_853b2c: 1,
            dword_853b30: 1,
            dword_853b34: 1,
            dword_853b28: 1,
            dword_853b58: 1,
            dword_853b5c: 1,
            dword_7c4d24: 7,
            dword_7c4d28: 9,
            dword_7c4d2c: 9,
            dword_853b1c: 9,
            dword_7c4be4: 0,
            dword_7c4be8: 9,
            dword_7c4bf0: 123,
            dword_853b68: 0,
            dword_81a9b8: 0x1234,
        };
        let events = RefCell::new(Vec::new());
        let result = sub_51ba30_reset_runtime(
            &mut state,
            [1, 2, 3, 4, 5],
            || {
                events.borrow_mut().push("pre".to_string());
                7
            },
            |name, arg| events.borrow_mut().push(format!("{name}:{arg}")),
        );
        assert_eq!(result, 0x1234);
        assert_eq!(state.dword_853b14, 7);
        assert_eq!(state.dword_853b24, 0);
        assert_eq!(state.dword_853b2c, 0);
        assert_eq!(state.dword_853b30, 0);
        assert_eq!(state.dword_853b34, 0);
        assert_eq!(state.dword_853b28, 0);
        assert_eq!(state.dword_853b58, 0);
        assert_eq!(state.dword_853b5c, 0);
        assert_eq!(state.dword_7c4d28, 7);
        assert_eq!(state.dword_7c4d2c, 1);
        assert_eq!(state.dword_853b1c, 0);
        assert_eq!(state.dword_7c4be8, 0);
        assert_eq!(state.dword_853b68, 0x1234);
        let log = events.borrow();
        assert_eq!(log[0], "pre");
        assert_eq!(log.len(), 1 + SUB_51BA30_TAIL.len());
        assert_eq!(log[1], "46F5E0:123");
        for (index, name) in SUB_51BA30_TAIL.iter().enumerate() {
            assert_eq!(
                log[index + 1],
                format!(
                    "{name}:{}",
                    if index == 0 {
                        123
                    } else {
                        match index {
                            3 => 1,
                            4 => 2,
                            5 => 3,
                            13 => 4,
                            15 => 5,
                            _ => 0,
                        }
                    }
                )
            );
        }
    }

    #[test]
    fn palette_decode_matches_sub_5548a0() {
        let pixels = [[10u8, 20, 30, 255]; 64];
        let mut palette = [0u32; 256];
        palette[0] = 0x0012_3456;
        palette[1] = 0x0000_0100;
        palette[2] = 0x0001_0000;
        let calls = RefCell::new(Vec::new());
        let output = sub_5548a0_decode_palette(&pixels, &palette, |pixel, value| {
            calls.borrow_mut().push((pixel[3], value));
            77
        });
        // Outer 0 writes the outer index because alpha == 255 is not zero,
        // so the mapped channel is used for every outer lane.
        assert_eq!(output[0], 77);
        assert_eq!(output[256], 77);
        assert_eq!(calls.borrow()[0], (255, 10));
        // With pixel alpha 0 the outer index is stored verbatim.
        let mut transparent = [[0u8, 0, 0, 0]; 64];
        transparent[1] = [10, 20, 30, 128];
        palette[2] = 0x0001_0000;
        calls.borrow_mut().clear();
        let output2 = sub_5548a0_decode_palette(&transparent, &palette, |_, value| {
            calls.borrow_mut().push((1, value));
            value as u8
        });
        assert_eq!(output2[0], 0);
        assert_eq!(output2[1], 1);
        assert_eq!(output2[2], 2);
        let _ = transparent;
        // Pixel index 1 has alpha 128, so its mapped value is used.
        assert_eq!(output2[1 | (1 << 8)], 10);
        // Palette entry 2 has third=1, first=0; pixel[1] alpha 128,
        // pixel[0] = 10 => clamp(127 * 0 / 255 + 10) = 10.
        let mapped = output2[2 | (1 << 8)];
        assert_eq!(mapped, 10);
        assert_eq!(calls.borrow().last().copied(), Some((1, 10)));
    }

    #[test]
    fn replay_load_matches_sub_512770() {
        let opened = RefCell::new(Vec::new());
        let events = RefCell::new(Vec::new());
        let mut path = String::new();
        let result = sub_512770_load_replay_file(
            None,
            "prof",
            &mut path,
            0,
            |open_path| {
                opened.borrow_mut().push(open_path.to_string());
                Some(9)
            },
            || events.borrow_mut().push("free".to_string()),
            |_| events.borrow_mut().push("attach".to_string()),
            || events.borrow_mut().push("alloc".to_string()),
            || true,
            || {
                events.borrow_mut().push("check_b".to_string());
                false
            },
        );
        assert_eq!(result, 0);
        assert_eq!(path, "profreplay.rp4");
        assert_eq!(*opened.borrow(), vec!["profreplay.rp4".to_string()]);
        assert_eq!(
            *events.borrow(),
            vec![
                "free".to_string(),
                "alloc".to_string(),
                "check_b".to_string()
            ]
        );

        events.borrow_mut().clear();
        let mut path = String::new();
        let result = sub_512770_load_replay_file(
            Some("x.rep"),
            "prof",
            &mut path,
            5,
            |_| Some(9),
            || events.borrow_mut().push("free".to_string()),
            |_| events.borrow_mut().push("attach".to_string()),
            || events.borrow_mut().push("alloc".to_string()),
            || {
                events.borrow_mut().push("check_a".to_string());
                false
            },
            || {
                events.borrow_mut().push("check_b".to_string());
                true
            },
        );
        assert_eq!(result, 0);
        assert_eq!(path, "x.rep");
        assert_eq!(
            *events.borrow(),
            vec![
                "free".to_string(),
                "attach".to_string(),
                "alloc".to_string(),
                "check_a".to_string(),
                "check_b".to_string()
            ]
        );

        events.borrow_mut().clear();
        let mut path = String::new();
        let result = sub_512770_load_replay_file(
            Some("x.rep"),
            "prof",
            &mut path,
            0,
            |_| Some(9),
            || {},
            |_| panic!("attach must not run"),
            || {},
            || true,
            || true,
        );
        assert_eq!(result, 1);

        let mut path = String::new();
        let result = sub_512770_load_replay_file(
            Some("x.rep"),
            "prof",
            &mut path,
            0,
            |_| None,
            || panic!("free must not run"),
            |_| panic!("attach must not run"),
            || panic!("alloc must not run"),
            || panic!("check_a must not run"),
            || panic!("check_b must not run"),
        );
        assert_eq!(result, 0);
        assert_eq!(path, "x.rep");
    }

    #[test]
    fn block_ring_matches_sub_575f00() {
        let copied = RefCell::new(Vec::new());
        let touched = Cell::new(0);
        let mut ring = BlockRing {
            count: 0,
            offset: 0,
        };
        let result = sub_575f00_read_ring(
            true,
            &mut ring,
            10,
            |dst, src, len| copied.borrow_mut().push((dst, src, len)),
            || touched.set(touched.get() + 1),
        );
        assert_eq!(result, 10);
        assert_eq!(ring.count, 10);
        assert_eq!(*copied.borrow(), vec![(0, 0, 10)]);
        assert_eq!(touched.get(), 1);

        copied.borrow_mut().clear();
        let mut ring = BlockRing {
            count: 100,
            offset: 400,
        };
        let result = sub_575f00_read_ring(
            true,
            &mut ring,
            30,
            |dst, src, len| copied.borrow_mut().push((dst, src, len)),
            || {},
        );
        assert_eq!(result, 30);
        assert_eq!(ring.count, 130);
        assert_eq!(*copied.borrow(), vec![(0, 500, 12), (12, 0, 18)]);

        copied.borrow_mut().clear();
        let mut ring = BlockRing {
            count: 510,
            offset: 0,
        };
        let result = sub_575f00_read_ring(
            true,
            &mut ring,
            30,
            |dst, src, len| copied.borrow_mut().push((dst, src, len)),
            || {},
        );
        assert_eq!(result, 2);
        assert_eq!(ring.count, 512);
        assert_eq!(*copied.borrow(), vec![(0, 510, 2)]);

        copied.borrow_mut().clear();
        let mut ring = BlockRing {
            count: 0,
            offset: 0,
        };
        let result = sub_575f00_read_ring(
            false,
            &mut ring,
            30,
            |_, _, _| copied.borrow_mut().push((0, 0, 0)),
            || panic!("touch must not run"),
        );
        assert_eq!(result, 0);
        assert!(copied.borrow().is_empty());
    }

    #[test]
    fn upload_poll_matches_sub_550cd0() {
        let mut state = UploadState {
            handle_1084: None,
            value_1088: 4,
            ready_1092: true,
        };
        let mut timer = UploadTimer::default();
        let result = sub_550cd0_poll_upload(
            &mut state,
            &mut timer,
            || panic!("now must not run"),
            |_, _| panic!("vtable must not run"),
            |_| panic!("critical must not run"),
            |_| panic!("poll must not run"),
            || panic!("cleanup must not run"),
        );
        assert_eq!(result, 1);

        let mut state = UploadState {
            handle_1084: Some(7),
            value_1088: 50,
            ready_1092: true,
        };
        let mut timer = UploadTimer {
            last_5c4388: 900,
            delta_5c437c: 0,
            max_5c4380: 200,
        };
        let events = RefCell::new(Vec::new());
        let now_values = RefCell::new(vec![1000, 1100].into_iter());
        let result = sub_550cd0_poll_upload(
            &mut state,
            &mut timer,
            || now_values.borrow_mut().next().unwrap_or(0),
            |handle, value| events.borrow_mut().push(format!("vtable:{handle}:{value}")),
            |enter| events.borrow_mut().push(format!("critical:{enter}")),
            |_| UploadPoll::Done(50),
            || events.borrow_mut().push("cleanup".to_string()),
        );
        assert_eq!(result, 1);
        assert_eq!(state.handle_1084, Some(7));
        assert!(!state.ready_1092);
        assert_eq!(timer.last_5c4388, 1100);
        assert_eq!(timer.delta_5c437c, 100);
        assert_eq!(timer.max_5c4380, 200);
        assert_eq!(
            *events.borrow(),
            vec![
                "vtable:7:50".to_string(),
                "critical:false".to_string(),
                "critical:true".to_string(),
            ]
        );

        events.borrow_mut().clear();
        let mut state = UploadState {
            handle_1084: Some(7),
            value_1088: 50,
            ready_1092: true,
        };
        let mut timer = UploadTimer {
            last_5c4388: 900,
            delta_5c437c: 0,
            max_5c4380: 200,
        };
        let now_values = RefCell::new(vec![1300, 1400].into_iter());
        let result = sub_550cd0_poll_upload(
            &mut state,
            &mut timer,
            || now_values.borrow_mut().next().unwrap_or(0),
            |handle, value| events.borrow_mut().push(format!("vtable:{handle}:{value}")),
            |enter| events.borrow_mut().push(format!("critical:{enter}")),
            |_| UploadPoll::Done(51),
            || events.borrow_mut().push("cleanup".to_string()),
        );
        assert_eq!(result, 0);
        assert_eq!(
            state,
            UploadState {
                handle_1084: None,
                value_1088: 0,
                ready_1092: false
            }
        );
        assert_eq!(timer.last_5c4388, 1400);
        assert_eq!(timer.delta_5c437c, 0);
        assert_eq!(timer.max_5c4380, 400);
        assert_eq!(
            *events.borrow(),
            vec![
                "vtable:7:50".to_string(),
                "critical:false".to_string(),
                "critical:true".to_string(),
                "vtable:7:51".to_string(),
                "critical:false".to_string(),
                "cleanup".to_string(),
            ]
        );

        events.borrow_mut().clear();
        let mut state = UploadState {
            handle_1084: Some(8),
            value_1088: 1,
            ready_1092: true,
        };
        let mut timer = UploadTimer {
            last_5c4388: 100,
            delta_5c437c: 9,
            max_5c4380: 9,
        };
        let now_values = RefCell::new(vec![150, 150].into_iter());
        let result = sub_550cd0_poll_upload(
            &mut state,
            &mut timer,
            || now_values.borrow_mut().next().unwrap_or(0),
            |_, _| {},
            |_| {},
            |_| UploadPoll::Busy,
            || {},
        );
        assert_eq!(result, 0);
        assert_eq!(state.handle_1084, None);
        assert_eq!(timer.max_5c4380, 50);
    }

    #[test]
    fn ce_mismatch_matches_sub_443720() {
        let _ = CE_TUNING_NAMES;
        let lookups = RefCell::new(Vec::new());
        let present = [false; 7];
        let values = [0.0f32; 7];
        let expected = [0.0f32; 7];
        let result = sub_443720_ce_mismatch(true, present, values, expected, |name| {
            lookups.borrow_mut().push(name.to_string());
            false
        });
        assert!(result);
        assert_eq!(lookups.borrow().len(), 1);

        lookups.borrow_mut().clear();
        let present = [true, false, false, false, false, false, false];
        let values = [1.5f32, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        let expected = [1.5f32; 7];
        let result = sub_443720_ce_mismatch(true, present, values, expected, |name| {
            lookups.borrow_mut().push(name.to_string());
            present[CE_TUNING_NAMES.iter().position(|n| *n == name).unwrap()]
        });
        assert!(!result);
        assert_eq!(lookups.borrow().len(), 7);

        lookups.borrow_mut().clear();
        let present = [true, true, false, false, false, false, false];
        let values = [1.5, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        let expected = [1.5, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        let result = sub_443720_ce_mismatch(true, present, values, expected, |name| {
            lookups.borrow_mut().push(name.to_string());
            present[CE_TUNING_NAMES.iter().position(|n| *n == name).unwrap()]
        });
        assert!(result);
        assert_eq!(lookups.borrow().len(), 2);

        assert!(sub_443720_ce_mismatch(
            false,
            [false; 7],
            [0.0; 7],
            [0.0; 7],
            |_| { panic!("lookup must not run") }
        ));
    }

    #[test]
    fn ce_normalize_matches_sub_443370() {
        let mut values = [4.0f32, 7.0, 9.0, 0.0, 0.0, 0.0, 0.0];
        let low = [0.0f32, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0];
        let high = [4.0f32, 5.0, 5.0, 1.0, 1.0, 1.0, 1.0];
        let present = [true, false, true, false, false, false, false];
        let writes = RefCell::new(Vec::new());
        let lookups = RefCell::new(Vec::new());
        let written = sub_443370_normalize_ce(
            true,
            present,
            &mut values,
            low,
            high,
            |name| {
                lookups.borrow_mut().push(name.to_string());
                present[CE_TUNING_NAMES.iter().position(|n| *n == name).unwrap()]
            },
            |value, slot| writes.borrow_mut().push((value, slot)),
        );
        assert_eq!(written, 2);
        assert_eq!(values[0], 1.0);
        assert_eq!(values[1], 7.0);
        assert_eq!(values[2], 2.0);
        assert_eq!(lookups.borrow().len(), 7);
        assert_eq!(*writes.borrow(), vec![(1.0, 0), (2.0, 0)]);

        let mut values = [1.0f32; 7];
        let lookups = RefCell::new(Vec::new());
        let written = sub_443370_normalize_ce(
            false,
            [true; 7],
            &mut values,
            [0.0; 7],
            [1.0; 7],
            |name| {
                lookups.borrow_mut().push(name.to_string());
                false
            },
            |_, _| panic!("write must not run"),
        );
        assert_eq!(written, 0);
        assert!(lookups.borrow().is_empty());
        assert_eq!(values, [1.0; 7]);
    }

    #[test]
    fn bounds_accumulator_matches_sub_432bc0() {
        let mut objects = vec![
            BoundsObject {
                kind: 3,
                point_count: 3,
                link: Some(7),
                points: vec![[1.0, 2.0, 3.0], [-1.0, 5.0, 0.5], [2.0, -2.0, 7.0]],
            },
            BoundsObject {
                kind: 3,
                point_count: 0,
                link: Some(8),
                points: vec![[0.0, 0.0, 0.0]],
            },
            BoundsObject {
                kind: 4,
                point_count: 2,
                link: Some(9),
                points: vec![[0.0, 0.0, 0.0], [4.0, 4.0, 4.0]],
            },
        ];
        let records = sub_432bc0_compute_bounds(&mut objects, 3);
        assert_eq!(objects[0].kind, 5);
        assert_eq!(objects[0].link, Some(0));
        assert_eq!(records[0].flag_48, 1);
        assert_eq!(records[0].old_link, Some(7));
        assert_eq!(records[0].extent, [1.5, 3.5, 3.25]);
        assert_eq!(objects[1].kind, 3);
        assert_eq!(objects[1].link, Some(8));
        assert_eq!(records[1], BoundsRecord::default());
        assert_eq!(objects[2].kind, 4);
        assert_eq!(objects[2].link, Some(9));
        assert_eq!(records[2], BoundsRecord::default());

        let mut objects = vec![BoundsObject {
            kind: 3,
            point_count: 2,
            link: None,
            points: vec![[2.0, 4.0, 6.0], [4.0, 8.0, 10.0]],
        }];
        let records = sub_432bc0_compute_bounds(&mut objects, 0);
        assert_eq!(records[0].flag_48, 0);
        assert_eq!(records[0].extent, [1.0, 2.0, 2.0]);

        let mut empty: Vec<BoundsObject> = Vec::new();
        assert!(sub_432bc0_compute_bounds(&mut empty, 0).is_empty());
    }
}
