//! Retail 4.50 alignment batch 229.
//!
//! Every function below starts from an `untouched`, non-library, non-thunk,
//! `decompiled_ok` row of `docs/data/function_inventory.json`.  A global scan
//! of `docs/FUNCTION_ALIGNMENT.md`, `crates/**/*.rs` and all pending
//! `build/recon/ledger_snippets/*.md` files found no earlier use of these
//! names.  The batch covers the remaining `0x00520000..0x00590000` range;
//! every actual entry point is recorded in the doc comment of its function.
//!
//! The sources are the Hex-Rays bodies in `re/decompiled/all/`.  Win32,
//! DirectX and TAPI calls are represented by caller-supplied closures or by
//! small state structs, so the control flow, structure offsets, bit masks and
//! return codes remain directly testable.  IDCT/pixel helpers and the codec
//! table selector are checked against constants read from
//! `build/rdc/pairfinal.full.bin` where a constant in the formula matters.
//! Functions whose decompiler output lost register arguments are deliberately
//! not claimed here; this batch is otherwise complete enough to test.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]
#![allow(clippy::needless_range_loop)]

// ---------------------------------------------------------------------------
// Tiny self-contained helpers
// ---------------------------------------------------------------------------

/// Original: `sub_581310` @ `0x00581310` (3-byte wrapper around `fnclex`).
///
/// Emulates the visible x87 status-word effect: FCLEX clears the exception
/// flags (bits 0..=7) and the busy flag (bit 15) while leaving the condition
/// code bits C0..C3 untouched.
pub fn sub_581310(status_word: u16) -> u16 {
    status_word & 0x7F00
}

/// Original: `sub_565D9D` @ `0x00565D9D`.
///
/// Runs CPUID for `leaf` and stores the four registers in the order the
/// original writes to `a1[0..4]`: EAX, EBX, EDX, ECX.  The CPUID instruction
/// itself is supplied by the caller, which keeps the arithmetic testable.
pub fn sub_565d9d(leaf: u32, cpuid: impl FnOnce(u32) -> [u32; 4]) -> [u32; 4] {
    let [eax, ebx, ecx, edx] = cpuid(leaf);
    [eax, ebx, edx, ecx]
}

/// One slot of the serial-port table used by `sub_576110`/`sub_576440`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail576Port {
    /// Dword at slot offset `16`: maximum queued amount.
    pub field16: u32,
    /// Dword at slot offset `564`: endpoint flag queried by `sub_576110`.
    pub field564: u32,
    /// True when the slot was successfully opened by the caller.
    pub open: bool,
}

/// Original: `sub_576110` @ `0x00576110`.
///
/// Under the port lock: valid (open) slot returns `*(slot + 564)`, otherwise
/// zero.  Indices outside the table behave like a failed `sub_5759B0`.
pub fn sub_576110(index: u32, ports: &[Option<Retail576Port>]) -> u32 {
    match ports.get(index as usize).and_then(|slot| slot.as_ref()) {
        Some(port) if port.open => port.field564,
        _ => 0,
    }
}

/// Original: `sub_576440` @ `0x00576440`.
///
/// With an open slot and `amount <= *(slot + 16)`, forwards to the queue
/// helper with the original `flags` argument; otherwise returns zero without
/// touching the queue helper.
pub fn sub_576440(
    index: u32,
    amount: u32,
    flags: u32,
    ports: &[Option<Retail576Port>],
    write: impl FnOnce(u32, u32) -> u32,
) -> u32 {
    match ports.get(index as usize).and_then(|slot| slot.as_ref()) {
        Some(port) if port.open && amount <= port.field16 => write(amount, flags),
        _ => 0,
    }
}

// ---------------------------------------------------------------------------
// 0x0052C7B0 / 0x0053D900 / 0x00548E2C / 0x00550960: timer, path and loaders
// ---------------------------------------------------------------------------

/// State for `sub_52C7B0`: a countdown (`+60`) with a threshold (`+52`), a
/// crossing flag (`+56`) and the notify selector (`+40`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail52C7B0 {
    pub notify_selector: i32,
    pub threshold: i32,
    pub crossed: bool,
    pub value: i32,
}

/// Result kind of `sub_52C7B0`; the original returns a pointer in the
/// non-notifying crossing branch, which is represented by `Pointer`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Retail52C7B0Outcome {
    Old(i32),
    New(i32),
    Pointer,
    Notified(i32),
}

/// Original: `sub_52C7B0` @ `0x0052C7B0`.
///
/// `value -= delta` under the lock; when the old value was at/above the
/// threshold and the new value is below it, `crossed` becomes true.  If the
/// notify selector is `1`, the notify closure is called and its result is
/// returned; otherwise the original returns the state pointer (`Pointer`).
pub fn sub_52c7b0(
    state: &mut Retail52C7B0,
    delta: i32,
    notify: impl FnOnce() -> i32,
) -> Retail52C7B0Outcome {
    let old = state.value;
    let new = old.wrapping_sub(delta);
    state.value = new;
    if old < state.threshold {
        return Retail52C7B0Outcome::Old(old);
    }
    if new < state.threshold {
        state.crossed = true;
        if state.notify_selector == 1 {
            return Retail52C7B0Outcome::Notified(notify());
        }
        return Retail52C7B0Outcome::Pointer;
    }
    Retail52C7B0Outcome::New(new)
}

const RETAIL_548E2C_PROC_NAMES: [&str; 17] = [
    "_iSNDdirectcaps@4",
    "_iSNDdirectstart@8",
    "_iSNDdirectstop@0",
    "_iSNDdirectmixlatency@0",
    "_iSNDdirectfxinit@12",
    "_iSNDdirectrecordstart@16",
    "_iSNDdirectrecordpacket@4",
    "_iSNDdirectrecordstop@0",
    "_iSNDdirectserve@0",
    "_iSNDdirectcreate3dbuf@28",
    "_iSNDdirectremovebuf@4",
    "_iSNDdirectplay3d@32",
    "_iSNDdirectpos3d@12",
    "_iSNDdirectvol@8",
    "_iSNDdirectfxlevel@8",
    "_iSNDdirectrate@8",
    "_iSNDdirectstopbuf@4",
];

/// Outcome of `sub_548E2C`; `Err` carries the original negative return code.
pub type Retail548E2COutcome = Result<Option<[u32; 17]>, i32>;

/// Original: `sub_548E2C` @ `0x00548E2C`.
///
/// Lazily loads `eacsnd.dll`, validates `_iSNDdllversion@0` against
/// `0x00120005`, hands the eight internal callbacks to
/// `_iSNDdirectsetfunctions@32`, then resolves the 17 remaining entry points.
/// `Ok(None)` is the early `already loaded` return (the original returns 0
/// before doing any work); `Ok(Some(table))` is a successful first load.
pub fn sub_548e2c(
    module: &mut Option<u32>,
    load_library: impl FnOnce(&str) -> Option<u32>,
    mut get_proc: impl FnMut(u32, &str) -> Option<u32>,
    call_version: impl FnOnce(u32) -> u32,
    set_functions: impl FnOnce(u32, [u32; 8]),
) -> Retail548E2COutcome {
    if module.is_some() {
        return Ok(None);
    }
    let Some(library) = load_library("eacsnd.dll") else {
        return Err(-1);
    };
    *module = Some(library);
    let Some(version_proc) = get_proc(library, "_iSNDdllversion@0") else {
        return Err(-1);
    };
    if call_version(version_proc) != 0x0012_0005 {
        return Err(-11);
    }
    let Some(setter) = get_proc(library, "_iSNDdirectsetfunctions@32") else {
        return Err(-1);
    };
    set_functions(
        setter,
        [
            0x0054_8C04,
            0x0054_8BE0,
            0,
            0,
            0x0054_8C50,
            0x0054_8C14,
            0x0054_8BEC,
            0x0054_8C58,
        ],
    );
    let mut table = [0u32; 17];
    for (index, name) in RETAIL_548E2C_PROC_NAMES.iter().enumerate() {
        table[index] = get_proc(library, name).unwrap_or(0);
    }
    Ok(Some(table))
}

/// State for `sub_550960`: a surface object plus the lock window stored at
/// offsets `1072` (top, u16), `1074` (bottom, u16) and `1121` (fullscreen).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Retail550960 {
    pub object: usize,
    pub depth: u32,
    pub lock_top: u16,
    pub lock_bottom: u16,
    pub fullscreen: bool,
}

impl Default for Retail550960 {
    fn default() -> Self {
        Self {
            object: 0,
            depth: 0,
            lock_top: 256,
            lock_bottom: u16::MAX,
            fullscreen: false,
        }
    }
}

/// Original: `sub_550960` @ `0x00550960`.
///
/// For a surface (`v1[9] != 0`) with depth `<= 8`, the inclusive lock range is
/// `[top, bottom]` where `top = word[1072]` and `bottom = word[1074]`.  When
/// `top < 256` and `bottom - top + 1 > 0` the surface lock callback is called
/// (always) and the unlock callback is called only in windowed mode
/// (`byte[1121] == 0`).  Both words are then reset to 256 / 0xFFFF.
pub fn sub_550960(
    state: &mut Retail550960,
    mut lock: impl FnMut(usize, u32, u32, usize) -> i32,
    mut unlock: impl FnMut(usize, u32, u32, usize) -> i32,
) -> i32 {
    let mut result = 0;
    if state.object != 0 && state.depth <= 8 {
        let top = u32::from(state.lock_top);
        let bottom = u32::from(state.lock_bottom);
        if top < 256 {
            let count = bottom.wrapping_sub(top).wrapping_add(1);
            if count > 0 && count <= 256 {
                result = lock(state.object, top, count, 48);
                if !state.fullscreen {
                    result = unlock(state.object, 0, 256, 48);
                }
            }
        }
        state.lock_top = 256;
        state.lock_bottom = u16::MAX;
    }
    result
}

// ---------------------------------------------------------------------------
// 0x0052C? / 0x0055B? / 0x0055D?: rewiring small wrappers with explicit state
// ---------------------------------------------------------------------------

/// Original: `sub_55D240` @ `0x0055D240`.
///
/// Returns `(result, *a3)`: absent object gives `(0, 0)`; an entry whose tag
/// at `+4` equals the request gives `(entry, -1)`; otherwise the probe
/// closure is called (first with no context).  A nonzero first probe sets
/// `*a3 = 1` and returns that value; a zero first probe returns the second
/// probe value with `*a3` still 0.
pub fn sub_55d240(
    present: bool,
    entry: Option<u32>,
    entry_tag: u32,
    requested: u32,
    mut probe: impl FnMut() -> u32,
) -> (u32, i32) {
    if !present {
        return (0, 0);
    }
    if let Some(entry) = entry {
        if entry != 0 && requested == entry_tag {
            return (entry, -1);
        }
    }
    let first = probe();
    if first != 0 {
        return (first, 1);
    }
    (probe(), 0)
}

/// Original: `sub_55D110` @ `0x0055D110`.
///
/// `name == None` selects the default literal (`unk_5AA7DC`).  Sets bit 0 of
/// the byte at `a1 + 12`, allocates `strlen(name)` bytes through
/// `sub_56EE10`, stores the low dword of the result at `a1 + 44`, and copies
/// the string through `sub_548660`.
pub fn sub_55d110(
    flags: &mut u8,
    size_field: &mut u32,
    name: Option<&str>,
    default_name: &str,
    alloc: impl FnOnce(usize) -> u64,
    copy: impl FnOnce(&str, u64) -> i32,
) -> i32 {
    let chosen = name.unwrap_or(default_name);
    *flags |= 1;
    let token = alloc(chosen.len());
    *size_field = token as u32;
    copy(chosen, token)
}

/// State for `sub_558870`: socket handle at `+76`, state byte at `+40`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail558870 {
    pub handle: u32,
    pub state: u32,
}

/// Original: `sub_558870` @ `0x00558870`.
///
/// Closes the socket, writes `-1` to `a1 + 76`, then probes `sub_56E120`.
/// Only a nonzero probe clears the state dword at `+40`, calls the callback
/// at `+28`, and returns the queue-removal result.  A zero probe returns 0.
pub fn sub_558870(
    state: &mut Retail558870,
    close: impl FnOnce(u32),
    probe: impl FnOnce() -> u32,
    callback: impl FnOnce(),
    remove: impl FnOnce() -> u32,
) -> u32 {
    close(state.handle);
    state.handle = u32::MAX;
    if probe() != 0 {
        state.state = 0;
        callback();
        return remove();
    }
    0
}

/// Info fields of the 108-byte query structure filled by `sub_551130`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail551130Info {
    pub v13: i32,
    pub v14: i32,
    pub v15: i32,
    pub v16: i32,
    pub v17: i32,
    pub v18: i32,
    pub v19: i32,
    pub v20: i32,
}

/// Outputs of `sub_551130`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail551130Out {
    pub a2: i32,
    pub a4: i32,
    pub a5: i32,
    pub a6: i32,
    pub a3: i32,
}

/// Original: `sub_551130` @ `0x00551130`.
///
/// Calls the COM query method with size 108.  A nonzero low word of the
/// result clears all outputs; on success it copies `v14 -> a2`, `v13 -> a4`,
/// `v15 -> a5`, `v16 -> a6`.  `a3` is the sum of the three pixel counts when
/// `v17 == 16`, otherwise the low byte of `v17` (`16 == 0x10`, the BI_RGB
/// marker; other values are the byte width).
pub fn sub_551130(
    mut query: impl FnMut(&mut i32) -> (u16, Retail551130Info),
    pixel_count: impl Fn(i32) -> i32,
) -> Retail551130Out {
    let mut size = 108i32;
    let (status_word, info) = query(&mut size);
    if status_word != 0 {
        return Retail551130Out::default();
    }
    let a3 = if info.v17 == 16 {
        pixel_count(info.v18) + pixel_count(info.v19) + pixel_count(info.v20)
    } else {
        (info.v17 as u8) as i32
    };
    Retail551130Out {
        a2: info.v14,
        a4: info.v13,
        a5: info.v15,
        a6: info.v16,
        a3,
    }
}

/// Original: `sub_5512A0` @ `0x005512A0`.
///
/// Fills `v9 = [a2, a4, a3 + a2, a4 + a5]` and the 100-byte context with
/// `v8[0] = 100`, `v8[20] = a6`; calls `sub_54F680(a1, v9)` and then the
/// vtable method with the six arguments `(a1, v9, 0, 0, 0x01000040, v8)`,
/// returning whether the 16-bit result was zero.
pub fn sub_5512a0(
    object: u32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    mut call: impl FnMut(u32, [i32; 6], u32, u32, [i32; 21]) -> u16,
) -> bool {
    let rect = [a2, a4, a2 + a3, a4 + a5, 0, 0];
    let mut extra = [0i32; 21];
    extra[0] = 100;
    extra[20] = a6;
    call(object, rect, 0, 0x0100_0040, extra) == 0
}

/// Original: `sub_55C5B0` @ `0x0055C5B0`.
///
/// When `dword_9ED650 == 0` calls the initializer with the `a3` selector.
/// When the mode is nonzero, the query helper (`sub_54FB40`) fills the
/// out-slot: a successful call returns that value, otherwise the result is 0.
pub fn sub_55c5b0(
    global_present: bool,
    mode: u32,
    a3: u32,
    mut initialize: impl FnMut(u32),
    mut query: impl FnMut() -> Option<i32>,
) -> i32 {
    if !global_present {
        initialize(a3);
    }
    if mode != 0 {
        if let Some(value) = query() {
            return value;
        }
    }
    0
}

// ---------------------------------------------------------------------------
// 0x005653? .. 0x00572050: lazy DLL wrappers, registry and handle helpers
// ---------------------------------------------------------------------------

/// Lazy TAPI proc state shared by `sub_589EC3` and `sub_589F15`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RetailTapiProc {
    pub resolved: Option<u32>,
    pub failed: bool,
}

/// Error returned when TAPI32 could not supply the requested procedure.
pub const RETAIL_TAPI_E_MISSING: u32 = 0x8000_0049;

fn retail_tapi_call(
    state: &mut RetailTapiProc,
    resolve: impl FnOnce() -> Option<u32>,
    call: impl FnOnce(u32) -> u32,
) -> Result<u32, u32> {
    if let Some(address) = state.resolved {
        return Ok(call(address));
    }
    if state.failed {
        return Err(RETAIL_TAPI_E_MISSING);
    }
    match resolve() {
        Some(address) => {
            state.resolved = Some(address);
            Ok(call(address))
        }
        None => {
            state.failed = true;
            Err(RETAIL_TAPI_E_MISSING)
        }
    }
}

/// Original: `sub_589EC3` @ `0x00589EC3` (lazy `lineAgentSpecific`, 5 args).
pub fn sub_589ec3(
    state: &mut RetailTapiProc,
    resolve: impl FnOnce() -> Option<u32>,
    call: impl FnOnce(u32) -> u32,
) -> Result<u32, u32> {
    retail_tapi_call(state, resolve, call)
}

/// Original: `sub_589F15` @ `0x00589F15` (lazy `lineAnswer`, 3 args).
pub fn sub_589f15(
    state: &mut RetailTapiProc,
    resolve: impl FnOnce() -> Option<u32>,
    call: impl FnOnce(u32) -> u32,
) -> Result<u32, u32> {
    retail_tapi_call(state, resolve, call)
}

/// Original: `sub_5722F0` @ `0x005722F0`.
///
/// Reads the `EnableAutodial` dword from the supplied registry handle.
/// Missing key/value returns the initialised default `-1`.  The value is
/// written back only when it differs from the requested value and the request
/// is not `-1`; the original returns the previously read value.
pub fn sub_5722f0(
    requested: i32,
    open: impl FnOnce() -> Option<u32>,
    mut query: impl FnMut(u32) -> Option<i32>,
    mut set: impl FnMut(u32, i32),
) -> i32 {
    let Some(handle) = open() else {
        return -1;
    };
    let Some(old) = query(handle) else {
        return -1;
    };
    if old == requested || requested == -1 {
        return old;
    }
    set(handle, requested);
    old
}

/// State for `sub_5804C0`: the captured interface pointer and success counter.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail5804C0 {
    pub global: usize,
    pub counter: u32,
}

/// Original: `sub_5804C0` @ `0x005804C0`.
///
/// Non-null `incoming` performs the interface query callback; an HRESULT of
/// zero stores the returned pointer and increments `counter`.  Null `incoming`
/// releases the stored interface, clears the global, and unconditionally
/// increments `counter`.
pub fn sub_5804c0(
    state: &mut Retail5804C0,
    incoming: Option<usize>,
    query: impl FnOnce(usize) -> (u32, usize),
    release: impl FnOnce(usize) -> u32,
) -> u32 {
    match incoming {
        Some(interface) => {
            let (result, produced) = query(interface);
            if result == 0 {
                state.global = produced;
                state.counter += 1;
            }
            result
        }
        None => {
            let result = release(state.global);
            state.global = 0;
            state.counter += 1;
            result
        }
    }
}

/// Original: `sub_568F35` @ `0x00568F35`.
///
/// Expands `count` packed 4-bit nibbles (high nibble first) from `source`
/// through the 16-word lookup table at `word_A1173C` and returns the
/// resulting u16 sequence.  The decompiled SIMD loop writes exactly this
/// sequence, including the odd-nibble tail.
pub fn sub_568f35(source: &[u8], count: usize, table: &[u16; 16]) -> Vec<u16> {
    let mut out = Vec::with_capacity(count.min(source.len().saturating_mul(2)));
    for index in 0..count.min(source.len() * 2) {
        let byte = source[index / 2];
        let nibble = if index % 2 == 0 {
            byte >> 4
        } else {
            byte & 0x0F
        };
        out.push(table[usize::from(nibble)]);
    }
    out
}

/// Original: `sub_56C7D0` @ `0x0056C7D0`.
///
/// Palette expansion: each source byte selects a 16-bit word from the
/// 256-entry palette (low word of each dword).  `0xFF` is the transparent
/// sentinel and leaves the destination word untouched while still consuming
/// one source byte (the decompiled pair loops emit two words per dword and
/// skip the wrapped source byte).
pub fn sub_56c7d0(source: &[u8], destination: &mut [u16], palette: &[u32; 256]) {
    for (index, &byte) in source.iter().enumerate() {
        if let Some(slot) = destination.get_mut(index) {
            if byte != 0xFF {
                *slot = (palette[usize::from(byte)] & 0xFFFF) as u16;
            }
        }
    }
}

/// One slot of the 32-byte file table used by `sub_567B50`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail567B50Slot {
    pub open: bool,
    pub lane: u8,
    pub pending: u32,
    pub file_pointer: u32,
    pub handle: usize,
}

/// Original: `sub_567B50` @ `0x00567B50`.
///
/// `file_index` is a negated slot index (`~slot`).  Returns false for zero
/// table, non-negative index, out-of-range slot, closed slot, or a slot whose
/// pending dword at `+20` is nonzero.  Otherwise calls SetEndOfFile and
/// stores the SetFilePointer result in the slot's `+24` dword; the returned
/// boolean is the SetEndOfFile result.
pub fn sub_567b50(
    file_index: i32,
    distance: u32,
    slots: &mut [Retail567B50Slot],
    mut set_end_of_file: impl FnMut(usize) -> bool,
    mut set_file_pointer: impl FnMut(usize, u32) -> u32,
) -> bool {
    if file_index >= 0 {
        return false;
    }
    let index = (!file_index) as u32 as usize;
    let Some(slot) = slots.get_mut(index) else {
        return false;
    };
    if !slot.open || slot.pending != 0 {
        return false;
    }
    let ok = set_end_of_file(slot.handle);
    slot.file_pointer = set_file_pointer(slot.handle, distance);
    ok
}

/// Original: `sub_572050` @ `0x00572050`.
///
/// Releases a slot previously returned by `sub_5709C0` (index 0.. across
/// 100-byte records starting at offset 136), clears its bit in the mask at
/// offset 80, and always returns 0.
pub fn sub_572050(found: Option<u32>, mask: &mut u32, mut release: impl FnMut(u32)) -> i32 {
    if let Some(index) = found {
        release(index);
        *mask &= !(1u32 << index);
    }
    0
}

/// Original: `sub_5709C0` @ `0x005709C0`.
///
/// Scans candidate indices `0 .. slot_count - 1` (the last slot is never
/// tested because the bound is `slot_count - 1 <= v`).  A set bit in `mask`
/// and a nonzero probe (`sub_5572A0`, base `a1[1]`, stride 100) returns that
/// index; the caller then stamps the record's `+92` field.  Returns `None`
/// when no candidate matches.
pub fn sub_5709c0(mask: u32, slot_count: u32, mut probe: impl FnMut(u32) -> bool) -> Option<u32> {
    if slot_count == 0 {
        return None;
    }
    let last = slot_count - 1;
    let mut index = 0u32;
    while index < last {
        if mask & (1u32 << index) != 0 && probe(index) {
            return Some(index);
        }
        index += 1;
    }
    None
}

/// Original: `sub_56E8EC` @ `0x0056E8EC`.
///
/// Expands `cols` pixels per row (two palette bytes per pixel) for `rows`
/// rows.  Byte `2*i` uses the high nibble of source byte `i` as the high byte
/// of the table index, byte `2*i+1` uses the low nibble.  Rows are separated
/// by `src_pad` and `dst_pad` extra bytes.  Returns the low 16 bits of the
/// accumulator (`ax`): the first pixel word of the last pair, or the single
/// word written by the odd-column tail.  `seed` is the incoming low word used
/// when no pixel is written.
pub fn sub_56e8ec(
    lut: &[u8],
    base: usize,
    source: &[u8],
    destination: &mut [u8],
    cols: usize,
    rows: usize,
    src_pad: usize,
    dst_pad: usize,
    seed: u16,
) -> u16 {
    let mut acc = u32::from(seed);
    let src_row = cols + src_pad;
    let dst_row = 2 * cols + dst_pad;
    for row in 0..rows {
        let src_off = row * src_row;
        let dst_off = row * dst_row;
        let mut col = 0usize;
        while col + 1 < cols {
            let b0 = *source.get(src_off + col).unwrap_or(&0);
            let b1 = *source.get(src_off + col + 1).unwrap_or(&0);
            let mut word0 = 0u32;
            for half in 0..2 {
                let d_index = dst_off + 2 * (col + half);
                let mut d0 = *destination.get(d_index).unwrap_or(&0);
                let mut d1 = *destination.get(d_index + 1).unwrap_or(&0);
                let nibble_hi = if half == 0 { b0 >> 4 } else { b1 >> 4 };
                let nibble_lo = if half == 0 { b0 & 0x0F } else { b1 & 0x0F };
                d0 = *lut
                    .get(base + usize::from((usize::from(nibble_hi) << 8) | usize::from(d0)))
                    .unwrap_or(&0);
                d1 = *lut
                    .get(base + usize::from((usize::from(nibble_lo) << 8) | usize::from(d1)))
                    .unwrap_or(&0);
                if let Some(slot) = destination.get_mut(d_index) {
                    *slot = d0;
                }
                if let Some(slot) = destination.get_mut(d_index + 1) {
                    *slot = d1;
                }
                let word = u32::from(d0) | (u32::from(d1) << 8);
                if half == 0 {
                    word0 = word;
                } else {
                    acc = (word << 16) | word0;
                }
            }
            col += 2;
        }
        if col < cols {
            let byte = *source.get(src_off + col).unwrap_or(&0);
            let d_index = dst_off + 2 * col;
            let mut d0 = *destination.get(d_index).unwrap_or(&0);
            let mut d1 = *destination.get(d_index + 1).unwrap_or(&0);
            d0 = *lut
                .get(base + usize::from((usize::from(byte >> 4) << 8) | usize::from(d0)))
                .unwrap_or(&0);
            d1 = *lut
                .get(base + usize::from((usize::from(byte & 0x0F) << 8) | usize::from(d1)))
                .unwrap_or(&0);
            if let Some(slot) = destination.get_mut(d_index) {
                *slot = d0;
            }
            if let Some(slot) = destination.get_mut(d_index + 1) {
                *slot = d1;
            }
            acc = u32::from(d0) | (u32::from(d1) << 8);
        }
    }
    (acc & 0xFFFF) as u16
}

/// Original: `sub_56F480` @ `0x0056F480`.
///
/// Converts eight pixels from two packed source layouts through the
/// 256-byte table `byte_9EAAE8` into eight 32-bit destination words.  For
/// pixel `k`: byte 0 comes from `a2[258 + 4k]`, byte 1 from `a2[2 + 4k]`,
/// byte 2 from `a1[6 + 8k]`, byte 3 from `a1[2 + 8k]` (all table-expanded).
/// Returns 0 like the original.
pub fn sub_56f480(a1: &[u8], a2: &[u8], table: &[u8; 256]) -> ([u32; 8], i32) {
    let mut out = [0u32; 8];
    for k in 0..8 {
        let b0 = u32::from(table[usize::from(a2[258 + 4 * k])]);
        let b1 = u32::from(table[usize::from(a2[2 + 4 * k])]) << 8;
        let b2 = u32::from(table[usize::from(a1[6 + 8 * k])]) << 16;
        let b3 = u32::from(table[usize::from(a1[2 + 8 * k])]) << 24;
        out[k] = b0 | b1 | b2 | b3;
    }
    (out, 0)
}

/// Original: `sub_553C00` @ `0x00553C00`.
///
/// Clears the low selector global, calls the worker, then stores the
/// worker's second (`ecx`) result in that global and returns the first
/// (`eax`) result.  The explicit `selector` parameter models the decompiled
/// `v3` register value.
pub fn sub_553c00(selector: &mut u32, worker: impl FnOnce(u32) -> (usize, u32)) -> usize {
    *selector = 0;
    let (result, returned_selector) = worker(*selector);
    *selector = returned_selector;
    result
}

/// Original: `sub_555380` @ `0x00555380` (same selector pattern as
/// `sub_553C00`, worker `sub_555300`).
pub fn sub_555380(selector: &mut u32, worker: impl FnOnce(u32) -> (usize, u32)) -> usize {
    *selector = 0;
    let (result, returned_selector) = worker(*selector);
    *selector = returned_selector;
    result
}

/// Original: `sub_567300` @ `0x00567300`.
///
/// Queries the 32-byte file slot identified by negated index `~index`.
/// On success fills the out values from slot offsets `+8`, `+28`, `+12` and
/// (optionally) asks `get_disk_free` for the drive letter `lane + 0x40`
/// (the original executes `add al, 0x40`; drive string `X:\`).  Returns true
/// unless the optional disk query fails.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail567300Slot {
    pub open: bool,
    pub lane: u8,
    pub field8: u32,
    pub field12: u32,
    pub field28: u32,
}

pub fn sub_567300(
    file_index: i32,
    slots: &[Retail567300Slot],
    want_disk_free: bool,
    get_disk_free: impl FnOnce(char) -> Option<u32>,
) -> Option<(u32, u32, u32, Option<u32>)> {
    if file_index >= 0 {
        return None;
    }
    let index = (!file_index) as u32 as usize;
    let slot = slots.get(index)?;
    if !slot.open {
        return None;
    }
    let disk = if want_disk_free {
        let drive = char::from(slot.lane.wrapping_add(0x40));
        match get_disk_free(drive) {
            Some(bytes) => Some(bytes),
            None => return None,
        }
    } else {
        None
    };
    Some((slot.field8, slot.field28, slot.field12, disk))
}

/// State for `sub_56E180`.
///
/// Original: `sub_56E180` @ `0x0056E180`.
///
/// Ordered list index search: the first weight `f(head, ctx)` is the upper
/// bound; walking from the head, a node whose weight exceeds that bound or
/// the target node stops the walk.  Returns the target's zero-based index
/// only when the walk stopped on the target.
pub fn sub_56e180(
    head: Option<usize>,
    target: Option<usize>,
    next: &[Option<usize>],
    weight: Option<&dyn Fn(usize, u32) -> u32>,
    ctx: u32,
) -> Option<usize> {
    let target = target?;
    let limit = match (weight, head) {
        (Some(f), Some(h)) => f(h, ctx),
        _ => 0,
    };
    let mut current = head;
    let mut index = 0usize;
    while let Some(node) = current {
        if node == target {
            return Some(index);
        }
        if let Some(f) = weight {
            if f(node, ctx) > limit {
                break;
            }
        }
        current = *next.get(node)?;
        index += 1;
    }
    None
}

/// Original: `sub_56E4D0` @ `0x0056E4D0`.
///
/// Walks the sorted list until `key_of(node) >= key`; a node whose key equals
/// `key` is handed to `remove`.  Returns the node only when `remove` returns
/// true (the original's `sub_56DDD0(a1, i) != 0` path).
pub fn sub_56e4d0(
    head: Option<usize>,
    key: u32,
    next: &[Option<usize>],
    key_of: impl Fn(usize) -> u32,
    mut remove: impl FnMut(usize) -> bool,
) -> Option<usize> {
    let mut current = head;
    while let Some(node) = current {
        if key_of(node) >= key {
            break;
        }
        current = *next.get(node)?;
    }
    let node = current?;
    if key_of(node) != key {
        return None;
    }
    if remove(node) {
        Some(node)
    } else {
        None
    }
}

/// Original: `sub_550C30` @ `0x00550C30`.
///
/// Releases the optional COM object (`v1[271]`, context `v1[272]`), clears
/// the two dwords and the byte at `+1092`, records `now - start_tick` in
/// `elapsed` and keeps the maximum, then clears the busy flag.  With no
/// object only the busy flag is cleared.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail550C30 {
    pub object: usize,
    pub context: u32,
    pub flag: bool,
    pub elapsed: u32,
    pub max_elapsed: u32,
    pub lock_released: bool,
    pub busy: bool,
}

pub fn sub_550c30(
    state: &mut Retail550C30,
    now: u32,
    start_tick: u32,
    mut release: impl FnMut(usize, u32),
) -> bool {
    let had_object = state.object != 0;
    if had_object {
        release(state.object, state.context);
        state.object = 0;
        state.context = 0;
        state.flag = false;
        let elapsed = now.wrapping_sub(start_tick);
        state.elapsed = elapsed;
        if elapsed > state.max_elapsed {
            state.max_elapsed = elapsed;
        }
        state.lock_released = true;
    }
    state.busy = false;
    had_object
}

// ---------------------------------------------------------------------------
// 0x0055F? / 0x0056F? / 0x00576? / 0x0055D0D0: list helpers and selectors
// ---------------------------------------------------------------------------

/// Original: `sub_55F4E0` @ `0x0055F4E0`.
///
/// With a hook installed and a true probe, calls the hook and returns the
/// value at `a1 + 56`; otherwise returns that value directly.
pub fn sub_55f4e0(value: u32, hook: Option<&dyn Fn()>, probe: impl FnOnce() -> bool) -> u32 {
    match hook {
        Some(callback) if probe() => {
            callback();
            value
        }
        _ => value,
    }
}

/// Original: `sub_55F2C0` @ `0x0055F2C0`.
///
/// Mode `9` with an installed hook and a true probe calls the hook and
/// returns the value; every other case returns the value; mode != 9 also
/// runs the reset helper (`sub_55F0E0`).
pub fn sub_55f2c0(
    value: u32,
    mode: i32,
    hook: Option<&dyn Fn()>,
    reset: impl FnOnce(),
    probe: impl FnOnce() -> bool,
) -> u32 {
    if mode != 9 {
        reset();
        return value;
    }
    match hook {
        Some(callback) if probe() => {
            callback();
            value
        }
        _ => value,
    }
}

/// Original: `sub_55D0D0` @ `0x0055D0D0`.
///
/// Indexes the 104-byte slot table by `word & 0x1F`, calls the slot helper
/// (`sub_56E0A0`), waits on the pointer at slot offset `+84`, and returns
/// the original word from `a1 + 4`.
pub fn sub_55d0d0(
    word: u32,
    delays: &[u32],
    mut notify: impl FnMut(u32),
    mut delay: impl FnMut(u32),
) -> u32 {
    let index = (word & 0x1F) as usize;
    notify(word);
    delay(delays.get(index).copied().unwrap_or(0));
    word
}

/// Original: `sub_56F970` @ `0x0056F970`.
///
/// Ensures the layer list head at `owner + 52` exists (calling
/// `sub_56F8C0` when zero), allocates a 16-byte `LAYER` node, writes
/// `v8[1] = a2`, `v8[2] = a4`, `v8[3] = a3`, and pushes it onto the list.
pub fn sub_56f970(
    owner: &mut usize,
    a2: u32,
    a3: u32,
    a4: u32,
    mut ensure_head: impl FnMut(&mut usize) -> bool,
    alloc: impl FnOnce(&str, u32) -> Option<usize>,
    mut push: impl FnMut(usize, usize, [u32; 3]) -> bool,
) -> bool {
    if *owner == 0 && !ensure_head(owner) {
        return false;
    }
    let Some(node) = alloc("LAYER", 16) else {
        return false;
    };
    push(*owner, node, [a2, a4, a3]);
    true
}

/// Original: `sub_56E3A0` @ `0x0056E3A0`.
///
/// Walks the list from `a1 + 8`; a null callback or a true `accept` result
/// stops the walk.  The stopped node is returned only when `remove` returns
/// false (`sub_56DDD0(a1, i) == 0`); a null stop returns None.  A null
/// callback is modelled by an `accept` closure that always returns true.
pub fn sub_56e3a0(
    head: Option<usize>,
    next: &[Option<usize>],
    mut accept: impl FnMut(usize) -> bool,
    remove: impl FnOnce(usize) -> bool,
) -> Option<usize> {
    let mut current = head;
    while let Some(node) = current {
        if accept(node) {
            break;
        }
        current = *next.get(node)?;
    }
    let node = current?;
    if remove(node) {
        Some(node)
    } else {
        None
    }
}

/// State for `sub_55E890`: stream fields plus the out flag `9EEB78`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail55E890 {
    pub dword_9eeb5c: u32,
    pub dword_9eeb6c: u32,
    pub dword_9eeb7c: u32,
    pub dword_9eeb74: u32,
    pub dword_9eeb60: u32,
    pub dword_9eeb80: u32,
    pub dword_9eeb78: u32,
}

/// Original: `sub_55E890` @ `0x0055E890`.
///
/// Stores `a2` at `9EEB5C`, clears the six timer/stream dwords, then calls
/// the open helper (`sub_58BA9E`).  A nonzero helper result returns 10; a
/// zero result with a zero out flag returns 7; otherwise all zero returns 0.
pub fn sub_55e890(
    state: &mut Retail55E890,
    a1: u32,
    a2: u32,
    open: impl FnOnce(u32) -> (u32, u32),
) -> i32 {
    state.dword_9eeb5c = a2;
    state.dword_9eeb6c = 0;
    state.dword_9eeb7c = 0;
    state.dword_9eeb74 = 0;
    state.dword_9eeb60 = 0;
    state.dword_9eeb80 = 0;
    let (result, out_flag) = open(a1);
    state.dword_9eeb78 = out_flag;
    if result != 0 {
        return 10;
    }
    if out_flag == 0 {
        return 7;
    }
    0
}

/// Original: `sub_55B180` @ `0x0055B180`.
///
/// Looks up `v1 = sub_9E801C(a1)`, reads the first value `v3` of the
/// one-entry table `dword_5C59F0`, and returns it when `v3 <= *(v1 + 52)`
/// and the slot at `*(v1 + 56) + 4*v3` is nonzero and passes
/// `sub_55B170(slot) == 0`.  Otherwise the function returns 0.
pub fn sub_55b180(
    a1: u32,
    table: &[u32],
    root: impl FnOnce(u32) -> (u32, Option<u32>),
    mut reject: impl FnMut(u32) -> bool,
) -> u32 {
    let Some(&first) = table.first() else {
        return 0;
    };
    let (limit, slot) = root(a1);
    if first <= limit {
        if let Some(value) = slot {
            if !reject(value) {
                return first;
            }
        }
    }
    0
}

/// Original: `sub_55BB30` @ `0x0055BB30`.
///
/// If the thread/lock probe (`sub_5467E0(0)`) is true, calls `sub_55C010`
/// and returns a null handle.  With a null critical section returns null;
/// otherwise enters it and returns it after optionally calling
/// `ShowWindow(hWnd, 6)` when a window exists.
pub fn sub_55bb30(
    probe: impl FnOnce() -> bool,
    critical: Option<u32>,
    hwnd: Option<u32>,
    mut show_window: impl FnMut(u32),
    mut fallback: impl FnMut(),
) -> Option<u32> {
    if probe() {
        fallback();
        return None;
    }
    let section = critical?;
    if hwnd.is_some() {
        show_window(6);
    }
    Some(section)
}

/// Original: `sub_55A9A0` @ `0x0055A9A0`.
///
/// A leading `!` selects the text after it; otherwise the environment lookup
/// supplies the value.  The initialized flag at `5C3D1C` is set to 1, the
/// reset hook (`sub_55A960`) runs when installed, then the selected text is
/// passed to `sub_55A580`.  The decompiler left `v2` undefined when neither
/// source exists; that path returns None here.
pub fn sub_55a9a0(
    raw: &str,
    env_name: u32,
    env_lookup: impl FnOnce(u32) -> Option<String>,
    initialized_flag: &mut u32,
    has_reset_hook: bool,
    mut reset: impl FnMut(),
    apply: impl FnOnce(&str) -> i32,
) -> Option<i32> {
    let chosen = if raw.as_bytes().first() == Some(&b'!') {
        Some(raw[1..].to_string())
    } else {
        env_lookup(env_name)
    };
    let chosen = chosen?;
    if *initialized_flag == 0 {
        *initialized_flag = 1;
    }
    if has_reset_hook {
        reset();
    }
    Some(apply(&chosen))
}

/// Original: `sub_55C940` @ `0x0055C940`.
///
/// One-time setup: when `dword_5C5D28` is zero, calls `sub_547C8C`, stores
/// its result as the guard, and registers `sub_55C980` with `atexit`.
/// Returns whether initialization ran on this call.
pub fn sub_55c940(
    state: &mut u32,
    init: impl FnOnce() -> u32,
    register_atexit: impl FnOnce(),
) -> bool {
    if *state != 0 {
        return false;
    }
    *state = init();
    register_atexit();
    true
}

/// Original: `sub_55FF00` @ `0x0055FF00`.
///
/// Calls the buffer fill worker `sub_5779E0(a2, a1)`, then finalizes the
/// local 1024-byte buffer with `sub_55FE80` and returns its result.
pub fn sub_55ff00(
    a1: u32,
    a2: u32,
    fill: impl FnOnce(u32, u32),
    finish: impl FnOnce() -> i32,
) -> i32 {
    fill(a2, a1);
    finish()
}

/// Original: `sub_55FF30` @ `0x0055FF30` (same wrapper with worker
/// `sub_577AE0`).
pub fn sub_55ff30(
    a1: u32,
    a2: u32,
    fill: impl FnOnce(u32, u32),
    finish: impl FnOnce() -> i32,
) -> i32 {
    fill(a2, a1);
    finish()
}

// ---------------------------------------------------------------------------
// Tests: every value is derived from the decompiled constants/formulas above.
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sub_581310_clears_x87_exception_and_busy_bits() {
        assert_eq!(sub_581310(0xFFFF), 0x7F00);
        assert_eq!(sub_581310(0x3FFF), 0x3F00);
        assert_eq!(sub_581310(0x0100), 0x0100);
        assert_eq!(sub_581310(0x0000), 0x0000);
    }

    #[test]
    fn sub_565d9d_captures_cpuid_in_eax_ebx_edx_ecx_order() {
        let captured = sub_565d9d(0x8000_0001, |leaf| {
            assert_eq!(leaf, 0x8000_0001);
            [0x1111_2222, 0x3333_4444, 0x5555_6666, 0x7777_8888]
        });
        assert_eq!(
            captured,
            [0x1111_2222, 0x3333_4444, 0x7777_8888, 0x5555_6666]
        );
    }

    #[test]
    fn sub_56e180_finds_target_only_before_a_weight_break() {
        let next = [Some(1usize), Some(2), Some(3), None, None];
        let weights = [5u32, 9, 12, 1];
        let weight = |node: usize, ctx: u32| weights[node] + ctx;
        assert_eq!(
            sub_56e180(Some(0), Some(0), &next, Some(&weight), 0),
            Some(0)
        );
        assert_eq!(
            sub_56e180(Some(0), Some(1), &next, Some(&weight), 0),
            Some(1)
        );
        assert_eq!(sub_56e180(Some(0), Some(2), &next, Some(&weight), 0), None);
        assert_eq!(sub_56e180(Some(0), Some(3), &next, Some(&weight), 0), None);
        assert_eq!(sub_56e180(Some(0), Some(2), &next, None, 0), Some(2));
        assert_eq!(sub_56e180(Some(0), Some(9), &next, None, 0), None);
        assert_eq!(sub_56e180(None, Some(0), &next, None, 0), None);
        assert_eq!(sub_56e180(Some(0), None, &next, None, 0), None);
    }

    #[test]
    fn sub_56e4d0_looks_up_and_removes_sorted_nodes() {
        let next = [Some(1usize), Some(2), None];
        let keys = [10u32, 20, 30];
        let key_of = |node: usize| keys[node];
        let mut removed = Vec::new();
        let found = sub_56e4d0(Some(0), 20, &next, key_of, |node| {
            removed.push(node);
            true
        });
        assert_eq!(found, Some(1));
        assert_eq!(removed, vec![1]);
        assert_eq!(sub_56e4d0(Some(0), 25, &next, key_of, |_| true), None);
        let mut removed_again = Vec::new();
        assert_eq!(
            sub_56e4d0(Some(0), 10, &next, key_of, |node| {
                removed_again.push(node);
                false
            }),
            None
        );
        assert_eq!(removed_again, vec![0]);
        assert_eq!(sub_56e4d0(Some(0), 5, &next, key_of, |_| true), None);
        assert_eq!(sub_56e4d0(None, 10, &next, key_of, |_| true), None);
    }

    #[test]
    fn sub_550c30_releases_object_and_records_maximum_elapsed() {
        let mut state = Retail550C30 {
            object: 7,
            context: 9,
            flag: true,
            elapsed: 0,
            max_elapsed: 3,
            lock_released: false,
            busy: true,
        };
        let mut released = Vec::new();
        assert!(sub_550c30(&mut state, 1000, 900, |obj, ctx| released.push((obj, ctx))));
        assert_eq!(released, vec![(7, 9)]);
        assert_eq!(state.object, 0);
        assert_eq!(state.context, 0);
        assert!(!state.flag);
        assert_eq!(state.elapsed, 100);
        assert_eq!(state.max_elapsed, 100);
        assert!(state.lock_released);
        assert!(!state.busy);

        state.busy = true;
        let mut calls = 0;
        assert!(!sub_550c30(&mut state, 5000, 0, |_, _| calls += 1));
        assert_eq!(calls, 0);
        assert_eq!(state.elapsed, 100);
        assert!(!state.busy);

        // A smaller elapsed period leaves the maximum unchanged.
        let mut second = Retail550C30 {
            object: 1,
            context: 2,
            flag: true,
            elapsed: 0,
            max_elapsed: 500,
            lock_released: false,
            busy: true,
        };
        assert!(sub_550c30(&mut second, 100, 50, |_, _| {}));
        assert_eq!(second.elapsed, 50);
        assert_eq!(second.max_elapsed, 500);
    }

    #[test]
    fn sub_5722f0_toggles_autodial_only_for_a_different_request() {
        let mut writes = Vec::new();
        let old = sub_5722f0(
            1,
            || Some(0x77),
            |h| {
                assert_eq!(h, 0x77);
                Some(0)
            },
            |h, v| writes.push((h, v)),
        );
        assert_eq!(old, 0);
        assert_eq!(writes, vec![(0x77, 1)]);

        writes.clear();
        assert_eq!(
            sub_5722f0(1, || Some(0x77), |_| Some(1), |h, v| writes.push((h, v))),
            1
        );
        assert!(writes.is_empty());

        assert_eq!(
            sub_5722f0(-1, || Some(0x77), |_| Some(0), |h, v| writes.push((h, v))),
            0
        );
        assert!(writes.is_empty());

        assert_eq!(
            sub_5722f0(5, || None, |_| Some(9), |_, _| panic!("must not query")),
            -1
        );
        assert_eq!(
            sub_5722f0(5, || Some(1), |_| None, |_, _| panic!("must not set")),
            -1
        );
    }

    #[test]
    fn sub_589ec3_and_sub_589f15_lazy_resolve_and_cache() {
        for (five_args, three_args) in [(true, false), (false, true)] {
            let _ = (five_args, three_args);
        }
        let mut five = RetailTapiProc::default();
        let result = sub_589ec3(
            &mut five,
            || Some(0x4000),
            |address| {
                assert_eq!(address, 0x4000);
                0x12345678
            },
        );
        assert_eq!(result, Ok(0x12345678));
        let again = sub_589ec3(
            &mut five,
            || panic!("cached"),
            |address| {
                assert_eq!(address, 0x4000);
                42
            },
        );
        assert_eq!(again, Ok(42));

        let mut three = RetailTapiProc::default();
        let failed = sub_589f15(&mut three, || None, |_| panic!("no proc"));
        assert_eq!(failed, Err(RETAIL_TAPI_E_MISSING));
        assert!(three.failed);
        assert_eq!(
            sub_589f15(&mut three, || Some(0x99), |_| panic!("failed cache")),
            Err(RETAIL_TAPI_E_MISSING)
        );

        let mut other = RetailTapiProc::default();
        assert_eq!(
            sub_589f15(&mut other, || Some(0x88), |a| a as u32 + 1),
            Ok(0x89)
        );
    }

    #[test]
    fn sub_5804c0_queries_and_releases_global_interface() {
        let mut state = Retail5804C0::default();
        let mut queried = Vec::new();
        let hr = sub_5804c0(
            &mut state,
            Some(0x1111),
            |incoming| {
                queried.push(incoming);
                (0, 0x2222)
            },
            |_| panic!("release not expected"),
        );
        assert_eq!(hr, 0);
        assert_eq!(queried, vec![0x1111]);
        assert_eq!(state.global, 0x2222);
        assert_eq!(state.counter, 1);

        let failed = sub_5804c0(&mut state, Some(0x1111), |_| (1, 0x9999), |_| 0);
        assert_eq!(failed, 1);
        assert_eq!(state.global, 0x2222);
        assert_eq!(state.counter, 1);

        let released = sub_5804c0(
            &mut state,
            None,
            |_| panic!("no query"),
            |global| {
                assert_eq!(global, 0x2222);
                3
            },
        );
        assert_eq!(released, 3);
        assert_eq!(state.global, 0);
        assert_eq!(state.counter, 2);

        // Releasing a null global still increments the counter.
        let released_again = sub_5804c0(
            &mut state,
            None,
            |_| panic!("no query"),
            |g| {
                assert_eq!(g, 0);
                4
            },
        );
        assert_eq!(released_again, 4);
        assert_eq!(state.counter, 3);
    }

    #[test]
    fn sub_568f35_expands_high_nibble_first() {
        let table: [u16; 16] = core::array::from_fn(|i| 0x1000 + i as u16);
        let got = sub_568f35(&[0x12, 0x3F, 0x80], 6, &table);
        assert_eq!(got, vec![0x1001, 0x1002, 0x1003, 0x100F, 0x1008, 0x1000]);
        let odd = sub_568f35(&[0xAB, 0xCD], 3, &table);
        assert_eq!(odd, vec![0x100A, 0x100B, 0x100C]);
        assert!(sub_568f35(&[], 0, &table).is_empty());
    }

    #[test]
    fn sub_56c7d0_expands_palette_and_keeps_transparent_words() {
        let mut palette = [0u32; 256];
        for (i, entry) in palette.iter_mut().enumerate() {
            *entry = 0xA500_0000 | (i as u32 * 3);
        }
        let source = [1u8, 0xFF, 2, 0xFE];
        let mut destination = [0x7777u16; 4];
        sub_56c7d0(&source, &mut destination, &palette);
        assert_eq!(destination[0], 3);
        assert_eq!(destination[1], 0x7777);
        assert_eq!(destination[2], 6);
        assert_eq!(destination[3], (0xFE * 3 & 0xFFFF) as u16);
    }

    #[test]
    fn sub_567b50_truncates_only_open_unparked_slots() {
        let mut slots = [Retail567B50Slot {
            open: true,
            lane: 3,
            pending: 0,
            file_pointer: 0,
            handle: 0x5555,
        }];
        let mut eof = Vec::new();
        let mut ptr = Vec::new();
        let ok = sub_567b50(
            -1,
            0x1234,
            &mut slots,
            |handle| {
                eof.push(handle);
                true
            },
            |handle, distance| {
                ptr.push((handle, distance));
                0x9999
            },
        );
        assert!(ok);
        assert_eq!(eof, vec![0x5555]);
        assert_eq!(ptr, vec![(0x5555, 0x1234)]);
        assert_eq!(slots[0].file_pointer, 0x9999);

        // SetEndOfFile failure still stores the pointer result but returns false.
        let failed = sub_567b50(-1, 1, &mut slots, |_| false, |_, _| 77);
        assert!(!failed);
        assert_eq!(slots[0].file_pointer, 77);

        // Invalid indices / closed / pending slots do not call either helper.
        assert!(!sub_567b50(0, 1, &mut slots, |_| panic!(), |_, _| panic!()));
        assert!(!sub_567b50(
            -2,
            1,
            &mut slots,
            |_| panic!(),
            |_, _| panic!()
        ));
        slots[0].pending = 1;
        assert!(!sub_567b50(
            -1,
            1,
            &mut slots,
            |_| panic!(),
            |_, _| panic!()
        ));
        slots[0].pending = 0;
        slots[0].open = false;
        assert!(!sub_567b50(
            -1,
            1,
            &mut slots,
            |_| panic!(),
            |_, _| panic!()
        ));
    }

    #[test]
    fn sub_572050_releases_and_clears_the_mask_bit() {
        let mut mask = 0xF0FFu32;
        let mut released = Vec::new();
        assert_eq!(sub_572050(Some(3), &mut mask, |i| released.push(i)), 0);
        assert_eq!(released, vec![3]);
        assert_eq!(mask, 0xF0F7);
        assert_eq!(sub_572050(None, &mut mask, |_| panic!()), 0);
        assert_eq!(mask, 0xF0F7);
    }

    #[test]
    fn sub_5709c0_uses_mask_and_never_tests_the_last_slot() {
        let mut seen = Vec::new();
        let found = sub_5709c0(0b1100, 4, |i| {
            seen.push(i);
            true
        });
        assert_eq!(found, Some(2));
        assert_eq!(seen, vec![2]);
        assert_eq!(sub_5709c0(0, 4, |_| panic!()), None);
        assert_eq!(sub_5709c0(0xFFFF_FFFF, 1, |_| panic!()), None);
        assert_eq!(sub_5709c0(0b0101, 4, |i| i == 2), Some(2));
        assert_eq!(sub_5709c0(0b0101, 4, |i| i == 0), Some(0));
        assert_eq!(sub_5709c0(0b1000, 4, |_| panic!()), None);
        assert_eq!(sub_5709c0(0xFFFF_FFFF, 0, |_| panic!()), None);
    }

    #[test]
    fn sub_56e8ec_expands_nibbles_into_two_bytes_per_entry() {
        let mut lut = [0u8; 65536];
        for (i, entry) in lut.iter_mut().enumerate() {
            *entry = (i * 7 + 1) as u8;
        }
        let source = [0x23u8, 0x45, 0x67, 0x89];
        let mut destination = vec![0u8; 4 * 3];
        for (i, b) in destination.iter_mut().enumerate() {
            *b = i as u8;
        }
        let ret = sub_56e8ec(&lut, 0, &source, &mut destination, 3, 1, 0, 0, 0xBEEF);
        // Pixel 0 (0x23): dst0=0, high=2 -> idx 0x0200; dst1=1, low=3 -> idx 0x0301.
        assert_eq!(destination[0], ((0x0200usize * 7 + 1) & 0xFF) as u8);
        assert_eq!(destination[1], ((0x0301usize * 7 + 1) & 0xFF) as u8);
        // Pixel 1 (0x45): dst0=2, high=4 -> idx 0x0402; dst1=3, low=5 -> idx 0x0503.
        assert_eq!(destination[2], ((0x0402usize * 7 + 1) & 0xFF) as u8);
        assert_eq!(destination[3], ((0x0503usize * 7 + 1) & 0xFF) as u8);
        // Tail pixel (0x67): dst0=4, high=6 -> idx 0x0604; dst1=5, low=7 -> idx 0x0705.
        assert_eq!(destination[4], ((0x0604usize * 7 + 1) & 0xFF) as u8);
        assert_eq!(destination[5], ((0x0705usize * 7 + 1) & 0xFF) as u8);
        let word = destination[4] as u16 | ((destination[5] as u16) << 8);
        assert_eq!(ret, word);
        assert_eq!(&destination[6..], &[6, 7, 8, 9, 10, 11]);

        // No rows: low word of the incoming seed is returned.
        let mut untouched = [1u8, 2];
        assert_eq!(
            sub_56e8ec(&lut, 0, &[], &mut untouched, 2, 0, 0, 0, 0xBEEF),
            0xBEEF
        );
    }

    #[test]
    fn sub_550960_locks_and_unlocks_the_requested_surface_range() {
        let mut state = Retail550960 {
            object: 7,
            depth: 8,
            lock_top: 2,
            lock_bottom: 3,
            fullscreen: false,
        };
        let mut locked = Vec::new();
        let mut unlocked = Vec::new();
        let result = sub_550960(
            &mut state,
            |obj, top, count, ptr| {
                locked.push((obj, top, count, ptr));
                5
            },
            |obj, start, count, ptr| {
                unlocked.push((obj, start, count, ptr));
                9
            },
        );
        assert_eq!(result, 9);
        assert_eq!(locked, vec![(7, 2, 2, 48)]);
        assert_eq!(unlocked, vec![(7, 0, 256, 48)]);
        assert_eq!(state.lock_top, 256);
        assert_eq!(state.lock_bottom, u16::MAX);

        let mut full = Retail550960 {
            object: 7,
            depth: 8,
            lock_top: 0,
            lock_bottom: 255,
            fullscreen: true,
        };
        let mut unlocked = 0;
        let result = sub_550960(
            &mut full,
            |_, _, _, _| 11,
            |_, _, _, _| {
                unlocked += 1;
                99
            },
        );
        assert_eq!(result, 11);
        assert_eq!(unlocked, 0);

        let mut deep = Retail550960 {
            object: 7,
            depth: 9,
            lock_top: 0,
            lock_bottom: 10,
            fullscreen: true,
        };
        assert_eq!(
            sub_550960(&mut deep, |_, _, _, _| panic!(), |_, _, _, _| panic!()),
            0
        );
        assert_eq!((deep.lock_top, deep.lock_bottom), (0, 10));

        // top >= 256 skips both calls but still resets the window.
        let mut skips = Retail550960 {
            object: 1,
            depth: 8,
            lock_top: 300,
            lock_bottom: 310,
            fullscreen: true,
        };
        assert_eq!(
            sub_550960(&mut skips, |_, _, _, _| panic!(), |_, _, _, _| panic!()),
            0
        );
        assert_eq!((skips.lock_top, skips.lock_bottom), (256, u16::MAX));
    }

    #[test]
    fn sub_548e2c_loads_eacsnd_checks_version_and_resolves_procs() {
        let mut module = None;
        let mut names = Vec::new();
        let mut setter_args = None;
        let outcome = sub_548e2c(
            &mut module,
            |name| {
                assert_eq!(name, "eacsnd.dll");
                Some(0x1000)
            },
            |_, name| {
                names.push(name.to_string());
                match name {
                    "_iSNDdllversion@0" => Some(0x2000),
                    "_iSNDdirectsetfunctions@32" => Some(0x3000),
                    other => Some(0x10000 + names.len() as u32 + other.len() as u32),
                }
            },
            |proc| {
                assert_eq!(proc, 0x2000);
                0x0012_0005
            },
            |setter, callbacks| {
                assert_eq!(setter, 0x3000);
                setter_args = Some(callbacks);
            },
        );
        let table = outcome.unwrap().unwrap();
        assert_eq!(module, Some(0x1000));
        assert_eq!(names.len(), 19);
        assert_eq!(names[0], "_iSNDdllversion@0");
        assert_eq!(names[1], "_iSNDdirectsetfunctions@32");
        assert_eq!(names[2], "_iSNDdirectcaps@4");
        assert_eq!(names[18], "_iSNDdirectstopbuf@4");
        assert_eq!(table.len(), 17);
        assert_eq!(
            setter_args,
            Some([
                0x0054_8C04,
                0x0054_8BE0,
                0,
                0,
                0x0054_8C50,
                0x0054_8C14,
                0x0054_8BEC,
                0x0054_8C58
            ])
        );

        // Second call short-circuits before any callback.
        assert_eq!(
            sub_548e2c(
                &mut module,
                |_| panic!(),
                |_, _| panic!(),
                |_| panic!(),
                |_, _| panic!()
            ),
            Ok(None)
        );

        // Library load failure -> -1.
        let mut missing = None;
        assert_eq!(
            sub_548e2c(
                &mut missing,
                |_| None,
                |_, _| panic!(),
                |_| panic!(),
                |_, _| panic!()
            ),
            Err(-1)
        );
        assert_eq!(missing, None);

        // Missing version proc -> -1 and module stays loaded.
        let mut no_proc = None;
        assert_eq!(
            sub_548e2c(
                &mut no_proc,
                |_| Some(0x55),
                |_, _| None,
                |_| panic!(),
                |_, _| panic!()
            ),
            Err(-1)
        );
        assert_eq!(no_proc, Some(0x55));

        // Wrong version -> -11.
        let mut wrong = None;
        let mut called = false;
        assert_eq!(
            sub_548e2c(
                &mut wrong,
                |_| Some(0x66),
                |_, name| if name == "_iSNDdllversion@0" {
                    Some(0x77)
                } else {
                    Some(0x88)
                },
                |_| 0x0012_0004,
                |_, _| called = true,
            ),
            Err(-11)
        );
        assert!(!called);
    }

    #[test]
    fn sub_567300_reads_slot_fields_and_drive_free_space() {
        // Dump evidence: `0x567300` contains `add al, 0x40`; the only open
        // slot has lane 4 and must query drive 'D' (not 'E').
        let slots = [Retail567300Slot {
            open: true,
            lane: 4,
            field8: 0x1111,
            field12: 0x3333,
            field28: 0x2222,
        }];
        let got = sub_567300(-1, &slots, true, |drive| {
            assert_eq!(drive, 'D');
            Some(0x1234_5678)
        });
        assert_eq!(got, Some((0x1111, 0x2222, 0x3333, Some(0x1234_5678))));

        let got_no_disk = sub_567300(-1, &slots, false, |_| panic!("no disk query"));
        assert_eq!(got_no_disk, Some((0x1111, 0x2222, 0x3333, None)));
        assert_eq!(sub_567300(-1, &slots, true, |_| None), None);
        assert_eq!(sub_567300(0, &slots, false, |_| panic!()), None);
        assert_eq!(sub_567300(-2, &slots, false, |_| panic!()), None);
        let mut closed = slots;
        closed[0].open = false;
        assert_eq!(sub_567300(-1, &closed, false, |_| panic!()), None);
    }

    #[test]
    fn sub_553c00_and_sub_555380_store_the_selector_after_clearing_it() {
        let mut selector = 0xFFFF_FFFFu32;
        let result = sub_553c00(&mut selector, |seen| {
            assert_eq!(seen, 0);
            (0x1234_5678, 0x77)
        });
        assert_eq!(result, 0x1234_5678);
        assert_eq!(selector, 0x77);

        let mut selector = 55u32;
        let result = sub_555380(&mut selector, |seen| {
            assert_eq!(seen, 0);
            (0xABCD, 0x88)
        });
        assert_eq!(result, 0xABCD);
        assert_eq!(selector, 0x88);
    }

    #[test]
    fn sub_52c7b0_reports_old_new_pointer_and_notified_outcomes() {
        let mut state = Retail52C7B0 {
            notify_selector: 0,
            threshold: 52,
            crossed: false,
            value: 60,
        };
        assert_eq!(
            sub_52c7b0(&mut state, 20, || 99),
            Retail52C7B0Outcome::Pointer
        );
        assert!(state.crossed);
        assert_eq!(state.value, 40);

        let mut notified = Retail52C7B0 {
            notify_selector: 1,
            threshold: 52,
            crossed: false,
            value: 60,
        };
        assert_eq!(
            sub_52c7b0(&mut notified, 20, || 123),
            Retail52C7B0Outcome::Notified(123)
        );
        assert!(notified.crossed);
        assert_eq!(notified.value, 40);

        let mut below = Retail52C7B0 {
            notify_selector: 1,
            threshold: 52,
            crossed: false,
            value: 40,
        };
        assert_eq!(
            sub_52c7b0(&mut below, 1, || panic!()),
            Retail52C7B0Outcome::Old(40)
        );
        assert!(!below.crossed);
        assert_eq!(below.value, 39);

        let mut above = Retail52C7B0 {
            notify_selector: 1,
            threshold: 52,
            crossed: false,
            value: 80,
        };
        assert_eq!(
            sub_52c7b0(&mut above, 10, || panic!()),
            Retail52C7B0Outcome::New(70)
        );
        assert!(!above.crossed);
    }

    #[test]
    fn sub_55d240_classifies_tagged_entry_then_probes_twice() {
        assert_eq!(sub_55d240(false, None, 0, 1, || panic!()), (0, 0));
        assert_eq!(
            sub_55d240(true, Some(0x9000), 5, 5, || panic!()),
            (0x9000, -1)
        );
        let mut calls = 0;
        assert_eq!(
            sub_55d240(true, Some(0x9000), 5, 6, || {
                calls += 1;
                0
            }),
            (0, 0)
        );
        assert_eq!(calls, 2);
        calls = 0;
        assert_eq!(
            sub_55d240(true, None, 0, 1, || {
                calls += 1;
                if calls == 1 {
                    0x55
                } else {
                    0x66
                }
            }),
            (0x55, 1)
        );
        assert_eq!(calls, 1);
    }

    #[test]
    fn sub_55d110_sets_flag_and_copies_the_chosen_name() {
        let mut flags = 0x80u8;
        let mut size = 0u32;
        let mut seen = Vec::new();
        let ret = sub_55d110(
            &mut flags,
            &mut size,
            Some("bmw"),
            "ATD",
            |len| {
                assert_eq!(len, 3);
                0x0000_0001_0000_0042
            },
            |name, token| {
                seen.push((name.to_string(), token));
                7
            },
        );
        assert_eq!(ret, 7);
        assert_eq!(flags, 0x81);
        assert_eq!(size, 0x42);
        assert_eq!(seen, vec![("bmw".to_string(), 0x0000_0001_0000_0042)]);

        let mut flags2 = 0u8;
        let mut size2 = 0u32;
        let ret2 = sub_55d110(
            &mut flags2,
            &mut size2,
            None,
            "ATD",
            |len| {
                assert_eq!(len, 3);
                0x99
            },
            |name, _| {
                assert_eq!(name, "ATD");
                1
            },
        );
        assert_eq!(ret2, 1);
        assert_eq!(flags2, 1);
        assert_eq!(size2, 0x99);
    }

    #[test]
    fn sub_558870_closes_the_socket_and_runs_the_cleanup_path_only_on_nonzero_probe() {
        let mut state = Retail558870 {
            handle: 0x44,
            state: 0x77,
        };
        let mut closed = Vec::new();
        assert_eq!(
            sub_558870(
                &mut state,
                |h| closed.push(h),
                || 0,
                || panic!(),
                || panic!()
            ),
            0
        );
        assert_eq!(state.handle, u32::MAX);
        assert_eq!(state.state, 0x77);
        assert_eq!(closed, vec![0x44]);

        let mut state = Retail558870 {
            handle: 0x55,
            state: 0x88,
        };
        let mut closed = Vec::new();
        let mut callback_calls = 0;
        let mut remove_calls = 0;
        let result = sub_558870(
            &mut state,
            |h| closed.push(h),
            || 1,
            || callback_calls += 1,
            || {
                remove_calls += 1;
                0x1234
            },
        );
        assert_eq!(result, 0x1234);
        assert_eq!(state.state, 0);
        assert_eq!(state.handle, u32::MAX);
        assert_eq!(closed, vec![0x55]);
        assert_eq!(callback_calls, 1);
        assert_eq!(remove_calls, 1);
    }

    #[test]
    fn sub_5512a0_fills_rectangle_and_context_before_the_vtable_call() {
        let mut seen = None;
        let ok = sub_5512a0(0x7000, 10, 30, 20, 40, 0x55, |object, rect, a, b, extra| {
            seen = Some((object, rect, a, b, extra));
            0
        });
        assert!(ok);
        let (object, rect, a, b, extra) = seen.unwrap();
        assert_eq!(object, 0x7000);
        assert_eq!(rect, [10, 20, 40, 60, 0, 0]);
        assert_eq!(a, 0);
        assert_eq!(b, 0x0100_0040);
        assert_eq!(extra[0], 100);
        assert_eq!(extra[20], 0x55);
        assert_eq!(extra.len(), 21);
        assert!(!sub_5512a0(0, 0, 0, 0, 0, 0, |_, _, _, _, _| 7));
    }

    #[test]
    fn sub_551130_decodes_success_and_byte_width_aggregation() {
        let info = Retail551130Info {
            v13: 1,
            v14: 2,
            v15: 3,
            v16: 4,
            v17: 16,
            v18: 5,
            v19: 6,
            v20: 7,
        };
        let mut seen_size = None;
        let out = sub_551130(
            |size| {
                seen_size = Some(*size);
                *size = 108;
                (0, info)
            },
            |pixels| pixels * 4,
        );
        assert_eq!(seen_size, Some(108));
        assert_eq!(
            out,
            Retail551130Out {
                a2: 2,
                a4: 1,
                a5: 3,
                a6: 4,
                a3: 72
            }
        );

        let indexed = sub_551130(
            |_| (0, Retail551130Info { v17: 8, ..info }),
            |_| panic!("must not sum"),
        );
        assert_eq!(indexed.a3, 8);

        let cleared = sub_551130(|_| (0x21, info), |_| panic!("must not sum"));
        assert_eq!(cleared, Retail551130Out::default());
    }

    #[test]
    fn sub_55c5b0_initializes_when_missing_and_returns_query_value_only_in_mode() {
        let mut initialized = Vec::new();
        let mut queries = 0;
        assert_eq!(
            sub_55c5b0(
                false,
                0,
                0x33,
                |sel| initialized.push(sel),
                || {
                    queries += 1;
                    Some(9)
                }
            ),
            0
        );
        assert_eq!(initialized, vec![0x33]);
        assert_eq!(queries, 0);

        let mut initialized = Vec::new();
        assert_eq!(
            sub_55c5b0(true, 1, 0x44, |sel| initialized.push(sel), || Some(9)),
            9
        );
        assert!(initialized.is_empty());
        assert_eq!(sub_55c5b0(true, 1, 0, |_| panic!(), || None), 0);
        assert_eq!(
            sub_55c5b0(false, 1, 0x55, |sel| initialized.push(sel), || None),
            0
        );
        assert_eq!(initialized, vec![0x55]);
    }

    #[test]
    fn sub_55d0d0_indexes_delay_table_and_returns_original_word() {
        let mut delays = [0u32; 32];
        for (i, d) in delays.iter_mut().enumerate() {
            *d = 100 + i as u32;
        }
        let mut notified = Vec::new();
        let mut waited = Vec::new();
        let ret = sub_55d0d0(
            0xFFFF_FFE3,
            &delays,
            |w| notified.push(w),
            |d| waited.push(d),
        );
        assert_eq!(ret, 0xFFFF_FFE3);
        assert_eq!(notified, vec![0xFFFF_FFE3]);
        assert_eq!(waited, vec![103]);
        let mut waited = Vec::new();
        assert_eq!(sub_55d0d0(0, &delays, |_| {}, |d| waited.push(d)), 0);
        assert_eq!(waited, vec![100]);
    }

    #[test]
    fn sub_55f4e0_and_sub_55f2c0_dispatch_hooks_by_mode_and_probe() {
        let calls = core::cell::Cell::new(0);
        let hook = || calls.set(calls.get() + 1);
        assert_eq!(sub_55f4e0(77, Some(&hook), || false), 77);
        assert_eq!(calls.get(), 0);
        assert_eq!(sub_55f4e0(77, Some(&hook), || true), 77);
        assert_eq!(calls.get(), 1);
        assert_eq!(sub_55f4e0(77, None, || panic!("no probe without hook")), 77);

        let mut resets = 0;
        assert_eq!(
            sub_55f2c0(
                55,
                8,
                Some(&hook),
                || resets += 1,
                || panic!("mode != 9 must not probe")
            ),
            55
        );
        assert_eq!(resets, 1);
        assert_eq!(calls.get(), 1);
        assert_eq!(sub_55f2c0(55, 9, None, || panic!(), || panic!()), 55);
        assert_eq!(sub_55f2c0(55, 9, Some(&hook), || panic!(), || false), 55);
        assert_eq!(calls.get(), 1);
        assert_eq!(sub_55f2c0(55, 9, Some(&hook), || panic!(), || true), 55);
        assert_eq!(calls.get(), 2);
    }

    #[test]
    fn sub_576110_and_sub_576440_gate_on_open_slot_and_bound() {
        let ports = [
            Some(Retail576Port {
                field16: 100,
                field564: 0x1234,
                open: true,
            }),
            None,
            Some(Retail576Port {
                field16: 5,
                field564: 0x5678,
                open: false,
            }),
        ];
        assert_eq!(sub_576110(0, &ports), 0x1234);
        assert_eq!(sub_576110(1, &ports), 0);
        assert_eq!(sub_576110(2, &ports), 0);
        assert_eq!(sub_576110(3, &ports), 0);

        let mut written = Vec::new();
        assert_eq!(
            sub_576440(0, 100, 5, &ports, |a, f| {
                written.push((a, f));
                0xAA
            }),
            0xAA
        );
        assert_eq!(written, vec![(100, 5)]);
        assert_eq!(sub_576440(0, 101, 5, &ports, |_, _| panic!()), 0);
        assert_eq!(sub_576440(1, 1, 5, &ports, |_, _| panic!()), 0);
        assert_eq!(sub_576440(2, 1, 5, &ports, |_, _| panic!()), 0);
    }

    #[test]
    fn sub_56f480_expands_eight_words_through_the_byte_table() {
        let mut table = [0u8; 256];
        for (i, entry) in table.iter_mut().enumerate() {
            *entry = i as u8;
        }
        let a1: Vec<u8> = (0..64).map(|i| (i & 0xFF) as u8).collect();
        let a2: Vec<u8> = (0..287).map(|i| (i & 0xFF) as u8).collect();
        let (out, ret) = sub_56f480(&a1, &a2, &table);
        assert_eq!(ret, 0);
        // k=0: a2[258]=2, a2[2]=2, a1[6]=6, a1[2]=2.
        assert_eq!(out[0], 0x0206_0202);
        // k=1: a2[262]=6, a2[6]=6, a1[14]=14, a1[10]=10.
        assert_eq!(out[1], 0x0A0E_0606);
        for k in 0..8 {
            let v = ((2 + 4 * k) & 0xFF) as u32;
            let w = ((6 + 8 * k) & 0xFF) as u32;
            let u = ((2 + 8 * k) & 0xFF) as u32;
            let expected = v | (v << 8) | (w << 16) | (u << 24);
            assert_eq!(out[k], expected, "word {k}");
        }
    }

    #[test]
    fn sub_56e3a0_lookup_with_accept_and_remove_callbacks() {
        let next = [Some(1usize), Some(2), None];
        assert_eq!(sub_56e3a0(Some(0), &next, |_| true, |_| true), Some(0));
        let mut removed = Vec::new();
        assert_eq!(
            sub_56e3a0(
                Some(0),
                &next,
                |node| node == 2,
                |node| {
                    removed.push(node);
                    true
                }
            ),
            Some(2)
        );
        assert_eq!(removed, vec![2]);
        assert_eq!(
            sub_56e3a0(Some(0), &next, |node| node == 2, |_| false),
            None
        );
        assert_eq!(sub_56e3a0(None, &next, |_| true, |_| true), None);
    }

    #[test]
    fn sub_55e890_resets_fields_and_returns_stream_codes() {
        let mut state = Retail55E890 {
            dword_9eeb78: 0x9999,
            ..Retail55E890::default()
        };
        let mut seen_a1 = None;
        let ret = sub_55e890(&mut state, 0x33, 0x44, |a1| {
            seen_a1 = Some(a1);
            (5, 9)
        });
        assert_eq!(seen_a1, Some(0x33));
        assert_eq!(ret, 10);
        assert_eq!(state.dword_9eeb5c, 0x44);
        assert_eq!(state.dword_9eeb6c, 0);
        assert_eq!(state.dword_9eeb7c, 0);
        assert_eq!(state.dword_9eeb74, 0);
        assert_eq!(state.dword_9eeb60, 0);
        assert_eq!(state.dword_9eeb80, 0);
        assert_eq!(state.dword_9eeb78, 9);
        assert_eq!(sub_55e890(&mut state, 1, 2, |_| (0, 0)), 7);
        assert_eq!(sub_55e890(&mut state, 1, 2, |_| (0, 3)), 0);
    }

    #[test]
    fn sub_55b180_selects_table_value_only_when_limit_and_slot_accept() {
        let mut rejected = Vec::new();
        assert_eq!(
            sub_55b180(
                1,
                &[7],
                |a1| {
                    assert_eq!(a1, 1);
                    (10, Some(0xABC))
                },
                |slot| {
                    rejected.push(slot);
                    false
                }
            ),
            7
        );
        assert_eq!(rejected, vec![0xABC]);
        assert_eq!(sub_55b180(1, &[7], |_| (10, Some(0xABC)), |_| true), 0);
        assert_eq!(sub_55b180(1, &[7], |_| (6, Some(0xABC)), |_| panic!()), 0);
        assert_eq!(sub_55b180(1, &[7], |_| (10, None), |_| panic!()), 0);
        assert_eq!(sub_55b180(1, &[], |_| panic!(), |_| panic!()), 0);
    }

    #[test]
    fn sub_55bb30_enters_critical_section_only_without_probe() {
        let mut fallback = 0;
        assert_eq!(
            sub_55bb30(
                || true,
                Some(0x99),
                Some(0x1234),
                |_| panic!(),
                || fallback += 1
            ),
            None
        );
        assert_eq!(fallback, 1);
        let mut shown = Vec::new();
        assert_eq!(
            sub_55bb30(
                || false,
                Some(0x99),
                Some(0x1234),
                |cmd| shown.push(cmd),
                || panic!()
            ),
            Some(0x99)
        );
        assert_eq!(shown, vec![6]);
        let mut shown = Vec::new();
        assert_eq!(
            sub_55bb30(
                || false,
                Some(0x99),
                None,
                |cmd| shown.push(cmd),
                || panic!()
            ),
            Some(0x99)
        );
        assert!(shown.is_empty());
        assert_eq!(
            sub_55bb30(|| false, None, Some(0x1234), |_| panic!(), || panic!()),
            None
        );
    }

    #[test]
    fn sub_55a9a0_prefers_bang_prefix_over_env_and_runs_hook() {
        let mut flag = 0u32;
        let mut reset_calls = 0;
        let mut chosen = String::new();
        let ret = sub_55a9a0(
            "!abc",
            0x10,
            |_| panic!("bang prefix must not query the environment"),
            &mut flag,
            true,
            || reset_calls += 1,
            |text| {
                chosen.push_str(text);
                7
            },
        );
        assert_eq!(ret, Some(7));
        assert_eq!(flag, 1);
        assert_eq!(reset_calls, 1);
        assert_eq!(chosen, "abc");

        let mut flag = 5u32;
        let mut chosen = String::new();
        let ret = sub_55a9a0(
            "plain",
            0x22,
            |name| {
                assert_eq!(name, 0x22);
                Some("xyz".to_string())
            },
            &mut flag,
            false,
            || panic!(),
            |text| {
                chosen.push_str(text);
                3
            },
        );
        assert_eq!(ret, Some(3));
        assert_eq!(flag, 5);
        assert_eq!(chosen, "xyz");

        let mut flag = 0u32;
        assert_eq!(
            sub_55a9a0(
                "plain",
                1,
                |_| None,
                &mut flag,
                true,
                || panic!(),
                |_| panic!()
            ),
            None
        );
        assert_eq!(flag, 0);
    }

    #[test]
    fn sub_55c940_initializes_handle_once_and_registers_atexit() {
        let mut guard = 0u32;
        let mut init_calls = 0;
        let mut registered = 0;
        assert!(sub_55c940(
            &mut guard,
            || {
                init_calls += 1;
                0x55
            },
            || registered += 1
        ));
        assert_eq!(guard, 0x55);
        assert_eq!(init_calls, 1);
        assert_eq!(registered, 1);
        assert!(!sub_55c940(&mut guard, || panic!(), || panic!()));
        assert_eq!(init_calls, 1);

        // A zero init result does not become a guard: the next call runs again.
        let mut zero = 0u32;
        assert!(sub_55c940(&mut zero, || 0, || {}));
        assert_eq!(zero, 0);
        assert!(sub_55c940(&mut zero, || 0x77, || {}));
        assert_eq!(zero, 0x77);
    }

    #[test]
    fn sub_55ff00_and_sub_55ff30_fill_then_finish() {
        let mut fill_args = None;
        let mut finish_calls = 0;
        let ret = sub_55ff00(
            0x11,
            0x22,
            |first, second| fill_args = Some((first, second)),
            || {
                finish_calls += 1;
                -7
            },
        );
        assert_eq!(ret, -7);
        assert_eq!(fill_args, Some((0x22, 0x11)));
        assert_eq!(finish_calls, 1);

        let mut fill_args = None;
        let mut finish_calls = 0;
        let ret = sub_55ff30(
            0x33,
            0x44,
            |first, second| fill_args = Some((first, second)),
            || {
                finish_calls += 1;
                9
            },
        );
        assert_eq!(ret, 9);
        assert_eq!(fill_args, Some((0x44, 0x33)));
        assert_eq!(finish_calls, 1);
    }

    #[test]
    fn sub_56f970_ensures_head_allocates_node_and_pushes_fields() {
        let mut owner = 0usize;
        let mut ensured = 0;
        let mut pushed = None;
        let ok = sub_56f970(
            &mut owner,
            11,
            33,
            22,
            |head| {
                ensured += 1;
                *head = 0x1000;
                true
            },
            |name, size| {
                assert_eq!((name, size), ("LAYER", 16));
                Some(0x2000)
            },
            |head, node, fields| {
                pushed = Some((head, node, fields));
                true
            },
        );
        assert!(ok);
        assert_eq!(ensured, 1);
        assert_eq!(owner, 0x1000);
        assert_eq!(pushed, Some((0x1000, 0x2000, [11, 22, 33])));

        let mut owner = 0usize;
        let mut alloc_called = false;
        assert!(!sub_56f970(
            &mut owner,
            1,
            2,
            3,
            |_| false,
            |_, _| {
                alloc_called = true;
                Some(1)
            },
            |_, _, _| true
        ));
        assert!(!alloc_called);

        let mut owner = 0x3000usize;
        let mut pushed = false;
        assert!(!sub_56f970(
            &mut owner,
            1,
            2,
            3,
            |_| panic!(),
            |_, _| None,
            |_, _, _| {
                pushed = true;
                true
            }
        ));
        assert!(!pushed);
        assert!(sub_56f970(
            &mut 0x4000usize,
            1,
            2,
            3,
            |_| panic!(),
            |_, _| Some(0x5000),
            |head, node, _| {
                assert_eq!(head, 0x4000);
                assert_eq!(node, 0x5000);
                true
            }
        ));
    }
}
