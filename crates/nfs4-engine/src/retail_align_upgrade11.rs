//! Complete retail models for the partial ledger rows upgraded in
//! `build/recon/ledger_upgrades/p2-upgrade11.md`.
//!
//! Every item below replaces an existing `partial` row whose retail address
//! is at least `0x4D0000`.  The models were re-derived from
//! `re/decompiled/all/*.c` and from the instruction stream in
//! `re/ida/bin/nfs4.exe` (image base `0x400000`).  The earlier partial rows
//! stopped at pure arithmetic; these models also pin the register-only
//! arguments, the exact callback order, the real return values, the missing
//! branches and the state transitions that the decompiled C left implicit.

#![allow(dead_code)]

// ---------------------------------------------------------------------------
// 0x00548660 - overlap-aware copy with three fallback helpers
// ---------------------------------------------------------------------------

/// `sub_564869`: fallback used when `dword_5C3958 != 0` (followed by `emms`).
pub const SUB_548660_FALLBACK_EMPTY: u32 = 0x0056_4869;
/// `sub_564705`: fallback used when `dword_5C3958 == 0 && dword_5C3950 != 0`.
pub const SUB_548660_FALLBACK_MEMCPY: u32 = 0x0056_4705;
/// `sub_5649F1`: fallback used when both gate dwords are zero.
pub const SUB_548660_FALLBACK_FINAL: u32 = 0x0056_49F1;

/// Complete `sub_548660` (`0x00548660`).
///
/// Register inputs are `EAX = src`, `EDX = dst`, `EBX = len`.  The original
/// stores `ECX = dst` before any branch, so the fallback helpers receive
/// `(EAX = dst, EDX = src, ECX = dst, EBX = len)`.  When
/// `dst > src && dst < src + len` the copy runs backwards and the function
/// returns `src` (the final EAX after the decrement loop), not a boolean.
/// Every other shape selects one of three helper targets by the two gates.
pub fn sub_548660_upgrade(
    buffer: &mut [u8],
    src: u32,
    dst: u32,
    len: u32,
    flag_5c3958: bool,
    flag_5c3950: bool,
    mut fallback: impl FnMut(u32, u32, u32, u32, u32) -> i32,
) -> i32 {
    let end = src.wrapping_add(len);
    if dst > src && dst < end {
        let src_index = src as usize;
        let dst_index = dst as usize;
        for offset in (0..len as usize).rev() {
            buffer[dst_index + offset] = buffer[src_index + offset];
        }
        return src as i32;
    }
    let target = if flag_5c3958 {
        SUB_548660_FALLBACK_EMPTY
    } else if flag_5c3950 {
        SUB_548660_FALLBACK_MEMCPY
    } else {
        SUB_548660_FALLBACK_FINAL
    };
    fallback(target, dst, src, dst, len)
}

// ---------------------------------------------------------------------------
// 0x005493C0 - 16-byte stream descriptor kind dispatch
// ---------------------------------------------------------------------------

/// Base address of the 16-byte stream descriptor table (`byte_9E6DC0`).
pub const SUB_5493C0_TABLE_EA: u32 = 0x009E_6DC0;
/// Return value for kind bytes other than `0..=3`.
pub const SUB_5493C0_UNSUPPORTED: i32 = -7;

/// Complete `sub_5493C0` (`0x005493C0`).
///
/// `EAX = index`, `EDX = 0x009E6DC0 + 16 * index`, `BL = byte[EDX + 5]`.
/// Kinds `0..=2` call `sub_5656D4` with those registers, kind `3` calls the
/// handler pointer `dword_9E6DB8`, and every other kind returns `-7`
/// (`0xFFFFFFF9`) without calling anything.
pub fn sub_5493c0_upgrade(
    table: &[u8],
    index: u32,
    low: impl FnOnce(u32, u32, u32) -> i32,
    handler: impl FnOnce(u32, u32, u32) -> i32,
) -> i32 {
    let offset = (index as usize).wrapping_mul(16);
    let kind = table.get(offset + 5).copied().unwrap_or(0xFF);
    let row = SUB_5493C0_TABLE_EA.wrapping_add(offset as u32);
    match kind {
        0..=2 => low(index, row, u32::from(kind)),
        3 => handler(index, row, 3),
        _ => SUB_5493C0_UNSUPPORTED,
    }
}

// ---------------------------------------------------------------------------
// 0x00549F70 - stream message opcode dispatch
// ---------------------------------------------------------------------------

pub const SUB_549F70_SCD: u32 = 0x6C44_4353;
pub const SUB_549F70_SCH: u32 = 0x6C48_4353;
pub const SUB_549F70_SCE: u32 = 0x6C45_4353;
pub const SUB_549F70_SCC: u32 = 0x6C43_4353;
pub const SUB_549F70_HANDLER_SCD: u32 = 0x0054_9EE8;
pub const SUB_549F70_HANDLER_SCH: u32 = 0x0054_9DC4;
pub const SUB_549F70_HANDLER_SCE: u32 = 0x0054_9F58;
pub const SUB_549F70_HANDLER_SCC: u32 = 0x0054_9EB0;
pub const SUB_549F70_RELEASE: u32 = 0x0052_E200;

/// Complete `sub_549F70` (`0x00549F70`).
///
/// `EAX = a1` (stream object), `EDX = a2` (message).  The four known magics
/// call their handlers with `(EAX = a1, EDX = a2)`.  The default path loads
/// `EAX = *(a1 + 4)`, sets `ECX = 1` at entry and calls `sub_52E200`; that
/// callee preserves ECX with its `push ecx` / `pop ecx` prologue/epilogue,
/// so the real return value is `1`, not an undefined temporary.
pub fn sub_549f70_upgrade(
    a1: u32,
    a2: u32,
    magic: u32,
    stream_ptr: u32,
    mut handler: impl FnMut(u32, u32, u32) -> i32,
    mut release: impl FnMut(u32, u32, u32, u32),
) -> i32 {
    let target = match magic {
        SUB_549F70_SCD => Some(SUB_549F70_HANDLER_SCD),
        SUB_549F70_SCH => Some(SUB_549F70_HANDLER_SCH),
        SUB_549F70_SCE => Some(SUB_549F70_HANDLER_SCE),
        SUB_549F70_SCC => Some(SUB_549F70_HANDLER_SCC),
        _ => None,
    };
    if let Some(target) = target {
        return handler(target, a1, a2);
    }
    release(stream_ptr, a2, 1, magic);
    1
}

// ---------------------------------------------------------------------------
// 0x00551FF0 - two-level key table with optional handler callback
// ---------------------------------------------------------------------------

/// Complete `sub_551FF0` (`0x00551FF0`).
///
/// `sub_54DDC0` supplies the value and the low 16 bits are kept.  Values
/// below `0x100` index `byte_A11D3C`; larger values index `byte_A11B3C` at
/// `value >> 8` (the shared tail's `>= 0x10000` test is unreachable after
/// the `& 0xFFFF`).  A non-zero table byte selects `dword_A11C38[id]`; a
/// non-null entry is called and the function returns `0` in every non-zero
/// id case.  A zero table byte returns the original 16-bit value unchanged.
pub fn sub_551ff0_upgrade(
    value: u16,
    low_table: &[u8; 256],
    high_table: &[u8],
    handlers: &[Option<u32>],
    mut invoke: impl FnMut(u32),
) -> u32 {
    let id = if value >= 256 {
        high_table.get((value >> 8) as usize).copied().unwrap_or(0)
    } else {
        low_table[value as usize]
    };
    if id != 0 {
        if let Some(Some(target)) = handlers.get(id as usize) {
            invoke(*target);
        }
        return 0;
    }
    u32::from(value)
}

// ---------------------------------------------------------------------------
// 0x00552BD0 - initialise the identity word table once
// ---------------------------------------------------------------------------

/// Globals written by `sub_552BD0` (`dword_5C4460` count, `dword_5C4464`
/// buffer pointer; the buffer is modelled as the filled word vector).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub552bd0UpState {
    pub count: i32,
    pub buffer: Option<Vec<u32>>,
}

/// Complete `sub_552BD0` (`0x00552BD0`).
///
/// The function is idempotent: a non-null buffer returns the incoming EAX
/// count unchanged.  Otherwise a zero count becomes `400` (`0x190`), the
/// table allocator slot 5 is called with `EAX = count << 2`, and the buffer
/// is filled with `0..count-1`.  The real return value is the count after
/// the loop (`count`), or `0` for a non-positive requested count.
pub fn sub_552bd0_upgrade(
    state: &mut Sub552bd0UpState,
    requested: i32,
    mut alloc: impl FnMut(u32) -> Vec<u32>,
) -> i32 {
    if state.buffer.is_some() {
        return requested;
    }
    let count = if requested == 0 { 400 } else { requested };
    state.count = count;
    let bytes = (count as u32).wrapping_mul(4);
    let mut buffer = alloc(bytes);
    if count > 0 {
        for (index, word) in buffer.iter_mut().take(count as usize).enumerate() {
            *word = index as u32;
        }
    }
    state.buffer = Some(buffer);
    if count > 0 {
        count
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x00555410 / 0x00555490 / 0x00555510 - 32-byte pool free list
// ---------------------------------------------------------------------------

/// `sub_555410`: count and head before/after the pool growth.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub555410UpState {
    pub count: u32,
    pub head: Option<u32>,
}

/// One 32-byte node laid down by `sub_555410`; `magic` is at `+0x1C` and
/// `next` at `+0x18`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub555410UpNode {
    pub ea: u32,
    pub next: Option<u32>,
    pub magic: u32,
}

pub const SUB_555410_NODE_MAGIC: u32 = 0x4652_4545;
pub const SUB_555410_NODE_STRIDE: u32 = 32;

/// Complete `sub_555410` (`0x00555410`).
///
/// The allocator closure models `sub_56EE10(EAX = &size, ECX = old head)`:
/// it receives `(old_head, old_count * 32)` and returns `(rounded_size,
/// Some(new_base))` or `(size, None)` on failure.  On success the new count
/// is `rounded_size >> 5`, every new node gets the magic at `+0x1C`, the
/// first new node points at the old head and each later node points at its
/// predecessor.  `dword_5C4750` becomes the last node, while the return
/// value is the new base pointer.  On failure the old count is preserved
/// and the head becomes null.
pub fn sub_555410_upgrade(
    state: &mut Sub555410UpState,
    mut realloc: impl FnMut(Option<u32>, u32) -> (u32, Option<u32>),
) -> (u32, Vec<Sub555410UpNode>) {
    let old_head = state.head;
    let old_bytes = state.count.wrapping_mul(SUB_555410_NODE_STRIDE);
    let (rounded_bytes, base) = realloc(old_head, old_bytes);
    let Some(base) = base else {
        state.head = None;
        return (0, Vec::new());
    };
    let new_count = rounded_bytes >> 5;
    let mut nodes = Vec::new();
    if new_count > 0 {
        let mut previous = old_head;
        for index in 0..new_count {
            let ea = base.wrapping_add(index.wrapping_mul(SUB_555410_NODE_STRIDE));
            nodes.push(Sub555410UpNode {
                ea,
                next: previous,
                magic: SUB_555410_NODE_MAGIC,
            });
            previous = Some(ea);
        }
        state.head = previous;
    } else {
        state.head = old_head;
    }
    state.count = new_count;
    (base, nodes)
}

/// One node touched by `sub_555490`/`sub_555510`: the first 24 bytes are a
/// Windows critical section, the next dword is the next link and the last
/// dword is the pool magic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub555490UpNode {
    pub cs: [u8; 24],
    pub next: Option<usize>,
    pub magic: u32,
}

/// State used by `sub_555490` (pop and initialise a critical-section node).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub555490UpState {
    pub head: Option<usize>,
    pub nodes: Vec<Sub555490UpNode>,
}

/// Complete `sub_555490` (`0x00555490`).
///
/// The function takes no meaningful register input.  If `dword_9E6CA8` is
/// zero it calls `sub_546540` (modelled by `on_runtime_init`).  If the head
/// is null after that it calls `sub_555410` (`bootstrap`).  It then pops the
/// head, writes `head = node->next`, zeroes exactly the first `0x18` bytes
/// with `sub_547C8C(EAX = node, EDX = 0x18)` and calls
/// `InitializeCriticalSection(node)` before returning the node pointer.
/// The pop does **not** clear the `+0x18` next link or the `+0x1C` magic.
pub fn sub_555490_upgrade(
    state: &mut Sub555490UpState,
    runtime_ready: &mut bool,
    mut on_runtime_init: impl FnMut(&mut Sub555490UpState),
    mut bootstrap: impl FnMut(&mut Sub555490UpState),
    mut init_cs: impl FnMut(&mut [u8; 24]),
) -> Option<usize> {
    if !*runtime_ready {
        *runtime_ready = true;
        on_runtime_init(state);
    }
    if state.head.is_none() {
        bootstrap(state);
    }
    let index = state.head?;
    let next = state.nodes[index].next;
    state.head = next;
    let node = &mut state.nodes[index];
    node.cs.fill(0);
    init_cs(&mut node.cs);
    Some(index)
}

/// State used by `sub_555510` (release a critical-section node).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub555510UpState {
    pub head: Option<usize>,
    pub nodes: Vec<Sub555510UpNode>,
}

/// One node of the `sub_555510` free list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub555510UpNode {
    pub cs: [u8; 24],
    pub next: Option<usize>,
    pub magic: u32,
}

/// Complete `sub_555510` (`0x00555510`).
///
/// A null EAX returns null without touching the state.  Otherwise the
/// function first calls `DeleteCriticalSection(node)`, then reads the old
/// head `dword_5C4750`, writes the magic at `+0x1C`, stores `node` as the
/// new head, links `node->next` to the old head at `+0x18`, and returns the
/// old head (the final EAX value).
pub fn sub_555510_upgrade(
    state: &mut Sub555510UpState,
    index: Option<usize>,
    mut delete_cs: impl FnMut(usize),
) -> Option<usize> {
    let index = index?;
    delete_cs(index);
    let previous = state.head;
    state.nodes[index].magic = SUB_555410_NODE_MAGIC;
    state.head = Some(index);
    state.nodes[index].next = previous;
    previous
}

// ---------------------------------------------------------------------------
// 0x00534470 - clear 9x10 dword grid rows and zero the trailing global
// ---------------------------------------------------------------------------

/// Complete `sub_534470` (`0x00534470`).
///
/// The function calls `sub_469100` with `EDX = 0`; `start` is the EDX value
/// left by that call and `decode_eax` its EAX result.  For `start < 9` rows
/// `start..9` (`10` dwords each) are cleared, and EAX on return is `8` (the
/// last pre-increment row counter).  For `start >= 9` nothing is cleared and
/// the `sub_469100` EAX result is returned.  In every case `dword_8ADBFC` is
/// set to zero.
pub fn sub_534470_upgrade(
    mut device_query: impl FnMut(u32) -> (i32, u32),
    grid: &mut [u32; 90],
    tail_dword_8adbfc: &mut u32,
) -> i32 {
    let (decode_eax, start) = device_query(0);
    let result = if start < 9 {
        let first = start as usize * 10;
        grid[first..].fill(0);
        8
    } else {
        decode_eax
    };
    *tail_dword_8adbfc = 0;
    result
}

// ---------------------------------------------------------------------------
// 0x0053B040 - derive progress flags and submit them
// ---------------------------------------------------------------------------

/// Base of the 288-byte records used by `sub_53B040` (`dword_8AF090`).
pub const SUB_53B040_RECORD_BASE: u32 = 0x008A_F090;

/// Complete `sub_53B040` (`0x0053B040`).
///
/// With index zero both derived predicates are zero and `sub_4E5530` is not
/// called.  Otherwise the record is at `0x8AF090 + 288 * index`,
/// `used = sub_4E5530(record)` (through `used_query`), `nonempty` is the
/// signed test `field68 > 0`, and `behind` is the signed test
/// `field68 < used - 8` (the subtraction wraps before the signed compare).
/// The final call is `sub_45FE20(EAX = 0, EDX = nonempty, ECX = context,
/// EBX = behind)`, whose return value is returned unchanged.
pub fn sub_53b040_upgrade(
    index: u32,
    field68: i32,
    context_ea: u32,
    mut used_query: impl FnMut(u32) -> i32,
    mut submit: impl FnMut(i32, i32, u32, i32) -> i32,
) -> i32 {
    let (nonempty, behind) = if index == 0 {
        (0, 0)
    } else {
        let record = SUB_53B040_RECORD_BASE.wrapping_add(index.wrapping_mul(288));
        let used = used_query(record);
        (
            i32::from(field68 > 0),
            i32::from(field68 < used.wrapping_sub(8)),
        )
    };
    submit(0, nonempty, context_ea, behind)
}

// ---------------------------------------------------------------------------
// 0x0055F360 / 0x0055F580 / 0x005720D0 - timing defaults + tail contract
// ---------------------------------------------------------------------------

/// Fields at `a1[22..=25]` (`+0x2C`, `+0x2E`, `+0x30`, `+0x32`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub55f360UpFields {
    pub marker: u16,
    pub field23: u16,
    pub field24: u16,
    pub field25: u16,
}

pub const SUB_55F360_TABLE_FALSE: u32 = 0x005C_79F8;
pub const SUB_55F360_TABLE_TRUE: u32 = 0x005C_7A14;
pub const SUB_55F360_TAIL_TABLE: u32 = 0x005C_5ED8;
pub const SUB_55F580_TAIL_TABLE: u32 = 0x005C_5EF8;
pub const SUB_5720D0_TAIL_TABLE: u32 = 0x005C_57A4;

fn fill_55f_defaults(
    fields: Option<&mut Sub55f360UpFields>,
    rate: i32,
    divisors: [i32; 3],
    marker: u16,
) {
    if let Some(fields) = fields {
        if fields.field23 == 0 {
            fields.field23 = (rate / divisors[0]) as u16;
        }
        if fields.field24 == 0 {
            fields.field24 = (rate / divisors[1]) as u16;
        }
        if fields.field25 == 0 {
            fields.field25 = (rate / divisors[2]) as u16;
        }
        fields.marker = marker;
    }
}

fn timing_tail_table(flag: u8) -> u32 {
    if flag != 0 {
        SUB_55F360_TABLE_TRUE
    } else {
        SUB_55F360_TABLE_FALSE
    }
}

/// Complete `sub_55F360` (`0x0055F360`).
///
/// `EAX = a1` (fields or null), `BL = flag`.  Zero fields become `rate/16`,
/// `rate/4`, `rate/4` and the marker becomes `6`.  `dword_5C397C` is
/// rewritten with the same rate.  The tail call to `sub_557390` receives
/// `EAX = a1`, `EDX = 0x5C7A14 if flag != 0 else 0x5C79F8`, `EBX =
/// 0x5C5ED8`, and the stack argument is the zero-extended flag.  Its return
/// value is returned.
pub fn sub_55f360_upgrade(
    mut fields: Option<&mut Sub55f360UpFields>,
    rate: i32,
    flag: u8,
    mut tail: impl FnMut(Option<&mut Sub55f360UpFields>, u32, u32, u32) -> i32,
) -> i32 {
    fill_55f_defaults(fields.as_deref_mut(), rate, [16, 4, 4], 6);
    let table = timing_tail_table(flag);
    tail(
        fields.as_deref_mut(),
        table,
        SUB_55F360_TAIL_TABLE,
        u32::from(flag),
    )
}

/// Complete `sub_55F580` (`0x0055F580`).
///
/// Same entry contract as `sub_55F360`, with `rate/16`, `rate/10`, `rate/10`,
/// marker `3`, table `0x5C5EF8`, and shared table selection `0x5C7A14 /
/// 0x5C79F8`.
pub fn sub_55f580_upgrade(
    mut fields: Option<&mut Sub55f360UpFields>,
    rate: i32,
    flag: u8,
    mut tail: impl FnMut(Option<&mut Sub55f360UpFields>, u32, u32, u32) -> i32,
) -> i32 {
    fill_55f_defaults(fields.as_deref_mut(), rate, [16, 10, 10], 3);
    let table = timing_tail_table(flag);
    tail(
        fields.as_deref_mut(),
        table,
        SUB_55F580_TAIL_TABLE,
        u32::from(flag),
    )
}

/// Complete `sub_5720D0` (`0x005720D0`).
///
/// Unlike the other two timing helpers the fields pointer arrives in `EDX`
/// and the flag in `CL`; the tail still receives `EAX = fields`,
/// `EDX = table`, `EBX = 0x5C57A4`, and the flag as the stack argument.
/// Zero fields become `rate/30`, `rate/15`, `rate/15` and marker `0`.
pub fn sub_5720d0_upgrade(
    mut fields: Option<&mut Sub55f360UpFields>,
    rate: i32,
    flag: u8,
    mut tail: impl FnMut(Option<&mut Sub55f360UpFields>, u32, u32, u32) -> i32,
) -> i32 {
    fill_55f_defaults(fields.as_deref_mut(), rate, [30, 15, 15], 0);
    let table = timing_tail_table(flag);
    tail(
        fields.as_deref_mut(),
        table,
        SUB_5720D0_TAIL_TABLE,
        u32::from(flag),
    )
}

// ---------------------------------------------------------------------------
// 0x00552C30 - rebuild the identity table through allocator slots 6 and 5
// ---------------------------------------------------------------------------

/// Complete `sub_552C30` (`0x00552C30`).
///
/// `EAX = a1`, `EDX = a1` before slot 6 is called with `EAX = old buffer`.
/// Slot 6 returns the new count in `EDX`; slot 5 is then called with
/// `EAX = new_count * 4` and returns the buffer in `EAX`.  `dword_5C4460`
/// and `dword_5C4464` are set to those two results and the buffer is filled
/// with `0..new_count-1`.  The return value is `new_count` when positive
/// and `0` otherwise.
pub fn sub_552c30_upgrade(
    old_buffer: Option<u32>,
    a1: u32,
    mut prepare: impl FnMut(Option<u32>, u32) -> i32,
    mut alloc: impl FnMut(u32) -> Vec<u32>,
) -> (i32, Vec<u32>) {
    let count = prepare(old_buffer, a1);
    let bytes = (count as u32).wrapping_mul(4);
    let mut buffer = alloc(bytes);
    if count > 0 {
        for (index, word) in buffer.iter_mut().take(count as usize).enumerate() {
            *word = index as u32;
        }
    }
    let result = if count > 0 { count } else { 0 };
    (result, buffer)
}

// ---------------------------------------------------------------------------
// 0x0053E0B0 - rect argument computation and 16-bit return
// ---------------------------------------------------------------------------

/// Complete `sub_53E0B0` (`0x0053E0B0`).
///
/// Register/stack arguments for `sub_5378D0` are, in order:
/// `EAX = 96*a1 + 249`, `EDX = 90*a2 + 60 + a4`,
/// `ECX = 90*a2 + 60 + a3 + a4`, `EBX = 96*a1 + 345`, followed by four
/// stack values `0x13FFFFFF`.  The original return type is `__int16` (AX),
/// so only the low 16 bits of the callee result are returned.
pub fn sub_53e0b0_upgrade(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    mut call: impl FnMut([i32; 8]) -> i32,
) -> i16 {
    let top = a2.wrapping_mul(90).wrapping_add(60).wrapping_add(a4);
    let args = [
        a1.wrapping_mul(96).wrapping_add(249),
        top,
        a3.wrapping_add(top),
        a1.wrapping_mul(96).wrapping_add(345),
        0x13FF_FFFF,
        0x13FF_FFFF,
        0x13FF_FFFF,
        0x13FF_FFFF,
    ];
    call(args) as i16
}

// ---------------------------------------------------------------------------
// 0x00557550 - build the stack triple and call sub_56F9F0
// ---------------------------------------------------------------------------

/// Complete `sub_557550` (`0x00557550`).
///
/// Register inputs are `EAX = context`, `EDX = value`, `EBX = packed`.
/// The instruction stream stores a three-dword stack triple
/// `[packed & 0xFF000000, packed & 0x00FFFFFF, value]`, sets `EBX` to that
/// triple, `EDX = 1`, and calls `sub_56F9F0(EAX = context, EDX = 1,
/// EBX = &triple)`.  The decompiled C call is a register-attribution
/// artefact; the assembly is authoritative.
pub fn sub_557550_upgrade(
    context: u32,
    value: u32,
    packed: u32,
    mut dispatch: impl FnMut(u32, u32, [u32; 3]) -> i32,
) -> i32 {
    let triple = [packed & 0xFF00_0000, packed & 0x00FF_FFFF, value];
    dispatch(context, 1, triple)
}

// ---------------------------------------------------------------------------
// 0x00579530 - gain-clamped 15-bit sample scaling
// ---------------------------------------------------------------------------

/// Complete `sub_579530` (`0x00579530`).
///
/// `EAX` is the gain, not the sample.  The prologue copies it to `EDX`,
/// clamps values above `0x10000` to `0x10000`, and for negative gain executes
/// `xor edx, eax` (with `EDX == EAX`), producing zero gain.  It then calls
/// `sub_5474D8`, masks the sample with `0x7FFF`, subtracts `0x4000`,
/// multiplies by the clamped gain and arithmetic-shifts right by 14.
pub fn sub_579530_upgrade(gain: i32, mut next_sample: impl FnMut() -> i32) -> i32 {
    let effective_gain = if gain > 0x1_0000 {
        0x1_0000
    } else if gain < 0 {
        0
    } else {
        gain
    };
    let sample = next_sample() & 0x7FFF;
    effective_gain.wrapping_mul(sample - 0x4000) >> 14
}

// ---------------------------------------------------------------------------
// 0x00503F30 / 0x005192D0 - conditional release with EAX/ECX contract
// ---------------------------------------------------------------------------

/// Complete `sub_503F30` (`0x00503F30`).
///
/// A zero EAX returns zero without calling anything.  A non-zero EAX is
/// passed unchanged to `sub_545B30` in EAX while ECX is zeroed with
/// `xor ecx, ecx`; the callee's EAX result is returned unchanged.  The
/// decompiled `sub_545B30(0)` wording is an ECX/EAX attribution artefact.
pub fn sub_503f30_upgrade(a1: u32, mut release: impl FnMut(u32, u32) -> i32) -> i32 {
    if a1 != 0 {
        release(a1, 0)
    } else {
        0
    }
}

/// Complete `sub_5192D0` (`0x005192D0`); identical instruction shape to
/// `sub_503F30`: non-zero EAX is released through `sub_545B30(EAX = a1,
/// ECX = 0)` and the callee's EAX is returned.
pub fn sub_5192d0_upgrade(a1: u32, mut release: impl FnMut(u32, u32) -> i32) -> i32 {
    if a1 != 0 {
        release(a1, 0)
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x00557C30 - 48-byte name copy and socket send tail
// ---------------------------------------------------------------------------

/// Complete `sub_557C30` (`0x00557C30`).
///
/// `EAX = a1` (object/token), `EDX = name`, and `ECX = a1` is preserved
/// across `strncpy_` (which saves/restores ECX).  The copy gets destination
/// `a1 + 60`, source `name`, length `48`, stops at a NUL and zero-fills the
/// rest of the 48-byte field.  The tail `sub_557E40` receives
/// `EAX = *(a1 + 0x1C)` and `ECX = a1`; its return value is returned.
/// The decompiled `sub_557E40(a3)` hides the real field-28 load and the
/// overwritten incoming ECX.
pub fn sub_557c30_upgrade(
    field_48_bytes: &mut [u8],
    name: &[u8],
    socket_handle: u32,
    a1_token: u32,
    mut send: impl FnMut(u32, u32) -> i32,
) -> i32 {
    let field = &mut field_48_bytes[..48];
    field.fill(0);
    let length = name
        .iter()
        .position(|&byte| byte == 0)
        .unwrap_or(name.len())
        .min(48);
    field[..length].copy_from_slice(&name[..length]);
    send(socket_handle, a1_token)
}

// ---------------------------------------------------------------------------
// 0x00572230 - virtual call through +0x50 with EAX/EDX/ECX/EBX
// ---------------------------------------------------------------------------

/// Complete `sub_572230` (`0x00572230`).
///
/// `EAX = object`, `EDX = a2`.  The vtable is `*(object + 0x0C)`, the call
/// target is `*(vtable + 0x50)`, and the call receives
/// `EAX = *(object + 0x10)`, `EDX = 0`, `ECX = a2`, `EBX = 0x3C`.  The
/// decompiled `(a2, 0, a3)` argument list does not reflect those register
/// loads and the explicit `0x3C` in EBX.
pub fn sub_572230_upgrade(
    vtable: u32,
    field16: u32,
    a2: u32,
    mut call: impl FnMut(u32, u32, u32, u32, u32) -> i32,
) -> i32 {
    call(vtable.wrapping_add(0x50), field16, 0, a2, 0x3C)
}

// ---------------------------------------------------------------------------
// 0x0056E610 / 0x0056E630 - critical section at object + 0x18
// ---------------------------------------------------------------------------

/// Complete `sub_56E610` (`0x0056E610`).
///
/// `EDX = *(EAX + 0x18)` is pushed to `EnterCriticalSection`; EAX is then
/// zeroed with `xor eax, eax` and returned.  `object_fields[6]` is the
/// dword at byte offset 24.
pub fn sub_56e610_upgrade(object_fields: &[u32; 7], mut enter: impl FnMut(u32)) -> i32 {
    enter(object_fields[6]);
    0
}

/// Complete `sub_56E630` (`0x0056E630`).
///
/// `EDX = *(EAX + 0x18)` is pushed to `LeaveCriticalSection`; the function
/// has no return value.
pub fn sub_56e630_upgrade(object_fields: &[u32; 7], mut leave: impl FnMut(u32)) {
    leave(object_fields[6]);
}

// ---------------------------------------------------------------------------
// 0x00551990 / 0x00551E00 - hidden-register forwarding bridges
// ---------------------------------------------------------------------------

/// Complete `sub_551990` (`0x00551990`).
///
/// The bridge reads five globals: `EAX = dword_5C447C`, `EDX = dword_5C4480`,
/// `ECX = dword_5C4488 - dword_5C4480`, `EBX = dword_5C4484 - dword_5C447C`,
/// and pushes the original `a1` as the stack argument before calling
/// `sub_560630`.  Its EAX is returned unchanged.
pub fn sub_551990_upgrade(
    a1: u32,
    g_5c447c: u32,
    g_5c4480: u32,
    g_5c4484: u32,
    g_5c4488: u32,
    mut call: impl FnMut([u32; 5]) -> i32,
) -> i32 {
    let args = [
        g_5c447c,
        g_5c4480,
        g_5c4488.wrapping_sub(g_5c4480),
        g_5c4484.wrapping_sub(g_5c447c),
        a1,
    ];
    call(args)
}

/// Complete `sub_551E00` (`0x00551E00`).
///
/// `EAX = object` is passed to `sub_551D10` unchanged.  Before the call the
/// bridge derives `EBX = ((field12 << 4) as i32) >> 20` and
/// `EDX = ((field12 << 20) as i32) >> 20` from `*(object + 0x0C)`; ECX is
/// the caller's ECX untouched.  The callee's EAX result is returned.
pub fn sub_551e00_upgrade(
    object_ea: u32,
    field12: u32,
    ecx_passthrough: u32,
    mut call: impl FnMut(u32, u32, u32, u32, u32) -> i32,
) -> i32 {
    let edx = (field12.wrapping_shl(20) as i32 >> 20) as u32;
    let ebx = (field12.wrapping_shl(4) as i32 >> 20) as u32;
    call(0x0055_1D10, object_ea, edx, ebx, ecx_passthrough)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[test]
    fn upgrade11_sub_548660_overlap_return_and_fallback_registers() {
        let mut buffer = *b"ABCDEF";
        let result = sub_548660_upgrade(&mut buffer, 0, 2, 4, false, false, |_, _, _, _, _| {
            panic!("overlap path must not call a fallback")
        });
        assert_eq!(result, 0);
        assert_eq!(&buffer, b"ABABCD");

        let mut buffer = *b"ABCDEF";
        let seen = RefCell::new(Vec::new());
        let result = sub_548660_upgrade(&mut buffer, 0, 4, 4, true, true, |a, b, c, d, e| {
            seen.borrow_mut().push((a, b, c, d, e));
            0x1234
        });
        assert_eq!(result, 0x1234);
        assert_eq!(&buffer, b"ABCDEF");
        assert_eq!(*seen.borrow(), [(SUB_548660_FALLBACK_EMPTY, 4, 0, 4, 4)]);

        for (flag58, flag50, target) in [
            (false, true, SUB_548660_FALLBACK_MEMCPY),
            (false, false, SUB_548660_FALLBACK_FINAL),
        ] {
            let mut buffer = *b"ABCDEF";
            let seen = RefCell::new(None);
            let result =
                sub_548660_upgrade(&mut buffer, 4, 1, 2, flag58, flag50, |a, b, c, d, e| {
                    *seen.borrow_mut() = Some((a, b, c, d, e));
                    -3
                });
            assert_eq!(result, -3);
            assert_eq!(&buffer, b"ABCDEF");
            assert_eq!(*seen.borrow(), Some((target, 1, 4, 1, 2)));
        }

        let mut buffer = *b"ABCDEF";
        assert_eq!(
            sub_548660_upgrade(&mut buffer, 2, 2, 3, false, false, |_, _, _, _, _| 9),
            9
        );
        assert_eq!(&buffer, b"ABCDEF");
    }

    #[test]
    fn upgrade11_sub_5493c0_route_registers_and_unsupported_path() {
        let mut table = vec![0u8; 128];
        for (index, kind) in [(0usize, 0u8), (1, 1), (2, 2), (3, 3), (4, 4)] {
            table[index * 16 + 5] = kind;
        }
        table[5 * 16 + 5] = 9;
        for kind in 0..=2u32 {
            let seen = RefCell::new(Vec::new());
            let result = sub_5493c0_upgrade(
                &table,
                kind,
                |a, b, c| {
                    seen.borrow_mut().push((a, b, c));
                    10 + c as i32
                },
                |_, _, _| panic!("wrong route"),
            );
            assert_eq!(result, 10 + kind as i32);
            assert_eq!(
                *seen.borrow(),
                [(kind, SUB_5493C0_TABLE_EA + kind * 16, kind)]
            );
        }
        let seen = RefCell::new(None);
        let result = sub_5493c0_upgrade(
            &table,
            3,
            |_, _, _| panic!("wrong route"),
            |a, b, c| {
                *seen.borrow_mut() = Some((a, b, c));
                0x55
            },
        );
        assert_eq!(result, 0x55);
        assert_eq!(*seen.borrow(), Some((3, SUB_5493C0_TABLE_EA + 48, 3)));
        assert_eq!(
            sub_5493c0_upgrade(&table, 4, |_, _, _| panic!(), |_, _, _| panic!()),
            SUB_5493C0_UNSUPPORTED
        );
        assert_eq!(
            sub_5493c0_upgrade(&table, 5, |_, _, _| panic!(), |_, _, _| panic!()),
            SUB_5493C0_UNSUPPORTED
        );
    }

    #[test]
    fn upgrade11_sub_549f70_handlers_and_default_one() {
        for (magic, target) in [
            (SUB_549F70_SCD, SUB_549F70_HANDLER_SCD),
            (SUB_549F70_SCH, SUB_549F70_HANDLER_SCH),
            (SUB_549F70_SCE, SUB_549F70_HANDLER_SCE),
            (SUB_549F70_SCC, SUB_549F70_HANDLER_SCC),
        ] {
            let seen = RefCell::new(None);
            let result = sub_549f70_upgrade(
                0x1000,
                0x2000,
                magic,
                0x3000,
                |a, b, c| {
                    *seen.borrow_mut() = Some((a, b, c));
                    0x77
                },
                |_, _, _, _| panic!("known opcode must not release"),
            );
            assert_eq!(result, 0x77);
            assert_eq!(*seen.borrow(), Some((target, 0x1000, 0x2000)));
        }
        let seen = RefCell::new(None);
        let result = sub_549f70_upgrade(
            0x1000,
            0x2000,
            0x6C44_4352,
            0x3000,
            |_, _, _| panic!("unknown opcode must release"),
            |eax, edx, ecx, ebx| {
                *seen.borrow_mut() = Some((eax, edx, ecx, ebx));
            },
        );
        assert_eq!(result, 1);
        assert_eq!(*seen.borrow(), Some((0x3000, 0x2000, 1, 0x6C44_4352)));
    }

    #[test]
    fn upgrade11_sub_551ff0_table_ids_handlers_and_zero_id() {
        let mut low = [0u8; 256];
        let mut high = [0u8; 256];
        low[5] = 2;
        low[255] = 0;
        high[0x12] = 3;
        high[0xFF] = 7;
        let handlers = [None, None, Some(0x1234), Some(0x5678)];
        let invoked = RefCell::new(Vec::new());
        let result = sub_551ff0_upgrade(5, &low, &high, &handlers, |target| {
            invoked.borrow_mut().push(target);
        });
        assert_eq!(result, 0);
        assert_eq!(*invoked.borrow(), [0x1234]);

        let invoked = RefCell::new(Vec::new());
        let result = sub_551ff0_upgrade(0x1234, &low, &high, &handlers, |target| {
            invoked.borrow_mut().push(target);
        });
        assert_eq!(result, 0);
        assert_eq!(*invoked.borrow(), [0x5678]);

        let invoked = RefCell::new(Vec::new());
        assert_eq!(
            sub_551ff0_upgrade(7, &low, &high, &handlers, |target| {
                invoked.borrow_mut().push(target);
            }),
            7
        );
        assert!(invoked.borrow().is_empty());
        assert_eq!(
            sub_551ff0_upgrade(0xFF00, &low, &high, &handlers, |_| {}),
            0
        );
        // Non-zero id with a null handler slot still returns zero, silently.
        let handlers = [None, None, None, None];
        let mut calls = 0;
        assert_eq!(
            sub_551ff0_upgrade(5, &low, &high, &handlers, |_| calls += 1),
            0
        );
        assert_eq!(calls, 0);
    }

    #[test]
    fn upgrade11_sub_552bd0_returns_count_and_reuses_buffer() {
        let mut state = Sub552bd0UpState::default();
        let seen = RefCell::new(Vec::new());
        let result = sub_552bd0_upgrade(&mut state, 0, |bytes| {
            seen.borrow_mut().push(bytes);
            vec![0u32; (bytes / 4) as usize]
        });
        assert_eq!(result, 400);
        assert_eq!(*seen.borrow(), [1600]);
        assert_eq!(state.count, 400);
        let words = state.buffer.as_ref().unwrap();
        assert_eq!(words.len(), 400);
        assert_eq!(words[0], 0);
        assert_eq!(words[399], 399);

        // A populated buffer short-circuits and returns the input EAX.
        let seen = RefCell::new(Vec::new());
        let result = sub_552bd0_upgrade(&mut state, 7, |bytes| {
            seen.borrow_mut().push(bytes);
            Vec::new()
        });
        assert_eq!(result, 7);
        assert!(seen.borrow().is_empty());
        assert_eq!(state.count, 400);

        let mut state = Sub552bd0UpState::default();
        let result = sub_552bd0_upgrade(&mut state, 3, |bytes| {
            assert_eq!(bytes, 12);
            vec![0xFFFF_FFFF; 3]
        });
        assert_eq!(result, 3);
        assert_eq!(state.count, 3);
        assert_eq!(state.buffer.as_deref(), Some(&[0, 1, 2][..]));
    }

    #[test]
    fn upgrade11_sub_555410_growth_failure_and_zero_count() {
        let mut state = Sub555410UpState {
            count: 2,
            head: Some(0x100),
        };
        let seen = RefCell::new(Vec::new());
        let (ret, nodes) = sub_555410_upgrade(&mut state, |old_head, bytes| {
            seen.borrow_mut().push((old_head, bytes));
            (0x1000, Some(0x4000))
        });
        assert_eq!(*seen.borrow(), [(Some(0x100), 64)]);
        assert_eq!(ret, 0x4000);
        assert_eq!(state.count, 128);
        assert_eq!(nodes.len(), 128);
        assert_eq!(nodes[0].ea, 0x4000);
        assert_eq!(nodes[0].next, Some(0x100));
        assert_eq!(nodes[1].ea, 0x4020);
        assert_eq!(nodes[1].next, Some(0x4000));
        assert!(nodes.iter().all(|node| node.magic == SUB_555410_NODE_MAGIC));
        assert_eq!(state.head, Some(0x4000 + 127 * 32));

        let mut state = Sub555410UpState {
            count: 3,
            head: Some(0x200),
        };
        let (ret, nodes) = sub_555410_upgrade(&mut state, |_, bytes| {
            assert_eq!(bytes, 96);
            (100, None)
        });
        assert_eq!(ret, 0);
        assert!(nodes.is_empty());
        assert_eq!(state.count, 3);
        assert_eq!(state.head, None);

        // Zero rows on success preserves the old head, per 0x555470.
        let mut state = Sub555410UpState {
            count: 0,
            head: Some(0x300),
        };
        let (ret, nodes) = sub_555410_upgrade(&mut state, |old_head, bytes| {
            assert_eq!(old_head, Some(0x300));
            assert_eq!(bytes, 0);
            (0, Some(0x9000))
        });
        assert_eq!(ret, 0x9000);
        assert!(nodes.is_empty());
        assert_eq!(state.count, 0);
        assert_eq!(state.head, Some(0x300));
    }

    #[test]
    fn upgrade11_sub_555490_pop_zero_and_bootstrap_order() {
        let make_node = |next, magic| Sub555490UpNode {
            cs: [0xEE; 24],
            next,
            magic,
        };
        let mut state = Sub555490UpState {
            head: Some(2),
            nodes: vec![
                make_node(None, SUB_555410_NODE_MAGIC),
                make_node(Some(0), SUB_555410_NODE_MAGIC),
                make_node(Some(1), SUB_555410_NODE_MAGIC),
            ],
        };
        let mut ready = false;
        let events = RefCell::new(Vec::new());
        let result = sub_555490_upgrade(
            &mut state,
            &mut ready,
            |_| events.borrow_mut().push("runtime"),
            |_| events.borrow_mut().push("bootstrap"),
            |cs| {
                assert_eq!(*cs, [0u8; 24]);
                events.borrow_mut().push("init_cs");
                cs.fill(0xAA);
            },
        );
        assert_eq!(result, Some(2));
        assert!(ready);
        assert_eq!(*events.borrow(), ["runtime", "init_cs"]);
        assert_eq!(state.head, Some(1));
        assert_eq!(state.nodes[2].next, Some(1));
        assert_eq!(state.nodes[2].magic, SUB_555410_NODE_MAGIC);
        assert_eq!(state.nodes[2].cs, [0xAA; 24]);

        let mut state = Sub555490UpState {
            head: None,
            nodes: vec![make_node(None, SUB_555410_NODE_MAGIC)],
        };
        let mut ready = true;
        let events = RefCell::new(Vec::new());
        let result = sub_555490_upgrade(
            &mut state,
            &mut ready,
            |_| events.borrow_mut().push("runtime"),
            |state| {
                events.borrow_mut().push("bootstrap");
                state.head = Some(0);
            },
            |cs| {
                events.borrow_mut().push("init_cs");
                cs[0] = 1;
            },
        );
        assert_eq!(result, Some(0));
        assert_eq!(*events.borrow(), ["bootstrap", "init_cs"]);
        assert_eq!(state.head, None);
        assert_eq!(state.nodes[0].cs[0], 1);

        let mut state = Sub555490UpState {
            head: None,
            nodes: Vec::new(),
        };
        let mut ready = true;
        assert_eq!(
            sub_555490_upgrade(&mut state, &mut ready, |_| panic!(), |_| {}, |_| panic!(),),
            None
        );
    }

    #[test]
    fn upgrade11_sub_555510_release_link_and_return_old_head() {
        let node = |next, magic| Sub555510UpNode {
            cs: [0; 24],
            next,
            magic,
        };
        let mut state = Sub555510UpState {
            head: Some(1),
            nodes: vec![node(None, 0), node(None, 0), node(Some(0), 0)],
        };
        let deleted = RefCell::new(Vec::new());
        let result = sub_555510_upgrade(&mut state, Some(2), |index| {
            deleted.borrow_mut().push(index);
        });
        assert_eq!(result, Some(1));
        assert_eq!(*deleted.borrow(), [2]);
        assert_eq!(state.head, Some(2));
        assert_eq!(state.nodes[2].next, Some(1));
        assert_eq!(state.nodes[2].magic, SUB_555410_NODE_MAGIC);
        assert_eq!(state.nodes[2].cs, [0; 24]);

        let mut state = Sub555510UpState {
            head: None,
            nodes: vec![node(None, 0)],
        };
        let result = sub_555510_upgrade(&mut state, Some(0), |_| {});
        assert_eq!(result, None);
        assert_eq!(state.head, Some(0));
        assert_eq!(sub_555510_upgrade(&mut state, None, |_| panic!()), None);
        assert_eq!(state.head, Some(0));
    }

    #[test]
    fn upgrade11_sub_534470_clears_tail_and_returns_eight_or_query_eax() {
        let mut grid = [0xFFFF_FFFFu32; 90];
        let mut tail = 0x1234u32;
        let query = Cell::new(None);
        let result = sub_534470_upgrade(
            |edx| {
                query.set(Some(edx));
                (0x1234, 7)
            },
            &mut grid,
            &mut tail,
        );
        assert_eq!(result, 8);
        assert_eq!(query.get(), Some(0));
        assert_eq!(tail, 0);
        assert!(grid[..70].iter().all(|&word| word == 0xFFFF_FFFF));
        assert!(grid[70..].iter().all(|&word| word == 0));

        let mut grid = [0xAAAA_AAAAu32; 90];
        let mut tail = 9;
        let result = sub_534470_upgrade(|_| (0x55, 9), &mut grid, &mut tail);
        assert_eq!(result, 0x55);
        assert_eq!(tail, 0);
        assert!(grid.iter().all(|&word| word == 0xAAAA_AAAA));

        let mut grid = [0u32; 90];
        let mut tail = 1;
        assert_eq!(sub_534470_upgrade(|_| (0x66, 0), &mut grid, &mut tail), 8);
        assert_eq!(tail, 0);
        assert!(grid.iter().all(|&word| word == 0));
    }

    #[test]
    fn upgrade11_sub_53b040_signed_predicates_and_submit_contract() {
        let seen = RefCell::new(Vec::new());
        let result = sub_53b040_upgrade(
            0,
            100,
            0x8AF08C,
            |_| panic!("index zero must not query used"),
            |eax, edx, ecx, ebx| {
                seen.borrow_mut().push((eax, edx, ecx, ebx));
                0x77
            },
        );
        assert_eq!(result, 0x77);
        assert_eq!(*seen.borrow(), [(0, 0, 0x8AF08C, 0)]);

        for (index, field68, used, expected_nonempty, expected_behind) in [
            (1u32, 5i32, 13i32, 1i32, 0i32),
            (2, 5, 14, 1, 1),
            (3, 0, 100, 0, 1),
            (4, -1, 100, 0, 1),
            (5, 5, 0, 1, 0),
        ] {
            let used_seen = RefCell::new(None);
            let submit_seen = RefCell::new(None);
            let result = sub_53b040_upgrade(
                index,
                field68,
                0x7777,
                |record| {
                    *used_seen.borrow_mut() = Some(record);
                    used
                },
                |eax, edx, ecx, ebx| {
                    *submit_seen.borrow_mut() = Some((eax, edx, ecx, ebx));
                    0x1234
                },
            );
            assert_eq!(result, 0x1234);
            assert_eq!(
                *used_seen.borrow(),
                Some(SUB_53B040_RECORD_BASE + index * 288)
            );
            assert_eq!(
                *submit_seen.borrow(),
                Some((0, expected_nonempty, 0x7777, expected_behind))
            );
        }
    }

    #[test]
    fn upgrade11_timing_helpers_tail_registers_and_signed_rate() {
        let seen = RefCell::new(None);
        let mut fields = Sub55f360UpFields::default();
        let result = sub_55f360_upgrade(Some(&mut fields), 128, 0, |f, table, tail, flag| {
            *seen.borrow_mut() = Some((*f.as_deref().unwrap(), table, tail, flag));
            0x1234
        });
        assert_eq!(result, 0x1234);
        assert_eq!(fields.marker, 6);
        assert_eq!(
            *seen.borrow(),
            Some((
                Sub55f360UpFields {
                    marker: 6,
                    field23: 8,
                    field24: 32,
                    field25: 32,
                },
                SUB_55F360_TABLE_FALSE,
                SUB_55F360_TAIL_TABLE,
                0,
            ))
        );

        let seen = RefCell::new(None);
        let mut fields = Sub55f360UpFields {
            marker: 99,
            field23: 11,
            field24: 0,
            field25: 33,
        };
        let result = sub_55f360_upgrade(Some(&mut fields), -17, 1, |f, table, tail, flag| {
            *seen.borrow_mut() = Some((*f.as_deref().unwrap(), table, tail, flag));
            5
        });
        assert_eq!(result, 5);
        assert_eq!(
            fields,
            Sub55f360UpFields {
                marker: 6,
                field23: 11,
                field24: (-17i32 / 4) as u16,
                field25: 33,
            }
        );
        assert_eq!(
            *seen.borrow(),
            Some((fields, SUB_55F360_TABLE_TRUE, SUB_55F360_TAIL_TABLE, 1))
        );
        assert_eq!(
            sub_55f360_upgrade(None, 128, 0, |f, table, tail, flag| {
                assert!(f.is_none());
                assert_eq!(
                    (table, tail, flag),
                    (SUB_55F360_TABLE_FALSE, SUB_55F360_TAIL_TABLE, 0)
                );
                0x77
            }),
            0x77
        );
        // Signed division: -17 / 16 truncates toward zero and stores -1.
        let mut fields = Sub55f360UpFields::default();
        sub_55f360_upgrade(Some(&mut fields), -17, 0, |_, _, _, _| 0);
        assert_eq!(fields.field23, 0xFFFF);
        assert_eq!(fields.field24, (-17i32 / 4) as u16);

        let seen = RefCell::new(None);
        let mut fields = Sub55f360UpFields::default();
        let result = sub_55f580_upgrade(Some(&mut fields), 128, 0, |f, table, tail, flag| {
            *seen.borrow_mut() = Some((*f.as_deref().unwrap(), table, tail, flag));
            0x4321
        });
        assert_eq!(result, 0x4321);
        assert_eq!(
            *seen.borrow(),
            Some((
                Sub55f360UpFields {
                    marker: 3,
                    field23: 8,
                    field24: 12,
                    field25: 12,
                },
                SUB_55F360_TABLE_FALSE,
                SUB_55F580_TAIL_TABLE,
                0,
            ))
        );
        assert_eq!(fields.marker, 3);

        let seen = RefCell::new(None);
        let mut fields = Sub55f360UpFields::default();
        let result = sub_5720d0_upgrade(Some(&mut fields), 128, 1, |f, table, tail, flag| {
            *seen.borrow_mut() = Some((*f.as_deref().unwrap(), table, tail, flag));
            0x5678
        });
        assert_eq!(result, 0x5678);
        assert_eq!(fields.marker, 0);
        assert_eq!(fields.field23, 4);
        assert_eq!(fields.field24, 8);
        assert_eq!(fields.field25, 8);
        assert_eq!(
            *seen.borrow(),
            Some((fields, SUB_55F360_TABLE_TRUE, SUB_5720D0_TAIL_TABLE, 1))
        );
    }

    #[test]
    fn upgrade11_sub_552c30_two_slots_count_and_identity_fill() {
        let prepared = RefCell::new(Vec::new());
        let (result, buffer) = sub_552c30_upgrade(
            Some(0x1000),
            0x1234,
            |old, a1| {
                prepared.borrow_mut().push((old, a1));
                3
            },
            |bytes| {
                assert_eq!(bytes, 12);
                vec![0xFFFF_FFFF; 3]
            },
        );
        assert_eq!(result, 3);
        assert_eq!(*prepared.borrow(), [(Some(0x1000), 0x1234)]);
        assert_eq!(buffer, [0, 1, 2]);

        let (result, buffer) = sub_552c30_upgrade(
            None,
            7,
            |old, a1| {
                assert_eq!((old, a1), (None, 7));
                0
            },
            |bytes| {
                assert_eq!(bytes, 0);
                Vec::new()
            },
        );
        assert_eq!(result, 0);
        assert!(buffer.is_empty());

        let (result, buffer) = sub_552c30_upgrade(
            None,
            8,
            |_, _| -1,
            |bytes| {
                assert_eq!(bytes, 0xFFFF_FFFC);
                Vec::new()
            },
        );
        assert_eq!(result, 0);
        assert!(buffer.is_empty());
    }

    #[test]
    fn upgrade11_sub_53e0b0_rect_args_and_low_word_return() {
        let seen = RefCell::new(None);
        let result = sub_53e0b0_upgrade(2, 3, 5, 7, |args| {
            *seen.borrow_mut() = Some(args);
            0x1234_5678
        });
        assert_eq!(result, 0x5678);
        assert_eq!(
            *seen.borrow(),
            Some([
                441,
                337,
                342,
                537,
                0x13FF_FFFF,
                0x13FF_FFFF,
                0x13FF_FFFF,
                0x13FF_FFFF
            ])
        );
        assert_eq!(
            sub_53e0b0_upgrade(0, 0, 0, 0, |args| {
                assert_eq!(args[..4], [249, 60, 60, 345]);
                0x8000
            }),
            i16::MIN
        );
    }

    #[test]
    fn upgrade11_sub_557550_stack_triple_and_dispatch_context() {
        let seen = RefCell::new(None);
        let result = sub_557550_upgrade(0x826140, 0x1234, 0xDEAD_BEEF, |ctx, mode, triple| {
            *seen.borrow_mut() = Some((ctx, mode, triple));
            0x99
        });
        assert_eq!(result, 0x99);
        assert_eq!(
            *seen.borrow(),
            Some((0x826140, 1, [0xDE00_0000, 0x00AD_BEEF, 0x1234]))
        );
        assert_eq!(
            sub_557550_upgrade(0, 0, 0x00FF_FFFF, |ctx, mode, triple| {
                assert_eq!((ctx, mode, triple), (0, 1, [0, 0x00FF_FFFF, 0]));
                -5
            }),
            -5
        );
    }

    #[test]
    fn upgrade11_sub_579530_gain_clamp_and_negative_zeroing() {
        assert_eq!(sub_579530_upgrade(0x4000, || 0x4000), 0);
        assert_eq!(sub_579530_upgrade(0x4000, || 0x7FFF), 16383);
        assert_eq!(sub_579530_upgrade(0x4000, || 0), -16384);
        assert_eq!(sub_579530_upgrade(0x1_0000, || 0x7FFF), 65532);
        assert_eq!(sub_579530_upgrade(0x2_0000, || 0x7FFF), 65532);
        let calls = Cell::new(0);
        assert_eq!(
            sub_579530_upgrade(-1, || {
                calls.set(calls.get() + 1);
                0x7FFF
            }),
            0
        );
        assert_eq!(calls.get(), 1);
        assert_eq!(
            sub_579530_upgrade(-16384, || {
                calls.set(calls.get() + 1);
                0
            }),
            0
        );
        assert_eq!(calls.get(), 2);
        assert_eq!(sub_579530_upgrade(0x4000, || 0x1_8001), -16383);
        assert_eq!(sub_579530_upgrade(0x4000, || 0x1234_7FFF), 16383);
    }

    #[test]
    fn upgrade11_release_wrappers_pass_eax_with_zero_ecx() {
        let seen = RefCell::new(Vec::new());
        let result = sub_503f30_upgrade(7, |eax, ecx| {
            seen.borrow_mut().push((eax, ecx));
            0x1234
        });
        assert_eq!(result, 0x1234);
        assert_eq!(*seen.borrow(), [(7, 0)]);
        assert_eq!(
            sub_503f30_upgrade(0, |_, _| panic!("zero input must not call")),
            0
        );

        let seen = RefCell::new(Vec::new());
        let result = sub_5192d0_upgrade(9, |eax, ecx| {
            seen.borrow_mut().push((eax, ecx));
            -1
        });
        assert_eq!(result, -1);
        assert_eq!(*seen.borrow(), [(9, 0)]);
        assert_eq!(
            sub_5192d0_upgrade(0, |_, _| panic!("zero input must not call")),
            0
        );
    }

    #[test]
    fn upgrade11_sub_557c30_strncpy_semantics_and_socket_registers() {
        let long = [b'A'; 60];
        let mut field = [0xCCu8; 48];
        let seen = RefCell::new(None);
        let result = sub_557c30_upgrade(&mut field, &long, 0x55, 0x1234, |socket, token| {
            *seen.borrow_mut() = Some((socket, token));
            0x4321
        });
        assert_eq!(result, 0x4321);
        assert_eq!(field, [b'A'; 48]);
        assert_eq!(*seen.borrow(), Some((0x55, 0x1234)));

        let mut field = [0xCCu8; 48];
        let name = b"hi\0ignored";
        let result = sub_557c30_upgrade(&mut field, name, 0x66, 0x99, |socket, token| {
            assert_eq!((socket, token), (0x66, 0x99));
            -7
        });
        assert_eq!(result, -7);
        assert_eq!(&field[..3], b"hi\0");
        assert!(field[3..].iter().all(|&byte| byte == 0));

        let mut field = [0xCCu8; 48];
        sub_557c30_upgrade(&mut field, b"", 0, 0, |_, _| 0);
        assert!(field.iter().all(|&byte| byte == 0));
    }

    #[test]
    fn upgrade11_sub_572230_vcall_register_contract() {
        let seen = RefCell::new(None);
        let result = sub_572230_upgrade(0x2000, 0x99, 0x77, |target, eax, edx, ecx, ebx| {
            *seen.borrow_mut() = Some((target, eax, edx, ecx, ebx));
            18
        });
        assert_eq!(result, 18);
        assert_eq!(*seen.borrow(), Some((0x2050, 0x99, 0, 0x77, 0x3C)));
    }

    #[test]
    fn upgrade11_critical_section_bridges_load_object_plus_24() {
        let mut fields = [0u32; 7];
        fields[6] = 0x60;
        let seen = RefCell::new(Vec::new());
        assert_eq!(
            sub_56e610_upgrade(&fields, |ptr| seen.borrow_mut().push(ptr)),
            0
        );
        assert_eq!(*seen.borrow(), [0x60]);
        let mut fields = [0u32; 7];
        fields[6] = 0x70;
        let left = RefCell::new(Vec::new());
        sub_56e630_upgrade(&fields, |ptr| left.borrow_mut().push(ptr));
        assert_eq!(*left.borrow(), [0x70]);
    }

    #[test]
    fn upgrade11_sub_551990_and_sub_551e00_hidden_register_bridges() {
        let seen = RefCell::new(None);
        let result = sub_551990_upgrade(0x99, 0x100, 0x40, 0x200, 0x80, |args| {
            *seen.borrow_mut() = Some(args);
            0x88
        });
        assert_eq!(result, 0x88);
        assert_eq!(*seen.borrow(), Some([0x100, 0x40, 0x40, 0x100, 0x99]));
        assert_eq!(
            sub_551990_upgrade(1, 0, 0x10, 0, 0, |args| {
                assert_eq!(args, [0, 0x10, 0xFFFF_FFF0, 0, 1]);
                0
            }),
            0
        );

        let seen = RefCell::new(None);
        let result =
            sub_551e00_upgrade(0x4000, 0x1234_5678, 0xCAFE, |target, eax, edx, ebx, ecx| {
                *seen.borrow_mut() = Some((target, eax, edx, ebx, ecx));
                0x77
            });
        assert_eq!(result, 0x77);
        assert_eq!(
            *seen.borrow(),
            Some((0x0055_1D10, 0x4000, 0x678, 0x234, 0xCAFE))
        );

        let seen = RefCell::new(None);
        assert_eq!(
            sub_551e00_upgrade(0x4000, 0x1234_5A78, 0xCAFE, |target, eax, edx, ebx, ecx| {
                *seen.borrow_mut() = Some((target, eax, edx, ebx, ecx));
                0x77
            }),
            0x77
        );
        assert_eq!(
            *seen.borrow(),
            Some((0x0055_1D10, 0x4000, 0xFFFF_FA78, 0x234, 0xCAFE))
        );
    }
}
