//! Alignment batch 168: retail 4.50 functions in `0x00480000..0x00500000`.
//!
//! Every item restates one Hex-Rays function from `re/decompiled/all/` as a
//! deterministic, safe Rust helper.  The tests pin the decompiler literals and
//! the words read from `build/rdc/pairfinal.full.bin`.
#![allow(dead_code)]

// ---------------------------------------------------------------------------
// 0x0048xxxx
// ---------------------------------------------------------------------------

/// Scroll-window registers used by `sub_483130`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScrollWindowState {
    /// `dword_726E60`: index to clamp first.
    pub current: i32,
    /// `dword_726E64`: exclusive upper bound for `current`.
    pub count: i32,
    /// `dword_726E6C`: number of visible rows.
    pub width: i32,
    /// `dword_726E70`: first visible row.
    pub start: i32,
    /// `dword_726E74`: last visible row.
    pub end: i32,
}

/// `sub_483130` (`0x00483130`): clamp `current` into `[0, count)` and keep it
/// inside the visible window.  Scrolling up places the window at
/// `[index, index + width - 1]`; scrolling down places it at
/// `[index - width + 1, index]`.  The return value is the index after the
/// scroll-up adjustment.
pub fn sub_483130_scroll_window(state: &mut ScrollWindowState) -> i32 {
    let mut index = if state.current >= 0 {
        if state.current <= state.count - 1 {
            state.current
        } else {
            state.count - 1
        }
    } else {
        0
    };
    let clamped = index;
    if index >= state.start {
        if index > state.end {
            state.end = index;
            state.start = index - (state.width - 1);
        }
    } else {
        state.start = index;
        index += state.width;
        state.end = index - 1;
    }
    state.current = clamped;
    index
}

/// `sub_489650` (`0x00489650`): return the old `0x04000000` bit of the dword
/// at `this + 8`; clear that bit and set it again only when `argument == 0`.
/// The byte touched by the decompiler at `this + 11` is the top byte of the
/// same dword, so bit 26 is the whole state changed here.
pub fn sub_489650_set_flag(flags: u32, argument: u32) -> (u32, u32) {
    let old = flags & 0x0400_0000;
    let mut updated = flags & !0x0400_0000;
    if argument == 0 {
        updated |= 0x0400_0000;
    }
    (old, updated)
}

/// `sub_489690` (`0x00489690`): same transition for bit 25 (`0x02000000`).
pub fn sub_489690_set_flag(flags: u32, argument: u32) -> (u32, u32) {
    let old = flags & 0x0200_0000;
    let mut updated = flags & !0x0200_0000;
    if argument == 0 {
        updated |= 0x0200_0000;
    }
    (old, updated)
}

/// `sub_48A0D0` (`0x0048A0D0`): interpolate four bytes from `from` to `to`.
/// `t` is clamped to `0.0..=1.0` as a double, the difference and factor are
/// multiplied as `f32`, then added to the start byte as a double and
/// truncated towards zero.  The retail byte order is ARGB.
pub fn sub_48a0d0_lerp_argb(from: [u8; 4], to: [u8; 4], t: f32) -> [u8; 4] {
    let t64 = t as f64;
    let clamped = if t64 >= 0.0 {
        if t64 > 1.0 {
            1.0
        } else {
            t64
        }
    } else {
        0.0
    };
    let t32 = clamped as f32;
    let mut out = [0_u8; 4];
    for index in 0..4 {
        let difference = to[index] as i32 - from[index] as i32;
        let value = from[index] as f64 + (difference as f32 * t32) as f64;
        out[index] = value as i32 as u8;
    }
    out
}

/// Fields filled by `sub_48AF50` (`0x0048AF50`) before the renderer-specific
/// tail calls.  `at_164` uses `0xFFFF_FFFF` for the decompiler's `-1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Sub48af50Defaults {
    pub at_88: u16,
    pub at_96: u16,
    pub at_98: u16,
    pub at_100: u16,
    pub at_160: u32,
    pub at_164: u32,
    pub at_172: u32,
}

/// `sub_48AF50`: zero `+100` and `+98`, then fill only zero-valued fields with
/// the retail defaults `+96 = 3`, `+88 = 280`, `+160 = 18`, `+164 = -1`,
/// `+172 = 1`.  Returns whether any default was written.  The trailing
/// `sub_489460`/`sub_489620`/`sub_4887E0`/`sub_488190` calls are not modelled.
pub fn sub_48af50_apply_defaults(state: &mut Sub48af50Defaults) -> bool {
    state.at_100 = 0;
    state.at_98 = 0;
    let mut filled = false;
    if state.at_96 == 0 {
        state.at_96 = 3;
        filled = true;
    }
    if state.at_88 == 0 {
        state.at_88 = 280;
        filled = true;
    }
    if state.at_160 == 0 {
        state.at_160 = 18;
        filled = true;
    }
    if state.at_164 == 0 {
        state.at_164 = 0xFFFF_FFFF;
        filled = true;
    }
    if state.at_172 == 0 {
        state.at_172 = 1;
        filled = true;
    }
    filled
}

/// `sub_48B220` (`0x0048B220`): toggle `dword_5B7A14` (`value == 0`) and feed
/// the new value to `sub_489650`.  Returns the new toggle value.
pub fn sub_48b220_toggle(value: bool) -> bool {
    !value
}

/// `sub_48B320` (`0x0048B320`): toggle `dword_5B7C60` and feed the new value
/// to `sub_489690`.  Returns the new toggle value.
pub fn sub_48b320_toggle(value: bool) -> bool {
    !value
}

/// `sub_48EA30` (`0x0048EA30`): split the option list on commas (both
/// decompiler separators at `0x00596FE5` and `0x00596FE7` are `0x2C`) and
/// classify the first byte of the `index`-th non-empty token:
/// `R`/`r` -> 2, `L`/`l` -> 1, `C`/`c` -> 4.  All other first bytes and
/// out-of-range indices return `None` (the original writes 0 and returns 0).
pub fn sub_48ea30_select_kind(tokens: &str, index: usize) -> Option<u8> {
    let token = tokens
        .split(',')
        .filter(|part| !part.is_empty())
        .nth(index)?;
    match *token.as_bytes().first()? {
        b'R' | b'r' => Some(2),
        b'L' | b'l' => Some(1),
        b'C' | b'c' => Some(4),
        _ => None,
    }
}

/// `sub_490340` (`0x00490340`): five-way OR gate used by the race prompts.
pub fn sub_490340_allows(
    service_mode: i32,
    race_flag: i32,
    bypass: i32,
    name_matches: bool,
    racer_matches: bool,
) -> bool {
    service_mode == 0 || race_flag == 0 || bypass != 0 || name_matches || racer_matches
}

/// `sub_4903A0` (`0x004903A0`): early-out wrapper around `sub_490340`.
/// `word_26` is the 16-bit field at `a1 + 26`; `key` is `dx`.
pub fn sub_4903a0_allows(
    mode_82651c: i32,
    race_flag: i32,
    bypass: i32,
    word_26: u16,
    key: i32,
    entry_allows: bool,
) -> bool {
    if mode_82651c == 2 || race_flag == 0 || bypass != 0 {
        return true;
    }
    if word_26 == 100 || key == 27 {
        return false;
    }
    entry_allows
}

/// `sub_490500` (`0x00490500`): index `a1` must be non-negative and not 100;
/// the referenced entry must pass `sub_490340` and have all bits of `0x99`
/// clear in its second dword.
pub fn sub_490500_is_available(index: i32, entry_allows: bool, entry_flags: u32) -> bool {
    if index < 0 || index == 100 {
        return false;
    }
    entry_allows && (entry_flags & 0x99) == 0
}

/// `sub_495040` (`0x00495040`): map an event selector to a status.  Returns
/// the status and the byte written through `a2` (`None` when `a2` is null).
/// `lookup` is the return of `sub_4819F0`; `fallback` is `dword_5B81B4`.
pub fn sub_495040_status(selector: u32, lookup: i32, fallback: i32) -> (i32, Option<u8>) {
    if selector == 0 {
        return (0, None);
    }
    if selector == 1 {
        if lookup != 0 {
            return (2, Some(if lookup == 1 { 1 } else { 0 }));
        }
        return (fallback, Some(1));
    }
    if selector == 3 {
        return (2, Some(1));
    }
    (0, None)
}

/// `sub_4958D0` (`0x004958D0`): second status mapper.  The third tuple field
/// reports whether the original would call `sub_52C1B0` (equal to `selector == 1`
/// with `lookup == 0`).
pub fn sub_4958d0_status(selector: u32, lookup: i32) -> (i32, Option<u8>, bool) {
    if selector == 0 {
        return (0, None, false);
    }
    if selector == 1 {
        if lookup != 0 {
            return (15, Some(1), false);
        }
        return (13, Some(1), true);
    }
    if selector == 3 {
        return (15, Some(1), false);
    }
    (0, None, false)
}

/// `sub_495880` (`0x00495880`): map `dword_7C4BF4` to the argument of
/// `sub_486910`.  `None` means no call was made.
pub fn sub_495880_dispatch(mode: u32) -> Option<u32> {
    if mode == 0 {
        None
    } else if mode <= 1 {
        Some(1)
    } else if mode == 2 {
        Some(0)
    } else {
        None
    }
}

/// `sub_497B30` (`0x00497B30`): returns 11 when `sub_52C4F0` is zero or the
/// mode is not 1, 2 or 4; otherwise returns 2 after `sub_497AC0` (second
/// tuple field).
pub fn sub_497b30_result(probe_nonzero: bool, mode: u32) -> (i32, bool) {
    if !probe_nonzero {
        return (11, false);
    }
    if matches!(mode, 1 | 2 | 4) {
        (2, true)
    } else {
        (11, false)
    }
}

/// `sub_498440` (`0x00498440`): choose the argument passed to `sub_4980C0`.
///
/// Selector 0 picks 3 for mode 2, 4 for mode 3 and 1 otherwise; selector 1
/// picks 0; selector 3 picks 2 only for mode 1.  `None` means the switch
/// returned without a call.
pub fn sub_498440_animation(selector: i32, mode: u32) -> Option<u8> {
    match selector {
        0 => Some(match mode {
            2 => 3,
            3 => 4,
            _ => 1,
        }),
        1 => Some(0),
        3 => {
            if mode == 1 {
                Some(2)
            } else {
                None
            }
        }
        _ => None,
    }
}

/// `sub_49C670` (`0x0049C670`): compute four sizes from ten floats.
///
/// The first four and last four inputs are summed as `f32`, each sum is
/// multiplied by the double `0.25` (`dbl_597854`); the last two inputs are
/// used directly.  With `n = scale` (a `f32` made from the integer returned
/// by `sub_475E50`), the outputs are `ceil(n * 0.1 * v[8])`,
/// `ceil(n * 0.15 * v[9])`, `ceil(n * 0.05 * avg(v[0..4]))` and
/// `ceil(n * 0.05 * avg(v[4..8]))`, in the decompiler's parameter order
/// `(a4, a3, a5, a6)`.
pub fn sub_49c670_compute(values: &[f32; 10], scale: f32) -> [f32; 4] {
    let sum_low = ((values[0] + values[1]) + values[2]) + values[3];
    let sum_high = ((values[4] + values[5]) + values[6]) + values[7];
    let quarter_low = sum_low as f64 * 0.25;
    let quarter_high = 0.25 * sum_high as f64;
    let n = scale as f64;
    [
        (n * 0.1 * values[8] as f64).ceil() as f32,
        (n * 0.15 * values[9] as f64).ceil() as f32,
        (n * 0.05 * quarter_low).ceil() as f32,
        (n * 0.05 * quarter_high).ceil() as f32,
    ]
}

fn parse_version_triple(text: &str) -> [i32; 3] {
    let mut out = [0_i32; 3];
    for (slot, part) in out.iter_mut().zip(text.split(':').take(3)) {
        *slot = part.trim().parse::<i32>().unwrap_or(0);
    }
    out
}

/// `sub_49F680` (`0x0049F680`): compare two `%d:%d:%d` version strings.
/// The decompiled path that parses both strings is the `dword_7C3C10 == 0`
/// path, which is the pairfinal value.  Returns -1, 0 or 1.
pub fn sub_49f680_compare(left: &str, right: &str) -> i32 {
    let a = parse_version_triple(left);
    let b = parse_version_triple(right);
    if a[0] < b[0] {
        return -1;
    }
    if a[0] > b[0] {
        return 1;
    }
    if a[1] < b[1] {
        return -1;
    }
    if a[1] > b[1] {
        return 1;
    }
    if a[2] >= b[2] {
        return i32::from(a[2] > b[2]);
    }
    -1
}

// ---------------------------------------------------------------------------
// 0x004Axxxx
// ---------------------------------------------------------------------------

/// `sub_4A1020` (`0x004A1020`): menu-event handler for five indexed rows.
///
/// Returns `(return_code, byte_written_through_a2, new_mode)`.  `lookup` is
/// the return of `sub_4819F0`; `scores` and `modes` are the
/// `dword_5B8620[4*i]` and `dword_5B861C[4*i]` columns.  `fallback` stands in
/// for the return of the unmodelled `sub_4A0E30(a2, ...)` call.
pub fn sub_4a1020_handler(
    event: i32,
    lookup: i32,
    scores: &[i32; 5],
    modes: &[i32; 5],
    fallback: i32,
) -> (i32, Option<u8>, Option<i32>) {
    if event == 3 {
        return (2, Some(1), None);
    }
    if lookup < 0 {
        return (2, Some(0), None);
    }
    if event != 1 {
        return (0, Some(0), None);
    }
    let index = lookup as usize;
    if index >= scores.len() {
        return (0, Some(0), None);
    }
    if scores[index] == 5 {
        return (fallback, Some(1), Some(modes[index]));
    }
    (scores[index], Some(1), None)
}

/// Post-game counters written by `sub_4A2670`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Sub4a2670State {
    /// `dword_72B848`: currently selected entry.
    pub selected: i32,
    /// `dword_72B84C`: secondary selection.
    pub alt: i32,
    /// `dword_72B850`: mirror of `selected`.
    pub mirror_selected: i32,
    /// `dword_72B854`: mirror of `alt`.
    pub mirror_alt: i32,
}

/// `sub_4A2670` (`0x004A2670`): when `status != 9` (pairfinal
/// `dword_729398 = 5`) refresh the selection from `lookup` and choose the
/// secondary value as `selected` below level 5, otherwise `level - 5`.
/// Finally mirror both values.  `lookup = Some(v)` models the retail
/// `if (sub_4A1A10(this) != 0) dword_72B848 = v` assignment.
pub fn sub_4a2670_update(
    state: &mut Sub4a2670State,
    status: i32,
    lookup: Option<i32>,
    level: i32,
) -> i32 {
    if status != 9 {
        if let Some(value) = lookup {
            state.selected = value;
        }
        state.alt = if level < 5 { state.selected } else { level - 5 };
    }
    state.mirror_selected = state.selected;
    state.mirror_alt = state.alt;
    0
}

/// Four-word latch used by `sub_4A27F0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Sub4a27f0Latch {
    /// `dword_72B818`.
    pub current: u32,
    /// `dword_72B81C`.
    pub last_current: u32,
    /// `dword_72B820`.
    pub value: u32,
    /// `dword_72B824`.
    pub last_value: u32,
}

/// `sub_4A27F0` (`0x004A27F0`): sync a two-level latch.  Returns
/// `(status, call_sub_4A2A20)`: `(9, false)` when `current == 0` (the
/// `aCompare_3` prompt is selected), `(0, false)` when nothing changed and
/// `(0, true)` when either pair changed.
pub fn sub_4a27f0_sync(latch: &mut Sub4a27f0Latch) -> (i32, bool) {
    if latch.current == 0 {
        return (9, false);
    }
    if latch.current == latch.last_current {
        if latch.value == latch.last_value {
            return (0, false);
        }
        latch.last_value = latch.value;
    } else {
        latch.last_current = latch.current;
    }
    (0, true)
}

/// `sub_4A32F0` (`0x004A32F0`): advance `dword_72B830` modulo 4.
pub fn sub_4a32f0_next(value: u32) -> u32 {
    (value + 1) % 4
}

/// Text colour argument passed to `sub_49F990` by `sub_4A66C0`.
pub const SUB_4A66C0_TEXT_COLOR: u32 = 4_754_685;

/// `sub_4A66C0` (`0x004A66C0`): the mode-dependent `(x, y)` placement passed
/// to `sub_49F990`.  Mode 4 -> (200, 430); modes 0, 7 and 8 -> (250, 410);
/// every other mode -> (465, 390).  The accompanying string formatting and
/// draw call are not part of this helper.  Pairfinal has mode 0.
pub fn sub_4a66c0_text_placement(mode: i32) -> (i32, i32) {
    if mode == 4 {
        (200, 430)
    } else if mode == 0 || mode == 7 || mode == 8 {
        (250, 410)
    } else {
        (465, 390)
    }
}

/// `sub_4A76A0` (`0x004A76A0`): the y argument for `sub_4EC710`.
/// `((x >> 16) - (x >> 31)) >> 1` is C's signed division by two of the high
/// word, so the Rust `/ 2` on `field_40 >> 16` is exact; `field_38 >> 16`
/// contributes the second arithmetic high word.
pub fn sub_4a76a0_center_y(field_40: i32, field_38: i32) -> i32 {
    (field_40 >> 16) / 2 + (field_38 >> 16)
}

/// `sub_4A7C40` (`0x004A7C40`): Manhattan distance between the truncated
/// 16-bit centre (`center_x`, `center_y`) and `(target_x, target_y)` is
/// strictly below 16.  The decompiler reads the centres with `(__int16)`.
pub fn sub_4a7c40_near(center_x: i32, center_y: i32, target_x: i32, target_y: i32) -> bool {
    let x = center_x as i16 as i32;
    let y = center_y as i16 as i32;
    let dx = (x - target_x).abs();
    let dy = (y - target_y).abs();
    dx + dy < 16
}

/// `sub_4A7D50` (`0x004A7D50`): direction index to the two float arguments
/// passed to `sub_4B2700`.  `-1` is the centre; 0..7 walk clockwise starting
/// at up.  `1065353216` is `1.0f` and `-1082130432` is `-1.0f`; `None` is the
/// decompiler's default path that reuses stale stack values.
pub fn sub_4a7d50_direction(index: i32) -> Option<(f32, f32)> {
    Some(match index {
        -1 => (0.0, 0.0),
        0 => (0.0, 1.0),
        1 => (-1.0, 1.0),
        2 => (-1.0, 0.0),
        3 => (-1.0, -1.0),
        4 => (0.0, -1.0),
        5 => (1.0, -1.0),
        6 => (1.0, 0.0),
        7 => (1.0, 1.0),
        _ => return None,
    })
}

/// `sub_4A7F60` (`0x004A7F60`): key filter for the dialog.  When enabled,
/// key codes 19200 (End), 19712 (Right arrow) and 32 (Space) return 2.
/// Key 13 (Enter) returns 0 and would run `sub_4A7B20`/`sub_4A7D50`/
/// `sub_4B2700`/`sub_4A7C40`; those selection side effects are not modelled.
pub fn sub_4a7f60_key(enabled: bool, key: i32) -> i32 {
    if !enabled {
        return 0;
    }
    match key {
        19_200 | 19_712 | 32 => 2,
        _ => 0,
    }
}

/// `sub_4AF130` (`0x004AF130`): only the Enter key (13) is handled.  It
/// toggles the 16-bit word at `a1 + 92` between 0 and 1, returns 2 and would
/// play sound 37.  Any other key returns 0 and leaves the word untouched.
pub fn sub_4af130_enter(key: i32, flag: u16) -> (i32, u16) {
    if key != 13 {
        return (0, flag);
    }
    (2, u16::from(flag == 0))
}

/// Fields initialised by `sub_4AF310`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Sub4af310State {
    pub at_96: u32,
    pub at_100: u32,
    pub at_104: u32,
    pub at_108: u16,
    pub at_112: u16,
    pub at_114: u16,
    pub at_116: u16,
    pub at_118: u16,
    pub at_120: u16,
    pub at_122: u16,
    pub at_140: u32,
}

/// `sub_4AF310` (`0x004AF310`): reset the spinner state.  `at_108` defaults
/// to 10, `at_112` becomes 0, `at_114` becomes `at_108 - 1`, the four words
/// at `+116..+122` receive the four `sub_534620` draws and the other listed
/// fields are zeroed.  The final `dword_68C620 = a1` registration is left to
/// the caller.
pub fn sub_4af310_init(state: &mut Sub4af310State, draws: [u16; 4]) {
    state.at_96 = 0;
    state.at_104 = 0;
    if state.at_108 == 0 {
        state.at_108 = 10;
    }
    state.at_112 = 0;
    state.at_114 = state.at_108.wrapping_sub(1);
    state.at_100 = 0;
    state.at_116 = draws[0];
    state.at_118 = draws[1];
    state.at_120 = draws[2];
    state.at_122 = draws[3];
    state.at_140 = 0;
}

/// Fields torn down by `sub_4AF3F0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Sub4af3f0State {
    pub at_96: u32,
    pub at_100: u32,
    pub at_140: u32,
}

/// `sub_4AF3F0` (`0x004AF3F0`): clear `a1[24]`, `a1[25]` and, when non-zero,
/// release `a1[35]` first.  Returns whether the caller has to perform the
/// `sub_545B30` release (`a1[35] != 0`).  The `dword_68C620 = 0` clear is
/// implied by the caller dropping the state.
pub fn sub_4af3f0_cleanup(state: &mut Sub4af3f0State) -> bool {
    let release = state.at_140 != 0;
    state.at_140 = 0;
    state.at_96 = 0;
    state.at_100 = 0;
    release
}

// ---------------------------------------------------------------------------
// 0x004AExx / 0x004Bxxx
// ---------------------------------------------------------------------------

/// `sub_4AE6B0` (`0x004AE6B0`): drag signal for the list view.
/// Returns `(code, stored_word)`: `None` when the `a1 + 100` gate is closed.
/// The `a1 + 118` high word is clamped to `limit` and stored at `a1 + 122`.
/// Code 3 requires a negative `signal` and a non-zero low word at `a1 + 124`;
/// code 4 requires `origin_hi + 1 < signal` and the high word at `a1 + 124`
/// below `limit - 1`.
pub fn sub_4ae6b0_drag_signal(
    gate: bool,
    source_hi: i32,
    limit: i32,
    signal: i32,
    origin_hi: i32,
    word_124: u32,
) -> (i32, Option<u16>) {
    if !gate {
        return (0, None);
    }
    let stored = if source_hi > limit {
        limit as u16
    } else {
        source_hi as u16
    };
    if signal < 0 && (word_124 & 0xFFFF) != 0 {
        return (3, Some(stored));
    }
    let high_124 = (word_124 as i32) >> 16;
    if origin_hi + 1 < signal && high_124 < limit - 1 {
        return (4, Some(stored));
    }
    (0, Some(stored))
}

/// `sub_4B0D60` (`0x004B0D60`): the `a1 + 96` twin of `sub_4AE6B0`.  The
/// only differences are the gate offset and the code-4 comparison
/// `origin_hi <= signal` instead of `origin_hi + 1 < signal`.
pub fn sub_4b0d60_drag_signal(
    gate: bool,
    source_hi: i32,
    limit: i32,
    signal: i32,
    origin_hi: i32,
    word_124: u32,
) -> (i32, Option<u16>) {
    if !gate {
        return (0, None);
    }
    let stored = if source_hi > limit {
        limit as u16
    } else {
        source_hi as u16
    };
    if signal < 0 && (word_124 & 0xFFFF) != 0 {
        return (3, Some(stored));
    }
    let high_124 = (word_124 as i32) >> 16;
    if origin_hi <= signal && high_124 < limit - 1 {
        return (4, Some(stored));
    }
    (0, Some(stored))
}

/// `sub_4B2BC0` (`0x004B2BC0`): recompute the list anchor.  Returns
/// `(dword_821B34, dword_821B30)` = `(x, y)`.
///
/// `x = (dword_741A58 + 5) * (at_90_hi - at_92_hi) + at_36_hi + 2`;
/// `y = at_38_hi + at_40_hi - 2 - (30 when at_88_hi > 1)`.
/// The `_hi` arguments are the signed high words the decompiler obtains with
/// `>> 16` from the dwords at the matching offsets.
pub fn sub_4b2bc0_position(
    at_38_hi: i32,
    at_40_hi: i32,
    at_36_hi: i32,
    at_88_hi: i32,
    at_90_hi: i32,
    at_92_hi: i32,
    dword_741a58: i32,
) -> (i32, i32) {
    let mut y = at_38_hi + at_40_hi - 2;
    let x = (dword_741a58 + 5) * (at_90_hi - at_92_hi) + at_36_hi + 2;
    if at_88_hi > 1 {
        y -= 30;
    }
    (x, y)
}

/// Scroll cursor fields used by `sub_4B2C50` and `sub_4B2CE0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ScrollCursorState {
    /// `*(char *)(a1 + 11) >= 0` (top bit clear).
    pub enabled: bool,
    /// 16-bit index at `a1 + 92`.
    pub selected: u16,
    /// 16-bit overscroll accumulator at `a1 + 94`.
    pub overshoot: u16,
    /// Signed high word of the dword at `a1 + 90`.
    pub top_hi: i32,
    /// Signed high word of the dword at `a1 + 88`.
    pub first_hi: i32,
    /// Signed high word of the dword at `a1 + 102`.
    pub limit_hi: i32,
    /// 16-bit maximum index at `a1 + 104`.
    pub last_index: u16,
}

/// `sub_4B2C50` (`0x004B2C50`): advance the cursor.  `refresh` is the
/// `a3 == 0` argument; the return value says whether the caller has to run
/// `sub_4B2BC0`.  When `enabled`, increment `selected`, clamp it to
/// `last_index - 1` when `top_hi > limit_hi - 1`, then bump `overshoot` when
/// `top_hi > first_hi + (overshoot as i16) - 1`.
pub fn sub_4b2c50_next(state: &mut ScrollCursorState, refresh: bool) -> bool {
    if !state.enabled {
        return false;
    }
    state.selected = state.selected.wrapping_add(1);
    if state.top_hi > state.limit_hi - 1 {
        state.selected = state.last_index.wrapping_sub(1);
    }
    if state.top_hi > state.first_hi + (state.overshoot as i16 as i32) - 1 {
        state.overshoot = state.overshoot.wrapping_add(1);
    }
    refresh
}

/// `sub_4B2CE0` (`0x004B2CE0`): the reverse cursor step.  When `enabled`
/// decrement `selected`; a negative `top_hi` forces `selected = 0`; then
/// `overshoot` is clamped down to `selected`.
pub fn sub_4b2ce0_prev(state: &mut ScrollCursorState, refresh: bool) -> bool {
    if !state.enabled {
        return false;
    }
    state.selected = state.selected.wrapping_sub(1);
    if state.top_hi < 0 {
        state.selected = 0;
    }
    if state.selected < state.overshoot {
        state.overshoot = state.selected;
    }
    refresh
}

/// `sub_4B71F0` (`0x004B71F0`): scan from `start + 1` modulo `count` until
/// `accepts` returns true.  The retail loop is unbounded; this version stops
/// after one full ring and returns `None`.  `accepts` combines the
/// `sub_473030 == a1` and `sub_474540 != 0` tests.
pub fn sub_4b71f0_next_index(
    start: u32,
    count: u32,
    mut accepts: impl FnMut(u32) -> bool,
) -> Option<u32> {
    if count == 0 {
        return None;
    }
    let mut cursor = start;
    for _ in 0..count {
        cursor = (cursor + 1) % count;
        if accepts(cursor) {
            return Some(cursor);
        }
    }
    None
}

// ---------------------------------------------------------------------------
// 0x004BFxxx / 0x004Cxxxx
// ---------------------------------------------------------------------------

/// `sub_4BFE50` (`0x004BFE50`): clear its 16 by 4 word tables to `0xFFFF`
/// and, when `dword_7C4720 != 0`, return the first index below
/// `dword_7C471C` whose `dword_7C3E88[34*j]` has bit 8 set.  `None` models
/// `dword_741CC4 = -1` with return value 0.
pub fn sub_4bfe50_select_device(
    table: &mut [[u16; 4]; 16],
    enabled: bool,
    kinds: &[u32],
) -> Option<usize> {
    for row in table.iter_mut() {
        *row = [u16::MAX; 4];
    }
    if enabled {
        for (index, &kind) in kinds.iter().enumerate() {
            if (kind & 8) != 0 {
                return Some(index);
            }
        }
    }
    None
}

/// `sub_4C1760` (`0x004C1760`): when `enabled` (`dword_7C4708 != 0`) and
/// `tick >= *deadline`, advance `*deadline` to `tick + (step >> 3)`.
/// `invert` is bit 1 of `dword_7C3E88[34*dword_741CC4]`: it rewrites `angle`
/// from the cardinal set `{0, 360, 180}` to `90` for an odd tick and `270`
/// for an even tick, maps angles `<= 0` or `>= 180` to 270 and everything
/// else to 90.  Returns `(angle, called_sub_46EB20)`.
pub fn sub_4c1760_update_angle(
    angle: i32,
    tick: i32,
    deadline: &mut i32,
    step: i32,
    enabled: bool,
    invert: bool,
) -> (i32, bool) {
    if !enabled || tick < *deadline {
        return (angle, false);
    }
    *deadline = tick.wrapping_add(step >> 3);
    let mut out = angle;
    if invert {
        if angle == 0 || angle == 360 || angle == 180 {
            out = if (tick & 1) != 0 { 90 } else { 270 };
        } else if angle <= 0 || angle >= 180 {
            out = 270;
        } else {
            out = 90;
        }
    }
    (out, true)
}

/// Letter table at `0x005C...` copied by `sub_4C2670`.
pub const SUB_4C2670_TITLE_LETTERS: &[u8; 7] = b"EGFSIWU";

/// `sub_4C2670` (`0x004C2670`): choose the title-letter byte.  The table is
/// `"EGFSIWU"`; the byte at `dword_8287B8` (pairfinal 0) indexes it.  When
/// `sub_505340()` is non-zero and the indexed byte is zero, the letter
/// becomes 6.  `None` for an index past the eight-byte string (seven letters
/// plus terminator).  The file loading after the sprintf is not modelled.
pub fn sub_4c2670_title_letter(index: usize, fallback: bool) -> Option<u8> {
    let letter = match index {
        0..=6 => SUB_4C2670_TITLE_LETTERS[index],
        7 => 0,
        _ => return None,
    };
    Some(if fallback && letter == 0 { 6 } else { letter })
}

/// Inputs of the `sub_4CF490` pause gate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub4cf490Inputs {
    /// `dword_7C4BE4`.
    pub mode: i32,
    /// `dword_853B74 != 0`.
    pub armed: bool,
    /// Return value of `sub_51EDA0`.
    pub probe: i32,
    /// `dword_7C4BF4`.
    pub game_mode: i32,
    /// `dword_853B64`.
    pub start_tick: i32,
    /// `dword_853B5C`.
    pub now: i32,
    /// `dword_853B2C != 0`.
    pub blocked: bool,
    /// `dword_853B60`.
    pub window_start: i32,
    /// `dword_9E6D54`.
    pub now_ms: i32,
}

/// Debounce latch used by `sub_4CF490`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Sub4cf490Gate {
    /// `dword_7CB060`.
    pub latch: bool,
    /// `dword_7CB064`.
    pub last_tick: i32,
}

/// `sub_4CF490` (`0x004CF490`): the pause/continue gate.  It returns 0 only
/// for mode 2 with `armed`, `probe == 0`; otherwise it returns 1 when the game
/// is not in mode 3, the start tick is still ahead, mode 2 is blocked, or the
/// `window_start - now` distance is outside `1..640`.  Inside that window a
/// 32 ms debounce toggles and records the latch.
pub fn sub_4cf490_gate(input: &Sub4cf490Inputs, gate: &mut Sub4cf490Gate) -> i32 {
    if input.mode == 2 && input.armed && input.probe == 0 {
        return 0;
    }
    if input.game_mode != 3 || input.start_tick > input.now || (input.mode == 2 && input.blocked) {
        return 1;
    }
    let distance = (input.window_start - input.now).max(0);
    if distance == 0 || distance >= 640 {
        return 1;
    }
    if input.now_ms.wrapping_sub(gate.last_tick) >= 32 {
        gate.latch = !gate.latch;
        gate.last_tick = input.now_ms;
    }
    i32::from(gate.latch)
}

// ---------------------------------------------------------------------------
// 0x004Dxxxx / 0x004Exxx
// ---------------------------------------------------------------------------

/// Bright and dim ARGB colours written by `sub_4D5A60`.
pub const SUB_4D5A60_BRIGHT_COLOR: u32 = 0x9FFA_FA00;
pub const SUB_4D5A60_DIM_COLOR: u32 = 0x9FFA_0000;
/// `flt_7CB070`, the timer scale loaded before the colour store
/// (pairfinal bits `0x40666667`).
pub const SUB_4D5A60_TIMER_BITS: u32 = 0x4066_6667;

/// `sub_4D5A60` (`0x004D5A60`): choose the gauge colour from
/// `*(int *)(a2 + 2568)`.  Values below 64 produce no store (`None`).
/// Otherwise the bright colour is used when the value is at least 148 or its
/// low five bits are at least `0x10`; the remaining values use the dim
/// colour.  The text/timer draw side effects are not modelled.
pub fn sub_4d5a60_gauge_color(value: i32) -> Option<u32> {
    if value < 64 {
        return None;
    }
    Some(if value >= 148 || (value & 0x1F) >= 0x10 {
        SUB_4D5A60_BRIGHT_COLOR
    } else {
        SUB_4D5A60_DIM_COLOR
    })
}

/// Five `(c0, c1, c2)` float triples used by `sub_4DB430`, read from
/// `0x005BC674`, `0x005BC6A4`, `0x005BC704`, `0x005BC734` and `0x005BC764`.
pub const RETAIL_4DB430_TABLE: [[f32; 3]; 5] = [
    [
        f32::from_bits(0x3DCC_CCCD),
        f32::from_bits(0x3DCC_CCCD),
        f32::from_bits(0x3E0A_3D71),
    ],
    [
        f32::from_bits(0x3E80_0000),
        f32::from_bits(0x3E80_0000),
        f32::from_bits(0x3E0A_3D71),
    ],
    [
        f32::from_bits(0x3EDE_147B),
        f32::from_bits(0x3E80_0000),
        f32::from_bits(0x3D8A_3D71),
    ],
    [
        f32::from_bits(0x3F15_70A4),
        f32::from_bits(0x3E80_0000),
        f32::from_bits(0x3DA5_E354),
    ],
    [
        f32::from_bits(0x3F3B_D70A),
        f32::from_bits(0x3E80_0000),
        f32::from_bits(0x3D8A_3D71),
    ],
];

/// `sub_4DB430` (`0x004DB430`): interpolate one of five profile curves with
/// the pairfinal tick `dword_853A98` (0xF00 = 3840).  `v6 = tick * 0.3125`,
/// `v7 = tick * 0.6875`, `v5 = v7 - v6`, and the returned integer is
/// `(int)(row[2] * v5 * 0.5 + row[0] * v5 + v6)` in `f32`.  Unknown profile
/// numbers return `None` (the original leaves `sub_4EC710` uncalled).
pub fn sub_4db430_value(entry: usize, tick: i32) -> Option<i32> {
    let row = RETAIL_4DB430_TABLE.get(entry)?;
    let time = tick as f64;
    let base = (time * 0.3125) as f32;
    let upper = (time * 0.6875) as f32;
    let span = upper - base;
    let value = ((row[2] * span) * 0.5 + row[0] * span) + base;
    Some(value as i32)
}

/// `sub_4DF400` (`0x004DF400`): read `selector & 0x0F` as the result; store
/// that nibble into `slot`.  If `slot` was non-zero before the store, clear
/// the low nibble of `selector`.  Returns the old selector nibble.
pub fn sub_4df400_store(slot: &mut u8, selector: &mut u8) -> u8 {
    let old = *selector & 0x0F;
    if *slot != 0 {
        *slot = old;
        *selector &= 0xF0;
    } else {
        *slot = old;
    }
    old
}

// Binding builders: the decompiler writes a 19-dword table on the stack.  The
// stack buffer is first seeded from the static templates at `0x005BCA14`
// (`sub_4E1340`) and then only the literals below are overwritten.  Every
// written entry is `code + (a2 << 28)`; untouched slots keep the template.

/// Static 19-dword binding template copied by `sub_4E1340` from `0x005BCA14`.
pub const RETAIL_4E1340_STATIC_A: [u32; 19] = [
    0x0000_4D04,
    0x0000_4B04,
    0x0000_4804,
    0x0000_5004,
    0x2000_3904,
    0x4100_1E04,
    0x5A00_2C04,
    0x4300_2E04,
    0x4800_2304,
    0x4200_3004,
    0x5200_1304,
    0x5300_1F04,
    0x4C00_2604,
    0x2C00_3304,
    0x2E00_3404,
    0x4E00_3104,
    0x5700_1104,
    0x4A00_2404,
    0x4B00_2504,
];

/// Static 38-dword binding template at `0x005BCA60`: two 19-dword tables.
pub const RETAIL_4E1340_STATIC_B: [u32; 38] = [
    0x4700_2204,
    0x4400_2004,
    0x5200_1304,
    0x4600_2104,
    0x2000_3904,
    0x4100_1E04,
    0x5A00_2C04,
    0x5100_1004,
    0x5700_1104,
    0x4500_1204,
    0x5800_2D04,
    0x5300_1F04,
    0x5900_1504,
    0x4300_2E04,
    0x5600_2F04,
    0x4E00_3104,
    0x4200_3004,
    0x4800_2304,
    0x3F00_3504,
    0x0000_4D04,
    0x0000_4B04,
    0x0000_4804,
    0x0000_5004,
    0x0000_5204,
    0x0000_4904,
    0x0000_5104,
    0x4B00_2504,
    0x4D00_3204,
    0x0000_4704,
    0x0000_4F04,
    0x5000_1904,
    0x4C00_2604,
    0x2C00_3304,
    0x2E00_3404,
    0x4F00_1804,
    0x4900_1704,
    0x4A00_2404,
    0x3A00_2704,
];

fn binding_base(a1: i32, a2: u32) -> [u32; 19] {
    if a1 != 1 {
        RETAIL_4E1340_STATIC_A
    } else {
        let mut table = [0_u32; 19];
        let offset = if a2 == 0 { 0 } else { 19 };
        table.copy_from_slice(&RETAIL_4E1340_STATIC_B[offset..offset + 19]);
        table
    }
}

fn build_bindings(codes: &[(usize, u32)], a1: i32, a2: u32) -> [u32; 19] {
    let mut table = binding_base(a1, a2);
    let tag = a2.wrapping_shl(28);
    for &(index, code) in codes {
        if index < table.len() {
            table[index] = code.wrapping_add(tag);
        }
    }
    table
}

const SUB_4E06C0_CODES: &[(usize, u32)] = &[
    (0, 0x0080_FF01),
    (1, 0x007F_0001),
    (2, 0x017F_0001),
    (3, 0x0180_FF01),
    (4, 2),
    (5, 1_282),
    (6, 514),
    (7, 258),
    (8, 1_026),
    (10, 770),
];

const SUB_4E0790_CODES: &[(usize, u32)] = &[
    (0, 0x0080_FF01),
    (1, 0x007F_0001),
    (2, 2),
    (3, 258),
    (4, 2_306),
    (5, 514),
    (6, 770),
    (8, 1_538),
    (9, 1_283),
    (10, 1_026),
    (12, 1_282),
    (13, 1_795),
    (14, 771),
];

const SUB_4E0890_CODES: &[(usize, u32)] = &[
    (0, 0x0080_FF01),
    (1, 0x007F_0001),
    (2, 2),
    (3, 258),
    (4, 514),
    (5, 1_282),
    (6, 1_026),
    (7, 770),
    (8, 1_794),
    (10, 2_306),
    (11, 2_050),
    (12, 1_538),
];

const SUB_4E0A90_CODES: &[(usize, u32)] = &[
    (0, 0x0080_FF01),
    (1, 0x007F_0001),
    (2, 2),
    (3, 514),
    (5, 1_026),
    (6, 1_282),
    (8, 770),
    (9, 1_283),
    (10, 258),
    (11, 1_538),
    (12, 259),
    (13, 1_795),
    (14, 771),
];

const SUB_4E0B90_CODES: &[(usize, u32)] = &[
    (0, 0x0080_FF01),
    (1, 0x007F_0001),
    (2, 0x027F_0001),
    (3, 0x0280_FF01),
    (4, 2),
    (5, 258),
    (6, 770),
    (7, 514),
    (8, 2_050),
    (9, 1_026),
    (10, 1_794),
    (11, 1_538),
    (12, 1_282),
];

const SUB_4E0C90_CODES: &[(usize, u32)] = &[
    (0, 0x0080_FF01),
    (1, 0x007F_0001),
    (2, 2),
    (3, 514),
    (4, 258),
    (10, 770),
];

const SUB_4E0E40_CODES: &[(usize, u32)] = &[
    (0, 0x0080_FF01),
    (1, 0x007F_0001),
    (2, 2),
    (3, 770),
    (4, 514),
    (5, 1_026),
    (6, 1_794),
    (8, 1_282),
    (9, 1_283),
    (10, 258),
    (11, 1_538),
    (13, 1_795),
    (14, 771),
];

const SUB_4E0F40_CODES: &[(usize, u32)] = &[
    (0, 0x0080_FF01),
    (1, 0x007F_0001),
    (2, 0x017F_0001),
    (3, 0x0180_FF01),
    (4, 2),
    (5, 1_794),
    (6, 1_538),
    (8, 258),
    (9, 770),
    (10, 514),
    (11, 1_026),
    (12, 1_282),
];

const SUB_4E1250_CODES: &[(usize, u32)] = &[
    (0, 0x0080_FF01),
    (1, 0x007F_0001),
    (2, 0x02FF_0001),
    (3, 2),
    (4, 514),
    (7, 258),
    (8, 770),
    (9, 1_283),
    (10, 2_050),
    (12, 1_538),
    (13, 1_795),
    (14, 771),
];

/// `sub_4E06C0` (`0x004E06C0`): build and install the 19-entry binding table
/// for selector `a1` and slot `a2`.  The base is the static template selected
/// by `sub_4E1340`; overrides are `code + (a2 << 28)`.
pub fn sub_4e06c0_bindings(a1: i32, a2: u32) -> [u32; 19] {
    build_bindings(SUB_4E06C0_CODES, a1, a2)
}

/// `sub_4E0790` (`0x004E0790`): build the binding table for `(a1, a2)`.
pub fn sub_4e0790_bindings(a1: i32, a2: u32) -> [u32; 19] {
    build_bindings(SUB_4E0790_CODES, a1, a2)
}

/// `sub_4E0890` (`0x004E0890`): build the binding table for `(a1, a2)`.
pub fn sub_4e0890_bindings(a1: i32, a2: u32) -> [u32; 19] {
    build_bindings(SUB_4E0890_CODES, a1, a2)
}

/// `sub_4E0A90` (`0x004E0A90`): build the binding table for `(a1, a2)`.
pub fn sub_4e0a90_bindings(a1: i32, a2: u32) -> [u32; 19] {
    build_bindings(SUB_4E0A90_CODES, a1, a2)
}

/// `sub_4E0B90` (`0x004E0B90`): build the binding table for `(a1, a2)`.
pub fn sub_4e0b90_bindings(a1: i32, a2: u32) -> [u32; 19] {
    build_bindings(SUB_4E0B90_CODES, a1, a2)
}

/// `sub_4E0C90` (`0x004E0C90`): build the binding table for `(a1, a2)`.
pub fn sub_4e0c90_bindings(a1: i32, a2: u32) -> [u32; 19] {
    build_bindings(SUB_4E0C90_CODES, a1, a2)
}

/// `sub_4E0E40` (`0x004E0E40`): build the binding table for `(a1, a2)`.
pub fn sub_4e0e40_bindings(a1: i32, a2: u32) -> [u32; 19] {
    build_bindings(SUB_4E0E40_CODES, a1, a2)
}

/// `sub_4E0F40` (`0x004E0F40`): build the binding table for `(a1, a2)`.
pub fn sub_4e0f40_bindings(a1: i32, a2: u32) -> [u32; 19] {
    build_bindings(SUB_4E0F40_CODES, a1, a2)
}

/// `sub_4E1250` (`0x004E1250`): build the binding table for `(a1, a2)`.
pub fn sub_4e1250_bindings(a1: i32, a2: u32) -> [u32; 19] {
    build_bindings(SUB_4E1250_CODES, a1, a2)
}

/// The three mutable binding arrays touched by `sub_4E0450`:
/// `0x007C4724`, `0x007C4770` and `0x007C47BC`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BindingTables {
    pub table_a: [u32; 19],
    pub table_b: [u32; 19],
    pub table_c: [u32; 19],
}

/// `sub_4E1340` (`0x004E1340`): re-seed the global binding arrays from the
/// static templates at `0x005BCA14` and `0x005BCA60`.  `a1 != 1` writes the
/// 19-dword template into `table_a`; for `a1 == 1`, `a2 == 0` writes the
/// first template half into `table_b`, `a2 == 1` the second half into
/// `table_c`, and `a2 == 2` both halves.  Other selector pairs are not
/// modelled and return `false` without a change.
pub fn sub_4e1340_reset_binding_tables(a1: i32, a2: u32, tables: &mut BindingTables) -> bool {
    if a1 != 1 {
        tables.table_a = RETAIL_4E1340_STATIC_A;
        return true;
    }
    let mut first = [0_u32; 19];
    first.copy_from_slice(&RETAIL_4E1340_STATIC_B[..19]);
    let mut second = [0_u32; 19];
    second.copy_from_slice(&RETAIL_4E1340_STATIC_B[19..]);
    match a2 {
        0 => {
            tables.table_b = first;
            true
        }
        1 => {
            tables.table_c = second;
            true
        }
        2 => {
            tables.table_b = first;
            tables.table_c = second;
            true
        }
        _ => false,
    }
}

/// `sub_4E5CF0` (`0x004E5CF0`): update the two progress flags and the
/// percentage word.  `current_hi` and `origin_hi` are the `>> 16` words of
/// `a1[37]` and `a1[35]`, `total` is `sub_4E5530(a1[43])`, and
/// `packed_flags` is the dword at `v5 + 92`.  Bit 1 is set when
/// `current_hi > 0`; bit 2 when `current_hi < total - origin_hi`.  The
/// returned word is `100 * current_hi / total`, or 0 when `total == 0`.
pub fn sub_4e5cf0_progress(
    current_hi: i32,
    origin_hi: i32,
    total: i32,
    packed_flags: u32,
) -> (u32, u16) {
    let mut flags = packed_flags & !0x0000_0006;
    if current_hi > 0 {
        flags |= 2;
    }
    if current_hi < total - origin_hi {
        flags |= 4;
    }
    let percent = if total != 0 {
        (100_i32.wrapping_mul(current_hi) / total) as u16
    } else {
        0
    };
    (flags, percent)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sub_483130_scroll_window_clamps_and_recenters() {
        let mut state = ScrollWindowState {
            current: -5,
            count: 200,
            width: 10,
            start: 100,
            end: 109,
        };
        assert_eq!(sub_483130_scroll_window(&mut state), 10);
        assert_eq!(
            state,
            ScrollWindowState {
                current: 0,
                count: 200,
                width: 10,
                start: 0,
                end: 9,
            }
        );

        let mut state = ScrollWindowState {
            current: 105,
            count: 200,
            width: 10,
            start: 100,
            end: 109,
        };
        assert_eq!(sub_483130_scroll_window(&mut state), 105);
        assert_eq!((state.start, state.end, state.current), (100, 109, 105));

        let mut state = ScrollWindowState {
            current: 150,
            count: 200,
            width: 10,
            start: 100,
            end: 109,
        };
        assert_eq!(sub_483130_scroll_window(&mut state), 150);
        assert_eq!((state.start, state.end, state.current), (141, 150, 150));

        let mut state = ScrollWindowState {
            current: 250,
            count: 200,
            width: 10,
            start: 100,
            end: 109,
        };
        assert_eq!(sub_483130_scroll_window(&mut state), 199);
        assert_eq!((state.start, state.end, state.current), (190, 199, 199));
    }

    #[test]
    fn sub_489650_and_4b220_force_feedback_bits() {
        // Pairfinal dword_5B7A14 = 1; the toggle stores 0.
        let new_value = sub_48b220_toggle(true);
        assert!(!new_value);
        assert!(sub_48b220_toggle(false));
        let (old, updated) = sub_489650_set_flag(0xFFFF_FFFF, u32::from(new_value));
        assert_eq!(old, 0x0400_0000);
        assert_eq!(updated, 0xFFFF_FFFF);
        let (old, updated) = sub_489650_set_flag(0xFFFF_FFFF, 0);
        assert_eq!(old, 0x0400_0000);
        assert_eq!(updated, 0xFFFF_FFFF);
        let (old, updated) = sub_489650_set_flag(0, 1);
        assert_eq!((old, updated), (0, 0));
    }

    #[test]
    fn sub_489690_and_4b320_axis_bits() {
        // Pairfinal dword_5B7C60 = 1; the toggle stores 0.
        let new_value = sub_48b320_toggle(true);
        assert!(!new_value);
        assert!(sub_48b320_toggle(false));
        let (old, updated) = sub_489690_set_flag(0xFFFF_FFFF, u32::from(new_value));
        assert_eq!(old, 0x0200_0000);
        assert_eq!(updated, 0xFFFF_FFFF);
        let (old, updated) = sub_489690_set_flag(0xFFFF_FFFF, 1);
        assert_eq!(old, 0x0200_0000);
        assert_eq!(updated, 0xFDFF_FFFF);
        let (old, updated) = sub_489690_set_flag(0x0200_0000, 1);
        assert_eq!((old, updated), (0x0200_0000, 0));
    }

    #[test]
    fn sub_48a0d0_lerp_argb_clamps_and_truncates_each_channel() {
        let start = [0_u8, 64, 128, 255];
        let end = [255_u8, 192, 128, 0];
        assert_eq!(sub_48a0d0_lerp_argb(start, end, -1.0), start);
        assert_eq!(sub_48a0d0_lerp_argb(start, end, 2.0), end);
        assert_eq!(sub_48a0d0_lerp_argb(start, end, 0.5), [127, 128, 128, 127]);
        assert_eq!(sub_48a0d0_lerp_argb(start, end, 0.25), [63, 96, 128, 191]);
        assert_eq!(sub_48a0d0_lerp_argb(start, start, 0.75), start);
    }

    #[test]
    fn sub_48af50_defaults_fill_missing_fields_and_clear_two_slots() {
        let mut state = Sub48af50Defaults::default();
        assert!(sub_48af50_apply_defaults(&mut state));
        assert_eq!(
            (
                state.at_88,
                state.at_96,
                state.at_98,
                state.at_100,
                state.at_160,
                state.at_164,
                state.at_172
            ),
            (280, 3, 0, 0, 18, 0xFFFF_FFFF, 1)
        );

        let mut state = Sub48af50Defaults {
            at_88: 7,
            at_96: 9,
            at_98: 5,
            at_100: 6,
            at_160: 2,
            at_164: 3,
            at_172: 4,
        };
        assert!(!sub_48af50_apply_defaults(&mut state));
        assert_eq!(
            (
                state.at_88,
                state.at_96,
                state.at_98,
                state.at_100,
                state.at_160,
                state.at_164,
                state.at_172
            ),
            (7, 9, 0, 0, 2, 3, 4)
        );
    }

    #[test]
    fn sub_48ea30_option_kind_uses_comma_tokens() {
        // Pairfinal bytes at 0x00596FE5 and 0x00596FE7 are both 0x2C.
        assert_eq!(b',', 0x2C);
        assert_eq!(sub_48ea30_select_kind("R,L,C", 0), Some(2));
        assert_eq!(sub_48ea30_select_kind("R,L,C", 1), Some(1));
        assert_eq!(sub_48ea30_select_kind("R,L,C", 2), Some(4));
        assert_eq!(sub_48ea30_select_kind("rfoo,lbar,cbaz", 0), Some(2));
        assert_eq!(sub_48ea30_select_kind("rfoo,lbar,cbaz", 1), Some(1));
        assert_eq!(sub_48ea30_select_kind("rfoo,lbar,cbaz", 2), Some(4));
        assert_eq!(sub_48ea30_select_kind("alpha,,C", 1), Some(4));
        assert_eq!(sub_48ea30_select_kind("R,L", 2), None);
        assert_eq!(sub_48ea30_select_kind("s,L", 0), None);
        assert_eq!(sub_48ea30_select_kind("", 0), None);
    }

    #[test]
    fn sub_490340_3a0_500_prompt_gates_use_pairfinal_flags() {
        // Pairfinal: dword_826518 = 0, dword_7C4D3C = 0, dword_729284 = 1.
        assert!(sub_490340_allows(0, 1, 0, false, false));
        assert!(sub_490340_allows(1, 0, 0, false, false));
        assert!(sub_490340_allows(1, 1, 1, false, false));
        assert!(sub_490340_allows(1, 1, 0, true, false));
        assert!(sub_490340_allows(1, 1, 0, false, true));
        assert!(!sub_490340_allows(1, 1, 0, false, false));

        assert!(sub_4903a0_allows(2, 1, 0, 100, 27, false));
        assert!(sub_4903a0_allows(0, 0, 0, 100, 27, false));
        assert!(sub_4903a0_allows(0, 1, 1, 100, 27, false));
        assert!(!sub_4903a0_allows(0, 1, 0, 100, 5, true));
        assert!(!sub_4903a0_allows(0, 1, 0, 5, 27, true));
        assert!(!sub_4903a0_allows(0, 1, 0, 5, 5, false));
        assert!(sub_4903a0_allows(0, 1, 0, 5, 5, true));

        assert!(!sub_490500_is_available(-1, true, 0));
        assert!(!sub_490500_is_available(100, true, 0));
        assert!(!sub_490500_is_available(5, false, 0));
        assert!(sub_490500_is_available(5, true, 0x66));
        assert!(sub_490500_is_available(5, true, 0x42));
        assert!(!sub_490500_is_available(5, true, 0x99));
        assert!(!sub_490500_is_available(5, true, 0x01));
    }

    #[test]
    fn sub_495040_and_4958d0_map_events_to_status() {
        // Pairfinal dword_5B81B4 = 0x0B.
        assert_eq!(sub_495040_status(0, 1, 11), (0, None));
        assert_eq!(sub_495040_status(1, 0, 11), (11, Some(1)));
        assert_eq!(sub_495040_status(1, 1, 11), (2, Some(1)));
        assert_eq!(sub_495040_status(1, 2, 11), (2, Some(0)));
        assert_eq!(sub_495040_status(1, -1, 11), (2, Some(0)));
        assert_eq!(sub_495040_status(2, 0, 11), (0, None));
        assert_eq!(sub_495040_status(3, 0, 11), (2, Some(1)));

        assert_eq!(sub_4958d0_status(0, 0), (0, None, false));
        assert_eq!(sub_4958d0_status(1, 0), (13, Some(1), true));
        assert_eq!(sub_4958d0_status(1, 1), (15, Some(1), false));
        assert_eq!(sub_4958d0_status(1, 2), (15, Some(1), false));
        assert_eq!(sub_4958d0_status(2, 0), (0, None, false));
        assert_eq!(sub_4958d0_status(3, 0), (15, Some(1), false));
    }

    #[test]
    fn sub_495880_and_497b30_choose_mode_actions() {
        assert_eq!(sub_495880_dispatch(0), None);
        assert_eq!(sub_495880_dispatch(1), Some(1));
        assert_eq!(sub_495880_dispatch(2), Some(0));
        assert_eq!(sub_495880_dispatch(3), None);
        assert_eq!(sub_495880_dispatch(4), None);

        assert_eq!(sub_497b30_result(false, 1), (11, false));
        assert_eq!(sub_497b30_result(true, 0), (11, false));
        assert_eq!(sub_497b30_result(true, 1), (2, true));
        assert_eq!(sub_497b30_result(true, 2), (2, true));
        assert_eq!(sub_497b30_result(true, 3), (11, false));
        assert_eq!(sub_497b30_result(true, 4), (2, true));
    }

    #[test]
    fn sub_498440_animation_codes_follow_selector_and_mode() {
        // Pairfinal: selector dword_72AF24 = 0 and mode dword_7C4BF4 = 0.
        assert_eq!(sub_498440_animation(0, 0), Some(1));
        assert_eq!(sub_498440_animation(0, 1), Some(1));
        assert_eq!(sub_498440_animation(0, 2), Some(3));
        assert_eq!(sub_498440_animation(0, 3), Some(4));
        assert_eq!(sub_498440_animation(0, 4), Some(1));
        assert_eq!(sub_498440_animation(1, 0), Some(0));
        assert_eq!(sub_498440_animation(3, 1), Some(2));
        assert_eq!(sub_498440_animation(3, 2), None);
        assert_eq!(sub_498440_animation(2, 2), None);
    }

    #[test]
    fn sub_49c670_sizes_use_quarter_and_three_rates() {
        assert_eq!(0.1_f64.to_bits(), 0x3FB9_9999_9999_999A);
        assert_eq!(0.15_f64.to_bits(), 0x3FC3_3333_3333_3333);
        assert_eq!(0.05_f64.to_bits(), 0x3FA9_9999_9999_999A);
        assert_eq!(0.25_f64.to_bits(), 0x3FD0_0000_0000_0000);

        let values = [4.0, 4.0, 4.0, 4.0, 2.0, 2.0, 2.0, 2.0, 10.0, 20.0];
        assert_eq!(
            sub_49c670_compute(&values, 20.0),
            [20.0_f32, 60.0, 4.0, 2.0]
        );
        assert_eq!(sub_49c670_compute(&[0.0; 10], 0.0), [0.0_f32; 4]);

        let ceil_values = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 1.0];
        assert_eq!(
            sub_49c670_compute(&ceil_values, 3.0),
            [1.0_f32, 1.0, 1.0, 1.0]
        );
    }

    #[test]
    fn sub_49f680_compares_three_part_versions() {
        // Pairfinal dword_7C3C10 = 0 selects the parsing branch.
        assert_eq!(sub_49f680_compare("1:2:3", "1:2:3"), 0);
        assert_eq!(sub_49f680_compare("1:2:4", "1:2:3"), 1);
        assert_eq!(sub_49f680_compare("1:2:2", "1:2:3"), -1);
        assert_eq!(sub_49f680_compare("1:3:0", "1:2:9"), 1);
        assert_eq!(sub_49f680_compare("2:0:0", "1:9:9"), 1);
        assert_eq!(sub_49f680_compare("0:99:0", "0:100:0"), -1);
        assert_eq!(sub_49f680_compare("0:100:0", "0:99:9"), 1);
    }

    #[test]
    fn sub_4a1020_menu_events_return_table_scores() {
        let scores = [3, 5, 7, 0, 0];
        let modes = [1, 9, 4, 0, 0];
        assert_eq!(
            sub_4a1020_handler(1, 1, &scores, &modes, 13),
            (13, Some(1), Some(9))
        );
        assert_eq!(
            sub_4a1020_handler(1, 0, &scores, &modes, 13),
            (3, Some(1), None)
        );
        assert_eq!(
            sub_4a1020_handler(1, 2, &scores, &modes, 13),
            (7, Some(1), None)
        );
        assert_eq!(
            sub_4a1020_handler(3, -1, &scores, &modes, 13),
            (2, Some(1), None)
        );
        assert_eq!(
            sub_4a1020_handler(0, 0, &scores, &modes, 13),
            (0, Some(0), None)
        );
        assert_eq!(
            sub_4a1020_handler(1, -1, &scores, &modes, 13),
            (2, Some(0), None)
        );
    }

    #[test]
    fn sub_4a2670_postgame_selection_uses_pairfinal_level2() {
        // Pairfinal: dword_729398 = 5, dword_7C4D04 = 2, selected fields = 0.
        let mut state = Sub4a2670State::default();
        assert_eq!(sub_4a2670_update(&mut state, 5, None, 2), 0);
        assert_eq!(state.selected, 0);
        assert_eq!(state.alt, 0);
        assert_eq!(state.mirror_selected, 0);
        assert_eq!(state.mirror_alt, 0);

        state.selected = 7;
        state.alt = 3;
        assert_eq!(sub_4a2670_update(&mut state, 9, Some(11), 8), 0);
        assert_eq!((state.selected, state.alt), (7, 3));
        assert_eq!((state.mirror_selected, state.mirror_alt), (7, 3));

        assert_eq!(sub_4a2670_update(&mut state, 5, Some(4), 8), 0);
        assert_eq!((state.selected, state.alt), (4, 3));
        assert_eq!((state.mirror_selected, state.mirror_alt), (4, 3));
    }

    #[test]
    fn sub_4a27f0_latch_detects_change_and_zero_prompt() {
        let mut latch = Sub4a27f0Latch::default();
        assert_eq!(sub_4a27f0_sync(&mut latch), (9, false));

        let mut latch = Sub4a27f0Latch {
            current: 5,
            last_current: 5,
            value: 7,
            last_value: 8,
        };
        assert_eq!(sub_4a27f0_sync(&mut latch), (0, true));
        assert_eq!(latch.last_value, 7);
        assert_eq!(sub_4a27f0_sync(&mut latch), (0, false));

        let mut latch = Sub4a27f0Latch {
            current: 6,
            last_current: 5,
            value: 7,
            last_value: 7,
        };
        assert_eq!(sub_4a27f0_sync(&mut latch), (0, true));
        assert_eq!(latch.last_current, 6);
    }

    #[test]
    fn sub_4a32f0_cycles_four_showcase_steps() {
        // Pairfinal dword_72B830 = 0.
        assert_eq!(sub_4a32f0_next(0), 1);
        assert_eq!(sub_4a32f0_next(1), 2);
        assert_eq!(sub_4a32f0_next(2), 3);
        assert_eq!(sub_4a32f0_next(3), 0);
        assert_eq!(sub_4a32f0_next(4), 1);
    }

    #[test]
    fn sub_4a66c0_text_placement_matches_mode_table() {
        // Pairfinal dword_7C4CE4 = 0 places the caption at (250, 410).
        assert_eq!(sub_4a66c0_text_placement(0), (250, 410));
        assert_eq!(sub_4a66c0_text_placement(7), (250, 410));
        assert_eq!(sub_4a66c0_text_placement(8), (250, 410));
        assert_eq!(sub_4a66c0_text_placement(4), (200, 430));
        for mode in [1, 2, 3, 5, 6, 9, -1] {
            assert_eq!(sub_4a66c0_text_placement(mode), (465, 390));
        }
        assert_eq!(SUB_4A66C0_TEXT_COLOR, 4_754_685);
        assert_eq!(SUB_4A66C0_TEXT_COLOR, 0x0048_8CFD);
    }

    #[test]
    fn sub_4a76a0_midpoint_uses_signed_half() {
        assert_eq!(sub_4a76a0_center_y(4 << 16, 0x000A_0000), 12);
        assert_eq!(sub_4a76a0_center_y(5 << 16, 0x000A_0000), 12);
        assert_eq!(sub_4a76a0_center_y(0x0005_FFFF, 0x000A_0000), 12);
        assert_eq!(sub_4a76a0_center_y(-5 << 16, 0x000A_0000), 8);
        assert_eq!(sub_4a76a0_center_y(0, 0xFFF6_0000_u32 as i32), -10);
        assert_eq!(sub_4a76a0_center_y(-3 << 16, 0), -1);
        assert_eq!(sub_4a76a0_center_y(3 << 16, 0), 1);
    }

    #[test]
    fn sub_4a7c40_hit_test_requires_distance_below_sixteen() {
        assert!(sub_4a7c40_near(10, 20, 10, 35));
        assert!(!sub_4a7c40_near(10, 20, 10, 36));
        assert!(sub_4a7c40_near(-8, 7, 0, 0));
        assert!(!sub_4a7c40_near(-8, 8, 0, 0));
        assert!(sub_4a7c40_near(0x1_0003, 0, 0, 0));
        assert!(!sub_4a7c40_near(0x8000, 0, 0, 0));
    }

    #[test]
    fn sub_4a7d50_direction_table_maps_ring() {
        assert_eq!(sub_4a7d50_direction(-1), Some((0.0, 0.0)));
        let expected = [
            (0.0, 1.0),
            (-1.0, 1.0),
            (-1.0, 0.0),
            (-1.0, -1.0),
            (0.0, -1.0),
            (1.0, -1.0),
            (1.0, 0.0),
            (1.0, 1.0),
        ];
        for (index, value) in expected.iter().enumerate() {
            assert_eq!(sub_4a7d50_direction(index as i32), Some(*value));
        }
        assert_eq!(sub_4a7d50_direction(-2), None);
        assert_eq!(sub_4a7d50_direction(8), None);
        assert_eq!(1.0_f32.to_bits(), 1_065_353_216);
        assert_eq!((-1.0_f32).to_bits(), 0xBF80_0000);
        assert_eq!((-1.0_f32).to_bits() as i32, -1_082_130_432);
    }

    #[test]
    fn sub_4a7f60_control_keys_consume_events() {
        // Pairfinal dword_7414CC = 0 disables the whole filter.
        assert_eq!(sub_4a7f60_key(false, 19_200), 0);
        assert_eq!(sub_4a7f60_key(false, 13), 0);
        assert_eq!(sub_4a7f60_key(true, 19_200), 2);
        assert_eq!(sub_4a7f60_key(true, 19_712), 2);
        assert_eq!(sub_4a7f60_key(true, 32), 2);
        assert_eq!(sub_4a7f60_key(true, 13), 0);
        assert_eq!(sub_4a7f60_key(true, 65), 0);
    }

    #[test]
    fn sub_4af130_enter_toggles_the_state_word() {
        assert_eq!(sub_4af130_enter(13, 0), (2, 1));
        assert_eq!(sub_4af130_enter(13, 1), (2, 0));
        assert_eq!(sub_4af130_enter(13, 7), (2, 0));
        assert_eq!(sub_4af130_enter(27, 0), (0, 0));
        assert_eq!(sub_4af130_enter(32, 1), (0, 1));
    }

    #[test]
    fn sub_4af310_and_4af3f0_reset_defaults_and_clear_slots() {
        let mut state = Sub4af310State::default();
        sub_4af310_init(&mut state, [11, 22, 33, 44]);
        assert_eq!(state.at_96, 0);
        assert_eq!(state.at_100, 0);
        assert_eq!(state.at_104, 0);
        assert_eq!(state.at_108, 10);
        assert_eq!(state.at_112, 0);
        assert_eq!(state.at_114, 9);
        assert_eq!(
            [state.at_116, state.at_118, state.at_120, state.at_122],
            [11, 22, 33, 44]
        );
        assert_eq!(state.at_140, 0);

        let mut state = Sub4af310State {
            at_96: 1,
            at_100: 2,
            at_104: 3,
            at_108: 20,
            at_112: 4,
            at_114: 5,
            at_116: 6,
            at_118: 7,
            at_120: 8,
            at_122: 9,
            at_140: 10,
        };
        sub_4af310_init(&mut state, [1, 2, 3, 4]);
        assert_eq!(state.at_108, 20);
        assert_eq!(state.at_114, 19);
        assert_eq!(
            [state.at_116, state.at_118, state.at_120, state.at_122],
            [1, 2, 3, 4]
        );

        let mut cleanup = Sub4af3f0State {
            at_96: 5,
            at_100: 6,
            at_140: 9,
        };
        assert!(sub_4af3f0_cleanup(&mut cleanup));
        assert_eq!(
            cleanup,
            Sub4af3f0State {
                at_96: 0,
                at_100: 0,
                at_140: 0,
            }
        );
        assert!(!sub_4af3f0_cleanup(&mut cleanup));
    }

    #[test]
    fn sub_4ae6b0_and_4b0d60_drag_boundaries_differ_by_one() {
        assert_eq!(sub_4ae6b0_drag_signal(true, 7, 5, 5, 3, 0), (4, Some(5)));
        assert_eq!(sub_4b0d60_drag_signal(true, 7, 5, 5, 3, 0), (4, Some(5)));
        assert_eq!(sub_4ae6b0_drag_signal(true, 7, 5, 5, 4, 0), (0, Some(5)));
        assert_eq!(sub_4b0d60_drag_signal(true, 7, 5, 5, 4, 0), (4, Some(5)));
        assert_eq!(sub_4ae6b0_drag_signal(false, 7, 5, 5, 3, 0), (0, None));
        assert_eq!(sub_4b0d60_drag_signal(false, 7, 5, 5, 3, 0), (0, None));
        assert_eq!(sub_4ae6b0_drag_signal(true, 7, 5, -1, 3, 1), (3, Some(5)));
        assert_eq!(
            sub_4ae6b0_drag_signal(true, 7, 5, 5, 3, 4 << 16),
            (0, Some(5))
        );
        assert_eq!(sub_4ae6b0_drag_signal(true, 3, 5, 5, 3, 0), (4, Some(3)));
    }

    #[test]
    fn sub_4b2bc0_position_uses_pairfinal_scroll_origin() {
        // Pairfinal dword_741A58 = 0, so the step multiplier is 5.
        assert_eq!(sub_4b2bc0_position(40, 50, 3, 2, 10, 8, 0), (15, 58));
        assert_eq!(sub_4b2bc0_position(40, 50, 3, 1, 10, 8, 0), (15, 88));
        assert_eq!(sub_4b2bc0_position(0, 0, 0, 0, 8, 10, 4), (9 * -2 + 2, -2));
    }

    #[test]
    fn sub_4b2c50_and_4b2ce0_scroll_cursor_clamps() {
        let mut state = ScrollCursorState {
            enabled: true,
            selected: 2,
            overshoot: 1,
            top_hi: 5,
            first_hi: 0,
            limit_hi: 10,
            last_index: 8,
        };
        assert!(sub_4b2c50_next(&mut state, true));
        assert_eq!((state.selected, state.overshoot), (3, 2));

        let mut state = ScrollCursorState {
            enabled: true,
            selected: 9,
            overshoot: 0,
            top_hi: 10,
            first_hi: 0,
            limit_hi: 10,
            last_index: 8,
        };
        assert!(!sub_4b2c50_next(&mut state, false));
        assert_eq!((state.selected, state.overshoot), (7, 1));

        let mut state = ScrollCursorState {
            enabled: false,
            selected: 2,
            overshoot: 1,
            top_hi: 5,
            first_hi: 0,
            limit_hi: 10,
            last_index: 8,
        };
        assert!(!sub_4b2c50_next(&mut state, true));
        assert_eq!(state.selected, 2);
        assert!(!sub_4b2ce0_prev(&mut state, true));
        assert_eq!(state.selected, 2);

        let mut state = ScrollCursorState {
            enabled: true,
            selected: 2,
            overshoot: 1,
            top_hi: 5,
            first_hi: 0,
            limit_hi: 10,
            last_index: 8,
        };
        assert!(sub_4b2ce0_prev(&mut state, true));
        assert_eq!((state.selected, state.overshoot), (1, 1));

        let mut state = ScrollCursorState {
            enabled: true,
            selected: 2,
            overshoot: 3,
            top_hi: 5,
            first_hi: 0,
            limit_hi: 10,
            last_index: 8,
        };
        assert!(sub_4b2ce0_prev(&mut state, true));
        assert_eq!((state.selected, state.overshoot), (1, 1));

        let mut state = ScrollCursorState {
            enabled: true,
            selected: 5,
            overshoot: 3,
            top_hi: -1,
            first_hi: 0,
            limit_hi: 10,
            last_index: 8,
        };
        assert!(sub_4b2ce0_prev(&mut state, true));
        assert_eq!((state.selected, state.overshoot), (0, 0));
    }

    #[test]
    fn sub_4b71f0_scans_ring_to_first_matching_slot() {
        assert_eq!(sub_4b71f0_next_index(2, 5, |i| i == 4), Some(4));
        assert_eq!(sub_4b71f0_next_index(2, 5, |i| i == 2), Some(2));
        assert_eq!(sub_4b71f0_next_index(0, 3, |i| i == 0), Some(0));
        assert_eq!(sub_4b71f0_next_index(0, 3, |_| false), None);
        assert_eq!(sub_4b71f0_next_index(0, 0, |_| true), None);
    }

    #[test]
    fn sub_4bfe50_clears_sixteen_slots_and_selects_flag8() {
        let mut table = [[0_u16; 4]; 16];
        // Pairfinal dword_7C471C = 1; unused words are returned by None/Some.
        assert_eq!(
            sub_4bfe50_select_device(&mut table, true, &[0, 4, 8, 12]),
            Some(2)
        );
        assert!(table.iter().all(|row| *row == [u16::MAX; 4]));
        assert_eq!(sub_4bfe50_select_device(&mut table, true, &[0, 4]), None);
        assert_eq!(sub_4bfe50_select_device(&mut table, false, &[8]), None);
    }

    #[test]
    fn sub_4c1760_rotation_uses_pairfinal_tick_1164() {
        let mut deadline = 0;
        assert_eq!(
            sub_4c1760_update_angle(0, 1164, &mut deadline, 80, true, true),
            (270, true)
        );
        assert_eq!(deadline, 1174);
        assert_eq!(
            sub_4c1760_update_angle(0, 1164, &mut deadline, 80, true, true),
            (0, false)
        );

        let mut deadline = 0;
        assert_eq!(
            sub_4c1760_update_angle(180, 1165, &mut deadline, 80, true, true),
            (90, true)
        );
        assert_eq!(deadline, 1175);

        let mut deadline = 0;
        assert_eq!(
            sub_4c1760_update_angle(360, 1164, &mut deadline, 80, true, true),
            (270, true)
        );
        let mut deadline = 0;
        assert_eq!(
            sub_4c1760_update_angle(90, 1, &mut deadline, 80, true, true),
            (90, true)
        );
        let mut deadline = 0;
        assert_eq!(
            sub_4c1760_update_angle(200, 1, &mut deadline, 80, true, true),
            (270, true)
        );
        let mut deadline = 0;
        assert_eq!(
            sub_4c1760_update_angle(179, 1, &mut deadline, 80, true, true),
            (90, true)
        );
        let mut deadline = 0;
        assert_eq!(
            sub_4c1760_update_angle(45, 1, &mut deadline, 80, false, true),
            (45, false)
        );
        assert_eq!(deadline, 0);
    }

    #[test]
    fn sub_4c2670_title_letter_uses_egf_siwu_table() {
        // Pairfinal dword_8287B8 = 0 selects the first table byte.
        for (index, letter) in SUB_4C2670_TITLE_LETTERS.iter().enumerate() {
            assert_eq!(sub_4c2670_title_letter(index, false), Some(*letter));
        }
        assert_eq!(sub_4c2670_title_letter(0, false), Some(b'E'));
        assert_eq!(sub_4c2670_title_letter(0, true), Some(b'E'));
        assert_eq!(sub_4c2670_title_letter(7, false), Some(0));
        assert_eq!(sub_4c2670_title_letter(7, true), Some(6));
        assert_eq!(sub_4c2670_title_letter(8, true), None);
    }

    #[test]
    fn sub_4cf490_gate_matches_pairfinal_ticks_and_debounces() {
        let mut gate = Sub4cf490Gate::default();
        let pairfinal = Sub4cf490Inputs {
            mode: 0,
            armed: false,
            probe: 0,
            game_mode: 0,
            start_tick: 512,
            now: 559,
            blocked: false,
            window_start: 0,
            now_ms: 4066,
        };
        assert_eq!(sub_4cf490_gate(&pairfinal, &mut gate), 1);
        assert_eq!(gate, Sub4cf490Gate::default());

        let armed = Sub4cf490Inputs {
            mode: 2,
            armed: true,
            probe: 0,
            game_mode: 3,
            start_tick: 100,
            now: 500,
            blocked: false,
            window_start: 600,
            now_ms: 100,
        };
        assert_eq!(sub_4cf490_gate(&armed, &mut gate), 0);
        assert_eq!(gate, Sub4cf490Gate::default());

        let mut active = Sub4cf490Inputs { probe: 5, ..armed };
        assert_eq!(sub_4cf490_gate(&active, &mut gate), 1);
        assert_eq!(
            gate,
            Sub4cf490Gate {
                latch: true,
                last_tick: 100,
            }
        );
        active.now_ms = 110;
        assert_eq!(sub_4cf490_gate(&active, &mut gate), 1);
        active.now_ms = 132;
        assert_eq!(sub_4cf490_gate(&active, &mut gate), 0);
        assert_eq!(
            gate,
            Sub4cf490Gate {
                latch: false,
                last_tick: 132,
            }
        );

        let mut fresh = Sub4cf490Gate::default();
        let mut edge = Sub4cf490Inputs {
            probe: 5,
            window_start: 500,
            ..armed
        };
        assert_eq!(sub_4cf490_gate(&edge, &mut fresh), 1);
        edge.window_start = 639;
        assert_eq!(sub_4cf490_gate(&edge, &mut fresh), 1);
        assert_eq!(fresh.last_tick, 100);
        edge.window_start = 640;
        assert_eq!(sub_4cf490_gate(&edge, &mut fresh), 1);
        edge.window_start = 1139;
        edge.now_ms = 132;
        assert_eq!(sub_4cf490_gate(&edge, &mut fresh), 0);

        let mut gate = Sub4cf490Gate::default();
        let mut blocked = Sub4cf490Inputs {
            probe: 5,
            blocked: true,
            ..armed
        };
        assert_eq!(sub_4cf490_gate(&blocked, &mut gate), 1);
        blocked.blocked = false;
        blocked.start_tick = 501;
        assert_eq!(sub_4cf490_gate(&blocked, &mut gate), 1);
        blocked.start_tick = 500;
        blocked.game_mode = 2;
        assert_eq!(sub_4cf490_gate(&blocked, &mut gate), 1);
    }

    #[test]
    fn sub_4d5a60_gauge_color_thresholds_64_148_and_low_bits() {
        assert_eq!(sub_4d5a60_gauge_color(63), None);
        assert_eq!(sub_4d5a60_gauge_color(64), Some(0x9FFA_0000));
        assert_eq!(sub_4d5a60_gauge_color(79), Some(0x9FFA_0000));
        assert_eq!(sub_4d5a60_gauge_color(80), Some(0x9FFA_FA00));
        assert_eq!(sub_4d5a60_gauge_color(147), Some(0x9FFA_FA00));
        assert_eq!(sub_4d5a60_gauge_color(148), Some(0x9FFA_FA00));
        assert_eq!(sub_4d5a60_gauge_color(160), Some(0x9FFA_FA00));
        assert_eq!(SUB_4D5A60_BRIGHT_COLOR as i32, -1_610_941_952);
        assert_eq!(SUB_4D5A60_DIM_COLOR as i32, -1_611_005_952);
        assert_eq!(SUB_4D5A60_TIMER_BITS, 0x4066_6667);
    }

    #[test]
    fn sub_4db430_interpolates_pairfinal_tick_3840() {
        // Pairfinal dword_853A98 = 0xF00 = 3840.
        let tick = 0x0F00;
        assert_eq!(
            (0..5)
                .map(|entry| sub_4db430_value(entry, tick).unwrap())
                .collect::<Vec<_>>(),
            vec![1441, 1657, 1873, 2098, 2305]
        );
        assert_eq!(
            (0..5)
                .map(|entry| sub_4db430_value(entry, 0).unwrap())
                .collect::<Vec<_>>(),
            vec![0, 0, 0, 0, 0]
        );
        assert_eq!(
            (0..5)
                .map(|entry| sub_4db430_value(entry, 8).unwrap())
                .collect::<Vec<_>>(),
            vec![3, 3, 3, 4, 4]
        );
        assert_eq!(
            (0..5)
                .map(|entry| sub_4db430_value(entry, 16).unwrap())
                .collect::<Vec<_>>(),
            vec![6, 6, 7, 8, 9]
        );
        assert_eq!(sub_4db430_value(5, 16), None);
        assert_eq!(0.3125_f64.to_bits(), 0x3FD4_0000_0000_0000);
        assert_eq!(0.6875_f64.to_bits(), 0x3FE6_0000_0000_0000);
    }

    #[test]
    fn sub_4df400_stores_low_nibble_and_clears_when_occupied() {
        let mut slot = 3_u8;
        let mut selector = 0xAB_u8;
        assert_eq!(sub_4df400_store(&mut slot, &mut selector), 0x0B);
        assert_eq!(slot, 0x0B);
        assert_eq!(selector, 0xA0);

        let mut slot = 0_u8;
        let mut selector = 0xAB_u8;
        assert_eq!(sub_4df400_store(&mut slot, &mut selector), 0x0B);
        assert_eq!(slot, 0x0B);
        assert_eq!(selector, 0xAB);

        let mut slot = 0_u8;
        let mut selector = 0x10_u8;
        assert_eq!(sub_4df400_store(&mut slot, &mut selector), 0);
        assert_eq!(slot, 0);
        assert_eq!(selector, 0x10);
    }

    fn table_from_template(base: [u32; 19], overrides: &[(usize, u32)], tag: u32) -> [u32; 19] {
        let mut table = base;
        for &(index, code) in overrides {
            table[index] = code.wrapping_add(tag);
        }
        table
    }

    fn first_binding_half() -> [u32; 19] {
        let mut table = [0_u32; 19];
        table.copy_from_slice(&RETAIL_4E1340_STATIC_B[..19]);
        table
    }

    fn second_binding_half() -> [u32; 19] {
        let mut table = [0_u32; 19];
        table.copy_from_slice(&RETAIL_4E1340_STATIC_B[19..]);
        table
    }

    const BINDING_OVERRIDES: [&[(usize, u32)]; 9] = [
        &[
            (0, 0x0080_FF01),
            (1, 0x007F_0001),
            (2, 0x017F_0001),
            (3, 0x0180_FF01),
            (4, 2),
            (5, 0x502),
            (6, 0x202),
            (7, 0x102),
            (8, 0x402),
            (10, 0x302),
        ],
        &[
            (0, 0x0080_FF01),
            (1, 0x007F_0001),
            (2, 2),
            (3, 0x102),
            (4, 0x902),
            (5, 0x202),
            (6, 0x302),
            (8, 0x602),
            (9, 0x503),
            (10, 0x402),
            (12, 0x502),
            (13, 0x703),
            (14, 0x303),
        ],
        &[
            (0, 0x0080_FF01),
            (1, 0x007F_0001),
            (2, 2),
            (3, 0x102),
            (4, 0x202),
            (5, 0x502),
            (6, 0x402),
            (7, 0x302),
            (8, 0x702),
            (10, 0x902),
            (11, 0x802),
            (12, 0x602),
        ],
        &[
            (0, 0x0080_FF01),
            (1, 0x007F_0001),
            (2, 2),
            (3, 0x202),
            (5, 0x402),
            (6, 0x502),
            (8, 0x302),
            (9, 0x503),
            (10, 0x102),
            (11, 0x602),
            (12, 0x103),
            (13, 0x703),
            (14, 0x303),
        ],
        &[
            (0, 0x0080_FF01),
            (1, 0x007F_0001),
            (2, 0x027F_0001),
            (3, 0x0280_FF01),
            (4, 2),
            (5, 0x102),
            (6, 0x302),
            (7, 0x202),
            (8, 0x802),
            (9, 0x402),
            (10, 0x702),
            (11, 0x602),
            (12, 0x502),
        ],
        &[
            (0, 0x0080_FF01),
            (1, 0x007F_0001),
            (2, 2),
            (3, 0x202),
            (4, 0x102),
            (10, 0x302),
        ],
        &[
            (0, 0x0080_FF01),
            (1, 0x007F_0001),
            (2, 2),
            (3, 0x302),
            (4, 0x202),
            (5, 0x402),
            (6, 0x702),
            (8, 0x502),
            (9, 0x503),
            (10, 0x102),
            (11, 0x602),
            (13, 0x703),
            (14, 0x303),
        ],
        &[
            (0, 0x0080_FF01),
            (1, 0x007F_0001),
            (2, 0x017F_0001),
            (3, 0x0180_FF01),
            (4, 2),
            (5, 0x702),
            (6, 0x602),
            (8, 0x102),
            (9, 0x302),
            (10, 0x202),
            (11, 0x402),
            (12, 0x502),
        ],
        &[
            (0, 0x0080_FF01),
            (1, 0x007F_0001),
            (2, 0x02FF_0001),
            (3, 2),
            (4, 0x202),
            (7, 0x102),
            (8, 0x302),
            (9, 0x503),
            (10, 0x802),
            (12, 0x602),
            (13, 0x703),
            (14, 0x303),
        ],
    ];

    #[test]
    fn sub_4e06c0_through_4e1250_binding_tables_match_literals() {
        // Base templates are the pairfinal words at 0x005BCA14 and 0x005BCA60.
        assert_eq!(RETAIL_4E1340_STATIC_A[9], 0x4200_3004);
        assert_eq!(RETAIL_4E1340_STATIC_B[0], 0x4700_2204);
        assert_eq!(RETAIL_4E1340_STATIC_B[19], 0x4D04);
        assert_eq!(RETAIL_4E1340_STATIC_B[26], 0x4B00_2504);

        let builders: [fn(i32, u32) -> [u32; 19]; 9] = [
            sub_4e06c0_bindings,
            sub_4e0790_bindings,
            sub_4e0890_bindings,
            sub_4e0a90_bindings,
            sub_4e0b90_bindings,
            sub_4e0c90_bindings,
            sub_4e0e40_bindings,
            sub_4e0f40_bindings,
            sub_4e1250_bindings,
        ];
        for (build, codes) in builders.into_iter().zip(BINDING_OVERRIDES) {
            let expected_a = table_from_template(RETAIL_4E1340_STATIC_A, codes, 0);
            assert_eq!(build(0, 0), expected_a);
            assert_eq!(build(2, 0), expected_a);

            let expected_b = table_from_template(first_binding_half(), codes, 0);
            assert_eq!(build(1, 0), expected_b);

            let expected_c = table_from_template(second_binding_half(), codes, 0x1000_0000);
            assert_eq!(build(1, 1), expected_c);
        }
        assert_eq!(sub_4e06c0_bindings(0, 0)[9], 0x4200_3004);
        assert_eq!(sub_4e06c0_bindings(0, 0)[12], 0x4C00_2604);
        assert_eq!(sub_4e06c0_bindings(1, 1)[0], 0x1080_FF01);
        assert_eq!(sub_4e06c0_bindings(1, 1)[2], 0x117F_0001);
        assert_eq!(sub_4e0b90_bindings(1, 2)[2], 0x227F_0001);
        assert_eq!(sub_4e0f40_bindings(0, 0)[7], 0x4300_2E04);
    }

    #[test]
    fn sub_4e1340_reset_binding_tables_reloads_static_templates() {
        let sentinel = [0xDEAD_BEEF_u32; 19];
        let untouched = BindingTables {
            table_a: sentinel,
            table_b: sentinel,
            table_c: sentinel,
        };

        let mut tables = untouched;
        assert!(sub_4e1340_reset_binding_tables(0, 0, &mut tables));
        assert_eq!(tables.table_a, RETAIL_4E1340_STATIC_A);
        assert_eq!(tables.table_b, sentinel);
        assert_eq!(tables.table_c, sentinel);

        let mut tables = untouched;
        assert!(sub_4e1340_reset_binding_tables(1, 0, &mut tables));
        assert_eq!(tables.table_a, sentinel);
        assert_eq!(tables.table_b, first_binding_half());
        assert_eq!(tables.table_c, sentinel);

        let mut tables = untouched;
        assert!(sub_4e1340_reset_binding_tables(1, 1, &mut tables));
        assert_eq!(tables.table_a, sentinel);
        assert_eq!(tables.table_b, sentinel);
        assert_eq!(tables.table_c, second_binding_half());

        let mut tables = untouched;
        assert!(sub_4e1340_reset_binding_tables(1, 2, &mut tables));
        assert_eq!(tables.table_a, sentinel);
        assert_eq!(tables.table_b, first_binding_half());
        assert_eq!(tables.table_c, second_binding_half());

        let mut tables = untouched;
        assert!(!sub_4e1340_reset_binding_tables(1, 3, &mut tables));
        assert_eq!(tables, untouched);
    }

    #[test]
    fn sub_4e5cf0_progress_flags_and_percentage() {
        assert_eq!(
            sub_4e5cf0_progress(50, 10, 200, 0x0000_000F),
            (0x0000_000F, 25)
        );
        assert_eq!(
            sub_4e5cf0_progress(50, 10, 200, 0xFFFF_FFE0),
            (0xFFFF_FFE6, 25)
        );
        assert_eq!(
            sub_4e5cf0_progress(0, 10, 200, 0xFFFF_FFFF),
            (0xFFFF_FFFD, 0)
        );
        assert_eq!(sub_4e5cf0_progress(-5, 0, 200, 0), (4, 0xFFFE));
        assert_eq!(sub_4e5cf0_progress(5, 0, 0, 0), (2, 0));
    }
}
