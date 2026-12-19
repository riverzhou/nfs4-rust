//! Alignment batch 182: retail 4.50 code in `0x00400000..0x00480000`.
//!
//! Each function restates one `re/decompiled/all/*.c` body as safe Rust.
//! Numeric constants come from the decompiler and, where a global is readable,
//! from `build/rdc/pairfinal.full.bin` (module base `0x400000`).  Calls into
//! subsystems that need a live game object are injected as narrow closures;
//! the ledger snippet records which entries are complete and which keep a
//! callback boundary.
#![allow(dead_code)]

// ---------------------------------------------------------------------------
// Shared small helpers
// ---------------------------------------------------------------------------

fn add3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrackRow {
    /// Floats at byte offsets 0, 4, 8.
    pub pos: [f32; 3],
    /// Floats at byte offsets 12, 16, 20.
    pub side: [f32; 3],
    /// Floats at byte offsets 36, 40, 44.
    pub forward: [f32; 3],
    /// Float at byte offset 48.
    pub surface_a: f32,
    /// Float at byte offset 52.
    pub surface_b: f32,
    /// Float at byte offset 56.
    pub slope_a: f32,
    /// Float at byte offset 60.
    pub slope_b: f32,
    /// Signed dword at byte offset 68.
    pub idx68: i32,
    /// Signed dword at byte offset 72.
    pub idx72: i32,
}

impl TrackRow {
    fn simple(pos: [f32; 3], forward: [f32; 3]) -> Self {
        Self {
            pos,
            side: [0.0; 3],
            forward,
            surface_a: 0.0,
            surface_b: 0.0,
            slope_a: 0.0,
            slope_b: 0.0,
            idx68: 0,
            idx72: 0,
        }
    }
}

// ---------------------------------------------------------------------------
// 0x0042C550: create the two broadcast channel handles on first use
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelAllocState {
    pub slot_f1f4: i32,
    pub slot_f1fc: i32,
    pub handle_f254: i32,
    pub kind_f258: i32,
    pub handle_f25c: i32,
    pub kind_f260: i32,
    pub network_mode: i32,
}

/// If a slot still contains the `-1` sentinel, ask the allocator for 64 bytes.
/// The second allocation is only attempted when `network_mode == 1`.
pub fn sub_42c550_init_channels<F: FnMut(i32) -> i32>(
    state: &mut ChannelAllocState,
    mut allocate: F,
) {
    if state.slot_f1f4 == -1 {
        state.handle_f254 = allocate(64);
        state.kind_f258 = 0;
    }
    if state.network_mode == 1 && state.slot_f1fc == -1 {
        state.handle_f25c = allocate(64);
        state.kind_f260 = 0;
    }
}

// ---------------------------------------------------------------------------
// 0x0042E8C0..0x0042EAF0: per-channel allocation mode/state transitions
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelSlots {
    /// `dword_5CF360[0..6]`.
    pub active: [i32; 6],
    /// `dword_5CF378[0..6]`.
    pub released: [i32; 6],
    /// `dword_5CF274`.
    pub handle_274: i32,
    /// `dword_5CF27C`.
    pub handle_27c: i32,
    /// `dword_5CF2CC[2*i]` for i in 0..6; odd entries stay zero.
    pub links: [i32; 12],
    /// `dword_5CF0D4`, forwarded as the first allocator argument.
    pub allocator_flags: i32,
    /// `dword_7C4CE4`, route selector used by `sub_42EAF0`.
    pub route: i32,
}

impl ChannelSlots {
    pub fn zeroed() -> Self {
        Self {
            active: [0; 6],
            released: [0; 6],
            handle_274: -1,
            handle_27c: -1,
            links: [0; 12],
            allocator_flags: -1,
            route: 0,
        }
    }
}

fn store_channel_slot(slots: &mut ChannelSlots, index: usize, result: i32) {
    match index {
        4 => slots.handle_274 = result,
        5 => slots.handle_27c = result,
        0..=3 => slots.links[2 * index] = result,
        _ => {}
    }
}

fn allocate_into_slot<F: FnMut(i32, i32, i32, i32) -> i32>(
    slots: &mut ChannelSlots,
    index: usize,
    mode: i32,
    mut allocate: F,
) -> Option<i32> {
    if index >= 6 {
        return None;
    }
    let result = allocate(slots.allocator_flags, mode, 0, 64);
    store_channel_slot(slots, index, result);
    Some(result)
}

/// 0x0042E8C0: mark inactive, then allocate in mode 0.
pub fn sub_42e8c0_channel_off<F: FnMut(i32, i32, i32, i32) -> i32>(
    slots: &mut ChannelSlots,
    index: usize,
    allocate: F,
) -> Option<i32> {
    if index >= 6 {
        return None;
    }
    slots.active[index] = 0;
    allocate_into_slot(slots, index, 0, allocate)
}

/// 0x0042E940: mark active, clear the released flag, and release the slot.
pub fn sub_42e940_channel_release<F: FnOnce(i32) -> i32>(
    slots: &mut ChannelSlots,
    index: usize,
    release: F,
) -> Option<i32> {
    if index >= 6 {
        return None;
    }
    slots.active[index] = 1;
    slots.released[index] = 0;
    Some(release(index as i32))
}

/// 0x0042E9C0: mark active and allocate in mode 1.
pub fn sub_42e9c0_channel_on<F: FnMut(i32, i32, i32, i32) -> i32>(
    slots: &mut ChannelSlots,
    index: usize,
    allocate: F,
) -> Option<i32> {
    if index >= 6 {
        return None;
    }
    slots.active[index] = 1;
    allocate_into_slot(slots, index, 1, allocate)
}

/// 0x0042EA40: mark active and allocate in mode 9.
pub fn sub_42ea40_channel_mode9<F: FnMut(i32, i32, i32, i32) -> i32>(
    slots: &mut ChannelSlots,
    index: usize,
    allocate: F,
) -> Option<i32> {
    if index >= 6 {
        return None;
    }
    slots.active[index] = 1;
    allocate_into_slot(slots, index, 9, allocate)
}

/// 0x0042EBA0: mark inactive, clear the released flag, and release the slot.
pub fn sub_42eba0_channel_release<F: FnOnce(i32) -> i32>(
    slots: &mut ChannelSlots,
    index: usize,
    release: F,
) -> Option<i32> {
    if index >= 6 {
        return None;
    }
    slots.active[index] = 0;
    slots.released[index] = 0;
    Some(release(index as i32))
}

/// 0x0042EAF0: route 0/5 -> mode 2, 1 -> mode 4, 4 -> mode 3.
pub fn sub_42eaf0_channel_route<F: FnMut(i32, i32, i32, i32) -> i32>(
    slots: &mut ChannelSlots,
    index: usize,
    allocate: F,
) -> Option<i32> {
    if index >= 6 {
        return None;
    }
    slots.active[index] = 1;
    let mode = match slots.route {
        0 | 5 => 2,
        1 => 4,
        4 => 3,
        _ => return None,
    };
    allocate_into_slot(slots, index, mode, allocate)
}

// ---------------------------------------------------------------------------
// 0x00427BE0: select a menu byte index
// ---------------------------------------------------------------------------

/// `v5 = base + 12 + 27`, or `base + 12 + 29` only when two-player is active
/// and the third flag is set.  The selected byte is then set to one.
pub fn sub_427be0_select<F: FnOnce()>(
    base: i32,
    third_flag: i32,
    multiplayer: i32,
    flags: &mut [u8],
    call: F,
) -> i32 {
    let index = if multiplayer == 1 {
        base + 12 + if third_flag != 0 { 29 } else { 27 }
    } else {
        base + 12 + 27
    };
    call();
    if let Some(flag) = usize::try_from(index).ok().and_then(|i| flags.get_mut(i)) {
        *flag = 1;
    }
    index
}

// ---------------------------------------------------------------------------
// 0x00432510: walk 52-byte descriptors
// ---------------------------------------------------------------------------

/// `count = *a1`; starting at `*a1 + 1` (the dword at +4) walk `count` entries
/// spaced 52 bytes apart, passing the dwords at +32 and +40 to the callee.
/// Returns the final cursor (`first + 52*count`).
pub fn sub_432510_walk<F: FnMut(i32, i32)>(
    count: i32,
    first: i32,
    entries: &[(i32, i32)],
    mut visit: F,
) -> i32 {
    let mut cursor = first;
    if count > 0 {
        for &(left, right) in entries.iter().take(count as usize) {
            visit(left, right);
            cursor = cursor.wrapping_add(52);
        }
    }
    cursor
}

// ---------------------------------------------------------------------------
// 0x00440840: store a point and its distance-derived gauge value
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct PointUpdate {
    pub point: [i32; 3],
    pub scaled: f32,
    pub counter: i32,
    pub debug_writes: u32,
}

/// Copies the three dwords, then stores `distance * scale + base` at +84.
/// The debug branch runs when the counter reaches 5 and resets it to zero.
pub fn sub_440840_update(
    state: &mut PointUpdate,
    point: [i32; 3],
    distance: f32,
    base: f32,
    scale: f32,
) {
    state.point = point;
    state.scaled = distance * scale + base;
    state.counter = state.counter.wrapping_add(1);
    if state.counter == 5 {
        state.counter = 0;
        state.debug_writes = state.debug_writes.wrapping_add(1);
    }
}

// ---------------------------------------------------------------------------
// 0x004435C0: read seven tuning floats, defaulting every slot to zero
// ---------------------------------------------------------------------------

/// The seven globals start at `dword_661A30` and are consecutive dwords.
/// The caller supplies a lookup closure because each lookup first resolves a
/// named configuration entry and then reads its float.
pub fn sub_4435c0_read_tune<F: FnMut(usize) -> Option<f32>>(
    enabled: bool,
    mut read: F,
) -> Option<[f32; 7]> {
    if !enabled {
        return None;
    }
    let mut out = [0.0f32; 7];
    for (slot, value) in out.iter_mut().enumerate() {
        if let Some(v) = read(slot) {
            *value = v;
        }
    }
    Some(out)
}

// ---------------------------------------------------------------------------
// 0x00450910: comparator using the two values returned by sub_473030
// ---------------------------------------------------------------------------

/// Equal returns `a ^ b` (zero); descending returns 1 and ascending -1.
pub fn sub_450910_compare(first: i32, second: i32) -> i32 {
    if first == second {
        second ^ first
    } else if first >= second {
        1
    } else {
        -1
    }
}

// ---------------------------------------------------------------------------
// 0x004516E0: advance a cursor until the probe fails or a target is hit
// ---------------------------------------------------------------------------

/// While the probe returns non-zero, increment the cursor.  A hit is reported
/// only when `has_target` is non-zero; otherwise a zero probe resets the
/// cursor to zero and returns false.
pub fn sub_4516e0_advance<F: FnMut(i32) -> i32>(
    cursor: &mut i32,
    limit: i32,
    has_target: bool,
    mut probe: F,
) -> bool {
    if *cursor == 0 {
        return false;
    }
    loop {
        let value = probe(limit);
        *cursor = cursor.wrapping_add(1);
        if value != 0 && has_target {
            return true;
        }
        if value == 0 {
            break;
        }
    }
    *cursor = 0;
    false
}

// ---------------------------------------------------------------------------
// 0x00452A60: post-decode result of the two record arrays
// ---------------------------------------------------------------------------

/// `a5` and `a3` start at -1.  A failed first decode leaves both at -1.  On a
/// valid slot, +2 goes to `a5` and +7 goes to `a3`; the tail probe decides the
/// boolean result and, when true, requires the +2 value to be zero.
pub fn sub_452a60_decode_result(decoded: Option<(i32, i32)>, tail_flag: bool) -> (i32, i32, bool) {
    let (first, second) = match decoded {
        Some((primary, secondary)) if primary != -1 => (primary, secondary),
        _ => return (-1, -1, false),
    };
    if tail_flag {
        (first, second, first == 0)
    } else {
        (first, second, true)
    }
}

// ---------------------------------------------------------------------------
// 0x0045E1B0: append a body and run the broad-phase overlap callback
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct BroadPhaseBody {
    pub id: i32,
    pub enabled: bool,
    pub pos: [f32; 3],
    pub radius: f32,
}

/// Adds `body` to the end of `bodies`, calling `on_overlap` for each earlier
/// body whose three axis deltas are strictly below the sum of both radii.
/// The network/shared filter skips the geometric test when both bodies are
/// enabled, the mode is 2, sharing is enabled, and the id matches.
pub fn sub_45e1b0_insert<F: FnMut(&BroadPhaseBody, &BroadPhaseBody)>(
    bodies: &mut Vec<BroadPhaseBody>,
    body: BroadPhaseBody,
    mode_82651c: i32,
    share_flag_8527c4: i32,
    shared_id_7c4d24: i32,
    mut on_overlap: F,
) -> usize {
    let count = bodies.len();
    for other in bodies.iter() {
        let skip = body.enabled
            && mode_82651c == 2
            && share_flag_8527c4 != 0
            && shared_id_7c4d24 == body.id
            && other.enabled;
        if !skip {
            let sum = body.radius + other.radius;
            if (body.pos[2] - other.pos[2]).abs() < sum
                && (body.pos[0] - other.pos[0]).abs() < sum
                && (body.pos[1] - other.pos[1]).abs() < sum
            {
                on_overlap(&body, other);
            }
        }
    }
    bodies.push(body);
    count
}

// ---------------------------------------------------------------------------
// 0x0045E400: select the minimum-cost entry of a 379-entry course table
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CourseCandidate {
    pub id: i32,
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

/// The first entry initializes the minimum.  A later entry replaces it only
/// on a strict smaller value; a zero score stops the scan immediately.
pub fn sub_45e400_select<F: FnMut(i32, i32, i32, i32, i32, i32) -> i32>(
    a1: i32,
    a2: i32,
    a3: i32,
    candidates: &[CourseCandidate],
    mut cost: F,
) -> Option<i32> {
    let first = *candidates.first()?;
    let mut best_cost = cost(a1, a2, first.x, a3, first.y, first.z);
    let mut best = 0usize;
    for (index, candidate) in candidates.iter().enumerate().skip(1) {
        let value = cost(a1, a2, candidate.x, a3, candidate.y, candidate.z);
        if value < best_cost {
            best_cost = value;
            best = index;
            if value == 0 {
                break;
            }
        }
    }
    Some(candidates[best].id)
}

// ---------------------------------------------------------------------------
// 0x00463CE0: boolean gate composed of a flag and a probe
// ---------------------------------------------------------------------------

pub fn sub_463ce0_gate<F: FnOnce() -> i32>(flag_68210c: i32, probe: F) -> i32 {
    if flag_68210c == 0 {
        return 1;
    }
    if probe() != 0 {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x004660E0: attenuation switch for a sound level
// ---------------------------------------------------------------------------

/// `base` is the value returned by `sub_466090`.  The two decimal constants
/// read from pairfinal are 0.5 (`0x3f000000`) and 0.25 (`0x3e800000`).
pub fn sub_4660e0_attenuate(
    base: f32,
    channel_mode: i32,
    v9: f32,
    v10: f32,
    v11: f32,
    v12: f32,
) -> f32 {
    match channel_mode {
        0 => base - base * v10,
        1 => base - (v10 + v9) * 0.5f32 * base,
        2 | 3 => base - (v11 + v12) * 0.5f32 * base,
        4 => base - (v11 + v12 + v10 + v9) * 0.25f32 * base,
        _ => base,
    }
}

// ---------------------------------------------------------------------------
// 0x004713D0: clear network endpoint tokens
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EndpointTokens {
    pub c98: i32,
    pub c9c: i32,
    pub ca0: i32,
    pub ca4: i32,
}

/// Returns `(out_flag, return_value, new_tokens)`.  `probe_nonzero` is the
/// result of `sub_4819F0(1) != 0`.
pub fn sub_4713d0_process(
    kind: i32,
    tokens: EndpointTokens,
    probe_nonzero: bool,
) -> (u8, i32, EndpointTokens) {
    let mut out = 0u8;
    if kind == 3 {
        out = 1;
        return (out, 0, tokens);
    }
    if kind == 1 {
        out = 1;
        if probe_nonzero {
            return (out, 0, tokens);
        }
        let mut next = tokens;
        if next.c9c == next.c98 {
            next.c9c = 0;
        }
        if next.c98 == next.ca0 {
            next.ca0 ^= next.c98;
        }
        if next.ca4 == next.c98 {
            next.ca4 = 0;
        }
        if next.ca0 == next.c9c {
            next.ca0 = 0;
        }
        if next.c9c == next.ca4 {
            next.ca4 ^= next.c9c;
        }
        if next.ca4 == next.ca0 {
            next.ca4 = 0;
        }
        return (out, 3, next);
    }
    (out, 0, tokens)
}

// ---------------------------------------------------------------------------
// 0x00478EC0: network option probe
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NetProbeFlags {
    pub selector_68c44c: i32,
    pub flag_7c4bb4: i32,
    pub flag_7c4b60: i32,
}

/// `out` mirrors the optional second parameter of the original function.
pub fn sub_478ec0_probe<F: FnOnce() -> i32>(
    a1: u32,
    out: Option<&mut u8>,
    state: &mut NetProbeFlags,
    query: F,
) -> i32 {
    if a1 == 0 {
        return 0;
    }
    let mut out = out;
    if a1 <= 1 {
        let value = query();
        if value != 0 {
            if value == 1 {
                if let Some(slot) = out.as_deref_mut() {
                    *slot = 1;
                }
                if state.selector_68c44c != 0 {
                    state.flag_7c4bb4 = 0;
                } else {
                    state.flag_7c4b60 = 0;
                }
                return 2;
            }
            if let Some(slot) = out.as_deref_mut() {
                *slot = 0;
            }
        } else {
            if let Some(slot) = out.as_deref_mut() {
                *slot = 1;
            }
            if state.selector_68c44c != 0 {
                state.flag_7c4bb4 = 1;
            } else {
                state.flag_7c4b60 = 1;
            }
        }
        return 2;
    }
    if a1 != 3 {
        return 0;
    }
    if let Some(slot) = out.as_deref_mut() {
        *slot = 1;
    }
    2
}

// ---------------------------------------------------------------------------
// 0x0047EBE0: toggle a chat/list filter and resolve its label
// ---------------------------------------------------------------------------

/// Returns `(return_value, resolved_name_pointer)`.  Toggling from non-zero to
/// zero also forces the resolver argument to zero.
pub fn sub_47ebe0_toggle<F: FnOnce(i32) -> u32>(
    toggle: &mut i32,
    name_id: i32,
    resolve_name: F,
) -> (i32, u32) {
    let resolved_id = if *toggle != 0 {
        *toggle = 0;
        0
    } else {
        *toggle = 1;
        name_id
    };
    (2, resolve_name(resolved_id))
}

// ---------------------------------------------------------------------------
// 0x00407FD0: threat score and score-table selection
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThreatCandidate {
    /// Result of `sub_41C9C0`; the score uses its absolute value.
    pub distance: i32,
    /// Set bit 2 of the byte at +504.
    pub flag_504_4: bool,
    /// `**(... + 1460) == 1`.
    pub command_kind_one: bool,
    /// Number of children whose byte at +504 has bit 2 set.
    pub flagged_children: usize,
    /// Value passed as the fourth argument of the action call.
    pub target_id: i32,
}

impl ThreatCandidate {
    pub fn score(&self) -> i32 {
        let distance = i64::from(self.distance);
        let mut score = 2000i64 - distance.abs();
        if self.flag_504_4 {
            score += 200;
        }
        if self.command_kind_one {
            score += 1000;
        }
        score += 200i64 * self.flagged_children as i64;
        // The game values are small; saturating mirrors the 32-bit store in
        // the original without panicking on arithmetic overflow.
        score.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
    }
}

/// Strict `>` replacement starting from zero; `None` means the original would
/// take the "no threat" branch (`v8 <= 0`).
pub fn sub_407fd0_select(threats: &[ThreatCandidate]) -> Option<usize> {
    let mut best_score = 0i32;
    let mut best = None;
    for (index, threat) in threats.iter().enumerate() {
        let score = threat.score();
        if score > best_score {
            best_score = score;
            best = Some(index);
        }
    }
    best
}

/// Reproduces the two `sub_407AA0` calls at the tail.  The first parameter of
/// that callee is the owner pointer, supplied here as `owner`.
pub fn sub_407fd0_emit<FA: FnMut(i32, i32, i32, i32, i32, i32), FN: FnMut()>(
    owner: i32,
    threats: &[ThreatCandidate],
    has_control_816: bool,
    mut action: FA,
    mut notify: FN,
) -> Option<usize> {
    let best = sub_407fd0_select(threats);
    if let Some(index) = best {
        if has_control_816 {
            notify();
        }
        action(owner, 5, 0, threats[index].target_id, 100, 0);
    }
    action(owner, 3, 0, 0, 0, 0);
    best
}

// ---------------------------------------------------------------------------
// 0x0042DF90: 0..127 level from a bounded ratio
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub42df90Call {
    pub selector: i32,
    pub second: i32,
    pub level: i32,
    pub a4: i32,
    pub a3: i32,
}

/// Returns `None` when `dword_5AEBF4 == 0` (the original returns immediately).
pub fn sub_42df90_level(value: i32, boost_flag_7c4be4: i32, enabled: i32) -> Option<i32> {
    if enabled == 0 {
        return None;
    }
    let limit = if boost_flag_7c4be4 != 0 { 10000 } else { 5625 };
    if value >= limit {
        Some(0)
    } else {
        Some(127 * (limit - value) / limit)
    }
}

pub fn sub_42df90_call(
    value: i32,
    result_nonzero: bool,
    network_mode_7c4bec: i32,
    flags_7c4d30: i32,
    a4: i32,
    a3: i32,
    enabled: i32,
    boost_flag_7c4be4: i32,
) -> Option<Sub42df90Call> {
    let level = sub_42df90_level(value, boost_flag_7c4be4, enabled)?;
    let guarded = (flags_7c4d30 & 0x40) != 0 || (flags_7c4d30 & 0x80) != 0;
    let (selector, second) = if guarded && network_mode_7c4bec <= 1 {
        if result_nonzero && network_mode_7c4bec == 1 {
            (17, 127)
        } else {
            (16, 127)
        }
    } else if result_nonzero && network_mode_7c4bec == 1 {
        (17, 3)
    } else {
        (16, 3)
    };
    Some(Sub42df90Call {
        selector,
        second,
        level,
        a4,
        a3,
    })
}

// ---------------------------------------------------------------------------
// 0x004413C0: vehicle-state transition decision
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sub4413c0Action {
    None,
    E5d0(i32),
    Ed80(i32),
    F2c0(i32),
    Ed10(i32),
}

/// `current` is `*(dword_661958[index])` (or `None` when the pointer is null),
/// `next` is `dword_660DF0[2*current + index]`, and `state25_busy` is whether
/// the first global slot is non-null and its +668 field is non-zero.
pub fn sub_4413c0_dispatch(
    a1: i32,
    flag_7c4d30_20: bool,
    current: Option<i32>,
    next: Option<i32>,
    state25_busy: bool,
) -> (i32, Sub4413c0Action) {
    let Some(state) = current else {
        return (0, Sub4413c0Action::None);
    };
    let Some(next_state) = next else {
        return (0, Sub4413c0Action::None);
    };
    if next_state == 0 {
        return (next_state, Sub4413c0Action::None);
    }
    if flag_7c4d30_20 {
        match state {
            25 => {
                if state25_busy {
                    (a1, Sub4413c0Action::Ed10(next_state))
                } else {
                    (a1, Sub4413c0Action::Ed80(next_state))
                }
            }
            26 => (a1, Sub4413c0Action::E5d0(next_state)),
            27 | 28 | 29 => (a1, Sub4413c0Action::Ed80(next_state)),
            30 => (a1, Sub4413c0Action::F2c0(next_state)),
            31 => (a1, Sub4413c0Action::Ed10(next_state)),
            _ => (a1, Sub4413c0Action::None),
        }
    } else if state == 31 {
        (a1, Sub4413c0Action::Ed10(next_state))
    } else {
        (a1, Sub4413c0Action::None)
    }
}

// ---------------------------------------------------------------------------
// 0x0045EE00 / 0x00460A10 / 0x00463750 / 0x004649D0 / 0x004668C0
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResetFlags {
    pub dword_7c4d3c: i32,
    pub byte_681808: u8,
}

/// 0x0045EE00
pub fn sub_45ee00_reset<F: FnOnce(i32)>(a1: i32, flags: &mut ResetFlags, call: F) -> i32 {
    flags.dword_7c4d3c = 0;
    flags.byte_681808 = 0;
    call(a1);
    0
}

/// 0x00460A10: if the flag is set, call the cleanup with the flag address and
/// argument zero, then clear it.  The returned value is always zero.
pub fn sub_460a10_release<F: FnOnce(i32, &mut u8)>(flag: &mut u8, call: F) -> i32 {
    if *flag != 0 {
        call(0, flag);
        *flag = 0;
    }
    0
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HandlerState {
    pub field_88: i32,
}

/// 0x00463750
pub fn sub_463750_dispatch<F: FnOnce(i32)>(
    a1: i32,
    out: &mut u8,
    handler: &mut HandlerState,
    call: F,
) -> i32 {
    if a1 != 0 {
        *out = 1;
        handler.field_88 = 5;
        call(a1);
    }
    0
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VersionCopyState {
    pub dword_68bfd4: i32,
    pub dword_72b830: i32,
    pub dword_72b848: i32,
    pub dword_72b84c: i32,
}

/// 0x004649D0
pub fn sub_4649d0_copy<F: FnOnce()>(state: &mut VersionCopyState, init: F) -> i32 {
    init();
    state.dword_72b830 = state.dword_68bfd4;
    state.dword_72b848 = state.dword_68bfd4;
    state.dword_72b84c = state.dword_68bfd4;
    0
}

/// 0x004668C0
pub fn sub_4668c0_reset<F: FnOnce(i32, i32) -> i32>(
    a1: i32,
    byte_6833c8: &mut u8,
    reset: F,
) -> i32 {
    let result = reset(a1, 2112);
    *byte_6833c8 = 0xff;
    result
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RetroSelection {
    pub dword_68ab08: usize,
    pub table_68be08: Vec<i32>,
    pub dword_7c4ce0: i32,
}

/// 0x00475ED0
pub fn sub_475ed0_sync<F: FnOnce()>(state: &mut RetroSelection, after: F) -> i32 {
    if let Some(&value) = state.table_68be08.get(state.dword_68ab08) {
        state.dword_7c4ce0 = value;
    }
    after();
    0
}

// ---------------------------------------------------------------------------
// 0x0043B700 / 0x0043B820: radial extra push with refinement callbacks
// ---------------------------------------------------------------------------

pub fn sub_43b700_radial<FA: FnMut(&mut [f32; 3]), FB: FnMut(&mut [f32; 3], [f32; 3])>(
    pos: [f32; 3],
    offset: [f32; 3],
    mut adjust: FA,
    mut resolve: FB,
) -> [f32; 3] {
    let minus = sub3(pos, offset);
    let mut plus = add3(pos, offset);
    adjust(&mut plus);
    resolve(&mut plus, minus);
    let mut out = sub3(plus, offset);
    adjust(&mut out);
    out
}

pub fn sub_43b820_radial<FA: FnMut(&mut [f32; 3]), FB: FnMut(&mut [f32; 3], [f32; 3])>(
    pos: [f32; 3],
    offset: [f32; 3],
    mut adjust: FA,
    mut resolve: FB,
) -> [f32; 3] {
    let plus = add3(pos, offset);
    let mut minus = sub3(pos, offset);
    adjust(&mut minus);
    resolve(&mut minus, plus);
    let mut out = add3(minus, offset);
    adjust(&mut out);
    out
}

/// Scale the table row's forward vector by the object scale and unpack the
/// three adjacent floats at offsets 36, 40 and 44.
pub fn sub_43b700_offset(row: &TrackRow, scale: f32) -> [f32; 3] {
    [
        row.forward[0] * scale,
        row.forward[1] * scale,
        row.forward[2] * scale,
    ]
}

// ---------------------------------------------------------------------------
// 0x0041E2A0 / 0x0041E3C0: base position plus direction times scalar
// ---------------------------------------------------------------------------

/// The float triple at row offsets 0, 4, 8 plus the triple at 36, 40, 44
/// multiplied by the scale argument (from `sub_41C590` at the call site).
pub fn sub_41e2a0_position(row: &TrackRow, scale: f32) -> [f32; 3] {
    [
        row.pos[0] + row.forward[0] * scale,
        row.pos[1] + row.forward[1] * scale,
        row.pos[2] + row.forward[2] * scale,
    ]
}

/// Same layout as `sub_41E2A0`; the scale comes from `sub_41E0D0` at the call
/// site and is passed explicitly here.
pub fn sub_41e3c0_position(row: &TrackRow, scale: f32) -> [f32; 3] {
    [
        row.pos[0] + row.forward[0] * scale,
        row.pos[1] + row.forward[1] * scale,
        row.pos[2] + row.forward[2] * scale,
    ]
}

// ---------------------------------------------------------------------------
// 0x0040E340: velocity decay and basis update
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct BodyDynamics {
    pub word_420: u16,
    /// Signed dword at +128, compared against `1063675494` (0x3f666666).
    pub gate_bits: i32,
    pub f1296: f32,
    pub f1300: f32,
    pub f1252: f32,
    pub f1280: f32,
    pub f1124: f32,
    pub b1104: u8,
    pub b1105: u8,
    pub b1108: u8,
    pub b1109: u8,
    pub b1260: u8,
    pub f412: f32,
    /// Floats at +1076, +1080, +1084.
    pub velocity: [f32; 3],
    pub f1092: f32,
    /// Columns `[52,56,60]`, `[64,68,72]`, `[76,80,84]`.
    pub rot_cols: [[f32; 3]; 3],
    /// Floats written at +20, +24, +28.
    pub out_20: [f32; 3],
    /// Columns `[13,14,15]`, `[16,17,18]`, `[19,20,21]`.
    pub basis_cols: [[f32; 3]; 3],
    /// Floats at +272, +273, +274.
    pub angular: [f32; 3],
    /// Floats written at +22, +23, +24.
    pub rot_out: [f32; 3],
}

/// Returns true when the guarded body executed.  The double constants are the
/// pairfinal values: 22.3515, 0.98, 0.95, 0.85, 0.5, 5.0, -10.0, 0.1, 0.2.
pub fn sub_40e340_update(body: &mut BodyDynamics) -> bool {
    if body.word_420 != 0 || body.gate_bits < 1_063_675_494 {
        return false;
    }
    body.f1296 = 0.0;
    body.f1300 = 0.0;
    body.f1252 = 0.0;
    body.f1280 = 0.0;
    body.f1124 = 0.0;
    body.b1104 = 0;
    body.b1108 = 0;
    body.b1109 = 0;
    body.b1105 = 0xff;
    body.b1260 |= 2;

    let mut v1076 = body.velocity[0];
    let v1080 = body.velocity[1];
    let mut v1084 = body.velocity[2];
    if f64::from(body.f412) >= 22.3515 {
        v1084 *= 0.98;
    } else {
        v1084 *= 0.95;
    }
    v1076 *= 0.85;
    let mut v1092 = body.f1092 * 0.5;
    let v6 = f64::from(v1084);
    if v6 >= 5.0 || v6 <= -10.0 {
        body.f1300 = v1084.abs() * 0.1;
    } else {
        v1084 = (v6 * 0.5) as f32;
    }
    if f64::from(v1092.abs()) > 0.2 {
        body.f1300 = v1092.abs() + body.f1300;
    }
    let v8 = v1076.abs();
    if v1084.abs() < v8 {
        body.f1296 = v8;
        body.f1300 = v8;
        v1076 *= 0.2;
    }
    body.velocity = [v1076, v1080, v1084];
    body.f1092 = v1092;

    let v0 = f64::from(v1076);
    let v1 = f64::from(v1080);
    let v2 = f64::from(v1084);
    for axis in 0..3 {
        let out = v0 * f64::from(body.rot_cols[0][axis])
            + v1 * f64::from(body.rot_cols[1][axis])
            + v2 * f64::from(body.rot_cols[2][axis]);
        body.out_20[axis] = out as f32;
    }
    for axis in 0..3 {
        let out = f64::from(body.angular[0]) * f64::from(body.basis_cols[0][axis])
            + f64::from(body.angular[1]) * f64::from(body.basis_cols[1][axis])
            + f64::from(body.angular[2]) * f64::from(body.basis_cols[2][axis]);
        body.rot_out[axis] = out as f32;
    }
    let _ = &mut v1092;
    true
}

// ---------------------------------------------------------------------------
// 0x0043F860: snap a track row to a 30-row bucket and interpolate a point
// ---------------------------------------------------------------------------

pub fn sub_43f860_sample(
    node: i32,
    track_len: i32,
    branch_b: bool,
    rows: &[TrackRow],
) -> (i32, [f32; 3]) {
    let mut v4 = node + 15;
    if v4 >= track_len {
        v4 -= track_len;
    }
    let mut v5 = v4 - (v4 % 30);
    if v5 < 0 {
        v5 += track_len;
    } else if v5 >= track_len {
        v5 -= track_len;
    }
    let row = rows[v5 as usize];
    let base = row.pos;
    let mut result = [0.0f32; 3];
    for axis in 0..3 {
        let factor = if branch_b {
            f64::from(row.idx72) * f64::from(row.slope_b)
        } else {
            f64::from(row.idx68) * f64::from(row.slope_a)
        };
        let moved = if branch_b {
            f64::from(base[axis]) + factor * f64::from(row.forward[axis])
        } else {
            f64::from(base[axis]) - factor * f64::from(row.forward[axis])
        };
        let with_side = moved as f32 + row.side[axis] * 3.0f32;
        result[axis] = with_side;
    }
    (v5, result)
}

// ---------------------------------------------------------------------------
// 0x0045DC20: 8-corner footprint and 18 derived averages
// ---------------------------------------------------------------------------

/// Produces 42 floats: 24 corner coordinates from half extents `(hx, hy, hz)`
/// followed by 18 sums of four corners times 0.25.  `mode` is the dword at
/// +160: 1 uses 0.75/0.5/0.8 proportions, 2 collapses to the vertical axis,
/// and everything else uses the diamond corners.
pub fn sub_45dc20_footprint(hx: f32, hy: f32, hz: f32, mode: i32) -> [f32; 42] {
    let mut a = [0.0f32; 42];
    a[0] = -hx;
    a[1] = -hy;
    a[2] = hz;
    a[3] = hx;
    a[4] = -hy;
    a[5] = hz;
    a[6] = hx;
    a[7] = -hy;
    a[8] = -hz;
    a[9] = -hx;
    a[10] = -hy;
    a[11] = -hz;
    match mode {
        1 => {
            a[12] = -hx * 0.75f32;
            a[13] = hy * 0.5f32;
            a[14] = hz * 0.8f32;
            a[15] = hx * 0.75f32;
            a[16] = hy * 0.5f32;
            a[17] = hz * 0.8f32;
            a[18] = hx;
            a[19] = hy;
            a[20] = -hz * 0.8f32;
            a[21] = -hx;
            a[22] = hy;
            a[23] = -hz * 0.8f32;
        }
        2 => {
            for corner in 0..4 {
                a[12 + corner * 3] = 0.0;
                a[13 + corner * 3] = hy;
                a[14 + corner * 3] = 0.0;
            }
        }
        _ => {
            a[12] = -hx;
            a[13] = hy;
            a[14] = hz;
            a[15] = hx;
            a[16] = hy;
            a[17] = hz;
            a[18] = hx;
            a[19] = hy;
            a[20] = -hz;
            a[21] = -hx;
            a[22] = hy;
            a[23] = -hz;
        }
    }
    let sum4 = |a: &[f32; 42], i0: usize, i1: usize, i2: usize, i3: usize| {
        (a[i0] + a[i1] + a[i2] + a[i3]) * 0.25f32
    };
    a[24] = sum4(&a, 0, 3, 12, 15);
    a[25] = sum4(&a, 1, 4, 13, 16);
    a[26] = sum4(&a, 2, 5, 14, 17);
    a[27] = sum4(&a, 6, 9, 18, 21);
    a[28] = sum4(&a, 7, 10, 19, 22);
    a[29] = sum4(&a, 8, 11, 20, 23);
    a[30] = sum4(&a, 0, 9, 12, 21);
    a[31] = sum4(&a, 1, 10, 13, 22);
    a[32] = sum4(&a, 2, 11, 14, 23);
    a[33] = sum4(&a, 3, 6, 15, 18);
    a[34] = sum4(&a, 4, 7, 16, 19);
    a[35] = sum4(&a, 5, 8, 17, 20);
    a[36] = sum4(&a, 12, 15, 18, 21);
    a[37] = sum4(&a, 13, 16, 19, 22);
    a[38] = sum4(&a, 14, 17, 20, 23);
    a[39] = sum4(&a, 0, 3, 6, 9);
    a[40] = sum4(&a, 1, 4, 7, 10);
    a[41] = sum4(&a, 2, 5, 8, 11);
    a
}

// ---------------------------------------------------------------------------
// 0x0041A290: track-edge indicator decays
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StageIndicators {
    pub dword_5cce98: i32,
    pub dword_5cce9c: i32,
    pub dword_5ccea0: i32,
}

/// `stage` is the dword at +1476 and `threshold` is the float at +144.
/// `rows[0]` plays the role of `dword_64F1A4 + 84 * row_index`.
pub fn sub_41a290_update(stage: i32, threshold: f32, row: &TrackRow, state: &mut StageIndicators) {
    let back = 6 - row.idx68;
    let forward = row.idx72 + 7;
    let low_value = f64::from(row.surface_a) - f64::from(row.idx68) * f64::from(row.slope_a);
    let high_value = f64::from(row.surface_b) - f64::from(row.idx72) * f64::from(row.slope_b);
    let threshold = f64::from(threshold);

    let v1 = stage - 1;
    if v1 == back || v1 == forward {
        let old = state.dword_5cce98;
        state.dword_5cce98 = old - 30;
        if low_value < threshold {
            state.dword_5cce98 = old - 30 - 50;
        }
    }
    if back == stage || forward == stage {
        state.dword_5cce9c -= 30;
        let below = if stage < 7 {
            low_value < threshold
        } else {
            high_value < threshold
        };
        if below {
            state.dword_5cce9c -= 50;
        }
    }
    let v4 = stage + 1;
    if v4 == back || v4 == forward {
        let old = state.dword_5ccea0;
        state.dword_5ccea0 = old - 30;
        if high_value < threshold {
            state.dword_5ccea0 = old - 30 - 50;
        }
    }
    let v7 = stage - 1;
    if v7 < back || v7 > forward {
        state.dword_5cce98 -= 200;
    }
    if back > stage || forward < stage {
        state.dword_5cce9c -= 200;
    }
    let v8 = stage + 1;
    if v8 < back || v8 > forward {
        state.dword_5ccea0 -= 200;
    }
}

// ---------------------------------------------------------------------------
// Callback adapters (each call site is kept as a narrow closure)
// ---------------------------------------------------------------------------

/// 0x004731D0
pub fn sub_4731d0_forward<F: FnOnce(i32, i32) -> i32>(a1: i32, a2: i32, call: F) -> i32 {
    call(a1, a2 + 31)
}

/// 0x00475E70
pub fn sub_475e70_forward<F: FnOnce(i32, i32) -> i32>(a1: i32, call: F) -> i32 {
    call(a1, 0)
}

/// 0x00472530
pub fn sub_472530_forward<F: FnOnce(i32, i32, i32) -> i32>(a1: i32, a2: i32, call: F) -> f32 {
    call(a1, a2, 4) as f32
}

/// 0x00472560
pub fn sub_472560_forward<F: FnOnce(i32, i32, i32) -> i32>(a1: i32, a2: i32, call: F) -> f32 {
    call(a1, 0, a2) as f32
}

/// 0x0045FC90
pub fn sub_45fc90_forward<F: FnOnce(i32, i32) -> i32>(a1: i32, a2: i32, call: F) -> i32 {
    call(a2, a1 - 3)
}

/// 0x00466090
pub fn sub_466090_forward<F: FnOnce(i32, i32, i32, i32, i32) -> i32>(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    call: F,
) -> f32 {
    call(a3, a4, a1, a2, a4) as f32
}

/// 0x00479820
pub fn sub_479820_listener<F: FnOnce(i32, i32) -> i32>(
    a1: i32,
    a2: i32,
    a3: i16,
    flag_68c3f4: &mut i32,
    call: F,
) -> i32 {
    if a3 == 13 {
        *flag_68c3f4 = 1;
    }
    call(a2, a1)
}

/// 0x0047F3C0
pub fn sub_47f3c0_listener<F: FnOnce(i32, i32) -> i32>(
    a1: i32,
    a2: i32,
    a3: i16,
    flag_726bb4: &mut i32,
    call: F,
) -> i32 {
    if a3 == 13 {
        *flag_726bb4 = 0;
    }
    call(a2, a1)
}

/// 0x0046FB70
pub fn sub_46fb70_after<F: FnOnce()>(a1: i32, call: F) -> i32 {
    call();
    a1
}

/// 0x0046FBF0
pub fn sub_46fbf0_after<F: FnOnce()>(a1: i32, call: F) -> i32 {
    call();
    a1
}

/// 0x0046FC70
pub fn sub_46fc70_after<F: FnOnce()>(a1: i32, call: F) -> i32 {
    call();
    a1
}

/// 0x0046FD90
pub fn sub_46fd90_after<F: FnOnce()>(call: F) -> i32 {
    call();
    0
}

/// 0x00477520
pub fn sub_477520_after<F: FnOnce()>(call: F) -> i32 {
    call();
    0
}

/// 0x0047ED60
pub fn sub_47ed60_after<F: FnOnce()>(call: F) -> i32 {
    call();
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f32_bits(value: f32) -> u32 {
        value.to_bits()
    }

    #[test]
    fn channel_alloc_and_slot_transitions_match_pairfinal_values() {
        // pairfinal: 5CF1F4=-1, 5CF1FC=-1, 5CF254=1022, 5CF258=0, 5CF25C=-1,
        // 5CF260=-1, 7C4BEC=0.  The single-player path allocated only the first.
        let mut state = ChannelAllocState {
            slot_f1f4: -1,
            slot_f1fc: -1,
            handle_f254: -1,
            kind_f258: -1,
            handle_f25c: -1,
            kind_f260: -1,
            network_mode: 0,
        };
        let mut sizes = Vec::new();
        sub_42c550_init_channels(&mut state, |size| {
            sizes.push(size);
            1022
        });
        assert_eq!(sizes, [64]);
        assert_eq!(state.handle_f254, 1022);
        assert_eq!(state.kind_f258, 0);
        assert_eq!(state.handle_f25c, -1);
        assert_eq!(state.kind_f260, -1);
        state.network_mode = 1;
        sub_42c550_init_channels(&mut state, |_| {
            sizes.push(64);
            1023
        });
        assert_eq!(sizes, [64, 64, 64]);
        assert_eq!(state.handle_f25c, 1023);
        assert_eq!(state.kind_f260, 0);
        // Both sentinels are unchanged; a third call still allocates both
        // handles again exactly as the two independent guards do.
        sub_42c550_init_channels(&mut state, |_| {
            sizes.push(64);
            1024
        });
        assert_eq!(sizes, [64, 64, 64, 64, 64]);
        assert_eq!(state.handle_f254, 1024);
        assert_eq!(state.handle_f25c, 1024);
    }

    #[test]
    fn channel_slot_helpers_use_modes_0_1_9_and_route_table() {
        let mut slots = ChannelSlots::zeroed();
        let mut calls = Vec::new();
        let mut alloc = |a: i32, b: i32, c: i32, d: i32| {
            calls.push((a, b, c, d));
            700 + b
        };
        assert_eq!(sub_42e8c0_channel_off(&mut slots, 0, &mut alloc), Some(700));
        assert_eq!(slots.active[0], 0);
        assert_eq!(slots.links[0], 700);
        assert_eq!(sub_42e9c0_channel_on(&mut slots, 4, &mut alloc), Some(701));
        assert_eq!(slots.active[4], 1);
        assert_eq!(slots.handle_274, 701);
        assert_eq!(
            sub_42ea40_channel_mode9(&mut slots, 5, &mut alloc),
            Some(709)
        );
        assert_eq!(slots.active[5], 1);
        assert_eq!(slots.handle_27c, 709);
        for (route, mode) in [(0, 2), (5, 2), (1, 4), (4, 3)] {
            slots.route = route;
            assert_eq!(
                sub_42eaf0_channel_route(&mut slots, 2, &mut alloc),
                Some(700 + mode)
            );
            assert_eq!(slots.links[4], 700 + mode);
        }
        slots.route = 9;
        assert_eq!(sub_42eaf0_channel_route(&mut slots, 2, &mut alloc), None);
        assert_eq!(calls.len(), 7);
        assert_eq!(
            &calls[..3],
            &[(-1, 0, 0, 64), (-1, 1, 0, 64), (-1, 9, 0, 64)]
        );

        assert_eq!(
            sub_42e940_channel_release(&mut slots, 5, |index| index * 10),
            Some(50)
        );
        assert_eq!(slots.active[5], 1);
        assert_eq!(slots.released[5], 0);
        assert_eq!(
            sub_42eba0_channel_release(&mut slots, 5, |index| index * 10),
            Some(50)
        );
        assert_eq!(slots.active[5], 0);
    }

    #[test]
    fn select_menu_index_27_29_and_set_flag() {
        let mut flags = [0u8; 80];
        let mut called = 0;
        let index = sub_427be0_select(10, 0, 0, &mut flags, || called += 1);
        assert_eq!(index, 49); // base + 12 + 27
        assert_eq!(flags[49], 1);
        assert_eq!(called, 1);

        let mut flags = [0u8; 80];
        assert_eq!(sub_427be0_select(10, 1, 1, &mut flags, || {}), 51); // base + 12 + 29
        assert_eq!(flags[51], 1);
        assert_eq!(flags[49], 0);
        let mut flags = [0u8; 80];
        assert_eq!(sub_427be0_select(10, 1, 0, &mut flags, || {}), 49); // single-player ignores third flag
    }

    #[test]
    fn walk_descriptors_uses_stride_52_and_offsets_32_40() {
        let entries = [(100, 200), (300, 400), (500, 600)];
        let mut seen = Vec::new();
        let end = sub_432510_walk(3, 7, &entries, |l, r| seen.push((l, r)));
        assert_eq!(seen, entries);
        assert_eq!(end, 7 + 52 * 3);
        let mut seen = Vec::new();
        let end = sub_432510_walk(0, 7, &entries, |l, r| seen.push((l, r)));
        assert!(seen.is_empty());
        assert_eq!(end, 7);
    }

    #[test]
    fn point_update_scales_distance_and_wraps_counter_at_five() {
        let mut state = PointUpdate {
            point: [0; 3],
            scaled: 0.0,
            counter: 0,
            debug_writes: 0,
        };
        for i in 1..=4 {
            sub_440840_update(&mut state, [i, i + 1, i + 2], 2.5, 1.0, 2.0);
            assert_eq!(state.point, [i, i + 1, i + 2]);
            assert_eq!(state.scaled, 6.0);
            assert_eq!(state.counter, i);
            assert_eq!(state.debug_writes, 0);
        }
        sub_440840_update(&mut state, [9, 9, 9], 2.5, 1.0, 2.0);
        assert_eq!(state.counter, 0);
        assert_eq!(state.debug_writes, 1);
    }

    #[test]
    fn tune_reader_zeroes_seven_slots_and_applies_optional_values() {
        assert_eq!(sub_4435c0_read_tune(false, |_| Some(1.0)), None);
        let out = sub_4435c0_read_tune(true, |slot| match slot {
            0 => Some(1.5),
            2 => Some(3.0),
            4 => Some(-5.0),
            6 => Some(6.125),
            _ => None,
        })
        .unwrap();
        assert_eq!(out, [1.5, 0.0, 3.0, 0.0, -5.0, 0.0, 6.125]);
        assert_eq!(sub_4435c0_read_tune(true, |_| None), Some([0.0; 7]));
    }

    #[test]
    fn comparator_and_cursor_loop_match_three_way_truth_table() {
        assert_eq!(sub_450910_compare(7, 7), 0);
        assert_eq!(sub_450910_compare(9, 7), 1);
        assert_eq!(sub_450910_compare(7, 9), -1);
        assert_eq!(sub_450910_compare(-1, -1), 0);

        let mut cursor = 2;
        let mut probes = 0;
        let hit = sub_4516e0_advance(&mut cursor, 10, true, |limit| {
            assert_eq!(limit, 10);
            probes += 1;
            if probes == 1 {
                1
            } else {
                0
            }
        });
        assert!(hit);
        assert_eq!(cursor, 3);
        assert_eq!(probes, 1);

        let mut cursor = 2;
        let values = [1, 1, 0];
        let mut pos = 0;
        let hit = sub_4516e0_advance(&mut cursor, 10, false, |_| {
            let v = values[pos];
            pos += 1;
            v
        });
        assert!(!hit);
        assert_eq!(cursor, 0);
        assert_eq!(pos, 3);

        let mut cursor = 0;
        assert!(!sub_4516e0_advance(&mut cursor, 10, true, |_| 1));
    }

    #[test]
    fn decoded_record_result_uses_minus_one_sentinel_and_tail_gate() {
        assert_eq!(sub_452a60_decode_result(None, false), (-1, -1, false));
        assert_eq!(
            sub_452a60_decode_result(Some((-1, 9)), false),
            (-1, -1, false)
        );
        assert_eq!(sub_452a60_decode_result(Some((0, 9)), false), (0, 9, true));
        assert_eq!(sub_452a60_decode_result(Some((2, 9)), false), (2, 9, true));
        assert_eq!(sub_452a60_decode_result(Some((0, 9)), true), (0, 9, true));
        assert_eq!(sub_452a60_decode_result(Some((2, 9)), true), (2, 9, false));
    }

    #[test]
    fn broad_phase_checks_strict_axis_bounds_and_shared_filter() {
        let mut bodies = vec![
            BroadPhaseBody {
                id: 1,
                enabled: true,
                pos: [1.5, 0.0, 0.0],
                radius: 1.0,
            },
            BroadPhaseBody {
                id: 2,
                enabled: true,
                pos: [2.0, 0.0, 0.0],
                radius: 1.0,
            },
        ];
        let mut hits = Vec::new();
        let new_body = BroadPhaseBody {
            id: 3,
            enabled: true,
            pos: [0.0; 3],
            radius: 1.0,
        };
        let index = sub_45e1b0_insert(&mut bodies, new_body.clone(), 0, 0, 0, |a, b| {
            hits.push((a.id, b.id));
        });
        assert_eq!(index, 2);
        assert_eq!(hits, [(3, 1)]);
        assert_eq!(bodies.len(), 3);

        let mut bodies = vec![BroadPhaseBody {
            id: 8,
            enabled: true,
            pos: [1.0, 1.0, 1.0],
            radius: 2.0,
        }];
        let mut hits = 0;
        sub_45e1b0_insert(&mut bodies, new_body.clone(), 2, 1, 3, |_, _| hits += 1);
        assert_eq!(hits, 0);
        bodies.truncate(1);
        hits = 0;
        sub_45e1b0_insert(&mut bodies, new_body.clone(), 2, 1, 9, |_, _| hits += 1);
        assert_eq!(hits, 1);
        bodies.truncate(1);
        hits = 0;
        sub_45e1b0_insert(&mut bodies, new_body, 2, 0, 8, |_, _| hits += 1);
        assert_eq!(hits, 1);
    }

    #[test]
    fn course_minimum_is_strict_and_stops_on_zero() {
        let candidates = [
            CourseCandidate {
                id: 101,
                x: 1,
                y: 2,
                z: 3,
            },
            CourseCandidate {
                id: 102,
                x: 4,
                y: 5,
                z: 6,
            },
            CourseCandidate {
                id: 103,
                x: 7,
                y: 8,
                z: 9,
            },
        ];
        let mut args = Vec::new();
        let best = sub_45e400_select(10, 20, 30, &candidates, |a, b, x, c, y, z| {
            args.push((a, b, x, c, y, z));
            match x {
                1 => 10,
                4 => 3,
                _ => 5,
            }
        });
        assert_eq!(best, Some(102));
        assert_eq!(args.len(), 3);
        assert_eq!(args[0], (10, 20, 1, 30, 2, 3));
        let best = sub_45e400_select(0, 0, 0, &candidates, |_, _, x, _, _, _| match x {
            1 => 2,
            4 => 2,
            _ => 3,
        });
        assert_eq!(best, Some(101));
        let mut calls = 0;
        let best = sub_45e400_select(0, 0, 0, &candidates, |_, _, x, _, _, _| {
            calls += 1;
            if x == 4 {
                0
            } else {
                5
            }
        });
        assert_eq!(best, Some(102));
        assert_eq!(calls, 2);
    }

    #[test]
    fn boolean_gate_short_circuits_and_attenuation_switch_is_exact() {
        assert_eq!(
            sub_463ce0_gate(0, || panic!("probe must not run when flag is zero")),
            1
        );
        assert_eq!(sub_463ce0_gate(1, || 0), 0);
        assert_eq!(sub_463ce0_gate(1, || 9), 1);

        assert_eq!(f32_bits(0.5f32), 0x3f00_0000);
        assert_eq!(f32_bits(0.25f32), 0x3e80_0000);
        let close = |a: f32, b: f32| assert!((a - b).abs() < 1e-4);
        close(sub_4660e0_attenuate(100.0, 0, 1.0, 0.2, 0.4, 0.6), 80.0);
        close(sub_4660e0_attenuate(100.0, 1, 1.0, 0.2, 0.4, 0.6), 40.0);
        close(sub_4660e0_attenuate(100.0, 2, 1.0, 0.2, 0.4, 0.6), 50.0);
        close(sub_4660e0_attenuate(100.0, 3, 1.0, 0.2, 0.4, 0.6), 50.0);
        close(sub_4660e0_attenuate(100.0, 4, 1.0, 0.2, 0.4, 0.6), 45.0);
        close(sub_4660e0_attenuate(100.0, 7, 1.0, 0.2, 0.4, 0.6), 100.0);
    }

    #[test]
    fn endpoint_token_clear_matches_pairfinal_state_and_xor_paths() {
        // pairfinal: 7C3C98=2, 7C3C9C=3, 7C3CA0=5, 7C3CA4=1.
        let snapshot = EndpointTokens {
            c98: 2,
            c9c: 3,
            ca0: 5,
            ca4: 1,
        };
        assert_eq!(sub_4713d0_process(3, snapshot, true), (1, 0, snapshot));
        assert_eq!(sub_4713d0_process(1, snapshot, true), (1, 0, snapshot));
        assert_eq!(sub_4713d0_process(1, snapshot, false), (1, 3, snapshot));
        assert_eq!(sub_4713d0_process(9, snapshot, false), (0, 0, snapshot));
        let cleared = EndpointTokens {
            c98: 2,
            c9c: 3,
            ca0: 2,
            ca4: 5,
        };
        assert_eq!(
            sub_4713d0_process(1, cleared, false),
            (
                1,
                3,
                EndpointTokens {
                    c98: 2,
                    c9c: 3,
                    ca0: 0,
                    ca4: 5
                }
            )
        );
        let all_equal = EndpointTokens {
            c98: 2,
            c9c: 2,
            ca0: 2,
            ca4: 2,
        };
        assert_eq!(
            sub_4713d0_process(1, all_equal, false),
            (
                1,
                3,
                EndpointTokens {
                    c98: 2,
                    c9c: 0,
                    ca0: 0,
                    ca4: 0
                }
            )
        );
    }

    #[test]
    fn network_probe_handles_invalid_three_and_query_branches() {
        // pairfinal: 68C44C=0, 7C4B60=0, 7C4BB4=1.
        let mut state = NetProbeFlags {
            selector_68c44c: 0,
            flag_7c4bb4: 1,
            flag_7c4b60: 0,
        };
        let mut out = 0u8;
        assert_eq!(
            sub_478ec0_probe(3, Some(&mut out), &mut state, || panic!("no query")),
            2
        );
        assert_eq!(out, 1);
        assert_eq!(
            sub_478ec0_probe(0, Some(&mut out), &mut state, || panic!("no query")),
            0
        );
        assert_eq!(sub_478ec0_probe(2, None, &mut state, || 0), 0);
        assert_eq!(sub_478ec0_probe(1, None, &mut state, || 0), 2);
        assert_eq!(state.flag_7c4b60, 1);
        assert_eq!(state.flag_7c4bb4, 1);
        let mut state = NetProbeFlags {
            selector_68c44c: 1,
            flag_7c4bb4: 1,
            flag_7c4b60: 3,
        };
        assert_eq!(sub_478ec0_probe(1, None, &mut state, || 1), 2);
        assert_eq!(state.flag_7c4bb4, 0);
        assert_eq!(state.flag_7c4b60, 3);
        let mut out = 9u8;
        assert_eq!(sub_478ec0_probe(1, Some(&mut out), &mut state, || 2), 2);
        assert_eq!(out, 0);
    }

    #[test]
    fn chat_filter_toggle_forces_zero_label_on_close() {
        // pairfinal dword_7C3CC0 = 0.
        let mut toggle = 0;
        let mut seen = Vec::new();
        let (ret, ptr) = sub_47ebe0_toggle(&mut toggle, 7, |id| {
            seen.push(id);
            0x1234
        });
        assert_eq!(ret, 2);
        assert_eq!(ptr, 0x1234);
        assert_eq!(toggle, 1);
        assert_eq!(seen, [7]);
        let (ret, _) = sub_47ebe0_toggle(&mut toggle, 7, |id| {
            seen.push(id);
            0x5678
        });
        assert_eq!(ret, 2);
        assert_eq!(toggle, 0);
        assert_eq!(seen, [7, 0]);
    }

    #[test]
    fn threat_score_constants_and_emit_order_match_decompiled_calls() {
        let a = ThreatCandidate {
            distance: 150,
            flag_504_4: false,
            command_kind_one: false,
            flagged_children: 0,
            target_id: 11,
        };
        let b = ThreatCandidate {
            distance: 100,
            flag_504_4: true,
            command_kind_one: true,
            flagged_children: 2,
            target_id: 22,
        };
        assert_eq!(a.score(), 1850);
        assert_eq!(b.score(), 2000 - 100 + 200 + 1000 + 400);
        assert_eq!(sub_407fd0_select(&[a, b]), Some(1));
        assert_eq!(sub_407fd0_select(&[]), None);
        let negative = ThreatCandidate {
            distance: 2100,
            flag_504_4: false,
            command_kind_one: false,
            flagged_children: 0,
            target_id: 0,
        };
        assert_eq!(negative.score(), -100);
        assert_eq!(sub_407fd0_select(&[negative]), None);

        let mut calls = Vec::new();
        let mut notified = 0;
        let best = sub_407fd0_emit(
            99,
            &[a, b],
            true,
            |owner, kind, x, target, arg, last| {
                calls.push((owner, kind, x, target, arg, last));
            },
            || notified += 1,
        );
        assert_eq!(best, Some(1));
        assert_eq!(notified, 1);
        assert_eq!(calls, [(99, 5, 0, 22, 100, 0), (99, 3, 0, 0, 0, 0)]);
        let mut calls = Vec::new();
        assert_eq!(
            sub_407fd0_emit(
                99,
                &[negative],
                false,
                |o, k, x, t, a, l| {
                    calls.push((o, k, x, t, a, l));
                },
                || panic!("no notification")
            ),
            None
        );
        assert_eq!(calls, [(99, 3, 0, 0, 0, 0)]);
    }

    #[test]
    fn volume_level_and_command_selectors_match_limits_5625_10000() {
        // pairfinal: 5AEBF4=1, 7C4BE4=0, 7C4D30=0, 7C4BEC=0.
        assert_eq!(sub_42df90_level(0, 0, 1), Some(127));
        assert_eq!(sub_42df90_level(5625, 0, 1), Some(0));
        assert_eq!(sub_42df90_level(2812, 0, 1), Some(63));
        assert_eq!(sub_42df90_level(5625, 1, 1), Some(55));
        assert_eq!(sub_42df90_level(10000, 1, 1), Some(0));
        assert_eq!(sub_42df90_level(0, 0, 0), None);
        assert_eq!(
            sub_42df90_call(2812, false, 0, 0, 5, 6, 1, 0),
            Some(Sub42df90Call {
                selector: 16,
                second: 3,
                level: 63,
                a4: 5,
                a3: 6
            })
        );
        assert_eq!(
            sub_42df90_call(2812, true, 1, 0x40, 5, 6, 1, 0).map(|c| (c.selector, c.second)),
            Some((17, 127))
        );
        assert_eq!(
            sub_42df90_call(2812, false, 1, 0x80, 5, 6, 1, 0).map(|c| (c.selector, c.second)),
            Some((16, 127))
        );
        assert_eq!(
            sub_42df90_call(2812, true, 0, 0x40, 5, 6, 1, 0).map(|c| (c.selector, c.second)),
            Some((16, 127))
        );
        assert_eq!(
            sub_42df90_call(2812, true, 1, 0, 5, 6, 1, 0).map(|c| (c.selector, c.second)),
            Some((17, 3))
        );
    }

    #[test]
    fn transition_table_dispatch_matches_states_25_to_31() {
        use Sub4413c0Action::*;
        let d = |flag, cur, next, busy| sub_4413c0_dispatch(1234, flag, cur, next, busy);
        assert_eq!(
            d(true, Option::None, Some(7), false),
            (0, Sub4413c0Action::None)
        );
        assert_eq!(
            d(true, Some(31), Some(0), false),
            (0, Sub4413c0Action::None)
        );
        assert_eq!(d(true, Some(25), Some(7), false), (1234, Ed80(7)));
        assert_eq!(d(true, Some(25), Some(7), true), (1234, Ed10(7)));
        assert_eq!(d(true, Some(26), Some(7), false), (1234, E5d0(7)));
        assert_eq!(d(true, Some(27), Some(7), false), (1234, Ed80(7)));
        assert_eq!(d(true, Some(28), Some(7), false), (1234, Ed80(7)));
        assert_eq!(d(true, Some(29), Some(7), false), (1234, Ed80(7)));
        assert_eq!(d(true, Some(30), Some(7), false), (1234, F2c0(7)));
        assert_eq!(d(true, Some(31), Some(7), false), (1234, Ed10(7)));
        assert_eq!(d(true, Some(9), Some(7), false), (1234, None));
        assert_eq!(d(false, Some(31), Some(7), false), (1234, Ed10(7)));
        assert_eq!(d(false, Some(25), Some(7), false), (1234, None));
    }

    #[test]
    fn reset_copy_and_handler_helpers_match_constant_stores() {
        let mut flags = ResetFlags {
            dword_7c4d3c: 9,
            byte_681808: 7,
        };
        let mut arg = 0;
        assert_eq!(sub_45ee00_reset(42, &mut flags, |value| arg = value), 0);
        assert_eq!(arg, 42);
        assert_eq!(flags.dword_7c4d3c, 0);
        assert_eq!(flags.byte_681808, 0);

        let mut flag = 0u8;
        assert_eq!(sub_460a10_release(&mut flag, |_, _| panic!("no call")), 0);
        let mut flag = 1u8;
        let mut seen = None;
        sub_460a10_release(&mut flag, |value, ptr| {
            seen = Some((value, *ptr));
            *ptr = 0xaa;
        });
        assert_eq!(seen, Some((0, 1)));
        assert_eq!(flag, 0);

        let mut out = 0u8;
        let mut handler = HandlerState { field_88: 1 };
        let mut called = 0;
        assert_eq!(
            sub_463750_dispatch(0, &mut out, &mut handler, |_| called += 1),
            0
        );
        assert_eq!(out, 0);
        assert_eq!(called, 0);
        assert_eq!(
            sub_463750_dispatch(42, &mut out, &mut handler, |value| {
                called += value;
            }),
            0
        );
        assert_eq!(out, 1);
        assert_eq!(handler.field_88, 5);
        assert_eq!(called, 42);

        let mut state = VersionCopyState {
            dword_68bfd4: 0x1234_5678,
            dword_72b830: 0,
            dword_72b848: 0,
            dword_72b84c: 0,
        };
        let mut init = 0;
        assert_eq!(sub_4649d0_copy(&mut state, || init += 1), 0);
        assert_eq!(init, 1);
        assert_eq!(state.dword_72b830, 0x1234_5678);
        assert_eq!(state.dword_72b848, 0x1234_5678);
        assert_eq!(state.dword_72b84c, 0x1234_5678);

        let mut byte = 0;
        let mut seen = (0, 0);
        let ret = sub_4668c0_reset(77, &mut byte, |a, b| {
            seen = (a, b);
            0x55
        });
        assert_eq!(ret, 0x55);
        assert_eq!(seen, (77, 2112));
        assert_eq!(byte, 0xff);
    }

    #[test]
    fn retro_selection_copies_indexed_value_and_calls_tail() {
        let mut state = RetroSelection {
            dword_68ab08: 0,
            table_68be08: vec![0, 7],
            dword_7c4ce0: 1,
        };
        let mut after = 0;
        assert_eq!(sub_475ed0_sync(&mut state, || after += 1), 0);
        assert_eq!(state.dword_7c4ce0, 0);
        assert_eq!(after, 1);
        state.dword_68ab08 = 1;
        sub_475ed0_sync(&mut state, || {});
        assert_eq!(state.dword_7c4ce0, 7);
    }

    #[test]
    fn radial_helpers_preserve_callback_order_and_round_trip() {
        let pos = [10.0f32, 0.0, 0.0];
        let offset = [2.0f32, 1.0, 0.0];
        let mut adjust = Vec::new();
        let mut resolve = Vec::new();
        let out = sub_43b700_radial(
            pos,
            offset,
            |p| {
                adjust.push(*p);
            },
            |p, other| {
                resolve.push((*p, other));
            },
        );
        assert_eq!(out, pos);
        assert_eq!(adjust, [add3(pos, offset), pos]);
        assert_eq!(resolve, [(add3(pos, offset), sub3(pos, offset))]);

        let mut adjust = Vec::new();
        let mut resolve = Vec::new();
        let out = sub_43b820_radial(
            pos,
            offset,
            |p| {
                adjust.push(*p);
            },
            |p, other| {
                resolve.push((*p, other));
            },
        );
        assert_eq!(out, pos);
        assert_eq!(adjust, [sub3(pos, offset), pos]);
        assert_eq!(resolve, [(sub3(pos, offset), add3(pos, offset))]);

        let row = TrackRow::simple([0.0; 3], [0.5, -1.0, 2.0]);
        assert_eq!(sub_43b700_offset(&row, 4.0), [2.0, -4.0, 8.0]);
    }

    #[test]
    fn direction_times_scale_layout_matches_sub_41e2a0_and_41e3c0() {
        let row = TrackRow::simple([10.0, 20.0, 30.0], [0.5, -1.0, 2.0]);
        assert_eq!(sub_41e2a0_position(&row, 3.0), [11.5, 17.0, 36.0]);
        assert_eq!(sub_41e3c0_position(&row, 3.0), [11.5, 17.0, 36.0]);
        assert_eq!(sub_41e2a0_position(&row, 0.0), [10.0, 20.0, 30.0]);
    }

    #[test]
    fn velocity_update_uses_pairfinal_double_constants() {
        // Constants read from pairfinal: 591600=22.3515, 591608=0.95,
        // 591610=0.98, 591618=0.85, 591620=0.5, 591628=5.0, 591630=-10.0,
        // 591638=0.1, 591640=0.2.
        assert_eq!(0x4036_59fb_e76c_8b44u64, 22.3515f64.to_bits());
        assert_eq!(0x3fee_6666_6666_6666u64, 0.95f64.to_bits());
        assert_eq!(0x3fef_5c28_f5c2_8f5cu64, 0.98f64.to_bits());
        assert_eq!(0x3feb_3333_3333_3333u64, 0.85f64.to_bits());
        assert_eq!(0x3fe0_0000_0000_0000u64, 0.5f64.to_bits());
        assert_eq!(0x3fb9_9999_9999_999au64, 0.1f64.to_bits());
        assert_eq!(0x3fc9_9999_9999_999au64, 0.2f64.to_bits());

        let mut body = BodyDynamics {
            word_420: 0,
            gate_bits: 1_063_675_494,
            f1296: 5.0,
            f1300: 5.0,
            f1252: 5.0,
            f1280: 5.0,
            f1124: 5.0,
            b1104: 5,
            b1105: 0,
            b1108: 5,
            b1109: 5,
            b1260: 0,
            f412: 25.0,
            velocity: [2.0, 0.0, 1.0],
            f1092: 0.3,
            rot_cols: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            out_20: [0.0; 3],
            basis_cols: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            angular: [1.0, 2.0, 3.0],
            rot_out: [0.0; 3],
        };
        assert!(sub_40e340_update(&mut body));
        assert_eq!(body.f1296, 1.7);
        assert_eq!(body.f1300, 1.7);
        assert_eq!(body.f1252, 0.0);
        assert_eq!(body.f1280, 0.0);
        assert_eq!(body.f1124, 0.0);
        assert_eq!(body.b1104, 0);
        assert_eq!(body.b1108, 0);
        assert_eq!(body.b1109, 0);
        assert_eq!(body.b1105, 0xff);
        assert_eq!(body.b1260, 2);
        assert!((body.velocity[0] - 0.34).abs() < 1e-6);
        assert_eq!(body.velocity[1], 0.0);
        assert!((body.velocity[2] - 0.49).abs() < 1e-6);
        assert!((body.f1092 - 0.15).abs() < 1e-6);
        assert!((body.out_20[0] - 0.34).abs() < 1e-6);
        assert!((body.out_20[1]).abs() < 1e-6);
        assert!((body.out_20[2] - 0.49).abs() < 1e-6);
        assert_eq!(body.rot_out, [1.0, 2.0, 3.0]);

        let mut blocked = body.clone();
        blocked.word_420 = 1;
        let before = blocked.clone();
        assert!(!sub_40e340_update(&mut blocked));
        assert_eq!(blocked, before);
        let mut blocked = body.clone();
        blocked.gate_bits = 1_063_675_493;
        let before = blocked.clone();
        assert!(!sub_40e340_update(&mut blocked));
        assert_eq!(blocked, before);
    }

    #[test]
    fn track_sampler_snaps_30_row_buckets_and_branches_on_flag() {
        assert_eq!(f32_bits(3.0), 0x4040_0000);
        let mut rows = vec![TrackRow::simple([0.0; 3], [0.0; 3]); 100];
        rows[30] = TrackRow {
            pos: [100.0, 200.0, 300.0],
            side: [10.0, 20.0, 30.0],
            forward: [1.0, 2.0, 3.0],
            surface_a: 0.0,
            surface_b: 0.0,
            slope_a: 0.5,
            slope_b: 0.5,
            idx68: 2,
            idx72: 4,
        };
        // node 20 -> v4=35 -> floor bucket 30
        let (bucket, out) = sub_43f860_sample(20, 100, false, &rows);
        assert_eq!(bucket, 30);
        assert_eq!(out, [129.0, 258.0, 387.0]);
        let (bucket, out) = sub_43f860_sample(20, 100, true, &rows);
        assert_eq!(bucket, 30);
        assert_eq!(out, [132.0, 264.0, 396.0]);
        // node 1 -> v4=16 -> floor bucket 0 (all zero row)
        let (bucket, out) = sub_43f860_sample(1, 100, false, &rows);
        assert_eq!(bucket, 0);
        assert_eq!(out, [0.0; 3]);
        // node 90 -> v4=105 wraps to 5 -> bucket 0
        let (bucket, _) = sub_43f860_sample(90, 100, false, &rows);
        assert_eq!(bucket, 0);
    }

    #[test]
    fn footprint_modes_and_averages_match_half_extent_formulas() {
        // Pairfinal constants: 0.75, 0.5, 0.8 doubles, 0.25 float.
        assert_eq!(0x3fe8_0000_0000_0000u64, 0.75f64.to_bits());
        assert_eq!(0x3fe0_0000_0000_0000u64, 0.5f64.to_bits());
        assert_eq!(0x3fe9_9999_9999_999au64, 0.8f64.to_bits());
        assert_eq!(f32_bits(0.25f32), 0x3e80_0000);

        let default = sub_45dc20_footprint(4.0, 2.0, 8.0, 0);
        assert_eq!(
            default[0..12],
            [-4.0, -2.0, 8.0, 4.0, -2.0, 8.0, 4.0, -2.0, -8.0, -4.0, -2.0, -8.0]
        );
        assert_eq!(
            default[24..42],
            [
                0.0, 0.0, 8.0, 0.0, 0.0, -8.0, -4.0, 0.0, 0.0, 4.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0,
                -2.0, 0.0
            ]
        );
        let vertical = sub_45dc20_footprint(4.0, 2.0, 8.0, 2);
        assert_eq!(
            vertical[12..24],
            [0.0, 2.0, 0.0, 0.0, 2.0, 0.0, 0.0, 2.0, 0.0, 0.0, 2.0, 0.0]
        );
        assert_eq!(
            vertical[24..42],
            [
                0.0, 0.0, 4.0, 0.0, 0.0, -4.0, -2.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0,
                -2.0, 0.0
            ]
        );
        let mode1 = sub_45dc20_footprint(4.0, 2.0, 8.0, 1);
        assert_eq!(mode1[12], -3.0);
        assert_eq!(mode1[13], 1.0);
        assert!((mode1[14] - 6.4).abs() < 1e-6);
        assert_eq!(mode1[18], 4.0);
        assert_eq!(mode1[19], 2.0);
        assert!((mode1[20] + 6.4).abs() < 1e-6);
        assert_eq!(mode1[21], -4.0);
        assert_eq!(mode1[22], 2.0);
    }

    #[test]
    fn stage_indicator_updates_follow_edge_and_penalty_conditions() {
        let mut row = TrackRow::simple([0.0; 3], [0.0; 3]);
        row.surface_a = 20.0;
        row.slope_a = 2.0;
        row.idx68 = 1;
        row.idx72 = 2;
        // back = 5, forward = 9.
        let mut state = StageIndicators {
            dword_5cce98: 100,
            dword_5cce9c: 100,
            dword_5ccea0: 100,
        };
        sub_41a290_update(5, 10.0, &row, &mut state);
        assert_eq!(state.dword_5cce98, -100);
        assert_eq!(state.dword_5cce9c, 70);
        assert_eq!(state.dword_5ccea0, 100);

        let mut row = TrackRow::simple([0.0; 3], [0.0; 3]);
        row.surface_a = 5.0;
        row.surface_b = 5.0;
        row.slope_a = 0.0;
        row.slope_b = 0.0;
        row.idx68 = 1;
        row.idx72 = 0;
        // back = 5, forward = 7; stage 6 hits v1==back and v4==forward.
        let mut state = StageIndicators {
            dword_5cce98: 100,
            dword_5cce9c: 100,
            dword_5ccea0: 100,
        };
        sub_41a290_update(6, 10.0, &row, &mut state);
        assert_eq!(state.dword_5cce98, 20);
        assert_eq!(state.dword_5cce9c, 100);
        assert_eq!(state.dword_5ccea0, 20);

        row.idx68 = 0;
        row.idx72 = 0;
        // back = 6, forward = 7; stage 7 takes the >=7 value-test branch.
        let mut state = StageIndicators {
            dword_5cce98: 100,
            dword_5cce9c: 100,
            dword_5ccea0: 100,
        };
        sub_41a290_update(7, 10.0, &row, &mut state);
        assert_eq!(state.dword_5cce98, 20);
        assert_eq!(state.dword_5cce9c, 20);
        assert_eq!(state.dword_5ccea0, -100);

        let mut state = StageIndicators {
            dword_5cce98: 0,
            dword_5cce9c: 0,
            dword_5ccea0: 0,
        };
        sub_41a290_update(5, 10.0, &row, &mut state);
        assert_eq!(state.dword_5cce98, -200);
        assert_eq!(state.dword_5cce9c, -200);
        assert_eq!(state.dword_5ccea0, -80);
    }

    #[test]
    fn callback_forwarders_preserve_arguments_and_return_values() {
        let mut seen = (0, 0);
        assert_eq!(
            sub_4731d0_forward(10, 20, |a, b| {
                seen = (a, b);
                1234
            }),
            1234
        );
        assert_eq!(seen, (10, 51));

        let mut seen = (0, 0);
        sub_475e70_forward(5, |a, b| {
            seen = (a, b);
            9
        });
        assert_eq!(seen, (5, 0));

        let mut seen = (0, 0, 0);
        assert_eq!(
            sub_472530_forward(1, 2, |a, b, c| {
                seen = (a, b, c);
                1234
            }),
            1234.0
        );
        assert_eq!(seen, (1, 2, 4));
        let mut seen = (0, 0, 0);
        sub_472560_forward(1, 2, |a, b, c| {
            seen = (a, b, c);
            5
        });
        assert_eq!(seen, (1, 0, 2));

        let mut seen = (0, 0);
        assert_eq!(
            sub_45fc90_forward(10, 77, |a, b| {
                seen = (a, b);
                3
            }),
            3
        );
        assert_eq!(seen, (77, 7));

        let mut seen = (0, 0, 0, 0, 0);
        assert_eq!(
            sub_466090_forward(11, 22, 33, 44, |a, b, c, d, e| {
                seen = (a, b, c, d, e);
                77
            }),
            77.0
        );
        assert_eq!(seen, (33, 44, 11, 22, 44));

        let mut flag = 5;
        let mut seen = (0, 0);
        sub_479820_listener(10, 20, 12, &mut flag, |a, b| {
            seen = (a, b);
            99
        });
        assert_eq!(flag, 5);
        assert_eq!(seen, (20, 10));
        sub_479820_listener(10, 20, 13, &mut flag, |a, b| {
            seen = (a, b);
            99
        });
        assert_eq!(flag, 1);
        assert_eq!(seen, (20, 10));

        let mut flag = 5;
        sub_47f3c0_listener(10, 20, 12, &mut flag, |_, _| 0);
        assert_eq!(flag, 5);
        sub_47f3c0_listener(10, 20, 13, &mut flag, |_, _| 0);
        assert_eq!(flag, 0);

        for value in [0, 7, -3, 0x1234_5678] {
            assert_eq!(sub_46fb70_after(value, || {}), value);
            assert_eq!(sub_46fbf0_after(value, || {}), value);
            assert_eq!(sub_46fc70_after(value, || {}), value);
        }
        let mut calls = 0;
        assert_eq!(sub_46fd90_after(|| calls += 1), 0);
        assert_eq!(sub_477520_after(|| calls += 1), 0);
        assert_eq!(sub_47ed60_after(|| calls += 1), 0);
        assert_eq!(calls, 3);
    }
}
