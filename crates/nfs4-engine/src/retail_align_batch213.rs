//! Retail 4.50 alignment batch 213 (`0x00480000..0x004FFXXX`).
//!
//! Each item is taken from an inventory entry that was `untouched`, non-library,
//! non-thunk and `decompiled_ok` when this batch started.  Bodies live in
//! `re/decompiled/all/*.c`.  The helpers below isolate the deterministic
//! arithmetic, state transitions and byte layouts; display / audio / file
//! callbacks that cannot be reproduced in an engine-only unit stay outside the
//! port and are recorded as `partial` in the batch ledger.
//!
//! Float bit patterns named in tests were read from the `pairfinal.full.bin`
//! snapshot (for example `0x598cbc = 0x3c010204`, `0x599d44 = 0.0625`) or are
//! literals printed by Hex-Rays.  Every assertion compares integer values,
//! packed words or IEEE-754 bit patterns; no image signal is involved.

#![allow(dead_code)]

// ---------------------------------------------------------------------------
// 0x00484FB0, 0x00485100, 0x00485270
// ---------------------------------------------------------------------------

/// Slot used by `sub_484FB0`: `196 * selected / 4 + 7 * high16(packed)`,
/// with the quotient evaluated as an unsigned division of the scaled value.
pub fn sub_484fb0_slot(selected: i32, packed: i32) -> Option<i32> {
    let scaled = selected.checked_mul(196)?;
    let quarter = scaled / 4;
    quarter.checked_add(7i32.checked_mul(packed >> 16)?)
}

/// `sub_484FB0`: accepts an inventory value at the computed slot only while
/// the unsigned word is `<= 0x12` (18), exactly like the decompiled compare.
pub fn sub_484fb0_lookup(entries: &[u32], selected: i32, packed: i32) -> Option<u32> {
    let index = usize::try_from(sub_484fb0_slot(selected, packed)?).ok()?;
    let value = *entries.get(index)?;
    (value <= 0x12).then_some(value)
}

/// Slot used by `sub_485100`: `42 * selected + 7 * high16(packed)`.
pub fn sub_485100_slot(selected: i32, packed: i32) -> Option<i32> {
    selected
        .checked_mul(42)?
        .checked_add(7i32.checked_mul(packed >> 16)?)
}

/// `sub_485100`: returns the category value and the signed high word used in
/// its `"%s %d"` suffix when category is at most 18.
pub fn sub_485100_lookup(
    entries: &[u32],
    selected: i32,
    packed: i32,
    suffix_packed: i32,
) -> Option<(u32, i32)> {
    let index = usize::try_from(sub_485100_slot(selected, packed)?).ok()?;
    let value = *entries.get(index)?;
    (value <= 0x12).then_some((value, suffix_packed >> 16))
}

/// `sub_485270`: the object exists (pointer check passed) and category fits
/// the same `<= 0x12` bound, then the summary is `(category, count)`.
pub fn sub_485270_summary(enabled: bool, category: u32, count: i32) -> Option<(u32, i32)> {
    (enabled && category <= 0x12).then_some((category, count))
}

// ---------------------------------------------------------------------------
// 0x0048B360
// ---------------------------------------------------------------------------

/// `sub_48B360` head label.  The C code passes `sub_487C70(...) - 1`.
pub fn sub_48b360_head_label(head: i32) -> String {
    format!("Head {}", head.wrapping_sub(1))
}

/// `sub_48B360` cell label for `sprintf("Cell(%d,%d)", i, row - 1)`.
pub fn sub_48b360_cell_label(column: i32, row: i32) -> String {
    format!("Cell({},{})", column, row.wrapping_sub(1))
}

/// Every cell label generated after the head row.  The C code advances the
/// row cursor by 40 after the head.
pub fn sub_48b360_labels(columns: i32, head: i32) -> (String, Vec<String>) {
    let labels = (0..columns.max(0))
        .map(|column| sub_48b360_cell_label(column, head))
        .collect();
    (sub_48b360_head_label(head), labels)
}

pub const SUB_48B360_HEAD_ROW_STEP: i32 = 40;

// ---------------------------------------------------------------------------
// 0x004940B0, 0x004945E0
// ---------------------------------------------------------------------------

/// Result of the pure part of `sub_4940B0`'s key handler.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Sub4940b0Result {
    pub return_code: i32,
    pub toggle_on: Option<bool>,
    /// Key forwarded to `sub_490620` (0x4800/0x4B00) or `sub_490950`
    /// (0x4D00/0x5000).
    pub navigation_key: Option<u16>,
}

/// `sub_4940B0`: enter toggles the boolean behind the option target, escape
/// turns it off with return code 2, and the four menu keys are forwarded only
/// once the option is enabled or already on.  Template and audio callbacks are
/// deliberately not invoked (partial port).
pub fn sub_4940b0_key(
    key: u16,
    flags: u8,
    option_enabled: bool,
    on: bool,
    trigger_ok: bool,
) -> Sub4940b0Result {
    if flags & 1 != 0 {
        return Sub4940b0Result::default();
    }
    if key == 13 && option_enabled && trigger_ok {
        return Sub4940b0Result {
            return_code: 0,
            toggle_on: Some(!on),
            navigation_key: None,
        };
    }
    if key == 27 && option_enabled && on {
        return Sub4940b0Result {
            return_code: 2,
            toggle_on: Some(false),
            navigation_key: None,
        };
    }
    if option_enabled && !on {
        return Sub4940b0Result::default();
    }
    let navigation_key = match key {
        0x4800 | 0x4b00 | 0x4d00 | 0x5000 => Some(key),
        _ => None,
    };
    Sub4940b0Result {
        return_code: 2,
        toggle_on: None,
        navigation_key,
    }
}

/// `sub_4945E0`: mode-1 / mode-2 activation byte transition.  Bit 0 and bit 7
/// are rewritten together through `0x81`; all other bits except bit 1 are
/// preserved by `& 0x7E`.
pub fn sub_4945e0_mode_flags(
    mode: u16,
    flags: u8,
    template_has_bit4: bool,
    menu_selector: u32,
    global_826518: u32,
) -> u8 {
    let mut result = flags;
    if mode == 1 {
        result &= 0x7e;
        if template_has_bit4 || menu_selector != 4 {
            result |= 0x81;
        }
    }
    if mode == 2 {
        result &= 0x7e;
        if global_826518 == 0 {
            result |= 0x81;
        }
    }
    result
}

/// Tail of `sub_4945E0`: clear the cached highlight bit, then copy bit 5 from
/// the active template row when the template index is not the sentinel 100.
pub fn sub_4945e0_template_highlight(flags: u8, template_valid: bool, template_flags: u32) -> u8 {
    let cleared = flags & !0x20;
    if template_valid {
        cleared | ((template_flags as u8) & 0x20)
    } else {
        cleared
    }
}

// ---------------------------------------------------------------------------
// 0x00496D90
// ---------------------------------------------------------------------------

/// Geometry computed by `sub_496D90` before its text-draw callbacks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sub496d90Layout {
    pub height: i32,
    pub anchor_y: i32,
    pub base_y: i32,
    pub primary_y: i32,
    pub secondary_y: i32,
    pub alpha: f32,
}

/// `sub_496D90`: flags bit 0x20 delegates elsewhere; otherwise the height is
/// 160 with bit 0x10 and 250 without.  The two y positions use the dumped
/// constants `-7.0` (`0x59761C`) and `-2.0` (`0x597628`).  Offsets in the C
/// body are packed signed words (`>> 16`).
pub fn sub_496d90_layout(
    flags: u8,
    packed_10: i32,
    field_100: i32,
    scale_1: f32,
    scale_2: f32,
) -> Option<Sub496d90Layout> {
    if flags & 0x20 != 0 {
        return None;
    }
    let flagged = flags & 0x10 != 0;
    let height = if flagged { 160 } else { 250 };
    let hi = packed_10 >> 16;
    let base_y = field_100 + hi;
    let anchor_y = if flagged { base_y + 105 } else { base_y };
    let primary_y = (anchor_y as f64
        + height as f64 * scale_1 as f64
        + f32::from_bits(0xc0e00000) as f64) as i32;
    let secondary_y =
        (base_y as f64 + height as f64 * scale_2 as f64 + f32::from_bits(0xc0000000) as f64) as i32;
    Some(Sub496d90Layout {
        height,
        anchor_y,
        base_y,
        primary_y,
        secondary_y,
        alpha: if flagged { 0.0 } else { 0.300_000_01 },
    })
}

// ---------------------------------------------------------------------------
// 0x0049D5A0
// ---------------------------------------------------------------------------

/// One bank of `sub_49D5A0`'s fade counters.  The body owns three four-value
/// banks and one single-value bank; all share this update rule.  `step` is the
/// dumped float at `0x5978F0` (`0x3c23d70a`, 0.01f).  The return value is
/// true when the counter reached 100 and the bank was cleared/reset.
pub fn sub_49d5a0_step(counter: &mut i32, values: &mut [f32; 4], step: f32) -> bool {
    if *counter == 0 {
        return false;
    }
    let next = counter.saturating_add(1);
    *counter = next;
    let factor = (1.0f64 - next as f64 * step as f64) as f32;
    let multiplier = factor.sqrt();
    for value in values.iter_mut() {
        *value *= multiplier;
    }
    if next >= 100 {
        values.fill(0.0);
        *counter = 0;
        true
    } else {
        false
    }
}

// ---------------------------------------------------------------------------
// 0x004A6F90
// ---------------------------------------------------------------------------

/// `sub_4A6F90`: set the option-highlight flag from the word at `+122`.
pub fn sub_4a6f90_focus_flag(has_items: bool, option_word: u16, flags: u8) -> u8 {
    if !has_items {
        return flags;
    }
    if option_word != 0 {
        flags | 0x20
    } else {
        flags & !0x20
    }
}

/// `sub_4A6F90`: adopt a keyboard pick only when it lies in `[0, count)` and
/// differs from the current row.
pub fn sub_4a6f90_pick(current: i32, count: i32, picked: Option<i32>) -> i32 {
    match picked {
        Some(value) if value >= 0 && value < count && value != current => value,
        _ => current,
    }
}

// ---------------------------------------------------------------------------
// 0x004B2750
// ---------------------------------------------------------------------------

/// `sub_4B2750`: temporarily clears bit 7 of the first byte, copies the ASCII
/// string, and restores the byte afterwards.  Negative signed first bytes are
/// displayed inside angle brackets.
pub fn sub_4b2750_format_entry(buffer: &mut [u8]) -> Option<String> {
    let end = buffer.iter().position(|&byte| byte == 0)?;
    let first = *buffer.first()?;
    let negative = first & 0x80 != 0;
    if negative {
        buffer[0] = first & 0x7f;
    }
    let mut text = String::from_utf8_lossy(&buffer[..end]).into_owned();
    if negative {
        buffer[0] = first;
        text = format!("<{}>", text);
    }
    Some(text)
}

/// `sub_4B2750`: frame visibility.  A one-row list never draws the frame; a
/// non-single-row list draws it when the auxiliary word is set or when the
/// last visible row lies past the loop window.
pub fn sub_4b2750_show_frame(
    row_count: u16,
    auxiliary_word: u16,
    last_row: i32,
    first_row: i32,
    visible_rows: i32,
) -> bool {
    row_count != 1 && (auxiliary_word != 0 || last_row > visible_rows + first_row)
}

pub const SUB_4B2750_SELECTED_COLOR: i32 = -7_307_136;

// ---------------------------------------------------------------------------
// 0x004B6900
// ---------------------------------------------------------------------------

/// Inputs to the deterministic part of `sub_4B6900`.  The real body also
/// allocates a 416-byte state and calls `sub_4B8160`; pointers are represented
/// by flags because this engine-only crate has no retail allocator.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sub4b6900Input {
    pub kind_field_198: i32,
    pub word_200: u16,
    pub word_112: u16,
    pub had_label_pointer: bool,
    pub dword_825d84: bool,
    pub scale_inputs: [f32; 6],
}

/// Deterministic state written by `sub_4B6900`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sub4b6900State {
    pub flags: u8,
    pub large_list: bool,
    pub label_table_present: bool,
    pub field_276: i32,
    pub field_244: i32,
    pub field_212: i32,
    pub field_262: u8,
    pub field_260: u8,
    pub field_259: u8,
    pub field_261: u8,
    pub field_208: u8,
    pub field_38: i16,
    pub field_40: i16,
    pub field_42: i16,
    pub field_44: i16,
    pub field_232: i32,
    pub field_236: i32,
    pub field_240: i32,
    pub field_228: i32,
    pub field_263: u8,
    pub scaled: [f32; 6],
    pub field_140: [i32; 3],
    pub field_156_override: Option<f32>,
    pub field_216: i32,
    pub field_220: i32,
    pub field_224: i32,
}

/// `sub_4B6900`: selector between the large and small list bodies is true for
/// kinds 1..3, 8..10, or word 200 in 11..13.  Scaling uses the dumped double
/// `0x598962` (`0x3f66c16c16c16c16`, 1/360); `dword_825D84` overrides the last
/// three scales with zero and writes `0.74f` (`0x3f3d70a4`) to field 156 for
/// every kind other than 5.
pub fn sub_4b6900_init(input: &Sub4b6900Input) -> Sub4b6900State {
    let kind = input.kind_field_198;
    let large_list =
        (1..=3).contains(&kind) || (8..=10).contains(&kind) || (11..=13).contains(&input.word_200);
    let scale = 1.0 / 360.0;
    let mut scaled = [0.0f32; 6];
    for (out, value) in scaled.iter_mut().zip(input.scale_inputs) {
        *out = (value as f64 * scale) as f32;
    }
    let mut field_156_override = None;
    if input.dword_825d84 {
        scaled[3] = 0.0;
        scaled[4] = 0.0;
        scaled[5] = 0.0;
        if input.word_200 != 5 {
            field_156_override = Some(f32::from_bits(0x3f3d70a4));
        }
    }
    Sub4b6900State {
        flags: 0x10 | 0x08,
        large_list,
        label_table_present: input.word_112 != 0,
        field_276: 0,
        field_244: 0,
        field_212: 255,
        field_262: 0,
        field_260: 0,
        field_259: 0,
        field_261: 1,
        field_208: 0,
        field_38: -1,
        field_40: -1,
        field_42: 0,
        field_44: 0,
        field_232: -1,
        field_236: -1,
        field_240: 0,
        field_228: -1,
        field_263: 0,
        scaled,
        field_140: [0; 3],
        field_156_override,
        field_216: 0,
        field_220: 0,
        field_224: 0,
    }
}

// ---------------------------------------------------------------------------
// 0x004B8900
// ---------------------------------------------------------------------------

/// `sub_4B8900` cases 3/8: `key % count` selects a four-byte entry from the
/// track table.  A zero count yields no entry (the C code skips the lookup).
pub fn sub_4b8900_indexed_color(table: &[[u8; 4]], key: u32) -> Option<[u8; 4]> {
    if table.is_empty() {
        return None;
    }
    table.get((key % table.len() as u32) as usize).copied()
}

/// The colour-return convention of `sub_4B8900`: cases 9/10/13 use the first
/// table entry, cases 3/8 use the modulo-selected entry.  Other kinds require
/// track/raster callbacks and intentionally return `None` here.
pub fn sub_4b8900_select_color(
    kind: u16,
    first_color: Option<[u8; 4]>,
    table: &[[u8; 4]],
    key: u32,
) -> Option<[u8; 4]> {
    match kind {
        3 | 8 => sub_4b8900_indexed_color(table, key),
        9 | 10 | 13 => first_color,
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// 0x004BAAA0
// ---------------------------------------------------------------------------

/// Fixed-point scaling of one menu-offset axis used at the end of
/// `sub_4BAAA0`: `(int)((double)delta * scale) >> 16`.  `delta` is a 16.16
/// coordinate difference, so `scale = 1.5` turns `100.0` into `150`.
pub fn sub_4baaa0_scale_delta(delta: i32, scale: f32) -> i32 {
    ((delta as f64 * scale as f64) as i32) >> 16
}

/// `sub_4BAAA0`: common final step computing `*a6 = *a5 - *a3` and the packed
/// result `*a7`.  The layout branches that choose `a3`/`a5` depend on the
/// original object's packed pixel fields and stay in the caller.
pub fn sub_4baaa0_axis_offset(start: i32, end: i32, scale: f32) -> Option<(i32, i32)> {
    let delta = end.checked_sub(start)?;
    Some((delta, sub_4baaa0_scale_delta(delta, scale)))
}

// ---------------------------------------------------------------------------
// 0x004BB080
// ---------------------------------------------------------------------------

/// `sub_4BB080`: progress fraction after the sign-bit test and clamp:
/// negative (bit 15 set) becomes zero, otherwise `min((i16)value, limit) /
/// limit`.  The C body computes this as a double ratio.
pub fn sub_4bb080_ratio(value: i32, limit: i32) -> Option<f64> {
    if limit <= 0 {
        return None;
    }
    let numerator = if value & 0x8000 != 0 {
        0
    } else {
        (value as i16 as i32).min(limit)
    };
    Some(numerator as f64 / limit as f64)
}

// ---------------------------------------------------------------------------
// 0x004BE620, 0x004BF6A0
// ---------------------------------------------------------------------------

/// `sub_4BE620`: left (19200) subtracts one and right (19712) adds one; the
/// result is clamped to the four entries 0..=3.  An initial `-1` becomes 0.
pub fn sub_4be620_move(current: i32, key: u16) -> i32 {
    match key {
        19712 => (current + 1).clamp(0, 3),
        19200 => (current - 1).clamp(0, 3),
        _ => current,
    }
}

/// `sub_4BF6A0`: list navigation uses the same right/left key values and
/// clamps to `0..=count - 1`.
pub fn sub_4bf6a0_move(current: i32, count: i32, key: u16) -> Option<i32> {
    if count <= 0 || (key != 19712 && key != 19200) {
        return None;
    }
    let candidate = if key == 19712 {
        current + 1
    } else {
        current - 1
    };
    Some(candidate.clamp(0, count - 1))
}

/// `sub_4BF6A0`: enter accepts the hovered row only inside the current list.
pub fn sub_4bf6a0_confirm(key: u16, enabled: bool, hovered: i32, count: i32) -> Option<u16> {
    (key == 13 && enabled && hovered >= 0 && hovered < count).then_some(hovered as u16)
}

// ---------------------------------------------------------------------------
// 0x004C29A0
// ---------------------------------------------------------------------------

/// Preset tables selected by `sub_4C29A0` (the C pointers `v16..v19`, `v13`,
/// `v14`, `v15` plus the `sub_4C2870` special table).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sub4c29a0Table {
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    DefaultSpecial,
    None,
}

/// `sub_4C29A0` table decision tree.  Global reset and `sub_4C2820` calls are
/// tracked separately by the engine and are not part of this predicate.
pub fn sub_4c29a0_pick(
    a1_nonzero: bool,
    global_5b9a54: u32,
    global_825d44: u32,
    menu_mode: u32,
    mode_82651c: u32,
    word_82650e: u16,
    word_7c4bf4: u32,
) -> Sub4c29a0Table {
    if a1_nonzero {
        return Sub4c29a0Table::A;
    }
    if global_5b9a54 != 0 {
        return if global_825d44 != 0 {
            Sub4c29a0Table::B
        } else {
            Sub4c29a0Table::None
        };
    }
    if menu_mode != 0 {
        if menu_mode == 1 {
            Sub4c29a0Table::C
        } else if mode_82651c == 2 {
            Sub4c29a0Table::D
        } else if word_82650e != 0 {
            Sub4c29a0Table::E
        } else {
            Sub4c29a0Table::F
        }
    } else if word_7c4bf4 == 4 {
        Sub4c29a0Table::DefaultSpecial
    } else {
        Sub4c29a0Table::G
    }
}

// ---------------------------------------------------------------------------
// 0x004C2D70
// ---------------------------------------------------------------------------

/// `sub_4C2D70`'s RGB distance.  The red channel wraps at 255 when its
/// absolute difference exceeds 127 (`0x42fe0000`); red is normalised by
/// 1/127 (`0x3c010204`) and green/blue by 1/255 (`0x3b808081`).  The weighted
/// components are `dr * old_green * 1.5`, `dg * old_blue`, `db * 255`.
pub fn sub_4c2d70_color_distance(first: [u8; 3], second: [u8; 3]) -> f64 {
    let mut dr = (first[0] as f32 - second[0] as f32).abs();
    let mut dg = (first[1] as f32 - second[1] as f32).abs();
    let mut db = (first[2] as f32 - second[2] as f32).abs();
    if dr > 127.0 {
        dr = 255.0 - dr;
    }
    dr *= f32::from_bits(0x3c01_0204);
    dg *= f32::from_bits(0x3b80_8081);
    db *= f32::from_bits(0x3b80_8081);
    let v10 = (dr as f64 * first[1] as f64 * 1.5) as f32;
    let v11 = dg * first[2] as f32;
    let v12 = db * 255.0;
    (((v11 * v11 + v10 * v10) + v12 * v12) as f64).sqrt()
}

// ---------------------------------------------------------------------------
// 0x004C41B0, 0x004C45C0, 0x004C4B30
// ---------------------------------------------------------------------------

/// Outcome of the slot-count arithmetic in `sub_4C41B0`.  `assigned` are the
/// fixed / racer entries, `human_slots` the requested additional slots
/// (`dword_7C4D54`), `extras` the AI fill (`dword_7C4D5C`) and `total` the
/// final `dword_7C4D44`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub4c41b0Plan {
    pub assigned: usize,
    pub human_slots: usize,
    pub extras: usize,
    pub total: usize,
}

/// `sub_4C41B0`: mode 0 seeds one entry, mode 1 seeds two, modes 2..4 seed
/// one entry per racer.  The requested slot count is clamped to `8 -
/// assigned`; when enabled and the readiness callback succeeds, the remaining
/// grid cells are filled with extras up to the eight-slot cap.
pub fn sub_4c41b0_grid_plan(
    racer_count: usize,
    mode: u32,
    requested: i32,
    allow_extras: bool,
    extras_ready: bool,
) -> Sub4c41b0Plan {
    let assigned = match mode {
        0 => 1,
        1 => 2,
        2..=4 => racer_count,
        _ => 0,
    }
    .min(8);
    let remaining = 8usize.saturating_sub(assigned);
    let human_slots = if requested < 0 {
        0
    } else {
        (requested as usize).min(remaining)
    };
    let extras = if allow_extras && extras_ready {
        8usize.saturating_sub(assigned + human_slots)
    } else {
        0
    };
    Sub4c41b0Plan {
        assigned,
        human_slots,
        extras,
        total: assigned + human_slots + extras,
    }
}

/// `sub_4C45C0`'s order-table initialisation.  When the header word is zero
/// the 17 entries receive the identity sequence 0..=16.  A non-zero header is
/// already seeded and left untouched.
pub fn sub_4c45c0_seed_order(header: &mut u16, order: &mut [u16; 17]) -> bool {
    if *header != 0 {
        return false;
    }
    for (index, value) in order.iter_mut().enumerate() {
        *value = index as u16;
    }
    *header = 17;
    true
}

/// `sub_4C4B30`'s slot fill plan.  Modes 0/1 seed 1/2 slots; racer modes seed
/// one slot per active rider.  Unlike `sub_4C41B0`, every free cell up to the
/// eight-slot limit is filled with extras.  The retry count is 4 below mode 2
/// and 2 otherwise.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub4c4b30Plan {
    pub assigned: usize,
    pub extra: usize,
    pub total: usize,
    pub retry_limit: u32,
}

pub fn sub_4c4b30_plan(active_riders: usize, mode: u32) -> Sub4c4b30Plan {
    let assigned = match mode {
        0 => 1,
        1 => 2,
        2..=4 => active_riders,
        _ => 0,
    }
    .min(8);
    let extra = 8usize.saturating_sub(assigned);
    Sub4c4b30Plan {
        assigned,
        extra,
        total: assigned + extra,
        retry_limit: if mode <= 1 { 4 } else { 2 },
    }
}

// ---------------------------------------------------------------------------
// 0x004D24C0
// ---------------------------------------------------------------------------

/// Float constants read by `sub_4D24C0` from the pairfinal image.
pub const SUB_4D24C0_HEADER_FACTOR: f32 = f32::from_bits(0x4000_0000); // 2.0
pub const SUB_4D24C0_ROW_FACTOR: f32 = f32::from_bits(0x4110_0000); // 9.0

/// The division performed at the end of `sub_4D24C0`'s row accumulation:
/// `(double)total / (double)denominator` narrowed back to `f32`.
pub fn sub_4d24c0_div(total: f32, denominator: i32) -> Option<f32> {
    (denominator != 0).then(|| ((total as f64) / (denominator as f64)) as f32)
}

/// `sub_4D24C0`'s five-row update: `row[3] = row[1] + rise`,
/// `row[2] = old row[0]`, `row[0] = old row[0] - scroll`.
pub fn sub_4d24c0_shift_row(row: &mut [f32; 4], rise: f32, scroll: i32) {
    let old_x = row[0];
    let old_y = row[1];
    row[3] = old_y + rise;
    row[2] = old_x;
    row[0] = old_x - scroll as f32;
}

// ---------------------------------------------------------------------------
// 0x004D3250
// ---------------------------------------------------------------------------

/// `sub_4D3250`: `fabs(speed) >= limit ? limit : fabs(speed)`.
pub fn sub_4d3250_speed_cap(speed: f32, limit: f32) -> f32 {
    let magnitude = speed.abs();
    if magnitude >= limit {
        limit
    } else {
        magnitude
    }
}

/// `sub_4D3250`: the two booleans that decide the bar outline branch.
pub fn sub_4d3250_variants(variation: u32) -> (bool, bool) {
    (
        variation == 3 || variation == 1,
        variation == 3 || variation == 2,
    )
}

/// `sub_4D3250`: speed-derived integer width multiplied by the dumped factor
/// `0x5998D7` (3.6f) or `0x5998DB` (2.2369f).
pub fn sub_4d3250_label_scale(capped_speed: f32, outline_variant: bool) -> i32 {
    let factor = if outline_variant {
        f32::from_bits(0x4066_6666)
    } else {
        f32::from_bits(0x400f_295f)
    };
    (capped_speed * factor) as i32
}

// ---------------------------------------------------------------------------
// 0x004D4490
// ---------------------------------------------------------------------------

/// `sub_4D4490`: gear byte minus one; `-1` becomes `R`, `0` becomes `N`, and
/// positive values become their ASCII digit.
pub fn sub_4d4490_gear_letter(gear_byte: u8) -> u8 {
    let gear = gear_byte as i32 - 1;
    if gear <= 0 {
        if gear == -1 {
            b'R'
        } else {
            b'N'
        }
    } else {
        (gear + 48) as u8
    }
}

/// `sub_4D4490`: the high-rpm flag is `5 * max_rpm / 6 < current_rpm`.
pub fn sub_4d4490_high_rpm(current_rpm: i32, max_rpm: i32) -> bool {
    5 * max_rpm / 6 < current_rpm
}

pub const SUB_4D4490_COLOR_BASE: i32 = -4_144_960;
pub const SUB_4D4490_COLOR_RED: i32 = -1_611_005_952;
pub const SUB_4D4490_COLOR_ORANGE: i32 = -1_610_941_952;

/// Colour selection at the end of `sub_4D4490`'s gauge block.
pub fn sub_4d4490_gauge_color(
    gear_byte: u8,
    position: i32,
    player_slot_matches: bool,
    pause_shift: bool,
    high_rpm: bool,
    last_gear_byte: u8,
) -> i32 {
    let gear = gear_byte as i32 - 1;
    let mut color = SUB_4D4490_COLOR_BASE;
    if position != 0 && player_slot_matches && !pause_shift {
        color = if position - 1 >= gear {
            SUB_4D4490_COLOR_RED
        } else {
            SUB_4D4490_COLOR_ORANGE
        };
    }
    if high_rpm && !pause_shift && last_gear_byte as i32 - 2 != gear {
        color = SUB_4D4490_COLOR_RED;
    }
    color
}

// ---------------------------------------------------------------------------
// 0x004D4E80
// ---------------------------------------------------------------------------

/// Text positions computed by `sub_4D4E80`.  The rectangle is in the original
/// `[y0, x0, y1, x1]` order returned by `sub_4CEED0(10, ...)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub4d4e80Layout {
    pub label: (i32, i32),
    pub timer: (i32, i32),
    pub extra: Option<(i32, i32)>,
}

/// `sub_4D4E80`: centers the first caption with `0.5` of the rectangle's x
/// span, the timer with the y span minus the two-pixel gap, and (when
/// requested) places a third line at `y1 - gap - height`.  The y arguments
/// already include the replay vertical shift (see `sub_4d4e80_replay_shift`).
pub fn sub_4d4e80_layout(
    y0: f32,
    x0: f32,
    y1: f32,
    x1: f32,
    gap: f32,
    label_width: i32,
    _label_height: i32,
    timer_width: i32,
    timer_height: i32,
    has_extra: bool,
) -> Sub4d4e80Layout {
    let center_x = ((x1 - x0) * 0.5 + x0) as i32;
    let label = (center_x - label_width / 2, y0 as i32);
    let timer_y = ((y1 - gap - y0) * 0.5 + y0 - timer_height as f32 / 2.0) as i32;
    let timer = (center_x - timer_width / 2, timer_y);
    let extra = has_extra.then_some((
        center_x - timer_width / 2,
        (y1 - gap - timer_height as f32) as i32,
    ));
    Sub4d4e80Layout {
        label,
        timer,
        extra,
    }
}

/// Replay player-one shift helper for `sub_4D4E80` / `sub_4D6BF0`:
/// `dword_853A9C * flt_5999C7`, where the dumped float is 0.5f.  Both
/// functions add this shift to the packed **y** pair (`y0`/`y1`), because
/// `sub_4CEED0` returns `[y0, x0, y1, x1]`.
pub fn sub_4d4e80_replay_shift(tick_scale: i32) -> f32 {
    ((tick_scale as f64) * (f32::from_bits(0x3f00_0000) as f64)) as f32
}

// ---------------------------------------------------------------------------
// 0x004D5370
// ---------------------------------------------------------------------------

/// Anchors of the two gauge grids in `sub_4D5370`.  `split_x` is the x origin
/// of the second six-cell group.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sub4d5370Anchors {
    pub x0: f32,
    pub y0: f32,
    pub split_x: f32,
    pub step_x: f32,
    pub step_y: f32,
}

/// `sub_4D5370`: `step_x = unit_x * 18` (`0x599A3B`), `step_y = unit_y * 32`
/// (`0x599A3F`), centred over 14 x steps; y starts at 10% of the height plus
/// another 50% for the second menu variant (`0x599A4B`, `0x599A53`).  Each of
/// the three x advances uses twice the step (`0x599A5F`), so the second group
/// starts eight steps after the first.
pub fn sub_4d5370_anchors(
    screen_width: i32,
    screen_height: i32,
    unit_x: f32,
    unit_y: f32,
    menu_variant: u8,
) -> Sub4d5370Anchors {
    let step_x = unit_x * 18.0f32;
    let step_y = unit_y * 32.0f32;
    let x0 = ((screen_width as f64 - (step_x * 14.0) as f64) * 0.5) as f32;
    let base_y = (screen_height as f64 * 0.1) as f32;
    let y0 = if menu_variant == 1 {
        (screen_height as f64 * 0.5 + base_y as f64) as f32
    } else {
        base_y
    };
    Sub4d5370Anchors {
        x0,
        y0,
        split_x: x0 + step_x * 8.0,
        step_x,
        step_y,
    }
}

// ---------------------------------------------------------------------------
// 0x004D6BF0
// ---------------------------------------------------------------------------

/// Original rectangle `[y0, x0, y1, x1]` (the `sub_4CEED0` order) after
/// `sub_4D6BF0`'s row-selection and replay-y shift adjustments.  The fallback
/// row preserves the y span and copies the fallback y0; x is unchanged.
pub fn sub_4d6bf0_rect(
    base: [f32; 4],
    fallback: Option<[f32; 4]>,
    replay_player_one: bool,
    tick_scale: i32,
) -> [f32; 4] {
    let mut rect = base;
    if let Some(other) = fallback {
        let y_span = rect[2] - rect[0];
        rect[0] = other[0];
        rect[2] = other[0] + y_span;
    }
    if replay_player_one {
        let shift = sub_4d4e80_replay_shift(tick_scale);
        rect[0] += shift;
        rect[2] += shift;
    }
    rect
}

/// `sub_4D6BF0` formats the lap suffix `"/%d"` only when the lap value is
/// positive; the position string `"%d"` is always prepared.
pub fn sub_4d6bf0_texts(lap: i32, position: i32) -> (Option<String>, String) {
    ((lap > 0).then(|| format!("/{}", lap)), position.to_string())
}

// ---------------------------------------------------------------------------
// 0x004D6FE0
// ---------------------------------------------------------------------------

/// Row quads produced by the list branch of `sub_4D6FE0`:
/// `[x, y, x + row_width, y + row_height, row_tag]`.
pub fn sub_4d6fe0_rows(
    x0: f32,
    y0: f32,
    unit_x: f32,
    y_gap: f32,
    count: usize,
    row_width: f32,
    row_height: f32,
    row_tags: &[f32],
) -> Vec<[f32; 5]> {
    let x = x0 + unit_x * f32::from_bits(0x4080_0000); // 4.0
    let mut y = y0 + y_gap;
    let mut rows = Vec::with_capacity(count.min(row_tags.len()));
    for index in 0..count.min(row_tags.len()) {
        rows.push([x, y, x + row_width, y + row_height, row_tags[index]]);
        y += row_height;
    }
    rows
}

// ---------------------------------------------------------------------------
// 0x004D7770
// ---------------------------------------------------------------------------

/// `sub_4D7770` label selection: kinds 1/2 and the single-item state copy the
/// translated string; otherwise the count is prefixed to it.
pub fn sub_4d7770_label(kind: u32, count: i32, text: &str) -> String {
    if kind == 1 || kind == 2 || count == 1 {
        text.to_owned()
    } else {
        format!("{} {}", count, text)
    }
}

/// `sub_4D7770` palette switch: kinds 4/5 use `-4144960`, 6/7 use
/// `-1610941952`, and all others use `-11513776`.
pub fn sub_4d7770_color(kind: u32) -> i32 {
    match kind {
        4 | 5 => -4_144_960,
        6 | 7 => -1_610_941_952,
        _ => -11_513_776,
    }
}

/// Consecutive y coordinates of `sub_4D7770`'s list rows: each row advances by
/// the dumped `flt_80BAFC` step.
pub fn sub_4d7770_row_ys(y_start: f32, row_step: f32, count: usize) -> Vec<f32> {
    let mut y = y_start;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        out.push(y);
        y += row_step;
    }
    out
}

// ---------------------------------------------------------------------------
// 0x004DF9C0
// ---------------------------------------------------------------------------

pub const SUB_4DF9C0_CURVATURE: f32 = f32::from_bits(0x4335_8f6f); // 181.56029
pub const SUB_4DF9C0_UV_STEP: f64 = 0.0625;
pub const SUB_4DF9C0_SCALE_STEP: f64 = 0.00390625; // 0x599D40

/// Project the four corners of a 16-unit grid cell through `sub_4DF9C0`'s
/// cylindrical mapping.  The decompiled body stores `v27 = sqrt(v7)` and
/// `v28 = sqrt(v8)` where `v7 = curvature^2 - x^2` and
/// `v8 = curvature^2 - (x + 16)^2` (confirmed by the `sqrt` calls at
/// `0x4dfb93` / `0x4dfba9`).  Each corner is `coordinate * curvature /
/// sqrt(curvature^2 - x^2) * scale + center`.  Returns `None` when a
/// denominator becomes non-positive or non-finite.
pub fn sub_4df9c0_cell(
    x: i32,
    y: i32,
    center_x: f32,
    center_y: f32,
    scale: f32,
) -> Option<[[f32; 2]; 4]> {
    let curvature = SUB_4DF9C0_CURVATURE;
    let squared = curvature * curvature;
    let x1 = x + 16;
    let y1 = y + 16;
    let denom_left = (squared - (x as f32) * (x as f32)).sqrt();
    let denom_right = (squared - (x1 as f32) * (x1 as f32)).sqrt();
    if !denom_left.is_finite()
        || !denom_right.is_finite()
        || denom_left == 0.0
        || denom_right == 0.0
    {
        return None;
    }
    let project =
        |axis: f32, denom: f32| -> f32 { ((axis * curvature) / denom) * scale + center_x };
    let project_y =
        |axis: f32, denom: f32| -> f32 { ((axis * curvature) / denom) * scale + center_y };
    Some([
        [
            project(x as f32, denom_left),
            project_y(y as f32, denom_left),
        ],
        [
            project(x1 as f32, denom_right),
            project_y(y as f32, denom_right),
        ],
        [
            project(x1 as f32, denom_right),
            project_y(y1 as f32, denom_right),
        ],
        [
            project(x as f32, denom_left),
            project_y(y1 as f32, denom_left),
        ],
    ])
}

/// `sub_4DF9C0`: cell scale is `cell_width * 1/256 * max(requested_scale, 1)`.
pub fn sub_4df9c0_scale(cell_width: i32, requested_scale: f32) -> f32 {
    (cell_width as f64 * SUB_4DF9C0_SCALE_STEP * requested_scale.max(1.0) as f64) as f32
}

// ---------------------------------------------------------------------------
// 0x004E9B50
// ---------------------------------------------------------------------------

/// Deltas extracted by `sub_4E9B50` from nine floats: the first vector is
/// `p[0..3] - p[3..6]`, the second is `p[6..9] - p[3..6]`.  The C body checks
/// literal `0.0 == second.x` and copies the identity block in that case.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sub4e9b50Deltas {
    pub left: [f32; 3],
    pub right: [f32; 3],
}

pub fn sub_4e9b50_deltas(points: &[f32; 9]) -> Sub4e9b50Deltas {
    Sub4e9b50Deltas {
        left: [
            points[0] - points[3],
            points[1] - points[4],
            points[2] - points[5],
        ],
        right: [
            points[6] - points[3],
            points[7] - points[4],
            points[8] - points[5],
        ],
    }
}

/// `sub_4E9B50` treats a zero first component of the right delta as the
/// identity-copy branch.
pub fn sub_4e9b50_is_identity(deltas: &Sub4e9b50Deltas) -> bool {
    deltas.right[0] == 0.0
}

// ---------------------------------------------------------------------------
// 0x004E9F60
// ---------------------------------------------------------------------------

/// Screen-local snapshot fields compared against cached bytes/words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub4e9f60PrimaryCache {
    pub byte_8217b7: u8,
    pub byte_821784: u8,
    pub word_821786: u16,
    pub byte_821793: u8,
    pub byte_8215d7_car: u8,
    pub byte_8215a4_car: u8,
    pub dword_8217b3: i32,
}

/// Current values read for the first comparison block of `sub_4E9F60`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub4e9f60PrimaryCurrent {
    pub dword_7c4b48: i32,
    pub racer_flag_10: bool,
    pub dword_7c4d3c: i32,
    pub word_826510: u16,
    pub name_byte: u8,
    pub name_matches: bool,
    pub v11_zero: bool,
    pub dword_8217b3: i32,
}

/// First dirty test in `sub_4E9F60`.  Bit 1 is extracted with the exact
/// `(u8)(byte << 6) >> 7` sequence and compared to the racer flag.
pub fn sub_4e9f60_primary_dirty(
    cache: &Sub4e9f60PrimaryCache,
    current: &Sub4e9f60PrimaryCurrent,
) -> bool {
    let bit1 = (cache.byte_8217b7 << 6) >> 7;
    (cache.byte_8217b7 & 1) as i32 != current.dword_7c4b48
        || bit1 != u8::from(current.racer_flag_10)
        || cache.byte_821784 as i32 != current.dword_7c4d3c
        || cache.word_821786 != current.word_826510
        || cache.byte_821793 != current.name_byte
        || !current.name_matches
        || !current.v11_zero
        || (cache.byte_8215d7_car & 1) as i32 != current.dword_7c4b48
        || cache.byte_8215a4_car as i32 != current.dword_7c4d3c
        || cache.dword_8217b3 != current.dword_8217b3
}

/// Cached fields of the controller block (`word_82650C != 0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub4e9f60ControllerCache {
    pub byte_821576: u8,
    pub byte_821577: u8,
    pub byte_821578: u8,
    pub byte_821579: u8,
    pub byte_82157a: u8,
    pub byte_82157c: u8,
    pub byte_821575: u8,
    pub dword_821580: i32,
    pub byte_821584: u8,
    pub memcmp_equal: bool,
    pub v11_zero: bool,
}

/// Current values expected by the second comparison block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub4e9f60ControllerCurrent {
    pub dword_7c4bf4: i32,
    pub dword_7c4ce4: i32,
    pub dword_7c4d38: i32,
    pub dword_7c4cec: i32,
    pub dword_7c4d04: i32,
    pub dword_7c4d00: i32,
    pub dword_7c4d0c: i32,
    pub dword_7c4cf4: i32,
    pub dword_7c4cfc: i32,
    pub dword_7c4cf8: i32,
    pub dword_7c4cf0: i32,
    pub dword_7c4bf0: i32,
    pub dword_7c4c9c: i32,
}

/// Second dirty test in `sub_4E9F60`: six bytes, bit 0 and bits 1..4
/// extracted through the decompiled left-shift sequences, two dwords, and a
/// 20-byte equality result.  The IO/resource update calls can be triggered by
/// this predicate but are not executed here.
pub fn sub_4e9f60_controller_dirty(
    cache: &Sub4e9f60ControllerCache,
    current: &Sub4e9f60ControllerCurrent,
) -> bool {
    let byte = cache.byte_821575;
    let mismatch = cache.byte_821576 as i32 != current.dword_7c4bf4
        || cache.byte_821577 as i32 != current.dword_7c4ce4
        || cache.byte_821578 as i32 != current.dword_7c4d38
        || cache.byte_821579 as i32 != current.dword_7c4cec
        || cache.byte_82157a as i32 != current.dword_7c4d04
        || cache.byte_82157c as i32 != current.dword_7c4d00
        || (byte & 1) as i32 != current.dword_7c4d0c
        || ((byte << 6) >> 7) as i32 != current.dword_7c4cf4
        || ((32u8.wrapping_mul(byte)) >> 7) as i32 != current.dword_7c4cfc
        || ((16u8.wrapping_mul(byte)) >> 7) as i32 != current.dword_7c4cf8
        || ((8u8.wrapping_mul(byte)) >> 7) as i32 != current.dword_7c4cf0
        || cache.dword_821580 != current.dword_7c4bf0
        || cache.byte_821584 as i32 != current.dword_7c4c9c
        || !cache.memcmp_equal
        || !cache.v11_zero;
    mismatch
}

// ---------------------------------------------------------------------------
// 0x004EF520, 0x004EF730
// ---------------------------------------------------------------------------

/// One nonzero FCE image descriptor from `sub_4EF520`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub4ef520Descriptor {
    pub pixel_offset: usize,
    pub width: u16,
    pub height: u16,
}

fn read_u16_le(data: &[u8], offset: usize) -> Option<u16> {
    let bytes: [u8; 2] = data.get(offset..offset + 2)?.try_into().ok()?;
    Some(u16::from_le_bytes(bytes))
}

fn read_u32_le(data: &[u8], offset: usize) -> Option<u32> {
    let bytes: [u8; 4] = data.get(offset..offset + 4)?.try_into().ok()?;
    Some(u32::from_le_bytes(bytes))
}

fn read_i32_le(data: &[u8], offset: usize) -> Option<i32> {
    Some(read_u32_le(data, offset)? as i32)
}

/// `sub_4EF520`: `a2` has a count at +16 and eight-byte descriptors from +24;
/// the second dword of each descriptor is a relative byte offset.  A record
/// holds width at +4, height at +6 and pixels at +19.  Zero width or height
/// yields `None` for that slot.
pub fn sub_4ef520_descriptors(data: &[u8]) -> Vec<Option<Sub4ef520Descriptor>> {
    let Some(count) = read_u32_le(data, 16).map(|value| value as usize) else {
        return Vec::new();
    };
    if count > 0x10000 {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(count);
    for index in 0..count {
        let entry = 16usize.saturating_add(index.saturating_mul(8));
        let relative = read_i32_le(data, entry + 4);
        let Some(record) = relative.and_then(|value| usize::try_from(value).ok()) else {
            out.push(None);
            continue;
        };
        let width = read_u16_le(data, record + 4).unwrap_or(0);
        let height = read_u16_le(data, record + 6).unwrap_or(0);
        if width == 0 || height == 0 {
            out.push(None);
        } else if record.checked_add(19).is_some()
            && record.checked_add(19).is_some_and(|end| end <= data.len())
        {
            out.push(Some(Sub4ef520Descriptor {
                pixel_offset: record + 19,
                width,
                height,
            }));
        } else {
            out.push(None);
        }
    }
    out
}

/// One active record found by `sub_4EF730`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub4ef730Record {
    pub width: u32,
    pub height: u32,
    pub pixel_word_offset: usize,
}

/// `sub_4EF730`: records start at `a2`; each has `width` and `height` dwords
/// and advances by `width * height + 2` dwords.  Zero-sized records are
/// skipped but still advance by two.  Width/height are sanity-capped here so
/// a malformed table can never exhaust memory or overflow indices.
pub fn sub_4ef730_records(data: &[u32], count: usize) -> Vec<Option<Sub4ef730Record>> {
    if count > 0x10000 {
        return Vec::new();
    }
    let mut cursor = 0usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let (Some(&width), Some(&height)) = (data.get(cursor), data.get(cursor + 1)) else {
            break;
        };
        if width == 0 || height == 0 {
            out.push(None);
            cursor = cursor.saturating_add(2);
            continue;
        }
        let pixel_count = match width.checked_mul(height) {
            Some(value) if value <= 16 * 1024 * 1024 => value as usize,
            _ => {
                out.push(None);
                break;
            }
        };
        out.push(Some(Sub4ef730Record {
            width,
            height,
            pixel_word_offset: cursor + 2,
        }));
        cursor = match cursor
            .checked_add(2)
            .and_then(|value| value.checked_add(pixel_count))
        {
            Some(value) => value,
            None => break,
        };
    }
    out
}

// ---------------------------------------------------------------------------
// 0x004EFB80
// ---------------------------------------------------------------------------

/// `sub_4EFB80`: the FCE image branch appends `00.tga` when format kind is 1
/// and a display is available; otherwise the archive path uses `.art`.
pub fn sub_4efb80_image_suffix(format_kind: u32, display_ok: bool, stem: &str) -> String {
    if format_kind == 1 && display_ok {
        format!("{}00.tga", stem)
    } else {
        format!("{}.art", stem)
    }
}

/// `sub_4EFB80`: palette entry `index % count`; a non-positive palette count
/// leaves `v9` null and is represented by `None`.  A negative remainder is
/// rejected rather than indexing before the array.
pub fn sub_4efb80_palette_color(colors: &[[u8; 4]], index: i32) -> Option<[u8; 4]> {
    if colors.is_empty() {
        return None;
    }
    let remainder = index % colors.len() as i32;
    if remainder < 0 {
        return None;
    }
    colors.get(remainder as usize).copied()
}

// ---------------------------------------------------------------------------
// 0x004F64E0
// ---------------------------------------------------------------------------

/// `sub_4F64E0`: planar distance from the two components at +0x14 and +0x1C,
/// computed in x87 extended precision and narrowed to `f32` at +0x19C.
pub fn sub_4f64e0_planar_distance(x: f32, y: f32) -> f32 {
    ((x as f64 * x as f64 + y as f64 * y as f64).sqrt()) as f32
}

/// `sub_4F64E0`: per-tick velocity addition selected by bit 3 of
/// `dword_7C4D30`.  The dumped floats are `0xbd7b22d1` (-0.0613125) and
/// `0xbe9cf5c3` (-0.3065625).
pub fn sub_4f64e0_coast_velocity(velocity_y: f32, coast_flag: bool) -> f32 {
    let delta = if coast_flag {
        f32::from_bits(0xbd7b_22d1)
    } else {
        f32::from_bits(0xbe9c_f5c3)
    };
    velocity_y + delta
}

// ---------------------------------------------------------------------------
// 0x0049D8F0
// ---------------------------------------------------------------------------

/// Outcome of the two-resource setup in `sub_49D8F0`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sub49d8f0Outcome {
    pub names: [String; 2],
    pub handles: [u32; 2],
    pub saved_mode: u32,
    pub init_calls: usize,
}

/// `sub_49D8F0`: saves the old `dword_5C3998`, selects mode 16, formats the
/// two preset names as `prefix + preset`, loads each handle and initialises
/// only nonzero handles, then restores the saved mode.  The allocator and
/// renderer callbacks are represented by closures; `sub_49D850` is not part
/// of this engine-only model.
pub fn sub_49d8f0_load<F, G>(
    prefix: &str,
    presets: &[&str; 2],
    saved_mode: u32,
    mut load: F,
    mut init: G,
) -> Sub49d8f0Outcome
where
    F: FnMut(&str) -> u32,
    G: FnMut(u32) -> u32,
{
    let mut names = [String::new(), String::new()];
    let mut handles = [0u32; 2];
    let mut init_calls = 0usize;
    // dword_5C3998 is set to 16 for the duration of the setup.
    let _mode_during_setup = 16u32;
    for index in 0..2 {
        names[index] = format!("{}{}", prefix, presets[index]);
        let handle = load(&names[index]);
        handles[index] = handle;
        if handle != 0 {
            let _renderer_surface = init(handle);
            init_calls += 1;
        }
    }
    // dword_5C3998 = v8 restores the saved value before returning it.
    Sub49d8f0Outcome {
        names,
        handles,
        saved_mode,
        init_calls,
    }
}

// ---------------------------------------------------------------------------
// 0x004EB5D0, 0x004EB870
// ---------------------------------------------------------------------------

/// `sub_4EB5D0` path construction: remembers the generated `carp.txt` path,
/// copies it, and replaces the basename with the literal `car.VIV`.
pub fn sub_4eb5d0_paths(directory_prefix: &str) -> Option<(String, String)> {
    let text_path = format!("{}carp.txt", directory_prefix);
    let separator = text_path.rfind(['\\', '/'])?;
    let mut viv_path = text_path[..=separator].to_owned();
    viv_path.push_str("car.VIV");
    Some((text_path, viv_path))
}

/// `sub_4EB870` racer-list slot bases: the first selection group uses
/// `i + 15`, the second uses `i + 23`.
pub fn sub_4eb870_row_bases(count: usize) -> (Vec<u16>, Vec<u16>) {
    let first = (0..count).map(|i| 15u16.wrapping_add(i as u16)).collect();
    let second = (0..count).map(|i| 23u16.wrapping_add(i as u16)).collect();
    (first, second)
}

/// `sub_4EB870` car inclusion test: not the `0xFFFF` sentinel, matches the
/// local car word, and `sub_472940` reports the car installed.
pub fn sub_4eb870_include_car(entry_car: u16, local_car: u16, installed: bool) -> bool {
    entry_car != 0xffff && entry_car == local_car && installed
}

// ---------------------------------------------------------------------------
// 0x004FE130
// ---------------------------------------------------------------------------

/// `sub_4FE130` rpm bands: `max - max/6` and `max - max/8` (the decompiled
/// `(v - 8*sign(v)) >> 3` is integer division by eight for positive rpm).
pub fn sub_4fe130_rpm_bands(max_rpm: i32) -> (i32, i32) {
    (max_rpm - max_rpm / 6, max_rpm - max_rpm / 8)
}

/// `sub_4FE130` candidate gears:
/// up = current unless at `max_gear - 1 - high_rpm`; down = current when
/// `gear <= 2` else gear - 1; second = current when `gear <= 3` else gear - 2.
pub fn sub_4fe130_candidates(gear: u8, max_gear: i32, high_rpm: bool) -> (i32, i32, i32) {
    let current = gear as i32;
    let up_limit = max_gear - 1 - i32::from(high_rpm);
    let up = if current >= up_limit {
        current
    } else {
        current + 1
    };
    let down = if current <= 2 { current } else { current - 1 };
    let second = if current <= 3 { current } else { current - 2 };
    (up, down, second)
}

/// Dumped comparison thresholds used in the two shift branches.
pub const SUB_4FE130_BRAKE_THRESHOLD: f32 = f32::from_bits(0x3f66_6666); // 0.9
pub const SUB_4FE130_SHIFT_THRESHOLD: f32 = f32::from_bits(0x3dcc_cccd); // 0.1
pub const SUB_4FE130_RECOVERY_THRESHOLD: f32 = f32::from_bits(0x3d4c_cccd); // 0.05

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batch213_selector_indices_and_thresholds_match_decompiled_words() {
        assert_eq!(sub_484fb0_slot(2, 3 << 16), Some(119));
        assert_eq!(sub_484fb0_slot(0, 12 << 16), Some(84));
        let mut entries = vec![0u32; 120];
        entries[119] = 17;
        assert_eq!(sub_484fb0_lookup(&entries, 2, 3 << 16), Some(17));
        entries[119] = 18;
        assert_eq!(sub_484fb0_lookup(&entries, 2, 3 << 16), Some(18));
        entries[119] = 19;
        assert_eq!(sub_484fb0_lookup(&entries, 2, 3 << 16), None);
        assert_eq!(sub_485100_slot(2, 5 << 16), Some(119));
        entries[119] = 12;
        assert_eq!(
            sub_485100_lookup(&entries, 2, 5 << 16, 7 << 16),
            Some((12, 7))
        );
        assert_eq!(sub_485270_summary(false, 4, 8), None);
        assert_eq!(sub_485270_summary(true, 18, 8), Some((18, 8)));
        assert_eq!(sub_485270_summary(true, 19, 8), None);
        assert_eq!(
            sub_48b360_labels(2, 4),
            (
                "Head 3".to_owned(),
                vec!["Cell(0,3)".into(), "Cell(1,3)".into()]
            )
        );
        assert_eq!(SUB_48B360_HEAD_ROW_STEP, 40);
    }

    #[test]
    fn batch213_menu_flags_and_key_actions_match_constants() {
        assert_eq!(
            sub_4940b0_key(13, 0, true, false, true).toggle_on,
            Some(true)
        );
        assert_eq!(sub_4940b0_key(13, 0, true, false, true).return_code, 0);
        let esc = sub_4940b0_key(27, 0, true, true, false);
        assert_eq!((esc.return_code, esc.toggle_on), (2, Some(false)));
        assert_eq!(
            sub_4940b0_key(0x4b00, 0, true, false, false),
            Sub4940b0Result::default()
        );
        assert_eq!(
            sub_4940b0_key(1, 1, true, false, true),
            Sub4940b0Result::default()
        );
        let nav = sub_4940b0_key(0x4d00, 0, false, false, false);
        assert_eq!(nav.return_code, 2);
        assert_eq!(nav.navigation_key, Some(0x4d00));
        assert_eq!(
            sub_4940b0_key(13, 0, false, false, false).navigation_key,
            None
        );

        assert_eq!(sub_4945e0_mode_flags(1, 0, false, 4, 0), 0);
        assert_eq!(sub_4945e0_mode_flags(1, 0, false, 3, 0), 0x81);
        assert_eq!(sub_4945e0_mode_flags(1, 0, true, 4, 0), 0x81);
        assert_eq!(sub_4945e0_mode_flags(1, 0x22, true, 4, 0), 0xa3);
        assert_eq!(sub_4945e0_mode_flags(2, 0x02, false, 0, 0), 0x83);
        assert_eq!(sub_4945e0_mode_flags(2, 0x02, false, 0, 1), 0x02);
        assert_eq!(sub_4945e0_mode_flags(7, 0x55, false, 0, 0), 0x55);
        assert_eq!(sub_4945e0_template_highlight(0x25, true, 0x3f), 0x25);
        assert_eq!(sub_4945e0_template_highlight(0x20, false, 0x3f), 0x00);
        assert_eq!(sub_4945e0_template_highlight(0x55, true, 0x00), 0x55);
    }

    #[test]
    fn batch213_status_bar_layout_and_fades_use_dumped_constants() {
        let plain = sub_496d90_layout(0, 100 << 16, 500, 0.5, 0.25).unwrap();
        assert_eq!(
            (
                plain.height,
                plain.anchor_y,
                plain.base_y,
                plain.primary_y,
                plain.secondary_y
            ),
            (250, 600, 600, 718, 660)
        );
        assert_eq!(plain.alpha.to_bits(), 0.300_000_01f32.to_bits());
        let compact = sub_496d90_layout(0x10, 100 << 16, 500, 0.5, 0.25).unwrap();
        assert_eq!(
            (
                compact.height,
                compact.anchor_y,
                compact.primary_y,
                compact.secondary_y
            ),
            (160, 705, 778, 638)
        );
        assert_eq!(compact.alpha, 0.0);
        assert!(sub_496d90_layout(0x20, 0, 0, 0.0, 0.0).is_none());

        let step = f32::from_bits(0x3c23_d70a);
        assert_eq!(step, 0.009_999_999_776_482_582f32);
        let mut counter = 1;
        let mut values = [100.0, 50.0, 25.0, 10.0];
        assert!(!sub_49d5a0_step(&mut counter, &mut values, step));
        assert_eq!(counter, 2);
        let expected_multiplier = ((1.0f64 - 2.0 * step as f64) as f32).sqrt();
        for (value, original) in values.iter().zip([100.0, 50.0, 25.0, 10.0]) {
            assert!((*value - original * expected_multiplier).abs() < 1e-4);
        }
        let mut idle = 0;
        let mut idle_values = [1.0f32, 2.0, 3.0, 4.0];
        assert!(!sub_49d5a0_step(&mut idle, &mut idle_values, step));
        assert_eq!(idle_values, [1.0, 2.0, 3.0, 4.0]);
        let mut expiring = 99;
        let mut expire_values = [100.0f32; 4];
        assert!(sub_49d5a0_step(&mut expiring, &mut expire_values, step));
        assert_eq!((expiring, expire_values), (0, [0.0; 4]));
    }

    #[test]
    fn batch213_list_focus_entry_formatting_and_init_state_match() {
        assert_eq!(sub_4a6f90_focus_flag(false, 1, 0x25), 0x25);
        assert_eq!(sub_4a6f90_focus_flag(true, 1, 0x25), 0x25);
        assert_eq!(sub_4a6f90_focus_flag(true, 0, 0x25), 0x05);
        assert_eq!(sub_4a6f90_pick(2, 5, Some(4)), 4);
        assert_eq!(sub_4a6f90_pick(2, 5, Some(5)), 2);
        assert_eq!(sub_4a6f90_pick(2, 5, Some(2)), 2);
        assert_eq!(sub_4a6f90_pick(2, 5, Some(-1)), 2);
        assert_eq!(sub_4a6f90_pick(2, 5, None), 2);

        let mut plain = *b"A\0";
        assert_eq!(sub_4b2750_format_entry(&mut plain).as_deref(), Some("A"));
        let mut flagged = [0xc1u8, 0];
        assert_eq!(
            sub_4b2750_format_entry(&mut flagged).as_deref(),
            Some("<A>")
        );
        assert_eq!(flagged[0], 0xc1);
        assert!(!sub_4b2750_show_frame(1, 1, 10, 2, 7));
        assert!(sub_4b2750_show_frame(3, 1, 0, 2, 7));
        assert!(sub_4b2750_show_frame(3, 0, 10, 2, 7));
        assert!(!sub_4b2750_show_frame(3, 0, 9, 2, 7));
        assert_eq!(SUB_4B2750_SELECTED_COLOR, -7_307_136);

        let input = Sub4b6900Input {
            kind_field_198: 2,
            word_200: 0,
            word_112: 1,
            had_label_pointer: false,
            dword_825d84: false,
            scale_inputs: [360.0, 180.0, 90.0, 45.0, 0.0, -360.0],
        };
        let state = sub_4b6900_init(&input);
        assert!(state.large_list);
        assert!(state.label_table_present);
        assert_eq!(state.flags, 0x18);
        assert_eq!(state.scaled, [1.0, 0.5, 0.25, 0.125, 0.0, -1.0]);
        assert_eq!(state.field_212, 255);
        assert_eq!(
            (
                state.field_38,
                state.field_40,
                state.field_42,
                state.field_44,
                state.field_228,
                state.field_232,
                state.field_236,
                state.field_261
            ),
            (-1, -1, 0, 0, -1, -1, -1, 1)
        );
        let mut gated = input;
        gated.kind_field_198 = 5;
        gated.word_200 = 7;
        gated.word_112 = 0;
        gated.dword_825d84 = true;
        let gated_state = sub_4b6900_init(&gated);
        assert!(!gated_state.large_list);
        assert!(!gated_state.label_table_present);
        assert_eq!(gated_state.scaled[3..], [0.0, 0.0, 0.0]);
        assert_eq!(
            gated_state.field_156_override.map(f32::to_bits),
            Some(0x3f3d_70a4)
        );
        gated.word_200 = 5;
        assert!(sub_4b6900_init(&gated).field_156_override.is_none());

        let table = [[1u8, 2, 3, 4], [5, 6, 7, 8], [9, 10, 11, 12]];
        assert_eq!(
            sub_4b8900_select_color(3, None, &table, 7),
            Some([5, 6, 7, 8])
        );
        assert_eq!(
            sub_4b8900_select_color(9, Some(table[0]), &table, 7),
            Some(table[0])
        );
        assert_eq!(sub_4b8900_select_color(12, Some(table[0]), &table, 7), None);
        assert_eq!(sub_4b8900_select_color(8, None, &[], 7), None);
    }

    #[test]
    fn batch213_offset_ratio_navigation_and_color_match_match_formulas() {
        assert_eq!(sub_4baaa0_scale_delta(100 << 16, 1.5), 150);
        assert_eq!(sub_4baaa0_scale_delta(-(10 << 16), 1.5), -15);
        assert_eq!(
            sub_4baaa0_axis_offset(100 << 16, 200 << 16, 1.0),
            Some((100 << 16, 100))
        );
        assert!((sub_4bb080_ratio(10, 19).unwrap() - 10.0 / 19.0).abs() < 1e-15);
        assert_eq!(sub_4bb080_ratio(25, 19), Some(1.0));
        assert_eq!(sub_4bb080_ratio(0x8000, 19), Some(0.0));
        assert_eq!(sub_4bb080_ratio(-1, 19), Some(0.0));
        assert_eq!(sub_4bb080_ratio(1, 0), None);
        assert_eq!(sub_4be620_move(-1, 19712), 0);
        assert_eq!(sub_4be620_move(2, 19712), 3);
        assert_eq!(sub_4be620_move(3, 19712), 3);
        assert_eq!(sub_4be620_move(0, 19200), 0);
        assert_eq!(sub_4be620_move(2, 19200), 1);
        assert_eq!(sub_4be620_move(2, 99), 2);
        assert_eq!(sub_4bf6a0_move(2, 5, 19712), Some(3));
        assert_eq!(sub_4bf6a0_move(4, 5, 19712), Some(4));
        assert_eq!(sub_4bf6a0_move(0, 5, 19200), Some(0));
        assert_eq!(sub_4bf6a0_move(2, 5, 13), None);
        assert_eq!(sub_4bf6a0_move(2, 0, 19712), None);
        assert_eq!(sub_4bf6a0_confirm(13, true, 2, 5), Some(2));
        assert_eq!(sub_4bf6a0_confirm(13, true, 5, 5), None);
        assert_eq!(sub_4bf6a0_confirm(13, false, 2, 5), None);
        assert_eq!(sub_4bf6a0_confirm(27, true, 2, 5), None);

        assert_eq!(sub_4c29a0_pick(true, 0, 0, 0, 0, 0, 0), Sub4c29a0Table::A);
        assert_eq!(sub_4c29a0_pick(false, 1, 1, 0, 0, 0, 0), Sub4c29a0Table::B);
        assert_eq!(
            sub_4c29a0_pick(false, 1, 0, 0, 0, 0, 0),
            Sub4c29a0Table::None
        );
        assert_eq!(sub_4c29a0_pick(false, 0, 0, 1, 0, 0, 0), Sub4c29a0Table::C);
        assert_eq!(sub_4c29a0_pick(false, 0, 0, 2, 2, 0, 0), Sub4c29a0Table::D);
        assert_eq!(sub_4c29a0_pick(false, 0, 0, 2, 0, 1, 0), Sub4c29a0Table::E);
        assert_eq!(sub_4c29a0_pick(false, 0, 0, 2, 0, 0, 0), Sub4c29a0Table::F);
        assert_eq!(
            sub_4c29a0_pick(false, 0, 0, 0, 0, 0, 4),
            Sub4c29a0Table::DefaultSpecial
        );
        assert_eq!(sub_4c29a0_pick(false, 0, 0, 0, 0, 0, 0), Sub4c29a0Table::G);

        let distance = sub_4c2d70_color_distance([100, 200, 150], [50, 160, 140]);
        assert!((distance - 120.845_608_490_434_94).abs() < 1e-3);
        assert_eq!(sub_4c2d70_color_distance([3, 4, 5], [3, 4, 5]), 0.0);
        assert_eq!(sub_4c2d70_color_distance([0, 0, 0], [255, 0, 0]), 0.0);
    }

    #[test]
    fn batch213_grid_plans_seed_order_and_retry_counts_match_caps() {
        let plan = sub_4c41b0_grid_plan(8, 0, 8, false, false);
        assert_eq!(
            (plan.assigned, plan.human_slots, plan.extras, plan.total),
            (1, 7, 0, 8)
        );
        let plan = sub_4c41b0_grid_plan(8, 1, 8, false, false);
        assert_eq!((plan.assigned, plan.human_slots, plan.total), (2, 6, 8));
        let plan = sub_4c41b0_grid_plan(3, 2, 8, false, false);
        assert_eq!((plan.assigned, plan.human_slots, plan.total), (3, 5, 8));
        let plan = sub_4c41b0_grid_plan(8, 0, 2, true, true);
        assert_eq!(
            (plan.assigned, plan.human_slots, plan.extras, plan.total),
            (1, 2, 5, 8)
        );
        let plan = sub_4c41b0_grid_plan(8, 0, -1, true, true);
        assert_eq!(
            (plan.assigned, plan.human_slots, plan.extras, plan.total),
            (1, 0, 7, 8)
        );

        let mut header = 0;
        let mut order = [5u16; 17];
        assert!(sub_4c45c0_seed_order(&mut header, &mut order));
        assert_eq!(header, 17);
        assert_eq!(order, std::array::from_fn::<u16, 17, _>(|i| i as u16));
        assert!(!sub_4c45c0_seed_order(&mut header, &mut order));

        let plan = sub_4c4b30_plan(0, 0);
        assert_eq!(
            (plan.assigned, plan.extra, plan.total, plan.retry_limit),
            (1, 7, 8, 4)
        );
        let plan = sub_4c4b30_plan(0, 1);
        assert_eq!(
            (plan.assigned, plan.extra, plan.total, plan.retry_limit),
            (2, 6, 8, 4)
        );
        let plan = sub_4c4b30_plan(3, 2);
        assert_eq!(
            (plan.assigned, plan.extra, plan.total, plan.retry_limit),
            (3, 5, 8, 2)
        );
        let plan = sub_4c4b30_plan(3, 5);
        assert_eq!(
            (plan.assigned, plan.extra, plan.total, plan.retry_limit),
            (0, 8, 8, 2)
        );
    }

    #[test]
    fn batch213_row_shift_speed_and_gear_helpers_reproduce_constants() {
        assert_eq!(SUB_4D24C0_HEADER_FACTOR.to_bits(), 0x4000_0000);
        assert_eq!(SUB_4D24C0_ROW_FACTOR.to_bits(), 0x4110_0000);
        assert_eq!(sub_4d24c0_div(10.5, 2), Some(5.25));
        assert_eq!(sub_4d24c0_div(10.5, 0), None);
        let mut row = [100.0f32, 20.0, 7.0, 9.0];
        sub_4d24c0_shift_row(&mut row, 15.0, 8);
        assert_eq!(row, [92.0, 20.0, 100.0, 35.0]);

        assert_eq!(sub_4d3250_speed_cap(-12.0, 8.0), 8.0);
        assert_eq!(sub_4d3250_speed_cap(3.0, 8.0), 3.0);
        assert_eq!(sub_4d3250_speed_cap(8.0, 8.0), 8.0);
        assert_eq!(sub_4d3250_variants(1), (true, false));
        assert_eq!(sub_4d3250_variants(2), (false, true));
        assert_eq!(sub_4d3250_variants(3), (true, true));
        assert_eq!(sub_4d3250_variants(0), (false, false));
        assert_eq!(sub_4d3250_label_scale(5.0, true), 18);
        assert_eq!(sub_4d3250_label_scale(5.0, false), 11);
        assert_eq!(sub_4d3250_label_scale(10.0, true), 36);
        assert_eq!(sub_4d3250_label_scale(10.0, false), 22);

        assert_eq!(sub_4d4490_gear_letter(0), b'R');
        assert_eq!(sub_4d4490_gear_letter(1), b'N');
        assert_eq!(sub_4d4490_gear_letter(2), b'1');
        assert_eq!(sub_4d4490_gear_letter(5), b'4');
        assert!(!sub_4d4490_high_rpm(5000, 6000));
        assert!(sub_4d4490_high_rpm(5001, 6000));
        assert_eq!(
            sub_4d4490_gauge_color(3, 2, true, false, false, 4),
            SUB_4D4490_COLOR_ORANGE
        );
        assert_eq!(
            sub_4d4490_gauge_color(3, 4, true, false, false, 4),
            SUB_4D4490_COLOR_RED
        );
        assert_eq!(
            sub_4d4490_gauge_color(3, 0, true, false, false, 4),
            SUB_4D4490_COLOR_BASE
        );
        assert_eq!(
            sub_4d4490_gauge_color(3, 0, false, false, true, 5),
            SUB_4D4490_COLOR_RED
        );
        assert_eq!(
            sub_4d4490_gauge_color(3, 0, false, true, true, 5),
            SUB_4D4490_COLOR_BASE
        );
        assert_eq!(
            sub_4d4490_gauge_color(3, 0, false, false, true, 4),
            SUB_4D4490_COLOR_BASE
        );
    }

    #[test]
    fn batch213_hud_text_layouts_and_gauge_anchors_match_numbers() {
        let layout = sub_4d4e80_layout(20.0, 10.0, 60.0, 110.0, 4.0, 20, 10, 30, 12, true);
        assert_eq!(layout.label, (50, 20));
        assert_eq!(layout.timer, (45, 32));
        assert_eq!(layout.extra, Some((45, 44)));
        assert_eq!(sub_4d4e80_replay_shift(8), 4.0);
        assert_eq!(sub_4d4e80_replay_shift(1), 0.5);

        let anchors = sub_4d5370_anchors(640, 480, 1.0, 1.0, 0);
        assert_eq!((anchors.x0, anchors.y0), (194.0, 48.0));
        assert_eq!((anchors.step_x, anchors.step_y), (18.0, 32.0));
        assert_eq!(anchors.split_x, 338.0);
        assert_eq!(sub_4d5370_anchors(640, 480, 1.0, 1.0, 1).y0, 288.0);

        let rect = sub_4d6bf0_rect(
            [20.0, 10.0, 60.0, 110.0],
            Some([7.0, 5.0, 50.0, 99.0]),
            true,
            8,
        );
        assert_eq!(rect, [11.0, 10.0, 51.0, 110.0]);
        assert_eq!(
            sub_4d6bf0_rect([20.0, 10.0, 60.0, 110.0], None, true, 8),
            [24.0, 10.0, 64.0, 110.0]
        );
        assert_eq!(
            sub_4d6bf0_texts(3, 2),
            (Some("/3".to_owned()), "2".to_owned())
        );
        assert_eq!(sub_4d6bf0_texts(0, 8).0, None);

        let rows = sub_4d6fe0_rows(10.0, 20.0, 1.0, 3.0, 3, 100.0, 12.0, &[7.0, 8.0, 9.0]);
        assert_eq!(rows[0], [14.0, 23.0, 114.0, 35.0, 7.0]);
        assert_eq!(rows[1], [14.0, 35.0, 114.0, 47.0, 8.0]);
        assert_eq!(rows[2], [14.0, 47.0, 114.0, 59.0, 9.0]);
        assert_eq!(sub_4d7770_label(1, 9, "Name"), "Name");
        assert_eq!(sub_4d7770_label(2, 9, "Name"), "Name");
        assert_eq!(sub_4d7770_label(0, 1, "Name"), "Name");
        assert_eq!(sub_4d7770_label(0, 2, "Name"), "2 Name");
        assert_eq!(sub_4d7770_color(4), -4_144_960);
        assert_eq!(sub_4d7770_color(5), -4_144_960);
        assert_eq!(sub_4d7770_color(6), -1_610_941_952);
        assert_eq!(sub_4d7770_color(7), -1_610_941_952);
        assert_eq!(sub_4d7770_color(0), -11_513_776);
        assert_eq!(sub_4d7770_row_ys(3.0, 0.5, 3), [3.0, 3.5, 4.0]);
    }

    #[test]
    fn batch213_grid_projection_and_basis_deltas_match_curve_formula() {
        assert_eq!(SUB_4DF9C0_CURVATURE.to_bits(), 0x4335_8f6f);
        assert_eq!(SUB_4DF9C0_UV_STEP, 0.0625);
        assert_eq!(SUB_4DF9C0_SCALE_STEP, 0.00390625);
        let cell = sub_4df9c0_cell(0, 0, 320.0, 240.0, 1.0).unwrap();
        assert_eq!(cell[0], [320.0, 240.0]);
        assert!((cell[1][0] - 336.062_492_438_267_16).abs() < 1e-3);
        assert_eq!(cell[1][1], 240.0);
        assert!((cell[2][0] - 336.062_492_438_267_16).abs() < 1e-3);
        assert!((cell[2][1] - 256.062_492_438_267_16).abs() < 1e-3);
        assert_eq!(cell[3][0], 320.0);
        assert_eq!(cell[3][1], 256.0);
        assert!(sub_4df9c0_cell(182, 0, 0.0, 0.0, 1.0).is_none());
        assert_eq!(sub_4df9c0_scale(256, 0.5), 1.0);
        assert_eq!(sub_4df9c0_scale(128, 2.0), 1.0);
        assert_eq!(sub_4df9c0_scale(256, 2.0), 2.0);

        let deltas = sub_4e9b50_deltas(&[0.0, 0.0, 0.0, 1.0, 2.0, 3.0, 7.0, 11.0, 13.0]);
        assert_eq!(deltas.left, [-1.0, -2.0, -3.0]);
        assert_eq!(deltas.right, [6.0, 9.0, 10.0]);
        assert!(!sub_4e9b50_is_identity(&deltas));
        assert!(sub_4e9b50_is_identity(&sub_4e9b50_deltas(&[0.0; 9])));
    }

    #[test]
    fn batch213_cached_screen_signature_dirty_predicates_match_bit_tests() {
        let cache = Sub4e9f60PrimaryCache {
            byte_8217b7: 0x03,
            byte_821784: 7,
            word_821786: 0x1234,
            byte_821793: 0x42,
            byte_8215d7_car: 0x05,
            byte_8215a4_car: 7,
            dword_8217b3: 9,
        };
        let current = Sub4e9f60PrimaryCurrent {
            dword_7c4b48: 1,
            racer_flag_10: true,
            dword_7c4d3c: 7,
            word_826510: 0x1234,
            name_byte: 0x42,
            name_matches: true,
            v11_zero: true,
            dword_8217b3: 9,
        };
        assert!(!sub_4e9f60_primary_dirty(&cache, &current));
        let mut bad_cache = cache;
        bad_cache.byte_8217b7 = 0x01;
        assert!(sub_4e9f60_primary_dirty(&bad_cache, &current));
        let mut bad_current = current;
        bad_current.name_byte = 0x43;
        assert!(sub_4e9f60_primary_dirty(&cache, &bad_current));
        bad_current = current;
        bad_current.v11_zero = false;
        assert!(sub_4e9f60_primary_dirty(&cache, &bad_current));

        let cache2 = Sub4e9f60ControllerCache {
            byte_821576: 1,
            byte_821577: 2,
            byte_821578: 3,
            byte_821579: 4,
            byte_82157a: 5,
            byte_82157c: 6,
            byte_821575: 0x1f,
            dword_821580: 11,
            byte_821584: 10,
            memcmp_equal: true,
            v11_zero: true,
        };
        let current2 = Sub4e9f60ControllerCurrent {
            dword_7c4bf4: 1,
            dword_7c4ce4: 2,
            dword_7c4d38: 3,
            dword_7c4cec: 4,
            dword_7c4d04: 5,
            dword_7c4d00: 6,
            dword_7c4d0c: 1,
            dword_7c4cf4: 1,
            dword_7c4cfc: 1,
            dword_7c4cf8: 1,
            dword_7c4cf0: 1,
            dword_7c4bf0: 11,
            dword_7c4c9c: 10,
        };
        assert!(!sub_4e9f60_controller_dirty(&cache2, &current2));
        let mut bad2 = cache2;
        bad2.byte_821575 = 0x0f;
        assert!(sub_4e9f60_controller_dirty(&bad2, &current2));
        bad2 = cache2;
        bad2.memcmp_equal = false;
        assert!(sub_4e9f60_controller_dirty(&bad2, &current2));
        let mut bad_current2 = current2;
        bad_current2.dword_7c4cfc = 0;
        assert!(sub_4e9f60_controller_dirty(&cache2, &bad_current2));
    }

    #[test]
    fn batch213_fce_descriptors_records_and_palette_match_layouts() {
        let mut data = vec![0u8; 80];
        data[16..20].copy_from_slice(&2u32.to_le_bytes());
        data[20..24].copy_from_slice(&32i32.to_le_bytes());
        data[28..32].copy_from_slice(&48i32.to_le_bytes());
        data[36..38].copy_from_slice(&5u16.to_le_bytes());
        data[38..40].copy_from_slice(&7u16.to_le_bytes());
        let descriptors = sub_4ef520_descriptors(&data);
        assert_eq!(descriptors.len(), 2);
        assert_eq!(
            descriptors[0],
            Some(Sub4ef520Descriptor {
                pixel_offset: 51,
                width: 5,
                height: 7
            })
        );
        assert_eq!(descriptors[1], None);

        let mut words = vec![0u32; 16];
        words[0] = 2;
        words[1] = 3;
        words[10] = 3;
        words[11] = 1;
        let records = sub_4ef730_records(&words, 3);
        assert_eq!(
            records,
            vec![
                Some(Sub4ef730Record {
                    width: 2,
                    height: 3,
                    pixel_word_offset: 2
                }),
                None,
                Some(Sub4ef730Record {
                    width: 3,
                    height: 1,
                    pixel_word_offset: 12
                })
            ]
        );
        assert_eq!(sub_4efb80_image_suffix(1, true, "car"), "car00.tga");
        assert_eq!(sub_4efb80_image_suffix(1, false, "car"), "car.art");
        assert_eq!(sub_4efb80_image_suffix(2, true, "car"), "car.art");
        let colors = [[1u8, 2, 3, 4], [5, 6, 7, 8], [9, 10, 11, 12]];
        assert_eq!(sub_4efb80_palette_color(&colors, 7), Some([5, 6, 7, 8]));
        assert_eq!(sub_4efb80_palette_color(&colors, -1), None);
        assert_eq!(sub_4efb80_palette_color(&[], 7), None);
    }

    #[test]
    fn batch213_velocity_resources_paths_and_ai_gear_windows_match() {
        assert_eq!(sub_4f64e0_planar_distance(3.0, 4.0), 5.0);
        assert!((sub_4f64e0_planar_distance(1.0, 2.0) - 5.0f32.sqrt()).abs() < 1e-6);
        assert_eq!(
            sub_4f64e0_coast_velocity(1.0, true),
            1.0 + f32::from_bits(0xbd7b_22d1)
        );
        assert_eq!(
            sub_4f64e0_coast_velocity(1.0, false),
            1.0 + f32::from_bits(0xbe9c_f5c3)
        );

        let sep = char::from(92);
        let prefix = format!("DATA{sep}CARS{sep}");
        let mut loads = 0usize;
        let mut inits = 0usize;
        let outcome = sub_49d8f0_load(
            &prefix,
            &["A", "B"],
            7,
            |name| {
                loads += 1;
                if name.ends_with('A') {
                    10
                } else {
                    0
                }
            },
            |handle| {
                inits += 1;
                handle + 1
            },
        );
        assert_eq!((loads, inits), (2, 1));
        assert_eq!(outcome.handles, [10, 0]);
        assert_eq!(outcome.names, [format!("{prefix}A"), format!("{prefix}B")]);
        assert_eq!((outcome.saved_mode, outcome.init_calls), (7, 1));

        let directory = format!("{prefix}mustang{sep}");
        assert_eq!(
            sub_4eb5d0_paths(&directory),
            Some((
                format!("{prefix}mustang{sep}carp.txt"),
                format!("{prefix}mustang{sep}car.VIV")
            ))
        );
        assert_eq!(
            sub_4eb5d0_paths("x/car"),
            Some(("x/carcarp.txt".to_owned(), "x/car.VIV".to_owned()))
        );
        assert_eq!(sub_4eb5d0_paths("carp"), None);
        assert_eq!(
            sub_4eb870_row_bases(3),
            (vec![15, 16, 17], vec![23, 24, 25])
        );
        assert!(sub_4eb870_include_car(4, 4, true));
        assert!(!sub_4eb870_include_car(0xffff, 0xffff, true));
        assert!(!sub_4eb870_include_car(4, 5, true));
        assert!(!sub_4eb870_include_car(4, 4, false));

        assert_eq!(sub_4fe130_rpm_bands(6000), (5000, 5250));
        assert_eq!(sub_4fe130_candidates(3, 5, false), (4, 2, 3));
        assert_eq!(sub_4fe130_candidates(3, 5, true), (3, 2, 3));
        assert_eq!(sub_4fe130_candidates(1, 5, false), (2, 1, 1));
        assert_eq!(sub_4fe130_candidates(5, 5, false), (5, 4, 3));
        assert_eq!(SUB_4FE130_BRAKE_THRESHOLD.to_bits(), 0x3f66_6666);
        assert_eq!(SUB_4FE130_SHIFT_THRESHOLD.to_bits(), 0x3dcc_cccd);
        assert_eq!(SUB_4FE130_RECOVERY_THRESHOLD.to_bits(), 0x3d4c_cccd);
    }
}
