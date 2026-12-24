//! Complete retail models for 25 partial ledger rows at or above `0x004D0000`.
//!
//! Each model was re-derived from the x86 instruction stream of its retail
//! function and from the decompiled C listing.  The models preserve the branch
//! tree, field offsets, literal constants, call order and callback arguments of
//! the original; each function has a fresh test below.

#![allow(dead_code, clippy::too_many_arguments)]

use std::collections::BTreeMap;

fn read_u16(bytes: &[u8], off: usize) -> u16 {
    bytes
        .get(off..off + 2)
        .and_then(|s| s.try_into().ok())
        .map(u16::from_le_bytes)
        .unwrap_or(0)
}

fn read_u32(bytes: &[u8], off: usize) -> u32 {
    bytes
        .get(off..off + 4)
        .and_then(|s| s.try_into().ok())
        .map(u32::from_le_bytes)
        .unwrap_or(0)
}

// ---------------------------------------------------------------------------
// 0x004E8A30 - consume elapsed milliseconds from a queued timeline
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub4e8a30Call {
    SetMode(i32),
    StartFrame,
    Effect(i32, i32),
    Upload(u32, u32),
    SelectTexture(u32),
    Quad(u32, u32),
    Present,
    EndFrame,
    Fallback,
}

#[derive(Clone, Debug, Default)]
pub struct Sub4e8a30State {
    /// `dword_81EB4C`: number of queued entries.
    pub count: i32,
    /// `dword_81EB54` view: entry `n` starts at index `2 + 2*n`.
    pub timeline: Vec<i32>,
    /// `dword_81EB50`.
    pub step_count: i32,
    /// `dword_81EB58`.
    pub accumulated: i32,
    /// `dword_81EB48`.
    pub limit: i32,
    /// `dword_81EB44 != 0`: draw the tiled frame.
    pub has_frame: bool,
    pub grid_w: i32,
    pub grid_h: i32,
    pub effect_arg: i32,
    pub texture_cells: Vec<u32>,
    pub target_ptr: u32,
}

/// `sub_4E8A30`: returns 0 when the queue is empty or `a1` is before the first
/// start, otherwise finds the last entry whose start is `<= a1`, draws the
/// tiled frame (if `dword_81EB44 != 0`) or calls the fallback, accumulates the
/// delta, compacts the queue by the consumed entries and returns 1.
pub fn sub_4e8a30_upgrade(
    state: &mut Sub4e8a30State,
    a1: i32,
    emit: &mut dyn FnMut(Sub4e8a30Call),
) -> i32 {
    if state.count == 0 {
        return 0;
    }
    let first_start = state.timeline.get(2).copied().unwrap_or(0);
    if a1 < first_start {
        return 0;
    }
    let mut i = 1i32;
    while i < state.count
        && a1
            >= state
                .timeline
                .get((2 + 2 * i) as usize)
                .copied()
                .unwrap_or(i32::MAX)
    {
        i += 1;
    }
    if state.has_frame {
        emit(Sub4e8a30Call::SetMode(2));
        emit(Sub4e8a30Call::StartFrame);
        for j in 0..state.grid_h {
            for k in 0..state.grid_w {
                let cell = (10 * j + k).max(0) as usize;
                let texture = state.texture_cells.get(cell).copied().unwrap_or(0);
                emit(Sub4e8a30Call::Effect(state.effect_arg, 0));
                emit(Sub4e8a30Call::Upload(texture, state.target_ptr));
                emit(Sub4e8a30Call::SelectTexture(texture));
                emit(Sub4e8a30Call::Quad(j as u32, k as u32));
            }
        }
        emit(Sub4e8a30Call::Present);
        emit(Sub4e8a30Call::EndFrame);
    } else {
        emit(Sub4e8a30Call::Fallback);
    }
    let entry = (2 * i) as usize;
    state.accumulated = state
        .accumulated
        .wrapping_add(a1 - state.timeline.get(entry).copied().unwrap_or(0));
    if let Some(slot) = state.timeline.get_mut(0) {
        *slot = slot.wrapping_add(i - 1);
    }
    state.step_count = state.step_count.wrapping_add(1);
    let shift_count = (state.limit - i).max(0) as usize;
    for m in 0..shift_count {
        let src2 = (2 * i as usize) + 2 * m + 2;
        let dst = 2 * m + 2;
        if src2 + 1 >= state.timeline.len() {
            break;
        }
        let saved = state.timeline[dst + 1];
        state.timeline[dst] = state.timeline[src2];
        state.timeline[dst + 1] = state.timeline[src2 + 1];
        state.timeline[src2 + 1] = saved;
    }
    state.count -= i;
    1
}

// ---------------------------------------------------------------------------
// 0x004EE950 - scale one colour lane by an alpha/fade factor
// ---------------------------------------------------------------------------

/// `sub_4EE950`: when the destination enable byte (`dst[3]`) is non-zero,
/// computes `dst[2] / (255 - src[3])` (or `dst[2]` when `src[3] == 255`),
/// multiplies the third input lane, rounds it to nearest, clamps above 255,
/// puts the result into a temporary BGRX record, calls `sub_4EE210`, then
/// stores the returned bytes in reversed order (`dst[2], dst[1], dst[0]`).
/// Returns the destination record unchanged when `dst[3] == 0`.
pub fn sub_4ee950_upgrade(
    dst: &mut [u8; 4],
    src: [u8; 4],
    mut convert: impl FnMut([u8; 4]) -> [u8; 4],
) -> [u8; 4] {
    if dst[3] == 0 {
        return *dst;
    }
    let mut scale = dst[2] as f32;
    if src[3] != 0xff {
        scale /= 255.0 - src[3] as f32;
    }
    let mut scaled = ((src[2] as f32) * scale).round() as i64;
    if scaled > 255 {
        scaled = 255;
    }
    let input = [src[0], src[1], scaled as u8, src[3]];
    let out = convert(input);
    dst[2] = out[0];
    dst[1] = out[1];
    dst[0] = out[2];
    *dst
}

// ---------------------------------------------------------------------------
// 0x004EFF50 - copy a chain of 132-byte records into the aligned arena
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct Sub4eff50SourceNode {
    /// 33 dwords: `words[0]` is the next pointer, `words[2..5]` are payload
    /// pointers in the source record.
    pub words: [u32; 33],
    pub payload: [[u8; 32]; 3],
}

#[derive(Clone, Debug, Default)]
pub struct Sub4eff50Arena {
    /// `dword_828FD0`.
    pub base: u32,
    /// `dword_828FD4`.
    pub capacity: u32,
    /// `dword_828FD8`.
    pub cursor: u32,
    pub bytes: Vec<u8>,
    pub overflows: u32,
}

fn arena_put_u32(arena: &mut Sub4eff50Arena, addr: u32, value: u32) {
    let idx = addr.wrapping_sub(arena.base) as usize;
    if let Some(slot) = arena.bytes.get_mut(idx..idx + 4) {
        slot.copy_from_slice(&value.to_le_bytes());
    }
}

fn arena_put_bytes(arena: &mut Sub4eff50Arena, addr: u32, src: &[u8]) {
    let idx = addr.wrapping_sub(arena.base) as usize;
    if let Some(slot) = arena.bytes.get_mut(idx..idx + src.len()) {
        slot.copy_from_slice(src);
    }
}

fn arena_read_u32(arena: &Sub4eff50Arena, addr: u32) -> u32 {
    let idx = addr.wrapping_sub(arena.base) as usize;
    read_u32(&arena.bytes, idx)
}

/// `sub_4EFF50`: optionally clears `*dword_823C98`, walks the linked list at
/// `dword_823C94`, copies each 132-byte record into the arena at the current
/// cursor (advance 291, clear the low five alignment bits), checks capacity,
/// links the copied records, rewrites payload pointers to the three inline
/// 32-byte copies and returns `(first, last)`.
pub fn sub_4eff50_upgrade(
    clear_target: &mut u32,
    clear_enabled: bool,
    head: u32,
    nodes: &BTreeMap<u32, Sub4eff50SourceNode>,
    arena: &mut Sub4eff50Arena,
    mut on_overflow: impl FnMut(),
) -> (u32, u32) {
    if clear_enabled {
        *clear_target = 0;
    }
    let mut first = 0u32;
    let mut last = 0u32;
    let mut node = head;
    let mut guard = 0usize;
    while node != 0 && guard < 1_000_000 {
        let Some(source) = nodes.get(&node) else {
            break;
        };
        let dst = arena.cursor;
        let next = arena.cursor.wrapping_add(291) & !0x1f;
        arena.cursor = next;
        if next.wrapping_sub(arena.base) > arena.capacity {
            arena.overflows += 1;
            on_overflow();
        }
        for (index, word) in source.words.iter().enumerate() {
            arena_put_u32(arena, dst.wrapping_add(4 * index as u32), *word);
        }
        if first == 0 {
            first = dst;
        } else {
            arena_put_u32(arena, last, dst);
        }
        last = dst;
        for payload_index in 0..3 {
            let pointer = dst.wrapping_add(132 + 32 * payload_index as u32);
            arena_put_u32(
                arena,
                dst.wrapping_add(8 + 4 * payload_index as u32),
                pointer,
            );
            arena_put_bytes(arena, pointer, &source.payload[payload_index]);
        }
        node = source.words[0];
        guard += 1;
    }
    (first, last)
}

// ---------------------------------------------------------------------------
// 0x004F3FC0 - facing score
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct Sub4f3fc0Inputs {
    pub mode: i32,
    /// `a1+0xb0` three-float vector.
    pub scale: [f32; 3],
    /// `a1+0x34`, `a1+0x40`, `a1+0x4c`: three axes.
    pub axes: [[f32; 3]; 3],
    /// `a1+0x90`, `a1+0x94`, `a1+0x98`.
    pub weights: [f32; 3],
    /// `a1+8`, `a1+12`, `a1+16`.
    pub position: [f32; 3],
    /// `a1+0xc8`, `a1+0xcc`, `a1+0xd0`.
    pub origin: [f32; 3],
    /// Global three-float vector at `0x8256FC`.
    pub facing_ref: [f32; 3],
    /// Five pairwise scores used by the `mode == 2` branch (`sub_4F52C0`).
    pub min_five: [f32; 5],
}

fn sub_4f3fc0_dot(a: &[f32; 3], b: &[f32; 3]) -> f32 {
    // `sub_5470C0` adds the z term first, then y, then x.
    a[2] * b[2] + a[1] * b[1] + a[0] * b[0]
}

/// `sub_4F3FC0`: mode 2 returns the minimum of the five `sub_4F51A0` scores.
/// Otherwise dots the three axes with `scale`, scales each by its weight,
/// negates positive values (a positive dot contributes `-1 * value`), adds a
/// fourth dot of `position - origin` against the global reference vector, and
/// returns the f32 result.
pub fn sub_4f3fc0_upgrade(input: &Sub4f3fc0Inputs) -> f32 {
    if input.mode == 2 {
        let mut minimum = input.min_five[0];
        for value in &input.min_five[1..] {
            if *value < minimum {
                minimum = *value;
            }
        }
        return minimum;
    }
    let d0 = sub_4f3fc0_dot(&input.scale, &input.axes[0]) * input.weights[0];
    let d1 = sub_4f3fc0_dot(&input.scale, &input.axes[1]) * input.weights[1];
    let d2 = sub_4f3fc0_dot(&input.scale, &input.axes[2]) * input.weights[2];
    let s0 = if d0 >= 0.0 { -1.0f32 } else { 1.0f32 };
    let s1 = if d1 >= 0.0 { -1.0f32 } else { 1.0f32 };
    let s2 = if d2 >= 0.0 { -1.0f32 } else { 1.0f32 };
    let delta = [
        input.position[0] - input.origin[0],
        input.position[1] - input.origin[1],
        input.position[2] - input.origin[2],
    ];
    let fourth = sub_4f3fc0_dot(&delta, &input.facing_ref);
    s1 * d1 + s0 * d0 + s2 * d2 + fourth
}

// ---------------------------------------------------------------------------
// 0x00503040 - tokenize a scratch copy of the input and parse f32 values
// ---------------------------------------------------------------------------

fn sub_503040_is_delimiter(byte: u8) -> bool {
    matches!(byte, b',' | b' ' | b'\t' | b'\n' | b'\r')
}

/// `sub_503040`: copies `a1` to a local scratch buffer, runs the first
/// `strtok` with `", \t\n\r"` and subsequent ones with the empty token,
/// converts each token with `sscanf("%f")` into `out` up to `limit` values.
/// Returns 0 only when exactly `limit` values were parsed; returns 1 on a
/// failed conversion or when input runs out early.  `a4` only reaches a dead
/// local (`a4+1`) and does not influence the result.
pub fn sub_503040_upgrade(out: &mut Vec<f32>, input: &str, limit: usize) -> i32 {
    let bytes = input.as_bytes();
    let mut tokens: Vec<&str> = Vec::new();
    let mut start = 0usize;
    for (index, byte) in bytes.iter().enumerate() {
        if sub_503040_is_delimiter(*byte) {
            if index > start {
                tokens.push(std::str::from_utf8(&bytes[start..index]).unwrap_or("bad"));
            }
            start = index + 1;
        }
    }
    if bytes.len() > start {
        tokens.push(std::str::from_utf8(&bytes[start..]).unwrap_or("bad"));
    }
    let mut remaining = limit;
    for token in tokens {
        if remaining == 0 {
            break;
        }
        match token.parse::<f32>() {
            Ok(value) => {
                out.push(value);
                remaining -= 1;
            }
            Err(_) => return 1,
        }
    }
    if remaining == 0 {
        0
    } else {
        1
    }
}

// ---------------------------------------------------------------------------
// 0x005032B0 - copy the fixed init block or descriptor-driven overlays
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub5032b0Record {
    /// Terminator when zero.
    pub pointer: u32,
    /// `word_5BD418[10*i] == 1` selects the second source for the copy.
    pub second_source: u16,
    /// `dword_5BD41C[5*i]` destination/source offset.
    pub offset: u32,
    /// Signed word at +12: index into `dword_5BD3FC`.
    pub size_index: i16,
    /// Signed word at +14: multiplier.
    pub count: i16,
    /// `word_5BD424[10*i] == 0` gates the first copy.
    pub gate: u16,
}

/// `sub_5032B0`: with `a2 != 0` copies the 1124-byte init block and returns
/// 1124.  With `a2 == 0` walks 20-byte records until a zero pointer, copies
/// `size_table[size_index] * count` bytes from `init_a + offset` only when
/// the gate word is zero, replaces them from `init_b + offset` when the
/// second-source word is one, and returns `5 * record_count` at the terminator.
pub fn sub_5032b0_upgrade(
    dst: Option<&mut [u8]>,
    init_a: &[u8],
    init_b: &[u8],
    records: &[Sub5032b0Record],
    size_table: &[u32],
    a2: i32,
) -> i32 {
    let Some(dst) = dst else {
        return 0;
    };
    if a2 != 0 {
        let len = 1124usize.min(dst.len());
        dst[..len].copy_from_slice(&init_a[..len]);
        return 1124;
    }
    let mut index = 0usize;
    loop {
        let Some(record) = records.get(index) else {
            break;
        };
        if record.pointer == 0 {
            break;
        }
        if record.gate == 0 {
            let size = size_table
                .get(record.size_index.max(0) as usize)
                .copied()
                .unwrap_or(0) as usize;
            let length = size.wrapping_mul(record.count.max(0) as usize);
            let off = record.offset as usize;
            if off <= dst.len() && length <= dst.len() - off {
                if off <= init_a.len() && length <= init_a.len() - off {
                    dst[off..off + length].copy_from_slice(&init_a[off..off + length]);
                }
                if record.second_source == 1 && off <= init_b.len() && length <= init_b.len() - off
                {
                    dst[off..off + length].copy_from_slice(&init_b[off..off + length]);
                }
            }
        }
        index += 1;
    }
    (5 * index) as i32
}

// ---------------------------------------------------------------------------
// 0x005061F0 - text scroll step with conditional notifications
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub5061f0Event {
    Measure(i32),
    Notify(i32),
    WatchTarget,
    LowerGlobal(i32),
    Sync534620,
    Sync536110,
}

#[derive(Clone, Debug, Default)]
pub struct Sub5061f0State {
    pub word_5be930: i16,
    pub dword_8288c0: i32,
    pub word_104: u16,
    /// `**(_WORD **)(a1+124) != 0`.
    pub flag_124: bool,
    /// High word of `unk_5B926C` shifted into the low half (`>> 16`).
    pub unk_5b926c_high: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct Sub5061f0Script {
    pub measure_130: i32,
    pub gate_first: bool,
    pub gate_second: bool,
    pub extra_check: bool,
}

/// `sub_5061F0`: stores `measure(130) - 181`, optionally re-measures and
/// notifies `-16231995`, notifies `-535886542` when any of the three guard
/// conditions holds, calls the extra action when `sub_4EC990` succeeds,
/// calls `sub_4AA380(unk_5B926C >> 16)` when the second gate fails, then
/// always syncs (`sub_534620`, `sub_536110`) and returns `a2`.
pub fn sub_5061f0_upgrade(
    state: &mut Sub5061f0State,
    script: &Sub5061f0Script,
    a2: i32,
    events: &mut Vec<Sub5061f0Event>,
) -> i32 {
    events.push(Sub5061f0Event::Measure(130));
    state.word_5be930 = (script.measure_130 - 181) as i16;
    if script.gate_first {
        events.push(Sub5061f0Event::Measure(130));
        events.push(Sub5061f0Event::Notify(-16231995));
    }
    if state.word_104 == 0 || state.flag_124 || state.dword_8288c0 != 0 {
        events.push(Sub5061f0Event::Notify(-535886542));
    }
    if script.extra_check {
        events.push(Sub5061f0Event::WatchTarget);
    }
    if !script.gate_second {
        events.push(Sub5061f0Event::LowerGlobal(state.unk_5b926c_high));
    }
    events.push(Sub5061f0Event::Sync534620);
    events.push(Sub5061f0Event::Sync536110);
    a2
}

// ---------------------------------------------------------------------------
// 0x00519140 - launch the registry-configured helper with a /leave suffix
// ---------------------------------------------------------------------------

/// `sub_519140`: opens HKLM `...\App Paths\roger.exe`; on failure returns that
/// status.  Queries the default value (260-byte buffer) and on failure returns
/// the query status.  Otherwise appends the literal `" /leave"` at the first
/// NUL byte (`aLeave_0` at 0x59EABD) and calls WinExec(command, 4).
pub fn sub_519140_upgrade(
    mut open_key: impl FnMut() -> u32,
    mut query_value: impl FnMut() -> (u32, Vec<u8>),
    mut win_exec: impl FnMut(&str, u32) -> u32,
) -> u32 {
    let opened = open_key();
    if opened != 0 {
        return opened;
    }
    let (status, data) = query_value();
    if status != 0 {
        return status;
    }
    let end = data
        .iter()
        .position(|&byte| byte == 0)
        .unwrap_or(data.len());
    let mut command = String::from_utf8_lossy(&data[..end]).into_owned();
    command.push_str(" /leave");
    win_exec(&command, 4)
}

// ---------------------------------------------------------------------------
// 0x0051BA30 - reset the race globals and execute the fixed sync sequence
// ---------------------------------------------------------------------------

pub const SUB_51BA30_CALL_SEQUENCE: [u32; 26] = [
    0x46f5e0, 0x508b80, 0x44efe0, 0x460ca0, 0x5223f0, 0x431730, 0x41d3b0, 0x4012f0, 0x4194b0,
    0x4182f0, 0x4013b0, 0x405630, 0x410270, 0x40b1e0, 0x40a1a0, 0x408400, 0x414590, 0x4168d0,
    0x40cd20, 0x4392c0, 0x4e4d70, 0x526af0, 0x5115c0, 0x52adf0, 0x4275d0, 0x4c0170,
];

#[derive(Clone, Debug, Default)]
pub struct Sub51ba30State {
    pub dword_853b14: u32,
    pub dword_853b24: u32,
    pub dword_853b28: u32,
    pub dword_853b2c: u32,
    pub dword_853b30: u32,
    pub dword_853b34: u32,
    pub dword_853b58: u32,
    pub dword_853b5c: u32,
    pub dword_853b1c: u32,
    pub dword_7c4d24: u32,
    pub dword_7c4d28: u32,
    pub dword_7c4d2c: u32,
    pub dword_7c4be4: u32,
    pub dword_7c4be8: u32,
    pub dword_81a9b8: u32,
    pub dword_853b68: u32,
}

/// `sub_51BA30`: if `dword_853B14 != 0`, calls 0x4DE980 and stores the returned
/// `ecx` value back; zeroes seven globals; copies `dword_7C4D24` into
/// `dword_7C4D28`, sets `dword_7C4D2C = 1`, clears `dword_853B1C`, clears
/// `dword_7C4BE8` only when `dword_7C4BE4 == 0`; then calls the fixed
/// 26-address sequence and finally copies `dword_81A9B8` to `dword_853B68`
/// and returns it.
pub fn sub_51ba30_upgrade(
    state: &mut Sub51ba30State,
    mut unwind_4de980: impl FnMut() -> u32,
    calls: &mut Vec<u32>,
) -> u32 {
    if state.dword_853b14 != 0 {
        calls.push(0x4de980);
        state.dword_853b14 = unwind_4de980();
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
    calls.extend_from_slice(&SUB_51BA30_CALL_SEQUENCE);
    state.dword_853b68 = state.dword_81a9b8;
    state.dword_81a9b8
}

// ---------------------------------------------------------------------------
// 0x0051BB50 - shutdown/release sequence
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct Sub51bb50State {
    pub dword_853b14: u32,
    pub dword_853b94: u32,
    pub dword_853b90: u32,
}

/// `sub_51BB50`: optional 0x4DE980 call when `dword_853B14 != 0` (its returned
/// `ecx` is stored back), then 0x4C6660, 0x4C0210, 0x5211A0, 0x44F0E0,
/// 0x508C20, 0x5224E0, 0x430410, 0x460D30, 0x41D550, 0x4E4D90, 0x526AD0;
/// releases `dword_853B94` through 0x5192D0 and clears it; same for
/// `dword_853B90`; then 0x511730, 0x51BB40 and returns the result of 0x4694D0.
pub fn sub_51bb50_upgrade(
    state: &mut Sub51bb50State,
    mut unwind_4de980: impl FnMut() -> u32,
    mut finish_4694d0: impl FnMut() -> u32,
    calls: &mut Vec<(u32, u32)>,
) -> u32 {
    if state.dword_853b14 != 0 {
        calls.push((0x4de980, 0));
        state.dword_853b14 = unwind_4de980();
    }
    for address in [
        0x4c6660u32,
        0x4c0210,
        0x5211a0,
        0x44f0e0,
        0x508c20,
        0x5224e0,
        0x430410,
        0x460d30,
        0x41d550,
        0x4e4d90,
        0x526ad0,
    ] {
        calls.push((address, 0));
    }
    calls.push((0x5192d0, state.dword_853b94));
    state.dword_853b94 = 0;
    calls.push((0x5192d0, state.dword_853b90));
    state.dword_853b90 = 0;
    calls.push((0x511730, 0));
    calls.push((0x51bb40, 0));
    calls.push((0x4694d0, 0));
    finish_4694d0()
}

// ---------------------------------------------------------------------------
// 0x0052B100 - speed/distance milestone tracking
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct Sub52b100State {
    /// Byte read at `a1+0x1F8`.
    pub flags_504: u8,
    pub dword_684: i32,
    /// Float bits at `a1+0x43C` compared as signed integers.
    pub speed: f32,
    /// The three floats at `a1+0x434`; scaled by `0x3D000000` (0.03125).
    pub displacement: [f32; 3],
    /// `a1+0x258`: timestamp base.
    pub reference_tick: i32,
    pub mark_604: i32,
    pub mark_608: i32,
    pub mark_612: i32,
    pub mark_616: i32,
    /// `a1+0x2A0`: accumulated distance.
    pub distance: f32,
    pub mark_620: i32,
    pub mark_624: i32,
    pub mark_628: i32,
    pub mark_632: i32,
    /// `dword_853B5C`, the current simulation tick.
    pub tick: i32,
}

/// `sub_52B100`: the `a1+0x1F8 & 2` path calls `sub_52B360` and returns; the
/// `a1+0x2AC != 0` path returns.  With `|speed| >= 0.5` four speed milestones
/// fire at float bit patterns `0x41D651EC`, `0x41DDE76D`, `0x42328F5C`,
/// `0x4231851F`; distance adds the length of `displacement * 0.03125`, and
/// four distance milestones fire at `0x43C92666`, `0x43C80000`, `0x44C9299A`,
/// `0x447A0000`.  Each first hit writes `tick - reference_tick`.  Below the
/// 0.5 gate, only `reference_tick` is reset to the current tick.
pub fn sub_52b100_upgrade(state: &mut Sub52b100State, mut speed_effect: impl FnMut()) {
    if state.flags_504 & 2 != 0 {
        speed_effect();
        return;
    }
    if state.dword_684 != 0 {
        return;
    }
    if state.speed.abs() < 0.5 {
        state.reference_tick = state.tick;
        return;
    }
    let delta = state.tick.wrapping_sub(state.reference_tick);
    let bits = state.speed.to_bits() as i32;
    for (threshold, mark) in [
        (0x41d651ecu32, &mut state.mark_604),
        (0x41dde76du32, &mut state.mark_608),
        (0x42328f5cu32, &mut state.mark_612),
        (0x4231851fu32, &mut state.mark_616),
    ] {
        if bits >= threshold as i32 && *mark == 0 {
            *mark = delta;
        }
    }
    let scaled = [
        state.displacement[0] * 0.03125,
        state.displacement[1] * 0.03125,
        state.displacement[2] * 0.03125,
    ];
    let length = (scaled[1] * scaled[1] + scaled[0] * scaled[0] + scaled[2] * scaled[2]).sqrt();
    state.distance += length;
    for (threshold, mark) in [
        (f32::from_bits(0x43c92666), &mut state.mark_620),
        (f32::from_bits(0x43c80000), &mut state.mark_624),
        (f32::from_bits(0x44c9299a), &mut state.mark_628),
        (f32::from_bits(0x447a0000), &mut state.mark_632),
    ] {
        if state.distance >= threshold && *mark == 0 {
            *mark = delta;
        }
    }
}

// ---------------------------------------------------------------------------
// 0x0052F310 - text layout metrics
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct Sub52f310Layout {
    pub field_0c: u16,
    pub field_0e: u16,
    pub field_1c: i32,
    pub field_26: u16,
    pub field_28: u16,
    pub field_2a: u16,
    pub field_2c: u16,
    pub field_60: i32,
    pub field_62: u16,
    pub field_64: u16,
}

/// `sub_52F310`: sets `+40 = +12 + 11`, `+38 = +14`, `+42 = +98`,
/// `+44 = 20`; calls `sub_47F320(a1+28, &out, a2)` to obtain a zero-terminated
/// i16 table; starts `+100` at 40 and for every nonzero table value calls
/// `sub_530080(signed value)` then `sub_49F240`, and keeps
/// `max(signed16(measured + 20), signed16(+100))`; finally, when at least one
/// entry existed, `+100 = (i32 at +96 >> 16) / count` (truncated); returns 0.
pub fn sub_52f310_upgrade(
    layout: &mut Sub52f310Layout,
    a2: i32,
    mut table: impl FnMut(i32, i32) -> Vec<i16>,
    mut format_number: impl FnMut(i16) -> String,
    mut measure_text: impl FnMut(&str) -> i32,
) -> i32 {
    layout.field_28 = layout.field_0c.wrapping_add(11);
    layout.field_26 = layout.field_0e;
    layout.field_2a = layout.field_62;
    layout.field_2c = 20;
    let values = table(layout.field_1c, a2);
    layout.field_64 = 40;
    let mut count = 0usize;
    loop {
        let token = values.get(count).copied().unwrap_or(0);
        if token == 0 {
            break;
        }
        let text = format_number(token);
        let measured = measure_text(&text);
        let candidate = (measured + 20) as i16;
        if candidate > layout.field_64 as i16 {
            layout.field_64 = (measured + 20) as u16;
        }
        count += 1;
    }
    if count > 0 {
        layout.field_64 = ((layout.field_60 >> 16) / count as i32) as u16;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x0052F560 - pick the 320/640 ffn resource and initialise its context
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub enum Sub52f560Call {
    Prepare,
    Prefix,
    Load(String),
    CreateContext,
    Setup(u32, i32),
    Draw(u32, f32, f32, f32, f32),
}

#[derive(Clone, Debug, Default)]
pub struct Sub52f560State {
    pub dword_5c3998: i32,
    pub dword_853a98: i32,
    pub dword_853a9c: i32,
    pub dword_898b2c: i32,
    pub dword_89a340: u32,
    pub dword_89a33c: u32,
    pub dword_5b2bb0: u32,
}

#[derive(Clone, Debug)]
pub struct Sub52f560Script {
    pub prefix: String,
    pub load_result: u32,
    pub created_ctx: u32,
}

/// `sub_52F560`: saves `dword_5C3998`, sets it to 16, calls `sub_52F4F0`,
/// builds `"%s320.ffn"` and sets `dword_898B2C = 1` when
/// `dword_853A98 < 400`, otherwise `"%s640.ffn"` and 0; calls `sub_548540`
/// with the filename and `0x10`; when nonzero sets `dword_89A33C` from
/// `sub_5522A0`; subtracts `0x20000` from `dword_5B2BB0`; calls
/// `sub_552550(ctx, 6)`, then `sub_552AA0(ctx, 0.0, 0.0, f32(853A98),
/// f32(853A9C))`, restores the saved word and returns it.
pub fn sub_52f560_upgrade(
    state: &mut Sub52f560State,
    script: &Sub52f560Script,
    calls: &mut Vec<Sub52f560Call>,
) -> i32 {
    let saved = state.dword_5c3998;
    state.dword_5c3998 = 16;
    calls.push(Sub52f560Call::Prepare);
    calls.push(Sub52f560Call::Prefix);
    let suffix = if state.dword_853a98 < 400 {
        state.dword_898b2c = 1;
        "320.ffn"
    } else {
        state.dword_898b2c = 0;
        "640.ffn"
    };
    let filename = format!("{}{}", script.prefix, suffix);
    calls.push(Sub52f560Call::Load(filename.clone()));
    state.dword_89a340 = script.load_result;
    if state.dword_89a340 != 0 {
        calls.push(Sub52f560Call::CreateContext);
        state.dword_89a33c = script.created_ctx;
    }
    state.dword_5b2bb0 = state.dword_5b2bb0.wrapping_sub(0x20000);
    calls.push(Sub52f560Call::Setup(state.dword_89a33c, 6));
    calls.push(Sub52f560Call::Draw(
        state.dword_89a33c,
        0.0,
        0.0,
        state.dword_853a98 as f32,
        state.dword_853a9c as f32,
    ));
    state.dword_5c3998 = saved;
    saved
}

// ---------------------------------------------------------------------------
// 0x0054516F - emit one indented timing line and clear the timing record
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct Sub54516fRecord {
    pub address: u32,
    pub name: String,
}

#[derive(Clone, Debug, Default)]
pub struct Sub54516fState {
    /// `dword_5C38B4 != 0` gates the whole timing/log path.
    pub gate: bool,
    /// `dword_5C38B8`: leading spaces, decremented after each record.
    pub indent: i32,
    pub start_hi: u32,
    pub start_lo: u32,
    pub record_address: u32,
}

/// `sub_54516F`: when `dword_5C38B4 == 0`, returns the low dword of `__rdtsc`
/// and does nothing else.  Otherwise reads the record pointer from `a1-4`,
/// copies its length-prefixed name, computes `now - start` as a 64-bit
/// difference, opens `a2` through `fopen_`; on success writes `indent` single
/// spaces, then `"%s  %lX%lX\n"` (uppercase hex, high then low), closes the
/// file.  Always decrements `dword_5C38B8`, clears `*record`, and returns the
/// value from the record-pointer register (`ecx` in the assembly).
pub fn sub_54516f_upgrade(
    state: &mut Sub54516fState,
    record: &mut Option<Sub54516fRecord>,
    path: &str,
    now: u64,
    mut open: impl FnMut(&str) -> Option<u32>,
    mut write: impl FnMut(u32, &str),
    mut close: impl FnMut(u32),
) -> u32 {
    if !state.gate {
        return now as u32;
    }
    let elapsed = now.wrapping_sub(((state.start_hi as u64) << 32) | state.start_lo as u64);
    let name = record
        .as_ref()
        .map(|entry| entry.name.clone())
        .unwrap_or_default();
    if let Some(handle) = open(path) {
        for _ in 0..state.indent.max(0) {
            write(handle, " ");
        }
        write(
            handle,
            &format!(
                "{}  {:X}{:X}\n",
                name,
                (elapsed >> 32) as u32,
                elapsed as u32
            ),
        );
        close(handle);
    }
    state.indent -= 1;
    *record = None;
    state.record_address
}

// ---------------------------------------------------------------------------
// 0x00506100 - scroll a list position by 20 towards its limit
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct Sub506100State {
    pub state_present: bool,
    /// Value read through the pointer at `a1+132`.
    pub state_value: i32,
    /// `**(_WORD **)(a1+124) != 0`: use the unsigned downward branch.
    pub flag: bool,
    /// `a1+12`: current scroll position.
    pub scroll: u16,
    /// `a1+106`: target limit.
    pub limit: u16,
    /// Global `word_5BE930` (loaded at entry and written back unchanged).
    pub word_5be930: i16,
    /// Global `dword_8288C0` cleared when the limit is reached.
    pub dword_8288c0: i32,
    /// Low 16 bits of the `a1` pointer (returned when the state is non-one).
    pub self_low16: u16,
    /// Low 16 bits of the `a1+132` pointer (returned when it is null).
    pub pointer_low16: u16,
}

/// `sub_506100`: reads `*state_ptr` (`a1+132`) and `flag_ptr` (`a1+124`).
/// Only state value 1 moves `a1+12`: with the flag set it adds 20 while
/// unsigned `scroll < limit`, clamps above to limit, and clears
/// `dword_8288C0` on equality; without the flag it subtracts 20 while signed
/// `scroll > word_5BE930`, clamps below to that word, and clears on equality.
/// Returns low 16 of eax: the state value (or the pointer when the state
/// pointer is null), or the `a1` pointer low word when the state value is 1.
/// `word_5BE930` is written back unchanged.
pub fn sub_506100_upgrade(state: &mut Sub506100State) -> u16 {
    let saved = state.word_5be930;
    let result = if !state.state_present {
        state.pointer_low16
    } else if state.state_value == 1 {
        state.self_low16
    } else {
        state.state_value as u16
    };
    if state.state_present && state.state_value == 1 {
        if state.flag {
            if state.scroll < state.limit {
                state.scroll = state.scroll.wrapping_add(20);
            }
            if state.scroll > state.limit {
                state.scroll = state.limit;
            }
            if state.scroll == state.limit {
                state.dword_8288c0 = 0;
            }
        } else {
            if (state.scroll as i16) > saved {
                state.scroll = state.scroll.wrapping_sub(20);
            }
            if (state.scroll as i16) < saved {
                state.scroll = saved as u16;
            }
            if state.scroll == saved as u16 {
                state.dword_8288c0 = 0;
            }
        }
    }
    state.word_5be930 = saved;
    result
}

// ---------------------------------------------------------------------------
// 0x00510400 - build a 0x900-byte request record and dispatch it
// ---------------------------------------------------------------------------

/// `sub_510400`: zeroes the 0x8F0-byte buffer, copies the 15-byte string
/// `"NFS High Stakes"` (at 0x59E50B) to its start, stores word 1 at +0x40,
/// dword `a1` at +0x44, word 13 at +0x48; for indexes 0..=12 stores the
/// sequence 1..=13 as words at +0x4E and clears 13 dwords at +0x90; stores
/// 0 at +0x8F8 and 1 at +0x8FC, then calls the function pointer at 0x825EF8
/// with (buffer, 0x510560, 0) and returns its result.
pub fn sub_510400_upgrade(
    a1: i32,
    name: &str,
    out: &mut [u8],
    mut invoke: impl FnMut(&[u8]) -> i32,
) -> i32 {
    let zero_end = 0x8f0usize.min(out.len());
    out[..zero_end].fill(0);
    let name_bytes = name.as_bytes();
    let copy_len = name_bytes.len().min(out.len().saturating_sub(1));
    out[..copy_len].copy_from_slice(&name_bytes[..copy_len]);
    if copy_len < out.len() {
        out[copy_len] = 0;
    }
    if out.len() >= 0x900 {
        out[0x40..0x42].copy_from_slice(&1u16.to_le_bytes());
        out[0x44..0x48].copy_from_slice(&(a1 as u32).to_le_bytes());
        out[0x48..0x4a].copy_from_slice(&13u16.to_le_bytes());
        for index in 0..13usize {
            let word = (index + 1) as u16;
            out[0x4e + 2 * index..0x50 + 2 * index].copy_from_slice(&word.to_le_bytes());
            out[0x90 + 4 * index..0x94 + 4 * index].fill(0);
        }
        out[0x8f8..0x8fc].fill(0);
        out[0x8fc..0x900].copy_from_slice(&1u32.to_le_bytes());
    }
    invoke(out)
}

// ---------------------------------------------------------------------------
// 0x00559580 - resolve a host name into a sockaddr_in
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub559580Addr {
    pub family: u16,
    pub port_network: u16,
    pub address: [u8; 4],
}

/// `sub_559580`: returns `None` for a null/empty host or one ending in `.`.
/// Otherwise zeroes the 20-byte socket address, sets family 2, tries
/// `inet_addr(host)` first (a non-`-1` result is stored at +4); on failure
/// calls `gethostbyname` and copies `min(hostent.h_addrtype >> 16, 4)` bytes
/// from `h_addr_list[0]` to +4.  On success stores `htons(a4)` when the
/// explicit port is non-zero, otherwise `htons(*default_port)`, and returns 1.
pub fn sub_559580_upgrade(
    default_port: u16,
    host: Option<&str>,
    explicit_port: Option<u16>,
    mut inet_addr: impl FnMut(&str) -> Option<u32>,
    mut resolve: impl FnMut(&str) -> Option<([u8; 4], usize)>,
) -> Option<Sub559580Addr> {
    let host = host?;
    if host.is_empty() || host.ends_with('.') {
        return None;
    }
    let mut address = [0u8; 4];
    if let Some(raw) = inet_addr(host) {
        address = raw.to_le_bytes();
    } else {
        let (resolved, length) = resolve(host)?;
        let copy_len = length.min(4);
        address[..copy_len].copy_from_slice(&resolved[..copy_len]);
    }
    let port = match explicit_port {
        Some(value) if value != 0 => value,
        _ => default_port,
    };
    Some(Sub559580Addr {
        family: 2,
        port_network: port.to_be(),
        address,
    })
}

// ---------------------------------------------------------------------------
// 0x005756D0 - reap two overlapped operations under one critical section
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct Sub5756d0State {
    /// `a1+8 != 0`: first operation active.
    pub flag_8: i32,
    /// `a1+4`: handle passed to GetOverlappedResult.
    pub handle_4: u32,
    /// `a1+16`: accumulated byte count.
    pub total_16: i32,
    /// `a1+40`: first context handed to `sub_5469F0`.
    pub ctx_40: u32,
    /// `a1+556 != 0`: second operation active.
    pub flag_556: i32,
    /// `a1+564`: remaining byte count.
    pub total_564: i32,
    /// `a1+560`: wrapping ring offset masked by 0x1FF.
    pub offset_560: u16,
    /// `a1+588`: second context handed to `sub_5469F0`.
    pub ctx_588: u32,
}

/// `sub_5756D0`: enters the critical section; for each of the two slots
/// (`flag +8` / context `+40`, overlapped at `+24`; `flag +556` / context
/// `+588`, overlapped at `+572`) when active and accepted by `sub_5469F0`,
/// calls `GetOverlappedResult(handle, slot, &n, false)`.  On success it adds
/// `n` to `+16` (first) or subtracts it from `+564` and advances the `+560`
/// ring offset by `n & 0x1FF` (second) and clears the active flag; on failure
/// it stores `GetLastError() == 997`.  Returns with the critical section
/// released in every path.
pub fn sub_5756d0_upgrade(
    state: &mut Sub5756d0State,
    mut context_valid: impl FnMut(u32) -> bool,
    mut overlapped_result: impl FnMut(u32, u32) -> Result<u32, u32>,
    ops: &mut Vec<&'static str>,
) {
    ops.push("enter");
    if state.flag_8 != 0 && context_valid(state.ctx_40) {
        match overlapped_result(state.handle_4, 24) {
            Ok(n) => {
                if n != 0 {
                    state.total_16 = state.total_16.wrapping_add(n as i32);
                }
                state.flag_8 = 0;
            }
            Err(error) => state.flag_8 = i32::from(error == 997),
        }
    }
    if state.flag_556 != 0 && context_valid(state.ctx_588) {
        match overlapped_result(state.handle_4, 572) {
            Ok(n) => {
                if n != 0 {
                    state.total_564 = state.total_564.wrapping_sub(n as i32);
                    state.offset_560 = ((n as u16).wrapping_add(state.offset_560)) & 0x1ff;
                }
                state.flag_556 = 0;
                ops.push("leave");
            }
            Err(error) => {
                state.flag_556 = i32::from(error == 997);
                ops.push("leave");
            }
        }
    } else {
        ops.push("leave");
    }
}

// ---------------------------------------------------------------------------
// 0x0054B680 - update the word at +96 in the matching slot group
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub54b680Record {
    /// Dword at +0 must be non-negative for the group scan.
    pub handle: i32,
    /// Byte at +12 must be 1 for the group scan.
    pub kind_byte12: u8,
    /// Byte at +55: group id.
    pub group_byte55: u8,
    /// Word at +96: value to update.
    pub word_96: u16,
    /// Word at +98: argument passed on to `sub_567DA0`.
    pub word_98: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub54b680Op {
    Lock,
    Unlock,
    Notify(u16),
}

#[derive(Clone, Debug, Default)]
pub struct Sub54b680State {
    /// `byte_9EF370`.
    pub enabled: bool,
    /// Returned by `sub_564F18`; negative aborts with -8.
    pub slot_index: i32,
    pub records: Vec<Sub54b680Record>,
}

/// `sub_54B680`: if `byte_9EF370 == 0` returns -10 without locking.  Otherwise
/// locks; a negative `sub_564F18` result unlocks and returns -8.  When the
/// selected record's byte +55 is non-zero it scans all records for the same
/// group with byte +12 == 1 and dword +0 >= 0, updating word +96 (and
/// notifying with word +98) until one already equals `a2`; otherwise it updates
/// only the selected record.  Always unlocks and returns 0.
pub fn sub_54b680_upgrade(state: &mut Sub54b680State, a2: u16, ops: &mut Vec<Sub54b680Op>) -> i32 {
    if !state.enabled {
        return -10;
    }
    ops.push(Sub54b680Op::Lock);
    if state.slot_index < 0 {
        ops.push(Sub54b680Op::Unlock);
        return -8;
    }
    let selected = state.slot_index as usize;
    let group = state
        .records
        .get(selected)
        .map(|record| record.group_byte55)
        .unwrap_or(0);
    if group != 0 {
        for record in state.records.iter_mut().take(32) {
            if record.group_byte55 == group && record.kind_byte12 == 1 && record.handle >= 0 {
                if record.word_96 == a2 {
                    break;
                }
                record.word_96 = a2;
                ops.push(Sub54b680Op::Notify(record.word_98));
            }
        }
        ops.push(Sub54b680Op::Unlock);
        return 0;
    }
    if let Some(record) = state.records.get_mut(selected) {
        if record.word_96 != a2 {
            record.word_96 = a2;
            ops.push(Sub54b680Op::Notify(record.word_98));
        }
    }
    ops.push(Sub54b680Op::Unlock);
    0
}

// ---------------------------------------------------------------------------
// 0x005575B0 - poll a session object and release the owner reference
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct Sub5575b0State {
    pub a1_present: bool,
    /// `a1[5] != 0`.
    pub slot5_nonzero: bool,
    /// `a1[2] != 0`.
    pub slot2_present: bool,
    /// Dword at `object + 16` tested after a successful poll.
    pub object_flag16: bool,
    /// `a1[13] != 0`.
    pub slot13_nonzero: bool,
    /// Global `dword_5C5798`.
    pub refcount: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct Sub5575b0Script {
    pub indirect_result: i32,
    pub message_wait_result: bool,
}

/// `sub_5575B0`: only when `a1 != 0 && a1[5] != 0 && a1[2] != 0` calls the
/// indirect function at `a1[2]+20`; a non-zero result with a non-zero flag at
/// `a1[2]+16` decrements `dword_5C5798` and, if it was 1, takes the critical
/// section, calls `sub_556320(sub_557370)`, and leaves it.  `a1[13] != 0`
/// calls `sub_56F900`.  Outside all that, `sub_5467E0(0)` success calls
/// `sub_54A790`.  Returns the indirect result (0 when not called).
pub fn sub_5575b0_upgrade(
    state: &mut Sub5575b0State,
    script: &Sub5575b0Script,
    ops: &mut Vec<&'static str>,
) -> i32 {
    let mut result = 0;
    if state.a1_present && state.slot5_nonzero && state.slot2_present {
        ops.push("indirect");
        result = script.indirect_result;
        if result != 0 && state.object_flag16 && state.refcount != 0 {
            let old = state.refcount;
            state.refcount -= 1;
            if old == 1 {
                ops.push("lock");
                ops.push("unregister_557370");
                ops.push("unlock");
            }
        }
        if state.slot13_nonzero {
            ops.push("free13");
        }
    }
    if script.message_wait_result {
        ops.push("pump");
    }
    result
}

// ---------------------------------------------------------------------------
// 0x0055D730 - one-time initialisation of the 104-byte and 48-byte pools
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct Sub55d730State {
    pub dword_9edaf0: u32,
    pub dword_9edaf4: u32,
    pub dword_9edb14: u32,
    pub dword_9edb18: i32,
}

#[derive(Clone, Debug)]
pub struct Sub55d730Script {
    pub first_alloc: u32,
    pub second_alloc: u32,
    pub lock_object: u32,
}

/// `sub_55D730`: no-op returning 1 when `dword_9EDAF0 != 0`.  Otherwise picks
/// `count = a1 == 0 ? 64 : a1`, calls `sub_566DA0(count)`, `sub_56DE80`
/// twice, allocates `104*count` bytes (`dword_9EDAF0`), calls `sub_547C8C`,
/// allocates `48*count` bytes (`dword_9EDAF4`), calls `sub_547C8C`, links
/// `count` 48-byte chunks with `sub_56DF30(ptr, ptr)`, stores
/// `sub_555490()` into `dword_9EDB14`, sets `dword_9EDB18 = -1`, registers
/// `sub_55D650` through `atexit`, and returns 1.
pub fn sub_55d730_upgrade(
    state: &mut Sub55d730State,
    a1: u32,
    script: &Sub55d730Script,
    calls: &mut Vec<(u32, u32)>,
) -> i32 {
    if state.dword_9edaf0 != 0 {
        return 1;
    }
    let count = if a1 == 0 { 64 } else { a1 };
    calls.push((0x566da0, count));
    calls.push((0x56de80, 0));
    calls.push((0x56de80, 0));
    calls.push((0x56ee10, 104u32.wrapping_mul(count)));
    state.dword_9edaf0 = script.first_alloc;
    calls.push((0x547c8c, 0));
    calls.push((0x56ee10, 48u32.wrapping_mul(count)));
    state.dword_9edaf4 = script.second_alloc;
    calls.push((0x547c8c, 0));
    for index in 0..count {
        calls.push((
            0x56df30,
            script.second_alloc.wrapping_add(48u32.wrapping_mul(index)),
        ));
    }
    calls.push((0x555490, 0));
    state.dword_9edb14 = script.lock_object;
    state.dword_9edb18 = -1;
    calls.push((0x55d650, 0));
    1
}

// ---------------------------------------------------------------------------
// 0x0055E6C0 - line/modem shutdown with error markers
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub55e6c0Error {
    LineCloseFailed,
    ClosingModemHandle,
    LineShutdownFailed,
}

#[derive(Clone, Debug, Default)]
pub struct Sub55e6c0State {
    pub dword_9eeb74: u32,
    pub dword_9eeb60: u32,
    pub dword_9eeb68: u32,
    /// Dword at `dword_9EEB68 + 60`.
    pub object_68_plus60: i32,
    pub dword_9eeb7c: u32,
    pub dword_9eeb6c: u32,
    pub dword_9eeb80: u32,
    pub dword_9eeb64: i32,
    /// The dwords at `dword_9EEB80 + 4 + 8*i` (one per slot).
    pub children: Vec<u32>,
    pub dword_9eeb54: u32,
    pub error: Option<Sub55e6c0Error>,
}

#[derive(Clone, Copy, Debug)]
pub struct Sub55e6c0Script {
    pub line_close_probe: bool,
    pub close_handle_ok: bool,
    pub shutdown_result: i32,
}

/// `sub_55E6C0`: sleeps 1000, releases `9EEB74`; probes `9EEB60` with
/// `sub_58A041` and records the line-close error marker when non-zero; when
/// `9EEB68` is null or its +60 dword is -1 closes `9EEB7C` with CloseHandle
/// (recording the closing error marker on failure), otherwise calls
/// `sub_575B80` and clears `9EEB68`; frees `9EEB6C`; frees every non-zero
/// child at `9EEB80 + 4 + 8*i` for `i < 9EEB64` then `9EEB80` itself, clearing
/// both; finally calls `sub_58CEB2(9EEB54)` and records the shutdown error
/// marker when non-zero; returns that result.
pub fn sub_55e6c0_upgrade(
    state: &mut Sub55e6c0State,
    script: &Sub55e6c0Script,
    ops: &mut Vec<(&'static str, u32)>,
) -> i32 {
    ops.push(("sleep", 1000));
    if state.dword_9eeb74 != 0 {
        ops.push(("close_line", state.dword_9eeb74));
    }
    if state.dword_9eeb60 != 0 {
        ops.push(("probe_line", state.dword_9eeb60));
        if script.line_close_probe {
            state.error = Some(Sub55e6c0Error::LineCloseFailed);
        }
    }
    if state.dword_9eeb68 == 0 || state.object_68_plus60 == -1 {
        if state.dword_9eeb7c != 0 {
            ops.push(("close_handle", state.dword_9eeb7c));
            if !script.close_handle_ok {
                state.error = Some(Sub55e6c0Error::ClosingModemHandle);
            }
        }
    } else {
        ops.push(("close_port", state.dword_9eeb68));
        state.dword_9eeb68 = 0;
    }
    if state.dword_9eeb6c != 0 {
        ops.push(("free", state.dword_9eeb6c));
        state.dword_9eeb6c = 0;
    }
    if state.dword_9eeb80 != 0 {
        let count = state.dword_9eeb64.max(0) as usize;
        for index in 0..count.min(state.children.len()) {
            let child = state.children[index];
            if child != 0 {
                ops.push(("free", child));
            }
        }
        ops.push(("free", state.dword_9eeb80));
        state.dword_9eeb80 = 0;
    }
    ops.push(("shutdown_line", state.dword_9eeb54));
    let result = script.shutdown_result;
    if result != 0 {
        state.error = Some(Sub55e6c0Error::LineShutdownFailed);
    }
    result
}

// ---------------------------------------------------------------------------
// 0x00571C50 - flush a dirty per-object callback value
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sub571c50Event {
    Save(u32),
    Callback44,
    Callback80Self,
    Callback80Item(u32),
    ReleaseObject,
}

#[derive(Clone, Debug, Default)]
pub struct Sub571c50State {
    /// `a1[43] != 0`: dirty flag.
    pub active: bool,
    /// `a1[7] != 0`: optional object pointer.
    pub has_object: bool,
    /// `*(a1[7] + 8)`.
    pub object_offset8: i32,
    /// Byte at object + 12.
    pub object_byte12: u8,
    /// Dword at object + 80: bit mask of items to flush.
    pub object_mask80: u32,
    /// Dword at object + 132: item count.
    pub object_count132: i32,
    /// `a1[42]`.
    pub field42: i32,
    /// Global `dword_5C7638`.
    pub counter: u32,
}

/// `sub_571C50`: returns 1 immediately when `a1[43] == 0`.  Otherwise saves
/// `dword_5C7638` and increments it.  With an object (`a1[7] != 0`): when
/// `object[8] == 0`, calls the vtable+44 callback, clears byte +12, then for
/// `i = 0..object[132]-1` and non-zero `object[80]`, clears bit `i` and calls
/// the vtable+80 callback with `(saved, object + 136 + 100*i, 24)`; in all
/// cases releases the object through `sub_545B30`, nulls `a1[7]`.  Without an
/// object calls vtable+80 with `(saved, a1 + 9, 24)`.  Clears `a1[43]` and
/// `a1[42]` and returns 1.
pub fn sub_571c50_upgrade(state: &mut Sub571c50State, events: &mut Vec<Sub571c50Event>) -> i32 {
    if !state.active {
        return 1;
    }
    events.push(Sub571c50Event::Save(state.counter));
    state.counter = state.counter.wrapping_add(1);
    if state.has_object {
        if state.object_offset8 == 0 {
            events.push(Sub571c50Event::Callback44);
            state.object_byte12 = 0;
            let limit = (state.object_count132 as u32).wrapping_sub(1);
            let mut index = 0u32;
            while state.object_mask80 != 0 && limit > index && index < 32 {
                let bit = 1u32 << index;
                if state.object_mask80 & bit != 0 {
                    state.object_mask80 &= !bit;
                    events.push(Sub571c50Event::Callback80Item(index));
                }
                index += 1;
            }
        }
        events.push(Sub571c50Event::ReleaseObject);
        state.has_object = false;
    } else {
        events.push(Sub571c50Event::Callback80Self);
    }
    state.active = false;
    state.field42 = 0;
    1
}

// ---------------------------------------------------------------------------
// 0x00587900 - copy through the refillable stream window
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct Sub587900State {
    pub buffer: Vec<u8>,
    /// `a1+4`: current window length in elements.
    pub window: u32,
    /// `a1+8`: consumed elements.
    pub position: u32,
    /// `a1+12`: argument passed to the refill and flush callbacks.
    pub arg: u32,
    /// Word at `a1+16`: element size shift.
    pub shift: u32,
    /// Word at `a1+18`: pending element count.
    pub pending: u16,
}

/// `sub_587900`: when `pending != 0`, calls `sub_5663E4(arg, pending, a1)`
/// and clears it.  While `amount > 0`: if the window is exhausted calls
/// `sub_566348(arg, &len, a1)`; a zero result zeroes `remaining << shift`
/// bytes and returns the pending count; otherwise resets position and stores
/// the new window length.  Copies `min(window-position, remaining)` elements
/// of `1 << shift` bytes to the destination, advances position, subtracts
/// from remaining, adds the element count to pending and returns pending.
pub fn sub_587900_upgrade(
    state: &mut Sub587900State,
    amount: i32,
    dst: &mut Vec<u8>,
    mut refill: impl FnMut(u32) -> Option<(u32, Vec<u8>)>,
    mut flush: impl FnMut(u32, u16),
    mut zero_remaining: impl FnMut(usize),
) -> u16 {
    if state.pending != 0 {
        flush(state.arg, state.pending);
        state.pending = 0;
    }
    let mut remaining = amount.max(0);
    while remaining > 0 {
        if state.position >= state.window {
            match refill(state.arg) {
                Some((window, buffer)) => {
                    state.window = window;
                    state.buffer = buffer;
                    state.position = 0;
                }
                None => {
                    if state.pending != 0 {
                        zero_remaining((remaining as usize) << state.shift);
                    }
                    return state.pending;
                }
            }
        }
        let available = state.window.saturating_sub(state.position) as usize;
        if available == 0 {
            break;
        }
        let chunk = available.min(remaining as usize);
        let start = (state.position as usize) << state.shift;
        let bytes = chunk << state.shift;
        if start + bytes <= state.buffer.len() {
            dst.extend_from_slice(&state.buffer[start..start + bytes]);
        }
        state.position += chunk as u32;
        remaining -= chunk as i32;
        state.pending = state.pending.wrapping_add(chunk as u16);
    }
    state.pending
}

// ---------------------------------------------------------------------------
// 0x00588BF4 - read the 8/4/4/6-bit header and prepare the 63-entry table
// ---------------------------------------------------------------------------

pub const SUB_588BF4_DBL_5AB604: f64 = 8.0;
pub const SUB_588BF4_DBL_5AB60C: f64 = 0.001;
pub const SUB_588BF4_DBL_5AB614: f64 = 1.04;

fn write_u32_at(buf: &mut [u8], offset: usize, value: u32) {
    if offset + 4 <= buf.len() {
        buf[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    }
}

fn write_f32_at(buf: &mut [u8], offset: usize, value: f32) {
    write_u32_at(buf, offset, value.to_bits());
}

fn read_f32_at(buf: &[u8], offset: usize) -> f32 {
    f32::from_bits(read_u32(buf, offset))
}

/// `sub_588BF4`: calls `[0x9F041C](a3)`, stores the first input byte at +4
/// and 8 at +8; reads bit fields through `sub_5880D0` with sizes 1, 4, 4, 6:
/// `+12 = b0`, `+16 = 32-b1`, `+20 = (b2+1)*8.0f`; computes
/// `factor = b3*0.001 + 1.04` and for `i = 0..63` stores
/// `table[i+1] = table[i] * factor` at `+0x18+4i` (the first value at +0x14
/// is therefore not overwritten); zeroes dwords at `+0x114..=+0x140` and
/// `+0x144..=+0x170`; then zeroes `+0x174..=+0x680` and returns `a2+0x510`.
pub fn sub_588bf4_upgrade(
    first_byte: u8,
    buf: &mut [u8],
    a3: i32,
    data_pointer: u32,
    mut start: impl FnMut(i32),
    mut read_bits: impl FnMut(u32) -> u32,
) -> u32 {
    start(a3);
    write_u32_at(buf, 0, data_pointer);
    write_u32_at(buf, 4, first_byte as u32);
    write_u32_at(buf, 8, 8);
    let b0 = read_bits(1);
    write_u32_at(buf, 12, b0);
    let b1 = read_bits(4);
    write_u32_at(buf, 16, 32u32.wrapping_sub(b1));
    let b2 = read_bits(4);
    let value = ((b2 as u64 + 1) as f64 * SUB_588BF4_DBL_5AB604) as f32;
    write_f32_at(buf, 20, value);
    let b3 = read_bits(6);
    let factor = (b3 as f64) * SUB_588BF4_DBL_5AB60C + SUB_588BF4_DBL_5AB614;
    for index in 0..63usize {
        let previous = read_f32_at(buf, 0x14 + 4 * index) as f64;
        write_f32_at(buf, 0x18 + 4 * index, (previous * factor) as f32);
    }
    let mut cursor = 0usize;
    loop {
        cursor += 4;
        write_u32_at(buf, cursor + 0x110, 0);
        write_u32_at(buf, cursor + 0x140, 0);
        if cursor == 0x30 {
            break;
        }
    }
    let mut cursor = 0usize;
    loop {
        cursor += 4;
        write_u32_at(buf, cursor + 0x170, 0);
        if cursor == 0x510 {
            break;
        }
    }
    0x510
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retail_align_upgrade35_sub_4e8a30_timeline_consume() {
        let mut empty = Sub4e8a30State::default();
        let mut calls = Vec::new();
        assert_eq!(
            sub_4e8a30_upgrade(&mut empty, 100, &mut |call| calls.push(call)),
            0
        );
        assert!(calls.is_empty());

        let mut state = Sub4e8a30State {
            count: 3,
            timeline: vec![
                0, 0, 100, 11, 200, 22, 300, 33, 400, 44, 500, 55, 600, 66, 700, 77, 800, 88, 900,
                99, 1000, 111, 1100, 122, 1200, 133,
            ],
            limit: 5,
            grid_h: 1,
            grid_w: 2,
            has_frame: true,
            effect_arg: 7,
            texture_cells: vec![0xA, 0xB, 0, 0, 0, 0, 0, 0, 0, 0],
            target_ptr: 0x1000,
            ..Default::default()
        };
        let mut calls = Vec::new();
        assert_eq!(
            sub_4e8a30_upgrade(&mut state, 50, &mut |call| calls.push(call)),
            0
        );
        assert!(calls.is_empty());
        assert_eq!(
            sub_4e8a30_upgrade(&mut state, 250, &mut |call| calls.push(call)),
            1
        );
        assert_eq!(state.accumulated, 50);
        assert_eq!(state.count, 1);
        assert_eq!(state.step_count, 1);
        assert_eq!(state.timeline[0], 1);
        assert_eq!(
            &state.timeline[2..12],
            &[300, 33, 400, 44, 500, 55, 400, 22, 500, 11]
        );
        assert_eq!(
            calls,
            vec![
                Sub4e8a30Call::SetMode(2),
                Sub4e8a30Call::StartFrame,
                Sub4e8a30Call::Effect(7, 0),
                Sub4e8a30Call::Upload(0xA, 0x1000),
                Sub4e8a30Call::SelectTexture(0xA),
                Sub4e8a30Call::Quad(0, 0),
                Sub4e8a30Call::Effect(7, 0),
                Sub4e8a30Call::Upload(0xB, 0x1000),
                Sub4e8a30Call::SelectTexture(0xB),
                Sub4e8a30Call::Quad(0, 1),
                Sub4e8a30Call::Present,
                Sub4e8a30Call::EndFrame,
            ]
        );

        let mut fallback_state = Sub4e8a30State {
            count: 1,
            timeline: vec![0, 0, 0, 0],
            limit: 1,
            has_frame: false,
            ..Default::default()
        };
        let mut fallback = Vec::new();
        assert_eq!(
            sub_4e8a30_upgrade(&mut fallback_state, 0, &mut |call| fallback.push(call)),
            1
        );
        assert_eq!(fallback, vec![Sub4e8a30Call::Fallback]);
    }

    #[test]
    fn retail_align_upgrade35_sub_4ee950_color_scale() {
        let mut dst = [10u8, 20, 30, 1];
        let mut seen = None;
        let out = sub_4ee950_upgrade(&mut dst, [1, 2, 3, 255], |value| {
            seen = Some(value);
            value
        });
        assert_eq!(seen, Some([1, 2, 90, 255]));
        assert_eq!(out, [90, 2, 1, 1]);

        let mut dst = [10u8, 20, 30, 1];
        let out = sub_4ee950_upgrade(&mut dst, [1, 2, 3, 51], |value| value);
        assert_eq!(out, [0, 2, 1, 1]);
        assert_eq!(dst[3], 1);

        let mut dst = [10u8, 20, 30, 0];
        let out = sub_4ee950_upgrade(&mut dst, [1, 2, 3, 255], |_| panic!("must not convert"));
        assert_eq!(out, [10, 20, 30, 0]);

        let mut dst = [255u8, 0, 255, 1];
        let out = sub_4ee950_upgrade(&mut dst, [0, 0, 255, 255], |value| value);
        assert_eq!(out, [255, 0, 0, 1]);
    }

    #[test]
    fn retail_align_upgrade35_sub_4eff50_arena_chain_copy() {
        let mut words = [0u32; 33];
        words[0] = 0x20;
        words[1] = 0x11;
        words[2] = 0x100;
        words[3] = 0x110;
        words[4] = 0x120;
        let first = Sub4eff50SourceNode {
            words,
            payload: [[1u8; 32], [2u8; 32], [3u8; 32]],
        };
        let mut words = [0u32; 33];
        words[1] = 0x22;
        let second = Sub4eff50SourceNode {
            words,
            payload: [[4u8; 32], [5u8; 32], [6u8; 32]],
        };
        let mut nodes = BTreeMap::new();
        nodes.insert(0x10, first);
        nodes.insert(0x20, second);
        let base = 0x1000u32;
        let mut arena = Sub4eff50Arena {
            base,
            capacity: 2000,
            cursor: base,
            bytes: vec![0u8; 4096],
            overflows: 0,
        };
        let mut cleared = 77u32;
        let mut overflow_count = 0u32;
        let (head, tail) = sub_4eff50_upgrade(&mut cleared, true, 0x10, &nodes, &mut arena, || {
            overflow_count += 1
        });
        assert_eq!(cleared, 0);
        assert_eq!((head, tail), (base, base + 288));
        assert_eq!(arena.cursor, base + 576);
        assert_eq!(overflow_count, 0);
        assert_eq!(read_u32(&arena.bytes, 0), base + 288);
        assert_eq!(read_u32(&arena.bytes, 4), 0x11);
        assert_eq!(read_u32(&arena.bytes, 8), base + 132);
        assert_eq!(read_u32(&arena.bytes, 12), base + 164);
        assert_eq!(read_u32(&arena.bytes, 16), base + 196);
        assert_eq!(&arena.bytes[132..164], &[1u8; 32]);
        assert_eq!(&arena.bytes[164..196], &[2u8; 32]);
        assert_eq!(&arena.bytes[196..228], &[3u8; 32]);
        assert_eq!(read_u32(&arena.bytes, 288), 0);
        assert_eq!(read_u32(&arena.bytes, 288 + 8), base + 288 + 132);
        assert_eq!(&arena.bytes[288 + 196..288 + 228], &[6u8; 32]);

        let mut touched = 55u32;
        let mut clean_arena = Sub4eff50Arena {
            base,
            capacity: 2000,
            cursor: base,
            bytes: vec![0u8; 4096],
            overflows: 0,
        };
        let _ = sub_4eff50_upgrade(&mut touched, false, 0x10, &nodes, &mut clean_arena, || {});
        assert_eq!(touched, 55);

        let mut tight = Sub4eff50Arena {
            base,
            capacity: 100,
            cursor: base,
            bytes: vec![0u8; 4096],
            overflows: 0,
        };
        let mut overflows = 0u32;
        let _ = sub_4eff50_upgrade(&mut touched, false, 0x10, &nodes, &mut tight, || {
            overflows += 1
        });
        assert_eq!(overflows, 2);
        assert_eq!(tight.overflows, 2);
    }

    #[test]
    fn retail_align_upgrade35_sub_4f3fc0_facing_score() {
        let base = Sub4f3fc0Inputs {
            mode: 0,
            scale: [1.0, 2.0, 3.0],
            axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            weights: [1.0, 1.0, 1.0],
            position: [10.0, 10.0, 10.0],
            origin: [9.0, 9.0, 9.0],
            facing_ref: [1.0, 0.0, 0.0],
            min_five: [1.0, -2.0, 3.0, 4.0, -5.0],
        };
        assert!((sub_4f3fc0_upgrade(&base) - (-5.0)).abs() < 1e-6);
        let mut special = base.clone();
        special.mode = 2;
        assert_eq!(sub_4f3fc0_upgrade(&special), -5.0);

        let mut negative = base.clone();
        negative.scale = [-1.0, 0.0, 0.0];
        negative.facing_ref = [0.0, 1.0, 0.0];
        negative.origin = [10.0, 9.0, 10.0];
        assert_eq!(sub_4f3fc0_upgrade(&negative), 0.0);

        let mut weighted = base.clone();
        weighted.weights = [2.0, 3.0, 4.0];
        assert!((sub_4f3fc0_upgrade(&weighted) - (-5.0 + -2.0 - 3.0 - 9.0)).abs() < 1e-5);
    }

    #[test]
    fn retail_align_upgrade35_sub_503040_float_list_parse() {
        let mut out = Vec::new();
        assert_eq!(sub_503040_upgrade(&mut out, "1.5,-2,3.25", 3), 0);
        assert_eq!(out, vec![1.5, -2.0, 3.25]);
        out.clear();
        assert_eq!(sub_503040_upgrade(&mut out, "  1 ,2,3", 3), 0);
        assert_eq!(out, vec![1.0, 2.0, 3.0]);
        out.clear();
        assert_eq!(sub_503040_upgrade(&mut out, "1,abc,3", 3), 1);
        assert_eq!(out, vec![1.0]);
        out.clear();
        assert_eq!(sub_503040_upgrade(&mut out, "1,2", 3), 1);
        assert_eq!(out, vec![1.0, 2.0]);
        out.clear();
        assert_eq!(sub_503040_upgrade(&mut out, "", 0), 0);
        assert!(out.is_empty());
        assert_eq!(sub_503040_upgrade(&mut out, "1\t2\n3\r4", 4), 0);
        assert_eq!(out, vec![1.0, 2.0, 3.0, 4.0]);
    }

    #[test]
    fn retail_align_upgrade35_sub_5032b0_init_overlays() {
        let init_a: Vec<u8> = (0..1200).map(|value| value as u8).collect();
        let init_b: Vec<u8> = (0..1200).map(|value| (255 - value) as u8).collect();
        let records = vec![
            Sub5032b0Record {
                pointer: 1,
                second_source: 1,
                offset: 16,
                size_index: 1,
                count: 3,
                gate: 0,
            },
            Sub5032b0Record {
                pointer: 2,
                second_source: 0,
                offset: 64,
                size_index: 2,
                count: 2,
                gate: 1,
            },
            Sub5032b0Record {
                pointer: 3,
                second_source: 0,
                offset: 80,
                size_index: 1,
                count: 2,
                gate: 0,
            },
            Sub5032b0Record::default(),
        ];
        let sizes = [0u32, 4, 8];
        let mut dst = vec![0u8; 128];
        assert_eq!(
            sub_5032b0_upgrade(Some(&mut dst), &init_a, &init_b, &records, &sizes, 0),
            15
        );
        assert_eq!(&dst[16..28], &init_b[16..28]);
        assert_eq!(&dst[64..80], &[0u8; 16]);
        assert_eq!(&dst[80..88], &init_a[80..88]);
        assert_eq!(
            sub_5032b0_upgrade(None, &init_a, &init_b, &records, &sizes, 1),
            0
        );
        let mut fixed = vec![0u8; 1200];
        assert_eq!(
            sub_5032b0_upgrade(Some(&mut fixed), &init_a, &init_b, &records, &sizes, 1),
            1124
        );
        assert_eq!(&fixed[..1124], &init_a[..1124]);
        assert_eq!(fixed[1124], 0);
    }

    #[test]
    fn retail_align_upgrade35_sub_5061f0_scroll_notifications() {
        let mut state = Sub5061f0State {
            word_104: 5,
            flag_124: false,
            dword_8288c0: 0,
            unk_5b926c_high: 0x1234,
            ..Default::default()
        };
        let script = Sub5061f0Script {
            measure_130: 500,
            gate_first: true,
            gate_second: true,
            extra_check: true,
        };
        let mut events = Vec::new();
        assert_eq!(sub_5061f0_upgrade(&mut state, &script, 42, &mut events), 42);
        assert_eq!(state.word_5be930, 319);
        assert_eq!(
            events,
            vec![
                Sub5061f0Event::Measure(130),
                Sub5061f0Event::Measure(130),
                Sub5061f0Event::Notify(-16231995),
                Sub5061f0Event::WatchTarget,
                Sub5061f0Event::Sync534620,
                Sub5061f0Event::Sync536110,
            ]
        );

        let script = Sub5061f0Script {
            measure_130: 200,
            gate_first: false,
            gate_second: false,
            extra_check: false,
        };
        state.word_104 = 0;
        state.dword_8288c0 = 3;
        events.clear();
        assert_eq!(sub_5061f0_upgrade(&mut state, &script, 7, &mut events), 7);
        assert_eq!(state.word_5be930, 19);
        assert_eq!(
            events,
            vec![
                Sub5061f0Event::Measure(130),
                Sub5061f0Event::Notify(-535886542),
                Sub5061f0Event::LowerGlobal(0x1234),
                Sub5061f0Event::Sync534620,
                Sub5061f0Event::Sync536110,
            ]
        );

        state.word_104 = 5;
        state.flag_124 = true;
        state.dword_8288c0 = 0;
        events.clear();
        assert_eq!(sub_5061f0_upgrade(&mut state, &script, 0, &mut events), 0);
        assert_eq!(
            events,
            vec![
                Sub5061f0Event::Measure(130),
                Sub5061f0Event::Notify(-535886542),
                Sub5061f0Event::LowerGlobal(0x1234),
                Sub5061f0Event::Sync534620,
                Sub5061f0Event::Sync536110,
            ]
        );
    }

    #[test]
    fn retail_align_upgrade35_sub_519140_registry_leave_launch() {
        let mut opened = 0u32;
        let mut queried = 0u32;
        let result = sub_519140_upgrade(
            || {
                opened += 1;
                5
            },
            || {
                queried += 1;
                (0, Vec::new())
            },
            |_, _| panic!("must not launch"),
        );
        assert_eq!(result, 5);
        assert_eq!(opened, 1);
        assert_eq!(queried, 0);

        let mut command = String::new();
        let mut flags = 0u32;
        let result = sub_519140_upgrade(
            || 0,
            || (0, b"C:\\nfs4.exe\0ignored".to_vec()),
            |text, value| {
                command = text.to_string();
                flags = value;
                77
            },
        );
        assert_eq!(result, 77);
        assert_eq!(command, "C:\\nfs4.exe /leave");
        assert_eq!(flags, 4);

        let mut launched = false;
        let result = sub_519140_upgrade(
            || 0,
            || (13, Vec::new()),
            |_, _| {
                launched = true;
                0
            },
        );
        assert_eq!(result, 13);
        assert!(!launched);
    }

    #[test]
    fn retail_align_upgrade35_sub_51ba30_reset_sequence() {
        let mut state = Sub51ba30State {
            dword_853b14: 0,
            dword_853b24: 7,
            dword_853b28: 7,
            dword_853b2c: 7,
            dword_853b30: 7,
            dword_853b34: 7,
            dword_853b58: 7,
            dword_853b5c: 7,
            dword_853b1c: 7,
            dword_7c4d24: 0x55,
            dword_7c4d28: 0,
            dword_7c4d2c: 0,
            dword_7c4be4: 1,
            dword_7c4be8: 9,
            dword_81a9b8: 0xABCD,
            dword_853b68: 0,
        };
        let mut calls = Vec::new();
        let result = sub_51ba30_upgrade(&mut state, || panic!("must not unwind"), &mut calls);
        assert_eq!(result, 0xABCD);
        assert_eq!(state.dword_853b68, 0xABCD);
        assert_eq!(state.dword_7c4d28, 0x55);
        assert_eq!(state.dword_7c4d2c, 1);
        assert_eq!(state.dword_7c4be8, 9);
        for value in [
            state.dword_853b24,
            state.dword_853b28,
            state.dword_853b2c,
            state.dword_853b30,
            state.dword_853b34,
            state.dword_853b58,
            state.dword_853b5c,
            state.dword_853b1c,
        ] {
            assert_eq!(value, 0);
        }
        assert_eq!(calls, SUB_51BA30_CALL_SEQUENCE.to_vec());

        let mut state = Sub51ba30State {
            dword_853b14: 5,
            dword_7c4be4: 0,
            dword_7c4be8: 9,
            dword_81a9b8: 3,
            ..Default::default()
        };
        calls.clear();
        let mut called = 0;
        let result = sub_51ba30_upgrade(
            &mut state,
            || {
                called += 1;
                0x77
            },
            &mut calls,
        );
        assert_eq!(result, 3);
        assert_eq!(called, 1);
        assert_eq!(state.dword_853b14, 0x77);
        assert_eq!(state.dword_7c4be8, 0);
        assert_eq!(calls[0], 0x4de980);
        assert_eq!(calls.len(), 1 + SUB_51BA30_CALL_SEQUENCE.len());
    }

    #[test]
    fn retail_align_upgrade35_sub_51bb50_shutdown_sequence() {
        let mut state = Sub51bb50State {
            dword_853b14: 0,
            dword_853b94: 0x94,
            dword_853b90: 0x90,
        };
        let mut calls = Vec::new();
        let result = sub_51bb50_upgrade(
            &mut state,
            || panic!("must not unwind"),
            || 0x1234,
            &mut calls,
        );
        assert_eq!(result, 0x1234);
        assert_eq!(state.dword_853b94, 0);
        assert_eq!(state.dword_853b90, 0);
        assert_eq!(
            calls,
            vec![
                (0x4c6660, 0),
                (0x4c0210, 0),
                (0x5211a0, 0),
                (0x44f0e0, 0),
                (0x508c20, 0),
                (0x5224e0, 0),
                (0x430410, 0),
                (0x460d30, 0),
                (0x41d550, 0),
                (0x4e4d90, 0),
                (0x526ad0, 0),
                (0x5192d0, 0x94),
                (0x5192d0, 0x90),
                (0x511730, 0),
                (0x51bb40, 0),
                (0x4694d0, 0),
            ]
        );

        let mut state = Sub51bb50State {
            dword_853b14: 9,
            dword_853b94: 0,
            dword_853b90: 0,
        };
        calls.clear();
        let result = sub_51bb50_upgrade(&mut state, || 0xAA, || 0, &mut calls);
        assert_eq!(result, 0);
        assert_eq!(state.dword_853b14, 0xAA);
        assert_eq!(calls[0], (0x4de980, 0));
    }

    #[test]
    fn retail_align_upgrade35_sub_52b100_milestones() {
        let mut state = Sub52b100State {
            speed: f32::from_bits(0x41d651ec),
            displacement: [3200.0, 0.0, 0.0],
            reference_tick: 500,
            tick: 1000,
            ..Default::default()
        };
        let mut effect_called = 0;
        sub_52b100_upgrade(&mut state, || effect_called += 1);
        assert_eq!(effect_called, 0);
        assert_eq!(state.mark_604, 500);
        assert_eq!(state.mark_608, 0);
        assert_eq!(state.mark_612, 0);
        assert_eq!(state.mark_616, 0);
        assert!((state.distance - 100.0).abs() < 1e-4);
        assert_eq!(state.mark_620, 0);

        state.speed = 45.0;
        state.displacement = [16000.0, 0.0, 0.0];
        state.tick = 1200;
        sub_52b100_upgrade(&mut state, || {});
        assert_eq!(state.mark_604, 500);
        assert_eq!(state.mark_608, 700);
        assert_eq!(state.mark_612, 700);
        assert_eq!(state.mark_616, 700);
        assert!((state.distance - 600.0).abs() < 1e-3);
        assert_eq!(state.mark_620, 700);
        assert_eq!(state.mark_624, 700);
        assert_eq!(state.mark_628, 0);
        assert_eq!(state.mark_632, 0);

        state.displacement = [32000.0, 0.0, 0.0];
        state.tick = 1400;
        sub_52b100_upgrade(&mut state, || {});
        assert!((state.distance - 1600.0).abs() < 1e-2);
        assert_eq!(state.mark_632, 900);
        assert_eq!(state.mark_628, 0);

        state.displacement = [1000.0, 0.0, 0.0];
        state.tick = 1500;
        sub_52b100_upgrade(&mut state, || {});
        assert!((state.distance - 1631.25).abs() < 1e-2);
        assert_eq!(state.mark_628, 1000);
        assert_eq!(state.mark_604, 500);

        state.speed = 0.1;
        state.tick = 2000;
        let distance_before = state.distance;
        sub_52b100_upgrade(&mut state, || {});
        assert_eq!(state.reference_tick, 2000);
        assert_eq!(state.distance, distance_before);

        let mut flagged = Sub52b100State {
            flags_504: 2,
            speed: 0.0,
            ..Default::default()
        };
        let mut called = 0;
        sub_52b100_upgrade(&mut flagged, || called += 1);
        assert_eq!(called, 1);
        assert_eq!(flagged.reference_tick, 0);

        let mut skipped = Sub52b100State {
            dword_684: 1,
            speed: 50.0,
            tick: 10,
            ..Default::default()
        };
        sub_52b100_upgrade(&mut skipped, || {});
        assert_eq!(skipped.mark_604, 0);
        assert_eq!(skipped.distance, 0.0);
    }

    #[test]
    fn retail_align_upgrade35_sub_52f310_text_metrics() {
        let mut layout = Sub52f310Layout {
            field_0c: 5,
            field_0e: 7,
            field_1c: 0x22,
            field_60: 0x00090000,
            field_62: 9,
            ..Default::default()
        };
        let mut formatted = Vec::new();
        let mut measured = Vec::new();
        let result = sub_52f310_upgrade(
            &mut layout,
            77,
            |key, a2| {
                assert_eq!(key, 0x22);
                assert_eq!(a2, 77);
                vec![10, 40, 5, 0]
            },
            |value| {
                formatted.push(value);
                value.to_string()
            },
            |text| {
                measured.push(text.to_string());
                text.parse::<i32>().unwrap()
            },
        );
        assert_eq!(result, 0);
        assert_eq!(layout.field_28, 16);
        assert_eq!(layout.field_26, 7);
        assert_eq!(layout.field_2a, 9);
        assert_eq!(layout.field_2c, 20);
        assert_eq!(layout.field_64, 3);
        assert_eq!(formatted, vec![10i16, 40, 5]);
        assert_eq!(measured, vec!["10", "40", "5"]);

        layout.field_0c = 0xfff8;
        let result = sub_52f310_upgrade(
            &mut layout,
            0,
            |_, _| vec![0],
            |value| value.to_string(),
            |text| text.parse::<i32>().unwrap(),
        );
        assert_eq!(result, 0);
        assert_eq!(layout.field_28, 3);
        assert_eq!(layout.field_64, 40);
    }

    #[test]
    fn retail_align_upgrade35_sub_52f560_ffn_selection() {
        let mut state = Sub52f560State {
            dword_5c3998: 99,
            dword_853a98: 399,
            dword_853a9c: 240,
            dword_898b2c: 5,
            dword_89a340: 0,
            dword_89a33c: 0,
            dword_5b2bb0: 0x40000,
        };
        let mut calls = Vec::new();
        let script = Sub52f560Script {
            prefix: "T".to_string(),
            load_result: 0xABC,
            created_ctx: 0xDEF,
        };
        let result = sub_52f560_upgrade(&mut state, &script, &mut calls);
        assert_eq!(result, 99);
        assert_eq!(state.dword_5c3998, 99);
        assert_eq!(state.dword_898b2c, 1);
        assert_eq!(state.dword_89a340, 0xABC);
        assert_eq!(state.dword_89a33c, 0xDEF);
        assert_eq!(state.dword_5b2bb0, 0x20000);
        assert_eq!(
            calls,
            vec![
                Sub52f560Call::Prepare,
                Sub52f560Call::Prefix,
                Sub52f560Call::Load("T320.ffn".to_string()),
                Sub52f560Call::CreateContext,
                Sub52f560Call::Setup(0xDEF, 6),
                Sub52f560Call::Draw(0xDEF, 0.0, 0.0, 399.0, 240.0),
            ]
        );

        let mut state = Sub52f560State {
            dword_5c3998: 42,
            dword_853a98: 400,
            dword_853a9c: 480,
            dword_898b2c: 1,
            dword_89a340: 9,
            dword_89a33c: 0x55,
            dword_5b2bb0: 0x20000,
        };
        calls.clear();
        let script = Sub52f560Script {
            prefix: "U".to_string(),
            load_result: 0,
            created_ctx: 0xDEAD,
        };
        let result = sub_52f560_upgrade(&mut state, &script, &mut calls);
        assert_eq!(result, 42);
        assert_eq!(state.dword_898b2c, 0);
        assert_eq!(state.dword_89a340, 0);
        assert_eq!(state.dword_89a33c, 0x55);
        assert_eq!(
            calls,
            vec![
                Sub52f560Call::Prepare,
                Sub52f560Call::Prefix,
                Sub52f560Call::Load("U640.ffn".to_string()),
                Sub52f560Call::Setup(0x55, 6),
                Sub52f560Call::Draw(0x55, 0.0, 0.0, 400.0, 480.0),
            ]
        );
    }

    #[test]
    fn retail_align_upgrade35_sub_54516f_timing_line() {
        let mut state = Sub54516fState {
            gate: true,
            indent: 2,
            start_hi: 1,
            start_lo: 2,
            record_address: 0xABCD,
        };
        let mut record = Some(Sub54516fRecord {
            address: 0xABCD,
            name: "X".to_string(),
        });
        let now = ((1u64) << 32).wrapping_add(2).wrapping_add(0x1A2B00003C4D);
        let mut opened = Vec::new();
        let mut written = Vec::new();
        let mut closed = Vec::new();
        let result = sub_54516f_upgrade(
            &mut state,
            &mut record,
            "log.txt",
            now,
            |path| {
                opened.push(path.to_string());
                Some(7)
            },
            |handle, text| written.push((handle, text.to_string())),
            |handle| closed.push(handle),
        );
        assert_eq!(result, 0xABCD);
        assert!(record.is_none());
        assert_eq!(state.indent, 1);
        assert_eq!(opened, vec!["log.txt"]);
        assert_eq!(closed, vec![7]);
        let text: String = written.iter().map(|(_, text)| text.as_str()).collect();
        assert_eq!(text, "  X  1A2B3C4D\n");

        let mut state = Sub54516fState {
            gate: false,
            indent: 5,
            start_hi: 0,
            start_lo: 0,
            record_address: 1,
        };
        let mut record = Some(Sub54516fRecord {
            address: 1,
            name: "Y".to_string(),
        });
        let result = sub_54516f_upgrade(
            &mut state,
            &mut record,
            "log.txt",
            0xDEADBEEF,
            |_| panic!("must not open"),
            |_, _| panic!("must not write"),
            |_| panic!("must not close"),
        );
        assert_eq!(result, 0xDEADBEEF);
        assert_eq!(state.indent, 5);
        assert!(record.is_some());

        let mut state = Sub54516fState {
            gate: true,
            indent: 1,
            start_hi: 0,
            start_lo: 0,
            record_address: 0x1234,
        };
        let mut record = Some(Sub54516fRecord {
            address: 0x1234,
            name: "Z".to_string(),
        });
        let result = sub_54516f_upgrade(
            &mut state,
            &mut record,
            "log.txt",
            5,
            |_| None,
            |_, _| panic!("must not write"),
            |_| panic!("must not close"),
        );
        assert_eq!(result, 0x1234);
        assert!(record.is_none());
        assert_eq!(state.indent, 0);
    }

    #[test]
    fn retail_align_upgrade35_sub_506100_scroll_branches() {
        let mut state = Sub506100State {
            state_present: false,
            pointer_low16: 0x1234,
            ..Default::default()
        };
        assert_eq!(sub_506100_upgrade(&mut state), 0x1234);

        let mut state = Sub506100State {
            state_present: true,
            state_value: 5,
            pointer_low16: 0,
            self_low16: 0x7777,
            ..Default::default()
        };
        assert_eq!(sub_506100_upgrade(&mut state), 5);

        let mut state = Sub506100State {
            state_present: true,
            state_value: 1,
            flag: true,
            scroll: 0,
            limit: 50,
            self_low16: 0x7777,
            dword_8288c0: 9,
            word_5be930: 30,
            ..Default::default()
        };
        assert_eq!(sub_506100_upgrade(&mut state), 0x7777);
        assert_eq!(state.scroll, 20);
        assert_eq!(state.dword_8288c0, 9);
        assert_eq!(sub_506100_upgrade(&mut state), 0x7777);
        assert_eq!(state.scroll, 40);
        assert_eq!(sub_506100_upgrade(&mut state), 0x7777);
        assert_eq!(state.scroll, 50);
        assert_eq!(state.dword_8288c0, 0);
        assert_eq!(state.word_5be930, 30);

        let mut state = Sub506100State {
            state_present: true,
            state_value: 1,
            flag: false,
            scroll: 80,
            limit: 200,
            word_5be930: 30,
            dword_8288c0: 9,
            self_low16: 0x7777,
            ..Default::default()
        };
        assert_eq!(sub_506100_upgrade(&mut state), 0x7777);
        assert_eq!(state.scroll, 60);
        assert_eq!(state.dword_8288c0, 9);
        assert_eq!(sub_506100_upgrade(&mut state), 0x7777);
        assert_eq!(state.scroll, 40);
        assert_eq!(state.dword_8288c0, 9);
        assert_eq!(sub_506100_upgrade(&mut state), 0x7777);
        assert_eq!(state.scroll, 30);
        assert_eq!(state.dword_8288c0, 0);
        assert_eq!(state.word_5be930, 30);
    }

    #[test]
    fn retail_align_upgrade35_sub_510400_request_record() {
        let mut buf = vec![0xAAu8; 0x900];
        let mut seen_head = Vec::new();
        let result = sub_510400_upgrade(0x12345678, "NFS High Stakes", &mut buf, |bytes| {
            seen_head = bytes[..20].to_vec();
            77
        });
        assert_eq!(result, 77);
        assert_eq!(&buf[..15], b"NFS High Stakes");
        assert_eq!(buf[15], 0);
        assert_eq!(read_u16(&buf, 0x40), 1);
        assert_eq!(read_u32(&buf, 0x44), 0x12345678);
        assert_eq!(read_u16(&buf, 0x48), 13);
        let words: Vec<u16> = (0..13)
            .map(|index| read_u16(&buf, 0x4e + 2 * index))
            .collect();
        assert_eq!(words, (1..=13).collect::<Vec<u16>>());
        assert!(buf[0x90..0x90 + 13 * 4].iter().all(|byte| *byte == 0));
        assert_eq!(read_u32(&buf, 0x8f8), 0);
        assert_eq!(read_u32(&buf, 0x8fc), 1);
        assert_eq!(buf[0x8f0], 0xAA);
        assert_eq!(seen_head, buf[..20]);
    }

    #[test]
    fn retail_align_upgrade35_sub_559580_sockaddr_resolution() {
        let mut inet_calls = 0;
        let mut dns_calls = 0;
        let result = sub_559580_upgrade(
            0x1234,
            None,
            None,
            |_| {
                inet_calls += 1;
                Some(0)
            },
            |_| {
                dns_calls += 1;
                Some(([0; 4], 4))
            },
        );
        assert!(result.is_none());
        assert_eq!(inet_calls, 0);
        assert_eq!(dns_calls, 0);
        assert!(sub_559580_upgrade(0x1234, Some(""), None, |_| panic!(), |_| panic!()).is_none());
        assert!(
            sub_559580_upgrade(0x1234, Some("host."), None, |_| panic!(), |_| panic!()).is_none()
        );
        let numeric = sub_559580_upgrade(
            0x1234,
            Some("1.2.3.4"),
            None,
            |host| {
                assert_eq!(host, "1.2.3.4");
                Some(0x04030201)
            },
            |_| panic!("must not resolve"),
        )
        .unwrap();
        assert_eq!(
            numeric,
            Sub559580Addr {
                family: 2,
                port_network: 0x3412,
                address: [1, 2, 3, 4],
            }
        );
        let named = sub_559580_upgrade(
            0x1234,
            Some("example.test"),
            Some(80),
            |_| None,
            |host| {
                assert_eq!(host, "example.test");
                Some(([10, 0, 0, 1], 4))
            },
        )
        .unwrap();
        assert_eq!(
            named,
            Sub559580Addr {
                family: 2,
                port_network: 0x5000,
                address: [10, 0, 0, 1],
            }
        );
        let short = sub_559580_upgrade(
            0x1234,
            Some("short"),
            None,
            |_| None,
            |_| Some(([1, 2, 3, 4], 2)),
        )
        .unwrap();
        assert_eq!(short.address, [1, 2, 0, 0]);
        assert_eq!(short.port_network, 0x3412);
        assert!(sub_559580_upgrade(0x1234, Some("x"), None, |_| None, |_| None).is_none());
    }

    #[test]
    fn retail_align_upgrade35_sub_5756d0_overlapped_completion() {
        let mut state = Sub5756d0State {
            flag_8: 1,
            handle_4: 7,
            total_16: 100,
            ctx_40: 11,
            flag_556: 1,
            total_564: 1000,
            offset_560: 30,
            ctx_588: 22,
        };
        let mut ops = Vec::new();
        let valid = [11u32, 22];
        let mut calls = Vec::new();
        sub_5756d0_upgrade(
            &mut state,
            |context| valid.contains(&context),
            |handle, offset| {
                calls.push((handle, offset));
                if offset == 24 {
                    Ok(100)
                } else {
                    Ok(300)
                }
            },
            &mut ops,
        );
        assert_eq!(ops, vec!["enter", "leave"]);
        assert_eq!(calls, vec![(7, 24), (7, 572)]);
        assert_eq!(state.total_16, 200);
        assert_eq!(state.flag_8, 0);
        assert_eq!(state.total_564, 700);
        assert_eq!(state.flag_556, 0);
        assert_eq!(state.offset_560, 330);

        let mut state = Sub5756d0State {
            flag_8: 1,
            handle_4: 7,
            ctx_40: 11,
            flag_556: 1,
            ctx_588: 22,
            ..Default::default()
        };
        let mut ops = Vec::new();
        sub_5756d0_upgrade(
            &mut state,
            |context| context == 11 || context == 22,
            |_, offset| {
                if offset == 24 {
                    Err(997)
                } else {
                    Err(5)
                }
            },
            &mut ops,
        );
        assert_eq!(ops, vec!["enter", "leave"]);
        assert_eq!(state.flag_8, 1);
        assert_eq!(state.flag_556, 0);

        let mut state = Sub5756d0State {
            flag_8: 1,
            handle_4: 7,
            total_16: 5,
            ctx_40: 11,
            flag_556: 1,
            total_564: 900,
            offset_560: 0,
            ctx_588: 22,
        };
        let mut ops = Vec::new();
        sub_5756d0_upgrade(
            &mut state,
            |_| false,
            |_, _| panic!("must not query"),
            &mut ops,
        );
        assert_eq!(ops, vec!["enter", "leave"]);
        assert_eq!(state.total_16, 5);
        assert_eq!(state.total_564, 900);
        assert_eq!(state.flag_8, 1);
        assert_eq!(state.flag_556, 1);
    }

    #[test]
    fn retail_align_upgrade35_sub_54b680_group_word_update() {
        let mut ops = Vec::new();
        let mut state = Sub54b680State {
            enabled: false,
            ..Default::default()
        };
        assert_eq!(sub_54b680_upgrade(&mut state, 9, &mut ops), -10);
        assert!(ops.is_empty());
        let mut state = Sub54b680State {
            enabled: true,
            slot_index: -1,
            ..Default::default()
        };
        assert_eq!(sub_54b680_upgrade(&mut state, 9, &mut ops), -8);
        assert_eq!(ops, vec![Sub54b680Op::Lock, Sub54b680Op::Unlock]);

        let records = vec![
            Sub54b680Record {
                handle: 1,
                kind_byte12: 1,
                group_byte55: 5,
                word_96: 7,
                word_98: 100,
            },
            Sub54b680Record {
                handle: 2,
                kind_byte12: 1,
                group_byte55: 5,
                word_96: 7,
                word_98: 101,
            },
            Sub54b680Record {
                handle: 3,
                kind_byte12: 0,
                group_byte55: 5,
                word_96: 7,
                word_98: 102,
            },
            Sub54b680Record {
                handle: -1,
                kind_byte12: 1,
                group_byte55: 5,
                word_96: 7,
                word_98: 103,
            },
        ];
        let mut state = Sub54b680State {
            enabled: true,
            slot_index: 0,
            records,
        };
        ops.clear();
        assert_eq!(sub_54b680_upgrade(&mut state, 9, &mut ops), 0);
        assert_eq!(
            ops,
            vec![
                Sub54b680Op::Lock,
                Sub54b680Op::Notify(100),
                Sub54b680Op::Notify(101),
                Sub54b680Op::Unlock,
            ]
        );
        assert_eq!(state.records[0].word_96, 9);
        assert_eq!(state.records[1].word_96, 9);
        assert_eq!(state.records[2].word_96, 7);
        assert_eq!(state.records[3].word_96, 7);
        ops.clear();
        assert_eq!(sub_54b680_upgrade(&mut state, 9, &mut ops), 0);
        assert_eq!(ops, vec![Sub54b680Op::Lock, Sub54b680Op::Unlock]);

        let mut state = Sub54b680State {
            enabled: true,
            slot_index: 0,
            records: vec![Sub54b680Record {
                handle: 1,
                kind_byte12: 1,
                group_byte55: 0,
                word_96: 7,
                word_98: 200,
            }],
        };
        ops.clear();
        assert_eq!(sub_54b680_upgrade(&mut state, 9, &mut ops), 0);
        assert_eq!(
            ops,
            vec![
                Sub54b680Op::Lock,
                Sub54b680Op::Notify(200),
                Sub54b680Op::Unlock,
            ]
        );
        assert_eq!(state.records[0].word_96, 9);
    }

    #[test]
    fn retail_align_upgrade35_sub_5575b0_poll_and_release() {
        let mut state = Sub5575b0State {
            a1_present: true,
            slot5_nonzero: true,
            slot2_present: true,
            object_flag16: true,
            slot13_nonzero: true,
            refcount: 2,
        };
        let script = Sub5575b0Script {
            indirect_result: 3,
            message_wait_result: true,
        };
        let mut ops = Vec::new();
        assert_eq!(sub_5575b0_upgrade(&mut state, &script, &mut ops), 3);
        assert_eq!(state.refcount, 1);
        assert_eq!(ops, vec!["indirect", "free13", "pump"]);

        state.refcount = 1;
        ops.clear();
        assert_eq!(sub_5575b0_upgrade(&mut state, &script, &mut ops), 3);
        assert_eq!(state.refcount, 0);
        assert_eq!(
            ops,
            vec![
                "indirect",
                "lock",
                "unregister_557370",
                "unlock",
                "free13",
                "pump",
            ]
        );

        let mut state = Sub5575b0State {
            a1_present: true,
            slot5_nonzero: true,
            slot2_present: true,
            object_flag16: true,
            slot13_nonzero: false,
            refcount: 5,
        };
        let script = Sub5575b0Script {
            indirect_result: 0,
            message_wait_result: false,
        };
        ops.clear();
        assert_eq!(sub_5575b0_upgrade(&mut state, &script, &mut ops), 0);
        assert_eq!(state.refcount, 5);
        assert_eq!(ops, vec!["indirect"]);

        let mut state = Sub5575b0State {
            a1_present: true,
            slot5_nonzero: false,
            slot2_present: true,
            object_flag16: true,
            slot13_nonzero: true,
            refcount: 1,
        };
        let script = Sub5575b0Script {
            indirect_result: 9,
            message_wait_result: true,
        };
        ops.clear();
        assert_eq!(sub_5575b0_upgrade(&mut state, &script, &mut ops), 0);
        assert_eq!(state.refcount, 1);
        assert_eq!(ops, vec!["pump"]);
    }

    #[test]
    fn retail_align_upgrade35_sub_55d730_pool_initialisation() {
        let mut state = Sub55d730State::default();
        let script = Sub55d730Script {
            first_alloc: 0x1000,
            second_alloc: 0x2000,
            lock_object: 0x3000,
        };
        let mut calls = Vec::new();
        assert_eq!(sub_55d730_upgrade(&mut state, 0, &script, &mut calls), 1);
        assert_eq!(state.dword_9edaf0, 0x1000);
        assert_eq!(state.dword_9edaf4, 0x2000);
        assert_eq!(state.dword_9edb14, 0x3000);
        assert_eq!(state.dword_9edb18, -1);
        assert_eq!(calls[0], (0x566da0, 64));
        assert_eq!(calls[1], (0x56de80, 0));
        assert_eq!(calls[2], (0x56de80, 0));
        assert_eq!(calls[3], (0x56ee10, 104 * 64));
        assert_eq!(calls[4], (0x547c8c, 0));
        assert_eq!(calls[5], (0x56ee10, 48 * 64));
        assert_eq!(calls[6], (0x547c8c, 0));
        assert_eq!(calls.len(), 7 + 64 + 2);
        assert_eq!(calls[7], (0x56df30, 0x2000));
        assert_eq!(calls[7 + 63], (0x56df30, 0x2000 + 48 * 63));
        assert_eq!(calls[7 + 64], (0x555490, 0));
        assert_eq!(calls[7 + 65], (0x55d650, 0));
        let before = calls.len();
        assert_eq!(sub_55d730_upgrade(&mut state, 3, &script, &mut calls), 1);
        assert_eq!(calls.len(), before);

        let mut state = Sub55d730State::default();
        calls.clear();
        assert_eq!(sub_55d730_upgrade(&mut state, 2, &script, &mut calls), 1);
        assert_eq!(calls[0], (0x566da0, 2));
        assert_eq!(calls[3], (0x56ee10, 208));
        assert_eq!(calls[5], (0x56ee10, 96));
        assert_eq!(calls.len(), 7 + 2 + 2);
        assert_eq!(calls[8], (0x56df30, 0x2000 + 48));
    }

    #[test]
    fn retail_align_upgrade35_sub_55e6c0_shutdown_cleanup() {
        let mut state = Sub55e6c0State {
            dword_9eeb74: 0x10,
            dword_9eeb60: 0x20,
            dword_9eeb68: 0x30,
            object_68_plus60: 5,
            dword_9eeb7c: 0x40,
            dword_9eeb6c: 0x50,
            dword_9eeb80: 0x60,
            dword_9eeb64: 3,
            children: vec![0xA, 0, 0xB],
            dword_9eeb54: 0x70,
            error: None,
        };
        let script = Sub55e6c0Script {
            line_close_probe: false,
            close_handle_ok: true,
            shutdown_result: 0,
        };
        let mut ops = Vec::new();
        assert_eq!(sub_55e6c0_upgrade(&mut state, &script, &mut ops), 0);
        assert_eq!(
            ops,
            vec![
                ("sleep", 1000),
                ("close_line", 0x10),
                ("probe_line", 0x20),
                ("close_port", 0x30),
                ("free", 0x50),
                ("free", 0xA),
                ("free", 0xB),
                ("free", 0x60),
                ("shutdown_line", 0x70),
            ]
        );
        assert_eq!(state.dword_9eeb68, 0);
        assert_eq!(state.dword_9eeb6c, 0);
        assert_eq!(state.dword_9eeb80, 0);
        assert_eq!(state.error, None);

        let mut state = Sub55e6c0State {
            dword_9eeb7c: 0x40,
            dword_9eeb54: 0x70,
            ..Default::default()
        };
        let script = Sub55e6c0Script {
            line_close_probe: false,
            close_handle_ok: false,
            shutdown_result: 0,
        };
        ops.clear();
        assert_eq!(sub_55e6c0_upgrade(&mut state, &script, &mut ops), 0);
        assert_eq!(state.error, Some(Sub55e6c0Error::ClosingModemHandle));
        assert_eq!(
            ops,
            vec![
                ("sleep", 1000),
                ("close_handle", 0x40),
                ("shutdown_line", 0x70),
            ]
        );

        let mut state = Sub55e6c0State {
            dword_9eeb60: 0x20,
            dword_9eeb54: 0x70,
            ..Default::default()
        };
        let script = Sub55e6c0Script {
            line_close_probe: true,
            close_handle_ok: true,
            shutdown_result: 1,
        };
        ops.clear();
        assert_eq!(sub_55e6c0_upgrade(&mut state, &script, &mut ops), 1);
        assert_eq!(state.error, Some(Sub55e6c0Error::LineShutdownFailed));
    }

    #[test]
    fn retail_align_upgrade35_sub_571c50_dirty_flush() {
        let mut events = Vec::new();
        let mut state = Sub571c50State::default();
        assert_eq!(sub_571c50_upgrade(&mut state, &mut events), 1);
        assert!(events.is_empty());

        let mut state = Sub571c50State {
            active: true,
            has_object: true,
            object_offset8: 0,
            object_byte12: 7,
            object_mask80: 0b101,
            object_count132: 4,
            field42: 9,
            counter: 3,
        };
        assert_eq!(sub_571c50_upgrade(&mut state, &mut events), 1);
        assert_eq!(
            events,
            vec![
                Sub571c50Event::Save(3),
                Sub571c50Event::Callback44,
                Sub571c50Event::Callback80Item(0),
                Sub571c50Event::Callback80Item(2),
                Sub571c50Event::ReleaseObject,
            ]
        );
        assert_eq!(state.object_mask80, 0);
        assert_eq!(state.object_byte12, 0);
        assert_eq!(state.active, false);
        assert_eq!(state.field42, 0);
        assert_eq!(state.has_object, false);
        assert_eq!(state.counter, 4);

        let mut state = Sub571c50State {
            active: true,
            has_object: false,
            field42: 9,
            counter: 5,
            ..Default::default()
        };
        events.clear();
        assert_eq!(sub_571c50_upgrade(&mut state, &mut events), 1);
        assert_eq!(
            events,
            vec![Sub571c50Event::Save(5), Sub571c50Event::Callback80Self]
        );
        assert!(!state.active);
        assert_eq!(state.field42, 0);

        let mut state = Sub571c50State {
            active: true,
            has_object: true,
            object_offset8: 1,
            object_byte12: 7,
            object_mask80: 0b101,
            object_count132: 4,
            field42: 9,
            counter: 7,
        };
        events.clear();
        assert_eq!(sub_571c50_upgrade(&mut state, &mut events), 1);
        assert_eq!(
            events,
            vec![Sub571c50Event::Save(7), Sub571c50Event::ReleaseObject]
        );
        assert!(!state.has_object);
        assert_eq!(state.object_byte12, 7);
    }

    #[test]
    fn retail_align_upgrade35_sub_587900_stream_window() {
        let mut state = Sub587900State {
            pending: 2,
            arg: 7,
            shift: 0,
            ..Default::default()
        };
        let mut dst = Vec::new();
        let mut calls = Vec::new();
        let mut flushes = Vec::new();
        let mut fills = Vec::new();
        let mut plan = vec![
            Some((2u32, vec![1u8, 2, 3, 4])),
            Some((4, vec![5, 6, 7, 8])),
        ]
        .into_iter();
        let result = sub_587900_upgrade(
            &mut state,
            3,
            &mut dst,
            |arg| {
                calls.push(arg);
                plan.next().unwrap()
            },
            |arg, pending| flushes.push((arg, pending)),
            |count| fills.push(count),
        );
        assert_eq!(result, 3);
        assert_eq!(dst, vec![1, 2, 5]);
        assert_eq!(flushes, vec![(7, 2)]);
        assert_eq!(calls, vec![7, 7]);
        assert!(fills.is_empty());
        assert_eq!(state.pending, 3);
        assert_eq!(state.position, 1);
        assert_eq!(state.window, 4);

        let mut state = Sub587900State {
            pending: 0,
            arg: 7,
            shift: 2,
            ..Default::default()
        };
        let mut dst = Vec::new();
        let mut fills = Vec::new();
        let mut plan = vec![Some((1u32, vec![9u8; 4])), None].into_iter();
        let result = sub_587900_upgrade(
            &mut state,
            3,
            &mut dst,
            |_| plan.next().unwrap(),
            |_, _| panic!("must not flush"),
            |count| fills.push(count),
        );
        assert_eq!(result, 1);
        assert_eq!(dst, vec![9, 9, 9, 9]);
        assert_eq!(fills, vec![8]);

        let mut state = Sub587900State {
            pending: 5,
            arg: 9,
            shift: 1,
            ..Default::default()
        };
        let mut dst = Vec::new();
        let mut flushes = Vec::new();
        let result = sub_587900_upgrade(
            &mut state,
            0,
            &mut dst,
            |_| panic!("must not refill"),
            |arg, pending| flushes.push((arg, pending)),
            |_| panic!("must not zero"),
        );
        assert_eq!(result, 0);
        assert_eq!(flushes, vec![(9, 5)]);
        assert_eq!(state.pending, 0);
    }

    #[test]
    fn retail_align_upgrade35_sub_588bf4_bitstream_header() {
        let mut buf = vec![0xAAu8; 0x700];
        let mut starts = Vec::new();
        let mut reads = Vec::new();
        let mut plan = [3u32, 2, 0, 0].into_iter();
        let result = sub_588bf4_upgrade(
            0x42,
            &mut buf,
            0x99,
            0x5000,
            |value| starts.push(value),
            |bits| {
                reads.push(bits);
                plan.next().unwrap()
            },
        );
        assert_eq!(result, 0x510);
        assert_eq!(starts, vec![0x99]);
        assert_eq!(reads, vec![1, 4, 4, 6]);
        assert_eq!(read_u32(&buf, 4), 0x42);
        assert_eq!(read_u32(&buf, 8), 8);
        assert_eq!(read_u32(&buf, 12), 3);
        assert_eq!(read_u32(&buf, 16), 30);
        assert_eq!(read_f32_at(&buf, 20), 8.0);
        assert_eq!(read_f32_at(&buf, 0x14), 8.0);
        assert!((read_f32_at(&buf, 0x18) - 8.32).abs() < 1e-5);
        assert!((read_f32_at(&buf, 0x1c) - 8.6528).abs() < 1e-4);
        for offset in [0x114usize, 0x140, 0x144, 0x170, 0x174, 0x50c, 0x680] {
            assert_eq!(read_u32(&buf, offset), 0, "offset {offset:#x} not zeroed");
        }
        assert_eq!(read_u32(&buf, 0), 0x5000);
        assert_eq!(buf[0x684], 0xAA);

        buf.fill(0xAA);
        starts.clear();
        reads.clear();
        let mut plan = [0u32, 0, 7, 10].into_iter();
        let result = sub_588bf4_upgrade(
            0x11,
            &mut buf,
            4,
            0x6000,
            |value| starts.push(value),
            |bits| {
                reads.push(bits);
                plan.next().unwrap()
            },
        );
        assert_eq!(result, 0x510);
        assert_eq!(read_f32_at(&buf, 20), 64.0);
        assert!((read_f32_at(&buf, 0x18) - 64.0 * 1.05).abs() < 1e-4);
        assert_eq!(read_u32(&buf, 16), 32);
    }
}
