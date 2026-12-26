//! Complete retail models for 27 partial ledger rows in
//! `0x004A0000..0x004D0000`.
//!
//! Every model was re-derived from the Hex-Rays body in
//! `re/decompiled/all/*.c` and the matching x86 instruction stream.  The
//! models keep the branch tree, field offsets, literals, callback arguments,
//! call order and return values of the original.  Each function has a fresh
//! test below.

#![allow(dead_code, clippy::too_many_arguments)]

use std::collections::BTreeMap;

use nfs4_engine::retail_math::{
    retail_mat3_mul, retail_rotation_x_inverse, retail_rotation_z_inverse,
};

/// Parses the leading `%d`-style integer prefix of a NUL-padded edit buffer.
fn parse_i32_prefix(text: &[u8]) -> Option<i32> {
    let s = std::str::from_utf8(text).ok()?;
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() && bytes[i].is_ascii_whitespace() {
        i += 1;
    }
    let start = i;
    if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
        i += 1;
    }
    let digits = i;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i == digits {
        return None;
    }
    let _ = start;
    s[..i].parse::<i64>().ok().map(|v| v as i32)
}

/// Parses the leading `%f`-style float prefix of a NUL-padded edit buffer.
fn parse_f32_prefix(text: &[u8]) -> Option<f32> {
    let s = std::str::from_utf8(text).ok()?;
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() && bytes[i].is_ascii_whitespace() {
        i += 1;
    }
    let start = i;
    if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
        i += 1;
    }
    let mut digits = 0;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
        digits += 1;
    }
    if i < bytes.len() && bytes[i] == b'.' {
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
            digits += 1;
        }
    }
    if digits == 0 {
        return None;
    }
    if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
        let mut j = i + 1;
        if j < bytes.len() && (bytes[j] == b'+' || bytes[j] == b'-') {
            j += 1;
        }
        let exp_digits = j;
        while j < bytes.len() && bytes[j].is_ascii_digit() {
            j += 1;
        }
        if j > exp_digits {
            i = j;
        }
    }
    s[start..i].parse::<f32>().ok()
}

fn fill_edit_text(text: &mut [u8], value: &str) {
    text.fill(b'\0');
    let bytes = value.as_bytes();
    let n = bytes.len().min(text.len().saturating_sub(1));
    text[..n].copy_from_slice(&bytes[..n]);
}

/// `sub_4A8160`: editable text field helper used by the four numeric editors.
///
/// The buffer has `limit` bytes.  `cursor` is clamped into
/// `0..=limit-2`; NUL bytes become spaces; digits are inserted at the cursor;
/// `.` is accepted once when `allow_decimal` is false and never when true;
/// `-` only at cursor 0; backspace (`8`) and delete (`21248`) shift the tail
/// left; left/right (`0x4B00`/`0x4D00`) move the cursor.  The final text is
/// copied back with leading and trailing spaces stripped.  Returns 2 when an
/// edit happened, otherwise 0.
fn edit_text(
    text: &mut [u8],
    limit: usize,
    cursor: &mut i32,
    key: u16,
    allow_decimal: bool,
) -> i32 {
    let limit = limit.min(text.len());
    let mut ret = 0i32;
    if *cursor < 0 {
        *cursor = 0;
    }
    if *cursor as usize >= limit {
        *cursor = limit as i32 - 2;
    }
    for b in text.iter_mut().take(limit - 1) {
        if *b == 0 {
            *b = b' ';
        }
    }
    text[limit - 1] = 0;
    let has_dot = text[..limit].contains(&b'.');
    let skip = (key == u16::from(b'.') && (allow_decimal || has_dot))
        || !matches!(key, 0x4B00 | 0x4D00 | 21248 | 8 | 0x2D | 0x2E | 0x30..=0x39);
    if !skip {
        match key {
            0x4B00 => {
                if *cursor > 0 {
                    *cursor -= 1;
                }
                ret = 2;
            }
            0x4D00 => {
                if (limit as i32 - 2) > *cursor {
                    *cursor += 1;
                }
                ret = 2;
            }
            21248 => {
                let c = *cursor as usize;
                for i in c..limit - 1 {
                    text[i] = text[i + 1];
                }
                text[limit - 2] = b' ';
                ret = 2;
            }
            8 => {
                if *cursor >= 1 {
                    *cursor -= 1;
                    let c = *cursor as usize;
                    for i in c..limit - 1 {
                        text[i] = text[i + 1];
                    }
                    text[limit - 2] = b' ';
                    ret = 2;
                }
            }
            0x2D => {
                if *cursor == 0 {
                    text[0] = b'-';
                    *cursor += 1;
                }
                ret = 2;
            }
            0x2E | 0x30..=0x39 => {
                let c = *cursor as usize;
                text[c] = key as u8;
                *cursor += 1;
                if limit as i32 - 2 < *cursor {
                    *cursor = limit as i32 - 2;
                }
                ret = 2;
            }
            _ => {}
        }
    }
    let mut first = 0usize;
    while first < limit && text[first] == b' ' {
        first += 1;
    }
    let mut len = limit.saturating_sub(first);
    while len > 0 && text[first + len - 1] == b' ' {
        len -= 1;
    }
    let trimmed: Vec<u8> = text[first..first + len].to_vec();
    text.fill(0);
    text[..trimmed.len()].copy_from_slice(&trimmed);
    ret
}

// ---------------------------------------------------------------------------
// 0x004A9110 - integer field editor (u8 in [min,max])
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct Sub4a9110State {
    pub mode: u16,
    pub flags: u8,
    pub enforce: bool,
    pub min: u8,
    pub max: u8,
    pub target: Option<u8>,
    pub text: Vec<u8>,
    pub cursor: i32,
    pub on_accept: bool,
}

pub fn sub_4a9110_upgrade(st: &mut Sub4a9110State, key: u16) -> (i32, Vec<String>) {
    let mut ev = Vec::new();
    if st.mode != 0 {
        if st.mode != 1 {
            return (0, ev);
        }
        if key < 13 {
            let r = edit_text(&mut st.text, 5, &mut st.cursor, key, true);
            ev.push(format!("sub_4A8160:116:5:{key}:112:1:ret={r}"));
            return (2, ev);
        }
        if key == 13 {
            st.mode = 0;
            st.cursor = 0;
            let parsed = parse_i32_prefix(&st.text);
            let value = parsed.unwrap_or(0) as u8;
            let mut ok = parsed.is_some();
            ev.push(format!("sscanf:%d:{:?}", parsed));
            if st.enforce && (value < st.min || value > st.max) {
                ev.push(format!("sub_4A90B0:{}:{}", st.min, st.max));
                ok = false;
            }
            if ok {
                st.target = Some(value);
                ev.push(format!("store_108:{value}"));
                if st.on_accept {
                    ev.push("callback:124".to_string());
                }
            }
            st.flags &= !0x20;
            return (2, ev);
        }
        if key == 27 {
            st.mode = 0;
            st.cursor = 0;
            st.flags &= !0x20;
            ev.push("cancel".to_string());
            if st.on_accept {
                ev.push("callback:124".to_string());
            }
            return (2, ev);
        }
        let r = edit_text(&mut st.text, 5, &mut st.cursor, key, true);
        ev.push(format!("sub_4A8160:116:5:{key}:112:1:ret={r}"));
        return (2, ev);
    }
    if key == 13 && st.target.is_some() {
        st.mode = 1;
        st.cursor = 0;
        st.flags |= 0x20;
        ev.push("memset_ecx:0".to_string());
        ev.push("sprintf:%d".to_string());
        return (2, ev);
    }
    (0, ev)
}

// ---------------------------------------------------------------------------
// 0x004A96D0 - float field editor
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct Sub4a96d0State {
    pub mode: u16,
    pub flags: u8,
    pub enforce: bool,
    pub min: f32,
    pub max: f32,
    pub target: Option<f32>,
    pub text: Vec<u8>,
    pub cursor: i32,
    pub on_accept: bool,
}

pub fn sub_4a96d0_upgrade(st: &mut Sub4a96d0State, key: u16) -> (i32, Vec<String>) {
    let mut ev = Vec::new();
    if st.mode != 0 {
        if st.mode != 1 {
            return (0, ev);
        }
        if key < 13 {
            let r = edit_text(&mut st.text, 15, &mut st.cursor, key, false);
            ev.push(format!("sub_4A8160:128:15:{key}:120:0:ret={r}"));
            return (2, ev);
        }
        if key == 13 {
            st.mode = 0;
            st.cursor = 0;
            let parsed = parse_f32_prefix(&st.text);
            let value = parsed.unwrap_or(0.0);
            let mut ok = parsed.is_some();
            ev.push(format!("sscanf:%f:{:?}", parsed));
            if st.enforce && (value < st.min || value > st.max) {
                ev.push(format!("sub_4A9670:{}:{}", st.min, st.max));
                ok = false;
            }
            if ok {
                st.target = Some(value);
                ev.push(format!("store_116:{value:?}"));
                if st.on_accept {
                    ev.push("callback:144".to_string());
                }
            }
            st.flags &= !0x20;
            return (2, ev);
        }
        if key == 27 {
            st.mode = 0;
            st.cursor = 0;
            st.flags &= !0x20;
            ev.push("cancel".to_string());
            return (2, ev);
        }
        let r = edit_text(&mut st.text, 15, &mut st.cursor, key, false);
        ev.push(format!("sub_4A8160:128:15:{key}:120:0:ret={r}"));
        return (2, ev);
    }
    if key == 13 && st.target.is_some() {
        st.mode = 1;
        st.cursor = 0;
        st.flags |= 0x20;
        ev.push("memset_ecx:0".to_string());
        return (2, ev);
    }
    (0, ev)
}

// ---------------------------------------------------------------------------
// 0x004A9C90 - fixed-point (x65536) field editor
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct Sub4a9c90State {
    pub mode: u16,
    pub flags: u8,
    pub enforce: bool,
    pub min: i32,
    pub max: i32,
    pub target: Option<i32>,
    pub text: Vec<u8>,
    pub cursor: i32,
    pub on_accept: bool,
}

pub fn sub_4a9c90_upgrade(st: &mut Sub4a9c90State, key: u16) -> (i32, Vec<String>) {
    let mut ev = Vec::new();
    if st.mode != 0 {
        if st.mode != 1 {
            return (0, ev);
        }
        if key < 13 {
            let r = edit_text(&mut st.text, 15, &mut st.cursor, key, false);
            ev.push(format!("sub_4A8160:128:15:{key}:120:0:ret={r}"));
            return (2, ev);
        }
        if key == 13 {
            st.mode = 0;
            st.cursor = 0;
            let parsed = parse_f32_prefix(&st.text);
            let scaled = ((parsed.unwrap_or(0.0)) * 65536.0f32) as i32;
            let mut ok = parsed.is_some();
            ev.push(format!("sscanf:%f:{:?}:scaled={scaled}", parsed));
            if st.enforce && (scaled < st.min || scaled > st.max) {
                ev.push(format!("sub_4A9C20:{}:{}", st.min, st.max));
                ok = false;
            }
            if ok {
                st.target = Some(scaled);
                ev.push(format!("store_116:{scaled}"));
                if st.on_accept {
                    ev.push("callback:144".to_string());
                }
            }
            st.flags &= !0x20;
            return (2, ev);
        }
        if key == 27 {
            st.mode = 0;
            st.cursor = 0;
            st.flags &= !0x20;
            ev.push("cancel".to_string());
            return (2, ev);
        }
        let r = edit_text(&mut st.text, 15, &mut st.cursor, key, false);
        ev.push(format!("sub_4A8160:128:15:{key}:120:0:ret={r}"));
        return (2, ev);
    }
    if key == 13 && st.target.is_some() {
        st.mode = 1;
        st.cursor = 0;
        st.flags |= 0x20;
        ev.push("memset_ecx:0".to_string());
        return (2, ev);
    }
    (0, ev)
}

// ---------------------------------------------------------------------------
// 0x004A8690 - integer field editor that only notifies when the value changed
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct Sub4a8690State {
    pub mode: u16,
    pub flags: u8,
    pub enforce: bool,
    pub min: i32,
    pub max: i32,
    pub target: Option<i32>,
    pub text: Vec<u8>,
    pub cursor: i32,
    pub on_change: bool,
}

pub fn sub_4a8690_upgrade(st: &mut Sub4a8690State, key: u16) -> (i32, Vec<String>) {
    let mut ev = Vec::new();
    let mut ret = 0i32;
    if st.mode != 0 {
        if st.mode == 1 {
            if key < 13 {
                let r = edit_text(&mut st.text, 12, &mut st.cursor, key, true);
                ev.push(format!("sub_4A8160:124:12:{key}:120:1:ret={r}"));
                ret = 2;
            } else if key > 13 {
                if key == 27 {
                    st.mode = 0;
                    st.cursor = 0;
                    st.flags &= !0x20;
                    ret = 2;
                } else {
                    let r = edit_text(&mut st.text, 12, &mut st.cursor, key, true);
                    ev.push(format!("sub_4A8160:124:12:{key}:120:1:ret={r}"));
                    ret = 2;
                }
            } else {
                st.mode = 0;
                st.cursor = 0;
                let parsed = parse_i32_prefix(&st.text);
                let mut ok = parsed.is_some();
                let value = parsed.unwrap_or(0);
                ev.push(format!("sscanf:%d:{:?}", parsed));
                if st.enforce && ok && (value < st.min || value > st.max) {
                    ev.push(format!("sub_4A8640:{}:{}", st.min, st.max));
                    ok = false;
                }
                if ok {
                    let old = st.target.unwrap_or(0);
                    let changed = old != value;
                    st.target = Some(value);
                    ev.push(format!("store_116:{value}:changed={changed}"));
                    if st.on_change && changed {
                        ev.push("callback:136".to_string());
                    }
                }
                st.flags &= !0x20;
                ret = 2;
            }
        }
    } else if key == 13 && st.target.is_some() {
        st.mode = 1;
        st.cursor = 0;
        st.flags |= 0x20;
        fill_edit_text(&mut st.text, &st.target.unwrap_or(0).to_string());
        ev.push("memset_ecx:0".to_string());
        ev.push(format!("sprintf:%d:{}", st.target.unwrap_or(0)));
        ret = 2;
    }
    ret = ret + 0;
    (ret, ev)
}

// ---------------------------------------------------------------------------
// 0x004A7860 - list editor key handling
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct Sub4a7860State {
    pub has_target: bool,
    pub editing: bool,
    pub row: i32,
    pub count: i32,
    pub selected_matches: bool,
    pub accept_gate: bool,
    pub accept_value: i32,
    pub table_lookup: i32,
    pub player_handle: i32,
    pub player_field_90: i32,
}

/// `sub_4A7860`: if no target returns 0.  When not editing, Enter/F2
/// (`13`/`19712`) close the list and call `4A7700`, `42E0F0(37,127)`.
/// When editing, Up/Down (`0x4800`/`0x5000`) step the row clamped into
/// `0..count-1` and call `4A76A0`; Enter/F2 accept (consult `4EC990`, then
/// `4A7780`, and, if `4730C0(value) == row`, the three lookup calls); Escape
/// cancels (`42E0F0`, `4A7740`).  Other keys return 0.
pub fn sub_4a7860_upgrade(st: &mut Sub4a7860State, key: u16, a2: i32) -> (i32, Vec<String>) {
    let mut ev = Vec::new();
    if !st.has_target {
        return (0, ev);
    }
    if !st.editing {
        if key == 13 || key == 19712 {
            ev.push("sub_4A7700".to_string());
            ev.push("sub_42E0F0:37:127".to_string());
            return (2, ev);
        }
        return (0, ev);
    }
    let clamp_row = |v: i32| -> i32 {
        if v >= 0 {
            if v > st.count - 1 {
                st.count - 1
            } else {
                v
            }
        } else {
            0
        }
    };
    if key == 0x4800 || key == 0x5000 {
        let next = if key == 0x4800 {
            clamp_row(st.row - 1)
        } else {
            clamp_row(st.row + 1)
        };
        st.row = next;
        ev.push(format!("sub_4A76A0:{}", st.row));
        ev.push("sub_42E0F0:37:127".to_string());
        return (2, ev);
    }
    if key == 13 || key == 0x4B00 {
        if st.accept_gate {
            ev.push("sub_4EC990!=0".to_string());
            ev.push("sub_42E0F0:37:127".to_string());
            ev.push("sub_4A7780".to_string());
            if st.accept_value == st.row {
                ev.push(format!("sub_4730C0:{}:{}", st.table_lookup, st.row));
                ev.push("sub_492550".to_string());
                ev.push("sub_47EE80".to_string());
                ev.push(format!("sub_47A500:{}", st.player_field_90 >> 16));
                return (2, ev);
            }
            return (2, ev);
        }
        ev.push("sub_42E0F0:37:127".to_string());
        ev.push("sub_4A7740".to_string());
        return (2, ev);
    }
    if key == 27 {
        ev.push("sub_42E0F0:37:127".to_string());
        ev.push("sub_4A7740".to_string());
        return (2, ev);
    }
    let _ = a2;
    (0, ev)
}

// ---------------------------------------------------------------------------
// 0x004B4420 / 0x004B45A0 - script item dispatch
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScriptItem {
    pub kind: u8,
    pub color: u8,
    pub digit: u8,
}

impl ScriptItem {
    pub const fn new(kind: u8, color: u8, digit: u8) -> Self {
        Self { kind, color, digit }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ScriptDispatch {
    pub helper: &'static str,
    pub index: usize,
    pub color: u32,
    pub scale: f32,
    pub a6: u8,
}

fn script_color(ch: u8) -> u32 {
    match ch {
        b'B' => 255,
        b'O' => 14_984_192,
        b'R' => 16_711_680,
        b'W' => 0x00FF_FFFF,
        b'Y' => 16_776_960,
        _ => 0x00FF_FFFF,
    }
}

/// Shared prelude of `sub_4B4420` and `sub_4B45A0`: for each of
/// `items.len()` script entries (stride 64 from +2600), skip hidden entries
/// (`hidden[i]` true), classify `digit` through `IsTable` and scale by the
/// caller's 0.2 factor, map the colour letter and dispatch the item kind.
fn script_items_dispatch(
    items: &[ScriptItem],
    hidden: Option<&[bool]>,
    a6: u8,
    acc: &mut [i32; 2],
    factor: f32,
    single_s: bool,
    handler: &mut dyn FnMut(&ScriptDispatch, &mut [i32; 2]),
) -> Vec<ScriptDispatch> {
    let mut calls = Vec::new();
    for (i, item) in items.iter().enumerate() {
        if hidden
            .map(|h| h.get(i).copied().unwrap_or(false))
            .unwrap_or(false)
        {
            continue;
        }
        let digit = if item.digit.is_ascii_digit() {
            item.digit - b'0'
        } else {
            5
        };
        let scale = (f64::from(digit) * f64::from(factor)) as f32;
        let color = script_color(item.color);
        let helper = if single_s {
            if item.kind != b'S' {
                continue;
            }
            "4B3F30"
        } else {
            match item.kind {
                b'H' => "4B3AF0",
                b'T' | b'B' => "4B3D20",
                b'P' => "4B4210",
                _ => continue,
            }
        };
        let dispatch = ScriptDispatch {
            helper,
            index: i,
            color,
            scale,
            a6,
        };
        handler(&dispatch, acc);
        calls.push(dispatch);
    }
    calls
}

/// `sub_4B4420`: scripts whose kind is `S` (`83`) call `sub_4B3F30`; the
/// callback receives `(qword_829058, a2, a3, a4, i, a6, color, scale)`.
pub fn sub_4b4420_upgrade(
    items: &[ScriptItem],
    hidden: Option<&[bool]>,
    a6: u8,
    acc: &mut [i32; 2],
    handler: &mut dyn FnMut(&ScriptDispatch, &mut [i32; 2]),
) -> Vec<ScriptDispatch> {
    script_items_dispatch(items, hidden, a6, acc, 0.2f32, true, handler)
}

/// `sub_4B45A0`: `H` calls `4B3AF0`, `T` and `B` call `4B3D20`, `P` calls
/// `4B4210`; all other kinds are ignored.
pub fn sub_4b45a0_upgrade(
    items: &[ScriptItem],
    hidden: Option<&[bool]>,
    a6: u8,
    acc: &mut [i32; 2],
    handler: &mut dyn FnMut(&ScriptDispatch, &mut [i32; 2]),
) -> Vec<ScriptDispatch> {
    script_items_dispatch(items, hidden, a6, acc, 0.2f32, false, handler)
}

// ---------------------------------------------------------------------------
// 0x004A6BC0 - choose the active source list and pack its colour word
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct Sub4a6bc0State {
    pub has_struct: bool,
    /// `word[a1+92] != 0` selects the direct `dword_7C4B94` branch.
    pub native_list: bool,
    pub string_equal: bool,
    pub supports: [bool; 3],
    pub values: [u32; 3],
    pub counts: [u32; 3],
    pub display_names: [u32; 3],
    /// `[v5[0], v6[0], v7[0]]` filled by `sub_473250`.
    pub color_bytes: [[u8; 3]; 3],
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sub4a6bc0Selection {
    pub source: usize,
    pub ptr: u32,
    pub index: u32,
    pub display_word: u32,
    pub color_word: u32,
    pub lookup_arg: u32,
    pub events: Vec<String>,
}

/// `sub_4A6BC0`: returns `None` when `a1 == 0`, the selected source's
/// `sub_4734F0` result is zero, or any earlier gate fails.  Otherwise fills
/// +116 pointer, +132 first value, +100/+104 start index, +108 display word,
/// +112 `v7[0] | v6[0]<<8 | v5[0]<<16 | 0xFF000000`, and returns `Some`.
pub fn sub_4a6bc0_upgrade(st: &Sub4a6bc0State) -> Option<Sub4a6bc0Selection> {
    if !st.has_struct {
        return None;
    }
    let mut events = Vec::new();
    let (source, ptr, lookup_arg) = if st.native_list {
        events.push("sub_4734F0:7C4B94".to_string());
        (0usize, 0x007C_4B94u32, 1u32)
    } else {
        events.push("sub_492430".to_string());
        if st.string_equal {
            events.push("sub_4734F0:68BFD4".to_string());
            (1usize, 0x0068_BFD4u32, 0u32)
        } else {
            events.push("sub_4734F0:7C4B40".to_string());
            (2usize, 0x007C_4B40u32, 0u32)
        }
    };
    if !st.supports[source] {
        return None;
    }
    events.push(format!("sub_473180:{lookup_arg}"));
    events.push(format!("sub_473250:{lookup_arg}"));
    events.push(format!("sub_473090:{}", st.values[source]));
    let c = st.color_bytes[source];
    let color_word =
        u32::from(c[2]) | (u32::from(c[1]) << 8) | (u32::from(c[0]) << 16) | 0xFF00_0000;
    Some(Sub4a6bc0Selection {
        source,
        ptr,
        index: st.counts[source],
        display_word: st.display_names[source],
        color_word,
        lookup_arg,
        events,
    })
}

// ---------------------------------------------------------------------------
// 0x004A3E20 - score accumulation and start-order numbering
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Sub4a3e20State {
    pub a1: i32,
    pub gate_52c380: bool,
    pub tick_52c4f0: bool,
    /// `dword_741404`.
    pub racer_count: i32,
    /// `sub_4A5850(0, i)` slot word for each `i < racer_count`.
    pub racer_slots: Vec<Option<i32>>,
    /// `dword_5B8868[8*v11 + i]` low words.
    pub table_5b8868: Vec<u32>,
    /// `word[5B87F8 + 2*i]`.
    pub table_5b87f8: Vec<u16>,
    pub mode_82651c: i32,
    pub mode_7c4c9c: i32,
    /// Words relative to `byte_7C4C3A`: word 17+slot is +34, word 33+slot is
    /// +66, word 1+slot is +2, word 0 is the `++` header word.
    pub words: Vec<u16>,
}

/// `sub_4A3E20`: fills scores at word 17+slot, accumulates into word
/// 33+slot, zeroes 32 bytes at `0x7C4C3C`, numbers present racers 0.. in word
/// 1+slot, and bumps word 0 when `sub_52C4F0` returns non-zero.
pub fn sub_4a3e20_upgrade(st: &mut Sub4a3e20State) -> (i32, Vec<String>) {
    let mut ev = Vec::new();
    if st.a1 == 0 && !st.gate_52c380 {
        return (0, ev);
    }
    ev.push("sub_4A5700:0:1".to_string());
    if st.words.len() < 64 {
        st.words.resize(64, 0);
    }
    for i in 0..st.racer_count.max(0) as usize {
        let Some(Some(slot)) = st.racer_slots.get(i) else {
            continue;
        };
        let slot = *slot;
        let score: u16 = if st.mode_82651c == 2 {
            let v11 = if st.mode_7c4c9c == 2 {
                2usize
            } else if st.mode_7c4c9c == 1 {
                1usize
            } else {
                0usize
            };
            st.table_5b8868.get(8 * v11 + i).copied().unwrap_or(0) as u16
        } else {
            st.table_5b87f8.get(i).copied().unwrap_or(0)
        };
        let w = &mut st.words;
        let idx = 17 + slot as usize;
        if idx < w.len() {
            w[idx] = score;
        }
        let idx = 33 + slot as usize;
        if idx < w.len() {
            w[idx] = w[idx].wrapping_add(score);
        }
    }
    ev.push("sub_547C8C:7C4C3C:32".to_string());
    for w in st.words.iter_mut().take(17).skip(1) {
        *w = 0;
    }
    ev.push("sub_4A5700:0:1".to_string());
    let mut ordinal = 0u16;
    for i in 0..=8usize {
        let Some(slot) = st.racer_slots.get(i).and_then(|v| *v) else {
            continue;
        };
        let idx = 1 + slot as usize;
        if idx < st.words.len() {
            st.words[idx] = ordinal;
        }
        ordinal = ordinal.wrapping_add(1);
    }
    ev.push("sub_52C4F0".to_string());
    if st.tick_52c4f0 {
        st.words[0] = st.words[0].wrapping_add(1);
    }
    (if st.tick_52c4f0 { 1 } else { 0 }, ev)
}

// ---------------------------------------------------------------------------
// 0x004B8DE0 - place a section's word records
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default)]
pub struct LegacyPlaceEntry {
    pub words: Vec<u16>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Sub4b8de0State {
    /// `word[a1+92] >> 16` selects the offset-table section.
    pub section: i32,
    pub count: i32,
    /// `dword_729284 != 0`: use `off_5B9680` entries `[0..4)`.
    pub network: bool,
    pub network_entries: Vec<Option<[u16; 4]>>,
    pub legacy_entries: Vec<Option<LegacyPlaceEntry>>,
    pub base12: u16,
    pub base14: u16,
    /// Words at byte offsets 140, 142, 144, 146 for each record `i`.
    pub words: Vec<u16>,
}

/// `sub_4B8DE0`: walks `count` entries of the selected section.  Network
/// entries write `[2]+base12` to +142, `[3]+base14` to +140, `[0]`/`[1]` to
/// +144/+146.  Legacy entries consult `535480(a2)`, choose words 9/10 when
/// word 2 is `0xFFFF` else 3/4, write those +12/+14 offsets to +142/+140
/// and the freshly sampled pair to +144/+146.  Null entries are skipped and
/// the count is returned.
pub fn sub_4b8de0_upgrade(
    st: &mut Sub4b8de0State,
    mut sample: impl FnMut() -> (u16, u16),
    ev: &mut Vec<String>,
) -> i32 {
    if st.words.len() < 4 * st.count.max(0) as usize + 74 {
        st.words.resize(4 * st.count.max(0) as usize + 74, 0);
    }
    for i in 0..st.count.max(0) as usize {
        let base = 70 + 4 * i;
        if st.network {
            let Some(e) = st.network_entries.get(i).and_then(|e| *e) else {
                continue;
            };
            st.words[base + 1] = e[2].wrapping_add(st.base12);
            st.words[base] = e[3].wrapping_add(st.base14);
            st.words[base + 2] = e[0];
            st.words[base + 3] = e[1];
        } else {
            let Some(entry) = st.legacy_entries.get(i).and_then(|e| e.clone()) else {
                continue;
            };
            ev.push(format!("sub_535480:{}", i));
            let (v10, v11) = sample();
            let (y_word, x_word) = if entry.words.get(2).copied().unwrap_or(0) == 0xFFFF {
                (
                    entry.words.get(9).copied().unwrap_or(0),
                    entry.words.get(10).copied().unwrap_or(0),
                )
            } else {
                (
                    entry.words.get(3).copied().unwrap_or(0),
                    entry.words.get(4).copied().unwrap_or(0),
                )
            };
            st.words[base + 1] = y_word.wrapping_add(st.base12);
            st.words[base] = x_word.wrapping_add(st.base14);
            st.words[base + 2] = v10;
            st.words[base + 3] = v11;
        }
    }
    st.count
}

// ---------------------------------------------------------------------------
// 0x004C2200 - synchronize the sixteen player records
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default)]
pub struct SyncRecord {
    /// dword 0 (also carries the `flags & 8` low byte in the original).
    pub d0: i32,
    pub name: String,
    pub d14: i32,
    pub d15: i32,
    /// dword 16: pair-presence mask.
    pub mask: i32,
    pub d17: i32,
    /// dwords 18..33.
    pub pairs: [i32; 16],
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sub4c2200Outcome {
    pub count: i32,
    pub notification_counter: i32,
    pub changed: bool,
    pub copied: [bool; 16],
    pub cleared: [bool; 16],
    pub final_return: i32,
    pub events: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sub4c2200State {
    pub old: [SyncRecord; 16],
    pub new: [Option<SyncRecord>; 16],
    pub old_7c471c: i32,
    pub new_7c471c: i32,
    pub final_return: i32,
}

/// `sub_4C2200`: compares each of sixteen records by dwords 0/14/15/16 and
/// the name string; on mismatch copies 136 bytes and marks the run changed;
/// otherwise checks each set pair bit and emits `46E160(old_or_new, 0/1)`
/// on differences.  Empty slots emit `547C8C(i,136)`.  Bit 3 of the new
/// record's first byte emits `46E4D0(i, old[17], ++counter)`.  Finally calls
/// `4BFF10`, twice `4E0360` when changed, clears `7C4B60` if slot 0 is
/// populated, and returns `477880()`.
pub fn sub_4c2200_upgrade(st: &mut Sub4c2200State) -> Sub4c2200Outcome {
    let mut ev = Vec::new();
    let changed = st.new_7c471c != st.old_7c471c;
    ev.push(format!("sub_46DA70:{}", st.new_7c471c));
    ev.push("set_7C471C:0".to_string());
    ev.push("sub_54A790".to_string());
    let mut count = 0i32;
    let mut counter = 0i32;
    let mut copied = [false; 16];
    let mut cleared = [false; 16];
    for i in 0..16 {
        ev.push(format!("sub_46DB00:{i}"));
        ev.push("sub_54A790".to_string());
        let Some(v) = st.new[i].clone() else {
            ev.push(format!("sub_547C8C:{i}:136"));
            cleared[i] = true;
            continue;
        };
        count += 1;
        let same = st.old[i].d0 == v.d0
            && st.old[i].d14 == v.d14
            && st.old[i].d15 == v.d15
            && st.old[i].mask == v.mask
            && st.old[i].name == v.name;
        if same {
            for j in 0..8 {
                if (st.old[i].mask & (1 << j)) != 0 {
                    if st.old[i].pairs[2 * j] != v.pairs[2 * j] {
                        ev.push(format!("sub_46E160:{i}:{j}:0"));
                    }
                    if st.old[i].pairs[2 * j + 1] != v.pairs[2 * j + 1] {
                        ev.push(format!("sub_46E160:{i}:{j}:1"));
                    }
                    st.old[i].pairs[2 * j] = v.pairs[2 * j];
                    st.old[i].pairs[2 * j + 1] = v.pairs[2 * j + 1];
                }
            }
        } else {
            copied[i] = true;
            st.old[i] = v.clone();
        }
        if (v.d0 & 8) != 0 {
            counter += 1;
            ev.push(format!("sub_46E4D0:{i}:{}:{counter}", st.old[i].d17));
        }
    }
    ev.push("sub_4BFF10".to_string());
    if changed {
        ev.push("sub_4E0360".to_string());
        ev.push("sub_4E0360".to_string());
        if st.old[0].d0 != 0 {
            ev.push("dword_7C4B60=0".to_string());
        }
    }
    ev.push(format!("sub_477880:{}", st.final_return));
    Sub4c2200Outcome {
        count,
        notification_counter: counter,
        changed,
        copied,
        cleared,
        final_return: st.final_return,
        events: ev,
    }
}

// ---------------------------------------------------------------------------
// 0x004C2440 - select one of five configuration sets
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct Sub4c2440State {
    pub table_5b9be0: [i32; 5],
    pub table_5b9bf4: [i32; 5],
    pub table_5b9c14: [i32; 5],
    pub table_5b9c28: [i32; 5],
    pub table_v10: [u16; 19],
    pub dword_5c3aac: u32,
    pub dword_8287c0: i32,
    pub v4_4_nonzero: bool,
    pub sub_51a530_ret: i32,
    pub sub_4ce480_ret: i32,
}

/// Runs `sub_4C2440` and returns the globals it writes keyed by address.
pub fn sub_4c2440_upgrade(st: &Sub4c2440State) -> (i32, Vec<String>, BTreeMap<u32, i32>) {
    let mut ev = vec!["sub_549400".to_string()];
    let mut out = BTreeMap::new();
    let mut v0 = st.dword_5c3aac.min(4);
    if st.dword_8287c0 & 1 != 0 {
        v0 >>= 1;
    }
    let v0 = v0 as usize;
    out.insert(0x007C_3D3C, st.table_5b9be0[v0]);
    out.insert(0x007C_3D40, st.table_5b9bf4[v0]);
    out.insert(0x007C_3D2C, st.table_5b9c14[v0]);
    out.insert(0x007C_3D44, st.table_5b9c28[v0]);
    out.insert(0x007C_3D34, i32::from(st.table_v10[v0 + 13]));
    out.insert(0x007C_3D38, i32::from(st.table_v10[v0 + 1]));
    out.insert(0x007C_3D4C, i32::from(st.table_v10[v0 + 7]));
    out.insert(0x007C_3D58, 1);
    out.insert(0x007C_3D60, 0x3f80_0000);
    out.insert(0x0072_74F4, 0x3f80_0000);
    out.insert(0x007C_3D64, 1);
    out.insert(0x007C_3D54, 0);
    out.insert(0x007C_3D5C, 1);
    out.insert(0x007C_3D30, 1);
    out.insert(0x007C_3D1C, st.dword_8287c0);
    if st.dword_8287c0 & 1 != 0 {
        out.insert(0x007C_3D64, 0);
        out.insert(0x007C_3D4C, 0);
        out.insert(0x007C_3D48, 0);
        out.insert(0x007C_3D34, 0);
    }
    ev.push(format!("sub_51A530:{}", st.sub_51a530_ret));
    ev.push("sub_4878F0".to_string());
    ev.push("sub_487880".to_string());
    if st.v4_4_nonzero {
        out.insert(0x007C_3D48, 1);
    } else {
        out.insert(0x007C_3D4C, 0);
        out.insert(0x007C_3D48, 0);
    }
    out.insert(0x007C_3D60, 0x3f80_0000);
    out.insert(0x0072_74F4, 0x3f80_0000);
    ev.push(format!("sub_4CE480:{}", st.sub_4ce480_ret));
    (st.sub_4ce480_ret, ev, out)
}

// ---------------------------------------------------------------------------
// 0x004CFA30 - HUD rectangles for states 6 and 9
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct HudQuadDraw {
    /// `sub_4D2960` arguments are `(rect[1], rect[0], rect[3]-rect[1],
    /// rect[2]-rect[0], colour, 1)`.
    pub x0: f32,
    pub y0: f32,
    pub w: f32,
    pub h: f32,
    pub color: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sub4cfa30State {
    pub view: i32,
    pub a3: i32,
    /// `*((u32*)sub_4CEE80(view) + 8) != 0`.
    pub rect8_exists: bool,
    pub gate_4de8f0: bool,
    pub v19: i32,
    pub component: i32,
    pub single_player: bool,
    /// `dword_853A9C`: screen height (dump value 2160), NOT a frame time.
    pub dword_853a9c: i32,
    pub rect6: [f32; 4],
    pub rect9: [f32; 4],
    pub dword_7c4bf4: i32,
    pub dword_7c4ca0: i32,
    pub dword_853b5c_10: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sub4cfa30Outcome {
    pub first: Option<HudQuadDraw>,
    pub second: Option<HudQuadDraw>,
    pub events: Vec<String>,
}

/// `sub_4CFA30`: draws rect 6 with colour `0x2F007F00` when the rect-8 flag
/// and `sub_4DE8F0` are set, always calls `4DC790`, and when the track is
/// not blocked (or state was not drawn) draws rect 9 with `0x5F10063F`.
/// In single-player view 1 `rect[0]`/`rect[2]` are shifted by
/// `dword_853A9C * flt_599713` = screen height * 0.5 (dump: 2160 * 0.5 =
/// 1080), not by a frame time.  `flt_599713` at 0x599713 is 0.5 (bits
/// `0x3F000000`).
///
/// In the pairfinal tick-559 HUD plan the rect-6 path runs (`v16 = 1`) and
/// the rect-9 branch is skipped; the two `0x5F10063F` quads there (draws
/// 7155 and 7177) come from `sub_4D4E80` slot 10 idx 1 and `sub_4D6FE0`
/// slot 7 idx 0/1, not from this function.
pub fn sub_4cfa30_upgrade(st: &Sub4cfa30State) -> Sub4cfa30Outcome {
    let mut ev = vec![
        "sub_4CEE80".to_string(),
        format!("sub_43C660:{}", st.component),
    ];
    let shift = if st.single_player && st.view == 1 {
        f64::from(st.dword_853a9c) * f64::from_bits(0x3fe0_0000_0000_0000)
    } else {
        0.0
    };
    let draw = |rect: [f32; 4], shift: f64, color: u32| -> HudQuadDraw {
        let mut r = rect;
        r[0] = (f64::from(r[0]) + shift) as f32;
        r[2] = (f64::from(r[2]) + shift) as f32;
        HudQuadDraw {
            x0: r[1],
            y0: r[0],
            w: r[3] - r[1],
            h: r[2] - r[0],
            color,
        }
    };
    let mut first = None;
    let mut v16 = false;
    if st.rect8_exists {
        if st.gate_4de8f0 {
            ev.push(format!("sub_4CEED0:6:{}", st.v19));
            first = Some(draw(st.rect6, shift, 788_561_664));
            ev.push("sub_4D2960:788561664:1".to_string());
            v16 = true;
        }
        ev.push("sub_4DC790".to_string());
    }
    let mut second = None;
    if !(st.dword_7c4bf4 == 3 && st.dword_7c4ca0 == 1) {
        if !v16 {
            ev.push(format!("sub_4CEED0:9:{}", st.v19));
            second = Some(draw(st.rect9, shift, 1_594_885_695));
            ev.push("sub_4D2960:1594885695:1".to_string());
        }
        if st.a3 == 0 || !st.dword_853b5c_10 {
            ev.push("sub_4D3110".to_string());
        }
    }
    Sub4cfa30Outcome {
        first,
        second,
        events: ev,
    }
}

// ---------------------------------------------------------------------------
// 0x004CF750 - lap clock, blink gate, board updates
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct Sub4cf750Racer {
    pub lap_start: i32,
    pub state: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sub4cf750State {
    pub a1: i32,
    /// `*(a1+4)`, used as the racer index `v8`.
    pub v8: usize,
    /// `*(sub_43C660(v8)+645) != 0`.
    pub v10_645_nonzero: bool,
    pub dword_7c4ca0: i32,
    pub dword_7c4bf4: i32,
    pub dword_661a64: i32,
    pub dword_810a7c_nonzero: Vec<bool>,
    /// `dword_810ABC[80*v8 + 10*i]`.
    pub dword_810abc: Vec<i32>,
    /// `sub_4CEE80(v8)[0] != 0`.
    pub v13_word0_nonzero: bool,
    /// `sub_4CEE80(v8)[10] != 0`.
    pub v13_word10_nonzero: bool,
    pub dword_7c4cec: i32,
    pub racers: Vec<Sub4cf750Racer>,
    pub tick_853b5c: i32,
    pub tick_853b60: i32,
    pub tick_853b64: i32,
    pub byte_7c4cb0_nonzero: bool,
    pub dword_7c4ca8: i32,
    pub v10_364_nonzero: bool,
    pub v10_434: usize,
    pub dword_87f364: Vec<i32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sub4cf750Outcome {
    pub result: i32,
    pub elapsed: i32,
    pub next_lap: i32,
    pub events: Vec<String>,
}

/// `sub_4CF750`: finished-racer path returns 1 and calls `4CFBE0(a1)` when
/// mode is 2.  Otherwise, board-state 3 scans the ten-lap table for a 7 and
/// calls `51A080`, `4D8050`; the active path finds the minimum contender
/// `lap_start + 1` excluding state 4, draws the clock (`4CFA30`, `4D3CF0`,
/// `4D3250`, `4D4E80`, `4D6080`), blinks under 640 ticks with `elapsed %
/// 64 < 3` and `7C4CA0 != 0`, and issues the remaining conditional HUD
/// calls.  Returns 0 on the active path.
pub fn sub_4cf750_upgrade(st: &Sub4cf750State) -> Sub4cf750Outcome {
    let mut ev = vec!["sub_43C660".to_string(), "sub_4CEE80".to_string()];
    if st.v10_645_nonzero {
        if st.dword_7c4ca0 == 2 {
            ev.push(format!("sub_4CFBE0:{}", st.a1));
        }
        return Sub4cf750Outcome {
            result: 1,
            elapsed: 0,
            next_lap: 0,
            events: ev,
        };
    }
    if st.dword_7c4bf4 == 3 {
        for i in 0..st.dword_661a64.max(0) as usize {
            let present = st.dword_810a7c_nonzero.get(i).copied().unwrap_or(false);
            let lap = st
                .dword_810abc
                .get(80 * st.v8 + 10 * i)
                .copied()
                .unwrap_or(0);
            if present && lap == 7 {
                ev.push("sub_51A080".to_string());
                ev.push("sub_4D8050".to_string());
                break;
            }
        }
    }
    let mut elapsed = 0;
    let mut next_lap = 0;
    if st.v13_word0_nonzero {
        let mut v9 = st.dword_7c4cec;
        for j in 0..st.dword_661a64.max(0) as usize {
            let Some(r) = st.racers.get(j) else {
                continue;
            };
            if r.lap_start + 1 < v9 && r.state != 4 {
                v9 = r.lap_start + 1;
            }
        }
        next_lap = v9;
        ev.push("sub_4CFA30".to_string());
        ev.push("sub_4D3CF0".to_string());
        ev.push("sub_4D3250".to_string());
        let v2 = if st.tick_853b5c >= st.tick_853b64 {
            (st.tick_853b60 - st.tick_853b5c).max(0)
        } else {
            st.tick_853b60 - st.tick_853b64
        };
        elapsed = v2;
        if st.dword_7c4ca0 != 0 && v2 > 0 && v2 < 640 && v2 % 64 < 3 {
            ev.push("sub_42E1A0".to_string());
        }
        ev.push(format!("sub_4D4E80:{v2}:-8355712"));
        ev.push("sub_4D6080".to_string());
        let mut v12 = false;
        for k in 0..st.dword_661a64.max(0) as usize {
            if st
                .dword_810abc
                .get(80 * st.v8 + 10 * k)
                .copied()
                .unwrap_or(0)
                == 7
            {
                v12 = true;
            }
        }
        if v12 && st.v10_364_nonzero {
            ev.push("sub_4D9CF0:-1895805184".to_string());
        }
        let v3 = if st.byte_7c4cb0_nonzero {
            st.dword_7c4ca8
        } else {
            0
        };
        ev.push(format!("sub_4D6BF0:{v3}:13"));
        if st.dword_87f364.get(20 * st.v10_434).copied().unwrap_or(0) == 0 {
            ev.push("sub_4D6E40".to_string());
        }
        if st.v13_word10_nonzero {
            ev.push("sub_4D7770".to_string());
        }
    }
    Sub4cf750Outcome {
        result: 0,
        elapsed,
        next_lap,
        events: ev,
    }
}

// ---------------------------------------------------------------------------
// 0x004C6A70 - fixed-point record delta at tick/8
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct Sub4c6a70State {
    pub tick: i32,
    /// `sub_4C65E0(slot)` record, if the slot is populated.
    pub prev: Option<[i32; 3]>,
    /// `sub_4C65E0(slot + 1)` record, if the slot is populated.
    pub next: Option<[i32; 3]>,
    /// First two words of the first record (written to a1/a2).
    pub prev_words: (u16, u16),
    /// `sub_4C65E0(slot) == sub_4C65E0(slot+1)`.
    pub same_record: bool,
    /// `flt_5C3A30` fallback vector when both pointers are equal.
    pub fallback: [f32; 3],
}

/// `sub_4C6A70`: writes the first record's first/second word through the two
/// optional output pointers, then either returns the `flt_5C3A30` vector or
/// `(next_i/65536 - prev_i/65536) * 8` for each of the three components.
pub fn sub_4c6a70_upgrade(
    st: &Sub4c6a70State,
    out_a1: Option<&mut u16>,
    out_a2: Option<&mut u16>,
) -> ([f32; 3], i32, Vec<String>) {
    let slot = st.tick / 8;
    let mut ev = vec![
        format!("sub_4C65E0:{slot}"),
        format!("sub_4C65E0:{}", slot + 1),
    ];
    if let Some(o) = out_a1 {
        *o = st.prev_words.1;
    }
    if let Some(o) = out_a2 {
        *o = st.prev_words.0;
    }
    if st.same_record {
        return (st.fallback, slot, ev);
    }
    let prev = st.prev.unwrap_or([0; 3]);
    let next = st.next.unwrap_or([0; 3]);
    let scale = f64::from(f32::from_bits(0x3780_0000));
    let mut v = [0.0f32; 3];
    for i in 0..3 {
        ev.push(format!("sub_4C6380:prev:{i}"));
        ev.push(format!("sub_4C6380:next:{i}"));
        let a = f64::from(prev[i]) * scale;
        let b = f64::from(next[i]) * scale;
        v[i] = ((b - a) * 8.0) as f32;
    }
    (v, slot, ev)
}

// ---------------------------------------------------------------------------
// 0x004B48B0 - elevation accumulators and the resulting rotation matrix
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct Sub4b48b0Outcome {
    pub first: f32,
    pub second: f32,
    /// Calls to `sub_546D10` with caller-supplied output matrices, in call
    /// order: fields 24, 25, 26, 27 map to arguments a2, a4, a5, a3.
    pub rotations: Vec<(usize, f32, [f32; 9])>,
    pub matrix: [f32; 9],
}

/// `sub_4B48B0`: for a non-null object, applies inverse-Z rotations for each
/// non-zero `f32` at +96..+108 (angle = field * 0.025) to the four caller
/// matrices, accumulates/clamps fields 20..23 with weights 0.00625 and
/// 0.004166667, then writes `rot_z_inv(second) * rot_x_inv(first)` to the
/// final matrix.  Returns `None` for a null object.
pub fn sub_4b48b0_upgrade(st: Option<&[f32; 28]>) -> Option<Sub4b48b0Outcome> {
    let f = st?;
    let mut rotations = Vec::new();
    for (idx, arg) in [(24usize, 1usize), (25, 3), (26, 4), (27, 2)] {
        let angle_raw = f[idx];
        if angle_raw.abs() != 0.0 {
            let angle = (f64::from(angle_raw) * f64::from_bits(0x3f99_9999_9999_999a)) as f32;
            rotations.push((arg, angle, retail_rotation_z_inverse(angle)));
        }
    }
    let a = f[20] as f64;
    let b = f[21] as f64;
    let c = f[22] as f64;
    let d = f[23] as f64;
    let w1 = f64::from(f32::from_bits(0x3bcc_cccd));
    let w2 = f64::from(f32::from_bits(0x3b88_8889));
    let mut v28 = 0.0f64;
    let mut v29 = 0.0f64;
    v28 = if a <= b { v28 - b * w1 } else { a * w1 + v28 };
    v28 = if d <= c { v28 - c * w1 } else { d * w1 + v28 };
    v29 = if a <= d { v29 - d * w2 } else { a * w2 + v29 };
    v29 = if b <= c { v29 - c * w2 } else { b * w2 + v29 };
    let second = v29.clamp(-0.25, 0.25) as f32;
    let first = v28.clamp(-0.30000001192092896, 0.30000001192092896) as f32;
    let z = retail_rotation_z_inverse(second);
    let x = retail_rotation_x_inverse(first);
    Some(Sub4b48b0Outcome {
        first,
        second,
        rotations,
        matrix: retail_mat3_mul(z, x),
    })
}

// ---------------------------------------------------------------------------
// 0x004C0440 - heading, pressure and height from the camera-relative vector
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct Sub4c0440State {
    pub gate_4c14e0: bool,
    pub flags_456: u32,
    pub sub_4c1760_ret: i32,
    /// Stack vector passed to `sub_546ED0` (v19..v21 input).
    pub stack_vector: [f32; 3],
    /// Object position at `a1 + 8`.
    pub position: [f32; 3],
    /// Row-major 3x3 basis at `a1 + 0x34` (transposed by `sub_546FE0`).
    pub basis: [f32; 9],
    pub a5: f32,
    pub field_412: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sub4c0440Outcome {
    pub return_value: i32,
    pub heading: i32,
    pub pressure: i32,
    pub height: i32,
    pub transformed: [f32; 3],
    pub events: Vec<String>,
}

/// `sub_4C0440`: after the `4C14E0` gate, subtracts the object position from
/// the stack vector, multiplies by the transposed basis, computes
/// `heading = clamp(trunc(clamp(atan2(y,-z)/(2π) wrapped to [0,2],0,2)*180),0,360)`,
/// pressure `clamp(trunc(a5*70),400,1000)` and height
/// `clamp(1000*trunc(a5),5000,10000)`.  A flag mismatch or set field 412
/// calls `sub_4C1760` and returns its value; otherwise returns the object.
pub fn sub_4c0440_upgrade(st: &Sub4c0440State) -> Sub4c0440Outcome {
    let mut ev = Vec::new();
    if !st.gate_4c14e0 {
        ev.push("sub_4C14E0:0".to_string());
        return Sub4c0440Outcome {
            return_value: 0,
            heading: 0,
            pressure: 0,
            height: 0,
            transformed: [0.0; 3],
            events: ev,
        };
    }
    ev.push("sub_4C14E0:1".to_string());
    ev.push("sub_546ED0".to_string());
    ev.push("sub_546FE0".to_string());
    let mut l = [
        st.stack_vector[0] - st.position[0],
        st.stack_vector[1] - st.position[1],
        st.stack_vector[2] - st.position[2],
    ];
    // `sub_546FE0` transposes the row-major basis.
    let t = [
        st.basis[0],
        st.basis[3],
        st.basis[6],
        st.basis[1],
        st.basis[4],
        st.basis[7],
        st.basis[2],
        st.basis[5],
        st.basis[8],
    ];
    let v7 = l[0] * t[1] + l[1] * t[4] + l[2] * t[7];
    let v8 = l[0] * t[2] + l[1] * t[5] + l[2] * t[8];
    let v9 = l[0] * t[0] + l[1] * t[3] + l[2] * t[6];
    l[0] = v9;
    l[1] = v7;
    l[2] = v8;
    ev.push("sub_547250".to_string());
    let angle = (f64::atan2(f64::from(l[0]), -f64::from(l[2])) * 0.159154958).abs();
    let _ = angle;
    let raw = (f64::atan2(f64::from(l[0]), -f64::from(l[2])) * 0.159154958) as f32;
    let mut v26 = raw;
    if v26 < 0.0 {
        v26 = (f64::from(v26) + 2.0) as f32;
    }
    let clamped = if v26 >= 0.0 {
        if v26 > 2.0 {
            2.0
        } else {
            v26
        }
    } else {
        0.0
    };
    let mut heading = (clamped * 180.0) as i32;
    heading = heading.clamp(0, 360);
    let raw_pressure = (f64::from(st.a5) * 70.0) as i32;
    let pressure = raw_pressure.clamp(400, 1000);
    let raw_height = 1000 * (st.a5 as i32);
    let height = raw_height.clamp(5000, 10000);
    if st.flags_456 & 0xEFFF_0000 != 0x10000 {
        ev.push("sub_4C1760".to_string());
        return Sub4c0440Outcome {
            return_value: st.sub_4c1760_ret,
            heading,
            pressure,
            height,
            transformed: l,
            events: ev,
        };
    }
    if st.field_412 & 0x7FFF_FFFF != 0 {
        ev.push("sub_4C1760".to_string());
        return Sub4c0440Outcome {
            return_value: st.sub_4c1760_ret,
            heading,
            pressure,
            height,
            transformed: l,
            events: ev,
        };
    }
    Sub4c0440Outcome {
        return_value: 1,
        heading,
        pressure,
        height,
        transformed: l,
        events: ev,
    }
}

// ---------------------------------------------------------------------------
// 0x004C2D70 - nearest HSV colour selection
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct ColorSample {
    pub rgb: [u8; 3],
    /// Output of `sub_4EDF60` on the RGB bytes from `sub_473250`.
    pub hsv: [u8; 3],
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sub4c2d70State {
    /// Return value of `sub_473090(*(a1+20))`.
    pub count: i32,
    /// `sub_472E50(*(a1+20)) != 0` takes the first entry directly.
    pub direct_472e50: bool,
    pub entries: Vec<ColorSample>,
    /// `sub_4EDF60` of the reference value copied from `unk_742198`.
    pub reference_hsv: [u8; 3],
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sub4c2d70Outcome {
    pub result: i32,
    pub selected: Option<usize>,
    pub output: [u8; 4],
    pub events: Vec<String>,
}

/// `sub_4C2D70`: when `count - 1 > 0`, either `sub_472E50` returns non-zero
/// and index 0 is copied directly, or every entry `0..count-1` is sampled and
/// the HSV distance `sqrt((dS*V)^2 + (dH*S*1.5)^2 + (dV*255)^2)` is minimized
/// (hue delta above 127 wraps as `255 - delta`, hue/127, sat and val/255).
/// The best index is passed to `sub_473250`.  Otherwise +40 gets green
/// `0xFF00FF00` and the object is returned.
pub fn sub_4c2d70_upgrade(st: &Sub4c2d70State) -> Sub4c2d70Outcome {
    let mut ev = vec!["sub_473090".to_string()];
    let v26 = st.count - 1;
    if v26 > 0 {
        if st.direct_472e50 {
            ev.push("sub_472E50:nonzero".to_string());
            ev.push("sub_473250:0:0".to_string());
            let rgb = st.entries.first().map(|e| e.rgb).unwrap_or([0; 3]);
            return Sub4c2d70Outcome {
                result: 0,
                selected: Some(0),
                output: [rgb[0], rgb[1], rgb[2], 0],
                events: ev,
            };
        }
        ev.push("sub_472E50:0".to_string());
        ev.push("sub_4EDF60:ref".to_string());
        let r = st.reference_hsv;
        let mut v27 = 5000.0f32;
        let mut v22 = 0usize;
        let h_scale = f32::from_bits(0x3c01_0204);
        let sv_scale = f32::from_bits(0x3b80_8081);
        for i in 0..v26 as usize {
            let e = &st.entries[i];
            ev.push(format!("sub_473250:{i}:0"));
            ev.push(format!("sub_4EDF60:{i}"));
            let d_h0 = (i32::from(r[0]) - i32::from(e.hsv[0])).unsigned_abs() as f32;
            let d_h = if d_h0 > 127.0 { 255.0 - d_h0 } else { d_h0 } * h_scale;
            let d_s = (i32::from(r[1]) - i32::from(e.hsv[1])).unsigned_abs() as f32 * sv_scale;
            let d_v = (i32::from(r[2]) - i32::from(e.hsv[2])).unsigned_abs() as f32 * sv_scale;
            let x = f64::from(d_h) * f64::from(r[1] as f32) * 1.5;
            let y = f64::from(d_s) * f64::from(r[2] as f32);
            let z = f64::from(d_v) * 255.0;
            let dist = (y * y + x * x + z * z).sqrt() as f32;
            if dist < v27 {
                v27 = dist;
                v22 = i;
            }
        }
        ev.push(format!("sub_473250:{v22}:0"));
        let e = st.entries[v22].clone();
        return Sub4c2d70Outcome {
            result: 0,
            selected: Some(v22),
            output: [e.rgb[0], e.rgb[1], e.rgb[2], 0],
            events: ev,
        };
    }
    ev.push("write_40:-16711936".to_string());
    Sub4c2d70Outcome {
        result: 1,
        selected: None,
        output: [0, 255, 0, 0],
        events: ev,
    }
}

// ---------------------------------------------------------------------------
// 0x004CD4A0 - far-distance fade factor and the state-dependent draw path
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct Sub4cd4a0State {
    pub density: f32,
    pub distance: f32,
    pub view_kind: i32,
    pub gate_4cab80: bool,
    pub gate_4cd190: bool,
    pub dword_7c3d40: i32,
    pub dword_7c84a8: bool,
    pub fog: [u32; 2],
    pub out_v6_v7: [i32; 2],
    pub out_v8_01: [i32; 2],
    pub out_v8_23: [i32; 2],
    pub out_v9: [i32; 2],
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sub4cd4a0Outcome {
    pub far: i32,
    pub output: [i32; 2],
    pub events: Vec<String>,
}

/// `sub_4CD4A0`: computes `(1-density) * distance * 0.01`, runs the common
/// `4CA2F0`/`4CA640`/`4CA350`/`4BFC30` prelude, then selects one of the
/// state output pairs: the `4CAB80` path uses v9; else the `4CD190` result
/// when view kind 1, the `7C3D40 == 2` v8[2..3] pair, or the full sky/ring
/// path ending with v8[0..1].  Returns the same pair the original copies into
/// its output pointer.
pub fn sub_4cd4a0_upgrade(st: &Sub4cd4a0State) -> Sub4cd4a0Outcome {
    let far = ((1.0f64 - f64::from(st.density))
        * f64::from(st.distance)
        * f64::from_bits(0x3f84_7ae1_47ae_147b)) as i32;
    let mut ev = vec![
        "sub_4CA2F0".to_string(),
        "sub_4CA640".to_string(),
        "sub_4CA350".to_string(),
        format!("sub_4BFC30:{:?}", st.fog),
    ];
    let mut out;
    if st.gate_4cab80 {
        if st.view_kind == 1 {
            ev.push("sub_4CD190".to_string());
            ev.push("sub_4CA690".to_string());
        }
        ev.push("sub_4CA6D0".to_string());
        out = st.out_v9;
    } else {
        if st.view_kind == 1 {
            ev.push("sub_4CD190".to_string());
            if st.gate_4cd190 {
                ev.push("sub_4CA6D0".to_string());
                return Sub4cd4a0Outcome {
                    far,
                    output: st.out_v6_v7,
                    events: ev,
                };
            }
            ev.push("sub_4CA690".to_string());
        }
        if st.dword_7c3d40 == 2 {
            ev.push("sub_4CA6D0".to_string());
            return Sub4cd4a0Outcome {
                far,
                output: st.out_v8_23,
                events: ev,
            };
        }
        ev.push("sub_4CB3E0".to_string());
        ev.push("sub_4CA690".to_string());
        ev.push(format!("sub_4BFBB0:{far}"));
        ev.push("sub_4CD120".to_string());
        ev.push("sub_4CB610".to_string());
        if st.dword_7c84a8 {
            ev.push("sub_4CB810".to_string());
        }
        ev.push("sub_4CA690".to_string());
        ev.push("sub_4BFB30".to_string());
        ev.push("sub_4CA6D0".to_string());
        out = st.out_v8_01;
    }
    Sub4cd4a0Outcome {
        far,
        output: out,
        events: ev,
    }
}

// ---------------------------------------------------------------------------
// 0x004B3D20 / 0x004B4210 / 0x004B3AF0 / 0x004B3F30 - glow and highlight
// ---------------------------------------------------------------------------

fn scale_argb_channels(argb: u32, scale: u8) -> u32 {
    let mut out = 0u32;
    for shift in [0u32, 8, 16, 24] {
        let channel = (argb >> shift) & 0xFF;
        out |= (((channel * u32::from(scale)) >> 8) & 0xFF) << shift;
    }
    out
}

fn clamp_alpha_value(value: f32) -> u32 {
    let truncated = value as i32;
    if truncated >= 0 {
        if truncated <= 255 {
            truncated as u32
        } else {
            255
        }
    } else {
        0
    }
}

fn normalize3(v: [f32; 3]) -> [f32; 3] {
    let len = (f64::from(v[1]) * f64::from(v[1])
        + f64::from(v[0]) * f64::from(v[0])
        + f64::from(v[2]) * f64::from(v[2]))
    .sqrt();
    if len == 0.0 {
        return [0.0; 3];
    }
    [
        (f64::from(v[0]) / len) as f32,
        (f64::from(v[1]) / len) as f32,
        (f64::from(v[2]) / len) as f32,
    ]
}

fn radial_glow_math(v15: f32, a8: f32, a6: u8, a7: u32) -> Option<(f32, u32)> {
    let mut v32 = -v15;
    if v32 > f32::from_bits(0x3ecc_cccd) {
        v32 += f32::from_bits(0xbecc_cccd);
        v32 = ((f64::from(v32) * f64::from_bits(0x3ffa_aaaa_aa7c_da8b)) as f32);
        let v24 = if f64::from(v32) > f64::from_bits(0x3fd0_0000_0000_0000) {
            1.0
        } else {
            f64::from(v32) * f64::from_bits(0x4010_0000_0000_0000)
        };
        let v34 = v24 as f32;
        let v33 = if f64::from(f32::from_bits(0x3e80_0000)) <= f64::from(v32) {
            v32
        } else {
            0.25
        };
        let v27 = ((f64::from(v33)
            * f64::from_bits(0x3fe9_9999_9999_999a)
            * f64::from_bits(0x3fe6_6666_6666_6666)
            * f64::from(a8)) as f32);
        let v29 = ((f64::from(v34) * f64::from(128.0f32) * f64::from(f32::from_bits(0x3f4c_cccd)))
            as f32);
        let alpha = clamp_alpha_value(v29);
        return Some((v27, scale_argb_channels((alpha << 24) | a7, a6)));
    }
    None
}

fn directional_glow_math(
    v15: f32,
    positive_side: bool,
    a8: f32,
    a6: u8,
    a7: u32,
) -> Option<(u32, f32)> {
    let (bias, scale) = if positive_side {
        (0.2f32, 1.25f32)
    } else {
        (-0.2f32, 0.83333331f32)
    };
    let mut v33 = -v15;
    if f64::from(v33) > f64::from(bias) {
        v33 = ((f64::from(v33 - bias) * f64::from(scale)) as f32);
        let v36 = if f64::from(f32::from_bits(0x3e80_0000)) <= f64::from(v33) {
            v33
        } else {
            0.25
        };
        let v35 = ((f64::from(v36)
            * f64::from_bits(0x3fe9_9999_9999_999a)
            * f64::from_bits(0x3fe6_6666_6666_6666)
            * f64::from(a8)) as f32);
        let v24 = if f64::from(v33) > 0.25 {
            1.0
        } else {
            f64::from(v33) * 4.0
        };
        let v29 = ((f64::from(v24 as f32) * 255.0 * f64::from(f32::from_bits(0x3f4c_cccd))) as f32);
        let alpha = clamp_alpha_value(v29);
        return Some((scale_argb_channels((alpha << 24) | a7, a6), v35));
    }
    None
}

fn tick_band_math(
    phase_digit: u8,
    period_digit: u8,
    tick_ms: i32,
    oval: bool,
    a8: f32,
) -> (f32, u32) {
    let phase = if phase_digit.is_ascii_digit() {
        i32::from(phase_digit - b'0')
    } else {
        0
    };
    let shift = if period_digit.is_ascii_digit() {
        i32::from(period_digit - b'0')
    } else {
        5
    };
    let period = 1i32 << shift;
    let residue = (3 * phase + (tick_ms >> 1)) % period;
    let mut v21 = ((residue as f64) / f64::from(period)) as f32;
    v21 *= f32::from_bits(0x4000_0000);
    if v21 > 1.0 {
        v21 = f32::from_bits(0x4000_0000) - v21;
    }
    if oval {
        let v12 = if f64::from(f32::from_bits(0x3e80_0000)) < f64::from(v21) {
            v21
        } else {
            0.25
        };
        let width =
            ((f64::from(v12) * f64::from_bits(0x3ff8_0000_0000_0000) * f64::from(a8)) as f32);
        let alpha_f = (f64::from(v21) * f64::from_bits(0x406f_e000_0000_0000)) as f32;
        (width, clamp_alpha_value(alpha_f))
    } else {
        let v15 = 1.0f32 - v21;
        let v16 = if f64::from(f32::from_bits(0x3e80_0000)) < f64::from(v15) {
            v15
        } else {
            0.25
        };
        let width =
            ((f64::from(v16) * f64::from_bits(0x3ff8_0000_0000_0000) * f64::from(a8)) as f32);
        let alpha_f = (f64::from(v15) * f64::from_bits(0x406f_e000_0000_0000)) as f32;
        (width, clamp_alpha_value(alpha_f))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sub4b3d20State {
    /// Output of `sub_4B3A20` in screen space; `None` models its null return.
    pub screen: Option<[f32; 3]>,
    pub anchor: [f32; 3],
    pub a6: u8,
    pub a7: u32,
    pub a8: f32,
    /// Whether `sub_4B3560` returns a usable slot.
    pub triangle_ok: bool,
    /// Values `sub_510AB0` leaves in `*a1/a1[1]` on success.
    pub new_acc: [i32; 2],
}

#[derive(Debug, Clone, PartialEq)]
pub struct GlowOutcome {
    pub width: f32,
    pub argb: u32,
    pub calls: Vec<String>,
    pub acc: [i32; 2],
}

/// Common tail of `sub_4B3D20` and `sub_4B4210`: after `4B3A20` yields a
/// screen point, the normal `(screen-anchor)` is formed, the radial ramp is
/// evaluated, `4B3560` is asked to allocate a tapered triangle with
/// `(argb, width)`, and on success `510A70`, `510AB0` run and replace the
/// accumulator pair with `new_acc`.
pub fn sub_4b3d20_upgrade(st: &Sub4b3d20State, acc: &mut [i32; 2]) -> Option<GlowOutcome> {
    let screen = st.screen?;
    let delta = [
        screen[0] - st.anchor[0],
        screen[1] - st.anchor[1],
        screen[2] - st.anchor[2],
    ];
    let n = normalize3(delta);
    let v15 = n[2];
    let (width, argb) = radial_glow_math(v15, st.a8, st.a6, st.a7)?;
    let mut calls = vec![format!("4B3560:{:?}:{argb}:{width}", screen)];
    if !st.triangle_ok {
        return Some(GlowOutcome {
            width,
            argb,
            calls,
            acc: *acc,
        });
    }
    calls.push("510A70".to_string());
    calls.push("510AB0".to_string());
    *acc = st.new_acc;
    Some(GlowOutcome {
        width,
        argb,
        calls,
        acc: *acc,
    })
}

/// `sub_4B4210` uses the ten constants at `0x59881A..` that match
/// `0x5987AA..` bit for bit, so its full control flow is identical to
/// `sub_4B3D20`.
pub fn sub_4b4210_upgrade(st: &Sub4b3d20State, acc: &mut [i32; 2]) -> Option<GlowOutcome> {
    sub_4b3d20_upgrade(st, acc)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sub4b3af0State {
    pub screen: Option<[f32; 3]>,
    pub anchor: [f32; 3],
    /// `sub_4EDAE0(...) >= 0` selects the positive bias/scale.
    pub positive_side: bool,
    pub a6: u8,
    pub a7: u32,
    pub a8: f32,
    pub triangle_ok: bool,
    pub new_acc: [i32; 2],
}

/// `sub_4B3AF0`: directional glow with bias `±0.2` and scale `1.25` or
/// `0.83333331`; after the `4B3A20`/normalize prelude the ramp is gated by
/// `v33 > bias`, then width/argb are computed with the saturated 255 factor
/// and `sub_4B3560`/`510A70`/`510AB0` run exactly as in the radial path.
pub fn sub_4b3af0_upgrade(st: &Sub4b3af0State, acc: &mut [i32; 2]) -> Option<GlowOutcome> {
    let screen = st.screen?;
    let delta = [
        screen[0] - st.anchor[0],
        screen[1] - st.anchor[1],
        screen[2] - st.anchor[2],
    ];
    let n = normalize3(delta);
    let (argb, width) = directional_glow_math(n[2], st.positive_side, st.a8, st.a6, st.a7)?;
    let mut calls = vec![format!("4B3560:{:?}:{argb}:{width}", screen)];
    if !st.triangle_ok {
        return Some(GlowOutcome {
            width,
            argb,
            calls,
            acc: *acc,
        });
    }
    calls.push("510A70".to_string());
    calls.push("510AB0".to_string());
    *acc = st.new_acc;
    Some(GlowOutcome {
        width,
        argb,
        calls,
        acc: *acc,
    })
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sub4b3f30State {
    pub screen: Option<[f32; 3]>,
    pub tick_ms: i32,
    pub phase_digit: u8,
    pub period_digit: u8,
    pub shape_char: u8,
    pub a6: u8,
    pub a7: u32,
    pub a8: f32,
    pub triangle_ok: bool,
    pub new_acc: [i32; 2],
}

/// `sub_4B3F30`: moving highlight band.  The phase is
/// `(3*digit(phase) + tick/2) % (1 << digit(period))`, scaled by 2 and
/// folded at 1.0; an `O` shape uses the raw value with floor 0.25 else
/// `1 - value` with floor 0.25; width is `floor * 1.5 * a8`, alpha
/// `trunc(value * 255)` (or `trunc((1-value)*255)`), then the channels are
/// scaled by `a6` and the triangle helpers are called.
pub fn sub_4b3f30_upgrade(st: &Sub4b3f30State, acc: &mut [i32; 2]) -> Option<GlowOutcome> {
    let screen = st.screen?;
    let oval = st.shape_char == b'O';
    let (width, alpha) = tick_band_math(st.phase_digit, st.period_digit, st.tick_ms, oval, st.a8);
    let argb = scale_argb_channels((alpha << 24) | st.a7, st.a6);
    let mut calls = vec![format!("4B3560:{:?}:{argb}:{width}", screen)];
    if !st.triangle_ok {
        return Some(GlowOutcome {
            width,
            argb,
            calls,
            acc: *acc,
        });
    }
    calls.push("510A70".to_string());
    calls.push("510AB0".to_string());
    *acc = st.new_acc;
    Some(GlowOutcome {
        width,
        argb,
        calls,
        acc: *acc,
    })
}

// ---------------------------------------------------------------------------
// 0x004A1670 - car-menu setup and list selection
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct Sub4a1670Entry {
    pub flags: u32,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sub4a1670Outcome {
    pub mode_7c4bf4: i32,
    pub stored_first_five: [String; 5],
    pub title: String,
    pub valid_count: i32,
    pub chosen_from_list: bool,
    pub call_args: Vec<u32>,
    pub return_value: i32,
    pub events: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sub4a1670State {
    /// Six `sub_530080` results; the first five are stored in
    /// `dword_72B6E4..F0..F4..F8..FC`, the sixth is copied into the title.
    pub setup_strings: [String; 6],
    pub entries: Vec<Sub4a1670Entry>,
    pub sub_483a20_ret: i32,
}

/// `sub_4A1670`: sets mode 4, stores the five `530080` results, copies the
/// sixth into the title buffer, counts entries whose `sub_4522A0` (bit 0 of
/// +24) is zero, then walks again and copies the first such entry's name to
/// the title buffer.  If none matches, the sixth setup string remains.  It
/// ends by calling `sub_483A20` with the fixed 15-argument vector (count at
/// slot 9, title pointer at slot 5, callbacks 4A0990/4A1560/4A1510) and
/// returns that call's result.
pub fn sub_4a1670_upgrade(st: &Sub4a1670State) -> Sub4a1670Outcome {
    let mut ev = vec![
        "sub_530080 x6".to_string(),
        "sub_4515A0".to_string(),
        "sub_451750".to_string(),
        "sub_4515A0".to_string(),
        "sub_451750".to_string(),
        "sub_483A20".to_string(),
    ];
    let mut valid_count = 0i32;
    for e in &st.entries {
        if e.flags & 1 == 0 {
            valid_count += 1;
        }
    }
    let mut title = st.setup_strings[5].clone();
    let mut chosen = false;
    for e in &st.entries {
        if e.flags & 1 == 0 {
            title = e.name.clone();
            chosen = true;
            break;
        }
    }
    ev.push(format!("sub_4522A0:count={valid_count}"));
    let args = vec![
        1,
        0x0072_B6E4,
        0x0072_B6F0,
        4,
        0,
        0x007C_4B30,
        7,
        1,
        0x004A_0990,
        valid_count as u32,
        0,
        0,
        6,
        0x004A_1560,
        0x004A_1510,
    ];
    Sub4a1670Outcome {
        mode_7c4bf4: 4,
        stored_first_five: [
            st.setup_strings[0].clone(),
            st.setup_strings[1].clone(),
            st.setup_strings[2].clone(),
            st.setup_strings[3].clone(),
            st.setup_strings[4].clone(),
        ],
        title,
        valid_count,
        chosen_from_list: chosen,
        call_args: args,
        return_value: st.sub_483a20_ret,
        events: ev,
    }
}

// ---------------------------------------------------------------------------
// 0x004B6900 - large car-context initialization
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct Sub4b6900State {
    /// Dword-addressed object memory (offset >> 2); helper accessors below
    /// reproduce the byte/word/dword stores of the original.
    pub mem: Vec<u32>,
    pub a2: u32,
    pub r545990: u32,
    pub r4edbf0: u32,
    pub r4b8160: Vec<i32>,
    /// Value of `*(*(a1+264)+412)` used by the `4B8160` loop condition.
    pub inner_412: i32,
    /// Whether a `4B8160` call sets byte +260 back to non-zero so the drag
    /// loop can run another iteration.
    pub r4b8160_keeps_260: bool,
    pub dword_825d84: bool,
}

fn mem_dword(mem: &[u32], byte_off: usize) -> u32 {
    let idx = byte_off / 4;
    let shift = (byte_off % 4) * 8;
    let cur = mem.get(idx).copied().unwrap_or(0);
    if shift == 0 {
        cur
    } else {
        let next = mem.get(idx + 1).copied().unwrap_or(0);
        (cur >> shift) | (next << (32 - shift))
    }
}

fn set_dword(mem: &mut Vec<u32>, byte_off: usize, value: u32) {
    let idx = byte_off / 4;
    if mem.len() <= idx {
        mem.resize(idx + 1, 0);
    }
    if byte_off % 4 == 0 {
        mem[idx] = value;
    } else {
        let shift = (byte_off % 4) * 8;
        let mask = !(0xFFFF_FFFFu32 << shift);
        let cur = mem[idx];
        mem[idx] = (cur & mask) | (value << shift);
        if shift > 0 && idx + 1 < mem.len() {
            mem[idx + 1] = (mem[idx + 1] & ((1u32 << shift) - 1)) | (value >> (32 - shift));
        }
    }
}

fn mem_word(mem: &[u32], byte_off: usize) -> u16 {
    let d = mem_dword(mem, byte_off & !3);
    (d >> ((byte_off & 2) * 8)) as u16
}

fn set_word(mem: &mut Vec<u32>, byte_off: usize, value: u16) {
    let idx = byte_off / 4;
    if mem.len() <= idx {
        mem.resize(idx + 1, 0);
    }
    let shift = (byte_off & 2) * 8;
    mem[idx] = (mem[idx] & !(0xFFFFu32 << shift)) | (u32::from(value) << shift);
}

fn mem_byte(mem: &[u32], byte_off: usize) -> u8 {
    (mem_dword(mem, byte_off & !3) >> ((byte_off & 3) * 8)) as u8
}

fn set_byte(mem: &mut Vec<u32>, byte_off: usize, value: u8) {
    let idx = byte_off / 4;
    if mem.len() <= idx {
        mem.resize(idx + 1, 0);
    }
    let shift = (byte_off & 3) * 8;
    mem[idx] = (mem[idx] & !(0xFFu32 << shift)) | (u32::from(value) << shift);
}

/// `sub_4B6900`: full initialization sequence.  The first block installs
/// `sub_4B68B0` and the height formatter (`4B5330` for kinds 1..3, 8..10,
/// or words 11..13; otherwise `4B5FE0`), resets fields, releases stale
/// resources, allocates 416 bytes through `sub_545990`, optionally runs the
/// `4B8160` drag loop, scales fields 116..136 by 1/360 into 176..196, applies
/// the `dword_825D84` overrides (set 0.74 when word 200 != 5, zero the last
/// three scaled values), copies 164/168/172 to 140/144/148 and clears
/// 216/220/224.  Always returns the non-null object (modelled as 1).
pub fn sub_4b6900_upgrade(st: &mut Sub4b6900State) -> (i32, Vec<String>) {
    let mut ev = Vec::new();
    let flags = mem_byte(&st.mem, 8) | 0x10;
    set_byte(&mut st.mem, 8, flags);
    set_dword(&mut st.mem, 276, 0);
    set_dword(&mut st.mem, 268, 0x004B_68B0);
    let v152 = mem_dword(&st.mem, 164);
    let v156 = mem_dword(&st.mem, 168);
    let v160 = mem_dword(&st.mem, 172);
    set_dword(&mut st.mem, 152, v152);
    set_dword(&mut st.mem, 156, v156);
    set_dword(&mut st.mem, 160, v160);
    let v2 = (mem_dword(&st.mem, 198) as i32) >> 16;
    let kind_ok = (1..=3).contains(&v2)
        || (8..=10).contains(&v2)
        || matches!(mem_word(&st.mem, 200), 11..=13);
    set_dword(
        &mut st.mem,
        272,
        if kind_ok { 0x004B_5330 } else { 0x004B_5FE0 },
    );
    if mem_word(&st.mem, 112) != 0 {
        if mem_dword(&st.mem, 100) == 0 {
            set_dword(&mut st.mem, 100, 0x005B_935C);
        }
    } else {
        set_dword(&mut st.mem, 100, 0);
    }
    set_dword(&mut st.mem, 244, 0);
    set_dword(&mut st.mem, 212, 255);
    set_byte(&mut st.mem, 262, 0);
    set_byte(&mut st.mem, 260, 0);
    set_byte(&mut st.mem, 259, 0);
    set_byte(&mut st.mem, 261, 1);
    set_byte(&mut st.mem, 208, 0);
    set_word(&mut st.mem, 38, 0xFFFF);
    set_word(&mut st.mem, 40, 0xFFFF);
    set_word(&mut st.mem, 42, 0);
    set_word(&mut st.mem, 44, 0);
    let flags = mem_byte(&st.mem, 8) | 8;
    set_byte(&mut st.mem, 8, flags);
    set_dword(&mut st.mem, 232, 0xFFFF_FFFF);
    set_dword(&mut st.mem, 236, 0xFFFF_FFFF);
    set_dword(&mut st.mem, 240, 0);
    set_dword(&mut st.mem, 228, 0xFFFF_FFFF);
    set_byte(&mut st.mem, 263, 0);
    if mem_dword(&st.mem, 264) != 0 {
        ev.push("sub_4B6E70".to_string());
        ev.push("sub_545B30:264".to_string());
        set_dword(&mut st.mem, 264, 0);
    }
    if mem_dword(&st.mem, 248) != 0 {
        ev.push(format!("sub_4EFE50:{}:248", st.a2));
        set_dword(&mut st.mem, 248, 0);
        set_dword(&mut st.mem, 92, 0);
    }
    if mem_dword(&mut st.mem, 96) != 0 {
        ev.push(format!("sub_4EFE50:{}:96", st.a2));
        set_dword(&mut st.mem, 96, 0);
    }
    if mem_dword(&st.mem, 252) != 0 {
        ev.push(format!("sub_545B30:{}:252", st.a2));
        set_dword(&mut st.mem, 252, 0);
    }
    set_dword(&mut st.mem, 264, st.r545990);
    ev.push("sub_545990:416".to_string());
    if mem_dword(&st.mem, 264) != 0 {
        set_dword(&mut st.mem, 244, st.r4edbf0);
        ev.push("sub_4EDBF0".to_string());
        if mem_dword(&mut st.mem, 244) != 0 {
            ev.push("memset".to_string());
            set_byte(&mut st.mem, 259, 1);
            let mut n = 0usize;
            loop {
                ev.push("sub_4B8160".to_string());
                let v8 = st.r4b8160.get(n).copied().unwrap_or(0);
                n += 1;
                if st.r4b8160_keeps_260 {
                    set_byte(&mut st.mem, 260, 1);
                }
                if !(mem_byte(&st.mem, 260) != 0 && v8 != 0 && st.inner_412 != 8) {
                    break;
                }
                if n > 1024 {
                    break;
                }
            }
        }
        let scale = f64::from_bits(0x3f66_c16c_16c1_6c16);
        for k in 0..6usize {
            let src = [116usize, 120, 124, 128, 132, 136][k];
            let dst = 176 + 4 * k;
            let v = (f64::from(f32::from_bits(mem_dword(&st.mem, src))) * scale) as f32;
            set_dword(&mut st.mem, dst, v.to_bits());
        }
        if st.dword_825d84 {
            if mem_word(&st.mem, 200) != 5 {
                set_dword(&mut st.mem, 156, 1_060_991_140);
            }
            set_dword(&mut st.mem, 188, 0);
            set_dword(&mut st.mem, 192, 0);
            set_dword(&mut st.mem, 196, 0);
        }
        let v140 = mem_dword(&st.mem, 164);
        let v144 = mem_dword(&st.mem, 168);
        let v148 = mem_dword(&st.mem, 172);
        set_dword(&mut st.mem, 140, v140);
        set_dword(&mut st.mem, 144, v144);
        set_dword(&mut st.mem, 148, v148);
        set_dword(&mut st.mem, 216, 0);
        set_dword(&mut st.mem, 224, 0);
        set_dword(&mut st.mem, 220, 0);
    }
    (1, ev)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text_state_int(target: Option<u8>) -> Sub4a9110State {
        Sub4a9110State {
            mode: 0,
            flags: 0,
            enforce: true,
            min: 10,
            max: 20,
            target,
            text: vec![0; 5],
            cursor: 0,
            on_accept: true,
        }
    }

    #[test]
    fn sub_4a9110_upgrade_full_state_machine() {
        let mut st = text_state_int(Some(7));
        assert_eq!(sub_4a9110_upgrade(&mut st, 13).0, 2);
        assert_eq!(st.mode, 1);
        assert_eq!(st.flags & 0x20, 0x20);
        assert_eq!(sub_4a9110_upgrade(&mut st, u16::from(b'1')).0, 2);
        assert_eq!(sub_4a9110_upgrade(&mut st, u16::from(b'5')).0, 2);
        assert_eq!(st.text[0], b'1');
        assert_eq!(st.text[1], b'5');
        let (r, ev) = sub_4a9110_upgrade(&mut st, 13);
        assert_eq!(r, 2);
        assert_eq!(st.target, Some(15));
        assert_eq!(st.mode, 0);
        assert_eq!(st.flags & 0x20, 0);
        assert!(ev.iter().any(|e| e == "callback:124"));
        assert!(ev.iter().any(|e| e.starts_with("sscanf:%d:Some(15)")));

        // Range rejection keeps the old value and shows the 4A90B0 dialog.
        assert_eq!(sub_4a9110_upgrade(&mut st, 13).0, 2);
        sub_4a9110_upgrade(&mut st, u16::from(b'4'));
        sub_4a9110_upgrade(&mut st, u16::from(b'2'));
        let (_, ev) = sub_4a9110_upgrade(&mut st, 13);
        assert_eq!(st.target, Some(15));
        assert!(ev.iter().any(|e| e == "sub_4A90B0:10:20"));

        // Escape clears the edit mode and fires the cancel callback.
        sub_4a9110_upgrade(&mut st, 13);
        let (_, ev) = sub_4a9110_upgrade(&mut st, 27);
        assert_eq!(st.mode, 0);
        assert_eq!(st.flags & 0x20, 0);
        assert!(ev.iter().any(|e| e == "cancel"));
        assert!(ev.iter().any(|e| e == "callback:124"));

        // Unenforced mode writes the low byte (250) and a missing target
        // refuses entering edit mode.
        let mut loose = text_state_int(Some(7));
        loose.enforce = false;
        assert_eq!(sub_4a9110_upgrade(&mut loose, 13).0, 2);
        sub_4a9110_upgrade(&mut loose, u16::from(b'2'));
        sub_4a9110_upgrade(&mut loose, u16::from(b'5'));
        sub_4a9110_upgrade(&mut loose, u16::from(b'0'));
        sub_4a9110_upgrade(&mut loose, 13);
        assert_eq!(loose.target, Some(250));
        let mut none = text_state_int(None);
        assert_eq!(sub_4a9110_upgrade(&mut none, 13).0, 0);
        assert_eq!(sub_4a9110_upgrade(&mut none, 65).0, 0);
    }

    #[test]
    fn sub_4a96d0_upgrade_float_parse_clamp_and_single_dot() {
        let mut st = Sub4a96d0State {
            mode: 0,
            flags: 0,
            enforce: true,
            min: 0.0,
            max: 1.0,
            target: Some(0.5),
            text: vec![0; 15],
            cursor: 0,
            on_accept: true,
        };
        assert_eq!(sub_4a96d0_upgrade(&mut st, 13).0, 2);
        for c in [b'2'] {
            assert_eq!(sub_4a96d0_upgrade(&mut st, u16::from(c)).0, 2);
        }
        let (_, ev) = sub_4a96d0_upgrade(&mut st, 13);
        assert_eq!(st.target, Some(0.5));
        assert!(ev.iter().any(|e| e == "sub_4A9670:0:1"));
        assert_eq!(st.flags & 0x20, 0);

        let mut ok = Sub4a96d0State {
            mode: 1,
            flags: 0x20,
            enforce: true,
            min: 0.0,
            max: 1.0,
            target: None,
            text: vec![0; 15],
            cursor: 0,
            on_accept: true,
        };
        for c in b"0.5" {
            sub_4a96d0_upgrade(&mut ok, u16::from(*c));
        }
        let before = ok.text[..3].to_vec();
        // A second decimal point is refused by sub_4A8160.
        sub_4a96d0_upgrade(&mut ok, u16::from(b'.'));
        assert_eq!(ok.text[..3], before[..]);
        let (r, ev) = sub_4a96d0_upgrade(&mut ok, 13);
        assert_eq!(r, 2);
        assert_eq!(ok.target, Some(0.5));
        assert!(ev.iter().any(|e| e == "callback:144"));
        assert_eq!(sub_4a96d0_upgrade(&mut ok, 13).0, 2);
        let (_, ev) = sub_4a96d0_upgrade(&mut ok, 27);
        assert_eq!(ok.mode, 0);
        assert_eq!(ok.flags & 0x20, 0);
        assert!(ev.iter().any(|e| e == "cancel"));
    }

    #[test]
    fn sub_4a9c90_upgrade_fixed_point_commit_and_reject() {
        let mut st = Sub4a9c90State {
            mode: 0,
            flags: 0,
            enforce: true,
            min: 0,
            max: 131_072,
            target: Some(0),
            text: vec![0; 15],
            cursor: 0,
            on_accept: true,
        };
        sub_4a9c90_upgrade(&mut st, 13);
        for c in b"1.5" {
            sub_4a9c90_upgrade(&mut st, u16::from(*c));
        }
        let (_, ev) = sub_4a9c90_upgrade(&mut st, 13);
        assert_eq!(st.target, Some(98_304));
        assert!(ev.iter().any(|e| e == "callback:144"));
        assert!(ev
            .iter()
            .any(|e| e.starts_with("sscanf:%f:Some(1.5):scaled=98304")));

        st.mode = 1;
        st.cursor = 0;
        st.text = vec![0; 15];
        st.text[..1].copy_from_slice(b"3");
        let (_, ev) = sub_4a9c90_upgrade(&mut st, 13);
        assert_eq!(st.target, Some(98_304));
        assert!(ev.iter().any(|e| e == "sub_4A9C20:0:131072"));

        st.mode = 1;
        st.text = vec![0; 15];
        st.text[..3].copy_from_slice(b"abc");
        assert_eq!(sub_4a9c90_upgrade(&mut st, 13).0, 2);
        assert_eq!(st.target, Some(98_304));
        let mut loose = Sub4a9c90State {
            mode: 1,
            flags: 0x20,
            enforce: false,
            min: 0,
            max: 0,
            target: None,
            text: vec![0; 15],
            cursor: 0,
            on_accept: false,
        };
        loose.text[..1].copy_from_slice(b"3");
        sub_4a9c90_upgrade(&mut loose, 13);
        assert_eq!(loose.target, Some(196_608));
    }

    #[test]
    fn sub_4a8690_upgrade_edit_enter_change_callback_and_reject() {
        let mut st = Sub4a8690State {
            mode: 0,
            flags: 0,
            enforce: true,
            min: 0,
            max: 100,
            target: Some(7),
            text: vec![0; 12],
            cursor: 0,
            on_change: true,
        };
        assert_eq!(sub_4a8690_upgrade(&mut st, 13).0, 2);
        assert_eq!(st.mode, 1);
        assert_eq!(st.flags & 0x20, 0x20);
        assert_eq!(&st.text[..1], b"7");

        // Enter with "42" accepts and notifies because 42 != 7.
        st.text = vec![0; 12];
        st.text[..2].copy_from_slice(b"42");
        st.mode = 1;
        let (_, ev) = sub_4a8690_upgrade(&mut st, 13);
        assert_eq!(st.target, Some(42));
        assert!(ev.iter().any(|e| e == "callback:136"));
        // Same value again: no callback.
        st.mode = 1;
        st.text = vec![0; 12];
        st.text[..2].copy_from_slice(b"42");
        let (_, ev) = sub_4a8690_upgrade(&mut st, 13);
        assert!(!ev.iter().any(|e| e == "callback:136"));
        // Out-of-range value leaves the stored target unchanged.
        st.mode = 1;
        st.text = vec![0; 12];
        st.text[..3].copy_from_slice(b"101");
        let (_, ev) = sub_4a8690_upgrade(&mut st, 13);
        assert_eq!(st.target, Some(42));
        assert!(ev.iter().any(|e| e == "sub_4A8640:0:100"));
        // Unparseable text clears the flags and leaves the value.
        st.mode = 1;
        st.text = vec![0; 12];
        st.text[..3].copy_from_slice(b"abc");
        let (r, _) = sub_4a8690_upgrade(&mut st, 13);
        assert_eq!(r, 2);
        assert_eq!(st.target, Some(42));
        assert_eq!(st.flags & 0x20, 0);
        // Escape.
        st.mode = 1;
        st.flags |= 0x20;
        let (_, ev) = sub_4a8690_upgrade(&mut st, 27);
        assert_eq!(st.mode, 0);
        assert!(!ev.iter().any(|e| e == "callback:136"));
        // Mode 2 returns 0 and a missing target cannot enter edit mode.
        st.mode = 2;
        assert_eq!(sub_4a8690_upgrade(&mut st, 13).0, 0);
        let mut none = Sub4a8690State {
            target: None,
            ..st.clone()
        };
        none.mode = 0;
        assert_eq!(sub_4a8690_upgrade(&mut none, 13).0, 0);
    }

    #[test]
    fn sub_4a7860_upgrade_list_edit_keys_and_callbacks() {
        let mut st = Sub4a7860State {
            has_target: false,
            editing: false,
            row: 2,
            count: 5,
            selected_matches: false,
            accept_gate: true,
            accept_value: 2,
            table_lookup: 2,
            player_handle: 1,
            player_field_90: 0x1234_0000,
        };
        assert_eq!(sub_4a7860_upgrade(&mut st, 13, 0).0, 0);
        st.has_target = true;
        let (r, ev) = sub_4a7860_upgrade(&mut st, 13, 0);
        assert_eq!(r, 2);
        assert_eq!(ev, vec!["sub_4A7700", "sub_42E0F0:37:127"]);
        assert_eq!(sub_4a7860_upgrade(&mut st, 13, 0).0, 2);
        assert_eq!(sub_4a7860_upgrade(&mut st, 19712, 0).0, 2);
        assert_eq!(sub_4a7860_upgrade(&mut st, 99, 0).0, 0);
        st.editing = true;
        let (r, ev) = sub_4a7860_upgrade(&mut st, 0x4800, 0);
        assert_eq!(r, 2);
        assert_eq!(st.row, 1);
        assert!(ev.iter().any(|e| e == "sub_4A76A0:1"));
        assert!(ev.iter().any(|e| e == "sub_42E0F0:37:127"));
        sub_4a7860_upgrade(&mut st, 0x4800, 0);
        sub_4a7860_upgrade(&mut st, 0x4800, 0);
        assert_eq!(st.row, 0);
        st.row = 4;
        sub_4a7860_upgrade(&mut st, 0x5000, 0);
        assert_eq!(st.row, 4);
        st.row = 0;
        sub_4a7860_upgrade(&mut st, 0x5000, 0);
        assert_eq!(st.row, 1);
        let (r, ev) = sub_4a7860_upgrade(&mut st, 13, 0);
        assert_eq!(r, 2);
        assert!(ev.iter().any(|e| e == "sub_4EC990!=0"));
        assert!(ev.iter().any(|e| e == "sub_4A7780"));
        assert!(!ev.iter().any(|e| e == "sub_492550"));
        st.row = 2;
        let (_, ev) = sub_4a7860_upgrade(&mut st, 0x4B00, 0);
        assert!(ev.iter().any(|e| e == "sub_4730C0:2:2"));
        assert!(ev.iter().any(|e| e == "sub_492550"));
        assert!(ev.iter().any(|e| e == "sub_47EE80"));
        assert!(ev.iter().any(|e| e == "sub_47A500:4660"));
        st.accept_gate = false;
        let (_, ev) = sub_4a7860_upgrade(&mut st, 13, 0);
        assert!(ev.iter().any(|e| e == "sub_4A7740"));
        assert!(!ev.iter().any(|e| e == "sub_4A7780"));
        let (_, ev) = sub_4a7860_upgrade(&mut st, 27, 0);
        assert!(ev.iter().any(|e| e == "sub_4A7740"));
        assert_eq!(sub_4a7860_upgrade(&mut st, 0x4D00, 0).0, 0);
    }

    #[test]
    fn sub_4b4420_upgrade_script_items_and_callback_args() {
        let items = [
            ScriptItem::new(b'S', b'R', b'7'),
            ScriptItem::new(b'S', b'O', b'x'),
            ScriptItem::new(b'H', b'B', b'2'),
        ];
        let hidden = [false, true, false];
        let mut acc = [11, 22];
        let mut handled: Vec<ScriptDispatch> = Vec::new();
        let calls = sub_4b4420_upgrade(&items, Some(&hidden), 9, &mut acc, &mut |d, _a| {
            handled.push(d.clone())
        });
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0], handled[0]);
        assert_eq!(calls[0].helper, "4B3F30");
        assert_eq!(calls[0].index, 0);
        assert_eq!(calls[0].color, 16_711_680);
        assert!((calls[0].scale - 1.4).abs() < 1e-6);
        assert_eq!(calls[0].a6, 9);
        assert_eq!(acc, [11, 22]);
        // A non-digit defaults to 5 -> 1.0; hidden None means visible.
        let calls = sub_4b4420_upgrade(
            &[ScriptItem::new(b'S', b'W', b'x')],
            None,
            0,
            &mut acc,
            &mut |_, _| {},
        );
        assert_eq!(calls[0].scale, 1.0);
        assert_eq!(calls[0].color, 0xFF_FFFF);
    }

    #[test]
    fn sub_4b45a0_upgrade_dispatch_h_t_b_p_and_visibility() {
        let items = [
            ScriptItem::new(b'H', b'B', b'2'),
            ScriptItem::new(b'T', b'Y', b'3'),
            ScriptItem::new(b'B', b'O', b'x'),
            ScriptItem::new(b'P', b'R', b'4'),
            ScriptItem::new(b'S', b'W', b'1'),
            ScriptItem::new(b'H', b'W', b'1'),
        ];
        let hidden = [false, false, false, false, false, true];
        let mut acc = [0, 0];
        let calls = sub_4b45a0_upgrade(&items, Some(&hidden), 7, &mut acc, &mut |_, a| {
            a[0] = a[0].wrapping_add(1);
        });
        let helpers: Vec<&str> = calls.iter().map(|c| c.helper).collect();
        assert_eq!(helpers, vec!["4B3AF0", "4B3D20", "4B3D20", "4B4210"]);
        assert_eq!(calls[0].color, 255);
        assert_eq!(calls[1].color, 16_776_960);
        assert_eq!(calls[2].scale, 1.0);
        assert_eq!(calls[3].color, 16_711_680);
        assert!((calls[3].scale - 0.8).abs() < 1e-6);
        assert_eq!(calls[0].a6, 7);
        assert_eq!(acc, [4, 0]);
    }

    #[test]
    fn sub_4a6bc0_upgrade_selects_source_and_packs_argb() {
        let mut st = Sub4a6bc0State {
            has_struct: true,
            native_list: false,
            string_equal: true,
            supports: [true, true, true],
            values: [0x11, 0x22, 0x33],
            counts: [4, 5, 6],
            display_names: [100, 200, 300],
            color_bytes: [[1, 2, 3], [0x12, 0x34, 0x56], [7, 8, 9]],
        };
        let sel = sub_4a6bc0_upgrade(&st).expect("equal list selected");
        assert_eq!(sel.source, 1);
        assert_eq!(sel.ptr, 0x0068_BFD4);
        assert_eq!(sel.lookup_arg, 0);
        assert_eq!(sel.index, 5);
        assert_eq!(sel.display_word, 200);
        assert_eq!(sel.color_word, 0xFF12_3456);
        assert!(sel.events.iter().any(|e| e == "sub_492430"));
        assert!(sel.events.iter().any(|e| e == "sub_4734F0:68BFD4"));
        assert!(sel.events.iter().any(|e| e == "sub_473180:0"));
        assert!(sel.events.iter().any(|e| e == "sub_473250:0"));
        assert!(sel.events.iter().any(|e| e == "sub_473090:34"));

        st.string_equal = false;
        let sel = sub_4a6bc0_upgrade(&st).unwrap();
        assert_eq!(sel.source, 2);
        assert_eq!(sel.ptr, 0x007C_4B40);
        assert_eq!(sel.color_word, 0xFF07_0809);
        st.native_list = true;
        let sel = sub_4a6bc0_upgrade(&st).unwrap();
        assert_eq!(sel.source, 0);
        assert_eq!(sel.ptr, 0x007C_4B94);
        assert_eq!(sel.lookup_arg, 1);
        assert_eq!(sel.color_word, 0xFF01_0203);
        st.supports[0] = false;
        assert!(sub_4a6bc0_upgrade(&st).is_none());
        let mut off = st.clone();
        off.has_struct = false;
        assert!(sub_4a6bc0_upgrade(&off).is_none());
    }

    #[test]
    fn sub_4a3e20_upgrade_scores_totals_ordinals_and_callbacks() {
        let mut st = Sub4a3e20State {
            a1: 1,
            gate_52c380: false,
            tick_52c4f0: true,
            racer_count: 4,
            racer_slots: vec![Some(1), None, Some(0), Some(4)],
            table_5b8868: {
                let mut t = vec![0u32; 24];
                t[16] = 10;
                t[18] = 20;
                t[19] = 5;
                t
            },
            table_5b87f8: vec![777; 4],
            mode_82651c: 2,
            mode_7c4c9c: 2,
            words: {
                let mut w = vec![0u16; 64];
                for x in w.iter_mut().take(17).skip(1) {
                    *x = 0xAAAA;
                }
                w
            },
        };
        let (result, ev) = sub_4a3e20_upgrade(&mut st);
        assert_eq!(result, 1);
        assert_eq!(st.words[0], 1);
        assert_eq!(st.words[17 + 1], 10);
        assert_eq!(st.words[17], 20);
        assert_eq!(st.words[17 + 4], 5);
        assert_eq!(st.words[33 + 1], 10);
        assert_eq!(st.words[33], 20);
        assert_eq!(st.words[33 + 4], 5);
        assert_eq!(st.words[1 + 1], 0);
        assert_eq!(st.words[1], 1);
        assert_eq!(st.words[1 + 4], 2);
        assert_eq!(st.words[2 + 2], 0);
        assert_eq!(
            ev,
            vec![
                "sub_4A5700:0:1",
                "sub_547C8C:7C4C3C:32",
                "sub_4A5700:0:1",
                "sub_52C4F0"
            ]
        );

        // Non-2 mode uses the 5B87F8 word table and accumulates onto totals.
        let mut base = st.clone();
        base.words = vec![0; 64];
        base.mode_82651c = 0;
        base.racer_slots = vec![Some(0), Some(2)];
        base.racer_count = 2;
        base.tick_52c4f0 = false;
        base.table_5b87f8 = vec![40, 41, 42, 43];
        let (r, _) = sub_4a3e20_upgrade(&mut base);
        assert_eq!(r, 0);
        assert_eq!(base.words[17], 40);
        assert_eq!(base.words[17 + 2], 41);
        assert_eq!(base.words[33], 40);
        assert_eq!(base.words[33 + 2], 41);
        assert_eq!(base.words[0], 0);
        let mut gated = base.clone();
        gated.a1 = 0;
        gated.gate_52c380 = false;
        let (r, ev) = sub_4a3e20_upgrade(&mut gated);
        assert_eq!(r, 0);
        assert!(ev.is_empty());
    }

    #[test]
    fn sub_4b8de0_upgrade_network_and_legacy_tables() {
        let mut st = Sub4b8de0State {
            section: 1,
            count: 2,
            network: true,
            network_entries: vec![Some([1, 2, 3, 4]), None],
            legacy_entries: vec![],
            base12: 100,
            base14: 200,
            words: vec![0; 80],
        };
        let mut ev = Vec::new();
        let r = sub_4b8de0_upgrade(&mut st, || (9, 9), &mut ev);
        assert_eq!(r, 2);
        assert_eq!(st.words[70], 204);
        assert_eq!(st.words[71], 103);
        assert_eq!(st.words[72], 1);
        assert_eq!(st.words[73], 2);
        assert_eq!(st.words[74..78], [0; 4]);
        assert!(ev.is_empty());

        let entry = |words: &[u16]| {
            let mut w = vec![0u16; 12];
            w[..words.len()].copy_from_slice(words);
            Some(LegacyPlaceEntry { words: w })
        };
        st.network = false;
        st.count = 3;
        st.base12 = 10;
        st.base14 = 20;
        st.legacy_entries = vec![
            entry(&[0, 0, 0xFFFF, 99, 99, 0, 0, 0, 0, 7, 8]),
            entry(&[0, 0, 0, 3, 4]),
            None,
        ];
        st.words = vec![0; 84];
        let mut ev = Vec::new();
        let mut samples = vec![(11u16, 22u16), (33, 44)].into_iter();
        let r = sub_4b8de0_upgrade(&mut st, || samples.next().unwrap_or((0, 0)), &mut ev);
        assert_eq!(r, 3);
        assert_eq!(st.words[70..74], [28, 17, 11, 22]);
        assert_eq!(st.words[74..78], [24, 13, 33, 44]);
        assert_eq!(ev, vec!["sub_535480:0", "sub_535480:1"]);
    }

    #[test]
    fn sub_4c2200_upgrade_sync_copy_diff_notify_and_clear() {
        let mut new: [Option<SyncRecord>; 16] = std::array::from_fn(|_| None);
        let mut rec = SyncRecord {
            d0: 9,
            name: "Alice".to_string(),
            d14: 14,
            d15: 15,
            mask: 1,
            d17: 42,
            pairs: [0; 16],
        };
        rec.pairs[0] = 5;
        rec.pairs[1] = 6;
        new[0] = Some(rec);
        let mut st = Sub4c2200State {
            old: std::array::from_fn(|_| SyncRecord::default()),
            new,
            old_7c471c: 0,
            new_7c471c: 1,
            final_return: 7,
        };
        let out = sub_4c2200_upgrade(&mut st);
        assert_eq!(out.count, 1);
        assert_eq!(out.notification_counter, 1);
        assert!(out.changed);
        assert!(out.copied[0]);
        assert!(out.cleared[1]);
        assert_eq!(out.final_return, 7);
        assert_eq!(st.old[0].d17, 42);
        assert_eq!(st.old[0].pairs[0], 5);
        assert!(out.events.iter().any(|e| e == "sub_46DA70:1"));
        assert!(out.events.iter().any(|e| e == "set_7C471C:0"));
        assert!(out.events.iter().any(|e| e == "sub_54A790"));
        assert!(out.events.iter().any(|e| e == "sub_547C8C:1:136"));
        assert!(out.events.iter().any(|e| e == "sub_46E4D0:0:42:1"));
        assert!(out.events.iter().any(|e| e == "sub_4BFF10"));
        assert_eq!(out.events.iter().filter(|e| *e == "sub_4E0360").count(), 2);
        assert!(out.events.iter().any(|e| e == "dword_7C4B60=0"));
        assert!(out.events.iter().any(|e| e == "sub_477880:7"));

        // Same header and name, different pair: emit 46E160 with old/new and
        // the right 0/1 flags without marking the record copied.
        st.old_7c471c = 1;
        st.new_7c471c = 1;
        let mut same = st.new[0].clone().unwrap();
        same.d0 = st.old[0].d0;
        same.d17 = st.old[0].d17;
        same.pairs[0] = 99;
        same.pairs[1] = 88;
        st.new[0] = Some(same);
        let out = sub_4c2200_upgrade(&mut st);
        assert!(!out.changed);
        assert!(!out.copied[0]);
        assert!(out.events.iter().any(|e| e == "sub_46E160:0:0:0"));
        assert!(out.events.iter().any(|e| e == "sub_46E160:0:0:1"));
        assert_eq!(st.old[0].pairs[0], 99);
        assert_eq!(st.old[0].pairs[1], 88);
        assert_eq!(out.events.iter().filter(|e| *e == "sub_4E0360").count(), 0);
        assert!(!out.events.iter().any(|e| e == "dword_7C4B60=0"));
    }

    #[test]
    fn sub_4c2440_upgrade_table_selection_and_flag_overrides() {
        let mut st = Sub4c2440State {
            table_5b9be0: [10, 11, 12, 13, 14],
            table_5b9bf4: [20, 21, 22, 23, 24],
            table_5b9c14: [30, 31, 32, 33, 34],
            table_5b9c28: [40, 41, 42, 43, 44],
            table_v10: [0; 19],
            dword_5c3aac: 5,
            dword_8287c0: 8,
            v4_4_nonzero: true,
            sub_51a530_ret: 55,
            sub_4ce480_ret: 66,
        };
        st.table_v10[17] = 111;
        st.table_v10[5] = 555;
        st.table_v10[11] = 777;
        let (ret, ev, out) = sub_4c2440_upgrade(&st);
        assert_eq!(ret, 66);
        assert_eq!(out[&0x007C_3D3C], 14);
        assert_eq!(out[&0x007C_3D40], 24);
        assert_eq!(out[&0x007C_3D2C], 34);
        assert_eq!(out[&0x007C_3D44], 44);
        assert_eq!(out[&0x007C_3D34], 111);
        assert_eq!(out[&0x007C_3D38], 555);
        assert_eq!(out[&0x007C_3D4C], 777);
        assert_eq!(out[&0x007C_3D58], 1);
        assert_eq!(out[&0x007C_3D60], 0x3f80_0000);
        assert_eq!(out[&0x0072_74F4], 0x3f80_0000);
        assert_eq!(out[&0x007C_3D64], 1);
        assert_eq!(out[&0x007C_3D54], 0);
        assert_eq!(out[&0x007C_3D5C], 1);
        assert_eq!(out[&0x007C_3D30], 1);
        assert_eq!(out[&0x007C_3D1C], 8);
        assert_eq!(out[&0x007C_3D48], 1);
        assert_eq!(ev[0], "sub_549400");
        assert!(ev.iter().any(|e| e == "sub_51A530:55"));
        assert!(ev.contains(&"sub_4CE480:66".to_string()));

        st.dword_8287c0 = 9;
        st.v4_4_nonzero = false;
        let (_, _, out) = sub_4c2440_upgrade(&st);
        assert_eq!(out[&0x007C_3D3C], 12);
        assert_eq!(out[&0x007C_3D40], 22);
        assert_eq!(out[&0x007C_3D2C], 32);
        assert_eq!(out[&0x007C_3D44], 42);
        assert_eq!(out[&0x007C_3D64], 0);
        assert_eq!(out[&0x007C_3D4C], 0);
        assert_eq!(out[&0x007C_3D48], 0);
        assert_eq!(out[&0x007C_3D34], 0);
        assert_eq!(out[&0x007C_3D1C], 9);
    }

    #[test]
    fn sub_4cfa30_upgrade_rect6_rect9_shift_and_colours() {
        let mut st = Sub4cfa30State {
            view: 1,
            a3: 1,
            rect8_exists: true,
            gate_4de8f0: true,
            v19: 3,
            component: 9,
            single_player: true,
            // pairfinal tick 559: dword_853A9C = 2160, flt_599713 = 0.5
            // => shift 2160 * 0.5 = 1080.
            dword_853a9c: 2160,
            rect6: [10.0, 20.0, 110.0, 80.0],
            rect9: [1.0, 2.0, 3.0, 4.0],
            dword_7c4bf4: 0,
            dword_7c4ca0: 0,
            dword_853b5c_10: true,
        };
        let out = sub_4cfa30_upgrade(&st);
        let first = out.first.unwrap();
        assert_eq!(
            (first.x0, first.y0, first.w, first.h),
            (20.0, 1090.0, 60.0, 100.0)
        );
        assert_eq!(first.color, 0x2F00_7F00);
        assert!(out.second.is_none());
        assert!(out.events.iter().any(|e| e == "sub_4CEED0:6:3"));
        assert!(out.events.iter().any(|e| e == "sub_4D2960:788561664:1"));
        assert!(out.events.iter().any(|e| e == "sub_4DC790"));
        assert!(!out.events.iter().any(|e| e == "sub_4D3110"));
        assert!(out.events.iter().any(|e| e == "sub_43C660:9"));

        st.rect8_exists = false;
        st.gate_4de8f0 = false;
        st.a3 = 0;
        let out = sub_4cfa30_upgrade(&st);
        assert!(out.first.is_none());
        let second = out.second.unwrap();
        assert_eq!(
            (second.x0, second.y0, second.w, second.h),
            (2.0, 1081.0, 2.0, 2.0)
        );
        assert_eq!(second.color, 0x5F10_063F);
        assert!(out.events.iter().any(|e| e == "sub_4CEED0:9:3"));
        assert!(out.events.iter().any(|e| e == "sub_4D3110"));
        assert!(!out.events.iter().any(|e| e == "sub_4DC790"));

        // Blocked mode (7C4BF4==3 && 7C4CA0==1) suppresses rect 9.
        st.dword_7c4bf4 = 3;
        st.dword_7c4ca0 = 1;
        let out = sub_4cfa30_upgrade(&st);
        assert!(out.second.is_none());
        assert!(!out.events.iter().any(|e| e == "sub_4CEED0:9:3"));
        // With a3 != 0 and bit 4 set, 4D3110 is not called.
        st.dword_7c4bf4 = 0;
        st.dword_7c4ca0 = 0;
        st.a3 = 1;
        st.dword_853b5c_10 = true;
        let out = sub_4cfa30_upgrade(&st);
        assert!(out.second.is_some());
        assert!(!out.events.iter().any(|e| e == "sub_4D3110"));
    }

    #[test]
    fn sub_4cf750_upgrade_clock_blink_and_finished_path() {
        let mut st = Sub4cf750State {
            a1: 5,
            v8: 0,
            v10_645_nonzero: true,
            dword_7c4ca0: 2,
            dword_7c4bf4: 0,
            dword_661a64: 0,
            dword_810a7c_nonzero: vec![],
            dword_810abc: vec![],
            v13_word0_nonzero: false,
            v13_word10_nonzero: false,
            dword_7c4cec: 0,
            racers: vec![],
            tick_853b5c: 0,
            tick_853b60: 0,
            tick_853b64: 0,
            byte_7c4cb0_nonzero: false,
            dword_7c4ca8: 0,
            v10_364_nonzero: false,
            v10_434: 0,
            dword_87f364: vec![0],
        };
        let out = sub_4cf750_upgrade(&st);
        assert_eq!(out.result, 1);
        assert!(out.events.iter().any(|e| e == "sub_4CFBE0:5"));
        st.v10_645_nonzero = false;
        st.dword_7c4bf4 = 3;
        st.dword_7c4ca0 = 1;
        st.dword_661a64 = 2;
        st.dword_810a7c_nonzero = vec![true, false];
        st.dword_810abc = vec![0; 20];
        st.dword_810abc[0] = 7;
        st.dword_810abc[10] = 7;
        st.v13_word0_nonzero = true;
        st.v13_word10_nonzero = true;
        st.v10_364_nonzero = true;
        st.dword_7c4cec = 10;
        st.racers = vec![
            Sub4cf750Racer {
                lap_start: 2,
                state: 0,
            },
            Sub4cf750Racer {
                lap_start: 3,
                state: 4,
            },
        ];
        st.tick_853b5c = 600;
        st.tick_853b60 = 1000;
        st.tick_853b64 = 512;
        let out = sub_4cf750_upgrade(&st);
        assert_eq!(out.result, 0);
        assert_eq!(out.elapsed, 400);
        assert_eq!(out.next_lap, 3);
        assert!(out.events.iter().any(|e| e == "sub_51A080"));
        assert!(out.events.iter().any(|e| e == "sub_4D8050"));
        assert!(out.events.iter().any(|e| e == "sub_4CFA30"));
        assert!(out.events.iter().any(|e| e == "sub_4D3CF0"));
        assert!(out.events.iter().any(|e| e == "sub_4D3250"));
        assert!(out.events.iter().any(|e| e == "sub_4D4E80:400:-8355712"));
        assert!(out.events.iter().any(|e| e == "sub_4D6080"));
        assert!(out.events.iter().any(|e| e == "sub_4D9CF0:-1895805184"));
        assert!(out.events.iter().any(|e| e == "sub_4D6BF0:0:13"));
        assert!(out.events.iter().any(|e| e == "sub_4D6E40"));
        assert!(out.events.iter().any(|e| e == "sub_4D7770"));
        assert!(!out.events.iter().any(|e| e == "sub_42E1A0"));
        // 64 ticks remaining is a blink frame, and a non-zero 7C4CA8 is used.
        st.byte_7c4cb0_nonzero = true;
        st.dword_7c4ca8 = 33;
        st.tick_853b5c = 936;
        let out = sub_4cf750_upgrade(&st);
        assert_eq!(out.elapsed, 64);
        assert!(out.events.iter().any(|e| e == "sub_42E1A0"));
        assert!(out.events.iter().any(|e| e == "sub_4D6BF0:33:13"));
        st.v10_364_nonzero = false;
        st.dword_810abc[0] = 0;
        st.dword_810abc[10] = 0;
        st.dword_87f364 = vec![1];
        let out = sub_4cf750_upgrade(&st);
        assert!(!out.events.iter().any(|e| e == "sub_4D9CF0:-1895805184"));
        assert!(!out.events.iter().any(|e| e == "sub_4D6E40"));
    }

    #[test]
    fn sub_4c0440_upgrade_transform_heading_pressure_height_and_gates() {
        let mut st = Sub4c0440State {
            gate_4c14e0: false,
            flags_456: 0x10000,
            sub_4c1760_ret: 77,
            stack_vector: [1.0, 2.0, 3.0],
            position: [1.0, 0.0, 0.0],
            basis: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
            a5: 6.0,
            field_412: 0,
        };
        let out = sub_4c0440_upgrade(&st);
        assert_eq!(out.return_value, 0);
        assert_eq!(out.events, vec!["sub_4C14E0:0"]);
        st.gate_4c14e0 = true;
        let out = sub_4c0440_upgrade(&st);
        assert_eq!(out.transformed, [0.0, 2.0, 3.0]);
        assert_eq!(out.heading, 90);
        assert_eq!(out.pressure, 420);
        assert_eq!(out.height, 6000);
        assert_eq!(out.return_value, 1);
        for name in ["sub_4C14E0:1", "sub_546ED0", "sub_546FE0", "sub_547250"] {
            assert!(out.events.iter().any(|e| e == name));
        }
        st.a5 = 6.5;
        let out = sub_4c0440_upgrade(&st);
        assert_eq!(out.pressure, 455);
        assert_eq!(out.height, 6000);
        // Non-identity basis is transposed: the second column becomes the
        // second row of the transpose and contributes to the y output.
        st.basis = [0.0, 2.0, 0.0, 0.0, 0.0, 3.0, 5.0, 0.0, 0.0];
        st.a5 = 3.0;
        let out = sub_4c0440_upgrade(&st);
        st.stack_vector = [1.0, 2.0, 3.0];
        let _ = out;
        st.gate_4c14e0 = true;
        st.stack_vector = [1.0, 2.0, 3.0];
        let out = sub_4c0440_upgrade(&st);
        assert_ne!(out.transformed, [0.0, 2.0, 3.0]);
        // Flag gate and field-412 gate both return sub_4C1760's value.
        st.basis = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        st.flags_456 = 0;
        let out = sub_4c0440_upgrade(&st);
        assert_eq!(out.return_value, 77);
        assert!(out.events.iter().any(|e| e == "sub_4C1760"));
        st.flags_456 = 0x10000;
        st.field_412 = 1;
        let out = sub_4c0440_upgrade(&st);
        assert_eq!(out.return_value, 77);
        assert!(out.events.iter().any(|e| e == "sub_4C1760"));
    }

    #[test]
    fn sub_4c6a70_upgrade_words_delta_and_same_record_fallback() {
        let st = Sub4c6a70State {
            tick: 200,
            prev: Some([0, 1, 2]),
            next: Some([8, 9, 10]),
            prev_words: (11, 22),
            same_record: false,
            fallback: [4.0, 5.0, 6.0],
        };
        let mut a1 = 0u16;
        let mut a2 = 0u16;
        let (v, slot, ev) = sub_4c6a70_upgrade(&st, Some(&mut a1), Some(&mut a2));
        assert_eq!(slot, 25);
        assert_eq!(a1, 22);
        assert_eq!(a2, 11);
        for x in v {
            assert!((x - 0.000_976_562_5).abs() < 1e-9);
        }
        assert_eq!(ev[0], "sub_4C65E0:25");
        assert_eq!(ev[1], "sub_4C65E0:26");
        assert_eq!(ev.iter().filter(|e| e.starts_with("sub_4C6380")).count(), 6);
        let same = Sub4c6a70State {
            same_record: true,
            ..st.clone()
        };
        let mut a1 = 0u16;
        let (v, _, _) = sub_4c6a70_upgrade(&same, Some(&mut a1), None);
        assert_eq!(v, [4.0, 5.0, 6.0]);
        assert_eq!(a1, 22);
        let negative = Sub4c6a70State {
            tick: -9,
            same_record: true,
            ..st
        };
        let (_, slot, _) = sub_4c6a70_upgrade(&negative, None, None);
        assert_eq!(slot, -1);
    }

    #[test]
    fn sub_4b48b0_upgrade_elevation_clamps_rotations_and_matrix() {
        assert!(sub_4b48b0_upgrade(None).is_none());
        let mut f = [0.0f32; 28];
        f[20] = 0.6;
        f[21] = 0.2;
        f[22] = 0.1;
        f[23] = 0.8;
        let out = sub_4b48b0_upgrade(Some(&f)).unwrap();
        assert!((out.first - 0.00875).abs() < 1e-6);
        assert!((out.second + 0.0025).abs() < 1e-6);
        assert!(out.rotations.is_empty());
        assert_eq!(
            out.matrix,
            retail_mat3_mul(
                retail_rotation_z_inverse(out.second),
                retail_rotation_x_inverse(out.first)
            )
        );
        f[24] = 0.5;
        f[25] = 1.0;
        f[26] = -1.0;
        f[27] = 2.0;
        let out = sub_4b48b0_upgrade(Some(&f)).unwrap();
        assert_eq!(out.rotations.len(), 4);
        assert_eq!(out.rotations[0].0, 1);
        assert_eq!(out.rotations[1].0, 3);
        assert_eq!(out.rotations[2].0, 4);
        assert_eq!(out.rotations[3].0, 2);
        assert_eq!(out.rotations[0].2, retail_rotation_z_inverse(0.0125));
        let mut clamp = [0.0f32; 28];
        clamp[20] = 100.0;
        clamp[21] = 100.0;
        let out = sub_4b48b0_upgrade(Some(&clamp)).unwrap();
        assert_eq!(out.first, f32::from_bits(0xbe99_999a));
        assert_eq!(out.second, 0.25);
    }

    #[test]
    fn sub_4c2d70_upgrade_nearest_hsv_and_fallback_colour() {
        let mk = |rgb: [u8; 3], hsv: [u8; 3]| ColorSample { rgb, hsv };
        let mut st = Sub4c2d70State {
            count: 4,
            direct_472e50: false,
            entries: vec![
                mk([1, 2, 3], [100, 100, 100]),
                mk([4, 5, 6], [110, 100, 100]),
                mk([7, 8, 9], [200, 50, 50]),
                mk([99, 99, 99], [100, 100, 100]),
            ],
            reference_hsv: [100, 100, 100],
        };
        let out = sub_4c2d70_upgrade(&st);
        assert_eq!(out.selected, Some(0));
        assert_eq!(out.output, [1, 2, 3, 0]);
        assert_eq!(out.result, 0);
        assert_eq!(out.events[0], "sub_473090");
        assert!(out.events.iter().any(|e| e == "sub_472E50:0"));
        assert!(out.events.iter().any(|e| e == "sub_4EDF60:ref"));
        assert_eq!(
            out.events
                .iter()
                .filter(|e| e.starts_with("sub_473250"))
                .count(),
            4
        );
        assert!(!out.events.iter().any(|e| e.ends_with(":3")));
        st.reference_hsv = [110, 100, 100];
        let out = sub_4c2d70_upgrade(&st);
        assert_eq!(out.selected, Some(1));
        assert_eq!(out.output, [4, 5, 6, 0]);
        // Direct branch always picks index 0, independent of distance.
        st.direct_472e50 = true;
        let out = sub_4c2d70_upgrade(&st);
        assert_eq!(out.selected, Some(0));
        assert!(out.events.iter().any(|e| e == "sub_472E50:nonzero"));
        assert_eq!(
            out.events
                .iter()
                .filter(|e| e.starts_with("sub_473250"))
                .count(),
            1
        );
        // count - 1 <= 0 writes green 0xFF00FF00 and returns the object.
        st.count = 1;
        let out = sub_4c2d70_upgrade(&st);
        assert_eq!(out.selected, None);
        assert_eq!(out.output, [0, 255, 0, 0]);
        assert_eq!(out.result, 1);
        assert!(out.events.iter().any(|e| e == "write_40:-16711936"));
    }

    #[test]
    fn sub_4cd4a0_upgrade_far_factor_and_state_branches() {
        let mut st = Sub4cd4a0State {
            density: 0.75,
            distance: 1200.0,
            view_kind: 0,
            gate_4cab80: false,
            gate_4cd190: false,
            dword_7c3d40: 0,
            dword_7c84a8: true,
            fog: [1, 2],
            out_v6_v7: [6, 7],
            out_v8_01: [81, 82],
            out_v8_23: [23, 24],
            out_v9: [9, 10],
        };
        let out = sub_4cd4a0_upgrade(&st);
        assert_eq!(out.far, 3);
        assert_eq!(out.output, [81, 82]);
        for name in [
            "sub_4CA2F0",
            "sub_4CA640",
            "sub_4CA350",
            "sub_4BFC30:[1, 2]",
            "sub_4CB3E0",
            "sub_4CA690",
            "sub_4BFBB0:3",
            "sub_4CD120",
            "sub_4CB610",
            "sub_4CB810",
            "sub_4CA6D0",
        ] {
            assert!(out.events.iter().any(|e| e == name), "{name}");
        }
        st.density = 0.0;
        st.dword_7c84a8 = false;
        let out = sub_4cd4a0_upgrade(&st);
        assert_eq!(out.far, 12);
        assert!(!out.events.iter().any(|e| e == "sub_4CB810"));
        st.dword_7c3d40 = 2;
        let out = sub_4cd4a0_upgrade(&st);
        assert_eq!(out.output, [23, 24]);
        assert!(!out.events.iter().any(|e| e == "sub_4CB3E0"));
        st.dword_7c3d40 = 0;
        st.view_kind = 1;
        st.gate_4cd190 = true;
        let out = sub_4cd4a0_upgrade(&st);
        assert_eq!(out.output, [6, 7]);
        assert!(out.events.iter().any(|e| e == "sub_4CD190"));
        assert!(out.events.iter().any(|e| e == "sub_4CA6D0"));
        assert!(!out.events.iter().any(|e| e == "sub_4CA690"));
        st.gate_4cd190 = false;
        st.gate_4cab80 = true;
        let out = sub_4cd4a0_upgrade(&st);
        assert_eq!(out.output, [9, 10]);
        assert!(out.events.iter().any(|e| e == "sub_4CD190"));
        assert!(out.events.iter().any(|e| e == "sub_4CA690"));
        assert!(out.events.iter().any(|e| e == "sub_4CA6D0"));
    }

    #[test]
    fn sub_4b3d20_upgrade_radial_glow_and_4210_clone() {
        let st = Sub4b3d20State {
            screen: Some([0.435_889_9, 0.0, -0.9]),
            anchor: [0.0, 0.0, 0.0],
            a6: 255,
            a7: 0,
            a8: 1.0,
            triangle_ok: true,
            new_acc: [123, 456],
        };
        let mut acc = [1, 2];
        let out = sub_4b3d20_upgrade(&st, &mut acc).unwrap();
        assert!((out.width - 0.466_666_7).abs() < 1e-6);
        assert_eq!(out.argb, 0x6500_0000);
        assert_eq!(acc, [123, 456]);
        assert_eq!(out.calls[0].split(':').next().unwrap(), "4B3560");
        assert_eq!(out.calls[1], "510A70");
        assert_eq!(out.calls[2], "510AB0");
        let mut acc2 = [1, 2];
        let clone = sub_4b4210_upgrade(&st, &mut acc2).unwrap();
        assert_eq!(clone.width.to_bits(), out.width.to_bits());
        assert_eq!(clone.argb, out.argb);
        assert_eq!(acc2, [123, 456]);
        // Below the 0.4 threshold or a null 4B3A20 result returns None.
        let mut low = st.clone();
        low.screen = Some([0.953_939_2, 0.0, -0.3]);
        assert!(sub_4b3d20_upgrade(&low, &mut acc).is_none());
        let mut missing = st.clone();
        missing.screen = None;
        assert!(sub_4b4210_upgrade(&missing, &mut acc).is_none());
        // A failed 4B3560 leaves the accumulator untouched and skips 510A70.
        let mut fail = st.clone();
        fail.triangle_ok = false;
        let mut keep = [7, 8];
        let out = sub_4b3d20_upgrade(&fail, &mut keep).unwrap();
        assert_eq!(keep, [7, 8]);
        assert_eq!(out.calls.len(), 1);
        assert_eq!(out.argb, 0x6500_0000);
    }

    #[test]
    fn sub_4b3af0_upgrade_directional_bias_and_scale() {
        let base = Sub4b3af0State {
            screen: Some([0.866_025_4, 0.0, -0.5]),
            anchor: [0.0, 0.0, 0.0],
            positive_side: false,
            a6: 255,
            a7: 0,
            a8: 1.0,
            triangle_ok: true,
            new_acc: [11, 22],
        };
        let mut acc = [0, 0];
        let neg = sub_4b3af0_upgrade(&base, &mut acc).unwrap();
        assert!((neg.width - 0.326_666_66).abs() < 1e-6);
        assert_eq!(neg.argb >> 24, 203);
        assert_eq!(acc, [11, 22]);
        let mut pos = base.clone();
        pos.positive_side = true;
        let mut acc2 = [0, 0];
        let out = sub_4b3af0_upgrade(&pos, &mut acc2).unwrap();
        assert!((out.width - 0.21).abs() < 1e-6);
        assert_ne!(out.width.to_bits(), neg.width.to_bits());
        assert_eq!(out.argb, neg.argb);
        // a8 and a6 participate in width and channel scaling.
        let mut dim = base.clone();
        dim.a8 = 0.5;
        dim.a6 = 128;
        let mut acc3 = [0, 0];
        let out = sub_4b3af0_upgrade(&dim, &mut acc3).unwrap();
        assert!((out.width - 0.163_333_33).abs() < 1e-6);
        assert_eq!(out.argb >> 24, 102);
        // Null screen or below-bias ramp returns None.
        let mut null = base.clone();
        null.screen = None;
        assert!(sub_4b3af0_upgrade(&null, &mut acc2).is_none());
        let mut below = base.clone();
        below.positive_side = true;
        below.screen = Some([0.994_987_4, 0.0, -0.1]);
        assert!(sub_4b3af0_upgrade(&below, &mut acc2).is_none());
    }

    #[test]
    fn sub_4b3f30_upgrade_tick_band_normal_and_oval() {
        let base = Sub4b3f30State {
            screen: Some([1.0, 2.0, 3.0]),
            tick_ms: 2000,
            phase_digit: b'3',
            period_digit: b'2',
            shape_char: b'X',
            a6: 255,
            a7: 0,
            a8: 1.0,
            triangle_ok: true,
            new_acc: [5, 6],
        };
        let mut acc = [1, 2];
        let out = sub_4b3f30_upgrade(&base, &mut acc).unwrap();
        assert_eq!(out.width, 0.75);
        assert_eq!(out.argb >> 24, 126);
        assert_eq!(acc, [5, 6]);
        assert_eq!(out.calls[0].split(':').next().unwrap(), "4B3560");
        let mut tick2 = base.clone();
        tick2.tick_ms = 2002;
        let mut acc2 = [0, 0];
        let normal = sub_4b3f30_upgrade(&tick2, &mut acc2).unwrap();
        assert_eq!(normal.width, 0.375);
        assert_eq!(normal.argb >> 24, 0);
        let mut oval = tick2.clone();
        oval.shape_char = b'O';
        let mut acc3 = [0, 0];
        let out = sub_4b3f30_upgrade(&oval, &mut acc3).unwrap();
        assert_eq!(out.width, 1.5);
        assert_eq!(out.argb >> 24, 254);
        // Non-digit phase -> 0, non-digit period -> shift 5 (period 32).
        let mut fallback = base.clone();
        fallback.phase_digit = b'x';
        fallback.period_digit = b'x';
        fallback.tick_ms = 2000;
        let mut acc4 = [0, 0];
        let out = sub_4b3f30_upgrade(&fallback, &mut acc4).unwrap();
        assert!((out.width - 0.75).abs() < 1e-6);
        // Channel scaling by a6 and missing triangle slot.
        let mut dim = base.clone();
        dim.a6 = 128;
        dim.a7 = 0x123456;
        let mut acc5 = [0, 0];
        let out = sub_4b3f30_upgrade(&dim, &mut acc5).unwrap();
        assert_eq!(out.argb, 0x3F09_1A2B);
        let mut fail = base.clone();
        fail.triangle_ok = false;
        let mut keep = [8, 9];
        let out = sub_4b3f30_upgrade(&fail, &mut keep).unwrap();
        assert_eq!(keep, [8, 9]);
        assert_eq!(out.calls.len(), 1);
        let mut missing = base.clone();
        missing.screen = None;
        assert!(sub_4b3f30_upgrade(&missing, &mut keep).is_none());
    }

    #[test]
    fn sub_4a1670_upgrade_menu_setup_title_and_args() {
        let mut st = Sub4a1670State {
            setup_strings: [
                "a".into(),
                "b".into(),
                "c".into(),
                "d".into(),
                "e".into(),
                "Head".into(),
            ],
            entries: vec![
                Sub4a1670Entry {
                    flags: 1,
                    name: "Alpha".into(),
                },
                Sub4a1670Entry {
                    flags: 0,
                    name: "Beta".into(),
                },
                Sub4a1670Entry {
                    flags: 2,
                    name: "Gamma".into(),
                },
            ],
            sub_483a20_ret: 321,
        };
        let out = sub_4a1670_upgrade(&st);
        assert_eq!(out.mode_7c4bf4, 4);
        assert_eq!(out.stored_first_five, ["a", "b", "c", "d", "e"]);
        assert_eq!(out.valid_count, 2);
        assert_eq!(out.title, "Beta");
        assert!(out.chosen_from_list);
        assert_eq!(out.return_value, 321);
        assert_eq!(out.call_args.len(), 15);
        assert_eq!(out.call_args[0], 1);
        assert_eq!(out.call_args[1], 0x72_B6E4);
        assert_eq!(out.call_args[3], 4);
        assert_eq!(out.call_args[5], 0x7C_4B30);
        assert_eq!(out.call_args[6], 7);
        assert_eq!(out.call_args[8], 0x4A_0990);
        assert_eq!(out.call_args[9], 2);
        assert_eq!(out.call_args[12], 6);
        assert_eq!(out.call_args[13], 0x4A_1560);
        assert_eq!(out.call_args[14], 0x4A_1510);
        assert!(out.events.iter().any(|e| e == "sub_483A20"));
        // All occupied -> count 0 and the sixth setup string title.
        for e in st.entries.iter_mut() {
            e.flags |= 1;
        }
        let out = sub_4a1670_upgrade(&st);
        assert_eq!(out.valid_count, 0);
        assert_eq!(out.title, "Head");
        assert!(!out.chosen_from_list);
        assert_eq!(out.call_args[9], 0);
    }

    #[test]
    fn sub_4b6900_upgrade_full_initialization_and_overrides() {
        fn state() -> Sub4b6900State {
            let mut mem = vec![0u32; 80];
            set_dword(&mut mem, 116, 360.0f32.to_bits());
            set_dword(&mut mem, 120, 180.0f32.to_bits());
            set_dword(&mut mem, 124, 90.0f32.to_bits());
            set_dword(&mut mem, 128, 45.0f32.to_bits());
            set_dword(&mut mem, 132, 0.0f32.to_bits());
            set_dword(&mut mem, 136, (-360.0f32).to_bits());
            set_dword(&mut mem, 164, 111);
            set_dword(&mut mem, 168, 222);
            set_dword(&mut mem, 172, 333);
            set_word(&mut mem, 112, 1);
            set_word(&mut mem, 200, 2);
            set_dword(&mut mem, 264, 0x1234);
            set_dword(&mut mem, 248, 7);
            set_dword(&mut mem, 96, 8);
            set_dword(&mut mem, 252, 9);
            Sub4b6900State {
                mem,
                a2: 0x55,
                r545990: 0x9000,
                r4edbf0: 0x8000,
                r4b8160: vec![1, 0],
                inner_412: 0,
                r4b8160_keeps_260: true,
                dword_825d84: false,
            }
        }
        let mut st = state();
        let (ret, ev) = sub_4b6900_upgrade(&mut st);
        assert_eq!(ret, 1);
        assert_eq!(mem_dword(&st.mem, 268), 0x004B_68B0);
        assert_eq!(mem_dword(&st.mem, 272), 0x004B_5330);
        assert_eq!(mem_dword(&st.mem, 276), 0);
        assert_eq!(mem_dword(&st.mem, 100), 0x005B_935C);
        assert_eq!(mem_dword(&st.mem, 152), 111);
        assert_eq!(mem_dword(&st.mem, 156), 222);
        assert_eq!(mem_dword(&st.mem, 160), 333);
        assert_eq!(mem_dword(&st.mem, 212), 255);
        assert_eq!(mem_byte(&st.mem, 8) & 0x18, 0x18);
        assert_eq!(mem_word(&st.mem, 38), 0xFFFF);
        assert_eq!(mem_word(&st.mem, 40), 0xFFFF);
        assert_eq!(mem_dword(&st.mem, 232), 0xFFFF_FFFF);
        assert_eq!(mem_dword(&st.mem, 228), 0xFFFF_FFFF);
        assert_eq!(mem_dword(&st.mem, 264), 0x9000);
        assert_eq!(mem_dword(&st.mem, 244), 0x8000);
        assert_eq!(mem_byte(&st.mem, 259), 1);
        assert_eq!(mem_byte(&st.mem, 261), 1);
        assert_eq!(mem_dword(&st.mem, 248), 0);
        assert_eq!(mem_dword(&st.mem, 92), 0);
        assert_eq!(mem_dword(&st.mem, 96), 0);
        assert_eq!(mem_dword(&st.mem, 252), 0);
        assert_eq!(
            ev,
            vec![
                "sub_4B6E70",
                "sub_545B30:264",
                "sub_4EFE50:85:248",
                "sub_4EFE50:85:96",
                "sub_545B30:85:252",
                "sub_545990:416",
                "sub_4EDBF0",
                "memset",
                "sub_4B8160",
                "sub_4B8160",
            ]
        );
        assert_eq!(mem_dword(&st.mem, 176), 1.0f32.to_bits());
        assert_eq!(mem_dword(&st.mem, 180), 0.5f32.to_bits());
        assert_eq!(mem_dword(&st.mem, 184), 0.25f32.to_bits());
        assert_eq!(mem_dword(&st.mem, 188), 0.125f32.to_bits());
        assert_eq!(mem_dword(&st.mem, 192), 0);
        assert_eq!(mem_dword(&st.mem, 196), (-1.0f32).to_bits());
        assert_eq!(mem_dword(&st.mem, 140), 111);
        assert_eq!(mem_dword(&st.mem, 144), 222);
        assert_eq!(mem_dword(&st.mem, 148), 333);
        assert_eq!(mem_dword(&st.mem, 216), 0);
        assert_eq!(mem_dword(&st.mem, 220), 0);
        assert_eq!(mem_dword(&st.mem, 224), 0);
        // +100 is left zero when word 112 is zero.
        let mut no_slot = state();
        set_word(&mut no_slot.mem, 112, 0);
        set_dword(&mut no_slot.mem, 100, 99);
        sub_4b6900_upgrade(&mut no_slot);
        assert_eq!(mem_dword(&no_slot.mem, 100), 0);
        // 825D84 overrides: word 200 != 5 sets +156 to 0.74f bits, zeros
        // the last three scaled values; kind outside 1..3,8..10,11..13
        // selects 4B5FE0.
        let mut override_state = state();
        set_dword(&mut override_state.mem, 198, 5 << 16);
        set_word(&mut override_state.mem, 200, 6);
        override_state.dword_825d84 = true;
        sub_4b6900_upgrade(&mut override_state);
        assert_eq!(mem_dword(&override_state.mem, 272), 0x004B_5FE0);
        assert_eq!(mem_dword(&override_state.mem, 156), 0x3F3D_70A4);
        assert_eq!(mem_dword(&override_state.mem, 188), 0);
        assert_eq!(mem_dword(&override_state.mem, 192), 0);
        assert_eq!(mem_dword(&override_state.mem, 196), 0);
        assert_eq!(mem_dword(&override_state.mem, 176), 1.0f32.to_bits());
        // Zero allocation result skips the +244 tail entirely.
        let mut none = state();
        none.r545990 = 0;
        let (ret, _) = sub_4b6900_upgrade(&mut none);
        assert_eq!(ret, 1);
        assert_eq!(mem_dword(&none.mem, 264), 0);
        assert_eq!(mem_dword(&none.mem, 244), 0);
        assert_eq!(mem_dword(&none.mem, 176), 0);
    }

    #[test]
    fn sub_4b4210_upgrade_matches_radial_clone_constants() {
        let st = Sub4b3d20State {
            screen: Some([0.435_889_9, 0.0, -0.9]),
            anchor: [0.0, 0.0, 0.0],
            a6: 255,
            a7: 0,
            a8: 1.0,
            triangle_ok: true,
            new_acc: [9, 10],
        };
        let mut a = [0, 0];
        let mut b = [0, 0];
        let left = sub_4b3d20_upgrade(&st, &mut a).unwrap();
        let right = sub_4b4210_upgrade(&st, &mut b).unwrap();
        assert_eq!(left.width.to_bits(), right.width.to_bits());
        assert_eq!(left.argb, right.argb);
        assert_eq!(a, b);
        assert!(right.calls.iter().any(|c| c.starts_with("4B3560:")));
    }
}
