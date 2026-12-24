//! Retail 4.50 alignment batch 189 (`0x00480000..0x00500000`).
//!
//! Each item was selected from `docs/data/function_inventory.json` with
//! `status = untouched`, `is_lib = false`, `is_thunk = false` and
//! `decompiled_ok = true`.  The Hex-Rays source lives in `re/decompiled/all/`
//! and is named after the retail address in the section headings below.
//!
//! Numeric constants tagged "pairfinal" were read from the process-memory dump
//! `build/rdc/pairfinal.full.bin` through
//! `build/rdc/pairfinal.full.bin.ranges.json`.  External engine callbacks and
//! heap ownership are represented by closures / plain Rust values; every item
//! contains deterministic numeric or bit-level assertions and no rendering
//! metric was used.

use nfs4_engine::retail_math::{retail_cos_turns, retail_sin_turns};

// ---------------------------------------------------------------------------
// 0x00491390 / 0x004911E0 / 0x004915B0 — layered UI callback dispatch
// ---------------------------------------------------------------------------

/// pairfinal `dword_5C2EB8` / `dword_5C2EB4` normal values (bits of
/// `1.5259022e-5` and `0.99998474`).
pub const SUB_491390_SMALL_SCALE_BITS: u32 = 931_135_616; // 0x37800080
/// pairfinal high-priority companion word (bits of `0.99998474`).
pub const SUB_491390_BIAS_BITS: u32 = 1_065_352_960; // 0x3f7fff00
/// pairfinal `flt_597356` = `0.015625` (`0x3c800000`).
pub const SUB_4911E0_DECAY: f32 = 0.015625;
/// pairfinal `flt_59735A` = `64.0` (`0x42800000`).
pub const SUB_4911E0_SCALE: f32 = 64.0;

/// One UI layer entry as walked by the `sub_491390` sibling routines.
#[derive(Clone, Debug, PartialEq)]
pub struct LayerEntry {
    /// Logical element index (used for the highlighted-entry test).
    pub index: i32,
    /// Priority read from the high word at `entry + 14`.
    pub priority: i16,
    /// Signed flag byte at `entry + 8`; negative entries are skipped.
    pub flags: i8,
    /// Horizontal offset (word at `entry + 12`).
    pub x: i16,
    /// Vertical offset (word at `entry + 14`).
    pub y: i16,
    /// Whether the can-draw callback slot (`entry + 68`) is populated.
    pub has_callback: bool,
    /// Free-form identifier returned to the caller's closure.
    pub id: i32,
}

/// `sub_491390`: constants installed for each priority level.
///
/// Levels above 4 use `(0x37800080, 0x3f7fff00)`; lower levels use
/// `(0x3f7fff00, 0)`.  The epilogue restores the first pair.
pub fn sub_491390_priority_constants(priority: i16) -> (u32, u32) {
    if priority > 4 {
        (SUB_491390_SMALL_SCALE_BITS, SUB_491390_BIAS_BITS)
    } else {
        (SUB_491390_BIAS_BITS, 0)
    }
}

/// `sub_491390` per-entry offset adjustment.
///
/// When either parent offset word (`a1 + 34`, `a1 + 36`) is non-zero the C
/// code doubles the x word and adds y to itself before invoking the callback.
/// Returns the on-screen words the callback observes.
pub fn sub_491390_entry_words(x: i16, y: i16, parent_offsets_present: bool) -> (i16, i16) {
    if parent_offsets_present {
        (x.wrapping_mul(2), y.wrapping_add(y))
    } else {
        (x, y)
    }
}

/// `sub_491390`: descending-priority walk with callback, returning the last
/// non-zero callback result.
///
/// `selection` is the highlighted element index (`None` stands for the
/// sentinel `0xFFFF` / `100`).  The callback sees the adjusted coordinates and
/// the entries are restored after every invocation, exactly as in the C.
pub fn sub_491390_run(
    entries: &mut [LayerEntry],
    parent_offsets_present: bool,
    selection: Option<i32>,
    mut callback: impl FnMut(&mut LayerEntry, bool) -> i32,
) -> i32 {
    let mut last = 0;
    let Some(max_priority) = entries.iter().map(|entry| entry.priority).max() else {
        return last;
    };
    let mut priority = max_priority;
    loop {
        for entry in entries.iter_mut() {
            if entry.priority != priority || !entry.has_callback || entry.flags < 0 {
                continue;
            }
            let (old_x, old_y) = (entry.x, entry.y);
            let (new_x, new_y) = sub_491390_entry_words(old_x, old_y, parent_offsets_present);
            entry.x = new_x;
            entry.y = new_y;
            let highlight = selection == Some(entry.index);
            let result = callback(entry, highlight);
            if result != 0 {
                last = result;
            }
            entry.x = old_x;
            entry.y = old_y;
        }
        if priority == i16::MIN {
            break;
        }
        if priority == 0 {
            break;
        }
        priority -= 1;
    }
    last
}

/// `sub_4911E0`: per-frame timer derived from `GetTickCount()`:
/// `(tick << 6) / 1000`, truncated to a 32-bit shifted value and returned as
/// `f32`.
pub fn sub_4911e0_now(tick_count: u32) -> f32 {
    (tick_count.wrapping_shl(6) / 1000) as f32
}

/// One timer-driven UI callback record.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimedCallback {
    /// Raw 32-bit due time from the C field `entry[12]`.
    pub due_tick: u32,
    /// Whether the callback slot (`entry[21]`) is non-null.
    pub has_callback: bool,
    /// Caller identifier for assertions.
    pub id: i32,
}

/// `sub_4911E0`: run due callbacks once.
///
/// For a due slot the decompiled code computes
/// `elapsed = (now - old_due) * 0.015625`, calls the callback, then stores
/// `now - trunc(elapsed * 64.0)`.  The callback return value is propagated if
/// non-zero.
pub fn sub_4911e0_run(
    now: f32,
    slots: &mut [TimedCallback],
    mut callback: impl FnMut(i32, bool) -> i32,
) -> i32 {
    let mut last = 0;
    for slot in slots.iter_mut() {
        if !slot.has_callback {
            continue;
        }
        let due = slot.due_tick as f32;
        if (due as f64) < f64::from(now) {
            let elapsed = (now - due) * SUB_4911E0_DECAY;
            let result = callback(slot.id, false);
            let restored = now - ((elapsed * SUB_4911E0_SCALE) as i32) as f32;
            slot.due_tick = restored as i32 as u32;
            if result != 0 {
                last = result;
            }
        }
    }
    last
}

/// `sub_4915B0`: invoke layer callbacks in descending priority order.
///
/// The offsets are temporarily shifted by the parent offset `(a1+34, a1+36)`
/// and then restored.  Returns the invoked identifiers in call order.
pub fn sub_4915b0_run(
    entries: &mut [LayerEntry],
    parent_offset: (i16, i16),
    selection: Option<i32>,
    mut callback: impl FnMut(&mut LayerEntry, bool),
) -> Vec<i32> {
    let mut invoked = Vec::new();
    let Some(max_priority) = entries.iter().map(|entry| entry.priority).max() else {
        return invoked;
    };
    let mut priority = max_priority;
    loop {
        for entry in entries.iter_mut() {
            if entry.priority != priority {
                continue;
            }
            let highlight = selection == Some(entry.index);
            if entry.has_callback && entry.flags >= 0 {
                let (old_x, old_y) = (entry.x, entry.y);
                entry.x = old_x.wrapping_add(parent_offset.0);
                entry.y = old_y.wrapping_add(parent_offset.1);
                callback(entry, highlight);
                entry.x = old_x;
                entry.y = old_y;
                invoked.push(entry.id);
            }
        }
        if priority == i16::MIN || priority == 0 {
            break;
        }
        priority -= 1;
    }
    invoked
}

// ---------------------------------------------------------------------------
// 0x004DB280 — affine quad vertex block
// ---------------------------------------------------------------------------

/// Literal precision words used by `sub_4DB280` (also `sub_491390`):
/// `dword_5B...` 931135616 (`1.5259022e-5`) and 1065352960 (`0.99998474`).
pub const SUB_4DB280_WORD2_BITS: u32 = 931_135_616;
/// Companion vertex precision word (bits of `0.99998474`).
pub const SUB_4DB280_WORD3_BITS: u32 = 1_065_352_960;
/// `sub_4DB280` writes `NAN` when `a6 != 0`.
pub const SUB_4DB280_NAN: f32 = f32::NAN;
/// `sub_4DB280` default `v23` (`-3.316246e38`).
pub const SUB_4DB280_DEFAULT_W: f32 = -3.316246e38;
/// `sub_4DB280` `v23` when `a7 != 0` (`-3.0625412e38`).
pub const SUB_4DB280_SPECIAL_W: f32 = -3.0625412e38;

/// One 32-byte packed vertex emitted by `sub_4DB280` as eight dwords.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RawVertex(pub [f32; 8]);

/// `sub_4DB280`: turn the 12-float affine block (`unk_5BC674 + 48*a5`) and the
/// two parameter ranges into the base vertex plus three corner vertices.
///
/// The first two output words are the interpolated x/y; words 2 and 3 are the
/// constant precision bit-patterns; word 4 is the w-scalar; word 6/7 are the
/// texture coordinates.  Order is base, corner 0, corner 1, corner 2.
pub fn sub_4db280_quad(
    a1: f32,
    a2: f32,
    a3: f32,
    a4: f32,
    affine: &[f32; 12],
    a6_nonzero: bool,
    a7_nonzero: bool,
) -> [RawVertex; 4] {
    let mut w = if a6_nonzero {
        SUB_4DB280_NAN
    } else {
        SUB_4DB280_DEFAULT_W
    };
    if a7_nonzero {
        w = SUB_4DB280_SPECIAL_W;
    }
    let span_x = a2 - a1;
    let span_y = a4 - a3;
    let x0 = affine[0] * span_x + a1;
    let y0 = affine[1] * span_y + a3;
    let word2 = f32::from_bits(SUB_4DB280_WORD2_BITS);
    let word3 = f32::from_bits(SUB_4DB280_WORD3_BITS);

    let base = RawVertex([x0, y0, word2, word3, w, 0.0, affine[4], affine[5]]);
    let corner0 = RawVertex([
        affine[2] * span_x + x0,
        y0,
        word2,
        word3,
        w,
        0.0,
        affine[6],
        affine[7],
    ]);
    let corner1 = RawVertex([
        corner0.0[0],
        affine[3] * span_y + y0,
        word2,
        word3,
        w,
        0.0,
        affine[8],
        affine[9],
    ]);
    let corner2 = RawVertex([
        x0,
        affine[3] * span_y + y0,
        word2,
        word3,
        w,
        0.0,
        affine[10],
        affine[11],
    ]);
    [base, corner0, corner1, corner2]
}

// ---------------------------------------------------------------------------
// 0x0049F820 — currency text switch
// ---------------------------------------------------------------------------

/// pairfinal currency conversion constants read at `dbl_597A2D..dbl_597A65`
/// and `flt_597A45`/`flt_597A5D`.
pub const SUB_49F820_DM: f64 = 1.75;
/// FRF per USD (`dbl_597A35`).
pub const SUB_49F820_FRF: f64 = 5.68;
/// MXN per USD (`dbl_597A3D`).
pub const SUB_49F820_MXN: f64 = 9.2;
/// ITL per USD (`flt_597A45`).
pub const SUB_49F820_ITL: f32 = 1852.0;
/// First SEK factor (`dbl_597A4D`).
pub const SUB_49F820_SEK_TIMES: f64 = 7.5;
/// Second SEK factor (`dbl_597A55`).
pub const SUB_49F820_SEK_MILLION: f64 = 1e-6;
/// Small SEK display factor (`flt_597A5D`).
pub const SUB_49F820_SEK_SMALL: f32 = 1_000_000.0;
/// JPY per USD (`dbl_597A65`).
pub const SUB_49F820_JPY: f64 = 119.3;

/// `sub_49F820`: format `amount` according to the currency mode in
/// `dword_7C3C10` (0..6).  Mode 3 has two spellings selected by the
/// `sub_505320` predicate.  Returns `None` for an unknown mode.
pub fn sub_49f820_format(mode: i32, amount: f32, pesos_special: bool) -> Option<String> {
    let value = f64::from(amount);
    let text = match mode {
        0 => format!("${amount:.0}"),
        1 => format!("{:.0} DM", value * SUB_49F820_DM),
        2 => format!("{:.0} F", value * SUB_49F820_FRF),
        3 if pesos_special => format!("{:.0} pesos", value * SUB_49F820_MXN),
        3 => format!("{amount:.0} C"),
        4 => format!("{:.0} L", f64::from(amount * SUB_49F820_ITL)),
        5 => {
            // `v4` is a C `float` storing the double product before the
            // comparison and the final float multiply.
            let v4 = (value * SUB_49F820_SEK_TIMES * SUB_49F820_SEK_MILLION) as f32;
            if v4 <= 1.0 {
                format!("{:.0} SEK", v4 * SUB_49F820_SEK_SMALL)
            } else {
                format!("{v4:.1} mil SEK")
            }
        }
        6 => format!("${:.0} Y", value * SUB_49F820_JPY),
        _ => return None,
    };
    Some(text)
}

// ---------------------------------------------------------------------------
// 0x004B4AD0 — matrix animation blend
// ---------------------------------------------------------------------------

/// pairfinal `dbl_598892` = 0.25 (`0x3fd0000000000000`).
pub const SUB_4B4AD0_TURN_SCALE: f64 = 0.25;
/// pairfinal `flt_59889A` = -1.0 (`0xbf800000`).
pub const SUB_4B4AD0_WRAP_ADJUST: f32 = -1.0;
/// pairfinal `flt_59889E` = -0.5 (`0xbf000000`).
pub const SUB_4B4AD0_WRAP_LIMIT: f32 = -0.5;

/// Wrap an angle delta into the `(-0.5, 0.5]` turn window used by `sub_4B4AD0`.
fn wrap_angle_delta(delta: f32) -> f32 {
    let mut delta = delta;
    if delta > 0.5 {
        delta += SUB_4B4AD0_WRAP_ADJUST;
    }
    if delta < SUB_4B4AD0_WRAP_LIMIT {
        delta += 1.0;
    }
    delta
}

/// `sub_4B4AD0`: smooth two-record blend.
///
/// `t` is the elapsed/duration ratio.  The sine phase is `t * 0.25` turns; the
/// returned scale is that sine value.  The three angles use the wrapped delta
/// multiplied by `1 - sine`, and the three vector words blend with
/// `previous * sine + next * (1 - sine)`.
pub fn sub_4b4ad0_blend(
    previous_angles: [f32; 3],
    next_angles: [f32; 3],
    previous_vec: [f32; 3],
    next_vec: [f32; 3],
    t: f32,
) -> (f32, [f32; 3], [f32; 3]) {
    let phase = (f64::from(t) * SUB_4B4AD0_TURN_SCALE) as f32;
    let sine = retail_sin_turns(phase) as f32;
    let inverse = 1.0 - sine;
    let mut angles = [0.0; 3];
    let mut vector = [0.0; 3];
    for i in 0..3 {
        let delta = wrap_angle_delta(next_angles[i] - previous_angles[i]);
        angles[i] = inverse * delta + previous_angles[i];
        vector[i] = previous_vec[i] * sine + next_vec[i] * inverse;
    }
    (sine, angles, vector)
}

// ---------------------------------------------------------------------------
// 0x004A37D0 — three overlapping zero fills
// ---------------------------------------------------------------------------

/// Byte counts passed to `sub_547C8C` (memset) by `sub_4A37D0`.
pub const SUB_4A37D0_CLEAR_LENGTHS: [usize; 3] = [66, 98, 8];

/// `sub_4A37D0`: zero 66, then 98, then 8 bytes at successively returned
/// pointers (all the same object pointer).  The observable end state is a
/// zeroed prefix of 98 bytes.  Returns the three lengths for evidence.
pub fn sub_4a37d0_clear(target: &mut [u8]) -> [usize; 3] {
    for length in SUB_4A37D0_CLEAR_LENGTHS {
        if let Some(prefix) = target.get_mut(..length) {
            prefix.fill(0);
        }
    }
    SUB_4A37D0_CLEAR_LENGTHS
}

// ---------------------------------------------------------------------------
// 0x00487720 — registration row writer
// ---------------------------------------------------------------------------

/// First identifier allocated by `sub_487720` (`+ 2394`).
pub const SUB_487720_ID_BASE: i32 = 2394;
/// Maximum rows accepted by `sub_487720` (`dword_727524 < 20`).
pub const SUB_487720_CAPACITY: i32 = 20;

/// `sub_487720`: append one resource row when fewer than 20 exist.
///
/// The row layout is `[a1, a2, a4, a3, a5, "a2 x a4 x a3" (+ " Z")]`, the
/// row counter is returned by the original function and the table slot receives
/// `counter + 2394`.  Returns the new counter and the allocated identifier.
pub fn sub_487720_register(
    count: &mut i32,
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
) -> Option<(i32, i32)> {
    if *count >= SUB_487720_CAPACITY {
        return None;
    }
    let mut label = format!("{a2} x {a4} x {a3}");
    if a5 != 0 {
        label.push_str(" Z");
    }
    let _ = (a1, &label);
    let old_count = *count;
    *count += 1;
    Some((old_count, old_count + SUB_487720_ID_BASE))
}

// ---------------------------------------------------------------------------
// 0x0049F400 — width-based text truncation with ellipsis
// ---------------------------------------------------------------------------

/// Literal ellipsis appended by `sub_49F400` (`asc_5979AA`, read from the game
/// image: `2e 2e 2e 00`).
pub const SUB_49F400_ELLIPSIS: &str = "...";

/// `sub_49F400`: if the rendered width of `input` is not smaller than
/// `max_width`, shrink the string from the end until
/// `ellipsis_width + width(prefix) <= max_width`, then append and return
/// `"..."`.
///
/// The original width function is `sub_49F240`; the closure keeps this port
/// independent of the selected font while preserving the exact algorithm.
pub fn sub_49f400_truncate(
    input: &str,
    max_width: i32,
    ellipsis_width: i32,
    width_of: impl Fn(&str) -> i32,
) -> String {
    if width_of(input) < max_width {
        return input.to_owned();
    }
    let mut length = input.len();
    let mut prefix = input;
    while length != 0 && ellipsis_width + width_of(prefix) > max_width {
        length -= 1;
        while length > 0 && !input.is_char_boundary(length) {
            length -= 1;
        }
        prefix = &input[..length];
    }
    let mut result = prefix.to_owned();
    result.push_str(SUB_49F400_ELLIPSIS);
    result
}

// ---------------------------------------------------------------------------
// 0x004A7780 — state equality change detector
// ---------------------------------------------------------------------------

/// `sub_4A7780` pure state part: the state-change flag is
/// `(old_state != new_state)` and is forced to `false` when the current
/// element is the `aRnet` element.  The two state words are then synchronized
/// (`+100 = +104`) and the pending word at `+122` is cleared.
pub fn sub_4a7780_state(old_state: i32, new_state: i32, is_rnet: bool) -> (i32, i32, bool) {
    let changed = old_state != new_state && !is_rnet;
    (new_state, 0, changed)
}

// ---------------------------------------------------------------------------
// 0x004890B0 / 0x00489740 / 0x00489910 / 0x004891C0 — registry helpers
// ---------------------------------------------------------------------------

/// `sub_4890B0`: toggle bit 1 of the byte at `entry + 8`.  Bit 0 of `toggle`
/// selects on/off (the C expression is `byte &= ~2; dword |= 2 * (a3 & 1)`).
pub fn sub_4890b0_toggle_bit(flags: u8, toggle: i32) -> u8 {
    (flags & !0x02) | (((toggle & 1) as u8) << 1)
}

/// Mutable two-word token pair used by `sub_489740`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TokenPair {
    /// First token word at `entry + 4`.
    pub current: u32,
    /// Second token word at `entry + 8`.
    pub pending: u32,
}

/// `sub_489740`: replace the token pair when the entry is present.
///
/// When both words are non-zero the old buffer is released first (represented
/// by simply overwriting the plain values), then `current = new_token` and
/// `pending = 0`.  Returns `false` when `entry` is `None`.
pub fn sub_489740_refresh(entry: Option<&mut TokenPair>, new_token: u32) -> bool {
    let Some(entry) = entry else {
        return false;
    };
    entry.current = new_token;
    entry.pending = 0;
    true
}

/// `sub_489910`: store the selected index at `+140`, and for non-negative
/// indices write `a3` into word 6 of the selected entry.  The original then
/// resorts through `sub_489B80`; that callback is intentionally omitted and
/// reflected by the caller.
pub fn sub_489910_apply(slot_140: &mut i32, a2: i32, entry: Option<&mut [i32; 7]>, a3: i32) {
    *slot_140 = a2;
    if a2 > -1 {
        if let Some(entry) = entry {
            entry[6] = a3;
        }
    }
}

/// `sub_4891C0`: resolve `a3` through `sub_530080`, then invoke the common
/// setter `sub_489130(a1, a2, resolved, a4, 0)`.  The closures keep the
/// original call order and arguments observable.
pub fn sub_4891c0_dispatch(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    mut resolve: impl FnMut(i32) -> i32,
    mut set: impl FnMut(i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    let resolved = resolve(a3);
    set(a1, a2, resolved, a4, 0)
}

// ---------------------------------------------------------------------------
// 0x004AA090 — resource-kind discriminator
// ---------------------------------------------------------------------------

/// Result of the type switch in `sub_4AA090`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceSlot {
    /// No payload for this type.
    None,
    /// `type == 6`, pointer read from `entry[24]`.
    Slot24,
    /// `type == 8`, pointer read from `entry[44]`.
    Slot44,
    /// `type == 12` whose string compares equal to `aMaincr_1`.
    Circular,
}

/// `sub_4AA090`: classify a resource header.
///
/// Types below 8 return slot 24 only for 6; values 8 (including the upper
/// bound of the `<= 8` compare) return slot 44; type 12 returns the circular
/// handle only when the string predicate is true.  All other types return
/// `None`.
pub fn sub_4aa090_classify(kind: u32, type12_is_maincr: bool) -> ResourceSlot {
    match kind {
        0..=7 if kind == 6 => ResourceSlot::Slot24,
        0..=7 => ResourceSlot::None,
        8 => ResourceSlot::Slot44,
        12 if type12_is_maincr => ResourceSlot::Circular,
        _ => ResourceSlot::None,
    }
}

// ---------------------------------------------------------------------------
// 0x0049CE30 — gated dispatch with fallback value
// ---------------------------------------------------------------------------

/// `sub_49CE30`: when the global object exists and both its `+92` handler and
/// the enable flag are non-zero, call `sub_4EF160` and return
/// `sub_4ED8A0(amount)`; otherwise return the object pointer value.  A missing
/// object leaves the C return register uninitialized, represented by `0`.
pub fn sub_49ce30_call(
    global_ptr: i32,
    handler_present: bool,
    enabled: bool,
    amount: f32,
    mut prepare: impl FnMut(),
    mut dispatch: impl FnMut(f32) -> i32,
) -> i32 {
    if global_ptr == 0 {
        return 0;
    }
    if handler_present && enabled {
        prepare();
        dispatch(amount)
    } else {
        global_ptr
    }
}

// ---------------------------------------------------------------------------
// 0x004B3560 — rotated quad projection
// ---------------------------------------------------------------------------

/// pairfinal screen-space focal length for x (`flt_5B0950`, `0x44b4da6e`).
pub const SUB_4B3560_FOCAL_X: f32 = 1446.8259;
/// pairfinal screen-space focal length for y (`flt_5B0954`, `0xc4b4da6e`).
pub const SUB_4B3560_FOCAL_Y: f32 = -1446.8259;
/// pairfinal screen centre x (`flt_680F98`, `0x44f00000`).
pub const SUB_4B3560_CENTRE_X: f32 = 1920.0;
/// pairfinal screen centre y (`flt_680F9C`, `0x447f0000`).
pub const SUB_4B3560_CENTRE_Y: f32 = 1020.0;
/// pairfinal clamp threshold `dword_680F94` (`0x3f800000`).
pub const SUB_4B3560_W_LIMIT_BITS: i32 = 1_065_353_216;
/// pairfinal vertical lower bound `dword_680F80` (`0x42f00000`).
pub const SUB_4B3560_BOTTOM_BITS: i32 = 1_123_024_896;
/// pairfinal vertical upper bound `dword_680F84` (`0x44ff0000`).
pub const SUB_4B3560_TOP_BITS: i32 = 1_157_562_368;
/// pairfinal horizontal lower bound `dword_680F78` (0).
pub const SUB_4B3560_LEFT_BITS: i32 = 0;
/// pairfinal horizontal upper bound `dword_680F7C` (`0x45700000`).
pub const SUB_4B3560_RIGHT_BITS: i32 = 1_164_967_936;
/// pairfinal angle phase scale `flt_598772` (0.25).
pub const SUB_4B3560_TURN_SCALE: f32 = 0.25;
/// `sub_4B3560` zero-depth replacement (`0.000015259022`).
pub const SUB_4B3560_EPSILON_Z: f32 = 0.000015259022;

/// The four clipped/projected quad corners and their clip flags as produced by
/// `sub_4B3560`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProjectedQuad {
    /// Four `[x, y, z, inv_z]` vertices in the C order 16, 24, 32, 40.
    pub corners: [[f32; 4]; 4],
    /// Clip-mask byte written after each vertex.
    pub flags: [u8; 4],
    /// Projected centre `[x, y, z, inv_z]`.
    pub centre: [f32; 4],
}

fn sub_4b3560_clip_flags(x_bits: i32, y_bits: i32, w_bits: i32) -> u8 {
    if w_bits < 0 || w_bits >= SUB_4B3560_W_LIMIT_BITS {
        return 16;
    }
    let mut flags = 0u8;
    if y_bits < 0 || y_bits < SUB_4B3560_BOTTOM_BITS {
        flags = 8;
    } else if y_bits > SUB_4B3560_TOP_BITS {
        flags = 4;
    }
    if x_bits < 0 || x_bits < SUB_4B3560_LEFT_BITS {
        flags |= 1;
    } else if x_bits > SUB_4B3560_RIGHT_BITS {
        flags |= 2;
    }
    flags
}

/// `sub_4B3560`: project a screen-space particle quad and rotate its four
/// corners.
///
/// Returns `None` when the global draw enable is off, when `a3 <= 0` or
/// `a5 <= 0`, or when the centre is clipped with a non-zero mask byte.
pub fn sub_4b3560_project(
    a1: f32,
    a2: f32,
    a3: f32,
    a5: f32,
    draw_enabled: bool,
) -> Option<ProjectedQuad> {
    if !draw_enabled || a5 <= 0.0 || a3 <= 0.0 {
        return None;
    }
    let depth = if a3.abs() == 0.0 {
        SUB_4B3560_EPSILON_Z
    } else {
        a3
    };
    let inv_depth = 1.0 / depth;
    let centre_x = SUB_4B3560_FOCAL_X * inv_depth * a1 + SUB_4B3560_CENTRE_X;
    let centre_y = SUB_4B3560_FOCAL_Y * inv_depth * a2 + SUB_4B3560_CENTRE_Y;
    let centre = [centre_x, centre_y, depth, inv_depth];
    let centre_flags = sub_4b3560_clip_flags(
        centre_x.to_bits() as i32,
        centre_y.to_bits() as i32,
        inv_depth.to_bits() as i32,
    );
    if centre_flags != 0 {
        return None;
    }

    let half_x = SUB_4B3560_FOCAL_X * inv_depth * a5;
    let half_y = SUB_4B3560_FOCAL_Y * inv_depth * a5;
    let phase = (a1 / depth + 1.0) * SUB_4B3560_TURN_SCALE;
    let sin_phase = retail_sin_turns(phase) as f32;
    let cos_phase = retail_cos_turns(phase) as f32;
    let offset_x = sin_phase * half_x;
    let offset_y = cos_phase * half_y;

    let corners = [
        [centre_x - offset_x, centre_y + offset_y, depth, inv_depth],
        [centre_x + offset_y, centre_y + offset_x, depth, inv_depth],
        [centre_x + offset_x, centre_y - offset_y, depth, inv_depth],
        [centre_x - offset_y, centre_y - offset_x, depth, inv_depth],
    ];
    let mut flags = [0u8; 4];
    for (slot, corner) in flags.iter_mut().zip(corners.iter()) {
        *slot = sub_4b3560_clip_flags(
            corner[0].to_bits() as i32,
            corner[1].to_bits() as i32,
            corner[3].to_bits() as i32,
        );
    }
    Some(ProjectedQuad {
        corners,
        flags,
        centre,
    })
}

// ---------------------------------------------------------------------------
// 0x00480060 / 0x00485A70..0x485AF0 — small dispatch wrappers
// ---------------------------------------------------------------------------

/// `sub_480060`: dispatch by index 0..4 after a non-null, non-empty guard.
/// Index 2 succeeds with a constant `1` without consulting the helper table;
/// unknown indices and empty strings return `false`.
pub fn sub_480060_dispatch(
    text: Option<&str>,
    kind: i32,
    mut helper: impl FnMut(i32, &str) -> bool,
) -> bool {
    let Some(text) = text else {
        return false;
    };
    if text.is_empty() {
        return false;
    }
    match kind {
        0 | 1 | 3 | 4 => helper(kind, text),
        2 => true,
        _ => false,
    }
}

macro_rules! mode_wrapper {
    ($name:ident, $mode:expr) => {
        /// Mode-selecting wrapper sibling: writes the mode argument and then
        /// calls the common completion routine.  The closure receives the mode.
        pub fn $name(mut select: impl FnMut(i32), mut finish: impl FnMut() -> i32) -> i32 {
            select($mode);
            finish()
        }
    };
}

mode_wrapper!(sub_485a70_run, 3);
mode_wrapper!(sub_485aa0_run, 2);
mode_wrapper!(sub_485ad0_run, 0);
mode_wrapper!(sub_485af0_run, 1);

// ---------------------------------------------------------------------------
// 0x00488620 / 0x004889F0 / 0x00488850 / 0x00488910 / 0x004887D30 — list ops
// ---------------------------------------------------------------------------

/// `sub_488620`: create/renew the permutation index array.  With an existing
/// array the first `n - 1` words are copied; otherwise they are filled with
/// `0..n-1`.  The last word is always `n - 1`.
pub fn sub_488620_init_index(n: usize, existing: Option<&[u32]>) -> Vec<u32> {
    if n == 0 {
        return Vec::new();
    }
    let mut result = vec![0u32; n];
    match existing {
        Some(old) => {
            let copy_len = (n - 1).min(old.len());
            result[..copy_len].copy_from_slice(&old[..copy_len]);
        }
        None => {
            for (i, slot) in result.iter_mut().take(n - 1).enumerate() {
                *slot = i as u32;
            }
        }
    }
    result[n - 1] = (n - 1) as u32;
    result
}

/// `sub_4889F0`: unlink the `nth` element (zero-based) and decrement the live
/// count.  Returns `false` when fewer than `nth + 1` elements exist.
pub fn sub_4889f0_remove_nth(list: &mut Vec<u32>, live_count: &mut i32, nth: usize) -> bool {
    if nth >= list.len() {
        return false;
    }
    list.remove(nth);
    *live_count -= 1;
    true
}

/// `sub_488F30`: linear search for the first entry whose `entry[2]` equals
/// `value`; the original writes its index to `*a2` and returns 1.
pub fn sub_488f30_find(entries: &[u32], value: u32) -> Option<usize> {
    entries.iter().position(|entry| *entry == value)
}

/// `sub_488850`: append a freshly allocated 28-byte node at the tail of the
/// list.  The Rust port records the appended value and returns the new length.
pub fn sub_488850_append_tail(list: &mut Vec<u32>, node: u32) -> usize {
    list.push(node);
    list.len()
}

/// `sub_487D30`: visit every node in list order (releasing its payload) and
/// then release the list header.  Returns the number of visited nodes.
pub fn sub_487d30_release_list(list: &mut Vec<u32>, mut release: impl FnMut(u32)) -> usize {
    let visited = list.len();
    for node in list.drain(..) {
        release(node);
    }
    visited
}

/// `sub_480BB0`: walk `count` pointers and call the common draw helper for
/// each non-null entry; returns the visited count (the C loop index).
pub fn sub_480bb0_walk(
    count: usize,
    entries: &[Option<u32>],
    mut on_non_null: impl FnMut(usize, u32),
) -> usize {
    let mut i = 0;
    while i < count {
        if let Some(value) = entries.get(i).copied().flatten() {
            on_non_null(i, value);
        }
        i += 1;
    }
    i
}

// ---------------------------------------------------------------------------
// 0x0049E8C0 — double query gate
// ---------------------------------------------------------------------------

/// `sub_49E8C0`: query the keyboard state, and only if both consecutive
/// queries return non-zero call `sub_49FCE0`.  The returned value is the second
/// query result when the gate fails, otherwise the action result.
pub fn sub_49e8c0_gate(mut query: impl FnMut() -> i32, mut action: impl FnMut() -> i32) -> i32 {
    let first = query();
    if first != 0 {
        let second = query();
        if second != 0 {
            return action();
        }
        return second;
    }
    first
}

// ---------------------------------------------------------------------------
// Partial numeric cores for larger routines
// ---------------------------------------------------------------------------

/// `sub_4F3FC0` signed sum core.
///
/// Each component contributes `-|component|` (the C code flips the sign based on
/// `component >= 0`) and then adds the fourth term `delta_dot`; the whole sum is
/// evaluated in `f64` and narrowed to `f32`.  The mode-2 branch is delegated to
/// `sub_4F52C0` in the original and is not modeled here.
pub fn sub_4f3fc0_signed_sum(products: [f32; 3], delta_dot: f32) -> f32 {
    let mut total = f64::from(delta_dot);
    for value in products {
        let sign = if value >= 0.0 { -1.0_f64 } else { 1.0_f64 };
        total += sign * f64::from(value);
    }
    total as f32
}

/// pairfinal `flt_598BF8` = 2.0 (`0x40000000`).
pub const SUB_4C0440_WRAP: f64 = 2.0;
/// pairfinal `flt_598BFC` = 180.0 (`0x43340000`).
pub const SUB_4C0440_DEGREES: f32 = 180.0;
/// pairfinal `dbl_598C00` = 70.0 (`0x4051800000000000`).
pub const SUB_4C0440_PRESSURE_SCALE: f64 = 70.0;

/// `sub_4C0440`: wrap a raw angle, clamp it to two turns and convert to whole
/// degrees.  Negative inputs are shifted by 2; values above 2 clamp to 2;
/// the degree result is then clamped to 0..360.
pub fn sub_4c0440_heading(raw: f32) -> i32 {
    let mut wrapped = raw;
    if wrapped < 0.0 {
        wrapped = (f64::from(wrapped) + SUB_4C0440_WRAP) as f32;
    }
    let clamped = if wrapped >= 0.0 {
        if wrapped > SUB_4C0440_WRAP as f32 {
            SUB_4C0440_WRAP as f32
        } else {
            wrapped
        }
    } else {
        0.0
    };
    let degrees = (clamped * SUB_4C0440_DEGREES) as i32;
    degrees.clamp(0, 360)
}

/// `sub_4C0440`: pressure pair conversion.  Returns
/// `(clamp(trunc(a5 * 70), 400, 1000), clamp(trunc(a5 * 1000), 5000, 10000))`.
pub fn sub_4c0440_pressure(a5: f32) -> (i32, i32) {
    let value = (f64::from(a5) * SUB_4C0440_PRESSURE_SCALE) as i32;
    let pressure = value.clamp(400, 1000);
    let scaled = (1000.0 * a5) as i32;
    let height = scaled.clamp(5000, 10000);
    (pressure, height)
}

/// pairfinal elevation weights: `flt_59887A` = 0.00625 and `flt_59887E` =
/// 0.0041666669.
pub const SUB_4B48B0_WEIGHT_A: f32 = 0.006250_000_1;
/// Second elevation weight (`flt_59887E`).
pub const SUB_4B48B0_WEIGHT_B: f32 = 0.004_166_667;
/// Clamp limits for the second value: `flt_598886` / `flt_598882`.
pub const SUB_4B48B0_SECOND_MIN: f32 = -0.25;
/// Upper limit of the second value.
pub const SUB_4B48B0_SECOND_MAX: f32 = 0.25;
/// Clamp limits for the first value: `flt_59888E` / `flt_59888A`.
pub const SUB_4B48B0_FIRST_MIN: f32 = -0.300_000_01;
/// Upper limit of the first value.
pub const SUB_4B48B0_FIRST_MAX: f32 = 0.300_000_01;

/// `sub_4B48B0`: compute and clamp the two elevation accumulators.  The four
/// arguments are the original fields `[20], [21], [22], [23]` in that order.
/// The subsequent rotation-matrix calls are not part of this numeric core.
pub fn sub_4b48b0_elevation(values: [f32; 4]) -> (f32, f32) {
    let [a, b, c, d] = values;
    let mut first = 0.0_f32;
    let mut second = 0.0_f32;
    first = if a <= b {
        first - b * SUB_4B48B0_WEIGHT_A
    } else {
        a * SUB_4B48B0_WEIGHT_A + first
    };
    first = if d <= c {
        first - c * SUB_4B48B0_WEIGHT_A
    } else {
        d * SUB_4B48B0_WEIGHT_A + first
    };
    second = if a <= d {
        second - d * SUB_4B48B0_WEIGHT_B
    } else {
        a * SUB_4B48B0_WEIGHT_B + second
    };
    second = if b <= c {
        second - c * SUB_4B48B0_WEIGHT_B
    } else {
        b * SUB_4B48B0_WEIGHT_B + second
    };
    second = second.clamp(SUB_4B48B0_SECOND_MIN, SUB_4B48B0_SECOND_MAX);
    first = first.clamp(SUB_4B48B0_FIRST_MIN, SUB_4B48B0_FIRST_MAX);
    (first, second)
}

/// pairfinal `flt_59A465` = `0.013888889`.
pub const SUB_4F36B0_EPSILON: f32 = 0.013_888_889;

/// `sub_4F36B0`: decide whether the transformed angular pairs are inside the
/// culling epsilon.
///
/// `angles` are the six values in C declaration order
/// `[v28, v29, v27, v24, v30, v25]` (the six `atan2` results).  `mode` is the
/// word at `a1 + 160` and the two floats are `a144` / `a152`, used only by
/// mode 3.  The atan2 helper itself is not re-derived here.
pub fn sub_4f36b0_cull(mode: i32, a144: f32, a152: f32, angles: [f32; 6]) -> bool {
    let [v28, v29, v27, v24, v30, v25] = angles;
    let close = |value: f32| value.abs() < SUB_4F36B0_EPSILON;
    let any_pair =
        || (close(v30) && close(v25)) || (close(v28) && close(v29)) || (close(v27) && close(v24));
    match mode {
        0 => any_pair(),
        1 => {
            if close(v28) && close(v29) {
                return true;
            }
            if close(v30) {
                return close(v25);
            }
            false
        }
        3 => {
            if a152 > a144 {
                if close(v30) && close(v25) {
                    return true;
                }
                if close(v27) {
                    return close(v24);
                }
            }
            false
        }
        _ => any_pair(),
    }
}

/// pairfinal `flt_598E09` = 65536.0 (`0x47800000`).
pub const SUB_4C6850_FIXED_POINT_SCALE: f32 = 65536.0;

/// `sub_4C6850`: quantize nine track values by 65536, truncating to signed
/// 32-bit integers.
pub fn sub_4c6850_quantize(values: [f32; 9]) -> [i32; 9] {
    values.map(|value| (value * SUB_4C6850_FIXED_POINT_SCALE) as i32)
}

/// `sub_4C6850`: signed 32-bit division of the tick by 8 (the C code emits a
/// sign-corrected arithmetic shift equivalent to truncation toward zero).
pub fn sub_4c6850_slot(tick: i32) -> i32 {
    tick / 8
}

/// pairfinal `flt_598E0D` = 1/65536 and `flt_598E11` = 8.0.
pub const SUB_4C6A70_FIXED_INV: f32 = 1.525_878_9e-5;
/// Scale applied after the fixed-point difference (`flt_598E11`).
pub const SUB_4C6A70_DELTA_SCALE: f32 = 8.0;

/// `sub_4C6A70`: convert two three-word fixed-point records into the scaled
/// delta `(b_i * 1/65536 - a_i * 1/65536) * 8`.
pub fn sub_4c6a70_delta(a: [i32; 3], b: [i32; 3]) -> [f32; 3] {
    let mut result = [0.0_f32; 3];
    for i in 0..3 {
        let av = f64::from(a[i]) * f64::from(SUB_4C6A70_FIXED_INV);
        let bv = f64::from(b[i]) * f64::from(SUB_4C6A70_FIXED_INV);
        result[i] = ((bv - av) * f64::from(SUB_4C6A70_DELTA_SCALE)) as f32;
    }
    result
}

/// `sub_4A9C90`: parse the float buffer, scale by 65536 and enforce the
/// optional range `[min, max]`.  `Ok(None)` models a failed parse (the C code
/// leaves `sscanf` at 0 and clears the edit flag); `Err(raw)` reports the
/// out-of-range scaled value (which triggers the C range-warning callback).
pub fn sub_4a9c90_commit(
    text: &str,
    range_check: bool,
    min: i32,
    max: i32,
) -> Result<Option<i32>, i32> {
    let Ok(value) = text.trim().parse::<f32>() else {
        return Ok(None);
    };
    let scaled = (value * 65536.0) as i32;
    if range_check && (scaled < min || scaled > max) {
        return Err(scaled);
    }
    Ok(Some(scaled))
}

/// `sub_4B2230`: only when the selector guard succeeds and the current value
/// differs from the applied value does the state change; returns `Some(current)`
/// in that case, otherwise the existing value.
pub fn sub_4b2230_change(selector_enabled: bool, current: i32, applied: i32) -> Option<i32> {
    if selector_enabled && current != applied {
        Some(current)
    } else {
        None
    }
}

/// `sub_4B70E0`: the request identifier is the low 16-bit word of the dword at
/// record offset 236.
pub fn sub_4b70e0_request_id(dword_236: u32) -> u16 {
    dword_236 as u16
}

/// `sub_4B7640`: clear the four-word state, run the backend setup, store the
/// returned handle and report whether it is non-zero.
pub fn sub_4b7640_reset(state: &mut [u32; 4], backend: impl FnOnce() -> u32) -> bool {
    *state = [0; 4];
    let handle = backend();
    state[0] = handle;
    handle != 0
}

/// `sub_4A06D0`: level selection and two-word register update.
///
/// When `a2 != 0` the high dword of the second `sub_530080` result is the
/// level and its low dword is stored beside the first result; otherwise the
/// level is 1 and the old second word is left untouched.
pub fn sub_4a06d0_regs(
    a2_nonzero: bool,
    base_value: u32,
    pair_value: Option<u64>,
) -> (i32, u32, Option<u32>) {
    if a2_nonzero {
        let pair = pair_value.unwrap_or(0);
        ((pair >> 32) as i32, base_value, Some(pair as u32))
    } else {
        (1, base_value, None)
    }
}

/// `sub_4F21A0`: claim a network slot only while the global gate is clear and
/// the slot index is below 8.  An already-claimed slot is left unchanged.
pub fn sub_4f21a0_claim(global_gate: i32, slot: usize, slots: &mut [u16; 8]) -> bool {
    if global_gate != 0 || slot >= 8 || slots[slot] != 0 {
        return false;
    }
    slots[slot] = 2;
    true
}

/// `sub_4F1E40`: connection-state transition.  States other than 2 are torn
/// down, then the backend query must succeed for the state to become 2.
pub fn sub_4f1e40_connect(state: &mut i32, backend_ok: bool) -> bool {
    if *state != 2 {
        *state = 0;
        if !backend_ok {
            return false;
        }
        *state = 2;
    }
    true
}

/// `sub_4F1EF0`: copy a 20-byte record only while connected (`state == 2`),
/// the identifier is non-zero and the backend lookup succeeds.
pub fn sub_4f1ef0_copy(
    state: i32,
    key: i32,
    lookup_ok: bool,
    record: [u8; 20],
) -> Option<[u8; 20]> {
    if state == 2 && key != 0 && lookup_ok {
        Some(record)
    } else {
        None
    }
}

/// pairfinal `dword_5BCEE8` = 24 (object header word 0) and `dword_5BCEF0` =
/// 40 (seed base).
pub const SUB_4E6E00_HEADER_WORD0: u32 = 24;
/// Seed base multiplied by pairfinal `dbl_59A052` (0.75).
pub const SUB_4E6E00_SEED_BASE: u32 = 40;
/// pairfinal `dbl_59A052` = 0.75.
pub const SUB_4E6E00_SEED_FACTOR: f64 = 0.75;
/// pairfinal `flt_5BCEF8` = 9.0.
pub const SUB_4E6E00_FIELD_PARAM: f32 = 9.0;

/// `sub_4E6E00`: initialize the 8-word object header occupied by the newly
/// allocated effect record.  Returns `None` when allocation failed.
/// The additional `sub_4E6C30` result added to word 7 is not modeled.
pub fn sub_4e6e00_init(
    allocated: bool,
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
) -> Option<([u32; 8], (i32, u32, f32))> {
    if !allocated {
        return None;
    }
    let seed = (SUB_4E6E00_SEED_BASE as f64 * SUB_4E6E00_SEED_FACTOR) as i32;
    Some((
        [SUB_4E6E00_HEADER_WORD0, 1, 0, a4, a1, a2, a3, 0],
        (seed, SUB_4E6E00_SEED_BASE, SUB_4E6E00_FIELD_PARAM),
    ))
}

/// `sub_4F5FD0`: negate three consecutive f32 words by flipping their sign
/// bits (including `+0.0 -> -0.0`); the branch that consumes the result via
/// `sub_45BA50` is not modeled.
pub fn sub_4f5fd0_flip(vector: [f32; 3]) -> [f32; 3] {
    vector.map(|value| f32::from_bits(value.to_bits() ^ 0x8000_0000))
}

/// `sub_4E6EB0`: advance one of the 240 random offsets.  Each word is
/// incremented by a uniformly chosen `[-1, 1]` multiple of the record scale
/// (`v5[2]`), the countdown word is decremented and the global owner is cleared
/// when its countdown reaches zero.  Caller supplies the two random deltas.
pub fn sub_4e6eb0_advance(
    countdown: &mut u32,
    offset_x: &mut f32,
    offset_y: &mut f32,
    scale: f32,
    delta_x: i32,
    delta_y: i32,
    owner: &mut bool,
) {
    *offset_x = f64::from(delta_x) as f32 * scale + *offset_x;
    *offset_y = f64::from(delta_y) as f32 * scale + *offset_y;
    *countdown = countdown.wrapping_sub(1);
    if *countdown == 0 {
        *owner = false;
    }
}

/// `sub_49F4F0`: copy a string into the 256-byte local buffer, apply the
/// width truncation (`sub_49F400`) and hand off to `sub_49F990(a4, a5)`.
/// `None` input propagates `None`; returns the resulting text and the two
/// forwarded identifiers.
pub fn sub_49f4f0_prepare(
    input: Option<&str>,
    max_width: i32,
    ellipsis_width: i32,
    width_of: impl Fn(&str) -> i32,
    a4: i32,
    a5: i32,
) -> Option<(String, i32, i32)> {
    let input = input?;
    let text = sub_49f400_truncate(input, max_width, ellipsis_width, width_of);
    Some((text, a4, a5))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(actual: f32, expected: f32, tolerance: f32) {
        assert!(
            (actual - expected).abs() <= tolerance,
            "expected {expected}, got {actual}"
        );
    }

    fn make_layers() -> Vec<LayerEntry> {
        vec![
            LayerEntry {
                index: 1,
                priority: 2,
                flags: 0,
                x: 10,
                y: 20,
                has_callback: true,
                id: 11,
            },
            LayerEntry {
                index: 3,
                priority: 7,
                flags: 1,
                x: -4,
                y: 6,
                has_callback: true,
                id: 33,
            },
            LayerEntry {
                index: 5,
                priority: 7,
                flags: -1,
                x: 1,
                y: 2,
                has_callback: true,
                id: 55,
            },
            LayerEntry {
                index: 4,
                priority: 0,
                flags: 2,
                x: 7,
                y: -9,
                has_callback: false,
                id: 44,
            },
        ]
    }

    #[test]
    fn sub_491390_priority_constants_and_order_match_the_decompiled_words() {
        assert_eq!(SUB_491390_SMALL_SCALE_BITS, 0x3780_0080);
        assert_eq!(SUB_491390_BIAS_BITS, 0x3f7f_ff00);
        assert_eq!(
            sub_491390_priority_constants(5),
            (SUB_491390_SMALL_SCALE_BITS, SUB_491390_BIAS_BITS)
        );
        assert_eq!(sub_491390_priority_constants(4), (SUB_491390_BIAS_BITS, 0));

        let mut layers = make_layers();
        let mut called = Vec::new();
        let result = sub_491390_run(&mut layers, true, Some(3), |entry, highlight| {
            called.push((entry.id, entry.x, entry.y, highlight));
            if entry.id == 33 {
                9
            } else {
                0
            }
        });
        assert_eq!(called, vec![(33, -8, 12, true), (11, 20, 40, false)]);
        assert_eq!(result, 9);
        // Coordinates are restored after every callback.
        assert_eq!((layers[0].x, layers[0].y), (10, 20));
        assert_eq!((layers[1].x, layers[1].y), (-4, 6));
        assert_eq!(sub_491390_entry_words(3, 5, false), (3, 5));
    }

    #[test]
    fn sub_4911e0_timer_and_callback_use_the_pairfinal_factors() {
        assert_eq!(SUB_4911E0_DECAY.to_bits(), 0x3c80_0000);
        assert_eq!(SUB_4911E0_SCALE.to_bits(), 0x4280_0000);
        assert_eq!(sub_4911e0_now(16), 1.0);
        let mut slots = [
            TimedCallback {
                due_tick: 500,
                has_callback: true,
                id: 7,
            },
            TimedCallback {
                due_tick: 2_000,
                has_callback: true,
                id: 9,
            },
            TimedCallback {
                due_tick: 0,
                has_callback: false,
                id: 12,
            },
        ];
        let mut called = Vec::new();
        let result = sub_4911e0_run(1_000.25, &mut slots, |id, highlight| {
            called.push((id, highlight));
            17
        });
        assert_eq!(called, vec![(7, false)]);
        assert_eq!(result, 17);
        assert_eq!(slots[0].due_tick, 500);
        assert_eq!(slots[1].due_tick, 2_000);
    }

    #[test]
    fn sub_4915b0_orders_callbacks_and_offsets_parent_coordinates() {
        let mut layers = make_layers();
        let mut seen = Vec::new();
        let invoked = sub_4915b0_run(&mut layers, (3, -2), Some(1), |entry, highlight| {
            seen.push((entry.id, entry.x, entry.y, highlight));
        });
        assert_eq!(invoked, vec![33, 11]);
        assert_eq!(seen, vec![(33, -1, 4, false), (11, 13, 18, true)]);
        assert_eq!((layers[0].x, layers[0].y), (10, 20));
        assert_eq!((layers[1].x, layers[1].y), (-4, 6));
    }

    #[test]
    fn sub_4db280_quad_matches_affine_formulas_and_precision_words() {
        let affine = [
            0.5, 0.25, 0.125, 0.75, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9,
        ];
        let quad = sub_4db280_quad(0.0, 100.0, 0.0, 200.0, &affine, false, false);
        let base = quad[0].0;
        assert_eq!((base[0], base[1]), (50.0, 50.0));
        assert_eq!(base[2].to_bits(), SUB_4DB280_WORD2_BITS);
        assert_eq!(base[3].to_bits(), SUB_4DB280_WORD3_BITS);
        assert_eq!(base[4], SUB_4DB280_DEFAULT_W);
        assert_eq!(
            (base[4], base[5], base[6], base[7]),
            (SUB_4DB280_DEFAULT_W, 0.0, 0.2, 0.3)
        );
        assert_eq!((quad[1].0[0], quad[1].0[1]), (62.5, 50.0));
        assert_eq!((quad[2].0[0], quad[2].0[1]), (62.5, 200.0));
        assert_eq!((quad[3].0[0], quad[3].0[1]), (50.0, 200.0));
        assert_eq!((quad[1].0[6], quad[1].0[7]), (0.4, 0.5));
        assert_eq!((quad[2].0[6], quad[2].0[7]), (0.6, 0.7));
        assert_eq!((quad[3].0[6], quad[3].0[7]), (0.8, 0.9));

        let nan = sub_4db280_quad(0.0, 0.0, 0.0, 0.0, &affine, true, false);
        assert!(nan[0].0[4].is_nan());
        let special = sub_4db280_quad(0.0, 0.0, 0.0, 0.0, &affine, false, true);
        assert_eq!(special[0].0[4], SUB_4DB280_SPECIAL_W);
    }

    #[test]
    fn sub_49f820_currency_modes_use_pairfinal_conversion_constants() {
        assert_eq!(SUB_49F820_DM, 1.75);
        assert_eq!(SUB_49F820_FRF, 5.68);
        assert_eq!(SUB_49F820_MXN, 9.2);
        assert_eq!(SUB_49F820_ITL, 1852.0);
        assert_eq!(SUB_49F820_SEK_SMALL, 1_000_000.0);
        assert_eq!(SUB_49F820_JPY, 119.3);
        assert_eq!(sub_49f820_format(0, 1000.0, false).unwrap(), "$1000");
        assert_eq!(sub_49f820_format(1, 1000.0, false).unwrap(), "1750 DM");
        assert_eq!(sub_49f820_format(2, 1000.0, false).unwrap(), "5680 F");
        assert_eq!(sub_49f820_format(3, 1000.0, true).unwrap(), "9200 pesos");
        assert_eq!(sub_49f820_format(3, 1000.0, false).unwrap(), "1000 C");
        assert_eq!(sub_49f820_format(4, 1000.0, false).unwrap(), "1852000 L");
        assert_eq!(sub_49f820_format(5, 1000.0, false).unwrap(), "7500 SEK");
        assert_eq!(sub_49f820_format(5, 1.0, false).unwrap(), "8 SEK");
        // v4 = 2_000_000 * 7.5 * 1e-6 = 15 > 1 -> one decimal "mil SEK".
        assert_eq!(
            sub_49f820_format(5, 2_000_000.0, false).unwrap(),
            "15.0 mil SEK"
        );
        assert_eq!(sub_49f820_format(6, 1000.0, false).unwrap(), "$119300 Y");
        assert_eq!(sub_49f820_format(7, 1.0, false), None);
    }

    #[test]
    fn sub_4b4ad0_blend_wraps_deltas_and_uses_quarter_turn_phase() {
        let (sine, angles, vector) = sub_4b4ad0_blend(
            [0.9, 0.1, 0.0],
            [0.1, 0.2, 1.0],
            [1.0, 2.0, 3.0],
            [4.0, 5.0, 6.0],
            0.0,
        );
        assert_eq!(sine, 0.0);
        assert_eq!(angles, [1.1, 0.2, 0.0]);
        assert_eq!(vector, [4.0, 5.0, 6.0]);

        let (sine, angles, vector) = sub_4b4ad0_blend(
            [0.9, 0.1, 0.0],
            [0.1, 0.2, 1.0],
            [1.0, 2.0, 3.0],
            [4.0, 5.0, 6.0],
            1.0,
        );
        approx(sine, 1.0, 1e-6);
        approx(angles[0], 0.9, 1e-5);
        approx(angles[1], 0.1, 1e-5);
        approx(angles[2], 0.0, 1e-5);
        approx(vector[0], 1.0, 1e-5);
        approx(vector[1], 2.0, 1e-5);
        approx(vector[2], 3.0, 1e-5);
    }

    #[test]
    fn sub_4a37d0_zeroes_98_bytes_after_three_memset_sizes() {
        let mut buffer = [0xAAu8; 120];
        assert_eq!(sub_4a37d0_clear(&mut buffer), [66, 98, 8]);
        assert!(buffer[..98].iter().all(|byte| *byte == 0));
        assert!(buffer[98..].iter().all(|byte| *byte == 0xAA));
    }

    #[test]
    fn sub_487720_register_caps_at_20_and_allocates_ids_from_2394() {
        let mut count = 0;
        assert_eq!(
            sub_487720_register(&mut count, 1, 10, 3, 20, 0),
            Some((0, 2394))
        );
        assert_eq!(
            sub_487720_register(&mut count, 2, 10, 3, 20, 1),
            Some((1, 2395))
        );
        assert_eq!(count, 2);
        let mut full = 20;
        assert_eq!(sub_487720_register(&mut full, 0, 0, 0, 0, 0), None);
        assert_eq!(full, 20);
    }

    #[test]
    fn sub_49f400_truncates_to_width_and_appends_three_dots() {
        let width = |text: &str| text.len() as i32;
        assert_eq!(sub_49f400_truncate("abcdefghij", 8, 3, width), "abcde...");
        assert_eq!(sub_49f400_truncate("abcdef", 5, 3, width), "ab...");
        assert_eq!(sub_49f400_truncate("abc", 10, 3, width), "abc");
        assert_eq!(sub_49f400_truncate("abcdef", 6, 3, width), "abc...");
        assert_eq!(sub_49f400_truncate("abcdef", 7, 3, width), "abcdef");
        assert_eq!(SUB_49F400_ELLIPSIS, "...");
    }

    #[test]
    fn sub_4a7780_state_change_is_suppressed_for_rnet() {
        assert_eq!(sub_4a7780_state(1, 2, false), (2, 0, true));
        assert_eq!(sub_4a7780_state(1, 2, true), (2, 0, false));
        assert_eq!(sub_4a7780_state(2, 2, false), (2, 0, false));
    }

    #[test]
    fn registry_bit_and_token_helpers_follow_the_decompiled_masks() {
        assert_eq!(sub_4890b0_toggle_bit(0xFF, 0), 0xFD);
        assert_eq!(sub_4890b0_toggle_bit(0x01, 1), 0x03);
        assert_eq!(sub_4890b0_toggle_bit(0x03, 0), 0x01);

        let mut entry = TokenPair {
            current: 5,
            pending: 6,
        };
        assert!(sub_489740_refresh(Some(&mut entry), 42));
        assert_eq!((entry.current, entry.pending), (42, 0));
        assert!(!sub_489740_refresh(None, 9));

        let mut slot = -1;
        let mut words = [1, 2, 3, 4, 5, 6, 7];
        sub_489910_apply(&mut slot, 12, Some(&mut words), 99);
        assert_eq!(slot, 12);
        assert_eq!(words[6], 99);
        sub_489910_apply(&mut slot, -2, Some(&mut words), 77);
        assert_eq!(slot, -2);
        assert_eq!(words[6], 99);

        let mut resolved = Vec::new();
        let mut set_args = Vec::new();
        let result = sub_4891c0_dispatch(
            1,
            2,
            3,
            4,
            |value| {
                resolved.push(value);
                500
            },
            |a1, a2, r, a4, flag| {
                set_args.push((a1, a2, r, a4, flag));
                flag + a1 + a2 + r + a4
            },
        );
        assert_eq!(resolved, vec![3]);
        assert_eq!(set_args, vec![(1, 2, 500, 4, 0)]);
        assert_eq!(result, 0 + 1 + 2 + 500 + 4);
    }

    #[test]
    fn sub_4aa090_resource_kind_switch_matches_decompiled_ranges() {
        assert_eq!(sub_4aa090_classify(6, false), ResourceSlot::Slot24);
        assert_eq!(sub_4aa090_classify(8, false), ResourceSlot::Slot44);
        assert_eq!(sub_4aa090_classify(12, true), ResourceSlot::Circular);
        assert_eq!(sub_4aa090_classify(12, false), ResourceSlot::None);
        assert_eq!(sub_4aa090_classify(7, true), ResourceSlot::None);
        assert_eq!(sub_4aa090_classify(9, true), ResourceSlot::None);
    }

    #[test]
    fn sub_49ce30_call_only_dispatches_when_all_three_gates_are_set() {
        let mut prepared = 0;
        let mut amounts = Vec::new();
        let result = sub_49ce30_call(
            123,
            true,
            true,
            1.5,
            || prepared += 1,
            |amount| {
                amounts.push(amount);
                77
            },
        );
        assert_eq!((prepared, amounts.as_slice(), result), (1, &[1.5][..], 77));
        let fallback = sub_49ce30_call(123, false, true, 1.5, || prepared += 1, |_| 88);
        assert_eq!((fallback, prepared), (123, 1));
        assert_eq!(sub_49ce30_call(0, true, true, 1.0, || {}, |_| 1), 0);
    }

    #[test]
    fn sub_4b3560_project_matches_full_frame_and_clip_limits() {
        assert_eq!(SUB_4B3560_FOCAL_X.to_bits(), 0x44b4_da6e);
        assert_eq!(SUB_4B3560_FOCAL_Y.to_bits(), 0xc4b4_da6e);
        assert_eq!(SUB_4B3560_CENTRE_X.to_bits(), 0x44f0_0000);
        assert_eq!(SUB_4B3560_CENTRE_Y.to_bits(), 0x447f_0000);

        let quad = sub_4b3560_project(0.0, 0.0, 2.0, 1.0, true).unwrap();
        assert_eq!(quad.centre, [1920.0, 1020.0, 2.0, 0.5]);
        approx(quad.corners[0][0], 1920.0 - SUB_4B3560_FOCAL_X * 0.5, 1e-2);
        approx(quad.corners[0][1], 1020.0, 1e-2);
        approx(quad.corners[2][0], 1920.0 + SUB_4B3560_FOCAL_X * 0.5, 1e-2);
        approx(quad.corners[1][0], 1920.0, 1e-2);
        approx(quad.corners[1][1], 1020.0 + SUB_4B3560_FOCAL_X * 0.5, 1e-2);
        assert!(quad.flags.iter().all(|flag| *flag == 0));

        assert!(sub_4b3560_project(0.0, 0.0, 2.0, 1.0, false).is_none());
        assert!(sub_4b3560_project(0.0, 0.0, 0.0, 1.0, true).is_none());
        // x far outside the right integer bound (0x45700000).
        assert!(sub_4b3560_project(10_000.0, 0.0, 1.0, 1.0, true).is_none());
        // Negative y clamps against dword_680F80 before rendering.
        assert!(sub_4b3560_project(0.0, -10_000.0, 1.0, 1.0, true).is_none());
        assert_eq!(sub_4b3560_clip_flags(0, 0, -1), 16);
        assert_eq!(sub_4b3560_clip_flags(0, 0, SUB_4B3560_W_LIMIT_BITS), 16);
    }

    #[test]
    fn sub_480060_and_mode_wrappers_keep_guard_and_mode_constants() {
        let mut calls = Vec::new();
        assert!(!sub_480060_dispatch(None, 2, |kind, text| {
            calls.push((kind, text.len()));
            true
        }));
        assert!(!sub_480060_dispatch(Some(""), 2, |kind, text| {
            calls.push((kind, text.len()));
            true
        }));
        assert!(sub_480060_dispatch(Some("abc"), 2, |kind, text| {
            calls.push((kind, text.len()));
            true
        }));
        assert!(sub_480060_dispatch(Some("abc"), 4, |kind, text| {
            calls.push((kind, text.len()));
            true
        }));
        assert_eq!(calls, vec![(4, 3)]);

        let mut modes = Vec::new();
        let mut finish = || 31;
        assert_eq!(sub_485a70_run(|m| modes.push(m), &mut finish), 31);
        assert_eq!(sub_485aa0_run(|m| modes.push(m), &mut finish), 31);
        assert_eq!(sub_485ad0_run(|m| modes.push(m), &mut finish), 31);
        assert_eq!(sub_485af0_run(|m| modes.push(m), &mut finish), 31);
        assert_eq!(modes, vec![3, 2, 0, 1]);
    }

    #[test]
    fn list_helpers_match_copy_identity_remove_and_search_semantics() {
        assert_eq!(sub_488620_init_index(4, None), vec![0, 1, 2, 3]);
        assert_eq!(sub_488620_init_index(4, Some(&[5, 6, 7])), vec![5, 6, 7, 3]);
        assert_eq!(sub_488620_init_index(1, None), vec![0]);

        let mut list = vec![10, 20, 30];
        let mut live = 3;
        assert!(sub_4889f0_remove_nth(&mut list, &mut live, 1));
        assert_eq!((list.as_slice(), live), (&[10, 30][..], 2));
        assert!(!sub_4889f0_remove_nth(&mut list, &mut live, 5));
        assert_eq!((list.as_slice(), live), (&[10, 30][..], 2));

        assert_eq!(sub_488f30_find(&[7, 9, 11], 9), Some(1));
        assert_eq!(sub_488f30_find(&[7, 9, 11], 12), None);

        let mut tail = vec![1, 2];
        assert_eq!(sub_488850_append_tail(&mut tail, 3), 3);
        assert_eq!(tail, vec![1, 2, 3]);

        let mut released = Vec::new();
        assert_eq!(
            sub_487d30_release_list(&mut tail, |node| released.push(node)),
            3
        );
        assert_eq!(released, vec![1, 2, 3]);
        assert!(tail.is_empty());

        let mut drawn = Vec::new();
        let items = [Some(4), None, Some(7)];
        assert_eq!(
            sub_480bb0_walk(3, &items, |i, value| drawn.push((i, value))),
            3
        );
        assert_eq!(drawn, vec![(0, 4), (2, 7)]);
    }

    #[test]
    fn sub_49e8c0_requires_two_nonzero_queries_before_action() {
        let mut responses = [1, 0].into_iter();
        let mut acted = false;
        assert_eq!(
            sub_49e8c0_gate(
                || responses.next().unwrap_or(0),
                || {
                    acted = true;
                    42
                }
            ),
            0
        );
        assert!(!acted);
        let mut responses = [0, 1].into_iter();
        assert_eq!(sub_49e8c0_gate(|| responses.next().unwrap_or(0), || 42), 0);
        let mut responses = [1, 1].into_iter();
        assert_eq!(sub_49e8c0_gate(|| responses.next().unwrap_or(0), || 42), 42);
    }

    #[test]
    fn partial_numeric_cores_match_pairfinal_constants_and_rounding() {
        assert_eq!(
            sub_4f3fc0_signed_sum([1.0, -2.0, 0.5], 4.0).to_bits(),
            0.5f32.to_bits()
        );
        approx(sub_4f3fc0_signed_sum([0.0, 0.0, 0.0], 0.0), 0.0, 0.0);

        assert_eq!(sub_4c0440_heading(-0.25), 315);
        assert_eq!(sub_4c0440_heading(2.5), 360);
        assert_eq!(sub_4c0440_heading(1.0), 180);
        assert_eq!(sub_4c0440_heading(0.0), 0);
        assert_eq!(sub_4c0440_pressure(6.0), (420, 6000));
        assert_eq!(sub_4c0440_pressure(3.0), (400, 5000));
        assert_eq!(sub_4c0440_pressure(20.0), (1000, 10000));

        let (first, second) = sub_4b48b0_elevation([0.6, 0.2, 0.1, 0.8]);
        approx(first, 0.00875, 1e-7);
        approx(second, -0.0025, 1e-7);
        let (first, second) = sub_4b48b0_elevation([0.6, 0.0, 0.0, 0.0]);
        approx(first, 0.00375, 1e-7);
        approx(second, 0.0025, 1e-7);
        let (first, second) = sub_4b48b0_elevation([100.0, 100.0, 0.0, 0.0]);
        approx(first, SUB_4B48B0_FIRST_MIN, 1e-7);
        approx(second, SUB_4B48B0_SECOND_MAX, 1e-7);

        let ok = [0.0, 0.0, 0.0, 0.0, 0.01, 0.01];
        assert!(sub_4f36b0_cull(0, 1.0, 0.0, ok));
        assert!(!sub_4f36b0_cull(
            0,
            1.0,
            0.0,
            [0.1, 0.1, 0.2, 0.2, 0.3, 0.3]
        ));
        assert!(sub_4f36b0_cull(1, 1.0, 0.0, ok));
        assert!(!sub_4f36b0_cull(3, 1.0, 0.0, ok));
        assert!(sub_4f36b0_cull(3, 0.0, 1.0, ok));
        assert!(sub_4f36b0_cull(
            2,
            1.0,
            0.0,
            [0.1, 0.1, 0.2, 0.2, 0.001, 0.001]
        ));
    }

    #[test]
    fn partial_quantizers_and_commit_use_65536_and_8_and_70() {
        assert_eq!(
            sub_4c6850_quantize([0.0, 0.5, -0.5, 1.0, 2.0, 0.0001, -1.0, 3.0, 4.0]),
            [0, 32768, -32768, 65536, 131072, 6, -65536, 196608, 262144]
        );
        assert_eq!(sub_4c6850_slot(0), 0);
        assert_eq!(sub_4c6850_slot(7), 0);
        assert_eq!(sub_4c6850_slot(8), 1);
        assert_eq!(sub_4c6850_slot(-9), -1);
        assert_eq!(SUB_4C6850_FIXED_POINT_SCALE.to_bits(), 0x4780_0000);

        assert_eq!(sub_4c6a70_delta([0, 1, 2], [8, 9, 10]), [0.0009765625; 3]);
        assert_eq!(sub_4c6a70_delta([0; 3], [0; 3]), [0.0; 3]);

        assert_eq!(sub_4a9c90_commit("1.5", true, 0, 131072), Ok(Some(98304)));
        assert_eq!(sub_4a9c90_commit("3", true, 0, 131072), Err(196608));
        assert_eq!(sub_4a9c90_commit("3", false, 0, 131072), Ok(Some(196608)));
        assert_eq!(sub_4a9c90_commit("abc", true, 0, 131072), Ok(None));
    }

    #[test]
    fn partial_state_helpers_reproduce_branch_guards() {
        assert_eq!(sub_4b2230_change(true, 7, 5), Some(7));
        assert_eq!(sub_4b2230_change(true, 5, 5), None);
        assert_eq!(sub_4b2230_change(false, 7, 5), None);

        assert_eq!(sub_4b70e0_request_id(0x1234_ABCD), 0xABCD);
        let mut state = [9u32; 4];
        assert!(sub_4b7640_reset(&mut state, || 0x55));
        assert_eq!(state, [0x55, 0, 0, 0]);
        let mut state = [9u32; 4];
        assert!(!sub_4b7640_reset(&mut state, || 0));
        assert_eq!(state, [0; 4]);

        assert_eq!(
            sub_4a06d0_regs(true, 7, Some((9u64 << 32) | 8)),
            (9, 7, Some(8))
        );
        assert_eq!(sub_4a06d0_regs(false, 7, Some(123)), (1, 7, None));

        let mut slots = [0u16; 8];
        assert!(sub_4f21a0_claim(0, 3, &mut slots));
        assert_eq!(slots[3], 2);
        assert!(!sub_4f21a0_claim(0, 3, &mut slots));
        assert!(!sub_4f21a0_claim(1, 4, &mut slots));
        assert!(!sub_4f21a0_claim(0, 8, &mut slots));

        let mut connection = 0;
        assert!(sub_4f1e40_connect(&mut connection, true));
        assert_eq!(connection, 2);
        assert!(sub_4f1e40_connect(&mut connection, false));
        assert_eq!(connection, 2);
        let mut connection = 1;
        assert!(!sub_4f1e40_connect(&mut connection, false));
        assert_eq!(connection, 0);

        let record = [7u8; 20];
        assert_eq!(sub_4f1ef0_copy(2, 5, true, record), Some(record));
        assert_eq!(sub_4f1ef0_copy(1, 5, true, record), None);
        assert_eq!(sub_4f1ef0_copy(2, 0, true, record), None);
        assert_eq!(sub_4f1ef0_copy(2, 5, false, record), None);
    }

    #[test]
    fn partial_effect_helpers_match_header_words_and_sign_flips() {
        assert_eq!(SUB_4E6E00_HEADER_WORD0, 24);
        assert_eq!(SUB_4E6E00_SEED_BASE, 40);
        assert_eq!(SUB_4E6E00_SEED_FACTOR, 0.75);
        assert_eq!(SUB_4E6E00_FIELD_PARAM, 9.0);
        assert_eq!(sub_4e6e00_init(false, 1, 2, 3, 4), None);
        let (header, params) = sub_4e6e00_init(true, 10, 20, 30, 40).unwrap();
        assert_eq!(header, [24, 1, 0, 40, 10, 20, 30, 0]);
        assert_eq!(params, (30, 40, 9.0));

        let flipped = sub_4f5fd0_flip([1.0, -2.0, 3.5]);
        assert_eq!(flipped, [-1.0, 2.0, -3.5]);
        assert_eq!(sub_4f5fd0_flip([0.0, 0.0, 0.0])[0].to_bits(), 0x8000_0000);

        let mut countdown = 2u32;
        let (mut ox, mut oy) = (1.5f32, -2.0f32);
        let mut owner = true;
        sub_4e6eb0_advance(&mut countdown, &mut ox, &mut oy, 0.5, 1, -1, &mut owner);
        assert_eq!((countdown, ox, oy, owner), (1, 2.0, -2.5, true));
        sub_4e6eb0_advance(&mut countdown, &mut ox, &mut oy, 0.5, -1, 1, &mut owner);
        assert_eq!((countdown, ox, oy, owner), (0, 1.5, -2.0, false));

        let width = |text: &str| text.len() as i32;
        assert_eq!(
            sub_49f4f0_prepare(Some("abcdefghij"), 8, 3, width, 11, 22),
            Some(("abcde...".to_owned(), 11, 22))
        );
        assert_eq!(sub_49f4f0_prepare(None, 8, 3, width, 11, 22), None);
    }
}
