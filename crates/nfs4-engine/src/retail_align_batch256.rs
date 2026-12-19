//! Retail alignment batch 256 (p2-r101).
//!
//! Each function below models the deterministic core of one previously
//! unclaimed retail function from the 4.50 executable.  Source addresses are
//! given in the doc comment of every item; the corresponding decompiled body
//! lives in `re/decompiled/all/<EA>_<name>.c`.  All numeric assertions are
//! derived from those decompiled formulas, never from rendered output.

// ---------------------------------------------------------------------------
// fn @ 0x0054E0E0 - keyboard hook key translation.
// ---------------------------------------------------------------------------

/// Result of the low-level keyboard hook: either forward the event or swallow
/// it with the translated key code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookOutcome {
    Next,
    Consume(u32),
}

/// `fn` (`0x0054E0E0`).  `code`, `wParam` and `lParam` are the hook
/// parameters.  `alt_menu` mirrors `dword_5C4338`, `enabled` mirrors
/// `dword_9ED64C`; `ctrl_down` is `GetAsyncKeyState(17) < 0`.  The optional
/// callback corresponds to `dword_5C433C(this, v5)` and may veto consumption.
pub fn sub_54e0e0_hook(
    code: i32,
    wparam: u32,
    lparam: u32,
    ctrl_down: bool,
    alt_menu: bool,
    enabled: bool,
    callback: Option<&mut dyn FnMut(u32) -> bool>,
) -> HookOutcome {
    if code != 0 || !enabled {
        return HookOutcome::Next;
    }
    let mapped = if alt_menu && (lparam & 0x2000_0000) != 0 {
        match wparam {
            9 => 15,
            27 => 1,
            _ if ctrl_down && wparam == 32 => 57,
            _ => return HookOutcome::Next,
        }
    } else if ctrl_down {
        if wparam != 27 {
            return HookOutcome::Next;
        }
        1
    } else {
        match wparam {
            91 | 92 | 93 | 44 => wparam,
            _ => return HookOutcome::Next,
        }
    };
    let mut consume = true;
    if let Some(callback) = callback {
        consume = callback(mapped);
    }
    if consume {
        HookOutcome::Consume(mapped)
    } else {
        HookOutcome::Next
    }
}

// ---------------------------------------------------------------------------
// sub_4010E0 @ 0x004010E0 - fatal error re-entrancy guard.
// ---------------------------------------------------------------------------

/// `sub_4010E0` (`0x004010E0`).  The body sets `dword_5ABC08 = 1` before it
/// formats or displays anything.  A second entry while that flag is set does
/// nothing at all.  Returns the text the first entry would have formatted.
pub fn sub_4010e0_enter(guard: &mut u8, message: Option<&str>) -> Option<String> {
    if *guard != 0 {
        return None;
    }
    *guard = 1;
    Some(message.unwrap_or("").to_string())
}

/// The normal path clears `dword_5ABC08` again before returning.
pub fn sub_4010e0_rearm(guard: &mut u8) {
    *guard = 0;
}

// ---------------------------------------------------------------------------
// sub_520B90 @ 0x00520B90 - results table row placement.
// ---------------------------------------------------------------------------

/// Row y coordinate: `i * v20[7] + v20[6] - v20[9]` (the same expression is
/// used for both the left and the right side of the row).
pub fn sub_520b90_row_y(index: i32, base: i32, step: i32, offset: i32) -> i32 {
    index
        .wrapping_mul(step)
        .wrapping_add(base)
        .wrapping_sub(offset)
}

/// Left column colour: `v21[126] & 4` selects `-256`, otherwise `-1`.
pub fn sub_520b90_row_color(low_bits_set: bool) -> i32 {
    if low_bits_set {
        -256
    } else {
        -1
    }
}

/// Right column branch: `v21[171] == 1` draws the joined time bar instead of
/// the two separate integer fields.
pub fn sub_520b90_bar(state: i32) -> bool {
    state == 1
}

// ---------------------------------------------------------------------------
// sub_51D7B0 @ 0x0051D7B0 - 248-byte streaming chunk sizes.
// ---------------------------------------------------------------------------

/// Chunk size used by the `word_82650C != 0` copy loop.
pub const SUB_51D7B0_CHUNK: i32 = 248;

/// `sub_51D7B0` (`0x0051D7B0`): the copy loop walks from
/// `&unk_7C54A4 - &unk_7C4BE0` down to zero, sending
/// `min(j, 248) + 1` bytes per call.  Returns the payload size of every chunk.
pub fn sub_51d7b0_chunk_sizes(span: i32) -> Vec<i32> {
    let mut remaining = span.abs();
    let mut sizes = Vec::new();
    while remaining > 0 {
        let n = remaining.min(SUB_51D7B0_CHUNK);
        sizes.push(n);
        remaining -= n;
    }
    sizes
}

// ---------------------------------------------------------------------------
// sub_5334F0 @ 0x005334F0 - palette-indexed tile expansion.
// ---------------------------------------------------------------------------

/// `v22 = (word@+6) * (word@+4)`, i.e. the product of the two dimensions
/// stored in the `123` ('{') tile header.
pub fn sub_5334f0_palette_count(width: u16, height: u16) -> i32 {
    width as i32 * height as i32
}

/// For header kind `123`, every input byte selects a 16-bit palette entry
/// (`*(_WORD *)(palette + 2 * index)`).
pub fn sub_5334f0_expand(indices: &[u8], palette: &[u16]) -> Vec<u16> {
    indices
        .iter()
        .map(|&index| palette.get(index as usize).copied().unwrap_or(0))
        .collect()
}

// ---------------------------------------------------------------------------
// sub_550E30 @ 0x00550E30 - surface format flags and depth threshold.
// ---------------------------------------------------------------------------

/// Builds the `v16` format word and the low byte of `v10`.
/// `v11_positive` is `v11 > 0`, `a5` is the surface flags argument and `a6`
/// is the creation-flags argument (`0x200` / `0x400` suppress the colour bits;
/// `a5 == 0` sets bit 12).
pub fn sub_550e30_format_flags(v11_positive: bool, a5: u32, a6: u32) -> (u32, u32) {
    let mut v16 = if v11_positive { 33 } else { 1 };
    let mut v10 = a6;
    if v11_positive {
        v10 = (a6 & !0xFF) | ((a6 | 0x18) & 0xFF);
    }
    if (a6 & 0x200) == 0 && (a6 & 0x400) == 0 {
        v16 |= 6;
        if a5 == 0 {
            v16 |= 0x1000;
        }
    }
    (v16, v10)
}

/// After creation, `v21[3] > 8` selects `0/0`, otherwise `255/255`.
pub fn sub_550e30_zbuffer_values(reported_depth: u32) -> (i32, i32) {
    if reported_depth > 8 {
        (0, 0)
    } else {
        (255, 255)
    }
}

// ---------------------------------------------------------------------------
// sub_51A710 @ 0x0051A710 - video mode table lookup.
// ---------------------------------------------------------------------------

/// Outcome of the mode-table lookup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VideoModeDecision {
    AlreadyCurrent,
    Apply { height: i32, fits: bool },
    OutOfRange,
}

/// `sub_51A710` (`0x0051A710`) clamps the requested index to at least one.
pub fn sub_51a710_clamp_mode(mode: i32) -> i32 {
    mode.max(1)
}

/// Selects the clamped mode.  `limit_field` is `dword_7C3D54`,
/// `item_height` is `*(v2 + 40*mode + 20)` and `item_tail` is
/// `*(v2 + 40*mode + 24)`.  `height = min(limit_field + 2, item_height)` and
/// `fits = item_tail >= height`.
pub fn sub_51a710_select(
    mode: i32,
    last_mode: i32,
    count: i32,
    limit_field: i32,
    item_height: i32,
    item_tail: i32,
) -> VideoModeDecision {
    let mode = sub_51a710_clamp_mode(mode);
    if mode == last_mode {
        return VideoModeDecision::AlreadyCurrent;
    }
    if mode > count {
        return VideoModeDecision::OutOfRange;
    }
    let height = limit_field.wrapping_add(2).min(item_height);
    let fits = item_tail >= height;
    VideoModeDecision::Apply { height, fits }
}

// ---------------------------------------------------------------------------
// sub_4458B0 @ 0x004458B0 - audio slot angle distribution.
// ---------------------------------------------------------------------------

/// Angle assigned to slot `k` out of `count`:
/// `base + k * span / (2 * count)` evaluated in double and stored as float.
pub fn sub_4458b0_angle(k: i32, count: i32, base: f64, span: f64) -> f32 {
    (base + (k as f64) * span / ((2 * count) as f64)) as f32
}

/// The `i`-th loop iteration computes the even angle `2i` first and then the
/// odd angle `2i + 1`.
pub fn sub_4458b0_slot_angles(count: i32, base: f64, span: f64) -> Vec<(f32, f32)> {
    (0..count)
        .map(|i| {
            (
                sub_4458b0_angle(2 * i, count, base, span),
                sub_4458b0_angle(2 * i + 1, count, base, span),
            )
        })
        .collect()
}

// ---------------------------------------------------------------------------
// sub_525210 @ 0x00525210 - two-slot command queue.
// ---------------------------------------------------------------------------

/// `v10 = result[5]; if (v10 > 1) v10 = 0;`
pub fn sub_525210_slot(slot: i32) -> usize {
    if slot > 1 {
        0
    } else {
        slot as usize
    }
}

/// Pushes an 8-dword record into the slot while `dword_87EE74[slot] < 18`.
/// Returns the new count and the record that was stored.
pub fn sub_525210_push(counts: &mut [u8], slot: usize, record: [i32; 8]) -> Option<([i32; 8], u8)> {
    let count = counts.get_mut(slot)?;
    if *count >= 18 {
        return None;
    }
    *count += 1;
    Some((record, *count))
}

// ---------------------------------------------------------------------------
// sub_4327B0 @ 0x004327B0 - block arena layout.
// ---------------------------------------------------------------------------

/// Bytes appended for the seven per-block count fields, in source order.
pub const SUB_4327B0_STAGE_SIZES: [i32; 7] = [12, 4, 24, 20, 20, 16, 16];

/// Arena addresses computed by the per-block loop.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArenaBlockLayout {
    pub stages: [i32; 8],
    pub polys: [i32; 11],
    pub end: i32,
}

/// `sub_4327B0` (`0x004327B0`).  Each stage advances the cursor by
/// `stage_items[k] * STAGE_SIZES[k]`; afterwards each of the eleven polygon
/// lists with a non-zero count reserves `13 * count` bytes, while a zero
/// count stores a null pointer.
pub fn sub_4327b0_layout(
    base: i32,
    stage_items: [i32; 7],
    poly_counts: [i32; 11],
) -> ArenaBlockLayout {
    let mut stages = [0; 8];
    stages[0] = base;
    let mut cursor = base;
    for k in 0..7 {
        cursor = cursor.wrapping_add(stage_items[k].wrapping_mul(SUB_4327B0_STAGE_SIZES[k]));
        stages[k + 1] = cursor;
    }
    let mut polys = [0; 11];
    for (j, &count) in poly_counts.iter().enumerate() {
        if count != 0 {
            polys[j] = cursor;
            cursor = cursor.wrapping_add(count.wrapping_mul(13));
        }
    }
    ArenaBlockLayout {
        stages,
        polys,
        end: cursor,
    }
}

// ---------------------------------------------------------------------------
// sub_4FC3F0 @ 0x004FC3F0 - network handshake waiting loop helpers.
// ---------------------------------------------------------------------------

/// The wait loop rescans when `dword_82651C == 2` and more than 64 ms have
/// elapsed since the previous retry.
pub fn sub_4fc3f0_retry_due(now: i32, last: i32) -> bool {
    now > last + 64
}

/// The loop only confirms the handshake when local and host versions match.
pub fn sub_4fc3f0_versions_equal(local: &str, host: &str) -> bool {
    local == host
}

/// Cancel conditions inside the loop: the callback's first non-zero result,
/// the abort byte, or the global error word.
pub fn sub_4fc3f0_aborted(callback_failed: bool, abort_byte: bool, error_word: bool) -> bool {
    callback_failed || abort_byte || error_word
}

// ---------------------------------------------------------------------------
// sub_52D150 @ 0x0052D150 - stream ring buffer compaction conditions.
// ---------------------------------------------------------------------------

/// Free space in the ring: `read - write - 1`.
pub fn sub_52d150_available(read: i32, write: i32) -> i32 {
    read.wrapping_sub(write).wrapping_sub(1)
}

/// The compaction branch is taken when `read <= write` and
/// `total - write - 8 < 0x2000`.
pub fn sub_52d150_should_compact(read: i32, write: i32, total: i32) -> bool {
    read <= write && total.wrapping_sub(write).wrapping_sub(8) < 0x2000
}

/// After choosing compaction, the move is allowed only when
/// `read - base >= (write - read) + 1`; otherwise status 2 is stored.
pub fn sub_52d150_compact_fits(read: i32, write: i32, base: i32) -> bool {
    read.wrapping_sub(base) >= write.wrapping_sub(read).wrapping_add(1)
}

// ---------------------------------------------------------------------------
// sub_52CF60 @ 0x0052CF60 - stream queue head selection.
// ---------------------------------------------------------------------------

/// How `sub_52CF60` advances the queue head.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamSelection {
    Stop,
    ReuseHead,
    Next(usize),
}

/// `sub_52CF60` (`0x0052CF60`).  `head` carries the node's `+4` kind and `+12`
/// next pointer.  No head stops with status 0; kind 1 reuses the node; a
/// non-null next pointer advances to it; otherwise it stops.
pub fn sub_52cf60_select(head: Option<(i32, Option<usize>)>) -> StreamSelection {
    let Some((kind, next)) = head else {
        return StreamSelection::Stop;
    };
    if kind == 1 {
        StreamSelection::ReuseHead
    } else if let Some(next) = next {
        StreamSelection::Next(next)
    } else {
        StreamSelection::Stop
    }
}

// ---------------------------------------------------------------------------
// sub_411B30 @ 0x00411B30 - steering / auto-pilot position stepping.
// ---------------------------------------------------------------------------

/// Whether the helper steps forward.  The decompiled comparison is
/// `dword_7C4CF0 != ((byte_1449 & 2) == 0)`.
pub fn sub_411b30_increasing(bit2_clear: bool, global_7c4cf0: i32) -> bool {
    global_7c4cf0 != i32::from(bit2_clear)
}

/// Steps the current position by four either upward (wrapping at `limit`)
/// or downward (wrapping at zero).
pub fn sub_411b30_wrap(current: i32, limit: i32, increasing: bool) -> i32 {
    if increasing {
        if current.wrapping_add(4) < limit {
            current + 4
        } else {
            current + 4 - limit
        }
    } else if current - 4 >= 0 {
        current - 4
    } else {
        limit + current - 4
    }
}

// ---------------------------------------------------------------------------
// sub_46DB00 @ 0x0046DB00 - device button capability enumeration.
// ---------------------------------------------------------------------------

/// Valid device indexes are `0..=16`; index 16 takes a recursive branch in
/// the original and is otherwise accepted.
pub fn sub_46db00_valid_slot(slot: i32) -> bool {
    (0..=16).contains(&slot)
}

/// Probes up to `j_limit` button ids while fewer than `limit` succeeded.
/// Every success sets bit `j` in the returned mask and increments the count.
pub fn sub_46db00_collect(
    limit: i32,
    j_limit: i32,
    mut present: impl FnMut(i32) -> bool,
) -> (i32, u32) {
    let mut found = 0;
    let mut bits = 0u32;
    let mut j = 0;
    while found < limit && j < j_limit {
        if present(j) {
            bits |= 1 << (j as u32);
            found += 1;
        }
        j += 1;
    }
    (found, bits)
}

// ---------------------------------------------------------------------------
// sub_4DDF90 @ 0x004DDF90 - HUD glyph metrics.
// ---------------------------------------------------------------------------

/// Computes the three stored metrics from the two stored rectangles:
/// `x = (x0+x1)*scale`, `y = (y0+y1)*scale`, and
/// `size = min(x1-x0, y1-y0) * scale * aspect`.
pub fn sub_4ddf90_metrics(
    x0: f32,
    x1: f32,
    y0: f32,
    y1: f32,
    scale: f32,
    aspect: f32,
) -> (f32, f32, f32) {
    (
        (x0 + x1) * scale,
        (y0 + y1) * scale,
        (x1 - x0).min(y1 - y0) * scale * aspect,
    )
}

// ---------------------------------------------------------------------------
// sub_4FBF90 @ 0x004FBF90 - master/slave sync timeout.
// ---------------------------------------------------------------------------

/// `v9 = a1 << 7; if (v9 != 0) v9 += now;`
pub fn sub_4fbf90_deadline(units: i32, now: i32) -> i32 {
    let mut deadline = units.wrapping_shl(7);
    if deadline != 0 {
        deadline = deadline.wrapping_add(now);
    }
    deadline
}

/// The polling loop treats `deadline != 0 && now > deadline` as expired.
/// `start_now` is the value of `dword_9E6D54` when the deadline was formed.
pub fn sub_4fbf90_expired(units: i32, start_now: i32, now: i32) -> bool {
    let deadline = sub_4fbf90_deadline(units, start_now);
    deadline != 0 && now > deadline
}

// ---------------------------------------------------------------------------
// sub_438790 @ 0x00438790 - slot angle line-up.
// ---------------------------------------------------------------------------

/// One pass of the slot placement loop from `start` up to `count`.
/// `base` is the sum of the four colour constants, `coeff` is `flt_5BCF0C`;
/// the first slot uses `dbl_592915` and the step uses `dbl_59291D`.
pub fn sub_438790_angles(
    base: f32,
    coeff: f32,
    dbl_a: f64,
    dbl_b: f64,
    count: i32,
    start: i32,
) -> Vec<f32> {
    let v0 = base as f64;
    let v1 = v0 + coeff as f64 * dbl_a;
    let mut angle = v1 as f32;
    let mut step = (v0 + coeff as f64 * dbl_b - v1) as f32;
    if count != 0 {
        step = ((v0 + coeff as f64 * dbl_b - v1) / count as f64) as f32;
    }
    let mut out = Vec::new();
    let mut i = start;
    while i < count {
        angle = (angle as f64 + step as f64) as f32;
        out.push(angle);
        i += 1;
    }
    out
}

// ---------------------------------------------------------------------------
// sub_539A70 @ 0x00539A70 - particle sprite size clamp.
// ---------------------------------------------------------------------------

/// `((int)(a6 * flt_5A9770) >> 9) + 15`, clamped to `[15, 143]`.
pub fn sub_539a70_radius(a6: f32, scale: f32) -> i32 {
    let quantized = ((a6 * scale) as i32) >> 9;
    (quantized + 15).clamp(15, 143)
}

/// The update is allowed when forced (`a5 != 0`) or the tick has advanced.
pub fn sub_539a70_gate(last_tick: i32, now: i32, forced: bool) -> bool {
    forced || now - last_tick > 0
}

// ---------------------------------------------------------------------------
// sub_5723A0 @ 0x005723A0 - local address discovery fallback.
// ---------------------------------------------------------------------------

/// Returns 1 when either the adapter query found an address or the hostname
/// resolved to an IPv4 address (`h_addrtype == 2 && h_length == 4`).
pub fn sub_5723a0_result(adapter_found: bool, host_ipv4: bool) -> i32 {
    i32::from(adapter_found || host_ipv4)
}

// ---------------------------------------------------------------------------
// sub_5286B0 @ 0x005286B0 - particle spin integration helpers.
// ---------------------------------------------------------------------------

/// `v11 = (double)(later_count - earlier_count) * factor`, stored as float.
pub fn sub_5286b0_progress(earlier: u32, later: u32, factor: f32) -> f32 {
    ((later.wrapping_sub(earlier) as f64) * factor as f64) as f32
}

/// Sign correction of the spin angle: outside `[lo, hi]` the magnitude is
/// kept while the sign is forced negative above `hi` and positive below `lo`.
pub fn sub_5286b0_align_sign(angle: f32, lo: f32, hi: f32) -> f32 {
    let magnitude = angle.abs();
    if angle <= hi {
        if angle >= lo {
            angle
        } else {
            magnitude
        }
    } else {
        -magnitude
    }
}

// ---------------------------------------------------------------------------
// sub_48C800 @ 0x0048C800 - versus/split-screen menu enable flags.
// ---------------------------------------------------------------------------

/// `(mode == 2 || mode == 4, mode == 1, mode == 3)` from `v26[2]`.
pub fn sub_48c800_mode_flags(mode: i32) -> (bool, bool, bool) {
    (mode == 2 || mode == 4, mode == 1, mode == 3)
}

/// Tick-direction flags only exist in race mode 3.  When `dword_728CC8` (or
/// `dword_728CCC`) is set the first flag wins, otherwise the second one does.
pub fn sub_48c800_tick_flags(race_mode: i32, variant_flag: i32) -> Option<(bool, bool)> {
    if race_mode != 3 {
        None
    } else if variant_flag != 0 {
        Some((true, false))
    } else {
        Some((false, true))
    }
}

/// When `row[1] == 0` the original clears every enable flag of that player.
pub fn sub_48c800_clear_disabled(row_visible: bool, flags: &mut [bool]) -> bool {
    if !row_visible {
        for flag in flags.iter_mut() {
            *flag = false;
        }
    }
    row_visible
}

// ---------------------------------------------------------------------------
// sub_435280 @ 0x00435280 - projected triangle clip classification.
// ---------------------------------------------------------------------------

/// The early cull test from the top of the function: all four edge
/// inequalities hold.  `e` is the twelve-float element and `px`/`pz` the two
/// projected vertex coordinates.
pub fn sub_435280_cull(px: f32, pz: f32, e: &[f32; 12]) -> bool {
    let c1 = (px - e[6]) * (e[5] - e[8]) >= (e[3] - e[6]) * (pz - e[8]);
    let c2 = (pz - e[5]) * (e[0] - e[3]) <= (px - e[3]) * (e[2] - e[5]);
    let c3 = (px - e[9]) * (e[8] - e[11]) >= (e[6] - e[9]) * (pz - e[11]);
    let c4 = (e[11] - e[2]) * (px - e[0]) >= (pz - e[2]) * (e[9] - e[0]);
    c1 && c2 && c3 && c4
}

/// Clip-code construction used four times at the end of `sub_435280`.
/// Values are the raw float bit patterns compared exactly as in the
/// decompiled integer comparisons: 16 for the depth range, then bit 8 / bit 4
/// for the y range and bit 1 / bit 2 for the x range.
pub fn sub_435280_clip_code(
    z_bits: i32,
    y_bits: i32,
    x_bits: i32,
    max_z_bits: i32,
    min_y_bits: i32,
    max_y_bits: i32,
    min_x_bits: i32,
    max_x_bits: i32,
) -> u8 {
    if z_bits < 0 || z_bits >= max_z_bits {
        return 16;
    }
    let mut code = 0u8;
    if y_bits < 0 || y_bits < min_y_bits {
        code = 8;
    } else if y_bits > max_y_bits {
        code = 4;
    }
    if x_bits < 0 || x_bits < min_x_bits {
        code |= 1;
    } else if x_bits > max_x_bits {
        code |= 2;
    }
    code
}

// ---------------------------------------------------------------------------
// sub_46BC80 / sub_46C310 @ 0x0046BC80 / 0x0046C310 - fade layer helpers.
// ---------------------------------------------------------------------------

/// One fade-layer blend: `(1.0 - field12) * mul + add`.
pub fn sub_46bc80_fade(field12: f32, mul: f32, add: f32) -> f32 {
    (1.0 - field12) * mul + add
}

/// The list walk processes the first node and then continues while the next
/// node's tag equals 3 (an empty list yields 0).  Returns how many nodes are
/// processed for the given tag sequence.
pub fn sub_46bc80_processed(tags: &[u16]) -> usize {
    if tags.is_empty() {
        return 0;
    }
    let mut processed = 1;
    while processed < tags.len() && tags[processed] == 3 {
        processed += 1;
    }
    processed
}

/// `sub_46C310` clears the 0x40 highlight bit after consuming it.
pub fn sub_46c310_consume_highlight(flags: u8) -> (u8, bool) {
    if flags & 0x40 != 0 {
        (flags & !0x40, true)
    } else {
        (flags, false)
    }
}

// ---------------------------------------------------------------------------
// sub_5283A0 @ 0x005283A0 - speech bank volume ratio.
// ---------------------------------------------------------------------------

/// The ratio is `field / dword_5BF320[36 * slot]`, optionally raised by the
/// distance bonus, and finally capped at 1.0.  Slot zero or the special
/// console slot always returns 1.0.
pub fn sub_5283a0_ratio(
    numerator: f32,
    denominator: f32,
    slot: i32,
    console_console: bool,
    cars_in_race: i32,
    add: f32,
) -> f32 {
    if slot == 0 || (console_console && slot == 10) {
        return 1.0;
    }
    let mut ratio = numerator / denominator;
    if slot != 12 && cars_in_race > 1 {
        ratio += add;
    }
    ratio.min(1.0)
}

// ---------------------------------------------------------------------------
// sub_44E620 @ 0x0044E620 - HUD tag texture outcome.
// ---------------------------------------------------------------------------

/// Which texture pointer is selected after scanning the HUD tag bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TagIcon {
    B8,
    Dc,
}

/// Returns the texture choice and the saved flag.  With neither flag set the
/// original stores a null pointer at `+1644`.  With only the race flag set it
/// stores `Dc` and leaves `+1648` at 1; with both flags it stores `B8`.
pub fn sub_44e620_choice(race_flag: bool, color_flag: bool) -> (Option<TagIcon>, Option<i32>) {
    match (race_flag, color_flag) {
        (false, false) => (None, None),
        (false, true) => (Some(TagIcon::Dc), Some(1)),
        (true, true) => (Some(TagIcon::B8), Some(0)),
        (true, false) => (Some(TagIcon::Dc), Some(0)),
    }
}

// ---------------------------------------------------------------------------
// sub_543640 @ 0x00543640 - rotated quad corners and packed colour.
// ---------------------------------------------------------------------------

/// Builds the four corners around `(cx, cy)` from the half-extents
/// `(dx, dy) = (cos * r, sin * r)`, applies scale/offset, and returns them in
/// the order stored at `+64/+96/+128/+160`.
pub fn sub_543640_corners(
    cx: f32,
    cy: f32,
    dx: f32,
    dy: f32,
    sx: f32,
    tx: f32,
    sy: f32,
    ty: f32,
) -> [[f32; 2]; 4] {
    let points = [
        (cx - dx, cy + dy),
        (cx + dy, cy + dx),
        (cx + dx, cy - dy),
        (cx - dy, cy - dx),
    ];
    let mut out = [[0.0f32; 2]; 4];
    for (dst, (x, y)) in out.iter_mut().zip(points) {
        dst[0] = x * sx + tx;
        dst[1] = y * sy + ty;
    }
    out
}

/// `v44 = (v << 16) | (v << 24) | (v << 8) | v`, i.e. one byte replicated
/// into all four channels.
pub fn sub_543640_pack_color(byte: u32) -> u32 {
    let v = byte & 0xFF;
    (v << 16) | (v << 24) | (v << 8) | v
}

// ---------------------------------------------------------------------------
// sub_4CCCF0 @ 0x004CCCF0 - projected quad and colour scaling.
// ---------------------------------------------------------------------------

/// Four corners of the projected quad, all at depth `z`.
pub fn sub_4cccf0_quad(cx: f32, cy: f32, z: f32, dx: f32, dy: f32) -> [[f32; 3]; 4] {
    [
        [cx - dx, cy + dy, z],
        [cx + dy, cy + dx, z],
        [cx + dx, cy - dy, z],
        [cx - dy, cy - dx, z],
    ]
}

/// RGB555-ish colour scaling from the function tail:
/// `((102*(c & 0xFF00FF) >> 8) & 0x7F00FF) | (102*((c & 0xFF00FF00) >> 8) & 0x7F00FF00)`.
pub fn sub_4cccf0_scale_color(color: u32) -> u32 {
    let low = ((102u32.wrapping_mul(color & 0x00FF_00FF) >> 8) & 0x007F_00FF) & 0xFFFF_FFFF;
    let high = (102u32.wrapping_mul((color & 0xFF00_FF00) >> 8)) & 0x7F00_FF00;
    low | high
}

// ---------------------------------------------------------------------------
// sub_4161A0 @ 0x004161A0 - race position beeps and chip counters.
// ---------------------------------------------------------------------------

/// The chip-mode constant used by the beep pairs (`dword_5CCE24` is either
/// 0 or 1; other values leave the local uninitialised in the original).
pub fn sub_4161a0_chip_marker(chip_mode: i32) -> Option<i32> {
    match chip_mode {
        0 => Some(79),
        1 => Some(78),
        _ => None,
    }
}

/// Converts the scaled position to its beep id.  The float is truncated to an
/// integer for the 260..100 thresholds while `> 280` tests the float itself.
pub fn sub_4161a0_beep(speed: f32, factor: f32) -> Option<i32> {
    let scaled = speed * factor;
    let v8 = scaled as i32;
    if scaled > 280.0 {
        Some(100)
    } else if v8 > 260 {
        Some(99)
    } else if v8 > 240 {
        Some(98)
    } else if v8 > 220 {
        Some(97)
    } else if v8 > 200 {
        Some(96)
    } else if v8 > 180 {
        Some(95)
    } else if v8 > 160 {
        Some(94)
    } else if v8 > 140 {
        Some(93)
    } else if v8 > 120 {
        Some(92)
    } else if v8 > 100 {
        Some(91)
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// sub_468680 @ 0x00468680 - dialog row geometry.
// ---------------------------------------------------------------------------

/// Row y coordinate, shared by every row after the row counter is bumped:
/// `20 * row + y_base + 20`.
pub fn sub_468680_row_y(row: i32, y_base: i32) -> i32 {
    20 * row + y_base + 20
}

/// Centred x for a fixed-width control:
/// `(width >> 1) + left - (scaled_width >> 17)`.
pub fn sub_468680_centered_x(left: i32, width: i32, scaled_width: i32) -> i32 {
    (width >> 1) + left - (scaled_width >> 17)
}

// ---------------------------------------------------------------------------
// sub_413A80 @ 0x00413A80 - AI speech bank variant selector.
// ---------------------------------------------------------------------------

/// Selected voice variant arguments `(v19, v20, v21, v22)` of the
/// `sub_525210` call.  `a2 == 0` uses the single-bank variant;
/// `a2 == 2` the two-line variant; anything else the eight-way variant where
/// `a3 % 8` picks the 80-pixel rows for values 3..=5.
pub fn sub_413a80_variant(a2: i32, a3_mod8: u32) -> (i32, i32, i32, i32) {
    if a2 == 0 {
        (115, 64, 49152, 5)
    } else if a2 == 2 {
        (127, 64, 0, 6)
    } else {
        let v20 = if (3..=5).contains(&a3_mod8) { 80 } else { 64 };
        (127, v20, 0x3FFF, 5)
    }
}

// ---------------------------------------------------------------------------
// sub_40C5F0 @ 0x0040C5F0 - race state machine transitions.
// ---------------------------------------------------------------------------

/// The `default` arm: a set bit 0x20 in byte 504 jumps to state 2 and clears
/// both 1456/1460, otherwise state 1 is entered.
pub fn sub_40c5f0_default_state(flags_504: u8) -> (i32, bool) {
    if flags_504 & 0x20 != 0 {
        (2, true)
    } else {
        (1, false)
    }
}

/// Case 1 success: state 5, deadline `now + 320`, and flag 0x02 set.
pub fn sub_40c5f0_case1_enter(now: i32) -> (i32, i32, u8) {
    (5, now + 320, 2)
}

/// Case 4 marks byte 5 when the adjacent word is zero and the integer at +128
/// is greater than `1063675494` (the bits of 0.9f).
pub fn sub_40c5f0_case4_mark(word_420: u16, field_128_bits: i32) -> bool {
    word_420 == 0 && field_128_bits > 1_063_675_494
}

/// Case 5 transition to state 6.
#[allow(clippy::too_many_arguments)]
pub fn sub_40c5f0_case5_to_6(
    word_420: u16,
    speed: f64,
    speed_threshold: f64,
    position: f64,
    position_limit: f64,
    now: i32,
    deadline: i32,
) -> bool {
    word_420 == 0 && speed > speed_threshold && (position < position_limit || now > deadline)
}

// ---------------------------------------------------------------------------
// sub_44FC80 @ 0x0044FC80 - wrapped status line scan.
// ---------------------------------------------------------------------------

/// The error-bookkeeping branch runs when `dword_67616C == 0` and the code
/// returned by `sub_4E5530` is 90 (which decrements `dword_676168`).
pub fn sub_44fc80_recount(error_flag: i32, code: u32) -> bool {
    error_flag == 0 && code == 90
}

/// Finds the last ASCII space within the seven-character window ending at
/// `end` (inclusive), walking backwards.  Matches the inner
/// `for (j = i; i - 7 < j; --j)` search.
pub fn sub_44fc80_last_space(text: &[u8], end: usize) -> Option<usize> {
    let start = end.saturating_sub(6);
    let mut j = end.min(text.len().saturating_sub(1));
    loop {
        if text[j] == b' ' {
            return Some(j);
        }
        if j == start {
            return None;
        }
        j -= 1;
    }
}

// ---------------------------------------------------------------------------
// sub_533A80 @ 0x00533A80 - texture preference selection.
// ---------------------------------------------------------------------------

/// `(tchr, spk)` names selected by the `dword_8287C0 & 1` branch.
pub fn sub_533a80_texture_names(preferred: bool) -> (&'static str, &'static str) {
    if preferred {
        ("tchr", "spk8")
    } else {
        ("tchr_0", "spkb")
    }
}

/// The three glow descriptors get bit 3 set at the end of the load.
pub fn sub_533a80_mark_glow(flags: u8) -> u8 {
    flags | 8
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1.0e-4
    }

    #[test]
    fn sub_54e0e0_hook_translates_and_consumes() {
        use HookOutcome::{Consume, Next};
        let alt = 0x2000_0000;
        assert_eq!(
            sub_54e0e0_hook(0, 9, alt, false, true, true, None),
            Consume(15)
        );
        assert_eq!(
            sub_54e0e0_hook(0, 27, alt, true, true, true, None),
            Consume(1)
        );
        assert_eq!(sub_54e0e0_hook(0, 32, alt, false, true, true, None), Next);
        assert_eq!(
            sub_54e0e0_hook(0, 32, alt, true, true, true, None),
            Consume(57)
        );
        assert_eq!(
            sub_54e0e0_hook(0, 27, 0, true, false, true, None),
            Consume(1)
        );
        assert_eq!(sub_54e0e0_hook(0, 65, 0, true, false, true, None), Next);
        assert_eq!(
            sub_54e0e0_hook(0, 91, 0, false, false, true, None),
            Consume(91)
        );
        assert_eq!(
            sub_54e0e0_hook(0, 44, 0, false, false, true, None),
            Consume(44)
        );
        assert_eq!(sub_54e0e0_hook(1, 9, alt, false, true, true, None), Next);
        assert_eq!(sub_54e0e0_hook(0, 9, alt, false, true, false, None), Next);

        let mut deny = |_: u32| false;
        assert_eq!(
            sub_54e0e0_hook(0, 9, alt, false, true, true, Some(&mut deny)),
            Next
        );
        let mut seen = None;
        let mut allow = |value: u32| {
            seen = Some(value);
            true
        };
        assert_eq!(
            sub_54e0e0_hook(0, 9, alt, false, true, true, Some(&mut allow)),
            Consume(15)
        );
        assert_eq!(seen, Some(15));
    }

    #[test]
    fn sub_4010e0_guard_blocks_reentry_until_rearmed() {
        let mut guard = 0u8;
        assert_eq!(
            sub_4010e0_enter(&mut guard, Some("text")),
            Some("text".to_string())
        );
        assert_eq!(guard, 1);
        assert_eq!(sub_4010e0_enter(&mut guard, Some("again")), None);
        sub_4010e0_rearm(&mut guard);
        assert_eq!(guard, 0);
        assert_eq!(sub_4010e0_enter(&mut guard, None), Some(String::new()));
    }

    #[test]
    fn sub_520b90_rows_and_colors() {
        let ys: Vec<i32> = (0..4).map(|i| sub_520b90_row_y(i, 100, 12, 5)).collect();
        assert_eq!(ys, vec![95, 107, 119, 131]);
        assert_eq!(sub_520b90_row_color(true), -256);
        assert_eq!(sub_520b90_row_color(false), -1);
        assert!(sub_520b90_bar(1));
        assert!(!sub_520b90_bar(0));
        assert!(!sub_520b90_bar(2));
    }

    #[test]
    fn sub_51d7b0_chunks_cover_span() {
        assert_eq!(sub_51d7b0_chunk_sizes(600), vec![248, 248, 104]);
        assert_eq!(sub_51d7b0_chunk_sizes(248), vec![248]);
        assert_eq!(sub_51d7b0_chunk_sizes(496), vec![248, 248]);
        assert_eq!(sub_51d7b0_chunk_sizes(0), Vec::<i32>::new());
        assert_eq!(sub_51d7b0_chunk_sizes(-300), vec![248, 52]);
        assert_eq!(sub_51d7b0_chunk_sizes(600).iter().sum::<i32>(), 600);
    }

    #[test]
    fn sub_5334f0_palette_expansion() {
        assert_eq!(sub_5334f0_palette_count(2, 3), 6);
        assert_eq!(sub_5334f0_palette_count(4, 4), 16);
        let palette: Vec<u16> = (16..22).collect();
        assert_eq!(
            sub_5334f0_expand(&[0, 2, 5, 1], &palette),
            vec![16, 18, 21, 17]
        );
    }

    #[test]
    fn sub_550e30_surface_flags_and_depth() {
        assert_eq!(sub_550e30_format_flags(true, 0, 0), (0x1027, 0x18));
        assert_eq!(sub_550e30_format_flags(false, 0, 0), (0x1007, 0));
        assert_eq!(sub_550e30_format_flags(true, 1, 0x200), (0x21, 0x218));
        assert_eq!(sub_550e30_format_flags(true, 0, 0x800), (0x1027, 0x818));
        assert_eq!(sub_550e30_zbuffer_values(8), (255, 255));
        assert_eq!(sub_550e30_zbuffer_values(9), (0, 0));
    }

    #[test]
    fn sub_51a710_video_mode_selection() {
        assert_eq!(sub_51a710_clamp_mode(0), 1);
        assert_eq!(sub_51a710_clamp_mode(-5), 1);
        assert_eq!(sub_51a710_clamp_mode(4), 4);
        assert_eq!(
            sub_51a710_select(0, 99, 10, 100, 50, 60),
            VideoModeDecision::Apply {
                height: 50,
                fits: true
            }
        );
        assert_eq!(
            sub_51a710_select(3, 99, 10, 100, 50, 49),
            VideoModeDecision::Apply {
                height: 50,
                fits: false
            }
        );
        assert_eq!(
            sub_51a710_select(2, 2, 10, 100, 50, 60),
            VideoModeDecision::AlreadyCurrent
        );
        assert_eq!(
            sub_51a710_select(5, 99, 2, 0, 0, 0),
            VideoModeDecision::OutOfRange
        );
    }

    #[test]
    fn sub_4458b0_angles_are_evenly_spaced_pairs() {
        let pairs = sub_4458b0_slot_angles(3, 1.5, 24.0);
        let expected = [(1.5, 5.5), (9.5, 13.5), (17.5, 21.5)];
        for (got, want) in pairs.iter().zip(expected) {
            assert!(close(got.0, want.0));
            assert!(close(got.1, want.1));
        }
        assert!(close(sub_4458b0_angle(4, 2, 0.0, 8.0), 8.0));
    }

    #[test]
    fn sub_525210_queue_slot_and_capacity() {
        assert_eq!(sub_525210_slot(1), 1);
        assert_eq!(sub_525210_slot(2), 0);
        assert_eq!(sub_525210_slot(99), 0);
        let mut counts = [0u8, 0];
        for n in 1..=18 {
            let record = [n, 0, 2, 0, 3, 0, 4, n];
            let (stored, count) = sub_525210_push(&mut counts, 1, record).unwrap();
            assert_eq!(stored, record);
            assert_eq!(count, n as u8);
        }
        assert_eq!(counts, [0, 18]);
        assert_eq!(sub_525210_push(&mut counts, 1, [0; 8]), None);
        assert_eq!(sub_525210_push(&mut counts, 4, [0; 8]), None);
    }

    #[test]
    fn sub_4327b0_block_layout_offsets() {
        let layout = sub_4327b0_layout(
            1000,
            [2, 2, 4, 5, 6, 7, 8],
            [1, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0],
        );
        assert_eq!(
            layout.stages,
            [1000, 1024, 1032, 1128, 1228, 1348, 1460, 1588]
        );
        assert_eq!(layout.polys[0], 1588);
        assert_eq!(layout.polys[1], 0);
        assert_eq!(layout.polys[2], 1601);
        assert_eq!(layout.end, 1627);
    }

    #[test]
    fn sub_4fc3f0_handshake_helpers() {
        assert!(!sub_4fc3f0_retry_due(1064, 1000));
        assert!(sub_4fc3f0_retry_due(1065, 1000));
        assert!(sub_4fc3f0_versions_equal("v1.2", "v1.2"));
        assert!(!sub_4fc3f0_versions_equal("v1.2", "v1.3"));
        assert!(sub_4fc3f0_aborted(true, false, false));
        assert!(sub_4fc3f0_aborted(false, true, false));
        assert!(sub_4fc3f0_aborted(false, false, true));
        assert!(!sub_4fc3f0_aborted(false, false, false));
    }

    #[test]
    fn sub_52d150_ring_compaction_math() {
        assert_eq!(sub_52d150_available(100, 50), 49);
        assert!(!sub_52d150_should_compact(100, 50, 1000));
        assert!(sub_52d150_should_compact(20, 50, 1000));
        assert!(!sub_52d150_should_compact(20, 50, 100_000));
        assert!(!sub_52d150_compact_fits(20, 50, 0));
        assert!(!sub_52d150_compact_fits(25, 50, 0));
        assert!(sub_52d150_compact_fits(26, 50, 0));
    }

    #[test]
    fn sub_52cf60_stream_head_selection() {
        assert_eq!(sub_52cf60_select(None), StreamSelection::Stop);
        assert_eq!(
            sub_52cf60_select(Some((1, Some(9)))),
            StreamSelection::ReuseHead
        );
        assert_eq!(
            sub_52cf60_select(Some((2, Some(7)))),
            StreamSelection::Next(7)
        );
        assert_eq!(sub_52cf60_select(Some((2, None))), StreamSelection::Stop);
    }

    #[test]
    fn sub_411b30_step_wraps_both_directions() {
        assert!(sub_411b30_increasing(true, 0));
        assert!(!sub_411b30_increasing(true, 1));
        assert!(sub_411b30_increasing(false, 1));
        assert!(!sub_411b30_increasing(false, 0));
        assert_eq!(sub_411b30_wrap(10, 20, true), 14);
        assert_eq!(sub_411b30_wrap(16, 20, true), 0);
        assert_eq!(sub_411b30_wrap(18, 20, true), 2);
        assert_eq!(sub_411b30_wrap(10, 20, false), 6);
        assert_eq!(sub_411b30_wrap(4, 20, false), 0);
        assert_eq!(sub_411b30_wrap(2, 20, false), 18);
        assert_eq!(sub_411b30_wrap(0, 20, false), 16);
    }

    #[test]
    fn sub_46db00_button_masks() {
        assert!(sub_46db00_valid_slot(0));
        assert!(sub_46db00_valid_slot(16));
        assert!(!sub_46db00_valid_slot(-1));
        assert!(!sub_46db00_valid_slot(17));
        let (found, mask) = sub_46db00_collect(3, 5, |j| j % 2 == 0);
        assert_eq!((found, mask), (3, 0b10101));
        let (found, mask) = sub_46db00_collect(32, 32, |_| true);
        assert_eq!((found, mask), (32, u32::MAX));
        let (found, mask) = sub_46db00_collect(10, 4, |_| true);
        assert_eq!((found, mask), (4, 0b1111));
        let (found, mask) = sub_46db00_collect(3, 5, |_| false);
        assert_eq!((found, mask), (0, 0));
    }

    #[test]
    fn sub_4ddf90_hud_glyph_metrics() {
        let (x, y, size) = sub_4ddf90_metrics(0.2, 0.8, 0.1, 0.7, 0.5, 0.75);
        assert!(close(x, 0.5));
        assert!(close(y, 0.4));
        assert!(close(size, 0.225));
        let (x, y, size) = sub_4ddf90_metrics(1.0, 2.0, 3.0, 4.0, 0.5, 0.25);
        assert!(close(x, 1.5));
        assert!(close(y, 3.5));
        assert!(close(size, 0.125));
    }

    #[test]
    fn sub_4fbf90_sync_deadline() {
        assert_eq!(sub_4fbf90_deadline(0, 1000), 0);
        assert!(!sub_4fbf90_expired(0, 1000, 5000));
        assert_eq!(sub_4fbf90_deadline(2, 1000), 1256);
        assert!(!sub_4fbf90_expired(2, 1000, 1256));
        assert!(sub_4fbf90_expired(2, 1000, 1257));
        assert_eq!(sub_4fbf90_deadline(-1, 1000), 872);
    }

    #[test]
    fn sub_438790_slot_angles_follow_linear_step() {
        let out = sub_438790_angles(1.0, 2.0, 3.0, 8.0, 4, 1);
        let expected = [9.5f32, 12.0, 14.5];
        assert_eq!(out.len(), 3);
        for (got, want) in out.iter().zip(expected) {
            assert!(close(*got, want));
        }
        assert!(sub_438790_angles(1.0, 2.0, 3.0, 8.0, 4, 7).is_empty());
        assert!(sub_438790_angles(1.0, 2.0, 3.0, 8.0, 0, 0).is_empty());
    }

    #[test]
    fn sub_539a70_radius_and_gate() {
        assert_eq!(sub_539a70_radius(0.0, 1.0), 15);
        assert_eq!(sub_539a70_radius(7680.0, 1.0), 30);
        assert_eq!(sub_539a70_radius(65536.0, 1.0), 143);
        assert_eq!(sub_539a70_radius(1_000_000.0, 1.0), 143);
        assert_eq!(sub_539a70_radius(-10_000.0, 1.0), 15);
        assert!(sub_539a70_gate(5, 10, false));
        assert!(!sub_539a70_gate(10, 10, false));
        assert!(!sub_539a70_gate(10, 5, false));
        assert!(sub_539a70_gate(10, 5, true));
    }

    #[test]
    fn sub_5723a0_address_fallback_result() {
        assert_eq!(sub_5723a0_result(false, false), 0);
        assert_eq!(sub_5723a0_result(true, false), 1);
        assert_eq!(sub_5723a0_result(false, true), 1);
        assert_eq!(sub_5723a0_result(true, true), 1);
    }

    #[test]
    fn sub_5286b0_spin_helpers() {
        assert!(close(sub_5286b0_progress(10, 25, 0.5), 7.5));
        assert!(close(sub_5286b0_progress(0, 1, 0.25), 0.25));
        assert!(close(sub_5286b0_align_sign(3.0, -10.0, 10.0), 3.0));
        assert!(close(sub_5286b0_align_sign(-10.0, -10.0, 10.0), -10.0));
        assert!(close(sub_5286b0_align_sign(10.0, -10.0, 10.0), 10.0));
        assert!(close(sub_5286b0_align_sign(-20.0, -10.0, 10.0), 20.0));
        assert!(close(sub_5286b0_align_sign(20.0, -10.0, 10.0), -20.0));
    }

    #[test]
    fn sub_48c800_menu_enable_bits() {
        assert_eq!(sub_48c800_mode_flags(2), (true, false, false));
        assert_eq!(sub_48c800_mode_flags(4), (true, false, false));
        assert_eq!(sub_48c800_mode_flags(1), (false, true, false));
        assert_eq!(sub_48c800_mode_flags(3), (false, false, true));
        assert_eq!(sub_48c800_mode_flags(0), (false, false, false));
        assert_eq!(sub_48c800_tick_flags(3, 1), Some((true, false)));
        assert_eq!(sub_48c800_tick_flags(3, 0), Some((false, true)));
        assert_eq!(sub_48c800_tick_flags(2, 1), None);
        let mut flags = [true; 4];
        assert!(!sub_48c800_clear_disabled(false, &mut flags));
        assert_eq!(flags, [false; 4]);
        let mut flags = [true; 4];
        assert!(sub_48c800_clear_disabled(true, &mut flags));
        assert_eq!(flags, [true; 4]);
    }

    #[test]
    fn sub_435280_clip_and_cull() {
        assert_eq!(sub_435280_clip_code(10, 10, 10, 50, 0, 20, 0, 20), 0);
        assert_eq!(sub_435280_clip_code(-1, 10, 10, 50, 0, 20, 0, 20), 16);
        assert_eq!(sub_435280_clip_code(50, 10, 10, 50, 0, 20, 0, 20), 16);
        assert_eq!(sub_435280_clip_code(10, -1, 10, 50, 0, 20, 0, 20), 8);
        assert_eq!(sub_435280_clip_code(10, 21, 10, 50, 0, 20, 0, 20), 4);
        assert_eq!(sub_435280_clip_code(10, 10, -1, 50, 0, 20, 0, 20), 1);
        assert_eq!(sub_435280_clip_code(10, 10, 21, 50, 0, 20, 0, 20), 2);
        assert_eq!(sub_435280_clip_code(10, 21, 21, 50, 0, 20, 0, 20), 6);
        assert_eq!(sub_435280_clip_code(10, 4, 10, 50, 5, 20, 0, 20), 8);
        assert_eq!(sub_435280_clip_code(10, 10, 4, 50, 0, 20, 5, 20), 1);
        let zeros = [0.0f32; 12];
        assert!(sub_435280_cull(0.0, 0.0, &zeros));
        let mut edges = [0.0f32; 12];
        edges[5] = 1.0;
        edges[6] = 1.0;
        assert!(!sub_435280_cull(0.0, 0.0, &edges));
    }

    #[test]
    fn sub_46bc80_and_46c310_layer_helpers() {
        assert!(close(sub_46bc80_fade(0.25, 0.5, 0.1), 0.475));
        assert!(close(sub_46bc80_fade(0.0, 1.0, 0.0), 1.0));
        assert_eq!(sub_46bc80_processed(&[]), 0);
        assert_eq!(sub_46bc80_processed(&[4, 3, 3]), 3);
        assert_eq!(sub_46bc80_processed(&[3, 3, 4]), 2);
        assert_eq!(sub_46bc80_processed(&[3, 3, 3]), 3);
        assert_eq!(sub_46bc80_processed(&[4, 5, 3]), 1);
        assert_eq!(sub_46c310_consume_highlight(0x43), (0x03, true));
        assert_eq!(sub_46c310_consume_highlight(0x03), (0x03, false));
    }

    #[test]
    fn sub_5283a0_volume_ratio() {
        assert!(close(sub_5283a0_ratio(0.5, 1.0, 1, false, 1, 0.1), 0.5));
        assert!(close(sub_5283a0_ratio(2.0, 1.0, 1, false, 1, 0.1), 1.0));
        assert!(close(sub_5283a0_ratio(0.5, 1.0, 1, false, 2, 0.1), 0.6));
        assert!(close(sub_5283a0_ratio(0.5, 1.0, 1, false, 2, 0.6), 1.0));
        assert!(close(sub_5283a0_ratio(0.5, 1.0, 0, false, 2, 0.1), 1.0));
        assert!(close(sub_5283a0_ratio(0.5, 1.0, 10, true, 2, 0.1), 1.0));
        assert!(close(sub_5283a0_ratio(0.5, 1.0, 10, false, 2, 0.1), 0.6));
    }

    #[test]
    fn sub_44e620_tag_choice_table() {
        assert_eq!(sub_44e620_choice(false, false), (None, None));
        assert_eq!(sub_44e620_choice(false, true), (Some(TagIcon::Dc), Some(1)));
        assert_eq!(sub_44e620_choice(true, true), (Some(TagIcon::B8), Some(0)));
        assert_eq!(sub_44e620_choice(true, false), (Some(TagIcon::Dc), Some(0)));
    }

    #[test]
    fn sub_543640_quad_corners_and_color() {
        let corners = sub_543640_corners(10.0, 20.0, 2.0, 1.0, 2.0, 100.0, 0.5, 5.0);
        let expected = [
            [116.0f32, 15.5],
            [122.0, 16.0],
            [124.0, 14.5],
            [118.0, 14.0],
        ];
        for (got, want) in corners.iter().zip(expected) {
            assert!(close(got[0], want[0]));
            assert!(close(got[1], want[1]));
        }
        assert_eq!(sub_543640_pack_color(7), 0x0707_0707);
        assert_eq!(sub_543640_pack_color(0xAB), 0xABAB_ABAB);
    }

    #[test]
    fn sub_4cccf0_quad_and_color_scaling() {
        let quad = sub_4cccf0_quad(10.0, 20.0, 3.0, 2.0, 1.0);
        let expected = [
            [8.0f32, 21.0, 3.0],
            [11.0, 22.0, 3.0],
            [12.0, 19.0, 3.0],
            [9.0, 18.0, 3.0],
        ];
        for (got, want) in quad.iter().zip(expected) {
            for k in 0..3 {
                assert!(close(got[k], want[k]));
            }
        }
        assert_eq!(sub_4cccf0_scale_color(0x0080_4020), 0x0033_190C);
        assert_eq!(sub_4cccf0_scale_color(0xFFFF_FFFF), 0x6565_6565);
        assert_eq!(sub_4cccf0_scale_color(0x0102_0304), 0x0000_0101);
    }

    #[test]
    fn sub_4161a0_chip_and_beep_thresholds() {
        assert_eq!(sub_4161a0_chip_marker(0), Some(79));
        assert_eq!(sub_4161a0_chip_marker(1), Some(78));
        assert_eq!(sub_4161a0_chip_marker(2), None);
        assert_eq!(sub_4161a0_beep(290.0, 1.0), Some(100));
        assert_eq!(sub_4161a0_beep(280.0, 1.0), Some(99));
        assert_eq!(sub_4161a0_beep(270.0, 1.0), Some(99));
        assert_eq!(sub_4161a0_beep(260.0, 1.0), Some(98));
        assert_eq!(sub_4161a0_beep(241.0, 1.0), Some(98));
        assert_eq!(sub_4161a0_beep(221.0, 1.0), Some(97));
        assert_eq!(sub_4161a0_beep(201.0, 1.0), Some(96));
        assert_eq!(sub_4161a0_beep(181.0, 1.0), Some(95));
        assert_eq!(sub_4161a0_beep(161.0, 1.0), Some(94));
        assert_eq!(sub_4161a0_beep(141.0, 1.0), Some(93));
        assert_eq!(sub_4161a0_beep(121.0, 1.0), Some(92));
        assert_eq!(sub_4161a0_beep(101.0, 1.0), Some(91));
        assert_eq!(sub_4161a0_beep(100.0, 1.0), None);
        assert_eq!(sub_4161a0_beep(50.0, 2.0), None);
    }

    #[test]
    fn sub_468680_dialog_geometry() {
        assert_eq!(sub_468680_row_y(0, 165), 185);
        assert_eq!(sub_468680_row_y(1, 165), 205);
        assert_eq!(sub_468680_row_y(5, 165), 285);
        assert_eq!(sub_468680_centered_x(180, 280, 0), 320);
        assert_eq!(sub_468680_centered_x(180, 280, 1 << 17), 319);
        assert_eq!(sub_468680_centered_x(180, 280, 5 << 17), 315);
    }

    #[test]
    fn sub_413a80_voice_variants() {
        assert_eq!(sub_413a80_variant(0, 0), (115, 64, 49152, 5));
        assert_eq!(sub_413a80_variant(2, 7), (127, 64, 0, 6));
        for m in 0..8u32 {
            let expected_width = if (3..=5).contains(&m) { 80 } else { 64 };
            assert_eq!(sub_413a80_variant(1, m), (127, expected_width, 0x3FFF, 5));
        }
    }

    #[test]
    fn sub_40c5f0_state_machine_gates() {
        assert_eq!(sub_40c5f0_default_state(0), (1, false));
        assert_eq!(sub_40c5f0_default_state(0x20), (2, true));
        assert_eq!(sub_40c5f0_default_state(0x21), (2, true));
        assert_eq!(sub_40c5f0_case1_enter(500), (5, 820, 2));
        assert!(sub_40c5f0_case4_mark(0, 1_063_675_495));
        assert!(!sub_40c5f0_case4_mark(0, 1_063_675_494));
        assert!(!sub_40c5f0_case4_mark(1, 1_063_675_495));
        assert!(sub_40c5f0_case5_to_6(0, 0.8, 0.5, 1.0, 2.0, 100, 50));
        assert!(!sub_40c5f0_case5_to_6(0, 0.8, 0.5, 3.0, 2.0, 40, 50));
        assert!(sub_40c5f0_case5_to_6(0, 0.8, 0.5, 3.0, 2.0, 51, 50));
        assert!(!sub_40c5f0_case5_to_6(1, 0.8, 0.5, 1.0, 2.0, 100, 50));
        assert!(!sub_40c5f0_case5_to_6(0, 0.4, 0.5, 1.0, 2.0, 100, 50));
    }

    #[test]
    fn sub_44fc80_wrap_scan_and_recount() {
        assert!(sub_44fc80_recount(0, 90));
        assert!(!sub_44fc80_recount(1, 90));
        assert!(!sub_44fc80_recount(0, 89));
        assert_eq!(sub_44fc80_last_space(b"abc defgh", 8), Some(3));
        assert_eq!(sub_44fc80_last_space(b"abcdefgh", 8), None);
        assert_eq!(sub_44fc80_last_space(b"ab cdef", 6), Some(2));
        assert_eq!(sub_44fc80_last_space(b"abcdef", 9), None);
    }

    #[test]
    fn sub_533a80_preference_selection() {
        assert_eq!(sub_533a80_texture_names(true), ("tchr", "spk8"));
        assert_eq!(sub_533a80_texture_names(false), ("tchr_0", "spkb"));
        assert_eq!(sub_533a80_mark_glow(0x00), 0x08);
        assert_eq!(sub_533a80_mark_glow(0x81), 0x89);
    }
}
