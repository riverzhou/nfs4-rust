//! Retail 4.50 alignment batch 192 (`0x00480000..0x00500000`).
//!
//! Every function below was `untouched` in `docs/data/function_inventory.json`
//! (non-library, non-thunk, `decompiled_ok`) and the Hex-Rays body lives in
//! `re/decompiled/all/`.  The Rust is written from those bodies: integer and
//! float literals in the assertions are the immediate values from the
//! decompilation.  External helpers that would draw, allocate or load a file
//! are represented by explicit closures/return flags; those rows are marked
//! `partial` in the ledger, while rows whose complete arithmetic/state
//! transition is covered by a numeric test are marked `verified`.
//! No rendering metric is used anywhere.

// ---------------------------------------------------------------------------
// 0x00480550 — stacked dialogue rectangle from measured item widths
// ---------------------------------------------------------------------------

/// `sub_480550`: the returned rectangle is `[x0, y0, x1, y1]` in the same
/// order as the decompiled `a4[0..3]`.  `dense` is `dword_729284 != 0`,
/// `win_flag` is `dword_8287C0 & 1`.  The trailing `sub_484B70` is returned as
/// `reflow`.
pub struct Sub480550Layout {
    pub rect: [f32; 4],
    pub shade: u8,
    pub reflow: bool,
}

/// Decompiled constants: `+52`/`+51`, `+30`, `30*n + 30`, `30*n + 75`,
/// `+45`, clamps `639`/`479`, low clamp `190`, centring `320`/`240`.
pub fn sub_480550<F>(
    count: i32,
    mut measure: F,
    a2: bool,
    a3: bool,
    dense: bool,
    win_flag: bool,
) -> Sub480550Layout
where
    F: FnMut(i32) -> i32,
{
    let mut widest = 0i32;
    for i in 0..count {
        let w = measure(i);
        if w > widest {
            widest = w;
        }
    }
    let mut width = widest + if dense { 52 } else { 51 } + 30;
    let mut height = 30 * count + 30;
    if a3 {
        height = 30 * count + 75;
    }
    if a2 {
        height += 45;
    }
    if width >= 640 {
        width = 639;
    }
    if height >= 480 {
        height = 479;
    }
    if !dense && width < 190 {
        width = 190;
    }
    let x0 = 320 - width / 2;
    Sub480550Layout {
        rect: [
            (240 - height / 2) as f32,
            x0 as f32,
            (height + 240 - height / 2) as f32,
            (width + x0) as f32,
        ],
        shade: if win_flag { 255 } else { 0 },
        reflow: win_flag,
    }
}

// ---------------------------------------------------------------------------
// 0x00480070 — dialogue rectangle with per-visible-item spacing
// ---------------------------------------------------------------------------

/// `sub_480700`: only non-zero entries in `a2` contribute; each contributes
/// `measure + 15 + accumulated` and then `48` (`dword_729284 != 0`) or `60`.
/// The fixed horizontal extent is `210..270`; vertical origin/height follows
/// the `320 - v8/2 + 6` / `639` / `190` constants.
pub fn sub_480700<F>(items: &[bool], mut measure: F, dense: bool, win_flag: bool) -> Sub480550Layout
where
    F: FnMut(usize) -> i32,
{
    let mut acc = 0i32;
    for (i, &visible) in items.iter().enumerate() {
        if visible {
            let next = measure(i) + 15 + acc;
            acc = next + if dense { 48 } else { 60 };
        }
    }
    if acc >= 640 {
        acc = 639;
    }
    if !dense && acc < 190 {
        acc = 190;
    }
    let x0 = 320 - acc / 2 + 6;
    Sub480550Layout {
        rect: [210.0, x0 as f32, 270.0, (acc + x0) as f32],
        shade: if win_flag { 255 } else { 0 },
        reflow: win_flag,
    }
}

// ---------------------------------------------------------------------------
// 0x00482B70 — cursor/page key routing for the list control
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub482B70State {
    /// `dword_5B761C` — highlighted list row.
    pub cursor: i32,
    /// `dword_5B7614` — page offset.
    pub top: i32,
    /// `dword_726E50` — number of rows.
    pub list_count: i32,
    /// `dword_726CF0` — number of page entries.
    pub item_count: i32,
}

/// Calls requested from the caller: `cursor_call` is `sub_4826F0(cursor,last)`
/// and `page_call` is `sub_4817A0(top,last)`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub482B70Calls {
    pub cursor_call: Option<(i32, i32)>,
    pub page_call: Option<(i32, i32)>,
}

/// Returns the decompiled return code (`0`, `1` for Enter accepted, `3` for
/// Escape).  Enter marks `selected[cursor]`; 27 returns 3; 0x4800/0x5000 move
/// the cursor, 19200/19712 move the page, every other key is ignored.
pub fn sub_482b70(
    state: &mut Sub482B70State,
    selected: &mut [bool],
    key: u16,
) -> (i32, Sub482B70Calls) {
    let mut calls = Sub482B70Calls::default();
    if key < 0x4800 {
        if key < 0x0d {
            return (0, calls);
        }
        if key > 0x0d {
            if key == 27 {
                return (3, calls);
            }
            return (0, calls);
        }
        if state.cursor >= 0 && state.cursor < state.list_count {
            if let Some(slot) = selected.get_mut(state.cursor as usize) {
                *slot = true;
            }
        }
        return (1, calls);
    }
    let last = state.list_count - 1;
    if key <= 0x4800 {
        state.cursor -= 1;
        if state.cursor < 0 {
            state.cursor = state.list_count - 1;
        }
        calls.cursor_call = Some((state.cursor, last));
        return (0, calls);
    }
    if key < 0x4d00 {
        if key != 19200 {
            return (0, calls);
        }
        state.top -= 1;
        if state.top < 0 {
            state.top = state.item_count - 1;
        }
        calls.page_call = Some((state.top, last));
        return (0, calls);
    }
    if key == 0x4d00 {
        state.top += 1;
        if state.item_count - 1 < state.top {
            state.top = 0;
        }
        calls.page_call = Some((state.top, last));
        return (0, calls);
    }
    if key != 20480 {
        return (0, calls);
    }
    state.cursor += 1;
    if last < state.cursor {
        state.cursor = 0;
    }
    calls.cursor_call = Some((state.cursor, last));
    (0, calls)
}

// ---------------------------------------------------------------------------
// 0x0048C020 — fills a 24-dword menu-option record from the global options
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub48C020Globals {
    pub mode_is_one: bool,
    pub dword_728b14: i32,
    pub dword_728b18: i32,
    pub dword_728b1c: i32,
    pub dword_728b20: i32,
    pub dword_728b24: i32,
    pub dword_728b28: i32,
    pub dword_728b2c: i32,
    pub dword_728b30: i32,
    pub dword_728b34: i32,
    pub dword_728b38: i32,
    pub dword_728cc8: i32,
    pub dword_728ccc: i32,
}

/// Fills `states[slot]` (24 dwords, matching the 96-byte stride) and returns
/// the `(v8[18], v8[19], flag)` arguments for the trailing `sub_4DDF90`.
/// `slot` is `a1 + 1` when `mode_is_one`, otherwise 0, exactly like the
/// `96 * a1 + 96` byte offset in the decompilation.
pub fn sub_48c020(
    a1: i32,
    g: &Sub48C020Globals,
    states: &mut [[i32; 24]],
) -> (usize, (i32, i32, i32)) {
    let slot = if g.mode_is_one { (a1 + 1) as usize } else { 0 };
    let v8 = &mut states[slot];
    let v1 = if a1 != 0 {
        g.dword_728ccc
    } else {
        g.dword_728cc8
    };
    v8[0] = g.dword_728b18;
    v8[1] = g.dword_728b14;
    if g.dword_728b1c == 5 {
        v8[4] = 1;
        v8[2] = 0;
        v8[22] = 4;
    } else {
        v8[4] = 0;
        if g.dword_728b1c != 0 {
            v8[2] = 1;
            v8[22] = g.dword_728b1c - 1;
        } else {
            v8[2] = 0;
        }
    }
    if g.dword_728b20 == 3 {
        v8[5] = 1;
        v8[3] = 0;
        v8[20] = 2;
    } else {
        v8[5] = 0;
        if g.dword_728b20 != 0 {
            v8[3] = 1;
            v8[20] = g.dword_728b20 - 1;
        } else {
            v8[3] = 0;
        }
    }
    if g.dword_728b38 != 0 {
        v8[7] = 1;
        v8[23] = g.dword_728b38 - 1;
    } else {
        v8[7] = 0;
    }
    let df_flag = if g.dword_728b28 != 0 { 1 } else { 0 };
    let df_call = (v8[18], v8[19], df_flag);
    if v1 != 0 {
        v8[10] = if g.dword_728b30 != 0 { 1 } else { 0 };
    } else {
        v8[9] = if g.dword_728b2c != 0 { 1 } else { 0 };
    }
    if g.dword_728b34 != 0 {
        v8[12] = 1;
        v8[21] = g.dword_728b34 - 1;
    } else {
        v8[12] = 0;
    }
    v8[6] = if g.dword_728b24 != 0 { 1 } else { 0 };
    (slot, df_call)
}

// ---------------------------------------------------------------------------
// 0x0048C220 — positions and toggles the 40 menu widgets
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub48C220Widget {
    pub x: i16,
    pub y: i16,
    pub flags: u8,
}

/// `xs`/`ys` are the `word_5B7C98[6*i]` / `word_5B7C9C[6*i]` tables and
/// `visible` is `dword_728C24[i]`.  `lookup` maps a table id to the widget
/// slot (the decompiled `sub_47EE80(name)` returning null when not found);
/// `on_selection_mode` stands for the exclusive `sub_48C800` / `sub_48C330`
/// calls (which is why the row is `partial`).
pub fn sub_48c220<F, G>(
    mode_is_one: bool,
    ids: &[usize; 40],
    xs: &[i16; 40],
    ys: &[i16; 40],
    visible: &[i32; 40],
    mut lookup: F,
    widgets: &mut [Sub48C220Widget],
    mut on_selection_mode: G,
) where
    F: FnMut(usize) -> Option<usize>,
    G: FnMut(bool),
{
    for i in 0..40 {
        if let Some(index) = lookup(ids[i]) {
            if let Some(w) = widgets.get_mut(index) {
                w.x = xs[i].wrapping_add(276);
                w.y = ys[i].wrapping_add(138);
            }
        }
    }
    on_selection_mode(mode_is_one);
    for j in 0..40 {
        if let Some(index) = lookup(ids[j]) {
            if let Some(w) = widgets.get_mut(index) {
                if visible[j] == 1 {
                    w.flags &= !0x80;
                } else {
                    w.flags |= 0x80;
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 0x00490570 — grid cell to screen point
// ---------------------------------------------------------------------------

/// The four dwords of the `dword_68DB34[70*i]` record touched by `sub_490570`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub490570Cell {
    pub word9: i32,
    pub word10: i32,
    pub at38: i32,
    pub at42: i32,
}

/// When `word26 != 100`, stores the two computed globals (`dword_821B30`,
/// `dword_821B34`) and calls `sub_4EC710(a2, x)`; the callback receives `x`.
/// Returns `(x, y)`.  A word26 of 100 returns `None` without touching the
/// globals.
pub fn sub_490570<F: FnOnce(i32)>(
    word26: u16,
    cell: &Sub490570Cell,
    on_commit: F,
) -> Option<(i32, i32)> {
    if word26 == 100 {
        return None;
    }
    let x = ((3 * (cell.word10 >> 16)) >> 2) + (cell.at38 >> 16);
    let y = (cell.at42 >> 16) / 2 + (cell.word9 >> 16);
    on_commit(x);
    Some((x, y))
}

// ---------------------------------------------------------------------------
// 0x00491060 — selects a grid entry and moves the remembered row
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub491060Global {
    pub field24: i32,
    pub field26: u16,
    pub field28: u16,
}

/// Scans from `start_index` (the high word of `dword_72939C + 22`) until the
/// terminator (`list_end`) or `target_index` (the address of `a1`).  When the
/// entry is found, `allow` represents `sub_490500(field24 >> 16, ...)`; it
/// copies word 26 to word 28 and writes `found - low16(field24)` to word 26.
/// Returns whether the entry was found.
pub fn sub_491060(
    global: &mut Sub491060Global,
    start_index: i32,
    target_index: i32,
    list_end: i32,
    allow: bool,
) -> bool {
    let mut i = start_index;
    while i < list_end {
        if i == target_index {
            if allow {
                global.field28 = global.field26;
            }
            let base = (global.field24 & 0xffff) as i32;
            global.field26 = (i - base) as u16;
            return true;
        }
        i += 1;
    }
    false
}

// ---------------------------------------------------------------------------
// 0x004943E0 — computes the visible rectangle of a scrollable panel
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub4943E0State {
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
pub struct Sub4943E0Outcome {
    /// `[38, 40, 42, 44]` in the decompiled write order.
    pub rect: [u16; 4],
    pub dx: u16,
    pub dy: u16,
    pub activates_child: bool,
}

/// The arithmetic half of `sub_4943E0`.  The trailing child activation and
/// the loop adding `(x, y)` to every `word_68DB5C[140*i]` are reported via
/// `dx`/`dy` and left to the caller, hence `partial`.
pub fn sub_4943e0(state: &mut Sub4943E0State) -> Option<Sub4943E0Outcome> {
    if state.flags8 & 1 != 0 {
        return None;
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
    Some(Sub4943E0Outcome {
        rect: [state.rect38, state.rect40, state.rect42, state.rect44],
        dx: state.x,
        dy: state.y,
        activates_child: true,
    })
}

// ---------------------------------------------------------------------------
// 0x0049FD00 — walks 22 option names and shifts every byte down by 9
// ---------------------------------------------------------------------------

/// Copies each of the 22 C strings, subtracts 9 from every byte of each copy
/// (`v6[j] -= 9`, wrapping through a signed char) and calls `tick` once
/// before the loop and once per entry (23 calls in total).  Returns the last
/// loop index (21) and the transformed copies.  This is the complete pure
/// body; the option strings are the `off_5B856C` table supplied by the caller.
pub fn sub_49fd00(strings: &[Vec<u8>; 22], mut tick: impl FnMut()) -> (Vec<Vec<u8>>, i32) {
    tick();
    let mut out = Vec::with_capacity(22);
    let mut last = 0i32;
    for (i, s) in strings.iter().enumerate() {
        let mut copy: Vec<u8> = s.iter().copied().take_while(|b| *b != 0).collect();
        for b in &mut copy {
            *b = b.wrapping_sub(9);
        }
        tick();
        out.push(copy);
        last = i as i32;
    }
    (out, last)
}

// ---------------------------------------------------------------------------
// 0x004A0B10 / 0x004A0C30 — reconnect handlers for the two menus
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub4a0b10Outcome {
    pub code: i32,
    pub out: u8,
    pub menu: Option<i32>,
    pub copies_screen_name: bool,
    pub calls_enter_result: bool,
}

/// Shared flow of `sub_4A0B10` (`menu = 768` when `dword_7C4BEC == 1`, else
/// 0) and `sub_4A0C30` (`menu = 769`).  `peer_state` is the return value of
/// `sub_4819F0`, `block` is `dword_72B5B8 != 0`, `has_saved_name` mirrors a
/// non-null `sub_4820E0` result, `list_ready` is `sub_4C1920() != 0`,
/// `have_result` is `dword_72B800 != 0`, and `enter_result` stands for
/// `sub_4A0E30`.  The decompiled menu/label/connection calls themselves are
/// left to the caller, so the row is `partial`.
#[allow(clippy::too_many_arguments)]
pub fn sub_4a0b10_shared(
    menu_code: i32,
    a1: i32,
    peer_state: i32,
    block: bool,
    has_saved_name: bool,
    list_ready: bool,
    have_result: bool,
    enter_result: i32,
) -> Sub4a0b10Outcome {
    let mut outcome = Sub4a0b10Outcome {
        code: 0,
        out: 0,
        menu: None,
        copies_screen_name: false,
        calls_enter_result: false,
    };
    if a1 == 3 {
        outcome.code = 2;
        outcome.out = 1;
        return outcome;
    }
    if a1 != 1 {
        return outcome;
    }
    if peer_state == 1 {
        outcome.code = 2;
        outcome.out = 1;
        return outcome;
    }
    if peer_state != 0 && block {
        return outcome;
    }
    if !has_saved_name {
        // The decompiled code dereferences the name unconditionally; with a
        // null name the original would fault, so stop here.
        return outcome;
    }
    if !list_ready {
        outcome.menu = Some(menu_code);
        outcome.code = 2;
        return outcome;
    }
    outcome.copies_screen_name = true;
    if !have_result {
        outcome.code = 2;
        return outcome;
    }
    outcome.calls_enter_result = true;
    outcome.code = enter_result;
    outcome
}

/// `sub_4A0B10`: menu value is `768` only when `dword_7C4BEC == 1`.
pub fn sub_4a0b10(
    a1: i32,
    peer_state: i32,
    block: bool,
    has_saved_name: bool,
    list_ready: bool,
    mode_is_one: bool,
    have_result: bool,
    enter_result: i32,
) -> Sub4a0b10Outcome {
    sub_4a0b10_shared(
        if mode_is_one { 768 } else { 0 },
        a1,
        peer_state,
        block,
        has_saved_name,
        list_ready,
        have_result,
        enter_result,
    )
}

/// `sub_4A0C30`: the menu value is the literal `769`.
pub fn sub_4a0c30(
    a1: i32,
    peer_state: i32,
    block: bool,
    has_saved_name: bool,
    list_ready: bool,
    have_result: bool,
    enter_result: i32,
) -> Sub4a0b10Outcome {
    sub_4a0b10_shared(
        769,
        a1,
        peer_state,
        block,
        has_saved_name,
        list_ready,
        have_result,
        enter_result,
    )
}

// ---------------------------------------------------------------------------
// 0x004A11D0 — connection-mode selector
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub4a11d0Name {
    Setup,
    Rnetlog,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub4a11d0Outcome {
    pub code: i32,
    pub out: u8,
    /// Value written to `dword_825820` (`1` Setup, `3` Rnetlog, `2` Other).
    pub option: Option<i32>,
}

/// `sub_4A11D0`: a1==3 accepts immediately, a1!=1 returns 0; a1==1 sets
/// `*a2 = 1`, returns 2 when `peer_state == 1`, and otherwise classifies the
/// current mode name (`setup` → 1, `rnetlog` → 3, anything else → 2), always
/// returning 10 after classification.  The string comparison and the two
/// external getters are caller inputs, so the row is `partial`.
pub fn sub_4a11d0(a1: i32, peer_state: i32, name: Sub4a11d0Name) -> Sub4a11d0Outcome {
    let mut out = 0u8;
    if a1 == 3 {
        out = 1;
        return Sub4a11d0Outcome {
            code: 2,
            out,
            option: None,
        };
    }
    if a1 != 1 {
        return Sub4a11d0Outcome {
            code: 2,
            out,
            option: None,
        };
    }
    out = 1;
    if peer_state == 1 {
        return Sub4a11d0Outcome {
            code: 2,
            out,
            option: None,
        };
    }
    let option = match name {
        Sub4a11d0Name::Setup => 1,
        Sub4a11d0Name::Rnetlog => 3,
        Sub4a11d0Name::Other => 2,
    };
    Sub4a11d0Outcome {
        code: 10,
        out,
        option: Some(option),
    }
}

// ---------------------------------------------------------------------------
// 0x004A2010 — option selector change detection and slide visibility
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub4a2010State {
    pub dword_72b834: i32,
    pub dword_72b838: i32,
    pub dword_72b830: i32,
    pub dword_72b82c: i32,
    pub dword_72b83c: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub4a2010Outcome {
    pub state: Sub4a2010State,
    pub called_4a19b0: bool,
    /// Visibility byte for the `Interior_1` widget (bit 0 set = hidden).
    pub interior_flags: u8,
    /// Visibility byte for the `Slides_0` widget.
    pub slides_flags: u8,
}

/// The decompiled function updates `dword_72B838`/`dword_72B82C` and calls
/// `sub_4A19B0` whenever either selector differs.  `hide_interior` is
/// `sub_472AA0(selector) != 0`, `hide_slides` is
/// `sub_472B40(selector) != 0`, and `menu_off` is `dword_826518 == 0`.
/// The widget lookup/write and the `sub_4A19B0` side effects are not
/// modelled, so the row is `partial`.
pub fn sub_4a2010(
    state: &mut Sub4a2010State,
    selector: i32,
    hide_interior: bool,
    hide_slides: bool,
    menu_off: bool,
) -> Sub4a2010Outcome {
    let mut reset = false;
    if state.dword_72b834 != state.dword_72b83c {
        state.dword_72b83c = state.dword_72b834;
        state.dword_72b838 = 1;
    }
    if state.dword_72b830 != state.dword_72b82c {
        state.dword_72b82c = state.dword_72b830;
        reset = true;
    } else if state.dword_72b838 != 0 {
        reset = true;
    }
    if reset {
        state.dword_72b838 = 0;
    }
    let mut interior_flags = 1u8;
    if hide_interior && menu_off {
        interior_flags &= !1;
    }
    let mut slides_flags = 1u8;
    if hide_slides {
        slides_flags &= !1;
    }
    let _ = selector;
    Sub4a2010Outcome {
        state: *state,
        called_4a19b0: reset,
        interior_flags,
        slides_flags,
    }
}

// ---------------------------------------------------------------------------
// 0x004A2910 — racer-event eligibility switch
// ---------------------------------------------------------------------------

/// `sub_4A2910`: bonus or pursuit racers always return 0.  Otherwise
/// `dword_72B818` selects: 0/1 → true, 2 → rank == 0, 3 → rank == 1,
/// 4 → rank == 2, 5 → rank == 3, any other value → false.
pub fn sub_4a2910(is_bonus: bool, is_pursuit: bool, mode: i32, rank: i32) -> bool {
    if is_bonus || is_pursuit {
        return false;
    }
    match mode {
        0 | 1 => true,
        2 => rank == 0,
        3 => rank == 1,
        4 => rank == 2,
        5 => rank == 3,
        _ => false,
    }
}

// ---------------------------------------------------------------------------
// 0x004A5220 — event-grid comparator
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct Sub4a5220Entry {
    /// Signed dword at +560 (primary numeric key and final tie breaker).
    pub f560: i32,
    /// Float at +668 (case 2).
    pub f668: f32,
    /// Index used with the two i16 sort tables (cases 3 and 4).
    pub track_index: usize,
    /// Byte at +504; bit 2 is the tie breaker for cases 3 and 4.
    pub flag504: u8,
    pub f688: i32,
    pub f692: i32,
    pub f700: i32,
    /// String at +536 (case 8, compared against `a3`).
    pub name: String,
}

/// Provider for the two i16 arrays at `byte_7C4C3A + 2*track + 34` (case 3)
/// and `+ 66` (case 4).
pub trait Sub4a5220Tables {
    fn metric_34(&self, track_index: usize) -> i16;
    fn metric_66(&self, track_index: usize) -> i16;
}

fn ascii_stricmp(a: &str, b: &str) -> i32 {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    let n = ab.len().min(bb.len());
    for i in 0..n {
        let x = ab[i].to_ascii_lowercase() as i32;
        let y = bb[i].to_ascii_lowercase() as i32;
        if x != y {
            return x - y;
        }
    }
    (ab.len() as i32) - (bb.len() as i32)
}

/// Complete port of `sub_4A5220`: compares `a` (`v6`) against `b` (`v4`)
/// under `mode`, negates when `reverse` (`dword_741414 == 1`), and breaks
/// ties by the signed `f560` field.  Returns `-1`, `0` or `1` (except mode 8
/// where an exact `stricmp` difference is returned, matching the original).
pub fn sub_4a5220(
    a: &Sub4a5220Entry,
    b: &Sub4a5220Entry,
    mode: i32,
    a3: &str,
    tables: &dyn Sub4a5220Tables,
    reverse: bool,
) -> i32 {
    let mut v5 = 0i32;
    match mode {
        1 => {
            v5 = if a.f560 < b.f560 {
                -1
            } else if a.f560 > b.f560 {
                1
            } else {
                0
            };
        }
        2 => {
            v5 = if a.f668 < b.f668 {
                -1
            } else if a.f668 > b.f668 {
                1
            } else {
                0
            };
        }
        3 => {
            let av = tables.metric_34(a.track_index);
            let bv = tables.metric_34(b.track_index);
            v5 = if av < bv {
                -1
            } else if av > bv {
                1
            } else {
                0
            };
            if v5 == 0 {
                if a.flag504 & 4 != 0 {
                    v5 = if b.flag504 & 4 == 0 { 1 } else { 0 };
                } else if b.flag504 & 4 != 0 {
                    v5 = -1;
                }
            }
        }
        4 => {
            let av = tables.metric_66(a.track_index);
            let bv = tables.metric_66(b.track_index);
            v5 = if av < bv {
                -1
            } else if av > bv {
                1
            } else {
                0
            };
            if v5 == 0 {
                if a.flag504 & 4 != 0 {
                    v5 = if b.flag504 & 4 == 0 { 1 } else { 0 };
                } else if b.flag504 & 4 != 0 {
                    v5 = -1;
                }
            }
        }
        5 => {
            v5 = if a.f692 < b.f692 {
                -1
            } else if a.f692 > b.f692 {
                1
            } else {
                0
            };
        }
        6 => {
            v5 = if a.f688 < b.f688 {
                -1
            } else if a.f688 > b.f688 {
                1
            } else {
                0
            };
        }
        7 => {
            if b.f700 != 0 && a.f700 != 0 {
                v5 = if a.f700 < b.f700 {
                    -1
                } else if a.f700 > b.f700 {
                    1
                } else {
                    0
                };
            } else if a.f700 != 0 {
                v5 = -1;
            } else if b.f700 != 0 {
                v5 = 1;
            } else {
                v5 = if a.f692 < b.f692 {
                    1
                } else if a.f692 > b.f692 {
                    -1
                } else {
                    0
                };
            }
        }
        8 => {
            v5 = ascii_stricmp(a3, &b.name);
        }
        _ => {}
    }
    if reverse {
        v5 = -v5;
    }
    if v5 == 0 {
        if a.f560 < b.f560 {
            v5 = -1;
        } else if a.f560 > b.f560 {
            v5 = 1;
        } else {
            return 0;
        }
    }
    v5
}

// ---------------------------------------------------------------------------
// 0x004A62C0 — track-select sprite record extraction
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub4a62c0Record {
    /// `v3[3]` of the object returned by `sub_54CFA0`.
    pub flags: u32,
    /// Unaligned dword at byte offset 2 of that object.
    pub at2: i32,
    /// `v3[1]`.
    pub word1: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub4a62c0Item {
    pub word430: u16,
    pub word438: u16,
    pub word440: u16,
    pub word448: u16,
    pub word450: u16,
}

/// `sub_4A62C0` when `mode < 9` and (`dword_826518 == 0` or mode is non-zero):
/// for each of `count` records, takes the low 12 bits of `flags` and the
/// `(flags >> 12) as u16 >> 4` field, then adds half of the high words of
/// `at2` / `word1`.  `next_id` stands for `sub_535060`.
/// In the disabled branch the decompiler clears `dword_741434`,
/// `word_741432` and `word_741430[0]`; that is reported by `false`.
pub fn sub_4a62c0(
    mode: i32,
    menu_state: i32,
    records: &[Sub4a62c0Record],
    next_id: &mut dyn FnMut() -> u16,
    out: &mut Vec<Sub4a62c0Item>,
) -> bool {
    if mode < 9 && (menu_state == 0 || mode != 0) {
        out.clear();
        for r in records {
            let low = (r.flags & 0x0fff) as u16;
            let high = (((r.flags >> 12) as u16) >> 4) as u16;
            let word448 = low.wrapping_add(((r.at2 >> 16) / 2) as u16);
            let word450 = high.wrapping_add(((r.word1 >> 16) / 2) as u16);
            out.push(Sub4a62c0Item {
                word430: next_id(),
                word438: low,
                word440: high,
                word448,
                word450,
            });
        }
        true
    } else {
        out.clear();
        false
    }
}

// ---------------------------------------------------------------------------
// 0x004A7860 — value-list edit/step key handler
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub4a7860State {
    pub value: i32,
    /// `field104` — currently highlighted row.
    pub field104: i32,
    /// `field108` — exclusive upper bound of the row index.
    pub field108: i32,
    pub editing: bool,
    pub has_value: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub4a7860Action {
    None,
    Confirm,
    Cancel,
    /// `accept && sub_4730C0(first_value) == field104`; the row update itself
    /// belongs to `sub_47A500`.
    Accept {
        matched: bool,
    },
    Step(i32),
}

/// The key-routing and clamping core of `sub_4A7860`.  `accept` stands for
/// `sub_4EC990() != 0`, `value_matches` for the `sub_4730C0` comparison.
/// Sound and the widget-side `sub_4A7700`/`sub_4A7740`/`sub_4A7780` calls are
/// reported as actions only, so the row is `partial`.
pub fn sub_4a7860(
    state: &mut Sub4a7860State,
    key: u16,
    accept: bool,
    value_matches: bool,
) -> (i32, Sub4a7860Action) {
    if !state.has_value {
        return (0, Sub4a7860Action::None);
    }
    if !state.editing {
        if key == 13 || key == 19712 {
            return (2, Sub4a7860Action::Confirm);
        }
        return (0, Sub4a7860Action::None);
    }
    let last = state.field108 - 1;
    let clamp = |v: i32| -> i32 {
        if v < 0 {
            0
        } else if v > last {
            last
        } else {
            v
        }
    };
    if key < 0x4800 {
        if key >= 13 {
            if key == 13 {
                if accept {
                    return (
                        2,
                        Sub4a7860Action::Accept {
                            matched: value_matches,
                        },
                    );
                }
                return (2, Sub4a7860Action::Cancel);
            }
            if key == 27 {
                return (2, Sub4a7860Action::Cancel);
            }
        }
        return (0, Sub4a7860Action::None);
    }
    if key <= 0x4800 {
        state.field104 = clamp(state.field104 - 1);
        return (2, Sub4a7860Action::Step(state.field104));
    }
    if key >= 0x4b00 {
        if key > 0x4b00 {
            if key != 20480 {
                return (0, Sub4a7860Action::None);
            }
            state.field104 = clamp(state.field104 + 1);
            return (2, Sub4a7860Action::Step(state.field104));
        }
        if accept {
            return (
                2,
                Sub4a7860Action::Accept {
                    matched: value_matches,
                },
            );
        }
        return (2, Sub4a7860Action::Cancel);
    }
    (0, Sub4a7860Action::None)
}

// ---------------------------------------------------------------------------
// 0x004A8480 — numeric field text composition and draw origin
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub4a8480State {
    pub x: i16,
    pub y: i16,
    pub label_present: bool,
    pub label_width: i32,
    pub has_value: bool,
    pub value: i32,
    pub editing: bool,
    /// Byte at +104: 1 selects suffix 1, 2 selects suffix 2.
    pub suffix_kind: u8,
    pub suffix1: Option<String>,
    pub suffix2: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub4a8480Layout {
    pub label_x: i16,
    pub line_y: i16,
    pub value_x: i32,
    pub text: Option<String>,
    pub editable: bool,
    pub color: u32,
}

/// Text composition half of `sub_4A8480`: `color` is `-13305387` normally
/// (`0xFF34F9D5` with the OR-ed alpha byte) and `-7104` (`0xFFFFE440` when
/// highlighted).  `editable` means the decompiled `sub_49FA40` branch would be
/// taken; the actual draw calls are not modelled, hence `partial`.
pub fn sub_4a8480(state: &Sub4a8480State, enabled: bool) -> Sub4a8480Layout {
    let base: u32 = if enabled {
        (-13305387i32) as u32
    } else {
        (-7104i32) as u32
    };
    let color = base | 0xff00_0000;
    let mut text = None;
    let mut editable = false;
    if state.has_value {
        if state.editing {
            editable = true;
        } else if state.suffix_kind == 1 && state.suffix1.is_some() {
            text = Some(format!(
                "{} {}",
                state.value,
                state.suffix1.as_deref().unwrap_or("")
            ));
        } else if state.suffix_kind == 2 && state.suffix2.is_some() {
            text = Some(format!(
                "{} {}",
                state.value,
                state.suffix2.as_deref().unwrap_or("")
            ));
        } else {
            text = Some(format!("{}", state.value));
        }
    }
    let label_width = if state.label_present {
        state.label_width
    } else {
        0
    };
    Sub4a8480Layout {
        label_x: state.x,
        line_y: state.y,
        value_x: label_width + state.x as i32,
        text,
        editable,
        color,
    }
}

// ---------------------------------------------------------------------------
// 0x004A8690 — numeric edit field accept/cancel/parse
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub4a8690State {
    pub editing: bool,
    pub value: i32,
    pub text: String,
    pub cursor: i32,
    pub clamp_enabled: bool,
    pub min: i32,
    pub max: i32,
    pub flags: u8,
    pub has_value: bool,
    pub has_changed_callback: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub4a8690Outcome {
    pub code: i32,
    pub inserted: bool,
    pub rejected_range: bool,
    pub value_changed: bool,
    pub accepted_value: Option<i32>,
}

/// Parses a leading decimal integer the way `sscanf("%d")` accepts one.
fn parse_decimal_prefix(text: &str) -> Option<i32> {
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() && bytes[i].is_ascii_whitespace() {
        i += 1;
    }
    let mut neg = false;
    if i < bytes.len() && (bytes[i] == b'-' || bytes[i] == b'+') {
        neg = bytes[i] == b'-';
        i += 1;
    }
    let start = i;
    let mut value: i64 = 0;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        value = value * 10 + (bytes[i] - b'0') as i64;
        if value > i32::MAX as i64 + 1 {
            value = i32::MAX as i64 + 1;
        }
        i += 1;
    }
    if i == start {
        return None;
    }
    let signed = if neg { -value } else { value };
    Some(signed as i32)
}

/// Complete accept/cancel/parse core of `sub_4A8690`.  Printable-key
/// insertion is delegated to `sub_4A8160` (signalled by `inserted`) and the
/// changed callback is reported by `value_changed`; both keep the row
/// `partial`.  Constants: enter key 13, escape 27, edit flag `0x20`,
/// invalid-range callback bounds `[min, max]`.
pub fn sub_4a8690(state: &mut Sub4a8690State, key: u16) -> Sub4a8690Outcome {
    let mut out = Sub4a8690Outcome::default();
    if state.editing {
        if key < 13 {
            out.inserted = true;
            out.code = 2;
            return out;
        }
        if key > 13 {
            if key == 27 {
                state.editing = false;
                state.cursor = 0;
                state.flags &= !0x20;
                out.code = 2;
                return out;
            }
            out.inserted = true;
            out.code = 2;
            return out;
        }
        state.editing = false;
        state.cursor = 0;
        let parsed = parse_decimal_prefix(&state.text);
        let mut accepted = parsed;
        if let Some(v) = parsed {
            if state.clamp_enabled && (v < state.min || v > state.max) {
                out.rejected_range = true;
                accepted = None;
                let _ = state.has_changed_callback;
            }
        }
        if let Some(v) = accepted {
            out.value_changed = state.value != v;
            state.value = v;
            out.accepted_value = Some(v);
        }
        state.flags &= !0x20;
        out.code = 2;
    } else if key == 13 && state.has_value {
        state.editing = true;
        state.cursor = 0;
        state.text = format!("{}", state.value);
        state.flags |= 0x20;
        out.code = 2;
    }
    out
}

// ---------------------------------------------------------------------------
// 0x004A88A0 / 0x004A8D50 / 0x004A92F0 — numeric/text field layouts
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub4a88a0State {
    pub x: i16,
    pub y: i16,
    pub label_present: bool,
    pub label_width: i32,
    pub has_value: bool,
    pub value: i32,
    pub editing: bool,
    /// First byte of the editing buffer at +124 (when `editing`).
    pub edit_first_byte: u8,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub4a88a0Layout {
    pub x: i16,
    pub y: i16,
    pub width: i16,
    pub height: i16,
    pub value_x: i32,
    pub text: Option<String>,
}

/// `sub_4A88A0`: fixed width 20, x/y from +12/+14, height = measured label
/// width + measured value text width.  The value text is the decimal value
/// unless the field is editing, in which case it is the buffer at +124
/// (represented by its first byte because the decompiled branch passes
/// `v8 + 124` directly).  Width measurement is a caller closure.
pub fn sub_4a88a0<F>(state: &Sub4a88a0State, mut measure: F) -> Sub4a88a0Layout
where
    F: FnMut(&[u8]) -> i32,
{
    let label_w = if state.label_present {
        state.label_width
    } else {
        0
    };
    let mut value_w = 0i32;
    let mut text = None;
    if state.has_value {
        if state.editing {
            let buf = [state.edit_first_byte];
            value_w = measure(&buf);
            text = Some(String::from_utf8_lossy(&buf).into_owned());
        } else {
            let rendered = format!("{}", state.value).into_bytes();
            value_w = measure(&rendered);
            text = Some(String::from_utf8_lossy(&rendered).into_owned());
        }
    }
    Sub4a88a0Layout {
        x: state.x,
        y: state.y,
        width: 20,
        height: (value_w + label_w) as i16,
        value_x: label_w + state.x as i32,
        text,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub4a8d50Layout {
    pub x: i16,
    pub y: i16,
    pub width: i16,
    pub height: i16,
}

/// `sub_4A8D50`: fixed width 29 (`*(_WORD *)(a1 + 44) = 29`), height is the
/// sum of the label width (only when `field88 != 0`) and the value width
/// (only when `field96 != 0`).  Zero for absent fields, matching the
/// decompiled `v4 = 0` initialisation.
pub fn sub_4a8d50(
    x: i16,
    y: i16,
    label_present: bool,
    label_width: i32,
    value_present: bool,
    value_width: i32,
) -> Sub4a8d50Layout {
    let v3 = if label_present { label_width } else { 0 };
    let v4 = if value_present { value_width } else { 0 };
    Sub4a8d50Layout {
        x,
        y,
        width: 29,
        height: (v4 + v3) as i16,
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub4a92f0State {
    pub x: i16,
    pub y: i16,
    /// Byte at +94: shifts the field right by label width + 10.
    pub shifted: bool,
    pub has_font: bool,
    pub font_width: i32,
    pub has_value: bool,
    pub value: u8,
    pub editing: bool,
    pub edit_first_byte: u8,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub4a92f0Layout {
    pub x: i16,
    pub y: i16,
    pub width: i16,
    pub height: i16,
    pub text: Option<String>,
}

/// `sub_4A92F0`: width 20; when byte +94 is non-zero the x position is
/// `field12 + measure(label) + 10`.  The text is the editing buffer when
/// word +92 is set, otherwise the unsigned byte pointed to by +108 rendered
/// with `%d`.  Measurement is a caller closure.
pub fn sub_4a92f0<F>(state: &Sub4a92f0State, mut measure: F) -> Sub4a92f0Layout
where
    F: FnMut(&[u8]) -> i32,
{
    let font_w = if state.shifted && state.has_font {
        state.font_width + 10
    } else {
        0
    };
    let text = if state.has_value {
        if state.editing {
            Some((state.edit_first_byte as char).to_string())
        } else {
            Some(format!("{}", state.value))
        }
    } else {
        None
    };
    let value_w = match &text {
        Some(t) => measure(t.as_bytes()),
        None => 0,
    };
    let base_font_w = if state.has_font { state.font_width } else { 0 };
    Sub4a92f0Layout {
        x: state.x.wrapping_add(font_w as i16),
        y: state.y,
        width: 20,
        height: (value_w + base_font_w) as i16,
        text,
    }
}

// ---------------------------------------------------------------------------
// 0x004A89E0 / 0x004A8EC0 / 0x004A9890 / 0x004A9E90 — more field layouts
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub4a89e0State {
    pub x: i16,
    pub y: i16,
    pub editing: bool,
    /// Word at +94, updated to `(period_counter + 1) % 30` while editing.
    pub period: u16,
    /// High word of the dword at +92.
    pub period_counter: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub4a89e0Layout {
    pub x: i16,
    pub y: i16,
    pub value_x: i32,
    pub updated_period: Option<u16>,
    pub suffix_x: Option<i32>,
}

/// `sub_4A89E0`: `value_x = measure(label) + 10 + x` when the label exists.
/// In the editing branch the period is `((period_counter + 1) % 30)` and a
/// suffix is placed after the value when `period_counter < 15`.  The actual
/// draw calls are not modelled, so the row is `partial`.
pub fn sub_4a89e0(
    state: &mut Sub4a89e0State,
    has_label: bool,
    label_width: i32,
    has_second: bool,
    second_width: i32,
) -> Sub4a89e0Layout {
    let label_w = if has_label { label_width } else { 0 };
    let value_x = label_w + 10 + state.x as i32;
    let mut updated_period = None;
    let mut suffix_x = None;
    if has_second && state.editing {
        let p = (state.period_counter + 1) % 30;
        state.period = p as u16;
        updated_period = Some(state.period);
        if state.period_counter < 15 {
            suffix_x = Some(value_x + second_width);
        }
    }
    Sub4a89e0Layout {
        x: state.x,
        y: state.y,
        value_x,
        updated_period,
        suffix_x,
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub4a8ec0State {
    pub x: i16,
    pub y: i16,
    pub label_present: bool,
    pub label_width: i32,
    pub has_value: bool,
    pub value: u8,
    pub editing: bool,
    pub edit_text: String,
    pub suffix_kind: u8,
    pub suffix1: Option<String>,
    pub suffix2: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub4a8ec0Layout {
    pub x: i16,
    pub y: i16,
    pub value_x: i32,
    pub text: Option<String>,
    pub editable: bool,
    pub color: u32,
}

/// `sub_4A8EC0`: same colour pair as `sub_4A8480` (`-13305387` / `-7104`
/// before the `0xFF000000` alpha OR), width 20, and the value is an unsigned
/// byte rendered with `%d`.  `partial`: the text/style draw helper is only
/// represented by `text`/`editable`.
pub fn sub_4a8ec0(state: &Sub4a8ec0State, enabled: bool) -> Sub4a8ec0Layout {
    let base: u32 = if enabled {
        (-13305387i32) as u32
    } else {
        (-7104i32) as u32
    };
    let color = base | 0xff00_0000;
    let mut text = None;
    let mut editable = false;
    if state.has_value {
        if state.editing {
            editable = true;
            text = Some(state.edit_text.clone());
        } else if state.suffix_kind == 1 && state.suffix1.is_some() {
            text = Some(format!(
                "{} {}",
                state.value,
                state.suffix1.as_deref().unwrap_or("")
            ));
        } else if state.suffix_kind == 2 && state.suffix2.is_some() {
            text = Some(format!(
                "{} {}",
                state.value,
                state.suffix2.as_deref().unwrap_or("")
            ));
        } else {
            text = Some(format!("{}", state.value));
        }
    }
    let label_w = if state.label_present {
        state.label_width
    } else {
        0
    };
    Sub4a8ec0Layout {
        x: state.x,
        y: state.y,
        value_x: label_w + state.x as i32,
        text,
        editable,
        color,
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub4a9890State {
    pub x: i16,
    pub y: i16,
    pub label_present: bool,
    pub label_width: i32,
    pub has_value: bool,
    pub value: f32,
    pub editing: bool,
    pub edit_text: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub4a9890Layout {
    pub x: i16,
    pub y: i16,
    pub width: i16,
    pub height: i16,
    pub text: Option<String>,
}

/// `sub_4A9890`: fixed width 20 and height = label width + text width.
/// The non-editing branch truncates the float to an integer and formats it
/// through a `double` with `%.6f`; `partial` because the original stack-slot
/// type pun is not fully recoverable.
pub fn sub_4a9890<F>(state: &Sub4a9890State, mut measure: F) -> Sub4a9890Layout
where
    F: FnMut(&[u8]) -> i32,
{
    let label_w = if state.label_present {
        state.label_width
    } else {
        0
    };
    let mut value_w = 0i32;
    let mut text = None;
    if state.has_value {
        let rendered = if state.editing {
            state.edit_text.clone()
        } else {
            format!("{:.6}", state.value.trunc() as f64)
        };
        value_w = measure(rendered.as_bytes());
        text = Some(rendered);
    }
    Sub4a9890Layout {
        x: state.x,
        y: state.y,
        width: 20,
        height: (value_w + label_w) as i16,
        text,
    }
}

/// `sub_4A9E90`: geometry identical to `sub_4A9890`; the decompiler rendered
/// the non-editing `%.6f` argument through a `double` local.  `partial`, with
/// the caller-supplied value used for the numeric text.
pub fn sub_4a9e90<F>(state: &Sub4a9890State, mut measure: F) -> Sub4a9890Layout
where
    F: FnMut(&[u8]) -> i32,
{
    let label_w = if state.label_present {
        state.label_width
    } else {
        0
    };
    let mut value_w = 0i32;
    let mut text = None;
    if state.has_value {
        let rendered = if state.editing {
            state.edit_text.clone()
        } else {
            format!("{:.6}", state.value as f64)
        };
        value_w = measure(rendered.as_bytes());
        text = Some(rendered);
    }
    Sub4a9890Layout {
        x: state.x,
        y: state.y,
        width: 20,
        height: (value_w + label_w) as i16,
        text,
    }
}

// ---------------------------------------------------------------------------
// 0x004AA380 — distance-driven brightness ramp
// ---------------------------------------------------------------------------

/// `sub_4AA380`: if either guard returns non-zero (`extra_early` /
/// `extra_255`), returns 1 / 255.  Otherwise builds `v7` from `a1`:
/// - `a1 > 430`: clamp to 470 and `v7 = 256 - 255*(v6-430)/40`;
/// - `a1 < 130`: `a1 > 90` → `256 - 255*(130-a1)/40`, else 1;
/// - otherwise 255.
///
/// Then `far` (`dword_5B9280 >> 16`) and `near` (`(int)unk_5B926C >> 16`)
/// scale it: `far < 130` → 0; `130 <= far < 460` → `(far-130)*v7/330`;
/// `far >= 460` → for `near > 130`: `near <= 470` → `(470-near)*v7/340`,
/// else 0; `near <= 130` leaves it unchanged.  A zero result becomes 1.
pub fn sub_4aa380(a1: i32, extra_early: bool, extra_255: bool, far: i32, near: i32) -> i32 {
    if extra_early {
        return 1;
    }
    if extra_255 {
        return 255;
    }
    let mut v7: i32;
    if a1 > 430 {
        let v6 = if a1 <= 470 { a1 } else { 470 };
        let v2 = v6 - 430;
        v7 = 256 - 255 * v2 / 40;
    } else if a1 < 130 {
        if a1 > 90 {
            let v2 = 130 - a1;
            v7 = 256 - 255 * v2 / 40;
        } else {
            v7 = 1;
        }
    } else {
        v7 = 255;
    }
    if far >= 460 {
        if near > 130 {
            if near <= 470 {
                v7 = (470 - near) * v7 / 340;
            } else {
                v7 = 0;
            }
        }
    } else if far >= 130 {
        v7 = (far - 130) * v7 / 330;
    } else {
        v7 = 0;
    }
    if v7 == 0 {
        1
    } else {
        v7
    }
}

// ---------------------------------------------------------------------------
// 0x004AEE90 — dropdown panel extent from measured item widths
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub4aee90Kind {
    Tracks,
    RecTrk,
    Other,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub4aee90State {
    pub x: i16,
    pub y: i16,
    /// Word at +122.
    pub row_count: u16,
    /// Flags byte at +11.
    pub flags11: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub4aee90Layout {
    /// `[height, width, x0, y0]` as stored at offsets 38..44.
    pub rect: [i16; 4],
    pub width: i32,
    pub height: i32,
}

/// `sub_4AEE90`: width starts at 40, grows to the widest `i16` item, adds
/// `extra_width + 10` when `flags11 & 8`, then adds `gap + 5` where `gap` is
/// 35 for `Tracks`/`RecTrk` and 15 otherwise.  Height is
/// `16 * row_count + 14`; x0 is `x - width`, y0 is `y + 16`.
/// `None` is the delegated `sub_4AD630(a1)` branch (`word100 == 0` or no
/// list).  `partial`: the list iteration and `sub_47F320` are external.
pub fn sub_4aee90(
    kind: Sub4aee90Kind,
    state: &Sub4aee90State,
    has_condition: bool,
    list_available: bool,
    item_widths: &[i32],
    extra_width: i32,
) -> Option<Sub4aee90Layout> {
    if !has_condition || !list_available {
        return None;
    }
    let gap = match kind {
        Sub4aee90Kind::Tracks | Sub4aee90Kind::RecTrk => 35,
        Sub4aee90Kind::Other => 15,
    };
    let mut width = 40i16;
    for &w in item_widths {
        let w16 = w as i16;
        if w16 > width {
            width = w16;
        }
    }
    let mut width = width as i32;
    if state.flags11 & 8 != 0 {
        width += extra_width + 10;
    }
    width += gap + 5;
    let height = 16 * state.row_count as i32 + 14;
    let x0 = state.x as i32 - width;
    let y0 = state.y as i32 + 16;
    Some(Sub4aee90Layout {
        rect: [height as i16, width as i16, x0 as i16, y0 as i16],
        width,
        height,
    })
}

// ---------------------------------------------------------------------------
// 0x004AF000 / 0x004AF240 — list row label placement
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub4af000Outcome {
    pub text_x: i16,
    pub text_y: i16,
    pub color: i32,
    pub rgb_override: i32,
    pub has_frame: bool,
    pub shifted_label: bool,
}

/// `sub_4AF000`: a non-zero `a2` selects colour `-1`/`-1`, otherwise
/// `-7104` for text and `-176` for the frame.  When byte +94 is non-zero the
/// label is drawn at x, otherwise at x+22.  `word92 != 0` triggers the
/// `sub_5378D0` frame.  Draw calls are not modelled → `partial`.
pub fn sub_4af000(
    x: i16,
    y: i16,
    indented: bool,
    inverted: bool,
    has_frame: bool,
) -> Sub4af000Outcome {
    Sub4af000Outcome {
        text_x: if indented { x } else { x.wrapping_add(22) },
        text_y: y,
        color: if inverted { -1 } else { -7104 },
        rgb_override: if inverted { -1 } else { -176 },
        has_frame,
        shifted_label: indented,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub4af240Outcome {
    pub x: i16,
    pub y: i16,
    pub color: i32,
    pub style: i32,
    pub pen: [i32; 4],
}

/// `sub_4AF240`: draws `field88` at `(word12 + 100, word14 + 2)` with
/// `style = 5` and colour `-13305387` (or `-1` when `inverted`).  The four
/// signed constants passed to `sub_537B20` are preserved.  Draw helpers are
/// not modelled → `partial`.
pub fn sub_4af240(x: i16, y: i16, inverted: bool) -> Sub4af240Outcome {
    Sub4af240Outcome {
        x: x.wrapping_add(100),
        y: y.wrapping_add(2),
        color: if inverted { -1 } else { -13305387 },
        style: 5,
        pen: [-1610612640, -1610612656, -805306336, -805306352],
    }
}

// ---------------------------------------------------------------------------
// 0x004BF420 — grid-layout arithmetic (callback fed)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub4bf420Layout {
    pub row_count: i16,
    pub word120: i16,
    pub word40: i16,
    pub word38: i16,
    pub word42: i16,
    pub word44: i16,
    pub word202: i16,
    pub word204: i16,
    pub word206: i16,
    pub word208: i16,
    pub word210: i16,
    pub word212: i16,
    pub word214: i16,
    pub word216: i16,
}

/// The arithmetic half of `sub_4BF420`.  The decompiled callback at +116 is
/// represented by the values it returns: raw row count, `word110`, `word112`,
/// `v8`, and the per-row heights stored from +90.  Row count is clamped to
/// `1..=10`; `word44 = word110 * (min(word110>>16, v8) + 1)` truncated to
/// 16 bits; `word120` is the truncated sum of row heights; fixed fields are
/// `42 = v9+18`, `202 = word14`, `206 = 16`, `208 = 16`, `210 = word14 +
/// word44 - 11`, `212/204 = v9 + word238 + 2`.  The callback itself and the
/// trailing draw setup are outside this helper → `partial`.
#[allow(clippy::too_many_arguments)]
pub fn sub_4bf420(
    raw_row_count: i32,
    word110: i16,
    word112: i16,
    v8: i32,
    mut heights: impl FnMut(usize) -> i16,
    word238: i16,
    word14: i16,
    v9: i32,
) -> Sub4bf420Layout {
    let mut rows = raw_row_count;
    if rows < 1 {
        rows = 1;
    } else if rows > 10 {
        rows = 10;
    }
    let row_count = rows as i16;
    let mut sum: i32 = 0;
    for i in 0..rows as usize {
        sum = sum.wrapping_add(heights(i) as i32);
    }
    let word120 = sum as i16;
    // `*(int *)(a1 + 110) >> 16` reads the high word of the dword at +110,
    // i.e. the value stored at +112 (`word112`), as an unsigned 16-bit value.
    let mut v2 = word112 as u16 as i32;
    if v2 >= v8 {
        v2 = v8;
    }
    let word44 = (word110 as u16).wrapping_mul((v2 + 1) as u16) as i16;
    let v9w = v9 as i16;
    Sub4bf420Layout {
        row_count,
        word120,
        word40: word238,
        word38: word14,
        word42: v9w.wrapping_add(18),
        word44,
        word202: word14,
        word204: v9w.wrapping_add(word238).wrapping_add(2),
        word206: 16,
        word208: 16,
        word210: word14.wrapping_add(word44).wrapping_sub(11),
        word212: v9w.wrapping_add(word238).wrapping_add(2),
        word214: 16,
        word216: 16,
    }
}

// ---------------------------------------------------------------------------
// 0x004C0290 — selected-event fallback and table lookup
// ---------------------------------------------------------------------------

/// `sub_4C0290`: `v4` starts at -1.  With a valid menu id (`!= -1`):
/// - modes 0, 2, 3, 4: scan the first 19 entries; whenever
///   `(entry & 0xFF) == 1 && entry >> 28 == dword_741CC4`, set
///   `v4 = dword_7C4D28[0]` (the last matching entry wins).
/// - mode 1: scan 38 entries; for matching entries with `j < 19` set
///   `v4 = dword_741CC4 ^ (entry >> 28)` (zero for a match) and for
///   `j >= 19` set `v4 = 1`.
///
/// Finally `v2 = 0` when `v4 == -1` otherwise `dword_661A88[v4]`.
/// Returns `(v4, v2)`.
pub fn sub_4c0290(
    menu_id: i32,
    mode: i32,
    entries: &[u32],
    last_selected: i32,
    table: &[i32],
) -> (i32, i32) {
    let mut v4: i32 = -1;
    if menu_id != -1 {
        match mode {
            0 | 2 | 3 | 4 => {
                for i in 0..19 {
                    if let Some(&e) = entries.get(i) {
                        if (e as u8) == 1 && ((e >> 28) as i32) == menu_id {
                            v4 = last_selected;
                        }
                    }
                }
            }
            1 => {
                for j in 0..38 {
                    if let Some(&e) = entries.get(j) {
                        if (e as u8) == 1 {
                            let v1 = (e >> 28) as i32;
                            if v1 == menu_id {
                                let v0 = if j < 19 { menu_id ^ v1 } else { 1 };
                                v4 = v0;
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
    let v2 = if v4 == -1 {
        0
    } else {
        table.get(v4 as usize).copied().unwrap_or(0)
    };
    (v4, v2)
}

// ---------------------------------------------------------------------------
// 0x004C0700 — boost-stage timer and prompt selection
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub4c0700State {
    /// `byte_5B9A4C`, the cached stage byte (`100` means unset).
    pub cache: u8,
    /// Byte at +1107 of the vehicle record.
    pub byte_1107: u8,
    /// Signed dword at +1084; the decompilation compares it to float bits.
    pub value_1084: i32,
    /// Signed dword at +1248 (timer).
    pub timer_1248: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub4c0700Action {
    None,
    /// `sub_4C1760(timeout)` with 4200/5200/6200/7200.
    Timer(i32),
    /// `sub_46EB20(..., 5000, ...)` scale prompt (arguments 32, 40000).
    ScalePrompt(i32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub4c0700Outcome {
    pub state: Sub4c0700State,
    pub action: Sub4c0700Action,
    /// The decompiled temporary `v5` would be 181 instead of 1.
    pub v5_is_181: bool,
    pub penalty_40000: bool,
}

/// `sub_4C0700`: the cache byte `100` is replaced by byte +1107 without a
/// timer.  Otherwise when `gate` (`sub_4C14E0() != 0`) and
/// `i32_bits(+1084) >= 1036831949` (`0.1f`): stage bytes `>= 2` select
/// 4200/5200/6200/7200 for timer `< 2000/3000/4000/else`; stages 0/1 with
/// `i32_bits(+1084) > 1065353216` (`1.0f`) request the `5000` prompt.
/// `partial`: the two UI calls are returned as actions.
pub fn sub_4c0700(state: &mut Sub4c0700State, gate: bool) -> Sub4c0700Outcome {
    let old_cache = state.cache;
    let mut action = Sub4c0700Action::None;
    let mut v5_is_181 = false;
    let mut penalty_40000 = false;
    if gate {
        if state.cache == 100 {
            state.cache = state.byte_1107;
        } else if state.value_1084 >= 1036831949 {
            state.cache = state.byte_1107;
            if state.byte_1107 >= 2 {
                v5_is_181 = state.byte_1107 < old_cache;
                if state.timer_1248 >= 2000 {
                    if state.timer_1248 >= 3000 {
                        if state.timer_1248 >= 4000 {
                            action = Sub4c0700Action::Timer(7200);
                        } else {
                            action = Sub4c0700Action::Timer(6200);
                        }
                    } else {
                        action = Sub4c0700Action::Timer(5200);
                    }
                } else {
                    action = Sub4c0700Action::Timer(4200);
                }
            } else if state.byte_1107 != 1 && state.value_1084 > 1065353216 {
                penalty_40000 = true;
                action = Sub4c0700Action::ScalePrompt(5000);
            }
        }
    }
    Sub4c0700Outcome {
        state: *state,
        action,
        v5_is_181,
        penalty_40000,
    }
}

// ---------------------------------------------------------------------------
// 0x004DACE0 — bounding-box clip edge flags
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub4dace0Bounds {
    pub min_x: i32,
    pub max_x: i32,
    pub min_y: i32,
    pub max_y: i32,
    pub max_z: i32,
    /// `dword_5BC568 < 0`
    pub z_gate_negative: bool,
}

/// `sub_4DACE0`: for each point, an invalid z (`z < 0 || z >= max_z`, or for
/// the first point the `z_gate_negative` short-circuit) yields flag `16`.
/// Otherwise y below `min_y` or negative sets `8`, y above `max_y` sets `4`,
/// x below `min_x` or negative sets bit `1`, x above `max_x` sets bit `2`.
/// Returns `(first_flags, second_flags)`; the trailing draw call is not
/// modelled → `partial`.
pub fn sub_4dace0(
    x1: i32,
    y1: i32,
    z1: i32,
    x2: i32,
    y2: i32,
    z2: i32,
    bounds: &Sub4dace0Bounds,
) -> (u8, u8) {
    fn one(x: i32, y: i32, z: i32, bounds: &Sub4dace0Bounds, gate: bool) -> u8 {
        if gate || z < 0 || z >= bounds.max_z {
            return 16;
        }
        let mut v = 0u8;
        if y < 0 || y < bounds.min_y {
            v = 8;
        } else if y > bounds.max_y {
            v = 4;
        }
        if x < 0 || x < bounds.min_x {
            v |= 1;
        } else if x > bounds.max_x {
            v |= 2;
        }
        v
    }
    (
        one(x1, y1, z1, bounds, bounds.z_gate_negative),
        one(x2, y2, z2, bounds, false),
    )
}

// ---------------------------------------------------------------------------
// 0x004E1890 / 0x004E1A40 — "glow" INI line formatting and parsing
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sub4e1890Record {
    /// Packed four bytes at record +0: [3]=A? [2], [1], [0]; formatted in
    /// the order byte3, byte2, byte1, byte0.
    pub packed: u32,
    /// Signed 16-bit word at record +4.
    pub offset4: i16,
    pub at6: u8,
    pub at7: u8,
    /// Float at record +8.
    pub value: f32,
    /// Dword at +12, divided by 64 by the formatter.
    pub at12: i32,
    /// Dword at +16, divided by 64 by the formatter.
    pub at16: i32,
    /// Dword at +20.
    pub at20: i32,
}

/// Formats the 32 `glow%d` lines exactly like `sub_4E1890`:
/// `"[%d,%d,%d,%d], %d, %d, %d, %0.2f, (%d, %d), T%d"` with the four
/// packed bytes emitted high-to-low and the two `(dword >> 6)` fields.
/// `sub_4E1890` then calls `WritePrivateProfileStringA`; that file write is
/// not modelled, so the row is `partial`.
pub fn sub_4e1890_format(records: &[Sub4e1890Record; 32]) -> Vec<(String, String)> {
    let mut out = Vec::with_capacity(32);
    for (i, r) in records.iter().enumerate() {
        let b3 = (r.packed >> 24) & 0xff;
        let b2 = (r.packed >> 16) & 0xff;
        let b1 = (r.packed >> 8) & 0xff;
        let b0 = r.packed & 0xff;
        let key = format!("glow{}", i);
        let value = format!(
            "[{},{},{},{}], {}, {}, {}, {:.2}, ({}, {}), T{}",
            b3,
            b2,
            b1,
            b0,
            r.offset4,
            r.at6,
            r.at7,
            r.value,
            r.at12 / 64,
            r.at16 / 64,
            r.at20
        );
        out.push((key, value));
    }
    out
}

fn parse_int_ws(s: &str, pos: &mut usize) -> Option<i64> {
    let b = s.as_bytes();
    while *pos < b.len() && (b[*pos] == b' ' || b[*pos] == b'\t') {
        *pos += 1;
    }
    let start = *pos;
    if *pos < b.len() && (b[*pos] == b'-' || b[*pos] == b'+') {
        *pos += 1;
    }
    let digits = *pos;
    let mut v: i64 = 0;
    while *pos < b.len() && b[*pos].is_ascii_digit() {
        v = v * 10 + (b[*pos] - b'0') as i64;
        *pos += 1;
    }
    if *pos == digits {
        *pos = start;
        return None;
    }
    let neg = b[start] == b'-';
    Some(if neg { -v } else { v })
}

fn parse_f32_ws(s: &str, pos: &mut usize) -> Option<f32> {
    let b = s.as_bytes();
    while *pos < b.len() && (b[*pos] == b' ' || b[*pos] == b'\t') {
        *pos += 1;
    }
    let start = *pos;
    while *pos < b.len() && matches!(b[*pos], b'0'..=b'9' | b'.' | b'-' | b'+' | b'e' | b'E') {
        *pos += 1;
    }
    s[start..*pos].parse::<f32>().ok()
}

/// Parses one formatted line back with the same field order as `sub_4E1A40`.
/// On success updates `record` exactly as the decompiled assignment does
/// (`packed = b0 | b1<<8 | b2<<16 | b3<<24`, `at12 = x<<6`, `at16 = y<<6`).
/// `partial`: the `GetPrivateProfileStringA` loop over 32 entries and the
/// default-preserving behavior for malformed lines are outside this helper.
pub fn sub_4e1a40_parse_line(line: &str, record: &mut Sub4e1890Record) -> bool {
    let b = line.as_bytes();
    let mut p = 0usize;
    let expect = |p: &mut usize, ch: u8| -> bool {
        while *p < b.len() && (b[*p] == b' ' || b[*p] == b'\t') {
            *p += 1;
        }
        if *p < b.len() && b[*p] == ch {
            *p += 1;
            true
        } else {
            false
        }
    };
    if !expect(&mut p, b'[') {
        return false;
    }
    let Some(v9) = parse_int_ws(line, &mut p) else {
        return false;
    };
    if !expect(&mut p, b',') {
        return false;
    }
    let Some(v10) = parse_int_ws(line, &mut p) else {
        return false;
    };
    if !expect(&mut p, b',') {
        return false;
    }
    let Some(v11) = parse_int_ws(line, &mut p) else {
        return false;
    };
    if !expect(&mut p, b',') {
        return false;
    }
    let Some(v12) = parse_int_ws(line, &mut p) else {
        return false;
    };
    if !expect(&mut p, b']') || !expect(&mut p, b',') {
        return false;
    }
    let Some(v13) = parse_int_ws(line, &mut p) else {
        return false;
    };
    if !expect(&mut p, b',') {
        return false;
    }
    let Some(v14) = parse_int_ws(line, &mut p) else {
        return false;
    };
    if !expect(&mut p, b',') {
        return false;
    }
    let Some(v15) = parse_int_ws(line, &mut p) else {
        return false;
    };
    if !expect(&mut p, b',') {
        return false;
    }
    let Some(v19) = parse_f32_ws(line, &mut p) else {
        return false;
    };
    if !expect(&mut p, b',') || !expect(&mut p, b'(') {
        return false;
    }
    let Some(v16) = parse_int_ws(line, &mut p) else {
        return false;
    };
    if !expect(&mut p, b',') {
        return false;
    }
    let Some(v17) = parse_int_ws(line, &mut p) else {
        return false;
    };
    if !expect(&mut p, b')') || !expect(&mut p, b',') || !expect(&mut p, b'T') {
        return false;
    }
    let Some(v18) = parse_int_ws(line, &mut p) else {
        return false;
    };
    let b0 = (v12 as u8) as u32;
    let b1 = (v11 as u8) as u32;
    let b2 = (v10 as u8) as u32;
    let b3 = (v9 as u8) as u32;
    record.packed = b0 | (b1 << 8) | (b2 << 16) | (b3 << 24);
    record.offset4 = v13 as i16;
    record.at6 = v14 as u8;
    record.at7 = v15 as u8;
    record.value = v19;
    record.at12 = (v16 as i32) << 6;
    record.at16 = (v17 as i32) << 6;
    record.at20 = v18 as i32;
    true
}

// ---------------------------------------------------------------------------
// 0x004E59A0 — word field defaults and equal division of slots
// ---------------------------------------------------------------------------

/// Defaults from `sub_4E59A0`: `spacing` (word +142) 0 → 10, `count` (+144)
/// 0 → 1, `total` (+146) 0 → 280, `step` (+148) 0 → `16*spacing + 8`.
/// When any of the `count` bytes is zero the function fills **all** of them
/// with `total / count` (the decompiled inner loop).  Returns the four
/// resolved words and mutates `bytes` to `count` entries.  `partial`: the
/// clear of the tail fields and the widget lookup at +24 are not modelled.
pub fn sub_4e59a0(
    spacing: u16,
    count: u16,
    total: u16,
    step: u16,
    bytes: &mut Vec<u8>,
) -> (u16, u16, u16, u16) {
    let spacing = if spacing == 0 { 10 } else { spacing };
    let count = if count == 0 { 1 } else { count };
    let total = if total == 0 { 280 } else { total };
    let step = if step == 0 {
        spacing.wrapping_mul(16).wrapping_add(8)
    } else {
        step
    };
    let n = count as usize;
    bytes.resize(n, 0);
    bytes.truncate(n);
    if bytes.iter().any(|&b| b == 0) {
        let fill = (total as i32 / n as i32) as u8;
        for b in bytes.iter_mut() {
            *b = fill;
        }
    }
    (spacing, count, total, step)
}

// ---------------------------------------------------------------------------
// 0x004E9A50 — basis-space transform of a delta vector
// ---------------------------------------------------------------------------

/// `sub_4E9A50`: `delta = a3 - a2`; `v8` (nine floats) is produced by
/// `sub_546FE0(delta, v8)`, represented here by `make_basis`.  It then takes
/// `v9 = delta.x*v8[0] + delta.y*v8[3] + delta.z*v8[6]` and
/// `v11 = delta.x*v8[2] + delta.y*v8[5] + delta.z*v8[8]` (the middle row is
/// multiplied by the literal zero) and returns
/// `(v9*a1[1] + v11*a1[7]) + a2[1]` cast to `f32`.  All arithmetic is done
/// in `f64` as in the decompilation.
pub fn sub_4e9a50<F>(a1: &[f32; 9], a2: &[f32; 3], a3: &[f32; 3], make_basis: F) -> f32
where
    F: FnOnce([f32; 3]) -> [f32; 9],
{
    let d0 = (a3[0] - a2[0]) as f64;
    let d1 = (a3[1] - a2[1]) as f64;
    let d2 = (a3[2] - a2[2]) as f64;
    let basis = make_basis([a3[0] - a2[0], a3[1] - a2[1], a3[2] - a2[2]]);
    let b = basis.map(|x| x as f64);
    let v9 = d0 * b[0] + d1 * b[3] + d2 * b[6];
    let v11 = d0 * b[2] + d1 * b[5] + d2 * b[8];
    let out_y = v9 * a1[1] as f64 + v11 * a1[7] as f64 + a2[1] as f64;
    out_y as f32
}

// ---------------------------------------------------------------------------
// 0x004E5630 — callback list traversal helpers
// ---------------------------------------------------------------------------

/// `sub_4E5630` mode 0/1 counts how many leading nodes accept the callback
/// predicate before the list ends or the callback returns false.  The
/// decompiled mode 0 uses a no-argument callback, mode 1 an `(a3, index)`
/// callback; both are represented by `predicate(value, index)`.
pub fn sub_4e5630_count(values: &[i32], mut predicate: impl FnMut(i32, usize) -> bool) -> i32 {
    let mut count = 0i32;
    for (i, &v) in values.iter().enumerate() {
        if !predicate(v, i) {
            break;
        }
        count += 1;
    }
    count
}

/// The insertion walk used by `sub_4E5630` cases 2/3: the first node starts
/// the new order; every following node is inserted before the first existing
/// node for which `compare(item, node)` equals the target (`1` for mode 2,
/// `-1` for mode 3), otherwise appended.  The critical section and the real
/// callback are not modelled → `partial`.
pub fn sub_4e5630_order(
    values: &[i32],
    mode: i32,
    mut compare: impl FnMut(i32, i32) -> i32,
) -> Vec<i32> {
    if values.is_empty() {
        return Vec::new();
    }
    if mode != 2 && mode != 3 {
        return values.to_vec();
    }
    let target = if mode == 3 { -1 } else { 1 };
    let mut out = vec![values[0]];
    for &item in &values[1..] {
        let mut inserted = false;
        for idx in 0..out.len() {
            if compare(item, out[idx]) == target {
                out.insert(idx, item);
                inserted = true;
                break;
            }
        }
        if !inserted {
            out.push(item);
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 0x004EDC50 — signed 16-bit pixel to packed 4-bit channel conversion
// ---------------------------------------------------------------------------

/// The per-pixel expression from `sub_4EDC50` (mode 7):
/// `if (x >> 15) != 0 { (x>>2)&0xF0F0 | (x>>3)&0xFF00 | (x>>1)&0xF00F } else 0`
/// computed in 32-bit signed arithmetic and truncated to `u16`.
pub fn sub_4edc50_convert_word(x: i16) -> u16 {
    let v = x as i32;
    if v >> 15 != 0 {
        (((v >> 2) & 0xF0F0) | ((v >> 3) & 0xFF00) | ((v >> 1) & 0xF00F)) as u16
    } else {
        0
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sub4edc50Outcome {
    /// Mode 3: pass the source buffer straight to `dword_9E8004`.
    Copy,
    /// Mode 7: allocate, convert each word and pass the result on.
    Converted(Vec<u16>),
    /// Any other mode: `sub_4010E0("Invalid car text...")`.
    Invalid,
}

/// `sub_4EDC50` mode dispatch: `3` copies, `7` converts, everything else is
/// invalid.  Allocation and the `dword_9E8004` hand-off are external, so the
/// row is `partial`.
pub fn sub_4edc50(mode: i32, src: &[i16]) -> Sub4edc50Outcome {
    match mode {
        3 => Sub4edc50Outcome::Copy,
        7 => Sub4edc50Outcome::Converted(src.iter().map(|&x| sub_4edc50_convert_word(x)).collect()),
        _ => Sub4edc50Outcome::Invalid,
    }
}

// ---------------------------------------------------------------------------
// 0x004EF310 — nearest colour/sample selection
// ---------------------------------------------------------------------------

/// `sub_4EF310`: initialises the best distance to `1000.0` and the best index
/// to 0, then scans every sample of the count at `*(a1 + 2080)` (each sample
/// is the four bytes at `a1 + 2084 + 4*i`).  The per-sample conversion and
/// distance computation (`sub_4EE210` / `sub_546ED0` / `sub_547600`) are a
/// caller closure; a distance strictly below the running best replaces it.
/// Returns `(best_index, best_distance)`.
pub fn sub_4ef310<F>(initial: [u8; 4], samples: &[[u8; 4]], mut distance: F) -> (i32, f32)
where
    F: FnMut([u8; 4], [u8; 4]) -> f32,
{
    let mut best_distance = 1000.0f32;
    let mut best_index = 0i32;
    for (i, &sample) in samples.iter().enumerate() {
        let d = distance(initial, sample);
        if (d as f64) < best_distance as f64 {
            best_index = i as i32;
            best_distance = d;
        }
    }
    (best_index, best_distance)
}

// ---------------------------------------------------------------------------
// 0x004F0A70 — triangle visibility predicate
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sub4f0a70Vertex {
    pub x: f32,
    pub y: f32,
    /// Byte at vertex +20 (flags; bit 0x10 excludes edges).
    pub flags20: u8,
}

/// One candidate face from the `132`-byte records at
/// `a1 + 4 + 132*i`, with its three vertex indices and the byte at +7.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub4f0a70Face {
    pub p0: usize,
    pub p1: usize,
    pub p2: usize,
    pub flag7: u8,
}

/// The orientation predicate repeated in `sub_4F0A70`: a face with bit 0 in
/// `flag7` is never a candidate; otherwise all three `flags20` bytes must
/// have bit `0x10` clear, and `dword_823C88` must differ from the boolean
/// `(p0.y-p1.y)*(p2.x-p1.x) > (p2.y-p1.y)*(p0.x-p1.x)` (the decompiled
/// `dword_823C88 != lhs > rhs` with `>` binding tighter than `!=`).
pub fn sub_4f0a70_orientation(
    face: &Sub4f0a70Face,
    v0: &Sub4f0a70Vertex,
    v1: &Sub4f0a70Vertex,
    v2: &Sub4f0a70Vertex,
    dword_823c88: i32,
) -> bool {
    if face.flag7 & 1 != 0 {
        return false;
    }
    if (v0.flags20 | v1.flags20 | v2.flags20) & 0x10 != 0 {
        return false;
    }
    let lhs = (v0.y - v1.y) * (v2.x - v1.x);
    let rhs = (v2.y - v1.y) * (v0.x - v1.x);
    (dword_823c88 != 0) != (lhs > rhs)
}

/// The acceptance condition at the top of the `sub_4F0A70` loop: accepted
/// when the orientation gate is false, (`flag7 & 0x20` is clear or
/// `dword_823C90 == 1`), and the AND of all three `flags20` bytes is zero.
/// The linked-list walk, flag writes and texture pointer copies are not
/// modelled → `partial`.
#[allow(clippy::too_many_arguments)]
pub fn sub_4f0a70_accept(
    face: &Sub4f0a70Face,
    v0: &Sub4f0a70Vertex,
    v1: &Sub4f0a70Vertex,
    v2: &Sub4f0a70Vertex,
    dword_823c88: i32,
    dword_823c90: i32,
) -> bool {
    let gated = sub_4f0a70_orientation(face, v0, v1, v2, dword_823c88);
    if gated {
        return false;
    }
    if face.flag7 & 0x20 != 0 && dword_823c90 != 1 {
        return false;
    }
    (v0.flags20 & v1.flags20 & v2.flags20) == 0
}

// ---------------------------------------------------------------------------
// 0x004F3640 — three consecutive property reads
// ---------------------------------------------------------------------------

/// `sub_4F3640`: calls `sub_5470C0` three times and stores the results in
/// `a1[31]`, `a1[32]`, `a1[33]`.  The callee's arguments are not recoverable
/// from the decompiled register losses (`v2`, `v3`), so the three values are
/// supplied by the caller; `partial`.
pub fn sub_4f3640(buf: &mut [f32; 34], values: [f32; 3]) -> [f32; 34] {
    buf[31] = values[0];
    buf[32] = values[1];
    buf[33] = values[2];
    *buf
}

// ---------------------------------------------------------------------------
// 0x004C3440 — profile slot table copy
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub4c3440State {
    pub at20: i32,
    pub at28: i32,
    pub at32: i32,
    pub at36: i32,
    pub at44: i32,
    pub at48: i32,
    pub at52: i32,
    pub at56: i32,
    pub at100: i32,
    pub at104: i32,
}

/// `sub_4C3440` selects `byte_7C4B30` for `a3 == 0` and `byte_7C4B84` for
/// `a3 == 1`, then copies dwords `[4,6,7,9,10,11,12]` of that table into the
/// offsets `[20,32,36,44,48,52,56]`, zeroes offset 100, stores the second
/// argument at 104 and writes the constant 1 at offset 28.  The remaining
/// `sub_4510F0` / `sub_4728B0` copies are not modelled → `partial`.
pub fn sub_4c3440(a3: u32, a2: i32, tables: [&[i32; 16]; 2]) -> Option<Sub4c3440State> {
    let t = match a3 {
        0 => tables[0],
        1 => tables[1],
        _ => return None,
    };
    Some(Sub4c3440State {
        at20: t[4],
        at28: 1,
        at32: t[6],
        at36: t[7],
        at44: t[9],
        at48: t[10],
        at52: t[11],
        at56: t[12],
        at100: 0,
        at104: a2,
    })
}

// ---------------------------------------------------------------------------
// 0x004FDBF0 — automated gear-step decision
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sub4fdb0Data {
    /// Signed dword at vehicle +376.
    pub value376: i32,
    /// `*(int *)(vehicle + 12)`.
    pub count12: i32,
    /// Float at vehicle +380.
    pub value380: f32,
    /// Floats starting at vehicle +152 (indexed by the current gear byte).
    pub ratios152: [f32; 16],
    /// Floats at `a1 + 1168 + 4*count12`.
    pub weights1168: [f32; 16],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub4fdb0State {
    pub gear: u8,
    pub gate1135: u8,
    pub accel1280: f32,
    pub scale1268: f32,
    /// Raw dword at +1360 (compared against the bit pattern of `0.9f`).
    pub raw1360: i32,
    /// The `dbl_59BBD0` constant used by the final threshold test.
    pub dbl_59bbd0: f64,
}

impl Default for Sub4fdb0State {
    fn default() -> Self {
        Self {
            gear: 0,
            gate1135: 0,
            accel1280: 0.0,
            scale1268: 0.0,
            raw1360: 0,
            dbl_59bbd0: 0.0,
        }
    }
}

/// Complete decision logic of `sub_4FDBF0`; constants recovered from the
/// decompilation:
/// - `1063675494` = `0x3F666666` (`0.9f`) for the raw `+1360` gate;
/// - `1036831949` = `0x3DCCCCCD` (`0.1f`), `1028443341` = `0x3D4CCCCD`
///   (`0.05f`) for the absolute accel comparisons;
/// - `value376/6` (`v16`), `value376/8` (`v13`), `value376/2` (the
///   decompiled sign-corrected shift) for the band thresholds;
/// - `count12 - 1 - v12` for the maximum gear,
/// - neighbouring gears `gear+1` (clamped), `gear-1` (floor 2), `gear-2`
///   (floor 3).
///
/// `gear < 2` returns 0, `gate1135 != 0` returns 2.
pub fn sub_4fdb0(state: &Sub4fdb0State, data: &Sub4fdb0Data) -> i32 {
    let v15 = 0i32;
    let v16 = data.value376 - data.value376 / 6;
    let v13 = data.value376 - data.value376 / 8;
    if state.gear < 2 {
        return 0;
    }
    if state.gate1135 != 0 {
        return 2;
    }
    let v17 = state.accel1280.abs();
    let weight = data
        .weights1168
        .get(data.count12.max(0) as usize)
        .copied()
        .unwrap_or(0.0);
    let v12 = (data.value376 as f64) * (weight as f64) > data.value380 as f64;
    let max_gear = data.count12 - 1 - i32::from(v12);
    let v14 = if state.gear as i32 >= max_gear {
        state.gear
    } else {
        state.gear + 1
    };
    let v23 = if state.gear <= 2 {
        state.gear
    } else {
        state.gear - 1
    };
    let v24 = if state.gear <= 3 {
        state.gear
    } else {
        state.gear - 2
    };
    let ratio = |i: u8| data.ratios152.get(i as usize).copied().unwrap_or(0.0);
    let v20 = (state.scale1268 * ratio(state.gear)) as i32;
    let v21 = (state.scale1268 * ratio(v23)) as i32;
    let v22 = (state.scale1268 * ratio(v24)) as i32;
    let v17_bits = v17.to_bits() as i32;
    if state.raw1360 <= 1063675494 {
        let v18 = data.value376 as f32;
        if (v20 as f64).abs() <= v18 as f64 {
            if data.value376 / 2 <= v21 || v23 != 2 {
                if v21 >= v16 {
                    return v15;
                }
                if v23 <= 2 {
                    return 0;
                }
                if v17_bits >= 1036831949 {
                    return 0;
                }
            }
            if state.gear != v23 {
                return v23 as i32;
            }
            return v15;
        }
    }
    if v20 > v13 {
        if (state.gear as i32) < max_gear {
            if state.gear != v14 {
                return v14 as i32;
            }
            return v15;
        }
    }
    if (data.value376 / 2 > v22 && v24 == 2 && v17_bits < 1028443341
        || v22 < v16 && v24 > 2 && v17_bits < 1028443341)
        && state.gear != v24
    {
        return v24 as i32;
    }
    if data.value376 / 2 <= v21 || v23 != 2 || (v17 as f64) >= state.dbl_59bbd0 {
        if v21 < v16 {
            if v23 <= 2 {
                return 0;
            }
            if v17_bits >= 1028443341 {
                return 0;
            }
        } else {
            return v15;
        }
    }
    if state.gear == v23 {
        0
    } else {
        v23 as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sub_480550_dialog_rect_uses_width_and_height_clamps() {
        let widths = [10, 20, 30];
        let l = sub_480550(3, |i| widths[i as usize], false, false, false, false);
        assert_eq!(l.rect, [180.0, 225.0, 300.0, 415.0]);
        assert_eq!(l.shade, 0);
        assert!(!l.reflow);

        // widest 40 -> width 40+51+30=121 -> low clamp 190;
        // height 30*20+30=630 -> clamp 479; x0 = 320 - 95 = 225.
        let l = sub_480550(20, |_| 40, false, false, false, true);
        assert_eq!(l.rect, [1.0, 225.0, 480.0, 415.0]);
        assert_eq!(l.shade, 255);
        assert!(l.reflow);

        // dense: +52/+51 -> 82, no low clamp; a2 adds 45, a3 uses 75.
        let l = sub_480550(1, |_| 0, true, true, true, false);
        assert_eq!(l.rect, [165.0, 279.0, 315.0, 361.0]);
    }

    #[test]
    fn sub_480700_visible_items_accumulate_spacing() {
        let l = sub_480700(&[true, true, true], |_| 20, false, false);
        assert_eq!(l.rect, [210.0, 184.0, 270.0, 469.0]);
        let l = sub_480700(
            &[true, false, true],
            |i| if i == 0 { 10 } else { 30 },
            true,
            true,
        );
        assert_eq!(l.rect, [210.0, 243.0, 270.0, 409.0]);
        assert_eq!(l.shade, 255);
        assert!(l.reflow);
    }

    #[test]
    fn sub_482b70_routes_enter_escape_and_cursor_keys() {
        let mut state = Sub482B70State {
            cursor: 0,
            top: 0,
            list_count: 3,
            item_count: 2,
        };
        let mut selected = [false; 3];
        assert_eq!(sub_482b70(&mut state, &mut selected, 13).0, 1);
        assert!(selected[0]);
        assert_eq!(sub_482b70(&mut state, &mut selected, 27).0, 3);
        assert_eq!(sub_482b70(&mut state, &mut selected, 32).0, 0);
        assert_eq!(sub_482b70(&mut state, &mut selected, 0x1234).0, 0);

        let (code, calls) = sub_482b70(&mut state, &mut selected, 0x4800);
        assert_eq!(code, 0);
        assert_eq!(state.cursor, 2);
        assert_eq!(calls.cursor_call, Some((2, 2)));

        let (_, calls) = sub_482b70(&mut state, &mut selected, 20480);
        assert_eq!(state.cursor, 0);
        assert_eq!(calls.cursor_call, Some((0, 2)));

        let (_, calls) = sub_482b70(&mut state, &mut selected, 19200);
        assert_eq!(state.top, 1);
        assert_eq!(calls.page_call, Some((1, 2)));

        let (_, calls) = sub_482b70(&mut state, &mut selected, 0x4d00);
        assert_eq!(state.top, 0);
        assert_eq!(calls.page_call, Some((0, 2)));

        let (_, calls) = sub_482b70(&mut state, &mut selected, 0x4b00);
        assert_eq!(state.top, 1);
        assert_eq!(calls.page_call, Some((1, 2)));
    }

    #[test]
    fn sub_48c020_fills_option_record_and_reports_ddf90_args() {
        let g = Sub48C020Globals {
            mode_is_one: true,
            dword_728b14: 7,
            dword_728b18: 9,
            dword_728b1c: 5,
            dword_728b20: 3,
            dword_728b24: 1,
            dword_728b28: 1,
            dword_728b2c: 0,
            dword_728b30: 1,
            dword_728b34: 2,
            dword_728b38: 4,
            dword_728cc8: 11,
            dword_728ccc: 22,
        };
        let mut states = [[0i32; 24]; 4];
        let (slot, call) = sub_48c020(0, &g, &mut states);
        assert_eq!(slot, 1);
        let s = states[1];
        assert_eq!((s[0], s[1]), (9, 7));
        assert_eq!((s[2], s[4], s[22]), (0, 1, 4));
        assert_eq!((s[3], s[5], s[20]), (0, 1, 2));
        assert_eq!((s[7], s[23]), (1, 3));
        assert_eq!(s[10], 1);
        assert_eq!(s[9], 0);
        assert_eq!((s[12], s[21]), (1, 1));
        assert_eq!(s[6], 1);
        assert_eq!(call, (0, 0, 1));

        // mode 1 uses slot a1+1; a1 != 0 picks dword_728ccc instead of cc8.
        let mut g2 = g;
        g2.dword_728cc8 = 0;
        g2.dword_728b2c = 1;
        let (slot, _) = sub_48c020(1, &g2, &mut states);
        assert_eq!(slot, 2);
        assert_eq!(states[2][10], 1);
        // mode 0: slot 0, cc8 == 0 and b2c != 0 -> v8[9] = 1.
        g2.mode_is_one = false;
        let (slot, _) = sub_48c020(0, &g2, &mut states);
        assert_eq!(slot, 0);
        assert_eq!(states[0][9], 1);
        assert_eq!(states[0][10], 0);

        // b1c/b20/b38 zero keep their flags cleared.
        let mut g3 = g;
        g3.dword_728b1c = 0;
        g3.dword_728b20 = 0;
        g3.dword_728b38 = 0;
        g3.dword_728b34 = 0;
        g3.dword_728b24 = 0;
        g3.dword_728b28 = 0;
        let mut st = [[0i32; 24]; 4];
        let (_, call) = sub_48c020(0, &g3, &mut st);
        assert_eq!((st[1][4], st[1][2], st[1][5], st[1][3]), (0, 0, 0, 0));
        assert_eq!((st[1][7], st[1][12], st[1][6]), (0, 0, 0));
        assert_eq!(call.2, 0);
    }

    #[test]
    fn sub_48c220_positions_and_toggles_forty_widgets() {
        let mut ids = [0usize; 40];
        let mut xs = [0i16; 40];
        let mut ys = [0i16; 40];
        let mut visible = [0i32; 40];
        for i in 0..40 {
            ids[i] = i;
            xs[i] = 100 + i as i16;
            ys[i] = 200 + i as i16;
            visible[i] = if i % 2 == 0 { 1 } else { 0 };
        }
        let mut widgets = vec![Sub48C220Widget::default(); 40];
        widgets[0].flags = 0x81;
        let mut saw_mode = None;
        sub_48c220(
            true,
            &ids,
            &xs,
            &ys,
            &visible,
            |id| Some(id),
            &mut widgets,
            |mode| saw_mode = Some(mode),
        );
        assert_eq!(saw_mode, Some(true));
        assert_eq!(
            widgets[0],
            Sub48C220Widget {
                x: 376,
                y: 338,
                flags: 0x01
            }
        );
        assert_eq!(
            widgets[1],
            Sub48C220Widget {
                x: 377,
                y: 339,
                flags: 0x80
            }
        );
        assert_eq!(widgets[39].x, 415);
        assert_eq!(widgets[39].y, 377);

        // missing lookup entries are left untouched.
        let saved = widgets[2];
        sub_48c220(
            false,
            &ids,
            &xs,
            &ys,
            &visible,
            |id| if id == 2 { None } else { Some(id) },
            &mut widgets,
            |_| {},
        );
        assert_eq!(widgets[2], saved);
    }

    #[test]
    fn sub_490570_grid_point_uses_high_words_and_commits_x() {
        let cell = Sub490570Cell {
            word9: 7 << 16,
            word10: 8 << 16,
            at38: 10 << 16,
            at42: 20 << 16,
        };
        let mut committed = None;
        let out = sub_490570(0, &cell, |x| committed = Some(x));
        assert_eq!(out, Some((16, 17)));
        assert_eq!(committed, Some(16));
        assert_eq!(sub_490570(100, &cell, |_| panic!("must not commit")), None);

        // 3*9 >> 2 = 6, and at38 >> 16 = 1 -> x = 7; 3*7>>2=5 +10 = 15.
        let cell = Sub490570Cell {
            word9: 7 << 16,
            word10: 9 << 16,
            at38: 1 << 16,
            at42: 6 << 16,
        };
        assert_eq!(sub_490570(1, &cell, |_| {}), Some((7, 10)));
    }

    #[test]
    fn sub_491060_moves_remembered_row_only_when_allowed() {
        let mut g = Sub491060Global {
            field24: (5 << 16) | 3,
            field26: 10,
            field28: 99,
        };
        assert!(sub_491060(&mut g, 5, 7, 10, true));
        assert_eq!((g.field26, g.field28), (4, 10));

        let mut g = Sub491060Global {
            field24: (5 << 16) | 3,
            field26: 10,
            field28: 99,
        };
        assert!(sub_491060(&mut g, 5, 7, 10, false));
        assert_eq!((g.field26, g.field28), (4, 99));

        let mut g = Sub491060Global {
            field24: (5 << 16) | 3,
            field26: 10,
            field28: 99,
        };
        assert!(!sub_491060(&mut g, 5, 12, 10, true));
        assert_eq!((g.field26, g.field28), (10, 99));
        assert!(!sub_491060(&mut g, 5, 4, 10, true));
    }

    #[test]
    fn sub_4943e0_rect_uses_mode_and_scroll_offsets() {
        let mut s = Sub4943E0State {
            mode: 1,
            x: 50,
            y: 60,
            w: 300,
            h: 200,
            field100: 400,
            field102: 300,
            field104: 1,
            field114: 30,
            field116: 40,
            ..Default::default()
        };
        let o = sub_4943e0(&mut s).unwrap();
        assert_eq!((s.field112, s.field110), (420, 20));
        assert_eq!(o.rect, [20, 420, 30, 40]);
        assert_eq!((o.dx, o.dy), (50, 60));
        assert!(o.activates_child);

        let mut s = Sub4943E0State {
            mode: 0,
            x: 50,
            y: 60,
            field104: 0,
            ..Default::default()
        };
        assert_eq!(sub_4943e0(&mut s).unwrap().rect, [0, 0, 640, 480]);

        let mut s = Sub4943E0State {
            mode: 2,
            x: 50,
            y: 60,
            field100: 400,
            field102: 300,
            field104: 0,
            ..Default::default()
        };
        assert_eq!(sub_4943e0(&mut s).unwrap().rect, [60, 50, 400, 300]);

        // mode 3 with field104 != 0 takes the else branch: 100 - 20 + 207.
        let mut s = Sub4943E0State {
            flags8: 0,
            mode: 3,
            x: 100,
            y: 7,
            field104: 1,
            field106: 20,
            field110: 0,
            field112: 0,
            field114: 33,
            field116: 44,
            ..Default::default()
        };
        let o = sub_4943e0(&mut s).unwrap();
        assert_eq!(s.field112, 287);
        assert_eq!(o.rect, [0, 287, 33, 44]);

        let mut s = Sub4943E0State {
            flags8: 1,
            mode: 1,
            ..Default::default()
        };
        assert_eq!(sub_4943e0(&mut s), None);
    }

    #[test]
    fn sub_49fd00_shifts_every_byte_by_nine_with_callback() {
        let strings = [
            b"ABC".to_vec(),
            b"ABC".to_vec(),
            b"ABC".to_vec(),
            b"ABC".to_vec(),
            b"ABC".to_vec(),
            b"ABC".to_vec(),
            b"ABC".to_vec(),
            b"ABC".to_vec(),
            b"ABC".to_vec(),
            b"ABC".to_vec(),
            b"ABC".to_vec(),
            b"ABC".to_vec(),
            b"ABC".to_vec(),
            b"ABC".to_vec(),
            b"ABC".to_vec(),
            b"ABC".to_vec(),
            b"ABC".to_vec(),
            b"ABC".to_vec(),
            b"ABC".to_vec(),
            b"ABC".to_vec(),
            b"ABC".to_vec(),
            b"AB\0CD".to_vec(),
        ];
        let mut calls = 0;
        let (out, last) = sub_49fd00(&strings, || calls += 1);
        assert_eq!(calls, 23);
        assert_eq!(last, 21);
        assert_eq!(out[0], b"89:".to_vec());
        assert_eq!(out[21], b"89".to_vec());
    }

    #[test]
    fn sub_4a0b10_and_4a0c30_menu_flows() {
        let o = sub_4a0b10(3, 0, false, true, true, true, true, 9);
        assert_eq!((o.code, o.out), (2, 1));
        assert_eq!(o.menu, None);
        let o = sub_4a0b10(2, 0, false, true, true, true, true, 9);
        assert_eq!((o.code, o.out), (0, 0));
        let o = sub_4a0b10(1, 1, false, true, false, true, true, 9);
        assert_eq!((o.code, o.out), (2, 1));
        let o = sub_4a0b10(1, 2, true, true, false, true, true, 9);
        assert_eq!((o.code, o.out), (0, 0));
        let o = sub_4a0b10(1, 0, false, true, false, true, true, 9);
        assert_eq!((o.code, o.menu), (2, Some(768)));
        assert!(!o.copies_screen_name);
        let o = sub_4a0b10(1, 0, false, true, false, false, true, 9);
        assert_eq!(o.menu, Some(0));
        let o = sub_4a0b10(1, 0, false, true, true, true, false, 9);
        assert_eq!(o.code, 2);
        assert!(o.copies_screen_name);
        let o = sub_4a0b10(1, 0, false, true, true, true, true, 9);
        assert_eq!(o.code, 9);
        assert!(o.calls_enter_result);

        let o = sub_4a0c30(1, 0, false, true, false, true, 7);
        assert_eq!(o.menu, Some(769));
        let o = sub_4a0c30(1, 0, false, true, true, true, 7);
        assert_eq!(o.code, 7);
    }

    #[test]
    fn sub_4a11d0_classifies_names() {
        let o = sub_4a11d0(3, 0, Sub4a11d0Name::Other);
        assert_eq!((o.code, o.out, o.option), (2, 1, None));
        let o = sub_4a11d0(2, 0, Sub4a11d0Name::Other);
        assert_eq!((o.code, o.out), (2, 0));
        let o = sub_4a11d0(1, 1, Sub4a11d0Name::Setup);
        assert_eq!((o.code, o.out, o.option), (2, 1, None));
        let o = sub_4a11d0(1, 0, Sub4a11d0Name::Setup);
        assert_eq!((o.code, o.out, o.option), (10, 1, Some(1)));
        let o = sub_4a11d0(1, 0, Sub4a11d0Name::Rnetlog);
        assert_eq!((o.code, o.option), (10, Some(3)));
        let o = sub_4a11d0(1, 0, Sub4a11d0Name::Other);
        assert_eq!((o.code, o.option), (10, Some(2)));
    }

    #[test]
    fn sub_4a2010_detects_selector_changes_and_visibility() {
        let mut s = Sub4a2010State::default();
        let o = sub_4a2010(&mut s, 5, false, false, true);
        assert!(!o.called_4a19b0);
        assert_eq!((o.interior_flags, o.slides_flags), (1, 1));

        let mut s = Sub4a2010State {
            dword_72b834: 3,
            dword_72b830: 2,
            ..Default::default()
        };
        let o = sub_4a2010(&mut s, 5, true, true, true);
        assert_eq!((s.dword_72b83c, s.dword_72b82c), (3, 2));
        assert_eq!(s.dword_72b838, 0);
        assert!(o.called_4a19b0);
        assert_eq!((o.interior_flags, o.slides_flags), (0, 0));

        // Same selectors next time: no reset call, menu_off=false keeps bit.
        let o = sub_4a2010(&mut s, 5, true, false, false);
        assert!(!o.called_4a19b0);
        assert_eq!((o.interior_flags, o.slides_flags), (1, 1));

        // dword_72b838 == 1 forces the reset even when both selectors match.
        let mut s = Sub4a2010State {
            dword_72b834: 1,
            dword_72b83c: 1,
            dword_72b830: 1,
            dword_72b82c: 1,
            dword_72b838: 1,
        };
        let o = sub_4a2010(&mut s, 0, false, false, false);
        assert!(o.called_4a19b0);
        assert_eq!(s.dword_72b838, 0);
    }

    #[test]
    fn sub_4a2910_covers_every_rank_mode() {
        assert!(!sub_4a2910(true, false, 0, 0));
        assert!(!sub_4a2910(false, true, 0, 0));
        assert!(sub_4a2910(false, false, 0, 9));
        assert!(sub_4a2910(false, false, 1, 9));
        assert!(sub_4a2910(false, false, 2, 0));
        assert!(!sub_4a2910(false, false, 2, 1));
        assert!(sub_4a2910(false, false, 3, 1));
        assert!(!sub_4a2910(false, false, 3, 2));
        assert!(sub_4a2910(false, false, 4, 2));
        assert!(!sub_4a2910(false, false, 4, 0));
        assert!(sub_4a2910(false, false, 5, 3));
        assert!(!sub_4a2910(false, false, 5, 4));
        assert!(!sub_4a2910(false, false, 6, 0));
        assert!(!sub_4a2910(false, false, -1, 0));
    }

    struct TestSortTables {
        a: [i16; 4],
        b: [i16; 4],
    }

    impl Sub4a5220Tables for TestSortTables {
        fn metric_34(&self, i: usize) -> i16 {
            self.a[i]
        }
        fn metric_66(&self, i: usize) -> i16 {
            self.b[i]
        }
    }

    fn entry(f560: i32) -> Sub4a5220Entry {
        Sub4a5220Entry {
            f560,
            ..Default::default()
        }
    }

    #[test]
    fn sub_4a5220_comparator_covers_all_modes() {
        let tables = TestSortTables {
            a: [5, 7, 0, 0],
            b: [7, 5, 0, 0],
        };
        let mut a = entry(1);
        let mut b = entry(2);
        assert_eq!(sub_4a5220(&a, &b, 1, "", &tables, false), -1);
        assert_eq!(sub_4a5220(&a, &b, 1, "", &tables, true), 1);
        assert_eq!(sub_4a5220(&a, &b, 0, "", &tables, false), -1);
        assert_eq!(sub_4a5220(&entry(5), &entry(5), 1, "", &tables, false), 0);

        a.f668 = 1.0;
        b.f668 = 2.0;
        assert_eq!(sub_4a5220(&a, &b, 2, "", &tables, false), -1);
        a.f668 = 2.0;
        b.f560 = 1;
        assert_eq!(sub_4a5220(&a, &b, 2, "", &tables, false), 0);

        let mut a = entry(1);
        let mut b = entry(1);
        a.track_index = 0;
        b.track_index = 1;
        assert_eq!(sub_4a5220(&a, &b, 3, "", &tables, false), -1);
        // equal metric: flag 0x04 tie break (a set, b clear -> +1).
        b.track_index = 0;
        a.flag504 = 4;
        assert_eq!(sub_4a5220(&a, &b, 3, "", &tables, false), 1);
        a.flag504 = 0;
        b.flag504 = 4;
        assert_eq!(sub_4a5220(&a, &b, 3, "", &tables, false), -1);
        a.flag504 = 4;
        assert_eq!(sub_4a5220(&a, &b, 3, "", &tables, false), 0);

        a.track_index = 0;
        b.track_index = 1;
        a.flag504 = 0;
        assert_eq!(sub_4a5220(&a, &b, 4, "", &tables, false), 1);

        a.f692 = 1;
        b.f692 = 2;
        assert_eq!(sub_4a5220(&a, &b, 5, "", &tables, false), -1);
        a.f688 = 9;
        b.f688 = 8;
        assert_eq!(sub_4a5220(&a, &b, 6, "", &tables, false), 1);

        // mode 7: absent +700 loses; both present compares +700 ascending.
        let mut a = entry(1);
        let mut b = entry(1);
        a.f700 = 0;
        b.f700 = 5;
        assert_eq!(sub_4a5220(&a, &b, 7, "", &tables, false), 1);
        a.f700 = 5;
        assert_eq!(sub_4a5220(&a, &b, 7, "", &tables, false), 0);
        b.f700 = 3;
        assert_eq!(sub_4a5220(&a, &b, 7, "", &tables, false), 1);
        a.f700 = 0;
        b.f700 = 0;
        a.f692 = 2;
        b.f692 = 3;
        assert_eq!(sub_4a5220(&a, &b, 7, "", &tables, false), 1);
        a.f692 = 3;
        b.f692 = 2;
        assert_eq!(sub_4a5220(&a, &b, 7, "", &tables, false), -1);

        let a = entry(1);
        let mut b = entry(1);
        b.name = "alpha".to_string();
        assert_eq!(sub_4a5220(&a, &b, 8, "Zeta", &tables, false), 25);
        assert_eq!(sub_4a5220(&a, &b, 8, "Zeta", &tables, true), -25);
        assert_eq!(sub_4a5220(&a, &b, 8, "ALPHA", &tables, false), 0);
        b.f560 = 2;
        assert_eq!(sub_4a5220(&a, &b, 8, "ALPHA", &tables, false), -1);
    }

    #[test]
    fn sub_4a62c0_extracts_low_twelve_and_mid_bits() {
        let records = [Sub4a62c0Record {
            flags: 0xABCD1234,
            at2: 8 << 16,
            word1: 6 << 16,
        }];
        let mut id = 0u16;
        let mut out = Vec::new();
        let active = sub_4a62c0(
            0,
            0,
            &records,
            &mut || {
                id += 1;
                0x55
            },
            &mut out,
        );
        assert!(active);
        assert_eq!(
            out[0],
            Sub4a62c0Item {
                word430: 0x55,
                word438: 0x234,
                word440: 0x0BCD,
                word448: 0x238,
                word450: 0x0BD0,
            }
        );
        // The lookup closure is only called in the active branch.
        let mut called = false;
        assert!(!sub_4a62c0(
            0,
            1,
            &records,
            &mut || {
                called = true;
                0
            },
            &mut out
        ));
        assert!(!called);
        assert!(sub_4a62c0(1, 1, &records, &mut || 0, &mut out));
        assert!(!sub_4a62c0(9, 1, &records, &mut || 0, &mut out));
    }

    #[test]
    fn sub_4a7860_key_steps_clamp_and_accept() {
        let mut s = Sub4a7860State {
            has_value: true,
            editing: false,
            field104: 2,
            field108: 5,
            ..Default::default()
        };
        assert_eq!(
            sub_4a7860(&mut s, 13, false, false),
            (2, Sub4a7860Action::Confirm)
        );
        assert_eq!(
            sub_4a7860(&mut s, 19712, false, false),
            (2, Sub4a7860Action::Confirm)
        );
        assert_eq!(
            sub_4a7860(&mut s, 32, false, false),
            (0, Sub4a7860Action::None)
        );

        s.editing = true;
        assert_eq!(
            sub_4a7860(&mut s, 0x4800, false, false),
            (2, Sub4a7860Action::Step(1))
        );
        assert_eq!(
            sub_4a7860(&mut s, 0x4800, false, false),
            (2, Sub4a7860Action::Step(0))
        );
        assert_eq!(
            sub_4a7860(&mut s, 0x4800, false, false),
            (2, Sub4a7860Action::Step(0))
        );
        assert_eq!(
            sub_4a7860(&mut s, 20480, false, false),
            (2, Sub4a7860Action::Step(1))
        );
        s.field104 = 4;
        assert_eq!(
            sub_4a7860(&mut s, 20480, false, false),
            (2, Sub4a7860Action::Step(4))
        );
        assert_eq!(
            sub_4a7860(&mut s, 32, false, false),
            (0, Sub4a7860Action::None)
        );
        assert_eq!(
            sub_4a7860(&mut s, 0x4b00, true, true),
            (2, Sub4a7860Action::Accept { matched: true })
        );
        assert_eq!(
            sub_4a7860(&mut s, 13, false, false),
            (2, Sub4a7860Action::Cancel)
        );
        assert_eq!(
            sub_4a7860(&mut s, 27, false, false),
            (2, Sub4a7860Action::Cancel)
        );
        let mut no = Sub4a7860State::default();
        assert_eq!(
            sub_4a7860(&mut no, 13, false, false),
            (0, Sub4a7860Action::None)
        );
    }

    #[test]
    fn sub_4a8480_composes_suffix_text_and_colors() {
        let mut s = Sub4a8480State {
            x: 10,
            y: 20,
            label_present: true,
            label_width: 30,
            has_value: true,
            value: 42,
            suffix_kind: 1,
            suffix1: Some("km".to_string()),
            ..Default::default()
        };
        let l = sub_4a8480(&s, true);
        assert_eq!(l.color, 0xFF34_F9D5);
        assert_eq!(l.label_x, 10);
        assert_eq!(l.line_y, 20);
        assert_eq!(l.value_x, 40);
        assert_eq!(l.text.as_deref(), Some("42 km"));
        assert!(!l.editable);
        assert_eq!(sub_4a8480(&s, false).color, 0xFFFF_E440);

        s.suffix_kind = 2;
        s.suffix2 = Some("mph".to_string());
        assert_eq!(sub_4a8480(&s, true).text.as_deref(), Some("42 mph"));
        s.suffix_kind = 1;
        s.suffix1 = None;
        assert_eq!(sub_4a8480(&s, true).text.as_deref(), Some("42"));
        s.editing = true;
        let l = sub_4a8480(&s, true);
        assert!(l.editable);
        assert_eq!(l.text, None);
    }

    #[test]
    fn sub_4a8690_enter_parse_clamp_and_escape() {
        let mut s = Sub4a8690State {
            has_value: true,
            value: 7,
            clamp_enabled: false,
            min: 0,
            max: 100,
            ..Default::default()
        };
        let o = sub_4a8690(&mut s, 13);
        assert_eq!(o.code, 2);
        assert!(s.editing);
        assert_eq!(s.text, "7");
        assert_eq!(s.flags & 0x20, 0x20);

        s.text = "123".to_string();
        let o = sub_4a8690(&mut s, 13);
        assert_eq!(o.code, 2);
        assert_eq!(o.accepted_value, Some(123));
        assert_eq!(s.value, 123);
        assert!(o.value_changed);
        assert!(!s.editing);
        assert_eq!(s.flags & 0x20, 0);

        s.editing = true;
        s.text = "101".to_string();
        s.clamp_enabled = true;
        let o = sub_4a8690(&mut s, 13);
        assert!(o.rejected_range);
        assert_eq!(o.accepted_value, None);
        assert_eq!(s.value, 123);

        s.editing = true;
        s.text = "abc".to_string();
        let o = sub_4a8690(&mut s, 13);
        assert!(!o.rejected_range);
        assert_eq!(o.accepted_value, None);
        assert_eq!(s.value, 123);

        s.editing = true;
        s.clamp_enabled = false;
        s.text = "   -45xyz".to_string();
        assert_eq!(sub_4a8690(&mut s, 13).accepted_value, Some(-45));

        s.editing = true;
        s.flags |= 0x20;
        s.cursor = 3;
        let o = sub_4a8690(&mut s, 27);
        assert_eq!(o.code, 2);
        assert!(!s.editing);
        assert_eq!(s.cursor, 0);
        assert_eq!(s.flags & 0x20, 0);

        s.editing = true;
        let o = sub_4a8690(&mut s, b'5' as u16);
        assert_eq!(o.code, 2);
        assert!(o.inserted);
        assert!(s.editing);

        let mut empty = Sub4a8690State::default();
        assert_eq!(sub_4a8690(&mut empty, 13).code, 0);
    }

    #[test]
    fn sub_4a88a0_and_sub_4a8d50_layout_widths() {
        let s = Sub4a88a0State {
            x: 10,
            y: 20,
            label_present: true,
            label_width: 30,
            has_value: true,
            value: 123,
            ..Default::default()
        };
        let l = sub_4a88a0(&s, |b| b.len() as i32);
        assert_eq!((l.x, l.y, l.width, l.height), (10, 20, 20, 33));
        assert_eq!(l.value_x, 40);
        assert_eq!(l.text.as_deref(), Some("123"));
        let mut s2 = s;
        s2.editing = true;
        s2.edit_first_byte = b'9';
        let l = sub_4a88a0(&s2, |b| b.len() as i32);
        assert_eq!((l.height, l.text.as_deref()), (31, Some("9")));

        let l = sub_4a8d50(1, 2, true, 10, true, 20);
        assert_eq!((l.x, l.y, l.width, l.height), (1, 2, 29, 30));
        let l = sub_4a8d50(1, 2, false, 10, false, 20);
        assert_eq!(l.height, 0);
        let l = sub_4a8d50(1, 2, true, 10, false, 20);
        assert_eq!(l.height, 10);
    }

    #[test]
    fn sub_4a92f0_and_sub_4a89e0_field_offsets() {
        let s = Sub4a92f0State {
            x: 10,
            y: 20,
            shifted: true,
            has_font: true,
            font_width: 30,
            has_value: true,
            value: 7,
            editing: false,
            edit_first_byte: b'4',
        };
        let l = sub_4a92f0(&s, |b| b.len() as i32);
        assert_eq!((l.x, l.y, l.width, l.height), (50, 20, 20, 31));
        assert_eq!(l.text.as_deref(), Some("7"));
        let mut s2 = s;
        s2.shifted = false;
        let l = sub_4a92f0(&s2, |b| b.len() as i32);
        assert_eq!((l.x, l.height), (10, 31));
        s2.editing = true;
        assert_eq!(
            sub_4a92f0(&s2, |b| b.len() as i32).text.as_deref(),
            Some("4")
        );

        let mut st = Sub4a89e0State {
            x: 10,
            y: 20,
            editing: true,
            period: 0,
            period_counter: 14,
        };
        let l = sub_4a89e0(&mut st, true, 30, true, 15);
        assert_eq!(l.value_x, 50);
        assert_eq!(l.updated_period, Some(15));
        assert_eq!(l.suffix_x, Some(65));
        st.period_counter = 15;
        let l = sub_4a89e0(&mut st, true, 30, true, 15);
        assert_eq!(l.updated_period, Some(16));
        assert_eq!(l.suffix_x, None);
        st.period_counter = 29;
        assert_eq!(
            sub_4a89e0(&mut st, true, 30, true, 15).updated_period,
            Some(0)
        );
        st.editing = false;
        let l = sub_4a89e0(&mut st, true, 30, true, 15);
        assert_eq!((l.updated_period, l.suffix_x), (None, None));
    }

    #[test]
    fn sub_4a9890_and_sub_4a9e90_format_six_decimals() {
        let s = Sub4a9890State {
            x: 4,
            y: 5,
            label_present: true,
            label_width: 4,
            has_value: true,
            value: 2.9,
            ..Default::default()
        };
        let l = sub_4a9890(&s, |b| b.len() as i32);
        assert_eq!(l.width, 20);
        assert_eq!(l.height, 12);
        assert_eq!(l.text.as_deref(), Some("2.000000"));
        let l = sub_4a9e90(&s, |b| b.len() as i32);
        assert_eq!(l.text.as_deref(), Some("2.900000"));
        let mut e = s;
        e.editing = true;
        e.edit_text = "12.5".to_string();
        let l = sub_4a9890(&e, |b| b.len() as i32);
        assert_eq!(l.height, 8);
        assert_eq!(l.text.as_deref(), Some("12.5"));
    }

    #[test]
    fn sub_4aa380_distance_brightness_ramp() {
        // far >= 460, near <= 130 leaves the a1 ramp untouched.
        assert_eq!(sub_4aa380(430, false, false, 500, 100), 255);
        assert_eq!(sub_4aa380(470, false, false, 500, 100), 1);
        assert_eq!(sub_4aa380(471, false, false, 500, 100), 1);
        assert_eq!(sub_4aa380(90, false, false, 500, 100), 1);
        assert_eq!(sub_4aa380(129, false, false, 500, 100), 250);
        assert_eq!(sub_4aa380(130, false, false, 500, 100), 255);
        assert_eq!(sub_4aa380(100, false, false, 500, 100), 65);
        assert_eq!(sub_4aa380(100, true, false, 500, 100), 1);
        assert_eq!(sub_4aa380(100, false, true, 500, 100), 255);

        // far in [130, 460): (far-130)*v7/330.
        assert_eq!(sub_4aa380(430, false, false, 130, 0), 1);
        assert_eq!(sub_4aa380(430, false, false, 460, 0), 255);
        assert_eq!(sub_4aa380(430, false, false, 200, 0), 54);
        // far >= 460 and near > 130: (470-near)*v7/340.
        assert_eq!(sub_4aa380(430, false, false, 460, 400), 52);
        assert_eq!(sub_4aa380(430, false, false, 460, 470), 1);
        assert_eq!(sub_4aa380(430, false, false, 460, 471), 1);
        assert_eq!(sub_4aa380(430, false, false, 460, 200), 202);
    }

    #[test]
    fn sub_4aee90_dropdown_extent() {
        let s = Sub4aee90State {
            x: 100,
            y: 200,
            row_count: 3,
            flags11: 0,
        };
        let l = sub_4aee90(Sub4aee90Kind::Tracks, &s, true, true, &[50, 70, 30], 12).unwrap();
        assert_eq!(l.width, 110);
        assert_eq!(l.height, 62);
        assert_eq!(l.rect, [62, 110, -10, 216]);
        let mut s2 = s;
        s2.flags11 = 8;
        let l = sub_4aee90(Sub4aee90Kind::Other, &s2, true, true, &[10, 20], 12).unwrap();
        assert_eq!(l.width, 40 + 12 + 10 + 15 + 5);
        let l = sub_4aee90(Sub4aee90Kind::RecTrk, &s, true, true, &[], 0).unwrap();
        assert_eq!(l.width, 80);
        assert_eq!(
            sub_4aee90(Sub4aee90Kind::Tracks, &s, false, true, &[50], 0),
            None
        );
        assert_eq!(
            sub_4aee90(Sub4aee90Kind::Tracks, &s, true, false, &[50], 0),
            None
        );
    }

    #[test]
    fn sub_4af000_and_sub_4af240_label_offsets() {
        let o = sub_4af000(10, 20, true, false, true);
        assert_eq!(
            (o.text_x, o.text_y, o.color, o.rgb_override),
            (10, 20, -7104, -176)
        );
        assert!(o.has_frame);
        let o = sub_4af000(10, 20, false, true, false);
        assert_eq!(
            (o.text_x, o.text_y, o.color, o.rgb_override),
            (32, 20, -1, -1)
        );
        let o = sub_4af240(10, 20, false);
        assert_eq!((o.x, o.y, o.color, o.style), (110, 22, -13305387, 5));
        assert_eq!(o.pen, [-1610612640, -1610612656, -805306336, -805306352]);
        assert_eq!(sub_4af240(10, 20, true).color, -1);
    }

    #[test]
    fn sub_4bf420_clamps_rows_and_sums_heights() {
        let l = sub_4bf420(12, 2, 3, 2, |i| i as i16, 100, 50, 7);
        assert_eq!(l.row_count, 10);
        assert_eq!(l.word120, 45);
        assert_eq!(l.word44, 6);
        assert_eq!(l.word42, 25);
        assert_eq!(l.word40, 100);
        assert_eq!(l.word38, 50);
        assert_eq!(l.word202, 50);
        assert_eq!(l.word204, 109);
        assert_eq!(l.word212, 109);
        assert_eq!(l.word210, 45);
        assert_eq!(
            (l.word206, l.word208, l.word214, l.word216),
            (16, 16, 16, 16)
        );

        let l = sub_4bf420(0, 0, 0, 0, |_| 4, 0, 0, 0);
        assert_eq!((l.row_count, l.word120, l.word44), (1, 4, 0));
        let l = sub_4bf420(-5, 0, 0, 0, |_| 4, 0, 0, 0);
        assert_eq!((l.row_count, l.word120), (1, 4));
    }

    #[test]
    fn sub_4c0290_selection_and_table_fallback() {
        let table = [111, 222];
        let mut entries = vec![0u32; 38];
        entries[5] = 0x5000_0001;
        assert_eq!(sub_4c0290(5, 0, &entries, 1, &table), (1, 222));
        assert_eq!(sub_4c0290(5, 2, &entries, 0, &table), (0, 111));
        assert_eq!(sub_4c0290(5, 1, &entries, 0, &table), (0, 111));
        entries[20] = 0x5000_0001;
        assert_eq!(sub_4c0290(5, 1, &entries, 0, &table), (1, 222));
        entries[20] = 0x5000_0002;
        assert_eq!(sub_4c0290(5, 1, &entries, 0, &table), (0, 111));
        assert_eq!(sub_4c0290(-1, 0, &entries, 1, &table), (-1, 0));
        assert_eq!(sub_4c0290(5, 7, &entries, 1, &table), (-1, 0));
        entries[5] = 0;
        assert_eq!(sub_4c0290(5, 0, &entries, 1, &table), (-1, 0));
    }

    #[test]
    fn sub_4c0700_stage_timers_and_prompt_thresholds() {
        let mut s = Sub4c0700State {
            cache: 100,
            byte_1107: 3,
            value_1084: 1065353216,
            timer_1248: 9000,
        };
        let o = sub_4c0700(&mut s, false);
        assert_eq!(o.action, Sub4c0700Action::None);
        assert_eq!(o.state.cache, 100);
        let o = sub_4c0700(&mut s, true);
        assert_eq!(o.action, Sub4c0700Action::None);
        assert_eq!(o.state.cache, 3);

        let mut s = Sub4c0700State {
            cache: 1,
            byte_1107: 2,
            value_1084: 1036831949,
            timer_1248: 1000,
        };
        let o = sub_4c0700(&mut s, true);
        assert_eq!(o.action, Sub4c0700Action::Timer(4200));
        assert!(!o.v5_is_181);
        assert_eq!(s.cache, 2);

        s.timer_1248 = 2500;
        assert_eq!(
            sub_4c0700(&mut s, true).action,
            Sub4c0700Action::Timer(5200)
        );
        s.timer_1248 = 3500;
        assert_eq!(
            sub_4c0700(&mut s, true).action,
            Sub4c0700Action::Timer(6200)
        );
        s.timer_1248 = 4000;
        assert_eq!(
            sub_4c0700(&mut s, true).action,
            Sub4c0700Action::Timer(7200)
        );
        s.timer_1248 = 3999;
        assert_eq!(
            sub_4c0700(&mut s, true).action,
            Sub4c0700Action::Timer(6200)
        );
        // byte 2 < old cache 5 sets the 181 temporary.
        s.cache = 5;
        assert!(sub_4c0700(&mut s, true).v5_is_181);

        let mut s = Sub4c0700State {
            cache: 1,
            byte_1107: 0,
            value_1084: 1065353217,
            timer_1248: 0,
        };
        let o = sub_4c0700(&mut s, true);
        assert_eq!(o.action, Sub4c0700Action::ScalePrompt(5000));
        assert!(o.penalty_40000);
        s.byte_1107 = 1;
        assert_eq!(sub_4c0700(&mut s, true).action, Sub4c0700Action::None);
        s.byte_1107 = 0;
        s.value_1084 = 1065353216;
        assert_eq!(sub_4c0700(&mut s, true).action, Sub4c0700Action::None);
    }

    #[test]
    fn sub_4dace0_clip_flags_and_z_short_circuit() {
        let bounds = Sub4dace0Bounds {
            min_x: 10,
            max_x: 100,
            min_y: 20,
            max_y: 200,
            max_z: 300,
            z_gate_negative: false,
        };
        assert_eq!(sub_4dace0(50, 50, 100, 50, 50, 100, &bounds), (0, 0));
        assert_eq!(sub_4dace0(5, 10, 100, 0, 0, 0, &bounds), (9, 9));
        assert_eq!(sub_4dace0(200, 500, 100, 200, 500, 100, &bounds), (6, 6));
        assert_eq!(sub_4dace0(50, 50, 300, 50, 50, -1, &bounds), (16, 16));
        assert_eq!(sub_4dace0(50, 50, -1, 50, 50, 300, &bounds), (16, 16));
        assert_eq!(sub_4dace0(-1, -1, 0, -1, 0, 0, &bounds), (9, 9));
        let mut b2 = bounds;
        b2.z_gate_negative = true;
        assert_eq!(sub_4dace0(50, 50, 100, 50, 50, 100, &b2), (16, 0));
    }

    #[test]
    fn sub_4e1890_format_and_sub_4e1a40_parse_roundtrip() {
        let rec = Sub4e1890Record {
            packed: 0x0403_0201,
            offset4: 5,
            at6: 6,
            at7: 7,
            value: 1.25,
            at12: 90 << 6,
            at16: 80 << 6,
            at20: 70,
        };
        let records = [rec; 32];
        let lines = sub_4e1890_format(&records);
        assert_eq!(lines.len(), 32);
        assert_eq!(lines[0].0, "glow0");
        assert_eq!(lines[31].0, "glow31");
        assert_eq!(lines[0].1, "[4,3,2,1], 5, 6, 7, 1.25, (90, 80), T70");
        let mut parsed = Sub4e1890Record::default();
        assert!(sub_4e1a40_parse_line(&lines[0].1, &mut parsed));
        assert_eq!(parsed, rec);
        assert!(!sub_4e1a40_parse_line("garbage", &mut parsed));
        assert_eq!(parsed, rec);
    }

    #[test]
    fn sub_4e59a0_defaults_and_even_slot_division() {
        let mut bytes = vec![0u8, 0, 0, 0];
        assert_eq!(sub_4e59a0(0, 4, 100, 0, &mut bytes), (10, 4, 100, 168));
        assert_eq!(bytes, vec![25u8; 4]);
        let mut bytes = vec![1u8, 0, 2, 3];
        assert_eq!(sub_4e59a0(0, 4, 100, 0, &mut bytes), (10, 4, 100, 168));
        assert_eq!(bytes, vec![25u8; 4]);
        let mut bytes = vec![1u8, 2, 3, 4];
        assert_eq!(sub_4e59a0(7, 4, 100, 0, &mut bytes), (7, 4, 100, 120));
        assert_eq!(bytes, vec![1u8, 2, 3, 4]);
        let mut bytes = vec![0u8];
        assert_eq!(sub_4e59a0(0, 0, 0, 0, &mut bytes), (10, 1, 280, 168));
        assert_eq!(bytes, vec![24u8]);
        let mut bytes = vec![0u8, 0, 0];
        assert_eq!(sub_4e59a0(7, 3, 10, 0, &mut bytes), (7, 3, 10, 120));
        assert_eq!(bytes, vec![3u8; 3]);
    }

    #[test]
    fn sub_4e9a50_basis_transform_result() {
        let mut a1 = [0.0f32; 9];
        a1[1] = 2.0;
        a1[7] = 3.0;
        let a2 = [1.0f32, 2.0, 3.0];
        let a3 = [4.0f32, 6.0, 3.0];
        let mut got_delta = None;
        let out = sub_4e9a50(&a1, &a2, &a3, |d| {
            got_delta = Some(d);
            let mut b = [0.0f32; 9];
            b[0] = 1.0;
            b[4] = 1.0;
            b[8] = 1.0;
            b
        });
        assert_eq!(got_delta, Some([3.0, 4.0, 0.0]));
        assert_eq!(out, 8.0);
        let out = sub_4e9a50(&a1, &a2, &a3, |_| {
            let mut b = [0.0f32; 9];
            b[0] = 2.0;
            b[6] = 3.0;
            b
        });
        // Here b0=2, b6=3 and d2=0, so v9 = 3*2 = 6 -> 6*2 + 2 = 14.
        assert_eq!(out, 14.0);
    }

    #[test]
    fn sub_4e5630_list_order_and_count() {
        let vals = [5, 6, 7, 8];
        assert_eq!(sub_4e5630_count(&vals, |_, i| i < 2), 2);
        assert_eq!(sub_4e5630_count(&vals, |_, _| true), 4);
        assert_eq!(sub_4e5630_count(&[], |_, _| true), 0);
        let gt = |item: i32, node: i32| {
            if item > node {
                1
            } else if item < node {
                -1
            } else {
                0
            }
        };
        assert_eq!(sub_4e5630_order(&[1, 2, 3], 2, gt), vec![3, 2, 1]);
        assert_eq!(sub_4e5630_order(&[1, 2, 3], 3, gt), vec![1, 2, 3]);
        assert_eq!(sub_4e5630_order(&[3, 1, 2], 0, gt), vec![3, 1, 2]);
        assert_eq!(sub_4e5630_order(&[], 2, gt), Vec::<i32>::new());
    }

    #[test]
    fn sub_4edc50_word_conversion_bits() {
        assert_eq!(sub_4edc50_convert_word(0x8000u16 as i16), 0xF000);
        assert_eq!(sub_4edc50_convert_word(0x8001u16 as i16), 0xF000);
        assert_eq!(sub_4edc50_convert_word(-1), 0xFFFF);
        assert_eq!(sub_4edc50_convert_word(0xABCDu16 as i16), 0xF5F6);
        assert_eq!(sub_4edc50_convert_word(0xC000u16 as i16), 0xF800);
        assert_eq!(sub_4edc50_convert_word(0x9001u16 as i16), 0xF200);
        assert_eq!(sub_4edc50_convert_word(0x1234), 0);
        assert_eq!(sub_4edc50_convert_word(0x7FFF), 0);
        let src = [-1i16, 0x1234];
        assert_eq!(
            sub_4edc50(7, &src),
            Sub4edc50Outcome::Converted(vec![0xFFFF, 0])
        );
        assert_eq!(sub_4edc50(3, &src), Sub4edc50Outcome::Copy);
        assert_eq!(sub_4edc50(5, &src), Sub4edc50Outcome::Invalid);
    }

    #[test]
    fn sub_4a8ec0_composes_byte_text_and_colors() {
        let mut s = Sub4a8ec0State {
            x: 10,
            y: 20,
            label_present: true,
            label_width: 20,
            has_value: true,
            value: 5,
            suffix_kind: 1,
            suffix1: Some("g".to_string()),
            ..Default::default()
        };
        let l = sub_4a8ec0(&s, true);
        assert_eq!(l.color, 0xFF34_F9D5);
        assert_eq!((l.x, l.y, l.value_x), (10, 20, 30));
        assert_eq!(l.text.as_deref(), Some("5 g"));
        assert!(!l.editable);
        assert_eq!(sub_4a8ec0(&s, false).color, 0xFFFF_E440);
        s.editing = true;
        s.edit_text = "55".to_string();
        let l = sub_4a8ec0(&s, true);
        assert_eq!(l.text.as_deref(), Some("55"));
        assert!(l.editable);
        s.has_value = false;
        assert_eq!(sub_4a8ec0(&s, true).text, None);
    }

    #[test]
    fn sub_4ef310_picks_nearest_sample_strictly() {
        let initial = [0u8, 0, 0, 0];
        let samples = [[250u8, 0, 0, 0], [20, 0, 0, 0], [250, 0, 0, 0]];
        let mut seen = Vec::new();
        let (idx, best) = sub_4ef310(initial, &samples, |ini, s| {
            seen.push((ini, s));
            s[0] as f32
        });
        assert_eq!((idx, best), (1, 20.0));
        assert_eq!(seen.len(), 3);
        assert_eq!(seen[0].0, initial);

        let tie = [[20u8, 0, 0, 0], [20, 0, 0, 0]];
        assert_eq!(sub_4ef310(initial, &tie, |_, s| s[0] as f32), (0, 20.0));
        let high = [[250u8, 0, 0, 0], [250, 0, 0, 0]];
        assert_eq!(sub_4ef310(initial, &[[0u8; 4]; 0], |_, _| 0.0), (0, 1000.0));
        assert_eq!(sub_4ef310(initial, &high, |_, s| s[0] as f32), (0, 250.0));
        let down = [[250u8, 0, 0, 0], [100, 0, 0, 0]];
        assert_eq!(sub_4ef310(initial, &down, |_, s| s[0] as f32), (1, 100.0));
        let all_large = [[250u8; 4], [250u8, 0, 0, 0]];
        assert_eq!(sub_4ef310(initial, &all_large, |_, _| 1000.0), (0, 1000.0));
    }

    #[test]
    fn sub_4f0a70_visibility_predicates() {
        let v0 = Sub4f0a70Vertex {
            x: 0.0,
            y: 0.0,
            flags20: 0,
        };
        let v1 = Sub4f0a70Vertex {
            x: 1.0,
            y: 0.0,
            flags20: 0,
        };
        let v2 = Sub4f0a70Vertex {
            x: 1.0,
            y: 1.0,
            flags20: 0,
        };
        let mut face = Sub4f0a70Face {
            p0: 0,
            p1: 1,
            p2: 2,
            flag7: 0,
        };
        // lhs = 0, rhs = -1, so lhs > rhs is true: dword 0 differs, 1 does not.
        assert!(sub_4f0a70_orientation(&face, &v0, &v1, &v2, 0));
        assert!(!sub_4f0a70_orientation(&face, &v0, &v1, &v2, 1));
        face.flag7 = 1;
        assert!(!sub_4f0a70_orientation(&face, &v0, &v1, &v2, 1));
        face.flag7 = 0;
        let mut vx = v0;
        vx.flags20 = 0x10;
        assert!(!sub_4f0a70_orientation(&face, &vx, &v1, &v2, 1));

        // v2b at (1,-1): lhs = 0, rhs = 1 -> lhs > rhs is false.
        let v2b = Sub4f0a70Vertex {
            x: 1.0,
            y: -1.0,
            flags20: 0,
        };
        assert!(!sub_4f0a70_orientation(&face, &v0, &v1, &v2b, 0));
        assert!(sub_4f0a70_orientation(&face, &v0, &v1, &v2b, 1));

        // face.flag7 == 0x20 requires dword_823C90 == 1 for acceptance.
        face.flag7 = 0x20;
        assert!(!sub_4f0a70_accept(&face, &v0, &v1, &v2b, 0, 0));
        assert!(sub_4f0a70_accept(&face, &v0, &v1, &v2b, 0, 1));
        let mut va = v0;
        va.flags20 = 0x10;
        assert!(sub_4f0a70_accept(&face, &va, &v1, &v2b, 0, 1));
        let mut vb = v1;
        vb.flags20 = 0x10;
        assert!(sub_4f0a70_accept(&face, &va, &vb, &v2b, 0, 1));
        let mut vc = v2b;
        vc.flags20 = 0x10;
        assert!(!sub_4f0a70_accept(&face, &va, &vb, &vc, 0, 1));
    }

    #[test]
    fn sub_4f3640_writes_offsets_31_to_33() {
        let mut buf = [1.0f32; 34];
        let ret = sub_4f3640(&mut buf, [2.0, 3.0, 4.0]);
        assert_eq!(ret[31], 2.0);
        assert_eq!(ret[32], 3.0);
        assert_eq!(ret[33], 4.0);
        assert_eq!(ret[11], 1.0);
        assert_eq!(ret[30], 1.0);
    }

    #[test]
    fn sub_4c3440_copies_profile_table_fields() {
        let mut t0 = [0i32; 16];
        let mut t1 = [0i32; 16];
        for i in 0..16 {
            t0[i] = i as i32;
            t1[i] = 10 + i as i32;
        }
        let s = sub_4c3440(0, 42, [&t0, &t1]).unwrap();
        assert_eq!(
            (s.at20, s.at32, s.at36, s.at44, s.at48, s.at52, s.at56),
            (4, 6, 7, 9, 10, 11, 12)
        );
        assert_eq!((s.at28, s.at100, s.at104), (1, 0, 42));
        let s = sub_4c3440(1, 7, [&t0, &t1]).unwrap();
        assert_eq!(
            (s.at20, s.at32, s.at36, s.at44, s.at48, s.at52, s.at56),
            (14, 16, 17, 19, 20, 21, 22)
        );
        assert_eq!(sub_4c3440(2, 0, [&t0, &t1]), None);
    }

    fn sub4fdb0_base(gear: u8) -> Sub4fdb0State {
        Sub4fdb0State {
            gear,
            gate1135: 0,
            accel1280: 0.0,
            scale1268: 100.0,
            raw1360: 0,
            dbl_59bbd0: 0.5,
        }
    }

    #[test]
    fn sub_4fdb0_gear_step_rules() {
        let mut data = Sub4fdb0Data {
            value376: 600,
            count12: 6,
            value380: 0.0,
            ..Default::default()
        };
        data.ratios152[0] = 1.0;
        data.ratios152[1] = 5.0;
        data.ratios152[2] = 10.0;
        data.ratios152[3] = 4.0;
        data.ratios152[4] = 1.0;

        let s = sub4fdb0_base(1);
        assert_eq!(sub_4fdb0(&s, &data), 0);
        let mut s = sub4fdb0_base(2);
        s.gate1135 = 1;
        assert_eq!(sub_4fdb0(&s, &data), 2);

        // raw +1360 above 0.9f: skip first block, v20=1000 > v13=525 -> +1.
        let mut s = sub4fdb0_base(2);
        s.raw1360 = 1065353216;
        assert_eq!(sub_4fdb0(&s, &data), 3);

        // raw <= 0.9f and |v20| <= 600: v21=400 < v16=500 -> v23=3.
        let mut s = sub4fdb0_base(4);
        assert_eq!(sub_4fdb0(&s, &data), 3);

        // accel >= 0.1f stops the -1 gear candidate.
        s.accel1280 = 0.2;
        assert_eq!(sub_4fdb0(&s, &data), 0);

        // v21 >= v16 -> return 0 in the first block.
        data.ratios152[3] = 5.0;
        let s = sub4fdb0_base(4);
        assert_eq!(sub_4fdb0(&s, &data), 0);
        data.ratios152[3] = 4.0;

        // raw above gate; v20 = 0 is not > v13; with v24=2 and
        // value376/2=300 > v22=100, accel < 0.05f -> returns v24 = 2.
        let mut s = sub4fdb0_base(4);
        s.raw1360 = 1065353216;
        data.ratios152[4] = 0.0;
        data.ratios152[2] = 1.0;
        assert_eq!(sub_4fdb0(&s, &data), 2);

        // accel at 0.1f blocks that path and the final 0.05f guard returns 0.
        s.accel1280 = 0.1;
        assert_eq!(sub_4fdb0(&s, &data), 0);

        // v20 > v13 with gear below max gear -> +1 when raw gate is high.
        let mut s = sub4fdb0_base(4);
        s.raw1360 = 1065353216;
        data.ratios152[4] = 6.0;
        assert_eq!(sub_4fdb0(&s, &data), 5);

        // max gear: count12-1-v12 floors the +1 candidate.
        let mut s = sub4fdb0_base(5);
        s.raw1360 = 1065353216;
        data.ratios152[5] = 6.0;
        let mut d2 = data;
        d2.count12 = 6;
        assert_eq!(sub_4fdb0(&s, &d2), 3);

        // A non-zero weight makes v12 true (600*weight > 380) and lowers
        // max_gear to count12-2 = 4: gear 4 can no longer advance.
        let mut s = sub4fdb0_base(4);
        s.raw1360 = 1065353216;
        let mut d3 = data;
        d3.value380 = 0.0;
        d3.count12 = 5;
        d3.weights1168[5] = 1.0;
        // 600*1.0 > 0 -> v12=true, max_gear=3; v20=600>v13, gear 4 !< 3.
        assert_eq!(sub_4fdb0(&s, &d3), 2);

        // dword_823C88 / flags interplay is outside this function.
        s.accel1280 = 0.0;
        s.gear = 2;
        assert_eq!(sub_4fdb0(&s, &d3), 0);
    }
}
