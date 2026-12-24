//! Alignment batch 177: retail 4.50 helpers in `0x00480000..0x00500000`.
//!
//! Each item restates one Hex-Rays function from `re/decompiled/all/` as a
//! deterministic, safe Rust helper. The tests pin decompiler literals and the
//! float bit patterns that the original code compares directly.
#![allow(dead_code)]

// ---------------------------------------------------------------------------
// 0x0048xxxx
// ---------------------------------------------------------------------------

/// `sub_4800E0` (`0x004800E0`): clear the fixed-size object via `memset(this, 0)`.
pub fn sub_4800e0_zero(bytes: &mut [u8]) {
    bytes.fill(0);
}

/// Layout selection table used by `sub_487840` / `sub_4878F0` / `sub_487A50`.
/// The original arrays use a 69-dword row stride; this is the selected-column
/// view of those rows.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SelectionTable {
    /// `dword_7C3D20`.
    pub selected: i32,
    /// `dword_727524`.
    pub count: i32,
    /// `dword_727528[69 * i]`.
    pub keys: Vec<i32>,
    /// `dword_72752C[69 * i]`.
    pub secondary: Vec<i32>,
    /// `dword_727534[69 * i]`.
    pub tertiary: Vec<i32>,
    /// `dword_7C3D24`.
    pub selected_secondary: i32,
    /// `dword_7C3D28`.
    pub selected_tertiary: i32,
}

/// `sub_487840` (`0x00487840`): refresh the list and wrap the selection back
/// to row 0 when it fell off the end, then return the row key at column 0.
pub fn sub_487840_next_key(table: &mut SelectionTable) -> i32 {
    if table.count <= 0 {
        return 0;
    }
    if table.selected >= table.count || table.selected < 0 {
        table.selected = 0;
    }
    table.keys[table.selected as usize]
}

/// `sub_4878F0` (`0x004878F0`): search `dword_727528[69*i]` for `key`; when
/// found select that row and load columns 1 and 2 into `7C3D24` / `7C3D28`.
/// A miss falls back to row 0, exactly like the decompiled `LABEL_7` path.
pub fn sub_4878f0_select_by_key(table: &mut SelectionTable, key: i32) -> i32 {
    if table.count <= 0 {
        return 0;
    }
    let mut found: Option<usize> = None;
    for i in 0..table.count as usize {
        if table.keys[i] == key {
            found = Some(i);
            break;
        }
    }
    let index = found.unwrap_or(0);
    table.selected = index as i32;
    table.selected_secondary = table.secondary[index];
    let result = table.tertiary[index];
    table.selected_tertiary = result;
    result
}

/// `sub_487A50` (`0x00487A50`): reload the two selected columns from the row
/// currently held in `dword_7C3D20`.
pub fn sub_487a50_reload_selection(table: &mut SelectionTable) -> (i32, i32) {
    if table.count <= 0 {
        return (table.selected_secondary, table.selected_tertiary);
    }
    let mut index = table.selected as usize;
    if index >= table.count as usize {
        index = 0;
    }
    table.selected_secondary = table.secondary[index];
    table.selected_tertiary = table.tertiary[index];
    (table.selected_secondary, table.selected_tertiary)
}

/// Record size in dwords copied by `sub_494F10` (`0x44` bytes).
pub const SUB_494F10_RECORD_DWORDS: usize = 17;

/// `sub_494F10` (`0x00494F10`): allocate a queue slot and, only when
/// `tick & 3 == 0` and the record's first dword is non-zero, copy the record,
/// set `record[15] = record[0]` and `record[16] = tick`.
pub fn sub_494f10_try_record(
    tick: u32,
    payload: &[u32; SUB_494F10_RECORD_DWORDS],
) -> Option<[u32; SUB_494F10_RECORD_DWORDS]> {
    if payload[0] == 0 || tick & 3 != 0 {
        return None;
    }
    let mut record = *payload;
    record[15] = record[0];
    record[16] = tick;
    Some(record)
}

// ---------------------------------------------------------------------------
// 0x0049xxxx
// ---------------------------------------------------------------------------

/// Fields of a record read by the `sub_49A710` comparator.
#[derive(Debug, Clone, PartialEq)]
pub struct SortRecord {
    /// `+784` (dword).
    pub ordinal: i32,
    /// `+788` (f32).
    pub rating: f32,
    /// `+792` (i16).
    pub category: i16,
    /// `+796` (dword).
    pub score: i32,
    /// `+4`, compared against the global sort text in mode 2.
    pub name: String,
    /// `+15`, compared against the global sort text in mode 3.
    pub alt_name: String,
}

/// Column selected by `dword_72B408`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortField {
    /// `dword_72B408` is not 1..=7.
    Default,
    /// Modes 1 and 4: signed dword at `+784`.
    Ordinal,
    /// Mode 2: case-insensitive text at `+4`.
    Name,
    /// Mode 3: case-insensitive text at `+15`.
    AltName,
    /// Mode 5: f32 at `+788` (descending sign convention).
    Rating,
    /// Mode 6: i16 at `+792` (descending sign convention).
    Category,
    /// Mode 7: dword at `+796` (descending sign convention).
    Score,
}

/// Decode `dword_72B408` into the comparator's switch arm.
pub fn sub_49a710_field(mode: i32) -> SortField {
    match mode {
        1 | 4 => SortField::Ordinal,
        2 => SortField::Name,
        3 => SortField::AltName,
        5 => SortField::Rating,
        6 => SortField::Category,
        7 => SortField::Score,
        _ => SortField::Default,
    }
}

fn ascii_case_insensitive_cmp(a: &str, b: &str) -> i32 {
    let mut lhs = a.bytes().map(|c| c.to_ascii_lowercase());
    let mut rhs = b.bytes().map(|c| c.to_ascii_lowercase());
    loop {
        let x = lhs.next();
        let y = rhs.next();
        match (x, y) {
            (Some(c1), Some(c2)) if c1 != c2 => return i32::from(c1) - i32::from(c2),
            (Some(_), Some(_)) => {}
            (Some(c1), None) => return i32::from(c1),
            (None, Some(c2)) => return -i32::from(c2),
            (None, None) => return 0,
        }
    }
}

/// `sub_49A710` (`0x0049A710`): sort comparator. Modes 1/4 compare the signed
/// dword at `+784`; 2/3 use `stricmp_` against `+4`/`+15`; 5/6/7 compare the
/// f32/i16/dword at `+788`/`+792`/`+796` with the decompiled reversed sign
/// convention. Any zero result falls through to the `+784` comparison.
pub fn sub_49a710_compare(
    a: &SortRecord,
    b: &SortRecord,
    field: SortField,
    name_query: &str,
) -> i32 {
    let mut result = match field {
        SortField::Default => 0,
        SortField::Ordinal => {
            if a.ordinal < b.ordinal {
                -1
            } else if a.ordinal > b.ordinal {
                1
            } else {
                0
            }
        }
        SortField::Name => ascii_case_insensitive_cmp(name_query, &b.name),
        SortField::AltName => ascii_case_insensitive_cmp(name_query, &b.alt_name),
        SortField::Rating => {
            if a.rating < b.rating {
                1
            } else if a.rating > b.rating {
                -1
            } else {
                0
            }
        }
        SortField::Category => {
            if a.category < b.category {
                1
            } else if a.category > b.category {
                -1
            } else {
                0
            }
        }
        SortField::Score => {
            if a.score < b.score {
                1
            } else if a.score > b.score {
                -1
            } else {
                0
            }
        }
    };
    if result == 0 {
        if a.ordinal < b.ordinal {
            result = -1;
        } else if a.ordinal > b.ordinal {
            result = 1;
        } else {
            return 0;
        }
    }
    result
}

// ---------------------------------------------------------------------------
// 0x004Axxxx
// ---------------------------------------------------------------------------

/// State of the `cutout`/`cutout2`/`base`/`base2` scroll widgets touched by
/// `sub_4A2530`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CutoutAnimation {
    /// `dword_72B814`, only its low bit matters.
    pub parity: u32,
    /// X coordinates (`+12`) of `cutout` and `cutout2`.
    pub cutout_x: [i16; 2],
    /// X coordinates (`+12`) of `base` and `base2`.
    pub base_x: [i16; 2],
}

/// `sub_4A2530` (`0x004A2530`): advance both cutout widgets by +1 and wrap at
/// 640 (subtract 1280); every second call moves both base widgets by -1 and
/// wraps at -640 (the `byte + 13 += 5` adds 1280 to the i16 X).
pub fn sub_4a2530_step(anim: &mut CutoutAnimation) {
    for x in &mut anim.cutout_x {
        let moved = i32::from(*x) + 1;
        *x = if moved >= 640 {
            (moved - 1280) as i16
        } else {
            moved as i16
        };
    }
    anim.parity = (anim.parity + 1) % 2;
    if anim.parity == 0 {
        for x in &mut anim.base_x {
            let moved = i32::from(*x) - 1;
            *x = if moved <= -640 {
                (moved + 1280) as i16
            } else {
                moved as i16
            };
        }
    }
}

/// One car row read by `sub_4A49B0`. Group ids are the first argument of the
/// `sub_4A5850(group, index)` accessor in the decompilation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GridCar {
    pub group: u8,
    /// Signed byte at `+504`.
    pub flag_504: i8,
    /// Dword at `+560` (advances by 60 + one per assigned car).
    pub field_560: i32,
    /// Dword at `+676` (1-based rank for group 0).
    pub field_676: i32,
    /// Dword at `+684` (set to 2 for negative `flag_504` in two-player mode).
    pub field_684: i32,
}

/// `sub_4A49B0` (`0x004A49B0`): in two-player mode mark group-0 cars with a
/// negative `+504` byte; then number group-2 and group-4 slots from the first
/// group-0 car's `+560` plus 60; finally rank group-0 cars 1.. in order.
pub fn sub_4a49b0_assign_grid(cars: &mut [GridCar], two_player: bool) -> i32 {
    let group0: Vec<usize> = cars
        .iter()
        .enumerate()
        .filter(|(_, c)| c.group == 0)
        .map(|(i, _)| i)
        .collect();
    let group2: Vec<usize> = cars
        .iter()
        .enumerate()
        .filter(|(_, c)| c.group == 2)
        .map(|(i, _)| i)
        .collect();
    let group4: Vec<usize> = cars
        .iter()
        .enumerate()
        .filter(|(_, c)| c.group == 4)
        .map(|(i, _)| i)
        .collect();

    if two_player {
        for &i in &group0 {
            if cars[i].flag_504 < 0 {
                cars[i].field_684 = 2;
            }
        }
    }
    if let Some(&first) = group0.first() {
        let mut cursor = cars[first].field_560 + 60;
        for &i in group2.iter().chain(group4.iter()) {
            cursor += 1;
            cars[i].field_560 = cursor;
        }
    }
    for (rank, &i) in group0.iter().enumerate() {
        cars[i].field_676 = rank as i32 + 1;
    }
    cars.len() as i32
}

/// `sub_4A4D10` (`0x004A4D10`): find `target` in the group-0 list; on a hit
/// return the dword at `dword_5B88C8[8 * mode_row + i]`, where `mode_row` is
/// `dword_7C4C9C` when it is 1 or 2 and zero otherwise.
pub fn sub_4a4d10_lookup(
    target: u32,
    ids: &[u32],
    table: &[i32],
    mode: i32,
) -> Option<(usize, i32)> {
    let row = if mode == 1 || mode == 2 {
        mode as usize
    } else {
        0
    };
    for (i, id) in ids.iter().enumerate() {
        if *id == target {
            let index = 8 * row + i;
            return Some((index, table[index]));
        }
    }
    None
}

/// Slider key-navigation registers used by `sub_4A5EA0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SliderState {
    /// Word at `+102` (the high word of the dword at `+100`).
    pub current: i16,
    /// Word at `+94` (the high word of the dword at `+92`).
    pub maximum: i16,
    /// Word at `+100` (one page step).
    pub page: i16,
}

fn slider_clamp_current(state: &mut SliderState) {
    if state.current < 0 {
        state.current = 0;
    }
    let limit = i32::from(state.maximum) - i32::from(state.page);
    if i32::from(state.current) > limit {
        state.current = limit as i16;
    }
}

/// `sub_4A5EA0` (`0x004A5EA0`): slider key handling. Keys 13 (repeat),
/// 18432, 20480, 18176, 20224, 18688 and 20736 change `current`; handled keys
/// return 2 and unknown keys return 0. The key-13 branch only acts when the
/// repeat predicate (`sub_4EC990`) is true.
pub fn sub_4a5ea0_slider_key(state: &mut SliderState, key: u16, repeat_active: bool) -> i32 {
    match key {
        13 => {
            if !repeat_active {
                return 0;
            }
            state.current = state.current.saturating_sub(1);
            if state.current < 0 {
                state.current = 0;
            }
            2
        }
        18432 => {
            state.current = state.current.saturating_sub(1);
            if state.current < 0 {
                state.current = 0;
            }
            2
        }
        20480 => {
            state.current = state.current.saturating_add(1);
            slider_clamp_current(state);
            2
        }
        18176 => {
            state.current = 0;
            2
        }
        20224 => {
            state.current = (i32::from(state.maximum) - i32::from(state.page)) as i16;
            2
        }
        18688 => {
            state.current = state.current.saturating_sub(state.page);
            if state.current < 0 {
                state.current = 0;
            }
            2
        }
        20736 => {
            state.current = state.current.saturating_add(state.page);
            slider_clamp_current(state);
            2
        }
        _ => 0,
    }
}

/// Dropdown sliding state used by `sub_4A7470`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DropdownSlideState {
    /// Word at `+12`.
    pub x: i16,
    /// Word at `+14`.
    pub y: i16,
    /// Word at `+96` (previous Y).
    pub previous_y: i16,
    /// Word at `+122` (open flag).
    pub open: i16,
    /// Word at `+40` (open animation offset).
    pub open_offset: i16,
    /// Word at `+42` (base X).
    pub anchor_x: i16,
}

/// `sub_4A7470` (`0x004A7470`): slide a dropdown toward the x/y table entry.
/// While open, grow `open_offset` by 12 toward `min(214 - anchor_x, xs[idx])`
/// and set `x = anchor_x + open_offset`; while closing, pull `x` toward
/// `xs[idx] + 140` by 12. The trailing `sub_4A7A60` relayout is not modelled.
pub fn sub_4a7470_slide(state: &mut DropdownSlideState, index: usize, xs: &[i16], ys: &[i16]) {
    let target_x = xs[index];
    state.y = ys[index];
    if state.previous_y != state.y {
        state.previous_y = state.y;
        state.x = target_x + 140;
    }
    if state.open != 0 {
        let mut limit = 214 - i32::from(state.anchor_x);
        if limit < i32::from(target_x) {
            limit = i32::from(target_x);
        }
        if i32::from(state.open_offset) < limit {
            state.open_offset += 12;
            if i32::from(state.open_offset) > limit {
                state.open_offset = limit as i16;
            }
            state.x = state.anchor_x + state.open_offset;
        }
    } else {
        let limit = target_x + 140;
        if state.x > limit {
            state.x -= 12;
            if state.x < limit {
                state.x = limit;
            }
        }
    }
}

/// Text edit field driven by `sub_4A8B40`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextEditState {
    /// Word at `+92`: 0 = display, 1 = editing.
    pub editing: bool,
    /// Text buffer at `+100` (NUL-terminated in the original).
    pub text: String,
    /// Optional saved text at `+96`.
    pub original: Option<String>,
    /// Word at `+104`: total buffer capacity including the terminator.
    pub capacity: usize,
    /// Byte at `+8`; bit 5 marks the active edit.
    pub flags: u8,
    /// True when `+108` holds a completion callback.
    pub has_callback: bool,
    /// Number of times the completion callback would have run.
    pub commits: u32,
}

/// `sub_4A8B40` (`0x004A8B40`): text-field keyboard handler. Enter starts and
/// commits editing, Escape cancels, 8 and 21248 remove the last character and
/// everything else appends `(key & 0xff)` while `capacity > len`. Handled
/// keys return 2; ignored keys return 0.
pub fn sub_4a8b40_text_key(state: &mut TextEditState, key: u16, text_pointer_present: bool) -> i32 {
    if state.editing {
        match key {
            13 => {
                state.editing = false;
                if state.has_callback {
                    state.commits += 1;
                }
                state.flags &= !0x20;
                2
            }
            27 => {
                state.editing = false;
                state.flags &= !0x20;
                2
            }
            8 | 21248 => {
                state.text.pop();
                2
            }
            _ => {
                if state.capacity > state.text.len() {
                    state.text.push((key & 0xff) as u8 as char);
                }
                2
            }
        }
    } else if key == 13 && text_pointer_present {
        state.editing = true;
        if let Some(original) = &state.original {
            state.text = original.clone();
        } else {
            state.text.clear();
        }
        let max_len = state.capacity.saturating_sub(1);
        if state.text.len() > max_len {
            state.text.truncate(max_len);
        }
        state.flags |= 0x20;
        2
    } else {
        0
    }
}

/// Integer edit field driven by `sub_4A9110`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IntEditState {
    /// Word at `+92`.
    pub editing: bool,
    /// Text buffer at `+116`.
    pub text: String,
    /// Byte at `+8`.
    pub flags: u8,
    /// Destination byte (`+108`).
    pub value: u8,
    /// Byte at `+95`.
    pub min: u8,
    /// Byte at `+96`.
    pub max: u8,
    /// Byte at `+94`: enable the min/max check.
    pub enforce_range: bool,
    /// True when `+108` (the destination pointer) is non-null.
    pub has_target: bool,
    /// True when `+124` (completion callback) is non-null.
    pub has_callback: bool,
    /// Calls to the completion callback.
    pub accepted: u32,
    /// Rejected values that would show the min/max dialog.
    pub rejected: u32,
    /// Escape presses that would call the cancel callback.
    pub cancelled: u32,
    /// Keys forwarded to the shared text edit helper (`sub_4A8160`).
    pub forwarded_edits: u32,
}

/// `sub_4A9110` (`0x004A9110`): numeric input field. Enter in display mode
/// starts editing; Enter while editing parses `%d`, checks `[+95, +96]` when
/// `+94 == 1`, writes the byte to `+108` and fires `+124`. Escape cancels and
/// also fires `+124`; other edit keys are forwarded to `sub_4A8160`.
pub fn sub_4a9110_int_key(state: &mut IntEditState, key: u16) -> i32 {
    if !state.editing {
        if key == 13 && state.has_target {
            state.editing = true;
            state.text.clear();
            state.flags |= 0x20;
            return 2;
        }
        return 0;
    }
    match key {
        13 => {
            state.editing = false;
            let parsed = state.text.trim().parse::<i32>();
            let mut accepted = false;
            if let Ok(raw) = parsed {
                let value = raw as u8;
                let out_of_range = state.enforce_range && (value < state.min || value > state.max);
                if out_of_range {
                    state.rejected += 1;
                } else {
                    state.value = value;
                    accepted = true;
                }
            }
            if accepted && state.has_callback {
                state.accepted += 1;
            }
            state.flags &= !0x20;
            2
        }
        27 => {
            state.editing = false;
            state.flags &= !0x20;
            if state.has_callback {
                state.cancelled += 1;
            }
            2
        }
        _ => {
            state.forwarded_edits += 1;
            2
        }
    }
}

/// Float edit field driven by `sub_4A96D0`.
#[derive(Debug, Clone, PartialEq)]
pub struct FloatEditState {
    /// Word at `+92`.
    pub editing: bool,
    /// Text buffer at `+128`.
    pub text: String,
    /// Byte at `+8`.
    pub flags: u8,
    /// Destination float (`+116`).
    pub value: f32,
    /// Float at `+96`.
    pub min: f32,
    /// Float at `+100`.
    pub max: f32,
    /// Byte at `+94`: enable the min/max check.
    pub enforce_range: bool,
    /// True when `+116` (the destination pointer) is non-null.
    pub has_target: bool,
    /// True when `+144` (completion callback) is non-null.
    pub has_callback: bool,
    /// Calls to the completion callback.
    pub accepted: u32,
    /// Rejected values that would show the min/max dialog.
    pub rejected: u32,
    /// Keys forwarded to the shared text edit helper (`sub_4A8160`).
    pub forwarded_edits: u32,
}

/// `sub_4A96D0` (`0x004A96D0`): floating point input field; parses `%f` on
/// Enter, applies the `[+96, +100]` check when `+94 == 1`, stores `+116` and
/// fires `+144`. Escape cancels editing without a callback.
pub fn sub_4a96d0_float_key(state: &mut FloatEditState, key: u16) -> i32 {
    if !state.editing {
        if key == 13 && state.has_target {
            state.editing = true;
            state.text.clear();
            state.flags |= 0x20;
            return 2;
        }
        return 0;
    }
    match key {
        13 => {
            state.editing = false;
            let parsed = state.text.trim().parse::<f32>();
            let mut accepted = false;
            if let Ok(value) = parsed {
                let out_of_range = state.enforce_range && (value < state.min || value > state.max);
                if out_of_range {
                    state.rejected += 1;
                } else {
                    state.value = value;
                    accepted = true;
                }
            }
            if accepted && state.has_callback {
                state.accepted += 1;
            }
            state.flags &= !0x20;
            2
        }
        27 => {
            state.editing = false;
            state.flags &= !0x20;
            2
        }
        _ => {
            state.forwarded_edits += 1;
            2
        }
    }
}

// ---------------------------------------------------------------------------
// 0x004Bxxxx
// ---------------------------------------------------------------------------

/// `sub_4B9390` (`0x004B9390`): clamp a normalized slider value to
/// `[0.0, 1.0]`. The following `sub_4B92C0` step rounding and the layout
/// updates in the same function are not modelled here.
pub fn sub_4b9390_clamp_fraction(value: f32) -> f32 {
    if value > 1.0 {
        1.0
    } else if value < 0.0 {
        0.0
    } else {
        value
    }
}

/// `sub_4B9450` (`0x004B9450`): turn a 0..max position into a 0..1 fraction.
/// A position above the maximum saturates to 1.0; the decompiled negative
/// branch passes an uninitialised register, so callers only use non-negative
/// positions (the test records the negative guard as 0.0).
pub fn sub_4b9450_fraction_from_position(position: i16, maximum: i16) -> f32 {
    if position < 0 {
        0.0
    } else if position <= maximum {
        f32::from(position) / f32::from(maximum)
    } else {
        1.0
    }
}

/// State of `sub_4BC400`: numeric sliders made from the two fields at
/// `+112` / `+116` and their step sizes `+100` / `+104`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SliderAdjustState {
    /// Word at `+200`; `0xFFFF` is the "enabled" sentinel.
    pub enabled_word: i16,
    /// Byte at `+8`; bit 0 disables the control.
    pub flags: u8,
    /// Float at `+96`; used directly as the step while in `(0.0, 1.0]`.
    pub current: f32,
    /// Float at `+100` (shift step).
    pub step_main: f32,
    /// Float at `+104` (normal step).
    pub step_alt: f32,
    /// Float at `+112`.
    pub value_112: f32,
    /// Float at `+116`.
    pub value_116: f32,
}

/// Result of `sub_4BC400`: `(handled_code, tail_call_args)`, where the tail
/// call is `sub_4BAE50(a1, value, index)` when `handled_code == 2`.
pub fn sub_4bc400_adjust(
    state: &mut SliderAdjustState,
    key: u16,
    shift_held: bool,
) -> (i32, Option<(u32, f32)>) {
    if state.enabled_word != -1 || state.flags & 1 != 0 || key < 0x4B00 {
        return (0, None);
    }
    let current = state.current;
    let pick = |fallback: f32| -> f32 {
        if current <= 0.0 || current > 1.0 {
            fallback
        } else {
            current
        }
    };
    match key {
        0x4B00 => {
            let (index, value) = if !shift_held {
                let step = pick(state.step_alt);
                state.value_116 -= step;
                if state.value_116 < 0.0 {
                    state.value_116 = 0.0;
                }
                (1u32, state.value_116)
            } else {
                let step = pick(state.step_main);
                state.value_112 -= step;
                if state.value_112 < 0.0 {
                    state.value_112 = 0.0;
                }
                (0u32, state.value_112)
            };
            (2, Some((index, value)))
        }
        19712 => {
            let (index, value) = if !shift_held {
                let step = pick(state.step_alt);
                state.value_116 += step;
                if state.value_116 > 1.0 {
                    state.value_116 = 1.0;
                }
                (1u32, state.value_116)
            } else {
                let step = pick(state.step_main);
                state.value_112 += step;
                if state.value_112 > 1.0 {
                    state.value_112 = 1.0;
                }
                (0u32, state.value_112)
            };
            (2, Some((index, value)))
        }
        _ => (0, None),
    }
}

/// Dispatch target of `sub_4BCA90` for a slider widget whose type word
/// (`+94`) is `kind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SliderDispatch {
    NumericSlider,
    OtherControl,
}

/// `sub_4BCA90` (`0x004BCA90`): `kind == 2` routes to `sub_4BC400`, every
/// other kind routes to `sub_4BA7A0`.
pub fn sub_4bca90_dispatch(kind: i16) -> SliderDispatch {
    if kind == 2 {
        SliderDispatch::NumericSlider
    } else {
        SliderDispatch::OtherControl
    }
}

/// `sub_4BCAF0` (`0x004BCAF0`): the same `kind == 2` test selects the
/// `sub_4BC660` draw path instead of `sub_4BA9C0`; the function always
/// returns 0.
pub fn sub_4bcaf0_draw_kind(kind: i16) -> SliderDispatch {
    sub_4bca90_dispatch(kind)
}

/// `sub_4BCCF0` (`0x004BCCF0`): set the colour register through
/// `sub_537820` and return its third argument unchanged.
pub fn sub_4bccf0_passthrough(a1: i32, a2: i32, a3: i32) -> i32 {
    let _ = (a1, a2);
    a3
}

/// `sub_4BCD50` (`0x004BCD50`): select row `(+162 >> 16)` in the 8-byte
/// record stride and pass the dwords at `+100`/`+104` plus `(+156 >> 16)` to
/// `sub_4BCCF0`; the original returns `a2`.
pub fn sub_4bcd50_select_and_call(
    field_156: i32,
    field_162: i32,
    rows: &[(i32, i32)],
    a2: i32,
) -> i32 {
    let row = (field_162 >> 16) as usize;
    let (first, second) = rows[row];
    let _ = (first, second, field_156 >> 16);
    sub_4bccf0_passthrough(first, second, field_156 >> 16);
    a2
}

/// `sub_4BCBB0` (`0x004BCBB0`): refresh the tab rows (`sub_4B8FC0`) and then
/// return the layout pass (`sub_4B8DE0`); the original returns whatever the
/// second helper returns.
pub fn sub_4bcbb0_layout_result(second_result: i32) -> i32 {
    second_result
}

// ---------------------------------------------------------------------------
// 0x004Cxxxx
// ---------------------------------------------------------------------------

/// All globals read or written by `sub_4CE870` (`0x004CE870`), which is a
/// pure state machine over these dwords.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CueState {
    pub dword_7c3dd8: i32,
    pub dword_7c3ddc: i32,
    pub dword_7c3e38: i32,
    pub dword_7c3e3c: i32,
    pub dword_7c3e2c: i32,
    pub dword_7c3dcc: i32,
    pub dword_7c3d6c: i32,
    pub dword_7c3d7c: i32,
    pub dword_7c3d78: i32,
    pub dword_7c3d74: i32,
    pub dword_7c3d70: i32,
    pub dword_7c3c10: i32,
    pub dword_7c3dc0: i32,
    pub dword_7c3db8: i32,
    pub dword_7c3de4: i32,
    pub dword_7c3e44: i32,
    pub dword_7c3d84: i32,
    pub dword_7c4bec: i32,
    pub dword_7c4cd4: i32,
}

fn sub_4ce870_finish(state: &mut CueState, result: i32) -> i32 {
    if state.dword_7c4cd4 != 0 && state.dword_7c4cd4 != 2 {
        state.dword_7c3de4 = 0;
        state.dword_7c3e44 = 0;
        state.dword_7c3d84 = 0;
        return 0;
    }
    result
}

/// `sub_4CE870` (`0x004CE870`): cue state update. With `a2 == 0` it either
/// arms the `bec == 1` path (writes 2 to both 2C/CC words) or clears the
/// 70/74 flags; with `a2 != 0` it arms 2C/CC to 4 when `result != 0` or
/// promotes the 78/7C flags and clears the transient words. The `7C4CD4`
/// guard at `LABEL_19` zeroes the 3E4/3E44/3D84 words and returns 0.
pub fn sub_4ce870_step(state: &mut CueState, result_in: i32, a2: i32) -> i32 {
    let mut result = result_in;
    if a2 == 0 {
        if state.dword_7c4bec == 1 {
            state.dword_7c3dd8 = 0;
            state.dword_7c3ddc = 0;
            state.dword_7c3e38 = 0;
            state.dword_7c3e3c = 0;
            state.dword_7c3e2c = 2;
            state.dword_7c3dcc = 2;
            return sub_4ce870_finish(state, result);
        }
        if state.dword_7c3d6c <= 1 {
            if state.dword_7c3d6c != 1 {
                state.dword_7c3d7c = 0;
                state.dword_7c3d78 = 0;
                return sub_4ce870_finish(state, result);
            }
        } else {
            state.dword_7c3d6c = 1;
        }
        result = 0;
        state.dword_7c3d74 = 0;
        state.dword_7c3d70 = 0;
        return sub_4ce870_finish(state, result);
    }
    if result != 0 {
        state.dword_7c3e2c = 4;
        state.dword_7c3dcc = 4;
    } else {
        result = state.dword_7c3d78;
        state.dword_7c3d6c = 3;
        if state.dword_7c3d78 != 0 {
            state.dword_7c3dc0 = if state.dword_7c3c10 != 0 { 2 } else { 0 };
            state.dword_7c3d70 = 1;
        }
        if state.dword_7c3d7c != 0 {
            result = 0;
            state.dword_7c3d74 = 1;
            state.dword_7c3db8 = 0;
        }
    }
    state.dword_7c3d7c = 0;
    state.dword_7c3dd8 = 0;
    state.dword_7c3ddc = 0;
    state.dword_7c3e38 = 0;
    state.dword_7c3e3c = 0;
    state.dword_7c3d78 = 0;
    sub_4ce870_finish(state, result)
}

// ---------------------------------------------------------------------------
// 0x004Fxxxx
// ---------------------------------------------------------------------------

/// `sub_4F34C0` (`0x004F34C0`): a pure classifier over the low-index set
/// `{4,5,8,9,12,13,16,17,20,21}`. A hit returns `value + 1`, anything else
/// returns `value` unchanged. The `a3 != 0` branch only formats a diagnostic
/// into a local buffer and does not affect the result.
pub fn sub_4f34c0_classify(index: u32, value: i32) -> i32 {
    let bump = index < 0xE
        && if index < 6 {
            index >= 4
        } else if index > 6 {
            if index < 0xA {
                index >= 8
            } else {
                index >= 0xC
            }
        } else {
            false
        };
    let bump = bump
        || (index > 0xE
            && index < 0x16
            && if index < 0x12 {
                index >= 0x10
            } else {
                index >= 0x14
            });
    if bump {
        value + 1
    } else {
        value
    }
}

/// `sub_4F0580` (`0x004F0580`): for each vertex copy the source point, apply
/// matrix `a6` when `flags & 4 == 0`, then always apply matrix `a7`. This
/// models the per-vertex 3x3 row-vector transform portion; the following
/// projection (`sub_5470E0`) and color mapping (`dword_5BD004` etc.) are not
/// modelled.
pub fn sub_4f0580_transform_vertices(
    points: &mut [[f32; 3]],
    flags: &[u8],
    matrix_a: &[f32; 9],
    matrix_b: &[f32; 9],
) {
    for i in 0..points.len() {
        let p = points[i];
        let transformed = if flags[i] & 4 == 0 {
            row_vector_mul(&p, matrix_a)
        } else {
            p
        };
        points[i] = row_vector_mul(&transformed, matrix_b);
    }
}

fn row_vector_mul(v: &[f32; 3], m: &[f32; 9]) -> [f32; 3] {
    [
        v[0] * m[0] + v[1] * m[3] + v[2] * m[6],
        v[0] * m[1] + v[1] * m[4] + v[2] * m[7],
        v[0] * m[2] + v[1] * m[5] + v[2] * m[8],
    ]
}

/// Words armed by `sub_4F1630` (`0x004F1630`): both the flag word and the
/// high word of `dword_826566` receive the value, and `82656A` gets -2.
pub const SUB_4F1630_FLAG: i16 = -2;

/// `sub_4F1630` (`0x004F1630`): arm the banner/session flags with the shared
/// value and the `-2` marker. Returns `(word_82650C, high_826566, word_82656A)`.
pub fn sub_4f1630_header(value: u16) -> (u16, u16, i16) {
    (value, value, SUB_4F1630_FLAG)
}

/// Arm record returned by `sub_4F16D0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BannerArm {
    pub mask: u32,
    pub word_82650c: u16,
    pub hi_826566: u16,
    pub lo_82656a: i16,
}

/// `sub_4F16D0` (`0x004F16D0`): `sub_4FB790(a2, 0x0FFFFFFF, a1)` plus the
/// fixed words `82650C = 1`, high `826566 = 1`, `82656A = 0`; returns the
/// success flag of the following `sub_4F15A0`.
pub fn sub_4f16d0_arm() -> BannerArm {
    BannerArm {
        mask: 0x0FFF_FFFF,
        word_82650c: 1,
        hi_826566: 1,
        lo_82656a: 0,
    }
}

/// `sub_4F16D0` return conversion (`sub_4F15A0() != 0`).
pub fn sub_4f16d0_started(helper_result: i32) -> bool {
    helper_result != 0
}

/// Action selected by `sub_4F22B0` / `sub_4F2320`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PauseAction {
    NoChange,
    SetPaused,
    NotifyThenSetPaused,
    ClearPaused,
    NotifyThenClearPaused,
}

/// `sub_4F22B0` (`0x004F22B0`): pause predicate. Only when the session words
/// are armed (`82650C != 0`, `82650E == 0`, `8244D4 == 0`, `826518 == 3`)
/// does it set `8244D4`; the notify call is added when `82651C != 2` and the
/// `823E1C[11 * index]` dword is non-zero (supplied as `table_entry_nonzero`).
pub fn sub_4f22b0_pause(
    word_82650c: u16,
    word_82650e: u16,
    dword_8244d4: i32,
    dword_826518: i32,
    dword_82651c: i32,
    table_entry_nonzero: bool,
) -> PauseAction {
    if word_82650c == 0 || word_82650e != 0 || dword_8244d4 != 0 || dword_826518 != 3 {
        return PauseAction::NoChange;
    }
    if dword_82651c != 2 && table_entry_nonzero {
        PauseAction::NotifyThenSetPaused
    } else {
        PauseAction::SetPaused
    }
}

/// `sub_4F2320` (`0x004F2320`): resume predicate. The same session gate as
/// `sub_4F22B0` but with `8244D4 != 0`; it either just clears `8244D4` or
/// notifies first under the same `82651C != 2 && table` condition.
pub fn sub_4f2320_resume(
    word_82650c: u16,
    word_82650e: u16,
    dword_8244d4: i32,
    dword_826518: i32,
    dword_82651c: i32,
    table_entry_nonzero: bool,
) -> PauseAction {
    if word_82650c == 0 || word_82650e != 0 || dword_8244d4 == 0 || dword_826518 != 3 {
        return PauseAction::NoChange;
    }
    if dword_82651c != 2 && table_entry_nonzero {
        PauseAction::NotifyThenClearPaused
    } else {
        PauseAction::ClearPaused
    }
}

/// Call plan produced by `sub_4F23A0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CleanupPlan {
    /// Number of non-zero entries among the seven `dword_826154[28 * i]`.
    pub loop_cleanups: u32,
    /// `sub_5571B0` from the `8244D4 != 0 && table` branch.
    pub notify_pause_clear: bool,
    /// `sub_5571D0` from the `82651C != 2 && table` branch.
    pub notify_pause_other: bool,
    /// Always true when the outer `826518 == 3` gate is open.
    pub clear_d4: bool,
}

/// `sub_4F23A0` (`0x004F23A0`): when `826518 == 3`, walk the seven
/// `dword_826154[28*i]` entries (calling `sub_4F2540` for each non-zero slot)
/// while `82651C != 2 && 82650C != 0`; conditionally notify pause and then
/// clear `8244D4`.
pub fn sub_4f23a0_plan(
    dword_826518: i32,
    dword_82651c: i32,
    word_82650c: u16,
    dword_8244d4: i32,
    loop_slots: &[bool; 7],
    table_entry_nonzero: bool,
) -> CleanupPlan {
    let mut plan = CleanupPlan::default();
    if dword_826518 != 3 {
        return plan;
    }
    if dword_82651c != 2 {
        if word_82650c != 0 {
            for &slot in loop_slots {
                if slot {
                    plan.loop_cleanups += 1;
                }
            }
            if dword_8244d4 != 0 && table_entry_nonzero {
                plan.notify_pause_clear = true;
            }
        }
        if table_entry_nonzero {
            plan.notify_pause_other = true;
        }
    }
    plan.clear_d4 = true;
    plan
}

/// `sub_4F3000` (`0x004F3000`): check whether a Winsock socket can be opened.
/// `GetSystemMetrics(63) & 1` (SM_CLEANBOOT) short-circuits true; otherwise
/// success needs `WSAStartup` and a valid socket.
pub fn sub_4f3000_probe(system_metrics_63: i32, wsa_startup_ok: bool, socket_valid: bool) -> bool {
    if system_metrics_63 & 1 != 0 {
        return true;
    }
    wsa_startup_ok && socket_valid
}

/// `sub_4F3070` (`0x004F3070`): validate the adapter enumeration result.
/// Return values below 8 are accepted only for 0, values above 8 only for
/// 603 (WSAECONNREFUSED); 8 itself is accepted. On success returns the count.
pub fn sub_4f3070_accept_count(api_ok: bool, enum_result: u32, count: u32) -> i32 {
    if !api_ok {
        return 0;
    }
    let accepted = enum_result < 8 && enum_result == 0
        || enum_result == 8
        || enum_result > 8 && enum_result == 603;
    if accepted {
        count as i32
    } else {
        0
    }
}

/// `sub_4F3490` (`0x004F3490`): release the loaded module when present and
/// free a 36-byte block (`sub_547C8C(v0, 36)`).
pub fn sub_4f3490_release(lib_present: bool) -> Option<u32> {
    if lib_present {
        Some(36)
    } else {
        None
    }
}

/// `sub_4F3D60` (`0x004F3D60`): when the byte at `+4` is set, feed the point
/// at `+164` and the dword at `+248` to the transform callback, store the
/// returned three floats at `+200` and the completion result at `+212`.
pub fn sub_4f3d60_update<F, G>(
    active: bool,
    input: [f32; 3],
    token: u32,
    transform: F,
    finish: G,
) -> Option<([f32; 3], i32)>
where
    F: FnOnce([f32; 3], u32) -> [f32; 3],
    G: FnOnce(u32) -> i32,
{
    if !active {
        return None;
    }
    let out = transform(input, token);
    Some((out, finish(token)))
}

/// `sub_4F63D0` (`0x004F63D0`): the final `sub_5470C0` call stores the length
/// of `(a1[2..4] - target[0..3])` into `+104`. Only that distance step is
/// modelled; the preceding `sub_4F4C00` / `sub_4F4D90` transforms are not.
pub fn sub_4f63d0_distance(position: [f32; 3], target: [f32; 3]) -> f32 {
    let dx = position[0] - target[0];
    let dy = position[1] - target[1];
    let dz = position[2] - target[2];
    (dx * dx + dy * dy + dz * dz).sqrt()
}

/// Literal bit value used by `sub_4F6DD0`: `0x37FBA882` = 3.0e-5f.
pub const SUB_4F6DD0_EPSILON_BITS: u32 = 939_239_554;

/// `sub_4F6DD0` (`0x004F6DD0`): sum the absolute values of three axis
/// deltas; if the sum's f32 bit pattern is below `0x37FBA882` (3.0e-5) the
/// function returns 0, otherwise it accumulates the sum into `*a5` and
/// returns 1. The later rotation helpers are not modelled.
pub fn sub_4f6dd0_accumulate_angles(a2: f32, a3: f32, a4: f32, accumulator: &mut f32) -> bool {
    let v16 = a2.abs();
    let v17 = a3.abs();
    let v18 = a4.abs();
    let sum = v16 + v17 + v18;
    if sum.to_bits() < SUB_4F6DD0_EPSILON_BITS {
        return false;
    }
    *accumulator += sum;
    true
}

/// `dbl_59A595` read from the retail image at `0x0059A595`: 0.015625.
pub const SUB_4F7040_APPROACH_RATE: f64 = 0.015625;

/// `sub_4F7040` (`0x004F7040`): for kinds 2 and 6 pull each component of a
/// 3-vector toward a target by `delta * 0.015625` using the double constant
/// `dbl_59A595`; other kinds delegate to `sub_4F7020`.
pub fn sub_4f7040_approach(kind: i32, current: [f32; 3], target: [f32; 3]) -> Option<[f32; 3]> {
    if kind != 2 && kind != 6 {
        return None;
    }
    let mut out = [0.0f32; 3];
    for i in 0..3 {
        let delta = f64::from(target[i]) - f64::from(current[i]);
        out[i] = (delta * SUB_4F7040_APPROACH_RATE + f64::from(current[i])) as f32;
    }
    Some(out)
}

/// `sub_4F7160` (`0x004F7160`): registry "play" detection. The key is opened,
/// the value is queried and compared with `"play"`; every failed step clears
/// `dword_5BD14C`.
pub fn sub_4f7160_validate(open_ok: bool, query_ok: bool, value_is_play: bool) -> bool {
    open_ok && query_ok && value_is_play
}

/// Byte payload written by `sub_4F7240` (`"play"` plus NUL, `cbData = 5`).
pub const SUB_4F7240_PLAY_PAYLOAD: [u8; 5] = [b'p', b'l', b'a', b'y', 0];

/// `sub_4F7240` (`0x004F7240`): write the 5-byte `"play"` value only when the
/// `dword_5BD14C` flag is set and the key opens successfully.
pub fn sub_4f7240_should_write(enabled: bool, open_ok: bool) -> bool {
    enabled && open_ok
}

/// `sub_4F7C50` (`0x004F7C50`): reset the two 16-bit callback flags and arm
/// the `5B3090..5B309A` word table to `[1,0,0,0,1,1]`; returns None when
/// `dword_825D6C` is clear. The subsequent callback registration is not
/// modelled.
pub fn sub_4f7c50_reset(active: bool) -> Option<([i16; 3], [i16; 6])> {
    if !active {
        return None;
    }
    Some(([0, 0, 0], [1, 0, 0, 0, 1, 1]))
}

/// Key table produced by `sub_4F7CE0` (`0x004F7CE0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CapabilityPlan {
    /// Words at `5B462E, 5B4632, 5B4638, 5B463C` when the plan writes them.
    pub words: Option<[i16; 4]>,
    pub return_value: i32,
    pub dword_825db4: bool,
    pub dword_825db0: bool,
    pub dword_825dac: bool,
}

/// `sub_4F7CE0` (`0x004F7CE0`): run four early capability probes (non-zero
/// returns immediately), latch probes 0x505380/0x5053A0 into `825DB4` /
/// `825DB0`, then select keys `[729,730,731,732]` for probe 0x5053C0 or a
/// prior `825DAC`, else keys `[733,734,735,736]` for 0x5053A0 and return 734.
pub fn sub_4f7ce0_plan(
    p320: i32,
    p340: i32,
    p360: i32,
    p3e0: i32,
    p380: bool,
    p3a0: bool,
    p3c0: bool,
    dac_prior: bool,
) -> CapabilityPlan {
    let mut plan = CapabilityPlan {
        words: None,
        return_value: 0,
        dword_825db4: false,
        dword_825db0: false,
        dword_825dac: false,
    };
    for early in [p320, p340, p360, p3e0] {
        if early != 0 {
            plan.return_value = early;
            return plan;
        }
    }
    plan.dword_825db4 = p380;
    plan.dword_825db0 = p3a0;
    if p3c0 {
        plan.dword_825dac = true;
        plan.words = Some([729, 730, 731, 732]);
        plan.return_value = i32::from(p3c0);
    } else if dac_prior {
        plan.words = Some([729, 730, 731, 732]);
        plan.return_value = 0;
    } else if p3a0 {
        plan.words = Some([733, 734, 735, 736]);
        plan.return_value = 734;
    }
    plan
}

/// Launcher selected by the switch in `sub_4F82A0` (`0x004F82A0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LauncherTarget {
    NeedForSpeed,
    CarsEar,
    EaRacing,
    ExternalProgram,
}

/// `sub_4F82A0` (`0x004F82A0`): `dword_825820` 1..3 map to the three URLs
/// and 4 to the external program; anything else is a no-op.
pub fn sub_4f82a0_target(index: i32) -> Option<LauncherTarget> {
    match index {
        1 => Some(LauncherTarget::NeedForSpeed),
        2 => Some(LauncherTarget::CarsEar),
        3 => Some(LauncherTarget::EaRacing),
        4 => Some(LauncherTarget::ExternalProgram),
        _ => None,
    }
}

/// `sub_4F85C0` (`0x004F85C0`): forward the global `OutputString` buffer to
/// `OutputDebugStringA`.
pub fn sub_4f85c0_debug_text<'a>(output_string: &'a str) -> &'a str {
    output_string
}

/// Literal read from the retail image at `0x0059AA2F` for `sub_4F85E0`.
pub const SUB_4F85E0_NOTICE: &str =
    "You have called a function that in a DLL that has been unloaded.\r\n";

/// `sub_4F85E0` (`0x004F85E0`): pass the fixed unloaded-DLL notice to
/// `OutputDebugStringA`.
pub fn sub_4f85e0_debug_notice() -> &'static str {
    SUB_4F85E0_NOTICE
}

/// `sub_4FAA80` (`0x004FAA80`): error text formatted when `LoadLibraryA`
/// fails (`"Error %d on LoadLibrary %s\n"`, error code 0).
pub fn sub_4faa80_error_text(path: &str) -> String {
    format!("Error {} on LoadLibrary {}\n", 0, path)
}

/// `sub_4FADB0` (`0x004FADB0`): library loader reference count. An already
/// referenced slot always succeeds; an empty slot loads only when its
/// dependency probe succeeds (`slot 4` first requires slot 5).
pub fn sub_4fadb0_should_load(slot: usize, refcount: u32, load_ok: bool, prereq5_ok: bool) -> bool {
    if refcount != 0 {
        return true;
    }
    if slot == 4 && !prereq5_ok {
        return false;
    }
    load_ok
}

/// `sub_4FB2F0` (`0x004FB2F0`): registry query returns a value only when the
/// output buffer is non-null, the size is non-zero, and both the open and
/// the query succeed.
pub fn sub_4fb2f0_query_ok(has_buffer: bool, size: u32, open_ok: bool, query_ok: bool) -> bool {
    has_buffer && size != 0 && open_ok && query_ok
}

/// Result of `sub_4FC370` (`0x004FC370`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageDispatch {
    Return(i32),
    QueryFallback,
    HandlerZero,
    HandlerOne,
}

/// `sub_4FC370` (`0x004FC370`): `a1 != 0` forces the return value to 4 and
/// zeroes `a3`; when `word_82650C != 0` the dword at `a2 + 4` decides between
/// returning it, the zero handler (`sub_4FBBF0`) or the one handler
/// (`sub_4FC3F0`).
pub fn sub_4fc370_dispatch(
    a1_nonzero: bool,
    word_82650c: bool,
    a2: i32,
    word_at_a2_4: i32,
) -> MessageDispatch {
    let result = if a1_nonzero { 4 } else { a2 };
    if word_82650c {
        if word_at_a2_4 != 0 {
            if word_at_a2_4 == 1 {
                return MessageDispatch::HandlerOne;
            }
            return MessageDispatch::Return(word_at_a2_4);
        }
        return MessageDispatch::QueryFallback;
    }
    MessageDispatch::Return(result)
}

// ---------------------------------------------------------------------------
// Tests: every helper above carries at least one numeric assertion.
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sub_4800e0_zero_clears_every_byte() {
        let mut bytes = [0xA5u8; 16];
        sub_4800e0_zero(&mut bytes);
        assert_eq!(bytes, [0u8; 16]);
    }

    fn selection_table() -> SelectionTable {
        SelectionTable {
            selected: 0,
            count: 3,
            keys: vec![100, 200, 300],
            secondary: vec![7, 8, 9],
            tertiary: vec![70, 80, 90],
            selected_secondary: 0,
            selected_tertiary: 0,
        }
    }

    #[test]
    fn sub_487840_next_key_wraps_selection_index() {
        let mut table = selection_table();
        table.selected = 2;
        assert_eq!(sub_487840_next_key(&mut table), 300);
        assert_eq!(table.selected, 2);
        table.selected = 5;
        assert_eq!(sub_487840_next_key(&mut table), 100);
        assert_eq!(table.selected, 0);
    }

    #[test]
    fn sub_4878f0_select_by_key_matches_or_falls_back_to_zero() {
        let mut table = selection_table();
        assert_eq!(sub_4878f0_select_by_key(&mut table, 200), 80);
        assert_eq!(table.selected, 1);
        assert_eq!(table.selected_secondary, 8);
        assert_eq!(table.selected_tertiary, 80);
        assert_eq!(sub_4878f0_select_by_key(&mut table, 999), 70);
        assert_eq!(table.selected, 0);
        assert_eq!(table.selected_secondary, 7);
        assert_eq!(table.selected_tertiary, 70);
    }

    #[test]
    fn sub_487a50_reload_reads_selected_row() {
        let mut table = selection_table();
        table.selected = 2;
        let (secondary, tertiary) = sub_487a50_reload_selection(&mut table);
        assert_eq!((secondary, tertiary), (9, 90));
        assert_eq!(table.selected_secondary, 9);
        assert_eq!(table.selected_tertiary, 90);
        table.selected = 3;
        let (secondary, tertiary) = sub_487a50_reload_selection(&mut table);
        assert_eq!((secondary, tertiary), (7, 70));
    }

    #[test]
    fn sub_494f10_records_only_every_fourth_tick() {
        let mut payload = [0u32; SUB_494F10_RECORD_DWORDS];
        payload[0] = 0x1234_5678;
        payload[14] = 0xDEAD_BEEF;
        assert!(sub_494f10_try_record(3, &payload).is_none());
        assert!(sub_494f10_try_record(5, &payload).is_none());
        let record = sub_494f10_try_record(4, &payload).expect("tick 4 is accepted");
        assert_eq!(record[0], 0x1234_5678);
        assert_eq!(record[15], 0x1234_5678);
        assert_eq!(record[16], 4);
        assert_eq!(record[14], 0xDEAD_BEEF);
        payload[0] = 0;
        assert!(sub_494f10_try_record(8, &payload).is_none());
    }

    fn sort_record(ordinal: i32, rating: f32, category: i16, score: i32) -> SortRecord {
        SortRecord {
            ordinal,
            rating,
            category,
            score,
            name: "ALPHA".to_string(),
            alt_name: "bravo".to_string(),
        }
    }

    #[test]
    fn sub_49a710_compare_uses_mode_fields_and_ordinal_fallback() {
        let a = sort_record(5, 1.0, 1, 10);
        let b = sort_record(3, 2.0, 2, 20);
        assert_eq!(sub_49a710_field(1), SortField::Ordinal);
        assert_eq!(sub_49a710_field(4), SortField::Ordinal);
        assert_eq!(sub_49a710_field(2), SortField::Name);
        assert_eq!(sub_49a710_field(3), SortField::AltName);
        assert_eq!(sub_49a710_field(5), SortField::Rating);
        assert_eq!(sub_49a710_field(6), SortField::Category);
        assert_eq!(sub_49a710_field(7), SortField::Score);
        assert_eq!(sub_49a710_field(0), SortField::Default);
        // Ordinal and default: signed dword at +784, smaller first.
        assert_eq!(sub_49a710_compare(&a, &b, SortField::Ordinal, ""), 1);
        assert_eq!(sub_49a710_compare(&b, &a, SortField::Ordinal, ""), -1);
        assert_eq!(sub_49a710_compare(&a, &a, SortField::Default, ""), 0);
        // Modes 5/6/7 use the decompiled reversed sign convention.
        assert_eq!(sub_49a710_compare(&a, &b, SortField::Rating, ""), 1);
        assert_eq!(sub_49a710_compare(&a, &b, SortField::Category, ""), 1);
        assert_eq!(sub_49a710_compare(&a, &b, SortField::Score, ""), 1);
        // Equal key falls back to the signed +784 dword.
        let c = sort_record(5, 1.0, 1, 10);
        let d = sort_record(8, 1.0, 1, 10);
        assert_eq!(sub_49a710_compare(&c, &d, SortField::Rating, ""), -1);
        // Case-insensitive name compare: "abc" against "ALPHA" differs at the
        // first byte ('a' vs 'p'), while "_" against "ALPHA" is negative.
        assert!(sub_49a710_compare(&a, &b, SortField::Name, "abc") < 0);
        assert!(sub_49a710_compare(&a, &b, SortField::AltName, "zzz") > 0);
        assert_eq!(sub_49a710_compare(&a, &b, SortField::Name, "alpha"), 1);
    }

    #[test]
    fn sub_4a2530_cutout_scroll_wraps_at_640() {
        let mut anim = CutoutAnimation {
            parity: 0,
            cutout_x: [639, 100],
            base_x: [-640, -100],
        };
        sub_4a2530_step(&mut anim);
        assert_eq!(anim.parity, 1);
        assert_eq!(anim.cutout_x, [-640, 101]);
        assert_eq!(anim.base_x, [-640, -100]);
        sub_4a2530_step(&mut anim);
        assert_eq!(anim.parity, 0);
        assert_eq!(anim.cutout_x, [-639, 102]);
        assert_eq!(anim.base_x, [639, -101]);
        sub_4a2530_step(&mut anim);
        assert_eq!(anim.parity, 1);
        assert_eq!(anim.cutout_x, [-638, 103]);
        let mut wrap = CutoutAnimation {
            parity: 1,
            cutout_x: [100, 100],
            base_x: [639, -641],
        };
        sub_4a2530_step(&mut wrap);
        assert_eq!(wrap.parity, 0);
        assert_eq!(wrap.cutout_x, [101, 101]);
        assert_eq!(wrap.base_x, [638, 638]);
    }

    #[test]
    fn sub_4a49b0_assign_grid_advances_slot_by_60_and_ranks_group_zero() {
        let mut cars = vec![
            GridCar {
                group: 0,
                flag_504: -1,
                field_560: 100,
                field_676: 0,
                field_684: 0,
            },
            GridCar {
                group: 0,
                flag_504: 3,
                field_560: 200,
                field_676: 0,
                field_684: 0,
            },
            GridCar {
                group: 2,
                flag_504: 0,
                field_560: 0,
                field_676: 0,
                field_684: 0,
            },
            GridCar {
                group: 4,
                flag_504: 0,
                field_560: 0,
                field_676: 0,
                field_684: 0,
            },
            GridCar {
                group: 4,
                flag_504: 0,
                field_560: 0,
                field_676: 0,
                field_684: 0,
            },
        ];
        assert_eq!(sub_4a49b0_assign_grid(&mut cars, true), 5);
        assert_eq!(cars[0].field_684, 2);
        assert_eq!(cars[1].field_684, 0);
        assert_eq!(cars[2].field_560, 161);
        assert_eq!(cars[3].field_560, 162);
        assert_eq!(cars[4].field_560, 163);
        assert_eq!(cars[0].field_676, 1);
        assert_eq!(cars[1].field_676, 2);
        // Single-player mode leaves the +684 marker untouched.
        let mut single = vec![GridCar {
            group: 0,
            flag_504: -1,
            field_560: 100,
            field_676: 0,
            field_684: 9,
        }];
        assert_eq!(sub_4a49b0_assign_grid(&mut single, false), 1);
        assert_eq!(single[0].field_684, 9);
    }

    #[test]
    fn sub_4a4d10_lookup_uses_mode_row_stride_8() {
        let ids = [10u32, 20, 30];
        let mut table = [0i32; 32];
        for (i, slot) in table.iter_mut().enumerate() {
            *slot = i as i32 + 100;
        }
        assert_eq!(sub_4a4d10_lookup(20, &ids, &table, 2), Some((17, 117)));
        assert_eq!(sub_4a4d10_lookup(30, &ids, &table, 1), Some((10, 110)));
        // Mode 0 and any mode other than 1/2 both select row 0.
        assert_eq!(sub_4a4d10_lookup(10, &ids, &table, 0), Some((0, 100)));
        assert_eq!(sub_4a4d10_lookup(10, &ids, &table, 5), Some((0, 100)));
        assert_eq!(sub_4a4d10_lookup(99, &ids, &table, 2), None);
    }

    #[test]
    fn sub_4a5ea0_slider_key_navigation_clamps_to_max_minus_page() {
        let mut state = SliderState {
            current: 6,
            maximum: 10,
            page: 3,
        };
        assert_eq!(sub_4a5ea0_slider_key(&mut state, 20480, false), 2);
        assert_eq!(state.current, 7);
        // The limit is maximum - page = 7.
        assert_eq!(sub_4a5ea0_slider_key(&mut state, 20480, false), 2);
        assert_eq!(state.current, 7);
        assert_eq!(sub_4a5ea0_slider_key(&mut state, 20736, false), 2);
        assert_eq!(state.current, 7);
        assert_eq!(sub_4a5ea0_slider_key(&mut state, 18688, false), 2);
        assert_eq!(state.current, 4);
        assert_eq!(sub_4a5ea0_slider_key(&mut state, 18432, false), 2);
        assert_eq!(state.current, 3);
        assert_eq!(sub_4a5ea0_slider_key(&mut state, 20224, false), 2);
        assert_eq!(state.current, 7);
        assert_eq!(sub_4a5ea0_slider_key(&mut state, 18176, false), 2);
        assert_eq!(state.current, 0);
        // Key 13 needs the repeat predicate; without it nothing happens.
        assert_eq!(sub_4a5ea0_slider_key(&mut state, 13, false), 0);
        assert_eq!(state.current, 0);
        assert_eq!(sub_4a5ea0_slider_key(&mut state, 13, true), 2);
        assert_eq!(state.current, 0);
        assert_eq!(sub_4a5ea0_slider_key(&mut state, 999, false), 0);
    }

    #[test]
    fn sub_4a7470_dropdown_slide_clamps_open_and_close() {
        let xs = [40i16, 60];
        let ys = [100i16, 120];
        let mut state = DropdownSlideState {
            x: 0,
            y: 0,
            previous_y: 0,
            open: 1,
            open_offset: 0,
            anchor_x: 200,
        };
        sub_4a7470_slide(&mut state, 0, &xs, &ys);
        // The open limit is max(214 - 200, 40) = 40; the first step adds 12.
        assert_eq!((state.x, state.y), (212, 100));
        assert_eq!(state.open_offset, 12);
        for _ in 0..5 {
            sub_4a7470_slide(&mut state, 0, &xs, &ys);
        }
        assert_eq!(state.open_offset, 40);
        assert_eq!(state.x, 240);
        state.open = 0;
        state.x = 300;
        sub_4a7470_slide(&mut state, 1, &xs, &ys);
        assert_eq!(state.y, 120);
        assert_eq!(state.previous_y, 120);
        assert_eq!(state.x, 200);
        for _ in 0..8 {
            sub_4a7470_slide(&mut state, 1, &xs, &ys);
        }
        assert_eq!(state.x, 200);
    }

    #[test]
    fn sub_4a8b40_text_edit_handles_enter_backspace_and_capacity() {
        let mut state = TextEditState {
            editing: false,
            text: "orig".to_string(),
            original: Some("orig".to_string()),
            capacity: 4,
            flags: 0,
            has_callback: true,
            commits: 0,
        };
        assert_eq!(sub_4a8b40_text_key(&mut state, 13, false), 0);
        assert_eq!(sub_4a8b40_text_key(&mut state, 13, true), 2);
        assert!(state.editing);
        assert_eq!(state.flags & 0x20, 0x20);
        // Capacity 4 keeps three characters plus the NUL.
        assert_eq!(state.text, "ori");
        assert_eq!(sub_4a8b40_text_key(&mut state, b'x' as u16, false), 2);
        assert_eq!(state.text, "orix");
        assert_eq!(sub_4a8b40_text_key(&mut state, b'y' as u16, false), 2);
        assert_eq!(state.text, "orix");
        assert_eq!(sub_4a8b40_text_key(&mut state, 8, false), 2);
        assert_eq!(state.text, "ori");
        assert_eq!(sub_4a8b40_text_key(&mut state, 21248, false), 2);
        assert_eq!(state.text, "or");
        assert_eq!(sub_4a8b40_text_key(&mut state, 13, false), 2);
        assert!(!state.editing);
        assert_eq!(state.flags & 0x20, 0);
        assert_eq!(state.commits, 1);
        // Escape cancels without a callback.
        assert_eq!(sub_4a8b40_text_key(&mut state, 13, true), 2);
        assert_eq!(sub_4a8b40_text_key(&mut state, 27, false), 2);
        assert!(!state.editing);
        assert_eq!(state.commits, 1);
    }

    fn int_edit_state() -> IntEditState {
        IntEditState {
            editing: false,
            text: String::new(),
            flags: 0,
            value: 7,
            min: 10,
            max: 20,
            enforce_range: true,
            has_target: true,
            has_callback: true,
            accepted: 0,
            rejected: 0,
            cancelled: 0,
            forwarded_edits: 0,
        }
    }

    #[test]
    fn sub_4a9110_int_edit_accepts_rejects_and_cancels() {
        let mut state = int_edit_state();
        assert_eq!(sub_4a9110_int_key(&mut state, 13), 2);
        assert!(state.editing);
        assert_eq!(state.flags & 0x20, 0x20);
        assert_eq!(sub_4a9110_int_key(&mut state, b'x' as u16), 2);
        assert_eq!(state.forwarded_edits, 1);
        // 42 is inside [10, 20]? no -> rejected, value stays 7.
        state.text = "42".to_string();
        assert_eq!(sub_4a9110_int_key(&mut state, 13), 2);
        assert!(!state.editing);
        assert_eq!(state.value, 7);
        assert_eq!(state.rejected, 1);
        assert_eq!(state.accepted, 0);
        // 15 is accepted, callback fires.
        assert_eq!(sub_4a9110_int_key(&mut state, 13), 2);
        state.text = "15".to_string();
        assert_eq!(sub_4a9110_int_key(&mut state, 13), 2);
        assert_eq!(state.value, 15);
        assert_eq!(state.accepted, 1);
        // Escape cancels and calls the cancel callback.
        assert_eq!(sub_4a9110_int_key(&mut state, 13), 2);
        assert_eq!(sub_4a9110_int_key(&mut state, 27), 2);
        assert!(!state.editing);
        assert_eq!(state.cancelled, 1);
        assert_eq!(state.value, 15);
        // Invalid digits leave the value unchanged.
        assert_eq!(sub_4a9110_int_key(&mut state, 13), 2);
        state.text = "abc".to_string();
        assert_eq!(sub_4a9110_int_key(&mut state, 13), 2);
        assert_eq!(state.value, 15);
        // Disabled range check accepts 250.
        state.enforce_range = false;
        assert_eq!(sub_4a9110_int_key(&mut state, 13), 2);
        state.text = "250".to_string();
        assert_eq!(sub_4a9110_int_key(&mut state, 13), 2);
        assert_eq!(state.value, 250);
    }

    fn float_edit_state() -> FloatEditState {
        FloatEditState {
            editing: false,
            text: String::new(),
            flags: 0,
            value: 0.5,
            min: 0.0,
            max: 1.0,
            enforce_range: true,
            has_target: true,
            has_callback: true,
            accepted: 0,
            rejected: 0,
            forwarded_edits: 0,
        }
    }

    #[test]
    fn sub_4a96d0_float_edit_accepts_rejects_and_cancels() {
        let mut state = float_edit_state();
        assert_eq!(sub_4a96d0_float_key(&mut state, 13), 2);
        assert!(state.editing);
        state.text = "1.5".to_string();
        assert_eq!(sub_4a96d0_float_key(&mut state, 13), 2);
        assert_eq!(state.value, 0.5);
        assert_eq!(state.rejected, 1);
        assert_eq!(state.accepted, 0);
        assert_eq!(sub_4a96d0_float_key(&mut state, 13), 2);
        state.text = "0.25".to_string();
        assert_eq!(sub_4a96d0_float_key(&mut state, 13), 2);
        assert_eq!(state.value, 0.25);
        assert_eq!(state.accepted, 1);
        assert_eq!(sub_4a96d0_float_key(&mut state, 13), 2);
        assert_eq!(sub_4a96d0_float_key(&mut state, 27), 2);
        assert!(!state.editing);
        assert_eq!(state.flags & 0x20, 0);
        assert_eq!(state.value, 0.25);
        assert_eq!(state.forwarded_edits, 0);
        assert_eq!(sub_4a96d0_float_key(&mut state, 27), 0);
    }

    #[test]
    fn sub_4b9390_clamp_fraction_to_unit_interval() {
        assert_eq!(sub_4b9390_clamp_fraction(-1.0), 0.0);
        assert_eq!(sub_4b9390_clamp_fraction(0.0), 0.0);
        assert_eq!(sub_4b9390_clamp_fraction(0.25), 0.25);
        assert_eq!(sub_4b9390_clamp_fraction(1.0), 1.0);
        assert_eq!(sub_4b9390_clamp_fraction(2.0), 1.0);
    }

    #[test]
    fn sub_4b9450_position_to_fraction_clamps_and_scales() {
        assert_eq!(sub_4b9450_fraction_from_position(25, 100), 0.25);
        assert_eq!(sub_4b9450_fraction_from_position(0, 100), 0.0);
        assert_eq!(sub_4b9450_fraction_from_position(100, 100), 1.0);
        assert_eq!(sub_4b9450_fraction_from_position(150, 100), 1.0);
        assert_eq!(sub_4b9450_fraction_from_position(-1, 100), 0.0);
    }

    #[test]
    fn sub_4bc400_slider_arrows_clamp_and_pick_main_or_alt_step() {
        let mut state = SliderAdjustState {
            enabled_word: -1,
            flags: 0,
            current: 0.25,
            step_main: 0.1,
            step_alt: 0.2,
            value_112: 0.5,
            value_116: 0.5,
        };
        // Normal arrow uses +104; current 0.25 is inside (0,1] so it is used.
        let (code, tail) = sub_4bc400_adjust(&mut state, 0x4B00, false);
        assert_eq!(code, 2);
        assert_eq!(tail, Some((1, 0.25)));
        assert_eq!(state.value_116, 0.25);
        assert_eq!(state.value_112, 0.5);
        // Shift uses +100 and adjusts +112.
        let (code, tail) = sub_4bc400_adjust(&mut state, 0x4B00, true);
        assert_eq!(code, 2);
        // current is inside (0, 1], so the shift step is also 0.25.
        assert_eq!(tail, Some((0, 0.25)));
        assert_eq!(state.value_112, 0.25);
        // Increment clamps at 1.0 (current 0.25, normal step uses +104=0.2).
        state.value_116 = 0.95;
        let (code, tail) = sub_4bc400_adjust(&mut state, 19712, false);
        assert_eq!(code, 2);
        assert_eq!(tail, Some((1, 1.0)));
        assert_eq!(state.value_116, 1.0);
        // With current outside (0,1], the fallback step at +104 is used.
        state.current = 0.0;
        state.value_116 = 0.05;
        let (_, tail) = sub_4bc400_adjust(&mut state, 0x4B00, false);
        assert_eq!(tail, Some((1, 0.0)));
        // Disabled sentinel, bit 0, and unrelated keys do nothing.
        state.enabled_word = 0;
        assert_eq!(sub_4bc400_adjust(&mut state, 0x4B00, false), (0, None));
        state.enabled_word = -1;
        state.flags = 1;
        assert_eq!(sub_4bc400_adjust(&mut state, 0x4B00, false), (0, None));
        state.flags = 0;
        assert_eq!(sub_4bc400_adjust(&mut state, 0x4C00, false), (0, None));
    }

    #[test]
    fn sub_4bca90_slider_dispatch_selects_numeric_only_for_kind_two() {
        assert_eq!(sub_4bca90_dispatch(2), SliderDispatch::NumericSlider);
        assert_eq!(sub_4bca90_dispatch(0), SliderDispatch::OtherControl);
        assert_eq!(sub_4bca90_dispatch(1), SliderDispatch::OtherControl);
        assert_eq!(sub_4bca90_dispatch(3), SliderDispatch::OtherControl);
    }

    #[test]
    fn sub_4bcaf0_draw_dispatch_selects_variant_for_kind_two() {
        assert_eq!(sub_4bcaf0_draw_kind(2), SliderDispatch::NumericSlider);
        assert_eq!(sub_4bcaf0_draw_kind(1), SliderDispatch::OtherControl);
    }

    #[test]
    fn sub_4bccf0_returns_third_argument() {
        assert_eq!(sub_4bccf0_passthrough(0x800C_0C0D_u32 as i32, 1, 42), 42);
        assert_eq!(sub_4bccf0_passthrough(-1, -2, -3), -3);
        assert_eq!(sub_4bccf0_passthrough(0, 0, 0), 0);
    }

    #[test]
    fn sub_4bcd50_indexes_entry_by_field_162_and_returns_a2() {
        let rows = [(11, 22), (33, 44), (55, 66)];
        // field_162 >> 16 == 1, field_156 >> 16 == 7.
        assert_eq!(
            sub_4bcd50_select_and_call(7 << 16, 1 << 16, &rows, 900),
            900
        );
        assert_eq!(sub_4bcd50_select_and_call(0, 2 << 16, &rows, -5), -5);
    }

    #[test]
    fn sub_4bcbb0_returns_layout_result() {
        assert_eq!(sub_4bcbb0_layout_result(0), 0);
        assert_eq!(sub_4bcbb0_layout_result(3), 3);
        assert_eq!(sub_4bcbb0_layout_result(-7), -7);
    }

    #[test]
    fn sub_4ce870_gate_state_machine_branches() {
        let mut state = CueState {
            dword_7c4bec: 1,
            dword_7c3d6c: 7,
            dword_7c3d74: 5,
            ..CueState::default()
        };
        // a2 == 0 with 7C4BEC == 1: write 2 to 2C/CC, return the input.
        assert_eq!(sub_4ce870_step(&mut state, 11, 0), 11);
        assert_eq!(state.dword_7c3e2c, 2);
        assert_eq!(state.dword_7c3dcc, 2);
        assert_eq!(state.dword_7c3d6c, 7);
        assert_eq!(state.dword_7c3d74, 5);

        // a2 == 0, 7C4BEC != 1, 7C3D6C <= 1 and != 1: clear 7C/78 only.
        let mut state = CueState {
            dword_7c3d6c: 0,
            dword_7c3d7c: 1,
            dword_7c3d78: 2,
            dword_7c3d74: 5,
            ..CueState::default()
        };
        assert_eq!(sub_4ce870_step(&mut state, 9, 0), 9);
        assert_eq!((state.dword_7c3d7c, state.dword_7c3d78), (0, 0));
        assert_eq!(state.dword_7c3d74, 5);

        // a2 == 0, 7C3D6C == 1: result becomes 0, 74 and 70 clear.
        let mut state = CueState {
            dword_7c3d6c: 1,
            dword_7c3d74: 5,
            dword_7c3d70: 6,
            ..CueState::default()
        };
        assert_eq!(sub_4ce870_step(&mut state, 9, 0), 0);
        assert_eq!((state.dword_7c3d74, state.dword_7c3d70), (0, 0));

        // a2 == 0, 7C3D6C > 1 clamps to 1.
        let mut state = CueState {
            dword_7c3d6c: 4,
            ..CueState::default()
        };
        assert_eq!(sub_4ce870_step(&mut state, 9, 0), 0);
        assert_eq!(state.dword_7c3d6c, 1);

        // a2 != 0 with result != 0: arm 2C/CC to 4, clear transients.
        let mut state = CueState {
            dword_7c3dd8: 1,
            dword_7c3ddc: 2,
            dword_7c3e38: 3,
            dword_7c3e3c: 4,
            dword_7c3d78: 5,
            dword_7c3d7c: 6,
            ..CueState::default()
        };
        assert_eq!(sub_4ce870_step(&mut state, 5, 1), 5);
        assert_eq!((state.dword_7c3e2c, state.dword_7c3dcc), (4, 4));
        assert_eq!(state.dword_7c3dd8, 0);
        assert_eq!(state.dword_7c3d78, 0);
        assert_eq!(state.dword_7c3d7c, 0);

        // a2 != 0, result == 0, 78 != 0 and 7C != 0: promote, then 7C sets
        // result back to 0 and sets 74 / clears DB8.
        let mut state = CueState {
            dword_7c3d78: 1,
            dword_7c3d7c: 1,
            dword_7c3c10: 1,
            dword_7c3db8: 8,
            ..CueState::default()
        };
        assert_eq!(sub_4ce870_step(&mut state, 0, 1), 0);
        assert_eq!(state.dword_7c3d6c, 3);
        assert_eq!(state.dword_7c3dc0, 2);
        assert_eq!(state.dword_7c3d70, 1);
        assert_eq!(state.dword_7c3d74, 1);
        assert_eq!(state.dword_7c3db8, 0);
        assert_eq!(state.dword_7c3d78, 0);

        // Same without the 7C word: return value is 78's old value.
        let mut state = CueState {
            dword_7c3d78: 1,
            dword_7c3c10: 0,
            ..CueState::default()
        };
        assert_eq!(sub_4ce870_step(&mut state, 0, 1), 1);
        assert_eq!(state.dword_7c3dc0, 0);
        assert_eq!(state.dword_7c3d70, 1);

        // 7C4CD4 neither 0 nor 2: LABEL_19 zeroes 3E4/3E44/3D84 and returns 0.
        let mut state = CueState {
            dword_7c4cd4: 1,
            dword_7c3de4: 4,
            dword_7c3e44: 5,
            dword_7c3d84: 6,
            ..CueState::default()
        };
        assert_eq!(sub_4ce870_step(&mut state, 7, 1), 0);
        assert_eq!(state.dword_7c3de4, 0);
        assert_eq!(state.dword_7c3e44, 0);
        assert_eq!(state.dword_7c3d84, 0);
    }

    #[test]
    fn sub_4f34c0_index_bump_set_matches_decompiled_ranges() {
        let expected = [4u32, 5, 8, 9, 12, 13, 16, 17, 20, 21];
        for index in 0u32..32 {
            let bumped = sub_4f34c0_classify(index, 40) == 41;
            assert_eq!(bumped, expected.contains(&index), "index {index}");
            assert_eq!(sub_4f34c0_classify(index, 0), if bumped { 1 } else { 0 });
        }
        // Literal boundary words from the decompiler: 0xE, 0x16 and 0x16.
        assert_eq!(sub_4f34c0_classify(13, 7), 8);
        assert_eq!(sub_4f34c0_classify(14, 7), 7);
        assert_eq!(sub_4f34c0_classify(21, 7), 8);
        assert_eq!(sub_4f34c0_classify(22, 7), 7);
    }

    #[test]
    fn sub_4f0580_transform_applies_flags_and_matrix_order() {
        let matrix_a = [2.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 2.0];
        // Swap x and y, keep z.
        let matrix_b = [0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
        let mut points = [[1.0f32, 2.0, 3.0], [1.0, 2.0, 3.0]];
        let flags = [0u8, 4];
        sub_4f0580_transform_vertices(&mut points, &flags, &matrix_a, &matrix_b);
        // Flag 0: scale by 2 then swap x/y -> (4,2,6).
        assert_eq!(points[0], [4.0, 2.0, 6.0]);
        // Flag 4 skips matrix_a -> (2,1,3).
        assert_eq!(points[1], [2.0, 1.0, 3.0]);
        // Row-vector convention: column 1 of the matrix feeds the new y.
        let mut point = [[1.0f32, 0.0, 0.0]];
        let identity = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let shift = [1.0, 5.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        sub_4f0580_transform_vertices(&mut point, &[4], &identity, &shift);
        assert_eq!(point[0], [1.0, 5.0, 0.0]);
    }

    #[test]
    fn sub_4f1630_header_uses_value_and_minus_two() {
        assert_eq!(sub_4f1630_header(0x1234), (0x1234, 0x1234, -2));
        assert_eq!(sub_4f1630_header(0), (0, 0, -2));
    }

    #[test]
    fn sub_4f16d0_init_writes_mask_and_words() {
        let arm = sub_4f16d0_arm();
        assert_eq!(arm.mask, 0x0FFF_FFFF);
        assert_eq!(arm.word_82650c, 1);
        assert_eq!(arm.hi_826566, 1);
        assert_eq!(arm.lo_82656a, 0);
        assert!(sub_4f16d0_started(1));
        assert!(sub_4f16d0_started(-7));
        assert!(!sub_4f16d0_started(0));
    }

    #[test]
    fn sub_4f22b0_pause_predicate_and_notify_flag() {
        assert_eq!(
            sub_4f22b0_pause(1, 0, 0, 3, 0, true),
            PauseAction::NotifyThenSetPaused
        );
        assert_eq!(
            sub_4f22b0_pause(1, 0, 0, 3, 2, true),
            PauseAction::SetPaused
        );
        assert_eq!(
            sub_4f22b0_pause(1, 0, 0, 3, 0, false),
            PauseAction::SetPaused
        );
        // Every gate term must hold.
        assert_eq!(sub_4f22b0_pause(0, 0, 0, 3, 0, true), PauseAction::NoChange);
        assert_eq!(sub_4f22b0_pause(1, 1, 0, 3, 0, true), PauseAction::NoChange);
        assert_eq!(sub_4f22b0_pause(1, 0, 1, 3, 0, true), PauseAction::NoChange);
        assert_eq!(sub_4f22b0_pause(1, 0, 0, 2, 0, true), PauseAction::NoChange);
    }

    #[test]
    fn sub_4f2320_resume_predicate_and_notify_flag() {
        assert_eq!(
            sub_4f2320_resume(1, 0, 1, 3, 0, true),
            PauseAction::NotifyThenClearPaused
        );
        assert_eq!(
            sub_4f2320_resume(1, 0, 1, 3, 2, true),
            PauseAction::ClearPaused
        );
        assert_eq!(
            sub_4f2320_resume(1, 0, 1, 3, 0, false),
            PauseAction::ClearPaused
        );
        // dword_8244D4 must be non-zero for resume.
        assert_eq!(
            sub_4f2320_resume(1, 0, 0, 3, 0, true),
            PauseAction::NoChange
        );
        assert_eq!(
            sub_4f2320_resume(1, 1, 1, 3, 0, true),
            PauseAction::NoChange
        );
        assert_eq!(
            sub_4f2320_resume(1, 0, 1, 2, 0, true),
            PauseAction::NoChange
        );
    }

    #[test]
    fn sub_4f23a0_cleanup_plan_counts_seven_slot_entries() {
        let slots = [true, false, false, true, false, false, false];
        let plan = sub_4f23a0_plan(3, 0, 1, 1, &slots, true);
        assert_eq!(plan.loop_cleanups, 2);
        assert!(plan.notify_pause_clear);
        assert!(plan.notify_pause_other);
        assert!(plan.clear_d4);
        // 82651C == 2 skips both notify/loop branches but still clears D4.
        let plan = sub_4f23a0_plan(3, 2, 1, 1, &slots, true);
        assert_eq!(plan.loop_cleanups, 0);
        assert!(!plan.notify_pause_clear);
        assert!(!plan.notify_pause_other);
        assert!(plan.clear_d4);
        // Outer gate closed -> empty plan.
        let plan = sub_4f23a0_plan(2, 0, 1, 1, &slots, true);
        assert_eq!(plan, CleanupPlan::default());
        // 82650C == 0 skips the loop only; the "other" notify still runs.
        let plan = sub_4f23a0_plan(3, 0, 0, 1, &slots, true);
        assert_eq!(plan.loop_cleanups, 0);
        assert!(!plan.notify_pause_clear);
        assert!(plan.notify_pause_other);
    }

    #[test]
    fn sub_4f3000_winsock_probe_uses_metric63_and_socket_state() {
        assert!(sub_4f3000_probe(1, false, false));
        assert!(sub_4f3000_probe(5, false, false));
        assert!(sub_4f3000_probe(0, true, true));
        assert!(!sub_4f3000_probe(0, true, false));
        assert!(!sub_4f3000_probe(0, false, true));
        // 2 & 1 == 0: SM_CLEANBOOT is not set, so the socket path decides.
        assert!(sub_4f3000_probe(2, true, true));
        assert!(!sub_4f3000_probe(2, true, false));
    }

    #[test]
    fn sub_4f3070_accepts_only_zero_eight_or_603() {
        assert_eq!(sub_4f3070_accept_count(true, 0, 3), 3);
        assert_eq!(sub_4f3070_accept_count(true, 8, 4), 4);
        assert_eq!(sub_4f3070_accept_count(true, 603, 5), 5);
        assert_eq!(sub_4f3070_accept_count(true, 1, 3), 0);
        assert_eq!(sub_4f3070_accept_count(true, 9, 3), 0);
        assert_eq!(sub_4f3070_accept_count(true, 10061, 3), 0);
        assert_eq!(sub_4f3070_accept_count(false, 0, 3), 0);
    }

    #[test]
    fn sub_4f3490_release_requests_36_byte_free() {
        assert_eq!(sub_4f3490_release(true), Some(36));
        assert_eq!(sub_4f3490_release(false), None);
    }

    #[test]
    fn sub_4f3d60_active_gate_copies_token_and_result() {
        let result = sub_4f3d60_update(
            true,
            [1.0, 2.0, 3.0],
            0x1122_3344,
            |input, token| [input[0] + token as f32, input[1], input[2]],
            |token| token as i32 + 1,
        );
        assert_eq!(
            result,
            Some(([0x1122_3345 as f32, 2.0, 3.0], 0x1122_3344 + 1))
        );
        assert_eq!(
            sub_4f3d60_update(false, [1.0, 2.0, 3.0], 7, |p, _| p, |_| 9),
            None
        );
    }

    #[test]
    fn sub_4f63d0_distance_is_length_of_three_differences() {
        assert_eq!(sub_4f63d0_distance([3.0, 4.0, 12.0], [0.0, 0.0, 0.0]), 13.0);
        assert_eq!(sub_4f63d0_distance([1.0, 2.0, 3.0], [1.0, 2.0, 3.0]), 0.0);
        assert_eq!(sub_4f63d0_distance([1.0, 0.0, 0.0], [0.0, 0.0, 0.0]), 1.0);
    }

    #[test]
    fn sub_4f6dd0_accumulates_floor_above_epsilon_bits() {
        let eps = f32::from_bits(SUB_4F6DD0_EPSILON_BITS);
        assert_eq!(eps.to_bits(), 0x37FB_A882);
        assert_eq!(eps, 3.0e-5);
        let mut acc = 0.0f32;
        assert!(!sub_4f6dd0_accumulate_angles(0.0, 0.0, 0.0, &mut acc));
        assert_eq!(acc, 0.0);
        // Exactly the literal boundary is accepted (comparison is "<").
        assert!(sub_4f6dd0_accumulate_angles(eps, 0.0, 0.0, &mut acc));
        assert_eq!(acc.to_bits(), SUB_4F6DD0_EPSILON_BITS);
        // Values use fabs: negative deltas contribute positively.
        let mut acc = 0.0f32;
        assert!(sub_4f6dd0_accumulate_angles(-0.5, 0.25, -0.125, &mut acc));
        assert_eq!(acc, 0.875);
        // A sum that rounds below the boundary is rejected.
        let small = f32::from_bits(SUB_4F6DD0_EPSILON_BITS - 4) / 4.0;
        let mut acc = 0.0f32;
        assert!(!sub_4f6dd0_accumulate_angles(small, small, small, &mut acc));
        assert_eq!(acc, 0.0);
    }

    #[test]
    fn sub_4f7040_approach_blends_three_components() {
        assert_eq!(
            sub_4f7040_approach(2, [0.0, 10.0, -4.0], [1.0, 8.0, 4.0]),
            Some([0.015625, 9.96875, -3.875])
        );
        assert_eq!(
            sub_4f7040_approach(6, [1.0, 1.0, 1.0], [1.0, 1.0, 1.0]),
            Some([1.0, 1.0, 1.0])
        );
        assert_eq!(
            sub_4f7040_approach(0, [0.0, 0.0, 0.0], [1.0, 2.0, 3.0]),
            None
        );
    }

    #[test]
    fn sub_4f7160_registry_validity_requires_all_three_steps() {
        assert!(sub_4f7160_validate(true, true, true));
        assert!(!sub_4f7160_validate(false, true, true));
        assert!(!sub_4f7160_validate(true, false, true));
        assert!(!sub_4f7160_validate(true, true, false));
    }

    #[test]
    fn sub_4f7240_play_value_is_five_bytes_and_gated() {
        assert_eq!(&SUB_4F7240_PLAY_PAYLOAD, b"play\0");
        assert_eq!(SUB_4F7240_PLAY_PAYLOAD.len(), 5);
        assert!(sub_4f7240_should_write(true, true));
        assert!(!sub_4f7240_should_write(false, true));
        assert!(!sub_4f7240_should_write(true, false));
    }

    #[test]
    fn sub_4f7c50_reset_word_table_constants() {
        assert_eq!(sub_4f7c50_reset(false), None);
        let (zeros, table) = sub_4f7c50_reset(true).expect("active reset");
        assert_eq!(zeros, [0, 0, 0]);
        assert_eq!(table, [1, 0, 0, 0, 1, 1]);
    }

    #[test]
    fn sub_4f7ce0_capability_flags_map_to_keys_729_through_736() {
        // 5053C0 true: keys 729..732, sets 825DAC, returns the probe value.
        let plan = sub_4f7ce0_plan(0, 0, 0, 0, true, true, true, false);
        assert_eq!(plan.words, Some([729, 730, 731, 732]));
        assert!(plan.dword_825dac);
        assert_eq!(plan.return_value, 1);
        assert!(plan.dword_825db4);
        assert!(plan.dword_825db0);
        // 825DAC already set: same keys, return value is 0.
        let plan = sub_4f7ce0_plan(0, 0, 0, 0, false, false, false, true);
        assert_eq!(plan.words, Some([729, 730, 731, 732]));
        assert_eq!(plan.return_value, 0);
        assert!(!plan.dword_825dac);
        // Only 5053A0: keys 733..736 and return 734.
        let plan = sub_4f7ce0_plan(0, 0, 0, 0, false, true, false, false);
        assert_eq!(plan.words, Some([733, 734, 735, 736]));
        assert_eq!(plan.return_value, 734);
        assert!(plan.dword_825db0);
        assert!(!plan.dword_825db4);
        // No flag -> no table, return 0.
        let plan = sub_4f7ce0_plan(0, 0, 0, 0, false, false, false, false);
        assert_eq!(plan.words, None);
        assert_eq!(plan.return_value, 0);
        // Any early probe returns immediately with its value.
        for (i, early) in [7, 11, 13, 17].into_iter().enumerate() {
            let mut args = [0; 4];
            args[i] = early;
            let plan = sub_4f7ce0_plan(args[0], args[1], args[2], args[3], true, true, true, true);
            assert_eq!(plan.return_value, early);
            assert_eq!(plan.words, None);
            assert!(!plan.dword_825db4);
        }
    }

    #[test]
    fn sub_4f82a0_launcher_target_by_index() {
        assert_eq!(sub_4f82a0_target(1), Some(LauncherTarget::NeedForSpeed));
        assert_eq!(sub_4f82a0_target(2), Some(LauncherTarget::CarsEar));
        assert_eq!(sub_4f82a0_target(3), Some(LauncherTarget::EaRacing));
        assert_eq!(sub_4f82a0_target(4), Some(LauncherTarget::ExternalProgram));
        assert_eq!(sub_4f82a0_target(0), None);
        assert_eq!(sub_4f82a0_target(5), None);
    }

    #[test]
    fn sub_4f85c0_debug_prints_given_buffer() {
        assert_eq!(sub_4f85c0_debug_text("OutputString"), "OutputString");
        assert_eq!(sub_4f85c0_debug_text(""), "");
    }

    #[test]
    fn sub_4f85e0_debug_prints_fixed_notice() {
        assert_eq!(
            sub_4f85e0_debug_notice(),
            "You have called a function that in a DLL that has been unloaded.\r\n"
        );
        assert_eq!(sub_4f85e0_debug_notice().len(), 66);
    }

    #[test]
    fn sub_4faa80_load_library_error_format_string() {
        assert_eq!(
            sub_4faa80_error_text("foo.dll"),
            "Error 0 on LoadLibrary foo.dll\n"
        );
        assert_eq!(sub_4faa80_error_text("a"), "Error 0 on LoadLibrary a\n");
    }

    #[test]
    fn sub_4fadb0_library_refcount_special_case_four() {
        assert!(sub_4fadb0_should_load(0, 1, false, false));
        assert!(sub_4fadb0_should_load(1, 0, true, false));
        assert!(!sub_4fadb0_should_load(1, 0, false, true));
        assert!(!sub_4fadb0_should_load(4, 0, true, false));
        assert!(sub_4fadb0_should_load(4, 0, true, true));
        assert!(sub_4fadb0_should_load(4, 2, false, false));
        assert!(sub_4fadb0_should_load(5, 0, true, false));
    }

    #[test]
    fn sub_4fb2f0_registry_query_requires_pointer_and_size() {
        assert!(sub_4fb2f0_query_ok(true, 260, true, true));
        assert!(!sub_4fb2f0_query_ok(false, 260, true, true));
        assert!(!sub_4fb2f0_query_ok(true, 0, true, true));
        assert!(!sub_4fb2f0_query_ok(true, 260, false, true));
        assert!(!sub_4fb2f0_query_ok(true, 260, true, false));
    }

    #[test]
    fn sub_4fc370_dispatch_message_kind_and_word4() {
        assert_eq!(
            sub_4fc370_dispatch(false, false, 9, 7),
            MessageDispatch::Return(9)
        );
        assert_eq!(
            sub_4fc370_dispatch(true, false, 9, 7),
            MessageDispatch::Return(4)
        );
        assert_eq!(
            sub_4fc370_dispatch(false, true, 9, 0),
            MessageDispatch::QueryFallback
        );
        assert_eq!(
            sub_4fc370_dispatch(false, true, 9, 1),
            MessageDispatch::HandlerOne
        );
        assert_eq!(
            sub_4fc370_dispatch(false, true, 9, 5),
            MessageDispatch::Return(5)
        );
    }
}
