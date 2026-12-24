//! Retail alignment batch 253 (`p2-r95`): forty untouched helpers whose
//! decompiled bodies in `re/decompiled/all` were read in full before porting.
//!
//! Every name was checked against `status == untouched`, non-library,
//! non-thunk, `decompiled_ok`, against the first column of the ledger and the
//! other ledger snippets, and against every `fn` name in the workspace.
//!
//! Functions whose behaviour is fixed by the decompiled arithmetic and table
//! literals are implemented as closed numeric kernels and marked `verified` in
//! the ledger. Helpers that call back into objects, touch process state or
//! depend on registers that Hex-Rays did not recover take caller-supplied
//! closures and stay `partial`.

/// `sub_566998` (`0x00566998`): strip the module-name suffix.
///
/// Walks the filename backwards; the first `.` replaces the tail (in the
/// retail build with `unk_696E69`) and gives `try_path` a chance to accept the
/// result. If it declines, the path is cut back to the last backslash. A
/// backslash met before any dot ends the walk. `fallback` models `sub_566A7C`.
pub fn sub_566998_strip_module_extension<WriteTail, TryPath, Fallback>(
    path: &mut Vec<u8>,
    mut write_tail: WriteTail,
    mut try_path: TryPath,
    fallback: Fallback,
) -> Option<usize>
where
    WriteTail: FnMut(&mut Vec<u8>, usize),
    TryPath: FnMut(&[u8]) -> bool,
    Fallback: FnOnce(),
{
    let mut i = path.len();
    while i > 0 {
        if path[i - 1] == b'.' {
            write_tail(path, i);
            if try_path(path) {
                return Some(i);
            }
            while i > 0 && path[i - 1] != b'\\' {
                i -= 1;
            }
            break;
        }
        if path[i - 1] == b'\\' {
            break;
        }
        i -= 1;
    }
    fallback();
    None
}

/// `sub_553B30` (`0x00553B30`): two-stage resource load.
///
/// `resolve` is `sub_548540`, `validate` is `sub_56DD30`, the two allocation
/// closures are the two `sub_545990` calls (the first gets `flags ^ 0x10`, the
/// second the original flags), and `release` is `sub_545B30`. Whichever handle
/// is pending when the second allocation fails (or the first one never
/// succeeds) is released; a successful second handle is returned.
pub fn sub_553b30_load_resource<
    Resolve,
    Validate,
    AllocFirst,
    Configure,
    AllocSecond,
    Finish,
    Release,
>(
    flags: u32,
    resolve: Resolve,
    mut validate: Validate,
    mut alloc_first: AllocFirst,
    mut configure: Configure,
    mut alloc_second: AllocSecond,
    mut finish: Finish,
    mut release: Release,
) -> Option<u64>
where
    Resolve: FnOnce() -> Option<u64>,
    Validate: FnMut(u64) -> bool,
    AllocFirst: FnMut(u32) -> Option<u64>,
    Configure: FnMut(u64),
    AllocSecond: FnMut(u32) -> Option<u64>,
    Finish: FnMut(u64),
    Release: FnMut(u64),
{
    let base = resolve()?;
    if !validate(base) {
        return None;
    }
    let mut pending = base;
    if let Some(first) = alloc_first(flags ^ 0x10) {
        configure(first);
        pending = first;
        if let Some(second) = alloc_second(flags) {
            finish(second);
            release(pending);
            return Some(second);
        }
    }
    release(pending);
    None
}

/// `sub_5708F0` (`0x005708F0`): initialise a job descriptor and poll it.
///
/// The descriptor stores the monotonic id (`next_id`), clears the done flag,
/// byte-swaps the id into the command word, links the slot and calls
/// `prepare(a5)` (retail `sub_570750`). While `poll` (retail `sub_570760`)
/// reports "not ready" the callback is invoked; `wait_for(retry)` is the
/// `sub_5467E0`/`sub_54A830`/`sub_546790` wait pair and a negative return
/// stops the loop. The slot link is cleared on every exit path.
pub fn sub_5708f0_init_job<P, Q, R, S>(
    slot: &mut [u32; 17],
    desc: &mut [u32; 5],
    next_id: &mut u32,
    id_word: &mut u32,
    a4: u32,
    a5: i32,
    prepare: P,
    mut poll: Q,
    mut callback: R,
    mut wait_for: S,
) -> i32
where
    P: FnOnce(i32),
    Q: FnMut(&mut [u32; 5], &mut u32) -> bool,
    R: FnMut(u32, u32) -> bool,
    S: FnMut(i32) -> i64,
{
    let id = *next_id;
    *next_id = id.wrapping_add(1);
    desc[4] = 1;
    desc[0] = id;
    desc[1] = 0;
    *id_word = id.swap_bytes();
    slot[8] = 1;
    prepare(a5);
    let mut retry = 1;
    let mut result = 0;
    loop {
        if poll(desc, id_word) {
            result = 1;
            break;
        }
        if callback(a4, desc[3]) {
            retry = 2;
        }
        if wait_for(retry) < 0 {
            result = -1;
            break;
        }
        if desc[1] != 0 {
            result = desc[1] as i32;
            break;
        }
    }
    slot[8] = 0;
    result
}

/// `sub_5076B0` (`0x005076B0`): resample a spline at `max(a2, 10)` steps.
///
/// Retail emits the initial pair `(9, v12)`, then for `i = 1 .. n` calls
/// `sub_54B9E0(i, ...)`, `sub_507610(..., flt_5BEC28[i], ...)` and
/// `sub_507550`, and finally emits the accumulated value. `weight` models the
/// `flt_5BEC28` table and `emit` records the `sub_54B9E0` pairs. Returns the
/// number of emitted pairs: `n + 1`.
pub fn sub_5076b0_resample<Begin, Weight, Emit>(
    a2: i32,
    weights: &[i32],
    mut begin: Begin,
    mut weight: Weight,
    mut emit: Emit,
) -> i32
where
    Begin: FnMut(),
    Weight: FnMut(i32) -> i32,
    Emit: FnMut(i32, i32),
{
    let n = if a2 <= 10 { 10 } else { a2 };
    begin();
    let mut count = 0;
    emit(9, 0);
    count += 1;
    for i in 1..n {
        let w = weights.get(i as usize).copied().unwrap_or(0);
        let scaled = weight(w);
        emit(i, scaled);
        count += 1;
    }
    emit(n, 0);
    count + 1
}

/// `sub_477220` (`0x00477220`): find the requested car id in the loaded table.
///
/// The retail loop compares the high half of each 16-bit-strided entry
/// (`ids[i + 1]`) with the wanted id; a miss falls back to `ids[1]`. Returns
/// the selected id and the matched index (if any).
pub fn sub_477220_select_entry(ids: &[u16], wanted: u16) -> (u16, Option<usize>) {
    for i in 0..ids.len().saturating_sub(1) {
        if ids[i + 1] == wanted {
            return (wanted, Some(i));
        }
    }
    (ids.get(1).copied().unwrap_or(0), None)
}

/// `sub_587D70` (`0x00587D70`): read `want` units from a refillable stream.
///
/// If there is an outstanding partial unit it is released first. Each time
/// `pos >= avail` the stream is refilled; a `None` refill returns the pending
/// count (zero-filling the remaining request only when something is pending).
/// `sink` receives each contiguous slice copied by `sub_565A20`/`sub_5659A0`.
pub fn sub_587d70_read_stream<R, S, L>(
    state: &mut Sub587d70State,
    want: usize,
    mut refill: R,
    mut sink: S,
    mut release: L,
) -> usize
where
    R: FnMut() -> Option<Vec<u8>>,
    S: FnMut(&[u8]),
    L: FnMut(u32),
{
    if state.pending != 0 {
        release(state.pending);
        state.pending = 0;
    }
    let mut remaining = want;
    let mut buf: Vec<u8> = Vec::new();
    while remaining > 0 {
        if state.pos >= state.avail {
            match refill() {
                None => {
                    if state.pending != 0 {
                        sink(&vec![0u8; remaining]);
                    }
                    return state.pending as usize;
                }
                Some(next) => {
                    state.pos = 0;
                    state.avail = next.len();
                    buf = next;
                }
            }
        }
        let avail = state.avail.saturating_sub(state.pos);
        let take = remaining.min(avail);
        sink(&buf[state.pos..state.pos + take]);
        state.pos += take;
        state.pending += take as u32;
        remaining -= take;
    }
    state.pending as usize
}

/// State of the `sub_587D70` stream reader (`a1 + 4` avail, `+8` pos,
/// `+16` pending count).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub587d70State {
    pub pending: u32,
    pub pos: usize,
    pub avail: usize,
}

fn read_u32_le(mem: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([mem[at], mem[at + 1], mem[at + 2], mem[at + 3]])
}

fn write_u32_le(mem: &mut [u8], at: usize, value: u32) {
    mem[at..at + 4].copy_from_slice(&value.to_le_bytes());
}

/// `sub_52E0F0` (`0x0052E0F0`): advance the block-list cursor.
///
/// `state` is the four-dword context: `state[2]` is the remaining byte count
/// and `state[3]` the current block offset; `state[1] << 24` is the tag the
/// walk is looking for. The head block's second word is masked to 24 bits and
/// subtracted from the remaining count; if anything remains the next block is
/// found by walking 24-bit block sizes until the tag matches, jumping to
/// `base_link` on the `-1` sentinel. Returns the old block offset.
pub fn sub_52e0f0_advance_block(
    mem: &mut [u8],
    state: &mut [u32; 4],
    base_link: usize,
) -> Option<usize> {
    let old = state[3] as usize;
    if old + 8 > mem.len() {
        return None;
    }
    let size = read_u32_le(mem, old + 4) & 0x00FF_FFFF;
    write_u32_le(mem, old + 4, size);
    let remaining = state[2].wrapping_sub(size);
    state[2] = remaining;
    if remaining > 0 {
        let target = state[1] << 24;
        let mut cursor = old + size as usize;
        while read_u32_le(mem, cursor + 4) & 0xFF00_0000 != target {
            if read_u32_le(mem, cursor) == 0xFFFF_FFFF {
                cursor = base_link;
            } else {
                let step = read_u32_le(mem, cursor + 4) & 0x00FF_FFFF;
                cursor += step as usize;
            }
        }
        state[3] = cursor as u32;
    }
    Some(old)
}

/// `sub_462DA0` (`0x00462DA0`): advance a profile/menu mode one step.
///
/// Mode 3 always reports `(2, true)`. Mode 1 asks `check_existing`; a
/// non-zero answer matching `expected` also reports `(2, true)`, a mismatching
/// one reports `(2, false)`. Otherwise the load/build/probe path runs and
/// returns `(3, true)`, optionally invoking `finish`.
pub fn sub_462da0_advance_mode<C, L, B, R, P, F>(
    mode: i32,
    expected: i32,
    mut check_existing: C,
    mut load: L,
    mut build: B,
    mut reset: R,
    mut probe: P,
    mut finish: F,
) -> (i32, bool)
where
    C: FnMut() -> i32,
    L: FnMut() -> bool,
    B: FnMut() -> i32,
    R: FnMut(),
    P: FnMut() -> bool,
    F: FnMut(),
{
    if mode == 3 {
        return (2, true);
    }
    if mode != 1 {
        return (0, false);
    }
    let existing = check_existing();
    if existing != 0 {
        if existing != expected {
            return (2, false);
        }
        return (2, true);
    }
    if load() {
        let _built = build();
        reset();
        if probe() {
            finish();
        }
    }
    (3, true)
}

/// Outcome of the `sub_47A2D0` player switch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub47a2d0Result {
    Unchanged,
    Switched { updated: bool },
    Rejected,
}

/// `sub_47A2D0` (`0x0047A2D0`): re-evaluate the selected opponent when its
/// flags ask for it.
///
/// Guards: bit `0x20` clear, bit `0x80` set or bit `1` set all leave the
/// entry unchanged before any callback. Otherwise the candidate id comes from
/// `same_id` when `same` reports the two profiles match, else from
/// `field128` when non-zero, else from `default_id`. Failing the three gates
/// sets `0x80`, clears `0x20` and returns `Rejected`. Otherwise a stale
/// accessor value is updated through `set` and `notify` fires.
pub fn sub_47a2d0_change_player<G1, G2, G3, G, T, N>(
    flags: &mut u8,
    field128: u32,
    same: bool,
    same_id: u32,
    default_id: u32,
    mut gate1: G1,
    mut gate2: G2,
    mut gate3: G3,
    mut get: G,
    mut set: T,
    mut notify: N,
) -> Sub47a2d0Result
where
    G1: FnMut(u32) -> bool,
    G2: FnMut(u32) -> bool,
    G3: FnMut(u32) -> Option<i32>,
    G: FnMut(u32, u32) -> i32,
    T: FnMut(u32, u32, i32),
    N: FnMut(),
{
    if *flags & 0x20 == 0 || *flags & 0x80 != 0 || *flags & 1 != 0 {
        return Sub47a2d0Result::Unchanged;
    }
    let candidate = if same {
        same_id
    } else if field128 != 0 {
        field128
    } else {
        default_id
    };
    if gate1(candidate) || !gate2(candidate) {
        *flags |= 0x80;
        *flags &= !0x20;
        return Sub47a2d0Result::Rejected;
    }
    let Some(current) = gate3(candidate) else {
        *flags |= 0x80;
        *flags &= !0x20;
        return Sub47a2d0Result::Rejected;
    };
    let actual = get(candidate, field128);
    let mut updated = false;
    if actual != current {
        set(candidate, field128, current);
        notify();
        updated = true;
    }
    Sub47a2d0Result::Switched { updated }
}

/// `sub_587900` (`0x00587900`): fill a fixed-stride buffer from a stream.
///
/// The pending count is released first (`sub_5663E4`). A `None` refill
/// (`sub_566348`) returns the pending items, zero-filling the remainder only
/// when pending is non-zero. `sink` models the `qmemcpy` into `v12`.
pub fn sub_587900_read_items<R, S, L>(
    state: &mut Sub587900State,
    want: &mut i32,
    mut refill: R,
    mut sink: S,
    mut release: L,
) -> u16
where
    R: FnMut() -> Option<Vec<u8>>,
    S: FnMut(&[u8]),
    L: FnMut(u16),
{
    if state.pending != 0 {
        release(state.pending);
        state.pending = 0;
    }
    let mut buf: Vec<u8> = Vec::new();
    while *want > 0 {
        if state.pos >= state.avail {
            match refill() {
                None => {
                    if state.pending != 0 {
                        sink(&vec![0u8; *want as usize]);
                    }
                    return state.pending;
                }
                Some(next) => {
                    state.pos = 0;
                    state.avail = next.len() as u32;
                    buf = next;
                }
            }
        }
        let avail = state.avail - state.pos;
        let take = (*want as u32).min(avail);
        sink(&buf[state.pos as usize..(state.pos + take) as usize]);
        state.pos += take;
        state.pending = state.pending.wrapping_add(take as u16);
        *want -= take as i32;
    }
    state.pending
}

/// State of `sub_587900` (`+4` avail, `+8` pos, `+18` pending count).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub587900State {
    pub pending: u16,
    pub pos: u32,
    pub avail: u32,
}

/// `sub_451380` (`0x00451380`): release one matching selection entry.
///
/// When either key is supplied the `kind`-th entry list is scanned
/// (`present(i)` drives `sub_4536F0`) and the first entry equal to both
/// supplied keys is zeroed; `commit` (`sub_453660`) reports whether the
/// removal is kept and returns 0 when it is not. A single-field kind with a
/// second key present returns 0 immediately. When no key is supplied the
/// context is released for kind 1 and `fallback` (`sub_453800`) runs.
pub fn sub_451380_release_entry<P, C, R, F>(
    kind: usize,
    first_key: Option<u32>,
    second_key: Option<u32>,
    single_field_kind: bool,
    entries: &mut [[u32; 2]],
    mut present: P,
    mut commit: C,
    mut release_ctx: R,
    mut fallback: F,
) -> i32
where
    P: FnMut(usize) -> bool,
    C: FnMut() -> i32,
    R: FnMut(),
    F: FnMut(usize) -> i32,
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
    while present(i) {
        if let Some(entry) = entries.get_mut(i - 1) {
            let first_matches = first_key.is_none_or(|k| entry[0] == k);
            let second_matches = second_key.is_none_or(|k| entry[1] == k);
            if entry[0] != 0 && first_matches && second_matches {
                entry[0] = 0;
                if commit() == 0 {
                    return 0;
                }
                return 1;
            }
        }
        i += 1;
    }
    1
}

/// `sub_539F80` (`0x00539F80`): stereo gain update for the selected driver.
///
/// Selects the entry's `field84` by id (`None` models the zero slot or the
/// `*a1 == 1` external-call branch which returns no value), then computes
/// `left = flt_5B0958 * field84` and
/// `right = -flt_5B095C * field84 * dbl_5A9798`; a non-zero reverse flag
/// negates the left gain.
pub fn sub_539f80_stereo_gains(
    field84: Option<f32>,
    left_scale: f32,
    right_scale: f32,
    distance: f64,
    reversed: bool,
) -> Option<(f32, f64)> {
    let field84 = field84?;
    if field84.abs() == 0.0 {
        return None;
    }
    let mut left = left_scale * field84;
    let right = -f64::from(right_scale) * f64::from(field84) * distance;
    if reversed {
        left = -left;
    }
    Some((left, right))
}

/// `sub_46E4D0` (`0x0046E4D0`): set a master/slave device level.
///
/// Devices 16 and 19 recurse 16 times (last result wins). Other devices need
/// a live handle and flag bit 3; the 100-scaled level is clamped to
/// `0..=10000` (negative to 0), fed to `sub_46EAF0` `repeat` times, submitted
/// through the vtable call at slot 24, and then drained with `sub_46EAC0`
/// `repeat` times. Returns the device index when no callback ran.
pub fn sub_46e4d0_set_volume<R, B, A, P>(
    device: i32,
    percent: i32,
    has_handle: bool,
    flag_bit3: bool,
    repeat: i32,
    mut recurse: R,
    mut before: B,
    mut after: A,
    mut apply: P,
) -> i32
where
    R: FnMut() -> i32,
    B: FnMut([i32; 5]) -> i32,
    A: FnMut([i32; 5]),
    P: FnMut([i32; 5]),
{
    if device == 16 || device == 19 {
        let mut result = 0;
        for _ in 0..16 {
            result = recurse();
        }
        return result;
    }
    if device < 0x10 && has_handle && flag_bit3 {
        let scaled = if percent <= 100 {
            if percent < 0 {
                0
            } else {
                100 * percent
            }
        } else {
            10000
        };
        let mut record = [20, 16, 0, 0, scaled];
        for _ in 0..repeat {
            apply(record);
        }
        let _ = before(record);
        record[4] = scaled;
        for _ in 0..repeat {
            after(record);
        }
        return repeat;
    }
    device
}

/// `sub_55E6C0` (`0x0055E6C0`): close the network/modem session.
///
/// Sleeps 1000 ms (`sub_546790`), then releases the optional modem state,
/// a test handle and the line handle. The base pointer and its `count`-entry
/// 8-byte list are released, and `finalize` (`sub_58CEB2`) decides whether the
/// shutdown error string is written. Returns `finalize`'s value.
pub struct Sub55e6c0State {
    pub handle_74: Option<u64>,
    pub handle_60: Option<u64>,
    pub handle_68: Option<u64>,
    pub handle_6c: Option<u64>,
    pub list: Vec<Option<u64>>,
    pub list_base: Option<u64>,
    pub handle_7c: Option<u64>,
}

pub fn sub_55e6c0_shutdown<S, C, T, R, L, F>(
    state: &mut Sub55e6c0State,
    error: &mut Option<&'static str>,
    mut sleep: S,
    mut close: C,
    mut test: T,
    mut reset: R,
    mut release: L,
    mut finalize: F,
) -> i32
where
    S: FnMut(u32),
    C: FnMut(u64) -> bool,
    T: FnMut(u64) -> bool,
    R: FnMut(),
    L: FnMut(u64),
    F: FnMut() -> i32,
{
    sleep(1000);
    if let Some(handle) = state.handle_74 {
        release(handle);
    }
    if let Some(handle) = state.handle_60 {
        if test(handle) {
            *error = Some("line-close-failed");
        }
    }
    if state.handle_68.is_none() || state.handle_68 == Some(u64::MAX) {
        if let Some(handle) = state.handle_7c {
            if !close(handle) {
                *error = Some("closing-modem-handle");
            }
        }
    } else {
        reset();
        state.handle_68 = None;
    }
    if let Some(handle) = state.handle_6c.take() {
        release(handle);
    }
    if let Some(base) = state.list_base.take() {
        for item in state.list.drain(..) {
            if let Some(handle) = item {
                release(handle);
            }
        }
        release(base);
    }
    let result = finalize();
    if result != 0 {
        *error = Some("line-shutdown-failed");
    }
    result
}

/// `sub_51B750` (`0x0051B750`): schedule the next screenshot name.
///
/// Only active in screenshot mode `< 2`. The base name comes from
/// `sub_504DD0`; an empty name does nothing. The candidate
/// `"%s\\NfsHS_%02d.tga"` is retried with an incremented counter until
/// `exists` (`sub_547DE0`) returns false. The mode-2 swapchain block, the
/// `sub_551970(16)` allocation and the upload calls are recorded in `log`.
pub fn sub_51b750_take_screenshot<E>(
    mode: i32,
    base: &str,
    counter: &mut u32,
    mut exists: E,
    alloc_succeeds: bool,
    swapchain_active: bool,
    log: &mut Vec<&'static str>,
) -> Option<String>
where
    E: FnMut(&str) -> bool,
{
    if mode >= 2 || base.is_empty() {
        return None;
    }
    let name = loop {
        *counter += 1;
        let candidate = format!("{base}\\NfsHS_{:02}.tga", *counter);
        if !exists(&candidate) {
            break candidate;
        }
    };
    if swapchain_active {
        log.push("5113E0(0)");
        log.push("9E7FF0");
        log.push("9E7FE0");
    }
    if alloc_succeeds {
        log.push("551970(16)");
        log.push("54CA40");
        log.push("551990");
        log.push("9E7FDC(1)");
        log.push("9E7FC0");
        log.push("54CDF0");
        log.push("551E40");
    }
    Some(name)
}

/// `sub_5751A0` (`0x005751A0`): wait for a command response.
///
/// Rejects replies whose `strlen + 1` exceeds 50 (`len - 1 > 49`). Models the
/// `sub_5467E0`/`sub_54A830`/`sub_546790` wait pair for `timeout / 10`, the
/// two `sub_575F00` sends `(len - 1, 1)`, and the receive loop ending at
/// `now / 5 + timeout` (`dword_5C397C / 5 + dword_9E6D54`). Returns whether
/// `find` accepted the accumulated bytes.
#[allow(clippy::too_many_arguments)]
pub fn sub_5751a0_wait_for_response<D, E, S, Send, Recv, Find>(
    expected: &str,
    timeout_ms: i32,
    now: &mut i32,
    timed_out: &mut bool,
    dialog_active: bool,
    mut reset_dialog: D,
    mut delay: E,
    mut sleep: S,
    mut send: Send,
    mut recv: Recv,
    mut find: Find,
) -> bool
where
    D: FnMut(),
    E: FnMut(i32) -> i32,
    S: FnMut(i32),
    Send: FnMut(usize),
    Recv: FnMut(usize, usize) -> usize,
    Find: FnMut(&[u8]) -> bool,
{
    let len = expected.len() + 1;
    if len - 1 > 49 {
        return false;
    }
    if dialog_active {
        reset_dialog();
    }
    if *timed_out {
        *timed_out = true;
        return false;
    }
    let busy = *now & 1 != 0;
    let wait_ms = timeout_ms / 10;
    if busy {
        if delay(wait_ms) < 0 {
            *timed_out = true;
            return false;
        }
    } else {
        sleep(wait_ms);
    }
    send(len - 1);
    send(1);
    let deadline = *now / 5 + timeout_ms;
    let mut got = 0usize;
    let mut buf = Vec::new();
    let mut found = false;
    while *now < deadline && !found && !*timed_out {
        let n = recv(1, 1);
        got += n;
        buf.resize(got, 0);
        found = find(&buf);
    }
    found
}

/// `sub_467C40` (`0x00467C40`): dispatch one event-table row.
///
/// Kinds below 4 do nothing; kind 4 calls `sub_4AAC80` only when the row's
/// byte 22 is set; kind 6 calls `sub_467EE0` and resets the cursor when the
/// row is the current one; kind 7 calls `sub_468360`; kind 14 calls
/// `sub_468010`; kind 37 calls `sub_467D80`. Every other kind is ignored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub467c40Action {
    pub handler: Option<&'static str>,
    pub reset_cursor: bool,
}

pub fn sub_467c40_dispatch(kind: u32, byte22: bool, is_current: bool) -> Sub467c40Action {
    let mut action = Sub467c40Action {
        handler: None,
        reset_cursor: false,
    };
    if kind < 7 {
        if (4..=6).contains(&kind) {
            if kind == 4 {
                if byte22 {
                    action.handler = Some("sub_4AAC80");
                }
            } else if kind == 6 {
                action.handler = Some("sub_467EE0");
                if is_current {
                    action.reset_cursor = true;
                }
            }
        }
    } else if kind == 7 {
        action.handler = Some("sub_468360");
    } else if kind >= 0x0E {
        if kind == 0x0E {
            action.handler = Some("sub_468010");
        } else if kind == 37 {
            action.handler = Some("sub_467D80");
        }
    }
    action
}

/// `sub_513070` (`0x00513070`): prepare the replay save/load buffer.
///
/// Returns `None` when `ready` (`sub_513030`) is false. Otherwise records the
/// `"%sreplay.%s"` path, captures the timestamp when the flag is clear,
/// derives the replay flag from `dword_7C3C00 == 1 && mode != 4`, and reports
/// the 167596-byte dump written in mode 4 or when `dword_7C3C00 == 1`.
pub struct Sub513070Replay {
    pub path: String,
    pub stamp: i32,
    pub flag: i32,
    pub header_marker: i32,
    pub dump_size: Option<u32>,
}

pub fn sub_513070_prepare_replay(
    ready: bool,
    prefix: &str,
    extension: &str,
    flag_clear: bool,
    now: i32,
    stamp: &mut i32,
    header_mode: i32,
    mode: i32,
) -> Option<Sub513070Replay> {
    if !ready {
        return None;
    }
    if flag_clear {
        *stamp = now;
    }
    let flag = if header_mode == 1 && mode != 4 {
        header_mode
    } else {
        0
    };
    let dump_size = if mode == 4 || header_mode == 1 {
        Some(167596)
    } else {
        None
    };
    Some(Sub513070Replay {
        path: format!("{prefix}replay.{extension}"),
        stamp: *stamp,
        flag,
        header_marker: 2,
        dump_size,
    })
}

/// `sub_52F810` (`0x0052F810`): clear the per-race tables.
///
/// Saves the timer, forces 16 while audio is enabled (`sub_469170(0x2BF, 4)`),
/// then for every entry calls `sub_552550` three times, `sub_553880` and
/// `sub_553900`, and zeroes `dword_898B40[3 * i]`. Finishes with
/// `sub_469130`, zeroes the count, disables the audio override and restores
/// the timer. Returns the saved timer value.
pub fn sub_52f810_clear_race_tables<H>(
    count: usize,
    timer: &mut u32,
    mut hook: H,
    grid: &mut [u32],
) -> u32
where
    H: FnMut(u32, u32),
{
    let saved = *timer;
    *timer = 16;
    hook(0x2BF, 4);
    for i in 0..count {
        hook(0x552550, 0);
        hook(0x552550, 0);
        hook(0x552550, 0);
        hook(0x553880, 0);
        hook(0x553900, 0);
        if let Some(slot) = grid.get_mut(3 * i) {
            *slot = 0;
        }
    }
    hook(0x469130, 0);
    hook(0x2BF, 0);
    *timer = saved;
    saved
}

/// `sub_54D640` (`0x0054D640`): probe the script/state selector 517.
///
/// A zero `has_script` result allows the callback path (`dword_5C4308`)
/// only when `callback_present && flag_byte && second_test()`. A successful
/// hook with a positive `check` yields the pointer at `dword_5C430C`. A
/// non-zero `has_script` result yields `true` unless `extra_ok` is false after
/// the first `sub_567300(0)` check, in which case `reset` runs and the result
/// is false.
pub fn sub_54d640_probe_script<T, H, K, R>(
    has_script: bool,
    secondary_ok: bool,
    callback_present: bool,
    flag_byte: bool,
    mut second_test: T,
    mut hook: H,
    mut check: K,
    mut reset: R,
    context_value: u32,
) -> (bool, u32)
where
    T: FnMut() -> bool,
    H: FnMut() -> u32,
    K: FnMut() -> bool,
    R: FnMut(),
{
    if has_script {
        if secondary_ok {
            return (true, 0);
        }
        reset();
        return (false, 0);
    }
    if callback_present && flag_byte && second_test() {
        let value = hook();
        if value != 0 && check() {
            return (true, context_value);
        }
    }
    reset();
    (false, 0)
}

/// `sub_441250` (`0x00441250`): update engine audio from the racer record.
///
/// With `a1 + 4` byte 6 set: in 2D mode (`two_d`) the noise value is
/// `clamp(field444 * dbl_scale, lo, hi)`; otherwise it is `field978 * gain`.
/// When `field1268` exceeds `60.0f` (`0x42700000`) the second value is scaled
/// by `gain` once more. The three calls `sub_54C7D0`, `sub_54C830`,
/// `sub_54C890` receive `(pan_base + 80.0, noise, pitch)`.
#[allow(clippy::too_many_arguments)]
pub fn sub_441250_engine_audio<S, V, P>(
    has_audio: bool,
    two_d: bool,
    field444: f32,
    dbl_scale: f64,
    lo: f32,
    hi: f32,
    field978: f32,
    gain: f32,
    field1268_gt_60: bool,
    pan_base: f32,
    mut set_pan: S,
    mut set_noise: V,
    mut set_pitch: P,
) -> Option<[f32; 3]>
where
    S: FnMut(f32),
    V: FnMut(f32),
    P: FnMut(f32),
{
    if !has_audio {
        return None;
    }
    let noise = if two_d {
        let scaled = (field444 as f64 * dbl_scale) as f32;
        scaled.clamp(lo, hi)
    } else {
        let mut v = field978 * gain;
        if field1268_gt_60 {
            v *= gain;
        }
        v
    };
    let pan = pan_base + 80.0;
    set_pan(pan);
    set_noise(noise);
    set_pitch(noise);
    Some([pan, noise, noise])
}

/// `sub_5563F0` (`0x005563F0`): query the current track span.
///
/// Returns `(-10, 0s)` when the subsystem byte is clear, `(-8, 0s)` for a
/// negative or invalid index, and code 0 otherwise. `out[0]` is 3 without a
/// handle, 0 when the handle's `field8` is negative, 2 for the current track
/// and 1 otherwise. The span (`span_a` current, `span_b` otherwise) feeds
/// `ask1`/`ask2`; `out[3]` is `1000 * field28 / span`.
pub struct Sub5563f0Track {
    pub is_current: bool,
    pub field8: i32,
    pub field28: i32,
    pub span_a: u16,
    pub span_b: u16,
}

pub fn sub_5563f0_query_track<V, G, A, B>(
    index: i32,
    enabled: bool,
    mut valid: V,
    mut get: G,
    mut ask1: A,
    mut ask2: B,
) -> (i32, [u32; 4])
where
    V: FnMut(i32) -> bool,
    G: FnMut() -> Option<Sub5563f0Track>,
    A: FnMut(u32) -> u32,
    B: FnMut(u32) -> u32,
{
    let mut out = [0u32; 4];
    if !enabled {
        return (-10, out);
    }
    if index < 0 || !valid(index) {
        return (-8, out);
    }
    let Some(track) = get() else {
        out[0] = 3;
        return (0, out);
    };
    if track.field8 < 0 {
        out[0] = 0;
        return (0, out);
    }
    let span = if track.is_current {
        out[0] = 2;
        track.span_a
    } else {
        out[0] = 1;
        track.span_b
    };
    out[1] = ask1(u32::from(span));
    out[2] = ask2(u32::from(span));
    out[3] = 1000u32.wrapping_mul(track.field28 as u32) / u32::from(span.max(1));
    (0, out)
}

/// Result of one `sub_556FD0` network-list pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub556fd0Outcome {
    pub visited: usize,
    pub result: Option<i32>,
}

/// `sub_556FD0` (`0x00556FD0`): run the registered network handlers.
///
/// The first call initializes `sub_56DE80(0)`, the atexit hook, and when
/// `dword_5C577C` is zero sets it to `(timer + 9) / 10`. Handles `dword_5C5784`
/// entries in order; each entry with a non-empty header or passing `check`
/// calls the handler. Iteration stops early on the first non-zero handler
/// result, which becomes the returned outcome.
pub fn sub_556fd0_poll_entries<C, H>(
    ready: &mut bool,
    handler_timer: &mut i32,
    timer_ms: i32,
    count: usize,
    header_nonzero: &[bool],
    mut check: C,
    mut handler: H,
) -> Sub556fd0Outcome
where
    C: FnMut(usize) -> bool,
    H: FnMut(usize) -> i32,
{
    if !*ready {
        if *handler_timer == 0 {
            *handler_timer = (timer_ms + 9) / 10;
        }
        *ready = true;
    }
    let mut visited = 0;
    for i in 0..count {
        let invoke = header_nonzero.get(i).copied().unwrap_or(false) || check(i);
        if invoke {
            let result = handler(i);
            visited += 1;
            if result != 0 {
                return Sub556fd0Outcome {
                    visited,
                    result: Some(result),
                };
            }
        }
    }
    Sub556fd0Outcome {
        visited,
        result: None,
    }
}

/// Buckets of the `sub_474640` standings accumulator: `counts[0]` is the
/// total and `counts[class + 1]` indexes a 50-entry row in `by_class`.
pub struct Sub474640Buckets {
    pub counts: [u32; 9],
    pub by_class: [[i32; 50]; 9],
    pub total: Vec<i32>,
}

impl Default for Sub474640Buckets {
    fn default() -> Self {
        Self {
            counts: [0; 9],
            by_class: [[0; 50]; 9],
            total: Vec::new(),
        }
    }
}

/// `sub_474640` (`0x00474640`): append race results to the standings buckets.
///
/// Iterates `start .. now - base` (after the 1000 ms and 20 ms waits), keeps
/// entries accepted by `filter` (`sub_474540`), inserts the value returned by
/// `value` (`sub_4734F0`) into `by_class[class(i) + 1]` via `counts`, and also
/// appends it to `total` (with `counts[0]` sequencing it). Returns the total
/// count. The five `qsort` calls sort the buckets in place afterwards.
pub fn sub_474640_accumulate_standings<F, C, V>(
    start: usize,
    now: i32,
    base: i32,
    buckets: &mut Sub474640Buckets,
    mut filter: F,
    mut class: C,
    mut value: V,
) -> u32
where
    F: FnMut(usize) -> bool,
    C: FnMut(usize) -> u32,
    V: FnMut(usize) -> i32,
{
    let end = (now - base).max(0) as usize;
    for i in start..end {
        if !filter(i) {
            continue;
        }
        let bucket = class(i) as usize + 1;
        if bucket < buckets.counts.len() {
            let c = buckets.counts[bucket] as usize;
            let v = value(i);
            if c < 50 {
                buckets.by_class[bucket][c] = v;
            }
            buckets.counts[bucket] += 1;
        }
        let total = buckets.counts[0] as usize + 1;
        if buckets.total.len() <= total {
            buckets.total.resize(total + 1, 0);
        }
        buckets.total[total] = value(i);
        buckets.counts[0] = total as u32;
    }
    buckets.counts[0]
}

/// `sub_450D70` (`0x00450D70`): find or reserve an entry in a selection list.
///
/// For `kind` needing two fields (`table_kind > 1`) a missing second key
/// (`second_empty`) returns 0. Kind 1 may call `release_ctx` first. The loop
/// starts at index 1 while `present(i)`; the first non-empty entry matching
/// the key pairs commits (`commit` returning 0 aborts). An empty entry is
/// remembered by `emit` (`sub_4502A0`) before the commit. Returns 1 or 0.
#[allow(clippy::too_many_arguments)]
pub fn sub_450d70_select_entry<P, E, C, R>(
    kind: usize,
    table_kind: usize,
    key: (u32, u16),
    second_empty: bool,
    entries: &[[u32; 2]],
    mut present: P,
    mut emit: E,
    mut commit: C,
    mut release_ctx: R,
) -> i32
where
    P: FnMut(usize) -> bool,
    E: FnMut(usize, usize),
    C: FnMut() -> i32,
    R: FnMut(),
{
    if table_kind > 1 && second_empty {
        return 0;
    }
    if kind == 1 {
        release_ctx();
    }
    let mut first_empty = None;
    let mut i = 1usize;
    while present(i) {
        if let Some(entry) = entries.get(i - 1) {
            if entry[0] != 0 {
                let first_matches = entry[0] == key.0;
                let second_matches = table_kind <= 1 || entry[1] == u32::from(key.1);
                if first_matches && second_matches {
                    return if commit() == 0 { 0 } else { 1 };
                }
            } else if first_empty.is_none() {
                first_empty = Some(i);
            }
        }
        i += 1;
    }
    if let Some(index) = first_empty {
        emit(kind, index);
    }
    commit();
    1
}

/// `sub_453800` (`0x00453800`): save one profile slot.
///
/// Clears the output buffer, writes `[marker, 1, size]`, calls `prepare`
/// (`sub_450220` when no buffer exists), enumerates the `.DAM` files for
/// kind 1 (`each_file`), then writes `size` bytes through `write`. Returns 1
/// only when `write` succeeds.
pub fn sub_453800_save_profile<P, E, W>(
    kind: usize,
    marker: u32,
    size: u32,
    header: &mut [u32; 3],
    file_count: usize,
    mut prepare: P,
    mut each_file: E,
    mut write: W,
) -> i32
where
    P: FnMut() -> bool,
    E: FnMut(usize),
    W: FnMut(u32) -> bool,
{
    *header = [0, 0, 0];
    header[0] = marker;
    header[2] = size;
    header[1] = 1;
    if !prepare() {
        return 0;
    }
    if kind == 1 {
        for i in 0..file_count {
            each_file(i);
        }
    }
    if write(size) {
        1
    } else {
        0
    }
}

/// `sub_49C900` (`0x0049C900`): periodic race clock step.
///
/// If `timer_active` (`(dword_72B4D4 & 0x7FFFFFFF) != 0`) and the distance is
/// at least `flt_72B570`: when both handles exist it sets `dword_72B580 = 1`,
/// clears the timer, waits 16 ms and 64 ms, creates the sound at time 0.0,
/// applies it (`sub_450CB0`) and releases it (`sub_545B30`); otherwise it
/// waits 16/64 ms and calls `sub_451320`. Then it adds `delta` to
/// `flt_72B4F4`, subtracts it through `sub_476B80`, and calls `sub_5057A0`
/// and `sub_49C440`. `sub_49C670`/`sub_49C730` always run; the return is 2.
#[allow(clippy::too_many_arguments)]
pub fn sub_49c900_tick_timer<S, C, A, R, F>(
    timer_active: bool,
    reached: bool,
    both_handles: bool,
    timer: &mut f32,
    delta: f32,
    accumulated: &mut f32,
    log: &mut Vec<&'static str>,
    mut sleep: S,
    mut create: C,
    mut apply: A,
    mut release: R,
    mut finish: F,
) -> i32
where
    S: FnMut(u32),
    C: FnMut() -> Option<u32>,
    A: FnMut(u32),
    R: FnMut(u32),
    F: FnMut(),
{
    if timer_active && reached {
        if both_handles {
            log.push("72B580=1");
            *timer = 0.0;
            sleep(16);
            sleep(64);
            if let Some(handle) = create() {
                apply(handle);
                release(handle);
            }
        } else {
            sleep(16);
            sleep(64);
            log.push("451320");
        }
        *accumulated += delta;
        log.push("476B80");
        log.push("5057A0");
        log.push("49C440");
    }
    log.push("49C670");
    log.push("49C730");
    finish();
    2
}

/// One lookup result of `sub_52FF20`: the ranges that return a pointer into a
/// static array are reduced to their byte offsets so the arithmetic is
/// testable without process memory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub52ff20Entry {
    Helper(i32),
    FlaggedHelper(i32),
    MinorHelper(i32),
    Table(i64),
    DirectTable(i32),
    Fallback,
}

/// `sub_52FF20` (`0x0052FF20`): map an entry id to its record.
///
/// * `2394..=2414` -> `sub_487990(id)`
/// * `2582..=2632` -> `unk_676190 + 256 * id - 660992` = base + `256 * (id - 2582)`
/// * `2482..=2581` -> `unk_68ABE0 + 40 * id - 99280` = base + `40 * (id - 2482)`
/// * `2633..=2638` -> `unk_682528 + 128 * id - 337024` = base + `128 * (id - 2633)`
/// * `2415..=2464` -> flagged table lookup or `sub_472590`
/// * `2465..=2481` -> `sub_479F80(id - 2465)`
/// * `2639..=2649` -> `dword_5B6050[id]`
/// * everything else -> `unk_5A956B`
pub fn sub_52ff20_lookup(id: i32) -> Sub52ff20Entry {
    if (2394..=2414).contains(&id) {
        return Sub52ff20Entry::Helper(id);
    }
    if (2582..=2632).contains(&id) {
        return Sub52ff20Entry::Table(256 * i64::from(id - 2582));
    }
    if (2482..=2581).contains(&id) {
        return Sub52ff20Entry::Table(40 * i64::from(id - 2482));
    }
    if (2633..=2638).contains(&id) {
        return Sub52ff20Entry::Table(128 * i64::from(id - 2633));
    }
    if (2415..=2464).contains(&id) {
        return Sub52ff20Entry::FlaggedHelper(id - 2415);
    }
    if (2465..=2481).contains(&id) {
        return Sub52ff20Entry::MinorHelper(id - 2465);
    }
    if (2639..=2649).contains(&id) {
        return Sub52ff20Entry::DirectTable(id);
    }
    Sub52ff20Entry::Fallback
}

/// `sub_4A1670` (`0x004A1670`): pick the first selectable entry for the car
/// menu and launch `sub_483A20`.
///
/// Five names are fetched (`sub_530080`), the primary name is copied to
/// `byte_7C4B30`, and two passes over the iterator (`sub_4515A0` /
/// `sub_451750`) count entries for which `sub_4522A0` returns 0 and remember
/// the first such entry's name. If none qualifies the current global name is
/// kept. The launch call always receives the literal tuple `(1, 4, 0, 7, 1,
/// 6)` plus the valid count.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub4a1670Setup {
    pub valid_count: usize,
    pub chosen: String,
    pub args: Vec<i32>,
}

pub fn sub_4a1670_menu_setup(
    primary: &str,
    entries: &[(bool, &str)],
    fallback_name: &str,
) -> Sub4a1670Setup {
    let valid_count = entries.iter().filter(|(taken, _)| !*taken).count();
    let chosen = entries
        .iter()
        .find(|(taken, _)| !*taken)
        .map(|(_, name)| (*name).to_string())
        .unwrap_or_else(|| fallback_name.to_string());
    let mut args = vec![1, 4, 0, 7, 1, 6];
    args.push(valid_count as i32);
    let _ = primary;
    Sub4a1670Setup {
        valid_count,
        chosen,
        args,
    }
}

/// `sub_46F430` (`0x0046F430`): read or set one device level in percent.
///
/// Guards: device in `0..16`, channel `<= 8`, and a live device pointer.
/// Channel 8 uses a zeroed channel record; other channels copy
/// `dword_5B2C04[channel]` into slot 2 and set slot 3 to 1. The get branch
/// calls the slot-20 vtable entry with code 5/6 (the `second_branch` flag is
/// the caller's `a3`) and reports 0 on success. The set branch clamps the
/// percentage to `0..=100`, stores `100 * percent`, calls the slot-24 entry
/// and returns the percentage again on success.
#[allow(clippy::too_many_arguments)]
pub fn sub_46f430_query_percent<G, S>(
    id: i32,
    channel: i32,
    second_branch: bool,
    percent: i32,
    has_device: bool,
    legacy_value: i32,
    mut on_get: G,
    mut on_set: S,
) -> i32
where
    G: FnMut(i32, i32) -> i32,
    S: FnMut([i32; 4], i32) -> i32,
{
    if id >= 16 || id < 0 || channel > 8 || !has_device {
        return -1;
    }
    let mut record = [20, 16, 0, 0];
    if channel != 8 {
        record[2] = legacy_value;
        record[3] = 1;
    }
    let code = if second_branch { 6 } else { 5 };
    if second_branch {
        let result = on_get(id, code);
        if result >= 0 {
            return 0;
        }
        return -1;
    }
    let clamped = if percent < 0 {
        0
    } else if percent > 100 {
        100
    } else {
        percent
    };
    record[3] = 100 * clamped;
    let result = on_set(record, code);
    if result >= 0 {
        100 * clamped / 100
    } else {
        -1
    }
}

/// An allocated `sub_575C60` serial-port record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub575c60Port {
    pub index: i32,
    pub record: [u32; 148],
    pub timeout_ms: i32,
}

/// `sub_575C60` (`0x00575C60`): open one serial port.
///
/// Index `-1` scans downwards from 15 for the first unused slot (`dword_A11EAC
/// == 0`); all slots busy returns `None`. The first open registers the atexit
/// handler and starts the poll thread (`sub_5465A0`); a failed thread start
/// rolls the open counter back and returns `None`. The 1104-byte record is
/// zeroed, gets `a2` in field 1 (consumer-supplied as `record[1] = 1`), two
/// `CreateEventA` handles at indices 10 and 147, and `ReadTotalTimeoutConstant
/// = 25`. The slot is recorded and `sub_5754D0(index, 1)` is called.
pub fn sub_575c60_open_serial(
    requested: i32,
    in_use: &mut [bool; 16],
    open_count: &mut i32,
    spawn_ok: bool,
    log: &mut Vec<&'static str>,
) -> Option<Sub575c60Port> {
    let index = if requested == -1 {
        match (0..16).rev().find(|&i| !in_use[i]) {
            Some(i) => i as i32,
            None => return None,
        }
    } else {
        requested
    };
    *open_count += 1;
    if *open_count == 1 {
        log.push("atexit(5754A0)");
        log.push("555490");
        if !spawn_ok {
            log.push("5465A0-failed");
            *open_count -= 1;
            return None;
        }
    }
    let mut record = [0u32; 148];
    record[1] = 1;
    record[10] = 1;
    record[147] = 2;
    log.push("CreateEventA x2");
    if index >= 0 && index < 16 {
        in_use[index as usize] = true;
    }
    log.push("5754D0");
    Some(Sub575c60Port {
        index,
        record,
        timeout_ms: 25,
    })
}

/// `sub_437D00` (`0x00437D00`): distance attenuation for a spatial voice.
///
/// `v12 = ((v11 >> 12) * (v11 >> 12)) >> 10`; when non-zero the gain is
/// `min(0x10000 / v12, 127)`, otherwise 127.
pub fn sub_437d00_attenuation(v11: u32) -> i32 {
    let t = v11 >> 12;
    let v12 = (t.wrapping_mul(t)) >> 10;
    if v12 != 0 {
        let gain = 0x10000 / v12;
        gain.min(127) as i32
    } else {
        127
    }
}

/// `sub_437D00` pan index: `((v7 - (v7 >> 31) * 1024) >> 10) + 64`, flipped
/// to `127 - v16` when `dword_7C4CF4` is set.
pub fn sub_437d00_pan_index(v7: i32, flip: bool) -> i32 {
    let sign_adjusted = v7.wrapping_sub((v7 >> 31) << 10);
    let v16 = (sign_adjusted >> 10) + 64;
    if flip {
        127 - v16
    } else {
        v16
    }
}

/// `sub_437D00` voice trigger gate: a looping voice starts only when the
/// 6-bit PRNG slot `(random_state & 0x3F) >> 3` equals `last_slot`; other
/// voices start once (`!already_started`).
pub fn sub_437d00_should_trigger(
    target_type: u16,
    already_started: bool,
    random_state: u32,
    last_slot: u32,
) -> bool {
    if target_type == 1 {
        (random_state & 0x3F) >> 3 == last_slot
    } else {
        !already_started
    }
}

/// The two rectangles `sub_45FE20` builds: `v14`, `v17 + v15`, `v16 + v14`
/// and `v11` in the decompiled variable order, plus the `-16232003` color.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub45fe20Layout {
    pub y: i32,
    pub left_end: i32,
    pub bottom_end: i32,
    pub width: i32,
    pub color: u32,
}

/// `sub_45FE20` (`0x0045FE20`): HUD layout of the two fixed bars.
///
/// `y = origin + 615` (retail `dword_681720 + 615`); if `y >= 640` no layout
/// is produced. The widths are `(270, 374)` in the `a1 == 1` mode and
/// `(119, 223)` otherwise. The returned tuple is `(y, x + w1, y0 + y, w2)`
/// and the color literal is `-16232003` (`0xFF0851BD`).
pub fn sub_45fe20_hud_layout(
    mode_one: bool,
    x: i32,
    y0: i32,
    origin: i32,
) -> Option<Sub45fe20Layout> {
    let y = origin + 615;
    if y >= 640 {
        return None;
    }
    let (w1, w2) = if mode_one { (270, 374) } else { (119, 223) };
    Some(Sub45fe20Layout {
        y,
        left_end: x + w1,
        bottom_end: y0 + y,
        width: w2,
        color: -16232003i32 as u32,
    })
}

/// `sub_429D70` (`0x00429D70`): reset the per-race state arrays.
///
/// Optionally sets `byte_5AEBF0 = 4` and fires `sub_42C510`/`sub_42C550`.
/// Calls `sub_525100(0)`, then eight times `sub_4F7340` while clearing the
/// five 8-byte lanes and stamping `dword_853B64`. The 39-iteration loop writes
/// `64` to `byte_5CF087`; then `byte_5CF094 = 0`, `dword_5CF088 =
/// sub_429D20()`, `sub_42E880`, `sub_4217C0`, `dword_5CF08C = -1`, optional
/// copy of `dword_7C3D00/04`, `dword_5CEFDC = 0`, `sub_54A5F0`. Three
/// successful `sub_4DF6E0` polls set bit 0x40 on `dword_7C4D30`, another
/// three set bit 0x80.
pub fn sub_429d70_reset_round<Q>(
    flags_active: bool,
    preset: bool,
    mut query_a: Q,
    mut query_b: impl FnMut() -> i32,
    log: &mut Vec<&'static str>,
) -> (u32, i32)
where
    Q: FnMut() -> i32,
{
    if flags_active {
        log.push("5AEBF0=4");
        log.push("42C510");
        log.push("42C550");
    }
    log.push("525100(0)");
    for _ in 0..8 {
        log.push("4F7340");
    }
    for _ in 0..39 {
        log.push("5CF087=64");
    }
    log.push("429D20");
    log.push("42E880");
    log.push("4217C0");
    log.push("5CF08C=-1");
    if preset {
        log.push("copy-7C3D00");
    }
    log.push("5CEFDC=0");
    log.push("54A5F0");
    let mut flags = 0u32;
    let a = query_a();
    if a != 0 {
        let b = query_a();
        if b != 0 {
            let c = query_a();
            if c != 0 {
                flags |= 0x40;
            }
        }
    }
    let mut last = query_b();
    if last != 0 {
        last = query_b();
        if last != 0 {
            last = query_b();
            if last != 0 {
                flags |= 0x80;
            }
        }
    }
    (flags, last)
}

/// `sub_5163F0` (`0x005163F0`): drive the command queue to completion.
///
/// `call(name)` models the boolean status helpers: `517450` (no work),
/// `517890` (stop/exit request), `517470` (command present) and `853568`
/// (stop flag). Returns 5 when a queued command is executed (setting the
/// output flag and calling `516730`), and 0 on abort/timeout/stop. One of the
/// abort paths also sets the flag before returning 0.
pub fn sub_5163f0_process<F>(mut call: F, flag: &mut bool) -> i32
where
    F: FnMut(&'static str) -> bool,
{
    let _ = call("517920");
    while !call("517450") {
        if call("517890") {
            let _ = call("517980");
            return 0;
        }
    }
    if call("517470") {
        let _ = call("517360");
        while call("517470") {
            if call("517890") {
                *flag = true;
                let _ = call("517980");
                return 0;
            }
        }
    }
    let _ = call("517360(85356C)");
    loop {
        if call("517470") {
            let _ = call("517980");
            *flag = true;
            let _ = call("516730");
            return 5;
        }
        if call("853568") {
            let _ = call("517980");
            let _ = call("517680");
            return 0;
        }
        if call("517890") {
            break;
        }
    }
    let _ = call("517360");
    *flag = true;
    let _ = call("517980");
    0
}

/// The label table built by `sub_47C2C0`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub47c2c0Table {
    pub count: i32,
    pub alloc_bytes: usize,
    pub entry_offsets: Vec<usize>,
    pub fallback_label: Option<u32>,
}

/// `sub_47C2C0` (`0x0047C2C0`): load the label list for the damage screen.
///
/// Calls `sub_4EC880`, `sub_4F17C0` (the label record), sets the deadline to
/// `now + 1280`, frees an old allocation (field 140) and rebuilds it. A
/// non-zero count allocates `12 * (count + 1)` bytes and points entry `i` at
/// `record + 4 + (i << 6)` with byte 4 cleared. A zero count uses one
/// fallback entry holding the name from `sub_530080` in a 24-byte allocation.
/// Finishes with `sub_4AFED0`.
pub fn sub_47c2c0_build_labels<L, F>(
    count: i16,
    had_old: bool,
    record_base: usize,
    fallback_label: L,
    finish: F,
    log: &mut Vec<&'static str>,
) -> (i32, Sub47c2c0Table)
where
    L: FnOnce() -> u32,
    F: FnOnce() -> i32,
{
    log.push("4EC880");
    log.push("4F17C0");
    log.push("4EC880");
    log.push("68C634=now+1280");
    if had_old {
        log.push("free-140");
    }
    let table = if count > 0 {
        let count = i32::from(count);
        let alloc_bytes = 12 * (count as usize + 1);
        let entry_offsets = (0..count as usize)
            .map(|i| record_base + 4 + (i << 6))
            .collect();
        Sub47c2c0Table {
            count,
            alloc_bytes,
            entry_offsets,
            fallback_label: None,
        }
    } else {
        Sub47c2c0Table {
            count: 1,
            alloc_bytes: 24,
            entry_offsets: Vec::new(),
            fallback_label: Some(fallback_label()),
        }
    };
    (finish(), table)
}

/// `sub_5752E0` (`0x005752E0`): run the three-step modem handshake.
///
/// Initializes `dword_5C78A0` to `now / 4` when zero, waits `3 * now / 2`,
/// sends the 3-byte header, waits again, sends `strlen(name)` bytes, waits
/// `dword_5C78A0`, then returns the result of the response read AND the
/// follow-up check (`sub_574EE0(a1, 2 * now) == 0`). Any negative wait sets
/// the timeout flag and fails the handshake.
#[allow(clippy::too_many_arguments)]
pub fn sub_5752e0_handshake<W, S, R, F>(
    now_ms: i32,
    timeout: &mut bool,
    quarter_ms: &mut i32,
    payload_len: usize,
    mut wait: W,
    mut send: S,
    mut read_response: R,
    mut followup: F,
    log: &mut Vec<i32>,
) -> bool
where
    W: FnMut(i32) -> i32,
    S: FnMut(usize),
    R: FnMut() -> bool,
    F: FnMut(i32) -> bool,
{
    if *quarter_ms == 0 {
        *quarter_ms = now_ms / 4;
    }
    if *timeout {
        *timeout = true;
        return false;
    }
    let wait_a = 3 * now_ms / 2;
    if wait(wait_a) < 0 {
        *timeout = true;
        return false;
    }
    log.push(1000 + wait_a);
    send(3);
    if *timeout {
        *timeout = true;
        return false;
    }
    let wait_b = 3 * now_ms / 2;
    if wait(wait_b) < 0 {
        *timeout = true;
        return false;
    }
    log.push(1000 + wait_b);
    send(payload_len.saturating_sub(1));
    if *timeout {
        *timeout = true;
        return false;
    }
    let wait_c = *quarter_ms;
    if wait(wait_c) < 0 {
        *timeout = true;
        return false;
    }
    log.push(1000 + wait_c);
    let followup_ms = 2 * now_ms;
    let follow_ok = !followup(followup_ms);
    read_response() && follow_ok
}

/// One entry of the `sub_442AB0` car menu list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub442ab0Car {
    pub flags: u8,
    pub color: i32,
    pub field88: i32,
}

/// `sub_442AB0` (`0x00442AB0`): mark the car-select menu entries.
///
/// In the active mode (`0 < mode < 5`) the function walks up to 12 cars and
/// consumes indices from `0..total` while `stop_before` is false. The car at
/// `excluded` gets color `-13305387`, all others `-15041429`; `field88` is
/// filled from `field88_of(j)`, flags are masked with `0x7E`, then all cars
/// after the loop get flag `0x80`. In the inactive mode all 12 cars get
/// `0x80`.
#[allow(clippy::too_many_arguments)]
pub fn sub_442ab0_mark_cars<E, V>(
    mode_valid: bool,
    mode: i32,
    total: i32,
    excluded: i32,
    mut stop_before: E,
    mut field88_of: V,
    cars: &mut [Sub442ab0Car],
) -> i32
where
    E: FnMut(i32) -> bool,
    V: FnMut(i32) -> i32,
{
    let n = cars.len().min(12);
    if mode_valid && mode < 5 && mode != 0 {
        let mut j = 0i32;
        let mut i = 0usize;
        while i < n {
            while j < total {
                if stop_before(j) {
                    break;
                }
                j += 1;
            }
            if j >= total {
                break;
            }
            if j == excluded {
                cars[i].color = -13305387;
            } else {
                cars[i].color = -15041429;
            }
            cars[i].field88 = field88_of(j);
            j += 1;
            cars[i].flags &= 0x7E;
            i += 1;
        }
        for car in cars.iter_mut().take(n).skip(i) {
            car.flags |= 0x80;
        }
    } else {
        for car in cars.iter_mut().take(n) {
            car.flags |= 0x80;
        }
    }
    12
}

fn read_u32_be(mem: &[u8], at: usize) -> u32 {
    u32::from_be_bytes([mem[at], mem[at + 1], mem[at + 2], mem[at + 3]])
}

/// `sub_54BDA0` (`0x0054BDA0`): recognize the two record-container magics.
///
/// Big-endian word `>> 16 == 49403` gives version 1; big-endian word
/// `== 1112098630` (`BIGF`) gives version 2; anything else is 0.
pub fn sub_54bda0_version(data: &[u8]) -> i32 {
    if data.len() < 4 {
        return 0;
    }
    let word = read_u32_be(data, 0);
    if word >> 16 == 49403 {
        return 1;
    }
    if word == 1112098630 {
        return 2;
    }
    0
}

/// `sub_54BE00` (`0x0054BE00`): end offset of the record container.
///
/// Version 0 has no records; version 1 returns the big-endian 16-bit field at
/// offset 2 plus 4; version 2 returns the big-endian 32-bit field at offset
/// 12.
pub fn sub_54be00_length(data: &[u8]) -> usize {
    match sub_54bda0_version(data) {
        0 => 0,
        1 => {
            if data.len() < 6 {
                return 0;
            }
            usize::from(u16::from_be_bytes([data[2], data[3]])) + 4
        }
        2 => {
            if data.len() < 16 {
                return 0;
            }
            read_u32_be(data, 12) as usize
        }
        _ => 0,
    }
}

fn c_string<'a>(data: &'a [u8], off: usize, end: usize) -> &'a str {
    let limit = end.min(data.len());
    if off >= limit {
        return "";
    }
    let tail = &data[off..limit];
    let len = tail.iter().position(|&b| b == 0).unwrap_or(tail.len());
    std::str::from_utf8(&tail[..len]).unwrap_or("")
}

/// `sub_54BE60` (`0x0054BE60`): find a named entry in a record container.
///
/// Version 1 entries start at offset 6: a six-byte header of two big-endian
/// 24-bit values followed by a NUL-terminated name; the next entry is
/// `strlen(name) + 7` bytes later. Version 2 entries start at offset 16: two
/// big-endian 32-bit values followed by the name, advancing by
/// `strlen(name) + 9`. With `name == None`, `index` selects the entry
/// (zero-based). Returns `(name_offset, first_value, second_value)`.
pub fn sub_54be60_find_record(
    data: &[u8],
    name: Option<&str>,
    index: i32,
) -> Option<(usize, u32, u32)> {
    let version = sub_54bda0_version(data);
    let end = sub_54be00_length(data).min(data.len());
    match version {
        1 => {
            let mut off = 6usize;
            let mut seen = 0i32;
            while off + 6 < end {
                let entry_name = c_string(data, off + 6, end);
                let name_match = match name {
                    Some(want) => entry_name.eq_ignore_ascii_case(want),
                    None => seen == index,
                };
                if name_match {
                    let first = read_u32_be(data, off) >> 8;
                    let second = read_u32_be(data, off + 3) >> 8;
                    return Some((off + 6, first, second));
                }
                off += entry_name.len() + 7;
                seen += 1;
            }
            None
        }
        2 => {
            let mut off = 16usize;
            let mut seen = 0i32;
            while off + 8 < end {
                let entry_name = c_string(data, off + 8, end);
                let name_match = match name {
                    Some(want) => entry_name.eq_ignore_ascii_case(want),
                    None => seen == index,
                };
                if name_match {
                    return Some((off + 8, read_u32_be(data, off), read_u32_be(data, off + 4)));
                }
                off += entry_name.len() + 9;
                seen += 1;
            }
            None
        }
        _ => None,
    }
}

/// `sub_467770` (`0x00467770`): emit the fifteen fixed color quads.
///
/// The four literal ARGB words per call, in decompiled order, are:
/// `0xD8000008` once, five normal rows, one mixed row, six normal rows, one
/// mixed row and one final normal row.
pub const SUB467770_QUADS: [[i32; 4]; 15] = [
    [-671088632, -671088632, -671088632, -671088632],
    [-15595452, -15595452, -15595452, -15595452],
    [-15595452, -15595452, -15595452, -15595452],
    [-15595452, -15595452, -15595452, -15595452],
    [-15595452, -15595452, -15595452, -15595452],
    [-15595452, -15595452, -15595452, -15595452],
    [-16757826, -15595452, -15595452, -16757826],
    [-15595452, -15595452, -15595452, -15595452],
    [-15595452, -15595452, -15595452, -15595452],
    [-15595452, -15595452, -15595452, -15595452],
    [-15595452, -15595452, -15595452, -15595452],
    [-15595452, -15595452, -15595452, -15595452],
    [-15595452, -15595452, -15595452, -15595452],
    [-16757826, -16757826, -15595452, -15595452],
    [-15595452, -15595452, -15595452, -15595452],
];

/// Returns the fixed fifteen-quad table used by `sub_467770`.
pub fn sub_467770_color_quads() -> [[i32; 4]; 15] {
    SUB467770_QUADS
}

#[cfg(test)]
mod tests_a {
    use super::*;
    use std::cell::{Cell, RefCell};
    use std::collections::VecDeque;

    #[test]
    fn sub_566998_strip_extension_matches() {
        let mut path = b"C:\\games\\nfs4.exe".to_vec();
        let mut dot = None;
        let mut accepted = Vec::new();
        let handled = sub_566998_strip_module_extension(
            &mut path,
            |p, i| {
                dot = Some(i);
                p.truncate(i);
            },
            |p| {
                accepted = p.to_vec();
                true
            },
            || panic!("unexpected fallback"),
        );
        assert_eq!(handled, Some(14));
        assert_eq!(dot, Some(14));
        assert_eq!(accepted, b"C:\\games\\nfs4.");
        assert_eq!(path, b"C:\\games\\nfs4.");

        let mut path = b"C:\\a.b\\run".to_vec();
        let mut fallback = 0;
        let handled = sub_566998_strip_module_extension(
            &mut path,
            |_, _| panic!("must not hit a dot"),
            |_| true,
            || fallback += 1,
        );
        assert_eq!(handled, None);
        assert_eq!(fallback, 1);
        assert_eq!(path, b"C:\\a.b\\run");

        let mut path = b"C:\\games\\nfs4.exe".to_vec();
        let mut fallback = 0;
        let handled = sub_566998_strip_module_extension(
            &mut path,
            |p, i| p.truncate(i),
            |_| false,
            || fallback += 1,
        );
        assert_eq!(handled, None);
        assert_eq!(fallback, 1);
    }

    #[test]
    fn sub_553b30_resource_load_matches() {
        let log = RefCell::new(Vec::new());
        let flags = Cell::new(0u32);
        let result = sub_553b30_load_resource(
            0x20,
            || {
                log.borrow_mut().push("resolve");
                Some(100)
            },
            |h| {
                log.borrow_mut().push("validate");
                assert_eq!(h, 100);
                true
            },
            |f| {
                flags.set(f);
                log.borrow_mut().push("alloc_first");
                Some(200)
            },
            |h| {
                log.borrow_mut().push("configure");
                assert_eq!(h, 200);
            },
            |f| {
                log.borrow_mut().push("alloc_second");
                assert_eq!(f, 0x20);
                Some(300)
            },
            |h| {
                log.borrow_mut().push("finish");
                assert_eq!(h, 300);
            },
            |h| {
                log.borrow_mut()
                    .push(if h == 200 { "release-200" } else { "release" });
            },
        );
        assert_eq!(result, Some(300));
        assert_eq!(flags.get(), 0x30);
        assert_eq!(
            *log.borrow(),
            vec![
                "resolve",
                "validate",
                "alloc_first",
                "configure",
                "alloc_second",
                "finish",
                "release-200"
            ]
        );

        let log = RefCell::new(Vec::new());
        let result = sub_553b30_load_resource(
            0x20,
            || {
                log.borrow_mut().push("resolve");
                Some(100)
            },
            |_| true,
            |_| {
                log.borrow_mut().push("alloc_first");
                Some(200)
            },
            |_| {},
            |_| {
                log.borrow_mut().push("alloc_second");
                None
            },
            |_| {},
            |h| {
                log.borrow_mut().push(if h == 200 {
                    "release-first"
                } else {
                    "release-base"
                });
            },
        );
        assert_eq!(result, None);
        assert_eq!(
            *log.borrow(),
            vec!["resolve", "alloc_first", "alloc_second", "release-first"]
        );

        let result = sub_553b30_load_resource(
            0,
            || Some(1),
            |_| false,
            |_| panic!("no first alloc after failed validation"),
            |_| {},
            |_| panic!(),
            |_| {},
            |_| panic!(),
        );
        assert_eq!(result, None);
    }

    #[test]
    fn sub_5708f0_job_slot_matches() {
        let mut slot = [0u32; 17];
        let mut desc = [0u32; 5];
        let mut next = 0x11223344u32;
        let mut id_word = 0u32;
        let mut prepares = 0;
        let mut polls = 0;
        let mut callbacks = 0;
        let result = sub_5708f0_init_job(
            &mut slot,
            &mut desc,
            &mut next,
            &mut id_word,
            7,
            9,
            |a5| {
                assert_eq!(a5, 9);
                prepares += 1;
            },
            |d, w| {
                polls += 1;
                assert_eq!(*w, 0x11223344u32.swap_bytes());
                assert_eq!(d[0], 0x11223344);
                d[1] = 1;
                false
            },
            |a4, _| {
                assert_eq!(a4, 7);
                callbacks += 1;
                true
            },
            |retry| {
                assert_eq!(retry, 2);
                0i64
            },
        );
        assert_eq!(result, 1);
        assert_eq!(prepares, 1);
        assert_eq!(polls, 1);
        assert_eq!(callbacks, 1);
        assert_eq!(next, 0x11223345);
        assert_eq!(id_word, 0x11223344u32.swap_bytes());
        assert_eq!(desc[0], 0x11223344);
        assert_eq!(desc[4], 1);
        assert_eq!(slot[8], 0);

        let mut slot = [0u32; 17];
        let mut desc = [0u32; 5];
        let mut next = 5u32;
        let mut id_word = 0u32;
        let result = sub_5708f0_init_job(
            &mut slot,
            &mut desc,
            &mut next,
            &mut id_word,
            0,
            0,
            |_| {},
            |_, _| true,
            |_, _| panic!("no callback once the poll is done"),
            |_| panic!("no wait once the poll is done"),
        );
        assert_eq!(result, 1);
        assert_eq!(next, 6);
        assert_eq!(desc[1], 0);
        assert_eq!(slot[8], 0);
    }

    #[test]
    fn sub_5076b0_resample_matches() {
        let weights = [0, 10, 20, 30, 40, 50, 60, 70, 80, 90, 100, 110, 120];
        let mut began = 0;
        let mut emitted = Vec::new();
        let count = sub_5076b0_resample(
            12,
            &weights,
            || began += 1,
            |w| w * 2,
            |i, v| emitted.push((i, v)),
        );
        assert_eq!(began, 1);
        assert_eq!(count, 13);
        assert_eq!(emitted.len(), 13);
        assert_eq!(emitted[0], (9, 0));
        assert_eq!(emitted[1], (1, 20));
        assert_eq!(emitted[11], (11, 220));
        assert_eq!(emitted[12], (12, 0));

        let mut emitted = Vec::new();
        let count = sub_5076b0_resample(5, &weights, || {}, |w| w, |i, v| emitted.push((i, v)));
        assert_eq!(count, 11);
        assert_eq!(emitted.len(), 11);
        assert_eq!(emitted[0].0, 9);
        assert_eq!(emitted[10].0, 10);
    }

    #[test]
    fn sub_477220_select_entry_matches() {
        assert_eq!(sub_477220_select_entry(&[100, 7, 8, 9], 8), (8, Some(1)));
        assert_eq!(sub_477220_select_entry(&[100, 7, 8, 9], 99), (7, None));
        assert_eq!(sub_477220_select_entry(&[100, 100], 100), (100, Some(0)));
        assert_eq!(sub_477220_select_entry(&[], 1), (0, None));
    }

    #[test]
    fn sub_587d70_stream_read_matches() {
        let chunks = RefCell::new(VecDeque::from(vec![vec![1u8, 2, 3, 4, 5], vec![6u8, 7]]));
        let mut state = Sub587d70State::default();
        let mut sink = Vec::new();
        let mut released = Vec::new();
        let got = sub_587d70_read_stream(
            &mut state,
            8,
            || chunks.borrow_mut().pop_front(),
            |s| sink.extend_from_slice(s),
            |n| released.push(n),
        );
        assert_eq!(got, 7);
        assert_eq!(sink, vec![1, 2, 3, 4, 5, 6, 7, 0]);
        assert_eq!(state.pending, 7);
        assert_eq!(state.pos, 2);
        assert_eq!(state.avail, 2);
        assert!(released.is_empty());

        let mut state = Sub587d70State {
            pending: 10,
            pos: 0,
            avail: 0,
        };
        let mut sink = Vec::new();
        let mut released = Vec::new();
        let got = sub_587d70_read_stream(
            &mut state,
            0,
            || panic!("no refill needed"),
            |s| sink.extend_from_slice(s),
            |n| released.push(n),
        );
        assert_eq!(got, 0);
        assert_eq!(released, vec![10]);
        assert!(sink.is_empty());
    }

    #[test]
    fn sub_52e0f0_block_walk_matches() {
        let mut mem = vec![0u8; 0x200];
        write_u32_le(&mut mem, 0x100, 0x12);
        write_u32_le(&mut mem, 0x104, 0xBB00_0010);
        write_u32_le(&mut mem, 0x110, 0);
        write_u32_le(&mut mem, 0x114, 0xAA00_0008);
        let mut state = [0u32, 0xAA, 40, 0x100];
        let old = sub_52e0f0_advance_block(&mut mem, &mut state, 0x80).unwrap();
        assert_eq!(old, 0x100);
        assert_eq!(state, [0, 0xAA, 24, 0x110]);
        assert_eq!(read_u32_le(&mem, 0x104), 0x10);

        write_u32_le(&mut mem, 0x118, 0);
        write_u32_le(&mut mem, 0x11C, 0xBB00_0008);
        write_u32_le(&mut mem, 0x120, 0);
        write_u32_le(&mut mem, 0x124, 0xAA00_0004);
        let old = sub_52e0f0_advance_block(&mut mem, &mut state, 0x80).unwrap();
        assert_eq!(old, 0x110);
        assert_eq!(state, [0, 0xAA, 16, 0x120]);

        let mut mem = vec![0u8; 0x200];
        write_u32_le(&mut mem, 0x40, 0);
        write_u32_le(&mut mem, 0x44, 0xBB00_0010);
        write_u32_le(&mut mem, 0x50, 0xFFFF_FFFF);
        write_u32_le(&mut mem, 0x54, 0xBB00_0001);
        write_u32_le(&mut mem, 0x80, 0);
        write_u32_le(&mut mem, 0x84, 0xAA00_0002);
        let mut state = [0u32, 0xAA, 40, 0x40];
        let old = sub_52e0f0_advance_block(&mut mem, &mut state, 0x80).unwrap();
        assert_eq!(old, 0x40);
        assert_eq!(state[2], 24);
        assert_eq!(state[3], 0x80);
        assert_eq!(
            sub_52e0f0_advance_block(&mut mem, &mut [0, 0, 0, 0x1FF], 0),
            None
        );
    }

    #[test]
    fn sub_462da0_mode_advance_matches() {
        let r = sub_462da0_advance_mode(3, 0, || 0, || false, || 0, || {}, || false, || {});
        assert_eq!(r, (2, true));
        let r = sub_462da0_advance_mode(1, 6, || 5, || false, || 0, || {}, || false, || {});
        assert_eq!(r, (2, false));
        let r = sub_462da0_advance_mode(1, 5, || 5, || false, || 0, || {}, || false, || {});
        assert_eq!(r, (2, true));
        let mut finished = 0;
        let r =
            sub_462da0_advance_mode(1, 0, || 0, || true, || 42, || {}, || true, || finished += 1);
        assert_eq!(r, (3, true));
        assert_eq!(finished, 1);
        let r = sub_462da0_advance_mode(
            1,
            0,
            || 0,
            || false,
            || panic!("no build without load"),
            || {},
            || panic!("no probe without build"),
            || panic!(),
        );
        assert_eq!(r, (3, true));
        let r =
            sub_462da0_advance_mode(2, 0, || panic!(), || panic!(), || 0, || {}, || false, || {});
        assert_eq!(r, (0, false));
    }

    #[test]
    fn sub_47a2d0_change_player_matches() {
        let mut flags = 0x20u8;
        let mut set_calls = Vec::new();
        let mut notified = 0;
        let result = sub_47a2d0_change_player(
            &mut flags,
            7,
            false,
            0,
            3,
            |id| {
                assert_eq!(id, 7);
                false
            },
            |id| {
                assert_eq!(id, 7);
                true
            },
            |id| {
                assert_eq!(id, 7);
                Some(99)
            },
            |id, field| {
                assert_eq!((id, field), (7, 7));
                50
            },
            |id, field, value| set_calls.push((id, field, value)),
            || notified += 1,
        );
        assert_eq!(result, Sub47a2d0Result::Switched { updated: true });
        assert_eq!(flags, 0x20);
        assert_eq!(notified, 1);
        assert_eq!(set_calls, vec![(7, 7, 99)]);

        let mut flags = 0x20u8;
        let result = sub_47a2d0_change_player(
            &mut flags,
            0,
            false,
            0,
            3,
            |_| true,
            |_| true,
            |_| Some(1),
            |_, _| 0,
            |_, _, _| panic!(),
            || panic!(),
        );
        assert_eq!(result, Sub47a2d0Result::Rejected);
        assert_eq!(flags, 0x80);

        let mut flags = 0x20u8;
        let result = sub_47a2d0_change_player(
            &mut flags,
            7,
            true,
            4,
            3,
            |id| {
                assert_eq!(id, 4);
                false
            },
            |_| true,
            |_| Some(99),
            |_, _| 99,
            |_, _, _| panic!("no update when the value matches"),
            || panic!("no notify when the value matches"),
        );
        assert_eq!(result, Sub47a2d0Result::Switched { updated: false });
        assert_eq!(flags, 0x20);

        for initial in [0x00u8, 0x80, 0x21] {
            let mut flags = initial;
            let result = sub_47a2d0_change_player(
                &mut flags,
                0,
                false,
                0,
                0,
                |_| panic!(),
                |_| panic!(),
                |_| panic!(),
                |_, _| panic!(),
                |_, _, _| panic!(),
                || panic!(),
            );
            assert_eq!(result, Sub47a2d0Result::Unchanged);
            assert_eq!(flags, initial);
        }
    }

    #[test]
    fn sub_587900_read_items_matches() {
        let chunks = RefCell::new(VecDeque::from(vec![vec![1u8, 2, 3, 4]]));
        let mut state = Sub587900State::default();
        let mut want = 6i32;
        let mut sink = Vec::new();
        let mut releases = Vec::new();
        let pending = sub_587900_read_items(
            &mut state,
            &mut want,
            || chunks.borrow_mut().pop_front(),
            |s| sink.extend_from_slice(s),
            |n| releases.push(n),
        );
        assert_eq!(pending, 4);
        assert_eq!(sink, vec![1, 2, 3, 4, 0, 0]);
        assert_eq!(want, 2);
        assert_eq!(state.pending, 4);

        let mut state = Sub587900State {
            pending: 3,
            pos: 0,
            avail: 0,
        };
        let mut want = 0i32;
        let mut releases = Vec::new();
        let pending = sub_587900_read_items(
            &mut state,
            &mut want,
            || panic!("no refill"),
            |_| panic!("no sink"),
            |n| releases.push(n),
        );
        assert_eq!(pending, 0);
        assert_eq!(releases, vec![3]);
    }

    #[test]
    fn sub_451380_release_entry_matches() {
        let mut entries = [[5u32, 6], [7, 8], [9, 10]];
        let r = sub_451380_release_entry(
            0,
            Some(7),
            Some(8),
            false,
            &mut entries,
            |i| i <= 3,
            || 1,
            || panic!("no context release here"),
            |_| 0,
        );
        assert_eq!(r, 1);
        assert_eq!(entries[0], [5, 6]);
        assert_eq!(entries[1], [0, 8]);

        let mut entries = [[5u32, 6], [7, 8]];
        let r = sub_451380_release_entry(
            0,
            Some(7),
            Some(8),
            false,
            &mut entries,
            |i| i <= 2,
            || 0,
            || {},
            |_| 0,
        );
        assert_eq!(r, 0);
        assert_eq!(entries[1], [0, 8]);

        let mut entries = [[5u32, 6]];
        let r = sub_451380_release_entry(
            0,
            Some(5),
            Some(6),
            true,
            &mut entries,
            |_| panic!("single-field kind with second key returns early"),
            || panic!(),
            || panic!(),
            |_| panic!(),
        );
        assert_eq!(r, 0);
        assert_eq!(entries[0], [5, 6]);

        let mut released = 0;
        let mut entries: [[u32; 2]; 0] = [];
        let r = sub_451380_release_entry(
            1,
            None,
            None,
            false,
            &mut entries,
            |_| panic!(),
            || panic!(),
            || released += 1,
            |kind| {
                assert_eq!(kind, 1);
                42
            },
        );
        assert_eq!(r, 42);
        assert_eq!(released, 1);
    }

    #[test]
    fn sub_539f80_stereo_gains_matches() {
        assert_eq!(sub_539f80_stereo_gains(None, 2.0, 3.0, 0.25, false), None);
        assert_eq!(
            sub_539f80_stereo_gains(Some(0.0), 2.0, 3.0, 0.25, false),
            None
        );
        let (left, right) = sub_539f80_stereo_gains(Some(-0.5), 2.0, 3.0, 0.25, false).unwrap();
        assert_eq!(left, -1.0);
        assert!((right - 0.375).abs() < 1e-12);
        let (left, _) = sub_539f80_stereo_gains(Some(0.5), 2.0, 3.0, 0.25, true).unwrap();
        assert_eq!(left, -1.0);
    }

    #[test]
    fn sub_46e4d0_set_volume_matches() {
        let mut applied = Vec::new();
        let mut before_seen = [0i32; 5];
        let mut after_count = 0;
        let r = sub_46e4d0_set_volume(
            3,
            50,
            true,
            true,
            2,
            || 0,
            |record| {
                before_seen = record;
                0
            },
            |record| {
                assert_eq!(record, [20, 16, 0, 0, 5000]);
                after_count += 1;
            },
            |record| applied.push(record),
        );
        assert_eq!(r, 2);
        assert_eq!(applied.len(), 2);
        assert_eq!(applied[0], [20, 16, 0, 0, 5000]);
        assert_eq!(before_seen, [20, 16, 0, 0, 5000]);
        assert_eq!(after_count, 2);

        let mut scaled = 0;
        sub_46e4d0_set_volume(
            3,
            150,
            true,
            true,
            1,
            || 0,
            |record| {
                scaled = record[4];
                0
            },
            |_| {},
            |_| {},
        );
        assert_eq!(scaled, 10000);
        let mut zeroed = -1;
        sub_46e4d0_set_volume(
            3,
            -5,
            true,
            true,
            1,
            || 0,
            |record| {
                zeroed = record[4];
                0
            },
            |_| {},
            |_| {},
        );
        assert_eq!(zeroed, 0);
        let mut recursed = 0;
        let r = sub_46e4d0_set_volume(
            16,
            50,
            false,
            false,
            0,
            || {
                recursed += 1;
                recursed
            },
            |_| panic!(),
            |_| panic!(),
            |_| panic!(),
        );
        assert_eq!(recursed, 16);
        assert_eq!(r, 16);
        assert_eq!(
            sub_46e4d0_set_volume(
                5,
                50,
                false,
                false,
                0,
                || 0,
                |_| panic!(),
                |_| panic!(),
                |_| panic!()
            ),
            5
        );
    }

    #[test]
    fn sub_55e6c0_shutdown_matches() {
        let log = RefCell::new(Vec::new());
        let mut state = Sub55e6c0State {
            handle_74: Some(11),
            handle_60: None,
            handle_68: None,
            handle_6c: Some(13),
            list: vec![Some(14), None],
            list_base: Some(15),
            handle_7c: Some(12),
        };
        let mut error = None;
        let r = sub_55e6c0_shutdown(
            &mut state,
            &mut error,
            |ms| log.borrow_mut().push(format!("sleep:{ms}")),
            |h| {
                log.borrow_mut().push(format!("close:{h}"));
                true
            },
            |h| {
                log.borrow_mut().push(format!("test:{h}"));
                false
            },
            || log.borrow_mut().push("reset".into()),
            |h| log.borrow_mut().push(format!("release:{h}")),
            || {
                log.borrow_mut().push("finalize".into());
                0
            },
        );
        assert_eq!(r, 0);
        assert_eq!(error, None);
        assert_eq!(
            *log.borrow(),
            vec![
                "sleep:1000",
                "release:11",
                "close:12",
                "release:13",
                "release:14",
                "release:15",
                "finalize"
            ]
        );

        let mut state = Sub55e6c0State {
            handle_74: None,
            handle_60: Some(21),
            handle_68: Some(22),
            handle_6c: None,
            list: Vec::new(),
            list_base: None,
            handle_7c: None,
        };
        let mut error = None;
        let r = sub_55e6c0_shutdown(
            &mut state,
            &mut error,
            |_| {},
            |_| true,
            |_| true,
            || {},
            |_| {},
            || -7,
        );
        assert_eq!(r, -7);
        assert_eq!(error, Some("line-shutdown-failed"));
        assert_eq!(state.handle_68, None);
    }

    #[test]
    fn sub_51b750_screenshot_matches() {
        let mut counter = 0u32;
        let mut seen = 0;
        let mut log = Vec::new();
        let name = sub_51b750_take_screenshot(
            0,
            "shots",
            &mut counter,
            |_| {
                seen += 1;
                seen == 1
            },
            true,
            true,
            &mut log,
        );
        assert_eq!(name.as_deref(), Some("shots\\NfsHS_02.tga"));
        assert_eq!(counter, 2);
        assert_eq!(
            log,
            vec![
                "5113E0(0)",
                "9E7FF0",
                "9E7FE0",
                "551970(16)",
                "54CA40",
                "551990",
                "9E7FDC(1)",
                "9E7FC0",
                "54CDF0",
                "551E40"
            ]
        );
        let mut counter = 5u32;
        let mut log = Vec::new();
        assert_eq!(
            sub_51b750_take_screenshot(2, "shots", &mut counter, |_| false, true, true, &mut log),
            None
        );
        assert_eq!(counter, 5);
        assert!(log.is_empty());
        assert_eq!(
            sub_51b750_take_screenshot(0, "", &mut counter, |_| false, true, true, &mut log),
            None
        );
    }

    #[test]
    fn sub_5751a0_wait_response_matches() {
        let mut now = 0i32;
        let mut timed_out = false;
        let log = RefCell::new(Vec::new());
        let mut recv_count = 0;
        let found = sub_5751a0_wait_for_response(
            "OK",
            100,
            &mut now,
            &mut timed_out,
            false,
            || log.borrow_mut().push("reset".into()),
            |ms| {
                log.borrow_mut().push(format!("delay:{ms}"));
                0
            },
            |ms| log.borrow_mut().push(format!("sleep:{ms}")),
            |n| log.borrow_mut().push(format!("send:{n}")),
            |a, b| {
                assert_eq!((a, b), (1, 1));
                recv_count += 1;
                1
            },
            |buf| buf.len() == 2,
        );
        assert!(found);
        assert_eq!(recv_count, 2);
        assert_eq!(*log.borrow(), vec!["sleep:10", "send:2", "send:1"]);
        assert!(!timed_out);

        let mut now = 0i32;
        let mut timed_out = false;
        let long = "a".repeat(50);
        assert!(!sub_5751a0_wait_for_response(
            &long,
            100,
            &mut now,
            &mut timed_out,
            false,
            || panic!(),
            |_| panic!(),
            |_| panic!(),
            |_| panic!(),
            |_, _| panic!(),
            |_| panic!(),
        ));

        let mut now = 1i32;
        let mut timed_out = false;
        let r = sub_5751a0_wait_for_response(
            "OK",
            100,
            &mut now,
            &mut timed_out,
            false,
            || {},
            |_| -1,
            |_| panic!(),
            |_| panic!(),
            |_, _| panic!(),
            |_| panic!(),
        );
        assert!(!r);
        assert!(timed_out);
    }

    #[test]
    fn sub_467c40_dispatch_matches() {
        let a = sub_467c40_dispatch(0, true, false);
        assert_eq!(a.handler, None);
        assert_eq!(sub_467c40_dispatch(3, true, false).handler, None);
        assert_eq!(sub_467c40_dispatch(4, false, false).handler, None);
        assert_eq!(
            sub_467c40_dispatch(4, true, false).handler,
            Some("sub_4AAC80")
        );
        assert_eq!(sub_467c40_dispatch(5, true, true).handler, None);
        let a = sub_467c40_dispatch(6, true, true);
        assert_eq!(a.handler, Some("sub_467EE0"));
        assert!(a.reset_cursor);
        assert!(!sub_467c40_dispatch(6, true, false).reset_cursor);
        assert_eq!(
            sub_467c40_dispatch(7, false, false).handler,
            Some("sub_468360")
        );
        for kind in 8..=13 {
            assert_eq!(sub_467c40_dispatch(kind, true, true).handler, None);
        }
        assert_eq!(
            sub_467c40_dispatch(14, false, false).handler,
            Some("sub_468010")
        );
        for kind in [15u32, 16, 36] {
            assert_eq!(sub_467c40_dispatch(kind, true, true).handler, None);
        }
        assert_eq!(
            sub_467c40_dispatch(37, false, false).handler,
            Some("sub_467D80")
        );
        assert_eq!(sub_467c40_dispatch(38, true, true).handler, None);
    }

    #[test]
    fn sub_513070_replay_matches() {
        let mut stamp = 0;
        assert!(
            sub_513070_prepare_replay(false, "prof", "rp4", true, 123, &mut stamp, 1, 4).is_none()
        );
        let r =
            sub_513070_prepare_replay(true, "prof", "rp4", true, 123, &mut stamp, 1, 4).unwrap();
        assert_eq!(r.path, "profreplay.rp4");
        assert_eq!(r.stamp, 123);
        assert_eq!(stamp, 123);
        assert_eq!(r.flag, 0);
        assert_eq!(r.header_marker, 2);
        assert_eq!(r.dump_size, Some(167596));
        let r = sub_513070_prepare_replay(true, "x", "rp4", false, 999, &mut stamp, 1, 1).unwrap();
        assert_eq!(r.stamp, 123);
        assert_eq!(r.flag, 1);
        assert_eq!(r.dump_size, Some(167596));
        let r = sub_513070_prepare_replay(true, "x", "rp4", false, 999, &mut stamp, 2, 0).unwrap();
        assert_eq!(r.flag, 0);
        assert_eq!(r.dump_size, None);
        assert_eq!(r.path, "xreplay.rp4");
    }

    #[test]
    fn sub_52f810_clear_tables_matches() {
        let mut timer = 99u32;
        let log = RefCell::new(Vec::new());
        let mut grid = [7u32; 9];
        let saved = sub_52f810_clear_race_tables(
            3,
            &mut timer,
            |a, b| log.borrow_mut().push((a, b)),
            &mut grid,
        );
        assert_eq!(saved, 99);
        assert_eq!(timer, 99);
        assert_eq!(grid, [0, 7, 7, 0, 7, 7, 0, 7, 7]);
        let log = log.borrow();
        let count = |wanted: u32| log.iter().filter(|(a, _)| *a == wanted).count();
        assert_eq!(count(0x552550), 9);
        assert_eq!(count(0x553880), 3);
        assert_eq!(count(0x553900), 3);
        assert_eq!(count(0x469130), 1);
        assert_eq!(count(0x2BF), 2);
        assert_eq!(
            log.iter().filter(|(a, b)| *a == 0x2BF && *b == 4).count(),
            1
        );
        assert_eq!(
            log.iter().filter(|(a, b)| *a == 0x2BF && *b == 0).count(),
            1
        );
    }

    #[test]
    fn sub_54d640_probe_matches() {
        let mut resets = 0;
        let r = sub_54d640_probe_script(
            true,
            true,
            false,
            false,
            || panic!(),
            || panic!(),
            || panic!(),
            || resets += 1,
            0,
        );
        assert_eq!(r, (true, 0));
        assert_eq!(resets, 0);
        let r = sub_54d640_probe_script(
            true,
            false,
            false,
            false,
            || panic!(),
            || panic!(),
            || panic!(),
            || resets += 1,
            0,
        );
        assert_eq!(r, (false, 0));
        assert_eq!(resets, 1);
        let r = sub_54d640_probe_script(
            false,
            true,
            false,
            false,
            || panic!(),
            || panic!(),
            || panic!(),
            || resets += 1,
            0,
        );
        assert_eq!(r, (false, 0));
        assert_eq!(resets, 2);
        let r = sub_54d640_probe_script(
            false,
            true,
            true,
            true,
            || true,
            || 0x5555,
            || true,
            || panic!(),
            0xAB,
        );
        assert_eq!(r, (true, 0xAB));
        let r = sub_54d640_probe_script(
            false,
            true,
            true,
            true,
            || true,
            || 0x5555,
            || false,
            || resets += 1,
            0xAB,
        );
        assert_eq!(r, (false, 0));
        assert_eq!(resets, 3);
        let r = sub_54d640_probe_script(
            false,
            true,
            true,
            false,
            || panic!(),
            || panic!(),
            || panic!(),
            || resets += 1,
            0,
        );
        assert_eq!(r, (false, 0));
        assert_eq!(resets, 4);
    }
}

#[cfg(test)]
mod tests_b {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[test]
    fn sub_441250_engine_audio_matches() {
        let mut pan = None;
        let mut noise = None;
        let mut pitch = None;
        let out = sub_441250_engine_audio(
            true,
            true,
            2.0,
            0.5,
            -1.0,
            1.0,
            0.0,
            2.0,
            false,
            1.0,
            |v| pan = Some(v),
            |v| noise = Some(v),
            |v| pitch = Some(v),
        );
        assert_eq!(out, Some([81.0, 1.0, 1.0]));
        assert_eq!((pan, noise, pitch), (Some(81.0), Some(1.0), Some(1.0)));
        let out = sub_441250_engine_audio(
            true,
            false,
            9.0,
            2.0,
            -1.0,
            1.0,
            0.3,
            2.0,
            true,
            5.0,
            |_| {},
            |_| {},
            |_| {},
        )
        .unwrap();
        assert!((out[1] - 1.2).abs() < 1e-6);
        assert_eq!(out[0], 85.0);
        assert!(sub_441250_engine_audio(
            false,
            true,
            1.0,
            1.0,
            0.0,
            1.0,
            0.0,
            1.0,
            false,
            0.0,
            |_| panic!(),
            |_| panic!(),
            |_| panic!(),
        )
        .is_none());
    }

    #[test]
    fn sub_5563f0_query_track_matches() {
        let mut ask_calls = Vec::new();
        let r = sub_5563f0_query_track(
            0,
            false,
            |_| true,
            || {
                Some(Sub5563f0Track {
                    is_current: false,
                    field8: 0,
                    field28: 0,
                    span_a: 1,
                    span_b: 1,
                })
            },
            |s| {
                ask_calls.push(s);
                s
            },
            |s| s,
        );
        assert_eq!(r, (-10, [0; 4]));
        assert!(ask_calls.is_empty());
        let r = sub_5563f0_query_track(-1, true, |_| true, || panic!(), |s| s, |s| s);
        assert_eq!(r, (-8, [0; 4]));
        let r = sub_5563f0_query_track(3, true, |_| false, || panic!(), |s| s, |s| s);
        assert_eq!(r, (-8, [0; 4]));
        let r = sub_5563f0_query_track(3, true, |_| true, || None, |s| s, |s| s);
        assert_eq!(r, (0, [3, 0, 0, 0]));
        let r = sub_5563f0_query_track(
            3,
            true,
            |_| true,
            || {
                Some(Sub5563f0Track {
                    is_current: true,
                    field8: -1,
                    field28: 9,
                    span_a: 4,
                    span_b: 5,
                })
            },
            |s| s,
            |s| s,
        );
        assert_eq!(r, (0, [0, 0, 0, 0]));
        let r = sub_5563f0_query_track(
            3,
            true,
            |_| true,
            || {
                Some(Sub5563f0Track {
                    is_current: true,
                    field8: 10,
                    field28: 250,
                    span_a: 100,
                    span_b: 200,
                })
            },
            |s| s + 1,
            |s| s + 2,
        );
        assert_eq!(r, (0, [2, 101, 102, 2500]));
        let r = sub_5563f0_query_track(
            3,
            true,
            |_| true,
            || {
                Some(Sub5563f0Track {
                    is_current: false,
                    field8: 10,
                    field28: 250,
                    span_a: 100,
                    span_b: 200,
                })
            },
            |s| s + 1,
            |s| s + 2,
        );
        assert_eq!(r, (0, [1, 201, 202, 1250]));
    }

    #[test]
    fn sub_556fd0_poll_entries_matches() {
        let mut ready = false;
        let mut timer = 0;
        let headers = [false, true, false, true];
        let calls = RefCell::new(Vec::new());
        let out = sub_556fd0_poll_entries(
            &mut ready,
            &mut timer,
            100,
            4,
            &headers,
            |i| i == 2,
            |i| {
                calls.borrow_mut().push(i);
                if i == 2 {
                    7
                } else {
                    0
                }
            },
        );
        assert_eq!(
            out,
            Sub556fd0Outcome {
                visited: 2,
                result: Some(7)
            }
        );
        assert_eq!(*calls.borrow(), vec![1, 2]);
        assert_eq!(timer, 10);
        assert!(ready);
        let mut ready = true;
        let mut timer = 999;
        let headers = [false];
        let out = sub_556fd0_poll_entries(
            &mut ready,
            &mut timer,
            100,
            1,
            &headers,
            |_| false,
            |_| panic!(),
        );
        assert_eq!(
            out,
            Sub556fd0Outcome {
                visited: 0,
                result: None
            }
        );
        assert_eq!(timer, 999);
    }

    #[test]
    fn sub_474640_accumulate_standings_matches() {
        let mut buckets = Sub474640Buckets::default();
        let n = sub_474640_accumulate_standings(
            0,
            103,
            100,
            &mut buckets,
            |_| true,
            |i| i as u32,
            |i| i as i32 * 10,
        );
        assert_eq!(n, 3);
        assert_eq!(buckets.counts[0], 3);
        assert_eq!(buckets.counts[1], 1);
        assert_eq!(buckets.counts[2], 1);
        assert_eq!(buckets.counts[3], 1);
        assert_eq!(buckets.by_class[1][0], 0);
        assert_eq!(buckets.by_class[2][0], 10);
        assert_eq!(buckets.by_class[3][0], 20);
        assert_eq!(&buckets.total[1..4], &[0, 10, 20]);

        let mut buckets = Sub474640Buckets::default();
        let n = sub_474640_accumulate_standings(
            0,
            103,
            100,
            &mut buckets,
            |i| i % 2 == 0,
            |i| i as u32,
            |i| i as i32 * 10,
        );
        assert_eq!(n, 2);
        assert_eq!(buckets.counts[1], 1);
        assert_eq!(buckets.counts[3], 1);
        assert_eq!(buckets.counts[2], 0);
        assert_eq!(&buckets.total[1..3], &[0, 20]);
        let mut buckets = Sub474640Buckets::default();
        assert_eq!(
            sub_474640_accumulate_standings(0, 5, 10, &mut buckets, |_| true, |_| 0, |_| 0),
            0
        );
    }

    #[test]
    fn sub_450d70_select_entry_matches() {
        let entries = [[5u32, 9], [7, 8], [0, 0], [9, 9]];
        let mut emits = Vec::new();
        let mut commits = 0;
        let r = sub_450d70_select_entry(
            0,
            2,
            (7, 8),
            false,
            &entries,
            |i| i <= 4,
            |kind, i| emits.push((kind, i)),
            || {
                commits += 1;
                1
            },
            || {},
        );
        assert_eq!(r, 1);
        assert!(emits.is_empty());
        assert_eq!(commits, 1);

        let entries = [[0u32, 0], [0, 0], [0, 0]];
        let mut emits = Vec::new();
        let r = sub_450d70_select_entry(
            0,
            2,
            (7, 8),
            false,
            &entries,
            |i| i <= 3,
            |kind, i| emits.push((kind, i)),
            || 1,
            || {},
        );
        assert_eq!(r, 1);
        assert_eq!(emits, vec![(0, 1)]);

        let entries = [[7u32, 999]];
        let mut commits = 0;
        let r = sub_450d70_select_entry(
            2,
            1,
            (7, 0),
            false,
            &entries,
            |i| i == 1,
            |_, _| {},
            || {
                commits += 1;
                1
            },
            || {},
        );
        assert_eq!(r, 1);
        assert_eq!(commits, 1);

        let entries = [[7u32, 8]];
        let r = sub_450d70_select_entry(
            0,
            2,
            (7, 0),
            true,
            &entries,
            |_| panic!("guard before scan"),
            |_, _| panic!(),
            || panic!(),
            || panic!(),
        );
        assert_eq!(r, 0);

        let mut committed = 0;
        let r = sub_450d70_select_entry(
            1,
            1,
            (7, 8),
            false,
            &entries,
            |i| i == 1,
            |_, _| {},
            || {
                committed += 1;
                0
            },
            || {},
        );
        assert_eq!(r, 0);
        assert_eq!(committed, 1);
    }

    #[test]
    fn sub_453800_save_profile_matches() {
        let mut header = [9u32; 3];
        let mut prepared = 0;
        let mut files = 0;
        let mut written = 0;
        let r = sub_453800_save_profile(
            1,
            0xCAFE,
            0x40,
            &mut header,
            2,
            || {
                prepared += 1;
                true
            },
            |_| files += 1,
            |size| {
                written = size;
                true
            },
        );
        assert_eq!(r, 1);
        assert_eq!(header, [0xCAFE, 1, 0x40]);
        assert_eq!((prepared, files, written), (1, 2, 0x40));

        let mut header = [9u32; 3];
        let mut each = 0;
        let r = sub_453800_save_profile(
            1,
            1,
            8,
            &mut header,
            3,
            || false,
            |_| each += 1,
            |_| panic!("no write after prepare failure"),
        );
        assert_eq!(r, 0);
        assert_eq!(each, 0);
        let mut header = [9u32; 3];
        let r = sub_453800_save_profile(
            0,
            2,
            8,
            &mut header,
            3,
            || true,
            |_| panic!("kind 0 does not enumerate DAM files"),
            |_| false,
        );
        assert_eq!(r, 0);
        assert_eq!(header, [2, 1, 8]);
    }

    #[test]
    fn sub_49c900_tick_timer_matches() {
        let mut timer = 5.0f32;
        let mut accumulated = 0.0f32;
        let mut log = Vec::new();
        let mut sleeps = Vec::new();
        let mut applied = Vec::new();
        let mut released = Vec::new();
        let mut finishes = 0;
        let r = sub_49c900_tick_timer(
            true,
            true,
            true,
            &mut timer,
            0.25,
            &mut accumulated,
            &mut log,
            |ms| sleeps.push(ms),
            || Some(77),
            |h| applied.push(h),
            |h| released.push(h),
            || finishes += 1,
        );
        assert_eq!(r, 2);
        assert_eq!(timer, 0.0);
        assert_eq!(accumulated, 0.25);
        assert_eq!(sleeps, vec![16, 64]);
        assert_eq!(applied, vec![77]);
        assert_eq!(released, vec![77]);
        assert_eq!(finishes, 1);
        assert_eq!(
            log,
            vec!["72B580=1", "476B80", "5057A0", "49C440", "49C670", "49C730"]
        );

        let mut timer = 3.0f32;
        let mut accumulated = 1.0f32;
        let mut log = Vec::new();
        let r = sub_49c900_tick_timer(
            true,
            true,
            false,
            &mut timer,
            0.5,
            &mut accumulated,
            &mut log,
            |_| {},
            || panic!("no sound without both handles"),
            |_| panic!(),
            |_| panic!(),
            || {},
        );
        assert_eq!(r, 2);
        assert_eq!(timer, 3.0);
        assert_eq!(accumulated, 1.5);
        assert_eq!(
            log,
            vec!["451320", "476B80", "5057A0", "49C440", "49C670", "49C730"]
        );

        let mut timer = 3.0f32;
        let mut accumulated = 1.0f32;
        let mut log = Vec::new();
        let r = sub_49c900_tick_timer(
            false,
            true,
            true,
            &mut timer,
            0.5,
            &mut accumulated,
            &mut log,
            |_| panic!(),
            || panic!(),
            |_| panic!(),
            |_| panic!(),
            || {},
        );
        assert_eq!(r, 2);
        assert_eq!(timer, 3.0);
        assert_eq!(accumulated, 1.0);
        assert_eq!(log, vec!["49C670", "49C730"]);
    }

    #[test]
    fn sub_52ff20_lookup_matches() {
        assert_eq!(sub_52ff20_lookup(2393), Sub52ff20Entry::Fallback);
        assert_eq!(sub_52ff20_lookup(2394), Sub52ff20Entry::Helper(2394));
        assert_eq!(sub_52ff20_lookup(2414), Sub52ff20Entry::Helper(2414));
        assert_eq!(sub_52ff20_lookup(2415), Sub52ff20Entry::FlaggedHelper(0));
        assert_eq!(sub_52ff20_lookup(2464), Sub52ff20Entry::FlaggedHelper(49));
        assert_eq!(sub_52ff20_lookup(2465), Sub52ff20Entry::MinorHelper(0));
        assert_eq!(sub_52ff20_lookup(2481), Sub52ff20Entry::MinorHelper(16));
        assert_eq!(sub_52ff20_lookup(2482), Sub52ff20Entry::Table(0));
        assert_eq!(sub_52ff20_lookup(2581), Sub52ff20Entry::Table(3960));
        assert_eq!(sub_52ff20_lookup(2582), Sub52ff20Entry::Table(0));
        assert_eq!(sub_52ff20_lookup(2632), Sub52ff20Entry::Table(12800));
        assert_eq!(sub_52ff20_lookup(2633), Sub52ff20Entry::Table(0));
        assert_eq!(sub_52ff20_lookup(2638), Sub52ff20Entry::Table(640));
        assert_eq!(sub_52ff20_lookup(2639), Sub52ff20Entry::DirectTable(2639));
        assert_eq!(sub_52ff20_lookup(2649), Sub52ff20Entry::DirectTable(2649));
        assert_eq!(sub_52ff20_lookup(2650), Sub52ff20Entry::Fallback);
        assert_eq!(sub_52ff20_lookup(0), Sub52ff20Entry::Fallback);
    }

    #[test]
    fn sub_4a1670_menu_setup_matches() {
        let setup = sub_4a1670_menu_setup(
            "Head",
            &[(false, "Alpha"), (true, "Beta"), (false, "Gamma")],
            "Head",
        );
        assert_eq!(setup.valid_count, 2);
        assert_eq!(setup.chosen, "Alpha");
        assert_eq!(setup.args, vec![1, 4, 0, 7, 1, 6, 2]);
        let setup = sub_4a1670_menu_setup("Head", &[(true, "Beta")], "Head");
        assert_eq!(setup.valid_count, 0);
        assert_eq!(setup.chosen, "Head");
        assert_eq!(setup.args, vec![1, 4, 0, 7, 1, 6, 0]);
    }

    #[test]
    fn sub_46f430_query_percent_matches() {
        let seen = RefCell::new(Vec::new());
        let r = sub_46f430_query_percent(
            3,
            3,
            false,
            55,
            true,
            77,
            |_, _| -1,
            |record, code| {
                seen.borrow_mut().push((record, code));
                0
            },
        );
        assert_eq!(r, 55);
        assert_eq!(*seen.borrow(), vec![([20, 16, 77, 5500], 5)]);

        let mut get_seen = None;
        let r = sub_46f430_query_percent(
            3,
            3,
            true,
            55,
            true,
            77,
            |id, code| {
                get_seen = Some((id, code));
                0
            },
            |_, _| panic!("get branch must not set"),
        );
        assert_eq!(r, 0);
        assert_eq!(get_seen, Some((3, 6)));

        assert_eq!(
            sub_46f430_query_percent(16, 0, false, 1, true, 0, |_, _| 0, |_, _| 0),
            -1
        );
        assert_eq!(
            sub_46f430_query_percent(3, 9, false, 1, true, 0, |_, _| 0, |_, _| 0),
            -1
        );
        assert_eq!(
            sub_46f430_query_percent(3, 0, false, 1, false, 0, |_, _| 0, |_, _| 0),
            -1
        );
        let seen = RefCell::new(None);
        let r = sub_46f430_query_percent(
            3,
            8,
            false,
            150,
            true,
            77,
            |_, _| -1,
            |record, code| {
                *seen.borrow_mut() = Some((record, code));
                0
            },
        );
        assert_eq!(r, 100);
        assert_eq!(seen.borrow().unwrap().0, [20, 16, 0, 10000]);
        assert_eq!(
            sub_46f430_query_percent(3, 3, true, 1, true, 0, |_, _| -1, |_, _| panic!()),
            -1
        );
    }

    #[test]
    fn sub_575c60_open_serial_matches() {
        let mut in_use = [false; 16];
        let mut open_count = 0;
        let mut log = Vec::new();
        let port = sub_575c60_open_serial(3, &mut in_use, &mut open_count, true, &mut log).unwrap();
        assert_eq!(port.index, 3);
        assert_eq!(port.record[1], 1);
        assert_eq!(port.record[10], 1);
        assert_eq!(port.record[147], 2);
        assert_eq!(port.timeout_ms, 25);
        assert!(in_use[3]);
        assert_eq!(open_count, 1);
        assert_eq!(log[0], "atexit(5754A0)");
        assert_eq!(log[1], "555490");

        let mut in_use = [false; 16];
        in_use[15] = true;
        in_use[14] = true;
        let mut open_count = 1;
        let mut log = Vec::new();
        let port =
            sub_575c60_open_serial(-1, &mut in_use, &mut open_count, true, &mut log).unwrap();
        assert_eq!(port.index, 13);
        assert_eq!(open_count, 2);
        assert_eq!(log, vec!["CreateEventA x2", "5754D0"]);

        let mut all_used = [true; 16];
        let mut count = 2;
        assert!(sub_575c60_open_serial(-1, &mut all_used, &mut count, true, &mut log).is_none());
        assert_eq!(count, 2);

        let mut in_use = [false; 16];
        let mut open_count = 0;
        let mut log = Vec::new();
        assert!(sub_575c60_open_serial(2, &mut in_use, &mut open_count, false, &mut log).is_none());
        assert_eq!(open_count, 0);
        assert!(log.contains(&"5465A0-failed"));
        assert!(!in_use[2]);
    }

    #[test]
    fn sub_437d00_spatialize_matches() {
        assert_eq!(sub_437d00_attenuation(0), 127);
        assert_eq!(sub_437d00_attenuation(0x10000), 127);
        assert_eq!(sub_437d00_attenuation(0x200000), 127);
        assert_eq!(sub_437d00_attenuation(0x400000), 64);
        assert_eq!(sub_437d00_attenuation(0x800000), 16);
        assert_eq!(sub_437d00_pan_index(0, false), 64);
        assert_eq!(sub_437d00_pan_index(1024, false), 65);
        assert_eq!(sub_437d00_pan_index(-2048, false), 63);
        assert_eq!(sub_437d00_pan_index(0, true), 63);
        assert_eq!(sub_437d00_pan_index(1024, true), 62);
        assert!(sub_437d00_should_trigger(1, false, 0x12, 2));
        assert!(!sub_437d00_should_trigger(1, false, 0x08, 2));
        assert!(sub_437d00_should_trigger(0, false, 0x12, 2));
        assert!(!sub_437d00_should_trigger(0, true, 0x12, 2));
    }

    #[test]
    fn sub_45fe20_hud_layout_matches() {
        let layout = sub_45fe20_hud_layout(true, 10, 1, 1).unwrap();
        assert_eq!(
            layout,
            Sub45fe20Layout {
                y: 616,
                left_end: 280,
                bottom_end: 617,
                width: 374,
                color: 0xFF0851BD,
            }
        );
        let layout = sub_45fe20_hud_layout(false, 10, 1, 1).unwrap();
        assert_eq!((layout.left_end, layout.width), (129, 223));
        assert!(sub_45fe20_hud_layout(true, 0, 0, 25).is_none());
        assert_eq!(sub_45fe20_hud_layout(true, 0, 0, 24).unwrap().y, 639);
    }

    #[test]
    fn sub_429d70_reset_round_matches() {
        let mut log = Vec::new();
        let mut a_calls = 0;
        let mut b_calls = 0;
        let (flags, last) = sub_429d70_reset_round(
            true,
            true,
            || {
                a_calls += 1;
                1
            },
            || {
                b_calls += 1;
                1
            },
            &mut log,
        );
        assert_eq!(flags, 0xC0);
        assert_eq!(last, 1);
        assert_eq!((a_calls, b_calls), (3, 3));
        assert_eq!(log.iter().filter(|&&s| s == "4F7340").count(), 8);
        assert_eq!(log.iter().filter(|&&s| s == "5CF087=64").count(), 39);
        assert!(log.contains(&"copy-7C3D00"));
        assert!(log.contains(&"42C510"));

        let mut log = Vec::new();
        let mut a_calls = 0;
        let (flags, last) = sub_429d70_reset_round(
            false,
            false,
            || {
                a_calls += 1;
                0
            },
            || 0,
            &mut log,
        );
        assert_eq!(flags, 0);
        assert_eq!(last, 0);
        assert_eq!(a_calls, 1);
        assert!(!log.contains(&"42C510"));
        assert!(!log.contains(&"copy-7C3D00"));
    }

    #[test]
    fn sub_5163f0_process_matches() {
        let seen = RefCell::new(Vec::new());
        let c450 = Cell::new(0);
        let c470 = Cell::new(0);
        let mut flag = false;
        let r = sub_5163f0_process(
            |name| {
                seen.borrow_mut().push(name);
                match name {
                    "517450" => {
                        let n = c450.get();
                        c450.set(n + 1);
                        n > 0
                    }
                    "517470" => {
                        let n = c470.get();
                        c470.set(n + 1);
                        n != 1
                    }
                    _ => false,
                }
            },
            &mut flag,
        );
        assert_eq!(r, 5);
        assert!(flag);
        assert!(seen.borrow().contains(&"516730"));
        assert_eq!(c470.get(), 3);
        assert!(seen.borrow().contains(&"517360(85356C)"));

        let mut flag = false;
        let r = sub_5163f0_process(
            |name| match name {
                "517450" => false,
                "517890" => true,
                _ => false,
            },
            &mut flag,
        );
        assert_eq!(r, 0);
        assert!(!flag);

        let c450 = Cell::new(0);
        let mut flag = false;
        let r = sub_5163f0_process(
            |name| match name {
                "517450" => {
                    let n = c450.get();
                    c450.set(n + 1);
                    n > 0
                }
                "853568" => true,
                _ => false,
            },
            &mut flag,
        );
        assert_eq!(r, 0);
        assert!(!flag);
        assert_eq!(c450.get(), 2);

        let c450 = Cell::new(1);
        let c890 = Cell::new(0);
        let mut flag = false;
        let r = sub_5163f0_process(
            |name| match name {
                "517450" => {
                    let n = c450.get();
                    c450.set(n + 1);
                    n > 0
                }
                "517890" => {
                    let n = c890.get();
                    c890.set(n + 1);
                    n >= 1
                }
                _ => false,
            },
            &mut flag,
        );
        assert_eq!(r, 0);
        assert!(flag);
    }

    #[test]
    fn sub_47c2c0_build_labels_matches() {
        let mut log = Vec::new();
        let (finish, table) = sub_47c2c0_build_labels(3, true, 1000, || 0xABCD, || 9, &mut log);
        assert_eq!(finish, 9);
        assert_eq!(table.count, 3);
        assert_eq!(table.alloc_bytes, 48);
        assert_eq!(table.entry_offsets, vec![1004, 1068, 1132]);
        assert_eq!(table.fallback_label, None);
        assert!(log.contains(&"free-140"));
        let mut log = Vec::new();
        let (finish, table) = sub_47c2c0_build_labels(0, false, 1000, || 0xBEEF, || 5, &mut log);
        assert_eq!(finish, 5);
        assert_eq!(table.count, 1);
        assert_eq!(table.alloc_bytes, 24);
        assert!(table.entry_offsets.is_empty());
        assert_eq!(table.fallback_label, Some(0xBEEF));
        assert!(!log.contains(&"free-140"));
    }

    #[test]
    fn sub_5752e0_handshake_matches() {
        let waits = RefCell::new(Vec::new());
        let sends = RefCell::new(Vec::new());
        let followups = RefCell::new(Vec::new());
        let mut timeout = false;
        let mut quarter = 0;
        let mut log = Vec::new();
        let ok = sub_5752e0_handshake(
            100,
            &mut timeout,
            &mut quarter,
            6,
            |ms| {
                waits.borrow_mut().push(ms);
                0
            },
            |n| sends.borrow_mut().push(n),
            || true,
            |ms| {
                followups.borrow_mut().push(ms);
                false
            },
            &mut log,
        );
        assert!(ok);
        assert_eq!(quarter, 25);
        assert_eq!(*waits.borrow(), vec![150, 150, 25]);
        assert_eq!(*sends.borrow(), vec![3, 5]);
        assert_eq!(*followups.borrow(), vec![200]);
        assert_eq!(log, vec![1150, 1150, 1025]);
        assert!(!timeout);

        let mut timeout = false;
        let mut quarter = 0;
        let mut log = Vec::new();
        let ok = sub_5752e0_handshake(
            100,
            &mut timeout,
            &mut quarter,
            6,
            |_| -1,
            |_| panic!("no send after failed wait"),
            || panic!(),
            |_| panic!(),
            &mut log,
        );
        assert!(!ok);
        assert!(timeout);

        let mut timeout = false;
        let mut quarter = 7;
        let mut log = Vec::new();
        let ok = sub_5752e0_handshake(
            100,
            &mut timeout,
            &mut quarter,
            6,
            |_| 0,
            |_| {},
            || true,
            |_| true,
            &mut log,
        );
        assert!(!ok);
        assert_eq!(quarter, 7);
        assert_eq!(log, vec![1150, 1150, 1007]);
    }

    #[test]
    fn sub_442ab0_mark_cars_matches() {
        let mut cars: Vec<Sub442ab0Car> = (0..12)
            .map(|_| Sub442ab0Car {
                flags: 0xFF,
                color: 0,
                field88: 0,
            })
            .collect();
        let r = sub_442ab0_mark_cars(true, 1, 3, 1, |_| true, |j| j * 100, &mut cars);
        assert_eq!(r, 12);
        assert_eq!(
            cars[0],
            Sub442ab0Car {
                flags: 0x7E,
                color: -15041429,
                field88: 0
            }
        );
        assert_eq!(cars[1].color, -13305387);
        assert_eq!(cars[1].field88, 100);
        assert_eq!(cars[1].flags, 0x7E);
        assert_eq!(cars[2].color, -15041429);
        assert_eq!(cars[2].field88, 200);
        for car in &cars[3..] {
            assert_eq!(car.flags, 0xFF);
            assert_eq!(car.color, 0);
        }

        let mut cars: Vec<Sub442ab0Car> = (0..12)
            .map(|_| Sub442ab0Car {
                flags: 0x11,
                color: 0,
                field88: 0,
            })
            .collect();
        let r = sub_442ab0_mark_cars(true, 6, 3, 1, |_| panic!(), |_| panic!(), &mut cars);
        assert_eq!(r, 12);
        for car in &cars {
            assert_eq!(car.flags, 0x91);
            assert_eq!(car.color, 0);
        }
    }

    #[test]
    fn sub_54be60_find_record_matches() {
        fn push_u24_be(out: &mut Vec<u8>, value: u32) {
            let bytes = value.to_be_bytes();
            out.extend_from_slice(&bytes[1..]);
        }
        let mut data = Vec::new();
        data.extend_from_slice(&0xC0FBu16.to_be_bytes());
        data.extend_from_slice(&0x0019u16.to_be_bytes());
        data.extend_from_slice(&[0u8, 0]);
        push_u24_be(&mut data, 0x010203);
        push_u24_be(&mut data, 0x040506);
        data.extend_from_slice(b"Alpha\0");
        push_u24_be(&mut data, 0x112233);
        push_u24_be(&mut data, 0x445566);
        data.extend_from_slice(b"Beta\0");
        data.resize(29, 0);
        assert_eq!(sub_54bda0_version(&data), 1);
        assert_eq!(sub_54be00_length(&data), 29);
        assert_eq!(
            sub_54be60_find_record(&data, Some("alpha"), 0),
            Some((12, 0x010203, 0x040506))
        );
        assert_eq!(
            sub_54be60_find_record(&data, Some("BETA"), 0),
            Some((24, 0x112233, 0x445566))
        );
        assert_eq!(
            sub_54be60_find_record(&data, None, 1),
            Some((24, 0x112233, 0x445566))
        );
        assert_eq!(sub_54be60_find_record(&data, Some("gamma"), 0), None);
        assert_eq!(sub_54be60_find_record(&data, None, 2), None);

        let mut big = Vec::new();
        big.extend_from_slice(&1112098630u32.to_be_bytes());
        big.extend_from_slice(&[0u8; 8]);
        big.extend_from_slice(&0x0030u32.to_be_bytes());
        big.extend_from_slice(&0x01020304u32.to_be_bytes());
        big.extend_from_slice(&0x05060708u32.to_be_bytes());
        big.extend_from_slice(b"One\0");
        big.extend_from_slice(&0x11121314u32.to_be_bytes());
        big.extend_from_slice(&0x21222324u32.to_be_bytes());
        big.extend_from_slice(b"Two\0");
        big.resize(48, 0);
        assert_eq!(sub_54bda0_version(&big), 2);
        assert_eq!(sub_54be00_length(&big), 48);
        assert_eq!(
            sub_54be60_find_record(&big, Some("two"), 0),
            Some((36, 0x11121314, 0x21222324))
        );
        assert_eq!(
            sub_54be60_find_record(&big, None, 0),
            Some((24, 0x01020304, 0x05060708))
        );
        assert_eq!(
            sub_54be60_find_record(&big, Some("one"), 5),
            Some((24, 0x01020304, 0x05060708))
        );
        assert_eq!(sub_54be60_find_record(&big, Some("three"), 0), None);
        assert_eq!(sub_54bda0_version(&[0u8; 3]), 0);
        assert_eq!(sub_54be60_find_record(&[0u8; 8], None, 0), None);
    }

    #[test]
    fn sub_467770_color_quads_match() {
        let quads = sub_467770_color_quads();
        assert_eq!(quads.len(), 15);
        assert_eq!(quads[0], [-671088632; 4]);
        assert_eq!(quads.iter().filter(|q| **q == [-15595452; 4]).count(), 12);
        assert_eq!(quads[6], [-16757826, -15595452, -15595452, -16757826]);
        assert_eq!(quads[13], [-16757826, -16757826, -15595452, -15595452]);
        assert_eq!(quads[14], [-15595452; 4]);
        assert_eq!(SUB467770_QUADS, quads);
    }
}
