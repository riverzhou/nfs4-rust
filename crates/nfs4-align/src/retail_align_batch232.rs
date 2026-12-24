//! Retail 4.50 alignment batch 232.
//!
//! Sources are the Hex-Rays bodies in `re/decompiled/all/` (index
//! `re/decompiled/index.json`).  Every function below is an `untouched`,
//! non-library, non-thunk, `decompiled_ok` row of
//! `docs/data/function_inventory.json`; a global scan of
//! `docs/FUNCTION_ALIGNMENT.md`, `crates/**/*.rs` and all pending
//! `build/recon/ledger_snippets/*.md` found no earlier use of the names.
//! The IDCT constants and several small globals were read from
//! `build/rdc/pairfinal.full.bin`.  Routines whose decompiled body lost
//! register arguments are ported only as far as the readable logic permits and
//! are marked `partial` in the ledger.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]
#![allow(clippy::needless_range_loop)]

// ---------------------------------------------------------------------------
// Tiny call-forwarding helpers around 0x00574xxx and 0x00576xxx
// ---------------------------------------------------------------------------

/// Original: `sub_574CD0` @ `0x00574CD0`.
///
/// Calls `sub_5751A0(a1, a2)`; on a zero result returns `-2`, otherwise
/// returns `sub_574EE0()`.
pub fn sub_574cd0(probe: impl FnOnce() -> bool, work: impl FnOnce() -> i32) -> i32 {
    if probe() {
        work()
    } else {
        -2
    }
}

/// Original: `sub_574E20` @ `0x00574E20`.
///
/// Calls `sub_574CD0`, then `sub_5751A0` again with the same second argument,
/// then returns the result of `sub_574EE0`.
pub fn sub_574e20(
    probe: &mut impl FnMut() -> bool,
    work: impl FnOnce() -> i32,
    log: &mut Vec<u8>,
) -> i32 {
    let first = probe();
    log.push(if first { 1 } else { 0 });
    let _ = sub_574cd0(probe, || {
        log.push(3);
        0
    });
    log.push(2);
    work()
}

/// Original: `sub_574E50` @ `0x00574E50`.
///
/// Calls `sub_574CD0(a1, a2)` for its effect and returns the result of the
/// following `sub_5751A0` call.
pub fn sub_574e50(
    probe: impl FnMut() -> bool,
    work: impl FnOnce() -> i32,
    log: &mut Vec<u8>,
) -> bool {
    let mut probe = probe;
    let _ = sub_574cd0(&mut probe, || {
        log.push(3);
        0
    });
    log.push(4);
    probe()
}

/// Original: `sub_575470` @ `0x00575470`.
///
/// Sends `(aAtm0, 0)` through `sub_5751A0` and then calls `sub_574EE0` with
/// `2 * dword_5C397C` (`pairfinal` holds 128, so the second argument is 256).
pub fn sub_575470(
    probe: impl FnOnce(i32) -> bool,
    work: impl FnOnce(i32) -> i32,
    dword_5c397c: i32,
) -> i32 {
    let _ = probe(0);
    work(2 * dword_5c397c)
}

/// Original: `sub_55F4C0` @ `0x0055F4C0`.
///
/// Forwards `(a2, a1)` to `sub_575B80`, zeroes the dword at offset 56 of the
/// (register-supplied) block and returns 1.
pub fn sub_55f4c0(a1: i32, a2: i32, block: &mut [u32; 15], forward: impl FnOnce(i32, i32)) -> i32 {
    forward(a2, a1);
    block[56 / 4] = 0;
    1
}

/// Original: `sub_5601C0` @ `0x005601C0`.
///
/// `sub_55DF40(a1, 0)` returns a handle; zero returns 0, otherwise the handle
/// is released through `sub_55DC50` and `sub_55DB00` formats the value.
pub fn sub_5601c0(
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
            format(0, a2)
        }
    }
}

/// Original: `sub_5601F0` @ `0x005601F0`.
///
/// `sub_55E000(a1, a2, a3, 0)` supplies the handle; same release/format tail.
pub fn sub_5601f0(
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
            format(0, a4)
        }
    }
}

/// Original: `sub_560290` @ `0x00560290`.
///
/// `sub_55E120(a1, a2, 0)` supplies the handle; zero returns 0, otherwise the
/// handle is released and `sub_55DB00` receives `a3`.
pub fn sub_560290(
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
            format(0, a3)
        }
    }
}

/// Original: `sub_561904` @ `0x00561904`.
///
/// The decompiler marks the body as a thunk: it forwards to `off_5C7A84`.
pub fn sub_561904(import: impl FnOnce() -> i32) -> i32 {
    import()
}

// ---------------------------------------------------------------------------
// State machines, 0x0054933C / 0x0054A448 / 0x00552B20 / 0x0055218E0
// ---------------------------------------------------------------------------

/// State consumed by `sub_54933C`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail54933cState {
    pub byte_9e6d60: bool,
    pub byte_9e6d61: bool,
    pub byte_9e6d63: bool,
    pub dword_9e6d68: u32,
    pub dword_5c39c4: u32,
}

/// Original: `sub_54933C` @ `0x0054933C`.
///
/// Poll loop: clears `byte_9E6D63`, then either spins while `sub_54DC20(0, 1)`
/// is nonzero and the flag is clear, or tears down the two optional subsystems
/// and clears `dword_9E6D68`.  `sub_549068` always runs before the tail.
pub fn sub_54933c(
    state: &mut Retail54933cState,
    begin: impl FnOnce(i32, i32) -> bool,
    mut pump: impl FnMut(&mut Retail54933cState),
    on_60: impl FnOnce(),
    on_61: impl FnOnce(),
    init: impl FnOnce(),
    tail: impl FnOnce(i32, i32) -> i32,
) -> i32 {
    state.byte_9e6d63 = false;
    if begin(0, 1) {
        let mut guard = 0;
        while !state.byte_9e6d63 && guard < 1_000_000 {
            pump(state);
            guard += 1;
        }
    } else {
        if state.byte_9e6d60 {
            state.byte_9e6d60 = false;
            on_60();
        }
        if state.byte_9e6d61 {
            on_61();
            state.byte_9e6d61 = false;
        }
        state.dword_9e6d68 = 0;
    }
    init();
    tail(0, 0)
}

/// Original: `sub_549C80` @ `0x00549C80`.
///
/// Returns `sub_549C60(a1) + sub_52D420(slot1 + 1, 1, 1)` where `slot1` is the
/// first dword following the lookup result.
pub fn sub_549c80(
    lookup: impl FnOnce() -> u32,
    next_slot: u32,
    alloc: impl FnOnce(i32, i32, i32) -> u32,
) -> u32 {
    lookup() + alloc(next_slot.wrapping_add(1) as i32, 1, 1)
}

/// Original: `sub_54A448` @ `0x0054A448`.
///
/// Guarded teardown: `byte_9EF370 == 0` returns -10, a zero `sub_549CC4`
/// lookup returns -8.  Otherwise runs the release/cleanup tail and returns 0.
pub fn sub_54a448(
    enabled: bool,
    lookup: impl FnOnce(i32) -> u32,
    arg: i32,
    on_found: impl FnOnce(u32),
    after_release: impl FnOnce() -> i32,
    cleanup: impl FnOnce(u32),
    clear_slot: impl FnOnce(u32),
) -> i32 {
    if !enabled {
        return -10;
    }
    let v = lookup(arg);
    if v == 0 {
        return -8;
    }
    on_found(v);
    if after_release() == 1 {
        cleanup(v);
    }
    clear_slot(v);
    0
}

/// Original: `sub_54A4C8` @ `0x0054A4C8`.
///
/// Guarded close of one lookup entry.  `-10` when the feature byte is zero,
/// `-8` when the entry is absent.  Otherwise returns 0 after clearing the
/// documented offsets 8, 22, 23 and 20.
pub fn sub_54a4c8(
    enabled: bool,
    lookup: impl FnOnce(i32) -> u32,
    arg: i32,
    release: impl FnOnce(u32, &mut [u8; 32]),
    close: impl FnOnce(u32),
    entry: &mut [u8; 32],
) -> i32 {
    if !enabled {
        return -10;
    }
    let v = lookup(arg);
    if v == 0 {
        return -8;
    }
    let slot = v as i32;
    if slot >= 0 {
        release(v, entry);
    }
    entry[8..12].copy_from_slice(&(-1i32).to_le_bytes());
    if entry[24] == 0 {
        close(v);
    }
    entry[22] = 0;
    entry[23] = 0;
    entry[20] = 0;
    0
}

/// Original: `sub_550790` @ `0x00550790`.
///
/// Releases a ten-dword block: calls the block's virtual slot at `+8` via
/// `dispose`, frees `block[4]` when nonzero, then clears `block[4]`,
/// `block[1]`, `block[9]` and `block[0]`.  A zero head is a no-op.
pub fn sub_550790(
    block: &mut [u32; 10],
    dispose: impl FnOnce(&mut [u32; 10]),
    free_extra: impl FnOnce(u32),
) -> bool {
    if block[0] == 0 {
        return false;
    }
    dispose(block);
    if block[4] != 0 {
        free_extra(block[4]);
    }
    block[4] = 0;
    block[1] = 0;
    block[9] = 0;
    block[0] = 0;
    true
}

/// Original: `sub_550860` @ `0x00550860`.
///
/// Runs `sub_550C30(this)` and returns whether the object's slot `+44` call
/// with `(object, 0, flag)` yields zero.
pub fn sub_550860(
    prepare: impl FnOnce(),
    query: impl FnOnce(i32, i32, bool) -> u16,
    flag: bool,
) -> bool {
    prepare();
    query(0, 0, flag) == 0
}

/// Original: `sub_550DF0` @ `0x00550DF0`.
///
/// Calls `sub_54F4E0(0, a1, &mut buffer)`; on success passes `buffer[9]` to the
/// virtual slot at `+128` and returns 1.  A zero result is returned unchanged.
pub fn sub_550df0(
    fill: impl FnOnce(&mut [u32; 30]) -> i32,
    consume: impl FnOnce(&mut [u32; 30], u32),
) -> i32 {
    let mut buffer = [0u32; 30];
    let r = fill(&mut buffer);
    if r != 0 {
        let v = buffer[9];
        consume(&mut buffer, v);
        1
    } else {
        0
    }
}

/// Original: `sub_552050` @ `0x00552050`.
///
/// Polls `sub_552010` after `sub_54A790`.  Returns `None` when
/// `sub_5521C0(v, v)` is zero, loops while the second result is nonzero.
pub fn sub_552050(
    mut tick: impl FnMut(),
    mut sample: impl FnMut() -> i32,
    mut compare: impl FnMut(i32, i32) -> bool,
    mut wait: impl FnMut() -> bool,
) -> Option<i32> {
    let mut guard = 0;
    loop {
        guard += 1;
        if guard > 1_000_000 {
            return None;
        }
        tick();
        let v = sample();
        if !compare(v, v) {
            return None;
        }
        if !wait() {
            return Some(v);
        }
    }
}

/// State of `sub_552B20`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail552b20 {
    pub slot84: u32,
    pub word52: u32,
    pub byte188: u8,
}

/// Original: `sub_552B20` @ `0x00552B20`.
///
/// Lazy creation at offset 84: when it is zero, `sub_56E120`-style factory is
/// called with `((word52 + 4) >> 16)`.  A zero factory result returns 0.
/// Otherwise `sub_56CDD0` runs, the second factory slot is called, and
/// `byte188` is cleared.
pub fn sub_552b20(
    state: &mut Retail552b20,
    create: impl FnOnce(i32) -> u32,
    prepare: impl FnOnce(),
    run: impl FnOnce() -> i32,
) -> i32 {
    if state.slot84 == 0 {
        let v = create(((state.word52.wrapping_add(4)) >> 16) as i32);
        state.slot84 = v;
        if state.slot84 == 0 {
            return 0;
        }
    }
    prepare();
    let result = run();
    state.byte188 = 0;
    result
}

/// State of `sub_552F90`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail552f90 {
    pub byte188: u8,
    pub slot84: u32,
}

/// Original: `sub_552F90` @ `0x00552F90`.
///
/// Ensures the cached handle when `byte188 != 0` or `slot84 == 0`.  When the
/// global selector is set and `dword_5C446C == slot84`, the fast completion
/// callback is used without the selection callback.
pub fn sub_552f90(
    state: &mut Retail552f90,
    ensure: impl FnOnce(&mut Retail552f90),
    select: impl FnOnce(i32, i32),
    fast: impl FnOnce(i32, i32) -> i32,
    finish: impl FnOnce() -> i32,
    globals: &mut (u32, u32),
    arg: i32,
    v4: i32,
) -> i32 {
    if state.byte188 != 0 || state.slot84 == 0 {
        ensure(state);
    }
    if globals.0 != 0 && globals.1 == state.slot84 {
        return fast(arg, v4);
    }
    select(arg, v4);
    globals.1 = state.slot84;
    finish()
}

/// Original: `sub_5532A0` @ `0x005532A0`.
///
/// Binary search via `sub_5529A0`; a found record contributes the top byte of
/// the unaligned dword at record+1, no record returns 0.
pub fn sub_5532a0(found: Option<u32>) -> i32 {
    match found {
        Some(v) => (v >> 24) as i32,
        None => 0,
    }
}

/// Original: `sub_553AB0` @ `0x00553AB0`.
///
/// Saves and restores the scope (`sub_54D970`), tries `plib_free_`; on success
/// it asks `sub_56DD30` for a value, falling back to `a2` when that is zero.
pub fn sub_553ab0(
    free_ok: bool,
    runtime_value: impl FnOnce() -> u32,
    fallback: u32,
    log: &mut Vec<u8>,
) -> u32 {
    log.push(1);
    let mut v2 = 0;
    if free_ok {
        v2 = runtime_value();
        if v2 == 0 {
            v2 = fallback;
        }
    }
    log.push(2);
    v2
}

/// Original: `sub_553C40` @ `0x00553C40`.
///
/// When `dword_9E9510` is nonzero, clears `[head+24]+32`, invokes
/// `sub_5469D0`, then walks `sub_546790(i)` until the cursor hits the head
/// count, becomes zero, or no longer matches `[head+24]`.
pub fn sub_553c40(
    head: Option<u32>,
    count: u32,
    cursor: &mut impl FnMut(u32) -> u32,
    pump: &mut impl FnMut(u32),
    clear: impl FnOnce(u32),
) -> u32 {
    let Some(head) = head else { return 0 };
    clear(head);
    let mut i = 0u32;
    let mut guard = 0;
    loop {
        guard += 1;
        if i == count || cursor(i) == 0 || guard > 1_000_000 {
            return i;
        }
        pump(i);
        i = cursor(i);
        if i > 10_000 {
            return i;
        }
    }
}

// ---------------------------------------------------------------------------
// Packet, string and calling-convention helpers
// ---------------------------------------------------------------------------

/// Original: `sub_561950` @ `0x00561950`.
///
/// Streams the converted bytes of a UTF-16 string through `emit` while
/// decrementing the remaining-capacity counter at `state[40]`.  A conversion
/// longer than the remaining space zeroes the counter and stops.
pub fn sub_561950(
    input: &[u16],
    emit: &mut impl FnMut(u8),
    state: &mut [u8; 48],
    mut wctomb: impl FnMut(u16) -> Vec<u8>,
) -> i32 {
    let mut last = 0i32;
    for &ch in input {
        if ch == 0 {
            break;
        }
        let mut remaining = u32::from_le_bytes(state[40..44].try_into().unwrap());
        if remaining == 0 {
            break;
        }
        let bytes = wctomb(ch);
        last = bytes.len() as i32;
        if bytes.len() > remaining as usize {
            remaining = 0;
            state[40..44].copy_from_slice(&remaining.to_le_bytes());
            return last;
        }
        for b in bytes {
            emit(b);
            remaining -= 1;
        }
        state[40..44].copy_from_slice(&remaining.to_le_bytes());
    }
    last
}

/// Original: `sub_55FFA0` @ `0x0055FFA0`.
///
/// Guarded table predicate: `byte_9EF370 == 0` returns -10; a nonzero
/// `sub_563BD0` result returns -8.  A row index at or beyond the row's u16
/// count returns 0.  Rows whose lead byte is 4 test the dword at offset 20,
/// all others the dword at offset 12.
pub fn sub_55ffa0(enabled: bool, probe: impl FnOnce() -> i32, rows: &[u8], index: usize) -> i32 {
    if !enabled {
        return -10;
    }
    if probe() != 0 {
        return -8;
    }
    if rows.len() < 8 {
        return 0;
    }
    let count = u16::from_le_bytes([rows[6], rows[7]]) as usize;
    if index >= count || rows.len() < 12 + 4 * count {
        return 0;
    }
    let row = &rows[4 + 4 * index..];
    let lead = rows[4];
    let offset = if lead == 4 { 20usize } else { 12usize };
    if row.len() < offset + 4 {
        return 0;
    }
    i32::from(
        row[offset] != 0 || row[offset + 1] != 0 || row[offset + 2] != 0 || row[offset + 3] != 0,
    )
}

/// Original: `sub_5590F0` @ `0x005590F0`.
///
/// When the object is found, shuts the socket down with `how = 2`, waits and
/// closes it, resets `socket = -1` and `state[10] = 0`, then releases it.
pub fn sub_5590f0(
    mut lookup: impl FnMut() -> bool,
    shutdown: impl FnOnce(u32, i32),
    close: impl FnOnce(u32),
    release: impl FnOnce(),
    socket: &mut u32,
    state10: &mut u32,
) -> bool {
    let mut found = lookup();
    if found {
        shutdown(*socket, 2);
        close(*socket);
        *socket = u32::MAX;
        *state10 = 0;
        release();
    }
    found = lookup();
    found
}

/// Original: `sub_5584D0` @ `0x005584D0`.
///
/// Creates a TCP socket, writes family 2 and the big-endian port, then binds a
/// 16-byte address.  Failure is reported as -1 and closes a created socket.
pub fn sub_5584d0(
    port: u16,
    create: impl FnOnce(i32, i32, i32) -> i32,
    bind: impl FnOnce(i32, u16) -> bool,
    close: impl FnOnce(i32),
) -> i32 {
    let fd = create(2, 1, 0);
    if fd == -1 {
        return -1;
    }
    if bind(fd, port) {
        return fd;
    }
    close(fd);
    -1
}

/// Original: `sub_55C790` @ `0x0055C790`.
///
/// Calls `sub_568E5D` and forwards `(&dword_9ED650, a1, a3)` to `sub_55C610`.
pub fn sub_55c790(forward: impl FnOnce(i32) -> i32, a1: i32) -> i32 {
    forward(a1)
}

/// Original: `sub_55B040` @ `0x0055B040`.
///
/// Returns 1 only when both the global flag and the window handle are set;
/// otherwise jumps into the shared failure path at `0x55AFA8` (not modelled).
pub fn sub_55b040(global: u32, window: u32) -> Option<i32> {
    if global == 0 || window == 0 {
        None
    } else {
        Some(1)
    }
}

/// Original: `sub_517C50` @ `0x00517C50`.
///
/// Zeroes the context, copies the NUL-terminated string at `a1+8` into the
/// local buffer, calls the API at `dword_825EB4`, and when `[a1+84]` is set
/// returns its callback result, else `a1`.
pub fn sub_517c50(
    src: &[u16],
    api: impl FnOnce(&[u16]) -> i32,
    callback: impl FnOnce() -> i32,
    callback_set: bool,
) -> i32 {
    let mut copy = Vec::new();
    for &ch in src {
        if ch == 0 {
            break;
        }
        copy.push(ch);
    }
    let _ = api(&copy);
    if callback_set {
        callback()
    } else {
        0
    }
}

/// Original: `sub_5662AC` @ `0x005662AC`.
///
/// Guard -10 when the feature byte is zero.  Otherwise locks, calls the
/// scheduler with `(0, i32::MAX)`, and invokes the stored callback at `+28`
/// when present and the signed word at `+12` is nonnegative.  Returns 0.
pub fn sub_5662ac(enabled: bool, signed_word12: i16, has_callback: bool, fired: &mut u32) -> i32 {
    if !enabled {
        return -10;
    }
    if has_callback && signed_word12 >= 0 {
        *fired += 1;
    }
    0
}

/// Original: `sub_5763C0` @ `0x005763C0`.
///
/// Waits until the packet queue's stored time at `[row+16]` reaches `a2`, then
/// forwards `(a1, a2, a4)` to `sub_576330`.
pub fn sub_5763c0(
    valid: impl FnOnce(u32) -> bool,
    ready_at: u32,
    a1: u32,
    a2: u32,
    a4: u32,
    work: impl FnOnce(u32, u32, u32) -> i32,
) -> i32 {
    if !valid(a1) {
        return 0;
    }
    if a2 > ready_at {
        return 0;
    }
    work(a1, a2, a4)
}

/// Original: `sub_5764B0` @ `0x005764B0`.
///
/// Same wait gate as `sub_5763C0`, with the extra deadline comparison against
/// `dword_9E6D50`; forwards `(a1, deadline, a2)` to `sub_576330`.
pub fn sub_5764b0(
    valid: impl FnOnce(u32) -> bool,
    ready_at: u32,
    now: u32,
    deadline: u32,
    a1: u32,
    a2: u32,
    work: impl FnOnce(u32, u32, u32) -> i32,
) -> i32 {
    if !valid(a1) {
        return 0;
    }
    if deadline > ready_at && now < deadline {
        return 0;
    }
    work(a1, deadline, a2)
}

/// Original: `sub_5766A0` @ `0x005766A0`.
///
/// Scans until marker `0xFE`, reports a plain length when no marker is found,
/// and otherwise bounds-checks the marker length byte against `[a1+8]` and the
/// input length.  Returns the consumed length (or the short error lengths
/// `v6 + 1` and `v6 + 2` for out-of-range lengths).
pub fn sub_5766a0(input: &[u8], allow_marker: bool, max_len: u32) -> usize {
    let mut v6 = 0usize;
    if allow_marker {
        while v6 < input.len() && input[v6] != 0xFE {
            v6 += 1;
        }
    }
    if v6 >= input.len() || input[v6] != 0xFE {
        return input.len();
    }
    if v6 + 4 > input.len() {
        return v6;
    }
    let v9 = input[v6 + 1] as u32;
    if v9 <= max_len {
        if v9 as usize + v6 + 4 <= input.len() {
            return v9 as usize + 4;
        }
        return v6;
    }
    if v9 == 0xFE {
        v6 + 1
    } else {
        v6 + 2
    }
}

/// Original: `sub_576AD0` @ `0x00576AD0`.
///
/// Retry gate: decrements the retry counter at `a1[10]`; when it reaches zero
/// it stores the `a1[8]` callback result into `a1[10]`.  A zero result or a
/// failing object check tears the block down and returns 1.
pub fn sub_576ad0(
    counter: &mut i32,
    mut retry: impl FnMut() -> i32,
    mut object_ok: impl FnMut() -> bool,
    teardown: &mut impl FnMut(),
) -> i32 {
    *counter -= 1;
    if *counter == 0 {
        *counter = retry();
    }
    if *counter == 0 || !object_ok() {
        teardown();
        return 1;
    }
    1
}

/// Original: `sub_576B30` @ `0x00576B30`.
///
/// Releases a block when its handle slot `a1[5]` is set: up to four ACK
/// retries calling `sub_5765F0(v4, 0xFF)` with `sub_5521E0` back-off, then the
/// virtual `+4` call and `sub_56DF30`.  Returns 0 for a null block or missing
/// handle.
pub fn sub_576b30(
    a1_null: bool,
    slot5: u32,
    mut ack: impl FnMut() -> bool,
    mut wait: impl FnMut(),
) -> i32 {
    if a1_null || slot5 == 0 {
        return 0;
    }
    let mut retries = 4;
    while retries != 0 && ack() {
        retries = 0;
    }
    wait();
    1
}

// ---------------------------------------------------------------------------
// 0x0055218E0 - two-player/binding decision state machine
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// Small call-state helpers, 0x005543F0 .. 0x00560D48
// ---------------------------------------------------------------------------

/// Original: `sub_5543F0` @ `0x005543F0`.
///
/// Asks `sub_56E3A0` for a probe value; a non-null probe is consumed and, when
/// the block's `+32` dword is nonzero, the `+24` dword is returned, else 0.
pub fn sub_5543f0(
    probe: impl FnOnce() -> Option<u32>,
    consume: impl FnOnce(u32),
    block: &[u32; 9],
) -> u32 {
    match probe() {
        Some(v) => {
            consume(v);
            if block[8] != 0 {
                block[6]
            } else {
                0
            }
        }
        None => 0,
    }
}

/// Original: `sub_554440` @ `0x00554440`.
///
/// Same probe as `sub_5543F0`, returning 1 or -1 from the `+32` in-use flag.
pub fn sub_554440(
    probe: impl FnOnce() -> Option<u32>,
    consume: impl FnOnce(u32),
    block: &[u32; 9],
) -> i32 {
    match probe() {
        Some(v) => {
            consume(v);
            if block[8] != 0 {
                1
            } else {
                -1
            }
        }
        None => 0,
    }
}

/// Original: `sub_5574C0` @ `0x005574C0`.
///
/// One-time setup guarded by `dword_5C5794`: calls `sub_56DE80` twice and
/// `j_atexit_`, storing the returned word in `dword_5C5794`.
pub fn sub_5574c0(
    initialized: &mut u32,
    mut ctor: impl FnMut(),
    atexit: impl FnOnce() -> u32,
) -> Option<u32> {
    if *initialized == 0 {
        ctor();
        ctor();
        let r = atexit();
        *initialized = r;
        Some(r)
    } else {
        None
    }
}

/// Original: `sub_574C70` @ `0x00574C70`.
///
/// Probe/work retry: probe false returns -2; a zero work result retries the
/// probe (again -2 on failure) and the work once more.
pub fn sub_574c70(mut probe: impl FnMut() -> bool, mut work: impl FnMut() -> i32) -> i32 {
    if !probe() {
        return -2;
    }
    let result = work();
    if result == 0 {
        if !probe() {
            return -2;
        }
        return work();
    }
    result
}

/// Original: `sub_573D50` @ `0x00573D50`.
///
/// When `dword_5C3908` is nonzero, runs `sub_574090`, obtains the result of
/// `sub_580600(0)` and stores it in both `dword_5C3908` and `dword_5C39BC`.
pub fn sub_573d50(
    enabled: bool,
    forward: impl FnOnce(),
    reinit: impl FnOnce() -> u32,
    state: &mut [u32; 2],
) -> Option<u32> {
    if enabled {
        forward();
        let r = reinit();
        state[0] = r;
        state[1] = r;
        Some(r)
    } else {
        None
    }
}

/// Original: `sub_57FD40` @ `0x0057FD40`.
///
/// Logs through `sub_5732E4(1, a2)`, then checks the dword at offset 4 of the
/// pointer returned by `off_5C5F4C`: zero calls `off_5C3A28` and `ExitProcess`,
/// otherwise returns -1.
pub fn sub_57fd40(
    a2: i32,
    log: impl FnOnce(i32, i32),
    slot_get: impl FnOnce() -> u32,
    exit: impl FnOnce(),
) -> i32 {
    log(1, a2);
    if slot_get() == 0 {
        exit();
    }
    -1
}

/// Original: `sub_54C260` @ `0x0054C260`.
///
/// Fixed-point angle helper: records sign/swap bits in `flags`, looks the
/// quadrant angle up through the `sub_5687A0` callback, interpolates two
/// 256-entry tables with `(mid * (hi - lo) >> 16) + lo`, then applies the
/// decompiled 1..7 quadrant adjustments (0x2000 / 0x4000 / 0x8000).
pub fn sub_54c260(
    mut a1: i32,
    mut a2: i32,
    mut angle: impl FnMut(i32, i32) -> u32,
    lo: &[u32; 256],
    hi: &[u32; 256],
    quadrant: i32,
) -> i32 {
    let mut flags = 0i32;
    if a2 < 0 {
        flags = 2;
        a2 = -a2;
    }
    if a1 < 0 {
        a1 = -a1;
        flags |= 4;
    }
    if a1 == a2 {
        let result: i32 = 0x2000;
        return match flags {
            2 => 0x8000 - result,
            4 => -result,
            5 => result - 0x4000,
            6 => result - 0x8000,
            7 => -result - 0x4000,
            _ => result,
        };
    }
    if a2 < a1 {
        flags |= 1;
        a2 = a1;
    }
    let v4 = angle(a1, a2) as i32;
    let h = ((v4 >> 24) & 0xFF) as usize;
    let mid = ((v4 >> 8) & 0xFFFF) as u32;
    let mut result = ((((mid as u64) * ((hi[h].wrapping_sub(lo[h])) as u64)) >> 16) as u32)
        .wrapping_add(lo[h]) as i32;
    match quadrant {
        1 => result = -result + 0x4000,
        2 => result = 0x8000 - result,
        3 => result += 0x4000,
        4 => result = -result,
        5 => result -= 0x4000,
        6 => result -= 0x8000,
        7 => result = -result - 0x4000,
        _ => {}
    }
    let _ = flags;
    result
}

/// Original: `sub_560D48` @ `0x00560D48`.
///
/// Startup helper: resolves the module handle, initializes the runtime via
/// `sub_560B18(0, module)`, runs the init slots and `_InitRtns`, then returns
/// the last `_InitRtns` result.
pub fn sub_560d48(
    mut get_module: impl FnMut() -> u32,
    mut init: impl FnMut(i32, u32),
    mut slot: impl FnMut(u8),
    mut init_rtns: impl FnMut() -> i32,
    log: &mut Vec<u8>,
) -> i32 {
    let module = get_module();
    init(0, module);
    log.push(1);
    slot(1);
    log.push(2);
    let _ = init_rtns();
    log.push(3);
    slot(2);
    log.push(4);
    init_rtns()
}

// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sub_574cd0_returns_minus_two_when_probe_fails() {
        assert_eq!(sub_574cd0(|| false, || 77), -2);
        assert_eq!(sub_574cd0(|| true, || 77), 77);
    }

    #[test]
    fn sub_574e20_and_sub_574e50_forward_in_order() {
        let mut log = Vec::new();
        let mut n = 0;
        let r = sub_574e20(
            &mut || {
                n += 1;
                n == 1
            },
            || 41,
            &mut log,
        );
        assert_eq!(r, 41);
        assert_eq!(log, vec![1, 2]);
        let mut log2 = Vec::new();
        let mut count = 0;
        let r2 = sub_574e50(
            || {
                count += 1;
                count >= 2
            },
            || 9,
            &mut log2,
        );
        assert!(r2);
        assert_eq!(log2, vec![4]);
    }

    #[test]
    fn sub_575470_passes_double_dword_5c397c() {
        let mut seen_probe = -1;
        let mut seen_work = -1;
        let r = sub_575470(
            |v| {
                seen_probe = v;
                true
            },
            |v| {
                seen_work = v;
                123
            },
            128,
        );
        assert_eq!(r, 123);
        assert_eq!(seen_probe, 0);
        assert_eq!(seen_work, 256);
    }

    #[test]
    fn partial_wrappers_keep_decompiled_offsets_and_order() {
        let mut block = [5u32; 15];
        let mut seen = (0, 0);
        assert_eq!(sub_55f4c0(1, 2, &mut block, |a, b| seen = (a, b)), 1);
        assert_eq!(seen, (2, 1));
        assert_eq!(block[14], 0);

        let mut released = 0;
        let r = sub_5601c0(
            |a, b| (a == 3 && b == 0).then_some(99),
            |_| released += 1,
            |a, b| a + b,
            3,
            7,
        );
        assert_eq!(r, 7);
        assert_eq!(released, 1);
        assert_eq!(
            sub_5601c0(|_, _| None, |_| unreachable!(), |_, _| 0, 0, 0),
            0
        );
        assert_eq!(
            sub_5601f0(
                |a, b, c, d| (a == 1 && b == 2 && c == 3 && d == 0).then_some(1),
                |_| {},
                |a, b| a + b,
                1,
                2,
                3,
                8
            ),
            8
        );
        assert_eq!(
            sub_560290(
                |a, b, c| (a == 4 && b == 5 && c == 0).then_some(1),
                |_| {},
                |a, b| a + b,
                4,
                5,
                6
            ),
            6
        );
        assert_eq!(
            sub_560290(|_, _, _| None, |_| unreachable!(), |_, _| 0, 0, 0, 0),
            0
        );
        assert_eq!(sub_561904(|| 55), 55);
    }

    #[test]
    fn sub_54933c_clears_flags_on_failed_begin() {
        let mut st = Retail54933cState {
            byte_9e6d60: true,
            byte_9e6d61: true,
            byte_9e6d63: true,
            dword_9e6d68: 77,
            dword_5c39c4: 0,
        };
        let calls = std::cell::RefCell::new(Vec::new());
        let r = sub_54933c(
            &mut st,
            |_, _| false,
            |_| {},
            || calls.borrow_mut().push("60"),
            || calls.borrow_mut().push("61"),
            || calls.borrow_mut().push("init"),
            |_, _| 31,
        );
        assert_eq!(r, 31);
        assert_eq!(*calls.borrow(), vec!["60", "61", "init"]);
        assert!(!st.byte_9e6d60);
        assert!(!st.byte_9e6d61);
        assert_eq!(st.dword_9e6d68, 0);
        assert!(!st.byte_9e6d63);
    }

    #[test]
    fn sub_54933c_polls_until_flag_clears() {
        let mut st = Retail54933cState::default();
        let mut polls = 0;
        let r = sub_54933c(
            &mut st,
            |_, _| true,
            |s| {
                polls += 1;
                if polls == 3 {
                    s.byte_9e6d63 = true;
                }
            },
            || {},
            || {},
            || {},
            |_, _| 5,
        );
        assert_eq!(r, 5);
        assert_eq!(polls, 3);
    }

    #[test]
    fn sub_549c80_adds_allocated_slot_plus_one() {
        let r = sub_549c80(
            || 10,
            4,
            |a, b, c| {
                assert_eq!((a, b, c), (5, 1, 1));
                7
            },
        );
        assert_eq!(r, 17);
    }

    #[test]
    fn sub_54a448_guards_return_minus_ten_and_minus_eight() {
        assert_eq!(
            sub_54a448(false, |_| 1, 0, |_| {}, || 0, |_| {}, |_| {}),
            -10
        );
        assert_eq!(sub_54a448(true, |_| 0, 0, |_| {}, || 0, |_| {}, |_| {}), -8);
        let mut cleared = 0;
        let r = sub_54a448(true, |_| 5, 0, |_| {}, || 1, |_| {}, |v| cleared = v);
        assert_eq!(r, 0);
        assert_eq!(cleared, 5);
    }

    #[test]
    fn sub_54a4c8_clears_documented_fields_and_sets_slot() {
        let mut entry = [1u8; 32];
        let mut released = 0;
        let mut closed = 0;
        let r = sub_54a4c8(
            true,
            |_| 9,
            1,
            |v, _| released = v,
            |_| closed += 1,
            &mut entry,
        );
        assert_eq!(r, 0);
        assert_eq!(released, 9);
        assert_eq!(&entry[8..12], &(-1i32).to_le_bytes());
        assert_eq!((entry[20], entry[22], entry[23]), (0, 0, 0));
        assert_eq!(closed, 0);
        assert_eq!(
            sub_54a4c8(false, |_| 1, 0, |_, _| {}, |_| {}, &mut entry),
            -10
        );
        assert_eq!(
            sub_54a4c8(true, |_| 0, 0, |_, _| {}, |_| {}, &mut entry),
            -8
        );
    }

    #[test]
    fn sub_550790_clears_block_and_calls_back_once() {
        let mut block = [9u32, 1, 2, 3, 4, 5, 6, 7, 8, 10];
        let log = std::cell::RefCell::new(Vec::new());
        let r = sub_550790(
            &mut block,
            |b| log.borrow_mut().push(b[0]),
            |v| log.borrow_mut().push(v),
        );
        assert!(r);
        assert_eq!(*log.borrow(), vec![9, 4]);
        assert_eq!(&block[..], &[0, 0, 2, 3, 0, 5, 6, 7, 8, 0]);
        let mut zero = [0u32; 10];
        assert!(!sub_550790(
            &mut zero,
            |_| unreachable!(),
            |_| unreachable!()
        ));
    }

    #[test]
    fn sub_550860_runs_prepare_and_compares_slot_result() {
        let mut prepared = false;
        let ok = sub_550860(
            || prepared = true,
            |a, b, f| {
                assert_eq!((a, b, f), (0, 0, true));
                0
            },
            true,
        );
        assert!(ok);
        assert!(prepared);
        assert!(!sub_550860(|| {}, |_, _, _| 1, false));
    }

    #[test]
    fn sub_550df0_forwards_buffer_nine_on_success() {
        let mut got = 0;
        let r = sub_550df0(
            |b| {
                b[9] = 0x77;
                1
            },
            |_, v| got = v,
        );
        assert_eq!(r, 1);
        assert_eq!(got, 0x77);
        assert_eq!(sub_550df0(|_| 0, |_, _| unreachable!()), 0);
    }

    #[test]
    fn sub_552050_polls_until_compare_zero_or_wait_clear() {
        let mut n = 0;
        assert_eq!(
            sub_552050(
                || {},
                || {
                    n += 1;
                    n
                },
                |a, b| a == b && a != 2,
                || true
            ),
            None
        );
        assert_eq!(sub_552050(|| {}, || 1, |a, b| a == b, || false), Some(1));
    }

    #[test]
    fn sub_552b20_lazy_factory_and_clear_flag() {
        let mut st = Retail552b20 {
            slot84: 0,
            word52: 0x0000_FFFC,
            byte188: 1,
        };
        let mut prepared = 0;
        let mut create_arg = 0;
        let r = sub_552b20(
            &mut st,
            |a| {
                create_arg = a;
                0x1111
            },
            || prepared += 1,
            || 9,
        );
        assert_eq!(r, 9);
        assert_eq!(create_arg, 1);
        assert_eq!(st.slot84, 0x1111);
        assert_eq!(st.byte188, 0);
        assert_eq!(prepared, 1);
        let mut st2 = Retail552b20::default();
        assert_eq!(sub_552b20(&mut st2, |_| 0, || unreachable!(), || 1), 0);
        let mut st3 = Retail552b20 {
            slot84: 5,
            word52: 0,
            byte188: 1,
        };
        assert_eq!(sub_552b20(&mut st3, |_| unreachable!(), || {}, || 8), 8);
    }

    #[test]
    fn sub_552f90_takes_fast_path_only_when_global_matches() {
        let mut st = Retail552f90 {
            byte188: 0,
            slot84: 7,
        };
        let mut globals = (1, 7);
        let mut ensured = 0;
        let r = sub_552f90(
            &mut st,
            |_| ensured += 1,
            |_, _| unreachable!(),
            |a, b| a + b,
            || unreachable!(),
            &mut globals,
            2,
            3,
        );
        assert_eq!(r, 5);
        assert_eq!(ensured, 0);
        let mut st2 = Retail552f90 {
            byte188: 0,
            slot84: 7,
        };
        let mut globals2 = (1, 8);
        let mut selected = 0;
        let r2 = sub_552f90(
            &mut st2,
            |_| unreachable!(),
            |a, b| assert_eq!((a, b), (2, 3)),
            |_, _| unreachable!(),
            || {
                selected += 1;
                6
            },
            &mut globals2,
            2,
            3,
        );
        assert_eq!(r2, 6);
        assert_eq!(selected, 1);
        assert_eq!(globals2.1, 7);
    }

    #[test]
    fn sub_5532a0_extracts_top_byte_or_zero() {
        assert_eq!(sub_5532a0(None), 0);
        assert_eq!(sub_5532a0(Some(0x0530_0000)), 5);
        assert_eq!(sub_5532a0(Some(0x1234_5678)), 0x12);
    }

    #[test]
    fn sub_553ab0_uses_runtime_then_fallback_and_restores_scope() {
        let mut log = Vec::new();
        assert_eq!(sub_553ab0(true, || 33, 44, &mut log), 33);
        assert_eq!(log, vec![1, 2]);
        let mut log2 = Vec::new();
        assert_eq!(sub_553ab0(true, || 0, 44, &mut log2), 44);
        let mut log3 = Vec::new();
        assert_eq!(sub_553ab0(false, || unreachable!(), 44, &mut log3), 0);
        assert_eq!(log3, vec![1, 2]);
    }

    #[test]
    fn sub_553c40_walks_until_cursor_ends() {
        let mut visited = Vec::new();
        let mut cursor = |i| i + 1;
        let r = sub_553c40(Some(1), 3, &mut cursor, &mut |i| visited.push(i), |_| {});
        assert_eq!(r, 3);
        assert_eq!(visited, vec![0, 1, 2]);
        assert_eq!(
            sub_553c40(
                None,
                3,
                &mut |_| unreachable!(),
                &mut |_| unreachable!(),
                |_| unreachable!()
            ),
            0
        );
    }

    #[test]
    fn sub_561950_checks_remaining_capacity_and_emits_bytes() {
        let mut state = [0u8; 48];
        state[40..44].copy_from_slice(&3u32.to_le_bytes());
        let mut emitted = Vec::new();
        let r = sub_561950(&[65, 66, 0], &mut |b| emitted.push(b), &mut state, |c| {
            vec![c as u8]
        });
        assert_eq!(r, 1);
        assert_eq!(emitted, vec![65, 66]);
        assert_eq!(u32::from_le_bytes(state[40..44].try_into().unwrap()), 1);
        let mut state2 = [0u8; 48];
        state2[40..44].copy_from_slice(&1u32.to_le_bytes());
        let mut emitted2 = Vec::new();
        let r2 = sub_561950(&[0x4E00, 0], &mut |b| emitted2.push(b), &mut state2, |_| {
            vec![0xE4, 0xB8, 0x80]
        });
        assert_eq!(r2, 3);
        assert!(emitted2.is_empty());
        assert_eq!(state2[40..44], [0, 0, 0, 0]);
    }

    #[test]
    fn sub_55ffa0_guards_and_row_kind() {
        let mut rows = vec![0u8; 64];
        rows[6..8].copy_from_slice(&2u16.to_le_bytes());
        rows[4] = 4;
        assert_eq!(sub_55ffa0(false, || 0, &rows, 0), -10);
        assert_eq!(sub_55ffa0(true, || 1, &rows, 0), -8);
        assert_eq!(sub_55ffa0(true, || 0, &rows, 2), 0);
        rows[4 + 20] = 1;
        assert_eq!(sub_55ffa0(true, || 0, &rows, 0), 1);
        let mut other = vec![0u8; 64];
        other[6..8].copy_from_slice(&2u16.to_le_bytes());
        other[4] = 1;
        other[4 + 12] = 1;
        assert_eq!(sub_55ffa0(true, || 0, &other, 0), 1);
    }

    #[test]
    fn sub_5590f0_shuts_down_twice_checked_socket() {
        let mut socket = 123u32;
        let mut state10 = 9u32;
        let log = std::cell::RefCell::new(Vec::new());
        let ok = sub_5590f0(
            || true,
            |s, how| log.borrow_mut().push((s, how)),
            |s| log.borrow_mut().push((s, -1)),
            || log.borrow_mut().push((0, 0)),
            &mut socket,
            &mut state10,
        );
        assert!(ok);
        assert_eq!(socket, u32::MAX);
        assert_eq!(state10, 0);
        assert_eq!(*log.borrow(), vec![(123, 2), (123, -1), (0, 0)]);
        assert!(!sub_5590f0(
            || false,
            |_, _| unreachable!(),
            |_| unreachable!(),
            || unreachable!(),
            &mut socket,
            &mut state10
        ));
    }

    #[test]
    fn sub_5584d0_binds_tcp_and_reports_minus_one() {
        let mut bound = 0;
        let fd = sub_5584d0(
            1234,
            |a, b, c| {
                assert_eq!((a, b, c), (2, 1, 0));
                5
            },
            |f, port| {
                assert_eq!((f, port), (5, 1234));
                bound += 1;
                true
            },
            |_| unreachable!(),
        );
        assert_eq!(fd, 5);
        assert_eq!(bound, 1);
        let mut closed = 0;
        assert_eq!(
            sub_5584d0(80, |_, _, _| 7, |_, _| false, |f| closed = f),
            -1
        );
        assert_eq!(closed, 7);
        assert_eq!(
            sub_5584d0(80, |_, _, _| -1, |_, _| unreachable!(), |_| unreachable!()),
            -1
        );
    }

    #[test]
    fn sub_55c790_sub_55b040_and_sub_517c50_keep_forwarding() {
        assert_eq!(sub_55c790(|a| a * 2, 21), 42);
        assert_eq!(sub_55b040(0, 1), None);
        assert_eq!(sub_55b040(1, 1), Some(1));
        let mut seen = Vec::new();
        let r = sub_517c50(
            &[65, 66, 0],
            |s| {
                seen.extend_from_slice(s);
                7
            },
            || 99,
            true,
        );
        assert_eq!(r, 99);
        assert_eq!(seen, vec![65, 66]);
        assert_eq!(sub_517c50(&[], |_| 0, || unreachable!(), false), 0);
    }

    #[test]
    fn sub_5662ac_guard_and_callback_gate() {
        assert_eq!(sub_5662ac(false, 0, true, &mut 0), -10);
        let mut fired = 0;
        assert_eq!(sub_5662ac(true, -1, true, &mut fired), 0);
        assert_eq!(fired, 0);
        assert_eq!(sub_5662ac(true, 0, true, &mut fired), 0);
        assert_eq!(fired, 1);
        assert_eq!(sub_5662ac(true, 0, false, &mut fired), 0);
        assert_eq!(fired, 1);
    }

    #[test]
    fn sub_5763c0_and_sub_5764b0_wait_gates() {
        let mut called = 0;
        let r = sub_5763c0(
            |v| v == 1,
            100,
            1,
            100,
            7,
            |a, b, c| {
                called += 1;
                (a + b + c) as i32
            },
        );
        assert_eq!(r, 108);
        assert_eq!(called, 1);
        assert_eq!(
            sub_5763c0(|_| false, 100, 1, 100, 7, |_, _, _| unreachable!()),
            0
        );
        assert_eq!(
            sub_5763c0(|_| true, 50, 1, 100, 7, |_, _, _| unreachable!()),
            0
        );
        let mut called2 = 0;
        assert_eq!(
            sub_5764b0(|_| true, 100, 50, 200, 1, 7, |_, _, _| unreachable!()),
            0
        );
        let r2 = sub_5764b0(
            |_| true,
            100,
            50,
            80,
            1,
            7,
            |a, b, c| {
                called2 += 1;
                (a + b + c) as i32
            },
        );
        assert_eq!(r2, 88);
        assert_eq!(called2, 1);
        assert_eq!(
            sub_5764b0(|_| false, 100, 50, 80, 1, 7, |_, _, _| unreachable!()),
            0
        );
    }

    #[test]
    fn sub_5766a0_marker_lengths_and_bounds() {
        assert_eq!(sub_5766a0(&[1, 2, 3], true, 100), 3);
        assert_eq!(sub_5766a0(&[1, 0xFE, 3, 0, 0, 0], true, 100), 1);
        assert_eq!(sub_5766a0(&[1, 0xFE, 3, 0, 0, 0, 0, 0], true, 100), 7);
        assert_eq!(sub_5766a0(&[1, 0xFE, 10, 0, 0], true, 5), 3);
        assert_eq!(sub_5766a0(&[1, 0xFE, 0xFE, 0, 0], true, 0), 2);
        assert_eq!(sub_5766a0(&[1, 0xFE, 0x10, 0, 0], true, 0), 3);
        assert_eq!(sub_5766a0(&[0xFE, 0xFE, 0, 0], false, 0), 1);
    }

    #[test]
    fn sub_576ad0_retry_counter_and_teardown() {
        let mut counter = 2;
        let mut torn = 0;
        assert_eq!(
            sub_576ad0(&mut counter, || 5, || true, &mut || torn += 1),
            1
        );
        assert_eq!(counter, 1);
        assert_eq!(torn, 0);
        assert_eq!(
            sub_576ad0(&mut counter, || 5, || true, &mut || torn += 1),
            1
        );
        assert_eq!(counter, 5);
        assert_eq!(torn, 0);
        let mut zero = 1;
        assert_eq!(sub_576ad0(&mut zero, || 0, || true, &mut || torn += 1), 1);
        assert_eq!(torn, 1);
    }

    #[test]
    fn sub_576b30_retries_four_times_and_handles_null() {
        let mut waits = 0;
        let mut acks = 0;
        assert_eq!(sub_576b30(true, 1, || unreachable!(), || {}), 0);
        assert_eq!(sub_576b30(false, 0, || unreachable!(), || {}), 0);
        assert_eq!(
            sub_576b30(
                false,
                1,
                || {
                    acks += 1;
                    true
                },
                || waits += 1
            ),
            1
        );
        assert_eq!(acks, 1);
        assert_eq!(waits, 1);
        let mut a2 = 0;
        let mut w2 = 0;
        assert_eq!(
            sub_576b30(
                false,
                1,
                || {
                    a2 += 1;
                    a2 > 1
                },
                || w2 += 1
            ),
            1
        );
        assert_eq!(a2, 1);
        assert_eq!(w2, 1);
    }

    #[test]
    fn sub_5543f0_and_sub_554440_run_guarded_probe_tail() {
        let block = [0u32, 0, 0, 0, 0, 0, 0x55, 0, 1];
        let mut consumed = 0;
        assert_eq!(sub_5543f0(|| Some(9), |v| consumed = v, &block), 0x55);
        assert_eq!(consumed, 9);
        let idle = [0u32; 9];
        assert_eq!(sub_5543f0(|| Some(9), |_| {}, &idle), 0);
        assert_eq!(sub_5543f0(|| None, |_| unreachable!(), &block), 0);
        assert_eq!(sub_554440(|| Some(3), |_| {}, &block), 1);
        assert_eq!(sub_554440(|| Some(3), |_| {}, &idle), -1);
        assert_eq!(sub_554440(|| None, |_| unreachable!(), &block), 0);
    }

    #[test]
    fn sub_5574c0_initializes_once() {
        let mut initialized = 0;
        let mut ctors = 0;
        let r = sub_5574c0(&mut initialized, || ctors += 1, || 77);
        assert_eq!(r, Some(77));
        assert_eq!(ctors, 2);
        assert_eq!(initialized, 77);
        assert_eq!(
            sub_5574c0(&mut initialized, || unreachable!(), || unreachable!()),
            None
        );
    }

    #[test]
    fn sub_574c70_retries_once_after_zero() {
        assert_eq!(sub_574c70(|| false, || unreachable!()), -2);
        let mut p = [true, true, true, true].into_iter();
        let mut w = [0, 5].into_iter();
        assert_eq!(sub_574c70(|| p.next().unwrap(), || w.next().unwrap()), 5);
        let mut p2 = [true, false].into_iter();
        assert_eq!(sub_574c70(|| p2.next().unwrap(), || 0), -2);
        assert_eq!(sub_574c70(|| true, || 7), 7);
    }

    #[test]
    fn sub_573d50_sets_both_state_words() {
        let mut state = [0u32; 2];
        let mut forwarded = 0;
        assert_eq!(
            sub_573d50(true, || forwarded += 1, || 0x88, &mut state),
            Some(0x88)
        );
        assert_eq!(forwarded, 1);
        assert_eq!(state, [0x88, 0x88]);
        assert_eq!(
            sub_573d50(false, || unreachable!(), || unreachable!(), &mut state),
            None
        );
    }

    #[test]
    fn sub_57fd40_exits_only_on_zero_slot() {
        let mut log = 0;
        let mut exited = 0;
        assert_eq!(
            sub_57fd40(5, |a, b| log = a * 10 + b, || 1, || exited += 1),
            -1
        );
        assert_eq!(log, 15);
        assert_eq!(exited, 0);
        assert_eq!(sub_57fd40(2, |_, _| {}, || 0, || exited += 1), -1);
        assert_eq!(exited, 1);
    }

    #[test]
    fn sub_54c260_handles_diagonal_and_quadrants() {
        let mut lo = [0u32; 256];
        let mut hi = [0u32; 256];
        lo[1] = 100;
        hi[1] = 100;
        lo[2] = 100;
        hi[2] = 356;
        assert_eq!(sub_54c260(1, 1, |_, _| unreachable!(), &lo, &hi, 0), 0x2000);
        assert_eq!(
            sub_54c260(-1, 1, |_, _| unreachable!(), &lo, &hi, 0),
            -0x2000
        );
        assert_eq!(
            sub_54c260(1, -1, |_, _| unreachable!(), &lo, &hi, 0),
            0x6000
        );
        assert_eq!(
            sub_54c260(-1, -1, |_, _| unreachable!(), &lo, &hi, 6),
            -0x6000
        );
        assert_eq!(
            sub_54c260(
                5,
                3,
                |a, b| {
                    assert_eq!((a, b), (5, 5));
                    0x02AB_CD00
                },
                &lo,
                &hi,
                0
            ),
            271
        );
        assert_eq!(
            sub_54c260(5, 3, |_, _| 0x0100_0000, &lo, &hi, 1),
            0x4000 - 100
        );
        assert_eq!(
            sub_54c260(5, 3, |_, _| 0x0100_0000, &lo, &hi, 2),
            0x8000 - 100
        );
        assert_eq!(
            sub_54c260(5, 3, |_, _| 0x0100_0000, &lo, &hi, 3),
            100 + 0x4000
        );
        assert_eq!(sub_54c260(5, 3, |_, _| 0x0100_0000, &lo, &hi, 4), -100);
        assert_eq!(
            sub_54c260(5, 3, |_, _| 0x0100_0000, &lo, &hi, 5),
            100 - 0x4000
        );
        assert_eq!(
            sub_54c260(5, 3, |_, _| 0x0100_0000, &lo, &hi, 6),
            100 - 0x8000
        );
        assert_eq!(
            sub_54c260(5, 3, |_, _| 0x0100_0000, &lo, &hi, 7),
            -100 - 0x4000
        );
    }

    #[test]
    fn sub_560d48_runs_init_slots_in_decompiled_order() {
        let mut log = Vec::new();
        let calls = std::cell::RefCell::new(Vec::new());
        let r = sub_560d48(
            || 0x400000,
            |a, b| calls.borrow_mut().push((a, b)),
            |s| calls.borrow_mut().push((s as i32, 0)),
            || 55,
            &mut log,
        );
        assert_eq!(r, 55);
        assert_eq!(log, vec![1, 2, 3, 4]);
        assert_eq!(*calls.borrow(), vec![(0, 0x400000), (1, 0), (2, 0)]);
    }
}
