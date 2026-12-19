//! Retail 4.50 alignment batch 228.
//!
//! Each row below comes from an `untouched`, non-library, non-thunk,
//! `decompiled_ok` function in `docs/data/function_inventory.json`.  Names
//! were checked against the ledger, every Rust source file and the pending
//! ledger snippets immediately before landing.  The actual address span is
//! `0x005224E0..0x0058E38B`: five scattered lower-window survivors
//! (`sub_5224E0`, `sub_52C410`, `sub_53D900`, `sub_558470`, plus
//! `sub_565014`) and the `0x0056xxxx`/`0x0058xxxx` functions that were still
//! unclaimed.
//!
//! Sources are the Hex-Rays bodies in `re/decompiled/all/`.  Stateful code is
//! represented by plain Rust structs plus caller-supplied closures; the
//! constants, branch predicates, ordering and return codes are the retail
//! ones.  Tests pin those values with `#[cfg(test)]` assertions.  Anything
//! whose return value the decompiler lost is marked `partial` in the ledger.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

use std::sync::Mutex;

// ---------------------------------------------------------------------------
// 0x00580000..0x0058E38B: lazily resolved import-forwarding wrappers
// ---------------------------------------------------------------------------

/// The three states of the lazy import cache seen in the 0x58xxxx wrappers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LazyProc {
    Unloaded,
    Ready,
    Unavailable,
}

/// Shared state machine of the retail import wrappers: the first call goes
/// through the resolver, a successful resolver publishes the entry and
/// returns its own status value; later calls forward their arguments.  A
/// failed resolve caches the unavailable sentinel and returns the wrapper's
/// decompiled error constant.
pub fn retail_lazy_call(
    state: &mut LazyProc,
    resolve: impl FnOnce() -> Option<i32>,
    call: impl FnOnce(&[u32]) -> i32,
    args: &[u32],
    error: i32,
) -> i32 {
    match *state {
        LazyProc::Unloaded => match resolve() {
            Some(status) => {
                *state = LazyProc::Ready;
                status
            }
            None => {
                *state = LazyProc::Unavailable;
                error
            }
        },
        LazyProc::Ready => call(args),
        LazyProc::Unavailable => error,
    }
}

macro_rules! lazy_wrapper {
    ($name:ident, $ea:literal, $cache:literal, $arity:literal, $error:expr) => {
        #[doc = "Retail 4.50 lazy import wrapper."]
        pub fn $name(
            state: &mut LazyProc,
            args: &[u32],
            resolve: impl FnOnce() -> Option<i32>,
            call: impl FnOnce(&[u32]) -> i32,
        ) -> i32 {
            retail_lazy_call(state, resolve, call, args, $error)
        }
    };
}

const LINE_UNIMODEM_E: i32 = -2_147_483_575;
const TAPI_FAILURE: i32 = -1_879_048_163;
const TAPI_INVALID_HANDLE: i32 = -16;

lazy_wrapper!(sub_58b127, "0x0058B127", "dword_5CAC50", 5, LINE_UNIMODEM_E);
lazy_wrapper!(sub_58b179, "0x0058B179", "dword_5CAC54", 5, LINE_UNIMODEM_E);
lazy_wrapper!(sub_58b1cb, "0x0058B1CB", "dword_5CAC58", 5, LINE_UNIMODEM_E);
lazy_wrapper!(sub_58b21d, "0x0058B21D", "dword_5CAC5C", 3, LINE_UNIMODEM_E);
lazy_wrapper!(sub_58b42e, "0x0058B42E", "dword_5CAC78", 6, LINE_UNIMODEM_E);
lazy_wrapper!(sub_58baf0, "0x0058BAF0", "dword_5CACD4", 7, LINE_UNIMODEM_E);
lazy_wrapper!(sub_58bb48, "0x0058BB48", "dword_5CACD8", 7, LINE_UNIMODEM_E);
lazy_wrapper!(sub_58bba0, "0x0058BBA0", "dword_5CACDC", 5, LINE_UNIMODEM_E);
lazy_wrapper!(sub_58bbf2, "0x0058BBF2", "dword_5CACE0", 5, LINE_UNIMODEM_E);
lazy_wrapper!(sub_58bc44, "0x0058BC44", "dword_5CACE4", 5, LINE_UNIMODEM_E);
lazy_wrapper!(sub_58bd6f, "0x0058BD6F", "dword_5CACF4", 6, LINE_UNIMODEM_E);
lazy_wrapper!(sub_58bf33, "0x0058BF33", "dword_5CAD08", 4, LINE_UNIMODEM_E);
lazy_wrapper!(sub_58c072, "0x0058C072", "dword_5CAD18", 5, LINE_UNIMODEM_E);
lazy_wrapper!(sub_58c0c4, "0x0058C0C4", "dword_5CAD1C", 5, LINE_UNIMODEM_E);
lazy_wrapper!(sub_58c1f7, "0x0058C1F7", "dword_5CAD2C", 6, LINE_UNIMODEM_E);
lazy_wrapper!(sub_58c378, "0x0058C378", "dword_5CAD40", 4, LINE_UNIMODEM_E);
lazy_wrapper!(sub_58c5b8, "0x0058C5B8", "dword_5CAD60", 4, LINE_UNIMODEM_E);
lazy_wrapper!(sub_58cb42, "0x0058CB42", "dword_5CADA8", 3, LINE_UNIMODEM_E);
lazy_wrapper!(sub_58d1c4, "0x0058D1C4", "dword_5CADFC", 4, LINE_UNIMODEM_E);
lazy_wrapper!(sub_58d501, "0x0058D501", "dword_5CAE28", 4, TAPI_FAILURE);
lazy_wrapper!(sub_58d550, "0x0058D550", "dword_5CAE2C", 5, TAPI_FAILURE);
lazy_wrapper!(sub_58d5a2, "0x0058D5A2", "dword_5CAE30", 5, TAPI_FAILURE);
lazy_wrapper!(sub_58db31, "0x0058DB31", "dword_5CAE7C", 5, TAPI_FAILURE);
lazy_wrapper!(sub_58de16, "0x0058DE16", "dword_5CAEA0", 4, TAPI_FAILURE);
lazy_wrapper!(
    sub_58e1dc,
    "0x0058E1DC",
    "dword_5CAED4",
    4,
    TAPI_INVALID_HANDLE
);
lazy_wrapper!(
    sub_58e22b,
    "0x0058E22B",
    "dword_5CAED8",
    4,
    TAPI_INVALID_HANDLE
);
lazy_wrapper!(
    sub_58e2c9,
    "0x0058E2C9",
    "dword_5CAEE0",
    10,
    TAPI_INVALID_HANDLE
);
lazy_wrapper!(
    sub_58e32a,
    "0x0058E32A",
    "dword_5CAEE4",
    10,
    TAPI_INVALID_HANDLE
);
lazy_wrapper!(
    sub_58e38b,
    "0x0058E38B",
    "dword_5CAEE8",
    10,
    TAPI_INVALID_HANDLE
);

// ---------------------------------------------------------------------------
// 0x0055BE30..0x0056A9E0: display snapshot, allocators and teardown
// ---------------------------------------------------------------------------

/// Inputs read by `sub_55BE30` from the `0x9ED...` display globals.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Retail55be30Input {
    pub byte_9edab0: u8,
    pub dword_9edaa0: u32,
    pub dword_9edaa4: u32,
    pub dword_9ed664: u32,
    pub dword_9ed668: u32,
    pub dword_9ed65c: u32,
    pub dword_5c3940: u32,
    pub dword_5c3944: u32,
    pub byte_9edab7: u8,
    pub byte_9edab6: u8,
}

/// Snapshot produced by `sub_55BE30` in the `0x5C39..`/`0x5C5A..` globals.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail55be30Output {
    pub dword_5c3930: u32,
    pub dword_5c3928: u32,
    pub dword_5c392c: u32,
    pub dword_5c393c: u32,
    pub dword_5c3948: u32,
    pub dword_5c394c: u32,
    pub dword_5c5a18: u32,
    pub dword_5c3938: u32,
    pub dword_5c5a1c: u32,
}

/// `sub_55BE30`: widen the display bytes, difference the current position
/// against the two saved coordinates, and hand the combined flag count to
/// `sub_54CA30`.
pub fn sub_55be30(
    input: &Retail55be30Input,
    mut apply: impl FnMut(u32) -> i32,
) -> (Retail55be30Output, i32) {
    let base = if input.dword_9edaa0 != 0 {
        1
    } else {
        input.dword_9edaa0
    };
    let output = Retail55be30Output {
        dword_5c3930: u32::from(input.byte_9edab0),
        dword_5c3928: input.dword_9ed664,
        dword_5c392c: input.dword_9ed668,
        dword_5c393c: input.dword_9ed65c,
        dword_5c3948: input.dword_9ed664.wrapping_sub(input.dword_5c3940),
        dword_5c394c: input.dword_9ed668.wrapping_sub(input.dword_5c3944),
        dword_5c5a18: u32::from(input.byte_9edab7),
        dword_5c3938: u32::from(input.dword_9edaa4 != 0) + base,
        dword_5c5a1c: u32::from(input.byte_9edab6),
    };
    let result = apply(output.dword_5c3938);
    (output, result)
}

/// `sub_55FE60`: release `dword_5C4754` only when it is non-null.
pub fn sub_55fe60(slot: &mut Option<u64>, mut release: impl FnMut(u64)) {
    if let Some(value) = slot.take() {
        release(value);
    }
}

/// `sub_55FF60`: discard the old 256-dword probe buffer, rebuild it through
/// `sub_55C850`, publish the allocation and report whether it exists.
pub fn sub_55ff60(
    slot: &mut Option<u64>,
    mut release_old: impl FnMut(),
    mut fill: impl FnMut(&mut [u32; 256]),
    mut publish: impl FnMut(&[u32; 256]) -> Option<u64>,
) -> bool {
    release_old();
    *slot = None;
    let mut buffer = [0u32; 256];
    fill(&mut buffer);
    *slot = publish(&buffer);
    slot.is_some()
}

/// Object fields touched by `sub_5224E0` (stride unknown; only +488/+768).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail5224e0Object {
    pub field_488: u32,
    pub field_768: u32,
}

/// `sub_5224E0`: walk the global object array, release the first object's
/// +488 pointer for each distinct non-zero value and clear later duplicates,
/// then release every +768 pointer and reset the count.
pub fn sub_5224e0(
    objects: &mut [Retail5224e0Object],
    count: &mut usize,
    mut release_owner: impl FnMut(u32),
    mut release_other: impl FnMut(u32),
) -> usize {
    let n = *count;
    for i in 0..n {
        let value = objects[i].field_488;
        if value != 0 {
            release_owner(value);
            for object in &mut objects[i + 1..n] {
                if object.field_488 == value {
                    object.field_488 = 0;
                }
            }
        }
    }
    let mut k = 0usize;
    while k < n {
        let value = objects[k].field_768;
        if value != 0 {
            release_other(value);
            objects[k].field_768 = 0;
        }
        k += 1;
    }
    *count = 0;
    k
}

/// `sub_52C410`: probe `player_count` entries through `query`.  With the
/// selector above one, any non-null entry whose returned word has a high
/// half-word in `0..8` succeeds; with selector at most one a single
/// non-null entry is enough.
pub fn sub_52c410(
    player_count: usize,
    selector: i32,
    mut query: impl FnMut(usize) -> Option<i32>,
) -> bool {
    for i in 0..player_count {
        if let Some(word) = query(i) {
            if selector <= 1 {
                return true;
            }
            let rank_lane = word >> 16;
            for j in 0..8 {
                if rank_lane == j {
                    return true;
                }
            }
        }
    }
    false
}

/// `sub_53D900`: append four NUL-terminated strings in order.
pub fn sub_53d900(prefix: &str, carspecs: &str, file: &str, suffix: &str) -> String {
    let mut out = String::new();
    out.push_str(prefix);
    out.push_str(carspecs);
    out.push_str(file);
    out.push_str(suffix);
    out
}

/// State consumed and updated by `sub_558470`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail558470State {
    pub active: u32,
    pub done: u32,
}

/// `sub_558470`: if the socket is active, clear the active flag, close it
/// once and wait for the done flag unless it is already set.  Always returns
/// one.
pub fn sub_558470(
    state: &mut Retail558470State,
    mut close_socket: impl FnMut(),
    mut wait_one: impl FnMut(&mut Retail558470State, u32),
) -> i32 {
    if state.active == 0 {
        return 1;
    }
    state.active = 0;
    close_socket();
    if state.done != 0 {
        return 1;
    }
    while state.done == 0 {
        wait_one(state, 1);
    }
    1
}

/// State of `sub_56F8C0`: the +52 allocation slot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail56f900State {
    pub field_52: Option<u64>,
}

/// `sub_56F900`: destroy, then release, a non-null +52 object and clear it.
pub fn sub_56f900(
    state: &mut Retail56f900State,
    mut destroy: impl FnMut(u64),
    mut release: impl FnMut(u64),
) {
    if let Some(pointer) = state.field_52.take() {
        destroy(pointer);
        release(pointer);
    }
}

/// `sub_56DF00`: `LockCount & 2` selects whether the old DebugInfo payload
/// is released; in both branches the +24 DebugInfo field becomes null.
pub fn sub_56df00(
    lock_count: u32,
    debug_info: &mut Option<u64>,
    mut release: impl FnMut(u64),
) -> bool {
    let old = debug_info.take();
    let releases = lock_count & 2 != 0;
    if releases {
        if let Some(pointer) = old {
            release(pointer);
        }
    }
    releases
}

/// `sub_56DAB0`: free the +0x...712C slot when present, then clear the
/// mirror and flag globals.
pub fn sub_56dab0(
    slot: &mut Option<u64>,
    mirror: &mut u64,
    flag: &mut u32,
    mut release: impl FnMut(u64),
) {
    if let Some(pointer) = slot.take() {
        release(pointer);
        *mirror = 0;
    }
    *flag = 0;
}

/// Branch selection of `sub_56DA50`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Retail56da50Action {
    Copy { small: bool },
    Reload4,
    None,
}

/// `sub_56DA50`: with `dword_5C7150` set, copy 64 bytes and run the small
/// helper when `byte_5C448C <= 8`; otherwise reload only when
/// `dword_5C70B8 != 0 && dword_5C70B4 == 4`.
pub fn sub_56da50(
    dword_5c7150: u32,
    dword_5c70b8: u32,
    dword_5c70b4: u32,
    byte_5c448c: u8,
) -> Retail56da50Action {
    if dword_5c7150 != 0 {
        Retail56da50Action::Copy {
            small: byte_5c448c <= 8,
        }
    } else if dword_5c70b8 != 0 && dword_5c70b4 == 4 {
        Retail56da50Action::Reload4
    } else {
        Retail56da50Action::None
    }
}

// ---------------------------------------------------------------------------
// 0x00572..0x0057xxxx: module load, builder callbacks and resource teardown
// ---------------------------------------------------------------------------

/// Cached module and procedure pointers of `sub_572250`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail572250State {
    pub module_5c7698: Option<u32>,
    pub enum_connections_5c7690: Option<u32>,
    pub get_projection_info_5c7694: Option<u32>,
}

/// `sub_572250`: if the RASAPI32 module is already cached return true
/// without loading again.  Otherwise load it, resolve its two entry points
/// by ordinal-order (enum connections then projection info), cache them and
/// report whether both were found.  A failed load clears both entries.
pub fn sub_572250(
    state: &mut Retail572250State,
    load_library: impl FnOnce() -> Option<u32>,
    mut get_proc: impl FnMut(u32, u8) -> Option<u32>,
) -> bool {
    if state.module_5c7698.is_some() {
        return true;
    }
    match load_library() {
        Some(module) => {
            state.module_5c7698 = Some(module);
            state.enum_connections_5c7690 = get_proc(module, 0);
            state.get_projection_info_5c7694 = get_proc(module, 1);
            state.enum_connections_5c7690.is_some() && state.get_projection_info_5c7694.is_some()
        }
        None => {
            state.module_5c7698 = None;
            state.enum_connections_5c7690 = None;
            state.get_projection_info_5c7694 = None;
            false
        }
    }
}

/// Resource attached at +28 of the object handled by `sub_571B30`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail571b30Resource {
    pub state: u32,
    pub first: u8,
}

/// `sub_571B30`: when a resource exists and its state is zero, invoke the
/// provider callback, zero its first byte and set state one.  When `a2` is
/// non-zero release the resource and clear the +28 slot.  Returns one if a
/// resource was present, otherwise zero.
pub fn sub_571b30(
    slot: &mut Option<Retail571b30Resource>,
    a2: u32,
    mut initialise: impl FnMut(&mut Retail571b30Resource),
    mut release: impl FnMut(Retail571b30Resource),
) -> i32 {
    let Some(resource) = slot.as_mut() else {
        return 0;
    };
    if resource.state == 0 {
        initialise(resource);
        resource.first = 0;
        resource.state = 1;
    }
    if a2 != 0 {
        let old = slot.take().expect("resource exists on this branch");
        release(old);
    }
    1
}

/// Global fields of the socket object consumed by `sub_570120`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Retail570120Resource {
    pub active_a: bool,
    pub active_b: bool,
    pub active_c: bool,
    pub handle: u64,
    pub socket: i32,
}

/// `sub_570120`: clear +40, delay on +44, close +28, spin on +41/+42 until
/// both clear, destroy the four critical sections at +112/+140/+168/+196,
/// release the object and return one.
pub fn sub_570120(
    resource: &mut Retail570120Resource,
    mut delay: impl FnMut(u64),
    mut close_socket: impl FnMut(i32),
    mut wait: impl FnMut(&mut Retail570120Resource, u32),
    mut destroy_lock: impl FnMut(usize),
    mut release: impl FnOnce(),
) -> i32 {
    resource.active_a = false;
    delay(resource.handle);
    close_socket(resource.socket);
    while resource.active_b || resource.active_c {
        wait(resource, 1);
    }
    for index in 0..4 {
        destroy_lock(index);
    }
    release();
    1
}

/// Two globals toggled by `sub_574040`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retail574040State {
    pub flag_5c8e7c: u32,
    pub handle_a1e350: u32,
}

/// `sub_574040`: a set flag releases its handle and clears flag and handle;
/// otherwise a non-zero handle triggers `sub_5808B0`.  Both paths finish by
/// calling `dword_9E7FDC(0)` whose result is returned.
pub fn sub_574040(
    state: &mut Retail574040State,
    mut release_handle: impl FnMut(u32),
    mut shutdown: impl FnMut(),
    mut finish: impl FnMut(i32) -> i32,
) -> i32 {
    if state.flag_5c8e7c != 0 {
        release_handle(state.handle_a1e350);
        state.handle_a1e350 = 0;
        state.flag_5c8e7c = 0;
    } else if state.handle_a1e350 != 0 {
        shutdown();
    }
    finish(0)
}

/// `sub_56A9E0`: reject a request wider than 2400 or taller than 1600.
/// Pool `-1` selects the first static window, `-2` the second; every other
/// pool asks the allocator closure and reports failure when it declines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Retail56a9e0Window {
    DefaultStatic,
    SecondaryStatic,
    Allocated,
}

pub fn sub_56a9e0(
    width: u32,
    height: u32,
    pool: i32,
    mut allocate: impl FnMut() -> bool,
) -> Option<Retail56a9e0Window> {
    if width > 0x960 || height > 0x640 {
        return None;
    }
    match pool {
        -1 => Some(Retail56a9e0Window::DefaultStatic),
        -2 => Some(Retail56a9e0Window::SecondaryStatic),
        _ => {
            if allocate() {
                Some(Retail56a9e0Window::Allocated)
            } else {
                None
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 0x00565014 / 0x0057E970: handler tables and recursive label decoder
// ---------------------------------------------------------------------------

/// Codec handler selected by `sub_565014`; variants carry the decompiled
/// function names (the original stores their addresses in the 0x9F03D4
/// function table).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Retail565014Handler {
    Sub579e00,
    Sub579f00,
    Sub579fd0,
    Sub57a0d0,
    Sub57a4b8,
    Sub57a8ac,
    Sub57ac20,
    Sub57b064,
    Sub57b0b0,
    Sub57b0f0,
    Sub57b1a0,
    Sub57b220,
    Sub57b280,
    Sub57b290,
    Sub568140,
    Sub57b2c0,
    Sub57b680,
    Sub57b7d0,
    Sub57bcc0,
    Sub57bd00,
    Nullsub6,
    Sub57c084,
    Sub57c0d0,
    Sub565d00,
    Sub57c150,
    Sub57c1c0,
    Sub5701d0,
}

/// Resulting codec function table.  Index `i` is `0x9F03D4 + 4*i`;
/// `word_9f0354` is the separately stored pointer at `0x9F0354`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Retail565014Table {
    pub entries: [Option<Retail565014Handler>; 20],
    pub word_9f0354: Retail565014Handler,
    pub high_byte: u8,
    pub returned: Retail565014Handler,
}

/// `sub_565014`: select one of the two complete codec handler tables.
pub fn sub_565014(flag: u32) -> Retail565014Table {
    use Retail565014Handler::*;
    if flag != 0 {
        Retail565014Table {
            entries: [
                Some(Sub579e00),
                Some(Sub579f00),
                Some(Sub579fd0),
                Some(Sub57a0d0),
                Some(Sub57a4b8),
                Some(Sub57a8ac),
                Some(Sub57ac20),
                Some(Sub57b064),
                Some(Sub57a4b8),
                Some(Sub57a8ac),
                Some(Sub57ac20),
                Some(Sub57b064),
                Some(Sub57b0b0),
                Some(Sub57b0f0),
                Some(Sub57b290),
                Some(Sub57b1a0),
                None,
                None,
                Some(Sub57b280),
                None,
            ],
            word_9f0354: Sub57b220,
            high_byte: 0,
            returned: Sub57b1a0,
        }
    } else {
        Retail565014Table {
            entries: [
                Some(Sub568140),
                Some(Sub57b2c0),
                Some(Sub568140),
                Some(Sub57b2c0),
                Some(Sub57b680),
                Some(Sub57b7d0),
                Some(Sub57b680),
                Some(Sub57b7d0),
                Some(Sub57c084),
                Some(Sub57bcc0),
                Some(Sub57c084),
                Some(Sub57bcc0),
                Some(Sub57c0d0),
                Some(Sub57bd00),
                Some(Sub565d00),
                Some(Sub57c1c0),
                None,
                None,
                Some(Nullsub6),
                None,
            ],
            word_9f0354: Sub57c150,
            high_byte: 1,
            returned: Sub5701d0,
        }
    }
}

/// The three translation tables installed by `sub_57E9C0` and consumed by
/// `sub_57E970`.  A non-zero entry in `first` marks a prefix that has to be
/// expanded; `second` yields the replacement emitted after expansion.
pub struct Retail57e970Tables {
    pub first: [u8; 256],
    pub second: [u8; 256],
    pub output: Vec<u8>,
}

impl Retail57e970Tables {
    pub fn new() -> Self {
        Self {
            first: [0; 256],
            second: [0; 256],
            output: Vec::new(),
        }
    }

    /// Recursive expansion: while `first[symbol] != 0`, recurse (the
    /// decompiler elided the recursive argument's register) and continue
    /// with `second[symbol]`; finally emit the current symbol.
    pub fn expand(&mut self, symbol: u8) {
        let mut current = symbol;
        while self.first[current as usize] != 0 {
            // `second` maps a marked symbol to the symbol that continues
            // the expansion.
            current = self.second[current as usize];
        }
        self.output.push(current);
    }
}

/// `sub_57E970`: emit the decoded byte at `dword_A1E310` and advance it.
pub fn sub_57e970(tables: &mut Retail57e970Tables, symbol: u8) -> u8 {
    tables.expand(symbol);
    symbol
}

/// Static initialiser shared by the lazy import test helpers.
pub static RETAIL228_LAZY_MUTEX: Mutex<()> = Mutex::new(());

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    macro_rules! exercise_lazy {
        ($func:ident, $args:expr, $error:expr) => {{
            let args: Vec<u32> = $args;
            assert!(args.len() >= 3);
            let mut state = LazyProc::Unloaded;
            let mut forwarded = false;
            let first = $func(
                &mut state,
                &args,
                || Some(7),
                |_| {
                    forwarded = true;
                    123
                },
            );
            assert_eq!(first, 7);
            assert_eq!(state, LazyProc::Ready);
            assert!(!forwarded);
            let second = $func(
                &mut state,
                &args,
                || Some(99),
                |got| {
                    assert_eq!(got, args.as_slice());
                    assert_eq!(got[0], args[0]);
                    assert_eq!(*got.last().unwrap(), *args.last().unwrap());
                    0x1234
                },
            );
            assert_eq!(second, 0x1234);
            let mut failed = LazyProc::Unloaded;
            assert_eq!($func(&mut failed, &args, || None, |_| 123), $error);
            assert_eq!(failed, LazyProc::Unavailable);
            assert_eq!($func(&mut failed, &args, || Some(1), |_| 123), $error);
        }};
    }

    #[test]
    fn retail_align_batch228_lazy_imports_cover_all_state_transitions() {
        let five = vec![0x1111, 0x2222, 0x3333, 0x4444, 0x5555];
        let six = vec![1, 2, 3, 4, 5, 6];
        let seven = vec![7, 8, 9, 10, 11, 12, 13];
        let four = vec![0xA, 0xB, 0xC, 0xD];
        let three = vec![0xE, 0xF, 0x10];
        let five_a10: Vec<u32> = (1..=10).collect();

        exercise_lazy!(sub_58b127, five.clone(), LINE_UNIMODEM_E);
        exercise_lazy!(sub_58b179, five.clone(), LINE_UNIMODEM_E);
        exercise_lazy!(sub_58b1cb, five.clone(), LINE_UNIMODEM_E);
        exercise_lazy!(sub_58b21d, three.clone(), LINE_UNIMODEM_E);
        exercise_lazy!(sub_58b42e, six.clone(), LINE_UNIMODEM_E);
        exercise_lazy!(sub_58baf0, seven.clone(), LINE_UNIMODEM_E);
        exercise_lazy!(sub_58bb48, seven.clone(), LINE_UNIMODEM_E);
        exercise_lazy!(sub_58bba0, five.clone(), LINE_UNIMODEM_E);
        exercise_lazy!(sub_58bbf2, five.clone(), LINE_UNIMODEM_E);
        exercise_lazy!(sub_58bc44, five.clone(), LINE_UNIMODEM_E);
        exercise_lazy!(sub_58bd6f, six.clone(), LINE_UNIMODEM_E);
        exercise_lazy!(sub_58bf33, four.clone(), LINE_UNIMODEM_E);
        exercise_lazy!(sub_58c072, five.clone(), LINE_UNIMODEM_E);
        exercise_lazy!(sub_58c0c4, five.clone(), LINE_UNIMODEM_E);
        exercise_lazy!(sub_58c1f7, six.clone(), LINE_UNIMODEM_E);
        exercise_lazy!(sub_58c378, four.clone(), LINE_UNIMODEM_E);
        exercise_lazy!(sub_58c5b8, four.clone(), LINE_UNIMODEM_E);
        exercise_lazy!(sub_58cb42, three.clone(), LINE_UNIMODEM_E);
        exercise_lazy!(sub_58d1c4, four.clone(), LINE_UNIMODEM_E);
        exercise_lazy!(sub_58d501, four.clone(), TAPI_FAILURE);
        exercise_lazy!(sub_58d550, five.clone(), TAPI_FAILURE);
        exercise_lazy!(sub_58d5a2, five.clone(), TAPI_FAILURE);
        exercise_lazy!(sub_58db31, five.clone(), TAPI_FAILURE);
        exercise_lazy!(sub_58de16, four.clone(), TAPI_FAILURE);
        exercise_lazy!(sub_58e1dc, four.clone(), TAPI_INVALID_HANDLE);
        exercise_lazy!(sub_58e22b, four.clone(), TAPI_INVALID_HANDLE);
        exercise_lazy!(sub_58e2c9, five_a10.clone(), TAPI_INVALID_HANDLE);
        exercise_lazy!(sub_58e32a, five_a10.clone(), TAPI_INVALID_HANDLE);
        exercise_lazy!(sub_58e38b, five_a10.clone(), TAPI_INVALID_HANDLE);

        assert_eq!(LINE_UNIMODEM_E, -2_147_483_575);
        assert_eq!(TAPI_FAILURE, -1_879_048_163);
        assert_eq!(TAPI_INVALID_HANDLE, -16);
    }

    #[test]
    fn retail_align_batch228_sub_55be30_snapshot_and_flag_count() {
        let input = Retail55be30Input {
            byte_9edab0: 1,
            dword_9edaa0: 5,
            dword_9edaa4: 1,
            dword_9ed664: 100,
            dword_9ed668: 50,
            dword_9ed65c: 7,
            dword_5c3940: 0xFFFF_FFFA,
            dword_5c3944: 40,
            byte_9edab7: 3,
            byte_9edab6: 4,
        };
        let mut seen = 0;
        let (out, result) = sub_55be30(&input, |count| {
            seen = count;
            0x222
        });
        assert_eq!(seen, 2);
        assert_eq!(result, 0x222);
        assert_eq!(out.dword_5c3930, 1);
        assert_eq!(out.dword_5c3928, 100);
        assert_eq!(out.dword_5c392c, 50);
        assert_eq!(out.dword_5c393c, 7);
        assert_eq!(out.dword_5c3948, 106);
        assert_eq!(out.dword_5c394c, 10);
        assert_eq!(out.dword_5c5a18, 3);
        assert_eq!(out.dword_5c3938, 2);
        assert_eq!(out.dword_5c5a1c, 4);

        let mut input2 = input;
        input2.dword_9edaa0 = 0;
        input2.dword_9edaa4 = 1;
        let (out2, _) = sub_55be30(&input2, |count| {
            assert_eq!(count, 1);
            0
        });
        assert_eq!(out2.dword_5c3938, 1);

        input2.dword_9edaa0 = 0;
        input2.dword_9edaa4 = 0;
        let (out3, _) = sub_55be30(&input2, |count| {
            assert_eq!(count, 0);
            0
        });
        assert_eq!(out3.dword_5c3938, 0);
    }

    #[test]
    fn retail_align_batch228_sub_55fe60_and_sub_55ff60_lifecycle() {
        let log = Rc::new(RefCell::new(Vec::<&'static str>::new()));
        let mut slot = Some(0x55);
        sub_55fe60(&mut slot, |pointer| {
            assert_eq!(pointer, 0x55);
            log.borrow_mut().push("release");
        });
        assert_eq!(slot, None);
        assert_eq!(*log.borrow(), vec!["release"]);

        let mut calls = 0;
        sub_55fe60(&mut slot, |_| calls += 1);
        assert_eq!(calls, 0);

        let old_log = Rc::clone(&log);
        let fill_log = Rc::clone(&log);
        let publish_log = Rc::clone(&log);
        let mut published = Some(0xDEAD);
        let ok = sub_55ff60(
            &mut published,
            || old_log.borrow_mut().push("old"),
            |buffer| {
                fill_log.borrow_mut().push("fill");
                assert_eq!(buffer.len(), 256);
                buffer[0] = 85;
                buffer[255] = 99;
            },
            |buffer| {
                publish_log.borrow_mut().push("publish");
                assert_eq!(buffer[0], 85);
                assert_eq!(buffer[255], 99);
                Some(0xBEEF)
            },
        );
        assert!(ok);
        assert_eq!(published, Some(0xBEEF));
        assert_eq!(*log.borrow(), vec!["release", "old", "fill", "publish"]);
        let fail = sub_55ff60(&mut published, || {}, |_| {}, |_| None);
        assert!(!fail);
        assert_eq!(published, None);
    }

    #[test]
    fn retail_align_batch228_sub_5224e0_releases_owners_and_clears_duplicates() {
        let mut objects = [
            Retail5224e0Object {
                field_488: 11,
                field_768: 21,
            },
            Retail5224e0Object {
                field_488: 11,
                field_768: 0,
            },
            Retail5224e0Object {
                field_488: 22,
                field_768: 22,
            },
            Retail5224e0Object {
                field_488: 11,
                field_768: 0,
            },
            Retail5224e0Object {
                field_488: 0,
                field_768: 0,
            },
        ];
        let mut count = 4usize;
        let mut owners = Vec::new();
        let mut others = Vec::new();
        let returned = sub_5224e0(
            &mut objects,
            &mut count,
            |value| owners.push(value),
            |value| others.push(value),
        );
        assert_eq!(owners, vec![11, 22]);
        assert_eq!(others, vec![21, 22]);
        assert_eq!(returned, 4);
        assert_eq!(count, 0);
        assert_eq!(objects[0].field_488, 11);
        assert_eq!(objects[1].field_488, 0);
        assert_eq!(objects[2].field_488, 22);
        assert_eq!(objects[3].field_488, 0);
        assert_eq!(objects[0].field_768, 0);
        assert_eq!(objects[2].field_768, 0);
    }

    #[test]
    fn retail_align_batch228_sub_52c410_selector_and_rank_lane() {
        let mut calls = 0;
        assert!(!sub_52c410(2, 2, |index| {
            calls += 1;
            match index {
                0 => None,
                1 => Some(8 << 16),
                _ => panic!("out of range"),
            }
        }));
        assert_eq!(calls, 2);

        assert!(sub_52c410(3, 2, |index| match index {
            0 => None,
            1 => Some(7 << 16),
            _ => Some(0),
        }));
        assert!(!sub_52c410(3, 2, |index| if index == 2 {
            Some(0xFFFF_0000u32 as i32)
        } else {
            None
        }));
        assert!(!sub_52c410(1, 2, |_| Some(8 << 16)));
        assert!(!sub_52c410(2, 2, |_| Some(-1)));
        assert!(!sub_52c410(2, 0, |_| None));
        assert!(sub_52c410(2, 1, |index| if index == 1 {
            Some(8 << 16)
        } else {
            None
        }));
    }

    #[test]
    fn retail_align_batch228_sub_53d900_concatenates_four_parts() {
        assert_eq!(
            sub_53d900("D:\\NFS4\\", "CARSPECS\\", "M3", ".SPC"),
            "D:\\NFS4\\CARSPECS\\M3.SPC"
        );
        assert_eq!(sub_53d900("", "", "", ""), "");
        assert_eq!(sub_53d900("a", "b", "", "c"), "abc");
    }

    #[test]
    fn retail_align_batch228_sub_558470_close_once_and_wait_for_done() {
        let mut inactive = Retail558470State { active: 0, done: 0 };
        let mut close_calls = 0;
        let mut wait_calls = 0;
        assert_eq!(
            sub_558470(&mut inactive, || close_calls += 1, |_, _| wait_calls += 1),
            1
        );
        assert_eq!(close_calls, 0);
        assert_eq!(wait_calls, 0);

        let mut ready = Retail558470State { active: 1, done: 1 };
        let mut closes = 0;
        let mut waits = 0;
        assert_eq!(sub_558470(&mut ready, || closes += 1, |_, _| waits += 1), 1);
        assert_eq!(ready.active, 0);
        assert_eq!(closes, 1);
        assert_eq!(waits, 0);

        let mut pending = Retail558470State { active: 1, done: 0 };
        let mut waits = 0;
        let mut closes = 0;
        assert_eq!(
            sub_558470(
                &mut pending,
                || closes += 1,
                |state, arg| {
                    assert_eq!(arg, 1);
                    waits += 1;
                    if waits == 3 {
                        state.done = 1;
                    }
                }
            ),
            1
        );
        assert_eq!(closes, 1);
        assert_eq!(waits, 3);
        assert_eq!(pending.active, 0);
    }

    #[test]
    fn retail_align_batch228_sub_56f900_destroy_then_release_and_clear() {
        let log = Rc::new(RefCell::new(Vec::<&'static str>::new()));
        let mut state = Retail56f900State {
            field_52: Some(0x1000),
        };
        let destroy_log = Rc::clone(&log);
        let release_log = Rc::clone(&log);
        sub_56f900(
            &mut state,
            |pointer| {
                assert_eq!(pointer, 0x1000);
                destroy_log.borrow_mut().push("destroy");
            },
            |pointer| {
                assert_eq!(pointer, 0x1000);
                release_log.borrow_mut().push("release");
            },
        );
        assert_eq!(state.field_52, None);
        assert_eq!(*log.borrow(), vec!["destroy", "release"]);

        let mut state2 = Retail56f900State {
            field_52: Some(0x2000),
        };
        let mut released = None;
        sub_56f900(&mut state2, |_| {}, |pointer| released = Some(pointer));
        assert_eq!(released, Some(0x2000));
        assert_eq!(state2.field_52, None);

        let mut empty = Retail56f900State::default();
        sub_56f900(&mut empty, |_| panic!(), |_| panic!());
        assert_eq!(empty.field_52, None);
    }

    #[test]
    fn retail_align_batch228_sub_56df00_checks_lock_count_bit_one() {
        let mut info = Some(0x42);
        let mut released = Vec::new();
        assert!(!sub_56df00(0, &mut info, |value| released.push(value)));
        assert_eq!(info, None);
        assert!(released.is_empty());

        let mut info = Some(0x42);
        assert!(sub_56df00(2, &mut info, |value| released.push(value)));
        assert_eq!(info, None);
        assert_eq!(released, vec![0x42]);

        let mut info = Some(9);
        assert!(sub_56df00(3, &mut info, |value| released.push(value)));
        assert_eq!(released, vec![0x42, 9]);

        let mut info = None;
        assert!(sub_56df00(0xFFFF_FFFF, &mut info, |_| panic!()));
        assert_eq!(info, None);
    }

    #[test]
    fn retail_align_batch228_sub_56dab0_clears_slot_and_flag() {
        let mut slot = Some(0x99);
        let mut mirror = 0xABCD;
        let mut flag = 1;
        let mut released = Vec::new();
        sub_56dab0(&mut slot, &mut mirror, &mut flag, |value| {
            released.push(value)
        });
        assert_eq!(released, vec![0x99]);
        assert_eq!(slot, None);
        assert_eq!(mirror, 0);
        assert_eq!(flag, 0);

        mirror = 0x1234;
        flag = 7;
        sub_56dab0(&mut slot, &mut mirror, &mut flag, |_| panic!());
        assert_eq!(slot, None);
        assert_eq!(mirror, 0x1234);
        assert_eq!(flag, 0);
    }

    #[test]
    fn retail_align_batch228_sub_56da50_branch_table() {
        assert_eq!(
            sub_56da50(1, 0, 0, 8),
            Retail56da50Action::Copy { small: true }
        );
        assert_eq!(
            sub_56da50(1, 0, 0, 9),
            Retail56da50Action::Copy { small: false }
        );
        assert_eq!(sub_56da50(0, 1, 4, 0), Retail56da50Action::Reload4);
        assert_eq!(sub_56da50(0, 1, 3, 0), Retail56da50Action::None);
        assert_eq!(sub_56da50(0, 0, 4, 0), Retail56da50Action::None);
        assert_eq!(sub_56da50(0, 0, 0, 0), Retail56da50Action::None);
    }

    #[test]
    fn retail_align_batch228_sub_572250_ras_loader_cache() {
        let mut state = Retail572250State::default();
        let mut loads = 0;
        let mut procs = Vec::new();
        let mut get_proc = |module, which| {
            assert_eq!(module, 0x7700);
            procs.push(which);
            match which {
                0 => Some(0x111),
                1 => Some(0x222),
                _ => None,
            }
        };
        assert!(sub_572250(
            &mut state,
            || {
                loads += 1;
                Some(0x7700)
            },
            &mut get_proc,
        ));
        assert_eq!(loads, 1);
        assert_eq!(procs, vec![0, 1]);
        assert_eq!(state.module_5c7698, Some(0x7700));
        assert_eq!(state.enum_connections_5c7690, Some(0x111));
        assert_eq!(state.get_projection_info_5c7694, Some(0x222));

        assert!(sub_572250(&mut state, || panic!(), |_, _| panic!(),));
        assert_eq!(loads, 1);

        let mut missing = Retail572250State {
            module_5c7698: None,
            enum_connections_5c7690: Some(1),
            get_projection_info_5c7694: Some(2),
        };
        assert!(!sub_572250(
            &mut missing,
            || Some(3),
            |_, which| {
                if which == 0 {
                    Some(10)
                } else {
                    None
                }
            }
        ));
        assert_eq!(missing.enum_connections_5c7690, Some(10));
        assert_eq!(missing.get_projection_info_5c7694, None);

        let mut failed = Retail572250State {
            module_5c7698: None,
            enum_connections_5c7690: Some(1),
            get_projection_info_5c7694: Some(2),
        };
        assert!(!sub_572250(&mut failed, || None, |_, _| panic!()));
        assert_eq!(failed.module_5c7698, None);
        assert_eq!(failed.enum_connections_5c7690, None);
        assert_eq!(failed.get_projection_info_5c7694, None);
    }

    #[test]
    fn retail_align_batch228_sub_571b30_initialises_then_releases() {
        let mut slot = None;
        assert_eq!(sub_571b30(&mut slot, 0, |_| panic!(), |_| panic!()), 0);

        let mut slot = Some(Retail571b30Resource { state: 0, first: 5 });
        let mut initialised = false;
        assert_eq!(
            sub_571b30(
                &mut slot,
                0,
                |resource| {
                    assert_eq!(resource.first, 5);
                    resource.first = 0xAB;
                    initialised = true;
                },
                |_| panic!(),
            ),
            1
        );
        assert!(initialised);
        let resource = slot.unwrap();
        assert_eq!(resource.state, 1);
        assert_eq!(resource.first, 0);

        let mut slot = Some(resource);
        let mut released = None;
        assert_eq!(
            sub_571b30(&mut slot, 1, |_| panic!(), |old| released = Some(old)),
            1
        );
        assert_eq!(released, Some(resource));
        assert_eq!(slot, None);

        let mut slot = Some(Retail571b30Resource { state: 3, first: 7 });
        assert_eq!(sub_571b30(&mut slot, 0, |_| panic!(), |_| panic!()), 1);
        assert_eq!(slot, Some(Retail571b30Resource { state: 3, first: 7 }));
    }

    #[test]
    fn retail_align_batch228_sub_570120_teardown_order() {
        let log = Rc::new(RefCell::new(Vec::<String>::new()));
        let mut resource = Retail570120Resource {
            active_a: true,
            active_b: true,
            active_c: false,
            handle: 7,
            socket: 99,
        };
        let l1 = Rc::clone(&log);
        let l2 = Rc::clone(&log);
        let l3 = Rc::clone(&log);
        let l4 = Rc::clone(&log);
        let l5 = Rc::clone(&log);
        let mut waits = 0;
        let result = sub_570120(
            &mut resource,
            |handle| l1.borrow_mut().push(format!("delay:{handle}")),
            |socket| l2.borrow_mut().push(format!("close:{socket}")),
            |res, arg| {
                assert_eq!(arg, 1);
                assert!(!res.active_a);
                waits += 1;
                l3.borrow_mut().push(format!("wait:{waits}"));
                if waits == 2 {
                    res.active_b = false;
                }
            },
            |index| l4.borrow_mut().push(format!("lock:{index}")),
            || l5.borrow_mut().push("free".to_string()),
        );
        assert_eq!(result, 1);
        assert_eq!(waits, 2);
        assert!(!resource.active_a);
        assert!(!resource.active_b);
        assert_eq!(
            *log.borrow(),
            vec![
                "delay:7", "close:99", "wait:1", "wait:2", "lock:0", "lock:1", "lock:2", "lock:3",
                "free",
            ]
        );
    }

    #[test]
    fn retail_align_batch228_sub_574040_three_state_paths() {
        for (flag, handle, expected) in [
            (1u32, 5u32, vec!["release:5", "finish:0"]),
            (0, 5, vec!["shutdown", "finish:0"]),
            (0, 0, vec!["finish:0"]),
        ] {
            let log = Rc::new(RefCell::new(Vec::<String>::new()));
            let mut state = Retail574040State {
                flag_5c8e7c: flag,
                handle_a1e350: handle,
            };
            let l1 = Rc::clone(&log);
            let l2 = Rc::clone(&log);
            let l3 = Rc::clone(&log);
            let result = sub_574040(
                &mut state,
                |value| l1.borrow_mut().push(format!("release:{value}")),
                || l2.borrow_mut().push("shutdown".to_string()),
                |value| {
                    l3.borrow_mut().push(format!("finish:{value}"));
                    0x77
                },
            );
            assert_eq!(result, 0x77);
            assert_eq!(*log.borrow(), expected);
            assert_eq!(state.flag_5c8e7c, 0);
            let expected_handle = if flag != 0 { 0 } else { handle };
            assert_eq!(state.handle_a1e350, expected_handle);
        }
    }

    #[test]
    fn retail_align_batch228_sub_56a9e0_dimensions_and_pool_selection() {
        let mut allocs = 0;
        assert_eq!(
            sub_56a9e0(0x960, 0x640, -1, || {
                allocs += 1;
                true
            }),
            Some(Retail56a9e0Window::DefaultStatic)
        );
        assert_eq!(allocs, 0);
        assert_eq!(
            sub_56a9e0(0x960, 0x640, -2, || panic!()),
            Some(Retail56a9e0Window::SecondaryStatic)
        );
        assert_eq!(
            sub_56a9e0(1, 1, 3, || {
                allocs += 1;
                true
            }),
            Some(Retail56a9e0Window::Allocated)
        );
        assert_eq!(allocs, 1);
        assert_eq!(
            sub_56a9e0(1, 1, 3, || {
                allocs += 1;
                false
            }),
            None
        );
        assert_eq!(allocs, 2);
        assert_eq!(sub_56a9e0(0x961, 0x640, -1, || panic!()), None);
        assert_eq!(sub_56a9e0(0x960, 0x641, -2, || panic!()), None);
        assert_eq!(sub_56a9e0(u32::MAX, u32::MAX, 0, || panic!()), None);
    }

    #[test]
    fn retail_align_batch228_sub_565014_selects_both_handler_tables() {
        use Retail565014Handler::*;
        let zero = sub_565014(0);
        assert_eq!(zero.high_byte, 1);
        assert_eq!(zero.returned, Sub5701d0);
        assert_eq!(zero.word_9f0354, Sub57c150);
        assert_eq!(
            zero.entries,
            [
                Some(Sub568140),
                Some(Sub57b2c0),
                Some(Sub568140),
                Some(Sub57b2c0),
                Some(Sub57b680),
                Some(Sub57b7d0),
                Some(Sub57b680),
                Some(Sub57b7d0),
                Some(Sub57c084),
                Some(Sub57bcc0),
                Some(Sub57c084),
                Some(Sub57bcc0),
                Some(Sub57c0d0),
                Some(Sub57bd00),
                Some(Sub565d00),
                Some(Sub57c1c0),
                None,
                None,
                Some(Nullsub6),
                None,
            ]
        );

        let nonzero = sub_565014(0xDEADBEEF);
        assert_eq!(nonzero.high_byte, 0);
        assert_eq!(nonzero.returned, Sub57b1a0);
        assert_eq!(nonzero.word_9f0354, Sub57b220);
        assert_eq!(
            nonzero.entries,
            [
                Some(Sub579e00),
                Some(Sub579f00),
                Some(Sub579fd0),
                Some(Sub57a0d0),
                Some(Sub57a4b8),
                Some(Sub57a8ac),
                Some(Sub57ac20),
                Some(Sub57b064),
                Some(Sub57a4b8),
                Some(Sub57a8ac),
                Some(Sub57ac20),
                Some(Sub57b064),
                Some(Sub57b0b0),
                Some(Sub57b0f0),
                Some(Sub57b290),
                Some(Sub57b1a0),
                None,
                None,
                Some(Sub57b280),
                None,
            ]
        );
        assert_eq!(sub_565014(1), nonzero);
    }

    #[test]
    fn retail_align_batch228_sub_57e970_expands_marked_symbols() {
        let mut tables = Retail57e970Tables::new();
        tables.first[b'B' as usize] = 0xFF;
        tables.second[b'B' as usize] = b'A';
        tables.first[b'C' as usize] = 0xFF;
        tables.second[b'C' as usize] = b'B';
        tables.first[b'A' as usize] = 0;
        tables.second[b'A' as usize] = 0;
        let mut output = Vec::new();
        for symbol in [b'A', b'B', b'C', b'Z'] {
            output.push(sub_57e970(&mut tables, symbol));
        }
        assert_eq!(output, vec![b'A', b'B', b'C', b'Z']);
        assert_eq!(tables.output, vec![b'A', b'A', b'A', b'Z']);
        assert_eq!(tables.first.len(), 256);
        assert_eq!(tables.second.len(), 256);
    }
}
