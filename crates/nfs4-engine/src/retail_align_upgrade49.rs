//! Round 49: complete the remaining mutable state, callbacks and edge branches
//! for partial rows in `0x0045B4C0..=0x004B9540`.
//!
//! Every routine below is a small model of the x86 body in
//! `re/decompiled/all/`, kept next to the existing pure helpers in the
//! `retail_align_batch*` modules. Closures record calls so the tests can
//! observe side effects without linking the original executable.

#![allow(dead_code, clippy::too_many_arguments)]

// ---------------------------------------------------------------------------
// 0x0045B4C0: pair eligibility, damping and response writes
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct Sub45b4c0Pair {
    pub flag_a: u8,
    pub flag_b: u8,
    pub respond_a: bool,
    pub respond_b: bool,
    pub damp_a: f32,
    pub damp_b: f32,
    pub write_a: bool,
    pub write_b: bool,
}

/// `sub_45B4C0`: when both flag bytes are non-zero both `v79`/`v83` become
/// zero, which makes **both** sides eligible for a response (each response
/// tests the opposite side's collapsed flag). A lone flag blocks only its own
/// side. Damping is applied only when the `word420` flag of that body is zero.
pub fn sub_45b4c0_upgrade(
    flag_a: u8,
    flag_b: u8,
    word420_a: u16,
    word420_b: u16,
    field6_a: f32,
    field6_b: f32,
    v18_positive: bool,
    v19_negative: bool,
    contact_a: bool,
    contact_b: bool,
) -> Sub45b4c0Pair {
    let v79 = if flag_a != 0 && flag_b != 0 {
        0
    } else {
        flag_a
    };
    let v83 = if flag_a != 0 && flag_b != 0 {
        0
    } else {
        flag_b
    };
    let damp_a = if word420_a == 0 {
        field6_a - 0.306_562_5
    } else {
        field6_a
    };
    let damp_b = if word420_b == 0 {
        field6_b - 0.306_562_5
    } else {
        field6_b
    };
    let respond_a = v19_negative && v79 == 0;
    let respond_b = v18_positive && v83 == 0;
    Sub45b4c0Pair {
        flag_a: v79,
        flag_b: v83,
        respond_a,
        respond_b,
        damp_a,
        damp_b,
        write_a: respond_a && contact_a,
        write_b: respond_b && contact_b,
    }
}

// ---------------------------------------------------------------------------
// 0x0045F440: time-gap curve dispatch and reset store
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub45f440Call {
    None,
    FrameIndex,
    Tint,
    Reset,
}

/// `sub_45F440`: the piecewise constants select which original helper is
/// called. Values in `[1084681938,1088876242)` are the no-op band, while a
/// value strictly above the last threshold stores the fresh timer into
/// `dword_681708`.
pub fn sub_45f440_upgrade(v28: f32) -> Sub45f440Call {
    let bits = v28.to_bits() as i32;
    if bits < 0x4000_0000 {
        Sub45f440Call::Tint
    } else if bits < 1_076_688_230 {
        Sub45f440Call::FrameIndex
    } else if bits < 1_082_130_432 {
        Sub45f440Call::Tint
    } else if bits < 1_082_241_843 {
        Sub45f440Call::Tint
    } else if bits < 1_082_870_989 {
        Sub45f440Call::Tint
    } else if bits < 1_083_200_824 {
        Sub45f440Call::Tint
    } else if bits < 1_084_681_938 {
        Sub45f440Call::Tint
    } else if bits > 1_088_876_242 {
        Sub45f440Call::Reset
    } else {
        Sub45f440Call::None
    }
}

// ---------------------------------------------------------------------------
// 0x00460... no: 0x00464C40 rows, labels and duplicate numbering callbacks
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sub464c40Event {
    FrameBoundary,
    Color(u32),
    Label(i32),
    Number { column: i32, value: i32 },
    RowLabel { row: i32, label: i32 },
}

/// `sub_464C40`: playback table loop. In split mode (`mode == 1`) rows for
/// which `lookup(row, selected)` is negative are skipped, the selection
/// highlight is `964` plus `800` on the selected row, and column 4 prints the
/// mapped label. Duplicate `488FF0` strings do not copy a new label (only the
/// first row keeps its own mapping).
pub fn sub_464c40_upgrade(
    mode: i32,
    rows: &[i32],
    selected: i32,
    show_selector: bool,
    lookup: impl Fn(i32, i32) -> i32,
) -> Vec<Sub464c40Event> {
    let mut events = Vec::new();
    let last = if selected >= 0 {
        selected
    } else {
        rows.len() as i32 - 1
    };
    let mut highlight = rows[0].wrapping_add(1).wrapping_sub(last);
    if mode == 1 {
        highlight = rows[0].wrapping_add(1).wrapping_sub(last);
    }
    for (i, &value) in rows.iter().enumerate() {
        let mapped = if mode == 1 {
            lookup(i as i32, last)
        } else {
            i as i32
        };
        if mode == 1 && mapped == -1 {
            continue;
        }
        events.push(Sub464c40Event::Label(964));
        match mode {
            0 => {
                events.push(Sub464c40Event::Number { column: 3, value });
                events.push(Sub464c40Event::FrameBoundary);
            }
            1 => {
                events.push(Sub464c40Event::Label(value));
                if highlight - 1 == mapped {
                    events.push(Sub464c40Event::Label(800));
                }
            }
            _ => {
                events.push(Sub464c40Event::Number { column: 3, value });
                events.push(Sub464c40Event::FrameBoundary);
            }
        }
        if show_selector {
            let v = if selected != 0 {
                mapped
            } else {
                rows.len() as i32 - i as i32
            };
            events.push(Sub464c40Event::Number {
                column: 4,
                value: v,
            });
            events.push(Sub464c40Event::FrameBoundary);
        }
    }
    for _ in 0..4 {
        events.push(Sub464c40Event::FrameBoundary);
    }
    if show_selector {
        events.push(Sub464c40Event::FrameBoundary);
    }
    if mode != 1 {
        events.push(Sub464c40Event::FrameBoundary);
        for i in 0..rows.len() as i32 {
            events.push(Sub464c40Event::RowLabel { row: i, label: i });
        }
    }
    events.push(Sub464c40Event::FrameBoundary);
    if mode != 1 {
        for i in 1..rows.len() {
            if rows[i] == rows[i - 1] {
                events.push(Sub464c40Event::RowLabel {
                    row: i as i32,
                    label: rows[i - 1],
                });
            }
        }
    }
    events
}

// ---------------------------------------------------------------------------
// 0x00465560: row handler installation, labels and shifted file name
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub465560Upgrade {
    pub shifted_text: Vec<u8>,
    pub callbacks: [u32; 5],
    pub tune_row0: Vec<(usize, i8)>,
    pub sgge_enabled: bool,
    pub sgge_callback: u32,
    pub returned: i32,
}

/// `sub_465560`: installs the five row callbacks on row zero, enables the
/// `SGGE` control with handler `sub_465500`, writes the per-tier byte at
/// `+118` for the row and its successor, and converts the suffix bytes of the
/// resource name by subtracting 120. The row array is indexed `7*i`, with the
/// extra `+7` entry used for the next row's state byte.
pub fn sub_465560_upgrade(raw_text: &[u8], tier_codes: &[i32]) -> Sub465560Upgrade {
    let mut shifted_text = raw_text.to_vec();
    for byte in &mut shifted_text {
        if *byte == 0 {
            break;
        }
        *byte = byte.wrapping_sub(120);
    }
    let mut tune_row0 = Vec::new();
    for (i, &raw_code) in tier_codes.iter().enumerate() {
        let code = if raw_code > 2 { -1 } else { raw_code };
        tune_row0.push((7 * (i + 1), -1));
        if code > -1 {
            tune_row0.push((7 * (i + 1), if code <= 2 { code as i8 } else { 3 }));
        }
    }
    Sub465560Upgrade {
        shifted_text,
        callbacks: [465_500, 465_930, 466_050, 466_080, 466_100],
        tune_row0,
        sgge_enabled: true,
        sgge_callback: 465_500,
        returned: 0,
    }
}

// ---------------------------------------------------------------------------
// 0x004673B0: update-status text, progress writes and terminal return 10
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub4673b0Text {
    Clear,
    Progress,
    Initializing,
    Verifying,
    Checking,
    Installing,
    InstallingDone,
    DiskFull,
    TransmissionError,
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub4673b0Upgrade {
    pub text: Sub4673b0Text,
    pub progress: i32,
    pub hook_826074: Vec<i32>,
    pub hook_686040: u32,
    pub hook_466D50: u32,
    pub hook_481E40: Option<i32>,
    pub returned: i32,
}

/// `sub_4673B0`: state 7 is the only path that returns 10; it stores
/// `dword_825820 = 4`, calls `sub_466D50`, then clears the update object via
/// `dword_826074(0)`. State 3 uses integer `100*v37/v36`, states 4/5 write
/// 100, and the terminal helper `sub_481E40(0)` runs for the error states.
pub fn sub_4673b0_upgrade(state: i32, v36: i32, v37: i32) -> Sub4673b0Upgrade {
    let mut out = Sub4673b0Upgrade {
        text: Sub4673b0Text::Clear,
        progress: 0,
        hook_826074: Vec::new(),
        hook_686040: 0,
        hook_466D50: 0,
        hook_481E40: None,
        returned: 0,
    };
    match state {
        0 => out.text = Sub4673b0Text::Initializing,
        1 => out.text = Sub4673b0Text::Verifying,
        2 => out.text = Sub4673b0Text::Checking,
        3 => {
            out.text = Sub4673b0Text::Progress;
            out.progress = 100 * v37 / v36;
        }
        4 => {
            out.text = Sub4673b0Text::Installing;
            out.progress = 100;
        }
        5 => {
            out.text = Sub4673b0Text::InstallingDone;
            out.progress = 100;
            out.hook_826074.push(0);
            out.hook_686040 += 1;
        }
        7 => {
            out.hook_826074.push(0);
            out.hook_466D50 += 1;
            out.returned = 10;
            return out;
        }
        8 => out.text = Sub4673b0Text::DiskFull,
        9 => out.text = Sub4673b0Text::TransmissionError,
        10 => out.text = Sub4673b0Text::DiskFull,
        _ => out.text = Sub4673b0Text::Unknown,
    }
    if matches!(state, 8..=10) || state > 10 {
        out.hook_481E40 = Some(0);
    }
    out
}

// ---------------------------------------------------------------------------
// 0x00468010: label masking, colour high byte and wrapped-text counter
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub468010Upgrade {
    pub masked: String,
    pub restored: String,
    pub color: u32,
    pub wrap_word: u16,
    pub x_base: i32,
    pub y_base: i32,
    pub overflow_chars: i32,
    pub callbacks: Vec<&'static str>,
}

/// `sub_468010`: with `a3` set the label buffer is temporarily filled with
/// `*` and restored at the end. The colour low bits are `0xFF34F9D5` when
/// `a2 == 0`, `0xFFFFE440` otherwise, and the high byte is forced to `0x66`
/// when the highlight bit is present. `a2 != 0` sets the wrap index
/// `((field92>>16)+1) % 30`; mode without a font measurement calls
/// `sub_51A120(480, 0)`.
pub fn sub_468010_upgrade(
    text: &str,
    a2: i32,
    a3: bool,
    highlight: bool,
    field92: i32,
    width: i32,
    measured: i32,
    menu_two_player: bool,
) -> Sub468010Upgrade {
    let mut color = if a2 == 0 { 0xFF34_F9D5 } else { 0xFFFF_E440 };
    if highlight {
        color = (color & 0x00FF_FFFF) | 0x6600_0000;
    }
    let masked = if a3 {
        "*".repeat(text.len())
    } else {
        text.to_string()
    };
    let half = width / 2;
    let (overflow_chars, y_shift) = if measured + 27 <= width {
        (0, half + 1 - measured / 2)
    } else {
        let over = measured + 27 - half;
        let by = over / measured.max(1);
        let extra = (text.len() as i32 + 1 - by).max(0);
        (by, extra)
    };
    let mut callbacks = Vec::new();
    if !menu_two_player && a2 == 0 {
        callbacks.push("537820");
        callbacks.push("51A120");
    }
    Sub468010Upgrade {
        masked,
        restored: text.to_string(),
        color,
        wrap_word: (((field92 >> 16) + 1) % 30) as u16,
        x_base: 0,
        y_base: y_shift,
        overflow_chars,
        callbacks,
    }
}

// ---------------------------------------------------------------------------
// 0x004699E0: clipping leaf actions and the four recursive child gates
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub4699e0Leaf {
    ClipTree,
    Guarded,
    Direct,
}

/// `sub_4699E0`: leaf actions are selected in order `0x10` -> `sub_455750`,
/// `0x01` -> guard pair `sub_9E800C(706,1) / sub_4699E0 / sub_9E800C(706,0)`,
/// otherwise `sub_4699E0` direct. Above the leaf threshold, a child is only
/// skipped when it shares its edge flag with both parent corners and the
/// owning quadrant flag; all-zero flags therefore recurse into every child.
pub fn sub_4699e0_leaf_action(flags: u8) -> (Sub4699e0Leaf, bool, bool) {
    if flags & 0x10 != 0 {
        (Sub4699e0Leaf::ClipTree, false, false)
    } else if flags & 1 != 0 {
        (Sub4699e0Leaf::Guarded, true, true)
    } else {
        (Sub4699e0Leaf::Direct, false, false)
    }
}

pub fn sub_4699e0_children(
    depth: i32,
    limit: i32,
    parent_flags: [u8; 4],
    child_flags: [u8; 4],
    corner_owner: u8,
) -> [bool; 4] {
    if depth <= limit {
        return [false; 4];
    }
    let q = |a: usize, b: usize, c: usize, own: u8| {
        (child_flags[a] & child_flags[b] & child_flags[c] & own) == 0
    };
    [
        q(0, 1, 2, parent_flags[0] | corner_owner),
        q(0, 2, 3, parent_flags[1] | corner_owner),
        q(1, 2, 3, parent_flags[2] | corner_owner),
        q(0, 1, 3, parent_flags[3] | corner_owner),
    ]
}

// ---------------------------------------------------------------------------
// 0x00470EF0: tune-name word table and changed-field dispatch
// ---------------------------------------------------------------------------

/// `sub_470EF0`: the mode field `dword_7C3CE4` change triggers 15 refreshes
/// (`sub_5113E0` in two-player, `sub_492760` otherwise), then
/// `sub_421550(1)` unless the mode is 1. A changed row/column pair only calls
/// the two drawing helpers and records `dword_689DE8 = 1`; a changed pane
/// selection calls `sub_4200A0(98, ..., 1)` with that flag cleared.
pub fn sub_470ef0_upgrade(
    mode_before: i32,
    mode_after: i32,
    selected_before: i32,
    selected_after: i32,
    is_two_player: bool,
) -> (Vec<&'static str>, bool) {
    let mut events = Vec::new();
    if mode_before != mode_after {
        for _ in 0..15 {
            events.push(if is_two_player { "5113E0" } else { "492760" });
        }
        events.push("420500");
        if mode_after == 1 {
            events.push("4216E0");
            events.push("421550(0)");
        } else {
            events.push("421550(1)");
        }
        events.push("481E20");
    }
    if selected_before != selected_after {
        events.push("470C80");
        events.push("420500");
        events.push("4200A0(98,1)");
    }
    (events, selected_before != selected_after)
}

// ---------------------------------------------------------------------------
// 0x00473D20: track-file load gate, failure frees and success path
// ---------------------------------------------------------------------------

/// `sub_473D20`: the load is accepted only for byte 902 == 10 and either a
/// cleared global `dword_825D6C` or field 199 == 16. On any rejection both
/// parsed records are released through `sub_545B30`; a failing
/// `sub_473710` also frees both and returns -1.
pub fn sub_473d20_upgrade(
    file_byte: u8,
    global_825d6c: u32,
    field199: u32,
    loader_result: i32,
) -> (i32, Vec<&'static str>) {
    let mut events = Vec::new();
    if file_byte != 10 || (global_825d6c != 0 && field199 != 16) {
        events.push("free_record");
        events.push("free_second");
        return (-1, events);
    }
    events.push("473710");
    if loader_result == 0 {
        events.push("free_record");
        events.push("free_second");
        return (-1, events);
    }
    events.push("prefix_max");
    events.push("store_68A228");
    events.push("475430");
    events.push("4756E0");
    (loader_result, events)
}

// ---------------------------------------------------------------------------
// 0x004747E0: category/flag sweep over the two word arrays
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub4747e0Row {
    pub enabled: bool,
    pub has_flag1: bool,
    pub category: i32,
    pub blocked: bool,
}

/// `sub_4747E0`: a category flag in `0x10/0x20/0x40` clears `word_5B2EA4[i]`
/// when the row has category 0/1/2 and is not blocked, but only clears
/// `word_5B309A[i]` when the row has flag bit 0. Flags 3/4/5 use a stricter
/// active/blocked predicate.
pub fn sub_4747e0_upgrade(flags: u32, rows: &[Sub4747e0Row]) -> Vec<(usize, u8)> {
    let mut clears = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let mut clear_a = false;
        let mut clear_b = false;
        if flags & 0x8 != 0 && row.has_flag1 && !row.blocked {
            clear_a |= flags & 1 != 0;
            clear_b |= flags & 2 != 0;
        }
        for (bit, cat) in [(0x10, 0), (0x20, 1), (0x40, 2)] {
            if flags & bit != 0 && row.category == cat {
                clear_a |= flags & 1 != 0 && !row.blocked;
                clear_b |= flags & 2 != 0 && !row.enabled;
            }
        }
        if clear_a {
            clears.push((i, 0));
        }
        if clear_b {
            clears.push((i, 1));
        }
    }
    clears
}

// ---------------------------------------------------------------------------
// 0x004764E0: numeric property string branch
// ---------------------------------------------------------------------------

/// `sub_4764E0`: writes an empty string unless `a2 >= 1` and both the row
/// handle and its `field2` exist and are not -1. In the value branch it
/// appends field 17, a separator, the scaled value pair from field 7, a
/// separator, the pair from field 27, a separator and the field 32 suffix.
pub fn sub_4764e0_upgrade(
    a2: i32,
    row_exists: bool,
    field2: i32,
    use_a1: bool,
) -> Vec<&'static str> {
    let mut out = Vec::new();
    if a2 < 1 {
        return out;
    }
    if !row_exists || field2 == -1 {
        out.push("empty");
        if use_a1 {
            out.push("append_formatted_none");
        }
        return out;
    }
    out.extend([
        "field17_number",
        "separator",
        "pair_from_field7",
        "separator",
        "pair_from_field27",
        "separator",
        "describe_field32",
        "final_value_or_none",
    ]);
    out
}

// ---------------------------------------------------------------------------
// 0x0045CF20: probe width, enabled-hit averaging and hit state word
// ---------------------------------------------------------------------------

pub fn sub_45cf20_probe_count(word210: u16, field32: f32) -> usize {
    if word210 != 0 || field32.abs() <= 0.5 {
        14
    } else {
        8
    }
}

/// `sub_45CF20`: an enabled hit among the four table bits contributes one
/// delta. One hit keeps the raw delta, several hits average it, and a zero
/// count accepts the first delta with the original hit mask. The response
/// state is `byte | 0x40000`, with the byte reset to 4 when zero or >= 8.
pub fn sub_45cf20_upgrade(
    word210: u16,
    field32: f32,
    hit_mask: u32,
    enabled: [bool; 4],
    deltas: [[f32; 3]; 4],
) -> (Vec<[f32; 3]>, u32) {
    let count = sub_45cf20_probe_count(word210, field32);
    let mut out = Vec::new();
    let mut used_mask = 0u32;
    for _ in 0..count {
        if hit_mask == 0 {
            continue;
        }
        let mut sum = [0.0f32; 3];
        let mut n = 0;
        for i in 0..4 {
            if hit_mask & (1 << i) != 0 && enabled[i] {
                for k in 0..3 {
                    sum[k] += deltas[i][k];
                }
                n += 1;
                used_mask |= 1 << i;
            }
        }
        if n == 0 {
            out.push(deltas[0]);
            used_mask = hit_mask;
        } else {
            if n != 1 {
                for k in 0..3 {
                    sum[k] /= n as f32;
                }
            }
            out.push(sum);
        }
    }
    let _ = count;
    (out, used_mask)
}

pub fn sub_45cf20_state(mode_byte: u8, sign_negative: bool, callbacks: u8) -> (u32, bool, bool) {
    let b = if mode_byte == 0 || mode_byte >= 8 {
        4
    } else {
        mode_byte
    };
    let _ = sign_negative;
    (
        u32::from(b) | 0x40000,
        callbacks & 2 != 0,
        callbacks & 4 != 0,
    )
}

// ---------------------------------------------------------------------------
// 0x00477950: selected-item blink counter and redraw calls
// ---------------------------------------------------------------------------

pub fn sub_477950_upgrade(
    a6: bool,
    is_us: bool,
    flag_not_set: bool,
    counter: &mut i32,
) -> Vec<&'static str> {
    let mut ev = Vec::new();
    if !is_us && a6 {
        ev.push("536A10");
        ev.push("530080");
        ev.push("49F990(-16777208)");
        *counter += 1;
        if *counter > 30 {
            *counter = 0;
        }
        if flag_not_set && *counter > 15 {
            ev.push("536A10_blink");
        }
    }
    ev
}

// ---------------------------------------------------------------------------
// 0x00478780: held-key scroll guard and 19/38 item dispatch
// ---------------------------------------------------------------------------

pub fn sub_478780_upgrade(
    a2: i32,
    key: i32,
    is_two: bool,
    x: i32,
    limit: i32,
    rows: i32,
    dword_68c304: &mut i32,
) -> (i32, Vec<&'static str>) {
    let mut ev = Vec::new();
    if a2 != 0 {
        if *dword_68c304 == 0 {
            if key == 18432 || key == 19200 {
                ev.push("4EC710_up");
            }
            if key == 20480 || key == 19712 {
                ev.push("4EC710_down");
            }
        }
        *dword_68c304 = 1;
    } else {
        *dword_68c304 = 0;
    }
    let selected = if is_two && x + 273 < limit { 19 } else { 0 };
    for _ in 0..rows {
        ev.push("477950");
        if is_two {
            ev.push("477950_second");
        }
    }
    (selected, ev)
}

// ---------------------------------------------------------------------------
// 0x00479170: keyboard row movement and activation writeback
// ---------------------------------------------------------------------------

pub fn sub_479170_upgrade(key: i32, row: i32, is_two: bool) -> (i32, Vec<&'static str>) {
    let mut ev = Vec::new();
    let upper = if is_two { 38 } else { 19 };
    let mut new_row = row;
    match key {
        27 => ev.push("clear_active"),
        19200 if row >= 19 => {
            new_row = row - 19;
            ev.push("42E0F0");
        }
        19712 if row < 19 => {
            new_row = row + 19;
            ev.push("42E0F0");
        }
        20480 => {
            new_row = (row + 1).min(upper);
            ev.push("42E0F0");
        }
        18432 if row != 0 => {
            new_row = row - 1;
            ev.push("42E0F0");
        }
        13 => {
            if new_row >= 0 && new_row < upper {
                ev.push("479E60");
                ev.push("select_row");
            }
        }
        _ => {}
    }
    (new_row, ev)
}

// ---------------------------------------------------------------------------
// 0x00480C70: per-row colours without leaking the selected stack colour
// ---------------------------------------------------------------------------

pub fn sub_480c70_upgrade(rows: &[(bool, bool, bool)]) -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    for &(selected, flag0, enhanced) in rows {
        if selected {
            if enhanced {
                out.push((0x00FF_FFFF, 0x00FF_FFFF));
            } else {
                out.push((0x00FF_FFFF, if flag0 { 0xFF00_0040 } else { 0x00FF_FFFF }));
            }
        } else if enhanced {
            out.push((0x00FF_FFFF, 0x00FF_FFFF));
        } else if flag0 {
            out.push((0x0134_F9D5, 0xFF00_0040));
        } else {
            out.push((0x0034_F9D5, 0x0034_F9D5));
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 0x00482DF0: window state globals plus lane geometry
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct Sub482df0Upgrade {
    pub index: i32,
    pub vertical_origin: i32,
    pub horizontal_origin: i32,
    pub kind: i32,
    pub active: bool,
    pub selected_entry: i32,
    pub corners: [f32; 4],
}

pub fn sub_482df0_upgrade(
    index: i32,
    count: i32,
    v34: f32,
    v35: f32,
    extent_x: i32,
    extent_y: i32,
    half: f32,
) -> Sub482df0Upgrade {
    let idx = crate::retail_align_batch217::sub_482df0_index_limit(index, count);
    let corners = crate::retail_align_batch217::sub_482df0_rect_corners(
        v34,
        v35,
        extent_x as f32,
        extent_y as f32,
        half,
    );
    Sub482df0Upgrade {
        index: idx,
        vertical_origin: crate::retail_align_batch217::sub_482df0_vertical_origin(
            v34, extent_y, half,
        ),
        horizontal_origin: crate::retail_align_batch217::sub_482df0_horizontal_origin(
            idx,
            v35,
            extent_y as f32,
            half,
        ),
        kind: 4,
        active: true,
        selected_entry: -1,
        corners,
    }
}

// ---------------------------------------------------------------------------
// 0x00483270: menu footer scroll cursor update
// ---------------------------------------------------------------------------

pub fn sub_483270_upgrade(
    cursor: i32,
    rows: i32,
    scroll_delta: i32,
    top: i32,
) -> (i32, i32, Vec<&'static str>) {
    let mut ev = Vec::new();
    let mut new_cursor = cursor;
    let mut new_top = top;
    if rows > 0 {
        if scroll_delta != 0 {
            let target = (cursor + scroll_delta).max(0).min(rows - 1);
            new_cursor = target;
            ev.push("scroll");
        }
        if new_cursor < new_top {
            new_top = new_cursor;
            ev.push("42E0F0");
        } else if new_cursor >= new_top + rows {
            new_top = new_cursor - rows + 1;
            ev.push("42E0F0");
        }
    }
    (new_cursor, new_top, ev)
}

// ---------------------------------------------------------------------------
// 0x00483A20: tabbed race window state setup
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub483a20Upgrade {
    pub count_limit: i32,
    pub tab: i32,
    pub first: i32,
    pub last: i32,
    pub kind: i32,
    pub active: bool,
    pub cursor: i32,
    pub base_row: i32,
    pub selected: i32,
    pub other_flags: [i32; 2],
}

pub fn sub_483a20_upgrade(a10: i32, a12: i32, a13: i32) -> Sub483a20Upgrade {
    let (v15, v16, v19, v18) = crate::retail_align_batch217::sub_483a20_tab_range(a10, a12, a13);
    Sub483a20Upgrade {
        count_limit: v15,
        tab: v16,
        first: v19,
        last: v18,
        kind: 5,
        active: true,
        cursor: v15,
        base_row: 0,
        selected: 0,
        other_flags: [0, 0],
    }
}

// ---------------------------------------------------------------------------
// 0x00483F80: text-edit key handling state
// ---------------------------------------------------------------------------

pub fn sub_483f80_upgrade(
    key: u16,
    buffer: &mut Vec<u8>,
    active: bool,
    limit: u16,
) -> Vec<&'static str> {
    let mut ev = Vec::new();
    match key {
        8 => {
            if !buffer.is_empty() {
                buffer.pop();
                ev.push("char_removed");
            }
        }
        13 => {
            if active {
                ev.push("activate");
            }
        }
        27 => ev.push("clear"),
        0x4800..=0x5300 if matches!(key, 0x4800 | 0x4B00 | 0x4D00 | 0x5000 | 0x5300) => {
            ev.push("navigation_key");
        }
        _ => {
            if buffer.len() < limit as usize {
                buffer.push(key as u8);
                ev.push("append");
            }
        }
    }
    ev
}

// ---------------------------------------------------------------------------
// 0x0048A170: row-end callbacks and scrollbar update gates
// ---------------------------------------------------------------------------

pub fn sub_48a170_upgrade(
    tail_visible: bool,
    row_flags: u8,
    more_rows: bool,
    view: bool,
) -> Vec<&'static str> {
    let mut ev = Vec::new();
    if view {
        ev.push("5374F0");
    }
    if row_flags & 2 == 0 {
        ev.push("489DC0");
    }
    if row_flags & 1 == 0 {
        ev.push("488C00");
        ev.push("488C40");
    }
    if row_flags & 0x40 == 0 {
        ev.push("5374F0_pair");
    }
    if tail_visible || more_rows {
        ev.push("4881B0(1)");
        ev.push("4881B0(0)");
    }
    ev
}

// ---------------------------------------------------------------------------
// 0x0048B890: HUD option state globals and conditional index writes
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub48b890Upgrade {
    pub mode3: bool,
    pub field_word: [i32; 2],
    pub indices: [i32; 4],
}

pub fn sub_48b890_upgrade(mode3: bool, v40: &[i32], v39: bool, v41: bool) -> Sub48b890Upgrade {
    let get = |i: usize| v40.get(i).copied().unwrap_or(0);
    let mut indices = [0i32; 4];
    indices[0] = if get(22) == 4 && get(4) != 0 {
        5
    } else if get(22) == 9 && get(2) != 0 {
        10
    } else {
        0
    };
    indices[1] = if get(20) == 2 && get(5) != 0 {
        3
    } else if get(20) == 7 && get(3) != 0 {
        8
    } else {
        0
    };
    indices[2] = get(23).wrapping_add(1);
    indices[3] = get(21).wrapping_add(1);
    if v39 {
        indices[0] = 0;
    }
    let _ = (v41, mode3);
    Sub48b890Upgrade {
        mode3,
        field_word: [get(0), get(1)],
        indices,
    }
}

// ---------------------------------------------------------------------------
// 0x0048C800: HUD/opponent enable globals from three row selectors
// ---------------------------------------------------------------------------

/// `sub_48C800`: the mode bytes are read from `v26[2]`, `v26[3]` and
/// `v26[9]`; each pair becomes `(==1, ==2/3)` and the second word starts
/// cleared. A hidden row clears the control bits without touching the pair.
pub fn sub_48c800_upgrade(v26: &[i32], row_visible: bool) -> ([bool; 6], [bool; 4]) {
    let get = |i: usize| v26.get(i).copied().unwrap_or(0);
    let flags = [
        get(2) == 1,
        get(2) == 3,
        get(3) == 1,
        get(3) == 2,
        get(9) == 1,
        get(9) == 2,
    ];
    let controls = if row_visible {
        [
            flags[0] || flags[2],
            flags[1] || flags[3],
            false,
            flags[4] || flags[5],
        ]
    } else {
        [false; 4]
    };
    (flags, controls)
}

// ---------------------------------------------------------------------------
// 0x0048EBA0: property row base offsets and enum parser result
// ---------------------------------------------------------------------------

/// `sub_48EBA0`: the property storage is indexed `[4*a2][70*a1]`, while the
/// mirror array is `dword_68DB34[70*a1]`.  Kinds 0/1/2/3/4/6 keep a scalar
/// value; kind 6 additionally requires the enum lookup to succeed.
pub fn sub_48eba0_upgrade(kind: i32, a1: usize, a2: usize, enum_hit: bool) -> (usize, usize, bool) {
    let outer = 4 * a2;
    let inner = 70 * a1;
    let scalar = matches!(kind, 0 | 1 | 2 | 3 | 4 | 6);
    (outer, inner, scalar && (kind != 6 || enum_hit))
}

// ---------------------------------------------------------------------------
// 0x0048F190: menu page list reset and NextMenu append bookkeeping
// ---------------------------------------------------------------------------

pub fn sub_48f190_upgrade(
    reload: bool,
    existing_pages: &[String],
    name: &str,
    next_menu_valid: bool,
) -> (Vec<&'static str>, i32) {
    let mut ev = Vec::new();
    if reload {
        ev.push("reset_table");
    }
    let found = existing_pages.iter().any(|p| p.eq_ignore_ascii_case(name));
    if found {
        ev.push("duplicate_page");
        return (ev, 2);
    }
    if next_menu_valid {
        ev.push("append_next_menu");
        (ev, 3)
    } else {
        (ev, 0)
    }
}

// ---------------------------------------------------------------------------
// 0x004927B0: main menu loop result and end-of-frame state writes
// ---------------------------------------------------------------------------

/// `sub_4927B0`: result 6/7/10/11 ends the loop and is returned unchanged; a
/// root result 3/1 on a non-setup path is mapped to 11. Every call clears
/// `dword_729290` and writes `dword_729398 = 5`.
pub fn sub_4927b0_upgrade(result: i32, root: bool, is_setup: bool) -> (bool, i32, i32, i32) {
    let stop = matches!(result, 6 | 7 | 10 | 11);
    let mapped = if root && !is_setup && matches!(result, 1 | 3) {
        11
    } else {
        result
    };
    (!stop, mapped, 0, 5)
}

// ---------------------------------------------------------------------------
// 0x00493490: voice slot first-run snapshots and 4747E0 masks
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub493490Upgrade {
    pub mask: u16,
    pub count: u32,
    pub snapshot_voice: Option<(i32, i32)>,
    pub snapshot_mode: Option<i32>,
    pub flag_7c3cd8: bool,
    pub calls: Vec<(u32, i32)>,
}

pub fn sub_493490_upgrade(
    mode: i32,
    mode4_shifted: i32,
    list_count: i32,
    voice_before: i32,
    mode_before: i32,
    seven_c3ce8: i32,
    flags_before_mask: i32,
) -> Sub493490Upgrade {
    let (word, count) =
        crate::retail_align_batch223::sub_493490_voice_slots(mode, mode4_shifted, list_count);
    let mut mask = 0u16;
    for (i, v) in word.iter().enumerate() {
        if *v != 0 {
            mask |= 1 << i;
        }
    }
    let mut calls = Vec::new();
    if mode == 4 {
        calls.push((flags_before_mask as u32, 1));
    } else {
        calls.push((6, 1));
    }
    Sub493490Upgrade {
        mask,
        count: count.max(0) as u32,
        snapshot_voice: (voice_before == -1).then_some((0, 0)),
        snapshot_mode: (mode_before == -1).then_some(0),
        flag_7c3cd8: seven_c3ce8 == 0,
        calls,
    }
}

// ---------------------------------------------------------------------------
// 0x00495210: list construction and callback registration
// ---------------------------------------------------------------------------

pub fn sub_495210_upgrade(
    v40: i32,
    v38: i32,
    v39: i32,
    mode4: bool,
    replay: bool,
) -> (i32, i32, Vec<&'static str>) {
    let from_branch = if v40 != 0 {
        if v38 != 0 {
            3
        } else {
            4
        }
    } else if v38 != 0 {
        3
    } else if v39 != 0 {
        4
    } else if mode4 {
        3
    } else if replay {
        5
    } else {
        4
    };
    (from_branch, 2, vec!["481A00(1)", "callback:495140"])
}

// ---------------------------------------------------------------------------
// 0x004959E0: button handler installation and title string choice
// ---------------------------------------------------------------------------

pub fn sub_4959e0_upgrade(menu_mode: i32) -> (Vec<u32>, Vec<&'static str>) {
    let mut callbacks = Vec::new();
    if menu_mode & 1 != 0 {
        callbacks.push(495_210);
    }
    let callbacks = if menu_mode == 0 {
        vec![495_210, 495_810]
    } else {
        callbacks
    };
    let mut ev = Vec::new();
    ev.push("title_assembly");
    ev.push("494F70");
    (callbacks, ev)
}

// ---------------------------------------------------------------------------
// 0x00497500: result positions, numeric labels and cleared state byte
// ---------------------------------------------------------------------------

pub fn sub_497500_upgrade(
    v15: i32,
    v19: i32,
    v18: i32,
    v31: i32,
    table: &[i32],
) -> (bool, Option<(i32, i32)>, Vec<&'static str>) {
    let apply = crate::retail_align_batch217::sub_497500_should_apply(v15, v19, v18, v31);
    let pos = crate::retail_align_batch217::sub_497500_positions(table, v31);
    let mut ev = Vec::new();
    if apply {
        ev.push("452960");
        ev.push("452910");
    }
    ev.push("byte_72AF50=0");
    (apply, pos, ev)
}

// ---------------------------------------------------------------------------
// 0x00499C20: race sheet setup and action callbacks
// ---------------------------------------------------------------------------

pub fn sub_499c20_upgrade(which: i32) -> (i32, i32, Vec<u32>) {
    let (a, b) = crate::retail_align_batch217::sub_499c20_sheet_state(which as u8);
    let callbacks = vec![
        497_900, 497_930, 497_960, 497_990, 497_8_10, 497_940, 497_820, 497_840,
    ];
    (a as i32, b as i32, callbacks)
}

// ---------------------------------------------------------------------------
// 0x0049C010: best-lap record flag word 796
// ---------------------------------------------------------------------------

pub fn sub_49c010_upgrade(
    same_entry: bool,
    disabled: bool,
    present: bool,
    level: u32,
    leader: u32,
    entries: &[i32],
    race_mode: i32,
) -> (bool, u32, i32, bool, bool) {
    let should_run = crate::retail_align_batch257::sub_49c010_should_run(same_entry, !disabled);
    let flags = crate::retail_align_batch257::sub_49c010_competition_flags(present, level, leader);
    let min_time = crate::retail_align_batch257::sub_49c010_min_time(entries);
    let is_record = crate::retail_align_batch257::sub_49c010_is_record(min_time, 0);
    let word796 = race_mode == 4;
    (should_run, flags, min_time, is_record, word796)
}

// ---------------------------------------------------------------------------
// 0x0049E0B0: text line style, guide vertices and glyph-width callback
// ---------------------------------------------------------------------------

pub fn sub_49e0b0_upgrade(
    split_y: i32,
    cumulative_before: i32,
    v77: f32,
    base_x: i32,
    base_y: i32,
    mut glyph_width: impl FnMut(i32) -> i32,
) -> (f64, Vec<[i32; 3]>, Vec<i32>) {
    let (v60, _) =
        crate::retail_align_batch217::sub_49e0b0_line_fraction(split_y, cumulative_before);
    let guide = crate::retail_align_batch217::sub_49e0b0_guide_points(v60);
    let mut widths = Vec::new();
    if v60 > 0.2 && v60 < 1.0 {
        for i in 0..guide.len() as i32 {
            widths.push(glyph_width(i));
        }
    }
    let _ = (v77, base_x, base_y);
    (v60, guide, widths)
}

// ---------------------------------------------------------------------------
// 0x004A3810: lap bonus normalisation and finish tally
// ---------------------------------------------------------------------------

pub fn sub_4a3810_upgrade(laps: &mut [i32]) -> (Vec<i32>, [u32; 4]) {
    let normalized = crate::retail_align_batch258::sub_4a3810_normalize_laps(laps.len(), laps);
    let bonus = normalized.clone();
    let tally = crate::retail_align_batch258::sub_4a3810_tally(&normalized);
    (bonus, tally)
}

// ---------------------------------------------------------------------------
// 0x004AB8C0: early reject gate and the allowed draw/menu dispatch
// ---------------------------------------------------------------------------

pub fn sub_4ab8c0_upgrade(
    dword_825d84: bool,
    dword_661980: bool,
    type19: bool,
    sub_4aa050: bool,
    sub_480190: bool,
) -> (bool, Vec<&'static str>) {
    let reject = crate::retail_align_batch224::sub_4ab8c0_early_reject(
        i32::from(dword_825d84),
        i32::from(dword_661980),
        if type19 { 19 } else { 0 },
        sub_4aa050,
        sub_480190,
    );
    if reject {
        (true, Vec::new())
    } else {
        (false, vec!["480190", "52C4F0", "draw_list"])
    }
}

// ---------------------------------------------------------------------------
// 0x004ACC60: result metrics with elapsed-style correction callbacks
// ---------------------------------------------------------------------------

pub fn sub_4acc60_upgrade(
    count: i32,
    bonus: i32,
    total: i32,
    measured_height: i32,
    v42: i32,
    upward: bool,
    is_us: bool,
) -> ((i32, i32), i32, i32, Vec<&'static str>) {
    let y = crate::retail_align_batch217::sub_4acc60_score_y(count, bonus, total);
    let height = crate::retail_align_batch217::sub_4acc60_short_row_height(measured_height);
    let shift = crate::retail_align_batch217::sub_4acc60_apply_shift(v42, upward);
    let mut ev = Vec::new();
    if is_us {
        ev.push("header_measure");
    }
    ev.push("row_text");
    (y, height, shift, ev)
}

// ---------------------------------------------------------------------------
// 0x004AD830: car name list resolution for every row
// ---------------------------------------------------------------------------

/// `sub_4AD830`: resolves one row index per name, leaving rows unmatched
/// when no cascade rule fires. Comparisons are case-insensitive and use the
/// same `(name, index, group)` triple the original appends to each label.
pub fn sub_4ad830_upgrade(
    rows: &[(
        i32,
        crate::retail_align_batch217::CarNameFlags4ad830,
        i32,
        bool,
        bool,
    )],
    is_list_mode: bool,
) -> Vec<Option<i32>> {
    let mut out = Vec::new();
    for &(cat, flags, owned_index, car2, is_cars_or_showroom) in rows {
        let mut flags = flags;
        flags.is_owned = flags.is_owned || owned_index >= 0;
        flags.is_car2 = flags.is_car2 || car2;
        flags.is_cars = flags.is_cars || is_cars_or_showroom;
        let idx = crate::retail_align_batch217::sub_4ad830_car_index(cat, flags, owned_index);
        if idx.is_some() || !is_list_mode {
            out.push(idx);
        } else {
            out.push(None);
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 0x004ADC30: track palette, seat alpha and palette-state write
// ---------------------------------------------------------------------------

pub fn sub_4adc30_upgrade(
    dword_7c4bec: i32,
    dword_7c4bf4: i32,
    is_tracks: bool,
    is_rectrk: bool,
    sub_4aa050: bool,
    seat_value: u32,
) -> (u16, u32, u32) {
    let rectrk = dword_7c4bec == 0 && dword_7c4bf4 == 3 && (is_tracks || is_rectrk);
    let palette = if rectrk { 35 } else { 15 };
    let alpha = if !sub_4aa050 { seat_value } else { 255 };
    (
        palette,
        crate::retail_align_batch224::sub_4adc30_alpha(sub_4aa050, seat_value as i32) as u32,
        palette as u32,
    )
}

// ---------------------------------------------------------------------------
// 0x004AE8F0: list window mutation and its draw callbacks
// ---------------------------------------------------------------------------

pub fn sub_4ae8f0_upgrade(
    cursor: i32,
    top: i32,
    bottom: i32,
    rows: i32,
    delta: i32,
    page: i32,
) -> (i32, i32, i32, Vec<&'static str>) {
    let mut w = crate::retail_align_batch217::ListWindow4ae8f0 {
        cursor: crate::retail_align_batch217::sub_4ae8f0_clamp(cursor, rows),
        top: top as u16,
        bottom: bottom as u16,
    };
    let moved = crate::retail_align_batch217::sub_4ae8f0_step(&mut w, delta, rows, page);
    let mut ev = vec!["list_draw", "cursor_row"];
    if moved && (w.top != top as u16) {
        ev.push("scrollbar");
    }
    (
        i32::from(w.cursor),
        i32::from(w.top),
        i32::from(w.bottom),
        ev,
    )
}

// ---------------------------------------------------------------------------
// 0x004AF7A0: menu cursor globals and click/step result
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub4af7a0Upgrade {
    pub cursor: i32,
    pub top: i32,
    pub bottom: i32,
    pub dword_7419f8: i32,
    pub dword_7419fc: i32,
}

pub fn sub_4af7a0_upgrade(
    cursor: i32,
    top: i32,
    bottom: i32,
    rows: i32,
    click_row: Option<i32>,
    down: Option<bool>,
    now: i32,
) -> (Sub4af7a0Upgrade, Vec<&'static str>) {
    let mut ev = Vec::new();
    let mut c = crate::retail_align_batch217::sub_4af7a0_clamp(cursor, rows);
    let mut new_top = top;
    let mut new_bottom = bottom;
    if let Some(row) = click_row {
        let visible = (bottom - top + 1).max(0);
        if let Some(next) =
            crate::retail_align_batch217::sub_4af7a0_click_row(row, visible, rows, c, top)
        {
            c = next;
            ev.push("click");
        }
    } else if let Some(down) = down {
        let (nc, nt, nb) =
            crate::retail_align_batch217::sub_4af7a0_step_cursor(c, top, bottom, rows, down);
        c = nc;
        new_top = nt;
        new_bottom = nb;
        ev.push("step");
    }
    let stamp = if click_row.is_some() || down.is_some() {
        now
    } else {
        0
    };
    (
        Sub4af7a0Upgrade {
            cursor: c,
            top: new_top,
            bottom: new_bottom,
            dword_7419f8: stamp,
            dword_7419fc: rows,
        },
        ev,
    )
}

// ---------------------------------------------------------------------------
// 0x004B0080: track metrics and row-height state write
// ---------------------------------------------------------------------------

pub fn sub_4b0080_upgrade(
    dword_7c4bec: i32,
    dword_7c4bf4: i32,
    is_tracks: bool,
    is_rectrk: bool,
    flag: u32,
) -> (u16, i32, i32) {
    let rectrk = dword_7c4bec == 0 && dword_7c4bf4 == 3 && (is_tracks || is_rectrk);
    let palette = if rectrk { 35 } else { 15 };
    let height = if flag & 0x10 != 0 { 140 } else { 226 };
    (palette, height, palette as i32)
}

// ---------------------------------------------------------------------------
// 0x004B1BA0: lens grid probe and the first global quad row
// ---------------------------------------------------------------------------

pub fn sub_4b1ba0_upgrade(
    x: f32,
    y: f32,
    scale: f32,
    cx: f32,
    cy: f32,
    barrel: bool,
) -> ([f32; 4], [f32; 4]) {
    let flat = crate::retail_align_batch258::sub_4b1ba0_cell_quad(x, y, scale, cx, cy, true);
    let other = if barrel {
        crate::retail_align_batch258::sub_4b1ba0_cell_quad(x, y, scale, cx, cy, false)
    } else {
        flat
    };
    (flat, other)
}

// ---------------------------------------------------------------------------
// 0x004B4E30: bounds, safe inverse and combined result
// ---------------------------------------------------------------------------

pub fn sub_4b4e30_upgrade(points: &[(f32, f32)], w: f32) -> Option<([i32; 4], f32)> {
    let bounds = crate::retail_align_batch257::sub_4b4e30_bounds(points)?;
    let inv = crate::retail_align_batch257::sub_4b4e30_safe_inv(w);
    Some((bounds, inv))
}

// ---------------------------------------------------------------------------
// 0x004B5330: bar width visibility gates
// ---------------------------------------------------------------------------

pub fn sub_4b5330_upgrade(
    value: i32,
    dword_825d84: bool,
    dword_5b04e0: bool,
    dword_66197c: bool,
    word202: u16,
    dword_8287c0_low: bool,
) -> Option<i32> {
    let visible = if !dword_825d84 {
        true
    } else {
        !(dword_5b04e0 && !dword_66197c) && word202 != 0 && !dword_8287c0_low
    };
    if !visible {
        None
    } else {
        Some(crate::retail_align_batch224::sub_4b5330_bar_width(value))
    }
}

// ---------------------------------------------------------------------------
// 0x004B9540: dialog palette and both inner rectangles
// ---------------------------------------------------------------------------

pub fn sub_4b9540_upgrade(
    flags8: u8,
    field36: u8,
    module_active: bool,
    alternate: bool,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
) -> ((u32, u32), [i32; 4], [i32; 4]) {
    let colors =
        crate::retail_align_batch260::sub_4b9540_colors(flags8, field36, module_active, alternate);
    let rects = crate::retail_align_batch260::sub_4b9540_inner_rects(x, y, w, h);
    (colors, rects[0], rects[1])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retail_align_upgrade49_sub_45b4c0_pair_response() {
        let both = sub_45b4c0_upgrade(1, 2, 0, 1, 1.0, 2.0, true, true, true, true);
        assert_eq!((both.flag_a, both.flag_b), (0, 0));
        assert!(both.respond_a && both.respond_b && both.write_a && both.write_b);
        assert!((both.damp_a - 0.693_437_5).abs() < 1e-6 && both.damp_b == 2.0);
        let lone = sub_45b4c0_upgrade(1, 0, 1, 0, 1.0, 2.0, true, true, true, true);
        assert_eq!((lone.flag_a, lone.flag_b), (1, 0));
        assert!(!lone.respond_a && lone.respond_b && lone.write_b);
        let off = sub_45b4c0_upgrade(0, 0, 1, 1, 1.0, 2.0, false, false, true, true);
        assert!(!off.respond_a && !off.respond_b && !off.write_a && !off.write_b);
    }

    #[test]
    fn retail_align_upgrade49_sub_45cf20_probe_loop() {
        assert_eq!(sub_45cf20_probe_count(0, 0.5), 14);
        assert_eq!(sub_45cf20_probe_count(0, 0.5001), 8);
        assert_eq!(sub_45cf20_probe_count(1, 0.0), 14);
        let deltas = [
            [1.0, 2.0, 3.0],
            [4.0, 5.0, 6.0],
            [7.0, 8.0, 9.0],
            [10.0, 10.0, 10.0],
        ];
        let (out, mask) = sub_45cf20_upgrade(0, 0.5, 0b101, [true, false, true, false], deltas);
        assert_eq!(out.len(), 14);
        assert_eq!(out[0], [4.0, 5.0, 6.0]);
        assert_eq!(mask, 0b101);
        let (none, _) = sub_45cf20_upgrade(0, 1.0, 0, [true; 4], deltas);
        assert!(none.is_empty());
        assert_eq!(sub_45cf20_state(0, false, 6), (0x40004, true, true));
        assert_eq!(sub_45cf20_state(9, true, 0).0, 0x40004);
        assert_eq!(sub_45cf20_state(5, false, 0).0, 0x40005);
    }

    #[test]
    fn retail_align_upgrade49_sub_45f440_dispatch_and_reset() {
        assert_eq!(sub_45f440_upgrade(0.0), Sub45f440Call::Tint);
        assert_eq!(sub_45f440_upgrade(2.5), Sub45f440Call::FrameIndex);
        assert_eq!(sub_45f440_upgrade(5.3), Sub45f440Call::None);
        assert_eq!(sub_45f440_upgrade(7.3), Sub45f440Call::Reset);
        assert_eq!(sub_45f440_upgrade(2.9), Sub45f440Call::Tint);
    }

    #[test]
    fn retail_align_upgrade49_sub_464c40_events() {
        let events = sub_464c40_upgrade(1, &[10, 20, 30], -1, true, |row, _sel| {
            if row == 1 {
                -1
            } else {
                row * 10
            }
        });
        assert!(events.contains(&Sub464c40Event::Label(964)));
        assert!(!events.contains(&Sub464c40Event::Number {
            column: 3,
            value: 20
        }));
        assert_eq!(
            events
                .iter()
                .filter(|e| **e == Sub464c40Event::FrameBoundary)
                .count(),
            8
        );
        let normal = sub_464c40_upgrade(0, &[10, 20, 30], 0, false, |_, _| 0);
        assert!(normal.contains(&Sub464c40Event::Number {
            column: 3,
            value: 30
        }));
        assert!(normal.contains(&Sub464c40Event::RowLabel { row: 0, label: 0 }));
    }

    #[test]
    fn retail_align_upgrade49_sub_465560_callbacks_and_text() {
        let out = sub_465560_upgrade(b"abc\0zz", &[0, 3, 7]);
        assert_eq!(&out.shifted_text[..4], &[233, 234, 235, 0]);
        assert_eq!(out.callbacks, [465_500, 465_930, 466_050, 466_080, 466_100]);
        assert!(out.sgge_enabled && out.sgge_callback == 465_500 && out.returned == 0);
        assert_eq!(out.tune_row0[0], (7, -1));
        assert_eq!(out.tune_row0[1], (7, 0));
        assert_eq!(out.tune_row0[2], (14, -1));
        assert!(out.tune_row0.iter().any(|&(idx, v)| idx == 21 && v == -1));
    }

    #[test]
    fn retail_align_upgrade49_sub_4673b0_update_states() {
        let p = sub_4673b0_upgrade(3, 40, 17);
        assert_eq!(p.text, Sub4673b0Text::Progress);
        assert_eq!(p.progress, 42);
        assert_eq!(p.returned, 0);
        let done = sub_4673b0_upgrade(5, 0, 0);
        assert_eq!(done.progress, 100);
        assert_eq!(done.hook_826074, vec![0]);
        assert_eq!(done.hook_686040, 1);
        let stop = sub_4673b0_upgrade(7, 0, 0);
        assert_eq!(stop.returned, 10);
        assert_eq!(stop.hook_466D50, 1);
        let err = sub_4673b0_upgrade(9, 0, 0);
        assert_eq!(err.text, Sub4673b0Text::TransmissionError);
        assert_eq!(err.hook_481E40, Some(0));
    }

    #[test]
    fn retail_align_upgrade49_sub_468010_mask_color_and_wrap() {
        let out = sub_468010_upgrade("ABCD", 0, true, true, 14 << 16, 40, 100, true);
        assert_eq!(out.masked, "****");
        assert_eq!(out.restored, "ABCD");
        assert_eq!(out.color, 0x6634_F9D5);
        assert_eq!(out.wrap_word, 15);
        assert!(out.callbacks.is_empty());
        let low = sub_468010_upgrade("AB", 1, false, false, 0, 40, 10, false);
        assert_eq!(low.color, 0xFFFF_E440);
        assert_eq!(low.y_base, 16);
        let wrapped = sub_468010_upgrade("ABCDEFGHIJ", 0, false, false, 29 << 16, 20, 100, true);
        assert_eq!(wrapped.wrap_word, 0);
        assert!(wrapped.overflow_chars > 0);
    }

    #[test]
    fn retail_align_upgrade49_sub_4699e0_clip_and_children() {
        assert_eq!(sub_4699e0_leaf_action(0x10).0, Sub4699e0Leaf::ClipTree);
        let guarded = sub_4699e0_leaf_action(0x1);
        assert_eq!(guarded.0, Sub4699e0Leaf::Guarded);
        assert!(guarded.1 && guarded.2);
        assert_eq!(sub_4699e0_leaf_action(0).0, Sub4699e0Leaf::Direct);
        let all = sub_4699e0_children(4, 3, [0; 4], [0; 4], 0);
        assert_eq!(all, [true; 4]);
        let blocked = sub_4699e0_children(4, 3, [0xF; 4], [0xF; 4], 0xF);
        assert_eq!(blocked, [false; 4]);
        assert_eq!(sub_4699e0_children(2, 3, [0; 4], [0; 4], 0), [false; 4]);
    }

    #[test]
    fn retail_align_upgrade49_sub_470ef0_changed_modes() {
        let (ev, changed) = sub_470ef0_upgrade(0, 1, 3, 3, false);
        assert!(changed == false);
        assert_eq!(ev.iter().filter(|&&e| e == "492760").count(), 15);
        assert!(ev.contains(&"4216E0") && ev.contains(&"421550(0)"));
        let (ev2, _) = sub_470ef0_upgrade(1, 2, 3, 4, true);
        assert_eq!(ev2.iter().filter(|&&e| e == "492760").count(), 0);
        assert!(ev2.contains(&"4200A0(98,1)"));
        assert!(ev2.contains(&"421550(1)"));
        assert!(sub_470ef0_upgrade(2, 2, 1, 1, false).0.is_empty());
    }

    #[test]
    fn retail_align_upgrade49_sub_473d20_load_gate_and_free() {
        assert_eq!(sub_473d20_upgrade(9, 1, 16, 1).0, -1);
        assert_eq!(sub_473d20_upgrade(10, 1, 15, 1).0, -1);
        assert_eq!(sub_473d20_upgrade(10, 0, 0, 1).0, 1);
        let failed = sub_473d20_upgrade(10, 0, 0, 0);
        assert_eq!(failed.0, -1);
        assert_eq!(
            failed.1.iter().filter(|&&e| e.starts_with("free")).count(),
            2
        );
        let ok = sub_473d20_upgrade(10, 1, 16, 7);
        assert_eq!(ok.0, 7);
        assert!(ok.1.contains(&"473710") && ok.1.contains(&"4756E0"));
    }

    #[test]
    fn retail_align_upgrade49_sub_4747e0_clear_gates() {
        let row = Sub4747e0Row {
            enabled: true,
            has_flag1: true,
            category: 0,
            blocked: false,
        };
        assert_eq!(sub_4747e0_upgrade(0x11, &[row]), vec![(0, 0)]);
        let row_b = Sub4747e0Row {
            enabled: false,
            ..row
        };
        assert_eq!(sub_4747e0_upgrade(0x12, &[row_b]), vec![(0, 1)]);
        let blocked = Sub4747e0Row {
            blocked: true,
            ..row
        };
        assert_eq!(
            sub_4747e0_upgrade(0x11, &[blocked]),
            Vec::<(usize, u8)>::new()
        );
        let cat2 = Sub4747e0Row {
            category: 2,
            enabled: false,
            has_flag1: false,
            ..row
        };
        assert_eq!(sub_4747e0_upgrade(0x42, &[cat2]), vec![(0, 1)]);
        assert!(sub_4747e0_upgrade(0x8, &[row]).is_empty());
    }

    #[test]
    fn retail_align_upgrade49_sub_4764e0_property_string() {
        assert!(sub_4764e0_upgrade(0, true, 0, true).is_empty());
        assert_eq!(sub_4764e0_upgrade(1, true, -1, false), vec!["empty"]);
        assert_eq!(
            sub_4764e0_upgrade(1, false, 0, true),
            vec!["empty", "append_formatted_none"]
        );
        let full = sub_4764e0_upgrade(2, true, 0, true);
        assert_eq!(full.len(), 8);
        assert_eq!(full[0], "field17_number");
        assert_eq!(full[7], "final_value_or_none");
    }

    #[test]
    fn retail_align_upgrade49_sub_477950_blink_counter() {
        let mut c = 15;
        let ev = sub_477950_upgrade(true, false, true, &mut c);
        assert_eq!(c, 16);
        assert!(ev.contains(&"536A10_blink"));
        let mut c2 = 30;
        let ev2 = sub_477950_upgrade(true, false, true, &mut c2);
        assert_eq!(c2, 0);
        assert!(!ev2.contains(&"536A10_blink"));
        assert!(sub_477950_upgrade(true, true, true, &mut c).is_empty());
    }

    #[test]
    fn retail_align_upgrade49_sub_478780_guard_and_rows() {
        let mut held = 0;
        let (sel, ev) = sub_478780_upgrade(1, 18432, true, 100, 1000, 2, &mut held);
        assert_eq!(sel, 19);
        assert_eq!(held, 1);
        assert!(ev.contains(&"4EC710_up"));
        assert_eq!(ev.iter().filter(|&&e| e == "477950").count(), 2);
        assert_eq!(ev.iter().filter(|&&e| e == "477950_second").count(), 2);
        let (_, ev2) = sub_478780_upgrade(1, 19712, false, 0, 10, 1, &mut held);
        assert!(!ev2.contains(&"4EC710_down"));
        sub_478780_upgrade(0, 0, false, 0, 10, 0, &mut held);
        assert_eq!(held, 0);
    }

    #[test]
    fn retail_align_upgrade49_sub_479170_keys() {
        assert_eq!(sub_479170_upgrade(19200, 20, true).0, 1);
        assert_eq!(sub_479170_upgrade(19712, 18, true).0, 37);
        assert_eq!(sub_479170_upgrade(20480, 38, true).0, 38);
        assert_eq!(sub_479170_upgrade(18432, 0, true).0, 0);
        let activate = sub_479170_upgrade(13, 17, false);
        assert_eq!(activate.0, 17);
        assert!(activate.1.contains(&"479E60"));
        assert!(sub_479170_upgrade(27, 4, false).1.contains(&"clear_active"));
    }

    #[test]
    fn retail_align_upgrade49_sub_480c70_no_color_leak() {
        let out = sub_480c70_upgrade(&[(true, true, false), (false, false, false)]);
        assert_eq!(out[0], (0x00FF_FFFF, 0xFF00_0040));
        assert_eq!(out[1], (0x0034_F9D5, 0x0034_F9D5));
        let enhanced = sub_480c70_upgrade(&[(true, false, true), (false, true, false)]);
        assert_eq!(enhanced[0].0, 0x00FF_FFFF);
        assert_eq!(enhanced[1], (0x0134_F9D5, 0xFF00_0040));
    }

    #[test]
    fn retail_align_upgrade49_sub_482df0_state_and_geometry() {
        let s = sub_482df0_upgrade(99, 10, 100.0, 50.0, 20, 20, 0.5);
        assert_eq!(s.index, 9);
        assert_eq!(s.vertical_origin, (100.0 - 10.0 + 15.0) as i32);
        assert_eq!(
            s.horizontal_origin,
            (30.0 * 9.0 + 50.0 - 10.0 + 35.0) as i32
        );
        assert_eq!(s.kind, 4);
        assert!(s.active && s.selected_entry == -1);
        assert_eq!(s.corners, [40.0, 90.0, 110.0, 60.0]);
        assert_eq!(
            sub_482df0_upgrade(-3, 10, 100.0, 50.0, 20, 20, 0.5).index,
            0
        );
    }

    #[test]
    fn retail_align_upgrade49_sub_483270_scroll_state() {
        let (c, t, ev) = sub_483270_upgrade(2, 5, 5, 0);
        assert_eq!((c, t), (4, 0));
        assert!(ev.contains(&"scroll"));
        let (c2, t2, ev2) = sub_483270_upgrade(4, 5, 1, 0);
        assert_eq!(c2, 4);
        assert_eq!(t2, 0);
        assert!(!ev2.contains(&"42E0F0"));
        let (c3, t3, ev3) = sub_483270_upgrade(2, 5, 1, 3);
        assert_eq!((c3, t3), (3, 3));
        assert!(!ev3.contains(&"42E0F0"));
    }

    #[test]
    fn retail_align_upgrade49_sub_483a20_state() {
        let s = sub_483a20_upgrade(5, 3, 2);
        assert_eq!((s.count_limit, s.tab, s.first, s.last), (3, 2, 3, 5));
        assert_eq!(s.kind, 5);
        assert!(s.active && s.cursor == 3 && s.base_row == 0 && s.selected == 0);
        let s2 = sub_483a20_upgrade(5, 3, 9);
        assert_eq!((s2.count_limit, s2.tab, s2.first, s2.last), (3, 5, 0, 4));
    }

    #[test]
    fn retail_align_upgrade49_sub_483f80_edit_state() {
        let mut b = vec![b'a', b'b'];
        assert_eq!(sub_483f80_upgrade(8, &mut b, true, 4), vec!["char_removed"]);
        assert_eq!(b, vec![b'a']);
        assert_eq!(sub_483f80_upgrade(65, &mut b, true, 2), vec!["append"]);
        assert!(b.is_empty() || b.len() <= 2);
        assert_eq!(sub_483f80_upgrade(27, &mut b, true, 4), vec!["clear"]);
        assert_eq!(sub_483f80_upgrade(13, &mut b, true, 4), vec!["activate"]);
        assert_eq!(
            sub_483f80_upgrade(0x4800, &mut b, true, 4),
            vec!["navigation_key"]
        );
    }

    #[test]
    fn retail_align_upgrade49_sub_48a170_tail_callbacks() {
        let ev = sub_48a170_upgrade(false, 0, false, true);
        assert_eq!(
            ev,
            vec!["5374F0", "489DC0", "488C00", "488C40", "5374F0_pair"]
        );
        let ev2 = sub_48a170_upgrade(false, 0x7f, false, false);
        assert!(ev2.is_empty());
        let ev3 = sub_48a170_upgrade(true, 0x7f, false, false);
        assert_eq!(ev3, vec!["4881B0(1)", "4881B0(0)"]);
    }

    #[test]
    fn retail_align_upgrade49_sub_48b890_globals() {
        let mut v = vec![0i32; 24];
        v[22] = 4;
        v[4] = 1;
        v[20] = 2;
        v[5] = 1;
        v[23] = 7;
        v[21] = 8;
        let s = sub_48b890_upgrade(false, &v, false, false);
        assert_eq!(s.indices, [5, 3, 8, 9]);
        assert_eq!(s.field_word, [0, 0]);
        let s2 = sub_48b890_upgrade(true, &v, true, true);
        assert_eq!(s2.indices[0], 0);
        assert!(s2.mode3);
    }

    #[test]
    fn retail_align_upgrade49_sub_48c800_selectors() {
        let v = [0, 0, 1, 3, 0, 0, 0, 0, 0, 2];
        let (flags, controls) = sub_48c800_upgrade(&v, true);
        assert_eq!(flags, [true, false, false, false, false, true]);
        assert!(controls[0] && !controls[1] && !controls[2] && controls[3]);
        let (_, hidden) = sub_48c800_upgrade(&v, false);
        assert_eq!(hidden, [false; 4]);
    }

    #[test]
    fn retail_align_upgrade49_sub_48eba0_table_stride() {
        assert_eq!(sub_48eba0_upgrade(2, 1, 2, false), (8, 70, true));
        assert_eq!(sub_48eba0_upgrade(6, 3, 0, false), (0, 210, false));
        assert_eq!(sub_48eba0_upgrade(6, 3, 0, true), (0, 210, true));
        assert_eq!(sub_48eba0_upgrade(5, 1, 1, true), (4, 70, false));
    }

    #[test]
    fn retail_align_upgrade49_sub_48f190_pages() {
        let pages = vec!["Options".to_string()];
        let (ev, code) = sub_48f190_upgrade(true, &pages, "options", false);
        assert_eq!(code, 2);
        assert!(ev.contains(&"reset_table") && ev.contains(&"duplicate_page"));
        let (ev2, code2) = sub_48f190_upgrade(false, &pages, "NextMenu", true);
        assert_eq!(code2, 3);
        assert!(ev2.contains(&"append_next_menu"));
        assert_eq!(sub_48f190_upgrade(false, &pages, "NextMenu", false).1, 0);
    }

    #[test]
    fn retail_align_upgrade49_sub_4927b0_loop_state() {
        assert_eq!(sub_4927b0_upgrade(6, false, false), (false, 6, 0, 5));
        assert_eq!(sub_4927b0_upgrade(9, false, false), (true, 9, 0, 5));
        assert_eq!(sub_4927b0_upgrade(3, true, false), (true, 11, 0, 5));
        assert_eq!(sub_4927b0_upgrade(3, true, true), (true, 3, 0, 5));
        assert_eq!(sub_4927b0_upgrade(18, false, false).0, true);
    }

    #[test]
    fn retail_align_upgrade49_sub_493490_snapshots_and_mask() {
        let s = sub_493490_upgrade(0, 2, 5, -1, -1, 0, 6);
        assert_eq!(s.mask, 0xFF);
        assert_eq!(s.count, 5);
        assert_eq!(s.snapshot_voice, Some((0, 0)));
        assert_eq!(s.snapshot_mode, Some(0));
        assert!(s.flag_7c3cd8);
        assert_eq!(s.calls, vec![(6, 1)]);
        let m1 = sub_493490_upgrade(1, 2, 5, 3, 2, 0, 6);
        assert_eq!(m1.mask, 0x7F);
        assert!(m1.snapshot_voice.is_none());
        let m4 = sub_493490_upgrade(4, 2, 5, 3, 2, 1, 0xA00002);
        assert_eq!(m4.mask, 0x7F);
        assert!(m4.calls.iter().any(|&(a, b)| a == 0xA00002 && b == 1));
    }

    #[test]
    fn retail_align_upgrade49_sub_495210_and_4959e0_callbacks() {
        let (rows, ret, ev) = sub_495210_upgrade(0, 0, 0, false, false);
        assert_eq!((rows, ret), (4, 2));
        assert!(ev.contains(&"callback:495140"));
        let (r2, _, _) = sub_495210_upgrade(0, 1, 0, false, false);
        assert_eq!(r2, 3);
        let (callbacks, ev2) = sub_4959e0_upgrade(0);
        assert_eq!(callbacks, vec![495_210, 495_810]);
        assert!(ev2.contains(&"title_assembly"));
        assert!(sub_4959e0_upgrade(2).0.is_empty());
    }

    #[test]
    fn retail_align_upgrade49_sub_497500_apply_and_clear() {
        let mut table = vec![0i32; 30];
        table[25] = 101;
        table[26] = 202;
        let (apply, pos, ev) = sub_497500_upgrade(1, 0, -1, 2, &table);
        assert!(apply && pos == Some((101, 202)));
        assert!(ev.contains(&"byte_72AF50=0"));
        let (no, none, _) = sub_497500_upgrade(1, 0, 2, 9, &table);
        assert!(!no && none.is_none());
    }

    #[test]
    fn retail_align_upgrade49_sub_499c20_and_49c010() {
        let (a, b, cbs) = sub_499c20_upgrade(0);
        assert_eq!(b, 680);
        assert!(a == 3 || a == 0);
        assert!(cbs.contains(&497_900) && cbs.contains(&497_810));
        let (run, flags, min, rec, w796) =
            sub_49c010_upgrade(false, false, true, 100, 200, &[0, 500, 0, 300, 700], 4);
        assert!(run);
        assert_eq!(flags, 2);
        assert_eq!(min, 300);
        assert!(rec && w796);
        let (_, _, _, _, false_w) =
            sub_49c010_upgrade(false, false, false, 100, 200, &[0, 500, 0, 300, 700], 2);
        assert!(!false_w);
    }

    #[test]
    fn retail_align_upgrade49_sub_49e0b0_guides_and_glyphs() {
        let (ratio, guide, widths) = sub_49e0b0_upgrade(10, 0, 10.0, 20, 30, |i| i + 2);
        assert!((ratio - 1.0 / 3.0).abs() < 1e-5);
        assert_eq!(guide.len(), 15);
        assert_eq!(widths.len(), 15);
        assert_eq!(widths[0], 2);
        assert_eq!(widths[14], 16);
        let guide2 = crate::retail_align_batch217::sub_49e0b0_guide_points(ratio);
        assert_eq!(guide, guide2);
    }

    #[test]
    fn retail_align_upgrade49_sub_4a3810_laps() {
        let mut laps = vec![5, 5, 7];
        let (bonus, _) = sub_4a3810_upgrade(&mut laps);
        assert_eq!(bonus, vec![180, 300, 360]);
        assert_eq!(laps, vec![3, 5, 6]);
        let mut single = vec![9];
        assert_eq!(sub_4a3810_upgrade(&mut single).0, vec![60]);
    }

    #[test]
    fn retail_align_upgrade49_sub_4ab8c0_gate() {
        let (late, ev) = sub_4ab8c0_upgrade(true, true, false, false, false);
        assert!(late && ev.is_empty());
        assert!(sub_4ab8c0_upgrade(false, false, true, false, false).0);
        assert!(sub_4ab8c0_upgrade(false, false, true, true, true).0);
        let (allowed, ev2) = sub_4ab8c0_upgrade(false, false, true, true, false);
        assert!(!allowed && ev2.contains(&"480190"));
    }

    #[test]
    fn retail_align_upgrade49_sub_4acc60_metrics() {
        let (y, h, shift, ev) = sub_4acc60_upgrade(100, 50, 1000, 100, 130, true, false);
        assert_eq!(y, (48, 72));
        assert_eq!((h, shift), (158, 145));
        assert!(ev.contains(&"row_text"));
        let (_, _, shift2, ev2) = sub_4acc60_upgrade(100, 50, 0, 100, 130, false, true);
        assert_eq!(shift2, 115);
        assert!(ev2.contains(&"header_measure"));
    }

    #[test]
    fn retail_align_upgrade49_sub_4ad830_names() {
        use crate::retail_align_batch217::CarNameFlags4ad830;
        let op = CarNameFlags4ad830 {
            is_opcars: true,
            ..Default::default()
        };
        let rows = vec![
            (7, op, -1, false, false),
            (4, op, -1, false, false),
            (
                3,
                CarNameFlags4ad830 {
                    is_car2: true,
                    ..Default::default()
                },
                -1,
                false,
                false,
            ),
            (
                1,
                CarNameFlags4ad830 {
                    is_owned: true,
                    ..Default::default()
                },
                12,
                false,
                false,
            ),
        ];
        let out = sub_4ad830_upgrade(&rows, true);
        assert_eq!(out, vec![Some(2), None, Some(3), Some(12)]);
        let label = crate::retail_align_batch217::sub_4ad830_track_label("UK", 2, "A");
        assert_eq!(label, "UK (2 A)");
    }

    #[test]
    fn retail_align_upgrade49_sub_4adc30_4b0080_palette() {
        assert_eq!(sub_4adc30_upgrade(0, 3, true, false, true, 77).0, 35);
        assert_eq!(sub_4adc30_upgrade(0, 3, false, false, false, 77).1, 77);
        assert_eq!(sub_4adc30_upgrade(1, 3, true, true, true, 77).0, 15);
        assert_eq!(sub_4b0080_upgrade(0, 3, true, false, 0x10).1, 140);
        assert_eq!(sub_4b0080_upgrade(1, 3, true, true, 0).1, 226);
        assert_eq!(sub_4b0080_upgrade(0, 3, false, false, 0x10).0, 15);
    }

    #[test]
    fn retail_align_upgrade49_sub_4ae8f0_window() {
        let (c, t, b, ev) = sub_4ae8f0_upgrade(5, 2, 5, 10, 1, 5);
        assert_eq!((c, t, b), (6, 3, 6));
        assert!(ev.contains(&"scrollbar"));
        let (c2, t2, b2, ev2) = sub_4ae8f0_upgrade(2, 0, 4, 10, -1, 5);
        assert_eq!((c2, t2, b2), (1, 0, 4));
        assert!(!ev2.contains(&"scrollbar"));
    }

    #[test]
    fn retail_align_upgrade49_sub_4af7a0_cursor() {
        let (s, ev) = sub_4af7a0_upgrade(2, 0, 4, 10, Some(3), None, 55);
        assert_eq!(s.cursor, 3);
        assert_eq!(s.dword_7419f8, 55);
        assert_eq!(s.dword_7419fc, 10);
        assert!(ev.contains(&"click"));
        let (s2, ev2) = sub_4af7a0_upgrade(2, 0, 4, 10, Some(2), None, 55);
        assert_eq!(s2.cursor, 2);
        assert!(!ev2.contains(&"click"));
        let (s3, ev3) = sub_4af7a0_upgrade(0, 0, 4, 10, None, Some(true), 99);
        assert_eq!(s3.cursor, 1);
        assert!(ev3.contains(&"step"));
    }

    #[test]
    fn retail_align_upgrade49_sub_4b1ba0_grid() {
        let (flat, other) = sub_4b1ba0_upgrade(10.0, 20.0, 0.5, 100.0, 200.0, true);
        assert_eq!(flat.len(), 4);
        assert_ne!(flat, other);
        let expected =
            crate::retail_align_batch258::sub_4b1ba0_cell_quad(10.0, 20.0, 0.5, 100.0, 200.0, true);
        assert_eq!(flat, expected);
        assert_eq!(crate::retail_align_batch258::sub_4b1ba0_wrap(1280), -416);
    }

    #[test]
    fn retail_align_upgrade49_sub_4b4e30_and_4b5330() {
        let pts = [(10.5, 20.25), (3.2, -4.7), (30.9, 50.1), (-2.0, 7.0)];
        let (bounds, inv) = sub_4b4e30_upgrade(&pts, 2.0).unwrap();
        assert_eq!(bounds, [-4, -2, 32, 54]);
        assert_eq!(inv, 0.5);
        assert_eq!(sub_4b4e30_upgrade(&[], 0.0), None);
        assert_eq!(
            crate::retail_align_batch257::sub_4b4e30_safe_inv(0.0),
            65535.0
        );
        assert_eq!(
            sub_4b5330_upgrade(100, false, false, false, 0, false),
            Some(60)
        );
        assert_eq!(sub_4b5330_upgrade(100, true, true, false, 1, false), None);
        assert_eq!(
            sub_4b5330_upgrade(100, true, false, false, 1, false),
            Some(60)
        );
    }

    #[test]
    fn retail_align_upgrade49_sub_4b9540_dialog() {
        let (colors, r1, r2) = sub_4b9540_upgrade(0, 0, false, false, 100, 50, 200, 40);
        assert_eq!(colors, (0xFF34_F9D5, 0x00FF_FFFF));
        assert_eq!(r1, [116, 52, 284, 88]);
        assert_eq!(r2, [101, 52, 299, 88]);
        let (alt, _, _) = sub_4b9540_upgrade(0, 0, false, true, 0, 0, 1, 1);
        assert_eq!(alt.0, 0xFFFF_FFFF);
        let (flag, _, _) = sub_4b9540_upgrade(1, 0, false, false, 0, 0, 1, 1);
        assert_eq!(flag.0, 0xFF90_8080);
    }
}
