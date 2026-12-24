//! Retail 4.50 alignment batch 197 (`0x00401000..0x00480000`).
//!
//! Every entry below was still `untouched`, non-library, non-thunk and
//! `decompiled_ok` in `docs/data/function_inventory.json` when this batch was
//! written.  The Rust ports keep the integer/float arithmetic of the Hex-Rays
//! output (including rounding, shift and branch details) and turn external
//! callees into closures or small semantic state structs so the argument
//! order, field writes and return-value selection can be asserted without any
//! binary.  All tests use constants or synthetic inputs derived from the
//! decompiled formulas; no screenshot, MAE or SSIM signal is involved.
//!
//! 42 entries are `verified` by numeric assertions.  Six entries
//! (`sub_413F20`, `sub_416550`, `sub_41AFD0`, `sub_42E510`, `sub_430410`,
//! `sub_453550`) are `partial`: the decompiler leaves one register value
//! undefined in those functions, and the tests only pin down the determined
//! branches/arguments.

// ---------------------------------------------------------------------------
// Small call-routing and state helpers (0x0040xxxx .. 0x0041xxxx)
// ---------------------------------------------------------------------------

/// `sub_401C90` (0x00401C90): when the agent link at `this + 1460` exists,
/// notify state 7, reset the racer and return the finish helper's value.
pub fn sub_401c90(
    this: i32,
    a2: i32,
    agent: i32,
    mut notify: impl FnMut(i32, i32),
    mut reset: impl FnMut(i32),
    mut finish: impl FnMut(i32) -> i32,
) -> i32 {
    if agent != 0 {
        notify(a2, 7);
        reset(this);
        finish(this)
    } else {
        this
    }
}

/// One racer row considered by `sub_4085C0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AgentCandidate {
    /// First byte behind the double pointer at `racer + 1908`.
    pub agent_state: u8,
    /// `*(u32 *)(racer + 1460) != 0`.
    pub has_agent_block: bool,
    /// `(*(u8 *)(racer + 504) & 4) != 0` (finished / parked).
    pub finished: bool,
    /// `*(u32 *)(racer + 248)` road node.
    pub node: i32,
    /// `*(u8 *)(racer + 1733)` flags byte.
    pub flag_1733: u8,
}

/// `sub_4085C0` (0x004085C0): pick the eligible racer with the highest
/// proximity score.  `agent_state` values 0, 1 and 2 qualify; the score is
/// `1000 - min(1000, |distance|)`, plus 40 for bit 0 of the flags byte and
/// plus 200 when a negative distance was seen in the `a2 == 0` variant.
pub fn sub_4085c0(
    enabled: bool,
    a2_nonzero: bool,
    candidates: &[AgentCandidate],
    mut prepare: impl FnMut(),
    mut distance: impl FnMut(i32) -> i32,
) -> Option<usize> {
    if !enabled {
        return None;
    }
    let mut best = 0i32;
    let mut chosen = None;
    for (index, candidate) in candidates.iter().enumerate() {
        if candidate.has_agent_block || candidate.agent_state > 2 || candidate.finished {
            continue;
        }
        let mut score = 0i32;
        let v9 = if a2_nonzero {
            distance(candidate.node)
        } else {
            prepare();
            let value = distance(candidate.node);
            if value < 0 {
                score = 200;
            }
            value
        };
        let mut v4 = if v9 <= 0 { v9.wrapping_neg() } else { v9 };
        if v4 >= 1000 {
            v4 = 1000;
        }
        score = score.wrapping_add(1000 - v4);
        if candidate.flag_1733 & 1 != 0 {
            score += 40;
        }
        if score > best {
            best = score;
            chosen = Some(index);
        }
    }
    chosen
}

/// `sub_40DD90` (0x0040DD90): step two road nodes forwards or backwards
/// (depending on `reverse` and bit 1 of the racer flags), wrap around the
/// track, then dot the three floats at node-table offsets 0x24/0x28/0x2C.
pub fn sub_40dd90(
    reverse: bool,
    flags_1449: u8,
    node: i32,
    node_count: i32,
    table: &[[f32; 3]],
    mut dot: impl FnMut(f32, f32, f32) -> f32,
) -> f32 {
    let condition = reverse != ((flags_1449 & 2) == 0);
    let next = if condition {
        if node + 2 < node_count {
            node + 2
        } else {
            node + 2 - node_count
        }
    } else if node - 2 >= 0 {
        node - 2
    } else {
        node_count + node - 2
    };
    let v = table[next as usize];
    dot(v[0], v[1], v[2])
}

/// Source racer fields copied by `sub_40FA70`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PoseSource {
    pub position: [u32; 3],
    pub basis: [u32; 9],
    pub extra: [u32; 3],
    pub velocity: [u32; 3],
    pub word_244: u32,
    pub word_248: u32,
    pub word_508: u32,
    pub word_512: u32,
    pub byte_1105: u8,
}

/// Destination view of `sub_40FA70`; indices are dword indices of the racer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PoseDestination {
    pub words: [u32; 129],
    pub byte_1105: u8,
}

impl Default for PoseDestination {
    fn default() -> Self {
        Self {
            words: [0; 129],
            byte_1105: 0,
        }
    }
}

/// `sub_40FA70` (0x0040FA70): copy the cached pose (position, 3x3 basis,
/// extra basis rows, velocity, pose scalars) from `source`.  The two helper
/// calls run between the copies: `before` after the basis copy and `after`
/// after the two pose scalars.  With no source the out buffer is untouched
/// and the low byte of the `this` pointer is returned.
pub fn sub_40fa70(
    source: Option<&PoseSource>,
    destination: &mut PoseDestination,
    this_low_byte: u8,
    mut before: impl FnMut(),
    mut after: impl FnMut(),
) -> u8 {
    let Some(source) = source else {
        return this_low_byte;
    };
    destination.words[2..5].copy_from_slice(&source.position);
    destination.words[13..22].copy_from_slice(&source.basis);
    destination.words[22..25].copy_from_slice(&source.extra);
    destination.words[5..8].copy_from_slice(&source.velocity);
    destination.words[127] = source.word_508;
    destination.words[128] = source.word_512;
    before();
    destination.words[62] = source.word_248;
    destination.words[61] = source.word_244;
    after();
    destination.byte_1105 = source.byte_1105;
    source.byte_1105
}

/// Agent view used by `sub_4102F0`: `state` is the first dword of the agent
/// block and `entries` are the road-node fields at `entry + 248`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScenarioAgent {
    pub state: i32,
    pub entries: Vec<i32>,
    pub selection_tick: i32,
}

/// `sub_4102F0` (0x004102F0): when the agent state is set, the racer is not
/// flagged with controller bit 0x20 and some entry lies within 13 road nodes
/// of `a2`, write state 2 and the selection tick `now + 320`.
pub fn sub_4102f0(
    enabled: bool,
    a2: i32,
    flag_504: u8,
    now: i32,
    agent: Option<&mut ScenarioAgent>,
    mut probe: impl FnMut(i32, i32) -> i32,
) -> Option<i32> {
    if !enabled {
        return None;
    }
    let agent = agent?;
    if agent.state == 0 || flag_504 & 0x20 != 0 {
        return None;
    }
    for &node in &agent.entries {
        let v3 = probe(a2, node);
        let v6 = if v3 <= 0 { v3.wrapping_neg() } else { v3 };
        if v6 < 13 {
            agent.state = 2;
            agent.selection_tick = now.wrapping_add(320);
            return Some(agent.selection_tick);
        }
    }
    None
}

/// `sub_413F20` (0x00413F20): mode 0 selects sound 3 and mode 1 selects
/// sound 4 for the four-argument helper; any other mode feeds an undefined
/// register to the call, so it is reported as `None` (partial).
pub fn sub_413f20(
    mode: i32,
    a1: i32,
    mut emit: impl FnMut(i32, i32, i32, i32) -> i32,
) -> Option<i32> {
    match mode {
        0 => Some(emit(0, 0, a1, 3)),
        1 => Some(emit(0, 0, a1, 4)),
        _ => None,
    }
}

/// One sound slot scanned by `sub_414640`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VoiceSlot {
    pub id: i32,
    pub handle: [i32; 4],
    pub active: [i32; 4],
}

/// `sub_414640` (0x00414640): for each of 16 slots with a set id, release
/// the four active handles (set handle to -1, call the release helper, clear
/// the active flag).  The last loop counter (15) is returned.
pub fn sub_414640(slots: &mut [VoiceSlot; 16], mut release: impl FnMut()) -> i32 {
    for slot in slots.iter_mut() {
        if slot.id != -1 {
            for j in 0..4 {
                if slot.active[j] != 0 {
                    slot.handle[j] = -1;
                    release();
                    slot.active[j] = 0;
                }
            }
        }
    }
    15
}

/// `sub_416100` (0x00416100): below the 14-entry window, emit the failure
/// sound 88 and the transition (0, 2) before returning `a2` unchanged.
pub fn sub_416100(
    window: i32,
    a2: i32,
    mut fail_sound: impl FnMut(i32),
    mut transition: impl FnMut(i32, i32, i32),
) -> i32 {
    if window + 1 < 14 {
        fail_sound(88);
        transition(0, 2, 0);
    }
    a2
}

/// `sub_416550` (0x00416550): two transitions `(0, 0, a2)` and
/// `(0, 2, second_argument)`, then return `a1`.  `second_argument` is the
/// undefined register left behind by the first call (partial).
pub fn sub_416550(
    a1: i32,
    a2: i32,
    second_argument: i32,
    mut transition: impl FnMut(i32, i32, i32),
) -> i32 {
    transition(0, 0, a2);
    transition(0, 2, second_argument);
    a1
}

/// Snapshot layout written back by `sub_417100`.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct ResetSnapshot {
    pub position: [i32; 3],
    pub basis: [i32; 9],
    pub velocity: [i32; 3],
    pub saved_position: [i32; 3],
    pub saved_basis: [i32; 9],
    pub saved_velocity: [i32; 3],
    pub steering: f32,
    pub saved_steering: f32,
    pub saved_flags_1918: u8,
    pub flags_1449: u8,
    pub delta_word_2042: i32,
    pub reset_word_2044: u16,
    pub v460: i32,
    pub v464: i32,
    pub v1136: i32,
}

/// `sub_417100` (0x00417100): restore the saved pose when bit 16 of the
/// absolute delta word at `+2042` is below 100; otherwise fall back to the
/// alternative handler.  Without the enable flag the direction sign
/// (`-1` reversed, `+1` normal) is returned.
pub fn sub_417100(
    this: i32,
    reverse: bool,
    enabled: bool,
    state: &mut ResetSnapshot,
    mut on_copied: impl FnMut(),
    mut fallback: impl FnMut(&mut ResetSnapshot) -> i32,
) -> i32 {
    let default = if reverse { -1 } else { 1 };
    if !enabled {
        return default;
    }
    let mut v2 = state.delta_word_2042 >> 16;
    if v2 <= 0 {
        v2 = v2.wrapping_neg();
    }
    if v2 < 100 {
        state.position = state.saved_position;
        state.basis = state.saved_basis;
        on_copied();
        state.velocity = state.saved_velocity;
        state.steering = state.saved_steering;
        state.v460 = 256;
        state.v464 = 256;
        state.v1136 = 256;
        if state.saved_flags_1918 & 2 != 0 {
            state.flags_1449 |= 2;
        } else {
            state.flags_1449 &= !2;
        }
        state.reset_word_2044 = 0;
        this
    } else {
        fallback(state)
    }
}

/// `sub_417D60` (0x00417D60): reset the agent state, then select state 6
/// (and restore the saved pose) for controller kind 3 or state 1 otherwise.
pub fn sub_417d60(
    this: i32,
    kind: i32,
    state: &mut i32,
    mut init: impl FnMut(),
    mut reset_pose: impl FnMut(i32),
    mut set_alternative: impl FnMut(i32),
) -> i32 {
    init();
    if kind == 3 {
        reset_pose(this);
        *state = 6;
    } else {
        set_alternative(6);
        *state = 1;
    }
    this
}

/// `sub_4194F0` (0x004194F0): run the two entry helpers and, when bit 0 of
/// the racer flags is set, finish through the conditional handler.
pub fn sub_4194f0(
    this: i32,
    flags_504: u8,
    mut before: impl FnMut(),
    mut enter: impl FnMut(i32),
    mut special: impl FnMut(i32) -> i32,
) -> i32 {
    before();
    enter(this);
    if flags_504 & 1 != 0 {
        special(this)
    } else {
        this
    }
}

/// `sub_41AFD0` (0x0041AFD0): two clears, one setup call, one per-racer step
/// and a final call returning its value.  The destination of the second
/// clear is left undefined by the decompiler (`partial`).
pub fn sub_41afd0(
    a1: i32,
    a2: i32,
    second_clear: i32,
    mut clear: impl FnMut(i32),
    mut setup: impl FnMut(),
    mut step: impl FnMut(i32),
    mut finish: impl FnMut(i32) -> i32,
) -> i32 {
    clear(a2);
    clear(second_clear);
    setup();
    step(a1);
    finish(a1)
}

/// `sub_41BB10` (0x0041BB10): call the two helpers in order.
pub fn sub_41bb10(this: i32, mut first: impl FnMut(i32), mut second: impl FnMut(i32)) {
    first(this);
    second(this);
}

// ---------------------------------------------------------------------------
// Timer / matrix helpers (0x0041F220 .. 0x0042xxxx)
// ---------------------------------------------------------------------------

/// One timed matrix record sampled by `sub_41F220`.  The record fields map
/// to the 6-dword array indices used by the decompiler:
/// `id` = index 0, `start_tick` = index 1, `source` = index 3, `flags` =
/// index 4, while `matrix` is the 9-float output at `a3`.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct TimedMatrix {
    pub id: i32,
    pub start_tick: i32,
    pub source: i32,
    pub flags: i32,
    pub matrix: [f32; 9],
}

/// `sub_41F220` (0x0041F220): sample a timed matrix.  When the ready probe
/// is not 1 return -1; when the sample call succeeds optionally rotate the
/// last two rows (swap and negate when flags bit 0 is set) and return 1;
/// otherwise clear `start_tick` to -1 and `id` to 0 and return 0.
pub fn sub_41f220(
    entry: &mut TimedMatrix,
    a2: i32,
    now: i32,
    mut ready: impl FnMut() -> i32,
    mut sample: impl FnMut(i32, i32, i32, i32, &mut [f32; 9]) -> i32,
) -> i32 {
    if ready() != 1 {
        return -1;
    }
    if sample(
        entry.id,
        entry.source,
        a2,
        now.wrapping_sub(entry.start_tick),
        &mut entry.matrix,
    ) != 0
    {
        if entry.flags & 1 != 0 {
            for row in 0..3 {
                let v = entry.matrix[3 + row];
                entry.matrix[3 + row] = entry.matrix[6 + row];
                entry.matrix[6 + row] = -v;
            }
        }
        1
    } else {
        entry.start_tick = -1;
        entry.id = 0;
        0
    }
}

/// `sub_41F3F0` (0x0041F3F0): configure with 4, then return the run helper.
pub fn sub_41f3f0(mut configure: impl FnMut(i32), mut run: impl FnMut() -> i32) -> i32 {
    configure(4);
    run()
}

/// `sub_421AF0` (0x00421AF0): in reverse mode roll the helper, shrink the
/// counter by 10 when it is above 7, and advance with argument 64.
pub fn sub_421af0(
    reverse: bool,
    a1: i32,
    a2: i32,
    counter: &mut i32,
    mut random: impl FnMut(i32, i32),
    mut advance: impl FnMut(i32),
) {
    if reverse {
        random(a1, a2);
        if *counter > 7 {
            *counter -= 10;
        }
        advance(64);
    }
}

/// `sub_421CC0` (0x00421CC0): cooperative mode keeps `a2` intact, otherwise
/// its low byte is cleared.  A negative `a2` triggers two random calls;
/// non-cooperative mode adds one `0xFFFF` call; the advance call always
/// receives 64 and its return value is returned.
pub fn sub_421cc0(
    a1: i32,
    a2: i32,
    coop: bool,
    mut random: impl FnMut(i32, i32),
    mut advance: impl FnMut(i32) -> i32,
) -> i32 {
    let v3 = a2;
    let masked = if coop { a2 } else { a2 & !0xFF };
    if v3 < 0 {
        random(a1, masked);
        random(30, 0);
    }
    if !coop {
        random(0xFFFF, 0);
    }
    advance(64)
}

/// `sub_4274A0` (0x004274A0): dot the two 3-float vectors at `a1 + 0x0C`
/// and `a1 + 0x24` through their helper calls, then return the angle helper
/// truncated to 16 bits and shifted left by 6.
pub fn sub_4274a0(
    a1: &[f32; 12],
    a2: i32,
    mut dot_position: impl FnMut(i32, [f32; 3]),
    mut dot_direction: impl FnMut([f32; 3]),
    mut angle: impl FnMut() -> u16,
) -> u16 {
    dot_position(a2, [a1[3], a1[4], a1[5]]);
    dot_direction([a1[9], a1[10], a1[11]]);
    angle().wrapping_shl(6)
}

/// `sub_429350` (0x00429350): subtract the origin `a1[0..3]` from `a2`,
/// dot the difference against the two stored 3-float vectors at `a1 + 0x0C`
/// and `a1 + 0x24`, and return `(angle << 6) as u16`.
pub fn sub_429350(
    a1: &[f32; 12],
    a2: &[f32; 3],
    a3: i32,
    mut dot_position: impl FnMut(i32, [f32; 3], [f32; 3]),
    mut dot_direction: impl FnMut([f32; 3], [f32; 3]),
    mut angle: impl FnMut() -> u16,
) -> u16 {
    let delta = [a2[0] - a1[0], a2[1] - a1[1], a2[2] - a1[2]];
    dot_position(a3, [a1[3], a1[4], a1[5]], delta);
    dot_direction([a1[9], a1[10], a1[11]], delta);
    angle().wrapping_shl(6)
}

/// `sub_429CE0` (0x00429CE0): begin, apply the cooperative pair (0,2)/(1,2)
/// or the normal pair (0,4), then return the end helper's value.
pub fn sub_429ce0(
    coop: bool,
    mut begin: impl FnMut(),
    mut apply: impl FnMut(i32, i32),
    mut end: impl FnMut() -> i32,
) -> i32 {
    begin();
    let (v1, v0) = if coop {
        apply(0, 2);
        (1, 2)
    } else {
        (0, 4)
    };
    apply(v1, v0);
    end()
}

/// `sub_42DEC0` (0x0042DEC0): scale `a5` into 0..127 against the 10000
/// (high range) or 5625 limit, then either dispatch with `a3 >> 4` or expand
/// the recorded entry.  Returns `v10` when neither branch runs.
pub fn sub_42dec0(
    enabled: bool,
    high_range: bool,
    v10: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    stored: i32,
    mut dispatch: impl FnMut(i32, i32, i32, i32, i32, i32) -> i32,
    mut expand: impl FnMut(i32) -> i32,
) -> i32 {
    if !enabled {
        return v10;
    }
    let limit = if high_range { 10000 } else { 5625 };
    let v12 = if limit <= a5 {
        0
    } else {
        127 * (limit - a5) / limit
    };
    if v12 != 0 || v10 == -1 {
        return dispatch(v10, a2, a3 >> 4, a4, a5, a6);
    }
    if stored != -1 {
        return expand(v10);
    }
    v10
}

/// `sub_42E420` (0x0042E420): clear the flag, run the optional unwind
/// helper when the window mode is 3, then either post `(0, hook_value)` or
/// return the base value.
pub fn sub_42e420(
    window_mode: i32,
    hook_flag: bool,
    state_flag: &mut i32,
    hook_value: i32,
    mut unwind: impl FnMut(),
    mut base: impl FnMut() -> i32,
    mut post: impl FnMut(i32, i32) -> i32,
) -> i32 {
    *state_flag = 0;
    if window_mode == 3 {
        unwind();
    }
    let result = base();
    if hook_flag {
        post(0, hook_value)
    } else {
        result
    }
}

/// `sub_42E470` (0x0042E470): base call, then set modes `(0, 0)` and
/// `(100, arg)`; the second setter's value is returned.
pub fn sub_42e470(
    arg_7c3cf0: i32,
    mut base: impl FnMut() -> i32,
    mut set_mode: impl FnMut(i32, i32) -> i32,
) -> i32 {
    base();
    set_mode(0, 0);
    set_mode(100, arg_7c3cf0)
}

/// `sub_42E510` (0x0042E510): tick, middle, alt, then tick until the loop
/// counter reaches 120, optionally run the extra helper and finish.  The
/// loop start register is undefined in the decompiler; it is an explicit
/// input here (`partial`).
pub fn sub_42e510(
    loop_start: i32,
    flag: bool,
    mut tick: impl FnMut(),
    mut middle: impl FnMut(),
    mut alt: impl FnMut(),
    mut extra: impl FnMut(),
    mut finish: impl FnMut() -> i32,
) -> i32 {
    tick();
    middle();
    alt();
    let mut i = loop_start;
    while i < 120 {
        tick();
        i += 1;
    }
    if flag {
        extra();
    }
    finish()
}

/// `sub_42EFB0` (0x0042EFB0): when the slot is active and the probe passes,
/// play 66 below or 67 above the threshold with `(127 * noise) >> 7`,
/// store the sound handle, decrement the counter and return the slot.
pub fn sub_42efb0(
    slot: usize,
    base: i32,
    active: &mut [i32],
    threshold: &[i32],
    sound: &mut [i32],
    noise: i32,
    mut probe: impl FnMut() -> i32,
    mut play: impl FnMut(i32, i32, i32, i32) -> i32,
) -> i32 {
    if active[slot] != 0 {
        let result = probe();
        if result != 0 {
            let v1 = (127 * noise) >> 7;
            let id = if active[slot] <= threshold[slot] {
                66
            } else {
                67
            };
            let v2 = play(base, id, v1, 64);
            sound[slot] = v2;
            active[slot] -= 1;
            return slot as i32;
        }
        return 0;
    }
    slot as i32
}

/// `sub_430410` (0x00430410): release the first handle when active (its
/// replacement value is the undefined `v1` register, passed explicitly),
/// then the second handle and clear its flag.  Returns the last helper
/// result, or `None` when neither branch ran (`partial`).
pub fn sub_430410(
    first: &mut i32,
    second: &mut i32,
    first_replacement: i32,
    mut release_first: impl FnMut(i32) -> i32,
    mut release_second: impl FnMut() -> i32,
) -> Option<i32> {
    let mut result = None;
    if *first != 0 {
        result = Some(release_first(0));
        *first = first_replacement;
    }
    if *second != 0 {
        result = Some(release_second());
        *second = 0;
    }
    result
}

/// `sub_431490` (0x00431490): register seven timer callbacks with their
/// priorities and return the last registration result.
pub fn sub_431490(mut register: impl FnMut(i32, u32) -> i32) -> i32 {
    let _ = register(50, 0x004311F0);
    let _ = register(6, 0x00430E60);
    let _ = register(30, 0x00430ED0);
    let _ = register(40, 0x004310A0);
    let _ = register(50, 0x00430F90);
    let _ = register(30, 0x00431110);
    register(30, 0x00431180)
}

/// `sub_432F40` (0x00432F40): if the first flag is set, release handle 0
/// and store `this`; if the second flag is set, release `this` and clear
/// the flag.  The last helper result is returned (`None` when neither flag
/// is set, because the decompiled `eax` is then undefined).
pub fn sub_432f40(
    this: i32,
    flag_a: &mut i32,
    flag_b: &mut i32,
    mut release_zero: impl FnMut(i32) -> i32,
    mut release_this: impl FnMut(i32) -> i32,
) -> Option<i32> {
    let mut result = None;
    if *flag_a != 0 {
        result = Some(release_zero(0));
        *flag_a = this;
    }
    if *flag_b != 0 {
        result = Some(release_this(this));
        *flag_b = 0;
    }
    result
}

/// `sub_438750` (0x00438750): clear the global flag, optionally free the
/// stored entry (the pointer is saved before the free call), then call the
/// release, two step helpers and the finishing helper.
pub fn sub_438750(
    state: &mut i32,
    flag: &mut i32,
    mut free_entry: impl FnMut(&mut i32, i32),
    mut release: impl FnMut(i32),
    mut step_two: impl FnMut(),
    mut step_three: impl FnMut(),
    mut finish: impl FnMut() -> i32,
) -> i32 {
    let v0 = *state;
    *flag = 0;
    if *state != 0 {
        free_entry(state, v0);
    }
    release(v0);
    step_two();
    step_three();
    finish()
}

/// `sub_438BC0` (0x00438BC0): tail call to `sub_438BD0`.
pub fn sub_438bc0(mut tail: impl FnMut() -> i32) -> i32 {
    tail()
}

/// `sub_439290` (0x00439290): run the preparation helper, then register
/// callback 0x004391B0 with priority 30 and return the registration result.
pub fn sub_439290(mut prepare: impl FnMut(), mut register: impl FnMut(i32, u32) -> i32) -> i32 {
    prepare();
    register(30, 0x004391B0)
}

/// `sub_4392C0` (0x004392C0): tail call to `sub_439120`.
pub fn sub_4392c0(mut tail: impl FnMut() -> i32) -> i32 {
    tail()
}

/// `sub_439D50` (0x00439D50): unwind helper, then return `sub_439D20()`.
pub fn sub_439d50(mut unwind: impl FnMut(), mut tail: impl FnMut() -> i32) -> i32 {
    unwind();
    tail()
}

/// One CEB (menu) entry used by `sub_443DD0` and `sub_444190`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CebEntry {
    /// Callback pointer stored at `entry + 72`.
    pub handler: u32,
}

/// `sub_443DD0` (0x00443DD0): look up the "done" entry and the "cancel"
/// entry, install callback 0x00443B40 on the first and 0x00443C10 on the
/// second, and return the cancel entry index.
pub fn sub_443dd0(entries: &mut [CebEntry], mut find: impl FnMut(usize) -> usize) -> usize {
    let done = find(0);
    let cancel = find(1);
    entries[done].handler = 0x00443B40;
    entries[cancel].handler = 0x00443C10;
    cancel
}

/// `sub_444190` (0x00444190): try to create the racer entry; on success
/// return the nonzero result.  Otherwise look up the default CEB entry,
/// install callback 0x00443D40, and return the fallback helper's value.
pub fn sub_444190(
    a1: i32,
    entries: &mut [CebEntry],
    mut create: impl FnMut(i32) -> i32,
    mut find_default: impl FnMut() -> Option<usize>,
    mut fallback: impl FnMut(i32) -> i32,
) -> i32 {
    let v5 = create(a1);
    if v5 != 0 {
        return v5;
    }
    if let Some(index) = find_default() {
        entries[index].handler = 0x00443D40;
    }
    fallback(a1)
}

/// `sub_445350` (0x00445350): call the helper with `a1`, then return `a2`.
pub fn sub_445350(a1: i32, a2: i32, mut call: impl FnMut(i32)) -> i32 {
    call(a1);
    a2
}

/// `sub_451890` (0x00451890): walk the iterator returned by `begin`/`next`;
/// return 1 as soon as the current key equals `a1`, otherwise 0.
pub fn sub_451890(
    a1: i32,
    a2: &mut i32,
    a3: i32,
    mut begin: impl FnMut(&mut i32, &mut i32, i32) -> bool,
    mut next: impl FnMut(&mut i32, &mut i32, i32) -> bool,
) -> i32 {
    let mut cursor = 0i32;
    let mut more = begin(&mut cursor, a2, a3);
    while more {
        if *a2 == a1 {
            return 1;
        }
        more = next(&mut cursor, a2, a3);
    }
    0
}

/// `sub_451990` (0x00451990): wrap `a1` in a one-element key and call the
/// lookup helper with a stack buffer.
pub fn sub_451990(a1: i32, mut lookup: impl FnMut(i32, &mut [i32; 10]) -> i32) -> i32 {
    let mut buffer = [0i32; 10];
    lookup(a1, &mut buffer)
}

/// `sub_453550` (0x00453550): prepare `a1`, then return the 64-bit handle
/// helper's result.  The helper argument is an undefined register in the
/// decompiled listing (`partial`).
pub fn sub_453550(a1: i32, mut prepare: impl FnMut(i32), mut next: impl FnMut() -> i64) -> i64 {
    prepare(a1);
    next()
}

/// `sub_460D30` (0x00460D30): release every slot with a nonzero handle and
/// clear the handle; if the global flag is set, close `this`, clear the flag
/// and return 0.  Otherwise return the last loop index.
pub fn sub_460d30(
    slots: &mut [i32],
    flag: &mut i32,
    this: i32,
    mut release: impl FnMut(i32),
    mut close: impl FnMut(i32) -> i32,
) -> i32 {
    let mut result = slots.len() as i32;
    for (index, slot) in slots.iter_mut().enumerate() {
        if *slot != 0 {
            release(this);
            *slot = 0;
        }
        result = index as i32;
    }
    if *flag != 0 {
        let _ = close(this);
        *flag = 0;
        return 0;
    }
    result
}

/// `sub_463650` (0x00463650): call the two helpers and return 0.
pub fn sub_463650(mut first: impl FnMut(), mut second: impl FnMut()) -> i32 {
    first();
    second();
    0
}

/// `sub_464BB0` (0x00464BB0): set up the lookup context, resolve `a1`,
/// store the result through `out` and return it.
pub fn sub_464bb0(
    a1: i32,
    out: &mut i32,
    mut setup: impl FnMut(i32),
    mut resolve: impl FnMut(i32) -> i32,
) -> i32 {
    setup(a1);
    let result = resolve(a1);
    *out = result;
    result
}

/// `sub_4654D0` (0x004654D0): install the four global words and return the
/// tail helper's value.
pub fn sub_4654d0(
    values: [i32; 4],
    mut set: impl FnMut(i32, i32, i32, i32),
    mut finish: impl FnMut() -> i32,
) -> i32 {
    set(values[0], values[1], values[2], values[3]);
    finish()
}

/// `sub_46CF40` (0x0046CF40): prepare, then tail-return the query helper.
pub fn sub_46cf40(mut prepare: impl FnMut(), mut tail: impl FnMut() -> i32) -> i32 {
    prepare();
    tail()
}

/// `sub_475F10` (0x00475F10): when the value is at least 1, advance and
/// return the helper's result; otherwise the decompiled return is undefined.
pub fn sub_475f10(value: i32, mut advance: impl FnMut() -> i32) -> Option<i32> {
    if value >= 1 {
        Some(advance())
    } else {
        None
    }
}

/// `sub_47A9C0` (0x0047A9C0): sample a colour (`sub_47A600`), paint the
/// black colour -16777216 (0xFF000000), then paint the sampled value and
/// return its result.
pub fn sub_47a9c0(
    a2: i32,
    mut sample: impl FnMut(&mut u32, i32),
    mut paint: impl FnMut(i32) -> i32,
) -> i32 {
    let mut v3 = 0u32;
    sample(&mut v3, a2);
    let _ = paint(-16_777_216);
    paint(v3 as i32)
}

fn read_i32_le(bytes: &[u8], offset: usize) -> i32 {
    i32::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ])
}

/// Second-stage cursor maths of `sub_47AD00` after the rectangle helper may
/// have modified the cursor pair.  Split out so the numeric result is
/// directly assertable.
fn hud_47ad00_finalize(data: &[u8], v3: i32, v4: i32) -> (i32, i32) {
    let v3 = (read_i32_le(data, 33 * 4) >> 16) + (read_i32_le(data, 10) >> 16) + v3 - 3;
    let v4 = (read_i32_le(data, 130) >> 16) + v4 + (read_i32_le(data, 3 * 4) >> 16) - 3;
    (v3, v4)
}

/// `sub_47AD00` (0x0047AD00): HUD rectangle pipeline.  Reads the unaligned
/// dwords at byte offsets 10, 130, 134 and 138 together with the dword
/// indices 3, 24, 25, 26, 33, 34, 35 and 36, paints 0x7F000000/0xFF7F7FFF,
/// calls the rectangle helper with the computed rectangle and cursor pair,
/// then paints the two colours again.
pub fn sub_47ad00(
    data: &[u8],
    mut paint: impl FnMut(i32) -> i32,
    mut rectangle: impl FnMut(i32, i32, i32, i32, &mut i32, &mut i32),
) -> i32 {
    let v5 = read_i32_le(data, 24 * 4);
    let v6 = read_i32_le(data, 25 * 4);
    let v7 = read_i32_le(data, 26 * 4);
    let mut v3 = (read_i32_le(data, 35 * 4) >> 16) + (read_i32_le(data, 10) >> 16) - 3;
    let mut v4 = (read_i32_le(data, 3 * 4) >> 16)
        + (read_i32_le(data, 138) >> 16)
        + (read_i32_le(data, 36 * 4) >> 16) * v5 / 255
        - 3;
    let _ = paint(0x7F00_0000);
    let _ = paint(-8_421_377);
    rectangle(
        read_i32_le(data, 134) >> 16,
        read_i32_le(data, 34 * 4) >> 16,
        v7,
        v6,
        &mut v3,
        &mut v4,
    );
    let (_, _) = hud_47ad00_finalize(data, v3, v4);
    let _ = paint(0x7F00_0000);
    paint(-8_421_377)
}

#[cfg(test)]
mod tests {
    use super::*;

    // ----- 0x0040xxxx ----------------------------------------------------

    #[test]
    fn sub_401c90_notifies_only_when_the_agent_link_exists() {
        let mut notified = Vec::new();
        let mut resets = Vec::new();
        let unchanged = sub_401c90(
            0x10,
            0x22,
            0,
            |a, b| notified.push((a, b)),
            |v| resets.push(v),
            |v| v + 1,
        );
        assert_eq!(unchanged, 0x10);
        assert!(notified.is_empty());
        assert!(resets.is_empty());

        let order = std::cell::RefCell::new(Vec::new());
        let finished = sub_401c90(
            0x10,
            0x22,
            0x400,
            |a, b| order.borrow_mut().push(format!("notify {a} {b}")),
            |v| order.borrow_mut().push(format!("reset {v}")),
            |v| {
                order.borrow_mut().push(format!("finish {v}"));
                0x77
            },
        );
        assert_eq!(finished, 0x77);
        assert_eq!(*order.borrow(), ["notify 34 7", "reset 16", "finish 16"]);
    }

    #[test]
    fn sub_4085c0_scores_candidates_and_skips_ineligible_rows() {
        let candidates = [
            AgentCandidate {
                agent_state: 0,
                has_agent_block: false,
                finished: false,
                node: 5,
                flag_1733: 0,
            },
            AgentCandidate {
                agent_state: 7,
                has_agent_block: false,
                finished: false,
                node: 6,
                flag_1733: 0,
            },
            AgentCandidate {
                agent_state: 1,
                has_agent_block: false,
                finished: false,
                node: 7,
                flag_1733: 0,
            },
            AgentCandidate {
                agent_state: 0,
                has_agent_block: true,
                finished: false,
                node: 8,
                flag_1733: 0,
            },
            AgentCandidate {
                agent_state: 0,
                has_agent_block: false,
                finished: true,
                node: 9,
                flag_1733: 0,
            },
            AgentCandidate {
                agent_state: 2,
                has_agent_block: false,
                finished: false,
                node: 11,
                flag_1733: 1,
            },
        ];
        let mut seen = Vec::new();
        let mut prepare_calls = 0;
        let chosen = sub_4085c0(
            true,
            true,
            &candidates,
            || prepare_calls += 1,
            |node| {
                seen.push(node);
                if node == 5 {
                    -120
                } else {
                    50
                }
            },
        );
        assert_eq!(chosen, Some(5));
        assert_eq!(seen, [5, 7, 11]);
        assert_eq!(prepare_calls, 0);

        let mut seen = Vec::new();
        let mut prepare_calls = 0;
        let chosen = sub_4085c0(
            true,
            false,
            &candidates,
            || prepare_calls += 1,
            |node| {
                seen.push(node);
                if node == 5 {
                    -120
                } else {
                    50
                }
            },
        );
        // node 5: 200 bonus + 1000 - 120 = 1080; node 11: 950 + 40 = 990.
        assert_eq!(chosen, Some(0));
        assert_eq!(seen, [5, 7, 11]);
        assert_eq!(prepare_calls, 3);

        assert_eq!(
            sub_4085c0(false, true, &candidates, || panic!(), |_| panic!()),
            None
        );
    }

    #[test]
    fn sub_40dd90_steps_two_nodes_and_wraps_around_the_track() {
        let table: Vec<[f32; 3]> = (0..10)
            .map(|i| [i as f32, 10.0 + i as f32, 100.0])
            .collect();
        let seen = std::cell::RefCell::new(Vec::new());
        let mut dot = |x: f32, y: f32, z: f32| {
            seen.borrow_mut().push((x, y, z));
            x * 2.0 + y + z * 0.5
        };

        // reverse == false, flags bit 1 clear: condition true -> +2.
        let value = sub_40dd90(false, 0, 5, 10, &table, &mut dot);
        assert_eq!(seen.borrow_mut().pop(), Some((7.0, 17.0, 100.0)));
        assert_eq!(value, 7.0 * 2.0 + 17.0 + 50.0);

        // reverse == false, flags bit 1 set: condition false -> -2 and wrap.
        let value = sub_40dd90(false, 2, 1, 10, &table, &mut dot);
        assert_eq!(seen.borrow_mut().pop(), Some((9.0, 19.0, 100.0)));
        assert_eq!(value, 9.0 * 2.0 + 19.0 + 50.0);

        // +2 landing exactly on node_count wraps to 0.
        let value = sub_40dd90(false, 0, 8, 10, &table, &mut dot);
        assert_eq!(seen.borrow_mut().pop(), Some((0.0, 10.0, 100.0)));
        assert_eq!(value, 0.0 + 10.0 + 50.0);

        // reverse == true, flags bit 1 set: condition true -> +2.
        let value = sub_40dd90(true, 2, 8, 10, &table, &mut dot);
        assert_eq!(seen.borrow_mut().pop(), Some((0.0, 10.0, 100.0)));
        assert_eq!(value, 0.0 + 10.0 + 50.0);

        // reverse == true, flags bit 1 clear: condition false -> -2.
        let value = sub_40dd90(true, 0, 4, 10, &table, &mut dot);
        assert_eq!(seen.borrow_mut().pop(), Some((2.0, 12.0, 100.0)));
        assert_eq!(value, 2.0 * 2.0 + 12.0 + 50.0);
    }

    #[test]
    fn sub_40fa70_copies_the_cached_pose_around_the_two_helpers() {
        let source = PoseSource {
            position: [0x11, 0x12, 0x13],
            basis: [0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39],
            extra: [0x41, 0x42, 0x43],
            velocity: [0x21, 0x22, 0x23],
            word_244: 0x51,
            word_248: 0x52,
            word_508: 0x53,
            word_512: 0x54,
            byte_1105: 0x5A,
        };
        let mut destination = PoseDestination {
            words: [0xEE; 129],
            byte_1105: 0,
        };
        let mut before_calls = 0;
        let mut after_calls = 0;
        let returned = sub_40fa70(
            Some(&source),
            &mut destination,
            0x9C,
            || before_calls += 1,
            || after_calls += 1,
        );
        assert_eq!(returned, 0x5A);
        assert_eq!(before_calls, 1);
        assert_eq!(after_calls, 1);
        assert_eq!(&destination.words[2..5], &[0x11, 0x12, 0x13]);
        assert_eq!(
            &destination.words[13..22],
            &[0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39]
        );
        assert_eq!(&destination.words[22..25], &[0x41, 0x42, 0x43]);
        assert_eq!(&destination.words[5..8], &[0x21, 0x22, 0x23]);
        assert_eq!(destination.words[127], 0x53);
        assert_eq!(destination.words[128], 0x54);
        assert_eq!(destination.words[62], 0x52);
        assert_eq!(destination.words[61], 0x51);
        assert_eq!(destination.words[0], 0xEE);
        assert_eq!(destination.words[126], 0xEE);
        assert_eq!(destination.byte_1105, 0x5A);

        let mut untouched = PoseDestination {
            words: [0x77; 129],
            byte_1105: 0x12,
        };
        let returned = sub_40fa70(None, &mut untouched, 0x9C, || panic!(), || panic!());
        assert_eq!(returned, 0x9C);
        assert_eq!(untouched.words, [0x77; 129]);
        assert_eq!(untouched.byte_1105, 0x12);
    }

    #[test]
    fn sub_4102f0_selects_the_agent_and_writes_tick_plus_320() {
        let mut agent = ScenarioAgent {
            state: 1,
            entries: vec![5, 7],
            selection_tick: 0,
        };
        let mut probes = Vec::new();
        let selected = sub_4102f0(true, 0xAA, 0, 123, Some(&mut agent), |a2, node| {
            probes.push((a2, node));
            if node == 5 {
                20
            } else {
                -12
            }
        });
        assert_eq!(selected, Some(443));
        assert_eq!(agent.state, 2);
        assert_eq!(agent.selection_tick, 443);
        assert_eq!(probes, [(0xAA, 5), (0xAA, 7)]);

        let mut gated = ScenarioAgent {
            state: 1,
            entries: vec![5],
            selection_tick: 0,
        };
        assert_eq!(
            sub_4102f0(true, 0, 0x20, 10, Some(&mut gated), |_, _| 0),
            None
        );
        assert_eq!(gated.state, 1);
        let mut zero_state = ScenarioAgent {
            state: 0,
            entries: vec![5],
            selection_tick: 0,
        };
        assert_eq!(
            sub_4102f0(true, 0, 0, 10, Some(&mut zero_state), |_, _| 0),
            None
        );
        let mut negative = ScenarioAgent {
            state: 1,
            entries: vec![4],
            selection_tick: 0,
        };
        assert_eq!(
            sub_4102f0(true, 0, 0, 10, Some(&mut negative), |_, _| -100),
            None
        );
        assert_eq!(negative.state, 1);
        assert_eq!(
            sub_4102f0(false, 0, 0, 10, Some(&mut negative), |_, _| 0),
            None
        );
    }

    #[test]
    fn sub_413f20_labels_modes_zero_and_one_and_flags_the_undefined_mode() {
        let mut calls = Vec::new();
        let mut emit = |a: i32, b: i32, c: i32, d: i32| {
            calls.push((a, b, c, d));
            if d == 3 {
                30
            } else {
                40
            }
        };
        assert_eq!(sub_413f20(0, 0x1234, &mut emit), Some(30));
        assert_eq!(sub_413f20(1, 0x1234, &mut emit), Some(40));
        assert_eq!(sub_413f20(2, 0x1234, &mut emit), None);
        assert_eq!(calls, [(0, 0, 0x1234, 3), (0, 0, 0x1234, 4)]);
        assert_eq!(calls.len(), 2);
    }

    #[test]
    fn sub_414640_releases_active_handles_in_sixteen_slots() {
        let mut slots: [VoiceSlot; 16] = std::array::from_fn(|i| VoiceSlot {
            id: i as i32,
            handle: [9; 4],
            active: [0; 4],
        });
        slots[3].id = -1;
        slots[3].active = [1, 1, 1, 1];
        slots[0].active = [1, 0, 1, 0];
        slots[5].active = [0, 0, 0, 2];
        let mut released = 0;
        assert_eq!(sub_414640(&mut slots, || released += 1), 15);
        assert_eq!(released, 3);
        assert_eq!(slots[0].handle, [-1, 9, -1, 9]);
        assert_eq!(slots[0].active, [0; 4]);
        assert_eq!(slots[3].handle, [9; 4]);
        assert_eq!(slots[3].active, [1, 1, 1, 1]);
        assert_eq!(slots[5].handle, [9, 9, 9, -1]);
        assert_eq!(slots[5].active, [0; 4]);
        assert_eq!(slots[1].handle, [9; 4]);
        assert_eq!(sub_414640(&mut slots, || released += 1), 15);
        assert_eq!(released, 3);
    }

    #[test]
    fn sub_416100_gates_the_failure_sound_on_window_plus_one_below_14() {
        let mut sounds = Vec::new();
        let mut transitions = Vec::new();
        let returned = sub_416100(
            12,
            0xABC,
            |v| sounds.push(v),
            |a, b, c| transitions.push((a, b, c)),
        );
        assert_eq!(returned, 0xABC);
        assert_eq!(sounds, [88]);
        assert_eq!(transitions, [(0, 2, 0)]);

        let mut sounds = Vec::new();
        let mut transitions = Vec::new();
        let returned = sub_416100(
            13,
            0xDEF,
            |v| sounds.push(v),
            |a, b, c| transitions.push((a, b, c)),
        );
        assert_eq!(returned, 0xDEF);
        assert!(sounds.is_empty());
        assert!(transitions.is_empty());
    }

    #[test]
    fn sub_416550_forwards_both_transition_tuples_and_returns_a1() {
        let mut transitions = Vec::new();
        let returned = sub_416550(0x1234, 0x56, 0x78, |a, b, c| transitions.push((a, b, c)));
        assert_eq!(returned, 0x1234);
        assert_eq!(transitions, [(0, 0, 0x56), (0, 2, 0x78)]);
    }

    #[test]
    fn sub_417100_restores_saved_pose_below_the_100_fixed_threshold() {
        let mut state = ResetSnapshot {
            saved_position: [1, 2, 3],
            saved_basis: [10, 11, 12, 13, 14, 15, 16, 17, 18],
            saved_velocity: [4, 5, 6],
            saved_steering: 0.75,
            saved_flags_1918: 2,
            flags_1449: 0x80,
            delta_word_2042: 50 << 16,
            reset_word_2044: 0x1234,
            ..ResetSnapshot::default()
        };
        let mut copied = 0;
        let returned = sub_417100(
            0x4000_0000,
            false,
            true,
            &mut state,
            || copied += 1,
            |_| 555,
        );
        assert_eq!(returned, 0x4000_0000);
        assert_eq!(copied, 1);
        assert_eq!(state.position, [1, 2, 3]);
        assert_eq!(state.basis, [10, 11, 12, 13, 14, 15, 16, 17, 18]);
        assert_eq!(state.velocity, [4, 5, 6]);
        assert_eq!(state.steering, 0.75);
        assert_eq!(state.v460, 256);
        assert_eq!(state.v464, 256);
        assert_eq!(state.v1136, 256);
        assert_eq!(state.flags_1449, 0x82);
        assert_eq!(state.reset_word_2044, 0);

        // Absolute delta exactly 100 must take the fallback branch.
        let mut state = ResetSnapshot {
            saved_position: [1, 2, 3],
            delta_word_2042: -(100 << 16),
            ..ResetSnapshot::default()
        };
        let before = state;
        let returned = sub_417100(
            0x4000_0000,
            false,
            true,
            &mut state,
            || panic!(),
            |s| {
                s.position = [9, 9, 9];
                777
            },
        );
        assert_eq!(returned, 777);
        assert_eq!(state.position, [9, 9, 9]);
        assert_eq!(state.saved_position, [1, 2, 3]);
        assert_eq!(state.delta_word_2042, before.delta_word_2042);
        assert_eq!(state.v460, 0);

        // Disabled: direction sign only, state untouched.
        let mut state = ResetSnapshot {
            saved_flags_1918: 2,
            flags_1449: 0x80,
            ..ResetSnapshot::default()
        };
        let before = state;
        assert_eq!(
            sub_417100(1, false, false, &mut state, || panic!(), |_| panic!()),
            1
        );
        assert_eq!(
            sub_417100(1, true, false, &mut state, || panic!(), |_| panic!()),
            -1
        );
        assert_eq!(state, before);
    }

    #[test]
    fn sub_417d60_switches_between_state_six_and_one_on_controller_kind() {
        let mut state = 0;
        let mut init_calls = 0;
        let mut reset_log = Vec::new();
        let mut alternative_log = Vec::new();
        let returned = sub_417d60(
            0x44,
            3,
            &mut state,
            || init_calls += 1,
            |v| reset_log.push(v),
            |v| alternative_log.push(v),
        );
        assert_eq!(returned, 0x44);
        assert_eq!(state, 6);
        assert_eq!(init_calls, 1);
        assert_eq!(reset_log, [0x44]);
        assert!(alternative_log.is_empty());

        let mut state = 0;
        let mut reset_log = Vec::new();
        let mut alternative_log = Vec::new();
        let returned = sub_417d60(
            0x55,
            2,
            &mut state,
            || {},
            |v| reset_log.push(v),
            |v| alternative_log.push(v),
        );
        assert_eq!(returned, 0x55);
        assert_eq!(state, 1);
        assert!(reset_log.is_empty());
        assert_eq!(alternative_log, [6]);
    }

    #[test]
    fn sub_4194f0_runs_entry_helpers_then_conditionally_the_special_handler() {
        let order = std::cell::RefCell::new(Vec::new());
        let returned = sub_4194f0(
            0x1234,
            1,
            || order.borrow_mut().push("before".to_string()),
            |v| order.borrow_mut().push(format!("enter {v}")),
            |v| {
                order.borrow_mut().push(format!("special {v}"));
                0x77
            },
        );
        assert_eq!(returned, 0x77);
        assert_eq!(*order.borrow(), ["before", "enter 4660", "special 4660"]);

        let order = std::cell::RefCell::new(Vec::new());
        let returned = sub_4194f0(
            0x1234,
            0,
            || order.borrow_mut().push("before".to_string()),
            |v| order.borrow_mut().push(format!("enter {v}")),
            |_| panic!("special must not run"),
        );
        assert_eq!(returned, 0x1234);
        assert_eq!(*order.borrow(), ["before", "enter 4660"]);
    }

    #[test]
    fn sub_41afd0_clears_twice_then_setups_steps_and_finishes() {
        let order = std::cell::RefCell::new(Vec::new());
        let returned = sub_41afd0(
            0x31,
            0x32,
            0x33,
            |v| order.borrow_mut().push(format!("clear {v}")),
            || order.borrow_mut().push("setup".to_string()),
            |v| order.borrow_mut().push(format!("step {v}")),
            |v| {
                order.borrow_mut().push(format!("finish {v}"));
                0x99
            },
        );
        assert_eq!(returned, 0x99);
        assert_eq!(
            *order.borrow(),
            ["clear 50", "clear 51", "setup", "step 49", "finish 49"]
        );
    }

    #[test]
    fn sub_41bb10_calls_the_two_helpers_in_order() {
        let order = std::cell::RefCell::new(Vec::new());
        sub_41bb10(
            0x2222,
            |v| order.borrow_mut().push(format!("first {v}")),
            |v| order.borrow_mut().push(format!("second {v}")),
        );
        assert_eq!(*order.borrow(), ["first 8738", "second 8738"]);
    }

    #[test]
    fn sub_41f220_samples_timed_matrix_and_rotates_the_last_two_rows() {
        let mut entry = TimedMatrix {
            id: 3,
            start_tick: 100,
            source: 9,
            flags: 0,
            matrix: [0.0; 9],
        };
        let mut ready_value = 0;
        let mut sample_log = Vec::new();
        let returned = sub_41f220(
            &mut entry,
            0x22,
            150,
            || ready_value,
            |id, source, a2, dt, matrix| {
                sample_log.push((id, source, a2, dt));
                for (i, value) in matrix.iter_mut().enumerate() {
                    *value = i as f32;
                }
                1
            },
        );
        assert_eq!(returned, -1);
        assert!(sample_log.is_empty());

        ready_value = 1;
        let returned = sub_41f220(
            &mut entry,
            0x22,
            150,
            || ready_value,
            |id, source, a2, dt, matrix| {
                sample_log.push((id, source, a2, dt));
                for (i, value) in matrix.iter_mut().enumerate() {
                    *value = i as f32;
                }
                1
            },
        );
        assert_eq!(returned, 1);
        assert_eq!(sample_log, [(3, 9, 0x22, 50)]);
        assert_eq!(entry.matrix, [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]);

        entry.flags = 1;
        let returned = sub_41f220(
            &mut entry,
            0x22,
            150,
            || 1,
            |_, _, _, _, matrix| {
                for (i, value) in matrix.iter_mut().enumerate() {
                    *value = i as f32;
                }
                1
            },
        );
        assert_eq!(returned, 1);
        assert_eq!(
            entry.matrix,
            [0.0, 1.0, 2.0, 6.0, 7.0, 8.0, -3.0, -4.0, -5.0]
        );

        let returned = sub_41f220(&mut entry, 0x22, 170, || 1, |_, _, _, _, _| 0);
        assert_eq!(returned, 0);
        assert_eq!(entry.start_tick, -1);
        assert_eq!(entry.id, 0);
    }

    #[test]
    fn sub_41f3f0_configures_with_four_then_returns_the_run_value() {
        let mut configured = Vec::new();
        let returned = sub_41f3f0(|v| configured.push(v), || 0x55);
        assert_eq!(configured, [4]);
        assert_eq!(returned, 0x55);
    }

    #[test]
    fn sub_421af0_only_runs_in_reverse_and_shrinks_counter_above_seven() {
        let mut counter = 9;
        let mut random = Vec::new();
        let mut advanced = Vec::new();
        sub_421af0(
            true,
            0x11,
            0x22,
            &mut counter,
            |a, b| random.push((a, b)),
            |v| advanced.push(v),
        );
        assert_eq!(random, [(0x11, 0x22)]);
        assert_eq!(counter, -1);
        assert_eq!(advanced, [64]);

        let mut counter = 7;
        sub_421af0(true, 1, 2, &mut counter, |_, _| {}, |_| {});
        assert_eq!(counter, 7);

        let mut counter = 7;
        sub_421af0(false, 1, 2, &mut counter, |_, _| panic!(), |_| panic!());
        assert_eq!(counter, 7);
    }

    #[test]
    fn sub_421cc0_masks_a2_in_non_cooperative_mode_and_advances_with_64() {
        let mut random = Vec::new();
        let returned = sub_421cc0(
            -1,
            -1,
            true,
            |a, b| random.push((a, b)),
            |v| {
                assert_eq!(v, 64);
                0x77
            },
        );
        assert_eq!(returned, 0x77);
        assert_eq!(random, [(-1, -1), (30, 0)]);

        let mut random = Vec::new();
        let returned = sub_421cc0(0x10, -5, false, |a, b| random.push((a, b)), |v| v + 1);
        assert_eq!(returned, 65);
        assert_eq!(random, [(0x10, -256), (30, 0), (0xFFFF, 0)]);

        let mut random = Vec::new();
        let returned = sub_421cc0(0x10, 5, false, |a, b| random.push((a, b)), |v| v);
        assert_eq!(returned, 64);
        assert_eq!(random, [(0xFFFF, 0)]);
    }

    #[test]
    fn sub_4274a0_dots_both_stored_vectors_and_shifts_the_angle_by_six() {
        let a1 = [
            0.0f32, 0.0, 0.0, 1.0, 2.0, 3.0, 0.0, 0.0, 0.0, 4.0, 5.0, 6.0,
        ];
        let mut position_calls = Vec::new();
        let mut direction_calls = Vec::new();
        let returned = sub_4274a0(
            &a1,
            0x77,
            |a2, v| position_calls.push((a2, v)),
            |v| direction_calls.push(v),
            || 0x0411,
        );
        assert_eq!(position_calls, [(0x77, [1.0, 2.0, 3.0])]);
        assert_eq!(direction_calls, [[4.0, 5.0, 6.0]]);
        assert_eq!(returned, 0x0411u16.wrapping_shl(6));
        assert_eq!(returned, 0x0440);
    }

    #[test]
    fn sub_429350_subtracts_origin_before_dotting_both_directions() {
        let a1 = [
            1.0f32, 2.0, 3.0, 1.0, 2.0, 3.0, 0.0, 0.0, 0.0, 4.0, 5.0, 6.0,
        ];
        let a2 = [11.0f32, 22.0, 33.0];
        let mut position_calls = Vec::new();
        let mut direction_calls = Vec::new();
        let returned = sub_429350(
            &a1,
            &a2,
            0x55,
            |a3, v, delta| position_calls.push((a3, v, delta)),
            |v, delta| direction_calls.push((v, delta)),
            || 0x0011,
        );
        assert_eq!(
            position_calls,
            [(0x55, [1.0, 2.0, 3.0], [10.0, 20.0, 30.0])]
        );
        assert_eq!(direction_calls, [([4.0, 5.0, 6.0], [10.0, 20.0, 30.0])]);
        assert_eq!(returned, 0x0011u16.wrapping_shl(6));
        assert_eq!(returned, 0x0440);
    }

    #[test]
    fn sub_429ce0_applies_cooperative_or_normal_pairs() {
        let order = std::cell::RefCell::new(Vec::new());
        let returned = sub_429ce0(
            true,
            || order.borrow_mut().push("begin".to_string()),
            |a, b| order.borrow_mut().push(format!("apply {a} {b}")),
            || {
                order.borrow_mut().push("end".to_string());
                0x44
            },
        );
        assert_eq!(returned, 0x44);
        assert_eq!(*order.borrow(), ["begin", "apply 0 2", "apply 1 2", "end"]);

        let order = std::cell::RefCell::new(Vec::new());
        let returned = sub_429ce0(
            false,
            || order.borrow_mut().push("begin".to_string()),
            |a, b| order.borrow_mut().push(format!("apply {a} {b}")),
            || {
                order.borrow_mut().push("end".to_string());
                0x55
            },
        );
        assert_eq!(returned, 0x55);
        assert_eq!(*order.borrow(), ["begin", "apply 0 4", "end"]);
    }

    #[test]
    fn sub_42dec0_scales_against_10000_or_5625_and_dispatches_with_a3_shifted() {
        let mut dispatch = Vec::new();
        let returned = sub_42dec0(
            true,
            true,
            3,
            0x22,
            0x1234,
            0x44,
            5000,
            0x66,
            0,
            |v10, a2, a3, a4, a5, a6| {
                dispatch.push((v10, a2, a3, a4, a5, a6));
                0x77
            },
            |_| panic!("expand must not run"),
        );
        assert_eq!(returned, 0x77);
        assert_eq!(dispatch, [(3, 0x22, 0x123, 0x44, 5000, 0x66)]);

        let mut dispatch = Vec::new();
        let returned = sub_42dec0(
            true,
            false,
            3,
            0,
            0,
            0,
            5000,
            0,
            0,
            |v10, _, _, _, _, _| {
                dispatch.push(v10);
                1
            },
            |_| panic!(),
        );
        assert_eq!(returned, 1);
        assert_eq!(dispatch, [3]);

        // v12 == 0: high range and a5 == 10000 goes to the stored-entry path.
        let mut dispatch_calls = 0;
        let returned = sub_42dec0(
            true,
            true,
            3,
            0,
            0,
            0,
            10000,
            0,
            0,
            |_, _, _, _, _, _| {
                dispatch_calls += 1;
                1
            },
            |v| v + 50,
        );
        assert_eq!(returned, 53);
        assert_eq!(dispatch_calls, 0);

        let mut expand_calls = 0;
        let returned = sub_42dec0(
            true,
            true,
            3,
            0,
            0,
            0,
            10000,
            0,
            -1,
            |_, _, _, _, _, _| panic!(),
            |v| {
                expand_calls += 1;
                v
            },
        );
        assert_eq!(returned, 3);
        assert_eq!(expand_calls, 0);

        // v10 == -1 dispatches even when the scaled opacity is zero.
        let mut dispatched = None;
        let returned = sub_42dec0(
            true,
            true,
            -1,
            0,
            0,
            0,
            10000,
            0,
            -1,
            |v10, _, _, _, _, _| {
                dispatched = Some(v10);
                9
            },
            |_| panic!(),
        );
        assert_eq!(returned, 9);
        assert_eq!(dispatched, Some(-1));
        assert_eq!(
            sub_42dec0(
                false,
                true,
                3,
                0,
                0,
                0,
                0,
                0,
                0,
                |_, _, _, _, _, _| 0,
                |_| 0
            ),
            3
        );
    }

    #[test]
    fn sub_42e420_clears_flag_runs_unwind_then_base_or_post() {
        let order = std::cell::RefCell::new(Vec::new());
        let mut state = 7;
        let returned = sub_42e420(
            3,
            true,
            &mut state,
            0x99,
            || order.borrow_mut().push("unwind".to_string()),
            || {
                order.borrow_mut().push("base".to_string());
                0x31
            },
            |a, b| {
                order.borrow_mut().push(format!("post {a} {b}"));
                0x77
            },
        );
        assert_eq!(state, 0);
        assert_eq!(returned, 0x77);
        assert_eq!(*order.borrow(), ["unwind", "base", "post 0 153"]);

        let mut state = 7;
        let order = std::cell::RefCell::new(Vec::new());
        let returned = sub_42e420(
            2,
            false,
            &mut state,
            0x99,
            || order.borrow_mut().push("unwind".to_string()),
            || {
                order.borrow_mut().push("base".to_string());
                0x31
            },
            |_, _| panic!(),
        );
        assert_eq!(state, 0);
        assert_eq!(returned, 0x31);
        assert_eq!(*order.borrow(), ["base"]);
    }

    #[test]
    fn sub_42e470_posts_zero_and_then_the_argument_pair() {
        let order = std::cell::RefCell::new(Vec::new());
        let returned = sub_42e470(
            0x99,
            || {
                order.borrow_mut().push("base".to_string());
                1
            },
            |a, b| {
                order.borrow_mut().push(format!("set {a} {b}"));
                if a == 0 {
                    0x11
                } else {
                    0x22
                }
            },
        );
        assert_eq!(returned, 0x22);
        assert_eq!(*order.borrow(), ["base", "set 0 0", "set 100 153"]);
    }

    #[test]
    fn sub_42e510_ticks_until_120_and_runs_the_flagged_extra_step() {
        let mut ticks = 0;
        let order = std::cell::RefCell::new(Vec::new());
        let returned = sub_42e510(
            118,
            true,
            || ticks += 1,
            || order.borrow_mut().push("middle"),
            || order.borrow_mut().push("alt"),
            || order.borrow_mut().push("extra"),
            || {
                order.borrow_mut().push("finish");
                0x66
            },
        );
        assert_eq!(returned, 0x66);
        assert_eq!(ticks, 3);
        assert_eq!(*order.borrow(), ["middle", "alt", "extra", "finish"]);

        let mut ticks = 0;
        let mut extra_calls = 0;
        let returned = sub_42e510(
            120,
            false,
            || ticks += 1,
            || {},
            || {},
            || extra_calls += 1,
            || 0x77,
        );
        assert_eq!(returned, 0x77);
        assert_eq!(ticks, 1);
        assert_eq!(extra_calls, 0);
    }

    #[test]
    fn sub_42efb0_plays_below_or_above_threshold_and_decrements_active() {
        let mut active = [2, 0];
        let mut threshold = [2, 0];
        let mut sound = [0, 0];
        let mut plays = Vec::new();
        let mut result = sub_42efb0(
            0,
            0x1234,
            &mut active,
            &threshold,
            &mut sound,
            3,
            || 1,
            |base, id, v1, sixty_four| {
                plays.push((base, id, v1, sixty_four));
                0xAAAA
            },
        );
        assert_eq!(result, 0);
        assert_eq!(plays, [(0x1234, 66, 2, 64)]);
        assert_eq!(sound, [0xAAAA, 0]);
        assert_eq!(active, [1, 0]);

        let mut plays = Vec::new();
        result = sub_42efb0(
            0,
            0x1234,
            &mut active,
            &threshold,
            &mut sound,
            3,
            || 1,
            |base, id, v1, sixty_four| {
                plays.push((base, id, v1, sixty_four));
                0xBBBB
            },
        );
        // After the first decrement active (1) <= threshold (2): still 66.
        assert_eq!(result, 0);
        assert_eq!(plays, [(0x1234, 66, 2, 64)]);
        assert_eq!(sound, [0xBBBB, 0]);
        assert_eq!(active, [0, 0]);

        // Inactive slot returns the slot index without probing.
        assert_eq!(
            sub_42efb0(
                1,
                0,
                &mut active,
                &threshold,
                &mut sound,
                0,
                || panic!(),
                |_, _, _, _| panic!()
            ),
            1
        );

        // Probe failure returns 0.
        active[0] = 1;
        threshold[0] = 0;
        assert_eq!(
            sub_42efb0(
                0,
                0x1234,
                &mut active,
                &threshold,
                &mut sound,
                0,
                || 0,
                |_, _, _, _| panic!()
            ),
            0
        );
        // active (1) > threshold (0): id 67.
        let mut plays = Vec::new();
        let _ = sub_42efb0(
            0,
            0x1234,
            &mut active,
            &threshold,
            &mut sound,
            3,
            || 1,
            |base, id, v1, sixty_four| {
                plays.push((base, id, v1, sixty_four));
                1
            },
        );
        assert_eq!(plays, [(0x1234, 67, 2, 64)]);
    }

    #[test]
    fn sub_430410_releases_both_handles_and_reports_the_last_result() {
        let mut first = 1;
        let mut second = 1;
        let order = std::cell::RefCell::new(Vec::new());
        let returned = sub_430410(
            &mut first,
            &mut second,
            0x66,
            |v| {
                order.borrow_mut().push(format!("first {v}"));
                0x11
            },
            || {
                order.borrow_mut().push("second".to_string());
                0x22
            },
        );
        assert_eq!(returned, Some(0x22));
        assert_eq!(first, 0x66);
        assert_eq!(second, 0);
        assert_eq!(*order.borrow(), ["first 0", "second"]);

        let mut first = 0;
        let mut second = 1;
        let returned = sub_430410(&mut first, &mut second, 0x66, |_| panic!(), || 0x33);
        assert_eq!(returned, Some(0x33));
        assert_eq!(first, 0);
        assert_eq!(second, 0);

        let mut first = 0;
        let mut second = 0;
        assert_eq!(
            sub_430410(&mut first, &mut second, 1, |_| panic!(), || panic!()),
            None
        );
    }

    #[test]
    fn sub_431490_registers_seven_priorities_and_returns_the_last_value() {
        let mut registrations = Vec::new();
        let returned = sub_431490(|priority, callback| {
            registrations.push((priority, callback));
            registrations.len() as i32
        });
        assert_eq!(returned, 7);
        assert_eq!(
            registrations,
            [
                (50, 0x004311F0),
                (6, 0x00430E60),
                (30, 0x00430ED0),
                (40, 0x004310A0),
                (50, 0x00430F90),
                (30, 0x00431110),
                (30, 0x00431180),
            ]
        );
    }

    #[test]
    fn sub_432f40_releases_and_updates_each_flagged_slot() {
        let mut flag_a = 1;
        let mut flag_b = 1;
        let order = std::cell::RefCell::new(Vec::new());
        let returned = sub_432f40(
            0x33,
            &mut flag_a,
            &mut flag_b,
            |v| {
                order.borrow_mut().push(format!("zero {v}"));
                5
            },
            |v| {
                order.borrow_mut().push(format!("this {v}"));
                7
            },
        );
        assert_eq!(returned, Some(7));
        assert_eq!(flag_a, 0x33);
        assert_eq!(flag_b, 0);
        assert_eq!(*order.borrow(), ["zero 0", "this 51"]);

        let mut flag_a = 0;
        let mut flag_b = 0;
        assert_eq!(
            sub_432f40(1, &mut flag_a, &mut flag_b, |_| panic!(), |_| panic!()),
            None
        );

        let mut flag_a = 0;
        let mut flag_b = 1;
        let returned = sub_432f40(0x44, &mut flag_a, &mut flag_b, |_| 1, |v| v as i32 + 1);
        assert_eq!(returned, Some(0x45));
        assert_eq!(flag_a, 0);
        assert_eq!(flag_b, 0);
    }

    #[test]
    fn sub_438750_frees_saves_release_and_returns_finish_value() {
        let mut state = 0xABCD;
        let mut flag = 99;
        let order = std::cell::RefCell::new(Vec::new());
        let returned = sub_438750(
            &mut state,
            &mut flag,
            |slot, old| {
                order.borrow_mut().push(format!("free {old}"));
                *slot = 0;
            },
            |v| order.borrow_mut().push(format!("release {v}")),
            || order.borrow_mut().push("step2".to_string()),
            || order.borrow_mut().push("step3".to_string()),
            || {
                order.borrow_mut().push("finish".to_string());
                0x123
            },
        );
        assert_eq!(returned, 0x123);
        assert_eq!(state, 0);
        assert_eq!(flag, 0);
        assert_eq!(
            *order.borrow(),
            ["free 43981", "release 43981", "step2", "step3", "finish"]
        );

        let mut state = 0;
        let mut flag = 9;
        let mut frees = 0;
        let returned = sub_438750(
            &mut state,
            &mut flag,
            |_, _| frees += 1,
            |_| {},
            || {},
            || {},
            || 0x7,
        );
        assert_eq!(returned, 0x7);
        assert_eq!(frees, 0);
        assert_eq!(flag, 0);
    }

    #[test]
    fn sub_438bc0_and_sub_4392c0_are_tail_forwarders() {
        assert_eq!(sub_438bc0(|| 0x1234), 0x1234);
        assert_eq!(sub_4392c0(|| -7), -7);
    }

    #[test]
    fn sub_439290_prepares_then_registers_callback_4391b0_at_30() {
        let order = std::cell::RefCell::new(Vec::new());
        let returned = sub_439290(
            || order.borrow_mut().push("prepare".to_string()),
            |priority, callback| {
                order
                    .borrow_mut()
                    .push(format!("register {priority} {callback:#X}"));
                0x55
            },
        );
        assert_eq!(returned, 0x55);
        assert_eq!(*order.borrow(), ["prepare", "register 30 0x4391B0"]);
    }

    #[test]
    fn sub_439d50_runs_unwind_before_the_tail_call() {
        let order = std::cell::RefCell::new(Vec::new());
        let returned = sub_439d50(
            || order.borrow_mut().push("unwind".to_string()),
            || {
                order.borrow_mut().push("tail".to_string());
                0x77
            },
        );
        assert_eq!(returned, 0x77);
        assert_eq!(*order.borrow(), ["unwind", "tail"]);
    }

    #[test]
    fn sub_443dd0_installs_done_and_cancel_callbacks() {
        let mut entries = [CebEntry { handler: 0 }; 4];
        let mut lookups = Vec::new();
        let cancel = sub_443dd0(&mut entries, |which| {
            lookups.push(which);
            if which == 0 {
                2
            } else {
                1
            }
        });
        assert_eq!(lookups, [0, 1]);
        assert_eq!(cancel, 1);
        assert_eq!(entries[2].handler, 0x00443B40);
        assert_eq!(entries[1].handler, 0x00443C10);
        assert_eq!(entries[0].handler, 0);
        assert_eq!(entries[3].handler, 0);
    }

    #[test]
    fn sub_444190_creates_or_falls_back_to_the_default_entry() {
        let mut entries = [CebEntry { handler: 0 }; 3];
        let returned = sub_444190(
            0x77,
            &mut entries,
            |a1| {
                assert_eq!(a1, 0x77);
                0x12
            },
            || panic!("lookup must not run on success"),
            |_| panic!("fallback must not run on success"),
        );
        assert_eq!(returned, 0x12);
        assert_eq!(entries[1].handler, 0);

        let returned = sub_444190(0x77, &mut entries, |_| 0, || Some(1), |a1| a1 + 1);
        assert_eq!(returned, 0x78);
        assert_eq!(entries[1].handler, 0x00443D40);
        assert_eq!(entries[0].handler, 0);
    }

    #[test]
    fn sub_445350_calls_with_a1_and_returns_a2() {
        let mut calls = Vec::new();
        let returned = sub_445350(0x11, 0x22, |v| calls.push(v));
        assert_eq!(returned, 0x22);
        assert_eq!(calls, [0x11]);
    }

    #[test]
    fn sub_451890_walks_keys_until_a_match_or_exhaustion() {
        let mut key = 0;
        let mut steps = 0;
        let returned = sub_451890(
            5,
            &mut key,
            0x33,
            |_cursor, key, a3| {
                assert_eq!(a3, 0x33);
                *key = 1;
                true
            },
            |_cursor, key, a3| {
                assert_eq!(a3, 0x33);
                steps += 1;
                *key += 2;
                *key <= 9
            },
        );
        assert_eq!(returned, 1);
        assert_eq!(steps, 2);
        assert_eq!(key, 5);

        let mut key = 0;
        let returned = sub_451890(
            4,
            &mut key,
            0,
            |_, key, _| {
                *key = 1;
                true
            },
            |_, key, _| {
                *key += 2;
                *key <= 9
            },
        );
        assert_eq!(returned, 0);
        assert_eq!(key, 11);
    }

    #[test]
    fn sub_451990_passes_the_key_with_a_zeroed_stack_buffer() {
        let mut seen = None;
        let returned = sub_451990(0x44, |a1, buffer| {
            seen = Some((a1, *buffer));
            buffer[9] = 7;
            0x88
        });
        assert_eq!(returned, 0x88);
        assert_eq!(seen, Some((0x44, [0i32; 10])));
    }

    #[test]
    fn sub_453550_prepares_a1_and_returns_the_64_bit_handle() {
        let mut prepared = Vec::new();
        let returned = sub_453550(0x55, |v| prepared.push(v), || 0x0001_0000_0000_1234);
        assert_eq!(prepared, [0x55]);
        assert_eq!(returned, 0x0001_0000_0000_1234);
    }

    #[test]
    fn sub_460d30_clears_active_slots_then_closes_the_global_handle() {
        let mut slots = [7, 0, 9];
        let mut flag = 1;
        let mut released = Vec::new();
        let mut closed = 0;
        let mut close_calls = 0;
        let returned = sub_460d30(
            &mut slots,
            &mut flag,
            0x55,
            |v| released.push(v),
            |v| {
                closed = v;
                close_calls += 1;
                5
            },
        );
        assert_eq!(returned, 0);
        assert_eq!(released, [0x55, 0x55]);
        assert_eq!(slots, [0, 0, 0]);
        assert_eq!(flag, 0);
        assert_eq!(closed, 0x55);
        assert_eq!(close_calls, 1);

        let mut slots = [0, 4];
        let mut flag = 0;
        let mut released = Vec::new();
        let returned = sub_460d30(
            &mut slots,
            &mut flag,
            0x66,
            |v| released.push(v),
            |_| panic!("close must not run"),
        );
        assert_eq!(returned, 1);
        assert_eq!(released, [0x66]);
        assert_eq!(slots, [0, 0]);
    }

    #[test]
    fn sub_463650_calls_both_helpers_and_returns_zero() {
        let order = std::cell::RefCell::new(Vec::new());
        let returned = sub_463650(
            || order.borrow_mut().push("first".to_string()),
            || order.borrow_mut().push("second".to_string()),
        );
        assert_eq!(returned, 0);
        assert_eq!(*order.borrow(), ["first", "second"]);
    }

    #[test]
    fn sub_464bb0_sets_up_resolves_and_stores_the_result() {
        let mut setup_seen = Vec::new();
        let mut out = 0;
        let returned = sub_464bb0(0x31, &mut out, |a1| setup_seen.push(a1), |a1| a1 * 2 + 1);
        assert_eq!(setup_seen, [0x31]);
        assert_eq!(out, 0x63);
        assert_eq!(returned, 0x63);
    }

    #[test]
    fn sub_4654d0_sets_four_words_then_returns_finish_value() {
        let mut seen = Vec::new();
        let returned = sub_4654d0([1, 2, 3, 4], |a, b, c, d| seen.push((a, b, c, d)), || 0x99);
        assert_eq!(seen, [(1, 2, 3, 4)]);
        assert_eq!(returned, 0x99);
    }

    #[test]
    fn sub_46cf40_prepares_before_the_tail_call() {
        let prepared = std::cell::Cell::new(false);
        let returned = sub_46cf40(
            || prepared.set(true),
            || {
                assert!(prepared.get());
                0x44
            },
        );
        assert_eq!(returned, 0x44);
    }

    #[test]
    fn sub_475f10_advances_only_when_value_is_at_least_one() {
        let mut calls = 0;
        let returned = sub_475f10(1, || {
            calls += 1;
            0x77
        });
        assert_eq!(returned, Some(0x77));
        assert_eq!(calls, 1);
        let returned = sub_475f10(0, || {
            calls += 1;
            0
        });
        assert_eq!(returned, None);
        assert_eq!(calls, 1);
        assert_eq!(
            sub_475f10(-3, || {
                calls += 1;
                0
            }),
            None
        );
        assert_eq!(calls, 1);
    }

    #[test]
    fn sub_47a9c0_paints_black_then_the_sampled_colour() {
        let mut paints = Vec::new();
        let mut seen_a2 = 0;
        let returned = sub_47a9c0(
            0x22,
            |v, a2| {
                seen_a2 = a2;
                *v = 0x00AB_CDEF;
            },
            |colour| {
                paints.push(colour);
                colour + 1
            },
        );
        assert_eq!(seen_a2, 0x22);
        assert_eq!(paints, [-16_777_216, 0x00AB_CDEF]);
        assert_eq!(returned, 0x00AB_CDF0);
    }

    fn put_i32(buf: &mut [u8], offset: usize, value: i32) {
        buf[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    }

    #[test]
    fn sub_47ad00_computes_the_rectangle_from_unaligned_halves_and_paints_twice() {
        let mut data = [0u8; 160];
        put_i32(&mut data, 8, 0);
        put_i32(&mut data, 12, 0x0002_0006); // dword[3]: hi=2, lo=6
        put_i32(&mut data, 96, 255); // dword[24]
        put_i32(&mut data, 100, 0x22); // dword[25]
        put_i32(&mut data, 104, 0x33); // dword[26]
        put_i32(&mut data, 128, 0);
        put_i32(&mut data, 132, 0x000C_000D); // dword[33]: hi=12, lo=13
        put_i32(&mut data, 136, 0x000B_000A); // dword[34]: hi=11, lo=10
        put_i32(&mut data, 140, 0x0005_0003); // dword[35]: hi=5, lo=3
        put_i32(&mut data, 144, 0x0004_0000); // dword[36]: hi=4

        let mut paints = Vec::new();
        let mut rect = None;
        let returned = sub_47ad00(
            &data,
            |colour| {
                paints.push(colour);
                colour + 1
            },
            |x, y, width, height, v3, v4| {
                rect = Some((x, y, width, height, *v3, *v4));
                *v3 = 9;
                *v4 = 4;
            },
        );
        assert_eq!(rect, Some((10, 11, 0x33, 0x22, 8, 6)));
        assert_eq!(paints, [0x7F00_0000, -8_421_377, 0x7F00_0000, -8_421_377]);
        assert_eq!(returned, -8_421_376);
        assert_eq!(hud_47ad00_finalize(&data, 9, 4), (24, 16));
    }
}
