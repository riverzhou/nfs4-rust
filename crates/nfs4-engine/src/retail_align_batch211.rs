//! Retail 4.50 alignment batch 211 (`0x00480000..0x004FFXXX`).
//!
//! Each item restates one Hex-Rays body from `re/decompiled/all/*.c` for an
//! inventory entry that was still `untouched`, non-library, non-thunk and
//! `decompiled_ok` in `docs/data/function_inventory.json`.  Constants named
//! below were read from the `pairfinal.full.bin` snapshot at their original
//! virtual address, or are literals visible in the decompiled body.  Tests
//! compare integer / float bit patterns, thresholds, loop bounds and packed
//! words numerically; no image or pixel signal is involved.

#![allow(dead_code)]

// ---------------------------------------------------------------------------
// 0x00480890
// ---------------------------------------------------------------------------

/// A 16-bit rectangle as stored by the menu layout globals at `0x726CA0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rect16 {
    pub x: i16,
    pub y: i16,
    pub w: i16,
    pub h: i16,
}

/// Inputs of `sub_480890`.  `heights[i]` is the signed 16-bit text metric
/// returned by `sub_49F240(index, 0)` for row `i`.
pub struct Sub480890Input<'a> {
    pub count: i32,
    pub visible: &'a [bool],
    pub heights: &'a [i16],
    /// `a3`: `[unused, top, left, bottom]` floats.
    pub box_y: [f32; 4],
    /// Low 16 bits of `dword_726CFC` (the horizontal anchor).
    pub anchor_x: i16,
    /// `dword_729284 != 0`.
    pub bold_mode: bool,
}

/// `sub_480890` (0x00480890): lays out the drop-down list rectangles.  With
/// `a4 != 0` the rows are stacked bottom-up with a 30-unit step, height is
/// `metric + 5` (17 high) or `metric + 48` (30 high) in bold mode, and all
/// visible rows are finally aligned to the minimum Y seen.  Without `a4` the
/// rows are distributed vertically by `(bottom - top) / (count + 1)`.
pub fn sub_480890_columns(input: &Sub480890Input<'_>, rects: &mut [Rect16], a4: i32) -> i32 {
    let count = input.count;
    if count <= 0 || rects.len() < count as usize {
        return 0;
    }
    let n = count as usize;
    if a4 != 0 {
        let mut cursor = (input.box_y[2] + -15.0) as i32;
        let mut pivot: i32 = 640;
        let mut result = count - 1;
        for i in (0..n).rev() {
            cursor -= 30;
            let metric = input.heights[i] as i32;
            let width = if input.bold_mode {
                (metric as f64 + 48.0) as i32
            } else {
                metric + 5
            };
            let y = input.anchor_x as i32 - width / 2 + 8;
            rects[i].y = y as i16;
            if (rects[i].y as i32) < pivot {
                pivot = rects[i].y as i32;
            }
            rects[i].w = width as i16;
            rects[i].h = if input.bold_mode { 30 } else { 17 };
            rects[i].x = cursor as i16;
            result = i as i32;
        }
        for j in (0..n).rev() {
            if input.visible[j] {
                rects[j].y = pivot as i16;
            }
            result = j as i32;
        }
        result
    } else {
        let x = (input.box_y[2] + -15.0 + -30.0) as i32;
        let span = (input.box_y[3] - input.box_y[1]) as i32;
        let step = span / (count + 1);
        let mut result = 0;
        for k in 0..n {
            if !input.visible[k] {
                continue;
            }
            let metric = input.heights[k] as i32;
            let width = if input.bold_mode {
                (metric as f64 + 48.0) as i32
            } else {
                metric
            };
            rects[k].w = width as i16;
            let prev_y = rects[k].y as i32;
            let y = (step as f64 + input.box_y[1] as f64 + (k as i32 * step) as f64
                - (prev_y / 2) as f64
                + 8.0) as i32;
            rects[k].y = y as i16;
            rects[k].h = 30;
            rects[k].x = x as i16;
            result = k as i32;
        }
        if count == 2 && input.bold_mode {
            rects[0].y = rects[0].y.wrapping_sub(10);
            rects[1].y = rects[1].y.wrapping_add(10);
            result = rects[0].y as i32 - 10;
        }
        result
    }
}

// ---------------------------------------------------------------------------
// 0x004829E0
// ---------------------------------------------------------------------------

/// How the optional label pointer at `dword_726E58[4*i]` looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LabelKind {
    /// Pointer is null.
    Absent,
    /// Pointer is valid but its first dword is zero.
    Empty,
    /// Pointer is valid and non-empty.
    Present,
}

/// Colours selected by `sub_4829E0` for the two display modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub4829e0Colors {
    pub alt_selected: i32,
    pub alt_normal: i32,
    pub normal_selected: i32,
    pub normal_normal: i32,
}

/// Per-item output of the list pass: `sub_49F990(0, color)` argument plus the
/// text X used by `sub_536110(color, x)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub4829e0Item {
    pub color: i32,
    pub x: i32,
}

/// `sub_4829E0` (0x004829E0): walks `dword_726E50` item pointers and emits one
/// selected/unselected colour per non-null item.  Selected index is
/// `dword_5B761C` (signed, -1 means none); in the console-style mode selected
/// is `-1` and unselected `-13305387`, otherwise the two colour helpers are
/// used.  The text X is `word_x[i] >> 16`, plus 3 when an empty label pointer
/// is present.
pub fn sub_4829e0_items(
    present: &[bool],
    selected: i32,
    alt_mode: bool,
    colors: Sub4829e0Colors,
    labels: &[LabelKind],
    word_x: &[i32],
    limit: i32,
) -> (i32, Vec<Sub4829e0Item>) {
    let mut out = Vec::new();
    let mut result = 0;
    let n = present.len().min(limit.max(0) as usize);
    for i in 0..n {
        result = i as i32;
        if !present[i] {
            continue;
        }
        let chosen = selected == i as i32;
        let color = if alt_mode {
            if chosen {
                colors.alt_selected
            } else {
                colors.alt_normal
            }
        } else if chosen {
            colors.normal_selected
        } else {
            colors.normal_normal
        };
        let base_x = word_x[i] >> 16;
        let x = match labels[i] {
            LabelKind::Empty => base_x + 3,
            LabelKind::Absent | LabelKind::Present => base_x,
        };
        out.push(Sub4829e0Item { color, x });
    }
    (result, out)
}

// ---------------------------------------------------------------------------
// 0x004844E0
// ---------------------------------------------------------------------------

/// `sub_4844E0` (0x004844E0): one frame of the dynamic list.  The selection is
/// clamped against `count` (and reset to -1 when the pause flag or range is
/// invalid); a `sub_42E0F0(36, 127, -1)` is issued when it changes.  After the
/// `sub_4801D0`/`sub_483270` pair, `flt_726C54 += -75.0` and
/// `flt_726C58 += 2.0`; after `sub_480BB0`/`sub_481530` the constants are
/// undone (`flt_726C58 += -2.0`, `flt_726C54 += 75.0`; pairfinal 0x596143 =
/// -75, 0x596147 = 2, 0x59614B = -2, 0x59614F = 75).
pub fn sub_4844e0_step(
    candidate: i32,
    count: i32,
    selection: &mut i32,
    pause_flag: i32,
    c54: &mut f32,
    c58: &mut f32,
    has_callback: bool,
    mut on_event: impl FnMut(&'static str, f32, f32),
) -> i32 {
    if has_callback {
        on_event("dword_726C1C", *c54, *c58);
    }
    if pause_flag != 0 || candidate < 0 || candidate >= count {
        *selection = -1;
    } else {
        if *selection != candidate {
            on_event("sub_42E0F0(36,127,-1)", *c54, *c58);
        }
        *selection = candidate;
    }
    on_event("sub_4801D0", *c54, *c58);
    on_event("sub_483270", *c54, *c58);
    *c54 += -75.0;
    *c58 += 2.0;
    on_event("add(c54=-75,c58=2)", *c54, *c58);
    on_event("sub_480BB0", *c54, *c58);
    on_event("sub_481530", *c54, *c58);
    *c58 += -2.0;
    *c54 += 75.0;
    on_event("add(c54=75,c58=-2)", *c54, *c58);
    if pause_flag == 0 {
        on_event("sub_480C70", *c54, *c58);
    }
    0
}

// ---------------------------------------------------------------------------
// 0x00486780
// ---------------------------------------------------------------------------

/// `sub_486780` (0x00486780): name submission state.  `*a2` is set to 1 when
/// `a1 == 3` or `a1 == 1 && v18 == 1` (v18 = `sub_4819F0()`).  For `a1 == 1`
/// with `v18 == 0` and a non-empty name the name is copied into `aName`; a
/// non-zero `dword_7274BC()` takes the `sub_481A00` path (3 resource handles,
/// callback `sub_4866B0`), otherwise the `sub_481E40` path (1 handle, 256).
/// Returns 0.
pub fn sub_486780(
    a1: i32,
    v18: i32,
    v19: Option<&str>,
    dword_7274bc_nonzero: bool,
    mut resource: impl FnMut(u32) -> u32,
    mut emit: impl FnMut(&'static str),
) -> (i32, u8, String) {
    let mut out_flag: u8 = 0;
    let mut name = String::new();
    if a1 == 3 || (a1 == 1 && v18 == 1) {
        out_flag = 1;
    } else if a1 == 1 {
        if v18 != 0 {
            return (0, out_flag, name);
        }
        if let Some(text) = v19 {
            if !text.is_empty() {
                name.push_str(text);
                if dword_7274bc_nonzero {
                    let _ = resource(0);
                    let _ = resource(1);
                    let _ = resource(2);
                    emit("sub_481A00(1,...,2,0,0,0,sub_4866B0)");
                } else {
                    emit("dword_7274B8");
                    let _ = resource(1);
                    emit("sub_481E40(2,0,0,256,0)");
                }
                out_flag = 0;
            }
        }
    }
    (0, out_flag, name)
}

// ---------------------------------------------------------------------------
// 0x00489980
// ---------------------------------------------------------------------------

/// Comparator used when the active sort column is `-1`:
/// `left >= right ? left > right : -1`.
pub fn sub_489980_index_compare(left: i32, right: i32) -> i32 {
    if left >= right {
        i32::from(left > right)
    } else {
        -1
    }
}

/// `sub_489980` (0x00489980): list comparator.  When the sort column is not
/// -1 the two rows are decoded, optionally swapped when `swap` (row field 6
/// == 0), and compared according to field 5: 0 = string, 1 = decimal integer,
/// 2 = float, 3..5 = the three rank helpers, anything else = equal.
/// Missing strings become `""`; failed integer / float parses become 0.
pub fn sub_489980_compare(
    kind: i32,
    swap: bool,
    left: Option<&str>,
    right: Option<&str>,
    mut rank_helper: impl FnMut(i32) -> i32,
) -> i32 {
    let mut a = left.unwrap_or("");
    let mut b = right.unwrap_or("");
    if swap {
        std::mem::swap(&mut a, &mut b);
    }
    match kind {
        0 => match a.cmp(b) {
            std::cmp::Ordering::Less => -1,
            std::cmp::Ordering::Equal => 0,
            std::cmp::Ordering::Greater => 1,
        },
        1 => {
            let x = a.trim().parse::<i32>().unwrap_or(0);
            let y = b.trim().parse::<i32>().unwrap_or(0);
            x.wrapping_sub(y)
        }
        2 => {
            let x = a.trim().parse::<f32>().unwrap_or(0.0);
            let y = b.trim().parse::<f32>().unwrap_or(0.0);
            let d = x - y;
            if d > 0.0 {
                1
            } else if d < 0.0 {
                -1
            } else {
                0
            }
        }
        k @ 3..=5 => rank_helper(k),
        _ => 0,
    }
}

// ---------------------------------------------------------------------------
// 0x0048DA70
// ---------------------------------------------------------------------------

/// Button controls touched by `sub_48DA70`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Da70Buttons {
    pub opponent_present: bool,
    pub opponent_flags: u8,
    pub copradar_present: bool,
    pub copradar_flags: u8,
    pub splittime_present: bool,
    pub splittime_flags: u8,
    pub damage_present: bool,
    pub damage_flags: u8,
    pub map_present: bool,
    pub map_value: f32,
}

/// Menu globals read / written by `sub_48DA70`.
#[derive(Debug, Clone, PartialEq)]
pub struct Da70Globals {
    pub racer0_flags: u8,
    pub unk_7c3e28: i32,
    pub unk_7c3e30: i32,
    pub unk_7c3e34: i32,
    pub unk_7c3e44: i32,
    pub unk_7c3e48: i32,
    pub unk_7c3e4c: i32,
    pub unk_7c3e50: i32,
    pub unk_7c3e58: i32,
    pub unk_7c3e70: f32,
    pub unk_7c3e74: i32,
    pub unk_7c3e78: i32,
    pub unk_7c3e7c: i32,
    pub unk_7c3e80: i32,
    pub unk_7c3e84: i32,
    pub dword_661a64: i32,
    pub dword_7cb0b8: i32,
    pub dword_7c4cd4: i32,
}

impl Default for Da70Globals {
    fn default() -> Self {
        // These are the pairfinal 0x7C3E28..0x7C3E84 values where the array is
        // a constant 1 / 0, and dword_661A64=8, dword_7CB0B8=0, dword_7C4CD4=0.
        Self {
            racer0_flags: 5,
            unk_7c3e28: 1,
            unk_7c3e30: 1,
            unk_7c3e34: 1,
            unk_7c3e44: 1,
            unk_7c3e48: 1,
            unk_7c3e4c: 1,
            unk_7c3e50: 1,
            unk_7c3e58: 1,
            unk_7c3e70: 1.0,
            unk_7c3e74: 1,
            unk_7c3e78: 1,
            unk_7c3e7c: 2,
            unk_7c3e80: 1,
            unk_7c3e84: 0,
            dword_661a64: 8,
            dword_7cb0b8: 0,
            dword_7c4cd4: 0,
        }
    }
}

/// Derived globals written by `sub_48DA70`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Da70Derived {
    pub dword_728b18: i32,
    pub dword_728b1c: i32,
    pub dword_728b20: i32,
    pub dword_728b28: i32,
    pub dword_728b2c: i32,
    pub dword_728b30: i32,
    pub dword_728b34: i32,
    pub dword_728b38: i32,
    pub tape_step: f32,
}

/// `sub_48DA70` (0x0048DA70): builds the opponent-radar / split-time buttons
/// and the list markers.  Bit 0x20 of the racer flags enters the "radar
/// position" branch, which sets `opponent |= 0x80`, clears the cop-radar
/// 0x80 bit and sets split-time bit 0.  A set `dword_7CB0B8` forces the
/// opponent and cop-radar buttons on and clears both markers.  The map scale
/// uses `(field + -1.0) * 0.33333334` (pairfinal 0x596C54=-1.0,
/// 0x596C58=0.333333343) and finishes with `sub_49DD00(0.6)`.
pub fn sub_48da70(g: &mut Da70Globals, b: &mut Da70Buttons) -> Da70Derived {
    let v11 = (g.racer0_flags & 0x20) != 0;
    let mut d = Da70Derived {
        dword_728b18: g.unk_7c3e28,
        ..Default::default()
    };
    if v11 {
        if b.opponent_present {
            b.opponent_flags |= 0x80;
        }
        if b.copradar_present {
            b.copradar_flags &= !0x80u8;
        }
        if b.splittime_present {
            b.splittime_flags |= 1;
        }
    } else if g.dword_661a64 == 1 {
        if b.opponent_present {
            b.opponent_flags |= 1;
        }
        g.unk_7c3e4c = 0;
    }
    if g.dword_7cb0b8 != 0 {
        if b.opponent_present {
            b.opponent_flags |= 1;
        }
        g.unk_7c3e4c = 0;
        if b.copradar_present {
            b.copradar_flags |= 1;
        }
        g.unk_7c3e50 = 0;
    }
    d.dword_728b1c = if g.unk_7c3e30 != 0 {
        g.unk_7c3e80 + 1
    } else {
        0
    };
    d.dword_728b20 = if g.unk_7c3e34 != 0 {
        g.unk_7c3e78 + 1
    } else {
        0
    };
    if b.damage_present && g.dword_7c4cd4 != 0 && g.dword_7c4cd4 != 2 {
        b.damage_flags |= 1;
    }
    d.dword_728b38 = if g.unk_7c3e44 != 0 {
        g.unk_7c3e84 + 1
    } else {
        0
    };
    d.dword_728b28 = if g.unk_7c3e48 != 0 {
        g.unk_7c3e74 + 1
    } else {
        0
    };
    if b.map_present {
        b.map_value = (g.unk_7c3e70 + -1.0) * 0.33333334;
    }
    if v11 {
        d.dword_728b30 = i32::from(g.unk_7c3e50 != 0);
    } else {
        d.dword_728b2c = i32::from(g.unk_7c3e4c != 0);
    }
    if !v11 {
        d.dword_728b34 = if g.unk_7c3e58 != 0 {
            g.unk_7c3e7c + 1
        } else {
            0
        };
    }
    d.tape_step = 0.6;
    d
}

// ---------------------------------------------------------------------------
// 0x0048E130
// ---------------------------------------------------------------------------

/// State of the audio segment countdown updated by `sub_48E130`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AudioSegmentState {
    pub dword_728cd4: i32,
    pub dword_728cd8: i32,
    pub dword_728cdc: i32,
    pub dword_728ce0: i32,
    pub dword_728ce4: i32,
    pub dword_7c3ce4: i32,
}

/// `sub_48E130` (0x0048E130): audio segment state machine.  `dword_728CE0`
/// counts up to 35 calls, then advances `dword_728CD4`; after the fourth
/// segment both counters and `dword_728CD8` are cleared and `sub_52AD90` is
/// called.  Between segments `dword_728CE4` is cleared and the next-segment
/// notification (`sub_540E30`, `sub_526230`) is emitted.
pub fn sub_48e130_step(
    st: &mut AudioSegmentState,
    sub_52a990: bool,
    sub_526220: bool,
    mut emit: impl FnMut(&'static str),
) -> i32 {
    emit("sub_441FA0");
    if st.dword_7c3ce4 == 1 {
        emit("flow_button_flag_or_1");
    }
    if st.dword_728cd8 != st.dword_728cdc {
        st.dword_728cdc = st.dword_728cd8;
        emit("set_label_text");
    }
    if st.dword_728cd4 < 4 {
        if st.dword_728ce4 == 0 && st.dword_728cd8 != 0 && (sub_52a990 || sub_526220) {
            st.dword_728ce4 = 1;
            emit("sub_540AC0");
        }
        if st.dword_728cd8 != 0 && sub_526220 && st.dword_728ce4 != 0 {
            st.dword_728ce0 += 1;
        }
        if st.dword_728ce0 > 35 {
            st.dword_728ce0 = 0;
            st.dword_728cd4 += 1;
            if st.dword_728cd4 >= 4 {
                st.dword_728cd4 = 0;
                st.dword_728cd8 = 0;
                emit("sub_52AD90");
            } else {
                st.dword_728ce4 = 0;
                emit("sub_540E30");
                emit("log_next_audio_segment");
                emit("sub_526230");
            }
        }
    }
    0
}

// ---------------------------------------------------------------------------
// 0x0048FEA0
// ---------------------------------------------------------------------------

/// Resolved controls for the game-level panel touched by `sub_48FEA0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Fea0Control {
    pub flags: u8,
    pub value: i32,
}

/// `sub_48FEA0` (0x0048FEA0): switches the game-level screen between
/// "opponent car" modes 1/2 and the remaining modes.  Modes 1/2 clear bit
/// 0x80 of both game-level controls and set the first control's value,
/// otherwise the bit is set and the value is zero.  Mode 3 sets the
/// main-opponent button bit 1 and the car button 0x81; all other modes clear
/// bit 1 and keep only the low bits other than 0x81 (`&= 0x7E`).
pub fn sub_48fea0_apply(
    mode: i32,
    main_button: &mut Fea0Control,
    main_car: &mut Fea0Control,
    gamelevel1: &mut Fea0Control,
    gamelevel2: &mut Fea0Control,
) {
    let standard = mode == 1 || mode == 2;
    if standard {
        gamelevel1.flags &= !0x80u8;
        gamelevel2.flags &= !0x80u8;
        gamelevel1.value = 1;
    } else {
        gamelevel1.flags |= 0x80;
        gamelevel2.flags |= 0x80;
        gamelevel1.value = 0;
    }
    if mode == 3 {
        main_button.flags |= 1;
        main_car.flags |= 0x81;
    } else {
        main_button.flags &= !1u8;
        main_car.flags &= 0x7E;
    }
}

// ---------------------------------------------------------------------------
// 0x00490620 / 0x00490950
// ---------------------------------------------------------------------------

/// One optimised list entry as seen by `sub_490620` / `sub_490950`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NavItem {
    pub available: bool,
    pub flags: u32,
}

/// Cursor state shared by the two list-navigation functions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NavState {
    pub col: i32,
    pub current: i32,
    pub saved: i32,
}

/// `sub_490620` (0x00490620): moves the cursor to the previous selectable
/// item.  `100` is the "no selection" sentinel; the scan accepts entries
/// whose `sub_490340` check succeeds and whose flag bits avoid mask `0x99`
/// (bits 0, 3, 4), skips unavailable/disabled entries going backwards and
/// wraps from the first row to the last.  On entry, if the column entry is
/// unavailable and the current entry is available, the saved selection is
/// restored.  A block bit (`dword_68DB3C[..] & 0x20`) short-circuits when a
/// real selection exists.
pub fn sub_490620_prev(
    items: &[NavItem],
    st: &mut NavState,
    blocked: bool,
    mut emit: impl FnMut(&'static str),
) -> bool {
    if st.current != 100 && blocked {
        return false;
    }
    let old = st.current;
    let avail = |i: i32| items.get(i as usize).map_or(false, |it| it.available);
    let flags = |i: i32| items.get(i as usize).map_or(0, |it| it.flags);
    let n = items.len() as i32;
    if (st.current == 100 || !avail(st.col)) && avail(st.current) {
        st.current = st.saved;
        if st.current == 100 {
            for i in 0..n {
                if avail(i) && (flags(i) & 0x99) == 0 {
                    st.current = i;
                }
            }
        }
    } else if st.current == 100 {
        for i in 0..n {
            if avail(i) && (flags(i) & 0x99) == 0 {
                st.current = i;
            }
        }
    } else {
        loop {
            if st.current != 0 {
                st.current -= 1;
            } else {
                while st.current + 1 < n {
                    st.current += 1;
                }
            }
            if avail(st.current) && (flags(st.current) & 0x99) == 0 {
                break;
            }
        }
    }
    // `if (sub_490500(v11, a1, a2)) *(word*)(a1+28) = v11;` where v11 is the
    // pre-move selection.
    if avail(old) {
        st.saved = old;
    }
    emit("sub_490570");
    if st.current != 100 {
        emit("sub_490290");
    }
    true
}

/// `sub_490950` (0x00490950): the forward counterpart of `sub_490620`.
/// Unavailable entries get flag bit 1 set before the `0x99` mask test; the
/// wrap passes the last row and restarts at row 0 when the incremented index
/// runs past the end of the list.
pub fn sub_490950_next(
    items: &[NavItem],
    st: &mut NavState,
    blocked: bool,
    mut emit: impl FnMut(&'static str),
) -> bool {
    if st.current != 100 && blocked {
        return false;
    }
    let old = st.current;
    let avail = |i: i32| items.get(i as usize).map_or(false, |it| it.available);
    let flags = |i: i32| items.get(i as usize).map_or(0, |it| it.flags);
    let n = items.len() as i32;
    if (st.current == 100 || !avail(st.col)) && avail(st.current) {
        st.current = st.saved;
        if st.current == 100 {
            for i in 0..n {
                let mut f = flags(i);
                if !avail(i) {
                    f |= 1;
                }
                if (f & 0x99) == 0 {
                    st.current = i;
                    break;
                }
            }
        }
    } else if st.current == 100 {
        for i in 0..n {
            let mut f = flags(i);
            if !avail(i) {
                f |= 1;
            }
            if (f & 0x99) == 0 {
                st.current = i;
                break;
            }
        }
    } else {
        loop {
            st.current += 1;
            if st.current >= n {
                st.current = 0;
            }
            let mut f = flags(st.current);
            if !avail(st.current) {
                f |= 1;
            }
            if (f & 0x99) == 0 {
                break;
            }
        }
    }
    if avail(old) {
        st.saved = old;
    }
    emit("sub_490570");
    if st.current != 100 {
        emit("sub_490290");
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00490D60
// ---------------------------------------------------------------------------

/// Result of `sub_490D60`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub490d60Result {
    pub ret: i32,
    pub current: i16,
    pub saved: i16,
    pub sound: Option<(i32, i32)>,
    pub dispatch: Option<&'static str>,
}

/// `sub_490D60` (0x00490D60): key event dispatcher for the popup list.
/// Whitespace above `0x4B00` is ignored (`0x4B00` = previous,
/// `0x4D00`/`0x5000` = next), `0x4800` is previous, `0x1B` activates the
/// current entry after the `sub_490320` guard and otherwise returns 1 when
/// `sub_490CA0` finds nothing.  When a handler exists and returns a non-zero
/// value the list dispatch is skipped; a handler result of 2 is normalised
/// to 0.
pub fn sub_490d60(
    key: u16,
    st: &mut NavState,
    handler_initial: Option<i32>,
    sub_490320: bool,
    activate: impl FnOnce() -> Option<(i16, i32)>,
    mut emit: impl FnMut(&'static str),
) -> Sub490d60Result {
    let mut v9 = 0i32;
    let mut sound = None;
    let mut dispatch = None;
    if st.current != 100 {
        if key == 13 {
            sound = Some((37, 127));
            emit("sub_42E0F0(37,127)");
        }
        if let Some(r) = handler_initial {
            v9 = r;
        }
    }
    if v9 == 0 {
        if key >= 0x4B00 {
            if key > 0x4B00 {
                if key >= 0x4D00 {
                    if key <= 0x4D00 || key == 0x5000 {
                        sound = Some((36, 127));
                        dispatch = Some("sub_490950");
                        emit("sub_42E0F0(36,127)");
                        emit("sub_490950");
                    }
                    return Sub490d60Result {
                        ret: v9,
                        current: st.current as i16,
                        saved: st.saved as i16,
                        sound,
                        dispatch,
                    };
                }
            } else {
                sound = Some((36, 127));
                dispatch = Some("sub_490620");
                emit("sub_42E0F0(36,127)");
                emit("sub_490620");
                return Sub490d60Result {
                    ret: v9,
                    current: st.current as i16,
                    saved: st.saved as i16,
                    sound,
                    dispatch,
                };
            }
        } else if key >= 0x1B {
            if key == 0x1B {
                if sub_490320 {
                    return Sub490d60Result {
                        ret: 0,
                        current: st.current as i16,
                        saved: st.saved as i16,
                        sound,
                        dispatch: Some("sub_490320"),
                    };
                }
                sound = Some((3, 127));
                emit("sub_42E0F0(3,127)");
                match activate() {
                    None => {
                        return Sub490d60Result {
                            ret: 1,
                            current: st.current as i16,
                            saved: st.saved as i16,
                            sound,
                            dispatch: Some("sub_490CA0_none"),
                        }
                    }
                    Some((idx, handler_ret)) => {
                        st.current = idx as i32;
                        st.saved = idx as i32;
                        v9 = handler_ret;
                    }
                }
            } else if key == 0x4800 {
                sound = Some((36, 127));
                dispatch = Some("sub_490620");
                emit("sub_42E0F0(36,127)");
                emit("sub_490620");
                return Sub490d60Result {
                    ret: v9,
                    current: st.current as i16,
                    saved: st.saved as i16,
                    sound,
                    dispatch,
                };
            }
        }
    }
    if v9 == 2 {
        v9 = 0;
    }
    Sub490d60Result {
        ret: v9,
        current: st.current as i16,
        saved: st.saved as i16,
        sound,
        dispatch,
    }
}

// ---------------------------------------------------------------------------
// 0x004917F0
// ---------------------------------------------------------------------------

/// One list entry for the pointer hit test of `sub_4917F0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HoverItem {
    pub available: bool,
    pub flags: i32,
    /// High 16 bits of the dword at record offset 14 (signed priority).
    pub priority: i16,
    pub top: i16,
    pub left: i16,
    pub width: i16,
    pub height: i16,
}

/// `sub_4917F0` (0x004917F0): hover hit test.  Starting at priority 0 the
/// outer loop raises the threshold to the smallest higher priority found in
/// the list; an entry is hit when `left < mouse_x < left+width` and
/// `top < mouse_y < top+height` (strict on both ends), is available and has
/// none of flag bits `0x89` set.  Entries whose flag bit `0x81` is set (or
/// the first column) return immediately, others play `sub_42E0F0(36,127)`.
pub fn sub_4917f0_hit_test(
    items: &[HoverItem],
    col: i32,
    offset: i32,
    mouse_x: i32,
    mouse_y: i32,
    mut sound: impl FnMut(),
) -> i32 {
    let mut pass = 0i32;
    for _ in 0..9999 {
        let mut next = 9999i32;
        for (idx, it) in items.iter().enumerate() {
            let mut f = it.flags;
            if !it.available {
                f |= 1;
            }
            if (f & 0x89) != 0 {
                continue;
            }
            let p = it.priority as i32;
            if p != pass {
                if p < next && p > pass {
                    next = p;
                }
                continue;
            }
            let top = it.top as i32;
            if top >= mouse_y || top + it.height as i32 <= mouse_y {
                continue;
            }
            let left = it.left as i32;
            if left >= mouse_x || left + it.width as i32 <= mouse_x {
                continue;
            }
            let result = idx as i32 - offset;
            if col == idx as i32 - offset || (f & 0x81) != 0 {
                return result;
            }
            sound();
            return result;
        }
        pass = next;
        if pass >= 9999 {
            return -1;
        }
    }
    -1
}

// ---------------------------------------------------------------------------
// 0x00491F00
// ---------------------------------------------------------------------------

/// `sub_491F00` (0x00491F00): top-level frame pump.  In mode `dword_729284
/// != 0` only the optional handler is called; otherwise (except `a2 == 9`)
/// the 21/127 sound is issued, the two optional sub-pumps run, their follow
/// up loop repeats while `dword_8288C0` or `sub_460950()` is non-zero, and
/// the second wait loop while `sub_4AA150()` is non-zero is skipped when
/// `dword_8287C0` bit 0 is set.  `dword_7419EC` is cleared at the end.
pub fn sub_491f00(
    mode_nonzero: bool,
    a2: i32,
    has_handler: bool,
    dword_8287c0_bit0: bool,
    mut poll: impl FnMut(&'static str) -> bool,
    mut emit: impl FnMut(&'static str),
) -> bool {
    let mut handler_called = false;
    if mode_nonzero {
        if has_handler {
            handler_called = true;
            emit("handler");
        }
    } else {
        if a2 != 9 {
            emit("sub_42E0F0(21,127)");
            if poll("sub_5060C0") || poll("sub_460940") {
                if poll("sub_5060C0") {
                    emit("sub_5060D0");
                }
                if poll("sub_460940") {
                    emit("sub_45F2B0");
                }
                emit("sub_4911E0");
                while poll("dword_8288C0") || poll("sub_460950") {
                    emit("sub_526460");
                    emit("sub_4911E0");
                    emit("sub_538150");
                    emit("sub_491390");
                    emit("sub_538170");
                }
            }
            emit("sub_4A9FE0");
            if !dword_8287c0_bit0 {
                while poll("sub_4AA150") {
                    emit("sub_526460");
                    emit("sub_4911E0");
                    emit("sub_538150");
                    emit("sub_491390");
                    emit("sub_538170");
                }
            }
            emit("sub_4A9FF0");
            emit("sub_4A9FD0");
        }
        emit("dword_7419EC=0");
        if has_handler {
            handler_called = true;
            emit("handler");
        }
    }
    emit("sub_491E60");
    handler_called
}

// ---------------------------------------------------------------------------
// 0x00492E50
// ---------------------------------------------------------------------------

/// Outcome of `sub_492E50`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sub492e50Outcome {
    pub cleared: [i32; 20],
    pub label_calls: Vec<(&'static str, i32, i32, i32)>,
    pub result: i32,
}

/// `sub_492E50` (0x00492E50): resets the 20-entry table at `dword_7293A0`,
/// clears `dword_729430` / `dword_729290`, sets `dword_729398 = 5`, and picks
/// the pause label.  The "mspause" label is chosen only when `dword_825D6C`
/// is set and either (flags bit 0 and state 3) or (flags bit 0 and state 4).
/// With the menu flag set the fallback additionally emits the "ad" label with
/// second argument 0.  The final step calls `sub_4920F0(&unk_68C870, 1)`.
pub fn sub_492e50(
    dword_825d6c: i32,
    flags: u8,
    state: i32,
    final_call: impl FnOnce() -> i32,
) -> Sub492e50Outcome {
    let mut calls = Vec::new();
    let special = dword_825d6c != 0 && (flags & 1) != 0 && (state == 3 || state == 4);
    if special {
        calls.push(("mspause", 1, 5, 1));
    } else {
        calls.push(("pause", 1, 5, 1));
        if dword_825d6c != 0 {
            calls.push(("ad", 0, 5, 1));
        }
    }
    Sub492e50Outcome {
        cleared: [0; 20],
        label_calls: calls,
        result: final_call(),
    }
}

// ---------------------------------------------------------------------------
// 0x00493DE0
// ---------------------------------------------------------------------------

/// State used by `sub_493DE0`'s lazy initialiser.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Sub493de0State {
    pub control: Option<u32>,
    pub owner: u32,
    pub word104: u16,
    pub word88: u16,
    pub base106: u16,
    pub base108: u16,
    pub coord12: u16,
    pub coord14: u16,
    pub ctrl34: u16,
    pub ctrl36: u16,
    pub target_word: i16,
    pub target_is_global: bool,
}

/// `sub_493DE0` (0x00493DE0): lazily creates the control at `a1+120`.  The
/// first allocation retry is preceded by the `sub_48F190` call; on success
/// the control gets `owner` at +40, its size words (+34/+36) are cleared and
/// `sub_48F100` / `sub_491BE0(.., 0)` run.  When `word104 != 0` the label
/// target is either local or, for `word88` 1, the pairfinal globals
/// `word_5BE930 = -175`, `word_5BE932 = 146` (`0x5BE930 = 0xFF51`,
/// `0x5BE932 = 0x0092`).  `word88 == 2` calls `sub_45ED40`.  The target word
/// is always cleared at the end.
pub fn sub_493de0(
    st: &mut Sub493de0State,
    mut alloc: impl FnMut() -> Option<u32>,
    mut emit: impl FnMut(&'static str),
) -> bool {
    if st.control.is_some() {
        return false;
    }
    st.control = alloc();
    if st.control.is_none() {
        emit("sub_48F190");
        st.control = alloc();
        st.owner = 1;
        st.coord12 = st.base106;
        st.coord14 = st.base108;
        st.ctrl34 = 0;
        st.ctrl36 = 0;
        emit("sub_48F100");
        emit("sub_491BE0(0)");
    }
    if st.word104 != 0 {
        st.ctrl34 = st.base106;
        st.ctrl36 = st.base108;
        st.target_is_global = false;
        match st.word88 {
            0 => {}
            1 => {
                st.coord12 = (-175i16) as u16;
                st.coord14 = 146;
                st.target_is_global = true;
            }
            2 => emit("sub_45ED40"),
            _ => {}
        }
        st.target_word = 0;
    }
    true
}

// ---------------------------------------------------------------------------
// 0x0049CE80
// ---------------------------------------------------------------------------

/// Numeric result of `sub_49CE80`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub49ce80Result {
    pub y: i32,
    pub dim: bool,
    pub alpha: i32,
    /// `(bar_top, bar_top_alt, text_colour, white, normal_colour)`.
    pub colours: [i32; 5],
}

/// `sub_49CE80` (0x0049CE80): option-row colour / alpha decision.  The row is
/// dimmed (`alpha = 102` instead of 255) when `sub_490430()` or the inverse
/// `sub_4AA050` is set, when the float bit pattern is zero, or when the
/// float value exceeds `a4`.  `sub_4AA380()` (if not 255) can lower alpha.
/// Dim colours are `(alpha<<24) | 0xFF0000 / 0xFF8000 / 0x64FC6 / 0x43B97 /
/// 0xFFFFFF`; the un-dimmed constants are `0xFFFF0000`, `0xFFFF8000`,
/// `0xFF064FC6`, `0xFF043B97`, `0x5A0000FF`.  The Y coordinate is the
/// signed word at `0x5B9256 + 2*index` plus 8.
pub fn sub_49ce80(
    index: i32,
    a2: f32,
    a3_bits: u32,
    a4: f32,
    sub_490430: bool,
    sub_4aa050: bool,
    sub_4aa380: i32,
    text_metric: i16,
) -> Sub49ce80Result {
    let y = text_metric as i32 + 8;
    let a3 = f32::from_bits(a3_bits);
    let mut dim = false;
    if sub_490430 || !sub_4aa050 {
        dim = true;
    }
    if (a3_bits & 0x7FFF_FFFF) == 0 {
        dim = true;
    }
    if a3 as f64 > a4 as f64 {
        dim = true;
    }
    let mut alpha = if dim { 102 } else { 255 };
    if sub_4aa380 != 255 && sub_4aa380 < alpha {
        alpha = sub_4aa380;
    }
    let mut c = [
        0xFFFF0000u32 as i32,
        0xFFFF8000u32 as i32,
        0xFF064FC6u32 as i32,
        0x59FFFFFFu32 as i32,
        0xFF043B97u32 as i32,
    ];
    if dim {
        let a = (alpha as u32) << 24;
        c[0] = (a | 0x00FF0000) as i32;
        c[1] = (a | 0x00FF8000) as i32;
        c[2] = (a | 0x00064FC6) as i32;
        c[3] = (a | 0x00FFFFFF) as i32;
        c[4] = (a | 0x00043B97) as i32;
    }
    let _ = a2;
    let _ = index;
    Sub49ce80Result {
        y,
        dim,
        alpha,
        colours: [c[0], c[1], c[2], c[3], c[4]],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32, tol: f32) -> bool {
        (a - b).abs() <= tol
    }

    #[test]
    fn batch211_sub_480890_columns_and_distribution_match_constants() {
        let heights = [20i16, 30, 10];
        let input = Sub480890Input {
            count: 3,
            visible: &[true, true, true],
            heights: &heights,
            box_y: [0.0, 100.0, 50.0, 400.0],
            anchor_x: 320,
            bold_mode: false,
        };
        let mut rects = [Rect16::default(); 3];
        sub_480890_columns(&input, &mut rects, 1);
        assert_eq!(
            rects[0],
            Rect16 {
                x: -55,
                y: 311,
                w: 25,
                h: 17
            }
        );
        assert_eq!(
            rects[1],
            Rect16 {
                x: -25,
                y: 311,
                w: 35,
                h: 17
            }
        );
        assert_eq!(
            rects[2],
            Rect16 {
                x: 5,
                y: 311,
                w: 15,
                h: 17
            }
        );

        let bold = Sub480890Input {
            count: 1,
            visible: &[true],
            heights: &[20],
            box_y: [0.0, 0.0, 100.0, 100.0],
            anchor_x: 320,
            bold_mode: true,
        };
        let mut one = [Rect16::default(); 1];
        sub_480890_columns(&bold, &mut one, 1);
        // metric 20 + 48 = 68 wide, 30 high, x = (100 - 15) - 30 = 55,
        // y = 320 - 34 + 8 = 294.
        assert_eq!(
            one[0],
            Rect16 {
                x: 55,
                y: 294,
                w: 68,
                h: 30
            }
        );

        // Without a4: step = (400-100)/(3+1) = 75, x = 50-15-30 = 5.
        let mut distributed = [Rect16::default(); 3];
        sub_480890_columns(&input, &mut distributed, 0);
        assert_eq!(
            distributed[0],
            Rect16 {
                x: 5,
                y: 183,
                w: 20,
                h: 30
            }
        );
        assert_eq!(
            distributed[1],
            Rect16 {
                x: 5,
                y: 258,
                w: 30,
                h: 30
            }
        );
        assert_eq!(
            distributed[2],
            Rect16 {
                x: 5,
                y: 333,
                w: 10,
                h: 30
            }
        );

        // Two-row bold mode nudge: row 0 -10, row 1 +10.
        let two = Sub480890Input {
            count: 2,
            visible: &[true, true],
            heights: &[10, 10],
            box_y: [0.0, 100.0, 50.0, 400.0],
            anchor_x: 320,
            bold_mode: true,
        };
        let mut pair = [Rect16::default(); 2];
        sub_480890_columns(&two, &mut pair, 0);
        assert_eq!(pair[0].y, 198);
        assert_eq!(pair[1].y, 318);
    }

    #[test]
    fn batch211_sub_4829e0_colors_and_label_offsets() {
        let colors = Sub4829e0Colors {
            alt_selected: -1,
            alt_normal: -13305387,
            normal_selected: 0x1111,
            normal_normal: 0x2222,
        };
        let (result, out) = sub_4829e0_items(
            &[true, false, true, true],
            2,
            true,
            colors,
            &[
                LabelKind::Present,
                LabelKind::Absent,
                LabelKind::Empty,
                LabelKind::Absent,
            ],
            &[0x0010_0000, 0, 0x0020_0000, 0x0030_0000],
            4,
        );
        assert_eq!(result, 3);
        assert_eq!(out.len(), 3);
        assert_eq!(
            out[0],
            Sub4829e0Item {
                color: -13305387,
                x: 0x10
            }
        );
        assert_eq!(
            out[1],
            Sub4829e0Item {
                color: -1,
                x: 0x20 + 3
            }
        );
        assert_eq!(
            out[2],
            Sub4829e0Item {
                color: -13305387,
                x: 0x30
            }
        );
        let (_, normal) = sub_4829e0_items(
            &[true, true],
            1,
            false,
            colors,
            &[LabelKind::Absent, LabelKind::Absent],
            &[0, 0],
            2,
        );
        assert_eq!(normal[0].color, 0x2222);
        assert_eq!(normal[1].color, 0x1111);
    }

    #[test]
    fn batch211_sub_4844e0_clamps_selection_and_applies_signed_steps() {
        let mut events: Vec<(&'static str, f32, f32)> = Vec::new();
        let mut selection = -1;
        let mut c54 = 127.5f32;
        let mut c58 = 352.5f32;
        let r = sub_4844e0_step(
            3,
            8,
            &mut selection,
            0,
            &mut c54,
            &mut c58,
            true,
            |n, a, b| events.push((n, a, b)),
        );
        assert_eq!(r, 0);
        assert_eq!(selection, 3);
        assert!(events.iter().any(|e| e.0 == "sub_42E0F0(36,127,-1)"));
        assert_eq!(events[0].0, "dword_726C1C");
        let after_add = events
            .iter()
            .find(|e| e.0.starts_with("add(c54=-75"))
            .unwrap();
        assert!(close(after_add.1, 52.5, 0.0));
        assert!(close(after_add.2, 354.5, 0.0));
        assert_eq!(c54.to_bits(), 127.5f32.to_bits());
        assert_eq!(c58.to_bits(), 352.5f32.to_bits());
        // out of range resets; no sub_480C70 when paused.
        let mut selection = 5;
        let mut c54 = 0.0;
        let mut c58 = 0.0;
        sub_4844e0_step(
            9,
            8,
            &mut selection,
            1,
            &mut c54,
            &mut c58,
            false,
            |_, _, _| {},
        );
        assert_eq!(selection, -1);
    }

    #[test]
    fn batch211_sub_486780_decides_flag_and_name_branches() {
        let mut events = Vec::new();
        let (_, flag, name) = sub_486780(3, 0, Some("x"), true, |_| 7, |e| events.push(e));
        assert_eq!((flag, name.as_str()), (1, ""));
        let (_, flag, _) = sub_486780(1, 1, None, false, |_| 7, |_| {});
        assert_eq!(flag, 1);
        let (_, flag, _) = sub_486780(1, 0, Some(""), false, |_| 7, |_| {});
        assert_eq!(flag, 0);
        let mut calls = Vec::new();
        events.clear();
        let (ret, flag, name) = sub_486780(
            1,
            0,
            Some("car"),
            true,
            |k| {
                calls.push(k);
                7
            },
            |e| events.push(e),
        );
        assert_eq!(ret, 0);
        assert_eq!(flag, 0);
        assert_eq!(name, "car");
        assert_eq!(calls, vec![0, 1, 2]);
        assert_eq!(events, vec!["sub_481A00(1,...,2,0,0,0,sub_4866B0)"]);
        events.clear();
        calls.clear();
        sub_486780(
            1,
            0,
            Some("car"),
            false,
            |k| {
                calls.push(k);
                7
            },
            |e| events.push(e),
        );
        assert_eq!(calls, vec![1]);
        assert_eq!(events, vec!["dword_7274B8", "sub_481E40(2,0,0,256,0)"]);
        assert_eq!(sub_486780(0, 0, Some("car"), false, |_| 0, |_| {}).1, 0);
    }

    #[test]
    fn batch211_sub_489980_comparator_matches_index_string_int_and_float_rules() {
        assert_eq!(sub_489980_index_compare(5, 3), 1);
        assert_eq!(sub_489980_index_compare(3, 3), 0);
        assert_eq!(sub_489980_index_compare(2, 3), -1);
        assert_eq!(
            sub_489980_compare(0, false, Some("abc"), Some("abd"), |_| 0),
            -1
        );
        assert_eq!(
            sub_489980_compare(0, false, Some("abd"), Some("abc"), |_| 0),
            1
        );
        assert_eq!(
            sub_489980_compare(1, false, Some("10"), Some("9"), |_| 0),
            1
        );
        assert_eq!(
            sub_489980_compare(1, false, Some("junk"), Some("9"), |_| 0),
            -9
        );
        assert_eq!(
            sub_489980_compare(1, false, Some("junk"), Some("bad"), |_| 0),
            0
        );
        assert_eq!(
            sub_489980_compare(2, false, Some("1.5"), Some("2.5"), |_| 0),
            -1
        );
        // swap=true exchanges the two texts before the comparator runs.
        assert_eq!(
            sub_489980_compare(1, true, Some("10"), Some("9"), |_| 0),
            -1
        );
        assert_eq!(sub_489980_compare(4, false, None, None, |k| k * 10), 40);
        assert_eq!(sub_489980_compare(9, false, None, None, |_| 99), 0);
        let _ = sub_489980_compare(2, false, Some("NaN"), Some("1"), |_| 0);
    }

    #[test]
    fn batch211_sub_48da70_button_bits_and_derived_counters() {
        let mut g = Da70Globals::default();
        let mut b = Da70Buttons {
            opponent_present: true,
            copradar_present: true,
            splittime_present: true,
            damage_present: true,
            map_present: true,
            ..Default::default()
        };
        let d = sub_48da70(&mut g, &mut b);
        assert_eq!(b.map_value, 0.0);
        assert_eq!(d.dword_728b1c, 2);
        assert_eq!(d.dword_728b20, 2);
        assert_eq!(d.dword_728b28, 2);
        assert_eq!(d.dword_728b38, 1);
        assert_eq!(d.dword_728b2c, 1);
        assert_eq!(d.dword_728b34, 3);
        assert_eq!(d.tape_step, 0.6);
        assert_eq!(b.damage_flags & 1, 0);

        // Radar branch: racer flags bit 0x20, all three buttons.
        let mut g = Da70Globals::default();
        g.racer0_flags |= 0x20;
        g.unk_7c3e70 = 2.5;
        let mut b = Da70Buttons {
            opponent_present: true,
            opponent_flags: 0x02,
            copradar_present: true,
            copradar_flags: 0x80,
            splittime_present: true,
            ..Default::default()
        };
        let d = sub_48da70(&mut g, &mut b);
        assert_eq!(b.opponent_flags, 0x82);
        assert_eq!(b.copradar_flags, 0);
        assert_eq!(b.splittime_flags, 1);
        assert_eq!(d.dword_728b30, 1);
        assert_eq!(d.dword_728b2c, 0);
        assert_eq!(d.dword_728b34, 0);
        assert!(close(d_map(&mut g, &mut b), 0.5, 1e-7));

        // dword_7CB0B8 forces buttons on and clears both markers.
        let mut g = Da70Globals::default();
        g.dword_7cb0b8 = 1;
        g.dword_661a64 = 1;
        let mut b = Da70Buttons {
            opponent_present: true,
            copradar_present: true,
            ..Default::default()
        };
        sub_48da70(&mut g, &mut b);
        assert_eq!(b.opponent_flags, 1);
        assert_eq!(b.copradar_flags, 1);
        assert_eq!((g.unk_7c3e4c, g.unk_7c3e50), (0, 0));
    }

    fn d_map(g: &mut Da70Globals, b: &mut Da70Buttons) -> f32 {
        b.map_present = true;
        sub_48da70(g, b).tape_step;
        b.map_value
    }

    #[test]
    fn batch211_sub_48e130_segment_counter_rolls_over_at_36_ticks() {
        let mut st = AudioSegmentState {
            dword_728cd8: 1,
            ..Default::default()
        };
        let mut events = Vec::new();
        for k in 0..35 {
            sub_48e130_step(&mut st, true, true, |e| events.push((k, e)));
        }
        assert_eq!(st.dword_728ce4, 1);
        assert_eq!(st.dword_728ce0, 35);
        assert_eq!(st.dword_728cd4, 0);
        events.clear();
        sub_48e130_step(&mut st, true, true, |e| events.push((0, e)));
        assert_eq!(st.dword_728ce0, 0);
        assert_eq!(st.dword_728cd4, 1);
        assert_eq!(st.dword_728ce4, 0);
        assert!(events.iter().any(|e| e.1 == "sub_540E30"));
        assert!(events.iter().any(|e| e.1 == "sub_526230"));

        // Fast-forward the remaining three segments: fourth advance clears all.
        let mut last_events = Vec::new();
        for _ in 0..(35 * 3 + 3) {
            sub_48e130_step(&mut st, true, true, |e| last_events.push(e));
        }
        assert_eq!(st.dword_728cd4, 0);
        assert_eq!(st.dword_728cd8, 0);
        assert!(last_events.iter().any(|e| *e == "sub_52AD90"));
    }

    #[test]
    fn batch211_sub_48fea0_mode_masks_and_values() {
        for mode in [0, 1, 2, 3, 4] {
            let mut mb = Fea0Control {
                flags: 0x80,
                value: 9,
            };
            let mut mc = Fea0Control {
                flags: 0x81,
                value: 9,
            };
            let mut g1 = Fea0Control {
                flags: 0x80,
                value: 9,
            };
            let mut g2 = Fea0Control {
                flags: 0x80,
                value: 9,
            };
            sub_48fea0_apply(mode, &mut mb, &mut mc, &mut g1, &mut g2);
            let standard = mode == 1 || mode == 2;
            assert_eq!(g1.flags & 0x80 != 0, !standard);
            assert_eq!(g2.flags & 0x80 != 0, !standard);
            assert_eq!(g1.value, if standard { 1 } else { 0 });
            if mode == 3 {
                assert_eq!(mb.flags, 0x81);
                assert_eq!(mc.flags, 0x81);
            } else {
                assert_eq!(mb.flags, 0x80);
                assert_eq!(mc.flags, 0x00);
            }
        }
    }
}

#[cfg(test)]
mod tests_b {
    use super::*;

    #[test]
    fn batch211_sub_490620_prev_wraps_skips_and_saves() {
        let items = [
            NavItem {
                available: true,
                flags: 0,
            },
            NavItem {
                available: false,
                flags: 0,
            },
            NavItem {
                available: true,
                flags: 0,
            },
        ];
        let mut st = NavState {
            col: 0,
            current: 2,
            saved: 0,
        };
        let mut ev = Vec::new();
        assert!(sub_490620_prev(&items, &mut st, false, |e| ev.push(e)));
        assert_eq!(st.current, 0);
        assert_eq!(st.saved, 2);
        assert_eq!(ev, vec!["sub_490570", "sub_490290"]);

        let mut st = NavState {
            col: 0,
            current: 0,
            saved: 0,
        };
        sub_490620_prev(&items, &mut st, false, |_| {});
        assert_eq!(st.current, 2);
        assert_eq!(st.saved, 0);

        let mut st = NavState {
            col: 1,
            current: 0,
            saved: 100,
        };
        sub_490620_prev(&items, &mut st, false, |_| {});
        assert_eq!(st.current, 2);
        assert_eq!(st.saved, 0);

        let mut st = NavState {
            col: 0,
            current: 2,
            saved: 1,
        };
        assert!(!sub_490620_prev(&items, &mut st, true, |_| {}));
        assert_eq!(
            st,
            NavState {
                col: 0,
                current: 2,
                saved: 1
            }
        );

        let skip = [
            NavItem {
                available: true,
                flags: 0x99,
            },
            NavItem {
                available: true,
                flags: 0,
            },
        ];
        let mut st = NavState {
            col: 0,
            current: 1,
            saved: 0,
        };
        sub_490620_prev(&skip, &mut st, false, |_| {});
        assert_eq!(st.current, 1);
        let mut st = NavState {
            col: 0,
            current: 0,
            saved: 0,
        };
        sub_490620_prev(&skip, &mut st, false, |_| {});
        assert_eq!(st.current, 1);
    }

    #[test]
    fn batch211_sub_490950_next_wraps_and_restores_selection() {
        let items = [
            NavItem {
                available: true,
                flags: 0,
            },
            NavItem {
                available: true,
                flags: 0,
            },
            NavItem {
                available: true,
                flags: 0,
            },
        ];
        let mut st = NavState {
            col: 0,
            current: 0,
            saved: 0,
        };
        let mut ev = Vec::new();
        assert!(sub_490950_next(&items, &mut st, false, |e| ev.push(e)));
        assert_eq!(st.current, 1);
        assert_eq!(st.saved, 0);
        assert_eq!(ev, vec!["sub_490570", "sub_490290"]);

        let mut st = NavState {
            col: 2,
            current: 2,
            saved: 0,
        };
        sub_490950_next(&items, &mut st, false, |_| {});
        assert_eq!(st.current, 0);
        assert_eq!(st.saved, 2);

        let items2 = [
            NavItem {
                available: true,
                flags: 0x99,
            },
            NavItem {
                available: true,
                flags: 0,
            },
            NavItem {
                available: true,
                flags: 0x80,
            },
        ];
        let mut st = NavState {
            col: 1,
            current: 0,
            saved: 100,
        };
        sub_490950_next(&items2, &mut st, false, |_| {});
        // col=1 is available so branch 1 is skipped?  The first call only
        // enters the restore branch when col is unavailable or current is 100.
        assert!(st.current == 1);

        let mut st = NavState {
            col: 0,
            current: 1,
            saved: 0,
        };
        sub_490950_next(
            &[
                NavItem {
                    available: true,
                    flags: 0,
                },
                NavItem {
                    available: true,
                    flags: 0,
                },
                NavItem {
                    available: false,
                    flags: 0,
                },
            ],
            &mut st,
            false,
            |_| {},
        );
        assert_eq!(st.current, 0);

        let mut st = NavState {
            col: 0,
            current: 1,
            saved: 0,
        };
        assert!(!sub_490950_next(&items, &mut st, true, |_| {}));
    }

    #[test]
    fn batch211_sub_490d60_key_dispatch_and_handler_paths() {
        let mut st = NavState {
            col: 0,
            current: 0,
            saved: 0,
        };
        let mut ev = Vec::new();
        let r = sub_490d60(0x4B00, &mut st, None, false, || None, |e| ev.push(e));
        assert_eq!(r.ret, 0);
        assert_eq!(r.sound, Some((36, 127)));
        assert_eq!(r.dispatch, Some("sub_490620"));
        assert_eq!(ev, vec!["sub_42E0F0(36,127)", "sub_490620"]);

        ev.clear();
        let r = sub_490d60(0x4C00, &mut st, None, false, || None, |e| ev.push(e));
        assert_eq!((r.ret, r.sound, r.dispatch), (0, None, None));
        let r = sub_490d60(0x4D00, &mut st, None, false, || None, |_| {});
        assert_eq!(r.dispatch, Some("sub_490950"));
        let r = sub_490d60(0x5000, &mut st, None, false, || None, |_| {});
        assert_eq!(r.dispatch, Some("sub_490950"));
        let r = sub_490d60(0x4800, &mut st, None, false, || None, |_| {});
        assert_eq!(r.dispatch, Some("sub_490620"));
        let r = sub_490d60(0x1B, &mut st, None, true, || None, |_| {});
        assert_eq!((r.ret, r.dispatch), (0, Some("sub_490320")));
        let r = sub_490d60(0x1B, &mut st, None, false, || None, |_| {});
        assert_eq!(
            (r.ret, r.sound, r.dispatch),
            (1, Some((3, 127)), Some("sub_490CA0_none"))
        );
        let mut ev = Vec::new();
        let r = sub_490d60(0x1B, &mut st, None, false, || Some((5, 2)), |e| ev.push(e));
        assert_eq!((r.ret, r.current, r.saved), (0, 5, 5));
        assert_eq!(ev, vec!["sub_42E0F0(3,127)"]);
        let r = sub_490d60(0x1B, &mut st, None, false, || Some((6, 7)), |_| {});
        assert_eq!((r.ret, r.current), (7, 6));

        let mut st = NavState {
            col: 0,
            current: 2,
            saved: 1,
        };
        let mut ev = Vec::new();
        let r = sub_490d60(13, &mut st, Some(3), false, || None, |e| ev.push(e));
        assert_eq!((r.ret, r.sound), (3, Some((37, 127))));
        assert_eq!(ev, vec!["sub_42E0F0(37,127)"]);
        let mut st = NavState {
            col: 0,
            current: 100,
            saved: 1,
        };
        let r = sub_490d60(13, &mut st, Some(3), false, || None, |_| {});
        assert_eq!((r.ret, r.sound, r.dispatch), (0, None, None));
    }

    #[test]
    fn batch211_sub_491f00_pump_order_and_mode_short_circuit() {
        use std::collections::HashMap;
        let mut seen: HashMap<&'static str, i32> = HashMap::new();
        let mut ev = Vec::new();
        let mut poll = |name: &'static str| {
            let c = seen.entry(name).or_insert(0);
            *c += 1;
            match name {
                "sub_5060C0" => *c == 1,
                "sub_460950" => *c == 1,
                _ => false,
            }
        };
        let called = sub_491f00(false, 0, true, false, &mut poll, |e| ev.push(e));
        assert!(called);
        let expected = vec![
            "sub_42E0F0(21,127)",
            "sub_4911E0",
            "sub_526460",
            "sub_4911E0",
            "sub_538150",
            "sub_491390",
            "sub_538170",
            "sub_4A9FE0",
            "sub_4A9FF0",
            "sub_4A9FD0",
            "dword_7419EC=0",
            "handler",
            "sub_491E60",
        ];
        assert_eq!(ev, expected);

        let mut ev = Vec::new();
        let called = sub_491f00(
            true,
            0,
            true,
            false,
            |_| panic!("no poll in mode"),
            |e| ev.push(e),
        );
        assert!(called);
        assert_eq!(ev, vec!["handler", "sub_491E60"]);

        let mut ev = Vec::new();
        let called = sub_491f00(
            false,
            9,
            false,
            true,
            |_| panic!("no poll on a2==9"),
            |e| ev.push(e),
        );
        assert!(!called);
        assert_eq!(ev, vec!["dword_7419EC=0", "sub_491E60"]);
    }

    #[test]
    fn batch211_sub_492e50_clears_table_and_selects_pause_label() {
        let out = sub_492e50(0, 1, 3, || 77);
        assert_eq!(out.cleared, [0; 20]);
        assert_eq!(out.label_calls, vec![("pause", 1, 5, 1)]);
        assert_eq!(out.result, 77);
        let out = sub_492e50(1, 1, 3, || 1);
        assert_eq!(out.label_calls, vec![("mspause", 1, 5, 1)]);
        let out = sub_492e50(1, 1, 4, || 1);
        assert_eq!(out.label_calls, vec![("mspause", 1, 5, 1)]);
        let out = sub_492e50(1, 0, 3, || 1);
        assert_eq!(out.label_calls, vec![("pause", 1, 5, 1), ("ad", 0, 5, 1)]);
        let out = sub_492e50(1, 1, 2, || 1);
        assert_eq!(out.label_calls, vec![("pause", 1, 5, 1), ("ad", 0, 5, 1)]);
    }

    #[test]
    fn batch211_sub_493de0_lazy_allocation_retry_and_global_target() {
        let mut st = Sub493de0State {
            base106: 10,
            base108: 20,
            ..Default::default()
        };
        let mut alloc_calls = 0;
        let mut ev = Vec::new();
        let ok = sub_493de0(
            &mut st,
            || {
                alloc_calls += 1;
                if alloc_calls == 1 {
                    None
                } else {
                    Some(0x1234)
                }
            },
            |e| ev.push(e),
        );
        assert!(ok);
        assert_eq!(st.control, Some(0x1234));
        assert_eq!((st.coord12, st.coord14), (10, 20));
        assert_eq!((st.ctrl34, st.ctrl36), (0, 0));
        assert_eq!(st.owner, 1);
        assert_eq!(ev, vec!["sub_48F190", "sub_48F100", "sub_491BE0(0)"]);
        assert!(!sub_493de0(&mut st, || Some(9), |_| {}));

        let mut st = Sub493de0State {
            control: None,
            word104: 1,
            word88: 1,
            base106: 11,
            base108: 22,
            coord12: 4,
            coord14: 5,
            target_word: 9,
            ..Default::default()
        };
        assert!(sub_493de0(&mut st, || Some(5), |_| {}));
        assert_eq!((st.ctrl34, st.ctrl36), (11, 22));
        assert!(st.target_is_global);
        assert_eq!((st.coord12, st.coord14), (0xFF51, 146));
        assert_eq!(st.target_word, 0);

        let mut st = Sub493de0State {
            control: None,
            word104: 1,
            word88: 2,
            base106: 1,
            base108: 2,
            coord12: 4,
            coord14: 5,
            target_word: 9,
            ..Default::default()
        };
        let mut ev = Vec::new();
        assert!(sub_493de0(&mut st, || Some(5), |e| ev.push(e)));
        assert_eq!(ev, vec!["sub_45ED40"]);
        assert!(!st.target_is_global);
        assert_eq!((st.coord12, st.coord14), (4, 5));
        assert_eq!(st.target_word, 0);
    }

    #[test]
    fn batch211_sub_49ce80_alpha_and_palette_thresholds() {
        let normal = sub_49ce80(0, 0.5, 0.25f32.to_bits(), 1.0, false, true, 255, 10);
        assert_eq!(normal.y, 18);
        assert!(!normal.dim);
        assert_eq!(normal.alpha, 255);
        assert_eq!(normal.colours[0], -65536);
        assert_eq!(normal.colours[1], -32768);
        assert_eq!(normal.colours[2], -16363578);
        assert_eq!(normal.colours[3], 1509949439);
        assert_eq!(normal.colours[4], -16499817);

        let dim = sub_49ce80(0, 0.5, 0.0f32.to_bits(), 1.0, false, true, 255, 10);
        assert!(dim.dim);
        assert_eq!(dim.alpha, 102);
        assert_eq!(dim.colours[0] as u32, 0x66FF0000);
        assert_eq!(dim.colours[1] as u32, 0x66FF8000);
        assert_eq!(dim.colours[2] as u32, 0x66064FC6);
        assert_eq!(dim.colours[3] as u32, 0x66FFFFFF);
        assert_eq!(dim.colours[4] as u32, 0x66043B97);
        assert!(sub_49ce80(0, 0.5, 0x8000_0000, 1.0, true, false, 255, 10).dim);
        assert!(sub_49ce80(0, 0.5, 1.5f32.to_bits(), 1.0, false, true, 255, 10).dim);
        assert!(sub_49ce80(0, 0.5, 0.5f32.to_bits(), 1.0, false, false, 255, 10).dim);
        let clamped = sub_49ce80(0, 0.5, 0.0f32.to_bits(), 1.0, false, true, 80, 10);
        assert_eq!(clamped.alpha, 80);
        assert_eq!(clamped.colours[0] as u32, 0x50FF0000);
    }
}

// ---------------------------------------------------------------------------
// 0x004A0780
// ---------------------------------------------------------------------------

/// Outcome of `sub_4A0780`.
#[derive(Debug, Clone, PartialEq)]
pub struct Sub4a0780Outcome {
    pub ret: i32,
    pub out_flag: u8,
    pub dword_72b654: u32,
    pub dword_7c4b80: i32,
    pub dword_7c4ce0: i32,
    pub dword_7c4cdc: i32,
    pub dword_7c4b40: i32,
    pub dword_7c4b94: i32,
    pub dword_682310: i32,
    /// `(float)v24`, passed to `sub_49F820`.
    pub v19_bits: u32,
}

/// `sub_4A0780` (0x004A0780): race preview state.  When the preview count
/// `v23 = sub_4A1620()` is at least 12 the screen bails out with return 0 and
/// `*(a2)=0`, storing the `sub_530080(1)` handle in `dword_72B654` and
/// calling `sub_481E40(..., 192, ...)`.  Otherwise it returns 5, sets
/// `*(a2)=1`, writes the track id (`dword_7C4B80 = v17`), the course value
/// from `dword_68BE08[0]`, and either stores `unk_679522 >> 16` in
/// `dword_7C4CDC` (non-zero preview) or clears `dword_7C4B40`/`94` and sets
/// `dword_682310 = 1`.
#[allow(clippy::too_many_arguments)]
pub fn sub_4a0780(
    v23: i32,
    v17: i32,
    v24: i32,
    resource_one: u32,
    dword_68be08_0: i32,
    unk_679522: i32,
    mut emit: impl FnMut(&'static str),
) -> Sub4a0780Outcome {
    if v23 >= 12 {
        emit("sub_530080(1)");
        emit("sub_481E40(...,192,...)");
        return Sub4a0780Outcome {
            ret: 0,
            out_flag: 0,
            dword_72b654: resource_one,
            dword_7c4b80: 0,
            dword_7c4ce0: 0,
            dword_7c4cdc: 0,
            dword_7c4b40: 0,
            dword_7c4b94: 0,
            dword_682310: 0,
            v19_bits: 0,
        };
    }
    emit("sub_4534E0");
    emit("sub_4522C0");
    emit("sub_49F820");
    emit("sub_476730(2)");
    emit("sub_477540");
    emit("sub_4509D0");
    emit("sub_5057A0");
    emit("sub_450FC0(1)");
    let mut out = Sub4a0780Outcome {
        ret: 5,
        out_flag: 1,
        dword_72b654: 0,
        dword_7c4b80: v17,
        dword_7c4ce0: dword_68be08_0,
        dword_7c4cdc: 0,
        dword_7c4b40: 0,
        dword_7c4b94: 0,
        dword_682310: 0,
        v19_bits: (v24 as f32).to_bits(),
    };
    if v23 != 0 {
        out.dword_7c4cdc = unk_679522 >> 16;
        emit("sub_477220");
        emit("sub_4C2870");
        emit("sub_5057A0");
    } else {
        out.dword_7c4b40 = 0;
        out.dword_7c4b94 = 0;
        out.dword_682310 = 1;
        emit("sub_464850");
    }
    out
}

// ---------------------------------------------------------------------------
// 0x004A1F50
// ---------------------------------------------------------------------------

/// State installed by `sub_4A1F50`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub4a1f50Outcome {
    pub ret: i32,
    pub dword_72b830: i32,
    pub dword_72b82c: i32,
    pub dword_72b83c: i32,
    pub dword_5b874c: i32,
    /// `sub_47EE80(..., "aShowcase3dcar")[67] = sub_541110`.
    pub showcase_index: u32,
    pub showcase_callback: u32,
    /// `sub_47EE80(..., "aStatschoice")[22] = sub_540FC0`.
    pub stats_index: u32,
    pub stats_callback: u32,
    /// `*(dword_5B876C + 68) = sub_4A1EE0`.
    pub tail_index: u32,
    pub tail_callback: u32,
}

/// `sub_4A1F50` (0x004A1F50): installs the showcase / stats callbacks and
/// initialises the `dword_72B830` pair.  `sub_4A1A10` is queried twice; only
/// a non-`-1` first result overwrites `dword_72B830`.  All other constants
/// (`67`, `22`, `22`, `68`, callbacks `0x541110` / `0x540FC0` / `0x4A1EE0`)
/// are the decompiled literals.
pub fn sub_4a1f50(
    init_830: i32,
    dword_72b834: i32,
    mut probe: impl FnMut() -> i32,
) -> Sub4a1f50Outcome {
    let mut out = Sub4a1f50Outcome {
        ret: 0,
        dword_72b830: init_830,
        dword_72b82c: init_830,
        dword_72b83c: dword_72b834,
        dword_5b874c: 1,
        showcase_index: 67,
        showcase_callback: 0x541110,
        stats_index: 22,
        stats_callback: 0x540FC0,
        tail_index: 68,
        tail_callback: 0x4A1EE0,
    };
    if probe() != -1 {
        out.dword_72b830 = probe();
    }
    out.dword_72b82c = out.dword_72b830;
    out
}

// ---------------------------------------------------------------------------
// 0x004A5AA0
// ---------------------------------------------------------------------------

/// Inputs of the `sub_4A5AA0` widget draw.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sub4a5aa0Input {
    pub byte8: u8,
    pub byte11: u8,
    pub a2: i32,
    pub int10: i32,
    pub int12: i32,
    pub int92: i32,
    pub int94: i32,
    pub int98: i32,
    pub int100: i32,
    pub word102: u16,
    pub has_text_ptr: bool,
    /// First word produced by `sub_49EE90` when the text pointer exists.
    pub text_height_out: u16,
}

/// Numeric result of the `sub_4A5AA0` option-row widget.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub4a5aa0Result {
    pub text_color: i32,
    pub v11: i32,
    pub v12: i32,
    pub word94: u16,
    /// `(v14, v15)` when the non-disabled branch with `a2 != 0` ran.
    pub frame_colors: Option<(i32, i32)>,
    pub colors_enabled: bool,
    pub a3_dst_offset: i32,
}

/// `sub_4A5AA0` (0x004A5AA0): list-entry drawing state.  Text colour is `-1`
/// when flag 0x20 is set, else `-13305387`, and becomes `-16758122` when flag
/// byte 8 bit 0 is set.  In the non-disabled branch with `a2 != 0` the frame
/// colours are `-1` / `-16364094`; the label width chooses `word102 ? -34 :
/// -33` style globals `dword_741420/741418` (`0x22` / `0x21` in pairfinal)
/// and `dword_74141C` (0x0D) is overridden by `dword_741424` (0x10) when
/// `(int100>>16)+(int98>>16) < int92>>16`.  Without a text pointer word 94 is
/// forced to 1; otherwise it is the word returned by `sub_49EE90`.
pub fn sub_4a5aa0(input: &Sub4a5aa0Input) -> Sub4a5aa0Result {
    let mut color = if (input.byte11 & 0x20) != 0 {
        -1
    } else {
        -13305387
    };
    if (input.byte8 & 1) != 0 {
        color = -16758122;
    }
    let enabled = (input.byte11 & 0x20) == 0;
    let frame_colors = if enabled && input.a2 != 0 {
        Some((-1, -16364094))
    } else {
        None
    };
    let mut v11 = 0x21;
    let mut v12 = 0x0D;
    if input.a2 != 0 {
        if input.word102 != 0 {
            v11 = 0x22;
        }
        if (input.int100 >> 16) + (input.int98 >> 16) < (input.int92 >> 16) {
            v12 = 0x10;
        }
    }
    let word94 = if input.has_text_ptr {
        input.text_height_out
    } else {
        1
    };
    Sub4a5aa0Result {
        text_color: color,
        v11,
        v12,
        word94,
        frame_colors,
        colors_enabled: enabled,
        a3_dst_offset: 0x1C,
    }
}

// ---------------------------------------------------------------------------
// 0x004AD3E0
// ---------------------------------------------------------------------------

/// Outcome of the table lookup in `sub_4AD3E0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub4ad3e0Result {
    pub index: u16,
    pub word108: u16,
    pub word110: u16,
    pub word112: u16,
    pub word12: u16,
    pub word14: u16,
    pub word126: u16,
    pub word128: u16,
    pub tr_text: Option<&'static str>,
}

/// `sub_4AD3E0` (0x004AD3E0): option-row descriptor lookup.  The first table
/// entry whose name matches `wanted` (18-byte stride) becomes
/// `*(word*)(a1+104)`; a missing name becomes index 0.  In the normal mode
/// (`dword_729284 == 0`) the three availability words are set from the
/// table's bool columns via `sub_534620` (0 when absent), indices 1 / 3 / 20
/// copy `word_5B9258` / `word_5B926E` to `+12/+14/+126/+128`, and index 18
/// formats `"trri"`/`"trli"` depending on flag 0x20 and stores a resource
/// handle unless the low bit of `dword_8287C0` is set.
#[allow(clippy::too_many_arguments)]
pub fn sub_4ad3e0(
    names: &[Option<&str>],
    wanted: Option<&str>,
    normal_mode: bool,
    avail: [bool; 3],
    count_value: u16,
    table12: &[i16],
    table14: &[i16],
    flags11: u8,
    dword_8287c0_bit0: bool,
) -> Sub4ad3e0Result {
    let mut index: u16 = 0;
    let mut found = false;
    for (i, name) in names.iter().enumerate() {
        if name.is_none() {
            break;
        }
        if *name == wanted && wanted.is_some() {
            index = i as u16;
            found = true;
            break;
        }
    }
    if !found {
        index = 0;
    }
    let mut r = Sub4ad3e0Result {
        index,
        word108: 0,
        word110: 0,
        word112: 0,
        word12: 0,
        word14: 0,
        word126: 0,
        word128: 0,
        tr_text: None,
    };
    if !normal_mode {
        return r;
    }
    if avail[0] {
        r.word108 = count_value;
    }
    if avail[1] {
        r.word110 = count_value;
    }
    if avail[2] && !dword_8287c0_bit0 {
        r.word112 = count_value;
    }
    if index == 1 || index == 3 || index == 20 {
        r.word12 = table12[index as usize] as u16;
        r.word14 = table14[index as usize] as u16;
        r.word126 = r.word12;
        r.word128 = r.word14;
    }
    if index == 18 {
        let text = if (flags11 & 0x20) != 0 {
            "trri"
        } else {
            "trli"
        };
        r.tr_text = Some(text);
        if !dword_8287c0_bit0 {
            r.word112 = count_value;
        } else {
            r.word112 = 0;
        }
    }
    r
}

// ---------------------------------------------------------------------------
// 0x004AD680
// ---------------------------------------------------------------------------

/// `sub_4AD680` (0x004AD680): converts the selected car id into a localised
/// class label.  `"opcars"` subtracts 5, `"owned"` maps through
/// `dword_679588[]`, anything else is unchanged.  A non-negative result whose
/// `sub_473030` class is 0..3 maps to `"aaa"`, `"aa"`, `"a"`, `"b"` and is
/// shown with colour `-16032824` (`0xFF0B5BC8`) between two
/// `sub_49DBA0(0.3 / 0.0)` fades.
pub fn sub_4ad680(
    a2: i32,
    key: &str,
    id: i32,
    owned_lookup: impl FnOnce(i32) -> i32,
    class_of: impl FnOnce(i32) -> i32,
    mut emit: impl FnMut(&'static str),
) -> Option<(&'static str, i32)> {
    if a2 == 0 {
        return None;
    }
    let result = if key == "opcars" {
        id - 5
    } else if key == "owned" {
        owned_lookup(id)
    } else {
        id
    };
    if result < 0 {
        return None;
    }
    let class = class_of(result);
    if !(0..=3).contains(&class) {
        return None;
    }
    let text = ["aaa", "aa", "a", "b"][class as usize];
    emit("sub_49DBA0(0.30000001)");
    emit("sub_49F990(text,...,-16032824)");
    emit("sub_49DBA0(0.0)");
    Some((text, -16032824))
}

// ---------------------------------------------------------------------------
// 0x004AF450
// ---------------------------------------------------------------------------

/// Input words of the `sub_4AF450` option list (16-bit fields packed after
/// the descriptor header).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sub4af450Input {
    pub a2: i32,
    pub w38: i16,
    pub w40: i16,
    pub w42: i16,
    pub w44: i16,
    pub word12: i16,
    pub word14: i16,
    pub w106: i16,
    pub has_text_ptr: bool,
    pub count: i32,
    pub selected: i32,
    pub list_start: i32,
    pub list_end: i32,
    pub has_list: bool,
    pub has_more: bool,
    pub only_more_count: i32,
}

/// Result of `sub_4AF450`.
#[derive(Debug, Clone, PartialEq)]
pub struct Sub4af450Result {
    /// `[left, top, right, bottom]` as floats.
    pub rect: [f32; 4],
    pub colour: u32,
    pub label_xy: (i32, i32),
    pub label_color: i32,
    /// `(row index or -1, y, colour)`.
    pub rows: Vec<(i32, i32, i32)>,
}

/// `sub_4AF450` (0x004AF450): option-list geometry.  Rectangle top is
/// `w40 - 10`, bottom is `w40 + 10 + w42`, height is bumped to
/// `max(16*w106, w44)` and the right edge is `w38 + height`.  Selected rows
/// use `-1`, normal rows `-13305387`; the trailing "more" rows use
/// `-16758122` and start at `w38 + 57` stepping 16.  The row colours/offsets
/// and the 0x7E / 16 / 57 constants are decompiled literals.
pub fn sub_4af450(input: &Sub4af450Input) -> Sub4af450Result {
    let colour = (if input.a2 != 0 { -1i32 } else { -13305387i32 }) as u32 | 0xFF00_0000;
    let mut v3 = 16 * input.w106 as i32;
    if v3 <= input.w44 as i32 {
        v3 = input.w44 as i32;
    }
    let rect = [
        input.w38 as f32,
        input.w40 as f32 - 10.0,
        (input.w38 as i32 + v3) as f32,
        input.w40 as f32 + 10.0 + input.w42 as f32,
    ];
    let label_xy = (
        input.w42 as i32 / 2 + input.word12 as i32 + 26,
        input.word14 as i32 + 19,
    );
    let mut rows = Vec::new();
    let base_y = input.w38 as i32 + 57;
    if input.has_list {
        if input.has_text_ptr {
            // the count is the dword at +100; rows are clipped by `list_end`.
            for i in input.list_start..input.count {
                if i > input.list_end {
                    break;
                }
                let y = base_y + 16 * (i - input.list_start);
                let color = if i == input.selected { -1 } else { -13305387 };
                rows.push((i, y, color));
            }
        }
        if input.has_more {
            let mut y = base_y + 16 * rows.len() as i32;
            while y < input.w38 as i32 + v3 {
                rows.push((-1, y, -16758122));
                y += 16;
            }
        }
    } else if input.has_more {
        for i in 0..input.only_more_count {
            rows.push((i, base_y + 16 * i, -16758122));
        }
    }
    Sub4af450Result {
        rect,
        colour,
        label_xy,
        label_color: colour as i32,
        rows,
    }
}

// ---------------------------------------------------------------------------
// 0x004B2290
// ---------------------------------------------------------------------------

/// Cursor / inertia state of `sub_4B2290`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Sub4b2290State {
    pub pos_x: i32,
    pub pos_y: i32,
    pub flt_x: f32,
    pub flt_y: f32,
    pub captured: i32,
    pub last_mouse_x: i32,
    pub last_mouse_y: i32,
    pub flag8: u8,
    pub sub_4ec810_eq13: bool,
    pub mouse_x: i32,
    pub mouse_y: i32,
}

/// `sub_4B2290` (0x004B2290): drag / inertia update.  Both coordinates are
/// truncated after adding the float offsets to the integer position.  When
/// `sub_4EC810() == 13` and a2 is non-zero a new drag captures
/// `dword_741A44/48` and clears the float offsets (flag 0x20 set); while
/// captured, mouse deltas `dword_821B30 - old` / `dword_821B34 - old` are
/// added to the position.  Leaving mode 13 clears `dword_741A40` and flag
/// 0x20.  The layout call is `sub_4B1BA0(x, y, 192, 320, &x, &y, &zoom)`.
pub fn sub_4b2290(st: &mut Sub4b2290State, a2: i32, mut emit: impl FnMut(&'static str)) {
    st.pos_x = (st.pos_x as f64 + st.flt_x as f64) as i32;
    st.pos_y = (st.pos_y as f64 + st.flt_y as f64) as i32;
    emit("sub_4B2230");
    emit("sub_4B1BA0(192,320)");
    if st.captured != 0 {
        if !st.sub_4ec810_eq13 {
            st.captured = 0;
            st.flag8 &= !0x20u8;
            return;
        }
        st.pos_x += st.mouse_x - st.last_mouse_x;
        st.last_mouse_x = st.mouse_x;
        st.pos_y += st.mouse_y - st.last_mouse_y;
        st.last_mouse_y = st.mouse_y;
    } else if st.sub_4ec810_eq13 && a2 != 0 {
        st.last_mouse_x = st.mouse_x;
        st.flt_x = 0.0;
        st.last_mouse_y = st.mouse_y;
        st.flt_y = 0.0;
        st.captured = 1;
        st.flag8 |= 0x20;
        emit("sub_469170(6,0)");
    }
    emit("sub_537950");
}

// ---------------------------------------------------------------------------
// 0x004B8BB0
// ---------------------------------------------------------------------------

/// State of the `sub_4B8BB0` update.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Sub4b8bb0State {
    pub ptr244: u32,
    pub ptr248: u32,
    pub ptr252: u32,
    pub ctrl: Option<f32>,
    pub dword_92: Option<u32>,
    pub float160: f32,
    pub word200: u16,
    pub is_o: bool,
    pub dst152: [u32; 3],
    pub src164: [u32; 3],
    pub byte256: u8,
    pub copied_7992: bool,
    pub dword_96: Option<u32>,
}

/// `sub_4B8BB0` (0x004B8BB0): animation / latch update.  The function only
/// runs when `+248`, `+252` and `+244` are all non-zero.  The control
/// pointer at `+92` is allocated lazily and its float at +84 gives
/// `v12 = f84 + 1.0`, which raises `float160`.  Types 9/10 copy the 3 dwords
/// from `+164` to `+152` and add f84 to 160; type 11 with a text starting
/// with `'O'` does the same with `0.5 + f84*0.5` (pairfinal dbl_5989CA =
/// 0.5).  `byte256` copies 256 bytes of the control's 7992 table, otherwise
/// `sub_4EF920(data,1,0)` or `(0,1,0)` runs.  The +96 slot is allocated the
/// same way when zero.
pub fn sub_4b8bb0(
    st: &mut Sub4b8bb0State,
    mut fetch_ctrl: impl FnMut() -> Option<f32>,
    sub_4b8900_returns: bool,
    mut emit: impl FnMut(&'static str),
) -> bool {
    if st.ptr244 == 0 || st.ptr248 == 0 || st.ptr252 == 0 {
        return false;
    }
    if st.dword_92.is_none() {
        st.dword_92 = Some(1);
        if st.ctrl.is_none() {
            st.ctrl = fetch_ctrl();
        }
    }
    let Some(f84) = st.ctrl else {
        return false;
    };
    let v12 = f84 + 1.0;
    if st.float160 < v12 {
        st.float160 = v12;
    }
    if st.word200 == 9 || st.word200 == 10 {
        st.dst152 = st.src164;
        st.float160 = f84 + st.float160;
    }
    if st.word200 == 11 && st.is_o {
        st.dst152 = st.src164;
        st.float160 = 0.5 + f84 * 0.5 + st.float160;
    }
    if st.byte256 != 0 {
        st.copied_7992 = true;
        emit("qmemcpy(control+7992,256)");
    } else if sub_4b8900_returns {
        emit("sub_4EF920(data,1,0)");
    } else {
        emit("sub_4EF920(0,1,0)");
    }
    if st.dword_96.is_none() {
        st.dword_96 = Some(1);
        emit("sub_545990/sub_548660/sub_4EF280");
    }
    true
}

// ---------------------------------------------------------------------------
// 0x004BCF40 / 0x004BD1C0
// ---------------------------------------------------------------------------

/// One racer stats card consumed by `sub_4BCF40` / `sub_4BD1C0`.
#[derive(Debug, Clone, PartialEq)]
pub struct StatsCard {
    pub present: bool,
    /// `*(u32*)(card + 684)`; value 4 hides the card.
    pub kind684: i32,
    pub floats: Vec<f32>,
    pub ints: Vec<i32>,
}

/// A rendered stats row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatsRow {
    pub index: i32,
    pub y: i32,
    pub label_x: i32,
    pub value_x: i32,
    pub color: i32,
}

/// `sub_4BCF40` (0x004BCF40): draws the first present racer card's stat rows.
/// Mode 3 skips drawing.  The maximum value of the float vector selects the
/// highlighted row (`-1` vs `-15041429`), row Y starts at
/// `w48 + (w44 + w84 + w45 + w46) + 24` and steps 15; the row label is at
/// `x + 8`, the value at `x + (w47 + 1) - 8`.  The first present card ends
/// the outer loop, and kind 4 draws nothing.
#[allow(clippy::too_many_arguments)]
pub fn sub_4bcf40(
    mode234_selector: i32,
    w44: i32,
    w45: i32,
    w46: i32,
    w47: i32,
    w48: i32,
    w84: i32,
    w7: i32,
    count: i32,
    cards: &[StatsCard],
) -> Option<Vec<StatsRow>> {
    if mode234_selector == 3 {
        return None;
    }
    let v7 = w44 + w84 + w45 + w46;
    let v6 = w48 + v7;
    let v8 = w47 + 1;
    let _ = w7;
    for i in 0..count as usize {
        let Some(card) = cards.get(i) else { break };
        if !card.present {
            continue;
        }
        if card.kind684 == 4 {
            return Some(Vec::new());
        }
        let n = card.floats.len() as i32;
        let mut best = 0i32;
        let mut best_v = 0.0f32;
        for j in 0..n {
            let v = card.floats[j as usize];
            if v > best_v {
                best_v = v;
                best = j;
            }
        }
        let mut rows = Vec::new();
        for j in 0..n {
            let y = v6 + 24 + 15 * j;
            let color = if j == best { -1 } else { -15041429 };
            rows.push(StatsRow {
                index: j,
                y,
                label_x: v7 + 8,
                value_x: v7 + v8 - 8,
                color,
            });
        }
        return Some(rows);
    }
    None
}

/// `sub_4BD1C0` (0x004BD1C0): integer-min counterpart of `sub_4BCF40`.  The
/// minimum `card.ints[j]` starting from `card.ints[0]` is highlighted; the
/// layout uses `v6 = w48 + w7`, `v8 = w44 + w84 + w45` (no `w46`) and the
/// same 24 / 15 / 8 offsets.  First present card ends the outer loop.
#[allow(clippy::too_many_arguments)]
pub fn sub_4bd1c0(
    w44: i32,
    w45: i32,
    w48: i32,
    w7: i32,
    w84: i32,
    count: i32,
    cards: &[StatsCard],
) -> Option<Vec<StatsRow>> {
    let v7 = w48 + w7;
    let v8 = w44 + w84 + w45;
    for i in 0..count as usize {
        let Some(card) = cards.get(i) else { break };
        if !card.present {
            continue;
        }
        if card.kind684 == 4 {
            return Some(Vec::new());
        }
        let n = card.ints.len() as i32;
        let mut best = 0i32;
        let mut best_v = card.ints.first().copied().unwrap_or(0);
        for j in 0..n {
            let v = card.ints[j as usize];
            if v < best_v {
                best_v = v;
                best = j;
            }
        }
        let mut rows = Vec::new();
        for j in 0..n {
            let y = v7 + 24 + 15 * j;
            let color = if j == best { -1 } else { -15041429 };
            rows.push(StatsRow {
                index: j,
                y,
                label_x: v7 + 8,
                value_x: v7 + v8 - 8,
                color,
            });
        }
        return Some(rows);
    }
    None
}

// ---------------------------------------------------------------------------
// 0x004C37A0
// ---------------------------------------------------------------------------

/// Resource selected by the `sub_4C37A0` switch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sub4c37a0Resource {
    /// `sub_473410(code)` result.
    Resource(i32),
    /// Literal 500..503 stored directly.
    Literal(i32),
}

/// `sub_4C37A0` (0x004C37A0): mode -> icon resource mapping.  Every branch
/// writes `*(a1+20)`; afterwards `+32 = 1`, `+28 = 8`, `+24 = 0`, `+108 =
/// sub_4C30B0()`, `+32 = dword_7C4B48` (1 in pairfinal), `+44..+56 =
/// dword_7C4B54..60` (0), `+88/+96 = flt_5C3A30/38` (0) and `+92 =
/// dword_5C3A34` (0), `+36 = 0`.  The mapping table itself is pure.
pub fn sub_4c37a0_resource(mode: i32, a2: i32) -> Sub4c37a0Resource {
    use Sub4c37a0Resource::{Literal, Resource};
    match mode {
        0 | 1 => Resource(if a2 != 0 { 12 } else { 22 }),
        2 => {
            if a2 != 0 {
                Resource(20)
            } else {
                Literal(503)
            }
        }
        3 => {
            if a2 != 0 {
                Resource(20)
            } else {
                Literal(501)
            }
        }
        4 => Resource(if a2 != 0 { 32 } else { 22 }),
        5 => Resource(if a2 != 0 { 36 } else { 22 }),
        6 => {
            if a2 != 0 {
                Resource(32)
            } else {
                Literal(501)
            }
        }
        10 | 14 => {
            if a2 != 0 {
                Resource(32)
            } else {
                Literal(500)
            }
        }
        11 | 15 | 18 => {
            if a2 != 0 {
                Resource(36)
            } else if mode == 11 || mode == 15 {
                Literal(502)
            } else {
                Literal(503)
            }
        }
        12 | 16 => {
            if a2 != 0 {
                Resource(20)
            } else {
                Literal(503)
            }
        }
        13 | 17 => {
            if a2 != 0 {
                Resource(12)
            } else {
                Literal(501)
            }
        }
        _ => Literal(500),
    }
}

/// Fixed post-switch constants of `sub_4C37A0`.
pub const SUB_4C37A0_POST: [i32; 4] = [1, 8, 0, 0];

// ---------------------------------------------------------------------------
// 0x004CAB80
// ---------------------------------------------------------------------------

/// Clip bounds from the pairfinal globals (`0x680F78 = 0`, `0x680F7C = 3840`,
/// `0x680F80 = 120`, `0x680F84 = 2040`, `0x680F94 = 1.0`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClipBounds {
    pub x_min: f32,
    pub x_max: f32,
    pub y_min: f32,
    pub y_max: f32,
    pub w_limit: f32,
}

impl ClipBounds {
    pub const fn pairfinal() -> Self {
        Self {
            x_min: 0.0,
            x_max: 3840.0,
            y_min: 120.0,
            y_max: 2040.0,
            w_limit: 1.0,
        }
    }
}

/// `sub_4CAB80` (0x004CAB80): one corner's clip code.  A weight at or below
/// `1065352960` (`0x3F7FFF00` = 0.9999847412109375) yields bit 16; otherwise
/// `y < 120` sets 8, `y > 2040` sets 4, `x < 0` sets 1 and `x > 3840` sets
/// 2.  Those thresholds are the pairfinal values of `0x680F78..94`.
pub fn sub_4cab80_classify(x: f32, y: f32, w: f32, b: &ClipBounds) -> u8 {
    let w_threshold = f32::from_bits(0x3F7F_FF00);
    let _ = b.w_limit;
    if w <= w_threshold {
        return 16;
    }
    let mut flags = 0u8;
    if y < b.y_min {
        flags = 8;
    } else if y > b.y_max {
        flags = 4;
    }
    if x < b.x_min {
        flags |= 1;
    } else if x > b.x_max {
        flags |= 2;
    }
    flags
}

/// The gate around the `sub_4CAB80` work: `dword_7C4BEC == 1` and either
/// `dword_7C84A0 != 0` or (race selector 15 and road node in 906..=1064).
pub fn sub_4cab80_active(
    race_selector: i32,
    road_node: i32,
    dword_7c4bec: i32,
    dword_7c84a0: i32,
) -> bool {
    let mut on = dword_7c84a0 != 0;
    if race_selector == 15 && (906..=1064).contains(&road_node) {
        on = true;
    }
    dword_7c4bec == 1 && on
}

// ---------------------------------------------------------------------------
// 0x004D16B0
// ---------------------------------------------------------------------------

/// Copy the preset block `a3[520..585]` the way `sub_4D16B0` does: the first
/// dword goes to object offset 2080 (blob offset 0), followed by four
/// 64-byte blocks at object offsets 2084, 2148, 2212 and 2276.
pub fn sub_4d16b0_blob(a3_words: &[u32]) -> Option<Vec<u8>> {
    if a3_words.len() < 585 {
        return None;
    }
    let mut blob = Vec::with_capacity(260);
    blob.extend_from_slice(&a3_words[520].to_le_bytes());
    for block in 0..4 {
        let start = 521 + block * 16;
        for w in &a3_words[start..start + 16] {
            blob.extend_from_slice(&w.to_le_bytes());
        }
    }
    Some(blob)
}

/// State changed when `sub_4D16B0` activates the car preview record.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Sub4d16b0State {
    pub dword_7cbacc: i32,
    pub dword_7cbad4: i32,
    pub dword_7cbad8: i32,
    pub dword_7cbad0: Option<u32>,
    pub dword_7cbad4_after: i32,
}

/// `sub_4D16B0` (0x004D16B0): the activation guard is
/// `sub_54BE60(&v14) != 0 && v13 != 0 && v14 != 0`.  On the success path a
/// record is allocated, `dword_7CBAD8 = a1`, the four preset blocks are copied
/// (`sub_4EF280` + offsets 2080..2276), debug mode (`dword_8287C0 & 1`) takes
/// the `sub_54C0B0` / `sub_4690D0(...,2,4,0)` branch and otherwise
/// `sub_4EF920(a2,0,&unk_7EBADC)`; finally `dword_7CBAD4 = 0`,
/// `dword_7CBACC = 1` and `sub_4D1580` is called.  Returns false on any guard
/// failure without touching state.
pub fn sub_4d16b0_activate(
    st: &mut Sub4d16b0State,
    ok: bool,
    v13_nonzero: bool,
    v14_nonzero: bool,
    allocate: impl FnOnce() -> Option<u32>,
    a1: i32,
    lowbit_8287c0: bool,
    mut emit: impl FnMut(&'static str),
) -> bool {
    if !(ok && v13_nonzero && v14_nonzero) {
        return false;
    }
    let Some(handle) = allocate() else {
        return false;
    };
    st.dword_7cbad0 = Some(handle);
    st.dword_7cbad8 = a1;
    if lowbit_8287c0 {
        emit("sub_54C0B0");
        emit("sub_54C348");
        emit("sub_5553A0");
        emit("sub_4EEA10");
        emit("sub_4690D0(2,4,0)");
        emit("dword_9E8004");
    } else {
        emit("sub_54C0B0");
        emit("sub_4EF920(a2,0,&unk_7EBADC)");
    }
    st.dword_7cbad4 = 0;
    st.dword_7cbacc = 1;
    emit("sub_4D1580");
    true
}

// ---------------------------------------------------------------------------
// 0x004DAE30
// ---------------------------------------------------------------------------

/// One screen-space quad produced by `sub_4DAE30`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HudQuad {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// Layout result of `sub_4DAE30` (`v7..v10` are the rectangle returned by
/// `sub_4CEED0(4, ...)`).
#[derive(Debug, Clone, PartialEq)]
pub struct Sub4dae30Layout {
    pub v18: f32,
    pub v19: f32,
    pub v20: f32,
    pub v10: f32,
    pub quads: Vec<HudQuad>,
}

/// `sub_4DAE30` (0x004DAE30): builds the speedometer-style HUD strips.
/// Pairfinal constants: `0x7CB088 = 0x7CB08C = 4.5`, `0x599BA3 = 195`,
/// `0x599BA7 = 14`, `0x599BAB = 0.5`, `0x599BAF = 2`, `0x599BB3 = 4`,
/// `0x599BB7 = 9`, `0x599BBB = 45`, `0x599BBF = 3`, `0x599BC3 = 39`.
/// The base X is `(v9 - v7) * 0.5 + v7 - 0.5 * (4.5 * 195)`.  Base Y is
/// `4.5 * 2 + v8` when field +24 is non-zero, otherwise `4.5 * 4 = 18`,
/// plus `dword_853A9C * 0.5` (2160 -> 1080) when race mode is 1 and a1 == 1.
pub fn sub_4dae30_layout(
    v7: f32,
    v8: f32,
    v9: f32,
    field6_nonzero: bool,
    mode1_and_slot1: bool,
    dword_853a9c: f32,
) -> Sub4dae30Layout {
    let v20 = 4.5f32 * 195.0;
    let v10 = 4.5f32 * 14.0;
    let v18 = (v9 - v7) * 0.5 + v7 - 0.5 * v20;
    let mut v19 = if field6_nonzero {
        4.5f32 * 2.0 + v8
    } else {
        4.5f32 * 4.0
    };
    if mode1_and_slot1 {
        v19 += dword_853a9c * 0.5;
    }
    let mut quads = Vec::new();
    quads.push(HudQuad {
        x: v18,
        y: v19,
        w: 4.5 * 9.0,
        h: v10,
    });
    let second_x = v18 + 4.5 * 9.0;
    quads.push(HudQuad {
        x: second_x,
        y: v19,
        w: v10,
        h: v10,
    });
    let third_x = second_x + v10 + 4.5 * 3.0;
    quads.push(HudQuad {
        x: third_x,
        y: v19 + 4.5 * 2.0,
        w: 4.5 * 39.0,
        h: 4.5 * 9.0,
    });
    let strip_x0 = second_x + v10 + 4.5 * 45.0;
    for i in 0..8 {
        quads.push(HudQuad {
            x: strip_x0 + i as f32 * v10,
            y: v19,
            w: v10,
            h: v10,
        });
    }
    let final_x = strip_x0 + 8.0 * v10;
    quads.push(HudQuad {
        x: final_x,
        y: v19,
        w: 4.5 * 9.0,
        h: v10,
    });
    Sub4dae30Layout {
        v18,
        v19,
        v20,
        v10,
        quads,
    }
}

// ---------------------------------------------------------------------------
// 0x004DB680
// ---------------------------------------------------------------------------

/// Layout and layer selection of `sub_4DB680`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sub4db680Layout {
    pub x0: f32,
    pub x1: f32,
    pub y0: f32,
    pub y1: f32,
}

/// `sub_4DB680` (0x004DB680): rectangle from the screen size.  With
/// `w = dword_853A98` (pairfinal 3840) and `h = dword_853A9C` (2160), the
/// pairfinal doubles give `x0 = w * 0.3125 = 1200`, `x1 = w * 0.6875 = 2640`,
/// `y0 = h * 0.91 = 1965.6`, `y1 = h * 0.9975 = 2154.6`.  Four
/// `sub_4DB280` layers are selected by `v20 = dword_8290C8` (layer 0, then
/// kind 2 or 3 depending on `dword_8290AC`, then 4 and 5).  Text colour is
/// `-8815469` (`0xFF797C93`) or `-10066330` (`0xFF666666`) for the first
/// line, and `-2303144` (`0xFFDCDB58`) for the selected second line.
pub fn sub_4db680_layout(w: i32, h: i32) -> Sub4db680Layout {
    Sub4db680Layout {
        x0: w as f64 as f32 * 0.3125,
        x1: w as f64 as f32 * 0.6875,
        y0: h as f64 as f32 * 0.91,
        y1: h as f64 as f32 * 0.9975,
    }
}

/// `sub_4DB680` layer selector.
pub fn sub_4db680_layers(
    v20: i32,
    dword_8290ac: i32,
    sub_5121a0_nonzero: bool,
) -> Vec<(i32, bool, bool)> {
    let disabled = !sub_5121a0_nonzero;
    let mut v = vec![
        (0, v20 == 0, disabled),
        (if dword_8290ac != 0 { 2 } else { 3 }, v20 == 2, disabled),
        (4, v20 == 3, disabled),
        (5, v20 == 4, disabled),
    ];
    let _ = &mut v;
    v
}

// ---------------------------------------------------------------------------
// 0x004DC260
// ---------------------------------------------------------------------------

/// `sub_4DC260` (0x004DC260) clamp: `dword_7C3DB0` (and, in mode 1,
/// `dword_7C3E10` / `dword_7C3E70`) is clamped to `[1065353216,
/// 1082130432]` = `[1.0, 4.0]` using the raw dword comparison.
pub fn sub_4dc260_clamp_bits(bits: u32) -> u32 {
    if bits < 0x3F80_0000 {
        0x3F80_0000
    } else if bits > 0x4080_0000 {
        0x4080_0000
    } else {
        bits
    }
}

/// Center/normalise a closed 2-D point ring.  `sub_4DC260` copies the input
/// ring from `dword_64F1A4` (84-byte stride, `+0` X / `+8` Y), closes it by
/// appending the first point, subtracts the bbox centre
/// `(min+max)*0.5`, finds the largest squared radius and scales every point
/// by the literal decompiled factor `1.0 / max_r2` (the `sub_5471B0` result
/// is not visibly assigned by Hex-Rays).  Pairfinal `0x599C73 = 0.5`.
pub fn sub_4dc260_normalize(points: &[(f32, f32)]) -> (Vec<(f32, f32)>, f32, f32) {
    if points.is_empty() {
        return (Vec::new(), 0.0, 0.0);
    }
    let mut ring: Vec<(f32, f32)> = points.to_vec();
    ring.push(points[0]);
    let mut min_x = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    for &(x, y) in &ring {
        min_x = min_x.min(x);
        max_x = max_x.max(x);
        min_y = min_y.min(y);
        max_y = max_y.max(y);
    }
    let cx = -(max_x + min_x) * 0.5;
    let cy = -(max_y + min_y) * 0.5;
    let mut max_r2 = f32::NEG_INFINITY;
    for p in &mut ring {
        p.0 += cx;
        p.1 += cy;
        let r2 = p.0 * p.0 + p.1 * p.1;
        if r2 > max_r2 {
            max_r2 = r2;
        }
    }
    let factor = 1.0 / max_r2;
    for p in &mut ring {
        p.0 *= factor;
        p.1 *= factor;
    }
    (ring, cx, cy)
}

/// `sub_4DC260` colour packing: output is `(g<<8) | (r<<16) | 0xFF000000 | b`
/// from bytes `r = byte[0], g = byte[1], b = byte[2]`; the fourth byte feeds
/// `sub_4EDF60` whose brightness is `*4` then clamped to `[24, 255]`.
pub fn sub_4dc260_pack_color(r: u8, g: u8, b: u8, bright: u8) -> u32 {
    let bright = (bright as i32 * 4).clamp(24, 255) as u32;
    let _ = bright;
    ((g as u32) << 8) | ((r as u32) << 16) | 0xFF00_0000 | b as u32
}

// ---------------------------------------------------------------------------
// 0x004E75D0
// ---------------------------------------------------------------------------

/// Grid geometry of `sub_4E75D0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GridCell {
    pub row: i32,
    pub col: i32,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

/// `sub_4E75D0` (0x004E75D0): builds the 20x15 HUD grid.  From
/// `sub_519FA0` outputs `v24` / `v25`, pairfinal `flt_59A086 = 0.0015625`,
/// `flt_59A08A = 0.0020833334`, `dbl_59A092 = 32.0`: `v26 = v24 * 0.0015625`
/// (640 -> 1.0) and `v27 = v25 * 0.0020833334` (480 -> 1.0).  For rows
/// `r < 20` and cols `c = 0..15`: left/top = `floor(r*32*v26)` /
/// `floor(c*32*v27)`, width/height = `ceil(32*v26)` / `ceil(32*v27)`.
/// When `first_row >= 20` the loop is skipped.  The final text size is
/// `(v26*8 + sub_52F670() + v26*100) * 640 / dword_853A98` with the
/// pairfinal `flt_59A0A2 = 100`, `flt_59A0A6 = 640.0`.
pub fn sub_4e75d0_cells(v24: f32, v25: f32, first_row: i32) -> Vec<GridCell> {
    let v26 = v24 as f64 * (0.0015625_f32 as f64);
    let v27 = v25 as f64 * (0.0020833334_f32 as f64);
    let mut cells = Vec::new();
    if first_row < 20 {
        for r in first_row.max(0)..20 {
            for c in 0..15 {
                let x = ((r as f64) * 32.0 * v26).floor() as i32;
                let y = ((c as f64) * 32.0 * v27).floor() as i32;
                let w = (v26 * 32.0).ceil() as i32;
                let h = (v27 * 32.0).ceil() as i32;
                cells.push(GridCell {
                    row: r,
                    col: c,
                    x: y,
                    y: x,
                    w: h,
                    h: w,
                });
            }
        }
    }
    cells
}

/// Final text scale formula of `sub_4E75D0`.
pub fn sub_4e75d0_text_scale(v24: f32, dword_853a98: i32, sub_52f670: f32) -> f32 {
    let v26 = v24 as f64 * (0.0015625_f32 as f64);
    let val = v26 * 8.0 + sub_52f670 as f64 + v26 * 100.0;
    (640.0 / dword_853a98 as f64 * val) as f32
}

// ---------------------------------------------------------------------------
// 0x004ED390
// ---------------------------------------------------------------------------

/// One deformable instance touched by `sub_4ED390`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ed390Instance {
    pub weight: f32,
    pub flag: u8,
    pub pos: [f32; 3],
    pub src_pos_a: [f32; 3],
    pub src_pos_b: [f32; 3],
    pub dir: [f32; 3],
    pub src_dir_a: [f32; 3],
    pub src_dir_b: [f32; 3],
    /// squared distance to the query point.
    pub dist2: f32,
}

/// `sub_4ED390` (0x004ED390): influence blending.  `a6` is clamped to
/// `[0.0, 1.0]`; `v30 = 1 - v31`.  For each instance whose weight is below
/// `v31` and whose squared distance is strictly below `a7 * a7`, the weight
/// becomes `v31`, flag bit 0 is set, positions and directions are linearly
/// blended `v30 * a + v31 * b`, and the function returns `2 | ...` (the
/// `sub_4ED0E0` result is passed through outside this helper).
pub fn sub_4ed390_blend(instances: &mut [Ed390Instance], a6: f32, a7: f32) -> i32 {
    let mut v7 = a6;
    if v7 >= 0.0 {
        if v7 > 1.0 {
            v7 = 1.0;
        }
    } else {
        v7 = 0.0;
    }
    let v31 = v7;
    let v30 = 1.0 - v31;
    let r2 = a7 * a7;
    let mut result = 0;
    for it in instances.iter_mut() {
        if it.weight < v31 && it.dist2 < r2 {
            it.weight = v31;
            it.flag |= 1;
            for k in 0..3 {
                it.pos[k] = v30 * it.src_pos_a[k] + v31 * it.src_pos_b[k];
                it.dir[k] = v30 * it.src_dir_a[k] + v31 * it.src_dir_b[k];
            }
            result |= 2;
        }
    }
    result
}

#[cfg(test)]
mod tests_c {
    use super::*;

    #[test]
    fn batch211_sub_4917f0_hit_test_priorities_rect_and_flags() {
        let mut items = vec![HoverItem {
            available: true,
            flags: 0,
            priority: 0,
            top: 20,
            left: 10,
            width: 100,
            height: 30,
        }];
        let mut sounds = 0;
        assert_eq!(sub_4917f0_hit_test(&items, 0, 0, 50, 30, || sounds += 1), 0);
        assert_eq!(sounds, 0);
        // boundaries are strict
        assert_eq!(sub_4917f0_hit_test(&items, 0, 0, 10, 30, || {}), -1);
        assert_eq!(sub_4917f0_hit_test(&items, 0, 0, 50, 20, || {}), -1);
        assert_eq!(sub_4917f0_hit_test(&items, 0, 0, 110, 30, || {}), -1);
        items[0].flags = 0x89;
        assert_eq!(sub_4917f0_hit_test(&items, 0, 0, 50, 30, || {}), -1);
        items[0].flags = 0x0;
        items[0].available = false;
        assert_eq!(sub_4917f0_hit_test(&items, 0, 0, 50, 30, || {}), -1);
        items[0].available = true;
        items[0].flags = 0;
        assert_eq!(sub_4917f0_hit_test(&items, 3, 0, 50, 30, || sounds += 1), 0);
        assert_eq!(sounds, 1);
        // offset shifts the returned index and the column comparison.
        assert_eq!(sub_4917f0_hit_test(&items, 3, 3, 50, 30, || {}), -3);

        let prio_items = vec![
            HoverItem {
                available: true,
                flags: 0,
                priority: 2,
                top: 0,
                left: 0,
                width: 100,
                height: 100,
            },
            HoverItem {
                available: true,
                flags: 0,
                priority: 0,
                top: 0,
                left: 0,
                width: 100,
                height: 100,
            },
        ];
        assert_eq!(sub_4917f0_hit_test(&prio_items, 1, 0, 50, 50, || {}), 1);
        // first pass sees only priority 0; with no hit the next pass is 2.
        let none0 = vec![
            HoverItem {
                available: true,
                flags: 0,
                priority: 0,
                top: 400,
                left: 0,
                width: 10,
                height: 10,
            },
            HoverItem {
                available: true,
                flags: 0,
                priority: 2,
                top: 0,
                left: 0,
                width: 100,
                height: 100,
            },
        ];
        assert_eq!(sub_4917f0_hit_test(&none0, 0, 0, 50, 50, || {}), 1);
        let empty: Vec<HoverItem> = Vec::new();
        assert_eq!(sub_4917f0_hit_test(&empty, 0, 0, 0, 0, || {}), -1);
    }

    #[test]
    fn batch211_sub_4a0780_threshold_and_preview_globals() {
        let mut ev = Vec::new();
        let out = sub_4a0780(12, 7, 1000, 0x77, 55, 0x12345, |e| ev.push(e));
        assert_eq!((out.ret, out.out_flag, out.dword_72b654), (0, 0, 0x77));
        assert_eq!(out.v19_bits, 0);
        assert_eq!(ev, vec!["sub_530080(1)", "sub_481E40(...,192,...)"]);

        ev.clear();
        let out = sub_4a0780(11, 7, 1000, 0x77, 55, 0x12345, |e| ev.push(e));
        assert_eq!((out.ret, out.out_flag), (5, 1));
        assert_eq!(out.dword_7c4b80, 7);
        assert_eq!(out.dword_7c4ce0, 55);
        assert_eq!(out.v19_bits, 1000.0f32.to_bits());
        assert_eq!(out.dword_7c4cdc, 0x12345 >> 16);
        assert!(ev.contains(&"sub_477220"));
        assert!(!ev.contains(&"sub_464850"));

        ev.clear();
        let out = sub_4a0780(0, 7, 0, 0x77, 55, 0x12345, |e| ev.push(e));
        assert_eq!(out.dword_7c4cdc, 0);
        assert_eq!((out.dword_7c4b40, out.dword_7c4b94), (0, 0));
        assert_eq!(out.dword_682310, 1);
        assert!(ev.contains(&"sub_464850"));
        assert!(!ev.contains(&"sub_477220"));
    }

    #[test]
    fn batch211_sub_4a1f50_installs_callbacks_and_conditionally_overwrites() {
        let out = sub_4a1f50(42, 99, || -1);
        assert_eq!(out.ret, 0);
        assert_eq!(out.dword_72b830, 42);
        assert_eq!(out.dword_72b82c, 42);
        assert_eq!(out.dword_72b83c, 99);
        assert_eq!(out.dword_5b874c, 1);
        assert_eq!((out.showcase_index, out.showcase_callback), (67, 0x541110));
        assert_eq!((out.stats_index, out.stats_callback), (22, 0x540FC0));
        assert_eq!((out.tail_index, out.tail_callback), (68, 0x4A1EE0));
        let mut calls = 0;
        let out = sub_4a1f50(42, 0, || {
            calls += 1;
            if calls == 1 {
                3
            } else {
                9
            }
        });
        assert_eq!(calls, 2);
        assert_eq!(out.dword_72b830, 9);
        assert_eq!(out.dword_72b82c, 9);
    }

    #[test]
    fn batch211_sub_4a5aa0_colours_and_dimension_choice() {
        let base = Sub4a5aa0Input {
            byte8: 0,
            byte11: 0,
            a2: 1,
            int10: 0x000A_0000,
            int12: 0,
            int92: 0x0001_0000,
            int94: 0,
            int98: 0,
            int100: 0,
            word102: 0,
            has_text_ptr: true,
            text_height_out: 12,
        };
        let r = sub_4a5aa0(&base);
        assert_eq!(r.text_color, -13305387);
        assert_eq!(r.v11, 0x21);
        assert_eq!(r.v12, 0x10);
        assert_eq!(r.word94, 12);
        assert_eq!(r.frame_colors, Some((-1, -16364094)));
        assert!(r.colors_enabled);
        let r = sub_4a5aa0(&Sub4a5aa0Input { word102: 1, ..base });
        assert_eq!(r.v11, 0x22);
        let r = sub_4a5aa0(&Sub4a5aa0Input { byte8: 1, ..base });
        assert_eq!(r.text_color, -16758122);
        let r = sub_4a5aa0(&Sub4a5aa0Input {
            byte11: 0x20,
            ..base
        });
        assert_eq!(r.text_color, -1);
        assert!(!r.colors_enabled);
        assert_eq!(r.frame_colors, None);
        let r = sub_4a5aa0(&Sub4a5aa0Input { a2: 0, ..base });
        assert_eq!((r.v11, r.v12), (0x21, 0x0D));
        assert_eq!(r.frame_colors, None);
        let r = sub_4a5aa0(&Sub4a5aa0Input {
            has_text_ptr: false,
            ..base
        });
        assert_eq!(r.word94, 1);
    }

    #[test]
    fn batch211_sub_4ad3e0_lookup_and_mode_gating() {
        let names = [Some("first"), Some("second"), Some("third")];
        let t12 = [
            6i16, 6, 6, 90, 90, 90, 90, 90, 90, 90, 90, 0, 0, 0, 0, 0, 0, -256, 16255, -1, -1,
        ];
        let t14 = [90i16; 21];
        let r = sub_4ad3e0(
            &names,
            Some("second"),
            true,
            [true, false, true],
            7,
            &t12,
            &t14,
            0,
            false,
        );
        assert_eq!(r.index, 1);
        assert_eq!((r.word108, r.word110, r.word112), (7, 0, 7));
        assert_eq!((r.word12, r.word14, r.word126, r.word128), (6, 90, 6, 90));
        let r = sub_4ad3e0(
            &names,
            Some("third"),
            true,
            [false, true, false],
            7,
            &t12,
            &t14,
            0x20,
            true,
        );
        assert_eq!(r.index, 2);
        assert_eq!(r.word112, 0);
        let mut names18 = vec![Some("x"); 19];
        names18[18] = Some("tr");
        let r = sub_4ad3e0(
            &names18,
            Some("tr"),
            true,
            [true, true, true],
            4,
            &t12,
            &t14,
            0x20,
            false,
        );
        assert_eq!(r.index, 18);
        assert_eq!(r.tr_text, Some("trri"));
        assert_eq!(r.word112, 4);
        let r = sub_4ad3e0(
            &names,
            Some("missing"),
            false,
            [true, true, true],
            4,
            &t12,
            &t14,
            0,
            false,
        );
        assert_eq!(r.index, 0);
        assert_eq!((r.word108, r.word110, r.word112), (0, 0, 0));
    }

    #[test]
    fn batch211_sub_4ad680_class_text_lookup() {
        let mut ev = Vec::new();
        let r = sub_4ad680(1, "opcars", 7, |_| 0, |v| v, |e| ev.push(e));
        assert_eq!(r, Some(("a", -16032824)));
        assert_eq!(ev.len(), 3);
        assert_eq!(ev[0], "sub_49DBA0(0.30000001)");
        assert_eq!(ev[2], "sub_49DBA0(0.0)");
        assert_eq!(
            sub_4ad680(1, "owned", 9, |_| 4, |_| 3, |_| {}),
            Some(("b", -16032824))
        );
        assert_eq!(
            sub_4ad680(1, "x", 2, |_| 0, |_| 0, |_| {}),
            Some(("aaa", -16032824))
        );
        assert_eq!(sub_4ad680(1, "opcars", 3, |_| 0, |_| 0, |_| {}), None);
        assert_eq!(sub_4ad680(0, "opcars", 7, |_| 0, |_| 0, |_| {}), None);
        assert_eq!(sub_4ad680(1, "x", 2, |_| 0, |_| 4, |_| {}), None);
    }

    #[test]
    fn batch211_sub_4af450_option_layout_and_row_colours() {
        let base = Sub4af450Input {
            a2: 1,
            w38: 50,
            w40: 100,
            w42: 200,
            w44: 0,
            word12: 0,
            word14: 0,
            w106: 3,
            has_text_ptr: true,
            count: 3,
            selected: 1,
            list_start: 0,
            list_end: 2,
            has_list: true,
            has_more: false,
            only_more_count: 0,
        };
        let r = sub_4af450(&base);
        assert_eq!(r.colour, 0xFFFF_FFFF);
        assert_eq!(r.rect, [50.0, 90.0, 98.0, 310.0]);
        assert_eq!(r.label_xy, (126, 19));
        assert_eq!(
            r.rows,
            vec![(0, 107, -13305387), (1, 123, -1), (2, 139, -13305387)]
        );
        let r = sub_4af450(&Sub4af450Input { a2: 0, ..base });
        assert_eq!(r.colour, (-13305387i32) as u32);
        let r = sub_4af450(&Sub4af450Input {
            has_more: true,
            list_end: 0,
            w44: 100,
            ..base
        });
        assert_eq!(r.rows.len(), 1 + 2);
        assert_eq!(r.rows[1], (-1, 123, -16758122));
        assert_eq!(r.rows[2], (-1, 139, -16758122));
        let r = sub_4af450(&Sub4af450Input {
            has_list: false,
            has_more: true,
            only_more_count: 2,
            ..base
        });
        assert_eq!(r.rows, vec![(0, 107, -16758122), (1, 123, -16758122)]);
    }

    #[test]
    fn batch211_sub_4b2290_drag_capture_and_truncation() {
        let mut st = Sub4b2290State {
            pos_x: 10,
            pos_y: 20,
            flt_x: 2.5,
            flt_y: 3.5,
            sub_4ec810_eq13: true,
            mouse_x: 100,
            mouse_y: 200,
            ..Default::default()
        };
        sub_4b2290(&mut st, 1, |_| {});
        assert_eq!((st.pos_x, st.pos_y), (12, 23));
        assert_eq!(st.captured, 1);
        assert_eq!((st.last_mouse_x, st.last_mouse_y), (100, 200));
        assert_eq!((st.flt_x, st.flt_y), (0.0, 0.0));
        assert_eq!(st.flag8 & 0x20, 0x20);
        st.mouse_x = 110;
        st.mouse_y = 215;
        sub_4b2290(&mut st, 1, |_| {});
        assert_eq!((st.pos_x, st.pos_y), (22, 38));
        assert_eq!((st.last_mouse_x, st.last_mouse_y), (110, 215));
        st.sub_4ec810_eq13 = false;
        sub_4b2290(&mut st, 1, |_| {});
        assert_eq!(st.captured, 0);
        assert_eq!(st.flag8 & 0x20, 0);
        assert_eq!((st.pos_x, st.pos_y), (22, 38));
    }

    #[test]
    fn batch211_sub_4b8bb0_delta_type_copy_and_limits() {
        let mut st = Sub4b8bb0State {
            ptr244: 1,
            ptr248: 1,
            ptr252: 1,
            ctrl: Some(2.0),
            float160: 0.0,
            word200: 0,
            src164: [1, 2, 3],
            ..Default::default()
        };
        let mut ev = Vec::new();
        assert!(sub_4b8bb0(&mut st, || None, true, |e| ev.push(e)));
        assert_eq!(st.float160, 3.0);
        assert_eq!(st.dst152, [0, 0, 0]);
        assert!(st.dword_96.is_some());
        assert!(ev.contains(&"sub_4EF920(data,1,0)"));
        let mut st2 = Sub4b8bb0State {
            ptr244: 1,
            ptr248: 1,
            ptr252: 1,
            ctrl: Some(2.0),
            float160: 0.0,
            word200: 9,
            src164: [1, 2, 3],
            ..Default::default()
        };
        sub_4b8bb0(&mut st2, || None, true, |_| {});
        assert_eq!(st2.float160, 5.0);
        assert_eq!(st2.dst152, [1, 2, 3]);
        let mut st3 = Sub4b8bb0State {
            ptr244: 1,
            ptr248: 1,
            ptr252: 1,
            ctrl: Some(2.0),
            float160: 0.0,
            word200: 11,
            is_o: true,
            src164: [4, 5, 6],
            ..Default::default()
        };
        sub_4b8bb0(&mut st3, || None, false, |_| {});
        assert_eq!(st3.float160, 4.5);
        assert_eq!(st3.dst152, [4, 5, 6]);
        let mut st4 = Sub4b8bb0State {
            ptr244: 1,
            ptr248: 1,
            ptr252: 1,
            ctrl: Some(2.0),
            byte256: 1,
            ..Default::default()
        };
        let mut ev = Vec::new();
        assert!(sub_4b8bb0(&mut st4, || None, false, |e| ev.push(e)));
        assert!(st4.copied_7992);
        assert!(ev.contains(&"qmemcpy(control+7992,256)"));
        let mut st5 = Sub4b8bb0State::default();
        assert!(!sub_4b8bb0(&mut st5, || Some(1.0), true, |_| {}));
    }

    #[test]
    fn batch211_sub_4bcf40_and_4bd1c0_row_layout_and_winner() {
        let cards = vec![
            StatsCard {
                present: false,
                kind684: 0,
                floats: vec![],
                ints: vec![],
            },
            StatsCard {
                present: true,
                kind684: 0,
                floats: vec![1.0, 3.0],
                ints: vec![5, 2, 7],
            },
        ];
        let rows = sub_4bcf40(0, 1, 2, 3, 4, 20, 5, 0, 2, &cards).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(
            rows[0],
            StatsRow {
                index: 0,
                y: 55,
                label_x: 19,
                value_x: 8,
                color: -15041429
            }
        );
        assert_eq!(
            rows[1],
            StatsRow {
                index: 1,
                y: 70,
                label_x: 19,
                value_x: 8,
                color: -1
            }
        );
        assert!(sub_4bcf40(3, 1, 2, 3, 4, 20, 5, 0, 2, &cards).is_none());
        let hidden = vec![StatsCard {
            present: true,
            kind684: 4,
            floats: vec![1.0],
            ints: vec![1],
        }];
        assert_eq!(sub_4bcf40(0, 0, 0, 0, 0, 0, 0, 0, 1, &hidden), Some(vec![]));
        let rows = sub_4bd1c0(1, 2, 20, 0, 5, 2, &cards).unwrap();
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].color, -15041429);
        assert_eq!(
            rows[1],
            StatsRow {
                index: 1,
                y: 59,
                label_x: 28,
                value_x: 20,
                color: -1
            }
        );
        assert_eq!(rows[2].color, -15041429);
    }

    #[test]
    fn batch211_sub_4c37a0_resource_mapping_all_modes() {
        use Sub4c37a0Resource::{Literal, Resource};
        let expected: [(Sub4c37a0Resource, Sub4c37a0Resource); 19] = [
            (Resource(22), Resource(12)),
            (Resource(22), Resource(12)),
            (Literal(503), Resource(20)),
            (Literal(501), Resource(20)),
            (Resource(22), Resource(32)),
            (Resource(22), Resource(36)),
            (Literal(501), Resource(32)),
            (Literal(500), Literal(500)),
            (Literal(500), Literal(500)),
            (Literal(500), Literal(500)),
            (Literal(500), Resource(32)),
            (Literal(502), Resource(36)),
            (Literal(503), Resource(20)),
            (Literal(501), Resource(12)),
            (Literal(500), Resource(32)),
            (Literal(502), Resource(36)),
            (Literal(503), Resource(20)),
            (Literal(501), Resource(12)),
            (Literal(503), Resource(36)),
        ];
        for (mode, (zero, one)) in expected.iter().enumerate() {
            assert_eq!(sub_4c37a0_resource(mode as i32, 0), *zero, "mode {mode}");
            assert_eq!(sub_4c37a0_resource(mode as i32, 1), *one, "mode {mode}");
        }
        assert_eq!(sub_4c37a0_resource(99, 0), Literal(500));
        assert_eq!(sub_4c37a0_resource(99, 1), Literal(500));
        assert_eq!(SUB_4C37A0_POST, [1, 8, 0, 0]);
    }

    #[test]
    fn batch211_sub_4cab80_clip_codes_and_domain_gate() {
        let b = ClipBounds::pairfinal();
        assert_eq!(sub_4cab80_classify(1920.0, 1020.0, 1.0, &b), 0);
        assert_eq!(sub_4cab80_classify(-1.0, 500.0, 1.0, &b), 1);
        assert_eq!(sub_4cab80_classify(3841.0, 500.0, 1.0, &b), 2);
        assert_eq!(sub_4cab80_classify(100.0, 119.0, 1.0, &b), 8);
        assert_eq!(sub_4cab80_classify(100.0, 2041.0, 1.0, &b), 4);
        assert_eq!(sub_4cab80_classify(-1.0, 119.0, 1.0, &b), 9);
        assert_eq!(sub_4cab80_classify(3841.0, 2041.0, 1.0, &b), 6);
        assert_eq!(sub_4cab80_classify(0.0, 120.0, 1.0, &b), 0);
        assert_eq!(sub_4cab80_classify(3840.0, 2040.0, 1.0, &b), 0);
        assert_eq!(
            sub_4cab80_classify(0.0, 0.0, f32::from_bits(0x3F7F_FF00), &b),
            16
        );
        assert_eq!(
            sub_4cab80_classify(0.0, 0.0, f32::from_bits(0x3F7F_FF01), &b),
            8
        );
        assert!(sub_4cab80_active(15, 906, 1, 0));
        assert!(sub_4cab80_active(15, 1064, 1, 0));
        assert!(!sub_4cab80_active(15, 905, 1, 0));
        assert!(!sub_4cab80_active(15, 1065, 1, 0));
        assert!(!sub_4cab80_active(14, 1000, 1, 0));
        assert!(sub_4cab80_active(14, 0, 1, 1));
        assert!(!sub_4cab80_active(15, 1000, 0, 1));
    }

    #[test]
    fn batch211_sub_4d16b0_blob_and_activation_guards() {
        let words: Vec<u32> = (0..600u32).collect();
        let blob = sub_4d16b0_blob(&words).unwrap();
        assert_eq!(blob.len(), 260);
        assert_eq!(u32::from_le_bytes(blob[0..4].try_into().unwrap()), 520);
        assert_eq!(u32::from_le_bytes(blob[4..8].try_into().unwrap()), 521);
        assert_eq!(u32::from_le_bytes(blob[68..72].try_into().unwrap()), 537);
        assert_eq!(u32::from_le_bytes(blob[132..136].try_into().unwrap()), 553);
        assert_eq!(u32::from_le_bytes(blob[196..200].try_into().unwrap()), 569);
        assert_eq!(u32::from_le_bytes(blob[256..260].try_into().unwrap()), 584);
        assert!(sub_4d16b0_blob(&words[..584]).is_none());
        let mut st = Sub4d16b0State::default();
        assert!(!sub_4d16b0_activate(
            &mut st,
            false,
            true,
            true,
            || Some(5),
            1,
            true,
            |_| {}
        ));
        assert!(!sub_4d16b0_activate(
            &mut st,
            true,
            false,
            true,
            || Some(5),
            1,
            true,
            |_| {}
        ));
        assert!(!sub_4d16b0_activate(
            &mut st,
            true,
            true,
            false,
            || Some(5),
            1,
            true,
            |_| {}
        ));
        assert!(!sub_4d16b0_activate(
            &mut st,
            true,
            true,
            true,
            || None,
            1,
            true,
            |_| {}
        ));
        assert_eq!(st.dword_7cbad0, None);
        let mut ev = Vec::new();
        assert!(sub_4d16b0_activate(
            &mut st,
            true,
            true,
            true,
            || Some(0x88),
            42,
            false,
            |e| ev.push(e)
        ));
        assert_eq!(st.dword_7cbad0, Some(0x88));
        assert_eq!(st.dword_7cbad8, 42);
        assert_eq!((st.dword_7cbacc, st.dword_7cbad4), (1, 0));
        assert_eq!(
            ev,
            vec!["sub_54C0B0", "sub_4EF920(a2,0,&unk_7EBADC)", "sub_4D1580"]
        );
        let mut ev = Vec::new();
        assert!(sub_4d16b0_activate(
            &mut st,
            true,
            true,
            true,
            || Some(9),
            0,
            true,
            |e| ev.push(e)
        ));
        assert!(ev.contains(&"sub_4690D0(2,4,0)"));
    }

    #[test]
    fn batch211_sub_4dae30_quad_layout_matches_constant_offsets() {
        let l = sub_4dae30_layout(100.0, 200.0, 300.0, false, false, 2160.0);
        assert_eq!(l.v18, -238.75);
        assert_eq!(l.v19, 18.0);
        assert_eq!(l.v20, 877.5);
        assert_eq!(l.v10, 63.0);
        assert_eq!(l.quads.len(), 12);
        assert_eq!(
            l.quads[0],
            HudQuad {
                x: -238.75,
                y: 18.0,
                w: 40.5,
                h: 63.0
            }
        );
        assert_eq!(
            l.quads[1],
            HudQuad {
                x: -198.25,
                y: 18.0,
                w: 63.0,
                h: 63.0
            }
        );
        assert_eq!(
            l.quads[2],
            HudQuad {
                x: -121.75,
                y: 27.0,
                w: 175.5,
                h: 40.5
            }
        );
        assert_eq!(
            l.quads[3],
            HudQuad {
                x: 67.25,
                y: 18.0,
                w: 63.0,
                h: 63.0
            }
        );
        assert_eq!(
            l.quads[10],
            HudQuad {
                x: 67.25 + 7.0 * 63.0,
                y: 18.0,
                w: 63.0,
                h: 63.0
            }
        );
        assert_eq!(
            l.quads[11],
            HudQuad {
                x: 571.25,
                y: 18.0,
                w: 40.5,
                h: 63.0
            }
        );
        let l = sub_4dae30_layout(100.0, 200.0, 300.0, true, true, 2160.0);
        assert_eq!(l.v19, 1289.0);
        assert_eq!(l.quads[0].y, 1289.0);
    }

    #[test]
    fn batch211_sub_4db680_rect_layers_and_defaults() {
        let l = sub_4db680_layout(3840, 2160);
        assert_eq!(l.x0, 1200.0);
        assert_eq!(l.x1, 2640.0);
        assert!(close(l.y0, 1965.6, 1e-3));
        assert!(close(l.y1, 2154.6, 1e-3));
        let layers = sub_4db680_layers(2, 0, false);
        assert_eq!(layers[0].0, 0);
        assert_eq!(layers[1], (3, true, true));
        assert_eq!(layers[2], (4, false, true));
        assert_eq!(layers[3], (5, false, true));
        let layers = sub_4db680_layers(4, 1, true);
        assert_eq!(layers[1].0, 2);
        assert_eq!(layers[3], (5, true, false));
        assert_eq!(0xFF797C93u32 as i32, -8815469);
        assert_eq!(0xFF666666u32 as i32, -10066330);
        assert_eq!(0xFFDCDB58u32 as i32, -2303144);
    }

    fn close(a: f32, b: f32, tol: f32) -> bool {
        (a - b).abs() <= tol
    }

    #[test]
    fn batch211_sub_4dc260_clamp_center_normalize_and_pack() {
        assert_eq!(sub_4dc260_clamp_bits(0x3F00_0000), 0x3F80_0000);
        assert_eq!(sub_4dc260_clamp_bits(0x3F80_0000), 0x3F80_0000);
        assert_eq!(sub_4dc260_clamp_bits(0x4000_0000), 0x4000_0000);
        assert_eq!(sub_4dc260_clamp_bits(0x4100_0000), 0x4080_0000);
        let (ring, cx, cy) =
            sub_4dc260_normalize(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)]);
        assert_eq!(ring.len(), 5);
        assert_eq!((cx, cy), (-5.0, -5.0));
        assert_eq!(ring[4], ring[0]);
        // max r2 = 50, the decompiled factor is 1/50.
        assert!(close(ring[0].0, -0.1, 1e-6));
        assert!(close(ring[0].1, -0.1, 1e-6));
        assert!(close(ring[2].0, 0.1, 1e-6));
        assert_eq!(sub_4dc260_pack_color(0x12, 0x34, 0x56, 0x40), 0xFF12_3456);
        assert_eq!(sub_4dc260_pack_color(0, 0, 0, 4), 0xFF00_0000);
        assert_eq!(sub_4dc260_normalize(&[]).0.len(), 0);
    }

    #[test]
    fn batch211_sub_4e75d0_grid_and_text_scale() {
        let cells = sub_4e75d0_cells(640.0, 480.0, 0);
        assert_eq!(cells.len(), 20 * 15);
        assert_eq!(
            cells[0],
            GridCell {
                row: 0,
                col: 0,
                x: 0,
                y: 0,
                w: 33,
                h: 33
            }
        );
        assert_eq!(
            cells[15],
            GridCell {
                row: 1,
                col: 0,
                x: 0,
                y: 32,
                w: 33,
                h: 33
            }
        );
        assert_eq!(
            cells[19 * 15 + 14],
            GridCell {
                row: 19,
                col: 14,
                x: 448,
                y: 608,
                w: 33,
                h: 33
            }
        );
        assert_eq!(sub_4e75d0_cells(640.0, 480.0, 20).len(), 0);
        let scale = sub_4e75d0_text_scale(640.0, 3840, 1018.80157);
        assert!(close(scale, 187.800262, 1e-4));
    }

    #[test]
    fn batch211_sub_4ed390_clamp_distance_and_lerp() {
        let make = |weight: f32, dist2: f32| Ed390Instance {
            weight,
            flag: 0,
            pos: [0.0; 3],
            src_pos_a: [1.0, 2.0, 3.0],
            src_pos_b: [3.0, 4.0, 5.0],
            dir: [0.0; 3],
            src_dir_a: [1.0, 0.0, 0.0],
            src_dir_b: [0.0, 1.0, 0.0],
            dist2,
        };
        let mut items = [make(0.1, 2.25), make(0.1, 2.24)];
        assert_eq!(sub_4ed390_blend(&mut items, 0.25, 1.5), 2);
        assert_eq!(items[0].weight, 0.1);
        assert_eq!(items[0].flag, 0);
        assert_eq!(items[1].weight, 0.25);
        assert_eq!(items[1].flag, 1);
        assert!(close(items[1].pos[0], 0.75 * 1.0 + 0.25 * 3.0, 1e-7));
        assert!(close(items[1].pos[1], 0.75 * 2.0 + 0.25 * 4.0, 1e-7));
        assert_eq!(items[1].dir, [0.75, 0.25, 0.0]);
        let mut items = [make(0.1, 0.0)];
        sub_4ed390_blend(&mut items, -1.0, 1.0);
        assert_eq!(items[0].weight, 0.1);
        sub_4ed390_blend(&mut items, 2.0, 1.0);
        assert_eq!(items[0].weight, 1.0);
        assert_eq!(items[0].flag, 1);
    }
}
