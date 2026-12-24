//! Complete retail models for 25 partial ledger rows below `0x004D0000`.
//!
//! Every body was re-derived from `re/decompiled/all/*.c`, and where the
//! decompiler dropped a register, stack argument or callback return, the x86
//! stream in the retail IDA database was used.  The functions below keep the
//! external callbacks explicit, so their argument order and return values are
//! asserted by the tests instead of being left as unmodelled gaps.

#![allow(dead_code, clippy::too_many_arguments)]

// ---------------------------------------------------------------------------
// 0x00446960 - due-time scheduler ring
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub446960Entry {
    pub add: i32,
    pub has_callback: bool,
}

/// `sub_446960`: `due = entry.add + last`; only `due < now` runs the current
/// callback after storing `last = now`.  When that callback returns zero the
/// next slot is selected only if the following slot's callback pointer is
/// non-null (`*(base + 8*index + 8) != 0`); otherwise the ring wraps to 0.
/// The selected callback's result is returned, or the untouched due value.
pub fn sub_446960_upgrade(
    entries: &[Sub446960Entry],
    index: &mut usize,
    last: &mut i32,
    now: i32,
    mut call: impl FnMut(usize) -> i32,
) -> i32 {
    if entries.is_empty() {
        return 0;
    }
    let current = *index;
    let due = entries[current].add.wrapping_add(*last);
    if due < now {
        *last = now;
        let result = call(current);
        if result == 0 {
            let next = if current + 1 < entries.len() && entries[current + 1].has_callback {
                current + 1
            } else {
                0
            };
            *index = next;
            return call(next);
        }
        return result;
    }
    due
}

// ---------------------------------------------------------------------------
// 0x004774A0 - eight-float running truncating sum
// ---------------------------------------------------------------------------

/// `sub_4774A0`: the loop index starts at zero (the x87 stream clears `edx`
/// before the loop).  Index 0 is skipped when either probe is not its unset
/// value (probe A must be 0 and probe B must be -1).  Each step adds the f32
/// element in double precision, then truncates the running sum to i32.
pub fn sub_4774a0_upgrade(values: &[f32; 8], probe_a: i32, probe_b: i32) -> i32 {
    let mut sum = 0i32;
    for i in 0..8 {
        if (i != 0 || probe_a == 0) && (i != 0 || probe_b == -1) {
            let next = f64::from(sum) + f64::from(values[i]);
            sum = next as i32;
        }
    }
    sum
}

// ---------------------------------------------------------------------------
// 0x0040C0A0 - next-richest eligible racer and previous-lap wrap
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub40c0a0Racer {
    pub field676: i32,
    pub flag504: u8,
    pub state684: i32,
    pub field248: i32,
}

/// `sub_40C0A0`: selects the strictly lowest `field676` below 10000, skipping
/// racers whose flag504 bit 0 coexists with state 3 or 4.  After 640 ticks
/// past the start tick, the winning racer's previous track node (wrapped by
/// `total_laps`) is written into the caller's own `field248`.  The tail call
/// `sub_448FC0(a2, 6)` supplies the return value.
pub fn sub_40c0a0_upgrade(
    racers: &[Sub40c0a0Racer],
    self_field248: &mut i32,
    total_laps: i32,
    start_tick: i32,
    now: i32,
    a2: i32,
    mut finish: impl FnMut(i32, i32) -> i32,
) -> i32 {
    let mut chosen: Option<usize> = None;
    let mut best = 10000i32;
    for (i, racer) in racers.iter().enumerate() {
        let blocked = racer.flag504 & 1 != 0 && (racer.state684 == 3 || racer.state684 == 4);
        if !blocked && racer.field676 < best {
            chosen = Some(i);
            best = racer.field676;
        }
    }
    if start_tick.wrapping_add(640) < now {
        if let Some(index) = chosen {
            let node = racers[index].field248;
            *self_field248 = if node - 1 >= 0 {
                node - 1
            } else {
                total_laps.wrapping_add(node).wrapping_sub(1)
            };
        }
    }
    finish(a2, 6)
}

// ---------------------------------------------------------------------------
// 0x0046E210 - panel-button / device-command dispatcher
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub46e210Device {
    pub present: bool,
    pub flag8: bool,
}

fn panel_dispatch(
    slot: i32,
    a2: i32,
    devices: &[Sub46e210Device],
    submit: &mut dyn FnMut(usize, i32, [u32; 5]) -> i32,
) -> i32 {
    let mut result = slot;
    if slot == 16 || slot == 19 {
        // The recursive call reloads eax = loop index and edx = a2.
        for i in 0..16 {
            result = panel_dispatch(i, a2, devices, submit);
        }
    } else if (0..16).contains(&slot) {
        result = slot;
        if devices.get(slot as usize).is_some_and(|d| d.present) {
            result = 17 * slot;
            if devices[slot as usize].flag8 {
                let payload = [20, 16, 0, 0, u32::from(a2 != 0)];
                result = submit(slot as usize, 9, payload);
            }
        }
    }
    result
}

/// `sub_46E210`: slots 16 and 19 fan out to recursive calls for slots 0..15.
/// A present device slot below 16 first yields `17 * slot`; when its flag
/// byte at `dword_68952C[34*slot]` has bit 3 set it calls method 9 through
/// vtable+24 with the five-dword payload `[20, 16, 0, 0, a2 != 0]`.
pub fn sub_46e210_upgrade(
    slot: i32,
    a2: i32,
    devices: &[Sub46e210Device],
    mut submit: impl FnMut(usize, i32, [u32; 5]) -> i32,
) -> i32 {
    panel_dispatch(slot, a2, devices, &mut submit)
}

// ---------------------------------------------------------------------------
// 0x004A9890 / 0x004A9E90 - numeric field layout
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub4a9890Layout {
    pub x: i16,
    pub y: i16,
    pub width: i16,
    pub height: i16,
    pub text: Option<String>,
}

/// `sub_4A9890`: copies x/y to the widget fields, sets width to 20, measures
/// an optional label with `sub_49F240`, then the value text when its pointer
/// is non-null.  An editing field uses its text buffer at +128; otherwise the
/// f32 is truncated to an integer and formatted through the double `%.6f`
/// path.  The measured widths are added and stored at +42.
pub fn sub_4a9890_upgrade(
    x: i16,
    y: i16,
    label: Option<&[u8]>,
    value: Option<f32>,
    editing: bool,
    edit_text: &[u8],
    mut measure: impl FnMut(&[u8]) -> i32,
) -> Sub4a9890Layout {
    let mut height = 0i32;
    if let Some(label) = label {
        height = height.wrapping_add(measure(label));
    }
    let mut text = None;
    if let Some(value) = value {
        let rendered = if editing {
            String::from_utf8_lossy(edit_text).into_owned()
        } else {
            format!("{:.6}", f64::from(value.trunc() as i32))
        };
        height = height.wrapping_add(measure(rendered.as_bytes()));
        text = Some(rendered);
    }
    Sub4a9890Layout {
        x,
        y,
        width: 20,
        height: height as i16,
        text,
    }
}

/// `sub_4A9E90`: the double-value sibling.  The non-editing `f64` goes
/// directly to `%.6f`; an editing field uses the text at +116.  Labels are
/// measured first, then the rendered value text, and their sum is the height.
pub fn sub_4a9e90_upgrade(
    x: i16,
    y: i16,
    label: Option<&[u8]>,
    value: Option<f64>,
    editing: bool,
    edit_text: &[u8],
    mut measure: impl FnMut(&[u8]) -> i32,
) -> Sub4a9890Layout {
    let mut height = 0i32;
    if let Some(label) = label {
        height = height.wrapping_add(measure(label));
    }
    let mut text = None;
    if let Some(value) = value {
        let rendered = if editing {
            String::from_utf8_lossy(edit_text).into_owned()
        } else {
            format!("{value:.6}")
        };
        height = height.wrapping_add(measure(rendered.as_bytes()));
        text = Some(rendered);
    }
    Sub4a9890Layout {
        x,
        y,
        width: 20,
        height: height as i16,
        text,
    }
}

// ---------------------------------------------------------------------------
// 0x004062D0 - neighbour reaction radius flags
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sub4062d0Vehicle {
    pub flag1692: u8,
    pub is_player_target: bool,
    pub team_enabled: bool,
    pub has_1524: bool,
    pub distance: f32,
}

const SUB_4062D0_RADIUS: f64 = 190.0;
const SUB_4062D0_CFC_SCALE: f64 = 0.7;
const SUB_4062D0_CF8_SCALE: f64 = 0.5;

/// `sub_4062D0`: starts at 190.0, multiplying by the double constants
/// `dbl_59116F = 0.7` for `dword_7C4CFC` and `dbl_591177 = 0.5` for
/// `dword_7C4CF8`.  Every racer clears flag bit 1, and the player-target
/// pointer or a team-enabled candidate within the shared radius sets it
/// again.  A candidate with non-zero `field1524` resets the shared radius to
/// 190.0 before its distance test.  The returned radius is the value left
/// for subsequent iterations.
pub fn sub_4062d0_upgrade(
    vehicles: &mut [Sub4062d0Vehicle],
    cfc: bool,
    cf8: bool,
    mut radius: f32,
) -> f32 {
    radius = SUB_4062D0_RADIUS as f32;
    if cfc {
        radius = (f64::from(radius) * SUB_4062D0_CFC_SCALE) as f32;
    }
    if cf8 {
        radius = (f64::from(radius) * SUB_4062D0_CF8_SCALE) as f32;
    }
    for vehicle in vehicles.iter_mut() {
        vehicle.flag1692 &= !2;
        let mut enabled = false;
        if vehicle.is_player_target {
            enabled = true;
        } else if vehicle.team_enabled {
            if vehicle.has_1524 {
                radius = 190.0;
            }
            if f64::from(vehicle.distance) < f64::from(radius) {
                enabled = true;
            }
        }
        if enabled {
            vehicle.flag1692 |= 2;
        }
    }
    radius
}

// ---------------------------------------------------------------------------
// 0x004CD850 - projected quad vertex records
// ---------------------------------------------------------------------------

/// `sub_4CD850`: computes the initial negated axis vector from matrix column
/// 3 and row 20..22, calls `sub_454100(count, a4, &vector, matrix + 17,
/// out_base)` once, then repeats `count` times filling each 32-byte record's
/// `+16 = point.z`, `+24 = point.x + a6`, `+28 = point.y + a7` from the
/// 12-byte point array.  Returns the original EAX result: the projection
/// return when count <= 0, otherwise the last record's address (`base +
/// 32*(count-1)`).
pub fn sub_4cd850_upgrade(
    matrix: &[f32; 28],
    count: i32,
    points: &[[f32; 3]],
    a4: u32,
    output_base: usize,
    out: &mut [[u32; 8]],
    offset_x: f32,
    offset_y: f32,
    mut project: impl FnMut(i32, u32, [f32; 3], &[f32; 28], &mut [u32; 8]) -> i32,
) -> usize {
    let neg = -matrix[3];
    let head = [neg * matrix[20], neg * matrix[21], neg * matrix[22]];
    assert!(!out.is_empty());
    let projected = project(count, a4, head, matrix, &mut out[0]);
    if count <= 0 {
        return projected as usize;
    }
    let mut destination = 0usize;
    let mut remaining = count;
    while {
        remaining -= 1;
        remaining != -1
    } {
        let point = points[destination];
        out[destination][4] = point[2].to_bits();
        out[destination][6] = (point[0] + offset_x).to_bits();
        out[destination][7] = (point[1] + offset_y).to_bits();
        destination += 1;
    }
    output_base + 32 * (count as usize - 1)
}

// ---------------------------------------------------------------------------
// 0x004C1030 - progress-display numeric packet
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub4c1030Call {
    pub head_word: u32,
    pub argument_one: i32,
    pub first_two_null: bool,
    pub table_tag: u32,
    pub fields: [i32; 6],
    pub last_two_null: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub4c1030Outcome {
    pub fields: [i32; 6],
    pub v9: i32,
    pub returned: i32,
}

pub const SUB_4C1030_TABLE_TAG: u32 = 0x7c47_10;

/// `sub_4C1030`: `v9 = score/375 + 10`, `v8 = max(score-5000, 0)`,
/// `fields[0] = (10 << (v8/180)) + 1700` with an unsigned cap at 5000.
/// Modes 0 and 2 add `bonus * 5000.0`, truncate through i64 and apply the
/// unsigned 10000 cap.  Fields 1 and 2 are zero, field 3 is
/// `(int)(1000000.0 / v9 + 0.5)`.  The final `sub_46EB20` call receives one
/// explicit 1, three null pointers, the table token and the six fields; its
/// return value is returned by the function.
pub fn sub_4c1030_upgrade(
    score: i32,
    bonus: f32,
    mode: i32,
    head_word: u32,
    mut submit: impl FnMut(&Sub4c1030Call) -> i32,
) -> Sub4c1030Outcome {
    let v9 = score / 375 + 10;
    let mut v8 = score - 5000;
    if v8 < 0 {
        v8 = 0;
    }
    let shift = ((v8 / 180) as u32) & 31;
    let mut first = 10i32.wrapping_shl(shift).wrapping_add(1700);
    if first > 5000 {
        first = 5000;
    }
    if mode == 0 || mode == 2 {
        let value = f64::from(bonus) * 5000.0 + f64::from(first);
        let mut narrowed = value as i64 as i32;
        if (narrowed as u32) > 10000 {
            narrowed = 10000;
        }
        first = narrowed;
    }
    let v4 = 1_000_000.0 / f64::from(v9) + 0.5;
    let fields = [first, 0, 0, v4 as i32, 0, 0];
    let call = Sub4c1030Call {
        head_word,
        argument_one: 1,
        first_two_null: true,
        table_tag: SUB_4C1030_TABLE_TAG,
        fields,
        last_two_null: true,
    };
    let returned = submit(&call);
    Sub4c1030Outcome {
        fields,
        v9,
        returned,
    }
}

// ---------------------------------------------------------------------------
// 0x004943E0 - scrollable panel rectangle and row shift
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub4943e0State {
    pub flags8: u8,
    pub mode: u16,
    pub x: u16,
    pub y: u16,
    pub w: u16,
    pub h: u16,
    pub field100: u16,
    pub field102: u16,
    pub field104: u16,
    pub field106: u16,
    pub field110: u16,
    pub field112: u16,
    pub field114: u16,
    pub field116: u16,
    pub list_ptr_nonzero: bool,
    pub rect38: u16,
    pub rect40: u16,
    pub rect42: u16,
    pub rect44: u16,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub4943e0Row {
    pub present: bool,
    pub x: i16,
    pub y: i16,
}

/// `sub_4943E0`: bit 0 of flags8 returns without side effects.  Mode 1 shifts
/// `field112` and `field110`; other modes compute `field112 = x - field106 +
/// 207`.  With `field104 == 0` or a non-null list pointer, mode 0/1 writes
/// (0,0,640,480) and mode 2 copies (x,y,field100,field102); otherwise the
/// computed fields become the rectangle.  After calling `sub_491A00` it
/// walks present rows from `start_row`, adding the object's x/y to each
/// row's coordinates.  Always returns 0.
pub fn sub_4943e0_upgrade(
    state: &mut Sub4943e0State,
    start_row: u16,
    rows: &mut [Sub4943e0Row],
    mut activate: impl FnMut(&mut Sub4943e0State),
) -> i32 {
    if state.flags8 & 1 != 0 {
        return 0;
    }
    if state.mode == 1 {
        state.field112 = state
            .x
            .wrapping_add(state.field100)
            .wrapping_sub(state.field114);
        state.field110 = state.y.wrapping_sub(state.field116);
    } else {
        state.field112 = state.x.wrapping_sub(state.field106).wrapping_add(207);
    }
    if state.field104 == 0 || state.list_ptr_nonzero {
        match state.mode {
            0 | 1 => {
                state.rect40 = 0;
                state.rect38 = 0;
                state.rect42 = 640;
                state.rect44 = 480;
            }
            2 => {
                state.rect40 = state.x;
                state.rect38 = state.y;
                state.rect42 = state.field100;
                state.rect44 = state.field102;
            }
            _ => {}
        }
    } else {
        state.rect40 = state.field112;
        state.rect38 = state.field110;
        state.rect42 = state.field114;
        state.rect44 = state.field116;
    }
    activate(state);
    let mut i = start_row as usize;
    while let Some(row) = rows.get_mut(i) {
        if !row.present {
            break;
        }
        row.x = row.x.wrapping_add(state.x as i16);
        row.y = row.y.wrapping_add(state.y as i16);
        i += 1;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x00454CD0 - three-vertex mask/tint blend
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub454cd0Object {
    pub flags20: u8,
    pub sign_byte15: u8,
    pub value_bits: u32,
    pub alpha_bits: u32,
}

pub const SUB_454CD0_SCALE: f32 = f32::from_bits(0x3F4C_CCCD);
pub const SUB_454CD0_BIAS: f32 = f32::from_bits(0x3E4C_CCCD);

/// `sub_454CD0`: the low result byte is `b & a`, the high byte is
/// `b & a & c`.  A non-zero high byte returns that two-byte value directly.
/// With any non-zero flag byte and a zero high byte the original tail-calls
/// `sub_456C00(a,b,c)` and returns its result.  When all three flag bytes are
/// zero, each object's alpha becomes `0.8 * (1 - value) + 0.2` when byte+15
/// has no sign bit and the float-bits at +12 are <= 1.0, else 0.8*0 + 0.2;
/// then the `dword_9E8014` render callback's result is returned.
pub fn sub_454cd0_upgrade(
    objects: &mut [Sub454cd0Object; 3],
    mut tint_fallback: impl FnMut(&mut [Sub454cd0Object; 3]) -> u16,
    mut render: impl FnMut(&mut [Sub454cd0Object; 3]) -> u16,
) -> u16 {
    let a = objects[0].flags20;
    let b = objects[1].flags20;
    let c = objects[2].flags20;
    let low = a & b;
    let high = low & c;
    if high != 0 {
        return u16::from(low) | (u16::from(high) << 8);
    }
    if (a | b | c) != 0 {
        return tint_fallback(objects);
    }
    for object in objects.iter_mut() {
        let base = if object.sign_byte15 & 0x80 == 0 && object.value_bits <= 0x3F80_0000 {
            1.0_f32 - f32::from_bits(object.value_bits)
        } else {
            0.0_f32
        };
        let scaled = SUB_454CD0_SCALE * base;
        let alpha = SUB_454CD0_BIAS + scaled;
        object.alpha_bits = alpha.to_bits();
    }
    render(objects)
}

// ---------------------------------------------------------------------------
// 0x004BC400 - slider arrow keys
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sub4bc400State {
    pub sentinel200: u16,
    pub flags8: u8,
    pub current96: f32,
    pub step100: f32,
    pub step104: f32,
    pub value112: f32,
    pub value116: f32,
}

fn slider_step(step: f32, current: f32) -> f32 {
    if current <= 0.0 || (current.to_bits() as i32) > 1_065_353_216 {
        step
    } else {
        current
    }
}

/// `sub_4BC400`: requires `word200 == 0xFFFF`, clear flags8 bit 0 and key at
/// least 0x4B00.  Left (0x4B00) subtracts and right (19712) adds.  With the
/// shift key held the step is field100 and the target is field112; otherwise
/// the step is field104 and the target is field116.  A current value in
/// (0, 1.0] replaces the configured step.  Values clamp to [0, 1], and the
/// resulting value plus the selected-field flag (1 for shift, 0 otherwise)
/// go to `sub_4BAE50`; the function returns 2.  All other keys return 0 with
/// no callback.
pub fn sub_4bc400_upgrade(
    state: &mut Sub4bc400State,
    key: u16,
    shift: bool,
    mut tail: impl FnMut(f32, u8),
) -> (i32, Option<(f32, u8)>) {
    if state.sentinel200 != 0xFFFF || state.flags8 & 1 != 0 || key < 0x4B00 {
        return (0, None);
    }
    let is_left = key == 0x4B00;
    let is_right = key == 19712;
    if !is_left && !is_right {
        return (0, None);
    }
    let (step, selector) = if shift {
        (slider_step(state.step100, state.current96), 0u8)
    } else {
        (slider_step(state.step104, state.current96), 1u8)
    };
    let mut value = if shift {
        state.value112
    } else {
        state.value116
    };
    if is_left {
        value -= step;
        if value < 0.0 {
            value = 0.0;
        }
    } else {
        value += step;
        if value > 1.0 {
            value = 1.0;
        }
    }
    if shift {
        state.value112 = value;
    } else {
        state.value116 = value;
    }
    let target = if shift {
        state.value112
    } else {
        state.value116
    };
    tail(target, selector);
    (2, Some((target, selector)))
}

// ---------------------------------------------------------------------------
// 0x00446200 / 0x00446870 - two animation blend initialisers
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sub446BlendState {
    pub tick: i32,
    pub channel: usize,
    pub weight_a: f32,
    pub weight_b: f32,
}

pub const SUB_446_BLEND_A: [f32; 4] = [1.5, 0.3, 1.45, 1.45];
pub const SUB_446_BLEND_B: [f32; 4] = [0.25, 0.125, 0.175, -1.0];
pub const SUB_446200_TICK_SCALE: f32 = 0.015625;
pub const SUB_446870_TICK_SCALE: f32 = 0.03125;

fn blend_initiator_step(reset: bool, state: &mut Sub446BlendState, scale: f32, cap: i32) {
    if reset {
        state.tick = 0;
        state.channel = (state.channel + 1) % 4;
        return;
    }
    let t = ((state.tick as f32) * scale).clamp(0.0, 1.0);
    let channel = state.channel & 3;
    let next_a = SUB_446_BLEND_A[channel] * t + (1.0 - t) * state.weight_a;
    let next_b = SUB_446_BLEND_B[channel] * t + (1.0 - t) * state.weight_b;
    state.weight_a = next_a;
    state.weight_b = next_b;
    let next_tick = state.tick.wrapping_add(1);
    state.tick = next_tick.clamp(0, cap);
}

/// `sub_446200`: when `a1 != 0`, clears the 0x6711A0 tick and advances the
/// shared channel modulo 4.  Otherwise `t = clamp(tick*1/64, 0, 1)`, both
/// weights blend the four-entry tables A/B, the tick increments, and is
/// clamped to 0..64.  The tail call `sub_446120(a1)` supplies the return.
pub fn sub_446200_upgrade(
    state: &mut Sub446BlendState,
    a1: i32,
    mut tail: impl FnMut(i32) -> i32,
) -> i32 {
    blend_initiator_step(a1 != 0, state, SUB_446200_TICK_SCALE, 64);
    tail(a1)
}

/// `sub_446870`: the 1/32-scale sibling with tick cap 128.  Tail call
/// `sub_4466B0(a1)` supplies the return value.
pub fn sub_446870_upgrade(
    state: &mut Sub446BlendState,
    a1: i32,
    mut tail: impl FnMut(i32) -> i32,
) -> i32 {
    blend_initiator_step(a1 != 0, state, SUB_446870_TICK_SCALE, 128);
    tail(a1)
}

// ---------------------------------------------------------------------------
// 0x00405790 - closest of three wrapped track samples
// ---------------------------------------------------------------------------

fn wrap_once(index: i32, count: i32) -> i32 {
    if index < 0 {
        index + count
    } else if index >= count {
        index - count
    } else {
        index
    }
}

/// `sub_405790`: with a non-null node pointer, reads the base index from the
/// high word of the first dword and the half-span from the high word of the
/// unaligned dword at +2.  The third candidate's squared x/z distance is
/// always stored at +676, regardless of which candidate wins.  The chosen
/// delta pair goes to `sub_547250` (atan2) after comparisons.  `None` means
/// the node pointer is null (no side effects).
pub fn sub_405790_upgrade(
    self_xz: (f32, f32),
    points: &[(f32, f32)],
    base: i32,
    half: i32,
    mut atan2: impl FnMut(f32, f32),
) -> Option<(i32, f32)> {
    if points.is_empty() {
        return None;
    }
    let count = points.len() as i32;
    let index0 = base;
    let index1 = wrap_once(base + half / 2, count);
    let index2 = wrap_once(base + half, count);
    let delta = |index: i32| {
        let point = points[index as usize];
        (point.0 - self_xz.0, point.1 - self_xz.1)
    };
    let (dx0, dz0) = delta(index0);
    let (dx1, dz1) = delta(index1);
    let (dx2, dz2) = delta(index2);
    let d0 = dx0 * dx0 + dz0 * dz0;
    let d1 = dx1 * dx1 + dz1 * dz1;
    let d2 = dx2 * dx2 + dz2 * dz2;
    let mut best = d0;
    let mut chosen = 0;
    if d1 < best {
        best = d1;
        chosen = 1;
    }
    if d2 < best {
        best = d2;
        chosen = 2;
    }
    let (dx, dz) = match chosen {
        0 => (dx0, dz0),
        1 => (dx1, dz1),
        _ => (dx2, dz2),
    };
    atan2(dx, dz);
    Some((chosen, d2))
}

// ---------------------------------------------------------------------------
// 0x00417DC0 - position stepping toward a target
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub417dc0State {
    pub pos: [f32; 3],
    pub target: [f32; 3],
    pub flags1918: u16,
    pub zeros20_24_28: [u32; 3],
    pub zero2036: u32,
    pub motion1107: u8,
    pub mode1105: u8,
    pub scale1296: u32,
    pub scale1300: u32,
    pub matrix52: [f32; 9],
}

impl Default for Sub417dc0State {
    fn default() -> Self {
        Self {
            pos: [0.0; 3],
            target: [0.0; 3],
            flags1918: 0,
            zeros20_24_28: [0; 3],
            zero2036: 0,
            motion1107: 0,
            mode1105: 0,
            scale1296: 0,
            scale1300: 0,
            matrix52: [0.0; 9],
        }
    }
}

/// `sub_417DC0`: clears +20/+24/+28/+2036, derives motion `(flags >> 7) &
/// 0xF`, mode `flags & 0x10 ? 0xFF : 0`, and the two 8.0 scale words from
/// flags bits 0x20/0x40.  Each position axis moves toward its target by at
/// most 0.25.  The tail `sub_5073F0(0.079999998, matrix52)` supplies the
/// return value.
pub fn sub_417dc0_upgrade(
    state: &mut Sub417dc0State,
    mut tail: impl FnMut(f32, &mut [f32; 9]) -> i32,
) -> i32 {
    state.zeros20_24_28 = [0; 3];
    state.zero2036 = 0;
    state.motion1107 = ((state.flags1918 >> 3) as u8) >> 4;
    state.mode1105 = if state.flags1918 & 0x10 != 0 { 0xFF } else { 0 };
    state.scale1296 = if state.flags1918 & 0x20 != 0 {
        0x4100_0000
    } else {
        0
    };
    state.scale1300 = if state.flags1918 & 0x40 != 0 {
        0x4100_0000
    } else {
        0
    };
    for axis in 0..3 {
        let delta = state.target[axis] - state.pos[axis];
        let step = if delta <= 0.0 {
            if delta <= -0.25 {
                -0.25
            } else {
                delta
            }
        } else if (delta.to_bits() as i32) <= 0x3E80_0000 {
            delta
        } else {
            0.25
        };
        state.pos[axis] += step;
    }
    tail(0.079999998, &mut state.matrix52)
}

// ---------------------------------------------------------------------------
// 0x004A8160 - fixed-width in-place text editor
// ---------------------------------------------------------------------------

fn editor_delete_at(buf: &mut [u8], cursor: i32) {
    let len = buf.len();
    let mut i = cursor as usize;
    while i + 1 < len {
        buf[i] = buf[i + 1];
        i += 1;
    }
    buf[len - 2] = b' ';
}

fn editor_insert(buf: &mut [u8], cursor: &mut i32, ch: u8) {
    let len = buf.len() as i32;
    let index = *cursor as usize;
    if index < buf.len() {
        buf[index] = ch;
    }
    *cursor += 1;
    if *cursor > len - 2 {
        *cursor = len - 2;
    }
}

/// `sub_4A8160`: clamps the cursor to 0..=len-2, converts NUL bytes before
/// the last byte to spaces and terminates the last byte.  A '.' is rejected
/// if `dot_forbidden` or the buffer already contains one.  Digits and '.'
/// insert at the cursor and advance; '-' writes only at cursor 0 but always
/// returns 2; Left/Right clamp; Backspace decrements then deletes; Delete
/// (0x5300) deletes at the cursor.  The trimmed copy-out (leading spaces
/// skipped, NUL-terminated, trailing spaces stripped) is written to `out`.
/// Successful edits return 2, otherwise 0.
pub fn sub_4a8160_upgrade(
    buf: &mut [u8],
    cursor: &mut i32,
    key: u16,
    dot_forbidden: bool,
    out: &mut Vec<u8>,
) -> i32 {
    out.clear();
    let len = buf.len() as i32;
    if len < 2 {
        return 0;
    }
    if *cursor < 0 {
        *cursor = 0;
    }
    if *cursor >= len {
        *cursor = len - 2;
    }
    for byte in buf.iter_mut().take(len as usize - 1) {
        if *byte == 0 {
            *byte = b' ';
        }
    }
    buf[len as usize - 1] = 0;
    let has_dot = buf[..len as usize].contains(&b'.');
    let mut code = 0i32;
    if !(key == u16::from(b'.') && (dot_forbidden || has_dot)) {
        match key {
            0x30..=0x39 => {
                editor_insert(buf, cursor, key as u8);
                code = 2;
            }
            0x2E => {
                editor_insert(buf, cursor, b'.');
                code = 2;
            }
            0x2D => {
                if *cursor == 0 {
                    buf[0] = b'-';
                    *cursor += 1;
                }
                code = 2;
            }
            8 => {
                if *cursor >= 1 {
                    *cursor -= 1;
                    editor_delete_at(buf, *cursor);
                    code = 2;
                }
            }
            0x4B00 => {
                if *cursor > 0 {
                    *cursor -= 1;
                }
                code = 2;
            }
            0x4D00 => {
                if len - 2 > *cursor {
                    *cursor += 1;
                }
                code = 2;
            }
            0x5300 => {
                editor_delete_at(buf, *cursor);
                code = 2;
            }
            _ => {}
        }
    }
    let mut i = 0usize;
    while i < buf.len() && buf[i] == b' ' {
        i += 1;
    }
    while i < buf.len() && buf[i] != 0 {
        out.push(buf[i]);
        i += 1;
    }
    while out.last() == Some(&b' ') {
        out.pop();
    }
    code
}

// ---------------------------------------------------------------------------
// 0x0042DDD0 - voice intensity and signed extent dispatch
// ---------------------------------------------------------------------------

/// `sub_42DDD0`: without the 0x5AEBF4 enable returns `result` untouched.
/// Threshold is 10000 in dual mode, otherwise 5625.  The intensity is
/// `min(127, 127*(T-a5)/T)` with 0 when `a5 >= T`; extent is the arithmetic
/// `(a3*a4) >> 16`.  A non-zero intensity or `result == -1` tail-calls
/// `sub_42CE90(result,a2,intensity,extent,a6)`.  The zero-intensity path
/// calls `sub_42CDF0(result)` only when `dword_5CF1F4[2*result] != -1`,
/// otherwise returns `result`.
pub fn sub_42ddd0_upgrade(
    result: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    enabled: bool,
    dual_mode: bool,
    table_entry: i32,
    mut emit: impl FnMut(i32, i32, i32, i32, i32) -> i32,
    mut release: impl FnMut(i32) -> i32,
) -> i32 {
    if !enabled {
        return result;
    }
    let threshold = if dual_mode { 10000 } else { 5625 };
    let intensity = if threshold <= a5 {
        0
    } else {
        let value = 127 * (threshold - a5);
        (value / threshold).min(127)
    };
    let extent = a3.wrapping_mul(a4) >> 16;
    if intensity != 0 || result == -1 {
        return emit(result, a2, intensity, extent, a6);
    }
    if table_entry != -1 {
        return release(result);
    }
    result
}

// ---------------------------------------------------------------------------
// 0x0042DBC0 - throttle/brake Q16 reduction dispatch
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub42dbc0Action {
    Bypass,
    Emit,
    Release,
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub42dbc0Outcome {
    pub dword_5cefd8: i32,
    pub v20: i32,
    pub v16: i32,
    pub q16_product: i32,
    pub action: Sub42dbc0Action,
    pub returned: i32,
}

/// `sub_42DBC0`: disabled passes the input through.  With `a2 == 1` the
/// 10000/5625 range is first divided by 16, otherwise intensity is
/// `127*(range-a5)/range` scaled by `(a4+40) >> 7` and clamped to 0..127.
/// `dword_5CEFD8` becomes `|a7| >> 16`, capped at 40; `a2 == 1` multiplies
/// the intensity by that word and divides by 40.  Final intensity is capped
/// at 127, and the Q16 product is `(a3*a4) >> 16`.  Non-zero or
/// `result == -1` calls `sub_42CE90`; zero with table entry != -1 calls
/// `sub_42CDF0`; otherwise returns the input unchanged.
pub fn sub_42dbc0_upgrade(
    result: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    a7: i32,
    enabled: bool,
    dual_mode: bool,
    table_entry: i32,
    dword_5cefd8: &mut i32,
    mut emit: impl FnMut(i32, i32, i32, i32, i32) -> i32,
    mut release: impl FnMut(i32) -> i32,
) -> Sub42dbc0Outcome {
    if !enabled {
        return Sub42dbc0Outcome {
            dword_5cefd8: *dword_5cefd8,
            v20: 0,
            v16: 0,
            q16_product: 0,
            action: Sub42dbc0Action::Bypass,
            returned: result,
        };
    }
    let range = if dual_mode { 10000 } else { 5625 };
    let v12 = if a7 > 0 { a7 } else { -a7 };
    let mut v20;
    if a2 != 1 {
        let v21 = if range <= a5 {
            0
        } else {
            127 * (range - a5) / range
        };
        let v22 = v21.wrapping_mul(a4.wrapping_add(40)) >> 7;
        let mut v11 = if v22 <= 127 { v22 } else { 127 };
        if v11 < 0 {
            v11 = 0;
        }
        v20 = v11;
    } else if (range >> 4) > a5 {
        let v9 = 127 * ((range >> 4) - a5);
        v20 = v9 / (range >> 4);
    } else {
        v20 = 0;
    }
    *dword_5cefd8 = v12 >> 16;
    if *dword_5cefd8 > 40 {
        *dword_5cefd8 = 40;
    }
    if a2 == 1 {
        v20 = (*dword_5cefd8).wrapping_mul(v20) / 40;
    }
    let mut v16 = v20;
    if v16 > 127 {
        v16 = 127;
    }
    let q16_product = a3.wrapping_mul(a4) >> 16;
    let mut action = Sub42dbc0Action::Emit;
    let returned;
    if v16 != 0 || result == -1 {
        returned = emit(result, a2, v16, q16_product, a6);
    } else if table_entry != -1 {
        action = Sub42dbc0Action::Release;
        returned = release(result);
    } else {
        action = Sub42dbc0Action::None;
        returned = result;
    }
    Sub42dbc0Outcome {
        dword_5cefd8: *dword_5cefd8,
        v20,
        v16,
        q16_product,
        action,
        returned,
    }
}

// ---------------------------------------------------------------------------
// 0x0043B700 / 0x0043B820 - radial push resolution in two directions
// ---------------------------------------------------------------------------

/// `sub_43B700`: `offset = row.forward[36..44] * field212`.  Adjusts
/// `pos + offset`, passes that adjusted point and `pos - offset` (as three
/// scalar components) to `sub_43B500`, writes `adjusted - offset` back to the
/// caller's point, adjusts it once more and returns that final point.
pub fn sub_43b700_upgrade(
    pos: [f32; 3],
    forward_row: [f32; 3],
    scale: f32,
    mut adjust: impl FnMut([f32; 3]) -> [f32; 3],
    mut resolve: impl FnMut([f32; 3], [f32; 3]),
) -> [f32; 3] {
    let offset = [
        forward_row[0] * scale,
        forward_row[1] * scale,
        forward_row[2] * scale,
    ];
    let plus = [pos[0] + offset[0], pos[1] + offset[1], pos[2] + offset[2]];
    let minus = [pos[0] - offset[0], pos[1] - offset[1], pos[2] - offset[2]];
    let adjusted_plus = adjust(plus);
    resolve(adjusted_plus, minus);
    let out = [
        adjusted_plus[0] - offset[0],
        adjusted_plus[1] - offset[1],
        adjusted_plus[2] - offset[2],
    ];
    adjust(out)
}

/// `sub_43B820`: the mirrored order adjusts `pos - offset`, resolves that
/// adjusted point with `pos + offset`, writes `adjusted + offset`, and
/// adjusts the final point.
pub fn sub_43b820_upgrade(
    pos: [f32; 3],
    forward_row: [f32; 3],
    scale: f32,
    mut adjust: impl FnMut([f32; 3]) -> [f32; 3],
    mut resolve: impl FnMut([f32; 3], [f32; 3]),
) -> [f32; 3] {
    let offset = [
        forward_row[0] * scale,
        forward_row[1] * scale,
        forward_row[2] * scale,
    ];
    let plus = [pos[0] + offset[0], pos[1] + offset[1], pos[2] + offset[2]];
    let minus = [pos[0] - offset[0], pos[1] - offset[1], pos[2] - offset[2]];
    let adjusted_minus = adjust(minus);
    resolve(adjusted_minus, plus);
    let out = [
        adjusted_minus[0] + offset[0],
        adjusted_minus[1] + offset[1],
        adjusted_minus[2] + offset[2],
    ];
    adjust(out)
}

// ---------------------------------------------------------------------------
// 0x004464C0 - 24-slot two-colour ring fed by two blended colours
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub4464c0State {
    pub initialized_6711c0: u32,
    pub mode_7c4bf4: u32,
    pub colors_5b0500: [u32; 2],
    pub cycle_6711b4: u32,
    pub ring_index_6711b8: u32,
    pub selector_6711bc: u32,
    pub ring_675ff4: [u32; 24],
}

impl Default for Sub4464c0State {
    fn default() -> Self {
        Self {
            initialized_6711c0: 0,
            mode_7c4bf4: 0,
            colors_5b0500: [0; 2],
            cycle_6711b4: 0,
            ring_index_6711b8: 0,
            selector_6711bc: 0,
            ring_675ff4: [0; 24],
        }
    }
}

/// Exact `sub_4E9740` per-channel blend used by the colour ring.  `weight` is
/// Q16 (0 means `current` has no weight, 0x10000 means full `current`).
pub fn sub_4e9740_blend(current: u32, other: u32, weight: u32) -> u32 {
    let channel = |shift: u32| {
        let a = (current >> shift) & 0xFF;
        let b = (other >> shift) & 0xFF;
        ((a * weight + (0x10000 - weight) * b) >> 16) & 0xFF
    };
    channel(0) | (channel(8) << 8) | (channel(16) << 16) | (channel(24) << 24)
}

/// `sub_4464C0`: the full x86 argument recovery is in the IDA stream
/// `0x004464C0..0x004466AA`.  The first `sub_4E9740` call uses EAX =
/// `colors[selector]`, EDX = `colors[1-selector]` and EBX =
/// `((ring_index + 24*cycle) << 16) / 192` (overridden to 0x10000 in cycle
/// 7).  The second call uses the same colour pair and EBX =
/// `(weight + 0x10000) >> 1`.  Results/marker are written at ring indices
/// `i`, `i+1`, `i+2` modulo 24; a wrap advances the cycle modulo 8 and
/// toggles the selector every eighth cycle.  Non-zero `a1` resets the three
/// indices and re-seeds the current colour, returning 1; the blend path
/// returns the OR of cycle, ring index and selector.
pub fn sub_4464c0_upgrade(state: &mut Sub4464c0State, a1: u32) -> i32 {
    let seed = if state.mode_7c4bf4 == 3 {
        0xFFFF_0000u32
    } else {
        0xFF9F_9FFFu32
    };
    if state.initialized_6711c0 & 1 == 0 {
        state.initialized_6711c0 |= 1;
        state.colors_5b0500[0] = seed;
    }
    if a1 != 0 {
        state.colors_5b0500[0] = seed;
        state.cycle_6711b4 = 0;
        state.ring_index_6711b8 = 0;
        state.selector_6711bc = 0;
        return 1;
    }
    let selector = state.selector_6711bc as usize & 1;
    let other = 1 - selector;
    let mut weight = (state
        .ring_index_6711b8
        .wrapping_add(24u32.wrapping_mul(state.cycle_6711b4))
        .wrapping_shl(16))
        / 192;
    if state.cycle_6711b4 == 7 {
        weight = 0x10000;
    }
    let current_color = state.colors_5b0500[selector];
    let other_color = state.colors_5b0500[other];
    let first = sub_4e9740_blend(current_color, other_color, weight);
    let ring_index = state.ring_index_6711b8 as usize;
    state.ring_675ff4[ring_index % 24] = first;
    let second = sub_4e9740_blend(current_color, other_color, (weight + 0x10000) >> 1);
    let next = (state.ring_index_6711b8 + 1) % 24;
    state.ring_675ff4[next as usize] = second;
    state.ring_675ff4[((ring_index + 2) % 24) as usize] = current_color;
    state.ring_index_6711b8 = next;
    if next == 0 {
        if (state.cycle_6711b4 + 1) % 8 == 0 {
            state.selector_6711bc = u32::from(state.selector_6711bc == 0);
        }
        state.cycle_6711b4 = (state.cycle_6711b4 + 1) % 8;
    }
    (state.cycle_6711b4 | state.ring_index_6711b8 | state.selector_6711bc) as i32
}

// ---------------------------------------------------------------------------
// 0x004A7E10 - text offset selection and draw callback order
// ---------------------------------------------------------------------------

/// `sub_4A7E10`: stores `a2` in `dword_7414CC`, always draws the base x
/// `(*(int*)(object+10) >> 16)`, then either two indexed offsets from the
/// left/right word tables or, when the probe returned -1 and fallback
/// succeeds, the two fixed fallback offsets.  The draw callback receives the
/// context token (`a3`) and each x in original call order.  Returns 0.
pub fn sub_4a7e10_upgrade(
    base: i16,
    index: i32,
    fallback_ok: bool,
    left_table: &[i16],
    right_table: &[i16],
    fallback_offsets: [i16; 2],
    a2: u32,
    context_token: u32,
    dword_7414cc: &mut u32,
    mut draw: impl FnMut(u32, i32),
) -> i32 {
    *dword_7414cc = a2;
    let base_x = i32::from(base);
    draw(context_token, base_x);
    if index != -1 {
        let idx = index as usize;
        let left = left_table.get(idx).copied().unwrap_or(0);
        let right = right_table.get(idx).copied().unwrap_or(0);
        draw(context_token, base_x + i32::from(left));
        draw(context_token, base_x + i32::from(right));
    } else if fallback_ok {
        draw(context_token, base_x + i32::from(fallback_offsets[0]));
        draw(context_token, base_x + i32::from(fallback_offsets[1]));
    }
    0
}

// ---------------------------------------------------------------------------
// 0x00448E60 - resume/advance gate and speed effect
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct Sub448e60State {
    pub field680: i32,
    pub field2348: i32,
    pub field128: f32,
    pub field88: f32,
    pub field96: f32,
    pub field472: i32,
    pub word420: u16,
    pub field220: f32,
    pub field248: i32,
    pub field12: f32,
    pub field20: i32,
    pub field24: i32,
    pub field28: i32,
    pub field460: i32,
    pub field464: i32,
}

impl Default for Sub448e60State {
    fn default() -> Self {
        Self {
            field680: 0,
            field2348: 0,
            field128: 0.0,
            field88: 0.0,
            field96: 0.0,
            field472: 1,
            word420: 0,
            field220: 0.0,
            field248: 0,
            field12: 0.0,
            field20: 0,
            field24: 0,
            field28: 0,
            field460: 0,
            field464: 0,
        }
    }
}

/// `sub_448E60`: increments field680 and clears field2348 on every path.
/// The gate fires when any signed bit comparison says `field128 <= 0.75`,
/// `field88 >= 1.0`, `field96 >= 1.0`, `field220 >= 0.6`, or field472 is
/// 14/0, or word420 > 5.  Firing calls `sub_448C20` with the current
/// field248, optionally halves `dword_67612C` through `sub_439AB0`'s bool,
/// adds that base speed to field12, clears fields 20/24/28, calls
/// `sub_448680`, and writes 64 to fields 460/464.  Returns the object.
pub fn sub_448e60_upgrade<'a>(
    state: &'a mut Sub448e60State,
    base_speed: f32,
    mut trigger: impl FnMut(&mut Sub448e60State),
    mut advance: impl FnMut(&mut Sub448e60State) -> bool,
    mut finish: impl FnMut(&mut Sub448e60State),
) -> &'a mut Sub448e60State {
    state.field680 = state.field680.wrapping_add(1);
    state.field2348 = 0;
    let fire = (state.field128.to_bits() as i32) <= 1_061_158_912
        || (state.field88.to_bits() as i32) >= 1_065_353_216
        || (state.field96.to_bits() as i32) >= 1_065_353_216
        || state.field472 == 14
        || state.field472 == 0
        || state.word420 > 5
        || (state.field220.to_bits() as i32) >= 1_058_642_330;
    if fire {
        trigger(state);
        let mut speed = base_speed;
        if advance(state) {
            speed *= 0.5_f32;
        }
        state.field12 += speed;
        state.field20 = 0;
        state.field24 = 0;
        state.field28 = 0;
        finish(state);
        state.field460 = 64;
        state.field464 = 64;
    }
    state
}

// ---------------------------------------------------------------------------
// 0x00491CB0 - walk the menu-row table, timestamp it and run callbacks
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub491cb0Row {
    pub present: u32,
    pub flags: u8,
    pub timestamp: u32,
    pub has_callback: bool,
    pub word16: u16,
    pub word17: u16,
    pub name: String,
}

/// `sub_491CB0`: starting at the object's row cursor (`start`), each present
/// row clears flag bit 0 and gets timestamp `(tick << 6) / 1000` computed in
/// 32-bit unsigned arithmetic.  When its callback pointer is non-null the
/// callback is invoked with the two function arguments; then word16 with
/// `dword_729288 == 0`, or word17 with it non-zero, sets flags |= 0x81.
/// In network mode (`dword_7C4BEC > 1`), clear `word_82650C`, and a
/// `sub_47ED80(name, "Hostonly")` match sets flag bit 0.  The first absent
/// row terminates the loop and the function returns `35 * index`.
pub fn sub_491cb0_upgrade(
    rows: &mut [Sub491cb0Row],
    start: u16,
    a1_tag: i32,
    a2: i32,
    tick: u32,
    focus_729288: bool,
    mode_7c4bec: i32,
    word_82650c: u16,
    mut on_callback: impl FnMut(usize, i32, i32),
    mut hostonly_match: impl FnMut(usize, &str) -> bool,
) -> i32 {
    let mut i = start as i32;
    loop {
        let row = match rows.get_mut(i as usize) {
            Some(row) if row.present != 0 => row,
            _ => return i.wrapping_mul(35),
        };
        row.flags &= !1;
        row.timestamp = tick.wrapping_shl(6) / 1000;
        if row.has_callback {
            on_callback(i as usize, a1_tag, a2);
            if row.word16 != 0 && !focus_729288 {
                row.flags |= 0x81;
            }
            if row.word17 != 0 && focus_729288 {
                row.flags |= 0x81;
            }
            if mode_7c4bec > 1
                && word_82650c == 0
                && !row.name.is_empty()
                && hostonly_match(i as usize, &row.name)
            {
                row.flags |= 1;
            }
        }
        i += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retail_align_upgrade24_sub_446960_ring_and_callback_sentinel() {
        let entries = [
            Sub446960Entry {
                add: 2,
                has_callback: true,
            },
            Sub446960Entry {
                add: 5,
                has_callback: true,
            },
            Sub446960Entry {
                add: 0,
                has_callback: true,
            },
        ];
        let mut index = 0usize;
        let mut last = 10i32;
        let mut seen = Vec::new();
        let result = sub_446960_upgrade(&entries, &mut index, &mut last, 20, |i| {
            seen.push(i);
            if i == 0 {
                0
            } else {
                7
            }
        });
        assert_eq!(result, 7);
        assert_eq!(seen, vec![0, 1]);
        assert_eq!(index, 1);
        assert_eq!(last, 20);

        let result = sub_446960_upgrade(&entries, &mut index, &mut last, 26, |i| {
            assert_eq!(i, 1);
            3
        });
        assert_eq!(result, 3);
        assert_eq!(index, 1);

        let mut index = 2usize;
        let mut last = 5i32;
        let mut calls = 0;
        assert_eq!(
            sub_446960_upgrade(&entries, &mut index, &mut last, 5, |_| {
                calls += 1;
                99
            }),
            5
        );
        assert_eq!(calls, 0);
        assert_eq!(index, 2);

        // A zero-valued next callback slot forces the wrap to slot 0 even
        // though the array has more entries.
        let ring = [
            Sub446960Entry {
                add: 1,
                has_callback: true,
            },
            Sub446960Entry {
                add: 1,
                has_callback: false,
            },
            Sub446960Entry {
                add: 1,
                has_callback: true,
            },
        ];
        let mut index = 0usize;
        let mut last = 0i32;
        let mut seen = Vec::new();
        let mut first_call = true;
        let result = sub_446960_upgrade(&ring, &mut index, &mut last, 10, |i| {
            seen.push(i);
            if first_call {
                first_call = false;
                0
            } else {
                9
            }
        });
        assert_eq!(seen, vec![0, 0]);
        assert_eq!(result, 9);
        assert_eq!(index, 0);
    }

    #[test]
    fn retail_align_upgrade24_sub_4774a0_first_gate_and_running_truncation() {
        let values = [1.2f32; 8];
        assert_eq!(sub_4774a0_upgrade(&values, 0, -1), 8);
        assert_eq!(sub_4774a0_upgrade(&values, 1, -1), 7);
        assert_eq!(sub_4774a0_upgrade(&values, 0, 0), 7);
        assert_eq!(sub_4774a0_upgrade(&values, 1, 0), 7);

        let values = [-1.9f32, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        // -1.9 truncates to -1, then +1 restores 0: the running conversion
        // order differs from summing in double and converting at the end.
        assert_eq!(sub_4774a0_upgrade(&values, 0, -1), 0);
        assert_eq!(sub_4774a0_upgrade(&values, 1, -1), 1);
    }

    #[test]
    fn retail_align_upgrade24_sub_40c0a0_selection_lap_wrap_and_tail() {
        let racers = [
            Sub40c0a0Racer {
                field676: 10,
                flag504: 1,
                state684: 3,
                field248: 4,
            },
            Sub40c0a0Racer {
                field676: 20,
                flag504: 1,
                state684: 4,
                field248: 5,
            },
            Sub40c0a0Racer {
                field676: 30,
                flag504: 1,
                state684: 2,
                field248: 0,
            },
            Sub40c0a0Racer {
                field676: 30,
                flag504: 0,
                state684: 3,
                field248: 7,
            },
            Sub40c0a0Racer {
                field676: 10000,
                flag504: 0,
                state684: 0,
                field248: 8,
            },
        ];
        let mut node = 99i32;
        let mut tail = None;
        let result = sub_40c0a0_upgrade(&racers, &mut node, 3, 100, 741, 0x55, |a2, code| {
            tail = Some((a2, code));
            321
        });
        assert_eq!(result, 321);
        assert_eq!(tail, Some((0x55, 6)));
        // Racer 2 wins (state 2 is not blocked), its field248=0 wraps to 2.
        assert_eq!(node, 2);

        let mut node = 44i32;
        let _ = sub_40c0a0_upgrade(&racers, &mut node, 3, 100, 741, 0, |_, _| 1);
        assert_eq!(node, 2);

        let mut node = 44i32;
        let _ = sub_40c0a0_upgrade(&racers, &mut node, 3, 100, 740, 0, |_, _| 1);
        assert_eq!(node, 44);

        let mut node = 44i32;
        let _ = sub_40c0a0_upgrade(&racers[..2], &mut node, 3, 100, 900, 0, |_, _| 1);
        assert_eq!(node, 44);
        let only_too_large = [Sub40c0a0Racer {
            field676: 10000,
            ..Default::default()
        }];
        let _ = sub_40c0a0_upgrade(&only_too_large, &mut node, 3, 100, 900, 0, |_, _| 1);
        assert_eq!(node, 44);
    }

    #[test]
    fn retail_align_upgrade24_sub_46e210_fanout_and_payload() {
        let mut devices = vec![Sub46e210Device::default(); 16];
        devices[5] = Sub46e210Device {
            present: true,
            flag8: true,
        };
        devices[9] = Sub46e210Device {
            present: true,
            flag8: true,
        };
        devices[2] = Sub46e210Device {
            present: true,
            flag8: false,
        };
        let mut calls = Vec::new();
        let result = sub_46e210_upgrade(5, 1, &devices, |slot, method, payload| {
            calls.push((slot, method, payload));
            500
        });
        assert_eq!(result, 500);
        assert_eq!(calls, vec![(5, 9, [20, 16, 0, 0, 1])]);

        let result = sub_46e210_upgrade(2, 0, &devices, |_, _, _| panic!("flag8 clear"));
        assert_eq!(result, 34);
        assert_eq!(
            sub_46e210_upgrade(7, 0, &devices, |_, _, _| panic!("absent")),
            7
        );
        assert_eq!(
            sub_46e210_upgrade(20, 0, &devices, |_, _, _| panic!("out of range")),
            20
        );

        let mut seen = Vec::new();
        let _ = sub_46e210_upgrade(16, 1, &devices, |slot, method, payload| {
            seen.push((slot, method, payload));
            100 + slot as i32
        });
        assert_eq!(seen.len(), 2);
        assert_eq!(seen[0], (5, 9, [20, 16, 0, 0, 1]));
        assert_eq!(seen[1], (9, 9, [20, 16, 0, 0, 1]));

        let mut seen = Vec::new();
        let _ = sub_46e210_upgrade(19, 0, &devices, |slot, method, payload| {
            seen.push((slot, method, payload));
            0
        });
        assert_eq!(seen.len(), 2);
        assert_eq!(seen[0].2, [20, 16, 0, 0, 0]);
    }

    #[test]
    fn retail_align_upgrade24_sub_4a9890_and_4a9e90_truncate_vs_double() {
        let mut measured = Vec::new();
        let layout = sub_4a9890_upgrade(7, 9, Some(b"LBLX"), Some(2.9), false, b"", |text| {
            measured.push(text.to_vec());
            text.len() as i32
        });
        assert_eq!(
            (layout.x, layout.y, layout.width, layout.height),
            (7, 9, 20, 12)
        );
        assert_eq!(measured, vec![b"LBLX".to_vec(), b"2.000000".to_vec()]);
        assert_eq!(layout.text.as_deref(), Some("2.000000"));

        let layout = sub_4a9890_upgrade(0, 0, None, Some(-2.9), true, b"12.5", |text| {
            text.len() as i32
        });
        assert_eq!(layout.height, 4);
        assert_eq!(layout.text.as_deref(), Some("12.5"));
        assert_eq!(
            sub_4a9890_upgrade(0, 0, None, Some(1.0), true, b"", |_| 8).height,
            8
        );
        assert_eq!(
            sub_4a9890_upgrade(0, 0, None, None, false, b"", |_| panic!("no value")).text,
            None
        );

        let mut measured = Vec::new();
        let layout = sub_4a9e90_upgrade(1, 2, Some(b"LBLX"), Some(2.9), false, b"", |text| {
            measured.push(text.to_vec());
            text.len() as i32
        });
        assert_eq!(
            (layout.x, layout.y, layout.width, layout.height),
            (1, 2, 20, 12)
        );
        assert_eq!(measured, vec![b"LBLX".to_vec(), b"2.900000".to_vec()]);
        assert_eq!(layout.text.as_deref(), Some("2.900000"));
        let layout = sub_4a9e90_upgrade(0, 0, Some(b"AB"), Some(2.9), true, b"12.5", |t| {
            t.len() as i32
        });
        assert_eq!(layout.height, 6);
        assert_eq!(layout.text.as_deref(), Some("12.5"));
        assert_eq!(
            sub_4a9e90_upgrade(0, 0, None, None, false, b"", |_| 0).text,
            None
        );
    }

    #[test]
    fn retail_align_upgrade24_sub_4062d0_radius_reset_and_flags() {
        let mut vehicles = [
            Sub4062d0Vehicle {
                flag1692: 0xF7,
                is_player_target: false,
                team_enabled: true,
                has_1524: false,
                distance: 190.0,
            },
            Sub4062d0Vehicle {
                flag1692: 0x07,
                is_player_target: false,
                team_enabled: true,
                has_1524: true,
                distance: 180.0,
            },
            Sub4062d0Vehicle {
                flag1692: 0x01,
                is_player_target: false,
                team_enabled: true,
                has_1524: false,
                distance: 189.0,
            },
        ];
        let radius = sub_4062d0_upgrade(&mut vehicles, true, true, 0.0);
        assert_eq!(radius, 190.0);
        assert_eq!(vehicles[0].flag1692, 0xF5);
        assert_eq!(vehicles[1].flag1692, 0x07);
        assert_eq!(vehicles[2].flag1692, 0x03);

        assert_eq!(
            sub_4062d0_upgrade(&mut [], false, false, 0.0).to_bits(),
            0x433E_0000
        );
        let cfc = sub_4062d0_upgrade(&mut [], true, false, 0.0);
        let cf8 = sub_4062d0_upgrade(&mut [], false, true, 0.0);
        let both = sub_4062d0_upgrade(&mut [], true, true, 0.0);
        assert_eq!(cfc.to_bits(), 0x4305_0000);
        assert_eq!(cf8.to_bits(), 0x42BE_0000);
        assert_eq!(both.to_bits(), 0x4285_0000);

        let mut vehicles = [
            Sub4062d0Vehicle {
                flag1692: 0xFF,
                is_player_target: true,
                team_enabled: false,
                has_1524: false,
                distance: 1000.0,
            },
            Sub4062d0Vehicle {
                flag1692: 0xFF,
                is_player_target: false,
                team_enabled: false,
                has_1524: false,
                distance: 0.0,
            },
        ];
        let _ = sub_4062d0_upgrade(&mut vehicles, false, false, 0.0);
        assert_eq!(vehicles[0].flag1692, 0xFF);
        assert_eq!(vehicles[1].flag1692, 0xFD);
    }

    #[test]
    fn retail_align_upgrade24_sub_4cd850_projection_call_and_records() {
        let mut matrix = [0.0f32; 28];
        matrix[3] = 2.0;
        matrix[20] = 1.0;
        matrix[21] = -3.0;
        matrix[22] = 4.0;
        matrix[17] = 0.25;
        let points = [[10.0f32, 20.0, 0.0], [30.0, 40.0, 5.0]];
        let mut out = [[0u32; 8]; 2];
        let mut projection = None;
        let ret = sub_4cd850_upgrade(
            &matrix,
            2,
            &points,
            0x77,
            0x1000,
            &mut out,
            0.5,
            -0.25,
            |count, a4, head, mat, first| {
                projection = Some((count, a4, head, mat[17]));
                first[0] = 0xAAAA;
                first[5] = 0x55;
                123
            },
        );
        assert_eq!(ret, 0x1000 + 32);
        assert_eq!(projection, Some((2, 0x77, [-2.0, 6.0, -8.0], 0.25)));
        assert_eq!(out[0][0], 0xAAAA);
        assert_eq!(out[0][5], 0x55);
        assert_eq!(out[0][4], 0.0f32.to_bits());
        assert_eq!(out[0][6], 10.5f32.to_bits());
        assert_eq!(out[0][7], 19.75f32.to_bits());
        assert_eq!(out[1][4], 5.0f32.to_bits());
        assert_eq!(out[1][6], 30.5f32.to_bits());
        assert_eq!(out[1][7], 39.75f32.to_bits());
        assert_eq!(out[1][0], 0);

        let mut out = [[0u32; 8]; 1];
        let ret = sub_4cd850_upgrade(
            &matrix,
            0,
            &[],
            1,
            0x2000,
            &mut out,
            0.0,
            0.0,
            |_, _, _, _, first| {
                first[3] = 9;
                0xDEAD
            },
        );
        assert_eq!(ret, 0xDEAD);
        assert_eq!(out[0][3], 9);
    }

    #[test]
    fn retail_align_upgrade24_sub_4c1030_packet_and_modes() {
        let mut calls = Vec::new();
        let out = sub_4c1030_upgrade(5200, 0.0, 0, 0x1234, |call| {
            calls.push(*call);
            0x55
        });
        assert_eq!(out.v9, 23);
        assert_eq!(out.fields, [1720, 0, 0, 43478, 0, 0]);
        assert_eq!(out.returned, 0x55);
        assert_eq!(calls.len(), 1);
        let call = calls[0];
        assert_eq!(call.head_word, 0x1234);
        assert_eq!(call.argument_one, 1);
        assert!(call.first_two_null && call.last_two_null);
        assert_eq!(call.table_tag, SUB_4C1030_TABLE_TAG);
        assert_eq!(call.fields, [1720, 0, 0, 43478, 0, 0]);

        let bonus = sub_4c1030_upgrade(5200, 0.5, 0, 0, |_| 0);
        assert_eq!(bonus.fields[0], 4220);
        let no_bonus = sub_4c1030_upgrade(5200, 0.5, 1, 0, |_| 0);
        assert_eq!(no_bonus.fields[0], 1720);
        let mode2 = sub_4c1030_upgrade(5200, 0.5, 2, 0, |_| 0);
        assert_eq!(mode2.fields[0], 4220);
        let capped = sub_4c1030_upgrade(5200, 2.0, 0, 0, |_| 0);
        assert_eq!(capped.fields[0], 10000);
        let small = sub_4c1030_upgrade(50, 0.0, 0, 0, |_| 0);
        assert_eq!(small.fields[0], 1710);
        let big = sub_4c1030_upgrade(10000, 0.0, 1, 0, |_| 0);
        assert_eq!(big.fields[0], 5000);
    }

    #[test]
    fn retail_align_upgrade24_sub_4943e0_modes_activate_and_rows() {
        let mut state = Sub4943e0State {
            mode: 1,
            x: 50,
            y: 60,
            field100: 400,
            field102: 30,
            field104: 1,
            field106: 0,
            field110: 111,
            field114: 30,
            field116: 40,
            ..Default::default()
        };
        let mut rows = [
            Sub4943e0Row {
                present: true,
                x: 1,
                y: 2,
            },
            Sub4943e0Row {
                present: false,
                x: 3,
                y: 4,
            },
            Sub4943e0Row {
                present: true,
                x: 5,
                y: 6,
            },
        ];
        let mut activated = Vec::new();
        let ret = sub_4943e0_upgrade(&mut state, 0, &mut rows, |state| {
            activated.push((state.field112, state.field110, state.rect42));
        });
        assert_eq!(ret, 0);
        assert_eq!(state.field112, 420);
        assert_eq!(state.field110, 20);
        assert_eq!(
            [state.rect38, state.rect40, state.rect42, state.rect44],
            [20, 420, 30, 40]
        );
        assert_eq!(activated, vec![(420, 20, 30)]);
        assert_eq!(
            rows[0],
            Sub4943e0Row {
                present: true,
                x: 51,
                y: 62
            }
        );
        assert_eq!(
            rows[1],
            Sub4943e0Row {
                present: false,
                x: 3,
                y: 4
            }
        );
        assert_eq!(
            rows[2],
            Sub4943e0Row {
                present: true,
                x: 5,
                y: 6
            }
        );

        let mut state = Sub4943e0State {
            mode: 0,
            x: 100,
            y: 200,
            field104: 0,
            ..Default::default()
        };
        let mut rows = [];
        let _ = sub_4943e0_upgrade(&mut state, 4, &mut rows, |_| {});
        assert_eq!(state.field112, 307);
        assert_eq!(
            [state.rect38, state.rect40, state.rect42, state.rect44],
            [0, 0, 640, 480]
        );

        let mut state = Sub4943e0State {
            mode: 2,
            x: 60,
            y: 50,
            w: 400,
            h: 300,
            field100: 400,
            field102: 300,
            list_ptr_nonzero: true,
            ..Default::default()
        };
        let _ = sub_4943e0_upgrade(&mut state, 0, &mut [], |_| {});
        assert_eq!(
            [state.rect38, state.rect40, state.rect42, state.rect44],
            [50, 60, 400, 300]
        );

        let mut state = Sub4943e0State {
            mode: 3,
            x: 100,
            field104: 1,
            field106: 20,
            field110: 33,
            field114: 44,
            field116: 55,
            ..Default::default()
        };
        let _ = sub_4943e0_upgrade(&mut state, 0, &mut [], |_| {});
        assert_eq!(state.field112, 287);
        assert_eq!(
            [state.rect38, state.rect40, state.rect42, state.rect44],
            [33, 287, 44, 55]
        );

        let mut state = Sub4943e0State {
            flags8: 1,
            mode: 1,
            field110: 99,
            ..Default::default()
        };
        let mut called = false;
        let _ = sub_4943e0_upgrade(&mut state, 0, &mut [], |_| called = true);
        assert!(!called);
        assert_eq!(state.field110, 99);
    }

    #[test]
    fn retail_align_upgrade24_sub_454cd0_masks_fallback_and_alpha() {
        let mut objects = [
            Sub454cd0Object {
                flags20: 0x0F,
                ..Default::default()
            },
            Sub454cd0Object {
                flags20: 0x33,
                ..Default::default()
            },
            Sub454cd0Object {
                flags20: 0x01,
                ..Default::default()
            },
        ];
        let ret = sub_454cd0_upgrade(
            &mut objects,
            |_| panic!("high byte nonzero"),
            |_| panic!("high byte nonzero"),
        );
        assert_eq!(ret, 0x0103);

        let mut objects = [
            Sub454cd0Object {
                flags20: 0x10,
                ..Default::default()
            },
            Sub454cd0Object {
                flags20: 0x20,
                ..Default::default()
            },
            Sub454cd0Object::default(),
        ];
        let ret = sub_454cd0_upgrade(
            &mut objects,
            |_| 0x4242,
            |_| panic!("tint fallback should win"),
        );
        assert_eq!(ret, 0x4242);

        let mut objects = [
            Sub454cd0Object {
                flags20: 0,
                sign_byte15: 0,
                value_bits: 0.0f32.to_bits(),
                alpha_bits: 0,
            },
            Sub454cd0Object {
                flags20: 0,
                sign_byte15: 0,
                value_bits: 0.5f32.to_bits(),
                alpha_bits: 0,
            },
            Sub454cd0Object {
                flags20: 0,
                sign_byte15: 0x80,
                value_bits: 0.25f32.to_bits(),
                alpha_bits: 0,
            },
        ];
        let ret = sub_454cd0_upgrade(&mut objects, |_| panic!("no tint"), |_| 0xBEEF);
        assert_eq!(ret, 0xBEEF);
        assert_eq!(objects[0].alpha_bits, 1.0f32.to_bits());
        assert_eq!(objects[1].alpha_bits, 0x3F19_999A);
        assert_eq!(objects[2].alpha_bits, SUB_454CD0_BIAS.to_bits());
    }

    #[test]
    fn retail_align_upgrade24_sub_4bc400_slider_steps_and_tail() {
        let mut state = Sub4bc400State {
            sentinel200: 0xFFFF,
            flags8: 0,
            current96: 0.25,
            step100: 0.1,
            step104: 0.2,
            value112: 0.5,
            value116: 0.5,
        };
        let mut tail = Vec::new();
        let ret = sub_4bc400_upgrade(&mut state, 0x4B00, true, |v, field| {
            tail.push((v, field));
        });
        assert_eq!(ret, (2, Some((0.25, 0))));
        assert_eq!(tail, vec![(0.25, 0)]);
        assert_eq!(state.value112, 0.25);
        assert_eq!(state.value116, 0.5);

        let ret = sub_4bc400_upgrade(&mut state, 19712, false, |_, _| {});
        assert_eq!(ret.1.unwrap().1, 1);
        assert_eq!(state.value116, 0.75);

        let ret = sub_4bc400_upgrade(&mut state, 0x4B00, false, |_, _| {});
        assert_eq!(ret.1.unwrap().1, 1);
        assert_eq!(state.value116, 0.5);

        state.current96 = 0.0;
        state.value116 = 0.95;
        state.step104 = 0.2;
        let ret = sub_4bc400_upgrade(&mut state, 19712, false, |_, _| {});
        assert_eq!(ret, (2, Some((1.0, 1))));
        assert_eq!(state.value116, 1.0);

        state.value112 = 0.05;
        state.step100 = 0.1;
        let ret = sub_4bc400_upgrade(&mut state, 0x4B00, true, |_, _| {});
        assert_eq!(ret, (2, Some((0.0, 0))));
        assert_eq!(state.value112, 0.0);

        let mut no_tail = false;
        assert_eq!(
            sub_4bc400_upgrade(&mut state, 0x4B00, true, |_, _| no_tail = true),
            (2, Some((0.0, 0)))
        );
        assert!(no_tail);
        assert_eq!(
            sub_4bc400_upgrade(&mut state, 0x4C00, true, |_, _| panic!()),
            (0, None)
        );
        state.flags8 = 1;
        assert_eq!(
            sub_4bc400_upgrade(&mut state, 0x4B00, true, |_, _| panic!()),
            (0, None)
        );
        state.flags8 = 0;
        state.sentinel200 = 0;
        assert_eq!(
            sub_4bc400_upgrade(&mut state, 0x4B00, true, |_, _| panic!()),
            (0, None)
        );
    }

    #[test]
    fn retail_align_upgrade24_sub_446200_and_446870_blend_and_tail() {
        let mut state = Sub446BlendState::default();
        let ret = sub_446200_upgrade(&mut state, 0, |a1| {
            assert_eq!(a1, 0);
            0xACE
        });
        assert_eq!(ret, 0xACE);
        assert_eq!(state.tick, 1);
        assert_eq!(state.weight_a, 0.0);
        assert_eq!(state.weight_b, 0.0);

        state.tick = 32;
        state.channel = 0;
        state.weight_a = 0.0;
        state.weight_b = 0.0;
        let ret = sub_446200_upgrade(&mut state, 0, |_| 5);
        assert_eq!(ret, 5);
        assert_eq!(state.weight_a, 0.75);
        assert_eq!(state.weight_b, 0.125);
        assert_eq!(state.tick, 33);

        state.tick = 64;
        state.channel = 2;
        state.weight_a = 0.0;
        state.weight_b = 0.0;
        let _ = sub_446200_upgrade(&mut state, 0, |_| 0);
        assert_eq!(state.tick, 64);
        assert_eq!(state.weight_a, 1.45);
        assert_eq!(state.weight_b, 0.175);

        let old_a = state.weight_a;
        let old_b = state.weight_b;
        let mut reset_a1 = None;
        let ret = sub_446200_upgrade(&mut state, 1, |a1| {
            reset_a1 = Some(a1);
            77
        });
        assert_eq!(ret, 77);
        assert_eq!(reset_a1, Some(1));
        assert_eq!(state.tick, 0);
        assert_eq!(state.channel, 3);
        assert_eq!(state.weight_a, old_a);
        assert_eq!(state.weight_b, old_b);

        let mut state = Sub446BlendState {
            tick: 16,
            channel: 0,
            ..Default::default()
        };
        let _ = sub_446870_upgrade(&mut state, 0, |_| 0);
        assert_eq!(state.tick, 17);
        assert_eq!(state.weight_a, 0.75);
        assert_eq!(state.weight_b, 0.125);
        state.tick = 128;
        state.channel = 3;
        state.weight_a = 0.0;
        state.weight_b = 0.0;
        let _ = sub_446870_upgrade(&mut state, 0, |_| 0);
        assert_eq!(state.tick, 128);
        assert_eq!(state.weight_a, 1.45);
        assert_eq!(state.weight_b, -1.0);
        let mut tail_a1 = None;
        let ret = sub_446870_upgrade(&mut state, 9, |a1| {
            tail_a1 = Some(a1);
            42
        });
        assert_eq!(ret, 42);
        assert_eq!(tail_a1, Some(9));
        state.tick = 10;
        state.channel = 0;
        let _ = sub_446870_upgrade(&mut state, 1, |_| 0);
        assert_eq!(state.tick, 0);
        assert_eq!(state.channel, 1);
    }

    #[test]
    fn retail_align_upgrade24_sub_405790_three_samples_and_stored_third() {
        let points = [(10.0f32, 0.0f32), (1.0, 0.0), (5.0, 0.0)];
        let mut atan = Vec::new();
        let picked = sub_405790_upgrade((0.0, 0.0), &points, 0, 2, |dx, dz| atan.push((dx, dz)));
        assert_eq!(picked, Some((1, 25.0)));
        assert_eq!(atan, vec![(1.0, 0.0)]);

        // half / 2 is negative: wrap_once maps -1 and -2 back into 2 and 1.
        let mut atan = Vec::new();
        let picked = sub_405790_upgrade((0.0, 0.0), &points, 0, -2, |dx, dz| atan.push((dx, dz)));
        assert_eq!(picked, Some((2, 1.0)));
        assert_eq!(atan, vec![(1.0, 0.0)]);

        // Ties keep the first candidate; the third distance is still stored.
        let ties = [(2.0f32, 0.0f32), (2.0, 0.0), (2.0, 0.0)];
        let mut atan = Vec::new();
        let picked = sub_405790_upgrade((0.0, 0.0), &ties, 0, 2, |dx, dz| atan.push((dx, dz)));
        assert_eq!(picked, Some((0, 4.0)));
        assert_eq!(atan, vec![(2.0, 0.0)]);

        assert_eq!(
            sub_405790_upgrade((0.0, 0.0), &[], 0, 0, |_, _| panic!()),
            None
        );
    }

    #[test]
    fn retail_align_upgrade24_sub_417dc0_flags_step_and_tail() {
        let mut state = Sub417dc0State {
            pos: [0.0, 0.0, 0.0],
            target: [0.5, -0.5, 0.1],
            flags1918: 0x7D0,
            zeros20_24_28: [9, 9, 9],
            zero2036: 7,
            scale1296: 0,
            scale1300: 0,
            ..Default::default()
        };
        let mut tail = None;
        let ret = sub_417dc0_upgrade(&mut state, |speed, matrix| {
            tail = Some((speed, matrix.len()));
            0x55
        });
        assert_eq!(ret, 0x55);
        assert_eq!(tail, Some((0.079999998, 9)));
        assert_eq!(state.motion1107, 0x0F);
        assert_eq!(state.mode1105, 0xFF);
        assert_eq!(state.scale1296, 0);
        assert_eq!(state.scale1300, 0x4100_0000);
        assert_eq!(state.zeros20_24_28, [0; 3]);
        assert_eq!(state.zero2036, 0);
        assert_eq!(state.pos, [0.25, -0.25, 0.1]);

        let mut state = Sub417dc0State {
            pos: [0.0; 3],
            target: [0.1, -0.1, 0.0],
            flags1918: 0,
            ..Default::default()
        };
        let _ = sub_417dc0_upgrade(&mut state, |_, _| 0);
        assert_eq!(state.pos[0], 0.1f32);
        assert_eq!(state.pos[1], -0.1f32);
        assert_eq!(state.pos[2], 0.0);
        assert_eq!(state.motion1107, 0);
        assert_eq!(state.mode1105, 0);
        assert_eq!(state.scale1296, 0);
        assert_eq!(state.scale1300, 0);
    }

    #[test]
    fn retail_align_upgrade24_sub_4a8160_editor_all_branches_and_copyout() {
        fn run(
            mut buf: Vec<u8>,
            mut cursor: i32,
            key: u16,
            dot_forbidden: bool,
        ) -> (i32, i32, Vec<u8>, Vec<u8>) {
            let mut out = Vec::new();
            let ret = sub_4a8160_upgrade(&mut buf, &mut cursor, key, dot_forbidden, &mut out);
            (ret, cursor, buf, out)
        }
        let (ret, cursor, buf, out) = run(b"12\0\0".to_vec(), 2, b'3' as u16, false);
        assert_eq!(ret, 2);
        assert_eq!(cursor, 2);
        assert_eq!(&buf[..3], b"123");
        assert_eq!(out, b"123");

        let (ret, cursor, _buf, _out) = run(b"12\0\0\0".to_vec(), 4, b'3' as u16, false);
        assert_eq!(ret, 2);
        assert_eq!(cursor, 3);

        let (ret, cursor, buf, _out) = run(b"12\0\0".to_vec(), 2, b'.' as u16, false);
        assert_eq!(ret, 2);
        assert_eq!(cursor, 2);
        assert_eq!(buf[2], b'.');
        let (ret, _cursor, buf, _out) = run(b"1.2\0".to_vec(), 1, b'.' as u16, false);
        assert_eq!(ret, 0);
        assert_eq!(buf[1], b'.');
        let (ret, _cursor, buf, _out) = run(b"12\0\0".to_vec(), 0, b'.' as u16, true);
        assert_eq!(ret, 0);
        assert_eq!(buf[0], b'1');

        let (ret, cursor, buf, out) = run(b"\0\0\0".to_vec(), 0, b'-' as u16, false);
        assert_eq!(ret, 2);
        assert_eq!(cursor, 1);
        assert_eq!(&buf[..2], b"- ");
        assert_eq!(out, b"-");
        let (ret, cursor, _buf, _out) = run(b"1\0\0".to_vec(), 2, b'-' as u16, false);
        assert_eq!(ret, 2);
        assert_eq!(cursor, 2);

        let (ret, cursor, buf, out) = run(b"123\0\0".to_vec(), 3, 8, false);
        assert_eq!(ret, 2);
        assert_eq!(cursor, 2);
        assert_eq!(buf[2], b' ');
        assert_eq!(out, b"12");
        let (ret, cursor, buf, out) = run(b"123\0\0".to_vec(), 1, 0x5300, false);
        assert_eq!(ret, 2);
        assert_eq!(cursor, 1);
        assert_eq!(&buf[..3], b"13 ");
        assert_eq!(out, b"13");

        let (ret, cursor, _buf, out) = run(b"12\0\0".to_vec(), 2, 0x4B00, false);
        assert_eq!((ret, cursor, out), (2, 1, b"12".to_vec()));
        let (ret, cursor, _buf, _out) = run(b"12\0\0".to_vec(), 1, 0x4D00, false);
        assert_eq!((ret, cursor), (2, 2));
        let (ret, cursor, _buf, _out) = run(b"12\0\0".to_vec(), 0, 0x4B00, false);
        assert_eq!((ret, cursor), (2, 0));
        let (ret, cursor, _buf, _out) = run(b"  1  \0".to_vec(), 0, b'2' as u16, false);
        assert_eq!(ret, 2);
        assert_eq!(cursor, 1);

        // Invalid keys and the clamp/copy-out normalization.
        let (ret, cursor, _buf, _out) = run(b"12\0\0".to_vec(), 2, 0x4C00, false);
        assert_eq!((ret, cursor), (0, 2));
        let (ret, _cursor, buf, out) = run(b" 12 \0".to_vec(), 6, 0x4C00, false);
        assert_eq!(ret, 0);
        assert_eq!(buf.last(), Some(&0));
        assert_eq!(out, b"12");
    }

    #[test]
    fn retail_align_upgrade24_sub_42ddd0_thresholds_extent_and_tail() {
        let mut emitted = Vec::new();
        let ret = sub_42ddd0_upgrade(
            3,
            4,
            0x1234,
            0x5678,
            0,
            6,
            true,
            false,
            -1,
            |a1, a2, i, e, a6| {
                emitted.push((a1, a2, i, e, a6));
                0x77
            },
            |_| panic!(),
        );
        assert_eq!(ret, 0x77);
        assert_eq!(emitted, vec![(3, 4, 127, 1574, 6)]);

        emitted.clear();
        let returned = sub_42ddd0_upgrade(
            3,
            4,
            0x1234,
            0x5678,
            5624,
            6,
            true,
            false,
            -1,
            |_, _, _, _, _| panic!("zero intensity must not emit"),
            |_| panic!(),
        );
        assert_eq!(returned, 3);
        assert!(emitted.is_empty());
        let _ = sub_42ddd0_upgrade(
            3,
            4,
            0x1234,
            0x5678,
            5625,
            6,
            true,
            false,
            -1,
            |_, _, _, _, _| panic!("zero intensity with a1 != -1 and table entry -1"),
            |_| panic!(),
        );
        assert_eq!(
            sub_42ddd0_upgrade(
                3,
                4,
                0,
                0,
                5625,
                6,
                true,
                false,
                -1,
                |_, _, _, _, _| 9,
                |_| panic!()
            ),
            3
        );
        assert_eq!(
            sub_42ddd0_upgrade(
                -1,
                4,
                0,
                0,
                5625,
                6,
                true,
                false,
                7,
                |a1, _, i, e, _| {
                    assert_eq!((a1, i, e), (-1, 0, 0));
                    11
                },
                |_| panic!()
            ),
            11
        );
        assert_eq!(
            sub_42ddd0_upgrade(
                3,
                4,
                0,
                0,
                5625,
                6,
                true,
                false,
                7,
                |_, _, _, _, _| panic!(),
                |a1| {
                    assert_eq!(a1, 3);
                    12
                }
            ),
            12
        );
        assert_eq!(
            sub_42ddd0_upgrade(
                5,
                4,
                0,
                0,
                5625,
                6,
                true,
                true,
                -1,
                |_, _, i, _, _| {
                    assert_eq!(i, 55);
                    1
                },
                |_| 2
            ),
            1
        );
        assert_eq!(
            sub_42ddd0_upgrade(
                5,
                4,
                0,
                0,
                5625,
                6,
                false,
                true,
                7,
                |_, _, _, _, _| panic!(),
                |_| panic!()
            ),
            5
        );
        assert_eq!(
            sub_42ddd0_upgrade(
                5,
                4,
                -0x10000,
                1,
                0,
                6,
                true,
                false,
                -1,
                |_, _, _, e, _| {
                    assert_eq!(e, -1);
                    0
                },
                |_| 0
            ),
            0
        );
    }

    #[test]
    fn retail_align_upgrade24_sub_42dbc0_callbacks_and_clamps() {
        let mut word = 4i32;
        let mut logs = Vec::new();
        let e = sub_42dbc0_upgrade(
            0,
            2,
            0x10000,
            87,
            0,
            5,
            0,
            true,
            false,
            -1,
            &mut word,
            |a1, a2, inten, q16, a6| {
                logs.push((a1, a2, inten, q16, a6));
                0x99
            },
            |_| 0,
        );
        assert_eq!(e.dword_5cefd8, 0);
        assert_eq!((e.v20, e.v16, e.q16_product), (126, 126, 87));
        assert_eq!(e.action, Sub42dbc0Action::Emit);
        assert_eq!(e.returned, 0x99);
        assert_eq!(logs, vec![(0, 2, 126, 87, 5)]);
        assert_eq!(word, 0);

        let mut word = 4;
        let e = sub_42dbc0_upgrade(
            5,
            2,
            0,
            40,
            5625,
            5,
            0x000A_0000,
            true,
            false,
            0,
            &mut word,
            |_, _, _, _, _| panic!(),
            |a1| {
                assert_eq!(a1, 5);
                0
            },
        );
        assert_eq!(word, 10);
        assert_eq!((e.v20, e.v16), (0, 0));
        assert_eq!(e.action, Sub42dbc0Action::Release);

        let mut word = 0;
        let e = sub_42dbc0_upgrade(
            5,
            2,
            0,
            40,
            5625,
            5,
            0,
            true,
            false,
            -1,
            &mut word,
            |_, _, _, _, _| panic!(),
            |_| panic!(),
        );
        assert_eq!(e.action, Sub42dbc0Action::None);
        assert_eq!(e.returned, 5);
        assert_eq!(
            sub_42dbc0_upgrade(
                77,
                1,
                2,
                3,
                4,
                5,
                6,
                false,
                false,
                -1,
                &mut word,
                |_, _, _, _, _| panic!(),
                |_| panic!()
            )
            .action,
            Sub42dbc0Action::Bypass
        );

        let mut word = 0;
        let e = sub_42dbc0_upgrade(
            0,
            1,
            0,
            0,
            0,
            0,
            0x0028_0000,
            true,
            true,
            -1,
            &mut word,
            |_, _, inten, _, _| inten as i32,
            |_| 0,
        );
        assert_eq!((word, e.v20, e.v16, e.returned), (40, 127, 127, 127));
        let mut word = 0;
        let e = sub_42dbc0_upgrade(
            0,
            1,
            0,
            0,
            0,
            0,
            0x0014_0000,
            true,
            true,
            -1,
            &mut word,
            |_, _, _, _, _| 0,
            |_| 0,
        );
        assert_eq!((word, e.v20, e.v16), (20, 63, 63));

        let mut word = 0;
        let e = sub_42dbc0_upgrade(
            0,
            0,
            0,
            200,
            0,
            0,
            0,
            true,
            true,
            -1,
            &mut word,
            |_, _, _, _, _| 0,
            |_| 0,
        );
        assert_eq!((e.v20, e.v16), (127, 127));
        let mut word = 0;
        let e = sub_42dbc0_upgrade(
            0,
            0,
            0,
            0,
            0,
            0,
            -0x0001_0000,
            true,
            false,
            -1,
            &mut word,
            |_, _, _, _, _| 0,
            |_| 0,
        );
        assert_eq!(word, 1);
    }

    #[test]
    fn retail_align_upgrade24_sub_43b700_and_43b820_order_and_result() {
        use std::cell::RefCell;
        let pos = [10.0f32, 0.0, 0.0];
        let forward = [2.0f32, 1.0, 0.0];
        let recorded = RefCell::new(Vec::new());
        let out = sub_43b700_upgrade(
            pos,
            forward,
            1.0,
            |p| {
                recorded.borrow_mut().push(("adjust", p));
                [p[0] + 1.0, p[1], p[2]]
            },
            |plus, minus| {
                recorded
                    .borrow_mut()
                    .push(("resolve", [plus[1], minus[0], 0.0]))
            },
        );
        let events = recorded.into_inner();
        assert_eq!(out, [12.0, 0.0, 0.0]);
        assert_eq!(events[0], ("adjust", [12.0, 1.0, 0.0]));
        assert_eq!(events[1].0, "resolve");
        assert_eq!(events[1].1, [1.0, 8.0, 0.0]);
        assert_eq!(events[2], ("adjust", [11.0, 0.0, 0.0]));
        assert_eq!(events.len(), 3);

        let recorded = RefCell::new(Vec::new());
        let out = sub_43b820_upgrade(
            pos,
            forward,
            1.0,
            |p| {
                recorded.borrow_mut().push(("adjust", p));
                [p[0] + 1.0, p[1], p[2]]
            },
            |minus, plus| {
                recorded
                    .borrow_mut()
                    .push(("resolve", [minus[0], plus[1], 0.0]))
            },
        );
        let events = recorded.into_inner();
        assert_eq!(out, [12.0, 0.0, 0.0]);
        assert_eq!(events.len(), 3);
        assert_eq!(events[0], ("adjust", [8.0, -1.0, 0.0]));
        assert_eq!(events[1].1, [9.0, 1.0, 0.0]);
        assert_eq!(events[2], ("adjust", [11.0, 0.0, 0.0]));
    }

    #[test]
    fn retail_align_upgrade24_sub_4464c0_recovered_blend_weights() {
        let mut state = Sub4464c0State::default();
        assert_eq!(sub_4464c0_upgrade(&mut state, 1), 1);
        assert_eq!(state.colors_5b0500, [0xFF9F_9FFF, 0]);
        assert_eq!(
            (
                state.cycle_6711b4,
                state.ring_index_6711b8,
                state.selector_6711bc
            ),
            (0, 0, 0)
        );

        let ret = sub_4464c0_upgrade(&mut state, 0);
        assert_eq!(ret, 1);
        assert_eq!(state.ring_675ff4[0], 0);
        assert_eq!(state.ring_675ff4[1], 0x7F4F_4F7F);
        assert_eq!(state.ring_675ff4[2], 0xFF9F_9FFF);
        assert_eq!(state.ring_index_6711b8, 1);

        // ring index 23 plus cycle 7 forces weight 0x10000 for both blends
        // and toggles the selector after the wrap.
        state.ring_index_6711b8 = 23;
        state.cycle_6711b4 = 7;
        state.selector_6711bc = 0;
        state.ring_675ff4 = [0; 24];
        let ret = sub_4464c0_upgrade(&mut state, 0);
        assert_eq!(ret, 1);
        assert_eq!(state.ring_675ff4[23], 0xFF9F_9FFF);
        assert_eq!(state.ring_675ff4[0], 0xFF9F_9FFF);
        assert_eq!(state.ring_675ff4[1], 0xFF9F_9FFF);
        assert_eq!(state.selector_6711bc, 1);
        assert_eq!(state.cycle_6711b4, 0);
        assert_eq!(state.ring_index_6711b8, 0);

        let ret = sub_4464c0_upgrade(&mut state, 0);
        assert_eq!(ret, 1);
        assert_eq!(state.ring_675ff4[0], 0xFF9F_9FFF);
        assert_eq!(state.ring_675ff4[1], 0x7F4F_4F7F);
        assert_eq!(state.ring_675ff4[2], 0);
        assert_eq!(state.ring_index_6711b8, 1);
        assert_eq!(state.selector_6711bc, 1);
        assert_eq!(state.cycle_6711b4, 0);

        // cycle 1, ring index 0: weight = (24 << 16) / 192 = 0x2000.
        let mut state = Sub4464c0State {
            initialized_6711c0: 1,
            colors_5b0500: [0xFF9F_9FFF, 0],
            cycle_6711b4: 1,
            ring_index_6711b8: 0,
            selector_6711bc: 0,
            ..Default::default()
        };
        let _ = sub_4464c0_upgrade(&mut state, 0);
        assert_eq!(state.ring_675ff4[0], 0x1F13_131F);
        assert_eq!(state.ring_675ff4[1], 0x8F59_598F);
        assert_eq!(state.ring_675ff4[2], 0xFF9F_9FFF);

        let mut mode3 = Sub4464c0State {
            mode_7c4bf4: 3,
            ..Default::default()
        };
        assert_eq!(sub_4464c0_upgrade(&mut mode3, 1), 1);
        assert_eq!(mode3.colors_5b0500[0], 0xFFFF_0000);
        assert_eq!(sub_4e9740_blend(0x1122_3344, 0x5566_7788, 0), 0x5566_7788);
        assert_eq!(
            sub_4e9740_blend(0x1122_3344, 0x5566_7788, 0x10000),
            0x1122_3344
        );
    }

    #[test]
    fn retail_align_upgrade24_sub_4a7e10_draw_order_and_fallback() {
        let mut last_a2 = 0u32;
        let mut draws = Vec::new();
        let ret = sub_4a7e10_upgrade(
            100,
            1,
            false,
            &[0, 8],
            &[0, 10],
            [5, 6],
            77,
            0xABCD,
            &mut last_a2,
            |token, x| draws.push((token, x)),
        );
        assert_eq!(ret, 0);
        assert_eq!(last_a2, 77);
        assert_eq!(draws, vec![(0xABCD, 100), (0xABCD, 108), (0xABCD, 110)]);

        let mut draws = Vec::new();
        let ret = sub_4a7e10_upgrade(
            100,
            -1,
            true,
            &[0, 8],
            &[0, 10],
            [5, 6],
            78,
            0x1234,
            &mut last_a2,
            |token, x| draws.push((token, x)),
        );
        assert_eq!(ret, 0);
        assert_eq!(last_a2, 78);
        assert_eq!(draws, vec![(0x1234, 100), (0x1234, 105), (0x1234, 106)]);

        let mut draws = Vec::new();
        let _ = sub_4a7e10_upgrade(
            100,
            -1,
            false,
            &[0, 8],
            &[0, 10],
            [5, 6],
            79,
            7,
            &mut last_a2,
            |token, x| draws.push((token, x)),
        );
        assert_eq!(last_a2, 79);
        assert_eq!(draws, vec![(7, 100)]);
    }

    #[test]
    fn retail_align_upgrade24_sub_448e60_gate_boundaries_order_and_tail() {
        use std::cell::RefCell;
        let mut state = Sub448e60State {
            field680: 41,
            field2348: 9,
            field128: 0.75,
            field472: 1,
            field12: 1.0,
            field20: 3,
            field24: 4,
            field28: 5,
            ..Default::default()
        };
        let recorded = RefCell::new(Vec::new());
        let out = sub_448e60_upgrade(
            &mut state,
            2.0,
            |state| {
                recorded.borrow_mut().push(("trigger", state.field248));
                state.field248 = 12;
            },
            |state| {
                recorded.borrow_mut().push(("advance", state.field248));
                true
            },
            |state| recorded.borrow_mut().push(("finish", state.field12 as i32)),
        );
        let events = recorded.into_inner();
        assert_eq!(out.field680, 42);
        assert_eq!(out.field2348, 0);
        assert_eq!(out.field12, 2.0);
        assert_eq!((out.field20, out.field24, out.field28), (0, 0, 0));
        assert_eq!((out.field460, out.field464), (64, 64));
        assert_eq!(events, vec![("trigger", 0), ("advance", 12), ("finish", 2)]);

        // Each predicate alone can fire; the others are kept below threshold.
        let predicates = [
            Sub448e60State {
                field128: 0.75,
                ..Default::default()
            },
            Sub448e60State {
                field128: 0.0,
                field88: 1.0,
                ..Default::default()
            },
            Sub448e60State {
                field128: 0.0,
                field96: 1.0,
                ..Default::default()
            },
            Sub448e60State {
                field128: 0.0,
                field472: 14,
                ..Default::default()
            },
            Sub448e60State {
                field128: 0.0,
                field472: 0,
                ..Default::default()
            },
            Sub448e60State {
                field128: 0.0,
                word420: 6,
                ..Default::default()
            },
            Sub448e60State {
                field128: 0.0,
                field220: 0.6,
                ..Default::default()
            },
        ];
        for mut state in predicates {
            let mut fired = false;
            let _ = sub_448e60_upgrade(&mut state, 0.0, |_| fired = true, |_| false, |_| {});
            assert!(fired, "predicate should fire for {state:?}");
        }

        let mut state = Sub448e60State {
            field680: 5,
            field2348: 77,
            field128: 0.75000006,
            field472: 1,
            field220: 0.5,
            field460: 9,
            field464: 8,
            ..Default::default()
        };
        let mut fired = false;
        let _ = sub_448e60_upgrade(
            &mut state,
            2.0,
            |_| fired = true,
            |_| panic!(),
            |_| panic!(),
        );
        assert!(!fired);
        assert_eq!(state.field680, 6);
        assert_eq!(state.field2348, 0);
        assert_eq!((state.field460, state.field464), (9, 8));
    }

    #[test]
    fn retail_align_upgrade24_sub_491cb0_timestamp_flags_and_loop_stop() {
        let mut rows = vec![
            Sub491cb0Row::default(),
            Sub491cb0Row::default(),
            Sub491cb0Row {
                present: 1,
                flags: 0xFF,
                timestamp: 0,
                has_callback: true,
                word16: 1,
                word17: 1,
                name: "Hostonly".to_string(),
            },
            Sub491cb0Row {
                present: 1,
                flags: 0,
                timestamp: 0,
                has_callback: true,
                word16: 0,
                word17: 1,
                name: "Other".to_string(),
            },
            Sub491cb0Row::default(),
        ];
        let mut callbacks = Vec::new();
        let mut host_matches = Vec::new();
        let ret = sub_491cb0_upgrade(
            &mut rows,
            2,
            0x77,
            0x88,
            0x03ff_ffff,
            false,
            2,
            0,
            |i, a1, a2| callbacks.push((i, a1, a2)),
            |i, name| {
                host_matches.push((i, name.to_string()));
                name == "Hostonly"
            },
        );
        assert_eq!(ret, 140);
        assert_eq!(callbacks, vec![(2, 0x77, 0x88), (3, 0x77, 0x88)]);
        assert_eq!(host_matches[0], (2, "Hostonly".to_string()));
        assert_eq!(host_matches[1], (3, "Other".to_string()));
        assert_eq!(rows[2].timestamp, 4_294_967);
        assert_eq!(rows[3].timestamp, 4_294_967);
        // Row 2: bit0 cleared, word16 sets 0x81, host bit also set.
        assert_eq!(rows[2].flags, 0xFF);
        // Row 3: bit0 cleared, word16 is zero, word17 needs focus (false),
        // host match is false -> flags stays 0.
        assert_eq!(rows[3].flags, 0);
        assert_eq!(rows[4], Sub491cb0Row::default());

        let mut rows = vec![Sub491cb0Row {
            present: 1,
            flags: 0xFE,
            has_callback: true,
            word16: 0,
            word17: 1,
            name: "Hostonly".to_string(),
            ..Default::default()
        }];
        let mut callbacks = 0;
        let ret = sub_491cb0_upgrade(
            &mut rows,
            0,
            1,
            2,
            1000,
            true,
            1,
            0,
            |_, _, _| callbacks += 1,
            |_, _| panic!("mode 1 must not test Hostonly"),
        );
        assert_eq!(ret, 35);
        assert_eq!(callbacks, 1);
        assert_eq!(rows[0].timestamp, 64);
        assert_eq!(rows[0].flags, 0xFE | 0x81);

        let mut rows = vec![Sub491cb0Row {
            present: 1,
            flags: 0,
            has_callback: true,
            word16: 1,
            word17: 0,
            name: "Hostonly".to_string(),
            ..Default::default()
        }];
        let _ = sub_491cb0_upgrade(
            &mut rows,
            0,
            0,
            0,
            1000,
            false,
            2,
            0,
            |_, _, _| {},
            |_, _| true,
        );
        assert_eq!(rows[0].flags, 0x81);

        let mut rows = vec![Sub491cb0Row {
            present: 1,
            flags: 0xFE,
            has_callback: false,
            word16: 1,
            word17: 1,
            ..Default::default()
        }];
        let mut called = false;
        let _ = sub_491cb0_upgrade(
            &mut rows,
            0,
            0,
            0,
            1000,
            false,
            2,
            0,
            |_, _, _| called = true,
            |_, _| true,
        );
        assert!(!called);
        assert_eq!(rows[0].flags, 0xFE);
        assert_eq!(rows[0].timestamp, 64);
        assert_eq!(
            sub_491cb0_upgrade(
                &mut [],
                5,
                0,
                0,
                0,
                false,
                0,
                0,
                |_, _, _| panic!(),
                |_, _| panic!()
            ),
            175
        );
    }
}
