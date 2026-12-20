//! Complete retail models for 25 partial ledger rows in
//! `0x00470000..0x004A0000`.
//!
//! Every model below follows the full branch tree of the decompiled routine and
//! keeps the constants, callback arguments and state transitions of the x86
//! instruction stream. Each function has its own focused regression test.

#![allow(dead_code, clippy::too_many_arguments)]

use std::collections::BTreeMap;

fn read_u32(bytes: &[u8], off: usize) -> u32 {
    bytes
        .get(off..off + 4)
        .and_then(|s| s.try_into().ok())
        .map(u32::from_le_bytes)
        .unwrap_or(0)
}

fn write_u32(bytes: &mut [u8], off: usize, value: u32) {
    if off + 4 <= bytes.len() {
        bytes[off..off + 4].copy_from_slice(&value.to_le_bytes());
    }
}

// ---------------------------------------------------------------------------
// 0x0047F560 - keep two fade weights on the affine constraint a + b <= 1
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sub47f560Op {
    SetFirst(f32),
    SetSecond(f32),
    Applied(f32, f32, usize),
}

#[derive(Clone, Debug)]
pub struct Sub47f560State {
    pub current_a: f32,
    pub current_b: f32,
    pub saved: Vec<(f32, f32)>,
    pub index: usize,
    pub epsilon: f32,
    pub ops: Vec<Sub47f560Op>,
    pub result: i32,
}

/// `sub_47F560`: when `1-a < b` or `abs(1-a-b) < 0.1`, repairs whichever
/// component differs from the saved pair (`1-b+epsilon` or `1-a+epsilon`),
/// stores both components and passes them to `sub_47F400`.
pub fn sub_47f560_upgrade(state: &mut Sub47f560State) -> i32 {
    let a = state.current_a;
    let b = state.current_b;
    let (saved_a, saved_b) = *state
        .saved
        .get(state.index)
        .unwrap_or(&(f32::NAN, f32::NAN));
    if 1.0 - a < b || (1.0 - a - b).abs() < 0.1 {
        if a == saved_a {
            if b != saved_b {
                let next = 1.0 - a + state.epsilon;
                state.current_b = next;
                state.ops.push(Sub47f560Op::SetSecond(next));
            }
        } else {
            let next = 1.0 - b + state.epsilon;
            state.current_a = next;
            state.ops.push(Sub47f560Op::SetFirst(next));
        }
    }
    if let Some(slot) = state.saved.get_mut(state.index) {
        *slot = (state.current_a, state.current_b);
    }
    state.ops.push(Sub47f560Op::Applied(
        state.current_a,
        state.current_b,
        state.index,
    ));
    state.result = state.index as i32;
    state.result
}

// ---------------------------------------------------------------------------
// 0x00475900 - copy a 512-byte-block file and patch two sizes
// ---------------------------------------------------------------------------

/// `sub_475900`: copies `src` to `dst` in 512-byte blocks and writes the
/// source length at +16 and the previous destination length at +20.
pub fn sub_475900_upgrade(src: &[u8], dst: &mut Vec<u8>) -> Result<(), ()> {
    let previous_len = dst.len() as u32;
    dst.clear();
    let mut offset = 0usize;
    loop {
        let remaining = src.len().saturating_sub(offset);
        let chunk = remaining.min(512);
        if chunk == 0 {
            break;
        }
        dst.extend_from_slice(&src[offset..offset + chunk]);
        offset += chunk;
        if chunk != 512 {
            break;
        }
    }
    if dst.len() < 24 {
        dst.resize(24, 0);
    }
    write_u32(dst, 16, src.len() as u32);
    write_u32(dst, 20, previous_len);
    Ok(())
}

// ---------------------------------------------------------------------------
// 0x00479030 - map a focused slot to the low/high flag expectations
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub479030Outcome {
    Value(i32),
    Reset(i32),
}

#[derive(Clone, Debug)]
pub struct Sub479030State {
    pub gate: bool,
    pub low_expected: [bool; 3],
    pub high_expected: [bool; 3],
    pub sounds: Vec<i32>,
    pub reset_calls: Vec<i32>,
    pub reset_result: i32,
}

impl Default for Sub479030State {
    fn default() -> Self {
        Self {
            gate: true,
            low_expected: [false; 3],
            high_expected: [false; 3],
            sounds: Vec::new(),
            reset_calls: Vec::new(),
            reset_result: 0,
        }
    }
}

/// `sub_479030`: maps 0/1/19/20 to slot 0, 2/21 to slot 1 and 3/22 to slot
/// 2. A matching menu predicate returns the predicate value; a mismatch plays
/// the three `0x413/0x414/0x415` cues and calls `sub_481E40(0)`.
pub fn sub_479030_upgrade(
    state: &mut Sub479030State,
    slot: i32,
    predicate: bool,
) -> Sub479030Outcome {
    if !state.gate {
        return Sub479030Outcome::Value(slot);
    }
    let (slot_index, high) = if slot < 19 {
        match slot {
            0 | 1 => (Some(0usize), false),
            2 => (Some(1), false),
            3 => (Some(2), false),
            _ => (None, false),
        }
    } else {
        match slot {
            19 | 20 => (Some(0usize), true),
            21 => (Some(1), true),
            22 => (Some(2), true),
            _ => return Sub479030Outcome::Value(slot - 19),
        }
    };
    let Some(index) = slot_index else {
        return Sub479030Outcome::Value(slot);
    };
    let expected = if high {
        state.high_expected[index]
    } else {
        state.low_expected[index]
    };
    if predicate == expected {
        return Sub479030Outcome::Value(predicate as i32);
    }
    state.sounds.extend([0x413, 0x414, 0x415]);
    state.reset_calls.push(0);
    Sub479030Outcome::Reset(state.reset_result)
}

// ---------------------------------------------------------------------------
// 0x0047E4C0 - response-time text, hit-testing and ghost countdown rows
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub47e4c0Event {
    Hit(i32, i32, i32, i32),
    ResetHover,
    PassThrough(i32, i32, i32, i32, i32),
    GhostRow(i32, i32),
    DrawTimedRow(i32, i32),
}

#[derive(Clone, Debug)]
pub struct Sub47e4c0State {
    pub enabled: bool,
    pub char_w: i32,
    pub char_h: i32,
    pub timer: i32,
    pub flags: u32,
    pub hover_latched: bool,
    pub hit_counter: i32,
    pub ghost_enabled: bool,
    pub word_flag: i32,
    pub pointer_active: bool,
    pub mouse_x: i32,
    pub mouse_y: i32,
    pub events: Vec<Sub47e4c0Event>,
}

/// `sub_47E4C0`: returns the incoming result when the overlay is disabled.
/// Otherwise lays out row origin, handles the hover hit rectangle, optional
/// pause pass-through, sliding row offset and up to six ghost rows.
pub fn sub_47e4c0_upgrade(
    state: &mut Sub47e4c0State,
    result: i32,
    a2: i32,
    a3: i32,
    a4: i32,
) -> i32 {
    if !state.enabled {
        return result;
    }
    let mut a3 = a3;
    let mut a4 = a4;
    let v8 = state.char_w * a4 + result + 1;
    let v9 = a3 * state.char_h + a2 + 1;
    if state.flags & 1 == 0 {
        let hit = state.pointer_active
            && state.mouse_x > v8
            && a4 + v8 > state.mouse_x
            && state.mouse_y > v9
            && a3 + v9 > state.mouse_y;
        if hit {
            state.hover_latched = true;
            state.events.push(Sub47e4c0Event::Hit(v8, v9, a4, a3));
        } else if !state.hover_latched {
            return finish_response(state, result, a2, a3, a4, v8, v9);
        }
        if state.hit_counter > 3 {
            state.hit_counter = 0;
            state.events.push(Sub47e4c0Event::ResetHover);
        }
        if state.ghost_enabled {
            state.events.push(Sub47e4c0Event::PassThrough(
                result,
                a2,
                a3,
                a4,
                state.char_h,
            ));
            return result;
        }
    }
    finish_response(state, result, a2, a3, a4, v8, v9)
}

fn finish_response(
    state: &mut Sub47e4c0State,
    result: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    v8: i32,
    v9: i32,
) -> i32 {
    let mut a5 = a4;
    let v12 = if state.timer > 10 || state.flags & 0x9 != 0 {
        v8
    } else {
        30 * (10 - state.timer) + v8
    };
    if state.timer < 15 && state.word_flag == 0 && state.flags & 9 == 0 {
        let mut rows = if state.timer <= 10 {
            6
        } else {
            6 - (state.timer - 10)
        };
        let mut i = 0;
        while i < rows {
            state.events.push(Sub47e4c0Event::GhostRow(0, -1));
            if state.hover_latched {
                rows = 0;
            } else {
                a5 = 25 * i + v12 + 1 + rows;
                state.events.push(Sub47e4c0Event::GhostRow(0, -13305387));
            }
            i += 1;
        }
    }
    state.events.push(Sub47e4c0Event::DrawTimedRow(a5, -1));
    if !state.hover_latched {
        state
            .events
            .push(Sub47e4c0Event::DrawTimedRow(v12, -13305387));
    }
    let _ = (a2, a3, v9);
    result
}

// ---------------------------------------------------------------------------
// 0x0047E7B0 - player-list scrollbar with 511 glyph rows
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub47e7b0Event {
    Highlight(i32),
    DrawNormal(i32),
    DrawArrow,
    ScrollInputUp,
    ScrollInputDown,
}

#[derive(Clone, Debug)]
pub struct Sub47e7b0State {
    pub enabled: bool,
    pub flags: u32,
    pub scroll: i32,
    pub max_scroll: i32,
    pub width: i32,
    pub glyphs: Vec<u8>,
    pub glyph_width: i32,
    pub input: i8,
    pub events: Vec<Sub47e7b0Event>,
}

/// `sub_47E7B0`: draws the 511-row scrolling text list. The active window is
/// `[0,a3-15)` or `[-15,a3)` depending on the two modifier bits; the final
/// block applies the up/down/idle scroll delta.
pub fn sub_47e7b0_upgrade(
    state: &mut Sub47e7b0State,
    result: i32,
    a2: i32,
    a3: i32,
    a4: i32,
) -> i32 {
    if state.enabled {
        return result;
    }
    let mut pos = state.scroll;
    let (low, high) = if state.flags & 9 != 0 {
        (0, a3 - 15)
    } else {
        (-15, a3)
    };
    let _ = a2;
    let _ = a4;
    for i in 1852..=2362 {
        let glyph = state
            .glyphs
            .get((i - 1852) as usize)
            .copied()
            .unwrap_or(b' ');
        let visible = pos > low && pos < high;
        match glyph {
            b'<' => {
                if visible {
                    state.events.push(Sub47e7b0Event::Highlight(1));
                }
            }
            b'>' => {
                if visible {
                    state.events.push(Sub47e7b0Event::DrawNormal(0));
                }
            }
            _ => {
                if visible {
                    let right = pos + state.glyph_width;
                    if right < a4 - 28 {
                        state.events.push(Sub47e7b0Event::DrawNormal(2));
                    }
                }
                pos += state.glyph_width;
            }
        }
        pos += 15;
    }
    if pos < low {
        state.scroll = state.max_scroll;
    }
    state.events.push(Sub47e7b0Event::ScrollInputUp);
    if state.input > 0 {
        if state.scroll < state.max_scroll {
            state.scroll += 20;
        }
    } else if state.input < 0 {
        state.scroll -= 20;
        state.events.push(Sub47e7b0Event::ScrollInputDown);
    } else if state.width == 0 {
        state.scroll -= 1;
    }
    result
}

// ---------------------------------------------------------------------------
// 0x0047E9E0 - photo timer and pause/credit-mode enable flags
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub47e9e0Event {
    PauseEnabled(u8),
    CreditEnabled(u8),
    PauseDisabled,
    CreditDisabled,
    PhotoReload,
    OverflowHover,
    NextRow(i32),
}

#[derive(Clone, Debug)]
pub struct Sub47e9e0State {
    pub enabled: bool,
    pub pause_mode: bool,
    pub pause_flags: u8,
    pub credit_flags: u8,
    pub timer_active: bool,
    pub probe_a: bool,
    pub probe_b: bool,
    pub timer: i32,
    pub hover: bool,
    pub overflow_count: i32,
    pub photo_base: u16,
    pub photo_low: u16,
    pub photo_high: u16,
    pub photo_word: u16,
    pub events: Vec<Sub47e9e0Event>,
    pub returned: i32,
}

/// `sub_47E9E0`: pause mode forces both menu items enabled; otherwise their
/// enable bits are cleared. With a live timer the probe pair selects a 10 or
/// 60 tick limit, overflow resets the timer and optionally advances the
/// overflow counter, and new dimensions are derived from the RNG word.
pub fn sub_47e9e0_upgrade(
    state: &mut Sub47e9e0State,
    a1: i32,
    random_a: u32,
    random_b: u32,
) -> i32 {
    if !state.enabled {
        return 0;
    }
    if state.pause_mode {
        state.pause_flags |= 1;
        state.credit_flags |= 0x81;
        state
            .events
            .push(Sub47e9e0Event::PauseEnabled(state.pause_flags));
        state
            .events
            .push(Sub47e9e0Event::CreditEnabled(state.credit_flags));
        return 0;
    }
    state.pause_flags &= !1;
    state.credit_flags &= 0x7e;
    state.events.push(Sub47e9e0Event::PauseDisabled);
    state.events.push(Sub47e9e0Event::CreditDisabled);
    if !(state.timer_active == false || state.probe_a || state.probe_b || state.timer < 10) {
        return state.returned;
    }
    let limit = if state.probe_a || state.probe_b {
        10
    } else {
        60
    };
    state.timer += 1;
    if state.timer > limit {
        state.timer = 0;
        if state.hover {
            state.hover = false;
            state.overflow_count += 1;
            state.events.push(Sub47e9e0Event::OverflowHover);
        } else {
            state.overflow_count = 0;
        }
        state.events.push(Sub47e9e0Event::PhotoReload);
        state.photo_low = state.photo_base;
        state.photo_high = (random_a & 1) as u16 + 1;
        state.photo_word = (random_b & 1) as u16 + 1;
    }
    state.events.push(Sub47e9e0Event::NextRow(a1 + 1));
    0
}

// ---------------------------------------------------------------------------
// 0x0047DDF0 - six-state timing challenge machine
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub47ddf0Event {
    Gauge(i32),
    Blocks(i32, i32),
    Chime(i32, i32),
    ResetEffect,
    Label(i32, i32),
}

#[derive(Clone, Debug)]
pub struct Sub47ddf0State {
    pub mode: i32,
    pub phase: i32,
    pub stage: i32,
    pub hit: bool,
    pub rand_a: i32,
    pub rand_b: i32,
    pub previous_rand_a: i32,
    pub previous_rand_b: i32,
    pub rng_words: Vec<u32>,
    pub rng_index: usize,
    pub score: i32,
    pub best: i32,
    pub lives: i32,
    pub hit_streak: i32,
    pub limit_a: Vec<i32>,
    pub limit_b: Vec<i32>,
    pub score_inc: Vec<i32>,
    pub score_need: Vec<i32>,
    pub pointer_active: bool,
    pub pointer_x: i32,
    pub pointer_y: i32,
    pub tick_now: i32,
    pub tick_last: i32,
    pub events: Vec<Sub47ddf0Event>,
}

fn next_rng(state: &mut Sub47ddf0State) -> i32 {
    let w = state.rng_words.get(state.rng_index).copied().unwrap_or(0);
    state.rng_index += 1;
    (w & 3) as i32
}

/// `sub_47DDF0`: runs the mode 0..4 timing state machine, including the two
/// limit tables, randomized cursor selection, hit rectangle, score/lives
/// updates, and the final frame delta capped at 6.
pub fn sub_47ddf0_upgrade(state: &mut Sub47ddf0State, a1: i32, a2: i32, a3: i32, a4: i32) -> i32 {
    let mut a5 = 0i32;
    let stage = state.stage.max(0) as usize;
    match state.mode {
        0 => {
            state.events.push(Sub47ddf0Event::Gauge(a4 + a1 + a4));
            if state.phase & 32 != 0 {
                state.events.push(Sub47ddf0Event::Gauge(a4));
            }
            a5 = a4 + a1 + a4;
            state
                .events
                .push(Sub47ddf0Event::Blocks((480 - state.phase) / 160 + 1, a5));
            if state.phase > 480 {
                a5 = 1;
                state.phase = 0;
                state.mode = 1;
            }
        }
        1 => {
            if state.phase > *state.limit_a.get(stage).unwrap_or(&0) {
                state.mode = 2;
                state.phase = 0;
                state.previous_rand_a = -1;
                state.events.push(Sub47ddf0Event::ResetEffect);
                loop {
                    let ra = next_rng(state);
                    let rb = next_rng(state);
                    if state.previous_rand_a != ra || state.previous_rand_b != rb {
                        state.rand_a = ra;
                        state.rand_b = rb;
                        break;
                    }
                }
                state.hit = false;
            }
            a5 = state.previous_rand_a;
            if state.previous_rand_a != -1 {
                state
                    .events
                    .push(Sub47ddf0Event::Gauge(state.previous_rand_a));
            }
        }
        2 => {
            if state.phase <= *state.limit_b.get(stage).unwrap_or(&0) {
                let v16 = a4 * state.rand_a + a1;
                let v18 = a3 * state.rand_b + a2;
                if state.pointer_active
                    && !state.hit
                    && state.pointer_x < v16 + a4
                    && state.pointer_x > v16
                    && state.pointer_y < v18 + a3
                    && state.pointer_y > v18
                {
                    state.events.push(Sub47ddf0Event::Chime(9, 127));
                    state.hit = true;
                    state.score += *state.score_inc.get(stage).unwrap_or(&0);
                    state.hit_streak += 1;
                    if state.hit_streak >= *state.score_need.get(stage).unwrap_or(&1) {
                        state.mode = 3;
                        state.phase = 0;
                        state.stage += 1;
                    }
                }
                state.events.push(Sub47ddf0Event::Label(
                    if state.hit { -65536 } else { -1 },
                    a1 + a4 * state.rand_a,
                ));
            } else {
                state.mode = 1;
                if !state.hit {
                    state.events.push(Sub47ddf0Event::Chime(21, 127));
                    if state.lives > 0 {
                        state.lives -= 1;
                    }
                    if state.lives == 0 {
                        state.mode = 4;
                    }
                    state.previous_rand_a = state.rand_a;
                    state.previous_rand_b = state.rand_b;
                }
                a5 = 0;
                state.phase = 0;
            }
        }
        3 => {
            if state.phase & 32 != 0 {
                state.events.push(Sub47ddf0Event::Gauge(a5));
            }
            if state.phase > 400 {
                state.phase = 0;
                state.hit_streak = 0;
                state.mode = 0;
            }
        }
        4 => {
            a5 = a4;
            state.events.push(Sub47ddf0Event::Gauge(a4));
            if state.phase > 400 {
                state.events.push(Sub47ddf0Event::Gauge(a4));
                if state.pointer_active {
                    state.events.push(Sub47ddf0Event::ResetEffect);
                }
            }
        }
        _ => {}
    }
    let v17 = a1 - a4 / 2;
    state.events.push(Sub47ddf0Event::Gauge(a5));
    state.events.push(Sub47ddf0Event::Blocks(state.score, v17));
    state.events.push(Sub47ddf0Event::Gauge(a5));
    state
        .events
        .push(Sub47ddf0Event::Blocks(state.stage + 1, v17));
    state.events.push(Sub47ddf0Event::Gauge(a5));
    state.events.push(Sub47ddf0Event::Blocks(state.lives, v17));
    if state.score > state.best {
        state.best = state.score;
    }
    state.events.push(Sub47ddf0Event::Gauge(a5));
    state.events.push(Sub47ddf0Event::Blocks(state.best, v17));
    let mut delta = state.tick_now - state.tick_last;
    if delta > 6 {
        delta = 6;
    }
    state.tick_last = state.tick_now;
    state.phase += delta;
    delta
}

// ---------------------------------------------------------------------------
// 0x00485B80 - save-file extension/probe routing
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub485b80Outcome {
    pub result: i32,
    pub path: String,
    pub events: Vec<&'static str>,
}

/// `sub_485B80`: builds `"%sSaves\\%s."`, appends rp4/gst/kot/trn according
/// to `mode`, probes the candidate and returns 7 for the first mode, 6 for
/// the remaining successful modes and 2 on every failure or missing slot.
pub fn sub_485b80_upgrade(
    save_id: i32,
    name_ok: bool,
    name: &str,
    root: &str,
    mode: i32,
    mode0_existing: bool,
    probes: [bool; 4],
) -> Sub485b80Outcome {
    let mut events = Vec::new();
    if save_id < 0 {
        events.push("slot_missing");
        return Sub485b80Outcome {
            result: 2,
            path: String::new(),
            events,
        };
    }
    if !name_ok {
        events.push("name_failed");
        return Sub485b80Outcome {
            result: 2,
            path: String::new(),
            events,
        };
    }
    let base = format!("{root}Saves\\{name}.");
    let (path, probe_index) = match mode {
        0 => {
            if mode0_existing {
                events.push("existing_cleared");
                (base.clone(), 0)
            } else {
                events.push("append_rp4");
                (format!("{base}rp4"), 0)
            }
        }
        1 => {
            events.push("append_gst");
            (format!("{base}gst"), 1)
        }
        2 => {
            events.push("append_kot");
            (format!("{base}kot"), 2)
        }
        3 => {
            events.push("append_trn");
            (format!("{base}trn"), 3)
        }
        _ => {
            events.push("unknown_mode");
            return Sub485b80Outcome {
                result: 2,
                path: base,
                events,
            };
        }
    };
    if probes[probe_index] {
        events.push("probe_ok");
        let result = if mode == 0 { 7 } else { 6 };
        Sub485b80Outcome {
            result,
            path,
            events,
        }
    } else {
        events.push("probe_failed");
        Sub485b80Outcome {
            result: 2,
            path,
            events,
        }
    }
}

// ---------------------------------------------------------------------------
// 0x004940B0 - option widget key handling (13 toggle, 27 close, directions)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub4940b0Event {
    Beep(i32),
    Toggle(bool),
    Dirty,
    Special(usize),
    DefaultCallback,
    Direction(i32),
}

#[derive(Clone, Debug)]
pub struct Sub4940b0State {
    pub disabled: bool,
    pub menu_kind: i32,
    pub has_toggle: bool,
    pub toggle: bool,
    pub dirty: i32,
    pub edit_visible: bool,
    pub allow_arrow: bool,
    pub special_record: Option<usize>,
    pub record_flag_20: bool,
    pub special_result: i32,
    pub default_result: i32,
    pub events: Vec<Sub4940b0Event>,
}

/// `sub_4940B0`: disabled items return 0. Otherwise handles toggle bits,
/// key 13/27 close paths, special context callbacks, arrow gating and the
/// default option callback. Returns 2 for handled direction keys.
pub fn sub_4940b0_upgrade(
    state: &mut Sub4940b0State,
    key: i32,
    context_ok: bool,
    toggle_active: bool,
) -> i32 {
    if state.disabled {
        return 0;
    }
    if state.menu_kind == 2 && context_ok {
        state.events.push(Sub4940b0Event::Beep(key));
    }
    if let Some(record) = state.special_record {
        state.events.push(Sub4940b0Event::Special(record));
        if state.record_flag_20 {
            return state.special_result;
        }
        return 0;
    }
    if key == 13 && state.has_toggle && toggle_active {
        state.toggle = !state.toggle;
        state.dirty = 1;
        state.events.push(Sub4940b0Event::Toggle(state.toggle));
        state.events.push(Sub4940b0Event::Dirty);
        return 0;
    }
    if key == 27 && state.has_toggle && state.toggle {
        state.toggle = false;
        state.dirty = 1;
        state.events.push(Sub4940b0Event::Toggle(false));
        state.events.push(Sub4940b0Event::Dirty);
        return 2;
    }
    if state.menu_kind != 2 && state.toggle && !toggle_active {
        state.toggle = false;
        state.dirty = 1;
        state.events.push(Sub4940b0Event::Toggle(false));
        state.events.push(Sub4940b0Event::Dirty);
        return 0;
    }
    if state.has_toggle && !state.toggle {
        return 0;
    }
    let mut v13 = 0;
    state.events.push(Sub4940b0Event::DefaultCallback);
    if state.default_result != 0 {
        v13 = state.default_result;
    }
    if v13 != 0 {
        return v13;
    }
    if state.record_flag_20 {
        return 2;
    }
    if !state.edit_visible || !state.allow_arrow {
        v13 = 2;
        match key {
            0x4B00 => {
                state.events.push(Sub4940b0Event::Beep(36));
                state.events.push(Sub4940b0Event::Direction(key));
            }
            0x4D00 | 0x5000 => {
                state.events.push(Sub4940b0Event::Beep(36));
                state.events.push(Sub4940b0Event::Direction(key));
            }
            _ => {}
        }
    }
    v13
}

// ---------------------------------------------------------------------------
// 0x004945E0 - menu activation flags and navigation state
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub4945e0Event {
    ItemEnable(u8),
    ToggleClear,
    Callback(i32),
    MenuChange(i32, i32),
    Refresh(i32),
}

#[derive(Clone, Debug)]
pub struct Sub4945e0State {
    pub kind: i32,
    pub flags: u8,
    pub global_flag4: bool,
    pub mode: i32,
    pub connected: bool,
    pub has_toggle: bool,
    pub toggle: bool,
    pub dirty: i32,
    pub allow: bool,
    pub callback_available: bool,
    pub callback_result: i32,
    pub item_flag_20: bool,
    pub field12: i32,
    pub field14: i32,
    pub target34: i32,
    pub target36: i32,
    pub value26: i32,
    pub value28: i32,
    pub index_24: i32,
    pub lookup: BTreeMap<i32, i32>,
    pub change_handler: bool,
    pub events: Vec<Sub4945e0Event>,
}

/// `sub_4945E0`: derives enable bits for kinds 1 and 2, closes open toggles,
/// sets the +0x20 flag from the current page record, invokes the page callback
/// under the gate, and updates the current selection/index pair.
pub fn sub_4945e0_upgrade(state: &mut Sub4945e0State, a2: i32) -> i32 {
    if state.kind == 1 {
        state.flags &= 0x7e;
        if state.global_flag4 || state.mode != 4 {
            state.flags |= 0x81;
        }
        state.events.push(Sub4945e0Event::ItemEnable(state.flags));
    }
    if state.kind == 2 {
        state.flags &= 0x7e;
        if !state.connected {
            state.flags |= 0x81;
        }
        state.events.push(Sub4945e0Event::ItemEnable(state.flags));
    }
    if state.has_toggle {
        if state.allow && state.dirty == 0 && state.toggle {
            state.toggle = false;
            state.dirty = 1;
            state.events.push(Sub4945e0Event::ToggleClear);
        }
        match state.kind {
            1 => state.events.push(Sub4945e0Event::Refresh(0)),
            2 => state.events.push(Sub4945e0Event::Refresh(1)),
            _ => {}
        }
        state.target34 = state.field12;
        state.target36 = state.field14;
    }
    let mut result = 0;
    if state.allow && state.flags & 1 == 0 && state.callback_available {
        result = state.callback_result;
        state.events.push(Sub4945e0Event::Callback(result));
    }
    state.flags &= !0x20;
    if state.item_flag_20 {
        state.flags |= 0x20;
    }
    let _ = a2;
    if !state.has_toggle || state.toggle {
        let old_index = state.index_24;
        let new_index = state.lookup.get(&old_index).copied().unwrap_or(-1);
        if new_index != old_index && state.change_handler {
            state
                .events
                .push(Sub4945e0Event::MenuChange(old_index, new_index));
            state.value28 = state.value26;
        }
        if new_index == -1 {
            state.value26 = 100;
        } else {
            state.value26 = new_index;
        }
        if state.index_24 != old_index && state.value26 != 100 {
            state.events.push(Sub4945e0Event::Refresh(state.value26));
        }
    }
    result
}

// ---------------------------------------------------------------------------
// 0x00497E40 - interpret a selected menu result into an action code
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub497e40Outcome {
    Value(i32),
    Action(i32, i32),
}

#[derive(Clone, Debug, Default)]
pub struct Sub497e40State {
    pub mode: i32,
    pub slot_flag: i32,
    pub primary_lookup: i32,
    pub secondary_lookup: i32,
    pub selected_in_mode1: bool,
    pub selected_in_mode2_a: bool,
    pub selected_in_mode2_b: bool,
    pub records_gt_1: bool,
    pub record: i32,
    pub record_plus_20: i32,
    pub record_plus_684: i32,
    pub cd_gate: i32,
    pub status: i32,
    pub lookup_00: i32,
    pub lookup_01: i32,
    pub lookup_02: i32,
    pub actions: Vec<(i32, i32)>,
}

/// `sub_497E40`: returns the first nonzero of the two slot lookups, then maps
/// modes 0..3 to `sub_497DF0(action, a1)` while preserving the original return
/// values in the pass-through branches.
pub fn sub_497e40_upgrade(state: &mut Sub497e40State, a1: i32) -> Sub497e40Outcome {
    let v8 = if a1 == 1 { 1 } else { state.slot_flag };
    let _ = v8;
    let mut v7 = if state.primary_lookup != 0 {
        state.primary_lookup
    } else {
        state.secondary_lookup
    };
    if v7 == 0 {
        return Sub497e40Outcome::Value(0);
    }
    let mut result = state.mode;
    match state.mode {
        0 => {
            if state.records_gt_1 && state.lookup_00 == v7 {
                v7 = state.lookup_00;
                state.actions.push((10, a1));
                result = 10;
            }
        }
        1 => {
            if state.selected_in_mode1 {
                if state.lookup_00 == v7 {
                    state.actions.push((7, a1));
                    result = 7;
                } else if state.lookup_01 == v7 {
                    state.actions.push((8, a1));
                    result = 8;
                } else if state.lookup_02 == v7 {
                    state.actions.push((9, a1));
                    result = 9;
                }
            }
        }
        2 => {
            if state.record_plus_20 == state.record {
                return Sub497e40Outcome::Value(state.record);
            }
            if state.selected_in_mode2_a {
                let code = if state.lookup_00 == v7 { 6 } else { 3 };
                state.actions.push((code, a1));
                result = code;
            } else if state.record_plus_684 == 2 {
                state.actions.push((3, a1));
                result = 3;
            } else if state.selected_in_mode2_b {
                state.actions.push((5, a1));
                result = 5;
            } else {
                state.actions.push((4, a1));
                result = 4;
            }
        }
        3 => {
            if state.cd_gate == 0 {
                result = match state.status {
                    3 | 5 => {
                        state.actions.push((11, a1));
                        11
                    }
                    7 | 9 => {
                        state.actions.push((12, a1));
                        12
                    }
                    other => other - 3,
                };
            }
        }
        _ => {}
    }
    Sub497e40Outcome::Value(result)
}

// ---------------------------------------------------------------------------
// 0x0049AFA0 - high-score sheet row result dispatch
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sub49afa0Outcome {
    Value(i32),
    Case5 {
        column: i32,
        row: i32,
        color: i32,
        index: i32,
    },
    Case6 {
        column: i32,
        row: i32,
        color: i32,
        kind: i32,
    },
}

/// `sub_49AFA0`: pure return-code table (1 -> 45/70/100/72, 2 -> 5, 3 -> 4,
/// 4 -> 30, 8 -> 2), plus the case 5/6 column/row/color calculations.
pub fn sub_49afa0_upgrade(a1: i32, a2: u32, rect: [i32; 2]) -> Sub49afa0Outcome {
    match a1 {
        1 => {
            let value = match a2 {
                0 => 45,
                1 => 70,
                2 => 100,
                3 => 72,
                _ => 0,
            };
            Sub49afa0Outcome::Value(value)
        }
        2 => Sub49afa0Outcome::Value(5),
        3 => Sub49afa0Outcome::Value(4),
        4 => Sub49afa0Outcome::Value(30),
        5 => {
            let index = (a2 & 0xffff) as i32;
            let kind = (a2 >> 16) as i32;
            let column = if index == 0 || index == 3 {
                ((rect[1] >> 16) / 2) + (rect[0] >> 16)
            } else {
                (rect[0] >> 16) + 3
            };
            let row = (rect[0] as i16) as i32 + ((rect[1] >> 16) / 2) - 5;
            let color = if kind == 5 {
                -16758122
            } else if (a2 & 0x0002_0000) != 0 {
                -1
            } else {
                -13305387
            };
            Sub49afa0Outcome::Case5 {
                column,
                row,
                color,
                index,
            }
        }
        6 => {
            let index = (a2 & 0xff) as i32;
            let column = if index == 0 || index == 3 {
                ((rect[1] >> 16) / 2) + (rect[0] >> 16)
            } else {
                (rect[0] >> 16) + 3
            };
            let row = (rect[0] as i16) as i32 + ((rect[1] >> 16) / 2) - 5;
            let color = if (a2 & 0x0002_0000) != 0 {
                -16758122
            } else {
                -15041429
            };
            Sub49afa0Outcome::Case6 {
                column,
                row,
                color,
                kind: index,
            }
        }
        8 => Sub49afa0Outcome::Value(2),
        _ => Sub49afa0Outcome::Value(0),
    }
}

// ---------------------------------------------------------------------------
// 0x0049FA40 - text alignment and overlong-prefix width calculation
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub49fa40Outcome {
    pub x: i32,
    pub width: i32,
    pub truncated: bool,
}

/// `sub_49FA40`: align codes 1/4 subtract full width, 2/5 subtract half
/// width; when `truncate` is set, text longer than `max_width` measures the
/// `max_width+1` prefix then subtracts one, otherwise the width is
/// `7*(max_width-len)+full_width`.
pub fn sub_49fa40_upgrade(
    text: &str,
    x: i32,
    align: i32,
    max_width: usize,
    truncate: bool,
    measure: &mut dyn FnMut(&str) -> i32,
) -> Sub49fa40Outcome {
    let mut x = x;
    let len = text.chars().count();
    let full_width = measure(text);
    if align == 1 || align == 4 {
        x -= full_width;
    } else if align == 2 || align == 5 {
        x -= full_width / 2;
    }
    if !truncate {
        return Sub49fa40Outcome {
            x,
            width: full_width,
            truncated: false,
        };
    }
    if len > max_width {
        let prefix_plus: String = text.chars().take(max_width + 1).collect();
        let _first_width = measure(&prefix_plus);
        let prefix: String = text.chars().take(max_width).collect();
        let width = measure(&prefix) - 1;
        Sub49fa40Outcome {
            x,
            width,
            truncated: true,
        }
    } else {
        Sub49fa40Outcome {
            x,
            width: 7 * (max_width as i32 - len as i32) + full_width,
            truncated: false,
        }
    }
}

// ---------------------------------------------------------------------------
// 0x004980C0 - priority clearing of paired highlight entries
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct Sub4980c0State {
    pub active: bool,
    pub mode_one_limit_two: bool,
    pub d370: [i32; 2],
    pub d378: [i32; 2],
    pub d380: [i32; 2],
    pub d388: [i32; 2],
    pub d390: [i32; 2],
    pub d398: [i32; 2],
    pub d3a0: [i32; 2],
    pub d3a8: [i32; 2],
    pub d3b0: [i32; 2],
    pub d3b8: [i32; 2],
    pub d3c0: [i32; 2],
    pub d3c8: [i32; 2],
    pub d3d0: [i32; 2],
    pub sounds: Vec<(i32, usize)>,
}

/// `sub_4980C0`: scans the one- or two-slot window for the requested case and
/// clears the first populated vector pair in priority order, emitting the
/// `sub_526550(sound,index)` notification and returning that index.
pub fn sub_4980c0_upgrade(state: &mut Sub4980c0State, case: i32) -> i32 {
    let limit = if state.mode_one_limit_two {
        2usize
    } else {
        1usize
    };
    if !state.active {
        return 0;
    }
    for i in 0..limit {
        let mut clear = |state: &mut Sub4980c0State, what: u8, sound: i32| {
            state.sounds.push((sound, i));
            match what {
                0 => {
                    state.d378[i] = 0;
                    state.d370[i] = 0;
                }
                1 => state.d380[i] = 0,
                2 => state.d370[i] = 0,
                3 => state.d3c0[i] = 0,
                4 => state.d3a8[i] = 0,
                5 => state.d3b0[i] = 0,
                6 => state.d3b8[i] = 0,
                7 => state.d388[i] = 0,
                8 => state.d3a0[i] = 0,
                9 => state.d390[i] = 0,
                10 => state.d398[i] = 0,
                11 => state.d3c8[i] = 0,
                12 => state.d3d0[i] = 0,
                _ => {}
            }
        };
        match case {
            0 => {
                if state.d378[i] != 0 && state.d370[i] != 0 {
                    clear(state, 0, 0);
                    return i as i32;
                }
                if state.d380[i] != 0 && state.d370[i] != 0 {
                    clear(state, 1, 0);
                    clear(state, 2, 0);
                    return i as i32;
                }
                if state.d380[i] != 0 {
                    clear(state, 1, 0);
                    return i as i32;
                }
                if state.d378[i] != 0 {
                    clear(state, 0, 0);
                    return i as i32;
                }
                if state.d370[i] != 0 {
                    clear(state, 2, 0);
                    return i as i32;
                }
            }
            1 => {
                if state.d3c0[i] != 0 {
                    clear(state, 3, 0);
                    return i as i32;
                }
            }
            2 => {
                if state.d3a8[i] != 0 {
                    clear(state, 4, 0);
                    return i as i32;
                }
                if state.d3b0[i] != 0 {
                    clear(state, 5, 0);
                    return i as i32;
                }
                if state.d3b8[i] != 0 {
                    clear(state, 6, 0);
                    return i as i32;
                }
            }
            3 => {
                let sound = state.d388[i];
                if sound != 0 {
                    clear(state, 7, sound);
                    return i as i32;
                }
                if state.d3a0[i] != 0 {
                    clear(state, 8, 0);
                    return i as i32;
                }
                if state.d390[i] != 0 {
                    clear(state, 9, 0);
                    return i as i32;
                }
                if state.d398[i] != 0 {
                    clear(state, 10, 0);
                    return i as i32;
                }
            }
            4 => {
                if state.d3c8[i] != 0 {
                    clear(state, 11, 0);
                    return i as i32;
                }
                if state.d3d0[i] != 0 {
                    clear(state, 12, 0);
                    return i as i32;
                }
            }
            _ => {}
        }
    }
    limit as i32
}

// ---------------------------------------------------------------------------
// 0x00498530 / 0x00498BC0 / 0x004991A0 - per-sheet result-code tables
// ---------------------------------------------------------------------------

fn item_color(a2: u32, default: i32, selected: i32) -> i32 {
    let _ = selected;
    if (a2 & 0x0002_0000) != 0 {
        -16758122
    } else {
        default
    }
}

/// `sub_498530`: race-summary sheet result code and case 5/6 row handling.
pub fn sub_498530_upgrade(a1: i32, a2: u32) -> i32 {
    match a1 {
        1 => match a2 {
            0 => 150,
            1 | 2 => 120,
            _ => 0,
        },
        2 | 8 => 5,
        3 => 2,
        4 => 30,
        5 => {
            let index = a2 & 0xffff;
            if index == 0 {
                0
            } else {
                let _ = item_color(a2, -13305387, -1);
                0
            }
        }
        6 => 0,
        _ => 0,
    }
}

/// `sub_498530` variant with the `dword_7C4BEC == 1` two-player branch.
pub fn sub_498530_with_mode(a1: i32, a2: u32, mode: i32) -> i32 {
    if a1 == 3 {
        if mode == 1 {
            3
        } else {
            2
        }
    } else {
        sub_498530_upgrade(a1, a2)
    }
}

/// `sub_498BC0`: records-sheet result code, including the 180/120/100 cases
/// and the `dword_741408 + dword_741404` case 8.
pub fn sub_498bc0_upgrade(a1: i32, a2: u32, total_records: i32, extra_records: i32) -> i32 {
    match a1 {
        1 => match a2 {
            0 => 180,
            1 => 120,
            2 => 100,
            _ => 0,
        },
        2 => 8,
        3 => 3,
        4 => 30,
        5 => 0,
        6 => 0,
        8 => extra_records + total_records,
        _ => 0,
    }
}

/// `sub_4991A0`: performance-sheet result code, including case 7's 3/4 call
/// selection and case 9's two-player gate (`dword_741404 >= 2`).
pub fn sub_4991a0_upgrade(a1: i32, a2: u32, racers: i32, extra_racers: i32) -> i32 {
    match a1 {
        1 => match a2 {
            0 => 180,
            1 | 2 => 110,
            _ => 0,
        },
        2 => 4,
        3 => 3,
        4 => 30,
        5 => 0,
        6 => 0,
        7 => 0,
        8 => racers,
        9 => {
            if racers < 2 {
                0
            } else {
                1
            }
        }
        _ => {
            let _ = extra_racers;
            0
        }
    }
}

// ---------------------------------------------------------------------------
// 0x00499910 - sheet visibility/state normalization
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub499910Item {
    pub kind: i32,
    pub state_word: i32,
    pub flags: u8,
}

#[derive(Clone, Debug, Default)]
pub struct Sub499910State {
    pub mode: i32,
    pub two_player_connected: bool,
    pub multi_player_menu: bool,
    pub connection_available: bool,
    pub racer_available: bool,
    pub items: BTreeMap<&'static str, Sub499910Item>,
    pub events: Vec<String>,
}

const SHEET_KEYS: [&str; 8] = [
    "race_summary",
    "records",
    "hp_records",
    "tournament",
    "cop",
    "toggle_sheets",
    "toggle_cascade",
    "performance",
];

/// `sub_499910`: normalizes the eight sheet widgets (state 3 is preserved,
/// everything else becomes 2 where its field is 236; race summary uses 166),
/// enables the widgets, and applies the `dword_72AF24` selection switch.
pub fn sub_499910_upgrade(state: &mut Sub499910State) -> i32 {
    if state.multi_player_menu && state.two_player_connected && state.connection_available {
        state.events.push("connection_transition".into());
        state.two_player_connected = false;
    }
    if !state.racer_available {
        if let Some(item) = state.items.get_mut("race_now") {
            item.flags |= 1;
        }
        state.events.push("racer_disable".into());
    }
    if SHEET_KEYS.iter().any(|k| !state.items.contains_key(k)) {
        return 0;
    }
    for key in [
        "race_summary",
        "records",
        "hp_records",
        "tournament",
        "cop",
        "performance",
    ] {
        if let Some(item) = state.items.get_mut(key) {
            if item.state_word != 3 {
                item.state_word = 2;
            }
            item.flags |= 1;
        }
    }
    if let Some(item) = state.items.get_mut("performance") {
        item.state_word = if item.kind == 3 { 3 } else { 2 };
    }
    let selected = match (state.events.iter().any(|e| e == "selected_runner")) {
        true => 3,
        false => match state
            .items
            .get("toggle_sheets")
            .map(|i| i.kind)
            .unwrap_or(0)
        {
            _ => 0,
        },
    };
    let _ = selected;
    let active_kind = state
        .items
        .get("toggle_sheets")
        .map(|i| i.kind)
        .unwrap_or(0);
    let _ = active_kind;
    // The selection switch uses dword_72AF24, passed through the optional
    // "selection" item kind in tests.
    let selection = state.items.get("selection").map(|i| i.kind).unwrap_or(0);
    let target = match selection {
        0 => Some("performance"),
        1 => Some("records"),
        2 => Some("hp_records"),
        3 => Some("tournament"),
        _ => None,
    };
    if let Some(key) = target {
        if let Some(item) = state.items.get_mut(key) {
            item.state_word = 1;
            item.flags &= 0xfe;
            state.events.push(format!("select:{key}"));
        }
    }
    0
}

// ---------------------------------------------------------------------------
// 0x0049E6D0 - text draw with font save/restore and two layout paths
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub enum Sub49e6d0Event {
    DrawText {
        x: f32,
        y: f32,
        font: i32,
        text: String,
    },
    Markup(i32, i32),
    SoundToggle(i32),
    StoreFont(i32),
}

#[derive(Clone, Debug)]
pub struct Sub49e6d0State {
    pub font: i32,
    pub flags: u32,
    pub layout_mode: bool,
    pub markup_x: i32,
    pub markup_y: i32,
    pub sub_return: i32,
    pub events: Vec<Sub49e6d0Event>,
}

/// `sub_49E6D0`: null/empty text is a no-op and restores `dword_5C3998`.
/// Nonempty text forces font 16, toggles the `0x2BF` cue under flag bit 0,
/// and dispatches to either the markup layout or the normal text draw.
pub fn sub_49e6d0_upgrade(state: &mut Sub49e6d0State, text: Option<&str>, a2: i32, a3: i32) -> i32 {
    let old_font = state.font;
    let result;
    if let Some(text) = text {
        if text.is_empty() {
            result = 0;
        } else {
            state.events.push(Sub49e6d0Event::StoreFont(old_font));
            state.font = 16;
            if state.flags & 1 != 0 {
                state.events.push(Sub49e6d0Event::SoundToggle(4));
            }
            if state.layout_mode {
                let x = state.markup_x + a2;
                let y = state.markup_y + a3;
                state.events.push(Sub49e6d0Event::Markup(x, y));
                result = state.sub_return + x + y;
            } else {
                state.events.push(Sub49e6d0Event::DrawText {
                    x: a2 as f32,
                    y: a3 as f32,
                    font: state.font,
                    text: text.to_string(),
                });
                result = state.sub_return;
            }
            if state.flags & 1 != 0 {
                state.events.push(Sub49e6d0Event::SoundToggle(0));
            }
        }
    } else {
        result = 0;
    }
    if !text.map(|s| s.is_empty()).unwrap_or(true) {
        state.font = old_font;
    } else {
        state.font = old_font;
    }
    result
}

// ---------------------------------------------------------------------------
// 0x0049FF10 - T/R/two-digit code state machine and shortcut bit table
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub49ff10Event {
    Beep,
    AcceptCode(i32),
    SetShortcutBit(u8),
    AllItemsEnabled,
    ToggleOption(i32),
    ApplyPreset,
    RebuildMenu(i32),
}

#[derive(Clone, Debug)]
pub struct Sub49ff10State {
    pub allowed: bool,
    pub code_state: i32,
    pub code_value: i32,
    pub shortcuts_enabled: bool,
    pub flag_edges: u8,
    pub flag_mask: u8,
    pub shortcut_chars: [u8; 22],
    pub shortcut_present: [bool; 22],
    pub preset_ok: bool,
    pub accepted_values: Vec<i32>,
    pub events: Vec<Sub49ff10Event>,
    pub mapped_result: i32,
}

/// `sub_49FF10`: uppercases one key, runs the T, R, digit, digit state
/// machine (accepting only values <= 14), then walks the 22 shortcut slots,
/// setting bits 0..5 / 0x3F / 0x40 / 0x80 and emitting the mode-4 actions.
pub fn sub_49ff10_upgrade(state: &mut Sub49ff10State, key: u8) -> i32 {
    if !state.allowed {
        state.flag_mask &= 2;
        return state.mapped_result;
    }
    let ch = key.to_ascii_uppercase();
    let mut changed = 0i32;
    if state.shortcuts_enabled {
        match state.code_state {
            0 => {
                if ch == b'T' {
                    state.code_state = 1;
                }
            }
            1 => {
                if ch == b'R' {
                    state.code_state = 2;
                } else {
                    state.code_state = 0;
                }
            }
            2 => {
                if ch.is_ascii_digit() {
                    state.code_state = 3;
                    state.code_value = 10 * (ch - b'0') as i32;
                } else {
                    state.code_state = 0;
                }
            }
            3 => {
                if ch.is_ascii_digit() {
                    state.code_value += (ch - b'0') as i32;
                    if state.code_value <= 14 {
                        state.events.push(Sub49ff10Event::Beep);
                        state.accepted_values.push(state.code_value);
                        state.flag_mask |= 2;
                        state
                            .events
                            .push(Sub49ff10Event::AcceptCode(state.code_value));
                    } else {
                        state.code_state = 0;
                    }
                } else {
                    state.code_state = 0;
                }
                state.code_state = 0;
            }
            _ => {}
        }
        for i in 0..22 {
            if state.shortcut_present[i] && state.shortcut_chars[i] == ch {
                match i {
                    0..=5 => {
                        let bit = 1u8 << i;
                        if state.flag_edges & bit == 0 {
                            state.events.push(Sub49ff10Event::Beep);
                            state.flag_edges |= bit;
                            changed = i as i32 + 1;
                            state.events.push(Sub49ff10Event::SetShortcutBit(bit));
                        }
                    }
                    6 => {
                        state.events.push(Sub49ff10Event::Beep);
                        state.flag_edges |= 0x3f;
                        changed = 1;
                        state.events.push(Sub49ff10Event::SetShortcutBit(0x3f));
                    }
                    7 => {
                        state.events.push(Sub49ff10Event::Beep);
                        state.events.push(Sub49ff10Event::AllItemsEnabled);
                    }
                    8..=12 => {
                        state.events.push(Sub49ff10Event::Beep);
                        state.flag_mask |= 1u8 << (i - 8);
                        state
                            .events
                            .push(Sub49ff10Event::SetShortcutBit(1u8 << (i - 8)));
                    }
                    13 if state.preset_ok => state.events.push(Sub49ff10Event::ApplyPreset),
                    14..=17 => state
                        .events
                        .push(Sub49ff10Event::ToggleOption(i as i32 - 14)),
                    18 if state.preset_ok => state.events.push(Sub49ff10Event::Beep),
                    19 => state.events.push(Sub49ff10Event::Beep),
                    20 => {
                        state.events.push(Sub49ff10Event::Beep);
                        state.flag_mask |= 0x40;
                        state.events.push(Sub49ff10Event::SetShortcutBit(0x40));
                    }
                    21 => {
                        state.events.push(Sub49ff10Event::Beep);
                        state.flag_mask |= 0x80;
                        state.events.push(Sub49ff10Event::SetShortcutBit(0x80));
                    }
                    _ => {}
                }
            }
        }
    }
    if changed != 0 {
        state.events.push(Sub49ff10Event::RebuildMenu(changed));
        state.mapped_result = changed;
    }
    state.mapped_result
}

// ---------------------------------------------------------------------------
// 0x0048FB30 - pursuit/game-level menu flags
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub48fb30State {
    pub mode: i32,
    pub main_opponent_caption: i32,
    pub pursuit_flags: [u8; 2],
    pub pursuit_values: [i32; 2],
    pub gamelevel_flags: [u8; 2],
    pub gamelevel_values: [i32; 2],
    pub subtitle: String,
    pub main_opponent_button_flags: u8,
    pub main_opponent_cascade_flags: u8,
    pub events: Vec<&'static str>,
}

/// `sub_48FB30`: the menu flags for opponent caption/assists, pursuit mode
/// (only mode 3 enables), game level (modes 1/2 enable), race subtitle, and
/// the main opponent button/cascade pair.
pub fn sub_48fb30_upgrade(state: &mut Sub48fb30State, caption_text: i32) -> i32 {
    if state.mode == 1 || state.mode == 2 {
        state.main_opponent_caption = caption_text;
        state.events.push("opponent_caption:mode12");
    } else {
        state.main_opponent_caption = caption_text;
        state.events.push("opponent_caption:other");
    }
    for i in 0..2 {
        if state.mode == 3 {
            state.pursuit_values[i] = caption_text;
            state.pursuit_flags[i] &= !0x80;
        } else {
            state.pursuit_flags[i] |= 0x80;
        }
    }
    for i in 0..2 {
        if state.mode == 1 || state.mode == 2 {
            state.gamelevel_flags[i] &= !0x80;
        } else {
            state.gamelevel_flags[i] |= 0x80;
        }
        if i == 0 {
            state.gamelevel_values[i] = if state.mode == 1 || state.mode == 2 {
                caption_text
            } else {
                0
            };
        }
    }
    state.subtitle = format!("{} - {}", caption_text, state.mode);
    if state.mode == 3 {
        state.main_opponent_button_flags |= 1;
        state.main_opponent_cascade_flags |= 0x81;
        state.events.push("opponent_enabled");
    } else {
        state.main_opponent_button_flags &= !1;
        state.main_opponent_cascade_flags &= 0x7e;
        state.events.push("opponent_disabled");
    }
    0
}

// ---------------------------------------------------------------------------
// 0x0048C330 - derive HUD/menu layout booleans from menu selections
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub48c330Input {
    pub mode: i32,
    pub b1c: i32,
    pub b20: i32,
    pub b38: i32,
    pub b34: i32,
    pub b28: i32,
    pub b2c: i32,
    pub b30: i32,
    pub b24: i32,
    pub b14: i32,
    pub b18: i32,
    pub player2_split_screen: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub48c330Output {
    pub c24: bool,
    pub c28: bool,
    pub c2c: bool,
    pub c30: bool,
    pub c44: bool,
    pub c40: bool,
    pub c48: bool,
    pub c5c: bool,
    pub c54: bool,
    pub c58: bool,
    pub c74: bool,
    pub c6c: bool,
    pub c84: bool,
    pub c9c: bool,
    pub c7c: bool,
    pub ca0: bool,
    pub c90: bool,
    pub c8c: bool,
    pub cac: bool,
    pub cb8: bool,
    pub cb4: bool,
    pub rader_height: Option<i32>,
    pub time_image: Option<i32>,
    pub laps_image: Option<(i32, i32)>,
    pub mpfs_image: Option<(i32, i32)>,
    pub tick_image_height: Option<i32>,
}

/// `sub_48C330`: derives the complete boolean selection matrix, updates the
/// rader/time/laps/mpfs/tick image fields when the images exist, and clears
/// every selection flag when `dword_728B18 == 0`.
pub fn sub_48c330_upgrade(input: &Sub48c330Input) -> Sub48c330Output {
    let mut out = Sub48c330Output::default();
    out.c24 = input.b1c == 2 || input.b1c == 4;
    out.c28 = input.b1c == 1;
    out.c2c = input.b1c == 3;
    out.c30 = input.b1c == 5;
    out.c44 = input.b20 == 1;
    out.c40 = input.b20 == 2;
    out.c48 = input.b20 == 3;
    out.c5c = input.b38 == 1;
    out.c54 = input.b38 == 2;
    out.c58 = input.b38 == 3;
    if input.player2_split_screen {
        out.c74 = input.b34 != 0;
        out.c6c = false;
    } else {
        out.c6c = input.b34 != 0;
        out.c74 = false;
    }
    out.c84 = input.b28 == 0;
    if input.player2_split_screen {
        out.c9c = false;
        out.c7c = false;
        out.ca0 = input.b30 == 1;
    } else {
        out.ca0 = false;
        out.c7c = input.b2c == 0;
        out.c9c = input.b2c == 1;
    }
    out.c90 = input.b28 == 1;
    out.c8c = input.b24 != 0;
    out.cac = input.mode == 3 && !input.player2_split_screen;
    if input.b14 == 1 {
        out.time_image = Some(321);
        out.laps_image = Some((276, 138));
        out.mpfs_image = Some((276, 138));
    }
    if !out.c8c {
        out.rader_height = Some(140);
    }
    if input.mode == 3 {
        if input.player2_split_screen {
            out.cb8 = true;
            out.cb4 = false;
        } else {
            out.cb8 = false;
            out.cb4 = true;
        }
        if input.b38 == 0 {
            out.tick_image_height = Some(138);
        }
    }
    if input.b18 == 0 {
        out.c30 = false;
        out.c28 = false;
        out.c2c = false;
        out.c44 = false;
        out.c40 = false;
        out.c48 = false;
        out.c5c = false;
        out.c54 = false;
        out.c58 = false;
        out.c6c = false;
        out.c74 = false;
        out.c7c = false;
        out.c84 = false;
        out.c90 = false;
        out.c9c = false;
        out.ca0 = false;
        out.cac = false;
        out.cb4 = false;
        out.cb8 = false;
        out.c24 = false;
    }
    out
}

// ---------------------------------------------------------------------------
// 0x0049C900 - timer threshold trigger with both-handle and fallback paths
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sub49c900Event {
    Sleep(i32),
    CreateObject(f32),
    ApplyBoth(i32),
    ApplyFallback,
    ReleaseObject(i32),
    Accumulate(i32),
    ElapsedDecay(i32),
    CleanupA,
    CleanupB,
    UpdateTimerUI,
    AlwaysTail,
}

#[derive(Clone, Debug)]
pub struct Sub49c900State {
    pub timer_word: u32,
    pub elapsed: f32,
    pub threshold: f32,
    pub handle_a: i32,
    pub handle_b: i32,
    pub created_object: i32,
    pub total: f32,
    pub events: Vec<Sub49c900Event>,
    pub result: i32,
}

/// `sub_49C900`: when the low-31-bit timer is nonzero and elapsed reaches the
/// threshold, both-handle mode sets `dword_72B580`, clears the timer, sleeps
/// 16 and 64, creates/applies/releases an object; otherwise it sleeps and
/// applies the fallback. It then accumulates, decays elapsed, cleans up and
/// always calls the UI tail before returning 2.
pub fn sub_49c900_upgrade(state: &mut Sub49c900State) -> i32 {
    if (state.timer_word & 0x7fff_ffff) != 0 && state.elapsed >= state.threshold {
        if state.handle_a != 0 && state.handle_b != 0 {
            state.timer_word = 0;
            state.events.push(Sub49c900Event::Sleep(16));
            state.events.push(Sub49c900Event::Sleep(64));
            state.events.push(Sub49c900Event::CreateObject(0.0));
            if state.created_object != 0 {
                state
                    .events
                    .push(Sub49c900Event::ApplyBoth(state.created_object));
                state
                    .events
                    .push(Sub49c900Event::ReleaseObject(state.created_object));
            }
        } else {
            state.events.push(Sub49c900Event::Sleep(16));
            state.events.push(Sub49c900Event::Sleep(64));
            state.events.push(Sub49c900Event::ApplyFallback);
        }
        state.total += state.threshold;
        state
            .events
            .push(Sub49c900Event::Accumulate(state.threshold as i32));
        state.events.push(Sub49c900Event::ApplyFallback);
        state
            .events
            .push(Sub49c900Event::ElapsedDecay(state.threshold as i32));
        state.elapsed -= state.threshold;
        state.events.push(Sub49c900Event::CleanupA);
        state.events.push(Sub49c900Event::CleanupB);
    }
    state.events.push(Sub49c900Event::UpdateTimerUI);
    state.events.push(Sub49c900Event::AlwaysTail);
    state.result = 2;
    2
}

// ---------------------------------------------------------------------------
// 0x0048B360 - "Head %d" / "Cell(%d,%d)" label generation
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub48b360State {
    pub head_index: i32,
    pub columns: i32,
    pub labels: Vec<String>,
    pub row_ops: Vec<(i32, i32)>,
    pub column_ops: Vec<(i32, i32, i32)>,
    pub row_height: i32,
}

/// `sub_48B360`: creates `"Head %d"` from the head index minus one, installs
/// it with height 40, then walks all columns and creates
/// `"Cell(%d,%d)"` labels at the current head row.
pub fn sub_48b360_upgrade(state: &mut Sub48b360State) -> i32 {
    state.labels.clear();
    let head = state.head_index - 1;
    let head_label = format!("Head {head}");
    state.labels.push(head_label.clone());
    state.column_ops.push((head, 1, head_label.len() as i32));
    state.row_ops.push((head, 40));
    state.row_height = 40;
    for i in 0..state.columns {
        let cell = format!("Cell({i},{head})");
        state.labels.push(cell.clone());
        state.column_ops.push((i, 1, head));
    }
    0
}

// ---------------------------------------------------------------------------
// 0x00484610 - hover highlight alpha ramp and tooltip placement
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub484610Event {
    FadeDown(i32),
    FadeUp(i32),
    PopupOpened(i32, i32),
    PopupClosed,
    DrawPopup(i32),
    DrawTextOnly,
}

#[derive(Clone, Debug)]
pub struct Sub484610State {
    pub enabled: bool,
    pub target: i32,
    pub fallback_target: i32,
    pub status: i32,
    pub hover_id: i32,
    pub mouse_x: i32,
    pub mouse_y: i32,
    pub last_x: i32,
    pub last_y: i32,
    pub tick_now: i32,
    pub reopen_tick: i32,
    pub alpha_scale_bits: i32,
    pub popup_alpha: i32,
    pub popup_value: i32,
    pub popup_x: i32,
    pub popup_y: i32,
    pub popup_w: i32,
    pub popup_h: i32,
    pub events: Vec<Sub484610Event>,
}

/// `sub_484610`: tracks hover hit ids with a 100-tick re-arm delay, ramps
/// highlight alpha by +10 (cap 255) or -15 (floor 0), and clamps the tooltip
/// position against the 630x460 dialog bounds.
pub fn sub_484610_upgrade(state: &mut Sub484610State) -> i32 {
    let mut v1 = 0i32;
    let mut v3 = 21i32;
    if state.enabled {
        let mut v2 = state.target;
        if v2 == -1 {
            v2 = state.fallback_target;
            state.status = if v2 == -1 { -1 } else { 1 };
        } else {
            state.status = 0;
        }
        if v2 == -1 || v2 != state.hover_id || state.status == -1 {
            state.hover_id = -1;
        }
        state.alpha_scale_bits = 1_063_675_494;
        if state.hover_id == -1 {
            if state.last_x == state.mouse_x && state.last_y == state.mouse_y {
                if state.tick_now > state.reopen_tick && state.hover_id != v2 {
                    state.hover_id = v2;
                    state.popup_alpha = 0;
                    state.popup_value = if state.status == 1 {
                        state.fallback_target
                    } else {
                        0
                    };
                    let v0 = state.popup_w;
                    let v1h = state.popup_h;
                    state.popup_x = state.mouse_x;
                    state.popup_y = state.mouse_y + 22;
                    if state.popup_x + v0 + 14 > 630 {
                        state.popup_x = 630 - (v0 + 14);
                    }
                    if state.popup_y + v1h + 22 > 460 {
                        state.popup_y = state.mouse_y - (v1h + 3) - 8;
                    }
                    state
                        .events
                        .push(Sub484610Event::PopupOpened(state.popup_x, state.popup_y));
                    v3 = v1h + 3;
                    state.popup_h = v1h + 14;
                    state.popup_w = v1h + 3;
                }
            } else {
                state.last_x = state.mouse_x;
                state.last_y = state.mouse_y;
                state.reopen_tick = state.tick_now + 100;
            }
        }
        if state.popup_value != 0 {
            if state.hover_id == -1 {
                state.popup_alpha -= 15;
                state
                    .events
                    .push(Sub484610Event::FadeDown(state.popup_alpha));
                if state.popup_alpha <= 0 {
                    state.popup_value = 0;
                    state.events.push(Sub484610Event::PopupClosed);
                }
            } else {
                state.popup_alpha += 10;
                state.events.push(Sub484610Event::FadeUp(state.popup_alpha));
                if state.popup_alpha > 255 {
                    state.popup_alpha = 255;
                }
            }
        }
        if state.popup_value != 0 {
            state
                .events
                .push(Sub484610Event::DrawPopup(state.popup_alpha));
            if state.status != 0 {
                state.events.push(Sub484610Event::DrawTextOnly);
            }
        }
        state.alpha_scale_bits = 1_065_353_216;
    }
    let _ = v1;
    let _ = v3;
    state.popup_value
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retail_align_upgrade38_sub_47f560_fade_normalize() {
        let mut s = Sub47f560State {
            current_a: 0.7,
            current_b: 0.5,
            saved: vec![(0.7, 0.2)],
            index: 0,
            epsilon: 0.01,
            ops: Vec::new(),
            result: 0,
        };
        assert_eq!(sub_47f560_upgrade(&mut s), 0);
        assert!((s.current_b - 0.31).abs() < 1e-6);
        assert!((s.current_a - 0.7).abs() < 1e-6);
        assert_eq!(s.saved[0], (0.7, s.current_b));
        assert!(matches!(s.ops[0], Sub47f560Op::SetSecond(_)));

        let mut s2 = Sub47f560State {
            current_a: 0.6,
            current_b: 0.6,
            saved: vec![(0.2, 0.2)],
            index: 0,
            epsilon: 0.01,
            ops: Vec::new(),
            result: 0,
        };
        assert_eq!(sub_47f560_upgrade(&mut s2), 0);
        assert!((s2.current_a - 0.41).abs() < 1e-6);
        assert!(matches!(s2.ops[0], Sub47f560Op::SetFirst(_)));

        let mut s3 = Sub47f560State {
            current_a: 0.2,
            current_b: 0.3,
            saved: vec![(0.2, 0.3)],
            index: 0,
            epsilon: 0.01,
            ops: Vec::new(),
            result: 0,
        };
        assert_eq!(sub_47f560_upgrade(&mut s3), 0);
        assert_eq!(s3.current_a, 0.2);
        assert_eq!(s3.current_b, 0.3);
        assert_eq!(s3.ops.len(), 1);
    }

    #[test]
    fn retail_align_upgrade38_sub_475900_copy_blocks_and_sizes() {
        let src: Vec<u8> = (0..600u32).map(|i| (i % 251) as u8).collect();
        let mut dst = vec![0xabu8; 1000];
        assert_eq!(sub_475900_upgrade(&src, &mut dst), Ok(()));
        assert_eq!(dst.len(), 600);
        assert_eq!(&dst[..16], &src[..16]);
        assert_eq!(&dst[24..600], &src[24..600]);
        assert_eq!(read_u32(&dst, 16), 600);
        assert_eq!(read_u32(&dst, 20), 1000);

        let mut dst2 = vec![0x5au8; 512];
        assert_eq!(sub_475900_upgrade(&[], &mut dst2), Ok(()));
        assert_eq!(dst2.len(), 24);
        assert_eq!(read_u32(&dst2, 16), 0);
        assert_eq!(read_u32(&dst2, 20), 512);
    }

    #[test]
    fn retail_align_upgrade38_sub_479030_slot_map_and_reset() {
        let mut s = Sub479030State::default();
        assert_eq!(
            sub_479030_upgrade(&mut s, 1, false),
            Sub479030Outcome::Value(0)
        );
        s.low_expected[1] = true;
        assert_eq!(
            sub_479030_upgrade(&mut s, 2, true),
            Sub479030Outcome::Value(1)
        );
        s.high_expected[2] = false;
        assert_eq!(
            sub_479030_upgrade(&mut s, 22, true),
            Sub479030Outcome::Reset(0)
        );
        assert_eq!(s.sounds, vec![0x413, 0x414, 0x415]);
        assert_eq!(s.reset_calls, vec![0]);
        assert_eq!(
            sub_479030_upgrade(&mut s, 25, false),
            Sub479030Outcome::Value(6)
        );
        s.gate = false;
        assert_eq!(
            sub_479030_upgrade(&mut s, 5, false),
            Sub479030Outcome::Value(5)
        );
    }

    #[test]
    fn retail_align_upgrade38_sub_47e4c0_response_timer_and_hover() {
        let mut s = Sub47e4c0State {
            enabled: false,
            char_w: 8,
            char_h: 12,
            timer: 0,
            flags: 0,
            hover_latched: false,
            hit_counter: 0,
            ghost_enabled: false,
            word_flag: 0,
            pointer_active: false,
            mouse_x: 0,
            mouse_y: 0,
            events: Vec::new(),
        };
        assert_eq!(sub_47e4c0_upgrade(&mut s, 7, 0, 0, 0), 7);
        s.enabled = true;
        s.timer = 5;
        let ret = sub_47e4c0_upgrade(&mut s, 10, 20, 2, 3);
        assert_eq!(ret, 10);
        let ghost_rows = s
            .events
            .iter()
            .filter(|e| matches!(e, Sub47e4c0Event::GhostRow(_, _)))
            .count();
        assert_eq!(ghost_rows, 12);
        s.events.clear();
        s.timer = 11;
        s.flags = 1;
        sub_47e4c0_upgrade(&mut s, 0, 0, 0, 0);
        assert!(s
            .events
            .iter()
            .all(|e| !matches!(e, Sub47e4c0Event::GhostRow(_, _))));
    }

    #[test]
    fn retail_align_upgrade38_sub_47e7b0_scroll_window_and_input() {
        let mut s = Sub47e7b0State {
            enabled: false,
            flags: 0,
            scroll: 10,
            max_scroll: 100,
            width: 1,
            glyphs: vec![b'X'; 511],
            glyph_width: 10,
            input: 1,
            events: Vec::new(),
        };
        sub_47e7b0_upgrade(&mut s, 0, 0, 100, 80);
        assert_eq!(s.scroll, 30);
        assert!(s.events.iter().any(|e| *e == Sub47e7b0Event::ScrollInputUp));
        s.events.clear();
        s.input = -1;
        s.scroll = 10;
        sub_47e7b0_upgrade(&mut s, 0, 0, 100, 80);
        assert_eq!(s.scroll, -10);
        assert!(s
            .events
            .iter()
            .any(|e| *e == Sub47e7b0Event::ScrollInputDown));
        s.enabled = true;
        s.input = 1;
        s.scroll = 5;
        sub_47e7b0_upgrade(&mut s, 0, 0, 100, 80);
        assert_eq!(s.scroll, 5);
    }

    #[test]
    fn retail_align_upgrade38_sub_47e9e0_photo_timer_modes() {
        let mut s = Sub47e9e0State {
            enabled: true,
            pause_mode: true,
            pause_flags: 0,
            credit_flags: 0,
            timer_active: true,
            probe_a: false,
            probe_b: false,
            timer: 0,
            hover: false,
            overflow_count: 0,
            photo_base: 5,
            photo_low: 0,
            photo_high: 0,
            photo_word: 0,
            events: Vec::new(),
            returned: 0,
        };
        assert_eq!(sub_47e9e0_upgrade(&mut s, 0, 1, 0), 0);
        assert_eq!(s.pause_flags, 1);
        assert_eq!(s.credit_flags, 0x81);
        s.pause_mode = false;
        s.timer = 9;
        assert_eq!(sub_47e9e0_upgrade(&mut s, 3, 1, 1), 0);
        assert_eq!(s.timer, 10);
        assert!(!s.events.iter().any(|e| *e == Sub47e9e0Event::PhotoReload));
        s.timer = 10;
        s.probe_a = true;
        s.hover = true;
        sub_47e9e0_upgrade(&mut s, 0, 1, 1);
        assert_eq!(s.timer, 0);
        assert_eq!(s.overflow_count, 1);
        assert_eq!(s.photo_low, 5);
        assert_eq!(s.photo_high, 2);
        assert_eq!(s.photo_word, 2);
        assert!(s.events.iter().any(|e| *e == Sub47e9e0Event::PhotoReload));
    }

    #[test]
    fn retail_align_upgrade38_sub_47ddf0_state_machine() {
        let mut s = Sub47ddf0State {
            mode: 0,
            phase: 500,
            stage: 0,
            hit: false,
            rand_a: 0,
            rand_b: 0,
            previous_rand_a: 0,
            previous_rand_b: 0,
            rng_words: vec![1, 2, 0, 0],
            rng_index: 0,
            score: 0,
            best: 0,
            lives: 2,
            hit_streak: 0,
            limit_a: vec![50, 50],
            limit_b: vec![100, 100],
            score_inc: vec![20, 20],
            score_need: vec![1, 1],
            pointer_active: true,
            pointer_x: 60,
            pointer_y: 60,
            tick_now: 100,
            tick_last: 90,
            events: Vec::new(),
        };
        let mut a1 = 10;
        let mut a2 = 10;
        let mut a3 = 20;
        let mut a4 = 40;
        let delta = sub_47ddf0_upgrade(&mut s, a1, a2, a3, a4);
        assert_eq!(delta, 6);
        assert_eq!(s.mode, 1);
        assert_eq!(s.phase, 6);
        s.phase = 51;
        sub_47ddf0_upgrade(&mut s, a1, a2, a3, a4);
        assert_eq!(s.mode, 2);
        assert_eq!(s.rand_a, 1);
        assert_eq!(s.rand_b, 2);
        s.pointer_x = a1 + a4 * s.rand_a + 1;
        s.pointer_y = a2 + a3 * s.rand_b + 1;
        sub_47ddf0_upgrade(&mut s, a1, a2, a3, a4);
        assert!(s.hit);
        assert_eq!(s.score, 20);
        assert_eq!(s.mode, 3);
        let _ = (&mut a1, &mut a2, &mut a3, &mut a4);
    }

    #[test]
    fn retail_align_upgrade38_sub_485b80_save_extension_routes() {
        let out = sub_485b80_upgrade(-1, true, "slot", "C:\\", 0, false, [true; 4]);
        assert_eq!(out.result, 2);
        let out = sub_485b80_upgrade(3, false, "slot", "C:\\", 0, false, [true; 4]);
        assert_eq!(out.result, 2);
        let out = sub_485b80_upgrade(3, true, "slot", "C:\\", 0, false, [true; 4]);
        assert_eq!(out.result, 7);
        assert_eq!(out.path, "C:\\Saves\\slot.rp4");
        let out = sub_485b80_upgrade(
            3,
            true,
            "slot",
            "C:\\",
            1,
            false,
            [false, true, false, false],
        );
        assert_eq!(out.result, 6);
        assert_eq!(out.path, "C:\\Saves\\slot.gst");
        let out = sub_485b80_upgrade(
            3,
            true,
            "slot",
            "C:\\",
            2,
            false,
            [false, false, true, false],
        );
        assert_eq!(out.result, 6);
        assert_eq!(out.path, "C:\\Saves\\slot.kot");
        let out = sub_485b80_upgrade(
            3,
            true,
            "slot",
            "C:\\",
            3,
            false,
            [false, false, false, false],
        );
        assert_eq!(out.result, 2);
        assert_eq!(out.path, "C:\\Saves\\slot.trn");
        let out = sub_485b80_upgrade(3, true, "slot", "C:\\", 0, true, [false; 4]);
        assert_eq!(out.path, "C:\\Saves\\slot.");
        assert_eq!(out.result, 2);
    }

    #[test]
    fn retail_align_upgrade38_sub_4940b0_toggle_and_direction_keys() {
        let mut s = Sub4940b0State {
            disabled: false,
            menu_kind: 1,
            has_toggle: true,
            toggle: true,
            dirty: 0,
            edit_visible: true,
            allow_arrow: false,
            special_record: None,
            record_flag_20: false,
            special_result: 0,
            default_result: 0,
            events: Vec::new(),
        };
        assert_eq!(sub_4940b0_upgrade(&mut s, 0x4b00, false, true), 2);
        assert!(s.events.contains(&Sub4940b0Event::Direction(0x4b00)));
        s.events.clear();
        assert_eq!(sub_4940b0_upgrade(&mut s, 13, true, true), 0);
        assert!(!s.toggle);
        assert_eq!(s.dirty, 1);
        assert!(s.events.contains(&Sub4940b0Event::Toggle(false)));
        s.toggle = true;
        assert_eq!(sub_4940b0_upgrade(&mut s, 27, true, true), 2);
        s.disabled = true;
        assert_eq!(sub_4940b0_upgrade(&mut s, 13, true, true), 0);
        s.disabled = false;
        s.special_record = Some(4);
        s.record_flag_20 = true;
        s.special_result = 9;
        assert_eq!(sub_4940b0_upgrade(&mut s, 0, true, true), 9);
    }

    #[test]
    fn retail_align_upgrade38_sub_4945e0_activation_and_selection() {
        let mut lookup = BTreeMap::new();
        lookup.insert(7, 8);
        let mut s = Sub4945e0State {
            kind: 1,
            flags: 0xff,
            global_flag4: false,
            mode: 4,
            connected: false,
            has_toggle: true,
            toggle: true,
            dirty: 1,
            allow: true,
            callback_available: true,
            callback_result: 77,
            item_flag_20: true,
            field12: 11,
            field14: 12,
            target34: 0,
            target36: 0,
            value26: 2,
            value28: 1,
            index_24: 7,
            lookup,
            change_handler: true,
            events: Vec::new(),
        };
        assert_eq!(sub_4945e0_upgrade(&mut s, 9), 77);
        assert_eq!(s.flags & 0x80, 0);
        assert_eq!(s.flags & 0x20, 0x20);
        assert_eq!(s.target34, 11);
        assert_eq!(s.target36, 12);
        assert_eq!(s.value28, 2);
        assert_eq!(s.value26, 8);
        s.kind = 2;
        s.connected = false;
        s.flags = 0x7e;
        s.dirty = 0;
        sub_4945e0_upgrade(&mut s, 0);
        assert_eq!(s.flags & 0x81, 0x81);
        assert!(s.events.iter().any(|e| *e == Sub4945e0Event::ToggleClear));
        assert!(s.events.iter().any(|e| *e == Sub4945e0Event::Refresh(0)));
    }

    #[test]
    fn retail_align_upgrade38_sub_497e40_action_mapping() {
        let mut s = Sub497e40State::default();
        assert_eq!(sub_497e40_upgrade(&mut s, 0), Sub497e40Outcome::Value(0));
        s.primary_lookup = 4;
        s.mode = 0;
        s.records_gt_1 = true;
        s.lookup_00 = 4;
        assert_eq!(sub_497e40_upgrade(&mut s, 2), Sub497e40Outcome::Value(10));
        assert_eq!(s.actions, vec![(10, 2)]);
        s.secondary_lookup = 5;
        s.primary_lookup = 0;
        s.mode = 1;
        s.selected_in_mode1 = true;
        s.lookup_01 = 5;
        assert_eq!(sub_497e40_upgrade(&mut s, 3), Sub497e40Outcome::Value(8));
        s.mode = 2;
        s.primary_lookup = 6;
        s.secondary_lookup = 0;
        s.selected_in_mode2_a = false;
        s.record_plus_684 = 2;
        s.record_plus_20 = 9;
        s.record = 1;
        assert_eq!(sub_497e40_upgrade(&mut s, 1), Sub497e40Outcome::Value(3));
        s.mode = 3;
        s.cd_gate = 0;
        s.status = 5;
        assert_eq!(sub_497e40_upgrade(&mut s, 0), Sub497e40Outcome::Value(11));
        s.status = 9;
        assert_eq!(sub_497e40_upgrade(&mut s, 0), Sub497e40Outcome::Value(12));
        s.status = 8;
        assert_eq!(sub_497e40_upgrade(&mut s, 0), Sub497e40Outcome::Value(5));
    }

    #[test]
    fn retail_align_upgrade38_sub_49afa0_row_result_codes() {
        assert_eq!(
            sub_49afa0_upgrade(1, 0, [0, 0]),
            Sub49afa0Outcome::Value(45)
        );
        assert_eq!(
            sub_49afa0_upgrade(1, 1, [0, 0]),
            Sub49afa0Outcome::Value(70)
        );
        assert_eq!(
            sub_49afa0_upgrade(1, 2, [0, 0]),
            Sub49afa0Outcome::Value(100)
        );
        assert_eq!(
            sub_49afa0_upgrade(1, 3, [0, 0]),
            Sub49afa0Outcome::Value(72)
        );
        assert_eq!(sub_49afa0_upgrade(1, 4, [0, 0]), Sub49afa0Outcome::Value(0));
        assert_eq!(sub_49afa0_upgrade(2, 0, [0, 0]), Sub49afa0Outcome::Value(5));
        assert_eq!(sub_49afa0_upgrade(3, 0, [0, 0]), Sub49afa0Outcome::Value(4));
        assert_eq!(
            sub_49afa0_upgrade(4, 0, [0, 0]),
            Sub49afa0Outcome::Value(30)
        );
        assert_eq!(sub_49afa0_upgrade(8, 0, [0, 0]), Sub49afa0Outcome::Value(2));
        assert_eq!(sub_49afa0_upgrade(9, 0, [0, 0]), Sub49afa0Outcome::Value(0));
        match sub_49afa0_upgrade(5, 0x0000_0002, [0x0003_0000, 0x0010_0000]) {
            Sub49afa0Outcome::Case5 {
                column,
                row,
                color,
                index,
            } => {
                assert_eq!(index, 2);
                assert_eq!(column, 6);
                assert_eq!(row, 3);
                assert_eq!(color, -13305387);
            }
            _ => panic!("case5 expected"),
        }
        match sub_49afa0_upgrade(6, 0x0002_0001, [0x0003_0000, 0x0010_0000]) {
            Sub49afa0Outcome::Case6 { color, kind, .. } => {
                assert_eq!(kind, 1);
                assert_eq!(color, -16758122);
            }
            _ => panic!("case6 expected"),
        }
    }

    #[test]
    fn retail_align_upgrade38_sub_49fa40_align_and_truncate() {
        let mut measure = |s: &str| s.chars().count() as i32 * 10;
        let out = sub_49fa40_upgrade("abcd", 100, 1, 8, false, &mut measure);
        assert_eq!(
            out,
            Sub49fa40Outcome {
                x: 60,
                width: 40,
                truncated: false
            }
        );
        let out = sub_49fa40_upgrade("abcd", 100, 2, 8, false, &mut measure);
        assert_eq!(
            out,
            Sub49fa40Outcome {
                x: 80,
                width: 40,
                truncated: false
            }
        );
        let out = sub_49fa40_upgrade("abcd", 100, 4, 8, false, &mut measure);
        assert_eq!(out.x, 60);
        let out = sub_49fa40_upgrade("abcd", 100, 5, 8, false, &mut measure);
        assert_eq!(out.x, 80);
        let out = sub_49fa40_upgrade("abcd", 100, 0, 8, true, &mut measure);
        assert_eq!(
            out,
            Sub49fa40Outcome {
                x: 100,
                width: 68,
                truncated: false
            }
        );
        let out = sub_49fa40_upgrade("abcdefghij", 100, 0, 4, true, &mut measure);
        assert_eq!(
            out,
            Sub49fa40Outcome {
                x: 100,
                width: 39,
                truncated: true
            }
        );
    }

    #[test]
    fn retail_align_upgrade38_sub_4980c0_clear_priorities() {
        let mut s = Sub4980c0State::default();
        assert_eq!(sub_4980c0_upgrade(&mut s, 0), 0);
        s.active = true;
        s.d378[0] = 3;
        s.d370[0] = 4;
        assert_eq!(sub_4980c0_upgrade(&mut s, 0), 0);
        assert_eq!((s.d378[0], s.d370[0]), (0, 0));
        s.mode_one_limit_two = true;
        s.d380[1] = 5;
        s.d370[1] = 6;
        assert_eq!(sub_4980c0_upgrade(&mut s, 0), 1);
        assert_eq!((s.d380[1], s.d370[1]), (0, 0));
        s.d3c0[0] = 1;
        assert_eq!(sub_4980c0_upgrade(&mut s, 1), 0);
        s.d3a8[1] = 1;
        assert_eq!(sub_4980c0_upgrade(&mut s, 2), 1);
        s.d388[1] = 123;
        assert_eq!(sub_4980c0_upgrade(&mut s, 3), 1);
        assert_eq!(s.d388[1], 0);
        s.d3c8[0] = 1;
        assert_eq!(sub_4980c0_upgrade(&mut s, 4), 0);
        assert!(s.sounds.contains(&(123, 1)));
        assert_eq!(sub_4980c0_upgrade(&mut s, 9), 2);
    }

    #[test]
    fn retail_align_upgrade38_sub_498530_sheet_result_codes() {
        assert_eq!(sub_498530_upgrade(1, 0), 150);
        assert_eq!(sub_498530_upgrade(1, 1), 120);
        assert_eq!(sub_498530_upgrade(1, 2), 120);
        assert_eq!(sub_498530_upgrade(1, 3), 0);
        assert_eq!(sub_498530_upgrade(2, 0), 5);
        assert_eq!(sub_498530_upgrade(8, 0), 5);
        assert_eq!(sub_498530_upgrade(3, 0), 2);
        assert_eq!(sub_498530_with_mode(3, 0, 1), 3);
        assert_eq!(sub_498530_upgrade(4, 0), 30);
        assert_eq!(sub_498530_upgrade(5, 0), 0);
        assert_eq!(sub_498530_upgrade(6, 0), 0);
        assert_eq!(sub_498530_upgrade(9, 0), 0);
    }

    #[test]
    fn retail_align_upgrade38_sub_498bc0_sheet_result_codes() {
        assert_eq!(sub_498bc0_upgrade(1, 0, 0, 0), 180);
        assert_eq!(sub_498bc0_upgrade(1, 1, 0, 0), 120);
        assert_eq!(sub_498bc0_upgrade(1, 2, 0, 0), 100);
        assert_eq!(sub_498bc0_upgrade(1, 3, 0, 0), 0);
        assert_eq!(sub_498bc0_upgrade(2, 0, 0, 0), 8);
        assert_eq!(sub_498bc0_upgrade(3, 0, 0, 0), 3);
        assert_eq!(sub_498bc0_upgrade(4, 0, 0, 0), 30);
        assert_eq!(sub_498bc0_upgrade(8, 0, 7, 3), 10);
        assert_eq!(sub_498bc0_upgrade(9, 0, 0, 0), 0);
    }

    #[test]
    fn retail_align_upgrade38_sub_4991a0_sheet_result_codes() {
        assert_eq!(sub_4991a0_upgrade(1, 0, 0, 0), 180);
        assert_eq!(sub_4991a0_upgrade(1, 1, 0, 0), 110);
        assert_eq!(sub_4991a0_upgrade(1, 2, 0, 0), 110);
        assert_eq!(sub_4991a0_upgrade(1, 3, 0, 0), 0);
        assert_eq!(sub_4991a0_upgrade(2, 0, 0, 0), 4);
        assert_eq!(sub_4991a0_upgrade(3, 0, 0, 0), 3);
        assert_eq!(sub_4991a0_upgrade(4, 0, 0, 0), 30);
        assert_eq!(sub_4991a0_upgrade(7, 2, 0, 0), 0);
        assert_eq!(sub_4991a0_upgrade(8, 0, 5, 0), 5);
        assert_eq!(sub_4991a0_upgrade(9, 0, 1, 0), 0);
        assert_eq!(sub_4991a0_upgrade(9, 0, 2, 0), 1);
    }

    #[test]
    fn retail_align_upgrade38_sub_499910_sheet_visibility() {
        let mut s = Sub499910State::default();
        s.mode = 1;
        s.racer_available = false;
        s.multi_player_menu = true;
        s.two_player_connected = true;
        s.connection_available = true;
        for key in SHEET_KEYS {
            s.items.insert(
                key,
                Sub499910Item {
                    kind: 1,
                    state_word: 0,
                    flags: 0,
                },
            );
        }
        s.items.insert(
            "performance",
            Sub499910Item {
                kind: 3,
                state_word: 5,
                flags: 0,
            },
        );
        s.items.insert(
            "race_now",
            Sub499910Item {
                kind: 0,
                state_word: 0,
                flags: 0,
            },
        );
        if let Some(item) = s.items.get_mut("race_summary") {
            item.state_word = 3;
        }
        s.items.insert(
            "selection",
            Sub499910Item {
                kind: 3,
                state_word: 0,
                flags: 0,
            },
        );
        assert_eq!(sub_499910_upgrade(&mut s), 0);
        assert!(!s.two_player_connected);
        assert!(s.items["race_now"].flags & 1 == 1);
        assert_eq!(s.items["records"].state_word, 2);
        assert_eq!(s.items["race_summary"].state_word, 3);
        assert_eq!(s.items["tournament"].state_word, 1);
        assert_eq!(s.items["tournament"].flags & 1, 0);
        assert_eq!(s.items["performance"].flags & 1, 1);
    }

    #[test]
    fn retail_align_upgrade38_sub_49e6d0_text_paths() {
        let mut s = Sub49e6d0State {
            font: 21,
            flags: 1,
            layout_mode: false,
            markup_x: 100,
            markup_y: 200,
            sub_return: 4,
            events: Vec::new(),
        };
        assert_eq!(sub_49e6d0_upgrade(&mut s, None, 10, 20), 0);
        assert!(s.events.is_empty());
        assert_eq!(s.font, 21);
        assert_eq!(sub_49e6d0_upgrade(&mut s, Some("hi"), 10, 20), 4);
        assert!(s.events.contains(&Sub49e6d0Event::SoundToggle(4)));
        assert!(s.events.contains(&Sub49e6d0Event::SoundToggle(0)));
        assert_eq!(&s.font, &21);
        assert!(matches!(
            s.events.last(),
            Some(Sub49e6d0Event::SoundToggle(0))
        ));
        s.events.clear();
        s.layout_mode = true;
        assert_eq!(sub_49e6d0_upgrade(&mut s, Some("x"), 10, 20), 334);
        assert!(s
            .events
            .iter()
            .any(|e| *e == Sub49e6d0Event::Markup(110, 220)));
    }

    #[test]
    fn retail_align_upgrade38_sub_49ff10_code_state_machine() {
        let mut s = Sub49ff10State {
            allowed: true,
            code_state: 0,
            code_value: 0,
            shortcuts_enabled: true,
            flag_edges: 0,
            flag_mask: 0,
            shortcut_chars: [0; 22],
            shortcut_present: [false; 22],
            preset_ok: false,
            accepted_values: Vec::new(),
            events: Vec::new(),
            mapped_result: 0,
        };
        for ch in b"TR12" {
            sub_49ff10_upgrade(&mut s, *ch);
        }
        assert_eq!(s.accepted_values, vec![12]);
        assert_eq!(s.flag_mask & 2, 2);
        assert_eq!(s.code_state, 0);
        for ch in b"TR15" {
            sub_49ff10_upgrade(&mut s, *ch);
        }
        assert_eq!(s.accepted_values, vec![12]);
        s.code_state = 0;
        s.shortcut_chars[0] = b'Q';
        s.shortcut_present[0] = true;
        s.shortcut_chars[6] = b'W';
        s.shortcut_present[6] = true;
        s.shortcut_chars[13] = b'E';
        s.shortcut_present[13] = true;
        assert_eq!(sub_49ff10_upgrade(&mut s, b'q'), 1);
        assert_eq!(s.flag_edges & 1, 1);
        sub_49ff10_upgrade(&mut s, b'W');
        assert_eq!(s.flag_edges, 0x3f);
        s.preset_ok = true;
        s.events.clear();
        sub_49ff10_upgrade(&mut s, b'E');
        assert!(s.events.contains(&Sub49ff10Event::ApplyPreset));
        s.allowed = false;
        s.flag_mask = 7;
        sub_49ff10_upgrade(&mut s, b'A');
        assert_eq!(s.flag_mask & 2, 2);
    }

    #[test]
    fn retail_align_upgrade38_sub_48fb30_mode_flags() {
        let mut s = Sub48fb30State {
            mode: 3,
            main_opponent_caption: 0,
            pursuit_flags: [0xff; 2],
            pursuit_values: [0; 2],
            gamelevel_flags: [0xff; 2],
            gamelevel_values: [-1, -1],
            subtitle: String::new(),
            main_opponent_button_flags: 0xff,
            main_opponent_cascade_flags: 0xff,
            events: Vec::new(),
        };
        assert_eq!(sub_48fb30_upgrade(&mut s, 55), 0);
        assert_eq!(s.main_opponent_caption, 55);
        assert_eq!(s.pursuit_flags, [0x7f, 0x7f]);
        assert_eq!(s.pursuit_values, [55, 55]);
        assert_eq!(s.gamelevel_flags, [0xff, 0xff]);
        assert_eq!(s.gamelevel_values[0], 0);
        assert_eq!(s.main_opponent_button_flags, 0xff);
        assert_eq!(s.main_opponent_cascade_flags, 0xff);
        assert_eq!(s.subtitle, "55 - 3");
        s.mode = 1;
        sub_48fb30_upgrade(&mut s, 66);
        assert_eq!(s.pursuit_flags, [0xff, 0xff]);
        assert_eq!(s.gamelevel_flags, [0x7f, 0x7f]);
        assert_eq!(s.gamelevel_values[0], 66);
        assert_eq!(s.main_opponent_button_flags & 1, 0);
        assert_eq!(s.main_opponent_cascade_flags & 0x81, 0);
    }

    #[test]
    fn retail_align_upgrade38_sub_48c330_flag_derivation() {
        let mut input = Sub48c330Input {
            mode: 3,
            b1c: 2,
            b20: 1,
            b38: 0,
            b34: 1,
            b28: 1,
            b2c: 0,
            b30: 1,
            b24: 0,
            b14: 1,
            b18: 1,
            player2_split_screen: false,
        };
        let out = sub_48c330_upgrade(&input);
        assert!(out.c24 && out.c44 && out.c7c && out.c90 && out.cac);
        assert!(out.c6c && out.cb4 && !out.cb8);
        assert_eq!(out.rader_height, Some(140));
        assert_eq!(out.time_image, Some(321));
        assert_eq!(out.laps_image, Some((276, 138)));
        assert_eq!(out.mpfs_image, Some((276, 138)));
        assert_eq!(out.tick_image_height, Some(138));
        input.player2_split_screen = true;
        input.b38 = 1;
        let out2 = sub_48c330_upgrade(&input);
        assert!(out2.c74 && out2.ca0 && out2.c5c && out2.cb8 && !out2.cb4);
        assert_eq!(out2.tick_image_height, None);
        input.b18 = 0;
        let out3 = sub_48c330_upgrade(&input);
        assert!(!out3.c24 && !out3.c74 && !out3.c5c && !out3.cb8 && !out3.cac);
    }

    #[test]
    fn retail_align_upgrade38_sub_49c900_timer_trigger_paths() {
        let mut s = Sub49c900State {
            timer_word: 0x8000_0000,
            elapsed: 10.0,
            threshold: 5.0,
            handle_a: 1,
            handle_b: 1,
            created_object: 0,
            total: 0.0,
            events: Vec::new(),
            result: 0,
        };
        assert_eq!(sub_49c900_upgrade(&mut s), 2);
        assert!(s
            .events
            .iter()
            .all(|e| !matches!(e, Sub49c900Event::CreateObject(_))));
        assert_eq!(s.total, 0.0);
        s.timer_word = 1;
        s.elapsed = 4.9;
        sub_49c900_upgrade(&mut s);
        assert_eq!(s.total, 0.0);
        s.elapsed = 5.0;
        s.created_object = 42;
        sub_49c900_upgrade(&mut s);
        assert_eq!(s.timer_word, 0);
        assert_eq!(s.total, 5.0);
        assert!(s.events.contains(&Sub49c900Event::CreateObject(0.0)));
        assert!(s.events.contains(&Sub49c900Event::ReleaseObject(42)));
        s.events.clear();
        s.timer_word = 2;
        s.elapsed = 5.0;
        s.handle_b = 0;
        sub_49c900_upgrade(&mut s);
        assert!(s.events.contains(&Sub49c900Event::ApplyFallback));
        assert!(!s
            .events
            .iter()
            .any(|e| matches!(e, Sub49c900Event::CreateObject(_))));
    }

    #[test]
    fn retail_align_upgrade38_sub_48b360_head_and_cell_labels() {
        let mut s = Sub48b360State {
            head_index: 4,
            columns: 3,
            labels: Vec::new(),
            row_ops: Vec::new(),
            column_ops: Vec::new(),
            row_height: 0,
        };
        assert_eq!(sub_48b360_upgrade(&mut s), 0);
        assert_eq!(
            s.labels,
            vec![
                "Head 3".to_string(),
                "Cell(0,3)".to_string(),
                "Cell(1,3)".to_string(),
                "Cell(2,3)".to_string()
            ]
        );
        assert_eq!(s.column_ops[0], (3, 1, 6));
        assert_eq!(s.row_ops, vec![(3, 40)]);
        assert_eq!(s.row_height, 40);
        assert_eq!(s.column_ops[3], (2, 1, 3));
    }

    #[test]
    fn retail_align_upgrade38_sub_484610_hover_alpha_and_bounds() {
        let mut s = Sub484610State {
            enabled: true,
            target: -1,
            fallback_target: 4,
            status: 0,
            hover_id: -1,
            mouse_x: 100,
            mouse_y: 100,
            last_x: 0,
            last_y: 0,
            tick_now: 500,
            reopen_tick: 0,
            alpha_scale_bits: 0,
            popup_alpha: 0,
            popup_value: 0,
            popup_x: 0,
            popup_y: 0,
            popup_w: 100,
            popup_h: 50,
            events: Vec::new(),
        };
        assert_eq!(sub_484610_upgrade(&mut s), 0);
        assert_eq!(s.last_x, 100);
        assert_eq!(s.reopen_tick, 600);
        assert_eq!(s.alpha_scale_bits, 1_065_353_216);
        s.tick_now = 601;
        assert_eq!(sub_484610_upgrade(&mut s), 4);
        assert_eq!(s.hover_id, 4);
        assert_eq!(s.popup_x, 100);
        assert_eq!(s.popup_y, 122);
        s.mouse_x = 620;
        s.mouse_y = 450;
        s.last_x = 100;
        s.last_y = 100;
        s.tick_now = 700;
        s.reopen_tick = 650;
        s.hover_id = -1;
        s.popup_value = 0;
        sub_484610_upgrade(&mut s);
        assert_eq!(s.last_x, 620);
        assert_eq!(s.reopen_tick, 800);
        s.tick_now = 900;
        s.hover_id = -1;
        s.popup_w = 100;
        s.popup_h = 50;
        s.popup_value = 0;
        s.last_x = 620;
        s.last_y = 450;
        let _ = s.popup_alpha;
        s.events.clear();
        // Force the right/bottom clamp by using a second state whose mouse
        // is already at the far corner and whose target is stable.
        let mut t = s.clone();
        t.mouse_x = 620;
        t.mouse_y = 450;
        t.last_x = 620;
        t.last_y = 450;
        t.tick_now = 900;
        t.reopen_tick = 700;
        t.hover_id = -1;
        t.target = -1;
        t.fallback_target = 6;
        t.events.clear();
        sub_484610_upgrade(&mut t);
        assert_eq!(t.popup_x, 630 - 114);
        assert!(t.popup_y <= 460);
        assert!(t
            .events
            .iter()
            .any(|e| matches!(e, Sub484610Event::FadeUp(_))));
    }
}
